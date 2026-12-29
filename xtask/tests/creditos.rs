//! Pruebas de `cargo xtask creditos`: los patrones, lo que comprueba del registro, lo que genera y que en
//! el repositorio no hay ningún archivo publicado sin registrar.

use std::collections::BTreeSet;
use std::path::Path;

use xtask::creditos::{
    self, JSON, MD, Revision, TOML, archivos, encaja, generar_json, generar_md, ignorados,
    publicados, revisar,
};
use xtask::generado::{leer_texto, poner_al_dia};

fn repo() -> &'static Path {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask.parent().expect("xtask está dentro del repositorio")
}

// ---- El repositorio ---------------------------------------------------------------------------

#[test]
fn todo_lo_que_se_publica_esta_registrado() {
    let registro = creditos::leer(&leer_texto(repo(), TOML).unwrap()).unwrap();
    let archivos = archivos(repo()).unwrap();
    assert!(publicados(&archivos).count() > 200);
    // Lo que git ignora se genera en cada equipo: en la CI no está, y aquí tampoco cuenta.
    assert!(!archivos.iter().any(|a| a.contains("static/contenido/")));
    let Revision { errores, .. } = revisar(&registro, &archivos, false);
    assert!(errores.is_empty(), "{errores:#?}");
}

#[test]
fn los_creditos_del_repositorio_estan_al_dia() {
    let registro = creditos::leer(&leer_texto(repo(), TOML).unwrap()).unwrap();
    let generados = [
        (JSON, generar_json(&registro).unwrap()),
        (MD, generar_md(&registro)),
    ];
    poner_al_dia(repo(), "creditos", &generados, true).unwrap();
}

// ---- Los patrones -----------------------------------------------------------------------------

#[test]
fn un_asterisco_vale_por_un_nombre_y_dos_por_carpetas() {
    let casos = [
        ("arte/dial.svg", "arte/dial.svg", true),
        ("arte/dial.svg", "arte/dial.svgz", false),
        ("arte/dial.svg", "app/arte/dial.svg", false),
        ("arte/*", "arte/dial.svg", true),
        ("arte/*", "arte/svg/dial.svg", false),
        ("arte/*.svg", "arte/dial.svg", true),
        ("arte/*.svg", "arte/dial.png", false),
        ("arte/caja_*_1x*.avif", "arte/caja_noche_1x.b524.avif", true),
        (
            "arte/caja_*_1x*.avif",
            "arte/caja_noche_2x.b524.avif",
            false,
        ),
        // El trozo que sigue al asterisco puede salir antes de donde toca.
        ("arte/*.svg", "arte/dial.svg.svg", true),
        ("arte/año*.svg", "arte/año-ñu.svg", true),
        ("arte/**", "arte/dial.svg", true),
        ("arte/**", "arte/svg/generados/dial.svg", true),
        ("arte/**", "artes/dial.svg", false),
        ("arte/**/dial.svg", "arte/dial.svg", true),
        ("arte/**/dial.svg", "arte/svg/generados/dial.svg", true),
        ("arte/**/svg/*", "arte/svg/generados/dial.svg", false),
        ("arte/", "arte/dial.svg", false),
    ];
    for (patron, ruta, esperado) in casos {
        assert_eq!(encaja(patron, ruta), esperado, "{patron} con {ruta}");
    }
}

#[test]
fn del_gitignore_se_sacan_las_rutas() {
    let gitignore =
        "node_modules/\n# static/no/\n\nstatic/contenido/\n/src/generado.ts\n/build\n*.sqlite\n";
    assert_eq!(
        ignorados(gitignore, "app/"),
        ["app/static/contenido/**", "app/src/generado.ts"]
    );
}

// ---- El registro ------------------------------------------------------------------------------

const BIEN: &str = r#"
[[obra]]
id = "lluvia"
titulo = "Lluvia en chapa"
autor = "Ana"
licencia = "CC-BY-4.0"
seccion = "sonido"
origen = "https://ejemplo.org/lluvia"
consultado = "2026-12-16"
usado_en = ["app/static/audio/lluvia.*"]
cambios = "Recortada."
atribucion = "«Lluvia en chapa» de Ana, con licencia CC BY 4.0"
nota = "secreto uno"

[[obra]]
id = "letra"
titulo = "Letra"
autor = "Luis"
licencia = "OFL-1.1"
seccion = "tipografia"
origen = "https://ejemplo.org/letra"
consultado = "2026-12-16"
usado_en = ["app/static/letra.woff2", "app/static/OFL.txt"]

