// =====================================================================
//  TIENDA: el mercado negro, donde gastas tu botín
// =====================================================================

use crate::ajustes::{INTENTOS_SILENCIADOR, PRECIO_ESTETOSCOPIO, PRECIO_SILENCIADOR};
use crate::entrada::leer_linea;
use crate::jugador::Jugador;

/// Abre la tienda hasta que el jugador decida salir.
///
/// Recibe `&mut Jugador`: "préstame al jugador con permiso para
/// modificarlo", porque comprar cambia su dinero y sus herramientas.
pub fn visitar(jugador: &mut Jugador) {
    loop {
        println!();
        println!("------------- MERCADO NEGRO -------------");
        println!("Tienes {} monedas.", jugador.dinero);
        println!(
            "  1) Estetoscopio ..... {PRECIO_ESTETOSCOPIO} monedas  (revela un dígito del código)"
        );
        println!(
            "  2) Silenciador ...... {PRECIO_SILENCIADOR} monedas  (+{INTENTOS_SILENCIADOR} intentos antes de la alarma)"
        );
        println!("  Enter) Salir a por la caja");

        let opcion = leer_linea();

        match opcion.as_str() {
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
            "" | "3" | "salir" => break,
            _ => println!("El vendedor te mira raro. Escribe 1, 2 o pulsa Enter."),
        }
    }
}
