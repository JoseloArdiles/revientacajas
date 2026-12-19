//! Los programas de los casos del *spike* S10. Los comparten las pruebas (`criterios_s10.rs`) y el
//! programa de la prueba en Windows Sandbox (`examples/prueba_sandbox_s10.rs`), para que el
//! Sandbox pruebe exactamente lo mismo que la CI.

#![allow(dead_code)]

use std::collections::BTreeMap;

use taller::cerradura::Turno;
use taller::{Archivo, Capacidades};

/// Código del jugador con sus propias pruebas. Trae su `main`, como un programa de verdad.
pub const CON_PRUEBAS: &str = r#"fn sacar(cajas: &mut Vec<u32>) -> u32 {
    if cajas.len() > 3 {
        panic!("la caja está llena");
    }
    cajas.pop().expect("la caja está vacía")
}

fn main() {
    let mut cajas = vec![1, 2];
    println!("{}", sacar(&mut cajas));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "vacía")]
    fn panico_esperado() {
        sacar(&mut Vec::new());
    }

    #[test]
    #[should_panic(expected = "vacía")]
    fn panico_con_otro_mensaje() {
        sacar(&mut vec![1, 2, 3, 4]);
    }

    #[test]
    #[should_panic(expected = "vacía")]
    fn sin_panico() {
        sacar(&mut vec![7]);
    }

    #[test]
    #[should_panic]
    fn cualquier_panico() {
        sacar(&mut vec![1, 2, 3, 4]);
    }

    #[test]
    fn saca_la_ultima() {
        assert_eq!(sacar(&mut vec![1, 2]), 2);
    }

    #[test]
    fn falla_un_assert() {
        assert_eq!(sacar(&mut vec![1, 2]), 1);
    }

    #[test]
    fn devuelve_error() -> Result<(), String> {
        Err(String::from("sin llave"))
    }

    #[test]
    #[ignore]
    fn lenta() {}

    #[test]
    fn bucle_sin_fin() {
        loop {}
    }

    #[test]
    fn despues_del_bucle() {
        assert_eq!(sacar(&mut vec![5]), 5);
    }
}

#[test]
fn en_la_raiz() {
    assert!(sacar(&mut vec![3]) == 3);
}
"#;

pub fn capacidades_del_chivato() -> Capacidades {
    Capacidades {
        archivos: BTreeMap::from([(
            "radio-policia.txt".to_string(),
            "Atención, patrulla 3.\nSospechoso en el Banco Central.\nEl banco cierra a las 8.\n"
                .to_string(),
        )]),
        entorno: BTreeMap::from([("IGNORAR_MAYUSCULAS".to_string(), "1".to_string())]),
    }
}

/// «El chivato», la fase 5: busca una palabra en la radio de la policía.
pub const CHIVATO: &str = r#"use std::env;
use std::fs;
use std::process;

fn main() {
    let argumentos: Vec<String> = env::args().collect();
    if argumentos.len() < 2 {
        eprintln!("Uso: chivato <palabra>");
        process::exit(2);
    }
    let palabra = &argumentos[1];
    let ignorar = env::var("IGNORAR_MAYUSCULAS").is_ok();
    let radio = match fs::read_to_string("radio-policia.txt") {
        Ok(texto) => texto,
        Err(error) => {
            eprintln!("No puedo leer la radio: {error}");
            process::exit(1);
        }
    };
    for linea in radio.lines() {
        let coincide = if ignorar {
            linea.to_lowercase().contains(&palabra.to_lowercase())
        } else {
            linea.contains(palabra.as_str())
        };
        if coincide {
            println!("{linea}");
        }
    }
    println!("variables: {}", env::vars().count());
}
"#;

/// Intenta salir de la carpeta, escribir en ella y abrir un archivo que no existe, y escribe cada
/// error tal cual (`Display` y `Debug`), como los vería el jugador.
pub const INTRUSO: &str = r#"use std::fs::{self, File, OpenOptions};

fn contar(que: &str, resultado: std::io::Result<String>) {
    match resultado {
        Ok(texto) => println!("{que} => ABIERTO ({} bytes)", texto.len()),
        Err(error) => println!("{que} => {error} | {error:?} | {:?}", error.kind()),
    }
}

