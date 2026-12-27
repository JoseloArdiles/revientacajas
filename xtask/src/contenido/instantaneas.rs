//! Fase 12 (6.8.6): lo que dijo `rustc` de cada reto, guardado en
//! `contenido/instantaneas/<distrito>/<id>.snap` con `insta`.
//!
//! Son archivos generados pero **versionados**: su *diff* es justo lo que hay que revisar cuando
//! cambia la versión de Rust o un reto. Si una instantánea es nueva o cambia, `insta` escribe al
//! lado un `.snap.new` y `cargo insta review` deja aceptarlas una a una. Con `--aceptar` (o
//! `INSTA_UPDATE=always`) se escriben directamente. En la CI no se escribe nada y es un error.

use std::panic::AssertUnwindSafe;
use std::path::Path;

use serde::{Deserialize, Serialize};
use taller::FinPrograma;

use super::ejecucion::{Diag, Hecho};
use super::leer::RetoLeido;
use super::validar::codigo_canonico;
use super::verificar::Trabajo;

/// Lo que se guarda de un reto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instantanea {
    pub reto: String,
    pub rustc: String,
    /// Solo en las variantes de una plantilla: su programa. No está escrito en ningún otro sitio, y sin
    /// él no se sabría si la instantánea sigue valiendo al cambiar los parámetros.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programa: Option<String>,
    pub trabajos: Vec<TrabajoGuardado>,
}

/// Lo que pasó con uno de sus programas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrabajoGuardado {
    pub nombre: String,
    pub compila: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnosticos: Vec<Diag>,
    /// La salida en el taller (`wasm32-wasip1`), si se ejecutó.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salida: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fin: Option<FinPrograma>,
    /// Cuántas ejecuciones nativas dieron lo mismo que el taller (3 si todo va bien).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ejecuciones_nativas_iguales: Option<usize>,
}

/// Junta cada programa que se pidió compilar con lo que pasó.
pub fn construir(reto: &RetoLeido, rustc: &str, trabajos: &[(&Trabajo, &Hecho)]) -> Instantanea {
    Instantanea {
        reto: reto.fuente.id.clone(),
        rustc: rustc.to_string(),
        programa: programa_de_variante(reto),
        trabajos: trabajos
            .iter()
            .map(|(t, h)| TrabajoGuardado {
                nombre: t.nombre.clone(),
                compila: h.compila,
                diagnosticos: h.diagnosticos.clone(),
                salida: h.taller.as_ref().map(|c| recortar(&c.salida)),
                fin: h.taller.as_ref().map(|c| c.fin.clone()),
                ejecuciones_nativas_iguales: h
                    .taller
                    .as_ref()
                    .filter(|_| !h.nativo.is_empty())
                    .map(|c| h.nativo.iter().filter(|n| n.salida == c.salida).count()),
            })
            .collect(),
    }
}

/// El programa de una variante, si `reto` lo es.
pub fn programa_de_variante(reto: &RetoLeido) -> Option<String> {
    reto.variante.as_ref()?;
    codigo_canonico(&reto.fuente).ok()?
}

/// Una salida enorme (un bucle que no termina) no se guarda entera: con el principio basta para
/// ver qué pasó, y el archivo sigue siendo fácil de revisar.
fn recortar(salida: &str) -> String {
    const MAXIMO: usize = 400;
    if salida.chars().count() <= MAXIMO {
        return salida.to_string();
    }
    let principio: String = salida.chars().take(MAXIMO).collect();
    format!("{principio}… (recortada: {} bytes en total)", salida.len())
}

/// Compara con la instantánea guardada. `Ok(true)`: igual. `Ok(false)`: nueva o distinta (insta
/// ya enseñó la diferencia y dejó el `.snap.new`, o la escribió si se pidió aceptar).
pub fn comprobar(
    carpeta: &Path,
    repo: &Path,
    reto: &RetoLeido,
    datos: &Instantanea,
) -> Result<bool, String> {
    let texto = serde_json::to_string_pretty(datos).map_err(|e| e.to_string())?;
    let id = reto.fuente.id.as_str();
    let guardada = carpeta.join(format!("{id}.snap"));
    if leer_texto(&guardada).is_some_and(|guardado| guardado.trim() == texto.trim()) {
        return Ok(true);
    }
    std::fs::create_dir_all(carpeta)
        .map_err(|e| format!("no se pudo crear {}: {e}", carpeta.display()))?;
    let mut ajustes = insta::Settings::clone_current();
    ajustes.set_snapshot_path(carpeta);
    ajustes.set_prepend_module_to_snapshot(false);
    ajustes.set_omit_expression(true);
    ajustes.set_input_file(repo.join(&reto.ruta));
    ajustes.set_description(format!(
        "Lo que dijo rustc de {id}. Lo genera `cargo xtask contenido --verificar`: no se edita a mano."
    ));
    // insta avisa de una diferencia entrando en pánico (está pensado para pruebas). Se recoge el
    // pánico para seguir con los demás retos; el aviso con la diferencia ya lo ha impreso insta.
    let previo = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let _ = std::panic::catch_unwind(AssertUnwindSafe(|| {
        ajustes.bind(|| insta::assert_snapshot!(id, texto));
    }));
    std::panic::set_hook(previo);
    Ok(false)
}

/// El contenido guardado de una instantánea, sin la cabecera de insta.
fn leer_texto(ruta: &Path) -> Option<String> {
    let texto = std::fs::read_to_string(ruta).ok()?;
    let texto = texto.replace("\r\n", "\n");
    // Formato de insta: «---», la cabecera YAML, «---» y después el contenido.
    let resto = texto.strip_prefix("---\n")?;
    let fin = resto.find("\n---\n")?;
    Some(resto[fin + 5..].to_string())
}

/// Lee una instantánea guardada (para meter los resultados precalculados en el JSON).
pub fn leer(carpeta: &Path, id: &str) -> Option<Instantanea> {
    leer_archivo(&carpeta.join(format!("{id}.snap")))
}

/// Lo mismo, de un archivo cualquiera: también el `.snap.new` que espera a que alguien lo revise.
pub fn leer_archivo(ruta: &Path) -> Option<Instantanea> {
    serde_json::from_str(&leer_texto(ruta)?).ok()
}
