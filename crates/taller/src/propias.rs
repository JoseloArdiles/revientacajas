//! El arnés propio para las pruebas `#[test]` que escribe el jugador (plan 6.10.4), **sin libtest**.
//!
//! ¿Por qué no libtest? Porque en `wasm32-wasip1` marca como **ignoradas** las pruebas con
//! `should_panic`: allí un pánico aborta el programa entero y libtest no puede atraparlo. Una prueba
//! correcta del jugador saldría «ignorada» y no cazaría ninguna chapuza. Así que el taller hace lo
//! mismo que libtest, a su manera:
//!
//! 1. `syn` lee el código y encuentra las funciones `#[test]` (en la raíz o en módulos con cuerpo,
//!    como el típico `#[cfg(test)] mod tests`), con su `#[should_panic]` o
//!    `#[should_panic(expected = "...")]` y su `#[ignore]`.
//! 2. Esos atributos se **borran con espacios**, carácter a carácter. Ninguna línea ni columna se
//!    mueve, así que los errores y los pánicos señalan el sitio exacto del código del jugador. Sin
//!    `#[test]`, la función ya no desaparece al compilar (sin `--test`, `rustc` las quita).
//! 3. Antes de la llave que cierra cada módulo con pruebas, **en la misma línea**, se añade una
//!    función puente `pub(crate) fn __arnes_prueba_N()` que llama a la prueba. Hace falta porque las
//!    pruebas son privadas de su módulo y el `main` del arnés está fuera.
//! 4. Detrás de todo va un `main` que elige la prueba por número, igual que el arnés de los retos.
//! 5. Se compila con `--cfg test` (los `#[cfg(test)]` existen) y cada prueba corre en su propia
//!    instancia de wasmtime: un pánico en una no oculta las demás.
//!
//! Una prueba `should_panic` pasa si la instancia acaba en pánico y el mensaje contiene `expected`.
//! El arnés distingue los tres casos que pide el plan: pánico esperado (pasa), pánico con otro
//! mensaje y ausencia de pánico (fallan, cada una con su explicación).

use std::ops::Range;
use std::time::Instant;

use proc_macro2::{TokenStream, TokenTree};
use serde::{Deserialize, Serialize};
use syn::{Attribute, Item, Meta};

use crate::compilar::{Archivo, Fallo, Opciones, compilar_archivos};
use crate::ejecutar::Ejecutor;
use crate::estado::Rustc;
use crate::informe::{Diagnostico, ResultadoPrueba, panico_en_claro};
use crate::prefiltro;

/// Qué pánico espera una prueba.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum PanicoEsperado {
    /// Una prueba normal: no debe entrar en pánico.
    Ninguno,
    /// `#[should_panic]`: vale cualquier pánico.
    Cualquiera,
    /// `#[should_panic(expected = "vacía")]`: el mensaje del pánico tiene que contener el texto.
    ConMensaje { texto: String },
}

/// Una prueba `#[test]` del jugador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PruebaPropia {
    /// Como la llama `cargo test`: `tests::caja_vacia`.
    pub nombre: String,
    /// Dónde está el nombre de la función (línea y columna, desde 1).
    pub linea: u32,
    pub columna: u32,
    /// El archivo donde está: `src/main.rs`, `src/banda.rs`...
    pub archivo: String,
    pub panico: PanicoEsperado,
    /// `#[ignore]`: no se ejecuta, como en `cargo test`.
    pub ignorada: bool,
}

/// Cómo acabó una prueba del jugador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum ResultadoPropia {
    /// Terminó sin pánico o, si lo esperaba, con el pánico esperado.
    Pasa,
    Ignorada,
    /// Una prueba sin `should_panic` entró en pánico (un `assert_eq!` que no coincide, un
    /// `unwrap` de `None`...).
    Panico {
        mensaje: String,
        linea: Option<u32>,
    },
    /// `should_panic(expected = ...)`: hubo pánico, pero su mensaje no contiene lo esperado.
    PanicoConOtroMensaje {
        mensaje: String,
        esperado: String,
        linea: Option<u32>,
    },
    /// `should_panic`: la prueba terminó sin pánico.
    SinPanico {
        esperado: Option<String>,
    },
    /// La prueba devuelve `Result` y devolvió `Err(...)` (su `Debug`).
    DevolvioError {
        error: String,
    },
    /// Se cortó por tiempo, pila, memoria o salida, u otra cosa: igual que en las pruebas del reto.
    Cortada {
        causa: ResultadoPrueba,
    },
}

impl ResultadoPropia {
    pub fn pasa(&self) -> bool {
        matches!(self, ResultadoPropia::Pasa)
    }

