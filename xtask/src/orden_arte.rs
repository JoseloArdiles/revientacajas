//! La orden `cargo xtask arte`: lanzar los guiones de `arte/scripts/` y comprobar lo que dejan. Lo que se
//! decide aquí está en `xtask::arte`.
//!
//! - `cargo xtask arte render [receta]`: renderiza con Blender lo que ha cambiado. De uno en uno: dos a la
//!   vez no aceleran nada y pueden quedarse sin memoria (plan 5.10.9). Blender se busca en la variable
//!   `BLENDER`, en el `PATH` y en `C:\Program Files\Blender Foundation`.
//! - `cargo xtask arte convertir [receta]`: pasa los renders a AVIF y WebP. Usa el Python del sistema, o el
//!   de la variable `PYTHON`, con Pillow.
//! - `cargo xtask arte comprobar`: mira lo que hay en `app/static/arte/`. No necesita ni Blender ni Python, y
//!   es lo mismo que comprueban las pruebas de `xtask`, y con ellas la CI.
//!
//! Sin receta, van todas. `--simular` dice qué haría y por qué, sin lanzar nada; `--forzar` lo hace aunque
//! nada haya cambiado.

use std::env;
use std::path::Path;
use std::process::Command;

use xtask::arte::pendiente::{self, Pendiente};
use xtask::arte::receta::{self, Receta};
use xtask::arte::{GUIONES, WEB, blender, comprobar};
use xtask::generado::sin_problemas;

use crate::ejecutar as lanzar;

pub const USO: &str = "Uso: cargo xtask arte render [receta] [--simular] [--forzar]
     cargo xtask arte convertir [receta] [--simular] [--forzar]
     cargo xtask arte comprobar";

#[derive(Default)]
struct Opciones {
    receta: Option<String>,
    simular: bool,
    forzar: bool,
}

fn leer_opciones(argumentos: &[String]) -> Result<Opciones, String> {
    let mut leidas = Opciones::default();
    for argumento in argumentos {
        match argumento.as_str() {
            "--simular" => leidas.simular = true,
            "--forzar" => leidas.forzar = true,
            nombre if !nombre.starts_with('-') && leidas.receta.is_none() => {
                leidas.receta = Some(nombre.into());
            }
            otro => return Err(format!("no esperaba «{otro}».\n{USO}")),
        }
    }
    Ok(leidas)
}

pub fn ejecutar(argumentos: &[String], raiz: &Path) -> Result<(), String> {
    match argumentos {
        [orden] if orden == "comprobar" => ver_lo_que_hay(raiz),
        [orden, resto @ ..] if orden == "render" => render(&leer_opciones(resto)?, raiz),
        [orden, resto @ ..] if orden == "convertir" => convertir(&leer_opciones(resto)?, raiz),
        _ => Err(format!("a `arte` hay que decirle qué hacer.\n{USO}")),
    }
}

fn ver_lo_que_hay(raiz: &Path) -> Result<(), String> {
    let revision = comprobar::todo(raiz)?;
    sin_problemas(WEB, &revision.errores)?;
    println!(
        "{} imágenes en {WEB}, todas en su manifiesto, con su pareja y con la huella que dice su nombre.",
        revision.imagenes
    );
    Ok(())
}

fn render(opciones: &Opciones, raiz: &Path) -> Result<(), String> {
    for receta in receta::elegir(raiz, opciones.receta.as_deref())? {
        let candidatos = blender::candidatos(
            env::var_os("BLENDER").as_deref(),
            env::var_os("PATH").as_deref(),
            Path::new(blender::PROGRAMAS),
            &receta.blender,
        );
        let blender = blender::elegir(&candidatos, &receta.blender, que_version);
        if let (true, Err(error)) = (opciones.simular, &blender) {
            println!("aviso: {error}");
        }
        let version = blender.as_ref().ok().map(|b| b.version.as_str());
        let pendiente = pendiente::render(raiz, &receta, version)?;
        hacer("el render", &receta, &pendiente, opciones, || {
            let blender = blender?;
            println!("Blender {}: {}", blender.version, blender.ruta.display());
            // Sin `--python-exit-code`, un error de Python acaba con código 0 y el lote parece correcto.
            let mut orden = Command::new(&blender.ruta);
            orden
                .current_dir(raiz)
                .args(["-b", "--factory-startup", "--python-exit-code", "1"])
                .args(["--python", &format!("{GUIONES}/render_lote.py")])
                .args(["--", "--receta", &receta.archivo()]);
            lanzar(&mut orden, &format!("Blender con {}", receta.archivo()))?;
            match receta.maestros_que_faltan(raiz).first() {
                Some(falta) => Err(format!("Blender ha terminado, pero falta {falta}")),
                None => Ok(()),
            }
        })?;
    }
    Ok(())
}

/// Lo que contesta `blender --version`, que es instantáneo.
fn que_version(ruta: &Path) -> Result<String, String> {
    let salida = Command::new(ruta).arg("--version").output();
    let salida = salida.map_err(|e| format!("no se pudo lanzar: {e}"))?;
    Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
}

fn convertir(opciones: &Opciones, raiz: &Path) -> Result<(), String> {
    let de_serie = if cfg!(windows) { "python" } else { "python3" };
    let python = env::var_os("PYTHON").filter(|p| !p.is_empty());
    let python = python.unwrap_or_else(|| de_serie.into());
    for receta in receta::elegir(raiz, opciones.receta.as_deref())? {
        let pendiente = match pendiente::conversion(raiz, &receta) {
            Err(error) if opciones.simular => {
                println!("{error}.");
                continue;
            }
            otro => otro?,
        };
        hacer("la conversión", &receta, &pendiente, opciones, || {
            let guion = format!("{GUIONES}/convertir.py");
            let mut orden = Command::new(&python);
            orden.current_dir(raiz).args([&guion, &receta.archivo()]);
            lanzar(&mut orden, &guion)?;
            let revision = comprobar::carpeta(raiz, &receta.nombre)?;
            sin_problemas(WEB, &revision.errores)
        })?;
    }
    Ok(())
}

/// Dice por qué toca hacerlo y, si no se simula, lo hace y apunta de qué ha salido.
fn hacer(
    que: &str,
    receta: &Receta,
    pendiente: &Pendiente,
    opciones: &Opciones,
    trabajo: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let que = format!("{que} de {}", receta.nombre);
    let mut motivos = pendiente.motivos.clone();
    if opciones.forzar {
        motivos.push("lo pide --forzar".into());
    }
    if motivos.is_empty() {
        println!("{que}: no hace falta, nada ha cambiado.");
        return Ok(());
    }
    let toca = if opciones.simular { "tocaría" } else { "toca" };
    println!("{que}: {toca} porque");
    for motivo in &motivos {
        println!("  - {motivo}");
    }
    if opciones.simular {
        return Ok(());
    }
    pendiente.olvidar()?;
    trabajo()?;
    pendiente.recordar()?;
    println!("{que}: hecho.");
    Ok(())
}
