//! La historia: qué cajas se pueden empezar, con qué ruedas y qué pasa al abrirlas.
//!
//! Cada caja abre la siguiente de su parada, y abrir la del distrito termina la parada y retira su
//! pestillo. Al empezar una se eligen sus preguntas, con alguna de paradas anteriores mezclada. Lo
//! que pasa mientras se juega es de `cerradura`.
//!
//! **Rust que se ve aquí:** `bloqueada` pregunta con `take_while`, `filter` y `any` si falta alguna
//! caja anterior. En cuanto encuentra una, para: no mira las demás (parada 15).

use crate::mapa::{Conjunto, Mapa, ordenar_por};

use serde::Serialize;

use super::cerradura::{Preferencias, comprobar_ruedas};
use super::{EnJuego, EstadoCaja, Partida};
use crate::acciones::{Asunto, Evento, InformeTaller};
use crate::adaptacion::{VENTANA_DE_ZONA, Zona, zona};
use crate::clasico::{self, Situacion};
use crate::contenido::{Caja, CajaId, Catalogo, ClaseCaja, ConceptoId, Medida, Parada, RetoId};
use crate::dominio::{Desenlace, Origen};
use crate::economia::{BOTIN_CAMARA, BOTIN_TAQUILLA, prima, valor_de_la_rueda};
use crate::error::ErrorNucleo;
use crate::maquina::probar_en;
use crate::oficio::MotivoOficio;
use crate::rubrica::{self, Fases};
use crate::ruedas::{Cobro, EstadoRueda, Fuente, Marcha, Ruedas};

/// La taquilla de la estación se juega con las reglas de la hucha de la terminal: 3 cifras y 6
/// intentos, la caja más sencilla del juego clásico.
const TIPO_TAQUILLA: clasico::TipoCaja = clasico::TipoCaja::Hucha;

/// Desde esta parada se mezclan ruedas de paradas anteriores.
const PRIMERA_CON_INTERCALADAS: Parada = Parada::Numero(6);
/// Se intercalan llaves que aún necesitan repaso: las de estas cajas de Leitner.
const CAJAS_INTERCALABLES: std::ops::RangeInclusive<u8> = 1..=3;

/// Lo que da el taller (canon d.6 y d.7): un encargo, y cada prueba propia de una caja escrita.
const BOTIN_ENCARGO: u32 = 25;
const OFICIO_ENCARGO: u32 = 20;
const BOTIN_POR_PRUEBA: u32 = 10;
const PRUEBAS_CON_BOTIN: u32 = 5;
const OFICIO_POR_PRUEBA: u32 = 5;
const TOPE_OFICIO_PRUEBAS: u32 = 10;
/// La parada en la que se aprende a escribir pruebas.
const LA_MAQUETA: Parada = Parada::Numero(14);

/// Las ruedas de las primeras cajas de una parada que deciden si se ofrece el examen de acceso, y el
/// acierto que hace falta, en %.
const CAJAS_DEL_EXAMEN: usize = 2;
const ACIERTO_DEL_EXAMEN: u32 = 90;

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub(super) struct Historia {
    pub paradas: Mapa<Parada, ProgresoParada>,
    pub camara_abierta: bool,
    /// Se superó el reto final: el rango 12.
    pub final_superado: bool,
    /// Y escribiéndolo, no montándolo.
    pub final_escrito: bool,
}
json::campos! { Historia { paradas, camara_abierta, final_superado, final_escrito } }

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub(super) struct ProgresoParada {
    /// Las que se han abierto alguna vez. No se quita ninguna, aunque se repita la caja.
    pub cajas_abiertas: Conjunto<CajaId>,
    /// Las cajas del distrito abiertas escribiendo el código.
    pub escritas: Conjunto<CajaId>,
    /// Se abrió su caja del distrito.
    pub terminada: bool,
    /// Se aprobó su prueba de acceso.
    pub convalidada: bool,
    /// Se aprobó su examen: se va directo a la caja del distrito.
    pub examen: bool,
    pub dorado: bool,
    /// El último día que se intentó la prueba de acceso: hay un intento al día.
    pub dia_prueba: Option<u32>,
    /// Pilotos encendidos en sus cajas la primera vez que se abrieron.
    pub alarmas: u32,
    /// Las últimas ruedas de la historia: `true`, a la primera y sin pistas.
    pub ultimas: Vec<bool>,
    /// Las de sus dos primeras cajas: jugadas y acertadas así.
    pub primeras: (u32, u32),
}
json::campos! {
    ProgresoParada {
        cajas_abiertas, escritas, terminada, convalidada, examen, dorado, dia_prueba, alarmas,
        ultimas, primeras
    }
}

