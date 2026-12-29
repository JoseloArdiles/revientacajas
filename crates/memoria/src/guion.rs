//! El guion de una lámina: **qué pasa** en cada línea, con operaciones (plan 6.9.1 y 6.9.3).
//!
//! Un guion no guarda fotos del estado: dice «en la línea 3, `botin` entrega su llave a `maleta`»
//! y el motor calcula cómo queda la memoria. Así un guion no puede contradecirse a sí mismo.
//!
//! Los tipos de este archivo son el formato del guion tal como se escribe en TOML (6.9.11). Rechazan
//! los campos desconocidos: un `varible = "botin"` mal escrito es un error, no un campo ignorado.
//!
//! **Rust que se ve aquí:** [`Valor`] y [`Op`] son `enum` con datos distintos en cada variante, y
//! un `Valor` puede llevar otros dentro (parada 8). [`Guion::programa`] devuelve un `Cow`: el texto
//! prestado si no hay que tocarlo, y uno nuevo si hay que añadirle algo (paradas 5 y 6).

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// Un guion completo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guion {
    /// `G` + dos cifras del capítulo + *slug*: `G05-mover-string`.
    pub id: String,
    /// Como mucho 48 caracteres.
    pub titulo: String,
    /// Qué se dibuja: `memoria`, `molde`, `taller` o uno de los tableros (ver
    /// [`crate::escena::Clase`]).
    pub escena: String,
    /// El programa, tal cual lo compila `rustc`.
    pub codigo: String,
    /// Lo que el autor dice que pasa al compilar. La CI lo compara con el comprobador y con `rustc`.
    pub resultado: ResultadoDeclarado,
    /// Un programa gemelo que imprime lo que la lámina no puede inventarse: el orden en que se vacían
    /// las taquillas (`vaciada: botin`) y las capacidades (`11 22`). Lo ejecuta la CI (6.9.8).
    #[serde(default, skip_serializing)]
    pub sonda: Option<String>,
    /// Si el guion deja algo fuera, qué deja fuera. La lámina lleva entonces el sello «Simplificado».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simplificado: Option<String>,
    /// El programa se compila en modo optimizado (`cargo run --release`): una cuenta que no cabe da
    /// la vuelta en vez de parar el programa. La CI lo ejecuta así.
    #[serde(default, skip_serializing_if = "es_falso")]
    pub optimizado: bool,
    /// Líneas con código que el guion salta a propósito, cada una con su motivo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lineas_sin_paso: Vec<LineaSinPaso>,
    /// Los demás archivos del programa, para la lámina que da de alta un módulo con `mod tienda;`. Solo los usa la CI,
    /// que compila el programa entero.
    #[serde(default, rename = "archivo", skip_serializing)]
    pub archivos: Vec<ArchivoDelGuion>,
    /// Los pasos, en el orden en que se recorren con la manivela.
    #[serde(rename = "paso")]
    pub pasos: Vec<Paso>,
}
json::campos! {
    Guion {
        id, titulo, escena, codigo, resultado, sonda, simplificado, pasos = "paso";
        optimizado, lineas_sin_paso, archivos
    }
}

impl Guion {
    /// Lo que se compila como `src/main.rs`. A una función con sus pruebas, que en la lámina va suelta, le falta el `main`.
    pub fn programa(&self) -> Cow<'_, str> {
        if self.escena == "ensayos" && !self.codigo.contains("fn main(") {
            Cow::Owned(format!("{}\nfn main() {{}}\n", self.codigo))
        } else {
            Cow::Borrowed(&self.codigo)
        }
    }
}

/// `src/tienda.rs` y lo que hay escrito en él.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivoDelGuion {
    pub ruta: String,
    pub contenido: String,
}
json::campos! { ArchivoDelGuion { ruta, contenido } }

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
    /// La taquilla que habría en esa hipótesis: «¿estante nuevo? `[100][250][400]`». En discontinuo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supuesta: Option<Valor>,
    /// Lo de `hipotesis` y `supuesta` sí pasa, pero en otra ejecución del mismo programa: es como se
    /// enseña que las perchas de un `HashMap` no guardan ningún orden.
    #[serde(default, skip_serializing_if = "es_falso")]
    pub otra_vez: bool,
}
json::campos! { Paso { linea, ops, narracion, hipotesis, supuesta; otra_vez } }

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

