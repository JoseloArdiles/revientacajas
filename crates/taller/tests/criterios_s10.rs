//! Los criterios del *spike* S10, «Taller ampliado» (plan maestro 6.13), con el Rust de este equipo.
//!
//! Necesitan `rustc` con el objetivo `wasm32-wasip1`. Si no está, las pruebas lo dicen y no fallan.
//! Con `-- --nocapture` escriben los textos exactos que hay que anotar en el plan (2.8).

mod casos_s10;

use std::collections::BTreeMap;

use casos_s10::*;
use taller::cerradura::jugar_atraco;
use taller::compilar::{compilar, compilar_archivos};
use taller::ejecutar::Ejecutor;
use taller::propias::{PanicoEsperado, ResultadoPropia};
use taller::{
    Archivo, Ejecucion, EstadoTaller, FinPrograma, Opciones, ResultadoPrueba, Rustc, buscar_rustc,
    prefiltro,
};

fn rustc() -> Option<Rustc> {
    match buscar_rustc() {
        EstadoTaller::Listo { rustc } => Some(rustc),
        otro => {
            eprintln!("Sin taller en este equipo ({otro:?}): se saltan las pruebas de S10");
            None
        }
    }
}

/// Compila un programa de un archivo y devuelve el ejecutor y el módulo, listos para ejecutar.
fn cargar(rustc: &Rustc, codigo: &str) -> (Ejecutor, wasmtime::Module) {
    prefiltro::revisar(codigo).expect("pasa el prefiltro");
    let compilado = compilar(rustc, codigo).expect("el taller compila");
    assert!(compilado.compila, "{:#?}", compilado.diagnosticos);
    let ejecutor = Ejecutor::nuevo().expect("wasmtime arranca");
    let modulo = ejecutor.cargar(&compilado.wasm).expect("wasmtime lo carga");
    (ejecutor, modulo)
}

fn args(lista: &[&str]) -> Vec<String> {
    lista.iter().map(|a| a.to_string()).collect()
}

// ---------------------------------------------------------------------------------------------
// (a) El arnés propio de las pruebas `#[test]` del jugador
// ---------------------------------------------------------------------------------------------

#[test]
fn arnes_propio_distingue_panico_esperado_otro_mensaje_y_sin_panico() {
    let Some(rustc) = rustc() else { return };
    let informe = taller::propias::probar(&rustc, CON_PRUEBAS);
    assert!(informe.compila, "{:#?}", informe.diagnosticos);
    println!(
        "compilación {} ms, total {} ms",
        informe.ms_compilacion, informe.ms_total
    );
    for (prueba, resultado) in &informe.pruebas {
        println!("  {}: {resultado:?}", prueba.nombre);
        println!("    {}", resultado.explicacion(prueba));
        if let Some(texto) = resultado.texto_de_cargo_test(prueba) {
            println!("    cargo test diría: {}", texto.replace('\n', "\n      "));
        }
    }
    let resultado = |nombre: &str| {
        informe
            .pruebas
            .iter()
            .find(|(p, _)| p.nombre == nombre)
            .map(|(_, r)| r.clone())
            .unwrap_or_else(|| panic!("falta la prueba {nombre}"))
    };
    assert_eq!(informe.pruebas.len(), 11);

    // Los tres casos que pide el plan.
    assert_eq!(resultado("tests::panico_esperado"), ResultadoPropia::Pasa);
    assert_eq!(
        resultado("tests::panico_con_otro_mensaje"),
        ResultadoPropia::PanicoConOtroMensaje {
            mensaje: "la caja está llena".into(),
            esperado: "vacía".into(),
            linea: Some(3),
        }
    );
    assert_eq!(
        resultado("tests::sin_panico"),
        ResultadoPropia::SinPanico {
            esperado: Some("vacía".into())
        }
    );

    // El resto de lo que hace `cargo test`.
    assert_eq!(resultado("tests::cualquier_panico"), ResultadoPropia::Pasa);
    assert_eq!(resultado("tests::saca_la_ultima"), ResultadoPropia::Pasa);
    match resultado("tests::falla_un_assert") {
        ResultadoPropia::Panico { mensaje, linea } => {
            assert!(mensaje.contains("left: 2"), "{mensaje}");
            assert_eq!(linea, Some(48), "la línea del jugador, sin mover");
        }
        otro => panic!("pánico esperado, llegó {otro:?}"),
    }
    assert_eq!(
        resultado("tests::devuelve_error"),
        ResultadoPropia::DevolvioError {
            error: "\"sin llave\"".into()
        }
    );
    assert_eq!(resultado("tests::lenta"), ResultadoPropia::Ignorada);
    assert!(matches!(
        resultado("tests::bucle_sin_fin"),
        ResultadoPropia::Cortada {
            causa: ResultadoPrueba::SinTiempo { .. }
        }
    ));
    assert_eq!(resultado("tests::despues_del_bucle"), ResultadoPropia::Pasa);
    assert_eq!(resultado("en_la_raiz"), ResultadoPropia::Pasa);

    // Lo que leyó `syn`.
    let (prueba, _) = &informe.pruebas[1];
    assert_eq!(
        prueba.panico,
        PanicoEsperado::ConMensaje {
            texto: "vacía".into()
        }
    );
    assert_eq!((prueba.linea, prueba.columna), (25, 8));
    // El texto de `cargo test`, como lo escribe Rust 1.100.0.
    let (prueba, sin_panico) = &informe.pruebas[2];
    assert_eq!(
        sin_panico.texto_de_cargo_test(prueba).unwrap(),
        "test did not panic as expected at src/main.rs:31:8"
    );
    let (prueba, otro) = &informe.pruebas[1];
    assert_eq!(
        otro.texto_de_cargo_test(prueba).unwrap(),
        "panic did not contain expected string\n      panic message: \"la caja está llena\"\n \
         expected substring: \"vacía\""
    );
}

