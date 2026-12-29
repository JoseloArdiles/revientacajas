//! Fase 1 (6.8.2): leer los TOML del contenido y traducir al español los errores de lectura.
//!
//! El lector de TOML (`toml` con `serde`) da mensajes en inglés como
//! ``unknown field `aceptada`, expected one of `texto`, `nota` ``. Aquí se convierten en
//! «el campo «aceptada» no existe aquí. ¿Querías decir «aceptadas»?», con la línea del archivo.
//!
//! **Rust que se ve aquí:** [`LaminaLeida`] es genérica: la misma pieza vale para un guion y para
//! un minijuego (parada 12). [`Contenido::retos`] devuelve un iterador, no una lista, y quien lo
//! pide decide si lo recorre entero (parada 15).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use memoria::{Guion, Minijuego};
use regex::Regex;
use serde::de::DeserializeOwned;
use taller::Escribano;

use super::Problemas;
use super::catalogos::{Catalogos, Leido};
use super::codigo::sin_pruebas;
use super::coleccion::Coleccion;
use super::distrito::DistritoFuente;
use super::escena::{self, EscenaLeida};
use super::fuente::RetoFuente;
use super::plan::{self, PlanLeido};
use super::plantillas::{self, Variante};

/// Todo el contenido leído de una carpeta con la forma de `contenido/`.
#[derive(Debug)]
pub struct Contenido {
    /// La carpeta del contenido (`contenido/` o una de pruebas).
    pub raiz: PathBuf,
    pub catalogos: Catalogos,
    /// El traductor de los mensajes de `rustc`, con las reglas de `errores-rustc.toml`.
    pub escribano: Escribano,
    pub coleccion: Coleccion,
    pub distritos: Vec<Distrito>,
}

/// Una carpeta de `contenido/distritos/`, leída.
#[derive(Debug)]
pub struct Distrito {
    /// El nombre de la carpeta: `05-el-puerto`.
    pub carpeta: String,
    /// Dónde está en este equipo.
    pub disco: PathBuf,
    /// La ruta de `distrito.toml`, para los mensajes.
    pub ruta: String,
    /// El texto de `distrito.toml` tal cual.
    pub texto: String,
    pub fuente: DistritoFuente,
    /// Los de `retos/`, los de `caja-distrito/` y los que salen de `plantillas/`.
    pub retos: Vec<RetoLeido>,
    pub guiones: Vec<LaminaLeida<Guion>>,
    pub minijuegos: Vec<LaminaLeida<Minijuego>>,
    /// El plan del Jefe, si `distrito.toml` dice cuál es.
    pub plan: Option<PlanLeido>,
    /// Las de `escenas/`, por orden de su `id`.
    pub escenas: Vec<EscenaLeida>,
}

impl Distrito {
    /// ¿Solo se sabe que existe? Así están las paradas que aún no se han empezado a escribir.
    pub fn solo_apuntado(&self) -> bool {
        let f = &self.fuente;
        !f.publicado
            && f.plan.is_none()
            && f.cajas.is_empty()
            && f.caja_del_distrito.is_none()
            && f.fases.is_empty()
            && self.retos.is_empty()
            && self.guiones.is_empty()
            && self.minijuegos.is_empty()
            && self.escenas.is_empty()
    }
}

/// Un guion o un minijuego, con lo que hace falta para los mensajes.
#[derive(Debug, Clone)]
pub struct LaminaLeida<T> {
    pub ruta: String,
    pub archivo: String,
    /// El texto del TOML tal cual (para buscar comentarios `# lint: permitir`).
    pub texto: String,
    pub lamina: T,
}