/// La cuenta de `calcular`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operador {
    /// `+=`
    Suma,
    /// `-=`
    Resta,
    /// `*=`
    Producto,
}
json::nombres! { Operador { Suma, Resta, Producto } }

/// Un préstamo escrito como valor: `{ pase = { de = "novela", tipo = "visita" } }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prestamo {
    pub de: String,
    pub tipo: TipoPase,
    /// Índice del hueco, si el pase mira un solo elemento (`&botines[0]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elemento: Option<usize>,
    /// Desde y hasta (sin incluirlo), si mira un trozo: `&palabra[0..3]`. En un texto, son bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tramo: Option<(usize, usize)>,
}
json::campos! { Prestamo { de, tipo, elemento, tramo } }

/// Un valor (6.9.3): `{ entero = 5 }`, `{ texto = "oro" }`...
///
/// En Rust es un `enum` normal; `serde` lo escribe como una tabla con una sola clave, que es justo
/// la forma `{ texto = "oro" }` del guion. Los compuestos llevan valores dentro, y los cuatro
/// últimos salen de una variable: así `Some(botin)` se escribe `datos = [{ mover = "botin" }]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Valor {
    Entero(i64),
    /// Un número con decimales, tal como se escribe: `{ decimal = "2.5" }`.
    Decimal(String),
    Booleano(bool),
    Caracter(char),
    /// Un `&'static str`: un rótulo pintado, fuera de la consigna.
    Literal(String),
    /// Un `String`: las letras van a una taquilla de la consigna.
    Texto(String),
    /// Un `Vec<i32>`: un estante en una taquilla de la consigna.
    Lista(Vec<i64>),
    /// Un `Vec` de cualquier otra cosa.
    Estante(Vec<Valor>),
    /// Un `HashMap`: parejas de resguardo y abrigo.
    Guardarropa(Vec<(Valor, Valor)>),
    /// `(1, "dos")`
    Tupla(Vec<Valor>),
    /// Un *array*: `[1, 2, 3]`, en la propia bandeja.
    Fila(Vec<Valor>),
    /// Un `struct`, con sus campos en el orden en que se declaran.
    Formulario {
        tipo: String,
        campos: Vec<(String, Valor)>,
    },
    /// Una variante de un `enum`; también `Some`, `None`, `Ok` y `Err`.
    Variante {
        tipo: String,
        nombre: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        datos: Vec<Valor>,
    },
    /// Una *closure*: lo que lleva en el bolsillo.
    Navaja(Vec<(String, Valor)>),
    /// Entrega lo que guarda una variable.
    Mover(String),
    /// Una fotocopia de una variable de tipo `Copy`.
    Copiar(String),
    /// `variable.clone()`
    Clonar(String),
    /// `&variable` o `&mut variable`
    Pase(Prestamo),
}
json::variantes! {
    Valor {
        Entero(_), Decimal(_), Booleano(_), Caracter(_), Literal(_), Texto(_), Lista(_), Estante(_),
        Guardarropa(_), Tupla(_), Fila(_), Formulario { tipo, campos },
        Variante { tipo, nombre; datos }, Navaja(_), Mover(_), Copiar(_), Clonar(_), Pase(_),
    }
}

/// Un texto o un carácter entre sus comillas, como se escribe en Rust. `{:?}` hace lo mismo, pero mete en el WASM las tablas
/// de qué letras se pueden imprimir.
fn entre(comilla: char, texto: &str) -> String {
    let mut escrito = String::from(comilla);
    for letra in texto.chars() {
        let escape = match letra {
            '\n' => 'n',
            '\t' => 't',
            '\r' => 'r',
            '\0' => '0',
            '\\' => '\\',
            otra if otra == comilla => otra,
            otra => {
                escrito.push(otra);
                continue;
            }
        };
        escrito.push('\\');
        escrito.push(escape);
    }
    escrito.push(comilla);
    escrito
}

