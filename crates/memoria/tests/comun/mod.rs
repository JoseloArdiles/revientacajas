//! Ayudas comunes de las pruebas: leer los guiones y preguntar a `rustc` con el taller.

#![allow(dead_code)] // Cada archivo de pruebas usa solo una parte.

pub mod programas;

use std::path::{Path, PathBuf};

use memoria::guion::{ArchivoDelGuion, ErrorDeclarado, LineaSinPaso, ResultadoDeclarado};
use memoria::{
    Ejecucion, EnsayoReal, ErrorCompilador, Fin, Guion, Op, Paso, Realidad, Veredicto, leer_toml,
    validar,
};
use taller::compilar::{Archivo, Opciones, compilar_archivos};
use taller::ejecutar::Ejecutor;
use taller::propias::{PruebaPropia, ResultadoPropia};
use taller::{EstadoTaller, FinPrograma, Rustc, buscar_rustc};

/// Lee todos los guiones `.toml` de una carpeta, ordenados por nombre (para que todo sea
/// determinista).
pub fn leer_carpeta(carpeta: &Path) -> Vec<(String, Guion)> {
    let mut rutas: Vec<PathBuf> = std::fs::read_dir(carpeta)
        .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", carpeta.display()))
        .map(|e| e.expect("entrada de carpeta").path())
        .filter(|r| r.extension().is_some_and(|x| x == "toml"))
        .collect();
    rutas.sort();
    rutas
        .into_iter()
        .map(|ruta| {
            let texto = std::fs::read_to_string(&ruta).expect("guion legible");
            let guion = leer_toml(&texto)
                .unwrap_or_else(|e| panic!("{}: no se pudo leer: {e}", ruta.display()));
            let nombre = ruta.file_stem().unwrap().to_string_lossy().into_owned();
            assert_eq!(
                nombre, guion.id,
                "el archivo se tiene que llamar como el id del guion"
            );
            (nombre, guion)
        })
        .collect()
}

/// Los guiones de verdad, los del juego: están en `contenido/distritos/*/guiones/`.
pub fn guiones() -> Vec<(String, Guion)> {
    let distritos = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contenido/distritos");
    let mut carpetas: Vec<PathBuf> = std::fs::read_dir(&distritos)
        .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", distritos.display()))
        .map(|e| e.expect("entrada de carpeta").path().join("guiones"))
        .filter(|c| c.is_dir())
        .collect();
    carpetas.sort();
    let todos: Vec<_> = carpetas.iter().flat_map(|c| leer_carpeta(c)).collect();
    assert!(
        !todos.is_empty(),
        "no hay guiones en {}",
        distritos.display()
    );
    todos
}

/// El `rustc` del equipo, con el objetivo `wasm32-wasip1`. Sin él, las pruebas de `rustc` se
/// saltan en local, pero **fallan en la CI**: allí la triple coherencia es obligatoria.
pub fn rustc() -> Option<Rustc> {
    match buscar_rustc() {
        EstadoTaller::Listo { rustc } => Some(rustc),
        otro => {
            assert!(
                std::env::var_os("CI").is_none(),
                "en la CI tiene que haber taller para comparar con rustc: {otro:?}"
            );
            eprintln!("Sin taller en este equipo ({otro:?}): se salta la comparación con rustc");
            None
        }
    }
}

/// Generador congruencial lineal: pseudoazar suficiente y siempre igual.
pub struct Azar(u64);

impl Azar {
    pub fn nuevo(semilla: u64) -> Azar {
        Azar(semilla)
    }
    fn siguiente(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    pub fn hasta(&mut self, n: u64) -> u64 {
        self.siguiente() % n
    }
}

/// Un programa pequeño con su guion, de los de `tests/casos/`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Caso {
    nombre: String,
    /// Lo que dice `rustc`: «compila» o «E0499 en la línea 4 (relacionadas: 3 y 5)».
    espera: String,
    escena: Option<String>,
    salida: Option<String>,
    sonda: Option<String>,
    #[serde(default)]
    optimizado: bool,
    codigo: String,
    #[serde(default)]
    archivos: Vec<ArchivoDelGuion>,
    pasos: Vec<(u16, Vec<Op>)>,
}

