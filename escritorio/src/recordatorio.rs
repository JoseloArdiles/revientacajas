//! # El recordatorio de repaso [usuario U17], solo para verificarlo (spike S9)
//!
//! Este módulo solo se compila con la *feature* `recordatorio`. La app de publicación no lo lleva
//! hasta que U17 se decida al empezar H2.
//!
//! La notificación la lanza el *backend*, no la interfaz: así la ventana no necesita ningún
//! permiso `notification:*` en su capacidad, y la regla «uno al día como mucho, con texto neutro»
//! la pone Rust, no JavaScript.

use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

/// Lanza un aviso de prueba y devuelve el estado del permiso que da el sistema.
#[tauri::command]
pub fn probar_recordatorio(app: AppHandle) -> Result<String, String> {
    let permiso = app
        .notification()
        .permission_state()
        .map_err(|e| e.to_string())?;
    app.notification()
        .builder()
        .title("Revientacajas")
        .body("Hay llaves que piden repaso cuando te venga bien.")
        .show()
        .map_err(|e| e.to_string())?;
    Ok(format!("{permiso:?}"))
}