impl Valor {
    /// Cómo se escribe en Rust: `String::from("oro")`, `vec![100, 250]`, `Some(3)`...
    pub fn codigo(&self) -> String {
        let juntos = |valores: &[Valor]| {
            let escritos: Vec<String> = valores.iter().map(Valor::codigo).collect();
            escritos.join(", ")
        };
        let con_nombre = |campos: &[(String, Valor)]| {
            let escritos = campos.iter().map(|(n, v)| format!("{n}: {}", v.codigo()));
            escritos.collect::<Vec<_>>().join(", ")
        };
        match self {
            Valor::Entero(n) => n.to_string(),
            Valor::Decimal(n) => n.clone(),
            Valor::Booleano(si) => si.to_string(),
            Valor::Caracter(letra) => entre('\'', letra.encode_utf8(&mut [0; 4])),
            Valor::Literal(texto) => entre('"', texto),
            Valor::Texto(texto) if texto.is_empty() => "String::new()".into(),
            Valor::Texto(texto) => format!("String::from({})", entre('"', texto)),
            Valor::Lista(numeros) => {
                let numeros: Vec<String> = numeros.iter().map(ToString::to_string).collect();
                format!("vec![{}]", numeros.join(", "))
            }
            Valor::Estante(valores) => format!("vec![{}]", juntos(valores)),
            Valor::Guardarropa(parejas) => {
                let parejas = parejas
                    .iter()
                    .map(|(c, v)| format!("({}, {})", c.codigo(), v.codigo()));
                format!(
                    "HashMap::from([{}])",
                    parejas.collect::<Vec<_>>().join(", ")
                )
            }
            Valor::Tupla(valores) if valores.len() == 1 => format!("({},)", juntos(valores)),
            Valor::Tupla(valores) => format!("({})", juntos(valores)),
            Valor::Fila(valores) => format!("[{}]", juntos(valores)),
            Valor::Formulario { tipo, campos } => format!("{tipo} {{ {} }}", con_nombre(campos)),
            Valor::Variante {
                tipo,
                nombre,
                datos,
            } => {
                let tipo = tipo.split('<').next().unwrap_or(tipo);
                let ruta = match tipo {
                    "Option" | "Result" => nombre.clone(),
                    _ => format!("{tipo}::{nombre}"),
                };
                match datos.as_slice() {
                    [] => ruta,
                    datos => format!("{ruta}({})", juntos(datos)),
                }
            }
            Valor::Navaja(_) => "|| ()".into(),
            Valor::Mover(variable) | Valor::Copiar(variable) => variable.clone(),
            Valor::Clonar(variable) => format!("{variable}.clone()"),
            Valor::Pase(prestamo) => {
                let signo = match prestamo.tipo {
                    TipoPase::Visita => "&",
                    TipoPase::Obra => "&mut ",
                };
                let hueco = match (prestamo.elemento, prestamo.tramo) {
                    (Some(n), _) => format!("[{n}]"),
                    (_, Some((desde, hasta))) => format!("[{desde}..{hasta}]"),
                    _ => String::new(),
                };
                format!("{signo}{}{hueco}", prestamo.de)
            }
        }
    }

    /// Las variables de las que sale el valor.
    fn variables<'a>(&'a self, nombres: &mut Vec<&'a str>) {
        match self {
            Valor::Mover(v) | Valor::Copiar(v) | Valor::Clonar(v) => nombres.push(v),
            Valor::Pase(p) => nombres.push(&p.de),
            Valor::Estante(valores) | Valor::Tupla(valores) | Valor::Fila(valores) => {
                valores.iter().for_each(|v| v.variables(nombres));
            }
            Valor::Variante { datos, .. } => datos.iter().for_each(|v| v.variables(nombres)),
            Valor::Formulario { campos, .. } | Valor::Navaja(campos) => {
                campos.iter().for_each(|(_, v)| v.variables(nombres));
            }
            Valor::Guardarropa(parejas) => {
                for (clave, valor) in parejas {
                    clave.variables(nombres);
                    valor.variables(nombres);
                }
            }
            _ => {}
        }
    }
}

/// Lo que se le da a una función al llamarla.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Argumento {
    /// Cómo se llama dentro de la función.
    pub parametro: String,
    /// Hace falta si no se deduce del valor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub mutable: bool,
    /// `{ mover = "botin" }`, `{ entero = 3 }`...
    pub valor: Valor,
}
json::campos! { Argumento { parametro, tipo, valor; mutable } }

