//! Del [`Valor`] a cada tipo.
//!
//! [`Leer`] es lo que tiene que saber hacer un tipo para salir de un JSON. Al final del archivo lo
//! aprenden los de siempre (números, textos, `Option`, `Vec`...); los del juego, con las macros.
//! Una macro escribe código antes de compilar: la lista de campos se pone una vez y de ella sale
//! todo lo demás.
//!
//! **Rust que se ve aquí:** un *trait* con un método por defecto (`si_falta`) e implementaciones
//! genéricas. `impl<T: Leer> Leer for Vec<T>` vale para una lista de cualquier cosa que se sepa
//! leer (parada 12).

use super::{Error, Valor};

/// Un tipo que se puede leer de un JSON. Lo implementan las macros de abajo.
pub trait Leer: Sized {
    /// Saca de `valor` uno de estos, o dice por qué no se puede.
    fn leer(valor: &Valor) -> Result<Self, Error>;

    /// Lo que vale un campo que no está en el JSON. `None`: tiene que estar.
    fn si_falta() -> Option<Self> {
        None
    }
}

/// Los campos de un objeto. Es una lista prestada del [`Valor`], no una copia: por eso lleva el
/// `'a`. Se buscan uno a uno: son pocos, y así el código es el más corto.
#[derive(Clone, Copy)]
pub struct Campos<'a>(&'a [(String, Valor)]);

impl<'a> Campos<'a> {
    #[inline(never)]
    fn busca(self, nombre: &str) -> Option<&'a Valor> {
        self.0.iter().find(|(n, _)| n == nombre).map(|(_, v)| v)
    }

    /// Lee un campo que tiene que estar.
    pub fn campo<T: Leer>(self, nombre: &str) -> Result<T, Error> {
        match self.busca(nombre) {
            Some(valor) => T::leer(valor).map_err(|e| e.en(nombre)),
            None => T::si_falta().ok_or_else(|| falta(nombre)),
        }
    }

    /// Lee un campo que puede faltar.
    pub fn o_defecto<T: Leer + Default>(self, nombre: &str) -> Result<T, Error> {
        let mut valor = T::default();
        self.cambia(nombre, &mut valor)?;
        Ok(valor)
    }

    /// Lee un campo en `sitio`. Si no está, deja lo que hubiera.
    pub fn cambia<T: Leer>(self, nombre: &str, sitio: &mut T) -> Result<(), Error> {
        if let Some(valor) = self.busca(nombre) {
            *sitio = T::leer(valor).map_err(|e| e.en(nombre))?;
        }
        Ok(())
    }
}

#[cold]
#[inline(never)]
fn falta(nombre: &str) -> Error {
    Error::nuevo(format_args!("falta el campo «{nombre}»"))
}

/// Los campos que pueden decir qué variante es, cuando va dentro del objeto: los de los tipos de la
/// frontera y los de los guiones. `op` va primero: una operación puede tener además un campo `tipo`.
const ETIQUETAS: [&str; 2] = ["op", "tipo"];

impl Valor {
    /// El error de encontrar una cosa donde iba otra: «hay un texto donde iba un número entero».
    #[cold]
    #[inline(never)]
    pub fn no_es(&self, esperado: &str) -> Error {
        let hallado = match self {
            Valor::Nulo => "null",
            Valor::Logico(_) => "un sí o no",
            Valor::Entero { .. } => "un número",
            Valor::OtroNumero => "un número con decimales",
            Valor::Texto(_) => "un texto",
            Valor::Lista(_) => "una lista",
            Valor::Objeto(_) => "un objeto",
        };
        Error::nuevo(format_args!("hay {hallado} donde iba {esperado}"))
    }

