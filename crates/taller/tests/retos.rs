//! Los retos que se juzgan compilando, con el Rust de este equipo: el ejemplo `J06` del plan (6.6.8),
//! las chapuzas de `J15`, la cerradura del Banco Central, los encargos y las respuestas desconocidas.
//!
//! Necesitan `rustc` con el objetivo `wasm32-wasip1`. Si no está, las pruebas lo dicen y no fallan.

use std::cell::RefCell;
use std::collections::BTreeMap;

use taller::correr::{self, ArchivoPorProbar, RespuestaPorProbar, SalidaEsperada, UltimoPrograma};
use taller::etapas::{self, EncargoTaller, Validacion};
use taller::proyecto;
use taller::retos::*;
use taller::turnos::Testigo;
use taller::{
    Archivo, Capacidades, ContenidoTaller, EstadoTaller, FinPrograma, ResultadoPrueba, Rustc,
    buscar_rustc,
};

fn rustc() -> Option<Rustc> {
    match buscar_rustc() {
        EstadoTaller::Listo { rustc } => Some(rustc),
        otro => {
            eprintln!("Sin taller en este equipo ({otro:?}): se saltan las pruebas de los retos");
            None
        }
    }
}

fn uno(codigo: &str) -> Vec<Archivo> {
    vec![Archivo::new("src/main.rs", codigo)]
}

fn reto(id: &str, forma: Forma, plantilla: &str, solucion: &str) -> RetoTaller {
    RetoTaller {
        id: id.into(),
        forma,
        firmas: Vec::new(),
        archivos: vec![ArchivoDeReto {
            ruta: "src/main.rs".into(),
            plantilla: plantilla.into(),
            solucion: solucion.into(),
        }],
        archivos_libres: false,
        biblioteca: None,
        pruebas: Vec::new(),
        pruebas_propias: 0,
        chapuzas: Vec::new(),
        sin_palabras: Vec::new(),
        tiempo_por_prueba_ms: None,
    }
}

fn chapuza(nombre: &str, codigo: &str) -> Chapuza {
    Chapuza {
        nombre: nombre.into(),
        codigo: codigo.into(),
    }
}

/// Qué pruebas pasan, en orden.
fn pasan(informe: &InformeReto) -> Vec<bool> {
    informe.pruebas.iter().map(|p| p.resultado.pasa()).collect()
}

// ---------------------------------------------------------------------------------------------
// J06: funciones con pruebas ocultas
// ---------------------------------------------------------------------------------------------

const J06_PLANTILLA: &str = "\
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    todo!()
}

fn cuantas_herramientas(mochila: &String) -> usize {
    todo!()
}
";
const J06_SOLUCION: &str = "\
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    if !mochila.is_empty() {
        mochila.push_str(\", \");
    }
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    if mochila.is_empty() {
        0
    } else {
        mochila.matches(\", \").count() + 1
    }
}
";
const J06_IMPOSTOR: &str = "\
fn cuantas_herramientas(mochila: &String) -> usize {
    mochila.split_whitespace().count()
}
";

fn j06() -> RetoTaller {
    let prueba = |nombre: &str, visible, codigo: &str| PruebaReto {
        nombre: nombre.into(),
        visible,
        que: QuePrueba::Codigo(codigo.into()),
    };
    RetoTaller {
        firmas: vec![
            "fn anadir_herramienta(mochila: &mut String, herramienta: &str)".into(),
            "fn cuantas_herramientas(mochila: &String) -> usize".into(),
        ],
        pruebas: vec![
            prueba(
                "Una mochila vacía no tiene herramientas",
                true,
                "let mochila = String::new();\ncomparar(cuantas_herramientas(&mochila), 0);",
            ),
            prueba(
                "La primera herramienta va sin coma",
                true,
                "let mut mochila = String::new();\nanadir_herramienta(&mut mochila, \"ganzúa\");\n\
                 comparar(mochila.as_str(), \"ganzúa\");",
            ),
            prueba(
                "Dos herramientas, separadas por coma y espacio",
                false,
                "let mut mochila = String::new();\nanadir_herramienta(&mut mochila, \"ganzúa\");\n\
                 anadir_herramienta(&mut mochila, \"lupa\");\n\
                 comparar(mochila.as_str(), \"ganzúa, lupa\");",
            ),
            prueba(
                "Una herramienta de dos palabras cuenta como una",
                false,
                "let mut mochila = String::new();\nanadir_herramienta(&mut mochila, \"llave inglesa\");\n\
                 anadir_herramienta(&mut mochila, \"lupa\");\n\
                 comparar(cuantas_herramientas(&mochila), 2);",
            ),
        ],
        chapuzas: vec![chapuza("Cuenta palabras", J06_IMPOSTOR)],
        ..reto("J06", Forma::Funciones, J06_PLANTILLA, J06_SOLUCION)
    }
}

