//! Los hechos (catálogo de 6.11.6). El *spike* S12 trae 8 de los 17, los que bastan para medir: el
//! principal (H04 `rueda`), el que va en la fila de la sesión (H01 `inicio`), uno con referencia a
//! otro hecho (H05 `explicacion`) y los de la caja, la alarma, el error y el arranque. Los demás
//! (H02, H06, H08, H10 a H15) se añaden igual en NR16.
//!
//! Cada estructura lleva `deny_unknown_fields`: un campo inventado hace fallar la lectura del lote.

use crate::ids::{IdCaja, IdErrorSistema, IdLamina, IdMalentendido, IdPantalla, IdReto};
use crate::valores::*;
use serde::{Deserialize, Serialize};

/// H01 `inicio`: al empezar la sesión (va en el primer lote).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inicio {
    pub pantalla: Pantalla,
    pub dificultad: Dificultad,
    pub ajuste_automatico: bool,
    pub ofrecer_pista: OfrecerPista,
    pub preguntar_seguridad: bool,
    pub porques: Porques,
    pub prologo_terminado: bool,
    pub distritos_terminados: TramoDistritos,
    pub antiguedad: Antiguedad,
    pub ausencia: Ausencia,
    pub noches: Noches,
}

/// H03 `caja_empieza`: al pulsar «Empezar la caja».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CajaEmpieza {
    pub caja: IdCaja,
    pub aspecto: Aspecto,
    pub contexto: Contexto,
    pub repetida: bool,
}

/// H04 `rueda`: cada rueda respondida o con «No lo sé todavía». El que calibra los retos.
///
/// El catálogo llama `tipo` al tipo de reto, pero `tipo` ya es la etiqueta del hecho: aquí es
/// `tipo_reto` (ver el informe de S12, «Lo que el plan tiene que ajustar»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rueda {
    pub reto: IdReto,
    pub revision: Acotado<1, 999>,
    pub tipo_reto: TipoReto,
    pub nivel: Nivel,
    pub caja: IdCaja,
    pub posicion: Acotado<1, 50>,
    pub total: Acotado<1, 50>,
    pub intercalada: bool,
    pub vez: Acotado<1, 9>,
    pub vuelve: bool,
    pub visto_hace: VistoHace,
    pub resultado: ResultadoRueda,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eleccion: Option<Eleccion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub malentendido: Option<IdMalentendido>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub porque: Option<ResultadoPorque>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seguridad: Option<Seguridad>,
    pub pista: Acotado<0, 3>,
    pub estetoscopio_gratis: bool,
    pub silenciador: bool,
    pub lamina_antes: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modo_respuesta: Option<ModoRespuesta>,
    /// Segundos, redondeados a 5, tope 900.
    pub tiempo_s: Redondeado<5, 900>,
    pub tanteo: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leitner: Option<Acotado<0, 5>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intervalo: Option<Intervalo>,
}

/// H05 `explicacion`: al cerrar el resultado de una rueda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explicacion {
    /// El `n` de su H04 `rueda`, que va antes en la misma sesión.
    pub rueda: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ficha: Option<Ficha>,
    /// `0` si son menos de 3 s; si no, redondeados a 5 con un mínimo de 5 (tope 600).
    pub ficha_s: Redondeado<5, 600>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lamina: Option<IdLamina>,
    pub pasos_vistos: Acotado<0, 50>,
    pub pasos_total: Acotado<0, 50>,
    pub mensaje_original: bool,
    pub inspectora: bool,
}

/// H07 `alarma`: al encenderse un piloto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alarma {
    pub caja: IdCaja,
    pub piloto: Acotado<1, 3>,
    pub general: bool,
    pub silenciador: bool,
}

