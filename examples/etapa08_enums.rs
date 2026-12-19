// =====================================================================
//  ETAPA 8 · Tipos de caja, comandos y la noche completa (enums)
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa08_enums
//
//  LO QUE APRENDES AQUÍ
//    - `enum`: un tipo que es UNA opción entre varias.
//    - `enum` con DATOS dentro: `Comando::Probar(Vec<u32>)`.
//    - `match` exhaustivo: Rust te obliga a cubrir TODAS las opciones.
//    - Recorrer una lista de cajas con `for` para jugar una noche entera.
//
//  Después de esta etapa vienen seis más (de la 9 a la 14): módulos,
//  traits, pruebas, iteradores, archivos y HashMap. Con ellas entenderás
//  el juego completo (`cargo run`), que añade la tienda, las
//  herramientas, la policía... y reparte el código en varios archivos.
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;
use std::io;

// ---------------------------------------------------------------------
//  ENUM SIMPLE: los tipos de caja
// ---------------------------------------------------------------------
// Una caja es una Hucha, O una Fuerte, O un Banco. Nunca dos a la vez.
// `#[derive(Clone, Copy)]` permite copiar el valor libremente.
#[derive(Clone, Copy)]
enum TipoCaja {
    Hucha,
    Fuerte,
    Banco,
}

impl TipoCaja {
    fn nombre(&self) -> &str {
        match self {
            TipoCaja::Hucha => "hucha",
            TipoCaja::Fuerte => "caja fuerte",
            TipoCaja::Banco => "cámara del banco",
        }
    }

    fn digitos(&self) -> usize {
        match self {
            TipoCaja::Hucha => 3,
            TipoCaja::Fuerte => 4,
            TipoCaja::Banco => 5,
        }
    }

    fn intentos(&self) -> u32 {
        match self {
            TipoCaja::Hucha => 6,
            TipoCaja::Fuerte => 7,
            TipoCaja::Banco => 8,
        }
    }

    fn botin(&self) -> u32 {
        let mut rng = rand::rng();
        match self {
            TipoCaja::Hucha => rng.random_range(40..=80),
            TipoCaja::Fuerte => rng.random_range(120..=200),
            TipoCaja::Banco => rng.random_range(400..=600),
        }
    }
}

// ---------------------------------------------------------------------
//  ENUM CON DATOS: lo que puede hacer el jugador
// ---------------------------------------------------------------------
enum Comando {
    Probar(Vec<u32>), // Esta opción lleva la combinación dentro.
    Huir,
    Ayuda,
}

/// Convierte lo que escribe el jugador en un `Comando` (o en un error).
fn interpretar(texto: &str, longitud: usize) -> Result<Comando, String> {
    // `match` también funciona con textos.
    match texto {
        "h" | "huir" => return Ok(Comando::Huir), // `|` significa "o"
        "?" | "ayuda" => return Ok(Comando::Ayuda),
        _ => {} // `_` = cualquier otra cosa: seguimos.
    }

    let mut digitos = Vec::new();
    for caracter in texto.chars() {
        if caracter == ' ' {
            continue;
        }
        match caracter.to_digit(10) {
            Some(digito) => {
                if digitos.contains(&digito) {
                    return Err(format!("El {digito} está repetido."));
                }
                digitos.push(digito);
            }
            None => return Err(format!("'{caracter}' no es un dígito ni un comando.")),
        }
    }
    if digitos.len() != longitud {
        return Err(format!("Necesito {longitud} dígitos y has escrito {}.", digitos.len()));
    }
    Ok(Comando::Probar(digitos))
}

// ---------------------------------------------------------------------
//  OTRO ENUM: cómo termina un golpe
// ---------------------------------------------------------------------
enum Resultado {
    Abierta(u32), // Lleva dentro el botín conseguido.
    Alarma,
    Huida,
}

