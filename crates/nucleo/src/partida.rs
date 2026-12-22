//! La partida: todo lo que se guarda, y la única puerta para cambiarlo.
//!
//! Los campos son privados a propósito. Desde fuera solo se puede:
//!
//! - cambiarla, con [`Partida::despachar`];
//! - mirarla, con [`Partida::vista`];
//! - guardarla y recuperarla, con [`Partida::exportar`] y [`Partida::cargar`].
//!
//! El esquema sigue el de sistemas §10.2, con lo que necesita el prólogo. Lo que falta (economía,
//! llaves, insignias, diario...) entra con sus paquetes. Un campo nuevo con `#[serde(default)]` no
//! obliga a migrar las partidas ya guardadas.

use std::collections::{BTreeMap, BTreeSet};
use std::mem::discriminant;

use serde::{Deserialize, Serialize};

use crate::acciones::{Accion, AjusteDeJuego, Evento, Resultado};
use crate::azar::Azar;
use crate::baraja::Baraja;
use crate::clasico::{self, Situacion, leer_combinacion};
use crate::contenido::{Caja, CajaId, Catalogo, ClaseCaja, Parada, RetoId};
use crate::error::ErrorNucleo;
use crate::evaluar::{Respuesta, Veredicto, evaluar, sin_responder};
use crate::perfil::{Dificultad, Perfil};
use crate::ruedas::Ruedas;
use crate::seleccion::{HistorialReto, elegir_variante};
use crate::vista::VistaRueda;
use crate::vista::{AccesoCaja, CajaEnJuego, Contador, VistaCaja, VistaCerradura, VistaPartida};
use crate::vista_reto::VistaReto;

/// La versión del formato en que se guarda la partida.
pub const VERSION_PARTIDA: u32 = 1;

/// La taquilla de la estación se juega con las reglas de la hucha de la terminal: 3 cifras y 6
/// intentos, la caja más sencilla del juego clásico.
const TIPO_TAQUILLA: clasico::TipoCaja = clasico::TipoCaja::Hucha;

/// El día de juego empieza a las 4:00: jugar a la 1:30 cuenta como la noche anterior (canon d.8).
const INICIO_DEL_DIA: u32 = 4 * 60;
const MINUTOS_POR_DIA: u32 = 24 * 60;

/// Una partida. Contiene las combinaciones y el estado del azar: lo que se enseña es la `vista`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Partida {
    version: u32,
    /// `"p-3f9a1c2e"`. Sale de la semilla.
    id: String,
    perfil: Perfil,
    juego: AjustesDeJuego,
    reloj: Reloj,
    historia: Historia,
    /// Las cajas empezadas, también las ya abiertas.
    cajas: BTreeMap<CajaId, EstadoCaja>,
    /// La caja que hay delante. Siempre está también en `cajas`.
    caja_en_juego: Option<CajaId>,
    retos: BTreeMap<RetoId, HistorialReto>,
    #[serde(rename = "rng")]
    azar: Azar,
}

