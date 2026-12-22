//! El guion de una lámina: **qué pasa** en cada línea, con operaciones (plan 6.9.1 y 6.9.3).
//!
//! Un guion no guarda fotos del estado: dice «en la línea 3, `botin` entrega su llave a `maleta`»
//! y el motor calcula cómo queda la memoria. Así un guion no puede contradecirse a sí mismo.
//!
//! Los tipos de este archivo son el formato del guion tal como se escribe en TOML (6.9.11). Rechazan
//! los campos desconocidos: un `varible = "botin"` mal escrito es un error, no un campo ignorado.

use serde::{Deserialize, Serialize};

/// Un guion completo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guion {
    /// `G` + dos cifras del capítulo + *slug*: `G05-mover-string`.
    pub id: String,
    /// Como mucho 48 caracteres.
    pub titulo: String,
    /// De momento solo existe la escena `memoria` (las de `molde` y `rampas` llegarán después).
    pub escena: String,
    /// El programa, tal cual lo compila `rustc`.
    pub codigo: String,
    /// Lo que el autor dice que pasa al compilar. La CI lo compara con el comprobador y con `rustc`.
    pub resultado: ResultadoDeclarado,
    /// Si el guion deja algo fuera, qué deja fuera. La lámina lleva entonces el sello «Simplificado».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simplificado: Option<String>,
    /// Líneas con código que el guion salta a propósito, cada una con su motivo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lineas_sin_paso: Vec<LineaSinPaso>,
    /// Los pasos, en el orden en que se recorren con la manivela.
    #[serde(rename = "paso")]
    pub pasos: Vec<Paso>,
}
json::campos! {
    Guion {
        id, titulo, escena, codigo, resultado, simplificado, pasos = "paso"; lineas_sin_paso
    }
}

/// Una línea de código sin paso, y por qué.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineaSinPaso {
    pub linea: u16,
    pub motivo: String,
}
json::campos! { LineaSinPaso { linea, motivo } }

/// Lo que el autor declara que pasa al compilar el programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
pub enum ResultadoDeclarado {
    /// Compila. `salida`: lo que imprime, si el autor la escribe.
    Compila {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        salida: Option<String>,
    },
    /// No compila, con estos errores (código y línea principal).
    NoCompila { errores: Vec<ErrorDeclarado> },
}
json::variantes! { ResultadoDeclarado { Compila { salida }, NoCompila { errores } } }

/// Un error tal como lo declara el autor: el código y la línea de la marca `^^^`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorDeclarado {
    pub codigo: String,
    pub linea: u16,
}
json::campos! { ErrorDeclarado { codigo, linea } }

/// Un paso de la manivela: una línea del código y lo que pasa en ella.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paso {
    pub linea: u16,
    pub ops: Vec<Op>,
    /// La voz del paso: la escribe el autor (como mucho 220 caracteres).
    pub narracion: String,
    /// Algo que **no** pasa pero explica el error («si el estante se mudara...»). Se dibuja
    /// rotulado como hipótesis, nunca como un hecho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hipotesis: Option<String>,
}
json::campos! { Paso { linea, ops, narracion, hipotesis } }

/// Un pase de visita (`&`) o de obra (`&mut`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum TipoPase {
    /// `&`: mirar sin quedárselo. Puede haber muchos a la vez.
    Visita,
    /// `&mut`: mirar y cambiar. Solo uno, y sin pases de visita vivos.
    Obra,
}
json::nombres! { TipoPase { Visita, Obra } }

/// Un valor inicial (6.9.3): `{ entero = 5 }`, `{ texto = "oro" }`...
///
/// En Rust es un `enum` normal; `serde` lo escribe como una tabla con una sola clave, que es justo
/// la forma `{ texto = "oro" }` del guion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Valor {
    Entero(i64),
    Booleano(bool),
    Caracter(char),
    /// Un `&'static str`: un rótulo pintado, fuera de la consigna.
    Literal(String),
    /// Un `String`: las letras van a una taquilla de la consigna.
    Texto(String),
    /// Un `Vec<i32>`: un estante en una taquilla de la consigna.
    Lista(Vec<i64>),
}
json::variantes! { Valor { Entero(_), Booleano(_), Caracter(_), Literal(_), Texto(_), Lista(_) } }

