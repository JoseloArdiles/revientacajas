// =====================================================================
//  ARTE: los dibujos del juego (hechos con letras) y sus colores
// =====================================================================
//  Cada dibujo es una constante de texto (`const NOMBRE: &str`).
//  Usamos textos "crudos" `r"..."` para que las barras `\` se vean tal
//  cual. Los dibujos empiezan con un salto de línea solo para que se
//  vean bien alineados aquí en el código (al mostrarlos se ignora).
//
//  Regla de oro: ninguna línea debe pasar de 76 columnas, para que
//  quepa en cualquier terminal. Hay una prueba al final que lo vigila.
//
//  Los colores se deciden con PALETAS: funciones que reciben un
//  carácter del dibujo y devuelven su color. Por ejemplo, en el skyline
//  los ladrillos `█` son gris oscuro y las ventanas `■` amarillas.
// =====================================================================

use crate::estilo::{ACERO, AMBAR, AZUL, BLANCO, DORADO, GRIS, NEON, ROJO, SOMBRA, VENTANA};

/// Color de la luna (amarillo muy pálido).
const LUNA: &str = "38;5;229";
/// Rosa de hucha.
const ROSA: &str = "38;5;211";

// ---------------------------------------------------------------------
//  EL LOGO
// ---------------------------------------------------------------------
// Letras gigantes hechas con bloques `█` y su "sombra" de líneas dobles.
// Se pintan fila a fila con un degradado (de dorado a rojo).

/// "REVIENTA", primera parte del logo (63 columnas).
pub const LOGO_REVIENTA: &str = r"
██████╗ ███████╗██╗   ██╗██╗███████╗███╗   ██╗████████╗ █████╗
██╔══██╗██╔════╝██║   ██║██║██╔════╝████╗  ██║╚══██╔══╝██╔══██╗
██████╔╝█████╗  ██║   ██║██║█████╗  ██╔██╗ ██║   ██║   ███████║
██╔══██╗██╔══╝  ╚██╗ ██╔╝██║██╔══╝  ██║╚██╗██║   ██║   ██╔══██║
██║  ██║███████╗ ╚████╔╝ ██║███████╗██║ ╚████║   ██║   ██║  ██║
╚═╝  ╚═╝╚══════╝  ╚═══╝  ╚═╝╚══════╝╚═╝  ╚═══╝   ╚═╝   ╚═╝  ╚═╝
";

/// "CAJAS", segunda parte del logo (40 columnas).
pub const LOGO_CAJAS: &str = r"
 ██████╗ █████╗      ██╗ █████╗ ███████╗
██╔════╝██╔══██╗     ██║██╔══██╗██╔════╝
██║     ███████║     ██║███████║███████╗
██║     ██╔══██║██   ██║██╔══██║╚════██║
╚██████╗██║  ██║╚█████╔╝██║  ██║███████║
 ╚═════╝╚═╝  ╚═╝ ╚════╝ ╚═╝  ╚═╝╚══════╝
";

/// Colores del degradado del logo, uno por fila (de arriba abajo).
/// Es un "array": una lista de tamaño FIJO, aquí 6 textos.
pub const DEGRADADO_LOGO: [&str; 6] = [
    "38;5;220", "38;5;214", "38;5;208", "38;5;202", "38;5;196", "38;5;160",
];

// ---------------------------------------------------------------------
//  LA CIUDAD DE NOCHE (pantalla de título)
// ---------------------------------------------------------------------
pub const CIUDAD_NOCHE: &str = r"
      *          .                 ░▒▒░             .          *
  .        *            .         ▒▒▒▒▒▒     *            .
                 ▄▄          .     ░▒▒░           ▄▄▄           .
    ▄▄▄▄   ▄    ████   ▄▄▄▄▄▄             ▄▄▄▄    █████   ▄▄▄▄
    █■██▄▄███   █■■█   ██■███   ▄▄▄▄▄     █■██ ▄▄ ██■██   █■██▄▄
    ██■█■███▄▄▄ ████▄▄ █■██■█ ▄ ██■██ ▄▄▄ ████ ██ █■███▄▄ ██■██■█
    ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
";

