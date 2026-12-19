// =====================================================================
//  ETAPA 12 · El cuaderno del ladrón (iteradores y closures)
// =====================================================================
//  Juega con:
//
//      cargo run --example etapa12_iteradores
//
//  Y pasa las pruebas con:
//
//      cargo test --example etapa12_iteradores
//
//  LO QUE APRENDES AQUÍ
//    - CLOSURES: funciones pequeñas y sin nombre: `|x| x * 2`.
//    - ITERADORES: recorrer una lista encadenando pasos:
//        `.iter()`    empieza a recorrer
//        `.map()`     transforma cada elemento
//        `.filter()`  se queda solo con algunos
//        `.count()`   cuenta cuántos hay
//        `.sum()`     los suma
//        `.max()`     busca el mayor
//        `.all()`     ¿TODOS cumplen algo?
//        `.any()`     ¿ALGUNO cumple algo?
//        `.collect()` lo junta todo en una lista nueva
//
//  NOVEDAD EN EL JUEGO: el CUADERNO DEL LADRÓN y las estadísticas
//    Después de cada intento, tu cuaderno apunta solo:
//      - qué dígitos ya están DESCARTADOS (te dieron un `.`),
//      - qué posiciones ya tienes SEGURAS (te dieron un `#`).
//    Si vuelves a usar un dígito descartado, el cuaderno refunfuña.
//    Y al final de la noche: estadísticas, medalla y "noche perfecta".
//
//  LA IDEA EN UNA FRASE
//  Un bucle `for` dice CÓMO recorrer la lista paso a paso. Un iterador
//  dice QUÉ quieres: "de estos golpes, quédate con los abiertos y
//  cuéntalos". Las dos formas hacen lo mismo; elige la que entiendas
//  mejor. Pero los iteradores los vas a ver por todas partes en Rust.
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;
use std::io;

