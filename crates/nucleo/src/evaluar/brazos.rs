//! Corregir «completar el `match`» (T09; plan maestro 6.7.6).
//!
//! `cargo xtask contenido --verificar` compiló **todas** las combinaciones de la paleta, así que de
//! cualquiera se puede enseñar lo que dice `rustc`.
//!
//! **Rust que se ve aquí:** un `?` dentro de un *closure* sale del *closure*, no de la función.
//! Así, un patrón que no está en la paleta se queda en `None` y los demás siguen (paradas 11 y 15).

use super::{Correccion, Estado, Parte, Respuesta, Solucion, misma_cantidad, no_encaja};
use crate::contenido::{Conocida, ModoRespuesta};
use crate::error::ErrorNucleo;
use crate::fichas::mismo_codigo;

// rayos-x: inicio completar_match
/// Primero, brazo a brazo: un patrón está bien si vale en alguna combinación buena. Después, lo que
/// dice el compilador de todos a la vez.
pub(super) fn corregir(
    modo: ModoRespuesta,
    paleta: &[String],
    fichas: &[Conocida],
    combinaciones: &[Conocida<Vec<u8>>],
    patrones: &[String],
) -> Result<Correccion, ErrorNucleo> {
    let brazos = combinaciones.first().map_or(0, |c| c.valor.len());
    misma_cantidad(brazos, patrones.len(), "brazos")?;
    if patrones.iter().any(|p| p.trim().is_empty()) {
        return Err(no_encaja("queda algún brazo sin patrón"));
    }
    // El puesto en la paleta de cada patrón. Al escribir, puede no estar.
    let puestos: Vec<Option<u8>> = patrones
        .iter()
        .map(|p| Some(paleta.iter().position(|f| mismo_codigo(f, p))? as u8))
        .collect();
    if modo == ModoRespuesta::Elegir && puestos.contains(&None) {
        return Err(no_encaja("ese patrón no es de este reto"));
    }

    let partes = puestos.iter().enumerate().map(|(brazo, puesto)| {
        let Some(puesto) = *puesto else {
            return super::arreglos::sin_conocer([patrones[brazo].as_str()]);
        };
        // Una ficha vale en un brazo si lo hace en alguna combinación buena.
        let vale = combinaciones
            .iter()
            .any(|c| c.correcta && c.valor[brazo] == puesto);
        let ficha = &paleta[usize::from(puesto)];
        fichas
            .iter()
            .find(|f| f.correcta == vale && f.valor == *ficha)
            .map_or_else(|| Parte::nueva(Estado::segun(vale), None), Parte::con_nota)
    });
    let partes: Vec<Parte> = partes.collect();
    // Lo que pasa al compilar el programa con todos puestos.
    let combinacion = combinaciones
        .iter()
        .find(|c| c.valor.iter().zip(&puestos).all(|(a, b)| Some(*a) == *b));
    Ok(Correccion {
        partes,
        conjunto: combinacion.filter(|c| !c.correcta).map(Parte::de),
        ..Correccion::default()
    })
}
// rayos-x: fin

/// La primera es la canónica.
pub(super) fn soluciones(
    paleta: &[String],
    fichas: &[Conocida],
    combinaciones: &[Conocida<Vec<u8>>],
) -> Option<Vec<Solucion>> {
    let lista: Vec<Solucion> = combinaciones
        .iter()
        .filter(|c| c.correcta)
        .map(|c| {
            let patrones: Vec<String> = c
                .valor
                .iter()
                .filter_map(|p| paleta.get(usize::from(*p)).cloned())
                .collect();
            // Con más de un brazo, no se sabría de cuál es la nota.
            let nota = match &patrones[..] {
                [unico] => fichas.iter().find(|f| f.correcta && f.valor == *unico),
                _ => None,
            };
            Solucion {
                comentario: nota.and_then(|f| f.comentario.clone()),
                respuesta: Respuesta::Brazos { patrones },
            }
        })
        .collect();
    (!lista.is_empty()).then_some(lista)
}
