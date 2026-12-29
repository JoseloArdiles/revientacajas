//! Los catálogos (plan 6.6.5): lo que se escribe una sola vez y los retos citan por identificador.
//!
//! - `conceptos.toml`: las llaves del llavero;
//! - `malentendidos.toml`: las ideas equivocadas que descubren las opciones incorrectas;
//! - `libro.toml`: las direcciones del Libro;
//! - `errores-rustc.toml`: las fichas del Escribano, que se comprueban en [`super::escribano`];
//! - `glosario.toml`: lo que abre cada `[[término]]`, que se comprueba en [`super::glosario`].
//!
//! Aquí se comprueba cada catálogo por dentro. Que los retos citen cosas que existen se comprueba en
//! [`super::referencias`].

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Problemas;
use super::cuaderno;
use super::distrito::parada_de;
use super::escribano::{self, ErroresFuente};
use super::fuente::*;
use super::glosario::{self, GlosarioFuente};
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;

/// Los catálogos, con su texto tal cual (para buscar comentarios `# lint: permitir`).
#[derive(Debug, Default)]
pub struct Catalogos {
    pub conceptos: Leido<ConceptosFuente>,
    pub malentendidos: Leido<MalentendidosFuente>,
    pub libro: Leido<LibroFuente>,
    pub errores: Leido<ErroresFuente>,
    pub glosario: Leido<GlosarioFuente>,
}

/// Un archivo leído: de dónde sale, su texto y lo que significa.
#[derive(Debug, Default)]
pub struct Leido<T> {
    pub ruta: String,
    pub texto: String,
    pub fuente: T,
}

impl Catalogos {
    pub fn concepto(&self, id: &str) -> Option<&ConceptoFuente> {
        self.conceptos.fuente.concepto.iter().find(|c| c.id == id)
    }

    pub fn malentendido(&self, id: &str) -> Option<&MalentendidoFuente> {
        self.malentendidos
            .fuente
            .malentendido
            .iter()
            .find(|m| m.id == id)
    }

    pub fn seccion(&self, id: &str) -> Option<&SeccionFuente> {
        self.libro.fuente.seccion.iter().find(|s| s.id == id)
    }
}

/// Las llaves del llavero, en `contenido/conceptos.toml`. Plan maestro 6.6.5.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Conceptos de Revientacajas")]
pub struct ConceptosFuente {
    #[serde(default)]
    pub concepto: Vec<ConceptoFuente>,
}

/// Una llave: un concepto del temario.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConceptoFuente {
    /// `C` + capítulo del temario + número: `C05.4`.
    #[schemars(regex(pattern = PATRON_CONCEPTO))]
    pub id: String,
    /// El texto del temario, en Markdown en línea, hasta 80 caracteres.
    #[schemars(length(min = 1, max = 80))]
    pub nombre: String,
    /// El distrito que lo enseña: `05-el-puerto`.
    #[schemars(regex(pattern = PATRON_DISTRITO))]
    pub distrito: String,
    /// La sección del Libro: `4.1`.
    #[schemars(regex(pattern = PATRON_LIBRO))]
    pub libro: String,
    /// El nombre de la llave, hasta 28 caracteres: «Entregar la llave».
    #[schemars(length(min = 1, max = 28))]
    pub llave: String,
    /// Los términos del glosario que lo explican.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_SLUG)))]
    pub glosario: Vec<String>,
    /// Lo que hay que saber antes: `["C05.3"]`.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_CONCEPTO)))]
    pub prerrequisitos: Vec<String>,
    /// El guion canónico: la lámina que se enseña cuando un reto no trae la suya.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_GUION))]
    pub guion: Option<String>,
}

/// Las ideas equivocadas documentadas, en `contenido/malentendidos.toml`. Plan maestro 6.6.5.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Malentendidos de Revientacajas")]
pub struct MalentendidosFuente {
    #[serde(default)]
    pub malentendido: Vec<MalentendidoFuente>,
}

/// Una idea equivocada. Cada opción incorrecta de un reto apunta a una.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MalentendidoFuente {
    /// En minúsculas y con guiones: `mover-borra-datos`.
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub id: String,
    /// La llave a la que afecta.
    #[schemars(regex(pattern = PATRON_CONCEPTO))]
    pub concepto: String,
    /// Para quien hace retos. Empieza por «Cree que» o «Supone que», hasta 140 caracteres.
    #[schemars(length(min = 1, max = 140))]
    pub descripcion: String,
    /// La frase del Cuaderno, que lee quien juega, hasta 140 caracteres.
    #[schemars(length(min = 1, max = 140))]
    pub cuaderno: String,
    /// Dos retos parecidos con resultados distintos, para compararlos si la idea se repite.
    #[serde(default)]
    #[schemars(length(max = 2), inner(regex(pattern = PATRON_RETO)))]
    pub contraste: Vec<String>,
}

