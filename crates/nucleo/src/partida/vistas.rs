//! Lo que se enseña de la partida. Nada de aquí la cambia.
//!
//! Cada función rellena uno de los tipos de `vista`. Lo que todavía no se debe saber no se copia.
//!
//! **Rust que se ve aquí:** todas reciben `&self`. Que mirar no cambie nada no es una costumbre: lo
//! comprueba el compilador (parada 6). Las listas salen de `iter`, `map` y `collect` (parada 15).

use super::cerradura::{Pistas, Reglas, botin_de, cabe_silenciador, siguiente_pista, vista_pista};
use super::cuentas::DiaJugado;
use super::rondas::{ClaseRonda, LLAVES_PARA_EL_CONTRARRELOJ, Ronda, a_la_primera, limite_ms};
use super::{EnJuego, EstadoCaja, Partida};
use crate::acciones::{FiltroRepaso, Seguridad};
use crate::adaptacion::Zona;
use crate::ajustes::LaminaEnReto;
use crate::clasico;
use crate::contenido::{
    Caja, Catalogo, CategoriaCosmetico, ClaseCaja, ConceptoId, Cosmetico, Dictamen, Distrito,
    Medida, Nivel, Parada, Reto,
};
use crate::dominio::Llave;
use crate::economia::{self, Botin};
use crate::evaluar::ofrecer;
use crate::perfil::Dificultad;
use crate::ruedas::{EstadoRueda, Fuente, Ruedas};
use crate::vista::*;
use crate::vista_reto::VistaReto;

/// Lo que se tarda en una rueda de repaso, en segundos.
const SEGUNDOS_POR_RUEDA: u32 = 70;
/// Los días que mira el expediente.
const DIAS_DE_ACIERTO: u32 = 30;
const DIAS_DE_RETENCION: u32 = 28;

impl Partida {
    /// Lo que la interfaz pinta, sin soluciones.
    pub fn vista(&self, catalogo: &Catalogo) -> VistaPartida {
        let nuevas = self.logros.iter().filter(|(_, l)| !l.visto);
        VistaPartida {
            perfil: self.perfil.clone(),
            ajustes: self.juego.clone(),
            monedas: self.economia.monedas,
            silenciadores: self.economia.silenciadores,
            oficio: self.vista_oficio(),
            hoy: self.vista_hoy(catalogo),
            paradas: catalogo
                .indice()
                .distritos
                .iter()
                .map(|d| self.vista_parada(catalogo, d))
                .collect(),
            cajas: catalogo
                .cajas()
                .iter()
                .map(|caja| self.vista_caja(catalogo, caja))
                .collect(),
            en_juego: self.vista_en_juego(catalogo),
            insignias_nuevas: nuevas.map(|(id, _)| id.clone()).collect(),
        }
    }

    fn vista_oficio(&self) -> VistaOficio {
        let final_superado = self.historia.final_superado;
        let (desde, hasta) = self.oficio.umbrales(final_superado);
        VistaOficio {
            puntos: self.oficio.puntos,
            rango: self.rango(),
            desde,
            hasta,
            estrellas: self.oficio.estrellas(final_superado),
        }
    }

    fn vista_hoy(&self, catalogo: &Catalogo) -> VistaHoy {
        let vencidas = self.vencidas(catalogo).len() as u32;
        let del_repaso = self.llaves_del_repaso(catalogo, &FiltroRepaso::Todo).len() as u32;
        VistaHoy {
            dia: self.dia(),
            llaves_por_repasar: vencidas,
            llaves_del_repaso: del_repaso,
            minutos_del_repaso: (del_repaso * SEGUNDOS_POR_RUEDA).div_ceil(60),
            ausencia: self.reloj.ausencia.filter(|_| vencidas > 0),
            golpe_del_dia: match (self.golpe_abierto(), self.golpe_hecho()) {
                (false, _) => EstadoGolpe::Cerrado,
                (true, false) => EstadoGolpe::Disponible,
                (true, true) => EstadoGolpe::Hecho,
            },
            contrarreloj: self.juego.contrarreloj.then(|| VistaContrarreloj {
                llaves_que_faltan: LLAVES_PARA_EL_CONTRARRELOJ
                    .saturating_sub(self.pulidas_alguna_vez()),
                marcas: self.marcas.clone(),
            }),
        }
    }

