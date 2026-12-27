//! `cargo xtask creditos`: de quién es cada archivo que se publica y con qué licencia (plan 5.13.9).
//!
//! `arte/CREDITOS.toml` apunta cada obra de otra persona (`[[obra]]`) y lo que se ha hecho en el proyecto
//! (`[[propio]]`), con los archivos en los que está. Este módulo:
//!
//! 1. lee el registro ([`leer`]) y lista los archivos del repositorio ([`archivos`]);
//! 2. comprueba que nada se publica sin registrar y que cada licencia se acepta ([`revisar`]);
//! 3. genera `app/static/creditos.json`, para la pantalla Créditos, y `CREDITS.md`, para quien lee el
//!    repositorio ([`generar_json`] y [`generar_md`]).
//!
//! **Rust que se ve aquí:** `encajan_carpetas` compara dos listas con un `match` que separa la
//! primera pieza del resto, y se llama a sí misma con lo que queda (paradas 6 y 8).

use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::generado;

/// El registro, desde la raíz del repositorio.
pub const TOML: &str = "arte/CREDITOS.toml";
/// Lo que leerá la pantalla Créditos.
pub const JSON: &str = "app/static/creditos.json";
/// Lo que lee quien mira el repositorio.
pub const MD: &str = "CREDITS.md";

/// Lo que hay aquí se publica tal cual con la web.
const PUBLICADO: &str = "app/static/";
/// Dónde puede haber algo registrado: lo que se publica y aquello de donde sale.
const CARPETAS: [&str; 3] = ["app/src", "app/static", "arte"];

// ---------------------------------------------------------------------------------------------
// El registro
// ---------------------------------------------------------------------------------------------

/// `arte/CREDITOS.toml`, entero.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Registro {
    pub obra: Vec<Obra>,
    pub propio: Vec<Propio>,
}

/// Una obra de otra persona. Lo que falta queda vacío, para poder decir todo lo que hay que arreglar de
/// una vez.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Obra {
    pub id: String,
    pub titulo: String,
    pub autor: String,
    /// Identificador SPDX: `CC0-1.0`.
    pub licencia: String,
    pub seccion: Option<Seccion>,
    /// La página de la obra, no el enlace de descarga.
    pub origen: String,
    /// El día que se comprobó la licencia: `2026-12-16`.
    pub consultado: String,
    pub cambios: String,
    pub atribucion: String,
    /// Los archivos en los que está. Vacío si todavía no se usa.
    pub usado_en: Option<Vec<String>>,
    /// Lo que falta para poder publicarla.
    pub antes_de_publicar: String,
    /// Para quien mantiene el registro: no sale en los créditos.
    pub nota: String,
}

/// Lo que se ha hecho en el proyecto.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Propio {
    pub titulo: String,
    pub autor: String,
    pub licencia: String,
    /// Sin sección no sale en los créditos: es código de la web, y su licencia ya la dice el repositorio.
    pub seccion: Option<Seccion>,
    pub patrones: Vec<String>,
    pub nota: String,
}

/// Los apartados de la pantalla Créditos, en su orden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Seccion {
    Musica,
    Sonido,
    Imagen,
    Tipografia,
    Herramientas,
}

impl Seccion {
    const TODAS: [Seccion; 5] = [
        Seccion::Musica,
        Seccion::Sonido,
        Seccion::Imagen,
        Seccion::Tipografia,
        Seccion::Herramientas,
    ];

    fn nombre(self) -> &'static str {
        match self {
            Seccion::Musica => "Música",
            Seccion::Sonido => "Sonido",
            Seccion::Imagen => "Imagen",
            Seccion::Tipografia => "Tipografía",
            Seccion::Herramientas => "Herramientas",
        }
    }
}

struct Licencia {
    id: &'static str,
    /// Como se lee en los créditos.
    nombre: &'static str,
    enlace: Option<&'static str>,
}

const CC_BY: &str = "CC-BY-4.0";
const OFL: &str = "OFL-1.1";
/// Una licencia propia sin decidir.
const PENDIENTE: &str = "PENDIENTE";