    /// El texto que habría escrito `cargo test` en el equipo del jugador, para enseñarlo junto a
    /// la traducción. Comprobado con `cargo test` de Rust 1.100.0 en Windows.
    pub fn texto_de_cargo_test(&self, prueba: &PruebaPropia) -> Option<String> {
        match self {
            ResultadoPropia::PanicoConOtroMensaje {
                mensaje, esperado, ..
            } => Some(format!(
                "panic did not contain expected string\n      panic message: {mensaje:?}\n \
                 expected substring: {esperado:?}"
            )),
            ResultadoPropia::SinPanico { .. } => Some(format!(
                "test did not panic as expected at {}:{}:{}",
                prueba.archivo, prueba.linea, prueba.columna
            )),
            ResultadoPropia::DevolvioError { error } => Some(format!("Error: {error}")),
            _ => None,
        }
    }

    /// La explicación en español que ve el jugador.
    pub fn explicacion(&self, prueba: &PruebaPropia) -> String {
        let nombre = &prueba.nombre;
        match self {
            ResultadoPropia::Pasa => format!("La prueba «{nombre}» pasa."),
            ResultadoPropia::Ignorada => {
                format!("La prueba «{nombre}» lleva `#[ignore]` y no se ha ejecutado.")
            }
            ResultadoPropia::Panico { mensaje, linea } => {
                let linea = linea.map(|l| format!(" en la línea {l}"));
                let linea = linea.unwrap_or_default();
                match panico_en_claro(mensaje) {
                    Some(claro) => format!("La prueba «{nombre}» se para{linea}: {claro}"),
                    None => {
                        format!("La prueba «{nombre}» ha entrado en pánico{linea}: `{mensaje}`")
                    }
                }
            }
            ResultadoPropia::PanicoConOtroMensaje {
                mensaje, esperado, ..
            } => format!(
                "La prueba «{nombre}» ha entrado en pánico, como esperabas, pero con otro \
                 mensaje. El pánico dijo «{mensaje}» y tu prueba esperaba un mensaje que \
                 contuviera «{esperado}». Rust lo cuenta como fallo: «el pánico no contenía el \
                 texto esperado»."
            ),
            ResultadoPropia::SinPanico { esperado: None } => format!(
                "La prueba «{nombre}» tenía que entrar en pánico (`#[should_panic]`) y ha \
                 terminado sin pánico. Rust lo cuenta como fallo: «la prueba no entró en pánico \
                 como se esperaba»."
            ),
            ResultadoPropia::SinPanico {
                esperado: Some(esperado),
            } => format!(
                "La prueba «{nombre}» tenía que entrar en pánico con un mensaje que contuviera \
                 «{esperado}» y ha terminado sin pánico. Rust lo cuenta como fallo: «la prueba no \
                 entró en pánico como se esperaba»."
            ),
            ResultadoPropia::DevolvioError { error } => {
                format!("La prueba «{nombre}» ha devuelto un error: {error}")
            }
            ResultadoPropia::Cortada { causa } => match causa {
                ResultadoPrueba::SinTiempo { .. } => format!(
                    "Tu programa lleva 2 segundos en la prueba «{nombre}» y lo hemos parado."
                ),
                ResultadoPrueba::PilaAgotada => {
                    format!("Tu programa se ha quedado sin pila en la prueba «{nombre}».")
                }
                ResultadoPrueba::SinMemoria => {
                    format!("Tu programa ha intentado usar más de 64 MB en la prueba «{nombre}».")
                }
                ResultadoPrueba::SalidaDemasiadoLarga { .. } => {
                    format!("Tu programa ha escrito más de 64 KB en la prueba «{nombre}».")
                }
                otro => format!("La prueba «{nombre}» ha terminado de forma rara: {otro:?}"),
            },
        }
    }
}

/// El código listo para compilar y las pruebas que encontró `syn`, en el orden del código.
#[derive(Debug, Clone)]
pub struct Preparado {
    pub codigo: String,
    pub pruebas: Vec<PruebaPropia>,
    pub ficha: String,
}

/// Lo que devuelve el taller al probar las pruebas del jugador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InformePropias {
    pub compila: bool,
    pub rechazo: Option<String>,
    pub error: Option<String>,
    /// Se paró a propósito.
    pub parado: bool,
    pub diagnosticos: Vec<Diagnostico>,
    pub pruebas: Vec<(PruebaPropia, ResultadoPropia)>,
    pub ms_compilacion: u64,
    pub ms_total: u64,
}

