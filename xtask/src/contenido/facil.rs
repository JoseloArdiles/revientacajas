//! `distritos/<distrito>.facil.<huella>.json`: los textos de «Lectura fácil» (plan 4.15.6).
//!
//! Se escriben al lado de los que sustituyen, en cada reto (`enunciado_facil` y `explicacion_facil`) y en cada plan
//! (`:::facil`), pero viajan aparte: solo los descarga quien tiene puesto ese ajuste. Los de la caja blindada van con los
//! de su distrito. El núcleo no los usa: la interfaz los pone en el sitio de los normales.

use std::collections::BTreeMap;

use nucleo::contenido::VERSION_CONTENIDO;
use serde::Serialize;

use super::leer::RetoLeido;
use super::plan::{FacilLeido, PlanLeido};

/// El archivo, tal como lo lee la interfaz.
#[derive(Debug, Serialize)]
pub struct Faciles<'a> {
    version: u32,
    /// Por el `id` del reto.
    retos: BTreeMap<&'a str, DelReto<'a>>,
    /// Los del plan del Jefe, por su página, desde 0.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    plan: BTreeMap<usize, Vec<DelPlan<'a>>>,
}

#[derive(Debug, Serialize)]
struct DelReto<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    enunciado: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    explicacion: Option<&'a str>,
}

#[derive(Debug, Serialize)]
struct DelPlan<'a> {
    /// Cuántos bloques de la página tiene delante.
    puesto: usize,
    texto: &'a str,
}

/// Lo que va en el archivo, si hay algo.
pub fn compilar<'a>(
    retos: impl Iterator<Item = &'a RetoLeido>,
    plan: Option<&'a PlanLeido>,
) -> Option<Faciles<'a>> {
    let de_un_reto = |r: &'a RetoLeido| {
        let enunciado = r.fuente.enunciado_facil.as_deref().map(str::trim);
        let explicacion = r.fuente.explicacion_facil.as_deref().map(str::trim);
        let suyo = DelReto {
            enunciado,
            explicacion,
        };
        (enunciado.or(explicacion).is_some()).then_some((r.fuente.id.as_str(), suyo))
    };
    let de_una_pagina = |suyos: &'a [FacilLeido]| -> Vec<DelPlan<'a>> {
        let faciles = suyos.iter();
        faciles
            .map(|f| DelPlan {
                puesto: f.puesto,
                texto: &f.texto,
            })
            .collect()
    };
    let paginas = plan.iter().flat_map(|p| p.pantallas.iter().enumerate());
    let faciles = Faciles {
        version: VERSION_CONTENIDO,
        retos: retos.filter_map(de_un_reto).collect(),
        plan: paginas
            .filter(|(_, p)| !p.faciles.is_empty())
            .map(|(numero, p)| (numero, de_una_pagina(&p.faciles)))
            .collect(),
    };
    (!faciles.retos.is_empty() || !faciles.plan.is_empty()).then_some(faciles)
}
