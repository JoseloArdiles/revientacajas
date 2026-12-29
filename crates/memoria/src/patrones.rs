//! Los patrones de un `match`: en cuál encaja una ficha y qué fichas se quedan sin rampa (E0004).
//!
//! Lo usan la escena `rampas` y el minijuego de las puertas del `match`.
//!
//! Para saber si faltan puertas se hace lo mismo que `rustc`: una **matriz** con una fila por puerta
//! y una columna por cada cosa que mirar. Se toma la primera columna y se prueba cada variante del
//! tipo, quedándose con las filas que la aceptan. Si para alguna no queda ninguna fila, ese caso
//! está sin cubrir.
//!
//! Es la regla de la parada 8, que un `match` cubra todos los casos, vista por dentro.

use crate::codigo::{de_nombre, es_minuscula};
use crate::texto::Texto;
use crate::tipos;

/// Cada `enum` del programa con sus variantes: `Ficha` y `["Roja(u8)", "Verde"]`.
pub type Selectores<'a> = &'a [(String, Vec<String>)];

/// Una puerta de un `match`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patron {
    forma: Forma,
    /// Lleva `if`: aunque encaje, puede no abrirse. Por eso no cuenta para cubrir casos.
    pub condicion: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Forma {
    /// `_` o un nombre: vale cualquier cosa.
    Cualquiera,
    /// Un número, un texto, un tramo `1..=5`...
    Suelto(String),
    /// Una variante, `true`, `false` o una tupla (sin nombre), con lo que lleva dentro.
    Variante {
        nombre: String,
        datos: Vec<Forma>,
        /// Acaba en `..`: lo que falte da igual.
        resto: bool,
    },
    /// `a | b`
    Una(Vec<Forma>),
}

/// Corta por `separador` fuera de paréntesis y de comillas.
fn cortar(texto: &str, separador: char) -> Vec<&str> {
    let mut trozos = Vec::new();
    let (mut hondo, mut inicio) = (0, 0);
    let mut comillas = None;
    for (i, letra) in texto.char_indices() {
        match (comillas, letra) {
            (Some(c), _) => {
                if c == letra {
                    comillas = None;
                }
            }
            (None, '"' | '\'') => comillas = Some(letra),
            (None, '(' | '{' | '[') => hondo += 1,
            (None, ')' | '}' | ']') => hondo -= 1,
            (None, _) if letra == separador && hondo == 0 => {
                trozos.push(texto.hasta(i).desde(inicio).trim());
                inicio = i + letra.len_utf8();
            }
            _ => {}
        }
    }
    trozos.push(texto.desde(inicio).trim());
    trozos
}

impl Patron {
    /// Lee una puerta tal como se escribe: `Ficha::Roja(n) if n > 3`. `None`: no hay nada escrito.
    pub fn leer(texto: &str) -> Option<Patron> {
        let (patron, condicion) = match texto.partido(" if ") {
            Some((patron, _)) => (patron, true),
            None => (texto, false),
        };
        Some(Patron {
            forma: leer_forma(patron.trim())?,
            condicion,
        })
    }
}

fn leer_forma(texto: &str) -> Option<Forma> {
    let alternativas = cortar(texto, '|');
    if alternativas.len() > 1 {
        let formas: Option<_> = alternativas.into_iter().map(leer_forma).collect();
        return Some(Forma::Una(formas?));
    }
    // `&patron`, `ref patron` y `nombre @ patron` miran lo mismo que `patron`.
    let texto = texto.trim_start_matches('&').trim();
    let texto = texto.strip_prefix("ref ").unwrap_or(texto);
    let texto = texto.strip_prefix("mut ").unwrap_or(texto);
    let texto = match texto.partido(" @ ") {
        Some((nombre, patron)) if !nombre.contains(['(', '{']) => patron.trim(),
        _ => texto,
    };
    let primera = texto.chars().next()?;
    if let Some(dentro) = texto.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        return variante("", dentro);
    }
    let es_nombre = de_nombre(primera) && !primera.is_ascii_digit();
    let fin = texto.find(['(', '{']).unwrap_or(texto.len());
    let (ruta, datos) = (texto.hasta(fin), texto.desde(fin));
    if !es_nombre || ruta.donde("..").is_some() {
        return Some(Forma::Suelto(texto.into()));
    }
    let nombre = ruta.trim().ultimo_nombre();
    if let Some(dentro) = datos.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        return variante(nombre, dentro);
    }
    if let Some(dentro) = datos.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
        // De `{ peso: 3, .. }` solo importa si algún campo pide algo concreto.
        for campo in cortar(dentro, ',') {
            if let Some((_, patron)) = campo.split_once(':')
                && leer_forma(patron.trim())? != Forma::Cualquiera
            {
                return Some(Forma::Suelto(texto.into()));
            }
        }
        return variante(nombre, "..");
    }
    let solo_nombre = ruta.donde("::").is_none() && (es_minuscula(primera) || primera == '_');
    if solo_nombre && !matches!(nombre, "true" | "false") {
        return Some(Forma::Cualquiera);
    }
    variante(nombre, "")
}

