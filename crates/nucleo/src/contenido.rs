//! Los retos y el catálogo que los reúne.
//!
//! En el juego de verdad el contenido se escribe en TOML (`contenido/`) y `cargo xtask contenido`
//! lo convierte en JSON. En este esqueleto hay un catálogo de ejemplo escrito a mano.

use serde::{Deserialize, Serialize};

use crate::error::ErrorNucleo;

/// El identificador de un reto, por ejemplo `"R06.51"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct RetoId(pub String);

/// Las dos respuestas de un reto «¿Compila?» (tipo T01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Respuesta {
    Compila,
    NoCompila,
}

/// Un reto «¿Compila?»: un programa corto y la pregunta de si el compilador lo acepta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reto {
    pub id: RetoId,
    pub titulo: String,
    pub enunciado: String,
    pub codigo: String,
    /// La respuesta correcta. Nunca sale del núcleo hacia la interfaz antes de responder.
    pub respuesta: Respuesta,
    /// Lo que explica el Escribano después de responder, se acierte o no.
    pub explicacion: String,
}

/// Todos los retos que el núcleo conoce, en orden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalogo {
    pub retos: Vec<Reto>,
}

impl Catalogo {
    /// Lee un catálogo en JSON (lo que generará `cargo xtask contenido`).
    pub fn desde_json(json: &str) -> Result<Catalogo, ErrorNucleo> {
        serde_json::from_str(json).map_err(|e| ErrorNucleo::ContenidoInvalido(e.to_string()))
    }

    /// El catálogo de ejemplo del *spike* S1: dos retos «¿Compila?» ya verificados con `rustc`.
    pub fn de_ejemplo() -> Catalogo {
        Catalogo {
            retos: vec![
                Reto {
                    id: RetoId("R06.51".into()),
                    titulo: "Dos pases de obra sobre el mismo plano".into(),
                    enunciado: "¿Compila este programa?".into(),
                    codigo: "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let pase_a = &mut plano;\n    let pase_b = &mut plano;\n    pase_a.push_str(\", torre norte\");\n    pase_b.push_str(\", torre sur\");\n    println!(\"{plano}\");\n}\n".into(),
                    respuesta: Respuesta::NoCompila,
                    explicacion: "Un pase de obra (`&mut`) deja cambiar el contenido, y solo puede haber uno vivo a la vez. `pase_b` nace en la línea 4, cuando `pase_a` todavía se usa en la 5. El Escribano lo para con E0499.".into(),
                },
                Reto {
                    id: RetoId("G06.1".into()),
                    titulo: "Muchos pases de visita a la vez".into(),
                    enunciado: "¿Compila este programa?".into(),
                    codigo: "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let vistazo_a = &plano;\n    let vistazo_b = &plano;\n    println!(\"{vistazo_a} y {vistazo_b}\");\n    plano.push_str(\", zona este\");\n    println!(\"{plano}\");\n}\n".into(),
                    respuesta: Respuesta::Compila,
                    explicacion: "Puede haber muchos pases de visita (`&`) a la vez. Los dos se usan por última vez en la línea 5, así que en la 6 ya no queda ninguno vivo y `push_str` puede pedir uno de obra.".into(),
                },
            ],
        }
    }
}