[[obra]]
id = "candidata"
titulo = "Sirena"
autor = "Eva"
licencia = "CC0-1.0"
seccion = "musica"
origen = "https://ejemplo.org/sirena"
consultado = "2026-12-16"
usado_en = []

[[propio]]
titulo = "La caja"
autor = "El proyecto"
licencia = "CC-BY-SA-4.0"
seccion = "sonido"
patrones = ["app/static/arte/**"]
nota = "secreto dos"

[[propio]]
titulo = "La web"
autor = "El proyecto"
licencia = "MIT OR Apache-2.0"
patrones = ["app/static/_headers"]
"#;

const ARCHIVOS: [&str; 7] = [
    "app/src/otra-cosa.svg", // no se publica tal cual: puede no estar registrado
    "app/static/OFL.txt",
    "app/static/_headers",
    "app/static/arte/noche/caja.avif",
    "app/static/audio/lluvia.m4a",
    "app/static/audio/lluvia.webm",
    "app/static/letra.woff2",
];

fn revisar_texto(toml: &str, archivos: &[&str], publicacion: bool) -> Revision {
    let archivos: BTreeSet<String> = archivos.iter().map(ToString::to_string).collect();
    revisar(&creditos::leer(toml).unwrap(), &archivos, publicacion)
}

/// `BIEN` con un trozo cambiado por otro.
fn con(antes: &str, despues: &str) -> String {
    assert!(BIEN.contains(antes), "«{antes}» no está en el ejemplo");
    BIEN.replacen(antes, despues, 1)
}

#[test]
fn un_registro_completo_no_tiene_problemas() {
    assert_eq!(revisar_texto(BIEN, &ARCHIVOS, true), Revision::default());
}

#[test]
fn un_archivo_publicado_sin_registrar_es_un_error() {
    let mut con_otro = ARCHIVOS.to_vec();
    con_otro.push("app/static/audio/trueno.webm");
    let Revision { errores, avisos } = revisar_texto(BIEN, &con_otro, false);
    assert_eq!(errores.len(), 1, "{errores:#?}");
    assert!(errores[0].starts_with("app/static/audio/trueno.webm se publica y no está registrado"));
    assert!(avisos.is_empty());
}

#[test]
fn cada_fallo_del_registro_dice_donde_esta() {
    let casos = [
        ("autor = \"Ana\"\n", "", "«lluvia»: falta `autor`"),
        (
            "titulo = \"Letra\"",
            "titulo = \"\"",
            "«letra»: falta `titulo`",
        ),
        ("id = \"lluvia\"\n", "", "la obra n.º 1: falta `id`"),
        ("seccion = \"tipografia\"\n", "", "«letra»: falta `seccion`"),
        ("usado_en = []\n", "", "«candidata»: falta `usado_en`"),
        (
            "id = \"letra\"",
            "id = \"lluvia\"",
            "«lluvia» está dos veces",
        ),
        (
            "consultado = \"2026-12-16\"",
            "consultado = \"16-12-2026\"",
            "«lluvia»: `consultado` es una fecha",
        ),
        (
            "https://ejemplo.org/lluvia",
            "C:/descargas/lluvia.wav",
            "«lluvia»: `origen` es la dirección",
        ),
        (
            "atribucion = \"«Lluvia en chapa» de Ana, con licencia CC BY 4.0\"\n",
            "",
            "«lluvia»: la licencia CC BY obliga a citar al autor",
        ),
        (
            ", \"app/static/OFL.txt\"",
            "",
            "«letra»: la licencia OFL obliga",
        ),
        (
            "app/static/letra.woff2",
            "app/static/letras.woff2",
            "«letra»: no hay ningún archivo en app/static/letras.woff2",
        ),
        (
            "licencia = \"CC0-1.0\"",
            "licencia = \"CC-BY-NC-4.0\"",
            "«candidata»: la licencia CC-BY-NC-4.0 no se acepta (plan 5.13.9). Valen: CC0-1.0",
        ),
        (
            "licencia = \"CC-BY-SA-4.0\"",
            "licencia = \"CC0-1.0\"",
            "«La caja»: la licencia CC0-1.0 no es de las del proyecto",
        ),
        (
            "patrones = [\"app/static/arte/**\"]\n",
            "",
            "«La caja»: falta `patrones`",
        ),
        (
            "app/static/arte/**",
            "app/static/renders/**",
            "«La caja»: no hay ningún archivo en app/static/renders/**",
        ),
    ];
    for (antes, despues, esperado) in casos {
        let Revision { errores, .. } = revisar_texto(&con(antes, despues), &ARCHIVOS, false);
        assert!(
            errores.iter().any(|e| e.contains(esperado)),
            "falta «{esperado}» en:\n{errores:#?}"
        );
    }
    // Un campo o una sección que no existen no pasan de la lectura, que dice la línea.
    for (antes, despues, linea) in [
        ("autor = \"Ana\"", "autora = \"Ana\"", "línea 5"),
        ("seccion = \"sonido\"", "seccion = \"sonidos\"", "línea 7"),
    ] {
        let error = creditos::leer(&con(antes, despues)).unwrap_err();
        assert!(
            error.contains(linea) && error.contains("¿Querías decir"),
            "{error}"
        );
    }
}

