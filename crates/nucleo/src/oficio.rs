//! El oficio y el rango: lo que premia el esfuerzo, se acierte o no (canon d.7). **Nunca baja.**
//!
//! **Rust que se ve aquí:** los puntos salen de un `match` con todos los motivos y sin `_`: un
//! motivo nuevo no compila hasta que se dice cuánto da (parada 8).

use serde::Serialize;

/// El oficio con el que se llega a cada rango, del 1 al 11. El 12, «Llave maestra de Herrumbre», no se
/// gana con puntos: llega al superar el reto final.
const UMBRALES: [u32; 11] = [
    0, 150, 500, 1_000, 1_800, 2_800, 4_000, 5_500, 7_300, 9_500, 12_500,
];
const RANGO_FINAL: u8 = 12;
/// Después del rango 12, una estrella por cada 3000 puntos por encima de 18 000.
const PRIMERA_ESTRELLA: u32 = 18_000;
const PUNTOS_POR_ESTRELLA: u32 = 3_000;

/// Lo que se puede ganar leyendo en un día, para que releer no sea una granja.
const TOPE_LECTURA: u32 = 60;
/// Y practicando llaves que aún no tocan.
const TOPE_PRACTICA: u32 = 100;

/// De dónde sale el oficio. Cada uno dice cuánto da.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum MotivoOficio {
    Rueda,
    RuedaDeRepaso,
    /// Una llave que aún no tocaba: con tope diario.
    RuedaDePractica,
    Caja,
    CajaDelDistrito,
    /// Retirar un pestillo o terminar la parada 0.
    Pestillo,
    LlaveTallada,
    LlavePulida,
    LlaveDesoxidada,
    /// Fichas, láminas, mensajes originales y el Libro: con tope diario.
    Lectura,
    TrabajitoDeLaNoche,
    GolpeDelDia,
    Taller,
}

impl MotivoOficio {
    /// Los puntos de una vez. Los de leer y los del taller cambian según qué: van aparte.
    pub(crate) fn puntos(self) -> u32 {
        match self {
            MotivoOficio::Rueda => 10,
            MotivoOficio::RuedaDeRepaso => 15,
            MotivoOficio::RuedaDePractica => 5,
            MotivoOficio::Caja => 20,
            MotivoOficio::CajaDelDistrito => 60,
            MotivoOficio::Pestillo => 100,
            MotivoOficio::LlaveTallada => 10,
            MotivoOficio::LlavePulida => 40,
            MotivoOficio::LlaveDesoxidada => 10,
            MotivoOficio::Lectura => 2,
            MotivoOficio::TrabajitoDeLaNoche => 30,
            MotivoOficio::GolpeDelDia => 40,
            MotivoOficio::Taller => 30,
        }
    }
}

/// Los puntos de siempre y lo que se lleva ganado hoy de lo que tiene tope.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(crate) struct Oficio {
    pub puntos: u32,
    /// El día al que pertenecen los dos de abajo.
    dia: u32,
    lectura_hoy: u32,
    practica_hoy: u32,
}
json::campos! { Oficio { puntos, dia, lectura_hoy, practica_hoy } }

impl Oficio {
    /// Suma puntos, sin pasar del tope del día si lo hay. Devuelve los que han entrado de verdad.
    pub fn sumar(&mut self, motivo: MotivoOficio, puntos: u32, hoy: u32) -> u32 {
        if self.dia != hoy {
            (self.dia, self.lectura_hoy, self.practica_hoy) = (hoy, 0, 0);
        }
        let con_tope = |gastado: &mut u32, tope: u32| {
            let entran = puntos.min(tope.saturating_sub(*gastado));
            *gastado += entran;
            entran
        };
        let entran = match motivo {
            MotivoOficio::Lectura => con_tope(&mut self.lectura_hoy, TOPE_LECTURA),
            MotivoOficio::RuedaDePractica => con_tope(&mut self.practica_hoy, TOPE_PRACTICA),
            _ => puntos,
        };
        self.puntos = self.puntos.saturating_add(entran);
        entran
    }

    /// Del 1 al 12.
    pub fn rango(&self, final_superado: bool) -> u8 {
        if final_superado {
            return RANGO_FINAL;
        }
        UMBRALES.iter().filter(|u| self.puntos >= **u).count() as u8
    }

    /// El oficio del rango que tiene y el del siguiente. En el 11 no hay siguiente: al 12 se llega con el
    /// reto final. Después, lo siguiente es una estrella.
    pub fn umbrales(&self, final_superado: bool) -> (u32, Option<u32>) {
        if final_superado {
            let estrellas = self.estrellas(true);
            // Una partida importada puede traer cualquier número: aquí no se desborda.
            let con = |cuantas: u32| {
                PRIMERA_ESTRELLA.saturating_add(cuantas.saturating_mul(PUNTOS_POR_ESTRELLA))
            };
            return match estrellas {
                0 => (0, Some(con(1))),
                _ => (con(estrellas), Some(con(estrellas + 1))),
            };
        }
        let rango = usize::from(self.rango(false));
        (UMBRALES[rango - 1], UMBRALES.get(rango).copied())
    }

    /// Las que se han ganado después del reto final. Antes de él no hay ninguna.
    pub fn estrellas(&self, final_superado: bool) -> u32 {
        match final_superado {
            true => self.puntos.saturating_sub(PRIMERA_ESTRELLA) / PUNTOS_POR_ESTRELLA,
            false => 0,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(puntos: u32) -> Oficio {
        Oficio {
            puntos,
            ..Oficio::default()
        }
    }

    #[test]
    fn rangos_y_estrellas() {
        let rangos = [0, 149, 150, 12_499, 12_500, 50_000].map(|p| con(p).rango(false));
        assert_eq!(rangos, [1, 1, 2, 10, 11, 11]);
        assert_eq!(con(9_000).rango(true), 12);
        assert_eq!(con(24_000).estrellas(true), 2);
        assert_eq!(con(24_000).estrellas(false), 0);
        assert_eq!(con(3_150).umbrales(false), (2_800, Some(4_000)));
        assert_eq!(con(13_000).umbrales(false), (12_500, None));
        // Con el reto final, hacia la estrella siguiente.
        let hacia = [9_000, 20_999, 21_000, 25_500].map(|p| con(p).umbrales(true));
        let primera = (0, Some(21_000));
        assert_eq!(hacia[..2], [primera, primera]);
        assert_eq!(hacia[2..], [(21_000, Some(24_000)), (24_000, Some(27_000))]);
        assert_eq!(con(u32::MAX).umbrales(true).1, Some(u32::MAX));
    }

    #[test]
    fn leer_y_practicar_tienen_tope_diario() {
        let mut oficio = Oficio::default();
        let mut leer = |puntos, dia| oficio.sumar(MotivoOficio::Lectura, puntos, dia);
        assert_eq!([leer(59, 1), leer(3, 1), leer(3, 1)], [59, 1, 0]);
        assert_eq!(leer(3, 2), 3); // otro día
        assert_eq!(oficio.sumar(MotivoOficio::RuedaDePractica, 101, 2), 100);
        // Lo demás no tiene tope.
        assert_eq!(oficio.sumar(MotivoOficio::Rueda, 500, 2), 500);
        assert_eq!(oficio.puntos, 663);
    }
}
