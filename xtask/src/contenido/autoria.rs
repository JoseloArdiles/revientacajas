//! Lo que ayuda a quien escribe retos (plan 6.8.9): qué identificador toca, qué falta por cubrir, qué
//! falta por traducir y qué hace cada paso de una lámina.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use memoria::Guion;
use memoria::guion::ResultadoDeclarado;

use super::ejecucion::{Encargo, Entorno, Hecho, Programa, compilar_y_ejecutar};
use super::leer::Contenido;
use super::referencias::{capitulo_de, malentendidos_citados};
use super::validar::codigo_canonico;
use super::{Problemas, compilar, verificar};

/// Los números hasta el 50 son de los retos que ya describe el temario (plan 6.6.2).
const PRIMERO_LIBRE: u32 = 51;

/// El siguiente identificador libre de un capítulo: `R05.61`.
pub fn siguiente_id(contenido: &Contenido, capitulo: u32) -> String {
    let inicio = format!("R{capitulo:02}.");
    let numeros = contenido.retos().filter_map(|r| {
        let numero = r.fuente.id.strip_prefix(&inicio)?;
        numero.parse::<u32>().ok()
    });
    let libre = numeros.max().map_or(PRIMERO_LIBRE, |n| n + 1);
    format!("{inicio}{}", libre.max(PRIMERO_LIBRE))
}

/// Cuántos retos y de cuántos tipos necesita cada llave para poder pulirse y repasarse.
const RETOS_POR_LLAVE: usize = 3;
const TIPOS_POR_LLAVE: usize = 2;

/// Lo que falta por cubrir. De los distritos que aún no existen solo dice cuántos son.
pub fn cobertura(contenido: &Contenido) -> String {
    let mut texto = String::new();
    let conceptos = &contenido.catalogos.conceptos.fuente.concepto;
    for distrito in &contenido.distritos {
        let suyos = conceptos.iter().filter(|c| c.distrito == distrito.carpeta);
        let cortos: Vec<String> = suyos
            .filter_map(|c| {
                let retos: Vec<_> = contenido
                    .retos()
                    .filter(|r| r.fuente.conceptos.first() == Some(&c.id))
                    .collect();
                let tipos: BTreeSet<_> = retos.iter().map(|r| r.fuente.tipo).collect();
                let basta = retos.len() >= RETOS_POR_LLAVE && tipos.len() >= TIPOS_POR_LLAVE;
                let cuantos =
                    |n: usize, que: &str| format!("{n} {que}{}", if n == 1 { "" } else { "s" });
                let cuenta = format!(
                    "{} de {}",
                    cuantos(retos.len(), "reto"),
                    cuantos(tipos.len(), "tipo")
                );
                (!basta).then(|| format!("  {}  {} ({cuenta})", c.id, c.nombre))
            })
            .collect();
        let _ = writeln!(texto, "{}", distrito.fuente.nombre);
        if cortos.is_empty() {
            let _ = writeln!(texto, "  Todas sus llaves tienen bastantes retos.");
        } else {
            let _ = writeln!(
                texto,
                "  Llaves con menos de {RETOS_POR_LLAVE} retos o de {TIPOS_POR_LLAVE} tipos:"
            );
            let _ = writeln!(texto, "{}", cortos.join("\n"));
        }
    }
    let sin_distrito: BTreeSet<&str> = conceptos
        .iter()
        .map(|c| c.distrito.as_str())
        .filter(|d| contenido.distritos.iter().all(|x| x.carpeta != *d))
        .collect();
    if !sin_distrito.is_empty() {
        let _ = writeln!(
            texto,
            "\nDistritos por empezar: {} ({}).",
            sin_distrito.len(),
            sin_distrito.into_iter().collect::<Vec<_>>().join(", ")
        );
    }

    let citados: BTreeSet<String> = contenido
        .retos()
        .flat_map(|r| malentendidos_citados(&r.fuente))
        .map(|(_, id)| id)
        .collect();
    let sin_atacar: Vec<&str> = contenido
        .catalogos
        .malentendidos
        .fuente
        .malentendido
        .iter()
        .map(|m| m.id.as_str())
        .filter(|id| !citados.contains(*id))
        .collect();
    lista(
        &mut texto,
        "Malentendidos que ninguna opción ataca",
        &sin_atacar,
    );

    let errores: BTreeSet<&str> = contenido
        .retos()
        .filter_map(|r| r.fuente.verificacion.as_ref())
        .flat_map(|v| &v.errores)
        .map(|e| e.codigo.as_str())
        .collect();
    let sin_ficha: Vec<&str> = errores
        .into_iter()
        .filter(|codigo| contenido.escribano.ficha(codigo).is_none())
        .collect();
    lista(
        &mut texto,
        "Errores de los retos sin ficha del Escribano",
        &sin_ficha,
    );
    texto
}

fn lista(texto: &mut String, titulo: &str, cosas: &[&str]) {
    let cuales = match cosas {
        [] => "ninguno".to_string(),
        _ => cosas.join(", "),
    };
    let _ = writeln!(texto, "\n{titulo}: {cuales}.");
}

