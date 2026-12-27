//! Corregir cada reto con el propio núcleo, antes de publicarlo (6.7).
//!
//! `--verificar` comprueba que lo que dice el reto es lo que hace `rustc`. Esto comprueba lo que falta:
//! que el juego lo corregirá así. Una respuesta incorrecta que, ficha a ficha, es igual que una
//! aceptada pasaría todas las demás pruebas y daría por buena la mala.
//!
//! **Rust que se ve aquí:** un `match` sobre dos `bool` a la vez, lo que tenía que pasar y lo que
//! ha pasado. Solo hay mensaje en las dos parejas que no coinciden (parada 8).

use nucleo::contenido::{Conocida, Cuerpo, Hueco, Reto};
use nucleo::evaluar::{evaluar, soluciones};
use nucleo::{Baraja, Respuesta, Veredicto};

use super::Problemas;

/// Comprueba un reto ya compilado. Los de un tipo que el núcleo aún no corrige se dejan pasar.
pub fn comprobar(reto: &Reto, ruta: &str, problemas: &mut Problemas) {
    if !reto.cuerpo.se_corrige() {
        return;
    }
    // Da igual cómo se baraje: lo que cambia es el orden, no lo que se corrige.
    let baraja = Baraja::default();
    let soluciones = match soluciones(reto, baraja) {
        Ok(soluciones) => soluciones,
        Err(error) => {
            problemas.error(ruta, "", error.to_string());
            return;
        }
    };
    let mut probar = |que: &str, respuesta: Respuesta, abre: bool| {
        let mensaje = match evaluar(reto, baraja, &respuesta) {
            Err(error) => error.to_string(),
            Ok(explicacion) => {
                let abierta = matches!(
                    explicacion.veredicto,
                    Veredicto::Abierta | Veredicto::AbiertaConNota
                );
                match (abre, abierta) {
                    (true, false) => "el juego la daría por mala".to_string(),
                    (false, true) => "el juego la daría por buena: para el analizador léxico es igual que una aceptada".to_string(),
                    _ => return,
                }
            }
        };
        problemas.error(ruta, que, mensaje);
    };

    for (n, solucion) in soluciones.iter().enumerate() {
        probar(
            &format!("la solución {}", n + 1),
            solucion.respuesta.clone(),
            true,
        );
    }
    // Y cada respuesta conocida, buena o mala.
    match (&reto.cuerpo, &soluciones[0].respuesta) {
        (
            Cuerpo::Hueco {
                huecos,
                combinaciones,
                ..
            },
            Respuesta::Huecos { valores: canonica },
        ) => {
            for (que, valores, abre) in respuestas_conocidas(huecos, combinaciones, canonica) {
                probar(&que, Respuesta::Huecos { valores }, abre);
            }
        }
        (Cuerpo::Arreglar { arreglos, .. }, Respuesta::Zonas { .. }) => {
            for a in arreglos {
                let valores = a.valor.clone();
                let que = format!("[arreglar]: «{}»", valores.join("», «"));
                probar(&que, Respuesta::Zonas { valores }, a.correcta);
            }
        }
        (Cuerpo::EncontrarBug { arreglos, .. }, _) => {
            for a in arreglos {
                let respuesta = Respuesta::Bug {
                    linea: a.valor.linea,
                    arreglo: a.valor.texto.clone(),
                };
                let que = format!("[encontrar_bug]: «{}»", a.valor.texto.trim());
                probar(&que, respuesta, a.correcta);
            }
        }
        (
            Cuerpo::CompletarMatch {
                paleta,
                combinaciones,
                ..
            },
            _,
        ) => {
            for c in combinaciones {
                let patrones: Vec<String> = c
                    .valor
                    .iter()
                    .map(|p| paleta[usize::from(*p)].clone())
                    .collect();
                let que = format!("[completar_match]: «{}»", patrones.join("», «"));
                probar(&que, Respuesta::Brazos { patrones }, c.correcta);
            }
        }
        _ => {}
    }
}

/// Todas las respuestas que conoce un reto de huecos, enteras, y si tienen que abrir.
fn respuestas_conocidas(
    huecos: &[Hueco],
    combinaciones: &[Conocida<Vec<String>>],
    canonica: &[String],
) -> Vec<(String, Vec<String>, bool)> {
    let mut lista = Vec::new();
    for c in combinaciones {
        let que = format!("[hueco]: «{}»", c.valor.join("», «"));
        lista.push((que, c.valor.clone(), c.correcta));
    }
    for (n, hueco) in huecos.iter().enumerate() {
        for r in &hueco.respuestas {
            // Si se juzgan juntos, que uno valga solo lo dice la combinación.
            if r.correcta && !combinaciones.is_empty() {
                continue;
            }
            let mut valores = canonica.to_vec();
            valores[n] = r.valor.clone();
            let que = format!("[[hueco.huecos]] {}: «{}»", n + 1, r.valor);
            lista.push((que, valores, r.correcta));
        }
    }
    lista
}
