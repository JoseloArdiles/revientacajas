//! El reto **compilado**: lo que viaja en el JSON de cada distrito.
//!
//! Tres diferencias con el TOML que escribe quien hace retos:
//!
//! - los marcadores `@@id@@` ya no están en el código: son posiciones ([`CodigoMarcado`]);
//! - cada respuesta conocida, buena o mala, lleva puesto lo que dijo `rustc` de ella
//!   ([`Conocida::dictamen`]), porque en la web no hay compilador;
//! - lo que solo sirve para comprobar el reto (la solución de «escribir», sus pruebas ocultas, los
//!   impostores) no está: quien abra el JSON no puede encontrarlo.
//!
//! **Rust que se ve aquí:** [`Conocida`] es un genérico. La misma nota sirve para un texto, para un
//! número de línea o para un arreglo entero: solo cambia el tipo de `valor` (parada 12). [`Cuerpo`]
//! es un `enum`: un reto es de un tipo y solo de uno (parada 8).

use serde::Serialize;

use super::escribano::ParteFicha;
use super::indice::ConceptoId;
use crate::evaluar::misma_salida;

/// El identificador de un reto, por ejemplo `"R06.51"`. Los de las cajas del distrito son `"J05"`
/// (el de escribir) y `"J05m"` (el montaje).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct RetoId(pub String);
json::envoltura!(RetoId);

/// Un reto: un programa corto y una pregunta sobre él. Lo que cambia de un tipo a otro está en
/// `cuerpo`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reto {
    pub id: RetoId,
    pub titulo: String,
    pub nivel: Nivel,
    /// De 1 a 3 llaves. La primera es la principal.
    pub conceptos: Vec<ConceptoId>,
    /// Dónde se puede jugar.
    pub plataformas: Vec<Plataforma>,
    /// Sube cuando cambia algo que afecta a la respuesta.
    pub revision: u32,
    /// Quién plantea el reto.
    pub personaje: Personaje,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub etiquetas: Vec<String>,
    /// La pregunta, en Markdown en línea.
    pub enunciado: String,
    /// La que se enseña con «Lectura fácil», si la hay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enunciado_facil: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codigo: Option<CodigoMarcado>,
    /// Los demás archivos del programa, si tiene más de uno.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub archivos: Vec<ArchivoExtra>,
    /// Si no se ejecuta con `cargo run`, sino que se prueba con `cargo test`: la salida es lo que dice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ensayo: Option<Ensayo>,
    /// Lo que pasa de verdad con `codigo`, con la respuesta canónica en sus huecos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dictamen: Option<Dictamen>,
    /// Los avisos que da el compilador. Su `codigo` es el nombre de un *lint*: `unused_variables`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub avisos: Vec<ErrorRustc>,
    /// La escalera del Tuerto: estetoscopio, rayos X y chuleta, en ese orden.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pistas: Vec<Pista>,
    /// Las tres razones de la pregunta del porqué, en los retos de elegir.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub porque: Vec<Conocida>,
    /// Lo que explica el Escribano después de responder, se acierte o no. En Markdown.
    pub explicacion: String,
    /// La que se enseña con «Lectura fácil», si la hay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicacion_facil: Option<String>,
    /// La sección del Libro: `"4.1"`. Su título y su dirección están en el índice.
    pub libro: String,
    /// El guion de su lámina: `"G05-mover-string"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guion: Option<String>,
    pub cuerpo: Cuerpo,
}
json::campos! {
    Reto {
        id, titulo, nivel, conceptos, plataformas, revision, personaje, enunciado, enunciado_facil, codigo, ensayo,
        dictamen, explicacion, explicacion_facil, libro, guion, cuerpo; etiquetas, archivos, avisos, pistas, porque
    }
}

/// Lo que pide un reto, de menos a más.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Nivel {
    /// Reconocer.
    N1,
    /// Aplicar.
    N2,
    /// Analizar.
    N3,
    /// La caja del distrito.
    J,
}
json::nombres! { Nivel { N1, N2, N3, J } }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Plataforma {
    Web,
    Escritorio,
}
json::nombres! { Plataforma { Web, Escritorio } }

