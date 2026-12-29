//! Los identificadores con forma (plan 6.6.2 y catálogo de hechos de 6.11.6).
//!
//! Ningún hecho lleva un `String` suelto: cada cadena es uno de estos tipos, que solo existe si
//! cumple su forma y su longitud máxima. Se comprueba al construirlo ([`IdReto::nuevo`]...) y al
//! leerlo de JSON (`#[serde(try_from = "String")]`), así que un lote ya leído no puede llevar texto
//! libre (principio 5).
//!
//! Las formas se escriben a mano, sin el *crate* `regex`, para que el WASM del Worker no crezca. Las
//! pruebas las comparan con las expresiones regulares del plan.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Error al construir un identificador: qué tipo era. No repite la cadena recibida, para no
/// devolver ni guardar nunca lo que llegó mal formado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormaIncorrecta(pub &'static str);

impl fmt::Display for FormaIncorrecta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} mal formado", self.0)
    }
}

impl std::error::Error for FormaIncorrecta {}

fn digitos(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// `^[a-z0-9]+(-[a-z0-9]+)*$` con otro separador (`-` o `_`).
fn palabras(s: &str, separador: u8) -> bool {
    !s.is_empty()
        && s.split(|c: char| c as u32 == separador as u32)
            .all(|trozo| {
                !trozo.is_empty()
                    && trozo
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
}

/// Número de sesión: 128 bits al azar en 32 cifras hexadecimales en minúscula.
fn es_numero_sesion(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Reto: `^(R[0-9]{2}\.[0-9]{1,3}[a-z]?|PF[1-6]\.[0-9]{1,2}|PL[0-9]{2}\.[0-9]{1,3}[a-z]?~[0-9]{1,3})$`:
/// `R05.1`, `R06.1b`, un paso de una fase del Banco Central, `PF2.1`, o la variante de una plantilla,
/// `PL05.1~2`.
fn es_reto(s: &str) -> bool {
    if let Some(resto) = s.strip_prefix("PL") {
        return resto.split_once('~').is_some_and(|(plantilla, variante)| {
            es_numero_de_reto(plantilla) && variante.len() <= 3 && digitos(variante)
        });
    }
    if let Some((fase, paso)) = s.split_once('.')
        && es_fase(fase)
    {
        return (1..=2).contains(&paso.len()) && digitos(paso);
    }
    s.strip_prefix('R').is_some_and(es_numero_de_reto)
}

/// Una fase del Banco Central: `^PF[1-6]$`.
fn es_fase(s: &str) -> bool {
    let numero = s.strip_prefix("PF").map(str::as_bytes);
    matches!(numero, Some([b'1'..=b'6']))
}

/// Lo que va detrás de `R` o de `PL`: `05.1`, `06.1b`.
fn es_numero_de_reto(resto: &str) -> bool {
    let Some((capitulo, numero)) = resto.split_once('.') else {
        return false;
    };
    let numero = numero
        .strip_suffix(|c: char| c.is_ascii_lowercase())
        .unwrap_or(numero);
    capitulo.len() == 2 && digitos(capitulo) && (1..=3).contains(&numero.len()) && digitos(numero)
}

/// Distrito: `^([0-9]{2}-[a-z0-9-]+|banco-central)$`.
fn es_distrito(s: &str) -> bool {
    if s == "banco-central" {
        return true;
    }
    let b = s.as_bytes();
    b.len() > 3
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[2] == b'-'
        && b[3..]
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Caja: la del distrito (`^J[0-9]{2}m?$`: `J05`, `J05m`), una fase del Banco Central (`^PF[1-6]m?$`) o
/// `<distrito>/<caja>` (`05-el-puerto/aduana`).
fn es_caja(s: &str) -> bool {
    if es_fase(s.strip_suffix('m').unwrap_or(s)) {
        return true;
    }
    if let Some(resto) = s.strip_prefix('J') {
        let resto = resto.strip_suffix('m').unwrap_or(resto);
        return resto.len() == 2 && digitos(resto);
    }
    match s.split_once('/') {
        Some((distrito, caja)) => es_distrito(distrito) && palabras(caja, b'-'),
        None => false,
    }
}

/// Reto del taller: el de escribir una caja entera (`^(J[0-9]{2}|PF[1-6])m?$`) o un reto normal.
fn es_reto_del_taller(s: &str) -> bool {
    es_reto(s) || (!s.contains('/') && es_caja(s))
}

/// Guion de una lámina: `^G[0-9]{2}-[a-z0-9]+(-[a-z0-9]+)*$` (`G05-mover-string`).
fn es_guion(s: &str) -> bool {
    let numero = s.strip_prefix('G').and_then(|resto| resto.split_once('-'));
    numero.is_some_and(|(n, nombre)| n.len() == 2 && digitos(n) && palabras(nombre, b'-'))
}

/// Insignia o cosmético: `^[a-z0-9]+(_[a-z0-9]+)*$` (`primer_clac`).
fn es_de_catalogo(s: &str) -> bool {
    palabras(s, b'_')
}

/// Los *lints* que `rustc` trata como errores o que salen al empezar. Es una lista cerrada: un nombre
/// de *lint* no puede ser cualquier palabra.
const LINTS: &[&str] = &[
    "arithmetic_overflow",
    "dead_code",
    "irrefutable_let_patterns",
    "non_camel_case_types",
    "non_snake_case",
    "overflowing_literals",
    "redundant_semicolons",
    "unconditional_panic",
    "unconditional_recursion",
    "unreachable_code",
    "unreachable_patterns",
    "unused_assignments",
    "unused_imports",
    "unused_mut",
    "unused_must_use",
    "unused_parens",
    "unused_variables",
];

/// Un error del taller: `^E[0-9]{4}$` o uno de [`LINTS`].
fn es_codigo_de_error(s: &str) -> bool {
    let numero = s.strip_prefix('E');
    numero.is_some_and(|n| n.len() == 4 && digitos(n)) || LINTS.contains(&s)
}

/// Pantalla: `^P[0-9]{2}$` (`P14`).
fn es_pantalla(s: &str) -> bool {
    s.strip_prefix('P')
        .is_some_and(|n| n.len() == 2 && digitos(n))
}

/// Pantalla de error del sistema: `^P28-[0-9]{1,2}$` (`P28-5`).
fn es_error_sistema(s: &str) -> bool {
    s.strip_prefix("P28-")
        .is_some_and(|n| (1..=2).contains(&n.len()) && digitos(n))
}

/// Versión del juego: `^[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}(-pre\.[0-9]{1,3})?$` (`0.1.0`, `0.1.0-pre.1`).
fn es_version_juego(s: &str) -> bool {
    let (version, pre) = match s.split_once("-pre.") {
        Some((v, p)) => (v, Some(p)),
        None => (s, None),
    };
    let partes: Vec<&str> = version.split('.').collect();
    partes.len() == 3
        && partes
            .iter()
            .all(|p| (1..=3).contains(&p.len()) && digitos(p))
        && pre.is_none_or(|p| (1..=3).contains(&p.len()) && digitos(p))
}

/// Versión del contenido: un *hash* corto (`^[0-9a-f]{7,16}$`) o una versión como la del juego.
fn es_version_contenido(s: &str) -> bool {
    ((7..=16).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        || es_version_juego(s)
}

macro_rules! identificador {
    ($(#[$doc:meta])* $tipo:ident, $nombre:literal, $maximo:literal, $forma:path) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $tipo(String);

        #[cfg(feature = "ts")]
        impl crate::ts::Declarado for $tipo {
            const DECL: &'static str = concat!("export type ", stringify!($tipo), " = string;");
        }

        impl $tipo {
            /// Longitud máxima, en bytes.
            pub const MAXIMO: usize = $maximo;

            /// Construye el identificador si cumple su forma y su longitud máxima.
            pub fn nuevo(texto: &str) -> Result<Self, FormaIncorrecta> {
                if Self::cumple(texto) {
                    Ok(Self(texto.to_owned()))
                } else {
                    Err(FormaIncorrecta($nombre))
                }
            }

            /// Si una cadena tiene la forma de este identificador.
            pub fn cumple(texto: &str) -> bool {
                texto.len() <= $maximo && $forma(texto)
            }

            pub fn como_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $tipo {
            type Error = FormaIncorrecta;
            fn try_from(texto: String) -> Result<Self, Self::Error> {
                if Self::cumple(&texto) { Ok(Self(texto)) } else { Err(FormaIncorrecta($nombre)) }
            }
        }

        impl From<$tipo> for String {
            fn from(id: $tipo) -> String {
                id.0
            }
        }

        impl fmt::Display for $tipo {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

identificador!(
    /// El número de sesión (principio 6): 32 cifras hexadecimales en minúscula.
    NumeroSesion,
    "número de sesión",
    32,
    es_numero_sesion
);
identificador!(
    /// Un reto: `R05.1`, `R06.1b`, `PF2.1`, `PL05.1~2`.
    IdReto,
    "id de reto",
    13,
    es_reto
);
identificador!(
    /// Una caja: `J05`, `J05m`, `PF1` o `05-el-puerto/aduana`.
    IdCaja,
    "id de caja",
    64,
    es_caja
);
identificador!(
    /// Un reto de escribir del taller: `J03` (la caja entera), `PF1` (una fase del Banco) o `R05.70`.
    IdRetoTaller,
    "id de reto del taller",
    13,
    es_reto_del_taller
);
identificador!(
    /// El guion de una lámina: `G05-mover-string`.
    IdGuion,
    "id de guion",
    64,
    es_guion
);
identificador!(
    /// Una insignia: `primer_clac`.
    IdLogro,
    "id de insignia",
    48,
    es_de_catalogo
);
identificador!(
    /// Un cosmético: `esmalte_granate`.
    IdCosmetico,
    "id de cosmético",
    48,
    es_de_catalogo
);
identificador!(
    /// Un error del compilador en el taller: `E0382` o `unused_variables`. Nunca su mensaje.
    CodigoError,
    "código de error",
    32,
    es_codigo_de_error
);
identificador!(
    /// Una pantalla: `P14`.
    IdPantalla,
    "id de pantalla",
    3,
    es_pantalla
);
identificador!(
    /// Una pantalla de error del sistema: `P28-5`.
    IdErrorSistema,
    "id de error",
    6,
    es_error_sistema
);
identificador!(
    /// Un malentendido del Cuaderno: `mover-borra-datos`.
    IdMalentendido,
    "id de malentendido",
    48,
    es_malentendido
);
identificador!(
    /// Versión del juego: `0.1.0`, `0.1.0-pre.1`.
    VersionJuego,
    "versión del juego",
    20,
    es_version_juego
);
identificador!(
    /// Versión del contenido: *hash* corto del índice o versión.
    VersionContenido,
    "versión del contenido",
    20,
    es_version_contenido
);

/// Malentendido o término: `^[a-z0-9]+(-[a-z0-9]+)*$`.
fn es_malentendido(s: &str) -> bool {
    palabras(s, b'-')
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn formas_buenas_y_malas() {
        assert!(IdReto::cumple("R05.1") && IdReto::cumple("R06.1b") && IdReto::cumple("R51.123"));
        assert!(!IdReto::cumple("R5.1") && !IdReto::cumple("R05.") && !IdReto::cumple("R05.1B"));
        assert!(
            !IdReto::cumple("R05.1234") && !IdReto::cumple("r05.1") && !IdReto::cumple("R05.1bb")
        );
        assert!(
            IdCaja::cumple("J05")
                && IdCaja::cumple("J05m")
                && IdCaja::cumple("05-el-puerto/aduana")
        );
        assert!(IdReto::cumple("PL05.1~2") && IdReto::cumple("PL05.123a~999"));
        assert!(!IdReto::cumple("PL05.1") && !IdReto::cumple("R05.1~2"));
        assert!(!IdReto::cumple("PL05.1~") && !IdReto::cumple("PL05.1~a"));
        assert!(IdRetoTaller::cumple("J03") && IdRetoTaller::cumple("R05.70"));
        assert!(IdReto::cumple("PF2.1") && !IdReto::cumple("PF2") && !IdReto::cumple("PF7.1"));
        assert!(IdCaja::cumple("PF1") && IdCaja::cumple("PF6m") && !IdCaja::cumple("PF0"));
        assert!(IdRetoTaller::cumple("PF5") && !IdRetoTaller::cumple("PF51"));
        assert!(!IdRetoTaller::cumple("05-el-puerto/aduana"));
        assert!(IdGuion::cumple("G05-mover-string") && !IdGuion::cumple("G05"));
        assert!(!IdGuion::cumple("G5-mover") && !IdGuion::cumple("G05-Mover"));
        assert!(IdLogro::cumple("primer_clac") && !IdLogro::cumple("primer clac"));
        assert!(CodigoError::cumple("E0382") && CodigoError::cumple("unused_mut"));
        assert!(!CodigoError::cumple("mi_variable") && !CodigoError::cumple("E382"));
        assert!(IdCaja::cumple("banco-central/la-camara"));
        assert!(
            !IdCaja::cumple("J5") && !IdCaja::cumple("05-el-puerto/") && !IdCaja::cumple("aduana")
        );
        assert!(!IdCaja::cumple("05-el-puerto/Aduana") && !IdCaja::cumple("05-el-puerto/a/b"));
        assert!(NumeroSesion::cumple("0123456789abcdef0123456789abcdef"));
        assert!(!NumeroSesion::cumple("0123456789ABCDEF0123456789abcdef"));
        assert!(VersionJuego::cumple("0.1.0") && VersionJuego::cumple("0.1.0-pre.1"));
        assert!(!VersionJuego::cumple("0.1") && !VersionJuego::cumple("0.1.0-beta"));
        assert!(VersionContenido::cumple("a1b2c3d") && VersionContenido::cumple("0.1.0"));
        assert!(IdErrorSistema::cumple("P28-5") && !IdErrorSistema::cumple("P27-5"));
        assert!(
            IdMalentendido::cumple("mover-borra-datos") && !IdMalentendido::cumple("mover--borra")
        );
    }

    #[test]
    fn el_error_no_repite_lo_recibido() {
        let error = IdReto::nuevo("zz-marca-unica").unwrap_err();
        assert!(!error.to_string().contains("zz-marca-unica"));
    }
}
