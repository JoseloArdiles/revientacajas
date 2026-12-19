// =====================================================================
//  ETAPA 11 · La cámara acorazada (pruebas automáticas)
// =====================================================================
//  Juega con:
//
//      cargo run --example etapa11_pruebas
//
//  Y pasa las PRUEBAS con:
//
//      cargo test --example etapa11_pruebas
//
//  LO QUE APRENDES AQUÍ
//    - Qué es una PRUEBA AUTOMÁTICA (un "test") y para qué sirve.
//    - `#[test]`: marcar una función como prueba.
//    - `assert_eq!`, `assert!` y `matches!`: comprobar que algo es cierto.
//    - `#[cfg(test)]` y `mod tests`: código que SOLO existe al probar.
//    - `#[derive(Debug, PartialEq)]`: lo que necesita `assert_eq!`.
//
//  NOVEDAD EN EL JUEGO: la CÁMARA ACORAZADA y el bonus por rapidez
//    La última caja de la noche es una cámara acorazada. Su cerradura es
//    más lista: te da las pistas ORDENADAS (primero los `#`, luego los
//    `~`, luego los `.`), así que sabes CUÁNTOS aciertas... pero no
//    DÓNDE. Además, ahora cada intento que te sobre vale 10 monedas extra.
//
//  ¿POR QUÉ PRUEBAS?
//  Cada vez que cambias algo en el juego, podrías romper otra cosa sin
//  darte cuenta. ¿Vas a jugar 20 partidas para comprobarlo? No: escribes
//  pequeños programas que comprueban el juego POR TI en un segundo.
//  Es como un ayudante que revisa la cerradura cada vez que la tocas.
//
//  Las pruebas están al FINAL del archivo, en `mod tests`. Léelas: son
//  la mejor forma de entender qué debe hacer cada función.
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;
use std::io;

const BONUS_POR_INTENTO: u32 = 10;

// ---------------------------------------------------------------------
//  LAS PISTAS, AHORA COMO ENUM
// ---------------------------------------------------------------------
// Antes las pistas eran texto ("# ~ ."). Ahora son un enum, que es más
// fácil de ordenar y de comprobar en las pruebas.
//
// `Debug` permite mostrar el valor con `{:?}`, y `PartialEq` permite
// compararlo con `==`. `assert_eq!` necesita LOS DOS: compara con `==` y,
// si algo falla, te enseña los dos valores con `{:?}`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pista {
    Exacta,   // #  dígito correcto en su sitio
    Presente, // ~  el dígito está, pero en otro sitio
    Ausente,  // .  ese dígito no está
}

impl Pista {
    fn simbolo(&self) -> char {
        match self {
            Pista::Exacta => '#',
            Pista::Presente => '~',
            Pista::Ausente => '.',
        }
    }
}

/// Compara el intento con el código y da una pista por cada posición.
fn calcular_pistas(codigo: &[u32], intento: &[u32]) -> Vec<Pista> {
    let mut pistas = Vec::new();
    for i in 0..codigo.len() {
        if intento[i] == codigo[i] {
            pistas.push(Pista::Exacta);
        } else if codigo.contains(&intento[i]) {
            pistas.push(Pista::Presente);
        } else {
            pistas.push(Pista::Ausente);
        }
    }
    pistas
}

/// La cerradura de la cámara acorazada: mismas pistas, pero ordenadas.
/// Primero todas las `Exacta`, luego las `Presente`, luego las `Ausente`.
fn ordenar_pistas(pistas: &[Pista]) -> Vec<Pista> {
    let mut ordenadas = Vec::new();
    // Damos tres pasadas a la lista; en cada una recogemos un tipo de pista.
    for buscada in [Pista::Exacta, Pista::Presente, Pista::Ausente] {
        for pista in pistas {
            // `*pista` saca el valor de la referencia para compararlo.
            if *pista == buscada {
                ordenadas.push(*pista);
            }
        }
    }
    ordenadas
}

/// Convierte las pistas en texto, con un espacio entre símbolos: "# ~ .".
fn pistas_texto(pistas: &[Pista]) -> String {
    let mut texto = String::new();
    for (i, pista) in pistas.iter().enumerate() {
        if i > 0 {
            texto.push(' ');
        }
        texto.push(pista.simbolo());
    }
    texto
}

/// El bonus por rapidez: monedas extra por cada intento que te sobra.
fn calcular_bonus(intentos_restantes: u32) -> u32 {
    intentos_restantes * BONUS_POR_INTENTO
}

// ---------------------------------------------------------------------
//  LOS TIPOS DE CAJA (con la cámara acorazada)
// ---------------------------------------------------------------------
#[derive(Clone, Copy)]
enum TipoCaja {
    Hucha,
    Fuerte,
    Banco,
    Acorazada,
}