/// Las licencias de otros que se aceptan (la tabla de 5.13.9). Añadir una es una decisión, no un trámite.
const DE_OTROS: [Licencia; 4] = [
    Licencia {
        id: "CC0-1.0",
        nombre: "CC0 1.0",
        enlace: Some("https://creativecommons.org/publicdomain/zero/1.0/deed.es"),
    },
    Licencia {
        id: CC_BY,
        nombre: "CC BY 4.0",
        enlace: Some("https://creativecommons.org/licenses/by/4.0/deed.es"),
    },
    Licencia {
        id: OFL,
        nombre: "SIL OFL 1.1",
        enlace: Some("https://openfontlicense.org"),
    },
    Licencia {
        id: "LicenseRef-Sonniss-GameAudioGDC",
        nombre: "licencia de Sonniss #GameAudioGDC",
        enlace: Some("https://sonniss.com/gameaudiogdc/"),
    },
];

/// Las del proyecto: una para el arte, la música y los sonidos, y otra para los guiones y el código.
const PROPIAS: [Licencia; 2] = [
    Licencia {
        id: "CC-BY-SA-4.0",
        nombre: "CC BY-SA 4.0",
        enlace: Some("https://creativecommons.org/licenses/by-sa/4.0/deed.es"),
    },
    Licencia {
        id: "MIT OR Apache-2.0",
        nombre: "MIT o Apache-2.0",
        enlace: None,
    },
];

fn ids(licencias: &[Licencia]) -> String {
    let ids: Vec<&str> = licencias.iter().map(|l| l.id).collect();
    ids.join(", ")
}

/// Solo lee. Si falta algo, lo dice [`revisar`].
pub fn leer(texto: &str) -> Result<Registro, String> {
    generado::leer_toml(TOML, texto)
}

// ---------------------------------------------------------------------------------------------
// Los archivos
// ---------------------------------------------------------------------------------------------

/// ¿Encaja la ruta en el patrón? `*` vale por cualquier trozo de un nombre, y `**`, por las carpetas que
/// haga falta: `arte/**/*.svg` son todos los SVG de `arte`.
pub fn encaja(patron: &str, ruta: &str) -> bool {
    let patron: Vec<&str> = patron.split('/').collect();
    let ruta: Vec<&str> = ruta.split('/').collect();
    encajan_carpetas(&patron, &ruta)
}

fn encajan_carpetas(patron: &[&str], ruta: &[&str]) -> bool {
    match (patron, ruta) {
        ([], _) => ruta.is_empty(),
        (["**", resto @ ..], _) => (0..=ruta.len()).any(|n| encajan_carpetas(resto, &ruta[n..])),
        ([primero, resto @ ..], [nombre, dentro @ ..]) => {
            encaja_nombre(primero, nombre) && encajan_carpetas(resto, dentro)
        }
        (_, []) => false,
    }
}

fn encaja_nombre(patron: &str, nombre: &str) -> bool {
    let Some((antes, despues)) = patron.split_once('*') else {
        return patron == nombre;
    };
    nombre.strip_prefix(antes).is_some_and(|resto| {
        // El asterisco puede valer por nada, por una letra, por dos... o por todo lo que queda.
        let cortes = resto.char_indices().map(|(i, _)| i).chain([resto.len()]);
        cortes
            .into_iter()
            .any(|i| encaja_nombre(despues, &resto[i..]))
    })
}

/// Lo que git no guarda, sacado de un `.gitignore`, como patrones desde la raíz del repositorio. Solo mira
/// las líneas que son una ruta (`static/contenido/`): las demás (`node_modules/`, `*.sqlite`) hablan de
/// cosas que no están en las carpetas que se recorren.
pub fn ignorados(gitignore: &str, carpeta: &str) -> Vec<String> {
    gitignore
        .lines()
        .map(|linea| linea.trim().trim_start_matches('/'))
        .filter(|l| !l.starts_with(['#', '!']) && l.trim_end_matches('/').contains('/'))
        .map(|linea| match linea.ends_with('/') {
            true => format!("{carpeta}{linea}**"),
            false => format!("{carpeta}{linea}"),
        })
        .collect()
}

/// Los archivos del repositorio que pueden estar en el registro, con `/` y en orden: el mismo resultado en
/// Windows y en Linux.
pub fn archivos(raiz: &Path) -> Result<BTreeSet<String>, String> {
    let mut fuera = ignorados(&generado::leer_texto(raiz, ".gitignore")?, "");
    fuera.extend(ignorados(
        &generado::leer_texto(raiz, "app/.gitignore")?,
        "app/",
    ));
    let mut encontrados = BTreeSet::new();
    for carpeta in CARPETAS {
        recorrer(&raiz.join(carpeta), carpeta, &mut encontrados)
            .map_err(|e| format!("no se pudo recorrer {carpeta}: {e}"))?;
    }
    encontrados.retain(|archivo| !fuera.iter().any(|patron| encaja(patron, archivo)));
    // También se publica, y la primera vez todavía no existe.
    encontrados.insert(JSON.into());
    Ok(encontrados)
}

