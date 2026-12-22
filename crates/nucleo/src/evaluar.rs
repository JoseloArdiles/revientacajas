//! Decidir si una respuesta vale. Es pura: solo dice qué pasó; las consecuencias (alinear la rueda,
//! encender un piloto...) las aplica la partida (plan maestro 6.7.7).
//!
//! De momento solo sabe corregir «¿Compila?» con dos respuestas. Aquí llegan con NR04 los demás
//! tipos y los veredictos que les hacen falta: válida con nota, «casi» y desconocida (6.7.6).

use crate::contenido::{Respuesta, Reto};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Veredicto {
    /// La respuesta es correcta: la rueda se alinea.
    Abierta,
    /// La respuesta es incorrecta.
    Alarma,
}

pub(crate) fn evaluar(reto: &Reto, respuesta: Respuesta) -> Veredicto {
    if respuesta == reto.respuesta {
        Veredicto::Abierta
    } else {
        Veredicto::Alarma
    }
}
