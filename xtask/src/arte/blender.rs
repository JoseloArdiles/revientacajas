//! Encontrar Blender, y que sea el de la receta: otra versión puede cambiar el aspecto (riesgo AR5).
//!
//! **Rust que se ve aquí:** [`elegir`] recibe un *closure* que pregunta la versión. En las pruebas
//! se le pasa otro que contesta lo que haga falta, y así no hay que tener Blender
//! (paradas 14 y 15).

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Dónde se instala en Windows.
pub const PROGRAMAS: &str = r"C:\Program Files\Blender Foundation";

/// Un Blender que vale, con la versión que dice tener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blender {
    pub ruta: PathBuf,
    pub version: String,
}

/// Dónde mirar, en orden. Lo que diga la variable `BLENDER` manda: si está puesta, no se busca más.
/// `carpeta` es [`PROGRAMAS`], salvo en las pruebas.
pub fn candidatos(
    variable: Option<&OsStr>,
    path: Option<&OsStr>,
    carpeta: &Path,
    pedida: &str,
) -> Vec<PathBuf> {
    if let Some(ruta) = variable.filter(|v| !v.is_empty()) {
        return vec![PathBuf::from(ruta)];
    }
    // Windows los separa por versión sin la última cifra: «Blender 5.2» es la 5.2.3.
    let serie: Vec<&str> = pedida.split('.').take(2).collect();
    let instalado = carpeta
        .join(format!("Blender {}", serie.join(".")))
        .join("blender.exe");
    let ejecutable = format!("blender{}", env::consts::EXE_SUFFIX);
    path.map(|p| env::split_paths(p).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|carpeta| carpeta.join(&ejecutable))
        .chain([instalado])
        .filter(|ruta| ruta.is_file())
        .collect()
}

/// El primero que sea de la versión pedida. `preguntar` devuelve lo que dice `blender --version`.
pub fn elegir(
    candidatos: &[PathBuf],
    pedida: &str,
    preguntar: impl Fn(&Path) -> Result<String, String>,
) -> Result<Blender, String> {
    let mut otros = Vec::new();
    for ruta in candidatos {
        let que_es = match preguntar(ruta) {
            Ok(texto) => match leer_version(&texto) {
                Some(version) if es_la_pedida(pedida, version) => {
                    return Ok(Blender {
                        ruta: ruta.clone(),
                        version: version.into(),
                    });
                }
                Some(version) => format!("es la {version}"),
                None => "no dice su versión".into(),
            },
            Err(error) => error,
        };
        otros.push(format!("\n- {}: {que_es}", ruta.display()));
    }
    let encontrado = match otros.is_empty() {
        true => "no encuentro ninguno".to_string(),
        false => format!("no vale ninguno de los que hay:{}", otros.concat()),
    };
    Err(format!(
        "hace falta Blender {pedida}, el de la receta, y {encontrado}\nSi está en otro sitio, pon la ruta de su ejecutable en la variable BLENDER"
    ))
}

/// La primera línea de `blender --version` es «Blender 5.2.3 LTS».
fn leer_version(texto: &str) -> Option<&str> {
    let linea = texto.lines().find_map(|l| l.strip_prefix("Blender "))?;
    linea.split_whitespace().next()
}

/// Una receta puede fijar solo la serie: «5.2» admite la 5.2.3, pero no la 5.20.
fn es_la_pedida(pedida: &str, version: &str) -> bool {
    let resto = version.strip_prefix(pedida);
    resto.is_some_and(|r| r.is_empty() || r.starts_with('.'))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::fs;

    #[test]
    fn la_version_sale_de_la_primera_linea() {
        let texto = "Blender 5.2.3 LTS\n\tbuild date: 2026-10-22\n";
        assert_eq!(leer_version(texto), Some("5.2.3"));
        assert_eq!(leer_version("Python 3.15.1"), None);
        assert!(es_la_pedida("5.2.3", "5.2.3") && es_la_pedida("5.2", "5.2.3"));
        assert!(!es_la_pedida("5.2.3", "5.2.30") && !es_la_pedida("5.2", "5.20.1"));
        assert!(!es_la_pedida("5.2.3", "5.2"));
    }

    #[test]
    fn primero_la_variable_luego_el_path_y_luego_los_programas() {
        let carpeta = tempfile::tempdir().unwrap();
        let del_path = carpeta.path().join("bin");
        let programas = carpeta.path().join("programas");
        let en_path = del_path.join(format!("blender{}", env::consts::EXE_SUFFIX));
        let instalado = programas.join("Blender 5.2").join("blender.exe");
        for ruta in [&en_path, &instalado] {
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, "").unwrap();
        }
        let path = env::join_paths([carpeta.path().join("no-existe"), del_path]).unwrap();
        let buscar = |variable: Option<&str>, pedida| {
            candidatos(variable.map(OsStr::new), Some(&path), &programas, pedida)
        };
        assert_eq!(
            buscar(Some("D:/blender"), "5.2.3"),
            [PathBuf::from("D:/blender")]
        );
        assert_eq!(buscar(None, "5.2.3"), [en_path.clone(), instalado.clone()]);
        // Una variable vacía es como no ponerla.
        assert_eq!(buscar(Some(""), "5.2.3"), [en_path.clone(), instalado]);
        assert_eq!(buscar(None, "5.3.0"), [en_path]);
    }

    #[test]
    fn se_elige_el_de_la_version_de_la_receta() {
        let [nuevo, bueno] = ["nuevo", "bueno"].map(PathBuf::from);
        let preguntar = |ruta: &Path| match ruta.to_str() {
            Some("nuevo") => Ok("Blender 5.3.0".to_string()),
            _ => Ok("Blender 5.2.3 LTS".to_string()),
        };
        let elegido = elegir(&[nuevo.clone(), bueno.clone()], "5.2.3", preguntar).unwrap();
        assert_eq!((elegido.ruta, &*elegido.version), (bueno, "5.2.3"));
        let error = elegir(&[nuevo], "5.2.3", preguntar).unwrap_err();
        assert!(error.contains("- nuevo: es la 5.3.0"), "{error}");
        let error = elegir(&[], "5.2.3", preguntar).unwrap_err();
        assert!(error.contains("no encuentro ninguno"), "{error}");
    }
}