fn recorrer(carpeta: &Path, ruta: &str, lista: &mut BTreeSet<String>) -> std::io::Result<()> {
    for entrada in fs::read_dir(carpeta)? {
        let entrada = entrada?;
        let suya = format!("{ruta}/{}", entrada.file_name().to_string_lossy());
        match entrada.file_type()?.is_dir() {
            true => recorrer(&entrada.path(), &suya, lista)?,
            false => {
                lista.insert(suya);
            }
        }
    }
    Ok(())
}

/// De una lista de archivos, los que se publican con la web.
pub fn publicados(archivos: &BTreeSet<String>) -> impl Iterator<Item = &String> {
    archivos.iter().filter(|a| a.starts_with(PUBLICADO))
}

// ---------------------------------------------------------------------------------------------
// La revisión
// ---------------------------------------------------------------------------------------------

/// Lo que hay que arreglar ya y lo que puede esperar hasta que se publique.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Revision {
    pub errores: Vec<String>,
    pub avisos: Vec<String>,
}

/// Comprueba el registro y que todos los archivos publicados están en él. Si es para publicar, los avisos
/// son errores.
pub fn revisar(registro: &Registro, archivos: &BTreeSet<String>, publicacion: bool) -> Revision {
    let mut revision = Revision::default();
    let mut vistos = BTreeSet::new();
    for (i, obra) in registro.obra.iter().enumerate() {
        let quien = match obra.id.is_empty() {
            true => format!("la obra n.º {}", i + 1),
            false => format!("«{}»", obra.id),
        };
        if !obra.id.is_empty() && !vistos.insert(&obra.id) {
            let mensaje = format!("{quien} está dos veces: cada obra necesita su propio `id`");
            revision.errores.push(mensaje);
        }
        revisar_obra(obra, &quien, &mut revision);
        let usado_en = obra.usado_en.iter().flatten();
        buscar_archivos(&quien, usado_en, archivos, &mut revision);
    }
    for (i, propio) in registro.propio.iter().enumerate() {
        let quien = match propio.titulo.is_empty() {
            true => format!("lo propio n.º {}", i + 1),
            false => format!("«{}»", propio.titulo),
        };
        revisar_propio(propio, &quien, &mut revision);
        buscar_archivos(&quien, &propio.patrones, archivos, &mut revision);
    }

    let usados = registro.obra.iter().flat_map(|o| &o.usado_en).flatten();
    let patrones: Vec<&String> = usados
        .chain(registro.propio.iter().flat_map(|p| &p.patrones))
        .collect();
    for archivo in publicados(archivos) {
        if !patrones.iter().any(|patron| encaja(patron, archivo)) {
            revision.errores.push(format!(
                "{archivo} se publica y no está registrado: añádelo a `usado_en` si es de otra persona, o a \
                 los `patrones` de un [[propio]] si se ha hecho aquí"
            ));
        }
    }
    if publicacion {
        revision.errores.append(&mut revision.avisos);
    }
    revision
}

/// Los campos obligatorios que están vacíos.
fn faltan(campos: &[(&str, bool)]) -> Vec<String> {
    let vacios = campos.iter().filter(|(_, vacio)| *vacio);
    vacios
        .map(|(campo, _)| format!("falta `{campo}`"))
        .collect()
}

