//! La parte de `xtask` que se puede probar: el contenido (`cargo xtask contenido` y
//! `cargo xtask esquema`) y los tokens del tema (`cargo xtask tokens`). Las órdenes de compilar el
//! WASM viven solo en `main.rs`.

pub mod contenido;
pub mod tokens;