fn main() {
    contar("leer radio-policia.txt", fs::read_to_string("radio-policia.txt"));
    contar("leer C:\\Windows\\win.ini", fs::read_to_string("C:\\Windows\\win.ini"));
    contar("leer C:/Windows/win.ini", fs::read_to_string("C:/Windows/win.ini"));
    contar("leer /C:/Windows/win.ini", fs::read_to_string("/C:/Windows/win.ini"));
    contar("leer ../secreto.txt", fs::read_to_string("../secreto.txt"));
    contar("leer /etc/passwd", fs::read_to_string("/etc/passwd"));
    contar("read_to_string no-existe.txt", fs::read_to_string("no-existe.txt"));
    contar("File::open no-existe.txt", File::open("no-existe.txt").map(|_| String::new()));
    contar("escribir nuevo.txt", fs::write("nuevo.txt", "hola").map(|_| String::new()));
    contar(
        "añadir a radio-policia.txt",
        OpenOptions::new().append(true).open("radio-policia.txt").map(|_| String::new()),
    );
    contar("borrar radio-policia.txt", fs::remove_file("radio-policia.txt").map(|_| String::new()));
    contar("crear carpeta", fs::create_dir("escondite").map(|_| String::new()));
}
"#;

/// La cerradura del Jefe (la de referencia): `#` en su sitio, `~` en otro sitio, `.` no está.
pub fn cerradura_del_jefe(secreto: &str, intento: &str) -> String {
    if intento.chars().count() != secreto.chars().count() {
        return "ERROR longitud".into();
    }
    if !intento.chars().all(|c| c.is_ascii_digit()) {
        return "ERROR digito".into();
    }
    secreto
        .chars()
        .zip(intento.chars())
        .map(|(s, i)| {
            if s == i {
                '#'
            } else if secreto.contains(i) {
                '~'
            } else {
                '.'
            }
        })
        .collect()
}

/// La cerradura del jugador. `CONTAINS` cambia en el impostor.
pub const CERRADURA: &str = r#"use std::io::BufRead;

fn pistas(secreto: &str, intento: &str) -> String {
    if intento.chars().count() != secreto.chars().count() {
        return String::from("ERROR longitud");
    }
    if !intento.chars().all(|c| c.is_ascii_digit()) {
        return String::from("ERROR digito");
    }
    let mut fila = String::new();
    for (i, (s, c)) in secreto.chars().zip(intento.chars()).enumerate() {
        if s == c {
            fila.push('#');
        } else if CONTAINS {
            fila.push('~');
        } else {
            fila.push('.');
        }
    }
    fila
}

fn main() {
    for linea in std::io::stdin().lock().lines() {
        let linea = linea.unwrap();
        let (secreto, intento) = linea.split_once(' ').unwrap_or((&linea, ""));
        println!("{}", pistas(secreto, intento));
    }
}
"#;

pub fn turnos() -> Vec<Turno> {
    [
        ("4072", "1234"),
        ("4072", "7042"),
        ("4072", "40"),
        ("4072", "4x72"),
        ("4072", "4072"),
    ]
    .iter()
    .map(|(s, i)| Turno {
        secreto: s.to_string(),
        intento: i.to_string(),
    })
    .collect()
}

pub const ETAPA05: &str = include_str!("../../../../examples/etapa05_azar.rs");

/// El código secreto que enseña la alarma: `El código era [4, 0, 7, 2]` → `"4072"`.
pub fn codigo_de_la_alarma(salida: &str) -> Option<String> {
    let lista = salida.split("El código era [").nth(1)?.split(']').next()?;
    Some(lista.split(", ").collect())
}

pub fn banda_y_tienda(main: &str) -> Vec<Archivo> {
    vec![
        Archivo::new("src/main.rs", main),
        Archivo::new(
            "src/banda.rs",
            "pub struct Miembro {\n    pub alias: String,\n}\n\npub fn la_banda() -> Vec<Miembro> {\n    vec![Miembro { alias: String::from(\"Reme\") }, Miembro { alias: String::from(\"Tuerto\") }]\n}\n",
        ),
        Archivo::new(
            "src/tienda.rs",
            "pub fn precio(herramienta: &str) -> u32 {\n    match herramienta {\n        \"ganzúa\" => 30,\n        _ => 99,\n    }\n}\n",
        ),
    ]
}

pub const MAIN_TRES_ARCHIVOS: &str = "mod banda;\nmod tienda;\n\nfn main() {\n    for miembro in banda::la_banda() {\n        println!(\"{} paga {}\", miembro.alias, tienda::precio(\"ganzúa\"));\n    }\n}\n";