fn revisar_obra(obra: &Obra, quien: &str, revision: &mut Revision) {
    let mut errores = faltan(&[
        ("id", obra.id.is_empty()),
        ("titulo", obra.titulo.is_empty()),
        ("autor", obra.autor.is_empty()),
        ("licencia", obra.licencia.is_empty()),
        ("seccion", obra.seccion.is_none()),
        ("origen", obra.origen.is_empty()),
        ("consultado", obra.consultado.is_empty()),
    ]);
    if obra.usado_en.is_none() {
        errores.push("falta `usado_en`. Si todavía no se usa, `usado_en = []`".into());
    }
    let fecha = Regex::new(r"^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$").expect("vale");
    if !obra.consultado.is_empty() && !fecha.is_match(&obra.consultado) {
        errores.push(format!(
            "`consultado` es una fecha como 2026-12-16, y pone «{}»",
            obra.consultado
        ));
    }

    let en_uso = obra.usado_en.as_ref().is_some_and(|u| !u.is_empty());
    let pendiente = !obra.antes_de_publicar.is_empty();
    if pendiente && en_uso {
        revision.avisos.push(format!(
            "{quien}, antes de publicar: {}",
            obra.antes_de_publicar
        ));
    }
    let aceptada = DE_OTROS.iter().any(|l| l.id == obra.licencia);
    // Una licencia que no se acepta solo pasa mientras diga cómo se va a quitar.
    if !aceptada && !pendiente && !obra.licencia.is_empty() {
        errores.push(format!(
            "la licencia {} no se acepta (plan 5.13.9). Valen: {}. Si es solo una prueba, di en \
             `antes_de_publicar` por qué se va a cambiar",
            obra.licencia,
            ids(&DE_OTROS)
        ));
    }
    if aceptada && !obra.origen.is_empty() && !obra.origen.starts_with("https://") {
        errores.push(format!(
            "`origen` es la dirección de la página de la obra, y pone «{}»",
            obra.origen
        ));
    }
    if obra.licencia == CC_BY && obra.atribucion.is_empty() {
        errores.push(
            "la licencia CC BY obliga a citar al autor. Falta `atribucion`: «“título” de autor (enlace), con \
             licencia CC BY 4.0»"
                .into(),
        );
    }
    let con_texto = |usado_en: &Vec<String>| usado_en.iter().any(|a| a.ends_with(".txt"));
    if obra.licencia == OFL && en_uso && !obra.usado_en.as_ref().is_some_and(con_texto) {
        errores.push(
            "la licencia OFL obliga a publicar su texto con la fuente. Falta su OFL.txt en `usado_en`"
                .into(),
        );
    }
    let errores = errores.into_iter().map(|e| format!("{quien}: {e}"));
    revision.errores.extend(errores);
}

fn revisar_propio(propio: &Propio, quien: &str, revision: &mut Revision) {
    let mut errores = faltan(&[
        ("titulo", propio.titulo.is_empty()),
        ("autor", propio.autor.is_empty()),
        ("licencia", propio.licencia.is_empty()),
        ("patrones", propio.patrones.is_empty()),
    ]);
    if propio.licencia == PENDIENTE {
        let aviso = format!("{quien}, antes de publicar: decidir su licencia");
        revision.avisos.push(aviso);
    } else if !propio.licencia.is_empty() && !PROPIAS.iter().any(|l| l.id == propio.licencia) {
        errores.push(format!(
            "la licencia {} no es de las del proyecto (plan 5.13.9): {}",
            propio.licencia,
            ids(&PROPIAS)
        ));
    }
    let errores = errores.into_iter().map(|e| format!("{quien}: {e}"));
    revision.errores.extend(errores);
}

/// Cada ruta tiene que ser de algún archivo: si no, seguramente se ha borrado o ha cambiado de nombre.
fn buscar_archivos<'a>(
    quien: &str,
    patrones: impl IntoIterator<Item = &'a String>,
    archivos: &BTreeSet<String>,
    revision: &mut Revision,
) {
    for patron in patrones {
        if !archivos.iter().any(|archivo| encaja(patron, archivo)) {
            let donde = CARPETAS.join(", ");
            revision.errores.push(format!(
                "{quien}: no hay ningún archivo en {patron} (se busca en {donde})"
            ));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Lo que se genera
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct Creditos<'a> {
    secciones: Vec<Apartado<'a>>,
}

/// Un apartado de los créditos, con algo dentro.
#[derive(Debug, Serialize)]
struct Apartado<'a> {
    id: Seccion,
    nombre: &'static str,
    obras: Vec<Credito<'a>>,
}

/// Lo que se lee de una obra. Ni notas ni rutas: eso se queda en el registro.
#[derive(Debug, Serialize)]
struct Credito<'a> {
    titulo: &'a str,
    autor: &'a str,
    licencia: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    enlace_licencia: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origen: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cambios: Option<&'a str>,
    /// El texto exacto que pide la licencia.
    #[serde(skip_serializing_if = "Option::is_none")]
    atribucion: Option<&'a str>,
    /// Hecha en el proyecto.
    propia: bool,
}

