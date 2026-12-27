//! Compilar y ejecutar un programa de un reto con el `rustc` real (plan 6.8.3).
//!
//! - **En el taller** (`wasm32-wasip1` + wasmtime, con el código del crate `taller`): es lo que verá
//!   el jugador de escritorio, con los mismos límites. De aquí salen los diagnósticos y la salida.
//! - **En nativo**, tres veces: es lo que verá el jugador en su terminal con `cargo run`. Sirve para
//!   comprobar que la salida no cambia entre ejecuciones (un `HashMap` recorrido en orden) y que el
//!   taller imprime lo mismo que la terminal. En el taller el azar está fijado, así que repetir allí
//!   no demostraría nada.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use nucleo::contenido::{ClaseParte, ParteFicha};
use serde::{Deserialize, Serialize};
use taller::compilar::{Archivo, Opciones, compilar_archivos};
use taller::ejecutar::Ejecutor;
use taller::{Capacidades, Diagnostico, FinPrograma, Rustc};

use super::cache::Cache;
use super::fuente::RetoFuente;

/// Topes de la ejecución nativa (6.8.3): 5 s y 64 KB de salida.
const TIEMPO_NATIVO: Duration = Duration::from_secs(5);
const SALIDA_MAXIMA: usize = 64 * 1024;
/// Cuántas veces se ejecuta en nativo para comprobar que es determinista.
pub const EJECUCIONES_NATIVAS: usize = 3;

/// Lo necesario para compilar y ejecutar: el `rustc` fijado, wasmtime y `rustfmt`.
pub struct Entorno {
    pub rustc: Rustc,
    pub ejecutor: Ejecutor,
    pub rustfmt: Option<PathBuf>,
    /// Lo que ya se comprobó y no ha cambiado.
    pub cache: Cache,
}

/// Un diagnóstico de `rustc` listo para guardar: sin rutas de este equipo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diag {
    pub nivel: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codigo: Option<String>,
    pub mensaje: String,
    /// Si no es de `src/main.rs`, el archivo al que se refiere `linea`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archivo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linea: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columna: Option<u32>,
    /// El mensaje tal cual lo imprime `rustc` en la terminal.
    pub texto: String,
    /// Lo que pone junto a cada marca y cada `help:` y `note:`, sin traducir. La primera línea no está:
    /// es `mensaje`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub partes: Vec<ParteFicha>,
    /// Las líneas de las marcas `---`, para compararlas con las de las láminas. No se guardan.
    #[serde(skip)]
    pub relacionadas: Vec<u32>,
}

impl Diag {
    /// El código para comparar con lo declarado: el de `rustc`, o `sintaxis` si no tiene.
    pub fn codigo_o_sintaxis(&self) -> String {
        self.codigo
            .clone()
            .unwrap_or_else(|| "sintaxis".to_string())
    }

    pub fn es_error(&self) -> bool {
        self.nivel == "error"
    }

    pub fn es_aviso(&self) -> bool {
        self.nivel == "warning"
    }
}

/// Lo que pasó de verdad con un programa.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hecho {
    pub compila: bool,
    pub diagnosticos: Vec<Diag>,
    /// La ejecución en el taller, si compiló y hacía falta ejecutarlo.
    pub taller: Option<Corrida>,
    /// Las ejecuciones nativas, si hacían falta.
    pub nativo: Vec<Corrida>,
    /// Si no se pudo ni intentar (no arranca `rustc`, falla el enlazador nativo...).
    pub fallo: Option<String>,
}

/// Un resultado en la caché, con lo que las instantáneas no guardan.
#[derive(Serialize, Deserialize)]
struct Guardado {
    hecho: Hecho,
    relacionadas: Vec<Vec<u32>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Corrida {
    pub salida: String,
    pub fin: FinPrograma,
}

/// Qué hay que hacer con un programa.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Encargo {
    pub ejecutar: bool,
    pub nativo: bool,
}

