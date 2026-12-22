//! Las ruedas de una caja: cuál toca, cuáles esperan y cuántos pilotos hay encendidos.
//!
//! Aquí no se corrige nada ni se cuentan monedas. La economía (bolsa, prima, alarma general y
//! silenciador) se apoyará en estos datos cuando llegue NR06.

use serde::{Deserialize, Serialize};

use crate::baraja::Baraja;
use crate::contenido::{Caja, RetoId};

/// Pilotos de alarma por caja. Con los tres encendidos, los fallos siguientes no suman más
/// (canon d.3).
pub const PILOTOS_POR_CAJA: u8 = 3;

/// Cuántas ruedas se juegan antes de que vuelva una fallada (canon d.4).
const RUEDAS_POR_DELANTE: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EstadoRueda {
    /// La pregunta que tiene puesta ahora.
    pub variante: RetoId,
    /// El orden en que se ven sus opciones.
    #[serde(default)]
    pub baraja: Baraja,
    /// Las que ya han salido, de la más antigua a la más reciente. La última es `variante`.
    pub vistas: Vec<RetoId>,
    pub alineada: bool,
    pub intentos: u8,
}

impl EstadoRueda {
    fn nueva((variante, baraja): (RetoId, Baraja)) -> EstadoRueda {
        EstadoRueda {
            vistas: vec![variante.clone()],
            variante,
            baraja,
            alineada: false,
            intentos: 0,
        }
    }

    pub fn poner_variante(&mut self, variante: RetoId, baraja: Baraja) {
        self.vistas.retain(|v| *v != variante);
        self.vistas.push(variante.clone());
        self.variante = variante;
        self.baraja = baraja;
    }
}

/// Las ruedas se numeran desde 0 aquí dentro; al salir hacia la interfaz se les suma 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Ruedas {
    pub ruedas: Vec<EstadoRueda>,
    /// Las que faltan por alinear, en el orden en que se jugarán. La primera es la que toca.
    cola: Vec<u8>,
    pub pilotos: u8,
}

impl Ruedas {
    pub fn nuevas(variantes: Vec<(RetoId, Baraja)>) -> Ruedas {
        Ruedas {
            // El catálogo no admite más de 10 ruedas: el número siempre cabe en un `u8`.
            cola: (0..variantes.len() as u8).collect(),
            ruedas: variantes.into_iter().map(EstadoRueda::nueva).collect(),
            pilotos: 0,
        }
    }

    /// La rueda que toca, o `None` si ya están todas alineadas.
    pub fn actual(&self) -> Option<u8> {
        self.cola.first().copied()
    }

    pub fn total(&self) -> u8 {
        self.ruedas.len() as u8
    }

    pub fn alineadas(&self) -> u8 {
        self.total() - self.cola.len() as u8
    }

    /// Alinea la rueda que toca y la saca de la cola.
    pub fn alinear(&mut self) {
        if !self.cola.is_empty() {
            let rueda = &mut self.ruedas[usize::from(self.cola.remove(0))];
            rueda.alineada = true;
            rueda.intentos = rueda.intentos.saturating_add(1);
        }
    }

    /// Manda la rueda que toca detrás de las dos siguientes, o al final si quedan menos.
    pub fn aplazar(&mut self) {
        if !self.cola.is_empty() {
            let numero = self.cola.remove(0);
            let rueda = &mut self.ruedas[usize::from(numero)];
            rueda.intentos = rueda.intentos.saturating_add(1);
            self.cola
                .insert(RUEDAS_POR_DELANTE.min(self.cola.len()), numero);
        }
    }

    /// La rueda que se juega justo antes de `numero`, si ese tiene que esperar.
    pub fn vuelve_tras(&self, numero: u8) -> Option<u8> {
        let puesto = self.cola.iter().position(|n| *n == numero)?;
        self.cola[..puesto].last().copied()
    }

    /// Enciende un piloto. Devuelve `false` si ya estaban los tres encendidos.
    pub fn encender_piloto(&mut self) -> bool {
        let quedan_apagados = self.pilotos < PILOTOS_POR_CAJA;
        if quedan_apagados {
            self.pilotos += 1;
        }
        quedan_apagados
    }

    /// ¿Encaja este estado con la caja del contenido? Se comprueba al cargar una partida guardada.
    pub fn es_valida(&self, caja: &Caja) -> bool {
        // La cola tiene, una vez cada una, justo las ruedas sin alinear.
        let mut en_cola = self.cola.clone();
        en_cola.sort();
        let sin_alinear: Vec<u8> = (0..self.total())
            .filter(|n| !self.ruedas[usize::from(*n)].alineada)
            .collect();
        en_cola == sin_alinear
            && self.pilotos <= PILOTOS_POR_CAJA
            && self.ruedas.len() == caja.ranuras.len()
            && self.ruedas.iter().zip(&caja.ranuras).all(|(r, ranura)| {
                r.vistas.last() == Some(&r.variante)
                    && r.vistas.iter().all(|v| ranura.variantes.contains(v))
            })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cuatro() -> Ruedas {
        Ruedas::nuevas(
            (1..=4)
                .map(|n| (RetoId(format!("R00.{n}")), Baraja::default()))
                .collect(),
        )
    }

    #[test]
    fn la_rueda_aplazada_vuelve_con_dos_por_delante() {
        let mut ruedas = cuatro();
        ruedas.aplazar();
        assert_eq!(ruedas.cola, [1, 2, 0, 3]);
        assert_eq!(ruedas.vuelve_tras(0), Some(2));
        assert_eq!(ruedas.alineadas(), 0);
    }

    #[test]
    fn si_quedan_menos_va_al_final_y_la_ultima_vuelve_al_momento() {
        let mut ruedas = cuatro();
        ruedas.alinear();
        ruedas.alinear();
        ruedas.aplazar();
        assert_eq!(ruedas.cola, [3, 2]);
        ruedas.alinear();
        ruedas.aplazar();
        assert_eq!(ruedas.cola, [2]);
        assert_eq!(ruedas.vuelve_tras(2), None);
        ruedas.alinear();
        assert_eq!((ruedas.actual(), ruedas.alineadas()), (None, 4));
    }

    #[test]
    fn no_hay_mas_de_tres_pilotos() {
        let mut ruedas = cuatro();
        let encendidos: Vec<bool> = (0..5).map(|_| ruedas.encender_piloto()).collect();
        assert_eq!(encendidos, [true, true, true, false, false]);
        assert_eq!(ruedas.pilotos, 3);
    }
}