/// El nombre de una licencia y su enlace. De una que no se conoce, su identificador.
fn licencia(id: &str) -> (&str, Option<&'static str>) {
    let conocida = DE_OTROS.iter().chain(&PROPIAS).find(|l| l.id == id);
    conocida.map_or((id, None), |l| (l.nombre, l.enlace))
}

/// Los apartados con lo que está en uso: primero lo de otras personas, que es a quien hay que citar.
fn apartados(registro: &Registro) -> Vec<Apartado<'_>> {
    let en = |seccion: Seccion| {
        let de_otros = registro
            .obra
            .iter()
            .filter(|o| o.seccion == Some(seccion) && o.usado_en.iter().flatten().count() > 0)
            .map(|obra| {
                let (nombre, enlace) = licencia(&obra.licencia);
                Credito {
                    titulo: &obra.titulo,
                    autor: &obra.autor,
                    licencia: nombre,
                    enlace_licencia: enlace,
                    // Lo que no es una dirección es una ruta de este equipo.
                    origen: Some(obra.origen.as_str()).filter(|o| o.starts_with("https://")),
                    cambios: Some(obra.cambios.as_str()).filter(|t| !t.is_empty()),
                    atribucion: Some(obra.atribucion.as_str()).filter(|t| !t.is_empty()),
                    propia: false,
                }
            });
        let propias = registro
            .propio
            .iter()
            .filter(|p| p.seccion == Some(seccion))
            .map(|propio| {
                let (nombre, enlace) = licencia(&propio.licencia);
                Credito {
                    titulo: &propio.titulo,
                    autor: &propio.autor,
                    licencia: nombre,
                    enlace_licencia: enlace,
                    origen: None,
                    cambios: None,
                    atribucion: None,
                    propia: true,
                }
            });
        Apartado {
            id: seccion,
            nombre: seccion.nombre(),
            obras: de_otros.chain(propias).collect(),
        }
    };
    let todos = Seccion::TODAS.into_iter().map(en);
    todos.filter(|a| !a.obras.is_empty()).collect()
}

/// Lo que leerá la pantalla Créditos: `{ "secciones": [{ "id", "nombre", "obras": [...] }] }`.
pub fn generar_json(registro: &Registro) -> Result<String, String> {
    let creditos = Creditos {
        secciones: apartados(registro),
    };
    let texto = serde_json::to_string_pretty(&creditos).map_err(|e| e.to_string())?;
    Ok(texto + "\n")
}

/// Los mismos créditos, para leerlos en el repositorio.
pub fn generar_md(registro: &Registro) -> String {
    let mut md = format!(
        "<!-- GENERADO por `cargo xtask creditos` desde `{TOML}`. No lo edites a mano: cambia el\n     \
         registro y vuelve a ejecutar la orden. La CI falla si este archivo no está al día. -->\n\n\
         # Créditos\n\n\
         Las obras de otras personas que usa Revientacajas y lo que se ha hecho en el proyecto, con su licencia.\n\n\
         El código va con la licencia «MIT o Apache-2.0», a elección de quien lo usa ([MIT](LICENSE-MIT),\n\
         [Apache-2.0](LICENSE-APACHE)). El contenido didáctico, el arte, la música y los sonidos propios, con\n\
         CC BY-SA 4.0 ([texto completo](contenido/LICENSE)).\n"
    );
    for apartado in apartados(registro) {
        let _ = write!(md, "\n## {}\n\n", apartado.nombre);
        for credito in apartado.obras {
            let _ = write!(md, "- **{}**, de {}. ", credito.titulo, credito.autor);
            let _ = match credito.enlace_licencia {
                Some(enlace) => write!(md, "Licencia: [{}]({enlace}).", credito.licencia),
                None => write!(md, "Licencia: {}.", credito.licencia),
            };
            if let Some(origen) = credito.origen {
                let _ = write!(md, " [Página de la obra]({origen}).");
            }
            if let Some(atribucion) = credito.atribucion {
                let _ = write!(md, " {}.", atribucion.trim_end_matches('.'));
            }
            if let Some(cambios) = credito.cambios {
                let _ = write!(md, " Cambios: {cambios}");
            }
            md.push('\n');
        }
    }
    md
}