/// Quien plantea un reto o habla en una escena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Personaje {
    Jefe,
    Reme,
    Tuerto,
    Palanca,
    Montero,
    /// Solo habla en el plan del Jefe y en las escenas: de los retos se ocupa en sus fichas.
    Escribano,
}
json::nombres! { Personaje { Jefe, Reme, Tuerto, Palanca, Montero, Escribano } }

/// Cómo se responde un reto. Es lo que se mira para pulir una llave: hacen falta aciertos limpios en
/// dos tipos distintos (canon d.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum TipoReto {
    OpcionMultiple,
    PredecirSalida,
    Compila,
    RellenarHueco,
    OrdenarLineas,
    ArreglarError,
    ElegirTipo,
    EncontrarBug,
    CompletarMatch,
    Traza,
    LeerFicha,
    Senalar,
    EscribirCodigo,
}
json::nombres! {
    TipoReto {
        OpcionMultiple, PredecirSalida, Compila, RellenarHueco, OrdenarLineas, ArreglarError,
        ElegirTipo, EncontrarBug, CompletarMatch, Traza, LeerFicha, Senalar, EscribirCodigo
    }
}

/// Lo que se lee en un segundo, multiplicado por 10.
const PALABRAS_EN_10_SEGUNDOS: usize = 33;
const MS_POR_LINEA_DE_CODIGO: usize = 3_000;

impl Reto {
    /// Los retos en los que se elige entre lo que se ofrece: son los que se podrían acertar por suerte.
    pub fn es_de_elegir(&self) -> bool {
        match &self.cuerpo {
            Cuerpo::PredecirSalida { modo, .. } | Cuerpo::Arreglar { modo, .. } => {
                *modo == ModoRespuesta::Elegir
            }
            Cuerpo::OpcionMultiple { .. }
            | Cuerpo::Compila { .. }
            | Cuerpo::ElegirTipo { .. }
            | Cuerpo::LeerFicha { .. }
            | Cuerpo::Senalar { .. } => true,
            _ => false,
        }
    }

    /// Opción múltiple con 3 opciones: acertar por suerte es demasiado fácil (canon d.4).
    pub fn tiene_tres_opciones(&self) -> bool {
        matches!(&self.cuerpo, Cuerpo::OpcionMultiple { opciones, .. } if opciones.len() == 3)
    }

    /// Lo que se tarda en leer el reto, en milisegundos: 3,3 palabras por segundo y 3 segundos por
    /// línea de código (sistemas §3.7).
    pub(crate) fn lectura_ms(&self) -> u32 {
        let palabras = self.enunciado.split_whitespace().count();
        let lineas = self.codigo.as_ref().map_or(0, |c| {
            c.texto.lines().filter(|l| !l.trim().is_empty()).count()
        });
        (palabras * 10_000 / PALABRAS_EN_10_SEGUNDOS + lineas * MS_POR_LINEA_DE_CODIGO) as u32
    }

    /// ¿Alguna de sus respuestas incorrectas delata esa idea equivocada?
    pub(crate) fn delata(&self, malentendido: &str) -> bool {
        fn en<T>(lista: &[Conocida<T>], id: &str) -> bool {
            lista.iter().any(|c| c.malentendido.as_deref() == Some(id))
        }
        let id = malentendido;
        en(&self.porque, id)
            || match &self.cuerpo {
                Cuerpo::OpcionMultiple { opciones, .. } => en(opciones, id),
                Cuerpo::PredecirSalida {
                    salidas, mensajes, ..
                } => en(salidas, id) || en(mensajes, id),
                Cuerpo::Compila {
                    motivos, salidas, ..
                } => en(motivos, id) || en(salidas, id),
                Cuerpo::Hueco {
                    huecos,
                    combinaciones,
                    ..
                } => huecos.iter().any(|h| en(&h.respuestas, id)) || en(combinaciones, id),
                Cuerpo::Ordenar { trampas, .. } => en(trampas, id),
                Cuerpo::Arreglar { arreglos, .. } => en(arreglos, id),
                Cuerpo::ElegirTipo { filas, .. } => filas.iter().any(|f| en(&f.tipos, id)),
                Cuerpo::EncontrarBug {
                    lineas, arreglos, ..
                } => en(lineas, id) || en(arreglos, id),
                Cuerpo::CompletarMatch {
                    fichas,
                    combinaciones,
                    ..
                } => en(fichas, id) || en(combinaciones, id),
                Cuerpo::LeerFicha { preguntas, .. } => {
                    preguntas.iter().any(|p| en(&p.opciones, id))
                }
                Cuerpo::Traza { .. }
                | Cuerpo::Senalar { .. }
                | Cuerpo::Escribir { .. }
                | Cuerpo::Encargo { .. }
                | Cuerpo::Montaje { .. } => false,
            }
    }
}

