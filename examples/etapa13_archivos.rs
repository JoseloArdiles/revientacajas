// =====================================================================
//  ETAPA 13 · El récord de la ciudad (archivos y el operador `?`)
// =====================================================================
//  Juega con:
//
//      cargo run --example etapa13_archivos
//
//  Y pasa las pruebas con:
//
//      cargo test --example etapa13_archivos
//
//  LO QUE APRENDES AQUÍ
//    - Leer y escribir ARCHIVOS con `std::fs`.
//    - Por qué trabajar con archivos SIEMPRE puede fallar (y `Result`).
//    - El operador `?`: "si ha fallado, devuelve el error y no sigas".
//    - `map_err` y `ok_or`: convertir un error en otro que te sirva.
//    - Partir un texto en trozos con `split_once`.
//
//  NOVEDAD EN EL JUEGO: el RÉCORD
//    Hasta ahora, al cerrar el juego se perdía todo. Ahora el mejor
//    ladrón queda guardado en el archivo `record_revientacajas.txt`, en la
//    carpeta desde donde ejecutas el juego. Cada noche intentas batirlo.
//    Ábrelo con el Bloc de notas: ¡es texto normal!
//
//  ¿POR QUÉ PUEDE FALLAR UN ARCHIVO?
//  Puede que no exista todavía (primera partida). Puede que alguien lo
//  haya editado a mano y tenga basura dentro. Puede que no tengas permiso
//  para escribir en esa carpeta... Rust no te deja ignorarlo: leer y
//  escribir archivos devuelve un `Result` que tienes que mirar.
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;
use std::fs;
use std::io;
use std::path::Path;

// `&str` en una constante: un texto fijo que nunca cambia.
const ARCHIVO_RECORD: &str = "record_revientacajas.txt";

/// Tus ahorros: empiezas la noche con algo de dinero.
const DINERO_INICIAL: u32 = 50;
const BONUS_POR_INTENTO: u32 = 10;

// ---------------------------------------------------------------------
//  EL RÉCORD
// ---------------------------------------------------------------------
// `Debug` y `PartialEq` para poder usar `assert_eq!` en las pruebas.
#[derive(Debug, PartialEq)]
struct Record {
    nombre: String,
    dinero: u32,
}

// En el archivo, el récord se guarda en una sola línea, así:
//
//     El Gato;640
//
// El nombre, un punto y coma, y el dinero.

/// Convierte el texto del archivo en un `Record`... o explica qué falla.
///
/// Esta función NO toca el disco: solo trabaja con un texto. Así es muy
/// fácil de probar (mira las pruebas del final).
fn interpretar_record(texto: &str) -> Result<Record, String> {
    // `split_once(';')` parte el texto por el primer `;` y devuelve un
    // `Option` con los dos trozos: Some(("El Gato", "640")).
    //
    // `ok_or(...)` convierte ese Option en un Result:
    //    Some(valor) -> Ok(valor)
    //    None        -> Err(el mensaje que le damos)
    //
    // Y el `?` del final hace la magia:
    //    si es Ok(valor) -> saca el valor y seguimos;
    //    si es Err(e)    -> la función TERMINA AQUÍ y devuelve Err(e).
    let (nombre, dinero) = texto
        .trim()
        .split_once(';')
        .ok_or(String::from("falta el ';' entre el nombre y el dinero"))?;

    // `parse` devuelve un Result con un error propio de Rust. Con
    // `map_err` lo cambiamos por un mensaje nuestro (un String),
    // porque nuestra función promete devolver errores de tipo String.
    let dinero: u32 = dinero
        .trim()
        .parse()
        .map_err(|_| format!("'{dinero}' no es una cantidad de dinero"))?;

    Ok(Record {
        nombre: nombre.to_string(),
        dinero,
    })
}

/// Lee el récord del archivo.
///
/// Devuelve `Result<Option<Record>, String>`, que se lee de fuera adentro:
///   - Err(mensaje)       -> algo ha ido MAL (archivo roto, sin permiso...)
///   - Ok(None)           -> todo bien, pero aún no hay récord
///   - Ok(Some(record))   -> aquí tienes el récord
fn cargar_record(ruta: &str) -> Result<Option<Record>, String> {
    // Primera partida: el archivo aún no existe. No es un error.
    if !Path::new(ruta).exists() {
        return Ok(None);
    }

    // `fs::read_to_string` lee el archivo entero y lo mete en un String.
    // Devuelve un Result, porque puede fallar.
    let texto = fs::read_to_string(ruta)
        .map_err(|error| format!("no pude leer '{ruta}': {error}"))?;

    // Si el texto está mal, el `?` devuelve el error de `interpretar_record`.
    let record = interpretar_record(&texto)?;
    Ok(Some(record))
}

