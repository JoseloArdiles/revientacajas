//! Las imágenes renderizadas: `cargo xtask arte` (plan 5.10.9).
//!
//! El camino de una imagen es receta → maestros → web:
//!
//! 1. `arte/recetas/<receta>.toml` dice qué se renderiza ([`receta`]). Blender ([`blender`]) lo deja en
//!    `arte/.maestros/<receta>/`, que no se versiona.
//! 2. `arte/scripts/convertir.py` pasa los maestros a AVIF y WebP en `app/static/arte/<receta>/`, con un
//!    `manifiesto.json` que lee la interfaz.
//!
//! Un render no se repite al byte: cada vuelta cambia todas las imágenes aunque se vean iguales. Por eso
//! cada paso guarda, junto a los maestros, la huella de todo lo que ha usado, y no se repite si nada ha
//! cambiado ([`pendiente`]). [`comprobar`] mira lo que ya está en la web, sin Blender ni Python: vale en
//! la CI.

pub mod blender;
pub mod comprobar;
pub mod imagen;
pub mod pendiente;
pub mod receta;

/// Dónde están las recetas, desde la raíz del repositorio.
pub const RECETAS: &str = "arte/recetas";
/// Dónde está lo que se publica: una carpeta por receta.
pub const WEB: &str = "app/static/arte";
/// Los guiones de Python.
pub const GUIONES: &str = "arte/scripts";
