//! Los tipos **fuente** del contenido: el TOML tal cual lo escribe quien hace retos (plan 6.6).
//!
//! Por qué viven aquí, en `xtask`, y no en `nucleo`: el plan separa tres representaciones (6.6.9).
//! La **fuente** (`RetoFuente`) solo la lee `xtask`, en nativo, y rechaza los campos desconocidos.
//! El **compilado** (`Reto`, con los marcadores resueltos y los resultados precalculados) es el que
//! viaja en el JSON y vive en `nucleo` (tarea NR02). Así `nucleo`, que va a la web en WASM, no carga
//! con `toml` ni con `schemars`, y el formato del autor puede tener comodidades (dos formas de
//! escribir las pistas, valores por defecto) que el núcleo no necesita conocer.
//!
//! Los comentarios `///` de cada campo no son solo para quien lee Rust: `schemars` los copia al
//! esquema JSON y VS Code los enseña al pasar el ratón por el campo en el TOML.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Formatos de los identificadores (plan 6.6.2). Los usan el esquema y el validador. Van con `[0-9]`
/// y no con `\d`, que en Rust y en JavaScript con la bandera `u` admite cifras de cualquier alfabeto.
///
/// Un reto es `R05.51` (va en `retos/`) o `J05` y `J05m`: el de escribir y el montaje de la caja del
/// distrito (van en `caja-distrito/`). En el Banco Central, `PF1` y `PF1m` son los de una fase, y `PF1.2`,
/// uno de sus pasos. `PL05.1` es una plantilla (va en `plantillas/`) y `PL05.1~2`, la segunda de sus
/// variantes.
pub const PATRON_RETO: &str = r"^(R[0-9]{2}\.[0-9]{1,3}[a-z]?|J[0-9]{2}m?|PF[1-6](m|\.[0-9]{1,2})?|PL[0-9]{2}\.[0-9]{1,3}(~[0-9]{1,2})?)$";
pub const PATRON_CONCEPTO: &str = r"^C[0-9]{2}\.[0-9]{1,2}$";
pub const PATRON_GUION: &str = r"^G[0-9]{2}-[a-z0-9]+(-[a-z0-9]+)*$";
pub const PATRON_SLUG: &str = r"^[a-z0-9]+(-[a-z0-9]+)*$";
pub const PATRON_LIBRO: &str = r"^[0-9]{1,2}(\.[0-9]{1,2})?$";
pub const PATRON_DISTRITO: &str = r"^([0-9]{2}-[a-z0-9]+(-[a-z0-9]+)*|banco-central)$";
/// Un archivo más del programa: `src/tienda.rs`. O uno que el programa lee, `radio.txt`. O el `Cargo.toml`
/// del paquete, que solo se enseña.
pub const PATRON_ARCHIVO: &str = r"^(src/[a-z][a-z0-9_]*\.rs|[a-z][a-z0-9_]*\.txt|Cargo\.toml)$";
/// El archivo de un reto que se prueba con `cargo test`: el programa, la biblioteca o uno de `tests/`.
pub const PATRON_RUTA_DE_PRUEBAS: &str = r"^(src/(main|lib)|tests/[a-z][a-z0-9_]*)\.rs$";
/// Lo que describe el paquete. `rustc` no lo lee: aquí se compila sin Cargo.
pub const MANIFIESTO: &str = "Cargo.toml";
/// La insignia de terminar un distrito: `una_llave_un_dueno`.
pub const PATRON_INSIGNIA: &str = r"^[a-z0-9]+(_[a-z0-9]+)*$";
/// Una etapa del juego de terminal, un archivo de `examples/`: `etapa07_struct_caja`.
pub const PATRON_ETAPA: &str = r"^etapa[0-9]{2}_[a-z0-9_]+$";
/// `E0382`, el nombre de un *lint* (`arithmetic_overflow`, `unused_variables`) o `sintaxis`.
pub const PATRON_CODIGO_ERROR: &str = r"^(E[0-9]{4}|[a-z][a-z0-9_]*)$";
/// Identificador de un hueco, una zona o un brazo: `@@cuerpo@@`, `@@firma:String@@`.
pub const PATRON_MARCADOR: &str = r"^[a-z][a-z0-9_]*$";

fn si() -> bool {
    true
}

fn es_falso(valor: &bool) -> bool {
    !valor
}

fn es_cero(valor: &i32) -> bool {
    *valor == 0
}

fn uno() -> u32 {
    1
}

// ---------------------------------------------------------------------------------------------
// La cabecera común (6.6.6)
// ---------------------------------------------------------------------------------------------

