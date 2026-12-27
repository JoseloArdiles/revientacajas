//! La partida: todo lo que se guarda, y la única puerta para cambiarlo.
//!
//! Los campos son privados a propósito. Desde fuera solo se puede:
//!
//! - cambiarla, con [`Partida::despachar`];
//! - mirarla, con [`Partida::vista`] y las vistas de cada pantalla;
//! - guardarla y recuperarla, con [`Partida::exportar`] y [`Partida::cargar`];
//! - saber de quién es, y llevársela a otro equipo, con [`Partida::examinar`] y [`Partida::archivo`].
//!
//! Cada archivo de esta carpeta es una parte de las reglas:
//!
//! - `cerradura`: responder, decir por qué, pistas, silenciador y todo lo que pasa en una rueda;
//! - `historia`: qué cajas se pueden empezar y qué pasa al abrir una;
//! - `escenas`: qué escena toca, cuáles se han visto y qué pistas del giro se pueden mirar;
//! - `rondas`: el repaso, el golpe del día, la práctica y las demás cajas fuera de la historia;
//! - `cuentas`: contadores, diario y oficio;
//! - `logros`: qué insignias tocan;
//! - `coleccion`: el mercado y la trastienda;
//! - `guardado`: leer una partida guardada, también las de versiones anteriores;
//! - `archivo`: el resumen de una partida y el archivo que se exporta;
//! - `vistas`: lo que se enseña.
//!
//! **Rust que se ve aquí:** hay un `impl Partida` en cada uno de esos archivos. Un módulo de dentro
//! ve lo privado del que lo contiene, así que los campos no tienen que ser `pub` (parada 9).
//! [`Partida::despachar`] trabaja sobre un `clone` y solo al final cambia una partida por otra: si
//! algo falla a medias, la de antes sigue entera (parada 5).

use crate::mapa::{Conjunto, Mapa};

use serde::Serialize;

use crate::acciones::{Accion, Asunto, Evento, Exploracion, Resultado};
use crate::adaptacion::Sesion;
use crate::ajustes::AjustesDeJuego;
use crate::azar::Azar;
use crate::clasico;
use crate::contenido::{
    CajaId, Catalogo, CategoriaCosmetico, ConceptoId, CosmeticoId, LogroId, Parada, RetoId,
};
use crate::dominio::Llave;
use crate::economia::Economia;
use crate::error::ErrorNucleo;
use crate::maquina::Maquina;
use crate::oficio::Oficio;
use crate::perfil::Perfil;
use crate::ruedas::Ruedas;
use crate::seleccion::HistorialReto;
use crate::vista::MarcaContrarreloj;

mod archivo;
mod cerradura;
mod coleccion;
mod cuentas;
mod escenas;
mod guardado;
mod historia;
mod logros;
mod rondas;
mod vistas;

pub use archivo::{PartidaImportada, ResumenPartida};
use cuentas::{Cuentas, DiaJugado};
pub use guardado::{Cargada, VERSION_PARTIDA};
use historia::Historia;
use rondas::{ClaseRonda, Ronda};

const MINUTOS_POR_HORA: u32 = 60;
const MINUTOS_POR_DIA: u32 = 24 * MINUTOS_POR_HORA;
/// Más días sin jugar que estos piden una puesta al día.
const AUSENCIA: u32 = 7;

