//! Compilar con el `rustc` del jugador hacia `wasm32-wasip1` (plan 6.10.5).
//!
//! `rustc` directo, sin Cargo: sin dependencias ni `build.rs`. Los argumentos los pone el taller,
//! nunca la interfaz. El entorno va vacío salvo lo imprescindible y el proceso vive dentro de un
//! Job Object de Windows con límites de memoria, de procesos y de tiempo ([`crate::proceso`]).

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::escribano;
use crate::estado::Rustc;
use crate::informe::Diagnostico;
use crate::proceso;
use crate::turnos::Testigo;

/// Límites de la compilación (canon d.17).
pub const TIEMPO_MAXIMO: Duration = Duration::from_secs(20);
pub const MEMORIA_MAXIMA: usize = 1024 * 1024 * 1024;
/// `rustc` lanza el enlazador como proceso hijo: con un límite de 1 fallarían todas.
pub const PROCESOS_MAXIMOS: u32 = 8;

pub struct Compilado {
    pub compila: bool,
    pub diagnosticos: Vec<Diagnostico>,
    /// Vacío si no compila o si solo se ha comprobado.
    pub wasm: Vec<u8>,
    pub ms: u64,
}

/// Por qué no se ha podido ni compilar ni decir qué falla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fallo {
    /// Lo paró quien juega, o llegó otra compilación (`turnos`).
    Parado,
    /// Pasó de [`TIEMPO_MAXIMO`].
    SinTiempo,
    /// Algo del propio taller: no se pudo lanzar `rustc`, crear la carpeta...
    Otro(String),
}

impl std::fmt::Display for Fallo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fallo::Parado => f.write_str("La compilación se ha parado."),
            Fallo::SinTiempo => write!(
                f,
                "La compilación pasó de {} segundos y se ha parado.",
                TIEMPO_MAXIMO.as_secs()
            ),
            Fallo::Otro(detalle) => f.write_str(detalle),
        }
    }
}

impl From<String> for Fallo {
    fn from(detalle: String) -> Fallo {
        Fallo::Otro(detalle)
    }
}

impl From<Fallo> for String {
    fn from(fallo: Fallo) -> String {
        fallo.to_string()
    }
}

/// Un archivo del código del jugador, con su ruta dentro del proyecto: `src/main.rs`,
/// `src/banda.rs`, `src/lib.rs`... (los `[[archivo]]` de un reto, K82).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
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
    /// Solo tipos y préstamos, sin generar el programa (`--emit=metadata`): los avisos mientras se
    /// escribe. Tarda una fracción.
    pub solo_comprobar: bool,
    /// `-W missing_docs`, para la rúbrica del proyecto final.
    pub pedir_documentacion: bool,
    /// Para poder pararla a medias.
    pub testigo: Testigo,
}

