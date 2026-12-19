// =====================================================================
//  ETAPA 2 · La primera caja
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa02_primera_caja
//
//  LO QUE APRENDES AQUÍ
//    - Leer lo que escribe el jugador por teclado.
//    - `String`: texto que puede crecer y cambiar.
//    - Convertir texto en número con `parse`.
//    - Tomar decisiones con `if`, `else if` y `else`.
//    - Comparar: `==` (igual), `!=` (distinto), `<`, `>`, `<=`, `>=`.
//
//  ¡Este ya es un juego! Muy cortito, pero un juego.
// =====================================================================

// `use` trae una herramienta de la biblioteca estándar de Rust.
// `std::io` es la parte que sirve para leer y escribir (Input/Output).
use std::io;

fn main() {
    let codigo_secreto: u32 = 7;

    println!("Delante de ti hay una hucha con una cerradura de UN dígito (0-9).");
    println!("Solo tienes una oportunidad. Escribe un número y pulsa Enter:");

    // ---- LEER DEL TECLADO ----
    // 1) Creamos un `String` vacío donde se guardará lo que escriba el jugador.
    //    Necesita `mut` porque `read_line` va a escribir dentro.
    let mut texto = String::new();

    // 2) Leemos una línea. `&mut texto` significa "te PRESTO mi texto y te
    //    dejo modificarlo". (Los préstamos los veremos bien en la etapa 7.)
    //    `expect` dice: "si esto falla, para el programa con este mensaje".
    io::stdin()
        .read_line(&mut texto)
        .expect("No pude leer el teclado");

    // 3) Al pulsar Enter, se cuela un salto de línea invisible al final.
    //    `trim` lo quita. Fíjate: reutilizamos el nombre `texto`. Esto se
    //    llama "sombrear" (shadowing) y es muy común en Rust.
    let texto = texto.trim();

    // 4) "7" (texto) no es lo mismo que 7 (número). `parse` convierte.
    //    Hay que decirle a qué tipo convertir: `: u32`.
    let numero: u32 = texto.parse().expect("¡Eso no es un número!");

    // ---- DECIDIR ----
    // `if` comprueba una condición. Si es verdadera, ejecuta su bloque.
    if numero == codigo_secreto {
        println!("¡CLIC! La hucha se abre. Te llevas 50 monedas.");
    } else if numero > codigo_secreto {
        println!("CLONK. La cerradura suena grave: te has pasado.");
        println!("El código era {codigo_secreto}.");
    } else {
        println!("CLINK. La cerradura suena aguda: te has quedado corto.");
        println!("El código era {codigo_secreto}.");
    }
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Cambia el código secreto y el botín.
//
//  2. ROMPE ALGO A PROPÓSITO: ejecuta el juego y escribe "hola" en vez de
//     un número. El programa se cierra con el mensaje de `expect`. Esto
//     se llama "panic". Lo arreglaremos en la etapa 6.
//
//  3. Quita la línea `let texto = texto.trim();`, ejecuta y escribe 7.
//     ¿Qué pasa? ¿Por qué? (Pista: el salto de línea invisible.)
//
//  4. Añade otra rama `else if` que diga "¡Casi!" si el número está a
//     solo 1 de distancia. Pista: `numero + 1 == codigo_secreto`.
//     ¡Cuidado con el orden de los `if`!
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Son dos números: el de `let codigo_secreto` y el del mensaje de
//     "Te llevas 50 monedas".
//  2. No hay que arreglar nada todavía: fíjate en que el mensaje del panic
//     es el texto que pusiste en `expect`.
//  3. Sin `trim`, el texto es "7" MÁS el salto de línea invisible, y
//     `parse` no sabe convertir eso en número.
//  4. Pon la rama nueva justo después del primer `if`, con dos casos
//     unidos por `||` ("o"): `numero + 1 == codigo_secreto ||
//     numero == codigo_secreto + 1`. Si la pones al final, nunca llega.
// =====================================================================
