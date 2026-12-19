// =====================================================================
//  ETAPA 10 · La mochila de herramientas (traits)
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa10_traits
//
//  LO QUE APRENDES AQUÍ
//    - `trait`: una lista de cosas que un tipo PROMETE saber hacer.
//    - `impl Trait for Tipo`: cumplir esa promesa para un tipo concreto.
//    - Métodos "por defecto": vienen ya escritos dentro del trait.
//    - `Box<dyn Trait>`: guardar en una misma lista cosas de tipos
//      distintos, siempre que todas cumplan el mismo trait.
//    - Los traits de la biblioteca estándar: `Display` (para poder
//      escribir un valor con `{}`) y los `#[derive(...)]` que ya usabas.
//
//  NOVEDAD EN EL JUEGO: ¡los RAYOS X!
//    En el mercado negro hay una herramienta nueva: las gafas de rayos X,
//    que te dicen tres dígitos que NO están en el código. Todas las
//    herramientas van ahora a tu MOCHILA y se usan con su tecla.
//
//  ¿QUÉ ES UN TRAIT? UNA METÁFORA
//  Piensa en el carné de conducir. No le importa si conduces un coche
//  rojo o una furgoneta: si tienes el carné, sabes arrancar, frenar y
//  girar. Un trait es ese "carné": dice QUÉ hay que saber hacer, y cada
//  tipo explica CÓMO lo hace él.
//
//  En el juego: el estetoscopio, el silenciador y los rayos X son cosas
//  muy distintas, pero todas son HERRAMIENTAS: tienen nombre, precio,
//  una tecla... y se pueden USAR sobre una caja.
//
//  (Para que el archivo se lea de un tirón, en esta etapa ya no usamos
//  `mod`: todo vuelve a estar en la raíz, como antes de la etapa 9.)
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;
use std::fmt;
use std::io;

const DINERO_INICIAL: u32 = 80;

// ---------------------------------------------------------------------
//  LOS TIPOS DE CAJA
// ---------------------------------------------------------------------
// SORPRESA: `Clone` y `Copy` son TRAITS. `#[derive(...)]` le pide a
// Rust que escriba él solo el `impl` de esos traits por nosotros.
#[derive(Clone, Copy)]
enum TipoCaja {
    Hucha,
    Fuerte,
    Banco,
}

impl TipoCaja {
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
//  UN TRAIT DE LA BIBLIOTECA ESTÁNDAR: `Display`
// ---------------------------------------------------------------------
// `println!("{tipo}")` solo funciona con tipos que implementan el trait
// `fmt::Display` ("se puede mostrar"). Los números y los textos ya lo
// traen. Nuestro `TipoCaja` no... ¡así que se lo enseñamos!
//
// El trait `Display` exige UNA función, `fmt`, con esta forma exacta.
// No hace falta entender cada pieza: copia la forma y cambia lo de dentro.
// `write!` funciona como `println!`, pero escribe en `f`.
impl fmt::Display for TipoCaja {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let nombre = match self {
            TipoCaja::Hucha => "hucha",
            TipoCaja::Fuerte => "caja fuerte",
            TipoCaja::Banco => "cámara del banco",
        };
        write!(f, "{nombre}")
    }
}

// ---------------------------------------------------------------------
//  LA CAJA
// ---------------------------------------------------------------------
struct Caja {
    codigo: Vec<u32>,
    intentos_restantes: u32,
}

impl Caja {
    fn nueva(tipo: TipoCaja) -> Caja {
        let mut todos: Vec<u32> = (0..10).collect();
        todos.shuffle(&mut rand::rng());
        Caja {
            codigo: todos[0..tipo.digitos()].to_vec(),
            intentos_restantes: tipo.intentos(),
        }
    }

    fn codigo_texto(&self) -> String {
        let mut texto = String::new();
        for digito in &self.codigo {
            texto.push_str(&digito.to_string());
        }
        texto
    }
}

// ---------------------------------------------------------------------
//  EL TRAIT `Herramienta`: lo que toda herramienta promete saber hacer
// ---------------------------------------------------------------------
// Dentro de un trait escribimos solo la "firma" de cada función (su
// nombre, lo que recibe y lo que devuelve), terminada en `;`.
// Cada herramienta tendrá que escribir el cuerpo `{ ... }` a su manera.
trait Herramienta {
    fn nombre(&self) -> &str;
    fn tecla(&self) -> char;
    fn precio(&self) -> u32;
    fn descripcion(&self) -> &str;

