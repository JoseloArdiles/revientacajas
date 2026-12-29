//! Las recetas de `arte/recetas/`: qué se renderiza. Aquí se lee solo lo que hace falta para lanzar los
//! guiones y saber si está todo; lo demás (cámaras, luces, colores) lo leen ellos.
//!
//! **Rust que se ve aquí:** el nombre no está dentro del TOML. [`Receta::leer`] lo pone después,
//! con una receta nueva que toma lo demás de la leída: `..receta` (parada 7).

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::RECETAS;
use crate::generado::{leer_texto, leer_toml};
use crate::huella::archivos_de;

/// De qué archivo de Blender sale y qué imágenes da.
#[derive(Debug, Clone, Deserialize)]
pub struct Receta {
    /// El de su archivo, sin `.toml`.
    #[serde(skip)]
    pub nombre: String,
    /// Las rutas son desde `arte/`.
    pub blend: String,
    /// La versión de Blender: otra puede cambiar el aspecto.
    pub blender: String,
    pub maestros: String,
    pub salida: Vec<Salida>,
}

/// Una imagen o una animación, una vez por cada modo.
#[derive(Debug, Clone, Deserialize)]
pub struct Salida {
    pub nombre: String,
    pub modos: Vec<String>,
    #[serde(default)]
    pub anclajes: Vec<String>,
    /// Solo en las animaciones.
    pub secuencia: Option<Secuencia>,
}

/// Lo que hace que una salida sea una animación.
#[derive(Debug, Clone, Deserialize)]
pub struct Secuencia {
    pub fotogramas: u32,
}

impl Receta {
    pub fn leer(raiz: &Path, nombre: &str) -> Result<Receta, String> {
        let archivo = archivo(nombre);
        let receta: Receta = leer_toml(&archivo, &leer_texto(raiz, &archivo)?)?;
        Ok(Receta {
            nombre: nombre.into(),
            ..receta
        })
    }

    /// Desde la raíz del repositorio.
    pub fn archivo(&self) -> String {
        archivo(&self.nombre)
    }

    /// Donde Blender deja los PNG de los que salen las imágenes de la web.
    pub fn carpeta_de_maestros(&self, raiz: &Path) -> PathBuf {
        raiz.join("arte").join(&self.maestros)
    }

    /// Los archivos que deja un render entero, con los nombres que les pone `render_lote.py`.
    pub fn maestros(&self) -> Vec<String> {
        let mut nombres = Vec::new();
        for salida in &self.salida {
            for modo in &salida.modos {
                let base = format!("{}_{modo}_2x", salida.nombre);
                match &salida.secuencia {
                    None => nombres.push(format!("{base}.png")),
                    Some(secuencia) => nombres.extend(
                        (1..=secuencia.fotogramas).map(|numero| format!("{base}_{numero:02}.png")),
                    ),
                }
            }
        }
        if self.salida.iter().any(|s| !s.anclajes.is_empty()) {
            nombres.push("anclajes.json".into());
        }
        nombres
    }

    /// Los maestros que tendrían que estar y no están.
    pub fn maestros_que_faltan(&self, raiz: &Path) -> Vec<String> {
        let carpeta = self.carpeta_de_maestros(raiz);
        let mut nombres = self.maestros();
        nombres.retain(|nombre| !carpeta.join(nombre).is_file());
        nombres
    }
}

fn archivo(nombre: &str) -> String {
    format!("{RECETAS}/{nombre}.toml")
}

/// La receta que se pide, por su nombre o por su archivo; si no se pide ninguna, todas.
pub fn elegir(raiz: &Path, pedida: Option<&str>) -> Result<Vec<Receta>, String> {
    let sin_extension = |ruta: &Path| Some(ruta.file_stem()?.to_string_lossy().into_owned());
    let mut nombres: Vec<String> = archivos_de(&raiz.join(RECETAS))?
        .iter()
        .filter(|ruta| ruta.extension().is_some_and(|e| e == "toml"))
        .filter_map(|ruta| sin_extension(ruta))
        .collect();
    if let Some(pedida) = pedida {
        let buscada = sin_extension(Path::new(pedida)).unwrap_or_default();
        if !nombres.contains(&buscada) {
            return Err(format!(
                "no hay ninguna receta «{pedida}» en {RECETAS}/. Las que hay: {}",
                nombres.join(", ")
            ));
        }
        nombres = vec![buscada];
    }
    nombres.iter().map(|n| Receta::leer(raiz, n)).collect()
}
