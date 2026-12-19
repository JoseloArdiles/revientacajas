// =====================================================================
//  TIENDA: el mercado negro, donde gastas tu botín
// =====================================================================

use crate::ajustes::{INTENTOS_SILENCIADOR, PRECIO_ESTETOSCOPIO, PRECIO_SILENCIADOR};
use crate::arte;
use crate::entrada::leer_linea;
use crate::estilo;
use crate::jugador::Jugador;

/// Abre la tienda hasta que el jugador decida salir.
///
/// Recibe `&mut Jugador`: "préstame al jugador con permiso para
/// modificarlo", porque comprar cambia su dinero y sus herramientas.
pub fn visitar(jugador: &mut Jugador) {
    // Lo que ha pasado en la última compra, para enseñarlo debajo.
    let mut aviso = String::new();
    let mut primera_vez = true;

    loop {
        // Cada vuelta del bucle redibuja la tienda entera: así la
        // cabecera siempre enseña el dinero actualizado.
        estilo::limpiar_pantalla();
        jugador.mostrar();
        println!();
        // Solo la primera vez el dibujo aparece "animado".
        estilo::mostrar_dibujo(arte::MERCADO, arte::paleta_mercado, primera_vez);
        let saludo = "  «Psst... ¿Qué te pongo esta noche?»";
        if primera_vez {
            estilo::teclear(saludo, estilo::NEON);
            primera_vez = false;
        } else {
            println!("{}", estilo::pintar(saludo, estilo::NEON));
        }
        println!();
        mostrar_genero(jugador.dinero);

        if !aviso.is_empty() {
            println!();
            println!("{aviso}");
        }
        println!();
        println!(
            "  Elige {} o {}, o pulsa {} para ir a por la caja.",
            estilo::tecla("1"),
            estilo::tecla("2"),
            estilo::tecla("Enter")
        );

        let opcion = leer_linea();

        match opcion.as_str() {
            "1" => match jugador.pagar(PRECIO_ESTETOSCOPIO) {
                Ok(()) => {
                    jugador.estetoscopios += 1;
                    aviso = format!(
                        "  {} El Tuerto te desliza un estetoscopio. Tienes {}.",
                        estilo::exito("Trato hecho."),
                        jugador.estetoscopios
                    );
                }
                Err(mensaje) => aviso = sin_dinero(&mensaje),
            },
            "2" => match jugador.pagar(PRECIO_SILENCIADOR) {
                Ok(()) => {
                    jugador.silenciadores += 1;
                    aviso = format!(
                        "  {} Te llevas un silenciador. Tienes {}.",
                        estilo::exito("Trato hecho."),
                        jugador.silenciadores
                    );
                }
                Err(mensaje) => aviso = sin_dinero(&mensaje),
            },
            "" | "3" | "salir" => break,
            _ => {
                aviso = estilo::aviso("  El vendedor te mira raro. Escribe 1, 2 o pulsa Enter.")
            }
        }
    }
}

/// La tabla con lo que se vende. Si no te llega el dinero para algo,
/// su precio sale en rojo.
fn mostrar_genero(dinero: u32) {
    let borde = &estilo::SIMPLE;
    let color = estilo::NEON;
    println!(
        "{}",
        estilo::marco_arriba(borde, &estilo::neon("GÉNERO DISPONIBLE"), color)
    );
    println!(
        "{}",
        estilo::marco_linea(
            borde,
            &articulo(
                "1",
                "Estetoscopio ..",
                PRECIO_ESTETOSCOPIO,
                dinero,
                "revela un dígito"
            ),
            color
        )
    );
    println!(
        "{}",
        estilo::marco_linea(
            borde,
            &articulo(
                "2",
                "Silenciador ...",
                PRECIO_SILENCIADOR,
                dinero,
                &format!("+{INTENTOS_SILENCIADOR} intentos de margen")
            ),
            color
        )
    );
    println!("{}", estilo::marco_abajo(borde, color));
}

/// Una fila de la tabla:  [1]  Estetoscopio ..  40 monedas  revela...
fn articulo(tecla: &str, nombre: &str, precio: u32, dinero: u32, descripcion: &str) -> String {
    // `{precio:>3}` alinea el precio a la derecha en 3 columnas.
    let texto_precio = format!("{precio:>3} monedas");
    let precio_pintado = if dinero >= precio {
        estilo::dorado(&texto_precio)
    } else {
        estilo::peligro(&texto_precio)
    };
    format!(
        "  {}  {}  {}  {}",
        estilo::tecla(tecla),
        estilo::negrita(nombre),
        precio_pintado,
        estilo::tenue(descripcion)
    )
}

/// El mensaje cuando no te llega el dinero.
fn sin_dinero(mensaje: &str) -> String {
    format!(
        "  {}\n  {}",
        estilo::peligro(mensaje),
        estilo::tenue("El Tuerto se ríe: «Aquí no se fía, colega.»")
    )
}
