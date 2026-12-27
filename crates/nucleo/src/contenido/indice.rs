//! Lo que hay en `indice.json` y la forma de los archivos de cada distrito.
//!
//! El [`Indice`] dice qué paradas, cajas y conceptos hay, y en qué archivos están los retos, sin
//! llevar ninguno: con él se pinta el plano sin descargar el juego entero. Los retos llegan
//! después, en un [`ArchivoDistrito`].
//!
//! **Rust que se ve aquí:** los identificadores son *tuple structs*. [`CajaId`] y [`ConceptoId`]
//! llevan los dos un `String`, pero no compila poner uno donde se pide el otro (parada 7).
//! [`Parada`] escribe a mano los *traits* de leer y guardar porque los del `derive` le darían otra
//! forma (parada 12).

use crate::mapa::Mapa;

use json::{Error, Leer, Valor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::escena::Escena;
use super::escribano::FichaError;
use super::plan::PlanDelJefe;
use super::reto::{Nivel, Reto, RetoId};

/// La versión de la forma de los JSON del contenido. Sube cuando cambian los tipos de este módulo
/// de manera que un núcleo viejo no los entendería: el *service worker* puede tener guardado uno.
pub const VERSION_CONTENIDO: u32 = 1;

/// `indice.json`: lo que hace falta para pintar el plano y saber qué descargar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Indice {
    pub version: u32,
    pub distritos: Vec<Distrito>,
    /// Todas las cajas, en el orden en que se juegan.
    pub cajas: Vec<Caja>,
    pub conceptos: Vec<Concepto>,
    pub libro: Vec<SeccionLibro>,
    /// Los retos con un comportamiento que sorprende: uno entra en cada golpe del día.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rarezas: Vec<RetoId>,
    /// Dónde están las insignias y los cosméticos: `"coleccion.3f9a1c.json"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coleccion: Option<String>,
    #[serde(skip_serializing_if = "Renombres::vacio")]
    pub renombres: Renombres,
}
json::campos! {
    Indice {
        version, distritos, cajas, coleccion; conceptos, libro, rarezas, renombres
    }
}

/// Los identificadores que han cambiado, para que una partida vieja siga encontrando lo suyo. Cada
/// uno va del nombre antiguo al nuevo.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Renombres {
    pub cajas: Mapa<CajaId, CajaId>,
    pub retos: Mapa<RetoId, RetoId>,
    pub conceptos: Mapa<ConceptoId, ConceptoId>,
}
json::campos! { Renombres por_defecto { cajas, retos, conceptos } }

impl Renombres {
    /// ¿No ha cambiado de nombre nada? Entonces no se escribe en el índice.
    pub fn vacio(&self) -> bool {
        *self == Renombres::default()
    }
}

/// Un distrito: una parada de la Línea 1 o el Banco Central.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Distrito {
    /// `"05-el-puerto"`.
    pub id: String,
    pub parada: Parada,
    pub nombre: String,
    /// ¿Está en esta versión del juego? Si no, su parada sale «Sin servicio todavía» y no trae ni
    /// cajas ni archivos (canon K109).
    pub publicado: bool,
    /// Lo que está grabado en el pestillo que retira. Ni el prólogo ni el Banco Central tienen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pestillo: Option<String>,
    /// La insignia de terminarlo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insignia: Option<String>,
    /// Las paradas que hay que terminar antes (canon c.4). Vacía en el prólogo.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tras: Vec<Parada>,
    /// Dónde están sus retos.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub archivos: Vec<ArchivoIndice>,
}
json::campos! { Distrito { id, parada, nombre, publicado, pestillo, insignia; tras, archivos } }

/// Uno de los archivos de retos de un distrito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchivoIndice {
    /// Desde la carpeta del índice: `"distritos/05-el-puerto.3f9a1c.json"`.
    pub ruta: String,
    /// Qué trae, si el distrito se reparte en varios: una sala (`"p06a"`) o [`LA_BLINDADA`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sala: Option<String>,
}
json::campos! { ArchivoIndice { ruta, sala } }

/// El archivo con los retos de la caja blindada. Va aparte porque es opcional: solo se descarga si se
/// abre, y así el del distrito cabe en lo suyo.
pub const LA_BLINDADA: &str = "blindada";

