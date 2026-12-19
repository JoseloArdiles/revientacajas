// =====================================================================
//  ESTILO: colores, marcos y efectos de la pantalla
// =====================================================================
//  Este archivo NO tiene reglas del juego: solo se encarga de que todo
//  se vea bonito. Si quieres cambiar un color, este es tu sitio.
//
//  ¿CÓMO SE PINTA DE COLORES UNA TERMINAL?
//  Con "códigos de escape ANSI": textos especiales que la terminal no
//  enseña, sino que OBEDECE. Todos empiezan por el carácter invisible
//  ESC (en Rust se escribe "\x1b"), siguen con "[" y acaban en una letra:
//
//     "\x1b[38;5;220m"   a partir de aquí, letras de color 220 (dorado)
//     "\x1b[48;5;71m"    a partir de aquí, FONDO de color 71 (verde)
//     "\x1b[1m"          a partir de aquí, letras en negrita
//     "\x1b[0m"          vuelve a lo normal (se llama "reset")
//     "\x1b[2J\x1b[H"    borra la pantalla y sube el cursor arriba del todo
//
//  Los números del 0 al 255 son una paleta de 256 colores que entienden
//  casi todas las terminales modernas: Windows Terminal, la terminal de
//  Linux/Mac y la del navegador (ttyd). Busca "ANSI 256 colors" en
//  internet y verás la tabla completa con todos los colores.
// =====================================================================

// `IsTerminal` nos deja preguntar "¿estoy escribiendo en una terminal
// de verdad, o en un archivo / una tubería?".
use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::Duration;

use crate::ajustes::{EFECTOS_ANIMADOS, LIMPIAR_PANTALLA, USAR_COLORES, VELOCIDAD_TECLEO_MS};

// ---------------------------------------------------------------------
//  LA PALETA: los colores del juego, con nombre
// ---------------------------------------------------------------------
// Cada constante guarda la parte de DENTRO de un código ANSI (lo que va
// entre "\x1b[" y "m"). `&str` es un texto fijo escrito en el programa.
// "38;5;N" significa "color de letra N"; "48;5;N" es "color de fondo N".
// Estilo "noir": noche oscura, luces doradas, neón y sirenas.

/// Oro: el dinero y lo valioso.
pub const DORADO: &str = "38;5;220";
/// Naranja ámbar: títulos, como la luz de una farola.
pub const AMBAR: &str = "38;5;214";
/// Rojo intenso: alarmas y peligro.
pub const ROJO: &str = "38;5;196";
/// Rojo oscuro: sombras del logo.
pub const ROJO_OSCURO: &str = "38;5;88";
/// Verde: éxito, caja abierta.
pub const VERDE: &str = "38;5;77";
/// Azul de sirena de policía.
pub const AZUL: &str = "38;5;33";
/// Celeste: información y consejos.
pub const CELESTE: &str = "38;5;117";
/// Magenta de cartel de neón: el mercado negro.
pub const NEON: &str = "38;5;170";
/// Gris claro metálico: marcos y cajas fuertes.
pub const ACERO: &str = "38;5;250";
/// Gris medio: texto secundario.
pub const GRIS: &str = "38;5;244";
/// Gris muy oscuro: siluetas de edificios.
pub const SOMBRA: &str = "38;5;239";
/// Blanco casi puro.
pub const BLANCO: &str = "38;5;255";
/// Amarillo de ventana encendida.
pub const VENTANA: &str = "38;5;221";

// Las "fichas" de las pistas, estilo Wordle: letra blanca en negrita
// ("1;38;5;231") sobre un fondo de color ("48;5;N").
/// Ficha verde: dígito correcto en su sitio.
pub const FICHA_EXACTA: &str = "1;38;5;231;48;5;71";
/// Ficha amarilla: el dígito está, pero en otro sitio.
pub const FICHA_DESPLAZADA: &str = "1;38;5;231;48;5;178";
/// Ficha gris: el dígito no está.
pub const FICHA_NADA: &str = "1;38;5;231;48;5;240";
/// Ficha apagada: un hueco que todavía no conoces.
pub const FICHA_OCULTA: &str = "38;5;244;48;5;236";
/// Ficha dorada: para enseñar el código secreto.
pub const FICHA_DORADA: &str = "1;38;5;16;48;5;220";

/// Anchura INTERIOR de los marcos (sin contar los bordes).
/// Con la sangría y los dos bordes, cada marco ocupa 66 columnas: cabe
/// en una terminal normal (80 columnas) y en la del navegador.
pub const ANCHO: usize = 62;

// ---------------------------------------------------------------------
//  PINTAR TEXTO
// ---------------------------------------------------------------------