#[test]
fn la_solucion_pasa_y_la_plantilla_entra_en_panico() {
    let Some(rustc) = rustc() else { return };
    let vistos = RefCell::new(Vec::new());
    let avisar = |avance| vistos.borrow_mut().push(avance);
    let mesa = Mesa {
        rustc: &rustc,
        testigo: Testigo::default(),
        avisar: &avisar,
    };
    let reto = j06();

    let bien = probar(&mesa, &reto, &reto.solucion(), 3);
    assert!(bien.superado, "{bien:#?}");
    assert_eq!(pasan(&bien), [true; 4]);
    assert_eq!(bien.solucion, reto.solucion());
    assert!(matches!(
        &bien.apunte,
        Some(nucleo::InformeTaller::Escrito {
            superado: true,
            compilaciones: 3,
            ..
        })
    ));
    // Compilando, y antes y después de cada prueba.
    assert_eq!(vistos.borrow().len(), 1 + 2 * 4);
    assert_eq!(vistos.borrow()[0], Avance::Compilando);

    let vacia = probar(&mesa, &reto, &reto.plantilla(), 1);
    assert!(vacia.compila && !vacia.superado && vacia.solucion.is_empty());
    assert_eq!(pasan(&vacia), [false; 4]);
    let ResultadoPrueba::Panico { mensaje, linea, .. } = &vacia.pruebas[0].resultado else {
        panic!("{:?}", vacia.pruebas[0]);
    };
    assert_eq!((mensaje.as_str(), *linea), ("not yet implemented", Some(6)));
}

#[test]
fn solo_una_prueba_oculta_caza_al_impostor() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let reto = j06();
    assert_eq!(
        pruebas_que_la_cazan(&mesa, &reto, &reto.chapuzas[0]).unwrap(),
        ["Una herramienta de dos palabras cuenta como una"]
    );
}

#[test]
fn una_firma_cambiada_se_explica_sin_ensenar_el_arnes() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let otra_firma = J06_SOLUCION.replace("(mochila: &mut String, ", "(mut mochila: String, ");
    let informe = probar(&mesa, &j06(), &uno(&otra_firma), 1);
    assert!(
        !informe.compila && informe.diagnosticos.is_empty(),
        "{informe:#?}"
    );
    assert_eq!(informe.firmas.len(), 1);
    let nota = informe.nota.unwrap();
    assert!(nota.contains("esperan esta firma"), "{nota}");
    assert!(
        nota.contains("expected `String`, found `&mut String`"),
        "{nota}"
    );

    let con_main = format!("{J06_SOLUCION}\nfn main() {{}}\n");
    let rechazo = probar(&mesa, &j06(), &uno(&con_main), 1).rechazo.unwrap();
    assert!(rechazo.contains("no escribas `fn main`"), "{rechazo}");

    // Un reto puede pedir que se haga sin alguna palabra: la solución del Jefe de `J06` lleva un `if`.
    let sin_if = RetoTaller {
        sin_palabras: vec!["if".into()],
        ..j06()
    };
    let rechazo = probar(&mesa, &sin_if, &sin_if.solucion(), 1)
        .rechazo
        .unwrap();
    assert!(rechazo.contains("no puede salir `if`"), "{rechazo}");
}

#[test]
fn mientras_se_escribe_solo_se_dice_lo_que_hay_mal() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let reto = j06();
    let mirar = |codigo: &str| comprobar(&mesa, Some(&reto), &uno(codigo));
    let bien = mirar(J06_SOLUCION);
    assert!(bien.compila && bien.diagnosticos.is_empty(), "{bien:#?}");

    // El error es de quien escribe: sale con su línea y su columna, y no hay más explicaciones.
    let con_error = mirar(&J06_SOLUCION.replace("push_str(herramienta)", "push(herramienta)"));
    assert_eq!(con_error.diagnosticos.len(), 1, "{con_error:#?}");
    let d = &con_error.diagnosticos[0];
    assert_eq!((d.codigo.as_deref(), d.linea), (Some("E0308"), Some(5)));
    assert!(d.columna_final > d.columna && con_error.nota.is_none());

    // A medio escribir no se culpa a quien juega de que falte `main`: eso lo pone el arnés.
    let a_medias = mirar("fn anadir_herramienta(mochila: &mut String) {\n    if mochila.");
    assert!(!a_medias.compila && !a_medias.diagnosticos.is_empty());
    let falta_main = a_medias
        .diagnosticos
        .iter()
        .any(|d| d.codigo.as_deref() == Some("E0601"));
    assert!(!falta_main, "{a_medias:#?}");

    // El taller libre no espera nada.
    assert!(comprobar(&mesa, None, &uno("fn main() {}\n")).compila);
}

