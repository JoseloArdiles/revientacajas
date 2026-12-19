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
    /// No hay ningún reto en juego.
    SinReto,
    /// La acción existe en el diseño, pero el esqueleto todavía no la sabe hacer.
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
            ErrorNucleo::SinReto => write!(f, "No hay ningún reto en juego"),
            ErrorNucleo::NoDisponible(accion) => {
                write!(f, "La acción «{accion}» todavía no está hecha en el núcleo")
            }
        }
    }
}

impl std::error::Error for ErrorNucleo {}
