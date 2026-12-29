//! El orden en que se ofrecen las opciones de un reto (plan maestro 3.3.1: «opciones barajadas
//! siempre»).
//!
//! **Rust que se ve aquí:** un *tuple struct*. Por dentro es un `u64`, pero el compilador no deja
//! confundirlo con cualquier otro número (parada 7). Como es `Copy`, `barajar` recibe `self` y la
//! baraja sigue sirviendo después (parada 5).

use serde::Serialize;

use crate::azar::Azar;

/// Cómo están barajadas las opciones de una rueda. Es un número al azar que se guarda con la rueda:
/// con él, la vista y la corrección ponen las opciones en el mismo orden sin tener que guardarlo, y al
/// volver a abrir la partida siguen donde estaban.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(transparent)]
pub struct Baraja(pub u64);
json::envoltura!(Baraja);

impl Baraja {
    pub(crate) fn nueva(azar: &mut Azar) -> Baraja {
        Baraja(azar.siguiente())
    }

    /// La lista, barajada. Con la misma baraja y la misma lista, siempre queda igual.
    pub(crate) fn barajar<T>(self, mut lista: Vec<T>) -> Vec<T> {
        Azar::desde_semilla(self.0).barajar(&mut lista);
        lista
    }
}
