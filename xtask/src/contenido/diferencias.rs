//! `cargo xtask contenido diferencias`: qué ha cambiado al pasar a otra versión de Rust (plan 6.8.8).
//!
//! `--verificar` deja al lado de cada instantánea que cambia una nueva (`.snap.new`). Aquí se comparan
//! programa por programa y se dice **de qué clase** es cada cambio, para mirar primero lo que de verdad
//! toca un reto.
//!
//! **Rust que se ve aquí:** [`Clase`] deriva `Ord`, y el orden es aquel en el que están escritas
//! sus variantes. Por eso la D va delante de la C, y basta ordenar para ver antes lo grave
//! (parada 12).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use taller::FinPrograma;

use super::ejecucion::Diag;
use super::instantaneas::{self, Instantanea, TrabajoGuardado};

/// De más a menos grave, con las letras del plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Clase {
    /// Lo que compilaba ya no compila, o al revés, o la salida es otra.
    A,
    /// Otro código de error u otra línea.
    B,
    /// Un aviso nuevo, o uno que ya no sale.
    D,
    /// Otra redacción de un mensaje, una etiqueta o una ayuda.
    C,
    /// Otro mensaje de pánico.
    E,
    /// Solo cómo se dibuja el mensaje.
    F,
    /// Un programa que antes no se comprobaba, o que ya no: ha cambiado el reto, no Rust.
    Otro,
}

impl Clase {
    /// ¿Hay que arreglar el reto antes de aceptar la instantánea?
    pub fn bloquea(self) -> bool {
        matches!(self, Clase::A | Clase::B | Clase::D)
    }

    fn que_hacer(self) -> &'static str {
        match self {
            Clase::A => {
                "el reto ya no es verdad: corrígelo, o retíralo y haz otro con un `id` nuevo"
            }
            Clase::B => {
                "actualiza `[verificacion]` y revisa las pistas, la explicación y la lámina"
            }
            Clase::D => "arregla el código o declara el aviso",
            Clase::C => "si `--verificar` dice que falta traducir algo, ajusta errores-rustc.toml",
            Clase::E => "casi siempre basta con aceptarlo",
            Clase::F => "mira cinco al azar y acéptalos juntos",
            Clase::Otro => "ha cambiado el reto: revísalo como siempre",
        }
    }
}

impl fmt::Display for Clase {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Clase::Otro => write!(f, "-"),
            letra => write!(f, "{letra:?}"),
        }
    }
}

/// Un cambio: el reto, su programa y qué ha pasado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cambio {
    pub clase: Clase,
    pub reto: String,
    pub programa: String,
    pub que: String,
}

/// Los cambios de todas las instantáneas que tienen una nueva al lado, de más a menos grave.
pub fn buscar(carpeta: &Path) -> Result<Vec<Cambio>, String> {
    let leer_carpeta = |ruta: &Path| {
        std::fs::read_dir(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))
    };
    let mut cambios = Vec::new();
    for distrito in leer_carpeta(carpeta)?.flatten() {
        if !distrito.path().is_dir() {
            continue;
        }
        for archivo in leer_carpeta(&distrito.path())?.flatten() {
            let nombre = archivo.file_name().to_string_lossy().into_owned();
            let Some(id) = nombre.strip_suffix(".snap.new") else {
                continue;
            };
            let Some(nueva) = instantaneas::leer_archivo(&archivo.path()) else {
                return Err(format!("no se entiende {}", archivo.path().display()));
            };
            match instantaneas::leer(&distrito.path(), id) {
                Some(vieja) => cambios.extend(comparar(&vieja, &nueva)),
                None => cambios.push(Cambio {
                    clase: Clase::Otro,
                    reto: id.to_string(),
                    programa: "todos".into(),
                    que: "es un reto nuevo".into(),
                }),
            }
        }
    }
    cambios.sort_by(|a, b| (a.clase, &a.reto).cmp(&(b.clase, &b.reto)));
    Ok(cambios)
}