/// Todos los casos, como guiones de los de verdad, con lo que se espera de cada uno.
pub fn casos() -> Vec<(Guion, String)> {
    #[derive(serde::Deserialize)]
    struct Archivo {
        caso: Vec<Caso>,
    }
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/casos");
    let mut rutas: Vec<PathBuf> = std::fs::read_dir(carpeta)
        .expect("la carpeta de los casos")
        .map(|e| e.expect("entrada de carpeta").path())
        .collect();
    rutas.sort();
    let leer = |ruta: PathBuf| {
        let texto = std::fs::read_to_string(&ruta).expect("casos legibles");
        let archivo: Archivo =
            toml::from_str(&texto).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
        archivo.caso
    };
    let casos: Vec<_> = rutas.into_iter().flat_map(leer).map(Caso::guion).collect();
    assert!(casos.len() > 100, "faltan casos: solo hay {}", casos.len());
    casos
}

impl Caso {
    fn guion(self) -> (Guion, String) {
        // «E0499 en la línea 4 (...)»: el código y la línea.
        let palabras: Vec<&str> = self.espera.split(' ').collect();
        let resultado = match palabras[..] {
            ["compila"] => ResultadoDeclarado::Compila {
                salida: self.salida,
            },
            [codigo, "en", "la", "línea", linea, ..] => ResultadoDeclarado::NoCompila {
                errores: vec![ErrorDeclarado {
                    codigo: codigo.into(),
                    linea: linea.parse().expect("una línea"),
                }],
            },
            _ => panic!("{}: no entiendo «{}»", self.nombre, self.espera),
        };
        let mut guion = Guion {
            id: format!("G00-{}", self.nombre),
            titulo: "Caso".into(),
            escena: self.escena.unwrap_or_else(|| "memoria".into()),
            codigo: self.codigo,
            resultado,
            sonda: self.sonda,
            simplificado: None,
            optimizado: self.optimizado,
            lineas_sin_paso: Vec::new(),
            archivos: self.archivos,
            pasos: self
                .pasos
                .into_iter()
                .map(|(linea, ops)| Paso {
                    linea,
                    ops,
                    narracion: "Paso de prueba.".into(),
                    hipotesis: None,
                    supuesta: None,
                    otra_vez: false,
                })
                .collect(),
        };
        // Las líneas que un caso no cuenta (`struct`, `fn main() {}`...) se saltan sin más.
        for problema in validar(&guion) {
            if let Some(linea) = problema
                .strip_prefix("la línea ")
                .and_then(|resto| resto.strip_suffix(" tiene código y ningún paso: añade un paso o ponla en lineas_sin_paso con su motivo"))
            {
                guion.lineas_sin_paso.push(LineaSinPaso {
                    linea: linea.parse().expect("una línea"),
                    motivo: "No hace falta para el caso.".into(),
                });
            }
        }
        (guion, self.espera)
    }
}

/// Compila y ejecuta un guion con el taller: el programa, su sonda y sus ensayos.
pub fn realidad(rustc: &Rustc, ejecutor: &Ejecutor, guion: &Guion) -> Realidad {
    let (veredicto, mut programa) =
        compilar_y_ejecutar(rustc, ejecutor, &guion.programa(), &guion.archivos);
    if guion.optimizado && programa.is_some() {
        programa = Some(ejecutar_optimizado(rustc, ejecutor, guion));
    }
    let sonda = guion.sonda.as_ref().map(|codigo| {
        match compilar_y_ejecutar(rustc, ejecutor, codigo, &[]) {
            (_, Some(ejecucion)) => Ok(ejecucion),
            (veredicto, None) => Err(veredicto.describir()),
        }
    });
    let ensayos = if guion.escena == "ensayos" {
        let informe = taller::propias::probar(rustc, &guion.codigo);
        let pruebas = informe.pruebas.iter();
        let ensayo = |(p, r): &(PruebaPropia, ResultadoPropia)| EnsayoReal {
            nombre: p.nombre.clone(),
            pasa: r.pasa(),
            // Sus mensajes los compara `cargo xtask contenido --verificar`.
            dice: None,
        };
        pruebas.map(ensayo).collect()
    } else {
        Vec::new()
    };
    Realidad {
        rustc: veredicto,
        programa,
        sonda,
        ensayos,
    }
}

