//! Órdenes propias del proyecto (plan maestro 6.3.3). Se lanzan con `cargo xtask <orden>`.
//!
//! - `cargo xtask wasm [--desarrollo] [--superficie-completa]`: compila `nucleo-web` a WebAssembly,
//!   genera la envoltura JavaScript y los tipos TypeScript en `app/src/lib/nucleo/generado/` y
//!   enseña cuánto pesa.
//! - `cargo xtask medir`: compila el WASM de publicación con y sin la superficie completa y
//!   compara su peso comprimido con el presupuesto (200 KB con brotli).
//! - `cargo xtask contenido [--verificar]`: valida `contenido/` y lo compila a JSON; con
//!   `--verificar`, contrasta cada reto con el `rustc` real (plan 6.8). Ver `xtask::contenido`.
//! - `cargo xtask esquema`: genera el esquema JSON de los retos en `contenido/esquema/`.
//! - `cargo xtask tokens [--comprobar]`: genera `app/src/lib/tema/tokens.css` desde `tokens.toml` y
//!   comprueba los contrastes declarados (plan 6.5.8). Ver `xtask::tokens`.
//! - `cargo xtask fuentes`: comprueba que las fuentes `woff2` de `app/static/fuentes/` caben en su
//!   presupuesto (plan 6.12.1, spike S11). Ver `orden_fuentes`.

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

mod orden_contenido;
mod orden_fuentes;
mod orden_tokens;

/// Presupuesto del WASM de la web comprimido con brotli (plan 6.12.1, criterio de S1).
const PRESUPUESTO_BROTLI: u64 = 200 * 1024;

fn main() -> ExitCode {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let resultado = match argumentos.first().map(String::as_str) {
        Some("wasm") => {
            let desarrollo = argumentos.iter().any(|a| a == "--desarrollo");
            let completa = argumentos.iter().any(|a| a == "--superficie-completa");
            orden_wasm(desarrollo, completa).map(|_| ())
        }
        Some("medir") => orden_medir(),
        Some("contenido") => orden_contenido::ejecutar(&argumentos[1..], &raiz()),
        Some("esquema") => orden_contenido::esquema(&raiz()),
        Some("tokens") => orden_tokens::ejecutar(&argumentos[1..], &raiz()),
        Some("fuentes") => orden_fuentes::ejecutar(&argumentos[1..], &raiz()),
        _ => {
            eprintln!("Uso: cargo xtask wasm [--desarrollo] [--superficie-completa]");
            eprintln!("     cargo xtask medir");
            eprintln!(
                "     cargo xtask contenido [--verificar] [--aceptar] [--hilos N] [--raiz CARPETA] [--sin-instantaneas]"
            );
            eprintln!("     cargo xtask esquema");
            eprintln!("     cargo xtask tokens [--comprobar]");
            eprintln!("     cargo xtask fuentes");
            return ExitCode::from(2);
        }
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensaje) => {
            eprintln!("error: {mensaje}");
            ExitCode::FAILURE
        }
    }
}

/// La raíz del repositorio (la carpeta que contiene `xtask/`).
fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask está dentro del repositorio")
        .to_path_buf()
}

struct Medida {
    bytes: u64,
    brotli: u64,
}

