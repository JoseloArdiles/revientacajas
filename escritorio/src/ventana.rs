//! # La ventana, donde se dejó
//!
//! Al cerrar el juego se apunta dónde estaba su ventana, cuánto medía y si llenaba la pantalla; al
//! abrirlo otra vez, sale igual. Lo hace el *plugin* `window-state`, que se va fijando mientras se mueve
//! y escribe el archivo cuando el programa termina: también si la interfaz guarda la partida antes y
//! destruye ella la ventana.
//!
//! Sin archivo, o si está roto, la ventana sale con el tamaño y en el sitio de siempre. Y nunca con
//! menos del tamaño mínimo de `tauri.conf.json`: Windows lo vigila cuando se estira con el ratón, pero no
//! cuando la cambia un programa.

use std::fs;
use std::path::Path;

use tauri::plugin::TauriPlugin;
use tauri::utils::config::WindowConfig;
use tauri::{LogicalSize, PhysicalPosition, PhysicalRect, PhysicalSize, WebviewWindow, Wry};
use tauri_plugin_window_state::{Builder, StateFlags};

/// El *plugin*, con su archivo en `carpeta`. Hay que ponerlo antes de crear la ventana: la coloca en
/// cuanto existe.
pub fn recordar(carpeta: &Path) -> TauriPlugin<Wry> {
    // El *plugin* solo crea su carpeta de serie, no esta. Si no se puede, la ventana no se recuerda y
    // ya está: no es motivo para no abrir el juego.
    let _ = fs::create_dir_all(carpeta);
    // Une este nombre a su carpeta con `Path::join`, que con una ruta completa se queda solo con ella.
    let archivo = carpeta.join("ventana.json").to_string_lossy().into_owned();
    Builder::new()
        .with_filename(archivo)
        .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
        .build()
}

/// Enseña la ventana, ya en su sitio. Se crea escondida: si no, se la vería saltar.
pub fn ensenar(ventana: &WebviewWindow, config: &WindowConfig) -> tauri::Result<()> {
    let minimo = LogicalSize::new(
        config.min_width.unwrap_or_default(),
        config.min_height.unwrap_or_default(),
    )
    .to_physical(ventana.scale_factor()?);
    let medida = ventana.inner_size()?;
    let cabe = PhysicalSize::<u32> {
        width: medida.width.max(minimo.width),
        height: medida.height.max(minimo.height),
    };
    if cabe != medida {
        ventana.set_size(cabe)?;
    }
    if !se_puede_agarrar(ventana).unwrap_or(true) {
        let _ = ventana.center();
    }
    ventana.show()
}

/// ¿Está a la vista su barra de título? El *plugin* no usa un sitio que ya no está en ninguna pantalla
/// (se ha desconectado un monitor), pero le basta con que asome una esquina, y por la de abajo no hay de
/// dónde coger la ventana para traerla.
fn se_puede_agarrar(ventana: &WebviewWindow) -> tauri::Result<bool> {
    let esquina = ventana.outer_position()?;
    let ancho = ventana.outer_size()?.width as i32;
    let pantallas = ventana.available_monitors()?;
    Ok(pantallas
        .iter()
        .any(|pantalla| asoma(esquina, ancho, pantalla.work_area())))
}

/// ¿Se ve en `pantalla` un trozo de la barra de título de una ventana, lo bastante largo para cogerla?
fn asoma(esquina: PhysicalPosition<i32>, ancho: i32, pantalla: &PhysicalRect<i32, u32>) -> bool {
    const TROZO: i32 = 100;
    // A media altura de la barra, que mide unos 30 píxeles.
    let barra = esquina.y + 15;
    let PhysicalPosition { x, y } = pantalla.position;
    let (derecha, abajo) = (
        x + pantalla.size.width as i32,
        y + pantalla.size.height as i32,
    );
    let visible = derecha.min(esquina.x + ancho) - x.max(esquina.x);
    visible >= TROZO && (y..abajo).contains(&barra)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_barra_de_titulo_tiene_que_verse() {
        let pantalla = PhysicalRect {
            position: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(1920, 1040),
        };
        let en = |x, y| asoma(PhysicalPosition::new(x, y), 1100, &pantalla);

        assert!(en(400, 100));
        // Pegada a los bordes: Windows deja un margen invisible de unos 8 píxeles.
        assert!(en(-8, -8));
        // A medio salir por un lado, todavía se puede coger; con solo una punta, no.
        assert!(en(1800, 100) && en(-980, 100));
        assert!(!en(1860, 100) && !en(-1040, 100));
        // Estaba en un monitor de arriba que ya no está: solo asoma por debajo.
        assert!(!en(400, -700));
        assert!(!en(400, 1035));
    }
}
