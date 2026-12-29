//! El lote: el sobre común y sus hechos, con sus límites (6.11.6, «El sobre de cada lote» y reglas
//! del Worker).

use crate::hechos::{Hecho, HechoEnSesion};
use crate::ids::{NumeroSesion, VersionContenido, VersionJuego};
use crate::valores::Plataforma;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Versión del formato de los hechos.
pub const ESQUEMA: u16 = 1;
/// Versión del texto de la pregunta (y de la política, P37).
pub const CONSENTIMIENTO: u16 = 1;
/// Hechos por lote, como mucho.
pub const MAX_HECHOS: usize = 100;
/// Bytes por lote, como mucho: 48 KiB, para caber en un `fetch` con `keepalive` (64 KiB en vuelo).
pub const MAX_BYTES: usize = 48 * 1024;
/// Lotes por sesión, como mucho (regla 5 del Worker).
pub const MAX_LOTES: u16 = 300;
/// El `n` más alto de una sesión (regla 5 del Worker).
pub const MAX_N: u32 = 10_000;
/// Sesiones por petición de borrado, como mucho.
pub const MAX_SESIONES_BORRAR: usize = 100;

/// Un lote de hechos de una sesión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Lote {
    pub esquema: u16,
    pub consentimiento: u16,
    pub sesion: NumeroSesion,
    /// Orden del lote en la sesión, de 1 a 300.
    pub lote: u16,
    pub plataforma: Plataforma,
    pub juego: VersionJuego,
    pub contenido: VersionContenido,
    /// De 1 a 100, con `n` creciente.
    pub hechos: Vec<HechoEnSesion>,
}

/// Por qué se rechaza un lote. Ninguna variante repite lo recibido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorLote {
    /// Más de [`MAX_BYTES`].
    DemasiadoGrande { bytes: usize },
    /// No es JSON, le falta un campo, trae uno desconocido, un id mal formado o un número fuera
    /// de rango. Lleva solo la línea y la columna, no el mensaje de `serde_json` (que citaría el
    /// campo desconocido tal como llegó).
    Forma { linea: usize, columna: usize },
    /// `esquema` distinto de [`ESQUEMA`].
    Esquema(u16),
    /// `consentimiento` fuera de 1..=[`CONSENTIMIENTO`].
    Consentimiento(u16),
    /// `lote` fuera de 1..=[`MAX_LOTES`].
    NumeroDeLote(u16),
    /// Sin hechos o con más de [`MAX_HECHOS`].
    CuantosHechos(usize),
    /// Una petición de borrado sin sesiones o con más de [`MAX_SESIONES_BORRAR`].
    CuantasSesiones(usize),
    /// Un `n` fuera de 1..=[`MAX_N`], o que no crece.
    Orden { posicion: usize },
    /// Un campo que no cuadra con otro del mismo hecho (más pasos vistos que pasos, una
    /// explicación de una rueda que no va antes...).
    Incoherente {
        posicion: usize,
        campo: &'static str,
    },
}

impl fmt::Display for ErrorLote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorLote::DemasiadoGrande { bytes } => {
                write!(f, "el lote ocupa {bytes} bytes (máximo {MAX_BYTES})")
            }
            ErrorLote::Forma { linea, columna } => write!(
                f,
                "el lote no tiene la forma esperada (línea {linea}, columna {columna})"
            ),
            ErrorLote::Esquema(e) => write!(f, "esquema {e} desconocido (se espera {ESQUEMA})"),
            ErrorLote::Consentimiento(c) => write!(f, "consentimiento {c} desconocido"),
            ErrorLote::NumeroDeLote(l) => write!(f, "número de lote {l} fuera de 1..={MAX_LOTES}"),
            ErrorLote::CuantosHechos(n) => write!(f, "{n} hechos (de 1 a {MAX_HECHOS})"),
            ErrorLote::CuantasSesiones(n) => {
                write!(f, "{n} sesiones (de 1 a {MAX_SESIONES_BORRAR})")
            }
            ErrorLote::Orden { posicion } => write!(
                f,
                "el hecho {posicion} tiene un `n` fuera de rango o que no crece"
            ),
            ErrorLote::Incoherente { posicion, campo } => {
                write!(f, "el hecho {posicion} no cuadra en `{campo}`")
            }
        }
    }
}

impl std::error::Error for ErrorLote {}

