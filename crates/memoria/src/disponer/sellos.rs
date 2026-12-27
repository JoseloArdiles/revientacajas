//! La Torre del Reloj (lámina L17): cada firma, con los pases que entran a la izquierda, el que sale a la derecha y, debajo,
//! los tres sellos del Escribano.
//!
//! **Rust que se ve aquí:** esto es otro trozo de `impl Plano`. Los métodos de un tipo se pueden
//! repartir en varios archivos, y un módulo ve lo privado de los que lo contienen (parada 9).

use super::{Caja, HUECO, Pieza, Plano, RELLENO_BANDEJA, TITULO_ZONA, nodo};
use crate::escena::Tablero;

const CABECERA: i32 = 30;
/// Cada pase que entra. Encima de su anilla va el nombre del hilo.
const CABO: i32 = 34;
/// Cada sello.
const RENGLON: i32 = 24;

impl Plano<'_> {
    /// Devuelve el alto de la zona, como `colocar_tablero`.
    pub(super) fn colocar_sellos(&mut self, tablero: &Tablero, zona: Caja, reservado: i32) -> i32 {
        let sitio = self.nodos.len();
        let mut y = zona.y + TITULO_ZONA;
        for f in &self.escena.definiciones.firmas {
            let Some(t) = tablero.tarjetas.iter().find(|t| t.id == f.tarjeta) else {
                continue;
            };
            let filas = f.cabos.len().max(1) as i32;
            let sellos = f.sellos.len() as i32;
            let alto =
                CABECERA + CABO * filas + 6 + if sellos > 0 { RENGLON * sellos + 8 } else { 0 };
            let caja = Caja {
                x: zona.x + RELLENO_BANDEJA,
                y,
                ancho: zona.ancho - 2 * RELLENO_BANDEJA,
                alto,
            };
            let pieza = Pieza::Firma {
                titulo: f.titulo.clone(),
                cabos: f.cabos.clone(),
                salida: f.salida.clone(),
                sellos: f.sellos.clone(),
                estado: t.estado,
            };
            self.nodos.push(nodo(&t.id, caja, pieza));
            y += alto + HUECO;
        }
        let alto = (y - zona.y).max(TITULO_ZONA + CABO).max(reservado);
        let casa = Pieza::Zona {
            titulo: "La mesa del Escribano".into(),
            vacia: tablero.tarjetas.is_empty(),
        };
        self.nodos
            .insert(sitio, nodo("zona-tablero", Caja { alto, ..zona }, casa));
        alto
    }
}
