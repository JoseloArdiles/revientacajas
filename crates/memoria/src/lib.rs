//! # El motor de las láminas
//!
//! Una **lámina** es la explicación visual, paso a paso, de lo que hace un programa en la memoria
//! (plan maestro 6.9). Este *crate* es la capa del medio de las tres:
//!
//! ```text
//!  guion (TOML)              memoria (este crate)                    piel (Svelte)
//!  qué pasa en cada   ──▶   aplicar: la escena de cada paso,   ──▶   dibuja la disposición
//!  línea + narración        con el comprobador de juguete;           en SVG y anima lo que
//!                           disponer: dónde va cada pieza            cambió entre dos pasos
//! ```
//!
//! - [`guion`]: el formato del guion: pasos con **operaciones**, no fotos del estado.
//! - [`escena`]: la memoria en un paso: mostrador con bandejas (pila), consigna con taquillas
//!   (montículo), casilleros, llaves y pases.
//! - [`aplicar()`]: una operación sobre la escena, con el **comprobador de préstamos de juguete**.
//! - [`vidas`]: la primera pasada, que calcula hasta dónde vive cada pase (NLL).
//! - [`resolver()`]: el guion entero, paso a paso.
//! - [`disponer()`]: las coordenadas de cada pieza para un ancho dado.
//! - [`validar()`] y [`verificar()`]: que el guion está bien escrito y que dice lo mismo que el
//!   comprobador y que `rustc` (la triple coherencia).
//! - [`tabla()`]: la tabla de una traza, línea a línea.
//! - [`preparar()`]: todo junto, lo que pide la web.
//!
//! Es Rust puro: no sabe de colores ni de Svelte, y no compila nada. Quien llama a `rustc` es el
//! taller (en las pruebas y, más adelante, en `cargo xtask contenido`).
//!
//! ```
//! # #[cfg(feature = "toml")] {
//! let texto = include_str!("../../../contenido/distritos/05-el-puerto/guiones/G05-mover-string.toml");
//! let guion = memoria::leer_toml(texto).unwrap();
//! let resuelto = memoria::resolver(&guion).unwrap();
//! let error = resuelto.error.unwrap();
//! assert_eq!((error.codigo.as_str(), error.linea), ("E0382", 5));
//! assert_eq!(error.relacionadas, vec![2, 3]);
//! # }
//! ```

pub mod aplicar;
pub mod disponer;
pub mod escena;
pub mod guion;
pub mod lamina;
pub mod resolver;
pub mod traza;
pub mod validar;
pub mod verificar;
pub mod vidas;

pub use aplicar::{Contexto, Fallo, aplicar, choque};
pub use disponer::{Disposicion, Nodo, Pieza, disponer};
pub use escena::{ErrorPrestamo, Escena, Modo};
#[cfg(feature = "toml")]
pub use guion::leer_toml;
pub use guion::{Guion, Op, Paso, TipoPase, Valor};
pub use lamina::{GuionResuelto, PasoGuion, preparar};
pub use resolver::{ErrorGuion, PasoResuelto, Resuelto, resolver};
pub use traza::{Pregunta, tabla};
pub use validar::validar;
pub use verificar::{ErrorCompilador, Veredicto, verificar};
