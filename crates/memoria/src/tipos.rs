//! Lo que el motor sabe de los tipos de Rust: cuáles se fotocopian, cuánto ocupan y hasta dónde
//! llegan (plan 5.8.2, regla 7: los tamaños son los reales).
//!
//! Los tipos llegan escritos como en el programa (`Vec<(i32, bool)>`), así que aquí se leen como
//! texto. Los tamaños son los de un equipo de 64 bits, que es lo que dice la lámina.
//!
//! **Rust que se ve aquí:** lo que ocupa cada entero, lo que cabe en él y lo que pasa cuando no
//! cabe (parada 2). `ENTEROS` es un *array* de tuplas, y con eso basta: son doce y no cambian.

use crate::texto::Texto;

/// Cuánto ocupa un casillero y qué cabe en él. Lo dibuja la escena `molde`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Molde {
    pub bytes: u32,
    /// El menor y el mayor número que caben, en los enteros: `("0", "255")`.
    pub tope: Option<(String, String)>,
    /// Los compartimentos, en los enteros de 1 byte: `"11111010"`.
    pub bits: Option<String>,
    /// En qué punto de la regla está el valor, de 0 (el menor) a 1000 (el mayor).
    pub aguja: Option<i32>,
}

/// Los enteros: nombre, bytes y si tienen signo.
const ENTEROS: [(&str, u32, bool); 12] = [
    ("i8", 1, true),
    ("i16", 2, true),
    ("i32", 4, true),
    ("i64", 8, true),
    ("i128", 16, true),
    ("isize", 8, true),
    ("u8", 1, false),
    ("u16", 2, false),
    ("u32", 4, false),
    ("u64", 8, false),
    ("u128", 16, false),
    ("usize", 8, false),
];

fn entero(tipo: &str) -> Option<(u32, bool)> {
    ENTEROS
        .iter()
        .find(|(nombre, ..)| *nombre == tipo)
        .map(|(_, bytes, signo)| (*bytes, *signo))
}

/// Lo que hay entre `abre` y `cierra`, si el tipo es justo eso: `Vec<i32>` con `Vec<` y `>`.
fn dentro<'a>(tipo: &'a str, abre: &str, cierra: char) -> Option<&'a str> {
    tipo.strip_prefix(abre)?.strip_suffix(cierra)
}

/// Separa por las comas de fuera: `(i32, bool), char` son dos.
fn separar(lista: &str) -> Vec<&str> {
    let mut trozos = Vec::new();
    let (mut hondo, mut inicio) = (0, 0);
    for (i, letra) in lista.char_indices() {
        match letra {
            '<' | '(' | '[' => hondo += 1,
            '>' | ')' | ']' => hondo -= 1,
            ',' if hondo == 0 => {
                trozos.push(lista.hasta(i).desde(inicio).trim());
                inicio = i + 1;
            }
            _ => {}
        }
    }
    let ultimo = lista.desde(inicio).trim();
    if !ultimo.is_empty() {
        trozos.push(ultimo);
    }
    trozos
}

/// Los tipos de dentro: `HashMap<String, i32>` → `String` e `i32`; `(u8, char)` → `u8` y `char`.
pub(crate) fn partes(tipo: &str) -> Vec<&str> {
    let abre = tipo.find(['<', '(']).unwrap_or(tipo.len());
    let dentro = tipo
        .desde(abre)
        .strip_prefix(['<', '('])
        .and_then(|t| t.strip_suffix(['>', ')']));
    dentro.map(separar).unwrap_or_default()
}

/// `[i32; 3]` → `i32` y `3`.
fn fila(tipo: &str) -> Option<(&str, u32)> {
    let (elemento, largo) = dentro(tipo, "[", ']')?.rsplit_once(';')?;
    Some((elemento.trim(), largo.trim().parse().ok()?))
}

