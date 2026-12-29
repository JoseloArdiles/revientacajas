//! # Las respuestas que el juego no conocía (plan maestro 2.4.5)
//!
//! Cuando una respuesta no está en ninguna lista y el taller comprueba que funciona, se apunta en
//! `propuestas.json`. «Exportar propuestas» hace un archivo que se puede enviar a quien mantiene el
//! contenido. **Nada se envía solo.**

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use taller::correr::RespuestaPorProbar;

use crate::partidas::{escribir_entero, leer_si_esta};

/// Con más, se van las más viejas.
const MAXIMO: usize = 200;

/// Una respuesta que funciona y no estaba prevista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Propuesta {
    /// La versión del juego en la que no se conocía.
    pub version_juego: String,
    /// El programa entero, con la respuesta puesta.
    #[serde(flatten)]
    pub programa: RespuestaPorProbar,
}

pub struct Propuestas {
    ruta: PathBuf,
    cerrojo: Mutex<()>,
}

impl Propuestas {
    pub fn en(ruta: PathBuf) -> Propuestas {
        Propuestas {
            ruta,
            cerrojo: Mutex::new(()),
        }
    }

    fn leer(&self) -> Result<Vec<Propuesta>, String> {
        let texto = leer_si_esta(&self.ruta)
            .map_err(|e| format!("No se han podido leer las propuestas: {e}"))?;
        match texto {
            None => Ok(Vec::new()),
            Some(texto) => serde_json::from_str(&texto)
                .map_err(|e| format!("`propuestas.json` no se entiende: {e}")),
        }
    }

    /// Apunta una. Dice si es nueva: la misma dos veces no se repite.
    pub fn apuntar(&self, programa: &RespuestaPorProbar) -> Result<bool, String> {
        let _turno = self.cerrojo.lock().unwrap_or_else(PoisonError::into_inner);
        let mut propuestas = self.leer()?;
        if propuestas.iter().any(|p| p.programa == *programa) {
            return Ok(false);
        }
        propuestas.push(Propuesta {
            version_juego: env!("CARGO_PKG_VERSION").into(),
            programa: programa.clone(),
        });
        let sobran = propuestas.len().saturating_sub(MAXIMO);
        propuestas.drain(..sobran);
        let texto = serde_json::to_string_pretty(&propuestas).map_err(|e| e.to_string())?;
        if let Some(carpeta) = self.ruta.parent() {
            std::fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
        }
        escribir_entero(&self.ruta, &texto)
            .map_err(|e| format!("No se ha podido apuntar la propuesta: {e}"))?;
        Ok(true)
    }

    pub fn cuantas(&self) -> Result<usize, String> {
        let _turno = self.cerrojo.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.leer()?.len())
    }

    /// El texto del archivo que se exporta. `None` si no hay ninguna.
    pub fn exportar(&self) -> Result<Option<String>, String> {
        let _turno = self.cerrojo.lock().unwrap_or_else(PoisonError::into_inner);
        let propuestas = self.leer()?;
        if propuestas.is_empty() {
            return Ok(None);
        }
        let texto = serde_json::to_string_pretty(&propuestas).map_err(|e| e.to_string())?;
        Ok(Some(texto))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use taller::correr::{ArchivoPorProbar, SalidaEsperada};

    fn respuesta(n: usize) -> RespuestaPorProbar {
        RespuestaPorProbar {
            reto: "R03.22".into(),
            archivos: vec![ArchivoPorProbar {
                ruta: "src/main.rs".into(),
                codigo: format!("fn main() {{ println!(\"{n}\"); }}"),
                biblioteca: None,
            }],
            salida: SalidaEsperada::default(),
        }
    }

    #[test]
    fn se_apuntan_una_vez_y_caben_doscientas() {
        let carpeta = tempfile::tempdir().unwrap();
        let propuestas = Propuestas::en(carpeta.path().join("datos/propuestas.json"));
        assert_eq!(propuestas.exportar().unwrap(), None);
        assert!(propuestas.apuntar(&respuesta(0)).unwrap());
        assert!(!propuestas.apuntar(&respuesta(0)).unwrap());
        assert_eq!(propuestas.cuantas().unwrap(), 1);
        for n in 1..=MAXIMO {
            propuestas.apuntar(&respuesta(n)).unwrap();
        }
        assert_eq!(propuestas.cuantas().unwrap(), MAXIMO);
        // La más vieja es la que se ha ido.
        let texto = propuestas.exportar().unwrap().unwrap();
        let leidas: Vec<Propuesta> = serde_json::from_str(&texto).unwrap();
        assert_eq!(leidas[0].programa, respuesta(1));
        assert_eq!(leidas[0].version_juego, env!("CARGO_PKG_VERSION"));
    }
}
