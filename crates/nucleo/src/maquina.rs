//! La **máquina del Tuerto**: una noche del juego de terminal, con sus mismas reglas (sistemas §5.7).
//!
//! Cinco cajas, 60 monedas, un mercado con estetoscopios y silenciadores, y dos alarmas antes de que
//! llegue la policía. Tiene su propio monedero: lo que se gana aquí no sale de aquí.
//!
//! Los números son los de `src/ajustes.rs` y `src/caja.rs`, copiados a propósito, como en `clasico`.
//!
//! **Rust que se ve aquí:** cada jugada es una variante de un `enum`, y `jugar` las reparte con un
//! `match`. Las de comprar llevan una guarda, `if en_el_mercado`; más abajo, las mismas sin ella
//! son el error (parada 8).

use serde::Serialize;

use crate::acciones::Evento;
use crate::azar::Azar;
use crate::clasico::{Caja, Intento, Situacion, TipoCaja, leer_combinacion};
use crate::economia::Economia;
use crate::error::ErrorNucleo;

/// Las cajas de la noche, en orden.
const NOCHE: [TipoCaja; 5] = [
    TipoCaja::Hucha,
    TipoCaja::Hucha,
    TipoCaja::Fuerte,
    TipoCaja::Fuerte,
    TipoCaja::Banco,
];
const ALARMAS_MAXIMAS: u8 = 2;
const PRECIO_ESTETOSCOPIO: u32 = 40;
const PRECIO_SILENCIADOR: u32 = 30;
const BONUS_POR_INTENTO: u32 = 10;
/// Las monedas con las que se llega a los rangos 2, 3 y 4.
const RANGOS: [u32; 3] = [200, 600, 1_200];

/// Lo que se puede hacer en la máquina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum JugadaMaquina {
    /// Empieza otra noche desde cero.
    NocheNueva,
    ComprarEstetoscopio,
    ComprarSilenciador,
    /// Deja el mercado y se pone delante de la caja siguiente.
    IrALaCaja,
    Probar {
        combinacion: String,
    },
    /// Revela una cifra.
    UsarEstetoscopio,
    /// Tres intentos más.
    UsarSilenciador,
    /// Se deja la caja sin abrir. No es una alarma.
    Huir,
}
json::variantes! {
    JugadaMaquina {
        NocheNueva, ComprarEstetoscopio, ComprarSilenciador, IrALaCaja, Probar { combinacion },
        UsarEstetoscopio, UsarSilenciador, Huir,
    }
}

/// Cómo acabó cada caja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Golpe {
    Abierta,
    Huida,
    Alarma,
}
json::nombres! { Golpe { Abierta, Huida, Alarma } }

/// Una noche, tal como se guarda con la partida.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(crate) struct Maquina {
    /// El monedero de la máquina, aparte del de la partida.
    bolsillo: Economia,
    estetoscopios: u8,
    golpes: Vec<Golpe>,
    caja: Option<Caja>,
}
json::campos! { Maquina { bolsillo, estetoscopios, golpes, caja } }

/// La máquina tal como se ve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaMaquina {
    pub monedas: u32,
    pub estetoscopios: u8,
    pub silenciadores: u8,
    pub golpes: Vec<Golpe>,
    /// La caja que hay delante, o la última que se jugó si se está en el mercado.
    pub caja: Option<VistaCajaClasica>,
    /// Está en el mercado: puede comprar o ir a la caja siguiente.
    pub en_el_mercado: bool,
    /// Se acabó la noche, con este rango (de 1 a 4).
    pub rango: Option<u8>,
    pub detenido: bool,
}

/// Una caja de la máquina, con sus pistas. La combinación solo va cuando ya no importa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaCajaClasica {
    pub cifras: u8,
    pub intentos: Vec<Intento>,
    pub quedan: u8,
    /// Las cifras que ha dicho el estetoscopio, en su sitio.
    pub reveladas: Vec<Option<u8>>,
    pub situacion: Situacion,
    /// Solo cuando ya no importa.
    pub combinacion: Option<Vec<u8>>,
}

