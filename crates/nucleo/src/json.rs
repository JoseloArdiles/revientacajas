//! Leer JSON ocupando poco sitio en el WASM (plan maestro 6.12.1).
//!
//! `serde_json::from_str::<T>` copia el lector entero de JSON dentro del código de cada tipo: con los
//! del contenido, eran cientos de KB. Aquí se lee en dos pasos. Primero el texto pasa a un
//! [`Value`], que es un solo tipo y se compila una vez; después cada tipo coge de ahí sus campos con
//! [`Lector`], que solo hace lo justo.

use serde::de::value::StrDeserializer;
use serde::de::{
    DeserializeOwned, DeserializeSeed, Deserializer, EnumAccess, Error as _, IntoDeserializer,
    MapAccess, SeqAccess, Unexpected, VariantAccess, Visitor,
};
use serde_json::{Error, Value};

/// Declara un `enum` que en JSON lleva su nombre en un campo: `{ "tipo": "NoLoSe", "reto": ... }`.
///
/// Escribirlo así es cosa de `#[serde(tag = "tipo")]`. Pero **leerlo** con esa etiqueta sale caro:
/// `serde` no sabe dónde vendrá el campo `tipo`, así que copia primero el objeto entero y lo lee dos
/// veces, con código aparte para cada tipo que haya dentro. Aquí se lee de una copia del `enum` sin
/// etiqueta (`Leido`) y es [`Lector`] quien mira `tipo`, que ya tiene el objeto delante.
///
/// `remote` hace que esa copia construya directamente el `enum` de verdad: si no tuvieran las mismas
/// variantes y los mismos campos, no compilaría. El nombre va dos veces porque el atributo lo quiere
/// entre comillas.
///
/// Consecuencia: estos tipos solo se leen con [`leer`], no con `serde_json::from_str`.
macro_rules! con_etiqueta {
    (
        $texto:literal
        $(#[$atributo:meta])*
        pub enum $nombre:ident { $($variantes:tt)* }
    ) => {
        $(#[$atributo])*
        #[derive(serde::Serialize)]
        #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
        #[serde(tag = "tipo")]
        pub enum $nombre { $($variantes)* }

        const _: () = {
            #[derive(serde::Deserialize)]
            #[serde(remote = $texto)]
            #[allow(dead_code)]
            enum Leido { $($variantes)* }

            impl<'de> serde::Deserialize<'de> for $nombre {
                fn deserialize<D>(lector: D) -> Result<Self, D::Error>
                where
                    D: serde::Deserializer<'de>,
                {
                    Leido::deserialize(lector)
                }
            }
        };
    };
}
pub(crate) use con_etiqueta;

/// Los campos que pueden decir la variante: los de los tipos de la frontera y los de los guiones.
const ETIQUETAS: [&str; 2] = ["tipo", "op"];

/// Lee un `T` de un texto en JSON.
pub fn leer<T: DeserializeOwned>(json: &str) -> Result<T, Error> {
    let valor: Value = serde_json::from_str(json)?;
    T::deserialize(Lector(&valor))
}

/// Un trozo de JSON ya leído, listo para convertirse en un tipo de Rust.
///
/// Se diferencia del que trae `serde_json` en que un `struct` solo se lee de un objeto: aquel admite
/// también una lista, y ese camino que nadie usa ocupaba lo mismo que el bueno.
#[derive(Clone, Copy)]
struct Lector<'de>(&'de Value);

impl<'de> Lector<'de> {
    #[cold]
    #[inline(never)]
    fn no_es(self, esperado: &str) -> Error {
        let hallado = match self.0 {
            Value::Null => Unexpected::Unit,
            Value::Bool(b) => Unexpected::Bool(*b),
            Value::Number(_) => Unexpected::Other("un número"),
            Value::String(s) => Unexpected::Str(s),
            Value::Array(_) => Unexpected::Seq,
            Value::Object(_) => Unexpected::Map,
        };
        Error::custom(format_args!("hay {hallado} donde iba {esperado}"))
    }

    /// Las tres formas de escribir una variante: `"Compila"`, `{ "NoCompila": ... }` y
    /// `{ "tipo": "NoCompila", ... }`.
    fn variante(self, nombres: &[&str]) -> Result<Variante<'de>, Error> {
        match self.0 {
            Value::String(nombre) => Ok(Variante {
                nombre,
                dentro: &Value::Null,
                etiqueta: None,
            }),
            Value::Object(objeto) => {
                let etiquetada = ETIQUETAS.into_iter().find_map(|etiqueta| {
                    let nombre = objeto.get(etiqueta)?.as_str()?;
                    nombres.contains(&nombre).then_some(Variante {
                        nombre,
                        dentro: self.0,
                        etiqueta: Some(etiqueta),
                    })
                });
                let mut campos = objeto.iter();
                match (etiquetada, campos.next(), campos.next()) {
                    (Some(variante), _, _) => Ok(variante),
                    (None, Some((nombre, dentro)), None) => Ok(Variante {
                        nombre,
                        dentro,
                        etiqueta: None,
                    }),
                    _ => Err(self.no_es("una de las variantes")),
                }
            }
            _ => Err(self.no_es("una de las variantes")),
        }
    }
}

