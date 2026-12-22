//! Lo que la interfaz necesita para pintar, ya calculado (plan maestro 6.5.5).
//!
//! La regla de estos tipos: **nunca** llevan nada que no se deba saber todavía, ni la respuesta de
//! un reto ni la combinación de la taquilla. Quien los rellena es `Partida::vista`.

use serde::{Deserialize, Serialize};

use crate::clasico::{Intento, Situacion};
use crate::contenido::{CajaId, ClaseCaja, Parada, RetoId};
use crate::fichas::Ficha;
use crate::perfil::{Dificultad, Perfil};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaPartida {
    pub perfil: Perfil,
    pub dificultad: Dificultad,
    /// Todas las cajas, en el orden en que se juegan.
    pub cajas: Vec<VistaCaja>,
    /// La caja que hay delante, si hay alguna. Sigue aquí después de abrirla, hasta empezar otra.
    pub en_juego: Option<CajaEnJuego>,
}

/// Una caja vista desde fuera: lo que hace falta para la placa y para el plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaCaja {
    pub id: CajaId,
    pub parada: Parada,
    /// La sala, en el Archivo Municipal: `"p06a"`.
    pub sala: Option<String>,
    pub nombre: String,
    pub clase: ClaseCaja,
    /// «Caja 2 de 4». La caja blindada no lleva: es opcional y va aparte (canon K24).
    pub contador: Option<Contador>,
    pub acceso: AccesoCaja,
}

/// «Caja `numero` de `total`» de su parada; en el Archivo Municipal, de su sala. La taquilla es la 1
/// de 4 (canon K103).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Contador {
    pub numero: u8,
    pub total: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum AccesoCaja {
    /// Falta abrir alguna caja anterior o terminar otra parada.
    Bloqueada,
    Disponible,
    /// Se empezó y todavía no se ha abierto nunca.
    AMedias,
    /// Ya se abrió alguna vez. Se puede repetir.
    Abierta,
}

/// La caja que hay delante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct CajaEnJuego {
    pub caja: VistaCaja,
    /// ¿Está abierta ahora mismo?
    pub abierta: bool,
    pub cerradura: VistaCerradura,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum VistaCerradura {
    /// Una caja con ruedas: cada una es un reto.
    Ruedas {
        ruedas: Vec<VistaRueda>,
        /// La rueda que toca, desde 1. No hay ninguna si la caja está abierta.
        rueda: Option<u8>,
        /// Su reto. Si hay rueda y no hay reto, falta cargar su distrito.
        reto: Option<VistaReto>,
        alineadas: u8,
        pilotos: u8,
    },
    /// La taquilla de la estación: el juego clásico.
    Taquilla {
        /// Cuántas cifras tiene la combinación.
        cifras: u8,
        intentos: Vec<Intento>,
        quedan: u8,
        situacion: Situacion,
        /// La combinación, solo cuando ya se ha abierto o ha saltado la alarma.
        combinacion: Option<Vec<u8>>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "estado")]
pub enum VistaRueda {
    PorJugar,
    EnJuego,
    /// Falló o se dijo «No lo sé todavía»: «vuelve después de la rueda `vuelve_tras`».
    EnEspera {
        vuelve_tras: u8,
    },
    Alineada,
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
