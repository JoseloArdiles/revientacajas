//! El organigrama del Ayuntamiento (lámina L13): los módulos, uno dentro de otro, con sus puertas.
//!
//! El edificio es el *crate*. Cada módulo es un recuadro con sus despachos dentro, así que se ve quién está dentro de
//! qué: es lo que decide quién puede pasar. Fuera, debajo, los archivos sin dar de alta y los otros *crates*. Encima de
//! todo, el camino que se ha seguido en el paso, por los pasillos.
//!
//! **Rust que se ve aquí:** los módulos son la parada 9. Un despacho se coloca con todo lo que
//! lleva dentro, así que `colocar_despacho` se llama a sí misma, y su alto no se sabe hasta que
//! vuelve.

use super::{Caja, HUECO, Pieza, Plano, Punto, RELLENO_BANDEJA, TITULO_ZONA, nodo};
use crate::escena::{Despacho, EstadoTarjeta, Tablero};
use crate::guion::ClaseDespacho;
use crate::texto::Texto;

const FILA: i32 = 30;
/// Lo que crece una fila con una nota debajo del nombre: `tienda.rs`, `banda::Ladron`.
const NOTA: i32 = 16;
/// Lo que se mete hacia dentro lo que hay en un módulo. El pasillo va por ese margen, sin tapar las puertas.
const SANGRIA: i32 = 16;
const ENTRE: i32 = 6;
/// Delante de la puerta, desde la esquina de su despacho, y el pasillo, a su izquierda.
const PUERTA: i32 = 8;
const PASILLO: i32 = -8;

impl Plano<'_> {
    /// Devuelve el alto de la zona, como `colocar_tablero`.
    pub(super) fn colocar_organigrama(
        &mut self,
        tablero: &Tablero,
        zona: Caja,
        reservado: i32,
    ) -> i32 {
        let sitio = self.nodos.len();
        let despachos = &self.escena.definiciones.despachos;
        let fuera =
            |d: &Despacho| matches!(d.clase, ClaseDespacho::Archivo | ClaseDespacho::Edificio);
        let margen = RELLENO_BANDEJA - PASILLO;
        let mut caja = Caja {
            x: zona.x + margen,
            y: zona.y + TITULO_ZONA,
            ancho: zona.ancho - margen - RELLENO_BANDEJA,
            alto: 0,
        };
        for d in despachos {
            if d.ruta.donde("::").is_none() && !fuera(d) {
                caja.y += self.colocar_despacho(d, tablero, caja) + ENTRE;
            }
        }
        let alto = caja.y - zona.y + HUECO;
        let edificio = Pieza::Zona {
            titulo: "El edificio (crate)".into(),
            vacia: tablero.tarjetas.is_empty(),
        };
        let zona = Caja { alto, ..zona };
        self.nodos
            .insert(sitio, nodo("zona-tablero", zona, edificio));
        caja.y = zona.y + alto + HUECO;
        for d in despachos {
            if fuera(d) {
                caja.y += self.colocar_despacho(d, tablero, caja) + ENTRE;
            }
        }
        self.colocar_camino(tablero, zona);
        (caja.y - zona.y - HUECO).max(reservado)
    }

    /// Un despacho con todo lo que tiene dentro. Devuelve su alto.
    fn colocar_despacho(&mut self, d: &Despacho, tablero: &Tablero, caja: Caja) -> i32 {
        let sitio = self.nodos.len();
        let cabecera = FILA + if d.nota.is_some() { NOTA } else { 0 };
        let mut dentro = Caja {
            x: caja.x + SANGRIA,
            y: caja.y + cabecera,
            ancho: caja.ancho - SANGRIA - ENTRE,
            alto: 0,
        };
        for h in &self.escena.definiciones.despachos {
            if h.ruta
                .partido_al_final("::")
                .is_some_and(|(p, _)| p == d.ruta)
            {
                dentro.y += self.colocar_despacho(h, tablero, dentro) + ENTRE;
            }
        }
        let alto = dentro.y - caja.y;
        let tarjeta = tablero.tarjetas.iter().find(|t| t.id == d.tarjeta);
        let pieza = Pieza::Despacho {
            despacho: d.clase,
            nombre: d.ruta.ultimo_nombre().into(),
            nota: d.nota.clone(),
            publico: d.publico,
            estado: tarjeta.map_or(EstadoTarjeta::Quieta, |t| t.estado),
        };
        self.nodos
            .insert(sitio, nodo(&d.tarjeta, Caja { alto, ..caja }, pieza));
        alto
    }

    /// De puerta en puerta: se sale al pasillo de la siguiente, se sigue hasta su altura y se entra. Al subir al departamento
    /// padre, por el pasillo de dentro.
    fn colocar_camino(&mut self, tablero: &Tablero, zona: Caja) {
        let mut puntos: Vec<Punto> = Vec::new();
        let camino = &self.escena.definiciones.camino;
        for id in camino {
            let Some(n) = self.nodos.iter().find(|n| n.id == *id) else {
                continue;
            };
            let (x, y) = (n.x - zona.x, n.y - zona.y + FILA / 2);
            if let Some(antes) = puntos.last().copied() {
                let sube = antes.x > x + PUERTA && (y..y + n.alto).contains(&antes.y);
                let x = if sube { antes.x - PUERTA } else { x } + PASILLO;
                puntos.push(Punto { x, y: antes.y });
                puntos.push(Punto { x, y });
            }
            puntos.push(Punto { x: x + PUERTA, y });
        }
        let ultima = tablero
            .tarjetas
            .iter()
            .find(|t| camino.last() == Some(&t.id));
        if let Some(ultima) = ultima.filter(|_| puntos.len() > 1) {
            let cortado = matches!(ultima.estado, EstadoTarjeta::Mal | EstadoTarjeta::Falta);
            self.nodos
                .push(nodo("camino", zona, Pieza::Camino { puntos, cortado }));
        }
    }
}
