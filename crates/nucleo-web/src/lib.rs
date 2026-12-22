//! # La fachada web del núcleo
//!
//! Lleva `nucleo` a JavaScript con `wasm-bindgen`. Los tipos de la frontera (`Accion`, `Evento`,
//! `VistaPartida`...) se generan en TypeScript con `tsify`: si alguien cambia un campo en Rust y
//! olvida la interfaz, `svelte-check` falla (plan maestro 6.5.2).
//!
//! La interfaz usa una sola clase, `Motor`. El contenido le llega en dos tiempos: `indice.json` en el
//! constructor y cada distrito, cuando se entra en él, con `cargar_distrito`. La partida solo cambia
//! por `despachar(accion, ahora)`, y las láminas salen de `guion(id, ancho)`.
//!
//! Lo que se pinta en todas partes viene en `vista()`. Las pantallas grandes tienen la suya y se pide
//! al abrirlas: `llavero()`, `expediente()`, `estuche()` y `trastienda()`.

use memoria::{Guion, GuionResuelto};
use nucleo::{Accion, CajaId, Cargada, Catalogo, Partida, Resultado, VistaPartida};
use nucleo::{VistaExpediente, VistaInsignia, VistaLlave, VistaTrastienda};
use serde::Serialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// Las llaves, para el llavero (P16).
#[derive(Serialize, Tsify)]
pub struct VistaLlavero(Vec<VistaLlave>);

/// Las insignias, para el estuche (P18).
#[derive(Serialize, Tsify)]
pub struct VistaEstuche(Vec<VistaInsignia>);

/// El motor del juego tal como lo ve JavaScript: la partida y el contenido con el que se juega.
#[wasm_bindgen]
pub struct Motor {
    partida: Partida,
    catalogo: Catalogo,
    /// Los guiones de los distritos cargados. El núcleo no sabe de láminas: los guarda la fachada.
    guiones: Vec<Guion>,
    migrada: bool,
    apartadas: Vec<CajaId>,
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
        let Cargada {
            partida,
            migrada,
            apartadas,
        } = match guardada {
            Some(json) => Partida::cargar(&json, &catalogo)?,
            None => Cargada {
                partida: Partida::nueva(semilla),
                migrada: false,
                apartadas: Vec::new(),
            },
        };
        Ok(Motor {
            partida,
            catalogo,
            guiones: Vec::new(),
            migrada,
            apartadas,
        })
    }

    /// ¿Venía la partida de una versión anterior del juego? Entonces conviene guardarla ya, con una
    /// copia de la antigua al lado.
    #[wasm_bindgen(getter)]
    pub fn migrada(&self) -> bool {
        self.migrada
    }

    /// Las cajas a medias que esta versión del juego ha cambiado y hay que empezar otra vez.
    #[wasm_bindgen(getter)]
    pub fn apartadas(&self) -> Vec<String> {
        self.apartadas.iter().map(|id| id.0.clone()).collect()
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

    /// Lo mismo, para cualquier acción: el repaso y el golpe del día sacan ruedas de varios distritos.
    /// Se llama hasta que no falte nada, y después, `despachar`.
    pub fn falta_para(&self, accion: Ts<Accion>, ahora: u32) -> Result<Option<String>, JsError> {
        let accion: Accion = json::leer(&en_texto(&accion.into())?)?;
        Ok(self.partida.falta_para(&self.catalogo, accion, ahora))
    }

    /// El archivo con las insignias y los cosméticos, para `cargar_coleccion`. `undefined` si ya está
    /// o si este contenido no trae.
    pub fn coleccion_por_cargar(&self) -> Option<String> {
        let cargada = self.catalogo.coleccion().version > 0;
        let ruta = self.catalogo.indice().coleccion.clone();
        ruta.filter(|_| !cargada)
    }

    /// Añade las insignias y los cosméticos. Las insignias que ya se habían ganado llegan con la acción
    /// siguiente.
    pub fn cargar_coleccion(&mut self, json: &str) -> Result<(), JsError> {
        Ok(self.catalogo.cargar_coleccion(json)?)
    }

    /// La única puerta para cambiar la partida. `ahora`: minutos locales desde una época fija.
    pub fn despachar(&mut self, accion: Ts<Accion>, ahora: u32) -> Result<Ts<Resultado>, JsError> {
        let accion: Accion = json::leer(&en_texto(&accion.into())?)?;
        let resultado = self.partida.despachar(&self.catalogo, accion, ahora)?;
        Ok(resultado.into_ts()?)
    }

    /// Lo que la interfaz pinta, sin soluciones.
    pub fn vista(&self) -> Result<Ts<VistaPartida>, JsError> {
        Ok(self.partida.vista(&self.catalogo).into_ts()?)
    }

    /// Las llaves del llavero, con su historial.
    pub fn llavero(&self) -> Result<Ts<VistaLlavero>, JsError> {
        Ok(VistaLlavero(self.partida.llavero(&self.catalogo)).into_ts()?)
    }

    /// Los números y el diario del expediente.
    pub fn expediente(&self) -> Result<Ts<VistaExpediente>, JsError> {
        Ok(self.partida.expediente(&self.catalogo).into_ts()?)
    }

    /// Las insignias, conseguidas o no.
    pub fn estuche(&self) -> Result<Ts<VistaEstuche>, JsError> {
        Ok(VistaEstuche(self.partida.insignias(&self.catalogo)).into_ts()?)
    }

    /// Lo que se vende, lo que ya es suyo y la máquina del Tuerto.
    pub fn trastienda(&self) -> Result<Ts<VistaTrastienda>, JsError> {
        Ok(self.partida.trastienda(&self.catalogo).into_ts()?)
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
