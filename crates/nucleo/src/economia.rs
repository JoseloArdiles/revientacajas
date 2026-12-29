//! El botín: cuánto da cada rueda, qué se queda el Tuerto y qué prima hay al abrir (canon d.5 y d.6).
//!
//! Aquí solo hay cuentas. Quién gana qué, y cuándo, lo decide la partida.
//!
//! **Rust que se ve aquí:** `checked_sub` da `None` si no llega el dinero, en vez de un
//! desbordamiento (parada 2); `ok_or_else` lo convierte en error y `?` lo devuelve antes de tocar
//! nada (parada 11).

use serde::Serialize;

use crate::contenido::{Caja, ClaseCaja, Parada};
use crate::error::ErrorNucleo;
use crate::perfil::Dificultad;

/// Con lo que se empieza, como en el juego de terminal.
const MONEDAS_AL_EMPEZAR: u32 = 60;
/// Lo que da la taquilla de la estación, para que el primer bolsillo no esté vacío.
pub(crate) const BOTIN_TAQUILLA: u32 = 20;
pub(crate) const PRECIO_SILENCIADOR: u32 = 30;
/// Los que caben en el bolsillo.
pub(crate) const MAX_SILENCIADORES: u8 = 3;
/// Repetir una caja ya abierta da la cuarta parte.
const PORCENTAJE_REPETIDA: u32 = 25;
/// Con una marcha menos, la mitad.
const PORCENTAJE_MARCHA_BAJA: u32 = 50;
/// Lo que da cada fase del Banco Central, repartido entre sus pasos.
const BOTIN_FASE_DEL_BANCO: u32 = 100;
/// Y lo que da abrir su cámara.
pub(crate) const BOTIN_CAMARA: u32 = 500;

/// El monedero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Economia {
    pub monedas: u32,
    /// Todo lo que ha entrado y ha salido desde el principio.
    pub ganado: u32,
    pub gastado: u32,
    pub silenciadores: u8,
}
json::campos! { Economia { monedas, ganado, gastado, silenciadores } }

impl Default for Economia {
    fn default() -> Economia {
        Economia {
            monedas: MONEDAS_AL_EMPEZAR,
            ganado: 0,
            gastado: 0,
            silenciadores: 0,
        }
    }
}

impl Economia {
    pub fn ganar(&mut self, monedas: u32) {
        self.monedas = self.monedas.saturating_add(monedas);
        self.ganado = self.ganado.saturating_add(monedas);
    }

    /// Paga, si llega. «Aquí no se fía, colega»: no hay deudas.
    pub fn pagar(&mut self, precio: u32) -> Result<(), ErrorNucleo> {
        self.monedas =
            self.monedas
                .checked_sub(precio)
                .ok_or_else(|| ErrorNucleo::FaltanMonedas {
                    faltan: precio - self.monedas,
                })?;
        self.gastado = self.gastado.saturating_add(precio);
        Ok(())
    }

    /// Deshace una compra: vuelve el dinero y deja de contar como gastado.
    pub fn devolver(&mut self, precio: u32) {
        self.monedas = self.monedas.saturating_add(precio);
        self.gastado = self.gastado.saturating_sub(precio);
    }
}

/// Cómo tropezó quien juega en una rueda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tropiezo {
    /// Una respuesta mala.
    Fallo,
    /// «No lo sé todavía» o «casi».
    NoLoSe,
}

/// Lo que queda del factor de una rueda, en %, después de un tropiezo. Nunca baja del 10 %.
///
/// Con el 40 % y el 60 %, responder compensa si se acierta más de una vez de cada tres. Adivinar entre
/// cuatro opciones, no.
pub(crate) fn factor_tras(factor: u8, tropiezo: Tropiezo) -> u8 {
    let queda = match tropiezo {
        Tropiezo::Fallo => 40,
        Tropiezo::NoLoSe => 60,
    };
    (u32::from(factor) * queda / 100).max(10) as u8
}

