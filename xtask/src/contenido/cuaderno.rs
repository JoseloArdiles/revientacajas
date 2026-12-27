//! `cuaderno.<huella>.json`: lo que solo se lee en el Cuaderno (plan 4.9.5).
//!
//! De cada término del glosario, su ejemplo, lo que la metáfora no dice y su lámina; de cada artículo del
//! Escribano, un programa al que `rustc` le pone ese error. Se escriben en `glosario.toml` y en
//! `errores-rustc.toml`, con lo demás de cada uno, pero viajan aparte: las etiquetas de equipaje y las fichas de las
//! ruedas no los enseñan, así que solo los descarga quien abre el Cuaderno.
//!
//! Un ejemplo son unas pocas líneas sueltas. Para comprobarlo se meten dentro de un `main`, salvo que ya traigan el
//! suyo. Si les falta algo para compilar, va en líneas que empiezan por `# `, como en la documentación de Rust: se
//! compilan y no se enseñan.

use std::collections::{BTreeMap, BTreeSet};

use nucleo::contenido::VERSION_CONTENIDO;
use serde::Serialize;

use super::Problemas;
use super::catalogos::Catalogos;
use super::ejecucion::{Diag, Encargo, Entorno, Hecho, Programa, compilar_y_ejecutar};
use super::textos::{self, TerminoProhibido};
use super::verificar::en_paralelo;

/// Lo que cabe sin partir líneas en la hoja del Cuaderno, también en un móvil.
const LINEAS: usize = 6;
const COLUMNAS: usize = 60;

/// El archivo, tal como lo lee la interfaz. El núcleo no lo usa.
#[derive(Debug, Serialize)]
pub struct Cuaderno {
    pub version: u32,
    /// Por el `id` del término.
    pub terminos: BTreeMap<String, DelTermino>,
    /// El ejemplo de cada código de error.
    pub errores: BTreeMap<String, String>,
}

/// Lo que el Cuaderno añade a un término del glosario.
#[derive(Debug, Serialize)]
pub struct DelTermino {
    pub ejemplo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_dice: Option<String>,
    /// La lámina que lo dibuja.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guion: Option<String>,
}

/// Lo que va en el archivo, si hay algo.
pub fn compilar(catalogos: &Catalogos) -> Option<Cuaderno> {
    let terminos = catalogos.glosario.fuente.termino.iter();
    let errores = catalogos.errores.fuente.error.iter();
    let cuaderno = Cuaderno {
        version: VERSION_CONTENIDO,
        terminos: terminos
            .map(|t| {
                let suyo = DelTermino {
                    ejemplo: visible(&t.ejemplo),
                    no_dice: t.no_dice.clone(),
                    guion: t.guion.clone(),
                };
                (t.id.clone(), suyo)
            })
            .collect(),
        errores: errores
            .filter_map(|e| Some((e.codigo.clone(), visible(e.ejemplo.as_ref()?))))
            .collect(),
    };
    (!cuaderno.terminos.is_empty() || !cuaderno.errores.is_empty()).then_some(cuaderno)
}

fn escondida(linea: &str) -> bool {
    linea == "#" || linea.starts_with("# ")
}

/// Lo que se lee: sin las líneas que solo están para que compile.
fn visible(ejemplo: &str) -> String {
    let lineas = ejemplo.lines().filter(|l| !escondida(l));
    lineas.collect::<Vec<_>>().join("\n")
}

/// El programa entero, para `rustc`.
fn programa(ejemplo: &str) -> String {
    let lineas = ejemplo.lines().map(|l| match escondida(l) {
        true => l[1..].trim_start(),
        false => l,
    });
    let codigo = lineas.collect::<Vec<_>>().join("\n");
    match codigo.lines().any(|l| l.starts_with("fn main(")) {
        true => codigo + "\n",
        false => format!("fn main() {{\n{codigo}\n}}\n"),
    }
}

/// Lo que se puede mirar de un ejemplo sin compilarlo.
pub fn validar_ejemplo(
    ejemplo: &str,
    (ruta, texto): (&str, &str),
    terminos: &[TerminoProhibido],
    campo: &str,
    problemas: &mut Problemas,
) {
    let campo = format!("{campo}.ejemplo");
    let se_ve = visible(ejemplo);
    let mut error = |mensaje: String| problemas.error(ruta, &campo, mensaje);
    if se_ve.trim().is_empty() {
        error("está vacío: pon de 1 a 4 líneas de código".into());
        return;
    }
    if ejemplo.contains('\t') {
        error("tiene tabuladores: usa 4 espacios".into());
    }
    let lineas = se_ve.lines().count();
    if lineas > LINEAS {
        error(format!("{lineas} líneas (máximo {LINEAS}): acórtalo"));
    }
    if let Some(larga) = se_ve.lines().find(|l| l.chars().count() > COLUMNAS) {
        error(format!(
            "«{larga}» pasa de {COLUMNAS} columnas: en un móvil no cabe"
        ));
    }
    textos::revisar_terminos(&se_ve, texto, terminos, ruta, &campo, problemas);
}

