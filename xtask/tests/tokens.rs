//! Pruebas de `cargo xtask tokens` (spike S8): la fórmula de contraste, la validación del TOML, los
//! mensajes cuando un color no llega y que el `tokens.css` del repositorio está al día.

use std::path::{Path, PathBuf};

use xtask::tokens::vision::{Lab, ciede2000, distancia};
use xtask::tokens::{self, Modo, Rgb, Vision, contraste};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask está dentro del repositorio")
        .to_path_buf()
}

fn hex(texto: &str) -> Rgb {
    Rgb::desde_hex(texto).expect("color de prueba válido")
}

/// Redondea como se publican las cifras: dos decimales.
fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

// ---- La fórmula ----------------------------------------------------------------------------

#[test]
fn negro_sobre_blanco_da_21_y_un_color_consigo_mismo_da_1() {
    assert_eq!(r2(contraste(hex("#000000"), hex("#FFFFFF"))), 21.0);
    assert_eq!(r2(contraste(hex("#16332C"), hex("#16332C"))), 1.0);
}

#[test]
fn el_orden_de_los_colores_no_importa() {
    let a = hex("#E2BC5E");
    let b = hex("#16332C");
    assert_eq!(contraste(a, b), contraste(b, a));
}

#[test]
fn coincide_con_cifras_conocidas() {
    // El gris #777777 sobre blanco es el ejemplo clásico de «casi llega»: 4,48:1.
    assert_eq!(r2(contraste(hex("#777777"), hex("#FFFFFF"))), 4.48);
    // Las cifras del canon d.13.
    assert_eq!(r2(contraste(hex("#F1E8CF"), hex("#16332C"))), 11.13);
    assert_eq!(r2(contraste(hex("#13281F"), hex("#D8E4DC"))), 11.88);
    assert_eq!(r2(contraste(hex("#7A5A10"), hex("#D8E4DC"))), 4.87);
}

#[test]
fn solo_acepta_colores_rrggbb() {
    assert_eq!(Rgb::desde_hex("#16332c"), Some(Rgb(0x16, 0x33, 0x2C)));
    assert_eq!(Rgb::desde_hex("#163"), None);
    assert_eq!(Rgb::desde_hex("16332C"), None);
    assert_eq!(Rgb::desde_hex("#16332G"), None);
}

// ---- El archivo del repositorio ---------------------------------------------------------------

#[test]
fn los_tokens_del_repositorio_cumplen_y_el_css_esta_al_dia() {
    let repo = repo();
    let texto = std::fs::read_to_string(repo.join("app/src/lib/tema/tokens.toml")).unwrap();
    let leidos = tokens::leer(&texto).unwrap();
    let medidas = tokens::medir_contrastes(&leidos).unwrap();
    assert!(
        medidas.len() >= 80,
        "se miden pocas parejas: {}",
        medidas.len()
    );
    let errores = tokens::errores(&medidas);
    assert!(errores.is_empty(), "{errores:#?}");
    let distancias = tokens::medir_distancias(&leidos).unwrap();
    assert!(
        distancias.len() >= 180,
        "se miden pocas: {}",
        distancias.len()
    );
    let errores = tokens::errores_de_distancia(&distancias);
    assert!(errores.is_empty(), "{errores:#?}");

    let css = tokens::generar_css(&leidos, &medidas);
    let en_disco = std::fs::read_to_string(repo.join("app/src/lib/tema/tokens.css")).unwrap();
    assert!(
        tokens::mismo_texto(&css, &en_disco),
        "tokens.css no está al día: ejecuta `cargo xtask tokens`"
    );
}

#[test]
fn cada_ajuste_de_daltonismo_separa_lo_que_ese_daltonismo_junta() {
    let repo = repo();
    let texto = std::fs::read_to_string(repo.join("app/src/lib/tema/tokens.toml")).unwrap();
    let mut leidos = tokens::leer(&texto).unwrap();
    // Los colores de serie, medidos como los de las dos variantes, no pasan: por eso hacen falta.
    for medida in &mut leidos.distancia {
        medida.variante = None;
    }
    let medidas = tokens::medir_distancias(&leidos).unwrap();
    let se_juntan = |uno: &str, otro: &str, vision: Vision| {
        let suya = medidas.iter().find(|m| {
            let nombres = (m.uno.as_str(), m.otro.as_str());
            nombres == (uno, otro) && m.vision == vision && m.modo == Modo::Noche
        });
        !suya.expect("esa pareja se mide").cumple()
    };
    assert!(se_juntan("exito", "error", Vision::Deuteranopia));
    assert!(se_juntan("exito", "info", Vision::Tritanopia));
    assert!(se_juntan("error", "aviso", Vision::Tritanopia));
}