/// El % de la rueda que se queda quien juega según la pista más profunda que ha pagado: 0 ninguna,
/// 1 estetoscopio, 2 rayos X, 3 chuleta. El resto es del Tuerto.
pub(crate) fn queda_tras_pista(dificultad: Dificultad, pista: u8) -> u32 {
    let [estetoscopio, rayos_x, chuleta] = match dificultad {
        Dificultad::Aprendiz => [100, 75, 50],
        Dificultad::Oficial => [75, 50, 25],
        Dificultad::Maestro => [60, 35, 15],
    };
    match pista {
        0 => 100,
        1 => estetoscopio,
        2 => rayos_x,
        _ => chuleta,
    }
}

/// Todo lo que decide el botín de una rueda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Botin {
    pub base: u32,
    pub factor: u8,
    pub pista: u8,
    /// Encajó con dudas: falló la pregunta del porqué.
    pub con_dudas: bool,
    pub marcha_baja: bool,
    pub repetida: bool,
}

impl Botin {
    /// Multiplica la base por todos los porcentajes: el factor, la pista, las dudas, la marcha, si
    /// es repetida y la dificultad.
    pub fn calcular(self, dificultad: Dificultad) -> u32 {
        let si = |cumple: bool, porcentaje: u32| if cumple { porcentaje } else { 100 };
        let porcentajes = [
            u32::from(self.factor),
            queda_tras_pista(dificultad, self.pista),
            si(self.con_dudas, 50),
            si(self.marcha_baja, PORCENTAJE_MARCHA_BAJA),
            si(self.repetida, PORCENTAJE_REPETIDA),
            si(dificultad == Dificultad::Maestro, 150),
        ];
        // Se divide una sola vez, al final, para no perder monedas por el camino.
        let mut arriba = u64::from(self.base);
        let mut abajo = 1u64;
        for porcentaje in porcentajes {
            arriba *= u64::from(porcentaje);
            abajo *= 100;
        }
        (arriba / abajo) as u32
    }
}

/// Lo que vale una rueda de esta caja sin ningún descuento. `numero` empieza en 0.
pub(crate) fn valor_de_la_rueda(caja: &Caja, numero: u8) -> u32 {
    match caja.clase {
        ClaseCaja::Taquilla => 0,
        ClaseCaja::Hucha => 10,
        ClaseCaja::CajaFuerte => 15,
        ClaseCaja::CajaBlindada => 20,
        ClaseCaja::Sala | ClaseCaja::Distrito => {
            let total = match caja.parada {
                Parada::Numero(0) => 60,
                Parada::Banco => BOTIN_FASE_DEL_BANCO,
                _ => 150,
            };
            // El montaje tiene de 3 a 6 pasos: se reparte sin que se pierda ninguna moneda.
            let pasos = caja.ranuras.len().max(1) as u32;
            let hasta = |n: u32| total * n / pasos;
            hasta(u32::from(numero) + 1) - hasta(u32::from(numero))
        }
    }
}

/// El % de la bolsa que se da de prima al abrir la caja con esos pilotos encendidos.
pub(crate) fn porcentaje_de_prima(pilotos: u8, dificultad: Dificultad) -> u32 {
    match (dificultad, pilotos) {
        (Dificultad::Aprendiz, _) | (_, 0) => 25,
        (Dificultad::Oficial, 1) => 10,
        _ => 0,
    }
}