    /// Usar la herramienta sobre una caja (puede cambiarla: `&mut`).
    fn usar(&self, caja: &mut Caja);

    /// MÉTODO POR DEFECTO: este sí trae cuerpo. Todas las herramientas lo
    /// reciben GRATIS, sin escribirlo. Fíjate en que puede llamar a los
    /// otros métodos del trait aunque aún no sepa cómo los hará cada una.
    fn ficha(&self) -> String {
        format!(
            "[{}] {} ..... {} monedas  ({})",
            self.tecla(),
            self.nombre(),
            self.precio(),
            self.descripcion()
        )
    }
}

// ---------------------------------------------------------------------
//  LAS HERRAMIENTAS
// ---------------------------------------------------------------------
// Una struct sin campos, terminada en `;`. No necesita guardar ningún
// dato: lo importante es lo que SABE HACER. Se crea escribiendo su
// nombre sin más: `Estetoscopio`.
struct Estetoscopio;

// `impl Herramienta for Estetoscopio` se lee:
//   "así es como el Estetoscopio cumple la promesa de ser Herramienta".
// Hay que escribir TODOS los métodos del trait que no tienen cuerpo.
impl Herramienta for Estetoscopio {
    fn nombre(&self) -> &str {
        "estetoscopio"
    }

    fn tecla(&self) -> char {
        'e'
    }

    fn precio(&self) -> u32 {
        40
    }

    fn descripcion(&self) -> &str {
        "revela un dígito y su posición"
    }

    fn usar(&self, caja: &mut Caja) {
        let posicion = rand::rng().random_range(0..caja.codigo.len());
        println!(
            "  Apoyas el estetoscopio... clic, clic... ¡La posición {} es un {}!",
            posicion + 1,
            caja.codigo[posicion]
        );
    }
}

struct Silenciador;

impl Herramienta for Silenciador {
    fn nombre(&self) -> &str {
        "silenciador"
    }

    fn tecla(&self) -> char {
        's'
    }

    fn precio(&self) -> u32 {
        30
    }

    fn descripcion(&self) -> &str {
        "+3 intentos antes de la alarma"
    }

    fn usar(&self, caja: &mut Caja) {
        caja.intentos_restantes += 3;
        println!(
            "  Cortas un cable de la alarma. Ahora tienes {} intentos.",
            caja.intentos_restantes
        );
    }
}

struct RayosX;

impl Herramienta for RayosX {
    fn nombre(&self) -> &str {
        "gafas de rayos X"
    }

    fn tecla(&self) -> char {
        'r'
    }

    fn precio(&self) -> u32 {
        25
    }

    fn descripcion(&self) -> &str {
        "descarta tres dígitos que NO están"
    }

    fn usar(&self, caja: &mut Caja) {
        // Apuntamos todos los dígitos que NO están en el código...
        let mut ausentes = Vec::new();
        for digito in 0..10 {
            if !caja.codigo.contains(&digito) {
                ausentes.push(digito);
            }
        }
        // ...los barajamos y enseñamos tres. (Siempre hay al menos cinco
        // ausentes, porque el código más largo tiene cinco dígitos.)
        ausentes.shuffle(&mut rand::rng());
        println!(
            "  Te pones las gafas... ¡El {}, el {} y el {} NO están en el código!",
            ausentes[0], ausentes[1], ausentes[2]
        );
    }
}

// ---------------------------------------------------------------------
//  EL CATÁLOGO: una lista con herramientas de TIPOS DISTINTOS
// ---------------------------------------------------------------------
// Un `Vec` solo guarda cosas del MISMO tipo. Pero Estetoscopio,
// Silenciador y RayosX son tres tipos diferentes... ¿Cómo los juntamos?
//
//   `dyn Herramienta`  = "cualquier cosa que cumpla el trait Herramienta".
//   `Box<...>`         = la metemos en una caja (en la memoria). Así
//                        todas ocupan lo mismo dentro del Vec, aunque
//                        por dentro sean distintas.
//
// Resultado: `Vec<Box<dyn Herramienta>>` = "una lista de herramientas,
// cada una de la clase que sea".
fn catalogo() -> Vec<Box<dyn Herramienta>> {
    vec![Box::new(Estetoscopio), Box::new(Silenciador), Box::new(RayosX)]
}