/// Compila `codigo` (el del jugador más el arnés) y devuelve el `.wasm` o los diagnósticos.
pub fn compilar(rustc: &Rustc, codigo: &str) -> Result<Compilado, Fallo> {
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
) -> Result<Compilado, Fallo> {
    if !archivos.iter().any(|a| a.ruta == "src/main.rs") {
        return Err(Fallo::Otro("Falta src/main.rs".into()));
    }
    if let Some(mala) = archivos.iter().find(|a| a.modulo().is_none()) {
        return Err(Fallo::Otro(format!(
            "El archivo «{}» no es válido: tiene que ser src/<nombre>.rs",
            mala.ruta
        )));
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
            return Err(Fallo::Otro(format!(
                "Nombre de biblioteca no válido: {nombre}"
            )));
        }
        let mut argumentos = vec!["--crate-name", nombre, "--crate-type", "lib", "src/lib.rs"];
        // Para comprobar el binario basta con los tipos de la biblioteca (`.rmeta`).
        let extension = if opciones.solo_comprobar {
            "rmeta"
        } else {
            "rlib"
        };
        let rlib = format!("lib{nombre}.{extension}");
        if !opciones.solo_comprobar {
            argumentos.extend(["-o", &rlib]);
        }
        let biblioteca = invocar(rustc, carpeta.path(), &argumentos, opciones, limite)?;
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
    ];
    if !opciones.solo_comprobar {
        argumentos.extend(["-o", "golpe.wasm"]);
    }
    argumentos.extend(externo.iter().map(String::as_str));
    let binario = invocar(rustc, carpeta.path(), &argumentos, opciones, limite)?;
    ms += binario.ms;
    diagnosticos.extend(binario.diagnosticos);
    let wasm = if binario.exito && !opciones.solo_comprobar {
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
) -> Result<Invocacion, Fallo> {
    if opciones.testigo.parado() {
        return Err(Fallo::Parado);
    }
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
    if opciones.pedir_documentacion {
        orden.args(["-W", "missing_docs"]);
    }
    if opciones.solo_comprobar {
        // `--out-dir`: que tampoco esto deje nada fuera de la carpeta temporal.
        orden.args(["--emit=metadata", "--out-dir", "."]);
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
    let mut lanzado = proceso::lanzar_limitado(orden, MEMORIA_MAXIMA, PROCESOS_MAXIMOS)
        .map_err(|e| format!("No se pudo lanzar rustc: {e}"))?;

    // Leer la salida de error en otro hilo para que rustc no se bloquee si escribe mucho.
    let mut tuberia = lanzado.hijo.stderr.take().expect("stderr con tubería");
    let lector = std::thread::spawn(move || {
        let mut texto = String::new();
        let _ = tuberia.read_to_string(&mut texto);
        texto
    });

    let estado = loop {
        let estado = lanzado.hijo.try_wait().map_err(|e| e.to_string())?;
        if let Some(estado) = estado {
            break estado;
        }
        let parado = opciones.testigo.parado();
        if parado || Instant::now() > limite {
            let _ = lanzado.hijo.kill();
            let _ = lanzado.hijo.wait();
            return Err(if parado {
                Fallo::Parado
            } else {
                Fallo::SinTiempo
            });
        }
        std::thread::sleep(Duration::from_millis(5));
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
            texto: stderr,
            ..Diagnostico::default()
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
        .map(|mut v| {
            traer_al_proyecto(&mut v);
            let marcas = v
                .get("spans")
                .and_then(|s| s.as_array())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let primario = marcas
                .iter()
                .find(|s| s.get("is_primary") == Some(&true.into()));
            let numero = |campo: &str| {
                let valor = primario.and_then(|s| s.get(campo));
                valor.and_then(|l| l.as_u64()).map(|l| l as u32)
            };
            let linea = numero("line_start");
            let archivo = primario
                .and_then(|s| s.get("file_name"))
                .and_then(|f| f.as_str())
                .map(normalizar_ruta);
            let texto_entero = texto(&v, "rendered");
            let mut partes = escribano::partes(&v, archivo.as_deref().unwrap_or("src/main.rs"));
            escribano::colocar(&texto_entero, &mut partes);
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
                columna: numero("column_start"),
                linea_final: numero("line_end"),
                columna_final: numero("column_end"),
                etiqueta: primario
                    .and_then(|s| s.get("label"))
                    .and_then(|l| l.as_str())
                    .map(String::from),
                texto: texto_entero,
                partes,
                ficha: None,
            }
        })
        .collect()
}

/// Lo que falla dentro de una macro de la biblioteca estándar (`assert_eq!(pista, otra)`), `rustc` lo apunta en el
/// archivo de la macro, que quien juega no ha escrito, y dice aparte en qué línea se ha usado. Aquí solo cuenta esa.
fn traer_al_proyecto(mensaje: &mut serde_json::Value) {
    let marcas = mensaje.get_mut("spans").and_then(|s| s.as_array_mut());
    for marca in marcas.into_iter().flatten() {
        // Una macro puede usar otra: se sube hasta la primera línea del proyecto.
        let mut donde = &*marca;
        while es_de_fuera(donde)
            && let Some(uso) = donde.pointer("/expansion/span")
        {
            donde = uso;
        }
        if es_de_fuera(donde) || std::ptr::eq(donde, marca) {
            continue;
        }
        let donde = donde.clone();
        for campo in [
            "file_name",
            "line_start",
            "line_end",
            "column_start",
            "column_end",
        ] {
            marca[campo] = donde[campo].clone();
        }
    }
    let hijos = mensaje.get_mut("children").and_then(|c| c.as_array_mut());
    for hijo in hijos.into_iter().flatten() {
        traer_al_proyecto(hijo);
    }
}

/// Los archivos del proyecto van con su ruta relativa, `src/main.rs`; los de Rust, con la entera: `/rustc/…/library/…`.
fn es_de_fuera(marca: &serde_json::Value) -> bool {
    let ruta = marca.get("file_name").and_then(|f| f.as_str());
    ruta.is_some_and(|r| r.starts_with(['/', '\\']) || r.get(1..2) == Some(":"))
}

/// Las líneas de las marcas secundarias que están en el mismo archivo del jugador que la marca
/// principal (normalmente `src/main.rs`).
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