/// ¿Es `Copy` este tipo? Los números, `bool`, `char` y los pases de visita (`&T`) se fotocopian; los
/// `String`, los `Vec` y los pases de obra (`&mut T`), no. Las tuplas, los *arrays* y los `Option`,
/// si lo es lo que llevan dentro. `copiables`: los que el programa declara con `#[derive(Copy)]`.
pub(crate) fn es_copia(tipo: &str, copiables: &[String]) -> bool {
    let tipo = tipo.trim();
    if let Some(resto) = tipo.strip_prefix('&') {
        return !es_de_obra(resto);
    }
    let todos = |lista: &str| separar(lista).iter().all(|t| es_copia(t, copiables));
    if let Some(lista) = dentro(tipo, "(", ')')
        .or_else(|| dentro(tipo, "Option<", '>'))
        .or_else(|| dentro(tipo, "Result<", '>'))
    {
        return todos(lista);
    }
    if let Some((elemento, _)) = fila(tipo) {
        return es_copia(elemento, copiables);
    }
    entero(tipo).is_some()
        || matches!(tipo, "f32" | "f64" | "bool" | "char")
        || copiables.iter().any(|c| c == tipo)
}

/// ¿Trae puesta de fábrica esa insignia? Solo las de la biblioteca estándar que salen en el curso.
pub(crate) fn lleva(tipo: &str, insignia: &str) -> bool {
    let tipo = tipo.trim();
    let decimal = matches!(tipo, "f32" | "f64");
    let suelto = entero(tipo).is_some() || decimal || matches!(tipo, "bool" | "char");
    let texto = matches!(tipo, "String" | "&str");
    if let Some(elemento) = dentro(tipo, "Vec<", '>').or_else(|| dentro(tipo, "Option<", '>')) {
        return insignia != "Display" && insignia != "Copy" && lleva(elemento, insignia);
    }
    match insignia {
        "Copy" => suelto || tipo == "&str",
        "Eq" | "Ord" | "Hash" => (suelto && !decimal) || texto,
        "Display" | "Debug" | "Clone" | "PartialEq" | "PartialOrd" | "Default" => suelto || texto,
        _ => false,
    }
}

/// Lo que va detrás del `&`: ¿empieza por `mut`, quizá con su `'a` delante?
fn es_de_obra(resto: &str) -> bool {
    let resto = resto.trim_start();
    let resto = match resto.strip_prefix('\'') {
        Some(vida) => vida.split_once(' ').map_or("", |(_, tipo)| tipo),
        None => resto,
    };
    resto.trim_start().starts_with("mut ")
}

/// `&mut Vec<i32>` → `Vec<i32>`: el tipo de lo que mira un pase.
pub(crate) fn mirado(tipo: &str) -> &str {
    let Some(resto) = tipo.trim().strip_prefix('&') else {
        return tipo;
    };
    let mut resto = resto.trim_start();
    if let Some(vida) = resto.strip_prefix('\'') {
        resto = vida.split_once(' ').map_or("", |(_, tipo)| tipo);
    }
    resto.strip_prefix("mut ").unwrap_or(resto).trim()
}

/// El tipo de cada elemento: `Vec<i32>` → `i32`; de un `HashMap<K, V>`, `V`; de `[i32]`, `i32`.
pub(crate) fn elemento(tipo: &str) -> &str {
    if let Some(parejas) = dentro(tipo, "HashMap<", '>') {
        return separar(parejas).get(1).copied().unwrap_or(tipo);
    }
    if let Some((elemento, _)) = fila(tipo) {
        return elemento;
    }
    dentro(tipo, "Vec<", '>')
        .or_else(|| dentro(tipo, "[", ']'))
        .unwrap_or(tipo)
}