// ---------------------------------------------------------------------------------------------
// El código y sus marcas
// ---------------------------------------------------------------------------------------------

/// Un programa con sus huecos y zonas editables, que en el TOML son marcadores:
///
/// ```text
/// TOML:      let copia = @@cuerpo@@;            let botin: @@tipo:String@@ = ...
/// texto:     let copia = ;                      let botin: String = ...
/// marcas:                ^ desde = hasta                   ^^^^^^ desde..hasta
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodigoMarcado {
    /// El programa sin marcadores: un hueco no ocupa nada y una zona lleva su texto inicial.
    pub texto: String,
    /// En el orden en que aparecen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marcas: Vec<Marca>,
}
json::campos! { CodigoMarcado { texto; marcas } }

/// Dónde está un hueco o una zona. `desde` y `hasta` son posiciones en bytes de `texto`, como las
/// que usa `&texto[desde..hasta]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Marca {
    pub id: String,
    pub desde: usize,
    pub hasta: usize,
}
json::campos! { Marca { id, desde, hasta } }

impl CodigoMarcado {
    /// ¿Caben todas las marcas en el texto, en orden y sin partir ninguna letra? Si no, cortar el
    /// texto por ellas sería un pánico. Lo comprueba el catálogo al cargar.
    pub(super) fn es_valido(&self) -> bool {
        let mut anterior = 0;
        self.marcas.iter().all(|m| {
            let bien = anterior <= m.desde && self.texto.get(m.desde..m.hasta).is_some();
            anterior = m.hasta;
            bien
        })
    }

    /// Lo que hay al principio en cada marca: nada en un hueco y el texto inicial en una zona.
    pub fn iniciales(&self) -> impl Iterator<Item = &str> {
        self.marcas.iter().map(|m| &self.texto[m.desde..m.hasta])
    }

    /// El programa con `valores` puestos en las marcas, uno por marca y en orden.
    pub fn con<T: AsRef<str>>(&self, valores: &[T]) -> String {
        let mut programa = String::with_capacity(self.texto.len());
        let mut desde = 0;
        for (marca, valor) in self.marcas.iter().zip(valores) {
            programa.push_str(&self.texto[desde..marca.desde]);
            programa.push_str(valor.as_ref());
            desde = marca.hasta;
        }
        programa.push_str(&self.texto[desde..]);
        programa
    }
}

/// Un archivo más del programa, junto a `src/main.rs`. `Cargo.toml` solo se enseña: no se compila.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ArchivoExtra {
    /// `"src/tienda.rs"`.
    pub ruta: String,
    pub codigo: String,
    /// Solo en `src/lib.rs`: cómo se llama la biblioteca al usarla (`use banco::...`). Sin nombre, se
    /// llama como el binario.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biblioteca: Option<String>,
}
json::campos! { ArchivoExtra { ruta, codigo, biblioteca } }

/// Un reto que se prueba con `cargo test`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Ensayo {
    /// Dónde está el código: `"src/lib.rs"`, `"tests/robo.rs"`...
    pub ruta: String,
    /// Lo que dice `cargo test` del código tal como está, si se enseña con la pregunta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dice: Option<String>,
}
json::campos! { Ensayo { ruta, dice } }

// ---------------------------------------------------------------------------------------------
// Lo que dijo rustc
// ---------------------------------------------------------------------------------------------