impl Valor {
    /// El tipo de Rust que tiene el valor si el guion no dice otro.
    pub fn tipo_por_defecto(&self) -> &'static str {
        match self {
            Valor::Entero(_) => "i32",
            Valor::Booleano(_) => "bool",
            Valor::Caracter(_) => "char",
            Valor::Literal(_) => "&str",
            Valor::Texto(_) => "String",
            Valor::Lista(_) => "Vec<i32>",
        }
    }

    /// Cómo se escribe el valor dentro de un casillero o de una narración.
    pub fn como_texto(&self) -> String {
        match self {
            Valor::Entero(n) => n.to_string(),
            Valor::Booleano(b) => b.to_string(),
            Valor::Caracter(c) => format!("'{c}'"),
            Valor::Literal(t) | Valor::Texto(t) => format!("\"{t}\""),
            Valor::Lista(l) => {
                let numeros: Vec<String> = l.iter().map(|n| n.to_string()).collect();
                format!("[{}]", numeros.join(", "))
            }
        }
    }
}

/// Las operaciones del guion (6.9.3). Cada una es una tabla en línea con `op` y sus campos.
///
/// Este *spike* implementa las que necesitan los guiones de S3 y las pruebas del prototipo del
/// comprobador. Las que faltan (`volver`, `empujar`, `declarar_funcion`, `panico` y
/// `soltar_ficha`, y los argumentos de `entrar`) dan «operación desconocida» al leer el guion: el
/// motor no improvisa (garantía 10 de 6.9.8).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    /// Pone una bandeja nueva encima del mostrador: empieza una función.
    Entrar { funcion: String },
    /// Abre un bloque `{` dentro de la bandeja de arriba.
    AbrirAmbito,
    /// Cierra el bloque más interno y vacía, en orden inverso, las taquillas de sus dueños.
    CerrarAmbito,
    /// `let variable: tipo = valor;` (sin `valor`, `let variable;`).
    Declarar {
        variable: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tipo: Option<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valor: Option<Valor>,
    },
    /// `variable = valor;`
    Asignar { variable: String, valor: Valor },
    /// `let a = de;` con un tipo que no es `Copy`: la llave pasa de `de` a `a`.
    Mover {
        de: String,
        a: String,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
    },
    /// `let a = de;` con un tipo `Copy`: una fotocopia.
    Copiar { de: String, a: String },
    /// `let a = de.clone();`: una taquilla gemela con su propia llave.
    Clonar { de: String, a: String },
    /// `let a = &de;` o `let a = &mut de;`. Sin `a`, un pase temporal (el `&mut` de un `push`).
    Prestar {
        de: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
        tipo: TipoPase,
        /// Índice del hueco del estante, si el pase mira un solo elemento (`&botines[0]`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        elemento: Option<usize>,
        /// Para qué es el pase temporal: «push necesita un pase de obra».
        #[serde(default, skip_serializing_if = "Option::is_none")]
        motivo: Option<String>,
    },
    /// Mira el valor de `variable`, o usa el pase que guarda.
    Usar { variable: String },
    /// Cambia el contenido de la taquilla a través del dueño `mut` o de un pase de obra.
    Modificar {
        variable: String,
        nuevo: Valor,
        /// Solo si una sonda la imprime (6.9.8). Sin ella, la chapa dice «capacidad: suficiente».
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capacidad: Option<usize>,
    },
    /// Añade una línea a la terminal de la lámina (solo en guiones que compilan).
    Imprimir { texto: String },
}
json::variantes! {
    Op {
        Entrar { funcion }, AbrirAmbito, CerrarAmbito, Declarar { variable, tipo, valor; mutable },
        Asignar { variable, valor }, Mover { de, a; mutable }, Copiar { de, a }, Clonar { de, a },
        Prestar { de, a, tipo, elemento, motivo }, Usar { variable },
        Modificar { variable, nuevo, capacidad }, Imprimir { texto },
    }
}

