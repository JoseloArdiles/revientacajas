//! La escena: cómo está todo **después** de una línea (plan 6.9.2).
//!
//! Vocabulario del canon (b.6): el **mostrador** con **bandejas** es la pila; la **consigna** con
//! **taquillas** es el montículo; cada variable es un **casillero**; quien tiene la **llave** de
//! una taquilla es su dueño; un **pase de visita** es un `&` y un **pase de obra**, un `&mut`.
//!
//! Cada pieza lleva un `id` que no cambia en toda la lámina. Si la llave pasa de `botin` a
//! `maleta`, cambia de casillero pero no de `id`: así la piel la puede deslizar de un sitio a otro.
//!
//! Lo que no es memoria (las rampas de un `match`, la cinta de un iterador, el organigrama de los
//! módulos...) son tarjetas puestas en un **tablero** ([`Tablero`]), encima del mostrador.
//!
//! **Rust que se ve aquí:** `struct` para lo que siempre tiene los mismos campos (parada 7) y
//! `enum` para lo que puede ser varias cosas, como [`Contenido`] (parada 8). Las búsquedas dan un
//! `Option<&...>`: la pieza, prestada, o nada.

use serde::{Deserialize, Serialize};

use crate::guion::{ClaseDespacho, FormaRampas, TipoPase};
use crate::tipos::{self, Molde};
use crate::vidas::Uso;

/// Identificador estable de una pieza: `b1` (bandeja), `a1` (ámbito), `c1` (casillero), `f1` (campo),
/// `t1` (taquilla), `l1` (llave), `p1` (pase), `r1` (rótulo), `j1` (tarjeta), `o1` (taller).
pub type Id = String;

/// Qué dibuja el guion: su campo `escena`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clase {
    Memoria,
    /// La memoria, con el molde de cada casillero: cuánto ocupa y hasta dónde llega.
    Molde,
    /// Las funciones, cada una con sus ventanillas y su mostrador de salida, encima de la memoria.
    Taller,
    /// Una de las que ponen un tablero.
    Tablero(ClaseTablero),
}

impl Clase {
    /// La que se llama así en el campo `escena` de un guion. `None`: no hay ninguna.
    pub fn de(escena: &str) -> Option<Clase> {
        Some(match escena {
            "memoria" => Clase::Memoria,
            "molde" => Clase::Molde,
            "taller" => Clase::Taller,
            "rampas" => Clase::Tablero(ClaseTablero::Rampas),
            "cinta" => Clase::Tablero(ClaseTablero::Cinta),
            "organigrama" => Clase::Tablero(ClaseTablero::Organigrama),
            "insignias" => Clase::Tablero(ClaseTablero::Insignias),
            "ensayos" => Clase::Tablero(ClaseTablero::Ensayos),
            "maquina" => Clase::Tablero(ClaseTablero::Maquina),
            "vias" => Clase::Tablero(ClaseTablero::Vias),
            "sellos" => Clase::Tablero(ClaseTablero::Sellos),
            _ => return None,
        })
    }
}

/// La memoria del programa en un paso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Escena {
    /// El mostrador: la última bandeja es la de la función que se está ejecutando.
    pub bandejas: Vec<Bandeja>,
    /// La consigna. Las taquillas nunca se reordenan; una vaciada se queda como contorno.
    pub taquillas: Vec<Taquilla>,
    /// Los literales de texto: rótulos pintados, que duran lo que el programa.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rotulos: Vec<Rotulo>,
    /// Los pases que existen en este paso (vivos o ya caducados).
    pub pases: Vec<Pase>,
    /// Las rampas, la cinta, el organigrama..., en las escenas que lo tienen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tablero: Option<Tablero>,
    /// Las funciones declaradas, en la escena `taller`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub talleres: Vec<Taller>,
    /// Lo que cambia de sitio en este paso, de una pieza a otra: una fotocopia que entra en un taller
    /// o el resultado que sale de él.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub viajes: Vec<(Id, Id)>,
    /// Algo que se cuenta solo en este paso: por qué vía sigue el programa, qué vuelta es...
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aviso: Option<Aviso>,
    /// La taquilla de la hipótesis del paso. No existe: se dibuja en discontinuo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supuesta: Option<FormaTaquilla>,
    /// Lo impreso hasta ahora. Solo en modo ejecución: un programa que no compila no imprime.
    pub terminal: Vec<String>,
    pub modo: Modo,
    /// Qué cambió en este paso: las piezas con halo y la frase de cada cambio.
    pub cambios: Vec<Cambio>,
    /// El error del Escribano, si este es el paso donde para.
    pub conflicto: Option<ErrorPrestamo>,
    /// La inspectora ya ha llegado: el programa se paró aquí y no sigue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linterna: Option<Linterna>,
    /// La posición que se ha pedido de un *array* y no existe. Se dibuja punteada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hueco: Option<Hueco>,
    /// La báscula del número con el que se hacen cuentas. Solo en la escena `molde`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bascula: Option<Bascula>,
    /// Contador para dar nombres nuevos a las piezas. No se dibuja.
    pub contador: u32,

    /// Es la escena `molde`: cada casillero cuenta cuánto ocupa.
    #[serde(skip)]
    pub(crate) molde: bool,
    /// Es la escena `taller`: cada función que se declara pone el suyo.
    #[serde(skip)]
    pub(crate) con_talleres: bool,
    /// Compilado con `--release`: las cuentas que no caben dan la vuelta.
    #[serde(skip)]
    pub(crate) optimizado: bool,
    /// Cuántas cosas han pasado: ordena los usos, también dentro de una misma línea.
    #[serde(skip)]
    pub(crate) reloj: u32,
    /// Cada uso de cada pase. Se apuntan en la primera pasada ([`crate::vidas`]).
    #[serde(skip)]
    pub(crate) apuntes: Vec<(Id, Uso)>,
    /// Cada intento de usar algo ya entregado: de qué entrega y qué parte. También de la primera
    /// pasada.
    #[serde(skip)]
    pub(crate) intentos: Vec<(Id, Vec<String>)>,
    /// Los campos que vuelven a tener valor aunque su dueño ya se entregó: usarlos ya no es un error.
    #[serde(skip)]
    pub(crate) rellenos: Vec<(Id, Vec<String>)>,
    /// Lo que cuentan las definiciones del programa.
    #[serde(skip)]
    pub(crate) definiciones: Definiciones,
}

