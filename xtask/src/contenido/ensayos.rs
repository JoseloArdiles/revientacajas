//! Los retos que se prueban con `cargo test` (plan 6.7.2): sus `#[test]`, uno a uno, con el arnés del
//! taller ([`taller::propias`]).
//!
//! De cada prueba se guarda si pasa y, si no, lo que dice. Con eso se escribe lo que vería quien
//! lance `cargo test`, sin lo que cambia de un equipo a otro (tiempos, número de hilo):
//!
//! ```text
//! test pruebas::sin_ladrones - should panic ... ok
//! test pruebas::sobra_una_moneda ... FAILED
//!
//! ---- pruebas::sobra_una_moneda stdout ----
//! panicked at src/lib.rs:14:9:
//! assertion `left == right` failed
//!   left: 0
//!  right: 1
//! ```
//!
//! Para lo demás de la verificación, esto es la salida del programa: así valen los mismos tipos de reto.

use serde::{Deserialize, Serialize};
use taller::compilar::{Archivo, Opciones};
use taller::propias::{self, PanicoEsperado, ResultadoPropia};
use taller::{Diagnostico, FinPrograma};

use super::ejecucion::{Corrida, Diag, Entorno, Hecho, normalizar};
use super::fuente::{MANIFIESTO, Pruebas, RetoFuente};

/// Lo que hay que probar y cuánto se cuenta.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Ensayo {
    /// Pares de ruta y código. El primero es el del reto y se compila como `src/main.rs`.
    archivos: Vec<(String, String)>,
    biblioteca: Option<String>,
    cuanto: Cuanto,
}

/// Cuánto se cuenta de lo que dice `cargo test`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum Cuanto {
    /// Qué pruebas pasan y cuáles no.
    Lista,
    /// Y lo que dice cada una que falla.
    Detalle,
    /// Todo, con sus cuentas: `running 2 tests` al principio y `test result: ok. 2 passed…` al final.
    Completa,
}

/// Una prueba y cómo acaba.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Probada {
    /// Como la llama `cargo test`: `pruebas::sobra_una_moneda`.
    pub nombre: String,
    /// La biblioteca o el archivo del reto.
    archivo: String,
    pub pasa: bool,
    /// Lo que escribe `cargo test` de ella si falla.
    pub dice: Option<String>,
    /// Lleva `#[should_panic]`.
    con_panico: bool,
    /// Y el texto de su `expected`.
    espera: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Informe {
    compila: bool,
    diagnosticos: Vec<Diag>,
    probadas: Vec<Probada>,
    fallo: Option<String>,
}

/// Dónde está el código de un reto que se prueba, si no lo dice: una biblioteca no lleva `main`.
pub fn ruta(f: &RetoFuente) -> Option<String> {
    let v = f.verificacion.as_ref()?;
    v.pruebas?;
    let tiene_main = f.codigo.as_ref().is_some_and(|c| c.contains("fn main("));
    let ruta = if tiene_main { MAIN } else { "src/lib.rs" };
    Some(v.ruta.clone().unwrap_or_else(|| ruta.into()))
}

const MAIN: &str = "src/main.rs";

impl Ensayo {
    /// `codigo` con los archivos que acompañan al reto, si el reto se prueba con `cargo test`.
    pub fn del_reto(f: &RetoFuente, codigo: &str) -> Option<Ensayo> {
        let mut archivos = vec![(ruta(f)?, codigo.to_string())];
        let mas = f.archivo.iter().filter(|a| a.ruta != MANIFIESTO);
        archivos.extend(mas.map(|a| (a.ruta.clone(), a.contenido.clone())));
        Some(Ensayo {
            archivos,
            biblioteca: f.archivo.iter().find_map(|a| a.biblioteca.clone()),
            cuanto: match f.verificacion.as_ref()?.pruebas? {
                Pruebas::Lista => Cuanto::Lista,
                Pruebas::Detalle => Cuanto::Detalle,
            },
        })
    }

    /// Otro programa, que se prueba igual: el de la chuleta.
    pub fn con_otro(&self, codigo: &str) -> Ensayo {
        Ensayo::suelto(codigo, self.cuanto)
    }

    /// Un programa de un solo archivo.
    pub fn suelto(codigo: &str, cuanto: Cuanto) -> Ensayo {
        let ruta = if codigo.contains("fn main(") {
            MAIN
        } else {
            "src/lib.rs"
        };
        Ensayo {
            archivos: vec![(ruta.into(), codigo.into())],
            biblioteca: None,
            cuanto,
        }
    }