/// Paleta de la ciudad de noche. `match` con `|` agrupa varios
/// caracteres que comparten color.
pub fn paleta_noche(caracter: char) -> &'static str {
    match caracter {
        '█' | '▄' | '▀' => SOMBRA,
        '■' => VENTANA,
        '▒' | '░' => LUNA,
        '*' => BLANCO,
        _ => GRIS,
    }
}

// ---------------------------------------------------------------------
//  EL AMANECER (final de la noche)
// ---------------------------------------------------------------------
pub const AMANECER: &str = r"
                             \      |      /
                       '.     \     |     /     .'
                         '.   .-▒▒▒▒▒▒▒▒▒-.   .'
              ---------  ▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒  ---------
    ▄▄▄▄   ▄    ████   ▄▄▄▄▄▄             ▄▄▄▄    █████   ▄▄▄▄
    █■██▄▄███   █■■█   ██■███   ▄▄▄▄▄     █■██ ▄▄ ██■██   █■██▄▄
    ██■█■███▄▄▄ ████▄▄ █■██■█ ▄ ██■██ ▄▄▄ ████ ██ █■███▄▄ ██■██■█
    ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
";

pub fn paleta_amanecer(caracter: char) -> &'static str {
    match caracter {
        '█' | '▄' | '▀' => SOMBRA,
        '■' => GRIS, // de día, las ventanas ya están apagadas
        '▒' => AMBAR,
        _ => DORADO, // los rayos de sol
    }
}

// ---------------------------------------------------------------------
//  EL MERCADO NEGRO
// ---------------------------------------------------------------------
pub const MERCADO: &str = r"
   ▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄
   █    M E R C A D O    N E G R O     ·  sin preguntas  ·    █
   ▀▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀
             ___
           _[___]_
            (-_o)    <- El Tuerto, vendedor de confianza (más o menos)
           /|\_/|\
";

pub fn paleta_mercado(caracter: char) -> &'static str {
    match caracter {
        '▀' | '▄' | '█' => NEON,
        // `if` dentro de un `match`: "si además se cumple esto".
        c if c.is_uppercase() => "1;38;5;219",
        '[' | ']' | '_' | '(' | ')' | '/' | '\\' | '|' | '-' | 'o' => ACERO,
        _ => GRIS,
    }
}

// ---------------------------------------------------------------------
//  LAS CAJAS (los dibujos están en caja.rs; aquí solo sus colores)
// ---------------------------------------------------------------------

/// Colores para la caja fuerte y la cámara del banco: acero y oro.
pub fn paleta_metal(caracter: char) -> &'static str {
    match caracter {
        '$' | '▓' => DORADO,
        '@' => ROJO,
        c if c.is_uppercase() => "1;38;5;220",
        c if c.is_ascii_digit() => BLANCO,
        '·' => GRIS,
        '\'' | '.' | '-' | '/' | '\\' | '|' | '(' | ')' => GRIS,
        _ => ACERO, // marcos ═ ║ ┌ ┐ ...
    }
}

/// Colores para la hucha: rosa cerdito, con la moneda dorada.
pub fn paleta_hucha(caracter: char) -> &'static str {
    match caracter {
        '$' | '[' | ']' => DORADO,
        c if c.is_uppercase() => "1;38;5;220",
        '·' => BLANCO,
        _ => ROSA,
    }
}

// ---------------------------------------------------------------------
//  EL BOTÍN (cuando abres una caja)
// ---------------------------------------------------------------------
pub const BOLSA: &str = r"
              _____
             (_____)        .-.   .-.   .-.
            /  ~~~  \      ( $ ) ( $ ) ( $ )
           |   $$$   |      '-'   '-'   '-'
            \_______/
";

/// Todo dorado: para la bolsa del botín.
pub fn paleta_oro(_caracter: char) -> &'static str {
    // El `_` delante del nombre le dice a Rust: "sé que no uso este
    // dato, no me avises". Aquí todo es dorado, sea cual sea la letra.
    DORADO
}

// ---------------------------------------------------------------------
//  LA ALARMA
// ---------------------------------------------------------------------
pub const ALARMA: &str = r"
                       _.-'-._
            (((      .'   _   '.      )))
           ((((     /   .' '.   \     ))))
            (((    |    | ! |    |    )))
                   |    '._.'    |
                  /_______________\
                         (_)