#[test]
fn se_puede_parar_antes_de_terminar() {
    let Some(rustc) = rustc() else { return };
    let testigo = Testigo::default();
    let parar = |avance| {
        if avance == Avance::Compilando {
            testigo.parar();
        }
    };
    let mesa = Mesa {
        rustc: &rustc,
        testigo: testigo.clone(),
        avisar: &parar,
    };
    let informe = probar(&mesa, &j06(), &uno(J06_SOLUCION), 1);
    assert!(informe.parado && informe.error.is_none() && informe.apunte.is_none());
}

// ---------------------------------------------------------------------------------------------
// PF2: lo que se escribe está en su propio archivo
// ---------------------------------------------------------------------------------------------

const COMPARADOR: &str = "\
/// Cuántas cifras están en su sitio.
pub fn aciertos(secreto: &[u8], intento: &[u8]) -> usize {
    secreto.iter().zip(intento).filter(|(a, b)| a == b).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_de_tres() {
        assert_eq!(aciertos(&[1, 2, 3], &[1, 5, 3]), 2);
    }
}
";

#[test]
fn las_pruebas_llaman_a_lo_que_hay_en_otro_archivo() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let con = "mod comparador;\n\nuse comparador::aciertos;\n";
    let vacio = "pub fn aciertos(secreto: &[u8], intento: &[u8]) -> usize {\n    todo!()\n}\n";
    let mut pf2 = RetoTaller {
        firmas: vec!["pub fn aciertos(secreto: &[u8], intento: &[u8]) -> usize".into()],
        pruebas: vec![PruebaReto {
            nombre: "Dos de tres".into(),
            visible: true,
            que: QuePrueba::Codigo("comparar(aciertos(&[4, 0, 9], &[4, 1, 9]), 2);".into()),
        }],
        pruebas_propias: 1,
        ..reto("PF2", Forma::Funciones, con, con)
    };
    pf2.archivos.push(ArchivoDeReto {
        ruta: "src/comparador.rs".into(),
        plantilla: vacio.into(),
        solucion: COMPARADOR.into(),
    });
    assert_eq!(pf2.vista().hechos, ["src/main.rs"]);

    let buena = probar(&mesa, &pf2, &pf2.solucion(), 1);
    assert!(buena.superado, "{buena:#?}");
    let sin_hacer = probar(&mesa, &pf2, &pf2.plantilla(), 1);
    assert!(sin_hacer.compila && !sin_hacer.superado);

    // Con otra firma, lo que falla está en el arnés: la nota nombra la función, no una línea que no se ve.
    let mut otra = pf2.plantilla();
    otra[1].codigo = "pub fn aciertos(secreto: &[u8]) -> usize {\n    secreto.len()\n}\n".into();
    let otra = probar(&mesa, &pf2, &otra, 1);
    assert!(!otra.compila);
    let nota = otra.nota.expect("lo cuenta la nota");
    assert!(nota.contains("esperan esta firma"), "{nota}");
}

// ---------------------------------------------------------------------------------------------
// J15: escribir las pruebas
// ---------------------------------------------------------------------------------------------

const REPARTIR: &str = "\
/// Cuánto le toca a cada uno. Lo que sobra se queda en la mesa.
fn repartir(botin: u32, personas: u32) -> Option<u32> {
    if personas == 0 {
        return None;
    }
    Some(botin / personas)
}
";