/// Un reto leído: su archivo, su texto tal cual y lo que significa.
#[derive(Debug, Clone)]
pub struct RetoLeido {
    /// Ruta para los mensajes: desde la raíz del repositorio y con `/`.
    pub ruta: String,
    /// El nombre del archivo, sin carpeta: `R05.51-cuantas-veces-se-vacia.toml`.
    pub archivo: String,
    /// Está en `caja-distrito/` y no en `retos/`.
    pub de_la_caja: bool,
    /// Sale de una plantilla de `plantillas/`.
    pub variante: Option<Variante>,
    /// Es uno de los pasos de un montaje: su programa es el de la caja, más largo de lo normal.
    pub es_paso: bool,
    pub distrito: String,
    /// El texto del TOML tal cual (para buscar comentarios `# lint: permitir`).
    pub texto: String,
    pub fuente: RetoFuente,
}

impl Contenido {
    /// Los de todos los distritos, también los que salen de una plantilla.
    pub fn retos(&self) -> impl Iterator<Item = &RetoLeido> {
        self.distritos.iter().flat_map(|d| d.retos.iter())
    }

    pub fn buscar(&self, id: &str) -> Option<&RetoLeido> {
        self.retos().find(|r| r.fuente.id == id)
    }

    pub fn guiones(&self) -> impl Iterator<Item = &LaminaLeida<Guion>> {
        self.distritos.iter().flat_map(|d| d.guiones.iter())
    }

    pub fn guion(&self, id: &str) -> Option<&Guion> {
        self.guiones().map(|g| &g.lamina).find(|g| g.id == id)
    }
}

/// Lee los catálogos, y de cada distrito su `distrito.toml`, sus retos y sus láminas. Los archivos
/// que no se pueden leer se apuntan en `problemas` y se saltan; el resto sigue.
pub fn leer(raiz: &Path, repo: &Path, problemas: &mut Problemas) -> Contenido {
    let catalogos = Catalogos {
        conceptos: leer_catalogo(raiz, repo, "conceptos", problemas),
        malentendidos: leer_catalogo(raiz, repo, "malentendidos", problemas),
        libro: leer_catalogo(raiz, repo, "libro", problemas),
        errores: leer_opcional(raiz, repo, "errores-rustc", problemas),
        glosario: leer_opcional(raiz, repo, "glosario", problemas),
    };
    // Si un patrón no vale, lo dice la validación, con su sitio: aquí basta con seguir sin traductor.
    let escribano = Escribano::nuevo(&catalogos.errores.fuente.articulos()).unwrap_or_default();
    let mut contenido = Contenido {
        raiz: raiz.to_path_buf(),
        catalogos,
        escribano,
        coleccion: Coleccion {
            logros: leer_opcional(raiz, repo, "logros", problemas),
            cosmeticos: leer_opcional(raiz, repo, "cosmeticos", problemas),
            renombres: leer_opcional(raiz, repo, "renombres", problemas),
        },
        distritos: Vec::new(),
    };
    let carpeta_distritos = raiz.join("distritos");
    let Ok(entradas) = fs::read_dir(&carpeta_distritos) else {
        problemas.error(
            &mostrar(&carpeta_distritos, repo),
            "",
            "no existe la carpeta de los distritos",
        );
        return contenido;
    };
    let mut carpetas: Vec<PathBuf> = entradas
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    carpetas.sort();

    for carpeta in carpetas {
        let nombre = nombre_de(&carpeta);
        let ruta_distrito = carpeta.join("distrito.toml");
        let ruta_mostrar = mostrar(&ruta_distrito, repo);
        if !ruta_distrito.is_file() {
            problemas.error(
                &ruta_mostrar,
                "",
                "falta el archivo distrito.toml de este distrito",
            );
            continue;
        }
        let Some((texto, mut fuente)) =
            leer_toml::<DistritoFuente>(&ruta_distrito, repo, problemas)
        else {
            continue;
        };
        revisar_directiva(&ruta_distrito, repo, "distrito.schema.json", problemas);
        let mut retos = leer_retos(&carpeta, "retos", &nombre, repo, problemas);
        retos.extend(leer_retos(
            &carpeta,
            "caja-distrito",
            &nombre,
            repo,
            problemas,
        ));
        marcar_pasos(&mut retos);
        copiar_archivos(&mut retos, problemas);
        let mut de_plantilla: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for reto in leer_retos(&carpeta, "plantillas", &nombre, repo, problemas) {
            for (fuente, variante) in plantillas::variantes(&reto.fuente, &reto.ruta, problemas) {
                let suyas = de_plantilla.entry(variante.plantilla.clone()).or_default();
                suyas.push(fuente.id.clone());
                retos.push(RetoLeido {
                    fuente,
                    variante: Some(variante),
                    ..reto.clone()
                });
            }
        }
        for ranura in fuente.cajas.iter_mut().flat_map(|c| &mut c.ranuras) {
            plantillas::desplegar(&mut ranura.variantes, &de_plantilla);
        }
        // Si no existe, lo dice la validación del distrito.
        let plan = fuente.plan.as_ref().map(|nombre| carpeta.join(nombre));
        let plan = plan
            .filter(|archivo| archivo.is_file())
            .and_then(|archivo| {
                let texto = leer_texto(&archivo, repo, problemas)?;
                plan::leer(&texto, &mostrar(&archivo, repo), problemas)
            });
        contenido.distritos.push(Distrito {
            plan,
            escenas: leer_escenas(&carpeta.join("escenas"), &nombre, repo, problemas),
            carpeta: nombre,
            ruta: ruta_mostrar,
            texto,
            fuente,
            retos,
            guiones: leer_laminas(
                &carpeta.join("guiones"),
                memoria::leer_toml,
                repo,
                problemas,
            ),
            minijuegos: leer_laminas(
                &carpeta.join("minijuegos"),
                memoria::leer_minijuego,
                repo,
                problemas,
            ),
            disco: carpeta,
        });
    }
    contenido
}

