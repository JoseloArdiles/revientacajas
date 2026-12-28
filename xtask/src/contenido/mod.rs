//! `cargo xtask contenido [--verificar]` y `cargo xtask esquema` (plan maestro 6.6 a 6.8).
//!
//! Dos velocidades (6.8.1):
//!
//! - **Rápida**, sin `rustc`: leer el TOML ([`leer`]), comprobar campos, longitudes, código, textos
//!   y referencias ([`validar`]), convertir cada reto en el tipo que lee el núcleo ([`compilar`]),
//!   corregirlo con él ([`correccion`]) y escribir el JSON que viaja a la web ([`json`]). Tarda menos
//!   de 2 s.
//! - **Completa**, con el `rustc` real ([`verificar`]): compila y ejecuta cada programa y contrasta
//!   lo que afirma cada reto con lo que pasa de verdad. Guarda lo que dijo `rustc` en
//!   `contenido/instantaneas/` con `insta` ([`instantaneas`]).
//!
//! Todos los mensajes dicen el archivo, el campo y qué arreglar, en español: son el primer
//! profesor de quien escribe retos (6.8.2).
//!
//! **Rust que se ve aquí:** [`Problemas::error`] acepta `impl Into<String>`, así que vale igual un
//! `&str` que un `String`; y [`Problema`] implementa `Display` para poder escribirse con `{}`
//! (parada 12).

pub mod autoria;
pub mod cache;
pub mod catalogos;
pub mod codigo;
pub mod coleccion;
pub mod compilar;
pub mod correccion;
pub mod cuaderno;
pub mod diferencias;
pub mod directivas;
pub mod distrito;
pub mod ejecucion;
pub mod ensayos;
pub mod escena;
pub mod escribano;
pub mod esquema;
pub mod facil;
pub mod ficha;
pub mod fuente;
pub mod glosario;
pub mod instantaneas;
pub mod json;
pub mod jugar;
pub mod laminas;
pub mod leer;
pub mod moldes;
pub mod nombres;
pub mod plan;
pub mod plantillas;
pub mod referencias;
pub mod salida;
pub mod taller;
pub mod textos;
pub mod validar;
pub mod verificar;
pub mod verificar_taller;

use std::fmt;

/// ¿Impide seguir o solo avisa?
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gravedad {
    Error,
    Aviso,
}

/// Un problema del contenido: dónde está y qué hay que arreglar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problema {
    pub gravedad: Gravedad,
    /// Ruta del archivo desde la raíz del repositorio, con barras `/`.
    pub archivo: String,
    /// El campo («`[verificacion].errores`»), la línea del TOML o el trabajo de verificación.
    pub donde: String,
    pub mensaje: String,
}

impl fmt::Display for Problema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let etiqueta = match self.gravedad {
            Gravedad::Error => "error",
            Gravedad::Aviso => "aviso",
        };
        if self.donde.is_empty() {
            write!(f, "{etiqueta}: {}: {}", self.archivo, self.mensaje)
        } else {
            write!(
                f,
                "{etiqueta}: {}: {}: {}",
                self.archivo, self.donde, self.mensaje
            )
        }
    }
}

/// La lista de problemas que se va llenando en cada fase.
#[derive(Debug, Default)]
pub struct Problemas {
    pub lista: Vec<Problema>,
}

impl Problemas {
    /// Algo que hay que arreglar para poder seguir.
    pub fn error(&mut self, archivo: &str, donde: impl Into<String>, mensaje: impl Into<String>) {
        self.apuntar(Gravedad::Error, archivo, donde.into(), mensaje.into());
    }

    /// Algo que conviene mirar, pero que no para nada.
    pub fn aviso(&mut self, archivo: &str, donde: impl Into<String>, mensaje: impl Into<String>) {
        self.apuntar(Gravedad::Aviso, archivo, donde.into(), mensaje.into());
    }

    /// Las variantes de una plantilla comparten archivo y casi siempre el fallo: se dice una vez.
    fn apuntar(&mut self, gravedad: Gravedad, archivo: &str, donde: String, mensaje: String) {
        let repetido = self
            .lista
            .iter()
            .any(|p| p.archivo == archivo && p.donde == donde && p.mensaje == mensaje);
        if !repetido {
            self.lista.push(Problema {
                gravedad,
                archivo: archivo.to_string(),
                donde,
                mensaje,
            });
        }
    }

    pub fn errores(&self) -> usize {
        self.lista
            .iter()
            .filter(|p| p.gravedad == Gravedad::Error)
            .count()
    }

    pub fn avisos(&self) -> usize {
        self.lista.len() - self.errores()
    }

    pub fn juntar(&mut self, otros: Problemas) {
        self.lista.extend(otros.lista);
    }

    /// Ordenados por archivo y con los errores antes que los avisos, para leerlos de un tirón.
    pub fn ordenados(&self) -> Vec<&Problema> {
        let mut lista: Vec<&Problema> = self.lista.iter().collect();
        lista.sort_by(|a, b| {
            (&a.archivo, a.gravedad, &a.donde).cmp(&(&b.archivo, b.gravedad, &b.donde))
        });
        lista
    }
}
