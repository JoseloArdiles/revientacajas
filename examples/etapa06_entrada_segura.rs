// =====================================================================
//  ETAPA 6 · Entrada a prueba de torpes
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa06_entrada_segura
//
//  LO QUE APRENDES AQUÍ
//    - `Option`: un valor que puede estar (`Some`) o no estar (`None`).
//    - `Result`: una operación que puede salir bien (`Ok`) o mal (`Err`).
//    - `match`: mirar cada caso posible y actuar en consecuencia.
//    - Manejar los errores SIN que el programa se cierre.
//
//  Hasta ahora, si escribías "hola", el programa explotaba (panic).
//  Desde esta etapa, el juego te explica qué has hecho mal y te deja
//  volver a intentarlo. Así se escriben los programas de verdad.
// =====================================================================

use rand::seq::SliceRandom;
use std::io;

const LONGITUD: usize = 4;
const INTENTOS: u32 = 7;

fn main() {
    let codigo = generar_codigo(LONGITUD);
    let mut intentos_restantes = INTENTOS;

    println!("Una caja fuerte con un código de {LONGITUD} dígitos distintos.");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    loop {
        println!();
        println!("Intentos restantes: {intentos_restantes}. Escribe {LONGITUD} dígitos:");
        let texto = leer_linea();

        // `leer_combinacion` devuelve un `Result`. Con `match` miramos
        // si ha salido bien (Ok) o mal (Err) y sacamos lo que hay dentro.
        let intento = match leer_combinacion(&texto, LONGITUD) {
            Ok(digitos) => digitos,
            Err(mensaje) => {
                println!("  {mensaje}");
                continue; // Volvemos a preguntar, sin gastar intento.
            }
        };

        intentos_restantes -= 1;
        println!("   {texto}  ->  {}", calcular_pistas(&codigo, &intento));

        if intento == codigo {
            println!("¡CLIC! La caja se abre.");
            break;
        }
        if intentos_restantes == 0 {
            println!("¡¡RIIIIING!! ¡Salta la alarma! El código era {codigo:?}");
            break;
        }
    }
}

/// Convierte el texto en una lista de dígitos... o explica qué falla.
///
/// `Result<Vec<u32>, String>` se lee así:
///   "si sale bien, te doy un Vec<u32>; si sale mal, un String con el motivo".
fn leer_combinacion(texto: &str, longitud: usize) -> Result<Vec<u32>, String> {
    let mut digitos = Vec::new();

    for caracter in texto.chars() {
        // `to_digit` devuelve un `Option<u32>`:
        //   Some(7) si el carácter era '7'
        //   None    si el carácter era una letra, un símbolo...
        match caracter.to_digit(10) {
            Some(digito) => {
                if digitos.contains(&digito) {
                    // `return` sale de la función en ese mismo momento.
                    // `format!` crea un String igual que `println!`,
                    // pero en vez de mostrarlo, lo devuelve.
                    return Err(format!("El {digito} está repetido. El código no repite dígitos."));
                }
                digitos.push(digito);
            }
            None => {
                return Err(format!("'{caracter}' no es un dígito."));
            }
        }
    }

    if digitos.len() != longitud {
        return Err(format!(
            "Necesito {longitud} dígitos y has escrito {}.",
            digitos.len()
        ));
    }

    // Si llegamos hasta aquí, todo ha ido bien.
    Ok(digitos)
}

fn generar_codigo(longitud: usize) -> Vec<u32> {
    let mut todos: Vec<u32> = (0..10).collect();
    todos.shuffle(&mut rand::rng());
    todos[0..longitud].to_vec()
}

fn leer_linea() -> String {
    let mut texto = String::new();
    let bytes_leidos = io::stdin()
        .read_line(&mut texto)
        .expect("No pude leer el teclado");
    if bytes_leidos == 0 {
        // 0 bytes leídos = ya no queda nada que leer (se cerró la entrada).
        std::process::exit(0);
    }
    texto.trim().to_string()
}

fn calcular_pistas(codigo: &Vec<u32>, intento: &Vec<u32>) -> String {
    let mut pistas = String::new();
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
//  1. Juega y escribe cosas raras: "hola", "11", "12345", "", "1 2 3 4".
//     Ninguna cierra el juego. ¿Alguna da un mensaje que no te gusta?
//     ¡Cámbialo!
//
//  2. Haz que se admitan espacios, para poder escribir "1 2 3 4".
//     Pista: al principio del `for`, si `caracter == ' '`, haz `continue`.
//
//  3. Si el jugador escribe "salir", que el juego termine. ¿Dónde lo
//     comprobarías? (Pista: antes del `match`, en `main`.)
//
//  4. ROMPE ALGO A PROPÓSITO: en el `match caracter.to_digit(10)`, borra
//     la rama `None => { ... }` entera. Rust no compilará: te dirá que no
//     has cubierto todos los casos. `match` te obliga a pensar en todo.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Los mensajes de error están en `leer_combinacion`, en los
//     `format!(...)` de cada `Err`.
//  2. `if caracter == ' ' { continue; }` justo al principio del `for`.
//  3. `if texto == "salir" { break; }` justo después de `let texto = ...`.
//  4. No hay que arreglar nada: lee el error E0004 ("non-exhaustive
//     patterns") y vuelve a poner la rama `None`.
// =====================================================================
