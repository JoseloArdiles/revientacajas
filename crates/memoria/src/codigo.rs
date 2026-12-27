//! Los nombres que aparecen en un programa y hasta dónde llega cada sentencia.
//!
//! Las sentencias las mira solo el validador, con el analizador léxico real de `rustc`. Los nombres hacen
//! falta también en la web, y ahí ese analizador ocupa demasiado: trae las tablas de todos los alfabetos
//! (plan 6.12.1). Por eso [`nombres`] trocea el código por su cuenta, y las pruebas comprueban que dice lo
//! mismo que el de `rustc` en todos los guiones.
//!
//! **Rust que se ve aquí:** los trozos son `&str` del mismo texto, medidos en bytes (parada 6),
//! pero la columna se cuenta en letras, con `chars()`: la `ñ` son dos bytes y una letra (parada
//! 10).

use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

use crate::texto::Texto;

/// Un nombre escrito en el código.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nombre {
    pub texto: String,
    /// Desde 1.
    pub linea: u16,
    /// Desde 1, en letras.
    pub columna: u16,
}

/// Todos los nombres del código, en orden: los identificadores y, dentro de las cadenas de
/// `println!`, los `{nombre}` de los argumentos en línea.
pub fn nombres(codigo: &str) -> Vec<Nombre> {
    let mut nombres = Vec::new();
    let (mut linea, mut columna) = (1, 1);
    let mut resto = codigo;
    while !resto.is_empty() {
        let (trozo, largo) = primer_trozo(resto);
        let (texto, siguiente) = (resto.hasta(largo), resto.desde(largo));
        match trozo {
            Trozo::Nombre => nombres.push(Nombre {
                texto: texto.strip_prefix("r#").unwrap_or(texto).into(),
                linea,
                columna,
            }),
            Trozo::Cadena => {
                for (sitio, nombre) in argumentos_en_linea(texto) {
                    // Una cadena puede seguir en la línea de abajo.
                    let (l, c) = avanzar(linea, columna, texto.hasta(sitio));
                    nombres.push(Nombre {
                        texto: nombre.into(),
                        linea: l,
                        columna: c,
                    });
                }
            }
            Trozo::Otro => {}
        }
        (linea, columna) = avanzar(linea, columna, texto);
        resto = siguiente;
    }
    nombres
}

/// Lo que interesa de un trozo de código.
#[derive(Clone, Copy)]
enum Trozo {
    Nombre,
    /// `"..."` o `r"..."`: puede llevar argumentos en línea. Las de bytes (`b"..."`) no.
    Cadena,
    Otro,
}

// Las letras de los nombres del juego, que están en español. Las funciones de `char` conocen todos los alfabetos, y sus
// tablas ocupan en el WASM más que todo este archivo.

pub(crate) fn es_minuscula(c: char) -> bool {
    c.is_ascii_lowercase() || matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'ñ')
}

pub(crate) fn es_mayuscula(c: char) -> bool {
    c.is_ascii_uppercase() || matches!(c, 'Á' | 'É' | 'Í' | 'Ó' | 'Ú' | 'Ü' | 'Ñ')
}

/// Lo que puede ir dentro de un nombre.
pub(crate) fn de_nombre(c: char) -> bool {
    es_minuscula(c) || es_mayuscula(c) || c.is_ascii_digit() || c == '_'
}

