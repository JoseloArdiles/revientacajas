//! Validación rápida del guion, sin compilar nada (plan 6.9.8, garantías 5, 6, 7 y 10).
//!
//! Lo que se comprueba aquí es la **forma**: que cada línea con código tenga su paso, que un guion
//! que no compila no imprima, que cada variable que nombra un paso aparezca de verdad en su línea...
//! Lo que el programa **hace** (si compila, qué error da) lo comprueba [`crate::verificar`]
//! contra el comprobador de juguete y contra `rustc`.

use rustc_lexer::{FrontmatterAllowed, LiteralKind, TokenKind, tokenize};

use crate::guion::{Guion, Op, ResultadoDeclarado};

/// Largo máximo del título (6.6 y formato de guion).
pub const MAXIMO_TITULO: usize = 48;
/// Largo máximo de una narración.
pub const MAXIMO_NARRACION: usize = 220;

/// Devuelve todos los problemas de forma del guion. Vacío: el guion está bien escrito.
pub fn validar(guion: &Guion) -> Vec<String> {
    let mut problemas = Vec::new();
    if !id_valido(&guion.id) {
        problemas.push(format!(
            "id «{}»: tiene que ser G + dos cifras + guion + minúsculas, como G05-mover-string",
            guion.id
        ));
    }
    let largo = guion.titulo.chars().count();
    if largo == 0 || largo > MAXIMO_TITULO {
        problemas.push(format!(
            "titulo: {largo} caracteres; tiene que tener entre 1 y {MAXIMO_TITULO}"
        ));
    }
    if guion.escena != "memoria" {
        problemas.push(format!(
            "escena «{}»: de momento solo existe «memoria»",
            guion.escena
        ));
    }
    if guion.pasos.is_empty() {
        problemas.push("el guion no tiene ningún [[paso]]".into());
    }

    let lineas: Vec<&str> = guion.codigo.lines().collect();
    let variables = variables_por_linea(&guion.codigo);
    let no_compila = matches!(guion.resultado, ResultadoDeclarado::NoCompila { .. });
    if let ResultadoDeclarado::NoCompila { errores } = &guion.resultado
        && errores.is_empty()
    {
        problemas.push("resultado: «no_compila» sin ningún error declarado".into());
    }

    for (i, paso) in guion.pasos.iter().enumerate() {
        let n = i + 1;
        let linea = paso.linea as usize;
        if linea == 0 || linea > lineas.len() {
            problemas.push(format!(
                "paso {n}: la línea {linea} no existe (el código tiene {})",
                lineas.len()
            ));
            continue;
        }
        let largo = paso.narracion.chars().count();
        if largo == 0 || largo > MAXIMO_NARRACION {
            problemas.push(format!(
                "paso {n}: la narración tiene {largo} caracteres; tiene que tener entre 1 y {MAXIMO_NARRACION}"
            ));
        }
        if paso.ops.is_empty() {
            problemas.push(format!("paso {n}: no tiene ninguna operación"));
        }
        for op in &paso.ops {
            if no_compila && matches!(op, Op::Imprimir { .. }) {
                problemas.push(format!(
                    "paso {n}: `imprimir` en un guion que no compila: un programa que no compila no imprime nada (garantía 7)"
                ));
            }
            // Cada variable que nombra el paso tiene que estar escrita en su línea de código.
            // Así un paso no puede contar algo de una variable que esa línea ni menciona.
            for v in op.variables() {
                if !variables[linea - 1].iter().any(|x| x == v) {
                    problemas.push(format!(
                        "paso {n}: la línea {linea} no menciona `{v}` («{}»)",
                        lineas[linea - 1].trim()
                    ));
                }
            }
        }
    }

    // Cobertura (garantía 5): cada línea con código tiene un paso o un motivo para saltarla.
    for (i, texto) in lineas.iter().enumerate() {
        let linea = (i + 1) as u16;
        let con_paso = guion.pasos.iter().any(|p| p.linea == linea);
        let saltada = guion.lineas_sin_paso.iter().find(|s| s.linea == linea);
        match (tiene_codigo(texto), con_paso, saltada) {
            (true, false, None) => problemas.push(format!(
                "la línea {linea} tiene código y ningún paso: añade un paso o ponla en lineas_sin_paso con su motivo"
            )),
            (_, true, Some(_)) => problemas.push(format!(
                "la línea {linea} está en lineas_sin_paso pero tiene un paso"
            )),
            (false, _, Some(_)) => problemas.push(format!(
                "la línea {linea} está en lineas_sin_paso pero no tiene código"
            )),
            (_, _, Some(s)) if s.motivo.trim().is_empty() => problemas.push(format!(
                "la línea {linea} está en lineas_sin_paso sin motivo"
            )),
            _ => {}
        }
    }
    problemas
}

