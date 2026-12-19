//! La escena de memoria: cómo está todo **después** de una línea (plan 6.9.2).
//!
//! Vocabulario del canon (b.6): el **mostrador** con **bandejas** es la pila; la **consigna** con
//! **taquillas** es el montículo; cada variable es un **casillero**; quien tiene la **llave** de
//! una taquilla es su dueño; un **pase de visita** es un `&` y un **pase de obra**, un `&mut`.
//!
//! Cada pieza lleva un `id` que no cambia en toda la lámina. Si la llave pasa de `botin` a
//! `maleta`, cambia de casillero pero no de `id`: así la piel la puede deslizar de un sitio a otro.

use serde::{Deserialize, Serialize};

use crate::guion::TipoPase;

/// Identificador estable de una pieza: `b1` (bandeja), `a1` (ámbito), `c1` (casillero), `t1`
/// (taquilla), `l1` (llave), `p1` (pase).
pub type Id = String;

/// La memoria del programa en un paso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Escena {
    /// El mostrador: la última bandeja es la de la función que se está ejecutando.
    pub bandejas: Vec<Bandeja>,
    /// La consigna. Las taquillas nunca se reordenan; una vaciada se queda como contorno.
    pub taquillas: Vec<Taquilla>,
    /// Los pases que existen en este paso (vivos o ya caducados).
    pub pases: Vec<Pase>,
    /// Lo impreso hasta ahora. Solo en modo ejecución: un programa que no compila no imprime.
    pub terminal: Vec<String>,
    pub modo: Modo,
    /// Qué cambió en este paso: las piezas con halo y la frase de cada cambio.
    pub cambios: Vec<Cambio>,
    /// El error del Escribano, si este es el paso donde para.
    pub conflicto: Option<ErrorPrestamo>,
    /// Contador para dar nombres nuevos a las piezas. No se dibuja.
    pub contador: u32,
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
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Bandeja {
    pub id: Id,
    pub funcion: String,
    /// El cuerpo de la función es el primer ámbito; cada `{` interior añade otro.
    pub ambitos: Vec<Ambito>,
}

/// Un bloque `{ ... }` dentro de una bandeja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Ambito {
    pub id: Id,
    pub linea_apertura: u16,
    /// En orden de declaración. Un casillero movido o tapado no se quita hasta cerrar el bloque.
    pub casilleros: Vec<Casillero>,
}

/// Una variable: un casillero con etiqueta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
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
}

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

/// Lo que hay dentro de un casillero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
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
}

/// Una taquilla de la consigna (montículo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Taquilla {
    pub id: Id,
    /// Número de ejemplo: se numeran desde el 08 (plan 6.9.2).
    pub numero: u16,
    pub forma: FormaTaquilla,
    /// Bytes (texto) o elementos (estante) ocupados.
    pub ocupado: usize,
    /// `None`: «capacidad: suficiente», porque nadie la ha comprobado con una sonda (6.9.3).
    pub capacidad: Option<usize>,
    pub estado: EstadoTaquilla,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "forma", rename_all = "snake_case")]
pub enum FormaTaquilla {
    /// Un `String`: una cinta de teletipo con sus bytes en UTF-8.
    Texto { texto: String },
    /// Un `Vec`: un estante con un hueco por elemento.
    Estante { elementos: Vec<String> },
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

/// Un préstamo: un pase de visita (`&`) o de obra (`&mut`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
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
    /// Índice del paso con el último uso. Es lo que mira el comprobador.
    pub paso_final: usize,
    /// `false` cuando ya pasó su último uso: el pase caducó y no bloquea a nadie.
    pub vivo: bool,
    /// Para qué es un pase temporal («push necesita un pase de obra»).
    pub motivo: Option<String>,
}

/// Lo que mira un pase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Destino {
    /// Un casillero entero (`&plano`).
    Casillero { casillero: Id },
    /// Un hueco de un estante (`&botines[0]`).
    Elemento { taquilla: Id, indice: usize },
}

/// Un cambio de este paso: la pieza que lleva halo y la frase que lo cuenta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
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

impl Escena {
    /// La escena vacía, antes del primer paso.
    pub fn nueva(modo: Modo) -> Escena {
        Escena {
            bandejas: Vec::new(),
            taquillas: Vec::new(),
            pases: Vec::new(),
            terminal: Vec::new(),
            modo,
            cambios: Vec::new(),
            conflicto: None,
            contador: 0,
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

    /// ¿Toca el pase `pase` al casillero `casillero`? Sí si lo mira entero o si mira un hueco de
    /// la taquilla de la que tiene la llave (`&botines[0]` presta `botines`).
    pub fn pase_toca(&self, pase: &Pase, casillero: &Casillero) -> bool {
        match &pase.sobre {
            Destino::Casillero { casillero: id } => *id == casillero.id,
            Destino::Elemento { taquilla, .. } => {
                matches!(&casillero.contenido, Contenido::Llave { taquilla: t, .. } if t == taquilla)
            }
        }
    }

    /// Los pases vivos en el paso `paso` que tocan a `casillero`, en orden de creación.
    pub fn pases_vivos_sobre(&self, casillero: &Casillero, paso: usize) -> Vec<&Pase> {
        self.pases
            .iter()
            .filter(|p| p.vivo && p.paso_final >= paso && self.pase_toca(p, casillero))
            .collect()
    }

    /// El número de la próxima taquilla: 08, 09, 10...
    pub(crate) fn siguiente_numero_de_taquilla(&self) -> u16 {
        8 + self.taquillas.len() as u16
    }
}

/// ¿Es `Copy` este tipo? Los números, `bool`, `char` y los pases de visita (`&T`) se fotocopian;
/// los `String`, los `Vec` y los pases de obra (`&mut T`), no.
///
/// Las tuplas y los *arrays* de tipos `Copy` también lo son, pero los guiones de S3 no los usan:
/// aquí cuentan como no `Copy`, y si un guion lo necesita, la CI lo para al comparar con `rustc`.
pub fn es_copia(tipo: &str) -> bool {
    let tipo = tipo.trim();
    if let Some(resto) = tipo.strip_prefix('&') {
        return !resto.trim_start().starts_with("mut ");
    }
    matches!(
        tipo,
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "f32"
            | "f64"
            | "bool"
            | "char"
    )
}

#[cfg(test)]
mod pruebas {
    use super::es_copia;

    #[test]
    fn que_tipos_son_copy() {
        assert!(es_copia("i32"));
        assert!(es_copia("&String"));
        assert!(es_copia("&str"));
        assert!(!es_copia("&mut String"));
        assert!(!es_copia("String"));
        assert!(!es_copia("Vec<i32>"));
    }
}