/// El primer trozo del código, que no está vacío, y cuántos bytes ocupa.
fn primer_trozo(codigo: &str) -> (Trozo, usize) {
    let sigue = de_nombre;
    let mientras = |t: &str, vale: fn(char) -> bool| t.find(|c| !vale(c)).unwrap_or(t.len());
    let primera = codigo.chars().next().unwrap_or(' ');

    if codigo.starts_with("//") {
        return (Trozo::Otro, codigo.find('\n').unwrap_or(codigo.len()));
    }
    if codigo.starts_with("/*") {
        return (Trozo::Otro, comentario(codigo));
    }
    if primera == '"' {
        return (Trozo::Cadena, hasta_el_cierre(codigo, '"'));
    }
    if primera == '\'' {
        // `'x'` y `'\n'` son letras; `'a`, la marca de una vida.
        let mut letras = codigo.desde(1).chars();
        let escapada = letras.next() == Some('\\');
        return (
            Trozo::Otro,
            if escapada || letras.next() == Some('\'') {
                hasta_el_cierre(codigo, '\'')
            } else {
                1 + mientras(codigo.desde(1), sigue)
            },
        );
    }
    if primera.is_ascii_digit() {
        // Con su sufijo (`5u32`) y sus decimales, pero sin tocar `1..4` ni `2.pow(3)`.
        let largo = mientras(codigo, sigue);
        let decimales = codigo
            .desde(largo)
            .strip_prefix('.')
            .filter(|t| t.starts_with(|c: char| c.is_ascii_digit()))
            .map_or(0, |t| 1 + mientras(t, sigue));
        return (Trozo::Otro, largo + decimales);
    }
    if !sigue(primera) {
        return (Trozo::Otro, primera.len_utf8());
    }

    // Una palabra. Pegada a unas comillas, puede ser el principio de una cadena: `r"..."`, `b'x'`...
    let largo = mientras(codigo, sigue);
    let (palabra, detras) = (codigo.hasta(largo), codigo.desde(largo));
    let trozo = if palabra == "r" {
        Trozo::Cadena
    } else {
        Trozo::Otro
    };
    match palabra {
        "r" | "br" | "cr" => {
            let vallas = mientras(detras, |c| c == '#');
            if let Some(dentro) = detras.desde(vallas).strip_prefix('"') {
                let cierre = format!("\"{}", detras.hasta(vallas));
                let fin = dentro.donde(&cierre).map_or(codigo.len(), |donde| {
                    largo + vallas + 1 + donde + cierre.len()
                });
                return (trozo, fin);
            }
            // `r#type`: un nombre que coincide con una palabra de Rust.
            if palabra == "r" && vallas == 1 && detras.desde(1).starts_with(sigue) {
                return (Trozo::Nombre, 2 + mientras(detras.desde(1), sigue));
            }
        }
        "b" | "c" if detras.starts_with('"') => {
            return (trozo, largo + hasta_el_cierre(detras, '"'));
        }
        "b" if detras.starts_with('\'') => {
            return (trozo, largo + hasta_el_cierre(detras, '\''));
        }
        _ => {}
    }
    (Trozo::Nombre, largo)
}

/// Los bytes de un texto entre comillas, con las dos: se salta las que llevan delante una `\`.
fn hasta_el_cierre(texto: &str, comilla: char) -> usize {
    let mut letras = texto.char_indices().skip(1);
    while let Some((i, c)) = letras.next() {
        if c == comilla {
            return i + 1;
        }
        if c == '\\' {
            letras.next();
        }
    }
    texto.len()
}

/// Los bytes de un comentario `/* ... */`, que puede llevar otros dentro.
fn comentario(texto: &str) -> usize {
    let (mut hondo, mut i) = (0, 0);
    while i < texto.len() {
        let par = texto.as_bytes().get(i..i + 2);
        match par {
            Some(b"/*") => hondo += 1,
            Some(b"*/") => hondo -= 1,
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
        if hondo == 0 {
            return i;
        }
    }
    texto.len()
}

/// Una línea del programa.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Linea {
    /// Si dice algo: no cuentan los comentarios, los `#[atributos]` ni los cierres (`}`, `} else {`).
    pub con_codigo: bool,
    /// La última línea de lo que empieza en esta. `rustfmt` parte lo que no cabe en una: una llamada
    /// con muchos argumentos, un `struct` con sus campos, una cadena de métodos...
    pub sentencia: u16,
    /// Lo mismo, con el bloque que abre: el cuerpo de una *closure*.
    pub cuerpo: u16,
}

