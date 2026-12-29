//! Las rondas: las cajas que no son de la historia (canon d.10). El repaso, el golpe del día, la mesa
//! de trabajo, la ronda del sereno, la revisión del Jefe y las pruebas de acceso.
//!
//! Aquí se decide con qué llaves se arma cada una y qué pasa al terminarla. Lo que pasa en medio es de
//! `cerradura`, como en cualquier otra caja.
//!
//! **Rust que se ve aquí:** `std::mem::replace` pone en la partida otro azar mientras se prepara el
//! golpe del día, y devuelve el que había para dejarlo después como estaba (parada 6).

use crate::mapa::{Conjunto, ordenar, ordenar_por};

use serde::Serialize;

use super::cerradura::{Mesa, Preferencias, comprobar_ruedas};
use super::{EnJuego, Partida};
use crate::acciones::{Asunto, Evento, FiltroRepaso};
use crate::ajustes::TiempoContrarreloj;
use crate::azar::Azar;
use crate::contenido::{Catalogo, ConceptoId, Medida, Nivel, Parada, Reto, RetoId, TipoReto};
use crate::dominio::llaves_de_hoy;
use crate::error::ErrorNucleo;
use crate::oficio::MotivoOficio;
use crate::ruedas::{Cobro, EstadoRueda, Fuente, Ruedas};
use crate::vista::MarcaContrarreloj;

/// Lo que se cobra al terminar.
const BOTIN_TRABAJITO: u32 = 20;
const BOTIN_FIN_DEL_GOLPE: u32 = 30;

const RUEDAS_PUESTA_AL_DIA: usize = 5;
const RUEDAS_GOLPE: usize = 5;
const RUEDAS_PRUEBA: usize = 8;
const RUEDAS_EXAMEN: usize = 5;
const RUEDAS_CONTRARRELOJ: usize = 10;
/// Las ruedas de la parada en curso que se añaden al repaso.
const NUEVAS_EN_EL_REPASO: usize = 2;
const RUEDAS_POR_LLAVE_FLOJA: usize = 2;
/// Las de estas cajas de Leitner son «flojas» para el Jefe.
const CAJA_FLOJA: u8 = 1;
pub(super) const LLAVES_PARA_EL_CONTRARRELOJ: u32 = 10;
/// Volver después de tantos días tiene su insignia.
const AUSENCIA_LARGA: u32 = 14;
const SELLOS: u8 = 40;
/// Aciertos para «Sereno de oficio», con el tiempo justo.
const RONDA_REDONDA: u8 = 9;
/// Las últimas preguntas que se recuerdan en la mesa de trabajo para no repetirlas.
const PREGUNTAS_RECIENTES: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ClaseRonda {
    Repaso,
    PuestaAlDia,
    GolpeDelDia,
    Practica,
    Contrarreloj,
    Revision,
    PruebaDeAcceso,
    ExamenDeAcceso,
}
json::nombres! {
    ClaseRonda {
        Repaso, PuestaAlDia, GolpeDelDia, Practica, Contrarreloj, Revision, PruebaDeAcceso,
        ExamenDeAcceso
    }
}

impl ClaseRonda {
    /// Sin los detalles: un repaso es de la misma clase con cualquier filtro.
    pub fn de(asunto: &Asunto) -> ClaseRonda {
        match asunto {
            Asunto::Repaso { .. } => ClaseRonda::Repaso,
            Asunto::PuestaAlDia => ClaseRonda::PuestaAlDia,
            Asunto::GolpeDelDia => ClaseRonda::GolpeDelDia,
            Asunto::Practica { .. } | Asunto::PracticaDeParada { .. } => ClaseRonda::Practica,
            Asunto::Contrarreloj => ClaseRonda::Contrarreloj,
            Asunto::Revision { .. } => ClaseRonda::Revision,
            Asunto::PruebaDeAcceso { .. } => ClaseRonda::PruebaDeAcceso,
            Asunto::ExamenDeAcceso { .. } => ClaseRonda::ExamenDeAcceso,
        }
    }
}

/// Una ronda empezada, o la última que se terminó de su clase.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(super) struct Ronda {
    pub asunto: Asunto,
    /// El día en que se empezó.
    pub dia: u32,
    pub ruedas: Ruedas,
    pub terminada: bool,
    /// En la mesa de trabajo las ruedas no se acumulan: aquí se cuentan las de las vueltas anteriores
    /// y, de esas, las acertadas a la primera.
    pub hechas: (u32, u32),
    /// En el contrarreloj, el tiempo con el que se juega y lo que se va tardando.
    pub tiempo: TiempoContrarreloj,
    pub tardado_ms: u32,
}
json::campos! { Ronda { asunto, dia, ruedas, terminada; hechas, tiempo, tardado_ms } }

