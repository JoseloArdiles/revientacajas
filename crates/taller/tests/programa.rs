//! `Ejecutor::ejecutar_programa`: un programa completo con su propio `main`, sin arnés. Es lo que
//! usa `cargo xtask contenido --verificar` para comprobar lo que declara un reto (plan 6.8.3).
//!
//! Necesitan `rustc` con el objetivo `wasm32-wasip1`. Si no está, las pruebas lo dicen y no fallan.

use taller::compilar::compilar;
use taller::ejecutar::Ejecutor;
use taller::{Ejecucion, EstadoTaller, FinPrograma, Rustc, buscar_rustc};

fn rustc() -> Option<Rustc> {
    match buscar_rustc() {
        EstadoTaller::Listo { rustc } => Some(rustc),
        otro => {
            eprintln!("Sin taller en este equipo ({otro:?}): se saltan estas pruebas");
            None
        }
    }
}

/// Compila `codigo` y lo ejecuta una vez con esa entrada y esos argumentos.
fn ejecutar(rustc: &Rustc, codigo: &str, entrada: &str, argumentos: &[&str]) -> Ejecucion {
    let compilado = compilar(rustc, codigo).expect("el taller compila");
    assert!(compilado.compila, "{:#?}", compilado.diagnosticos);
    let ejecutor = Ejecutor::nuevo().expect("wasmtime arranca");
    let modulo = ejecutor
        .cargar(&compilado.wasm)
        .expect("wasmtime carga el programa");
    let argumentos: Vec<String> = argumentos.iter().map(|a| a.to_string()).collect();
    ejecutor.ejecutar_programa(&modulo, entrada, &argumentos)
}

#[test]
fn devuelve_la_salida_tal_cual() {
    let Some(rustc) = rustc() else { return };
    let ejecucion = ejecutar(
        &rustc,
        "fn main() {\n    println!(\"Dentro: 10\");\n    println!(\"Fuera: 5  \");\n}\n",
        "",
        &[],
    );
    assert_eq!(ejecucion.fin, FinPrograma::Termina);
    // Sin normalizar: los espacios del final siguen ahí. Normalizar es cosa de quien compara.
    assert_eq!(ejecucion.salida, "Dentro: 10\nFuera: 5  \n");
}

#[test]
fn un_panico_trae_su_linea_y_lo_impreso_antes() {
    let Some(rustc) = rustc() else { return };
    let codigo = "fn main() {\n    let botines = [100, 250, 400];\n    println!(\"antes\");\n    let i = botines.len();\n    println!(\"{}\", botines[i]);\n}\n";
    let ejecucion = ejecutar(&rustc, codigo, "", &[]);
    assert_eq!(ejecucion.salida, "antes\n");
    match ejecucion.fin {
        FinPrograma::Panico { mensaje, linea, .. } => {
            assert_eq!(linea, Some(5));
            assert_eq!(
                mensaje,
                "index out of bounds: the len is 3 but the index is 3"
            );
        }
        otro => panic!("se esperaba un pánico, llegó {otro:?}"),
    }
    // La ruta es la de un proyecto de Cargo, como en la terminal del jugador.
    assert!(
        ejecucion.errores.contains("src/main.rs:5:"),
        "{}",
        ejecucion.errores
    );
}

#[test]
fn recibe_entrada_y_argumentos_y_devuelve_el_codigo_de_salida() {
    let Some(rustc) = rustc() else { return };
    let codigo = "use std::io::Read;\n\nfn main() {\n    let mut texto = String::new();\n    std::io::stdin().read_to_string(&mut texto).unwrap();\n    let extra: Vec<String> = std::env::args().skip(1).collect();\n    println!(\"{} {}\", texto.trim(), extra.join(\",\"));\n    std::process::exit(3);\n}\n";
    let ejecucion = ejecutar(&rustc, codigo, "lingotes\n", &["a", "b"]);
    assert_eq!(ejecucion.salida, "lingotes a,b\n");
    assert_eq!(ejecucion.fin, FinPrograma::Codigo { codigo: 3 });
}

#[test]
fn un_bucle_sin_fin_se_corta() {
    let Some(rustc) = rustc() else { return };
    let ejecucion = ejecutar(&rustc, "fn main() {\n    loop {}\n}\n", "", &[]);
    assert_eq!(ejecucion.fin, FinPrograma::SinTiempo);
}

#[test]
fn los_mensajes_de_rustc_dicen_src_main_rs() {
    let Some(rustc) = rustc() else { return };
    let compilado = compilar(&rustc, "fn main() {\n    let x: u8 = \"no\";\n}\n").unwrap();
    assert!(!compilado.compila);
    let error = &compilado.diagnosticos[0];
    assert_eq!(error.codigo.as_deref(), Some("E0308"));
    assert_eq!(error.linea, Some(2));
    assert!(
        error.texto.contains("--> src/main.rs:2:"),
        "{}",
        error.texto
    );
}

/// `rustc` lo apunta en el archivo de `assert_eq!`, dentro de su biblioteca. Quien juega solo tiene su línea.
#[test]
fn lo_que_falla_dentro_de_un_assert_se_dice_en_la_linea_que_lo_usa() {
    let Some(rustc) = rustc() else { return };
    let codigo = "enum Pista {\n    Cerca,\n}\n\nfn main() {\n    assert_eq!(\n        Pista::Cerca,\n        Pista::Cerca\n    );\n}\n";
    let compilado = compilar(&rustc, codigo).expect("el taller responde");
    let errores = compilado.diagnosticos.iter().filter(|d| d.nivel == "error");
    let errores: Vec<_> = errores
        .map(|d| (d.codigo.as_deref(), d.archivo.as_deref(), d.linea))
        .collect();
    let aqui = |codigo| (Some(codigo), Some("src/main.rs"), Some(6));
    assert_eq!(errores, [aqui("E0369"), aqui("E0277"), aqui("E0277")]);
    // Y ninguna parte de su ficha habla de otro archivo.
    let partes = compilado.diagnosticos.iter().flat_map(|d| &d.partes);
    let de_fuera: Vec<_> = partes.filter_map(|p| p.archivo.as_ref()).collect();
    assert!(de_fuera.is_empty(), "{de_fuera:?}");
}

/// Una biblioteca que solo se prueba desde `tests/` no tiene ninguna prueba dentro, y no por eso avisa de nada.
#[test]
fn un_programa_sin_pruebas_se_prueba_sin_avisos() {
    let Some(rustc) = rustc() else { return };
    let informe = taller::propias::probar(&rustc, "pub fn abrir() -> u8 {\n    7\n}\n");
    assert!(informe.compila);
    assert!(
        informe.diagnosticos.is_empty(),
        "{:#?}",
        informe.diagnosticos
    );
}

/// El `use` que propone `rustc` va delante del `#[test]`, como con `cargo test`, y no entre él y su función.
#[test]
fn la_ayuda_de_rustc_no_separa_una_prueba_de_su_test() {
    let Some(rustc) = rustc() else { return };
    let codigo = "pub fn abrir() -> u8 {\n    7\n}\n\nmod tests {\n    #[test]\n    fn abre() {\n        assert_eq!(abrir(), 7);\n    }\n}\n";
    let informe = taller::propias::probar(&rustc, codigo);
    let [error] = informe.diagnosticos.as_slice() else {
        panic!("{:#?}", informe.diagnosticos);
    };
    assert_eq!(error.codigo.as_deref(), Some("E0425"));
    assert!(
        error.texto.contains("6 +     use crate::abrir;"),
        "{}",
        error.texto
    );
    assert!(!error.texto.contains("#[cold]"), "{}", error.texto);
}