/// Lo que pasó de verdad al compilar y ejecutar un programa. Lo calcula `cargo xtask contenido
/// --verificar` con el `rustc` real, no quien escribe el reto.
///
/// Llega a la interfaz en la explicación, después de responder: antes delataría la respuesta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Dictamen {
    Compila {
        salida: String,
    },
    NoCompila {
        errores: Vec<ErrorRustc>,
    },
    /// Compila, pero entra en pánico al ejecutarse.
    Panico {
        linea: u32,
        mensaje: String,
        /// Lo que llegó a imprimir antes.
        salida: String,
    },
    /// Compila, pero no llega a terminar: un bucle sin fin, por ejemplo.
    NoTermina,
}
json::variantes! {
    Dictamen {
        Compila { salida }, NoCompila { errores }, Panico { linea, mensaje, salida }, NoTermina,
    }
}

/// Un error del compilador, o un aviso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ErrorRustc {
    /// `"E0382"`, el nombre de un *lint* o `"sintaxis"`.
    pub codigo: String,
    /// La línea de la marca `^^^` principal.
    pub linea: u32,
    /// El mensaje completo, tal como sale en la terminal.
    #[serde(skip_serializing_if = "String::is_empty")]
    #[cfg_attr(feature = "ts", tsify(optional))]
    pub texto: String,
    /// El mismo mensaje trozo a trozo y traducido. Qué significa el error, en
    /// [`FichaError`](super::FichaError).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", tsify(optional))]
    pub partes: Vec<ParteFicha>,
}
json::campos! { ErrorRustc { codigo, linea; texto, partes } }

/// Lo que se ve al ejecutar un programa que compila: lo que imprime y cómo acaba.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Salida {
    pub texto: String,
    /// Después de imprimir eso, entra en pánico: «se detiene con un error».
    #[serde(skip_serializing_if = "es_falso")]
    #[cfg_attr(feature = "ts", tsify(optional))]
    pub panico: bool,
}
json::campos! { Salida { texto; panico } }

impl Salida {
    /// ¿Se ve lo mismo? El texto se compara con las reglas de [`misma_salida`].
    pub fn es_como(&self, otra: &Salida) -> bool {
        self.panico == otra.panico && misma_salida(&self.texto, &otra.texto)
    }
}

/// Una respuesta que el contenido ya conoce, con lo que hay que decir de ella.
///
/// `T` es la forma de la respuesta: un texto, un número de línea, un texto por hueco...
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Conocida<T = String> {
    pub valor: T,
    #[serde(skip_serializing_if = "es_falso")]
    pub correcta: bool,
    /// En una correcta, una nota («vale, pero sería mejor...»). En una incorrecta, por qué tentaba.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comentario: Option<String>,
    /// En una incorrecta, el malentendido que delata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub malentendido: Option<String>,
    /// Lo que pasa al compilar el programa con esta respuesta, si se comprobó aparte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dictamen: Option<Dictamen>,
}
json::campos! { Conocida<T> { valor, comentario, malentendido, dictamen; correcta } }

fn es_falso(valor: &bool) -> bool {
    !*valor
}

// ---------------------------------------------------------------------------------------------
// Las pistas
// ---------------------------------------------------------------------------------------------

/// Un peldaño de la escalera del Tuerto. Cuál es lo dice su puesto en la lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pista {
    pub texto: String,
    /// Las líneas que se resaltan (rayos X).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lineas: Vec<u32>,
    /// El paso de la lámina que se abre (rayos X, si el reto tiene guion).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paso_guion: Option<u32>,
    /// Un programa parecido (chuleta).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ejemplo: Option<Ejemplo>,
}
json::campos! { Pista { texto, paso_guion, ejemplo; lineas } }

/// Un programa parecido al del reto, ya resuelto, con lo que imprime. Va en la última pista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Ejemplo {
    pub codigo: String,
    pub salida: String,
}
json::campos! { Ejemplo { codigo, salida } }

// ---------------------------------------------------------------------------------------------
// Lo propio de cada tipo
// ---------------------------------------------------------------------------------------------