/// La prima al abrir la caja, redondeada a la moneda más cercana.
pub(crate) fn prima(bolsa: u32, pilotos: u8, dificultad: Dificultad) -> u32 {
    (bolsa * porcentaje_de_prima(pilotos, dificultad) + 50) / 100
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::{CajaId, ConceptoId, Nivel, Ranura};
    use Dificultad::*;

    /// Una rueda de 100, para leer los porcentajes directamente.
    const CIEN: Botin = Botin {
        base: 100,
        factor: 100,
        pista: 0,
        con_dudas: false,
        marcha_baja: false,
        repetida: false,
    };

    fn factor(tropiezos: &[Tropiezo]) -> u32 {
        u32::from(tropiezos.iter().fold(100, |f, t| factor_tras(f, *t)))
    }

    /// Lo que se espera ganar respondiendo con probabilidad `p` de acertar, si la variante que vuelve
    /// se acierta.
    fn respondiendo(p: f64) -> f64 {
        p * 100.0 + (1.0 - p) * f64::from(factor(&[Tropiezo::Fallo]))
    }

    #[test]
    fn el_factor_baja_pero_nunca_de_diez() {
        use Tropiezo::*;
        assert_eq!(factor(&[Fallo]), 40);
        assert_eq!(factor(&[Fallo, Fallo]), 16);
        assert_eq!(factor(&[Fallo; 3]), 10);
        assert_eq!(factor(&[NoLoSe]), 60);
    }

    #[test]
    fn adivinar_no_compensa_y_saber_un_poco_si() {
        let no_lo_se = f64::from(factor(&[Tropiezo::NoLoSe]));
        assert!(respondiendo(0.25) < no_lo_se); // 55 frente a 60
        assert!(respondiendo(0.40) > no_lo_se); // 64 frente a 60
        // «¿Compila?» en dos pasos: acertar los dos, solo el primero o ninguno.
        let compila = 100.0 / 6.0 + no_lo_se / 3.0 + 40.0 / 2.0;
        assert!(compila < no_lo_se); // 56,7
    }

    #[test]
    fn los_porcentajes_de_una_rueda() {
        assert_eq!(CIEN.calcular(Oficial), 100);
        assert_eq!(CIEN.calcular(Maestro), 150);
        let con_pista = |d| [1, 2, 3].map(|pista| Botin { pista, ..CIEN }.calcular(d));
        assert_eq!(con_pista(Aprendiz), [100, 75, 50]);
        assert_eq!(con_pista(Oficial), [75, 50, 25]);
        let con_dudas = Botin {
            con_dudas: true,
            ..CIEN
        };
        assert_eq!(con_dudas.calcular(Oficial), 50);
        let repetida = Botin {
            repetida: true,
            ..CIEN
        };
        assert_eq!(repetida.calcular(Oficial), 25);
    }

    #[test]
    fn el_ejemplo_del_resumen_de_la_caja() {
        // P14: 5 ruedas de 15, una que volvió tras un fallo, otra con estetoscopio y un piloto.
        let quince = Botin { base: 15, ..CIEN };
        let ruedas = [
            quince,
            quince,
            quince,
            Botin {
                factor: 40,
                ..quince
            },
            Botin { pista: 1, ..quince },
        ];
        let bolsa: u32 = ruedas.iter().map(|r| r.calcular(Oficial)).sum();
        assert_eq!((bolsa, prima(bolsa, 1, Oficial)), (62, 6));
    }

    #[test]
    fn la_prima_depende_de_los_pilotos_y_de_la_dificultad() {
        let primas = |d| [0, 1, 2, 3].map(|pilotos| prima(100, pilotos, d));
        assert_eq!(primas(Aprendiz), [25, 25, 25, 25]);
        assert_eq!(primas(Oficial), [25, 10, 0, 0]);
        assert_eq!(primas(Maestro), [25, 0, 0, 0]);
        assert_eq!(prima(75, 0, Oficial), 19); // 18,75: el máximo de una caja fuerte es 94
    }

    #[test]
    fn el_montaje_reparte_todo_su_botin() {
        let ranura = Ranura {
            concepto: ConceptoId("C05.4".into()),
            nivel: Nivel::J,
            variantes: Vec::new(),
        };
        let paradas = [
            (Parada::Numero(0), 60),
            (Parada::Numero(5), 150),
            (Parada::Banco, 100),
        ];
        for (parada, total) in paradas {
            for pasos in 3..=6 {
                let caja = Caja {
                    id: CajaId("J".into()),
                    parada,
                    sala: None,
                    nombre: String::new(),
                    clase: ClaseCaja::Distrito,
                    ranuras: vec![ranura.clone(); pasos],
                    intercaladas: 0,
                    montaje: None,
                    reto: None,
                };
                let suma: u32 = (0..pasos as u8).map(|n| valor_de_la_rueda(&caja, n)).sum();
                assert_eq!(suma, total, "{pasos} pasos");
            }
        }
    }

    #[test]
    fn no_se_fia() {
        let mut economia = Economia::default();
        assert_eq!(
            economia.pagar(100),
            Err(ErrorNucleo::FaltanMonedas { faltan: 40 })
        );
        economia.pagar(30).unwrap();
        assert_eq!((economia.monedas, economia.gastado), (30, 30));
        economia.devolver(30);
        assert_eq!(economia, Economia::default());
    }
}
