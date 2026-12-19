//! # El taller
//!
//! Compila el código Rust del jugador con **su propio `rustc`** hacia `wasm32-wasip1` y lo ejecuta
//! dentro de wasmtime, sin acceso a archivos, red ni variables de entorno (plan maestro 6.10).
//!
//! El recorrido de `probar`:
//!
//! 1. **Prefiltro** ([`prefiltro`]): rechaza lo que podría leer archivos al compilar
//!    (`include_str!`, `env!`...), `unsafe`, atributos fuera de la lista blanca, etc.
//! 2. **Compilación** ([`compilar`]): una carpeta temporal con el código del jugador y, detrás,
//!    el arnés de pruebas ([`arnes`]). `rustc` va dentro de un Job Object de Windows con límites de
//!    memoria, procesos y tiempo.
//! 3. **Ejecución** ([`ejecutar`]): una instancia nueva de wasmtime por prueba, con tiempo,
//!    memoria y salida limitados. Así un pánico en la prueba 3 no oculta la 4.

pub mod arnes;
pub mod compilar;
pub mod ejecutar;
pub mod estado;
pub mod informe;
pub mod prefiltro;

pub use ejecutar::{Ejecucion, FinPrograma};
pub use estado::{EstadoTaller, Rustc, buscar_rustc};
pub use informe::{Diagnostico, InformeTaller, Prueba, ResultadoPrueba};

use std::time::Instant;

/// Compila `codigo` con el arnés de `pruebas` y ejecuta cada prueba en su propia instancia.
pub fn probar(rustc: &Rustc, codigo: &str, pruebas: &[Prueba]) -> InformeTaller {
    let inicio = Instant::now();
    if let Err(rechazo) = prefiltro::revisar(codigo) {
        return InformeTaller::rechazado(rechazo);
    }
    let fuente = arnes::montar(codigo, pruebas);
    let compilado = match compilar::compilar(rustc, &fuente.codigo) {
        Ok(compilado) => compilado,
        Err(error) => return InformeTaller::error(error),
    };
    if !compilado.compila {
        let mut informe = InformeTaller::no_compila(compilado.diagnosticos, compilado.ms);
        informe.ms_total = inicio.elapsed().as_millis() as u64;
        return informe;
    }
    let resultados: Vec<ResultadoPrueba> = match ejecutar::Ejecutor::nuevo() {
        Ok(ejecutor) => match ejecutor.cargar(&compilado.wasm) {
            Ok(modulo) => pruebas
                .iter()
                .enumerate()
                .map(|(n, _)| ejecutor.ejecutar_prueba(&modulo, n, &fuente.ficha))
                .collect(),
            Err(error) => return InformeTaller::error(error),
        },
        Err(error) => return InformeTaller::error(error),
    };
    InformeTaller {
        compila: true,
        rechazo: None,
        error: None,
        diagnosticos: compilado.diagnosticos,
        pruebas: pruebas
            .iter()
            .zip(resultados)
            .map(|(prueba, resultado)| (prueba.nombre.clone(), resultado))
            .collect(),
        ms_compilacion: compilado.ms,
        ms_total: inicio.elapsed().as_millis() as u64,
    }
}