/// Un programa entero: `src/main.rs` y los archivos que lo acompañan, si los tiene (`[[archivo]]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Programa {
    /// Pares de ruta y código.
    archivos: Vec<(String, String)>,
    /// El nombre de la biblioteca de `src/lib.rs`.
    biblioteca: String,
    /// Los archivos que lee al ejecutarse, sin compilar: `radio.txt`.
    datos: BTreeMap<String, String>,
    /// Sus variables de entorno.
    entorno: BTreeMap<String, String>,
}

/// Cómo se llaman el binario y, si el reto no dice otra cosa, la biblioteca.
const NOMBRE: &str = "golpe";

impl Programa {
    /// Un `src/main.rs` y nada más.
    pub fn suelto(codigo: String) -> Programa {
        Programa {
            archivos: vec![("src/main.rs".into(), codigo)],
            biblioteca: NOMBRE.into(),
            datos: BTreeMap::new(),
            entorno: BTreeMap::new(),
        }
    }

    /// Pares de ruta y código, con su `src/main.rs`.
    pub fn con(archivos: Vec<(String, String)>, biblioteca: Option<&str>) -> Programa {
        Programa {
            archivos,
            biblioteca: biblioteca.unwrap_or(NOMBRE).into(),
            datos: BTreeMap::new(),
            entorno: BTreeMap::new(),
        }
    }

    /// El mismo programa, con lo que ve al ejecutarse.
    pub fn que_ve(self, capacidades: &Capacidades) -> Programa {
        Programa {
            datos: capacidades.archivos.clone(),
            entorno: capacidades.entorno.clone(),
            ..self
        }
    }

    /// `codigo` con los archivos que acompañan al reto.
    pub fn del_reto(f: &RetoFuente, codigo: String) -> Programa {
        let mut programa = Programa::suelto(codigo);
        for archivo in f.archivo.iter().filter(|a| a.es_codigo()) {
            programa
                .archivos
                .push((archivo.ruta.clone(), archivo.contenido.clone()));
            if let Some(nombre) = &archivo.biblioteca {
                programa.biblioteca = nombre.clone();
            }
        }
        for archivo in f.archivo.iter().filter(|a| a.es_de_datos()) {
            let (nombre, texto) = (archivo.ruta.clone(), archivo.contenido.clone());
            programa.datos.insert(nombre, texto);
        }
        if let Some(verificacion) = &f.verificacion {
            programa.entorno.clone_from(&verificacion.entorno);
        }
        programa
    }

    fn tiene_biblioteca(&self) -> bool {
        self.archivos.iter().any(|(ruta, _)| ruta == "src/lib.rs")
    }
}

/// Compila el programa en el taller y, si hace falta, lo ejecuta allí y en nativo. Si ya se hizo antes
/// y no ha cambiado nada, sale de la caché.
pub fn compilar_y_ejecutar(
    entorno: &Entorno,
    programa: &Programa,
    entrada: &str,
    argumentos: &[String],
    encargo: Encargo,
) -> Hecho {
    let guardado = entorno.cache.recordar(
        &(programa, entrada, argumentos, encargo),
        |g: &Guardado| g.hecho.es_fiable(encargo),
        || {
            let hecho = de_verdad(entorno, programa, entrada, argumentos, encargo);
            let relacionadas = hecho
                .diagnosticos
                .iter()
                .map(|d| d.relacionadas.clone())
                .collect();
            Guardado {
                hecho,
                relacionadas,
            }
        },
    );
    let mut hecho = guardado.hecho;
    for (diagnostico, lineas) in hecho.diagnosticos.iter_mut().zip(guardado.relacionadas) {
        diagnostico.relacionadas = lineas;
    }
    hecho
}

