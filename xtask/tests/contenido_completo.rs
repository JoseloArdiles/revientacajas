//! Un contenido inventado pero completo: un distrito publicado, con sus tres cajas, su caja del
//! distrito, su plan del Jefe, un guion y los catálogos. Cada prueba le cambia una cosa y mira qué
//! dice `cargo xtask contenido`.
//!
//! El contenido de verdad todavía está a medias, así que aquí es donde se comprueba que un distrito
//! terminado pasa entero y llega bien hasta el núcleo.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use ::taller::ContenidoTaller;
use ::taller::etapas::Validacion;
use ::taller::retos::{Forma, QuePrueba};
use memoria::Laminas;
use nucleo::contenido::{BloqueEscena, CuandoEscena, Escena, Expresion, Tono};
use nucleo::contenido::{BloquePlan, ClaseParte, Cuerpo, Dictamen, Indice, ParteFicha, Personaje};
use nucleo::contenido::{PlanDelJefe, Valoracion};
use nucleo::evaluar::{evaluar, soluciones};
use nucleo::{
    Baraja, CajaId, Catalogo, Parada, Respuesta, RetoId, Veredicto, VistaCuerpo, VistaReto,
};
use tempfile::TempDir;
use xtask::contenido::ejecucion::{self, Diag, Entorno};
use xtask::contenido::instantaneas::{self, Instantanea, TrabajoGuardado};
use xtask::contenido::json::{self, ArchivoJson, Perfil};
use xtask::contenido::jugar::{self, Mesa};
use xtask::contenido::leer::{self, Contenido};
use xtask::contenido::{
    Problemas, autoria, compilar, correccion, cuaderno, escena, laminas, plan, taller, textos,
    validar, verificar,
};

const DISTRITO: &str = "contenido/distritos/03-calle-de-prueba/distrito.toml";
const RETOS: &str = "contenido/distritos/03-calle-de-prueba/retos";
const CAJA: &str = "contenido/distritos/03-calle-de-prueba/caja-distrito";
const PLAN: &str = "contenido/distritos/03-calle-de-prueba/plan.md";
const LLEGADA: &str = "contenido/distritos/03-calle-de-prueba/escenas/llegada.md";
const GLOSARIO: &str = "contenido/glosario.toml";
const GUION: &str = "contenido/distritos/03-calle-de-prueba/guiones/G03-mover.toml";
const MINIJUEGO: &str = "contenido/distritos/03-calle-de-prueba/minijuegos/M1-prueba.toml";

const PLANTILLA: &str = "contenido/distritos/03-calle-de-prueba/plantillas/PL03.1-prueba.toml";
const ERRORES: &str = "contenido/errores-rustc.toml";

/// El programa de la caja del distrito; sus pasos lo piden por trozos.
const PROGRAMA: &str = r#"fn abrir(vueltas: u32) -> u32 {
    vueltas * 2
}

fn main() {
    let total = abrir(4);
    println!("{total}");
}
"#;

/// Los archivos de un contenido, por su ruta desde la raíz de un repositorio de mentira.
struct Mini(BTreeMap<String, String>);

impl Mini {
    fn completo() -> Mini {
        let mut mini = Mini(BTreeMap::new());
        mini.pon("examples/etapa03_prueba.rs", "fn main() {}\n");
        mini.pon("contenido/conceptos.toml", CONCEPTOS);
        mini.pon("contenido/malentendidos.toml", MALENTENDIDOS);
        mini.pon("contenido/libro.toml", LIBRO);
        mini.pon(DISTRITO, &distrito());
        mini.pon(PLAN, PLAN_DEL_JEFE);
        for n in 1..=24 {
            // La primera variante de cada ranura es de un tipo y la segunda, de otro.
            let texto = if n % 2 == 1 {
                de_predecir(n)
            } else {
                de_compila(n)
            };
            mini.pon(&reto(&format!("R03.{n}")), &texto);
        }
        for (id, texto) in [("R03.31", ORDENAR), ("R03.32", HUECO), ("R03.33", PREDECIR)] {
            mini.pon(&reto(id), &con_programa(id, texto));
        }
        mini.pon(&reto("R03.41"), &SENALAR.replace("PORQUE", PORQUE));
        mini.pon(GUION, GUION_MOVER);
        mini.pon(&format!("{CAJA}/J03-prueba.toml"), ESCRIBIR);
        mini.pon(
            &format!("{CAJA}/J03m-prueba.toml"),
            &con_programa("J03m", MONTAJE),
        );
        mini
    }

    fn pon(&mut self, ruta: &str, texto: &str) {
        self.0.insert(ruta.into(), texto.into());
    }

    /// Cambia un trozo de un archivo. Falla si no está: así ninguna prueba deja de probar sin avisar.
    fn cambia(mut self, ruta: &str, de: &str, a: &str) -> Mini {
        let texto = self
            .0
            .get_mut(ruta)
            .unwrap_or_else(|| panic!("no hay {ruta}"));
        assert!(texto.contains(de), "«{de}» no está en {ruta}");
        *texto = texto.replacen(de, a, 1);
        self
    }

    fn sin(mut self, ruta: &str) -> Mini {
        self.0
            .remove(ruta)
            .unwrap_or_else(|| panic!("no hay {ruta}"));
        self
    }

    fn con(mut self, ruta: &str, texto: &str) -> Mini {
        self.pon(ruta, texto);
        self
    }

    /// Lo escribe en una carpeta temporal, lo lee y lo valida.
    fn validado(&self) -> Validado {
        let carpeta = tempfile::tempdir().unwrap();
        for (ruta, texto) in &self.0 {
            let ruta = carpeta.path().join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, texto).unwrap();
        }
        let repo = carpeta.path();
        let mut problemas = Problemas::default();
        let contenido = leer::leer(&repo.join("contenido"), repo, &mut problemas);
        validar::validar(&contenido, repo, &[], &mut problemas);
        Validado {
            carpeta,
            contenido,
            problemas,
        }
    }

    /// Falla si no hay un problema que contenga los dos trozos, y enseña los que hay.
    fn dice(self, donde: &str, mensaje: &str) {
        let lista = self.validado().mensajes();
        assert!(
            lista
                .iter()
                .any(|m| m.contains(donde) && m.contains(mensaje)),
            "falta «{donde}» … «{mensaje}» en {lista:#?}"
        );
    }
}

struct Validado {
    /// Se borra al soltarla.
    carpeta: TempDir,
    contenido: Contenido,
    problemas: Problemas,
}

impl Validado {
    fn mensajes(&self) -> Vec<String> {
        self.problemas.lista.iter().map(|p| p.to_string()).collect()
    }

    fn json(&self, perfil: Perfil) -> Vec<ArchivoJson> {
        assert_eq!(self.problemas.errores(), 0, "{:#?}", self.mensajes());
        let mut problemas = Problemas::default();
        let instantaneas = self.carpeta.path().join("contenido/instantaneas");
        let archivos =
            json::generar(&self.contenido, &instantaneas, perfil, &mut problemas).unwrap();
        assert_eq!(problemas.errores(), 0, "{:#?}", problemas.lista);
        archivos
    }
}

/// El `rustc` del taller. En la CI tiene que estar; en un equipo sin él, la prueba se salta y lo dice.
fn con_rustc() -> Option<Entorno> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    match verificar::preparar(repo) {
        Ok(entorno) => Some(entorno),
        Err(motivo) => {
            assert!(std::env::var_os("CI").is_none(), "{motivo}");
            eprintln!("Sin rustc para verificar ({motivo}): se salta esta prueba");
            None
        }
    }
}

fn reto(id: &str) -> String {
    format!("{RETOS}/{id}-prueba.toml")
}

/// Los pasos y el montaje llevan el programa entero, con lo que cada uno le cambie.
fn con_programa(id: &str, texto: &str) -> String {
    let programa = match id {
        "R03.32" => PROGRAMA.replace("vueltas * 2", "@@cuenta@@"),
        _ => PROGRAMA.to_string(),
    };
    texto.replace("PROGRAMA", &programa)
}

// ---------------------------------------------------------------------------------------------
// Lo que está bien
// ---------------------------------------------------------------------------------------------

#[test]
fn un_distrito_terminado_pasa_entero() {
    let lista = Mini::completo().validado().mensajes();
    // Queda un aviso, y se espera.
    assert_eq!(lista.len(), 1, "{lista:#?}");
    assert!(lista[0].contains("sin guion canónico: C03.2"), "{lista:#?}");
}

#[test]
fn el_json_llega_entero_al_nucleo() {
    let archivos = Mini::completo().validado().json(Perfil::Publicacion);
    assert_eq!(archivos.len(), 2, "el índice y un distrito");
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();

    let distrito = catalogo.distrito(Parada::Numero(3)).unwrap();
    assert!(distrito.publicado);
    assert_eq!(distrito.pestillo.as_deref(), Some("El de prueba"));
    assert_eq!(distrito.archivos[0].ruta, archivos[1].ruta);
    // Tres cajas y la del distrito, con el nombre del montaje.
    let nombres: Vec<&str> = catalogo.cajas().iter().map(|c| c.nombre.as_str()).collect();
    assert_eq!(
        nombres,
        ["La primera", "La segunda", "La tercera", "La doble vuelta"]
    );

    // Los retos y los guiones solo están cuando se descarga el distrito.
    let id = RetoId("R03.32".into());
    assert!(catalogo.reto(&id).is_none());
    let caja = catalogo
        .caja(&CajaId("03-calle-de-prueba/segunda".into()))
        .cloned();
    let caja = caja.expect("la caja está en el índice");
    assert_eq!(catalogo.por_cargar(&caja), Some(archivos[1].ruta.as_str()));
    let laminas: Laminas = catalogo.cargar_json(&archivos[1].texto).unwrap();
    assert_eq!(laminas.guiones.len(), 1);
    assert_eq!(laminas.guiones[0].id, "G03-mover");
    assert_eq!(laminas.minijuegos.len(), 0);
    assert_eq!(catalogo.por_cargar(&caja), None);

    // Los marcadores ya son posiciones: el código no lleva ninguno.
    let compilado = catalogo.reto(&id).unwrap();
    let codigo = compilado.codigo.as_ref().unwrap();
    assert!(!codigo.texto.contains("@@"), "{}", codigo.texto);
    assert_eq!(codigo.marcas.len(), 1);
    assert!(matches!(compilado.cuerpo, Cuerpo::Hueco { .. }));
    // De los malentendidos viajan solo los que se citan, y nunca la descripción para quien hace retos.
    assert!(catalogo.malentendido("doblar-es-sumar").is_some());
    assert!(!archivos[1].texto.contains("Cree que"));
    assert!(!archivos[1].texto.contains("nadie-lo-cita"));
}

/// Las insignias y los cosméticos van en su archivo, y el índice dice cuál es.
#[test]
fn la_coleccion_las_rarezas_y_los_renombres_llegan_al_nucleo() {
    let logros = "#:schema esquema/logros.schema.json\n[[logro]]\nid = \"primer_clac\"\n\
                  nombre = \"Primer clac\"\ndescripcion = \"Abre tu primera caja.\"\n\
                  categoria = \"perseverancia\"\nmetal = \"hierro\"\n\
                  condiciones = [{ de = \"cajas_abiertas\", al_menos = 1 }]\n";
    let renombres = "#:schema esquema/renombres.schema.json\n[cajas]\n\
                     \"03-calle-de-prueba/vieja\" = \"03-calle-de-prueba/segunda\"\n";
    let insignia = "insignia = \"";
    let distrito = distrito();
    let insignia = distrito.lines().find(|l| l.starts_with(insignia)).unwrap();
    let archivos = Mini::completo()
        .cambia(DISTRITO, insignia, "insignia = \"primer_clac\"")
        .cambia(
            &reto("R03.41"),
            "id = \"R03.41\"",
            "id = \"R03.41\"\netiquetas = [\"rareza\"]",
        )
        .con("contenido/logros.toml", logros)
        .con("contenido/renombres.toml", renombres)
        .validado()
        .json(Perfil::Publicacion);
    assert_eq!(archivos.len(), 3);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    let indice = catalogo.indice();
    assert_eq!(indice.coleccion.as_ref(), Some(&archivos[1].ruta));
    assert_eq!(indice.rarezas, [RetoId("R03.41".into())]);
    assert_eq!(indice.renombres.cajas.len(), 1);
    catalogo.cargar_coleccion(&archivos[1].texto).unwrap();
    assert_eq!(catalogo.coleccion().logros[0].nombre, "Primer clac");

    // Con logros.toml, la insignia de cada distrito tiene que estar en él.
    Mini::completo()
        .con("contenido/logros.toml", logros)
        .dice("insignia", "no está en logros.toml");
}

/// Lo que se corregirá en el juego se corrige antes aquí: ficha a ficha, `vueltas*2` es `vueltas * 2`,
/// y ponerla entre las incorrectas daría por buena una respuesta que el reto explica como mala.
#[test]
fn una_incorrecta_igual_que_una_aceptada_se_caza_al_generar() {
    let validado = Mini::completo()
        .cambia(&reto("R03.32"), "\"vueltas + 2\"", "\"vueltas*2\"")
        .validado();
    assert_eq!(
        validado.problemas.errores(),
        0,
        "{:#?}",
        validado.mensajes()
    );
    // Lo que dijo rustc, lo justo para que el reto cuente como verificado.
    let instantaneas = validado.carpeta.path().join("contenido/instantaneas");
    let guardar = |reto: &str, trabajos: &[(&str, &str)]| {
        let trabajos: Vec<_> = trabajos
            .iter()
            .map(|(nombre, salida)| {
                serde_json::json!({
                    "nombre": nombre, "compila": true, "salida": salida,
                    "fin": { "tipo": "termina" }, "ejecuciones_nativas_iguales": 3
                })
            })
            .collect();
        let datos = serde_json::json!({ "reto": reto, "rustc": "rustc", "trabajos": trabajos });
        let carpeta = instantaneas.join("03-calle-de-prueba");
        fs::create_dir_all(&carpeta).unwrap();
        let texto = format!("---\nsource: prueba\n---\n{datos:#}\n");
        fs::write(carpeta.join(format!("{reto}.snap")), texto).unwrap();
    };
    guardar(
        "R03.32",
        &[
            ("original", "8"),
            ("aceptada cuenta=2 * vueltas", "8"),
            ("incorrecta cuenta=vueltas*2", "6"),
        ],
    );
    let mut problemas = Problemas::default();
    json::generar(
        &validado.contenido,
        &instantaneas,
        Perfil::Publicacion,
        &mut problemas,
    )
    .unwrap();
    let errores: Vec<String> = problemas
        .lista
        .iter()
        .map(|p| p.to_string())
        .filter(|m| m.starts_with("error"))
        .collect();
    assert_eq!(errores.len(), 1, "{:#?}", problemas.lista);
    assert!(
        errores[0].contains("«vueltas*2»") && errores[0].contains("igual que una aceptada"),
        "{errores:#?}"
    );
}

/// Un reto de cada tipo que cambia el programa o lo sigue, escrito en su TOML. Se compila, se corrige con
/// el núcleo y cada respuesta conocida sale como dice el reto.
#[test]
fn arreglar_completar_trazar_y_escribir_llegan_listos_para_corregir() {
    let retos = [
        ("R03.51", "arreglar", ARREGLAR),
        ("R03.52", "encontrar_bug", ENCONTRAR_BUG),
        ("R03.53", "completar_match", COMPLETAR_MATCH),
        ("R03.54", "traza", TRAZA),
        ("R03.55", "escribir", ESCRIBIR_CON_RED),
    ];
    let mut mini = Mini::completo().con(&GUION.replace("mover", "clonar"), GUION_CLONAR);
    for (id, tipo, texto) in retos {
        let cabecera = cabecera(id, tipo, "N3", "¿Qué falta aquí?");
        let texto = format!("{cabecera}{texto}");
        mini.pon(&reto(id), &texto.replace(", lineas = [3]", ""));
    }
    let validado = mini.validado();
    assert_eq!(
        validado.problemas.errores(),
        0,
        "{:#?}",
        validado.mensajes()
    );
    let mut problemas = Problemas::default();
    let nada = validado.carpeta.path().join("sin-instantaneas");
    let compilado = |id: &str| {
        let leido = validado.contenido.buscar(id).unwrap();
        compilar::compilar(&validado.contenido, leido, &nada, &mut Problemas::default())
            .unwrap()
            .reto
    };
    for (id, ..) in retos {
        correccion::comprobar(&compilado(id), id, &mut problemas);
    }
    assert!(problemas.lista.is_empty(), "{:#?}", problemas.lista);

    let veredicto = |id: &str, respuesta: Respuesta| {
        let explicacion = evaluar(&compilado(id), Baraja::default(), &respuesta).unwrap();
        explicacion.veredicto
    };
    let textos =
        |lista: &[&str]| -> Vec<String> { lista.iter().map(ToString::to_string).collect() };
    let zonas = |valores: &[&str]| Respuesta::Zonas {
        valores: textos(valores),
    };
    // El recomendado va el primero aunque se escriba el segundo.
    assert_eq!(
        veredicto("R03.51", zonas(&["&str", "&botin"])),
        Veredicto::Abierta
    );
    assert_eq!(
        veredicto("R03.51", zonas(&["String", "botin.clone()"])),
        Veredicto::AbiertaConNota
    );
    // La canónica es la primera de cada brazo, aunque no sea la primera de la paleta.
    let brazos = &soluciones(&compilado("R03.53"), Baraja::default()).unwrap()[0];
    let patrones = textos(&["1", "_"]);
    assert_eq!(brazos.respuesta, Respuesta::Brazos { patrones });
    // La tabla no la ha escrito nadie: sale del guion.
    let tabla = &soluciones(&compilado("R03.54"), Baraja::default()).unwrap()[0];
    let valores = [["dueño", "—"], ["dueño", "dueño"], ["liberado", "liberado"]];
    let valores = valores.map(|fila| textos(&fila)).to_vec();
    assert_eq!(tabla.respuesta, Respuesta::Casillas { valores });

    // Los estados que ofrece el núcleo son las palabras con las que la lámina rellena su tabla.
    let VistaCuerpo::Traza { estados, .. } =
        VistaReto::de(&compilado("R03.54"), Baraja::default()).cuerpo
    else {
        panic!("la vista de una traza es una tabla");
    };
    use memoria::traza::{DUENO, LIBERADO, MOVIDO, NADA, OBRA, VISITA};
    assert_eq!(estados, [NADA, DUENO, MOVIDO, VISITA, OBRA, LIBERADO]);

    // Y lo que no puede ser se dice al validar.
    let traza = reto("R03.54");
    let con = |id: &str, tipo: &str, texto: &str| {
        let cabecera = cabecera(id, tipo, "N3", "¿Qué falta aquí?");
        let texto = format!("{cabecera}{texto}").replace(", lineas = [3]", "");
        Mini::completo()
            .con(&GUION.replace("mover", "clonar"), GUION_CLONAR)
            .con(&reto(id), &texto)
    };
    for (de, a, mensaje) in [
        (
            "guion = \"G03-clonar\"",
            "",
            "se calcula a partir de su guion",
        ),
        ("[2, 3, 5]", "[3, 2]", "no pasa por la línea 2"),
        ("\"copia\"]", "\"maleta\"]", "`maleta` no aparece"),
        ("\"copia\"]", "\"botin\"]", "sin repetir ninguna variable"),
    ] {
        con("R03.54", "traza", TRAZA)
            .cambia(&traza, de, a)
            .dice(&traza, mensaje);
    }
    let con_red = reto("R03.55");
    for (de, a, mensaje) in [
        (
            "forma = \"programa\"",
            "forma = \"funciones\"",
            "un programa entero",
        ),
        (
            "nombres = [\"total\"]",
            "nombres = [\"cuenta\"]",
            "no usa `cuenta`",
        ),
        (
            "    let total = 8;\n",
            &"    let total = 8;\n".repeat(8),
            "hay que teclear 9 líneas",
        ),
        ("fn main", "fn otra", "con su `fn main() { ... }`"),
    ] {
        con("R03.55", "escribir", ESCRIBIR_CON_RED)
            .cambia(&con_red, de, a)
            .dice(&con_red, mensaje);
    }
}

