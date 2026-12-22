//! La parte de `xtask` que se puede probar: el contenido (`cargo xtask contenido` y
//! `cargo xtask esquema`), los tokens del tema (`cargo xtask tokens`) y lo que pesa cada archivo
//! ([`peso`]). Las órdenes de compilar el WASM viven solo en `main.rs`.

pub mod contenido;
pub mod peso;
pub mod tokens;
