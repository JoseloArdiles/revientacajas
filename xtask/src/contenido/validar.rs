//! Fases 2 a 5 (6.8.2), sin `rustc`: campos, longitudes, código, pistas, `[porque]` y términos
//! prohibidos de cada reto. Lo que el esquema JSON no puede expresar se comprueba aquí; lo que un
//! archivo cita de otro, en [`super::referencias`].

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use regex::Regex;

use nucleo::Parada;
use nucleo::contenido::Salida;

use super::codigo::{self, Marcador};
use super::distrito::DistritoFuente;
use super::ensayos;
use super::fuente::*;
use super::leer::{Contenido, RetoLeido};
use super::salida::{en_una_linea, misma_salida};
use super::textos::{self, TerminoProhibido};
use super::{
    Problemas, catalogos, coleccion, distrito, escena, laminas, plan, referencias, taller,
};

/// El último capítulo del temario.
const ULTIMO_CAPITULO: u32 = 16;

/// Máximo parecido entre la chuleta y el reto (6.6.6): «parecido, no igual».
pub const PARECIDO_MAXIMO_CHULETA: f64 = 0.8;

/// Valida todo el contenido leído. `repo` es la raíz del repositorio: ahí están las etapas del juego
/// de terminal que citan los distritos y los encargos.
pub fn validar(
    contenido: &Contenido,
    repo: &Path,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    catalogos::validar(&contenido.catalogos, terminos, problemas);
    let mut vistos: HashMap<&str, &str> = HashMap::new();
    for distrito in &contenido.distritos {
        distrito::validar(distrito, terminos, problemas);
        for reto in &distrito.retos {
            if let Some(anterior) = vistos.insert(&reto.fuente.id, &reto.ruta) {
                problemas.error(
                    &reto.ruta,
                    "id",
                    format!(
                        "el identificador {} ya lo usa {anterior}: cada reto tiene el suyo",
                        reto.fuente.id
                    ),
                );
            }
            validar_reto(reto, &distrito.fuente, terminos, problemas);
        }
    }
    coleccion::validar(contenido, terminos, problemas);
    laminas::validar(contenido, terminos, problemas);
    plan::validar(contenido, terminos, problemas);
    escena::validar(contenido, terminos, problemas);
    referencias::validar(contenido, repo, problemas);
}

/// Valida un reto suelto. Público para las pruebas.
pub fn validar_reto(
    reto: &RetoLeido,
    distrito: &DistritoFuente,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let f = &reto.fuente;
    let ruta = reto.ruta.as_str();

    // --- Identificador, archivo y capítulo ---
    let id = reto.variante.as_ref().map_or(&f.id, |v| &v.plantilla);
    let en_el_banco = distrito.parada == Parada::Banco;
    let carpeta = match (&reto.variante, reto.de_la_caja) {
        (Some(_), _) => "PL",
        (None, _) if en_el_banco => "PF",
        (None, true) => "J",
        (None, false) => "R",
    };
    if !coincide(PATRON_RETO, &f.id) {
        problemas.error(
            ruta,
            "id",
            format!(
                "«{id}» no tiene el formato de un reto: R, dos cifras del capítulo, punto y número (R05.51), J05 y J05m en la caja del distrito, PF1, PF1m y PF1.2 en el Banco Central, o PL05.1 en las plantillas"
            ),
        );
    } else if f.id.trim_end_matches(|c: char| !c.is_ascii_uppercase()) != carpeta {
        problemas.error(
            ruta,
            "id",
            "los retos R van en retos/, los J en caja-distrito/, los PL en plantillas/ y los PF en el Banco Central: muévelo o cámbiale el identificador",
        );
    } else if carpeta == "PF" && f.id.contains('.') == reto.de_la_caja {
        let mensaje = "una fase (PF1, PF1m) va en caja-distrito/, y sus pasos (PF1.2), en retos/";
        problemas.error(ruta, "id", mensaje);
    }
    if reto.variante.is_none() && (f.parametros.is_some() || f.combinar || f.salida_de.is_some()) {
        let mensaje = "sobra: `[parametros]`, `combinar` y `salida_de` son solo de las plantillas";
        problemas.error(ruta, "[parametros]", mensaje);
    }
    if (f.nivel == Nivel::J) != reto.de_la_caja {
        problemas.error(
            ruta,
            "nivel",
            "`J` es solo, y siempre, el nivel de los retos de caja-distrito/",
        );
    }
    let esperado = format!("{id}-");
    let slug = reto
        .archivo
        .strip_prefix(&esperado)
        .and_then(|r| r.strip_suffix(".toml"));
    match slug {
        Some(slug) if coincide(PATRON_SLUG, slug) => {}
        _ => problemas.error(
            ruta,
            "",
            format!("el nombre del archivo tiene que ser «{id}-un-nombre-sin-tildes.toml»"),
        ),
    }
    let capitulo = referencias::capitulo_de(&f.id);
    if let Some(capitulo) = capitulo
        && !distrito.capitulos_temario.contains(&capitulo)
    {
        problemas.error(
            ruta,
            "id",
            format!(
                "{id} es del capítulo {capitulo} del temario, pero {} cubre {:?}: muévelo a su distrito o cambia el número",
                distrito.id, distrito.capitulos_temario
            ),
        );
    }
    // El Banco Central es el proyecto final: ya se ha dado todo.
    let capitulo = capitulo.unwrap_or(if en_el_banco { ULTIMO_CAPITULO } else { 0 });

    // --- Cabecera ---
    textos::corto(&f.titulo, 48, ruta, "titulo", problemas);
    if f.titulo.chars().count() < 3 {
        problemas.error(ruta, "titulo", "es demasiado corto (mínimo 3 caracteres)");
    }
    if f.titulo.ends_with('.') {
        problemas.error(ruta, "titulo", "sin punto final: es un título");
    }
    if f.conceptos.is_empty() || f.conceptos.len() > 3 {
        problemas.error(
            ruta,
            "conceptos",
            "de 1 a 3 llaves; la primera es la principal",
        );
    }
    let mut conceptos_vistos = BTreeSet::new();
    for concepto in &f.conceptos {
        if !coincide(PATRON_CONCEPTO, concepto) {
            problemas.error(
                ruta,
                "conceptos",
                format!("«{concepto}» no es una llave: formato C05.4"),
            );
        }
        if !conceptos_vistos.insert(concepto) {
            problemas.error(ruta, "conceptos", format!("«{concepto}» está repetida"));
        }
    }
    if let Some(plataformas) = &f.plataformas {
        let solo_escritorio = plataformas == &[Plataforma::Escritorio];
        let red = f.escribir.as_ref().is_some_and(|e| e.red);
        if f.tipo == TipoReto::Encargo && !solo_escritorio {
            problemas.error(ruta, "plataformas", "un encargo es solo de escritorio");
        }
        if f.tipo == TipoReto::Escribir && !red && !solo_escritorio {
            problemas.error(
                ruta,
                "plataformas",
                "escribir es solo de escritorio, salvo «con red» (`[escribir] red = true`)",
            );
        }
        if plataformas.is_empty() {
            problemas.error(ruta, "plataformas", "si se escribe, no puede estar vacía");
        }
    } else if matches!(f.tipo, TipoReto::Encargo) {
        problemas.error(
            ruta,
            "plataformas",
            "un encargo necesita `plataformas = [\"escritorio\"]`",
        );
    }
    if f.revision == 0 {
        problemas.error(ruta, "revision", "empieza en 1");
    }
    for etiqueta in &f.etiquetas {
        if !coincide(PATRON_SLUG, etiqueta) {
            problemas.error(
                ruta,
                "etiquetas",
                format!("«{etiqueta}»: minúsculas y guiones, sin tildes (option-sin-unwrap)"),
            );
        }
    }
    validar_enunciado(&f.enunciado, f.tipo, ruta, "enunciado", problemas);
    validar_facil(f, ruta, problemas);
    if !coincide(PATRON_LIBRO, &f.libro) {
        problemas.error(
            ruta,
            "libro",
            format!("«{}» no es una sección del Libro: formato 4.1", f.libro),
        );
    }
    textos::largo(&f.explicacion, 900, ruta, "explicacion", problemas);
    if let Some(guion) = &f.guion
        && !coincide(PATRON_GUION, guion)
    {
        problemas.error(
            ruta,
            "guion",
            format!("«{guion}» no es un guion: formato G05-mover-string"),
        );
    }
    validar_archivos(f, ruta, problemas);

    // --- La tabla del tipo, y ninguna otra ---
    let presentes = tablas_presentes(f);
    if !presentes.contains(&f.tipo) {
        problemas.error(
            ruta,
            "tipo",
            format!(
                "el reto es de tipo «{0}» y falta su tabla [{0}]",
                f.tipo.nombre()
            ),
        );
    }
    for otra in presentes.iter().filter(|t| **t != f.tipo) {
        problemas.error(
            ruta,
            format!("[{}]", otra.nombre()),
            format!(
                "sobra esta tabla: el reto es de tipo «{}». Cada reto lleva solo la tabla de su tipo",
                f.tipo.nombre()
            ),
        );
    }

    // --- Código ---
    let marcadores = match &f.codigo {
        Some(codigo) => match codigo::marcadores(codigo) {
            Ok(lista) => lista,
            Err(mensaje) => {
                problemas.error(ruta, "codigo", mensaje);
                Vec::new()
            }
        },
        None => Vec::new(),
    };
    match (f.tipo.pide_codigo(), &f.codigo) {
        (Some(true), None) => {
            problemas.error(
                ruta,
                "codigo",
                format!(
                    "falta: un reto de tipo «{}» lleva su programa",
                    f.tipo.nombre()
                ),
            );
        }
        (Some(false), Some(_)) => {
            problemas.error(
                ruta,
                "codigo",
                format!(
                    "sobra: un reto de tipo «{}» no lleva código en la cabecera",
                    f.tipo.nombre()
                ),
            );
        }
        _ => {}
    }
    let usa_marcadores = matches!(
        f.tipo,
        TipoReto::Hueco | TipoReto::Arreglar | TipoReto::CompletarMatch
    );
    if !usa_marcadores && !marcadores.is_empty() {
        problemas.error(
            ruta,
            "codigo",
            format!(
                "los marcadores @@...@@ solo se usan en hueco, arreglar y completar_match; este reto es de tipo «{}»",
                f.tipo.nombre()
            ),
        );
    }
    let canonico = match codigo_canonico(f) {
        Ok(canonico) => canonico,
        Err(mensaje) => {
            problemas.error(ruta, "codigo", mensaje);
            None
        }
    };
    let es_caja = f.nivel == Nivel::J || reto.es_paso;
    let maximo = match f.id.starts_with("PF") {
        true => codigo::LINEAS_DE_UNA_FASE,
        false => {
            codigo::lineas_maximas(capitulo, es_caja).max(if elige_firmas(f) { 30 } else { 0 })
        }
    };
    if let Some(canonico) = &canonico {
        codigo::revisar(canonico, maximo, ruta, "codigo", problemas);
    }
    let lineas: Vec<&str> = canonico.as_deref().unwrap_or("").lines().collect();
    let linea_valida = |n: u32| -> Result<(), String> {
        if lineas.is_empty() {
            return Err("el reto no tiene código".into());
        }
        match lineas.get((n as usize).wrapping_sub(1)) {
            None => Err(format!(
                "la línea {n} no existe: el código tiene {} líneas",
                lineas.len()
            )),
            Some(l) if l.trim().is_empty() => Err(format!("la línea {n} está vacía")),
            Some(_) => Ok(()),
        }
    };

    // --- [verificacion] ---
    match (f.tipo.pide_verificacion(), &f.verificacion) {
        (Some(true), None) => problemas.error(
            ruta,
            "[verificacion]",
            "falta: dice lo que contestará rustc (resultado, errores, salida...)",
        ),
        (Some(false), Some(_)) => problemas.error(
            ruta,
            "[verificacion]",
            format!(
                "sobra: un reto de tipo «{}» no la lleva (se genera o se hereda)",
                f.tipo.nombre()
            ),
        ),
        _ => {}
    }
    if let Some(v) = &f.verificacion {
        validar_verificacion(v, f, &linea_valida, ruta, problemas);
    }

    // --- [[pistas]] ---
    validar_pistas(
        f,
        canonico.as_deref(),
        capitulo,
        &linea_valida,
        ruta,
        problemas,
    );

    // --- [escribano] ---
    for anotacion in f.escribano.iter().flat_map(|e| &e.anotaciones) {
        let campo = "[escribano].anotaciones";
        textos::en_linea(&anotacion.texto, 120, ruta, campo, problemas);
        if let Err(mensaje) = linea_valida(anotacion.linea) {
            problemas.error(ruta, campo, mensaje);
        }
    }

    // --- [porque] ---
    let de_elegir = f.tipo.es_de_elegir()
        || f.predecir_salida
            .as_ref()
            .is_some_and(|p| p.modo == ModoSalida::Elegir);
    match (&f.porque, de_elegir) {
        (None, true) => problemas.error(
            ruta,
            "[porque]",
            "falta: los retos de elegir llevan la pregunta del porqué (tres razones, una correcta)",
        ),
        (Some(_), false) => problemas.error(
            ruta,
            "[porque]",
            format!(
                "sobra: la pregunta del porqué solo sale en los retos de elegir; en «{}» nunca se hace",
                f.tipo.nombre()
            ),
        ),
        (Some(porque), true) => validar_porque(porque, ruta, problemas),
        (None, false) => {}
    }

    // --- Lo propio de cada tipo ---
    let v = f.verificacion.as_ref();
    if let Some(t) = &f.opcion_multiple {
        validar_opcion_multiple(t, ruta, problemas);
    }
    if let Some(t) = &f.predecir_salida {
        validar_predecir(t, f.nivel, v, ruta, problemas);
    }
    if let Some(t) = &f.compila {
        validar_compila(t, v, ruta, problemas);
    }
    if let Some(t) = &f.hueco {
        validar_hueco(t, &marcadores, ruta, problemas);
    }
    if let Some(t) = &f.ordenar {
        validar_ordenar(t, &lineas, &linea_valida, ruta, problemas);
    }
    if let Some(t) = &f.arreglar {
        validar_arreglar(t, &marcadores, ruta, problemas);
    }
    if let Some(t) = &f.elegir_tipo {
        validar_elegir_tipo(t, f, ruta, problemas);
    }
    if let Some(t) = &f.encontrar_bug {
        validar_bug(t, v, &lineas, &linea_valida, ruta, problemas);
    }
    if let Some(t) = &f.completar_match {
        validar_match(t, &marcadores, ruta, problemas);
    }
    if let Some(t) = &f.senalar {
        if t.lineas.is_empty() == t.de_guion.is_none() {
            problemas.error(
                ruta,
                "[senalar]",
                "lleva `de_guion` o `lineas`, una de las dos",
            );
        }
        if t.de_guion.is_some() && f.guion.is_none() {
            problemas.error(
                ruta,
                "[senalar].de_guion",
                "necesita `guion` en la cabecera",
            );
        }
        if !t.lineas.is_empty() && f.verificacion.is_none() {
            problemas.error(
                ruta,
                "[verificacion]",
                "con líneas declaradas, el código se verifica: falta [verificacion]",
            );
        }
        for linea in &t.lineas {
            if let Err(e) = linea_valida(*linea) {
                problemas.error(ruta, "[senalar].lineas", e);
            }
        }
        textos::en_linea(&t.pregunta, 160, ruta, "[senalar].pregunta", problemas);
    }
    if let Some(t) = &f.leer_ficha {
        for (n, pregunta) in t.preguntas.iter().enumerate() {
            let con_etiqueta = pregunta.tipo == TipoPregunta::LineaDeEtiqueta;
            if con_etiqueta != pregunta.etiqueta.is_some() {
                problemas.error(
                    ruta,
                    format!("[leer_ficha].preguntas[{n}]"),
                    "`etiqueta` va solo, y siempre, en las preguntas `linea_de_etiqueta`",
                );
            }
        }
    }
    if let Some(t) = &f.montaje {
        validar_montaje(t, ruta, problemas);
    }
    if let Some(t) = &f.traza {
        let repetidas: BTreeSet<&String> = t.columnas.iter().collect();
        if t.columnas.is_empty() || t.lineas.is_empty() || repetidas.len() != t.columnas.len() {
            problemas.error(
                ruta,
                "[traza]",
                "hace falta al menos una línea y una variable, sin repetir ninguna variable",
            );
        }
    }
    match &f.escribir {
        Some(t) if t.red => validar_con_red(t, ruta, problemas),
        Some(t) => taller::validar_escribir(f, t, ruta, problemas),
        None => {}
    }
    if let Some(t) = &f.encargo {
        taller::validar_encargo(t, ruta, problemas);
    }

    // --- Términos prohibidos en todo lo que se ve ---
    for (campo, texto) in textos_visibles(f) {
        textos::revisar_terminos(texto, &reto.texto, terminos, ruta, &campo, problemas);
    }
}