/// Lo del taller va en su propio archivo: las pruebas ocultas y las soluciones no salen en la web.
#[test]
fn lo_del_taller_va_aparte() {
    let mut mini = Mini::completo();
    for (id, tipo, texto) in [
        ("R03.56", "escribir", ESCRIBIR_PROGRAMA),
        ("R03.57", "encargo", ENCARGO),
        ("R03.58", "escribir", ESCRIBIR_CON_RED),
    ] {
        let cabecera = cabecera(id, tipo, "N3", "Escríbelo así:").replace(", lineas = [3]", "");
        mini.pon(&reto(id), &format!("{cabecera}{texto}"));
    }
    let validado = mini.validado();
    let archivos = validado.json(Perfil::Desarrollo);
    let web: String = archivos.iter().map(|a| a.texto.as_str()).collect();
    assert!(web.contains("Cuatro vueltas son ocho"));
    for secreto in [
        "Muchas vueltas",
        "se queda corta",
        "cuenta una de más",
        "lines()",
    ] {
        assert!(!web.contains(secreto), "«{secreto}» ha llegado a la web");
    }

    let reunido = taller::reunir(&validado.contenido, Perfil::Desarrollo);
    // El de «con red» lo juzga el núcleo: aquí no está.
    let ids: Vec<&str> = reunido.retos.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["R03.56", "J03"]);

    let doble = reunido.reto("J03").unwrap();
    assert_eq!(doble.forma, Forma::Funciones);
    assert_eq!((doble.pruebas.len(), doble.chapuzas.len()), (4, 1));

    let programa = reunido.reto("R03.56").unwrap();
    assert_eq!(programa.archivos[1].ruta, "src/botin.rs");
    assert!(programa.archivos[1].plantilla.contains("todo!()"));
    assert!(programa.archivos[1].solucion.contains("lines()"));
    assert!(programa.archivos_libres);
    let vista = |n: usize| match &programa.pruebas[n].que {
        QuePrueba::Programa(prueba) => prueba.clone(),
        QuePrueba::Codigo(_) => panic!("es un programa"),
    };
    // Lo del reto vale para todas; lo de una prueba se suma, y en lo que coincide manda ella.
    assert_eq!(vista(0).capacidades.archivos["botin.txt"], "oro\nplata\n");
    assert_eq!(vista(1).capacidades.archivos["botin.txt"], "oro\n");
    assert_eq!(vista(1).capacidades.entorno.len(), 2);
    assert_eq!(vista(3).codigo_de_salida, 2);

    let encargo = reunido.encargo("R03.57").unwrap();
    assert_eq!(encargo.etapa, "etapa03_prueba");
    assert_eq!(encargo.validacion, Validacion::SalidaContiene);
    assert_eq!(encargo.entrada.as_deref(), Some("50\n"));

    // El archivo que se escribe es el que lee el programa.
    let repo = validado.carpeta.path();
    taller::escribir(&reunido, repo).unwrap();
    let escrito = fs::read_to_string(repo.join(taller::DESTINO)).unwrap();
    assert_eq!(ContenidoTaller::leer(&escrito).unwrap(), reunido);

    // Lo que está en borrador no viaja en la versión publicada.
    let borrador = Mini::completo()
        .cambia(DISTRITO, "publicado = true", "publicado = false")
        .validado();
    let publicado = taller::reunir(&borrador.contenido, Perfil::Publicacion);
    assert!(publicado.retos.is_empty());
}

/// Un reto con huecos da varios parecidos, y desde ahí cada uno es un reto normal.
#[test]
fn de_una_plantilla_salen_sus_variantes() {
    let con_plantilla = || {
        Mini::completo().con(PLANTILLA, PREDECIR_PLANTILLA).cambia(
            DISTRITO,
            "\"R03.12\"]",
            "\"R03.12\", \"PL03.1\"]",
        )
    };
    let mut validado = con_plantilla().validado();
    assert_eq!(
        validado.problemas.errores(),
        0,
        "{:#?}",
        validado.mensajes()
    );
    let ids: Vec<&str> = validado
        .contenido
        .retos()
        .filter(|r| r.variante.is_some())
        .map(|r| r.fuente.id.as_str())
        .collect();
    assert_eq!(ids, ["PL03.1~1", "PL03.1~2", "PL03.1~3"]);
    let segunda = &validado.contenido.buscar("PL03.1~2").unwrap().fuente;
    assert_eq!(segunda.explicacion, "«ganzúa» ocupa 7 bytes.");
    assert!(segunda.codigo.as_ref().unwrap().contains("\"ganzúa\""));
    // La rueda que cita la plantilla puede salir con cualquiera de ellas.
    let ranura = &validado.contenido.distritos[0].fuente.cajas[1].ranuras[1];
    assert_eq!(ranura.variantes.len(), 5);

    // Sin la instantánea no se sabe qué imprimen, y no se puede publicar.
    let generar = |validado: &Validado| {
        let mut problemas = Problemas::default();
        let instantaneas = validado.carpeta.path().join("contenido/instantaneas");
        json::generar(
            &validado.contenido,
            &instantaneas,
            Perfil::Publicacion,
            &mut problemas,
        )
        .map(|archivos| (archivos, problemas))
    };
    let (_, problemas) = generar(&validado).unwrap();
    assert_eq!(problemas.errores(), 3, "{:#?}", problemas.lista);

    // Con lo que dijo rustc, sí. La de otra versión de la plantilla no vale.
    let Some(entorno) = con_rustc() else {
        return;
    };
    let carpeta = validado.carpeta.path().join("contenido/instantaneas");
    let guardar = |validado: &Validado, carpeta: &Path| {
        for reto in validado.contenido.retos().filter(|r| r.variante.is_some()) {
            let trabajos = verificar::trabajos(reto, &mut Problemas::default());
            let original = &trabajos[0];
            let hecho = ejecucion::compilar_y_ejecutar(
                &entorno,
                &original.programa,
                "",
                &[],
                ejecucion::Encargo {
                    ejecutar: true,
                    nativo: false,
                },
            );
            let datos = instantaneas::construir(reto, "rustc", &[(original, &hecho)]);
            let texto = serde_json::to_string(&datos).unwrap();
            let suya = carpeta.join(&reto.distrito);
            fs::create_dir_all(&suya).unwrap();
            fs::write(
                suya.join(format!("{}.snap", reto.fuente.id)),
                format!("---\nsource: prueba\n---\n{texto}\n"),
            )
            .unwrap();
        }
    };
    guardar(&validado, &carpeta);
    let (archivos, problemas) = generar(&validado).unwrap();
    assert_eq!(problemas.errores(), 0, "{:#?}", problemas.lista);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    catalogo.cargar_json::<Laminas>(&archivos[1].texto).unwrap();
    let compilado = catalogo.reto(&RetoId("PL03.1~2".into())).unwrap();
    assert_eq!(
        compilado.dictamen,
        Some(Dictamen::Compila {
            salida: "7\n".into()
        })
    );
    // Cambia una palabra, y lo guardado de esa variante deja de valer.
    let suya = validado.contenido.distritos[0]
        .retos
        .iter_mut()
        .find(|r| r.fuente.id == "PL03.1~3")
        .unwrap();
    let codigo = suya.fuente.codigo.as_mut().unwrap();
    *codigo = codigo.replace("candado", "candil");
    let (_, problemas) = generar(&validado).unwrap();
    assert_eq!(problemas.errores(), 1, "{:#?}", problemas.lista);
}

#[test]
fn una_plantilla_mal_escrita() {
    let mal = |de: &str, a: &str, mensaje: &str| {
        Mini::completo()
            .con(PLANTILLA, PREDECIR_PLANTILLA)
            .cambia(PLANTILLA, de, a)
            .dice(PLANTILLA, mensaje);
    };
    mal(", \"candado\"]", "]", "tienen que medir lo mismo");
    mal(
        "bytes = [",
        "sobra = [\"1\", \"2\", \"3\"]\nbytes = [",
        "«sobra» no se usa",
    );
    mal(
        "«{{palabra}}» ocupa",
        "«{{palabro}}» ocupa",
        "falta «palabro»",
    );
    mal(
        "[parametros]",
        "combinar = true\n\n[parametros]\notras = [\"a\", \"b\", \"c\"]",
        "salen 27 variantes",
    );
    mal(
        "salida_de = \"ejecucion\"\n",
        "",
        "si compila, se declara lo que imprime",
    );
    mal(
        "resultado = \"compila\"",
        "resultado = \"compila\"\nsalida = \"4\"",
        "la dice rustc",
    );
    mal(
        "id = \"PL03.1\"",
        "id = \"R03.90\"",
        "o PL05.1 en las plantillas",
    );
    mal(
        "[\"año\", \"ganzúa\", \"candado\"]\nbytes = [\"4\"",
        "[\"candado\", \"ganzúa\", \"candado\"]\nbytes = [\"7\"",
        "las variantes 1 y 3 son iguales",
    );
    mal(
        "modo = \"escribir\"",
        "modo = \"elegir\"",
        "una plantilla es de tipo",
    );
    // Y al revés: un reto normal no lleva parámetros.
    let r33 = reto("R03.33");
    Mini::completo()
        .cambia(
            &r33,
            "[predecir_salida]",
            "[parametros]\na = [\"1\", \"2\"]\n\n[predecir_salida]",
        )
        .dice(&r33, "son solo de las plantillas");
}

/// Lo que dijo `rustc` de R03.41, como lo guarda `--verificar`.
fn con_instantanea(mini: Mini) -> Mini {
    let parte = |clase, linea, original: &str| ParteFicha {
        linea,
        ..ParteFicha::nueva(clase, original)
    };
    let diagnostico = Diag {
        nivel: "error".into(),
        codigo: Some("E0382".into()),
        mensaje: "borrow of moved value: `botin`".into(),
        archivo: None,
        linea: Some(5),
        columna: Some(16),
        texto: "error[E0382]: borrow of moved value: `botin`\n5 |     println!(\"{botin}\");\n  |                ^^^^^ value borrowed here after move\n3 |     let maleta = botin;\n  |                  ----- value moved here\n  = help: consider cloning".into(),
        partes: vec![
            parte(ClaseParte::Principal, Some(5), "value borrowed here after move"),
            parte(ClaseParte::Etiqueta, Some(3), "value moved here"),
            parte(ClaseParte::Ayuda, None, "consider cloning"),
        ],
        relacionadas: Vec::new(),
    };
    let datos = Instantanea {
        reto: "R03.41".into(),
        rustc: "rustc 1.100.0".into(),
        programa: None,
        trabajos: vec![TrabajoGuardado {
            nombre: "original".into(),
            compila: false,
            diagnosticos: vec![diagnostico],
            salida: None,
            fin: None,
            ejecuciones_nativas_iguales: None,
        }],
    };
    let texto = serde_json::to_string_pretty(&datos).unwrap();
    mini.con(
        "contenido/instantaneas/03-calle-de-prueba/R03.41.snap",
        &format!("---\nsource: prueba\n---\n{texto}\n"),
    )
}

/// `rustc` habla en inglés: el Escribano lo traduce, y nada llega sin traducir a lo publicado.
#[test]
fn el_escribano_traduce_lo_que_dijo_rustc() {
    let con_fichas = || con_instantanea(Mini::completo().con(ERRORES, ERRORES_RUSTC));
    let anotado = con_fichas().cambia(
        &reto("R03.41"),
        "[senalar]",
        "[escribano]\nanotaciones = [{ linea = 3, texto = \"Aquí `botin` da su llave.\" }]\n\n[senalar]",
    );
    let archivos = anotado.validado().json(Perfil::Publicacion);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    catalogo.cargar_json::<Laminas>(&archivos[1].texto).unwrap();
    let compilado = catalogo.reto(&RetoId("R03.41".into())).unwrap();
    let Some(Dictamen::NoCompila { errores }) = &compilado.dictamen else {
        panic!("{:?}", compilado.dictamen);
    };
    let error = &errores[0];
    let traducciones: Vec<&str> = error
        .partes
        .iter()
        .map(|p| p.traduccion.as_deref().unwrap())
        .collect();
    assert_eq!(
        traducciones,
        [
            "Se presta `botin`, pero su llave ya se entregó.",
            "Se usa aquí.",
            // La nota del reto manda sobre la de siempre.
            "Aquí `botin` da su llave.",
            "Haz una copia.",
        ]
    );
    for parte in &error.partes {
        let en = parte.en.unwrap() as usize;
        assert!(error.texto[en..].starts_with(&parte.original), "{parte:?}");
    }
    assert_eq!(error.partes[3].valoracion, Some(Valoracion::AVeces));
    let ficha = catalogo.ficha_de_error("E0382").unwrap();
    assert_eq!(ficha.arreglos.len(), 1);
    // La ficha que nadie necesita no viaja, pero el taller las lleva todas.
    assert!(catalogo.ficha_de_error("E0384").is_none());
    let del_taller = taller::reunir(&con_fichas().validado().contenido, Perfil::Publicacion);
    assert_eq!(del_taller.escribano.articulos.len(), 2);

    // Lo que falta por traducir: un error en lo publicado y un aviso en un borrador.
    let falta = |mini: Mini| {
        let validado = mini.validado();
        assert_eq!(
            validado.problemas.errores(),
            0,
            "{:#?}",
            validado.mensajes()
        );
        let mut problemas = Problemas::default();
        let instantaneas = validado.carpeta.path().join("contenido/instantaneas");
        json::generar(
            &validado.contenido,
            &instantaneas,
            Perfil::Desarrollo,
            &mut problemas,
        )
        .unwrap();
        let suyos = problemas.lista.iter().map(|p| p.to_string());
        let suyos: Vec<String> = suyos.filter(|m| m.contains("Escribano")).collect();
        (problemas.errores(), suyos)
    };
    let sin_etiqueta = || con_fichas().cambia(ERRORES, "value moved here", "otra cosa");
    let (errores, lista) = falta(sin_etiqueta());
    assert_eq!((errores, lista.len()), (1, 1), "{lista:#?}");
    assert!(
        lista[0].contains("la etiqueta «value moved here» (E0382)"),
        "{lista:#?}"
    );
    let borrador = sin_etiqueta().cambia(
        &reto("R03.41"),
        "estado = \"publicado\"",
        "estado = \"borrador\"",
    );
    let (errores, lista) = falta(borrador);
    assert_eq!((errores, lista.len()), (0, 1), "{lista:#?}");
    // Una nota en una línea que rustc no marca no se vería nunca.
    let (errores, lista) = falta(con_fichas().cambia(
        &reto("R03.41"),
        "[senalar]",
        "[escribano]\nanotaciones = [{ linea = 2, texto = \"Nada.\" }]\n\n[senalar]",
    ));
    assert_eq!(errores, 1, "{lista:#?}");
}

/// El catálogo de los errores, mal escrito.
#[test]
fn las_fichas_del_escribano_mal_escritas() {
    for (de, a, donde, mensaje) in [
        ("`{v}`, pero", "`{x}`, pero", "E0382", "ningún `(?P<x>...)`"),
        ("(?P<v>[^`]+)", "(?P<v>[^`]+", "E0382", "no vale"),
        (
            "Artículo E0382",
            "Artículo E0381",
            "E0382",
            "nombrar el código",
        ),
        (
            "codigo = \"E0384\"",
            "codigo = \"E0382\"",
            "E0382",
            "repetido",
        ),
        (
            "codigo = \"E0384\"",
            "codigo = \"Raro 1\"",
            "Raro 1",
            "formato de `codigo`",
        ),
        (
            "libro = \"3.3\"",
            "libro = \"33.3\"",
            "E0382",
            "no está en libro.toml",
        ),
        (
            "libro = \"3.3\"",
            "libro = \"3.3\"\nguion = \"G99-nada\"",
            "E0382",
            "no existe",
        ),
    ] {
        Mini::completo()
            .con(ERRORES, ERRORES_RUSTC)
            .cambia(ERRORES, de, a)
            .dice(donde, mensaje);
    }
}