/// Un reto de Revientacajas (una variante de una ranura). Un archivo TOML por reto, en
/// `contenido/distritos/<distrito>/retos/<id>-<slug>.toml`. Plan maestro 6.6.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Reto de Revientacajas")]
pub struct RetoFuente {
    /// Identificador inmutable: `R` + capítulo del temario + número (`R05.51`), o `J05` y `J05m` en
    /// la caja del distrito (`PF1`, `PF1m` y `PF1.2` en el Banco Central). Si el reto cambia de significado, se retira y se crea otro con número
    /// nuevo.
    #[schemars(regex(pattern = PATRON_RETO))]
    pub id: String,
    /// El tipo de reto. Exige la tabla con su mismo nombre (`tipo = "hueco"` → `[hueco]`) y
    /// ninguna otra tabla de tipo.
    pub tipo: TipoReto,
    /// Título de frase, de 3 a 48 caracteres, sin punto final.
    #[schemars(length(min = 3, max = 48))]
    pub titulo: String,
    /// `N1` (reconocer), `N2` (aplicar), `N3` (analizar) o `J` (caja del distrito).
    pub nivel: Nivel,
    /// De 1 a 3 llaves. La primera es la principal, la de la ranura; las demás, secundarias.
    #[schemars(length(min = 1, max = 3), inner(regex(pattern = PATRON_CONCEPTO)))]
    pub conceptos: Vec<String>,
    /// Dónde se juega. Si no se escribe, en las dos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plataformas: Option<Vec<Plataforma>>,
    /// `borrador`, `revisado` (alguien lo ha jugado), `publicado` o `retirado`.
    pub estado: Estado,
    /// Se sube cuando cambia algo que afecta a la respuesta.
    #[serde(default = "uno")]
    #[schemars(range(min = 1))]
    pub revision: u32,
    /// Quién plantea el reto. `palanca` marca un «desastre del Palanca». Por defecto, `jefe`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personaje: Option<Personaje>,
    /// En minúsculas y con guiones. El juego mira cuatro: `none-sin-unwrap`, `desastre-palanca` y
    /// `prueba-propia` cuentan para sus insignias, y `rareza` lo mete en los golpes del día.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_SLUG)))]
    pub etiquetas: Vec<String>,
    /// La pregunta, en Markdown en línea, de hasta 280 caracteres. Termina en `?` o en `:`.
    #[schemars(length(min = 1, max = 280))]
    pub enunciado: String,
    /// La misma pregunta para «Lectura fácil»: frases de 20 palabras como mucho, una idea en cada una, y todo el
    /// `código` de la normal. Solo si la normal no lo cumple ya.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 280))]
    pub enunciado_facil: Option<String>,
    /// El programa completo (`src/main.rs`) entre `'''`. Marcadores `@@id@@` solo en los tipos
    /// que los usan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codigo: Option<String>,
    /// Archivos adicionales del programa (`ruta = "src/tienda.rs"`).
    #[serde(default)]
    pub archivo: Vec<ArchivoExtra>,
    /// El guion de la lámina, que usa este mismo código byte a byte: `G05-mover-string`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_GUION))]
    pub guion: Option<String>,
    /// Sección del Libro: `4.1`. La URL la pone `libro.toml`, nunca el reto.
    #[schemars(regex(pattern = PATRON_LIBRO))]
    pub libro: String,
    /// El porqué, en Markdown, de hasta 900 caracteres. Se enseña siempre, con acierto o fallo.
    #[schemars(length(min = 1, max = 900))]
    pub explicacion: String,
    /// El mismo porqué para «Lectura fácil», con las reglas de `enunciado_facil`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 900))]
    pub explicacion_facil: Option<String>,
    /// Segundos que se calcula que tarda. Lo usan las estadísticas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tiempo_estimado: Option<u32>,
    /// Lo que dirá `rustc` del código. `cargo xtask contenido --verificar` lo comprueba.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verificacion: Option<Verificacion>,
    /// La escalera del Tuerto: exactamente 3 pistas, en orden: estetoscopio, rayos X y chuleta.
    #[schemars(length(min = 3, max = 3))]
    pub pistas: Vec<Pista>,
    /// La pregunta del porqué tras acertar un reto de elegir: tres razones, una correcta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub porque: Option<Porque>,
    /// Lo que dice el Escribano de este programa, si la traducción general se queda corta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escribano: Option<NotasDelEscribano>,

    // Solo en `plantillas/`.
    /// Los valores de cada `{{parametro}}`: `palabra = ["año", "ganzúa"]`. Sale una variante por
    /// posición, así que las listas miden lo mismo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parametros: Option<BTreeMap<String, Vec<String>>>,
    /// `true`: una variante por cada combinación de valores, 24 como mucho.
    #[serde(default, skip_serializing_if = "es_falso")]
    pub combinar: bool,
    /// `ejecucion`: lo que imprime cada variante lo dice `rustc`, y no quien la escribe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salida_de: Option<SalidaDe>,

    // Las tablas de cada tipo. Exactamente una, la que dice `tipo`.
    /// Lo propio de `tipo = "opcion_multiple"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opcion_multiple: Option<OpcionMultiple>,
    /// Lo propio de `tipo = "predecir_salida"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predecir_salida: Option<PredecirSalida>,
    /// Lo propio de `tipo = "compila"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compila: Option<Compila>,
    /// Lo propio de `tipo = "hueco"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hueco: Option<Hueco>,
    /// Lo propio de `tipo = "ordenar"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordenar: Option<Ordenar>,
    /// Lo propio de `tipo = "arreglar"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arreglar: Option<Arreglar>,
    /// Lo propio de `tipo = "elegir_tipo"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elegir_tipo: Option<ElegirTipo>,
    /// Lo propio de `tipo = "encontrar_bug"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encontrar_bug: Option<EncontrarBug>,
    /// Lo propio de `tipo = "completar_match"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completar_match: Option<CompletarMatch>,
    /// Lo propio de `tipo = "traza"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traza: Option<Traza>,
    /// Lo propio de `tipo = "leer_ficha"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leer_ficha: Option<LeerFicha>,
    /// Lo propio de `tipo = "senalar"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub senalar: Option<Senalar>,
    /// Lo propio de `tipo = "escribir"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escribir: Option<Escribir>,
    /// Lo propio de `tipo = "encargo"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encargo: Option<Encargo>,
    /// Lo propio de `tipo = "montaje"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub montaje: Option<Montaje>,
}

/// Los 14 tipos del temario y el montaje de la caja del distrito (6.6.7).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum TipoReto {
    OpcionMultiple,
    PredecirSalida,
    Compila,
    Hueco,
    Ordenar,
    Arreglar,
    ElegirTipo,
    EncontrarBug,
    CompletarMatch,
    Traza,
    LeerFicha,
    Senalar,
    Escribir,
    Encargo,
    Montaje,
}

