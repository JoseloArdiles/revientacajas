// =====================================================================
//  ETAPA 9 · El mercado negro (módulos: mod, pub y use)
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa09_modulos
//
//  LO QUE APRENDES AQUÍ
//    - `mod`: repartir el código en MÓDULOS (cajones con nombre).
//    - `pub`: decidir qué se ve desde fuera del cajón y qué no.
//    - `use`: traer un nombre de otro módulo para no escribirlo entero.
//    - `crate::`: el camino que empieza en la "raíz" del programa.
//    - Por qué ESCONDER datos (privacidad) evita trampas y errores.
//
//  NOVEDAD EN EL JUEGO: ¡abre el MERCADO NEGRO!
//    Antes de cada golpe puedes comprar estetoscopios (revelan un
//    dígito) y silenciadores (dan intentos extra). Durante el golpe los
//    usas con las teclas `e` y `s`.
//
//  EL PROGRAMA YA ES LARGO...
//  ...y cuando un programa crece, hay que ordenarlo. Piensa en una
//  cómoda con cajones: uno para los calcetines, otro para las camisetas.
//  En Rust, cada cajón es un MÓDULO.
//
//  Aquí todos los módulos están en este mismo archivo, uno detrás de
//  otro, para que los veas juntos. En el juego completo (`src/`) cada
//  módulo vive en su propio archivo, pero la idea es exactamente la misma.
// =====================================================================

// ---------------------------------------------------------------------
//  MÓDULO `ajustes`: los números del juego
// ---------------------------------------------------------------------
// `mod nombre { ... }` crea un módulo. Todo lo que hay dentro de las
// llaves le pertenece.
//
// REGLA DE ORO: dentro de un módulo, todo es PRIVADO por defecto.
// Solo lo ve el propio módulo. Para que se pueda usar desde fuera hay que
// marcarlo con `pub` (de "público").
mod ajustes {
    pub const DINERO_INICIAL: u32 = 60;
    pub const PRECIO_ESTETOSCOPIO: u32 = 40;
    pub const PRECIO_SILENCIADOR: u32 = 30;
    pub const INTENTOS_SILENCIADOR: u32 = 3;
}

// ---------------------------------------------------------------------
//  MÓDULO `entrada`: leer del teclado
// ---------------------------------------------------------------------
mod entrada {
    // Cada módulo tiene sus propios `use`. Este `io` solo existe aquí dentro.
    use std::io;

    /// Lee una línea del teclado, ya sin espacios ni salto de línea.
    /// Es `pub` porque la usan otros módulos (la tienda y el golpe).
    pub fn leer_linea() -> String {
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
}

// ---------------------------------------------------------------------
//  MÓDULO `caja`: la caja fuerte y su código secreto
// ---------------------------------------------------------------------
mod caja {
    use rand::Rng;
    use rand::seq::SliceRandom;

    // Un `enum` público: al ponerle `pub`, todas sus opciones son públicas.
    #[derive(Clone, Copy)]
    pub enum TipoCaja {
        Hucha,
        Fuerte,
        Banco,
    }

    // Los métodos también necesitan `pub` para usarse desde fuera.
    impl TipoCaja {
        pub fn nombre(&self) -> &str {
            match self {
                TipoCaja::Hucha => "hucha",
                TipoCaja::Fuerte => "caja fuerte",
                TipoCaja::Banco => "cámara del banco",
            }
        }

        pub fn digitos(&self) -> usize {
            match self {
                TipoCaja::Hucha => 3,
                TipoCaja::Fuerte => 4,
                TipoCaja::Banco => 5,
            }
        }

        pub fn intentos(&self) -> u32 {
            match self {
                TipoCaja::Hucha => 6,
                TipoCaja::Fuerte => 7,
                TipoCaja::Banco => 8,
            }
        }

        pub fn botin(&self) -> u32 {
            let mut rng = rand::rng();
            match self {
                TipoCaja::Hucha => rng.random_range(40..=80),
                TipoCaja::Fuerte => rng.random_range(120..=200),
                TipoCaja::Banco => rng.random_range(400..=600),
            }
        }
    }

