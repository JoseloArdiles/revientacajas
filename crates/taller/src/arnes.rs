//! El arnés de pruebas que el taller añade **detrás** del código del jugador (plan 6.10.4).
//!
//! El código del jugador va primero para que sus números de línea no cambien: los errores de
//! `rustc` señalan sus líneas. Cada prueba se elige por el primer argumento del programa, así que
//! cada una se ejecuta en su propia instancia.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::informe::Prueba;

/// El código completo que se compila y la ficha que marca las líneas del arnés en la salida.
pub struct Fuente {
    pub codigo: String,
    pub ficha: String,
}

/// Junta el código del jugador y el arnés de sus pruebas.
pub fn montar(codigo_jugador: &str, pruebas: &[Prueba]) -> Fuente {
    let ficha = nueva_ficha();
    let mut codigo = String::with_capacity(codigo_jugador.len() + 1024);
    codigo.push_str(codigo_jugador);
    if !codigo.ends_with('\n') {
        codigo.push('\n');
    }
    codigo.push_str("\n// ---- arnés generado por el taller (el jugador no lo ve) ----\n");
    codigo.push_str("#[allow(dead_code)]\nmod __arnes {\n");
    codigo.push_str(&format!("    pub const FICHA: &str = \"{ficha}\";\n"));
    codigo.push_str(
        "    pub fn comparar<T: PartialEq + std::fmt::Debug>(obtenido: T, esperado: T) {\n\
         \x20       if obtenido != esperado {\n\
         \x20           println!(\"{FICHA} fallo obtenido={obtenido:?} esperado={esperado:?}\");\n\
         \x20           std::process::exit(1);\n\
         \x20       }\n\
         \x20   }\n}\n\n",
    );
    codigo.push_str("#[allow(unused_imports)]\nmod __pruebas {\n    use super::*;\n    use super::__arnes::comparar;\n");
    for (n, prueba) in pruebas.iter().enumerate() {
        codigo.push_str(&format!("    pub fn prueba_{n}() {{\n"));
        for linea in prueba.codigo.lines() {
            codigo.push_str("        ");
            codigo.push_str(linea);
            codigo.push('\n');
        }
        codigo.push_str("    }\n");
    }
    codigo.push_str("}\n\nfn main() {\n");
    codigo.push_str("    let n = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok());\n");
    codigo.push_str("    match n {\n");
    for n in 0..pruebas.len() {
        codigo.push_str(&format!("        Some({n}) => __pruebas::prueba_{n}(),\n"));
    }
    codigo.push_str("        _ => std::process::exit(2),\n    }\n");
    codigo.push_str("    println!(\"{} ok\", __arnes::FICHA);\n}\n");
    Fuente { codigo, ficha }
}

/// Una ficha distinta en cada compilación. Es una barrera contra accidentes, no contra trampas.
pub(crate) fn nueva_ficha() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(
        "rc-{:08x}",
        (nanos as u64 ^ std::process::id() as u64) & 0xffff_ffff
    )
}
