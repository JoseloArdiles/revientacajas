// =====================================================================
//  JUGADOR: el ladrón (tú)
// =====================================================================

use crate::ajustes::{ALARMAS_MAXIMAS, DINERO_INICIAL};
use crate::estilo;

/// Las tres formas en que puede terminar el golpe a una caja.
///
/// `#[derive(Clone, Copy, PartialEq)]` deja copiar y comparar con `==`
/// cada resultado, igual que hicimos con `TipoCaja`.
#[derive(Clone, Copy, PartialEq)]
pub enum Resultado {
    Abierta,
    Alarma,
    Huida,
}

/// Toda la información del ladrón agrupada en una ficha.
pub struct Jugador {
    pub nombre: String,
    pub dinero: u32,
    pub estetoscopios: u32,
    pub silenciadores: u32,
    pub alarmas: u32,
    pub cajas_abiertas: u32,
    /// Cómo acabó cada golpe de la noche, en orden. `Vec` es una lista
    /// que puede crecer: empieza vacía y añadimos uno al acabar cada golpe.
    pub ruta: Vec<Resultado>,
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
            ruta: Vec::new(),
        }
    }

    /// Muestra la CABECERA (el "HUD", como en los videojuegos): número
    /// de golpe, progreso de la noche, dinero, herramientas y alarmas.
    ///
    ///   ┌──────────────────────────────────────────────────────────────┐
    ///   │ GOLPE 3/5  ■ X ► · ·                    EL GATO · 240 monedas │
    ///   │ estetoscopios x1  silenciadores x0            alarmas [■][ ] │
    ///   └──────────────────────────────────────────────────────────────┘
    pub fn mostrar(&self) {
        // `crate::NOCHE` es la lista de cajas que está en main.rs.
        let total = crate::NOCHE.len();
        // `min` se queda con el menor de dos números: así nunca
        // mostramos "GOLPE 6/5" cuando la noche ya ha terminado.
        let golpe = (self.ruta.len() + 1).min(total);

        // --- Primera línea: golpe y progreso | nombre y dinero --------
        let izquierda = format!(
            " {} {}  {}",
            estilo::titulo("GOLPE"),
            estilo::negrita(&format!("{golpe}/{total}")),
            self.progreso()
        );

        // Si el nombre es muy largo, lo cortamos para que quepa:
        // `chars()` recorre sus letras, `take(18)` se queda con las 18
        // primeras y `collect()` las vuelve a juntar en un `String`.
        let nombre: String = self.nombre.to_uppercase().chars().take(18).collect();
        let derecha = format!(
            "{} {} {} ",
            estilo::info(&nombre),
            estilo::tenue("·"),
            estilo::dorado(&format!("{} monedas", self.dinero))
        );

        // --- Segunda línea: herramientas | alarmas ---------------------
        let herramientas = format!(
            " {} {}   {} {}",
            estilo::tenue("estetoscopios"),
            estilo::negrita(&format!("x{}", self.estetoscopios)),
            estilo::tenue("silenciadores"),
            estilo::negrita(&format!("x{}", self.silenciadores))
        );
        let mut casillas = String::new();
        for numero in 0..ALARMAS_MAXIMAS {
            if numero < self.alarmas {
                casillas.push_str(&format!("[{}]", estilo::peligro("■")));
            } else {
                casillas.push_str("[ ]");
            }
        }
        let alarmas = format!("{} {} ", estilo::tenue("alarmas"), casillas);

        let borde = &estilo::SIMPLE;
        println!("{}", estilo::marco_arriba(borde, "", estilo::SOMBRA));
        println!(
            "{}",
            estilo::marco_linea(
                borde,
                &estilo::dos_columnas(&izquierda, &derecha, estilo::ANCHO),
                estilo::SOMBRA
            )
        );
        println!(
            "{}",
            estilo::marco_linea(
                borde,
                &estilo::dos_columnas(&herramientas, &alarmas, estilo::ANCHO),
                estilo::SOMBRA
            )
        );
        println!("{}", estilo::marco_abajo(borde, estilo::SOMBRA));
    }

    /// El progreso de la noche en una línea de símbolos, por ejemplo
    /// `■ X ► · ·`:  ■ abierta, X alarma, » huida, ► la caja de ahora
    /// y · las que faltan.
    pub fn progreso(&self) -> String {
        // `crate::NOCHE` es la lista de cajas que está en main.rs.
        let total = crate::NOCHE.len();
        let mut texto = String::new();
        for numero in 0..total {
            // `get` devuelve `Some(resultado)` si ese golpe ya se jugó,
            // o `None` si todavía no.
            let marca = match self.ruta.get(numero) {
                Some(Resultado::Abierta) => estilo::exito("■"),
                Some(Resultado::Alarma) => estilo::peligro("X"),
                Some(Resultado::Huida) => estilo::tenue("»"),
                // `None if ...` es "None, y además se cumple esta condición".
                // (Si te han detenido, ya no hay caja "de ahora".)
                None if numero == self.ruta.len() && !self.esta_detenido() => {
                    estilo::dorado("►")
                }
                None => estilo::pintar("·", estilo::SOMBRA),
            };
            texto.push_str(&marca);
            texto.push(' ');
        }
        texto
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
