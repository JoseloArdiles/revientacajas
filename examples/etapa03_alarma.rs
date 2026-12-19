// =====================================================================
//  ETAPA 3 · La alarma
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa03_alarma
//
//  LO QUE APRENDES AQUÍ
//    - Repetir cosas con `loop`.
//    - Salir de un bucle con `break`.
//    - Llevar la cuenta con un contador.
//    - Usar `&&` (y) y `||` (o) para combinar condiciones.
//
//  Ahora la cerradura tiene un número del 0 al 99 y puedes probar
//  varias veces... hasta que salte la alarma.
// =====================================================================

use std::io;

fn main() {
    let codigo_secreto: u32 = 42; // En la etapa 5 será aleatorio.
    let mut intentos_restantes: u32 = 7;

    println!("Una caja de seguridad con un dial del 0 al 99.");
    println!("Tienes {intentos_restantes} intentos antes de que salte la alarma.");

    // `loop` repite su bloque una y otra vez, para siempre...
    // ...hasta que encuentra un `break`.
    loop {
        println!();
        println!("Intentos restantes: {intentos_restantes}. Gira el dial:");

        let mut texto = String::new();
        io::stdin()
            .read_line(&mut texto)
            .expect("No pude leer el teclado");
        let numero: u32 = texto.trim().parse().expect("¡Eso no es un número!");

        intentos_restantes -= 1;

        if numero == codigo_secreto {
            println!("¡CLIC! La caja se abre.");
            // Los intentos que te sobran se convierten en botín extra.
            let botin = 100 + intentos_restantes * 10;
            println!("Te llevas {botin} monedas.");
            break; // Salimos del bucle: el juego termina.
        }

        // Pistas: ¿te has pasado o te has quedado corto?
        if numero > codigo_secreto {
            println!("CLONK. Suena grave: el número es MÁS BAJO.");
        } else {
            println!("CLINK. Suena aguda: el número es MÁS ALTO.");
        }

        // Una pista extra cuando estás muy cerca.
        // `&&` significa "Y": las dos condiciones deben cumplirse.
        if numero + 3 >= codigo_secreto && numero <= codigo_secreto + 3 {
            println!("...la caja vibra. ¡Estás muy cerca!");
        }

        if intentos_restantes == 0 {
            println!();
            println!("¡¡RIIIIING!! ¡Salta la alarma! El código era {codigo_secreto}.");
            break;
        }
    }

    println!("Fin del golpe.");
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Cambia el número de intentos para hacer el juego más fácil o difícil.
//
//  2. Hay otra forma de hacer bucles: `while condición { ... }`, que se
//     repite MIENTRAS la condición sea verdadera. Intenta reescribir el
//     bucle como `while intentos_restantes > 0 { ... }`.
//
//  3. Añade una variable `mut historial = String::new();` y, en cada
//     intento, añádele el número con `historial.push_str(&texto);` para
//     mostrar al final todos los números que probaste.
//
//  4. ROMPE ALGO A PROPÓSITO: cambia `let mut intentos_restantes = 7;`
//     por `let mut intentos_restantes = 0;`. Ejecuta y prueba un número
//     incorrecto. ¿Qué ocurre al restar 1 a 0? Lee el error.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Cambia el 7 de `let mut intentos_restantes: u32 = 7;`.
//  2. Con `while intentos_restantes > 0 { ... }` ya no necesitas el
//     último `if ... break` para la alarma: muestra el mensaje de la
//     alarma DESPUÉS del bucle (pero solo si no abriste la caja).
//  3. Crea `historial` ANTES del `loop`, o se vaciaría en cada vuelta.
//     Añade también `historial.push_str(" ");` para separar los números.
//  4. Igual que en la etapa 1: un `u32` no puede ser negativo. Lee el
//     mensaje "attempt to subtract with overflow" y deja el 7.
// =====================================================================