fn variante(nombre: &str, dentro: &str) -> Option<Forma> {
    let mut datos = Vec::new();
    let mut resto = false;
    for dato in cortar(dentro, ',') {
        match dato {
            "" => {}
            ".." => resto = true,
            _ => datos.push(leer_forma(dato)?),
        }
    }
    Some(Forma::Variante {
        nombre: nombre.into(),
        datos,
        resto,
    })
}

/// ¿Encaja la ficha en la puerta, sin contar la condición `if`?
pub fn encaja(puerta: &Patron, ficha: &Patron) -> bool {
    encaja_forma(&puerta.forma, &ficha.forma)
}

fn encaja_forma(puerta: &Forma, ficha: &Forma) -> bool {
    match (puerta, ficha) {
        (Forma::Cualquiera, _) => true,
        (Forma::Una(formas), _) => formas.iter().any(|f| encaja_forma(f, ficha)),
        (Forma::Suelto(p), Forma::Suelto(f)) => p == f || en_tramo(p, f) || campos_encajan(p, f),
        // `Sonando { .. }` con la ficha `Sonando { segundos: 3 }`.
        (Forma::Variante { nombre, .. }, Forma::Suelto(f)) => {
            con_campos(f).is_some_and(|(suyo, _)| suyo == nombre)
        }
        (
            Forma::Variante {
                nombre,
                datos,
                resto,
            },
            Forma::Variante {
                nombre: suyo,
                datos: suyos,
                ..
            },
        ) => {
            nombre == suyo
                && (*resto || datos.len() == suyos.len())
                && datos.iter().zip(suyos).all(|(p, f)| encaja_forma(p, f))
        }
        _ => false,
    }
}

/// `Alarma::Sonando { segundos: 3, .. }`: su nombre corto y cada campo con lo que pide o lo que lleva. Un campo
/// suelto se llama igual que lo que saca: `segundos`.
fn con_campos(texto: &str) -> Option<(&str, Vec<(&str, &str)>)> {
    let (ruta, dentro) = texto.split_once('{')?;
    let nombre = ruta.trim().ultimo_nombre();
    let dentro = dentro.trim_end().strip_suffix('}')?;
    let campos = cortar(dentro, ',')
        .into_iter()
        .filter(|c| !matches!(*c, "" | ".."))
        .map(|c| match c.split_once(':') {
            Some((campo, pide)) => (campo.trim(), pide.trim()),
            None => (c, c),
        });
    Some((nombre, campos.collect()))
}

/// Cada campo de la puerta encaja con el de la ficha.
fn campos_encajan(puerta: &str, ficha: &str) -> bool {
    let (Some((nombre, pide)), Some((suyo, lleva))) = (con_campos(puerta), con_campos(ficha))
    else {
        return false;
    };
    nombre == suyo
        && pide.iter().all(|(campo, patron)| {
            let valor = lleva.iter().find(|(c, _)| c == campo).map(|(_, v)| *v);
            let (Some(patron), Some(valor)) = (leer_forma(patron), valor.and_then(leer_forma))
            else {
                return false;
            };
            encaja_forma(&patron, &valor)
        })
}

/// Lo que sale de la ficha al entrar por la puerta, con la etiqueta que le pone el patrón:
/// `Probar(codigo)` con `Probar(1234)` saca `codigo`, que es `1234`.
pub fn etiquetas(puerta: &str, ficha: &str) -> Vec<(String, String)> {
    let puerta = puerta.partido(" if ").map_or(puerta, |(p, _)| p);
    let mut salen = Vec::new();
    etiquetar(puerta, ficha, &mut salen);
    salen
}

