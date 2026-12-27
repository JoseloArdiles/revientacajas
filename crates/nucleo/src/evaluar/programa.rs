//! Corregir «escribir con red» (T13 en las paradas 0 a 4; plan maestro 2.4.3 y 6.7.8).
//!
//! Se escribe un programa entero y se compara con los que ya se compilaron. Los nombres que pide el
//! enunciado son obligatorios; los demás los pone cada cual, y solo cuenta el papel que hacen. Si no es
//! ninguno de los conocidos, no es un fallo: puede que funcione.
//!
//! **Rust que se ve aquí:** un `Err` no siempre es un fallo de quien juega. Si el texto no se puede
//! leer como Rust, el `match` lo convierte en «no lo sé», con el motivo (parada 11).

use super::{Correccion, Estado, Parte, Respuesta, Solucion, no_encaja};
use crate::error::ErrorNucleo;
use crate::fichas::{nombres as nombres_de, por_su_papel};

// rayos-x: inicio escribir_codigo
/// Compara lo que hace cada nombre, no cómo se llama. Nunca dice que un programa está mal: si no es
/// de los conocidos, no lo sabe.
pub(super) fn corregir(
    plantilla: Option<&str>,
    aceptados: &[String],
    obligatorios: &[String],
    texto: &str,
) -> Result<Correccion, ErrorNucleo> {
    if texto.trim().is_empty() || plantilla.is_some_and(|p| p.trim() == texto.trim()) {
        return Err(no_encaja("todavía no hay ningún programa"));
    }
    let parte = match por_su_papel(texto, obligatorios) {
        Err(motivo) => Parte::nueva(Estado::Desconocida, Some(motivo.to_string())),
        Ok(escrito) => {
            let es = |a: &&String| por_su_papel(a, obligatorios).is_ok_and(|a| a == escrito);
            match aceptados.iter().find(es) {
                Some(_) => Parte::nueva(Estado::Bien, None),
                None => {
                    let suyos = nombres_de(texto);
                    let falta = obligatorios.iter().find(|n| !suyos.contains(n));
                    let nota = falta.map(|n| {
                        format!("El enunciado pide el nombre `{n}`, y en este programa no está.")
                    });
                    Parte::nueva(Estado::Desconocida, nota)
                }
            }
        }
    };
    Ok(vec![parte].into())
}
// rayos-x: fin

pub(super) fn soluciones(aceptados: &[String]) -> Option<Vec<Solucion>> {
    let lista = aceptados.iter().map(|texto| Solucion {
        respuesta: Respuesta::Programa {
            texto: texto.clone(),
        },
        comentario: None,
    });
    (!aceptados.is_empty()).then(|| lista.collect())
}