impl TipoReto {
    pub const TODOS: [TipoReto; 15] = [
        TipoReto::OpcionMultiple,
        TipoReto::PredecirSalida,
        TipoReto::Compila,
        TipoReto::Hueco,
        TipoReto::Ordenar,
        TipoReto::Arreglar,
        TipoReto::ElegirTipo,
        TipoReto::EncontrarBug,
        TipoReto::CompletarMatch,
        TipoReto::Traza,
        TipoReto::LeerFicha,
        TipoReto::Senalar,
        TipoReto::Escribir,
        TipoReto::Encargo,
        TipoReto::Montaje,
    ];

    /// El nombre tal cual se escribe en el TOML, que es también el nombre de su tabla.
    pub fn nombre(self) -> &'static str {
        match self {
            TipoReto::OpcionMultiple => "opcion_multiple",
            TipoReto::PredecirSalida => "predecir_salida",
            TipoReto::Compila => "compila",
            TipoReto::Hueco => "hueco",
            TipoReto::Ordenar => "ordenar",
            TipoReto::Arreglar => "arreglar",
            TipoReto::ElegirTipo => "elegir_tipo",
            TipoReto::EncontrarBug => "encontrar_bug",
            TipoReto::CompletarMatch => "completar_match",
            TipoReto::Traza => "traza",
            TipoReto::LeerFicha => "leer_ficha",
            TipoReto::Senalar => "senalar",
            TipoReto::Escribir => "escribir",
            TipoReto::Encargo => "encargo",
            TipoReto::Montaje => "montaje",
        }
    }

    /// ¿Lleva `codigo` en la cabecera? (6.6.8). `None`: depende (señalar sin código no tiene
    /// sentido, pero `elegir_tipo` en modo `firma` sí lo usa).
    pub fn pide_codigo(self) -> Option<bool> {
        match self {
            TipoReto::ElegirTipo => None,
            TipoReto::LeerFicha | TipoReto::Escribir | TipoReto::Encargo | TipoReto::Montaje => {
                Some(false)
            }
            _ => Some(true),
        }
    }

    /// ¿Lleva `[verificacion]`? `None`: según el caso (`senalar` la hereda de su guion si lo
    /// tiene; si declara líneas, la necesita).
    pub fn pide_verificacion(self) -> Option<bool> {
        match self {
            TipoReto::ElegirTipo | TipoReto::Traza | TipoReto::LeerFicha | TipoReto::Encargo => {
                Some(false)
            }
            TipoReto::Senalar => None,
            _ => Some(true),
        }
    }

    /// ¿Es un reto «de elegir», con pregunta del porqué? (sistemas §3.8 y canon d.4). Para
    /// `predecir_salida`, solo en modo `elegir`.
    pub fn es_de_elegir(self) -> bool {
        matches!(
            self,
            TipoReto::OpcionMultiple | TipoReto::ElegirTipo | TipoReto::Senalar
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Nivel {
    N1,
    N2,
    N3,
    J,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Plataforma {
    Web,
    Escritorio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Borrador,
    Revisado,
    Publicado,
    Retirado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Personaje {
    Jefe,
    Reme,
    Tuerto,
    Palanca,
    Montero,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SalidaDe {
    Ejecucion,
}

/// Anotaciones propias de un reto. Cada una sustituye a la que `rustc` pone en esa línea.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotasDelEscribano {
    #[schemars(length(min = 1))]
    pub anotaciones: Vec<Anotacion>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Anotacion {
    /// Una línea en la que `rustc` pone una marca.
    #[schemars(range(min = 1))]
    pub linea: u32,
    /// Lo que se lee al margen, en Markdown en línea, hasta 120 caracteres: «Aquí `botin` entrega la llave
    /// al taller `guardar`.»
    #[schemars(length(min = 1, max = 120))]
    pub texto: String,
}

/// Un archivo más del programa, junto a `src/main.rs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArchivoExtra {
    /// Ruta dentro del proyecto: `src/tienda.rs`. Con `src/lib.rs`, el programa se parte en una
    /// biblioteca y un binario, como hace Cargo. `radio.txt` lo lee el programa al ejecutarse.
    /// `Cargo.toml` solo se enseña: no se compila.
    #[schemars(regex(pattern = PATRON_ARCHIVO))]
    pub ruta: String,
    /// El contenido del archivo, entre `'''`. En un reto de escribir, como lo hizo el Jefe.
    #[serde(default)]
    pub contenido: String,
    /// En vez de `contenido`: el reto de escribir del mismo distrito en el que se hizo este archivo
    /// (`PF1`). Se copia de allí, y así no hay dos versiones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_RETO))]
    pub de: Option<String>,
    /// Solo en los retos de escribir: con qué se empieza. Si no se escribe, el archivo ya viene hecho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plantilla: Option<String>,
    /// Solo en `src/lib.rs`: el nombre con el que se usa (`banco` para `use banco::Caja;`). Si no se
    /// escribe, `golpe`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_MARCADOR))]
    pub biblioteca: Option<String>,
}

impl ArchivoExtra {
    /// ¿Se compila? `Cargo.toml` y los `.txt`, no.
    pub fn es_codigo(&self) -> bool {
        self.ruta.ends_with(".rs")
    }

    /// ¿Lo lee el programa al ejecutarse?
    pub fn es_de_datos(&self) -> bool {
        self.ruta.ends_with(".txt")
    }
}

// ---------------------------------------------------------------------------------------------
// [verificacion]: lo que dirá rustc
// ---------------------------------------------------------------------------------------------

/// Lo que dirá `rustc` del código. Es la afirmación central del reto.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Verificacion {
    /// Qué pasa de verdad al compilar y ejecutar.
    pub resultado: Resultado,
    /// Si `no_compila`: el conjunto exacto de errores, ni falta ni sobra ninguno.
    #[serde(default)]
    pub errores: Vec<ErrorEsperado>,
    /// Conjunto exacto de avisos (nombres de *lint*: `unused_variables`). Por defecto, ninguno.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_CODIGO_ERROR)))]
    pub avisos: Vec<String>,
    /// Si `compila` o `panico`: la salida exacta, entre `'''`. En `panico`, lo impreso antes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salida: Option<String>,
    /// Si `panico`: la línea de `panicked at src/main.rs:L:C` y el mensaje.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panico: Option<PanicoEsperado>,
    /// Lo que se escribe por la entrada estándar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrada: Option<String>,
    /// Argumentos de la línea de órdenes.
    #[serde(default)]
    pub argumentos: Vec<String>,
    /// Las variables de entorno con las que se ejecuta: `{ IGNORAR_MAYUSCULAS = "1" }`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entorno: BTreeMap<String, String>,
    /// Con qué código termina, si no es 0: el de `process::exit(1)`.
    #[serde(default, skip_serializing_if = "es_cero")]
    pub codigo_de_salida: i32,
    /// El programa se prueba con `cargo test` en vez de ejecutarse. `salida` es lo que dice: una línea
    /// `test pruebas::suma ... ok` (o `FAILED`) por prueba, por orden alfabético, y con `detalle` también
    /// el mensaje de cada una que falla.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pruebas: Option<Pruebas>,
    /// Con `pruebas`: dónde está el `codigo`. Si no se dice, `src/main.rs` si tiene `main` y, si no,
    /// `src/lib.rs`. Para las de integración, `tests/robo.rs` y un `[[archivo]]` con `src/lib.rs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_RUTA_DE_PRUEBAS))]
    pub ruta: Option<String>,
    /// Con `pruebas`: lo que dice `cargo test` se enseña ya con la pregunta, debajo del código.
    #[serde(default, skip_serializing_if = "es_falso")]
    pub se_ve: bool,
    /// Si es `true` (lo normal), se ejecuta 3 veces y la salida tiene que ser la misma.
    #[serde(default = "si")]
    pub determinista: bool,
    /// Si es `true` (lo normal), el código tiene el formato de `rustfmt` con `max_width = 72`.
    #[serde(default = "si")]
    pub rustfmt: bool,
    /// Si `rustfmt = false`: por qué. «El reto trata del punto y coma que falta».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo_formato: Option<String>,
}

/// Cuánto se cuenta de lo que dice `cargo test`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Pruebas {
    /// Solo qué pruebas pasan y cuáles no.
    Lista,
    /// También el mensaje de las que fallan, con su `left` y su `right`.
    Detalle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Resultado {
    Compila,
    NoCompila,
    Panico,
    PruebasPasan,
    PruebasFallan,
}

impl Resultado {
    pub fn nombre(self) -> &'static str {
        match self {
            Resultado::Compila => "compila",
            Resultado::NoCompila => "no_compila",
            Resultado::Panico => "panico",
            Resultado::PruebasPasan => "pruebas_pasan",
            Resultado::PruebasFallan => "pruebas_fallan",
        }
    }
}

/// Un error que da `rustc`: su código y la línea de la marca `^^^` principal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErrorEsperado {
    /// `E0382`, el nombre de un *lint* que deniega (`arithmetic_overflow`) o `sintaxis`.
    #[schemars(regex(pattern = PATRON_CODIGO_ERROR))]
    pub codigo: String,
    /// La línea de la marca `^^^` principal, desde 1.
    #[schemars(range(min = 1))]
    pub linea: u32,
}

/// Dónde entra en pánico y con qué mensaje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PanicoEsperado {
    #[schemars(range(min = 1))]
    pub linea: u32,
    /// El mensaje de la inspectora, tal cual: `index out of bounds: the len is 3 but the index is 3`.
    pub mensaje: String,
}