/// Un método que pide una insignia, y la línea en la que lo pide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exigencia {
    pub metodo: String,
    pub linea: u16,
}
json::campos! { Exigencia { metodo, linea } }

/// Qué es cada despacho del organigrama.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ClaseDespacho {
    /// Un departamento.
    Modulo,
    /// `main` es la puerta a la calle.
    Funcion,
    Constante,
    /// `struct` y `enum`.
    Formulario,
    Selector,
    Campo,
    /// Las de un `enum` se ven siempre que se ve el `enum`.
    Variante,
    /// `tienda.rs` antes de que nadie escriba `mod tienda;`: está en la carpeta, pero no en el organigrama.
    Archivo,
    /// Otro *crate*: `rand`. Público si está apuntado en `Cargo.toml`.
    Edificio,
    /// Una tarjeta de visita. No se pone con `despacho`: la deja `tarjeta_de_visita`.
    Visita,
}
json::nombres! {
    ClaseDespacho {
        Modulo, Funcion, Constante, Formulario, Selector, Campo, Variante, Archivo, Edificio, Visita
    }
}

/// Las cuatro paradas de la máquina del Escribano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Etapa {
    Codigo,
    Revision,
    Maletin,
    Ejecucion,
}
json::nombres! { Etapa { Codigo, Revision, Maletin, Ejecucion } }

