//! «Ver cómo está hecho» (plan 6.5.11): el código de verdad que corrige cada tipo de reto, para enseñarlo
//! después de responder.
//!
//! En el núcleo, cada trozo va entre dos marcas, con los tipos que corrige:
//!
//! ```text
//! // rayos-x: inicio completar_match
//! ...
//! // rayos-x: fin
//! ```
//!
//! `cargo xtask wasm` los junta en `app/src/lib/nucleo/generado/como-esta-hecho.json`. Así lo que se enseña
//! nunca se queda viejo: es el archivo, no una copia.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use nucleo::contenido::TipoReto;
use serde::Serialize;

/// Dónde están las marcas. La interfaz pone delante la dirección del repositorio.
const CARPETA: &str = "crates/nucleo/src/evaluar";
const MARCA: &str = "// rayos-x:";

/// Un trozo de un archivo del núcleo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trozo {
    /// Desde la raíz del repositorio: `crates/nucleo/src/evaluar/brazos.rs`.
    pub archivo: String,
    /// La primera línea y la última, contando desde 1. Las marcas no entran.
    pub desde: usize,
    pub hasta: usize,
    /// Sin el sangrado que tienen en común todas sus líneas.
    pub codigo: String,
}

/// Los trozos de cada tipo de reto, en el orden de los archivos.
pub type Trozos = BTreeMap<String, Vec<Trozo>>;

macro_rules! tipos {
    ($($tipo:ident),* $(,)?) => {
        /// Todos los tipos de reto. Si llega uno nuevo, esto no compila hasta que se añade.
        const TIPOS: &[TipoReto] = {
            const _: fn(&TipoReto) = |t| match t { $(TipoReto::$tipo => {})* };
            &[$(TipoReto::$tipo),*]
        };
    };
}

tipos! {
    OpcionMultiple, PredecirSalida, Compila, RellenarHueco, OrdenarLineas, ArreglarError, ElegirTipo,
    EncontrarBug, CompletarMatch, Traza, LeerFicha, Senalar, EscribirCodigo,
}

/// Sus nombres, como los conoce la interfaz: `completar_match`.
fn nombres() -> Vec<String> {
    let nombre = |tipo| {
        serde_json::to_value(tipo)
            .ok()?
            .as_str()
            .map(str::to_string)
    };
    TIPOS.iter().filter_map(nombre).collect()
}

/// Lee las marcas del núcleo y escribe el JSON en `destino`.
pub fn escribir(repo: &Path, destino: &Path) -> Result<(), String> {
    let trozos = reunir(repo)?;
    let texto = serde_json::to_string(&trozos).map_err(|e| e.to_string())?;
    let archivo = destino.join("como-esta-hecho.json");
    fs::write(&archivo, texto)
        .map_err(|e| format!("no se pudo escribir {}: {e}", archivo.display()))
}