/// Las secciones del Libro, en `contenido/libro.toml`: sus direcciones se escriben en un solo sitio.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "El Libro de Rust en Revientacajas")]
pub struct LibroFuente {
    #[serde(default)]
    pub seccion: Vec<SeccionFuente>,
}

/// Una sección de «El lenguaje de programación Rust».
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeccionFuente {
    /// `4.1`, o `4` para un capítulo entero.
    #[schemars(regex(pattern = PATRON_LIBRO))]
    pub id: String,
    /// El título en español.
    #[schemars(length(min = 1))]
    pub titulo: String,
    /// La página de la traducción al español.
    #[schemars(regex(pattern = r"^https://book\.rustlang-es\.org/"))]
    pub es: String,
    /// La página del original en inglés.
    #[schemars(regex(pattern = r"^https://doc\.rust-lang\.org/"))]
    pub en: String,
}

/// Comprueba cada catálogo por dentro.
pub fn validar(catalogos: &Catalogos, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    validar_conceptos(catalogos, terminos, problemas);
    validar_malentendidos(catalogos, terminos, problemas);
    validar_libro(&catalogos.libro, problemas);
    escribano::validar(&catalogos.errores, terminos, problemas);
    glosario::validar(&catalogos.glosario, terminos, problemas);
    cuaderno::avisar_de_los_que_faltan(catalogos, problemas);
}

fn validar_conceptos(
    catalogos: &Catalogos,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let Leido {
        ruta,
        texto,
        fuente,
    } = &catalogos.conceptos;
    let mut ids = BTreeSet::new();
    for c in &fuente.concepto {
        let campo = format!("[[concepto]] {}", c.id);
        if !coincide(PATRON_CONCEPTO, &c.id) {
            problemas.error(ruta, &campo, "formato de `id`: C05.4");
        }
        if !ids.insert(&c.id) {
            problemas.error(ruta, &campo, "está repetido");
        }
        textos::en_linea(&c.nombre, 80, ruta, &format!("{campo}.nombre"), problemas);
        textos::corto(&c.llave, 28, ruta, &format!("{campo}.llave"), problemas);
        for visible in [&c.nombre, &c.llave] {
            textos::revisar_terminos(visible, texto, terminos, ruta, &campo, problemas);
        }
        if !coincide(PATRON_DISTRITO, &c.distrito) || parada_de(&c.distrito).is_none() {
            problemas.error(
                ruta,
                &campo,
                format!("«{}» no es un distrito: formato 05-el-puerto", c.distrito),
            );
        }
        for previo in &c.prerrequisitos {
            if catalogos.concepto(previo).is_none() {
                problemas.error(ruta, &campo, format!("el prerrequisito {previo} no existe"));
            }
        }
    }
    let enlaces = |id: &str| -> Vec<String> {
        catalogos
            .concepto(id)
            .map(|c| c.prerrequisitos.clone())
            .unwrap_or_default()
    };
    if let Some(ciclo) = buscar_ciclo(fuente.concepto.iter().map(|c| c.id.as_str()), enlaces) {
        problemas.error(
            ruta,
            "prerrequisitos",
            format!("se piden en círculo: {}", ciclo.join(" → ")),
        );
    }
    // Uno solo para todos: con 148 conceptos, un aviso por cada uno taparía los demás.
    let sin_guion: Vec<&str> = fuente
        .concepto
        .iter()
        .filter(|c| c.guion.is_none())
        .map(|c| c.id.as_str())
        .collect();
    if !sin_guion.is_empty() {
        problemas.aviso(
            ruta,
            "guion",
            format!(
                "hay {} de {} conceptos sin guion canónico: {}",
                sin_guion.len(),
                fuente.concepto.len(),
                sin_guion.join(", ")
            ),
        );
    }
}