/// `G05-mover-string`: G, dos cifras, guion y palabras en minúsculas separadas por guiones.
fn id_valido(id: &str) -> bool {
    let b = id.as_bytes();
    if b.len() < 5 || b[0] != b'G' || !b[1].is_ascii_digit() || !b[2].is_ascii_digit() {
        return false;
    }
    let Some(resto) = id.get(3..).and_then(|r| r.strip_prefix('-')) else {
        return false;
    };
    resto.split('-').all(|p| {
        !p.is_empty()
            && p.bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

/// ¿Tiene código esta línea? No cuentan las vacías, las que solo cierran o abren un bloque
/// (`}`, `{`) ni los comentarios.
fn tiene_codigo(linea: &str) -> bool {
    let t = linea.trim();
    !(t.is_empty() || t == "}" || t == "{" || t == "};" || t.starts_with("//"))
}

/// Los nombres que aparecen en cada línea del código: identificadores y, dentro de las cadenas de
/// `println!`, los `{nombre}` de los argumentos en línea. Usa el analizador léxico real de `rustc`.
pub fn variables_por_linea(codigo: &str) -> Vec<Vec<String>> {
    let mut lineas = vec![Vec::new(); codigo.lines().count().max(1)];
    let mut linea = 0usize;
    let mut inicio = 0usize;
    for token in tokenize(codigo, FrontmatterAllowed::No) {
        let fin = inicio + token.len as usize;
        let texto = &codigo[inicio..fin];
        let destino = linea.min(lineas.len() - 1);
        match token.kind {
            TokenKind::Ident | TokenKind::RawIdent => {
                lineas[destino].push(texto.trim_start_matches("r#").to_string());
            }
            TokenKind::Literal {
                kind: LiteralKind::Str { .. } | LiteralKind::RawStr { .. },
                ..
            } => lineas[destino].extend(argumentos_en_linea(texto)),
            _ => {}
        }
        linea += texto.matches('\n').count();
        inicio = fin;
    }
    lineas
}

/// `"{maleta} y {copia:?}"` → `maleta`, `copia`. Las llaves dobles `{{` no cuentan.
fn argumentos_en_linea(cadena: &str) -> Vec<String> {
    let mut nombres = Vec::new();
    let mut letras = cadena.chars().peekable();
    while let Some(c) = letras.next() {
        if c != '{' {
            continue;
        }
        if letras.peek() == Some(&'{') {
            letras.next();
            continue;
        }
        let mut nombre = String::new();
        while let Some(&c) = letras.peek() {
            if c.is_alphanumeric() || c == '_' {
                nombre.push(c);
                letras.next();
            } else {
                break;
            }
        }
        if !nombre.is_empty() && !nombre.starts_with(|c: char| c.is_ascii_digit()) {
            nombres.push(nombre);
        }
    }
    nombres
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_las_variables_de_cada_linea() {
        let codigo =
            "fn main() {\n    let botin = 5;\n    println!(\"{botin} y {{no}} {x:?}\");\n}\n";
        let v = variables_por_linea(codigo);
        assert_eq!(v[0], vec!["fn", "main"]);
        assert_eq!(v[1], vec!["let", "botin"]);
        assert_eq!(v[2], vec!["println", "botin", "x"]);
    }

    #[test]
    fn ids_validos() {
        assert!(id_valido("G05-mover-string"));
        assert!(id_valido("G06-dos-pases-de-obra"));
        assert!(!id_valido("G5-mover"));
        assert!(!id_valido("G05-Mover"));
        assert!(!id_valido("G05-mover--string"));
    }
}
