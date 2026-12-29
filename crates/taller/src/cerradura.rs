//! «Tu cerradura» dentro del juego (fase 6 del Banco Central, plan 2.8 y canon K43).
//!
//! El programa del jugador no se lanza como un proceso de Windows: es el mismo módulo WASM que
//! compila el taller, y el juego le habla por **tuberías** (su entrada y su salida estándar), en una
//! instancia aislada de wasmtime. El protocolo del plan:
//!
//! - el juego escribe una línea por intento: `<secreto> <intento>`;
//! - la cerradura responde una línea: las pistas (`#~..`) o `ERROR <motivo>`.
//!
//! El juego compara cada respuesta con la de la cerradura del Jefe, que es la del núcleo
//! ([`cerradura_del_jefe`]). Si alguna es distinta, salta la alarma y se enseña el caso. De los errores
//! solo se mira que lo sean: el motivo lo redacta cada cual.
//!
//! Se mandan **todos** los intentos de una vez y se leen todas las respuestas: el programa del
//! jugador lee líneas hasta que se acaba la entrada, como haría con `cargo run < intentos.txt`. Una
//! sola instancia para todo el atraco, con los límites de siempre (2 s, 64 MB, 64 KB de salida).

use nucleo::clasico::{Pista, calcular_pistas, leer_combinacion};
use serde::{Deserialize, Serialize};
use wasmtime::Module;

use crate::ejecutar::{Ejecucion, Ejecutor, FinPrograma};
use crate::informe::ResultadoPrueba;
use crate::retos::{PruebaHecha, de_un_corte};

/// Un intento del atraco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turno {
    pub secreto: String,
    pub intento: String,
}

/// La primera respuesta distinta de la del Jefe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Discrepancia {
    /// El número del turno, desde 1.
    pub turno: usize,
    /// La línea que mandó el juego.
    pub entrada: String,
    /// Lo que respondió tu cerradura (`None` si no respondió nada).
    pub tuya: Option<String>,
    pub del_jefe: String,
}

/// Cómo fue el atraco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Atraco {
    /// Las respuestas de tu cerradura, una por línea, tal cual.
    pub respuestas: Vec<String>,
    /// `None`: todas iguales que las del Jefe. Si no, el caso que hace saltar la alarma.
    pub alarma: Option<Discrepancia>,
    /// Cómo terminó el programa (un pánico a mitad de atraco también hace saltar la alarma).
    pub fin: FinPrograma,
    pub errores: String,
}

/// Lo que responde la cerradura del Jefe: las reglas de la caja del juego de terminal.
///
/// ```
/// use taller::cerradura::cerradura_del_jefe;
///
/// assert_eq!(cerradura_del_jefe("4816", "4190"), "#~..");
/// assert_eq!(cerradura_del_jefe("4816", "41"), "ERROR Esta caja tiene 4 cifras y has escrito 2.");
/// ```
pub fn cerradura_del_jefe(secreto: &str, intento: &str) -> String {
    let secreto: Vec<u8> = secreto
        .chars()
        .filter_map(|c| c.to_digit(10))
        .map(|c| c as u8)
        .collect();
    match leer_combinacion(intento, secreto.len()) {
        Ok(cifras) => {
            let pistas = calcular_pistas(&secreto, &cifras);
            pistas.iter().map(Pista::simbolo).collect()
        }
        Err(motivo) => format!("ERROR {motivo}"),
    }
}

/// ¿Vale la respuesta? Las pistas, iguales. Un error, con el motivo que se quiera, pero con alguno.
fn igual_que_el_jefe(tuya: &str, del_jefe: &str) -> bool {
    match del_jefe.starts_with("ERROR ") {
        true => tuya
            .strip_prefix("ERROR ")
            .is_some_and(|motivo| !motivo.trim().is_empty()),
        false => tuya == del_jefe,
    }
}

/// Juega el atraco: manda los `turnos` por la entrada de la cerradura del jugador (ya compilada en
/// `modulo`) y compara cada respuesta con la del Jefe.
pub fn jugar_atraco(ejecutor: &Ejecutor, modulo: &Module, turnos: &[Turno]) -> Atraco {
    let entrada: String = turnos
        .iter()
        .map(|t| format!("{} {}\n", t.secreto, t.intento))
        .collect();
    let ejecucion = ejecutor.ejecutar_programa(modulo, &entrada, &[]);
    let respuestas: Vec<String> = ejecucion
        .salida
        .lines()
        .map(|l| l.trim_end().to_string())
        .collect();
    let alarma = turnos.iter().enumerate().find_map(|(i, turno)| {
        let del_jefe = cerradura_del_jefe(&turno.secreto, &turno.intento);
        let tuya = respuestas.get(i).cloned();
        let bien = tuya
            .as_deref()
            .is_some_and(|t| igual_que_el_jefe(t, &del_jefe));
        (!bien).then(|| Discrepancia {
            turno: i + 1,
            entrada: format!("{} {}", turno.secreto, turno.intento),
            tuya,
            del_jefe,
        })
    });
    Atraco {
        respuestas,
        alarma,
        fin: ejecucion.fin,
        errores: ejecucion.errores,
    }
}

