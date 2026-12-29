//! Del texto al [`Valor`]. Sigue la norma (RFC 8259) con un límite de bloques anidados: un archivo
//! estropeado no puede agotar la memoria de la pila.
//!
//! **Rust que se ve aquí:** `Lector<'a>` no copia el texto: guarda una referencia a él, y el `'a`
//! dice que no puede durar más que ese texto (parada 13). Casi todo devuelve un `Result`: con `?`, el
//! primer error sale solo hasta arriba (parada 11).

use super::{Error, Valor};

/// Listas y objetos, unos dentro de otros. Los datos del juego no pasan de 12.
const MAXIMO_ANIDADO: u32 = 100;

/// Analiza un JSON entero: no puede sobrar nada detrás.
///
/// ```
/// use json::{Valor, analizar};
///
/// let valor = analizar(r#"["ámbar", 7]"#).unwrap();
/// let siete = Valor::Entero { negativo: false, cifras: 7 };
/// assert_eq!(valor, Valor::Lista(vec![Valor::Texto("ámbar".into()), siete]));
///
/// // Si algo falta, dice en qué línea.
/// let error = analizar("[1,\n2").unwrap_err();
/// assert_eq!(
///     error.to_string(),
///     "el JSON está mal escrito en la línea 2: falta una coma o el cierre"
/// );
/// ```
pub fn analizar(texto: &str) -> Result<Valor, Error> {
    let mut lector = Lector {
        texto,
        puesto: 0,
        anidado: 0,
    };
    let valor = lector.valor()?;
    match lector.siguiente() {
        None => Ok(valor),
        Some(_) => Err(lector.mal("sobra lo que viene detrás")),
    }
}

struct Lector<'a> {
    texto: &'a str,
    /// Cuántos bytes se han leído. Siempre está entre dos letras.
    puesto: usize,
    anidado: u32,
}

