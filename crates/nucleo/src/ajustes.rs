//! Los ajustes que cambian reglas (sistemas §9.5). Viajan con la partida; los de presentación, como
//! el tamaño del texto o el volumen, los guarda la interfaz.
//!
//! **Rust que se ve aquí:** `oferta` hace un `match` sobre dos valores a la vez y junta casos con
//! `|`. Si un día hay otra dificultad, no compila hasta que se decida qué hacer con ella
//! (parada 8).

use serde::Serialize;

use crate::perfil::Dificultad;

/// Los de una partida. Si una guardada no trae alguno, porque es de antes de que existiera, vale el
/// de serie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct AjustesDeJuego {
    pub dificultad: Dificultad,
    /// «Ajustar las cerraduras a mi ritmo».
    pub ajuste_automatico: bool,
    pub ofrecer_pista: OfrecerPista,
    pub porques: Porques,
    /// «Preguntar mi seguridad».
    pub seguridad: bool,
    pub lamina_en_reto: LaminaEnReto,
    /// «Mezclar ruedas de paradas anteriores».
    pub intercalado: bool,
    /// Llaves por repaso, de 4 a 15.
    pub limite_repaso: u8,
    /// «Incluir 2 ruedas nuevas en el repaso».
    pub repaso_nuevas: bool,
    /// La hora a la que empieza el día de juego, de 0 a 6.
    pub inicio_dia: u8,
    /// Está apagado hasta que alguien lo enciende: entonces aparece en los menús.
    pub contrarreloj: bool,
    pub contrarreloj_tiempo: TiempoContrarreloj,
}
json::campos! {
    AjustesDeJuego por_defecto {
        dificultad, ajuste_automatico, ofrecer_pista, porques, seguridad, lamina_en_reto,
        intercalado, limite_repaso, repaso_nuevas, inicio_dia, contrarreloj, contrarreloj_tiempo
    }
}

impl Default for AjustesDeJuego {
    fn default() -> AjustesDeJuego {
        AjustesDeJuego {
            dificultad: Dificultad::default(),
            ajuste_automatico: true,
            ofrecer_pista: OfrecerPista::default(),
            porques: Porques::default(),
            seguridad: true,
            lamina_en_reto: LaminaEnReto::default(),
            intercalado: true,
            limite_repaso: 8,
            repaso_nuevas: true,
            inicio_dia: 4,
            contrarreloj: false,
            contrarreloj_tiempo: TiempoContrarreloj::default(),
        }
    }
}

impl AjustesDeJuego {
    /// Los mismos, con los números dentro de sus límites.
    pub(crate) fn arreglados(mut self) -> AjustesDeJuego {
        self.limite_repaso = self.limite_repaso.clamp(4, 15);
        self.inicio_dia = self.inicio_dia.min(6);
        self
    }

    /// Cuándo se ofrece una pista: tras cuántos fallos en la rueda o cuántos segundos. `None`: nunca,
    /// hay que pedirla. Ofrecer no es abrir.
    pub(crate) fn oferta(&self) -> Option<OfertaDePista> {
        let (fallos, segundos) =
            match (self.ofrecer_pista, self.dificultad) {
                (OfrecerPista::Nunca, _) | (OfrecerPista::SegunDificultad, Dificultad::Maestro) => {
                    return None;
                }
                (OfrecerPista::Pronto, _)
                | (OfrecerPista::SegunDificultad, Dificultad::Aprendiz) => (1, 90),
                (OfrecerPista::Normal, _)
                | (OfrecerPista::SegunDificultad, Dificultad::Oficial) => (2, 180),
            };
        Some(OfertaDePista { fallos, segundos })
    }

    /// Fallos seguidos en un concepto antes de que Reme ofrezca su refuerzo.
    pub(crate) fn fallos_para_el_refuerzo(&self) -> u8 {
        match self.dificultad {
            Dificultad::Aprendiz => 1,
            _ => 2,
        }
    }
}

/// Cuándo se ofrece una pista a quien no la ha pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum OfrecerPista {
    #[default]
    SegunDificultad,
    Nunca,
    /// Tras 2 fallos o 3 minutos.
    Normal,
    /// Tras 1 fallo o 90 segundos.
    Pronto,
}
json::nombres! { OfrecerPista { SegunDificultad, Nunca, Normal, Pronto } }

/// El fallo o el tiempo que haya antes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct OfertaDePista {
    pub fallos: u8,
    pub segundos: u16,
}

/// Cuándo pregunta el Escribano por qué.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Porques {
    /// En los conceptos nuevos y, además, en algunas ruedas.
    #[default]
    Automaticas,
    Siempre,
    SoloNuevos,
}
json::nombres! { Porques { Automaticas, Siempre, SoloNuevos } }

/// «Ver el mecanismo mientras pienso»: la lámina durante el reto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum LaminaEnReto {
    #[default]
    SegunDificultad,
    Siempre,
    Nunca,
}
json::nombres! { LaminaEnReto { SegunDificultad, Siempre, Nunca } }

/// El tiempo de la ronda del sereno, comparado con el justo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum TiempoContrarreloj {
    Justo,
    #[default]
    VezYMedia,
    Doble,
    Triple,
}
json::nombres! { TiempoContrarreloj { Justo, VezYMedia, Doble, Triple } }

impl TiempoContrarreloj {
    pub(crate) fn porcentaje(self) -> u32 {
        match self {
            TiempoContrarreloj::Justo => 100,
            TiempoContrarreloj::VezYMedia => 150,
            TiempoContrarreloj::Doble => 200,
            TiempoContrarreloj::Triple => 300,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cuando_se_ofrece_una_pista() {
        let oferta = |dificultad, ofrecer_pista| {
            let ajustes = AjustesDeJuego {
                dificultad,
                ofrecer_pista,
                ..AjustesDeJuego::default()
            };
            ajustes.oferta().map(|o| (o.fallos, o.segundos))
        };
        use Dificultad::*;
        use OfrecerPista::*;
        assert_eq!(oferta(Aprendiz, SegunDificultad), Some((1, 90)));
        assert_eq!(oferta(Oficial, SegunDificultad), Some((2, 180)));
        assert_eq!(oferta(Maestro, SegunDificultad), None);
        // El ajuste manda sobre la dificultad.
        assert_eq!(oferta(Maestro, Pronto), Some((1, 90)));
        assert_eq!(oferta(Aprendiz, Nunca), None);
    }

    #[test]
    fn los_numeros_se_quedan_en_sus_limites() {
        let ajustes = AjustesDeJuego {
            limite_repaso: 200,
            inicio_dia: 23,
            ..AjustesDeJuego::default()
        };
        let ajustes = ajustes.arreglados();
        assert_eq!((ajustes.limite_repaso, ajustes.inicio_dia), (15, 6));
    }

    #[test]
    fn lo_que_falta_en_una_partida_antigua_toma_su_valor_de_serie() {
        let ajustes: AjustesDeJuego = json::leer(r#"{"dificultad":"maestro"}"#).unwrap();
        assert_eq!(ajustes.dificultad, Dificultad::Maestro);
        assert_eq!(ajustes.limite_repaso, 8);
    }
}
