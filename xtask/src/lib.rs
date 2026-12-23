//! La parte de `xtask` que se puede probar: el contenido (`cargo xtask contenido` y
//! `cargo xtask esquema`), los tokens del tema (`cargo xtask tokens`), los informes de los datos de uso y
//! del diario ([`datos`]), lo que pesa la web ([`presupuesto`]), la versión del juego ([`version`]) y el código
//! que se enseña al responder ([`como_esta_hecho`]). Las órdenes de compilar el WASM viven solo en `main.rs`.

pub mod como_esta_hecho;
pub mod contenido;
pub mod datos;
pub mod peso;
pub mod presupuesto;
pub mod tokens;
pub mod version;
