// =====================================================================
//  ETAPA 5 · Códigos aleatorios
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa05_azar
//
//  LO QUE APRENDES AQUÍ
//    - Usar código de OTRAS personas: las "crates" (bibliotecas).
//    - El archivo `Cargo.toml`, donde se apuntan las crates que usamos.
//    - Números aleatorios con la crate `rand`.
//    - `const`: valores fijos con nombre.
//
//  ¿DE DÓNDE SALE `rand`?
//  Abre el archivo `Cargo.toml` (en la carpeta del proyecto). Verás:
//
//      [dependencies]
//      rand = "0.9"
//
//  Esa línea le dice a Cargo: "descarga la crate rand, versión 0.9".
//  Cargo la descarga sola la primera vez que compilas. Hay miles de
//  crates en https://crates.io
// =====================================================================

use rand::Rng; // Para `random_range`.
use rand::seq::SliceRandom; // Para `shuffle` (barajar).
use std::io;

// `const` crea una constante. Se escriben EN_MAYÚSCULAS por costumbre.
// `usize` es el tipo que usa Rust para tamaños y posiciones de listas.
const LONGITUD: usize = 4;
const INTENTOS: u32 = 7;

fn main() {
    // ¡Ahora el código es distinto en cada partida!
    let codigo = generar_codigo(LONGITUD);
    let mut intentos_restantes = INTENTOS;

    println!("Una caja fuerte con un código de {LONGITUD} dígitos distintos.");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    loop {
        println!();
        println!("Intentos restantes: {intentos_restantes}. Escribe {LONGITUD} dígitos:");

        let texto = leer_linea();
        let intento = texto_a_digitos(&texto);

        if intento.len() != LONGITUD {
            println!("Tienes que escribir exactamente {LONGITUD} dígitos.");
            continue;
        }

        intentos_restantes -= 1;
        println!("   {texto}  ->  {}", calcular_pistas(&codigo, &intento));

        if intento == codigo {
            // Un número aleatorio entre 120 y 200 (ambos incluidos).
            let botin = rand::rng().random_range(120..=200);
            println!("¡CLIC! La caja se abre. Botín: {botin} monedas.");
            break;
        }

        if intentos_restantes == 0 {
            // `{:?}` muestra una lista entera, por ejemplo [4, 0, 7, 2].
            println!("¡¡RIIIIING!! ¡Salta la alarma! El código era {codigo:?}");
            break;
        }
    }
}

/// Crea un código aleatorio de `longitud` dígitos SIN repetir.
fn generar_codigo(longitud: usize) -> Vec<u32> {
    // `(0..10).collect()` crea la lista [0, 1, 2, ..., 9].
    let mut todos: Vec<u32> = (0..10).collect();

    // La barajamos como una baraja de cartas...
    todos.shuffle(&mut rand::rng());

    // ...y nos quedamos con las primeras `longitud` "cartas".
    // `todos[0..longitud]` es un trozo de la lista; `to_vec` lo copia.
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

fn texto_a_digitos(texto: &str) -> Vec<u32> {
    let mut digitos = Vec::new();
    for caracter in texto.chars() {
        let digito = caracter
            .to_digit(10)
            .expect("¡Solo se admiten dígitos del 0 al 9!");
        digitos.push(digito);
    }
    digitos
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
//  1. Cambia LONGITUD a 3 (más fácil) o a 6 (¡muy difícil!).
//     Fíjate en que solo tienes que cambiar UNA línea. Para eso sirven
//     las constantes.
//
//  2. ¿Qué pasa si pones LONGITUD = 11? Piensa por qué antes de
//     ejecutarlo. (Solo hay 10 dígitos distintos...)
//
//  3. Haz trampa para probar el juego: añade
//         println!("(chivato) {codigo:?}");
//     justo después de crear el código. Los programadores hacen esto
//     todo el rato para ver qué pasa por dentro.
//
//  4. Haz que el número de intentos también sea aleatorio, entre 5 y 9.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Solo cambia `const LONGITUD: usize = 4;`.
//  2. `generar_codigo` intenta coger 11 dígitos de una lista de 10. Lee
//     el error: "range end index 11 out of range for slice of length 10".
//  3. Ponlo justo después de `let codigo = generar_codigo(LONGITUD);`.
//     ¡Y acuérdate de quitarlo antes de jugar en serio!
//  4. `let mut intentos_restantes = rand::rng().random_range(5..=9);`.
//     Si después Rust avisa de que `INTENTOS` no se usa, bórrala.
// =====================================================================
