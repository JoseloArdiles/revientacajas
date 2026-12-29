//! Corregir «rellenar el hueco» (T04; plan maestro 6.7.3).
//!
//! Cada hueco se compara, ficha a ficha, con las respuestas que ya se compilaron. Hay retos en los
//! que lo que vale en uno depende de lo que se ponga en otro: esos traen combinaciones, y se juzgan
//! todos juntos.
//!
//! **Rust que se ve aquí:** los iteradores son perezosos. `partes` describe cómo se corrige cada
//! hueco, pero no corrige ninguno hasta el `collect` (parada 15).

use super::{Correccion, Estado, Parte, Respuesta, Solucion, misma_cantidad, no_encaja};
use crate::contenido::{Conocida, Hueco, ModoRespuesta};
use crate::error::ErrorNucleo;
use crate::fichas::{mismo_codigo, mismos_codigos};

// rayos-x: inicio rellenar_hueco
/// Primero mira si la combinación entera es conocida. Si no lo es, corrige los huecos uno a uno.
pub(super) fn corregir(
    modo: ModoRespuesta,
    fichas: &[String],
    huecos: &[Hueco],
    combinaciones: &[Conocida<Vec<String>>],
    valores: &[String],
) -> Result<Correccion, ErrorNucleo> {
    misma_cantidad(huecos.len(), valores.len(), "huecos")?;
    if valores.iter().any(|v| v.trim().is_empty()) {
        return Err(no_encaja("queda algún hueco sin rellenar"));
    }
    if modo == ModoRespuesta::Elegir && valores.iter().any(|v| !fichas.contains(v)) {
        return Err(no_encaja("esa ficha no es de este reto"));
    }

    // Los huecos que se juzgan juntos: lo que cuenta es la combinación entera.
    let combinacion = combinaciones
        .iter()
        .find(|c| mismos_codigos(&c.valor, valores));
    if let Some(combinacion) = combinacion {
        let conjunto = Parte::con_nota(combinacion);
        let cada_uno = Parte::nueva(Estado::segun(combinacion.correcta), None);
        return Ok(Correccion {
            partes: vec![cada_uno; valores.len()],
            conjunto: Some(conjunto),
            ..Correccion::default()
        });
    }

    let juntos = !combinaciones.is_empty();
    let partes = huecos.iter().zip(valores).map(|(hueco, valor)| {
        hueco
            .respuestas
            .iter()
            .find(|r| mismo_codigo(&r.valor, valor))
            // Si se juzgan juntos y la combinación no se conoce, que uno valga no dice nada.
            .filter(|r| !(juntos && r.correcta))
            .map_or_else(|| sin_conocer(modo, valor), Parte::con_nota)
    });
    Ok(partes.collect::<Vec<_>>().into())
}
// rayos-x: fin

/// Las fichas para quien prefiere no teclear un hueco que se escribe: lo que va en cada uno y, de trampa, lo que
/// se suele poner en su lugar.
pub(crate) fn fichas(huecos: &[Hueco], combinaciones: &[Conocida<Vec<String>>]) -> Vec<String> {
    let mut fichas: Vec<String> = Vec::new();
    let mut anadir = |texto: &String| {
        if !fichas.iter().any(|f| mismo_codigo(f, texto)) {
            fichas.push(texto.clone());
        }
    };
    if let Some(canonica) = combinaciones.iter().find(|c| c.correcta) {
        let malas = combinaciones.iter().filter(|c| !c.correcta);
        for combinacion in std::iter::once(canonica).chain(malas) {
            combinacion.valor.iter().for_each(&mut anadir);
        }
    }
    for hueco in huecos {
        let buena = hueco.respuestas.iter().find(|r| r.correcta);
        let malas = hueco.respuestas.iter().filter(|r| !r.correcta);
        buena
            .into_iter()
            .chain(malas)
            .for_each(|r| anadir(&r.valor));
    }
    fichas
}

/// Un valor que no está en ninguna lista. Si se elegía entre fichas, está mal: las que valen están
/// todas. Si se escribía, puede que valga, y aquí no hay compilador para probarlo.
fn sin_conocer(modo: ModoRespuesta, valor: &str) -> Parte {
    match modo {
        ModoRespuesta::Elegir => Parte::nueva(Estado::Mal, None),
        ModoRespuesta::Escribir => super::arreglos::sin_conocer([valor]),
    }
}

/// La canónica y, después, cada una de las otras que valen con los demás huecos como en la canónica.
/// `None` si algún hueco no tiene ninguna.
pub(super) fn soluciones(
    huecos: &[Hueco],
    combinaciones: &[Conocida<Vec<String>>],
) -> Option<Vec<Solucion>> {
    let solucion = |valores: Vec<String>, comentario: &Option<String>| Solucion {
        respuesta: Respuesta::Huecos { valores },
        comentario: comentario.clone(),
    };
    if !combinaciones.is_empty() {
        let lista: Vec<Solucion> = combinaciones
            .iter()
            .filter(|c| c.correcta)
            .map(|c| solucion(c.valor.clone(), &c.comentario))
            .collect();
        return (!lista.is_empty()).then_some(lista);
    }
    let canonicas: Vec<&Conocida> = huecos
        .iter()
        .map(|h| h.respuestas.iter().find(|r| r.correcta))
        .collect::<Option<_>>()?;
    let canonica: Vec<String> = canonicas.iter().map(|c| c.valor.clone()).collect();
    // La nota de la canónica se enseña si solo hay un hueco: con más, no se sabría de cuál es.
    let nota = match &canonicas[..] {
        [unica] => unica.comentario.clone(),
        _ => None,
    };
    let mut lista = vec![solucion(canonica.clone(), &nota)];
    for (n, hueco) in huecos.iter().enumerate() {
        for otra in hueco.respuestas.iter().filter(|r| r.correcta).skip(1) {
            let mut valores = canonica.clone();
            valores[n] = otra.valor.clone();
            lista.push(solucion(valores, &otra.comentario));
        }
    }
    Some(lista)
}
