//! Los **tiempos de vida** de los pases (NLL, plan 6.9.4).
//!
//! Desde Rust 2018 un préstamo vive hasta su **último uso**, no hasta la `}`: enseñar la regla
//! antigua sería enseñar algo falso. Para saber cuál es el último hay que haber leído el programa
//! entero, así que el guion se recorre dos veces:
//!
//! 1. La primera vez se aplica todo sin comprobar nada y se apunta cada uso de cada pase, con la
//!    hora de un reloj que avanza un poco con cada cosa que pasa.
//! 2. La segunda, cada pase nace sabiendo cuándo se va a usar, y el comprobador puede decidir si
//!    sigue vivo: lo está si le queda algún uso por delante.
//!
//! Los pases se reconocen por su `id` y no por el nombre de la variable. Así no se confunden dos
//! variables que se llaman igual, y guardar otro pase en la misma variable acorta la vida del viejo.
//!
//! Que la vida se calcule para todo el programa no quiere decir que la lámina la enseñe entera
//! desde el principio: antes de responder, la cinta se dibuja abierta hasta la línea actual
//! (6.9.7).
//!
//! Es lo que cuenta la parada 6: un préstamo dura hasta su último uso.

use crate::escena::Id;

/// Un uso de un pase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uso {
    pub(crate) reloj: u32,
    /// Índice del paso.
    pub(crate) paso: usize,
    /// Por qué línea va cada función en ese momento, de la primera bandeja a la de arriba. Lo que se
    /// usa dentro de una función cuenta, para quien la llamó, en la línea de la llamada.
    pub(crate) lineas: Vec<u16>,
}

impl Uso {
    /// La línea del uso, vista desde la bandeja número `bandeja`.
    pub(crate) fn linea(&self, bandeja: usize) -> u16 {
        let ultima = self.lineas.len().saturating_sub(1);
        self.lineas
            .get(bandeja.min(ultima))
            .copied()
            .unwrap_or_default()
    }
}

/// Los usos de cada pase, en orden.
pub type Vidas = Vec<(Id, Vec<Uso>)>;

/// Junta por pase los usos apuntados en la primera pasada.
pub(crate) fn calcular(apuntes: Vec<(Id, Uso)>) -> Vidas {
    let mut vidas = Vidas::new();
    for (pase, uso) in apuntes {
        match vidas.iter_mut().find(|(id, _)| *id == pase) {
            Some((_, usos)) => usos.push(uso),
            None => vidas.push((pase, vec![uso])),
        }
    }
    vidas
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_linea_depende_de_quien_mira() {
        // `main` va por la línea 8, que llama a una función que va por la 2.
        let uso = Uso {
            reloj: 1,
            paso: 0,
            lineas: vec![8, 2],
        };
        assert_eq!((uso.linea(0), uso.linea(1), uso.linea(5)), (8, 2, 2));
    }
}