/// H09 `caja_termina`: al abrir la caja o salir de ella sin abrirla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CajaTermina {
    pub caja: IdCaja,
    pub abierta: bool,
    pub alineadas: Acotado<0, 50>,
    pub total: Acotado<1, 50>,
    pub alarmas: Acotado<0, 3>,
    pub ruedas_con_pista: Acotado<0, 50>,
    pub botin: TramoBotin,
    pub marcha_baja: bool,
    /// Segundos, redondeados a 5, tope 7200.
    pub tiempo_s: Redondeado<5, 7200>,
}

/// H16 `error`: al mostrarse un error del sistema. Sin trazas, sin mensajes, sin URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorSistema {
    pub error: IdErrorSistema,
    pub pantalla: IdPantalla,
}

/// H17 `arranque`: al quedar lista la primera rueda o la pantalla de la partida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arranque {
    /// Milisegundos redondeados a 250, tope 30 000.
    pub primera_pantalla_ms: Redondeado<250, 30_000>,
}

/// Un hecho. Viaja con su nombre en `tipo` (`{"tipo": "rueda", ...}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Hecho {
    Inicio(Inicio),
    CajaEmpieza(CajaEmpieza),
    Rueda(Rueda),
    Explicacion(Explicacion),
    Alarma(Alarma),
    CajaTermina(CajaTermina),
    Error(ErrorSistema),
    Arranque(Arranque),
}

impl Hecho {
    /// El nombre con el que viaja y con el que se guarda en la columna `tipo`.
    pub fn nombre(&self) -> &'static str {
        match self {
            Hecho::Inicio(_) => "inicio",
            Hecho::CajaEmpieza(_) => "caja_empieza",
            Hecho::Rueda(_) => "rueda",
            Hecho::Explicacion(_) => "explicacion",
            Hecho::Alarma(_) => "alarma",
            Hecho::CajaTermina(_) => "caja_termina",
            Hecho::Error(_) => "error",
            Hecho::Arranque(_) => "arranque",
        }
    }

    /// Su número del catálogo (`H01` a `H17`, canon K113).
    pub fn codigo(&self) -> &'static str {
        match self {
            Hecho::Inicio(_) => "H01",
            Hecho::CajaEmpieza(_) => "H03",
            Hecho::Rueda(_) => "H04",
            Hecho::Explicacion(_) => "H05",
            Hecho::Alarma(_) => "H07",
            Hecho::CajaTermina(_) => "H09",
            Hecho::Error(_) => "H16",
            Hecho::Arranque(_) => "H17",
        }
    }

    /// El reto, solo en `rueda`: va en su propia columna para las consultas por reto.
    pub fn reto(&self) -> Option<&IdReto> {
        match self {
            Hecho::Rueda(r) => Some(&r.reto),
            _ => None,
        }
    }

    /// El resto del hecho en JSON, sin `tipo` (que tiene su columna): la columna `datos`.
    pub fn datos_json(&self) -> String {
        let resultado = match self {
            Hecho::Inicio(h) => serde_json::to_string(h),
            Hecho::CajaEmpieza(h) => serde_json::to_string(h),
            Hecho::Rueda(h) => serde_json::to_string(h),
            Hecho::Explicacion(h) => serde_json::to_string(h),
            Hecho::Alarma(h) => serde_json::to_string(h),
            Hecho::CajaTermina(h) => serde_json::to_string(h),
            Hecho::Error(h) => serde_json::to_string(h),
            Hecho::Arranque(h) => serde_json::to_string(h),
        };
        // Solo tipos cerrados sin mapas ni flotantes: serializar no puede fallar.
        resultado.expect("un hecho siempre se puede serializar")
    }
}

/// Un hecho con su orden (`n`) y su momento (`t`) en la sesión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HechoEnSesion {
    /// Orden del hecho en la sesión, de 1 a 10 000.
    pub n: u32,
    /// Segundos desde el inicio de la sesión, redondeados a 10 (tope 43 200).
    pub t: SegundosSesion,
    #[serde(flatten)]
    pub hecho: Hecho,
}
