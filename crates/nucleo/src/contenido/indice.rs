//! Lo que hay en `indice.json` y la forma de los archivos de cada distrito.

use std::fmt;

use serde::de::{Deserializer, Error, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use super::reto::{Nivel, Reto, RetoId};

/// La versión de la forma de los JSON del contenido. Sube cuando cambian los tipos de este módulo
/// de manera que un núcleo viejo no los entendería: el *service worker* puede tener guardado uno.
pub const VERSION_CONTENIDO: u32 = 1;

/// `indice.json`: lo que hace falta para pintar el plano y saber qué descargar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Indice {
    pub version: u32,
    pub distritos: Vec<Distrito>,
    /// Todas las cajas, en el orden en que se juegan.
    pub cajas: Vec<Caja>,
    #[serde(default)]
    pub conceptos: Vec<Concepto>,
    #[serde(default)]
    pub libro: Vec<SeccionLibro>,
}

/// Un distrito: una parada de la Línea 1 o el Banco Central.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Distrito {
    /// `"05-el-puerto"`.
    pub id: String,
    pub parada: Parada,
    pub nombre: String,
    /// ¿Está en esta versión del juego? Si no, su parada sale «Sin servicio todavía» y no trae ni
    /// cajas ni archivos (canon K109).
    pub publicado: bool,
    /// Lo que está grabado en el pestillo que retira. Ni el prólogo ni el Banco Central tienen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pestillo: Option<String>,
    /// La insignia de terminarlo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insignia: Option<String>,
    /// Las paradas que hay que terminar antes (canon c.4). Vacía en el prólogo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tras: Vec<Parada>,
    /// Dónde están sus retos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archivos: Vec<ArchivoIndice>,
}

/// Uno de los archivos de retos de un distrito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivoIndice {
    /// Desde la carpeta del índice: `"distritos/05-el-puerto.3f9a1c.json"`.
    pub ruta: String,
    /// La sala, si el distrito se reparte en varios: `"p06a"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sala: Option<String>,
}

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

// `Serialize` y `Deserialize` van a mano porque `derive` escribiría `{"Numero": 5}`.
impl Serialize for Parada {
    fn serialize<S: Serializer>(&self, serializador: S) -> Result<S::Ok, S::Error> {
        match self {
            Parada::Numero(numero) => serializador.serialize_u8(*numero),
            Parada::Banco => serializador.serialize_str(BANCO),
        }
    }
}

impl<'de> Deserialize<'de> for Parada {
    fn deserialize<D: Deserializer<'de>>(deserializador: D) -> Result<Parada, D::Error> {
        /// Lo que hay que hacer con cada cosa que puede venir. Un número llega con signo o sin él
        /// según quién lea (`serde_json` o el puente con JavaScript), y como texto cuando la parada
        /// es la clave de un mapa, porque en JSON las claves siempre son textos.
        struct Lector;

        impl Visitor<'_> for Lector {
            type Value = Parada;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "el número de una parada o \"{BANCO}\"")
            }

            fn visit_u64<E: Error>(self, numero: u64) -> Result<Parada, E> {
                u8::try_from(numero)
                    .map(Parada::Numero)
                    .map_err(|_| E::custom(format_args!("no existe la parada {numero}")))
            }

            fn visit_i64<E: Error>(self, numero: i64) -> Result<Parada, E> {
                u8::try_from(numero)
                    .map(Parada::Numero)
                    .map_err(|_| E::custom(format_args!("no existe la parada {numero}")))
            }

            fn visit_str<E: Error>(self, texto: &str) -> Result<Parada, E> {
                match texto {
                    BANCO => Ok(Parada::Banco),
                    _ => texto
                        .parse()
                        .map(Parada::Numero)
                        .map_err(|_| E::custom(format_args!("no existe la parada «{texto}»"))),
                }
            }
        }

        deserializador.deserialize_any(Lector)
    }
}

/// El identificador de una caja: `"00-estacion-del-norte/taquilla"` o `"J00"` (plan 6.6.2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct CajaId(pub String);

/// Qué caja es: decide su cerradura, su apertura y si hace falta para seguir (canon d.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