/// Lo que `rustc` dice en algún reto y nadie ha traducido, con los retos en los que sale.
pub fn faltan_por_traducir(contenido: &Contenido, instantaneas: &Path) -> String {
    let mut problemas = Problemas::default();
    let mut texto = String::new();
    for reto in contenido.retos() {
        if let Err(error) = compilar::compilar(contenido, reto, instantaneas, &mut problemas) {
            let _ = writeln!(texto, "{}: {error}", reto.ruta);
        }
    }
    let mut donde: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for p in problemas.lista.iter().filter(|p| p.donde == "Escribano") {
        let id = p.archivo.rsplit('/').next().unwrap_or_default();
        let id = id.split('-').next().unwrap_or_default();
        donde.entry(&p.mensaje).or_default().push(id);
    }
    if donde.is_empty() {
        texto.push_str("Está traducido todo lo que dice rustc en las instantáneas.\n");
    }
    for (que, retos) in donde {
        let _ = writeln!(texto, "- {que} ({})", retos.join(", "));
    }
    texto
}

/// La tabla de pasos de una lámina, con lo que dicen su comprobador y `rustc`.
pub fn tabla_del_guion(guion: &Guion, entorno: Option<&Entorno>) -> Result<String, String> {
    let resuelto = memoria::resolver(guion).map_err(|e| e.to_string())?;
    let lineas: Vec<&str> = guion.codigo.lines().collect();
    let mut texto = format!("{} «{}»\n\n", guion.id, guion.titulo);
    for (paso, escrito) in resuelto.pasos.iter().zip(&guion.pasos) {
        let codigo = lineas.get(usize::from(paso.linea).saturating_sub(1));
        let _ = writeln!(
            texto,
            "Paso {} · línea {}: {}",
            paso.numero,
            paso.linea,
            codigo.map_or("", |l| l.trim())
        );
        for op in &escrito.ops {
            let _ = writeln!(texto, "    {}", decir_operacion(op));
        }
        let _ = writeln!(texto, "    «{}»", paso.narracion);
        let _ = writeln!(texto, "    {}", paso.texto_equivalente);
        if let Some(error) = &paso.error {
            let _ = writeln!(texto, "    Aquí para: {}", error.codigo);
        }
        texto.push('\n');
    }
    let declarado = match &guion.resultado {
        ResultadoDeclarado::Compila { .. } => "compila".to_string(),
        ResultadoDeclarado::NoCompila { errores } => {
            decir(errores.iter().map(|e| (e.codigo.as_str(), e.linea.into())))
        }
    };
    let hallado = decir(
        resuelto
            .error
            .iter()
            .map(|e| (e.codigo.as_str(), e.linea.into())),
    );
    let _ = writeln!(texto, "El guion dice: {declarado}.");
    let _ = writeln!(texto, "Según sus pasos: {hallado}.");
    if let Some(entorno) = entorno {
        let hecho = compilar(entorno, guion);
        let _ = writeln!(texto, "Según rustc: {}.", verificar::describir(&hecho));
    }
    Ok(texto)
}

/// `mover (de = "botin", a = "maleta")`.
fn decir_operacion(op: &memoria::Op) -> String {
    let op = serde_json::to_value(op).unwrap_or_default();
    let campos = op.as_object().into_iter().flatten();
    let campos: Vec<String> = campos
        .filter(|(nombre, _)| *nombre != "op")
        .map(|(nombre, valor)| format!("{nombre} = {valor}"))
        .collect();
    let nombre = op["op"].as_str().unwrap_or_default();
    format!("{nombre} ({})", campos.join(", "))
}

fn compilar(entorno: &Entorno, guion: &Guion) -> Hecho {
    let encargo = Encargo {
        ejecutar: true,
        nativo: false,
    };
    let programa = Programa::suelto(guion.codigo.clone());
    compilar_y_ejecutar(entorno, &programa, "", &[], encargo)
}

fn decir<'a>(errores: impl Iterator<Item = (&'a str, u32)>) -> String {
    let errores: Vec<String> = errores
        .map(|(codigo, linea)| format!("{codigo} en la línea {linea}"))
        .collect();
    match errores.as_slice() {
        [] => "compila".into(),
        _ => format!("no compila: {}", errores.join(" y ")),
    }
}

/// Las variantes que salen de una plantilla, cada una con su programa.
pub fn variantes_de(contenido: &Contenido, plantilla: &str) -> Option<String> {
    let mut texto = String::new();
    for reto in contenido.retos() {
        let Some(variante) = &reto.variante else {
            continue;
        };
        if variante.plantilla != plantilla {
            continue;
        }
        let valores = variante.valores.iter();
        let valores: Vec<String> = valores.map(|(n, v)| format!("{n} = {v}")).collect();
        let _ = writeln!(texto, "{}  {}", reto.fuente.id, valores.join(", "));
        if let Ok(Some(codigo)) = codigo_canonico(&reto.fuente) {
            for linea in codigo.lines() {
                let _ = writeln!(texto, "    {linea}");
            }
        }
        texto.push('\n');
    }
    (!texto.is_empty()).then_some(texto)
}

/// La llave y la sección del Libro con las que empieza un reto nuevo de ese capítulo.
pub fn primera_llave(contenido: &Contenido, distrito: &str) -> Option<(String, String)> {
    let conceptos = &contenido.catalogos.conceptos.fuente.concepto;
    let suya = conceptos.iter().find(|c| c.distrito == distrito)?;
    Some((suya.id.clone(), suya.libro.clone()))
}

/// El capítulo del temario de los retos de un distrito, si tiene uno solo o si lo dice la llave.
pub fn capitulo_del_distrito(
    contenido: &Contenido,
    distrito: &str,
    concepto: Option<&str>,
) -> Option<u32> {
    let suyo = contenido
        .distritos
        .iter()
        .find(|d| d.carpeta == distrito)?
        .fuente
        .capitulos_temario
        .first()
        .copied();
    concepto.and_then(capitulo_de).or(suyo)
}