    fn vista_parada(&self, catalogo: &Catalogo, distrito: &Distrito) -> VistaParada {
        let parada = distrito.parada;
        let progreso = self.historia.paradas.get(&parada);
        let si =
            |cumple: fn(&super::historia::ProgresoParada) -> bool| progreso.is_some_and(cumple);
        let estado = if !distrito.publicado {
            EstadoParada::SinServicio
        } else if !self.parada_abierta(catalogo, parada) {
            EstadoParada::Bloqueada
        } else if self.terminada(parada) {
            EstadoParada::Terminada
        } else if si(|p| p.convalidada) {
            EstadoParada::Convalidada
        } else {
            EstadoParada::Abierta
        };
        let en_marcha = matches!(estado, EstadoParada::Abierta | EstadoParada::Convalidada);
        let hoy = self.dia();
        let llaves = catalogo.llaves_de(parada);
        let por_repasar = llaves
            .iter()
            .filter(|id| self.conceptos.get(id).is_some_and(|l| l.pide_repaso(hoy)));
        // El Jefe solo propone repasar cuando lo que queda es su caja.
        let falta_la_del_distrito = || {
            let suya = |c: &&Caja| c.parada == parada && c.clase == ClaseCaja::Distrito;
            let mut del_distrito = catalogo.cajas().iter().filter(suya);
            del_distrito.any(|c| !self.bloqueada(catalogo, c))
        };
        VistaParada {
            parada,
            nombre: distrito.nombre.clone(),
            estado,
            pestillo: if distrito.pestillo.is_none() {
                Pestillo::Ninguno
            } else if si(|p| p.dorado) {
                Pestillo::Dorado
            } else if si(|p| p.terminada) {
                Pestillo::Retirado
            } else {
                Pestillo::Echado
            },
            zona: self.zona(parada),
            llaves: llaves.len() as u32,
            llaves_por_repasar: por_repasar.count() as u32,
            prueba_de_acceso: en_marcha && self.se_puede_la_prueba(catalogo, parada),
            examen_de_acceso: en_marcha && self.se_ofrece_el_examen(catalogo, parada),
            revision_del_jefe: en_marcha
                && falta_la_del_distrito()
                && !self.flojas(catalogo, parada).is_empty(),
            escena_pendiente: self
                .escena_pendiente(catalogo, parada)
                .map(|escena| escena.id.clone()),
            escena_escondida: self
                .escena_escondida(catalogo, parada)
                .map(|escena| escena.id.clone()),
            escenas_vistas: catalogo
                .escenas_de(parada)
                .filter(|escena| self.escena_vista(&escena.id))
                .map(|escena| escena.id.clone())
                .collect(),
        }
    }

    fn vista_caja(&self, catalogo: &Catalogo, caja: &Caja) -> VistaCaja {
        let acceso = if self.abierta_alguna_vez(caja) {
            AccesoCaja::Abierta
        } else if self.bloqueada(catalogo, caja) {
            AccesoCaja::Bloqueada
        } else if self.cajas.contains_key(&caja.id) {
            AccesoCaja::AMedias
        } else {
            AccesoCaja::Disponible
        };
        VistaCaja {
            id: caja.id.clone(),
            parada: caja.parada,
            sala: caja.sala.clone(),
            nombre: caja.nombre.clone(),
            clase: caja.clase,
            contador: contador(catalogo, caja),
            acceso,
            ruedas: self.cuenta_de_ruedas(caja, acceso),
            reto_de_escribir: caja.reto.clone(),
            escrita: self.escrita_alguna_vez(caja),
        }
    }

