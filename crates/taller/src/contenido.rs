//! Lo que el taller sabe de los retos y la interfaz no.
//!
//! `cargo xtask contenido` lo escribe y el programa de escritorio lo lleva dentro. Está aparte del
//! contenido del juego para que las pruebas ocultas, las soluciones y las chapuzas no lleguen a la web.

use serde::{Deserialize, Serialize};

use crate::escribano::Articulos;
use crate::etapas::EncargoTaller;
use crate::retos::RetoTaller;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContenidoTaller {
    #[serde(default)]
    pub retos: Vec<RetoTaller>,
    #[serde(default)]
    pub encargos: Vec<EncargoTaller>,
    /// Cómo se traducen los mensajes de `rustc`.
    #[serde(default)]
    pub escribano: Articulos,
}

impl ContenidoTaller {
    pub fn leer(json: &str) -> Result<ContenidoTaller, String> {
        serde_json::from_str(json)
            .map_err(|e| format!("El contenido del taller no se entiende: {e}"))
    }

    /// Un reto por su identificador. El mensaje de error es para quien juega.
    pub fn reto(&self, id: &str) -> Result<&RetoTaller, String> {
        let reto = self.retos.iter().find(|r| r.id == id);
        reto.ok_or_else(|| format!("El taller no conoce el reto «{id}»."))
    }

    pub fn encargo(&self, id: &str) -> Result<&EncargoTaller, String> {
        let encargo = self.encargos.iter().find(|e| e.id == id);
        encargo.ok_or_else(|| format!("El taller no conoce el encargo «{id}»."))
    }
}
