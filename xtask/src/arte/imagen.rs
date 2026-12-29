//! El nombre de una imagen: `<ámbito>_<recurso>[-<variante>]_<modo>_<escala>[_<fotograma>].<huella>.<ext>`
//! (plan 5.10.10). Por ejemplo, `p05_fondo-capa2_noche_1x.0c55e9f1.avif`.
//!
//! **Rust que se ve aquí:** [`Imagen`] no copia nada. Sus campos son trozos del nombre, y la `'a`
//! dice que no puede durar más que él (paradas 6 y 13).

/// Cuántas cifras de la huella del archivo van en su nombre.
pub const CIFRAS_DE_LA_HUELLA: usize = 8;

/// Las partes de un nombre.
#[derive(Debug, PartialEq, Eq)]
pub struct Imagen<'a> {
    /// `comun` o una parada: `p05`.
    pub ambito: &'a str,
    /// Con su variante, si la tiene: `fondo-capa2`.
    pub recurso: &'a str,
    pub modo: &'a str,
    pub escala: &'a str,
    pub fotograma: Option<u8>,
    pub huella: &'a str,
    pub extension: &'a str,
}

impl<'a> Imagen<'a> {
    /// `None` si el nombre no sigue la forma.
    pub fn leer(nombre: &'a str) -> Option<Imagen<'a>> {
        let [tallo, huella, extension] = partir(nombre, '.')?;
        let (tallo, fotograma) = match tallo.split('_').count() {
            5 => {
                let (tallo, numero) = tallo.rsplit_once('_')?;
                (tallo, Some(dos_cifras(numero)?))
            }
            _ => (tallo, None),
        };
        let [ambito, recurso, modo, escala] = partir(tallo, '_')?;
        let vale = huella.len() == CIFRAS_DE_LA_HUELLA
            && huella
                .bytes()
                .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
            && (ambito == "comun" || es_parada(ambito))
            && recurso.split('-').all(es_palabra)
            && ["noche", "dia"].contains(&modo)
            && ["1x", "2x"].contains(&escala);
        vale.then_some(Imagen {
            ambito,
            recurso,
            modo,
            escala,
            fotograma,
            huella,
            extension,
        })
    }
}

/// Los trozos de un texto, si son justo `N`.
fn partir<const N: usize>(texto: &str, separador: char) -> Option<[&str; N]> {
    let trozos: Vec<&str> = texto.split(separador).collect();
    trozos.try_into().ok()
}

fn es_palabra(texto: &str) -> bool {
    let de_nombre = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !texto.is_empty() && texto.bytes().all(de_nombre)
}

fn dos_cifras(texto: &str) -> Option<u8> {
    let son_cifras = texto.len() == 2 && texto.bytes().all(|c| c.is_ascii_digit());
    son_cifras.then(|| texto.parse().ok())?
}

/// `p05`, `p06a`, y `banco`, que no lleva número (K92).
pub fn es_parada(ambito: &str) -> bool {
    if ambito == "banco" {
        return true;
    }
    let numero = ambito
        .strip_prefix('p')
        .map(|n| n.strip_suffix(['a', 'b']).unwrap_or(n));
    numero.and_then(dos_cifras).is_some()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_lee_cada_parte_del_nombre() {
        let nombre = "comun_caja-fuerte-apertura_dia_2x_07.3f7f2c7a.avif";
        let esperada = Imagen {
            ambito: "comun",
            recurso: "caja-fuerte-apertura",
            modo: "dia",
            escala: "2x",
            fotograma: Some(7),
            huella: "3f7f2c7a",
            extension: "avif",
        };
        assert_eq!(Imagen::leer(nombre), Some(esperada));
        let fija = Imagen::leer("p06a_fondo_noche_1x.3f7f2c7a.webp").unwrap();
        assert_eq!((fija.ambito, fija.fotograma), ("p06a", None));
        let del_banco = Imagen::leer("banco_fondo_dia_1x.3f7f2c7a.webp").unwrap();
        assert_eq!(del_banco.ambito, "banco");
    }

    #[test]
    fn lo_que_no_sigue_la_forma_no_se_lee() {
        for malo in [
            "p6_fondo_noche_1x.3f7f2c7a.webp",
            "p06ab_fondo_noche_1x.3f7f2c7a.webp",
            "comun_fondo_tarde_1x.3f7f2c7a.webp",
            "comun_fondo_noche_3x.3f7f2c7a.webp",
            "comun_fondo_noche_1x.webp",
            "comun_fondo_noche_1x_a.3f7f2c7a.webp",
            "comun_fondo_noche_1x_+1.3f7f2c7a.webp",
            "comun_fondo_noche_1x_01_02.3f7f2c7a.webp",
            "comun__noche_1x.3f7f2c7a.webp",
            "comun_Fondo_noche_1x.3f7f2c7a.webp",
            "comun_fondo-_noche_1x.3f7f2c7a.webp",
            "comun_fondo_noche_1x.3F7F2C7A.webp",
            "comun_fondo_noche_1x.3f7f2c7a.copia.webp",
            "manifiesto.json",
            "",
        ] {
            assert_eq!(Imagen::leer(malo), None, "{malo}");
        }
    }
}
