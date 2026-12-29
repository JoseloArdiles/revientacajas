//! Buscar el Rust del jugador (plan 6.10.3, comando `estado_taller`).
//!
//! Un programa de Windows se queda con el `PATH` que tenía al arrancar. Si el jugador instala
//! `rustup` con el juego abierto, ese `PATH` no lo incluye. Por eso se busca primero en las
//! carpetas de Cargo y después en el `PATH` de usuario **leído del registro**, y se llama al
//! `rustc.exe` real por su ruta, sin el *proxy* de `rustup`.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;

use serde::{Deserialize, Serialize};

use crate::proceso::sin_ventana;

/// Versión mínima: la edición 2024 la exige.
const VERSION_MINIMA: (u32, u32) = (1, 85);

/// El `rustc` que usa el taller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Rustc {
    /// Ruta real de `rustc.exe` (no el *proxy* de `rustup`).
    #[cfg_attr(feature = "ts", tsify(type = "string"))]
    pub ruta: PathBuf,
    /// Carpeta de `rustup.exe` y `cargo.exe`, si se instaló con `rustup`.
    #[cfg_attr(feature = "ts", tsify(type = "string | null"))]
    pub rustup: Option<PathBuf>,
    pub version: String,
}

/// Lo que la interfaz enseña en «Preparar el taller».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum EstadoTaller {
    /// Todo listo para compilar.
    Listo { rustc: Rustc },
    /// No hay Rust en el equipo.
    SinRust,
    /// Hay Rust, pero es anterior a la 1.85.
    RustAntiguo { rustc: Rustc },
    /// Hay Rust, pero falta el objetivo `wasm32-wasip1`.
    FaltaObjetivo { rustc: Rustc },
}

/// Busca `rustc` y comprueba su versión y el objetivo `wasm32-wasip1`.
pub fn buscar_rustc() -> EstadoTaller {
    let Some(rustc) = localizar() else {
        return EstadoTaller::SinRust;
    };
    if !version_suficiente(&rustc.version) {
        return EstadoTaller::RustAntiguo { rustc };
    }
    if !tiene_wasip1(&rustc.ruta) {
        return EstadoTaller::FaltaObjetivo { rustc };
    }
    EstadoTaller::Listo { rustc }
}

/// Ejecuta `rustup target add wasm32-wasip1` y devuelve lo que escribió (comando
/// `preparar_taller`, solo tras confirmar el jugador). `ver` recibe cada línea en cuanto sale, para
/// enseñarla en vivo.
pub fn preparar(rustc: &Rustc, ver: impl FnMut(&str)) -> Result<String, String> {
    let carpeta = rustc
        .rustup
        .as_ref()
        .ok_or("Este Rust no se instaló con rustup: instala wasm32-wasip1 a mano.")?;
    let mut orden = Command::new(carpeta.join(ejecutable("rustup")));
    orden.args(["target", "add", "wasm32-wasip1"]);
    let (bien, texto) = seguir(orden, ver).map_err(|e| format!("No se pudo lanzar rustup: {e}"))?;
    if bien { Ok(texto) } else { Err(texto) }
}

/// Ejecuta `orden` y va pasando a `ver` cada línea de sus dos salidas según llega. Devuelve si acabó
/// bien y todo lo que escribió.
fn seguir(mut orden: Command, mut ver: impl FnMut(&str)) -> std::io::Result<(bool, String)> {
    let mut hijo = sin_ventana(&mut orden)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Un hilo por salida: si se leyera primero una entera, la otra podría llenarse y bloquear.
    let (envio, recibo) = mpsc::channel::<String>();
    let salidas: [Option<Box<dyn Read + Send>>; 2] = [
        hijo.stdout.take().map(|s| Box::new(s) as _),
        hijo.stderr.take().map(|s| Box::new(s) as _),
    ];
    for salida in salidas.into_iter().flatten() {
        let envio = envio.clone();
        std::thread::spawn(move || {
            let mut lector = BufReader::new(salida);
            let mut linea = Vec::new();
            while lector.read_until(b'\n', &mut linea).is_ok_and(|n| n > 0) {
                let texto = String::from_utf8_lossy(&linea).trim_end().to_string();
                if envio.send(texto).is_err() {
                    break;
                }
                linea.clear();
            }
        });
    }
    drop(envio); // Así el recorrido acaba cuando acaban los dos hilos.
    let mut texto = String::new();
    for linea in recibo {
        ver(&linea);
        texto.push_str(&linea);
        texto.push('\n');
    }
    Ok((hijo.wait()?.success(), texto))
}

