//! Las insignias y los cosméticos de verdad, contados como los cuenta el canon (d.7, d.8 y d.11), y lo
//! que dice `cargo xtask contenido` cuando algo no cuadra.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use nucleo::contenido::{CategoriaCosmetico as Cosas, CategoriaLogro as Grupo, Coleccionables};
use nucleo::contenido::{Logro, Metal};
use xtask::contenido::leer::{self, Contenido};
use xtask::contenido::{Problemas, coleccion};

fn contar<T: Ord, C>(cosas: &[C], clase: impl Fn(&C) -> T) -> BTreeMap<T, usize> {
    let mut cuenta = BTreeMap::new();
    for cosa in cosas {
        *cuenta.entry(clase(cosa)).or_default() += 1;
    }
    cuenta
}

fn de_verdad() -> (Contenido, Coleccionables) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut problemas = Problemas::default();
    let contenido = leer::leer(&repo.join("contenido"), &repo, &mut problemas);
    coleccion::validar(&contenido, &[], &mut problemas);
    assert_eq!(problemas.errores(), 0, "{:#?}", problemas.lista);
    let glosario = &contenido.catalogos.glosario.fuente;
    let coleccionables = contenido.coleccion.compilar(glosario);
    (contenido, coleccionables.expect("hay colección"))
}

#[test]
fn las_118_insignias_son_las_del_canon() {
    let (_, coleccion) = de_verdad();
    let logros = &coleccion.logros;
    assert_eq!(logros.len(), 118);
    let grupos = contar(logros, |l| l.categoria);
    let esperados = [
        (Grupo::Distritos, 18),
        (Grupo::Habitos, 24),
        (Grupo::Maestria, 22),
        (Grupo::Perseverancia, 17),
        (Grupo::Exploracion, 12),
        (Grupo::Curiosidad, 8),
        (Grupo::Secretos, 7),
        (Grupo::Coleccionismo, 10),
    ];
    assert_eq!(grupos, BTreeMap::from(esperados));
    let metales = [
        (Metal::Hierro, 43),
        (Metal::Laton, 45),
        (Metal::Plata, 20),
        (Metal::PanDeOro, 10),
    ];
    assert_eq!(contar(logros, |l| l.metal), BTreeMap::from(metales));

    let cuantas = |cumple: fn(&Logro) -> bool| logros.iter().filter(|l| cumple(l)).count();
    assert_eq!(cuantas(|l| l.solo_escritorio), 7);
    assert_eq!(cuantas(|l| l.del_contrarreloj), 2);
    // Las secretas son todas de pan de oro, y no hay más ocultas que ellas.
    assert_eq!(cuantas(|l| l.oculto), 7);
    let secreta = |l: &Logro| l.categoria == Grupo::Secretos;
    let bien = |l: &Logro| l.oculto == secreta(l) && (!l.oculto || l.metal == Metal::PanDeOro);
    assert!(logros.iter().all(bien));
}

#[test]
fn el_catalogo_del_tuerto_suma_lo_que_dice_el_canon() {
    let (_, coleccion) = de_verdad();
    let todos = &coleccion.cosmeticos;
    let piezas = [
        (Cosas::EsmalteDial, 12, 2900),
        (Cosas::Placa, 10, 2550),
        (Cosas::Marco, 8, 2000),
        (Cosas::Panuelo, 13, 640),
        (Cosas::SonidoDial, 5, 1850),
        (Cosas::Ferro, 8, 1100),
        (Cosas::Terciopelo, 4, 1200),
        (Cosas::EsmalteInterfaz, 2, 2400),
        (Cosas::Portada, 7, 0),
        (Cosas::Anilla, 6, 0),
        (Cosas::Obra, 17, 7450),
        (Cosas::Trofeo, 17, 0),
    ];
    for (categoria, cuantas, coste) in piezas {
        let suyos = || todos.iter().filter(move |c| c.categoria == categoria);
        assert_eq!(suyos().count(), cuantas, "{categoria:?}");
        let suma: u32 = suyos().filter_map(|c| c.precio).sum();
        assert_eq!(suma, coste, "{categoria:?}");
    }
    let total: u32 = todos.iter().filter_map(|c| c.precio).sum();
    assert_eq!(total, 22_090);
    // De cada cosa que se pone hay una de serie, menos los marcos, los accesorios de Ferro y el
    // esmalte de la interfaz, que pueden no llevarse. De los pañuelos hay cuatro.
    let de_serie: Vec<_> = todos.iter().filter(|c| c.de_serie).cloned().collect();
    let una = [
        (Cosas::EsmalteDial, 1),
        (Cosas::Placa, 1),
        (Cosas::Panuelo, 4),
        (Cosas::SonidoDial, 1),
        (Cosas::Terciopelo, 1),
        (Cosas::Portada, 1),
        (Cosas::Anilla, 1),
    ];
    assert_eq!(contar(&de_serie, |c| c.categoria), BTreeMap::from(una));
}