impl EstadoCaja {
    /// ¿Queda algo por hacer en ella?
    pub(super) fn a_medias(&self) -> bool {
        match self {
            EstadoCaja::Ruedas(ruedas) => ruedas.actual().is_some(),
            EstadoCaja::Taquilla(caja) => caja.situacion() == Situacion::EnJuego,
        }
    }

    pub(super) fn abierta(&self) -> bool {
        match self {
            EstadoCaja::Ruedas(ruedas) => ruedas.actual().is_none(),
            EstadoCaja::Taquilla(caja) => caja.situacion() == Situacion::Abierta,
        }
    }
}

/// Los retos de una caja se descargan con su distrito: sin ellos no se puede jugar.
pub(super) fn comprobar_cargada(catalogo: &Catalogo, caja: &Caja) -> Result<(), ErrorNucleo> {
    match catalogo.por_cargar(caja) {
        Some(archivo) => Err(ErrorNucleo::SinCargar {
            archivo: archivo.to_string(),
        }),
        None => Ok(()),
    }
}

pub(super) fn buscar_caja<'a>(
    catalogo: &'a Catalogo,
    id: &CajaId,
) -> Result<&'a Caja, ErrorNucleo> {
    catalogo
        .caja(id)
        .ok_or_else(|| ErrorNucleo::CajaDesconocida(id.0.clone()))
}

impl Partida {
    pub(super) fn progreso(&mut self, parada: Parada) -> &mut ProgresoParada {
        self.historia.paradas.get_or_default(parada)
    }

    pub(super) fn empezar_caja(
        &mut self,
        catalogo: &Catalogo,
        parada: Parada,
        id: CajaId,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let caja = buscar_caja(catalogo, &id)?;
        if caja.parada != parada {
            return Err(ErrorNucleo::CajaDesconocida(id.0));
        }
        if self.bloqueada(catalogo, caja) {
            return Err(ErrorNucleo::CajaBloqueada(id.0));
        }
        comprobar_cargada(catalogo, caja)?;
        match self.cajas.get(&id) {
            Some(EstadoCaja::Ruedas(ruedas)) if ruedas.actual().is_some() => {
                comprobar_ruedas(catalogo, ruedas)?;
            }
            Some(a_medias) if a_medias.a_medias() => {}
            _ => {
                let estado = self.preparar(catalogo, caja, ahora)?;
                self.cajas.insert(id.clone(), estado);
            }
        }
        self.en_juego = Some(EnJuego::Caja(id));
        self.cerrar_refuerzo(catalogo, ahora)?;
        Ok(Vec::new())
    }

    /// Deja una caja lista para empezarla: elige las variantes o la combinación.
    fn preparar(
        &mut self,
        catalogo: &Catalogo,
        caja: &Caja,
        ahora: u32,
    ) -> Result<EstadoCaja, ErrorNucleo> {
        if caja.clase == ClaseCaja::Taquilla {
            let caja = clasico::Caja::nueva(TIPO_TAQUILLA, &mut self.azar);
            return Ok(EstadoCaja::Taquilla(caja));
        }
        let mut fuentes: Vec<Fuente> = (0..caja.ranuras.len() as u8).map(Fuente::Ranura).collect();
        for (n, llave) in self.intercaladas(catalogo, caja).into_iter().enumerate() {
            // Repartidas: después de la segunda rueda, de la cuarta...
            let puesto = (3 * n + 2).min(fuentes.len());
            fuentes.insert(puesto, Fuente::Llave(llave));
        }
        let mut ruedas = Vec::new();
        for fuente in fuentes {
            ruedas.push(self.rueda_nueva(catalogo, Some(caja), fuente, ahora)?);
        }
        let mut ruedas = Ruedas::nuevas(ruedas);
        ruedas.repetida = self.abierta_alguna_vez(caja);
        Ok(EstadoCaja::Ruedas(ruedas))
    }