impl TipoCaja {
    fn nombre(&self) -> &str {
        match self {
            TipoCaja::Hucha => "hucha",
            TipoCaja::Fuerte => "caja fuerte",
            TipoCaja::Banco => "cámara del banco",
            TipoCaja::Acorazada => "cámara acorazada",
        }
    }

    fn digitos(&self) -> usize {
        match self {
            TipoCaja::Hucha => 3,
            TipoCaja::Fuerte => 4,
            TipoCaja::Banco => 5,
            TipoCaja::Acorazada => 4,
        }
    }

    fn intentos(&self) -> u32 {
        match self {
            TipoCaja::Hucha => 6,
            TipoCaja::Fuerte => 7,
            TipoCaja::Banco => 8,
            TipoCaja::Acorazada => 10,
        }
    }

    fn botin(&self) -> u32 {
        let mut rng = rand::rng();
        match self {
            TipoCaja::Hucha => rng.random_range(40..=80),
            TipoCaja::Fuerte => rng.random_range(120..=200),
            TipoCaja::Banco => rng.random_range(400..=600),
            TipoCaja::Acorazada => rng.random_range(700..=900),
        }
    }

    /// ¿Esta cerradura da las pistas ordenadas (sin decir dónde)?
    ///
    /// `matches!(valor, patrón)` es un atajo: da `true` si el valor encaja
    /// con el patrón y `false` si no. Es lo mismo que escribir:
    ///     match self { TipoCaja::Acorazada => true, _ => false }
    fn pistas_ordenadas(&self) -> bool {
        matches!(self, TipoCaja::Acorazada)
    }
}

// ---------------------------------------------------------------------
//  COMANDOS
// ---------------------------------------------------------------------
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

// ---------------------------------------------------------------------
//  EL JUEGO
// ---------------------------------------------------------------------
enum Resultado {
    Abierta(u32),
    Alarma,
    Huida,
}