/// Compila el WASM, ejecuta wasm-bindgen y devuelve lo que pesa el `.wasm` final.
fn orden_wasm(desarrollo: bool, completa: bool) -> Result<Medida, String> {
    let raiz = raiz();
    let perfil = if desarrollo { "dev" } else { "wasm" };
    let carpeta_perfil = if desarrollo { "debug" } else { "wasm" };
    let inicio = Instant::now();

    let mut cargo = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.current_dir(&raiz).args([
        "build",
        "--package",
        "nucleo-web",
        "--target",
        "wasm32-unknown-unknown",
        "--profile",
        perfil,
    ]);
    if completa {
        cargo.args(["--features", "superficie-completa"]);
    }
    ejecutar(&mut cargo, "cargo build de nucleo-web")?;

    let wasm = raiz
        .join("target/wasm32-unknown-unknown")
        .join(carpeta_perfil)
        .join("nucleo_web.wasm");
    let salida = raiz.join("app/src/lib/nucleo/generado");
    fs::create_dir_all(&salida)
        .map_err(|e| format!("no se pudo crear {}: {e}", salida.display()))?;
    let mut bindgen = Command::new("wasm-bindgen");
    bindgen
        .current_dir(&raiz)
        .arg(&wasm)
        .args(["--target", "web", "--out-name", "nucleo", "--out-dir"])
        .arg(&salida);
    if !desarrollo {
        bindgen.arg("--remove-producers-section");
    }
    ejecutar(
        &mut bindgen,
        "wasm-bindgen (instálalo con: cargo install wasm-bindgen-cli --version 0.2.130 --locked)",
    )?;

    let final_wasm = salida.join("nucleo_bg.wasm");
    let ruta = final_wasm
        .strip_prefix(&raiz)
        .unwrap_or(&final_wasm)
        .display()
        .to_string();
    let segundos = inicio.elapsed().as_secs_f32();
    if desarrollo {
        // En desarrollo no se comprime: brotli al máximo tarda unos segundos y solo importa el
        // peso del WASM de publicación.
        let bytes = fs::metadata(&final_wasm).map_err(|e| e.to_string())?.len();
        println!(
            "WASM {ruta} (desarrollo): {} sin comprimir, en {segundos:.1} s",
            kb(bytes)
        );
        return Ok(Medida { bytes, brotli: 0 });
    }
    let medida = medir(&final_wasm)?;
    println!(
        "WASM {ruta} (publicación{}): {} sin comprimir, {} con brotli, en {segundos:.1} s",
        if completa {
            ", superficie completa"
        } else {
            ""
        },
        kb(medida.bytes),
        kb(medida.brotli),
    );
    Ok(medida)
}

/// Mide el WASM de publicación con y sin la superficie completa. Deja generado el normal.
fn orden_medir() -> Result<(), String> {
    let completa = orden_wasm(false, true)?;
    let normal = orden_wasm(false, false)?;
    println!();
    println!("| WASM de publicación | Sin comprimir | Brotli | Presupuesto |");
    println!("|---|---|---|---|");
    println!(
        "| Esqueleto S1 (con el lexer de rustc) | {} | {} | {} |",
        kb(normal.bytes),
        kb(normal.brotli),
        if normal.brotli <= PRESUPUESTO_BROTLI {
            "dentro"
        } else {
            "SUPERADO"
        }
    );
    println!(
        "| Superficie completa (acciones y eventos) | {} | {} | {} |",
        kb(completa.bytes),
        kb(completa.brotli),
        if completa.brotli <= PRESUPUESTO_BROTLI {
            "dentro"
        } else {
            "SUPERADO"
        }
    );
    if normal.brotli > PRESUPUESTO_BROTLI {
        return Err(format!(
            "el WASM pasa de {} con brotli",
            kb(PRESUPUESTO_BROTLI)
        ));
    }
    Ok(())
}

fn medir(archivo: &Path) -> Result<Medida, String> {
    let datos =
        fs::read(archivo).map_err(|e| format!("no se pudo leer {}: {e}", archivo.display()))?;
    let mut comprimido = Vec::new();
    {
        // Calidad 11 y ventana 22: lo que usa Cloudflare para los archivos estáticos.
        let mut escritor = brotli::CompressorWriter::new(&mut comprimido, 4096, 11, 22);
        escritor.write_all(&datos).map_err(|e| e.to_string())?;
    }
    Ok(Medida {
        bytes: datos.len() as u64,
        brotli: comprimido.len() as u64,
    })
}

fn ejecutar(orden: &mut Command, que: &str) -> Result<(), String> {
    let estado = orden
        .status()
        .map_err(|e| format!("no se pudo lanzar {que}: {e}"))?;
    if estado.success() {
        Ok(())
    } else {
        Err(format!("falló {que}"))
    }
}

fn kb(bytes: u64) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}