/// Una rueda por preparar: su llave y, si tiene que ser una en concreto, su pregunta.
type PorPreparar = (ConceptoId, Option<RetoId>);

impl Partida {
    pub(super) fn empezar_ronda(
        &mut self,
        catalogo: &Catalogo,
        asunto: Asunto,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let clase = ClaseRonda::de(&asunto);
        let en_juego = EnJuego::de(&asunto);
        let hoy = self.dia();
        let sigue = self.ronda_de_hoy(&asunto).filter(|r| !r.terminada);
        if let Some(ronda) = sigue {
            comprobar_ruedas(catalogo, &ronda.ruedas)?;
        } else {
            // El golpe del día sale de la fecha y de la partida, no de lo que se haya jugado antes.
            let azar = (clase == ClaseRonda::GolpeDelDia).then(|| {
                let suyo = Azar::desde_semilla(mezclar(&self.id, hoy));
                std::mem::replace(&mut self.azar, suyo)
            });
            let llaves = self.llaves_para(catalogo, &asunto)?;
            let ruedas = self.preparar_ruedas(catalogo, clase, llaves, ahora)?;
            if let Some(azar) = azar {
                self.azar = azar;
            }
            let ronda = Ronda {
                asunto,
                dia: hoy,
                ruedas,
                terminada: false,
                hechas: (0, 0),
                tiempo: self.juego.contrarreloj_tiempo,
                tardado_ms: 0,
            };
            self.rondas.insert(clase, ronda);
        }
        self.en_juego = Some(en_juego);
        self.cerrar_refuerzo(catalogo, ahora)?;
        Ok(Vec::new())
    }

    /// La ronda empezada hoy con este mismo asunto, si es la última de su clase.
    pub(super) fn ronda_de_hoy(&self, asunto: &Asunto) -> Option<&Ronda> {
        self.rondas
            .get(&ClaseRonda::de(asunto))
            .filter(|r| r.asunto == *asunto && r.dia == self.dia())
    }

    fn preparar_ruedas(
        &mut self,
        catalogo: &Catalogo,
        clase: ClaseRonda,
        llaves: Vec<PorPreparar>,
        ahora: u32,
    ) -> Result<Ruedas, ErrorNucleo> {
        let preferencias = Preferencias {
            clase: Some(clase),
            ..Preferencias::default()
        };
        let mut ruedas: Vec<EstadoRueda> = Vec::new();
        for (llave, pregunta) in llaves {
            let fuente = Fuente::Llave(llave);
            // Si la llave sale dos veces, que no sea con la misma pregunta.
            let anterior = ruedas.iter().filter(|r| r.fuente == fuente);
            let anterior = anterior.cloned().reduce(|mut juntas, otra| {
                juntas.poner_variante((otra.variante, otra.baraja), ahora);
                juntas
            });
            let (elegida, baraja) =
                self.elegir(catalogo, None, &fuente, anterior.as_ref(), preferencias)?;
            let variante = pregunta.unwrap_or(elegida);
            ruedas.push(EstadoRueda::nueva(fuente, (variante, baraja), ahora));
        }
        Ok(Ruedas::nuevas(ruedas))
    }

    // -----------------------------------------------------------------------------------------
    // Con qué llaves se arma cada una
    // -----------------------------------------------------------------------------------------

