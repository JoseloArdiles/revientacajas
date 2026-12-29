//! Comparar lo que imprime un programa con lo que alguien escribió (plan maestro 6.7.2).
//!
//! Estas reglas las usan el núcleo, para corregir, y `cargo xtask contenido`, para comprobar los
//! retos: así «la misma salida» significa lo mismo en los dos sitios.
//!
//! **Rust que se ve aquí:** lo que se ve como una letra pueden ser dos `char`: la `n` y su
//! virgulilla. `peekable` deja mirar el siguiente antes de decidir (paradas 10 y 15).

use serde::Serialize;

use super::parejas::parejas;

/// Junta vocal + tilde combinante (y n + virgulilla, u + diéresis) en un solo carácter: algunos
/// sistemas escriben «año» como `n` + `◌̃`.
fn componer_espanol(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut letras = texto.chars().peekable();
    while let Some(c) = letras.next() {
        let compuesta = match (c, letras.peek()) {
            (base, Some(&'\u{301}')) => match base {
                'a' => Some('á'),
                'e' => Some('é'),
                'i' => Some('í'),
                'o' => Some('ó'),
                'u' => Some('ú'),
                'A' => Some('Á'),
                'E' => Some('É'),
                'I' => Some('Í'),
                'O' => Some('Ó'),
                'U' => Some('Ú'),
                _ => None,
            },
            ('n', Some(&'\u{303}')) => Some('ñ'),
            ('N', Some(&'\u{303}')) => Some('Ñ'),
            ('u', Some(&'\u{308}')) => Some('ü'),
            ('U', Some(&'\u{308}')) => Some('Ü'),
            _ => None,
        };
        match compuesta {
            Some(letra) => {
                salida.push(letra);
                letras.next(); // se salta la marca combinante
            }
            None => salida.push(c),
        }
    }
    salida
}

/// Las líneas que cuentan. No cuentan los saltos de línea de Windows, los espacios al final de cada
/// línea ni las líneas vacías del final. Mayúsculas, tildes, puntuación y espacios iniciales o
/// interiores **sí** cuentan.
///
/// ```
/// use nucleo::evaluar::normalizar_salida;
///
/// assert_eq!(normalizar_salida("Total: 750  \r\n\r\n"), ["Total: 750"]);
/// assert_eq!(normalizar_salida("  a\n\nb"), ["  a", "", "b"]);
/// ```
pub fn normalizar_salida(texto: &str) -> Vec<String> {
    let texto = componer_espanol(&texto.replace("\r\n", "\n").replace('\r', "\n"));
    let mut lineas: Vec<String> = texto
        .split('\n')
        .map(|l| l.trim_end().to_string())
        .collect();
    while lineas.last().is_some_and(|l| l.is_empty()) {
        lineas.pop();
    }
    lineas
}

/// ¿Son la misma salida tras normalizar?
pub fn misma_salida(a: &str, b: &str) -> bool {
    normalizar_salida(a) == normalizar_salida(b)
}

/// Una línea de la salida real junto a la escrita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct LineaComparada {
    /// `None`: esta línea sobra, el programa no la imprime.
    pub real: Option<Vec<Trozo>>,
    /// `None`: falta esta línea.
    pub escrita: Option<Vec<Trozo>>,
}

/// Un trozo de una línea. Seguidos, dan la línea entera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Trozo {
    pub texto: String,
    /// No está en la otra línea.
    pub distinto: bool,
}

/// Una línea más larga que esto no se compara letra a letra. En un reto caben 72 columnas; lo que
/// pase de aquí es un texto pegado por error, y compararlo sería muy lento.
const LETRAS_COMPARABLES: usize = 400;

/// Pone las dos salidas una al lado de la otra. Las líneas iguales van juntas aunque antes falte o
/// sobre alguna: así, olvidar la primera no marca todas las demás como malas.
pub fn comparar_salidas(real: &str, escrita: &str) -> Vec<LineaComparada> {
    let (reales, escritas) = (normalizar_salida(real), normalizar_salida(escrita));
    // Demasiadas líneas para emparejarlas bien: se comparan por orden.
    let mut iguales = match escritas.len() <= LETRAS_COMPARABLES {
        true => parejas(reales.len(), escritas.len(), |i, j| {
            reales[i] == escritas[j]
        }),
        false => Vec::new(),
    };
    // La pareja del final no existe: sirve para recorrer también lo que va detrás de la última.
    iguales.push((reales.len(), escritas.len()));

    let mut lineas = Vec::new();
    let (mut i, mut j) = (0, 0);
    for (igual_i, igual_j) in iguales {
        // Entre dos parejas iguales, cada línea con la que le toca por orden.
        while i < igual_i || j < igual_j {
            let real = (i < igual_i).then(|| reales[i].as_str());
            let escrita = (j < igual_j).then(|| escritas[j].as_str());
            lineas.push(match (real, escrita) {
                (Some(real), Some(escrita)) => comparar_linea(real, escrita),
                _ => LineaComparada {
                    real: real.map(|l| entera(l, true)),
                    escrita: escrita.map(|l| entera(l, true)),
                },
            });
            i = igual_i.min(i + 1);
            j = igual_j.min(j + 1);
        }
        if let Some(linea) = reales.get(igual_i) {
            lineas.push(LineaComparada {
                real: Some(entera(linea, false)),
                escrita: Some(entera(linea, false)),
            });
        }
        (i, j) = (igual_i + 1, igual_j + 1);
    }
    lineas
}