/// Las operaciones del guion (6.9.3). Cada una es una tabla en línea con `op` y sus campos.
///
/// Donde se nombra una variable vale también un sitio de dentro: un campo (`ficha.dueno`), un hueco
/// (`botines[0]`) o lo que mira un pase (`*pase`).
///
/// Un guion no puede hacer nada que no esté aquí: el motor no improvisa (garantía 10 de 6.9.8).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    // -- Funciones y bloques ------------------------------------------------------------------
    /// Pone una bandeja nueva encima del mostrador: empieza una función.
    Entrar {
        funcion: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        argumentos: Vec<Argumento>,
        /// La línea de la firma, si no es la del paso: ahí es donde se declaran los parámetros.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        firma: Option<u16>,
    },
    /// Termina la función: se retira su bandeja, y lo que devuelve pasa a la de abajo.
    Volver {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valor: Option<Valor>,
        /// La variable que lo recibe.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tipo: Option<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
        /// Los parámetros atados al resultado con el mismo `'a`: lo que miran tiene que durar tanto
        /// como el resultado, aunque esta vez vuelva solo uno.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hilos: Vec<String>,
        /// Vuelve por el tubo de `?`: un `Err` o un `None` que se devuelve a quien llamó.
        #[serde(default, skip_serializing_if = "es_falso")]
        tubo: bool,
    },
    /// Lo último de una función o de un bloque `{}`: lo que entrega. En la escena `taller` se queda en
    /// el mostrador de salida hasta que `volver`, sin `valor`, se lo lleva a quien llamó.
    Entregar {
        /// `n * 3`, sin `;`. Sin `valor`, la línea acaba en `;` y queda la caja vacía, `()`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valor: Option<Valor>,
        /// La variable que recibe el valor de un bloque: `let a = { ... };`, declarada sin valor.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
    },
    /// Abre un bloque `{` dentro de la bandeja de arriba.
    AbrirAmbito,
    /// Cierra el bloque más interno y vacía, en orden inverso, las taquillas de sus dueños.
    CerrarAmbito,

    // -- Variables ----------------------------------------------------------------------------
    /// `let variable: tipo = valor;` (sin `valor`, `let variable;`).
    Declarar {
        variable: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tipo: Option<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valor: Option<Valor>,
        /// Si se pide sitio de antemano: `Vec::with_capacity(10)`. Necesita sonda.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capacidad: Option<usize>,
    },
    /// `variable = valor;`
    Asignar { variable: String, valor: Valor },
    /// `variable += numero;` con un entero. El resultado lo calcula el motor: si no cabe en el tipo,
    /// llega la inspectora o, en un guion `optimizado`, el número da la vuelta.
    Calcular {
        variable: String,
        operador: Operador,
        numero: i64,
    },
    /// `let a = de;` con un tipo que no es `Copy`: la llave pasa de `de` a `a`.
    Mover {
        de: String,
        a: String,
        /// `let a = de + &mas;`: el `+` se queda el texto de la izquierda y le pega detrás una copia
        /// del de la derecha, que solo mira.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mas: Option<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
    },
    /// `let a = de;` con un tipo `Copy`: una fotocopia.
    Copiar {
        de: String,
        a: String,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
    },
    /// `let a = de.clone();`: una taquilla gemela con su propia llave.
    Clonar {
        de: String,
        a: String,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
    },
    /// `let a = &de;` o `let a = &mut de;`. Sin `a`, un pase temporal (el `&mut` de un `push`).
    Prestar {
        de: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
        tipo: TipoPase,
        /// Índice del hueco del estante, si el pase mira un solo elemento (`&botines[0]`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        elemento: Option<usize>,
        /// Desde y hasta, si mira un trozo (`&palabra[0..3]`): la ventanilla.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tramo: Option<(usize, usize)>,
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

    // -- Colecciones y navajas ----------------------------------------------------------------
    /// `vec.push(valor)`
    Empujar {
        vec: String,
        valor: Valor,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capacidad: Option<usize>,
    },
    /// `mapa.insert(clave, valor)`
    Insertar {
        mapa: String,
        clave: Valor,
        valor: Valor,
    },
    /// Saca un elemento: `pop` (el último, si no se dice cuál) y `remove`, con su hueco o su clave.
    Sacar {
        de: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        elemento: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clave: Option<Valor>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
        /// Si empieza por `Option<`, lo que sale va dentro de un `Some`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tipo: Option<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        mutable: bool,
    },
    /// Una vuelta de `for a in de`. Sin `elemento`, ya no quedan y el bucle termina.
    Recorrer {
        de: String,
        a: String,
        /// `visita` en `&de`, `obra` en `&mut de`. Sin él, el `for` se queda la colección.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tipo: Option<TipoPase>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        elemento: Option<usize>,
    },
    /// Llama a una *closure*. Con `una_vez`, entrega lo que lleva y no se puede volver a llamar.
    Llamar {
        variable: String,
        #[serde(default, skip_serializing_if = "es_falso")]
        una_vez: bool,
    },

    // -- Lo que se ve en la calle -------------------------------------------------------------
    /// Añade una línea a la terminal de la lámina (solo en guiones que compilan).
    Imprimir { texto: String },
    /// Por qué vía sigue el programa: la condición de un `if` o de un `while`. Sin `resultado`, no es un
    /// `bool`: solo en la escena `vias` de un guion que no compila.
    Decidir {
        condicion: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resultado: Option<bool>,
    },
    /// Otra vuelta de un bucle.
    Vuelta { numero: u32 },
    /// Llega la inspectora: el programa se para aquí.
    Panico {
        mensaje: String,
        /// Lo que alumbra la linterna.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variable: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        elemento: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tramo: Option<(usize, usize)>,
    },
    /// El Escribano para aquí por algo que no es de propiedad ni de préstamos: un tipo que no
    /// encaja, un `;` que falta... El motor no lo calcula: lo declara el guion y lo confirma `rustc`.
    Rechazar {
        codigo: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        relacionadas: Vec<u16>,
        mensaje: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variable: Option<String>,
        /// La posición que se pide de un *array*, si es la que no existe.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        elemento: Option<usize>,
        /// Un `?` donde no se puede contestar: su tubo no lleva a ninguna parte.
        #[serde(default, skip_serializing_if = "es_falso")]
        tubo: bool,
    },

    // -- Firmas y formularios -----------------------------------------------------------------
    /// `fn nombre(parametros) -> retorno`: comprueba que se sabe de quién es el pase que devuelve.
    /// Cada parámetro, `"a: &String"` o solo su tipo.
    DeclararFuncion {
        nombre: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parametros: Vec<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        retorno: String,
    },
    /// `struct nombre { campos }`, cada campo como `"dueno: String"`.
    DeclararFormulario {
        nombre: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        campos: Vec<String>,
        /// Con `#[derive(Clone, Copy)]`: se fotocopia.
        #[serde(default, skip_serializing_if = "es_falso")]
        copia: bool,
    },
    /// `enum nombre { variantes }`, cada una como `"Roja(u8)"`.
    DeclararSelector {
        nombre: String,
        variantes: Vec<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        copia: bool,
    },

    // -- Escena `rampas` ----------------------------------------------------------------------
    /// `match sobre { puertas }`, cada puerta con su patrón: `"Ficha::Roja(_)"`, `"_"`...
    Rampas {
        sobre: String,
        /// El `enum`: `Ficha`, `Option`, `Result` o `bool`.
        selector: String,
        puertas: Vec<String>,
        #[serde(default, skip_serializing_if = "FormaRampas::es_match")]
        forma: FormaRampas,
    },
    /// Una ficha cae por la primera rampa que encaja. En un `if let` sin `else` puede no encajar en ninguna.
    SoltarFicha {
        valor: String,
        /// Cuál es (desde 1), si depende de una condición `if` que el motor no sabe calcular.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        puerta: Option<usize>,
    },

    // -- Escena `cinta` -----------------------------------------------------------------------
    /// Monta la cinta transportadora: de dónde salen las piezas y las estaciones por las que pasan.
    Cinta { de: String, estaciones: Vec<String> },
    /// Alguien recoge al final (`sum`, `collect`, un `for`): solo entonces se mueve.
    Arrancar {
        con: String,
        /// El carro de `collect`: `Vec<u32>`. Con `"?"` no tiene cartel, y la cinta no llega a moverse (E0283).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        en: Option<String>,
    },
    /// Una pieza recorre la cinta. `pasos`: cómo sale de cada estación; si faltan, la retiran ahí. Con `sigue`, se queda
    /// a medias, y el `pasar` siguiente de la misma pieza, con sus pasos y alguno más, la lleva adelante.
    Pasar {
        pieza: String,
        pasos: Vec<String>,
        #[serde(default, skip_serializing_if = "es_falso")]
        sigue: bool,
    },
    /// Lo que se lleva quien recoge.
    Recoger { resultado: String },

    // -- Escena `vias` ------------------------------------------------------------------------
    /// Empieza un bucle, escrito como en el código: `for i in 1..4`, `while vidas > 0` o `loop`.
    Circuito {
        bucle: String,
        /// Lo que toma la variable de un `for`, si no son números escritos: los elementos de un *array*.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        paradas: Vec<String>,
        /// El tipo de esa variable; si falta, `i32`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tipo: Option<String>,
    },
    /// `break`. Con `valor`, el del `loop`: lo recibe `a`.
    Frenar {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valor: Option<Valor>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        a: Option<String>,
        /// `'pasillos`, si no sale del bucle de dentro.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        etiqueta: Option<String>,
    },
    /// `continue`.
    Saltar {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        etiqueta: Option<String>,
    },
    /// El bucle acaba solo: al `for` no le quedan paradas o la condición del `while` ya no se cumple.
    Acabar,

    // -- Escena `organigrama` -----------------------------------------------------------------
    /// Un despacho: un módulo o algo de dentro. `ruta`: la entera, desde la raíz, como `banda::plan`. El módulo de un
    /// `archivo` que ya está puesto lo da de alta.
    Despacho {
        ruta: String,
        clase: ClaseDespacho,
        #[serde(default, skip_serializing_if = "es_falso")]
        publico: bool,
    },
    /// Pedir algo desde un módulo (vacío: la raíz). `ruta`: tal como está escrita, con su `crate::` o su `super::`.
    Visitar {
        ruta: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        desde: String,
    },
    /// `use ruta;` o `use ruta as como;`, dentro del módulo `desde`.
    TarjetaDeVisita {
        ruta: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        como: Option<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        desde: String,
    },

    // -- Escena `insignias` -------------------------------------------------------------------
    /// `trait nombre`: lo que promete saber hacer quien la lleva.
    Insignia {
        nombre: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exige: Vec<Exigencia>,
        /// Los métodos que ya vienen hechos.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        regala: Vec<String>,
    },
    /// `impl insignia for a`
    Otorgar {
        insignia: String,
        a: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        metodos: Vec<String>,
    },
    /// Una función genérica pide la insignia a un tipo y, si la lleva, talla su copia del molde. Con la oferta colgada, las
    /// insignias son las que pida ella.
    Tallar {
        funcion: String,
        tipo: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        insignias: Vec<String>,
    },
    /// Un molde ajustable, como `fn mayor<T: PartialOrd>`, o un estante de `Box<dyn …>`: quién se puede presentar.
    Oferta {
        nombre: String,
        /// Tal como está escrita: lo que se lee en la tarjeta.
        firma: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pide: Vec<String>,
    },
    /// Alguien usa una habilidad: un tipo con insignia, un método suyo; un molde, algo como `>`, que tiene que prometer una de las
    /// insignias que pide.
    Trabajar {
        quien: String,
        con: String,
        /// En un molde, la insignia que promete `con`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        insignia: Option<String>,
    },
    /// Un tipo entra en un estante de `Box<dyn …>`.
    Contratar { en: String, a: String },

    // -- Escena `sellos` ----------------------------------------------------------------------
    /// El Escribano le pone un sello a la última firma declarada. 1: cada pase que entra, con su propio hilo. 2: si solo
    /// entra uno, la salida va con él. 3: si está `&self`, va con `self`.
    Sellar { regla: u8 },
    /// El cuerpo devuelve lo que entró por ese parámetro: tiene que llevar el mismo hilo que la salida.
    Salir { de: String },

    // -- Escenas `ensayos` y `maquina` --------------------------------------------------------
    /// Una prueba (`#[test]`): primero en marcha, sin `pasa`, y después verde o roja. `mensaje` son las líneas que se
    /// enseñan de lo que dice `cargo test`: `left: 0` y `right: 10`, o `panic message:` y `expected substring:`.
    Ensayo {
        nombre: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pasa: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mensaje: Option<String>,
    },
    /// La máquina del Escribano llega a una de sus cuatro paradas.
    Etapa { etapa: Etapa, texto: String },
}
json::variantes! {
    Op {
        Entrar { funcion, firma; argumentos }, Volver { valor, a, tipo; mutable, hilos, tubo },
        Entregar { valor, a }, AbrirAmbito, CerrarAmbito, Declarar { variable, tipo, valor, capacidad; mutable },
        Asignar { variable, valor }, Calcular { variable, operador, numero },
        Mover { de, a, mas; mutable }, Copiar { de, a; mutable },
        Clonar { de, a; mutable }, Prestar { de, a, tipo, elemento, tramo, motivo },
        Usar { variable }, Modificar { variable, nuevo, capacidad },
        Empujar { vec, valor, capacidad }, Insertar { mapa, clave, valor },
        Sacar { de, elemento, clave, a, tipo; mutable }, Recorrer { de, a, tipo, elemento },
        Llamar { variable; una_vez }, Imprimir { texto }, Decidir { condicion, resultado },
        Vuelta { numero }, Panico { mensaje, variable, elemento, tramo },
        Rechazar { codigo, mensaje, variable, elemento; relacionadas, tubo },
        DeclararFuncion { nombre; parametros, retorno },
        DeclararFormulario { nombre; campos, copia }, DeclararSelector { nombre, variantes; copia },
        Rampas { sobre, selector, puertas; forma }, SoltarFicha { valor, puerta },
        Cinta { de, estaciones }, Arrancar { con, en }, Pasar { pieza, pasos; sigue }, Recoger { resultado },
        Circuito { bucle, tipo; paradas }, Frenar { valor, a, etiqueta }, Saltar { etiqueta }, Acabar,
        Despacho { ruta, clase; publico }, Visitar { ruta; desde },
        TarjetaDeVisita { ruta, como; desde },
        Insignia { nombre; exige, regala }, Otorgar { insignia, a; metodos },
        Tallar { funcion, tipo; insignias }, Oferta { nombre, firma; pide },
        Trabajar { quien, con, insignia }, Contratar { en, a }, Sellar { regla }, Salir { de }, Ensayo { nombre, pasa, mensaje },
        Etapa { etapa, texto },
    }
}