/// Los ajustes que cambian reglas. Los de presentación los guarda la interfaz.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct AjustesDeJuego {
    dificultad: Dificultad,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct Reloj {
    /// El último día de juego visto, contado desde la época de `ahora`.
    dia_actual: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct Historia {
    paradas: BTreeMap<Parada, EstadoParada>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct EstadoParada {
    /// Las que se han abierto alguna vez. No se quita ninguna, aunque se repita la caja.
    cajas_abiertas: BTreeSet<CajaId>,
}

/// Cómo va una caja: según cuál sea, tiene ruedas o es el juego clásico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EstadoCaja {
    Ruedas(Ruedas),
    Taquilla(clasico::Caja),
}

impl EstadoCaja {
    /// ¿Queda algo por hacer en ella?
    fn a_medias(&self) -> bool {
        match self {
            EstadoCaja::Ruedas(ruedas) => ruedas.actual().is_some(),
            EstadoCaja::Taquilla(caja) => caja.situacion() == Situacion::EnJuego,
        }
    }

    fn abierta(&self) -> bool {
        match self {
            EstadoCaja::Ruedas(ruedas) => ruedas.actual().is_none(),
            EstadoCaja::Taquilla(caja) => caja.situacion() == Situacion::Abierta,
        }
    }
}

/// Lo que se puede contestar a un reto.
enum Contestacion {
    Respuesta(Respuesta),
    NoLoSe,
}

impl Partida {
    /// Una partida nueva. Todo lo que tenga de azar saldrá de `semilla`.
    pub fn nueva(semilla: u64) -> Partida {
        let mut azar = Azar::desde_semilla(semilla);
        Partida {
            version: VERSION_PARTIDA,
            id: format!("p-{:08x}", azar.siguiente() >> 32),
            perfil: Perfil::default(),
            juego: AjustesDeJuego::default(),
            reloj: Reloj::default(),
            historia: Historia::default(),
            cajas: BTreeMap::new(),
            caja_en_juego: None,
            retos: BTreeMap::new(),
            azar,
        }
    }

    /// **La única puerta para cambiar la partida.** `ahora` son minutos locales desde una época
    /// fija: el núcleo no tiene reloj (canon K76).
    ///
    /// O la acción entera sale bien, o devuelve un error y la partida se queda **exactamente** como
    /// estaba: se trabaja sobre una copia y solo al final se cambia una por otra.
    pub fn despachar(
        &mut self,
        catalogo: &Catalogo,
        accion: Accion,
        ahora: u32,
    ) -> Result<Resultado, ErrorNucleo> {
        let mut despues = self.clone();
        despues.pasar_el_tiempo(ahora);
        let eventos = despues.aplicar(catalogo, accion)?;
        let guardar = despues != *self;
        *self = despues;
        Ok(Resultado {
            eventos,
            vista: self.vista(catalogo),
            guardar,
        })
    }

    fn aplicar(&mut self, catalogo: &Catalogo, accion: Accion) -> Result<Vec<Evento>, ErrorNucleo> {
        match accion {
            Accion::EmpezarCaja { parada, caja } => self.empezar_caja(catalogo, parada, caja),
            Accion::Responder {
                reto,
                respuesta,
                tiempo_ms: _, // lo usará la detección de tanteo (NR14)
            } => self.contestar(catalogo, reto, Contestacion::Respuesta(respuesta)),
            Accion::NoLoSe { reto } => self.contestar(catalogo, reto, Contestacion::NoLoSe),
            Accion::ProbarCombinacion { caja, combinacion } => {
                self.probar_combinacion(catalogo, caja, &combinacion)
            }
            Accion::CambiarPerfil { perfil } => {
                self.perfil = perfil.arreglado();
                Ok(Vec::new())
            }
            Accion::CambiarAjusteDeJuego {
                ajuste: AjusteDeJuego::Dificultad { valor },
            } => {
                self.juego.dificultad = valor;
                Ok(Vec::new())
            }
            #[cfg(feature = "superficie-completa")]
            _ => Err(ErrorNucleo::NoDisponible("superficie completa")),
        }
    }

    fn pasar_el_tiempo(&mut self, ahora: u32) {
        let dia = ahora.saturating_sub(INICIO_DEL_DIA) / MINUTOS_POR_DIA;
        // Si el reloj del equipo retrocede, el calendario del juego no (sistemas §4.8).
        self.reloj.dia_actual = self.reloj.dia_actual.max(dia);
    }

    fn empezar_caja(
        &mut self,
        catalogo: &Catalogo,
        parada: Parada,
        id: CajaId,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let caja = catalogo
            .caja(&id)
            .filter(|c| c.parada == parada)
            .ok_or_else(|| ErrorNucleo::CajaDesconocida(id.0.clone()))?;
        if self.bloqueada(catalogo, caja) {
            return Err(ErrorNucleo::CajaBloqueada(id.0));
        }
        comprobar_cargada(catalogo, caja)?;
        if !self.cajas.get(&id).is_some_and(EstadoCaja::a_medias) {
            let estado = self.preparar(caja);
            self.cajas.insert(id.clone(), estado);
        }
        self.caja_en_juego = Some(id);
        Ok(Vec::new())
    }

    /// Deja una caja lista para empezarla: elige las variantes o la combinación.
    fn preparar(&mut self, caja: &Caja) -> EstadoCaja {
        if caja.clase == ClaseCaja::Taquilla {
            return EstadoCaja::Taquilla(clasico::Caja::nueva(TIPO_TAQUILLA, &mut self.azar));
        }
        let hoy = self.reloj.dia_actual;
        let variantes = caja
            .ranuras
            .iter()
            .map(|ranura| {
                let azar = &mut self.azar;
                let variante = elegir_variante(ranura, &[], &self.retos, |_| false, hoy, azar);
                (variante, Baraja::nueva(azar))
            })
            .collect();
        EstadoCaja::Ruedas(Ruedas::nuevas(variantes))
    }

    /// Responder y «No lo sé todavía» comparten todo menos la corrección. El primer evento es siempre
    /// la explicación, se acierte o no: es la promesa del juego (plan 6.7.1).
    fn contestar(
        &mut self,
        catalogo: &Catalogo,
        reto: RetoId,
        contestacion: Contestacion,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let id = self.caja_en_juego.clone().ok_or(ErrorNucleo::SinReto)?;
        let caja = catalogo
            .caja(&id)
            .ok_or_else(|| ErrorNucleo::CajaDesconocida(id.0.clone()))?;
        let Some(EstadoCaja::Ruedas(ruedas)) = self.cajas.get_mut(&id) else {
            return Err(ErrorNucleo::SinReto);
        };
        let numero = ruedas.actual().ok_or(ErrorNucleo::SinReto)?;
        let indice = usize::from(numero);
        let rueda = &ruedas.ruedas[indice];
        let en_juego = &rueda.variante;
        if *en_juego != reto {
            return Err(ErrorNucleo::RetoEquivocado {
                esperado: en_juego.0.clone(),
                recibido: reto.0,
            });
        }
        comprobar_cargada(catalogo, caja)?;
        let contenido = catalogo
            .reto(&reto)
            .ok_or_else(|| ErrorNucleo::ContenidoInvalido(format!("falta el reto {}", reto.0)))?;
        let explicacion = match contestacion {
            Contestacion::Respuesta(respuesta) => evaluar(contenido, rueda.baraja, &respuesta)?,
            Contestacion::NoLoSe => sin_responder(contenido, rueda.baraja)?,
        };
        let veredicto = explicacion.veredicto;

        let hoy = self.reloj.dia_actual;
        let historial = self.retos.entry(reto.clone()).or_insert(HistorialReto {
            veces: 0,
            ultimo_dia: hoy,
        });
        historial.veces = historial.veces.saturating_add(1);
        historial.ultimo_dia = hoy;

        let mut eventos = vec![Evento::ExplicacionLista {
            reto,
            explicacion: Box::new(explicacion),
        }];
        if matches!(veredicto, Veredicto::Abierta | Veredicto::AbiertaConNota) {
            ruedas.alinear();
            eventos.push(Evento::RuedaAlineada {
                rueda: numero + 1,
                alineadas: ruedas.alineadas(),
                total: ruedas.total(),
            });
            if ruedas.actual().is_none() {
                eventos.push(self.anotar_apertura(caja));
            }
        } else {
            if veredicto == Veredicto::Alarma && ruedas.encender_piloto() {
                eventos.push(Evento::PilotoEncendido {
                    pilotos: ruedas.pilotos,
                });
            }
            ruedas.aplazar();
            if let Some(anterior) = ruedas.vuelve_tras(numero) {
                eventos.push(Evento::RuedaEnEspera {
                    rueda: numero + 1,
                    vuelve_tras: anterior + 1,
                });
            }
            // Una respuesta desconocida no es un fallo: vuelve la misma pregunta, ahora que ya se han
            // visto las respuestas que valen (canon K41).
            if veredicto != Veredicto::Desconocida {
                let rueda = &mut ruedas.ruedas[indice];
                let otro_tipo = |v: &RetoId| {
                    catalogo
                        .reto(v)
                        .is_some_and(|r| discriminant(&r.cuerpo) != discriminant(&contenido.cuerpo))
                };
                let siguiente = elegir_variante(
                    &caja.ranuras[indice],
                    &rueda.vistas,
                    &self.retos,
                    otro_tipo,
                    hoy,
                    &mut self.azar,
                );
                rueda.poner_variante(siguiente, Baraja::nueva(&mut self.azar));
            }
        }
        Ok(eventos)
    }

    fn probar_combinacion(
        &mut self,
        catalogo: &Catalogo,
        id: CajaId,
        texto: &str,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        if self.caja_en_juego.as_ref() != Some(&id) {
            return Err(ErrorNucleo::CajaEquivocada(id.0));
        }
        let caja = catalogo
            .caja(&id)
            .ok_or_else(|| ErrorNucleo::CajaDesconocida(id.0.clone()))?;
        let Some(EstadoCaja::Taquilla(taquilla)) = self.cajas.get_mut(&id) else {
            return Err(ErrorNucleo::CajaEquivocada(id.0));
        };
        // Escribir mal la combinación es parte del juego, no un error: se explica y no gasta nada.
        let cifras = match leer_combinacion(texto, taquilla.cifras()) {
            Ok(cifras) => cifras,
            Err(motivo) => return Ok(vec![Evento::CombinacionRechazada { motivo }]),
        };
        let intento = taquilla
            .probar(cifras)
            .cloned()
            .ok_or(ErrorNucleo::CajaEquivocada(id.0))?;
        let mut eventos = vec![Evento::CombinacionProbada {
            intento,
            quedan: taquilla.intentos_restantes(),
        }];
        match taquilla.situacion() {
            Situacion::EnJuego => {}
            Situacion::Abierta => eventos.push(self.anotar_apertura(caja)),
            Situacion::Alarma => {
                eventos.extend(
                    taquilla
                        .combinacion_descubierta()
                        .map(|c| Evento::AlarmaClasica {
                            combinacion: c.to_vec(),
                        }),
                )
            }
        }
        Ok(eventos)
    }

    /// Apunta la caja como abierta y dice qué apertura toca. Aquí se cobrarán la bolsa y la prima, y
    /// las 20 monedas fijas de la taquilla, cuando llegue la economía (NR06).
    fn anotar_apertura(&mut self, caja: &Caja) -> Evento {
        self.historia
            .paradas
            .entry(caja.parada)
            .or_default()
            .cajas_abiertas
            .insert(caja.id.clone());
        match caja.clase {
            ClaseCaja::Distrito => Evento::CajaDistritoAbierta {
                parada: caja.parada,
            },
            _ => Evento::CajaAbierta {
                caja: caja.id.clone(),
            },
        }
    }

    fn abierta_alguna_vez(&self, caja: &Caja) -> bool {
        self.historia
            .paradas
            .get(&caja.parada)
            .is_some_and(|p| p.cajas_abiertas.contains(&caja.id))
    }

    /// Cada caja abre la siguiente de su parada (canon d.2), y cada parada, las que van detrás
    /// (c.4). La blindada es opcional: no cierra el paso a nadie.
    fn bloqueada(&self, catalogo: &Catalogo, caja: &Caja) -> bool {
        let parada_cerrada = catalogo
            .distrito(caja.parada)
            .is_some_and(|d| d.tras.iter().any(|p| !self.terminada(catalogo, *p)));
        let falta_una_anterior = catalogo
            .cajas()
            .iter()
            .take_while(|c| c.id != caja.id)
            .filter(|c| c.parada == caja.parada && c.clase.es_obligatoria())
            .any(|anterior| !self.abierta_alguna_vez(anterior));
        parada_cerrada || falta_una_anterior
    }

    /// Una parada se termina al abrir su caja del distrito.
    fn terminada(&self, catalogo: &Catalogo, parada: Parada) -> bool {
        catalogo.cajas().iter().any(|c| {
            c.parada == parada && c.clase == ClaseCaja::Distrito && self.abierta_alguna_vez(c)
        })
    }

    /// Lo que la interfaz pinta, sin soluciones.
    pub fn vista(&self, catalogo: &Catalogo) -> VistaPartida {
        let cajas: Vec<VistaCaja> = catalogo
            .cajas()
            .iter()
            .map(|caja| self.vista_caja(catalogo, caja))
            .collect();
        let en_juego = self.caja_en_juego.as_ref().and_then(|id| {
            let estado = self.cajas.get(id)?;
            Some(CajaEnJuego {
                caja: cajas.iter().find(|c| c.id == *id)?.clone(),
                abierta: estado.abierta(),
                cerradura: vista_cerradura(catalogo, estado),
            })
        });
        VistaPartida {
            perfil: self.perfil.clone(),
            dificultad: self.juego.dificultad,
            cajas,
            en_juego,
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
        }
    }

    /// La partida en JSON, para guardarla o exportarla.
    ///
    /// Es un texto para guardar **tal cual**: `rng` puede pasar de 2^53, y JavaScript lo redondearía
    /// si se leyera con `JSON.parse` y se volviera a escribir.
    pub fn exportar(&self) -> String {
        serde_json::to_string(self).expect("la partida siempre se puede pasar a JSON")
    }

    /// Recupera una partida guardada y comprueba que tiene sentido con este contenido.
    ///
    /// Las migraciones entre versiones y las referencias a contenido retirado llegan con NR09.
    pub fn cargar(json: &str, catalogo: &Catalogo) -> Result<Partida, ErrorNucleo> {
        #[derive(Deserialize)]
        struct SoloVersion {
            version: u32,
        }
        let danada = |detalle: String| ErrorNucleo::PartidaDanada(detalle);
        // Primero la versión: el resto de una partida más nueva puede tener otra forma.
        let SoloVersion { version } =
            serde_json::from_str(json).map_err(|e| danada(e.to_string()))?;
        if version > VERSION_PARTIDA {
            return Err(ErrorNucleo::PartidaDeOtraVersion { version });
        }
        let partida: Partida = serde_json::from_str(json).map_err(|e| danada(e.to_string()))?;
        if version != VERSION_PARTIDA {
            return Err(danada(format!("no existe la versión {version}")));
        }
        for (id, estado) in &partida.cajas {
            let encaja = catalogo.caja(id).is_some_and(|caja| match estado {
                EstadoCaja::Ruedas(ruedas) => {
                    caja.clase != ClaseCaja::Taquilla && ruedas.es_valida(caja)
                }
                EstadoCaja::Taquilla(taquilla) => {
                    caja.clase == ClaseCaja::Taquilla && taquilla.es_valida()
                }
            });
            if !encaja {
                return Err(danada(format!("la caja «{}» no encaja", id.0)));
            }
        }
        if let Some(id) = &partida.caja_en_juego
            && !partida.cajas.contains_key(id)
        {
            return Err(danada(format!("la caja en juego, «{}», no está", id.0)));
        }
        Ok(partida)
    }
}

/// Los retos de una caja se descargan con su distrito: sin ellos no se puede jugar.
fn comprobar_cargada(catalogo: &Catalogo, caja: &Caja) -> Result<(), ErrorNucleo> {
    match catalogo.por_cargar(caja) {
        Some(archivo) => Err(ErrorNucleo::SinCargar {
            archivo: archivo.to_string(),
        }),
        None => Ok(()),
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

fn vista_cerradura(catalogo: &Catalogo, estado: &EstadoCaja) -> VistaCerradura {
    match estado {
        EstadoCaja::Ruedas(ruedas) => {
            let actual = ruedas.actual();
            let reto = actual.and_then(|n| {
                let rueda = &ruedas.ruedas[usize::from(n)];
                Some(VistaReto::de(catalogo.reto(&rueda.variante)?, rueda.baraja))
            });
            VistaCerradura::Ruedas {
                ruedas: (0..ruedas.total())
                    .map(|n| vista_rueda(ruedas, n))
                    .collect(),
                rueda: actual.map(|n| n + 1),
                reto,
                alineadas: ruedas.alineadas(),
                pilotos: ruedas.pilotos,
            }
        }
        EstadoCaja::Taquilla(taquilla) => VistaCerradura::Taquilla {
            cifras: taquilla.cifras() as u8,
            intentos: taquilla.intentos().to_vec(),
            quedan: taquilla.intentos_restantes(),
            situacion: taquilla.situacion(),
            combinacion: taquilla.combinacion_descubierta().map(<[u8]>::to_vec),
        },
    }
}

fn vista_rueda(ruedas: &Ruedas, numero: u8) -> VistaRueda {
    let rueda = &ruedas.ruedas[usize::from(numero)];
    if rueda.alineada {
        return VistaRueda::Alineada;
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