impl Lote {
    /// Lee un lote de los bytes recibidos y lo valida: primero el tamaño (antes de leer nada),
    /// después la forma (tipos cerrados, ids con forma, campos desconocidos) y al final
    /// [`Lote::validar`]. Es lo que hace el Worker con cada `POST /datos/v1/lotes`.
    pub fn desde_json(bytes: &[u8]) -> Result<Lote, ErrorLote> {
        if bytes.len() > MAX_BYTES {
            return Err(ErrorLote::DemasiadoGrande { bytes: bytes.len() });
        }
        let lote: Lote = serde_json::from_slice(bytes).map_err(|e| ErrorLote::Forma {
            linea: e.line(),
            columna: e.column(),
        })?;
        lote.validar()?;
        Ok(lote)
    }

    /// Comprueba lo que los tipos no pueden: versiones, número de lote, cuántos hechos, el orden
    /// de `n`, la coherencia entre campos y el tamaño en JSON. La forma de cada campo ya la
    /// garantizan los tipos (no se puede construir un `IdReto` mal formado).
    pub fn validar(&self) -> Result<(), ErrorLote> {
        if self.esquema != ESQUEMA {
            return Err(ErrorLote::Esquema(self.esquema));
        }
        if !(1..=CONSENTIMIENTO).contains(&self.consentimiento) {
            return Err(ErrorLote::Consentimiento(self.consentimiento));
        }
        if !(1..=MAX_LOTES).contains(&self.lote) {
            return Err(ErrorLote::NumeroDeLote(self.lote));
        }
        if self.hechos.is_empty() || self.hechos.len() > MAX_HECHOS {
            return Err(ErrorLote::CuantosHechos(self.hechos.len()));
        }
        let mut anterior = 0;
        for (posicion, h) in self.hechos.iter().enumerate() {
            if h.n == 0 || h.n > MAX_N || h.n <= anterior {
                return Err(ErrorLote::Orden { posicion });
            }
            anterior = h.n;
            coherente(h).map_err(|campo| ErrorLote::Incoherente { posicion, campo })?;
        }
        let bytes = serde_json::to_vec(self)
            .map(|v| v.len())
            .unwrap_or(usize::MAX);
        if bytes > MAX_BYTES {
            return Err(ErrorLote::DemasiadoGrande { bytes });
        }
        Ok(())
    }

    /// El hecho H01 `inicio` de este lote, si lo trae (va en la fila de la sesión).
    pub fn inicio(&self) -> Option<&HechoEnSesion> {
        self.hechos
            .iter()
            .find(|h| matches!(h.hecho, Hecho::Inicio(_)))
    }
}

fn coherente(h: &HechoEnSesion) -> Result<(), &'static str> {
    match &h.hecho {
        Hecho::Rueda(r) if r.posicion > r.total => Err("posicion"),
        Hecho::Explicacion(e) if e.rueda == 0 || e.rueda >= h.n => Err("rueda"),
        Hecho::Explicacion(e) if e.pasos_vistos > e.pasos_total => Err("pasos_vistos"),
        Hecho::PlanDelJefe(p) if p.pantallas_vistas > p.pantallas_total => Err("pantallas_vistas"),
        Hecho::PlanDelJefe(p) if p.micro_acertadas > p.micro_total => Err("micro_acertadas"),
        Hecho::Lamina(l) if l.pasos_vistos > l.pasos_total => Err("pasos_vistos"),
        Hecho::Repaso(r) if r.aciertos > r.ruedas => Err("aciertos"),
        Hecho::Taller(t) if t.pruebas_pasan > t.pruebas_total => Err("pruebas_pasan"),
        Hecho::CajaTermina(c) if c.alineadas.valor() > c.total.valor() => Err("alineadas"),
        Hecho::CajaTermina(c) if c.ruedas_con_pista.valor() > c.total.valor() => {
            Err("ruedas_con_pista")
        }
        _ => Ok(()),
    }
}

/// `POST /datos/v1/borrar`: los números de sesión cuyos hechos hay que borrar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct PeticionBorrar {
    /// De 1 a [`MAX_SESIONES_BORRAR`], sin repetir.
    pub sesiones: Vec<NumeroSesion>,
}

impl PeticionBorrar {
    /// Lee y valida una petición de borrado. Sus errores son los del lote.
    pub fn desde_json(bytes: &[u8]) -> Result<PeticionBorrar, ErrorLote> {
        if bytes.len() > MAX_BYTES {
            return Err(ErrorLote::DemasiadoGrande { bytes: bytes.len() });
        }
        let mut peticion: PeticionBorrar =
            serde_json::from_slice(bytes).map_err(|e| ErrorLote::Forma {
                linea: e.line(),
                columna: e.column(),
            })?;
        if peticion.sesiones.is_empty() || peticion.sesiones.len() > MAX_SESIONES_BORRAR {
            return Err(ErrorLote::CuantasSesiones(peticion.sesiones.len()));
        }
        peticion.sesiones.sort();
        peticion.sesiones.dedup();
        Ok(peticion)
    }
}
