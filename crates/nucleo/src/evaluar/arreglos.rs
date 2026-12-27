//! Corregir «arreglar el error» (T06) y «encontrar el fallo» (T08; plan maestro 6.7.6).
//!
//! En los dos se cambia un trozo del programa y se compara, ficha a ficha, con los arreglos que ya se
//! compilaron. Uno que no está en la lista puede valer: aquí no hay compilador para probarlo.
//!
//! **Rust que se ve aquí:** `find` da un `Option`, y `map_or_else` dice qué hacer en cada caso: la
//! nota del arreglo, si se conoce, o «no lo sé» (paradas 8 y 15).

use super::{Correccion, Estado, Parte, Respuesta, Solucion, misma_cantidad, no_encaja};
use crate::contenido::{Conocida, Linea, ModoRespuesta, Reto};
use crate::error::ErrorNucleo;
use crate::fichas::{legible, lleva_ficha, mismo_codigo, mismos_codigos};

// rayos-x: inicio arreglar_error
/// Los textos puestos en las zonas del programa, uno por zona.
pub(super) fn zonas(
    reto: &Reto,
    prohibido: &[String],
    arreglos: &[Conocida<Vec<String>>],
    valores: &[String],
) -> Result<Correccion, ErrorNucleo> {
    let iniciales = reto.codigo.iter().flat_map(|c| c.iniciales());
    let iniciales: Vec<&str> = iniciales.collect();
    misma_cantidad(iniciales.len(), valores.len(), "zonas")?;
    if mismos_codigos(&iniciales, valores) {
        return Err(sin_cambios());
    }

    let conocido = arreglos.iter().find(|a| mismos_codigos(&a.valor, valores));
    let conjunto = match conocido {
        Some(arreglo) => {
            let mut parte = Parte::con_nota(arreglo);
            // La nota del recomendado dice por qué es el mejor, no qué sería mejor.
            let recomendado = arreglos.iter().find(|a| a.correcta);
            if recomendado.is_some_and(|r| std::ptr::eq(r, arreglo)) {
                parte.estado = Estado::Bien;
            }
            parte
        }
        None => match prohibido
            .iter()
            .find(|ficha| valores.iter().any(|v| lleva_ficha(v, ficha)))
        {
            Some(ficha) => Parte::nueva(
                Estado::Mal,
                Some(format!("En este reto no vale usar `{ficha}`.")),
            ),
            None => sin_conocer(valores.iter().map(String::as_str)),
        },
    };
    Ok(Correccion {
        partes: vec![Parte::nueva(conjunto.estado, None); valores.len()],
        conjunto: Some(conjunto),
        ..Correccion::default()
    })
}
// rayos-x: fin

// rayos-x: inicio encontrar_bug
/// La línea culpable y con qué se cambia.
pub(super) fn bug(
    reto: &Reto,
    modo: ModoRespuesta,
    lineas: &[Conocida<u32>],
    arreglos: &[Conocida<Linea>],
    linea: u32,
    texto: &str,
) -> Result<Correccion, ErrorNucleo> {
    super::comprobar_lineas(reto, &[linea])?;
    let mismo = |a: &&Conocida<Linea>| mismo_codigo(&a.valor.texto, texto);
    let conocido = match modo {
        ModoRespuesta::Elegir => Some(
            arreglos
                .iter()
                .find(mismo)
                .ok_or_else(|| no_encaja("ese arreglo no es de este reto"))?,
        ),
        ModoRespuesta::Escribir => {
            let original = reto
                .codigo
                .iter()
                .flat_map(|c| c.texto.lines())
                .nth(linea as usize - 1);
            if original.is_some_and(|original| mismo_codigo(original, texto)) {
                return Err(sin_cambios());
            }
            arreglos
                .iter()
                .filter(|a| a.valor.linea == linea)
                .find(mismo)
        }
    };
    // De las líneas que no son ni culpables ni tentadoras no hay nada que contar.
    let tocada = lineas.iter().find(|l| l.valor == linea);
    let tocada = tocada.map_or_else(|| Parte::nueva(Estado::Mal, None), Parte::de);
    let arreglo = conocido.map_or_else(|| sin_conocer([texto]), Parte::con_nota);
    Ok(vec![tocada, arreglo].into())
}
// rayos-x: fin

fn sin_cambios() -> ErrorNucleo {
    no_encaja("todavía no hay ningún cambio")
}

/// Ni entre los que valen ni entre los que no. Si no se puede leer como código, se dice por qué.
pub(super) fn sin_conocer<'a>(textos: impl IntoIterator<Item = &'a str>) -> Parte {
    let motivo = textos.into_iter().find_map(|t| legible(t).err());
    Parte::nueva(Estado::Desconocida, motivo.map(|m| m.to_string()))
}

/// Los arreglos que valen, con la respuesta que da cada uno.
pub(super) fn soluciones<T>(
    arreglos: &[Conocida<T>],
    respuesta: impl Fn(&T) -> Respuesta,
) -> Option<Vec<Solucion>> {
    let lista: Vec<Solucion> = arreglos
        .iter()
        .filter(|a| a.correcta)
        .map(|a| Solucion {
            respuesta: respuesta(&a.valor),
            comentario: a.comentario.clone(),
        })
        .collect();
    (!lista.is_empty()).then_some(lista)
}