fn main() {
    println!("=== REVIENTACAJAS: la cámara acorazada ===");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");
    println!("Cada intento que te sobre: +{BONUS_POR_INTENTO} monedas de bonus.");

    let noche = [
        TipoCaja::Hucha,
        TipoCaja::Fuerte,
        TipoCaja::Banco,
        TipoCaja::Acorazada,
    ];
    let mut dinero: u32 = 0;

    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("=========== GOLPE {} de {} ===========", numero + 1, noche.len());

        match asaltar(*tipo) {
            Resultado::Abierta(total) => {
                dinero += total;
                println!("  Llevas {dinero} monedas.");
            }
            Resultado::Huida => println!("  Huyes por la ventana sin hacer ruido."),
            Resultado::Alarma => {
                println!("  ¡¡RIIIIING!! La policía llega. Se acabó la noche.");
                break;
            }
        }
    }

    println!();
    println!("Final de la noche. Dinero total: {dinero} monedas.");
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
    if tipo.pistas_ordenadas() {
        println!("¡Cuidado! Esta cerradura da las pistas ORDENADAS: sabrás cuántos");
        println!("aciertas, pero no en qué posición.");
    }

    loop {
        println!("({intentos} intentos) Escribe {} dígitos:", tipo.digitos());
        let texto = leer_linea();

        match interpretar(&texto, tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                intentos -= 1;
                let mut pistas = calcular_pistas(&codigo, &intento);
                if tipo.pistas_ordenadas() {
                    pistas = ordenar_pistas(&pistas);
                }
                println!("   {texto}  ->  {}", pistas_texto(&pistas));

                if intento == codigo {
                    let botin = tipo.botin();
                    let bonus = calcular_bonus(intentos);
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
//  LAS PRUEBAS AUTOMÁTICAS
// =====================================================================
// `#[cfg(test)]` significa: "compila este módulo SOLO cuando se ejecuta
// `cargo test`". Cuando juegas con `cargo run`, este código no existe.
//
// Es un módulo (¡como los de la etapa 9!) llamado `tests`. Por eso
// necesita `use super::*;`:
//   `super` = el módulo de arriba (el resto de este archivo).
//   `*`     = "todo lo que haya ahí".
#[cfg(test)]
mod tests {
    use super::*;

    // Cada prueba es una función normal con `#[test]` encima.
    // Si termina sin quejarse, la prueba PASA ("ok").
    // Si algún `assert` falla, la prueba FALLA y te dice por qué.

    #[test]
    fn todo_en_su_sitio() {
        let pistas = calcular_pistas(&[1, 2, 3], &[1, 2, 3]);
        // `assert_eq!(a, b)` comprueba que `a` es igual a `b`.
        assert_eq!(pistas_texto(&pistas), "# # #");
    }

    #[test]
    fn nada_coincide() {
        let pistas = calcular_pistas(&[1, 2, 3], &[4, 5, 6]);
        assert_eq!(pistas_texto(&pistas), ". . .");
    }

    #[test]
    fn mezcla_de_pistas() {
        // El 1 está en su sitio, el 3 está pero en otro sitio, el 9 no está.
        let pistas = calcular_pistas(&[1, 2, 3], &[1, 3, 9]);
        assert_eq!(pistas, vec![Pista::Exacta, Pista::Presente, Pista::Ausente]);
    }

    #[test]
    fn ordenar_pone_primero_las_exactas() {
        let desordenadas = [Pista::Ausente, Pista::Presente, Pista::Exacta, Pista::Presente];
        let ordenadas = ordenar_pistas(&desordenadas);
        assert_eq!(pistas_texto(&ordenadas), "# ~ ~ .");
    }

    #[test]
    fn ordenar_no_pierde_ninguna_pista() {
        let pistas = calcular_pistas(&[5, 0, 9, 2], &[2, 0, 7, 1]);
        let ordenadas = ordenar_pistas(&pistas);
        assert_eq!(ordenadas.len(), pistas.len());
    }

    #[test]
    fn el_bonus_es_diez_por_intento() {
        assert_eq!(calcular_bonus(3), 30);
        assert_eq!(calcular_bonus(0), 0);
    }

    #[test]
    fn interpretar_acepta_espacios() {
        // Un `match` dentro de una prueba: si no es lo que esperamos,
        // `panic!` hace fallar la prueba con nuestro mensaje.
        match interpretar("1 2 3", 3) {
            Ok(Comando::Probar(digitos)) => assert_eq!(digitos, vec![1, 2, 3]),
            _ => panic!("\"1 2 3\" debería ser una combinación válida"),
        }
    }

    #[test]
    fn interpretar_rechaza_repetidos_y_letras() {
        // `assert!(algo)` comprueba que `algo` es `true`.
        // `is_err()` es `true` si el Result es un `Err`.
        assert!(interpretar("112", 3).is_err());
        assert!(interpretar("12x", 3).is_err());
        assert!(interpretar("12", 3).is_err());
    }

    #[test]
    fn interpretar_entiende_huir() {
        // `matches!` otra vez (lo viste en `pistas_ordenadas`).
        assert!(matches!(interpretar("h", 3), Ok(Comando::Huir)));
        assert!(matches!(interpretar("huir", 3), Ok(Comando::Huir)));
    }

    #[test]
    fn solo_la_acorazada_ordena_las_pistas() {
        assert!(TipoCaja::Acorazada.pistas_ordenadas());
        assert!(!TipoCaja::Banco.pistas_ordenadas());
    }
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Pasa las pruebas:  cargo test --example etapa11_pruebas
//     Verás una línea por prueba con "ok" y un resumen al final.
//     Después prueba:    cargo test --example etapa11_pruebas ordenar
//     Solo se ejecutan las pruebas cuyo nombre contiene "ordenar".
//
//  2. Escribe una prueba nueva, `fn simbolos_correctos()`, que compruebe
//     que `Pista::Exacta.simbolo()` es '#', y lo mismo con las otras dos.
//
//  3. ROMPE ALGO A PROPÓSITO (una prueba que falla):
//     En `calcular_pistas`, cambia el orden de los `if`: pon primero el
//     de `codigo.contains(...)` y después el de `intento[i] == codigo[i]`.
//     El juego compila sin problemas... pero ejecuta los tests.
//     ¿Cuáles fallan? Lee el mensaje: "assertion `left == right` failed"
//     y debajo `left:` (lo que salió) y `right:` (lo que esperabas).
//     ¡Las pruebas han pillado un error que el compilador no podía ver!
//     Deja el código como estaba.
//
//  4. Primero la prueba, luego el código: queremos que abrir una caja
//     AL PRIMER INTENTO dé un bonus de 100 monedas extra. Escribe antes
//     una prueba `fn bonus_a_la_primera()` para una función nueva
//     `calcular_bonus_total(intentos_restantes, intentos_totales)`.
//     Ejecuta los tests (fallará: la función aún no existe) y después
//     escribe la función hasta que pase. Esto se llama TDD.
//
//  5. Haz que la cámara del banco TAMBIÉN tenga pistas ordenadas.
//     ¿Qué prueba falla ahora? Arréglala para que diga la nueva verdad.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Si escribes mal el nombre del ejemplo, Cargo te dirá cuáles hay.
//  2. Va dentro de `mod tests`, con `#[test]` encima. Usa tres
//     `assert_eq!`, uno por cada pista.
//  3. Fallan las pruebas donde algún dígito está en su sitio: al
//     preguntar primero "¿está en el código?", la respuesta siempre es
//     sí, y nunca se llega a comprobar si está en su sitio.
//  4. Dentro de la función nueva, usa `if intentos_restantes + 1 ==
//     intentos_totales` para saber si fue el primer intento.
//  5. En `pistas_ordenadas`, `|` significa "o":
//     `matches!(self, TipoCaja::Acorazada | TipoCaja::Banco)`.
//     La prueba que falla es `solo_la_acorazada_ordena_las_pistas`.
// =====================================================================