const EN_LA_CAJA: ErrorNucleo = ErrorNucleo::NoPermitido("Primero hay que acabar con esta caja.");
const SIN_CAJA: ErrorNucleo = ErrorNucleo::NoPermitido("Ahora no hay ninguna caja delante.");
const SIN_GENERO: ErrorNucleo = ErrorNucleo::NoPermitido("No te queda ninguno.");
const AMANECE: ErrorNucleo = ErrorNucleo::NoPermitido("La noche ha terminado. Empieza otra.");

impl Maquina {
    fn detenido(&self) -> bool {
        let alarmas = self.golpes.iter().filter(|g| **g == Golpe::Alarma).count();
        alarmas >= usize::from(ALARMAS_MAXIMAS)
    }

    fn terminada(&self) -> bool {
        self.golpes.len() >= NOCHE.len() || self.detenido()
    }

    fn jugando(&self) -> bool {
        // Una caja huida se queda sin abrir: se sabe porque ya está apuntada en los golpes.
        self.caja
            .as_ref()
            .is_some_and(|c| c.situacion() == Situacion::EnJuego)
    }

    fn caja_en_juego(&mut self) -> Result<&mut Caja, ErrorNucleo> {
        self.caja
            .as_mut()
            .filter(|c| c.situacion() == Situacion::EnJuego)
            .ok_or(SIN_CAJA)
    }

    fn rango(&self) -> u8 {
        1 + RANGOS
            .iter()
            .filter(|r| self.bolsillo.monedas >= **r)
            .count() as u8
    }

    /// Hace una jugada y cuenta lo que ha pasado. Si no se puede, es un error y la noche sigue como
    /// estaba.
    pub fn jugar(
        &mut self,
        jugada: JugadaMaquina,
        azar: &mut Azar,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        if jugada == JugadaMaquina::NocheNueva {
            *self = Maquina::default();
            return Ok(Vec::new());
        }
        if self.terminada() {
            return Err(AMANECE);
        }
        let en_el_mercado = !self.jugando();
        match jugada {
            JugadaMaquina::NocheNueva => {}
            JugadaMaquina::ComprarEstetoscopio if en_el_mercado => {
                self.bolsillo.pagar(PRECIO_ESTETOSCOPIO)?;
                self.estetoscopios = self.estetoscopios.saturating_add(1);
            }
            JugadaMaquina::ComprarSilenciador if en_el_mercado => {
                self.bolsillo.pagar(PRECIO_SILENCIADOR)?;
                self.bolsillo.silenciadores = self.bolsillo.silenciadores.saturating_add(1);
            }
            JugadaMaquina::IrALaCaja if en_el_mercado => {
                self.caja = Some(Caja::nueva(NOCHE[self.golpes.len()], azar));
            }
            JugadaMaquina::ComprarEstetoscopio
            | JugadaMaquina::ComprarSilenciador
            | JugadaMaquina::IrALaCaja => return Err(EN_LA_CAJA),
            JugadaMaquina::UsarEstetoscopio => {
                if self.estetoscopios == 0 {
                    return Err(SIN_GENERO);
                }
                let revelada = self.caja_en_juego()?.usar_estetoscopio(azar);
                if revelada.is_none() {
                    return Err(ErrorNucleo::NoPermitido("Ya conoces todas las cifras."));
                }
                self.estetoscopios -= 1;
            }
            JugadaMaquina::UsarSilenciador => {
                if self.bolsillo.silenciadores == 0 {
                    return Err(SIN_GENERO);
                }
                self.caja_en_juego()?.poner_silenciador();
                self.bolsillo.silenciadores -= 1;
            }
            JugadaMaquina::Huir => {
                self.caja_en_juego()?;
                self.caja = None;
                return Ok(self.apuntar(Golpe::Huida, Vec::new()));
            }
            JugadaMaquina::Probar { combinacion } => return self.probar(&combinacion, azar),
        }
        Ok(Vec::new())
    }