/// Los turnos con los que se juzga la fase 6: combinaciones de 3, 4 y 5 cifras con todas las mezclas de
/// pistas y, después, lo que se teclea sin querer.
pub fn turnos_de_prueba() -> Vec<Turno> {
    const SECRETOS: [&str; 6] = ["482", "071", "4816", "0397", "50913", "86420"];
    const RAROS: [&str; 10] = [
        "",
        "4",
        "123456789",
        "11",
        "4482",
        "hola",
        "4a2",
        "ñandú",
        "-12",
        "4.82",
    ];
    let mut turnos = Vec::new();
    for secreto in SECRETOS {
        let cifras = secreto.as_bytes();
        let largo = cifras.len();
        let mut intentos = vec![secreto.to_string()];
        // La combinación girada y al revés: cifras que están, pero en otro sitio.
        for giro in 1..largo {
            let mut girada = cifras.to_vec();
            girada.rotate_left(giro);
            intentos.push(String::from_utf8_lossy(&girada).into_owned());
        }
        intentos.push(secreto.chars().rev().collect());
        // Unas cifras buenas y otras que no están.
        let ajenas: Vec<char> = ('0'..='9').filter(|c| !secreto.contains(*c)).collect();
        for buenas in 0..largo {
            let resto = ajenas.iter().cycle().take(largo - buenas);
            intentos.push(secreto.chars().take(buenas).chain(resto.copied()).collect());
        }
        turnos.extend(intentos.into_iter().map(|intento| Turno {
            secreto: secreto.into(),
            intento,
        }));
    }
    for raro in RAROS {
        turnos.push(Turno {
            secreto: "482".into(),
            intento: raro.into(),
        });
    }
    turnos
}

pub(crate) fn atraco_de_prueba(ejecutor: &Ejecutor, modulo: &Module) -> Atraco {
    jugar_atraco(ejecutor, modulo, &turnos_de_prueba())
}

/// El atraco contado como una prueba más.
pub(crate) fn contar(atraco: &Atraco) -> Vec<PruebaHecha> {
    let nombre = "El gran golpe".to_string();
    let hecha = |resultado: ResultadoPrueba, explicacion: String| {
        vec![PruebaHecha {
            nombre: nombre.clone(),
            visible: true,
            resultado,
            explicacion,
            distinto: None,
        }]
    };
    // Un corte (un pánico, un bucle sin fin) explica mejor lo que pasa que la línea que falta.
    if !matches!(
        atraco.fin,
        FinPrograma::Termina | FinPrograma::Codigo { .. }
    ) {
        let resultado = de_un_corte(Ejecucion {
            salida: String::new(),
            errores: atraco.errores.clone(),
            fin: atraco.fin.clone(),
            ms: 0,
        });
        let explicacion = resultado.explicacion(&nombre);
        return hecha(resultado, explicacion);
    }
    let Some(caso) = &atraco.alarma else {
        return hecha(ResultadoPrueba::Pasa { ms: 0 }, "Pasa.".into());
    };
    let tuya = caso.tuya.clone();
    let explicacion = format!(
        "**Salta la alarma en el intento {}.** El juego escribió `{}`. La cerradura del Jefe responde \
         `{}` y la tuya {}.",
        caso.turno,
        caso.entrada,
        caso.del_jefe,
        match &tuya {
            Some(tuya) => format!("`{tuya}`"),
            None => "no responde nada".into(),
        }
    );
    let resultado = ResultadoPrueba::Falla {
        obtenido: tuya.unwrap_or_default(),
        esperado: caso.del_jefe.clone(),
    };
    hecha(resultado, explicacion)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_turnos_de_prueba_tienen_de_todo() {
        let turnos = turnos_de_prueba();
        let respuestas: Vec<String> = turnos
            .iter()
            .map(|t| cerradura_del_jefe(&t.secreto, &t.intento))
            .collect();
        for esperada in ["###", "~~~", "...", "#..", "##.", "####", "#####"] {
            assert!(respuestas.iter().any(|r| r == esperada), "{esperada}");
        }
        let errores = respuestas
            .iter()
            .filter(|r| r.starts_with("ERROR "))
            .count();
        assert_eq!(errores, 10, "{respuestas:?}");
        // Caben de sobra en la entrada y la salida de una sola ejecución.
        assert!(turnos.len() < 200);
    }

    #[test]
    fn el_motivo_de_un_error_es_libre_pero_tiene_que_estar() {
        let jefe = "ERROR «a» no es una cifra.";
        assert!(igual_que_el_jefe("ERROR eso no es un número", jefe));
        for mala in ["ERROR", "ERROR  ", "error x", "#.."] {
            assert!(!igual_que_el_jefe(mala, jefe), "{mala}");
        }
        assert!(!igual_que_el_jefe("#.. ", "#.."));
    }
}