    /// «2 de 5 ruedas». A medias se cuentan también las intercaladas, que son las que se ven al jugarla.
    fn cuenta_de_ruedas(&self, caja: &Caja, acceso: AccesoCaja) -> Cuenta {
        match (acceso, self.cajas.get(&caja.id)) {
            (AccesoCaja::AMedias, Some(EstadoCaja::Ruedas(ruedas))) => Cuenta {
                cuantas: u32::from(ruedas.alineadas()),
                total: u32::from(ruedas.total()),
            },
            _ => Cuenta {
                cuantas: self.ruedas_hechas(caja),
                total: caja.ranuras.len() as u32,
            },
        }
    }

    // -----------------------------------------------------------------------------------------
    // Lo que hay delante
    // -----------------------------------------------------------------------------------------

    fn vista_en_juego(&self, catalogo: &Catalogo) -> Option<CajaEnJuego> {
        match self.en_juego.as_ref()? {
            EnJuego::Caja(id) => {
                let caja = catalogo.caja(id)?;
                let estado = self.cajas.get(id)?;
                Some(CajaEnJuego {
                    caja: Some(self.vista_caja(catalogo, caja)),
                    ronda: None,
                    abierta: estado.abierta(),
                    cerradura: match estado {
                        EstadoCaja::Ruedas(ruedas) => {
                            self.vista_ruedas(catalogo, Some(caja), None, ruedas)
                        }
                        EstadoCaja::Taquilla(taquilla) => vista_taquilla(taquilla),
                    },
                })
            }
            EnJuego::Ronda(clase) => {
                let ronda = self.rondas.get(clase)?;
                Some(CajaEnJuego {
                    caja: None,
                    ronda: Some(ronda.asunto.clone()),
                    abierta: ronda.terminada,
                    cerradura: self.vista_ruedas(
                        catalogo,
                        None,
                        Some((*clase, ronda)),
                        &ronda.ruedas,
                    ),
                })
            }
        }
    }

    fn vista_ruedas(
        &self,
        catalogo: &Catalogo,
        caja: Option<&Caja>,
        ronda: Option<(ClaseRonda, &Ronda)>,
        ruedas: &Ruedas,
    ) -> VistaCerradura {
        let clase = ronda.map(|(clase, _)| clase);
        let reglas = Reglas::de(clase);
        let dificultad = self.juego.dificultad;
        let actual = ruedas.actual();
        let rueda = actual.map(|n| &ruedas.ruedas[usize::from(n)]);
        let puesto = rueda.and_then(|r| Some((r, catalogo.reto(&r.variante)?)));
        let llave_de = |rueda: &EstadoRueda| match (&rueda.fuente, caja) {
            (Fuente::Ranura(n), Some(caja)) => caja.ranuras[usize::from(*n)].concepto.clone(),
            (Fuente::Llave(llave), _) => llave.clone(),
            // Una rueda de ranura siempre es de una caja: se comprueba al cargar la partida.
            (Fuente::Ranura(_), None) => ConceptoId(String::new()),
        };
        VistaCerradura::Ruedas {
            ruedas: (0..ruedas.total())
                .map(|n| vista_rueda(ruedas, n))
                .collect(),
            llaves: ruedas.ruedas.iter().map(llave_de).collect(),
            rueda: actual.map(|n| n + 1),
            reto: puesto.map(|(rueda, reto)| Box::new(VistaReto::de(reto, rueda.baraja))),
            alineadas: ruedas.alineadas(),
            pilotos: reglas.pilotos.then_some(ruedas.pilotos),
            bolsa: ruedas.bolsa,
            turno: puesto.map_or_else(Turno::default, |(rueda, reto)| {
                self.turno(caja, clase, ruedas, rueda, reto)
            }),
            marcha: ruedas.marcha,
            silenciador: if ruedas.silenciador {
                Some(Silenciador::Puesto)
            } else {
                (caja.is_some() && cabe_silenciador(ruedas, dificultad))
                    .then_some(Silenciador::Quitado)
            },
            tuerto: puesto
                .filter(|(_, reto)| {
                    reglas.pistas != Pistas::Ninguna
                        && ruedas.porque.is_none()
                        && !reto.pistas.is_empty()
                })
                .map(|(rueda, reto)| VistaTuerto {
                    abiertas: (1..=rueda.pistas)
                        .filter_map(|nivel| vista_pista(reto, nivel))
                        .collect(),
                    siguiente: siguiente_pista(
                        reto,
                        botin_de(caja, clase, ruedas, rueda, false),
                        rueda,
                        dificultad,
                    ),
                    ofrecer: self.juego.oferta(),
                }),
            refuerzo: ruedas.refuerzo.clone(),
            sin_alarma: rueda.is_some_and(|r| r.tras_refuerzo),
            viene_de: rueda.and_then(|r| match &r.fuente {
                Fuente::Llave(llave) => catalogo.parada_de(llave),
                Fuente::Ranura(_) => None,
            }),
            tiempo_ms: ronda
                .filter(|(clase, _)| *clase == ClaseRonda::Contrarreloj)
                .zip(puesto)
                .map(|((_, ronda), (_, reto))| limite_ms(reto, ronda.tiempo)),
            resumen: actual
                .is_none()
                .then(|| Box::new(self.resumen(caja, ruedas))),
        }
    }

