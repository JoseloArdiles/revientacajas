//! Lo que la web pide: «el guion X resuelto», cada paso con su escena, su disposición y su error
//! si lo hay (plan 6.9.1 y 6.9.9). La piel de Svelte no decide nada: solo dibuja esto.

use serde::{Deserialize, Serialize};

use crate::disponer::{Disposicion, disponer, disponer_con};
use crate::escena::{ErrorPrestamo, Escena, Modo};
use crate::guion::{Guion, ResultadoDeclarado};
use crate::resolver::{Cinta, ErrorGuion, resolver};

/// Un guion resuelto y dispuesto para un ancho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct GuionResuelto {
    pub id: String,
    pub titulo: String,
    pub codigo: String,
    /// Ejecución (compila) o revisión («Así lo lee el Escribano»).
    pub modo: Modo,
    /// Si existe, la lámina lleva el sello «Simplificado» con este texto.
    pub simplificado: Option<String>,
    pub ancho: i32,
    /// El alto mayor de todos los pasos: así el dibujo no cambia de tamaño al girar la manivela.
    pub alto: i32,
    pub pasos: Vec<PasoGuion>,
    pub cintas: Vec<Cinta>,
    /// El error del Escribano, si el programa no compila.
    pub error: Option<ErrorPrestamo>,
}

/// Un paso listo para dibujar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PasoGuion {
    /// Desde 1: «Paso 2 de 5».
    pub numero: usize,
    pub linea: u16,
    pub narracion: String,
    pub hipotesis: Option<String>,
    pub texto_equivalente: String,
    pub error: Option<ErrorPrestamo>,
    pub despues_del_error: bool,
    pub escena: Escena,
    pub disposicion: Disposicion,
}

/// Resuelve el guion y dispone cada paso para `ancho` unidades.
pub fn preparar(guion: &Guion, ancho: i32) -> Result<GuionResuelto, ErrorGuion> {
    let resuelto = resolver(guion)?;
    // Primera vuelta: el alto mayor del mostrador en todos los pasos. Segunda: todos los pasos con
    // ese alto, para que la consigna no cambie de sitio al girar la manivela.
    let alto_mostrador = resuelto
        .pasos
        .iter()
        .filter_map(|p| {
            let d = disponer(&p.escena, ancho);
            d.nodos
                .iter()
                .find(|n| n.id == "zona-mostrador")
                .map(|n| n.alto)
        })
        .max()
        .unwrap_or(0);
    let mut pasos: Vec<PasoGuion> = resuelto
        .pasos
        .into_iter()
        .map(|p| PasoGuion {
            disposicion: disponer_con(&p.escena, ancho, alto_mostrador),
            numero: p.numero,
            linea: p.linea,
            narracion: p.narracion,
            hipotesis: p.hipotesis,
            texto_equivalente: p.texto_equivalente,
            error: p.error,
            despues_del_error: p.despues_del_error,
            escena: p.escena,
        })
        .collect();
    let alto = pasos.iter().map(|p| p.disposicion.alto).max().unwrap_or(0);
    for p in &mut pasos {
        p.disposicion.alto = alto;
    }
    Ok(GuionResuelto {
        id: guion.id.clone(),
        titulo: guion.titulo.clone(),
        codigo: guion.codigo.clone(),
        modo: match guion.resultado {
            ResultadoDeclarado::Compila { .. } => Modo::Ejecucion,
            ResultadoDeclarado::NoCompila { .. } => Modo::Revision,
        },
        simplificado: guion.simplificado.clone(),
        ancho: pasos.first().map(|p| p.disposicion.ancho).unwrap_or(ancho),
        alto,
        pasos,
        cintas: resuelto.cintas,
        error: resuelto.error,
    })
}