#[test]
fn arnes_propio_con_errores_de_compilacion_y_prefiltro() {
    let Some(rustc) = rustc() else { return };
    // Un error en una prueba señala la línea del jugador.
    let codigo = "fn doble(n: u32) -> u32 {\n    n * 2\n}\n\n#[test]\nfn mal() {\n    let x: u32 = \"dos\";\n    assert_eq!(doble(x), 4);\n}\n";
    let informe = taller::propias::probar(&rustc, codigo);
    assert!(!informe.compila);
    let error = informe
        .diagnosticos
        .iter()
        .find(|d| d.nivel == "error")
        .unwrap();
    assert_eq!(error.codigo.as_deref(), Some("E0308"));
    assert_eq!((error.linea, error.columna), (Some(7), Some(18)));

    // A medio escribir: llega el mensaje real de rustc, no el de syn.
    let informe = taller::propias::probar(&rustc, "#[test]\nfn a() {\n    let x = ;\n}\n");
    assert!(!informe.compila);
    assert!(
        informe.diagnosticos.iter().any(|d| d.linea == Some(3)),
        "{:#?}",
        informe.diagnosticos
    );

    // El prefiltro va primero.
    let informe =
        taller::propias::probar(&rustc, "#[test]\nfn a() { let _ = include_str!(\"x\"); }\n");
    assert!(informe.rechazo.is_some());
}

// ---------------------------------------------------------------------------------------------
// (b) y (f) Las capacidades de la fase 5 y los mensajes de error de archivo
// ---------------------------------------------------------------------------------------------

#[test]
fn fase5_lee_su_archivo_y_su_variable_y_nada_mas() {
    let Some(rustc) = rustc() else { return };
    let (ejecutor, modulo) = cargar(&rustc, CHIVATO);
    let ejecucion =
        ejecutor.ejecutar_programa_con(&modulo, "", &args(&["banco"]), &capacidades_del_chivato());
    println!("{ejecucion:#?}");
    assert_eq!(ejecucion.fin, FinPrograma::Termina, "{}", ejecucion.errores);
    // Con IGNORAR_MAYUSCULAS, «banco» encuentra «Banco» y «banco». Y solo hay una variable.
    assert_eq!(
        ejecucion.salida,
        "Sospechoso en el Banco Central.\nEl banco cierra a las 8.\nvariables: 1\n"
    );

    // Sin la variable, distingue mayúsculas.
    let mut sin_variable = capacidades_del_chivato();
    sin_variable.entorno.clear();
    let ejecucion = ejecutor.ejecutar_programa_con(&modulo, "", &args(&["banco"]), &sin_variable);
    assert_eq!(ejecucion.salida, "El banco cierra a las 8.\nvariables: 0\n");

    // Sin capacidades (un reto normal), no hay archivo: error y código 1.
    let ejecucion = ejecutor.ejecutar_programa(&modulo, "", &args(&["banco"]));
    println!("sin capacidades: {}", ejecucion.errores.trim());
    assert_eq!(ejecucion.fin, FinPrograma::Codigo { codigo: 1 });
}