/// Los programas se emparejan por su nombre, no por su puesto.
pub fn comparar(vieja: &Instantanea, nueva: &Instantanea) -> Vec<Cambio> {
    let por_nombre = |i: &Instantanea| -> BTreeMap<String, TrabajoGuardado> {
        let suyos = i.trabajos.iter().map(|t| (t.nombre.clone(), t.clone()));
        suyos.collect()
    };
    let (antes, ahora) = (por_nombre(vieja), por_nombre(nueva));
    let nombres: BTreeSet<&String> = antes.keys().chain(ahora.keys()).collect();
    let mut cambios = Vec::new();
    for nombre in nombres {
        let diferencia = match (antes.get(nombre), ahora.get(nombre)) {
            (Some(a), Some(b)) => diferencia(a, b),
            (None, _) => Some((Clase::Otro, "antes no se comprobaba".into())),
            (_, None) => Some((Clase::Otro, "ya no se comprueba".into())),
        };
        if let Some((clase, que)) = diferencia {
            cambios.push(Cambio {
                clase,
                reto: nueva.reto.clone(),
                programa: nombre.clone(),
                que,
            });
        }
    }
    cambios
}

/// La diferencia más grave entre las dos veces.
fn diferencia(antes: &TrabajoGuardado, ahora: &TrabajoGuardado) -> Option<(Clase, String)> {
    if antes.compila != ahora.compila {
        let que = match ahora.compila {
            true => "ahora compila",
            false => "ya no compila",
        };
        return Some((Clase::A, que.into()));
    }
    if antes.salida != ahora.salida {
        return Some((Clase::A, "imprime otra cosa".into()));
    }
    // Dos pánicos con otro texto son el mismo final contado de otra manera.
    let dos_panicos = matches!(
        (&antes.fin, &ahora.fin),
        (
            Some(FinPrograma::Panico { .. }),
            Some(FinPrograma::Panico { .. })
        )
    );
    if antes.fin != ahora.fin && !dos_panicos {
        return Some((Clase::A, "termina de otra forma".into()));
    }
    let errores = |t: &TrabajoGuardado| codigos(t, Diag::es_error);
    if errores(antes) != errores(ahora) {
        let que = format!("{} → {}", lista(&errores(antes)), lista(&errores(ahora)));
        return Some((Clase::B, que));
    }
    let avisos = |t: &TrabajoGuardado| codigos(t, Diag::es_aviso);
    if avisos(antes) != avisos(ahora) {
        let que = format!("{} → {}", lista(&avisos(antes)), lista(&avisos(ahora)));
        return Some((Clase::D, que));
    }
    let palabras = |t: &TrabajoGuardado| -> Vec<(String, Vec<String>)> {
        let diagnosticos = t.diagnosticos.iter();
        diagnosticos
            .map(|d| {
                let partes = d.partes.iter().map(|p| p.original.clone()).collect();
                (d.mensaje.clone(), partes)
            })
            .collect()
    };
    if palabras(antes) != palabras(ahora) {
        return Some((Clase::C, "rustc lo dice con otras palabras".into()));
    }
    if antes.fin != ahora.fin {
        return Some((Clase::E, "el pánico lleva otro texto".into()));
    }
    (antes != ahora).then(|| (Clase::F, "solo cambia el dibujo del mensaje".into()))
}

fn codigos(trabajo: &TrabajoGuardado, cuales: impl Fn(&Diag) -> bool) -> BTreeSet<String> {
    let suyos = trabajo.diagnosticos.iter().filter(|d| cuales(d));
    suyos
        .map(|d| match d.linea {
            Some(linea) => format!("{} en {linea}", d.codigo_o_sintaxis()),
            None => d.codigo_o_sintaxis(),
        })
        .collect()
}

fn lista(codigos: &BTreeSet<String>) -> String {
    match codigos.is_empty() {
        true => "ninguno".into(),
        false => codigos.iter().cloned().collect::<Vec<_>>().join(", "),
    }
}