/// Cada línea del código; la primera, en el puesto 0.
pub fn lineas(codigo: &str) -> Vec<Linea> {
    #[derive(Default, Clone)]
    struct Apunte {
        /// El primer y el último trozo de la línea.
        primero: String,
        ultimo: String,
        con_codigo: bool,
        /// Queda abierto un paréntesis, un corchete o las llaves de un `struct`.
        a_medias: bool,
        /// Dónde se cierra el bloque que abre al final.
        cierre: Option<usize>,
    }
    let mut apuntes = vec![Apunte::default(); codigo.lines().count().max(1)];
    // Lo que hay abierto: la línea, y si son datos (y no un bloque con sentencias).
    let mut abiertos: Vec<(usize, bool)> = Vec::new();
    let mut anteriores: Vec<&str> = Vec::new();
    let (mut linea, mut inicio) = (0, 0);
    for token in tokenize(codigo, FrontmatterAllowed::No) {
        let texto = &codigo[inicio..inicio + token.len as usize];
        inicio += texto.len();
        let ultima = linea + texto.matches('\n').count();
        let vacio = matches!(
            token.kind,
            TokenKind::Whitespace | TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        );
        if !vacio {
            match texto {
                "(" | "[" => abiertos.push((linea, true)),
                "{" => abiertos.push((linea, son_campos(&anteriores))),
                ")" | "]" | "}" => {
                    if let Some((donde, _)) = abiertos.pop() {
                        apuntes[donde].cierre = Some(linea);
                    }
                }
                _ => {}
            }
            let a = &mut apuntes[linea];
            if a.primero.is_empty() {
                a.primero = texto.into();
            }
            a.ultimo = texto.into();
            a.con_codigo |= texto != "else"
                && matches!(
                    token.kind,
                    TokenKind::Ident | TokenKind::RawIdent | TokenKind::Literal { .. }
                );
            anteriores.push(texto);
            // Una cadena de varias líneas las junta todas.
            for a in &mut apuntes[linea..ultima] {
                a.a_medias = true;
            }
        }
        if ultima > linea && abiertos.last().is_some_and(|(_, datos)| *datos) {
            for a in &mut apuntes[linea..ultima] {
                a.a_medias = true;
            }
        }
        linea = ultima;
    }

    let sigue = |n: usize| {
        let a = &apuntes[n];
        a.a_medias
            || a.con_codigo
                && a.primero != "#"
                && !matches!(a.ultimo.as_str(), ";" | "{" | "}" | ",")
                && apuntes[n + 1..]
                    .iter()
                    .find(|a| !a.primero.is_empty())
                    .is_some_and(|a| a.primero != "}")
    };
    (0..apuntes.len())
        .map(|n| {
            let mut fin = n;
            while fin + 1 < apuntes.len() && sigue(fin) {
                fin += 1;
            }
            let bloque = &apuntes[fin];
            let cierre = bloque.cierre.filter(|_| bloque.ultimo == "{");
            Linea {
                con_codigo: apuntes[n].con_codigo && apuntes[n].primero != "#",
                sentencia: fin as u16 + 1,
                cuerpo: cierre.unwrap_or(fin) as u16 + 1,
            }
        })
        .collect()
}

/// ¿Es esta `{` la de un `struct` con sus campos (`let c = Caja {`), y no la de un bloque
/// (`impl Caja {`, `-> Caja {`)? Lo dice lo que hay antes de la ruta del tipo.
fn son_campos(antes: &[&str]) -> bool {
    let es_ruta =
        |t: &&str| *t == ":" || t.starts_with(|c: char| de_nombre(c) && !c.is_ascii_digit());
    let Some(tipo) = antes.last() else {
        return false;
    };
    if !tipo.starts_with(es_mayuscula) {
        return false;
    }
    let mut k = antes.len() - 1;
    // `banda::Caja`: se salta cada `modulo::`.
    while k >= 3 && antes[k - 2..k] == [":", ":"] && es_ruta(&antes[k - 3]) {
        k -= 3;
    }
    match antes[..k] {
        [.., "=", ">"] => true,
        [.., previo] => matches!(
            previo,
            "=" | "(" | "[" | "," | "{" | "}" | ";" | "|" | "&" | "!" | ":" | "return"
        ),
        [] => false,
    }
}