    fn rueda_nueva(
        &mut self,
        catalogo: &Catalogo,
        caja: Option<&Caja>,
        fuente: Fuente,
        ahora: u32,
    ) -> Result<EstadoRueda, ErrorNucleo> {
        let variante = self.elegir(catalogo, caja, &fuente, None, Preferencias::default())?;
        Ok(EstadoRueda::nueva(fuente, variante, ahora))
    }

    /// Las llaves de paradas anteriores que entran en esta caja (canon d.8). Si el distrito de alguna
    /// no se ha podido descargar, entra la siguiente: sin conexión, la caja se empieza igual.
    fn intercaladas(&mut self, catalogo: &Catalogo, caja: &Caja) -> Vec<ConceptoId> {
        let mut llaves = self.llaves_para_mezclar(catalogo, caja);
        llaves.retain(|id| catalogo.retos_de(id).is_ok());
        llaves.truncate(usize::from(caja.intercaladas));
        llaves
    }

    /// El archivo que falta para mezclar en una caja las ruedas que le tocan. Conviene descargarlo antes
    /// de empezarla, pero no es obligatorio.
    pub(super) fn falta_para_mezclar(
        &self,
        catalogo: &Catalogo,
        id: &CajaId,
        ahora: u32,
    ) -> Option<String> {
        let caja = catalogo.caja(id)?;
        if self.cajas.get(id).is_some_and(EstadoCaja::a_medias) {
            return None;
        }
        // Con el mismo azar que al empezarla: salen las mismas llaves.
        let mut copia = self.clone();
        copia.pasar_el_tiempo(ahora, true);
        let llaves = copia.llaves_para_mezclar(catalogo, caja);
        let suyas = llaves.iter().take(usize::from(caja.intercaladas));
        suyas
            .filter_map(|llave| match catalogo.retos_de(llave) {
                Err(ErrorNucleo::SinCargar { archivo }) => Some(archivo),
                _ => None,
            })
            .next()
    }

    /// Las que podrían entrar, primero las que más falta hacen. No depende de qué distritos estén
    /// cargados.
    fn llaves_para_mezclar(&mut self, catalogo: &Catalogo, caja: &Caja) -> Vec<ConceptoId> {
        let sin_mezclar = !self.juego.intercalado
            || caja.parada < PRIMERA_CON_INTERCALADAS
            // Los pasos de un montaje van seguidos.
            || matches!(caja.clase, ClaseCaja::Sala | ClaseCaja::Distrito);
        if sin_mezclar || caja.intercaladas == 0 || self.abierta_alguna_vez(caja) {
            return Vec::new();
        }
        let mut llaves: Vec<ConceptoId> = self
            .conceptos
            .iter()
            .filter(|(id, llave)| {
                CAJAS_INTERCALABLES.contains(&llave.caja)
                    && catalogo.parada_de(id).is_some_and(|p| p < caja.parada)
                    && catalogo.se_practica(id)
            })
            .map(|(id, _)| id.clone())
            .collect();
        // Al azar, pero primero las que ya tocan.
        self.azar.barajar(&mut llaves);
        let hoy = self.dia();
        ordenar_por(&mut llaves, |id| !self.conceptos[id].pide_repaso(hoy));
        llaves
    }

