//! El glosario (plan 6.6.5): los términos que abren las etiquetas de equipaje.
//!
//! En los textos del juego se citan como `[[mover]]`, o `[[mover|entregar la llave]]` si en esa frase
//! hace falta decirlo de otra manera. Aquí se comprueba el catálogo y que lo que se cita está. Lo que solo se lee
//! en el Cuaderno (el ejemplo, lo que la metáfora no dice y la lámina) viaja aparte: ver [`super::cuaderno`].

use std::collections::BTreeSet;
use std::sync::LazyLock;

use nucleo::Parada;
use nucleo::contenido::Termino;
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Problemas;
use super::catalogos::Leido;
use super::distrito::parada_de;
use super::fuente::*;
use super::leer::{Contenido, Distrito};
use super::textos::{self, TerminoProhibido};
use super::validar::{coincide, textos_visibles};
use super::{cuaderno, escena, laminas, plan};

/// Los términos del glosario, en `contenido/glosario.toml`. Plan maestro 6.6.5.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Glosario de Revientacajas")]
pub struct GlosarioFuente {
    #[serde(default)]
    pub termino: Vec<TerminoFuente>,
}

/// Un término: lo que dice su etiqueta de equipaje.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerminoFuente {
    /// Lo que se escribe entre `[[` y `]]`: minúsculas y guiones, sin tildes.
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub id: String,
    /// Como se lee, hasta 32 caracteres: «montículo».
    #[schemars(length(min = 1, max = 32))]
    pub termino: String,
    /// En inglés: «move».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 32))]
    pub original: Option<String>,
    /// Lo que es en Ferrán, hasta 40 caracteres: «entregar la llave».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 40))]
    pub metafora: Option<String>,
    /// Una línea, hasta 120 caracteres, sin la propia palabra que se define.
    #[schemars(length(min = 1, max = 120))]
    pub definicion: String,
    /// La sección del Libro: `4.1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_LIBRO))]
    pub libro: Option<String>,
    /// El distrito donde aparece por primera vez: `05-el-puerto`.
    #[schemars(regex(pattern = PATRON_DISTRITO))]
    pub distrito: String,
    /// Para el Cuaderno: de 1 a 4 líneas de código que compilan. Las que empiezan por `# ` no se enseñan.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(length(min = 1))]
    pub ejemplo: String,
    /// «Lo que la metáfora no dice», hasta 160 caracteres. Hace falta si hay `metafora`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 160))]
    pub no_dice: Option<String>,
    /// La lámina que lo dibuja: `G05-mover-string`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_GUION))]
    pub guion: Option<String>,
}

/// Comprueba el catálogo por dentro.
pub fn validar(
    glosario: &Leido<GlosarioFuente>,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let Leido {
        ruta,
        texto,
        fuente,
    } = glosario;
    let mut ids = BTreeSet::new();
    for t in &fuente.termino {
        let campo = format!("[[termino]] {}", t.id);
        if !coincide(PATRON_SLUG, &t.id) {
            problemas.error(ruta, &campo, "`id` en minúsculas y con guiones, sin tildes");
        }
        if !ids.insert(&t.id) {
            problemas.error(ruta, &campo, "está repetido");
        }
        let cortos = [
            ("termino", Some(&t.termino), 32),
            ("original", t.original.as_ref(), 32),
            ("metafora", t.metafora.as_ref(), 40),
        ];
        for (nombre, valor, maximo) in cortos {
            if let Some(valor) = valor {
                textos::corto(valor, maximo, ruta, &format!("{campo}.{nombre}"), problemas);
                textos::revisar_terminos(valor, texto, terminos, ruta, &campo, problemas);
            }
        }
        let definicion = format!("{campo}.definicion");
        textos::en_linea(&t.definicion, 120, ruta, &definicion, problemas);
        textos::revisar_terminos(&t.definicion, texto, terminos, ruta, &campo, problemas);
        if contiene_la_palabra(&t.definicion, &t.termino) {
            problemas.error(
                ruta,
                &definicion,
                format!(
                    "usa «{}», que es lo que hay que explicar: dilo con otras palabras",
                    t.termino
                ),
            );
        }
        cuaderno::validar_ejemplo(&t.ejemplo, (ruta, texto), terminos, &campo, problemas);
        match &t.no_dice {
            Some(no_dice) => {
                let campo = format!("{campo}.no_dice");
                textos::en_linea(no_dice, 160, ruta, &campo, problemas);
                textos::revisar_terminos(no_dice, texto, terminos, ruta, &campo, problemas);
            }
            None if t.metafora.is_some() => {
                let mensaje =
                    "falta `no_dice`: toda metáfora se queda corta en algo, y hay que decirlo";
                problemas.error(ruta, &campo, mensaje);
            }
            None => {}
        }
        if parada_de(&t.distrito).is_none() || !coincide(PATRON_DISTRITO, &t.distrito) {
            problemas.error(
                ruta,
                &campo,
                format!("«{}» no es un distrito: formato 05-el-puerto", t.distrito),
            );
        }
    }
}

/// ¿Está esa palabra, entera, en el texto?
fn contiene_la_palabra(texto: &str, palabra: &str) -> bool {
    let palabra = palabra.to_lowercase();
    texto
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|trozo| trozo == palabra)
}

