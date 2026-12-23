//! `cargo xtask sonidos`: qué es cada efecto de sonido (plan 5.13.3).
//!
//! `contenido/sonidos.toml` dice, de cada efecto, con qué regulador sube y baja, cuántas grabaciones tiene
//! y qué se escribe en los subtítulos. De ahí sale `app/src/lib/audio/sonidos.ts`, que lee el motor.
//!
//! Qué efectos existen se dice en un solo sitio, la lista `EFECTOS` de `tipos.ts`, y aquí se lee de allí:
//! con una copia en Rust, tarde o temprano dirían cosas distintas.

use serde::Deserialize;

use crate::contenido::leer::parecido;
use crate::generado;

/// Dónde se escriben los sonidos, desde la raíz del repositorio.
pub const TOML: &str = "contenido/sonidos.toml";
/// Dónde está la lista de los efectos que hay.
pub const TIPOS: &str = "app/src/lib/audio/tipos.ts";
/// Lo que se genera.
pub const TS: &str = "app/src/lib/audio/sonidos.ts";

const BUSES: [&str; 4] = ["musica", "ambiente", "efectos", "interfaz"];
/// Lo que puede decidir la grabación, y sus casos en el orden en que van: el de `ClaseCaja` y el de `Metal`,
/// en el núcleo. La interfaz pide la grabación por su puesto, así que tiene que haber una de cada.
const SEGUN: [(&str, &[&str]); 2] = [
    (
        "caja",
        &[
            "taquilla",
            "hucha",
            "caja fuerte",
            "caja blindada",
            "sala",
            "distrito",
        ],
    ),
    ("metal", &["hierro", "latón", "plata", "pan de oro"]),
];

/// Los que no llevan subtítulo a propósito: la música, y lo que suena a la vez que se ve moverse. En
/// cualquier otro es un olvido, y quien no oye se quedaría sin saber qué ha sonado (plan 5.13.7).
const SIN_SUBTITULO: [&str; 5] = [
    "ui_tecla",
    "ui_regulador",
    "luz_dentro",
    "ferro_pasos",
    "ficha_papel",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archivo {
    #[serde(default)]
    sonido: Vec<Sonido>,
}

/// Un efecto. Lo que falta queda vacío, para poder decir todo lo que hay que arreglar de una vez.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sonido {
    pub id: String,
    pub bus: String,
    /// Cuántas grabaciones tiene.
    pub variaciones: u32,
    /// Qué decide la grabación cuando no es el azar.
    pub segun: Option<String>,
    pub afinado: bool,
    pub bucle: bool,
    /// Sin corchetes.
    pub subtitulo: Option<String>,
}

/// Los ids de la lista `EFECTOS`, sacados del texto de `tipos.ts`.
pub fn leer_efectos(tipos: &str) -> Result<Vec<String>, String> {
    let lista = tipos
        .split_once("export const EFECTOS = [")
        .and_then(|(_, resto)| resto.split_once(']'))
        .map(|(lista, _)| lista)
        .unwrap_or_default();
    // Partiendo por las comillas, los ids son los trozos impares.
    let ids: Vec<String> = lista
        .split('\'')
        .skip(1)
        .step_by(2)
        .map(Into::into)
        .collect();
    match ids.is_empty() {
        true => Err(format!(
            "no encuentro la lista `export const EFECTOS = [...]` en {TIPOS}"
        )),
        false => Ok(ids),
    }
}

/// Lee `sonidos.toml` y comprueba que están los de `efectos`, en su orden, y bien descritos.
pub fn leer(texto: &str, efectos: &[String]) -> Result<Vec<Sonido>, String> {
    let Archivo { sonido: sonidos } = generado::leer_toml(TOML, texto)?;
    let mut problemas = Vec::new();
    comparar_ids(&sonidos, efectos, &mut problemas);
    for sonido in &sonidos {
        revisar(sonido, &mut problemas);
    }
    generado::sin_problemas(TOML, &problemas)?;
    Ok(sonidos)
}