/// Lo de escribir código se comprueba con `rustc` y con el mismo código que lo juzga en el escritorio.
#[test]
fn lo_del_taller_se_prueba_de_verdad() {
    let Some(entorno) = con_rustc() else {
        return;
    };
    let (programa, bits, encargo, con_red) = (
        reto("R03.56"),
        reto("R03.55"),
        reto("R03.57"),
        reto("R03.58"),
    );
    let j03 = format!("{CAJA}/J03-prueba.toml");
    let bueno = || {
        let mut mini = Mini::completo();
        mini.pon("examples/etapa03_alarma.rs", "fn main() {}\n");
        mini.pon(ERRORES, &format!("{ERRORES_RUSTC}{VARIABLE_SIN_USAR}"));
        for (ruta, id, tipo, texto) in [
            (&programa, "R03.56", "escribir", ESCRIBIR_PROGRAMA),
            (&bits, "R03.55", "escribir", ESCRIBIR_BITS),
            (&encargo, "R03.57", "encargo", ENCARGO),
            (&con_red, "R03.58", "escribir", ESCRIBIR_CON_RED),
        ] {
            let cabecera = cabecera(id, tipo, "N3", "Escríbelo así:").replace(", lineas = [3]", "");
            mini.pon(ruta, &format!("{cabecera}{texto}"));
        }
        // De las etapas de mentira, el taller no tiene ninguna.
        mini.cambia(&encargo, "etapa03_prueba", "etapa03_alarma")
    };
    let revisar = |mini: Mini| {
        let mut validado = mini.validado();
        assert_eq!(
            validado.problemas.errores(),
            0,
            "{:#?}",
            validado.mensajes()
        );
        validado.contenido.distritos[0].retos.retain(|r| {
            ["J03", "R03.55", "R03.56", "R03.57", "R03.58"].contains(&r.fuente.id.as_str())
        });
        let resumen = verificar::verificar(
            &validado.contenido,
            &entorno,
            &verificar::Opciones {
                hilos: 4,
                repo: validado.carpeta.path().to_path_buf(),
                instantaneas: None,
            },
        );
        let del_taller = resumen.del_taller;
        assert_eq!((del_taller.retos, del_taller.encargos), (3, 1));
        assert_eq!(del_taller.impostores, 3);
        let mensajes: Vec<String> = resumen
            .problemas
            .lista
            .iter()
            .map(|p| p.to_string())
            .collect();
        mensajes
    };
    assert_eq!(revisar(bueno()), Vec::<String>::new());

    let malo = bueno()
        // La plantilla ya funciona, y al impostor no lo caza ninguna prueba oculta.
        .cambia(&j03, "    todo!()", "    2 * vueltas")
        .cambia(
            &j03,
            "vueltas + 2 }",
            "if vueltas == 4 { 0 } else { vueltas * 2 } }",
        )
        // La solución no hace lo que dice la prueba.
        .cambia(&programa, "salida = \"1\"", "salida = \"9\"")
        // `usize` no mide lo mismo en el taller que en la terminal.
        .cambia(&bits, "{}\", 40 + 2", "{}\", usize::BITS + 10")
        // La etapa ya lo escribe sin tocar nada.
        .cambia(&encargo, "¡Aviso!", "Gira el dial")
        // Uno de los programas que se dan por buenos escribe otra cosa.
        .cambia(&con_red, "4 + 4", "4 + 5")
        // Al empezar sale un aviso, y el Escribano no sabe contarlo.
        .con(ERRORES, ERRORES_RUSTC);
    let lista = revisar(malo);
    for (donde, mensaje) in [
        ("[escribir].plantilla", "ya pasa todas las pruebas"),
        (
            "[escribir].plantilla",
            "ponle ficha a `unused_variables` en errores-rustc.toml",
        ),
        ("«se queda corta", "solo lo caza una prueba que se ve"),
        ("«Cuenta otro botín»", "se esperaba `9`"),
        (
            "«Cuarenta y dos»",
            "no imprime lo mismo en el taller que en la terminal",
        ),
        ("[encargo]", "ya está hecho en la etapa original"),
        ("[escribir].aceptados[1]", ""),
    ] {
        assert!(
            lista
                .iter()
                .any(|m| m.contains(donde) && m.contains(mensaje)),
            "falta «{donde}» … «{mensaje}» en {lista:#?}"
        );
    }
    assert_eq!(lista.len(), 7, "{lista:#?}");
}

/// Lo que el taller no podría juzgar se dice al validar, sin compilar nada.
#[test]
fn un_reto_del_taller_mal_escrito() {
    let j03 = format!("{CAJA}/J03-prueba.toml");
    for (de, a, mensaje) in [
        ("visible = false", "visible = true", "hay 1 ocultas"),
        (
            "nombre = \"Una vuelta son dos\"",
            "nombre = \"Muchas vueltas\"",
            "el mismo nombre",
        ),
        (
            "codigo = \"comparar(abrir(4), 8);\"",
            "",
            "falta su `codigo`",
        ),
        ("comparar(abrir(4), 8);", "abrir(4);", "no comprueba nada"),
        (
            "codigo = \"comparar(abrir(4), 8);\"",
            "codigo = \"comparar(abrir(4), 8);\"\nsalida = \"8\"",
            "son de forma",
        ),
        (
            "firmas = [\"fn abrir(vueltas: u32) -> u32\"]",
            "",
            "Lo que esperan las pruebas",
        ),
        (
            "-> u32\"]",
            "-> u64\"]",
            "pide `fn abrir(vueltas: u32) -> u64`",
        ),
        ("    todo!()", "    vueltas * 2", "es igual que la solución"),
        (
            "    todo!()",
            "    unsafe { todo!() }",
            "el taller no la admite",
        ),
        (
            "fn abrir(vueltas: u32) -> u32 { vueltas + 2 }",
            "fn otra() {}",
            "no cambia ninguna",
        ),
        (
            "montaje = \"J03m\"",
            "tiempo_por_prueba_ms = 60000",
            "como mucho 5000 ms",
        ),
        (
            "montaje = \"J03m\"",
            "nombres = [\"total\"]",
            "son solo de «con red»",
        ),
        (
            "montaje = \"J03m\"",
            "sin_palabras = [\"for\"]",
            "tiene que decir que no puede salir `for`",
        ),
        (
            "montaje = \"J03m\"",
            "sin_palabras = [\"vueltas\"]",
            "usa `vueltas`, que está en `sin_palabras`",
        ),
        (
            "montaje = \"J03m\"",
            "[escribir.capacidades]\nentorno = { A = \"b\" }",
            "solo un programa",
        ),
    ] {
        Mini::completo().cambia(&j03, de, a).dice(&j03, mensaje);
    }

    let con = |tipo: &str, texto: &str, de: &str, a: &str, mensaje: &str| {
        let ruta = reto("R03.56");
        let cabecera = cabecera("R03.56", tipo, "N3", "Escríbelo así:");
        let texto = format!("{cabecera}{texto}").replace(", lineas = [3]", "");
        Mini::completo()
            .con(&ruta, &texto)
            .cambia(&ruta, de, a)
            .dice(&ruta, mensaje);
    };
    for (de, a, mensaje) in [
        (
            "salida = \"2\"",
            "codigo = \"comparar(1, 1);\"",
            "sin `codigo`",
        ),
        ("salida = \"2\"", "", "falta su `salida`"),
        (
            "fn main() {\n    if",
            "fn otra() {\n    if",
            "falta su `fn main() { ... }`",
        ),
        (
            "forma = \"programa\"",
            "forma = \"pruebas\"",
            "las escribe quien juega",
        ),
    ] {
        con("escribir", ESCRIBIR_PROGRAMA, de, a, mensaje);
    }
    for (de, a, mensaje) in [
        (
            "texto = \"¡Aviso!\"",
            "",
            "falta: lo pide validacion = \"salida_contiene\"",
        ),
        (
            "texto = \"¡Aviso!\"",
            "errores_minimos = [\"E0384\"]",
            "sobra: es de validacion = \"sabotaje\"",
        ),
        (
            "validacion = \"salida_contiene\"",
            "validacion = \"sabotaje\"",
            "[encargo].errores_minimos: falta",
        ),
        (
            "entrada = ",
            "pruebas_nuevas = 2\nentrada = ",
            "sobra: es de validacion = \"pruebas\"",
        ),
    ] {
        con("encargo", ENCARGO, de, a, mensaje);
    }
}

/// La versión publicada no trae nada que esté a medias (7.8.1); la de desarrollo, sí.
#[test]
fn lo_que_esta_a_medias_no_se_publica() {
    let a_medias = Mini::completo()
        .cambia(DISTRITO, "publicado = true", "publicado = false")
        .validado();
    let archivos = a_medias.json(Perfil::Publicacion);
    assert_eq!(archivos.len(), 1, "solo el índice");
    let indice: Indice = ::json::leer(&archivos[0].texto).unwrap();
    assert!(indice.cajas.is_empty());
    let distrito = &indice.distritos[0];
    assert_eq!(distrito.nombre, "Calle de Prueba");
    assert!(!distrito.publicado && distrito.archivos.is_empty());
    assert_eq!(a_medias.json(Perfil::Desarrollo).len(), 2);

    // Un reto en borrador que no usa ninguna caja puede convivir con un distrito publicado.
    let con_borrador = Mini::completo()
        .cambia(&reto("R03.41"), "\"publicado\"", "\"borrador\"")
        .validado();
    let esta = |perfil| con_borrador.json(perfil)[1].texto.contains("R03.41");
    assert!(esta(Perfil::Desarrollo) && !esta(Perfil::Publicacion));
}

/// Una parada que solo está apuntada (su nombre y su sitio en la línea) da un aviso, y no uno por cada
/// cosa que le falta. Sale en el índice, para que el plano la pinte, pero no se puede entrar.
#[test]
fn una_parada_solo_apuntada() {
    const OTRA: &str = "contenido/distritos/04-otra-calle/distrito.toml";
    let distrito = "#:schema ../../esquema/distrito.schema.json\nid = \"04-otra-calle\"\nparada = 4\n\
                    nombre = \"Otra calle\"\npublicado = false\ncapitulos_temario = [4]\n\
                    desbloqueo = { tras = [\"03-calle-de-prueba\"] }\n";
    let validado = Mini::completo().con(OTRA, distrito).validado();
    let suyos: Vec<String> = validado
        .mensajes()
        .into_iter()
        .filter(|m| m.contains("04-otra-calle"))
        .collect();
    assert_eq!(suyos.len(), 1, "{suyos:#?}");
    assert!(suyos[0].contains("solo está apuntado"), "{suyos:#?}");
    for perfil in [Perfil::Desarrollo, Perfil::Publicacion] {
        let archivos = validado.json(perfil);
        assert_eq!(archivos.len(), 2, "el índice y el distrito terminado");
        let indice: Indice = ::json::leer(&archivos[0].texto).unwrap();
        let otra = &indice.distritos[1];
        assert_eq!(otra.nombre, "Otra calle");
        assert!(!otra.publicado && otra.archivos.is_empty());
    }

    // Publicada sin nada dentro, ya no es una parada apuntada: es un error.
    let publicada = distrito.replace("publicado = false", "publicado = true");
    let publicada = Mini::completo().con(OTRA, &publicada).validado();
    assert!(publicada.problemas.errores() > 0);
}

#[test]
fn un_distrito_que_pesa_de_mas_es_un_error() {
    // Texto que brotli no puede encoger: números que no se repiten.
    let mut semilla = 1_u64;
    let mut relleno = String::new();
    for _ in 0..12_000 {
        semilla = semilla
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        relleno.push_str(&format!("{:x} ", semilla >> 32));
    }
    let validado = Mini::completo().validado();
    let mut contenido = validado.contenido;
    contenido.distritos[0].retos[0].fuente.explicacion = relleno;
    let mut problemas = Problemas::default();
    json::generar(
        &contenido,
        validado.carpeta.path(),
        Perfil::Publicacion,
        &mut problemas,
    )
    .unwrap();
    let lista: Vec<String> = problemas
        .lista
        .iter()
        .map(|p| p.to_string())
        .filter(|m| m.starts_with("error"))
        .collect();
    assert_eq!(lista.len(), 1, "{lista:#?}");
    assert!(lista[0].contains("(máximo 40.0 KB)"), "{lista:#?}");
}

/// Los programas inventados también dicen la verdad. Y con `rustc` delante: `[[archivo]]` compila (un
/// módulo en otro archivo y una biblioteca con nombre propio) y las fichas de un hueco se prueban
/// todas.
#[test]
fn lo_que_solo_se_ve_con_rustc() {
    let Some(entorno) = con_rustc() else {
        return;
    };
    let revisar = |mini: Mini| -> Vec<String> {
        let mut validado = mini.validado();
        assert_eq!(
            validado.problemas.errores(),
            0,
            "{:#?}",
            validado.mensajes()
        );
        // Con unos pocos basta: cada programa cuesta décimas de segundo.
        validado.contenido.distritos[0].retos.retain(|r| {
            [
                "R03.1", "R03.31", "R03.32", "R03.41", "R03.51", "R03.52", "J03m",
            ]
            .contains(&r.fuente.id.as_str())
        });
        let opciones = verificar::Opciones {
            hilos: 4,
            repo: validado.carpeta.path().to_path_buf(),
            instantaneas: None,
        };
        let resumen = verificar::verificar(&validado.contenido, &entorno, &opciones);
        resumen
            .problemas
            .lista
            .iter()
            .map(|p| p.to_string())
            .collect()
    };
    let con_archivos = || {
        Mini::completo()
            .con(&reto("R03.51"), &con_archivo("R03.51", MODULO))
            .con(&reto("R03.52"), &con_archivo("R03.52", BIBLIOTECA))
    };
    let lista = revisar(con_archivos());
    assert!(lista.is_empty(), "{lista:#?}");

    // Un error en el archivo de al lado se dice como lo que es, y no como «la línea 2» del reto.
    let lista = revisar(con_archivos().cambia(&reto("R03.51"), "    7\n", "    \"siete\"\n"));
    assert_eq!(lista.len(), 1, "{lista:#?}");
    assert!(lista[0].contains("src/caja.rs"), "{lista:#?}");

    // Al elegir entre fichas se prueban todas las combinaciones: aquí hay una que funciona y no está
    // entre las aceptadas, y el juego la habría dado por mala.
    let con_fichas = |fichas: &str| {
        Mini::completo().cambia(
            &reto("R03.32"),
            "modo = \"escribir\"",
            &format!("modo = \"fichas\"\nfichas = [{fichas}]"),
        )
    };
    let justas = r#""vueltas * 2", "2 * vueltas", "vueltas + 2""#;
    let lista = revisar(con_fichas(justas));
    assert!(lista.is_empty(), "{lista:#?}");
    let lista = revisar(con_fichas(&format!("{justas}, \"vueltas + vueltas\"")));
    assert_eq!(lista.len(), 1, "{lista:#?}");
    assert!(
        lista[0].contains("«vueltas + vueltas»") && lista[0].contains("ponlas entre las aceptadas"),
        "{lista:#?}"
    );
}

/// Los retos de La Maqueta no se ejecutan: se pasan sus pruebas, y su salida es la lista de `cargo test`.
#[test]
fn un_reto_se_prueba_como_con_cargo_test() {
    let programa = "fn main() {\n    let vueltas = 1;\n    println!(\"{}\", vueltas * 2);\n}\n";
    let con_pruebas = |de: &str, a: &str| {
        Mini::completo()
            .cambia(&reto("R03.1"), programa, CON_PRUEBAS)
            .cambia(
                &reto("R03.1"),
                "salida = \"2\"",
                "pruebas = \"lista\"\nsalida = '''\ntest una_vuelta ... FAILED\n'''",
            )
            .cambia(&reto("R03.1"), de, a)
    };
    con_pruebas("pruebas = \"lista\"\n", "ruta = \"src/lib.rs\"\n")
        .dice("[verificacion].pruebas", "van con `pruebas = \"lista\"`");
    con_pruebas("#[test]\n", "").dice("codigo", "algún `#[test]`");
    con_pruebas(
        "pruebas = \"lista\"",
        "pruebas = \"lista\"\nruta = \"tests/robo.rs\"",
    )
    .dice("[verificacion].ruta", "van con un `[[archivo]]`");

    // El núcleo sabe que se prueba, y qué archivo es.
    let catalogo = cargado(con_pruebas("titulo", "titulo"));
    let suyo = catalogo.reto(&RetoId("R03.1".into())).unwrap();
    let ensayo = suyo.ensayo.as_ref().unwrap();
    assert_eq!((ensayo.ruta.as_str(), &ensayo.dice), ("src/lib.rs", &None));

    let Some(entorno) = con_rustc() else {
        return;
    };
    let revisar = |mini: Mini| -> Vec<String> {
        let mut validado = mini.validado();
        assert_eq!(
            validado.problemas.errores(),
            0,
            "{:#?}",
            validado.mensajes()
        );
        let distrito = &mut validado.contenido.distritos[0];
        distrito.retos.retain(|r| r.fuente.id == "R03.1");
        let opciones = verificar::Opciones {
            hilos: 4,
            repo: validado.carpeta.path().to_path_buf(),
            instantaneas: None,
        };
        let resumen = verificar::verificar(&validado.contenido, &entorno, &opciones);
        let lista = resumen.problemas.lista.iter();
        lista.map(|p| p.to_string()).collect()
    };
    let lista = revisar(con_pruebas("titulo", "titulo"));
    assert!(lista.is_empty(), "{lista:#?}");
    let lista = revisar(con_pruebas("vuelta ... FAILED", "vuelta ... ok"));
    assert_eq!(lista.len(), 1, "{lista:#?}");
    assert!(lista[0].contains("FAILED"), "{lista:#?}");
}