    /// Sus campos, si es un objeto.
    pub fn objeto(&self) -> Result<Campos<'_>, Error> {
        match self {
            Valor::Objeto(campos) => Ok(Campos(campos)),
            _ => Err(self.no_es("un objeto")),
        }
    }

    /// Sus elementos, si es una lista. Los presta: no copia ninguno.
    pub fn lista(&self) -> Result<&[Valor], Error> {
        match self {
            Valor::Lista(lista) => Ok(lista),
            _ => Err(self.no_es("una lista")),
        }
    }

    /// Los campos de un objeto que hace de mapa. En JSON la clave siempre es un texto.
    pub fn parejas<K: Leer, V: Leer>(&self) -> Result<Vec<(K, V)>, Error> {
        let Campos(campos) = self.objeto()?;
        let mut parejas = Vec::with_capacity(campos.len());
        for (nombre, valor) in campos {
            let clave = K::leer(&Valor::Texto(nombre.clone())).map_err(|e| e.en(nombre))?;
            parejas.push((clave, V::leer(valor).map_err(|e| e.en(nombre))?));
        }
        Ok(parejas)
    }

    /// Qué variante de un `enum` es, por su puesto en `nombres`, y sus datos. Hay tres formas de
    /// escribirla: `"Compila"`, `{ "NoCompila": ... }` y `{ "tipo": "NoCompila", ... }`.
    ///
    /// En la tercera, los datos son el objeto entero.
    #[inline(never)]
    pub fn variante(&self, nombres: &[&str]) -> Result<(usize, &Valor), Error> {
        let (nombre, dentro) = match self {
            Valor::Texto(nombre) => (nombre, &Valor::Nulo),
            Valor::Objeto(campos) => {
                let etiqueta = ETIQUETAS.into_iter().find_map(|e| Campos(campos).busca(e));
                match (etiqueta, &campos[..]) {
                    (Some(Valor::Texto(nombre)), _) => (nombre, self),
                    (_, [(nombre, dentro)]) => (nombre, dentro),
                    _ => return Err(self.no_es("una de las variantes")),
                }
            }
            _ => return Err(self.no_es("una de las variantes")),
        };
        match nombres.iter().position(|n| es_la_variante(n, nombre)) {
            Some(puesto) => Ok((puesto, dentro)),
            None => Err(Error::nuevo(format_args!("«{nombre}» no existe"))),
        }
    }

    /// Cambia los textos que diga `nuevo`, enteros, estén donde estén: también los nombres de los
    /// campos. Dice si ha cambiado alguno.
    pub fn cambiar_textos(&mut self, nuevo: &dyn Fn(&str) -> Option<String>) -> bool {
        let mut cambiado = false;
        let mut cambiar = |texto: &mut String| {
            if let Some(otro) = nuevo(texto) {
                *texto = otro;
                cambiado = true;
            }
        };
        match self {
            Valor::Texto(texto) => cambiar(texto),
            Valor::Lista(lista) => {
                for valor in lista {
                    cambiado |= valor.cambiar_textos(nuevo);
                }
            }
            Valor::Objeto(campos) => {
                campos.iter_mut().for_each(|(nombre, _)| cambiar(nombre));
                for (_, valor) in campos {
                    cambiado |= valor.cambiar_textos(nuevo);
                }
            }
            _ => {}
        }
        cambiado
    }
}

/// ¿Es `escrito` la variante `variante`? Vale su nombre de Rust, `TrasFallo`, y el que le da
/// `rename_all = "snake_case"`: `tras_fallo`.
fn es_la_variante(variante: &str, escrito: &str) -> bool {
    if variante == escrito {
        return true;
    }
    let mut escrito = escrito.bytes();
    variante.bytes().enumerate().all(|(n, letra)| {
        let separada = n == 0 || !letra.is_ascii_uppercase() || escrito.next() == Some(b'_');
        separada && escrito.next() == Some(letra.to_ascii_lowercase())
    }) && escrito.next().is_none()
}

/// Para [`nombres!`](crate::nombres!): el puesto de una variante sin datos.
pub fn indice_de(valor: &Valor, nombres: &[&str]) -> Result<usize, Error> {
    match valor {
        Valor::Texto(_) => Ok(valor.variante(nombres)?.0),
        _ => Err(valor.no_es("un nombre")),
    }
}

// ---------------------------------------------------------------------------------------------
// Las macros
// ---------------------------------------------------------------------------------------------

