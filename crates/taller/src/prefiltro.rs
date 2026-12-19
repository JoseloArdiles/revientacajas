//! El prefiltro: lo que se rechaza **antes** de compilar (plan 6.10.8).
//!
//! Trabaja sobre las fichas del analizador léxico de `rustc`, que nunca falla aunque el código esté
//! a medio escribir. No pretende detener a quien quiera hacer trampas en su propio equipo: evita
//! que un programa lea archivos o variables **al compilar** por accidente.

use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

/// Límites del canon (d.17).
pub const MAX_BYTES: usize = 16 * 1024;
pub const MAX_LINEAS: usize = 400;

/// Macros que leen archivos o variables al compilar, o meten ensamblador.
const MACROS_PROHIBIDAS: &[&str] = &[
    "include_str",
    "include_bytes",
    "include",
    "option_env",
    "env",
    "asm",
    "global_asm",
    "naked_asm",
];

/// Atributos permitidos fuera de los internos `#![allow(...)]`.
const ATRIBUTOS_PERMITIDOS: &[&str] = &[
    "derive",
    "allow",
    "warn",
    "deny",
    "test",
    "cfg",
    "should_panic",
    "ignore",
    "must_use",
    "inline",
    "doc",
];

struct Ficha<'a> {
    tipo: TokenKind,
    texto: &'a str,
    linea: usize,
}

/// Devuelve `Err` con un mensaje en español si el código no se puede compilar en el taller.
pub fn revisar(codigo: &str) -> Result<(), String> {
    if codigo.len() > MAX_BYTES {
        return Err(format!(
            "Tu código ocupa {} KB y el taller admite hasta {} KB.",
            codigo.len() / 1024,
            MAX_BYTES / 1024
        ));
    }
    let lineas = codigo.lines().count();
    if lineas > MAX_LINEAS {
        return Err(format!(
            "Tu código tiene {lineas} líneas y el taller admite hasta {MAX_LINEAS}."
        ));
    }

    let fichas = fichas_utiles(codigo);
    for (i, ficha) in fichas.iter().enumerate() {
        let siguiente = fichas.get(i + 1);
        let nombre = nombre_ident(ficha);

        if let Some(nombre) = nombre {
            // Una macro prohibida: nombre seguido de `!` (pero no de `!=`).
            if MACROS_PROHIBIDAS.contains(&nombre)
                && siguiente.is_some_and(|s| s.tipo == TokenKind::Bang)
                && fichas.get(i + 2).is_none_or(|s| s.tipo != TokenKind::Eq)
            {
                return Err(format!(
                    "Línea {}: `{nombre}!` lee archivos o variables al compilar, y el taller no \
                     lo permite.",
                    ficha.linea
                ));
            }
            if nombre.starts_with("__arnes") || nombre.starts_with("__pruebas") {
                return Err(format!(
                    "Línea {}: `{nombre}` es un nombre reservado del taller. Usa otro.",
                    ficha.linea
                ));
            }
            if nombre == "unsafe" || nombre == "extern" {
                return Err(format!(
                    "Línea {}: el taller no admite `{nombre}`. Ningún reto lo necesita.",
                    ficha.linea
                ));
            }
            if nombre == "use" {
                revisar_use(&fichas[i..])?;
            }
            if nombre == "mod"
                && let (Some(modulo), Some(despues)) = (siguiente, fichas.get(i + 2))
                && despues.tipo == TokenKind::Semi
            {
                return Err(format!(
                    "Línea {}: `mod {};` buscaría otro archivo en el disco. Escribe el módulo \
                     con su cuerpo: `mod {} {{ ... }}`.",
                    ficha.linea, modulo.texto, modulo.texto
                ));
            }
        }

        if ficha.tipo == TokenKind::Pound {
            revisar_atributo(&fichas[i..])?;
        }
    }
    Ok(())
}

