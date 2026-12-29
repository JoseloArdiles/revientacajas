//! Las escenas de la historia (plan maestro 1.11.7 y 4.4.4): la llegada, el giro, las secretas...
//!
//! Se escriben en Markdown con directivas (`escenas/<id>.md`), como el plan del Jefe, y aquí llegan ya
//! en piezas. La interfaz las pasa una a una con «Siguiente». Aquí solo está lo que se cuenta: cuándo
//! toca cada una y cuáles se han visto lo sabe la partida.
//!
//! **Rust que se ve aquí:** `Escena::pistas` y `Escena::preguntas` recorren los bloques con
//! `filter_map`: el `match` da `Some` con lo que se busca y `None` con lo demás (paradas 8 y 15).

use serde::Serialize;

use super::indice::CajaId;
use super::reto::{Personaje, RetoId};

/// Una escena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Escena {
    /// `"llegada"`. No se repite en todo el juego.
    pub id: String,
    pub titulo: String,
    pub cuando: CuandoEscena,
    pub bloques: Vec<BloqueEscena>,
}
json::campos! { Escena { id, titulo, cuando, bloques } }

impl Escena {
    /// ¿Hay que preguntar antes de saltarla por primera vez? Solo el giro: es el final de la historia
    /// (diálogo P27-8). Se deduce de `cuando` para que a nadie se le olvide escribirlo.
    pub fn se_confirma_al_saltar(&self) -> bool {
        self.cuando == CuandoEscena::Giro
    }

    /// Las pistas del giro que se pueden «Mirar de cerca» en ella.
    pub fn pistas(&self) -> impl Iterator<Item = u8> {
        self.bloques.iter().filter_map(|b| match b {
            BloqueEscena::Detalle { pista, .. } => Some(*pista),
            _ => None,
        })
    }

    /// Los retos que pregunta.
    pub fn preguntas(&self) -> impl Iterator<Item = &RetoId> {
        self.bloques.iter().filter_map(|b| match b {
            BloqueEscena::Pregunta { reto } => Some(reto),
            _ => None,
        })
    }
}

/// En qué momento de su distrito toca una escena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum CuandoEscena {
    /// Al bajar en la parada por primera vez.
    AlLlegar,
    /// Al terminar el distrito.
    AlTerminar,
    AntesDe {
        caja: CajaId,
    },
    /// Al abrir esa caja.
    Tras {
        caja: CajaId,
    },
    /// No sale sola: hay que encontrarla en la ficha de su distrito, desde que se llega o desde que se abre esa caja.
    Secreta {
        #[serde(skip_serializing_if = "Option::is_none")]
        tras: Option<CajaId>,
    },
    /// Como la secreta, pero solo está cuando ya se ha superado el reto final, sea del distrito que sea.
    SecretaTrasElFinal,
    /// Lo que hay dentro de la cámara del Banco Central. Solo hay una.
    Giro,
    /// Lo que pasa después del reto final. Solo hay una.
    Epilogo,
}
json::variantes! {
    CuandoEscena {
        AlLlegar, AlTerminar, AntesDe { caja }, Tras { caja }, Secreta { tras }, SecretaTrasElFinal, Giro,
        Epilogo,
    }
}

impl CuandoEscena {
    /// La caja de la que depende, si depende de alguna.
    pub fn caja(&self) -> Option<&CajaId> {
        match self {
            CuandoEscena::AntesDe { caja } | CuandoEscena::Tras { caja } => Some(caja),
            CuandoEscena::Secreta { tras } => tras.as_ref(),
            _ => None,
        }
    }

    /// ¿Hay que encontrarla? Entonces no sale sola.
    pub fn es_secreta(&self) -> bool {
        matches!(
            self,
            CuandoEscena::Secreta { .. } | CuandoEscena::SecretaTrasElFinal
        )
    }

    /// Cuál va delante cuando tocan varias a la vez: primero lo que ya ha pasado y después lo que viene.
    /// El giro es lo que hay dentro de la cámara, así que se cuenta antes de presentar el reto final.
    pub(super) fn orden(&self) -> u8 {
        match self {
            CuandoEscena::AlLlegar => 0,
            CuandoEscena::Tras { .. } => 1,
            CuandoEscena::Giro => 2,
            CuandoEscena::AntesDe { .. } => 3,
            CuandoEscena::AlTerminar => 4,
            CuandoEscena::Epilogo => 5,
            CuandoEscena::Secreta { .. } | CuandoEscena::SecretaTrasElFinal => 6,
        }
    }
}

