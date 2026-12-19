//! La **triple coherencia** (plan 6.9.8, garantía 1): lo que declara el guion, lo que dice el
//! comprobador de juguete y lo que dice `rustc` tienen que coincidir en el código del error, en la
//! línea principal y en las líneas relacionadas.
//!
//! Este módulo no compila nada: recibe lo que dijo `rustc` ya leído ([`Veredicto`]). Quien compila
//! es el taller, en las pruebas y, más adelante, en `cargo xtask contenido`. Así `memoria` sigue
//! siendo Rust puro y entra en el WASM de la web.

use crate::guion::{Guion, Op, ResultadoDeclarado};
use crate::resolver::{Resuelto, resolver};
use crate::validar::validar;

/// Lo que dice un compilador (el de verdad o el de juguete) de un programa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredicto {
    Compila,
    NoCompila(Vec<ErrorCompilador>),
}

/// Un error de compilación: el código, la línea de la marca `^^^` y las de las marcas `---`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCompilador {
    pub codigo: String,
    pub linea: u16,
    /// Ordenadas y sin repetir.
    pub relacionadas: Vec<u16>,
}

impl Veredicto {
    /// «compila» o «E0499 en la línea 4 (relacionadas: 3 y 5)».
    pub fn describir(&self) -> String {
        match self {
            Veredicto::Compila => "compila".into(),
            Veredicto::NoCompila(errores) => errores
                .iter()
                .map(|e| {
                    let rel = if e.relacionadas.is_empty() {
                        "sin relacionadas".into()
                    } else {
                        format!("relacionadas: {}", lista(&e.relacionadas))
                    };
                    format!("{} en la línea {} ({rel})", e.codigo, e.linea)
                })
                .collect::<Vec<_>>()
                .join("; "),
        }
    }
}

/// «3», «3 y 5», «2, 3 y 5».
fn lista(lineas: &[u16]) -> String {
    let textos: Vec<String> = lineas.iter().map(u16::to_string).collect();
    match textos.split_last() {
        None => String::new(),
        Some((ultima, [])) => ultima.clone(),
        Some((ultima, resto)) => format!("{} y {ultima}", resto.join(", ")),
    }
}

/// Lo que dice el comprobador de juguete del guion ya resuelto. Solo da el primer error: el
/// Escribano para ahí.
pub fn veredicto_del_comprobador(resuelto: &Resuelto) -> Veredicto {
    match &resuelto.error {
        None => Veredicto::Compila,
        Some(e) => Veredicto::NoCompila(vec![ErrorCompilador {
            codigo: e.codigo.clone(),
            linea: e.linea,
            relacionadas: e.relacionadas.clone(),
        }]),
    }
}

/// Comprueba el guion entero: forma, que el motor lo puede resolver y la triple coherencia con lo
/// que dijo `rustc`. Devuelve el guion resuelto o la lista de problemas.
pub fn verificar(guion: &Guion, rustc: &Veredicto) -> Result<Resuelto, Vec<String>> {
    let mut problemas = validar(guion);
    let resuelto = match resolver(guion) {
        Ok(r) => r,
        Err(e) => {
            problemas.push(format!("el motor no puede resolver el guion: {e}"));
            return Err(problemas);
        }
    };
    let juguete = veredicto_del_comprobador(&resuelto);

    // 1. Lo declarado (código y línea; el autor no escribe las relacionadas).
    let declarado = match &guion.resultado {
        ResultadoDeclarado::Compila { .. } => Veredicto::Compila,
        ResultadoDeclarado::NoCompila { errores } => Veredicto::NoCompila(
            errores
                .iter()
                .map(|e| ErrorCompilador {
                    codigo: e.codigo.clone(),
                    linea: e.linea,
                    relacionadas: Vec::new(),
                })
                .collect(),
        ),
    };
    let sin_relacionadas = |v: &Veredicto| match v {
        Veredicto::Compila => Veredicto::Compila,
        Veredicto::NoCompila(errores) => Veredicto::NoCompila(
            errores
                .iter()
                .map(|e| ErrorCompilador {
                    relacionadas: Vec::new(),
                    ..e.clone()
                })
                .collect(),
        ),
    };
    let tres = format!(
        "el guion dice «{}», el comprobador de juguete dice «{}» y rustc dice «{}»",
        resumen(&declarado),
        juguete.describir(),
        rustc.describir()
    );
    if sin_relacionadas(&juguete) != declarado {
        problemas.push(format!(
            "triple coherencia: el guion y el comprobador de juguete no coinciden: {tres}"
        ));
    }
    if sin_relacionadas(rustc) != declarado {
        problemas.push(format!(
            "triple coherencia: el guion y rustc no coinciden: {tres}"
        ));
    }
    // 2. Comprobador y rustc, **con** las líneas relacionadas: son las que ilumina la lámina, y una
    //    línea que rustc no menciona sería un motivo inventado.
    if juguete != *rustc {
        problemas.push(format!(
            "triple coherencia: el comprobador de juguete y rustc no coinciden: {tres}"
        ));
    }

    // 3. Lo que imprime la terminal de la lámina es la salida declarada (garantía 2).
    if let ResultadoDeclarado::Compila {
        salida: Some(salida),
    } = &guion.resultado
    {
        let impreso: String = guion
            .pasos
            .iter()
            .flat_map(|p| &p.ops)
            .filter_map(|op| match op {
                Op::Imprimir { texto } => Some(format!("{texto}\n")),
                _ => None,
            })
            .collect();
        if impreso != *salida {
            problemas.push(format!(
                "las operaciones `imprimir` dan {impreso:?}, pero la salida declarada es {salida:?}"
            ));
        }
    }

    if problemas.is_empty() {
        Ok(resuelto)
    } else {
        Err(problemas)
    }
}

/// Como [`Veredicto::describir`], sin las relacionadas (el autor no las declara).
fn resumen(v: &Veredicto) -> String {
    match v {
        Veredicto::Compila => "compila".into(),
        Veredicto::NoCompila(errores) => errores
            .iter()
            .map(|e| format!("{} en la línea {}", e.codigo, e.linea))
            .collect::<Vec<_>>()
            .join("; "),
    }
}
