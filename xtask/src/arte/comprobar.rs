//! `cargo xtask arte comprobar`: lo que hay en `app/static/arte/` está entero y bien nombrado. No usa
//! Blender ni Python, así que vale en la CI.
//!
//! De cada receta mira que los nombres siguen la forma de 5.10.10, que su huella es la del contenido (si
//! no, el navegador guardaría un año una imagen vieja), que cada AVIF tiene su WebP y que el manifiesto,
//! de donde la interfaz saca los nombres, nombra lo que hay: ni más ni menos.
//!
//! Lo que pesa cada cosa lo mira `cargo xtask presupuesto`, y de quién es, `cargo xtask creditos`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Deserialize;

use super::imagen::{CIFRAS_DE_LA_HUELLA, Imagen};
use super::{RECETAS, WEB};
use crate::huella;

/// Lo que escribe `convertir.py` y lee `app/src/lib/caja/apertura.ts`. Aquí, solo lo que se comprueba.
const MANIFIESTO: &str = "manifiesto.json";

#[derive(Debug, Deserialize)]
struct Manifiesto {
    receta: String,
    recursos: BTreeMap<String, Recurso>,
}

#[derive(Debug, Deserialize)]
struct Recurso {
    tam_2x: [u32; 2],
    tam_1x: [u32; 2],
    /// Solo en las animaciones.
    fotogramas: Option<usize>,
    /// Por modo, por escala y por formato.
    modos: BTreeMap<String, BTreeMap<String, BTreeMap<String, Archivos>>>,
}

#[derive(Debug, Deserialize)]
struct Archivos {
    archivos: Vec<String>,
    /// Lo que pesan juntos.
    bytes: u64,
}

/// Cuántas imágenes se han mirado y todo lo que está mal: no se para en el primer fallo.
#[derive(Debug, Default)]
pub struct Revision {
    pub imagenes: usize,
    pub errores: Vec<String>,
}

/// Todas las carpetas de `app/static/arte/`.
pub fn todo(raiz: &Path) -> Result<Revision, String> {
    let mut revision = Revision::default();
    let mut carpetas = Vec::new();
    for (nombre, es_carpeta) in dentro_de(&raiz.join(WEB))? {
        match es_carpeta {
            true => carpetas.push(nombre),
            false => revision.errores.push(format!(
                "{WEB}/{nombre} está suelto: cada receta tiene su carpeta"
            )),
        }
    }
    for nombre in carpetas {
        let suya = carpeta(raiz, &nombre)?;
        revision.imagenes += suya.imagenes;
        revision.errores.extend(suya.errores);
    }
    Ok(revision)
}

/// La carpeta de una receta.
pub fn carpeta(raiz: &Path, receta: &str) -> Result<Revision, String> {
    let carpeta = raiz.join(WEB).join(receta);
    let mut errores = Vec::new();
    // Las imágenes con lo que pesan, y los formatos que tiene cada una.
    let mut pesos: BTreeMap<String, u64> = BTreeMap::new();
    let mut formatos: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut con_manifiesto = false;
    for (nombre, es_carpeta) in dentro_de(&carpeta)? {
        if nombre == MANIFIESTO {
            con_manifiesto = true;
            continue;
        }
        // Los dibujos van por otro camino, que se comprobará con `cargo xtask arte svg` (5.11).
        if !es_carpeta && nombre.ends_with(".svg") {
            continue;
        }
        let imagen = Imagen::leer(&nombre)
            .filter(|i| !es_carpeta && ["avif", "webp"].contains(&i.extension));
        let Some(imagen) = imagen else {
            errores.push(format!(
                "{nombre} no es una imagen AVIF o WebP con un nombre de la forma \
                 `comun_caja-apertura_noche_2x_07.3f9a2c1d.avif` (5.10.10)"
            ));
            continue;
        };
        let datos = fs::read(carpeta.join(&nombre))
            .map_err(|e| format!("no se pudo leer {nombre}: {e}"))?;
        let suya = huella::de_datos(&datos);
        let suya = &suya[..CIFRAS_DE_LA_HUELLA];
        if suya != imagen.huella {
            errores.push(format!(
                "{nombre} ha cambiado sin cambiar de nombre: su huella es {suya}"
            ));
        }
        let sin_huella = nombre.split('.').next().unwrap_or_default();
        formatos
            .entry(sin_huella.into())
            .or_default()
            .insert(imagen.extension.into());
        pesos.insert(nombre, datos.len() as u64);
    }
    for (imagen, suyos) in formatos.iter().filter(|(_, f)| f.len() == 1) {
        let falta = if suyos.contains("avif") {
            "WebP"
        } else {
            "AVIF"
        };
        errores.push(format!("a {imagen} le falta su {falta}"));
    }
    match con_manifiesto {
        true => {
            let texto = fs::read_to_string(carpeta.join(MANIFIESTO))
                .map_err(|e| format!("no se pudo leer {MANIFIESTO}: {e}"))?;
            match serde_json::from_str(&texto) {
                Ok(manifiesto) => revisar(raiz, receta, &manifiesto, &pesos, &mut errores),
                Err(error) => errores.push(format!("{MANIFIESTO} no se entiende: {error}")),
            }
        }
        false => errores.push(format!("falta {MANIFIESTO}: sin él, la app no ve nada")),
    }
    Ok(Revision {
        imagenes: pesos.len(),
        errores: errores
            .into_iter()
            .map(|e| format!("en {receta}/, {e}"))
            .collect(),
    })
}