/// Números, textos y lo demás que se lee tal como viene.
macro_rules! tal_como_viene {
    ($($funcion:ident)*) => {
        $(fn $funcion<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
            self.deserialize_any(visitante)
        })*
    };
}

impl<'de> Deserializer<'de> for Lector<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Null => visitante.visit_unit(),
            Value::Bool(b) => visitante.visit_bool(*b),
            Value::Number(n) => match (n.as_u64(), n.as_i64()) {
                (Some(n), _) => visitante.visit_u64(n),
                (None, Some(n)) => visitante.visit_i64(n),
                // Ningún dato del juego lleva decimales, y saber escribirlos ocupa 12 KB.
                (None, None) => Err(self.no_es("un número entero")),
            },
            Value::String(s) => visitante.visit_borrowed_str(s),
            Value::Array(_) => self.deserialize_seq(visitante),
            Value::Object(_) => self.deserialize_map(visitante),
        }
    }

    tal_como_viene! {
        deserialize_bool deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64
        deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64 deserialize_f32
        deserialize_f64 deserialize_char deserialize_str deserialize_string deserialize_bytes
        deserialize_byte_buf deserialize_unit deserialize_identifier
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
        visitante.visit_unit()
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Null => visitante.visit_none(),
            _ => visitante.visit_some(self),
        }
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitante: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_any(visitante)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitante: V,
    ) -> Result<V::Value, Error> {
        visitante.visit_newtype_struct(self)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Array(lista) => visitante.visit_seq(Lista(lista.iter())),
            _ => Err(self.no_es("una lista")),
        }
    }

    fn deserialize_tuple<V: Visitor<'de>>(self, _: usize, visitante: V) -> Result<V::Value, Error> {
        self.deserialize_seq(visitante)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: usize,
        visitante: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_seq(visitante)
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
        match self.0 {
            Value::Object(objeto) => visitante.visit_map(Objeto {
                campos: objeto.iter(),
                valor: &Value::Null,
                sin: None,
            }),
            _ => Err(self.no_es("un objeto")),
        }
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitante: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_map(visitante)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        nombres: &'static [&'static str],
        visitante: V,
    ) -> Result<V::Value, Error> {
        visitante.visit_enum(self.variante(nombres)?)
    }
}

struct Lista<'de>(std::slice::Iter<'de, Value>);

impl<'de> SeqAccess<'de> for Lista<'de> {
    type Error = Error;

    fn next_element_seed<S: DeserializeSeed<'de>>(
        &mut self,
        semilla: S,
    ) -> Result<Option<S::Value>, Error> {
        match self.0.next() {
            Some(valor) => semilla.deserialize(Lector(valor)).map(Some),
            None => Ok(None),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.0.len())
    }
}

struct Objeto<'de> {
    campos: serde_json::map::Iter<'de>,
    /// El del último campo leído.
    valor: &'de Value,
    /// Un campo que ya se ha leído y no hay que volver a dar: la etiqueta de la variante.
    sin: Option<&'static str>,
}