const CON_PRUEBAS: &str = "\
fn doble(vueltas: u32) -> u32 {
    vueltas * 2
}

#[test]
fn una_vuelta() {
    assert_eq!(doble(1), 3);
}
";

// ---------------------------------------------------------------------------------------------
// Las órdenes de quien escribe retos
// ---------------------------------------------------------------------------------------------

/// Cada tipo se juega en la terminal con lo que se teclea: la buena abre y una mala, no.
#[test]
fn un_reto_se_juega_en_la_terminal() {
    let validado = Mini::completo().validado();
    let instantaneas = validado.carpeta.path().join("contenido/instantaneas");
    let baraja = Baraja(7);
    let jugar = |id: &str, teclas: &str| -> (Option<Veredicto>, String) {
        let leido = validado.contenido.buscar(id).unwrap();
        let mut problemas = Problemas::default();
        let compilado =
            compilar::compilar(&validado.contenido, leido, &instantaneas, &mut problemas);
        let reto = compilado.unwrap().reto;
        let vista = VistaReto::de(&reto, baraja);
        let (mut entrada, mut salida) = (teclas.as_bytes(), Vec::new());
        let mut mesa = Mesa {
            entrada: &mut entrada,
            salida: &mut salida,
        };
        jugar::presentar(&reto, &vista, &mut mesa).unwrap();
        let veredicto = jugar::responder(&vista, &mut mesa).unwrap().map(|r| {
            let explicacion = evaluar(&reto, baraja, &r).unwrap();
            jugar::explicar(&explicacion, &vista, &mut mesa).unwrap();
            explicacion.veredicto
        });
        (veredicto, String::from_utf8(salida).unwrap())
    };

    // ¿Qué imprime?, escribiéndolo. Lo que no se entiende se vuelve a preguntar.
    let (veredicto, pantalla) = jugar("R03.5", "10\n.\nquizá\nn\n");
    assert_eq!(veredicto, Some(Veredicto::Abierta), "{pantalla}");
    assert!(
        pantalla.contains("   2      let vueltas = 5;"),
        "{pantalla}"
    );
    assert!(pantalla.contains("Eso no lo entiendo."), "{pantalla}");
    let (veredicto, pantalla) = jugar("R03.5", "7\n.\nn\n");
    assert_eq!(veredicto, Some(Veredicto::Alarma));
    assert!(pantalla.contains("[doblar-es-sumar]"), "{pantalla}");
    assert!(pantalla.contains("La respuesta buena:\n10"), "{pantalla}");

    // Eligiendo: alguna de las opciones es la buena.
    let bien = |id: &str, posibles: &[&str]| {
        let abiertas = posibles
            .iter()
            .filter(|teclas| jugar(id, teclas).0 == Some(Veredicto::Abierta));
        assert_eq!(abiertas.count(), 1, "{id}");
    };
    bien("R03.1", &["1\n", "2\n", "3\n"]);
    bien("R03.2", &["s\n1\n", "s\n2\n", "n\n1\n", "n\n2\n", "n\n3\n"]);

    // Un hueco: se ve dónde va.
    let (veredicto, pantalla) = jugar("R03.32", "vueltas * 2\n");
    assert_eq!(veredicto, Some(Veredicto::Abierta), "{pantalla}");
    assert!(pantalla.contains("[ 1 ]"), "{pantalla}");

    // Escribir la caja entera es cosa del taller.
    assert_eq!(jugar("J03", "").0, None);
}

#[test]
fn lo_que_falta_por_cubrir() {
    let contenido = Mini::completo().validado().contenido;
    // Los números hasta el 50 son del temario.
    assert_eq!(autoria::siguiente_id(&contenido, 3), "R03.51");
    let con_uno = Mini::completo().con(&reto("R03.77"), &de_predecir(77));
    let contenido_con_uno = con_uno.validado().contenido;
    assert_eq!(autoria::siguiente_id(&contenido_con_uno, 3), "R03.78");
    assert_eq!(autoria::siguiente_id(&contenido_con_uno, 9), "R09.51");

    let informe = autoria::cobertura(&contenido);
    // De C03.1 hay de sobra; de C03.2, ninguno.
    assert!(!informe.contains("C03.1 "), "{informe}");
    assert!(informe.contains("C03.2 "), "{informe}");
    assert!(
        informe.contains("ninguna opción ataca: nadie-lo-cita."),
        "{informe}"
    );

    let guion = contenido.guion("G03-mover").unwrap();
    let tabla = autoria::tabla_del_guion(guion, None).unwrap();
    assert!(
        tabla.contains("mover (a = \"maleta\", de = \"botin\")"),
        "{tabla}"
    );
    assert!(tabla.contains("Aquí para: E0382"), "{tabla}");
    assert!(
        tabla.contains("Según sus pasos: no compila: E0382 en la línea 5."),
        "{tabla}"
    );
}

// ---------------------------------------------------------------------------------------------
// El plan del Jefe y el glosario
// ---------------------------------------------------------------------------------------------

fn plan_de(mini: Mini) -> PlanDelJefe {
    let archivos = mini.validado().json(Perfil::Publicacion);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    let distrito = archivos.iter().find(|a| a.ruta.starts_with("distritos/"));
    let _: Laminas = catalogo.cargar_json(&distrito.unwrap().texto).unwrap();
    catalogo
        .plan_del_jefe("03-calle-de-prueba")
        .expect("el plan va con el distrito")
        .clone()
}

#[test]
fn el_plan_del_jefe_llega_en_piezas() {
    let plan = plan_de(Mini::completo());
    assert_eq!((plan.titulo.as_str(), plan.minutos), ("La doble vuelta", 4));
    assert_eq!(plan.etapa.as_deref(), Some("etapa03_prueba"));
    let titulos: Vec<&str> = plan.pantallas.iter().map(|p| p.titulo.as_str()).collect();
    assert_eq!(
        titulos,
        ["Esta noche", "Lo que falla", "Un trozo", "La regla"]
    );
    let preguntas: Vec<&str> = plan.preguntas().map(|r| r.0.as_str()).collect();
    assert_eq!(preguntas, ["R03.2", "R03.1", "R03.3"]);

    let [texto, dialogo, codigo] = plan.pantallas[0].bloques.as_slice() else {
        panic!("{:#?}", plan.pantallas[0]);
    };
    // Los párrafos y las listas seguidos son un solo texto.
    let esperado =
        "Una función es **una herramienta** con nombre.\n\n- Se le da algo.\n- Devuelve algo.";
    assert!(matches!(texto, BloquePlan::Texto { texto } if texto == esperado));
    assert!(matches!(
        dialogo,
        BloquePlan::Dialogo { quien: Personaje::Jefe, texto } if texto == "Dos vueltas. Ni una más."
    ));
    let BloquePlan::Codigo {
        codigo,
        salida,
        errores,
        panico: false,
        ensayo: false,
    } = codigo
    else {
        panic!("{codigo:#?}");
    };
    assert!(codigo.starts_with("fn main() {\n") && codigo.ends_with("}\n"));
    assert_eq!(salida.as_deref(), Some("8\n"));
    assert!(errores.is_empty());

    let [lamina, codigo, _] = plan.pantallas[1].bloques.as_slice() else {
        panic!("{:#?}", plan.pantallas[1]);
    };
    assert!(matches!(
        lamina,
        BloquePlan::Lamina { guion, paso: Some(2) } if guion == "G03-mover"
    ));
    assert!(matches!(
        codigo,
        BloquePlan::Codigo { errores, .. } if errores.len() == 1 && errores[0].linea == 5
    ));
    // De un trozo viaja solo el trozo, sin lo que hizo falta para compilarlo.
    assert!(matches!(
        &plan.pantallas[2].bloques[0],
        BloquePlan::Codigo { codigo, .. } if codigo == "let vueltas = 4;\nlet doble = vueltas * 2;\n"
    ));
}

const PLAN_FACIL: &str = ":::facil\nUna función es una herramienta. Le das algo y te devuelve algo.\n:::\n\n:::dialogo jefe";

/// Con «Lectura fácil» se leen unos párrafos y sin ella, otros.
#[test]
fn una_pagina_del_plan_puede_llevar_sus_textos_faciles() {
    // Donde no hay párrafos, no sustituye a nada.
    Mini::completo()
        .cambia(PLAN, ":::pregunta R03.2", ":::facil\nUna frase.\n:::")
        .dice("plan.md: línea ", "esta pantalla no tiene");
    let largo = format!(
        ":::facil\n{}.\n:::\n\n:::dialogo jefe",
        "pa ".repeat(21).trim()
    );
    Mini::completo()
        .cambia(PLAN, ":::dialogo jefe", &largo)
        .dice("plan.md: línea ", "21 palabras (máximo 20)");
    // Las dos versiones tienen su tope, cada una por su lado.
    let largo = format!(
        ":::facil\n{}\n:::\n\n:::dialogo jefe",
        "Una frase corta. ".repeat(41)
    );
    Mini::completo()
        .cambia(PLAN, ":::dialogo jefe", &largo)
        .dice("Esta noche", "pártela en dos");
}

/// Los textos fáciles van en su propio archivo, que solo se descarga con el ajuste. El índice dice dónde está.
#[test]
fn los_textos_faciles_viajan_aparte() {
    let sin_ninguno = Mini::completo().validado().json(Perfil::Desarrollo);
    assert!(!sin_ninguno[0].texto.contains("textos_faciles"));

    let explicacion = "explicacion_facil = \"Una frase.\"\nexplicacion = ";
    let mini = Mini::completo()
        .cambia(PLAN, ":::dialogo jefe", PLAN_FACIL)
        .cambia(&reto("R03.41"), "explicacion = ", explicacion)
        .cambia(&reto("R03.1"), "explicacion = ", explicacion);
    let archivos = mini.validado().json(Perfil::Desarrollo);
    let [indice, distrito, faciles] = &archivos[..] else {
        panic!("{archivos:#?}");
    };
    assert_eq!(distrito.texto, sin_ninguno[1].texto);
    assert!(
        faciles
            .ruta
            .starts_with("distritos/03-calle-de-prueba.facil.")
    );
    let del_indice = format!(
        r#""textos_faciles":{{"03-calle-de-prueba":["{}"]}}"#,
        faciles.ruta
    );
    assert!(indice.texto.contains(&del_indice), "{}", indice.texto);
    // El del plan va detrás del primer bloque de su página, que es el párrafo al que sustituye.
    let del_plan = r#""plan":{"0":[{"puesto":1,"texto":"Una función es una herramienta. Le das algo y te devuelve algo."}]}"#;
    let de_los_retos =
        r#""retos":{"R03.1":{"explicacion":"Una frase."},"R03.41":{"explicacion":"Una frase."}}"#;
    assert!(faciles.texto.contains(del_plan), "{}", faciles.texto);
    assert!(faciles.texto.contains(de_los_retos), "{}", faciles.texto);

    // De lo que no está publicado no sale nada: ni un reto a medias, ni un distrito.
    let a_medias = mini.cambia(&reto("R03.41"), "\"publicado\"", "\"borrador\"");
    let publicado = a_medias.validado().json(Perfil::Publicacion);
    let faciles = &publicado[2].texto;
    assert!(faciles.contains("R03.1") && !faciles.contains("R03.41"));
    let sin_publicar = a_medias.cambia(DISTRITO, "publicado = true", "publicado = false");
    let archivos = sin_publicar.validado().json(Perfil::Publicacion);
    assert_eq!(archivos.len(), 1, "solo el índice");
    assert!(!archivos[0].texto.contains("textos_faciles"));
}

/// La pista 2 del giro está en un plan, no en una escena.
#[test]
fn el_plan_del_jefe_puede_esconder_una_pista_del_giro() {
    assert_eq!(plan_de(Mini::completo()).pistas().count(), 0);
    let plan = plan_de(Mini::completo().cambia(PLAN, ":::simplificado", ":::detalle 2"));
    assert_eq!(plan.pistas().collect::<Vec<_>>(), [2]);
    assert!(matches!(
        &plan.pantallas[2].bloques[1],
        BloquePlan::Detalle { pista: 2, texto } if texto.starts_with("Una función también")
    ));
}

#[test]
fn un_plan_mal_escrito() {
    let linea = |de: &str| {
        let n = PLAN_DEL_JEFE.lines().position(|l| l.starts_with(de));
        format!("plan.md: línea {}: ", n.expect("está") + 1)
    };
    let cambiado = |de: &str, a: &str| Mini::completo().cambia(PLAN, de, a);
    for (de, a, donde, mensaje) in [
        // La cabecera.
        (
            "+++\ntitulo",
            "titulo",
            "línea 1".into(),
            "entre dos líneas «+++»",
        ),
        (
            "minutos = 4",
            "minuto = 4",
            linea("minutos"),
            "¿Querías decir «minutos»?",
        ),
        (
            "\"jefe\"",
            "\"reme\"",
            linea("personaje"),
            "«reme» no es válido",
        ),
        (
            "minutos = 4",
            "minutos = 12",
            "minutos".into(),
            "3 a 10 minutos",
        ),
        (
            "[\"R03.1\", \"R03.3\"]",
            "[\"R03.1\"]",
            "sin_chuleta".into(),
            "son 2 preguntas",
        ),
        (
            "libro = [\"3.3\"]",
            "libro = [\"9.9\"]",
            "libro".into(),
            "la sección 9.9",
        ),
        // Los bloques.
        (
            ":::pantalla La regla\n",
            "",
            "plan.md: ".into(),
            "tiene 3 pantallas y van de 4 a 8",
        ),
        (
            ":::regla\n",
            ":::cuaderno\n",
            "plan.md: ".into(),
            "`:::regla`, y este tiene 0",
        ),
        (
            ":::dialogo jefe",
            ":::dialogo gerente",
            linea(":::dialogo"),
            "no es un personaje",
        ),
        (
            ":::pregunta R03.2",
            ":::prregunta R03.2",
            linea(":::pregunta"),
            "no hay ninguna directiva",
        ),
        (
            ":::pregunta R03.2",
            ":::pregunta",
            linea(":::pregunta"),
            "le falta algo detrás",
        ),
        (
            ":::simplificado",
            ":::detalle",
            linea(":::simplificado"),
            "de 1 a 6",
        ),
        (
            ":::simplificado",
            ":::detalle 7",
            linea(":::simplificado"),
            "de 1 a 6",
        ),
        (
            "más.\n:::\n",
            "más.\n",
            linea(":::dialogo"),
            "saca de aquí el otro bloque",
        ),
        // El código.
        (
            "```rust salida",
            "```rust",
            linea("```rust salida"),
            "falta decir qué pasa",
        ),
        (
            "```text",
            "```",
            linea("```rust salida"),
            "va un bloque `text`",
        ),
        (
            "E0382@5",
            "E0382",
            linea("```rust no-compila"),
            "es E0382@5",
        ),
        // Lo que cita.
        (
            "paso=2",
            "paso=99",
            linea(":::visual"),
            "pasos, contando desde 1",
        ),
        (
            "G03-mover",
            "G03-nada",
            linea(":::visual"),
            "el guion G03-nada no existe",
        ),
        (
            ":::pregunta R03.2",
            ":::pregunta R03.99",
            linea(":::pregunta"),
            "el reto R03.99 no está",
        ),
        (
            ":::pregunta R03.2",
            ":::pregunta R03.5",
            linea(":::pregunta"),
            "en el plan solo se preguntan retos N1",
        ),
        (
            ":::pregunta R03.2",
            ":::pregunta R03.1",
            "sin_chuleta".into(),
            "R03.1 ya se pregunta antes",
        ),
        // Los textos.
        (
            "Dos vueltas, una llave.",
            &"vuelta ".repeat(13),
            linea(":::regla"),
            "13 palabras (máximo 12)",
        ),
        (
            "Una función es",
            &format!("{}es", "herramienta ".repeat(130)),
            linea(":::pantalla"),
            "pártela en dos",
        ),
        (
            "Dos vueltas. Ni",
            "Mire usted. Ni",
            linea(":::dialogo"),
            "solo el Escribano habla de usted",
        ),
    ] {
        cambiado(de, a).dice(&donde, mensaje);
    }
}

#[test]
fn el_codigo_del_plan_se_comprueba_con_rustc() {
    let Some(entorno) = con_rustc() else {
        return;
    };
    let revisar = |de: &str, a: &str| -> Vec<String> {
        let mut validado = Mini::completo().cambia(PLAN, de, a).validado();
        assert_eq!(
            validado.problemas.errores(),
            0,
            "{:#?}",
            validado.mensajes()
        );
        validado.contenido.distritos[0].retos.clear();
        let mut problemas = Problemas::default();
        let hechos = plan::verificar(&validado.contenido, &entorno, 4, &mut problemas);
        assert_eq!((hechos.planes, hechos.programas), (1, 3));
        problemas.lista.iter().map(|p| p.to_string()).collect()
    };
    let lista = revisar("titulo", "titulo");
    assert!(lista.is_empty(), "{lista:#?}");
    for (de, a, mensaje) in [
        ("```text\n8", "```text\n9", "8"),
        (
            "E0382@5",
            "E0382@4",
            "en la línea 5, pero declaras la línea 4",
        ),
        ("vueltas * 2;\n```", "vuelta * 2;\n```", "E0425"),
        (
            "    let vueltas = 4;",
            "    let  vueltas = 4;",
            "formato de rustfmt",
        ),
    ] {
        let lista = revisar(de, a);
        assert_eq!(lista.len(), 1, "{lista:#?}");
        assert!(lista[0].contains(mensaje), "«{mensaje}» en {lista:#?}");
    }

    // Un bloque que se prueba con `cargo test`: aquí, con lo que dice entero.
    let antes = PLAN_DEL_JEFE.split("```rust salida\n").nth(1).unwrap();
    let antes = antes.split("\n:::pantalla").next().unwrap();
    let antes = format!("```rust salida\n{antes}");
    let con = |dice: &str| format!("```rust pruebas\n{CON_PRUEBAS}```\n\n```text\n{dice}```\n");
    let bien = "\
running 1 test
test una_vuelta ... FAILED

failures:

---- una_vuelta stdout ----
panicked at src/lib.rs:7:5:
assertion `left == right` failed
  left: 2
 right: 3

failures:
    una_vuelta

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
    let lista = revisar(&antes, &con(bien));
    assert!(lista.is_empty(), "{lista:#?}");
    let lista = revisar(&antes, &con("test una_vuelta ... FAILED\n"));
    assert!(lista.is_empty(), "{lista:#?}");
    let lista = revisar(&antes, &con("test una_vuelta ... ok\n"));
    assert_eq!(lista.len(), 1, "{lista:#?}");
    let plan = plan_de(Mini::completo().cambia(PLAN, &antes, &con(bien)));
    assert!(matches!(
        &plan.pantallas[0].bloques[2],
        BloquePlan::Codigo { ensayo: true, salida: Some(dice), .. } if dice == bien
    ));
}