fn validar_enunciado(
    texto: &str,
    tipo: TipoReto,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    textos::en_linea(texto, 280, ruta, campo, problemas);
    if !texto.trim_end().ends_with(['?', ':']) {
        let mensaje = "tiene que terminar en «?» o en «:»: es la pregunta del reto";
        problemas.error(ruta, campo, mensaje);
    }
    if tipo == TipoReto::Compila {
        no_delata_el_lado(texto, ruta, campo, problemas);
    }
}

/// Los textos de «Lectura fácil»: lo que se pide a los normales, y lo suyo.
fn validar_facil(f: &RetoFuente, ruta: &str, problemas: &mut Problemas) {
    if let Some(facil) = &f.enunciado_facil {
        let campo = "enunciado_facil";
        validar_enunciado(facil, f.tipo, ruta, campo, problemas);
        textos::facil(facil, &f.enunciado, ruta, campo, problemas);
        // Con él se contesta igual que con el normal.
        for codigo in textos::trozos_de_codigo(&f.enunciado) {
            if !facil.contains(codigo) {
                let mensaje = format!("falta {codigo}, que en el normal sí está");
                problemas.error(ruta, campo, mensaje);
            }
        }
    }
    if let Some(facil) = &f.explicacion_facil {
        let campo = "explicacion_facil";
        textos::largo(facil, 900, ruta, campo, problemas);
        textos::facil(facil, &f.explicacion, ruta, campo, problemas);
    }
    // Los encargos se leen en el taller, y de un montaje solo se ve el título.
    let lleva = f.enunciado_facil.is_some() || f.explicacion_facil.is_some();
    if lleva && matches!(f.tipo, TipoReto::Encargo | TipoReto::Montaje) {
        let mensaje = "un encargo o un montaje no lleva versión fácil: no se enseñaría";
        problemas.error(ruta, "enunciado_facil", mensaje);
    }
}

/// El programa con los marcadores resueltos con la respuesta canónica (o el contenido inicial,
/// en `arreglar`). Es el que se compila para `[verificacion]` y el que miden las reglas del código.
/// El de un montaje es el programa que se monta.
pub fn codigo_canonico(f: &RetoFuente) -> Result<Option<String>, String> {
    if let Some(montaje) = &f.montaje {
        return Ok(Some(montaje.programa.clone()));
    }
    let Some(codigo) = &f.codigo else {
        return Ok(None);
    };
    let mut valores = BTreeMap::new();
    if let Some(hueco) = &f.hueco {
        if hueco.enlazados {
            if let Some(solucion) = hueco.soluciones.first() {
                for (h, valor) in hueco.huecos.iter().zip(&solucion.valores) {
                    valores.insert(h.id.clone(), valor.clone());
                }
            }
        } else {
            for h in &hueco.huecos {
                if let Some(primera) = h.aceptadas.first() {
                    valores.insert(h.id.clone(), primera.texto.clone());
                }
            }
        }
    }
    if let Some(m) = &f.completar_match {
        for brazo in &m.brazos {
            if let Some(primera) = brazo.aceptadas.first() {
                valores.insert(brazo.id.clone(), primera.clone());
            }
        }
    }
    codigo::sustituir(codigo, &valores).map(Some)
}