/// Devuelve `texto` envuelto en el código de color `codigo`.
/// Si `USAR_COLORES` es `false`, devuelve el texto tal cual, sin códigos.
pub fn pintar(texto: &str, codigo: &str) -> String {
    if !USAR_COLORES || codigo.is_empty() {
        return texto.to_string();
    }
    format!("\x1b[{codigo}m{texto}\x1b[0m")
}

/// Igual que `pintar`, pero además en negrita ("1;" delante del color).
pub fn pintar_negrita(texto: &str, color: &str) -> String {
    pintar(texto, &format!("1;{color}"))
}

// Atajos con nombre para no tener que recordar los números.
// Todos reciben un texto prestado (`&str`) y devuelven uno nuevo (`String`).

/// Títulos de sección.
pub fn titulo(texto: &str) -> String {
    pintar_negrita(texto, AMBAR)
}

/// Dinero y botines.
pub fn dorado(texto: &str) -> String {
    pintar_negrita(texto, DORADO)
}

/// Buenas noticias.
pub fn exito(texto: &str) -> String {
    pintar_negrita(texto, VERDE)
}

/// Malas noticias: alarma, policía, errores.
pub fn peligro(texto: &str) -> String {
    pintar_negrita(texto, ROJO)
}

/// Avisos suaves (por ejemplo, cuando escribes algo mal).
pub fn aviso(texto: &str) -> String {
    pintar(texto, AMBAR)
}

/// Información útil y consejos.
pub fn info(texto: &str) -> String {
    pintar(texto, CELESTE)
}

/// Texto secundario, que no debe llamar la atención.
pub fn tenue(texto: &str) -> String {
    pintar(texto, GRIS)
}

/// Letras de cartel de neón.
pub fn neon(texto: &str) -> String {
    pintar_negrita(texto, NEON)
}

/// Texto importante en blanco y negrita.
pub fn negrita(texto: &str) -> String {
    pintar_negrita(texto, BLANCO)
}

/// Una tecla que el jugador puede pulsar, por ejemplo `[e]`.
pub fn tecla(letra: &str) -> String {
    format!("{}{}{}", tenue("["), dorado(letra), tenue("]"))
}

/// Una "ficha" de un carácter con fondo de color: " 4 ".
/// Los espacios a los lados hacen que parezca una baldosa de Wordle.
pub fn ficha(caracter: char, codigo: &str) -> String {
    pintar(&format!(" {caracter} "), codigo)
}

// ---------------------------------------------------------------------
//  MEDIR TEXTO
// ---------------------------------------------------------------------

/// Cuántas columnas OCUPA un texto en la pantalla.
///
/// No vale con contar letras, porque los códigos ANSI también son
/// letras pero no se ven. Así que las contamos todas MENOS las que van
/// desde un ESC (`'\x1b'`) hasta la `m` que cierra el código.
pub fn ancho_visible(texto: &str) -> usize {
    let mut ancho = 0;
    let mut dentro_de_un_codigo = false;
    for caracter in texto.chars() {
        if dentro_de_un_codigo {
            if caracter == 'm' {
                dentro_de_un_codigo = false;
            }
        } else if caracter == '\x1b' {
            dentro_de_un_codigo = true;
        } else {
            ancho += 1;
        }
    }
    ancho
}

/// Repite un texto varias veces: repetir("ab", 3) == "ababab".
pub fn repetir(texto: &str, veces: usize) -> String {
    texto.repeat(veces)
}

/// Pone `izquierda` al principio y `derecha` al final de una línea de
/// `ancho` columnas, rellenando el hueco del medio con espacios.
pub fn dos_columnas(izquierda: &str, derecha: &str, ancho: usize) -> String {
    let ocupado = ancho_visible(izquierda) + ancho_visible(derecha);
    // `saturating_sub` resta sin bajar de 0 (un `usize` no puede ser negativo).
    let hueco = ancho.saturating_sub(ocupado);
    format!("{izquierda}{}{derecha}", repetir(" ", hueco))
}

// ---------------------------------------------------------------------
//  MARCOS (las cajas de líneas alrededor de los paneles)
// ---------------------------------------------------------------------
// Los caracteres ╔ ═ ╗ ║ ╚ ╝ se llaman "caracteres de dibujo de cajas".
// Son letras normales de Unicode, como la ñ, pero con forma de línea.

/// Las piezas de un marco. Una `struct` puede guardar letras (`char`).
pub struct Borde {
    pub arriba_izquierda: char,
    pub arriba_derecha: char,
    pub abajo_izquierda: char,
    pub abajo_derecha: char,
    pub horizontal: char,
    pub vertical: char,
    pub cruce_izquierda: char,
    pub cruce_derecha: char,
    pub separador: char,
}