/// Lo que ocupa en la bandeja y a qué múltiplo se alinea. `None`: no se sabe solo por el nombre.
fn medidas(tipo: &str) -> Option<(u32, u32)> {
    let tipo = tipo.trim();
    if let Some((bytes, _)) = entero(tipo) {
        return Some((bytes, bytes));
    }
    if let Some(resto) = tipo.strip_prefix('&') {
        // Un pase a un texto o a un trozo lleva dos números: dónde empieza y cuánto mide.
        let mirado = mirado(tipo);
        let doble = mirado == "str" || (mirado.starts_with('[') && fila(mirado).is_none());
        return (!resto.is_empty()).then_some((if doble { 16 } else { 8 }, 8));
    }
    if let Some(lista) = dentro(tipo, "(", ')') {
        return juntos(separar(lista).into_iter());
    }
    if let Some((elemento, largo)) = fila(tipo) {
        let (bytes, alineado) = medidas(elemento)?;
        return Some((bytes * largo, alineado));
    }
    match tipo {
        "bool" => Some((1, 1)),
        "char" | "f32" => Some((4, 4)),
        "f64" => Some((8, 8)),
        // Tres números: dónde está la taquilla, cuánto hay y cuánto cabe.
        "String" => Some((24, 8)),
        _ if tipo.starts_with("Vec<") => Some((24, 8)),
        _ if tipo.starts_with("HashMap<") => Some((48, 8)),
        _ => None,
    }
}

/// Varias piezas juntas: Rust las ordena para no perder sitio, y redondea al final.
fn juntos<'a>(tipos: impl Iterator<Item = &'a str>) -> Option<(u32, u32)> {
    let (mut suma, mut alineado) = (0, 1);
    for tipo in tipos {
        let (bytes, suyo) = medidas(tipo)?;
        suma += bytes;
        alineado = alineado.max(suyo);
    }
    Some((suma.next_multiple_of(alineado), alineado))
}

/// El molde de un casillero. `campos`: los tipos de los suyos, si es un formulario.
pub(crate) fn molde(tipo: &str, campos: &[&str], valor: Option<&str>) -> Option<Molde> {
    let (bytes, _) = medidas(tipo).or_else(|| match campos {
        [] => None,
        _ => juntos(campos.iter().copied()),
    })?;
    let numero = valor.and_then(|v| v.parse::<i64>().ok());
    Some(Molde {
        bytes,
        tope: tope(tipo),
        aguja: numero.and_then(|n| aguja(tipo, n)),
        bits: match (entero(tipo), numero) {
            (Some((1, _)), Some(n)) => Some(format!("{:08b}", n as u8)),
            _ => None,
        },
    })
}

/// Dónde cae un número en la regla de su tipo, de 0 a 1000. En los de 128 bits, no se marca.
fn aguja(tipo: &str, numero: i64) -> Option<i32> {
    let (bytes, signo) = entero(tipo).filter(|(bytes, _)| *bytes < 16)?;
    let bits = bytes * 8;
    let menor = if signo { -1i128 << (bits - 1) } else { 0 };
    // De los tipos grandes bastan los 32 bits de arriba: es un dibujo.
    let cuentan = bits.min(32);
    let sitio = ((i128::from(numero) - menor) >> (bits - cuentan)) as u64;
    let ultimo = (1u64 << cuentan) - 1;
    Some(((sitio * 1000 + ultimo / 2) / ultimo) as i32)
}

/// El menor y el mayor número que caben en un entero.
pub(crate) fn tope(tipo: &str) -> Option<(String, String)> {
    let (bytes, signo) = entero(tipo)?;
    let (menor, mayor) = match (bytes, signo) {
        // Escritos: para pasar uno de 128 bits a texto, el WASM tendría que llevar otra función entera.
        (16, true) => (
            "-170141183460469231731687303715884105728".into(),
            "170141183460469231731687303715884105727".into(),
        ),
        (16, false) => ("0".into(), "340282366920938463463374607431768211455".into()),
        (_, true) => {
            let mitad = 1u64 << (bytes * 8 - 1);
            (format!("-{mitad}"), (mitad - 1).to_string())
        }
        (_, false) => ("0".into(), (u64::MAX >> (64 - bytes * 8)).to_string()),
    };
    Some((menor, mayor))
}

