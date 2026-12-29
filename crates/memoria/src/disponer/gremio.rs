//! El Barrio de los Gremios (lámina L16): cada insignia con su lista de habilidades, y quien se examina, con las suyas.
//!
//! Las insignias y las ofertas ocupan el ancho entero. Quienes las llevan y las copias de un molde van de dos en dos, para
//! poder comparar una lista con la de al lado; en el móvil, una debajo de otra.
//!
//! **Rust que se ve aquí:** `a_medias` es un `Option<i32>`: o hay una mitad esperando compañera,
//! con su alto, o no hay ninguna. No hace falta un número inventado que quiera decir «nada» (parada
//! 8).

use super::{Caja, HUECO, Pieza, Plano, RELLENO_BANDEJA, TITULO_ZONA, nodo};
use crate::escena::{ClaseTarjeta, Tablero};

const CABECERA: i32 = 30;
const NOTA: i32 = 16;
/// Cada habilidad de la lista.
const RENGLON: i32 = 22;
/// Con menos sitio, no van dos en la misma fila.
const PARA_DOS: i32 = 400;

impl Plano<'_> {
    /// Devuelve el alto de la zona, como `colocar_tablero`.
    pub(super) fn colocar_gremio(&mut self, tablero: &Tablero, zona: Caja, reservado: i32) -> i32 {
        let sitio = self.nodos.len();
        let izquierda = zona.x + RELLENO_BANDEJA;
        let entero = zona.ancho - 2 * RELLENO_BANDEJA;
        let medio = (entero - HUECO) / 2;
        let mut y = zona.y + TITULO_ZONA;
        // El alto de una mitad que espera a otra a su derecha.
        let mut a_medias: Option<i32> = None;
        for t in &tablero.tarjetas {
            let mut gremio = self.escena.definiciones.gremio.iter();
            let lista = gremio
                .find(|g| g.tarjeta == t.id)
                .map_or_else(Vec::new, |g| g.lista.clone());
            let con_nota = if t.detalle.is_empty() { 0 } else { NOTA };
            let con_lista = if lista.is_empty() { 0 } else { 6 };
            let alto = CABECERA + con_nota + RENGLON * lista.len() as i32 + con_lista;
            let media = entero >= PARA_DOS
                && matches!(t.clase, ClaseTarjeta::Gremial | ClaseTarjeta::Copia);
            let segunda = media && a_medias.is_some();
            if let Some(otro) = a_medias.filter(|_| !media) {
                y += otro + HUECO;
                a_medias = None;
            }
            let caja = Caja {
                x: if segunda {
                    izquierda + medio + HUECO
                } else {
                    izquierda
                },
                y,
                ancho: if media { medio } else { entero },
                alto,
            };
            let pieza = Pieza::Gremio {
                gremio: t.clase,
                titulo: t.titulo.clone(),
                nota: t.detalle.clone(),
                lista,
                estado: t.estado,
            };
            self.nodos.push(nodo(&t.id, caja, pieza));
            a_medias = match a_medias {
                None if media => Some(alto),
                otro => {
                    y += alto.max(otro.unwrap_or(0)) + HUECO;
                    None
                }
            };
        }
        y += a_medias.map_or(0, |alto| alto + HUECO);
        let alto = (y - zona.y).max(TITULO_ZONA + RENGLON).max(reservado);
        let casa = Pieza::Zona {
            titulo: "La casa del gremio".into(),
            vacia: tablero.tarjetas.is_empty(),
        };
        self.nodos
            .insert(sitio, nodo("zona-tablero", Caja { alto, ..zona }, casa));
        alto
    }
}