#[test]
fn lo_que_es_de_prueba_avisa_y_al_publicar_falla() {
    let prueba = con(
        "licencia = \"CC-BY-4.0\"",
        "licencia = \"LicenseRef-Prueba\"\nantes_de_publicar = \"grabar otra\"",
    )
    .replace("https://ejemplo.org/lluvia", "C:/lluvia.wav");
    let sin_decidir = con("\"CC-BY-SA-4.0\"", "\"PENDIENTE\"");
    for (toml, aviso) in [
        (prueba, "«lluvia», antes de publicar: grabar otra"),
        (
            sin_decidir,
            "«La caja», antes de publicar: decidir su licencia",
        ),
    ] {
        let normal = revisar_texto(&toml, &ARCHIVOS, false);
        assert_eq!(normal.avisos, [aviso]);
        assert!(normal.errores.is_empty(), "{:#?}", normal.errores);
        let al_publicar = revisar_texto(&toml, &ARCHIVOS, true);
        assert_eq!(al_publicar.errores, [aviso]);
        assert!(al_publicar.avisos.is_empty());
    }
    // Lo que todavía no se usa no impide publicar nada.
    let candidata = con(
        "usado_en = []",
        "usado_en = []\nantes_de_publicar = \"escucharla\"",
    );
    assert_eq!(
        revisar_texto(&candidata, &ARCHIVOS, true),
        Revision::default()
    );
}

// ---- Lo que se genera -------------------------------------------------------------------------

#[test]
fn el_json_va_por_secciones_y_sin_nada_interno() {
    let json = generar_json(&creditos::leer(BIEN).unwrap()).unwrap();
    let leido: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        leido,
        serde_json::json!({ "secciones": [
            { "id": "sonido", "nombre": "Sonido", "obras": [
                {
                    "titulo": "Lluvia en chapa",
                    "autor": "Ana",
                    "licencia": "CC BY 4.0",
                    "enlace_licencia": "https://creativecommons.org/licenses/by/4.0/deed.es",
                    "origen": "https://ejemplo.org/lluvia",
                    "cambios": "Recortada.",
                    "atribucion": "«Lluvia en chapa» de Ana, con licencia CC BY 4.0",
                    "propia": false
                },
                {
                    "titulo": "La caja",
                    "autor": "El proyecto",
                    "licencia": "CC BY-SA 4.0",
                    "enlace_licencia": "https://creativecommons.org/licenses/by-sa/4.0/deed.es",
                    "propia": true
                }
            ] },
            { "id": "tipografia", "nombre": "Tipografía", "obras": [
                {
                    "titulo": "Letra",
                    "autor": "Luis",
                    "licencia": "SIL OFL 1.1",
                    "enlace_licencia": "https://openfontlicense.org",
                    "origen": "https://ejemplo.org/letra",
                    "propia": false
                }
            ] }
        ] })
    );
    assert!(json.ends_with("}\n"));
}

#[test]
fn el_markdown_dice_lo_mismo() {
    let md = generar_md(&creditos::leer(BIEN).unwrap());
    let sonido = "
## Sonido

- **Lluvia en chapa**, de Ana. Licencia: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.es). \
[Página de la obra](https://ejemplo.org/lluvia). «Lluvia en chapa» de Ana, con licencia CC BY 4.0. \
Cambios: Recortada.
- **La caja**, de El proyecto. Licencia: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.es).

## Tipografía
";
    assert!(md.contains(sonido), "{md}");
    for interno in ["secreto", "app/static", "Sirena", "La web"] {
        assert!(!md.contains(interno), "sobra «{interno}» en:\n{md}");
    }
}

#[test]
fn una_ruta_del_equipo_no_sale_en_los_creditos() {
    let toml = con("https://ejemplo.org/lluvia", "C:/descargas/lluvia.wav");
    let registro = creditos::leer(&toml).unwrap();
    for generado in [generar_json(&registro).unwrap(), generar_md(&registro)] {
        assert!(generado.contains("Lluvia en chapa"));
        assert!(!generado.contains("C:/"), "{generado}");
    }
}