impl InformePropias {
    fn vacio() -> InformePropias {
        InformePropias {
            compila: false,
            rechazo: None,
            error: None,
            parado: false,
            diagnosticos: Vec::new(),
            pruebas: Vec::new(),
            ms_compilacion: 0,
            ms_total: 0,
        }
    }

    /// ¿Pasan todas las que no están ignoradas?
    pub fn todas_pasan(&self) -> bool {
        self.compila
            && self.error.is_none()
            && self
                .pruebas
                .iter()
                .all(|(_, r)| matches!(r, ResultadoPropia::Pasa | ResultadoPropia::Ignorada))
    }

    /// Cuántas pasan de verdad: una ignorada no cuenta.
    pub fn pasan(&self) -> usize {
        self.pruebas.iter().filter(|(_, r)| r.pasa()).count()
    }
}

/// Una prueba encontrada, con lo que hace falta para llamarla.
struct Encontrada {
    prueba: PruebaPropia,
    /// Los módulos desde la raíz: `["tests"]`.
    ruta: Vec<String>,
    funcion: String,
}

/// Un cambio en un trozo del código del jugador.
enum Cambio {
    /// Cada carácter se cambia por un espacio, salvo los saltos de línea: así no se mueve ninguna
    /// línea ni columna (rustc cuenta las columnas en caracteres, no en bytes).
    Borrar,
    /// Se pone este texto en lugar del trozo (o en ese punto, si el trozo está vacío).
    Poner(String),
}

/// Lo que se va recogiendo al recorrer el código.
#[derive(Default)]
struct Recorrido {
    encontradas: Vec<Encontrada>,
    /// Trozos del código que se cambian: atributos por espacios, `main` por `_ain`...
    cambios: Vec<(Range<usize>, Cambio)>,
    /// Cada módulo con cuerpo: su ruta y el byte de la llave que lo cierra.
    modulos: Vec<(Vec<String>, usize)>,
    /// Los módulos de la raíz sin cuerpo: están en su propio archivo.
    modulos_aparte: Vec<String>,
}

/// El proyecto listo para compilar y las pruebas que se han encontrado en él.
#[derive(Debug, Clone)]
pub struct ProyectoPreparado {
    pub archivos: Vec<Archivo>,
    pub pruebas: Vec<PruebaPropia>,
    pub ficha: String,
}

/// Lee las pruebas de un programa de un solo archivo y prepara el del arnés. `Err` con el mensaje de
/// `syn` si el código no se puede leer (está a medio escribir).
pub fn preparar(codigo: &str) -> Result<Preparado, String> {
    let proyecto = preparar_proyecto(&[Archivo::new("src/main.rs", codigo)], "src/main.rs")?;
    let archivo = proyecto.archivos.into_iter().next();
    Ok(Preparado {
        codigo: archivo.map(|a| a.codigo).unwrap_or_default(),
        pruebas: proyecto.pruebas,
        ficha: proyecto.ficha,
    })
}

/// Lee las pruebas de un proyecto de varios archivos y prepara el programa que las pasa.
///
/// `raiz` es `src/main.rs` o `src/lib.rs`: las pruebas de una biblioteca se compilan con ella como si
/// fuera el programa, igual que hace `cargo test`. Se miran la raíz y los archivos de los módulos que
/// declara (`mod banda;`). En el resultado, la raíz se llama siempre `src/main.rs`.
pub fn preparar_proyecto(archivos: &[Archivo], raiz: &str) -> Result<ProyectoPreparado, String> {
    let la_raiz = archivos
        .iter()
        .find(|a| a.ruta == raiz)
        .ok_or_else(|| format!("Falta {raiz}"))?;
    let mut encontradas = Vec::new();
    let mut adaptada = adaptar(la_raiz, None, &mut encontradas)?;
    let modulos = std::mem::take(&mut adaptada.modulos_aparte);
    let ficha = crate::arnes::nueva_ficha();
    let mut nuevos = Vec::new();
    for archivo in archivos.iter().filter(|a| a.ruta != raiz) {
        match archivo.modulo() {
            // La otra raíz: con una biblioteca, el binario la usa como un *crate* aparte.
            Some("lib") => nuevos.push(archivo.clone()),
            Some("main") => {}
            Some(modulo) if modulos.iter().any(|m| m == modulo) => {
                let adaptado = adaptar(archivo, Some(modulo), &mut encontradas)?;
                nuevos.push(Archivo::new(archivo.ruta.as_str(), adaptado.codigo));
            }
            _ => nuevos.push(archivo.clone()),
        }
    }
    let mut codigo = adaptada.codigo;
    poner_arnes(&mut codigo, &encontradas, &ficha);
    nuevos.insert(0, Archivo::new("src/main.rs", codigo));
    Ok(ProyectoPreparado {
        archivos: nuevos,
        pruebas: encontradas.into_iter().map(|e| e.prueba).collect(),
        ficha,
    })
}