fn j15() -> RetoTaller {
    let plantilla = format!("{REPARTIR}\n#[cfg(test)]\nmod tests {{\n    use super::*;\n}}\n");
    RetoTaller {
        pruebas_propias: 2,
        chapuzas: vec![
            chapuza(
                "Se queda con lo que sobra",
                "fn repartir(botin: u32, personas: u32) -> Option<u32> {\n    if personas == 0 {\n        \
                 return None;\n    }\n    Some(botin.div_ceil(personas))\n}\n",
            ),
            chapuza(
                "Reparte entre nadie",
                "fn repartir(botin: u32, personas: u32) -> Option<u32> {\n    \
                 Some(botin / personas.max(1))\n}\n",
            ),
        ],
        ..reto("J15", Forma::Pruebas, &plantilla, &plantilla)
    }
}

fn con_pruebas(pruebas: &str) -> Vec<Archivo> {
    uno(&format!(
        "{REPARTIR}\n#[cfg(test)]\nmod tests {{\n    use super::*;\n{pruebas}}}\n"
    ))
}

#[test]
fn las_pruebas_propias_tienen_que_descubrir_todas_las_chapuzas() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    const JUSTO: &str = "    #[test]\n    fn justo() { assert_eq!(repartir(10, 5), Some(2)); }\n";
    const SOBRA: &str = "    #[test]\n    fn sobra() { assert_eq!(repartir(10, 4), Some(2)); }\n";
    const NADIE: &str = "    #[test]\n    fn nadie() { assert_eq!(repartir(10, 0), None); }\n";

    let sin_nada = probar(&mesa, &j15(), &j15().plantilla(), 1);
    assert!(sin_nada.nota.unwrap().contains("al menos 2"));

    let se_cuela = probar(&mesa, &j15(), &con_pruebas(&format!("{JUSTO}{SOBRA}")), 1);
    assert!(se_cuela.compila && !se_cuela.superado, "{se_cuela:#?}");
    let descubiertas: Vec<bool> = se_cuela.chapuzas.iter().map(|c| c.descubierta).collect();
    assert_eq!(descubiertas, [true, false]);
    assert_eq!(se_cuela.chapuzas[0].por.as_deref(), Some("tests::sobra"));
    assert!(se_cuela.nota.unwrap().contains("colado una chapuza"));

    // El taller pone la función buena aunque alguien la cambie. Se juzgan las pruebas, y lo que va detrás de lo
    // escrito no se señala: ni un aviso ni la línea de un pánico.
    let mut cambiada = con_pruebas("    #[test]\n    fn nada() { panic!(\"hola\"); }\n");
    let entera = probar(&mesa, &j15(), &cambiada, 1);
    let sin_usar = |informe: &InformeReto| {
        let avisos = informe.diagnosticos.iter();
        let suyos = avisos.filter(|d| d.codigo.as_deref() == Some("dead_code"));
        suyos.map(|d| d.linea).collect::<Vec<_>>()
    };
    assert_eq!(sin_usar(&entera), [Some(2)]);
    cambiada[0].codigo = cambiada[0].codigo.replace("Some(botin / personas)", "None");
    let cambiada = probar(&mesa, &j15(), &cambiada, 1);
    assert!(cambiada.compila && sin_usar(&cambiada).is_empty());

    let todas = probar(&mesa, &j15(), &con_pruebas(&format!("{SOBRA}{NADIE}")), 2);
    assert!(todas.superado, "{todas:#?}");
    assert!(matches!(
        todas.apunte,
        Some(nucleo::InformeTaller::Escrito {
            pruebas_propias: 2,
            impostores: Some(true),
            ..
        })
    ));

    // Cambiar la función para que las pruebas pasen no vale: se juzgan con la buena.
    let truco = "    #[test]\n    fn mal() { assert_eq!(repartir(10, 4), Some(3)); }\n";
    let mut tocado = con_pruebas(&format!("{truco}{NADIE}"));
    tocado[0].codigo = tocado[0]
        .codigo
        .replace("botin / personas", "botin.div_ceil(personas)");
    let informe = probar(&mesa, &j15(), &tocado, 1);
    assert!(!informe.superado && informe.nota.unwrap().contains("falla con el código bueno"));
}

// ---------------------------------------------------------------------------------------------
// PF5: un programa entero
// ---------------------------------------------------------------------------------------------

const CHIVATO: &str = r#"use std::process::ExitCode;

