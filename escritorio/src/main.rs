//! # La app de escritorio
//!
//! Abre una ventana con la misma web de `app/` y el mismo núcleo en WebAssembly, y añade el
//! **taller**: compilar y probar Rust de verdad con el `rustc` del jugador (plan maestro 6.10).
//!
//! La interfaz solo puede llamar a los comandos de esta lista y a `open_url` del *plugin* opener,
//! limitado a las direcciones de `capabilities/predeterminada.json`. Los argumentos de `rustc`
//! los pone el taller, nunca la interfaz.

// En Windows, sin ventana de consola detrás de la app (solo en la versión de publicación). Las
// pruebas (`cargo test --release`) se quedan con su consola para que se vea lo que escriben.
#![cfg_attr(all(not(debug_assertions), not(test)), windows_subsystem = "windows")]

// El puerto de depuración solo existe en `tauri dev` o con la *feature* de las pruebas (S9).
#[cfg(any(debug_assertions, feature = "depuracion-remota"))]
mod depuracion;
mod navegacion;
#[cfg(feature = "recordatorio")]
mod recordatorio;

use std::time::Instant;

use taller::{EstadoTaller, InformeTaller, Prueba};
use tauri::webview::NewWindowResponse;
use tauri::{State, WebviewWindowBuilder};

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

/// Crea la ventana del juego. No la crea Tauri solo (en `tauri.conf.json` tiene
/// `"create": false`) porque hay que engancharle dos cosas que la configuración no sabe decir:
/// quién decide adónde puede navegar y, en depuración, el puerto para las pruebas.
fn crear_ventana(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or("tauri.conf.json no describe ninguna ventana")?;

    // El servidor de Vite solo cuenta como «la app» con `tauri dev`. En la compilación que se
    // publica, la web va dentro del ejecutable y `localhost:5173` sería una página cualquiera.
    let origen_dev = if tauri::is_dev() {
        app.config().build.dev_url.clone()
    } else {
        None
    };

    let ventana = WebviewWindowBuilder::from_config(app.handle(), &config)?
        // Antes de cada navegación de la página entera. `false` la cancela y la ventana se
        // queda como estaba (6.10.3). Los cambios de ruta de SvelteKit no pasan por aquí: no
        // cambian de página, solo de historial.
        .on_navigation(move |url| {
            let permitida = navegacion::permitida(url, origen_dev.as_ref());
            if !permitida {
                eprintln!("navegación bloqueada: {url}");
            }
            permitida
        })
        // `window.open` o un enlace con `target="_blank"` que se escapara de la interfaz: nunca
        // abre otra ventana con una página dentro de la app. (wry ya lo deniega si no hay
        // manejador; aquí queda escrito y avisa.)
        .on_new_window(|url, _| {
            eprintln!("ventana nueva bloqueada: {url}");
            NewWindowResponse::Deny
        });

    #[cfg(any(debug_assertions, feature = "depuracion-remota"))]
    let ventana = match depuracion::argumentos_webview2() {
        Some(argumentos) => {
            eprintln!("depuración remota de WebView2 abierta: {argumentos}");
            ventana.additional_browser_args(&argumentos)
        }
        None => ventana,
    };

    ventana.build()?;
    Ok(())
}

fn main() {
    // En la compilación de publicación, nadie abre el puerto de depuración desde fuera.
    // WebView2 lee la variable `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` del entorno del proceso y
    // la usa por encima de lo que diga la app: bastaría con ponerla para manejar el juego (y sus
    // comandos) con un `--remote-debugging-port`. La borramos antes de crear la ventana.
    #[cfg(not(any(debug_assertions, feature = "depuracion-remota")))]
    // SAFETY: cambiar el entorno es `unsafe` porque otro hilo podría estar leyéndolo a la vez.
    // Aquí es la primera línea de `main`: todavía no hay más hilos que el principal.
    unsafe {
        std::env::remove_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS");
    }

    let app = tauri::Builder::default()
        .manage(Arranque(Instant::now()))
        // Abre los enlaces externos en el navegador del sistema. Qué direcciones puede pedir la
        // interfaz lo dice la capacidad, no el *plugin* (ver `capabilities/`).
        .plugin(tauri_plugin_opener::init());

    #[cfg(feature = "recordatorio")]
    let app = app.plugin(tauri_plugin_notification::init());

    app.setup(crear_ventana)
        .invoke_handler(tauri::generate_handler![
            nucleo_listo,
            estado_taller,
            preparar_taller,
            probar_codigo,
            #[cfg(feature = "recordatorio")]
            recordatorio::probar_recordatorio,
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo arrancar la app de escritorio");
}
