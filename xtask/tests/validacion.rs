//! La validación rápida (sin `rustc`): el contenido del repositorio está limpio, el esquema está
//! al día y los errores típicos de quien escribe un reto salen con un mensaje que dice qué hacer.

use std::path::{Path, PathBuf};

use xtask::contenido::distrito::DistritoFuente;
use xtask::contenido::fuente::RetoFuente;
use xtask::contenido::leer::{RetoLeido, traducir_error};
use xtask::contenido::{Problemas, esquema, leer, textos, validar};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask está dentro del repositorio")
        .to_path_buf()
}

fn terminos() -> Vec<textos::TerminoProhibido> {
    textos::cargar_terminos(&repo().join("contenido/terminos-prohibidos.toml")).unwrap()
}

#[test]
fn el_contenido_del_repositorio_no_tiene_errores() {
    let repo = repo();
    let mut problemas = Problemas::default();
    let contenido = leer::leer(&repo.join("contenido"), &repo, &mut problemas);
    validar::validar(&contenido, &repo, &terminos(), &mut problemas);
    let errores: Vec<String> = problemas.lista.iter().map(|p| p.to_string()).collect();
    assert_eq!(problemas.errores(), 0, "{errores:#?}");
    assert!(contenido.retos().count() >= 10);
}

#[test]
fn los_esquemas_guardados_estan_al_dia() {
    for (nombre, esquema) in esquema::todos() {
        let ruta = repo().join("contenido/esquema").join(nombre);
        let guardado = std::fs::read_to_string(&ruta)
            .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", ruta.display()));
        assert!(
            guardado.replace("\r\n", "\n") == esquema::como_texto(&esquema).unwrap(),
            "{nombre} cambió: ejecuta `cargo xtask esquema`"
        );
    }
}

