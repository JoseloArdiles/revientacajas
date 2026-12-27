//! M1, **la carga del furgón** (parada 5): qué va en el mostrador (la pila) y qué en la consigna (el
//! montículo).
//!
//! En el mostrador, cada cosa ocupa siempre lo mismo y se sabe al compilar: un número, una fila de
//! tres, la llave de una taquilla. Lo que puede crecer, las letras de un `String` o los elementos de
//! un `Vec`, va a la consigna.

use serde::{Deserialize, Serialize};

use super::{ClasePieza, PiezaDeJuego, Programa, VistaMinijuego};
use crate::escena::{Contenido, Escena, FormaTaquilla};
use crate::guion::{Op, Valor};
use crate::texto::Texto;
use crate::tipos;

/// Las dos puertas del furgón. Por esta va lo que ocupa siempre lo mismo.
pub const MOSTRADOR: u8 = 0;
/// Aquí va lo que puede crecer.
pub const CONSIGNA: u8 = 1;

/// Algo que hay que cargar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carga {
    /// Cómo se llama en el furgón: «las letras de `botin`».
    pub texto: String,
    pub variable: String,
    pub tipo: String,
    pub valor: Valor,
    /// Se pregunta por lo que hay dentro de su taquilla, y no por la variable.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dentro: bool,
}
json::campos! { Carga { texto, variable, tipo, valor; dentro } }

impl Carga {
    pub(super) fn pieza(&self) -> PiezaDeJuego {
        let sitios = vec![MOSTRADOR, CONSIGNA];
        PiezaDeJuego::nueva(ClasePieza::Dato, self.texto.clone(), sitios)
    }

    fn sitio(&self) -> u8 {
        if self.dentro { CONSIGNA } else { MOSTRADOR }
    }
}

pub(super) fn programa(cargas: &[Carga]) -> Programa {
    let mut p = Programa::nuevo("memoria");
    if cargas.iter().any(|c| c.tipo.donde("HashMap").is_some()) {
        p.linea("use std::collections::HashMap;", None, Vec::new());
    }
    let entrar = Op::Entrar {
        funcion: "main".into(),
        argumentos: Vec::new(),
        firma: None,
    };
    p.linea("fn main() {", None, vec![entrar]);
    let mut ya: Vec<&str> = Vec::new();
    for (n, carga) in cargas.iter().enumerate() {
        // Se puede preguntar por la misma variable dos veces: por su llave y por su taquilla.
        if ya.contains(&carga.variable.as_str()) {
            continue;
        }
        ya.push(&carga.variable);
        p.linea(
            &format!(
                "let {}: {} = {};",
                carga.variable,
                carga.tipo,
                carga.valor.codigo()
            ),
            Some(n),
            vec![Op::Declarar {
                variable: carga.variable.clone(),
                tipo: Some(carga.tipo.clone()),
                mutable: false,
                valor: Some(carga.valor.clone()),
                capacidad: None,
            }],
        );
    }
    p.linea("}", None, Vec::new());
    p
}

pub(super) fn juzgar(cargas: &[Carga], escena: &Escena, vista: &mut VistaMinijuego) {
    let mut pegas = Vec::new();
    for (carga, pieza) in cargas.iter().zip(&mut vista.piezas) {
        if pieza.puesta == Some(carga.sitio()) {
            continue;
        }
        pieza.mal = true;
        let contenido = escena.buscar(&carga.variable).map(|c| &c.contenido);
        pegas.push(format!(
            "{}: {}",
            carga.texto,
            carga.motivo(escena, contenido)
        ));
    }
    if !pegas.is_empty() {
        vista.pega = Some(pegas.join(" "));
    }
}

impl Carga {
    /// Por qué va donde va.
    fn motivo(&self, escena: &Escena, contenido: Option<&Contenido>) -> String {
        let bytes = tipos::molde(&self.tipo, &[], None).map(|m| m.bytes);
        let siempre = bytes.map_or_else(
            || "ocupa siempre lo mismo".into(),
            |b| match b {
                1 => "ocupa 1 byte, siempre".to_string(),
                b => format!("ocupa {b} bytes, siempre los mismos"),
            },
        );
        let taquilla = contenido.and_then(|c| match c {
            Contenido::Llave { taquilla, .. } => escena.taquilla(taquilla),
            _ => None,
        });
        match (self.dentro, taquilla) {
            (true, Some(t)) => {
                let que = match &t.forma {
                    FormaTaquilla::Texto { .. } => "un texto puede crecer",
                    FormaTaquilla::Estante { .. } => "un estante puede crecer",
                    FormaTaquilla::Guardarropa { .. } => "un guardarropa puede crecer",
                };
                format!("{que}, así que va a la consigna.")
            }
            (false, Some(_)) => {
                format!("la llave {siempre}: va en el mostrador. Lo de la consigna es lo que abre.")
            }
            _ => format!("{siempre}: va en el mostrador."),
        }
    }
}

pub(super) fn forma(cargas: &[Carga], problemas: &mut Vec<String>) {
    if cargas.len() < 2 {
        problemas.push("necesita al menos dos cargas".into());
    }
    for carga in cargas {
        let abre = matches!(
            carga.valor,
            Valor::Texto(_) | Valor::Lista(_) | Valor::Estante(_) | Valor::Guardarropa(_)
        );
        if carga.dentro && !abre {
            problemas.push(format!(
                "carga «{}»: `dentro` es para lo que guarda una taquilla (texto, lista, estante o guardarropa)",
                carga.texto
            ));
        }
        let otra = cargas.iter().find(|c| {
            c.variable == carga.variable && (&c.tipo, &c.valor) != (&carga.tipo, &carga.valor)
        });
        if otra.is_some() {
            problemas.push(format!(
                "carga «{}»: `{}` ya está con otro tipo u otro valor",
                carga.texto, carga.variable
            ));
        }
    }
    let hay = |dentro: bool| cargas.iter().any(|c| c.dentro == dentro);
    if !hay(true) || !hay(false) {
        problemas.push("tiene que haber algo para el mostrador y algo para la consigna".into());
    }
}