    fn turno(
        &self,
        caja: Option<&Caja>,
        clase: Option<ClaseRonda>,
        ruedas: &Ruedas,
        rueda: &EstadoRueda,
        reto: &Reto,
    ) -> Turno {
        if ruedas.porque.is_some() {
            return Turno {
                porque: Some(ofrecer::barajadas(rueda.baraja, &reto.porque).valores()),
                ..Turno::default()
            };
        }
        let reglas = Reglas::de(clase);
        let guiada = caja.is_some_and(|c| self.zona(c.parada) == Zona::MasGuiadas);
        let en_el_prologo = caja.is_some_and(|c| c.parada == Parada::Numero(0));
        // En el repaso se trata de recordar sin mirar.
        let de_memoria = matches!(
            clase,
            Some(ClaseRonda::Repaso | ClaseRonda::PuestaAlDia | ClaseRonda::GolpeDelDia)
        );
        let lamina = match (self.juego.lamina_en_reto, self.juego.dificultad) {
            (LaminaEnReto::Siempre, _) => true,
            (LaminaEnReto::Nunca, _) | (_, Dificultad::Maestro) => false,
            _ if de_memoria => false,
            (_, Dificultad::Aprendiz) => true,
            (_, Dificultad::Oficial) => guiada || reto.nivel == Nivel::N1,
        };
        Turno {
            porque: None,
            seguridad: self.juego.seguridad && !en_el_prologo && !reglas.una_vez,
            corazonada: self.sesion.corazonada > 0 && !reglas.una_vez && reto.es_de_elegir(),
            lamina: (lamina && !reglas.una_vez)
                .then(|| lamina_para_pensar(reto))
                .flatten(),
        }
    }

    fn resumen(&self, caja: Option<&Caja>, ruedas: &Ruedas) -> VistaResumen {
        let llaves = ruedas.llaves.iter().filter_map(|(id, antes)| {
            let llave = self.conceptos.get(id)?;
            Some(CambioDeUnaLlave {
                concepto: id.clone(),
                antes: antes.talla,
                dientes_antes: antes.dientes,
                ahora: llave.talla(),
                dientes: llave.dientes(),
                proximo_repaso: llave.proximo_repaso,
            })
        });
        VistaResumen {
            cobro: ruedas.cobro.unwrap_or_default(),
            oficio: ruedas.oficio,
            aciertos: ruedas.alineadas(),
            a_la_primera: a_la_primera(ruedas),
            con_pistas: ruedas.ruedas.iter().filter(|r| r.pista_max > 0).count() as u8,
            llaves: llaves.collect(),
            repetida: ruedas.repetida,
            composicion: caja.map(|caja| self.composicion(caja, ruedas)),
            ruedas: ruedas.ruedas.iter().map(rueda_hecha).collect(),
        }
    }

