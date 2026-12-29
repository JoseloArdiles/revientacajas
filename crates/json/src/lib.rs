//! Leer JSON ocupando poco sitio en el WASM (plan maestro 6.12.1).
//!
//! Lo normal en Rust es `serde` con `serde_json`. Aquí también lo es para **escribir** y para todo lo
//! que no va a la web. Pero para leer, `serde` genera el código de un lector entero por cada `struct`,
//! y con los más de cien tipos del contenido y de la partida eso era la cuarta parte del WASM.
//!
//! Este paquete lee en dos pasos:
//!
//! 1. [`analizar`] convierte el texto en un [`Valor`], que es un solo tipo y se compila una vez.
//! 2. Cada tipo coge de ahí lo suyo con [`Leer`]. Nadie lo escribe a mano: lo hacen las macros
//!    [`campos!`], [`variantes!`], [`nombres!`] y [`envoltura!`], a partir de la lista de campos. Si
//!    falta uno o sobra, no compila.
//!
//! ```
//! #[derive(Debug, PartialEq)]
//! struct Caja { nombre: String, ruedas: u8, pistas: Vec<String> }
//! // Los que van detrás del punto y coma pueden faltar en el JSON.
//! json::campos! { Caja { nombre, ruedas; pistas } }
//!
//! let caja: Caja = json::leer(r#"{ "nombre": "La hucha", "ruedas": 4 }"#).unwrap();
//! assert_eq!(caja, Caja { nombre: "La hucha".into(), ruedas: 4, pistas: vec![] });
//! let error = json::leer::<Caja>(r#"{ "nombre": "La hucha", "ruedas": "x" }"#).unwrap_err();
//! assert_eq!(error.to_string(), "en «ruedas»: hay un texto donde iba un número entero");
//! ```
//!
//! El formato es el mismo que el de `serde`: las pruebas de cada paquete leen de las dos maneras y
//! comparan.

mod analizar;
mod leer;

pub use analizar::analizar;
pub use leer::{Campos, Leer, indice_de};

use std::fmt;

/// Un JSON ya analizado.
///
/// Es un `enum` que se contiene a sí mismo: una lista guarda más valores, y cada uno puede ser otra
/// lista. Quien lo recibe hace un `match` y no se deja ninguna forma sin mirar (parada 8).
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Logico(bool),
    Entero {
        negativo: bool,
        /// Sin el signo.
        cifras: u64,
    },
    /// Un número que no es entero, o que no cabe. Ningún dato del juego lo es: basta con saber que está.
    OtroNumero,
    Texto(String),
    Lista(Vec<Valor>),
    /// En el orden en que venía.
    Objeto(Vec<(String, Valor)>),
}

/// Lee un `T` de un texto en JSON.
pub fn leer<T: Leer>(texto: &str) -> Result<T, Error> {
    T::leer(&analizar(texto)?)
}

/// Con `confiada`, en la web no hay errores: este tipo no tiene ningún valor posible, así que el compilador quita todo el
/// código que solo sirve para devolverlos. Es para un WASM que solo lee lo que ya validó `cargo xtask contenido`. Si
/// llegara algo estropeado, el programa se para.
#[cfg(all(target_arch = "wasm32", feature = "confiada"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {}

#[cfg(all(target_arch = "wasm32", feature = "confiada"))]
impl Error {
    #[cold]
    #[inline(always)]
    pub fn nuevo(_: fmt::Arguments<'_>) -> Error {
        panic!("el JSON está mal escrito")
    }

    fn en(self, _: &str) -> Error {
        match self {}
    }
}

#[cfg(all(target_arch = "wasm32", feature = "confiada"))]
impl fmt::Display for Error {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

/// Por qué no se ha podido leer un JSON. En español: le puede llegar a quien juega.
///
/// El texto va en una caja para que un `Error` ocupe lo que una dirección. Viaja dentro del `Result` de
/// cada campo que se lee, y así ese código pesa menos.
#[cfg(not(all(target_arch = "wasm32", feature = "confiada")))]
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::box_collection)]
pub struct Error(Box<String>);

#[cfg(not(all(target_arch = "wasm32", feature = "confiada")))]
impl Error {
    /// Recibe lo que da `format_args!`, un texto a medio montar: quien llama no crea un `String`, y
    /// ese código pesa menos.
    #[cold]
    #[inline(never)]
    pub fn nuevo(mensaje: fmt::Arguments<'_>) -> Error {
        Error(Box::new(mensaje.to_string()))
    }

    /// El mismo error, diciendo en qué campo.
    #[cold]
    #[inline(never)]
    fn en(self, campo: &str) -> Error {
        // Los de dentro ya dicen el suyo: `en «cajas», «nombre»: ...`.
        match self.0.strip_prefix("en ") {
            Some(resto) => Error::nuevo(format_args!("en «{campo}», {resto}")),
            None => Error::nuevo(format_args!("en «{campo}»: {}", self.0)),
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", feature = "confiada")))]
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
