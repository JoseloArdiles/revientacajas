//! # Los comandos del taller (plan maestro 6.10.3)
//!
//! La interfaz dice **qué** reto y **qué** código; el resto lo pone el taller: las pruebas ocultas, los
//! argumentos de `rustc` y los límites.
//!
//! Todo lo que compila pasa por la misma puerta ([`Taller::trabajar`]): nunca hay dos `rustc` a la vez,
//! y lo último que se pide para a lo anterior.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use taller::correr::{
    self, InformeEjecucion, InformePruebas, InformeRespuesta, RespuestaPorProbar, UltimoPrograma,
};
use taller::escribano::{ConMensajes, Escribano};
use taller::etapas::{self, Etapa, InformeEtapa};
use taller::proyecto::{self, InformeProyecto};
use taller::retos::{self, Avance, InformeComprobacion, InformeReto, Mesa, VistaRetoTaller};
use taller::turnos::Turnos;
use taller::{Archivo, ContenidoTaller, EstadoTaller, InformeTaller, Prueba, Rustc};
use tauri::State;
use tauri::ipc::Channel;

use crate::propuestas::Propuestas;
use crate::trabajos::{self, Editor, Trabajos};

/// Lo que `cargo xtask contenido` preparó para el taller: lo mete `build.rs` en el programa.
const CONTENIDO: &str = include_str!(concat!(env!("OUT_DIR"), "/taller.json"));

/// El editor de práctica, sin ningún reto.
const LIBRE: &str = "libre";

/// Lo que el taller recuerda mientras el juego está abierto.
pub struct Taller {
    contenido: ContenidoTaller,
    /// Traduce lo que dice `rustc`.
    escribano: Escribano,
    turnos: Turnos,
    /// El Rust encontrado: buscarlo tarda y no cambia de un momento a otro.
    rustc: Mutex<Option<Rustc>>,
    ultimo: UltimoPrograma,
    /// Cuántas veces se ha compilado cada reto sin resolverlo.
    compilaciones: Mutex<HashMap<String, u16>>,
    trabajos: Trabajos,
    propuestas: Propuestas,
}

pub type ElTaller<'a> = State<'a, Arc<Taller>>;

impl Taller {
    pub fn nuevo(trabajos: Trabajos, propuestas: Propuestas) -> Result<Taller, String> {
        let contenido = ContenidoTaller::leer(CONTENIDO)?;
        Ok(Taller {
            escribano: Escribano::nuevo(&contenido.escribano)?,
            contenido,
            turnos: Turnos::default(),
            rustc: Mutex::default(),
            ultimo: UltimoPrograma::default(),
            compilaciones: Mutex::default(),
            trabajos,
            propuestas,
        })
    }

    /// Busca Rust en el equipo y lo recuerda si está listo.
    fn buscar(&self) -> EstadoTaller {
        let estado = taller::buscar_rustc();
        let listo = match &estado {
            EstadoTaller::Listo { rustc } => Some(rustc.clone()),
            _ => None,
        };
        *self.rustc.lock().unwrap_or_else(PoisonError::into_inner) = listo;
        estado
    }

    fn rustc(&self) -> Result<Rustc, String> {
        let guardado = self.rustc.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(rustc) = guardado.clone() {
            return Ok(rustc);
        }
        drop(guardado);
        match self.buscar() {
            EstadoTaller::Listo { rustc } => Ok(rustc),
            _ => Err("El taller no está preparado: abre «Preparar el taller».".into()),
        }
    }

    /// Entra en el taller (y para a quien estuviera), hace `trabajo` y traduce los errores que traiga.
    fn trabajar<T: ConMensajes>(
        &self,
        avisar: &dyn Fn(Avance),
        trabajo: impl FnOnce(&Mesa) -> T,
    ) -> Result<T, String> {
        let rustc = self.rustc()?;
        let turno = self.turnos.entrar();
        let mut informe = trabajo(&Mesa {
            rustc: &rustc,
            testigo: turno.testigo().clone(),
            avisar,
        });
        self.escribano.anotar(informe.mensajes());
        Ok(informe)
    }

