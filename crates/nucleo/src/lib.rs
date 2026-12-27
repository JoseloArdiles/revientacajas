//! # El núcleo de Revientacajas
//!
//! Aquí viven **todas las reglas** del juego gráfico: qué reto toca, si una respuesta es correcta,
//! qué pasa después. La interfaz (Svelte, en `app/`) solo pinta lo que el núcleo decide.
//!
//! El núcleo es Rust puro: no sabe que existe la web ni JavaScript. Quien lo lleva a la web es
//! `nucleo-web` (plan maestro 6.5.2). La única excepción es la *feature* `ts`, que añade a los tipos
//! de la frontera la generación de TypeScript; solo la activa `nucleo-web`.
//!
//! Las piezas principales:
//!
//! - [`Partida`]: todo lo que se guarda. Solo la cambia [`Partida::despachar`].
//! - [`Accion`] y [`Evento`]: lo que entra y lo que sale por esa puerta.
//! - [`VistaPartida`]: lo que la interfaz pinta, sin soluciones.
//! - [`evaluar`]: si una respuesta está bien, y qué se cuenta de ella.
//! - [`Catalogo`]: el contenido, las cajas y sus retos. Va aparte: no se guarda con la partida. Se
//!   crea con el índice y recibe los distritos según se entra en ellos.
//! - [`clasico`]: la caja del juego de terminal, para la taquilla de la estación.
//!
//! Los demás módulos no se ven desde fuera, pero son los que más hay que leer:
//!
//! - `partida`: las reglas, repartidas en un archivo por asunto. Su entrada dice qué hay en cada uno;
//! - `ruedas` y `seleccion`: las ruedas de una caja y qué pregunta sale en cada una;
//! - `dominio`: la llave de cada concepto y cuándo toca repasarla;
//! - `economia` y `oficio`: el botín, que se gasta, y los puntos, que solo suben;
//! - `adaptacion`, `ajustes` y `perfil`: lo que cambia según quién juega y cómo le va;
//! - `maquina` y `rubrica`: la máquina del Tuerto y las notas del proyecto final;
//! - `vista` y `vista_reto`: lo que se enseña;
//! - `fichas`, `mapa`, `azar` y `baraja`: herramientas que usan todos los anteriores.
//!
//! ```
//! use nucleo::{Accion, Catalogo, Evento, Parada, Partida, Respuesta, Veredicto, VistaCerradura};
//!
//! let catalogo = Catalogo::de_ejemplo();
//! let mut partida = Partida::nueva(2027); // la semilla: con la misma, la misma partida
//! let ahora = 600; // minutos desde una época fija: el núcleo no tiene reloj
//!
//! let caja = catalogo.cajas()[0].id.clone();
//! let empezar = Accion::EmpezarCaja { parada: Parada::Numero(0), caja };
//! let resultado = partida.despachar(&catalogo, empezar, ahora).unwrap();
//! let VistaCerradura::Ruedas { reto, .. } = resultado.vista.en_juego.unwrap().cerradura else {
//!     panic!("la caja de ejemplo tiene ruedas");
//! };
//!
//! // No compila. El motivo es uno de los que se ofrecen: el 0, el primero que se ve.
//! let responder = Accion::Responder {
//!     reto: reto.unwrap().id,
//!     respuesta: Respuesta::NoCompila { motivo: 0, linea: None },
//!     seguridad: None,
//!     tiempo_ms: 4000,
//!     compilada: None,
//! };
//! let resultado = partida.despachar(&catalogo, responder, ahora).unwrap();
//! let Evento::ExplicacionLista { explicacion, .. } = &resultado.eventos[0] else {
//!     panic!("la explicación llega siempre");
//! };
//! assert!(matches!(explicacion.veredicto, Veredicto::Abierta | Veredicto::Casi));
//! ```

mod acciones;
mod adaptacion;
mod ajustes;
mod azar;
mod baraja;
pub mod clasico;
pub mod contenido;
mod dominio;
mod economia;
mod error;
pub mod evaluar;
mod fichas;
mod mapa;
mod maquina;
pub mod medida;
mod oficio;
mod partida;
mod perfil;
mod rubrica;
mod ruedas;
mod seleccion;
mod vista;
mod vista_reto;

pub use acciones::{Accion, Asunto, Evento, Exploracion, FiltroRepaso, InformeTaller, Lectura};
pub use acciones::{Resultado, Seguridad};
pub use adaptacion::Zona;
pub use ajustes::TiempoContrarreloj;
pub use ajustes::{AjustesDeJuego, LaminaEnReto, OfertaDePista, OfrecerPista, Porques};
pub use azar::Azar;
pub use baraja::Baraja;
pub use contenido::{Caja, CajaId, Catalogo, ClaseCaja, ConceptoId, Parada};
pub use contenido::{CosmeticoId, LogroId};
pub use contenido::{Reto, RetoId};
pub use dominio::{Apunte, Desenlace, Oxido, Talla};
pub use error::ErrorNucleo;
pub use evaluar::{Explicacion, ParaElTaller, Respuesta, RespuestaPorque, Veredicto};
pub use fichas::{ClaseFicha, Ficha, separar_en_fichas};
pub use mapa::{Conjunto, Mapa};
pub use maquina::{Golpe, JugadaMaquina, VistaCajaClasica, VistaMaquina};
pub use medida::MedidaRueda;
pub use oficio::MotivoOficio;
pub use partida::{Cargada, Partida, PartidaImportada, ResumenPartida, VERSION_PARTIDA};
pub use perfil::{Dificultad, Panuelo, Perfil, Silueta, Trato};
pub use rubrica::{Criterio, MedidasProyecto, Nota, Rubrica};
pub use ruedas::{Cobro, Marcha, PILOTOS_POR_CAJA};
pub use vista::*;
pub use vista_reto::{
    VistaCuerpo, VistaFija, VistaFila, VistaHueco, VistaPregunta, VistaReto, VistaZona,
};
