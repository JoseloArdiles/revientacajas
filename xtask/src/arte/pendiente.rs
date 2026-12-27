//! Qué hay que volver a hacer y por qué: se compara la huella de todo lo que entra ahora con la de la
//! última vez, que se guarda junto a los maestros.
//!
//! **Rust que se ve aquí:** en `cambios`, una guarda (`Some(suya) if suya == huella`) separa lo que
//! sigue igual de lo que ha cambiado, y `filter_map` deja fuera lo primero (paradas 8 y 15).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::receta::Receta;
use super::{GUIONES, WEB, comprobar};
use crate::huella::{archivos_de, de_archivo};

const VERSION: &str = "la versión de Blender";

/// Todo lo que influye en un resultado: cada archivo con su huella, y Blender con su versión.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Entradas(BTreeMap<String, String>);

impl Entradas {
    /// Las rutas, desde la raíz del repositorio.
    fn de_archivos(raiz: &Path, rutas: Vec<PathBuf>) -> Result<Entradas, String> {
        let mut entradas = BTreeMap::new();
        for ruta in rutas {
            let nombre = ruta.strip_prefix(raiz).unwrap_or(&ruta);
            let nombre = nombre.display().to_string().replace('\\', "/");
            entradas.insert(nombre, de_archivo(&ruta)?);
        }
        Ok(Entradas(entradas))
    }

    /// Las de la última vez. Si no están o no se entienden, es como si no se hubiera hecho nunca.
    fn leer(archivo: &Path) -> Option<Entradas> {
        serde_json::from_slice(&fs::read(archivo).ok()?).ok()
    }

    /// En qué se diferencian de las de antes, en frases.
    fn cambios(&self, antes: &Entradas) -> Vec<String> {
        let ahora = self
            .0
            .iter()
            .filter_map(|(que, huella)| match antes.0.get(que) {
                Some(suya) if suya == huella => None,
                Some(_) => Some(format!("ha cambiado {que}")),
                None => Some(format!("es nuevo {que}")),
            });
        let quitadas = antes.0.keys().filter(|que| !self.0.contains_key(*que));
        ahora
            .chain(quitadas.map(|que| format!("ya no está {que}")))
            .collect()
    }
}

/// Un paso (un render o una conversión) de una receta.
#[derive(Debug)]
pub struct Pendiente {
    /// Por qué hay que hacerlo. Si está vacío, no hace falta.
    pub motivos: Vec<String>,
    entradas: Entradas,
    /// Dónde se apunta de qué salió.
    archivo: PathBuf,
}

impl Pendiente {
    fn comparar(entradas: Entradas, archivo: PathBuf, antes: Option<Entradas>) -> Pendiente {
        let motivos = match antes {
            Some(antes) => entradas.cambios(&antes),
            None => vec!["no consta que se haya hecho en este equipo".into()],
        };
        Pendiente {
            motivos,
            entradas,
            archivo,
        }
    }

    /// Antes de empezar: si se queda a medias, lo de la última vez ya no vale.
    pub fn olvidar(&self) -> Result<(), String> {
        match fs::remove_file(&self.archivo) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("no se pudo borrar {}: {e}", self.archivo.display()))
            }
            _ => Ok(()),
        }
    }

    /// Al terminar bien. Se guarda lo que había **antes** de empezar: si algo cambia mientras Blender
    /// trabaja, la próxima vez se nota.
    pub fn recordar(&self) -> Result<(), String> {
        let texto = serde_json::to_string_pretty(&self.entradas).map_err(|e| e.to_string())?;
        fs::write(&self.archivo, texto + "\n")
            .map_err(|e| format!("no se pudo escribir {}: {e}", self.archivo.display()))
    }
}

/// El render: `.blend`, receta, guiones y Blender. `version` es `None` si no se ha encontrado Blender: se
/// compara todo lo demás.
pub fn render(raiz: &Path, receta: &Receta, version: Option<&str>) -> Result<Pendiente, String> {
    let mut rutas = vec![
        raiz.join("arte").join(&receta.blend),
        raiz.join(receta.archivo()),
        raiz.join(GUIONES).join("render_lote.py"),
    ];
    // Los materiales y las luces no están en el `.blend` de la caja: los enlaza de la biblioteca.
    rutas.extend(con_extension(
        &raiz.join("arte/blender/biblioteca"),
        "blend",
    )?);
    rutas.extend(con_extension(&raiz.join(GUIONES).join("herrumbre"), "py")?);
    let mut entradas = Entradas::de_archivos(raiz, rutas)?;

    let archivo = receta.carpeta_de_maestros(raiz).join("huella-render.json");
    let antes = Entradas::leer(&archivo);
    let la_de_antes = antes.as_ref().and_then(|a| a.0.get(VERSION));
    if let Some(version) = version.or(la_de_antes.map(String::as_str)) {
        entradas.0.insert(VERSION.into(), version.into());
    }
    let mut pendiente = Pendiente::comparar(entradas, archivo, antes);
    pendiente.motivos.extend(faltan(raiz, receta));
    Ok(pendiente)
}

/// La conversión a la web: maestros, receta y guiones. La versión de Pillow no cuenta: lo que viene de un
/// maestro sin cambios no se vuelve a escribir.
pub fn conversion(raiz: &Path, receta: &Receta) -> Result<Pendiente, String> {
    let carpeta = receta.carpeta_de_maestros(raiz);
    // `convertir.py` borra lo que hay en la web antes de mirar si tiene con qué rehacerlo.
    if let Some(que) = faltan(raiz, receta) {
        return Err(format!(
            "no se puede convertir {}: {que}. Ejecuta antes `cargo xtask arte render {}`",
            receta.nombre, receta.nombre
        ));
    }
    let mut rutas: Vec<PathBuf> = receta.maestros().iter().map(|m| carpeta.join(m)).collect();
    rutas.push(raiz.join(receta.archivo()));
    rutas.extend(["convertir.py", "medir_color.py"].map(|g| raiz.join(GUIONES).join(g)));
    let archivo = carpeta.join("huella-conversion.json");
    let antes = Entradas::leer(&archivo);
    let mut pendiente = Pendiente::comparar(Entradas::de_archivos(raiz, rutas)?, archivo, antes);
    // Que lo que entra no cambie no basta: puede faltar algo de lo que salió.
    if !raiz.join(WEB).join(&receta.nombre).is_dir() {
        pendiente
            .motivos
            .push(format!("no está {WEB}/{}", receta.nombre));
    } else if let Some(error) = comprobar::carpeta(raiz, &receta.nombre)?.errores.first() {
        pendiente
            .motivos
            .push(format!("lo que hay en la web no está bien: {error}"));
    }
    Ok(pendiente)
}

fn faltan(raiz: &Path, receta: &Receta) -> Option<String> {
    let faltan = receta.maestros_que_faltan(raiz);
    let primero = faltan.first()?;
    Some(format!(
        "faltan {} de los {} maestros de arte/{} (el primero, {primero})",
        faltan.len(),
        receta.maestros().len(),
        receta.maestros
    ))
}

fn con_extension(carpeta: &Path, extension: &str) -> Result<Vec<PathBuf>, String> {
    let mut rutas = archivos_de(carpeta)?;
    rutas.retain(|ruta| ruta.extension().is_some_and(|e| e == extension));
    Ok(rutas)
}
