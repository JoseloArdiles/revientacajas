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
//! - [`Catalogo`]: el contenido, las cajas y sus retos. Va aparte: no se guarda con la partida. Se
//!   crea con el índice y recibe los distritos según se entra en ellos.
//! - [`clasico`]: la caja del juego de terminal, para la taquilla de la estación.
//!
//! ```
//! use nucleo::{Accion, Catalogo, Evento, Parada, Partida, Respuesta, VistaCerradura};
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
//! let reto = reto.unwrap().id;
//! let respuesta = Accion::Responder { reto, respuesta: Respuesta::NoCompila, tiempo_ms: 4000 };
//! let resultado = partida.despachar(&catalogo, respuesta, ahora).unwrap();
//! assert!(matches!(resultado.eventos[0], Evento::ExplicacionLista { correcta: true, .. }));
//! ```

mod acciones;
mod azar;
pub mod clasico;
pub mod contenido;
mod error;
mod evaluar;
mod fichas;
mod partida;
mod perfil;
mod ruedas;
mod seleccion;
mod vista;

pub use acciones::{Accion, AjusteDeJuego, Evento, Resultado};
pub use azar::Azar;
pub use contenido::{Caja, CajaId, Catalogo, ClaseCaja, ConceptoId, Parada};
pub use contenido::{Respuesta, Reto, RetoId};
pub use error::ErrorNucleo;
pub use fichas::{ClaseFicha, Ficha, separar_en_fichas};
pub use partida::{Partida, VERSION_PARTIDA};
pub use perfil::{Dificultad, Panuelo, Perfil, Silueta, Trato};
pub use ruedas::PILOTOS_POR_CAJA;
pub use vista::{AccesoCaja, CajaEnJuego, Contador, VistaCaja, VistaCerradura, VistaPartida};
pub use vista::{VistaReto, VistaRueda};

#[cfg(feature = "superficie-completa")]
pub use acciones::completa;