    /// Reparte lo que valían las ruedas de una caja entre lo ganado y lo que se ha quedado por el camino.
    ///
    /// Cada rueda se vuelve a calcular sin tropiezos, con sus pistas y sin ellas: la diferencia es lo del
    /// Tuerto. El resto de lo que falta en la bolsa son los tropiezos, y así las cifras cuadran siempre.
    fn composicion(&self, caja: &Caja, ruedas: &Ruedas) -> Composicion {
        let dificultad = self.juego.dificultad;
        let (mut valian, mut por_pistas) = (0, 0);
        for rueda in &ruedas.ruedas {
            let suya = Botin {
                factor: 100,
                marcha_baja: false,
                ..botin_de(Some(caja), None, ruedas, rueda, false)
            };
            // Si se ha bajado la dificultad a mitad de la caja, lo que dio puede ser más de lo que daría ahora.
            let da = |botin: Botin| botin.calcular(dificultad).max(rueda.botin);
            let sin_pistas = da(Botin { pista: 0, ..suya });
            valian += sin_pistas;
            por_pistas += sin_pistas - da(suya);
        }
        let (porcentaje_de_prima, prima_posible) = match ruedas.repetida {
            true => (0, 0),
            false => (
                economia::porcentaje_de_prima(ruedas.pilotos, dificultad),
                economia::prima(valian, 0, dificultad),
            ),
        };
        Composicion {
            valian,
            por_tropiezos: (valian - por_pistas).saturating_sub(ruedas.bolsa),
            por_pistas,
            porcentaje_de_prima,
            prima_posible,
        }
    }

    // -----------------------------------------------------------------------------------------
    // Las pantallas que se piden aparte
    // -----------------------------------------------------------------------------------------

    /// El llavero, en el orden del temario (P16).
    pub fn llavero(&self, catalogo: &Catalogo) -> Vec<VistaLlave> {
        let hoy = self.dia();
        let en_bruto = Llave::default();
        catalogo
            .indice()
            .conceptos
            .iter()
            .map(|concepto| {
                let llave = self.conceptos.get(&concepto.id).unwrap_or(&en_bruto);
                VistaLlave {
                    concepto: concepto.id.clone(),
                    nombre: concepto.nombre.clone(),
                    llave: concepto.llave.clone(),
                    parada: concepto.parada,
                    talla: llave.talla(),
                    dientes: llave.dientes(),
                    oxido: llave.oxido(hoy),
                    pulida_el: llave.pulida_el,
                    proximo_repaso: (llave.caja > 0).then_some(llave.proximo_repaso),
                    se_practica: self.va_a_la_mesa(catalogo, &concepto.id),
                    tipos_limpios: llave.tipos_limpios.clone(),
                    dias_limpios: llave.dias_limpios,
                    historial: llave.historial.clone(),
                }
            })
            .collect()
    }