/// Una parada de la Línea 1 o el Banco Central.
///
/// En JSON y en TypeScript es un número o el texto `"banco"`. El Banco no es la parada 16: ese
/// número queda para la temporada 2 (canon c.5, K92).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "ts",
    derive(tsify::Tsify),
    tsify(type = "number | \"banco\"")
)]
pub enum Parada {
    Numero(u8),
    Banco,
}

const BANCO: &str = "banco";

// `Serialize` y `Leer` van a mano porque `derive` escribiría `{"Numero": 5}`.
impl Serialize for Parada {
    fn serialize<S: Serializer>(&self, serializador: S) -> Result<S::Ok, S::Error> {
        match self {
            Parada::Numero(numero) => serializador.serialize_u8(*numero),
            Parada::Banco => serializador.serialize_str(BANCO),
        }
    }
}

impl Leer for Parada {
    fn leer(valor: &Valor) -> Result<Parada, Error> {
        match valor {
            Valor::Texto(texto) if texto == BANCO => Ok(Parada::Banco),
            // Un número, o un texto con el número: así va cuando la parada es la clave de un mapa.
            _ => u8::leer(valor).map(Parada::Numero),
        }
    }
}

/// Para los TOML del contenido, que lee `cargo xtask`. La web no lo usa y no llega al WASM.
impl<'de> Deserialize<'de> for Parada {
    fn deserialize<D: Deserializer<'de>>(lector: D) -> Result<Parada, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Escrita {
            Numero(u8),
            Texto(String),
        }
        match Escrita::deserialize(lector) {
            Ok(Escrita::Numero(numero)) => Ok(Parada::Numero(numero)),
            Ok(Escrita::Texto(texto)) if texto == BANCO => Ok(Parada::Banco),
            _ => Err(serde::de::Error::custom(format_args!(
                "la parada es un número de 0 a 255 o \"{BANCO}\""
            ))),
        }
    }
}

/// El identificador de una caja: `"00-estacion-del-norte/taquilla"` o `"J00"` (plan 6.6.2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct CajaId(pub String);
json::envoltura!(CajaId);

/// Qué caja es: decide su cerradura, su apertura y si hace falta para seguir (canon d.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum ClaseCaja {
    /// La taquilla de la estación: el juego clásico, sin retos de Rust.
    Taquilla,
    Hucha,
    CajaFuerte,
    /// Opcional: no hace falta abrirla para seguir y no cuenta en «Caja 2 de 4».
    CajaBlindada,
    /// La que cierra la primera sala del Archivo Municipal (`J06`). Se juega como la del distrito,
    /// pero no lo termina: no retira el pestillo.
    Sala,
    /// La caja del distrito. Los pasos de su montaje son sus ruedas, con una sola variante.
    Distrito,
}
json::nombres! { ClaseCaja { Taquilla, Hucha, CajaFuerte, CajaBlindada, Sala, Distrito } }

impl ClaseCaja {
    /// ¿Hay que abrirla para llegar a la siguiente?
    pub fn es_obligatoria(self) -> bool {
        self != ClaseCaja::CajaBlindada
    }
}

/// Una ranura de una caja: los retos que pueden salir en esa rueda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ranura {
    /// La llave que se practica: es la principal de todas sus variantes.
    pub concepto: ConceptoId,
    pub nivel: Nivel,
    pub variantes: Vec<RetoId>,
}
json::campos! { Ranura { concepto, nivel, variantes } }

/// Una caja tal como la describe el contenido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Caja {
    pub id: CajaId,
    pub parada: Parada,
    /// La sala, en el Archivo Municipal: `"p06a"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sala: Option<String>,
    pub nombre: String,
    pub clase: ClaseCaja,
    /// Vacía en la taquilla; en las demás, una por rueda.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ranuras: Vec<Ranura>,
    /// Cuántas ruedas de repaso de otras paradas se intercalan, de 0 a 2. Se suman a las suyas, así
    /// que apagar el ajuste «Mezclar ruedas de paradas anteriores» no quita nada de lo que se enseña.
    #[serde(skip_serializing_if = "es_cero")]
    pub intercaladas: u8,
    /// En las cajas de sala y del distrito: el reto con el programa que se monta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub montaje: Option<RetoId>,
    /// En las cajas de sala y del distrito, desde `J03`: el reto de escribirlo entero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reto: Option<RetoId>,
}
json::campos! { Caja { id, parada, sala, nombre, clase, montaje, reto; ranuras, intercaladas } }