    fn llaves_para(
        &mut self,
        catalogo: &Catalogo,
        asunto: &Asunto,
    ) -> Result<Vec<PorPreparar>, ErrorNucleo> {
        let no = |motivo| Err(ErrorNucleo::NoPermitido(motivo));
        let hoy = self.dia();
        let llaves = match asunto {
            Asunto::Repaso { filtro } => {
                let mut llaves = self.llaves_del_repaso(catalogo, filtro);
                if llaves.is_empty() {
                    return no("Ninguna llave pide repaso.");
                }
                if *filtro == FiltroRepaso::Todo && self.juego.repaso_nuevas {
                    let nuevas = self.de_la_parada_en_curso(catalogo, &llaves);
                    let caben = Catalogo::MAX_RUEDAS - llaves.len();
                    llaves.extend(nuevas.into_iter().take(caben.min(NUEVAS_EN_EL_REPASO)));
                }
                intercalar(catalogo, llaves)
            }
            Asunto::PuestaAlDia => {
                if self.reloj.ausencia.is_none() {
                    return no("La puesta al día es para después de una semana sin jugar.");
                }
                let mut llaves = self.vencidas(catalogo);
                ordenar_por(&mut llaves, |id| u32::MAX - self.conceptos[id].retraso(hoy));
                llaves.truncate(RUEDAS_PUESTA_AL_DIA);
                if llaves.is_empty() {
                    return no("Ninguna llave pide repaso.");
                }
                intercalar(catalogo, llaves)
            }
            Asunto::GolpeDelDia => return self.llaves_del_golpe(catalogo),
            Asunto::Practica { .. } | Asunto::PracticaDeParada { .. } => {
                let llaves = self.llaves_de_la_mesa(catalogo, asunto, &[]);
                if llaves.is_empty() {
                    return no("Solo se practica con llaves talladas.");
                }
                llaves
            }
            Asunto::Contrarreloj => {
                if !self.juego.contrarreloj {
                    return no("La ronda del sereno se enciende en los ajustes.");
                }
                if self.pulidas_alguna_vez() < LLAVES_PARA_EL_CONTRARRELOJ {
                    return no("La ronda del sereno pide 10 llaves pulidas.");
                }
                let mut llaves = Vec::new();
                for (id, llave) in &self.conceptos {
                    if llave.pulida_el.is_some()
                        && catalogo.se_practica(id)
                        && catalogo.retos_de(id)?.into_iter().any(rapido)
                    {
                        llaves.push(id.clone());
                    }
                }
                self.azar.barajar(&mut llaves);
                dar_vueltas(llaves, RUEDAS_CONTRARRELOJ)
            }
            Asunto::Revision { parada } => {
                let flojas = self.flojas(catalogo, *parada);
                if !self.parada_abierta(catalogo, *parada) || flojas.is_empty() {
                    return no("No hay ninguna llave floja que revisar.");
                }
                let cuantas = (flojas.len() * RUEDAS_POR_LLAVE_FLOJA).min(Catalogo::MAX_RUEDAS);
                dar_vueltas(flojas, cuantas)
            }
            Asunto::PruebaDeAcceso { parada } => {
                if !self.se_puede_la_prueba(catalogo, *parada) {
                    return no("Ahora no se puede hacer la prueba de acceso de esta parada.");
                }
                self.llaves_del_examen(catalogo, *parada, RUEDAS_PRUEBA, Nivel::N2)
            }
            Asunto::ExamenDeAcceso { parada } => {
                if !self.se_ofrece_el_examen(catalogo, *parada) {
                    return no("Ahora no se puede hacer el examen de acceso de esta parada.");
                }
                self.llaves_del_examen(catalogo, *parada, RUEDAS_EXAMEN, Nivel::N3)
            }
        };
        if llaves.is_empty() {
            return no("Todavía no hay ruedas para esto.");
        }
        Ok(llaves.into_iter().map(|llave| (llave, None)).collect())
    }

    /// ¿Se puede poner en la mesa de trabajo? Tallada y con preguntas: hay alguna que no las tiene.
    pub(super) fn va_a_la_mesa(&self, catalogo: &Catalogo, llave: &ConceptoId) -> bool {
        let tallada = self.conceptos.get(llave).is_some_and(|l| l.aciertos > 0);
        tallada && catalogo.se_practica(llave)
    }

    /// Las llaves de una vuelta a la mesa de trabajo, mezcladas. `antes` son las de la vuelta anterior, con
    /// la que se acaba de jugar al final: delante van las que se quedaron fuera, y esa no sale dos veces
    /// seguidas si hay otra.
    fn llaves_de_la_mesa(
        &mut self,
        catalogo: &Catalogo,
        asunto: &Asunto,
        antes: &[ConceptoId],
    ) -> Vec<ConceptoId> {
        let elegidas = match asunto {
            Asunto::Practica { concepto } => vec![concepto],
            Asunto::PracticaDeParada { parada } => catalogo.llaves_de(*parada),
            _ => Vec::new(),
        };
        let mut llaves: Vec<ConceptoId> = elegidas
            .into_iter()
            .filter(|id| self.va_a_la_mesa(catalogo, id))
            .cloned()
            .collect();
        self.azar.barajar(&mut llaves);
        ordenar_por(&mut llaves, |id| antes.contains(id));
        llaves.truncate(Catalogo::MAX_RUEDAS);
        if llaves.len() > 1 && llaves.first() == antes.last() {
            llaves.rotate_left(1);
        }
        llaves
    }

