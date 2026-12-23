//! El diario de sesión: lo que guarda «Exportar diario de sesión» (canon K111) y cómo se lee.
//!
//! El archivo lleva dos cosas de cada sesión: los **hechos**, que son los mismos que los datos de uso y
//! se miden igual, y las **entradas**, que es todo lo que pasó, también lo tecleado. Las entradas son
//! para reproducir un fallo o para leerlas; aquí solo se cuentan.

use std::fmt::Write;

use datos_uso::Hecho;
use datos_uso::metricas::{Minimos, Sesion, calcular};
use datos_uso::valores::ResultadoRueda;
use nucleo::Reto;
use serde::Deserialize;

use super::informe::{Cabecera, redactar};

/// La versión del archivo que se sabe leer.
pub const FORMATO: u32 = 1;

#[derive(Debug, Deserialize)]
pub struct Diario {
    pub formato: u32,
    pub exportado: String,
    pub sesiones: Vec<SesionDelDiario>,
}

#[derive(Debug, Deserialize)]
pub struct SesionDelDiario {
    /// Cuándo empezó, con su hora: `2027-05-10T18:03:00Z`.
    pub empieza: String,
    pub datos: Sesion,
    #[serde(default)]
    pub entradas: Vec<serde_json::Value>,
}

/// Lee el archivo. Si es de otra versión, lo dice.
pub fn leer(texto: &str) -> Result<Diario, String> {
    #[derive(Deserialize)]
    struct Formato {
        formato: u32,
    }
    let roto = |e: serde_json::Error| format!("no es un diario de sesión: {e}");
    let Formato { formato } = serde_json::from_str(texto).map_err(roto)?;
    if formato != FORMATO {
        return Err(format!(
            "este diario es de la versión {formato} y aquí se lee la {FORMATO}: usa el `xtask` de la \
             misma versión del juego"
        ));
    }
    serde_json::from_str(texto).map_err(roto)
}

/// El informe del diario: las mismas cuentas que las de los datos de uso y, además, los tropiezos.
pub fn analizar(diario: &Diario, reto: &dyn Fn(&str) -> Option<Reto>) -> String {
    let sesiones: Vec<Sesion> = diario.sesiones.iter().map(|s| s.datos.clone()).collect();
    let entradas: usize = diario.sesiones.iter().map(|s| s.entradas.len()).sum();
    let cabecera = Cabecera {
        titulo: "Tu diario de sesión".into(),
        origen: format!(
            "Exportado el {}. Entradas: {entradas}. Es de una sola persona: orienta, no demuestra nada.",
            diario.exportado
        ),
        minimos: Minimos::UNA_PERSONA,
        reto,
    };
    let informe = calcular(&sesiones, Minimos::UNA_PERSONA);
    let mut texto = redactar(&informe, &cabecera);
    tropiezos(diario, reto, &mut texto);
    texto
}

/// Rueda a rueda, lo que no salió a la primera: es lo que se comenta después de cada sesión.
fn tropiezos(diario: &Diario, reto: &dyn Fn(&str) -> Option<Reto>, texto: &mut String) {
    let _ = write!(texto, "\n## Tropiezos, uno a uno\n");
    for sesion in &diario.sesiones {
        let _ = write!(texto, "\nSesión del {}:\n\n", sesion.empieza);
        let mut alguno = false;
        for hecho in &sesion.datos.hechos {
            let Hecho::Rueda(rueda) = &hecho.hecho else {
                continue;
            };
            if rueda.resultado == ResultadoRueda::Acierto {
                continue;
            }
            alguno = true;
            let momento = hecho.t.valor();
            let titulo = reto(rueda.reto.como_str()).map(|r| format!(" «{}»", r.titulo));
            let que = match rueda.resultado {
                ResultadoRueda::NoLoSe => "no lo sabías",
                ResultadoRueda::Casi => "casi",
                ResultadoRueda::Desconocida => "respuesta desconocida: ¿vale?",
                _ => "fallo",
            };
            let idea = rueda.malentendido.as_ref();
            let _ = writeln!(
                texto,
                "- {:02}:{:02} {}{}: {que}, en {} s{}.",
                momento / 60,
                momento % 60,
                rueda.reto,
                titulo.unwrap_or_default(),
                rueda.tiempo_s.valor(),
                idea.map(|m| format!(" ({m})")).unwrap_or_default(),
            );
        }
        if !alguno {
            texto.push_str("Ninguno.\n");
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use datos_uso::ejemplo::lote_de_100;
    use serde_json::json;

    fn archivo(formato: u32) -> String {
        let mut lote = serde_json::to_value(lote_de_100()).unwrap();
        let mut hechos = lote["hechos"].take();
        let mut inicio = hechos.as_array_mut().unwrap().remove(0);
        let inicio = inicio.as_object_mut().unwrap();
        for de_fuera in ["n", "t", "tipo"] {
            inicio.remove(de_fuera);
        }
        json!({
            "formato": formato,
            "exportado": "2027-05-10",
            "sesiones": [{
                "empieza": "2027-05-10T18:03:00Z",
                "datos": {
                    "plataforma": "web",
                    "juego": "0.1.0",
                    "inicio": inicio,
                    "hechos": hechos,
                },
                "entradas": [{ "cualquier": "cosa" }],
            }],
        })
        .to_string()
    }

    #[test]
    fn se_lee_y_se_cuenta() {
        let diario = leer(&archivo(FORMATO)).unwrap();
        let texto = analizar(&diario, &|_| None);
        assert!(texto.contains("Entradas: 1."));
        assert!(texto.contains("Sesión del 2027-05-10T18:03:00Z"));
        assert!(texto.contains("Sesiones: 1 (web: 1)"), "{texto}");
    }

    #[test]
    fn de_otra_version_no() {
        let error = leer(&archivo(9)).unwrap_err();
        assert!(error.contains("versión 9"), "{error}");
        assert!(leer("{}").unwrap_err().contains("no es un diario"));
    }
}