/// Marco de línea doble: para los paneles importantes.
pub const DOBLE: Borde = Borde {
    arriba_izquierda: '╔',
    arriba_derecha: '╗',
    abajo_izquierda: '╚',
    abajo_derecha: '╝',
    horizontal: '═',
    vertical: '║',
    cruce_izquierda: '╟',
    cruce_derecha: '╢',
    separador: '─',
};

/// Marco de línea simple: para la cabecera y las tablas.
pub const SIMPLE: Borde = Borde {
    arriba_izquierda: '┌',
    arriba_derecha: '┐',
    abajo_izquierda: '└',
    abajo_derecha: '┘',
    horizontal: '─',
    vertical: '│',
    cruce_izquierda: '├',
    cruce_derecha: '┤',
    separador: '─',
};

/// Borde de arriba, con un título opcional:  ╔══[ TÍTULO ]══════╗
/// Si `nombre` está vacío, el borde es una línea sin título.
pub fn marco_arriba(borde: &Borde, nombre: &str, color: &str) -> String {
    let horizontal = borde.horizontal.to_string();
    if nombre.is_empty() {
        let linea = format!(
            "{}{}{}",
            borde.arriba_izquierda,
            repetir(&horizontal, ANCHO),
            borde.arriba_derecha
        );
        return format!("  {}", pintar(&linea, color));
    }
    // Dos rayas, el título entre corchetes, y rayas hasta completar.
    let cabeza = format!("{}{}{}", borde.arriba_izquierda, horizontal, horizontal);
    let usado = 2 + 4 + ancho_visible(nombre); // "══" + "[ " + " ]"
    let cola = format!(
        "{}{}",
        repetir(&horizontal, ANCHO.saturating_sub(usado)),
        borde.arriba_derecha
    );
    format!(
        "  {}{}{}{}{}",
        pintar(&cabeza, color),
        pintar("[ ", color),
        nombre,
        pintar(" ]", color),
        pintar(&cola, color)
    )
}

/// Una línea de contenido:  ║ texto ...rellenado con espacios... ║
pub fn marco_linea(borde: &Borde, contenido: &str, color: &str) -> String {
    let vertical = pintar(&borde.vertical.to_string(), color);
    let relleno = ANCHO.saturating_sub(ancho_visible(contenido));
    format!("  {vertical}{contenido}{}{vertical}", repetir(" ", relleno))
}

/// Una línea separadora dentro del marco:  ╟────────────╢
pub fn marco_separador(borde: &Borde, color: &str) -> String {
    let linea = format!(
        "{}{}{}",
        borde.cruce_izquierda,
        repetir(&borde.separador.to_string(), ANCHO),
        borde.cruce_derecha
    );
    format!("  {}", pintar(&linea, color))
}

/// El borde de abajo:  ╚════════════╝
pub fn marco_abajo(borde: &Borde, color: &str) -> String {
    let linea = format!(
        "{}{}{}",
        borde.abajo_izquierda,
        repetir(&borde.horizontal.to_string(), ANCHO),
        borde.abajo_derecha
    );
    format!("  {}", pintar(&linea, color))
}

/// Una barra de progreso:  ██████░░░  (llenos, y el resto vacíos).
pub fn barra(llenos: u32, total: u32, color: &str) -> String {
    let vacios = total.saturating_sub(llenos);
    // `as usize` convierte un `u32` en `usize`, que es lo que pide `repetir`.
    format!(
        "{}{}",
        pintar(&repetir("█", llenos as usize), color),
        pintar(&repetir("░", vacios as usize), SOMBRA)
    )
}

// ---------------------------------------------------------------------
//  DIBUJOS DE COLORES
// ---------------------------------------------------------------------

/// Colorea una línea de un dibujo, letra a letra.
///
/// `paleta` es una FUNCIÓN que recibimos como dato: para cada carácter
/// del dibujo nos dice de qué color pintarlo (o "" para no pintarlo).
/// Así un mismo dibujo puede tener los ladrillos grises y el oro dorado.
pub fn colorear_linea(linea: &str, paleta: fn(char) -> &'static str) -> String {
    if !USAR_COLORES {
        return linea.to_string();
    }
    let mut resultado = String::new();
    let mut color_actual = "";
    for caracter in linea.chars() {
        let color = paleta(caracter);
        // Solo escribimos un código nuevo cuando el color CAMBIA.
        if color != color_actual {
            resultado.push_str("\x1b[0m");
            if !color.is_empty() {
                resultado.push_str(&format!("\x1b[{color}m"));
            }
            color_actual = color;
        }
        resultado.push(caracter);
    }
    resultado.push_str("\x1b[0m");
    resultado
}

