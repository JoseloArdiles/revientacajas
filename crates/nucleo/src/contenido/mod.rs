//! El contenido: las paradas, sus cajas y sus retos.
//!
//! Se escribe en TOML (`contenido/`) y `cargo xtask contenido` lo convierte en los JSON que lee el
//! núcleo. Son de dos clases, para que la web no descargue el juego entero al abrirse:
//!
//! - **`indice.json`** ([`Indice`]): las paradas, las cajas con sus ranuras, los conceptos y las
//!   secciones del Libro. Se descarga al arrancar. No lleva ningún reto, solo sus identificadores.
//! - **Un archivo por distrito** ([`ArchivoDistrito`]): sus retos, sus escenas y sus láminas. Se
//!   descarga al entrar en él. El Archivo Municipal lleva dos, uno por sala.
//!
//! [`Catalogo`] los reúne: se crea con el índice y va recibiendo distritos.
//!
//! Aquí están los tipos **compilados**. Los del TOML (`RetoFuente`...) viven en `xtask` y no llegan
//! a la web (plan maestro 6.6.9).
//!
//! **Rust que se ve aquí:** cada módulo vive en su archivo y es privado. Los `pub use` de abajo
//! deciden qué se ve desde fuera, sin que importe en cuál está (parada 9).

mod catalogo;
mod coleccion;
mod escena;
mod escribano;
mod indice;
mod plan;
mod reto;

pub use catalogo::Catalogo;
pub use coleccion::{CategoriaCosmetico, CategoriaLogro, Coleccionables, Condicion, Cosmetico};
pub use coleccion::{CosmeticoId, Logro, LogroId, Medida, Metal, Termino};
pub use escena::{BloqueEscena, CuandoEscena, Escena, Expresion, RespuestaEscena, Tono};
pub use escribano::{ArregloFicha, ClaseParte, FichaError, ParteFicha, Valoracion};
pub use indice::{
    ArchivoDistrito, ArchivoIndice, Distrito, Indice, LA_BLINDADA, Parada, VERSION_CONTENIDO,
};
pub use indice::{
    Caja, CajaId, ClaseCaja, Concepto, ConceptoId, Malentendido, Ranura, Renombres, SeccionLibro,
};
pub use plan::{BloquePlan, PantallaPlan, PlanDelJefe};
pub use reto::{ArchivoExtra, CodigoMarcado, Ensayo, Marca, Nivel, Personaje, Pista, Plataforma};
pub use reto::{
    Conocida, Cuerpo, Dictamen, Ejemplo, ErrorRustc, FilaTipos, FilaTraza, Hueco, Linea,
    ModoRespuesta,
};
pub use reto::{PreguntaFicha, Prueba, Reto, RetoId, Salida, TipoPregunta, TipoReto, Vocabulario};
