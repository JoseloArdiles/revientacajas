//! La frontera entre la interfaz y el núcleo: **acciones** que entran y **eventos** que salen.
//!
//! La interfaz pide algo («el jugador respondió esto»), el núcleo decide y devuelve qué pasó, en
//! orden. Una misma lista de acciones produce siempre la misma lista de eventos, así que una
//! partida se puede probar y reproducir (plan maestro 6.5.2).
//!
//! Los nombres siguen el canon: `PonerSilenciador` y no «montar» (K55), `CajaDistritoAbierta` y no
//! «bóveda» (K73), el refuerzo es de Reme (K07).

use serde::{Deserialize, Serialize};

use crate::contenido::{Respuesta, RetoId};

/// Lo que la interfaz le pide al núcleo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Accion {
    /// El jugador probó una combinación.
    Responder {
        reto: RetoId,
        respuesta: Respuesta,
        tiempo_ms: u32,
    },
    /// El jugador pulsó «No lo sé todavía».
    NoLoSe { reto: RetoId },

    // El resto de la lista completa (sistemas §10.5). Solo entran con la *feature*
    // `superficie-completa`, que sirve para medir cuánto pesará el WASM en H2 (plan 6.12.1).
    #[cfg(feature = "superficie-completa")]
    EmpezarCaja { parada: u8, caja: completa::CajaId },
    #[cfg(feature = "superficie-completa")]
    ResponderPorque { reto: RetoId, razon: u8 },
    #[cfg(feature = "superficie-completa")]
    PedirPista { reto: RetoId },
    #[cfg(feature = "superficie-completa")]
    PonerSilenciador { caja: completa::CajaId },
    #[cfg(feature = "superficie-completa")]
    BajarMarcha {
        caja: completa::CajaId,
        aceptar: bool,
    },
    #[cfg(feature = "superficie-completa")]
    JugadaMinijuego {
        reto: RetoId,
        jugada: completa::Jugada,
    },
    #[cfg(feature = "superficie-completa")]
    RegistrarTaller {
        reto: RetoId,
        informe: completa::InformeTaller,
    },
    #[cfg(feature = "superficie-completa")]
    EmpezarRepaso { filtro: completa::FiltroRepaso },
    #[cfg(feature = "superficie-completa")]
    Comprar { cosmetico: completa::CosmeticoId },
    #[cfg(feature = "superficie-completa")]
    CambiarAjusteDeJuego { ajuste: completa::AjusteDeJuego },
    #[cfg(feature = "superficie-completa")]
    RegistrarLectura { lectura: completa::Lectura },
}

/// Lo que el núcleo cuenta que ha pasado, en orden.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Evento {
    /// Siempre llega, se acierte o no: la explicación del Escribano.
    ExplicacionLista {
        reto: RetoId,
        correcta: bool,
        respuesta_correcta: Respuesta,
        explicacion: String,
    },
    /// Una rueda de la caja quedó alineada (acierto).
    RuedaAlineada { rueda: u8, total: u8 },
    /// Se encendió un piloto de alarma (fallo).
    PilotoEncendido { pilotos: u8 },

    #[cfg(feature = "superficie-completa")]
    AlarmaGeneral { bolsa_perdida: u32 },
    #[cfg(feature = "superficie-completa")]
    RuedaEnEspera { rueda: u8, vuelve_tras: u8 },
    #[cfg(feature = "superficie-completa")]
    PreguntaPorque { reto: RetoId, razones: Vec<String> },
    #[cfg(feature = "superficie-completa")]
    RefuerzoOfrecido { concepto: completa::ConceptoId },
    #[cfg(feature = "superficie-completa")]
    BolsaCobrada { monedas: u32, prima: u32 },
    #[cfg(feature = "superficie-completa")]
    CajaAbierta { caja: completa::CajaId },
    #[cfg(feature = "superficie-completa")]
    CajaDistritoAbierta { parada: u8, botin_total: u32 },
    #[cfg(feature = "superficie-completa")]
    PestilloRetirado { parada: u8, dorado: bool },
    #[cfg(feature = "superficie-completa")]
    LlaveCambia {
        concepto: completa::ConceptoId,
        talla: completa::Talla,
        oxido: completa::Oxido,
    },
    #[cfg(feature = "superficie-completa")]
    LogroDesbloqueado { logro: completa::LogroId },
    #[cfg(feature = "superficie-completa")]
    OficioSube {
        puntos: u32,
        motivo: completa::MotivoOficio,
    },
    #[cfg(feature = "superficie-completa")]
    RangoNuevo { rango: u8 },
}

/// Lo que devuelve `despachar`: los eventos de esa acción, en orden.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Resultado {
    pub eventos: Vec<Evento>,
}

/// Tipos de apoyo de la superficie completa. Son provisionales: solo dan al WASM un tamaño
/// parecido al que tendrá con todas las acciones y eventos.
#[cfg(feature = "superficie-completa")]
pub mod completa {
    use serde::{Deserialize, Serialize};

    macro_rules! id {
        ($($nombre:ident),*) => {$(
            #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
            #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
            #[serde(transparent)]
            pub struct $nombre(pub String);
        )*};
    }
    id!(CajaId, ConceptoId, LogroId, CosmeticoId);

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    #[serde(tag = "tipo")]
    pub enum Jugada {
        Mover { pieza: u8, destino: u8 },
        Soltar { pieza: u8 },
        Elegir { opcion: u8 },
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    pub struct InformeTaller {
        pub compila: bool,
        pub pruebas_bien: u16,
        pub pruebas_mal: u16,
        pub errores: Vec<String>,
        pub salida: String,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    #[serde(tag = "tipo")]
    pub enum FiltroRepaso {
        Todo,
        Parada { parada: u8 },
        Llave { concepto: ConceptoId },
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    #[serde(tag = "tipo")]
    pub enum AjusteDeJuego {
        Dificultad { valor: u8 },
        PreguntarSeguridad { activo: bool },
        ConsejosFerro { activo: bool },
        AvisoRepaso { activo: bool },
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    #[serde(tag = "tipo")]
    pub enum Lectura {
        FichaEscribano { codigo: String },
        Lamina { guion: String, pasos: u8 },
        Libro { capitulo: String },
        PlanDelJefe { parada: u8 },
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    pub enum Talla {
        EnBruto,
        Desbastada,
        Tallada,
        Pulida,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    pub enum Oxido {
        Ninguno,
        Leve,
        Medio,
        Fuerte,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
    pub enum MotivoOficio {
        Rueda,
        Caja,
        Repaso,
        Lamina,
        Taller,
    }
}