/// Los `struct`, `enum` y `trait` que se han declarado.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Definiciones {
    /// Los tipos con `#[derive(Clone, Copy)]`.
    pub copiables: Vec<String>,
    /// Cada `struct` con sus campos: `Caja` y `["dueno: String", ...]`.
    pub formularios: Vec<(String, Vec<String>)>,
    /// Cada `enum` con sus variantes: `Ficha` y `["Roja(u8)", ...]`.
    pub selectores: Vec<(String, Vec<String>)>,
    /// Las puertas del `match` abierto, con su patrón y su tarjeta.
    pub puertas: Vec<(String, Id)>,
    pub forma: FormaRampas,
    /// Lo que mira el `match`: `orden`.
    pub sobre: String,
    /// El último valor de un `enum`: es la posición en la que se para la aguja de su selector.
    pub aguja: Option<Aguja>,
    /// Las estaciones de la cinta, el sitio de quien recoge y si ya se mueve.
    pub estaciones: Vec<Id>,
    pub recoge: Id,
    pub en_marcha: bool,
    /// Los despachos del organigrama, con las tarjetas de visita.
    pub despachos: Vec<Despacho>,
    /// Por dónde se ha ido en este paso, de puerta en puerta. La última, si está cerrada, es donde se para.
    pub camino: Vec<Id>,
    /// Las insignias, quien las lleva, las ofertas de trabajo y las copias talladas.
    pub gremio: Vec<DelGremio>,
    /// Las firmas que se sellan en la Torre del Reloj.
    pub firmas: Vec<Firma>,
    /// Los bucles abiertos, el de dentro el último.
    pub circuitos: Vec<Circuito>,
    /// La tarjeta en la que está el tranvía. `None`: en la vía principal.
    pub tranvia: Option<Id>,
}

/// A qué posición apunta un selector.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Aguja {
    /// `Ficha`, `Option`...
    pub selector: String,
    /// `Roja`, `Some`...
    pub variante: String,
    /// El valor entero: `Ficha::Roja(7)`.
    pub valor: String,
}

/// Un bucle en marcha.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Circuito {
    pub cabecera: Id,
    /// Tal como está escrito, con su etiqueta: `'pasillos: for p in 1..=3`.
    pub bucle: String,
    /// Es un `for`: sus paradas se saben antes de empezar.
    pub de_for: bool,
    /// Es un `loop`.
    pub circular: bool,
    /// La variable del `for`, y su tipo.
    pub variable: Option<String>,
    pub tipo: String,
    pub paradas: Vec<Id>,
    /// Por qué vuelta va. 0: ninguna todavía.
    pub vuelta: u32,
    pub fila: u16,
    /// Cuántos bloques había abiertos al empezar.
    pub ambitos: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Despacho {
    /// Desde la raíz: `banda::Ladron::dinero`.
    pub ruta: String,
    pub clase: ClaseDespacho,
    pub publico: bool,
    pub tarjeta: Id,
    /// El archivo de un módulo que tiene el suyo, `tienda.rs`, o adónde lleva una tarjeta de visita.
    pub nota: Option<String>,
}

/// Una tarjeta del Barrio de los Gremios, con lo que tiene en su lista.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct DelGremio {
    pub tarjeta: Id,
    pub clase: ClaseTarjeta,
    /// El de la insignia, el del tipo que la lleva o el del molde.
    pub nombre: String,
    /// Las que lleva un tipo, o las que pide una oferta.
    pub insignias: Vec<String>,
    pub lista: Vec<Habilidad>,
    /// En una insignia, la línea en la que pide cada método. Van los primeros de `lista`.
    pub lineas: Vec<u16>,
    /// Una oferta con la forma corta, `&impl Oficio`: el tipo de su copia no se puede escribir.
    pub en_corto: bool,
}

/// Un renglón de la lista de una insignia, de un examen o de una oferta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Habilidad {
    pub nombre: String,
    pub como: ComoHabilidad,
    /// La que se usa en este paso.
    pub activa: bool,
}

/// En qué ha quedado una habilidad de la lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ComoHabilidad {
    /// La insignia la pide: la casilla está vacía hasta el examen.
    Pide,
    /// Viene hecha con la insignia: un método con cuerpo en el `trait`.
    DeSerie,
    /// Demostrada en el examen.
    Hecha,
    /// Venía hecha, pero el tipo pone la suya.
    ASuManera,
    /// No la ha demostrado, o nadie la ha prometido.
    Falta,
}

/// Una firma, o un `struct`, con el hilo de latón (el *lifetime*) de cada pase.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Firma {
    pub tarjeta: Id,
    /// `fn primera`, `struct Aviso<'a>`.
    pub titulo: String,
    pub linea: u16,
    pub cabos: Vec<Cabo>,
    pub salida: Option<Cabo>,
    /// Vacío: está escrito todo y no hacen falta.
    pub sellos: Vec<Sello>,
}

