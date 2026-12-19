//! La partida: qué reto está en juego y cómo va la caja.

use serde::{Deserialize, Serialize};

use crate::acciones::{Accion, Evento, Resultado};
use crate::contenido::{Catalogo, RetoId};
use crate::error::ErrorNucleo;
use crate::fichas::{Ficha, separar_en_fichas};

/// Una partida en curso. En el esqueleto, una sola caja con los retos del catálogo como ruedas.
#[derive(Debug, Clone)]
pub struct Partida {
    catalogo: Catalogo,
    /// Índice del reto en juego dentro del catálogo.
    actual: usize,
    ruedas_alineadas: u8,
    pilotos: u8,
    /// Minutos locales de la última acción. El núcleo no tiene reloj: se lo pasa la interfaz.
    ultima_accion: Option<u32>,
}

/// Lo que la interfaz pinta. **Nunca** lleva la respuesta correcta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaPartida {
    pub reto: Option<VistaReto>,
    pub rueda: u8,
    pub total_ruedas: u8,
    pub ruedas_alineadas: u8,
    pub pilotos: u8,
}

/// Un reto tal como lo ve quien juega: sin la respuesta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaReto {
    pub id: RetoId,
    pub titulo: String,
    pub enunciado: String,
    pub fichas: Vec<Ficha>,
}

impl Partida {
    pub fn nueva(catalogo: Catalogo) -> Partida {
        Partida {
            catalogo,
            actual: 0,
            ruedas_alineadas: 0,
            pilotos: 0,
            ultima_accion: None,
        }
    }

    /// La única puerta para cambiar la partida. `ahora` son minutos locales desde una época fija.
    pub fn despachar(&mut self, accion: Accion, ahora: u32) -> Result<Resultado, ErrorNucleo> {
        let resultado = match accion {
            Accion::Responder {
                reto,
                respuesta,
                tiempo_ms: _,
            } => {
                let en_juego = self.comprobar_reto(&reto)?;
                let correcta = respuesta == en_juego.respuesta;
                let mut eventos = vec![Evento::ExplicacionLista {
                    reto,
                    correcta,
                    respuesta_correcta: en_juego.respuesta,
                    explicacion: en_juego.explicacion.clone(),
                }];
                if correcta {
                    self.ruedas_alineadas += 1;
                    eventos.push(Evento::RuedaAlineada {
                        rueda: self.ruedas_alineadas,
                        total: self.total_ruedas(),
                    });
                } else {
                    self.pilotos += 1;
                    eventos.push(Evento::PilotoEncendido {
                        pilotos: self.pilotos,
                    });
                }
                self.siguiente();
                Resultado { eventos }
            }
            Accion::NoLoSe { reto } => {
                let en_juego = self.comprobar_reto(&reto)?;
                // «No lo sé todavía» no enciende piloto: enseña la explicación y la rueda vuelve.
                let eventos = vec![Evento::ExplicacionLista {
                    reto,
                    correcta: false,
                    respuesta_correcta: en_juego.respuesta,
                    explicacion: en_juego.explicacion.clone(),
                }];
                self.siguiente();
                Resultado { eventos }
            }
            #[cfg(feature = "superficie-completa")]
            _ => return Err(ErrorNucleo::NoDisponible("superficie completa")),
        };
        self.ultima_accion = Some(ahora);
        Ok(resultado)
    }

    pub fn vista(&self) -> VistaPartida {
        let reto = self.catalogo.retos.get(self.actual).map(|r| VistaReto {
            id: r.id.clone(),
            titulo: r.titulo.clone(),
            enunciado: r.enunciado.clone(),
            fichas: separar_en_fichas(&r.codigo),
        });
        VistaPartida {
            reto,
            rueda: self.actual as u8 + 1,
            total_ruedas: self.total_ruedas(),
            ruedas_alineadas: self.ruedas_alineadas,
            pilotos: self.pilotos,
        }
    }

    fn total_ruedas(&self) -> u8 {
        self.catalogo.retos.len() as u8
    }

    fn comprobar_reto(&self, reto: &RetoId) -> Result<&crate::contenido::Reto, ErrorNucleo> {
        let en_juego = self
            .catalogo
            .retos
            .get(self.actual)
            .ok_or(ErrorNucleo::SinReto)?;
        if &en_juego.id != reto {
            return Err(ErrorNucleo::RetoEquivocado {
                esperado: en_juego.id.0.clone(),
                recibido: reto.0.clone(),
            });
        }
        Ok(en_juego)
    }

    /// Pasa a la rueda siguiente; al acabar vuelve a empezar (en el esqueleto no hay más cajas).
    fn siguiente(&mut self) {
        self.actual = (self.actual + 1) % self.catalogo.retos.len().max(1);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::Respuesta;

    fn reto_en_juego(partida: &Partida) -> RetoId {
        partida.vista().reto.expect("hay reto").id
    }

    #[test]
    fn acertar_alinea_una_rueda_y_explica() {
        let mut partida = Partida::nueva(Catalogo::de_ejemplo());
        let reto = reto_en_juego(&partida);
        let r = partida
            .despachar(
                Accion::Responder {
                    reto,
                    respuesta: Respuesta::NoCompila,
                    tiempo_ms: 1,
                },
                10,
            )
            .unwrap();
        assert!(matches!(
            r.eventos[0],
            Evento::ExplicacionLista { correcta: true, .. }
        ));
        assert_eq!(r.eventos[1], Evento::RuedaAlineada { rueda: 1, total: 2 });
        assert_eq!(partida.vista().rueda, 2);
    }

    #[test]
    fn fallar_enciende_un_piloto() {
        let mut partida = Partida::nueva(Catalogo::de_ejemplo());
        let reto = reto_en_juego(&partida);
        let r = partida
            .despachar(
                Accion::Responder {
                    reto,
                    respuesta: Respuesta::Compila,
                    tiempo_ms: 1,
                },
                10,
            )
            .unwrap();
        assert_eq!(r.eventos[1], Evento::PilotoEncendido { pilotos: 1 });
    }

    #[test]
    fn no_lo_se_no_enciende_piloto() {
        let mut partida = Partida::nueva(Catalogo::de_ejemplo());
        let reto = reto_en_juego(&partida);
        let r = partida.despachar(Accion::NoLoSe { reto }, 10).unwrap();
        assert_eq!(r.eventos.len(), 1);
        assert_eq!(partida.vista().pilotos, 0);
    }

    #[test]
    fn responder_otro_reto_es_un_error() {
        let mut partida = Partida::nueva(Catalogo::de_ejemplo());
        let otro = RetoId("R99.9".into());
        let error = partida
            .despachar(
                Accion::Responder {
                    reto: otro,
                    respuesta: Respuesta::Compila,
                    tiempo_ms: 1,
                },
                0,
            )
            .unwrap_err();
        assert!(matches!(error, ErrorNucleo::RetoEquivocado { .. }));
    }

    #[test]
    fn la_vista_no_lleva_la_respuesta() {
        let partida = Partida::nueva(Catalogo::de_ejemplo());
        let json = serde_json::to_string(&partida.vista()).unwrap();
        assert!(!json.contains("NoCompila"));
        assert!(!json.contains("respuesta"));
    }

    #[test]
    fn el_catalogo_va_y_vuelve_en_json() {
        let catalogo = Catalogo::de_ejemplo();
        let json = serde_json::to_string(&catalogo).unwrap();
        assert_eq!(Catalogo::desde_json(&json).unwrap(), catalogo);
    }
}
