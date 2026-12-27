//! Buscar y cortar textos con poco sitio.
//!
//! La biblioteca estándar lo hace igual, pero cada corte (`&texto[a..b]`) lleva detrás el mensaje de cuando sale mal, con
//! las tablas de Unicode para escribirlo, y cada búsqueda de un texto dentro de otro, un buscador pensado para textos
//! enormes. En el WASM de las láminas ocupan más que las propias láminas.
//!
//! **Rust que se ve aquí:** un *trait* propio puesto a un tipo que no es nuestro. Con
//! `impl Texto for str`, cualquier texto de este *crate* tiene `desde`, `hasta` y los demás como si
//! fueran suyos (parada 12).

pub(crate) trait Texto {
    /// Desde el byte `n` hasta el final. Vacío, si se sale o parte una letra.
    fn desde(&self, n: usize) -> &str;
    /// Hasta el byte `n`, sin él.
    fn hasta(&self, n: usize) -> &str;
    /// En qué byte empieza `buscado` por primera vez.
    fn donde(&self, buscado: &str) -> Option<usize>;
    /// Lo de antes y lo de después del primer `por`.
    fn partido(&self, por: &str) -> Option<(&str, &str)>;
    /// Lo de antes y lo de después del último `por`.
    fn partido_al_final(&self, por: &str) -> Option<(&str, &str)>;
    /// El último nombre de una ruta: `Roja`, en `Ficha::Roja`.
    fn ultimo_nombre(&self) -> &str;
}

impl Texto for str {
    fn desde(&self, n: usize) -> &str {
        self.get(n..).unwrap_or_default()
    }

    fn hasta(&self, n: usize) -> &str {
        self.get(..n).unwrap_or_default()
    }

    fn donde(&self, buscado: &str) -> Option<usize> {
        let mut trozos = self.as_bytes().windows(buscado.len());
        trozos.position(|t| t == buscado.as_bytes())
    }

    fn partido(&self, por: &str) -> Option<(&str, &str)> {
        let n = self.donde(por)?;
        Some((self.hasta(n), self.desde(n + por.len())))
    }

    fn partido_al_final(&self, por: &str) -> Option<(&str, &str)> {
        let mut trozos = self.as_bytes().windows(por.len());
        let n = trozos.rposition(|t| t == por.as_bytes())?;
        Some((self.hasta(n), self.desde(n + por.len())))
    }

    fn ultimo_nombre(&self) -> &str {
        self.partido_al_final("::")
            .map_or(self, |(_, ultimo)| ultimo)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Texto;

    #[test]
    fn hacen_lo_mismo_que_los_de_la_biblioteca_estandar() {
        for texto in [
            "",
            "a",
            "a::b",
            "a::b::ñ",
            "::",
            "año · mes · día",
            "x if y if z",
        ] {
            for por in ["::", " · ", " if ", "ñ"] {
                assert_eq!(texto.donde(por), texto.find(por), "{texto}, {por}");
                assert_eq!(texto.partido(por), texto.split_once(por));
                assert_eq!(texto.partido_al_final(por), texto.rsplit_once(por));
            }
            assert_eq!(Some(texto.ultimo_nombre()), texto.rsplit("::").next());
            assert_eq!((texto.hasta(0), texto.desde(0)), ("", texto));
        }
        // Partir una letra o salirse no para nada: no hay texto.
        assert_eq!(("ñ".desde(1), "ñ".hasta(1), "a".desde(9)), ("", "", ""));
    }
}