/// Lo que entra por un parámetro de una firma, o lo que sale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Cabo {
    /// Tal como está escrito: `saludo: &str`, `-> &str`.
    pub texto: String,
    pub nombre: String,
    /// `false`: no lleva ningún pase, y no hay nada que atar.
    pub pase: bool,
    /// `'a` si está escrito, `'1` si lo pone un sello.
    pub hilos: Vec<String>,
    /// Cuántos `&` siguen sin hilo.
    pub sueltos: usize,
    /// El cuerpo devuelve lo que entró por aquí, y si lleva el hilo de la salida.
    pub sale: Option<bool>,
}

/// Una de las tres reglas de elisión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Sello {
    Pendiente,
    Puesto,
    NoToca,
}

/// Ejecución (el programa compila) o revisión (no compila: «Así lo lee el Escribano»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    Ejecucion,
    Revision,
}

/// Una bandeja del mostrador: la memoria de una llamada a función.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bandeja {
    pub id: Id,
    pub funcion: String,
    /// El cuerpo de la función es el primer ámbito; cada `{` interior añade otro.
    pub ambitos: Vec<Ambito>,
    /// La línea desde la que la llamaron.
    #[serde(skip)]
    pub(crate) llamada: u16,
}

/// Una función: su código. No es memoria: la de cada llamada es su [`Bandeja`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Taller {
    pub id: Id,
    pub nombre: String,
    /// La línea de la firma.
    pub linea: u16,
    /// Una ventanilla por parámetro, con su rótulo: `botin: u32`.
    pub ventanillas: Vec<String>,
    /// El tipo que promete la firma detrás de `->`. Vacío si no hay flecha.
    pub retorno: String,
    /// Lo que entra por cada ventanilla en este paso, y si es una fotocopia.
    pub entra: Vec<(String, bool)>,
    /// Lo que hay en el mostrador de salida.
    pub sale: Option<Contenido>,
}

impl Taller {
    /// El `id` de una ventanilla; detrás de la última va el mostrador de salida.
    pub(crate) fn puesto(&self, n: usize) -> Id {
        format!("{}-{n}", self.id)
    }

    pub(crate) fn mostrador(&self) -> Id {
        self.puesto(self.ventanillas.len())
    }
}

/// Un bloque `{ ... }` dentro de una bandeja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ambito {
    pub id: Id,
    pub linea_apertura: u16,
    /// En orden de declaración. Un casillero movido o tapado no se quita hasta cerrar el bloque.
    pub casilleros: Vec<Casillero>,
    /// Lo abrió un `for`: es una vuelta, y la siguiente lo cierra.
    #[serde(skip)]
    pub(crate) vuelta: bool,
}

/// Una variable: un casillero con etiqueta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Casillero {
    pub id: Id,
    pub nombre: String,
    pub tipo: String,
    /// `let mut`: tapa abierta. Sin `mut`: lacrado.
    pub mutable: bool,
    /// ¿Es un tipo `Copy` (se fotocopia al asignarlo)?
    pub copia: bool,
    pub estado: EstadoCasillero,
    /// Otro casillero posterior con la misma etiqueta lo tapa (sombreado).
    pub tapado: bool,
    pub contenido: Contenido,
    pub linea_declaracion: u16,
    /// Línea en la que recibió su primer valor (para E0384).
    pub linea_valor: Option<u16>,
    /// Es un parámetro: llegó con la llamada.
    #[serde(skip)]
    pub(crate) parametro: bool,
    /// Una navaja de un solo uso que ya se usó.
    #[serde(skip)]
    pub(crate) gastado: bool,
}

/// Si el casillero tiene valor. Uno movido se queda a la vista, vacío: en eso consiste mover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum EstadoCasillero {
    /// `let x;`: todavía sin valor.
    SinValor,
    Vivo,
    /// Entregó su llave en `linea`: gancho vacío y sello «Movido».
    Movido {
        linea: u16,
    },
}

/// Lo que hay dentro de un casillero, de un campo o de un hueco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Contenido {
    /// Nada: un gancho vacío.
    Nada,
    /// Un valor pequeño que vive en la propia bandeja (`5`, `true`, `'G'`).
    Valor { texto: String },
    /// La llave patentada de una taquilla de la consigna.
    Llave { llave: Id, taquilla: Id },
    /// Un pase guardado en esta variable.
    Pase { pase: Id },
    /// Un `&'static str`: mira un rótulo pintado, que no es de nadie.
    Rotulo { rotulo: Id },
    /// Varias piezas juntas: un `struct`, una variante, una tupla...
    Compuesto {
        clase: ClaseCompuesto,
        /// `Caja`, `Some`, `Ok`... Vacío en las tuplas y los *arrays*.
        titulo: String,
        campos: Vec<CampoCompuesto>,
    },
}

/// Con qué objeto de Herrumbre se dibuja cada compuesto (plan 5.8.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ClaseCompuesto {
    /// Un `struct`: el formulario relleno.
    Formulario,
    Tupla,
    /// Un *array*.
    Fila,
    /// Una variante de un `enum`: el selector rotativo.
    Selector,
    /// `Option`: el apartado de correos.
    Apartado,
    /// `Result`: el telegrama.
    Telegrama,
    /// Una *closure*: la navaja, con lo que lleva en el bolsillo.
    Navaja,
}

/// Una de las piezas de un compuesto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampoCompuesto {
    pub id: Id,
    /// El nombre del campo, o su puesto: `0`, `1`...
    pub nombre: String,
    pub tipo: String,
    pub contenido: Contenido,
    /// La línea en la que entregó lo suyo, si ya no lo tiene.
    pub movido: Option<u16>,
}

/// Una taquilla de la consigna (montículo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Taquilla {
    pub id: Id,
    /// Número de ejemplo: se numeran desde el 08 (plan 6.9.2).
    pub numero: u16,
    pub forma: FormaTaquilla,
    /// Bytes (texto), elementos (estante) o parejas (guardarropa).
    pub ocupado: usize,
    /// `None`: «capacidad: suficiente», porque nadie la ha comprobado con una sonda (6.9.3).
    pub capacidad: Option<usize>,
    pub estado: EstadoTaquilla,
    /// Quién la encargó: `botin`, `ficha.dueno`, `botines[0]`. Es el nombre que imprime la sonda, y
    /// no cambia aunque la llave pase a otra variable.
    #[serde(skip)]
    pub(crate) encargo: String,
}

