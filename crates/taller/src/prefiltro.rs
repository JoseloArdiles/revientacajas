//! El prefiltro: lo que se rechaza **antes** de compilar (plan 6.10.8).
//!
//! Trabaja sobre las fichas del analizador léxico de `rustc`, que nunca falla aunque el código esté
//! a medio escribir. No pretende detener a quien quiera hacer trampas en su propio equipo: evita
//! que un programa lea archivos o variables **al compilar** por accidente.

use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

use crate::compilar::Archivo;

/// Límites del canon (d.17), para todo el código del jugador junto (todos sus archivos).
pub const MAX_BYTES: usize = 16 * 1024;
pub const MAX_LINEAS: usize = 400;
/// Hasta 6 archivos si el reto los admite (tabla de 6.10.5).
pub const MAX_ARCHIVOS: usize = 6;

/// En una etapa de `examples/` solo cuenta el código. Con sus comentarios ocupa más, así que el
/// archivo entero lleva además este tope (plan 6.10.5): el triple de la etapa más larga.
pub const MAX_BYTES_ETAPA: usize = 64 * 1024;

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
/// Un solo archivo: `mod nombre;` sin cuerpo se rechaza siempre.
pub fn revisar(codigo: &str) -> Result<(), String> {
    revisar_tamano(codigo.len(), codigo.lines().count())?;
    revisar_fichas(codigo, &[])
}

/// Revisa un proyecto de varios archivos (`[[archivo]]`, K82). Los límites de tamaño cuentan para
/// todos juntos, y `mod banda;` sin cuerpo solo se admite si `src/banda.rs` es uno de los archivos.
/// Los mensajes de un archivo que no sea `src/main.rs` empiezan por su ruta.
pub fn revisar_archivos(archivos: &[Archivo]) -> Result<(), String> {
    if archivos.len() > MAX_ARCHIVOS {
        return Err(format!(
            "Tu código tiene {} archivos y el taller admite hasta {MAX_ARCHIVOS}.",
            archivos.len()
        ));
    }
    if let Some(malo) = archivos.iter().find(|a| a.modulo().is_none()) {
        return Err(format!(
            "El archivo «{}» no vale: los archivos van en src/ y se llaman como un módulo de \
             Rust, por ejemplo src/banda.rs.",
            malo.ruta
        ));
    }
    revisar_tamano(
        archivos.iter().map(|a| a.codigo.len()).sum(),
        archivos.iter().map(|a| a.codigo.lines().count()).sum(),
    )?;
    // Los módulos que pueden ir sin cuerpo: los archivos del jugador que no son raíz de un crate.
    let modulos: Vec<&str> = archivos
        .iter()
        .filter_map(Archivo::modulo)
        .filter(|m| *m != "main" && *m != "lib")
        .collect();
    for archivo in archivos {
        revisar_fichas(&archivo.codigo, &modulos).map_err(|motivo| {
            if archivo.ruta == "src/main.rs" {
                motivo
            } else {
                format!("{}: {motivo}", archivo.ruta)
            }
        })?;
    }
    Ok(())
}

/// Revisa la copia de una etapa. Los límites son los de siempre, pero no cuentan los comentarios, las
/// líneas vacías ni el módulo `azar` que añade el taller.
pub fn revisar_etapa(codigo: &str) -> Result<(), String> {
    if codigo.len() > MAX_BYTES_ETAPA {
        return Err(pesa_de_mas(codigo.len(), MAX_BYTES_ETAPA));
    }
    let suyo = codigo.replace(crate::azar::MODULO_AZAR, "\n");
    let (bytes, lineas) = medir_codigo(&suyo);
    revisar_tamano(bytes, lineas)?;
    revisar_fichas(codigo, &[])
}

/// Cuántos bytes y líneas quedan sin comentarios ni líneas vacías.
fn medir_codigo(codigo: &str) -> (usize, usize) {
    let mut limpio = String::with_capacity(codigo.len());
    let mut inicio = 0;
    for token in tokenize(codigo, FrontmatterAllowed::No) {
        let fin = inicio + token.len as usize;
        let comentario = matches!(
            token.kind,
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        );
        if !comentario {
            limpio.push_str(&codigo[inicio..fin]);
        }
        inicio = fin;
    }
    let lineas = limpio.lines().map(str::trim_end).filter(|l| !l.is_empty());
    lineas.fold((0, 0), |(b, n), l| (b + l.len() + 1, n + 1))
}

fn pesa_de_mas(bytes: usize, maximo: usize) -> String {
    format!(
        "Tu código ocupa {} KB y el taller admite hasta {} KB.",
        bytes.div_ceil(1024),
        maximo / 1024
    )
}

fn revisar_tamano(bytes: usize, lineas: usize) -> Result<(), String> {
    if bytes > MAX_BYTES {
        return Err(pesa_de_mas(bytes, MAX_BYTES));
    }
    if lineas > MAX_LINEAS {
        return Err(format!(
            "Tu código tiene {lineas} líneas y el taller admite hasta {MAX_LINEAS}."
        ));
    }
    Ok(())
}