fn etiquetar(patron: &str, valor: &str, salen: &mut Vec<(String, String)>) {
    let (patron, valor) = (patron.trim(), valor.trim());
    let alternativas = cortar(patron, '|');
    if alternativas.len() > 1 {
        let encaja_con = |p: &&str| match (leer_forma(p), leer_forma(valor)) {
            (Some(p), Some(v)) => encaja_forma(&p, &v),
            _ => false,
        };
        if let Some(una) = alternativas.into_iter().find(encaja_con) {
            etiquetar(una, valor, salen);
        }
        return;
    }
    let patron = patron.trim_start_matches('&').trim();
    let patron = patron.strip_prefix("ref ").unwrap_or(patron);
    let patron = patron.strip_prefix("mut ").unwrap_or(patron);
    if let Some((nombre, dentro)) = patron.partido(" @ ")
        && !nombre.contains(['(', '{'])
    {
        salen.push((nombre.trim().into(), valor.into()));
        return etiquetar(dentro, valor, salen);
    }
    if let (Some((_, pide)), Some((_, lleva))) = (con_campos(patron), con_campos(valor)) {
        for (campo, patron) in pide {
            if let Some((_, valor)) = lleva.iter().find(|(c, _)| *c == campo) {
                etiquetar(patron, valor, salen);
            }
        }
        return;
    }
    let dentro = |texto: &str| -> Option<Vec<String>> {
        let (_, dentro) = texto.split_once('(')?;
        let dentro = dentro.strip_suffix(')')?;
        Some(cortar(dentro, ',').into_iter().map(String::from).collect())
    };
    if let (Some(pide), Some(lleva)) = (dentro(patron), dentro(valor)) {
        for (patron, valor) in pide.iter().zip(&lleva).take_while(|(p, _)| *p != "..") {
            etiquetar(patron, valor, salen);
        }
        return;
    }
    let es_nombre = patron.starts_with(es_minuscula) && patron.chars().all(de_nombre);
    if es_nombre && !matches!(patron, "true" | "false" | "else") {
        salen.push((patron.into(), valor.into()));
    }
}

/// `4` está en `1..=5`, y `'c'` en `'a'..='f'`.
fn en_tramo(tramo: &str, ficha: &str) -> bool {
    let numero = |texto: &str| -> Option<i64> {
        let texto = texto.trim();
        let letra = texto.strip_prefix('\'').and_then(|t| t.strip_suffix('\''));
        match letra {
            Some(letra) => letra.chars().next().map(|c| i64::from(u32::from(c))),
            None => texto.replace('_', "").parse().ok(),
        }
    };
    let Some((desde, hasta)) = tramo.partido("..") else {
        return false;
    };
    let (hasta, incluido) = match hasta.strip_prefix('=') {
        Some(hasta) => (hasta, 1),
        None => (hasta, 0),
    };
    let Some(ficha) = numero(ficha) else {
        return false;
    };
    let empieza = desde.is_empty() || numero(desde).is_some_and(|d| d <= ficha);
    let acaba = hasta.is_empty() || numero(hasta).is_some_and(|h| ficha < h + incluido);
    empieza && acaba
}

/// Las fichas que no encajan en ninguna puerta, escritas como las escribe `rustc`. Vacío: el `match`
/// está completo. `selector`: el tipo de lo que se mira.
///
/// ```
/// use memoria::patrones::{Patron, faltan};
///
/// let puertas: Vec<Patron> = ["Some(true)", "None"].into_iter().filter_map(Patron::leer).collect();
/// assert_eq!(faltan(&puertas, "Option<bool>", &[]), ["Some(false)"]);
/// ```
pub fn faltan(puertas: &[Patron], selector: &str, selectores: Selectores) -> Vec<String> {
    let filas = puertas
        .iter()
        .filter(|p| !p.condicion)
        .map(|p| vec![p.forma.clone()])
        .collect();
    let sin_cubrir = casos(filas, &[selector.to_string()], selectores);
    let mut faltan = Vec::new();
    for caso in sin_cubrir.into_iter().flatten() {
        if !faltan.contains(&caso) {
            faltan.push(caso);
        }
    }
    faltan
}