/// Todos los trozos. Falla si alguna marca está mal puesta o si un tipo de reto no tiene ninguna.
pub fn reunir(repo: &Path) -> Result<Trozos, String> {
    let carpeta = repo.join(CARPETA);
    let leer = |e| format!("no se pudo leer {CARPETA}: {e}");
    let mut archivos = Vec::new();
    for entrada in fs::read_dir(&carpeta).map_err(leer)? {
        archivos.push(
            entrada
                .map_err(leer)?
                .file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    // La puerta de entrada, primero: desde ahí se llama a los demás.
    archivos.sort_by_key(|nombre| (nombre != "mod.rs", nombre.clone()));

    let mut trozos = Trozos::new();
    for nombre in archivos.iter().filter(|n| n.ends_with(".rs")) {
        let ruta = format!("{CARPETA}/{nombre}");
        let texto = fs::read_to_string(carpeta.join(nombre)).map_err(leer)?;
        for (tipos, trozo) in del_archivo(&ruta, &texto)? {
            for tipo in tipos {
                trozos.entry(tipo).or_default().push(trozo.clone());
            }
        }
    }
    match nombres().iter().find(|tipo| !trozos.contains_key(*tipo)) {
        Some(tipo) => Err(format!(
            "ningún trozo de {CARPETA} lleva la marca «{MARCA} inicio {tipo}»"
        )),
        None => Ok(trozos),
    }
}

/// Los trozos marcados de un archivo, con los tipos de cada uno.
fn del_archivo(ruta: &str, texto: &str) -> Result<Vec<(Vec<String>, Trozo)>, String> {
    let nombres = nombres();
    let mut lista = Vec::new();
    // Los tipos del trozo que está abierto, y su primera línea.
    let mut abierto: Option<(Vec<String>, usize)> = None;
    let lineas: Vec<&str> = texto.lines().collect();
    for (puesto, linea) in lineas.iter().enumerate() {
        let Some(marca) = linea.trim().strip_prefix(MARCA) else {
            continue;
        };
        let error = |que: &str| Err(format!("{ruta}:{}: {que}", puesto + 1));
        match (marca.trim().split_once(' '), marca.trim(), abierto.take()) {
            (Some(("inicio", tipos)), _, None) => {
                let tipos: Vec<String> = tipos.split(',').map(|t| t.trim().to_string()).collect();
                if let Some(raro) = tipos.iter().find(|t| !nombres.contains(t)) {
                    return error(&format!("no hay ningún tipo de reto que se llame «{raro}»"));
                }
                abierto = Some((tipos, puesto + 1));
            }
            (_, "fin", Some((tipos, desde))) => {
                if desde == puesto {
                    return error("este trozo está vacío");
                }
                let trozo = Trozo {
                    archivo: ruta.to_string(),
                    desde: desde + 1,
                    hasta: puesto,
                    codigo: sin_sangrado(&lineas[desde..puesto]),
                };
                lista.push((tipos, trozo));
            }
            (Some(("inicio", _)), _, Some(_)) => return error("falta cerrar el trozo de antes"),
            (_, "fin", None) => return error("aquí no hay ningún trozo abierto"),
            _ => return error("se esperaba «inicio» con sus tipos, o «fin»"),
        }
    }
    match abierto {
        Some((_, desde)) => Err(format!("{ruta}:{desde}: falta cerrar este trozo")),
        None => Ok(lista),
    }
}

/// Las líneas sin los espacios del principio que tienen todas.
fn sin_sangrado(lineas: &[&str]) -> String {
    let con_algo = lineas.iter().filter(|l| !l.trim().is_empty());
    let comun = con_algo.map(|l| l.len() - l.trim_start().len()).min();
    let comun = comun.unwrap_or(0);
    let quitar = |linea: &&str| linea.get(comun..).unwrap_or("").to_string();
    lineas.iter().map(quitar).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_trozo_sale_sin_sangrado_y_con_sus_lineas() {
        let texto = "\
match x {
    // rayos-x: inicio traza, senalar
    A => {
        b()
    }
    // rayos-x: fin
}";
        let lista = del_archivo("a.rs", texto).unwrap();
        let [(tipos, trozo)] = &lista[..] else {
            panic!("se esperaba un trozo: {lista:?}")
        };
        assert_eq!(tipos, &["traza", "senalar"]);
        assert_eq!((trozo.desde, trozo.hasta), (3, 5));
        assert_eq!(trozo.codigo, "A => {\n    b()\n}");
    }

    #[test]
    fn las_marcas_mal_puestas_se_dicen_con_su_linea() {
        for (texto, dice) in [
            (
                "// rayos-x: inicio traza\nx",
                "a.rs:1: falta cerrar este trozo",
            ),
            (
                "x\n// rayos-x: fin",
                "a.rs:2: aquí no hay ningún trozo abierto",
            ),
            ("// rayos-x: inicio trazo\nx\n// rayos-x: fin", "«trazo»"),
            (
                "// rayos-x: inicio traza\n// rayos-x: fin",
                "a.rs:2: este trozo está vacío",
            ),
            (
                "// rayos-x: inicio traza\nx\n// rayos-x: inicio traza",
                "a.rs:3: falta cerrar el trozo de antes",
            ),
            ("// rayos-x: principio", "a.rs:1: se esperaba «inicio»"),
        ] {
            let error = del_archivo("a.rs", texto).unwrap_err();
            assert!(error.contains(dice), "{texto:?}: {error}");
        }
    }

    #[test]
    fn cada_tipo_de_reto_ensena_su_codigo() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let trozos = reunir(repo).unwrap();
        assert_eq!(trozos.len(), TIPOS.len());
        for (tipo, suyos) in &trozos {
            let lineas: usize = suyos.iter().map(|t| t.codigo.lines().count()).sum();
            assert!((3..=130).contains(&lineas), "{tipo}: {lineas} líneas");
        }
    }
}