/// ¿Cabe ese número en el tipo? En los que no son enteros, no hay nada que decir.
pub(crate) fn cabe(tipo: &str, numero: i64) -> bool {
    let Some((bytes, signo)) = entero(tipo) else {
        return true;
    };
    let numero = i128::from(numero);
    match (signo, bytes) {
        (_, 16) => signo || numero >= 0,
        (true, _) => {
            let mitad = 1i128 << (bytes * 8 - 1);
            (-mitad..mitad).contains(&numero)
        }
        (false, _) => (0..1i128 << (bytes * 8)).contains(&numero),
    }
}

/// El número que queda si no cabe y da la vuelta: `260` en un `u8` es `4`. Es lo que hace el programa
/// en modo optimizado. `None`: el tipo no es un entero, o es tan grande que no se sabe calcular aquí.
pub(crate) fn dar_la_vuelta(tipo: &str, numero: i64) -> Option<i64> {
    let (bytes, _) = entero(tipo)?;
    if cabe(tipo, numero) {
        return Some(numero);
    }
    // Los números distintos que caben: 256 en un `u8`.
    let cuantos = 1i64.checked_shl(bytes * 8).filter(|_| bytes < 8)?;
    let resto = numero.rem_euclid(cuantos);
    Some(if cabe(tipo, resto) {
        resto
    } else {
        resto - cuantos
    })
}

