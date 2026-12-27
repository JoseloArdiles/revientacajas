//! Reglas del código de los retos (6.6.3) y marcadores `@@id@@` / `@@id:texto@@`.
//!
//! Un marcador señala, dentro del programa, el sitio que se rellena, se elige o se cambia al jugar.
//! Aquí se buscan, se sustituyen por una respuesta para poder compilar, y se convierten en
//! posiciones para la web.
//!
//! **Rust que se ve aquí:** [`marcadores`] recorre el texto con `find` y trozos de `&str`, sin
//! copiarlo (parada 6). `let…else` corta en cuanto un marcador se queda sin cerrar (parada 8).

use std::collections::BTreeMap;

use nucleo::contenido::{CodigoMarcado, Marca};
use nucleo::{ClaseFicha, separar_en_fichas};

use super::Problemas;

/// Un marcador del código: un hueco vacío (`@@cuerpo@@`), una zona editable con su texto inicial
/// (`@@firma:String@@`) o un brazo de `match`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marcador {
    pub id: String,
    /// El texto inicial de una zona editable; `None` en un hueco vacío.
    pub inicial: Option<String>,
    /// Línea del código, desde 1.
    pub linea: u32,
}

/// Busca los marcadores en orden. `@@` nunca es Rust válido, así que no hay ambigüedad.
pub fn marcadores(codigo: &str) -> Result<Vec<Marcador>, String> {
    let mut lista = Vec::new();
    let mut resto = codigo;
    let mut desplazamiento = 0usize;
    while let Some(inicio) = resto.find("@@") {
        let tras = &resto[inicio + 2..];
        let Some(fin) = tras.find("@@") else {
            let linea = codigo[..desplazamiento + inicio].matches('\n').count() + 1;
            return Err(format!(
                "línea {linea} del código: un marcador «@@» sin cerrar. Se escribe @@id@@ o @@id:texto@@"
            ));
        };
        let dentro = &tras[..fin];
        let linea = (codigo[..desplazamiento + inicio].matches('\n').count() + 1) as u32;
        if dentro.contains('\n') {
            return Err(format!(
                "línea {linea} del código: un marcador no puede ocupar varias líneas"
            ));
        }
        let (id, inicial) = match dentro.split_once(':') {
            Some((id, texto)) => (id.to_string(), Some(texto.to_string())),
            None => (dentro.to_string(), None),
        };
        let id_valido = id.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !id_valido {
            return Err(format!(
                "línea {linea} del código: «{id}» no vale como nombre de marcador: usa minúsculas, cifras y «_»"
            ));
        }
        lista.push(Marcador { id, inicial, linea });
        let avance = inicio + 2 + fin + 2;
        desplazamiento += avance;
        resto = &resto[avance..];
    }
    Ok(lista)
}

/// Sustituye cada marcador por el texto de `valores` o, si no está, por su texto inicial. Un
/// hueco vacío sin valor es un error de quien llama.
pub fn sustituir(codigo: &str, valores: &BTreeMap<String, String>) -> Result<String, String> {
    let mut salida = String::with_capacity(codigo.len());
    let mut resto = codigo;
    while let Some(inicio) = resto.find("@@") {
        salida.push_str(&resto[..inicio]);
        let tras = &resto[inicio + 2..];
        let fin = tras
            .find("@@")
            .ok_or_else(|| "marcador sin cerrar".to_string())?;
        let dentro = &tras[..fin];
        let (id, inicial) = match dentro.split_once(':') {
            Some((id, texto)) => (id, Some(texto)),
            None => (dentro, None),
        };
        match (valores.get(id), inicial) {
            (Some(valor), _) => salida.push_str(valor),
            (None, Some(texto)) => salida.push_str(texto),
            (None, None) => return Err(format!("falta un valor para el hueco «{id}»")),
        }
        resto = &tras[fin + 2..];
    }
    salida.push_str(resto);
    Ok(salida)
}

/// Cambia los marcadores por posiciones: es la forma del código en el JSON (6.6.9). Un hueco vacío no
/// ocupa nada y una zona deja su texto inicial.
pub fn marcar(codigo: &str) -> Result<CodigoMarcado, String> {
    marcadores(codigo)?;
    let mut texto = String::with_capacity(codigo.len());
    let mut marcas = Vec::new();
    // Los marcadores están bien cerrados: al partir por `@@`, los trozos impares van dentro.
    for (n, trozo) in codigo.split("@@").enumerate() {
        if n % 2 == 0 {
            texto.push_str(trozo);
            continue;
        }
        let (id, inicial) = trozo.split_once(':').unwrap_or((trozo, ""));
        let desde = texto.len();
        texto.push_str(inicial);
        marcas.push(Marca {
            id: id.to_string(),
            desde,
            hasta: texto.len(),
        });
    }
    Ok(CodigoMarcado { texto, marcas })
}