fn entera(linea: &str, distinto: bool) -> Vec<Trozo> {
    vec![Trozo {
        texto: linea.to_string(),
        distinto,
    }]
}

/// Dos líneas distintas, letra a letra.
fn comparar_linea(real: &str, escrita: &str) -> LineaComparada {
    let (r, e): (Vec<char>, Vec<char>) = (real.chars().collect(), escrita.chars().collect());
    if r.len().max(e.len()) > LETRAS_COMPARABLES {
        return LineaComparada {
            real: Some(entera(real, true)),
            escrita: Some(entera(escrita, true)),
        };
    }
    let comunes = parejas(r.len(), e.len(), |i, j| r[i] == e[j]);
    LineaComparada {
        real: Some(trocear(&r, comunes.iter().map(|p| p.0))),
        escrita: Some(trocear(&e, comunes.iter().map(|p| p.1))),
    }
}

/// Junta en un trozo las letras seguidas que están (o no) entre las `comunes`, que van en orden.
fn trocear(letras: &[char], comunes: impl Iterator<Item = usize>) -> Vec<Trozo> {
    let mut comunes = comunes.peekable();
    let mut trozos: Vec<Trozo> = Vec::new();
    for (i, letra) in letras.iter().enumerate() {
        let distinto = comunes.next_if_eq(&i).is_none();
        match trozos.last_mut() {
            Some(ultimo) if ultimo.distinto == distinto => ultimo.texto.push(*letra),
            _ => trozos.push(Trozo {
                texto: letra.to_string(),
                distinto,
            }),
        }
    }
    trozos
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn aplica_las_cuatro_reglas() {
        assert!(misma_salida("5\r\n", "5\n"));
        assert!(misma_salida("Total: 750  ", "Total: 750"));
        assert!(misma_salida("lingotes\n\n", "lingotes"));
        assert!(misma_salida("an\u{303}o", "año"));
    }

    #[test]
    fn lo_que_si_cuenta() {
        assert!(!misma_salida("  5", "5"));
        assert!(!misma_salida("a\n\nb", "a\nb"));
        assert!(!misma_salida("Hola", "hola"));
    }

    /// La comparación escrita a mano: `[ ]` rodea lo distinto y `-` es una línea que no está.
    fn dibujar(real: &str, escrita: &str) -> Vec<(String, String)> {
        let lado = |trozos: Option<Vec<Trozo>>| match trozos {
            None => "-".to_string(),
            Some(trozos) => trozos
                .iter()
                .map(|t| match t.distinto {
                    true => format!("[{}]", t.texto),
                    false => t.texto.clone(),
                })
                .collect(),
        };
        comparar_salidas(real, escrita)
            .into_iter()
            .map(|l| (lado(l.real), lado(l.escrita)))
            .collect()
    }

    #[test]
    fn marca_solo_las_letras_distintas() {
        assert_eq!(
            dibujar("Total: 750 euros\nfin\n", "total: 75 euros\nfin"),
            [
                ("[T]otal: 75[0] euros".into(), "[t]otal: 75 euros".into()),
                ("fin".into(), "fin".into()),
            ]
        );
    }

    #[test]
    fn una_linea_que_falta_o_sobra_no_estropea_las_demas() {
        assert_eq!(
            dibujar("uno\ndos\ntres\n", "dos\ntres\n"),
            [
                ("[uno]".into(), "-".into()),
                ("dos".into(), "dos".into()),
                ("tres".into(), "tres".into()),
            ]
        );
        assert_eq!(
            dibujar("uno\n", "uno\ndos\n"),
            [("uno".into(), "uno".into()), ("-".into(), "[dos]".into())]
        );
        assert_eq!(dibujar("uno\n", ""), [("[uno]".into(), "-".into())]);
    }

    /// Pegar un libro entero en la caja no cuelga el juego.
    #[test]
    fn un_texto_enorme_se_compara_deprisa() {
        let enorme = "x".repeat(500_000);
        assert_eq!(comparar_salidas("5", &enorme).len(), 1);
        let muchas = "x\n".repeat(100_000);
        assert_eq!(comparar_salidas("5", &muchas).len(), 100_000);
    }
}
