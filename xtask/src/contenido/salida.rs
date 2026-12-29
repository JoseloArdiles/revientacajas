//! Comparar salidas (plan 6.7.2). Las reglas son las del núcleo: así un reto se comprueba igual que se
//! corregirá.

pub use nucleo::evaluar::{misma_salida, normalizar_salida};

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
    fn la_salida_cabe_en_un_mensaje() {
        assert_eq!(
            en_una_linea("Dentro: 10\nFuera: 5\n"),
            "«Dentro: 10⏎Fuera: 5»"
        );
        assert_eq!(en_una_linea("\n"), "(nada)");
    }
}