/// Lo que marcan las ruedas de una báscula, con sus ceros: `004`. Solo las de los enteros de 1 byte,
/// que son tres; con signo, una más.
pub(crate) fn ruedas(tipo: &str, numero: i64) -> Option<String> {
    let (_, signo) = entero(tipo).filter(|(bytes, _)| *bytes == 1)?;
    let signo = match (signo, numero < 0) {
        (false, _) => "",
        (true, false) => "+",
        (true, true) => "-",
    };
    Some(format!("{signo}{:03}", numero.unsigned_abs()))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::HashMap;

    fn copia(tipo: &str) -> bool {
        es_copia(tipo, &["Punto".to_string()])
    }

    #[test]
    fn que_tipos_son_copy() {
        for si in [
            "i32",
            "&String",
            "&'a str",
            "(i32, bool)",
            "[u8; 3]",
            "Option<char>",
            "Punto",
            "()",
            "[(i32, Punto); 2]",
            "&[String]",
        ] {
            assert!(copia(si), "{si}");
        }
        for no in [
            "&mut String",
            "&'a mut String",
            "String",
            "Vec<i32>",
            "(i32, String)",
            "[String; 2]",
            "Option<String>",
            "HashMap<i32, i32>",
            "Caja",
        ] {
            assert!(!copia(no), "{no}");
        }
    }

    #[test]
    fn las_insignias_de_fabrica() {
        assert!(lleva("i32", "Copy") && lleva("&str", "Copy") && !lleva("String", "Copy"));
        assert!(lleva("Vec<String>", "Clone") && !lleva("Vec<i32>", "Display"));
        assert!(lleva("u8", "Ord") && !lleva("f64", "Ord") && !lleva("Vec<f64>", "Eq"));
        assert!(!lleva("i32", "Cerrajero") && !lleva("Caja", "Debug"));
    }

    #[test]
    fn el_tipo_de_dentro() {
        assert_eq!(elemento("Vec<(i32, bool)>"), "(i32, bool)");
        assert_eq!(elemento("HashMap<String, Vec<i32>>"), "Vec<i32>");
        assert_eq!(elemento("[u8; 4]"), "u8");
        assert_eq!(
            partes("HashMap<String, (u8, i32)>"),
            ["String", "(u8, i32)"]
        );
        assert_eq!(partes("(u8, char)"), ["u8", "char"]);
        assert!(partes("Caja").is_empty() && partes("()").is_empty());
        assert_eq!(mirado("&'a mut Vec<i32>"), "Vec<i32>");
        assert_eq!(mirado("&str"), "str");
        assert_eq!(mirado("i32"), "i32");
    }

    /// Los tamaños de la lámina son los de verdad: se comparan con los que dice este compilador.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn los_tamanos_son_los_reales() {
        macro_rules! compara {
            ($($tipo:ty),* $(,)?) => {
                $(assert_eq!(
                    molde(stringify!($tipo), &[], None).map(|m| m.bytes as usize),
                    Some(size_of::<$tipo>()),
                    stringify!($tipo)
                );)*
            };
        }
        compara!(
            i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, bool, char, (),
            String, Vec<i32>, HashMap<String, i32>, &str, &String, &[i32], &[i32; 3], &mut i32,
            (u8, u32, u8), (bool, (char, u64)), [i32; 3], [(u8, u16); 5],
        );
        // Un formulario ocupa lo que sus campos, bien colocados.
        #[allow(dead_code)]
        struct Caja {
            abierta: bool,
            dueno: String,
            capas: u32,
        }
        let campos = ["bool", "String", "u32"];
        let bytes = molde("Caja", &campos, None).unwrap().bytes;
        assert_eq!(bytes as usize, size_of::<Caja>());
        assert_eq!(molde("Option<i32>", &[], None), None, "no se inventa");
    }

    #[test]
    fn la_bascula_no_marca_mas_de_su_tope() {
        let m = molde("u8", &[], Some("250")).unwrap();
        assert_eq!(m.tope, Some(("0".into(), "255".into())));
        assert_eq!(m.bits.as_deref(), Some("11111010"));
        let negativo = molde("i8", &[], Some("-1")).unwrap();
        assert_eq!(negativo.bits.as_deref(), Some("11111111"));
        assert_eq!(negativo.tope, Some(("-128".into(), "127".into())));
        assert_eq!(
            tope("i128").unwrap(),
            (i128::MIN.to_string(), i128::MAX.to_string())
        );
        assert_eq!(tope("u128").unwrap().1, u128::MAX.to_string());
        for (tipo, si, no) in [("u8", 255, 256), ("i8", -128, -129), ("u32", 0, -1)] {
            assert!(cabe(tipo, si) && !cabe(tipo, no), "{tipo}");
        }
        assert!(cabe("i64", i64::MIN) && cabe("u128", i64::MAX) && cabe("f64", 3));
        // La aguja va del menor al mayor.
        let aguja = |tipo, n| molde(tipo, &[], Some(n)).unwrap().aguja;
        assert_eq!(
            (aguja("u8", "0"), aguja("u8", "255")),
            (Some(0), Some(1000))
        );
        assert_eq!(aguja("i64", "0"), Some(500));
        assert_eq!((aguja("bool", "true"), aguja("char", "'G'")), (None, None));
    }

    /// La vuelta que dan los números es la de verdad: la que hace este compilador con `as`.
    #[test]
    fn un_numero_que_no_cabe_da_la_vuelta() {
        for n in [260, -1, 255, 128, -129, 1000, -70_000] {
            assert_eq!(dar_la_vuelta("u8", n), Some((n as u8).into()), "u8 {n}");
            assert_eq!(dar_la_vuelta("i8", n), Some((n as i8).into()), "i8 {n}");
            assert_eq!(dar_la_vuelta("u32", n), Some((n as u32).into()), "u32 {n}");
            assert_eq!(dar_la_vuelta("i64", n), Some(n), "i64 {n}");
        }
        assert_eq!(
            (dar_la_vuelta("u64", -1), dar_la_vuelta("f64", 1)),
            (None, None)
        );
        assert_eq!(ruedas("u8", 4).as_deref(), Some("004"));
        assert_eq!(ruedas("i8", -5).as_deref(), Some("-005"));
        assert_eq!(ruedas("i8", 5).as_deref(), Some("+005"));
        assert_eq!(ruedas("i32", 5), None);
    }
}
