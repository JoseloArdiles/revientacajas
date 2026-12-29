//! # La ventana, donde se dejó
//!
//! Al cerrar el juego se apunta dónde estaba su ventana, cuánto medía y si llenaba la pantalla; al
//! abrirlo otra vez, sale igual. Lo hace el *plugin* `window-state`, que se va fijando mientras se mueve
//! y escribe el archivo cuando el programa termina: también si la interfaz guarda la partida antes y
//! destruye ella la ventana.
//!
//! Sin archivo, o si está roto, la ventana sale con el tamaño y en el sitio de siempre. Y nunca con
//! menos del tamaño mínimo de `tauri.conf.json`: Windows lo vigila cuando se estira con el ratón, pero no
//! cuando la cambia un programa. Si es más grande que su pantalla, sale más pequeña y centrada.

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
    // Maximizada ya llena su pantalla, y cambiarle la medida la restauraría.
    if !ventana.is_maximized()? {
        colocar(ventana, config)?;
    }
    ventana.show()
}

/// Le da una medida entre la mínima y la que cabe en su pantalla, y la centra si no se veía bien.
fn colocar(ventana: &WebviewWindow, config: &WindowConfig) -> tauri::Result<()> {
    let minimo = LogicalSize::new(
        config.min_width.unwrap_or_default(),
        config.min_height.unwrap_or_default(),
    )
    .to_physical(ventana.scale_factor()?);
    let medida = ventana.inner_size()?;
    let por_fuera = ventana.outer_size()?;
    // La barra de título y los bordes, que también ocupan.
    let marco = PhysicalSize::<u32> {
        width: por_fuera.width.saturating_sub(medida.width),
        height: por_fuera.height.saturating_sub(medida.height),
    };
    let pantalla = ventana.current_monitor()?.map(|p| *p.work_area());
    let cabe = match &pantalla {
        Some(pantalla) => encoger(medida, marco, pantalla.size),
        None => medida,
    };
    let queda = PhysicalSize::<u32> {
        width: cabe.width.max(minimo.width),
        height: cabe.height.max(minimo.height),
    };
    if queda != medida {
        ventana.set_size(queda)?;
    }
    if cabe != medida || !se_puede_agarrar(ventana).unwrap_or(true) {
        match &pantalla {
            Some(pantalla) => ventana.set_position(centrada(queda, marco, pantalla))?,
            None => ventana.center()?,
        }
    }
    Ok(())
}

/// Lo que puede medir por dentro una ventana de `medida` para caber, con su marco, en `sitio`. Los 1100 × 760 de
/// siempre no caben, por ejemplo, en un portátil Full HD con Windows al 150 %.
fn encoger(
    medida: PhysicalSize<u32>,
    marco: PhysicalSize<u32>,
    sitio: PhysicalSize<u32>,
) -> PhysicalSize<u32> {
    PhysicalSize {
        width: medida.width.min(sitio.width.saturating_sub(marco.width)),
        height: medida.height.min(sitio.height.saturating_sub(marco.height)),
    }
}

/// La esquina que deja en el centro de `pantalla` una ventana que por dentro mide `medida`. Si ni así cabe, se sale
/// por abajo y por la derecha: la barra de título tiene que verse siempre.
fn centrada(
    medida: PhysicalSize<u32>,
    marco: PhysicalSize<u32>,
    pantalla: &PhysicalRect<i32, u32>,
) -> PhysicalPosition<i32> {
    let margen =
        |sitio: u32, dentro: u32, borde: u32| (sitio.saturating_sub(dentro + borde) / 2) as i32;
    PhysicalPosition {
        x: pantalla.position.x + margen(pantalla.size.width, medida.width, marco.width),
        y: pantalla.position.y + margen(pantalla.size.height, medida.height, marco.height),
    }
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
    #[test]
    fn lo_que_no_cabe_en_la_pantalla_sale_mas_pequeno() {
        // El marco de Windows 11 al 100 %: 8 píxeles por lado y por abajo, y 31 de barra de título.
        let marco = PhysicalSize::new(16, 39);
        let medida = PhysicalSize::new(1100, 760);
        let en = |x, y, ancho, alto| PhysicalRect {
            position: PhysicalPosition::new(x, y),
            size: PhysicalSize::new(ancho, alto),
        };

        // Cabe de sobra: se queda como está.
        let grande = en(0, 0, 1920, 1040);
        assert_eq!(encoger(medida, marco, grande.size), medida);
        assert_eq!(
            centrada(medida, marco, &grande),
            PhysicalPosition::new(402, 120)
        );

        // Una pantalla de 1024 × 768 con la barra de tareas: la llena, y no se sale.
        let pequena = en(0, 0, 1024, 728);
        let cabe = encoger(medida, marco, pequena.size);
        assert_eq!(cabe, PhysicalSize::new(1008, 689));
        assert_eq!(centrada(cabe, marco, &pequena), PhysicalPosition::new(0, 0));

        // Si no cabe ni la medida mínima, en un segundo monitor: a la vista, la barra de título.
        let otra = en(1920, 100, 1024, 560);
        let minima = PhysicalSize::new(800, 600);
        assert_eq!(
            centrada(minima, marco, &otra),
            PhysicalPosition::new(2024, 100)
        );
    }
}
