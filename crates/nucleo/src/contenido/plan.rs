//! El plan del Jefe (plan maestro 4.5.3 y 6.6.7): la mini-lección con la que empieza cada distrito.
//!
//! Se escribe en Markdown con directivas (`plan.md`) y aquí llega ya en piezas: la interfaz pinta cada
//! [`BloquePlan`] con su componente y nunca tiene que entender el Markdown de bloques. Los textos llevan
//! solo el de siempre: `**negrita**`, `` `código` `` y `[[término]]`.
//!
//! **Rust que se ve aquí:** `PlanDelJefe::bloques` devuelve `impl Iterator`: recorre los bloques de
//! todas las páginas como si fueran una sola lista, sin crear ninguna (paradas 12 y 15).

use serde::Serialize;

use super::reto::{ErrorRustc, Personaje, RetoId};

/// La mini-lección de un distrito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PlanDelJefe {
    pub titulo: String,
    /// Lo que se tarda en leerlo.
    pub minutos: u8,
    /// Las secciones del Libro en las que se basa: `["4.1"]`.
    pub libro: Vec<String>,
    /// La etapa de `examples/` en la que se ve lo mismo en un programa entero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etapa: Option<String>,
    pub pantallas: Vec<PantallaPlan>,
    /// Las dos preguntas del final, que se hacen con las pantallas anteriores tapadas.
    pub sin_chuleta: Vec<RetoId>,
}
json::campos! { PlanDelJefe { titulo, minutos, libro, etapa, pantallas, sin_chuleta } }

/// Una de sus páginas: «Página 3 de 7».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PantallaPlan {
    pub titulo: String,
    pub bloques: Vec<BloquePlan>,
}
json::campos! { PantallaPlan { titulo, bloques } }

/// Una pieza de una página.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum BloquePlan {
    /// Párrafos y listas cortas.
    Texto { texto: String },
    /// Lo que se lee con «Lectura fácil» en vez de los `Texto` de su página. Sin ese ajuste no se enseña.
    Facil { texto: String },
    /// Un bocadillo con el retrato de quien habla.
    Dialogo { quien: Personaje, texto: String },
    /// Un programa, o un trozo. Lo que se dice de él está comprobado con `rustc`.
    Codigo {
        codigo: String,
        /// Lo que imprime, si se enseña.
        #[serde(skip_serializing_if = "Option::is_none")]
        salida: Option<String>,
        /// Por qué no compila, si no compila: el código del error y su línea.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "ts", tsify(optional))]
        errores: Vec<ErrorRustc>,
        /// Compila, pero entra en pánico.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        #[cfg_attr(feature = "ts", tsify(optional))]
        panico: bool,
        /// Se prueba con `cargo test`, y `salida` es lo que dice.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        #[cfg_attr(feature = "ts", tsify(optional))]
        ensayo: bool,
    },
    /// Una lámina con su manivela. O un minijuego, si `guion` es el suyo: `M1-carga-del-furgon`.
    Lamina {
        guion: String,
        /// Por qué paso se abre. Sin él, por el primero.
        #[serde(skip_serializing_if = "Option::is_none")]
        paso: Option<u16>,
    },
    /// Una micro-pregunta: no da botín, y aunque no encaje se puede seguir.
    Pregunta { reto: RetoId },
    /// «La regla en una frase».
    Regla { texto: String },
    /// «Lo que vigilará el Escribano esta noche».
    Escribano { texto: String },
    /// Lo que se ha dejado fuera para que se entienda.
    Simplificado { texto: String },
    /// Una nota que se copia en el Cuaderno.
    Cuaderno { texto: String },
    /// Lo que se ve al «Mirar de cerca» una de las 6 pistas del giro.
    Detalle { pista: u8, texto: String },
    /// «Leer más en el Libro».
    Libro { seccion: String },
    /// Ferro señala un elemento de la pantalla.
    Ferro { objetivo: String },
}
json::variantes! {
    BloquePlan {
        Texto { texto }, Facil { texto }, Dialogo { quien, texto },
        Codigo { codigo, salida; errores, panico, ensayo }, Lamina { guion, paso }, Pregunta { reto },
        Regla { texto }, Escribano { texto },
        Simplificado { texto }, Cuaderno { texto }, Detalle { pista, texto }, Libro { seccion },
        Ferro { objetivo },
    }
}

impl PlanDelJefe {
    fn bloques(&self) -> impl Iterator<Item = &BloquePlan> {
        self.pantallas.iter().flat_map(|p| &p.bloques)
    }

    /// Los retos que pregunta, los del final también.
    pub fn preguntas(&self) -> impl Iterator<Item = &RetoId> {
        let sueltas = self.bloques().filter_map(|b| match b {
            BloquePlan::Pregunta { reto } => Some(reto),
            _ => None,
        });
        sueltas.chain(&self.sin_chuleta)
    }

    /// Las pistas del giro que se pueden «Mirar de cerca» en él.
    pub fn pistas(&self) -> impl Iterator<Item = u8> {
        self.bloques().filter_map(|b| match b {
            BloquePlan::Detalle { pista, .. } => Some(*pista),
            _ => None,
        })
    }
}
