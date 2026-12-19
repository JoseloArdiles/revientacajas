//! Compilar con el `rustc` del jugador hacia `wasm32-wasip1` (plan 6.10.5).
//!
//! `rustc` directo, sin Cargo: sin dependencias ni `build.rs`. Los argumentos los pone el taller,
//! nunca la interfaz. El entorno va vacío salvo lo imprescindible y el proceso vive dentro de un
//! Job Object de Windows con límites de memoria, de procesos y de tiempo.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::estado::Rustc;
use crate::informe::Diagnostico;

/// Límites de la compilación (canon d.17).
pub const TIEMPO_MAXIMO: Duration = Duration::from_secs(20);
pub const MEMORIA_MAXIMA: usize = 1024 * 1024 * 1024;
/// `rustc` lanza el enlazador como proceso hijo: con un límite de 1 fallarían todas.
pub const PROCESOS_MAXIMOS: u32 = 8;

pub struct Compilado {
    pub compila: bool,
    pub diagnosticos: Vec<Diagnostico>,
    pub wasm: Vec<u8>,
    pub ms: u64,
}

/// Un archivo del código del jugador, con su ruta dentro del proyecto: `src/main.rs`,
/// `src/banda.rs`, `src/lib.rs`... (los `[[archivo]]` de un reto, K82).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Archivo {
    pub ruta: String,
    pub codigo: String,
}

impl Archivo {
    pub fn new(ruta: impl Into<String>, codigo: impl Into<String>) -> Archivo {
        Archivo {
            ruta: ruta.into(),
            codigo: codigo.into(),
        }
    }

    /// `src/banda.rs` → `banda`. `None` si la ruta no es `src/<nombre>.rs` con un nombre válido
    /// de módulo de Rust (letras ASCII, cifras y `_`). Así ninguna ruta puede salir de la carpeta
    /// temporal (`..`, `C:\`, subcarpetas...).
    pub fn modulo(&self) -> Option<&str> {
        let nombre = self.ruta.strip_prefix("src/")?.strip_suffix(".rs")?;
        let valido = nombre
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && nombre
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_');
        valido.then_some(nombre)
    }
}

/// Opciones de una compilación que no dependen del jugador.
#[derive(Debug, Clone, Default)]
pub struct Opciones {
    /// `--cfg test`: los módulos `#[cfg(test)]` existen. Lo usa el arnés propio de las pruebas
    /// del jugador ([`crate::propias`]); no es `--test`, que traería libtest.
    pub cfg_test: bool,
    /// El nombre de la biblioteca si hay `src/lib.rs` (el `golpe` de `use golpe::...`). Por
    /// defecto, `golpe`, como el binario: Cargo hace lo mismo con un paquete que tiene los dos.
    pub biblioteca: Option<String>,
}

/// Compila `codigo` (el del jugador más el arnés) y devuelve el `.wasm` o los diagnósticos.
pub fn compilar(rustc: &Rustc, codigo: &str) -> Result<Compilado, String> {
    compilar_archivos(
        rustc,
        &[Archivo::new("src/main.rs", codigo)],
        &Opciones::default(),
    )
}

