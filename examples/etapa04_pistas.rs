// =====================================================================
//  ETAPA 4 · Códigos de varios dígitos y pistas
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa04_pistas
//
//  LO QUE APRENDES AQUÍ
//    - `Vec`: una LISTA de valores (por ejemplo, los dígitos del código).
//    - Recorrer listas con `for`.
//    - Acceder a una posición: `lista[0]` es el PRIMER elemento.
//    - Crear tus propias FUNCIONES, con parámetros y valor de retorno.
//    - `continue`: saltar al siguiente intento del bucle.
//
//  ¡Aquí nace el juego de verdad! Las pistas funcionan así:
//     #  dígito correcto en su sitio
//     ~  el dígito está en el código, pero en otro sitio
//     .  ese dígito no está en el código
// =====================================================================

use std::io;

fn main() {
    // `vec![...]` crea una lista. Todos sus elementos son del mismo tipo.
    let codigo: Vec<u32> = vec![3, 8, 1];
    let mut intentos_restantes = 6;

    println!("Una hucha con un código de {} dígitos distintos.", codigo.len());
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    loop {
        println!();
        println!("Intentos restantes: {intentos_restantes}. Escribe 3 dígitos:");

        // Usamos NUESTRAS funciones (están definidas más abajo).
        let texto = leer_linea();
        let intento = texto_a_digitos(&texto);

        if intento.len() != codigo.len() {
            println!("Tienes que escribir exactamente {} dígitos.", codigo.len());
            continue; // Vuelve al principio del bucle sin gastar intento.
        }

        intentos_restantes -= 1;
        let pistas = calcular_pistas(&codigo, &intento);
        println!("   {texto}  ->  {pistas}");

        // ¡Se pueden comparar listas enteras con `==`!
        if intento == codigo {
            println!("¡CLIC! La hucha se abre.");
            break;
        }

        if intentos_restantes == 0 {
            println!("¡¡RIIIIING!! ¡Salta la alarma!");
            break;
        }
    }
}

// ---------------------------------------------------------------------
//  NUESTRAS FUNCIONES
// ---------------------------------------------------------------------
// Una función se define con `fn nombre(parámetros) -> TipoQueDevuelve`.
// Sirve para no repetir código y para darle un nombre claro a una tarea.

/// Lee una línea del teclado y la devuelve limpia.
/// No recibe nada y devuelve un `String`.
fn leer_linea() -> String {
    let mut texto = String::new();
    let bytes_leidos = io::stdin()
        .read_line(&mut texto)
        .expect("No pude leer el teclado");
    if bytes_leidos == 0 {
        // 0 bytes leídos = ya no queda nada que leer (se cerró la entrada).
        std::process::exit(0);
    }
    // La ÚLTIMA expresión de una función, SIN punto y coma, es lo que
    // la función devuelve.
    texto.trim().to_string()
}

/// Convierte un texto como "381" en la lista [3, 8, 1].
/// `&str` es un texto prestado: la función lo lee pero no se lo queda.
fn texto_a_digitos(texto: &str) -> Vec<u32> {
    let mut digitos = Vec::new();

    // `for` recorre uno a uno los caracteres del texto.
    for caracter in texto.chars() {
        // `to_digit(10)` convierte el carácter '3' en el número 3.
        let digito = caracter
            .to_digit(10)
            .expect("¡Solo se admiten dígitos del 0 al 9!");
        digitos.push(digito); // `push` añade al final de la lista.
    }

    digitos
}

/// Compara el código con el intento y construye el texto de pistas.
/// El `&` delante de `Vec<u32>` significa "préstamela, solo para mirarla".
fn calcular_pistas(codigo: &Vec<u32>, intento: &Vec<u32>) -> String {
    let mut pistas = String::new();

    // `0..codigo.len()` son las posiciones 0, 1, 2 (el 3 NO se incluye).
    for i in 0..codigo.len() {
        if intento[i] == codigo[i] {
            pistas.push_str("# ");
        } else if codigo.contains(&intento[i]) {
            pistas.push_str("~ ");
        } else {
            pistas.push_str(". ");
        }
    }

    pistas
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Cambia el código por uno de 4 dígitos, por ejemplo vec![5, 0, 9, 2].
//     ¿Qué más tienes que cambiar? (Pista: busca el mensaje "3 dígitos"
//     y usa `codigo.len()` en su lugar.)
//
//  2. Crea una función `fn mostrar_titulo()` que imprima un título bonito
//     y llámala al principio de `main`.
//
//  3. ROMPE ALGO A PROPÓSITO: borra el bloque `if intento.len() != ...`
//     entero. Ejecuta y escribe solo 2 dígitos. Verás un error "index
//     out of bounds": has pedido una posición de la lista que no existe.
//
//  4. Haz que las pistas usen otros símbolos, como "O", "?" y "X".
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Además del `vec![...]`, busca el texto "Escribe 3 dígitos" y pon
//     `{}` con `codigo.len()` en su lugar, como en el `println!` de arriba.
//  2. Escribe la función FUERA de `main` (por ejemplo, al final del
//     archivo) y llámala dentro con `mostrar_titulo();`.
//  3. No hay que arreglar nada: lee el error y vuelve a poner el bloque.
//  4. Todo está en `calcular_pistas`: cambia lo que hay dentro de los
//     `push_str`.
// =====================================================================