/// Lo que cambia de un tipo de reto a otro: los 14 del temario y el montaje (plan 6.6.7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Cuerpo {
    /// T01. Las opciones se barajan, salvo que tengan un orden natural.
    OpcionMultiple {
        /// Hay que marcar todas las correctas y ninguna más.
        varias: bool,
        orden_fijo: bool,
        opciones: Vec<Conocida>,
    },
    /// T02. ¿Qué imprime? La correcta es la salida del `dictamen` del reto.
    PredecirSalida {
        modo: ModoRespuesta,
        /// Salidas equivocadas: las que se ofrecen al elegir o las que se reconocen al escribir.
        salidas: Vec<Conocida<Salida>>,
        /// Se ven los espacios, porque cuentan.
        mostrar_espacios: bool,
        /// Si el programa entra en pánico y se escribe la salida: los mensajes equivocados entre los que está
        /// el de verdad, que es el del `dictamen`.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        mensajes: Vec<Conocida>,
    },
    /// T03. ¿Compila? La respuesta sale del `dictamen` del reto.
    Compila {
        /// Hay que tocar además la línea del error.
        pide_linea: bool,
        /// Lo que se ofrece a quien dice «No compila». Si compila, son todos equivocados.
        motivos: Vec<Conocida>,
        /// Lo que se ofrece a quien dice «Compila». Si no compila, son todas equivocadas.
        salidas: Vec<Conocida<Salida>>,
    },
    /// T04. Rellenar el hueco.
    Hueco {
        modo: ModoRespuesta,
        /// Al elegir: las fichas que se ofrecen.
        fichas: Vec<String>,
        /// Uno por marca del código, en el mismo orden.
        huecos: Vec<Hueco>,
        /// Si los huecos se corrigen juntos, las respuestas conocidas, con un texto por hueco.
        combinaciones: Vec<Conocida<Vec<String>>>,
    },
    /// T05. Ordenar las líneas del `codigo`.
    Ordenar {
        /// Las que ya están en su sitio.
        fijas: Vec<u32>,
        /// Grupos de líneas seguidas cuyo orden entre sí da igual.
        libres: Vec<Vec<u32>>,
        /// Líneas que sobran. Su `linea` es la del código a la que se parecen.
        trampas: Vec<Conocida<Linea>>,
    },
    /// T06. Arreglar el error.
    Arreglar {
        modo: ModoRespuesta,
        salida_esperada: String,
        /// En el escritorio se puede cambiar todo el programa, no solo las zonas.
        edicion_libre_escritorio: bool,
        /// Fichas que un arreglo no puede llevar: `"clone"`.
        prohibido: Vec<String>,
        /// Un texto por marca del código. El recomendado, si lo hay, es el primero.
        arreglos: Vec<Conocida<Vec<String>>>,
    },
    /// T07. Elegir el tipo de cada dato.
    ElegirTipo {
        /// Con el programa delante (capítulos avanzados) en vez de una tabla.
        firma: bool,
        opciones: Vec<String>,
        filas: Vec<FilaTipos>,
    },
    /// T08. Encontrar el fallo: primero la línea y después el arreglo.
    EncontrarBug {
        salida_esperada: String,
        /// Las culpables y las que tientan.
        lineas: Vec<Conocida<u32>>,
        /// Cómo se da el arreglo.
        modo: ModoRespuesta,
        arreglos: Vec<Conocida<Linea>>,
    },
    /// T09. Completar el `match`: un patrón de la paleta en cada brazo.
    CompletarMatch {
        modo: ModoRespuesta,
        paleta: Vec<String>,
        /// Lo que se dice de cada ficha: las notas de las buenas y por qué tientan las malas.
        fichas: Vec<Conocida>,
        /// Todas las combinaciones, con el puesto en la paleta de la ficha de cada brazo. La primera es
        /// la canónica.
        combinaciones: Vec<Conocida<Vec<u8>>>,
    },
    /// T10. Rellenar la tabla de la traza. La calcula el motor de memoria a partir del guion.
    Traza {
        /// Las variables.
        columnas: Vec<String>,
        vocabulario: Vocabulario,
        filas: Vec<FilaTraza>,
    },
    /// T11. Leer la ficha del Escribano de otro reto.
    LeerFicha {
        de: RetoId,
        /// El programa del otro reto y los errores que da: puede ser de otro distrito.
        codigo: String,
        errores: Vec<ErrorRustc>,
        preguntas: Vec<PreguntaFicha>,
    },
    /// T12. Tocar la línea en la que pasa algo.
    Senalar { pregunta: String, lineas: Vec<u32> },
    /// T13. Escribir código de verdad.
    Escribir {
        /// Un programa entero, con su `main`, o solo las funciones de `firmas`.
        programa: bool,
        /// Se puede jugar en la web: se corrige con `aceptados`.
        con_red: bool,
        firmas: Vec<String>,
        plantilla: Option<String>,
        /// Solo las pruebas visibles. De las ocultas no llega ni el nombre.
        pruebas: Vec<Prueba>,
        aceptados: Vec<String>,
        /// Nombres que el programa tiene que usar.
        nombres: Vec<String>,
        montaje: Option<RetoId>,
    },
    /// T14. Un encargo del taller, solo en el escritorio.
    Encargo {
        etapa: String,
        texto: Option<String>,
    },
    /// La caja del distrito: varios retos seguidos sobre el mismo programa.
    Montaje {
        /// El reto de escribir cuyo programa se monta aquí.
        de: Option<RetoId>,
        programa: String,
        pasos: Vec<RetoId>,
        invitacion: String,
    },
}
json::variantes! {
    Cuerpo {
        OpcionMultiple { varias, orden_fijo, opciones },
        PredecirSalida { modo, salidas, mostrar_espacios; mensajes },
        Compila { pide_linea, motivos, salidas }, Hueco { modo, fichas, huecos, combinaciones },
        Ordenar { fijas, libres, trampas },
        Arreglar { modo, salida_esperada, edicion_libre_escritorio, prohibido, arreglos },
        ElegirTipo { firma, opciones, filas },
        EncontrarBug { salida_esperada, lineas, modo, arreglos },
        CompletarMatch { modo, paleta, fichas, combinaciones },
        Traza { columnas, vocabulario, filas }, LeerFicha { de, codigo, errores, preguntas },
        Senalar { pregunta, lineas },
        Escribir { programa, con_red, firmas, plantilla, pruebas, aceptados, nombres, montaje },
        Encargo { etapa, texto }, Montaje { de, programa, pasos, invitacion },
    }
}

