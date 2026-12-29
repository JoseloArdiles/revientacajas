//! M4, **el turno de guardia** (parada 13): hasta cuándo puede durar un pase.
//!
//! Cada dueño está de turno unas horas: vive en un bloque `{ }` y desaparece al cerrarlo. Se estira o
//! se encoge cada pase para que siempre haya alguien de guardia, sin que ninguno dure más que el dueño
//! al que mira (E0597).

use serde::{Deserialize, Serialize};

use super::{ClasePieza, PiezaDeJuego, Programa, VistaMinijuego};
use crate::guion::{Op, TipoPase, Valor};

/// Un dueño y las horas en las que está, incluidas las dos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct DuenoDeTurno {
    pub nombre: String,
    pub desde: u8,
    pub hasta: u8,
}
json::campos! { DuenoDeTurno { nombre, desde, hasta } }

/// Un pase que nace a una hora fija y se estira hasta donde se quiera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaseDeGuardia {
    pub nombre: String,
    pub sobre: String,
    pub desde: u8,
}
json::campos! { PaseDeGuardia { nombre, sobre, desde } }

impl PaseDeGuardia {
    pub(super) fn pieza(&self, horas: u8) -> PiezaDeJuego {
        let nombre = format!("pase `{}` sobre `{}`", self.nombre, self.sobre);
        let sitios = (self.desde..=horas).collect();
        PiezaDeJuego {
            sobre: Some(self.sobre.clone()),
            ..PiezaDeJuego::nueva(ClasePieza::Visita, nombre, sitios)
        }
    }
}

/// En cada hora: entran los dueños, nacen los pases, se usan por última vez los que acaban y se van
/// los dueños.
pub(super) fn programa(
    horas: u8,
    duenos: &[DuenoDeTurno],
    pases: &[PaseDeGuardia],
    jugada: &[Option<u8>],
) -> Programa {
    let mut p = Programa::nuevo("memoria");
    let entrar = Op::Entrar {
        funcion: "main".into(),
        argumentos: Vec::new(),
        firma: None,
    };
    p.linea("fn main() {", None, vec![entrar]);
    // Fuera de los bloques, para que un pase pueda durar más que su dueño.
    for pase in pases {
        let declarar = Op::Declarar {
            variable: pase.nombre.clone(),
            tipo: Some("&String".into()),
            mutable: false,
            valor: None,
            capacidad: None,
        };
        p.linea(&format!("let {};", pase.nombre), None, vec![declarar]);
    }
    for hora in 1..=horas {
        // Si entran dos a la vez, primero el que más tarda en irse: su bloque va por fuera.
        for hasta in (hora..=horas).rev() {
            for d in duenos
                .iter()
                .filter(|d| (d.desde, d.hasta) == (hora, hasta))
            {
                p.linea("{", None, vec![Op::AbrirAmbito]);
                let declarar = Op::Declarar {
                    variable: d.nombre.clone(),
                    tipo: None,
                    mutable: false,
                    valor: Some(Valor::Texto(d.nombre.clone())),
                    capacidad: None,
                };
                let codigo = format!("let {0} = String::from(\"{0}\");", d.nombre);
                p.linea(&codigo, None, vec![declarar]);
            }
        }
        for (n, pase) in pases.iter().enumerate().filter(|(_, p)| p.desde == hora) {
            let prestar = Op::Prestar {
                de: pase.sobre.clone(),
                a: Some(pase.nombre.clone()),
                tipo: TipoPase::Visita,
                elemento: None,
                tramo: None,
                motivo: None,
            };
            let codigo = format!("{} = &{};", pase.nombre, pase.sobre);
            p.linea(&codigo, Some(n), vec![prestar]);
        }
        for (n, (pase, hasta)) in pases.iter().zip(jugada).enumerate() {
            if *hasta == Some(hora) {
                let usar = Op::Usar {
                    variable: pase.nombre.clone(),
                };
                p.linea(
                    &format!("println!(\"{{{}}}\");", pase.nombre),
                    Some(n),
                    vec![usar],
                );
            }
        }
        for _ in duenos.iter().filter(|d| d.hasta == hora) {
            p.linea("}", None, vec![Op::CerrarAmbito]);
        }
    }
    p.linea("}", None, vec![Op::CerrarAmbito]);
    p
}

/// Tiene que haber alguien de guardia a cada hora.
pub(super) fn juzgar(
    pases: &[PaseDeGuardia],
    (desde, hasta): (u8, u8),
    jugada: &[Option<u8>],
    vista: &mut VistaMinijuego,
) {
    let sola = (desde..=hasta).find(|&hora| {
        !pases
            .iter()
            .zip(jugada)
            .any(|(p, fin)| p.desde <= hora && fin.is_some_and(|f| f >= hora))
    });
    if let Some(hora) = sola {
        vista.pega = Some(format!("A la hora {hora} no hay nadie de guardia."));
    }
}

pub(super) fn forma(
    horas: u8,
    duenos: &[DuenoDeTurno],
    pases: &[PaseDeGuardia],
    (desde, hasta): (u8, u8),
    problemas: &mut Vec<String>,
) {
    if !(2..=20).contains(&horas) {
        problemas.push(format!("horas: {horas}; tienen que ser entre 2 y 20"));
    }
    if desde == 0 || desde > hasta || hasta > horas {
        problemas.push(format!(
            "cubrir: de {desde} a {hasta} no son horas del turno"
        ));
    }
    if pases.is_empty() {
        problemas.push("no hay ningún pase".into());
    }
    for (n, d) in duenos.iter().enumerate() {
        if d.desde == 0 || d.desde > d.hasta || d.hasta > horas {
            problemas.push(format!("dueño `{}`: sus horas no son del turno", d.nombre));
        }
        // Cada dueño vive en su bloque `{ }`: o uno va dentro del otro, o no coinciden.
        for otro in &duenos[..n] {
            let cruzados = (otro.desde < d.desde && d.desde <= otro.hasta && otro.hasta < d.hasta)
                || (d.desde < otro.desde && otro.desde <= d.hasta && d.hasta < otro.hasta);
            if cruzados {
                problemas.push(format!(
                    "`{}` y `{}` se cruzan: un bloque `{{ }}` no puede acabar a mitad de otro",
                    otro.nombre, d.nombre
                ));
            }
        }
    }
    for p in pases {
        match duenos.iter().find(|d| d.nombre == p.sobre) {
            None => problemas.push(format!(
                "pase `{}`: no hay ningún dueño `{}`",
                p.nombre, p.sobre
            )),
            Some(d) if p.desde < d.desde || p.desde > d.hasta => problemas.push(format!(
                "pase `{}`: nace a una hora en la que `{}` no está",
                p.nombre, d.nombre
            )),
            Some(_) => {}
        }
    }
    let nombres: Vec<&String> = duenos
        .iter()
        .map(|d| &d.nombre)
        .chain(pases.iter().map(|p| &p.nombre))
        .collect();
    for (n, nombre) in nombres.iter().enumerate() {
        if nombres[..n].contains(nombre) {
            problemas.push(format!("`{nombre}` está repetido"));
        }
    }
}