// ---- Lo que se parecen dos colores -----------------------------------------------------------------

#[test]
fn ciede2000_da_lo_que_dice_su_articulo() {
    // Parejas de la tabla de comprobación de Sharma, Wu y Dalal (2005), con sus cuatro decimales. Están las que
    // fallan si se media mal un tono a los dos lados del 0, si se olvida la corrección del azul o con los grises.
    for (uno, otro, esperada) in [
        ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
        ([50.0, -1.3802, -84.2814], [50.0, 0.0, -82.7485], 1.0000),
        ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
        ([50.0, 2.49, -0.001], [50.0, -2.49, 0.0009], 7.1792),
        ([50.0, 2.49, -0.001], [50.0, -2.49, 0.0011], 7.2195),
        ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
        (
            [60.2574, -34.0099, 36.2677],
            [60.4626, -34.1751, 39.4387],
            1.2644,
        ),
        ([2.0776, 0.0795, -1.135], [0.9033, -0.0636, -0.5514], 0.9082),
    ] {
        let lab = |[l, a, b]: [f64; 3]| Lab { l, a, b };
        for (x, y) in [(uno, otro), (otro, uno)] {
            let sale = ciede2000(lab(x), lab(y));
            assert!((sale - esperada).abs() < 0.0001, "{x:?} y {y:?}: {sale}");
        }
    }
}

#[test]
fn cada_daltonismo_junta_los_colores_que_confunde() {
    let (rojo, verde) = (hex("#FF9A8F"), hex("#86E0A8"));
    assert!(distancia(rojo, verde, Vision::Normal) > 50.0);
    assert!(distancia(rojo, verde, Vision::Deuteranopia) < 10.0);
    assert!(distancia(rojo, verde, Vision::Protanopia) < 15.0);
    assert!(distancia(rojo, verde, Vision::Tritanopia) > 50.0);
    let azul = hex("#8CC8FF");
    assert!(distancia(verde, azul, Vision::Deuteranopia) > 30.0);
    assert!(distancia(verde, azul, Vision::Tritanopia) < 10.0);
    // Un gris es gris para todo el mundo.
    for vision in [Vision::Protanopia, Vision::Deuteranopia, Vision::Tritanopia] {
        assert!(distancia(hex("#808080"), hex("#808080"), vision) < 0.01);
        assert!(distancia(hex("#000000"), hex("#FFFFFF"), vision) > 99.0);
    }
}

#[test]
fn dos_colores_que_se_confunden_fallan_y_se_dice_con_que_ojos() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "bien", dia = "#1B6E41", noche = "#86E0A8" },
  { nombre = "mal", dia = "#A8231B", noche = "#FF9A8F" },
  { nombre = "dato", valor = "#8CC8FF" },
]

[[distancia]]
de = ["bien"]
a = ["mal"]
vision = ["normal", "deuteranopia"]
minimo = 18.0

[[distancia]]
entre = ["bien", "mal", "dato"]
vision = ["normal"]
minimo = 18.0
"##;
    let leidos = tokens::leer(toml).unwrap();
    let medidas = tokens::medir_distancias(&leidos).unwrap();
    // Una pareja con dos visiones y tres parejas con una, de noche y de día.
    assert_eq!(medidas.len(), 10);
    let errores = tokens::errores_de_distancia(&medidas);
    assert_eq!(errores.len(), 2, "{errores:#?}");
    assert!(
        errores[0].starts_with(
            "bien y mal (noche, deuteranopia): #86E0A8 y #FF9A8F se parecen demasiado"
        ),
        "{}",
        errores[0]
    );
}

#[test]
fn una_distancia_mal_escrita_se_detecta_antes_de_medir() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "uno", valor = "#FFFFFF" },
  { nombre = "codigo-comentario", valor = "#444444" },
  { nombre = "codigo-tipo", valor = "#8CC8FF" },
]