    /// Una compilación más de este reto. Devuelve cuántas van.
    fn contar(&self, reto: &str) -> u16 {
        let mut cuentas = self
            .compilaciones
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let cuenta = cuentas.entry(reto.into()).or_default();
        *cuenta = cuenta.saturating_add(1);
        *cuenta
    }

    /// Una que no cuenta (se paró) o el final (se resolvió).
    fn descontar(&self, reto: &str, todas: bool) {
        let mut cuentas = self
            .compilaciones
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if todas {
            cuentas.remove(reto);
        } else if let Some(cuenta) = cuentas.get_mut(reto) {
            *cuenta = cuenta.saturating_sub(1);
        }
    }

    fn probar_reto(
        &self,
        id: &str,
        archivos: &[Archivo],
        avisar: &dyn Fn(Avance),
    ) -> Result<InformeReto, String> {
        let reto = self.contenido.reto(id)?;
        self.trabajar(avisar, |mesa| {
            let van = self.contar(id);
            let informe = retos::probar(mesa, reto, archivos, van);
            if informe.apunte.is_none() || informe.superado {
                self.descontar(id, informe.superado);
            }
            informe
        })
    }

    /// Los trabajos que el juego conoce: un reto, una etapa o el taller libre.
    fn conoce(&self, trabajo: &str) -> Result<(), String> {
        let etapas = etapas::todas();
        let conocido = trabajo == LIBRE
            || self.contenido.retos.iter().any(|r| r.id == trabajo)
            || etapas.iter().any(|e| e.id == trabajo);
        match conocido {
            true => Ok(()),
            false => Err(format!("El taller no conoce «{trabajo}».")),
        }
    }

    fn biblioteca(&self, trabajo: &str) -> Option<&str> {
        self.contenido.reto(trabajo).ok()?.biblioteca.as_deref()
    }
}

/// Hace un trabajo largo en otro hilo: así la ventana no se queda parada.
async fn aparte<T: Send + 'static>(
    taller: ElTaller<'_>,
    trabajo: impl FnOnce(&Taller) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let taller = Arc::clone(&taller);
    tauri::async_runtime::spawn_blocking(move || trabajo(&taller))
        .await
        .map_err(|e| format!("El taller ha fallado: {e}"))?
}

fn callado(_: Avance) {}

/// ¿Hay Rust en el equipo y está listo para el taller? Busca sin depender del PATH heredado.
#[tauri::command]
pub async fn estado_taller(taller: ElTaller<'_>) -> Result<EstadoTaller, String> {
    aparte(taller, |t| Ok(t.buscar())).await
}

/// «Preparar el taller»: `rustup target add wasm32-wasip1`, solo tras confirmar quien juega. Cada línea
/// llega por `lineas` en cuanto sale.
#[tauri::command]
pub async fn preparar_taller(
    lineas: Channel<String>,
    taller: ElTaller<'_>,
) -> Result<String, String> {
    aparte(taller, move |t| match t.buscar() {
        EstadoTaller::FaltaObjetivo { rustc } | EstadoTaller::Listo { rustc } => {
            taller::estado::preparar(&rustc, |linea| {
                // Si ya no escucha nadie, da igual: el resultado entero va al final.
                let _ = lineas.send(linea.to_string());
            })
        }
        EstadoTaller::RustAntiguo { .. } => {
            Err("Tu Rust es anterior a la 1.85. Ejecuta `rustup update` y vuelve a probar.".into())
        }
        EstadoTaller::SinRust => Err("No se ha encontrado Rust en este equipo.".into()),
    })
    .await
}

/// «Parar»: corta la compilación o el programa que esté en marcha.
#[tauri::command]
pub fn parar_taller(taller: ElTaller<'_>) {
    taller.turnos.parar();
}

/// Con qué se empieza un reto y qué pruebas se ven.
#[tauri::command]
pub fn reto_del_taller(reto: &str, taller: ElTaller<'_>) -> Result<VistaRetoTaller, String> {
    taller.contenido.reto(reto).map(|r| r.vista())
}

/// Los errores mientras se escribe: tipos y préstamos, sin generar el programa. Sin `reto`, en el
/// taller libre.
#[tauri::command]
pub async fn comprobar_codigo(
    reto: Option<String>,
    archivos: Vec<Archivo>,
    taller: ElTaller<'_>,
) -> Result<InformeComprobacion, String> {
    aparte(taller, move |t| {
        let reto = reto.map(|id| t.contenido.reto(&id)).transpose()?;
        t.trabajar(&callado, |mesa| retos::comprobar(mesa, reto, &archivos))
    })
    .await
}