    pub(super) fn probar_combinacion(
        &mut self,
        catalogo: &Catalogo,
        id: CajaId,
        texto: &str,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let caja = buscar_caja(catalogo, &id)?;
        let taquilla = match self.cajas.get_mut(&id) {
            Some(EstadoCaja::Taquilla(taquilla))
                if self.en_juego == Some(EnJuego::Caja(id.clone()))
                    && taquilla.situacion() == Situacion::EnJuego =>
            {
                taquilla
            }
            _ => return Err(ErrorNucleo::CajaEquivocada(id.0)),
        };
        let mut eventos = match probar_en(taquilla, texto) {
            Ok(eventos) => eventos,
            Err(motivo) => return Ok(vec![Evento::CombinacionRechazada { motivo }]),
        };
        if taquilla.situacion() == Situacion::Abierta {
            let repetida = self.abierta_alguna_vez(caja);
            let monedas = match repetida {
                true => BOTIN_TAQUILLA / 4,
                false => BOTIN_TAQUILLA,
            };
            self.cobrar(monedas, 0, &mut eventos);
            self.anotar_apertura(catalogo, caja, None, false, &mut eventos);
        }
        Ok(eventos)
    }

    /// Todas las ruedas están alineadas: se cobra la bolsa con su prima y se abre la caja.
    pub(super) fn abrir_caja(
        &mut self,
        catalogo: &Catalogo,
        caja: &Caja,
        ruedas: &mut Ruedas,
        eventos: &mut Vec<Evento>,
    ) {
        let prima = match ruedas.repetida {
            true => 0,
            false => prima(ruedas.bolsa, ruedas.pilotos, self.juego.dificultad),
        };
        ruedas.cobro = Some(Cobro {
            bolsa: ruedas.bolsa,
            prima,
        });
        self.cobrar(ruedas.bolsa, prima, eventos);
        self.anotar_apertura(catalogo, caja, Some(ruedas), false, eventos);
    }

    /// Apunta que una caja se ha abierto y todo lo que trae: el oficio, el pestillo, la parada
    /// siguiente y el final. `ruedas` no hay en la taquilla ni en una caja escrita en el taller.
    pub(super) fn anotar_apertura(
        &mut self,
        catalogo: &Catalogo,
        caja: &Caja,
        ruedas: Option<&mut Ruedas>,
        escrita: bool,
        eventos: &mut Vec<Evento>,
    ) {
        let del_distrito = matches!(caja.clase, ClaseCaja::Distrito | ClaseCaja::Sala);
        let primera_vez = !self.abierta_alguna_vez(caja);
        let limpia = ruedas
            .as_ref()
            .is_none_or(|r| r.pilotos == 0 && !r.con_pistas());

        // Lo que se cuenta cada vez.
        let cuentas = &mut self.cuentas;
        cuentas.sumar(Medida::CajasAbiertas);
        if let Some(modo) = &self.sesion.modo_color {
            cuentas.anotar(Medida::ModosColorConCaja, modo.clone());
        }
        if let Some(ruedas) = &ruedas {
            if !ruedas.con_pistas() {
                cuentas.sumar(Medida::CajasSinPistas);
            }
            if ruedas.alarma_general {
                cuentas.sumar(Medida::CajasConAlarmaGeneral);
            }
            if ruedas.marcha == Marcha::Baja {
                cuentas.sumar(Medida::CajasConMarchaBaja);
            }
            if limpia && del_distrito {
                cuentas.sumar(Medida::CajasDelDistritoLimpias);
            }
        }
        if escrita && !self.escrita_alguna_vez(caja) {
            self.cuentas.sumar(Medida::CajasDelDistritoEscritas);
            self.progreso(caja.parada).escritas.insert(caja.id.clone());
        }
        self.hoy().cajas.push(caja.id.clone());
        eventos.push(match caja.clase {
            ClaseCaja::Distrito => Evento::CajaDistritoAbierta {
                parada: caja.parada,
            },
            _ => Evento::CajaAbierta {
                caja: caja.id.clone(),
            },
        });
        if !primera_vez {
            return;
        }

        // Lo que solo pasa la primera vez.
        let antes = self.paradas_abiertas(catalogo);
        let alarmas = ruedas.as_ref().map_or(0, |r| u32::from(r.pilotos));
        let progreso = self.progreso(caja.parada);
        progreso.cajas_abiertas.insert(caja.id.clone());
        progreso.alarmas += alarmas;
        let motivo = match del_distrito {
            true => MotivoOficio::CajaDelDistrito,
            false => MotivoOficio::Caja,
        };
        let mut oficio = self.ganar_oficio(motivo, motivo.puntos(), eventos);
        if caja.parada == Parada::Banco {
            self.abrir_en_el_banco(catalogo, caja, escrita, eventos);
        } else if caja.clase == ClaseCaja::Distrito {
            oficio += self.terminar_parada(caja.parada, eventos);
        }
        if let Some(ruedas) = ruedas {
            ruedas.oficio += oficio;
        }
        self.anunciar_paradas(catalogo, &antes, eventos);
    }