    /// Lo que pasa al probarlo, como si fuera la salida de un programa.
    pub fn hacer(&self, entorno: &Entorno) -> Hecho {
        let informe = probar(entorno, &self.archivos, self.biblioteca.as_deref());
        Hecho {
            compila: informe.compila,
            taller: (informe.compila && informe.fallo.is_none()).then(|| Corrida {
                salida: contar(&informe.probadas, self.cuanto),
                fin: FinPrograma::Termina,
            }),
            diagnosticos: informe.diagnosticos,
            nativo: Vec::new(),
            fallo: informe.fallo,
        }
    }
}

/// Las pruebas de un programa de un solo archivo, en el orden del código: las de una lámina.
///
/// De una con `should_panic` que pasa, `cargo test` no dice nada, pero la lámina enseña su pánico y el
/// trozo que se esperaba. Se saca probándola sin ese atributo, y se escribe como si hubiera fallado.
pub fn de_un_programa(entorno: &Entorno, codigo: &str) -> Vec<Probada> {
    let las_de = |codigo: &str| probar(entorno, &[(MAIN.into(), codigo.into())], None).probadas;
    let mut probadas = las_de(codigo);
    if probadas.iter().any(|p| p.pasa && p.espera.is_some()) {
        let atributo = regex::Regex::new(r"#\[should_panic[^\]]*\]").expect("patrón válido");
        let sin_el = las_de(&atributo.replace_all(codigo, ""));
        for (p, sin) in probadas.iter_mut().zip(sin_el) {
            if let (true, Some(espera), Some(dice)) = (p.pasa, &p.espera, sin.dice) {
                let mensaje = dice.split_once('\n').map_or("", |(_, mensaje)| mensaje);
                p.dice = Some(format!(
                    "panic message: {mensaje:?}\nexpected substring: {espera:?}"
                ));
            }
        }
    }
    probadas
}

/// Lo que escribiría `cargo test`: por orden alfabético y, si hay biblioteca, primero las suyas. Como
/// Cargo, si alguna de la biblioteca falla no sigue con las del otro archivo.
fn contar(probadas: &[Probada], cuanto: Cuanto) -> String {
    let mut rutas: Vec<&str> = probadas.iter().map(|p| p.archivo.as_str()).collect();
    rutas.dedup();
    let mut texto = String::new();
    for ruta in &rutas {
        let mut suyas: Vec<&Probada> = probadas.iter().filter(|p| p.archivo == *ruta).collect();
        suyas.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        if rutas.len() > 1 {
            let cuales = if *ruta == "src/lib.rs" {
                "unittests "
            } else {
                ""
            };
            let salto = if texto.is_empty() { "" } else { "\n" };
            texto.push_str(&format!("{salto}Running {cuales}{ruta}\n"));
        }
        let completa = cuanto == Cuanto::Completa;
        if completa {
            let que = if suyas.len() == 1 { "test" } else { "tests" };
            texto.push_str(&format!("running {} {que}\n", suyas.len()));
        }
        for p in &suyas {
            let como = if p.pasa { "ok" } else { "FAILED" };
            let nota = if p.con_panico { " - should panic" } else { "" };
            texto.push_str(&format!("test {}{nota} ... {como}\n", p.nombre));
        }
        let fallan: Vec<&&Probada> = suyas.iter().filter(|p| !p.pasa).collect();
        let titulo = if completa && !fallan.is_empty() {
            "\nfailures:\n"
        } else {
            ""
        };
        texto.push_str(titulo);
        if cuanto != Cuanto::Lista {
            for p in &fallan {
                let dice = p.dice.as_deref().unwrap_or_default().trim_end();
                texto.push_str(&format!("\n---- {} stdout ----\n{dice}\n", p.nombre));
            }
        }
        if completa {
            texto.push_str(titulo);
            for p in &fallan {
                texto.push_str(&format!("    {}\n", p.nombre));
            }
            let como = if fallan.is_empty() { "ok" } else { "FAILED" };
            texto.push_str(&format!(
                "\ntest result: {como}. {} passed; {} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
                suyas.len() - fallan.len(),
                fallan.len()
            ));
        }
        if !fallan.is_empty() {
            break;
        }
    }
    texto
}

fn probar(entorno: &Entorno, archivos: &[(String, String)], biblioteca: Option<&str>) -> Informe {
    // Si cambia este archivo, lo que se guardó con él ya no vale.
    let clave = ("ensayos", include_str!("ensayos.rs"), archivos, biblioteca);
    entorno.cache.recordar(
        &clave,
        |informe: &Informe| informe.fallo.is_none(),
        || de_verdad(entorno, archivos, biblioteca),
    )
}

