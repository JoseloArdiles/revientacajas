//! Plantillas paramétricas (plan 6.6.9): un reto con `{{huecos}}` del que salen varios parecidos, pero no
//! iguales. Hacen falta para el repaso, que vuelve a la misma idea sin repetir la pregunta.
//!
//! ```toml
//! id = "PL11.1"
//! codigo = 'fn main() { println!("{}", "{{palabra}}".len()); }'
//! salida_de = "ejecucion"
//!
//! [parametros]
//! palabra = ["año", "ganzúa", "candado"]
//! ```
//!
//! De aquí salen `PL11.1~1`, `PL11.1~2` y `PL11.1~3`, y desde ese momento cada uno es un reto como los
//! demás: se valida, se verifica con `rustc`, tiene su instantánea y viaja a la web.

use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;
use serde_json::Value;

use super::Problemas;
use super::fuente::{ModoSalida, RetoFuente, TipoReto};

/// Cuántas variantes puede dar una plantilla.
pub const MAXIMO: usize = 24;

/// De dónde sale un reto que nadie ha escrito tal cual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variante {
    /// `PL11.1`.
    pub plantilla: String,
    /// Lo que va en cada hueco: `palabra` → `ganzúa`.
    pub valores: BTreeMap<String, String>,
}

/// Las variantes de una plantilla. Si está mal escrita, lo dice y no da ninguna.
pub fn variantes(
    plantilla: &RetoFuente,
    ruta: &str,
    problemas: &mut Problemas,
) -> Vec<(RetoFuente, Variante)> {
    let antes = problemas.errores();
    let campo = "[parametros]";
    let modo_escribir = plantilla
        .predecir_salida
        .as_ref()
        .is_some_and(|p| p.modo == ModoSalida::Escribir);
    let admitido = match plantilla.tipo {
        TipoReto::PredecirSalida => modo_escribir,
        TipoReto::Hueco | TipoReto::ElegirTipo | TipoReto::Compila => true,
        _ => false,
    };
    if !admitido {
        let mensaje = "una plantilla es de tipo predecir_salida (modo escribir), hueco, elegir_tipo o compila: en los demás, las respuestas equivocadas dependen de los valores";
        problemas.error(ruta, "tipo", mensaje);
    }
    let vacio = BTreeMap::new();
    let parametros = plantilla.parametros.as_ref().unwrap_or(&vacio);
    if parametros.is_empty() {
        let mensaje = "falta: una plantilla lleva al menos un parámetro con sus valores";
        problemas.error(ruta, campo, mensaje);
        return Vec::new();
    }
    let combinaciones = match combinar(parametros, plantilla.combinar) {
        Ok(combinaciones) => combinaciones,
        Err(mensaje) => {
            problemas.error(ruta, campo, mensaje);
            return Vec::new();
        }
    };

    let mut original = match serde_json::to_value(plantilla) {
        Ok(valor) => valor,
        Err(error) => {
            problemas.error(ruta, "", error.to_string());
            return Vec::new();
        }
    };
    // Las variantes ya no son plantillas.
    if let Value::Object(campos) = &mut original {
        campos.remove("parametros");
        campos.remove("combinar");
    }
    let usados = huecos(&original);
    for nombre in parametros.keys().filter(|p| !usados.contains(*p)) {
        problemas.error(ruta, campo, format!("«{nombre}» no se usa en ningún sitio"));
    }
    for hueco in usados.iter().filter(|h| !parametros.contains_key(*h)) {
        let mensaje = format!("falta «{hueco}»: lo pide un `{{{{{hueco}}}}}` de la plantilla");
        problemas.error(ruta, campo, mensaje);
    }

    let mut hechas: Vec<(RetoFuente, Variante)> = Vec::new();
    let mut vistas: Vec<Value> = Vec::new();
    for (n, valores) in combinaciones.into_iter().enumerate() {
        let mut reto = original.clone();
        poner(&mut reto, &valores);
        if let Some(anterior) = vistas.iter().position(|v| *v == reto) {
            let mensaje = format!("las variantes {} y {} son iguales", anterior + 1, n + 1);
            problemas.error(ruta, campo, mensaje);
        }
        vistas.push(reto.clone());
        match serde_json::from_value::<RetoFuente>(reto) {
            Ok(mut fuente) => {
                fuente.id = format!("{}~{}", plantilla.id, n + 1);
                let variante = Variante {
                    plantilla: plantilla.id.clone(),
                    valores,
                };
                hechas.push((fuente, variante));
            }
            Err(error) => problemas.error(ruta, campo, error.to_string()),
        }
    }
    match problemas.errores() > antes {
        true => Vec::new(),
        false => hechas,
    }
}

