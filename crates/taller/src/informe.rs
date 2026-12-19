//! Lo que el taller cuenta de una compilación y de sus pruebas.

use serde::{Deserialize, Serialize};

/// Una prueba del reto: su nombre y el código que la comprueba, que usa `comparar(obtenido,
/// esperado)` del arnés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prueba {
    pub nombre: String,
    pub codigo: String,
}

/// Un mensaje de `rustc` (error o aviso), tal como lo da `--error-format=json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostico {
    pub nivel: String,
    pub codigo: Option<String>,
    pub mensaje: String,
    /// El archivo de la marca principal (`src/main.rs`, `src/banda.rs`...). Con un solo archivo,
    /// siempre `src/main.rs`; con varios (`[[archivo]]`, K82), dice a qué archivo va `linea`.
    #[serde(default)]
    pub archivo: Option<String>,
    pub linea: Option<u32>,
    pub columna: Option<u32>,
    /// Las líneas de las marcas secundarias (`---`) en el código del jugador, ordenadas, sin
    /// repetir y sin la línea principal. La lámina las ilumina, y el motor de memoria las compara
    /// con las de su comprobador de juguete (plan 6.9.4).
    #[serde(default)]
    pub relacionadas: Vec<u32>,
    /// El mensaje completo, con el dibujo de las líneas, como lo enseña `rustc` en la terminal.
    pub texto: String,
}

/// Qué pasó en una prueba.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum ResultadoPrueba {
    Pasa {
        ms: u64,
    },
    Falla {
        obtenido: String,
        esperado: String,
    },
    /// Pánico: `todo!()`, índice fuera de rango, `unwrap` de `None`... con su mensaje entero.
    Panico {
        mensaje: String,
        linea: Option<u32>,
    },
    /// Se cortó al pasar el tiempo máximo (2 s). `ms`: cuánto llevaba la prueba.
    SinTiempo {
        ms: u64,
    },
    /// Recursión sin fin u otra forma de agotar la pila.
    PilaAgotada,
    /// Pidió más memoria de la permitida (64 MB).
    SinMemoria,
    /// Escribió más de 64 KB. Se guarda lo que cabe.
    SalidaDemasiadoLarga {
        salida: String,
    },
    /// Terminó de otra forma que el taller no reconoce.
    Otro {
        detalle: String,
    },
}

/// El informe completo que el *backend* entrega al núcleo (`RegistrarTaller`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InformeTaller {
    pub compila: bool,
    /// Si el prefiltro lo rechazó antes de compilar, por qué.
    pub rechazo: Option<String>,
    /// Si el propio taller falló (no encontró `rustc`, no pudo crear la carpeta...).
    pub error: Option<String>,
    pub diagnosticos: Vec<Diagnostico>,
    pub pruebas: Vec<(String, ResultadoPrueba)>,
    pub ms_compilacion: u64,
    pub ms_total: u64,
}

impl InformeTaller {
    fn vacio() -> InformeTaller {
        InformeTaller {
            compila: false,
            rechazo: None,
            error: None,
            diagnosticos: Vec::new(),
            pruebas: Vec::new(),
            ms_compilacion: 0,
            ms_total: 0,
        }
    }

    pub fn rechazado(motivo: String) -> InformeTaller {
        InformeTaller {
            rechazo: Some(motivo),
            ..InformeTaller::vacio()
        }
    }

    pub fn error(detalle: String) -> InformeTaller {
        InformeTaller {
            error: Some(detalle),
            ..InformeTaller::vacio()
        }
    }

    pub fn no_compila(diagnosticos: Vec<Diagnostico>, ms: u64) -> InformeTaller {
        InformeTaller {
            diagnosticos,
            ms_compilacion: ms,
            ..InformeTaller::vacio()
        }
    }

    /// ¿Pasaron todas las pruebas?
    pub fn todo_bien(&self) -> bool {
        self.compila
            && self
                .pruebas
                .iter()
                .all(|(_, r)| matches!(r, ResultadoPrueba::Pasa { .. }))
    }
}