";

pub fn paleta_alarma(caracter: char) -> &'static str {
    match caracter {
        '(' | ')' => AMBAR,
        '!' => "1;38;5;231",
        _ => ROJO,
    }
}

// ---------------------------------------------------------------------
//  LA POLICÍA
// ---------------------------------------------------------------------
pub const POLICIA: &str = r"
                         ▄▄▓▓▓▄▄░░░▄▄
               ________▄▄█████████████▄▄________
          __.-'    |      P O L I C Í A      |    '-.__
         |  .--.   |_________________________|   .--.  |
         '-( () )-----------------------------( () )-'
             '--'                               '--'
";

pub fn paleta_policia(caracter: char) -> &'static str {
    match caracter {
        '▓' => ROJO,
        '░' => AZUL,
        '▄' | '█' => SOMBRA,
        c if c.is_uppercase() => "1;38;5;231",
        _ => "38;5;75", // azul claro de coche patrulla
    }
}

// ---------------------------------------------------------------------
//  LOS RANGOS (uno por nivel, del 1 al 4)
// ---------------------------------------------------------------------

/// Nivel 1: una rata de alcantarilla.
pub const RANGO_RATERO: &str = r"
                 _   _
                (q\_/p)
                 |. .|_______________
                  \=/                \~~~~~~
                   `-----------------'
";

/// Nivel 2: una cartera bien llena.
pub const RANGO_CARTERISTA: &str = r"
              .------------------------.
              |  .----------------.    |
              |  | $   $   $   $  |  o |
              |  '----------------'    |
              '------------------------'
";

/// Nivel 3: chistera y guantes blancos.
pub const RANGO_GUANTE_BLANCO: &str = r"
                       _________
                      |         |
                      |         |
                    __|_________|__
                    '-------------'
";

/// Nivel 4: ¡la corona del hampa!
pub const RANGO_LEYENDA: &str = r"
                .    *    .    *    .    *    .
               /\   /\   /\   /\   /\   /\   /\
              /  \_/  \_/  \_/  \_/  \_/  \_/  \
             |    ♦         ♦         ♦         |
             |__________________________________|
";

/// El dibujo y el color de cada nivel de rango.
/// Devuelve una tupla: (dibujo, color).
pub fn dibujo_rango(nivel: u32) -> (&'static str, &'static str) {
    match nivel {
        1 => (RANGO_RATERO, GRIS),
        2 => (RANGO_CARTERISTA, "38;5;180"), // cuero
        3 => (RANGO_GUANTE_BLANCO, BLANCO),
        _ => (RANGO_LEYENDA, DORADO),
    }
}

// =====================================================================
//  PRUEBAS AUTOMÁTICAS
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::caja::TipoCaja;

    /// Comprueba que ninguna línea de un dibujo pasa de 76 columnas.
    fn cabe(dibujo: &str) {
        for linea in dibujo.lines() {
            let ancho = linea.chars().count();
            assert!(ancho <= 76, "línea de {ancho} columnas: {linea}");
        }
    }

    #[test]
    fn todos_los_dibujos_caben_en_76_columnas() {
        let dibujos = [
            LOGO_REVIENTA,
            LOGO_CAJAS,
            CIUDAD_NOCHE,
            AMANECER,
            MERCADO,
            BOLSA,
            ALARMA,
            POLICIA,
            RANGO_RATERO,
            RANGO_CARTERISTA,
            RANGO_GUANTE_BLANCO,
            RANGO_LEYENDA,
            TipoCaja::Hucha.dibujo(),
            TipoCaja::Fuerte.dibujo(),
            TipoCaja::Banco.dibujo(),
        ];
        for dibujo in dibujos {
            cabe(dibujo);
        }
    }

    #[test]
    fn el_logo_tiene_tantas_filas_como_colores() {
        // `trim_start_matches` quita el salto de línea del principio.
        let filas = LOGO_REVIENTA.trim_start_matches('\n').lines().count();
        assert_eq!(filas, DEGRADADO_LOGO.len());
    }
}