/// «Compilar y probar». `avance` va contando por dónde va.
#[tauri::command]
pub async fn probar_reto(
    reto: String,
    archivos: Vec<Archivo>,
    avance: Channel<Avance>,
    taller: ElTaller<'_>,
) -> Result<InformeReto, String> {
    aparte(taller, move |t| {
        t.probar_reto(&reto, &archivos, &|a| {
            let _ = avance.send(a);
        })
    })
    .await
}

/// Mide el proyecto final para su rúbrica. `reto` es la última fase del Banco Central.
#[tauri::command]
pub async fn medir_proyecto(
    reto: String,
    archivos: Vec<Archivo>,
    avance: Channel<Avance>,
    taller: ElTaller<'_>,
) -> Result<InformeProyecto, String> {
    aparte(taller, move |t| {
        let reto = t.contenido.reto(&reto)?;
        let avisar = |a| {
            let _ = avance.send(a);
        };
        t.trabajar(&avisar, |mesa| proyecto::medir(mesa, reto, &archivos))
    })
    .await
}

/// Ejecuta un programa del taller libre. `escrito` es todo lo tecleado hasta ahora.
#[tauri::command]
pub async fn probar_programa(
    archivos: Vec<Archivo>,
    escrito: String,
    taller: ElTaller<'_>,
) -> Result<InformeEjecucion, String> {
    aparte(taller, move |t| {
        t.trabajar(&callado, |mesa| {
            correr::ejecutar(mesa, &archivos, &escrito, &t.ultimo)
        })
    })
    .await
}

/// Pasa las pruebas `#[test]` de un programa del taller libre.
#[tauri::command]
pub async fn probar_pruebas_propias(
    archivos: Vec<Archivo>,
    taller: ElTaller<'_>,
) -> Result<InformePruebas, String> {
    aparte(taller, move |t| {
        t.trabajar(&callado, |mesa| correr::probar_pruebas(mesa, &archivos))
    })
    .await
}

/// Compila el programa de un reto con una respuesta que el juego no conocía. Si funciona, la apunta en
/// `propuestas.json`.
#[tauri::command]
pub async fn probar_respuesta(
    respuesta: RespuestaPorProbar,
    taller: ElTaller<'_>,
) -> Result<InformeRespuesta, String> {
    aparte(taller, move |t| {
        let informe = t.trabajar(&callado, |mesa| correr::probar_respuesta(mesa, &respuesta))?;
        if informe.vale == Some(true)
            && let Err(error) = t.propuestas.apuntar(&respuesta)
        {
            // Que no se pueda apuntar no quita que la respuesta valga.
            eprintln!("{error}");
        }
        Ok(informe)
    })
    .await
}

/// Las 14 etapas de `examples/`.
#[tauri::command]
pub fn etapas_del_taller() -> Vec<Etapa> {
    etapas::todas()
}

/// El código original de una etapa, listo para el taller.
#[tauri::command]
pub fn copia_de_etapa(etapa: &str) -> Result<String, String> {
    etapas::copia(etapa).ok_or_else(|| format!("No hay ninguna etapa «{etapa}»."))
}

/// «Ejecutar la etapa».
#[tauri::command]
pub async fn ejecutar_etapa(
    etapa: String,
    codigo: String,
    escrito: String,
    taller: ElTaller<'_>,
) -> Result<InformeEtapa, String> {
    aparte(taller, move |t| {
        t.trabajar(&callado, |mesa| {
            etapas::ejecutar(mesa, &etapa, &codigo, &escrito, &t.ultimo)
        })
    })
    .await
}

/// «Pasar las pruebas» de una etapa.
#[tauri::command]
pub async fn probar_etapa(
    etapa: String,
    codigo: String,
    taller: ElTaller<'_>,
) -> Result<InformeEtapa, String> {
    aparte(taller, move |t| {
        t.trabajar(&callado, |mesa| etapas::probar(mesa, &etapa, &codigo))
    })
    .await
}