/// Un archivo con sus pruebas al alcance del arnés.
struct Adaptado {
    codigo: String,
    /// Los módulos que declara sin cuerpo: `mod banda;`.
    modulos_aparte: Vec<String>,
}

/// Quita los `#[test]` de un archivo y pone las funciones puente hacia sus pruebas, que se añaden a
/// `encontradas`. `modulo`: cómo se llama el archivo si no es la raíz.
fn adaptar(
    archivo: &Archivo,
    modulo: Option<&str>,
    encontradas: &mut Vec<Encontrada>,
) -> Result<Adaptado, String> {
    let codigo = archivo.codigo.as_str();
    // `syn` no admite la marca BOM ni la línea `#!` del principio: se salta y se suma al final.
    let mut inicio = 0;
    if codigo.starts_with('\u{feff}') {
        inicio = '\u{feff}'.len_utf8();
    }
    let resto = &codigo[inicio..];
    if resto.starts_with("#!") && !resto[2..].trim_start().starts_with('[') {
        inicio += resto.find('\n').unwrap_or(resto.len());
    }
    let base: Vec<String> = modulo.map(String::from).into_iter().collect();
    let mut recorrido = Recorrido::default();
    let leido = match syn::parse_str::<syn::File>(&codigo[inicio..]) {
        Ok(arbol) => {
            recorrer(&arbol.items, &mut base.clone(), &mut recorrido);
            Ok(())
        }
        Err(error) => {
            let lugar = error.span().start();
            let sitio = match modulo {
                None => String::new(),
                Some(_) => format!("{}: ", archivo.ruta),
            };
            Err(format!(
                "{sitio}Línea {}, columna {}: {error}",
                lugar.line,
                lugar.column + 1
            ))
        }
    };
    // `syn` guarda una copia de cada texto que lee para poder dar líneas y columnas. En una app que
    // está abierta horas, hay que soltarla al terminar (y ya no se puede preguntar por ningún
    // `Span`: por eso todo lo de arriba guarda números, no `Span`).
    proc_macro2::extra::invalidate_current_thread_spans();
    leido?;
    let desplazar = |r: Range<usize>| r.start + inicio..r.end + inicio;

    // Las funciones puente, antes de la llave que cierra cada módulo de la ruta de cada prueba. Las
    // de un archivo que no es la raíz también van al final de él: es otro módulo.
    let primera = encontradas.len();
    let mut al_final = String::new();
    for (n, encontrada) in (primera..).zip(&recorrido.encontradas) {
        for profundidad in 1..=encontrada.ruta.len() {
            let ruta = &encontrada.ruta[..profundidad];
            let llamada = if profundidad == encontrada.ruta.len() {
                format!("crate::__arnes::terminar({}())", encontrada.funcion)
            } else {
                format!("{}::__arnes_prueba_{n}()", encontrada.ruta[profundidad])
            };
            let puente = format!(" pub(crate) fn __arnes_prueba_{n}() {{ {llamada} }} ");
            if ruta == base {
                al_final.push_str(&format!("\n#[allow(dead_code)]{puente}"));
            } else if let Some((_, cierre)) = recorrido.modulos.iter().find(|(r, _)| r == ruta) {
                let cambio = Cambio::Poner(puente);
                recorrido.cambios.push((*cierre..*cierre, cambio));
            }
        }
    }
    for encontrada in &mut recorrido.encontradas {
        encontrada.prueba.archivo = archivo.ruta.clone();
    }
    encontradas.append(&mut recorrido.encontradas);

    let mut cambios: Vec<(Range<usize>, Cambio)> = recorrido
        .cambios
        .into_iter()
        .map(|(r, cambio)| (desplazar(r), cambio))
        .collect();
    cambios.sort_by_key(|(r, _)| (r.start, r.end));
    let mut nuevo = String::with_capacity(codigo.len() + 2048);
    let mut posicion = 0;
    for (rango, cambio) in cambios {
        if rango.start < posicion {
            continue; // No debería pasar: dos cambios sobre el mismo trozo.
        }
        nuevo.push_str(&codigo[posicion..rango.start]);
        match cambio {
            Cambio::Borrar => nuevo.extend(
                codigo[rango.clone()]
                    .chars()
                    .map(|c| if c == '\n' || c == '\r' { c } else { ' ' }),
            ),
            Cambio::Poner(texto) => nuevo.push_str(&texto),
        }
        posicion = rango.end;
    }
    nuevo.push_str(&codigo[posicion..]);
    nuevo.push_str(&al_final);
    if !nuevo.ends_with('\n') {
        nuevo.push('\n');
    }
    Ok(Adaptado {
        codigo: nuevo,
        modulos_aparte: recorrido.modulos_aparte,
    })
}

