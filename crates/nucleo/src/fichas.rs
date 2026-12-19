//! Separar código Rust en fichas (*tokens*) con el analizador léxico real de `rustc`.
//!
//! Sirve para dos cosas: pintar el código con sus clases (palabra clave, texto, número...) y,
//! más adelante, comparar respuestas escritas ficha a ficha en vez de letra a letra (plan 6.7).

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
}
