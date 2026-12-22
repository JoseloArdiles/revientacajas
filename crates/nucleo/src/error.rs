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
    /// El contenido no tiene esa caja en esa parada.
    CajaDesconocida(String),
    /// Todavía no se puede jugar: falta abrir alguna caja anterior.
    CajaBloqueada(String),
    /// Se probó una combinación en una caja que no es la que está en juego.
    CajaEquivocada(String),
    /// La partida guardada no se entiende o no encaja con el contenido.
    PartidaDanada(String),
    /// La partida la guardó una versión posterior del juego. Nunca se sobrescribe.
    PartidaDeOtraVersion { version: u32 },
    /// La acción existe en el diseño, pero el núcleo todavía no la sabe hacer.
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
            ErrorNucleo::CajaDesconocida(caja) => write!(f, "No hay ninguna caja «{caja}»"),
            ErrorNucleo::CajaBloqueada(caja) => {
                write!(f, "La caja «{caja}» se abre después de las anteriores")
            }
            ErrorNucleo::CajaEquivocada(caja) => {
                write!(f, "La caja «{caja}» no es la que está en juego")
            }
            ErrorNucleo::PartidaDanada(detalle) => {
                write!(f, "La partida guardada no se ha podido leer: {detalle}")
            }
            ErrorNucleo::PartidaDeOtraVersion { .. } => write!(
                f,
                "Esta partida es de una versión más nueva del juego. Actualiza el juego para abrirla."
            ),
            ErrorNucleo::NoDisponible(accion) => {
                write!(f, "La acción «{accion}» todavía no está hecha en el núcleo")
            }
        }
    }
}

impl std::error::Error for ErrorNucleo {}
