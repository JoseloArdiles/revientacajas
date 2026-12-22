//! Separar código Rust en fichas (*tokens*) con el analizador léxico real de `rustc`.
//!
//! Sirve para dos cosas: pintar el código con sus clases (palabra clave, texto, número...) y comparar
//! respuestas escritas ficha a ficha en vez de letra a letra (plan 6.7.3).

use std::fmt;

use rustc_lexer::{FrontmatterAllowed, LiteralKind, TokenKind, tokenize};
use serde::{Deserialize, Serialize};

/// Qué es cada trozo de código, con las clases que usa la interfaz para pintarlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum ClaseFicha {
    PalabraClave,
    Nombre,
    Macro,
    Texto,
    Numero,
    Comentario,
    Simbolo,
    Espacio,
}

/// Un trozo de código con su clase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Ficha {
    pub texto: String,
    pub clase: ClaseFicha,
}

const PALABRAS_CLAVE: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "false", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self",
    "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn",
];

/// Separa `codigo` en fichas. Al unir los textos de todas las fichas sale el código original.
pub fn separar_en_fichas(codigo: &str) -> Vec<Ficha> {
    let mut fichas: Vec<Ficha> = Vec::new();
    let mut inicio = 0usize;
    for token in tokenize(codigo, FrontmatterAllowed::No) {
        let fin = inicio + token.len as usize;
        let texto = &codigo[inicio..fin];
        let mut clase = clasificar(token.kind, texto);
        // `println` seguido de `!` es una macro: se marca el nombre y el `!` juntos.
        if token.kind == TokenKind::Bang
            && let Some(anterior) = fichas.last_mut()
            && anterior.clase == ClaseFicha::Nombre
        {
            anterior.clase = ClaseFicha::Macro;
            clase = ClaseFicha::Macro;
        }
        fichas.push(Ficha {
            texto: texto.to_string(),
            clase,
        });
        inicio = fin;
    }
    fichas
}

fn clasificar(tipo: TokenKind, texto: &str) -> ClaseFicha {
    match tipo {
        TokenKind::Whitespace => ClaseFicha::Espacio,
        TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } => ClaseFicha::Comentario,
        TokenKind::Ident | TokenKind::RawIdent => {
            if PALABRAS_CLAVE.contains(&texto) {
                ClaseFicha::PalabraClave
            } else {
                ClaseFicha::Nombre
            }
        }
        TokenKind::Literal { kind, .. } => match kind {
            LiteralKind::Int { .. } | LiteralKind::Float { .. } => ClaseFicha::Numero,
            _ => ClaseFicha::Texto,
        },
        _ => ClaseFicha::Simbolo,
    }
}

// ---------------------------------------------------------------------------------------------
// Comparar código
// ---------------------------------------------------------------------------------------------

/// Una ficha de las que cuentan al comparar: ni espacios ni comentarios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pieza<'a> {
    texto: &'a str,
    /// Es un signo que forma otro con el anterior: en `->`, el `>`. El analizador léxico los da por
    /// separado, pero `- >` no compila.
    pegada: bool,
}

/// Lo que impide leer un trozo de código como fichas. Su mensaje se enseña a quien juega.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FichaRara {
    ComillasSinCerrar,
    ComentarioSinCerrar,
    /// Un signo que Rust no usa.
    Signo(String),
}

impl fmt::Display for FichaRara {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FichaRara::ComillasSinCerrar => write!(f, "Hay unas comillas sin cerrar."),
            FichaRara::ComentarioSinCerrar => write!(f, "Hay un comentario `/*` sin cerrar."),
            // Las que ponen los móviles y los procesadores de texto.
            FichaRara::Signo(signo) if "“”„«»".contains(signo.as_str()) => write!(
                f,
                "En Rust las comillas son rectas: `\"` en lugar de `{signo}`."
            ),
            FichaRara::Signo(signo) if "´‘’".contains(signo.as_str()) => write!(
                f,
                "En Rust la comilla simple es recta: `'` en lugar de `{signo}`."
            ),
            FichaRara::Signo(signo) => write!(f, "Rust no usa el signo `{signo}`."),
        }
    }
}

/// ¿Son el mismo código? No cuentan los espacios que no cambian nada ni los comentarios. Todo lo demás
/// sí: `1_000` no es `1000`, ni `"hola "` es `"hola"`.
///
/// Lo que no se puede leer solo es igual a sí mismo: así un reto puede conocer `"hola`, con las
/// comillas sin cerrar.
pub(crate) fn mismo_codigo(a: &str, b: &str) -> bool {
    match (piezas(a), piezas(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.trim() == b.trim(),
    }
}

/// ¿Se puede leer como código de Rust?
pub(crate) fn legible(codigo: &str) -> Result<(), FichaRara> {
    piezas(codigo).map(|_| ())
}

fn piezas(codigo: &str) -> Result<Vec<Pieza<'_>>, FichaRara> {
    let mut lista = Vec::new();
    let mut inicio = 0;
    // El signo justo anterior, si no hay nada en medio.
    let mut signo_anterior = "";
    for token in tokenize(codigo, FrontmatterAllowed::No) {
        let texto = &codigo[inicio..inicio + token.len as usize];
        inicio += token.len as usize;
        match token.kind {
            TokenKind::BlockComment {
                terminated: false, ..
            } => return Err(FichaRara::ComentarioSinCerrar),
            TokenKind::Whitespace
            | TokenKind::LineComment { .. }
            | TokenKind::BlockComment { .. } => {
                signo_anterior = "";
                continue;
            }
            TokenKind::Literal { kind, .. } if !esta_cerrado(kind) => {
                return Err(FichaRara::ComillasSinCerrar);
            }
            TokenKind::Unknown | TokenKind::InvalidIdent => {
                return Err(FichaRara::Signo(texto.to_string()));
            }
            _ => {}
        }
        lista.push(Pieza {
            texto,
            pegada: forman_otro(signo_anterior, texto),
        });
        signo_anterior = texto;
    }
    Ok(lista)
}