/// Compila un proyecto de varios archivos (plan 6.10.5 y K82).
///
/// - Siempre hay un `src/main.rs`, que se compila como binario `golpe` hacia `wasm32-wasip1`.
///   `rustc` encuentra solo los demás archivos a partir de los `mod banda;` (el prefiltro ya ha
///   comprobado que cada uno está entre los declarados).
/// - Si hay `src/lib.rs`, se hacen **dos** invocaciones de `rustc`, como hace Cargo: primero la
///   biblioteca (`--crate-type lib`, que deja `libgolpe.rlib`) y después el binario con
///   `--extern golpe=libgolpe.rlib`. Si la biblioteca no compila, el binario ni se intenta.
///
/// Las dos invocaciones comparten el tope de 20 s.
pub fn compilar_archivos(
    rustc: &Rustc,
    archivos: &[Archivo],
    opciones: &Opciones,
) -> Result<Compilado, String> {
    if !archivos.iter().any(|a| a.ruta == "src/main.rs") {
        return Err("Falta src/main.rs".into());
    }
    if let Some(mala) = archivos.iter().find(|a| a.modulo().is_none()) {
        return Err(format!(
            "El archivo «{}» no es válido: tiene que ser src/<nombre>.rs",
            mala.ruta
        ));
    }
    let carpeta = tempfile::Builder::new()
        .prefix("revientacajas-taller-")
        .tempdir()
        .map_err(|e| format!("No se pudo crear la carpeta temporal: {e}"))?;
    // `src/main.rs`, como en un proyecto de Cargo: así los mensajes dicen `--> src/main.rs:5:16`
    // y los pánicos `panicked at src/main.rs:5:18`, igual que en la terminal del jugador (6.8.3).
    std::fs::create_dir(carpeta.path().join("src"))
        .map_err(|e| format!("No se pudo crear la carpeta del código: {e}"))?;
    for archivo in archivos {
        std::fs::write(carpeta.path().join(&archivo.ruta), &archivo.codigo)
            .map_err(|e| format!("No se pudo escribir {}: {e}", archivo.ruta))?;
    }

    let limite = Instant::now() + TIEMPO_MAXIMO;
    let mut diagnosticos = Vec::new();
    let mut ms = 0;
    let mut externo = Vec::new();
    if archivos.iter().any(|a| a.ruta == "src/lib.rs") {
        let nombre = opciones.biblioteca.as_deref().unwrap_or("golpe");
        if !nombre
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("Nombre de biblioteca no válido: {nombre}"));
        }
        let rlib = format!("lib{nombre}.rlib");
        let biblioteca = invocar(
            rustc,
            carpeta.path(),
            &[
                "--crate-name",
                nombre,
                "--crate-type",
                "lib",
                "src/lib.rs",
                "-o",
                &rlib,
            ],
            opciones,
            limite,
        )?;
        ms += biblioteca.ms;
        diagnosticos.extend(biblioteca.diagnosticos);
        if !biblioteca.exito {
            return Ok(Compilado {
                compila: false,
                diagnosticos,
                wasm: Vec::new(),
                ms,
            });
        }
        externo = vec!["--extern".to_string(), format!("{nombre}={rlib}")];
    }

    let mut argumentos = vec![
        "--crate-name",
        "golpe",
        "--crate-type",
        "bin",
        "src/main.rs",
        "-o",
        "golpe.wasm",
    ];
    argumentos.extend(externo.iter().map(String::as_str));
    let binario = invocar(rustc, carpeta.path(), &argumentos, opciones, limite)?;
    ms += binario.ms;
    diagnosticos.extend(binario.diagnosticos);
    let wasm = if binario.exito {
        std::fs::read(carpeta.path().join("golpe.wasm"))
            .map_err(|e| format!("No se encontró golpe.wasm: {e}"))?
    } else {
        Vec::new()
    };
    Ok(Compilado {
        compila: binario.exito,
        diagnosticos,
        wasm,
        ms,
    })
}

/// Lo que dejó una invocación de `rustc`.
struct Invocacion {
    exito: bool,
    diagnosticos: Vec<Diagnostico>,
    ms: u64,
}