impl Caja {
    /// En cuál de los archivos de su distrito están sus retos.
    pub fn archivo(&self) -> Option<&str> {
        match self.clase {
            ClaseCaja::CajaBlindada => Some(LA_BLINDADA),
            _ => self.sala.as_deref(),
        }
    }
}

fn es_cero(numero: &u8) -> bool {
    *numero == 0
}

/// El identificador de un concepto, una «llave»: `"C05.4"`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct ConceptoId(pub String);
json::envoltura!(ConceptoId);

/// Un concepto del temario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Concepto {
    pub id: ConceptoId,
    pub nombre: String,
    /// Lo que pone en la placa de la llave.
    pub llave: String,
    /// La parada en la que se aprende.
    pub parada: Parada,
    /// La sección del Libro: `"4.1"`.
    pub libro: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prerrequisitos: Vec<ConceptoId>,
    /// El guion de la lámina que mejor lo explica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guion: Option<String>,
}
json::campos! { Concepto { id, nombre, llave, parada, libro, guion; prerrequisitos } }

/// Una sección de «El lenguaje de programación Rust», el Libro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeccionLibro {
    /// `"4.1"`.
    pub id: String,
    pub titulo: String,
    /// La dirección en español.
    pub es: String,
    /// La dirección en inglés.
    pub en: String,
}
json::campos! { SeccionLibro { id, titulo, es, en } }

/// Una idea equivocada que un reto puede descubrir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Malentendido {
    /// `"mover-copia"`.
    pub id: String,
    pub concepto: ConceptoId,
    /// La frase del Cuaderno, en segunda persona.
    pub cuaderno: String,
    /// Dos retos parecidos con resultados distintos, para compararlos.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contraste: Vec<RetoId>,
}
json::campos! { Malentendido { id, concepto, cuaderno; contraste } }

/// Uno de los archivos de `distritos/`: los retos de un distrito, de una de sus salas o de su caja blindada.
///
/// `L` es lo de las láminas: los guiones y los minijuegos. Va como parámetro porque viven en otro
/// *crate*, `memoria`: `xtask` los escribe, `laminas-web` los lee y el núcleo solo los deja pasar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchivoDistrito<L> {
    pub version: u32,
    /// El `id` del distrito.
    pub distrito: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sala: Option<String>,
    pub retos: Vec<Reto>,
    /// Los malentendidos que citan esos retos.
    pub malentendidos: Vec<Malentendido>,
    /// Las fichas de los errores que salen en esos retos.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub escribano: Vec<FichaError>,
    /// La mini-lección del distrito. En el Archivo Municipal va con la primera sala.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanDelJefe>,
    /// Las escenas que pasan en él, por orden de su `id`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub escenas: Vec<Escena>,
    pub laminas: L,
}
json::campos! {
    ArchivoDistrito<L> {
        version, distrito, sala, retos, malentendidos, plan, laminas; escribano, escenas
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_parada_es_un_numero_o_banco() {
        let paradas = [Parada::Numero(5), Parada::Banco];
        assert_eq!(serde_json::to_string(&paradas).unwrap(), r#"[5,"banco"]"#);
        assert_eq!(
            json::leer::<[Parada; 2]>(r#"[5,"banco"]"#).unwrap(),
            paradas
        );
        for mala in ["256", "-1", "\"muelles\"", "null"] {
            assert!(json::leer::<Parada>(mala).is_err(), "{mala}");
        }
    }

    #[test]
    fn la_parada_sirve_de_clave_en_la_partida_guardada() {
        let mapa = Mapa::from([(Parada::Numero(0), 'a'), (Parada::Banco, 'b')]);
        let json = serde_json::to_string(&mapa).unwrap();
        assert_eq!(json, r#"{"0":"a","banco":"b"}"#);
        assert_eq!(json::leer::<Mapa<Parada, char>>(&json).unwrap(), mapa);
    }
}