    /// Cuenta las paradas que se han abierto desde que solo lo estaban `antes`.
    pub(super) fn anunciar_paradas(
        &self,
        catalogo: &Catalogo,
        antes: &[Parada],
        eventos: &mut Vec<Evento>,
    ) {
        let abiertas = self.paradas_abiertas(catalogo).into_iter();
        eventos.extend(
            abiertas
                .filter(|parada| !antes.contains(parada))
                .map(|parada| Evento::ParadaAbierta { parada }),
        );
    }

    // -----------------------------------------------------------------------------------------
    // El taller
    // -----------------------------------------------------------------------------------------

    /// Lo que ha pasado en el taller de la app de escritorio.
    pub(super) fn del_taller(
        &mut self,
        catalogo: &Catalogo,
        informe: InformeTaller,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let mut eventos = Vec::new();
        match informe {
            InformeTaller::Preparado { .. } => {
                self.cuentas.anotar(Medida::Exploraciones, "taller");
            }
            InformeTaller::Etapa { etapa } => {
                self.cuentas.anotar(Medida::EtapasEjecutadas, etapa);
            }
            InformeTaller::Encargo { etapa, encargo } => {
                let suyo = format!("{etapa}/{encargo}");
                let hechos = self.cuentas.lista(Medida::Encargos);
                if hechos.is_none_or(|h| !h.contains(&suyo)) {
                    self.cuentas.anotar(Medida::Encargos, suyo);
                    self.cuentas.anotar(Medida::EtapasConEncargo, etapa);
                    self.cobrar(BOTIN_ENCARGO, 0, &mut eventos);
                    self.ganar_oficio(MotivoOficio::Taller, OFICIO_ENCARGO, &mut eventos);
                }
            }
            InformeTaller::Rubrica { medidas } => {
                let escrita = |fase: &str| self.fase_escrita(catalogo, fase);
                let fases = Fases {
                    cerradura: ["PF1", "PF2", "PF3", "PF4"].into_iter().all(escrita),
                    chivato: escrita("PF5"),
                };
                let rubrica = rubrica::calcular(&medidas, fases);
                if rubrica.orfebre {
                    self.cuentas.sumar(Medida::RubricasDeOro);
                }
                eventos.push(Evento::RubricaLista { rubrica });
            }
            InformeTaller::Escrito {
                superado: false, ..
            } => {}
            InformeTaller::Escrito {
                reto,
                pruebas_propias,
                impostores,
                ..
            } => {
                let pruebas = u32::from(pruebas_propias);
                self.escribir_caja(catalogo, &reto, pruebas, &mut eventos)?;
                if impostores == Some(true) {
                    self.cuentas.sumar(Medida::ImpostoresDescubiertos);
                }
            }
        }
        Ok(eventos)
    }

    /// ¿Se ha escrito en el taller esta fase del Banco Central?
    fn fase_escrita(&self, catalogo: &Catalogo, fase: &str) -> bool {
        let escritas = self.historia.paradas.get(&Parada::Banco);
        let mut cajas = catalogo.cajas().iter();
        cajas
            .find(|c| c.reto.as_ref().is_some_and(|r| r.0 == fase))
            .is_some_and(|caja| escritas.is_some_and(|p| p.escritas.contains(&caja.id)))
    }