    /// El expediente (P19).
    pub fn expediente(&self, catalogo: &Catalogo) -> VistaExpediente {
        let hoy = self.dia();
        let hace_menos_de = |dias: u32| move |d: &&DiaJugado| d.dia + dias > hoy;
        let suma = |cuenta: fn(&DiaJugado) -> u32| self.diario.iter().map(cuenta).sum::<u32>();
        let marcadas = |cual: Seguridad| {
            let suyas = self.cuentas.marcadas.iter().filter(|(s, _)| *s == cual);
            contar(suyas.map(|(_, bien)| (1, u32::from(*bien))))
        };
        let conceptos = &catalogo.indice().conceptos;
        let abiertas = self.paradas_abiertas(catalogo);
        let recientes = self.diario.iter().filter(hace_menos_de(DIAS_DE_ACIERTO));
        let mut por_parada = crate::mapa::Mapa::<Parada, (u32, u32)>::new();
        for (parada, (jugadas, bien)) in recientes.flat_map(|d| &d.primeras) {
            let suma = por_parada.get_or_default(*parada);
            *suma = (suma.0 + jugadas, suma.1 + bien);
        }
        let obligatorias = catalogo.cajas().iter().filter(|c| c.clase.es_obligatoria());
        let retencion = |desde: u32, hasta: u32| {
            let dias = self.diario.iter();
            let dias = dias.filter(move |d| d.dia + desde > hoy && d.dia + hasta <= hoy);
            contar(dias.map(|d| d.retencion))
        };
        VistaExpediente {
            llaves_talladas: self.conceptos.values().filter(|l| l.aciertos > 0).count() as u32,
            llaves_pulidas: self.pulidas_alguna_vez(),
            llaves_abiertas: conceptos
                .iter()
                .filter(|c| abiertas.contains(&c.parada))
                .count() as u32,
            llaves_total: conceptos.len() as u32,
            ruedas_historia: contar(obligatorias.map(|caja| {
                let total = caja.ranuras.len() as u32;
                (total, self.ruedas_hechas(caja))
            })),
            a_la_primera: por_parada
                .into_iter()
                .map(|(parada, (total, cuantas))| AciertoPorParada {
                    parada,
                    aciertos: Cuenta { cuantas, total },
                })
                .collect(),
            a_la_primera_total: contar(
                self.diario
                    .iter()
                    .flat_map(|d| d.primeras.values().copied()),
            ),
            con_pista: [
                suma(|d| d.pistas[0]),
                suma(|d| d.pistas[1]),
                suma(|d| d.pistas[2]),
            ],
            ruedas_jugadas: suma(|d| d.ruedas),
            retencion: retencion(DIAS_DE_RETENCION, 0),
            retencion_antes: retencion(2 * DIAS_DE_RETENCION, DIAS_DE_RETENCION),
            con_lo_se: marcadas(Seguridad::LoSe),
            con_lo_dudo: marcadas(Seguridad::LoDudo),
            ideas_a_revisar: self
                .malentendidos
                .iter()
                .filter(|(_, idea)| idea.activa())
                .map(|(id, idea)| {
                    let suyo = catalogo.malentendido(id);
                    IdeaARevisar {
                        malentendido: id.clone(),
                        veces: idea.veces,
                        concepto: suyo.map(|m| m.concepto.clone()),
                        texto: suyo.map(|m| m.cuaderno.clone()),
                        contraste: suyo.and_then(|m| m.contraste.first().cloned()),
                    }
                })
                .collect(),
            fichas_leidas: self.cuentas.numero(Medida::FichasLeidas),
            arreglos_sin_pistas: self.cuentas.numero(Medida::ArreglosConHelpSinPistas),
            errores_vistos: self.errores_vistos(catalogo),
            cajas_escritas: self.cuentas.numero(Medida::CajasDelDistritoEscritas),
            encargos: self
                .cuentas
                .lista(Medida::Encargos)
                .map_or(0, |l| l.len() as u32),
            mensajes_originales: self.cuentas.numero(Medida::MensajesOriginalesLeidos),
            noches_trabajadas: suma(|d| d.noches),
            golpes_del_dia: self.cuentas.numero(Medida::GolpesDelDia),
            sellos: self.coleccion.sellos.clone(),
            minutos: suma(|d| d.minutos),
            diario: self
                .diario
                .iter()
                // El resumen de los días antiguos no es un día.
                .filter(|d| d.noches <= 1)
                .map(vista_dia)
                .collect(),
        }
    }