/// Cómo se reparten las fichas: un `match`, con todas sus rampas, o una sola y, si acaso, un `else`. En las dos
/// últimas, la segunda puerta se escribe `"else"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum FormaRampas {
    #[default]
    Match,
    IfLet,
    LetElse,
}
json::nombres! { FormaRampas { Match, IfLet, LetElse } }

impl FormaRampas {
    fn es_match(&self) -> bool {
        *self == FormaRampas::Match
    }

    /// Cómo se escribe en el código.
    pub fn escrita(self) -> &'static str {
        match self {
            FormaRampas::Match => "match",
            FormaRampas::IfLet => "if let",
            FormaRampas::LetElse => "let … else",
        }
    }
}

fn es_falso(valor: &bool) -> bool {
    !*valor
}

impl Op {
    /// La capacidad que escribe, si la escribe.
    pub(crate) fn capacidad(&self) -> Option<usize> {
        match self {
            Op::Declarar { capacidad, .. }
            | Op::Modificar { capacidad, .. }
            | Op::Empujar { capacidad, .. } => *capacidad,
            _ => None,
        }
    }

    /// Los nombres que la operación da por escritos en su línea de código.
    ///
    /// De `ficha.dueno` salen `ficha` y `dueno`. Los parámetros de `entrar` y quien recibe lo que
    /// devuelven `volver`, `entregar` y `frenar` no están: se escriben en otra línea, la de la firma, la
    /// de la llamada y la del `loop`.
    pub fn variables(&self) -> Vec<&str> {
        let mut sitios: Vec<&str> = Vec::new();
        match self {
            Op::Entrar {
                funcion,
                argumentos,
                ..
            } => {
                sitios.push(funcion);
                for argumento in argumentos {
                    argumento.valor.variables(&mut sitios);
                }
            }
            Op::Volver {
                valor: Some(valor), ..
            }
            | Op::Entregar {
                valor: Some(valor), ..
            }
            | Op::Frenar {
                valor: Some(valor), ..
            } => valor.variables(&mut sitios),
            Op::Declarar {
                variable, valor, ..
            } => {
                sitios.push(variable);
                if let Some(valor) = valor {
                    valor.variables(&mut sitios);
                }
            }
            Op::Asignar { variable, valor } => {
                sitios.push(variable);
                valor.variables(&mut sitios);
            }
            Op::Salir { de: variable }
            | Op::Usar { variable }
            | Op::Calcular { variable, .. }
            | Op::Modificar { variable, .. }
            | Op::Llamar { variable, .. }
            | Op::Rechazar {
                variable: Some(variable),
                ..
            } => sitios.push(variable),
            Op::Mover { de, a, mas, .. } => {
                sitios.extend([de.as_str(), a]);
                sitios.extend(mas.as_deref());
            }
            Op::Copiar { de, a, .. } | Op::Clonar { de, a, .. } => {
                sitios.extend([de.as_str(), a]);
            }
            Op::Prestar { de, a, .. } | Op::Sacar { de, a, .. } => {
                sitios.push(de);
                sitios.extend(a.as_deref());
            }
            Op::Recorrer { de, a, .. } => sitios.extend([de.as_str(), a]),
            Op::Empujar { vec, valor, .. } => {
                sitios.push(vec);
                valor.variables(&mut sitios);
            }
            Op::Insertar { mapa, clave, valor } => {
                sitios.push(mapa);
                clave.variables(&mut sitios);
                valor.variables(&mut sitios);
            }
            Op::DeclararFuncion { nombre, .. }
            | Op::DeclararFormulario { nombre, .. }
            | Op::DeclararSelector { nombre, .. } => sitios.push(nombre),
            _ => {}
        }
        sitios.into_iter().flat_map(nombres_de).collect()
    }
}

/// Los nombres de un sitio: `*ficha.dueno` → `ficha` y `dueno`; `par.0[2]` → `par`.
fn nombres_de(sitio: &str) -> impl Iterator<Item = &str> {
    sitio
        .split(['.', '[', ']', '*'])
        .filter(|parte| !parte.is_empty() && !parte.starts_with(|c: char| c.is_ascii_digit()))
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
    fn los_textos_se_escriben_como_los_escribe_rust() {
        for texto in [
            "",
            "oro",
            "¡Año 1!",
            "dos\nlíneas",
            "\"a\" y 'b'",
            "C:\\caja\t\r\0",
        ] {
            assert_eq!(entre('"', texto), format!("{texto:?}"));
        }
        for letra in ['a', 'ñ', '\'', '"', '\\', '\n'] {
            assert_eq!(Valor::Caracter(letra).codigo(), format!("{letra:?}"));
        }
        assert_eq!(Valor::Lista(vec![3, -1]).codigo(), "vec![3, -1]");
        assert_eq!(Valor::Lista(vec![]).codigo(), "vec![]");
    }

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
                capacidad: None,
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