/// Busca en una lista la herramienta cuya tecla es lo que escribió el
/// jugador. Devuelve su posición (`Some`) o `None` si no está.
fn buscar(lista: &[Box<dyn Herramienta>], texto: &str) -> Option<usize> {
    for i in 0..lista.len() {
        // No sabemos qué herramienta es, pero SABEMOS que tiene `tecla()`,
        // porque todas cumplen el trait. Esa es la magia.
        // (`to_string()` convierte la letra `'e'` en el texto `"e"`.)
        if texto == lista[i].tecla().to_string() {
            return Some(i);
        }
    }
    None
}

// ---------------------------------------------------------------------
//  EL JUGADOR Y SU MOCHILA
// ---------------------------------------------------------------------
struct Jugador {
    dinero: u32,
    mochila: Vec<Box<dyn Herramienta>>,
}

impl Jugador {
    fn mostrar(&self) {
        let mut contenido = String::new();
        for herramienta in &self.mochila {
            contenido.push_str(&format!(" [{}] {}", herramienta.tecla(), herramienta.nombre()));
        }
        if contenido.is_empty() {
            contenido = String::from(" (vacía)");
        }
        println!("[ {} monedas | mochila:{contenido} ]", self.dinero);
    }
}

fn visitar_tienda(jugador: &mut Jugador) {
    loop {
        println!();
        println!("------------- MERCADO NEGRO -------------");
        println!("Tienes {} monedas.", jugador.dinero);
        // Recorremos el catálogo y cada herramienta escribe su ficha.
        // `ficha()` es el método POR DEFECTO: ninguna lo escribió.
        for herramienta in catalogo() {
            println!("  {}", herramienta.ficha());
        }
        println!("  Escribe la tecla de lo que quieras comprar, o Enter para salir.");

        let texto = leer_linea();
        if texto.is_empty() {
            return;
        }

        // Cada vuelta creamos un escaparate nuevo. Si compras, SACAMOS la
        // herramienta del escaparate con `remove` y la metemos en la mochila.
        let mut escaparate = catalogo();
        match buscar(&escaparate, &texto) {
            Some(i) => {
                let precio = escaparate[i].precio();
                if jugador.dinero < precio {
                    println!("No te llega: cuesta {precio} y tienes {} monedas.", jugador.dinero);
                } else {
                    jugador.dinero -= precio;
                    let herramienta = escaparate.remove(i);
                    println!("Compras: {}.", herramienta.nombre());
                    jugador.mochila.push(herramienta);
                }
            }
            None => println!("El vendedor te mira raro. Usa una de las teclas de la lista."),
        }
    }
}

// ---------------------------------------------------------------------
//  COMANDOS
// ---------------------------------------------------------------------
enum Comando {
    Probar(Vec<u32>),
    Usar(String), // La tecla de la herramienta que quiere usar.
    Huir,
    Ayuda,
}

fn interpretar(texto: &str, longitud: usize) -> Result<Comando, String> {
    match texto {
        "h" | "huir" => return Ok(Comando::Huir),
        "?" | "ayuda" => return Ok(Comando::Ayuda),
        _ => {}
    }

    // ¿Es la tecla de alguna herramienta? Se lo preguntamos al catálogo.
    // Si mañana añades una herramienta nueva al catálogo, este código la
    // entenderá sin tocar nada aquí.
    if buscar(&catalogo(), texto).is_some() {
        return Ok(Comando::Usar(texto.to_string()));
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
    println!("=== REVIENTACAJAS: la mochila de herramientas ===");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    let noche = [
        TipoCaja::Hucha,
        TipoCaja::Fuerte,
        TipoCaja::Fuerte,
        TipoCaja::Banco,
    ];
    let mut jugador = Jugador {
        dinero: DINERO_INICIAL,
        mochila: Vec::new(),
    };

    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("=========== GOLPE {} de {} ===========", numero + 1, noche.len());
        jugador.mostrar();
        visitar_tienda(&mut jugador);

        match asaltar(&mut jugador, *tipo) {
            Resultado::Abierta(botin) => {
                // ¡`{tipo}` funciona gracias a nuestro `impl fmt::Display`!
                println!("  *** ¡CLIC! La {tipo} se abre: {botin} monedas. ***");
                jugador.dinero += botin;
            }
            Resultado::Huida => println!("  Huyes por la ventana sin hacer ruido."),
            Resultado::Alarma => {
                println!("  ¡¡RIIIIING!! La policía llega. Se acabó la noche.");
                break;
            }
        }
    }

    println!();
    println!("Final de la noche. Dinero total: {} monedas.", jugador.dinero);
}