fn main() -> ExitCode {
    let mut argumentos = std::env::args().skip(1);
    let (Some(palabra), Some(archivo)) = (argumentos.next(), argumentos.next()) else {
        eprintln!("Uso: chivato <palabra> <archivo>");
        return ExitCode::from(2);
    };
    let radio = match std::fs::read_to_string(&archivo) {
        Ok(radio) => radio,
        Err(error) => {
            eprintln!("No puedo leer «{archivo}»: {error}");
            return ExitCode::FAILURE;
        }
    };
    let sin_mayusculas = std::env::var("IGNORAR_MAYUSCULAS").is_ok();
    for linea in radio.lines() {
        let esta = match sin_mayusculas {
            true => linea.to_lowercase().contains(&palabra.to_lowercase()),
            false => linea.contains(&palabra),
        };
        if esta {
            println!("{linea}");
        }
    }
    ExitCode::SUCCESS
}
"#;

fn chivato() -> RetoTaller {
    let argumentos = |lista: &[&str]| lista.iter().map(ToString::to_string).collect::<Vec<_>>();
    let radio = Capacidades {
        archivos: BTreeMap::from([(
            "radio.txt".to_string(),
            "Patrulla al Muelle\nTodo en calma\npatrulla de vuelta\n".to_string(),
        )]),
        entorno: BTreeMap::new(),
    };
    let mut sin_mayusculas = radio.clone();
    sin_mayusculas
        .entorno
        .insert("IGNORAR_MAYUSCULAS".into(), "1".into());
    let prueba = |nombre: &str, como: PruebaPrograma| PruebaReto {
        nombre: nombre.into(),
        visible: true,
        que: QuePrueba::Programa(como),
    };
    RetoTaller {
        pruebas: vec![
            prueba(
                "Encuentra la palabra",
                PruebaPrograma {
                    argumentos: argumentos(&["patrulla", "radio.txt"]),
                    capacidades: radio.clone(),
                    salida: Some("patrulla de vuelta\n".into()),
                    ..PruebaPrograma::default()
                },
            ),
            prueba(
                "Sin mirar las mayúsculas",
                PruebaPrograma {
                    argumentos: argumentos(&["patrulla", "radio.txt"]),
                    capacidades: sin_mayusculas,
                    salida: Some("Patrulla al Muelle\npatrulla de vuelta\n".into()),
                    ..PruebaPrograma::default()
                },
            ),
            prueba(
                "Un archivo que no está",
                PruebaPrograma {
                    argumentos: argumentos(&["patrulla", "nada.txt"]),
                    capacidades: radio,
                    salida: Some(String::new()),
                    errores_contienen: vec!["nada.txt".into()],
                    codigo_de_salida: 1,
                    ..PruebaPrograma::default()
                },
            ),
        ],
        ..reto("PF5", Forma::Programa, "fn main() {}\n", CHIVATO)
    }
}

#[test]
fn un_programa_se_juzga_por_lo_que_hace() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let bien = probar(&mesa, &chivato(), &uno(CHIVATO), 1);
    assert!(bien.superado, "{bien:#?}");

    // Los errores, por la salida normal y sin código de salida: dos pistas distintas.
    let por_donde_no_es = CHIVATO.replace("eprintln!(\"No puedo", "println!(\"No puedo");
    let informe = probar(&mesa, &chivato(), &uno(&por_donde_no_es), 1);
    assert_eq!(pasan(&informe), [true, true, false]);
    assert!(informe.pruebas[2].explicacion.contains("no escribe lo que"));
    assert_eq!(informe.pruebas[2].distinto, Some(Distinto::Salida));
    let sin_codigo = CHIVATO.replace("ExitCode::FAILURE", "ExitCode::SUCCESS");
    let informe = probar(&mesa, &chivato(), &uno(&sin_codigo), 1);
    assert!(
        informe.pruebas[2]
            .explicacion
            .contains("código de salida 0 y se esperaba 1")
    );
    let distintos = informe.pruebas.iter().map(|p| p.distinto);
    assert!(distintos.eq([None, None, Some(Distinto::Codigo)]));
}

// ---------------------------------------------------------------------------------------------
// PF6: tu cerradura, y la rúbrica
// ---------------------------------------------------------------------------------------------

const LIB: &str = r#"//! La cerradura.

use std::fmt;

pub mod pistas;

/// Por qué no vale una combinación.
#[derive(Debug, PartialEq)]
pub enum ErrorCaja {
    /// Las cifras que se esperaban.
    OtroLargo(usize),
    /// Lo que no es una cifra.
    NoEsCifra(char),
}

impl fmt::Display for ErrorCaja {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorCaja::OtroLargo(largo) => write!(f, "hacen falta {largo} cifras"),
            ErrorCaja::NoEsCifra(letra) => write!(f, "«{letra}» no es una cifra"),
        }
    }
}