/// La primera de esas `palabras` que sale en el código, y en qué línea. En los comentarios y en los textos no cuentan.
pub fn buscar_palabra<'a>(codigo: &str, palabras: &'a [String]) -> Option<(usize, &'a str)> {
    let fichas = fichas_utiles(codigo);
    fichas.iter().find_map(|ficha| {
        let nombre = nombre_ident(ficha)?;
        let palabra = palabras.iter().find(|p| *p == nombre)?;
        Some((ficha.linea, palabra.as_str()))
    })
}

/// Lo que se mira ficha a ficha. `modulos`: los nombres que admiten `mod nombre;` sin cuerpo.
fn revisar_fichas(codigo: &str, modulos: &[&str]) -> Result<(), String> {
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
                // `mod banda;` hace que rustc lea `banda.rs`. Solo vale si es uno de los
                // archivos del reto, que el taller ha copiado en su carpeta temporal.
                let nombre_modulo = nombre_ident(modulo).unwrap_or(modulo.texto);
                if modulos.contains(&nombre_modulo) {
                    continue;
                }
                if modulos.is_empty() {
                    return Err(format!(
                        "Línea {}: `mod {nombre_modulo};` buscaría otro archivo en el disco. \
                         Escribe el módulo con su cuerpo: `mod {nombre_modulo} {{ ... }}`.",
                        ficha.linea
                    ));
                }
                let lista: Vec<String> = modulos.iter().map(|m| format!("{m}.rs")).collect();
                return Err(format!(
                    "Línea {}: `mod {nombre_modulo};` necesita el archivo `{nombre_modulo}.rs`, y \
                     este reto no lo tiene. Sus archivos son {}. Usa uno de ellos o escribe el \
                     módulo con su cuerpo: `mod {nombre_modulo} {{ ... }}`.",
                    ficha.linea,
                    lista.join(", ")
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
    use super::{buscar_palabra, revisar};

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
    fn busca_palabras_solo_en_el_codigo() {
        let palabras = ["for".to_string(), "loop".to_string()];
        let busca = |codigo| buscar_palabra(codigo, &palabras);
        let codigo = "// Sin for.\nfn f() {\n    for _ in 0..3 {}\n}\n";
        assert_eq!(busca(codigo), Some((3, "for")));
        assert_eq!(busca("fn f() { println!(\"for\"); let forma = 1; }"), None);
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
    fn varios_archivos_admiten_mod_solo_si_el_archivo_es_del_reto() {
        use super::revisar_archivos;
        use crate::compilar::Archivo;
        let main = "mod banda;\nmod tienda;\nfn main() { banda::f(); tienda::g(); }\n";
        let archivos = vec![
            Archivo::new("src/main.rs", main),
            Archivo::new("src/banda.rs", "pub fn f() {}\n"),
            Archivo::new("src/tienda.rs", "pub fn g() {}\n"),
        ];
        assert_eq!(revisar_archivos(&archivos), Ok(()));

        let mut con_otro = archivos.clone();
        con_otro[0].codigo = format!("mod otro;\n{main}");
        let motivo = revisar_archivos(&con_otro).unwrap_err();
        assert!(motivo.contains("`otro.rs`"), "{motivo}");
        assert!(motivo.contains("banda.rs, tienda.rs"), "{motivo}");

        // Un archivo que no es del reto también se revisa, y su mensaje dice cuál es.
        let mut malo = archivos.clone();
        malo[1].codigo = "pub fn f() { unsafe {} }\n".into();
        let motivo = revisar_archivos(&malo).unwrap_err();
        assert!(motivo.starts_with("src/banda.rs: Línea 1"), "{motivo}");

        // Rutas que saldrían de la carpeta del reto.
        for ruta in [
            "src/../x.rs",
            "src/a/b.rs",
            "C:/Windows/win.rs",
            "src/1.rs",
            "banda.rs",
        ] {
            let mut raro = archivos.clone();
            raro.push(Archivo::new(ruta, ""));
            assert!(revisar_archivos(&raro).is_err(), "{ruta}");
        }

        // Los límites cuentan para todos los archivos juntos.
        let mut largo = archivos.clone();
        largo[1].codigo = "// x\n".repeat(200);
        largo[2].codigo = "// x\n".repeat(200);
        assert!(revisar_archivos(&largo).is_err());
        let siete: Vec<Archivo> = (0..7)
            .map(|i| Archivo::new(format!("src/m{i}.rs"), ""))
            .collect();
        assert!(revisar_archivos(&siete).is_err());
    }

    #[test]
    fn en_una_etapa_los_comentarios_no_cuentan() {
        use super::revisar_etapa;
        let comentada = "// x\n\n/* y */\nfn a() {}\n".repeat(300);
        assert!(revisar(&comentada).is_err());
        assert_eq!(revisar_etapa(&comentada), Ok(()));
        assert!(revisar_etapa(&"fn a() {}\n".repeat(401)).is_err());
        assert!(revisar_etapa(&"// x\n".repeat(20_000)).is_err());
        assert!(revisar_etapa("fn main() { unsafe {} }").is_err());
    }

    #[test]
    fn rechaza_codigo_demasiado_largo() {
        rechaza(&"// x\n".repeat(401));
        rechaza(&"a".repeat(17 * 1024));
    }
}