fn de_verdad(
    entorno: &Entorno,
    archivos: &[(String, String)],
    biblioteca: Option<&str>,
) -> Informe {
    let ruta = archivos.first().map_or(MAIN, |(ruta, _)| ruta.as_str());
    let del_taller: Vec<Archivo> = archivos
        .iter()
        .enumerate()
        .map(|(n, (ruta, codigo))| Archivo::new(if n == 0 { MAIN } else { ruta }, codigo.as_str()))
        .collect();
    let opciones = Opciones {
        biblioteca: biblioteca.map(String::from),
        ..Opciones::default()
    };
    let informe = propias::probar_proyecto(&entorno.rustc, &del_taller, &opciones);
    // Los avisos y errores de la biblioteca salen dos veces: al compilarla sola y con las del reto.
    let mut diagnosticos: Vec<Diag> = Vec::new();
    for d in informe.diagnosticos.iter().map(|d| en_su_archivo(d, ruta)) {
        if !diagnosticos.contains(&d) {
            diagnosticos.push(d);
        }
    }
    let con_biblioteca = archivos.iter().any(|(r, _)| r == "src/lib.rs") && ruta != "src/lib.rs";
    let mut cortada = None;
    let probadas = informe
        .pruebas
        .iter()
        .filter(|(p, _)| !p.ignorada)
        .map(|(p, r)| {
            let archivo = if p.archivo == MAIN { ruta } else { &p.archivo };
            let panico = |mensaje: &str, linea: &Option<u32>| {
                // Con biblioteca, el taller no dice en cuál de los dos archivos: el de un `assert` se sabe.
                let suyo = !con_biblioteca || mensaje.starts_with("assertion");
                let donde = linea.filter(|_| suyo).map(|l| {
                    let de_el = archivos.iter().find(|(r, _)| r == archivo);
                    format!(
                        " at {archivo}:{l}{}",
                        columna(de_el.map_or("", |(_, c)| c), l)
                    )
                });
                format!("panicked{}:\n{mensaje}", donde.unwrap_or_default())
            };
            let en_cargo = r.texto_de_cargo_test(p).unwrap_or_default();
            let dice = match r {
                ResultadoPropia::Pasa | ResultadoPropia::Ignorada => None,
                ResultadoPropia::Panico { mensaje, linea } => Some(panico(mensaje, linea)),
                ResultadoPropia::PanicoConOtroMensaje { mensaje, linea, .. } => {
                    Some(format!("{}\nnote: {en_cargo}", panico(mensaje, linea)))
                }
                ResultadoPropia::SinPanico { .. } => {
                    Some(format!("note: {}", en_cargo.replace(MAIN, ruta)))
                }
                ResultadoPropia::DevolvioError { .. } => Some(en_cargo),
                ResultadoPropia::Cortada { .. } => {
                    cortada = Some(r.explicacion(p));
                    None
                }
            };
            Probada {
                nombre: p.nombre.clone(),
                archivo: archivo.to_string(),
                pasa: r.pasa(),
                dice,
                con_panico: p.panico != PanicoEsperado::Ninguno,
                espera: match &p.panico {
                    PanicoEsperado::ConMensaje { texto } => Some(texto.clone()),
                    _ => None,
                },
            }
        })
        .collect();
    Informe {
        compila: informe.compila,
        diagnosticos,
        probadas,
        fallo: informe.rechazo.or(informe.error).or(cortada),
    }
}

/// `:9`, la columna de lo que entra en pánico en esa línea. El taller no la dice, pero en `cargo test`
/// sale. Con otra cosa que no sea una de estas macros (una división, un índice), no se sabe.
fn columna(codigo: &str, linea: u32) -> String {
    let texto = codigo.lines().nth(linea as usize - 1).unwrap_or_default();
    let macros = [
        "assert_eq!",
        "assert_ne!",
        "assert!",
        "panic!",
        "unreachable!",
    ];
    let en = macros.iter().filter_map(|m| texto.find(m)).min();
    en.map_or(String::new(), |byte| {
        format!(":{}", texto[..byte].chars().count() + 1)
    })
}