/// Lee una combinación de `largo` cifras.
pub fn leer_combinacion(texto: &str, largo: usize) -> Result<Vec<u8>, ErrorCaja> {
    let cifras = texto
        .chars()
        .map(|c| c.to_digit(10).map(|d| d as u8).ok_or(ErrorCaja::NoEsCifra(c)))
        .collect::<Result<Vec<u8>, ErrorCaja>>()?;
    match cifras.len() == largo {
        true => Ok(cifras),
        false => Err(ErrorCaja::OtroLargo(largo)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vacia() {
        assert_eq!(leer_combinacion("", 3), Err(ErrorCaja::OtroLargo(3)));
    }
    #[test]
    fn con_tilde() {
        assert_eq!(leer_combinacion("4ñ2", 3), Err(ErrorCaja::NoEsCifra('ñ')));
        assert!(leer_combinacion("4ñ2", 3).is_err());
    }
    #[test]
    fn buena() {
        assert_eq!(leer_combinacion("482", 3), Ok(vec![4, 8, 2]));
    }
    #[test]
    fn larga() {
        assert!(leer_combinacion("4826", 3).is_err());
    }
}
"#;
const PISTAS: &str = r####"//! Las pistas.

/// Las pistas de un intento: `#`, `~` o `.` por cada cifra.
pub fn evaluar(secreto: &[u8], intento: &[u8]) -> String {
    let mut libres: Vec<u8> = secreto
        .iter()
        .zip(intento)
        .filter(|(s, i)| s != i)
        .map(|(s, _)| *s)
        .collect();
    let mut pistas = String::new();
    for (cifra, buena) in intento.iter().zip(secreto) {
        if cifra == buena {
            pistas.push('#');
        } else if let Some(donde) = libres.iter().position(|l| l == cifra) {
            libres.swap_remove(donde);
            pistas.push('~');
        } else {
            pistas.push('.');
        }
    }
    pistas
}

#[cfg(test)]
mod tests {
    use super::evaluar;

    #[test]
    fn en_su_sitio() {
        assert_eq!(evaluar(&[4, 8, 2], &[4, 8, 2]), "###");
    }
    #[test]
    fn descolocadas() {
        assert_eq!(evaluar(&[4, 8, 2], &[2, 4, 8]), "~~~");
    }
    #[test]
    fn ninguna() {
        assert_eq!(evaluar(&[4, 8, 2], &[1, 3, 5]), "...");
    }
    #[test]
    fn repetidas() {
        assert_eq!(evaluar(&[4, 8, 2], &[4, 4, 1]), "#..");
    }
}
"####;
const MAIN: &str = r#"//! El programa que habla con el juego.

use golpe::leer_combinacion;
use golpe::pistas::evaluar;

fn responder(linea: &str) -> String {
    let (secreto, intento) = linea.split_once(' ').unwrap_or((linea, ""));
    let secreto: Vec<u8> = secreto.bytes().map(|b| b.wrapping_sub(b'0')).collect();
    match leer_combinacion(intento, secreto.len()) {
        Ok(cifras) => evaluar(&secreto, &cifras),
        Err(error) => format!("ERROR {error}"),
    }
}

fn main() {
    for linea in std::io::stdin().lines().map_while(Result::ok) {
        println!("{}", responder(&linea));
    }
}
"#;

fn proyecto_bueno() -> Vec<Archivo> {
    vec![
        Archivo::new("src/main.rs", MAIN),
        Archivo::new("src/lib.rs", LIB),
        Archivo::new("src/pistas.rs", PISTAS),
    ]
}

/// Lo mismo en un solo archivo, sin cuidado ninguno.
const CHAPUCERA: &str = r#"fn ev(s: &[u8], i: &[u8]) -> String {
    let mut p = String::new();
    for n in 0..s.len() {
        if s[n] == i[n] {
            p.push('#');
        } else if s.contains(&i[n]) {
            p.push('~');
        } else {
            p.push('.');
        }
    }
    p
}

fn main() {
    for linea in std::io::stdin().lines() {
        let linea = linea.unwrap();
        let (secreto, intento) = linea.split_once(' ').unwrap();
        println!("{}", ev(secreto.as_bytes(), intento.as_bytes()));
    }
}
"#;

fn pf6() -> RetoTaller {
    RetoTaller {
        archivos_libres: true,
        chapuzas: vec![chapuza(
            "No descuenta las repetidas",
            "pub fn evaluar(secreto: &[u8], intento: &[u8]) -> String {\n    let mut pistas = String::new();\n    \
             for (cifra, buena) in intento.iter().zip(secreto) {\n        \
             pistas.push(if cifra == buena { '#' } else if secreto.contains(cifra) { '~' } else { '.' });\n    \
             }\n    pistas\n}\n",
        )],
        ..reto("PF6", Forma::Cerradura, "fn main() {}\n", MAIN)
    }
}

#[test]
fn una_cerradura_distinta_de_la_del_jefe_hace_saltar_la_alarma() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let buena = probar(&mesa, &pf6(), &proyecto_bueno(), 1);
    assert!(buena.superado, "{buena:#?}");
    assert!(buena.atraco.unwrap().alarma.is_none());

    let mala = probar(&mesa, &pf6(), &uno(CHAPUCERA), 1);
    assert!(mala.compila && !mala.superado);
    // Un pánico a mitad del golpe se cuenta como lo que es.
    assert!(
        matches!(mala.pruebas[0].resultado, ResultadoPrueba::Panico { .. }),
        "{mala:#?}"
    );
}