    /// La caja fuerte.
    ///
    /// ¡Fíjate bien! La struct es `pub`, pero el campo `codigo` NO lo es.
    /// Desde fuera de este módulo NADIE puede leer el código secreto,
    /// ni siquiera tú desde `main`. Solo los métodos de aquí dentro pueden
    /// tocarlo. Así es imposible hacer trampa "sin querer".
    ///
    /// `intentos_restantes` sí es `pub`: el silenciador necesita cambiarlo.
    pub struct Caja {
        codigo: Vec<u32>,
        historial: Vec<String>,
        pub intentos_restantes: u32,
    }

    impl Caja {
        pub fn nueva(tipo: TipoCaja) -> Caja {
            let mut todos: Vec<u32> = (0..10).collect();
            todos.shuffle(&mut rand::rng());
            Caja {
                codigo: todos[0..tipo.digitos()].to_vec(),
                historial: Vec::new(),
                intentos_restantes: tipo.intentos(),
            }
        }

        /// Gasta un intento, lo apunta en el historial y dice si se abre.
        pub fn probar(&mut self, intento: &[u32]) -> bool {
            self.intentos_restantes -= 1;

            let mut linea = String::new();
            for digito in intento {
                linea.push_str(&digito.to_string());
            }
            linea.push_str("  ->  ");
            linea.push_str(&calcular_pistas(&self.codigo, intento));
            self.historial.push(linea);

            intento == self.codigo
        }

        pub fn mostrar(&self) {
            for (numero, linea) in self.historial.iter().enumerate() {
                println!("    {}. {linea}", numero + 1);
            }
        }

        /// El estetoscopio: elige una posición al azar y dice qué dígito hay.
        ///
        /// Devuelve DOS valores a la vez dentro de paréntesis: `(usize, u32)`.
        /// Eso se llama TUPLA. Quien la recibe puede separarla así:
        ///     let (posicion, digito) = caja.escuchar();
        pub fn escuchar(&self) -> (usize, u32) {
            let posicion = rand::rng().random_range(0..self.codigo.len());
            (posicion, self.codigo[posicion])
        }

        /// El código como texto, para enseñarlo cuando salta la alarma.
        /// Fuera del módulo no se puede leer `codigo`, pero esta función
        /// pública sí puede (está DENTRO del módulo) y decide qué enseñar.
        pub fn codigo_texto(&self) -> String {
            let mut texto = String::new();
            for digito in &self.codigo {
                texto.push_str(&digito.to_string());
            }
            texto
        }
    }

    // Esta función NO es `pub`: es un detalle interno del módulo `caja`.
    // Desde `main` no se puede llamar. A nadie de fuera le importa CÓMO se
    // calculan las pistas: solo usan `probar`.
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
}

// ---------------------------------------------------------------------
//  MÓDULO `jugador`: el ladrón (tú)
// ---------------------------------------------------------------------
mod jugador {
    // `crate` significa "la raíz de este programa". Así que
    // `crate::ajustes::DINERO_INICIAL` se lee:
    //   "desde la raíz, entra en el módulo ajustes y coge DINERO_INICIAL".
    // Es como la ruta de una carpeta: raíz/ajustes/DINERO_INICIAL.
    use crate::ajustes::DINERO_INICIAL;

    // Aquí todos los campos son `pub` porque la tienda y el golpe
    // necesitan leerlos y cambiarlos.
    pub struct Jugador {
        pub dinero: u32,
        pub estetoscopios: u32,
        pub silenciadores: u32,
    }

    impl Jugador {
        pub fn nuevo() -> Jugador {
            Jugador {
                dinero: DINERO_INICIAL,
                estetoscopios: 0,
                silenciadores: 0,
            }
        }

        /// Intenta pagar. Si no te llega, NO toca el dinero y explica por qué.
        /// `Ok(())` significa "todo bien" (los paréntesis vacíos son "nada").
        pub fn pagar(&mut self, precio: u32) -> Result<(), String> {
            if self.dinero < precio {
                return Err(format!(
                    "No te llega: cuesta {precio} y tienes {} monedas.",
                    self.dinero
                ));
            }
            self.dinero -= precio;
            Ok(())
        }

