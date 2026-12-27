//! Las partidas vistas desde fuera: de quién es cada una, y el archivo que se exporta y se importa.
//!
//! Nada de esto necesita el contenido del juego. Lo usan la pantalla «¿Quién juega?», que enseña varias
//! sin abrir ninguna, y el programa de escritorio, que comprueba cada partida antes de escribirla.
//!
//! **Rust que se ve aquí:** `map_err` cambia el error técnico de dentro por una frase que entiende
//! cualquiera, y `?` la devuelve (parada 11).

use serde::Serialize;

use super::guardado::{danada, leer_version};
use super::{Partida, id_nuevo};
use crate::azar::Azar;
use crate::contenido::{LogroId, Parada, Renombres};
use crate::error::ErrorNucleo;
use crate::perfil::Perfil;

/// Lo primero que dice un archivo exportado.
const TIPO: &str = "partida de Revientacajas";
/// Ninguna partida se acerca: en un año de juego diario no pasa de 300 KB (plan 6.5.6).
const TAMANO_MAXIMO: usize = 4 * 1024 * 1024;

/// De quién es una partida y por dónde va.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ResumenPartida {
    /// `"p-3f9a1c2e"`. Es también el nombre con el que se guarda.
    pub id: String,
    /// La versión de la forma en que está guardada.
    pub version: u32,
    pub perfil: Perfil,
    pub titulo: Option<LogroId>,
    /// Las paradas, de la 1 a la 15, con el pestillo retirado.
    pub pestillos: Vec<u8>,
    /// Se ha superado el reto final.
    pub terminada: bool,
    pub insignias: u32,
    pub llaves: u32,
    /// El último día de juego en que se hizo algo, contado desde la época.
    pub ultimo_dia: Option<u32>,
}

/// Una partida sacada de un archivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PartidaImportada {
    pub resumen: ResumenPartida,
    /// Lo que hay que guardar, tal cual.
    pub partida: String,
}

impl Partida {
    /// Comprueba una partida guardada y dice de quién es, sin el contenido del juego.
    pub fn examinar(guardada: &str) -> Result<ResumenPartida, ErrorNucleo> {
        let leida = leer_version(guardada, &Renombres::default())?;
        Ok(leida.partida.de_quien_es(leida.version))
    }

    fn de_quien_es(&self, version: u32) -> ResumenPartida {
        let paradas = self.historia.paradas.iter();
        ResumenPartida {
            id: self.id.clone(),
            version,
            perfil: self.perfil.clone().arreglado(),
            titulo: self.coleccion.titulo.clone(),
            pestillos: paradas
                .filter_map(|(parada, progreso)| match parada {
                    Parada::Numero(n) if *n > 0 && progreso.terminada => Some(*n),
                    _ => None,
                })
                .collect(),
            terminada: self.historia.final_superado,
            insignias: self.logros.len() as u32,
            llaves: self.conceptos.values().filter(|l| l.aciertos > 0).count() as u32,
            ultimo_dia: self.reloj.ultimo_dia_jugado,
        }
    }

    /// El archivo que se lleva una partida a otro equipo: la partida guardada, con dos campos delante
    /// que dicen qué es y qué versión del juego lo escribió. `juego`: `"1.0.0"`.
    pub fn archivo(guardada: &str, juego: &str) -> Result<String, ErrorNucleo> {
        Partida::examinar(guardada)?;
        // Se copia tal cual, sin leerla y volverla a escribir: así no se pierde nada.
        let campos = guardada.trim_start().strip_prefix('{').unwrap_or_default();
        let tipo = serde_json::to_string(TIPO).expect("un texto siempre se puede escribir");
        let juego = serde_json::to_string(juego).expect("un texto siempre se puede escribir");
        Ok(format!(
            "{{\"tipo\":{tipo},\"version_juego\":{juego},{campos}"
        ))
    }

    /// Lee un archivo exportado. Con `semilla` entra como una partida nueva, con otro identificador; sin
    /// ella, conserva el suyo.
    pub fn importar(archivo: &str, semilla: Option<u64>) -> Result<PartidaImportada, ErrorNucleo> {
        let ajeno = || ErrorNucleo::NoPermitido("Este archivo no es una partida de Revientacajas.");
        if archivo.len() > TAMANO_MAXIMO {
            return Err(ajeno());
        }
        // Algunos editores ponen esta marca al guardar un texto.
        let archivo = archivo.trim_start_matches('\u{feff}');
        let valor = json::analizar(archivo).map_err(|_| ajeno())?;
        let campos = valor.objeto().map_err(|_| ajeno())?;
        match campos.o_defecto::<Option<String>>("tipo") {
            Ok(Some(tipo)) if tipo == TIPO => {}
            // Una partida guardada también vale: es la misma, sin los dos campos.
            Ok(None) if campos.campo::<u32>("version").is_ok() => {}
            _ => return Err(ajeno()),
        }
        let leida = leer_version(archivo, &Renombres::default())?;
        let (mut partida, version) = (leida.partida, leida.version);
        if let Some(semilla) = semilla {
            partida.id = id_nuevo(&mut Azar::desde_semilla(semilla));
        }
        Ok(PartidaImportada {
            resumen: partida.de_quien_es(version),
            partida: partida.exportar(),
        })
    }
}

/// ¿Tiene la forma que da [`id_nuevo`]? El escritorio lo usa como nombre de carpeta: un archivo retocado
/// no puede llevar aquí una ruta.
pub(super) fn comprobar_id(id: &str) -> Result<(), ErrorNucleo> {
    let cifras = id.strip_prefix("p-").unwrap_or_default();
    let bien = cifras.len() == 8
        && cifras
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    match bien {
        true => Ok(()),
        false => Err(danada("su identificador no es de los del juego")),
    }
}
