//! Órdenes propias del proyecto (plan maestro 6.3.3). Se lanzan con `cargo xtask <orden>`.
//!
//! - `cargo xtask wasm [--desarrollo] [--superficie-completa]`: compila `nucleo-web` y `laminas-web`
//!   a WebAssembly, genera su envoltura JavaScript y sus tipos TypeScript en
//!   `app/src/lib/nucleo/generado/`, enseña cuánto pesan y escribe lo demás que la interfaz necesita para
//!   compilarse y probarse: el JSON del contenido y el código de «Ver cómo está hecho».
//! - `cargo xtask web [--perfil publicacion|desarrollo] [--con-datos-de-uso] [--escritorio]`: la web entera, en
//!   una sola orden: WASM, contenido, interfaz y presupuesto (plan 6.3.3). Ver `orden_web`.
//! - `cargo xtask medir`: compila los WASM de publicación (el núcleo, también con la superficie
//!   completa) y compara su peso comprimido con su presupuesto. También escribe el JSON.
//! - `cargo xtask contenido [--verificar] [--regenerar] [--publicacion]`: valida `contenido/` y lo
//!   compila a JSON; con `--verificar`, contrasta cada reto con el `rustc` real (plan 6.8), y con
//!   `--publicacion`, deja fuera lo que está a medias (plan 7.8.1). Lo que no ha cambiado sale de una
//!   caché, salvo con `--regenerar`. Ver `xtask::contenido`.
//! - `cargo xtask contenido diferencias`: qué ha cambiado en las instantáneas que esperan revisión.
//! - `cargo xtask reto nuevo|probar|jugar|vista`, `plantilla ver`, `guion tabla`, `fichas faltan` y
//!   `cobertura`: para escribir retos (plan 6.8.9). Ver `orden_autoria`.
//! - `cargo xtask datos informe|exportar|retencion|purgar` y `diario analizar`: qué dicen los datos de uso
//!   y tus sesiones de prueba (plan 6.11.6 y 7.6.8). Ver `orden_datos`.
//! - `cargo xtask esquema`: genera los esquemas JSON del contenido en `contenido/esquema/`.
//! - `cargo xtask tokens [--comprobar]`: genera `app/src/lib/tema/tokens.css` desde `tokens.toml` y
//!   comprueba los contrastes declarados (plan 6.5.8). Ver `xtask::tokens`.
//! - `cargo xtask sonidos [--comprobar]`: genera `app/src/lib/audio/sonidos.ts` desde
//!   `contenido/sonidos.toml` (plan 5.13.3). Ver `xtask::sonidos`.
//! - `cargo xtask arte render|convertir|comprobar`: renderiza las recetas con Blender, pasa los renders a la
//!   web y comprueba lo que hay en ella (plan 5.10.9). Ver `orden_arte` y `xtask::arte`.
//! - `cargo xtask creditos [--comprobar] [--publicacion]`: comprueba que todo lo que se publica está en
//!   `arte/CREDITOS.toml` con una licencia que se acepta, y genera los créditos (plan 5.13.9). Ver
//!   `xtask::creditos`.
//! - `cargo xtask presupuesto [--con-datos-de-uso]`: comprueba que la web ya compilada (`app/build`) cabe
//!   en sus presupuestos y que los datos de uso solo están si se pidieron. Ver `xtask::presupuesto`.
//! - `cargo xtask version [X.Y.Z]`: dice la versión del juego o la cambia en todas partes (plan 7.8.4).
//! - `cargo xtask fuentes`: comprueba que las fuentes `woff2` de `app/static/fuentes/` caben en su
//!   presupuesto (plan 6.12.1, spike S11). Ver `orden_fuentes`.
//!
//! **Rust que se ve aquí:** `main` es un `match` sobre la primera palabra (parada 8). Cada orden
//! devuelve un `Result`, y solo aquí se decide qué hacer con un error: decirlo y terminar con un
//! código que no es 0 (parada 11).

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use xtask::contenido::json::Perfil;
use xtask::peso::{con_brotli, kb};
use xtask::{como_esta_hecho, presupuesto, version};