/// Añade a la raíz el `main` que elige la prueba por su número.
fn poner_arnes(nuevo: &mut String, encontradas: &[Encontrada], ficha: &str) {
    nuevo.push_str("\n// ---- arnés propio generado por el taller (el jugador no lo ve) ----\n");
    nuevo.push_str("#[allow(dead_code)]\nmod __arnes {\n");
    nuevo.push_str(&format!("    pub const FICHA: &str = \"{ficha}\";\n"));
    // `Terminacion` hace lo que el `Termination` de libtest: `()` pasa y `Err(e)` falla.
    nuevo.push_str(
        "    pub trait Terminacion {\n\
         \x20       fn terminar(self);\n\
         \x20   }\n\
         \x20   impl Terminacion for () {\n\
         \x20       fn terminar(self) {}\n\
         \x20   }\n\
         \x20   impl<E: std::fmt::Debug> Terminacion for Result<(), E> {\n\
         \x20       fn terminar(self) {\n\
         \x20           if let Err(error) = self {\n\
         \x20               println!(\"{FICHA} error {error:?}\");\n\
         \x20               std::process::exit(1);\n\
         \x20           }\n\
         \x20       }\n\
         \x20   }\n\
         \x20   pub fn terminar<T: Terminacion>(resultado: T) {\n\
         \x20       resultado.terminar()\n\
         \x20   }\n}\n\n",
    );
    // Sin ninguna prueba, el `println!` del final no se alcanza nunca.
    nuevo.push_str("#[allow(unreachable_code)]\nfn main() {\n");
    nuevo.push_str("    let n = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok());\n");
    nuevo.push_str("    match n {\n");
    for (n, encontrada) in encontradas.iter().enumerate() {
        let llamada = match encontrada.ruta.first() {
            None => format!("__arnes::terminar({}())", encontrada.funcion),
            Some(modulo) => format!("{modulo}::__arnes_prueba_{n}()"),
        };
        nuevo.push_str(&format!("        Some({n}) => {llamada},\n"));
    }
    nuevo.push_str("        _ => std::process::exit(2),\n    }\n");
    nuevo.push_str("    println!(\"{} ok\", __arnes::FICHA);\n}\n");
}

/// Recorre los elementos de un módulo (y de sus módulos con cuerpo) buscando pruebas.
fn recorrer(items: &[Item], ruta: &mut Vec<String>, recorrido: &mut Recorrido) {
    for item in items {
        match item {
            Item::Fn(funcion) => {
                // El `main` del jugador se renombra a `_ain` (mismo largo: nada se mueve) porque
                // el `main` lo pone el arnés, como hace `cargo test`. El `_` evita el aviso de
                // función sin usar.
                if ruta.is_empty() && funcion.sig.ident == "main" {
                    recorrido.cambios.push((
                        funcion.sig.ident.span().byte_range(),
                        Cambio::Poner("_ain".into()),
                    ));
                }
                if let Some(prueba) = leer_prueba(&funcion.attrs, &funcion.sig.ident, ruta) {
                    for atributo in &funcion.attrs {
                        if ["test", "should_panic", "ignore"]
                            .iter()
                            .any(|a| atributo.path().is_ident(a))
                        {
                            // Del `#` al `]` que cierra el atributo.
                            let rango = atributo.pound_token.span.byte_range().start
                                ..atributo.bracket_token.span.close().byte_range().end;
                            let cambio = if es_test_a_secas(atributo) {
                                Cambio::Poner(MARCA.into())
                            } else {
                                Cambio::Borrar
                            };
                            recorrido.cambios.push((rango, cambio));
                        }
                    }
                    recorrido.encontradas.push(Encontrada {
                        prueba,
                        ruta: ruta.clone(),
                        funcion: funcion.sig.ident.to_string(),
                    });
                }
            }
            Item::Mod(modulo) => {
                if let Some((llaves, contenido)) = &modulo.content {
                    ruta.push(modulo.ident.to_string());
                    recorrido
                        .modulos
                        .push((ruta.clone(), llaves.span.close().byte_range().start));
                    recorrer(contenido, ruta, recorrido);
                    ruta.pop();
                } else if ruta.is_empty() {
                    recorrido.modulos_aparte.push(modulo.ident.to_string());
                }
            }
            _ => {}
        }
    }
}