/// Los términos que cita un texto: `[[mover]]` y `[[mover|entregar la llave]]` son `mover`. Los corchetes
/// que van dentro de `` `código` `` son del código.
pub fn citados(texto: &str) -> Vec<String> {
    static CODIGO: LazyLock<Regex> = LazyLock::new(|| Regex::new("`[^`]*`").expect("vale"));
    static CITA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[\[([^\]|]*)(?:\|[^\]]*)?\]\]").expect("vale"));
    let sin_codigo = CODIGO.replace_all(texto, "");
    CITA.captures_iter(&sin_codigo)
        .map(|c| c[1].to_string())
        .collect()
}

/// Lo que se cita existe, y no se cita antes de que se explique.
pub fn validar_referencias(contenido: &Contenido, problemas: &mut Problemas) {
    let catalogos = &contenido.catalogos;
    let glosario = &catalogos.glosario;
    for t in &glosario.fuente.termino {
        if let Some(seccion) = &t.libro
            && catalogos.seccion(seccion).is_none()
        {
            problemas.error(
                &glosario.ruta,
                format!("[[termino]] {}", t.id),
                format!("la sección {seccion} del Libro no está en libro.toml"),
            );
        }
        if let Some(guion) = &t.guion
            && contenido.guion(guion).is_none()
        {
            let campo = format!("[[termino]] {}.guion", t.id);
            problemas.error(&glosario.ruta, campo, format!("el guion {guion} no existe"));
        }
    }
    for c in &catalogos.conceptos.fuente.concepto {
        for id in &c.glosario {
            let campo = format!("[[concepto]] {}.glosario", c.id);
            comprobar(
                contenido,
                id,
                None,
                &catalogos.conceptos.ruta,
                &campo,
                problemas,
            );
        }
    }
    for m in &catalogos.malentendidos.fuente.malentendido {
        for id in citados(&m.cuaderno) {
            let campo = format!("[[malentendido]] {}.cuaderno", m.id);
            let ruta = &catalogos.malentendidos.ruta;
            comprobar(contenido, &id, None, ruta, &campo, problemas);
        }
    }
    for distrito in &contenido.distritos {
        for (ruta, campo, texto) in textos_del_distrito(distrito) {
            for id in citados(texto) {
                let parada = Some(distrito.fuente.parada);
                comprobar(contenido, &id, parada, ruta, &campo, problemas);
            }
        }
    }
}

/// Todo lo que se lee en un distrito: la ruta del archivo, el campo y el texto.
fn textos_del_distrito(distrito: &Distrito) -> Vec<(&str, String, &str)> {
    let mut lista = Vec::new();
    for reto in &distrito.retos {
        let suyos = textos_visibles(&reto.fuente).into_iter();
        lista.extend(suyos.map(|(campo, texto)| (reto.ruta.as_str(), campo, texto)));
    }
    for guion in &distrito.guiones {
        let suyos = laminas::textos_del_guion(&guion.lamina).into_iter();
        lista.extend(suyos.map(|(campo, texto)| (guion.ruta.as_str(), campo, texto)));
    }
    if let Some(leido) = &distrito.plan {
        let suyos = plan::textos_visibles(leido).into_iter();
        lista.extend(suyos.map(|(campo, texto)| (leido.ruta.as_str(), campo, texto)));
    }
    for leida in &distrito.escenas {
        let suyos = escena::textos_visibles(leida).into_iter();
        lista.extend(suyos.map(|(campo, texto)| (leida.ruta.as_str(), campo, texto)));
    }
    lista
}

fn comprobar(
    contenido: &Contenido,
    id: &str,
    parada: Option<Parada>,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    let todos = &contenido.catalogos.glosario.fuente.termino;
    let Some(termino) = todos.iter().find(|t| t.id == id) else {
        problemas.error(
            ruta,
            campo,
            format!("cita «[[{id}]]», que no está en glosario.toml"),
        );
        return;
    };
    if let (Some(aqui), Some(primera)) = (parada, parada_de(&termino.distrito))
        && aqui < primera
    {
        problemas.aviso(
            ruta,
            campo,
            format!(
                "cita «[[{id}]]», que se explica más adelante, en {}",
                termino.distrito
            ),
        );
    }
}

/// Como viaja a la web, por orden alfabético.
pub fn compilar(glosario: &GlosarioFuente) -> Vec<Termino> {
    let mut lista: Vec<Termino> = glosario
        .termino
        .iter()
        .filter_map(|t| {
            Some(Termino {
                id: t.id.clone(),
                termino: t.termino.clone(),
                original: t.original.clone(),
                metafora: t.metafora.clone(),
                definicion: t.definicion.clone(),
                libro: t.libro.clone(),
                parada: parada_de(&t.distrito)?,
            })
        })
        .collect();
    // Los `id` no llevan tildes: por ellos, «ámbito» va con la A.
    lista.sort_by(|a, b| a.id.cmp(&b.id));
    lista
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_citas_de_un_texto() {
        let texto =
            "Se [[mover|entrega la llave]] y ya ([[ownership]]). `[[1, 2], [3, 4]]` es una matriz.";
        assert_eq!(citados(texto), ["mover", "ownership"]);
        assert!(citados("Ni [una] ni [otra](x)").is_empty());
    }

    #[test]
    fn la_definicion_no_usa_la_palabra() {
        assert!(contiene_la_palabra("Mover es entregar", "mover"));
        assert!(!contiene_la_palabra("Se mueve sin remover nada", "mover"));
    }
}