    /// Los errores de los programas que ya han salido, y cuántas veces. No se apuntan aparte: se cuentan las
    /// veces que se ha jugado cada reto que los tiene.
    fn errores_vistos(&self, catalogo: &Catalogo) -> Vec<ErrorVisto> {
        let mut veces = crate::mapa::Mapa::<String, u32>::new();
        for (id, historial) in &self.retos {
            let Some(Dictamen::NoCompila { errores }) =
                catalogo.reto(id).and_then(|r| r.dictamen.as_ref())
            else {
                continue;
            };
            for (n, error) in errores.iter().enumerate() {
                // Si un programa tiene dos veces el mismo, se ha visto una vez.
                if errores[..n].iter().all(|e| e.codigo != error.codigo) {
                    *veces.get_or_default(error.codigo.clone()) += historial.veces;
                }
            }
        }
        let vistos = veces.into_iter();
        vistos
            .map(|(codigo, veces)| ErrorVisto { codigo, veces })
            .collect()
    }

    /// Las ruedas de una caja que ya se han alineado alguna vez.
    fn ruedas_hechas(&self, caja: &Caja) -> u32 {
        if self.abierta_alguna_vez(caja) {
            return caja.ranuras.len() as u32;
        }
        match self.cajas.get(&caja.id) {
            Some(EstadoCaja::Ruedas(ruedas)) => {
                let suya = |r: &&EstadoRueda| r.alineada && matches!(r.fuente, Fuente::Ranura(_));
                ruedas.ruedas.iter().filter(suya).count() as u32
            }
            _ => 0,
        }
    }

    /// El estuche de insignias (P18). Las de la ronda del sereno solo salen si está encendida.
    pub fn insignias(&self, catalogo: &Catalogo) -> Vec<VistaInsignia> {
        catalogo
            .coleccion()
            .logros
            .iter()
            .filter(|l| {
                !l.del_contrarreloj || self.juego.contrarreloj || self.logros.contains_key(&l.id)
            })
            .map(|logro| {
                let conseguida = self.logros.get(&logro.id).map(|l| l.dia);
                let se_ve = conseguida.is_some() || !logro.oculto;
                VistaInsignia {
                    id: logro.id.clone(),
                    categoria: logro.categoria,
                    metal: logro.metal,
                    solo_escritorio: logro.solo_escritorio,
                    texto: se_ve.then(|| TextoInsignia {
                        nombre: logro.nombre.clone(),
                        descripcion: logro.descripcion.clone(),
                        ambiente: logro.ambiente.clone().filter(|_| conseguida.is_some()),
                        titulo: logro.titulo.clone(),
                    }),
                    conseguida,
                    lugar: self.logros.get(&logro.id).and_then(|l| l.lugar),
                    progreso: match conseguida {
                        None if se_ve => self.progreso_de(catalogo, logro),
                        _ => None,
                    },
                }
            })
            .collect()
    }

    /// La trastienda y el mercado (P34 y P35).
    pub fn trastienda(&self, catalogo: &Catalogo) -> VistaTrastienda {
        let coleccion = catalogo.coleccion();
        let puesto = |c: &Cosmetico| {
            let otro_puesto = || {
                let puestos = self.coleccion.puestos.iter();
                let mut puestos = puestos.filter_map(|id| coleccion.cosmetico(id));
                puestos.any(|p| p.categoria == c.categoria)
            };
            let de_serie = || match c.categoria {
                CategoriaCosmetico::Panuelo => c.id.0 == self.perfil.panuelo.id(),
                _ => c.de_serie,
            };
            self.coleccion.puestos.contains(&c.id) || (de_serie() && !otro_puesto())
        };
        let insignia = |c: &Cosmetico| {
            let quien = coleccion.logros.iter();
            let mut quien = quien.filter(|l| l.recompensas.contains(&c.id));
            quien.next().map(|l| l.id.clone())
        };
        let con_titulo = coleccion.logros.iter();
        let con_titulo =
            con_titulo.filter(|l| l.titulo.is_some() && self.logros.contains_key(&l.id));
        VistaTrastienda {
            monedas: self.economia.monedas,
            cosmeticos: coleccion
                .cosmeticos
                .iter()
                .map(|c| VistaCosmetico {
                    tuyo: self.tiene(c),
                    puesto: c.categoria.se_equipa() && puesto(c),
                    a_la_venta: !self.tiene(c) && self.a_la_venta(catalogo, c),
                    insignia: insignia(c),
                    cosmetico: c.clone(),
                })
                .collect(),
            titulos: con_titulo.map(|l| l.id.clone()).collect(),
            titulo: self.coleccion.titulo.clone(),
            se_puede_devolver: self.coleccion.recientes.clone(),
            maquina: self.maquina.vista(),
        }
    }
}