/// Lo que declara una respuesta incorrecta conocida sobre lo que pasa con ella. Todo opcional:
/// si no se declara nada, la verificación solo exige que de verdad sea incorrecta.
#[derive(Debug, Clone, Default)]
pub struct Declarado {
    pub resultado: Option<Resultado>,
    pub errores: Vec<ErrorEsperado>,
    pub avisos: Option<Vec<String>>,
    pub salida: Option<String>,
    pub panico: Option<PanicoEsperado>,
}

impl Verificacion {
    pub fn declarado(&self) -> Declarado {
        Declarado {
            resultado: Some(self.resultado),
            errores: self.errores.clone(),
            avisos: Some(self.avisos.clone()),
            salida: self.salida.clone(),
            panico: self.panico.clone(),
        }
    }
}

/// Repite en cada tabla de respuesta incorrecta los campos opcionales de lo que pasa con ella. Va
/// con una macro porque `serde` no deja combinar `flatten` con `deny_unknown_fields`.
macro_rules! con_declarado {
    ($(#[$meta:meta])* pub struct $nombre:ident { $($(#[$campo_meta:meta])* pub $campo:ident : $tipo:ty,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $nombre {
            $($(#[$campo_meta])* pub $campo: $tipo,)*
            /// Qué pasa con esta respuesta: `compila`, `no_compila` o `panico`.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub resultado: Option<Resultado>,
            /// Si `no_compila`: los errores exactos que da.
            #[serde(default)]
            pub errores: Vec<ErrorEsperado>,
            /// Los avisos exactos que da, si se quieren declarar.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub avisos: Option<Vec<String>>,
            /// Lo que imprime, si compila.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub salida: Option<String>,
            /// Si `panico`: dónde y con qué mensaje.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub panico: Option<PanicoEsperado>,
        }

        impl $nombre {
            pub fn declarado(&self) -> Declarado {
                Declarado {
                    resultado: self.resultado,
                    errores: self.errores.clone(),
                    avisos: self.avisos.clone(),
                    salida: self.salida.clone(),
                    panico: self.panico.clone(),
                }
            }
        }
    };
}

// ---------------------------------------------------------------------------------------------
// [[pistas]] y [porque]
// ---------------------------------------------------------------------------------------------

/// Un peldaño de la escalera del Tuerto (canon d.5).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pista {
    /// `estetoscopio` (1), `rayos_x` (2) o `chuleta` (3), en ese orden.
    pub herramienta: Herramienta,
    /// Markdown en línea, hasta 200 caracteres. Nunca la respuesta.
    #[schemars(length(min = 1, max = 200))]
    pub texto: String,
    /// Solo en `rayos_x`: las líneas que se resaltan.
    #[serde(default)]
    pub lineas: Vec<u32>,
    /// Solo en `rayos_x` y con `guion`: el paso de la lámina que se abre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paso_guion: Option<u32>,
    /// Solo en `chuleta`: un programa parecido, no igual, que se compila y ejecuta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codigo: Option<String>,
    /// Solo en `chuleta` y obligatoria si hay `codigo`: lo que imprime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salida: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Herramienta {
    Estetoscopio,
    RayosX,
    Chuleta,
}

impl Herramienta {
    pub fn nombre(self) -> &'static str {
        match self {
            Herramienta::Estetoscopio => "estetoscopio",
            Herramienta::RayosX => "rayos_x",
            Herramienta::Chuleta => "chuleta",
        }
    }
}