fn de_verdad(
    entorno: &Entorno,
    programa: &Programa,
    entrada: &str,
    argumentos: &[String],
    encargo: Encargo,
) -> Hecho {
    let archivos: Vec<Archivo> = programa
        .archivos
        .iter()
        .map(|(ruta, codigo)| Archivo::new(ruta, codigo))
        .collect();
    let opciones = Opciones {
        biblioteca: Some(programa.biblioteca.clone()),
        ..Opciones::default()
    };
    let compilado = match compilar_archivos(&entorno.rustc, &archivos, &opciones) {
        Ok(compilado) => compilado,
        Err(error) => return Hecho::fallido(error.to_string()),
    };
    let diagnosticos: Vec<Diag> = compilado.diagnosticos.iter().map(normalizar).collect();
    let mut hecho = Hecho {
        compila: compilado.compila,
        diagnosticos,
        taller: None,
        nativo: Vec::new(),
        fallo: None,
    };
    if !compilado.compila || !encargo.ejecutar {
        return hecho;
    }
    let modulo = match entorno.ejecutor.cargar(&compilado.wasm) {
        Ok(modulo) => modulo,
        Err(error) => {
            hecho.fallo = Some(error);
            return hecho;
        }
    };
    let ve = Capacidades {
        archivos: programa.datos.clone(),
        entorno: programa.entorno.clone(),
    };
    let ejecucion = entorno
        .ejecutor
        .ejecutar_programa_con(&modulo, entrada, argumentos, &ve);
    let termino = matches!(
        ejecucion.fin,
        FinPrograma::Termina | FinPrograma::Codigo { .. } | FinPrograma::Panico { .. }
    );
    hecho.taller = Some(Corrida {
        salida: ejecucion.salida,
        fin: ejecucion.fin,
    });
    // Si en el taller no terminó (bucle sin fin, pila...), en nativo tampoco: no se espera 5 s.
    if encargo.nativo && termino {
        match ejecutar_nativo(&entorno.rustc, programa, entrada, argumentos, DEPURACION) {
            Ok(corridas) => hecho.nativo = corridas,
            Err(error) => hecho.fallo = Some(error),
        }
    }
    hecho
}

/// Un programa suelto con `cargo run --release`: lo que dice `rustc` sale del taller, como siempre, pero
/// se ejecuta en nativo y optimizado, porque el taller lleva siempre puestas las comprobaciones.
pub fn ejecutar_optimizado(entorno: &Entorno, codigo: &str) -> Hecho {
    let programa = Programa::suelto(codigo.into());
    let encargo = Encargo {
        ejecutar: false,
        nativo: false,
    };
    let mut hecho = compilar_y_ejecutar(entorno, &programa, "", &[], encargo);
    if !hecho.compila {
        return hecho;
    }
    let corridas = entorno.cache.recordar(
        &("optimizado", codigo),
        |corridas: &Result<Vec<Corrida>, String>| {
            let bien = |c: &[Corrida]| c.iter().all(|c| c.fin != FinPrograma::SinTiempo);
            corridas.as_ref().is_ok_and(|c| bien(c))
        },
        || ejecutar_nativo(&entorno.rustc, &programa, "", &[], OPTIMIZADO),
    );
    match corridas {
        Ok(corridas) => {
            hecho.taller = corridas.first().cloned();
            hecho.nativo = corridas;
        }
        Err(error) => hecho.fallo = Some(error),
    }
    hecho
}

impl Hecho {
    /// ¿Saldría lo mismo otra vez? Ni un fallo del equipo ni un programa bueno que esta vez no llegó a
    /// tiempo se guardan en la caché.
    fn es_fiable(&self, encargo: Encargo) -> bool {
        let corridas = self.taller.iter().chain(&self.nativo);
        let sin_tiempo = corridas
            .into_iter()
            .any(|c| c.fin == FinPrograma::SinTiempo);
        self.fallo.is_none() && !(encargo.nativo && sin_tiempo)
    }

    fn fallido(error: String) -> Hecho {
        Hecho {
            compila: false,
            diagnosticos: Vec::new(),
            taller: None,
            nativo: Vec::new(),
            fallo: Some(error),
        }
    }
}

