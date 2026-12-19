// =====================================================================
//  ETAPA 7 · La caja como objeto (struct, impl y préstamos)
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa07_struct_caja
//
//  LO QUE APRENDES AQUÍ
//    - `struct`: agrupar varios datos en una "ficha" con nombre.
//    - `impl`: darle MÉTODOS (funciones propias) a esa ficha.
//    - La idea más famosa de Rust: PROPIEDAD y PRÉSTAMOS.
//
//  PROPIEDAD Y PRÉSTAMOS, CON UNA METÁFORA
//  Imagina que la caja fuerte es un objeto físico:
//
//    caja        -> Te DOY la caja. Ahora es tuya; yo ya no la tengo.
//    &caja       -> Te PRESTO la caja para que la MIRES. Me la devuelves.
//                   Muchas personas pueden mirarla a la vez.
//    &mut caja   -> Te PRESTO la caja y puedes TOCARLA (cambiarla).
//                   Mientras la tienes tú, nadie más puede ni mirarla.
//
//  Estas reglas las comprueba el compilador ANTES de ejecutar el juego.
//  Gracias a ellas, en Rust es casi imposible que dos partes del
//  programa estropeen el mismo dato a la vez.
// =====================================================================

use rand::seq::SliceRandom;
use std::io;

// ---------------------------------------------------------------------
//  LA FICHA DE LA CAJA
// ---------------------------------------------------------------------
struct Caja {
    codigo: Vec<u32>,
    intentos_restantes: u32,
    historial: Vec<String>, // Cada intento, ya con sus pistas, como texto.
}

// `impl Caja` = "estas son las cosas que sabe hacer una Caja".
impl Caja {
    /// Crea una caja nueva. No recibe `self` porque la caja aún no existe.
    /// Se llama así:  `Caja::nueva(4, 7)`
    fn nueva(longitud: usize, intentos: u32) -> Caja {
        let mut todos: Vec<u32> = (0..10).collect();
        todos.shuffle(&mut rand::rng());

        Caja {
            codigo: todos[0..longitud].to_vec(),
            intentos_restantes: intentos,
            historial: Vec::new(),
        }
    }

    /// `&self`: solo necesito MIRAR la caja.
    /// Se llama así:  `caja.longitud()`
    fn longitud(&self) -> usize {
        self.codigo.len()
    }

    /// `&mut self`: necesito CAMBIAR la caja (gastar un intento y
    /// apuntarlo en el historial). Devuelve `true` si se abre.
    ///
    /// `&[u32]` es una "porción": una vista prestada de una lista.
    /// Es como `&Vec<u32>` pero más flexible. Te lo encontrarás mucho.
    fn probar(&mut self, intento: &[u32]) -> bool {
        self.intentos_restantes -= 1;

        let mut linea = String::new();
        for i in 0..self.codigo.len() {
            linea.push_str(&format!("{}", intento[i]));
        }
        linea.push_str("  ->  ");
        for i in 0..self.codigo.len() {
            if intento[i] == self.codigo[i] {
                linea.push_str("# ");
            } else if self.codigo.contains(&intento[i]) {
                linea.push_str("~ ");
            } else {
                linea.push_str(". ");
            }
        }
        self.historial.push(linea);

        intento == self.codigo
    }

    /// Muestra todo el historial. Solo mira: `&self`.
    fn mostrar(&self) {
        println!();
        println!("--- Caja de {} dígitos · intentos restantes: {} ---", self.longitud(), self.intentos_restantes);
        for (numero, linea) in self.historial.iter().enumerate() {
            println!("  {}. {linea}", numero + 1);
        }
    }

    fn esta_bloqueada(&self) -> bool {
        self.intentos_restantes == 0
    }
}

// ---------------------------------------------------------------------
//  EL JUEGO
// ---------------------------------------------------------------------
fn main() {
    // `mut` porque vamos a modificar la caja al probar combinaciones.
    let mut caja = Caja::nueva(4, 7);

    println!("Una caja fuerte con un código de {} dígitos distintos.", caja.longitud());
    println!("Pistas:  # = correcto   ~ = en otro sitio   . = no está");

    loop {
        caja.mostrar();
        println!("Escribe {} dígitos:", caja.longitud());

        let intento = match leer_combinacion(&leer_linea(), caja.longitud()) {
            Ok(digitos) => digitos,
            Err(mensaje) => {
                println!("  {mensaje}");
                continue;
            }
        };

        // Le PRESTAMOS el intento a la caja (`&intento`) para que lo mire.
        // Después del préstamo, `intento` sigue siendo nuestro.
        if caja.probar(&intento) {
            caja.mostrar();
            println!("¡CLIC! La caja se abre.");
            break;
        }

        if caja.esta_bloqueada() {
            caja.mostrar();
            mostrar_alarma(&caja); // Prestamos la caja para que la mire.
            break;
        }
    }
}

/// Recibe la caja PRESTADA (`&Caja`): puede leerla, pero no cambiarla.
fn mostrar_alarma(caja: &Caja) {
    println!("¡¡RIIIIING!! ¡Salta la alarma! El código era {:?}", caja.codigo);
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

fn leer_combinacion(texto: &str, longitud: usize) -> Result<Vec<u32>, String> {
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
            None => return Err(format!("'{caracter}' no es un dígito.")),
        }
    }
    if digitos.len() != longitud {
        return Err(format!("Necesito {longitud} dígitos y has escrito {}.", digitos.len()));
    }
    Ok(digitos)
}

// =====================================================================
//  RETOS
// =====================================================================
//  1. Añade un campo `botin: u32` a la struct Caja. Dale valor en
//     `nueva` y muéstralo cuando la caja se abra.
//
//  2. Añade un método `fn pista_gratis(&self) -> u32` que devuelva el
//     primer dígito del código. Úsalo para dar una pista al empezar.
//
//  3. ROMPE ALGO A PROPÓSITO (préstamos):
//     a) En `main`, quita el `mut` de `let mut caja`. Rust protestará:
//        `probar` necesita `&mut self` y la caja no es modificable.
//     b) Cambia `fn mostrar(&self)` por `fn mostrar(self)` (sin &).
//        Ahora `mostrar` se QUEDA la caja y no la devuelve, así que
//        después ya no puedes usarla. Lee el error: "value used after
//        move" (valor usado después de moverlo). Esa es la PROPIEDAD.
//
//  4. Truco para principiantes: si el compilador se queja de préstamos
//     y no sabes arreglarlo, usar `.clone()` (hacer una copia) casi
//     siempre funciona. No es lo más eficiente, ¡pero no pasa nada!
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Tres sitios: el campo en `struct Caja`, su valor en `Caja::nueva`
//     (puedes usar `rand::rng().random_range(...)` con `use rand::Rng;`)
//     y un `println!` con `caja.botin` al abrir la caja.
//  2. `fn pista_gratis(&self) -> u32 { self.codigo[0] }` dentro de
//     `impl Caja`. Llámala en `main` después de crear la caja.
//  3. No hay que arreglar nada: lee los errores y deshaz los cambios.
//  4. No es un reto: es un consejo para cuando te atasques.
// =====================================================================