fn validar_malentendidos(
    catalogos: &Catalogos,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let Leido {
        ruta,
        texto,
        fuente,
    } = &catalogos.malentendidos;
    let mut ids = BTreeSet::new();
    for m in &fuente.malentendido {
        let campo = format!("[[malentendido]] {}", m.id);
        if !coincide(PATRON_SLUG, &m.id) {
            problemas.error(ruta, &campo, "`id` en minúsculas y con guiones, sin tildes");
        }
        if !ids.insert(&m.id) {
            problemas.error(ruta, &campo, "está repetido");
        }
        if catalogos.concepto(&m.concepto).is_none() {
            problemas.error(
                ruta,
                &campo,
                format!("el concepto {} no está en conceptos.toml", m.concepto),
            );
        }
        let descripcion = format!("{campo}.descripcion");
        textos::en_linea(&m.descripcion, 140, ruta, &descripcion, problemas);
        if !["Cree que ", "Supone que "]
            .iter()
            .any(|inicio| m.descripcion.starts_with(inicio))
        {
            problemas.error(
                ruta,
                &descripcion,
                "empieza por «Cree que» o «Supone que»: describe la idea, no a la persona",
            );
        }
        textos::en_linea(
            &m.cuaderno,
            140,
            ruta,
            &format!("{campo}.cuaderno"),
            problemas,
        );
        for visible in [&m.descripcion, &m.cuaderno] {
            textos::revisar_terminos(visible, texto, terminos, ruta, &campo, problemas);
        }
        if !matches!(m.contraste.len(), 0 | 2) {
            problemas.error(
                ruta,
                &campo,
                "`contraste` lleva dos retos, para compararlos",
            );
        }
    }
}

fn validar_libro(libro: &Leido<LibroFuente>, problemas: &mut Problemas) {
    let mut ids = BTreeSet::new();
    for s in &libro.fuente.seccion {
        let campo = format!("[[seccion]] {}", s.id);
        if !coincide(PATRON_LIBRO, &s.id) {
            problemas.error(&libro.ruta, &campo, "formato de `id`: 4.1");
        }
        if !ids.insert(&s.id) {
            problemas.error(&libro.ruta, &campo, "está repetida");
        }
        textos::corto(&s.titulo, 80, &libro.ruta, &campo, problemas);
        for (direccion, inicio) in [
            (&s.es, "https://book.rustlang-es.org/"),
            (&s.en, "https://doc.rust-lang.org/"),
        ] {
            if !direccion.starts_with(inicio) {
                problemas.error(
                    &libro.ruta,
                    &campo,
                    format!("«{direccion}» tiene que empezar por {inicio}"),
                );
            }
        }
    }
}

/// Busca un círculo siguiendo los enlaces de cada elemento: `["a", "b", "a"]`. Lo usan los
/// prerrequisitos y el orden de los distritos.
pub(super) fn buscar_ciclo<'a>(
    todos: impl Iterator<Item = &'a str>,
    enlaces: impl Fn(&str) -> Vec<String>,
) -> Option<Vec<String>> {
    fn seguir(
        id: &str,
        enlaces: &dyn Fn(&str) -> Vec<String>,
        camino: &mut Vec<String>,
        limpios: &mut BTreeSet<String>,
    ) -> Option<Vec<String>> {
        if limpios.contains(id) {
            return None;
        }
        if let Some(inicio) = camino.iter().position(|c| c == id) {
            let mut ciclo = camino[inicio..].to_vec();
            ciclo.push(id.to_string());
            return Some(ciclo);
        }
        camino.push(id.to_string());
        for siguiente in enlaces(id) {
            if let Some(ciclo) = seguir(&siguiente, enlaces, camino, limpios) {
                return Some(ciclo);
            }
        }
        camino.pop();
        limpios.insert(id.to_string());
        None
    }

    let mut limpios = BTreeSet::new();
    let mut todos = todos;
    todos.find_map(|id| seguir(id, &enlaces, &mut Vec::new(), &mut limpios))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ciclo(enlaces: &[(&str, &[&str])]) -> Option<Vec<String>> {
        buscar_ciclo(enlaces.iter().map(|(id, _)| *id), |id| {
            enlaces
                .iter()
                .find(|(otro, _)| *otro == id)
                .map(|(_, tras)| tras.iter().map(|t| t.to_string()).collect())
                .unwrap_or_default()
        })
    }

    #[test]
    fn encuentra_los_circulos() {
        // Dos caminos al mismo sitio no son un círculo.
        let rombo: [(&str, &[&str]); 4] =
            [("a", &[]), ("b", &["a"]), ("c", &["a"]), ("d", &["b", "c"])];
        assert_eq!(ciclo(&rombo), None);
        let circulo: [(&str, &[&str]); 3] = [("a", &["b"]), ("b", &["c"]), ("c", &["b"])];
        assert_eq!(ciclo(&circulo).unwrap(), ["b", "c", "b"]);
        assert_eq!(ciclo(&[("a", &["a"])]).unwrap(), ["a", "a"]);
    }
}
