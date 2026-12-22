//! # La fachada web del núcleo
//!
//! Lleva `nucleo` a JavaScript con `wasm-bindgen`. Los tipos de la frontera (`Accion`, `Evento`,
//! `VistaPartida`...) se generan en TypeScript con `tsify`: si alguien cambia un campo en Rust y
//! olvida la interfaz, `svelte-check` falla (plan maestro 6.5.2).
//!
//! La interfaz usa una sola clase, `Motor`, y su puerta `despachar(accion, ahora)`. Las láminas
//! (spike S3) entran por `guion_resuelto(id, ancho)`: el guion ya resuelto por el motor de memoria,
//! cada paso con su escena, su disposición y su error si lo hay.

use memoria::{Guion, GuionResuelto};
use nucleo::{Accion, Catalogo, Partida, Resultado, VistaPartida};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// El motor del juego tal como lo ve JavaScript: la partida y el contenido con el que se juega.
#[wasm_bindgen]
pub struct Motor {
    partida: Partida,
    catalogo: Catalogo,
}

#[wasm_bindgen]
impl Motor {
    /// Abre la partida `guardada` (el texto que dio `exportar`) o, si no hay, una nueva.
    ///
    /// `semilla` sale de `crypto.getRandomValues` y solo cuenta para las nuevas: una guardada sigue
    /// con la suya. Sin `catalogo` (JSON), usa el de ejemplo.
    #[wasm_bindgen(constructor)]
    pub fn new(
        catalogo: Option<String>,
        guardada: Option<String>,
        semilla: u64,
    ) -> Result<Motor, JsError> {
        console_error_panic_hook::set_once();
        let catalogo = match catalogo {
            Some(json) => Catalogo::desde_json(&json)?,
            None => Catalogo::de_ejemplo(),
        };
        let partida = match guardada {
            Some(json) => Partida::cargar(&json, &catalogo)?,
            None => Partida::nueva(semilla),
        };
        Ok(Motor { partida, catalogo })
    }

    /// La única puerta para cambiar la partida. `ahora`: minutos locales desde una época fija.
    pub fn despachar(&mut self, accion: Ts<Accion>, ahora: u32) -> Result<Ts<Resultado>, JsError> {
        let accion: Accion = accion.to_rust()?;
        let resultado = self.partida.despachar(&self.catalogo, accion, ahora)?;
        Ok(resultado.into_ts()?)
    }

    /// Lo que la interfaz pinta, sin soluciones.
    pub fn vista(&self) -> Result<Ts<VistaPartida>, JsError> {
        Ok(self.partida.vista(&self.catalogo).into_ts()?)
    }

    /// La partida, para guardarla. Es un texto opaco: se guarda y se devuelve **tal cual**. Pasarlo
    /// por `JSON.parse` y `JSON.stringify` estropearía el estado del azar, que no cabe en un número
    /// de JavaScript.
    pub fn exportar(&self) -> String {
        self.partida.exportar()
    }
}

/// La versión del núcleo, para comprobar desde la interfaz qué WASM se ha cargado.
#[wasm_bindgen]
pub fn version_nucleo() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Los guiones de las láminas, en JSON. Los genera `build.rs` desde `crates/memoria/guiones/`.
const GUIONES: &str = include_str!(concat!(env!("OUT_DIR"), "/guiones.json"));

fn guiones() -> Result<Vec<Guion>, JsError> {
    serde_json::from_str(GUIONES).map_err(|e| JsError::new(&format!("guiones ilegibles: {e}")))
}

/// Los identificadores de los guiones que hay: `["G05-mover-string", ...]`.
#[wasm_bindgen]
pub fn guiones_disponibles() -> Result<Vec<String>, JsError> {
    Ok(guiones()?.into_iter().map(|g| g.id).collect())
}

/// «El guion X resuelto» para una lámina de `ancho` unidades (480 en escritorio, 320 en móvil):
/// cada paso con su escena, su disposición y su error si lo hay (plan 6.9.9).
#[wasm_bindgen]
pub fn guion_resuelto(id: &str, ancho: i32) -> Result<Ts<GuionResuelto>, JsError> {
    let guion = guiones()?
        .into_iter()
        .find(|g| g.id == id)
        .ok_or_else(|| JsError::new(&format!("no hay ningún guion «{id}»")))?;
    let resuelto =
        memoria::preparar(&guion, ancho).map_err(|e| JsError::new(&format!("{id}: {e}")))?;
    Ok(resuelto.into_ts()?)
}
