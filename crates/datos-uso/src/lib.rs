//! # Datos de uso: la forma de lo que se comparte
//!
//! La **única fuente** de la forma de los datos de uso (plan maestro 6.11.6, «Tipos compartidos»):
//! el lote, los hechos y `Lote::validar`. Rust puro, sin entrada ni salida, como `nucleo`.
//!
//! La garantía «nunca texto libre» (principio 5) está en los tipos: ningún hecho tiene un `String`
//! suelto. Cada cadena es un identificador con forma ([`ids`]) o un valor de una lista cerrada
//! ([`valores`]); los números que podrían servir para unir sesiones van redondeados o en tramos
//! (principio 10).
//!
//! ```
//! use datos_uso::{Lote, ejemplo};
//!
//! let lote = ejemplo::lote_de_100();
//! let json = serde_json::to_vec(&lote).unwrap();
//! assert_eq!(Lote::desde_json(&json).unwrap(), lote);
//!
//! // Un campo inventado (o cualquier texto fuera de su forma) se rechaza.
//! let con_texto = String::from_utf8(json).unwrap().replacen("\"tipo\":\"rueda\"", "\"tipo\":\"rueda\",\"alias\":\"Paca\"", 1);
//! assert!(Lote::desde_json(con_texto.as_bytes()).is_err());
//! ```
//!
//! Las cuentas que se hacen con los hechos (cuánto se acierta cada reto, qué opciones tientan...) están
//! en [`metricas`]: son las mismas para el diario de una sesión de prueba y para los datos de uso.

pub mod dias;
pub mod ejemplo;
pub mod hechos;
pub mod ids;
mod lote;
pub mod metricas;
#[cfg(feature = "ts")]
pub mod ts;
pub mod valores;

pub use hechos::{Hecho, HechoEnSesion};
pub use ids::{FormaIncorrecta, NumeroSesion};
pub use lote::{
    CONSENTIMIENTO, ESQUEMA, ErrorLote, Lote, MAX_BYTES, MAX_HECHOS, MAX_LOTES, MAX_N,
    MAX_SESIONES_BORRAR, PeticionBorrar,
};
