//! Las ruedas de una caja: cuál toca, cuáles esperan y todo lo que se recuerda mientras se juega.
//!
//! Aquí no se corrige nada: eso es de `evaluar`. Y las reglas (qué cuesta un fallo, cuándo se pregunta
//! por qué) las pone la partida.
//!
//! **Rust que se ve aquí:** la cola es un `Vec` con los números de las ruedas, no con las ruedas
//! (parada 10). Así `sacar` puede quitar un número de una lista y prestar, con `&mut`, la rueda que
//! está en la otra (parada 6).

use crate::mapa::{Mapa, ordenar};

use serde::Serialize;

use crate::baraja::Baraja;
use crate::contenido::{Caja, Catalogo, ConceptoId, RetoId};
use crate::dominio::{Desenlace, Talla};
use crate::evaluar::Respuesta;

/// Pilotos de alarma por caja. Con los tres encendidos, los fallos siguientes no suman más
/// (canon d.3).
pub const PILOTOS_POR_CAJA: u8 = 3;

/// Cuántas ruedas se juegan antes de que vuelva una fallada (canon d.4).
const RUEDAS_POR_DELANTE: usize = 2;

/// De dónde salen las preguntas de una rueda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Fuente {
    /// De una ranura de su caja, contando desde 0.
    Ranura(u8),
    /// De cualquier ranura del juego que practique esa llave: las ruedas de repaso y las
    /// intercaladas.
    Llave(ConceptoId),
}
json::variantes! { Fuente { Ranura(_), Llave(_) } }

/// Todo lo que se recuerda de una rueda mientras su caja no se empiece otra vez.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct EstadoRueda {
    pub fuente: Fuente,
    /// La pregunta que tiene puesta ahora.
    pub variante: RetoId,
    /// El orden en que se ven sus opciones.
    pub baraja: Baraja,
    /// Las que ya han salido, de la más antigua a la más reciente. La última es `variante`.
    pub vistas: Vec<RetoId>,
    pub alineada: bool,
    pub intentos: u8,
    /// Lo que queda de su botín, en %.
    pub factor: u8,
    /// Lo que ha dado al alinearse.
    pub botin: u32,
    /// Las pistas abiertas de la pregunta que tiene puesta.
    pub pistas: u8,
    /// La más profunda que se ha abierto en toda la rueda, y la más profunda que se ha pagado.
    pub pista_max: u8,
    pub pista_pagada: u8,
    /// Ya tuvo su estetoscopio gratis.
    pub gratis: bool,
    /// El minuto en que se puso esta pregunta.
    pub desde: u32,
    /// Cómo contará para la llave el próximo acierto, si antes hubo un tropiezo.
    pub tras: Option<Desenlace>,
    /// Se falló marcando «Lo sé».
    pub lo_sabia: bool,
    /// Se leyó la ficha del Escribano después de fallarla.
    pub ficha_leida: bool,
    /// Viene de un refuerzo de Reme: su próximo fallo no enciende piloto.
    pub tras_refuerzo: bool,
}
json::campos! {
    EstadoRueda {
        fuente, variante, baraja, vistas, alineada, intentos, factor, botin, pistas, pista_max,
        pista_pagada, gratis, desde, tras, lo_sabia, ficha_leida, tras_refuerzo
    }
}

impl EstadoRueda {
    pub fn nueva(fuente: Fuente, (variante, baraja): (RetoId, Baraja), ahora: u32) -> EstadoRueda {
        EstadoRueda {
            fuente,
            vistas: vec![variante.clone()],
            variante,
            baraja,
            alineada: false,
            intentos: 0,
            factor: 100,
            botin: 0,
            pistas: 0,
            pista_max: 0,
            pista_pagada: 0,
            gratis: false,
            desde: ahora,
            tras: None,
            lo_sabia: false,
            ficha_leida: false,
            tras_refuerzo: false,
        }
    }

    /// Cambia la pregunta. Lo que ya ha costado la rueda se queda; las pistas abiertas eran de la
    /// otra.
    pub fn poner_variante(&mut self, (variante, baraja): (RetoId, Baraja), ahora: u32) {
        self.vistas.retain(|v| *v != variante);
        self.vistas.push(variante.clone());
        self.variante = variante;
        self.baraja = baraja;
        self.pistas = 0;
        self.desde = ahora;
    }
}