// ---------------------------------------------------------------------------------------------
// Las escenas de la historia
// ---------------------------------------------------------------------------------------------

/// El contenido completo, con la escena de ejemplo cambiada.
fn con_escena(de: &str, a: &str) -> Mini {
    Mini::completo().con(LLEGADA, ESCENA).cambia(LLEGADA, de, a)
}

/// El mismo distrito con otra escena, que se llama como diga `id`.
fn con_otra(id: &str, texto: &str) -> Mini {
    let otra = LLEGADA.replace("llegada", id);
    Mini::completo().con(LLEGADA, ESCENA).con(&otra, texto)
}

fn cargado(mini: Mini) -> Catalogo {
    let archivos = mini.validado().json(Perfil::Publicacion);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    for archivo in archivos.iter().filter(|a| a.ruta.starts_with("distritos/")) {
        let _: Laminas = catalogo.cargar_json(&archivo.texto).unwrap();
    }
    catalogo
}

#[test]
fn una_escena_llega_en_piezas() {
    let mini = Mini::completo().con(LLEGADA, ESCENA);
    // No avisa de nada que no avisara ya.
    let lista = mini.validado().mensajes();
    assert_eq!(lista.len(), 1, "{lista:#?}");

    let catalogo = cargado(mini);
    let escena = catalogo.escena("llegada").expect("va con el distrito");
    assert_eq!(escena.titulo, "Llegas tarde");
    assert_eq!(escena.cuando, CuandoEscena::AlLlegar);
    assert!(!escena.se_confirma_al_saltar());
    let [saludo, eleccion, replica, acotacion, detalle] = escena.bloques.as_slice() else {
        panic!("{:#?}", escena.bloques);
    };
    assert!(matches!(
        saludo,
        BloqueEscena::Dialogo {
            quien: Personaje::Jefe,
            expresion: Some(Expresion::Serio),
            si: None,
            texto,
        } if texto == "«Llegas tarde.\nEl tren, no.»"
    ));
    let BloqueEscena::Eleccion { respuestas } = eleccion else {
        panic!("{eleccion:#?}");
    };
    let respuestas: Vec<_> = respuestas.iter().map(|r| (r.tono, &*r.texto)).collect();
    assert_eq!(
        respuestas,
        [
            (Tono::Prudente, "Perdón por la hora."),
            (Tono::Chulesco, "El tren tampoco es puntual."),
            (Tono::Curioso, "Una pregunta: ¿y esa taquilla?"),
        ]
    );
    assert!(matches!(
        replica,
        BloqueEscena::Dialogo {
            quien: Personaje::Escribano,
            expresion: None,
            si: Some(Tono::Chulesco),
            texto,
        } if texto == "«Modere usted ese tono.»"
    ));
    assert!(matches!(
        acotacion,
        BloqueEscena::Acotacion { texto } if texto == "El Jefe abre la consigna."
    ));
    assert!(matches!(detalle, BloqueEscena::Detalle { pista: 1, .. }));
}

/// «El Palanca ensaya» lleva una pregunta dentro, como las del plan del Jefe.
#[test]
fn una_escena_puede_preguntar_un_reto() {
    let con_pregunta =
        |lineas: &str| con_escena(":::acotacion", &format!("{lineas}\n\n:::acotacion"));
    let mini = con_pregunta(":::pregunta R03.2");
    let lista = mini.validado().mensajes();
    assert_eq!(lista.len(), 1, "{lista:#?}");
    let catalogo = cargado(mini);
    let escena = catalogo.escena("llegada").unwrap();
    let reto = RetoId("R03.2".into());
    assert_eq!(escena.preguntas().collect::<Vec<_>>(), [&reto]);
    assert!(catalogo.reto(&reto).is_some(), "viene en el mismo archivo");

    for (lineas, mensaje) in [
        (":::pregunta", "uno solo"),
        (":::pregunta R03.1 R03.2", "uno solo"),
        (":::pregunta R03.99", "el reto R03.99 no está"),
        (
            ":::pregunta R03.5",
            "en la escena solo se preguntan retos N1",
        ),
        (
            ":::pregunta R03.2\n:::pregunta R03.2",
            "R03.2 ya se pregunta antes",
        ),
    ] {
        con_pregunta(lineas).dice("llegada.md: línea 2", mensaje);
    }
}

#[test]
fn cuando_toca_cada_escena() {
    let caja = |id: &str| CajaId(id.into());
    for (escrito, cuando) in [
        ("\"al_terminar\"", CuandoEscena::AlTerminar),
        ("\"secreta\"", CuandoEscena::Secreta { tras: None }),
        (
            "{ secreta = \"segunda\" }",
            CuandoEscena::Secreta {
                tras: Some(caja("03-calle-de-prueba/segunda")),
            },
        ),
        (
            "\"secreta_tras_el_final\"",
            CuandoEscena::SecretaTrasElFinal,
        ),
        ("\"giro\"", CuandoEscena::Giro),
        ("\"epilogo\"", CuandoEscena::Epilogo),
        (
            "{ antes_de = \"segunda\" }",
            CuandoEscena::AntesDe {
                caja: caja("03-calle-de-prueba/segunda"),
            },
        ),
        (
            "{ tras = \"J03\" }",
            CuandoEscena::Tras { caja: caja("J03") },
        ),
    ] {
        let catalogo = cargado(con_escena("\"al_llegar\"", escrito));
        let escena: &Escena = catalogo.escena("llegada").unwrap();
        assert_eq!(escena.cuando, cuando);
        let es_el_giro = cuando == CuandoEscena::Giro;
        assert_eq!(escena.se_confirma_al_saltar(), es_el_giro);
    }
}

/// En el Archivo Municipal, que se descarga por salas, cada escena va con la suya.
#[test]
fn cada_escena_se_descarga_con_su_sala() {
    let escena = |cuando: &str| {
        ESCENA
            .replace("\"al_llegar\"", cuando)
            .replace("detalle 1", "acotacion")
    };
    let carpeta = |a: &str| format!("contenido/distritos/06-archivo-de-prueba/{a}");
    let distrito = r#"#:schema ../../esquema/distrito.schema.json
id = "06-archivo-de-prueba"
parada = 6
nombre = "Archivo de prueba"
publicado = false
capitulos_temario = [6]
desbloqueo = { tras = ["03-calle-de-prueba"] }

[[cajas]]
id = "ventanilla"
nombre = "La ventanilla"
aspecto = "hucha"
clase = "obligatoria"
sala = "p06b"
ranuras = [{ concepto = "C03.1", nivel = "N1", variantes = ["R06.1", "R06.2"] }]
"#;
    let de_la_sala = |n: u32| de_predecir(1).replace("R03.1", &format!("R06.{n}"));
    let mini = Mini::completo()
        .con(&carpeta("distrito.toml"), distrito)
        .con(&carpeta("retos/R06.1-prueba.toml"), &de_la_sala(1))
        .con(&carpeta("retos/R06.2-prueba.toml"), &de_la_sala(2))
        .con(&carpeta("escenas/llegada.md"), &escena("\"al_llegar\""))
        .con(&carpeta("escenas/salida.md"), &escena("\"al_terminar\""))
        .con(
            &carpeta("escenas/ventanilla.md"),
            &escena("{ tras = \"ventanilla\" }"),
        );
    let archivos = mini.validado().json(Perfil::Desarrollo);
    let de_la = |sala: &str| {
        let suyo = archivos.iter().find(|a| a.ruta.contains(sala)).unwrap();
        ["llegada", "salida", "ventanilla"]
            .map(|id| suyo.texto.contains(&format!("\"id\":\"{id}\"")))
    };
    assert_eq!(de_la("p06a"), [true, false, false]);
    assert_eq!(de_la("p06b"), [false, true, true]);

    // El plan es de las dos salas, se descarga con la primera y se lleva lo que pregunta: va en los dos archivos.
    let con_reto = |archivos: &[ArchivoJson]| {
        ["p06a", "p06b"].map(|sala| {
            let suyo = archivos.iter().find(|a| a.ruta.contains(sala)).unwrap();
            suyo.texto.contains("\"id\":\"R06.1\"")
        })
    };
    assert_eq!(con_reto(&archivos), [false, true]);
    let plan = PLAN_DEL_JEFE
        .replace(":::pregunta R03.2\n", "")
        .replace("R03.1", "R06.1")
        .replace("R03.3", "R06.2");
    let mini = mini.con(&carpeta("plan.md"), &plan).cambia(
        &carpeta("distrito.toml"),
        "desbloqueo",
        "plan = \"plan.md\"\ndesbloqueo",
    );
    assert_eq!(
        con_reto(&mini.validado().json(Perfil::Desarrollo)),
        [true, true]
    );

    // Lo que pregunta una escena tiene que llegar con ella: los retos de la ventanilla son de la segunda sala.
    let con_pregunta = |cuando: &str| escena(cuando) + "\n:::pregunta R06.1\n";
    let mini = mini.con(
        &carpeta("escenas/salida.md"),
        &con_pregunta("\"al_terminar\""),
    );
    let lista = mini.validado().mensajes();
    assert!(!lista.iter().any(|m| m.contains("R06.1 se")), "{lista:#?}");
    mini.con(
        &carpeta("escenas/llegada.md"),
        &con_pregunta("\"al_llegar\""),
    )
    .dice(
        "escenas/llegada.md: línea",
        "R06.1 se descarga con la sala p06b, y la escena, con la p06a",
    );
}

#[test]
fn una_escena_mal_escrita() {
    let linea = |de: &str| {
        let n = ESCENA.lines().position(|l| l.starts_with(de));
        format!("escenas/llegada.md: línea {}: ", n.expect("está") + 1)
    };
    let largo = format!("«{}»", "palabra ".repeat(41));
    for (de, a, donde, mensaje) in [
        // La cabecera.
        (
            "+++\ntitulo",
            "titulo",
            "línea 1".into(),
            "entre dos líneas «+++»",
        ),
        (
            "titulo =",
            "titul =",
            linea("titulo"),
            "¿Querías decir «titulo»?",
        ),
        (
            "Llegas tarde\"",
            &format!("{}\"", "x".repeat(49)),
            "titulo".into(),
            "máximo 48",
        ),
        (
            "\"al_llegar\"",
            "\"al_salir\"",
            linea("cuando"),
            "`cuando` es \"al_llegar\"",
        ),
        (
            "\"al_llegar\"",
            "{ durante = \"primera\" }",
            linea("cuando"),
            "{ tras = \"caja\" }",
        ),
        (
            "\"al_llegar\"",
            "{ tras = \"cuarta\" }",
            linea("cuando"),
            "la caja «cuarta» no está en 03-calle-de-prueba, que tiene primera, segunda, tercera, J03",
        ),
        // Las directivas.
        (
            ":::acotacion",
            ":::acotasion",
            linea(":::acotacion"),
            "¿Querías decir «acotacion»?",
        ),
        (
            ":::acotacion",
            ":::pantalla",
            linea(":::acotacion"),
            "Hay: dialogo, eleccion, acotacion, detalle",
        ),
        (
            ":::acotacion",
            ":::acotacion lenta",
            linea(":::acotacion"),
            "sobra «lenta»",
        ),
        (
            ":::acotacion",
            "Suelto.\n\n:::acotacion",
            linea(":::acotacion"),
            "este texto está suelto",
        ),
        (
            "El tren, no.»\n:::\n",
            "El tren, no.»\n",
            linea(":::dialogo jefe"),
            "saca de aquí el otro bloque",
        ),
        // Quién habla, y cómo.
        (
            ":::dialogo jefe serio",
            ":::dialogo",
            linea(":::dialogo jefe"),
            "falta quién habla",
        ),
        (
            "dialogo jefe",
            "dialogo aprendiz",
            linea(":::dialogo jefe"),
            "«aprendiz» no es un personaje",
        ),
        (
            "dialogo jefe",
            "dialogo aprendiz",
            linea(":::dialogo jefe"),
            "Quien juega solo habla en una `:::eleccion`",
        ),
        (
            "jefe serio",
            "jefe furioso",
            linea(":::dialogo jefe"),
            "«furioso» no es una expresión. Hay: neutral",
        ),
        (
            "jefe serio",
            "jefe serio contento",
            linea(":::dialogo jefe"),
            "sobra «contento»",
        ),
        (
            "si=chulesco",
            "si=chulo",
            linea(":::dialogo escribano"),
            "«chulo» no es un tono",
        ),
        (
            "jefe serio",
            "jefe si=curioso",
            linea(":::dialogo jefe"),
            "antes no hay ninguna",
        ),
        // La elección.
        (
            "- curioso: Una pregunta: ¿y esa taquilla?\n",
            "",
            linea(":::eleccion"),
            "falta la respuesta de: curioso",
        ),
        (
            "- curioso:",
            "- prudente:",
            linea("- curioso"),
            "este tono está repetido",
        ),
        (
            "- curioso:",
            "- educado:",
            linea("- curioso"),
            "«educado» no es un tono",
        ),
        (
            "- curioso:",
            "curioso,",
            linea("- curioso"),
            "cada respuesta es una línea como",
        ),
        (
            "taquilla?\n:::\n",
            "taquilla?\n",
            // Sin su cierre, el bloque de debajo sube una línea.
            "línea 16: ".into(),
            "que cierra la elección",
        ),
        ("Perdón por la hora.", "", linea("- prudente"), "está vacío"),
        // Las pistas.
        ("detalle 1", "detalle 7", linea(":::detalle"), "de 1 a 6"),
        ("detalle 1", "detalle", linea(":::detalle"), "de 1 a 6"),
        // Los textos.
        (
            "El Jefe abre",
            "Mire usted: el Jefe abre",
            linea(":::acotacion"),
            "solo el Escribano habla de usted",
        ),
        (
            "- curioso: Una",
            "- curioso: ¿Usted? Una",
            linea("- curioso"),
            "solo el Escribano habla de usted",
        ),
        (
            "El Jefe abre la consigna.",
            &largo,
            linea(":::acotacion"),
            "tiene 41 palabras",
        ),
        (
            "El Jefe abre",
            "<b>El Jefe</b> abre",
            linea(":::acotacion"),
            "tiene HTML",
        ),
        (
            "El Jefe abre",
            "[[nada]] abre",
            linea(":::acotacion"),
            "que no está en glosario.toml",
        ),
    ] {
        con_escena(de, a).dice(&donde, mensaje);
    }
    // Sin nada debajo de la cabecera.
    let cabecera = ESCENA.split_inclusive("+++\n").take(2).collect::<String>();
    Mini::completo()
        .con(LLEGADA, &cabecera)
        .dice("llegada.md: ", "está vacía");
    // El nombre del archivo es su identificador.
    con_otra("Otra-Escena", ESCENA).dice("Otra-Escena.md", "en minúsculas y con «_»");
}

/// Un nombre mal escrito da un error, no uno por cada línea de lo que hay debajo.
#[test]
fn una_directiva_que_no_existe_da_un_solo_error() {
    for (de, a) in [
        (":::acotacion", ":::nada"),
        ("dialogo jefe", "dialogo nadie"),
        ("- curioso:", "- nadie:"),
    ] {
        let validado = con_escena(de, a).validado();
        assert_eq!(
            validado.problemas.errores(),
            1,
            "{:#?}",
            validado.mensajes()
        );
    }
}

#[test]
fn lo_que_solo_puede_estar_una_vez_en_el_juego() {
    con_otra("otra", ESCENA).dice(
        "otra.md: línea",
        "la pista 1 ya está en contenido/distritos/03-calle-de-prueba/escenas/llegada.md, línea",
    );
    // Los planes también cuentan.
    con_escena("al_llegar", "secreta")
        .cambia(PLAN, ":::simplificado", ":::detalle 1")
        .dice(
            "llegada.md: línea",
            "la pista 1 ya está en contenido/distritos/03-calle-de-prueba/plan.md, línea",
        );
    for cual in ["giro", "epilogo"] {
        let texto = ESCENA.replace("al_llegar", cual);
        Mini::completo()
            .con(LLEGADA, &texto)
            .con(&LLEGADA.replace("llegada", "otra"), &texto)
            .dice("otra.md: línea 3", &format!("solo hay un «{cual}»"));
    }
    // El identificador, también entre distritos.
    let distrito = "#:schema ../../esquema/distrito.schema.json\nid = \"04-otra-calle\"\nparada = 4\n\
                    nombre = \"Otra calle\"\npublicado = false\ncapitulos_temario = [4]\n";
    Mini::completo()
        .con(LLEGADA, ESCENA)
        .con("contenido/distritos/04-otra-calle/distrito.toml", distrito)
        .con(
            "contenido/distritos/04-otra-calle/escenas/llegada.md",
            ESCENA,
        )
        .dice(
            "04-otra-calle/escenas/llegada.md",
            "ya hay otra escena con este nombre, contenido/distritos/03-calle-de-prueba",
        );
}

