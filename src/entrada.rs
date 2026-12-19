// =====================================================================
//  ENTRADA: leer lo que escribe el jugador por teclado
// =====================================================================

// `use` trae herramientas de la biblioteca estándar de Rust para no
// tener que escribir su nombre completo cada vez.
use std::io::{self, Write};

use crate::estilo;

/// Muestra el símbolo ` » `, espera a que el jugador escriba algo y
/// pulse Enter, y devuelve el texto SIN espacios ni saltos de línea
/// sobrantes al principio o al final.
pub fn leer_linea() -> String {
    // El "»" dorado es la señal de que el juego espera que escribas.
    print!("{} ", estilo::dorado("  »"));
    // `print!` (sin "ln") no salta de línea, y a veces el texto se queda
    // "esperando" en memoria. `flush` obliga a mostrarlo ya.
    io::stdout().flush().expect("No se pudo escribir en la pantalla");

    let mut texto = String::new();
    // `read_line` devuelve cuántos bytes ha leído. Si devuelve 0 es que
    // ya no hay nada más que leer (por ejemplo, se cerró la entrada).
    let bytes_leidos = io::stdin()
        .read_line(&mut texto)
        .expect("No se pudo leer el teclado");

    if bytes_leidos == 0 {
        println!();
        println!("{}", estilo::tenue("(No hay más entrada. ¡Hasta la próxima!)"));
        std::process::exit(0);
    }

    // `trim` quita el salto de línea que se cuela al pulsar Enter.
    texto.trim().to_string()
}

/// Escribe una pregunta y devuelve la respuesta del jugador.
pub fn preguntar(pregunta: &str) -> String {
    println!("{pregunta}");
    leer_linea()
}

/// Espera a que el jugador pulse Enter para continuar.
pub fn pausa() {
    println!();
    println!(
        "{}",
        estilo::tenue("  ─────────────  Pulsa Enter para continuar  ─────────────")
    );
    leer_linea();
}