/// El manifiesto frente a las imágenes que hay de verdad.
fn revisar(
    raiz: &Path,
    receta: &str,
    manifiesto: &Manifiesto,
    pesos: &BTreeMap<String, u64>,
    errores: &mut Vec<String>,
) {
    let la_suya = format!("{RECETAS}/{receta}.toml");
    if manifiesto.receta != la_suya {
        errores.push(format!(
            "el manifiesto dice que sale de {}, y por su carpeta sale de {la_suya}",
            manifiesto.receta
        ));
    } else if !raiz.join(&la_suya).is_file() {
        errores.push(format!("el manifiesto sale de {la_suya}, que no existe"));
    }
    let mut nombradas = BTreeSet::new();
    for (nombre, recurso) in &manifiesto.recursos {
        let [ancho, alto] = recurso.tam_2x;
        if ancho == 0 || alto == 0 || recurso.tam_1x != [ancho / 2, alto / 2] {
            errores.push(format!(
                "las medidas de {nombre} no cuadran: a 1x tienen que ser la mitad que a 2x"
            ));
        }
        for (modo, escalas) in &recurso.modos {
            for (escala, por_formato) in escalas {
                for (formato, suyos) in por_formato {
                    let base = format!("{nombre}_{modo}_{escala}");
                    revisar_lista(&base, formato, recurso.fotogramas, suyos, pesos, errores);
                    nombradas.extend(suyos.archivos.iter().map(String::as_str));
                }
            }
        }
    }
    for sobra in pesos.keys().filter(|n| !nombradas.contains(n.as_str())) {
        errores.push(format!(
            "{sobra} no está en el manifiesto: se publica y no la usa nadie"
        ));
    }
}

/// Una imagen, o los fotogramas de una animación, en un modo, una escala y un formato.
fn revisar_lista(
    base: &str,
    formato: &str,
    fotogramas: Option<usize>,
    lista: &Archivos,
    pesos: &BTreeMap<String, u64>,
    errores: &mut Vec<String>,
) {
    let (hay, tocan) = (lista.archivos.len(), fotogramas.unwrap_or(1));
    if hay != tocan {
        errores.push(format!(
            "de {base} en {formato} el manifiesto nombra {hay} y tendrían que ser {tocan}"
        ));
    }
    for (i, archivo) in lista.archivos.iter().enumerate() {
        // En orden: el fotograma 07 no puede ir antes que el 06.
        let principio = match fotogramas {
            Some(_) => format!("{base}_{:02}.", i + 1),
            None => format!("{base}."),
        };
        if !archivo.starts_with(&principio) || !archivo.ends_with(&format!(".{formato}")) {
            errores.push(format!(
                "el manifiesto nombra {archivo} donde va {principio}*.{formato}"
            ));
        }
        if !pesos.contains_key(archivo) {
            errores.push(format!("el manifiesto nombra {archivo}, que no está"));
        }
    }
    // Si falta alguna, ya se ha dicho.
    let pesan: Option<u64> = lista.archivos.iter().map(|a| pesos.get(a)).sum();
    if pesan.is_some_and(|p| p != lista.bytes) {
        errores.push(format!(
            "{base} en {formato} no pesa los {} bytes que dice el manifiesto",
            lista.bytes
        ));
    }
}

/// Lo que hay en una carpeta, en orden, y si es otra carpeta.
fn dentro_de(carpeta: &Path) -> Result<BTreeMap<String, bool>, String> {
    let leer = || {
        fs::read_dir(carpeta)?
            .map(|entrada| {
                let entrada = entrada?;
                let nombre = entrada.file_name().to_string_lossy().into_owned();
                Ok((nombre, entrada.file_type()?.is_dir()))
            })
            .collect::<std::io::Result<_>>()
    };
    leer().map_err(|e| format!("no se pudo leer {}: {e}", carpeta.display()))
}
