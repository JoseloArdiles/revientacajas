//! La triple coherencia con el `rustc` de verdad (plan 6.9.8, garantía 1, y criterio de S3).
//!
//! Cada programa se compila con el taller (`rustc` 1.100 hacia `wasm32-wasip1`) y se exige que el
//! guion, el comprobador de juguete y `rustc` digan lo mismo: el código del error, la línea
//! principal y **las mismas líneas relacionadas**.
//!
//! Además de los guiones de `contenido/`, aquí están los programas del prototipo del plan
//! (apéndice A del motor de retos), ahora comprobados contra `rustc` en cada ejecución en vez de
//! una sola vez a mano.

mod comun;

use std::path::Path;

use comun::{guiones, leer_carpeta, rustc, rustc_dice};
use memoria::verificar::veredicto_del_comprobador;
use memoria::{Guion, Veredicto, leer_toml, resolver, validar, verificar};

#[test]
fn los_guiones_coinciden_con_rustc() {
    let Some(rustc) = rustc() else { return };
    for (nombre, guion) in guiones() {
        let dice = rustc_dice(&rustc, &guion.codigo);
        println!("{nombre}: rustc dice «{}»", dice.describir());
        if let Err(problemas) = verificar(&guion, &dice) {
            panic!("{nombre}:\n- {}", problemas.join("\n- "));
        }
    }
}

/// El criterio de S3: «la CI detecta un guion falso puesto a propósito».
///
/// El guion falso está bien escrito (pasa la validación) y el comprobador de juguete le da la
/// razón, porque el autor saltó la línea que alarga el pase. Lo caza solo `rustc`.
#[test]
fn la_triple_coherencia_caza_el_guion_falso() {
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/falsos");
    let falsos = leer_carpeta(&carpeta);
    assert_eq!(falsos.len(), 1, "hay un guion falso a propósito");
    let (nombre, falso) = &falsos[0];

    // Sin rustc, el engaño funciona: forma correcta y el juguete de acuerdo con el autor.
    assert_eq!(
        validar(falso),
        Vec::<String>::new(),
        "{nombre} tiene buena forma"
    );
    let resuelto = resolver(falso).expect("el motor lo resuelve");
    assert_eq!(veredicto_del_comprobador(&resuelto), Veredicto::Compila);
    assert!(
        resuelto.pasos.iter().all(|p| p.error.is_none()),
        "la lámina dibujaría los dos pases de obra como válidos"
    );

    let Some(rustc) = rustc() else { return };
    let dice = rustc_dice(&rustc, &falso.codigo);
    let problemas = verificar(falso, &dice).expect_err("el guion falso no puede pasar");
    println!(
        "{nombre}: la verificación lo rechaza:\n- {}",
        problemas.join("\n- ")
    );
    assert!(
        problemas
            .iter()
            .any(|p| p.contains("rustc dice «E0499 en la línea 4 (relacionadas: 3 y 5)»")),
        "{problemas:#?}"
    );
}

/// Un guion pequeño para las pruebas: cabecera, código y pasos `(línea, operaciones)`.
fn caso(id: &str, codigo: &str, resultado: &str, pasos: &[(u16, &str)]) -> Guion {
    let mut texto = format!(
        "id = \"{id}\"\ntitulo = \"Caso\"\nescena = \"memoria\"\ncodigo = '''\n{codigo}'''\nresultado = {resultado}\n"
    );
    for (linea, ops) in pasos {
        texto.push_str(&format!(
            "\n[[paso]]\nlinea = {linea}\nops = [{ops}]\nnarracion = \"Paso de prueba.\"\n"
        ));
    }
    leer_toml(&texto).unwrap_or_else(|e| panic!("{id}: {e}"))
}

const ENTRAR: &str = r#"{ op = "entrar", funcion = "main" }"#;

