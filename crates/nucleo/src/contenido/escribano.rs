//! Las fichas del Escribano (plan maestro 6.6.9 y 6.8.6): los errores de `rustc`, explicados.
//!
//! Hay dos partes. La **ficha** de un código de error ([`FichaError`]) dice qué significa y cómo se
//! suele arreglar, y vale para cualquier programa. Las **partes** ([`ParteFicha`]) son los trozos de un
//! mensaje concreto, cada uno con su traducción.
//!
//! En la web todo llega ya traducido en el JSON del distrito. En el escritorio, donde el código es de
//! quien juega, lo traduce el taller en el momento con las mismas reglas (`taller::escribano`).

// `Deserialize`: también se leen de las instantáneas y del archivo del taller, que no van a la web.
use serde::{Deserialize, Serialize};

/// Lo que se sabe de un código de error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct FichaError {
    /// `"E0382"`, el nombre de un *lint* o `"sintaxis"`.
    pub codigo: String,
    /// En llano y de tú: «Usas un valor después de haber entregado su llave».
    pub titulo: String,
    /// Lo que dice el Escribano, de usted: «Artículo E0382: se usa un valor que ya se entregó.»
    pub articulo: String,
    /// La sección del Libro: `"4.1"`.
    pub libro: String,
    /// La lámina que lo explica, si la hay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guion: Option<String>,
    /// De más a menos recomendable.
    pub arreglos: Vec<ArregloFicha>,
}
json::campos! { FichaError { codigo, titulo, articulo, libro, guion, arreglos } }

/// Una manera de arreglarlo y lo que cuesta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ArregloFicha {
    pub texto: String,
    pub coste: String,
}
json::campos! { ArregloFicha { texto, coste } }

/// Un trozo de un mensaje de `rustc`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ParteFicha {
    pub clase: ClaseParte,
    /// Tal como lo escribe `rustc`, en inglés.
    pub original: String,
    /// Sin ella, se enseña el original. Solo puede pasar con el código de quien juega.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traduccion: Option<String>,
    /// La línea del código en la que está la marca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linea: Option<u32>,
    /// El archivo de esa línea, si no es el del error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archivo: Option<String>,
    /// Dónde empieza en el texto del mensaje, para iluminarlo. Cuenta como JavaScript:
    /// `texto.slice(en, en + original.length)`. De un original de varias líneas, es la primera.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<u32>,
    /// De una ayuda, si conviene hacerle caso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valoracion: Option<Valoracion>,
}
json::campos! { ParteFicha { clase, original, traduccion, linea, archivo, en, valoracion } }

impl ParteFicha {
    /// Una parte sin traducir ni sitio.
    pub fn nueva(clase: ClaseParte, original: &str) -> ParteFicha {
        ParteFicha {
            clase,
            original: original.into(),
            traduccion: None,
            linea: None,
            archivo: None,
            en: None,
            valoracion: None,
        }
    }

    /// ¿Va al margen de una línea del código?
    pub fn es_etiqueta(&self) -> bool {
        matches!(self.clase, ClaseParte::Principal | ClaseParte::Etiqueta)
    }
}

/// Qué trozo es.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum ClaseParte {
    /// La primera línea: `error[E0382]: ...`.
    Mensaje,
    /// Lo que pone junto a la marca `^^^`.
    Principal,
    /// Lo que pone junto a una marca `---`.
    Etiqueta,
    /// `help:`.
    Ayuda,
    /// `note:`.
    Nota,
}
json::nombres! { ClaseParte { Mensaje, Principal, Etiqueta, Ayuda, Nota } }

/// `rustc` propone arreglos que compilan, pero no siempre son los que hacen falta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Valoracion {
    Util,
    AVeces,
    /// Compila, pero esconde el problema.
    Trampa,
}
json::nombres! { Valoracion { Util, AVeces, Trampa } }