const BONUS_POR_INTENTO: u32 = 10;
const BONUS_NOCHE_PERFECTA: u32 = 150;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Pista {
    Exacta,
    Presente,
    Ausente,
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

// ---------------------------------------------------------------------
//  CALCULAR LAS PISTAS... CON ITERADORES
// ---------------------------------------------------------------------
// Así lo hacíamos en la etapa 11, con un bucle:
//
//     let mut pistas = Vec::new();
//     for i in 0..codigo.len() {
//         if intento[i] == codigo[i] { pistas.push(Pista::Exacta); }
//         else if ...
//     }
//     pistas
//
// Y así se hace con un iterador. Léelo como una frase:
//   "recorre el intento con su posición (`enumerate`), convierte cada
//    dígito en una pista (`map`) y júntalas en un Vec (`collect`)".
fn calcular_pistas(codigo: &[u32], intento: &[u32]) -> Vec<Pista> {
    intento
        .iter()
        .enumerate()
        // Esto de aquí es una CLOSURE: una función sin nombre.
        //   `|(i, digito)|`  -> lo que recibe (entre barras verticales)
        //   lo de después    -> lo que hace y devuelve
        // `map` la llama una vez por cada elemento.
        .map(|(i, digito)| {
            if codigo[i] == *digito {
                Pista::Exacta
            } else if codigo.contains(digito) {
                Pista::Presente
            } else {
                Pista::Ausente
            }
        })
        .collect()
}

fn pistas_texto(pistas: &[Pista]) -> String {
    // Convertimos cada pista en un texto de un símbolo...
    let simbolos: Vec<String> = pistas.iter().map(|p| p.simbolo().to_string()).collect();
    // ...y `join` los pega poniendo un espacio entre ellos.
    simbolos.join(" ")
}

// ---------------------------------------------------------------------
//  EL CUADERNO DEL LADRÓN
// ---------------------------------------------------------------------
/// Los dígitos que ya probaste y NO están en el código.
///
/// `0..10` también es un iterador: los números del 0 al 9.
/// `filter` deja pasar solo los que cumplen la condición de la closure.
fn descartados(codigo: &[u32], probados: &[u32]) -> Vec<u32> {
    (0..10)
        .filter(|digito| probados.contains(digito) && !codigo.contains(digito))
        .collect()
}

/// Las posiciones que ya conoces seguro, por ejemplo: "_ 7 _ 2".
///
/// La closure de `map` USA variables de fuera (`codigo` e `intentos`).
/// Las closures pueden "capturar" lo que tienen alrededor. Las funciones
/// normales (`fn`) no pueden: esa es su gran diferencia.
fn posiciones_seguras(codigo: &[u32], intentos: &[Vec<u32>]) -> String {
    let casillas: Vec<String> = (0..codigo.len())
        .map(|i| {
            // ¿ALGUNO de mis intentos acertó en la posición `i`?
            let acertada = intentos.iter().any(|intento| intento[i] == codigo[i]);
            if acertada {
                codigo[i].to_string()
            } else {
                String::from("_")
            }
        })
        .collect();
    casillas.join(" ")
}

// ---------------------------------------------------------------------
//  LOS TIPOS DE CAJA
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

// ---------------------------------------------------------------------
//  LA FICHA DE CADA GOLPE (para las estadísticas)
// ---------------------------------------------------------------------
struct Golpe {
    nombre: String,
    abierta: bool,
    monedas: u32,
    intentos_usados: u32,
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

// ---------------------------------------------------------------------
//  EL JUEGO
// ---------------------------------------------------------------------
fn main() {
    println!("=== REVIENTACAJAS: el cuaderno del ladrón ===");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");
    println!("Abre TODAS las cajas y ganarás {BONUS_NOCHE_PERFECTA} monedas extra.");

    let noche = [
        TipoCaja::Hucha,
        TipoCaja::Fuerte,
        TipoCaja::Fuerte,
        TipoCaja::Banco,
    ];
    let mut golpes: Vec<Golpe> = Vec::new();

    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("=========== GOLPE {} de {} ===========", numero + 1, noche.len());

        let golpe = asaltar(*tipo);
        // Si no se abrió y gastaste TODOS los intentos, saltó la alarma.
        let salto_la_alarma = !golpe.abierta && golpe.intentos_usados == tipo.intentos();
        golpes.push(golpe);

        if salto_la_alarma {
            println!("  ¡¡RIIIIING!! La policía llega. Se acabó la noche.");
            break;
        }
    }

    mostrar_estadisticas(&golpes, noche.len());
}

fn asaltar(tipo: TipoCaja) -> Golpe {
    let mut todos: Vec<u32> = (0..10).collect();
    todos.shuffle(&mut rand::rng());
    let codigo = todos[0..tipo.digitos()].to_vec();

    // Todos los intentos que hagas en esta caja, para el cuaderno.
    let mut intentos: Vec<Vec<u32>> = Vec::new();

    println!(
        "Una {} de {} dígitos y {} intentos.",
        tipo.nombre(),
        tipo.digitos(),
        tipo.intentos()
    );

    loop {
        // `len()` da un `usize`; `as u32` lo convierte a `u32` para restar.
        let restantes = tipo.intentos() - intentos.len() as u32;
        println!("({restantes} intentos) Escribe {} dígitos:", tipo.digitos());
        let texto = leer_linea();

        match interpretar(&texto, tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                // ¿Estás usando algún dígito que tu cuaderno ya descartó?
                // `concat()` junta todos los intentos en una sola lista.
                let ya_descartados = descartados(&codigo, &intentos.concat());
                let repetidos: Vec<String> = intento
                    .iter()
                    .filter(|d| ya_descartados.contains(d))
                    .map(|d| d.to_string())
                    .collect();
                if !repetidos.is_empty() {
                    println!(
                        "  (Tu cuaderno refunfuña: ¡ya habías descartado el {}!)",
                        repetidos.join(", ")
                    );
                }

                let pistas = calcular_pistas(&codigo, &intento);
                println!("   {texto}  ->  {}", pistas_texto(&pistas));
                intentos.push(intento);

                // `all`: ¿TODAS las pistas son exactas? Entonces se abre.
                if pistas.iter().all(|p| *p == Pista::Exacta) {
                    let usados = intentos.len() as u32;
                    let botin = tipo.botin();
                    let bonus = (tipo.intentos() - usados) * BONUS_POR_INTENTO;
                    println!("  *** ¡CLIC! Botín: {botin} monedas + bonus por rapidez: {bonus} ***");
                    return Golpe {
                        nombre: tipo.nombre().to_string(),
                        abierta: true,
                        monedas: botin + bonus,
                        intentos_usados: usados,
                    };
                }

                if intentos.len() as u32 == tipo.intentos() {
                    println!("  El código era {codigo:?}");
                    return Golpe {
                        nombre: tipo.nombre().to_string(),
                        abierta: false,
                        monedas: 0,
                        intentos_usados: tipo.intentos(),
                    };
                }

                // El cuaderno, actualizado.
                let lista: Vec<String> = descartados(&codigo, &intentos.concat())
                    .iter()
                    .map(|d| d.to_string())
                    .collect();
                println!("  CUADERNO  descartados: [{}]", lista.join(" "));
                println!("            seguros:     {}", posiciones_seguras(&codigo, &intentos));
            }
            Ok(Comando::Huir) => {
                println!("  Huyes por la ventana sin hacer ruido.");
                return Golpe {
                    nombre: tipo.nombre().to_string(),
                    abierta: false,
                    monedas: 0,
                    intentos_usados: intentos.len() as u32,
                };
            }
            Ok(Comando::Ayuda) => println!("  Escribe dígitos distintos, o h para huir."),
            Err(mensaje) => println!("  {mensaje}"),
        }
    }
}