    /// Todas las que tocan hoy y se pueden preguntar, en el orden del repaso.
    pub(super) fn vencidas(&self, catalogo: &Catalogo) -> Vec<ConceptoId> {
        llaves_de_hoy(&self.conceptos, self.dia())
            .into_iter()
            .filter(|id| catalogo.se_practica(id))
            .cloned()
            .collect()
    }

    /// Las que entran en el repaso de hoy.
    pub(super) fn llaves_del_repaso(
        &self,
        catalogo: &Catalogo,
        filtro: &FiltroRepaso,
    ) -> Vec<ConceptoId> {
        let entra = |id: &ConceptoId| match filtro {
            FiltroRepaso::Todo => true,
            FiltroRepaso::Parada { parada } => catalogo.parada_de(id) == Some(*parada),
            FiltroRepaso::Llave { concepto } => id == concepto,
        };
        let limite = usize::from(self.juego.limite_repaso).min(Catalogo::MAX_RUEDAS);
        let vencidas = self.vencidas(catalogo).into_iter().filter(entra);
        vencidas.take(limite).collect()
    }

    /// Llaves de la parada en curso que ya se han visto y no están en `menos`. Primero las más verdes.
    fn de_la_parada_en_curso(&self, catalogo: &Catalogo, menos: &[ConceptoId]) -> Vec<ConceptoId> {
        let Some(parada) = self.parada_en_curso(catalogo) else {
            return Vec::new();
        };
        let mut llaves: Vec<(u8, &ConceptoId)> = self
            .conceptos
            .iter()
            .filter(|(id, l)| {
                l.caja > 0
                    && !menos.contains(id)
                    && catalogo.se_practica(id)
                    && catalogo.parada_de(id) == Some(parada)
            })
            .map(|(id, l)| (l.caja, id))
            .collect();
        ordenar(&mut llaves);
        llaves.into_iter().map(|(_, id)| id.clone()).collect()
    }

    /// Las llaves de una parada que el Jefe repasaría antes de su caja del distrito.
    pub(super) fn flojas(&self, catalogo: &Catalogo, parada: Parada) -> Vec<ConceptoId> {
        let caja = |id: &ConceptoId| self.conceptos.get(id).map_or(0, |l| l.caja);
        catalogo
            .llaves_de(parada)
            .into_iter()
            .filter(|id| caja(id) <= CAJA_FLOJA && catalogo.se_practica(id))
            .cloned()
            .collect()
    }

    /// Las llaves de una prueba o de un examen, al azar. Delante van las que tienen ruedas de la dificultad que
    /// pide (`nivel` o más): si salieran las otras, el examen sería más fácil un día que otro.
    fn llaves_del_examen(
        &mut self,
        catalogo: &Catalogo,
        parada: Parada,
        cuantas: usize,
        nivel: Nivel,
    ) -> Vec<ConceptoId> {
        // Un intento al día: empezar ya lo gasta, porque las preguntas se ven.
        self.progreso(parada).dia_prueba = Some(self.reloj.dia_actual);
        let mut llaves: Vec<ConceptoId> = catalogo
            .llaves_de(parada)
            .into_iter()
            .filter(|id| catalogo.se_practica(id))
            .cloned()
            .collect();
        self.azar.barajar(&mut llaves);
        let (mut llaves, faciles): (Vec<_>, Vec<_>) = llaves.into_iter().partition(|id| {
            let mut ranuras = catalogo.ranuras_de(id);
            ranuras.any(|(caja, ranura)| caja.parada == parada && ranura.nivel >= nivel)
        });
        llaves.extend(faciles);
        dar_vueltas(llaves, cuantas)
    }