impl Lector<'_> {
    #[cold]
    #[inline(never)]
    fn mal(&self, motivo: &str) -> Error {
        let antes = self.texto.get(..self.puesto).unwrap_or(self.texto);
        let linea = antes.matches('\n').count() + 1;
        Error::nuevo(format_args!(
            "el JSON está mal escrito en la línea {linea}: {motivo}"
        ))
    }

    fn byte(&self) -> Option<u8> {
        self.texto.as_bytes().get(self.puesto).copied()
    }

    /// El primer byte que no es un espacio, sin pasar de él.
    fn siguiente(&mut self) -> Option<u8> {
        while let Some(b' ' | b'\n' | b'\r' | b'\t') = self.byte() {
            self.puesto += 1;
        }
        self.byte()
    }

    /// Si lo que viene es `byte`, lo pasa.
    fn pasa(&mut self, byte: u8) -> bool {
        let esta = self.siguiente() == Some(byte);
        self.puesto += usize::from(esta);
        esta
    }

    fn valor(&mut self) -> Result<Valor, Error> {
        match self.siguiente() {
            Some(b'"') => Ok(Valor::Texto(self.cadena()?)),
            Some(b'{') => self.anidar(|lector| {
                let mut campos = Vec::new();
                lector.hasta(b'}', |lector| {
                    if lector.siguiente() != Some(b'"') {
                        return Err(lector.mal("falta el nombre de un campo"));
                    }
                    let nombre = lector.cadena()?;
                    if !lector.pasa(b':') {
                        return Err(lector.mal("faltan los dos puntos"));
                    }
                    campos.push((nombre, lector.valor()?));
                    Ok(())
                })?;
                Ok(Valor::Objeto(campos))
            }),
            Some(b'[') => self.anidar(|lector| {
                let mut lista = Vec::new();
                lector.hasta(b']', |lector| {
                    lista.push(lector.valor()?);
                    Ok(())
                })?;
                Ok(Valor::Lista(lista))
            }),
            Some(b'-' | b'0'..=b'9') => self.numero(),
            _ => {
                for (palabra, valor) in [
                    ("null", Valor::Nulo),
                    ("true", Valor::Logico(true)),
                    ("false", Valor::Logico(false)),
                ] {
                    if self.resto().starts_with(palabra) {
                        self.puesto += palabra.len();
                        return Ok(valor);
                    }
                }
                Err(self.mal("falta un valor"))
            }
        }
    }

    fn anidar(
        &mut self,
        dentro: impl FnOnce(&mut Self) -> Result<Valor, Error>,
    ) -> Result<Valor, Error> {
        self.anidado += 1;
        if self.anidado > MAXIMO_ANIDADO {
            return Err(self.mal("hay demasiadas listas unas dentro de otras"));
        }
        self.puesto += 1;
        let valor = dentro(self)?;
        self.anidado -= 1;
        Ok(valor)
    }

    /// Cosas separadas por comas hasta el signo que cierra. Puede no haber ninguna.
    fn hasta(
        &mut self,
        cierre: u8,
        mut una: impl FnMut(&mut Self) -> Result<(), Error>,
    ) -> Result<(), Error> {
        if self.pasa(cierre) {
            return Ok(());
        }
        loop {
            una(self)?;
            if self.pasa(cierre) {
                return Ok(());
            }
            if !self.pasa(b',') {
                return Err(self.mal("falta una coma o el cierre"));
            }
        }
    }

    fn numero(&mut self) -> Result<Valor, Error> {
        let negativo = self.pasa(b'-');
        let empieza = self.puesto;
        let entera = self.cifras()?;
        if self.puesto - empieza > 1 && self.texto.as_bytes()[empieza] == b'0' {
            return Err(self.mal("un número no empieza por cero"));
        }
        let mut valor = match entera {
            // De los negativos, los de `i64`: uno más abajo ya no cabe en 64 bits.
            Some(cifras) if !negativo || cifras <= i64::MIN.unsigned_abs() => {
                Valor::Entero { negativo, cifras }
            }
            _ => Valor::OtroNumero,
        };
        if self.byte() == Some(b'.') {
            self.puesto += 1;
            self.cifras()?;
            valor = Valor::OtroNumero;
        }
        if let Some(b'e' | b'E') = self.byte() {
            self.puesto += 1;
            if let Some(b'+' | b'-') = self.byte() {
                self.puesto += 1;
            }
            self.cifras()?;
            valor = Valor::OtroNumero;
        }
        Ok(valor)
    }

    /// Una cifra o más. `None` si no caben en 64 bits.
    fn cifras(&mut self) -> Result<Option<u64>, Error> {
        let mut total = Some(0u64);
        let empieza = self.puesto;
        while let Some(cifra @ b'0'..=b'9') = self.byte() {
            total = total
                .and_then(|t| t.checked_mul(10))
                .and_then(|t| t.checked_add(u64::from(cifra - b'0')));
            self.puesto += 1;
        }
        match self.puesto > empieza {
            true => Ok(total),
            false => Err(self.mal("falta una cifra")),
        }
    }

    /// Lo que queda por leer. Con `get`: cortar con `[..]` trae las tablas de su mensaje de error (6.12.1).
    fn resto(&self) -> &str {
        self.texto.get(self.puesto..).unwrap_or_default()
    }

    fn cadena(&mut self) -> Result<String, Error> {
        self.puesto += 1;
        let mut cadena = String::new();
        loop {
            let resto = self.resto();
            // Hasta la comilla o la barra, tal cual. Las dos ocupan un byte: no se parte ninguna letra.
            let fin = resto
                .bytes()
                .position(|b| matches!(b, b'"' | b'\\' | 0..=31));
            let Some(fin) = fin else {
                return Err(self.mal("hay un texto sin cerrar"));
            };
            cadena.push_str(resto.get(..fin).unwrap_or_default());
            let ultima = resto.as_bytes()[fin];
            self.puesto += fin + 1;
            match ultima {
                b'"' => return Ok(cadena),
                b'\\' => cadena.push(self.escapada()?),
                _ => return Err(self.mal("hay un salto de línea dentro de un texto")),
            }
        }
    }

    /// Lo que va detrás de una barra: `n`, `"`, `u00f1`...
    fn escapada(&mut self) -> Result<char, Error> {
        let letra = self.byte();
        self.puesto += 1;
        Ok(match letra {
            Some(igual @ (b'"' | b'\\' | b'/')) => char::from(igual),
            Some(b'n') => '\n',
            Some(b't') => '\t',
            Some(b'r') => '\r',
            Some(b'b') => '\u{8}',
            Some(b'f') => '\u{c}',
            Some(b'u') => {
                let mut codigo = self.cuatro_cifras()?;
                // Las letras que no caben en 16 bits van en dos mitades.
                if (0xD800..0xDC00).contains(&codigo) && self.resto().starts_with("\\u") {
                    self.puesto += 2;
                    let segunda = self.cuatro_cifras()?;
                    if (0xDC00..0xE000).contains(&segunda) {
                        codigo = 0x10000 + ((codigo - 0xD800) << 10) + (segunda - 0xDC00);
                    }
                }
                match char::from_u32(codigo) {
                    Some(letra) => letra,
                    None => return Err(self.mal("hay una letra que no existe")),
                }
            }
            _ => return Err(self.mal("hay una barra `\\` que no va con nada")),
        })
    }

    fn cuatro_cifras(&mut self) -> Result<u32, Error> {
        let cifras = self.texto.get(self.puesto..self.puesto + 4);
        let solo_cifras = cifras.filter(|c| c.bytes().all(|b| b.is_ascii_hexdigit()));
        match solo_cifras.and_then(|c| u32::from_str_radix(c, 16).ok()) {
            Some(codigo) => {
                self.puesto += 4;
                Ok(codigo)
            }
            None => Err(self.mal("detrás de `\\u` van cuatro cifras")),
        }
    }
}
