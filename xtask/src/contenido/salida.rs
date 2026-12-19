//! Normalizar la salida de un programa antes de compararla (plan 6.7.2). Es la implementación de
//! referencia del plan; cuando exista `nucleo::evaluar` (NR04), las dos tendrán que coincidir.

/// Junta vocal + tilde combinante (y n + virgulilla, u + diéresis) en un solo carácter.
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

/// Reglas 1 a 4. Mayúsculas, tildes, puntuación y espacios iniciales o interiores SÍ cuentan.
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

/// La salida en una línea, para los mensajes: `«Dentro: 10⏎Fuera: 5»`.
pub fn en_una_linea(texto: &str) -> String {
    let lineas = normalizar_salida(texto);
    if lineas.is_empty() {
        return "(nada)".to_string();
    }
    format!("«{}»", lineas.join("⏎"))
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
}