/// Qué guarda una taquilla. Las tres cosas pueden crecer: por eso van a la consigna y no a la
/// bandeja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "forma", rename_all = "snake_case")]
pub enum FormaTaquilla {
    /// Un `String`: una cinta de teletipo con sus bytes en UTF-8.
    Texto { texto: String },
    /// Un `Vec`: un estante con un hueco por elemento.
    Estante { elementos: Vec<Contenido> },
    /// Un `HashMap`: un guardarropa con resguardos. Sus perchas no guardan ningún orden.
    Guardarropa { perchas: Vec<Percha> },
}

/// Un resguardo y su abrigo: la clave y el valor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Percha {
    pub clave: Contenido,
    pub valor: Contenido,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum EstadoTaquilla {
    Ocupada,
    /// Se vació (se liberó la memoria) en `linea`: queda el contorno punteado.
    Vaciada {
        linea: u16,
    },
}

/// Un literal de texto, pintado en la pared del programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rotulo {
    pub id: Id,
    pub texto: String,
}

/// Un préstamo: un pase de visita (`&`) o de obra (`&mut`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pase {
    pub id: Id,
    pub tipo: TipoPase,
    /// Lo que deja mirar (o cambiar).
    pub sobre: Destino,
    /// El casillero que lo guarda. `None`: un pase temporal, el de una llamada a método.
    pub titular: Option<Id>,
    /// La cinta de tiempo (NLL): desde la línea en que nace hasta la de su último uso.
    pub desde: u16,
    pub ultimo_uso: u16,
    /// Índice del paso con el último uso.
    pub paso_final: usize,
    /// `false` cuando ya pasó su último uso: el pase caducó y no bloquea a nadie.
    pub vivo: bool,
    /// Para qué es un pase temporal («push necesita un pase de obra»).
    pub motivo: Option<String>,
    /// El hilo de latón que lo ata a otros: `'a` (plan 5.8.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hilo: Option<String>,

    /// Los préstamos que mantiene en pie mientras se use: el suyo y, si salió de otro pase (una
    /// fotocopia, un re-préstamo, lo que devuelve una función), también los de aquel.
    #[serde(skip)]
    pub(crate) deudas: Vec<Deuda>,
    /// Cada vez que se usa después de nacer, en orden.
    #[serde(skip)]
    pub(crate) usos: Vec<Uso>,
    /// La línea en la que se declaró la colección en la que se metió, si se metió en una.
    #[serde(skip)]
    pub(crate) coleccion: Option<u16>,
    /// Nació detrás de un error, de algo que ya no estaba: no lleva a ninguna parte.
    #[serde(skip)]
    pub(crate) roto: bool,
}

/// Un `&` o un `&mut` del programa: qué sitio dejó prestado, y dónde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Deuda {
    /// El puesto en el que se pidió: los de `&` anteriores tienen un número más bajo.
    pub orden: u32,
    /// Cuántas veces ha pasado de un pase a otro: 0 en el que nació con ella.
    pub saltos: u16,
    pub lugar: Lugar,
    pub linea: u16,
    pub tipo: TipoPase,
}

/// Un sitio del programa: una variable y el camino hasta uno de sus campos. `*` es «lo que mira el
/// pase que hay aquí»: `ficha.dueno` con `ficha: &mut Ficha` es `["*", "dueno"]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Lugar {
    pub casillero: Id,
    pub camino: Vec<String>,
}

impl Lugar {
    /// ¿Se pisan? Lo hacen si uno está dentro del otro: `caja` y `caja.a`, sí; `caja.a` y `caja.b`, no.
    pub fn se_pisa_con(&self, otro: &Lugar) -> bool {
        self.casillero == otro.casillero
            && self
                .camino
                .iter()
                .zip(&otro.camino)
                .all(|(uno, otro)| uno == otro)
    }

    /// ¿Pasa por un pase? Entonces lo prestado no es de esta variable, sino de quien se lo dio.
    pub fn ajeno(&self) -> bool {
        self.camino.iter().any(|parte| parte == "*")
    }
}

/// Lo que mira un pase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Destino {
    /// Un casillero entero (`&plano`).
    Casillero { casillero: Id },
    /// Un campo (`&ficha.dueno`).
    Campo { casillero: Id, campo: String },
    /// Un hueco de un estante o una percha (`&botines[0]`). `campo`, si mira solo uno de los suyos.
    Elemento {
        taquilla: Id,
        indice: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        campo: Option<String>,
    },
    /// Un trozo de un texto (en bytes) o de un estante (en huecos): `&palabra[0..3]`.
    Tramo {
        taquilla: Id,
        desde: usize,
        hasta: usize,
    },
    /// Un rótulo, entero o solo un trozo.
    Rotulo { rotulo: Id },
}

/// Una escena que no es memoria: tarjetas en filas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tablero {
    pub clase: ClaseTablero,
    pub tarjetas: Vec<Tarjeta>,
}

/// Qué se enseña en un tablero: lo que no se vería mirando la memoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaseTablero {
    /// `match`: las rampas clasificadoras.
    Rampas,
    /// Iteradores: la cinta transportadora.
    Cinta,
    /// Módulos: el organigrama del Ayuntamiento.
    Organigrama,
    /// *Traits* y genéricos: las insignias de gremio.
    Insignias,
    /// Pruebas: los ensayos en la maqueta.
    Ensayos,
    /// Del código a la ejecución: la máquina del Escribano.
    Maquina,
    /// Los `if` y los bucles: las cocheras del tranvía.
    Vias,
    /// *Lifetimes*: una firma y los tres sellos del Escribano.
    Sellos,
}

