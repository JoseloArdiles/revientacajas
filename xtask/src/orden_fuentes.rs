//! La orden `cargo xtask fuentes`: el peso de las fuentes `woff2` frente a su presupuesto (plan
//! 6.12.1, spike S11).
//!
//! - Archivo y Besley se cargan al abrir: **90 KB** como mucho entre las dos.
//! - Recursive llega con el primer código: **40 KB** como mucho.
//!
//! El `woff2` ya va comprimido (con brotli por dentro), así que se mide el archivo tal cual. Falla
//! si un grupo se pasa, si falta un archivo, si alguno no es `woff2` de verdad o si en
//! `app/static/fuentes/` aparece un `woff2` que no está en ningún grupo: una fuente nueva tiene que
//! decir cuándo se carga y con qué presupuesto. Imprime la tabla en Markdown (en la CI va al
//! resumen del trabajo). Los archivos los genera `herramientas/fuentes/generar.py`.

use std::fs;
use std::path::Path;

/// Dónde están las fuentes, relativo a la raíz del repositorio.
pub const CARPETA: &str = "app/static/fuentes";

/// Un grupo de fuentes que se cargan a la vez, con su presupuesto en bytes.
pub struct Grupo {
    pub nombre: &'static str,
    pub cuando: &'static str,
    pub archivos: &'static [&'static str],
    pub presupuesto: u64,
}

pub const GRUPOS: &[Grupo] = &[
    Grupo {
        nombre: "Archivo y Besley",
        cuando: "al abrir",
        archivos: &["archivo.woff2", "besley.woff2"],
        presupuesto: 90 * 1024,
    },
    Grupo {
        nombre: "Recursive",
        cuando: "al mostrar el primer código",
        archivos: &["recursive-codigo.woff2"],
        presupuesto: 40 * 1024,
    },
];

pub fn ejecutar(argumentos: &[String], raiz: &Path) -> Result<(), String> {
    if let Some(otro) = argumentos.first() {
        return Err(format!("argumento desconocido: {otro}"));
    }
    let carpeta = raiz.join(CARPETA);
    let mut errores = Vec::new();

    println!("| Fuentes | Cuándo | Archivo | Peso | Presupuesto del grupo |");
    println!("|---|---|---|---|---|");
    for grupo in GRUPOS {
        let mut total = 0;
        for archivo in grupo.archivos {
            let ruta = carpeta.join(archivo);
            let datos = match fs::read(&ruta) {
                Ok(datos) => datos,
                Err(e) => {
                    errores.push(format!("no se pudo leer {CARPETA}/{archivo}: {e}"));
                    continue;
                }
            };
            if !datos.starts_with(b"wOF2") {
                errores.push(format!("{CARPETA}/{archivo} no es un woff2"));
            }
            let bytes = datos.len() as u64;
            total += bytes;
            println!(
                "| {} | {} | `{archivo}` | {} bytes ({}) | |",
                grupo.nombre,
                grupo.cuando,
                bytes,
                kb(bytes)
            );
        }
        let dentro = total <= grupo.presupuesto;
        println!(
            "| **{}** | {} | **total** | **{} bytes ({})** | {} ({}) |",
            grupo.nombre,
            grupo.cuando,
            total,
            kb(total),
            kb(grupo.presupuesto),
            if dentro { "dentro" } else { "SUPERADO" }
        );
        if !dentro {
            errores.push(format!(
                "{} pesa {} y su presupuesto es {}",
                grupo.nombre,
                kb(total),
                kb(grupo.presupuesto)
            ));
        }
    }

    // Ningún woff2 sin grupo.
    let leidos =
        fs::read_dir(&carpeta).map_err(|e| format!("no se pudo leer la carpeta {CARPETA}: {e}"))?;
    for entrada in leidos.flatten() {
        let nombre = entrada.file_name().to_string_lossy().into_owned();
        let conocido = GRUPOS.iter().any(|g| g.archivos.contains(&nombre.as_str()));
        if nombre.ends_with(".woff2") && !conocido {
            errores.push(format!(
                "{CARPETA}/{nombre} no está en ningún grupo de xtask/src/orden_fuentes.rs"
            ));
        }
    }

    if errores.is_empty() {
        Ok(())
    } else {
        Err(errores.join("; "))
    }
}

fn kb(bytes: u64) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}