        pub fn mostrar(&self) {
            println!(
                "[ {} monedas | estetoscopios: {} | silenciadores: {} ]",
                self.dinero, self.estetoscopios, self.silenciadores
            );
        }
    }
}

// ---------------------------------------------------------------------
//  MÓDULO `tienda`: el mercado negro
// ---------------------------------------------------------------------
mod tienda {
    // Con llaves `{ }` traes varios nombres del mismo módulo de una vez.
    use crate::ajustes::{INTENTOS_SILENCIADOR, PRECIO_ESTETOSCOPIO, PRECIO_SILENCIADOR};
    use crate::entrada::leer_linea;
    use crate::jugador::Jugador;

    /// Abre la tienda hasta que el jugador pulse Enter.
    pub fn visitar(jugador: &mut Jugador) {
        loop {
            println!();
            println!("------------- MERCADO NEGRO -------------");
            println!("Tienes {} monedas.", jugador.dinero);
            println!("  1) Estetoscopio .... {PRECIO_ESTETOSCOPIO} monedas  (revela un dígito)");
            println!(
                "  2) Silenciador ..... {PRECIO_SILENCIADOR} monedas  (+{INTENTOS_SILENCIADOR} intentos)"
            );
            println!("  Enter) Salir a por la caja");

            // Gracias al `use` de arriba escribimos `leer_linea()` y no
            // `crate::entrada::leer_linea()`. Es lo mismo, pero más corto.
            match leer_linea().as_str() {
                "1" => match jugador.pagar(PRECIO_ESTETOSCOPIO) {
                    Ok(()) => {
                        jugador.estetoscopios += 1;
                        println!("Compras un estetoscopio. Tienes {}.", jugador.estetoscopios);
                    }
                    Err(mensaje) => println!("{mensaje}"),
                },
                "2" => match jugador.pagar(PRECIO_SILENCIADOR) {
                    Ok(()) => {
                        jugador.silenciadores += 1;
                        println!("Compras un silenciador. Tienes {}.", jugador.silenciadores);
                    }
                    Err(mensaje) => println!("{mensaje}"),
                },
                "" => break,
                _ => println!("El vendedor te mira raro. Escribe 1, 2 o pulsa Enter."),
            }
        }
    }
}

// ---------------------------------------------------------------------
//  MÓDULO `comandos`: entender lo que escribe el jugador
// ---------------------------------------------------------------------
mod comandos {
    pub enum Comando {
        Probar(Vec<u32>),
        Estetoscopio,
        Silenciador,
        Huir,
        Ayuda,
    }