    /// Dos llaves que piden repaso (o las que hace más que no salen), dos de la parada en curso y una
    /// rareza del Escribano.
    fn llaves_del_golpe(&mut self, catalogo: &Catalogo) -> Result<Vec<PorPreparar>, ErrorNucleo> {
        if !self.golpe_abierto() {
            return Err(ErrorNucleo::NoPermitido(
                "El golpe del día se abre al terminar la primera parada.",
            ));
        }
        if self.golpe_hecho() {
            return Err(ErrorNucleo::NoPermitido("El golpe de hoy ya está hecho."));
        }
        let mut llaves = self.vencidas(catalogo);
        let mut vistas: Vec<(u32, &ConceptoId)> = self
            .conceptos
            .iter()
            .filter(|(id, l)| l.caja > 0 && catalogo.se_practica(id))
            .map(|(id, l)| (l.historial.last().map_or(0, |a| a.dia), id))
            .collect();
        ordenar(&mut vistas);
        llaves.extend(vistas.iter().map(|(_, id)| (*id).clone()));
        let mut puestas = Conjunto::new();
        llaves.retain(|id| puestas.insert(id.clone()));

        let rareza = self.rareza(catalogo);
        let mut elegidas: Vec<ConceptoId> = Vec::new();
        elegidas.extend(rareza.iter().map(|(llave, _)| llave.clone()));
        let sin_repetir = |elegidas: &mut Vec<ConceptoId>, de: Vec<ConceptoId>, cuantas| {
            let nuevas: Vec<_> = de.into_iter().filter(|l| !elegidas.contains(l)).collect();
            elegidas.extend(nuevas.into_iter().take(cuantas));
        };
        sin_repetir(&mut elegidas, llaves.clone(), 2);
        let mut en_curso = self.de_la_parada_en_curso(catalogo, &elegidas);
        self.azar.barajar(&mut en_curso);
        sin_repetir(&mut elegidas, en_curso, 2);
        let faltan = RUEDAS_GOLPE.saturating_sub(elegidas.len());
        sin_repetir(&mut elegidas, llaves, faltan);
        // La rareza va la última: es el remate.
        let ruedas = elegidas.split_off(usize::from(rareza.is_some()));
        let ruedas = intercalar(catalogo, ruedas).into_iter().map(|l| (l, None));
        Ok(ruedas
            .chain(rareza.map(|(llave, reto)| (llave, Some(reto))))
            .collect())
    }

    /// Una de las rarezas que ya se pueden entender: su llave está tallada.
    fn rareza(&mut self, catalogo: &Catalogo) -> Option<(ConceptoId, RetoId)> {
        let ranuras = || catalogo.cajas().iter().flat_map(|c| &c.ranuras);
        let posibles: Vec<(ConceptoId, RetoId)> = catalogo
            .indice()
            .rarezas
            .iter()
            .filter_map(|reto| {
                let ranura = ranuras().find(|r| r.variantes.contains(reto))?;
                let llave = self.conceptos.get(&ranura.concepto)?;
                (llave.aciertos > 0 && catalogo.se_practica(&ranura.concepto))
                    .then(|| (ranura.concepto.clone(), reto.clone()))
            })
            .collect();
        (!posibles.is_empty()).then(|| self.azar.elegir(&posibles).clone())
    }

    pub(super) fn golpe_abierto(&self) -> bool {
        self.terminada(Parada::Numero(1))
    }

    pub(super) fn golpe_hecho(&self) -> bool {
        self.rondas
            .get(&ClaseRonda::GolpeDelDia)
            .is_some_and(|r| r.terminada && r.dia == self.dia())
    }

    pub(super) fn pulidas_alguna_vez(&self) -> u32 {
        let pulidas = self.conceptos.values().filter(|l| l.pulida_el.is_some());
        pulidas.count() as u32
    }

    // -----------------------------------------------------------------------------------------
    // El sereno
    // -----------------------------------------------------------------------------------------

    /// En el contrarreloj, ¿ha llegado a tiempo? En lo demás no hay prisa.
    pub(super) fn a_tiempo(&mut self, mesa: &Mesa, tiempo_ms: u32) -> bool {
        if mesa.clase != Some(ClaseRonda::Contrarreloj) {
            return true;
        }
        let Some(ronda) = self.rondas.get_mut(&ClaseRonda::Contrarreloj) else {
            return true;
        };
        let limite = limite_ms(mesa.reto, ronda.tiempo);
        ronda.tardado_ms = ronda.tardado_ms.saturating_add(tiempo_ms.min(limite));
        tiempo_ms <= limite
    }

    // -----------------------------------------------------------------------------------------
    // Terminar
    // -----------------------------------------------------------------------------------------