/// Lo que dijo `rustc` de `src/main.rs` es de la ruta que se enseña.
fn en_su_archivo(d: &Diagnostico, ruta: &str) -> Diag {
    let mut d = normalizar(d);
    d.texto = d.texto.replace(MAIN, ruta);
    d
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::verificar::preparar;

    /// Una prueba de cada clase: verdes, rojas, con `should_panic` y con `Result`.
    const DE_TODO: &str = include_str!("ensayos_de_ejemplo.txt");

    /// Lo que escribe el `cargo test` de verdad, sin lo que cambia de una vez a otra: el nombre y el
    /// número del hilo, las cuentas del final, y cuántas líneas en blanco separan los mensajes.
    fn lo_de_cargo(codigo: &str, rustc: &std::path::Path) -> String {
        let carpeta = tempfile::tempdir().unwrap();
        std::fs::create_dir(carpeta.path().join("src")).unwrap();
        std::fs::write(carpeta.path().join("src/lib.rs"), codigo).unwrap();
        let hecho = std::process::Command::new(rustc)
            .current_dir(carpeta.path())
            .args(["--edition", "2024", "--test", "src/lib.rs", "-o", "p.exe"])
            .status()
            .unwrap();
        assert!(hecho.success());
        let salida = std::process::Command::new(carpeta.path().join("p.exe"))
            .arg("--test-threads=1")
            .env_remove("RUST_BACKTRACE")
            .output()
            .unwrap();
        let texto = String::from_utf8(salida.stdout).unwrap().replace('\\', "/");
        let hilo = regex::Regex::new(r"thread '[^']*' \(\d+\) ").unwrap();
        let texto = hilo.replace_all(&texto, "");
        let texto = texto.split("\nfailures:\n    ").next().unwrap();
        lineas(texto)
    }

    fn lineas(texto: &str) -> String {
        let sobra = |l: &&str| {
            !l.is_empty()
                && !l.starts_with("running ")
                && *l != "failures:"
                && !l.starts_with("note: run with")
        };
        texto.lines().filter(sobra).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn dice_lo_mismo_que_cargo_test() {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let entorno = preparar(&repo).unwrap();
        let ensayo = Ensayo {
            archivos: vec![("src/lib.rs".into(), DE_TODO.into())],
            biblioteca: None,
            cuanto: Cuanto::Detalle,
        };
        let hecho = ensayo.hacer(&entorno);
        assert_eq!(hecho.fallo, None);
        assert!(hecho.compila && hecho.diagnosticos.is_empty());
        let salida = hecho.taller.unwrap().salida;
        assert_eq!(lineas(&salida), lo_de_cargo(DE_TODO, &entorno.rustc.ruta));

        // Y entero, con sus cuentas.
        let hecho = Ensayo::suelto(DE_TODO, Cuanto::Completa).hacer(&entorno);
        let salida = hecho.taller.unwrap().salida;
        assert!(salida.starts_with("running 7 tests\n"));
        assert!(salida.contains("\n\nfailures:\n    pruebas::con_error\n"));
        assert!(salida.contains("\n\ntest result: FAILED. 2 passed; 5 failed; 0 ignored"));

        // La que pasa con `should_panic` enseña en la lámina su mensaje y el trozo que se esperaba.
        let probadas = de_un_programa(&entorno, DE_TODO);
        let sin_banda = probadas.iter().find(|p| p.nombre == "pruebas::sin_banda");
        assert_eq!(
            sin_banda.unwrap().dice.as_deref(),
            Some(
                "panic message: \"cero ladrones: no hay a quien pagar\"\nexpected substring: \"cero ladrones\""
            )
        );
    }

    #[test]
    fn primero_las_de_la_biblioteca_y_despues_las_de_integracion() {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let entorno = preparar(&repo).unwrap();
        let con = |esperado: u32| {
            let biblioteca = format!(
                "pub fn doble(n: u32) -> u32 {{\n    n * 2\n}}\n\n#[test]\nfn por_dentro() {{\n    assert_eq!(doble(2), {esperado});\n}}\n"
            );
            let de_fuera =
                "use banco::doble;\n\n#[test]\nfn por_fuera() {\n    assert_eq!(doble(3), 7);\n}\n";
            let ensayo = Ensayo {
                archivos: vec![
                    ("tests/robo.rs".into(), de_fuera.into()),
                    ("src/lib.rs".into(), biblioteca),
                ],
                biblioteca: Some("banco".into()),
                cuanto: Cuanto::Detalle,
            };
            let hecho = ensayo.hacer(&entorno);
            assert_eq!(hecho.fallo, None);
            hecho.taller.expect("compila").salida
        };
        assert_eq!(
            con(4),
            "Running unittests src/lib.rs\ntest por_dentro ... ok\n\nRunning tests/robo.rs\ntest por_fuera ... FAILED\n\n---- por_fuera stdout ----\npanicked at tests/robo.rs:5:5:\nassertion `left == right` failed\n  left: 6\n right: 7\n"
        );
        // Como Cargo: si falla una de dentro, las de `tests/` ni empiezan.
        assert!(!con(5).contains("robo.rs"));
    }
}