fn esta_cerrado(literal: LiteralKind) -> bool {
    match literal {
        LiteralKind::Int { .. } | LiteralKind::Float { .. } => true,
        LiteralKind::Char { terminated }
        | LiteralKind::Byte { terminated }
        | LiteralKind::Str { terminated }
        | LiteralKind::ByteStr { terminated }
        | LiteralKind::CStr { terminated } => terminated,
        LiteralKind::RawStr { n_hashes }
        | LiteralKind::RawByteStr { n_hashes }
        | LiteralKind::RawCStr { n_hashes } => n_hashes.is_some(),
    }
}

/// ¿Leería Rust estos dos signos seguidos como uno solo? Es lo que distingue `->` de `- >`. Con los
/// demás (`(&`, `*&`...) da igual que haya un espacio.
fn forman_otro(anterior: &str, signo: &str) -> bool {
    match signo {
        "=" => anterior.len() == 1 && "=<>!+-*/%^&|.".contains(anterior),
        ">" => matches!(anterior, "-" | "=" | ">"),
        "<" | "&" | "|" | ":" | "." => anterior == signo,
        "-" => anterior == "<",
        _ => false,
    }
}

/// Los nombres que hay en una línea, también dentro de las llaves de un texto: `println!("{paradas}")`
/// usa `paradas`.
pub(crate) fn nombres(codigo: &str) -> Vec<String> {
    let mut lista = Vec::new();
    for ficha in separar_en_fichas(codigo) {
        match ficha.clase {
            ClaseFicha::Nombre => lista.push(ficha.texto),
            ClaseFicha::Texto => lista.extend(
                ficha
                    .texto
                    .split('{')
                    .skip(1)
                    .map(|trozo| {
                        trozo
                            .chars()
                            .take_while(|c| c.is_alphanumeric() || *c == '_')
                            .collect::<String>()
                    })
                    .filter(|nombre| nombre.starts_with(|c: char| c.is_alphabetic() || c == '_')),
            ),
            _ => {}
        }
    }
    lista
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn unir_las_fichas_devuelve_el_codigo() {
        let codigo = "fn main() {\n    println!(\"hola {}\", 42); // saludo\n}\n";
        let unido: String = separar_en_fichas(codigo)
            .into_iter()
            .map(|f| f.texto)
            .collect();
        assert_eq!(unido, codigo);
    }

    #[test]
    fn reconoce_las_clases() {
        let fichas = separar_en_fichas("let x = 5; println!(\"a\");");
        let clase_de = |texto: &str| fichas.iter().find(|f| f.texto == texto).map(|f| f.clase);
        assert_eq!(clase_de("let"), Some(ClaseFicha::PalabraClave));
        assert_eq!(clase_de("x"), Some(ClaseFicha::Nombre));
        assert_eq!(clase_de("5"), Some(ClaseFicha::Numero));
        assert_eq!(clase_de("println"), Some(ClaseFicha::Macro));
        assert_eq!(clase_de("\"a\""), Some(ClaseFicha::Texto));
    }

    /// La tabla de 6.7.3, y lo que `rustc` acepta con o sin espacio.
    #[test]
    fn el_mismo_codigo_aunque_cambien_los_espacios() {
        for (canonica, escrita) in [
            ("&str", "& str"),
            ("n * 3", "n*3"),
            ("n * 3", "n * 3 // el triple"),
            ("texto.len()", "texto . len( )"),
            ("guardar(&botin)", "guardar( &botin )"),
            ("*&x", "* &x"),
            ("println!(\"a\")", "println! ( \"a\" )"),
        ] {
            assert!(mismo_codigo(canonica, escrita), "{canonica} y {escrita}");
        }
        for (canonica, escrita) in [
            ("-> u32", "- > u32"),
            ("String::from", "String : : from"),
            ("0..3", "0 . . 3"),
            ("0..=3", "0.. =3"),
            ("a >= b", "a > = b"),
            ("a && b", "a & & b"),
            ("&mut botin", "&mutbotin"),
            ("\"hola\"", "\"hola \""),
            ("1000", "1_000"),
            ("n * 3", "n * 3;"),
            ("Ficha::Verde(cantidad)", "Ficha::Verde(c)"),
        ] {
            assert!(!mismo_codigo(canonica, escrita), "{canonica} y {escrita}");
        }
    }

    #[test]
    fn lo_que_no_es_codigo_dice_por_que() {
        let motivo = |codigo| legible(codigo).unwrap_err().to_string();
        assert_eq!(motivo("\"hola"), "Hay unas comillas sin cerrar.");
        assert_eq!(motivo("1 /* uno"), "Hay un comentario `/*` sin cerrar.");
        assert!(motivo("“hola”").contains("rectas: `\"` en lugar de `“`"));
        assert!(motivo("´a´").contains("`'` en lugar de `´`"));
        assert!(motivo("n × 3").contains("`×`"));
        assert_eq!(legible("return n * 3;"), Ok(()));
        assert!(mismo_codigo("\"hola", " \"hola"));
        assert!(!mismo_codigo("\"hola", "\"hola\""));
    }

    #[test]
    fn encuentra_los_nombres_tambien_dentro_de_un_texto() {
        assert_eq!(
            nombres("println!(\"{linea}: {{no}} {paradas:>5} {}\", total);"),
            ["linea", "no", "paradas", "total"]
        );
        assert_eq!(nombres("while paradas > 0 {"), ["paradas"]);
    }
}
