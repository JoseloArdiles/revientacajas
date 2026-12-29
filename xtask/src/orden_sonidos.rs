//! La orden `cargo xtask sonidos`: leer `contenido/sonidos.toml` y escribir (o comprobar) la tabla del
//! motor de sonido. La lógica está en `xtask::sonidos`.
//!
//! - `cargo xtask sonidos`: comprueba el TOML y escribe `app/src/lib/audio/sonidos.ts`.
//! - `cargo xtask sonidos --comprobar`: falla si ese archivo no está al día. No escribe nada. Es lo mismo
//!   que comprueban las pruebas de `xtask`, y con ellas la CI.

use std::path::Path;

use xtask::generado::{leer_texto, poner_al_dia};
use xtask::sonidos::{TIPOS, TOML, TS, generar_ts, leer, leer_efectos};

pub fn ejecutar(argumentos: &[String], raiz: &Path) -> Result<(), String> {
    let comprobar = match argumentos {
        [] => false,
        [opcion] if opcion == "--comprobar" => true,
        _ => return Err("solo admite --comprobar".into()),
    };
    let efectos = leer_efectos(&leer_texto(raiz, TIPOS)?)?;
    let sonidos = leer(&leer_texto(raiz, TOML)?, &efectos)?;
    let con_subtitulo = sonidos.iter().filter(|s| s.subtitulo.is_some()).count();
    println!("{} efectos, {con_subtitulo} con subtítulo.", sonidos.len());
    poner_al_dia(raiz, "sonidos", &[(TS, generar_ts(&sonidos))], comprobar)
}
