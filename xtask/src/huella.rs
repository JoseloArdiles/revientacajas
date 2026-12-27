//! Huellas de archivos: con ellas se sabe si algo ha cambiado desde la última vez.
//!
//! Una huella es un SHA-256: 64 cifras que resumen un contenido de cualquier largo, y que en la práctica
//! nunca salen iguales para dos contenidos distintos.
//!
//! **Rust que se ve aquí:** [`archivos_de`] se llama a sí misma con lo que hay en cada carpeta, y
//! el `?` corta la cadena entera al primer fallo (parada 11). [`en_hexadecimal`] junta en un
//! `String` lo que da un iterador (parada 15).

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// La de unos datos que ya están en memoria.
pub fn de_datos(datos: &[u8]) -> String {
    en_hexadecimal(&Sha256::digest(datos))
}

/// La de un archivo. En los de texto no cuentan los finales de línea: Git puede cambiarlos de un equipo a
/// otro.
pub fn de_archivo(ruta: &Path) -> Result<String, String> {
    let datos = fs::read(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    let es_texto = ruta.extension().is_some_and(|e| e == "py" || e == "toml");
    Ok(match es_texto {
        true => de_datos(
            String::from_utf8_lossy(&datos)
                .replace("\r\n", "\n")
                .as_bytes(),
        ),
        false => de_datos(&datos),
    })
}

/// Dos cifras por byte.
pub fn en_hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Un archivo, o todos los de una carpeta, siempre en el mismo orden.
pub fn archivos_de(ruta: &Path) -> Result<Vec<PathBuf>, String> {
    if ruta.is_file() {
        return Ok(vec![ruta.to_path_buf()]);
    }
    let carpeta =
        fs::read_dir(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    let mut dentro: Vec<PathBuf> = carpeta.flatten().map(|a| a.path()).collect();
    dentro.sort();
    let mut todos = Vec::new();
    for uno in dentro {
        todos.extend(archivos_de(&uno)?);
    }
    Ok(todos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn en_un_texto_no_cuentan_los_finales_de_linea() {
        let carpeta = tempfile::tempdir().unwrap();
        let huella = |nombre: &str, datos: &[u8]| {
            let ruta = carpeta.path().join(nombre);
            fs::write(&ruta, datos).unwrap();
            de_archivo(&ruta).unwrap()
        };
        assert_eq!(huella("a.py", b"x = 1\r\n"), huella("b.py", b"x = 1\n"));
        assert_ne!(huella("a.py", b"x = 1\n"), huella("b.py", b"x = 2\n"));
        // En una imagen, cada byte cuenta.
        assert_ne!(huella("a.png", b"1\r\n"), huella("b.png", b"1\n"));
        // La de «abc» es la del ejemplo de la norma (FIPS 180-4).
        assert!(huella("c.png", b"abc").starts_with("ba7816bf8f01cfea"));
    }
}