    fn probar(&mut self, texto: &str, azar: &mut Azar) -> Result<Vec<Evento>, ErrorNucleo> {
        let tipo = NOCHE[self.golpes.len()];
        let caja = self.caja_en_juego()?;
        let mut eventos = match probar_en(caja, texto) {
            Ok(eventos) => eventos,
            Err(motivo) => return Ok(vec![Evento::CombinacionRechazada { motivo }]),
        };
        let quedan = u32::from(caja.intentos_restantes());
        match caja.situacion() {
            Situacion::EnJuego => Ok(eventos),
            Situacion::Abierta => {
                let (menos, mas) = match tipo {
                    TipoCaja::Hucha => (40, 80),
                    TipoCaja::Fuerte => (120, 200),
                    TipoCaja::Banco => (400, 600),
                };
                let botin = (menos + azar.menor_que(mas - menos + 1)) as u32;
                let bonus = quedan * BONUS_POR_INTENTO;
                self.bolsillo.ganar(botin + bonus);
                eventos.push(Evento::BotinCobrado {
                    monedas: botin,
                    prima: bonus,
                });
                Ok(self.apuntar(Golpe::Abierta, eventos))
            }
            Situacion::Alarma => Ok(self.apuntar(Golpe::Alarma, eventos)),
        }
    }

    /// Apunta cómo acabó una caja. Si era la última, se hace de día.
    fn apuntar(&mut self, golpe: Golpe, mut eventos: Vec<Evento>) -> Vec<Evento> {
        self.golpes.push(golpe);
        if self.terminada() {
            let detenido = self.detenido();
            if detenido {
                self.bolsillo.monedas /= 2; // la policía se queda la mitad
            }
            eventos.push(Evento::NocheClasicaTerminada {
                monedas: self.bolsillo.monedas,
                rango: self.rango(),
                detenido,
            });
        }
        eventos
    }

    pub fn vista(&self) -> VistaMaquina {
        let terminada = self.terminada();
        VistaMaquina {
            monedas: self.bolsillo.monedas,
            estetoscopios: self.estetoscopios,
            silenciadores: self.bolsillo.silenciadores,
            golpes: self.golpes.clone(),
            caja: self.caja.as_ref().map(|c| VistaCajaClasica {
                cifras: c.cifras() as u8,
                intentos: c.intentos().to_vec(),
                quedan: c.intentos_restantes(),
                reveladas: c.reveladas(),
                situacion: c.situacion(),
                combinacion: c.combinacion_descubierta().map(<[u8]>::to_vec),
            }),
            en_el_mercado: !terminada && !self.jugando(),
            rango: terminada.then(|| self.rango()),
            detenido: self.detenido(),
        }
    }

    /// ¿Tiene sentido? Se comprueba al cargar una partida guardada.
    pub fn es_valida(&self) -> bool {
        self.golpes.len() <= NOCHE.len()
            && self.caja.as_ref().is_none_or(Caja::es_valida)
            && !(self.terminada() && self.jugando())
    }
}