/// ¿Está hecho el encargo?
#[tauri::command]
pub async fn comprobar_encargo(
    encargo: String,
    codigo: String,
    escrito: String,
    taller: ElTaller<'_>,
) -> Result<InformeEtapa, String> {
    aparte(taller, move |t| {
        let encargo = t.contenido.encargo(&encargo)?;
        let comprobar =
            |mesa: &Mesa| etapas::comprobar_encargo(mesa, encargo, &codigo, &escrito, &t.ultimo);
        // El que no se puede comprobar no compila nada: se da por hecho sin tener Rust.
        match encargo.validacion {
            etapas::Validacion::Manual => Ok(etapas::hecho_a_mano(encargo)),
            _ => t.trabajar(&callado, comprobar),
        }
    })
    .await
}

/// El código guardado de un reto, de una etapa o del taller libre. `null` si no se ha empezado.
#[tauri::command]
pub fn leer_trabajo(trabajo: &str, taller: ElTaller<'_>) -> Result<Option<Vec<Archivo>>, String> {
    taller.conoce(trabajo)?;
    taller.trabajos.leer(trabajo)
}

#[tauri::command]
pub fn guardar_trabajo(
    trabajo: &str,
    archivos: Vec<Archivo>,
    taller: ElTaller<'_>,
) -> Result<(), String> {
    taller.conoce(trabajo)?;
    let biblioteca = taller.biblioteca(trabajo);
    taller.trabajos.guardar(trabajo, &archivos, biblioteca)?;
    Ok(())
}

/// «Restaurar el original», después de confirmarlo.
#[tauri::command]
pub fn olvidar_trabajo(trabajo: &str, taller: ElTaller<'_>) -> Result<(), String> {
    taller.conoce(trabajo)?;
    taller.trabajos.olvidar(trabajo)
}

/// «Abrir en mi editor»: guarda el código y abre su carpeta. Al volver al juego, `leer_trabajo` trae lo
/// que se haya cambiado.
#[tauri::command]
pub async fn abrir_en_editor(
    trabajo: String,
    archivos: Vec<Archivo>,
    taller: ElTaller<'_>,
) -> Result<Editor, String> {
    aparte(taller, move |t| {
        t.conoce(&trabajo)?;
        let biblioteca = t.biblioteca(&trabajo);
        let carpeta = t.trabajos.guardar(&trabajo, &archivos, biblioteca)?;
        trabajos::abrir(&carpeta)
    })
    .await
}

/// Cuántas respuestas hay apuntadas, para enseñar o no «Exportar propuestas».
#[tauri::command]
pub fn cuantas_propuestas(taller: ElTaller<'_>) -> Result<usize, String> {
    taller.propuestas.cuantas()
}

impl Taller {
    /// El texto de «Exportar propuestas». `None` si no hay ninguna.
    pub fn propuestas_por_exportar(&self) -> Result<Option<String>, String> {
        self.propuestas.exportar()
    }
}

/// «Compilar y probar» el código del taller libre del *spike* S2 contra sus pruebas.
#[tauri::command]
pub async fn probar_codigo(codigo: String, taller: ElTaller<'_>) -> Result<InformeTaller, String> {
    aparte(taller, move |t| {
        t.trabajar(&callado, |mesa| {
            taller::probar(mesa.rustc, &codigo, &pruebas_del_taller_libre())
        })
    })
    .await
}

/// Las pruebas del reto de ejemplo: una función `saludo(nombre)` que devuelve un saludo.
fn pruebas_del_taller_libre() -> Vec<Prueba> {
    vec![
        Prueba {
            nombre: "Saluda a Reme".into(),
            codigo: "comparar(saludo(\"Reme\"), String::from(\"¡Hola, Reme!\"));".into(),
        },
        Prueba {
            nombre: "Saluda al Tuerto".into(),
            codigo: "comparar(saludo(\"Tuerto\"), String::from(\"¡Hola, Tuerto!\"));".into(),
        },
    ]
}

/// Lo que ha hecho un diálogo de guardar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Exportado {
    Guardado,
    /// Se cerró el diálogo sin elegir nada.
    Cancelado,
    /// No había nada que exportar.
    Vacio,
}
