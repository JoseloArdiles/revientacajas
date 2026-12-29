//! M3, **las puertas del `match`** (parada 8): elegir qué puertas se ponen y en qué orden.
//!
//! Si alguna variante se queda sin puerta, el vigilante no deja pasar (E0004). Y si todas la tienen,
//! cada ficha tiene que caer por la suya: una puerta `_` puesta la primera se las lleva todas.

use serde::{Deserialize, Serialize};

use super::{ClasePieza, PiezaDeJuego, Programa, VistaMinijuego};
use crate::guion::{FormaRampas, Op};
use crate::patrones::{Patron, encaja, sobra};

/// Una puerta, con lo que da la ficha que cae por ella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuertaSuelta {
    /// `Ficha::Roja(_)`, `None`, `_`...
    pub patron: String,
    pub da: i32,
}
json::campos! { PuertaSuelta { patron, da } }

/// Una ficha y lo que tiene que dar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct FichaQueCae {
    pub valor: String,
    pub da: i32,
}
json::campos! { FichaQueCae { valor, da } }

impl PuertaSuelta {
    pub(super) fn pieza(&self, cuantas: usize) -> PiezaDeJuego {
        let nombre = format!("puerta `{}`, da {}", self.patron, self.da);
        PiezaDeJuego::nueva(ClasePieza::Puerta, nombre, (1..=cuantas as u8).collect())
    }
}

/// Las puertas puestas, de arriba abajo.
fn puestas<'a>(
    puertas: &'a [PuertaSuelta],
    jugada: &[Option<u8>],
) -> Vec<(usize, &'a PuertaSuelta)> {
    (1..=puertas.len() as u8)
        .filter_map(|puesto| {
            let n = jugada.iter().position(|p| *p == Some(puesto))?;
            Some((n, puertas.get(n)?))
        })
        .collect()
}

/// ¿Ocupan los puestos 1, 2, 3... sin huecos ni dos en el mismo?
pub(super) fn en_fila(jugada: &[Option<u8>]) -> bool {
    let cuantas = jugada.iter().flatten().count() as u8;
    (1..=cuantas).all(|puesto| jugada.contains(&Some(puesto)))
}

pub(super) fn programa(
    selector: &str,
    variantes: &[String],
    puertas: &[PuertaSuelta],
    fichas: &[FichaQueCae],
    jugada: &[Option<u8>],
) -> Programa {
    let mut p = Programa::nuevo("rampas");
    if !variantes.is_empty() {
        let declarar = Op::DeclararSelector {
            nombre: selector.into(),
            variantes: variantes.to_vec(),
            copia: false,
        };
        p.linea(&format!("enum {selector} {{"), None, vec![declarar]);
        for variante in variantes {
            p.linea(&format!("{variante},"), None, Vec::new());
        }
        p.linea("}", None, Vec::new());
    }
    p.linea(
        &format!("fn premio(ficha: {selector}) -> i32 {{"),
        None,
        Vec::new(),
    );
    let puestas = puestas(puertas, jugada);
    let rampas = Op::Rampas {
        sobre: "ficha".into(),
        selector: selector.into(),
        puertas: puestas.iter().map(|(_, q)| q.patron.clone()).collect(),
        forma: FormaRampas::Match,
    };
    p.linea("match ficha {", None, vec![rampas]);
    for (n, puerta) in puestas {
        p.linea(
            &format!("{} => {},", puerta.patron, puerta.da),
            Some(n),
            Vec::new(),
        );
    }
    p.linea("}", None, Vec::new());
    p.linea("}", None, Vec::new());
    p.linea("fn main() {", None, Vec::new());
    for ficha in fichas {
        p.linea(
            &format!("println!(\"{{}}\", premio({}));", ficha.valor),
            None,
            Vec::new(),
        );
    }
    p.linea("}", None, Vec::new());
    p
}

/// Con todas las variantes cubiertas, cada ficha tiene que dar lo suyo y ninguna puerta puede sobrar.
pub(super) fn juzgar(
    selector: &str,
    variantes: &[String],
    puertas: &[PuertaSuelta],
    fichas: &[FichaQueCae],
    jugada: &[Option<u8>],
    vista: &mut VistaMinijuego,
) {
    if vista.error.is_some() {
        return;
    }
    let puestas = puestas(puertas, jugada);
    for ficha in fichas {
        let Some(valor) = Patron::leer(&ficha.valor) else {
            continue;
        };
        let cae = puestas.iter().find(|(_, puerta)| {
            Patron::leer(&puerta.patron).is_some_and(|p| !p.condicion && encaja(&p, &valor))
        });
        if let Some((n, puerta)) = cae
            && puerta.da != ficha.da
        {
            vista.piezas[*n].mal = true;
            vista.pega = Some(format!(
                "`{}` cae por la puerta `{}` y da {}: tenía que dar {}.",
                ficha.valor, puerta.patron, puerta.da, ficha.da
            ));
            return;
        }
    }
    let selectores = [(selector.to_string(), variantes.to_vec())];
    let mut antes = Vec::new();
    for (n, puerta) in puestas {
        let Some(patron) = Patron::leer(&puerta.patron) else {
            continue;
        };
        if sobra(&antes, &patron, selector, &selectores) {
            vista.piezas[n].mal = true;
            vista.pega = Some(format!(
                "La puerta `{}` no se abre nunca: las de antes ya se llevan todas sus fichas.",
                puerta.patron
            ));
            return;
        }
        antes.push(patron);
    }
}