/// Cómo se lee un `struct`: sus campos, separados por comas. Detrás de un `;` van los que pueden faltar.
///
/// ```ignore
/// campos! { Caja { id, nombre; sala, ranuras } }
/// campos! { Conocida<T> { valor; correcta } }      // con un parámetro
/// campos! { Partida { version, azar = "rng" } }    // en el JSON se llama de otra manera
/// campos! { Ajustes por_defecto { trato, oferta } } // todos pueden faltar: se parte de `default()`
/// ```
#[macro_export]
macro_rules! campos {
    ($tipo:ident por_defecto { $($campo:ident),* $(,)? }) => {
        impl $crate::Leer for $tipo {
            fn leer(valor: &$crate::Valor) -> Result<Self, $crate::Error> {
                // Que estén todos.
                const _: fn($tipo) = |t| { let $tipo { $($campo: _),* } = t; };
                let campos = valor.objeto()?;
                let mut nuevo = Self::default();
                $(campos.cambia(stringify!($campo), &mut nuevo.$campo)?;)*
                Ok(nuevo)
            }
        }
    };
    ($tipo:ident $(<$parametro:ident>)? {
        $($campo:ident $(= $nombre:literal)?),*
        $(; $($suelto:ident),*)? $(,)?
    }) => {
        impl $(<$parametro: $crate::Leer>)? $crate::Leer for $tipo $(<$parametro>)? {
            fn leer(valor: &$crate::Valor) -> Result<Self, $crate::Error> {
                let campos = valor.objeto()?;
                Ok(Self {
                    $($campo: campos.campo($crate::nombre!($campo $(= $nombre)?))?,)*
                    $($($suelto: campos.o_defecto(stringify!($suelto))?,)*)?
                })
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! nombre {
    ($campo:ident) => {
        stringify!($campo)
    };
    ($campo:ident = $nombre:literal) => {
        $nombre
    };
}

/// Cómo se lee un `enum` con datos: cada variante con sus campos, como en [`campos!`]. Las que solo
/// envuelven otro tipo se escriben `Caja(_)`, y las que no llevan nada, su nombre.
#[macro_export]
macro_rules! variantes {
    ($tipo:ident { $($variante:ident $({ $($dentro:tt)* })? $(($envuelve:tt))?),* $(,)? }) => {
        impl $crate::Leer for $tipo {
            fn leer(valor: &$crate::Valor) -> Result<Self, $crate::Error> {
                // Que estén todas.
                const _: fn(&$tipo) = |t| match t { $($tipo::$variante { .. } => {})* };
                #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
                enum Puesto { $($variante),* }
                let (puesto, dentro) = valor.variante(&[$(stringify!($variante)),*])?;
                let _ = dentro;
                $(if puesto == Puesto::$variante as usize {
                    return $crate::una_variante!(
                        dentro, $tipo::$variante $({ $($dentro)* })? $(($envuelve))?
                    );
                })*
                unreachable!()
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! una_variante {
    ($dentro:ident, $tipo:ident::$variante:ident) => {
        Ok($tipo::$variante)
    };
    ($dentro:ident, $tipo:ident::$variante:ident (_)) => {
        Ok($tipo::$variante($crate::Leer::leer($dentro)?))
    };
    ($dentro:ident, $tipo:ident::$variante:ident {
        $($campo:ident),* $(; $($suelto:ident),*)? $(,)?
    }) => {{
        let campos = $dentro.objeto()?;
        Ok($tipo::$variante {
            $($campo: campos.campo(stringify!($campo))?,)*
            $($($suelto: campos.o_defecto(stringify!($suelto))?,)*)?
        })
    }};
}

/// Cómo se lee un `enum` sin datos: `nombres! { Nivel { N1, N2, N3, J } }`.
#[macro_export]
macro_rules! nombres {
    ($tipo:ident { $($variante:ident),* $(,)? }) => {
        impl $crate::Leer for $tipo {
            fn leer(valor: &$crate::Valor) -> Result<Self, $crate::Error> {
                const _: fn(&$tipo) = |t| match t { $($tipo::$variante => {})* };
                static TODAS: &[$tipo] = &[$($tipo::$variante),*];
                let puesto = $crate::indice_de(valor, &[$(stringify!($variante)),*])?;
                Ok(TODAS[puesto])
            }
        }
    };
}

/// Cómo se lee un tipo que solo envuelve a otro, como un identificador: `envoltura!(CajaId, RetoId)`.
#[macro_export]
macro_rules! envoltura {
    ($($tipo:ident),* $(,)?) => {
        $(impl $crate::Leer for $tipo {
            fn leer(valor: &$crate::Valor) -> Result<Self, $crate::Error> {
                Ok($tipo($crate::Leer::leer(valor)?))
            }
        })*
    };
}

// ---------------------------------------------------------------------------------------------
// Los tipos de siempre
// ---------------------------------------------------------------------------------------------

/// Un entero entre `minimo` y `maximo`, con sus 64 bits tal cual.
#[inline(never)]
fn entero(valor: &Valor, minimo: i64, maximo: u64) -> Result<u64, Error> {
    let (negativo, cifras) = match valor {
        Valor::Entero { negativo, cifras } => (*negativo, *cifras),
        // La clave de un mapa siempre es un texto, aunque en Rust sea un número: `{ "5": ... }`.
        Valor::Texto(texto) => match texto.parse() {
            Ok(cifras) => (false, cifras),
            Err(_) => return Err(valor.no_es("un número entero")),
        },
        _ => return Err(valor.no_es("un número entero")),
    };
    let cabe = match negativo {
        true => cifras <= minimo.unsigned_abs(),
        false => cifras <= maximo,
    };
    match (cabe, negativo) {
        (true, true) => Ok(cifras.wrapping_neg()),
        (true, false) => Ok(cifras),
        (false, _) => Err(Error::nuevo(format_args!(
            "el número {cifras} no cabe aquí"
        ))),
    }
}

macro_rules! enteros {
    ($($tipo:ident)*) => {
        $(impl Leer for $tipo {
            fn leer(valor: &Valor) -> Result<Self, Error> {
                Ok(entero(valor, $tipo::MIN as i64, $tipo::MAX as u64)? as $tipo)
            }
        })*
    };
}
enteros! { u8 u16 u32 u64 usize i8 i16 i32 i64 }

impl Leer for bool {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        match valor {
            Valor::Logico(si) => Ok(*si),
            _ => Err(valor.no_es("un sí o no")),
        }
    }
}

impl Leer for String {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        match valor {
            Valor::Texto(texto) => Ok(texto.clone()),
            _ => Err(valor.no_es("un texto")),
        }
    }
}

impl Leer for char {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        let texto = String::leer(valor)?;
        let mut letras = texto.chars();
        match (letras.next(), letras.next()) {
            (Some(letra), None) => Ok(letra),
            _ => Err(valor.no_es("una sola letra")),
        }
    }
}

/// Para lo que no interesa: se lee cualquier cosa y no se guarda nada.
impl Leer for () {
    fn leer(_: &Valor) -> Result<Self, Error> {
        Ok(())
    }
}

impl<T: Leer> Leer for Option<T> {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        match valor {
            Valor::Nulo => Ok(None),
            _ => T::leer(valor).map(Some),
        }
    }

    fn si_falta() -> Option<Self> {
        Some(None)
    }
}

impl<T: Leer> Leer for Box<T> {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        T::leer(valor).map(Box::new)
    }
}

impl<T: Leer> Leer for Vec<T> {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        let lista = valor.lista()?;
        let mut nueva = Vec::with_capacity(lista.len());
        for valor in lista {
            nueva.push(T::leer(valor)?);
        }
        Ok(nueva)
    }
}

impl<A: Leer, B: Leer> Leer for (A, B) {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        match valor.lista()? {
            [a, b] => Ok((A::leer(a)?, B::leer(b)?)),
            _ => Err(valor.no_es("una pareja")),
        }
    }
}

impl<T: Leer, const N: usize> Leer for [T; N] {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        let lista = Vec::leer(valor)?;
        let cuantos = lista.len();
        <[T; N]>::try_from(lista)
            .map_err(|_| Error::nuevo(format_args!("hay {cuantos} elementos y aquí van {N}")))
    }
}
