//! Los tipos de TypeScript de lo que contesta el taller, y los de los datos de uso.
//!
//! El taller no va en ningún WASM: sus informes llegan a la interfaz por los comandos de Tauri. Aun así,
//! sus tipos salen de Rust, como los del núcleo: si cambia un campo, `svelte-check` lo dice.

use std::fs;
use std::path::Path;

use ::taller::{cerradura, compilar, correr, ejecutar, estado, etapas, firmas, informe};
use ::taller::{propias, proyecto, retos};
use tsify::Tsify;

const CABECERA: &str = "\
// Generado por `cargo xtask wasm` con los tipos de `crates/taller`. No se edita a mano.
import type { InformeTaller as ApunteTaller, MedidasProyecto } from './nucleo.js';
import type { FichaError, ParteFicha } from './nucleo.js';
";

macro_rules! declaraciones {
    ($($tipo:ty),+ $(,)?) => { [$(<$tipo as Tsify>::DECL),+] };
}

/// El texto de `taller.d.ts`.
fn tipos() -> String {
    let declaraciones = declaraciones![
        estado::Rustc,
        estado::EstadoTaller,
        compilar::Archivo,
        informe::Diagnostico,
        informe::ResultadoPrueba,
        informe::InformeTaller,
        firmas::FirmaDistinta,
        ejecutar::FinPrograma,
        ejecutar::Ejecucion,
        propias::PanicoEsperado,
        propias::PruebaPropia,
        propias::ResultadoPropia,
        cerradura::Discrepancia,
        cerradura::Atraco,
        retos::Forma,
        retos::ProgramaVisible,
        retos::PruebaVisible,
        retos::VistaRetoTaller,
        retos::PruebaHecha,
        retos::Distinto,
        retos::PropiaHecha,
        retos::ChapuzaProbada,
        retos::Avance,
        retos::InformeComprobacion,
        retos::InformeReto,
        correr::InformeEjecucion,
        correr::InformePruebas,
        correr::ArchivoPorProbar,
        correr::SalidaEsperada,
        correr::RespuestaPorProbar,
        correr::InformeRespuesta,
        etapas::Etapa,
        etapas::Validacion,
        etapas::InformeEtapa,
        proyecto::InformeProyecto,
    ];
    let mut texto = String::from(CABECERA);
    for declaracion in declaraciones {
        texto.push('\n');
        texto.push_str(declaracion.trim());
        texto.push('\n');
    }
    texto
}

/// Los de los datos de uso, que tampoco van en ningún WASM: `hechos.d.ts`.
fn tipos_de_los_hechos() -> String {
    let mut texto = String::from(
        "// Generado por `cargo xtask wasm` con los tipos de `crates/datos-uso`. No se edita a mano.\n",
    );
    texto.push_str(&datos_uso::ts::declaraciones());
    texto
}

/// Escribe `taller.d.ts` y `hechos.d.ts` en `carpeta`.
pub fn escribir(carpeta: &Path) -> Result<(), String> {
    for (nombre, texto) in [
        ("taller.d.ts", tipos()),
        ("hechos.d.ts", tipos_de_los_hechos()),
    ] {
        let destino = carpeta.join(nombre);
        fs::write(&destino, texto)
            .map_err(|e| format!("no se pudo escribir {}: {e}", destino.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Un tipo que se usa y no se declara no lo vería nadie: con `skipLibCheck` no se revisan los `.d.ts`.
    #[test]
    fn no_falta_ningun_tipo() {
        let de_fuera = [
            "ApunteTaller",
            "MedidasProyecto",
            "FichaError",
            "ParteFicha",
        ];
        estan_todos(&tipos(), &de_fuera);
        estan_todos(&tipos_de_los_hechos(), &[]);
    }

    fn estan_todos(texto: &str, de_fuera: &[&str]) {
        let declarados: Vec<&str> = texto
            .lines()
            .filter_map(|l| {
                l.strip_prefix("export type ")
                    .or_else(|| l.strip_prefix("export interface "))
            })
            .filter_map(|l| l.split([' ', '<', '=']).next())
            .chain(de_fuera.iter().copied())
            .collect();
        // Fuera los textos entre comillas y los comentarios: ahí puede ir cualquier palabra.
        let sin_comentarios = texto
            .lines()
            .filter(|l| !l.trim_start().starts_with(['*', '/']) && !l.starts_with("import "));
        for linea in sin_comentarios {
            let sin_textos: String = linea.split('"').step_by(2).collect::<Vec<_>>().join(" ");
            let palabras = sin_textos.split(|c: char| !c.is_alphanumeric() && c != '_');
            for palabra in palabras.filter(|p| p.starts_with(|c: char| c.is_ascii_uppercase())) {
                let conocido = declarados.contains(&palabra) || palabra == "Record";
                assert!(conocido, "falta `{palabra}`, de la línea «{linea}»");
            }
        }
    }
}