[[distancia]]
entre = ["uno"]
vision = ["normal"]
minimo = 10.0

[[distancia]]
entre = ["uno", "dos"]
de = ["uno"]
vision = ["normal"]
minimo = 10.0
variante = "ninguna"
"##;
    let error = tokens::leer(toml).unwrap_err();
    for esperado in [
        "la distancia 1 no mide nada",
        "la distancia 2 usa «dos», que no existe",
        "la distancia 2 cita la variante «ninguna»",
        "la distancia 2 necesita `de` y `a`, los dos",
        "«codigo-tipo» da color al código",
    ] {
        assert!(error.contains(esperado), "falta «{esperado}» en:\n{error}");
    }
    assert!(!error.contains("codigo-comentario"), "{error}");
}

// ---- El CSS generado ---------------------------------------------------------------------------

const MINIMO: &str = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "fondo", dia = "#FFFFFF", noche = "#000000" },
  { nombre = "letra", dia = "#000000", noche = "#FFFFFF", nota = "la tinta" },
  { nombre = "fijo", valor = "#E2BC5E" },
  { nombre = "igual", dia = "#123456", noche = "#123456" },
  { nombre = "copia", valor = "var(--letra)" },
]

[[variante]]
nombre = "alto"
selector = ":root[data-contraste='alto']"
tokens = [ { nombre = "fondo", dia = "#EEEEEE", noche = "#111111" } ]

[[contraste]]
texto = "copia"
fondo = "fondo"
tipo = "texto"
"##;

#[test]
fn light_dark_recibe_primero_el_dia_y_despues_la_noche() {
    let leidos = tokens::leer(MINIMO).unwrap();
    let css = tokens::generar_css(&leidos, &[]);
    assert!(
        css.contains("--fondo: light-dark(#FFFFFF, #000000);"),
        "{css}"
    );
    assert!(css.contains("--letra: light-dark(#000000, #FFFFFF); /* la tinta */"));
    assert!(css.contains("--fijo: #E2BC5E;"));
    // Si el día y la noche coinciden, no hace falta light-dark().
    assert!(css.contains("--igual: #123456;"));
    assert!(css.contains("--copia: var(--letra);"));
    assert!(css.contains("color-scheme: light dark;"));
    assert!(css.contains(":root[data-tema='noche'] {\n\tcolor-scheme: dark;"));
    assert!(css.contains(":root[data-tema='dia'] {\n\tcolor-scheme: light;"));
    assert!(
        css.contains(":root[data-contraste='alto'] {\n\t--fondo: light-dark(#EEEEEE, #111111);")
    );
}

#[test]
fn las_referencias_se_siguen_al_medir() {
    let leidos = tokens::leer(MINIMO).unwrap();
    let medidas = tokens::medir_contrastes(&leidos).unwrap();
    // `copia` es var(--letra): negro sobre blanco de día y blanco sobre negro de noche.
    assert_eq!(medidas.len(), 2);
    assert!(medidas.iter().all(|m| r2(m.contraste) == 21.0));
}

#[test]
fn generar_dos_veces_da_el_mismo_texto() {
    let leidos = tokens::leer(MINIMO).unwrap();
    let medidas = tokens::medir_contrastes(&leidos).unwrap();
    assert_eq!(
        tokens::generar_css(&leidos, &medidas),
        tokens::generar_css(&leidos, &medidas)
    );
}

#[test]
fn compara_sin_fijarse_en_los_finales_de_linea() {
    assert!(tokens::mismo_texto("a\r\nb\r\n", "a\nb\n"));
    assert!(!tokens::mismo_texto("a\nb\n", "a\nc\n"));
}

// ---- Los errores dicen qué hacer -----------------------------------------------------------------

#[test]
fn un_contraste_que_no_llega_falla_con_un_mensaje_claro() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "fondo", dia = "#FFFFFF", noche = "#16332C" },
  { nombre = "gris", dia = "#777777", noche = "#F1E8CF" },
]

