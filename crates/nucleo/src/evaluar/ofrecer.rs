//! Lo que se ofrece para elegir, en el orden en que se ve.
//!
//! La vista y la corrección usan las mismas funciones: así «la segunda opción» es la misma para quien
//! juega y para el núcleo.

use std::borrow::Cow;

use super::{no_encaja, sin_correcta};
use crate::baraja::Baraja;
use crate::contenido::{Conocida, Reto, Salida};
use crate::error::ErrorNucleo;

/// Una lista de opciones, ya en su orden.
pub(crate) struct Ofrecidas<'a, T: Clone>(Vec<Cow<'a, Conocida<T>>>);

/// Las opciones de «opción múltiple»: barajadas, salvo que tengan un orden natural.
pub(crate) fn opciones<T: Clone>(
    baraja: Baraja,
    orden_fijo: bool,
    lista: &[Conocida<T>],
) -> Ofrecidas<'_, T> {
    match orden_fijo {
        true => en_orden(lista),
        false => barajadas(baraja, lista),
    }
}

pub(crate) fn en_orden<T: Clone>(lista: &[Conocida<T>]) -> Ofrecidas<'_, T> {
    Ofrecidas(lista.iter().map(Cow::Borrowed).collect())
}

pub(crate) fn barajadas<T: Clone>(baraja: Baraja, lista: &[Conocida<T>]) -> Ofrecidas<'_, T> {
    Ofrecidas(baraja.barajar(en_orden(lista).0))
}

/// Las salidas entre las que se elige en «¿Qué imprime?»: la real, que no está en la lista de
/// equivocadas, y las demás.
pub(crate) fn candidatas<'a>(
    baraja: Baraja,
    real: &Salida,
    equivocadas: &'a [Conocida<Salida>],
) -> Ofrecidas<'a, Salida> {
    let mut lista = en_orden(equivocadas).0;
    lista.push(Cow::Owned(Conocida {
        valor: real.clone(),
        correcta: true,
        comentario: None,
        malentendido: None,
        dictamen: None,
    }));
    Ofrecidas(baraja.barajar(lista))
}

impl<T: Clone> Ofrecidas<'_, T> {
    /// Lo que se ve de cada una.
    pub fn valores(&self) -> Vec<T> {
        self.0.iter().map(|o| o.valor.clone()).collect()
    }

    pub fn elegida(&self, indice: u8) -> Result<&Conocida<T>, ErrorNucleo> {
        self.0
            .get(usize::from(indice))
            .map(Cow::as_ref)
            .ok_or_else(|| no_encaja(format!("no hay opción {indice}")))
    }

    pub fn elegidas(&self, indices: &[u8]) -> Result<Vec<&Conocida<T>>, ErrorNucleo> {
        indices.iter().map(|i| self.elegida(*i)).collect()
    }

    /// Las correctas, con su puesto.
    pub fn correctas(&self) -> impl Iterator<Item = (u8, &Conocida<T>)> {
        (0u8..)
            .zip(self.0.iter().map(Cow::as_ref))
            .filter(|(_, o)| o.correcta)
    }

    /// La correcta, cuando solo hay una.
    pub fn correcta(&self, reto: &Reto) -> Result<(u8, &Conocida<T>), ErrorNucleo> {
        self.correctas().next().ok_or_else(|| sin_correcta(reto))
    }
}