/// El informe que se lee en la terminal.
pub fn informe(cambios: &[Cambio]) -> String {
    let mut texto = String::new();
    let clases: BTreeSet<Clase> = cambios.iter().map(|c| c.clase).collect();
    for clase in clases {
        let suyos: Vec<&Cambio> = cambios.iter().filter(|c| c.clase == clase).collect();
        texto += &format!(
            "Clase {clase}{}: {}. {}.\n",
            if clase.bloquea() { " (bloquea)" } else { "" },
            match suyos.len() {
                1 => "1 programa".to_string(),
                n => format!("{n} programas"),
            },
            clase.que_hacer()
        );
        for cambio in suyos {
            texto += &format!("  {} · {}: {}\n", cambio.reto, cambio.programa, cambio.que);
        }
        texto.push('\n');
    }
    texto
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn diag(nivel: &str, codigo: &str, linea: u32, mensaje: &str, texto: &str) -> Diag {
        Diag {
            nivel: nivel.into(),
            codigo: Some(codigo.into()),
            mensaje: mensaje.into(),
            archivo: None,
            linea: Some(linea),
            columna: None,
            texto: texto.into(),
            partes: Vec::new(),
            relacionadas: Vec::new(),
        }
    }

    fn trabajo(compila: bool, diagnosticos: Vec<Diag>) -> TrabajoGuardado {
        TrabajoGuardado {
            nombre: "original".into(),
            compila,
            diagnosticos,
            salida: compila.then(|| "7\n".into()),
            fin: compila.then_some(FinPrograma::Termina),
            ejecuciones_nativas_iguales: None,
        }
    }

    fn clase(antes: &TrabajoGuardado, ahora: &TrabajoGuardado) -> Option<Clase> {
        diferencia(antes, ahora).map(|(clase, _)| clase)
    }

    #[test]
    fn cada_cambio_tiene_su_clase() {
        let bien = trabajo(true, Vec::new());
        let mal = |linea, mensaje, texto| {
            trabajo(false, vec![diag("error", "E0382", linea, mensaje, texto)])
        };
        let prestado = mal(5, "borrow of moved value", "dibujo");
        assert_eq!(clase(&bien, &bien), None);
        assert_eq!(clase(&bien, &prestado), Some(Clase::A));
        let otra_salida = TrabajoGuardado {
            salida: Some("8\n".into()),
            ..bien.clone()
        };
        assert_eq!(clase(&bien, &otra_salida), Some(Clase::A));
        assert_eq!(
            clase(&prestado, &mal(6, "borrow of moved value", "dibujo")),
            Some(Clase::B)
        );
        assert_eq!(
            clase(&prestado, &mal(5, "use of moved value", "dibujo")),
            Some(Clase::C)
        );
        assert_eq!(
            clase(&prestado, &mal(5, "borrow of moved value", "otro")),
            Some(Clase::F)
        );
        let con_aviso = trabajo(
            true,
            vec![diag("warning", "unused_mut", 2, "variable", "dibujo")],
        );
        assert_eq!(clase(&bien, &con_aviso), Some(Clase::D));

        let panico = |mensaje: &str| TrabajoGuardado {
            fin: Some(FinPrograma::Panico {
                mensaje: mensaje.into(),
                linea: Some(3),
                archivo: None,
            }),
            ..bien.clone()
        };
        assert_eq!(clase(&bien, &panico("a")), Some(Clase::A));
        assert_eq!(clase(&panico("a"), &panico("b")), Some(Clase::E));
    }

    #[test]
    fn el_informe_va_de_mas_a_menos_grave() {
        let cambio = |clase, reto: &str| Cambio {
            clase,
            reto: reto.into(),
            programa: "original".into(),
            que: "algo".into(),
        };
        let texto = informe(&[cambio(Clase::F, "R05.1"), cambio(Clase::B, "R05.2")]);
        assert!(
            texto.starts_with("Clase B (bloquea): 1 programa."),
            "{texto}"
        );
        assert!(texto.contains("  R05.2 · original: algo\n"), "{texto}");
        assert!(texto.contains("Clase F: 1 programa."), "{texto}");
    }
}
