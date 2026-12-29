//! Lo que se ofrece para elegir, en el orden en que se ve.
//!
//! La vista y la corrección usan las mismas funciones: así «la segunda opción» es la misma para quien
//! juega y para el núcleo.
//!
//! **Rust que se ve aquí:** `Cow` guarda un préstamo o un valor propio. Las opciones del contenido
//! se prestan; la salida de verdad, que no está en esa lista, se crea aquí y necesita dueño
//! (paradas 5 y 6).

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
    lista.push(suelta(real.clone(), true));
    Ofrecidas(baraja.barajar(lista))
}

/// Los mensajes que se ofrecen a quien marca un pánico donde no lo hay: si no saliera ninguno, marcar la
/// casilla ya diría la respuesta.
const MENSAJES_CORRIENTES: [&str; 4] = [
    "index out of bounds: the len is 3 but the index is 3",
    "called `Option::unwrap()` on a `None` value",
    "attempt to divide by zero",
    "attempt to subtract with overflow",
];

/// Los mensajes entre los que se elige en «¿Qué imprime?», después de marcar que el programa entra en
/// pánico: el de verdad y los equivocados del contenido.
pub(crate) fn mensajes<'a>(
    baraja: Baraja,
    real: Option<&str>,
    equivocados: &'a [Conocida],
) -> Ofrecidas<'a, String> {
    let mut lista = en_orden(equivocados).0;
    if lista.is_empty() {
        let otros = MENSAJES_CORRIENTES.iter().filter(|m| Some(**m) != real);
        lista.extend(otros.map(|m| suelta(m.to_string(), false)));
    }
    let Some(real) = real else {
        return Ofrecidas(lista);
    };
    lista.push(suelta(real.to_string(), true));
    Ofrecidas(baraja.barajar(lista))
}

/// Una de la que solo se sabe si es la buena.
fn suelta<'a, T: Clone>(valor: T, correcta: bool) -> Cow<'a, Conocida<T>> {
    Cow::Owned(Conocida {
        valor,
        correcta,
        comentario: None,
        malentendido: None,
        dictamen: None,
    })
}

impl<T: Clone> Ofrecidas<'_, T> {
    /// Lo que se ve de cada una.
    pub fn valores(&self) -> Vec<T> {
        self.0.iter().map(|o| o.valor.clone()).collect()
    }

    /// La que se ve en el puesto `indice`, contando desde 0.
    pub fn elegida(&self, indice: u8) -> Result<&Conocida<T>, ErrorNucleo> {
        self.0
            .get(usize::from(indice))
            .map(Cow::as_ref)
            .ok_or_else(|| no_encaja(format!("no hay opción {indice}")))
    }

    /// Varias, en el orden en que se marcaron. Si una no existe, es un error entero.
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
