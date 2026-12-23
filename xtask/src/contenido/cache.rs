//! Lo que ya se comprobó con `rustc` y no ha cambiado (plan 6.8.7).
//!
//! Compilar todos los programas de los retos tarda minutos, y de una vez a otra casi ninguno cambia.
//! Por eso cada resultado se guarda en `target/contenido-cache/` con un nombre que sale de **todo lo que
//! influye en él**: el programa, su entrada, la versión de `rustc` y el propio código que lo compila.
//! Si algo de eso cambia, cambia el nombre, no se encuentra y se vuelve a compilar.
//!
//! El nombre es un SHA-256: 64 cifras que resumen un texto de cualquier largo, y que en la práctica
//! nunca salen iguales para dos textos distintos.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

/// Dónde se guarda, desde la raíz del repositorio.
pub const CARPETA: &str = "target/contenido-cache";

/// El código que compila y juzga: si cambia, lo guardado ya no vale.
const LO_QUE_COMPILA: [&str; 4] = [
    "crates/taller/src",
    "crates/taller/Cargo.toml",
    "xtask/src/contenido/ejecucion.rs",
    "xtask/src/contenido/verificar_taller.rs",
];

/// La de `Cache::default()` no guarda nada: es la de las pruebas.
#[derive(Debug, Default)]
pub struct Cache {
    carpeta: Option<PathBuf>,
    /// Lo que va delante de todas las claves: la versión de `rustc` y el código que compila.
    base: String,
    /// `--regenerar`: no se lee lo guardado, pero sí se escribe lo nuevo.
    regenerar: bool,
    usadas: Mutex<BTreeSet<String>>,
}

impl Cache {
    pub fn nueva(repo: &Path, rustc: &str, regenerar: bool) -> Result<Cache, String> {
        let mut huella = Sha256::new();
        huella.update(rustc);
        huella.update(std::env::consts::OS);
        for ruta in LO_QUE_COMPILA {
            for archivo in archivos_de(&repo.join(ruta))? {
                let texto = std::fs::read_to_string(&archivo)
                    .map_err(|e| format!("no se pudo leer {}: {e}", archivo.display()))?;
                // Git puede cambiar los finales de línea de un equipo a otro.
                huella.update(texto.replace("\r\n", "\n"));
            }
        }
        Ok(Cache {
            carpeta: Some(repo.join(CARPETA)),
            base: en_hexadecimal(&huella.finalize()),
            regenerar,
            usadas: Mutex::default(),
        })
    }

    /// El resultado guardado para `clave`, si lo hay; si no, lo hace. Solo se guarda si `vale` dice que
    /// sí: un fallo por culpa del equipo no se recuerda.
    pub fn recordar<T: Serialize + DeserializeOwned>(
        &self,
        clave: &impl Serialize,
        vale: impl FnOnce(&T) -> bool,
        hacer: impl FnOnce() -> T,
    ) -> T {
        let Some(carpeta) = &self.carpeta else {
            return hacer();
        };
        let nombre = self.nombre(clave);
        let ruta = carpeta.join(&nombre);
        if !self.regenerar
            && let Some(guardado) = std::fs::read(&ruta)
                .ok()
                .and_then(|datos| serde_json::from_slice(&datos).ok())
        {
            self.usada(nombre);
            return guardado;
        }
        let hecho = hacer();
        // La caché solo ahorra tiempo: si no se puede escribir, se sigue sin ella.
        if vale(&hecho)
            && let Ok(datos) = serde_json::to_vec(&hecho)
            && std::fs::create_dir_all(carpeta).is_ok()
            && std::fs::write(&ruta, datos).is_ok()
        {
            self.usada(nombre);
        }
        hecho
    }

    fn nombre(&self, clave: &impl Serialize) -> String {
        let mut huella = Sha256::new();
        huella.update(&self.base);
        huella.update(serde_json::to_vec(clave).unwrap_or_default());
        en_hexadecimal(&huella.finalize()) + ".json"
    }