/// «Bajar una marcha», que se ofrece cuando salta la alarma general.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Marcha {
    #[default]
    Normal,
    Ofrecida,
    /// Preguntas más sencillas, sin más pilotos y con la mitad del botín.
    Baja,
    Rechazada,
}
json::nombres! { Marcha { Normal, Ofrecida, Baja, Rechazada } }

/// Una respuesta correcta que espera a que se diga por qué.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct PorquePendiente {
    pub respuesta: Respuesta,
    /// Se marcó «Lo dudo».
    pub dudaba: bool,
}
json::campos! { PorquePendiente { respuesta, dudaba } }

/// Cómo estaba una llave antes de tocarla en esta caja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct LlaveAntes {
    pub talla: Talla,
    pub dientes: u8,
}
json::campos! { LlaveAntes { talla, dientes } }

/// Lo que se cobró al terminar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Cobro {
    pub bolsa: u32,
    pub prima: u32,
}
json::campos! { Cobro { bolsa, prima } }

/// Las ruedas se numeran desde 0 aquí dentro; al salir hacia la interfaz se les suma 1.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(crate) struct Ruedas {
    pub ruedas: Vec<EstadoRueda>,
    /// Las que faltan por alinear, en el orden en que se jugarán. La primera es la que toca.
    cola: Vec<u8>,
    pub pilotos: u8,
    /// El botín de las ruedas alineadas, que se cobra al abrir.
    pub bolsa: u32,
    pub alarma_general: bool,
    pub marcha: Marcha,
    /// El silenciador está puesto.
    pub silenciador: bool,
    /// La caja ya se había abierto antes.
    pub repetida: bool,
    pub porque: Option<PorquePendiente>,
    /// Reme ha ofrecido un refuerzo de esta llave.
    pub refuerzo: Option<ConceptoId>,
    pub llaves: Mapa<ConceptoId, LlaveAntes>,
    /// El oficio ganado en ella.
    pub oficio: u32,
    pub cobro: Option<Cobro>,
}
json::campos! {
    Ruedas {
        ruedas, cola, pilotos, bolsa, alarma_general, marcha, silenciador, repetida, porque,
        refuerzo, llaves, oficio, cobro
    }
}

impl Ruedas {
    pub fn nuevas(ruedas: Vec<EstadoRueda>) -> Ruedas {
        Ruedas {
            // El catálogo no admite más de 10 ruedas: el número siempre cabe en un `u8`.
            cola: (0..ruedas.len() as u8).collect(),
            ruedas,
            ..Ruedas::default()
        }
    }

    /// La rueda que toca, o `None` si ya no queda ninguna.
    pub fn actual(&self) -> Option<u8> {
        self.cola.first().copied()
    }

    /// Las ruedas que quedan por alinear.
    pub fn pendientes(&self) -> impl Iterator<Item = &EstadoRueda> {
        self.cola.iter().map(|n| &self.ruedas[usize::from(*n)])
    }

    pub fn total(&self) -> u8 {
        self.ruedas.len() as u8
    }

    pub fn alineadas(&self) -> u8 {
        self.ruedas.iter().filter(|r| r.alineada).count() as u8
    }

    /// Alinea la rueda que toca y la saca de la cola.
    pub fn alinear(&mut self) {
        if let Some(rueda) = self.sacar() {
            rueda.alineada = true;
        }
    }

    /// Saca de la cola la rueda que toca, se haya acertado o no: en las pruebas de acceso y en el
    /// contrarreloj cada una sale una sola vez.
    pub fn sacar(&mut self) -> Option<&mut EstadoRueda> {
        if self.cola.is_empty() {
            return None;
        }
        let rueda = &mut self.ruedas[usize::from(self.cola.remove(0))];
        rueda.intentos = rueda.intentos.saturating_add(1);
        Some(rueda)
    }

    /// Deja las cosas como están: se quedan las ruedas alineadas y las que faltaban se retiran.
    pub fn retirar_las_que_faltan(&mut self) {
        self.cola.clear();
        self.ruedas.retain(|r| r.alineada);
        self.porque = None;
        self.refuerzo = None;
    }

