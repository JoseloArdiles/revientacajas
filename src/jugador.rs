// =====================================================================
//  JUGADOR: el ladrón (tú)
// =====================================================================

use crate::ajustes::{ALARMAS_MAXIMAS, DINERO_INICIAL};

/// Toda la información del ladrón agrupada en una ficha.
pub struct Jugador {
    pub nombre: String,
    pub dinero: u32,
    pub estetoscopios: u32,
    pub silenciadores: u32,
    pub alarmas: u32,
    pub cajas_abiertas: u32,
}

impl Jugador {
    /// Crea un ladrón nuevo. `String` (con mayúscula) es texto que el
    /// programa "posee" y puede guardar, a diferencia de `&str`, que es
    /// texto prestado.
    pub fn nuevo(nombre: String) -> Jugador {
        Jugador {
            nombre,
            dinero: DINERO_INICIAL,
            estetoscopios: 0,
            silenciadores: 0,
            alarmas: 0,
            cajas_abiertas: 0,
        }
    }

    /// Muestra la ficha del ladrón en una línea.
    pub fn mostrar(&self) {
        println!(
            "[ {} | {} monedas | estetoscopios: {} | silenciadores: {} | alarmas: {}/{} ]",
            self.nombre,
            self.dinero,
            self.estetoscopios,
            self.silenciadores,
            self.alarmas,
            ALARMAS_MAXIMAS
        );
    }

    /// Intenta pagar. Si no hay dinero suficiente, devuelve un error y
    /// NO toca el dinero. `Result<(), String>` significa:
    ///   - `Ok(())`: todo bien (los paréntesis vacíos `()` son "nada").
    ///   - `Err(mensaje)`: algo ha fallado y aquí tienes por qué.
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

    /// `true` si la alarma ha saltado demasiadas veces.
    pub fn esta_detenido(&self) -> bool {
        self.alarmas >= ALARMAS_MAXIMAS
    }
}
