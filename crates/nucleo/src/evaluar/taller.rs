//! Las respuestas que no están en ninguna lista, en la app de escritorio (plan maestro 2.4.5).
//!
//! En la web una respuesta desconocida se queda sin corregir: ni acierto ni fallo. En el escritorio hay
//! un compilador, así que se le pregunta. El núcleo no compila nada; hace las otras dos mitades:
//!
//! 1. [`para_el_taller`] monta el programa del reto con esa respuesta puesta y dice qué debería verse.
//! 2. [`dictar`] apunta en la explicación lo que contestó el taller.
//!
//! **Rust que se ve aquí:** `?` también sirve con `Option`: en cuanto falta algo, la función acaba
//! y devuelve `None` (parada 11).

use serde::Serialize;

use super::{Estado, Explicacion, Parte, Respuesta, Veredicto, evaluar};
use crate::baraja::Baraja;
use crate::contenido::{ArchivoExtra, Conocida, Cuerpo, Dictamen, Reto, RetoId, Salida};

const FUNCIONA: &str = "Tu respuesta no estaba en mis planos y funciona: la apunto.";
const NO_FUNCIONA: &str = "Tu respuesta no estaba en mis planos. La he probado y no funciona.";

/// Un programa para que el taller lo compile y lo ejecute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ParaElTaller {
    pub reto: RetoId,
    /// El primero es siempre `src/main.rs`.
    pub archivos: Vec<ArchivoExtra>,
    /// Lo que tiene que verse para que la respuesta valga.
    pub salida: Salida,
}

/// El programa que hay que probar para saber si vale `respuesta`. `None` si el núcleo ya sabe
/// corregirla, o si no basta con compilar: por ejemplo, si falta un nombre que pide el enunciado.
pub fn para_el_taller(reto: &Reto, respuesta: &Respuesta) -> Option<ParaElTaller> {
    // Lo que se escribe no se baraja: vale cualquier baraja.
    let explicacion = evaluar(reto, Baraja::default(), respuesta).ok()?;
    if explicacion.veredicto != Veredicto::Desconocida {
        return None;
    }
    let codigo = reto.codigo.as_ref();
    let (programa, salida) = match (&reto.cuerpo, respuesta) {
        (Cuerpo::Hueco { .. }, Respuesta::Huecos { valores }) => {
            (codigo?.con(valores), de_verdad(reto)?)
        }
        (Cuerpo::CompletarMatch { .. }, Respuesta::Brazos { patrones }) => {
            (codigo?.con(patrones), de_verdad(reto)?)
        }
        (
            Cuerpo::Arreglar {
                salida_esperada, ..
            },
            Respuesta::Zonas { valores },
        ) => (codigo?.con(valores), sin_panico(salida_esperada)),
        (
            Cuerpo::Arreglar {
                salida_esperada, ..
            },
            Respuesta::Programa { texto },
        ) => (texto.clone(), sin_panico(salida_esperada)),
        (
            Cuerpo::EncontrarBug {
                salida_esperada, ..
            },
            Respuesta::Bug { linea, arreglo },
        ) => {
            let lineas = codigo?.texto.lines().enumerate();
            let con_el_arreglo: Vec<&str> = lineas
                .map(|(n, original)| match n + 1 == *linea as usize {
                    true => arreglo.as_str(),
                    false => original,
                })
                .collect();
            (
                con_el_arreglo.join("\n") + "\n",
                sin_panico(salida_esperada),
            )
        }
        (Cuerpo::Escribir { nombres, .. }, Respuesta::Programa { texto }) => {
            let suyos = crate::fichas::nombres(texto);
            if nombres.iter().any(|n| !suyos.contains(n)) {
                return None;
            }
            (texto.clone(), de_verdad(reto)?)
        }
        _ => return None,
    };
    let principal = ArchivoExtra {
        ruta: "src/main.rs".into(),
        codigo: programa,
        biblioteca: None,
    };
    let mut archivos = vec![principal];
    archivos.extend(reto.archivos.iter().cloned());
    Some(ParaElTaller {
        reto: reto.id.clone(),
        archivos,
        salida,
    })
}

/// Lo que se ve al ejecutar el programa del reto con su respuesta canónica.
fn de_verdad(reto: &Reto) -> Option<Salida> {
    match reto.dictamen.as_ref()? {
        Dictamen::Compila { salida } => Some(sin_panico(salida)),
        Dictamen::Panico { salida, .. } => Some(Salida {
            texto: salida.clone(),
            panico: true,
        }),
        Dictamen::NoCompila { .. } | Dictamen::NoTermina => None,
    }
}

fn sin_panico(texto: &str) -> Salida {
    Salida {
        texto: texto.into(),
        panico: false,
    }
}

/// Corrige con lo que dijo el taller una respuesta que el núcleo no conocía. Las demás no las toca: si
/// el contenido ya sabe algo de una respuesta, manda el contenido.
pub(crate) fn dictar(explicacion: &mut Explicacion, funciona: bool) {
    if explicacion.veredicto != Veredicto::Desconocida {
        return;
    }
    let (veredicto, estado, nota) = match funciona {
        true => (Veredicto::AbiertaConNota, Estado::BienConNota, FUNCIONA),
        false => (Veredicto::Alarma, Estado::Mal, NO_FUNCIONA),
    };
    explicacion.veredicto = veredicto;
    for parte in explicacion
        .partes
        .iter_mut()
        .chain(&mut explicacion.conjunto)
    {
        if parte.estado == Estado::Desconocida {
            parte.estado = estado;
        }
    }
    explicacion.conjunto = Some(Parte::nueva(estado, Some(nota.into())));
}

/// El programa entero, cambiado a mano (T06 en el escritorio, si el reto lo permite). Si es alguno de
/// los arreglos conocidos, se corrige como él.
pub(super) fn programa_arreglado(
    reto: &Reto,
    prohibido: &[String],
    arreglos: &[Conocida<Vec<String>>],
    texto: &str,
) -> Result<super::Correccion, crate::error::ErrorNucleo> {
    use crate::fichas::{lleva_ficha, mismo_codigo};
    let codigo = reto.codigo.as_ref().ok_or(super::SIN_CORREGIR)?;
    if texto.trim().is_empty() || mismo_codigo(&codigo.texto, texto) {
        return Err(super::no_encaja("todavía no hay ningún cambio"));
    }
    let mut conocidos = arreglos.iter();
    if let Some(conocido) = conocidos.find(|a| mismo_codigo(&codigo.con(&a.valor), texto)) {
        return Ok(vec![Parte::con_nota(conocido)].into());
    }
    // Una ficha que ya estaba en el programa no la ha puesto quien juega.
    let nueva = |ficha: &&String| lleva_ficha(texto, ficha) && !lleva_ficha(&codigo.texto, ficha);
    let parte = match prohibido.iter().find(nueva) {
        Some(ficha) => {
            let nota = format!("En este reto no vale usar `{ficha}`.");
            Parte::nueva(Estado::Mal, Some(nota))
        }
        None => super::arreglos::sin_conocer([texto]),
    };
    Ok(vec![parte].into())
}