impl Cuerpo {
    pub fn tipo(&self) -> TipoReto {
        match self {
            Cuerpo::OpcionMultiple { .. } => TipoReto::OpcionMultiple,
            Cuerpo::PredecirSalida { .. } => TipoReto::PredecirSalida,
            Cuerpo::Compila { .. } => TipoReto::Compila,
            Cuerpo::Hueco { .. } => TipoReto::RellenarHueco,
            Cuerpo::Ordenar { .. } => TipoReto::OrdenarLineas,
            Cuerpo::Arreglar { .. } => TipoReto::ArreglarError,
            Cuerpo::ElegirTipo { .. } => TipoReto::ElegirTipo,
            Cuerpo::EncontrarBug { .. } => TipoReto::EncontrarBug,
            Cuerpo::CompletarMatch { .. } => TipoReto::CompletarMatch,
            Cuerpo::Traza { .. } => TipoReto::Traza,
            Cuerpo::LeerFicha { .. } => TipoReto::LeerFicha,
            Cuerpo::Senalar { .. } => TipoReto::Senalar,
            Cuerpo::Escribir { .. } | Cuerpo::Encargo { .. } | Cuerpo::Montaje { .. } => {
                TipoReto::EscribirCodigo
            }
        }
    }

    /// ¿Sabe corregirlo el núcleo solo, sin compilar nada?
    pub fn se_corrige(&self) -> bool {
        match self {
            Cuerpo::OpcionMultiple { .. }
            | Cuerpo::PredecirSalida { .. }
            | Cuerpo::Compila { .. }
            | Cuerpo::Hueco { .. }
            | Cuerpo::Ordenar { .. }
            | Cuerpo::ElegirTipo { .. }
            | Cuerpo::Arreglar { .. }
            | Cuerpo::EncontrarBug { .. }
            | Cuerpo::CompletarMatch { .. }
            | Cuerpo::Traza { .. }
            | Cuerpo::LeerFicha { .. }
            | Cuerpo::Senalar { .. } => true,
            // Sin red lo corrige el taller, que compila de verdad.
            Cuerpo::Escribir { con_red, .. } => *con_red,
            Cuerpo::Encargo { .. } | Cuerpo::Montaje { .. } => false,
        }
    }
}