/// Los valores de cada variante. Las listas van a la par, el primero con el primero, o se combinan
/// todos con todos.
fn combinar(
    parametros: &BTreeMap<String, Vec<String>>,
    todos_con_todos: bool,
) -> Result<Vec<BTreeMap<String, String>>, String> {
    let largos: BTreeSet<usize> = parametros.values().map(Vec::len).collect();
    let cuantas = match todos_con_todos {
        true => parametros
            .values()
            .fold(1usize, |n, l| n.saturating_mul(l.len())),
        false if largos.len() > 1 => {
            return Err(
                "las listas tienen que medir lo mismo: cada variante coge un valor de cada una. Para mezclarlos todos con todos, `combinar = true`"
                    .into(),
            );
        }
        false => largos.first().copied().unwrap_or(0),
    };
    if !(2..=MAXIMO).contains(&cuantas) {
        return Err(format!(
            "salen {cuantas} variantes, y tienen que ser de 2 a {MAXIMO}"
        ));
    }
    let mut combinaciones = vec![BTreeMap::new(); cuantas];
    // Cuántas variantes seguidas repiten el mismo valor.
    let mut seguidas = cuantas;
    for (nombre, valores) in parametros {
        seguidas = match todos_con_todos {
            true => seguidas / valores.len(),
            false => 1,
        };
        for (n, combinacion) in combinaciones.iter_mut().enumerate() {
            let valor = &valores[(n / seguidas) % valores.len()];
            combinacion.insert(nombre.clone(), valor.clone());
        }
    }
    Ok(combinaciones)
}

/// Los `{{nombres}}` de todos los textos.
fn huecos(valor: &Value) -> BTreeSet<String> {
    let patron = Regex::new(r"\{\{([a-z][a-z0-9_]*)\}\}").expect("patrón válido");
    let mut todos = BTreeSet::new();
    recorrer(valor, &mut |texto| {
        todos.extend(patron.captures_iter(texto).map(|c| c[1].to_string()));
    });
    todos
}

fn recorrer(valor: &Value, ver: &mut impl FnMut(&str)) {
    match valor {
        Value::String(texto) => ver(texto),
        Value::Array(lista) => lista.iter().for_each(|v| recorrer(v, ver)),
        Value::Object(campos) => campos.values().for_each(|v| recorrer(v, ver)),
        _ => {}
    }
}

fn poner(valor: &mut Value, valores: &BTreeMap<String, String>) {
    match valor {
        Value::String(texto) => {
            for (nombre, puesto) in valores {
                *texto = texto.replace(&format!("{{{{{nombre}}}}}"), puesto);
            }
        }
        Value::Array(lista) => lista.iter_mut().for_each(|v| poner(v, valores)),
        Value::Object(campos) => campos.values_mut().for_each(|v| poner(v, valores)),
        _ => {}
    }
}

/// Las listas que citan `PL11.1` se refieren a todas sus variantes.
pub fn desplegar(ids: &mut Vec<String>, de_plantilla: &BTreeMap<String, Vec<String>>) {
    *ids = std::mem::take(ids)
        .into_iter()
        .flat_map(|id| de_plantilla.get(&id).cloned().unwrap_or(vec![id]))
        .collect();
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn parametros(listas: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        let listas = listas.iter();
        listas
            .map(|(n, l)| (n.to_string(), l.iter().map(|v| v.to_string()).collect()))
            .collect()
    }

    #[test]
    fn a_la_par_o_todos_con_todos() {
        let dos = parametros(&[("a", &["1", "2"]), ("b", &["x", "y"])]);
        let valores = |combinaciones: Vec<BTreeMap<String, String>>| -> Vec<String> {
            let combinaciones = combinaciones.iter();
            combinaciones
                .map(|c| c.values().cloned().collect::<Vec<_>>().join(""))
                .collect()
        };
        assert_eq!(valores(combinar(&dos, false).unwrap()), ["1x", "2y"]);
        assert_eq!(
            valores(combinar(&dos, true).unwrap()),
            ["1x", "1y", "2x", "2y"]
        );
        let distintas = parametros(&[("a", &["1", "2"]), ("b", &["x", "y", "z"])]);
        assert!(combinar(&distintas, false).is_err());
        assert_eq!(combinar(&distintas, true).unwrap().len(), 6);
        // Una sola no es una plantilla, y más de 24 no las revisa nadie.
        assert!(combinar(&parametros(&[("a", &["1"])]), false).is_err());
        let cinco: &[&str] = &["1", "2", "3", "4", "5"];
        assert!(combinar(&parametros(&[("a", cinco), ("b", cinco)]), true).is_err());
        assert!(combinar(&parametros(&[("a", &[]), ("b", cinco)]), true).is_err());
    }

    #[test]
    fn una_plantilla_citada_son_todas_sus_variantes() {
        let mut ids = vec!["R05.1".to_string(), "PL05.1".into(), "PL05.2~1".into()];
        let de = BTreeMap::from([(
            "PL05.1".to_string(),
            vec!["PL05.1~1".to_string(), "PL05.1~2".into()],
        )]);
        desplegar(&mut ids, &de);
        assert_eq!(ids, ["R05.1", "PL05.1~1", "PL05.1~2", "PL05.2~1"]);
    }
}
