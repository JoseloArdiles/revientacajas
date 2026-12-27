//! Quién juega y con qué exigencia: lo que se elige en «Antes de subir al tren» (P03).
//!
//! Los nombres se guardan en minúsculas y con guion bajo (`"panuelo_laton"`), como en el ejemplo de
//! partida de sistemas §10.3.
//!
//! **Rust que se ve aquí:** el alias se corta con `chars()` y `take`, que cuentan letras y no
//! bytes: una «ñ» vale por una y nunca se parte por la mitad (parada 10).

use serde::Serialize;

/// Letras que caben en el alias (P03).
const MAX_ALIAS: usize = 20;
/// Cómo se llama quien no escribe ningún alias.
const ALIAS_DE_SERIE: &str = "Gato";

/// Cómo se habla a la persona: cambia la concordancia de los textos, nunca el alias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Trato {
    #[default]
    Neutro,
    Femenino,
    Masculino,
}
json::nombres! { Trato { Neutro, Femenino, Masculino } }

/// El dibujo de quien juega. No cambia ninguna regla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Silueta {
    #[default]
    A,
    B,
    C,
}
json::nombres! { Silueta { A, B, C } }

/// Los 4 pañuelos lisos, que son gratis (canon K12). Los demás se ganan o se compran (NR15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Panuelo {
    #[default]
    PanueloLaton,
    PanueloGranate,
    PanueloAzulTelegrafo,
    PanueloCardenillo,
}
json::nombres! { Panuelo { PanueloLaton, PanueloGranate, PanueloAzulTelegrafo, PanueloCardenillo } }

impl Panuelo {
    const TODOS: [Panuelo; 4] = [
        Panuelo::PanueloLaton,
        Panuelo::PanueloGranate,
        Panuelo::PanueloAzulTelegrafo,
        Panuelo::PanueloCardenillo,
    ];

    /// Su identificador entre los cosméticos, que es el mismo con el que se guarda.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Panuelo::PanueloLaton => "panuelo_laton",
            Panuelo::PanueloGranate => "panuelo_granate",
            Panuelo::PanueloAzulTelegrafo => "panuelo_azul_telegrafo",
            Panuelo::PanueloCardenillo => "panuelo_cardenillo",
        }
    }

    pub(crate) fn con_id(id: &str) -> Option<Panuelo> {
        Panuelo::TODOS.into_iter().find(|p| p.id() == id)
    }
}

/// Quién juega. Se elige al empezar y se puede cambiar en los ajustes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Perfil {
    pub alias: String,
    pub trato: Trato,
    pub silueta: Silueta,
    pub panuelo: Panuelo,
}
json::campos! { Perfil { alias, trato, silueta, panuelo } }

impl Default for Perfil {
    fn default() -> Perfil {
        Perfil {
            alias: ALIAS_DE_SERIE.into(),
            trato: Trato::default(),
            silueta: Silueta::default(),
            panuelo: Panuelo::default(),
        }
    }
}

impl Perfil {
    /// El mismo perfil con el alias arreglado: sin espacios a los lados, con 20 letras como mucho y
    /// «Gato» si se dejó en blanco. Nunca es un error (P03, «Estados»).
    pub(crate) fn arreglado(mut self) -> Perfil {
        let recortado: String = self
            .alias
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_ALIAS)
            .collect();
        // Al cortar puede quedar un espacio al final.
        self.alias = match recortado.trim() {
            "" => ALIAS_DE_SERIE.into(),
            alias => alias.into(),
        };
        self
    }
}

/// Las tres dificultades del juego (canon d.9). Lo que cambia cada una lo aplica la economía (NR06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Dificultad {
    Aprendiz,
    #[default]
    Oficial,
    Maestro,
}
json::nombres! { Dificultad { Aprendiz, Oficial, Maestro } }

#[cfg(test)]
mod pruebas {
    use super::*;

    fn alias_arreglado(alias: &str) -> String {
        let perfil = Perfil {
            alias: alias.into(),
            ..Perfil::default()
        };
        perfil.arreglado().alias
    }

    #[test]
    fn el_alias_se_arregla_solo() {
        assert_eq!(alias_arreglado("  Íñigo Peña "), "Íñigo Peña");
        assert_eq!(alias_arreglado("   "), "Gato");
        // Cuenta letras, no bytes: 20 eñes ocupan 40 bytes y caben.
        assert_eq!(alias_arreglado(&"ñ".repeat(25)), "ñ".repeat(20));
        assert_eq!(alias_arreglado("a\nb"), "ab");
    }

    #[test]
    fn se_guarda_como_dice_sistemas() {
        assert_eq!(
            serde_json::to_string(&Perfil::default()).unwrap(),
            r#"{"alias":"Gato","trato":"neutro","silueta":"a","panuelo":"panuelo_laton"}"#
        );
    }
}
