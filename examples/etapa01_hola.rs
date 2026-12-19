// =====================================================================
//  ETAPA 1 · ¡Hola, ladrón!
// =====================================================================
//  Ejecuta esta etapa con:
//
//      cargo run --example etapa01_hola
//
//  LO QUE APRENDES AQUÍ
//    - Qué es `fn main()`: el punto donde empieza todo programa.
//    - Mostrar texto en pantalla con `println!`.
//    - Guardar datos en VARIABLES con `let`.
//    - Variables que pueden cambiar: `let mut`.
//    - Tipos básicos: números enteros, texto y verdadero/falso.
//    - Comentarios: todo lo que va detrás de `//` lo ignora el ordenador.
//      Son notas para los humanos (como estas).
// =====================================================================

// `fn` significa "función": un bloque de instrucciones con nombre.
// `main` es una función especial: Rust la ejecuta al arrancar el programa.
// Las instrucciones van entre llaves { } y se ejecutan de arriba abajo.
fn main() {
    // `println!` escribe una línea de texto. El texto va entre comillas.
    // El `!` indica que es una "macro" (una función especial). Por ahora
    // da igual: simplemente recuerda ponerlo.
    // Cada instrucción termina en punto y coma `;`.
    println!("=====================================");
    println!("   REVIENTACAJAS: el golpe del siglo");
    println!("=====================================");

    // ---- VARIABLES ----
    // `let` crea una variable: una caja con nombre donde guardar un dato.
    let nombre = "El Gato"; // texto (tipo `&str`)
    let edad = 34; // número entero (tipo `i32` por defecto)
    let tiene_ganzua = true; // verdadero o falso (tipo `bool`)

    // Para mostrar una variable dentro de un texto, escribe su nombre
    // entre llaves: {nombre}
    println!("Ladrón: {nombre}");
    println!("Edad: {edad} años");
    println!("¿Tiene ganzúa?: {tiene_ganzua}");

    // ---- VARIABLES QUE CAMBIAN ----
    // En Rust las variables NO pueden cambiar... salvo que lo pidas con `mut`.
    // Esto evita muchos errores: si algo cambia, lo ves escrito.
    //
    // `: u32` indica el tipo a mano: entero SIN signo (nunca negativo).
    // Tiene sentido para el dinero: no puedes tener -5 monedas.
    let mut dinero: u32 = 60;
    println!("Dinero al empezar la noche: {dinero} monedas");

    dinero = dinero + 75; // ¡Primer golpe con éxito!
    println!("Tras abrir una hucha: {dinero} monedas");

    dinero += 120; // `+=` es una forma corta de escribir `dinero = dinero + 120`
    println!("Tras abrir una caja fuerte: {dinero} monedas");

    dinero -= 40; // Compras un estetoscopio.
    println!("Tras ir de compras: {dinero} monedas");

    // ---- OPERACIONES ----
    let cajas_abiertas = 2;
    let media = dinero / cajas_abiertas; // `/` divide (los enteros no tienen decimales)
    println!("Has ganado una media de {media} monedas por caja.");

    // Dentro de las llaves de `println!` solo caben NOMBRES de variables.
    // Para cálculos, se pone `{}` y la operación detrás, tras una coma:
    println!("Si duplicas tu dinero tendrás {} monedas.", dinero * 2);
}

// =====================================================================
//  RETOS (hazlos tú: cambia el código, guarda y vuelve a ejecutarlo)
// =====================================================================
//  1. Cambia "El Gato" por tu propio apodo de ladrón.
//
//  2. ROMPE ALGO A PROPÓSITO: quita la palabra `mut` de `let mut dinero`
//     y ejecuta. Rust se negará a compilar. Lee el mensaje de error con
//     calma: te dice en qué línea está el problema y CÓMO arreglarlo
//     ("help: consider making this binding mutable"). Los errores de
//     Rust son tus amigos, no tus enemigos.
//
//  3. Crea una variable `herramientas` con el número 3 y muéstrala.
//
//  4. Prueba a restar más dinero del que tienes: `dinero -= 1000;`.
//     ¿Qué pasa? (Pista: `u32` no admite negativos. Rust puede avisarte
//     al compilar o pararse al ejecutar.)
//     Lee el mensaje y después deja el código como estaba.
//
//  ---------------------------------------------------------------------
//  PISTAS (léelas solo si te atascas)
//  ---------------------------------------------------------------------
//  1. Cambia solo lo que hay entre comillas en `let nombre = "El Gato";`.
//  2. No hay nada que arreglar: lee el error, fíjate en la línea `help:`
//     y vuelve a poner el `mut` donde estaba.
//  3. Dos líneas: `let herramientas = 3;` y un `println!` con
//     `{herramientas}` dentro del texto.
//  4. Un `u32` no puede bajar de 0. Si el error sale al compilar, Rust lo
//     ha visto venir ("this arithmetic operation will overflow"); si sale
//     al ejecutar, verás "attempt to subtract with overflow".
// =====================================================================