/// Lo que ocupa el sitio de cada `#[test]` al compilar: mide lo mismo y no cambia nada de lo que se prueba. Sin un
/// atributo ahí, el `use` que propone `rustc` iría entre el `#[test]` de quien juega y su función.
const MARCA: &str = "#[cold]";

/// `#[test]`, escrito así: con espacios dentro no mediría lo mismo que [`MARCA`].
fn es_test_a_secas(atributo: &Attribute) -> bool {
    let rango = atributo.pound_token.span.byte_range().start
        ..atributo.bracket_token.span.close().byte_range().end;
    atributo.path().is_ident("test") && rango.len() == MARCA.len()
}

/// Si la función lleva `#[test]`, la prueba con su `should_panic` y su `ignore`.
fn leer_prueba(
    atributos: &[Attribute],
    nombre: &syn::Ident,
    ruta: &[String],
) -> Option<PruebaPropia> {
    if !atributos.iter().any(|a| a.path().is_ident("test")) {
        return None;
    }
    let mut panico = PanicoEsperado::Ninguno;
    for atributo in atributos
        .iter()
        .filter(|a| a.path().is_ident("should_panic"))
    {
        panico = match &atributo.meta {
            // `#[should_panic(expected = "vacía")]`
            Meta::List(_) => {
                let mut texto = None;
                let _ = atributo.parse_nested_meta(|meta| {
                    if meta.path.is_ident("expected") {
                        let valor: syn::LitStr = meta.value()?.parse()?;
                        texto = Some(valor.value());
                    }
                    Ok(())
                });
                match texto {
                    Some(texto) => PanicoEsperado::ConMensaje { texto },
                    None => PanicoEsperado::Cualquiera,
                }
            }
            // `#[should_panic = "vacía"]`, la otra forma que admite Rust.
            Meta::NameValue(valor) => match &valor.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(texto),
                    ..
                }) => PanicoEsperado::ConMensaje {
                    texto: texto.value(),
                },
                _ => PanicoEsperado::Cualquiera,
            },
            Meta::Path(_) => PanicoEsperado::Cualquiera,
        };
    }
    let lugar = nombre.span().start();
    let mut completo = ruta.to_vec();
    completo.push(nombre.to_string());
    Some(PruebaPropia {
        nombre: completo.join("::"),
        linea: lugar.line as u32,
        columna: lugar.column as u32 + 1,
        archivo: String::new(), // Lo pone quien sabe qué archivo es.
        panico,
        ignorada: atributos.iter().any(|a| a.path().is_ident("ignore")),
    })
}

/// Pasa las pruebas `#[test]` de un programa de un solo archivo.
pub fn probar(rustc: &Rustc, codigo: &str) -> InformePropias {
    let archivos = [Archivo::new("src/main.rs", codigo)];
    probar_proyecto(rustc, &archivos, &Opciones::default())
}

/// Pasa las pruebas `#[test]` del jugador: prefiltro, arnés propio, compilación con `--cfg test` y
/// una instancia de wasmtime por prueba. Con biblioteca, primero las suyas y después las del binario.
pub fn probar_proyecto(rustc: &Rustc, archivos: &[Archivo], opciones: &Opciones) -> InformePropias {
    if let Err(rechazo) = prefiltro::revisar_archivos(archivos) {
        return InformePropias {
            rechazo: Some(rechazo),
            ..InformePropias::vacio()
        };
    }
    pasar(rustc, archivos, opciones)
}

/// Como [`probar_proyecto`], sin el prefiltro: para lo que ya lo ha pasado.
pub(crate) fn pasar(rustc: &Rustc, archivos: &[Archivo], opciones: &Opciones) -> InformePropias {
    let inicio = Instant::now();
    let mut informe = InformePropias {
        compila: true,
        ..InformePropias::vacio()
    };
    for raiz in ["src/lib.rs", "src/main.rs"] {
        if archivos.iter().any(|a| a.ruta == raiz) && informe.compila && informe.error.is_none() {
            pasar_las_de(rustc, archivos, raiz, opciones, &mut informe);
        }
    }
    informe.ms_total = inicio.elapsed().as_millis() as u64;
    informe
}