/// Los programas del prototipo y dos más: lo que dicen el comprobador y `rustc`.
fn casos() -> Vec<(Guion, &'static str)> {
    vec![
        (
            caso(
                "G05-clonar",
                "fn main() {\n    let botin = String::from(\"oro\");\n    let copia = botin.clone();\n    println!(\"{botin} y {copia}\");\n}\n",
                r#"{ tipo = "compila", salida = "oro y oro\n" }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }"#,
                    ),
                    (3, r#"{ op = "clonar", de = "botin", a = "copia" }"#),
                    (
                        4,
                        r#"{ op = "usar", variable = "botin" }, { op = "usar", variable = "copia" }, { op = "imprimir", texto = "oro y oro" }"#,
                    ),
                    (5, r#"{ op = "cerrar_ambito" }"#),
                ],
            ),
            "compila",
        ),
        (
            caso(
                "G06-visitas",
                "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let vistazo_a = &plano;\n    let vistazo_b = &plano;\n    println!(\"{vistazo_a} y {vistazo_b}\");\n    plano.push_str(\", patio norte\");\n    println!(\"{plano}\");\n}\n",
                r#"{ tipo = "compila" }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "plano", tipo = "String", mutable = true, valor = { texto = "planta baja" } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "plano", a = "vistazo_a", tipo = "visita" }"#,
                    ),
                    (
                        4,
                        r#"{ op = "prestar", de = "plano", a = "vistazo_b", tipo = "visita" }"#,
                    ),
                    (
                        5,
                        r#"{ op = "usar", variable = "vistazo_a" }, { op = "usar", variable = "vistazo_b" }"#,
                    ),
                    (
                        6,
                        r#"{ op = "modificar", variable = "plano", nuevo = { texto = "planta baja, patio norte" } }"#,
                    ),
                    (7, r#"{ op = "usar", variable = "plano" }"#),
                    (8, r#"{ op = "cerrar_ambito" }"#),
                ],
            ),
            "compila",
        ),
        (
            caso(
                "G06-estante",
                "fn main() {\n    let mut botines = vec![100, 250];\n    let primero = &botines[0];\n    botines.push(400);\n    println!(\"{primero}\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0502", linea = 4 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "botines", tipo = "Vec<i32>", mutable = true, valor = { lista = [100, 250] } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "botines", a = "primero", tipo = "visita", elemento = 0 }"#,
                    ),
                    (
                        4,
                        r#"{ op = "prestar", de = "botines", tipo = "obra", motivo = "push necesita un pase de obra" }"#,
                    ),
                    (5, r#"{ op = "usar", variable = "primero" }"#),
                ],
            ),
            "E0502 en la línea 4 (relacionadas: 3 y 5)",
        ),
        (
            caso(
                "G14-pase-colgante",
                "fn main() {\n    let pase;\n    {\n        let llave = String::from(\"latón\");\n        pase = &llave;\n    }\n    println!(\"{pase}\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0597", linea = 5 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "pase", tipo = "&String" }"#,
                    ),
                    (3, r#"{ op = "abrir_ambito" }"#),
                    (
                        4,
                        r#"{ op = "declarar", variable = "llave", tipo = "String", valor = { texto = "latón" } }"#,
                    ),
                    (
                        5,
                        r#"{ op = "prestar", de = "llave", a = "pase", tipo = "visita" }"#,
                    ),
                    (6, r#"{ op = "cerrar_ambito" }"#),
                    (7, r#"{ op = "usar", variable = "pase" }"#),
                ],
            ),
            "E0597 en la línea 5 (relacionadas: 4, 6 y 7)",
        ),
        (
            caso(
                "G05-mover-lo-prestado",
                "fn main() {\n    let plano = String::from(\"planta baja\");\n    let vistazo = &plano;\n    let maleta = plano;\n    println!(\"{vistazo} {maleta}\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0505", linea = 4 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "plano", tipo = "String", valor = { texto = "planta baja" } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "plano", a = "vistazo", tipo = "visita" }"#,
                    ),
                    (4, r#"{ op = "mover", de = "plano", a = "maleta" }"#),
                    (
                        5,
                        r#"{ op = "usar", variable = "vistazo" }, { op = "usar", variable = "maleta" }"#,
                    ),
                ],
            ),
            "E0505 en la línea 4 (relacionadas: 2, 3 y 5)",
        ),
        (
            caso(
                "G06-asignar-lo-prestado",
                "fn main() {\n    let mut botin = 5;\n    let vistazo = &botin;\n    botin = 6;\n    println!(\"{vistazo} {botin}\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0506", linea = 4 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "botin", mutable = true, valor = { entero = 5 } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "botin", a = "vistazo", tipo = "visita" }"#,
                    ),
                    (
                        4,
                        r#"{ op = "asignar", variable = "botin", valor = { entero = 6 } }"#,
                    ),
                    (
                        5,
                        r#"{ op = "usar", variable = "vistazo" }, { op = "usar", variable = "botin" }"#,
                    ),
                ],
            ),
            "E0506 en la línea 4 (relacionadas: 3 y 5)",
        ),
        (
            caso(
                "G06-obra-sin-mut",
                "fn main() {\n    let mochila = String::from(\"ganzúa\");\n    let pase = &mut mochila;\n    pase.push_str(\" y lima\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0596", linea = 3 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "mochila", tipo = "String", valor = { texto = "ganzúa" } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "mochila", a = "pase", tipo = "obra" }"#,
                    ),
                    (
                        4,
                        r#"{ op = "modificar", variable = "pase", nuevo = { texto = "ganzúa y lima" } }"#,
                    ),
                ],
            ),
            "E0596 en la línea 3 (sin relacionadas)",
        ),
        (
            caso(
                "G02-asignar-dos-veces",
                "fn main() {\n    let intentos = 3;\n    println!(\"{intentos}\");\n    intentos = 2;\n    println!(\"{intentos}\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0384", linea = 4 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "intentos", valor = { entero = 3 } }"#,
                    ),
                    (3, r#"{ op = "usar", variable = "intentos" }"#),
                    (
                        4,
                        r#"{ op = "asignar", variable = "intentos", valor = { entero = 2 } }"#,
                    ),
                    (5, r#"{ op = "usar", variable = "intentos" }"#),
                ],
            ),
            "E0384 en la línea 4 (relacionadas: 2)",
        ),
        (
            caso(
                "G06-estante-a-tiempo",
                "fn main() {\n    let mut botines = vec![100, 250];\n    let primero = &botines[0];\n    println!(\"{primero}\");\n    botines.push(400);\n}\n",
                r#"{ tipo = "compila", salida = "100\n" }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "botines", tipo = "Vec<i32>", mutable = true, valor = { lista = [100, 250] } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "botines", a = "primero", tipo = "visita", elemento = 0 }"#,
                    ),
                    (
                        4,
                        r#"{ op = "usar", variable = "primero" }, { op = "imprimir", texto = "100" }"#,
                    ),
                    (
                        5,
                        r#"{ op = "prestar", de = "botines", tipo = "obra", motivo = "push necesita un pase de obra" }"#,
                    ),
                    (6, r#"{ op = "cerrar_ambito" }"#),
                ],
            ),
            "compila",
        ),
        (
            caso(
                "G06-mirar-con-obra-viva",
                "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let pase = &mut plano;\n    println!(\"{plano}\");\n    pase.push_str(\"!\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0502", linea = 4 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "plano", tipo = "String", mutable = true, valor = { texto = "planta baja" } }"#,
                    ),
                    (
                        3,
                        r#"{ op = "prestar", de = "plano", a = "pase", tipo = "obra" }"#,
                    ),
                    (4, r#"{ op = "usar", variable = "plano" }"#),
                    (
                        5,
                        r#"{ op = "modificar", variable = "pase", nuevo = { texto = "planta baja!" } }"#,
                    ),
                ],
            ),
            "E0502 en la línea 4 (relacionadas: 3 y 5)",
        ),
        (
            caso(
                "G05-usar-dos-veces-lo-movido",
                "fn main() {\n    let botin = String::from(\"oro\");\n    let maleta = botin;\n    let saco = botin;\n    println!(\"{maleta} {saco}\");\n}\n",
                r#"{ tipo = "no_compila", errores = [{ codigo = "E0382", linea = 4 }] }"#,
                &[
                    (1, ENTRAR),
                    (
                        2,
                        r#"{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }"#,
                    ),
                    (3, r#"{ op = "mover", de = "botin", a = "maleta" }"#),
                    (4, r#"{ op = "mover", de = "botin", a = "saco" }"#),
                    (
                        5,
                        r#"{ op = "usar", variable = "maleta" }, { op = "usar", variable = "saco" }"#,
                    ),
                ],
            ),
            "E0382 en la línea 4 (relacionadas: 2 y 3)",
        ),
    ]
}

/// Sin `rustc`: lo que dice el comprobador de juguete es lo esperado (el prototipo del plan).
#[test]
fn el_comprobador_da_lo_esperado() {
    for (guion, esperado) in casos() {
        assert_eq!(validar(&guion), Vec::<String>::new(), "{}", guion.id);
        let resuelto = resolver(&guion).unwrap_or_else(|e| panic!("{}: {e}", guion.id));
        assert_eq!(
            veredicto_del_comprobador(&resuelto).describir(),
            esperado,
            "{}",
            guion.id
        );
    }
}

/// Con `rustc`: la triple coherencia en todos los casos.
#[test]
fn los_casos_del_prototipo_coinciden_con_rustc() {
    let Some(rustc) = rustc() else { return };
    let mut fallos = Vec::new();
    for (guion, _) in casos() {
        let dice = rustc_dice(&rustc, &guion.codigo);
        println!("{}: rustc dice «{}»", guion.id, dice.describir());
        if let Err(problemas) = verificar(&guion, &dice) {
            fallos.push(format!("{}:\n  - {}", guion.id, problemas.join("\n  - ")));
        }
    }
    assert!(fallos.is_empty(), "{}", fallos.join("\n"));
}