/// Dónde se está después de escribir `texto`.
fn avanzar(linea: u16, columna: u16, texto: &str) -> (u16, u16) {
    let largo = |t: &str| t.chars().count() as u16;
    match texto.rsplit_once('\n') {
        None => (linea, columna + largo(texto)),
        Some((antes, ultima)) => {
            let saltos = antes.matches('\n').count() as u16 + 1;
            (linea + saltos, 1 + largo(ultima))
        }
    }
}

/// `"{maleta} y {copia:?}"` → `maleta` y `copia`, con el byte en el que empiezan. Las llaves dobles
/// `{{` no cuentan.
fn argumentos_en_linea(cadena: &str) -> Vec<(usize, &str)> {
    let mut nombres = Vec::new();
    let mut letras = cadena.char_indices().peekable();
    while let Some((_, c)) = letras.next() {
        if c != '{' {
            continue;
        }
        if letras.next_if(|(_, c)| *c == '{').is_some() {
            continue;
        }
        let Some(&(inicio, _)) = letras.peek() else {
            continue;
        };
        let mut fin = inicio;
        while let Some((i, c)) = letras.next_if(|(_, c)| de_nombre(*c)) {
            fin = i + c.len_utf8();
        }
        let nombre = cadena.hasta(fin).desde(inicio);
        if !nombre.is_empty() && !nombre.starts_with(|c: char| c.is_ascii_digit()) {
            nombres.push((inicio, nombre));
        }
    }
    nombres
}

#[cfg(test)]
mod pruebas {
    use rustc_lexer::LiteralKind;

    use super::*;

    /// Lo mismo que [`nombres`], con el analizador de `rustc`: es quien tiene la razón.
    fn nombres_de_rustc(codigo: &str) -> Vec<Nombre> {
        let mut nombres = Vec::new();
        let (mut linea, mut columna, mut inicio) = (1, 1, 0);
        for token in tokenize(codigo, FrontmatterAllowed::No) {
            let fin = inicio + token.len as usize;
            let texto = &codigo[inicio..fin];
            match token.kind {
                TokenKind::Ident | TokenKind::RawIdent => nombres.push(Nombre {
                    texto: texto.trim_start_matches("r#").into(),
                    linea,
                    columna,
                }),
                TokenKind::Literal {
                    kind: LiteralKind::Str { .. } | LiteralKind::RawStr { .. },
                    ..
                } => {
                    for (sitio, nombre) in argumentos_en_linea(texto) {
                        // Una cadena puede seguir en la línea de abajo.
                        let (l, c) = avanzar(linea, columna, &texto[..sitio]);
                        nombres.push(Nombre {
                            texto: nombre.into(),
                            linea: l,
                            columna: c,
                        });
                    }
                }
                _ => {}
            }
            (linea, columna) = avanzar(linea, columna, texto);
            inicio = fin;
        }
        nombres
    }

