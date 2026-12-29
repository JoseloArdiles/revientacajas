//! M2, **el reparto de llaves** (parada 6): colocar pases de visita y de obra en una línea de tiempo.
//!
//! Cada pase ocupa varios huecos seguidos: nace en el primero y se usa por última vez en el último.
//! Dos de visita pueden coincidir; uno de obra no puede coincidir con nadie.

use serde::{Deserialize, Serialize};

use super::{ClasePieza, PiezaDeJuego, Programa};
use crate::guion::{Op, TipoPase, Valor};

/// Un pase que hay que colocar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaseSuelto {
    /// La variable que lo guarda. Sin nombre, es el de una línea suelta: `plano.push('!')`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nombre: Option<String>,
    /// El dueño de lo que mira.
    pub sobre: String,
    pub tipo: TipoPase,
    /// Cuántos huecos dura.
    pub largo: u8,
    /// Viene puesto en este hueco (desde 1) y no se mueve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fijo: Option<u8>,
}
json::campos! { PaseSuelto { nombre, sobre, tipo, largo, fijo } }

impl PaseSuelto {
    pub(super) fn pieza(&self, huecos: u8) -> PiezaDeJuego {
        let (clase, que) = match self.tipo {
            TipoPase::Visita => (ClasePieza::Visita, "visita"),
            TipoPase::Obra => (ClasePieza::Obra, "obra"),
        };
        let sobre = &self.sobre;
        let nombre = match &self.nombre {
            Some(nombre) => format!("pase de {que} `{nombre}` sobre `{sobre}`"),
            None => format!("pase de {que} de una sola línea sobre `{sobre}`"),
        };
        let ultimo = (huecos + 1).saturating_sub(self.largo);
        let sitios = match self.fijo {
            Some(_) => Vec::new(),
            None => (1..=ultimo).collect(),
        };
        PiezaDeJuego {
            sobre: Some(sobre.clone()),
            largo: self.largo,
            ..PiezaDeJuego::nueva(clase, nombre, sitios)
        }
    }

    /// Nace: `let vistazo = &plano;`.
    fn nacer(&self, pieza: usize, p: &mut Programa) {
        let (sobre, tipo) = (&self.sobre, self.tipo);
        let Some(nombre) = &self.nombre else {
            return;
        };
        let signo = match tipo {
            TipoPase::Visita => "&",
            TipoPase::Obra => "&mut ",
        };
        let prestar = Op::Prestar {
            de: sobre.clone(),
            a: Some(nombre.clone()),
            tipo,
            elemento: None,
            tramo: None,
            motivo: None,
        };
        p.linea(
            &format!("let {nombre} = {signo}{sobre};"),
            Some(pieza),
            vec![prestar],
        );
    }

    /// Se usa: `println!("{vistazo}");` o `cambio.push('!');`.
    fn usar(&self, pieza: usize, p: &mut Programa) {
        let variable = self.nombre.as_ref().unwrap_or(&self.sobre).clone();
        let (codigo, op) = match self.tipo {
            TipoPase::Visita => (
                format!("println!(\"{{{variable}}}\");"),
                Op::Usar { variable },
            ),
            TipoPase::Obra => (
                format!("{variable}.push('!');"),
                Op::Modificar {
                    variable,
                    nuevo: Valor::Texto("!".into()),
                    capacidad: None,
                },
            ),
        };
        p.linea(&codigo, Some(pieza), vec![op]);
    }
}

/// El programa que forman los pases ya colocados. En cada hueco, primero nacen los que empiezan ahí,
/// después van las líneas sueltas y al final se usan los que acaban. Así, un pase con nombre coincide
/// con todo lo que comparta hueco con él. Dos líneas sueltas, en cambio, van una detrás de otra.
pub(super) fn programa(
    huecos: u8,
    duenos: &[String],
    pases: &[PaseSuelto],
    jugada: &[Option<u8>],
) -> Programa {
    let mut p = Programa::nuevo("memoria");
    let entrar = Op::Entrar {
        funcion: "main".into(),
        argumentos: Vec::new(),
        firma: None,
    };
    p.linea("fn main() {", None, vec![entrar]);
    for dueno in duenos {
        let mutable = pases
            .iter()
            .any(|p| p.sobre == *dueno && p.tipo == TipoPase::Obra);
        let mut_ = if mutable { "mut " } else { "" };
        let declarar = Op::Declarar {
            variable: dueno.clone(),
            tipo: None,
            mutable,
            valor: Some(Valor::Texto(dueno.clone())),
            capacidad: None,
        };
        p.linea(
            &format!("let {mut_}{dueno} = String::from(\"{dueno}\");"),
            None,
            vec![declarar],
        );
    }
    for hueco in 1..=huecos {
        for (n, (pase, inicio)) in pases.iter().zip(jugada).enumerate() {
            if *inicio == Some(hueco) {
                pase.nacer(n, &mut p);
            }
        }
        for con_nombre in [false, true] {
            for (n, (pase, inicio)) in pases.iter().zip(jugada).enumerate() {
                let acaba = inicio.is_some_and(|i| i + pase.largo - 1 == hueco);
                if acaba && pase.nombre.is_some() == con_nombre {
                    pase.usar(n, &mut p);
                }
            }
        }
    }
    p.linea("}", None, vec![Op::CerrarAmbito]);
    p
}

pub(super) fn forma(
    huecos: u8,
    duenos: &[String],
    pases: &[PaseSuelto],
    problemas: &mut Vec<String>,
) {
    if !(2..=20).contains(&huecos) {
        problemas.push(format!("huecos: {huecos}; tienen que ser entre 2 y 20"));
    }
    if pases.iter().all(|p| p.fijo.is_some()) {
        problemas.push("no hay ningún pase que colocar".into());
    }
    for p in pases {
        let nombre = p.nombre.as_deref().unwrap_or("(sin nombre)");
        if !duenos.contains(&p.sobre) {
            problemas.push(format!("pase {nombre}: no hay ningún dueño `{}`", p.sobre));
        }
        let ultimo = p
            .fijo
            .unwrap_or(1)
            .saturating_add(p.largo)
            .saturating_sub(1);
        if p.largo == 0 || p.fijo == Some(0) || ultimo > huecos {
            problemas.push(format!("pase {nombre}: no cabe en {huecos} huecos"));
        }
        if p.nombre.is_none() && p.largo != 1 {
            problemas.push("un pase sin nombre dura un solo hueco".into());
        }
    }
    let nombres: Vec<&String> = pases
        .iter()
        .filter_map(|p| p.nombre.as_ref())
        .chain(duenos)
        .collect();
    for (n, nombre) in nombres.iter().enumerate() {
        if nombres[..n].contains(nombre) {
            problemas.push(format!("`{nombre}` está repetido"));
        }
    }
}
