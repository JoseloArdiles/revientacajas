//! # Qué direcciones puede cargar la ventana del juego (plan maestro 6.10.3 y 6.10.8)
//!
//! La ventana solo muestra la app. Si algo intenta llevarla a una página remota (un `<a href>` que
//! se le escapó a la interfaz, un `location.href = ...`, un formulario...), Tauri pregunta a
//! [`permitida`] antes de navegar y, si dice que no, la ventana se queda donde estaba. Los enlaces
//! externos de verdad no navegan: la interfaz los manda al navegador del sistema con
//! `tauri-plugin-opener`, que tiene su propia lista de direcciones en la capacidad.
//!
//! ¿Por qué tanto cuidado? Una página remota dentro de la ventana tendría acceso a los comandos de
//! Tauri (el taller compila y ejecuta código). La CSP ya impide cargar *scripts* de otros
//! orígenes; esto cierra la otra puerta: cambiar de página entera.

use tauri::Url;

/// ¿Puede la ventana del juego navegar a `url`?
///
/// Solo al origen de la app:
/// - `http://tauri.localhost` (o `https://`), que es como Windows y Android sirven los archivos
///   de la app empotrados en el ejecutable;
/// - `tauri://localhost`, lo mismo en macOS y Linux (por si algún día se compila allí);
/// - en desarrollo (`tauri dev`), además, el servidor de Vite (`devUrl`). Se recibe como
///   parámetro para poder probar esta función sin arrancar Tauri.
pub fn permitida(url: &Url, origen_dev: Option<&Url>) -> bool {
    let es_la_app = match url.scheme() {
        // `host_str` compara el nombre entero: `tauri.localhost.malo.com` no cuela.
        "http" | "https" => url.host_str() == Some("tauri.localhost") && url.port().is_none(),
        "tauri" => url.host_str() == Some("localhost"),
        _ => false,
    };
    // `origin()` junta esquema, nombre y puerto: `http://localhost:5174` no es `:5173`.
    let es_el_servidor_de_desarrollo = origen_dev.is_some_and(|dev| dev.origin() == url.origin());
    es_la_app || es_el_servidor_de_desarrollo
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn url(texto: &str) -> Url {
        Url::parse(texto).expect("dirección de prueba mal escrita")
    }

    #[test]
    fn deja_navegar_dentro_de_la_app() {
        for buena in [
            "http://tauri.localhost/",
            "http://tauri.localhost/taller",
            "https://tauri.localhost/ajustes/aspecto?x=1#arriba",
            "tauri://localhost/taller",
        ] {
            assert!(permitida(&url(buena), None), "debería permitir {buena}");
        }
    }

    #[test]
    fn no_deja_salir_a_otra_pagina() {
        for mala in [
            "https://book.rustlang-es.org/",
            "https://doc.rust-lang.org/book/",
            "http://tauri.localhost.malo.com/",
            "http://malo.com/?tauri.localhost",
            "http://tauri.localhost:8080/",
            "http://usuario@malo.com/",
            "file:///C:/Windows/win.ini",
            "about:blank",
            "javascript:alert(1)",
            "data:text/html,<h1>hola</h1>",
            // Sin `devUrl` (compilación de publicación), el servidor de Vite tampoco.
            "http://localhost:5173/",
        ] {
            assert!(!permitida(&url(mala), None), "debería bloquear {mala}");
        }
    }

    #[test]
    fn en_desarrollo_tambien_el_servidor_de_vite() {
        let dev = url("http://localhost:5173");
        assert!(permitida(&url("http://localhost:5173/taller"), Some(&dev)));
        assert!(!permitida(&url("http://localhost:5174/"), Some(&dev)));
        assert!(!permitida(&url("https://localhost:5173/"), Some(&dev)));
        assert!(!permitida(&url("https://github.com/"), Some(&dev)));
    }
}