/// El programa cuando el reto ya está resuelto. Solo cambia en `arreglar`, que empieza por uno que no
/// compila: aquí lleva puesto el arreglo que se enseña primero.
pub fn codigo_resuelto(f: &RetoFuente) -> Result<Option<String>, String> {
    let (Some(arreglar), Some(codigo)) = (&f.arreglar, &f.codigo) else {
        return codigo_canonico(f);
    };
    let recomendado = arreglar.arreglos.iter().find(|a| a.recomendado);
    let zonas = recomendado
        .or(arreglar.arreglos.first())
        .map(|a| &a.zonas)
        .or_else(|| {
            let correcta = arreglar.propuestas.iter().find(|p| p.correcta);
            correcta.map(|p| &p.zonas)
        });
    match zonas {
        Some(zonas) => codigo::sustituir(codigo, zonas).map(Some),
        None => codigo_canonico(f),
    }
}

fn tablas_presentes(f: &RetoFuente) -> Vec<TipoReto> {
    let mut lista = Vec::new();
    let mut si = |presente: bool, tipo: TipoReto| {
        if presente {
            lista.push(tipo);
        }
    };
    si(f.opcion_multiple.is_some(), TipoReto::OpcionMultiple);
    si(f.predecir_salida.is_some(), TipoReto::PredecirSalida);
    si(f.compila.is_some(), TipoReto::Compila);
    si(f.hueco.is_some(), TipoReto::Hueco);
    si(f.ordenar.is_some(), TipoReto::Ordenar);
    si(f.arreglar.is_some(), TipoReto::Arreglar);
    si(f.elegir_tipo.is_some(), TipoReto::ElegirTipo);
    si(f.encontrar_bug.is_some(), TipoReto::EncontrarBug);
    si(f.completar_match.is_some(), TipoReto::CompletarMatch);
    si(f.traza.is_some(), TipoReto::Traza);
    si(f.leer_ficha.is_some(), TipoReto::LeerFicha);
    si(f.senalar.is_some(), TipoReto::Senalar);
    si(f.escribir.is_some(), TipoReto::Escribir);
    si(f.encargo.is_some(), TipoReto::Encargo);
    si(f.montaje.is_some(), TipoReto::Montaje);
    lista
}

/// Los archivos que acompañan a `src/main.rs` (6.6.6).
fn validar_archivos(f: &RetoFuente, ruta: &str, problemas: &mut Problemas) {
    let mut rutas = BTreeSet::new();
    for archivo in &f.archivo {
        let campo = format!("[[archivo]] {}", archivo.ruta);
        if !coincide(PATRON_ARCHIVO, &archivo.ruta) || archivo.ruta == "src/main.rs" {
            problemas.error(
                ruta,
                &campo,
                "la ruta es `src/<nombre>.rs`, en minúsculas y sin subcarpetas, un `<nombre>.txt` que lee el programa o `Cargo.toml`; `src/main.rs` es el `codigo`",
            );
        }
        if !rutas.insert(&archivo.ruta) {
            problemas.error(ruta, &campo, "hay dos archivos con la misma ruta");
        }
        match &archivo.biblioteca {
            Some(_) if archivo.ruta != "src/lib.rs" => {
                problemas.error(ruta, &campo, "`biblioteca` va solo en `src/lib.rs`");
            }
            Some(nombre) if !coincide(PATRON_MARCADOR, nombre) => problemas.error(
                ruta,
                &campo,
                format!("«{nombre}» no vale como nombre de biblioteca: minúsculas, cifras y «_»"),
            ),
            _ => {}
        }
        if archivo.ruta == MANIFIESTO {
            validar_manifiesto(&archivo.contenido, ruta, &campo, problemas);
            continue;
        }
        if archivo.es_de_datos() {
            if archivo.contenido.trim().is_empty() {
                problemas.error(ruta, &campo, "está vacío: el programa no leería nada");
            }
            continue;
        }
        // Si es el de otra fase, ya se ha mirado allí.
        if archivo.de.is_some() {
            continue;
        }
        // Un archivo del proyecto final lleva sus pruebas detrás, y no cuentan.
        let maximo = match f.id.starts_with("PF") {
            true => {
                let sin_ellas = codigo::sin_pruebas(&archivo.contenido).lines().count();
                codigo::LINEAS_DE_UNA_FASE + archivo.contenido.lines().count() - sin_ellas
            }
            false => codigo::lineas_maximas(0, true),
        };
        codigo::revisar(&archivo.contenido, maximo, ruta, &campo, problemas);
    }
    let escribir = f.tipo == TipoReto::Escribir;
    let con_manifiesto = f.archivo.iter().any(|a| a.ruta == MANIFIESTO);
    if con_manifiesto && matches!(f.tipo, TipoReto::Escribir | TipoReto::Encargo) {
        let mensaje = "el taller compila sin Cargo: `Cargo.toml` no va en los retos de escribir";
        problemas.error(ruta, "[[archivo]]", mensaje);
    }
    if escribir && f.archivo.iter().any(ArchivoExtra::es_de_datos) {
        let mensaje = "lo que lee el programa va en `[escribir.capacidades].archivos`";
        problemas.error(ruta, "[[archivo]]", mensaje);
    }
    if !escribir && f.archivo.iter().any(|a| a.plantilla.is_some()) {
        let mensaje = "`plantilla` es solo de los retos de escribir";
        problemas.error(ruta, "[[archivo]]", mensaje);
    }
    let de_codigo = f.archivo.iter().any(|a| a.ruta != MANIFIESTO);
    let montaje = f.tipo == TipoReto::Montaje;
    if de_codigo && f.codigo.is_none() && !escribir && !montaje {
        problemas.error(
            ruta,
            "[[archivo]]",
            "acompañan a un `codigo`, y este reto no lo tiene",
        );
    }
}

/// `Cargo.toml` no lo comprueba nadie más: `rustc` no lo lee. Que al menos sea un manifiesto de verdad.
fn validar_manifiesto(texto: &str, ruta: &str, campo: &str, problemas: &mut Problemas) {
    let tabla: toml::Table = match toml::from_str(texto) {
        Ok(tabla) => tabla,
        Err(error) => {
            let mensaje = format!("no se puede leer: {}", error.message());
            problemas.error(ruta, campo, mensaje);
            return;
        }
    };
    let paquete = tabla.get("package").and_then(toml::Value::as_table);
    for clave in ["name", "version", "edition"] {
        let escrita = paquete.and_then(|p| p.get(clave));
        if escrita.is_none_or(|v| !v.is_str()) {
            let mensaje = format!("en `[package]` falta `{clave}`, entre comillas");
            problemas.error(ruta, campo, mensaje);
        }
    }
}

fn validar_montaje(t: &Montaje, ruta: &str, problemas: &mut Problemas) {
    if !(3..=6).contains(&t.pasos.len()) {
        problemas.error(
            ruta,
            "[montaje].pasos",
            format!("hay {} y son de 3 a 6", t.pasos.len()),
        );
    }
    if t.programa.contains("@@") {
        problemas.error(
            ruta,
            "[montaje].programa",
            "es el programa terminado: los marcadores @@...@@ van en los pasos",
        );
    }
    textos::en_linea(&t.invitacion, 200, ruta, "[montaje].invitacion", problemas);
}

/// «Escribir con red» (plan 2.4.3): se compara con programas enteros, así que tienen que estar.
fn validar_con_red(t: &Escribir, ruta: &str, problemas: &mut Problemas) {
    let mut error = |campo: &str, mensaje: String| {
        problemas.error(ruta, campo, mensaje);
    };
    if t.forma != FormaEscribir::Programa {
        error(
            "[escribir].forma",
            "con red se escribe un programa entero: forma = \"programa\"".into(),
        );
    }
    if t.aceptados.is_empty() {
        error(
            "[escribir].aceptados",
            "falta: con red, solo valen los programas de esta lista".into(),
        );
    }
    for (n, programa) in t.aceptados.iter().enumerate() {
        let campo = format!("[escribir].aceptados[{n}]");
        let fichas = codigo::fichas_significativas(programa);
        if !fichas.iter().any(|f| f == "main") {
            error(
                &campo,
                "es un programa entero, con su `fn main() { ... }`".into(),
            );
        }
        // Los nombres también pueden estar solo dentro de un texto: `"{total}"`.
        if let Some(nombre) = t.nombres.iter().find(|n| !programa.contains(n.as_str())) {
            error(
                &campo,
                format!("no usa `{nombre}`, que es un nombre obligatorio"),
            );
        }
        // Sin contar la primera línea y la última: las de `main`.
        let cuerpo = programa.lines().filter(|l| !l.trim().is_empty()).count();
        let cuerpo = cuerpo.saturating_sub(2);
        if cuerpo > MAXIMO_CON_RED {
            error(
                &campo,
                format!("hay que teclear {cuerpo} líneas: como mucho, {MAXIMO_CON_RED}"),
            );
        }
    }
}

/// Las líneas de `main` que se teclean «con red».
const MAXIMO_CON_RED: usize = 8;

/// ¿Es de elegir la firma de unos métodos? Hace falta el `struct`, el `impl` y un `main` que lo use, así que se le
/// dejan 30 líneas (plan maestro, 2.2.8).
fn elige_firmas(f: &RetoFuente) -> bool {
    f.tipo == TipoReto::Hueco && f.conceptos.first().is_some_and(|c| c == "C08.6")
}