/// Lo que hace el programa con `cargo run --release`: sin las comprobaciones de las cuentas, que el
/// taller lleva siempre puestas.
fn ejecutar_optimizado(rustc: &Rustc, ejecutor: &Ejecutor, guion: &Guion) -> Ejecucion {
    let carpeta = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let fuente = carpeta.join(format!("{}.rs", guion.id));
    let wasm = fuente.with_extension("wasm");
    std::fs::write(&fuente, &guion.codigo).expect("carpeta temporal");
    let salida = std::process::Command::new(&rustc.ruta)
        .args(["--edition", "2024", "--target", "wasm32-wasip1"])
        .args(["--crate-name", "golpe", "-C", "opt-level=3", "-o"])
        .args([&wasm, &fuente])
        .output()
        .expect("rustc arranca");
    let errores = String::from_utf8_lossy(&salida.stderr);
    assert!(salida.status.success(), "{}: {errores}", guion.id);
    let bytes = std::fs::read(&wasm).expect("el WASM");
    ejecutar(ejecutor, &bytes)
}

fn compilar_y_ejecutar(
    rustc: &Rustc,
    ejecutor: &Ejecutor,
    codigo: &str,
    mas: &[ArchivoDelGuion],
) -> (Veredicto, Option<Ejecucion>) {
    let mut archivos = vec![Archivo::new("src/main.rs", codigo)];
    archivos.extend(mas.iter().map(|a| Archivo::new(&a.ruta, &a.contenido)));
    let compilado = compilar_archivos(rustc, &archivos, &Opciones::default());
    let compilado = compilado.expect("el taller funciona");
    if !compilado.compila {
        return (lo_que_dice(&compilado), None);
    }
    let ejecucion = ejecutar(ejecutor, &compilado.wasm);
    (Veredicto::Compila, Some(ejecucion))
}

fn ejecutar(ejecutor: &Ejecutor, wasm: &[u8]) -> Ejecucion {
    let modulo = ejecutor.cargar(wasm).expect("un WASM válido");
    let ejecucion = ejecutor.ejecutar_programa(&modulo, "", &[]);
    let fin = match ejecucion.fin {
        FinPrograma::Termina => Fin::Bien,
        FinPrograma::Panico { mensaje, linea, .. } => Fin::Panico {
            mensaje,
            linea: linea.unwrap_or(0) as u16,
        },
        otro => Fin::Mal(format!("{otro:?}")),
    };
    let salida = ejecucion.salida;
    Ejecucion { salida, fin }
}

/// Lo que dice `rustc` 1.100 del programa, compilado por el taller.
pub fn rustc_dice(rustc: &Rustc, codigo: &str) -> Veredicto {
    let compilado = taller::compilar::compilar(rustc, codigo).expect("el taller funciona");
    if compilado.compila {
        Veredicto::Compila
    } else {
        lo_que_dice(&compilado)
    }
}

/// Solo cuentan los errores: los avisos, como «unused variable», no cambian el resultado.
fn lo_que_dice(compilado: &taller::compilar::Compilado) -> Veredicto {
    let errores = compilado
        .diagnosticos
        .iter()
        .filter(|d| d.nivel == "error")
        .map(|d| ErrorCompilador {
            codigo: d.codigo.clone().unwrap_or_else(|| "sintaxis".into()),
            linea: d.linea.unwrap_or(0) as u16,
            relacionadas: d.relacionadas.iter().map(|&l| l as u16).collect(),
        })
        .collect();
    Veredicto::NoCompila(errores)
}