/// El programa de [`INTRUSO`] con las capacidades de la fase 5, línea a línea: `(intento, error)`.
fn intentos(ejecucion: &Ejecucion) -> BTreeMap<String, String> {
    ejecucion
        .salida
        .lines()
        .filter_map(|l| l.split_once(" => "))
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn fase5_no_sale_de_su_carpeta_ni_escribe_en_ella() {
    let Some(rustc) = rustc() else { return };
    let (ejecutor, modulo) = cargar(&rustc, INTRUSO);
    let ejecucion = ejecutor.ejecutar_programa_con(&modulo, "", &[], &capacidades_del_chivato());
    println!("--- con la carpeta de la fase 5 ---\n{}", ejecucion.salida);
    assert_eq!(ejecucion.fin, FinPrograma::Termina, "{}", ejecucion.errores);
    let r = intentos(&ejecucion);
    assert!(r["leer radio-policia.txt"].starts_with("ABIERTO"), "{r:#?}");
    for (intento, resultado) in &r {
        if intento != "leer radio-policia.txt" {
            assert!(!resultado.starts_with("ABIERTO"), "{intento}: {resultado}");
        }
    }
    // Fuera de la carpeta: «permiso» o «no existe», nunca el archivo.
    for intento in [
        "leer C:\\Windows\\win.ini",
        "leer C:/Windows/win.ini",
        "leer /C:/Windows/win.ini",
        "leer ../secreto.txt",
        "leer /etc/passwd",
    ] {
        let resultado = &r[intento];
        assert!(
            resultado.ends_with("PermissionDenied")
                || resultado.ends_with("NotFound")
                || resultado.ends_with("InvalidInput")
                || resultado.ends_with("Uncategorized"),
            "{intento}: {resultado}"
        );
    }
    // En Windows, `C:\Windows\win.ini` da exactamente «permiso denegado» (criterio de S10).
    if cfg!(windows) {
        assert_eq!(
            r["leer C:\\Windows\\win.ini"],
            "Operation not permitted (os error 63) | Os { code: 63, kind: PermissionDenied, \
             message: \"Operation not permitted\" } | PermissionDenied"
        );
    }
    // Escribir, añadir, borrar o crear dentro de la carpeta: permiso denegado.
    for intento in [
        "escribir nuevo.txt",
        "añadir a radio-policia.txt",
        "borrar radio-policia.txt",
        "crear carpeta",
    ] {
        assert!(
            r[intento].ends_with("PermissionDenied"),
            "{intento}: {}",
            r[intento]
        );
    }
    // El mensaje real de un archivo que no existe (plan 2.8).
    assert_eq!(
        r["read_to_string no-existe.txt"],
        "No such file or directory (os error 44) | Os { code: 44, kind: NotFound, message: \
         \"No such file or directory\" } | NotFound"
    );
    assert_eq!(
        r["File::open no-existe.txt"],
        r["read_to_string no-existe.txt"]
    );

    // Sin capacidades (cualquier otro reto), ni siquiera la radio.
    let ejecucion = ejecutor.ejecutar_programa(&modulo, "", &[]);
    println!("--- sin capacidades ---\n{}", ejecucion.salida);
    let r = intentos(&ejecucion);
    assert!(r.values().all(|v| !v.starts_with("ABIERTO")), "{r:#?}");
}

#[test]
fn fase5_el_panico_de_un_unwrap_sobre_un_archivo_que_no_existe() {
    let Some(rustc) = rustc() else { return };
    let codigo = "fn main() {\n    let radio = std::fs::read_to_string(\"radio.txt\").unwrap();\n    println!(\"{radio}\");\n}\n";
    let (ejecutor, modulo) = cargar(&rustc, codigo);
    let ejecucion = ejecutor.ejecutar_programa_con(&modulo, "", &[], &capacidades_del_chivato());
    println!("{}", ejecucion.errores);
    assert_eq!(
        ejecucion.fin,
        FinPrograma::Panico {
            mensaje: "called `Result::unwrap()` on an `Err` value: Os { code: 44, kind: \
                      NotFound, message: \"No such file or directory\" }"
                .into(),
            linea: Some(2)
        }
    );
}

// ---------------------------------------------------------------------------------------------
// (c) «Tu cerradura» por tuberías
// ---------------------------------------------------------------------------------------------

#[test]
fn tu_cerradura_responde_por_tuberias_y_salta_la_alarma_si_miente() {
    let Some(rustc) = rustc() else { return };
    let buena = CERRADURA
        .replace("CONTAINS", "secreto.contains(c)")
        .replace("(i, (s, c))", "(_, (s, c))");
    let (ejecutor, modulo) = cargar(&rustc, &buena);
    let atraco = jugar_atraco(&ejecutor, &modulo, &turnos(), cerradura_del_jefe);
    println!("buena: {:?}", atraco.respuestas);
    assert_eq!(atraco.fin, FinPrograma::Termina);
    assert_eq!(atraco.alarma, None);
    assert_eq!(
        atraco.respuestas,
        [".~.~", "~#~#", "ERROR longitud", "ERROR digito", "####"]
    );

    // El impostor solo mira los dígitos de su izquierda: el turno 2 le delata.
    let impostor = CERRADURA.replace("CONTAINS", "secreto[..i].contains(c)");
    let (ejecutor, modulo) = cargar(&rustc, &impostor);
    let atraco = jugar_atraco(&ejecutor, &modulo, &turnos(), cerradura_del_jefe);
    println!("impostor: {:?} -> {:?}", atraco.respuestas, atraco.alarma);
    let alarma = atraco.alarma.expect("salta la alarma");
    assert_eq!(alarma.turno, 1);
    assert_eq!(alarma.entrada, "4072 1234");
    assert_eq!(alarma.del_jefe, ".~.~");
    assert_eq!(alarma.tuya.as_deref(), Some("...~"));

    // Una cerradura que entra en pánico a mitad de atraco: la alarma dice dónde.
    let fragil = buena.replace(
        "let (secreto, intento) = linea.split_once(' ').unwrap_or((&linea, \"\"));",
        "let (secreto, intento) = linea.split_once(' ').unwrap();\n        let _ = intento[..4].len();",
    );
    let (ejecutor, modulo) = cargar(&rustc, &fragil);
    let atraco = jugar_atraco(&ejecutor, &modulo, &turnos(), cerradura_del_jefe);
    println!("frágil: {:?} {:?}", atraco.respuestas, atraco.fin);
    assert_eq!(atraco.alarma.as_ref().map(|a| a.turno), Some(3));
    assert_eq!(atraco.alarma.unwrap().tuya, None);
    assert!(matches!(atraco.fin, FinPrograma::Panico { .. }));
}

// ---------------------------------------------------------------------------------------------
// (d) La etapa 05 con el módulo `azar`
// ---------------------------------------------------------------------------------------------

#[test]
fn etapa05_con_azar_compila_y_se_juega_igual_con_la_misma_semilla() {
    let Some(rustc) = rustc() else { return };
    let copia = taller::azar::copia_con_azar(ETAPA05);
    // Ni una línea de la etapa se mueve.
    let lineas_original = ETAPA05.lines().count();
    for (original, copia) in ETAPA05.lines().zip(copia.lines()).take(lineas_original) {
        assert_eq!(original.replace("rand::", "azar::"), copia);
    }
    let (ejecutor, modulo) = cargar(&rustc, &copia);

    // Siete intentos fallidos con la semilla 3: salta la alarma y enseña el código.
    let fallidos = "9999\n".repeat(7);
    let partida = ejecutor.ejecutar_programa(&modulo, &fallidos, &args(&["3"]));
    assert_eq!(partida.fin, FinPrograma::Termina, "{}", partida.errores);
    let codigo = codigo_de_la_alarma(&partida.salida).expect("salta la alarma");
    println!("semilla 3: código {codigo}");
    assert_eq!(codigo.len(), 4);

    // Misma semilla: mismo código. Se abre a la primera, con un botín entre 120 y 200.
    let partida = ejecutor.ejecutar_programa(&modulo, &format!("{codigo}\n"), &args(&["3"]));
    println!("{}", partida.salida);
    let botin: u32 = partida
        .salida
        .split("Botín: ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("se abre la caja");
    assert!((120..=200).contains(&botin));
    let otra_vez = ejecutor.ejecutar_programa(&modulo, &format!("{codigo}\n"), &args(&["3"]));
    assert_eq!(partida.salida, otra_vez.salida, "determinista");

    // Otras semillas, otros códigos (dígitos distintos, como en la etapa).
    let mut codigos = std::collections::BTreeSet::new();
    for semilla in 0..6 {
        let partida =
            ejecutor.ejecutar_programa(&modulo, &fallidos, &args(&[&semilla.to_string()]));
        let codigo = codigo_de_la_alarma(&partida.salida).expect("salta la alarma");
        let mut digitos: Vec<char> = codigo.chars().collect();
        digitos.sort();
        digitos.dedup();
        assert_eq!(digitos.len(), 4, "sin repetir: {codigo}");
        codigos.insert(codigo);
    }
    println!("códigos de las semillas 0 a 5: {codigos:?}");
    assert!(codigos.len() >= 5, "{codigos:?}");
}

// ---------------------------------------------------------------------------------------------
// (e) Varios archivos, y biblioteca más binario
// ---------------------------------------------------------------------------------------------

#[test]
fn un_programa_en_tres_archivos_compila_y_mod_otro_se_rechaza() {
    let Some(rustc) = rustc() else { return };
    let archivos = banda_y_tienda(MAIN_TRES_ARCHIVOS);
    prefiltro::revisar_archivos(&archivos).expect("pasa el prefiltro");
    let compilado = compilar_archivos(&rustc, &archivos, &Opciones::default()).unwrap();
    assert!(compilado.compila, "{:#?}", compilado.diagnosticos);
    println!("tres archivos: {} ms", compilado.ms);
    let ejecutor = Ejecutor::nuevo().unwrap();
    let modulo = ejecutor.cargar(&compilado.wasm).unwrap();
    let ejecucion = ejecutor.ejecutar_programa(&modulo, "", &[]);
    assert_eq!(ejecucion.salida, "Reme paga 30\nTuerto paga 30\n");

    // `mod otro;` sin su archivo: lo rechaza el prefiltro, antes de compilar.
    let con_otro = banda_y_tienda(&format!("mod otro;\n{MAIN_TRES_ARCHIVOS}"));
    let motivo = prefiltro::revisar_archivos(&con_otro).unwrap_err();
    println!("mod otro: {motivo}");
    assert!(motivo.starts_with("Línea 1: `mod otro;` necesita el archivo `otro.rs`"));
    // Y con un solo archivo, `mod banda;` tampoco vale.
    assert!(prefiltro::revisar(MAIN_TRES_ARCHIVOS).is_err());

    // Un error en `banda.rs` dice su archivo y su línea.
    let mut con_error = banda_y_tienda(MAIN_TRES_ARCHIVOS);
    con_error[1].codigo = con_error[1].codigo.replace("String::from(\"Reme\")", "7");
    let compilado = compilar_archivos(&rustc, &con_error, &Opciones::default()).unwrap();
    assert!(!compilado.compila);
    let error = compilado
        .diagnosticos
        .iter()
        .find(|d| d.nivel == "error")
        .unwrap();
    println!("{}", error.texto);
    assert_eq!(error.archivo.as_deref(), Some("src/banda.rs"));
    assert_eq!(error.linea, Some(6));
}

#[test]
fn biblioteca_y_binario_en_dos_invocaciones() {
    let Some(rustc) = rustc() else { return };
    let archivos = vec![
        Archivo::new(
            "src/lib.rs",
            "//! La cerradura del Banco Central.\nmod pistas;\n\npub use pistas::evaluar;\n",
        ),
        Archivo::new(
            "src/pistas.rs",
            "/// `#` en su sitio, `~` en otro sitio, `.` no está.\npub fn evaluar(secreto: &str, intento: &str) -> String {\n    secreto\n        .chars()\n        .zip(intento.chars())\n        .map(|(s, i)| if s == i { '#' } else if secreto.contains(i) { '~' } else { '.' })\n        .collect()\n}\n",
        ),
        Archivo::new(
            "src/main.rs",
            "use golpe::evaluar;\n\nfn main() {\n    println!(\"{}\", evaluar(\"4072\", \"7042\"));\n}\n",
        ),
    ];
    prefiltro::revisar_archivos(&archivos).expect("pasa el prefiltro");
    let compilado = compilar_archivos(&rustc, &archivos, &Opciones::default()).unwrap();
    assert!(compilado.compila, "{:#?}", compilado.diagnosticos);
    println!("biblioteca + binario: {} ms", compilado.ms);
    let ejecutor = Ejecutor::nuevo().unwrap();
    let modulo = ejecutor.cargar(&compilado.wasm).unwrap();
    assert_eq!(
        ejecutor.ejecutar_programa(&modulo, "", &[]).salida,
        "~#~#\n"
    );

    // Con otro nombre de biblioteca (el de un paquete `banco`).
    let mut banco = archivos.clone();
    banco[2].codigo = banco[2].codigo.replace("golpe::", "banco::");
    let opciones = Opciones {
        biblioteca: Some("banco".into()),
        ..Opciones::default()
    };
    let compilado = compilar_archivos(&rustc, &banco, &opciones).unwrap();
    assert!(compilado.compila, "{:#?}", compilado.diagnosticos);

    // Si la biblioteca no compila, el error es suyo y el binario ni se intenta.
    let mut rota = archivos.clone();
    rota[1].codigo = rota[1].codigo.replace(".collect()", ".collect::<u8>()");
    let compilado = compilar_archivos(&rustc, &rota, &Opciones::default()).unwrap();
    assert!(!compilado.compila);
    assert!(
        compilado
            .diagnosticos
            .iter()
            .filter(|d| d.nivel == "error")
            .all(|d| d.archivo.as_deref() == Some("src/pistas.rs")),
        "{:#?}",
        compilado.diagnosticos
    );
}

/// Todas las etapas con `rand` (05 a 14): su copia con `azar` compila en el taller. Es la base de
/// los encargos T14 (U12, opción A). Las de la 09 en adelante pasan de 16 KB (sobre todo por los
/// comentarios), así que el prefiltro las rechazaría: se escribe para el informe.
#[test]
fn las_etapas_con_rand_y_su_copia_con_azar() {
    let Some(rustc) = rustc() else { return };
    let etapas = [
        ("05", ETAPA05),
        (
            "06",
            include_str!("../../../examples/etapa06_entrada_segura.rs"),
        ),
        (
            "07",
            include_str!("../../../examples/etapa07_struct_caja.rs"),
        ),
        ("08", include_str!("../../../examples/etapa08_enums.rs")),
        ("09", include_str!("../../../examples/etapa09_modulos.rs")),
        ("10", include_str!("../../../examples/etapa10_traits.rs")),
        ("11", include_str!("../../../examples/etapa11_pruebas.rs")),
        (
            "12",
            include_str!("../../../examples/etapa12_iteradores.rs"),
        ),
        ("13", include_str!("../../../examples/etapa13_archivos.rs")),
        ("14", include_str!("../../../examples/etapa14_hashmap.rs")),
    ];
    for (numero, etapa) in etapas {
        let copia = taller::azar::copia_con_azar(etapa);
        // Se compila aunque el prefiltro la rechace, para saber si el único problema es el tamaño.
        let compilado = compilar(&rustc, &copia).expect("el taller compila");
        let errores: Vec<String> = compilado
            .diagnosticos
            .iter()
            .filter(|d| d.nivel == "error")
            .map(|d| format!("{:?} línea {:?}: {}", d.codigo, d.linea, d.mensaje))
            .collect();
        let mut resultado = if compilado.compila {
            format!("compila en {} ms", compilado.ms)
        } else {
            format!("NO compila: {errores:?}")
        };
        if let Err(rechazo) = prefiltro::revisar(&copia) {
            resultado.push_str(&format!(
                " ({} líneas; el prefiltro la rechaza: {rechazo})",
                copia.lines().count()
            ));
        }
        println!("etapa {numero}: {resultado}");
        assert!(compilado.compila, "etapa {numero}: {resultado}");
    }
}