fn validar_verificacion(
    v: &Verificacion,
    f: &RetoFuente,
    linea_valida: &dyn Fn(u32) -> Result<(), String>,
    ruta: &str,
    problemas: &mut Problemas,
) {
    let campo = "[verificacion]";
    validar_declarado(&v.declarado(), linea_valida, ruta, campo, problemas);
    if matches!(
        v.resultado,
        Resultado::PruebasPasan | Resultado::PruebasFallan
    ) && f.tipo != TipoReto::Escribir
    {
        problemas.error(
            ruta,
            "[verificacion].resultado",
            "`pruebas_pasan` y `pruebas_fallan` son solo de los retos de escribir",
        );
    }
    validar_pruebas(v, f, ruta, problemas);
    if f.salida_de.is_some() {
        if f.tipo != TipoReto::PredecirSalida || v.resultado == Resultado::NoCompila {
            let mensaje = "solo en los predecir_salida que se ejecutan: es su respuesta";
            problemas.error(ruta, "salida_de", mensaje);
        }
        if v.salida.is_some() {
            let mensaje = "sobra: con `salida_de = \"ejecucion\"` la dice rustc";
            problemas.error(ruta, "[verificacion].salida", mensaje);
        }
    } else if v.resultado == Resultado::Compila && v.salida.is_none() {
        problemas.error(
            ruta,
            "[verificacion].salida",
            "falta: si compila, se declara lo que imprime (aunque sea nada: salida = '''\n''')",
        );
    }
    if !v.rustfmt && v.motivo_formato.is_none() {
        problemas.error(
            ruta,
            "[verificacion].motivo_formato",
            "con `rustfmt = false` hay que decir por qué",
        );
    }
    for aviso in &v.avisos {
        if !coincide(PATRON_CODIGO_ERROR, aviso) || aviso.starts_with('E') {
            problemas.error(
                ruta,
                "[verificacion].avisos",
                format!("«{aviso}» no es un nombre de aviso: unused_variables, unused_mut..."),
            );
        }
    }
}

/// Un reto que se prueba con `cargo test` (`pruebas = "lista"`).
fn validar_pruebas(v: &Verificacion, f: &RetoFuente, ruta: &str, problemas: &mut Problemas) {
    use TipoReto::*;
    let mut error = |campo: &str, mensaje: &str| problemas.error(ruta, campo, mensaje);
    if v.pruebas.is_none() {
        if v.ruta.is_some() || v.se_ve {
            let mensaje = "`ruta` y `se_ve` van con `pruebas = \"lista\"` o `\"detalle\"`";
            error("[verificacion].pruebas", mensaje);
        }
        return;
    }
    if matches!(f.tipo, Escribir | Encargo | ElegirTipo | Traza) {
        let mensaje = "este tipo de reto no se prueba con `cargo test`";
        error("[verificacion].pruebas", mensaje);
    }
    let del_montaje = f.montaje.as_ref().map(|m| m.programa.as_str());
    let codigo = f.codigo.as_deref().or(del_montaje).unwrap_or_default();
    if !codigo.contains("#[test]") && f.tipo != Hueco {
        error("codigo", "con `pruebas` tiene que haber algún `#[test]`");
    }
    if v.entrada.is_some()
        || !v.argumentos.is_empty()
        || !v.entorno.is_empty()
        || v.codigo_de_salida != 0
    {
        let mensaje = "sobran `entrada`, `argumentos`, `entorno` y `codigo_de_salida`: a las pruebas no les llegan";
        error("[verificacion]", mensaje);
    }
    // En los demás ya se ve o delataría la respuesta.
    if v.se_ve && !matches!(f.tipo, OpcionMultiple | Senalar | Arreglar) {
        let mensaje = "solo en opcion_multiple, senalar y arreglar";
        error("[verificacion].se_ve", mensaje);
    }
    if v.se_ve && v.salida.is_none() {
        error("[verificacion].se_ve", "no hay `salida` que enseñar");
    }
    if v.ruta
        .as_deref()
        .is_some_and(|r| !coincide(PATRON_RUTA_DE_PRUEBAS, r))
    {
        let mensaje = "es `src/main.rs`, `src/lib.rs` o `tests/<nombre>.rs`";
        error("[verificacion].ruta", mensaje);
    }
    let suya = ensayos::ruta(f).unwrap_or_default();
    let con_biblioteca = f.archivo.iter().any(|a| a.ruta == "src/lib.rs");
    if con_biblioteca != suya.starts_with("tests/") {
        let mensaje = "las pruebas de `tests/` van con un `[[archivo]]` con la `src/lib.rs` que usan, y las demás sin él";
        error("[verificacion].ruta", mensaje);
    }
}

/// Coherencia de lo que se declara de un programa (en `[verificacion]` o en una respuesta
/// incorrecta): errores solo si no compila, pánico solo si entra en pánico...
fn validar_declarado(
    d: &Declarado,
    linea_valida: &dyn Fn(u32) -> Result<(), String>,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    let Some(resultado) = d.resultado else {
        if !d.errores.is_empty() || d.salida.is_some() || d.panico.is_some() {
            problemas.error(
                ruta,
                campo,
                "declara errores, salida o pánico sin `resultado`: añade `resultado = \"...\"`",
            );
        }
        return;
    };
    match resultado {
        Resultado::NoCompila if d.errores.is_empty() => problemas.error(
            ruta,
            format!("{campo}.errores"),
            "si no compila, se declara el conjunto exacto de errores: errores = [{ codigo = \"E0382\", linea = 5 }]",
        ),
        Resultado::NoCompila => {}
        _ if !d.errores.is_empty() => problemas.error(
            ruta,
            format!("{campo}.errores"),
            format!("sobra: el resultado es «{}», no hay errores", resultado.nombre()),
        ),
        _ => {}
    }
    match (resultado, &d.panico) {
        (Resultado::Panico, None) => problemas.error(
            ruta,
            format!("{campo}.panico"),
            "falta: panico = { linea = 5, mensaje = \"...\" }",
        ),
        (r, Some(_)) if r != Resultado::Panico => problemas.error(
            ruta,
            format!("{campo}.panico"),
            "sobra: solo con `resultado = \"panico\"`",
        ),
        _ => {}
    }
    if resultado == Resultado::NoCompila && d.salida.is_some() {
        problemas.error(
            ruta,
            format!("{campo}.salida"),
            "sobra: si no compila, no imprime nada",
        );
    }
    let mut vistos = BTreeSet::new();
    for error in &d.errores {
        if !coincide(PATRON_CODIGO_ERROR, &error.codigo) {
            problemas.error(
                ruta,
                format!("{campo}.errores"),
                format!(
                    "«{}» no es un código: E0382, el nombre de un lint que deniega o sintaxis",
                    error.codigo
                ),
            );
        }
        if let Err(e) = linea_valida(error.linea) {
            problemas.error(ruta, format!("{campo}.errores"), e);
        }
        if !vistos.insert((&error.codigo, error.linea)) {
            problemas.error(
                ruta,
                format!("{campo}.errores"),
                format!("{} en la línea {} está repetido", error.codigo, error.linea),
            );
        }
    }
    if let Some(panico) = &d.panico
        && let Err(e) = linea_valida(panico.linea)
    {
        problemas.error(ruta, format!("{campo}.panico.linea"), e);
    }
}

fn validar_pistas(
    f: &RetoFuente,
    canonico: Option<&str>,
    capitulo: u32,
    linea_valida: &dyn Fn(u32) -> Result<(), String>,
    ruta: &str,
    problemas: &mut Problemas,
) {
    const ORDEN: [Herramienta; 3] = [
        Herramienta::Estetoscopio,
        Herramienta::RayosX,
        Herramienta::Chuleta,
    ];
    if f.pistas.len() != 3 {
        problemas.error(
            ruta,
            "[[pistas]]",
            format!(
                "hay {}: son exactamente 3, estetoscopio, rayos_x y chuleta",
                f.pistas.len()
            ),
        );
    }
    let respuestas = respuestas_canonicas(f);
    for (n, (pista, esperada)) in f.pistas.iter().zip(ORDEN).enumerate() {
        let campo = format!("[[pistas]] {} ({})", n + 1, pista.herramienta.nombre());
        if pista.herramienta != esperada {
            problemas.error(
                ruta,
                &campo,
                format!(
                    "la pista {} tiene que ser «{}»: el orden es estetoscopio, rayos_x y chuleta",
                    n + 1,
                    esperada.nombre()
                ),
            );
        }
        textos::en_linea(&pista.texto, 200, ruta, &campo, problemas);
        if pista.herramienta != Herramienta::RayosX {
            if !pista.lineas.is_empty() {
                problemas.error(ruta, &campo, "`lineas` solo va en la pista de rayos_x");
            }
            if pista.paso_guion.is_some() {
                problemas.error(ruta, &campo, "`paso_guion` solo va en la pista de rayos_x");
            }
        }
        if pista.paso_guion.is_some() && f.guion.is_none() {
            problemas.error(
                ruta,
                &campo,
                "`paso_guion` necesita un `guion` en la cabecera",
            );
        }
        for linea in &pista.lineas {
            if let Err(e) = linea_valida(*linea) {
                problemas.error(ruta, format!("{campo}.lineas"), e);
            }
        }
        if pista.herramienta != Herramienta::Chuleta
            && (pista.codigo.is_some() || pista.salida.is_some())
        {
            problemas.error(ruta, &campo, "`codigo` y `salida` solo van en la chuleta");
        }
        if pista.herramienta != Herramienta::Chuleta {
            for respuesta in &respuestas {
                if pista.texto.contains(respuesta.as_str()) {
                    problemas.error(
                        ruta,
                        &campo,
                        format!(
                            "contiene la respuesta («{respuesta}»): una pista enseña a mirar, no da la solución (canon d.5)"
                        ),
                    );
                }
            }
        }
        if let Some(codigo_chuleta) = &pista.codigo {
            if pista.salida.is_none() {
                problemas.error(
                    ruta,
                    &campo,
                    "con `codigo`, la chuleta declara su `salida`: también se compila y se ejecuta",
                );
            }
            codigo::revisar(
                codigo_chuleta,
                codigo::lineas_maximas(capitulo, f.nivel == Nivel::J),
                ruta,
                &format!("{campo}.codigo"),
                problemas,
            );
            if let Some(canonico) = canonico {
                let parecido = codigo::parecido(codigo_chuleta, canonico);
                if parecido > PARECIDO_MAXIMO_CHULETA {
                    problemas.error(
                        ruta,
                        &campo,
                        format!(
                            "el código de la chuleta se parece un {:.0} % al del reto (máximo {:.0} %): tiene que ser un caso parecido, no el mismo",
                            parecido * 100.0,
                            PARECIDO_MAXIMO_CHULETA * 100.0
                        ),
                    );
                }
            }
        } else if pista.salida.is_some() {
            problemas.error(ruta, &campo, "`salida` sin `codigo`: ¿de qué programa es?");
        }
    }
}