fn comparar_ids(sonidos: &[Sonido], efectos: &[String], problemas: &mut Vec<String>) {
    let mut vistos: Vec<&str> = Vec::new();
    for (i, sonido) in sonidos.iter().enumerate() {
        let id = sonido.id.as_str();
        if id.is_empty() {
            problemas.push(format!("el sonido n.º {} no tiene `id`", i + 1));
        } else if !efectos.iter().any(|e| e == id) {
            let consejo = match parecido(id, efectos) {
                Some(otro) => format!("¿Querías decir «{otro}»?"),
                None => "Si es nuevo, añádelo primero allí".into(),
            };
            problemas.push(format!(
                "«{id}» no está en la lista EFECTOS de {TIPOS}. {consejo}"
            ));
        } else if vistos.contains(&id) {
            problemas.push(format!("«{id}» está dos veces: deja una"));
        } else {
            vistos.push(id);
        }
    }
    let (en_su_orden, faltan): (Vec<&str>, Vec<&str>) = efectos
        .iter()
        .map(String::as_str)
        .partition(|id| vistos.contains(id));
    for id in faltan {
        problemas.push(format!(
            "falta «{id}», que está en la lista EFECTOS de {TIPOS}"
        ));
    }
    // Con el primero que no está en su sitio basta: los demás suelen ser el mismo cambio.
    if let Some((esta, toca)) = vistos.iter().zip(&en_su_orden).find(|(a, b)| a != b) {
        problemas.push(format!(
            "«{esta}» está donde tendría que ir «{toca}»: ponlos en el orden de EFECTOS, en {TIPOS}"
        ));
    }
}

fn revisar(sonido: &Sonido, problemas: &mut Vec<String>) {
    let id = &sonido.id;
    let mut problema = |mensaje: String| problemas.push(format!("«{id}»: {mensaje}"));

    let bus = sonido.bus.as_str();
    if bus.is_empty() {
        problema(format!("falta `bus`: {}", BUSES.join(", ")));
    } else if !BUSES.contains(&bus) {
        problema(format!(
            "no hay ningún bus «{bus}». Puede ser: {}",
            BUSES.join(", ")
        ));
    }
    if sonido.variaciones == 0 {
        problema("`variaciones` tiene que ser 1 o más: son las grabaciones que tiene".into());
    }
    if let Some(segun) = &sonido.segun {
        match SEGUN.iter().find(|(nombre, _)| nombre == segun) {
            None => problema(format!(
                "`segun` no puede ser «{segun}». Puede ser: {}",
                SEGUN.map(|(nombre, _)| nombre).join(", ")
            )),
            Some((_, casos)) if casos.len() != sonido.variaciones as usize => problema(format!(
                "con `segun = \"{segun}\"` hacen falta {} variaciones, una por cada caso: {}",
                casos.len(),
                casos.join(", ")
            )),
            Some(_) => {}
        }
    }

    let sin_subtitulo = SIN_SUBTITULO.contains(&id.as_str());
    match sonido.subtitulo.as_deref() {
        None if !sin_subtitulo => problema(
            "falta `subtitulo`: es lo único que le llega a quien no oye. Si no hace falta, añade el efecto \
             a SIN_SUBTITULO, en xtask/src/sonidos.rs"
                .into(),
        ),
        Some(_) if sin_subtitulo => problema(
            "este efecto no lleva subtítulo (plan 5.13.3). Si ahora sí, quítalo de SIN_SUBTITULO, en \
             xtask/src/sonidos.rs"
                .into(),
        ),
        Some(texto) if texto.trim().is_empty() => {
            problema("`subtitulo` está vacío: escribe qué se oye".into());
        }
        Some(texto) if texto.contains(['[', ']']) => problema(format!(
            "quita los corchetes de «{texto}»: los pone el juego"
        )),
        Some(texto) if texto.trim() != texto || texto.contains('\n') => problema(format!(
            "`subtitulo` va en una línea y sin espacios alrededor: «{}»",
            texto.trim()
        )),
        _ => {}
    }
}

/// Escribe `sonidos.ts`. El mismo TOML da siempre el mismo texto.
pub fn generar_ts(sonidos: &[Sonido]) -> String {
    let fichas: Vec<String> = sonidos
        .iter()
        .map(|sonido| {
            let mut campos = vec![
                format!("bus: '{}'", sonido.bus),
                format!("variaciones: {}", sonido.variaciones),
            ];
            campos.extend(sonido.segun.as_ref().map(|s| format!("segun: '{s}'")));
            campos.extend(sonido.afinado.then(|| "afinado: true".into()));
            campos.extend(sonido.bucle.then(|| "bucle: true".into()));
            campos.extend(sonido.subtitulo.as_ref().map(|s| {
                let texto = s.replace('\\', "\\\\").replace('\'', "\\'");
                format!("subtitulo: '{texto}'")
            }));
            format!("\t{}: {{ {} }}", sonido.id, campos.join(", "))
        })
        .collect();
    format!(
        "// GENERADO por `cargo xtask sonidos` desde `{TOML}`. No lo edites a mano: cambia el TOML y\n\
         // vuelve a ejecutar la orden. La CI falla si este archivo no está al día.\n\
         import type {{ TablaDeSonidos }} from './tipos.ts';\n\n\
         /** Qué es cada efecto del juego (plan 5.13.3). */\n\
         export const SONIDOS: TablaDeSonidos = {{\n{}\n}};\n",
        fichas.join(",\n")
    )
}
