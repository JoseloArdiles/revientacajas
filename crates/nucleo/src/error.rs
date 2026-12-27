//! Todo lo que el núcleo puede contestar cuando algo no se puede hacer, en un solo tipo:
//! [`ErrorNucleo`].
//!
//! Cada motivo es una variante con sus datos, y no un texto suelto: así las pruebas y el programa
//! de escritorio pueden distinguir uno de otro. La frase que se lee la pone `Display`.
//!
//! **Rust que se ve aquí:** un `enum` propio de errores, que sube de función en función con `?`
//! (parada 11), y el *trait* `Display` escrito a mano (parada 12).

use std::fmt;

/// Lo que puede salir mal al pedirle algo al núcleo.
///
/// Los mensajes están en español porque pueden llegar a la pantalla (por ejemplo, al importar una
/// partida que no es válida).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorNucleo {
    /// El contenido (JSON) no tiene la forma esperada.
    ContenidoInvalido(String),
    /// Se respondió a un reto que no es el que está en juego.
    RetoEquivocado { esperado: String, recibido: String },
    /// La respuesta no tiene la forma que pide el reto. No es una respuesta mala: con la interfaz
    /// bien hecha, no pasa.
    RespuestaNoEncaja(String),
    /// No hay ningún reto en juego.
    SinReto,
    /// El contenido no tiene esa caja en esa parada.
    CajaDesconocida(String),
    /// Todavía no se puede jugar: falta abrir alguna caja anterior.
    CajaBloqueada(String),
    /// La caja existe, pero los retos de su distrito no están cargados: falta descargar `archivo`.
    SinCargar { archivo: String },
    /// Se probó una combinación en una caja que no es la que está en juego.
    CajaEquivocada(String),
    /// No hay ninguna escena con ese nombre en los distritos cargados.
    EscenaDesconocida(String),
    /// No llega el dinero. «Aquí no se fía, colega».
    FaltanMonedas { faltan: u32 },
    /// Ahora mismo no se puede: el texto dice por qué.
    NoPermitido(&'static str),
    /// La partida guardada no se entiende o no encaja con el contenido.
    PartidaDanada(String),
    /// La partida la guardó una versión posterior del juego. Nunca se sobrescribe.
    PartidaDeOtraVersion { version: u32 },
    /// Existe en el diseño, pero el núcleo todavía no lo sabe hacer.
    NoDisponible(&'static str),
}

impl fmt::Display for ErrorNucleo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorNucleo::ContenidoInvalido(detalle) => {
                write!(f, "El contenido no se ha podido leer: {detalle}")
            }
            ErrorNucleo::RetoEquivocado { esperado, recibido } => {
                write!(
                    f,
                    "Se esperaba una respuesta para {esperado} y llegó una para {recibido}"
                )
            }
            ErrorNucleo::RespuestaNoEncaja(motivo) => {
                write!(f, "Esa respuesta no encaja con el reto: {motivo}")
            }
            ErrorNucleo::SinReto => write!(f, "No hay ningún reto en juego"),
            ErrorNucleo::CajaDesconocida(caja) => write!(f, "No hay ninguna caja «{caja}»"),
            ErrorNucleo::CajaBloqueada(caja) => {
                write!(f, "La caja «{caja}» se abre después de las anteriores")
            }
            ErrorNucleo::SinCargar { archivo } => {
                write!(f, "Falta descargar los retos de esta caja ({archivo})")
            }
            ErrorNucleo::CajaEquivocada(caja) => {
                write!(f, "La caja «{caja}» no es la que está en juego")
            }
            ErrorNucleo::EscenaDesconocida(escena) => write!(
                f,
                "No hay ninguna escena «{escena}» en los distritos cargados"
            ),
            ErrorNucleo::FaltanMonedas { faltan: 1 } => write!(f, "Te falta 1 moneda."),
            ErrorNucleo::FaltanMonedas { faltan } => write!(f, "Te faltan {faltan} monedas."),
            ErrorNucleo::NoPermitido(motivo) => f.write_str(motivo),
            ErrorNucleo::PartidaDanada(detalle) => {
                write!(f, "La partida guardada no se ha podido leer: {detalle}")
            }
            ErrorNucleo::PartidaDeOtraVersion { .. } => write!(
                f,
                "Esta partida es de una versión más nueva del juego. Actualiza el juego para abrirla."
            ),
            ErrorNucleo::NoDisponible(que) => {
                write!(f, "Todavía no está hecho en el núcleo: {que}")
            }
        }
    }
}

impl std::error::Error for ErrorNucleo {}