/// Cómo se responde: eligiendo entre lo que se ofrece o escribiendo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum ModoRespuesta {
    Elegir,
    Escribir,
}
json::nombres! { ModoRespuesta { Elegir, Escribir } }

/// Un hueco del código.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hueco {
    /// Cuántas letras caben en su caja.
    pub ancho: u32,
    /// Las aceptadas y las incorrectas conocidas. La primera aceptada es la canónica.
    pub respuestas: Vec<Conocida>,
}
json::campos! { Hueco { ancho, respuestas } }

/// Una línea entera del programa, cambiada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Linea {
    pub linea: u32,
    pub texto: String,
}
json::campos! { Linea { linea, texto } }

/// Un dato al que hay que ponerle tipo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilaTipos {
    /// Lo que se lee: «Edad del Jefe».
    pub dato: String,
    pub variable: String,
    /// Un literal de Rust: `65`, `'G'`.
    pub valor: String,
    /// El mejor, los demás que valen y los desaconsejados. El mejor es el primero. Un tipo que se
    /// ofrece y no está aquí está mal, sin una explicación propia.
    pub tipos: Vec<Conocida>,
    /// Lo que se explica si se falla.
    pub explicacion: String,
}
json::campos! { FilaTipos { dato, variable, valor, tipos, explicacion } }

/// Qué se pone en las casillas de una traza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Vocabulario {
    /// El estado de cada variable: dueño, movido...
    Propiedad,
    /// Cuánto vale.
    Valores,
}
json::nombres! { Vocabulario { Propiedad, Valores } }

/// Cómo está cada variable después de una línea.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilaTraza {
    pub linea: u32,
    /// Uno por columna.
    pub valores: Vec<String>,
}
json::campos! { FilaTraza { linea, valores } }

/// Una pregunta sobre el mensaje de `rustc`: qué código es, qué señala una etiqueta...
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreguntaFicha {
    pub tipo: TipoPregunta,
    /// El texto de la etiqueta por la que se pregunta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etiqueta: Option<String>,
    /// Lo que se ofrece, en el orden en que se enseña. Sale del mensaje de `rustc`.
    pub opciones: Vec<Conocida>,
}
json::campos! { PreguntaFicha { tipo, etiqueta, opciones } }

/// Lo que se pregunta de una ficha del Escribano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum TipoPregunta {
    /// Qué código de error es.
    Codigo,
    /// En qué línea está la marca `^^^`.
    LineaPrincipal,
    /// En qué línea está una etiqueta (`value moved here`).
    LineaDeEtiqueta,
    /// Qué propone el `help:`.
    QueProponeHelp,
}
json::nombres! { TipoPregunta { Codigo, LineaPrincipal, LineaDeEtiqueta, QueProponeHelp } }

/// Una prueba visible de un reto de escribir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Prueba {
    pub nombre: String,
    pub codigo: String,
}
json::campos! { Prueba { nombre, codigo } }

#[cfg(test)]
mod pruebas {
    use super::*;

    fn marca(desde: usize, hasta: usize) -> Marca {
        Marca {
            id: "hueco".into(),
            desde,
            hasta,
        }
    }

    fn codigo(texto: &str, marcas: Vec<Marca>) -> CodigoMarcado {
        CodigoMarcado {
            texto: texto.into(),
            marcas,
        }
    }

    #[test]
    fn los_valores_se_ponen_en_su_marca() {
        // Un hueco vacío delante de `;` y una zona que dice `año`.
        let codigo = codigo("let x = ; // año", vec![marca(8, 8), marca(13, 17)]);
        assert!(codigo.es_valido());
        assert_eq!(codigo.con(&["5", "mes"]), "let x = 5; // mes");
        // Sin valores, el texto tal cual.
        assert_eq!(codigo.con::<&str>(&[]), codigo.texto);
    }

    #[test]
    fn una_marca_que_no_cabe_no_es_valida() {
        assert!(!codigo("año", vec![marca(2, 3)]).es_valido()); // parte la ñ
        assert!(!codigo("abc", vec![marca(1, 9)]).es_valido()); // se sale
        assert!(!codigo("abc", vec![marca(2, 1)]).es_valido()); // al revés
        assert!(!codigo("abc", vec![marca(1, 3), marca(2, 3)]).es_valido()); // se pisan
    }
}