/// Pasa las pruebas de una raíz y las añade al informe.
fn pasar_las_de(
    rustc: &Rustc,
    archivos: &[Archivo],
    raiz: &str,
    opciones: &Opciones,
    informe: &mut InformePropias,
) {
    let (preparado, error_de_syn) = match preparar_proyecto(archivos, raiz) {
        Ok(preparado) => (preparado, None),
        // El código no se puede leer: lo más útil es el mensaje de verdad de `rustc`.
        Err(error) => {
            let tal_cual = ProyectoPreparado {
                archivos: archivos.to_vec(),
                pruebas: Vec::new(),
                ficha: String::new(),
            };
            (tal_cual, Some(error))
        }
    };
    let opciones = Opciones {
        cfg_test: true,
        ..opciones.clone()
    };
    let compilado = match compilar_archivos(rustc, &preparado.archivos, &opciones) {
        Ok(compilado) => compilado,
        Err(fallo) => {
            informe.compila = false;
            informe.parado = fallo == Fallo::Parado;
            informe.error = Some(fallo.to_string());
            return;
        }
    };
    informe.compila = compilado.compila;
    // Si el dibujo de un error enseña esa línea, con lo que escribió quien juega.
    let la_usa = archivos.iter().any(|a| a.codigo.contains(MARCA));
    let mut diagnosticos = compilado.diagnosticos;
    for diagnostico in diagnosticos.iter_mut().filter(|_| !la_usa) {
        diagnostico.texto = diagnostico.texto.replace(MARCA, "#[test]");
    }
    informe.diagnosticos.extend(diagnosticos);
    informe.ms_compilacion += compilado.ms;
    if !compilado.compila {
        return;
    }
    if let Some(error) = error_de_syn {
        informe.compila = false;
        informe.error = Some(error);
        return;
    }
    if preparado.pruebas.is_empty() {
        return;
    }
    let ejecutor = Ejecutor::nuevo().map(|e| e.con_testigo(opciones.testigo.clone()));
    let cargado = ejecutor.and_then(|e| e.cargar(&compilado.wasm).map(|modulo| (e, modulo)));
    let (ejecutor, modulo) = match cargado {
        Ok(cargado) => cargado,
        Err(error) => {
            informe.error = Some(error);
            return;
        }
    };
    for (n, prueba) in preparado.pruebas.into_iter().enumerate() {
        let resultado = if prueba.ignorada {
            ResultadoPropia::Ignorada
        } else {
            juzgar(
                &prueba.panico,
                ejecutor.ejecutar_prueba_propia(&modulo, n, &preparado.ficha),
            )
        };
        if opciones.testigo.parado() {
            informe.parado = true;
            informe.error = Some(Fallo::Parado.to_string());
            return;
        }
        informe.pruebas.push((prueba, resultado));
    }
}

/// `#[test]` o `#[cfg(test)]`: lo que solo existe al probar.
pub(crate) fn es_de_pruebas(atributos: &[Attribute]) -> bool {
    atributos.iter().any(|a| {
        a.path().is_ident("test")
            || (a.path().is_ident("cfg")
                && a.meta
                    .require_list()
                    .is_ok_and(|l| nombra(l.tokens.clone(), "test")))
    })
}

/// ¿Sale `nombre` en algún sitio?
pub(crate) fn nombra(fichas: TokenStream, nombre: &str) -> bool {
    fichas.into_iter().any(|f| match f {
        TokenTree::Ident(i) => i == nombre,
        TokenTree::Group(g) => nombra(g.stream(), nombre),
        _ => false,
    })
}

