//! # La fachada web del núcleo
//!
//! Lleva `nucleo` a JavaScript con `wasm-bindgen`. Los tipos de la frontera (`Accion`, `Evento`,
//! `VistaPartida`...) se generan en TypeScript con `tsify`: si alguien cambia un campo en Rust y
//! olvida la interfaz, `svelte-check` falla (plan maestro 6.5.2).
//!
//! La interfaz usa una sola clase, `Motor`. El contenido le llega en dos tiempos: `indice.json` en el
//! constructor y cada distrito, cuando se entra en él, con `cargar_distrito`. La partida solo cambia
//! por `despachar(accion, ahora)`. Las láminas van en otro WASM, el de `laminas-web`: aquí no hacen
//! falta.
//!
//! Lo que se pinta en todas partes viene en `vista()`. Las pantallas grandes tienen la suya y se pide
//! al abrirlas: `llavero()`, `expediente()`, `estuche()` y `trastienda()`.
//!
//! **Rust que se ve aquí:** lo que puede fallar devuelve `Result<_, JsError>`, y `?` convierte cada
//! error del núcleo en uno de JavaScript sin escribir nada más (parada 11).

use nucleo::contenido::{Escena, FichaError, PlanDelJefe, Termino};
use nucleo::evaluar::{Explicacion, evaluar, para_el_taller, sin_responder};
use nucleo::{Accion, Baraja, CajaId, Cargada, Catalogo, Partida, Resultado, VistaPartida};
use nucleo::{ParaElTaller, PartidaImportada, Respuesta, ResumenPartida, RetoId};
use nucleo::{VistaExpediente, VistaInsignia, VistaLlave, VistaReto, VistaTrastienda};
use serde::Serialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

/// Las llaves, para el llavero (P16).
#[derive(Serialize, Tsify)]
pub struct VistaLlavero(Vec<VistaLlave>);

/// Las insignias, para el estuche (P18).
#[derive(Serialize, Tsify)]
pub struct VistaEstuche(Vec<VistaInsignia>);

/// Los términos, para el glosario del Cuaderno (P20) y las etiquetas de equipaje.
#[derive(Serialize, Tsify)]
pub struct VistaGlosario(Vec<Termino>);

