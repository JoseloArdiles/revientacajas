//! # La app de escritorio
//!
//! Abre una ventana con la misma web de `app/` y el mismo núcleo en WebAssembly. Más adelante
//! añadirá el taller (compilar y probar Rust de verdad, *spike* S2).

// En Windows, sin ventana de consola detrás de la app (solo en la versión de publicación).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Instant;

use tauri::State;

/// Cuándo arrancó la app, para medir cuánto tarda en tener el núcleo listo.
struct Arranque(Instant);

/// La interfaz lo llama cuando ya ha cargado el núcleo y pintado el primer reto.
#[tauri::command]
fn nucleo_listo(version: String, arranque: State<'_, Arranque>) {
    let ms = arranque.0.elapsed().as_millis();
    println!("nucleo_listo: núcleo {version} cargado en la app de escritorio a los {ms} ms");
}

fn main() {
    tauri::Builder::default()
        .manage(Arranque(Instant::now()))
        .invoke_handler(tauri::generate_handler![nucleo_listo])
        .run(tauri::generate_context!())
        .expect("no se pudo arrancar la app de escritorio");
}
