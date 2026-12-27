//! # La fachada web de las láminas
//!
//! Lleva el *crate* `memoria` a JavaScript. Va en un WASM aparte del núcleo (`nucleo-web`) porque para
//! jugar la primera rueda no hace falta: se descarga con la primera lámina o el primer minijuego, y así
//! el juego se abre antes (plan 6.12.1).
//!
//! La interfaz usa una sola clase, `MotorLaminas`. No guarda nada de la partida: recibe el mismo JSON de
//! cada distrito que el núcleo y resuelve lo que se le pide.
//!
//! **Rust que se ve aquí:** `a_ts` es una función genérica con dos restricciones: vale para
//! cualquier tipo que se pueda escribir y que tenga su forma en TypeScript (parada 12).

use memoria::{FichaMinijuego, GuionResuelto, Laminas, Minijuego, VistaMinijuego};
use serde::Serialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// Del JSON de un distrito, lo único que interesa aquí.
struct DeDistrito {
    laminas: Laminas,
}
json::campos! { DeDistrito { laminas } }

/// Dónde está cada pieza de un minijuego. Es el mismo tipo que [`memoria::Jugada`], con nombre en
/// TypeScript.
#[derive(Serialize, Tsify)]
pub struct Jugada(Vec<Option<u8>>);

/// Las láminas y los minijuegos de los distritos cargados.
#[wasm_bindgen]
#[derive(Default)]
pub struct MotorLaminas {
    laminas: Laminas,
}

#[wasm_bindgen]
impl MotorLaminas {
    /// Sin ninguna lámina: llegan con cada distrito.
    #[wasm_bindgen(constructor)]
    pub fn new() -> MotorLaminas {
        console_error_panic_hook::set_once();
        MotorLaminas::default()
    }

    /// Añade los guiones y los minijuegos de un distrito: el mismo texto que se le da al núcleo. Cargar
    /// dos veces el mismo no hace nada.
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError> {
        let DeDistrito { laminas: nuevas } = json::leer(json)?;
        let Laminas {
            guiones,
            minijuegos,
        } = &mut self.laminas;
        for guion in nuevas.guiones {
            if guiones.iter().all(|g| g.id != guion.id) {
                guiones.push(guion);
            }
        }
        for minijuego in nuevas.minijuegos {
            if minijuegos.iter().all(|m| m.id != minijuego.id) {
                minijuegos.push(minijuego);
            }
        }
        Ok(())
    }

    /// Los identificadores de los guiones cargados: `["G05-mover-string", ...]`.
    pub fn guiones(&self) -> Vec<String> {
        self.laminas.guiones.iter().map(|g| g.id.clone()).collect()
    }

    /// Un guion resuelto para una lámina de `ancho` unidades (480 en escritorio, 320 en móvil): cada
    /// paso con su escena, su disposición y su error si lo hay (plan 6.9.9).
    pub fn guion(&self, id: &str, ancho: i32) -> Result<Ts<GuionResuelto>, JsError> {
        let guion = self
            .laminas
            .guiones
            .iter()
            .find(|g| g.id == id)
            .ok_or_else(|| JsError::new(&format!("no está cargado el guion «{id}»")))?;
        let resuelto =
            memoria::preparar(guion, ancho).map_err(|e| JsError::new(&format!("{id}: {e}")))?;
        a_ts(resuelto)
    }

    /// Los identificadores de los minijuegos cargados: `["M1-carga-del-furgon", ...]`.
    pub fn minijuegos(&self) -> Vec<String> {
        let minijuegos = self.laminas.minijuegos.iter();
        minijuegos.map(|m| m.id.clone()).collect()
    }

    /// Lo que se pinta al abrir un minijuego: el tablero, las piezas y la jugada inicial.
    pub fn minijuego(&self, id: &str) -> Result<Ts<FichaMinijuego>, JsError> {
        let ficha = self.buscar(id)?.ficha();
        a_ts(ficha.map_err(|e| JsError::new(&e.to_string()))?)
    }

    /// Cómo queda el minijuego con esa jugada: dónde está cada pieza, en el orden de `piezas`, y `null`
    /// si todavía no está puesta. La jugada la guarda la interfaz: aquí no cambia nada.
    pub fn jugar(&self, id: &str, jugada: Ts<Jugada>) -> Result<Ts<VistaMinijuego>, JsError> {
        let texto = js_sys::JSON::stringify(&jugada.into())
            .map(String::from)
            .map_err(|_| JsError::new("la jugada no se puede pasar a JSON"))?;
        let jugada: memoria::Jugada = json::leer(&texto)?;
        let minijuego = self.buscar(id)?;
        if let Some(motivo) = minijuego.no_cabe(&jugada) {
            return Err(JsError::new(&motivo));
        }
        let vista = minijuego.ver(&jugada);
        a_ts(vista.map_err(|e| JsError::new(&e.to_string()))?)
    }
}

/// Lo mismo, como lo recibe TypeScript. Escribir estos tipos no falla; si fallara, el motivo exacto obligaría a llevar en el
/// WASM todos los mensajes de `serde_json`.
fn a_ts<T: Tsify + Serialize>(valor: T) -> Result<Ts<T>, JsError> {
    valor
        .into_ts()
        .map_err(|_| JsError::new("no se puede pasar a JavaScript"))
}

impl MotorLaminas {
    fn buscar(&self, id: &str) -> Result<&Minijuego, JsError> {
        let mut minijuegos = self.laminas.minijuegos.iter();
        minijuegos
            .find(|m| m.id == id)
            .ok_or_else(|| JsError::new(&format!("no está cargado el minijuego «{id}»")))
    }
}