fn es_falso(valor: &bool) -> bool {
    !*valor
}

impl Op {
    /// Las variables que nombra la operación, para comprobar que aparecen en la línea de código.
    pub fn variables(&self) -> Vec<&str> {
        match self {
            Op::Entrar { funcion } => vec![funcion],
            Op::AbrirAmbito | Op::CerrarAmbito | Op::Imprimir { .. } => vec![],
            Op::Declarar { variable, .. }
            | Op::Asignar { variable, .. }
            | Op::Usar { variable }
            | Op::Modificar { variable, .. } => vec![variable],
            Op::Mover { de, a, .. } | Op::Copiar { de, a } | Op::Clonar { de, a } => vec![de, a],
            Op::Prestar { de, a, .. } => {
                let mut v = vec![de.as_str()];
                if let Some(a) = a {
                    v.push(a);
                }
                v
            }
        }
    }

    /// ¿Lee esta operación la variable `nombre`? Es lo que alarga la vida de un pase (NLL).
    pub fn usa(&self, nombre: &str) -> bool {
        match self {
            Op::Usar { variable } | Op::Modificar { variable, .. } => variable == nombre,
            Op::Mover { de, .. }
            | Op::Copiar { de, .. }
            | Op::Clonar { de, .. }
            | Op::Prestar { de, .. } => de == nombre,
            // Dar otro valor a una variable no usa el valor viejo: no alarga su pase.
            _ => false,
        }
    }

    /// ¿Crea esta operación una variable nueva llamada `nombre`? Desde ahí, ese nombre es otra
    /// variable (sombreado) y sus usos ya no cuentan para el pase viejo.
    pub fn declara(&self, nombre: &str) -> bool {
        match self {
            Op::Declarar { variable, .. } => variable == nombre,
            Op::Mover { a, .. } | Op::Copiar { a, .. } | Op::Clonar { a, .. } => a == nombre,
            Op::Prestar { a: Some(a), .. } => a == nombre,
            _ => false,
        }
    }
}

/// Lee un guion escrito en TOML. Los errores de formato salen con su línea y columna.
#[cfg(feature = "toml")]
pub fn leer_toml(texto: &str) -> Result<Guion, String> {
    toml::from_str(texto).map_err(|e| e.to_string())
}

#[cfg(all(test, feature = "toml"))]
mod pruebas {
    use super::*;

    const MINIMO: &str = r#"
id = "G00-prueba"
titulo = "Prueba"
escena = "memoria"
codigo = "fn main() {}\n"
resultado = { tipo = "compila" }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }, { op = "declarar", variable = "x", valor = { entero = 5 } }]
narracion = "Empieza."
"#;

    #[test]
    fn lee_un_guion_minimo() {
        let guion = leer_toml(MINIMO).unwrap();
        assert_eq!(guion.pasos.len(), 1);
        assert_eq!(
            guion.pasos[0].ops[1],
            Op::Declarar {
                variable: "x".into(),
                tipo: None,
                mutable: false,
                valor: Some(Valor::Entero(5)),
            }
        );
    }

    #[test]
    fn rechaza_una_operacion_desconocida() {
        let texto = MINIMO.replace(r#"op = "entrar""#, r#"op = "volar""#);
        let error = leer_toml(&texto).unwrap_err();
        assert!(error.contains("volar"), "{error}");
    }

    #[test]
    fn rechaza_un_campo_mal_escrito() {
        let texto = MINIMO.replace(r#"variable = "x""#, r#"varible = "x""#);
        let error = leer_toml(&texto).unwrap_err();
        assert!(error.contains("varible"), "{error}");
    }

    #[test]
    fn ida_y_vuelta_por_json() {
        // La web recibe los guiones en JSON: tienen que llegar idénticos.
        let guion = leer_toml(MINIMO).unwrap();
        let json = serde_json::to_string(&guion).unwrap();
        let vuelta: Guion = serde_json::from_str(&json).unwrap();
        assert_eq!(guion, vuelta);
    }
}
