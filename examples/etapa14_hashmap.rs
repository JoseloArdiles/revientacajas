// =====================================================================
//  ETAPA 14 · La banda y el ranking del hampa (HashMap)
// =====================================================================
//  Juega con:
//
//      cargo run --example etapa14_hashmap
//
//  Y pasa las pruebas con:
//
//      cargo test --example etapa14_hashmap
//
//  LO QUE APRENDES AQUÍ
//    - `HashMap`: una "agenda" que guarda parejas CLAVE -> VALOR.
//    - `insert`, `get`, `contains_key` y `len`.
//    - `entry(...).or_insert(...)`: "dame esta ficha, y si no existe,
//      créala". El truco más usado con HashMap.
//    - Contar cosas con un HashMap.
//    - Un HashMap NO tiene orden: para mostrar un ranking hay que pasarlo
//      a un `Vec` y ordenarlo con `sort_by`.
//    - Repaso de la etapa 13: guardar y cargar el ranking en un archivo.
//
//  NOVEDAD EN EL JUEGO: ¡juega con tu BANDA!
//    Varios ladrones se turnan en el mismo ordenador. Cada uno hace su
//    noche (tres cajas). Al final sale el RANKING DEL HAMPA con la mejor
//    noche de cada ladrón, que se guarda en `ranking_revientacajas.txt`
//    y crece partida tras partida.
//
//  ¿QUÉ ES UN HASHMAP? UNA METÁFORA
//  Un `Vec` es una fila de cajones numerados: 0, 1, 2... Para encontrar
//  a "La Sombra" tendrías que abrirlos todos hasta dar con ella.
//  Un `HashMap` es una AGENDA: buscas por el NOMBRE (la clave) y vas
//  directo a su ficha (el valor). Rápido, aunque haya mil ladrones.
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;
// `HashMap` no viene "de serie": hay que traerlo con `use`.
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

const ARCHIVO_RANKING: &str = "ranking_revientacajas.txt";
const MAXIMO_LADRONES: usize = 4;
const BONUS_POR_INTENTO: u32 = 10;

// ---------------------------------------------------------------------
//  LA FICHA DE CADA LADRÓN EN EL RANKING
// ---------------------------------------------------------------------
#[derive(Debug, PartialEq)]
struct Ficha {
    mejor_noche: u32, // El máximo de monedas que ha conseguido en una noche.
    noches: u32,      // Cuántas noches ha jugado.
}

// El ranking entero es un HashMap:
//     clave: el nombre del ladrón (String)
//     valor: su ficha (Ficha)
//
// Esto escribe `HashMap<String, Ficha>` cada vez es largo, así que le
// damos un nombre corto con `type`. Es solo un apodo: no crea nada nuevo.
type Ranking = HashMap<String, Ficha>;

// ---------------------------------------------------------------------
//  DEL TEXTO AL RANKING Y DEL RANKING AL TEXTO
// ---------------------------------------------------------------------
// En el archivo, cada línea es un ladrón:   nombre;mejor_noche;noches
//
//     La Sombra;840;3
//     El Gato;615;5

/// Convierte el texto del archivo en un Ranking (o explica qué falla).
fn ranking_desde_texto(texto: &str) -> Result<Ranking, String> {
    let mut ranking = Ranking::new(); // Un HashMap vacío.

    // `lines()` recorre el texto línea a línea.
    for (numero, linea) in texto.lines().enumerate() {
        if linea.trim().is_empty() {
            continue; // Ignoramos las líneas en blanco.
        }

        // `split(';')` parte la línea por cada `;`.
        let trozos: Vec<&str> = linea.split(';').collect();
        if trozos.len() != 3 {
            return Err(format!("la línea {} no tiene 3 partes", numero + 1));
        }

        let mejor_noche: u32 = trozos[1]
            .trim()
            .parse()
            .map_err(|_| format!("la línea {} tiene un dinero raro", numero + 1))?;
        let noches: u32 = trozos[2]
            .trim()
            .parse()
            .map_err(|_| format!("la línea {} tiene un número de noches raro", numero + 1))?;

        // `insert(clave, valor)` guarda la pareja en el HashMap.
        // (Si la clave ya existía, sustituye su valor anterior.)
        ranking.insert(trozos[0].to_string(), Ficha { mejor_noche, noches });
    }

    Ok(ranking)
}

