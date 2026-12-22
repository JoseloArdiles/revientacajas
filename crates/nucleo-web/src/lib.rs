//! # La fachada web del núcleo
//!
//! Lleva `nucleo` a JavaScript con `wasm-bindgen`. Los tipos de la frontera (`Accion`, `Evento`,
//! `VistaPartida`...) se generan en TypeScript con `tsify`: si alguien cambia un campo en Rust y
//! olvida la interfaz, `svelte-check` falla (plan maestro 6.5.2).
//!
//! La interfaz usa una sola clase, `Motor`. El contenido le llega en dos tiempos: `indice.json` en el
//! constructor y cada distrito, cuando se entra en él, con `cargar_distrito`. La partida solo cambia
//! por `despachar(accion, ahora)`, y las láminas salen de `guion(id, ancho)`.

use memoria::{Guion, GuionResuelto};
use nucleo::{Accion, CajaId, Catalogo, Partida, Resultado, VistaPartida};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// El motor del juego tal como lo ve JavaScript: la partida y el contenido con el que se juega.
#[wasm_bindgen]
pub struct Motor {
    partida: Partida,
    catalogo: Catalogo,
    /// Los guiones de los distritos cargados. El núcleo no sabe de láminas: los guarda la fachada.
    guiones: Vec<Guion>,
}

#[wasm_bindgen]
impl Motor {
    /// Abre la partida `guardada` (el texto que dio `exportar`) o, si no hay, una nueva.
    ///
    /// `semilla` sale de `crypto.getRandomValues` y solo cuenta para las nuevas: una guardada sigue
    /// con la suya.
    ///
    /// `indice` es el texto de `indice.json`. Entra aquí, y no en una función aparte, porque una
    /// partida guardada se comprueba contra él: así nunca hay un motor a medio hacer. Sin índice, usa
    /// el contenido de ejemplo, que ya lleva sus retos.
    #[wasm_bindgen(constructor)]
    pub fn new(
        indice: Option<String>,
        guardada: Option<String>,
        semilla: u64,
    ) -> Result<Motor, JsError> {
        console_error_panic_hook::set_once();
        let catalogo = match indice {
            Some(json) => Catalogo::desde_json(&json)?,
            None => Catalogo::de_ejemplo(),
        };
        let partida = match guardada {
            Some(json) => Partida::cargar(&json, &catalogo)?,
            None => Partida::nueva(semilla),
        };
        Ok(Motor {
            partida,
            catalogo,
            guiones: Vec::new(),
        })
    }

    /// Añade los retos y los guiones de un distrito: el texto de uno de los archivos del índice.
    /// Cargar dos veces el mismo no hace nada.
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError> {
        for guion in self.catalogo.cargar_json::<Guion>(json)? {
            if self.guiones.iter().all(|g| g.id != guion.id) {
                self.guiones.push(guion);
            }
        }
        Ok(())
    }

    /// El archivo que hay que descargar y pasar a `cargar_distrito` antes de empezar una caja, con la
    /// ruta desde la carpeta del índice. `undefined` si ya está todo.
    pub fn por_cargar(&self, caja: String) -> Option<String> {
        let caja = self.catalogo.caja(&CajaId(caja))?;
        self.catalogo.por_cargar(caja).map(Into::into)
    }

    /// La única puerta para cambiar la partida. `ahora`: minutos locales desde una época fija.
    pub fn despachar(&mut self, accion: Ts<Accion>, ahora: u32) -> Result<Ts<Resultado>, JsError> {
        let accion: Accion = nucleo::json::leer(&en_texto(&accion.into())?)?;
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

    /// Los identificadores de los guiones cargados: `["G05-mover-string", ...]`.
    pub fn guiones(&self) -> Vec<String> {
        self.guiones.iter().map(|g| g.id.clone()).collect()
    }

    /// Un guion resuelto para una lámina de `ancho` unidades (480 en escritorio, 320 en móvil): cada
    /// paso con su escena, su disposición y su error si lo hay (plan 6.9.9).
    pub fn guion(&self, id: &str, ancho: i32) -> Result<Ts<GuionResuelto>, JsError> {
        let guion = self
            .guiones
            .iter()
            .find(|g| g.id == id)
            .ok_or_else(|| JsError::new(&format!("no está cargado el guion «{id}»")))?;
        let resuelto =
            memoria::preparar(guion, ancho).map_err(|e| JsError::new(&format!("{id}: {e}")))?;
        Ok(resuelto.into_ts()?)
    }
}

/// Un valor de JavaScript en JSON. Lo que llega se lee con el lector del núcleo, el mismo que lee el
/// contenido: así no hace falta otro solo para esto (plan 6.12.1).
fn en_texto(valor: &JsValue) -> Result<String, JsError> {
    js_sys::JSON::stringify(valor)
        .map(String::from)
        .map_err(|_| JsError::new("la acción no se puede pasar a JSON"))
}

/// La versión del núcleo, para comprobar desde la interfaz qué WASM se ha cargado.
#[wasm_bindgen]
pub fn version_nucleo() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