impl<'de> MapAccess<'de> for Objeto<'de> {
    type Error = Error;

    fn next_key_seed<S: DeserializeSeed<'de>>(
        &mut self,
        semilla: S,
    ) -> Result<Option<S::Value>, Error> {
        match self.campos.find(|(n, _)| Some(n.as_str()) != self.sin) {
            Some((nombre, valor)) => {
                self.valor = valor;
                semilla.deserialize(Clave(nombre)).map(Some)
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, semilla: S) -> Result<S::Value, Error> {
        semilla.deserialize(Lector(self.valor))
    }
}

/// El nombre de un campo. En JSON siempre es un texto, aunque en Rust sea un número: los mapas por
/// parada se escriben `{ "5": ... }`.
struct Clave<'de>(&'de str);

macro_rules! clave_numero {
    ($($funcion:ident)*) => {
        $(fn $funcion<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
            match self.0.parse() {
                Ok(numero) => visitante.visit_u64(numero),
                Err(_) => visitante.visit_borrowed_str(self.0),
            }
        })*
    };
}

impl<'de> Deserializer<'de> for Clave<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitante: V) -> Result<V::Value, Error> {
        visitante.visit_borrowed_str(self.0)
    }

    clave_numero! { deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64 }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitante: V,
    ) -> Result<V::Value, Error> {
        visitante.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitante: V,
    ) -> Result<V::Value, Error> {
        visitante.visit_enum(Variante {
            nombre: self.0,
            dentro: &Value::Null,
            etiqueta: None,
        })
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u128 f32 f64 char str string bytes byte_buf option unit
        unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

struct Variante<'de> {
    nombre: &'de str,
    /// Sus datos. Si va etiquetada, el objeto entero.
    dentro: &'de Value,
    etiqueta: Option<&'static str>,
}

/// Los datos de una variante.
struct Dentro<'de> {
    valor: &'de Value,
    etiqueta: Option<&'static str>,
}

impl<'de> EnumAccess<'de> for Variante<'de> {
    type Error = Error;
    type Variant = Dentro<'de>;

    fn variant_seed<S: DeserializeSeed<'de>>(
        self,
        semilla: S,
    ) -> Result<(S::Value, Dentro<'de>), Error> {
        let nombre: StrDeserializer<Error> = self.nombre.into_deserializer();
        let dentro = Dentro {
            valor: self.dentro,
            etiqueta: self.etiqueta,
        };
        Ok((semilla.deserialize(nombre)?, dentro))
    }
}