/// Lo que no puede aparecer en el estetoscopio ni en los rayos X: la respuesta tal cual.
fn respuestas_canonicas(f: &RetoFuente) -> Vec<String> {
    let mut lista = Vec::new();
    if let Some(t) = &f.opcion_multiple {
        lista.extend(
            t.opciones
                .iter()
                .filter(|o| o.correcta)
                .map(|o| o.texto.clone()),
        );
    }
    if f.tipo == TipoReto::PredecirSalida
        && let Some(salida) = f.verificacion.as_ref().and_then(|v| v.salida.as_ref())
    {
        lista.push(salida.trim().to_string());
        let panico = f.verificacion.as_ref().and_then(|v| v.panico.as_ref());
        lista.extend(panico.map(|p| p.mensaje.trim().to_string()));
    }
    if let Some(t) = &f.hueco {
        for h in &t.huecos {
            lista.extend(h.aceptadas.iter().map(|a| a.texto.trim().to_string()));
        }
    }
    if let Some(t) = &f.completar_match {
        for b in &t.brazos {
            lista.extend(b.aceptadas.iter().cloned());
        }
    }
    if let Some(t) = &f.arreglar {
        for a in t.arreglos.iter().filter(|a| a.recomendado) {
            lista.extend(a.zonas.values().cloned());
        }
    }
    if let Some(t) = &f.encontrar_bug {
        lista.extend(t.arreglos.iter().map(|a| a.texto.trim().to_string()));
    }
    // Las respuestas muy cortas (`&`, `5`) aparecen por casualidad en cualquier frase.
    lista.retain(|r| r.chars().count() >= 4);
    lista
}

fn validar_porque(porque: &Porque, ruta: &str, problemas: &mut Problemas) {
    let campo = "[porque].razones";
    if porque.razones.len() != 3 {
        problemas.error(
            ruta,
            campo,
            format!(
                "hay {}: son exactamente 3, la buena y dos malentendidos",
                porque.razones.len()
            ),
        );
    }
    let correctas = porque.razones.iter().filter(|r| r.correcta).count();
    if correctas != 1 {
        problemas.error(
            ruta,
            campo,
            format!("hay {correctas} con `correcta = true`: tiene que haber exactamente una"),
        );
    }
    let mut vistos = BTreeSet::new();
    for (n, razon) in porque.razones.iter().enumerate() {
        let campo_n = format!("{campo}[{n}]");
        textos::en_linea(&razon.texto, 120, ruta, &campo_n, problemas);
        if !vistos.insert(razon.texto.trim()) {
            problemas.error(ruta, &campo_n, "este texto está repetido");
        }
        match (razon.correcta, &razon.malentendido) {
            (true, Some(_)) => {
                problemas.error(ruta, &campo_n, "la razón correcta no lleva `malentendido`")
            }
            (false, None) => problemas.error(
                ruta,
                &campo_n,
                "las razones incorrectas llevan el `malentendido` que delatan",
            ),
            _ => {}
        }
    }
    equilibrio(
        porque
            .razones
            .iter()
            .map(|r| (r.texto.as_str(), r.correcta)),
        ruta,
        campo,
        problemas,
    );
}

/// Aviso si la buena es la más larga y supera en un 40 % la media de las demás: se acertaría por
/// la longitud (motor §1.12, T01).
fn equilibrio<'a>(
    opciones: impl Iterator<Item = (&'a str, bool)>,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    let opciones: Vec<(usize, bool)> = opciones.map(|(t, c)| (t.chars().count(), c)).collect();
    let otras: Vec<usize> = opciones.iter().filter(|o| !o.1).map(|o| o.0).collect();
    let Some(&(larga, _)) = opciones.iter().find(|o| o.1) else {
        return;
    };
    if otras.is_empty() {
        return;
    }
    let media = otras.iter().sum::<usize>() as f64 / otras.len() as f64;
    if otras.iter().all(|&o| o < larga) && larga as f64 > media * 1.4 {
        problemas.aviso(
            ruta,
            campo,
            format!(
                "la correcta es la más larga ({larga} caracteres frente a {media:.0} de media): se acertaría por la longitud"
            ),
        );
    }
}

fn validar_opcion_multiple(t: &OpcionMultiple, ruta: &str, problemas: &mut Problemas) {
    let campo = "[[opcion_multiple.opciones]]";
    if !(3..=4).contains(&t.opciones.len()) {
        problemas.error(ruta, campo, "son 3 o 4 opciones");
    }
    let correctas = t.opciones.iter().filter(|o| o.correcta).count();
    if !t.varias && correctas != 1 {
        problemas.error(
            ruta,
            campo,
            format!("hay {correctas} correctas: con `varias = false` es exactamente una"),
        );
    }
    if t.varias && correctas == 0 {
        problemas.error(ruta, campo, "no hay ninguna `correcta = true`");
    }
    let mut vistos = BTreeSet::new();
    for (n, o) in t.opciones.iter().enumerate() {
        let campo_n = format!("{campo} {}", n + 1);
        textos::en_linea(&o.texto, 90, ruta, &campo_n, problemas);
        if !vistos.insert(o.texto.trim()) {
            problemas.error(ruta, &campo_n, "el texto está repetido");
        }
        let minusculas = o.texto.to_lowercase();
        if minusculas.contains("todas las anteriores")
            || minusculas.contains("ninguna de las anteriores")
        {
            problemas.error(
                ruta,
                &campo_n,
                "«todas/ninguna de las anteriores» no vale: cada opción es un malentendido real",
            );
        }
        respuesta(
            o.correcta,
            &o.al_acertar,
            &o.malentendido,
            &o.feedback,
            ruta,
            &campo_n,
            problemas,
        );
    }
    equilibrio(
        t.opciones.iter().map(|o| (o.texto.as_str(), o.correcta)),
        ruta,
        campo,
        problemas,
    );
}

/// Las correctas llevan `al_acertar` y las incorrectas `malentendido` y `feedback` (6.6.6).
fn respuesta(
    correcta: bool,
    al_acertar: &Option<String>,
    malentendido: &Option<String>,
    feedback: &Option<String>,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    if correcta {
        match al_acertar {
            Some(texto) => {
                textos::en_linea(texto, 160, ruta, &format!("{campo}.al_acertar"), problemas)
            }
            None => problemas.error(
                ruta,
                campo,
                "la correcta lleva `al_acertar`: la frase del porqué al acertar",
            ),
        }
        if malentendido.is_some() || feedback.is_some() {
            problemas.error(
                ruta,
                campo,
                "la correcta no lleva `malentendido` ni `feedback`",
            );
        }
    } else {
        if al_acertar.is_some() {
            problemas.error(ruta, campo, "`al_acertar` va solo en la correcta");
        }
        if malentendido.is_none() {
            problemas.error(
                ruta,
                campo,
                "falta `malentendido`: qué idea equivocada lleva a elegirla",
            );
        }
        match feedback {
            Some(texto) => feedback_valido(texto, ruta, &format!("{campo}.feedback"), problemas),
            None => problemas.error(ruta, campo, "falta `feedback`: «por qué tentaba tu opción»"),
        }
    }
}

fn feedback_valido(texto: &str, ruta: &str, campo: &str, problemas: &mut Problemas) {
    textos::en_linea(texto, 280, ruta, campo, problemas);
}

