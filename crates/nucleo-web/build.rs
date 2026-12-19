//! Antes de compilar `nucleo-web`, convierte los guiones de las láminas de TOML a JSON.
//!
//! El WASM no lleva un lector de TOML (pesaría y no hace falta): recibe los guiones en JSON, como
//! recibirá todo el contenido cuando `cargo xtask contenido` lo compile (plan 6.6 y 6.9). Mientras
//! tanto, este `build.rs` hace ese papel para los guiones del *spike* S3:
//!
//! 1. lee `crates/memoria/guiones/*.toml` con el lector de `memoria`;
//! 2. comprueba la forma y que el motor los resuelve (si no, la compilación se para con el motivo);
//! 3. escribe la lista en `OUT_DIR/guiones.json`, que `lib.rs` incluye con `include_str!`.
//!
//! La triple coherencia con `rustc` no se comprueba aquí (tardaría y necesita el taller): la
//! comprueban las pruebas de `memoria` en la CI.

use std::path::Path;

fn main() {
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../memoria/guiones");
    println!("cargo::rerun-if-changed={}", carpeta.display());
    let mut rutas: Vec<_> = std::fs::read_dir(&carpeta)
        .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", carpeta.display()))
        .map(|e| e.expect("entrada de carpeta").path())
        .filter(|r| r.extension().is_some_and(|x| x == "toml"))
        .collect();
    // Ordenados por nombre: el mismo JSON en cualquier equipo.
    rutas.sort();
    let mut guiones = Vec::new();
    for ruta in rutas {
        println!("cargo::rerun-if-changed={}", ruta.display());
        let texto = std::fs::read_to_string(&ruta).expect("guion legible");
        let guion =
            memoria::leer_toml(&texto).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
        let problemas = memoria::validar(&guion);
        assert!(
            problemas.is_empty(),
            "{}:\n- {}",
            ruta.display(),
            problemas.join("\n- ")
        );
        memoria::resolver(&guion).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
        guiones.push(guion);
    }
    let json = serde_json::to_string(&guiones).expect("los guiones se pasan a JSON");
    let salida = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("guiones.json");
    std::fs::write(&salida, json).expect("se puede escribir en OUT_DIR");
}
