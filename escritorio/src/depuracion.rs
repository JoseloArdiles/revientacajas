//! # El puerto de depuración remota de WebView2 (spike S9)
//!
//! Las pruebas de extremo a extremo conectan Playwright con la ventana de la app por el protocolo
//! de DevTools (CDP). Para eso WebView2 tiene que arrancar con `--remote-debugging-port=N`, y ese
//! puerto deja que **cualquier programa del equipo** maneje la ventana y llame a los comandos de
//! Tauri. Por eso:
//!
//! - este módulo solo existe en depuración (`debug_assertions`, es decir, `tauri dev`) o con la
//!   *feature* `depuracion-remota`, que solo usan las pruebas (mira `main.rs` y `Cargo.toml`);
//! - aun así, el puerto solo se abre si se pide con la variable `REVIENTACAJAS_PUERTO_CDP`;
//! - y solo escucha en `127.0.0.1`, que es lo que hace WebView2 con esta opción.
//!
//! También está aquí [`carpeta_de_datos`]: las pruebas guardan en una carpeta suya y nunca tocan las
//! partidas de quien usa el equipo. Y [`con_actualizaciones_de_prueba`]: buscan versiones nuevas en su
//! propio servidor.

use std::path::PathBuf;

use tauri::{Context, Runtime};

/// La variable de entorno con el número de puerto, por ejemplo `9223`.
pub const VARIABLE: &str = "REVIENTACAJAS_PUERTO_CDP";

/// La variable de entorno con la carpeta donde guardarlo todo, en vez de las de siempre.
const CARPETA: &str = "REVIENTACAJAS_DATOS";

/// La carpeta de datos de las pruebas, si la han pedido. Solo vale una ruta completa: una a medias
/// dependería de desde dónde se abra la app.
pub fn carpeta_de_datos() -> Option<PathBuf> {
    std::env::var_os(CARPETA)
        .map(PathBuf::from)
        .filter(|carpeta| carpeta.is_absolute())
}

/// La variable de entorno con la configuración del *plugin* de actualizaciones, en JSON: otra dirección y
/// otra clave. Las pruebas buscan versiones nuevas en su propio servidor, con una clave de usar y tirar.
const ACTUALIZACIONES: &str = "REVIENTACAJAS_ACTUALIZACIONES";

/// Cambia la configuración de las actualizaciones por la de las pruebas, si la han pedido.
pub fn con_actualizaciones_de_prueba<R: Runtime>(mut contexto: Context<R>) -> Context<R> {
    if let Ok(texto) = std::env::var(ACTUALIZACIONES) {
        let otra = serde_json::from_str(&texto).expect("REVIENTACAJAS_ACTUALIZACIONES no es JSON");
        contexto
            .config_mut()
            .plugins
            .0
            .insert("updater".into(), otra);
    }
    contexto
}

/// Los argumentos que wry pasa a WebView2 por defecto. Si damos los nuestros, sustituyen a los
/// suyos (no se suman), así que hay que repetirlos: quitan el minimenú al seleccionar texto, el
/// visor de PDF propio y SmartScreen.
const POR_DEFECTO: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// Los argumentos de WebView2 si se ha pedido el puerto, o `None` para dejar los de siempre.
pub fn argumentos_webview2() -> Option<String> {
    argumentos_para(std::env::var(VARIABLE).ok().as_deref())
}

/// La parte que se puede probar sin tocar el entorno del proceso.
fn argumentos_para(valor: Option<&str>) -> Option<String> {
    // `u16` ya descarta lo que no es un número y lo que pasa de 65535; el 0 («cualquiera libre»)
    // tampoco vale, porque las pruebas necesitan saber a qué puerto llamar.
    let puerto: u16 = valor?.trim().parse().ok().filter(|&p| p != 0)?;
    Some(format!("{POR_DEFECTO} --remote-debugging-port={puerto}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sin_variable_no_hay_puerto() {
        assert_eq!(argumentos_para(None), None);
    }

    #[test]
    fn con_un_puerto_valido_lo_abre_y_conserva_los_de_wry() {
        assert_eq!(
            argumentos_para(Some("9223")).as_deref(),
            Some(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
                 --remote-debugging-port=9223"
            )
        );
    }

    #[test]
    fn un_valor_raro_no_se_cuela_en_la_linea_de_ordenes() {
        for malo in ["", "0", "70000", "-1", "9223 --otra-cosa", "abc"] {
            assert_eq!(argumentos_para(Some(malo)), None, "con {malo:?}");
        }
    }
}