/// ¿Sobra la puerta? Es que las de antes ya se llevan todas las fichas que encajan en ella: `rustc`
/// avisa con «unreachable pattern». Con números y textos puede no darse cuenta, pero nunca acusa a
/// una puerta que sí se abre.
pub fn sobra(antes: &[Patron], puerta: &Patron, selector: &str, selectores: Selectores) -> bool {
    let libres = faltan(antes, selector, selectores);
    !libres
        .iter()
        .filter_map(|libre| Patron::leer(libre))
        .any(|libre| se_cruzan(&libre.forma, &puerta.forma))
}

/// ¿Hay alguna ficha que encaje en las dos?
fn se_cruzan(una: &Forma, otra: &Forma) -> bool {
    match (una, otra) {
        (Forma::Una(formas), f) | (f, Forma::Una(formas)) => formas.iter().any(|g| se_cruzan(f, g)),
        (
            Forma::Variante {
                nombre: a,
                datos: suyos,
                ..
            },
            Forma::Variante {
                nombre: b,
                datos: otros,
                ..
            },
        ) => a == b && suyos.iter().zip(otros).all(|(x, y)| se_cruzan(x, y)),
        _ => true,
    }
}

/// Las variantes de un tipo, con los tipos de lo que llevan. `None`: tiene demasiados valores para
/// contarlos uno a uno (un número, un texto).
fn variantes(tipo: &str, selectores: Selectores) -> Option<Vec<(String, Vec<String>)>> {
    let tipo = tipos::mirado(tipo);
    let partes = || -> Vec<String> { tipos::partes(tipo).iter().map(|t| t.to_string()).collect() };
    let de = |n: usize| partes().get(n).cloned().into_iter().collect::<Vec<_>>();
    if tipo.starts_with('(') {
        return Some(vec![(String::new(), partes())]);
    }
    let nombre = tipo.split('<').next().unwrap_or(tipo);
    let sin_datos = |nombre: &str| (nombre.to_string(), Vec::new());
    // Sin `<...>` no se sabe qué llevan: algo que solo cubre un `_`.
    let o_algo = |mut datos: Vec<String>| {
        if datos.is_empty() {
            datos.push("?".into());
        }
        datos
    };
    Some(match nombre {
        "bool" => vec![sin_datos("false"), sin_datos("true")],
        "Option" => vec![sin_datos("None"), ("Some".into(), o_algo(de(0)))],
        "Result" => vec![("Ok".into(), o_algo(de(0))), ("Err".into(), o_algo(de(1)))],
        _ => {
            let (_, suyas) = selectores.iter().find(|(n, _)| n == nombre)?;
            suyas
                .iter()
                .map(|v| {
                    let datos = tipos::partes(v).iter().map(|t| t.to_string()).collect();
                    let suelta = v.split(['(', '{', ' ']).next().unwrap_or(v);
                    (format!("{nombre}::{suelta}"), datos)
                })
                .collect()
        }
    })
}

/// Los casos que no cubre ninguna fila, uno por cada columna.
fn casos(filas: Vec<Vec<Forma>>, columnas: &[String], selectores: Selectores) -> Vec<Vec<String>> {
    let Some((tipo, otras)) = columnas.split_first() else {
        // Ya no queda nada que mirar: si ninguna fila llegó hasta aquí, es un caso sin cubrir.
        return if filas.is_empty() {
            vec![Vec::new()]
        } else {
            Vec::new()
        };
    };
    let filas = sin_alternativas(filas);
    let concreta = |f: &Vec<Forma>| f.first() != Some(&Forma::Cualquiera);
    let suyas = if filas.iter().any(concreta) {
        variantes(tipo, selectores)
    } else {
        None
    };
    let mut sin_cubrir = Vec::new();
    let Some(suyas) = suyas else {
        // Nadie pide nada concreto, o hay demasiados valores: solo cuentan las filas con `_`.
        let generales = filas
            .into_iter()
            .filter(|f| !concreta(f))
            .map(|f| f[1..].to_vec())
            .collect();
        for mut caso in casos(generales, otras, selectores) {
            caso.insert(0, "_".into());
            sin_cubrir.push(caso);
        }
        return sin_cubrir;
    };
    for (nombre, datos) in suyas {
        let corto = nombre.ultimo_nombre();
        let mut quedan = Vec::new();
        for fila in &filas {
            let mut nueva = match &fila[0] {
                Forma::Cualquiera => Vec::new(),
                Forma::Variante {
                    nombre, datos: d, ..
                } if nombre == corto => d.clone(),
                _ => continue,
            };
            nueva.resize(datos.len(), Forma::Cualquiera);
            nueva.extend_from_slice(&fila[1..]);
            quedan.push(nueva);
        }
        let columnas: Vec<String> = datos.iter().chain(otras).cloned().collect();
        for caso in casos(quedan, &columnas, selectores) {
            let (dentro, fuera) = caso.split_at(datos.len());
            let mut escrito = nombre.clone();
            if !dentro.is_empty() || nombre.is_empty() {
                escrito.push_str(&format!("({})", dentro.join(", ")));
            }
            let mut caso = vec![escrito];
            caso.extend_from_slice(fuera);
            sin_cubrir.push(caso);
        }
    }
    sin_cubrir
}