/// Prueba lo tecleado en una caja clásica. El error es la frase que explica qué le falta: escribir mal
/// la combinación es parte del juego y no gasta intento.
pub(crate) fn probar_en(caja: &mut Caja, texto: &str) -> Result<Vec<Evento>, String> {
    let cifras = leer_combinacion(texto, caja.cifras())?;
    let intento = caja.probar(cifras).cloned();
    let mut eventos: Vec<Evento> = intento
        .map(|intento| Evento::CombinacionProbada {
            intento,
            quedan: caja.intentos_restantes(),
        })
        .into_iter()
        .collect();
    if let (Situacion::Alarma, Some(combinacion)) =
        (caja.situacion(), caja.combinacion_descubierta())
    {
        eventos.push(Evento::AlarmaClasica {
            combinacion: combinacion.to_vec(),
        });
    }
    Ok(eventos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    struct Noche {
        maquina: Maquina,
        azar: Azar,
    }

    impl Noche {
        fn nueva() -> Noche {
            Noche {
                maquina: Maquina::default(),
                azar: Azar::desde_semilla(7),
            }
        }

        fn hacer(&mut self, jugada: JugadaMaquina) -> Result<Vec<Evento>, ErrorNucleo> {
            self.maquina.jugar(jugada, &mut self.azar)
        }

        /// Va a la caja siguiente y la abre a la primera, o hace saltar la alarma.
        fn caja(&mut self, abrirla: bool) -> Vec<Evento> {
            self.hacer(JugadaMaquina::IrALaCaja).unwrap();
            // Con todas las cifras del estetoscopio se sabe la combinación.
            let caja = self.maquina.caja.as_mut().unwrap();
            while caja.usar_estetoscopio(&mut self.azar).is_some() {}
            let buena: Vec<u8> = caja.reveladas().into_iter().flatten().collect();
            let mala: Vec<u8> = buena.iter().rev().copied().collect();
            let texto: String = if abrirla { buena } else { mala }
                .iter()
                .map(ToString::to_string)
                .collect();
            loop {
                let combinacion = texto.clone();
                let eventos = self.hacer(JugadaMaquina::Probar { combinacion }).unwrap();
                if !self.maquina.jugando() {
                    return eventos;
                }
            }
        }
    }

    #[test]
    fn una_noche_perfecta_acaba_en_leyenda_del_hampa() {
        let mut noche = Noche::nueva();
        let finales: Vec<Vec<Evento>> = (0..5).map(|_| noche.caja(true)).collect();
        assert!(finales[0].iter().any(|e| matches!(
            e,
            Evento::BotinCobrado {
                monedas: 40..=80,
                prima: 50
            } // quedan 5 de 6 intentos
        )));
        assert!(matches!(
            finales[4].last(),
            Some(Evento::NocheClasicaTerminada {
                detenido: false,
                rango: 3..=4,
                ..
            })
        ));
        let vista = noche.maquina.vista();
        assert_eq!(vista.golpes, [Golpe::Abierta; 5]);
        assert!(vista.rango.is_some() && !vista.en_el_mercado);
        assert_eq!(noche.hacer(JugadaMaquina::IrALaCaja), Err(AMANECE));
        noche.hacer(JugadaMaquina::NocheNueva).unwrap();
        assert_eq!(noche.maquina.vista().monedas, 60);
    }

    #[test]
    fn a_la_segunda_alarma_llega_la_policia_y_se_queda_la_mitad() {
        let mut noche = Noche::nueva();
        noche.caja(false);
        assert!(noche.maquina.vista().en_el_mercado);
        let eventos = noche.caja(false);
        assert_eq!(
            eventos.last(),
            Some(&Evento::NocheClasicaTerminada {
                monedas: 30,
                rango: 1,
                detenido: true
            })
        );
    }

    #[test]
    fn se_compra_en_el_mercado_y_se_usa_en_la_caja() {
        use JugadaMaquina::*;
        let mut noche = Noche::nueva();
        noche.hacer(ComprarEstetoscopio).unwrap();
        assert_eq!(
            noche.hacer(ComprarSilenciador),
            Err(ErrorNucleo::FaltanMonedas { faltan: 10 })
        );
        assert_eq!(noche.hacer(UsarEstetoscopio), Err(SIN_CAJA));
        noche.hacer(IrALaCaja).unwrap();
        assert_eq!(noche.hacer(ComprarSilenciador), Err(EN_LA_CAJA));
        noche.hacer(UsarEstetoscopio).unwrap();
        let caja = noche.maquina.vista().caja.unwrap();
        assert_eq!(caja.reveladas.iter().flatten().count(), 1);
        assert_eq!(noche.hacer(UsarEstetoscopio), Err(SIN_GENERO));
        // Huir no es una alarma: se va a la siguiente.
        noche.hacer(Huir).unwrap();
        let vista = noche.maquina.vista();
        assert_eq!((vista.golpes, vista.detenido), (vec![Golpe::Huida], false));
    }
}
