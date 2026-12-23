//! # La app de escritorio
//!
//! Abre una ventana con la misma web de `app/` y el mismo núcleo en WebAssembly, y añade el
//! **taller**: compilar y probar Rust de verdad con el `rustc` del jugador (plan maestro 6.10).
//!
//! La interfaz solo puede llamar a los comandos con permiso en `capabilities/predeterminada.json` y a
//! `open_url` del *plugin* opener, limitado a las direcciones que dice ese archivo. Los argumentos de
//! `rustc` los pone el taller, y las rutas de los archivos, este programa: nunca la interfaz.
//!
//! - [`comandos_taller`]: compilar, probar y ejecutar; [`trabajos`] guarda el código a medias.
//! - [`comandos_partidas`]: guardar y cargar, sobre el almacén de [`partidas`].
//! - [`propuestas`]: las respuestas que funcionan y el juego no conocía.
//! - [`ventana`]: el juego se abre donde se cerró.
//! - `datos_uso`: enviar los datos de uso, solo con su *feature*.
//! - `actualizaciones`: buscar versiones nuevas e instalarlas al cerrar, solo con su *feature*.

// En Windows, sin ventana de consola detrás de la app (solo en la versión de publicación). Las
// pruebas (`cargo test --release`) se quedan con su consola para que se vea lo que escriben.
#![cfg_attr(all(not(debug_assertions), not(test)), windows_subsystem = "windows")]

// El puerto de depuración solo existe en `tauri dev` o con la *feature* de las pruebas (S9).
#[cfg(feature = "actualizaciones")]
mod actualizaciones;
mod comandos_partidas;
mod comandos_taller;
#[cfg(feature = "datos-uso")]
mod datos_uso;
#[cfg(any(debug_assertions, feature = "depuracion-remota"))]
mod depuracion;
mod navegacion;
mod partidas;
mod propuestas;
#[cfg(feature = "recordatorio")]
mod recordatorio;
mod trabajos;
mod ventana;

use std::sync::Arc;
use std::time::Instant;

use tauri::webview::NewWindowResponse;
use tauri::{Manager, State, WebviewWindowBuilder};

use comandos_partidas::*;
use comandos_taller::*;
use partidas::Almacen;
use propuestas::Propuestas;
use trabajos::Trabajos;

/// Cuándo arrancó la app, para medir cuánto tarda en tener el núcleo listo.
struct Arranque(Instant);

/// La interfaz lo llama cuando ya ha cargado el núcleo y pintado el primer reto.
#[tauri::command]
fn nucleo_listo(version: String, arranque: State<'_, Arranque>) {
    let ms = arranque.0.elapsed().as_millis();
    println!("nucleo_listo: núcleo {version} cargado en la app de escritorio a los {ms} ms");
}