/// Quita del texto de `rustc` lo que depende del equipo: las rutas de la biblioteca estándar
/// (`/rustc/<hash>/library/...` o la carpeta de `rust-src`) y las barras de Windows (6.8.5).
pub fn normalizar(d: &Diagnostico) -> Diag {
    Diag {
        nivel: d.nivel.clone(),
        codigo: d.codigo.clone(),
        mensaje: d.mensaje.clone(),
        archivo: d
            .archivo
            .as_deref()
            .map(normalizar_texto)
            .filter(|a| a != "src/main.rs"),
        linea: d.linea,
        columna: d.columna,
        texto: normalizar_texto(&d.texto),
        partes: d
            .partes
            .iter()
            .filter(|p| p.clase != ClaseParte::Mensaje)
            .map(|p| ParteFicha {
                original: normalizar_texto(&p.original),
                archivo: p.archivo.as_deref().map(normalizar_texto),
                // Cambia con cada ruta normalizada: se busca al traducir.
                en: None,
                ..p.clone()
            })
            .collect(),
        relacionadas: d.relacionadas.clone(),
    }
}

pub fn normalizar_texto(texto: &str) -> String {
    let biblioteca = regex::Regex::new(
        r"(?:/rustc/[0-9a-f]+/|[A-Za-z]:[\\/][^ \n]*?[\\/]rustlib[\\/]src[\\/]rust[\\/]|/[^ \n]*?/rustlib/src/rust/)library[\\/]([^ \n:]*)",
    )
    .expect("patrón válido");
    let texto = biblioteca.replace_all(texto, |c: &regex::Captures| {
        format!("<biblioteca estándar de Rust>/{}", c[1].replace('\\', "/"))
    });
    // En Windows, el archivo que busca un `mod` sale con su barra: `src\tienda.rs`.
    let propias = regex::Regex::new(r"\bsrc(?:\\\w+)+\.rs\b").expect("patrón válido");
    propias
        .replace_all(texto.trim_end(), |c: &regex::Captures| {
            c[0].replace('\\', "/")
        })
        .into_owned()
}

/// Las opciones de `cargo run` y las de `cargo run --release`.
const DEPURACION: &[&str] = &["-C", "debug-assertions=on", "-C", "overflow-checks=on"];
const OPTIMIZADO: &[&str] = &["-C", "opt-level=3"];

/// Compila en nativo (`rustc` para este equipo) y ejecuta tres veces con 5 s de tope.
fn ejecutar_nativo(
    rustc: &Rustc,
    programa: &Programa,
    entrada: &str,
    argumentos: &[String],
    modo: &[&str],
) -> Result<Vec<Corrida>, String> {
    let carpeta = tempfile::Builder::new()
        .prefix("revientacajas-contenido-")
        .tempdir()
        .map_err(|e| format!("no se pudo crear la carpeta temporal: {e}"))?;
    std::fs::create_dir(carpeta.path().join("src")).map_err(|e| e.to_string())?;
    let codigos = programa
        .archivos
        .iter()
        .map(|(ruta, codigo)| (ruta, codigo));
    for (ruta, texto) in codigos.chain(&programa.datos) {
        std::fs::write(carpeta.path().join(ruta), texto).map_err(|e| e.to_string())?;
    }

    // Primero la biblioteca, si la hay, y después el binario, que la usa: como Cargo.
    let mut externo = Vec::new();
    if programa.tiene_biblioteca() {
        let nombre = &programa.biblioteca;
        let rlib = format!("lib{nombre}.rlib");
        compilar_nativo(
            rustc,
            carpeta.path(),
            modo,
            &[
                "--crate-type",
                "lib",
                "--crate-name",
                nombre,
                "src/lib.rs",
                "-o",
                &rlib,
            ],
        )?;
        externo = vec!["--extern".to_string(), format!("{nombre}={rlib}")];
    }
    let ejecutable = format!("{NOMBRE}{}", std::env::consts::EXE_SUFFIX);
    let mut argumentos_rustc = vec![
        "--crate-type",
        "bin",
        "--crate-name",
        NOMBRE,
        "src/main.rs",
        "-o",
        &ejecutable,
    ];
    argumentos_rustc.extend(externo.iter().map(String::as_str));
    compilar_nativo(rustc, carpeta.path(), modo, &argumentos_rustc)?;
    (0..EJECUCIONES_NATIVAS)
        .map(|_| {
            una_ejecucion(
                &carpeta.path().join(&ejecutable),
                carpeta.path(),
                &programa.entorno,
                entrada,
                argumentos,
            )
        })
        .collect()
}