/// La pregunta del porqué (sistemas §3.8; forma fijada en el *spike* S5). Tras acertar, el
/// Escribano dice «Conforme. Dígame por qué.» y enseña estas tres razones barajadas.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Porque {
    /// Exactamente 3 razones: la buena (`correcta = true`) y dos malentendidos.
    #[schemars(length(min = 3, max = 3))]
    pub razones: Vec<Razon>,
}

/// Una razón de la pregunta del porqué.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Razon {
    /// Una frase en Markdown en línea, de hasta 120 caracteres. La correcta es también la frase
    /// que se enseña si el jugador elige otra («encaja con dudas»).
    #[schemars(length(min = 1, max = 120))]
    pub texto: String,
    /// `true` en la buena, y solo en una.
    #[serde(default)]
    pub correcta: bool,
    /// En las dos incorrectas: el malentendido que delata (va al Cuaderno, «ideas a revisar»).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: Option<String>,
}

// ---------------------------------------------------------------------------------------------
// Las tablas de cada tipo (6.6.8)
// ---------------------------------------------------------------------------------------------

/// T01. Opción múltiple.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpcionMultiple {
    /// `true`: casillas; solo puntúa si se marcan todas las correctas y ninguna más.
    #[serde(default)]
    pub varias: bool,
    /// `true` para opciones con orden natural; si no, el núcleo las baraja.
    #[serde(default)]
    pub orden_fijo: bool,
    /// 3 o 4 opciones, de longitudes parecidas.
    #[schemars(length(min = 3, max = 4))]
    pub opciones: Vec<Opcion>,
}

/// Una opción de T01.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Opcion {
    /// Markdown en línea, hasta 90 caracteres.
    #[schemars(length(min = 1, max = 90))]
    pub texto: String,
    #[serde(default)]
    pub correcta: bool,
    /// En la correcta: la frase al acertar (hasta 160 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub al_acertar: Option<String>,
    /// En las incorrectas: el malentendido que ataca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: Option<String>,
    /// En las incorrectas: «por qué tentaba tu opción» (hasta 280 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
}

/// T02. Predecir la salida.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PredecirSalida {
    /// `elegir` (N1, entre candidatas) o `escribir` (N2 y N3).
    pub modo: ModoSalida,
    /// En `elegir`: 2 o 3 salidas equivocadas, cada una con su malentendido.
    #[serde(default)]
    pub candidatas: Vec<SalidaConocida>,
    /// Salidas escritas típicas, con su propio `feedback`.
    #[serde(default)]
    pub conocidas: Vec<SalidaConocida>,
    /// `true` cuando importan los espacios (formato con `{:>5}`).
    #[serde(default)]
    pub mostrar_espacios: bool,
    /// En `escribir`, si el programa entra en pánico: 2 o 3 mensajes equivocados. Quien marca que se detiene
    /// elige con cuál, entre estos y el de `verificacion.panico`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mensajes: Vec<MensajeEquivocado>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModoSalida {
    Escribir,
    Elegir,
}

/// Un mensaje de pánico que tienta, y no es el del programa.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MensajeEquivocado {
    /// Tal como saldría en la terminal, sin el «panicked at».
    pub texto: String,
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: String,
    pub feedback: String,
}

/// Una salida equivocada conocida.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SalidaConocida {
    pub salida: String,
    /// `true`: después de imprimir eso, el programa se detiene con un error.
    #[serde(default)]
    pub panico: bool,
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: String,
    pub feedback: String,
}