    /// Manda la rueda que toca detrás de las dos siguientes, o al final si quedan menos.
    pub fn aplazar(&mut self) {
        if let Some(numero) = self.actual() {
            self.sacar();
            self.cola
                .insert(RUEDAS_POR_DELANTE.min(self.cola.len()), numero);
        }
    }

    /// La rueda que se juega justo antes de `numero`, si ese tiene que esperar.
    pub fn vuelve_tras(&self, numero: u8) -> Option<u8> {
        let puesto = self.cola.iter().position(|n| *n == numero)?;
        self.cola[..puesto].last().copied()
    }

    /// ¿Le queda algún turno?
    pub fn espera(&self, numero: u8) -> bool {
        self.cola.contains(&numero)
    }

    /// Enciende un piloto. Devuelve `false` si ya estaban los tres encendidos.
    pub fn encender_piloto(&mut self) -> bool {
        let quedan_apagados = self.pilotos < PILOTOS_POR_CAJA;
        if quedan_apagados {
            self.pilotos += 1;
        }
        quedan_apagados
    }

    /// ¿Se ha usado alguna pista en ella?
    pub fn con_pistas(&self) -> bool {
        self.ruedas.iter().any(|r| r.pista_max > 0)
    }

    /// ¿Están bien las cuentas de este estado? Se comprueba al cargar una partida guardada.
    pub fn cuadra(&self) -> bool {
        let mut en_cola = self.cola.clone();
        ordenar(&mut en_cola);
        en_cola.dedup();
        // Cada rueda sin alinear espera su turno una sola vez, y ninguna alineada lo espera.
        en_cola.len() == self.cola.len()
            && self.ruedas.len() <= Catalogo::MAX_RUEDAS
            && en_cola.iter().all(|n| {
                self.ruedas
                    .get(usize::from(*n))
                    .is_some_and(|r| !r.alineada)
            })
            && self.pilotos <= PILOTOS_POR_CAJA
            && self.ruedas.iter().all(|r| {
                (1..=100).contains(&r.factor)
                    && r.pistas <= r.pista_max
                    && r.pista_max <= 3
                    && r.vistas.last() == Some(&r.variante)
            })
    }

    /// ¿Siguen existiendo sus preguntas? Un contenido más nuevo puede haber retirado alguna.
    pub fn encaja(&self, caja: Option<&Caja>, catalogo: &Catalogo) -> bool {
        self.ruedas.iter().all(|rueda| {
            let concepto = match (&rueda.fuente, caja) {
                (Fuente::Ranura(n), Some(caja)) => match caja.ranuras.get(usize::from(*n)) {
                    Some(ranura) if ranura.variantes.contains(&rueda.variante) => return true,
                    Some(ranura) => &ranura.concepto,
                    None => return false,
                },
                (Fuente::Ranura(_), None) => return false,
                (Fuente::Llave(concepto), _) => concepto,
            };
            catalogo
                .ranuras_de(concepto)
                .any(|(_, ranura)| ranura.variantes.contains(&rueda.variante))
        }) && caja.is_none_or(|c| {
            let suyas = |r: &&EstadoRueda| matches!(r.fuente, Fuente::Ranura(_));
            self.ruedas.iter().filter(suyas).count() == c.ranuras.len()
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cuatro() -> Ruedas {
        let rueda = |n: u8| {
            let variante = RetoId(format!("R00.{n}"));
            EstadoRueda::nueva(Fuente::Ranura(n), (variante, Baraja::default()), 0)
        };
        Ruedas::nuevas((0..4).map(rueda).collect())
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
        assert!(ruedas.cuadra());
    }

    #[test]
    fn no_hay_mas_de_tres_pilotos() {
        let mut ruedas = cuatro();
        let encendidos: Vec<bool> = (0..5).map(|_| ruedas.encender_piloto()).collect();
        assert_eq!(encendidos, [true, true, true, false, false]);
        assert_eq!(ruedas.pilotos, 3);
    }

    #[test]
    fn una_rueda_que_sale_una_vez_no_vuelve_aunque_se_falle() {
        let mut ruedas = cuatro();
        ruedas.sacar();
        assert!(!ruedas.espera(0));
        assert_eq!((ruedas.actual(), ruedas.alineadas()), (Some(1), 0));
        assert!(ruedas.cuadra());
    }
}