/// Una llamada a `rustc` con las opciones fijas de 6.8.3 y las que se le pasan.
fn compilar_nativo(
    rustc: &Rustc,
    carpeta: &Path,
    modo: &[&str],
    argumentos: &[&str],
) -> Result<(), String> {
    let salida = Command::new(&rustc.ruta)
        .current_dir(carpeta)
        .args([
            "--edition",
            "2024",
            "--error-format=json",
            "--color",
            "never",
        ])
        .args(modo)
        .args(argumentos)
        .env_remove("RUSTC_BOOTSTRAP")
        .output()
        .map_err(|e| format!("no se pudo lanzar rustc en nativo: {e}"))?;
    if salida.status.success() {
        return Ok(());
    }
    Err(format!(
        "compila en el taller (wasm32-wasip1) pero no en nativo. ¿Falta el enlazador (Visual Studio Build Tools en Windows, cc en Linux)? {}",
        String::from_utf8_lossy(&salida.stderr)
            .lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .filter_map(|v| v.get("message").and_then(|m| m.as_str()).map(String::from))
            .collect::<Vec<_>>()
            .join(" / ")
    ))
}

fn una_ejecucion(
    ejecutable: &Path,
    carpeta: &Path,
    entorno: &BTreeMap<String, String>,
    entrada: &str,
    argumentos: &[String],
) -> Result<Corrida, String> {
    let mut hijo = Command::new(ejecutable)
        .current_dir(carpeta)
        .args(argumentos)
        .env_remove("RUST_BACKTRACE")
        .envs(entorno)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("no se pudo ejecutar el programa nativo: {e}"))?;
    if let Some(mut stdin) = hijo.stdin.take() {
        let _ = stdin.write_all(entrada.as_bytes());
    }
    let leer_hasta = |mut tuberia: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut datos = Vec::new();
            let mut trozo = [0u8; 8192];
            // Se sigue leyendo aunque se pase del tope, sin guardar, para que el programa no se
            // quede bloqueado escribiendo en una tubería llena.
            while let Ok(n) = tuberia.read(&mut trozo) {
                if n == 0 {
                    break;
                }
                if datos.len() <= SALIDA_MAXIMA {
                    datos.extend_from_slice(&trozo[..n]);
                }
            }
            datos
        })
    };
    let lector_salida = leer_hasta(Box::new(hijo.stdout.take().expect("stdout con tubería")));
    let lector_errores = leer_hasta(Box::new(hijo.stderr.take().expect("stderr con tubería")));
    let inicio = Instant::now();
    let estado = loop {
        if let Some(estado) = hijo.try_wait().map_err(|e| e.to_string())? {
            break Some(estado);
        }
        if inicio.elapsed() > TIEMPO_NATIVO {
            let _ = hijo.kill();
            let _ = hijo.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let salida = lector_salida.join().unwrap_or_default();
    let errores = String::from_utf8_lossy(&lector_errores.join().unwrap_or_default()).into_owned();
    let llena = salida.len() > SALIDA_MAXIMA;
    let salida = String::from_utf8_lossy(&salida[..salida.len().min(SALIDA_MAXIMA)]).into_owned();
    let fin = match estado {
        None => FinPrograma::SinTiempo,
        Some(_) if llena => FinPrograma::SalidaDemasiadoLarga,
        Some(estado) if estado.success() => FinPrograma::Termina,
        Some(estado) => {
            if errores.contains("has overflowed its stack") {
                FinPrograma::PilaAgotada
            } else if errores.contains("memory allocation of") {
                FinPrograma::SinMemoria
            } else if let Some((mensaje, linea)) = panico_nativo(&errores) {
                FinPrograma::Panico {
                    mensaje,
                    linea,
                    archivo: None,
                }
            } else {
                FinPrograma::Codigo {
                    codigo: estado.code().unwrap_or(-1),
                }
            }
        }
    };
    Ok(Corrida { salida, fin })
}

/// `thread 'main' (16456) panicked at src/main.rs:5:18:\nmensaje` → (mensaje, línea). El número
/// del hilo cambia en cada ejecución y no se guarda (6.7.2).
pub fn panico_nativo(errores: &str) -> Option<(String, Option<u32>)> {
    let inicio = errores.find("panicked at ")?;
    let tras = &errores[inicio + "panicked at ".len()..];
    let (lugar, resto) = tras.split_once('\n').unwrap_or((tras, ""));
    let linea = lugar
        .trim_end_matches(':')
        .rsplit(':')
        .nth(1)
        .and_then(|l| l.parse().ok());
    let mensaje = resto
        .lines()
        .take_while(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
        .collect::<Vec<_>>()
        .join("\n");
    Some((mensaje.trim().to_string(), linea))
}

/// Pasa el código por `rustfmt` con `max_width = 72` y edición 2024 (6.6.3). Devuelve el código
/// formateado; si coincide con el original, el formato es correcto.
pub fn formatear(rustfmt: &Path, codigo: &str) -> Result<String, String> {
    let mut hijo = Command::new(rustfmt)
        .args([
            "--edition",
            "2024",
            "--config",
            "max_width=72",
            "--emit",
            "stdout",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("no se pudo lanzar rustfmt: {e}"))?;
    hijo.stdin
        .take()
        .expect("stdin con tubería")
        .write_all(codigo.as_bytes())
        .map_err(|e| e.to_string())?;
    let salida = hijo.wait_with_output().map_err(|e| e.to_string())?;
    if !salida.status.success() {
        return Err(String::from_utf8_lossy(&salida.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn normaliza_las_rutas_de_la_biblioteca() {
        let texto = "note: required by a bound\n  --> /rustc/0ef1bc386/library/core/src/str/mod.rs:2776:4\n  --> C:\\Users\\x\\.rustup\\toolchains\\1.100.0\\lib\\rustlib\\src\\rust\\library\\core\\src\\str\\mod.rs:1:1";
        let limpio = normalizar_texto(texto);
        assert!(
            limpio.contains("--> <biblioteca estándar de Rust>/core/src/str/mod.rs:2776:4"),
            "{limpio}"
        );
        assert!(
            limpio.contains("--> <biblioteca estándar de Rust>/core/src/str/mod.rs:1:1"),
            "{limpio}"
        );
    }

    #[test]
    fn las_rutas_propias_salen_igual_en_windows_que_en_linux() {
        assert_eq!(
            normalizar_texto("source file src\\tienda.rs, or src\\caja\\llave.rs"),
            "source file src/tienda.rs, or src/caja/llave.rs"
        );
        assert_eq!(normalizar_texto("src/main.rs:1:5"), "src/main.rs:1:5");
    }

    #[test]
    fn lee_un_panico_nativo_sin_el_numero_de_hilo() {
        let errores = "thread 'main' (16456) panicked at src/main.rs:5:18:\nindex out of bounds: the len is 3 but the index is 3\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
        assert_eq!(
            panico_nativo(errores),
            Some((
                "index out of bounds: the len is 3 but the index is 3".to_string(),
                Some(5)
            ))
        );
    }
}
