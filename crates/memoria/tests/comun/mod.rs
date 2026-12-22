//! Ayudas comunes de las pruebas: leer los guiones y preguntar a `rustc` con el taller.

#![allow(dead_code)] // Cada archivo de pruebas usa solo una parte.

use std::path::{Path, PathBuf};

use memoria::{ErrorCompilador, Guion, Veredicto, leer_toml};
use taller::{EstadoTaller, Rustc, buscar_rustc};

/// Lee todos los guiones `.toml` de una carpeta, ordenados por nombre (para que todo sea
/// determinista).
pub fn leer_carpeta(carpeta: &Path) -> Vec<(String, Guion)> {
    let mut rutas: Vec<PathBuf> = std::fs::read_dir(carpeta)
        .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", carpeta.display()))
        .map(|e| e.expect("entrada de carpeta").path())
        .filter(|r| r.extension().is_some_and(|x| x == "toml"))
        .collect();
    rutas.sort();
    rutas
        .into_iter()
        .map(|ruta| {
            let texto = std::fs::read_to_string(&ruta).expect("guion legible");
            let guion = leer_toml(&texto)
                .unwrap_or_else(|e| panic!("{}: no se pudo leer: {e}", ruta.display()));
            let nombre = ruta.file_stem().unwrap().to_string_lossy().into_owned();
            assert_eq!(
                nombre, guion.id,
                "el archivo se tiene que llamar como el id del guion"
            );
            (nombre, guion)
        })
        .collect()
}

/// Los guiones de verdad, los del juego: están en `contenido/distritos/*/guiones/`.
pub fn guiones() -> Vec<(String, Guion)> {
    let distritos = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contenido/distritos");
    let mut carpetas: Vec<PathBuf> = std::fs::read_dir(&distritos)
        .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", distritos.display()))
        .map(|e| e.expect("entrada de carpeta").path().join("guiones"))
        .filter(|c| c.is_dir())
        .collect();
    carpetas.sort();
    let todos: Vec<_> = carpetas.iter().flat_map(|c| leer_carpeta(c)).collect();
    assert!(
        !todos.is_empty(),
        "no hay guiones en {}",
        distritos.display()
    );
    todos
}

/// El `rustc` del equipo, con el objetivo `wasm32-wasip1`. Sin él, las pruebas de `rustc` se
/// saltan en local, pero **fallan en la CI**: allí la triple coherencia es obligatoria.
pub fn rustc() -> Option<Rustc> {
    match buscar_rustc() {
        EstadoTaller::Listo { rustc } => Some(rustc),
        otro => {
            assert!(
                std::env::var_os("CI").is_none(),
                "en la CI tiene que haber taller para comparar con rustc: {otro:?}"
            );
            eprintln!("Sin taller en este equipo ({otro:?}): se salta la comparación con rustc");
            None
        }
    }
}

/// Lo que dice `rustc` 1.100 del programa, compilado por el taller. Solo cuentan los errores
/// (los avisos, como «unused variable», no cambian el resultado).
pub fn rustc_dice(rustc: &Rustc, codigo: &str) -> Veredicto {
    let compilado = taller::compilar::compilar(rustc, codigo).expect("el taller funciona");
    if compilado.compila {
        return Veredicto::Compila;
    }
    let errores = compilado
        .diagnosticos
        .iter()
        .filter(|d| d.nivel == "error")
        .map(|d| ErrorCompilador {
            codigo: d.codigo.clone().unwrap_or_else(|| "sin código".into()),
            linea: d.linea.unwrap_or(0) as u16,
            relacionadas: d.relacionadas.iter().map(|&l| l as u16).collect(),
        })
        .collect();
    Veredicto::NoCompila(errores)
}