#[test]
fn el_taller_mide_el_proyecto_y_el_nucleo_pone_los_metales() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let bueno = proyecto::medir(&mesa, &pf6(), &proyecto_bueno());
    let medidas = bueno
        .medidas
        .clone()
        .unwrap_or_else(|| panic!("{bueno:#?}"));
    assert_eq!(
        medidas,
        nucleo::MedidasProyecto {
            atraco_limpio: true,
            pruebas_propias: 8,
            prueba_vacio: true,
            prueba_repetidos: true,
            prueba_tildes: true,
            descubre_chapuzas: true,
            sin_panicos: true,
            errores_claros: true,
            display_de_errores: true,
            avisos: 0,
            funcion_mas_larga: medidas.funcion_mas_larga,
            nombres_cortos: 0,
            sin_documentar: 0,
            modulos_aparte: 1,
            biblioteca: true,
        },
        "{bueno:#?}"
    );
    assert!(
        medidas.funcion_mas_larga < 30 && bueno.detalles.is_empty(),
        "{:?}",
        bueno.detalles
    );
    assert_eq!(
        bueno.chapuzas[0].por.as_deref(),
        Some("pistas::tests::repetidas")
    );
    assert!(matches!(
        bueno.apunte,
        Some(nucleo::InformeTaller::Rubrica { .. })
    ));

    let malo = proyecto::medir(&mesa, &pf6(), &uno(CHAPUCERA));
    let medidas = malo.medidas.unwrap();
    assert!(!medidas.atraco_limpio && !medidas.sin_panicos && !medidas.errores_claros);
    assert_eq!((medidas.pruebas_propias, medidas.nombres_cortos), (0, 1));
    assert!(
        malo.detalles.iter().any(|d| d.contains("entra en pánico")),
        "{:?}",
        malo.detalles
    );
    assert!(
        malo.detalles.iter().any(|d| d.contains("`ev`")),
        "{:?}",
        malo.detalles
    );
}

// ---------------------------------------------------------------------------------------------
// Las etapas y sus encargos
// ---------------------------------------------------------------------------------------------

/// El encargo `R01.52` del plan: quitar un `mut` y conseguir el E0384.
#[test]
fn un_sabotaje_pide_un_error_concreto() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let encargo = EncargoTaller {
        id: "R01.52".into(),
        etapa: "etapa01_hola".into(),
        validacion: Validacion::Sabotaje,
        errores_minimos: vec!["E0384".into()],
        texto: None,
        entrada: None,
        pruebas_nuevas: 0,
    };
    let ultimo = UltimoPrograma::default();
    let comprobar = |codigo: &str| etapas::comprobar_encargo(&mesa, &encargo, codigo, "", &ultimo);
    let etapa = etapas::copia("etapa01_hola").unwrap();
    let sin_tocar = comprobar(&etapa);
    assert!(!sin_tocar.superado && sin_tocar.nota.unwrap().contains("Todavía compila"));

    let sin_mut = etapa.replacen("let mut dinero", "let dinero", 1);
    assert_ne!(sin_mut, etapa);
    let hecho = comprobar(&sin_mut);
    assert!(hecho.superado, "{hecho:#?}");
    let lineas: Vec<Option<u32>> = hecho.informe.diagnosticos.iter().map(|d| d.linea).collect();
    assert_eq!(lineas, [Some(51), Some(54), Some(57)]);
    assert!(matches!(
        hecho.apunte,
        Some(nucleo::InformeTaller::Encargo { .. })
    ));

    // Romperla de otra manera no vale.
    let rota = format!("{etapa}\nfn otra() -> u8 {{ \"\" }}\n");
    assert!(comprobar(&rota).nota.unwrap().contains("falta E0384"));
}