fn leer_catalogo<T: DeserializeOwned + Default>(
    raiz: &Path,
    repo: &Path,
    nombre: &str,
    problemas: &mut Problemas,
) -> Leido<T> {
    let archivo = raiz.join(format!("{nombre}.toml"));
    let ruta = mostrar(&archivo, repo);
    if !archivo.is_file() {
        problemas.error(
            &ruta,
            "",
            "falta este catálogo: los retos citan lo que hay en él",
        );
        return Leido {
            ruta,
            ..Leido::default()
        };
    }
    let (texto, fuente) = leer_toml(&archivo, repo, problemas).unwrap_or_default();
    revisar_directiva(&archivo, repo, &format!("{nombre}.schema.json"), problemas);
    Leido {
        ruta,
        texto,
        fuente,
    }
}

/// Como [`leer_catalogo`], para lo que no hace falta para jugar: si no está, queda vacío.
fn leer_opcional<T: DeserializeOwned + Default>(
    raiz: &Path,
    repo: &Path,
    nombre: &str,
    problemas: &mut Problemas,
) -> Leido<T> {
    if raiz.join(format!("{nombre}.toml")).is_file() {
        leer_catalogo(raiz, repo, nombre, problemas)
    } else {
        Leido::default()
    }
}

fn leer_retos(
    distrito: &Path,
    carpeta: &str,
    nombre: &str,
    repo: &Path,
    problemas: &mut Problemas,
) -> Vec<RetoLeido> {
    let mut retos = Vec::new();
    for archivo in archivos(&distrito.join(carpeta), "toml", repo, problemas) {
        if let Some((texto, fuente)) = leer_toml::<RetoFuente>(&archivo, repo, problemas) {
            revisar_directiva(&archivo, repo, "reto.schema.json", problemas);
            retos.push(RetoLeido {
                ruta: mostrar(&archivo, repo),
                archivo: nombre_de(&archivo),
                de_la_caja: carpeta == "caja-distrito",
                variante: None,
                es_paso: false,
                distrito: nombre.to_string(),
                texto,
                fuente,
            });
        }
    }
    retos
}