/// Líneas máximas por capítulo del temario (temario §1.6): 8 en los capítulos 0 a 2, 15 en los 3
/// a 7, 25 en los 8 a 12 y 35 en los 13 a 16. Las cajas del distrito, 60.
pub fn lineas_maximas(capitulo: u32, es_caja_del_distrito: bool) -> usize {
    if es_caja_del_distrito {
        return 60;
    }
    match capitulo {
        0..=2 => 8,
        3..=7 => 15,
        8..=12 => 25,
        _ => 35,
    }
}

/// Las fases del Banco Central son trozos de un programa de verdad: cada una, hasta 75 líneas. Las
/// pruebas propias de un archivo se cuentan aparte.
pub const LINEAS_DE_UNA_FASE: usize = 75;

/// Un archivo sin su `mod tests`, que va siempre al final.
pub fn sin_pruebas(codigo: &str) -> String {
    match codigo.split_once("#[cfg(test)]") {
        Some((antes, _)) => format!("{}\n", antes.trim_end()),
        None => codigo.to_string(),
    }
}

/// Columnas: aviso a partir de 61 (la ventanilla es de 60) y error a partir de 73 (`rustfmt` con
/// `max_width = 72`). Se cuentan caracteres, no bytes.
pub const COLUMNAS_AVISO: usize = 60;
pub const COLUMNAS_MAXIMAS: usize = 72;

/// Cosas que no pueden salir en un reto porque cambian entre ejecuciones o equipos (6.8.5). `rand` no hace falta: aquí se
/// compila sin Cargo, así que un programa que lo use solo puede enseñar su error.
const PROHIBIDO_EN_CODIGO: &[(&str, &str)] = &[
    ("std::time", "la hora cambia en cada ejecución"),
    ("SystemTime", "la hora cambia en cada ejecución"),
    ("Instant::", "los tiempos cambian en cada ejecución"),
    (
        "thread::spawn",
        "los hilos están fuera del temario de la 1.0",
    ),
    (
        "size_of",
        "el tamaño de los punteros cambia entre 64 bits y el taller (32 bits)",
    ),
];

/// Comprueba las reglas de 6.6.3 sobre un programa ya sin marcadores. `campo` dice de dónde
/// viene (`codigo`, `[[pistas]] chuleta.codigo`...).
pub fn revisar(
    codigo: &str,
    maximo_lineas: usize,
    archivo: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    if codigo.trim().is_empty() {
        problemas.error(archivo, campo, "el código está vacío");
        return;
    }
    if !codigo.ends_with('\n') {
        problemas.error(
            archivo,
            campo,
            "el código tiene que terminar con un salto de línea: cierra las ''' en una línea aparte",
        );
    }
    let lineas: Vec<&str> = codigo.lines().collect();
    if lineas.len() > maximo_lineas {
        problemas.error(
            archivo,
            campo,
            format!(
                "{} líneas (máximo {maximo_lineas} en este capítulo): recorta el programa",
                lineas.len()
            ),
        );
    }
    for (n, linea) in lineas.iter().enumerate() {
        let n = n + 1;
        if linea.contains('\t') {
            problemas.error(
                archivo,
                campo,
                format!("línea {n} del código: tiene un tabulador; usa 4 espacios"),
            );
        }
        if let Some(c) = linea.chars().find(|c| (*c as u32) > 0xFFFF) {
            problemas.error(
                archivo,
                campo,
                format!(
                    "línea {n} del código: «{c}» está fuera del plano básico de Unicode (un emoji): las columnas del editor dejarían de coincidir"
                ),
            );
        }
        let columnas = linea.chars().count();
        if columnas > COLUMNAS_MAXIMAS {
            problemas.error(
                archivo,
                campo,
                format!("línea {n} del código: {columnas} columnas (máximo {COLUMNAS_MAXIMAS})"),
            );
        } else if columnas > COLUMNAS_AVISO {
            problemas.aviso(
                archivo,
                campo,
                format!(
                    "línea {n} del código: {columnas} columnas; en la ventanilla caben {COLUMNAS_AVISO}"
                ),
            );
        }
        if n < lineas.len() && linea.ends_with(' ') {
            problemas.error(
                archivo,
                campo,
                format!("línea {n} del código: tiene espacios al final"),
            );
        }
    }
    let raros: Vec<String> = separar_en_fichas(codigo)
        .into_iter()
        .filter(|f| {
            matches!(
                f.clase,
                ClaseFicha::Nombre | ClaseFicha::PalabraClave | ClaseFicha::Macro
            )
        })
        .filter(|f| !f.texto.is_ascii())
        .map(|f| f.texto)
        .collect();
    if !raros.is_empty() {
        problemas.error(
            archivo,
            campo,
            format!(
                "nombres con tildes o eñes: {}. En el código se escribe sin ellas (`botin`, `anadir`); los textos entre comillas sí las llevan",
                raros.join(", ")
            ),
        );
    }
    for (trozo, motivo) in PROHIBIDO_EN_CODIGO {
        if codigo.contains(trozo) {
            problemas.error(
                archivo,
                campo,
                format!("usa «{trozo}», que no se permite en un reto: {motivo}"),
            );
        }
    }
}

