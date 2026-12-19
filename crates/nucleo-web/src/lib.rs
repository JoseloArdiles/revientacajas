//! # La fachada web del núcleo
//!
//! Lleva `nucleo` a JavaScript con `wasm-bindgen`. Los tipos de la frontera (`Accion`, `Evento`,
//! `VistaPartida`...) se generan en TypeScript con `tsify`: si alguien cambia un campo en Rust y
//! olvida la interfaz, `svelte-check` falla (plan maestro 6.5.2).
//!
//! La interfaz usa una sola clase, `Motor`, y su puerta `despachar(accion, ahora)`.

use nucleo::{Accion, Catalogo, Partida, Resultado, VistaPartida};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// El motor del juego tal como lo ve JavaScript.
#[wasm_bindgen]
pub struct Motor {
    partida: Partida,
}

#[wasm_bindgen]
impl Motor {
    /// Partida nueva. Sin `catalogo` (JSON), usa el catálogo de ejemplo del esqueleto.
    #[wasm_bindgen(constructor)]
    pub fn new(catalogo: Option<String>) -> Result<Motor, JsError> {
        console_error_panic_hook::set_once();
        let catalogo = match catalogo {
            Some(json) => Catalogo::desde_json(&json)?,
            None => Catalogo::de_ejemplo(),
        };
        Ok(Motor {
            partida: Partida::nueva(catalogo),
        })
    }

    /// La única puerta para cambiar la partida. `ahora`: minutos locales desde una época fija.
    pub fn despachar(&mut self, accion: Ts<Accion>, ahora: u32) -> Result<Ts<Resultado>, JsError> {
        let accion: Accion = accion.to_rust()?;
        let resultado = self.partida.despachar(accion, ahora)?;
        Ok(resultado.into_ts()?)
    }

    /// Lo que la interfaz pinta, sin soluciones.
    pub fn vista(&self) -> Result<Ts<VistaPartida>, JsError> {
        Ok(self.partida.vista().into_ts()?)
    }
}

/// La versión del núcleo, para comprobar desde la interfaz qué WASM se ha cargado.
#[wasm_bindgen]
pub fn version_nucleo() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
