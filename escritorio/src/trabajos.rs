//! # El código que se está escribiendo
//!
//! El código de cada reto y de cada etapa se guarda en `%LOCALAPPDATA%\online.joseardiles.revientacajas\
//! taller\<trabajo>\`, con forma de proyecto de Cargo. Sirve para dos cosas: que nada se pierda al
//! cerrar el juego, y «Abrir en mi editor». Lo que se cambie allí se lee al volver.
//!
//! El repositorio de quien juega no se toca nunca (plan maestro 2.11.2).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use taller::Archivo;
use taller::prefiltro::{MAX_ARCHIVOS, MAX_BYTES_ETAPA};

use crate::partidas::escribir_entero;

/// La carpeta con todos los trabajos.
pub struct Trabajos {
    raiz: PathBuf,
}

/// Con qué se ha abierto el código.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Editor {
    VisualStudioCode,
    /// El que tenga Windows para los archivos `.rs`.
    DelSistema,
}

impl Trabajos {
    pub fn en(raiz: PathBuf) -> Trabajos {
        Trabajos { raiz }
    }

    /// `trabajo` es un reto o una etapa que el juego conoce: quien llama ya lo ha mirado. Aun así, aquí
    /// no pasa nada que no sirva de nombre de carpeta.
    fn carpeta(&self, trabajo: &str) -> Result<PathBuf, String> {
        let bien = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
        let empieza = trabajo.starts_with(|c: char| c.is_ascii_alphanumeric());
        if !empieza || !trabajo.chars().all(bien) || trabajo.contains("..") || trabajo.len() > 40 {
            return Err(format!("«{trabajo}» no es el nombre de ningún trabajo."));
        }
        Ok(self.raiz.join(trabajo))
    }

    /// Lo que hay guardado. `None` si no se ha empezado.
    pub fn leer(&self, trabajo: &str) -> Result<Option<Vec<Archivo>>, String> {
        let carpeta = self.carpeta(trabajo)?.join("src");
        let mal = |e: std::io::Error| format!("No se ha podido leer tu código: {e}");
        let entradas = match fs::read_dir(&carpeta) {
            Ok(entradas) => entradas,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(mal(e)),
        };
        let mut archivos = Vec::new();
        for entrada in entradas {
            let entrada = entrada.map_err(mal)?;
            // Un editor puede dejar aquí sus propios archivos: solo se miran los `.rs`.
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            let archivo = Archivo::new(format!("src/{nombre}"), "");
            if archivo.modulo().is_none() || !entrada.file_type().map_err(mal)?.is_file() {
                continue;
            }
            if entrada.metadata().map_err(mal)?.len() > MAX_BYTES_ETAPA as u64 {
                return Err(format!(
                    "`src/{nombre}` pesa de más: el taller admite hasta {} KB.",
                    MAX_BYTES_ETAPA / 1024
                ));
            }
            let codigo = fs::read_to_string(entrada.path()).map_err(mal)?;
            archivos.push(Archivo::new(archivo.ruta, codigo.replace("\r\n", "\n")));
        }
        // Primero `src/main.rs`, que es el que espera la interfaz; los demás, por orden.
        archivos.sort_by_key(|a| (a.ruta != "src/main.rs", a.ruta.clone()));
        Ok((!archivos.is_empty()).then_some(archivos))
    }

    /// Guarda el código. Los archivos que ya no están se quitan.
    pub fn guardar(
        &self,
        trabajo: &str,
        archivos: &[Archivo],
        biblioteca: Option<&str>,
    ) -> Result<PathBuf, String> {
        let carpeta = self.carpeta(trabajo)?;
        if archivos.is_empty() || archivos.len() > MAX_ARCHIVOS {
            return Err(format!(
                "Se pueden guardar entre 1 y {MAX_ARCHIVOS} archivos."
            ));
        }
        if let Some(malo) = archivos
            .iter()
            .find(|a| a.modulo().is_none() || a.codigo.len() > MAX_BYTES_ETAPA)
        {
            return Err(format!("El archivo «{}» no se puede guardar.", malo.ruta));
        }
        let mal = |e: std::io::Error| format!("No se ha podido guardar tu código: {e}");
        fs::create_dir_all(carpeta.join("src")).map_err(mal)?;
        let manifiesto = carpeta.join("Cargo.toml");
        if !manifiesto.exists() {
            escribir_entero(&manifiesto, &cargo_toml(biblioteca)).map_err(mal)?;
        }
        for archivo in archivos {
            let ruta = carpeta.join(&archivo.ruta);
            // Si no ha cambiado, no se toca: el editor avisaría de que alguien lo ha modificado.
            if fs::read_to_string(&ruta).is_ok_and(|hay| hay == archivo.codigo) {
                continue;
            }
            escribir_entero(&ruta, &archivo.codigo).map_err(mal)?;
        }
        for viejo in self.leer(trabajo)?.unwrap_or_default() {
            if !archivos.iter().any(|a| a.ruta == viejo.ruta) {
                fs::remove_file(carpeta.join(&viejo.ruta)).map_err(mal)?;
            }
        }
        Ok(carpeta)
    }

