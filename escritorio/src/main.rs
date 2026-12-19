//! # La app de escritorio
//!
//! Abre una ventana con la misma web de `app/` y el mismo núcleo en WebAssembly, y añade el
//! **taller**: compilar y probar Rust de verdad con el `rustc` del jugador (plan maestro 6.10).
//!
//! La interfaz solo puede llamar a los comandos de esta lista. Los argumentos de `rustc` los pone
//! el taller, nunca la interfaz.

// En Windows, sin ventana de consola detrás de la app (solo en la versión de publicación).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Instant;

use taller::{EstadoTaller, InformeTaller, Prueba};
use tauri::State;

/// Cuándo arrancó la app, para medir cuánto tarda en tener el núcleo listo.
struct Arranque(Instant);

/// La interfaz lo llama cuando ya ha cargado el núcleo y pintado el primer reto.
#[tauri::command]
fn nucleo_listo(version: String, arranque: State<'_, Arranque>) {
    let ms = arranque.0.elapsed().as_millis();
    println!("nucleo_listo: núcleo {version} cargado en la app de escritorio a los {ms} ms");
}

/// ¿Hay Rust en el equipo y está listo para el taller? Busca sin depender del PATH heredado.
#[tauri::command]
async fn estado_taller() -> EstadoTaller {
    tauri::async_runtime::spawn_blocking(taller::buscar_rustc)
        .await
        .unwrap_or(EstadoTaller::SinRust)
}

/// «Preparar el taller»: `rustup target add wasm32-wasip1`, solo tras confirmar el jugador.
#[tauri::command]
async fn preparar_taller() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| match taller::buscar_rustc() {
        EstadoTaller::FaltaObjetivo { rustc } | EstadoTaller::Listo { rustc } => {
            taller::estado::preparar(&rustc)
        }
        EstadoTaller::RustAntiguo { .. } => {
            Err("Tu Rust es anterior a la 1.85. Ejecuta `rustup update` y vuelve a probar.".into())
        }
        EstadoTaller::SinRust => Err("No se ha encontrado Rust en este equipo.".into()),
    })
    .await
    .map_err(|e| e.to_string())?
}

/// «Compilar y probar» el código del taller libre del *spike* S2 contra sus pruebas.
#[tauri::command]
async fn probar_codigo(codigo: String) -> InformeTaller {
    tauri::async_runtime::spawn_blocking(move || match taller::buscar_rustc() {
        EstadoTaller::Listo { rustc } => {
            taller::probar(&rustc, &codigo, &pruebas_del_taller_libre())
        }
        otro => InformeTaller::error(format!("El taller no está preparado: {otro:?}")),
    })
    .await
    .unwrap_or_else(|e| InformeTaller::error(e.to_string()))
}

/// Las pruebas del reto de ejemplo: una función `saludo(nombre)` que devuelve un saludo.
fn pruebas_del_taller_libre() -> Vec<Prueba> {
    vec![
        Prueba {
            nombre: "Saluda a Reme".into(),
            codigo: "comparar(saludo(\"Reme\"), String::from(\"¡Hola, Reme!\"));".into(),
        },
        Prueba {
            nombre: "Saluda al Tuerto".into(),
            codigo: "comparar(saludo(\"Tuerto\"), String::from(\"¡Hola, Tuerto!\"));".into(),
        },
    ]
}

fn main() {
    tauri::Builder::default()
        .manage(Arranque(Instant::now()))
        .invoke_handler(tauri::generate_handler![
            nucleo_listo,
            estado_taller,
            preparar_taller,
            probar_codigo
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo arrancar la app de escritorio");
}