/// Convierte el Ranking en el texto que guardaremos en el archivo.
fn ranking_a_texto(ranking: &Ranking) -> String {
    let mut texto = String::new();
    // Recorrer un HashMap da parejas (clave, valor). El orden en que salen
    // es IMPREVISIBLE: no lo elijas tú, y no te fíes de él.
    for (nombre, ficha) in ranking {
        texto.push_str(&format!("{nombre};{};{}\n", ficha.mejor_noche, ficha.noches));
    }
    texto
}

fn cargar_ranking(ruta: &str) -> Result<Ranking, String> {
    if !Path::new(ruta).exists() {
        return Ok(Ranking::new());
    }
    let texto = fs::read_to_string(ruta)
        .map_err(|error| format!("no pude leer '{ruta}': {error}"))?;
    ranking_desde_texto(&texto)
}

fn guardar_ranking(ruta: &str, ranking: &Ranking) -> io::Result<()> {
    fs::write(ruta, ranking_a_texto(ranking))?;
    Ok(())
}

/// Apunta en el ranking la noche de un ladrón. Devuelve `true` si es su
/// nueva mejor marca.
fn apuntar_noche(ranking: &mut Ranking, nombre: &str, monedas: u32) -> bool {
    // `entry(clave)` busca la ficha de ese nombre.
    // `.or_insert(...)` -> si NO existía, la crea con este valor inicial.
    // En los dos casos te devuelve la ficha lista para cambiarla (`&mut`).
    let ficha = ranking.entry(nombre.to_string()).or_insert(Ficha {
        mejor_noche: 0,
        noches: 0,
    });

    ficha.noches += 1;
    if monedas > ficha.mejor_noche {
        ficha.mejor_noche = monedas;
        return true;
    }
    false
}

/// Devuelve los ladrones ordenados de más a menos dinero.
///
/// Un HashMap no tiene orden, así que copiamos sus parejas en un `Vec`
/// (que sí lo tiene) y lo ordenamos.
fn clasificacion(ranking: &Ranking) -> Vec<(&String, &Ficha)> {
    let mut lista: Vec<(&String, &Ficha)> = ranking.iter().collect();
    // `sort_by` ordena usando una closure que compara dos elementos.
    // `b ... cmp(a)` (al revés) = de MAYOR a menor.
    // `then_with`: si empatan en dinero, ordena por nombre (de la A a la Z).
    lista.sort_by(|a, b| {
        b.1.mejor_noche
            .cmp(&a.1.mejor_noche)
            .then_with(|| a.0.cmp(b.0))
    });
    lista
}

// ---------------------------------------------------------------------
//  LOS TIPOS DE CAJA, LAS PISTAS Y LOS COMANDOS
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
    println!("=== REVIENTACAJAS: la banda ===");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    let mut ranking = match cargar_ranking(ARCHIVO_RANKING) {
        Ok(ranking) => ranking,
        Err(mensaje) => {
            println!("(El ranking está estropeado: {mensaje}.)");
            println!("(Empezamos uno nuevo: al final de la noche sustituirá al roto.)");
            Ranking::new()
        }
    };
    // `len()` dice cuántas parejas hay en el HashMap.
    println!("Ladrones en el ranking del hampa: {}", ranking.len());

    let cuantos = preguntar_cuantos();

    // Otro HashMap, solo para esta noche: cuántas cajas de cada tipo ha
    // abierto la banda entera. Clave: el nombre del tipo. Valor: la cuenta.
    let mut abiertas_por_tipo: HashMap<String, u32> = HashMap::new();

    // Los nombres de quienes juegan hoy, en orden de turno.
    let mut banda: Vec<String> = Vec::new();

    for turno in 1..=cuantos {
        println!();
        println!("################ LADRÓN {turno} de {cuantos} ################");
        println!("¿Cómo te llaman en el mundo del hampa?");
        let nombre = leer_linea();
        let nombre = if nombre.is_empty() {
            format!("Ladrón {turno}")
        } else {
            // Un `;` en el nombre estropearía el archivo (¿te acuerdas del
            // reto 3 de la etapa 13?), así que lo cambiamos por una coma.
            nombre.replace(';', ",")
        };

        // `get(&clave)` busca en la agenda. Devuelve un Option:
        //   Some(&ficha) si ese nombre está, None si no está.
        match ranking.get(&nombre) {
            Some(ficha) => println!(
                "¡Hombre, {nombre}! Tu mejor noche: {} monedas. Noches jugadas: {}.",
                ficha.mejor_noche, ficha.noches
            ),
            None => println!("Cara nueva, ¿eh, {nombre}? Bienvenido a la banda."),
        }

        let monedas = jugar_noche(&mut abiertas_por_tipo);
        println!();
        println!("{nombre} termina la noche con {monedas} monedas.");
        if apuntar_noche(&mut ranking, &nombre, monedas) {
            println!("*** ¡Nueva mejor marca para {nombre}! ***");
        }
        banda.push(nombre);
    }

    mostrar_estadisticas(&abiertas_por_tipo);
    mostrar_ranking(&ranking, &banda);

    match guardar_ranking(ARCHIVO_RANKING, &ranking) {
        Ok(()) => println!("Ranking guardado en '{ARCHIVO_RANKING}'."),
        Err(error) => println!("No pude guardar el ranking: {error}"),
    }
}