/// `a | b` en la primera columna son dos filas.
fn sin_alternativas(filas: Vec<Vec<Forma>>) -> Vec<Vec<Forma>> {
    let mut sueltas = Vec::new();
    for fila in filas {
        match &fila[0] {
            Forma::Una(formas) => {
                let una_a_una = formas.iter().map(|f| {
                    let mut nueva = vec![f.clone()];
                    nueva.extend_from_slice(&fila[1..]);
                    nueva
                });
                sueltas.extend(sin_alternativas(una_a_una.collect()));
            }
            _ => sueltas.push(fila),
        }
    }
    sueltas
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn selectores() -> Vec<(String, Vec<String>)> {
        let variantes = |v: &[&str]| v.iter().map(ToString::to_string).collect();
        vec![
            ("Color".into(), variantes(&["Rojo", "Verde"])),
            (
                "Ficha".into(),
                variantes(&[
                    "Lisa",
                    "Pintada(Color)",
                    "Doble(u8, bool)",
                    "Rara { peso: u8 }",
                ]),
            ),
        ]
    }

    fn que_falta(selector: &str, puertas: &[&str]) -> Vec<String> {
        let puertas: Vec<Patron> = puertas.iter().map(|p| Patron::leer(p).unwrap()).collect();
        faltan(&puertas, selector, &selectores())
    }

    #[test]
    fn el_match_completo() {
        for (selector, puertas) in [
            ("bool", &["true", "false"][..]),
            ("Color", &["Color::Rojo | Color::Verde"]),
            (
                "Option<Color>",
                &["None", "Some(Color::Rojo)", "Some(Color::Verde)"],
            ),
            ("Result<u8, String>", &["Ok(n)", "Err(_)"]),
            (
                "Ficha",
                &[
                    "Ficha::Lisa",
                    "Ficha::Pintada(c)",
                    "Ficha::Doble(..)",
                    "Ficha::Rara { .. }",
                ],
            ),
            ("Ficha", &["Ficha::Doble(3, true)", "otra"]),
            (
                "(bool, Color)",
                &["(true, _)", "(false, Color::Rojo)", "(_, Color::Verde)"],
            ),
            ("&Option<u8>", &["Some(0)", "Some(_)", "None"]),
            ("i32", &["1..=5", "_"]),
        ] {
            assert_eq!(
                que_falta(selector, puertas),
                Vec::<String>::new(),
                "{puertas:?}"
            );
        }
    }

    #[test]
    fn las_puertas_que_faltan() {
        for (selector, puertas, faltan) in [
            ("Color", &["Color::Rojo"][..], &["Color::Verde"][..]),
            (
                "Option<Color>",
                &["Some(Color::Rojo)"],
                &["None", "Some(Color::Verde)"],
            ),
            ("Option<u8>", &["Some(n) if n > 3", "None"], &["Some(_)"]),
            (
                "Ficha",
                &["Ficha::Lisa"],
                &["Ficha::Pintada(_)", "Ficha::Doble(_, _)", "Ficha::Rara"],
            ),
            (
                "Ficha",
                &[
                    "Ficha::Doble(_, true)",
                    "Ficha::Lisa",
                    "Ficha::Pintada(_)",
                    "Ficha::Rara { peso: 3 }",
                ],
                &["Ficha::Doble(_, false)", "Ficha::Rara"],
            ),
            (
                "(bool, bool)",
                &["(true, true)"],
                &["(false, _)", "(true, false)"],
            ),
            ("i32", &["1", "2..=9"], &["_"]),
        ] {
            assert_eq!(que_falta(selector, puertas), faltan, "{puertas:?}");
        }
    }

    #[test]
    fn las_puertas_que_sobran() {
        for (selector, antes, puerta, si) in [
            ("Color", &["_"][..], "Color::Rojo", true),
            (
                "Color",
                &["Color::Rojo"],
                "Color::Rojo | Color::Verde",
                false,
            ),
            ("Color", &["Color::Rojo", "Color::Verde"], "_", true),
            ("Option<Color>", &["Some(Color::Rojo)"], "Some(_)", false),
            ("Option<Color>", &["Some(_)"], "Some(Color::Verde)", true),
            ("Option<Color>", &["Some(c) if alegre(c)"], "Some(_)", false),
            (
                "(bool, bool)",
                &["(true, _)", "(_, true)"],
                "(false, false)",
                false,
            ),
            (
                "(bool, bool)",
                &["(true, _)", "(_, true)"],
                "(true, true)",
                true,
            ),
            ("u8", &["3"], "_", false),
        ] {
            let antes: Vec<Patron> = antes.iter().map(|p| Patron::leer(p).unwrap()).collect();
            let puerta_ = Patron::leer(puerta).unwrap();
            assert_eq!(
                sobra(&antes, &puerta_, selector, &selectores()),
                si,
                "{puerta}"
            );
        }
    }

    #[test]
    fn por_que_rampa_baja() {
        for (puerta, ficha, si) in [
            ("Ficha::Doble(1..=5, true)", "Ficha::Doble(4, true)", true),
            ("Ficha::Doble(1..=5, true)", "Ficha::Doble(6, true)", false),
            ("Ficha::Doble(1..5, _)", "Ficha::Doble(5, true)", false),
            ("Some(x @ 'a'..='f')", "Some('c')", true),
            ("Some(\"a | b\") | None", "Some(\"a | b\")", true),
            ("Ficha::Lisa", "Ficha::Pintada(Color::Rojo)", false),
            ("_", "7", true),
            ("Ficha::Rara { .. }", "Ficha::Rara { peso: 3 }", true),
            ("Ficha::Rara { peso }", "Ficha::Rara { peso: 3 }", true),
            (
                "Ficha::Rara { peso: 1..=5 }",
                "Ficha::Rara { peso: 3 }",
                true,
            ),
            (
                "Ficha::Rara { peso: 4, .. }",
                "Ficha::Rara { peso: 3 }",
                false,
            ),
            ("Ficha::Lisa", "Ficha::Rara { peso: 3 }", false),
            ("else", "None", true),
        ] {
            let (p, f) = (Patron::leer(puerta).unwrap(), Patron::leer(ficha).unwrap());
            assert_eq!(encaja(&p, &f), si, "{puerta} con {ficha}");
        }
    }

    #[test]
    fn lo_que_sale_de_la_ficha() {
        for (puerta, ficha, salen) in [
            (
                "Orden::Probar(codigo)",
                "Orden::Probar(1234)",
                "codigo = 1234",
            ),
            ("Orden::Usar('e')", "Orden::Usar('e')", ""),
            (
                "Some(nombre)",
                "Some(\"lupa, cuerda\")",
                "nombre = \"lupa, cuerda\"",
            ),
            ("Ficha::Doble(a, _)", "Ficha::Doble(3, true)", "a = 3"),
            ("Ficha::Doble(.., b)", "Ficha::Doble(3, true)", ""),
            ("(Some(a), b)", "(Some(1), None)", "a = 1; b = None"),
            ("Rara { peso } if peso > 2", "Rara { peso: 3 }", "peso = 3"),
            ("Rara { peso: p, .. }", "Rara { peso: 3 }", "p = 3"),
            ("n @ 1..=5", "3", "n = 3"),
            ("Some(a) | Otra(a)", "Otra(2)", "a = 2"),
            ("None", "None", ""),
            ("_", "7", ""),
            ("otra", "Ficha::Lisa", "otra = Ficha::Lisa"),
            ("else", "None", ""),
        ] {
            let suyas = etiquetas(puerta, ficha);
            let escritas: Vec<String> = suyas.iter().map(|(n, v)| format!("{n} = {v}")).collect();
            assert_eq!(escritas.join("; "), salen, "{puerta} con {ficha}");
        }
    }
}
