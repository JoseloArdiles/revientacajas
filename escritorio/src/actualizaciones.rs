//! # Versiones nuevas (plan maestro 6.11.3)
//!
//! Solo existe con la *feature* `actualizaciones`. El juego no busca nada por su cuenta: se conecta con
//! GitHub cuando alguien pulsa «Buscar actualizaciones», y la dirección está en `tauri.conf.json`, no la
//! elige la interfaz.
//!
//! Son tres pasos: [`buscar_actualizacion`] mira si la hay, [`instalar_al_cerrar`] descarga su instalador
//! y [`al_salir`] lo lanza cuando el juego ya ha guardado la partida y se está cerrando.
//!
//! Lo que se descarga no vale si no lo ha firmado quien publica el juego. La firma lleva dentro el número
//! de versión (`requireSignedVersion`): así nadie puede colar una versión vieja, con fallos ya conocidos,
//! diciendo que es nueva. Cómo se crea la clave está en `ACTUALIZACIONES.md`.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// Si pasa este tiempo sin que llegue nada, se ha cortado la conexión. No limita cuánto dura la descarga
/// entera: con una conexión lenta tarda, pero va llegando.
const SIN_RESPUESTA: Duration = Duration::from_secs(30);

/// Por dónde va la actualización. Se pierde al cerrar: la próxima vez se vuelve a buscar.
#[derive(Default)]
pub struct Actualizacion {
    encontrada: Mutex<Option<Update>>,
    /// Con su instalador, que son unos cuantos megas en memoria hasta que se cierra el juego.
    descargada: Mutex<Option<(Update, Vec<u8>)>>,
}

/// Lo que se enseña de una versión nueva.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionNueva {
    version: String,
    /// Qué cambia, en Markdown.
    notas: Option<String>,
}

/// ¿Hay una versión más nueva que esta?
#[tauri::command]
pub async fn buscar_actualizacion(
    app: AppHandle,
    estado: State<'_, Actualizacion>,
) -> Result<Option<VersionNueva>, String> {
    let encontrada = buscar(&app).await.map_err(|e| {
        eprintln!("buscar_actualizacion: {e}");
        "No se ha podido mirar si hay una versión nueva. Comprueba tu conexión y vuelve a intentarlo."
    })?;
    let nueva = encontrada.as_ref().map(|nueva| VersionNueva {
        version: nueva.version.clone(),
        notas: nueva.body.clone(),
    });
    poner(&estado.encontrada, encontrada);
    Ok(nueva)
}

async fn buscar(app: &AppHandle) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater_builder()
        // Se instala al cerrar el juego: volver a abrirlo solo sería una sorpresa.
        .restart_after_install(false)
        .configure_client(|cliente| {
            cliente
                .connect_timeout(SIN_RESPUESTA)
                .read_timeout(SIN_RESPUESTA)
        })
        .build()?
        .check()
        .await
}

/// Descarga el instalador de la versión encontrada y comprueba su firma. Se instalará al cerrar.
#[tauri::command]
pub async fn instalar_al_cerrar(
    app: AppHandle,
    estado: State<'_, Actualizacion>,
) -> Result<(), String> {
    let nueva =
        tomar(&estado.encontrada).ok_or("Primero hay que buscar si hay una versión nueva.")?;
    match nueva.download(|_, _| {}, || {}).await {
        Ok(instalador) => {
            poner(&estado.descargada, Some((nueva, instalador)));
            Ok(())
        }
        Err(e) => {
            eprintln!("instalar_al_cerrar: {e}");
            // Se puede volver a pulsar sin buscar otra vez.
            poner(&estado.encontrada, Some(nueva));
            Err(format!(
                "No se ha podido descargar la actualización. Seguirás con la versión {}; lo intentaremos la \
                 próxima vez.",
                app.package_info().version
            ))
        }
    }
}

/// Lo último que hace el juego: si hay una versión descargada, lanza su instalador y termina. En ese
/// momento la partida y el sitio de la ventana ya están escritos.
pub fn al_salir(app: &AppHandle) {
    let Some((nueva, instalador)) = tomar(&app.state::<Actualizacion>().descargada) else {
        return;
    };
    // Si va bien, no vuelve: el programa acaba ahí dentro. Antes mira la firma otra vez.
    if let Err(e) = nueva.install(instalador) {
        eprintln!("No se ha podido instalar la versión {}: {e}", nueva.version);
    }
}

// Un hilo que falle a medias no deja estos datos mal: o están o no están.

fn poner<T>(sitio: &Mutex<Option<T>>, valor: Option<T>) {
    *sitio.lock().unwrap_or_else(PoisonError::into_inner) = valor;
}

fn tomar<T>(sitio: &Mutex<Option<T>>) -> Option<T> {
    sitio.lock().unwrap_or_else(PoisonError::into_inner).take()
}