    pub fn interpretar(texto: &str, longitud: usize) -> Result<Comando, String> {
        match texto {
            "e" => return Ok(Comando::Estetoscopio),
            "s" => return Ok(Comando::Silenciador),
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
}

// =====================================================================
//  LA RAÍZ DEL PROGRAMA: aquí está `main`
// =====================================================================
// Todo lo que está fuera de los `mod { }` pertenece a la raíz (`crate`).
// Estos `use` traen nombres de los módulos de arriba. Sin ellos habría
// que escribir `caja::Caja`, `jugador::Jugador`... cada vez.
use ajustes::INTENTOS_SILENCIADOR;
use caja::{Caja, TipoCaja};
use comandos::Comando;
use jugador::Jugador;

enum Resultado {
    Abierta(u32),
    Alarma,
    Huida,
}

fn main() {
    println!("=== REVIENTACAJAS: el mercado negro ===");
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    let noche = [
        TipoCaja::Hucha,
        TipoCaja::Fuerte,
        TipoCaja::Fuerte,
        TipoCaja::Banco,
    ];
    let mut jugador = Jugador::nuevo();

    for (numero, tipo) in noche.iter().enumerate() {
        println!();
        println!("=========== GOLPE {} de {} ===========", numero + 1, noche.len());
        jugador.mostrar();

        // Sin `use`, llamamos a la función con su "apellido": `tienda::`.
        tienda::visitar(&mut jugador);

        match asaltar(&mut jugador, *tipo) {
            Resultado::Abierta(botin) => {
                println!("  *** ¡CLIC! Te llevas {botin} monedas. ***");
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

/// El golpe a una caja. Necesita al jugador (`&mut`) porque gasta herramientas.
fn asaltar(jugador: &mut Jugador, tipo: TipoCaja) -> Resultado {
    let mut caja = Caja::nueva(tipo);
    println!();
    println!(
        "Una {} de {} dígitos y {} intentos.",
        tipo.nombre(),
        tipo.digitos(),
        caja.intentos_restantes
    );

    loop {
        println!(
            "({} intentos) Escribe {} dígitos  (e = estetoscopio x{}, s = silenciador x{}, h = huir, ? = ayuda)",
            caja.intentos_restantes,
            tipo.digitos(),
            jugador.estetoscopios,
            jugador.silenciadores
        );

        match comandos::interpretar(&entrada::leer_linea(), tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                let abierta = caja.probar(&intento);
                caja.mostrar();
                if abierta {
                    return Resultado::Abierta(tipo.botin());
                }
                if caja.intentos_restantes == 0 {
                    println!("  El código era {}.", caja.codigo_texto());
                    return Resultado::Alarma;
                }
            }
            Ok(Comando::Estetoscopio) => {
                if jugador.estetoscopios == 0 {
                    println!("  No tienes estetoscopios. Se compran en el mercado negro.");
                } else {
                    jugador.estetoscopios -= 1;
                    // Separamos la tupla en dos variables a la vez.
                    let (posicion, digito) = caja.escuchar();
                    println!(
                        "  Apoyas el estetoscopio... clic, clic... ¡La posición {} es un {digito}!",
                        posicion + 1
                    );
                }
            }
            Ok(Comando::Silenciador) => {
                if jugador.silenciadores == 0 {
                    println!("  No tienes silenciadores. Se compran en el mercado negro.");
                } else {
                    jugador.silenciadores -= 1;
                    caja.intentos_restantes += INTENTOS_SILENCIADOR;
                    println!(
                        "  Cortas un cable de la alarma. Ahora tienes {} intentos.",
                        caja.intentos_restantes
                    );
                }
            }
            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Ayuda) => {
                println!("  Escribe dígitos distintos. e = estetoscopio, s = silenciador, h = huir.")
            }
            Err(mensaje) => println!("  {mensaje}"),
        }
    }
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Cambia los precios de la tienda y el dinero inicial. Fíjate en que
//     todo está en UN solo sitio: el módulo `ajustes`.
//
//  2. Crea un módulo nuevo `mod pantalla` con una función
//     `pub fn titulo()` que imprima un título bonito. Llámala al
//     principio de `main`.
//
//  3. Añade al jugador un campo `cajas_abiertas` y muéstralo en
//     `Jugador::mostrar`. Súmale 1 cada vez que abras una caja.
//
//  4. ROMPE ALGO A PROPÓSITO (privacidad):
//     a) Intenta hacer trampa: en `asaltar`, justo después de crear la
//        caja, escribe  `println!("{:?}", caja.codigo);`
//        Rust se negará: "field `codigo` of struct `Caja` is private"
//        (el campo `codigo` es privado). ¡El módulo protege su secreto!
//     b) Quita el `pub` de `pub fn leer_linea`. Lee el error:
//        "function `leer_linea` is private". Fíjate en que te dice
//        DÓNDE la intentaste usar y DÓNDE está definida.
//
//  5. Abre `src/main.rs` y busca las líneas `mod caja;`, `mod tienda;`...
//     Terminan en punto y coma en vez de llaves: eso le dice a Rust
//     "el contenido de este módulo está en el archivo src/caja.rs".
//     Compara `src/tienda.rs` con el módulo `tienda` de esta etapa.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Solo tienes que tocar las líneas `pub const` del principio.
//  2. Copia la forma del módulo `entrada`: `mod pantalla { pub fn ... }`.
//     Desde `main` se llama con apellido: `pantalla::titulo();`.
//  3. Son tres sitios: el campo en la struct (con `pub`), su valor
//     inicial en `Jugador::nuevo` y el `+= 1` en la rama `Abierta` de `main`.
//  4. No hay nada que arreglar: solo lee el error y deja el código como
//     estaba. Si quieres ver el código "legalmente", usa `codigo_texto()`.
//  5. No hay que programar nada: solo comparar. ¿Qué `use` tiene cada uno?
// =====================================================================
