//! # El núcleo de Revientacajas
//!
//! Aquí viven **todas las reglas** del juego gráfico: qué reto toca, si una respuesta es correcta,
//! qué pasa después. La interfaz (Svelte, en `app/`) solo pinta lo que el núcleo decide.
//!
//! El núcleo es Rust puro: no sabe que existe la web ni JavaScript. Quien lo lleva a la web es
//! `nucleo-web` (plan maestro 6.5.2). La única excepción es la *feature* `ts`, que añade a los tipos
//! de la frontera la generación de TypeScript; solo la activa `nucleo-web`.
//!
//! Este es el esqueleto del *spike* S1: una partida con un reto «¿Compila?».
//!
//! ```
//! use nucleo::{Accion, Catalogo, Evento, Partida, Respuesta};
//!
//! let catalogo = Catalogo::de_ejemplo();
//! let mut partida = Partida::nueva(catalogo);
//! let reto = partida.vista().reto.unwrap().id;
//! let resultado = partida
//!     .despachar(Accion::Responder { reto, respuesta: Respuesta::NoCompila, tiempo_ms: 4000 }, 0)
//!     .unwrap();
//! assert!(matches!(resultado.eventos[0], Evento::ExplicacionLista { correcta: true, .. }));
//! ```

mod acciones;
mod contenido;
mod error;
mod fichas;
mod partida;

pub use acciones::{Accion, Evento, Resultado};
pub use contenido::{Catalogo, Respuesta, Reto, RetoId};
pub use error::ErrorNucleo;
pub use fichas::{ClaseFicha, Ficha, separar_en_fichas};
pub use partida::{Partida, VistaPartida, VistaReto};

#[cfg(feature = "superficie-completa")]
pub use acciones::completa;
