//! Pruebas de `cargo xtask sonidos`: lo que comprueba de `contenido/sonidos.toml`, el TypeScript que
//! genera y que el del repositorio está al día.

use std::path::Path;

use xtask::generado::{leer_texto, poner_al_dia};
use xtask::sonidos::{self, TIPOS, TOML, TS};

fn repo() -> &'static Path {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask.parent().expect("xtask está dentro del repositorio")
}

/// Tres efectos de los de verdad: el primero no lleva subtítulo; los otros dos, sí.
fn efectos() -> Vec<String> {
    ["ui_tecla", "dial_trinquete", "monedas"]
        .map(Into::into)
        .into()
}

const BIEN: &str = r#"
[[sonido]]
id = "ui_tecla"
bus = "interfaz"
variaciones = 4

[[sonido]]
id = "dial_trinquete"
bus = "efectos"
variaciones = 6
subtitulo = "tic del dial"

[[sonido]]
id = "monedas"
bus = "efectos"
variaciones = 3
subtitulo = "monedas"
"#;

/// El error que da `BIEN` al cambiar un trozo por otro.
fn error_con(antes: &str, despues: &str) -> String {
    assert!(BIEN.contains(antes), "«{antes}» no está en el ejemplo");
    sonidos::leer(&BIEN.replacen(antes, despues, 1), &efectos()).unwrap_err()
}

#[test]
fn los_sonidos_del_repositorio_valen_y_el_ts_esta_al_dia() {
    let efectos = sonidos::leer_efectos(&leer_texto(repo(), TIPOS).unwrap()).unwrap();
    assert_eq!(efectos.len(), 24);
    let sonidos = sonidos::leer(&leer_texto(repo(), TOML).unwrap(), &efectos).unwrap();
    let ts = sonidos::generar_ts(&sonidos);
    poner_al_dia(repo(), "sonidos", &[(TS, ts)], true).unwrap();
}

#[test]
fn se_genera_una_ficha_por_linea_y_solo_con_los_campos_que_tiene() {
    let toml = r#"
        [[sonido]]
        id = "luz_dentro"
        bus = "musica"
        variaciones = 1
        afinado = true

        [[sonido]]
        id = "escribano_lee"
        bus = "efectos"
        variaciones = 6
        segun = "caja"
        bucle = true
        subtitulo = "l'ultima \\ línea"
    "#;
    let efectos = ["luz_dentro", "escribano_lee"].map(String::from);
    let ts = sonidos::generar_ts(&sonidos::leer(toml, &efectos).unwrap());
    let esperado = r"
export const SONIDOS: TablaDeSonidos = {
	luz_dentro: { bus: 'musica', variaciones: 1, afinado: true },
	escribano_lee: { bus: 'efectos', variaciones: 6, segun: 'caja', bucle: true, subtitulo: 'l\'ultima \\ línea' }
};
";
    assert!(ts.ends_with(esperado), "{ts}");
    assert!(ts.contains("No lo edites a mano"));
}

#[test]
fn los_efectos_son_los_de_la_lista_de_typescript() {
    let tipos =
        "import x from 'y';\nexport const EFECTOS = [\n\t'ui_tecla',\n\t'monedas'\n] as const;\n";
    assert_eq!(
        sonidos::leer_efectos(tipos).unwrap(),
        ["ui_tecla", "monedas"]
    );
    let error = sonidos::leer_efectos("export const OTROS = ['uno'];").unwrap_err();
    assert!(error.contains(TIPOS), "{error}");
}

#[test]
fn un_id_de_mas_de_menos_repetido_o_fuera_de_su_sitio() {
    let mal_escrito = error_con("dial_trinquete", "dial_trinkete");
    assert!(
        mal_escrito.contains("«dial_trinkete» no está en la lista EFECTOS")
            && mal_escrito.contains("¿Querías decir «dial_trinquete»?")
            && mal_escrito.contains("falta «dial_trinquete»"),
        "{mal_escrito}"
    );
    let nuevo = format!(
        "{BIEN}\n[[sonido]]\nid = \"paraguas\"\nbus = \"efectos\"\nvariaciones = 1\nsubtitulo = \"x\""
    );
    let error = sonidos::leer(&nuevo, &efectos()).unwrap_err();
    assert!(
        error.contains("Si es nuevo, añádelo primero allí"),
        "{error}"
    );
    // Sin los demás problemas: que sobre uno no quiere decir que los otros estén mal puestos.
    assert!(
        error.starts_with(&format!("en {TOML}, «paraguas»")),
        "{error}"
    );

    let repetido = error_con("\"monedas\"\nbus", "\"dial_trinquete\"\nbus");
    assert!(
        repetido.contains("«dial_trinquete» está dos veces")
            && repetido.contains("falta «monedas»"),
        "{repetido}"
    );

    let cambiados = [efectos()[1].clone(), efectos()[0].clone(), "monedas".into()];
    let error = sonidos::leer(BIEN, &cambiados).unwrap_err();
    assert!(
        error.contains("«ui_tecla» está donde tendría que ir «dial_trinquete»"),
        "{error}"
    );

    assert!(error_con("id = \"monedas\"\n", "").contains("el sonido n.º 3 no tiene `id`"));
}

#[test]
fn cada_campo_dice_que_le_pasa() {
    let casos = [
        ("bus = \"interfaz\"\n", "", "«ui_tecla»: falta `bus`"),
        (
            "bus = \"interfaz\"",
            "bus = \"botones\"",
            "«ui_tecla»: no hay ningún bus «botones». Puede ser: musica, ambiente, efectos, interfaz",
        ),
        (
            "variaciones = 6",
            "variaciones = 0",
            "«dial_trinquete»: `variaciones`",
        ),
        ("variaciones = 6\n", "", "«dial_trinquete»: `variaciones`"),
        (
            "variaciones = 6",
            "variaciones = 6\nsegun = \"puerta\"",
            "`segun` no puede ser «puerta». Puede ser: caja, metal",
        ),
        (
            "variaciones = 6",
            "variaciones = 6\nsegun = \"metal\"",
            "con `segun = \"metal\"` hacen falta 4 variaciones, una por cada caso: hierro, latón, plata",
        ),
        (
            "variaciones = 4",
            "variaciones = 4\nsubtitulo = \"clic\"",
            "«ui_tecla»: este efecto no lleva subtítulo",
        ),
        (
            "subtitulo = \"tic del dial\"\n",
            "",
            "«dial_trinquete»: falta `subtitulo`",
        ),
        ("\"tic del dial\"", "\" \"", "`subtitulo` está vacío"),
        (
            "\"tic del dial\"",
            "\"[tic del dial]\"",
            "quita los corchetes",
        ),
        (
            "\"tic del dial\"",
            "\"tic del dial \"",
            "sin espacios alrededor",
        ),
        // Los que no se pueden leer dicen la línea.
        (
            "variaciones = 4",
            "variacion = 4",
            "línea 5 («variacion = 4»): el campo «variacion» no existe aquí. ¿Querías decir «variaciones»?",
        ),
        ("variaciones = 4", "variaciones = \"4\"", "línea 5"),
    ];
    for (antes, despues, esperado) in casos {
        let error = error_con(antes, despues);
        assert!(error.contains(esperado), "falta «{esperado}» en:\n{error}");
        assert!(error.contains(TOML), "{error}");
    }
}
