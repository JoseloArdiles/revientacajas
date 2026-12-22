//! La frontera entre la interfaz y el núcleo: **acciones** que entran y **eventos** que salen.
//!
//! La interfaz pide algo («el jugador respondió esto»), el núcleo decide y devuelve qué pasó, en
//! orden. Una misma lista de acciones produce siempre la misma lista de eventos, así que una
//! partida se puede probar y reproducir (plan maestro 6.5.2).
//!
//! Los nombres siguen el canon: `PonerSilenciador` y no «montar» (K55), `CajaDistritoAbierta` y no
//! «bóveda» (K73), el refuerzo es de Reme (K07).

use serde::{Deserialize, Serialize};

use crate::clasico::Intento;
#[cfg(feature = "superficie-completa")]
use crate::contenido::ConceptoId;
use crate::contenido::{CajaId, Parada, RetoId};
use crate::evaluar::{Explicacion, Respuesta};
use crate::json::con_etiqueta;
use crate::perfil::{Dificultad, Perfil};
use crate::vista::VistaPartida;

con_etiqueta! {
    "Accion"
    /// Lo que la interfaz le pide al núcleo.
    #[derive(Debug, Clone, PartialEq)]
    pub enum Accion {
        /// Ponerse delante de una caja. Si estaba a medias, sigue donde se dejó; si ya se abrió (o en la
        /// taquilla saltó la alarma), empieza de nuevo.
        EmpezarCaja { parada: Parada, caja: CajaId },
        /// Quien juega probó una combinación en una rueda: su respuesta al reto.
        Responder {
            reto: RetoId,
            respuesta: Respuesta,
            tiempo_ms: u32,
        },
        /// Pulsó «No lo sé todavía».
        NoLoSe { reto: RetoId },
        /// Probó una combinación en la taquilla de la estación. Llega tal como se tecleó: leerla y
        /// decir qué le falta es cosa del núcleo.
        ProbarCombinacion { caja: CajaId, combinacion: String },
        /// Alias, trato, silueta y pañuelo (P03 y Ajustes).
        CambiarPerfil { perfil: Perfil },
        /// Un ajuste que cambia las reglas. Los de presentación son de la interfaz (plan 6.5.5).
        CambiarAjusteDeJuego { ajuste: AjusteDeJuego },

        // El resto de la lista completa (sistemas §10.5). Solo entran con la *feature*
        // `superficie-completa`, que sirve para medir cuánto pesará el WASM en H2 (plan 6.12.1).
        #[cfg(feature = "superficie-completa")]
        ResponderPorque { reto: RetoId, razon: u8 },
        #[cfg(feature = "superficie-completa")]
        PedirPista { reto: RetoId },
        #[cfg(feature = "superficie-completa")]
        PonerSilenciador { caja: CajaId },
        #[cfg(feature = "superficie-completa")]
        BajarMarcha { caja: CajaId, aceptar: bool },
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
        RegistrarLectura { lectura: completa::Lectura },
    }
}

con_etiqueta! {
    "AjusteDeJuego"
    /// Los ajustes de juego que se pueden cambiar. De momento, el que se elige en P03.
    #[derive(Debug, Clone, PartialEq)]
    pub enum AjusteDeJuego {
        Dificultad {
            valor: Dificultad,
        },

        #[cfg(feature = "superficie-completa")]
        PreguntarSeguridad {
            activo: bool,
        },
        #[cfg(feature = "superficie-completa")]
        ConsejosFerro {
            activo: bool,
        },
        #[cfg(feature = "superficie-completa")]
        AvisoRepaso {
            activo: bool,
        },
    }
}

