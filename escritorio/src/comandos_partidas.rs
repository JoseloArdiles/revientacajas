//! # Los comandos de las partidas
//!
//! La interfaz nunca ve una ruta: da el identificador de la partida y, para exportar e importar, es
//! quien juega quien elige el archivo en el diálogo de Windows.

use std::path::PathBuf;
use std::sync::Arc;

use nucleo::{Partida, PartidaImportada};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};

use crate::comandos_taller::{ElTaller, Exportado};
use crate::partidas::{Almacen, Borrada, Copia, EnLista, escribir_entero};

type ElAlmacen<'a> = State<'a, Arc<Almacen>>;

/// Los archivos que se importan no pasan de aquí: así no se lee entero uno enorme elegido sin querer.
const TAMANO_MAXIMO: u64 = 4 * 1024 * 1024;

/// Los discos pueden tardar: nada de esto se hace en el hilo de la ventana.
async fn aparte<T: Send + 'static>(
    trabajo: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(trabajo)
        .await
        .map_err(|e| format!("No se ha podido: {e}"))?
}

#[tauri::command]
pub async fn lista_de_partidas(almacen: ElAlmacen<'_>) -> Result<Vec<EnLista>, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.lista()).await
}

#[tauri::command]
pub async fn cargar_partida(id: String, almacen: ElAlmacen<'_>) -> Result<Option<String>, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.cargar(&id)).await
}

#[tauri::command]
pub async fn guardar_partida(
    id: String,
    partida: String,
    almacen: ElAlmacen<'_>,
) -> Result<(), String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.guardar(&id, &partida)).await
}

#[tauri::command]
pub async fn copias_de_partida(id: String, almacen: ElAlmacen<'_>) -> Result<Vec<Copia>, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.copias(&id)).await
}

#[tauri::command]
pub async fn restaurar_copia(
    id: String,
    copia: u8,
    almacen: ElAlmacen<'_>,
) -> Result<String, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.restaurar(&id, copia)).await
}

#[tauri::command]
pub async fn borrar_partida(id: String, almacen: ElAlmacen<'_>) -> Result<(), String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.borrar(&id)).await
}

#[tauri::command]
pub async fn partidas_borradas(almacen: ElAlmacen<'_>) -> Result<Vec<Borrada>, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.borradas()).await
}

#[tauri::command]
pub async fn recuperar_partida(id: String, almacen: ElAlmacen<'_>) -> Result<(), String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.recuperar(&id)).await
}

/// «Vaciar para siempre», después de confirmarlo. Dice cuántas se han ido.
#[tauri::command]
pub async fn vaciar_borradas(almacen: ElAlmacen<'_>) -> Result<usize, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || almacen.vaciar_borradas()).await
}

/// «Exportar progreso». `nombre` es el que se propone para el archivo.
#[tauri::command]
pub async fn exportar_partida(
    id: String,
    nombre: String,
    app: AppHandle,
    ventana: WebviewWindow,
    almacen: ElAlmacen<'_>,
) -> Result<Exportado, String> {
    let almacen = Arc::clone(&almacen);
    aparte(move || {
        let Some(partida) = almacen.cargar(&id)? else {
            return Ok(Exportado::Vacio);
        };
        let archivo =
            Partida::archivo(&partida, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
        guardar_como(&app, &ventana, &nombre, &archivo)
    })
    .await
}

/// Guarda un texto donde se elija: el diario de sesión o la copia de lo enviado.
#[tauri::command]
pub async fn guardar_archivo(
    nombre: String,
    texto: String,
    app: AppHandle,
    ventana: WebviewWindow,
) -> Result<Exportado, String> {
    aparte(move || guardar_como(&app, &ventana, &nombre, &texto)).await
}

/// «Importar progreso»: pide el archivo y dice de quién es. No guarda nada: eso se decide después de ver
/// el resumen. `null` si se cerró el diálogo.
#[tauri::command]
pub async fn importar_partida(
    app: AppHandle,
    ventana: WebviewWindow,
) -> Result<Option<PartidaImportada>, String> {
    aparte(move || {
        let elegido = dialogo(&app, &ventana)
            .set_title("Importar progreso")
            .blocking_pick_file();
        let Some(ruta) = elegido.and_then(|r| r.into_path().ok()) else {
            return Ok(None);
        };
        let mal = |e: std::io::Error| format!("No se ha podido leer el archivo: {e}");
        if std::fs::metadata(&ruta).map_err(mal)?.len() > TAMANO_MAXIMO {
            return Err("Este archivo no es una partida de Revientacajas.".into());
        }
        let bytes = std::fs::read(&ruta).map_err(mal)?;
        let texto = String::from_utf8_lossy(&bytes);
        let importada = Partida::importar(&texto, None).map_err(|e| e.to_string())?;
        Ok(Some(importada))
    })
    .await
}

/// «Exportar propuestas»: las respuestas que funcionan y el juego no conocía.
#[tauri::command]
pub async fn exportar_propuestas(
    app: AppHandle,
    ventana: WebviewWindow,
    taller: ElTaller<'_>,
) -> Result<Exportado, String> {
    let taller = Arc::clone(&taller);
    aparte(move || match taller.propuestas_por_exportar()? {
        None => Ok(Exportado::Vacio),
        Some(texto) => guardar_como(&app, &ventana, "revientacajas-propuestas.json", &texto),
    })
    .await
}

fn dialogo(app: &AppHandle, ventana: &WebviewWindow) -> FileDialogBuilder<tauri::Wry> {
    app.dialog()
        .file()
        .set_parent(ventana)
        .add_filter("Revientacajas", &["json"])
}

/// Abre «Guardar como» y escribe `texto` donde se elija.
fn guardar_como(
    app: &AppHandle,
    ventana: &WebviewWindow,
    nombre: &str,
    texto: &str,
) -> Result<Exportado, String> {
    let elegido = dialogo(app, ventana)
        .set_title("Guardar como")
        .set_file_name(nombre_de_archivo(nombre))
        .blocking_save_file();
    let Some(ruta) = elegido.and_then(|r| r.into_path().ok()) else {
        return Ok(Exportado::Cancelado);
    };
    let ruta: PathBuf = ruta;
    escribir_entero(&ruta, texto)
        .map(|()| Exportado::Guardado)
        .map_err(|e| format!("No se ha podido guardar el archivo: {e}"))
}

/// El nombre que se propone lleva el alias, que lo escribe quien juega: fuera lo que Windows no admite en
/// el nombre de un archivo.
fn nombre_de_archivo(propuesto: &str) -> String {
    let sin_json = propuesto.strip_suffix(".json").unwrap_or(propuesto);
    let limpio: String = sin_json
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .take(80)
        .collect();
    match limpio.trim_matches(['.', ' ']) {
        "" => "revientacajas.json".into(),
        limpio => format!("{limpio}.json"),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_nombre_del_archivo_no_lleva_nada_raro() {
        let casos = [
            (
                "revientacajas-Gato-2026-12-22.json",
                "revientacajas-Gato-2026-12-22.json",
            ),
            ("revientacajas-Ñu ágil.json", "revientacajas-Ñu ágil.json"),
            ("../../a:b?.json", "ab.json"),
            ("...", "revientacajas.json"),
        ];
        for (propuesto, esperado) in casos {
            assert_eq!(nombre_de_archivo(propuesto), esperado);
        }
    }
}