// ---------------------------------------------------------------------
//  LAS ESTADÍSTICAS: aquí los iteradores brillan
// ---------------------------------------------------------------------
fn mostrar_estadisticas(golpes: &[Golpe], cajas_de_la_noche: usize) {
    println!();
    println!("========== RESUMEN DE LA NOCHE ==========");
    for golpe in golpes {
        let estado = if golpe.abierta { "abierta" } else { "sin abrir" };
        println!(
            "  {:<18} {:<10} {:>4} monedas  ({} intentos)",
            golpe.nombre, estado, golpe.monedas, golpe.intentos_usados
        );
    }

    // `map` saca las monedas de cada golpe y `sum` las suma todas.
    let mut total: u32 = golpes.iter().map(|g| g.monedas).sum();

    // `filter` se queda con los golpes abiertos y `count` los cuenta.
    let abiertas = golpes.iter().filter(|g| g.abierta).count();
    println!();
    println!("  Cajas abiertas: {abiertas} de {cajas_de_la_noche}");

    // `max` busca el mayor. Devuelve un Option: la lista podría estar vacía.
    // `Some(mejor) if mejor > 0` es una rama con condición extra (se llama
    // "guarda"): solo vale si hay un valor Y ADEMÁS es mayor que cero.
    match golpes.iter().map(|g| g.monedas).max() {
        Some(mejor) if mejor > 0 => println!("  Mejor golpe: {mejor} monedas"),
        _ => println!("  Mejor golpe: ninguno (¡otra vez será!)"),
    }

    // `any`: ¿ALGUNA caja se abrió al primer intento?
    if golpes.iter().any(|g| g.abierta && g.intentos_usados == 1) {
        println!("  LOGRO: ¡abriste una caja al primer intento!");
    }

    // `all`: ¿TODAS se abrieron? (y además jugaste la noche entera)
    if golpes.len() == cajas_de_la_noche && golpes.iter().all(|g| g.abierta) {
        println!("  ¡¡NOCHE PERFECTA!! +{BONUS_NOCHE_PERFECTA} monedas.");
        total += BONUS_NOCHE_PERFECTA;
    }

    // Una closure guardada en una variable. Se usa como una función:
    // `medalla(total)`. Útil para cosas pequeñas que solo usas aquí.
    let medalla = |monedas: u32| {
        if monedas >= 800 {
            "ORO"
        } else if monedas >= 300 {
            "PLATA"
        } else if monedas > 0 {
            "BRONCE"
        } else {
            "ninguna"
        }
    };

    println!("  Dinero total: {total} monedas · Medalla: {}", medalla(total));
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
//  PRUEBAS: comprueban que la versión con iteradores hace lo mismo
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pistas_con_iteradores() {
        let pistas = calcular_pistas(&[1, 2, 3], &[1, 3, 9]);
        assert_eq!(pistas_texto(&pistas), "# ~ .");
    }

    #[test]
    fn descartados_solo_los_probados_que_no_estan() {
        // Código 1 2 3. Probaste 1, 5 y 7: el 5 y el 7 quedan descartados.
        // El 4 no está en el código, ¡pero no lo has probado! No se sabe.
        assert_eq!(descartados(&[1, 2, 3], &[1, 5, 7]), vec![5, 7]);
    }

    #[test]
    fn posiciones_seguras_recuerda_los_aciertos() {
        let intentos = vec![vec![1, 5, 6], vec![4, 5, 3]];
        assert_eq!(posiciones_seguras(&[1, 2, 3], &intentos), "1 _ 3");
    }
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. En `mostrar_estadisticas`, añade una línea con la MEDIA de monedas
//     por caja abierta. (¡Cuidado con dividir entre cero!)
//
//  2. Añade al cuaderno una línea "en el código:" con los dígitos que
//     SABES que están (los que te dieron `#` o `~`).
//
//  3. Reescribe con iteradores la función `interpretar`... o al menos el
//     trozo que comprueba la longitud. Y al revés: reescribe
//     `posiciones_seguras` con bucles `for`. ¿Cuál te gusta más?
//
//  4. Cambia la closure `medalla` para que haya una medalla "DIAMANTE"
//     a partir de 1500 monedas.
//
//  5. ROMPE ALGO A PROPÓSITO:
//     a) En `calcular_pistas`, borra la línea `.collect()`. Rust dirá
//        "mismatched types": esperaba un `Vec<Pista>` y le das un `Map`.
//        Los iteradores son PEREZOSOS: no hacen nada hasta que alguien
//        les pide el resultado (`collect`, `sum`, `count`...).
//     b) En `pistas_texto`, quita `: Vec<String>` de `let simbolos`.
//        `collect()` sabe juntar en muchas cosas distintas (un Vec, un
//        String...) y ya no sabe cuál quieres: "type annotations needed".
//        Mira el `help:`: te propone escribir el tipo.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Suma las monedas de las abiertas con `filter` + `map` + `sum` y
//     divide entre `abiertas as u32`, pero solo `if abiertas > 0`.
//  2. Copia `descartados` y cambia la condición: probados que SÍ están
//     en el código (`codigo.contains(digito)` sin el `!`).
//  3. Para la longitud: `texto.chars().filter(|c| *c != ' ').count()`.
//  4. Añade un `if monedas >= 1500 { "DIAMANTE" }` delante de los demás:
//     el orden de los `if` importa.
//  5. No hay que arreglar nada: lee los errores y deshaz el cambio.
// =====================================================================
