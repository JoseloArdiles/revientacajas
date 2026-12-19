//! Compilar con el `rustc` del jugador hacia `wasm32-wasip1` (plan 6.10.5).
//!
//! `rustc` directo, sin Cargo: sin dependencias ni `build.rs`. Los argumentos los pone el taller,
//! nunca la interfaz. El entorno va vacío salvo lo imprescindible y el proceso vive dentro de un
//! Job Object de Windows con límites de memoria, de procesos y de tiempo.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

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

/// Compila `codigo` (el del jugador más el arnés) y devuelve el `.wasm` o los diagnósticos.
pub fn compilar(rustc: &Rustc, codigo: &str) -> Result<Compilado, String> {
    let carpeta = tempfile::Builder::new()
        .prefix("revientacajas-taller-")
        .tempdir()
        .map_err(|e| format!("No se pudo crear la carpeta temporal: {e}"))?;
    // `src/main.rs`, como en un proyecto de Cargo: así los mensajes dicen `--> src/main.rs:5:16`
    // y los pánicos `panicked at src/main.rs:5:18`, igual que en la terminal del jugador (6.8.3).
    let carpeta_src = carpeta.path().join("src");
    std::fs::create_dir(&carpeta_src)
        .map_err(|e| format!("No se pudo crear la carpeta del código: {e}"))?;
    let fuente = carpeta_src.join("main.rs");
    let salida = carpeta.path().join("golpe.wasm");
    std::fs::write(&fuente, codigo).map_err(|e| format!("No se pudo escribir el código: {e}"))?;

    let mut orden = Command::new(&rustc.ruta);
    orden
        .current_dir(carpeta.path())
        .args([
            "--edition",
            "2024",
            "--crate-name",
            "golpe",
            "--crate-type",
            "bin",
            "--target",
            "wasm32-wasip1",
            "--error-format=json",
            "--color",
            "never",
            "-C",
            "debug-assertions=on",
            "-C",
            "overflow-checks=on",
            "src/main.rs",
            "-o",
            "golpe.wasm",
        ])
        .env_clear()
        // Que rustup nunca intente instalar nada en mitad de una compilación con tope de 20 s.
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("TMP", carpeta.path())
        .env("TEMP", carpeta.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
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
        if inicio.elapsed() > TIEMPO_MAXIMO {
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
    let diagnosticos = leer_diagnosticos(&stderr);
    if estado.success() {
        let wasm = std::fs::read(&salida).map_err(|e| format!("No se encontró golpe.wasm: {e}"))?;
        Ok(Compilado {
            compila: true,
            diagnosticos,
            wasm,
            ms,
        })
    } else {
        let mut diagnosticos = diagnosticos;
        if diagnosticos.is_empty() {
            // rustc murió sin decir nada en JSON (por ejemplo, al pasar el límite de memoria).
            diagnosticos.push(Diagnostico {
                nivel: "error".into(),
                codigo: None,
                mensaje: format!("rustc terminó sin compilar ({estado})"),
                linea: None,
                columna: None,
                relacionadas: Vec::new(),
                texto: stderr,
            });
        }
        Ok(Compilado {
            compila: false,
            diagnosticos,
            wasm: Vec::new(),
            ms,
        })
    }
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
            Diagnostico {
                nivel: texto(&v, "level"),
                codigo: v
                    .get("code")
                    .and_then(|c| c.get("code"))
                    .and_then(|c| c.as_str())
                    .map(String::from),
                mensaje: texto(&v, "message"),
                linea,
                relacionadas: relacionadas(marcas, linea),
                columna: primario
                    .and_then(|s| s.get("column_start"))
                    .and_then(|l| l.as_u64())
                    .map(|l| l as u32),
                texto: texto(&v, "rendered"),
            }
        })
        .collect()
}

/// Las líneas de las marcas secundarias que están en el código del jugador, `src/main.rs` (las de
/// las macros de la biblioteca estándar apuntan a otros archivos y no cuentan). Se aceptan las dos
/// barras porque en Windows `rustc` puede escribir `src\main.rs`.
fn relacionadas(marcas: &[serde_json::Value], principal: Option<u32>) -> Vec<u32> {
    let mut lineas: Vec<u32> = marcas
        .iter()
        .filter(|s| s.get("is_primary") != Some(&true.into()))
        .filter(|s| {
            s.get("file_name")
                .and_then(|f| f.as_str())
                .is_some_and(|f| f.replace('\\', "/") == "src/main.rs")
        })
        .filter_map(|s| s.get("line_start").and_then(|l| l.as_u64()))
        .map(|l| l as u32)
        .filter(|&l| Some(l) != principal)
        .collect();
    lineas.sort_unstable();
    lineas.dedup();
    lineas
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
