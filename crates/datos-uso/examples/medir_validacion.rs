//! Mide lo que hace el Worker con un lote de 100 hechos antes de llamar a D1: leer y validar el JSON
//! (`Lote::desde_json`) y preparar la columna `datos` de cada hecho (`Hecho::datos_json`).
//!
//! En nativo: `cargo run --release -p datos-uso --example medir_validacion`.
//! En WASM (V8, el motor de los Workers), con el perfil del Worker:
//! `cargo build --profile wasm -p datos-uso --example medir_validacion --target wasm32-wasip1` y
//! `node servicios/datos/pruebas/medir-wasm.mjs target/wasm32-wasip1/wasm/examples/medir_validacion.wasm`.

use datos_uso::{Lote, ejemplo::lote_de_100};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let json = serde_json::to_vec(&lote_de_100()).unwrap();
    let vueltas = 2000;
    let mut tiempos = Vec::with_capacity(vueltas);
    for _ in 0..vueltas {
        let inicio = Instant::now();
        let lote = Lote::desde_json(black_box(&json)).unwrap();
        let datos: usize = lote.hechos.iter().map(|h| h.hecho.datos_json().len()).sum();
        black_box(datos);
        tiempos.push(inicio.elapsed().as_secs_f64() * 1e6);
    }
    // La primera vuelta, aparte: la de un Worker recién arrancado (sin nada calentado).
    let primera = tiempos[0];
    tiempos.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let percentil = |p: f64| tiempos[((tiempos.len() - 1) as f64 * p) as usize];
    println!(
        "{{\"bytes\": {}, \"hechos\": 100, \"vueltas\": {vueltas}, \"primera_us\": {primera:.1}, \"mediana_us\": {:.1}, \"p95_us\": {:.1}, \"max_us\": {:.1}}}",
        json.len(),
        percentil(0.5),
        percentil(0.95),
        tiempos[tiempos.len() - 1]
    );
}
