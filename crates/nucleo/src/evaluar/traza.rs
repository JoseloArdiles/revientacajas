//! Corregir la tabla de una traza (T10; plan maestro 6.7.6).
//!
//! La tabla buena la calculó el motor de memoria a partir del guion (`memoria::tabla`): aquí solo se
//! compara casilla a casilla.
//!
//! **Rust que se ve aquí:** `zip` recorre a la vez la tabla buena y la rellenada, primero por filas
//! y después por casillas (parada 15).

use super::{Correccion, Estado, Parte, misma_cantidad, no_encaja};
use crate::contenido::{FilaTraza, Vocabulario};
use crate::error::ErrorNucleo;
use crate::fichas::mismo_codigo;

/// Lo que se puede poner en una casilla cuando se pregunta por la propiedad. Son las palabras de
/// `memoria::tabla`; lo comprueba una prueba de xtask.
pub(crate) const ESTADOS: [&str; 6] = [
    "—",
    "dueño",
    "movido",
    "pase de visita",
    "pase de obra",
    "liberado",
];

/// Con el 90 % de las casillas bien, el reto está superado.
const ACIERTO_SOBRE_10: usize = 9;

// rayos-x: inicio traza
/// Casilla a casilla. Se perdona algún despiste: con el 90 % bien, el reto está superado.
pub(super) fn corregir(
    columnas: usize,
    vocabulario: Vocabulario,
    filas: &[FilaTraza],
    valores: &[Vec<String>],
) -> Result<Correccion, ErrorNucleo> {
    misma_cantidad(filas.len(), valores.len(), "filas")?;
    let mut partes = Vec::with_capacity(filas.len() * columnas);
    for (fila, puestos) in filas.iter().zip(valores) {
        misma_cantidad(columnas, puestos.len(), "columnas")?;
        for (bueno, puesto) in fila.valores.iter().zip(puestos) {
            if puesto.trim().is_empty() {
                return Err(no_encaja("queda alguna casilla sin rellenar"));
            }
            if vocabulario == Vocabulario::Propiedad && !ESTADOS.contains(&puesto.as_str()) {
                return Err(no_encaja("eso no es un estado de la tabla"));
            }
            partes.push(Parte::nueva(Estado::segun(igual(bueno, puesto)), None));
        }
    }
    let bien = partes.iter().filter(|p| p.estado == Estado::Bien).count();
    let superado = bien * 10 >= partes.len() * ACIERTO_SOBRE_10;
    Ok(Correccion {
        conjunto: Some(Parte::nueva(
            Estado::segun(superado),
            Some(format!("{bien} de {} casillas bien.", partes.len())),
        )),
        partes,
        ..Correccion::default()
    })
}
// rayos-x: fin

/// Al escribir valores da igual poner las comillas de un texto o no, y una raya corta por una larga.
fn igual(bueno: &str, puesto: &str) -> bool {
    let limpio = |texto: &str| match texto.trim() {
        "-" | "–" => "—".to_string(),
        otro => otro.trim_matches('"').to_string(),
    };
    mismo_codigo(&limpio(bueno), &limpio(puesto))
}