fn validar_predecir(
    t: &PredecirSalida,
    nivel: Nivel,
    v: Option<&Verificacion>,
    ruta: &str,
    problemas: &mut Problemas,
) {
    let real = v.and_then(salida_declarada);
    if let Some(v) = v
        && !matches!(v.resultado, Resultado::Compila | Resultado::Panico)
    {
        problemas.error(
            ruta,
            "[verificacion].resultado",
            "para predecir la salida, el programa tiene que compilar",
        );
    }
    let con_pruebas = v.is_some_and(|v| v.pruebas.is_some());
    match (t.modo, nivel) {
        // La lista de `cargo test` no se escribe: son líneas largas, y lo que se pregunta es solo de qué color sale cada una.
        (ModoSalida::Elegir, Nivel::N2 | Nivel::N3) if con_pruebas => {}
        (ModoSalida::Elegir, Nivel::N2 | Nivel::N3) => problemas.aviso(
            ruta,
            "[predecir_salida].modo",
            "en N2 y N3 se escribe la salida (`modo = \"escribir\"`)",
        ),
        (ModoSalida::Escribir, Nivel::N1) => problemas.aviso(
            ruta,
            "[predecir_salida].modo",
            "en N1 se elige entre candidatas (`modo = \"elegir\"`)",
        ),
        _ => {}
    }
    if t.modo == ModoSalida::Elegir && !(2..=3).contains(&t.candidatas.len()) {
        problemas.error(
            ruta,
            "[[predecir_salida.candidatas]]",
            "en modo elegir van 2 o 3 candidatas equivocadas",
        );
    }
    if t.modo == ModoSalida::Escribir && !t.candidatas.is_empty() {
        problemas.error(
            ruta,
            "[[predecir_salida.candidatas]]",
            "las candidatas son del modo elegir",
        );
    }
    let mut vistas: Vec<Salida> = Vec::new();
    for (lista, nombre) in [(&t.candidatas, "candidatas"), (&t.conocidas, "conocidas")] {
        for (n, c) in lista.iter().enumerate() {
            let campo = format!("[[predecir_salida.{nombre}]] {}", n + 1);
            let salida = salida(&c.salida, c.panico);
            if let Some(real) = &real
                && salida.es_como(real)
            {
                problemas.error(
                    ruta,
                    &campo,
                    format!(
                        "es la salida real ({}): aquí van solo salidas equivocadas",
                        decir_salida(real)
                    ),
                );
            }
            if vistas.iter().any(|otra| salida.es_como(otra)) {
                problemas.error(ruta, &campo, "esta salida está repetida");
            }
            vistas.push(salida);
            feedback_valido(&c.feedback, ruta, &format!("{campo}.feedback"), problemas);
        }
    }
    validar_mensajes(t, v, ruta, problemas);
}

/// Los mensajes de pánico entre los que se elige al escribir la salida de un programa que se detiene.
fn validar_mensajes(
    t: &PredecirSalida,
    v: Option<&Verificacion>,
    ruta: &str,
    problemas: &mut Problemas,
) {
    let campo = "[[predecir_salida.mensajes]]";
    let real = v
        .and_then(|v| v.panico.as_ref())
        .map(|p| p.mensaje.trim())
        .filter(|_| t.modo == ModoSalida::Escribir);
    let Some(real) = real else {
        if !t.mensajes.is_empty() {
            let mensaje = "sobran: son de los programas que entran en pánico, en modo escribir";
            problemas.error(ruta, campo, mensaje);
        }
        return;
    };
    if !(2..=3).contains(&t.mensajes.len()) {
        let mensaje = "si el programa entra en pánico, van 2 o 3 mensajes equivocados";
        problemas.error(ruta, campo, mensaje);
    }
    for (n, m) in t.mensajes.iter().enumerate() {
        let campo = format!("{campo} {}", n + 1);
        if m.texto.trim() == real {
            let mensaje = "es el mensaje real: aquí van solo los equivocados";
            problemas.error(ruta, &campo, mensaje);
        }
        if t.mensajes[..n]
            .iter()
            .any(|otro| otro.texto.trim() == m.texto.trim())
        {
            problemas.error(ruta, &campo, "este mensaje está repetido");
        }
        if m.texto.trim().is_empty() || m.texto.contains('\n') {
            problemas.error(
                ruta,
                &campo,
                "un mensaje es una línea, y no puede estar vacío",
            );
        }
        feedback_valido(&m.feedback, ruta, &format!("{campo}.feedback"), problemas);
    }
}

/// Lo que se ve al ejecutar el programa, según el reto. `None` si no compila o no lo dice.
fn salida_declarada(v: &Verificacion) -> Option<Salida> {
    let panico = v.resultado == Resultado::Panico;
    (v.resultado == Resultado::Compila || panico)
        .then_some(v.salida.as_deref())
        .flatten()
        .map(|texto| salida(texto, panico))
}

fn salida(texto: &str, panico: bool) -> Salida {
    Salida {
        texto: texto.to_string(),
        panico,
    }
}

fn decir_salida(salida: &Salida) -> String {
    match salida.panico {
        true => format!("{} y se detiene con un error", en_una_linea(&salida.texto)),
        false => en_una_linea(&salida.texto),
    }
}

/// «Si no compila, ¿por qué?» se escribe sin querer solo en los que no compilan, y entonces se acierta sin leer el código.
/// La mesa ya pide el porqué o la salida.
fn no_delata_el_lado(enunciado: &str, ruta: &str, campo: &str, problemas: &mut Problemas) {
    let enunciado = enunciado.to_lowercase();
    let habla_de_que_no = enunciado.contains("si no compila") || enunciado.contains("? si no, ");
    if habla_de_que_no != enunciado.contains("si compila") {
        problemas.error(
            ruta,
            campo,
            "solo habla de uno de los dos lados, y eso delata la respuesta: basta con «¿Compila este programa?»",
        );
    }
}

/// Los dos lados se ofrecen siempre, compile o no: si faltara uno, delataría la respuesta.
fn validar_compila(t: &Compila, v: Option<&Verificacion>, ruta: &str, problemas: &mut Problemas) {
    let Some(v) = v else { return };
    let compila = v.resultado != Resultado::NoCompila;
    if !(3..=4).contains(&t.motivos.len()) {
        problemas.error(
            ruta,
            "[[compila.motivos]]",
            "van 3 o 4 motivos en lenguaje llano: lo que se ofrece a quien dice «No compila»",
        );
    }
    let correctos = t.motivos.iter().filter(|m| m.correcto).count();
    if !compila && correctos != 1 {
        problemas.error(
            ruta,
            "[[compila.motivos]]",
            format!("hay {correctos} con `correcto = true`: tiene que haber uno"),
        );
    }
    if compila && correctos != 0 {
        problemas.error(
            ruta,
            "[[compila.motivos]]",
            "si compila, ningún motivo es correcto",
        );
    }
    for (n, m) in t.motivos.iter().enumerate() {
        let campo = format!("[[compila.motivos]] {}", n + 1);
        textos::en_linea(&m.texto, 90, ruta, &campo, problemas);
        if m.correcto {
            if m.malentendido.is_some() || m.feedback.is_some() {
                problemas.error(
                    ruta,
                    &campo,
                    "el correcto no lleva `malentendido` ni `feedback`",
                );
            }
        } else {
            respuesta(
                false,
                &None,
                &m.malentendido,
                &m.feedback,
                ruta,
                &campo,
                problemas,
            );
        }
    }
    if !(2..=3).contains(&t.salidas.len()) {
        problemas.error(
            ruta,
            "[[compila.salidas]]",
            "van 2 o 3 salidas: lo que se ofrece a quien dice «Compila»",
        );
    }
    let correctas = t.salidas.iter().filter(|s| s.correcta).count();
    if compila && correctas != 1 {
        problemas.error(
            ruta,
            "[[compila.salidas]]",
            "si compila, una salida lleva `correcta = true` y es la real",
        );
    }
    if !compila && correctas != 0 {
        problemas.error(
            ruta,
            "[[compila.salidas]]",
            "si no compila, ninguna salida es correcta",
        );
    }
    let real = salida_declarada(v);
    for (n, s) in t.salidas.iter().enumerate() {
        let campo = format!("[[compila.salidas]] {}", n + 1);
        let es_la_real = real
            .as_ref()
            .map(|real| salida(&s.salida, s.panico).es_como(real));
        if s.correcta {
            if let (Some(false), Some(real)) = (es_la_real, &real) {
                problemas.error(
                    ruta,
                    &campo,
                    format!(
                        "es la correcta, pero no coincide con lo que dice [verificacion] ({})",
                        decir_salida(real)
                    ),
                );
            }
        } else {
            if es_la_real == Some(true) {
                problemas.error(ruta, &campo, "es la salida real: márcala `correcta = true`");
            }
            respuesta(
                false,
                &None,
                &s.malentendido,
                &s.feedback,
                ruta,
                &campo,
                problemas,
            );
        }
    }
}

fn ids_de(marcadores: &[Marcador]) -> Vec<&str> {
    marcadores.iter().map(|m| m.id.as_str()).collect()
}

/// Con 6 fichas y 3 huecos. Más tardarían demasiado en compilarse.
const MAXIMO_COMBINACIONES: usize = 216;

fn validar_hueco(t: &Hueco, marcadores: &[Marcador], ruta: &str, problemas: &mut Problemas) {
    let ids: Vec<&str> = t.huecos.iter().map(|h| h.id.as_str()).collect();
    if ids != ids_de(marcadores) {
        problemas.error(
            ruta,
            "[[hueco.huecos]]",
            format!(
                "los huecos declarados ({}) no son los marcadores del código ({}), en el mismo orden",
                ids.join(", "),
                ids_de(marcadores).join(", ")
            ),
        );
    }
    if let Some(zona) = marcadores.iter().find(|m| m.inicial.is_some()) {
        problemas.error(
            ruta,
            "codigo",
            format!(
                "el hueco «{}» tiene texto inicial (@@id:texto@@): en un hueco se escribe @@{}@@",
                zona.id, zona.id
            ),
        );
    }
    for h in &t.huecos {
        let campo = format!("[[hueco.huecos]] {}", h.id);
        if !t.enlazados && h.aceptadas.is_empty() {
            problemas.error(
                ruta,
                &campo,
                "falta al menos una aceptada: la primera es la canónica",
            );
        }
        let mut vistos = BTreeSet::new();
        for a in &h.aceptadas {
            if !vistos.insert(a.texto.trim()) {
                problemas.error(ruta, &campo, format!("«{}» está repetida", a.texto));
            }
        }
        for (n, i) in h.incorrectas.iter().enumerate() {
            let campo_i = format!("{campo}.incorrectas {}", n + 1);
            if h.aceptadas.iter().any(|a| a.texto.trim() == i.texto.trim()) {
                problemas.error(
                    ruta,
                    &campo_i,
                    format!("«{}» también está entre las aceptadas", i.texto),
                );
            }
            feedback_valido(&i.feedback, ruta, &campo_i, problemas);
        }
    }
    if t.enlazados {
        if t.soluciones.is_empty() {
            problemas.error(
                ruta,
                "[[hueco.soluciones]]",
                "con `enlazados = true` hace falta al menos una solución",
            );
        }
        for (n, s) in t.soluciones.iter().enumerate() {
            if s.valores.len() != t.huecos.len() {
                problemas.error(
                    ruta,
                    format!("[[hueco.soluciones]] {}", n + 1),
                    format!(
                        "lleva {} valores y hay {} huecos",
                        s.valores.len(),
                        t.huecos.len()
                    ),
                );
            }
        }
    }
    if t.modo == ModoHueco::Fichas {
        let combinaciones = t.fichas.len().saturating_pow(t.huecos.len() as u32);
        if combinaciones > MAXIMO_COMBINACIONES {
            problemas.error(
                ruta,
                "[hueco].fichas",
                format!(
                    "son {combinaciones} combinaciones y se compilan todas (máximo {MAXIMO_COMBINACIONES}): quita fichas o huecos"
                ),
            );
        }
        if t.fichas.is_empty() {
            problemas.error(
                ruta,
                "[hueco].fichas",
                "en modo fichas, se listan las fichas",
            );
        }
        for h in &t.huecos {
            for a in &h.aceptadas {
                if !t.fichas.contains(&a.texto) {
                    problemas.error(
                        ruta,
                        "[hueco].fichas",
                        format!("falta la aceptada «{}» entre las fichas", a.texto),
                    );
                }
            }
        }
    }
}

