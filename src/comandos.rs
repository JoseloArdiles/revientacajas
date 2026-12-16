// =====================================================================
//  COMANDOS: entender lo que escribe el jugador
// =====================================================================

/// Todo lo que el jugador puede hacer delante de una caja.
///
/// Fíjate en `Probar(Vec<u32>)`: un `enum` puede llevar DATOS dentro.
/// "Probar" siempre viene acompañado de la combinación a probar.
#[derive(Debug, PartialEq)]
pub enum Comando {
    Probar(Vec<u32>),
    Estetoscopio,
    Silenciador,
    Huir,
    Ayuda,
}

/// Convierte el texto del jugador en un `Comando`.
///
/// Devuelve un `Result`, que siempre es una de dos cosas:
///   - `Ok(comando)`  si el texto tiene sentido.
///   - `Err(mensaje)` si no, con una explicación para el jugador.
///
/// Gracias a esto el juego NUNCA se cierra porque escribas algo raro.
pub fn interpretar(texto: &str, longitud: usize) -> Result<Comando, String> {
    let texto = texto.trim().to_lowercase();

    // Primero miramos si es una de las palabras clave.
    // `|` en un `match` significa "o": "e" o "estetoscopio".
    match texto.as_str() {
        "e" | "estetoscopio" => return Ok(Comando::Estetoscopio),
        "s" | "silenciador" => return Ok(Comando::Silenciador),
        "h" | "huir" => return Ok(Comando::Huir),
        "?" | "ayuda" => return Ok(Comando::Ayuda),
        "" => return Err(String::from("No has escrito nada.")),
        _ => {} // `_` significa "cualquier otra cosa": seguimos abajo.
    }

    // Si no era una palabra clave, debería ser una combinación de dígitos.
    let mut digitos: Vec<u32> = Vec::new();

    for caracter in texto.chars() {
        // Permitimos espacios, por si alguien escribe "1 2 3".
        if caracter == ' ' {
            continue;
        }

        // `to_digit(10)` convierte '7' en 7. Devuelve un `Option`:
        // `Some(numero)` si era un dígito y `None` si no lo era.
        match caracter.to_digit(10) {
            Some(digito) => {
                if digitos.contains(&digito) {
                    return Err(format!(
                        "El {digito} está repetido. Los códigos nunca repiten dígitos."
                    ));
                }
                digitos.push(digito);
            }
            None => {
                return Err(format!(
                    "'{caracter}' no es un dígito ni un comando. Escribe ? para ver la ayuda."
                ));
            }
        }
    }

    if digitos.len() != longitud {
        return Err(format!(
            "Esta caja tiene {longitud} dígitos y has escrito {}.",
            digitos.len()
        ));
    }

    Ok(Comando::Probar(digitos))
}

// Pruebas automáticas. Ejecútalas con:   cargo test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entiende_una_combinacion() {
        assert_eq!(interpretar("482", 3), Ok(Comando::Probar(vec![4, 8, 2])));
    }

    #[test]
    fn admite_espacios_y_mayusculas() {
        assert_eq!(interpretar(" 4 8 2 ", 3), Ok(Comando::Probar(vec![4, 8, 2])));
        assert_eq!(interpretar("E", 3), Ok(Comando::Estetoscopio));
    }

    #[test]
    fn rechaza_errores() {
        assert!(interpretar("48", 3).is_err()); // muy corto
        assert!(interpretar("4a2", 3).is_err()); // tiene una letra
        assert!(interpretar("442", 3).is_err()); // dígito repetido
        assert!(interpretar("", 3).is_err()); // vacío
    }
}