fn preguntar_cuantos() -> usize {
    loop {
        println!("¿Cuántos ladrones sois esta noche? (1 a {MAXIMO_LADRONES})");
        match leer_linea().parse::<usize>() {
            Ok(numero) if numero >= 1 && numero <= MAXIMO_LADRONES => return numero,
            _ => println!("Eso no es un número de 1 a {MAXIMO_LADRONES}."),
        }
    }
}

/// La noche de UN ladrón. Devuelve cuántas monedas consigue.
fn jugar_noche(abiertas_por_tipo: &mut HashMap<String, u32>) -> u32 {
    let noche = [TipoCaja::Hucha, TipoCaja::Fuerte, TipoCaja::Banco];
    let mut dinero = 0;

    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("======= GOLPE {} de {} · llevas {dinero} monedas =======", numero + 1, noche.len());

        match asaltar(*tipo) {
            Resultado::Abierta(monedas) => {
                dinero += monedas;
                // LA FORMA CLÁSICA DE CONTAR CON UN HASHMAP:
                //   "busca la cuenta de este tipo; si no existe, empieza en 0;
                //    y súmale 1".
                // El `*` delante significa "el número que hay DENTRO", no la
                // referencia que nos devuelve `or_insert`.
                *abiertas_por_tipo.entry(tipo.nombre().to_string()).or_insert(0) += 1;
            }
            Resultado::Huida => println!("  Huyes por la ventana sin hacer ruido."),
            Resultado::Alarma => {
                println!("  ¡¡RIIIIING!! La policía te pilla. Pierdes el botín de esta noche.");
                return 0;
            }
        }
    }
    dinero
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

fn mostrar_estadisticas(abiertas_por_tipo: &HashMap<String, u32>) {
    println!();
    println!("========== LA BANDA ESTA NOCHE ==========");
    if abiertas_por_tipo.is_empty() {
        println!("  Ninguna caja abierta. Mala noche para el gremio.");
        return;
    }
    // Para que salga siempre en el mismo orden, recorremos los tipos en
    // orden y le preguntamos al HashMap por cada uno.
    for tipo in [TipoCaja::Hucha, TipoCaja::Fuerte, TipoCaja::Banco] {
        // `contains_key` responde sí o no: ¿existe esa clave?
        if abiertas_por_tipo.contains_key(tipo.nombre()) {
            println!("  {:<18} abiertas: {}", tipo.nombre(), abiertas_por_tipo[tipo.nombre()]);
        }
    }
}

