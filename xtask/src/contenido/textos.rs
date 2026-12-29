//! Reglas de los textos que ve quien juega: tipos de campo (6.6.3) y términos prohibidos del
//! canon (b.10), leídos de `contenido/terminos-prohibidos.toml`.
//!
//! **Rust que se ve aquí:** en [`cargar_terminos`], `collect` junta muchos `Result` en uno: o la
//! lista entera o el primer error (paradas 11 y 15).

use std::path::Path;
use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};
use serde::Deserialize;

use super::Problemas;
use super::directivas::palabras;

/// Un término prohibido ya preparado para buscarlo.
#[derive(Debug)]
pub struct TerminoProhibido {
    pub id: String,
    pub patron: Regex,
    pub sustituto: String,
    pub excepciones: Vec<Regex>,
}

#[derive(Deserialize)]
struct ArchivoTerminos {
    termino: Vec<TerminoToml>,
}

#[derive(Deserialize)]
struct TerminoToml {
    id: String,
    patron: String,
    sustituto: String,
    #[serde(default)]
    excepciones: Vec<String>,
    ambito: String,
}

fn sin_mayusculas(patron: &str) -> Result<Regex, regex::Error> {
    RegexBuilder::new(patron).case_insensitive(true).build()
}

/// Lee la lista del canon. Solo se usan los términos de ámbito `visible`: los de `interfaz`
/// (botones y avisos) no se aplican a la prosa de los retos.
pub fn cargar_terminos(ruta: &Path) -> Result<Vec<TerminoProhibido>, String> {
    let texto = std::fs::read_to_string(ruta)
        .map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    let archivo: ArchivoTerminos =
        toml::from_str(&texto).map_err(|e| format!("{}: {e}", ruta.display()))?;
    archivo
        .termino
        .into_iter()
        .filter(|t| t.ambito == "visible")
        .map(|t| {
            let patron =
                sin_mayusculas(&t.patron).map_err(|e| format!("patrón de «{}»: {e}", t.id))?;
            let excepciones = t
                .excepciones
                .iter()
                .map(|e| sin_mayusculas(e))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| format!("excepción de «{}»: {e}", t.id))?;
            Ok(TerminoProhibido {
                id: t.id,
                patron,
                sustituto: t.sustituto,
                excepciones,
            })
        })
        .collect()
}

/// Busca términos prohibidos en un texto visible. Una aparición se permite si la cubre una
/// excepción del canon o si su línea del TOML (o la de justo encima) lleva
/// `# lint: permitir <id>`.
pub fn revisar_terminos(
    texto: &str,
    toml_crudo: &str,
    terminos: &[TerminoProhibido],
    archivo: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    for termino in terminos {
        for aparicion in termino.patron.find_iter(texto) {
            let cubierta = termino.excepciones.iter().any(|excepcion| {
                excepcion
                    .find_iter(texto)
                    .any(|e| e.start() <= aparicion.start() && aparicion.end() <= e.end())
            });
            if cubierta || permitido_en_el_toml(toml_crudo, aparicion.as_str(), &termino.id) {
                continue;
            }
            problemas.error(
                archivo,
                campo,
                format!(
                    "«{}» no se usa así en los textos del juego (canon b.10). Usa: {}. Si de verdad es una excepción, pon `# lint: permitir {}` en la línea de encima",
                    aparicion.as_str(),
                    termino.sustituto,
                    termino.id
                ),
            );
        }
    }
}

fn permitido_en_el_toml(toml_crudo: &str, aparicion: &str, id: &str) -> bool {
    let marca = format!("# lint: permitir {id}");
    let lineas: Vec<&str> = toml_crudo.lines().collect();
    lineas.iter().enumerate().any(|(n, linea)| {
        linea.contains(aparicion)
            && (linea.contains(&marca) || n > 0 && lineas[n - 1].trim_start().starts_with(&marca))
    })
}

/// `TextoCorto`: una línea sin Markdown, sin espacios en los extremos, con longitud máxima.
pub fn corto(texto: &str, maximo: usize, archivo: &str, campo: &str, problemas: &mut Problemas) {
    if texto.contains('\n') {
        problemas.error(archivo, campo, "tiene que ser una sola línea");
    }
    if texto != texto.trim() {
        problemas.error(archivo, campo, "tiene espacios al principio o al final");
    }
    longitud(texto, maximo, archivo, campo, problemas);
}

/// `TextoEnLinea`: Markdown en línea (`*cursiva*`, `**negrita**`, `` `código` ``, `[[término]]`),
/// sin bloques, sin enlaces externos y sin HTML.
pub fn en_linea(texto: &str, maximo: usize, archivo: &str, campo: &str, problemas: &mut Problemas) {
    if texto.trim().is_empty() {
        problemas.error(archivo, campo, "está vacío");
        return;
    }
    if texto.contains("\n\n") {
        problemas.error(
            archivo,
            campo,
            "tiene párrafos: aquí solo va una frase o dos, sin líneas en blanco",
        );
    }
    longitud(texto, maximo, archivo, campo, problemas);
    markdown_comun(texto, archivo, campo, problemas);
}