// ---------------------------------------------------------------------------------------------
// Cuando algo no cuadra
// ---------------------------------------------------------------------------------------------

const LOGROS: &str = r#"#:schema esquema/logros.schema.json
[[logro]]
id = "primer_clac"
nombre = "Primer clac"
descripcion = "Abre tu primera caja."
categoria = "perseverancia"
metal = "hierro"
titulo = "Primer clac"
recompensas = ["trofeo_clac"]
condiciones = [{ de = "cajas_abiertas", al_menos = 1 }]
"#;

const COSMETICOS: &str = r#"#:schema esquema/cosmeticos.schema.json
[[cosmetico]]
id = "trofeo_clac"
nombre = "La primera cerradura"
categoria = "trofeo"

[[cosmetico]]
id = "esmalte_cobalto"
nombre = "Cobalto"
categoria = "esmalte_dial"
precio = 450
"#;

const RENOMBRES: &str = "#:schema esquema/renombres.schema.json\n";

/// Los mensajes de un contenido que solo trae estas tres cosas.
fn mensajes(logros: &str, cosmeticos: &str, renombres: &str) -> Vec<String> {
    let carpeta = tempfile::tempdir().unwrap();
    let repo = carpeta.path();
    let raiz = repo.join("contenido");
    fs::create_dir_all(raiz.join("distritos")).unwrap();
    for (nombre, texto) in [
        ("logros", logros),
        ("cosmeticos", cosmeticos),
        ("renombres", renombres),
    ] {
        fs::write(raiz.join(format!("{nombre}.toml")), texto).unwrap();
    }
    let mut problemas = Problemas::default();
    let contenido = leer::leer(&raiz, repo, &mut problemas);
    coleccion::validar(&contenido, &[], &mut problemas);
    let suyos = problemas.lista.iter().map(|p| p.to_string());
    // Los catálogos que faltan no son asunto de esta prueba.
    suyos
        .filter(|m| !m.contains("falta este catálogo"))
        .collect()
}

#[test]
fn lo_que_esta_bien_no_dice_nada() {
    let nada: [String; 0] = [];
    assert_eq!(mensajes(LOGROS, COSMETICOS, RENOMBRES), nada);
}

#[test]
fn cada_error_dice_que_arreglar() {
    let con = |de: &str, a: &str| {
        assert!(LOGROS.contains(de) || COSMETICOS.contains(de), "{de}");
        let (logros, cosmeticos) = (LOGROS.replace(de, a), COSMETICOS.replace(de, a));
        mensajes(&logros, &cosmeticos, RENOMBRES).join("\n")
    };
    let casos = [
        (
            "\"cajas_abiertas\"",
            "\"cajas_abierta\"",
            "¿Querías decir «cajas_abiertas»?",
        ),
        (
            "al_menos = 1",
            "con = \"5\", al_menos = 1",
            "no lleva `con`",
        ),
        (", al_menos = 1", "", "`al_menos` o `como_mucho`"),
        (
            "de = \"cajas_abiertas\"",
            "de = \"exploraciones\"",
            "falta `con`: una exploración",
        ),
        (
            "de = \"cajas_abiertas\"",
            "de = \"pestillos\", con = \"17\"",
            "no se puede medir",
        ),
        (
            "[\"trofeo_clac\"]",
            "[\"trofeo_clic\"]",
            "la recompensa trofeo_clic no está",
        ),
        (
            "recompensas = [\"trofeo_clac\"]\n",
            "",
            "trofeo_clac: no hay manera de conseguirlo",
        ),
        (
            "precio = 450",
            "precio = 450\nrango = 3",
            "más de una manera",
        ),
        (
            "precio = 450",
            "de_serie = true\ndesde = 5",
            "falta el `precio`",
        ),
        ("\"trofeo\"", "\"trofeos\"", "¿Querías decir «trofeo»?"),
    ];
    for (de, a, esperado) in casos {
        let dice = con(de, a);
        assert!(dice.contains(esperado), "{de} → {a}: {dice}");
    }
}

#[test]
fn un_renombre_va_de_uno_que_ya_no_existe_a_uno_que_si() {
    let renombres = format!("{RENOMBRES}[retos]\n\"R05.12\" = \"R05.61\"\n");
    let dice = mensajes(LOGROS, COSMETICOS, &renombres).join("\n");
    assert!(dice.contains("R05.61 no existe"), "{dice}");
}