fn asaltar(jugador: &mut Jugador, tipo: TipoCaja) -> Resultado {
    let mut caja = Caja::nueva(tipo);
    println!();
    println!(
        "Una {tipo} de {} dígitos y {} intentos.",
        tipo.digitos(),
        caja.intentos_restantes
    );

    loop {
        println!();
        jugador.mostrar();
        println!(
            "({} intentos) Escribe {} dígitos, la tecla de una herramienta, h = huir o ? = ayuda",
            caja.intentos_restantes,
            tipo.digitos()
        );

        match interpretar(&leer_linea(), tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                caja.intentos_restantes -= 1;
                println!("   ->  {}", calcular_pistas(&caja.codigo, &intento));
                if intento == caja.codigo {
                    return Resultado::Abierta(tipo.botin());
                }
                if caja.intentos_restantes == 0 {
                    println!("  El código era {}.", caja.codigo_texto());
                    return Resultado::Alarma;
                }
            }
            Ok(Comando::Usar(tecla)) => match buscar(&jugador.mochila, &tecla) {
                Some(i) => {
                    // La sacamos de la mochila (se gasta al usarla) y la usamos.
                    // No sabemos QUÉ herramienta es: solo que sabe `usar`.
                    let herramienta = jugador.mochila.remove(i);
                    herramienta.usar(&mut caja);
                }
                None => println!("  No llevas esa herramienta. Se compran en el mercado negro."),
            },
            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Ayuda) => {
                println!("  Escribe dígitos distintos. Herramientas:");
                for herramienta in catalogo() {
                    println!("    {}", herramienta.ficha());
                }
            }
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
//  1. Cambia el precio y la descripción de los rayos X. Fíjate en que
//     la tienda y la ayuda se actualizan solas: las dos usan `ficha()`.
//
//  2. Crea una herramienta nueva: la LUPA (tecla 'l', 15 monedas), que
//     dice cuántos dígitos PARES tiene el código. Solo tienes que crear
//     la struct, escribir su `impl Herramienta for Lupa` y añadirla al
//     catálogo. ¡La tienda y los comandos la entenderán solos!
//
//  3. A los rayos X les gusta presumir: haz que SU ficha diga
//     "¡OFERTA!" al final, sin cambiar la de las demás herramientas.
//
//  4. El estetoscopio a veces te dice una posición que ya conocías.
//     Haz que nunca repita posición dentro de la misma caja.
//
//  5. ROMPE ALGO A PROPÓSITO:
//     a) En `impl Herramienta for RayosX`, borra la función `precio`
//        entera. Lee el error E0046: "not all trait items implemented,
//        missing: `precio`". El trait es una promesa, y Rust no te deja
//        romperla a medias.
//     b) Borra el bloque `impl fmt::Display for TipoCaja` entero. Ahora
//        `{tipo}` falla: "`TipoCaja` doesn't implement `std::fmt::Display`".
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Busca `impl Herramienta for RayosX` y cambia lo que devuelven
//     `precio` y `descripcion`.
//  2. Copia el bloque de `RayosX` entero y cámbiale el nombre. En `usar`,
//     cuenta con un `for digito in &caja.codigo` y un contador que sube
//     cuando `digito % 2 == 0` (el resto de dividir entre 2 es cero).
//  3. Si escribes `fn ficha(&self) -> String { ... }` DENTRO de
//     `impl Herramienta for RayosX`, sustituye al método por defecto
//     solo para los rayos X.
//  4. Añade a `Caja` un campo `escuchadas: Vec<usize>`. En `usar`, elige
//     posiciones al azar en un `loop` hasta dar con una que no esté en
//     la lista. ¡Cuidado si ya las conoces todas! (`usar` recibe la caja
//     con `&mut`, así que puede apuntar cosas en ella.)
//  5. No hay que arreglar nada: lee los errores y deshaz el cambio.
// =====================================================================