    /// «Restaurar el original»: olvida lo escrito. Solo quita los `.rs` y el `Cargo.toml` que puso el
    /// juego.
    pub fn olvidar(&self, trabajo: &str) -> Result<(), String> {
        let carpeta = self.carpeta(trabajo)?;
        let mal = |e: std::io::Error| format!("No se ha podido restaurar el original: {e}");
        for archivo in self.leer(trabajo)?.unwrap_or_default() {
            fs::remove_file(carpeta.join(&archivo.ruta)).map_err(mal)?;
        }
        match fs::remove_file(carpeta.join("Cargo.toml")) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(mal(e)),
            _ => Ok(()),
        }
    }
}

/// Para que rust-analyzer y `cargo run` entiendan la carpeta.
fn cargo_toml(biblioteca: Option<&str>) -> String {
    let mut texto = String::from(
        "# Lo ha escrito Revientacajas para que tu editor entienda esta carpeta.\n\
         # El juego no lo usa: compila con tu `rustc`, sin Cargo.\n\
         [package]\nname = \"golpe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         # Un proyecto suelto, aunque haya otro en una carpeta de más arriba.\n[workspace]\n",
    );
    if let Some(nombre) = biblioteca {
        texto.push_str(&format!("\n[lib]\nname = \"{nombre}\"\n"));
    }
    texto
}

/// Visual Studio Code, si está donde lo deja su instalador.
fn visual_studio_code() -> Option<PathBuf> {
    let sitios = [
        ("LOCALAPPDATA", "Programs\\Microsoft VS Code\\Code.exe"),
        ("ProgramFiles", "Microsoft VS Code\\Code.exe"),
    ];
    sitios.iter().find_map(|(variable, resto)| {
        let ruta = Path::new(&std::env::var_os(variable)?).join(resto);
        ruta.is_file().then_some(ruta)
    })
}

/// Abre la carpeta de un trabajo en el editor. Con Visual Studio Code se abre entera, y así funciona
/// rust-analyzer; si no está, se abre `src/main.rs` con lo que tenga Windows para los `.rs`.
pub fn abrir(carpeta: &Path) -> Result<Editor, String> {
    let principal = carpeta.join("src").join("main.rs");
    if let Some(programa) = visual_studio_code() {
        let lanzado = Command::new(programa).arg(carpeta).arg(&principal).spawn();
        if lanzado.is_ok() {
            return Ok(Editor::VisualStudioCode);
        }
    }
    tauri_plugin_opener::open_path(&principal, None::<&str>)
        .map(|()| Editor::DelSistema)
        .map_err(|e| format!("No se ha podido abrir el editor: {e}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn codigo(archivos: &[(&str, &str)]) -> Vec<Archivo> {
        archivos.iter().map(|(r, c)| Archivo::new(*r, *c)).collect()
    }

    #[test]
    fn se_guarda_se_lee_y_se_restaura() {
        let carpeta = tempfile::tempdir().unwrap();
        let trabajos = Trabajos::en(carpeta.path().join("taller"));
        assert_eq!(trabajos.leer("J06").unwrap(), None);
        let dos = codigo(&[("src/main.rs", "mod banda;\n"), ("src/banda.rs", "// a\n")]);
        let suya = trabajos.guardar("J06", &dos, None).unwrap();
        assert_eq!(trabajos.leer("J06").unwrap().unwrap(), dos);
        assert!(suya.join("Cargo.toml").exists());

        // Lo que se cambia en el editor se lee al volver, sin los finales de línea de Windows.
        fs::write(suya.join("src/main.rs"), "fn main() {}\r\n").unwrap();
        fs::write(suya.join("src/.main.rs.swp"), "del editor").unwrap();
        let leido = trabajos.leer("J06").unwrap().unwrap();
        assert_eq!(leido[0].codigo, "fn main() {}\n");
        assert_eq!(leido.len(), 2);

        // Un archivo que ya no está se quita; lo del editor, no.
        let uno = codigo(&[("src/main.rs", "fn main() {}\n")]);
        trabajos.guardar("J06", &uno, None).unwrap();
        assert_eq!(trabajos.leer("J06").unwrap().unwrap(), uno);
        trabajos.olvidar("J06").unwrap();
        assert_eq!(trabajos.leer("J06").unwrap(), None);
        assert!(suya.join("src/.main.rs.swp").exists());
        trabajos.olvidar("J06").unwrap();
    }

    #[test]
    fn nada_se_sale_de_su_carpeta() {
        let carpeta = tempfile::tempdir().unwrap();
        let trabajos = Trabajos::en(carpeta.path().join("taller"));
        let bueno = codigo(&[("src/main.rs", "")]);
        for malo in ["", "..", "../x", "a/b", "a\\b", "C:", ".oculto", "a..b"] {
            assert!(trabajos.guardar(malo, &bueno, None).is_err(), "{malo}");
            assert!(trabajos.leer(malo).is_err(), "{malo}");
        }
        for ruta in [
            "main.rs",
            "src/../x.rs",
            "src/a/b.rs",
            "C:/x.rs",
            "src/x.txt",
        ] {
            let malo = codigo(&[(ruta, "")]);
            assert!(trabajos.guardar("J06", &malo, None).is_err(), "{ruta}");
        }
        assert!(trabajos.guardar("J06", &[], None).is_err());
    }

    #[test]
    fn el_cargo_toml_lleva_la_biblioteca() {
        let texto = cargo_toml(Some("cerradura"));
        assert!(texto.contains("edition = \"2024\"") && texto.contains("[workspace]"));
        assert!(texto.ends_with("[lib]\nname = \"cerradura\"\n"));
        assert!(!cargo_toml(None).contains("[lib]"));
    }
}
