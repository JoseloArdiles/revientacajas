//! Los datos de uso y el diario de tus sesiones de prueba, por el lado de quien los lee (plan 6.11.6 y
//! 7.6.8).
//!
//! - [`informe`]: las cuentas de `datos_uso::metricas`, escritas en Markdown. Las mismas para los dos.
//! - [`base`]: las consultas a la base, siempre por días y sin el número de sesión.
//! - [`totales`]: lo que queda de los meses que ya han caducado.
//! - [`diario`]: el archivo de «Exportar diario de sesión».
//!
//! **Este código decide qué sale de la base** y con cuántos casos detrás: es de los archivos sensibles
//! (plan 6.11.4).

pub mod base;
pub mod diario;
pub mod informe;
pub mod totales;