fn mostrar_ranking(ranking: &Ranking, banda: &[String]) {
    println!();
    println!("=========== RANKING DEL HAMPA ===========");
    // `take(10)` se queda con los 10 primeros como mucho.
    for (puesto, (nombre, ficha)) in clasificacion(ranking).iter().take(10).enumerate() {
        // Marcamos con una flecha a quienes han jugado esta noche.
        let marca = if banda.contains(nombre) { "<-" } else { "" };
        println!(
            "  {:>2}. {:<20} {:>5} monedas  (noches: {}) {marca}",
            puesto + 1,
            nombre,
            ficha.mejor_noche,
            ficha.noches
        );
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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_ladron_nuevo_entra_en_el_ranking() {
        let mut ranking = Ranking::new();
        assert!(apuntar_noche(&mut ranking, "La Sombra", 300));
        assert_eq!(
            ranking.get("La Sombra"),
            Some(&Ficha {
                mejor_noche: 300,
                noches: 1
            })
        );
    }

    #[test]
    fn una_noche_peor_no_borra_la_mejor() {
        let mut ranking = Ranking::new();
        apuntar_noche(&mut ranking, "El Gato", 500);
        // Una noche peor: no es nueva marca (`false`)...
        assert!(!apuntar_noche(&mut ranking, "El Gato", 100));
        // ...pero sí cuenta como noche jugada.
        assert_eq!(ranking["El Gato"].mejor_noche, 500);
        assert_eq!(ranking["El Gato"].noches, 2);
    }

    #[test]
    fn guardar_y_leer_da_lo_mismo() {
        let mut ranking = Ranking::new();
        apuntar_noche(&mut ranking, "La Sombra", 840);
        apuntar_noche(&mut ranking, "El Gato", 615);
        let texto = ranking_a_texto(&ranking);
        // Dos HashMap son iguales si tienen las mismas parejas, en
        // cualquier orden.
        assert_eq!(ranking_desde_texto(&texto), Ok(ranking));
    }

    #[test]
    fn una_linea_rota_es_un_error() {
        assert!(ranking_desde_texto("El Gato;615").is_err());
        assert!(ranking_desde_texto("El Gato;mucho;2").is_err());
    }

    #[test]
    fn la_clasificacion_va_de_mas_a_menos() {
        let mut ranking = Ranking::new();
        apuntar_noche(&mut ranking, "Poco", 10);
        apuntar_noche(&mut ranking, "Mucho", 900);
        apuntar_noche(&mut ranking, "Medio", 300);
        let lista = clasificacion(&ranking);
        assert_eq!(lista[0].0, "Mucho");
        assert_eq!(lista[2].0, "Poco");
    }
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Juega dos veces con el mismo nombre. ¿Te reconoce? Abre
//     `ranking_revientacajas.txt` con el Bloc de notas y mira cómo está
//     guardado. Ejecútalo varias veces: ¿salen las líneas en el mismo
//     orden? (Recuerda: un HashMap no tiene orden.)
//
//  2. Añade a la `Ficha` un campo `total: u32` con TODO el dinero que ha
//     robado ese ladrón sumando todas sus noches. Muéstralo en el ranking.
//
//  3. Cambia `clasificacion` para que, en caso de empate en dinero, gane
//     quien haya jugado MENOS noches.
//
//  4. Añade un comando especial: si alguien se llama "borrar", que se
//     elimine del ranking al ladrón que tú digas.
//
//  5. ROMPE ALGO A PROPÓSITO:
//     a) Borra la línea `use std::collections::HashMap;`. Lee el error:
//        "cannot find type `HashMap` in this scope". Fíjate en el `help:`:
//        ¡te dice exactamente qué `use` tienes que escribir!
//     b) En `apuntar_noche`, cambia `ranking.entry(nombre.to_string())`
//        por `ranking.entry(nombre)`. Lee el error "mismatched types":
//        las claves del ranking son `String` y le has dado un `&str`.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Si no lo encuentras, estará en la carpeta desde la que ejecutas
//     `cargo run`.
//  2. Tienes que tocar: la struct, `apuntar_noche` (`ficha.total += monedas`),
//     `ranking_a_texto`, `ranking_desde_texto` (4 trozos en vez de 3), las
//     pruebas y `mostrar_ranking`.
//  3. Cambia lo que va dentro de `.then_with(|| ...)`: compara
//     `a.1.noches` con `b.1.noches`.
//  4. `ranking.remove(&nombre)` borra una clave y devuelve su valor en
//     un Option (`Some` si existía, `None` si no).
//  5. No hay que arreglar nada: lee los errores y deshaz el cambio.
// =====================================================================
