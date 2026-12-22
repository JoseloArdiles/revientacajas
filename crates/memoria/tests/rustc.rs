//! La triple coherencia con el `rustc` de verdad (plan 6.9.8, garantía 1, y criterio de S3).
//!
//! Cada programa se compila con el taller (`rustc` 1.100 hacia `wasm32-wasip1`) y se exige que el
//! guion, el comprobador de juguete y `rustc` digan lo mismo: el código del error, la línea
//! principal y **las mismas líneas relacionadas**. Si compila, se ejecuta: lo que imprime, dónde
//! entra en pánico, qué ensayos pasan y en qué orden se vacían las taquillas.
//!
//! Además de los guiones de `contenido/`, están los de `tests/casos/`: más de cien programas
//! pequeños, uno por cada regla que modela el comprobador.

mod comun;

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use comun::{casos, guiones, leer_carpeta, realidad, rustc};
use memoria::verificar::veredicto_del_comprobador;
use memoria::{Guion, Veredicto, resolver, validar, verificar};
use taller::ejecutar::Ejecutor;

/// Compila varios guiones a la vez y junta los problemas de todos.
fn comprobar(guiones: &[(Guion, Option<String>)]) {
    let Some(rustc) = rustc() else { return };
    let ejecutor = Ejecutor::nuevo().expect("wasmtime funciona");
    let siguiente = AtomicUsize::new(0);
    let fallos = Mutex::new(Vec::new());
    std::thread::scope(|hilos| {
        for _ in 0..4 {
            hilos.spawn(|| {
                while let Some((guion, espera)) =
                    guiones.get(siguiente.fetch_add(1, Ordering::Relaxed))
                {
                    let realidad = realidad(&rustc, &ejecutor, guion);
                    let mut problemas = verificar(guion, &realidad).err().unwrap_or_default();
                    if let Some(espera) = espera
                        && realidad.rustc.describir() != *espera
                    {
                        problemas
                            .push(format!("ahora rustc dice «{}»", realidad.rustc.describir()));
                    }
                    if !problemas.is_empty() {
                        let texto = format!("{}:\n  - {}", guion.id, problemas.join("\n  - "));
                        fallos.lock().unwrap().push(texto);
                    }
                }
            });
        }
    });
    let mut fallos = fallos.into_inner().unwrap();
    fallos.sort();
    assert!(
        fallos.is_empty(),
        "{} fallan:\n{}",
        fallos.len(),
        fallos.join("\n")
    );
}

#[test]
fn los_guiones_coinciden_con_rustc() {
    let guiones: Vec<_> = guiones().into_iter().map(|(_, g)| (g, None)).collect();
    comprobar(&guiones);
}

#[test]
fn los_casos_coinciden_con_rustc() {
    let casos: Vec<_> = casos().into_iter().map(|(g, e)| (g, Some(e))).collect();
    comprobar(&casos);
}

/// Sin `rustc`: lo que dice el comprobador de juguete es lo que dijo `rustc` al escribir el caso.
#[test]
fn el_comprobador_da_lo_esperado() {
    let mut fallos = Vec::new();
    for (guion, espera) in casos() {
        let mut problemas = validar(&guion);
        match resolver(&guion) {
            Ok(resuelto) => {
                let dice = veredicto_del_comprobador(&resuelto).describir();
                if dice != espera {
                    problemas.push(format!("dice «{dice}» y es «{espera}»"));
                }
            }
            Err(e) => problemas.push(e.to_string()),
        }
        if !problemas.is_empty() {
            fallos.push(format!("{}:\n  - {}", guion.id, problemas.join("\n  - ")));
        }
    }
    assert!(
        fallos.is_empty(),
        "{} fallan:\n{}",
        fallos.len(),
        fallos.join("\n")
    );
}

/// El criterio de S3: «la CI detecta un guion falso puesto a propósito».
///
/// El guion falso está bien escrito (pasa la validación) y el comprobador de juguete le da la
/// razón, porque el autor saltó la línea que alarga el pase. Lo cazan `rustc` y la garantía 5: una
/// línea sin paso no puede nombrar una variable que guarde un pase.
#[test]
fn la_triple_coherencia_caza_el_guion_falso() {
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/falsos");
    let falsos = leer_carpeta(&carpeta);
    assert_eq!(falsos.len(), 1, "hay un guion falso a propósito");
    let (nombre, falso) = &falsos[0];

    // Sin rustc, el engaño funciona: forma correcta y el juguete de acuerdo con el autor.
    assert_eq!(
        validar(falso),
        Vec::<String>::new(),
        "{nombre} tiene buena forma"
    );
    let resuelto = resolver(falso).expect("el motor lo resuelve");
    assert_eq!(veredicto_del_comprobador(&resuelto), Veredicto::Compila);
    assert!(
        resuelto.pasos.iter().all(|p| p.error.is_none()),
        "la lámina dibujaría los dos pases de obra como válidos"
    );

    let Some(rustc) = rustc() else { return };
    let ejecutor = Ejecutor::nuevo().expect("wasmtime funciona");
    let problemas = verificar(falso, &realidad(&rustc, &ejecutor, falso))
        .expect_err("el guion falso no puede pasar");
    println!(
        "{nombre}: la verificación lo rechaza:\n- {}",
        problemas.join("\n- ")
    );
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("rustc dice «E0499 en la línea 4 (relacionadas: 3 y 5)»")),
        "{problemas:#?}"
    );
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("lineas_sin_paso") && p.contains("guarda un pase")),
        "{problemas:#?}"
    );
}