    #[test]
    fn dice_lo_mismo_que_rustc() {
        let codigo = r##"
            fn mas_larga<'a>(uno: &'a str, _otro: &'static str) -> &'a str { uno }
            /* fuera /* dentro {no} */ fuera */ // {tampoco} "ni" 'esto
            fn main() {
                let (año, r#type, r, b) = (5u32, 1.5e3, 0xFF_u8, 1_000.25f64);
                for i in 1..4 { 2.pow(3); (1..=3).rev(); par.0.1; 1.max(2) }
                let letras = ['a', '\'', '\\', '\u{1F600}', 'ñ', '"', b'x', b'\''];
                println!("{año} {{no}} \"{type:?}\" {0} \\", r"{r}\", r#"{b} "x""#, b"{no}", br"{no}");
                'fuera: loop { break 'fuera; }
                let _ = c"{no}"; let s = "a
                    {uno}"; x::<Vec<_>>(|a| a?);
            }
        "##;
        assert_eq!(nombres(codigo), nombres_de_rustc(codigo));
        // A medio escribir también: lo que no se cierra llega hasta el final.
        for cortado in ["\"abc {x}", "'", "'\\", "/* a", "r#\"{x}", "b'", "1.", "«»"] {
            assert_eq!(nombres(cortado), nombres_de_rustc(cortado), "{cortado}");
        }
    }

    /// Con todos los programas de las láminas del juego.
    #[cfg(feature = "toml")]
    #[test]
    fn dice_lo_mismo_que_rustc_en_todos_los_guiones() {
        let distritos = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contenido/distritos");
        let mut mirados = 0;
        for distrito in std::fs::read_dir(distritos).unwrap() {
            let Ok(guiones) = std::fs::read_dir(distrito.unwrap().path().join("guiones")) else {
                continue;
            };
            for guion in guiones {
                let texto = std::fs::read_to_string(guion.unwrap().path()).unwrap();
                let guion = crate::leer_toml(&texto).unwrap();
                let de_rustc = nombres_de_rustc(&guion.codigo);
                assert_eq!(nombres(&guion.codigo), de_rustc, "{}", guion.id);
                mirados += 1;
            }
        }
        assert!(mirados > 0);
    }

    #[test]
    fn encuentra_los_nombres_y_su_sitio() {
        let codigo = "fn main() {\n    let año = 5;\n    println!(\"¡{año} y {{no}} {x:?}\");\n}\n";
        let sitios: Vec<(String, u16, u16)> = nombres(codigo)
            .into_iter()
            .map(|n| (n.texto, n.linea, n.columna))
            .collect();
        let esperado = [
            ("fn", 1, 1),
            ("main", 1, 4),
            ("let", 2, 5),
            ("año", 2, 9),
            ("println", 3, 5),
            ("año", 3, 17),
            ("x", 3, 32),
        ];
        assert_eq!(sitios, esperado.map(|(n, l, c)| (n.to_string(), l, c)));
    }

    #[test]
    fn una_cadena_de_varias_lineas() {
        let n = nombres("f(\"a\n  {b}\", c)");
        let sitios: Vec<_> = n.iter().map(|n| (&*n.texto, n.linea, n.columna)).collect();
        assert_eq!(sitios, [("f", 1, 1), ("b", 2, 4), ("c", 2, 9)]);
    }

    #[test]
    fn una_sentencia_puede_ocupar_varias_lineas() {
        let codigo = "\
#[derive(Debug)]
struct Caja {
    dueno: String,
}
fn abrir(
    c: Caja,
) -> Caja {
    c
}
fn main() {
    let c = Caja {
        dueno: String::new(),
    };
    let mut contar = || {
        abrir(c);
    };
    // Un comentario.
    let n = [1, 2]
        .iter()
        .map(|x| {
            x + 1
        })
        .count();
    if n > 1 {
        contar();
    } else {
        println!(\"a
            b\");
    }
}
";
        let l = lineas(codigo);
        let sentencia = |n: usize| (l[n - 1].sentencia, l[n - 1].cuerpo);
        assert_eq!(sentencia(2), (2, 4), "un `struct` abre un bloque");
        assert_eq!(sentencia(5), (7, 9), "una firma partida");
        assert_eq!(sentencia(8), (8, 8), "la expresión final");
        assert_eq!(sentencia(11), (13, 13), "los campos de un `struct`");
        assert_eq!(sentencia(14), (14, 16), "una navaja con su cuerpo");
        assert_eq!(
            sentencia(18),
            (20, 22),
            "una cadena de métodos, hasta el bloque"
        );
        assert_eq!(sentencia(24), (24, 26));
        assert_eq!(sentencia(27), (28, 28), "una cadena de texto");
        let sin_codigo: Vec<usize> = (1..=l.len()).filter(|n| !l[n - 1].con_codigo).collect();
        assert_eq!(sin_codigo, [1, 4, 9, 13, 16, 17, 22, 26, 28, 29, 30]);
    }
}
