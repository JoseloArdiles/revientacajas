//! La parte de `xtask` que se puede probar: el contenido (`cargo xtask contenido` y
//! `cargo xtask esquema`), los tokens del tema (`cargo xtask tokens`), la tabla de sonidos ([`sonidos`]), las
//! imágenes renderizadas ([`arte`]), los créditos y las licencias ([`creditos`]), los informes de los datos de
//! uso y del diario ([`datos`]), lo que pesa la web ([`presupuesto`]), la versión del juego ([`version`]) y el
//! código que se enseña al responder ([`como_esta_hecho`]). Las órdenes de compilar el WASM viven solo en
//! `main.rs`.
//!
//! Lo que comparten varias órdenes está en [`generado`] (leer un TOML y escribir lo que sale de
//! él), [`huella`] (saber si un archivo ha cambiado) y [`peso`].

pub mod arte;
pub mod como_esta_hecho;
pub mod contenido;
pub mod creditos;
pub mod datos;
pub mod generado;
pub mod huella;
pub mod peso;
pub mod presupuesto;
pub mod sonidos;
pub mod tokens;
pub mod version;