fn validar_ordenar(
    t: &Ordenar,
    lineas: &[&str],
    linea_valida: &dyn Fn(u32) -> Result<(), String>,
    ruta: &str,
    problemas: &mut Problemas,
) {
    for f in &t.fijas {
        if let Err(e) = linea_valida(*f) {
            problemas.error(ruta, "[ordenar].fijas", e);
        }
    }
    let mut usadas = BTreeSet::new();
    for grupo in &t.libres {
        if grupo.len() < 2 {
            problemas.error(
                ruta,
                "[ordenar].libres",
                "un grupo libre tiene al menos 2 líneas",
            );
        }
        for (i, linea) in grupo.iter().enumerate() {
            if let Err(e) = linea_valida(*linea) {
                problemas.error(ruta, "[ordenar].libres", e);
            }
            if t.fijas.contains(linea) {
                problemas.error(
                    ruta,
                    "[ordenar].libres",
                    format!("la línea {linea} es fija: no puede estar en un grupo libre"),
                );
            }
            if !usadas.insert(*linea) {
                problemas.error(
                    ruta,
                    "[ordenar].libres",
                    format!("la línea {linea} está en dos grupos"),
                );
            }
            if i > 0 && *linea != grupo[i - 1] + 1 {
                problemas.error(
                    ruta,
                    "[ordenar].libres",
                    "las líneas de un grupo libre son consecutivas: [2, 3]",
                );
            }
        }
    }
    for (n, trampa) in t.trampas.iter().enumerate() {
        let campo = format!("[[ordenar.trampas]] {}", n + 1);
        if let Err(e) = linea_valida(trampa.sustituye) {
            problemas.error(ruta, &campo, e);
        } else if let Some(igual) = lineas.iter().position(|l| l.trim() == trampa.texto.trim()) {
            problemas.error(
                ruta,
                &campo,
                format!("es igual que la línea {}: no es una trampa", igual + 1),
            );
        }
        if t.fijas.contains(&trampa.sustituye) {
            problemas.error(
                ruta,
                &campo,
                "sustituye a una línea fija, que el jugador no mueve",
            );
        }
        feedback_valido(&trampa.feedback, ruta, &campo, problemas);
    }
    let moviles = lineas
        .iter()
        .enumerate()
        .filter(|(i, l)| !l.trim().is_empty() && !t.fijas.contains(&(*i as u32 + 1)))
        .count();
    if t.exhaustivo && moviles > 6 {
        problemas.error(
            ruta,
            "[ordenar].exhaustivo",
            format!(
                "hay {moviles} fichas móviles: con más de 6 no se prueban todas las permutaciones"
            ),
        );
    }
}

fn validar_arreglar(t: &Arreglar, marcadores: &[Marcador], ruta: &str, problemas: &mut Problemas) {
    if marcadores.is_empty() {
        problemas.error(
            ruta,
            "codigo",
            "un reto de arreglar marca sus zonas editables: @@id:texto inicial@@",
        );
    }
    if let Some(hueco) = marcadores.iter().find(|m| m.inicial.is_none()) {
        problemas.error(
            ruta,
            "codigo",
            format!(
                "la zona «{}» no tiene texto inicial: en arreglar se escribe @@{}:texto@@",
                hueco.id, hueco.id
            ),
        );
    }
    let ids: BTreeSet<&str> = ids_de(marcadores).into_iter().collect();
    let revisar_zonas =
        |zonas: &BTreeMap<String, String>, campo: &str, problemas: &mut Problemas| {
            for clave in zonas.keys() {
                if !ids.contains(clave.as_str()) {
                    problemas.error(
                        ruta,
                        campo,
                        format!(
                            "la zona «{clave}» no existe en el código (hay: {})",
                            ids.iter().copied().collect::<Vec<_>>().join(", ")
                        ),
                    );
                }
            }
            for prohibida in &t.prohibido {
                if zonas
                    .values()
                    .any(|v| codigo::fichas_significativas(v).contains(prohibida))
                {
                    problemas.error(
                        ruta,
                        campo,
                        format!("usa «{prohibida}», que está en `prohibido`"),
                    );
                }
            }
        };
    if t.modo == ModoArreglar::Editar && t.arreglos.is_empty() {
        problemas.error(
            ruta,
            "[[arreglar.arreglos]]",
            "falta al menos un arreglo aceptado",
        );
    }
    if t.arreglos.iter().filter(|a| a.recomendado).count() > 1 {
        problemas.error(
            ruta,
            "[[arreglar.arreglos]]",
            "como mucho uno lleva `recomendado = true`",
        );
    }
    for (n, a) in t.arreglos.iter().enumerate() {
        let campo = format!("[[arreglar.arreglos]] {}", n + 1);
        revisar_zonas(&a.zonas, &campo, problemas);
    }
    for (n, a) in t.incorrectos.iter().enumerate() {
        let campo = format!("[[arreglar.incorrectos]] {}", n + 1);
        for clave in a.zonas.keys() {
            if !ids.contains(clave.as_str()) {
                problemas.error(
                    ruta,
                    &campo,
                    format!("la zona «{clave}» no existe en el código"),
                );
            }
        }
        feedback_valido(&a.feedback, ruta, &campo, problemas);
    }
    if t.modo == ModoArreglar::Elegir {
        if !(3..=4).contains(&t.propuestas.len()) {
            problemas.error(
                ruta,
                "[[arreglar.propuestas]]",
                "en modo elegir van 3 o 4 propuestas",
            );
        }
        if !t.propuestas.iter().any(|p| p.correcta) {
            problemas.error(
                ruta,
                "[[arreglar.propuestas]]",
                "al menos una lleva `correcta = true`",
            );
        }
        for (n, p) in t.propuestas.iter().enumerate() {
            let campo = format!("[[arreglar.propuestas]] {}", n + 1);
            revisar_zonas(&p.zonas, &campo, problemas);
            if !p.correcta {
                respuesta(
                    false,
                    &None,
                    &p.malentendido,
                    &p.feedback,
                    ruta,
                    &campo,
                    problemas,
                );
            }
        }
    }
}

fn validar_elegir_tipo(t: &ElegirTipo, f: &RetoFuente, ruta: &str, problemas: &mut Problemas) {
    if t.modo == ModoElegirTipo::Firma {
        problemas.aviso(
            ruta,
            "[elegir_tipo].modo",
            "el modo firma todavía no se verifica",
        );
        return;
    }
    if f.codigo.is_some() {
        problemas.error(
            ruta,
            "codigo",
            "en modo tabla el código lo genera el juego: sobra `codigo`",
        );
    }
    let opciones: BTreeSet<&str> = t.opciones.iter().map(String::as_str).collect();
    if opciones.len() != t.opciones.len() {
        problemas.error(ruta, "[elegir_tipo].opciones", "hay tipos repetidos");
    }
    if !(3..=8).contains(&t.opciones.len()) {
        problemas.error(ruta, "[elegir_tipo].opciones", "de 3 a 8 tipos");
    }
    if !(3..=6).contains(&t.filas.len()) {
        problemas.error(ruta, "[[elegir_tipo.filas]]", "de 3 a 6 filas");
    }
    let variable = Regex::new(r"^[a-z][a-z0-9_]*$").expect("patrón válido");
    let mut variables = BTreeSet::new();
    for (n, fila) in t.filas.iter().enumerate() {
        let campo = format!("[[elegir_tipo.filas]] {} ({})", n + 1, fila.variable);
        textos::corto(&fila.dato, 60, ruta, &format!("{campo}.dato"), problemas);
        if !variable.is_match(&fila.variable) {
            problemas.error(
                ruta,
                &campo,
                "la variable va en snake_case, sin tildes: saldo_final",
            );
        }
        if !variables.insert(fila.variable.as_str()) {
            problemas.error(ruta, &campo, "esta variable ya está en otra fila");
        }
        let mut clasificados = BTreeSet::new();
        let todos = std::iter::once(fila.mejor.as_str())
            .chain(fila.validos.iter().map(String::as_str))
            .chain(fila.desaconsejados.iter().map(|d| d.tipo.as_str()));
        for tipo in todos {
            if !opciones.contains(tipo) {
                problemas.error(ruta, &campo, format!("«{tipo}» no está en `opciones`"));
            }
            if !clasificados.insert(tipo) {
                problemas.error(ruta, &campo, format!("«{tipo}» está clasificado dos veces"));
            }
        }
        if !fila.validos.is_empty() && fila.nota_validos.is_none() {
            problemas.error(
                ruta,
                &campo,
                "con `validos`, falta `nota_validos`: qué sería mejor",
            );
        }
        textos::en_linea(
            &fila.feedback_general,
            280,
            ruta,
            &format!("{campo}.feedback_general"),
            problemas,
        );
        for d in &fila.desaconsejados {
            feedback_valido(&d.feedback, ruta, &campo, problemas);
        }
    }
}

