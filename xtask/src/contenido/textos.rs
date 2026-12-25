//! Reglas de los textos que ve quien juega: tipos de campo (6.6.3) y términos prohibidos del
//! canon (b.10), leídos de `contenido/terminos-prohibidos.toml`.

use std::path::Path;

use regex::{Regex, RegexBuilder};
use serde::Deserialize;

use super::Problemas;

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

/// El texto sin sus trozos de `código`: dentro sí puede haber `<T>`, que no es HTML, o `vec![5]`, que no es una imagen.
fn sin_codigo(texto: &str) -> String {
    Regex::new(r"`[^`]*`")
        .expect("patrón válido")
        .replace_all(texto, "")
        .into_owned()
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
    fn una_macro_no_es_una_imagen() {
        let mut problemas = Problemas::default();
        largo("Con `vec![5]` ya va lleno.", 900, "r", "c", &mut problemas);
        assert!(problemas.lista.is_empty(), "{:?}", problemas.lista);
        largo("![una caja](caja.png)", 900, "r", "c", &mut problemas);
        assert_eq!(problemas.lista.len(), 1);
    }
}