#[test]
fn las_palabras_del_canon_tambien_se_miran_en_las_escenas() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let terminos =
        textos::cargar_terminos(&repo.join("contenido/terminos-prohibidos.toml")).unwrap();
    let errores = |a: &str| {
        let validado = con_escena("El Jefe abre", a).validado();
        let mut problemas = Problemas::default();
        escena::validar(&validado.contenido, &terminos, &mut problemas);
        problemas
            .lista
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
    };
    let lista = errores("Con una ganzúa, abre");
    assert!(
        lista.iter().any(|m| m.contains("«ganzúa» no se usa")),
        "{lista:#?}"
    );
    // Con permiso, sí. El comentario no se ve en el juego.
    let permitida = "# lint: permitir ganzua\nCon una ganzúa, abre";
    let lista = errores(permitida);
    assert!(lista.is_empty(), "{lista:#?}");
    let catalogo = cargado(con_escena("El Jefe abre", permitida));
    let escena = catalogo.escena("llegada").unwrap();
    assert!(matches!(
        &escena.bloques[3],
        BloqueEscena::Acotacion { texto } if texto == "Con una ganzúa, abre la consigna."
    ));
}

/// Hay insignias por ver escenas que todavía no están escritas: se avisa y se sigue.
#[test]
fn una_insignia_pide_una_escena() {
    let logros = "#:schema esquema/logros.schema.json\n[[logro]]\nid = \"de_prueba\"\n\
                  nombre = \"De prueba\"\ndescripcion = \"Mira la escena.\"\n\
                  categoria = \"secretos\"\nmetal = \"pan_de_oro\"\n\
                  condiciones = [{ de = \"escenas_vistas\", con = \"llegada\", al_menos = 1 }]\n";
    let avisos = |mini: Mini| {
        let validado = mini.con("contenido/logros.toml", logros).validado();
        let lista = validado.mensajes().into_iter();
        lista
            .filter(|m| m.contains("la escena llegada"))
            .collect::<Vec<_>>()
    };
    let sin_escribir = avisos(Mini::completo());
    assert_eq!(sin_escribir.len(), 1);
    assert!(
        sin_escribir[0].starts_with("aviso: contenido/logros.toml: [[logro]] de_prueba")
            && sin_escribir[0].contains("todavía no está escrita"),
        "{sin_escribir:#?}"
    );
    let con_escena = || Mini::completo().con(LLEGADA, ESCENA);
    assert!(avisos(con_escena()).is_empty());
    let sin_publicar = con_escena().cambia(DISTRITO, "publicado = true", "publicado = false");
    let sin_publicar = avisos(sin_publicar);
    assert!(
        sin_publicar.len() == 1 && sin_publicar[0].contains("todavía no está publicado"),
        "{sin_publicar:#?}"
    );
}

/// Una escena con una pieza de cada clase.
const ESCENA: &str = r#"+++
titulo = "Llegas tarde"
cuando = "al_llegar"
+++

:::dialogo jefe serio
«Llegas tarde.
El tren, no.»
:::

:::eleccion
- prudente: Perdón por la hora.
- chulesco: El tren tampoco es puntual.
- curioso: Una pregunta: ¿y esa taquilla?
:::

:::dialogo escribano si=chulesco
«Modere usted ese tono.»
:::

:::acotacion
El Jefe abre la consigna.
:::

:::detalle 1
No ha mirado el número: se lo sabe.
:::
"#;

#[test]
fn el_glosario() {
    let con_glosario = |texto: &str| {
        Mini::completo().con(GLOSARIO, texto).cambia(
            PLAN,
            "**una herramienta**",
            "[[funcion|una herramienta]]",
        )
    };
    let coleccion_de = |archivos: &[ArchivoJson]| {
        let suyo = archivos.iter().find(|a| a.ruta.starts_with("coleccion."));
        suyo.unwrap().texto.clone()
    };
    let archivos = con_glosario(TERMINOS).validado().json(Perfil::Publicacion);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    catalogo.cargar_coleccion(&coleccion_de(&archivos)).unwrap();
    let glosario = catalogo.coleccion();
    let ids: Vec<&str> = glosario.glosario.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["ambito", "funcion"], "por orden alfabético");
    let funcion = glosario.termino("funcion").unwrap();
    assert_eq!(funcion.termino, "función");
    assert_eq!(funcion.original.as_deref(), Some("function"));
    assert_eq!(funcion.parada, Parada::Numero(3));

    // Lo que solo enseña el Cuaderno va en otro archivo, que el índice nombra y el núcleo no lee.
    let cuaderno = archivos.iter().find(|a| a.ruta.starts_with("cuaderno."));
    let cuaderno = cuaderno.unwrap();
    let json = |texto: &str| serde_json::from_str::<serde_json::Value>(texto).unwrap();
    assert_eq!(json(&archivos[0].texto)["cuaderno"], cuaderno.ruta.as_str());
    let terminos = &json(&cuaderno.texto)["terminos"];
    assert_eq!(
        terminos["funcion"],
        serde_json::json!({
            "ejemplo": "fn doble(n: i32) -> i32 { n * 2 }\nlet total = doble(vueltas);",
            "no_dice": "Una herramienta se gasta; una función, no.",
            "guion": "G03-mover"
        })
    );
    assert!(!coleccion_de(&archivos).contains("doble"));

    // Citar algo que no está, en un texto o en un concepto.
    con_glosario(&TERMINOS.replace("\"funcion\"", "\"metodo\"")).dice(
        "plan.md",
        "cita «[[funcion]]», que no está en glosario.toml",
    );
    con_glosario(TERMINOS)
        .cambia(
            "contenido/conceptos.toml",
            "llave = ",
            "glosario = [\"nada\"]\nllave = ",
        )
        .dice("conceptos.toml", "cita «[[nada]]»");
    for (de, a, mensaje) in [
        (
            "Un trozo de programa",
            "Una función o trozo",
            "usa «función»",
        ),
        (
            "03-calle-de-prueba",
            "09-nada",
            "que se explica más adelante, en 09-nada",
        ),
        ("03-calle-de-prueba", "calle", "no es un distrito"),
        ("id = \"ambito\"", "id = \"funcion\"", "está repetido"),
        ("libro = \"3.3\"", "libro = \"8.8\"", "la sección 8.8"),
        (
            "metafora = \"la herramienta\"",
            &format!("metafora = \"{}\"", "x".repeat(41)),
            "máximo 40",
        ),
        ("no_dice = ", "# no_dice = ", "falta `no_dice`"),
        (
            "\"G03-mover\"",
            "\"G03-nada\"",
            "el guion G03-nada no existe",
        ),
        ("ejemplo = \"{ let dentro = 1; }\"", "", "está vacío"),
        (
            "let dentro = 1;",
            "let dentro = 1; let un_nombre_que_no_se_acaba_nunca_jamas = 2;",
            "60 columnas",
        ),
    ] {
        con_glosario(&TERMINOS.replacen(de, a, 1)).dice("", mensaje);
    }
}

/// Los ejemplos se compilan: los de los términos valen, y los de los artículos dan su error.
#[test]
fn los_ejemplos_del_cuaderno_pasan_por_rustc() {
    let Some(entorno) = con_rustc() else { return };
    let ejemplo = |codigo: &str| format!("codigo = \"E0384\"\nejemplo = \"{codigo}\"");
    let con = |termino: &str, articulo: &str| {
        let fichas = ERRORES_RUSTC.replace("codigo = \"E0384\"", &ejemplo(articulo));
        let terminos = TERMINOS.replace("{ let dentro = 1; }", termino);
        let mini = Mini::completo()
            .con(GLOSARIO, &terminos)
            .con(ERRORES, &fichas);
        let validado = mini.validado();
        let mut problemas = Problemas::default();
        let catalogos = &validado.contenido.catalogos;
        let cuantos = cuaderno::verificar(catalogos, &entorno, 2, &mut problemas);
        assert_eq!(cuantos, 3);
        let mensajes = problemas.lista.into_iter().map(|p| p.mensaje);
        mensajes.collect::<Vec<_>>()
    };
    let bien = con("let n = 1;", "let n = 1; n = 2;");
    assert!(bien.is_empty(), "{bien:?}");
    let mal = con("let n: i32 = true;", "let mut n = 1; n = 2;");
    assert!(
        mal[0].contains("no compila: mismatched types (E0308)"),
        "{mal:?}"
    );
    assert!(mal[1].contains("tenía que dar solo E0384"), "{mal:?}");
}

const TERMINOS: &str = r#"#:schema esquema/glosario.schema.json
[[termino]]
id = "funcion"
termino = "función"
original = "function"
metafora = "la herramienta"
definicion = "Un trozo de programa con nombre, que se puede usar muchas veces."
libro = "3.3"
distrito = "03-calle-de-prueba"
ejemplo = """
# let vueltas = 4;
fn doble(n: i32) -> i32 { n * 2 }
let total = doble(vueltas);"""
no_dice = "Una herramienta se gasta; una función, no."
guion = "G03-mover"

[[termino]]
id = "ambito"
termino = "ámbito"
definicion = "Desde dónde se puede usar una variable."
distrito = "03-calle-de-prueba"
ejemplo = "{ let dentro = 1; }"
"#;

const PLAN_DEL_JEFE: &str = r#"+++
titulo = "La doble vuelta"
personaje = "jefe"
libro = ["3.3"]
minutos = 4
sin_chuleta = ["R03.1", "R03.3"]
+++

:::pantalla Esta noche

Una función es **una herramienta** con nombre.

- Se le da algo.
- Devuelve algo.

:::dialogo jefe
Dos vueltas. Ni una más.
:::

```rust salida
fn main() {
    let vueltas = 4;
    println!("{}", vueltas * 2);
}
```

```text
8
```

:::pantalla Lo que falla

:::visual G03-mover paso=2

```rust no-compila E0382@5
fn main() {
    let botin = String::from("oro");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
```

:::pregunta R03.2

:::pantalla Un trozo

```rust fragmento
let vueltas = 4;
let doble = vueltas * 2;
```

:::simplificado
Una función también puede no devolver nada.
:::

:::cuaderno
Una función se escribe una vez y se usa muchas.
:::

:::pantalla La regla

:::regla
Dos vueltas, una llave.
:::

:::escribano
Que nadie use una llave que ya entregó.
:::

:::ferro boton-siguiente

:::libro 3.3
"#;

// ---------------------------------------------------------------------------------------------
// Los distritos, sus cajas y sus ranuras
// ---------------------------------------------------------------------------------------------

/// Lo que falta es un aviso mientras el distrito está a medias y un error al publicarlo.
#[test]
fn lo_que_falta_solo_es_un_error_al_publicar() {
    for (linea, mensaje) in [
        (
            "pestillo = \"El de prueba\"\n",
            "falta el texto del pestillo",
        ),
        ("insignia = \"de_prueba\"\n", "falta la insignia"),
        ("plan = \"plan.md\"\n", "falta el plan del Jefe"),
        (
            "desbloqueo = { tras = [] }\n",
            "falta decir qué distritos van antes",
        ),
        (
            "capitulos_libro = [\"3.3\"]\n",
            "faltan las secciones del Libro",
        ),
        (
            "conceptos = [\"C03.1\", \"C03.2\"]\n",
            "faltan C03.1, C03.2",
        ),
        ("reto = \"J03\"\n", "falta `reto`"),
    ] {
        let sin_linea = || Mini::completo().cambia(DISTRITO, linea, "");
        sin_linea().dice("error: ", mensaje);
        sin_linea()
            .cambia(DISTRITO, "publicado = true", "publicado = false")
            .dice("aviso: ", mensaje);
    }
}

#[test]
fn las_cajas_de_un_distrito() {
    for (de, a, mensaje) in [
        (
            "parada = 3",
            "parada = 4",
            "por el nombre de la carpeta sería 3",
        ),
        (
            "id = \"segunda\"",
            "id = \"primera\"",
            "hay dos cajas con este `id`",
        ),
        (
            "intercaladas = 0",
            "intercaladas = 1",
            "empiezan en la parada 6",
        ),
        (
            "clase = \"obligatoria\"",
            "clase = \"blindada\"",
            "van siempre juntas",
        ),
        (
            "aspecto = \"hucha\"",
            "aspecto = \"taquilla\"",
            "la taquilla solo está en el prólogo",
        ),
        (
            "clase = \"obligatoria\"",
            "clase = \"obligatoria\"\nsala = \"p06a\"",
            "dice la suya",
        ),
        (
            "\"etapa03_prueba\"",
            "\"etapa99_nada\"",
            "no existe examples/etapa99_nada.rs",
        ),
        (
            "tras = []",
            "tras = [\"02-no-esta\"]",
            "va detrás de «02-no-esta», que no existe",
        ),
        (
            "tras = []",
            "tras = [\"03-calle-de-prueba\"]",
            "se esperan en círculo",
        ),
        (
            "[\"3.3\"]",
            "[\"9.9\"]",
            "la sección 9.9 del Libro no está en libro.toml",
        ),
        (
            "\"C03.2\"]",
            "\"C03.9\"]",
            "conceptos.toml no pone en este distrito C03.9",
        ),
        (
            "plan.md",
            "../plan.md",
            "no existe «../plan.md» en esta carpeta",
        ),
    ] {
        Mini::completo()
            .cambia(DISTRITO, de, a)
            .dice("error: ", mensaje);
    }
    let sin_primera = distrito().replacen(&caja("primera", "La primera", "hucha", 1), "", 1);
    Mini::completo()
        .con(DISTRITO, &sin_primera)
        .dice("[[cajas]]", "hay 2 cajas obligatorias y tiene que haber 3");
}

#[test]
fn las_ranuras_de_una_caja() {
    let ranura = "variantes = [\"R03.1\", \"R03.2\"]";
    for (a, mensaje) in [
        ("variantes = []", "no tiene ninguna variante"),
        ("variantes = [\"R03.1\"]", "tiene una sola variante"),
        (
            "variantes = [\"R03.1\", \"R03.99\"]",
            "el reto R03.99 no está en 03-calle-de-prueba",
        ),
        (
            "variantes = [\"R03.1\", \"R03.3\"]",
            "el reto R03.3 ya sale en",
        ),
        (
            "variantes = [\"R03.1\", \"R03.12\"]",
            "es N1 y R03.12 es N2",
        ),
        (
            "variantes = [\"R03.1\", \"R03.31\"]",
            "el reto R03.31 ya sale en",
        ),
    ] {
        Mini::completo()
            .cambia(DISTRITO, ranura, a)
            .dice("error: ", mensaje);
    }
    Mini::completo()
        .cambia(DISTRITO, "concepto = \"C03.1\"", "concepto = \"C03.2\"")
        .dice(
            "ranura 1",
            "es de C03.2 y el concepto principal de R03.1 es C03.1",
        );
    for (a, mensaje) in [
        ("\"borrador\"", "R03.1 no está publicado, y el distrito sí"),
        ("\"retirado\"", "R03.1 está retirado"),
        (
            "\"publicado\"\nplataformas = [\"escritorio\"]",
            "R03.1 no se juega en la web",
        ),
    ] {
        Mini::completo()
            .cambia(&reto("R03.1"), "\"publicado\"", a)
            .dice("ranura 1", mensaje);
    }
}

#[test]
fn la_caja_del_distrito() {
    let montaje = format!("{CAJA}/J03m-prueba.toml");
    let escribir = format!("{CAJA}/J03-prueba.toml");
    for (ruta, de, a, mensaje) in [
        (
            DISTRITO,
            "\"J03m\"",
            "\"J03x\"",
            "el montaje J03x no está en caja-distrito/",
        ),
        (
            DISTRITO,
            "reto = \"J03\"",
            "reto = \"J04\"",
            "el reto J04 no está en caja-distrito/",
        ),
        (
            &montaje,
            "de = \"J03\"\n",
            "",
            "dice ninguno y distrito.toml dice J03",
        ),
        (&montaje, "vueltas * 2", "2 * vueltas", "letra por letra"),
        (
            &montaje,
            "println!(\"{total}\")",
            "println!(\"Van {total}\")",
            "no tiene el mismo programa que el montaje",
        ),
        (
            &montaje,
            "\"R03.33\"]",
            "\"R03.99\"]",
            "el reto R03.99 no está en los retos de",
        ),
        (
            &montaje,
            "\"R03.33\"]",
            "\"R03.2\"]",
            "R03.2 es de tipo «compila»",
        ),
        (
            &montaje,
            "\"R03.33\"]",
            "\"R03.1\"]",
            "R03.1 ya sale en 03-calle-de-prueba/primera",
        ),
        (&montaje, ", \"R03.33\"]", "]", "hay 2 y son de 3 a 6"),
        (&escribir, "nivel = \"J\"", "nivel = \"N3\"", "nivel"),
    ] {
        Mini::completo()
            .cambia(ruta, de, a)
            .dice("error: ", mensaje);
    }
}

// ---------------------------------------------------------------------------------------------
// Los catálogos y los guiones
// ---------------------------------------------------------------------------------------------