    /// Se ha escrito el programa de una caja del distrito y pasa sus pruebas. Abre la caja igual que el
    /// montaje, sin pilotos y con el botín fijo.
    fn escribir_caja(
        &mut self,
        catalogo: &Catalogo,
        reto: &RetoId,
        pruebas: u32,
        eventos: &mut Vec<Evento>,
    ) -> Result<(), ErrorNucleo> {
        let caja = catalogo
            .cajas()
            .iter()
            .find(|c| c.reto.as_ref() == Some(reto))
            .ok_or_else(|| ErrorNucleo::CajaDesconocida(reto.0.clone()))?;
        if self.bloqueada(catalogo, caja) {
            return Err(ErrorNucleo::CajaBloqueada(caja.id.0.clone()));
        }
        if self.progreso(caja.parada).escritas.contains(&caja.id) {
            // Volver a escribirla está muy bien, pero ya se cobró.
            return Ok(());
        }
        let valor: u32 = (0..caja.ranuras.len() as u8)
            .map(|n| valor_de_la_rueda(caja, n))
            .sum();
        let por_pruebas = pruebas.min(PRUEBAS_CON_BOTIN) * BOTIN_POR_PRUEBA;
        let monedas = match self.abierta_alguna_vez(caja) {
            // Ya se había montado: como repetirla.
            true => valor / 4 + por_pruebas,
            false => valor + por_pruebas,
        };
        self.cobrar(monedas, 0, eventos);
        let motivo = MotivoOficio::Taller;
        let por_pruebas = (pruebas * OFICIO_POR_PRUEBA).min(TOPE_OFICIO_PRUEBAS);
        self.ganar_oficio(motivo, motivo.puntos() + por_pruebas, eventos);
        if caja.parada == LA_MAQUETA {
            let medida = Medida::PruebasPropiasPasadas;
            self.cuentas.sumar_varios(medida, pruebas);
        }
        if let Some(reto) = catalogo.reto(reto) {
            let como = (Desenlace::Limpio, true);
            let tocadas = &mut Mapa::new();
            self.registrar_reto(reto, (Origen::Historia, false), como, tocadas, eventos);
        }
        self.anotar_apertura(catalogo, caja, None, true, eventos);
        // Lo que quedara a medias del montaje ya no hace falta.
        self.cajas.remove(&caja.id);
        if self.en_juego == Some(EnJuego::Caja(caja.id.clone())) {
            self.en_juego = None;
        }
        Ok(())
    }

    /// Una parada se termina al abrir su caja del distrito. El prólogo no tiene pestillo.
    fn terminar_parada(&mut self, parada: Parada, eventos: &mut Vec<Evento>) -> u32 {
        let progreso = self.progreso(parada);
        progreso.terminada = true;
        let sin_alarmas = progreso.alarmas == 0;
        if parada != Parada::Numero(0) {
            eventos.push(Evento::PestilloRetirado {
                parada,
                dorado: false,
            });
            if sin_alarmas {
                self.cuentas.sumar(Medida::PestillosSinAlarmas);
            }
        }
        let motivo = MotivoOficio::Pestillo;
        self.ganar_oficio(motivo, motivo.puntos(), eventos)
    }

    /// El Banco Central: con todas sus fases abiertas se abre la cámara, y su caja del distrito es el
    /// reto final.
    fn abrir_en_el_banco(
        &mut self,
        catalogo: &Catalogo,
        caja: &Caja,
        escrita: bool,
        eventos: &mut Vec<Evento>,
    ) {
        let es_fase = |c: &Caja| c.parada == Parada::Banco && c.clase == ClaseCaja::Sala;
        let mut fases = catalogo.cajas().iter().filter(|c| es_fase(c));
        let abre = match caja.clase {
            ClaseCaja::Sala => fases.all(|fase| self.abierta_alguna_vez(fase)),
            clase => clase == ClaseCaja::Distrito,
        };
        if abre && !self.historia.camara_abierta {
            self.historia.camara_abierta = true;
            self.cobrar(BOTIN_CAMARA, 0, eventos);
            eventos.push(Evento::CamaraAbierta);
        }
        if caja.clase == ClaseCaja::Distrito {
            self.progreso(Parada::Banco).terminada = true;
            self.historia.final_superado = true;
            self.historia.final_escrito |= escrita;
            eventos.push(Evento::FinalSuperado);
        }
    }