/// Guarda el récord en el archivo (si ya existía, lo sustituye).
///
/// `io::Result<()>` es el Result de la biblioteca estándar para
/// entrada/salida: `Ok(())` si ha ido bien, o un `io::Error` si no.
fn guardar_record(ruta: &str, record: &Record) -> io::Result<()> {
    let texto = format!("{};{}\n", record.nombre, record.dinero);
    // Si `fs::write` falla, el `?` devuelve su error tal cual: los dos son
    // del mismo tipo (`io::Error`), así que no hace falta `map_err`.
    fs::write(ruta, texto)?;
    Ok(())
}

// ---------------------------------------------------------------------
//  LOS TIPOS DE CAJA, LAS PISTAS Y LOS COMANDOS (como en la etapa 12)
// ---------------------------------------------------------------------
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

fn calcular_pistas(codigo: &[u32], intento: &[u32]) -> String {
    let simbolos: Vec<&str> = intento
        .iter()
        .enumerate()
        .map(|(i, digito)| {
            if codigo[i] == *digito {
                "#"
            } else if codigo.contains(digito) {
                "~"
            } else {
                "."
            }
        })
        .collect();
    simbolos.join(" ")
}

enum Comando {
    Probar(Vec<u32>),
    Huir,
    Ayuda,
}

fn interpretar(texto: &str, longitud: usize) -> Result<Comando, String> {
    match texto {
        "h" | "huir" => return Ok(Comando::Huir),
        "?" | "ayuda" => return Ok(Comando::Ayuda),
        _ => {}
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
        return Err(format!(
            "Necesito {longitud} dígitos y has escrito {}.",
            digitos.len()
        ));
    }
    Ok(Comando::Probar(digitos))
}

enum Resultado {
    Abierta(u32),
    Alarma,
    Huida,
}

// ---------------------------------------------------------------------
//  EL JUEGO
// ---------------------------------------------------------------------
fn main() {
    println!("=== REVIENTACAJAS: el récord de la ciudad ===");

    println!("¿Cómo te llaman en el mundo del hampa?");
    let nombre = leer_linea();
    let nombre = if nombre.is_empty() {
        String::from("El Gato")
    } else {
        nombre
    };

    // Leemos el récord. Pase lo que pase, el juego NO se rompe: si el
    // archivo está estropeado, lo decimos y seguimos como si no hubiera.
    let record = match cargar_record(ARCHIVO_RECORD) {
        Ok(Some(record)) => {
            println!(
                "Récord a batir: {} con {} monedas.",
                record.nombre, record.dinero
            );
            Some(record)
        }
        Ok(None) => {
            println!("Aún no hay récord en esta ciudad. ¡Sé el primero!");
            None
        }
        Err(mensaje) => {
            println!("(El archivo del récord está estropeado: {mensaje}. Empezamos de cero.)");
            None
        }
    };

    // Cuánto dinero hace falta para batir el récord (0 si no hay).
    // `match &record` mira el récord PRESTADO, sin quedárselo.
    let a_batir = match &record {
        Some(record) => record.dinero,
        None => 0,
    };

    println!();
    println!("Bienvenido, {nombre}. Empiezas con {DINERO_INICIAL} monedas de ahorros.");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    let noche = [
        TipoCaja::Hucha,
        TipoCaja::Fuerte,
        TipoCaja::Fuerte,
        TipoCaja::Banco,
    ];
    let mut dinero = DINERO_INICIAL;

    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("=========== GOLPE {} de {} ===========", numero + 1, noche.len());
        if dinero > a_batir {
            println!("[ Llevas {dinero} monedas. ¡Vas por encima del récord! ]");
        } else {
            println!(
                "[ Llevas {dinero} monedas. Para batir el récord necesitas {} más. ]",
                a_batir - dinero + 1
            );
        }

        match asaltar(*tipo) {
            Resultado::Abierta(monedas) => dinero += monedas,
            Resultado::Huida => println!("  Huyes por la ventana sin hacer ruido."),
            Resultado::Alarma => {
                println!("  ¡¡RIIIIING!! La policía llega. Se acabó la noche.");
                break;
            }
        }
    }

    println!();
    println!("Final de la noche. Dinero total: {dinero} monedas.");

    if dinero > a_batir {
        println!("*** ¡¡NUEVO RÉCORD DE LA CIUDAD!! ***");
        let nuevo = Record { nombre, dinero };
        match guardar_record(ARCHIVO_RECORD, &nuevo) {
            Ok(()) => println!("Tu nombre queda grabado en '{ARCHIVO_RECORD}'."),
            Err(error) => println!("No pude guardar el récord: {error}"),
        }
    } else {
        println!("No has batido el récord ({a_batir} monedas). ¡La próxima vez!");
    }
}