    /// Ya no queda ninguna rueda. En la mesa de trabajo empieza otra vuelta: solo termina al dejarla.
    pub(super) fn acabar_ronda(
        &mut self,
        mesa: &mut Mesa,
        clase: ClaseRonda,
        ahora: u32,
        eventos: &mut Vec<Evento>,
    ) -> Result<(), ErrorNucleo> {
        if clase == ClaseRonda::Practica {
            return self.otra_vuelta(mesa, ahora);
        }
        let (catalogo, ruedas) = (mesa.catalogo, &mut mesa.ruedas);
        let aciertos = a_la_primera(ruedas);
        let Some(ronda) = self.rondas.get_mut(&clase) else {
            return Ok(());
        };
        ronda.terminada = true;
        let (tiempo, tardado_ms) = (ronda.tiempo, ronda.tardado_ms);
        let asunto = ronda.asunto.clone();
        let total = ruedas.total();
        eventos.push(Evento::RondaTerminada { aciertos, total });

        let mut premio = (0, None);
        match asunto {
            Asunto::Repaso { .. } | Asunto::PuestaAlDia => {
                if clase == ClaseRonda::PuestaAlDia
                    && self.reloj.ausencia.take() >= Some(AUSENCIA_LARGA)
                {
                    self.cuentas.sumar(Medida::PuestasAlDiaLargas);
                }
                self.cuentas.sumar(Medida::RepasosTerminados);
                let hoy = self.hoy();
                hoy.repasos += 1;
                // Uno al día: si no, repasar llave por llave daría un premio por cada una.
                if hoy.repasos == 1 {
                    premio = (BOTIN_TRABAJITO, Some(MotivoOficio::TrabajitoDeLaNoche));
                }
            }
            Asunto::GolpeDelDia => {
                self.hoy().golpe_del_dia = true;
                self.cuentas.sumar(Medida::GolpesDelDia);
                premio = (BOTIN_FIN_DEL_GOLPE, Some(MotivoOficio::GolpeDelDia));
                let sello = self.pegar_sello();
                eventos.push(Evento::SelloPegado { sello });
            }
            Asunto::Contrarreloj => {
                self.cuentas.sumar(Medida::RondasDelSereno);
                if aciertos >= RONDA_REDONDA && tiempo == TiempoContrarreloj::Justo {
                    self.cuentas.sumar(Medida::RondasDelSerenoRedondas);
                }
                self.apuntar_marca(MarcaContrarreloj {
                    tiempo,
                    aciertos,
                    tardado_ms,
                });
            }
            Asunto::PruebaDeAcceso { parada } | Asunto::ExamenDeAcceso { parada } => {
                // Se admite un fallo.
                if aciertos + 1 >= total {
                    self.aprobar(catalogo, clase, parada, ruedas, eventos);
                }
            }
            Asunto::Revision { .. } | Asunto::Practica { .. } | Asunto::PracticaDeParada { .. } => {
            }
        }
        let (monedas, motivo) = premio;
        self.cobrar(monedas, 0, eventos);
        if let Some(motivo) = motivo {
            ruedas.oficio += self.ganar_oficio(motivo, motivo.puntos(), eventos);
        }
        ruedas.cobro = Some(Cobro {
            bolsa: ruedas.bolsa,
            prima: monedas,
        });
        Ok(())
    }