/// Lo que el núcleo cuenta que ha pasado, en orden. Las ruedas se numeran desde 1, como se leen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Evento {
    /// Siempre llega, se acierte o no: la corrección y la explicación del Escribano.
    ExplicacionLista {
        reto: RetoId,
        /// En una caja (`Box`) porque pesa mucho más que los demás eventos. En JSON no se nota.
        explicacion: Box<Explicacion>,
    },
    /// Una rueda quedó alineada (acierto). `rueda` dice cuál y `alineadas`, cuántas van: no
    /// coinciden si alguna está en espera.
    RuedaAlineada { rueda: u8, alineadas: u8, total: u8 },
    /// Se encendió un piloto de alarma (fallo). Con los tres encendidos ya no llega: no hay más.
    PilotoEncendido { pilotos: u8 },
    /// La rueda vuelve después, con otra variante si la hay. No llega cuando no queda ninguna otra
    /// por delante: entonces vuelve en ese momento.
    RuedaEnEspera { rueda: u8, vuelve_tras: u8 },
    /// Se abrió una caja: la apertura corta.
    CajaAbierta { caja: CajaId },
    /// Se abrió la caja del distrito: la apertura completa.
    CajaDistritoAbierta { parada: Parada },
    /// La taquilla contestó a una combinación, con una pista por cifra.
    CombinacionProbada { intento: Intento, quedan: u8 },
    /// Lo tecleado no es una combinación (faltan cifras, hay una repetida...). No gasta intento.
    CombinacionRechazada { motivo: String },
    /// Se acabaron los intentos de la taquilla. No se pierde nada: se enseña la combinación y
    /// `EmpezarCaja` pone otra.
    AlarmaClasica { combinacion: Vec<u8> },

    #[cfg(feature = "superficie-completa")]
    AlarmaGeneral { bolsa_perdida: u32 },
    #[cfg(feature = "superficie-completa")]
    PreguntaPorque { reto: RetoId, razones: Vec<String> },
    #[cfg(feature = "superficie-completa")]
    RefuerzoOfrecido { concepto: ConceptoId },
    #[cfg(feature = "superficie-completa")]
    BolsaCobrada { monedas: u32, prima: u32 },
    #[cfg(feature = "superficie-completa")]
    PestilloRetirado { parada: Parada, dorado: bool },
    #[cfg(feature = "superficie-completa")]
    LlaveCambia {
        concepto: ConceptoId,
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

/// Lo que devuelve `despachar`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Resultado {
    /// Lo que pasó, en orden.
    pub eventos: Vec<Evento>,
    /// Cómo queda todo después.
    pub vista: VistaPartida,
    /// ¿Cambió algo que haya que guardar?
    pub guardar: bool,
}

/// Tipos de apoyo de la superficie completa. Son provisionales: solo dan al WASM un tamaño
/// parecido al que tendrá con todas las acciones y eventos.
#[cfg(feature = "superficie-completa")]
pub mod completa {
    use serde::{Deserialize, Serialize};

    use crate::contenido::{ConceptoId, Parada};
    use crate::json::con_etiqueta;

    macro_rules! id {
        ($($nombre:ident),*) => {$(
            #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
            #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
            #[serde(transparent)]
            pub struct $nombre(pub String);
        )*};
    }
    id!(LogroId, CosmeticoId);

    con_etiqueta! {
        "Jugada"
        #[derive(Debug, Clone, PartialEq)]
        pub enum Jugada {
            Mover { pieza: u8, destino: u8 },
            Soltar { pieza: u8 },
            Elegir { opcion: u8 },
        }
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

    con_etiqueta! {
        "FiltroRepaso"
        #[derive(Debug, Clone, PartialEq)]
        pub enum FiltroRepaso {
            Todo,
            Parada { parada: Parada },
            Llave { concepto: ConceptoId },
        }
    }

    con_etiqueta! {
        "Lectura"
        #[derive(Debug, Clone, PartialEq)]
        pub enum Lectura {
            FichaEscribano { codigo: String },
            Lamina { guion: String, pasos: u8 },
            Libro { capitulo: String },
            PlanDelJefe { parada: Parada },
        }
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