/// El motor del juego tal como lo ve JavaScript: la partida y el contenido con el que se juega.
#[wasm_bindgen]
pub struct Motor {
    partida: Partida,
    catalogo: Catalogo,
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
            migrada,
            apartadas,
        })
    }

    /// El identificador de la partida: con él se guarda.
    #[wasm_bindgen(getter)]
    pub fn id(&self) -> String {
        self.partida.id().into()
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

    /// Añade los retos de un distrito: el texto de uno de los archivos del índice. Cargar dos veces el
    /// mismo no hace nada.
    ///
    /// Las láminas que trae las lee aparte su propio motor, el de `laminas-web`.
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError> {
        Ok(self.catalogo.cargar_json(json)?)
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

    /// El programa que hay que compilar para saber si vale una respuesta que no está en ninguna lista.
    /// Solo sirve en el escritorio: lo que diga el taller se manda en `Responder`, en `compilada`.
    /// `undefined` si la respuesta ya se sabe corregir.
    pub fn para_el_taller(
        &self,
        reto: String,
        respuesta: Ts<Respuesta>,
    ) -> Result<Option<Ts<ParaElTaller>>, JsError> {
        let respuesta: Respuesta = json::leer(&en_texto(&respuesta.into())?)?;
        let reto = self.catalogo.reto(&RetoId(reto));
        let programa = reto.and_then(|reto| para_el_taller(reto, &respuesta));
        Ok(programa.map(|p| p.into_ts()).transpose()?)
    }

    /// Qué significa un código de error (`"E0382"`) y cómo se arregla: la ficha del Escribano. `undefined`
    /// si no sale en ningún distrito cargado.
    pub fn ficha_de_error(&self, codigo: &str) -> Result<Option<Ts<FichaError>>, JsError> {
        let ficha = self.catalogo.ficha_de_error(codigo).cloned();
        Ok(ficha.map(|f| f.into_ts()).transpose()?)
    }

    /// El plan del Jefe de un distrito (`"05-el-puerto"`), por páginas. `undefined` si no está cargado o
    /// no tiene.
    pub fn plan_del_jefe(&self, distrito: &str) -> Result<Option<Ts<PlanDelJefe>>, JsError> {
        let plan = self.catalogo.plan_del_jefe(distrito).cloned();
        Ok(plan.map(|p| p.into_ts()).transpose()?)
    }

    /// Una escena de la historia (`"llegada"`): la pendiente de una parada, o una de las ya vistas para el
    /// Cuaderno. Al terminarla o saltarla se manda `RegistrarExploracion`. `undefined` si su distrito no está
    /// cargado.
    pub fn escena(&self, id: &str) -> Result<Option<Ts<Escena>>, JsError> {
        let escena = self.catalogo.escena(id).cloned();
        Ok(escena.map(|e| e.into_ts()).transpose()?)
    }

    /// Una pregunta de las del plan del Jefe o de una escena, fuera de una caja. `semilla` baraja las opciones: hay que dar
    /// la misma al corregirla.
    pub fn pregunta(&self, reto: String, semilla: u64) -> Result<Option<Ts<VistaReto>>, JsError> {
        let reto = self.catalogo.reto(&RetoId(reto));
        let vista = reto.map(|r| VistaReto::de(r, Baraja(semilla)));
        Ok(vista.map(|v| v.into_ts()).transpose()?)
    }

    /// Corrige una de esas preguntas. No toca la partida: ni da botín ni cuenta para el repaso.
    pub fn corregir_pregunta(
        &self,
        reto: String,
        semilla: u64,
        respuesta: Ts<Respuesta>,
    ) -> Result<Ts<Explicacion>, JsError> {
        let respuesta: Respuesta = json::leer(&en_texto(&respuesta.into())?)?;
        let Some(reto) = self.catalogo.reto(&RetoId(reto)) else {
            return Err(JsError::new("esa pregunta no está cargada"));
        };
        Ok(evaluar(reto, Baraja(semilla), &respuesta)?.into_ts()?)
    }

    /// La solución y la explicación de una pregunta, sin contestarla: para releer las ruedas de una caja ya
    /// abierta. Tampoco toca la partida. `undefined` si su distrito no está cargado.
    pub fn explicar_pregunta(
        &self,
        reto: String,
        semilla: u64,
    ) -> Result<Option<Ts<Explicacion>>, JsError> {
        let reto = self.catalogo.reto(&RetoId(reto));
        let explicacion = reto.map(|r| sin_responder(r, Baraja(semilla)));
        Ok(explicacion.transpose()?.map(|e| e.into_ts()).transpose()?)
    }

    /// Los términos del glosario. Vacío hasta que se carga la colección.
    pub fn glosario(&self) -> Result<Ts<VistaGlosario>, JsError> {
        Ok(VistaGlosario(self.catalogo.coleccion().glosario.clone()).into_ts()?)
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
}

/// De quién es una partida guardada y por dónde va, sin abrirla: para «¿Quién juega?». Falla si no se
/// puede leer.
#[wasm_bindgen]
pub fn examinar_partida(guardada: &str) -> Result<Ts<ResumenPartida>, JsError> {
    Ok(Partida::examinar(guardada)?.into_ts()?)
}

/// El archivo de «Exportar progreso», hecho con una partida guardada.
#[wasm_bindgen]
pub fn archivo_de_partida(guardada: &str) -> Result<String, JsError> {
    Ok(Partida::archivo(guardada, env!("CARGO_PKG_VERSION"))?)
}

/// Lee un archivo de «Importar progreso». Con `semilla` entra como partida nueva; sin ella, conserva su
/// identificador, para sustituir a la que ya había.
#[wasm_bindgen]
pub fn importar_partida(
    archivo: &str,
    semilla: Option<u64>,
) -> Result<Ts<PartidaImportada>, JsError> {
    Ok(Partida::importar(archivo, semilla)?.into_ts()?)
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

/// La versión de la forma en que se guardan las partidas.
#[wasm_bindgen]
pub fn version_partida() -> u32 {
    nucleo::VERSION_PARTIDA
}