/// Lo que hace falta antes de enseñar nada: dónde se guarda cada cosa, y la ventana.
fn preparar(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // `%APPDATA%\online.joseardiles.revientacajas`: lo que no se puede perder.
    let datos = app.path().app_data_dir()?;
    // `%LOCALAPPDATA%\...`: el código a medias y el sitio de la ventana, que no hace falta llevarse a
    // otro equipo.
    let del_equipo = app.path().app_local_data_dir()?;
    #[cfg(any(debug_assertions, feature = "depuracion-remota"))]
    let (datos, del_equipo) = match depuracion::carpeta_de_datos() {
        Some(raiz) => (raiz.join("datos"), raiz.join("del-equipo")),
        None => (datos, del_equipo),
    };
    // Aquí y no en `main`, con los demás *plugins*: hace falta saber en qué carpeta.
    app.handle().plugin(ventana::recordar(&del_equipo))?;
    let propuestas = Propuestas::en(datos.join("propuestas.json"));
    let trabajos = Trabajos::en(del_equipo.join("taller"));
    app.manage(Arc::new(Taller::nuevo(trabajos, propuestas)?));
    app.manage(Arc::new(Almacen::en(datos)));
    crear_ventana(app)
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
        // Escondida hasta que esté en su sitio.
        .visible(false)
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

    // Las pruebas tienen también su propio WebView2: sus ajustes no se mezclan con los del jugador.
    #[cfg(any(debug_assertions, feature = "depuracion-remota"))]
    let ventana = match depuracion::carpeta_de_datos() {
        Some(raiz) => ventana.data_directory(raiz.join("webview")),
        None => ventana,
    };

    #[cfg(any(debug_assertions, feature = "depuracion-remota"))]
    let ventana = match depuracion::argumentos_webview2() {
        Some(argumentos) => {
            eprintln!("depuración remota de WebView2 abierta: {argumentos}");
            ventana.additional_browser_args(&argumentos)
        }
        None => ventana,
    };

    ventana::ensenar(&ventana.build()?, &config)?;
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
        // Va el primero: si el juego ya está abierto, enseña su ventana y este se cierra.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(ventana) = app.get_webview_window("main") {
                let _ = ventana.unminimize();
                let _ = ventana.set_focus();
            }
        }))
        .manage(Arranque(Instant::now()))
        // Solo se usa desde Rust, para exportar e importar: la interfaz no tiene permiso.
        .plugin(tauri_plugin_dialog::init())
        // Abre los enlaces externos en el navegador del sistema. Qué direcciones puede pedir la
        // interfaz lo dice la capacidad, no el *plugin* (ver `capabilities/`).
        .plugin(tauri_plugin_opener::init());

    #[cfg(feature = "recordatorio")]
    let app = app.plugin(tauri_plugin_notification::init());

    // Solo se usa desde Rust: la interfaz tiene nuestros dos comandos, no los del *plugin*.
    #[cfg(feature = "actualizaciones")]
    let app = app
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(actualizaciones::Actualizacion::default());

    let contexto = tauri::generate_context!();
    #[cfg(any(debug_assertions, feature = "depuracion-remota"))]
    let contexto = depuracion::con_actualizaciones_de_prueba(contexto);

    app.setup(preparar)
        .invoke_handler(tauri::generate_handler![
            nucleo_listo,
            estado_taller,
            preparar_taller,
            parar_taller,
            reto_del_taller,
            comprobar_codigo,
            probar_codigo,
            probar_reto,
            medir_proyecto,
            probar_programa,
            probar_pruebas_propias,
            probar_respuesta,
            etapas_del_taller,
            copia_de_etapa,
            ejecutar_etapa,
            probar_etapa,
            comprobar_encargo,
            leer_trabajo,
            guardar_trabajo,
            olvidar_trabajo,
            abrir_en_editor,
            cuantas_propuestas,
            exportar_propuestas,
            lista_de_partidas,
            cargar_partida,
            guardar_partida,
            copias_de_partida,
            restaurar_copia,
            borrar_partida,
            partidas_borradas,
            recuperar_partida,
            vaciar_borradas,
            exportar_partida,
            guardar_archivo,
            importar_partida,
            #[cfg(feature = "datos-uso")]
            datos_uso::datos_uso_enviar,
            #[cfg(feature = "datos-uso")]
            datos_uso::datos_uso_borrar,
            #[cfg(feature = "recordatorio")]
            recordatorio::probar_recordatorio,
            #[cfg(feature = "actualizaciones")]
            actualizaciones::buscar_actualizacion,
            #[cfg(feature = "actualizaciones")]
            actualizaciones::instalar_al_cerrar,
        ])
        .build(contexto)
        .expect("no se pudo arrancar la app de escritorio")
        .run(|_app, _aviso| {
            #[cfg(feature = "actualizaciones")]
            if let tauri::RunEvent::Exit = _aviso {
                actualizaciones::al_salir(_app);
            }
        });
}

#[cfg(test)]
mod pruebas {
    use std::collections::BTreeSet;

    /// Un comando está en tres sitios: `build.rs` crea su permiso, la capacidad se lo da a la ventana y
    /// `generate_handler!` lo atiende. Si falta en uno, solo se vería al llamarlo.
    #[test]
    fn cada_comando_esta_en_los_tres_sitios() {
        let entre = |texto: &'static str, de: &str, a: &str| {
            let desde = texto.split_once(de).unwrap().1;
            desde.split_once(a).unwrap().0.lines().map(str::trim)
        };
        let declarados: BTreeSet<String> = entre(include_str!("../build.rs"), "= &[", "];")
            .filter_map(|l| l.strip_prefix('"')?.strip_suffix("\","))
            .map(String::from)
            .collect();
        let permitidos: BTreeSet<String> = include_str!("../capabilities/predeterminada.json")
            .lines()
            .filter_map(|l| l.trim().strip_prefix("\"allow-")?.strip_suffix("\","))
            .map(|c| c.replace('-', "_"))
            .collect();
        let atendidos: BTreeSet<String> =
            entre(include_str!("main.rs"), "generate_handler![", "])")
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| l.strip_suffix(',')?.rsplit("::").next())
                .map(String::from)
                .collect();
        assert!(declarados.len() > 30);
        assert_eq!(declarados, permitidos);
        assert_eq!(declarados, atendidos);
    }
}