/// Una partida. Contiene las combinaciones y el estado del azar: lo que se enseña es la `vista`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Partida {
    version: u32,
    /// `"p-3f9a1c2e"`. Sale de la semilla.
    id: String,
    perfil: Perfil,
    juego: AjustesDeJuego,
    reloj: Reloj,
    historia: Historia,
    /// Las cajas empezadas, también las ya abiertas.
    cajas: Mapa<CajaId, EstadoCaja>,
    /// La última ronda de cada clase.
    rondas: Mapa<ClaseRonda, Ronda>,
    /// Lo que hay delante. Siempre está también en `cajas` o en `rondas`.
    en_juego: Option<EnJuego>,
    retos: Mapa<RetoId, HistorialReto>,
    /// El llavero.
    conceptos: Mapa<ConceptoId, Llave>,
    malentendidos: Mapa<String, Idea>,
    economia: Economia,
    oficio: Oficio,
    sesion: Sesion,
    cuentas: Cuentas,
    diario: Vec<DiaJugado>,
    logros: Mapa<LogroId, LogroObtenido>,
    coleccion: Coleccion,
    marcas: Vec<MarcaContrarreloj>,
    maquina: Maquina,
    #[serde(rename = "rng")]
    azar: Azar,
}
json::campos! {
    Partida {
        version, id, perfil, juego, reloj, historia, cajas, rondas, en_juego, retos, conceptos,
        malentendidos, economia, oficio, sesion, cuentas, diario, logros, coleccion, marcas,
        maquina, azar = "rng"
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
struct Reloj {
    /// El último día de juego visto, contado desde la época de `ahora`.
    dia_actual: u32,
    /// El último día en que se hizo algo antes de hoy.
    ultimo_dia_jugado: Option<u32>,
    /// Los días que se estuvo sin jugar, mientras quede pendiente la puesta al día.
    ausencia: Option<u32>,
}
json::campos! { Reloj { dia_actual, ultimo_dia_jugado, ausencia } }

/// Cómo va una caja: según cuál sea, tiene ruedas o es el juego clásico.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoCaja {
    Ruedas(Ruedas),
    Taquilla(clasico::Caja),
}
json::variantes! { EstadoCaja { Ruedas(_), Taquilla(_) } }

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum EnJuego {
    Caja(CajaId),
    Ronda(ClaseRonda),
}
json::variantes! { EnJuego { Caja(_), Ronda(_) } }

/// Una idea equivocada que ha salido alguna vez.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
struct Idea {
    /// Los retos distintos que la han delatado desde la última vez que se corrigió.
    retos: Vec<RetoId>,
    veces: u32,
    ultimo_dia: u32,
}
json::campos! { Idea { retos, veces, ultimo_dia } }

/// Con cuántos retos distintos se da por hecho que no fue un despiste.
const RETOS_PARA_UNA_IDEA: usize = 2;

impl Idea {
    fn activa(&self) -> bool {
        self.retos.len() >= RETOS_PARA_UNA_IDEA
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct LogroObtenido {
    dia: u32,
    /// Ya se ha mirado en el estuche.
    visto: bool,
    /// La parada de la caja en la que se estaba. Las partidas de antes no lo tienen.
    #[serde(skip_serializing_if = "Option::is_none")]
    lugar: Option<Parada>,
}
json::campos! { LogroObtenido { dia, visto, lugar } }

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
struct Coleccion {
    /// Los comprados y los que han dado las insignias. Los de serie y los de los rangos se saben sin
    /// apuntarlos.
    poseidos: Conjunto<CosmeticoId>,
    /// Los que se llevan puestos en lugar de los de serie.
    puestos: Conjunto<CosmeticoId>,
    titulo: Option<LogroId>,
    /// Los sellos del golpe del día, del 1 al 40, en el orden en que se pegaron.
    sellos: Vec<u8>,
    /// Lo que se acaba de comprar y se puede devolver.
    recientes: Vec<CosmeticoId>,
}
json::campos! { Coleccion { poseidos, puestos, titulo, sellos, recientes } }

impl Partida {
    /// Una partida nueva. Todo lo que tenga de azar saldrá de `semilla`.
    pub fn nueva(semilla: u64) -> Partida {
        let mut azar = Azar::desde_semilla(semilla);
        Partida {
            version: VERSION_PARTIDA,
            id: id_nuevo(&mut azar),
            perfil: Perfil::default(),
            juego: AjustesDeJuego::default(),
            reloj: Reloj::default(),
            historia: Historia::default(),
            cajas: Mapa::new(),
            rondas: Mapa::new(),
            en_juego: None,
            retos: Mapa::new(),
            conceptos: Mapa::new(),
            malentendidos: Mapa::new(),
            economia: Economia::default(),
            oficio: Oficio::default(),
            sesion: Sesion::default(),
            cuentas: Cuentas::default(),
            diario: Vec::new(),
            logros: Mapa::new(),
            coleccion: Coleccion::default(),
            marcas: Vec::new(),
            maquina: Maquina::default(),
            azar,
        }
    }

    /// Con qué nombre se guarda: `"p-3f9a1c2e"`.
    pub fn id(&self) -> &str {
        &self.id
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
        let mut medida = self.medir_respuesta(catalogo, &accion);
        let eventos = despues.hacer(catalogo, accion, ahora)?;
        if let Some(medida) = &mut medida {
            // El día puede haber cambiado desde la acción anterior.
            medida.contar_dias(despues.dia());
        }
        let guardar = despues != *self;
        *self = despues;
        Ok(Resultado {
            eventos,
            vista: self.vista(catalogo),
            guardar,
            medida: medida.map(|m| Box::new(m.de_la_rueda)),
        })
    }

    /// El archivo que hay que descargar antes de hacer algo, si falta alguno. Un repaso puede
    /// necesitar varios distritos: se pregunta otra vez después de cargar cada uno.
    ///
    /// Al empezar una caja puede ser el de una rueda de otra parada. Si ese no se puede descargar, la
    /// caja se empieza igual, con otra rueda o con una menos.
    pub fn falta_para(&self, catalogo: &Catalogo, accion: Accion, ahora: u32) -> Option<String> {
        let empieza = match &accion {
            Accion::EmpezarCaja { caja, .. } => Some(caja.clone()),
            _ => None,
        };
        match self.clone().hacer(catalogo, accion, ahora) {
            Err(ErrorNucleo::SinCargar { archivo }) => Some(archivo),
            Err(_) => None,
            Ok(_) => self.falta_para_mezclar(catalogo, &empieza?, ahora),
        }
    }

    fn hacer(
        &mut self,
        catalogo: &Catalogo,
        accion: Accion,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        self.pasar_el_tiempo(ahora, accion != Accion::Entrar);
        let rango = self.rango();
        // Comprar y mirarse al espejo no cierra el mercado: todo lo demás, sí.
        let en_el_mercado = matches!(
            accion,
            Accion::Comprar { .. }
                | Accion::Devolver { .. }
                | Accion::Equipar { .. }
                | Accion::Quitar { .. }
                | Accion::PonerTitulo { .. }
                | Accion::ComprarSilenciador
        );
        if !en_el_mercado {
            self.coleccion.recientes.clear();
        }
        // Los toques a Ferro cuentan si son seguidos.
        let toque = Accion::RegistrarExploracion {
            exploracion: Exploracion::ToqueFerro,
        };
        if accion != toque {
            self.sesion.toques_ferro = 0;
        }
        let de_otro_dia = matches!(accion, Accion::Entrar | Accion::VerInsignias);
        let mut eventos = self.aplicar(catalogo, accion, ahora)?;
        self.dorar_pestillos(catalogo, &mut eventos);
        // Al abrir el juego o el estuche llegan las que se ganaron antes: no se sabe dónde.
        let lugar = (!de_otro_dia).then(|| self.donde_se_esta(catalogo, &eventos));
        self.entregar_insignias(catalogo, lugar.flatten(), &mut eventos);
        if self.rango() > rango {
            eventos.push(Evento::RangoNuevo {
                rango: self.rango(),
            });
        }
        Ok(cuentas::juntar_oficio(eventos))
    }

    fn aplicar(
        &mut self,
        catalogo: &Catalogo,
        accion: Accion,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        use cerradura::Contestacion;
        let nada = Ok(Vec::new());
        match accion {
            Accion::Entrar => nada,
            Accion::EmpezarCaja { parada, caja } => {
                self.empezar_caja(catalogo, parada, caja, ahora)
            }
            Accion::EmpezarRonda { asunto } => self.empezar_ronda(catalogo, asunto, ahora),
            Accion::Dejar => self.dejar(),
            Accion::Responder {
                reto,
                respuesta,
                seguridad,
                tiempo_ms,
                compilada,
            } => {
                let respuesta = Contestacion::Respuesta {
                    respuesta,
                    seguridad,
                    tiempo_ms,
                    compilada,
                };
                self.contestar(catalogo, &reto, respuesta, ahora)
            }
            Accion::NoLoSe { reto } => self.contestar(catalogo, &reto, Contestacion::NoLoSe, ahora),
            Accion::ResponderPorque { reto, razon } => {
                self.responder_porque(catalogo, &reto, razon, ahora)
            }
            Accion::PedirPista { reto } => self.pedir_pista(catalogo, &reto, ahora),
            Accion::ComprarSilenciador => self.comprar_silenciador(),
            Accion::PonerSilenciador { caja } => self.poner_silenciador(catalogo, caja),
            Accion::BajarMarcha { caja, aceptar } => {
                self.bajar_marcha(catalogo, caja, aceptar, ahora)
            }
            Accion::TerminarRefuerzo { concepto } => {
                self.terminar_refuerzo(catalogo, &concepto, ahora)
            }
            Accion::ProbarCombinacion { caja, combinacion } => {
                self.probar_combinacion(catalogo, caja, &combinacion)
            }
            Accion::Maquina { jugada } => self.jugar_en_la_maquina(jugada),
            Accion::CambiarPerfil { perfil } => {
                // Elegir otro pañuelo liso quita el estampado que se llevara puesto.
                if perfil.panuelo != self.perfil.panuelo {
                    self.quitarse(catalogo, CategoriaCosmetico::Panuelo);
                }
                self.perfil = perfil.arreglado();
                nada
            }
            Accion::CambiarAjustesDeJuego { ajustes } => {
                self.juego = ajustes.arreglados();
                nada
            }
            Accion::Comprar { cosmetico } => self.comprar(catalogo, cosmetico),
            Accion::Devolver { cosmetico } => self.devolver(catalogo, &cosmetico),
            Accion::Equipar { cosmetico } => self.equipar(catalogo, cosmetico),
            Accion::Quitar { cosmetico } => {
                self.coleccion.puestos.remove(&cosmetico);
                nada
            }
            Accion::PonerTitulo { titulo } => self.poner_titulo(catalogo, titulo),
            Accion::VerInsignias => {
                self.logros.values_mut().for_each(|l| l.visto = true);
                nada
            }
            Accion::RegistrarLectura { lectura } => self.leer(lectura),
            Accion::RegistrarExploracion { exploracion } => self.explorar(catalogo, exploracion),
            Accion::RegistrarTaller { informe } => self.del_taller(catalogo, informe),
        }
    }

    /// Abrir el juego y cerrarlo no es jugar: la ausencia se cuenta desde la última vez que se hizo
    /// algo.
    fn pasar_el_tiempo(&mut self, ahora: u32, jugando: bool) {
        let inicio = u32::from(self.juego.inicio_dia) * MINUTOS_POR_HORA;
        let dia = ahora.saturating_sub(inicio) / MINUTOS_POR_DIA;
        // Si el reloj del equipo retrocede, el calendario del juego no (sistemas §4.8).
        if dia > self.reloj.dia_actual || self.reloj.ultimo_dia_jugado.is_none() {
            // Que se haya jugado alguna vez antes: el primer día no se vuelve de ninguna parte.
            let sin_jugar = match self.reloj.ultimo_dia_jugado {
                Some(ultimo) => dia - ultimo,
                None => 0,
            };
            // Una ausencia anterior sin atender no se borra por volver al día siguiente.
            if sin_jugar > AUSENCIA {
                self.reloj.ausencia = Some(sin_jugar);
            }
            self.reloj.dia_actual = dia.max(self.reloj.dia_actual);
        }
        if jugando {
            self.reloj.ultimo_dia_jugado = Some(self.reloj.dia_actual);
        }
        let minutos = self.sesion.seguir(ahora);
        if minutos > 0 {
            self.hoy().minutos += minutos;
        }
    }

    /// El día de juego.
    fn dia(&self) -> u32 {
        self.reloj.dia_actual
    }

    fn rango(&self) -> u8 {
        self.oficio.rango(self.historia.final_superado)
    }

    /// La partida en JSON, para guardarla o exportarla.
    ///
    /// Es un texto para guardar **tal cual**: `rng` puede pasar de 2^53, y JavaScript lo redondearía
    /// si se leyera con `JSON.parse` y se volviera a escribir.
    pub fn exportar(&self) -> String {
        serde_json::to_string(self).expect("la partida siempre se puede pasar a JSON")
    }
}

/// El identificador de una partida: `"p-3f9a1c2e"`.
fn id_nuevo(azar: &mut Azar) -> String {
    format!("p-{:08x}", azar.siguiente() >> 32)
}

impl EnJuego {
    /// La ronda que se empieza con este asunto.
    fn de(asunto: &Asunto) -> EnJuego {
        EnJuego::Ronda(ClaseRonda::de(asunto))
    }
}

/// Lo que se puede hacer sin estar en una parada concreta también tiene que saber en cuál se va.
impl Partida {
    /// La parada en curso: la última abierta que no está terminada o, si no queda ninguna, la última.
    fn parada_en_curso(&self, catalogo: &Catalogo) -> Option<Parada> {
        let distritos = catalogo.indice().distritos.iter();
        let abiertas: Vec<Parada> = distritos
            .filter(|d| d.publicado && self.parada_abierta(catalogo, d.parada))
            .map(|d| d.parada)
            .collect();
        let sin_terminar = abiertas.iter().find(|p| !self.terminada(**p));
        sin_terminar.or(abiertas.last()).copied()
    }
}