fn localizar() -> Option<Rustc> {
    for carpeta in carpetas_candidatas() {
        let rustup = carpeta.join(ejecutable("rustup"));
        if rustup.is_file() {
            // Con rustup, la ruta real de rustc.exe de la toolchain por defecto.
            if let Some(ruta) = salida_de(&rustup, &["which", "rustc"]).map(PathBuf::from)
                && let Some(version) = salida_de(&ruta, &["--version"])
            {
                return Some(Rustc {
                    ruta,
                    rustup: Some(carpeta),
                    version,
                });
            }
        }
        let rustc = carpeta.join(ejecutable("rustc"));
        if rustc.is_file()
            && let Some(version) = salida_de(&rustc, &["--version"])
        {
            return Some(Rustc {
                ruta: rustc,
                rustup: None,
                version,
            });
        }
    }
    None
}

/// Dónde buscar, en orden: `%CARGO_HOME%\bin`, `%USERPROFILE%\.cargo\bin`, el `PATH` de usuario
/// del registro y, al final, el `PATH` heredado.
fn carpetas_candidatas() -> Vec<PathBuf> {
    let mut carpetas = Vec::new();
    if let Some(cargo_home) = std::env::var_os("CARGO_HOME") {
        carpetas.push(PathBuf::from(cargo_home).join("bin"));
    }
    if let Some(casa) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        carpetas.push(PathBuf::from(casa).join(".cargo").join("bin"));
    }
    carpetas.extend(path_de_usuario_del_registro());
    if let Some(path) = std::env::var_os("PATH") {
        carpetas.extend(std::env::split_paths(&path));
    }
    carpetas
}

#[cfg(windows)]
fn path_de_usuario_del_registro() -> Vec<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let Ok(entorno) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Environment") else {
        return Vec::new();
    };
    let Ok(path): Result<String, _> = entorno.get_value("Path") else {
        return Vec::new();
    };
    path.split(';')
        .filter(|p| !p.trim().is_empty())
        .map(|p| PathBuf::from(expandir_variables(p.trim())))
        .collect()
}

#[cfg(not(windows))]
fn path_de_usuario_del_registro() -> Vec<PathBuf> {
    Vec::new()
}

/// Expande `%VARIABLE%` (el `PATH` del registro suele traer `%USERPROFILE%\.cargo\bin`).
#[cfg(windows)]
fn expandir_variables(texto: &str) -> String {
    let mut resultado = String::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find('%') {
        resultado.push_str(&resto[..inicio]);
        let tras = &resto[inicio + 1..];
        match tras.find('%') {
            Some(fin) => {
                let nombre = &tras[..fin];
                resultado
                    .push_str(&std::env::var(nombre).unwrap_or_else(|_| format!("%{nombre}%")));
                resto = &tras[fin + 1..];
            }
            None => {
                resultado.push_str(&resto[inicio..]);
                resto = "";
            }
        }
    }
    resultado.push_str(resto);
    resultado
}

fn tiene_wasip1(rustc: &Path) -> bool {
    salida_de(
        rustc,
        &["--print", "target-libdir", "--target", "wasm32-wasip1"],
    )
    .map(PathBuf::from)
    .is_some_and(|carpeta| {
        std::fs::read_dir(carpeta).is_ok_and(|mut d| {
            d.any(|e| e.is_ok_and(|e| e.file_name().to_string_lossy().starts_with("libstd-")))
        })
    })
}

/// `rustc 1.100.0 (0ef1bc386 2026-11-09)` → ¿es 1.85 o posterior?
fn version_suficiente(version: &str) -> bool {
    let numeros: Vec<u32> = version
        .split_whitespace()
        .nth(1)
        .unwrap_or("")
        .split(['.', '-'])
        .take(2)
        .filter_map(|n| n.parse().ok())
        .collect();
    matches!(numeros.as_slice(), [mayor, menor] if (*mayor, *menor) >= VERSION_MINIMA)
}

fn salida_de(programa: &Path, argumentos: &[&str]) -> Option<String> {
    let mut orden = Command::new(programa);
    let salida = sin_ventana(orden.args(argumentos)).output().ok()?;
    salida
        .status
        .success()
        .then(|| String::from_utf8_lossy(&salida.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

fn ejecutable(nombre: &str) -> String {
    format!("{nombre}{}", std::env::consts::EXE_SUFFIX)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn compara_versiones() {
        assert!(version_suficiente("rustc 1.100.0 (0ef1bc386 2026-11-09)"));
        assert!(version_suficiente("rustc 1.85.0 (4d91de4e4 2025-02-17)"));
        assert!(!version_suficiente("rustc 1.84.1 (e71f9a9a9 2025-01-27)"));
        assert!(!version_suficiente("algo raro"));
    }
}