    /// Un pestillo es dorado cuando todas las llaves de su distrito han estado pulidas alguna vez. Es
    /// para siempre.
    pub(super) fn dorar_pestillos(&mut self, catalogo: &Catalogo, eventos: &mut Vec<Evento>) {
        let candidatas: Vec<Parada> = self
            .historia
            .paradas
            .iter()
            .filter(|(parada, p)| {
                p.terminada && !p.dorado && !matches!(parada, Parada::Numero(0) | Parada::Banco)
            })
            .map(|(parada, _)| *parada)
            .collect();
        for parada in candidatas {
            if !self.todas_pulidas(catalogo.llaves_de(parada)) {
                continue;
            }
            self.progreso(parada).dorado = true;
            // Si se acaba de retirar, ya sale dorado.
            let recien = eventos.iter_mut().find_map(|e| match e {
                Evento::PestilloRetirado { parada: p, dorado } if *p == parada => Some(dorado),
                _ => None,
            });
            match recien {
                Some(dorado) => *dorado = true,
                None => eventos.push(Evento::PestilloDorado { parada }),
            }
        }
    }

    /// ¿Han estado pulidas alguna vez? Una lista vacía no cuenta.
    pub(super) fn todas_pulidas(&self, llaves: Vec<&ConceptoId>) -> bool {
        !llaves.is_empty()
            && llaves.iter().all(|id| {
                self.conceptos
                    .get(id)
                    .is_some_and(|l| l.pulida_el.is_some())
            })
    }

    // -----------------------------------------------------------------------------------------
    // Qué se puede jugar
    // -----------------------------------------------------------------------------------------

    pub(super) fn abierta_alguna_vez(&self, caja: &Caja) -> bool {
        self.historia
            .paradas
            .get(&caja.parada)
            .is_some_and(|p| p.cajas_abiertas.contains(&caja.id))
    }

    pub(super) fn escrita_alguna_vez(&self, caja: &Caja) -> bool {
        self.historia
            .paradas
            .get(&caja.parada)
            .is_some_and(|p| p.escritas.contains(&caja.id))
    }

    /// Una parada se abre al terminar las que tiene delante, o al convalidarlas (canon c.4).
    pub(super) fn parada_abierta(&self, catalogo: &Catalogo, parada: Parada) -> bool {
        // Al Banco Central se entra con los pestillos retirados: convalidar no basta.
        let pasa = |p: &Parada| {
            self.historia
                .paradas
                .get(p)
                .is_some_and(|p| p.terminada || (p.convalidada && parada != Parada::Banco))
        };
        catalogo
            .distrito(parada)
            .is_none_or(|d| d.tras.iter().all(pasa))
    }

    pub(super) fn paradas_abiertas(&self, catalogo: &Catalogo) -> Vec<Parada> {
        catalogo
            .indice()
            .distritos
            .iter()
            .map(|d| d.parada)
            .filter(|p| self.parada_abierta(catalogo, *p))
            .collect()
    }

    pub(super) fn terminada(&self, parada: Parada) -> bool {
        self.historia
            .paradas
            .get(&parada)
            .is_some_and(|p| p.terminada)
    }

    /// Cada caja abre la siguiente de su parada (canon d.2). La blindada es opcional: no cierra el
    /// paso a nadie. Con el examen de acceso aprobado, o con la parada convalidada, la caja del
    /// distrito no espera a las demás.
    pub(super) fn bloqueada(&self, catalogo: &Catalogo, caja: &Caja) -> bool {
        let sin_esperar = matches!(caja.clase, ClaseCaja::Distrito | ClaseCaja::Sala)
            && self
                .historia
                .paradas
                .get(&caja.parada)
                .is_some_and(|p| p.examen || p.convalidada);
        let falta_una_anterior = || {
            catalogo
                .cajas()
                .iter()
                .take_while(|c| c.id != caja.id)
                .filter(|c| c.parada == caja.parada && c.clase.es_obligatoria())
                .any(|anterior| !self.abierta_alguna_vez(anterior))
        };
        !self.parada_abierta(catalogo, caja.parada) || (!sin_esperar && falta_una_anterior())
    }