fn validar_bug(
    t: &EncontrarBug,
    v: Option<&Verificacion>,
    lineas: &[&str],
    linea_valida: &dyn Fn(u32) -> Result<(), String>,
    ruta: &str,
    problemas: &mut Problemas,
) {
    if let Some(real) = v.and_then(|v| v.salida.as_deref())
        && misma_salida(real, &t.salida_esperada)
    {
        problemas.error(
            ruta,
            "[encontrar_bug].salida_esperada",
            "es igual que la salida real: entonces no hay bug",
        );
    }
    for l in &t.lineas_culpables {
        if let Err(e) = linea_valida(*l) {
            problemas.error(ruta, "[encontrar_bug].lineas_culpables", e);
        }
    }
    for (n, a) in t.arreglos.iter().enumerate() {
        let campo = format!("[[encontrar_bug.arreglos]] {}", n + 1);
        if !t.lineas_culpables.contains(&a.linea) {
            problemas.error(
                ruta,
                &campo,
                format!(
                    "arregla la línea {}, que no está en `lineas_culpables`",
                    a.linea
                ),
            );
        } else if lineas
            .get(a.linea as usize - 1)
            .is_some_and(|l| *l == a.texto)
        {
            problemas.error(ruta, &campo, "es igual que la línea original");
        }
    }
    for (n, a) in t.arreglos_incorrectos.iter().enumerate() {
        let campo = format!("[[encontrar_bug.arreglos_incorrectos]] {}", n + 1);
        if let Err(e) = linea_valida(a.linea) {
            problemas.error(ruta, &campo, e);
        }
        feedback_valido(&a.feedback, ruta, &campo, problemas);
    }
    for (n, l) in t.lineas_tentadoras.iter().enumerate() {
        let campo = format!("[[encontrar_bug.lineas_tentadoras]] {}", n + 1);
        if let Err(e) = linea_valida(l.linea) {
            problemas.error(ruta, &campo, e);
        }
        if t.lineas_culpables.contains(&l.linea) {
            problemas.error(
                ruta,
                &campo,
                "es una línea culpable: no puede ser también tentadora",
            );
        }
        feedback_valido(&l.feedback, ruta, &campo, problemas);
    }
}

fn validar_match(
    t: &CompletarMatch,
    marcadores: &[Marcador],
    ruta: &str,
    problemas: &mut Problemas,
) {
    let ids: Vec<&str> = t.brazos.iter().map(|b| b.id.as_str()).collect();
    if ids != ids_de(marcadores) {
        problemas.error(
            ruta,
            "[completar_match].brazos",
            format!(
                "los brazos ({}) no son los marcadores del código ({})",
                ids.join(", "),
                ids_de(marcadores).join(", ")
            ),
        );
    }
    let paleta: BTreeSet<&str> = t.paleta.iter().map(String::as_str).collect();
    if paleta.len() != t.paleta.len() {
        problemas.error(ruta, "[completar_match].paleta", "hay fichas repetidas");
    }
    for b in &t.brazos {
        for a in &b.aceptadas {
            if !paleta.contains(a.as_str()) {
                problemas.error(
                    ruta,
                    "[completar_match].brazos",
                    format!("«{a}» no está en la paleta"),
                );
            }
        }
    }
    for f in &t.fichas {
        if !paleta.contains(f.texto.as_str()) {
            problemas.error(
                ruta,
                "[[completar_match.fichas]]",
                format!("«{}» no está en la paleta", f.texto),
            );
        }
        feedback_valido(&f.feedback, ruta, "[[completar_match.fichas]]", problemas);
    }
    let combinaciones = t.paleta.len().pow(t.brazos.len() as u32);
    if combinaciones > 216 {
        problemas.error(
            ruta,
            "[completar_match]",
            format!("{combinaciones} combinaciones (máximo 216): menos fichas o menos brazos"),
        );
    }
}

/// Todos los textos que ve quien juega, con el nombre de su campo. El código y las salidas no
/// cuentan: el canon permite, por ejemplo, `struct Linterna` en un programa.
pub fn textos_visibles(f: &RetoFuente) -> Vec<(String, &str)> {
    let mut lista: Vec<(String, &str)> = vec![
        ("titulo".into(), f.titulo.as_str()),
        ("enunciado".into(), f.enunciado.as_str()),
        ("explicacion".into(), f.explicacion.as_str()),
    ];
    for (campo, facil) in [
        ("enunciado_facil", &f.enunciado_facil),
        ("explicacion_facil", &f.explicacion_facil),
    ] {
        lista.extend(facil.as_deref().map(|texto| (campo.into(), texto)));
    }
    for (n, p) in f.pistas.iter().enumerate() {
        lista.push((format!("[[pistas]] {}", n + 1), &p.texto));
    }
    if let Some(p) = &f.porque {
        for (n, r) in p.razones.iter().enumerate() {
            lista.push((format!("[porque].razones[{n}]"), &r.texto));
        }
    }
    for a in f.escribano.iter().flat_map(|e| &e.anotaciones) {
        lista.push(("[escribano].anotaciones".into(), &a.texto));
    }
    let mut extra: Vec<(String, Option<&str>)> = Vec::new();
    if let Some(t) = &f.opcion_multiple {
        for (n, o) in t.opciones.iter().enumerate() {
            extra.push((
                format!("[[opcion_multiple.opciones]] {}", n + 1),
                Some(&o.texto),
            ));
            extra.push((
                format!("[[opcion_multiple.opciones]] {}.al_acertar", n + 1),
                o.al_acertar.as_deref(),
            ));
            extra.push((
                format!("[[opcion_multiple.opciones]] {}.feedback", n + 1),
                o.feedback.as_deref(),
            ));
        }
    }
    if let Some(t) = &f.predecir_salida {
        for c in t.candidatas.iter().chain(&t.conocidas) {
            extra.push(("[predecir_salida] feedback".into(), Some(&c.feedback)));
        }
        for m in &t.mensajes {
            let campo = "[[predecir_salida.mensajes]].feedback";
            extra.push((campo.into(), Some(&m.feedback)));
        }
    }
    if let Some(t) = &f.compila {
        for m in &t.motivos {
            extra.push(("[[compila.motivos]]".into(), Some(&m.texto)));
            extra.push(("[[compila.motivos]].feedback".into(), m.feedback.as_deref()));
        }
        for s in &t.salidas {
            extra.push(("[[compila.salidas]].feedback".into(), s.feedback.as_deref()));
        }
    }
    if let Some(t) = &f.hueco {
        for h in &t.huecos {
            for a in &h.aceptadas {
                extra.push(("[[hueco.huecos]].aceptadas.nota".into(), a.nota.as_deref()));
            }
            for i in &h.incorrectas {
                extra.push((
                    "[[hueco.huecos]].incorrectas.feedback".into(),
                    Some(&i.feedback),
                ));
            }
        }
    }
    if let Some(t) = &f.ordenar {
        for tr in &t.trampas {
            extra.push(("[[ordenar.trampas]].feedback".into(), Some(&tr.feedback)));
        }
    }
    if let Some(t) = &f.arreglar {
        for a in &t.arreglos {
            extra.push(("[[arreglar.arreglos]].nota".into(), a.nota.as_deref()));
        }
        for a in &t.incorrectos {
            extra.push((
                "[[arreglar.incorrectos]].feedback".into(),
                Some(&a.feedback),
            ));
        }
        for p in &t.propuestas {
            extra.push((
                "[[arreglar.propuestas]].feedback".into(),
                p.feedback.as_deref(),
            ));
        }
    }
    if let Some(t) = &f.elegir_tipo {
        for fila in &t.filas {
            extra.push(("[[elegir_tipo.filas]].dato".into(), Some(&fila.dato)));
            extra.push((
                "[[elegir_tipo.filas]].nota_validos".into(),
                fila.nota_validos.as_deref(),
            ));
            extra.push((
                "[[elegir_tipo.filas]].feedback_general".into(),
                Some(&fila.feedback_general),
            ));
            for d in &fila.desaconsejados {
                extra.push((
                    "[[elegir_tipo.filas]].desaconsejados".into(),
                    Some(&d.feedback),
                ));
            }
        }
    }
    if let Some(t) = &f.encontrar_bug {
        for a in &t.arreglos {
            extra.push(("[[encontrar_bug.arreglos]].nota".into(), a.nota.as_deref()));
        }
        for a in &t.arreglos_incorrectos {
            extra.push((
                "[[encontrar_bug.arreglos_incorrectos]].feedback".into(),
                Some(&a.feedback),
            ));
        }
        for l in &t.lineas_tentadoras {
            extra.push((
                "[[encontrar_bug.lineas_tentadoras]].feedback".into(),
                Some(&l.feedback),
            ));
        }
    }
    if let Some(t) = &f.completar_match {
        for ficha in &t.fichas {
            extra.push((
                "[[completar_match.fichas]].feedback".into(),
                Some(&ficha.feedback),
            ));
        }
        for nota in t.notas.values() {
            extra.push(("[completar_match].notas".into(), Some(nota)));
        }
    }
    if let Some(t) = &f.senalar {
        extra.push(("[senalar].pregunta".into(), Some(&t.pregunta)));
    }
    if let Some(t) = &f.montaje {
        extra.push(("[montaje].invitacion".into(), Some(&t.invitacion)));
    }
    lista.extend(extra.into_iter().filter_map(|(c, t)| t.map(|t| (c, t))));
    lista
}

pub(super) fn coincide(patron: &str, texto: &str) -> bool {
    Regex::new(patron).expect("patrón válido").is_match(texto)
}
