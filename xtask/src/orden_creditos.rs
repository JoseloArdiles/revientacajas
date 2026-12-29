//! La orden `cargo xtask creditos`: comprobar que todo lo que se publica tiene dueño y licencia, y escribir
//! (o comprobar) los créditos. La lógica está en `xtask::creditos`.
//!
//! - `cargo xtask creditos`: comprueba `arte/CREDITOS.toml` y escribe `app/static/creditos.json` y
//!   `CREDITS.md`.
//! - `--comprobar`: falla si esos dos archivos no están al día. No escribe nada. Es lo mismo que comprueban
//!   las pruebas de `xtask`, y con ellas la CI.
//! - `--publicacion`: falla también con lo que solo vale mientras no se publica, como una fuente de prueba.
//!   Sin esta opción, es un aviso.

use std::path::Path;

use xtask::creditos::{
    JSON, MD, TOML, archivos, generar_json, generar_md, leer, publicados, revisar,
};
use xtask::generado::{leer_texto, poner_al_dia, sin_problemas};

pub fn ejecutar(argumentos: &[String], raiz: &Path) -> Result<(), String> {
    let mut comprobar = false;
    let mut publicacion = false;
    for argumento in argumentos {
        match argumento.as_str() {
            "--comprobar" => comprobar = true,
            "--publicacion" => publicacion = true,
            otro => return Err(format!("no conozco la opción «{otro}»")),
        }
    }
    let registro = leer(&leer_texto(raiz, TOML)?)?;
    let archivos = archivos(raiz)?;
    let revision = revisar(&registro, &archivos, publicacion);
    for aviso in &revision.avisos {
        println!("aviso: {aviso}");
    }
    sin_problemas(TOML, &revision.errores)?;
    println!(
        "{} archivos publicados, todos en {TOML}.",
        publicados(&archivos).count()
    );
    let generados = [
        (JSON, generar_json(&registro)?),
        (MD, generar_md(&registro)),
    ];
    poner_al_dia(raiz, "creditos", &generados, comprobar)
}
