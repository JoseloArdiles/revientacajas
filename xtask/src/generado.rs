//! Lo que comparten las órdenes que generan un archivo versionado desde un TOML (`cargo xtask sonidos` y
//! `cargo xtask creditos`): leer el TOML con errores en español y escribir el resultado, o solo comprobar
//! que está al día.
//!
//! **Rust que se ve aquí:** [`leer_toml`] es genérica: quien la llama decide en qué tipo se
//! convierte el texto (parada 12). Y el `match` de [`sin_problemas`] distingue una lista vacía, una
//! con un solo elemento y las demás (parada 8).

use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

use crate::contenido::leer::traducir_error;
use crate::tokens::mismo_texto;

/// Lee un archivo del repositorio. `archivo` es su ruta desde la raíz, con `/`.
pub fn leer_texto(raiz: &Path, archivo: &str) -> Result<String, String> {
    fs::read_to_string(raiz.join(archivo)).map_err(|e| format!("no se pudo leer {archivo}: {e}"))
}

/// Convierte el texto de un TOML en lo que pide `T`. Si no se puede, dice en qué línea.
pub fn leer_toml<T: DeserializeOwned>(archivo: &str, texto: &str) -> Result<T, String> {
    toml::from_str(texto).map_err(|error| {
        let (linea, mensaje) = traducir_error(error.message(), error.span(), texto);
        match linea {
            Some((numero, contenido)) => {
                format!("{archivo}, línea {numero} («{contenido}»): {mensaje}")
            }
            None => format!("{archivo}: {mensaje}"),
        }
    })
}

/// Falla si hay algún problema, con todos a la vez: así se arreglan de una pasada.
pub fn sin_problemas(archivo: &str, problemas: &[String]) -> Result<(), String> {
    match problemas {
        [] => Ok(()),
        [uno] => Err(format!("en {archivo}, {uno}")),
        varios => Err(format!(
            "{} problemas en {archivo}:\n- {}",
            varios.len(),
            varios.join("\n- ")
        )),
    }
}

/// Escribe los archivos que genera `cargo xtask <orden>`. Con `comprobar` no escribe nada: falla si alguno
/// no es exactamente lo que se escribiría.
pub fn poner_al_dia(
    raiz: &Path,
    orden: &str,
    archivos: &[(&str, String)],
    comprobar: bool,
) -> Result<(), String> {
    if !comprobar {
        for (archivo, texto) in archivos {
            fs::write(raiz.join(archivo), texto)
                .map_err(|e| format!("no se pudo escribir {archivo}: {e}"))?;
            println!("Escrito {archivo}.");
        }
        return Ok(());
    }
    // Si no existe, tampoco está al día.
    let al_dia = |archivo: &str, texto: &str| {
        fs::read_to_string(raiz.join(archivo)).is_ok_and(|actual| mismo_texto(&actual, texto))
    };
    let viejos: Vec<&str> = archivos
        .iter()
        .filter(|(archivo, texto)| !al_dia(archivo, texto))
        .map(|(archivo, _)| *archivo)
        .collect();
    if !viejos.is_empty() {
        return Err(format!(
            "no está al día: {}. Ejecuta `cargo xtask {orden}` y guarda el resultado",
            viejos.join(", ")
        ));
    }
    for (archivo, _) in archivos {
        println!("{archivo} está al día.");
    }
    Ok(())
}