    fn usada(&self, nombre: String) {
        self.usadas
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(nombre);
    }

    /// Borra lo que no se ha usado en esta verificación, que tiene que ser la de todo el contenido: así
    /// la carpeta no crece sin fin. Devuelve cuántos resultados borra.
    pub fn podar(&self) -> usize {
        let usadas = self.usadas.lock().unwrap_or_else(PoisonError::into_inner);
        let carpeta = self.carpeta.as_deref().map(std::fs::read_dir);
        let Some(Ok(archivos)) = carpeta else {
            return 0;
        };
        archivos
            .flatten()
            .filter(|a| {
                let nombre = a.file_name().to_string_lossy().into_owned();
                nombre.ends_with(".json") && !usadas.contains(&nombre)
            })
            .filter(|a| std::fs::remove_file(a.path()).is_ok())
            .count()
    }
}

/// Un archivo, o todos los de una carpeta, siempre en el mismo orden.
fn archivos_de(ruta: &Path) -> Result<Vec<PathBuf>, String> {
    if ruta.is_file() {
        return Ok(vec![ruta.to_path_buf()]);
    }
    let carpeta =
        std::fs::read_dir(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    let mut dentro: Vec<PathBuf> = carpeta.flatten().map(|a| a.path()).collect();
    dentro.sort();
    let mut todos = Vec::new();
    for uno in dentro {
        todos.extend(archivos_de(&uno)?);
    }
    Ok(todos)
}

fn en_hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cache_en(carpeta: &Path, base: &str, regenerar: bool) -> Cache {
        Cache {
            carpeta: Some(carpeta.to_path_buf()),
            base: base.into(),
            regenerar,
            usadas: Mutex::default(),
        }
    }

    /// Lo hace si no lo recuerda, y dice si lo ha tenido que hacer.
    fn pedir(cache: &Cache, clave: &str, valor: u32) -> (u32, bool) {
        let mut hecho = false;
        let valor = cache.recordar(
            &clave,
            |v| *v != 0,
            || {
                hecho = true;
                valor
            },
        );
        (valor, hecho)
    }

    #[test]
    fn recuerda_lo_que_no_cambia_y_nada_mas() {
        let carpeta = tempfile::tempdir().unwrap();
        let cache = cache_en(carpeta.path(), "rustc 1", false);
        assert_eq!(pedir(&cache, "a", 7), (7, true));
        // La segunda vez no se hace: sale lo guardado.
        assert_eq!(pedir(&cache, "a", 8), (7, false));
        assert_eq!(pedir(&cache, "b", 9), (9, true));
        // Lo que no vale no se recuerda.
        assert_eq!(pedir(&cache, "c", 0), (0, true));
        assert_eq!(pedir(&cache, "c", 5), (5, true));

        // Con otra versión de rustc no vale nada de lo anterior.
        let otra = cache_en(carpeta.path(), "rustc 2", false);
        assert_eq!(pedir(&otra, "a", 1), (1, true));
        // `--regenerar` lo hace siempre y guarda lo nuevo.
        let regenerada = cache_en(carpeta.path(), "rustc 1", true);
        assert_eq!(pedir(&regenerada, "a", 2), (2, true));
        assert_eq!(pedir(&cache, "a", 3), (2, false));
        // Y la que no tiene carpeta no recuerda.
        assert_eq!(pedir(&Cache::default(), "a", 4), (4, true));
    }

    #[test]
    fn podar_deja_solo_lo_que_se_ha_usado() {
        let carpeta = tempfile::tempdir().unwrap();
        let vieja = cache_en(carpeta.path(), "rustc 1", false);
        pedir(&vieja, "a", 1);
        pedir(&vieja, "b", 1);
        let nueva = cache_en(carpeta.path(), "rustc 1", false);
        pedir(&nueva, "a", 1);
        assert_eq!(nueva.podar(), 1);
        assert_eq!(pedir(&nueva, "a", 2), (1, false));
        assert_eq!(pedir(&nueva, "b", 2), (2, true));
    }
}