    /// Otra vuelta a la mesa de trabajo: una rueda por llave, sin repetir las últimas preguntas.
    fn otra_vuelta(&mut self, mesa: &mut Mesa, ahora: u32) -> Result<(), ErrorNucleo> {
        let (catalogo, clase) = (mesa.catalogo, ClaseRonda::Practica);
        let Some(ronda) = self.rondas.get_mut(&clase) else {
            return Ok(());
        };
        ronda.hechas.0 += u32::from(mesa.ruedas.total());
        ronda.hechas.1 += u32::from(a_la_primera(&mesa.ruedas));
        let asunto = ronda.asunto.clone();

        let ultima = usize::from(mesa.numero);
        let mut anteriores = std::mem::take(&mut mesa.ruedas.ruedas);
        // Una fallada vuelve más tarde: la última que se ha jugado no siempre es la última de la lista.
        if ultima < anteriores.len() {
            let rueda = anteriores.remove(ultima);
            anteriores.push(rueda);
        }
        let antes: Vec<ConceptoId> = anteriores
            .iter()
            .filter_map(|r| match &r.fuente {
                Fuente::Llave(llave) => Some(llave.clone()),
                Fuente::Ranura(_) => None,
            })
            .collect();

        let preferencias = Preferencias {
            clase: Some(clase),
            ..Preferencias::default()
        };
        let mut ruedas = Vec::new();
        for llave in self.llaves_de_la_mesa(catalogo, &asunto, &antes) {
            let fuente = Fuente::Llave(llave);
            let mut anterior = anteriores.iter_mut().find(|r| r.fuente == fuente);
            if let Some(anterior) = &mut anterior {
                let sobran = anterior.vistas.len().saturating_sub(PREGUNTAS_RECIENTES);
                anterior.vistas.drain(..sobran);
            }
            let otra = self.elegir(catalogo, None, &fuente, anterior.as_deref(), preferencias)?;
            let mut rueda = EstadoRueda::nueva(fuente, otra.clone(), ahora);
            if let Some(anterior) = anterior {
                rueda.vistas = std::mem::take(&mut anterior.vistas);
                rueda.poner_variante(otra, ahora);
            }
            ruedas.push(rueda);
        }
        let mut otras = Ruedas::nuevas(ruedas);
        otras.oficio = mesa.ruedas.oficio;
        otras.llaves = std::mem::take(&mut mesa.ruedas.llaves);
        mesa.ruedas = otras;
        Ok(())
    }

    fn aprobar(
        &mut self,
        catalogo: &Catalogo,
        clase: ClaseRonda,
        parada: Parada,
        ruedas: &Ruedas,
        eventos: &mut Vec<Evento>,
    ) {
        let abiertas = self.paradas_abiertas(catalogo);
        let progreso = self.progreso(parada);
        match clase {
            ClaseRonda::PruebaDeAcceso => progreso.convalidada = true,
            _ => progreso.examen = true,
        }
        self.cuentas.sumar(Medida::AccesosAprobados);
        eventos.push(Evento::AccesoAprobado { parada });
        let hoy = self.dia();
        for rueda in ruedas.ruedas.iter().filter(|r| r.alineada) {
            if let Fuente::Llave(id) = &rueda.fuente {
                let llave = self.conceptos.get_or_default(id.clone());
                let antes = (llave.talla(), llave.dientes());
                llave.convalidar(hoy);
                if antes != (llave.talla(), llave.dientes()) {
                    eventos.push(Evento::LlaveCambia {
                        concepto: id.clone(),
                        talla: llave.talla(),
                        dientes: llave.dientes(),
                        oxido: llave.oxido(hoy),
                    });
                }
            }
        }
        self.anunciar_paradas(catalogo, &abiertas, eventos);
    }

    /// Uno de los 40, sin repetir. Con el álbum lleno empieza la segunda tirada, en otra tinta.
    fn pegar_sello(&mut self) -> u8 {
        let sellos = &mut self.coleccion.sellos;
        let de_antes = sellos.len() / usize::from(SELLOS) * usize::from(SELLOS);
        let faltan: Vec<u8> = (1..=SELLOS)
            .filter(|s| !sellos[de_antes..].contains(s))
            .collect();
        let sello = *self.azar.elegir(&faltan);
        sellos.push(sello);
        sello
    }

    fn apuntar_marca(&mut self, marca: MarcaContrarreloj) {
        let mejor = |a: &MarcaContrarreloj, b: &MarcaContrarreloj| {
            (a.aciertos, u32::MAX - a.tardado_ms) > (b.aciertos, u32::MAX - b.tardado_ms)
        };
        match self.marcas.iter_mut().find(|m| m.tiempo == marca.tiempo) {
            Some(anterior) if mejor(&marca, anterior) => *anterior = marca,
            Some(_) => {}
            None => self.marcas.push(marca),
        }
    }

    /// «Dejar la mesa»: la práctica termina y queda delante su resumen, como el de cualquier ronda. Si se
    /// estaba con otra cosa, se aparta para seguir después.
    pub(super) fn dejar(&mut self) -> Result<Vec<Evento>, ErrorNucleo> {
        let clase = ClaseRonda::Practica;
        let practicando = self.en_juego == Some(EnJuego::Ronda(clase));
        match self.rondas.get_mut(&clase) {
            Some(ronda) if practicando && !ronda.terminada => {
                ronda.terminada = true;
                ronda.ruedas.retirar_las_que_faltan();
                // Las de la vuelta que se deja a medias también se han hecho.
                let total = ronda.hechas.0 + u32::from(ronda.ruedas.total());
                let aciertos = ronda.hechas.1 + u32::from(a_la_primera(&ronda.ruedas));
                let numero = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
                Ok(vec![Evento::RondaTerminada {
                    aciertos: numero(aciertos),
                    total: numero(total),
                }])
            }
            _ => {
                self.en_juego = None;
                Ok(Vec::new())
            }
        }
    }
}