impl<'de> VariantAccess<'de> for Dentro<'de> {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        match (self.valor, self.etiqueta) {
            (Value::Null, _) | (_, Some(_)) => Ok(()),
            _ => Err(Lector(self.valor).no_es("una variante sin datos")),
        }
    }

    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, semilla: S) -> Result<S::Value, Error> {
        semilla.deserialize(Lector(self.valor))
    }

    fn tuple_variant<V: Visitor<'de>>(self, _: usize, visitante: V) -> Result<V::Value, Error> {
        Lector(self.valor).deserialize_seq(visitante)
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        _: &'static [&'static str],
        visitante: V,
    ) -> Result<V::Value, Error> {
        match self.valor {
            Value::Object(objeto) => visitante.visit_map(Objeto {
                campos: objeto.iter(),
                valor: &Value::Null,
                sin: self.etiqueta,
            }),
            _ => Err(Lector(self.valor).no_es("un objeto")),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use std::collections::BTreeMap;

    use serde::Deserialize;

    use super::*;
    use crate::contenido::Parada;

    #[derive(Debug, PartialEq, Deserialize)]
    struct Todo {
        numero: i64,
        grande: u64,
        texto: String,
        letra: char,
        si: bool,
        nada: Option<u8>,
        algo: Option<u8>,
        #[serde(default)]
        falta: Vec<u8>,
        pareja: (u8, String),
        mapa: BTreeMap<u16, Vec<Forma>>,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    struct Nombre(String);

    /// Las cuatro clases de variante, sin etiqueta.
    #[derive(Debug, PartialEq, Deserialize)]
    enum Forma {
        Sola,
        ConNombre(Nombre),
        ConDos(u8, u8),
        ConCampos { a: u8 },
    }

    con_etiqueta! {
        "Etiquetado"
        #[derive(Debug, PartialEq)]
        pub enum Etiquetado {
            Sola,
            ConCampos { a: u8, tambien: Option<String> },
        }
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(rename_all = "snake_case", deny_unknown_fields)]
    enum Op {
        Abrir,
        Mover { de: String },
    }

    #[test]
    fn lee_todo_lo_que_usa_el_juego() {
        let json = r#"{
            "numero": -5, "grande": 18446744073709551615, "texto": "año \"2\"", "letra": "ñ",
            "si": true, "nada": null, "algo": 3, "pareja": [1, "a"], "sobra": { "x": [1.5] },
            "mapa": { "7": ["Sola", { "ConNombre": "n" }, { "ConDos": [1, 2] }], "8": [{ "ConCampos": { "a": 1 } }] }
        }"#;
        let mapa = BTreeMap::from([
            (
                7,
                vec![
                    Forma::Sola,
                    Forma::ConNombre(Nombre("n".into())),
                    Forma::ConDos(1, 2),
                ],
            ),
            (8, vec![Forma::ConCampos { a: 1 }]),
        ]);
        let esperado = Todo {
            numero: -5,
            grande: u64::MAX,
            texto: "año \"2\"".into(),
            letra: 'ñ',
            si: true,
            nada: None,
            algo: Some(3),
            falta: Vec::new(),
            pareja: (1, "a".into()),
            mapa,
        };
        assert_eq!(leer::<Todo>(json).unwrap(), esperado);
        assert_eq!(
            leer::<BTreeMap<Parada, u8>>(r#"{ "5": 1, "banco": 2 }"#).unwrap(),
            BTreeMap::from([(Parada::Numero(5), 1), (Parada::Banco, 2)])
        );
    }

    #[test]
    fn la_etiqueta_puede_ir_en_cualquier_sitio() {
        let con_campos = Etiquetado::ConCampos {
            a: 1,
            tambien: None,
        };
        for json in [
            r#"{ "tipo": "ConCampos", "a": 1, "tambien": null }"#,
            r#"{ "a": 1, "tipo": "ConCampos" }"#,
        ] {
            assert_eq!(leer::<Etiquetado>(json).unwrap(), con_campos);
        }
        assert_eq!(
            leer::<Etiquetado>(r#"{ "tipo": "Sola" }"#).unwrap(),
            Etiquetado::Sola
        );
        // Lo que se escribe es lo que se lee.
        let escrito = serde_json::to_string(&con_campos).unwrap();
        assert_eq!(escrito, r#"{"tipo":"ConCampos","a":1,"tambien":null}"#);
        assert_eq!(leer::<Etiquetado>(&escrito).unwrap(), con_campos);
        // Los guiones, además, no admiten campos de más, y la etiqueta no lo es.
        let ops = r#"[{ "op": "abrir" }, { "op": "mover", "de": "a" }]"#;
        let mover = Op::Mover { de: "a".into() };
        assert_eq!(leer::<Vec<Op>>(ops).unwrap(), [Op::Abrir, mover]);
        assert!(leer::<Op>(r#"{ "op": "mover", "de": "a", "x": 1 }"#).is_err());
    }

    #[test]
    fn dice_que_esta_mal() {
        let falla = |r: Result<Todo, Error>| r.unwrap_err().to_string();
        assert!(falla(leer("[]")).contains("donde iba un objeto"));
        assert!(falla(leer("{")).contains("EOF"));
        assert!(falla(leer(r#"{ "numero": 1.5 }"#)).contains("un número entero"));
        assert!(falla(leer(r#"{ "numero": "x" }"#)).contains("invalid type"));
        assert!(leer::<u8>("256").is_err());
        assert!(leer::<Etiquetado>(r#"{ "tipo": "Otra", "a": 1 }"#).is_err());
        assert!(leer::<Etiquetado>(r#"{ "tipo": "ConCampos" }"#).is_err());
        assert!(leer::<Forma>("3").is_err());
    }
}