/// Suma parejas de total y cuántas.
fn contar(parejas: impl Iterator<Item = (u32, u32)>) -> Cuenta {
    parejas.fold(Cuenta::default(), |suma, (total, cuantas)| Cuenta {
        cuantas: suma.cuantas + cuantas,
        total: suma.total + total,
    })
}

fn vista_dia(dia: &DiaJugado) -> VistaDia {
    VistaDia {
        dia: dia.dia,
        minutos: dia.minutos,
        ruedas: dia.ruedas,
        cajas: dia.cajas.clone(),
        llaves_talladas: dia.llaves_talladas,
        llaves_pulidas: dia.llaves_pulidas,
        llaves_desoxidadas: dia.llaves_desoxidadas,
        repasos: dia.repasos,
        golpe_del_dia: dia.golpe_del_dia,
        insignias: dia.logros.clone(),
        botin_ganado: dia.botin_ganado,
        botin_gastado: dia.botin_gastado,
        oficio: dia.oficio,
    }
}

/// «Caja 2 de 4»: cuenta las cajas obligatorias de su parada (o de su sala, en el Archivo).
fn contador(catalogo: &Catalogo, caja: &Caja) -> Option<Contador> {
    let mut contadas = catalogo
        .cajas()
        .iter()
        .filter(|c| c.parada == caja.parada && c.sala == caja.sala && c.clase.es_obligatoria());
    let numero = contadas.clone().position(|c| c.id == caja.id)? as u8 + 1;
    Some(Contador {
        numero,
        total: contadas.by_ref().count() as u8,
    })
}

/// Llega hasta el mismo paso que los rayos X. Sin él no se sabe dónde parar, y no se enseña.
fn lamina_para_pensar(reto: &Reto) -> Option<LaminaParaPensar> {
    Some(LaminaParaPensar {
        guion: reto.guion.clone()?,
        hasta: reto.pistas.iter().find_map(|p| p.paso_guion)?,
    })
}

fn vista_taquilla(taquilla: &clasico::Caja) -> VistaCerradura {
    VistaCerradura::Taquilla {
        cifras: taquilla.cifras() as u8,
        intentos: taquilla.intentos().to_vec(),
        quedan: taquilla.intentos_restantes(),
        situacion: taquilla.situacion(),
        combinacion: taquilla.combinacion_descubierta().map(<[u8]>::to_vec),
    }
}

fn rueda_hecha(rueda: &EstadoRueda) -> RuedaHecha {
    RuedaHecha {
        reto: rueda.variante.clone(),
        intentos: rueda.intentos,
        pista: rueda.pista_max,
        botin: rueda.botin,
    }
}

fn vista_rueda(ruedas: &Ruedas, numero: u8) -> VistaRueda {
    let rueda = &ruedas.ruedas[usize::from(numero)];
    if rueda.alineada {
        return VistaRueda::Alineada;
    }
    if !ruedas.espera(numero) {
        return VistaRueda::Fallada;
    }
    match ruedas.vuelve_tras(numero) {
        // Nadie por delante: es la que toca.
        None => VistaRueda::EnJuego,
        Some(anterior) if rueda.intentos > 0 => VistaRueda::EnEspera {
            vuelve_tras: anterior + 1,
        },
        Some(_) => VistaRueda::PorJugar,
    }
}