/// Las ruedas acertadas sin tropezar.
pub(super) fn a_la_primera(ruedas: &Ruedas) -> u8 {
    let bien = ruedas
        .ruedas
        .iter()
        .filter(|r| r.alineada && r.intentos == 1);
    bien.count() as u8
}

/// Los retos de la ronda del sereno: de elegir y de los dos primeros niveles.
pub(super) fn rapido(reto: &Reto) -> bool {
    reto.nivel <= Nivel::N2 && reto.es_de_elegir() && segundos(reto.cuerpo.tipo()).is_some()
}

fn segundos(tipo: TipoReto) -> Option<u32> {
    match tipo {
        TipoReto::OpcionMultiple | TipoReto::Senalar => Some(30),
        TipoReto::ElegirTipo => Some(40),
        TipoReto::PredecirSalida | TipoReto::Compila => Some(45),
        _ => None,
    }
}

pub(super) fn limite_ms(reto: &Reto, tiempo: TiempoContrarreloj) -> u32 {
    segundos(reto.cuerpo.tipo()).unwrap_or(45) * 10 * tiempo.porcentaje()
}

/// Repite la lista hasta tener `cuantas`, una vuelta detrás de otra.
fn dar_vueltas(llaves: Vec<ConceptoId>, cuantas: usize) -> Vec<ConceptoId> {
    llaves.iter().cycle().take(cuantas).cloned().collect()
}

/// Las coloca para que no salgan dos seguidas de la misma parada, si se puede. Entre las que valen, va
/// primero la que ya iba primero, salvo que otra parada tenga tantas que se quedarían juntas al final.
fn intercalar(catalogo: &Catalogo, llaves: Vec<ConceptoId>) -> Vec<ConceptoId> {
    let mut quedan: Vec<(Option<Parada>, ConceptoId)> = llaves
        .into_iter()
        .map(|id| (catalogo.parada_de(&id), id))
        .collect();
    let mut puestas: Vec<(Option<Parada>, ConceptoId)> = Vec::new();
    while !quedan.is_empty() {
        let anterior = puestas.last().map(|(parada, _)| *parada);
        let cuantas = |p: Option<Parada>| quedan.iter().filter(|(otra, _)| *otra == p).count();
        let vale = |p: Option<Parada>| Some(p) != anterior;
        // Una parada con más de la mitad de las que quedan tiene que ir saliendo ya.
        let urgente = |p: Option<Parada>| cuantas(p) * 2 > quedan.len();
        let puesto = quedan
            .iter()
            .position(|(p, _)| vale(*p) && urgente(*p))
            .or_else(|| quedan.iter().position(|(p, _)| vale(*p)))
            .unwrap_or(0);
        let siguiente = quedan.remove(puesto);
        puestas.push(siguiente);
    }
    puestas.into_iter().map(|(_, id)| id).collect()
}

/// Una semilla que depende de la partida y del día (FNV-1a, una mezcla de bytes muy corta).
fn mezclar(id: &str, dia: u32) -> u64 {
    let bytes = id.bytes().chain(dia.to_le_bytes());
    bytes.fold(0xcbf2_9ce4_8422_2325, |mezcla, byte| {
        (mezcla ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dar_vueltas_repite_en_el_mismo_orden() {
        let llaves = ["C01.1", "C01.2"].map(|id| ConceptoId(id.into()));
        let ids: Vec<String> = dar_vueltas(llaves.to_vec(), 5)
            .into_iter()
            .map(|c| c.0)
            .collect();
        assert_eq!(ids, ["C01.1", "C01.2", "C01.1", "C01.2", "C01.1"]);
        assert!(dar_vueltas(Vec::new(), 5).is_empty());
    }

    #[test]
    fn cada_dia_y_cada_partida_tienen_su_golpe() {
        assert_eq!(mezclar("p-1", 5), mezclar("p-1", 5));
        assert_ne!(mezclar("p-1", 5), mezclar("p-1", 6));
        assert_ne!(mezclar("p-1", 5), mezclar("p-2", 5));
    }
}