/// Muestra un dibujo entero con su paleta. Si `animado` es `true` (y
/// los efectos están activados), las líneas aparecen una a una.
pub fn mostrar_dibujo(dibujo: &str, paleta: fn(char) -> &'static str, animado: bool) {
    // `lines()` parte el texto en líneas. Los dibujos empiezan con un
    // salto de línea para que se lean mejor en el código: lo saltamos.
    for linea in dibujo.trim_start_matches('\n').lines() {
        println!("{}", colorear_linea(linea, paleta));
        if animado {
            esperar(25);
        }
    }
}

// ---------------------------------------------------------------------
//  PANTALLA Y EFECTOS
// ---------------------------------------------------------------------

/// Borra la pantalla (si está permitido en `ajustes.rs`).
pub fn limpiar_pantalla() {
    if USAR_COLORES && LIMPIAR_PANTALLA {
        print!("\x1b[2J\x1b[H");
        vaciar();
    }
}

/// Obliga a la terminal a mostrar YA lo que hemos escrito con `print!`.
fn vaciar() {
    // `.ok()` ignora el posible error: si no se puede, no pasa nada grave.
    io::stdout().flush().ok();
}

/// ¿Hay que hacer efectos animados? Solo si están activados en los
/// ajustes Y estamos escribiendo en una terminal de verdad (si la salida
/// va a un archivo o a otro programa, esperar no tiene sentido).
fn efectos_activos() -> bool {
    EFECTOS_ANIMADOS && io::stdout().is_terminal()
}

/// Espera unos milisegundos (solo si los efectos están activados).
pub fn esperar(milisegundos: u64) {
    if efectos_activos() {
        vaciar();
        thread::sleep(Duration::from_millis(milisegundos));
    }
}

/// Escribe un texto letra a letra, como una máquina de escribir, y
/// después salta de línea. Sin efectos, lo escribe todo de golpe.
pub fn teclear(texto: &str, color: &str) {
    if !efectos_activos() {
        println!("{}", pintar(texto, color));
        return;
    }
    // Activamos el color UNA vez, escribimos las letras y lo apagamos.
    if USAR_COLORES && !color.is_empty() {
        print!("\x1b[{color}m");
    }
    for letra in texto.chars() {
        print!("{letra}");
        vaciar();
        thread::sleep(Duration::from_millis(VELOCIDAD_TECLEO_MS));
    }
    if USAR_COLORES && !color.is_empty() {
        print!("\x1b[0m");
    }
    println!();
}

/// Un cartel que parpadea en rojo y azul, como las luces de una sirena.
/// Sin efectos (o sin colores), se muestra una sola vez en rojo.
pub fn sirena(texto: &str) {
    // Letra blanca ("97") sobre fondo rojo ("41") o azul ("44").
    let rojo = "1;97;41";
    let azul = "1;97;44";
    if efectos_activos() && USAR_COLORES {
        for vuelta in 0..8 {
            let color = if vuelta % 2 == 0 { rojo } else { azul };
            // "\r" vuelve al principio de la línea SIN bajar: así el
            // cartel se vuelve a pintar encima de sí mismo.
            print!("\r  {}", pintar(texto, color));
            vaciar();
            thread::sleep(Duration::from_millis(140));
        }
        println!();
    } else {
        println!("  {}", pintar(texto, rojo));
    }
}

// =====================================================================
//  PRUEBAS AUTOMÁTICAS
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_ancho_visible_ignora_los_colores() {
        assert_eq!(ancho_visible("hola"), 4);
        assert_eq!(ancho_visible("\x1b[38;5;220mhola\x1b[0m"), 4);
        assert_eq!(ancho_visible("año ║"), 5);
    }

    #[test]
    fn las_lineas_de_marco_miden_lo_mismo() {
        let arriba = marco_arriba(&DOBLE, &dorado("TÍTULO"), ACERO);
        let medio = marco_linea(&DOBLE, &exito(" hola"), ACERO);
        let separador = marco_separador(&DOBLE, ACERO);
        let abajo = marco_abajo(&SIMPLE, ACERO);
        // Sangría (2) + borde (1) + interior (ANCHO) + borde (1).
        let esperado = ANCHO + 4;
        assert_eq!(ancho_visible(&arriba), esperado);
        assert_eq!(ancho_visible(&medio), esperado);
        assert_eq!(ancho_visible(&separador), esperado);
        assert_eq!(ancho_visible(&abajo), esperado);
    }

    #[test]
    fn dos_columnas_rellena_el_hueco() {
        assert_eq!(dos_columnas("ab", "cd", 7), "ab   cd");
    }

    #[test]
    fn la_barra_tiene_la_longitud_total() {
        assert_eq!(ancho_visible(&barra(3, 7, VERDE)), 7);
    }
}