fn marcar_pasos(retos: &mut [RetoLeido]) {
    let pasos: BTreeSet<String> = retos
        .iter()
        .filter_map(|r| r.fuente.montaje.as_ref())
        .flat_map(|m| m.pasos.iter().cloned())
        .collect();
    for reto in retos {
        reto.es_paso = pasos.contains(&reto.fuente.id);
    }
}

/// Los archivos con `de = "PF1"` son los que se escribieron en ese reto: se copian de su solución. En el taller van
/// con sus pruebas; en los demás retos, sin ellas, que solo alargan lo que hay que leer.
fn copiar_archivos(retos: &mut [RetoLeido], problemas: &mut Problemas) {
    let hechos: BTreeMap<(String, String), String> = retos
        .iter()
        .filter(|r| r.fuente.escribir.is_some())
        .flat_map(|r| {
            let suyos = r.fuente.archivo.iter().filter(|a| a.de.is_none());
            suyos.map(|a| ((r.fuente.id.clone(), a.ruta.clone()), a.contenido.clone()))
        })
        .collect();
    for reto in retos {
        let del_taller = reto.fuente.escribir.is_some();
        for archivo in &mut reto.fuente.archivo {
            let campo = format!("[[archivo]] {}", archivo.ruta);
            let Some(de) = &archivo.de else {
                if archivo.contenido.is_empty() {
                    problemas.error(
                        &reto.ruta,
                        campo,
                        "falta su `contenido`, o de qué reto es (`de`)",
                    );
                }
                continue;
            };
            if !archivo.contenido.is_empty() || archivo.plantilla.is_some() {
                let mensaje = "con `de` sobran `contenido` y `plantilla`: se copia de allí";
                problemas.error(&reto.ruta, campo, mensaje);
                continue;
            }
            match hechos.get(&(de.clone(), archivo.ruta.clone())) {
                Some(contenido) if del_taller => archivo.contenido.clone_from(contenido),
                Some(contenido) => archivo.contenido = sin_pruebas(contenido),
                None => {
                    let mensaje = format!("no se escribe en {de}, o no hay tal reto de escribir");
                    problemas.error(&reto.ruta, campo, mensaje);
                }
            }
        }
    }
}

/// Los guiones o los minijuegos de una carpeta. Los lee su propio motor, el *crate* `memoria`.
fn leer_laminas<T>(
    carpeta: &Path,
    leer: fn(&str) -> Result<T, String>,
    repo: &Path,
    problemas: &mut Problemas,
) -> Vec<LaminaLeida<T>> {
    let mut laminas = Vec::new();
    for archivo in archivos(carpeta, "toml", repo, problemas) {
        let ruta = mostrar(&archivo, repo);
        let Some(texto) = leer_texto(&archivo, repo, problemas) else {
            continue;
        };
        match leer(&texto) {
            Ok(lamina) => laminas.push(LaminaLeida {
                ruta,
                archivo: nombre_de(&archivo),
                texto,
                lamina,
            }),
            Err(error) => problemas.error(&ruta, "", error),
        }
    }
    laminas
}

/// Las escenas de un distrito. Cada una se llama como su archivo.
fn leer_escenas(
    carpeta: &Path,
    distrito: &str,
    repo: &Path,
    problemas: &mut Problemas,
) -> Vec<EscenaLeida> {
    let archivos = archivos(carpeta, "md", repo, problemas).into_iter();
    let escenas = archivos.filter_map(|archivo| {
        let texto = leer_texto(&archivo, repo, problemas)?;
        let nombre = nombre_de(&archivo);
        let id = nombre.trim_end_matches(".md");
        escena::leer(&texto, &mostrar(&archivo, repo), id, distrito, problemas)
    });
    escenas.collect()
}