#[test]
fn los_catalogos() {
    let conceptos = "contenido/conceptos.toml";
    let malentendidos = "contenido/malentendidos.toml";
    let libro = "contenido/libro.toml";
    for (ruta, de, a, mensaje) in [
        (
            conceptos,
            "id = \"C03.2\"",
            "id = \"C03.1\"",
            "está repetido",
        ),
        (
            conceptos,
            "[\"C03.1\"]",
            "[\"C03.7\"]",
            "el prerrequisito C03.7 no existe",
        ),
        (
            conceptos,
            "[\"C03.1\"]",
            "[\"C03.2\"]",
            "se piden en círculo: C03.2 → C03.2",
        ),
        (
            conceptos,
            "libro = \"3.3\"",
            "libro = \"8.8\"",
            "la sección 8.8 del Libro",
        ),
        (
            conceptos,
            "\"G03-mover\"",
            "\"G03-no-esta\"",
            "el guion G03-no-esta no existe",
        ),
        (
            conceptos,
            "llave = \"La ventanilla\"",
            "llave = \"Una llave con un nombre larguísimo\"",
            "llave",
        ),
        (
            malentendidos,
            "descripcion = \"Cree que",
            "descripcion = \"No sabe que",
            "empieza por «Cree que»",
        ),
        (
            malentendidos,
            "concepto = \"C03.1\"",
            "concepto = \"C09.9\"",
            "el concepto C09.9 no está",
        ),
        (
            malentendidos,
            "[\"R03.1\", \"R03.3\"]",
            "[\"R03.1\"]",
            "lleva dos retos",
        ),
        (
            malentendidos,
            "[\"R03.1\", \"R03.3\"]",
            "[\"R03.1\", \"R03.99\"]",
            "cita el reto R03.99",
        ),
        (
            malentendidos,
            "[\"R03.1\", \"R03.3\"]",
            "[\"R03.1\", \"R03.1\"]",
            "cita dos veces el reto R03.1",
        ),
        (
            malentendidos,
            "[\"R03.1\", \"R03.3\"]",
            "[\"R03.1\", \"J03m\"]",
            "J03m, que es de los que no salen al repasar",
        ),
        (
            malentendidos,
            "cuaderno = \"Ningún reto lo cita.\"",
            "cuaderno = \"Ningún reto lo cita.\"\ncontraste = [\"R03.1\", \"R03.3\"]",
            "R03.1, que no está en las ruedas de C03.2",
        ),
        (
            libro,
            "https://book.rustlang-es.org/",
            "https://ejemplo.test/",
            "tiene que empezar por",
        ),
        (
            libro,
            "#:schema esquema/libro.schema.json",
            "# sin esquema",
            "la primera línea tiene que ser",
        ),
    ] {
        Mini::completo().cambia(ruta, de, a).dice(ruta, mensaje);
    }
    // La blindada es opcional: el contraste no puede depender de haberla abierto.
    Mini::completo()
        .cambia(DISTRITO, "clase = \"obligatoria\"", "clase = \"blindada\"")
        .dice(malentendidos, "R03.1, que no está en las ruedas de C03.1");
    Mini::completo()
        .sin(malentendidos)
        .dice(malentendidos, "falta este catálogo");
}

#[test]
fn lo_que_cita_un_reto() {
    for (id, de, a, mensaje) in [
        (
            "R03.1",
            "[\"C03.1\"]",
            "[\"C03.1\", \"C01.1\"]",
            "el concepto C01.1 no está",
        ),
        (
            "R03.1",
            "libro = \"3.3\"",
            "libro = \"7.7\"",
            "la sección 7.7 del Libro",
        ),
        (
            "R03.1",
            "\"doblar-es-sumar\"",
            "\"no-esta\"",
            "el malentendido «no-esta»",
        ),
        (
            "R03.41",
            "\"G03-mover\"",
            "\"G03-otro\"",
            "el guion G03-otro no existe",
        ),
        (
            "R03.41",
            "String::from(\"oro\")",
            "String::from(\"plata\")",
            "letra por letra",
        ),
        (
            "R03.41",
            "variable = \"botin\"",
            "variable = \"maleta\"",
            "no hay ningún «mover» de `maleta`",
        ),
        (
            "R03.41",
            "lineas = [3]",
            "lineas = [3], paso_guion = 40",
            "no hay paso 40",
        ),
    ] {
        Mini::completo()
            .cambia(&reto(id), de, a)
            .dice("error: ", mensaje);
    }
}

#[test]
fn los_guiones() {
    for (de, a, mensaje) in [
        (
            "id = \"G03-mover\"",
            "id = \"G03-otro\"",
            "el archivo se tiene que llamar «G03-otro.toml»",
        ),
        (
            "id = \"G03-mover\"",
            "id = \"G04-mover\"",
            "es del capítulo 4",
        ),
        (
            "linea = 5 }] }",
            "linea = 4 }] }",
            "según sus pasos, da E0382 en la línea 5",
        ),
        ("op = \"mover\"", "op = \"volar\"", "volar"),
    ] {
        Mini::completo().cambia(GUION, de, a).dice(GUION, mensaje);
    }
}

#[test]
fn los_textos_de_las_laminas() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let terminos = textos::cargar_terminos(&repo.join("contenido/terminos-prohibidos.toml"));
    let terminos = terminos.unwrap();
    let mini = Mini::completo()
        .cambia(GUION, "`maleta` se puede leer.", "El perito lee `maleta`.")
        .con(MINIJUEGO, &FURGON.replace("al mostrador", "al perito"));
    let validado = mini.validado();
    let mut problemas = Problemas::default();
    laminas::validar(&validado.contenido, &terminos, &mut problemas);
    let lista: Vec<String> = problemas.lista.iter().map(|p| p.to_string()).collect();
    assert_eq!(lista.len(), 2, "{lista:#?}");
    assert!(lista[0].contains("[[paso]] 4.narracion"), "{lista:#?}");
    assert!(lista[1].contains("enunciado"), "{lista:#?}");

    // Las láminas pintan el texto tal cual, con código pero sin negritas.
    Mini::completo()
        .cambia(GUION, "Empieza `main`.", "Empieza **main**.")
        .dice("G03-mover.toml", "las láminas no tienen negritas");
    Mini::completo()
        .cambia(GUION, "Empieza `main`.", "Empieza *main*.")
        .dice("G03-mover.toml", "ni cursivas");
}

/// Con «Lectura fácil», las narraciones y las fichas del Escribano salen tal cual: sus frases ya son cortas.
#[test]
fn las_narraciones_y_las_fichas_no_tienen_frases_largas() {
    let largo = format!("{}.", ["pa"; 21].join(" "));
    // El código cuenta como una palabra.
    let justo = format!("{} `let mut a = 1 + 2;`.", ["pa"; 19].join(" "));
    let con = |ruta: &str, de: &str, texto: &str| {
        let mini = Mini::completo().con(ERRORES, ERRORES_RUSTC);
        mini.cambia(ruta, de, texto)
    };
    for (ruta, de, donde) in [
        (GUION, "Empieza `main`.", "narracion"),
        (ERRORES, "No se cambia dos veces.", "[[error]] E0384"),
        (ERRORES, "Aquí se fue la llave.", "[[error]] E0382"),
        (ERRORES, "Escribe `mut`.", "[[error]] E0384"),
        (ERRORES, "Haz una copia.", "[comunes]"),
    ] {
        con(ruta, de, &largo).dice(donde, "tiene 21 palabras (máximo 20)");
        let lista = con(ruta, de, &justo).validado().mensajes();
        assert!(!lista.iter().any(|m| m.contains("pártela")), "{lista:#?}");
    }
}

#[test]
fn dos_retos_no_se_llaman_igual() {
    // La caja del distrito y su montaje, `J03` y `J03m`, sí: es la misma.
    let lista = Mini::completo().validado().mensajes();
    let repetidos = lista.iter().filter(|m| m.contains("ya es el de"));
    assert_eq!(repetidos.count(), 0, "{lista:#?}");
    Mini::completo()
        .cambia(&reto("R03.7"), "La prueba R03.7", "la prueba R03.2")
        .dice("R03.7-prueba.toml: titulo", "ya es el de R03.2");
}

#[test]
fn los_minijuegos() {
    let con = |de: &str, a: &str| {
        Mini::completo()
            .con(MINIJUEGO, FURGON)
            .cambia(MINIJUEGO, de, a)
    };
    con("id = \"M1-prueba\"", "id = \"M1-otro\"")
        .dice(MINIJUEGO, "el archivo se tiene que llamar «M1-otro.toml»");
    con("dentro = true", "dentro = false")
        .dice(MINIJUEGO, "algo para el mostrador y algo para la consigna");
    con("tipo = \"furgon\"", "tipo = \"camion\"").dice(MINIJUEGO, "camion");

    // En el plan del Jefe se pide como una lámina, pero sin pasos.
    let en_el_plan = |visual: &str| {
        Mini::completo()
            .con(MINIJUEGO, FURGON)
            .cambia(PLAN, "G03-mover paso=2", visual)
    };
    let plan = plan_de(en_el_plan("M1-prueba"));
    assert!(matches!(
        &plan.pantallas[1].bloques[0],
        BloquePlan::Lamina { guion, paso: None } if guion == "M1-prueba"
    ));
    en_el_plan("M1-prueba paso=2").dice("plan.md", "M1-prueba es un minijuego: no tiene pasos");
    en_el_plan("M2-prueba").dice("plan.md", "el guion M2-prueba no existe");

    // Y llega entero al JSON de su distrito.
    let archivos = con("furgon", "furgon").validado().json(Perfil::Publicacion);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    let laminas: Laminas = catalogo.cargar_json(&archivos[1].texto).unwrap();
    assert_eq!(
        laminas.minijuegos,
        [memoria::leer_minijuego(FURGON).unwrap()]
    );
}

/// `--verificar` compila también las láminas: un dibujo que no dice la verdad no pasa.
#[test]
fn las_laminas_se_contrastan_con_rustc() {
    let Some(entorno) = con_rustc() else {
        return;
    };
    let clonar = GUION.replace("mover", "clonar");
    let revisar = |mini: Mini| -> Vec<String> {
        let validado = mini.validado();
        let mut problemas = Problemas::default();
        let hechas = laminas::verificar(&validado.contenido, &entorno, 3, &mut problemas);
        assert_eq!((hechas.guiones, hechas.minijuegos), (2, 1));
        problemas.lista.iter().map(|p| p.to_string()).collect()
    };
    let bueno = || {
        Mini::completo()
            .con(&clonar, GUION_CLONAR)
            .con(MINIJUEGO, FURGON)
    };
    assert_eq!(revisar(bueno()), Vec::<String>::new());

    // El dibujo cuadra consigo mismo, pero el programa hace otra cosa.
    let miente = bueno()
        .cambia(
            &clonar,
            "println!(\"{botin} y {copia}\")",
            "println!(\"{botin} o {copia}\")",
        )
        .cambia(MINIJUEGO, "tipo = \"i32\"", "tipo = \"bool\"");
    let lista = revisar(miente);
    assert_eq!(lista.len(), 2, "{lista:#?}");
    assert!(lista[0].contains("oro o oro"), "{lista:#?}");
    assert!(lista[1].contains("una jugada no coincide"), "{lista:#?}");
}

#[test]
fn los_archivos_extra() {
    let con = |de: &str, a: &str| {
        Mini::completo()
            .con(&reto("R03.52"), &con_archivo("R03.52", BIBLIOTECA))
            .cambia(&reto("R03.52"), de, a)
    };
    con("src/lib.rs", "src/main.rs").dice("[[archivo]]", "`src/main.rs` es el `codigo`");
    con("src/lib.rs", "../lib.rs").dice("[[archivo]]", "la ruta es `src/<nombre>.rs`");
    con("src/lib.rs", "src/otro.rs").dice("[[archivo]]", "`biblioteca` va solo en `src/lib.rs`");
    con("\"herrumbre\"", "\"Mal Nombre\"").dice("[[archivo]]", "no vale como nombre de biblioteca");

    // `Cargo.toml` acompaña al programa, y solo se enseña. Que al menos sea uno de verdad.
    let manifiesto = |texto: &str| {
        let extra = format!(
            "{}\n[[archivo]]\nruta = \"Cargo.toml\"\ncontenido = '''\n{texto}'''\n",
            MODULO.1
        );
        Mini::completo().con(&reto("R03.52"), &con_archivo("R03.52", (MODULO.0, &extra)))
    };
    const PAQUETE: &str = "[package]\nname = \"golpe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    let compilado = manifiesto(&format!("{PAQUETE}\n[dependencies]\n")).validado();
    assert_eq!(compilado.json(Perfil::Publicacion).len(), 2);
    manifiesto("[package]\nname = golpe\n").dice("[[archivo]] Cargo.toml", "no se puede leer");
    manifiesto(&PAQUETE.replace("edition", "edicion")).dice(
        "[[archivo]] Cargo.toml",
        "en `[package]` falta `edition`, entre comillas",
    );

    // El nombre de la biblioteca llega hasta el núcleo: el taller lo necesita para compilar.
    let archivos = con("herrumbre", "herrumbre")
        .validado()
        .json(Perfil::Publicacion);
    let mut catalogo = Catalogo::desde_json(&archivos[0].texto).unwrap();
    catalogo.cargar_json::<Laminas>(&archivos[1].texto).unwrap();
    let compilado = catalogo.reto(&RetoId("R03.52".into())).unwrap();
    assert_eq!(compilado.archivos[0].ruta, "src/lib.rs");
    assert_eq!(
        compilado.archivos[0].biblioteca.as_deref(),
        Some("herrumbre")
    );
}

// ---------------------------------------------------------------------------------------------
// El contenido inventado
// ---------------------------------------------------------------------------------------------

const CONCEPTOS: &str = r#"#:schema esquema/conceptos.schema.json
[[concepto]]
id = "C03.1"
nombre = "Llamar a una función"
distrito = "03-calle-de-prueba"
libro = "3.3"
llave = "La ventanilla"
guion = "G03-mover"

[[concepto]]
id = "C03.2"
nombre = "Devolver un valor"
distrito = "03-calle-de-prueba"
libro = "3.3"
llave = "El mostrador de salida"
prerrequisitos = ["C03.1"]
"#;

const ERRORES_RUSTC: &str = r#"#:schema esquema/errores-rustc.schema.json
[[comunes.ayudas]]
patron = 'consider cloning'
texto = "Haz una copia."
valoracion = "a_veces"

[[error]]
codigo = "E0382"
titulo = "Usas algo que ya no tienes"
articulo = "Artículo E0382: sin llave no se abre."
libro = "3.3"

[[error.mensajes]]
patron = 'borrow of moved value: `(?P<v>[^`]+)`'
texto = "Se presta `{v}`, pero su llave ya se entregó."

[[error.etiquetas]]
patron = 'value borrowed here after move'
texto = "Se usa aquí."

[[error.etiquetas]]
patron = 'value moved here'
texto = "Aquí se fue la llave."

[[error.arreglos]]
texto = "Préstalo con `&`."
coste = "Ninguno"

[[error]]
codigo = "E0384"
titulo = "Cambias algo que no es `mut`"
articulo = "Artículo E0384: lo cerrado no se toca."
libro = "3.3"

[[error.mensajes]]
patron = 'cannot assign twice'
texto = "No se cambia dos veces."

[[error.arreglos]]
texto = "Escribe `mut`."
coste = "Ninguno"
"#;

const VARIABLE_SIN_USAR: &str = r#"
[[error]]
codigo = "unused_variables"
titulo = "Una variable que no se usa"
articulo = "Norma `unused_variables`: guardar algo y no leerlo nunca."
libro = "3.3"

[[error.mensajes]]
patron = 'unused variable: `(?P<v>[^`]+)`'
texto = "Nadie usa `{v}`."

[[error.arreglos]]
texto = "Úsala."
coste = "Ninguno"
"#;

const MALENTENDIDOS: &str = r#"#:schema esquema/malentendidos.schema.json
[[malentendido]]
id = "doblar-es-sumar"
concepto = "C03.1"
descripcion = "Cree que `* 2` suma dos."
cuaderno = "`* 2` hace el doble: no suma dos."
contraste = ["R03.1", "R03.3"]

[[malentendido]]
id = "imprimir-gasta"
concepto = "C03.1"
descripcion = "Cree que `println!` se queda con lo que imprime."
cuaderno = "`println!` solo mira."

[[malentendido]]
id = "nadie-lo-cita"
concepto = "C03.2"
descripcion = "Cree que alguien lo cita."
cuaderno = "Ningún reto lo cita."
"#;

const LIBRO: &str = r#"#:schema esquema/libro.schema.json
[[seccion]]
id = "3.3"
titulo = "Funciones"
es = "https://book.rustlang-es.org/ch03-03-how-functions-work.html"
en = "https://doc.rust-lang.org/book/ch03-03-how-functions-work.html"
"#;

fn distrito() -> String {
    let cabecera = r#"#:schema ../../esquema/distrito.schema.json
id = "03-calle-de-prueba"
parada = 3
nombre = "Calle de Prueba"
publicado = true
capitulos_libro = ["3.3"]
capitulos_temario = [3]
conceptos = ["C03.1", "C03.2"]
etapa_relacionada = "etapa03_prueba"
plan = "plan.md"
desbloqueo = { tras = [] }
pestillo = "El de prueba"
insignia = "de_prueba"
"#;
    let cajas = [
        caja("primera", "La primera", "hucha", 1),
        caja("segunda", "La segunda", "caja_fuerte", 9),
        caja("tercera", "La tercera", "caja_fuerte", 17),
    ];
    let final_ = "\n[caja_del_distrito]\nreto = \"J03\"\nmontaje = \"J03m\"\n";
    format!("{cabecera}{}{final_}", cajas.concat())
}

/// Una caja de cuatro ranuras y dos variantes, que empieza en el reto `R03.<primero>`.
fn caja(id: &str, nombre: &str, aspecto: &str, primero: u32) -> String {
    let ranuras: String = (primero..primero + 8)
        .step_by(2)
        .map(|n| {
            format!(
                "    {{ concepto = \"C03.1\", nivel = \"{}\", variantes = [\"R03.{n}\", \"R03.{}\"] }},\n",
                nivel_de(n),
                n + 1
            )
        })
        .collect();
    format!(
        "\n[[cajas]]\nid = \"{id}\"\nnombre = \"{nombre}\"\naspecto = \"{aspecto}\"\nclase = \"obligatoria\"\nintercaladas = 0\nranuras = [\n{ranuras}]\n"
    )
}

/// El reparto del canon (d.2): cada caja, más difícil que la anterior.
fn nivel_de(n: u32) -> &'static str {
    match n {
        1..=4 | 9..=10 => "N1",
        5..=8 | 11..=14 | 17..=20 => "N2",
        _ => "N3",
    }
}