/// La etapa 2 pide un número por teclado: se juega línea a línea y solo se compila una vez.
#[test]
fn una_etapa_se_juega_linea_a_linea() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let ultimo = UltimoPrograma::default();
    let etapa = etapas::copia("etapa02_primera_caja").unwrap();
    let jugar = |escrito: &str| {
        etapas::ejecutar(&mesa, "etapa02_primera_caja", &etapa, escrito, &ultimo).informe
    };
    let primera = jugar("");
    let espera = primera.ejecucion.unwrap();
    assert_eq!(espera.fin, FinPrograma::EsperaEntrada, "{espera:?}");
    assert!(primera.ms_compilacion > 0 && !espera.salida.is_empty());
    let segunda = jugar("1\n");
    assert_eq!(segunda.ms_compilacion, 0);
    let sigue = segunda.ejecucion.unwrap();
    assert!(sigue.salida.starts_with(&espera.salida) && sigue.salida.len() > espera.salida.len());
}

#[test]
fn todas_las_etapas_se_compilan_y_las_de_pruebas_las_pasan() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let ultimo = UltimoPrograma::default();
    for etapa in etapas::todas() {
        let codigo = etapas::copia(&etapa.id).unwrap();
        let hecho = etapas::ejecutar(&mesa, &etapa.id, &codigo, "", &ultimo);
        assert!(
            hecho.informe.compila && hecho.apunte.is_some(),
            "{}: {hecho:#?}",
            etapa.id
        );
        if etapa.con_pruebas {
            let hecho = etapas::probar(&mesa, &etapa.id, &codigo);
            assert!(!hecho.propias.is_empty(), "{}", etapa.id);
            assert!(
                hecho.propias.iter().all(|p| p.resultado.pasa()),
                "{}: {hecho:#?}",
                etapa.id
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Las respuestas que el juego no conocía
// ---------------------------------------------------------------------------------------------

#[test]
fn una_respuesta_desconocida_vale_si_el_programa_hace_lo_que_se_pedia() {
    let Some(rustc) = rustc() else { return };
    let mesa = Mesa::callada(&rustc);
    let responder = |hueco: &str, panico| {
        let respuesta = RespuestaPorProbar {
            reto: "R01.1".into(),
            archivos: vec![ArchivoPorProbar {
                ruta: "src/main.rs".into(),
                codigo: format!(
                    "fn main() {{\n    let botin = [3, 4];\n    println!(\"{{}}\", {hueco});\n}}\n"
                ),
                biblioteca: None,
            }],
            salida: SalidaEsperada {
                texto: "7\n".into(),
                panico,
            },
        };
        let hecho = correr::probar_respuesta(&mesa, &respuesta);
        (hecho.vale, hecho.nota)
    };
    let (vale, nota) = responder("botin.iter().sum::<i32>()", false);
    assert_eq!(vale, Some(true));
    assert!(nota.contains("la apunto"));
    assert_eq!(responder("botin[0] * botin[1]", false).0, Some(false));
    assert!(responder("botin.suma()", false).1.contains("no compila"));
    assert!(
        responder("7", true)
            .1
            .contains("tenía que entrar en pánico")
    );
    // Lo que rechaza el prefiltro no se ha probado: no es un fallo.
    assert_eq!(
        responder("include_str!(\"C:/secreto\").len()", false).0,
        None
    );
}

#[test]
fn el_contenido_del_taller_va_y_vuelve_por_json() {
    let contenido = ContenidoTaller {
        retos: vec![j06(), j15(), chivato(), pf6()],
        encargos: Vec::new(),
        ..ContenidoTaller::default()
    };
    let json = serde_json::to_string(&contenido).unwrap();
    assert_eq!(ContenidoTaller::leer(&json).unwrap(), contenido);
    assert_eq!(contenido.reto("J15").unwrap().pruebas_propias, 2);
    assert!(contenido.reto("J99").unwrap_err().contains("J99"));
    assert_eq!(
        ContenidoTaller::leer("{}").unwrap(),
        ContenidoTaller::default()
    );
    assert!(ContenidoTaller::leer("7").is_err());
}
