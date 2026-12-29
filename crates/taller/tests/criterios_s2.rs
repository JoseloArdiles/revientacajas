//! Los criterios del *spike* S2 (plan maestro 6.13 y tabla de 6.10.8), con el Rust de este equipo.
//!
//! Necesitan `rustc` con el objetivo `wasm32-wasip1`. Si no está, las pruebas lo dicen y no fallan.

use std::time::Instant;

use taller::{EstadoTaller, InformeTaller, Prueba, ResultadoPrueba, Rustc, buscar_rustc, probar};

fn rustc() -> Option<Rustc> {
    match buscar_rustc() {
        EstadoTaller::Listo { rustc } => Some(rustc),
        otro => {
            eprintln!("Sin taller en este equipo ({otro:?}): se saltan las pruebas de S2");
            None
        }
    }
}

fn prueba(nombre: &str, codigo: &str) -> Prueba {
    Prueba {
        nombre: nombre.into(),
        codigo: codigo.into(),
    }
}

const CODIGO: &str = r#"fn sumar(a: u32, b: u32) -> u32 {
    a + b
}

fn bucle_infinito() {
    loop {}
}

fn caja_vacia() {
    let cajas: Vec<u32> = Vec::new();
    if cajas.is_empty() {
        panic!("la caja está vacía\nY esta es la segunda línea del mensaje");
    }
}

fn gritar() {
    let linea = "A".repeat(1023);
    for _ in 0..10 * 1024 {
        println!("{linea}");
    }
}

fn sin_fin(n: u64) -> u64 {
    sin_fin(n + 1) + 1
}

fn bomba() -> usize {
    let v = vec![1u8; 1 << 30];
    v.len()
}
"#;

fn informe_completo(rustc: &Rustc) -> (InformeTaller, u128) {
    let pruebas = vec![
        prueba("Hola: 2 + 3", "comparar(sumar(2, 3), 5);"),
        prueba("Bucle infinito", "bucle_infinito();"),
        prueba("Después del bucle", "comparar(sumar(1, 1), 2);"),
        prueba("Pánico", "caja_vacia();"),
        prueba("Después del pánico", "comparar(sumar(4, 4), 8);"),
        prueba("Salida de 10 MB", "gritar();"),
        prueba("Recursión sin fin", "let _ = sin_fin(0);"),
        prueba("Bomba de memoria", "let _ = bomba();"),
        prueba("Comparación que falla", "comparar(sumar(2, 2), 5);"),
    ];
    let inicio = Instant::now();
    let informe = probar(rustc, CODIGO, &pruebas);
    (informe, inicio.elapsed().as_millis())
}

#[test]
fn criterios_de_ejecucion() {
    let Some(rustc) = rustc() else { return };
    let (informe, ms) = informe_completo(&rustc);
    println!("rustc: {}", rustc.version);
    println!(
        "compilación {} ms, total {} ms ({ms} ms medidos fuera)",
        informe.ms_compilacion, informe.ms_total
    );
    for (nombre, resultado) in &informe.pruebas {
        match resultado {
            ResultadoPrueba::SalidaDemasiadoLarga { salida } => {
                println!(
                    "  {nombre}: SalidaDemasiadoLarga ({} bytes guardados)",
                    salida.len()
                )
            }
            otro => println!("  {nombre}: {otro:?}"),
        }
    }
    assert!(
        informe.compila,
        "debería compilar: {:#?}",
        informe.diagnosticos
    );
    let r = |i: usize| &informe.pruebas[i].1;

    assert!(matches!(r(0), ResultadoPrueba::Pasa { .. }), "hola");
    assert!(
        matches!(r(1), ResultadoPrueba::SinTiempo { .. }),
        "bucle infinito"
    );
    assert!(
        matches!(r(2), ResultadoPrueba::Pasa { .. }),
        "la prueba siguiente al bucle se ejecuta"
    );
    match r(3) {
        ResultadoPrueba::Panico { mensaje, linea, .. } => {
            assert!(mensaje.contains("la caja está vacía"), "{mensaje}");
            assert!(
                mensaje.contains("segunda línea"),
                "el mensaje llega entero: {mensaje}"
            );
            assert_eq!(*linea, Some(12));
        }
        otro => panic!("pánico esperado, llegó {otro:?}"),
    }
    assert!(
        matches!(r(4), ResultadoPrueba::Pasa { .. }),
        "el pánico no oculta la prueba siguiente"
    );
    match r(5) {
        ResultadoPrueba::SalidaDemasiadoLarga { salida } => {
            assert!(salida.len() <= taller::ejecutar::SALIDA_MAXIMA);
            assert!(
                salida.len() > 60 * 1024,
                "se guarda lo que cabe: {}",
                salida.len()
            );
        }
        otro => panic!("salida demasiado larga esperada, llegó {otro:?}"),
    }
    assert_eq!(r(6), &ResultadoPrueba::PilaAgotada, "recursión sin fin");
    assert_eq!(r(7), &ResultadoPrueba::SinMemoria, "bomba de memoria");
    assert_eq!(
        r(8),
        &ResultadoPrueba::Falla {
            obtenido: "4".into(),
            esperado: "5".into()
        },
        "comparación que falla"
    );
}

#[test]
fn el_bucle_infinito_se_corta_en_dos_segundos() {
    let Some(rustc) = rustc() else { return };
    let pruebas = vec![prueba("Bucle", "bucle_infinito();")];
    let informe = probar(&rustc, CODIGO, &pruebas);
    let ResultadoPrueba::SinTiempo { ms } = informe.pruebas[0].1 else {
        panic!("se esperaba SinTiempo: {:?}", informe.pruebas[0].1);
    };
    println!("bucle cortado a los {ms} ms de empezar la prueba");
    assert!(ms <= 2_000, "se cortó a los {ms} ms");
}

#[test]
fn rechaza_leer_un_archivo_al_compilar() {
    let Some(rustc) = rustc() else { return };
    let codigo =
        "fn main() {}\nfn leer() -> &'static str { include_str!(\"C:/Windows/win.ini\") }\n";
    let informe = probar(&rustc, codigo, &[prueba("x", "let _ = leer();")]);
    let rechazo = informe.rechazo.expect("el prefiltro lo rechaza");
    println!("rechazo: {rechazo}");
    assert!(rechazo.contains("Línea 2") && rechazo.contains("include_str!"));
    assert!(!informe.compila);
}

#[test]
fn un_error_de_compilacion_llega_con_su_linea() {
    let Some(rustc) = rustc() else { return };
    let codigo = "fn doble(n: u32) -> u32 {\n    let x: u32 = \"dos\";\n    n * x\n}\n";
    let informe = probar(&rustc, codigo, &[prueba("doble", "comparar(doble(2), 4);")]);
    assert!(!informe.compila);
    let error = informe
        .diagnosticos
        .iter()
        .find(|d| d.nivel == "error")
        .expect("un error");
    println!("{}", error.texto);
    assert_eq!(error.codigo.as_deref(), Some("E0308"));
    assert_eq!(error.linea, Some(2));
}