fn cabecera(id: &str, tipo: &str, nivel: &str, pregunta: &str) -> String {
    format!(
        r#"#:schema ../../../esquema/reto.schema.json
id = "{id}"
tipo = "{tipo}"
titulo = "La prueba {id}"
nivel = "{nivel}"
conceptos = ["C03.1"]
estado = "publicado"
enunciado = "{pregunta}"
libro = "3.3"
explicacion = "Es una prueba."
pistas = [
    {{ herramienta = "estetoscopio", texto = "Lee despacio." }},
    {{ herramienta = "rayos_x", texto = "Mira aquí.", lineas = [3] }},
    {{ herramienta = "chuleta", texto = "Un caso parecido." }},
]
"#
    )
}

fn de_predecir(n: u32) -> String {
    let cabecera = cabecera(
        &format!("R03.{n}"),
        "predecir_salida",
        nivel_de(n),
        "¿Qué aparece en la pantalla?",
    );
    // En N1 se elige entre varias salidas; después, se escribe.
    let (modo, lista, porque) = match nivel_de(n) {
        "N1" => ("elegir", "candidatas", PORQUE),
        _ => ("escribir", "conocidas", ""),
    };
    format!(
        r#"{cabecera}codigo = '''
fn main() {{
    let vueltas = {n};
    println!("{{}}", vueltas * 2);
}}
'''

[verificacion]
resultado = "compila"
salida = "{}"

[predecir_salida]
modo = "{modo}"

[[predecir_salida.{lista}]]
salida = "{}"
malentendido = "doblar-es-sumar"
feedback = "Es el doble, no dos más."

[[predecir_salida.{lista}]]
salida = "vueltas"
malentendido = "imprimir-gasta"
feedback = "Se imprime el valor, no el nombre."

{porque}"#,
        n * 2,
        n + 2
    )
}

fn de_compila(n: u32) -> String {
    let cabecera = cabecera(
        &format!("R03.{n}"),
        "compila",
        nivel_de(n),
        "¿Compila este programa?",
    );
    format!(
        r#"{cabecera}codigo = '''
fn main() {{
    let vueltas = {n};
    println!("{{vueltas}}");
    println!("{{vueltas}}");
}}
'''

[verificacion]
resultado = "compila"
salida = '''
{n}
{n}
'''

[compila]

[[compila.motivos]]
texto = "`vueltas` se gasta en la línea 3"
malentendido = "imprimir-gasta"
feedback = "`println!` solo mira: no gasta nada."

[[compila.motivos]]
texto = "No puede haber dos `println!` iguales"
malentendido = "imprimir-gasta"
feedback = "Se puede repetir una línea las veces que haga falta."

[[compila.motivos]]
texto = "Falta un `mut`"
malentendido = "imprimir-gasta"
feedback = "Solo hace falta para cambiar `vueltas`, y aquí solo se mira."

[[compila.salidas]]
salida = '''
{n}
{n}
'''
correcta = true

[[compila.salidas]]
salida = "{n}"
malentendido = "imprimir-gasta"
feedback = "`println!` solo mira: se puede imprimir dos veces."
"#
    )
}

const PREDECIR_PLANTILLA: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "PL03.1"
tipo = "predecir_salida"
titulo = "¿Cuántos bytes ocupa?"
nivel = "N2"
conceptos = ["C03.1"]
estado = "publicado"
enunciado = "¿Qué imprime este programa?"
libro = "3.3"
explicacion = "«{{palabra}}» ocupa {{bytes}} bytes."
codigo = '''
fn main() {
    let palabra = String::from("{{palabra}}");
    println!("{}", palabra.len());
}
'''
salida_de = "ejecucion"
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí.", lineas = [2] },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[parametros]
palabra = ["año", "ganzúa", "candado"]
bytes = ["4", "7", "7"]

[verificacion]
resultado = "compila"

[predecir_salida]
modo = "escribir"
"#;

const ORDENAR: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "R03.31"
tipo = "ordenar"
titulo = "Primero, el orden"
nivel = "N1"
conceptos = ["C03.2"]
estado = "publicado"
enunciado = "¿En qué orden van estas líneas?"
libro = "3.3"
explicacion = "La función devuelve lo último que calcula."
codigo = '''
PROGRAMA'''
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí.", lineas = [6] },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[verificacion]
resultado = "compila"
salida = "8"

[ordenar]
fijas = [1, 3, 5, 8]
"#;

const HUECO: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "R03.32"
tipo = "hueco"
titulo = "La cuenta que falta"
nivel = "N2"
conceptos = ["C03.2"]
estado = "publicado"
enunciado = "¿Qué falta para que devuelva el doble?"
libro = "3.3"
explicacion = "La función devuelve lo último que calcula."
codigo = '''
PROGRAMA'''
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí.", lineas = [2] },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[verificacion]
resultado = "compila"
salida = "8"

[hueco]
modo = "escribir"

[[hueco.huecos]]
id = "cuenta"
aceptadas = [{ texto = "vueltas * 2" }, { texto = "2 * vueltas" }]

[[hueco.huecos.incorrectas]]
texto = "vueltas + 2"
malentendido = "doblar-es-sumar"
feedback = "Eso suma dos: da 6."
resultado = "compila"
salida = "6"
"#;

const PREDECIR: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "R03.33"
tipo = "predecir_salida"
titulo = "La prueba final"
nivel = "N2"
conceptos = ["C03.1"]
estado = "publicado"
enunciado = "Escribe lo que aparece en la pantalla:"
libro = "3.3"
explicacion = "Cuatro vueltas, dos veces."
codigo = '''
PROGRAMA'''
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí.", lineas = [6] },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[verificacion]
resultado = "compila"
salida = "8"

[predecir_salida]
modo = "escribir"
"#;

const MONTAJE: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "J03m"
tipo = "montaje"
titulo = "La doble vuelta"
nivel = "J"
conceptos = ["C03.1", "C03.2"]
estado = "publicado"
enunciado = "Monta el programa pieza a pieza:"
libro = "3.3"
explicacion = "Una función y quien la llama."
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí." },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[verificacion]
resultado = "compila"
salida = "8"

[montaje]
de = "J03"
programa = '''
PROGRAMA'''
pasos = ["R03.31", "R03.32", "R03.33"]
invitacion = "En el taller puedes escribirla entera."
"#;

const ESCRIBIR: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "J03"
tipo = "escribir"
titulo = "La doble vuelta"
nivel = "J"
conceptos = ["C03.1", "C03.2"]
estado = "publicado"
enunciado = "Escribe la función `abrir`:"
libro = "3.3"
explicacion = "Una función y quien la llama."
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí." },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[verificacion]
resultado = "pruebas_pasan"

[escribir]
forma = "funciones"
firmas = ["fn abrir(vueltas: u32) -> u32"]
plantilla = '''
fn abrir(vueltas: u32) -> u32 {
    todo!()
}
'''
solucion = '''
fn abrir(vueltas: u32) -> u32 {
    vueltas * 2
}
'''
montaje = "J03m"

[[escribir.pruebas]]
nombre = "Cuatro vueltas son ocho"
visible = true
codigo = "comparar(abrir(4), 8);"

[[escribir.pruebas]]
nombre = "Una vuelta son dos"
visible = true
codigo = "comparar(abrir(1), 2);"

[[escribir.pruebas]]
nombre = "Sin vueltas no hay nada"
visible = false
codigo = "comparar(abrir(0), 0);"

[[escribir.pruebas]]
nombre = "Muchas vueltas"
visible = false
codigo = "comparar(abrir(1000), 2000);"

[[escribir.impostores]]
nombre = "se queda corta con muchas vueltas"
codigo = "fn abrir(vueltas: u32) -> u32 { vueltas + 2 }"
"#;

/// Lo que cambia en un reto de escribir un programa entero, con otro archivo y con lo que ve.
const ESCRIBIR_PROGRAMA: &str = r#"
[verificacion]
resultado = "pruebas_pasan"

[[archivo]]
ruta = "src/botin.rs"
plantilla = '''
pub fn contar(lista: &str) -> usize {
    todo!()
}
'''
contenido = '''
pub fn contar(lista: &str) -> usize {
    lista.lines().count()
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn dos_lineas_son_dos() {
        assert_eq!(super::contar("oro\nplata"), 2);
    }
}
'''

[escribir]
forma = "programa"
archivos_libres = true
pruebas_propias = 1
tiempo_por_prueba_ms = 1500
plantilla = '''
mod botin;

fn main() {
    println!("{}", botin::contar(""));
}
'''
solucion = '''
mod botin;

fn main() {
    if std::env::args().count() > 1 {
        std::process::exit(2);
    }
    match std::fs::read_to_string("botin.txt") {
        Ok(lista) => println!("{}", botin::contar(&lista)),
        Err(_) => std::process::exit(2),
    }
}
'''

[escribir.capacidades]
archivos = { "botin.txt" = "oro\nplata\n" }
entorno = { "BANDA" = "Tuerto" }

[[escribir.pruebas]]
nombre = "Cuenta el botín"
visible = true
salida = "2"

[[escribir.pruebas]]
nombre = "Cuenta otro botín"
visible = true
archivos = { "botin.txt" = "oro\n" }
entorno = { "NOCHE" = "1" }
salida = "1"

[[escribir.pruebas]]
nombre = "Nada de nada"
visible = false
archivos = { "botin.txt" = "" }
salida = "0"

[[escribir.pruebas]]
nombre = "Avisa si algo va mal"
visible = false
argumentos = ["--otra"]
codigo_de_salida = 2

[[escribir.impostores]]
nombre = "cuenta una de más"
codigo = "pub fn contar(lista: &str) -> usize { lista.lines().count() + 1 }"
"#;

/// Un programa entero sin archivos ni variables: se prueba también en la terminal.
const ESCRIBIR_BITS: &str = r#"
[verificacion]
resultado = "pruebas_pasan"

[escribir]
forma = "programa"
plantilla = '''
fn main() {
    todo!()
}
'''
solucion = '''
fn main() {
    println!("{}", 40 + 2);
}
'''

[[escribir.pruebas]]
nombre = "Cuarenta y dos"
visible = true
salida = "42"

[[escribir.pruebas]]
nombre = "Otra vez cuarenta y dos"
visible = true
salida = "42"

[[escribir.pruebas]]
nombre = "Con argumentos, igual"
visible = false
argumentos = ["--otra"]
salida = "42"

[[escribir.pruebas]]
nombre = "Con dos, también"
visible = false
argumentos = ["--otra", "--mas"]
salida = "42"

[[escribir.impostores]]
nombre = "se equivoca con argumentos"
codigo = "fn main() { println!(\"{}\", 41 + u8::from(std::env::args().count() == 1)); }"
"#;

const ENCARGO: &str = r#"plataformas = ["escritorio"]

[encargo]
etapa = "etapa03_prueba"
validacion = "salida_contiene"
texto = "¡Aviso!"
entrada = "50\n"
"#;

const SENALAR: &str = r#"#:schema ../../../esquema/reto.schema.json
id = "R03.41"
tipo = "senalar"
titulo = "Señala la línea"
nivel = "N2"
conceptos = ["C03.1"]
estado = "publicado"
enunciado = "¿En qué línea entrega `botin` su llave?"
libro = "3.3"
explicacion = "Al asignarlo a `maleta`."
guion = "G03-mover"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
'''
pistas = [
    { herramienta = "estetoscopio", texto = "Lee despacio." },
    { herramienta = "rayos_x", texto = "Mira aquí.", lineas = [3] },
    { herramienta = "chuleta", texto = "Un caso parecido." },
]

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 5 }]

[senalar]
pregunta = "La línea en la que `botin` entrega su llave"
de_guion = { evento = "mover", variable = "botin" }

PORQUE"#;

/// La pregunta del porqué, que llevan los retos de elegir.
const PORQUE: &str = r#"[porque]
razones = [
    { texto = "Es lo que hace esa línea", correcta = true },
    { texto = "Imprimirlo se queda con él", malentendido = "imprimir-gasta" },
    { texto = "Se hace el doble de grande", malentendido = "doblar-es-sumar" },
]
"#;

const ARREGLAR: &str = r#"codigo = '''
fn guardar(maletin: @@firma:String@@) {
    println!("{maletin}");
}

fn main() {
    let botin = String::from("oro");
    guardar(@@llamada:botin@@);
    println!("{botin}");
}
'''

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 8 }]

[arreglar]
modo = "editar"
salida_esperada = "oro\noro\n"
prohibido = ["unsafe"]

[[arreglar.arreglos]]
zonas = { firma = "String", llamada = "botin.clone()" }
nota = "Gasta otra taquilla."

[[arreglar.arreglos]]
zonas = { firma = "&str", llamada = "&botin" }
recomendado = true
nota = "La firma más útil."

[[arreglar.incorrectos]]
zonas = { firma = "&String", llamada = "botin" }
malentendido = "imprimir-gasta"
feedback = "La llamada sigue entregando la llave."
"#;

const ENCONTRAR_BUG: &str = r#"codigo = '''
fn main() {
    let vueltas = 4;
    println!("{}", vueltas + 2);
}
'''

[verificacion]
resultado = "compila"
salida = "6"

[encontrar_bug]
salida_esperada = "8"
lineas_culpables = [3]
modo_arreglo = "escribir"
arreglos = [{ linea = 3, texto = "    println!(\"{}\", vueltas * 2);" }]

[[encontrar_bug.arreglos_incorrectos]]
linea = 3
texto = "    println!(\"{}\", vueltas * 3);"
malentendido = "doblar-es-sumar"
feedback = "Eso hace el triple."

[[encontrar_bug.lineas_tentadoras]]
linea = 2
malentendido = "doblar-es-sumar"
feedback = "El 4 está bien: falla la cuenta."
"#;

const COMPLETAR_MATCH: &str = r#"codigo = '''
fn main() {
    let doble = match 1 {
        @@uno@@ => 2,
        @@resto@@ => 0,
    };
    println!("{doble}");
}
'''

[verificacion]
resultado = "compila"
salida = "2"

[completar_match]
modo = "paleta"
paleta = ["_", "1", "2"]
brazos = [
    { id = "uno", aceptadas = ["1"] },
    { id = "resto", aceptadas = ["_"] },
]

[[completar_match.fichas]]
texto = "2"
malentendido = "doblar-es-sumar"
feedback = "Ese es el resultado, no lo que llega."
"#;

const TRAZA: &str = r#"guion = "G03-clonar"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let copia = botin.clone();
    println!("{botin} y {copia}");
}
'''

[traza]
columnas = ["botin", "copia"]
lineas = [2, 3, 5]
vocabulario = "propiedad"
"#;

const ESCRIBIR_CON_RED: &str = r#"
[verificacion]
resultado = "compila"
salida = "8"

[escribir]
forma = "programa"
red = true
nombres = ["total"]
aceptados = [
'''
fn main() {
    let total = 8;
    println!("{total}");
}
''',
'''
fn main() {
    let total = 4 + 4;
    println!("{total}");
}
''',
]
"#;

const FURGON: &str = r#"id = "M1-prueba"
titulo = "La carga"
enunciado = "Lo que ocupa siempre lo mismo va al mostrador."
explicacion = "La llave viaja; las letras, no."

[juego]
tipo = "furgon"
cargas = [
    { texto = "el número", variable = "cajas", tipo = "i32", valor = { entero = 12 } },
    { texto = "las letras", variable = "mote", tipo = "String", valor = { texto = "Tuerto" }, dentro = true },
]
"#;

const GUION_CLONAR: &str = r#"id = "G03-clonar"
titulo = "Clonar un String"
escena = "memoria"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let copia = botin.clone();
    println!("{botin} y {copia}");
}
'''
sonda = '''
struct Testigo(&'static str);
impl Drop for Testigo {
    fn drop(&mut self) {
        println!("vaciada: {}", self.0);
    }
}
fn main() {
    let _botin = Testigo("botin");
    let _copia = Testigo("copia");
}
'''
resultado = { tipo = "compila", salida = "oro y oro" }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "Empieza `main`."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }]
narracion = "`botin` tiene la llave."

[[paso]]
linea = 3
ops = [{ op = "clonar", de = "botin", a = "copia" }]
narracion = "`copia` tiene la suya."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "botin" }, { op = "usar", variable = "copia" }, { op = "imprimir", texto = "oro y oro" }]
narracion = "Las dos se leen."

[[paso]]
linea = 5
ops = [{ op = "cerrar_ambito" }]
narracion = "Se vacían las dos taquillas."
"#;

const GUION_MOVER: &str = r#"id = "G03-mover"
titulo = "Mover un String"
escena = "memoria"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0382", linea = 5 }] }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "Empieza `main`."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }]
narracion = "`botin` tiene la llave."

[[paso]]
linea = 3
ops = [{ op = "mover", de = "botin", a = "maleta" }]
narracion = "`botin` entrega la llave a `maleta`."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "maleta" }]
narracion = "`maleta` se puede leer."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "botin" }]
narracion = "`botin` ya no tiene la llave."
"#;

/// Un reto de predecir cuyo programa usa otro archivo.
fn con_archivo(id: &str, (codigo, archivo): (&str, &str)) -> String {
    let cabecera = cabecera(
        id,
        "predecir_salida",
        "N2",
        "Escribe lo que aparece en la pantalla:",
    );
    format!(
        "{cabecera}codigo = '''\n{codigo}'''\n\n{archivo}\n[verificacion]\nresultado = \"compila\"\nsalida = \"7\"\n\n[predecir_salida]\nmodo = \"escribir\"\n"
    )
}

const MODULO: (&str, &str) = (
    r#"mod caja;

fn main() {
    println!("{}", caja::combinacion());
}
"#,
    r#"[[archivo]]
ruta = "src/caja.rs"
contenido = '''
pub fn combinacion() -> u32 {
    7
}
'''
"#,
);

const BIBLIOTECA: (&str, &str) = (
    r#"use herrumbre::combinacion;

fn main() {
    println!("{}", combinacion());
}
"#,
    r#"[[archivo]]
ruta = "src/lib.rs"
biblioteca = "herrumbre"
contenido = '''
pub fn combinacion() -> u32 {
    7
}
'''
"#,
);