/// T03. ¿Compila?
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Compila {
    /// En N3: el jugador toca además la línea de la marca `^^^`. Ponlo también en los que compilan:
    /// si no, la pregunta delataría la respuesta.
    #[serde(default)]
    pub pide_linea: bool,
    /// Lo que se ofrece a quien dice «No compila»: 3 o 4 motivos en lenguaje llano. Uno es `correcto`
    /// si no compila; si compila, ninguno.
    #[serde(default)]
    #[schemars(length(min = 3, max = 4))]
    pub motivos: Vec<Motivo>,
    /// Lo que se ofrece a quien dice «Compila»: 2 o 3 salidas. Una es `correcta` si compila; si no
    /// compila, ninguna.
    #[serde(default)]
    #[schemars(length(min = 2, max = 3))]
    pub salidas: Vec<SalidaOfrecida>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Motivo {
    pub texto: String,
    #[serde(default)]
    pub correcto: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SalidaOfrecida {
    pub salida: String,
    /// `true`: después de imprimir eso, el programa se detiene con un error.
    #[serde(default)]
    pub panico: bool,
    /// Solo si el programa compila: la salida real.
    #[serde(default)]
    pub correcta: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
}

/// T04. Rellenar el hueco.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hueco {
    /// `escribir` o `fichas` (N1, y en móvil si el jugador lo elige).
    pub modo: ModoHueco,
    /// En `fichas`: todas las aceptadas y 1 o 2 trampas (que estén en `incorrectas`).
    #[serde(default)]
    pub fichas: Vec<String>,
    /// `true`: los huecos se juzgan juntos con `[[hueco.soluciones]]`.
    #[serde(default)]
    pub enlazados: bool,
    /// De 1 a 3 huecos, uno por marcador `@@id@@`, en el orden en que aparecen.
    #[schemars(length(min = 1, max = 3))]
    pub huecos: Vec<HuecoDef>,
    #[serde(default)]
    pub soluciones: Vec<Solucion>,
    #[serde(default)]
    pub combinaciones_incorrectas: Vec<CombinacionIncorrecta>,
}

impl Hueco {
    /// ¿Dice el reto que esta respuesta vale? `valores` lleva un texto por hueco.
    pub fn acepta(&self, valores: &BTreeMap<String, String>) -> bool {
        let en = |id: &str| valores.get(id).map(String::as_str);
        if self.enlazados {
            self.soluciones.iter().any(|s| {
                let mut pares = self.huecos.iter().zip(&s.valores);
                pares.all(|(h, valor)| en(&h.id) == Some(valor))
            })
        } else {
            self.huecos
                .iter()
                .all(|h| h.aceptadas.iter().any(|a| en(&h.id) == Some(&a.texto)))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModoHueco {
    Escribir,
    Fichas,
}

/// Un hueco `@@id@@` del código.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HuecoDef {
    /// El del marcador: `@@cuerpo@@` → `cuerpo`.
    #[schemars(regex(pattern = PATRON_MARCADOR))]
    pub id: String,
    /// Caracteres visibles de la caja (por defecto, la canónica + 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancho: Option<u32>,
    /// La primera es la canónica: con ella se compila el código para `[verificacion]`.
    #[serde(default)]
    pub aceptadas: Vec<Aceptada>,
    #[serde(default)]
    pub incorrectas: Vec<IncorrectaHueco>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Aceptada {
    pub texto: String,
    /// Si es válida pero no la ideal: qué sería mejor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota: Option<String>,
}

con_declarado! {
    /// Una respuesta incorrecta conocida de un hueco.
    pub struct IncorrectaHueco {
        pub texto: String,
        #[schemars(regex(pattern = PATRON_SLUG))]
        pub malentendido: String,
        pub feedback: String,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Solucion {
    /// Un texto por hueco, en orden.
    pub valores: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota: Option<String>,
}

con_declarado! {
    /// Una combinación de huecos enlazados que no vale.
    pub struct CombinacionIncorrecta {
        pub valores: Vec<String>,
        #[schemars(regex(pattern = PATRON_SLUG))]
        pub malentendido: String,
        pub feedback: String,
    }
}

/// T05. Ordenar líneas.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ordenar {
    /// Líneas que se muestran ya colocadas (normalmente la primera y la última).
    #[serde(default)]
    pub fijas: Vec<u32>,
    /// Grupos de líneas consecutivas cuyo orden entre sí da igual: `[[2, 3]]`.
    #[serde(default)]
    pub libres: Vec<Vec<u32>>,
    /// De 0 a 2 líneas casi correctas.
    #[serde(default)]
    #[schemars(length(max = 2))]
    pub trampas: Vec<Trampa>,
    /// `true` (con 6 fichas móviles como mucho): se prueban todas las permutaciones.
    #[serde(default)]
    pub exhaustivo: bool,
}

con_declarado! {
    /// Una línea trampa. La verificación la coloca en el sitio de `sustituye`.
    pub struct Trampa {
        pub texto: String,
        /// La línea del código a la que se parece.
        pub sustituye: u32,
        #[schemars(regex(pattern = PATRON_SLUG))]
        pub malentendido: String,
        pub feedback: String,
    }
}

/// T06. Arreglar el error.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arreglar {
    /// `editar` (zonas marcadas) o `elegir` (N2, con `[[arreglar.propuestas]]`).
    pub modo: ModoArreglar,
    /// Lo que debe imprimir cualquier arreglo aceptado.
    pub salida_esperada: String,
    /// `true`: en escritorio se edita todo y se juzga compilando.
    #[serde(default)]
    pub edicion_libre_escritorio: bool,
    /// Fichas que un arreglo no puede contener (`["clone"]`).
    #[serde(default)]
    pub prohibido: Vec<String>,
    #[serde(default)]
    pub arreglos: Vec<Arreglo>,
    #[serde(default)]
    pub incorrectos: Vec<ArregloIncorrecto>,
    #[serde(default)]
    pub propuestas: Vec<Propuesta>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModoArreglar {
    Editar,
    Elegir,
}

/// Un arreglo aceptado: qué texto va en cada zona `@@id:...@@`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arreglo {
    pub zonas: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota: Option<String>,
    /// Como mucho uno: el que se enseña primero.
    #[serde(default)]
    pub recomendado: bool,
}

con_declarado! {
    /// Un arreglo que no arregla.
    pub struct ArregloIncorrecto {
        pub zonas: BTreeMap<String, String>,
        #[schemars(regex(pattern = PATRON_SLUG))]
        pub malentendido: String,
        pub feedback: String,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Propuesta {
    pub zonas: BTreeMap<String, String>,
    #[serde(default)]
    pub correcta: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
}

/// T07. Elegir el tipo. El código lo genera el juego: una línea por fila.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElegirTipo {
    /// `tabla` (una fila por dato) o `firma` (capítulos avanzados).
    pub modo: ModoElegirTipo,
    /// De 3 a 8 tipos: los del desplegable.
    #[schemars(length(min = 3, max = 8))]
    pub opciones: Vec<String>,
    /// De 3 a 6 filas.
    #[schemars(length(min = 3, max = 6))]
    pub filas: Vec<FilaTipo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModoElegirTipo {
    Tabla,
    Firma,
}

/// Una fila de T07. Se compila `let variable: tipo = valor;` con cada opción.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilaTipo {
    /// Lo que ve el jugador: «Edad del Jefe».
    pub dato: String,
    /// El nombre de la variable, en `snake_case` y ASCII.
    #[schemars(regex(pattern = r"^[a-z][a-z0-9_]*$"))]
    pub variable: String,
    /// Un literal Rust de ejemplo: `65`, `'G'`, `12.5`.
    pub valor: String,
    /// El molde más ajustado.
    pub mejor: String,
    /// Compilan y son razonables: acierto con `nota_validos`.
    #[serde(default)]
    pub validos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota_validos: Option<String>,
    /// Compilan pero son mala idea: fallo con su malentendido.
    #[serde(default)]
    pub desaconsejados: Vec<Desaconsejado>,
    /// Lo que se explica de la fila si se falla.
    pub feedback_general: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Desaconsejado {
    pub tipo: String,
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: String,
    pub feedback: String,
}

/// T08. Encontrar el *bug*.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EncontrarBug {
    /// Lo que debería imprimir. Distinta de `verificacion.salida`.
    pub salida_esperada: String,
    /// Cualquiera de ellas cuenta como acierto del paso 1.
    #[schemars(length(min = 1))]
    pub lineas_culpables: Vec<u32>,
    /// `escribir` o `elegir`.
    pub modo_arreglo: ModoArregloBug,
    /// Cada arreglo sustituye la línea entera; tiene que dar `salida_esperada`.
    #[schemars(length(min = 1))]
    pub arreglos: Vec<ArregloLinea>,
    #[serde(default)]
    pub arreglos_incorrectos: Vec<ArregloLineaIncorrecto>,
    #[serde(default)]
    pub lineas_tentadoras: Vec<LineaTentadora>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModoArregloBug {
    Escribir,
    Elegir,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArregloLinea {
    pub linea: u32,
    /// La línea entera corregida, con su sangría.
    pub texto: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota: Option<String>,
}

con_declarado! {
    /// Un arreglo de línea que no arregla.
    pub struct ArregloLineaIncorrecto {
        pub linea: u32,
        pub texto: String,
        #[schemars(regex(pattern = PATRON_SLUG))]
        pub malentendido: String,
        pub feedback: String,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LineaTentadora {
    pub linea: u32,
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: String,
    pub feedback: String,
}

/// T09. Completar el `match`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompletarMatch {
    /// `paleta` (se elige entre fichas) o `escribir`.
    pub modo: ModoMatch,
    /// De 3 a 6 fichas; como mucho 216 combinaciones.
    #[schemars(length(min = 3, max = 6))]
    pub paleta: Vec<String>,
    /// Un brazo por marcador `@@id@@`.
    #[schemars(length(min = 1))]
    pub brazos: Vec<Brazo>,
    #[serde(default)]
    pub fichas: Vec<FichaIncorrecta>,
    /// Ficha → texto, para aceptadas con matiz.
    #[serde(default)]
    pub notas: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModoMatch {
    Paleta,
    Escribir,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Brazo {
    #[schemars(regex(pattern = PATRON_MARCADOR))]
    pub id: String,
    /// Las fichas de la paleta que valen en este brazo; la primera es la canónica.
    #[schemars(length(min = 1))]
    pub aceptadas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FichaIncorrecta {
    pub texto: String,
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub malentendido: String,
    pub feedback: String,
}

/// T10. Traza: la respuesta la calcula el motor de memoria a partir del guion.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Traza {
    pub columnas: Vec<String>,
    pub lineas: Vec<u32>,
    pub vocabulario: Vocabulario,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Vocabulario {
    Propiedad,
    Valores,
}

/// T11. Leer la ficha del Escribano: las respuestas salen de la instantánea del reto `de`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeerFicha {
    /// El reto cuya ficha se lee (uno que no compila).
    #[schemars(regex(pattern = PATRON_RETO))]
    pub de: String,
    #[schemars(length(min = 1))]
    pub preguntas: Vec<PreguntaFicha>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PreguntaFicha {
    pub tipo: TipoPregunta,
    /// Solo en `linea_de_etiqueta`: el texto de la etiqueta, tal cual en la ficha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etiqueta: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TipoPregunta {
    Codigo,
    LineaPrincipal,
    LineaDeEtiqueta,
    QueProponeHelp,
}

/// T12. Señalar: tocar la línea donde pasa algo.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Senalar {
    /// La pregunta concreta: «Toca la línea en la que `botin` entrega su llave.»
    pub pregunta: String,
    /// Preferente: un evento del guion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub de_guion: Option<EventoGuion>,
    /// Si no hay guion: las líneas que responden, declaradas y revisadas.
    #[serde(default)]
    pub lineas: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EventoGuion {
    /// El nombre de la operación del guion: `mover`, `prestar`, `clonar`, `copiar`, `usar`...
    pub evento: String,
    /// La variable a la que le pasa. En `mover`, `clonar`, `copiar` y `prestar`, la de origen.
    pub variable: String,
}

/// T13. Escribir código real.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Escribir {
    pub forma: FormaEscribir,
    /// «Con red» (paradas 0 a 4): se juzga contra `aceptados`.
    #[serde(default)]
    pub red: bool,
    #[serde(default)]
    pub firmas: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plantilla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solucion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tiempo_por_prueba_ms: Option<u32>,
    #[serde(default)]
    pub pruebas: Vec<PruebaEscribir>,
    /// Cuántas pruebas `#[test]` tiene que escribir quien juega, como poco.
    #[serde(default)]
    pub pruebas_propias: u8,
    /// Palabras de Rust que la solución no puede llevar: `["for", "while", "loop"]`. El enunciado tiene que decirlo.
    #[serde(default)]
    pub sin_palabras: Vec<String>,
    /// Se pueden añadir archivos propios (`mod pistas;`), como en el proyecto final.
    #[serde(default)]
    pub archivos_libres: bool,
    /// Lo que ve el programa en todas sus pruebas: archivos y variables de entorno.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacidades: Option<CapacidadesFuente>,
    /// Versiones con un fallo sutil. Con `funciones` y `programa`, las cazan las pruebas del reto; con
    /// `pruebas` y `cerradura`, las de quien juega.
    #[serde(default)]
    pub impostores: Vec<Impostor>,
    /// «Con red»: programas completos aceptados.
    #[serde(default)]
    pub aceptados: Vec<String>,
    /// «Con red»: nombres obligatorios.
    #[serde(default)]
    pub nombres: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub montaje: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FormaEscribir {
    /// Funciones sueltas: el `main` lo pone el arnés, con las pruebas.
    Funciones,
    /// Un programa con su `main`: se juzga por lo que escribe y por cómo termina.
    Programa,
    /// Solo las pruebas `#[test]`: el código ya está bien (`J15`).
    Pruebas,
    /// La cerradura del Banco Central: contesta a cada intento que le manda el juego (`PF6`).
    Cerradura,
}

/// Los archivos y las variables que ve un programa. Salen del reto, nunca del disco de quien juega.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapacidadesFuente {
    /// Nombre del archivo, sin carpetas, y su contenido.
    #[serde(default)]
    pub archivos: BTreeMap<String, String>,
    #[serde(default)]
    pub entorno: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PruebaEscribir {
    /// Lo que se ve, también de las ocultas: «Una mochila vacía no tiene herramientas».
    pub nombre: String,
    pub visible: bool,
    /// Con `funciones`: las llama y usa `comparar(obtenido, esperado)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codigo: Option<String>,
    /// Con `programa`: lo que se teclea.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrada: Option<String>,
    #[serde(default)]
    pub argumentos: Vec<String>,
    /// Archivos de esta prueba, además de los de `[escribir.capacidades]`.
    #[serde(default)]
    pub archivos: BTreeMap<String, String>,
    /// Variables de entorno de esta prueba, además de las de `[escribir.capacidades]`.
    #[serde(default)]
    pub entorno: BTreeMap<String, String>,
    /// Con `programa`: lo que tiene que escribir. Sin ella, da igual.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salida: Option<String>,
    /// Con `programa`: trozos que tienen que salir por la salida de error.
    #[serde(default)]
    pub errores_contienen: Vec<String>,
    #[serde(default)]
    pub codigo_de_salida: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Impostor {
    pub nombre: String,
    pub codigo: String,
}

/// T14. Encargo del taller (solo escritorio).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Encargo {
    /// La etapa de `examples/`: `etapa01_hola`.
    pub etapa: String,
    pub validacion: ValidacionEncargo,
    #[serde(default)]
    pub errores_minimos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texto: Option<String>,
    /// Con `salida_contiene`: lo que se teclea al comprobarlo. Si no se escribe, lo que haya tecleado
    /// quien juega.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrada: Option<String>,
    /// Con `pruebas`: cuántas hay que escribir, además de las que trae la etapa.
    #[serde(default)]
    pub pruebas_nuevas: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValidacionEncargo {
    Sabotaje,
    SalidaContiene,
    Pruebas,
    Manual,
}

/// La caja del distrito en la web: encadena retos sobre el mismo programa.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Montaje {
    /// El reto de escribir que se monta aquí: `J06`. No lo llevan `J00`, `J01` ni `J02`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_RETO))]
    pub de: Option<String>,
    /// El programa entero, entre `'''`.
    pub programa: String,
    /// De 3 a 6 retos, en orden. Cada uno, resuelto, tiene como `codigo` este mismo programa.
    #[schemars(length(min = 3, max = 6), inner(regex(pattern = PATRON_RETO)))]
    pub pasos: Vec<String>,
    /// La frase que invita a escribirlo de verdad en el taller.
    pub invitacion: String,
}
