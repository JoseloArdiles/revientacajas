//! Escribe en la salida estándar los lotes de ejemplo que usan las pruebas del Worker
//! (`servicios/datos/pruebas`): el lote de 100 hechos de las mediciones, su segundo lote y 30 lotes
//! de 100 hechos de sesiones distintas para medir el tamaño por fila.
//!
//! `cargo run -p datos-uso --example lotes_de_ejemplo > target/s12/lotes.json`

use datos_uso::MAX_HECHOS;
use datos_uso::ejemplo::{lote_de_100, lote_de_ejemplo};

fn main() {
    let lote_100 = lote_de_100();
    let segundo = lote_de_ejemplo(12, 2, 101, 40);
    let sesiones: Vec<_> = (1000..1030)
        .map(|semilla| lote_de_ejemplo(semilla, 1, 1, MAX_HECHOS))
        .collect();
    let salida = serde_json::json!({
        "lote_100": lote_100,
        "segundo": segundo,
        "sesiones": sesiones,
    });
    println!("{salida}");
}