mod orden_arte;
mod orden_autoria;
mod orden_contenido;
mod orden_creditos;
mod orden_datos;
mod orden_fuentes;
mod orden_sonidos;
mod orden_tokens;
mod orden_web;
mod reto_vista;
mod tipos_taller;

fn main() -> ExitCode {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let resultado = match argumentos.first().map(String::as_str) {
        Some("wasm") => {
            let desarrollo = argumentos.iter().any(|a| a == "--desarrollo");
            let completa = argumentos.iter().any(|a| a == "--superficie-completa");
            orden_wasm(desarrollo, completa)
                .and_then(|_| orden_contenido::solo_json(&raiz(), Perfil::Desarrollo))
        }
        Some("web") => orden_web::ejecutar(&argumentos[1..], &raiz()),
        Some("medir") => {
            orden_medir().and_then(|()| orden_contenido::solo_json(&raiz(), Perfil::Desarrollo))
        }
        Some("contenido") => orden_contenido::ejecutar(&argumentos[1..], &raiz()),
        Some("reto" | "plantilla" | "guion" | "fichas" | "cobertura") => {
            orden_autoria::ejecutar(&argumentos, &raiz())
        }
        Some("datos" | "diario") => orden_datos::ejecutar(&argumentos, &raiz()),
        Some("esquema") => orden_contenido::esquema(&raiz()),
        Some("tokens") => orden_tokens::ejecutar(&argumentos[1..], &raiz()),
        Some("sonidos") => orden_sonidos::ejecutar(&argumentos[1..], &raiz()),
        Some("arte") => orden_arte::ejecutar(&argumentos[1..], &raiz()),
        Some("creditos") => orden_creditos::ejecutar(&argumentos[1..], &raiz()),
        Some("presupuesto") => orden_presupuesto(&argumentos[1..]),
        Some("version") => orden_version(&argumentos[1..]),
        Some("fuentes") => orden_fuentes::ejecutar(&argumentos[1..], &raiz()),
        _ => {
            eprintln!("Uso: cargo xtask wasm [--desarrollo] [--superficie-completa]");
            eprintln!("{}", orden_web::USO.replace("Uso: ", "     "));
            eprintln!("     cargo xtask medir");
            eprintln!(
                "     cargo xtask contenido [--verificar] [--publicacion] [--aceptar] [--regenerar] [--hilos N] [--raiz CARPETA] [--sin-instantaneas]"
            );
            eprintln!("     cargo xtask contenido diferencias");
            eprintln!("{}", orden_autoria::USO.replace("Uso: ", "     "));
            eprintln!("{}", orden_datos::USO.replace("Uso: ", "     "));
            eprintln!("     cargo xtask esquema");
            eprintln!("     cargo xtask tokens [--comprobar]");
            eprintln!("     cargo xtask sonidos [--comprobar]");
            eprintln!("{}", orden_arte::USO.replace("Uso: ", "     "));
            eprintln!("     cargo xtask creditos [--comprobar] [--publicacion]");
            eprintln!("     cargo xtask fuentes");
            eprintln!("     cargo xtask presupuesto [--con-datos-de-uso]");
            eprintln!("     cargo xtask version [X.Y.Z]");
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

/// Uno de los dos WASM de la web.
struct Modulo {
    paquete: &'static str,
    /// Cómo se llaman sus archivos en `app/src/lib/nucleo/generado/`.
    nombre: &'static str,
    /// Lo que puede pesar con brotli (plan 6.12.1).
    presupuesto: u64,
}

/// Lo que hace falta para jugar: se descarga durante la portada.
const NUCLEO: Modulo = Modulo {
    paquete: "nucleo-web",
    nombre: "nucleo",
    presupuesto: 200 * 1024,
};

/// El motor de las láminas y de los minijuegos: se descarga con la primera lámina.
const LAMINAS: Modulo = Modulo {
    paquete: "laminas-web",
    nombre: "laminas",
    presupuesto: 120 * 1024,
};

/// Dónde van el JavaScript y los tipos generados. No se versionan.
const GENERADO: &str = "app/src/lib/nucleo/generado";

/// Compila los dos WASM, genera su JavaScript y sus tipos, y dice lo que pesan. Los tipos del taller van
/// al lado, aunque no sean de ningún WASM.
fn orden_wasm(desarrollo: bool, completa: bool) -> Result<[Medida; 2], String> {
    let medidas = [
        compilar_wasm(&NUCLEO, desarrollo, completa)?,
        compilar_wasm(&LAMINAS, desarrollo, false)?,
    ];
    let generado = raiz().join(GENERADO);
    tipos_taller::escribir(&generado)?;
    como_esta_hecho::escribir(&raiz(), &generado)?;
    Ok(medidas)
}

/// Compila uno, ejecuta wasm-bindgen y devuelve lo que pesa el `.wasm` final.
fn compilar_wasm(modulo: &Modulo, desarrollo: bool, completa: bool) -> Result<Medida, String> {
    let raiz = raiz();
    let perfil = if desarrollo { "dev" } else { "wasm" };
    let carpeta_perfil = if desarrollo { "debug" } else { "wasm" };
    let inicio = Instant::now();
    let Modulo {
        paquete, nombre, ..
    } = modulo;

    let mut cargo = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.current_dir(&raiz).args([
        "build",
        "--package",
        paquete,
        "--target",
        "wasm32-unknown-unknown",
        "--profile",
        perfil,
    ]);
    if completa {
        cargo.args(["--features", "superficie-completa"]);
    }
    ejecutar(&mut cargo, &format!("cargo build de {paquete}"))?;

    let wasm = raiz
        .join("target/wasm32-unknown-unknown")
        .join(carpeta_perfil)
        .join(format!("{}.wasm", paquete.replace('-', "_")));
    let salida = raiz.join(GENERADO);
    fs::create_dir_all(&salida)
        .map_err(|e| format!("no se pudo crear {}: {e}", salida.display()))?;
    let mut bindgen = Command::new("wasm-bindgen");
    bindgen
        .current_dir(&raiz)
        .arg(&wasm)
        .args(["--target", "web", "--out-name", nombre, "--out-dir"])
        .arg(&salida);
    if !desarrollo {
        // Los nombres de las funciones son casi la mitad del archivo y solo sirven para leer mejor la
        // pila de un pánico. En desarrollo se quedan.
        bindgen.args(["--remove-producers-section", "--remove-name-section"]);
    }
    ejecutar(
        &mut bindgen,
        "wasm-bindgen (instálalo con: cargo install wasm-bindgen-cli --version 0.2.130 --locked)",
    )?;

    comprobar_tipos(&salida.join(format!("{nombre}.d.ts")))?;

    let final_wasm = salida.join(format!("{nombre}_bg.wasm"));
    let ruta = final_wasm
        .strip_prefix(&raiz)
        .unwrap_or(&final_wasm)
        .display()
        .to_string()
        .replace('\\', "/");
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

/// Mide los WASM de publicación, y el núcleo también con la superficie completa. Deja generados los
/// normales.
fn orden_medir() -> Result<(), String> {
    let completa = compilar_wasm(&NUCLEO, false, true)?;
    let [nucleo, laminas] = orden_wasm(false, false)?;
    println!();
    println!("| WASM de publicación | Sin comprimir | Brotli | Presupuesto |");
    println!("|---|---|---|---|");
    let mut pesados = Vec::new();
    for (nombre, medida, modulo) in [
        ("Núcleo", &nucleo, &NUCLEO),
        ("Núcleo, con la superficie completa", &completa, &NUCLEO),
        ("Láminas y minijuegos (diferido)", &laminas, &LAMINAS),
    ] {
        let dentro = medida.brotli <= modulo.presupuesto;
        println!(
            "| {nombre} | {} | {} | {} de {} |",
            kb(medida.bytes),
            kb(medida.brotli),
            if dentro { "dentro" } else { "SUPERADO" },
            kb(modulo.presupuesto),
        );
        // La superficie completa es solo una vigilancia: no se publica.
        if !dentro && !std::ptr::eq(medida, &completa) {
            pesados.push(format!(
                "{} pasa de {} con brotli",
                modulo.paquete,
                kb(modulo.presupuesto)
            ));
        }
    }
    match pesados.as_slice() {
        [] => Ok(()),
        _ => Err(pesados.join("; ")),
    }
}

fn orden_presupuesto(argumentos: &[String]) -> Result<(), String> {
    let con_datos_de_uso = match argumentos {
        [] => false,
        [opcion] if opcion == "--con-datos-de-uso" => true,
        _ => return Err("solo admite --con-datos-de-uso".into()),
    };
    comprobar_presupuesto(con_datos_de_uso)
}

/// Lo que pesa la web ya compilada (`npm run build`).
fn comprobar_presupuesto(con_datos_de_uso: bool) -> Result<(), String> {
    let revision = presupuesto::revisar(&raiz().join("app"), con_datos_de_uso)?;
    print!("{}", revision.tabla());
    match &revision.fallos()[..] {
        [] => Ok(()),
        fallos => Err(fallos.join("\nerror: ")),
    }
}

/// Dice la versión o la cambia. `Cargo.lock` la repite, así que se pone al día con ella.
fn orden_version(argumentos: &[String]) -> Result<(), String> {
    let archivo = raiz().join("Cargo.toml");
    let cargo = fs::read_to_string(&archivo)
        .map_err(|e| format!("no se pudo leer {}: {e}", archivo.display()))?;
    let nueva = match argumentos {
        [] => {
            println!("{}", version::leer(&cargo)?);
            return Ok(());
        }
        [nueva] => nueva.parse()?,
        _ => return Err("solo admite una versión, como 0.2.0".into()),
    };
    let cambiado = version::poner(&cargo, nueva)?;
    fs::write(&archivo, cambiado)
        .map_err(|e| format!("no se pudo escribir {}: {e}", archivo.display()))?;
    let mut cargo = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo
        .current_dir(raiz())
        .args(["update", "--workspace", "--offline", "--quiet"]);
    ejecutar(&mut cargo, "cargo update --workspace")?;
    println!(
        "El juego pasa a la versión {nueva}. Lo siguiente: la PR y, ya en main, la etiqueta v{nueva}."
    );
    Ok(())
}

/// Dos tipos de Rust con el mismo nombre, cada uno en su módulo, chocan al pasar a TypeScript, que
/// solo tiene un sitio para todos. Allí no se ve: con `skipLibCheck` nadie revisa los `.d.ts`.
fn comprobar_tipos(archivo: &Path) -> Result<(), String> {
    let texto = fs::read_to_string(archivo)
        .map_err(|e| format!("no se pudo leer {}: {e}", archivo.display()))?;
    let mut vistos = BTreeSet::new();
    let repetido = texto
        .lines()
        .filter_map(|l| {
            l.strip_prefix("export type ")
                .or_else(|| l.strip_prefix("export interface "))
        })
        .filter_map(|l| l.split([' ', '<', '=']).next())
        .find(|nombre| !vistos.insert(*nombre));
    match repetido {
        Some(nombre) => Err(format!(
            "hay dos tipos que se llaman «{nombre}» en TypeScript: cambia el nombre de uno en Rust"
        )),
        None => Ok(()),
    }
}

fn medir(archivo: &Path) -> Result<Medida, String> {
    let datos =
        fs::read(archivo).map_err(|e| format!("no se pudo leer {}: {e}", archivo.display()))?;
    Ok(Medida {
        bytes: datos.len() as u64,
        brotli: con_brotli(&datos)?,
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
