//! El nombre de cada programa que se compila para comprobar un reto: `original`,
//! `aceptada copia=original.to_string()`, `trampa let paradas = 3;`...
//!
//! Con él se guarda en la instantánea (`verificar`) y con él se busca después (`compilar`). Sale de lo
//! que dice el reto y no de un número de orden, para que añadir una respuesta no cambie las demás.
//!
//! **Rust que se ve aquí:** las respuestas con varios huecos llegan en un `BTreeMap`, que siempre
//! se recorre en el mismo orden. Con un `HashMap`, el nombre podría cambiar de una vez a otra
//! (parada 10).

use std::collections::BTreeMap;

use super::fuente::*;

/// El programa del reto, con su respuesta canónica.
pub const ORIGINAL: &str = "original";
/// El ejemplo ya resuelto de la última pista.
pub const CHULETA: &str = "chuleta";

pub fn aceptada(hueco: &str, a: &Aceptada) -> String {
    format!("aceptada {hueco}={}", a.texto)
}

pub fn incorrecta(hueco: &str, i: &IncorrectaHueco) -> String {
    format!("incorrecta {hueco}={}", i.texto)
}

/// Una ficha en cada hueco, cuando se elige entre ellas.
pub fn fichas(valores: &BTreeMap<String, String>) -> String {
    format!("fichas {}", zonas(valores))
}

/// `n` empieza en 0, y el nombre, en 1.
pub fn solucion(n: usize) -> String {
    format!("solucion {}", n + 1)
}

pub fn combinacion_incorrecta(n: usize) -> String {
    format!("combinacion incorrecta {}", n + 1)
}

pub fn trampa(t: &Trampa) -> String {
    format!("trampa {}", t.texto.trim())
}

pub fn arreglo(a: &Arreglo) -> String {
    format!("arreglo {}", zonas(&a.zonas))
}

pub fn arreglo_incorrecto(a: &ArregloIncorrecto) -> String {
    format!("incorrecto {}", zonas(&a.zonas))
}

pub fn propuesta(p: &Propuesta) -> String {
    format!("propuesta {}", zonas(&p.zonas))
}

pub fn arreglo_de_linea(a: &ArregloLinea) -> String {
    format!("arreglo linea {}: {}", a.linea, a.texto.trim())
}

pub fn arreglo_de_linea_incorrecto(a: &ArregloLineaIncorrecto) -> String {
    format!("arreglo incorrecto linea {}: {}", a.linea, a.texto.trim())
}

/// Una combinación de fichas de `completar_match`: el brazo y su ficha.
pub fn paleta(fichas: &BTreeMap<String, String>) -> String {
    format!("paleta {}", zonas(fichas))
}

fn zonas(valores: &BTreeMap<String, String>) -> String {
    valores
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(", ")
}