/// Una pieza de un tablero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tarjeta {
    pub id: Id,
    pub clase: ClaseTarjeta,
    pub titulo: String,
    pub detalle: String,
    pub estado: EstadoTarjeta,
    /// Las de la misma fila van una al lado de otra.
    pub fila: u16,
    /// Cuánto se mete hacia dentro: en el organigrama, lo hondo que está.
    pub sangria: u16,
}

/// Qué representa una tarjeta. Cada tablero usa las suyas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ClaseTarjeta {
    /// Un `enum` o un `struct`, con lo que puede llevar.
    Molde,
    /// La ficha que cae por las rampas.
    Ficha,
    Rampa,
    /// De dónde salen las piezas de la cinta, y quién las recoge.
    Extremo,
    Estacion,
    /// Una pieza en una estación, con el valor que lleva al salir de ella.
    Lata,
    Despacho,
    Insignia,
    /// Alguien que lleva insignias.
    Gremial,
    /// Un molde ajustable o un estante de `Box<dyn …>`: quién se puede presentar.
    Oferta,
    /// Una copia del molde ajustable para un tipo.
    Copia,
    Ensayo,
    Etapa,
    /// Un aviso del paso: la aguja de un `if`, la vuelta de un bucle.
    #[default]
    Aviso,
    /// El tubo neumático de `?`: lo que vuelve por él o, si la función no puede contestar, que no lleva a ninguna parte.
    Tubo,
    /// Lo que alumbra la inspectora.
    Linterna,
    /// La vía principal de las cocheras, y el tranvía: por dónde va el programa.
    Via,
    Tranvia,
    /// Un bucle, y cada una de sus vueltas.
    Circuito,
    Parada,
    /// La condición de un `if` o de un `while`, con su semáforo.
    Aguja,
    /// Donde `break` deja el valor de un `loop`.
    Anden,
    /// La firma de una función, con sus hilos.
    Firma,
}

/// Cómo se ve una tarjeta en este paso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum EstadoTarjeta {
    Quieta,
    /// Lo que está pasando ahora.
    Activa,
    /// Salió bien, o ya se pasó por aquí.
    Bien,
    /// Salió mal: una prueba roja, una puerta cerrada.
    Mal,
    /// Tendría que haber algo y no lo hay: se dibuja punteada.
    Falta,
    /// Está, pero no sirve de nada: una rampa a la que no llega ninguna ficha.
    Apagada,
}

/// Lo que se cuenta solo en este paso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    /// La aguja de un `if` o de un `while`.
    Decision { condicion: String, resultado: bool },
    /// Una vuelta de un bucle, contando desde 1.
    Vuelta { numero: u32 },
    /// Un `Err` o un `None` vuelve con `?` a quien llamó. Sin texto, no puede volver: la firma no lo promete.
    Tubo { texto: String },
}

/// La linterna de la inspectora: el programa entró en pánico aquí.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Linterna {
    pub linea: u16,
    /// El mensaje, tal como lo escribe el programa.
    pub mensaje: String,
    /// Lo que alumbra, si es algo de la memoria.
    pub sobre: Option<Destino>,
}

/// Una posición de más: `codigo[3]` en un *array* de 3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hueco {
    /// El casillero del *array*.
    pub casillero: Id,
    pub indice: usize,
}

/// Una báscula de ruedas: no puede marcar más que el tope del tipo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bascula {
    pub casillero: Id,
    pub variable: String,
    /// Lo que marcan las ruedas, con sus ceros y, si el tipo tiene signo, con la suya: `004`.
    pub marca: String,
    /// La cuenta de este paso, si la hay.
    pub cuenta: Option<Cuenta>,
}

/// Una cuenta en la báscula y cómo acaba.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cuenta {
    /// `250 + 10 = 260`, con el resultado de verdad, aunque no quepa.
    pub escrita: String,
    pub como: ComoAcaba,
}

/// Qué hace la báscula con el resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ComoAcaba {
    Cabe,
    /// No cabe, y el programa entra en pánico.
    Bloqueada,
    /// No cabe, y las ruedas dan la vuelta (modo optimizado).
    DaLaVuelta,
}

/// Un cambio de este paso: la pieza que lleva halo y la frase que lo cuenta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cambio {
    pub id: Id,
    pub texto: String,
}

/// Lo que dice el Escribano cuando el programa no compila.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ErrorPrestamo {
    /// El artículo: `E0382`, `E0499`...
    pub codigo: String,
    /// La línea de la marca `^^^` de `rustc`.
    pub linea: u16,
    /// Las líneas de las marcas `---` de `rustc`, ordenadas y sin repetir. La lámina las ilumina,
    /// y la CI exige que sean las mismas que las de `rustc` (6.9.4).
    pub relacionadas: Vec<u16>,
    /// La explicación en español, de usted, como habla el Escribano.
    pub mensaje: String,
    /// La pieza sobre la que se dibuja la ✕.
    pub culpable: Option<Id>,
    /// Las piezas que se realzan porque tienen que ver con el error.
    pub piezas_relacionadas: Vec<Id>,
}

impl Casillero {
    /// `let x;`, a la espera de su primer valor.
    pub(crate) fn sin_valor(&self) -> bool {
        self.estado == EstadoCasillero::SinValor
    }
}

impl Contenido {
    /// Lo que hay al final de un camino de campos. `None` si no existe.
    pub(crate) fn campo(&self, camino: &[&str]) -> Option<&Contenido> {
        let Some((primero, resto)) = camino.split_first() else {
            return Some(self);
        };
        match self {
            Contenido::Compuesto { campos, .. } => campos
                .iter()
                .find(|c| c.nombre == *primero)
                .and_then(|c| c.contenido.campo(resto)),
            _ => None,
        }
    }