/// Los artículos sin ejemplo, en un solo aviso.
pub fn avisar_de_los_que_faltan(catalogos: &Catalogos, problemas: &mut Problemas) {
    let errores = &catalogos.errores;
    let todos = errores.fuente.error.iter();
    let sin: Vec<&str> = todos
        .filter(|e| e.ejemplo.is_none())
        .map(|e| e.codigo.as_str())
        .collect();
    if !sin.is_empty() && sin.len() < errores.fuente.error.len() {
        let mensaje = format!(
            "hay {} artículos sin `ejemplo` para el Cuaderno: {}",
            sin.len(),
            sin.join(", ")
        );
        problemas.aviso(&errores.ruta, "ejemplo", mensaje);
    }
}

/// El de E0601 es justo un programa sin `main`: no se le puede poner.
const SIN_MAIN: &str = "E0601";

/// Compila todos los ejemplos: los de los términos tienen que valer, y los de los artículos, dar su error y ningún otro.
/// Devuelve cuántos son.
pub fn verificar(
    catalogos: &Catalogos,
    entorno: &Entorno,
    hilos: usize,
    problemas: &mut Problemas,
) -> usize {
    let glosario = &catalogos.glosario;
    let errores = &catalogos.errores;
    let de_terminos = glosario.fuente.termino.iter().map(|t| {
        // En unas líneas sueltas siempre hay algo que no se usa.
        let codigo = format!("#![allow(unused)]\n{}", programa(&t.ejemplo));
        (
            &glosario.ruta,
            format!("[[termino]] {}", t.id),
            codigo,
            None,
        )
    });
    let de_errores = errores.fuente.error.iter().filter_map(|e| {
        let ejemplo = e.ejemplo.as_ref()?;
        let codigo = match e.codigo == SIN_MAIN {
            true => ejemplo.clone(),
            false => programa(ejemplo),
        };
        let campo = format!("[[error]] {}", e.codigo);
        Some((&errores.ruta, campo, codigo, Some(e.codigo.as_str())))
    });
    let todos: Vec<_> = de_terminos.chain(de_errores).collect();
    let encargo = Encargo {
        ejecutar: false,
        nativo: false,
    };
    let hechos = en_paralelo(&todos, hilos, |(_, _, codigo, _)| {
        compilar_y_ejecutar(entorno, &Programa::suelto(codigo.clone()), "", &[], encargo)
    });
    for ((ruta, campo, _, esperado), hecho) in todos.iter().zip(&hechos) {
        if let Some(fallo) = lo_que_no_cuadra(*esperado, hecho) {
            problemas.error(ruta, format!("{campo}.ejemplo"), fallo);
        }
    }
    todos.len()
}

fn lo_que_no_cuadra(esperado: Option<&str>, hecho: &Hecho) -> Option<String> {
    if let Some(fallo) = &hecho.fallo {
        return Some(fallo.clone());
    }
    let es_error = |d: &&Diag| d.nivel == "error";
    let primero = hecho.diagnosticos.iter().find(es_error);
    let Some(esperado) = esperado else {
        let primero = primero?;
        return Some(format!(
            "no compila: {} ({})",
            primero.mensaje,
            primero.codigo_o_sintaxis()
        ));
    };
    // El último, «aborting due to 1 previous error», no es de ninguna línea. Con un error, los avisos no cuentan.
    let con_linea = hecho.diagnosticos.iter().filter(|d| d.linea.is_some());
    let suyos = con_linea.filter(|d| primero.is_none() || es_error(d));
    let salen: BTreeSet<String> = suyos.map(Diag::codigo_o_sintaxis).collect();
    (salen.len() != 1 || !salen.contains(esperado)).then(|| {
        let salen: Vec<_> = salen.into_iter().collect();
        format!("tenía que dar solo {esperado}, y da [{}]", salen.join(", "))
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_lineas_con_almohadilla_se_compilan_y_no_se_ven() {
        let ejemplo = "# struct Caja;\n#[derive(Clone)]\nstruct Llave;\n#\nlet caja = Caja;";
        assert_eq!(
            visible(ejemplo),
            "#[derive(Clone)]\nstruct Llave;\nlet caja = Caja;"
        );
        assert_eq!(
            programa(ejemplo),
            "fn main() {\nstruct Caja;\n#[derive(Clone)]\nstruct Llave;\n\nlet caja = Caja;\n}\n"
        );
        // El que ya trae su `main` se queda como está.
        assert_eq!(
            programa("# fn main() {}\nmod a {}"),
            "fn main() {}\nmod a {}\n"
        );
    }
}