[[contraste]]
texto = "gris"
fondo = "fondo"
tipo = "texto"
"##;
    let leidos = tokens::leer(toml).unwrap();
    let medidas = tokens::medir_contrastes(&leidos).unwrap();
    let errores = tokens::errores(&medidas);
    // De noche cumple (11,13:1); de día, #777777 sobre blanco da 4,48:1.
    assert_eq!(errores.len(), 1, "{errores:#?}");
    assert!(
        errores[0].starts_with(
            "gris sobre fondo (día): #777777 con #FFFFFF da 4,48:1 y necesita al menos 4,50:1 (texto)"
        ),
        "{}",
        errores[0]
    );
}

#[test]
fn el_minimo_propio_y_el_de_interfaz_se_respetan() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "fondo", valor = "#FFFFFF" },
  { nombre = "borde", valor = "#949494" },
  { nombre = "tenue", valor = "#595959" },
]

[[contraste]]
texto = "borde"
fondo = "fondo"
tipo = "interfaz"

[[contraste]]
texto = "tenue"
fondo = "fondo"
tipo = "texto"
minimo = 7.0
"##;
    let leidos = tokens::leer(toml).unwrap();
    let medidas = tokens::medir_contrastes(&leidos).unwrap();
    let errores = tokens::errores(&medidas);
    // #949494 sobre blanco da 3,03:1: vale para un borde. #595959 da 7,00:1: llega justo al 7.
    assert!(errores.is_empty(), "{errores:#?}");
}

#[test]
fn una_cifra_del_canon_que_no_coincide_falla() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "fondo", dia = "#D8E4DC", noche = "#16332C" },
  { nombre = "texto", dia = "#13281F", noche = "#F1E8CF" },
]

[[contraste]]
texto = "texto"
fondo = "fondo"
tipo = "texto"
canon = { noche = 11.13, dia = 12.50 }
"##;
    let leidos = tokens::leer(toml).unwrap();
    let errores = tokens::errores(&tokens::medir_contrastes(&leidos).unwrap());
    assert_eq!(errores.len(), 1, "{errores:#?}");
    assert!(
        errores[0].contains("el canon declara 12,50:1"),
        "{}",
        errores[0]
    );
    assert!(errores[0].contains("da 11,88:1"), "{}", errores[0]);
}

#[test]
fn los_nombres_mal_escritos_se_detectan_antes_de_medir() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "fondo", dia = "#FFFFFF", noche = "#000000" },
  { nombre = "fondo", valor = "#FFFFFF" },
  { nombre = "Raro", valor = "1" },
  { nombre = "mitad", dia = "#FFFFFF" },
  { nombre = "roto", valor = "#12345" },
  { nombre = "perdido", valor = "var(--no-existe)" },
]

[[variante]]
nombre = "alto"
selector = ":root[data-contraste='alto']"
tokens = [ { nombre = "fondoo", valor = "#000000" } ]

[[contraste]]
texto = "letra"
fondo = "fondo"
tipo = "texto"
variante = "bajo"
"##;
    let error = tokens::leer(toml).unwrap_err();
    for esperado in [
        "el token «fondo» está declarado dos veces",
        "«Raro» no vale como nombre",
        "«mitad» necesita `dia` y `noche`, o solo `valor`",
        "«roto»: valor = \"#12345\" no es un color #RRGGBB",
        "«perdido» usa var(--no-existe), que no existe",
        "la variante «alto» cambia «fondoo», que no existe en ningún grupo",
        "cita la variante «bajo», que no existe",
        "usa «letra», que no existe",
    ] {
        assert!(error.contains(esperado), "falta «{esperado}» en:\n{error}");
    }
}

#[test]
fn medir_algo_que_no_es_un_color_lo_dice() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [
  { nombre = "fondo", valor = "#FFFFFF" },
  { nombre = "radio", valor = "8px" },
]

[[contraste]]
texto = "radio"
fondo = "fondo"
tipo = "interfaz"
"##;
    let leidos = tokens::leer(toml).unwrap();
    let error = tokens::medir_contrastes(&leidos).unwrap_err();
    assert!(error.contains("«radio» vale «8px»"), "{error}");
}

#[test]
fn un_campo_desconocido_en_el_toml_es_un_error() {
    let toml = r##"
[[grupo]]
titulo = "Prueba"
tokens = [ { nombre = "fondo", valor = "#FFFFFF", noce = "#000000" } ]
"##;
    let error = tokens::leer(toml).unwrap_err();
    assert!(error.contains("noce"), "{error}");
}
