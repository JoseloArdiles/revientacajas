//! Fase 13 (6.6.9 y 6.8.2): el JSON que viaja a la web, en `app/static/contenido/`.
//!
//! Un `indice.json` y un archivo por distrito con un *hash* en el nombre (así el navegador no usa
//! una copia vieja). Lo genera `cargo xtask contenido` y no se versiona.
//!
//! En S5 cada reto viaja con la forma de la fuente (sin campos vacíos) y con sus resultados
//! precalculados, sacados de las instantáneas de `--verificar`: lo que dijo `rustc` de cada
//! aceptada, incorrecta, orden o combinación. El tipo compilado `Reto` del núcleo, con los
//! marcadores resueltos en posiciones y las fichas traducidas, es la tarea NR02.

use std::path::Path;

use serde_json::{Value, json};

use super::fuente::Estado;
use super::instantaneas;
use super::leer::Contenido;

/// Lo escrito: (ruta, bytes) por archivo.
pub fn generar(
    contenido: &Contenido,
    instantaneas: &Path,
    destino: &Path,
) -> Result<Vec<(String, usize)>, String> {
    let carpeta = destino.join("distritos");
    if carpeta.is_dir() {
        // Se borran los JSON de antes: llevan otro hash en el nombre y no se usarían más.
        for entrada in std::fs::read_dir(&carpeta)
            .map_err(|e| e.to_string())?
            .flatten()
        {
            if entrada.path().extension().is_some_and(|e| e == "json") {
                let _ = std::fs::remove_file(entrada.path());
            }
        }
    }
    std::fs::create_dir_all(&carpeta)
        .map_err(|e| format!("no se pudo crear {}: {e}", carpeta.display()))?;

    let mut escritos = Vec::new();
    let mut indice = Vec::new();
    for distrito in &contenido.distritos {
        let mut retos = Vec::new();
        for reto in &distrito.retos {
            if reto.fuente.estado == Estado::Retirado {
                continue;
            }
            let mut valor = serde_json::to_value(&reto.fuente).map_err(|e| e.to_string())?;
            limpiar(&mut valor);
            if let Some(guardada) =
                instantaneas::leer(&instantaneas.join(&distrito.carpeta), &reto.fuente.id)
            {
                valor["precalculado"] = precalculado(&guardada);
            }
            retos.push(valor);
        }
        let cuerpo = json!({
            "distrito": {
                "id": distrito.fuente.id,
                "parada": distrito.fuente.parada,
                "nombre": distrito.fuente.nombre,
            },
            "retos": retos,
        });
        let texto = serde_json::to_string(&cuerpo).map_err(|e| e.to_string())?;
        let nombre = format!("{}.{}.json", distrito.carpeta, huella(&texto));
        std::fs::write(carpeta.join(&nombre), &texto).map_err(|e| e.to_string())?;
        escritos.push((format!("distritos/{nombre}"), texto.len()));
        indice.push(json!({
            "id": distrito.fuente.id,
            "parada": distrito.fuente.parada,
            "nombre": distrito.fuente.nombre,
            "archivo": format!("distritos/{nombre}"),
            "retos": cuerpo["retos"].as_array().map(Vec::len).unwrap_or(0),
        }));
    }
    let texto = serde_json::to_string(&json!({ "version": 1, "distritos": indice }))
        .map_err(|e| e.to_string())?;
    std::fs::write(destino.join("indice.json"), &texto).map_err(|e| e.to_string())?;
    escritos.insert(0, ("indice.json".into(), texto.len()));
    Ok(escritos)
}

/// La tabla que consulta el núcleo en la web: qué dijo `rustc` de cada programa del reto.
fn precalculado(guardada: &instantaneas::Instantanea) -> Value {
    Value::Array(
        guardada
            .trabajos
            .iter()
            .map(|t| {
                let errores: Vec<Value> = t
                    .diagnosticos
                    .iter()
                    .filter(|d| d.es_error())
                    .map(|d| json!({ "codigo": d.codigo_o_sintaxis(), "linea": d.linea }))
                    .collect();
                let mut fila = json!({ "nombre": t.nombre, "compila": t.compila });
                if !errores.is_empty() {
                    fila["errores"] = Value::Array(errores);
                }
                if let Some(salida) = &t.salida {
                    fila["salida"] = json!(salida);
                }
                if let Some(fin) = &t.fin {
                    fila["fin"] = serde_json::to_value(fin).unwrap_or(Value::Null);
                }
                fila
            })
            .collect(),
    )
}

/// Quita lo vacío (`null`, `[]`, `{}`): cada byte cuenta en el presupuesto de 40 KB por distrito.
fn limpiar(valor: &mut Value) {
    match valor {
        Value::Object(objeto) => {
            objeto.values_mut().for_each(limpiar);
            objeto.retain(|_, v| {
                !(v.is_null()
                    || v.as_array().is_some_and(Vec::is_empty)
                    || v.as_object().is_some_and(|o| o.is_empty()))
            });
        }
        Value::Array(lista) => lista.iter_mut().for_each(limpiar),
        _ => {}
    }
}

/// FNV-1a de 64 bits, en 6 cifras hexadecimales: basta para que cambie el nombre del archivo
/// cuando cambia su contenido.
fn huella(texto: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in texto.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:06x}", h & 0xff_ffff)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn limpia_lo_vacio() {
        let mut v = json!({ "a": null, "b": [], "c": { "d": [] }, "e": 1 });
        limpiar(&mut v);
        assert_eq!(v, json!({ "e": 1 }));
    }

    #[test]
    fn la_huella_cambia_con_el_contenido() {
        assert_ne!(huella("a"), huella("b"));
        assert_eq!(huella("a").len(), 6);
    }
}