fn main() {
    println!("=== REVIENTACAJAS: la noche ===");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");
    println!("Comandos: h = huir, ? = ayuda");

    // Un "array": una lista de tamaño fijo.
    let noche = [TipoCaja::Hucha, TipoCaja::Fuerte, TipoCaja::Banco];
    let mut dinero: u32 = 0;

    // `iter().enumerate()` nos da (número, elemento) en cada vuelta.
    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("======= GOLPE {} de {} =======", numero + 1, noche.len());

        match asaltar(*tipo) {
            Resultado::Abierta(botin) => {
                println!("¡CLIC! Te llevas {botin} monedas.");
                dinero += botin;
            }
            Resultado::Huida => println!("Huyes sin hacer ruido."),
            Resultado::Alarma => {
                println!("¡¡RIIIIING!! La policía llega. Se acabó la noche.");
                break;
            }
        }
    }

    println!();
    println!("Final de la noche. Dinero total: {dinero} monedas.");
}

/// El golpe a una caja. Devuelve cómo ha terminado.
fn asaltar(tipo: TipoCaja) -> Resultado {
    let mut todos: Vec<u32> = (0..10).collect();
    todos.shuffle(&mut rand::rng());
    let codigo = todos[0..tipo.digitos()].to_vec();
    let mut intentos = tipo.intentos();

    println!("Una {} de {} dígitos y {} intentos.", tipo.nombre(), tipo.digitos(), intentos);

    loop {
        println!("({intentos} intentos) Escribe {} dígitos:", tipo.digitos());
        let texto = leer_linea();

        // Un `match` sobre un `Result` que contiene un `enum`:
        // cubrimos TODOS los casos posibles, uno por uno.
        match interpretar(&texto, tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                intentos -= 1;
                println!("   {texto}  ->  {}", calcular_pistas(&codigo, &intento));
                if intento == codigo {
                    return Resultado::Abierta(tipo.botin());
                }
                if intentos == 0 {
                    println!("El código era {codigo:?}");
                    return Resultado::Alarma;
                }
            }
            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Ayuda) => println!("Escribe dígitos distintos, o h para huir."),
            Err(mensaje) => println!("  {mensaje}"),
        }
    }
}

fn calcular_pistas(codigo: &[u32], intento: &[u32]) -> String {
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

// =====================================================================
//  RETOS
// =====================================================================
//  1. Añade un cuarto tipo de caja: `Joyeria`, con 4 dígitos, 5 intentos
//     y un gran botín. Después de añadirlo al `enum`, intenta compilar:
//     Rust te dirá EXACTAMENTE qué `match` se han quedado sin cubrir.
//     Ve arreglándolos uno a uno. Esto es lo más útil de los enums.
//
//  2. Añádelo a la noche: `let noche = [..., TipoCaja::Joyeria];`
//
//  3. Añade un comando nuevo, `Comando::Rendirse`, que con "r" muestre
//     el código secreto y cuente como alarma.
//
//  4. Ejecuta el juego completo con `cargo run` y abre `src/main.rs`.
//     ¡Ya vas a reconocer muchas cosas! Lo que aún no entiendas (`mod`,
//     `pub`, `use`...) lo verás en las etapas 9 a 14.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Hay que añadir una rama `TipoCaja::Joyeria => ...` en CADA `match`
//     de `impl TipoCaja`. Deja que el compilador te diga cuáles faltan.
//  2. Añade `TipoCaja::Joyeria` dentro de los corchetes de `noche`.
//  3. Tres sitios: la opción `Rendirse` en `enum Comando`, la línea
//     `"r" => return Ok(Comando::Rendirse),` en `interpretar` y una rama
//     nueva en el `match` de `asaltar` que muestre el código y devuelva
//     `Resultado::Alarma`.
//  4. No hace falta entenderlo todo: fíjate en las líneas `mod ...;` del
//     principio de `src/main.rs`. Son lo que aprenderás en la etapa 9.
// =====================================================================
