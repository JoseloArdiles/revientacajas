//! «Tu cerradura» dentro del juego (fase 6 del Banco Central, plan 2.8 y canon K43).
//!
//! El programa del jugador no se lanza como un proceso de Windows: es el mismo módulo WASM que
//! compila el taller, y el juego le habla por **tuberías** (su entrada y su salida estándar), en una
//! instancia aislada de wasmtime. El protocolo del plan:
//!
//! - el juego escribe una línea por intento: `<secreto> <intento>`;
//! - la cerradura responde una línea: las pistas (`#~..`) o `ERROR <motivo>`.
//!
//! El juego compara cada respuesta con la de la cerradura del Jefe. Si alguna es distinta, salta la
//! alarma y se enseña el caso.
//!
//! Esta versión manda **todos** los intentos de una vez y lee todas las respuestas: el programa del
//! jugador lee líneas hasta que se acaba la entrada, como haría con `cargo run < intentos.txt`. Una
//! sola instancia para todo el atraco, con los límites de siempre (2 s, 64 MB, 64 KB de salida).

use serde::{Deserialize, Serialize};
use wasmtime::Module;

use crate::ejecutar::{Ejecutor, FinPrograma};

/// Un intento del atraco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turno {
    pub secreto: String,
    pub intento: String,
}

/// La primera respuesta distinta de la del Jefe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discrepancia {
    /// El número del turno, desde 1.
    pub turno: usize,
    /// La línea que mandó el juego.
    pub entrada: String,
    /// Lo que respondió tu cerradura (`None` si no respondió nada).
    pub tuya: Option<String>,
    pub del_jefe: String,
}

/// Cómo fue el atraco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Atraco {
    /// Las respuestas de tu cerradura, una por línea, tal cual.
    pub respuestas: Vec<String>,
    /// `None`: todas iguales que las del Jefe. Si no, el caso que hace saltar la alarma.
    pub alarma: Option<Discrepancia>,
    /// Cómo terminó el programa (un pánico a mitad de atraco también hace saltar la alarma).
    pub fin: FinPrograma,
    pub errores: String,
}

/// Juega el atraco: manda los `turnos` por la entrada de la cerradura del jugador (ya compilada en
/// `modulo`) y compara cada respuesta con `cerradura_del_jefe(secreto, intento)`.
pub fn jugar_atraco(
    ejecutor: &Ejecutor,
    modulo: &Module,
    turnos: &[Turno],
    cerradura_del_jefe: impl Fn(&str, &str) -> String,
) -> Atraco {
    let entrada: String = turnos
        .iter()
        .map(|t| format!("{} {}\n", t.secreto, t.intento))
        .collect();
    let ejecucion = ejecutor.ejecutar_programa(modulo, &entrada, &[]);
    let respuestas: Vec<String> = ejecucion
        .salida
        .lines()
        .map(|l| l.trim_end().to_string())
        .collect();
    let alarma = turnos.iter().enumerate().find_map(|(i, turno)| {
        let del_jefe = cerradura_del_jefe(&turno.secreto, &turno.intento);
        let tuya = respuestas.get(i).cloned();
        (tuya.as_deref() != Some(del_jefe.as_str())).then(|| Discrepancia {
            turno: i + 1,
            entrada: format!("{} {}", turno.secreto, turno.intento),
            tuya,
            del_jefe,
        })
    });
    Atraco {
        respuestas,
        alarma,
        fin: ejecucion.fin,
        errores: ejecucion.errores,
    }
}
