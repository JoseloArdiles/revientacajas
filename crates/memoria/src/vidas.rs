//! Primera pasada del comprobador: los **tiempos de vida** de los pases (NLL, plan 6.9.4).
//!
//! Antes de aplicar nada, se recorre el guion entero y se calcula, para cada pase guardado en una
//! variable, el último paso en que se usa esa variable. Desde Rust 2018 un préstamo vive hasta su
//! último uso, no hasta la `}`: enseñar la regla antigua sería enseñar algo falso.
//!
//! Que la vida se calcule para todo el programa no quiere decir que la lámina la enseñe entera
//! desde el principio: antes de responder, la cinta se dibuja abierta hasta la línea actual
//! (6.9.7).

use crate::guion::{Op, Paso};

/// Para cada operación `pasos[i].ops[j]` que crea un pase guardado en una variable, el paso y la
/// línea de su último uso. `None` en las demás operaciones.
pub type Vidas = Vec<Vec<Option<(usize, u16)>>>;

/// Calcula la vida de cada pase que se guarda en una variable.
///
/// El pase de `let pase_a = &mut plano;` vive hasta el último paso que **usa** `pase_a` (ver
/// [`Op::usa`]). Si más adelante otra variable se llama también `pase_a` (sombreado), sus usos ya
/// no cuentan: desde ahí ese nombre es otro casillero.
pub fn calcular(pasos: &[Paso]) -> Vidas {
    pasos
        .iter()
        .enumerate()
        .map(|(k, paso)| {
            paso.ops
                .iter()
                .enumerate()
                .map(|(j, op)| match op {
                    Op::Prestar { a: Some(v), .. } => Some(ultimo_uso(pasos, v, k, j)),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

/// El último paso (y su línea) que usa `variable` después de la operación `j` del paso `desde`.
fn ultimo_uso(pasos: &[Paso], variable: &str, desde: usize, j: usize) -> (usize, u16) {
    let mut fin = (desde, pasos[desde].linea);
    // Las operaciones que vienen detrás en el mismo paso también cuentan.
    let resto_del_paso = pasos[desde].ops.iter().skip(j + 1).map(|op| (desde, op));
    let pasos_siguientes = pasos
        .iter()
        .enumerate()
        .skip(desde + 1)
        .flat_map(|(i, p)| p.ops.iter().map(move |op| (i, op)));
    for (i, op) in resto_del_paso.chain(pasos_siguientes) {
        if op.usa(variable) {
            fin = (i, pasos[i].linea);
        }
        if op.declara(variable) {
            break;
        }
    }
    fin
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::guion::TipoPase;

    fn paso(linea: u16, ops: Vec<Op>) -> Paso {
        Paso {
            linea,
            ops,
            narracion: String::new(),
            hipotesis: None,
        }
    }

    fn prestar(de: &str, a: &str) -> Op {
        Op::Prestar {
            de: de.into(),
            a: Some(a.into()),
            tipo: TipoPase::Obra,
            elemento: None,
            motivo: None,
        }
    }

    fn usar(v: &str) -> Op {
        Op::Usar { variable: v.into() }
    }

    #[test]
    fn el_pase_vive_hasta_su_ultimo_uso() {
        let pasos = vec![
            paso(3, vec![prestar("plano", "pase_a")]),
            paso(4, vec![prestar("plano", "pase_b")]),
            paso(5, vec![usar("pase_a")]),
            paso(6, vec![usar("pase_b")]),
        ];
        let vidas = calcular(&pasos);
        assert_eq!(vidas[0][0], Some((2, 5)));
        assert_eq!(vidas[1][0], Some((3, 6)));
    }

    #[test]
    fn un_pase_que_no_se_usa_vive_solo_en_su_paso() {
        let pasos = vec![
            paso(3, vec![prestar("plano", "pase")]),
            paso(4, vec![usar("plano")]),
        ];
        assert_eq!(calcular(&pasos)[0][0], Some((0, 3)));
    }

    #[test]
    fn el_sombreado_corta_la_vida() {
        let pasos = vec![
            paso(3, vec![prestar("plano", "pase")]),
            paso(4, vec![prestar("otro", "pase")]),
            paso(5, vec![usar("pase")]),
        ];
        let vidas = calcular(&pasos);
        assert_eq!(
            vidas[0][0],
            Some((0, 3)),
            "el uso de la línea 5 es del pase nuevo"
        );
        assert_eq!(vidas[1][0], Some((2, 5)));
    }
}