fn asaltar(tipo: TipoCaja) -> Resultado {
    let mut todos: Vec<u32> = (0..10).collect();
    todos.shuffle(&mut rand::rng());
    let codigo = todos[0..tipo.digitos()].to_vec();
    let mut intentos = tipo.intentos();

    println!(
        "Una {} de {} dígitos y {intentos} intentos.",
        tipo.nombre(),
        tipo.digitos()
    );

    loop {
        println!("({intentos} intentos) Escribe {} dígitos:", tipo.digitos());
        let texto = leer_linea();

        match interpretar(&texto, tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                intentos -= 1;
                println!("   {texto}  ->  {}", calcular_pistas(&codigo, &intento));
                if intento == codigo {
                    let botin = tipo.botin();
                    let bonus = intentos * BONUS_POR_INTENTO;
                    println!("  *** ¡CLIC! Botín: {botin} monedas + bonus por rapidez: {bonus} ***");
                    return Resultado::Abierta(botin + bonus);
                }
                if intentos == 0 {
                    println!("  El código era {codigo:?}");
                    return Resultado::Alarma;
                }
            }
            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Ayuda) => println!("  Escribe dígitos distintos, o h para huir."),
            Err(mensaje) => println!("  {mensaje}"),
        }
    }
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
//  PRUEBAS
// =====================================================================
// Fíjate: probamos `interpretar_record` con textos inventados, sin tocar
// ningún archivo de verdad. Separar "leer el disco" de "entender el
// texto" hace que el código sea mucho más fácil de probar.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_un_record_correcto() {
        let record = interpretar_record("El Gato;640\n");
        assert_eq!(
            record,
            Ok(Record {
                nombre: String::from("El Gato"),
                dinero: 640
            })
        );
    }

    #[test]
    fn sin_punto_y_coma_es_un_error() {
        assert!(interpretar_record("El Gato 640").is_err());
    }

    #[test]
    fn dinero_que_no_es_numero_es_un_error() {
        assert!(interpretar_record("El Gato;muchísimo").is_err());
    }

    #[test]
    fn un_archivo_que_no_existe_no_es_un_error() {
        assert_eq!(cargar_record("este_archivo_no_existe.txt"), Ok(None));
    }
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Juega dos partidas seguidas. En la segunda, ¿te dice el récord de
//     la primera? Abre `record_revientacajas.txt` con el Bloc de notas.
//
//  2. Estropea el archivo a mano: escribe dentro "hola" y guárdalo.
//     Juega: el juego te avisa y NO se rompe. Ahora escribe "Pepe;mil".
//     ¿Qué mensaje sale? ¿Sabrías decir qué línea de código lo escribe?
//
//  3. Llámate "El;Gato", bate el récord y juega otra vez. ¿Qué pasa?
//     Arréglalo para que un `;` en el nombre no estropee el archivo.
//
//  4. Guarda también cuántas cajas abrió quien tiene el récord, así:
//     "El Gato;640;3". Tendrás que cambiar
//     `Record`, `guardar_record`, `interpretar_record` y las pruebas.
//
//  5. ROMPE ALGO A PROPÓSITO (el `?` y los tipos de error):
//     En `cargar_record`, borra el trozo
//         .map_err(|error| format!("no pude leer '{ruta}': {error}"))
//     y deja solo `fs::read_to_string(ruta)?;`. Lee el error:
//     "`?` couldn't convert the error to `String`". El `?` solo puede
//     devolver el error si es del MISMO tipo que promete la función
//     (`String`), y `read_to_string` da un `io::Error`. Para eso
//     existe `map_err`: para traducir un error a otro.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. El archivo aparece en la carpeta desde la que ejecutas `cargo run`.
//  2. Busca los textos "falta el ';'" y "no es una cantidad de dinero".
//  3. `split_once` parte por el PRIMER `;`, así que el dinero queda como
//     "Gato;640". Arreglo fácil: `nombre.replace(';', ",")` antes de
//     guardar. (O usa `rsplit_once`, que parte por el ÚLTIMO `;`.)
//  4. Usa `texto.trim().split(';')` y `.collect()` en un `Vec<&str>`.
//     Comprueba que tiene 3 trozos con `.len()` antes de usarlos.
//  5. No hay que arreglar nada: lee el error y deshaz el cambio.
// =====================================================================