/// `TextoLargo`: Markdown con párrafos y listas cortas; sin títulos, HTML ni imágenes.
pub fn largo(texto: &str, maximo: usize, archivo: &str, campo: &str, problemas: &mut Problemas) {
    if texto.trim().is_empty() {
        problemas.error(archivo, campo, "está vacío");
        return;
    }
    longitud(texto.trim(), maximo, archivo, campo, problemas);
    if texto.lines().any(|l| l.trim_start().starts_with('#')) {
        problemas.error(archivo, campo, "tiene un título (#): aquí no van títulos");
    }
    if sin_codigo(texto).contains("![") {
        problemas.error(archivo, campo, "tiene una imagen: aquí no van imágenes");
    }
    markdown_comun(texto, archivo, campo, problemas);
}

const PALABRAS_POR_FRASE: usize = 20;
const PALABRAS_ENTRE_PARENTESIS: usize = 4;

/// Lo que se puede medir de un texto de «Lectura fácil» (plan 4.15.6), además de lo que se le pide a cualquiera: frases de
/// 20 palabras como mucho, sin paréntesis largos y sin porcentajes. `normal` es el texto al que sustituye. Las demás
/// pautas están en `COMO-ESCRIBIR-UN-RETO.md`.
pub fn facil(texto: &str, normal: &str, archivo: &str, campo: &str, problemas: &mut Problemas) {
    static PARENTESIS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\(([^()]*)\)").expect("vale"));

    if texto.split_whitespace().eq(normal.split_whitespace()) {
        let mensaje = "es igual que el normal: bórralo, que ya sale ese";
        problemas.error(archivo, campo, mensaje);
    }
    for mensaje in frases_largas(texto) {
        problemas.error(archivo, campo, mensaje);
    }
    let limpio = para_contar(texto);
    for dentro in PARENTESIS.captures_iter(&limpio) {
        if palabras(&dentro[1]) > PALABRAS_ENTRE_PARENTESIS {
            let mensaje = format!(
                "«{}» no va entre paréntesis: dilo en otra frase",
                &dentro[1]
            );
            problemas.error(archivo, campo, mensaje);
        }
    }
    if limpio.contains('%') || limpio.to_lowercase().contains("por ciento") {
        let mensaje = "tiene un porcentaje: di cuántos de cuántos, «3 de 4»";
        problemas.error(archivo, campo, mensaje);
    }
}

/// Las narraciones de las láminas y las fichas del Escribano no tienen versión fácil: sus frases ya son así de cortas
/// para todo el mundo. Avisa de las que no.
pub fn avisar_de_las_largas(texto: &str, archivo: &str, campo: &str, problemas: &mut Problemas) {
    for mensaje in frases_largas(texto) {
        problemas.aviso(archivo, campo, mensaje);
    }
}

/// Lo que se dice de cada frase de más de 20 palabras.
fn frases_largas(texto: &str) -> Vec<String> {
    let mut mensajes = Vec::new();
    for frase in frases(&para_contar(texto)) {
        let suyas = palabras(&frase);
        if suyas > PALABRAS_POR_FRASE {
            let empieza: Vec<&str> = frase.split_whitespace().take(5).collect();
            mensajes.push(format!(
                "la frase «{}…» tiene {suyas} palabras (máximo {PALABRAS_POR_FRASE}): pártela en dos",
                empieza.join(" ")
            ));
        }
    }
    mensajes
}

/// Un trozo de código cuenta como una palabra, y un término, como lo que se lee de él.
fn para_contar(texto: &str) -> String {
    static TERMINO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]").expect("vale"));
    let sin_codigo = CODIGO.replace_all(texto, "`x`");
    TERMINO.replace_all(&sin_codigo, "$1").into_owned()
}

/// Las frases de un texto. Cada párrafo y cada elemento de una lista empieza una; un salto de línea suelto, no.
fn frases(texto: &str) -> Vec<String> {
    let mut frases = vec![String::new()];
    for linea in texto.lines() {
        let primera = linea.split_whitespace().next().unwrap_or_default();
        let numerado = |p: &str| p.strip_suffix('.').is_some_and(|n| n.parse::<u8>().is_ok());
        let de_lista = primera == "-" || numerado(primera);
        if primera.is_empty() || de_lista {
            frases.push(String::new());
        }
        for palabra in linea.split_whitespace() {
            if let Some(frase) = frases.last_mut() {
                frase.push_str(palabra);
                frase.push(' ');
            }
            let sin_cierre = palabra.trim_end_matches(['»', '”', '"', ')', '*']);
            if sin_cierre.ends_with(['.', '?', '!']) {
                frases.push(String::new());
            }
        }
    }
    frases
}

/// Los trozos de `código` de un texto.
pub fn trozos_de_codigo(texto: &str) -> impl Iterator<Item = &str> {
    CODIGO.find_iter(texto).map(|t| t.as_str())
}

static CODIGO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").expect("vale"));

/// El texto sin sus trozos de `código`: dentro sí puede haber `<T>`, que no es HTML, o `vec![5]`, que no es una imagen.
fn sin_codigo(texto: &str) -> String {
    CODIGO.replace_all(texto, "").into_owned()
}