    /// Cómo están las cerraduras de una parada para quien juega. Sin ajuste automático, normales.
    pub(super) fn zona(&self, parada: Parada) -> Zona {
        match self.historia.paradas.get(&parada) {
            Some(progreso) if self.juego.ajuste_automatico => zona(&progreso.ultimas),
            _ => Zona::Normales,
        }
    }

    /// Apunta una rueda de la historia para el ajuste automático y para el examen de acceso.
    pub(super) fn apuntar_para_la_zona(
        &mut self,
        catalogo: &Catalogo,
        caja: &Caja,
        bien: bool,
        eventos: &mut Vec<Evento>,
    ) {
        let antes = self.zona(caja.parada);
        let de_las_primeras = catalogo
            .cajas()
            .iter()
            .filter(|c| c.parada == caja.parada && !c.ranuras.is_empty())
            .take(CAJAS_DEL_EXAMEN)
            .any(|c| c.id == caja.id);
        let progreso = self.progreso(caja.parada);
        super::cuentas::anadir_con_limite(&mut progreso.ultimas, bien, VENTANA_DE_ZONA);
        if de_las_primeras {
            progreso.primeras.0 += 1;
            progreso.primeras.1 += u32::from(bien);
        }
        let zona = self.zona(caja.parada);
        if zona != antes {
            let parada = caja.parada;
            eventos.push(Evento::AjusteCerraduras { parada, zona });
        }
    }

    /// Las dos primeras cajas han ido tan bien que se ofrece saltarse las demás. Un intento al día, y el que se
    /// ha dejado a medias se puede seguir.
    pub(super) fn se_ofrece_el_examen(&self, catalogo: &Catalogo, parada: Parada) -> bool {
        let Some(progreso) = self.historia.paradas.get(&parada) else {
            return false;
        };
        let hecho_hoy = self
            .ronda_de_hoy(&Asunto::ExamenDeAcceso { parada })
            .is_some_and(|r| r.terminada);
        let (jugadas, bien) = progreso.primeras;
        let primeras_abiertas = catalogo
            .cajas()
            .iter()
            .filter(|c| c.parada == parada && !c.ranuras.is_empty())
            .take(CAJAS_DEL_EXAMEN)
            .all(|c| progreso.cajas_abiertas.contains(&c.id));
        let queda_alguna = catalogo.cajas().iter().any(|c| {
            c.parada == parada
                && matches!(c.clase, ClaseCaja::Hucha | ClaseCaja::CajaFuerte)
                && !progreso.cajas_abiertas.contains(&c.id)
        });
        !progreso.examen
            && !hecho_hoy
            && !progreso.terminada
            && parada != Parada::Numero(0)
            && primeras_abiertas
            && queda_alguna
            && bien * 100 > jugadas * ACIERTO_DEL_EXAMEN
    }

    /// La prueba de acceso: antes de empezar la primera caja, un intento al día. La que se ha dejado a medias se
    /// puede seguir.
    pub(super) fn se_puede_la_prueba(&self, catalogo: &Catalogo, parada: Parada) -> bool {
        let sin_empezar = !self
            .cajas
            .keys()
            .any(|id| catalogo.caja(id).is_some_and(|c| c.parada == parada));
        let a_medias = self
            .ronda_de_hoy(&Asunto::PruebaDeAcceso { parada })
            .is_some_and(|r| !r.terminada);
        let sin_gastar =
            |p: &ProgresoParada| a_medias || p.dia_prueba != Some(self.reloj.dia_actual);
        let progreso = self.historia.paradas.get(&parada);
        !matches!(parada, Parada::Numero(0) | Parada::Banco)
            && self.parada_abierta(catalogo, parada)
            && sin_empezar
            && progreso.is_none_or(|p| !p.convalidada && sin_gastar(p))
    }
}