/// Las fichas que cuentan para comparar código: sin espacios ni comentarios (6.7.3).
pub fn fichas_significativas(codigo: &str) -> Vec<String> {
    separar_en_fichas(codigo)
        .into_iter()
        .filter(|f| !matches!(f.clase, ClaseFicha::Espacio | ClaseFicha::Comentario))
        .map(|f| f.texto)
        .collect()
}

/// Cuánto se parecen dos programas, de 0 a 1: el doble de la subsecuencia común más larga de
/// fichas dividido entre el total de fichas. 1 es idéntico.
pub fn parecido(a: &str, b: &str) -> f64 {
    let a = fichas_significativas(a);
    let b = fichas_significativas(b);
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let mut previa = vec![0usize; b.len() + 1];
    for x in &a {
        let mut actual = vec![0usize; b.len() + 1];
        for (j, y) in b.iter().enumerate() {
            actual[j + 1] = if x == y {
                previa[j] + 1
            } else {
                previa[j + 1].max(actual[j])
            };
        }
        previa = actual;
    }
    2.0 * previa[b.len()] as f64 / (a.len() + b.len()) as f64
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_huecos_y_zonas() {
        let codigo = "fn f(x: @@firma:String@@) {\n    @@cuerpo@@\n}\n";
        let lista = marcadores(codigo).unwrap();
        assert_eq!(
            lista,
            vec![
                Marcador {
                    id: "firma".into(),
                    inicial: Some("String".into()),
                    linea: 1
                },
                Marcador {
                    id: "cuerpo".into(),
                    inicial: None,
                    linea: 2
                },
            ]
        );
        let mut valores = BTreeMap::new();
        valores.insert("cuerpo".to_string(), "x.len()".to_string());
        assert_eq!(
            sustituir(codigo, &valores).unwrap(),
            "fn f(x: String) {\n    x.len()\n}\n"
        );
    }

    #[test]
    fn un_marcador_sin_cerrar_es_un_error() {
        assert!(marcadores("fn main() { @@hueco }\n").is_err());
        assert!(marcar("fn main() { @@hueco }\n").is_err());
    }

    /// Las posiciones son bytes: la «ñ» ocupa dos.
    #[test]
    fn los_marcadores_se_convierten_en_posiciones() {
        let marcado = marcar("ñ(@@a@@, @@b:&str@@)\n").unwrap();
        assert_eq!(marcado.texto, "ñ(, &str)\n");
        let posiciones: Vec<_> = marcado
            .marcas
            .iter()
            .map(|m| (m.id.as_str(), m.desde, m.hasta))
            .collect();
        assert_eq!(posiciones, [("a", 3, 3), ("b", 5, 9)]);
        assert_eq!(marcar("sin marcadores\n").unwrap().marcas, []);
    }

    /// Rellenar en `nucleo` y rellenar aquí dan el mismo programa: lo que se verificó con `rustc` es
    /// lo que se juega.
    #[test]
    fn el_nucleo_rellena_los_huecos_igual() {
        for (codigo, valores) in [
            (
                "fn f(x: @@firma:String@@) {\n    @@cuerpo@@\n}\n",
                ["&str", "x.len()"],
            ),
            ("@@a@@@@b@@", ["ñandú", ""]),
            ("let @@a:x@@ = «@@b@@»;", ["y", "ó"]),
        ] {
            let ids = marcadores(codigo).unwrap();
            let por_id = ids
                .iter()
                .zip(valores)
                .map(|(m, v)| (m.id.clone(), v.to_string()))
                .collect();
            assert_eq!(
                marcar(codigo).unwrap().con(&valores),
                sustituir(codigo, &por_id).unwrap(),
                "{codigo}"
            );
        }
    }

    #[test]
    fn el_parecido_ignora_espacios_y_comentarios() {
        let a = "fn main() {\n    let x = 1; // uno\n}\n";
        let b = "fn main() { let x = 1; }\n";
        assert_eq!(parecido(a, b), 1.0);
        let c = "fn main() {\n    println!(\"otra cosa\");\n}\n";
        assert!(parecido(a, c) < 0.8);
    }

    #[test]
    fn marca_columnas_tabuladores_y_nombres_con_tilde() {
        let mut problemas = Problemas::default();
        let codigo = format!(
            "fn main() {{\n\tlet año = 1;\n    // {}\n}}\n",
            "x".repeat(80)
        );
        revisar(&codigo, 8, "r.toml", "codigo", &mut problemas);
        let textos: Vec<String> = problemas.lista.iter().map(|p| p.mensaje.clone()).collect();
        assert!(textos.iter().any(|t| t.contains("tabulador")), "{textos:?}");
        assert!(
            textos.iter().any(|t| t.contains("columnas (máximo 72)")),
            "{textos:?}"
        );
        assert!(textos.iter().any(|t| t.contains("año")), "{textos:?}");
    }
}