impl ClaseCaja {
    /// ¿Hay que abrirla para llegar a la siguiente?
    pub fn es_obligatoria(self) -> bool {
        self != ClaseCaja::CajaBlindada
    }
}

/// Una ranura de una caja: los retos que pueden salir en esa rueda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ranura {
    /// La llave que se practica: es la principal de todas sus variantes.
    pub concepto: ConceptoId,
    pub nivel: Nivel,
    pub variantes: Vec<RetoId>,
}

/// Una caja tal como la describe el contenido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caja {
    pub id: CajaId,
    pub parada: Parada,
    /// La sala, en el Archivo Municipal: `"p06a"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sala: Option<String>,
    pub nombre: String,
    pub clase: ClaseCaja,
    /// Vacía en la taquilla; en las demás, una por rueda.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ranuras: Vec<Ranura>,
    /// Cuántas ruedas de repaso de otras paradas se intercalan (de 0 a 2). Las elegirá NR08.
    #[serde(default, skip_serializing_if = "es_cero")]
    pub intercaladas: u8,
    /// En las cajas de sala y del distrito: el reto con el programa que se monta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub montaje: Option<RetoId>,
    /// En las cajas de sala y del distrito, desde `J03`: el reto de escribirlo entero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reto: Option<RetoId>,
}

fn es_cero(numero: &u8) -> bool {
    *numero == 0
}

/// El identificador de un concepto, una «llave»: `"C05.4"`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct ConceptoId(pub String);

/// Un concepto del temario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Concepto {
    pub id: ConceptoId,
    pub nombre: String,
    /// Lo que pone en la placa de la llave.
    pub llave: String,
    /// La parada en la que se aprende.
    pub parada: Parada,
    /// La sección del Libro: `"4.1"`.
    pub libro: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prerrequisitos: Vec<ConceptoId>,
    /// El guion de la lámina que mejor lo explica.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guion: Option<String>,
}

/// Una sección de «El lenguaje de programación Rust», el Libro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeccionLibro {
    /// `"4.1"`.
    pub id: String,
    pub titulo: String,
    /// La dirección en español.
    pub es: String,
    /// La dirección en inglés.
    pub en: String,
}

/// Una idea equivocada que un reto puede descubrir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Malentendido {
    /// `"mover-copia"`.
    pub id: String,
    pub concepto: ConceptoId,
    /// La frase del Cuaderno, en segunda persona.
    pub cuaderno: String,
    /// Dos retos parecidos con resultados distintos, para compararlos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contraste: Vec<RetoId>,
}

/// Uno de los archivos de `distritos/`: los retos de un distrito, o de una de sus salas.
///
/// `G` es el tipo de los guiones de las láminas. Va como parámetro porque viven en otro *crate*,
/// `memoria`: `xtask` los escribe, `nucleo-web` los lee y el núcleo solo los deja pasar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivoDistrito<G> {
    pub version: u32,
    /// El `id` del distrito.
    pub distrito: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sala: Option<String>,
    pub retos: Vec<Reto>,
    /// Los malentendidos que citan esos retos.
    pub malentendidos: Vec<Malentendido>,
    pub guiones: Vec<G>,
}

#[cfg(test)]
mod pruebas {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn la_parada_es_un_numero_o_banco() {
        let paradas = [Parada::Numero(5), Parada::Banco];
        assert_eq!(serde_json::to_string(&paradas).unwrap(), r#"[5,"banco"]"#);
        assert_eq!(
            serde_json::from_str::<[Parada; 2]>(r#"[5,"banco"]"#).unwrap(),
            paradas
        );
        for mala in ["256", "-1", "\"muelles\"", "null"] {
            assert!(serde_json::from_str::<Parada>(mala).is_err(), "{mala}");
        }
    }

    #[test]
    fn la_parada_sirve_de_clave_en_la_partida_guardada() {
        let mapa = BTreeMap::from([(Parada::Numero(0), 'a'), (Parada::Banco, 'b')]);
        let json = serde_json::to_string(&mapa).unwrap();
        assert_eq!(json, r#"{"0":"a","banco":"b"}"#);
        assert_eq!(
            serde_json::from_str::<BTreeMap<Parada, char>>(&json).unwrap(),
            mapa
        );
    }
}