/// Una pieza de una escena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum BloqueEscena {
    /// Un bocadillo. Quien juega no habla aquí: solo contesta en una [`BloqueEscena::Eleccion`].
    Dialogo {
        quien: Personaje,
        /// La cara del retrato. Sin ella, la de siempre.
        #[serde(skip_serializing_if = "Option::is_none")]
        expresion: Option<Expresion>,
        /// Solo se dice si se contestó con este tono en la elección anterior.
        #[serde(skip_serializing_if = "Option::is_none")]
        si: Option<Tono>,
        texto: String,
    },
    /// Quien juega elige cómo contesta: hay una respuesta de cada tono, en el orden en que se enseñan.
    Eleccion { respuestas: Vec<RespuestaEscena> },
    /// Lo que pasa mientras nadie habla.
    Acotacion { texto: String },
    /// Lo que se ve al «Mirar de cerca» una de las 6 pistas del giro.
    Detalle { pista: u8, texto: String },
    /// Una micro-pregunta, como las del plan del Jefe: no da botín, y aunque no encaje se puede seguir.
    Pregunta { reto: RetoId },
}
json::variantes! {
    BloqueEscena {
        Dialogo { quien, expresion, si, texto }, Eleccion { respuestas }, Acotacion { texto },
        Detalle { pista, texto }, Pregunta { reto },
    }
}

/// Una de las tres respuestas de una elección.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct RespuestaEscena {
    pub tono: Tono,
    pub texto: String,
}
json::campos! { RespuestaEscena { tono, texto } }

/// Cómo contesta quien juega. Cambia lo que le dicen, nunca las reglas ni lo difícil que es una caja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Tono {
    Prudente,
    Chulesco,
    Curioso,
}
json::nombres! { Tono { Prudente, Chulesco, Curioso } }

/// Las seis caras de cada retrato (plan maestro 5.6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Expresion {
    Neutral,
    Contento,
    Preocupado,
    Sorprendido,
    Pensativo,
    Serio,
}
json::nombres! {
    Expresion { Neutral, Contento, Preocupado, Sorprendido, Pensativo, Serio }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn dialogo(expresion: Option<Expresion>, si: Option<Tono>) -> BloqueEscena {
        BloqueEscena::Dialogo {
            quien: Personaje::Jefe,
            expresion,
            si,
            texto: "Llegas tarde.".into(),
        }
    }

    fn escena(cuando: CuandoEscena) -> Escena {
        let respuesta = |(tono, texto): (Tono, &str)| RespuestaEscena {
            tono,
            texto: texto.into(),
        };
        Escena {
            id: "llegada".into(),
            titulo: "Llegas tarde".into(),
            cuando,
            bloques: vec![
                dialogo(Some(Expresion::Serio), None),
                BloqueEscena::Eleccion {
                    respuestas: [
                        (Tono::Prudente, "Perdón."),
                        (Tono::Chulesco, "El tren tampoco es puntual."),
                        (Tono::Curioso, "¿Y esa taquilla?"),
                    ]
                    .map(respuesta)
                    .to_vec(),
                },
                dialogo(None, Some(Tono::Chulesco)),
                BloqueEscena::Acotacion {
                    texto: "Se calla.".into(),
                },
                BloqueEscena::Detalle {
                    pista: 1,
                    texto: "No ha mirado el número.".into(),
                },
                BloqueEscena::Pregunta {
                    reto: RetoId("R00.1".into()),
                },
            ],
        }
    }

    fn todos_los_momentos() -> [CuandoEscena; 8] {
        let caja = || CajaId("00-estacion-del-norte/taquilla".into());
        [
            CuandoEscena::AlLlegar,
            CuandoEscena::AlTerminar,
            CuandoEscena::AntesDe { caja: caja() },
            CuandoEscena::Tras { caja: caja() },
            CuandoEscena::Secreta { tras: None },
            CuandoEscena::Secreta { tras: Some(caja()) },
            CuandoEscena::Giro,
            CuandoEscena::Epilogo,
        ]
    }

    #[test]
    fn una_escena_va_y_vuelve_en_json() {
        for cuando in todos_los_momentos() {
            let escena = escena(cuando);
            let json = serde_json::to_string(&escena).unwrap();
            assert_eq!(json::leer::<Escena>(&json).unwrap(), escena, "{json}");
        }
        // Lo que no se escribe no viaja.
        assert_eq!(
            serde_json::to_string(&dialogo(None, None)).unwrap(),
            r#"{"tipo":"Dialogo","quien":"Jefe","texto":"Llegas tarde."}"#
        );
        // Un tono que este núcleo no conoce no se cuela.
        let raro = r#"{"tono":"Grosero","texto":"Aparta."}"#;
        assert!(json::leer::<RespuestaEscena>(raro).is_err());
    }

    #[test]
    fn solo_el_giro_se_confirma_al_saltarlo() {
        for cuando in todos_los_momentos() {
            let es_el_giro = cuando == CuandoEscena::Giro;
            assert_eq!(escena(cuando).se_confirma_al_saltar(), es_el_giro);
        }
    }

    #[test]
    fn la_escena_dice_sus_pistas_sus_preguntas_y_su_caja() {
        let caja = CajaId("J00".into());
        let escena = escena(CuandoEscena::Tras { caja: caja.clone() });
        assert_eq!(escena.pistas().collect::<Vec<_>>(), [1]);
        let preguntas: Vec<&str> = escena.preguntas().map(|r| r.0.as_str()).collect();
        assert_eq!(preguntas, ["R00.1"]);
        assert_eq!(escena.cuando.caja(), Some(&caja));
        assert_eq!(CuandoEscena::Secreta { tras: None }.caja(), None);
    }
}