/// Los archivos de una carpeta con esa extensión, por orden de nombre. Si no existe, ninguno.
fn archivos(
    carpeta: &Path,
    extension: &str,
    repo: &Path,
    problemas: &mut Problemas,
) -> Vec<PathBuf> {
    let Ok(entradas) = fs::read_dir(carpeta) else {
        return Vec::new();
    };
    let mut archivos: Vec<PathBuf> = entradas.filter_map(Result::ok).map(|e| e.path()).collect();
    archivos.sort();
    archivos.retain(|archivo| {
        let vale = archivo.extension().is_some_and(|e| e == extension);
        if !vale {
            problemas.aviso(
                &mostrar(archivo, repo),
                "",
                format!("aquí solo se leen archivos .{extension}: este se ignora"),
            );
        }
        vale
    });
    archivos
}

fn nombre_de(ruta: &Path) -> String {
    ruta.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// La primera línea de cada TOML del contenido dice qué esquema usar: `#:schema ruta`. Es la
/// directiva de Taplo, el motor de la extensión Even Better TOML de VS Code. Las reglas de
/// `.taplo.toml` deberían bastar, pero en Windows Taplo 0.10 no las aplica (compara los patrones
/// con la ruta de la URL, que empieza por `/C:/`), así que cada archivo lo dice él mismo.
fn revisar_directiva(archivo: &Path, repo: &Path, esquema: &str, problemas: &mut Problemas) {
    let destino = repo.join("contenido/esquema").join(esquema);
    let relativa = ruta_relativa(archivo.parent().unwrap_or(repo), &destino);
    let esperada = format!("#:schema {relativa}");
    let primera = fs::read_to_string(archivo)
        .ok()
        .and_then(|t| t.lines().next().map(str::to_string))
        .unwrap_or_default();
    if primera.trim_end() != esperada {
        problemas.error(
            &mostrar(archivo, repo),
            "línea 1",
            format!(
                "la primera línea tiene que ser «{esperada}»: así VS Code sabe con qué esquema comprobar el archivo mientras lo escribes"
            ),
        );
    }
}

/// La ruta de `destino` vista desde la carpeta `desde`, con `/`: `../../../esquema/reto.schema.json`.
fn ruta_relativa(desde: &Path, destino: &Path) -> String {
    let desde: Vec<_> = desde.components().collect();
    let destino_partes: Vec<_> = destino.components().collect();
    let comunes = desde
        .iter()
        .zip(&destino_partes)
        .take_while(|(a, b)| a == b)
        .count();
    let mut partes: Vec<String> = vec!["..".to_string(); desde.len() - comunes];
    partes.extend(
        destino_partes[comunes..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    partes.join("/")
}

/// Ruta para enseñar en los mensajes: relativa al repositorio y con `/` también en Windows.
pub fn mostrar(ruta: &Path, repo: &Path) -> String {
    ruta.strip_prefix(repo)
        .unwrap_or(ruta)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Lee un archivo de texto: UTF-8 sin BOM y finales de línea LF.
fn leer_texto(ruta: &Path, repo: &Path, problemas: &mut Problemas) -> Option<String> {
    let mostrar = mostrar(ruta, repo);
    let bytes = match fs::read(ruta) {
        Ok(bytes) => bytes,
        Err(e) => {
            problemas.error(&mostrar, "", format!("no se pudo leer: {e}"));
            return None;
        }
    };
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        problemas.error(
            &mostrar,
            "",
            "empieza con una marca BOM: guárdalo como «UTF-8» sin BOM (en VS Code, abajo a la derecha)",
        );
        return None;
    }
    let Ok(texto) = String::from_utf8(bytes) else {
        problemas.error(&mostrar, "", "no está en UTF-8: guárdalo como «UTF-8»");
        return None;
    };
    if texto.contains('\r') {
        problemas.error(
            &mostrar,
            "",
            "tiene finales de línea de Windows (CRLF): guárdalo con LF (en VS Code, abajo a la derecha)",
        );
        return None;
    }
    Some(texto)
}

/// Lee un TOML con la forma que pide `T`.
fn leer_toml<T: DeserializeOwned>(
    ruta: &Path,
    repo: &Path,
    problemas: &mut Problemas,
) -> Option<(String, T)> {
    let texto = leer_texto(ruta, repo, problemas)?;
    match toml::from_str::<T>(&texto) {
        Ok(valor) => Some((texto, valor)),
        Err(error) => {
            let (linea, mensaje) = traducir_error(error.message(), error.span(), &texto);
            let donde = match linea {
                Some((numero, contenido)) => format!("línea {numero} («{contenido}»)"),
                None => String::new(),
            };
            problemas.error(&mostrar(ruta, repo), donde, mensaje);
            None
        }
    }
}

/// Convierte un mensaje de `toml`/`serde` en uno en español, con la línea del archivo.
pub fn traducir_error(
    mensaje: &str,
    tramo: Option<std::ops::Range<usize>>,
    texto: &str,
) -> (Option<(usize, String)>, String) {
    let linea = tramo.map(|t| {
        let inicio = t.start.min(texto.len());
        let numero = texto[..inicio].matches('\n').count() + 1;
        let contenido = texto
            .lines()
            .nth(numero - 1)
            .unwrap_or("")
            .trim()
            .chars()
            .take(60)
            .collect::<String>();
        (numero, contenido)
    });
    (linea, traducir_mensaje(mensaje))
}

fn traducir_mensaje(mensaje: &str) -> String {
    let mensaje = mensaje.trim();
    let entre_comillas = |texto: &str| -> Vec<String> {
        let patron = Regex::new(r"`([^`]*)`").expect("patrón válido");
        patron
            .captures_iter(texto)
            .map(|c| c[1].to_string())
            .collect()
    };

    if let Some(resto) = mensaje.strip_prefix("unknown field ") {
        let nombres = entre_comillas(resto);
        let Some((campo, validos)) = nombres.split_first() else {
            return mensaje.to_string();
        };
        let mut texto = format!("el campo «{campo}» no existe aquí.");
        match parecido(campo, validos) {
            Some(sugerencia) => texto.push_str(&format!(" ¿Querías decir «{sugerencia}»?")),
            None if validos.is_empty() => texto.push_str(" Esta tabla no admite campos."),
            None => texto.push_str(&format!(
                " Los campos posibles son: {}.",
                validos.join(", ")
            )),
        }
        return texto;
    }
    if let Some(resto) = mensaje.strip_prefix("missing field ") {
        let nombres = entre_comillas(resto);
        if let Some(campo) = nombres.first() {
            return format!(
                "falta el campo obligatorio «{campo}» en esta tabla (o en la cabecera del reto, si \
                 la línea es la primera)"
            );
        }
    }
    if let Some(resto) = mensaje.strip_prefix("unknown variant ") {
        let nombres = entre_comillas(resto);
        if let Some((valor, validos)) = nombres.split_first() {
            let mut texto = format!("el valor «{valor}» no es válido aquí.");
            match parecido(valor, validos) {
                Some(sugerencia) => texto.push_str(&format!(" ¿Querías decir «{sugerencia}»?")),
                None => texto.push_str(&format!(" Valores posibles: {}.", validos.join(", "))),
            }
            return texto;
        }
    }
    if let Some(resto) = mensaje.strip_prefix("duplicate field ")
        && let Some(campo) = entre_comillas(resto).first()
    {
        return format!("el campo «{campo}» está repetido: déjalo una sola vez");
    }
    if let Some(resto) = mensaje.strip_prefix("invalid type: ")
        && let Some((tiene, espera)) = resto.split_once(", expected ")
    {
        return format!(
            "tipo equivocado: aquí va {}, y hay {}",
            tipo_en_espanol(espera),
            tipo_en_espanol(tiene)
        );
    }
    if let Some(resto) = mensaje.strip_prefix("invalid length ")
        && let Some((tiene, espera)) = resto.split_once(", expected ")
    {
        return format!("la lista tiene {tiene} elementos y se esperaba {espera}");
    }
    // Errores de sintaxis del propio TOML: se deja el original, que es preciso, con una ayuda.
    format!("el TOML está mal escrito ({mensaje}). Revisa comillas, corchetes y signos «=»")
}

fn tipo_en_espanol(texto: &str) -> String {
    let texto = texto.trim();
    if texto.starts_with("string") || texto == "a string" {
        return format!("un texto ({texto})");
    }
    if texto.starts_with("integer") || texto.starts_with("u32") || texto.starts_with("u64") {
        return format!("un número entero ({texto})");
    }
    if texto.starts_with("boolean") || texto == "a boolean" {
        return "`true` o `false`".to_string();
    }
    if texto.contains("sequence") {
        return "una lista entre corchetes `[...]`".to_string();
    }
    if texto.contains("map") || texto.starts_with("struct") {
        return "una tabla".to_string();
    }
    texto.to_string()
}

/// El nombre válido más parecido a `escrito`, si se parece lo bastante (distancia de edición).
pub fn parecido(escrito: &str, validos: &[String]) -> Option<String> {
    validos
        .iter()
        .map(|v| (distancia(escrito, v), v))
        .filter(|(d, v)| *d <= 2.max(v.chars().count() / 3))
        .min_by_key(|(d, _)| *d)
        .map(|(_, v)| v.clone())
}

/// Distancia de Levenshtein, por caracteres.
fn distancia(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut previa: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut actual = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let cambio = previa[j] + usize::from(ca != cb);
            actual[j + 1] = cambio.min(previa[j + 1] + 1).min(actual[j] + 1);
        }
        previa = actual;
    }
    previa[b.len()]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_ruta_relativa_sube_y_baja() {
        let desde = Path::new("/repo/contenido/distritos/05-el-puerto/retos");
        let destino = Path::new("/repo/contenido/esquema/reto.schema.json");
        assert_eq!(
            ruta_relativa(desde, destino),
            "../../../esquema/reto.schema.json"
        );
    }

    #[test]
    fn traduce_un_campo_mal_escrito_y_sugiere() {
        let texto = traducir_mensaje(
            "unknown field `aceptada`, expected one of `id`, `ancho`, `aceptadas`, `incorrectas`",
        );
        assert_eq!(
            texto,
            "el campo «aceptada» no existe aquí. ¿Querías decir «aceptadas»?"
        );
    }

    #[test]
    fn traduce_un_valor_que_no_existe() {
        let texto = traducir_mensaje(
            "unknown variant `rayos-x`, expected one of `estetoscopio`, `rayos_x`, `chuleta`",
        );
        assert!(texto.contains("¿Querías decir «rayos_x»?"), "{texto}");
    }

    #[test]
    fn traduce_un_campo_que_falta() {
        assert!(
            traducir_mensaje("missing field `libro`")
                .starts_with("falta el campo obligatorio «libro»")
        );
    }

    #[test]
    fn la_linea_sale_del_tramo() {
        let texto = "id = \"R05.51\"\ntitulo = 3\n";
        let (linea, _) = traducir_error("invalid type", Some(14..20), texto);
        assert_eq!(linea, Some((2, "titulo = 3".to_string())));
    }

    #[test]
    fn un_reto_con_un_campo_mal_escrito_da_un_error_en_espanol_con_su_linea() {
        let texto = "id = \"R05.51\"\ntipo = \"compila\"\ntitulos = \"x\"\n";
        let error = toml::from_str::<RetoFuente>(texto).unwrap_err();
        let (linea, mensaje) = traducir_error(error.message(), error.span(), texto);
        assert_eq!(linea.map(|l| l.0), Some(3));
        assert!(
            mensaje.contains("«titulos» no existe aquí. ¿Querías decir «titulo»?"),
            "{mensaje}"
        );
    }
}