/// Decide si una prueba pasa según cómo acabó su instancia y el pánico que esperaba.
fn juzgar(esperado: &PanicoEsperado, resultado: ResultadoPrueba) -> ResultadoPropia {
    let texto_esperado = match esperado {
        PanicoEsperado::ConMensaje { texto } => Some(texto.clone()),
        _ => None,
    };
    match (esperado, resultado) {
        // `ejecutar_prueba_propia` da `Falla` solo cuando la prueba devolvió `Err(...)`.
        (_, ResultadoPrueba::Falla { obtenido, .. }) => {
            ResultadoPropia::DevolvioError { error: obtenido }
        }
        (PanicoEsperado::Ninguno, ResultadoPrueba::Pasa { .. }) => ResultadoPropia::Pasa,
        (PanicoEsperado::Ninguno, ResultadoPrueba::Panico { mensaje, linea, .. }) => {
            ResultadoPropia::Panico { mensaje, linea }
        }
        (_, ResultadoPrueba::Pasa { .. }) => ResultadoPropia::SinPanico {
            esperado: texto_esperado,
        },
        (PanicoEsperado::Cualquiera, ResultadoPrueba::Panico { .. }) => ResultadoPropia::Pasa,
        (PanicoEsperado::ConMensaje { texto }, ResultadoPrueba::Panico { mensaje, linea, .. }) => {
            if mensaje.contains(texto.as_str()) {
                ResultadoPropia::Pasa
            } else {
                ResultadoPropia::PanicoConOtroMensaje {
                    mensaje,
                    esperado: texto.clone(),
                    linea,
                }
            }
        }
        (_, causa) => ResultadoPropia::Cortada { causa },
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_las_pruebas_y_no_mueve_ninguna_linea() {
        let codigo = "fn sacar(v: &mut Vec<u32>) -> u32 {\n    v.pop().expect(\"vacía\")\n}\n\n\
                      fn main() {}\n\n\
                      #[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    \
                      #[should_panic(expected = \"vacía\")]\n    fn vacia() { sacar(&mut vec![]); }\n\n    \
                      #[test] #[should_panic] fn cualquiera() {}\n\n    \
                      #[test]\n    #[ignore]\n    fn lenta() {}\n}\n\n\
                      #[test]\nfn en_la_raiz() -> Result<(), String> { Ok(()) }\n";
        let preparado = preparar(codigo).unwrap();
        let nombres: Vec<&str> = preparado
            .pruebas
            .iter()
            .map(|p| p.nombre.as_str())
            .collect();
        assert_eq!(
            nombres,
            [
                "tests::vacia",
                "tests::cualquiera",
                "tests::lenta",
                "en_la_raiz"
            ]
        );
        assert_eq!(
            preparado.pruebas[0].panico,
            PanicoEsperado::ConMensaje {
                texto: "vacía".into()
            }
        );
        assert_eq!(preparado.pruebas[0].linea, 13);
        assert_eq!(preparado.pruebas[1].panico, PanicoEsperado::Cualquiera);
        assert!(preparado.pruebas[2].ignorada);

        // Las líneas del jugador siguen en su sitio, con sus columnas.
        let originales: Vec<&str> = codigo.lines().collect();
        let nuevas: Vec<&str> = preparado.codigo.lines().collect();
        for (n, original) in originales.iter().enumerate() {
            let nueva = nuevas[n];
            assert!(
                original.chars().count() <= nueva.chars().count(),
                "línea {}",
                n + 1
            );
            if !original.contains('#') && !original.contains("main") && original.trim() != "}" {
                assert_eq!(*original, nueva, "línea {}", n + 1);
            }
        }
        // Los atributos se han ido; el `main` del jugador es `_ain`.
        let del_jugador = preparado
            .codigo
            .split("// ---- arnés propio")
            .next()
            .unwrap();
        assert!(!del_jugador.contains("#[test]") && !del_jugador.contains("should_panic"));
        assert!(del_jugador.contains("#[cfg(test)]"));
        assert!(nuevas[4].starts_with("fn _ain()"));
        assert!(nuevas[12].starts_with("    fn vacia()"), "{}", nuevas[12]);
        assert_eq!(
            nuevas[14].find("fn cualquiera"),
            originales[14].find("fn cualquiera")
        );
    }

    #[test]
    fn el_codigo_a_medio_escribir_da_un_error_con_su_linea() {
        let error = preparar("fn a() {\n    let x = ;\n}\n").unwrap_err();
        assert!(error.starts_with("Línea 2"), "{error}");
    }

    #[test]
    fn juzga_los_tres_casos_de_should_panic() {
        let vacia = PanicoEsperado::ConMensaje {
            texto: "vacía".into(),
        };
        let panico = |m: &str| ResultadoPrueba::Panico {
            mensaje: m.into(),
            linea: Some(2),
            archivo: Some("src/main.rs".into()),
        };
        assert_eq!(
            juzgar(&vacia, panico("la caja está vacía")),
            ResultadoPropia::Pasa
        );
        assert_eq!(
            juzgar(&vacia, panico("la caja está llena")),
            ResultadoPropia::PanicoConOtroMensaje {
                mensaje: "la caja está llena".into(),
                esperado: "vacía".into(),
                linea: Some(2)
            }
        );
        assert_eq!(
            juzgar(&vacia, ResultadoPrueba::Pasa { ms: 0 }),
            ResultadoPropia::SinPanico {
                esperado: Some("vacía".into())
            }
        );
        assert_eq!(
            juzgar(&PanicoEsperado::Cualquiera, panico("lo que sea")),
            ResultadoPropia::Pasa
        );
        assert_eq!(
            juzgar(&PanicoEsperado::Ninguno, panico("x")),
            ResultadoPropia::Panico {
                mensaje: "x".into(),
                linea: Some(2)
            }
        );
        assert_eq!(
            juzgar(&vacia, ResultadoPrueba::PilaAgotada),
            ResultadoPropia::Cortada {
                causa: ResultadoPrueba::PilaAgotada
            }
        );
    }
}