/// Lanza `rustc` con los argumentos comunes (edición, objetivo, formato de los errores y
/// comprobaciones) más `propios`, en `carpeta`, con el entorno vacío y dentro del Job Object.
fn invocar(
    rustc: &Rustc,
    carpeta: &Path,
    propios: &[&str],
    opciones: &Opciones,
    limite: Instant,
) -> Result<Invocacion, String> {
    let mut orden = Command::new(&rustc.ruta);
    orden
        .current_dir(carpeta)
        .args([
            "--edition",
            "2024",
            "--target",
            "wasm32-wasip1",
            "--error-format=json",
            "--color",
            "never",
            "-C",
            "debug-assertions=on",
            "-C",
            "overflow-checks=on",
        ])
        .args(propios)
        .env_clear()
        // Que rustup nunca intente instalar nada en mitad de una compilación con tope de 20 s.
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("TMP", carpeta)
        .env("TEMP", carpeta)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if opciones.cfg_test {
        orden.args(["--cfg", "test"]);
    }
    if let Some(carpeta_rustc) = rustc.ruta.parent() {
        orden.env("PATH", carpeta_rustc);
    }
    for variable in [
        "RUSTUP_HOME",
        "CARGO_HOME",
        "RUSTUP_TOOLCHAIN",
        "SYSTEMROOT",
    ] {
        if let Some(valor) = std::env::var_os(variable) {
            orden.env(variable, valor);
        }
    }

    let inicio = Instant::now();
    let mut hijo = orden
        .spawn()
        .map_err(|e| format!("No se pudo lanzar rustc: {e}"))?;
    #[cfg(windows)]
    let _trabajo = limites::Trabajo::para(&hijo)?;

    // Leer la salida de error en otro hilo para que rustc no se bloquee si escribe mucho.
    let mut tuberia = hijo.stderr.take().expect("stderr con tubería");
    let lector = std::thread::spawn(move || {
        let mut texto = String::new();
        let _ = tuberia.read_to_string(&mut texto);
        texto
    });

    let estado = loop {
        if let Some(estado) = hijo.try_wait().map_err(|e| e.to_string())? {
            break estado;
        }
        if Instant::now() > limite {
            let _ = hijo.kill();
            let _ = hijo.wait();
            return Err(format!(
                "La compilación pasó de {} segundos y se ha parado.",
                TIEMPO_MAXIMO.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let ms = inicio.elapsed().as_millis() as u64;
    let stderr = lector.join().unwrap_or_default();
    let mut diagnosticos = leer_diagnosticos(&stderr);
    if !estado.success() && diagnosticos.is_empty() {
        // rustc murió sin decir nada en JSON (por ejemplo, al pasar el límite de memoria).
        diagnosticos.push(Diagnostico {
            nivel: "error".into(),
            codigo: None,
            mensaje: format!("rustc terminó sin compilar ({estado})"),
            archivo: None,
            linea: None,
            columna: None,
            relacionadas: Vec::new(),
            texto: stderr,
        });
    }
    Ok(Invocacion {
        exito: estado.success(),
        diagnosticos,
        ms,
    })
}

/// Cada línea de `--error-format=json` es un diagnóstico.
fn leer_diagnosticos(stderr: &str) -> Vec<Diagnostico> {
    stderr
        .lines()
        .filter_map(|linea| serde_json::from_str::<serde_json::Value>(linea).ok())
        .filter(|v| v.get("$message_type").and_then(|t| t.as_str()) == Some("diagnostic"))
        .filter(|v| {
            // El resumen final («aborting due to 1 previous error») no aporta nada.
            v.get("spans")
                .and_then(|s| s.as_array())
                .is_some_and(|s| !s.is_empty())
                || v.get("code").is_some_and(|c| !c.is_null())
        })
        .map(|v| {
            let marcas = v
                .get("spans")
                .and_then(|s| s.as_array())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let primario = marcas
                .iter()
                .find(|s| s.get("is_primary") == Some(&true.into()));
            let linea = primario
                .and_then(|s| s.get("line_start"))
                .and_then(|l| l.as_u64())
                .map(|l| l as u32);
            let archivo = primario
                .and_then(|s| s.get("file_name"))
                .and_then(|f| f.as_str())
                .map(normalizar_ruta);
            Diagnostico {
                nivel: texto(&v, "level"),
                codigo: v
                    .get("code")
                    .and_then(|c| c.get("code"))
                    .and_then(|c| c.as_str())
                    .map(String::from),
                mensaje: texto(&v, "message"),
                linea,
                relacionadas: relacionadas(
                    marcas,
                    archivo.as_deref().unwrap_or("src/main.rs"),
                    linea,
                ),
                archivo,
                columna: primario
                    .and_then(|s| s.get("column_start"))
                    .and_then(|l| l.as_u64())
                    .map(|l| l as u32),
                texto: texto(&v, "rendered"),
            }
        })
        .collect()
}

/// Las líneas de las marcas secundarias que están en el mismo archivo del jugador que la marca
/// principal (normalmente `src/main.rs`; las de las macros de la biblioteca estándar apuntan a
/// otros archivos y no cuentan).
fn relacionadas(marcas: &[serde_json::Value], archivo: &str, principal: Option<u32>) -> Vec<u32> {
    let mut lineas: Vec<u32> = marcas
        .iter()
        .filter(|s| s.get("is_primary") != Some(&true.into()))
        .filter(|s| {
            s.get("file_name")
                .and_then(|f| f.as_str())
                .is_some_and(|f| normalizar_ruta(f) == archivo)
        })
        .filter_map(|s| s.get("line_start").and_then(|l| l.as_u64()))
        .map(|l| l as u32)
        .filter(|&l| Some(l) != principal)
        .collect();
    lineas.sort_unstable();
    lineas.dedup();
    lineas
}

/// En Windows `rustc` puede escribir `src\main.rs`: se aceptan las dos barras.
fn normalizar_ruta(ruta: &str) -> String {
    ruta.replace('\\', "/")
}

fn texto(valor: &serde_json::Value, campo: &str) -> String {
    valor
        .get(campo)
        .and_then(|t| t.as_str())
        .unwrap_or_default()
        .to_string()
}

/// El Job Object de Windows: memoria total, número de procesos y matar al cerrar.
#[cfg(windows)]
mod limites {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    use super::{MEMORIA_MAXIMA, PROCESOS_MAXIMOS};

    /// Mientras exista, `rustc` y sus hijos están limitados; al soltarlo, se matan.
    pub struct Trabajo(HANDLE);

    impl Trabajo {
        pub fn para(hijo: &Child) -> Result<Trabajo, String> {
            // SAFETY: llamadas a la API de Windows con punteros válidos durante la llamada; el
            // handle del trabajo se cierra una sola vez, en `drop`.
            unsafe {
                let trabajo = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if trabajo.is_null() {
                    return Err("No se pudo crear el Job Object para rustc".into());
                }
                let trabajo = Trabajo(trabajo);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_JOB_MEMORY
                    | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                    | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                info.BasicLimitInformation.ActiveProcessLimit = PROCESOS_MAXIMOS;
                info.JobMemoryLimit = MEMORIA_MAXIMA;
                let ok = SetInformationJobObject(
                    trabajo.0,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    return Err("No se pudieron fijar los límites del Job Object".into());
                }
                if AssignProcessToJobObject(trabajo.0, hijo.as_raw_handle() as HANDLE) == 0 {
                    return Err("No se pudo meter rustc en el Job Object".into());
                }
                Ok(trabajo)
            }
        }
    }

    impl Drop for Trabajo {
        fn drop(&mut self) {
            // SAFETY: el handle es válido y solo se cierra aquí.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
