//! La orden `cargo xtask tokens`: leer `tokens.toml`, medir los contrastes y lo que se parecen los
//! colores, y escribir (o comprobar) `tokens.css`. La lógica está en `xtask::tokens`; aquí solo se leen los argumentos y los archivos.
//!
//! - `cargo xtask tokens`: mide, y si todo cumple, escribe `tokens.css`.
//! - `cargo xtask tokens --comprobar`: mide y falla si `tokens.css` no es exactamente lo que
//!   generaría el TOML. No escribe nada. Es lo que ejecuta la CI.
//!
//! En los dos casos, si una pareja no llega a su contraste mínimo, o dos colores que significan cosas
//! distintas se parecen demasiado, la orden falla y no toca el CSS: un color que no se lee o que se
//! confunde con otro no debe llegar a la interfaz.

use std::fs;
use std::path::Path;

use xtask::tokens;

/// Dónde vive la fuente, relativa a la raíz del repositorio (plan 6.5.8 y árbol de 6.13.1).
pub const TOML: &str = "app/src/lib/tema/tokens.toml";
/// Dónde se escribe el CSS generado.
pub const CSS: &str = "app/src/lib/tema/tokens.css";

pub fn ejecutar(argumentos: &[String], raiz: &Path) -> Result<(), String> {
    let mut comprobar = false;
    for argumento in argumentos {
        match argumento.as_str() {
            "--comprobar" => comprobar = true,
            otro => return Err(format!("argumento desconocido: {otro}")),
        }
    }

    let ruta_toml = raiz.join(TOML);
    let ruta_css = raiz.join(CSS);
    let texto =
        fs::read_to_string(&ruta_toml).map_err(|e| format!("no se pudo leer {TOML}: {e}"))?;
    let leidos = tokens::leer(&texto)?;
    let medidas = tokens::medir_contrastes(&leidos)?;

    // La tabla sale siempre: en la CI va al resumen del trabajo y aquí sirve para ver los números.
    println!("{}", tokens::tabla(&medidas));
    let errores = tokens::errores(&medidas);
    if !errores.is_empty() {
        return Err(format!(
            "{} {} de contraste en {TOML}:\n- {}",
            errores.len(),
            if errores.len() == 1 {
                "problema"
            } else {
                "problemas"
            },
            errores.join("\n- ")
        ));
    }
    println!(
        "{} parejas medidas en noche y día: todas cumplen.",
        medidas.len() / 2
    );

    let distancias = tokens::medir_distancias(&leidos)?;
    let errores = tokens::errores_de_distancia(&distancias);
    if !errores.is_empty() {
        return Err(format!(
            "Colores de {TOML} que se confunden ({}):\n- {}",
            errores.len(),
            errores.join("\n- ")
        ));
    }
    println!(
        "{} distancias de color medidas, también con los tres daltonismos: todas cumplen.",
        distancias.len()
    );

    let css = tokens::generar_css(&leidos, &medidas);
    if comprobar {
        let actual = fs::read_to_string(&ruta_css).unwrap_or_default();
        if !tokens::mismo_texto(&actual, &css) {
            return Err(format!(
                "{CSS} no está al día con {TOML}. Ejecuta `cargo xtask tokens` y guarda el resultado"
            ));
        }
        println!("{CSS} está al día.");
    } else {
        fs::write(&ruta_css, &css).map_err(|e| format!("no se pudo escribir {CSS}: {e}"))?;
        println!("Escrito {CSS}.");
    }
    Ok(())
}