    /// Cambia lo que hay al final del camino y devuelve lo que había. `movido`: la línea en la que
    /// el campo entrega lo suyo, si es eso lo que pasa.
    fn poner(
        &mut self,
        camino: &[&str],
        nuevo: Contenido,
        movido: Option<u16>,
    ) -> Option<Contenido> {
        let Some((primero, resto)) = camino.split_first() else {
            return Some(std::mem::replace(self, nuevo));
        };
        let Contenido::Compuesto { campos, .. } = self else {
            return None;
        };
        let campo = campos.iter_mut().find(|c| c.nombre == *primero)?;
        if resto.is_empty() {
            campo.movido = movido;
        }
        campo.contenido.poner(resto, nuevo, movido)
    }

    /// Los pases que guarda, también dentro de sus campos.
    pub fn pases(&self) -> Vec<&Id> {
        match self {
            Contenido::Pase { pase } => vec![pase],
            Contenido::Compuesto { campos, .. } => {
                campos.iter().flat_map(|c| c.contenido.pases()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Las taquillas de las que tiene la llave, también dentro de sus campos.
    pub fn taquillas(&self) -> Vec<&Id> {
        match self {
            Contenido::Llave { taquilla, .. } => vec![taquilla],
            Contenido::Compuesto { campos, .. } => campos
                .iter()
                .flat_map(|c| c.contenido.taquillas())
                .collect(),
            _ => Vec::new(),
        }
    }
}

impl FormaTaquilla {
    /// Lo que guarda dentro, en el orden en que se vacía.
    pub(crate) fn dentro(&self) -> Vec<&Contenido> {
        match self {
            FormaTaquilla::Texto { .. } => Vec::new(),
            FormaTaquilla::Estante { elementos } => elementos.iter().collect(),
            FormaTaquilla::Guardarropa { perchas } => {
                perchas.iter().flat_map(|p| [&p.clave, &p.valor]).collect()
            }
        }
    }

    /// El hueco `indice`; en un guardarropa, el abrigo de esa percha.
    fn hueco(&self, indice: usize) -> Option<&Contenido> {
        match self {
            FormaTaquilla::Texto { .. } => None,
            FormaTaquilla::Estante { elementos } => elementos.get(indice),
            FormaTaquilla::Guardarropa { perchas } => perchas.get(indice).map(|p| &p.valor),
        }
    }

    pub(crate) fn ocupado(&self) -> usize {
        match self {
            FormaTaquilla::Texto { texto } => texto.len(),
            FormaTaquilla::Estante { elementos } => elementos.len(),
            FormaTaquilla::Guardarropa { perchas } => perchas.len(),
        }
    }
}

/// `dueno.nombre` en trozos. Un campo vacío es el sitio entero.
pub(crate) fn partes(campo: &str) -> Vec<&str> {
    campo.split('.').filter(|p| !p.is_empty()).collect()
}

impl Escena {
    /// La escena vacía, antes del primer paso.
    pub fn nueva(modo: Modo) -> Escena {
        Escena {
            bandejas: Vec::new(),
            taquillas: Vec::new(),
            rotulos: Vec::new(),
            pases: Vec::new(),
            tablero: None,
            talleres: Vec::new(),
            viajes: Vec::new(),
            aviso: None,
            supuesta: None,
            terminal: Vec::new(),
            modo,
            cambios: Vec::new(),
            conflicto: None,
            linterna: None,
            hueco: None,
            bascula: None,
            contador: 0,
            molde: false,
            con_talleres: false,
            optimizado: false,
            reloj: 0,
            apuntes: Vec::new(),
            intentos: Vec::new(),
            rellenos: Vec::new(),
            definiciones: Definiciones::default(),
        }
    }

    /// Un `id` nuevo con su letra (`c3`, `t1`...). Los números no se repiten nunca en una lámina.
    pub(crate) fn nuevo_id(&mut self, letra: char) -> Id {
        self.contador += 1;
        format!("{letra}{}", self.contador)
    }

    /// Todos los casilleros de todas las bandejas, en orden.
    pub fn casilleros(&self) -> impl Iterator<Item = &Casillero> {
        self.bandejas
            .iter()
            .flat_map(|b| b.ambitos.iter())
            .flat_map(|a| a.casilleros.iter())
    }

    /// El casillero con ese `id`, esté en la bandeja que esté. Por el nombre de la variable se
    /// busca con [`buscar`](Self::buscar), que solo mira en la función actual.
    pub fn casillero(&self, id: &str) -> Option<&Casillero> {
        self.casilleros().find(|c| c.id == id)
    }

    pub(crate) fn casillero_mut(&mut self, id: &str) -> Option<&mut Casillero> {
        self.bandejas
            .iter_mut()
            .flat_map(|b| b.ambitos.iter_mut())
            .flat_map(|a| a.casilleros.iter_mut())
            .find(|c| c.id == id)
    }

    /// El casillero visible con ese nombre: en la bandeja de arriba, el último declarado que no
    /// esté tapado. Las bandejas de abajo no se ven desde la función actual.
    pub fn buscar(&self, nombre: &str) -> Option<&Casillero> {
        self.bandejas
            .last()?
            .ambitos
            .iter()
            .flat_map(|a| a.casilleros.iter())
            .rev()
            .find(|c| c.nombre == nombre && !c.tapado)
    }

    /// El taller de la función que se ejecuta. Si no se ejecuta ninguna, el que acaba de leer el
    /// Escribano.
    pub(crate) fn taller_mut(&mut self) -> Option<&mut Taller> {
        let funcion = self.bandejas.last().map(|b| b.funcion.as_str());
        (self.talleres.iter_mut().rev()).find(|t| funcion.is_none_or(|f| f == t.nombre))
    }

    pub fn taquilla(&self, id: &str) -> Option<&Taquilla> {
        self.taquillas.iter().find(|t| t.id == id)
    }

    pub(crate) fn taquilla_mut(&mut self, id: &str) -> Option<&mut Taquilla> {
        self.taquillas.iter_mut().find(|t| t.id == id)
    }

    pub fn pase(&self, id: &str) -> Option<&Pase> {
        self.pases.iter().find(|p| p.id == id)
    }

    /// La taquilla de la que `casillero` tiene la llave, si la tiene.
    pub fn taquilla_de(&self, casillero: &Casillero) -> Option<&Taquilla> {
        match &casillero.contenido {
            Contenido::Llave { taquilla, .. } => self.taquilla(taquilla),
            _ => None,
        }
    }

    /// Lo que hay en el sitio que mira un pase. `None`: es un trozo, o ya no existe.
    pub fn contenido(&self, sitio: &Destino) -> Option<&Contenido> {
        match sitio {
            Destino::Casillero { casillero } => self.casillero(casillero).map(|c| &c.contenido),
            Destino::Campo { casillero, campo } => {
                self.casillero(casillero)?.contenido.campo(&partes(campo))
            }
            Destino::Elemento {
                taquilla,
                indice,
                campo,
            } => self
                .taquilla(taquilla)?
                .forma
                .hueco(*indice)?
                .campo(&partes(campo.as_deref().unwrap_or_default())),
            Destino::Tramo { .. } | Destino::Rotulo { .. } => None,
        }
    }

    /// Cambia lo que hay en un sitio y devuelve lo que había. `None`: ahí no se puede poner nada.
    pub(crate) fn poner(
        &mut self,
        sitio: &Destino,
        nuevo: Contenido,
        movido: Option<u16>,
    ) -> Option<Contenido> {
        let (raiz, campo) = match sitio {
            Destino::Casillero { casillero } => (&mut self.casillero_mut(casillero)?.contenido, ""),
            Destino::Campo { casillero, campo } => (
                &mut self.casillero_mut(casillero)?.contenido,
                campo.as_str(),
            ),
            Destino::Elemento {
                taquilla,
                indice,
                campo,
            } => {
                let hueco = match &mut self.taquilla_mut(taquilla)?.forma {
                    FormaTaquilla::Texto { .. } => return None,
                    FormaTaquilla::Estante { elementos } => elementos.get_mut(*indice)?,
                    FormaTaquilla::Guardarropa { perchas } => &mut perchas.get_mut(*indice)?.valor,
                };
                (hueco, campo.as_deref().unwrap_or_default())
            }
            Destino::Tramo { .. } | Destino::Rotulo { .. } => return None,
        };
        raiz.poner(&partes(campo), nuevo, movido)
    }

    /// El casillero que responde de lo que mira un pase: el suyo o el dueño de la taquilla.
    pub fn dueno_de(&self, sitio: &Destino) -> Option<&Casillero> {
        match sitio {
            Destino::Casillero { casillero } | Destino::Campo { casillero, .. } => {
                self.casillero(casillero)
            }
            Destino::Elemento { taquilla, .. } | Destino::Tramo { taquilla, .. } => self
                .casilleros()
                .find(|c| self.contiene(&c.contenido, taquilla)),
            Destino::Rotulo { .. } => None,
        }
    }

    /// ¿Está la llave de `taquilla` en `contenido`, o en una taquilla de las que abre?
    fn contiene(&self, contenido: &Contenido, taquilla: &str) -> bool {
        contenido.taquillas().into_iter().any(|t| {
            t == taquilla
                || self.taquilla(t).is_some_and(|t| {
                    t.forma
                        .dentro()
                        .into_iter()
                        .any(|c| self.contiene(c, taquilla))
                })
        })
    }

    /// Los pases que existen sobre `casillero` o algo suyo y se van a usar después de este paso o en
    /// él, en orden de creación. Es lo que se dibuja: el comprobador mira cada uso.
    pub fn pases_vivos_sobre(&self, casillero: &Casillero, paso: usize) -> Vec<&Pase> {
        self.pases
            .iter()
            .filter(|p| p.vivo && p.paso_final >= paso)
            .filter(|p| {
                p.deudas
                    .iter()
                    .any(|d| d.lugar.casillero == casillero.id && !d.lugar.ajeno())
            })
            .collect()
    }

    /// El número de la próxima taquilla: 08, 09, 10...
    pub(crate) fn siguiente_numero_de_taquilla(&self) -> u16 {
        8 + self.taquillas.len() as u16
    }

    /// ¿Es `Copy` ese tipo, contando los que el programa declara con `#[derive(Copy)]`?
    pub(crate) fn es_copia(&self, tipo: &str) -> bool {
        tipos::es_copia(tipo, &self.definiciones.copiables)
    }

    /// Cuánto ocupa un casillero y qué cabe en él, si es la escena `molde`.
    pub(crate) fn molde_de(&self, c: &Casillero) -> Option<Molde> {
        if !self.molde {
            return None;
        }
        let campos: Vec<&str> = match &c.contenido {
            Contenido::Compuesto {
                clase: ClaseCompuesto::Formulario,
                campos,
                ..
            } => campos.iter().map(|c| c.tipo.as_str()).collect(),
            _ => Vec::new(),
        };
        let valor = match &c.contenido {
            Contenido::Valor { texto } => Some(texto.as_str()),
            _ => None,
        };
        tipos::molde(&c.tipo, &campos, valor)
    }

    /// Lo que marca la báscula de una variable: solo la tienen los enteros pequeños.
    pub(crate) fn en_la_bascula(&self, variable: &str, cuenta: Option<Cuenta>) -> Option<Bascula> {
        let c = self.buscar(variable).filter(|_| self.molde)?;
        let Contenido::Valor { texto } = &c.contenido else {
            return None;
        };
        Some(Bascula {
            casillero: c.id.clone(),
            variable: variable.into(),
            marca: tipos::ruedas(&c.tipo, texto.parse().ok()?)?,
            cuenta,
        })
    }

    /// Si el programa no compila, la máquina del Escribano se para donde estaba.
    pub(crate) fn parar_la_maquina(&mut self) {
        let Some(tablero) = &mut self.tablero else {
            return;
        };
        if tablero.clase == ClaseTablero::Maquina {
            for t in &mut tablero.tarjetas {
                if t.estado == EstadoTarjeta::Activa {
                    t.estado = EstadoTarjeta::Mal;
                }
            }
        }
    }

    /// Cómo se escribe un valor: `5`, `"oro"`, `[100, 250]`, `Some("carta")`, `&plano`...
    pub fn escrito(&self, contenido: &Contenido) -> String {
        let juntos = |partes: Vec<String>| partes.join(", ");
        match contenido {
            Contenido::Nada => "—".into(),
            Contenido::Valor { texto } => texto.clone(),
            Contenido::Rotulo { rotulo } => match self.rotulos.iter().find(|r| r.id == *rotulo) {
                Some(r) => format!("\"{}\"", r.texto),
                None => String::new(),
            },
            Contenido::Llave { taquilla, .. } => self
                .taquilla(taquilla)
                .map(|t| self.forma_escrita(&t.forma))
                .unwrap_or_default(),
            Contenido::Pase { pase } => self.pase(pase).map_or_else(String::new, |p| {
                let signo = match p.tipo {
                    TipoPase::Visita => "&",
                    TipoPase::Obra => "&mut ",
                };
                format!("{signo}{}", self.mirado(&p.sobre))
            }),
            Contenido::Compuesto {
                clase,
                titulo,
                campos,
            } => {
                let valores = || {
                    campos.iter().map(|c| match c.movido {
                        Some(_) => "—".into(),
                        None => self.escrito(&c.contenido),
                    })
                };
                match clase {
                    ClaseCompuesto::Tupla if campos.len() == 1 => {
                        format!("({},)", juntos(valores().collect()))
                    }
                    ClaseCompuesto::Tupla => format!("({})", juntos(valores().collect())),
                    ClaseCompuesto::Fila => format!("[{}]", juntos(valores().collect())),
                    _ if campos.is_empty() => titulo.clone(),
                    ClaseCompuesto::Formulario | ClaseCompuesto::Navaja => {
                        let campos = campos
                            .iter()
                            .zip(valores())
                            .map(|(c, valor)| format!("{}: {valor}", c.nombre));
                        format!("{titulo} {{ {} }}", juntos(campos.collect()))
                    }
                    // Una variante con nombres en sus datos: `Sonando { segundos: 3 }`.
                    _ if !campos[0].nombre.starts_with(|c: char| c.is_ascii_digit()) => {
                        let campos = campos.iter().zip(valores());
                        let campos = campos.map(|(c, valor)| format!("{}: {valor}", c.nombre));
                        format!("{titulo} {{ {} }}", juntos(campos.collect()))
                    }
                    _ => format!("{titulo}({})", juntos(valores().collect())),
                }
            }
        }
    }

    pub(crate) fn forma_escrita(&self, forma: &FormaTaquilla) -> String {
        match forma {
            FormaTaquilla::Texto { texto } => format!("\"{texto}\""),
            FormaTaquilla::Estante { elementos } => {
                let elementos: Vec<String> = elementos.iter().map(|c| self.escrito(c)).collect();
                format!("[{}]", elementos.join(", "))
            }
            FormaTaquilla::Guardarropa { perchas } => {
                let parejas: Vec<String> = perchas
                    .iter()
                    .map(|p| format!("{}: {}", self.escrito(&p.clave), self.escrito(&p.valor)))
                    .collect();
                format!("{{{}}}", parejas.join(", "))
            }
        }
    }

    /// Lo que deja mirar un pase, tal como se escribe en el programa: `plano` o `botines[0]`.
    pub fn mirado(&self, sitio: &Destino) -> String {
        let dueno = |sitio| {
            self.dueno_de(sitio)
                .map_or_else(|| "?".to_string(), |c| c.nombre.clone())
        };
        match sitio {
            Destino::Casillero { .. } => dueno(sitio),
            Destino::Campo { campo, .. } => format!("{}.{campo}", dueno(sitio)),
            Destino::Elemento { indice, campo, .. } => {
                let campo = campo.as_ref().map(|c| format!(".{c}")).unwrap_or_default();
                format!("{}[{indice}]{campo}", dueno(sitio))
            }
            Destino::Tramo { desde, hasta, .. } => format!("{}[{desde}..{hasta}]", dueno(sitio)),
            Destino::Rotulo { rotulo } => self.escrito(&Contenido::Rotulo {
                rotulo: rotulo.clone(),
            }),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn lugar(casillero: &str, camino: &[&str]) -> Lugar {
        Lugar {
            casillero: casillero.into(),
            camino: camino.iter().map(ToString::to_string).collect(),
        }
    }

    #[test]
    fn dos_campos_distintos_no_se_pisan() {
        let caja = lugar("c1", &[]);
        let (a, b) = (lugar("c1", &["a"]), lugar("c1", &["b"]));
        assert!(caja.se_pisa_con(&a) && a.se_pisa_con(&caja));
        assert!(a.se_pisa_con(&a));
        assert!(!a.se_pisa_con(&b));
        assert!(!a.se_pisa_con(&lugar("c2", &["a"])));
        assert!(!a.ajeno() && lugar("c1", &["*", "a"]).ajeno());
    }
}