/// Un reto «¿Compila?» correcto; cada prueba le cambia una cosa.
const BASE: &str = r#"id = "R05.99"
tipo = "compila"
titulo = "Un reto de prueba"
nivel = "N2"
conceptos = ["C05.4"]
estado = "borrador"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
    let plano = String::from("muelle 3");
    let copia = plano;
    println!("{plano} y {copia}");
}
'''
libro = "4.1"
explicacion = "`let copia = plano;` entrega la llave."
pistas = [
    { herramienta = "estetoscopio", texto = "Esto va de **mover**." },
    { herramienta = "rayos_x", texto = "Sigue a `plano`.", lineas = [3, 4] },
    { herramienta = "chuleta", texto = "Con números sí compila." },
]

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 4 }]

[compila]

[[compila.motivos]]
texto = "`plano` entregó su llave"
correcto = true

[[compila.motivos]]
texto = "Falta `mut`"
malentendido = "mut-para-mover"
feedback = "Mover no necesita `mut`."

[[compila.motivos]]
texto = "No se imprimen dos textos"
malentendido = "imprimir-consume"
feedback = "`println!` imprime varios."

[[compila.salidas]]
salida = "muelle 3 y muelle 3"
malentendido = "mover-copia"
feedback = "Un `String` no se fotocopia."

[[compila.salidas]]
salida = " y muelle 3"
malentendido = "mover-vacia-el-original"
feedback = "Mover deja la variable sin llave."
"#;

fn distrito() -> DistritoFuente {
    toml::from_str(
        r#"
        id = "05-el-puerto"
        parada = 5
        nombre = "El Puerto"
        publicado = false
        capitulos_temario = [5]
        "#,
    )
    .unwrap()
}

/// Valida `texto` como si fuera `R05.99-prueba.toml` y devuelve los mensajes.
fn mensajes(texto: &str) -> Vec<String> {
    let fuente: RetoFuente = match toml::from_str(texto) {
        Ok(fuente) => fuente,
        Err(error) => {
            let (linea, mensaje) = traducir_error(error.message(), error.span(), texto);
            return vec![format!("línea {:?}: {mensaje}", linea.map(|l| l.0))];
        }
    };
    let reto = RetoLeido {
        ruta: "R05.99-prueba.toml".into(),
        archivo: "R05.99-prueba.toml".into(),
        de_la_caja: false,
        variante: None,
        es_paso: false,
        distrito: "05-el-puerto".into(),
        texto: texto.into(),
        fuente,
    };
    let mut problemas = Problemas::default();
    validar::validar_reto(&reto, &distrito(), &terminos(), &mut problemas);
    problemas.lista.iter().map(|p| p.to_string()).collect()
}

fn contiene(lista: &[String], trozo: &str) -> bool {
    lista.iter().any(|m| m.contains(trozo))
}

#[test]
fn el_reto_base_es_valido() {
    let lista = mensajes(BASE);
    assert!(lista.is_empty(), "{lista:#?}");
}

/// `\d` admite cifras de cualquier alfabeto: por eso los patrones van con `[0-9]` (plan 6.6.2).
#[test]
fn los_identificadores_solo_admiten_cifras_del_0_al_9() {
    use xtask::contenido::fuente::{PATRON_CONCEPTO, PATRON_DISTRITO, PATRON_GUION, PATRON_RETO};
    for (patron, bueno, malo) in [
        (PATRON_RETO, "R05.1", "R٠٥.1"),
        (PATRON_CONCEPTO, "C05.4", "C٠٥.4"),
        (PATRON_GUION, "G05-mover-string", "G٠٥-mover-string"),
        (PATRON_DISTRITO, "05-el-puerto", "٠٥-el-puerto"),
    ] {
        let patron = regex::Regex::new(patron).unwrap();
        assert!(patron.is_match(bueno), "{patron} rechaza {bueno}");
        assert!(!patron.is_match(malo), "{patron} admite {malo}");
    }
}

#[test]
fn un_campo_mal_escrito_dice_cual_y_sugiere_el_bueno() {
    let lista = mensajes(&BASE.replace("explicacion =", "explicasion ="));
    assert!(
        contiene(
            &lista,
            "el campo «explicasion» no existe aquí. ¿Querías decir «explicacion»?"
        ),
        "{lista:#?}"
    );
    assert!(contiene(&lista, "línea Some(16)"), "{lista:#?}");
}

#[test]
fn la_tabla_de_otro_tipo_sobra() {
    let lista = mensajes(&BASE.replace("tipo = \"compila\"", "tipo = \"hueco\""));
    assert!(contiene(&lista, "falta su tabla [hueco]"), "{lista:#?}");
    assert!(
        contiene(&lista, "[compila]: sobra esta tabla"),
        "{lista:#?}"
    );
}

#[test]
fn las_pistas_van_en_orden_y_son_tres() {
    let lista = mensajes(&BASE.replace(
        "{ herramienta = \"chuleta\", texto = \"Con números sí compila.\" },",
        "",
    ));
    assert!(contiene(&lista, "hay 2: son exactamente 3"), "{lista:#?}");
    let lista = mensajes(&BASE.replace("\"estetoscopio\"", "\"chuleta\""));
    assert!(
        contiene(&lista, "la pista 1 tiene que ser «estetoscopio»"),
        "{lista:#?}"
    );
}

#[test]
fn el_enunciado_termina_en_interrogacion_o_dos_puntos() {
    let lista = mensajes(&BASE.replace("¿Compila este programa?", "Mira este programa."));
    assert!(
        contiene(&lista, "tiene que terminar en «?» o en «:»"),
        "{lista:#?}"
    );
}

#[test]
fn una_linea_de_error_que_no_existe() {
    let lista = mensajes(&BASE.replace("linea = 4 }]", "linea = 9 }]"));
    assert!(
        contiene(&lista, "la línea 9 no existe: el código tiene 5 líneas"),
        "{lista:#?}"
    );
}

#[test]
fn los_terminos_prohibidos_del_canon() {
    let lista = mensajes(&BASE.replace(
        "`let copia = plano;` entrega la llave.",
        "Lee el informe: es simplemente un golpe más.",
    ));
    assert!(contiene(&lista, "«informe» no se usa así"), "{lista:#?}");
    assert!(
        contiene(&lista, "«simplemente» no se usa así"),
        "{lista:#?}"
    );
    assert!(contiene(&lista, "«golpe» no se usa así"), "{lista:#?}");
}

#[test]
fn la_chuleta_no_puede_ser_el_mismo_programa() {
    let texto = BASE.replace(
        "{ herramienta = \"chuleta\", texto = \"Con números sí compila.\" },",
        "{ herramienta = \"chuleta\", texto = \"Mira:\", codigo = \"fn main() {\\n    let plano = String::from(\\\"muelle 4\\\");\\n    let copia = plano;\\n    println!(\\\"{copia}\\\");\\n}\\n\", salida = \"muelle 4\" },",
    );
    let lista = mensajes(&texto);
    assert!(
        contiene(&lista, "el código de la chuleta se parece un"),
        "{lista:#?}"
    );
}

#[test]
fn una_columna_de_mas_y_un_tabulador() {
    let texto = BASE.replace(
        "    let copia = plano;",
        "\tlet copia = plano; // un comentario muy largo que pasa de setenta y dos columnas",
    );
    let lista = mensajes(&texto);
    assert!(contiene(&lista, "tiene un tabulador"), "{lista:#?}");
    assert!(contiene(&lista, "columnas (máximo 72)"), "{lista:#?}");
}

#[test]
fn el_porque_sobra_en_un_reto_que_no_es_de_elegir() {
    let con_porque = format!(
        "{BASE}\n[porque]\nrazones = [{{ texto = \"a\", correcta = true }}, {{ texto = \"b\", malentendido = \"x\" }}, {{ texto = \"c\", malentendido = \"y\" }}]\n"
    );
    let lista = mensajes(&con_porque);
    assert!(contiene(&lista, "[porque]: sobra"), "{lista:#?}");
}

/// Con «Si no compila, ¿por qué?» solo en los que no compilan, se acierta sin leer el código.
#[test]
fn el_enunciado_de_compila_no_dice_de_que_lado_cae() {
    let con = |enunciado: &str| mensajes(&BASE.replace("¿Compila este programa?", enunciado));
    for mal in [
        "¿Compila este programa? Si no compila, ¿por qué?",
        "¿Compila? Si no, toca la línea:",
        "¿Compila este programa? Si compila, ¿qué imprime?",
    ] {
        let lista = con(mal);
        assert!(
            contiene(&lista, "solo habla de uno de los dos lados"),
            "{mal}: {lista:#?}"
        );
    }
    let los_dos =
        "¿Compila? Si no, toca la línea que señala el Escribano. Si compila, di cómo acaba:";
    assert!(con(los_dos).is_empty(), "{:#?}", con(los_dos));
}

/// Si faltaran los motivos cuando el programa compila, quien dijera «No compila» se quedaría sin
/// segundo paso, y eso ya le diría la respuesta.
#[test]
fn compila_ofrece_siempre_los_dos_lados() {
    let si_compila = BASE
        .replace("resultado = \"no_compila\"", "resultado = \"compila\"")
        .replace(
            "errores = [{ codigo = \"E0382\", linea = 4 }]",
            "salida = \"muelle 3 y muelle 3\"",
        )
        .replace(
            "malentendido = \"mover-copia\"\nfeedback = \"Un `String` no se fotocopia.\"",
            "correcta = true",
        );
    let lista = mensajes(&si_compila);
    assert_eq!(lista.len(), 1, "{lista:#?}");
    assert!(
        contiene(&lista, "si compila, ningún motivo es correcto"),
        "{lista:#?}"
    );
    let arreglado = si_compila.replace(
        "correcto = true",
        "malentendido = \"mover-borra-datos\"\nfeedback = \"No la entrega.\"",
    );
    assert!(
        mensajes(&arreglado).is_empty(),
        "{:#?}",
        mensajes(&arreglado)
    );
    let (sin_motivos, salidas) = (
        arreglado.split("[[compila.motivos]]").next().unwrap(),
        arreglado.split_once("[[compila.salidas]]").unwrap().1,
    );
    let lista = mensajes(&format!("{sin_motivos}[[compila.salidas]]{salidas}"));
    assert!(contiene(&lista, "van 3 o 4 motivos"), "{lista:#?}");
}

/// Dos programas pueden imprimir lo mismo y acabar de distinta manera.
#[test]
fn acabar_con_un_error_es_parte_de_la_salida() {
    let predecir = |panico: &str| {
        let principio = BASE.split("[verificacion]").next().unwrap();
        format!(
            r#"{principio}
[verificacion]
resultado = "panico"
salida = "3"
panico = {{ linea = 4, mensaje = "¡uy!" }}

[predecir_salida]
modo = "escribir"

[[predecir_salida.conocidas]]
salida = "3"
{panico}
malentendido = "sigue-tras-el-error"
feedback = "Se detiene en la línea 4."
"#
        )
        .replace("tipo = \"compila\"", "tipo = \"predecir_salida\"")
        .replace("¿Compila este programa?", "¿Qué imprime?")
    };
    let lista = mensajes(&predecir(""));
    assert!(!contiene(&lista, "es la salida real"), "{lista:#?}");
    let lista = mensajes(&predecir("panico = true"));
    assert!(
        contiene(&lista, "es la salida real («3» y se detiene con un error)"),
        "{lista:#?}"
    );
}

/// «Lectura fácil»: lo mismo que se pide a los textos normales, y lo suyo.
#[test]
fn los_textos_faciles() {
    let con = |enunciado: &str, explicacion: &str| {
        let texto = BASE
            .replace(
                "¿Compila este programa?\"\n",
                &format!("¿Compila con `copia`?\"\nenunciado_facil = \"{enunciado}\"\n"),
            )
            .replace(
                "entrega la llave.\"\n",
                &format!("entrega la llave.\"\nexplicacion_facil = \"{explicacion}\"\n"),
            );
        mensajes(&texto)
    };
    let bien = "La línea 3 mueve la llave a `copia`. `plano` se queda sin ella.";
    let lista = con("Fíjate en `copia`. ¿Compila este programa?", bien);
    assert!(lista.is_empty(), "{lista:#?}");

    let largo = "Esto ".repeat(21);
    for (enunciado, explicacion, dice) in [
        (
            "¿Compila `copia`? Sí o no.",
            bien,
            "enunciado_facil: tiene que terminar en",
        ),
        (
            "¿Compila este programa?",
            bien,
            "enunciado_facil: falta `copia`",
        ),
        (
            "¿Y `copia`? Si no compila, ¿por qué?",
            bien,
            "enunciado_facil: solo habla de uno",
        ),
        (
            "¿Compila con `copia`?",
            bien,
            "enunciado_facil: es igual que el normal",
        ),
        (
            "¿Compila `copia`?",
            largo.as_str(),
            "explicacion_facil: la frase «Esto Esto",
        ),
        (
            "¿Compila `copia`?",
            "Lee el informe.",
            "explicacion_facil: «informe»",
        ),
    ] {
        let lista = con(enunciado, explicacion);
        assert!(contiene(&lista, dice), "«{dice}» en {lista:#?}");
    }
}

/// Quien marca que el programa se detiene elige con qué mensaje, entre el real y los equivocados.
#[test]
fn si_entra_en_panico_van_los_mensajes_equivocados() {
    let mensaje = |texto: &str| {
        format!(
            r#"
[[predecir_salida.mensajes]]
texto = "{texto}"
malentendido = "sigue-tras-el-error"
feedback = "Ese es de otro sitio."
"#
        )
    };
    let predecir = |mensajes: &[&str]| {
        let principio = BASE.split("[verificacion]").next().unwrap();
        let mensajes: String = mensajes.iter().map(|m| mensaje(m)).collect();
        format!(
            r#"{principio}
[verificacion]
resultado = "panico"
salida = "3"
panico = {{ linea = 4, mensaje = "¡uy!" }}

[predecir_salida]
modo = "escribir"
{mensajes}"#
        )
        .replace("tipo = \"compila\"", "tipo = \"predecir_salida\"")
        .replace("¿Compila este programa?", "¿Qué imprime?")
    };
    let lista = mensajes(&predecir(&["¡ay!", "¡eh!"]));
    assert!(lista.is_empty(), "{lista:#?}");
    let lista = mensajes(&predecir(&[]));
    assert!(
        contiene(&lista, "van 2 o 3 mensajes equivocados"),
        "{lista:#?}"
    );
    let lista = mensajes(&predecir(&["¡uy!", "¡ay!", "¡ay!"]));
    assert!(contiene(&lista, "es el mensaje real"), "{lista:#?}");
    assert!(contiene(&lista, "está repetido"), "{lista:#?}");
    // Si no se detiene, no hay nada que preguntar.
    let tranquilo = predecir(&["¡ay!", "¡eh!"])
        .replace("resultado = \"panico\"", "resultado = \"compila\"")
        .replace("panico = { linea = 4, mensaje = \"¡uy!\" }\n", "");
    let lista = mensajes(&tranquilo);
    assert!(contiene(&lista, "sobran"), "{lista:#?}");
}