fn markdown_comun(texto: &str, archivo: &str, campo: &str, problemas: &mut Problemas) {
    if texto.contains("http://") || texto.contains("https://") {
        problemas.error(
            archivo,
            campo,
            "tiene un enlace escrito a mano: las URL del Libro salen de `libro`",
        );
    }
    let html = Regex::new(r"</?[a-zA-Z][a-zA-Z0-9]*[\s/>]").expect("patrón válido");
    if html.is_match(&sin_codigo(texto)) {
        problemas.error(archivo, campo, "tiene HTML: aquí solo va Markdown en línea");
    }
    if !texto.matches('`').count().is_multiple_of(2) {
        problemas.error(
            archivo,
            campo,
            "hay una comilla invertida ` sin cerrar: el código va entre dos, `así`",
        );
    }
}

fn longitud(texto: &str, maximo: usize, archivo: &str, campo: &str, problemas: &mut Problemas) {
    let n = texto.chars().count();
    if n > maximo {
        problemas.error(
            archivo,
            campo,
            format!("{n} caracteres (máximo {maximo}): acórtalo"),
        );
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn terminos() -> Vec<TerminoProhibido> {
        let ruta =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../contenido/terminos-prohibidos.toml");
        cargar_terminos(&ruta).expect("la lista del canon se lee")
    }

    fn errores(texto: &str, crudo: &str) -> Vec<String> {
        let mut problemas = Problemas::default();
        revisar_terminos(
            texto,
            crudo,
            &terminos(),
            "r.toml",
            "explicacion",
            &mut problemas,
        );
        problemas.lista.into_iter().map(|p| p.mensaje).collect()
    }

    #[test]
    fn encuentra_un_termino_prohibido() {
        let lista = errores("Lee el informe del Perito.", "");
        // «informe del Perito» (término perito) e «informe» (término informe).
        assert_eq!(lista.len(), 2, "{lista:?}");
        assert!(lista.iter().any(|m| m.contains("«informe del Perito»")));
    }

    #[test]
    fn respeta_las_excepciones_del_canon() {
        assert!(errores("Es el golpe del siglo.", "").is_empty());
        assert!(!errores("Tercer golpe de la noche.", "").is_empty());
    }

    #[test]
    fn respeta_la_marca_en_el_toml() {
        let crudo = "# lint: permitir ganzua\ntexto = \"La ganzúa del Palanca\"\n";
        assert!(errores("La ganzúa del Palanca", crudo).is_empty());
    }

    #[test]
    fn detecta_html_y_enlaces_pero_no_genericos_en_codigo() {
        let mut problemas = Problemas::default();
        en_linea("Un `Vec<u8>` vale", 280, "r", "c", &mut problemas);
        assert!(problemas.lista.is_empty(), "{:?}", problemas.lista);
        en_linea(
            "Mira <b>esto</b> en https://x",
            280,
            "r",
            "c",
            &mut problemas,
        );
        assert_eq!(problemas.lista.len(), 2);
    }

    #[test]
    fn un_texto_facil_se_mide_frase_a_frase() {
        let mide = |texto: &str| -> Vec<String> {
            let mut problemas = Problemas::default();
            facil(texto, "El normal.", "r", "c", &mut problemas);
            problemas.lista.into_iter().map(|p| p.mensaje).collect()
        };
        let de = |palabras: usize| vec!["pa"; palabras].join(" ");
        // 20 caben. Un salto de línea no parte la frase; un punto, un párrafo o una lista, sí.
        assert!(mide(&format!("{}.", de(20))).is_empty());
        assert_eq!(mide(&format!("{}\n{}.", de(10), de(11))).len(), 1);
        for corte in [". ", ".» ", "? ", "\n\n", "\n- ", "\n2. "] {
            let texto = format!("{}{corte}{}", de(15), de(15));
            assert!(mide(&texto).is_empty(), "{texto}");
        }
        // El código es una palabra, y un término, lo que se lee.
        let con_codigo = format!("{} `let mut a = 1 + 2;`", de(19));
        assert!(mide(&con_codigo).is_empty());
        assert!(mide(&format!("{} [[ambito|ámbito]]", de(19))).is_empty());
        assert_eq!(mide(&format!("{} [[x|muy largo]]", de(19))).len(), 1);

        assert!(mide("Un número (sin signo) vale.").is_empty());
        assert!(mide("Un número (uno que no lleva signo) vale.")[0].contains("entre paréntesis"));
        assert!(mide("Aciertas el 75 %.")[0].contains("«3 de 4»"));
        assert!(mide("Usa `a % b`.").is_empty());
        assert!(mide("El\nnormal.")[0].contains("bórralo"));
    }

    #[test]
    fn una_macro_no_es_una_imagen() {
        let mut problemas = Problemas::default();
        largo("Con `vec![5]` ya va lleno.", 900, "r", "c", &mut problemas);
        assert!(problemas.lista.is_empty(), "{:?}", problemas.lista);
        largo("![una caja](caja.png)", 900, "r", "c", &mut problemas);
        assert_eq!(problemas.lista.len(), 1);
    }
}
