//! `cargo xtask esquema`: el esquema JSON del contenido, generado con `schemars` desde los tipos
//! fuente, para que VS Code (extensión Even Better TOML, que usa Taplo) autocomplete los campos y
//! marque los que están mal escritos mientras se escribe un reto (6.6.9).
//!
//! `schemars` no sabe que `tipo = "hueco"` exige la tabla `[hueco]` y ninguna otra: para él son
//! quince campos opcionales. Por eso, después de generarlo, se añade un `allOf` con una cláusula
//! `if`/`then` por tipo. Se usa el borrador 7 de JSON Schema, que es el que mejor conoce Taplo.
//!
//! **Rust que se ve aquí:** `generar::<RetoFuente>()`. La función no recibe nada, así que el tipo
//! hay que decírselo entre `::<` y `>` (parada 12).

use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::{Map, Value, json};

use super::catalogos::{ConceptosFuente, LibroFuente, MalentendidosFuente};
use super::coleccion::{CosmeticosFuente, LogrosFuente, RenombresFuente};
use super::distrito::DistritoFuente;
use super::escribano::ErroresFuente;
use super::fuente::{RetoFuente, TipoReto};
use super::glosario::GlosarioFuente;

/// El esquema de un reto, ya con las cláusulas por tipo.
pub fn esquema_reto() -> Value {
    let mut esquema = generar::<RetoFuente>();
    let objeto = esquema.as_object_mut().expect("el esquema es un objeto");
    let clausulas: Vec<Value> = TipoReto::TODOS.iter().map(|t| clausula(*t)).collect();
    objeto.insert("allOf".into(), Value::Array(clausulas));
    objeto.insert(
        "description".into(),
        json!(
            "Un reto de Revientacajas (plan maestro 6.6). Lo genera `cargo xtask esquema` desde \
             xtask/src/contenido/fuente.rs: no se edita a mano."
        ),
    );
    esquema
}

/// Todos los esquemas, con el nombre de su archivo en `contenido/esquema/`.
pub fn todos() -> [(&'static str, Value); 10] {
    [
        ("reto.schema.json", esquema_reto()),
        ("distrito.schema.json", generar::<DistritoFuente>()),
        ("conceptos.schema.json", generar::<ConceptosFuente>()),
        (
            "malentendidos.schema.json",
            generar::<MalentendidosFuente>(),
        ),
        ("libro.schema.json", generar::<LibroFuente>()),
        ("errores-rustc.schema.json", generar::<ErroresFuente>()),
        ("glosario.schema.json", generar::<GlosarioFuente>()),
        ("logros.schema.json", generar::<LogrosFuente>()),
        ("cosmeticos.schema.json", generar::<CosmeticosFuente>()),
        ("renombres.schema.json", generar::<RenombresFuente>()),
    ]
}

/// El texto de un esquema tal como se guarda.
pub fn como_texto(esquema: &Value) -> Result<String, String> {
    Ok(serde_json::to_string_pretty(esquema).map_err(|e| e.to_string())? + "\n")
}

fn generar<T: JsonSchema>() -> Value {
    let generador = SchemaSettings::draft07().into_generator();
    let mut valor = generador.into_root_schema_for::<T>().to_value();
    quitar_null(&mut valor);
    valor
}

/// `tipo = "X"` → falta la tabla `[X]`, sobran las de los demás tipos y, según el tipo, se exige
/// o se prohíbe `codigo`, `[verificacion]` y `[porque]`.
fn clausula(tipo: TipoReto) -> Value {
    let mut requeridos = vec![json!(tipo.nombre())];
    let mut prohibidos = Map::new();
    for otro in TipoReto::TODOS.iter().filter(|o| **o != tipo) {
        prohibidos.insert(otro.nombre().into(), Value::Bool(false));
    }
    match tipo.pide_codigo() {
        Some(true) => requeridos.push(json!("codigo")),
        Some(false) => {
            prohibidos.insert("codigo".into(), Value::Bool(false));
        }
        None => {}
    }
    match tipo.pide_verificacion() {
        Some(true) => requeridos.push(json!("verificacion")),
        Some(false) => {
            prohibidos.insert("verificacion".into(), Value::Bool(false));
        }
        None => {}
    }
    if tipo.es_de_elegir() {
        requeridos.push(json!("porque"));
    } else if tipo != TipoReto::PredecirSalida {
        prohibidos.insert("porque".into(), Value::Bool(false));
    }
    json!({
        "if": { "properties": { "tipo": { "const": tipo.nombre() } }, "required": ["tipo"] },
        "then": { "required": requeridos, "properties": prohibidos }
    })
}

/// En TOML no existe `null`: un campo opcional simplemente no se escribe. `schemars` marca los
/// `Option<T>` como «T o null»; se deja solo «T» para que el autocompletado no proponga `null`.
fn quitar_null(valor: &mut Value) {
    match valor {
        Value::Object(objeto) => {
            if let Some(Value::Array(tipos)) = objeto.get("type")
                && tipos.len() == 2
                && tipos.contains(&json!("null"))
            {
                let otro = tipos.iter().find(|t| **t != json!("null")).cloned();
                if let Some(otro) = otro {
                    objeto.insert("type".into(), otro);
                }
            }
            if let Some(Value::Array(variantes)) = objeto.get("anyOf")
                && variantes.len() == 2
                && variantes.contains(&json!({ "type": "null" }))
            {
                let otra = variantes
                    .iter()
                    .find(|v| **v != json!({ "type": "null" }))
                    .cloned();
                if let Some(Value::Object(otra)) = otra {
                    objeto.remove("anyOf");
                    for (clave, v) in otra {
                        objeto.entry(clave).or_insert(v);
                    }
                }
            }
            for v in objeto.values_mut() {
                quitar_null(v);
            }
        }
        Value::Array(lista) => lista.iter_mut().for_each(quitar_null),
        _ => {}
    }
}

/// Escribe todos los esquemas en `carpeta`.
pub fn escribir(carpeta: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(carpeta)
        .map_err(|e| format!("no se pudo crear {}: {e}", carpeta.display()))?;
    let mut escritos = Vec::new();
    for (nombre, esquema) in todos() {
        let ruta = carpeta.join(nombre);
        std::fs::write(&ruta, como_texto(&esquema)?)
            .map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
        escritos.push(ruta);
    }
    Ok(escritos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn hay_una_clausula_por_tipo_y_rechaza_campos_desconocidos() {
        let esquema = esquema_reto();
        assert_eq!(
            esquema["allOf"].as_array().unwrap().len(),
            TipoReto::TODOS.len()
        );
        assert_eq!(esquema["additionalProperties"], json!(false));
        let hueco = esquema["allOf"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["if"]["properties"]["tipo"]["const"] == "hueco")
            .unwrap();
        let requeridos = hueco["then"]["required"].as_array().unwrap();
        assert!(requeridos.contains(&json!("hueco")));
        assert_eq!(hueco["then"]["properties"]["compila"], json!(false));
    }

    #[test]
    fn sin_null_en_los_campos_opcionales() {
        for (nombre, esquema) in todos() {
            assert!(!esquema.to_string().contains("\"null\""), "{nombre}");
        }
    }
}
