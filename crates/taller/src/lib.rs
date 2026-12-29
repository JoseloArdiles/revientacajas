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
//!
//! Además (*spike* S10):
//!
//! - [`propias`]: el arnés propio para las pruebas `#[test]` que escribe el jugador, sin libtest.
//! - [`ejecutar::Capacidades`]: la carpeta de solo lectura y las variables de la fase 5.
//! - [`cerradura`]: «tu cerradura» como módulo WASM al que el juego habla por tuberías (fase 6).
//! - [`azar`]: la copia de una etapa con `rand` que compila sin Cargo.
//! - [`compilar::compilar_archivos`]: varios archivos, y biblioteca más binario.
//!
//! Y lo que se juega con todo eso:
//!
//! - [`retos`]: los retos de escribir código, con sus pruebas ocultas y sus chapuzas ([`contenido`]).
//! - [`correr`]: ejecutar un programa línea a línea y probar una respuesta que el juego no conocía.
//! - [`etapas`]: las 14 etapas de `examples/` y sus encargos.
//! - [`proyecto`]: medir el proyecto final para su rúbrica.
//! - [`turnos`]: una sola compilación a la vez, y poder pararla.
//! - [`escribano`]: los mensajes de `rustc`, traducidos parte por parte.

pub mod arnes;
pub mod azar;
pub mod cerradura;
pub mod compilar;
pub mod contenido;
pub mod correr;
pub mod ejecutar;
mod entrada;
pub mod escribano;
pub mod estado;
pub mod etapas;
pub mod firmas;
pub mod informe;
pub mod mezcla;
pub mod prefiltro;
mod proceso;
pub mod propias;
pub mod proyecto;
pub mod retos;
pub mod turnos;

pub use compilar::{Archivo, Fallo, Opciones};
pub use contenido::ContenidoTaller;
pub use ejecutar::{Capacidades, Ejecucion, FinPrograma};
pub use escribano::Escribano;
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
        Err(fallo) => return InformeTaller::error(fallo.to_string()),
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