/// Rechaza `use ... prohibida as otro;`, que permitiría llamar a la macro con otro nombre.
fn revisar_use(fichas: &[Ficha<'_>]) -> Result<(), String> {
    let fin = fichas
        .iter()
        .position(|f| f.tipo == TokenKind::Semi)
        .unwrap_or(fichas.len());
    let tramo = &fichas[..fin];
    for (i, ficha) in tramo.iter().enumerate() {
        if let Some(nombre) = nombre_ident(ficha)
            && MACROS_PROHIBIDAS.contains(&nombre)
            && tramo.get(i + 1).and_then(nombre_ident) == Some("as")
        {
            return Err(format!(
                "Línea {}: `use ... {nombre} as ...` daría otro nombre a una macro que lee \
                 archivos o variables al compilar, y el taller no lo permite.",
                ficha.linea
            ));
        }
    }
    Ok(())
}

/// Lista blanca de atributos. `fichas[0]` es el `#`.
fn revisar_atributo(fichas: &[Ficha<'_>]) -> Result<(), String> {
    let linea = fichas[0].linea;
    let mut i = 1;
    let interno = fichas.get(i).is_some_and(|f| f.tipo == TokenKind::Bang);
    if interno {
        i += 1;
    }
    if fichas
        .get(i)
        .is_none_or(|f| f.tipo != TokenKind::OpenBracket)
    {
        return Ok(()); // Un `#` suelto: lo juzga el compilador.
    }
    let nombre = fichas.get(i + 1).and_then(nombre_ident).unwrap_or("");
    // Lo que hay dentro de los corchetes, hasta el `]` que los cierra.
    let mut profundidad = 0;
    let mut dentro = Vec::new();
    for ficha in &fichas[i..] {
        match ficha.tipo {
            TokenKind::OpenBracket => profundidad += 1,
            TokenKind::CloseBracket => {
                profundidad -= 1;
                if profundidad == 0 {
                    break;
                }
            }
            _ => {}
        }
        dentro.push(ficha);
    }

    if interno {
        if nombre != "allow" {
            return Err(format!(
                "Línea {linea}: el taller solo admite `#![allow(...)]` como atributo interno."
            ));
        }
        return Ok(());
    }
    if !ATRIBUTOS_PERMITIDOS.contains(&nombre) {
        return Err(format!(
            "Línea {linea}: el taller no admite el atributo `#[{nombre}]`. Admite derive, allow, \
             warn, deny, test, cfg(test), should_panic, ignore, must_use, inline y doc."
        ));
    }
    let palabras: Vec<&str> = dentro.iter().filter_map(|f| nombre_ident(f)).collect();
    if nombre == "cfg" && palabras != ["cfg", "test"] {
        return Err(format!(
            "Línea {linea}: el taller solo admite `#[cfg(test)]`."
        ));
    }
    if nombre == "doc" && palabras.contains(&"include") {
        return Err(format!(
            "Línea {linea}: `#[doc = include_str!(...)]` leería un archivo al compilar."
        ));
    }
    Ok(())
}

/// Las fichas sin espacios ni comentarios, con su número de línea.
fn fichas_utiles(codigo: &str) -> Vec<Ficha<'_>> {
    let mut fichas = Vec::new();
    let mut inicio = 0usize;
    let mut linea = 1usize;
    for token in tokenize(codigo, FrontmatterAllowed::No) {
        let fin = inicio + token.len as usize;
        let texto = &codigo[inicio..fin];
        let es_relleno = matches!(
            token.kind,
            TokenKind::Whitespace | TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        );
        if !es_relleno {
            fichas.push(Ficha {
                tipo: token.kind,
                texto,
                linea,
            });
        }
        linea += texto.matches('\n').count();
        inicio = fin;
    }
    fichas
}

/// El nombre de un identificador, quitando el `r#` de los identificadores crudos.
fn nombre_ident<'a>(ficha: &Ficha<'a>) -> Option<&'a str> {
    match ficha.tipo {
        TokenKind::Ident => Some(ficha.texto),
        TokenKind::RawIdent => Some(ficha.texto.trim_start_matches("r#")),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::revisar;

    fn rechaza(codigo: &str) {
        assert!(revisar(codigo).is_err(), "debería rechazar:\n{codigo}");
    }
    fn acepta(codigo: &str) {
        if let Err(e) = revisar(codigo) {
            panic!("debería aceptar:\n{codigo}\nmotivo: {e}");
        }
    }

    #[test]
    fn rechaza_leer_archivos_y_variables_al_compilar() {
        rechaza(r#"fn main() { let s = include_str!("C:/Windows/win.ini"); }"#);
        rechaza(r#"fn main() { let s = r#include_str!("x"); }"#);
        rechaza(r#"fn main() { let p = env!("PATH"); }"#);
        rechaza("use std::include_str as leer;\nfn main() {}");
        rechaza("use std::env as e;\nfn main() { let p = e!(\"PATH\"); }");
        rechaza("#[doc = include_str!(\"x\")]\nfn main() {}");
    }

    #[test]
    fn admite_std_env_como_ruta() {
        acepta("fn main() { let a: Vec<String> = std::env::args().collect(); }");
        acepta("use std::env;\nfn main() { let v = env::var(\"IGNORAR_MAYUSCULAS\"); }");
        acepta("fn main() { let env = 3; if env != 4 {} }");
    }

    #[test]
    fn rechaza_atributos_fuera_de_la_lista_blanca() {
        rechaza("#[cfg_attr(test, path = \"x.rs\")]\nmod a {}");
        rechaza("#[debugger_visualizer(natvis_file = \"x.natvis\")]\nfn main() {}");
        rechaza("#[path = \"x.rs\"]\nmod a {}");
        rechaza("#![no_std]\nfn main() {}");
        rechaza("#[cfg(windows)]\nfn f() {}");
        acepta(
            "#![allow(dead_code)]\n#[derive(Debug, Clone)]\nstruct A;\n#[cfg(test)]\nmod t {}\nfn main() {}",
        );
    }

    #[test]
    fn rechaza_unsafe_extern_arnes_y_mod_sin_cuerpo() {
        rechaza("fn main() { unsafe { } }");
        rechaza("extern \"C\" { fn f(); }\nfn main() {}");
        rechaza("fn main() { println!(\"{} ok\", __arnes::FICHA); }");
        rechaza("mod banda;\nfn main() {}");
        acepta("mod banda { pub fn f() {} }\nfn main() { banda::f(); }");
    }

    #[test]
    fn rechaza_codigo_demasiado_largo() {
        rechaza(&"// x\n".repeat(401));
        rechaza(&"a".repeat(17 * 1024));
    }
}
