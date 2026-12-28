//! Lo que pesa la web ya compilada, frente a sus presupuestos (plan 5.14.4 y 6.12.1; canon d.17).
//!
//! Mira `app/build`, que es lo que se publica, y el manifiesto de Vite, que dice qué trozo pide a cuál.
//! Casi todo se mide con brotli, como lo sirve Cloudflare; las imágenes, las fuentes y el audio ya van
//! comprimidos y se miden tal cual.
//!
//! De paso comprueba que los datos de uso están solo donde tienen que estar: en una compilación normal no
//! puede quedar ni la dirección a la que se envían (plan 6.11.6).
//!
//! **Rust que se ve aquí:** `estado` es un `match` con guarda: lo que cabe por poco se dice de otra
//! manera (parada 8).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::arte::imagen::{Imagen, es_parada};
use crate::peso::{con_brotli, kb};

const KB: u64 = 1024;
/// Los límites de Cloudflare Workers.
const MAXIMO_ARCHIVO: u64 = 25 * 1024 * KB;
const MAXIMO_ARCHIVOS: u64 = 20_000;
/// La portada, el logotipo, los iconos y el dial. Todavía no existen: se les guarda el sitio.
const ARTE_PRIMERA_PANTALLA: u64 = 60 * KB;
const PRIMERA_PANTALLA: u64 = 490 * KB;

/// Lo único que delata al módulo de los datos de uso cuando el código ya está comprimido.
const DIRECCION_DATOS: &str = "datos/v1/";
const EDITOR: &str = "src/lib/codigo/editor.ts";
const DATOS_DE_USO: &str = "src/lib/datos-uso/compartir.ts";
const NUCLEO: &str = "src/lib/nucleo/generado/nucleo_bg.wasm";
const LAMINAS: &str = "src/lib/nucleo/generado/laminas_bg.wasm";

/// Las fuentes que se cargan a la vez.
pub struct Fuentes {
    pub nombre: &'static str,
    pub cuando: &'static str,
    pub archivos: &'static [&'static str],
    pub presupuesto: u64,
}

/// Un grupo por cada momento en el que se descargan fuentes.
pub const FUENTES: [Fuentes; 2] = [
    Fuentes {
        nombre: "Archivo y Besley",
        cuando: "al abrir",
        archivos: &["archivo.woff2", "besley.woff2"],
        presupuesto: 90 * KB,
    },
    Fuentes {
        nombre: "Recursive",
        cuando: "al mostrar el primer código",
        archivos: &["recursive-codigo.woff2"],
        presupuesto: 40 * KB,
    },
];

/// Una cosa medida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Medida {
    pub que: String,
    pub pesa: u64,
    pub maximo: u64,
}

impl Medida {
    fn nueva(que: impl Into<String>, pesa: u64, maximo: u64) -> Medida {
        Medida {
            que: que.into(),
            pesa,
            maximo,
        }
    }

    /// Lo que pesa justo el máximo también cabe.
    pub fn cabe(&self) -> bool {
        self.pesa <= self.maximo
    }

    fn estado(&self) -> &'static str {
        match self.cabe() {
            false => "**SE PASA**",
            // A partir del 80 % se avisa, antes de que haya que correr (plan 6.12.1).
            true if self.pesa * 10 >= self.maximo * 8 => "cerca",
            true => "bien",
        }
    }
}

/// Lo que ha salido de revisar una compilación.
#[derive(Debug, Default)]
pub struct Revision {
    pub medidas: Vec<Medida>,
    /// Lo que está mal y no es cuestión de peso.
    pub errores: Vec<String>,
}

impl Revision {
    /// La tabla, en Markdown: en la CI va al resumen del trabajo.
    pub fn tabla(&self) -> String {
        let mut texto = String::from("| Qué | Pesa | Presupuesto | |\n|---|---|---|---|\n");
        for medida in &self.medidas {
            let (pesa, maximo) = (kb(medida.pesa), kb(medida.maximo));
            let _ = writeln!(
                texto,
                "| {} | {pesa} | {maximo} | {} |",
                medida.que,
                medida.estado()
            );
        }
        texto
    }

    /// Todo lo que impide publicar esta compilación.
    pub fn fallos(&self) -> Vec<String> {
        let pesados = self.medidas.iter().filter(|m| !m.cabe());
        let pesados = pesados.map(|m| {
            format!(
                "{} pesa {} y su presupuesto es {}",
                m.que,
                kb(m.pesa),
                kb(m.maximo)
            )
        });
        pesados.chain(self.errores.iter().cloned()).collect()
    }
}

/// Un trozo de los que hace Vite.
#[derive(Debug, Deserialize)]
struct Trozo {
    file: String,
    #[serde(default)]
    css: Vec<String>,
    /// Los que pide nada más cargarse, sin contar los `import()`.
    #[serde(default)]
    imports: Vec<String>,
}

struct Web {
    /// `app/build`.
    carpeta: PathBuf,
    trozos: BTreeMap<String, Trozo>,
    /// Todos los archivos, con `/` y desde la carpeta.
    archivos: BTreeSet<String>,
}

impl Web {
    fn leer(app: &Path) -> Result<Web, String> {
        let carpeta = app.join("build");
        let compila = "compila antes la web: `npm run build` en app/";
        let manifiesto = app.join(".svelte-kit/output/client/.vite/manifest.json");
        let texto = fs::read_to_string(&manifiesto)
            .map_err(|e| format!("no se pudo leer {}: {e}; {compila}", manifiesto.display()))?;
        let trozos: BTreeMap<String, Trozo> =
            serde_json::from_str(&texto).map_err(|e| format!("el manifiesto de Vite: {e}"))?;
        let mut archivos = BTreeSet::new();
        listar(&carpeta, "", &mut archivos)
            .map_err(|e| format!("no se pudo leer {}: {e}; {compila}", carpeta.display()))?;
        // Se escriben en dos pasos: si el segundo falló, son de compilaciones distintas.
        match trozos.values().find(|t| !archivos.contains(&t.file)) {
            Some(t) => Err(format!("falta {} en app/build; {compila}", t.file)),
            None => Ok(Web {
                carpeta,
                trozos,
                archivos,
            }),
        }
    }

    fn bytes(&self, archivo: &str) -> Result<Vec<u8>, String> {
        fs::read(self.carpeta.join(archivo)).map_err(|e| format!("no se pudo leer {archivo}: {e}"))
    }

    /// Lo que ocupa tal cual, para lo que ya va comprimido.
    fn tamano(&self, archivo: &str) -> Result<u64, String> {
        let datos = fs::metadata(self.carpeta.join(archivo));
        Ok(datos
            .map_err(|e| format!("no se pudo leer {archivo}: {e}"))?
            .len())
    }

    fn brotli<'a>(&self, archivos: impl IntoIterator<Item = &'a str>) -> Result<u64, String> {
        archivos
            .into_iter()
            .map(|a| con_brotli(&self.bytes(a)?))
            .sum()
    }

    fn que_empiezan<'a>(&'a self, principio: &'a str) -> impl Iterator<Item = &'a str> {
        self.archivos
            .iter()
            .map(String::as_str)
            .filter(move |a| a.starts_with(principio))
    }

    /// La clave de un trozo por cómo acaba: el principio cambia con las versiones de SvelteKit.
    fn clave(&self, final_: &str) -> Result<&str, String> {
        let clave = self.trozos.keys().find(|c| c.ends_with(final_));
        clave
            .map(String::as_str)
            .ok_or_else(|| format!("no encuentro {final_} en el manifiesto de Vite"))
    }

    /// Todo lo que se descarga para tener esos trozos: ellos, lo que piden y sus estilos.
    fn descarga<'a>(&'a self, claves: impl IntoIterator<Item = &'a str>) -> BTreeSet<&'a str> {
        let mut vistas = BTreeSet::new();
        let mut por_ver: Vec<&str> = claves.into_iter().collect();
        while let Some(clave) = por_ver.pop() {
            if let (true, Some(trozo)) = (vistas.insert(clave), self.trozos.get(clave)) {
                por_ver.extend(trozo.imports.iter().map(String::as_str));
            }
        }
        let trozos = vistas.iter().filter_map(|c| self.trozos.get(*c));
        trozos
            .flat_map(|t| t.css.iter().map(String::as_str).chain([t.file.as_str()]))
            .collect()
    }

    fn que_hace(&self, clave: &str) -> Result<&str, String> {
        let trozo = self.trozos.get(clave);
        trozo
            .map(|t| t.file.as_str())
            .ok_or_else(|| format!("no encuentro {clave} en el manifiesto de Vite"))
    }
}

fn listar(carpeta: &Path, ruta: &str, lista: &mut BTreeSet<String>) -> std::io::Result<()> {
    for entrada in fs::read_dir(carpeta)? {
        let entrada = entrada?;
        let suya = format!("{ruta}{}", entrada.file_name().to_string_lossy());
        match entrada.file_type()?.is_dir() {
            true => listar(&entrada.path(), &format!("{suya}/"), lista)?,
            false => {
                lista.insert(suya);
            }
        }
    }
    Ok(())
}

/// Mide `app/build`. `con_datos_de_uso`, si se compiló con `PUBLIC_DATOS_USO`.
pub fn revisar(app: &Path, con_datos_de_uso: bool) -> Result<Revision, String> {
    let web = Web::leer(app)?;
    let mut revision = Revision::default();
    codigo(&web, app, con_datos_de_uso, &mut revision)?;
    arte_y_audio(&web, &mut revision)?;
    publicado(&web, &mut revision)?;
    donde_van_los_datos(&web, con_datos_de_uso, &mut revision)?;
    Ok(revision)
}

/// La interfaz, los WASM, el contenido y las fuentes.
fn codigo(
    web: &Web,
    app: &Path,
    con_datos_de_uso: bool,
    revision: &mut Revision,
) -> Result<(), String> {
    // Lo que carga cualquier página: el arranque de SvelteKit y el marco del juego.
    let siempre = web.descarga([
        web.clave("client/entry.js")?,
        web.clave("client/client-entry.js")?,
        web.clave("client/payload.js")?,
        web.clave("client-optimized/app.js")?,
        web.clave("nodes/0.js")?,
    ]);
    let portada = web.clave(&format!("nodes/{}.js", pagina_de_inicio(app)?))?;
    let mut inicial = web.descarga([portada]);
    inicial.extend(&siempre);
    inicial.extend(["index.html", "tema-inicial.js"]);
    let interfaz = web.brotli(inicial)?;
    let nucleo = web.brotli([web.que_hace(NUCLEO)?])?;
    revision.medidas.extend([
        Medida::nueva("Interfaz inicial", interfaz, 100 * KB),
        Medida::nueva("WASM del núcleo", nucleo, 200 * KB),
        Medida::nueva(
            "WASM de las láminas",
            web.brotli([web.que_hace(LAMINAS)?])?,
            120 * KB,
        ),
    ]);

    let mut al_abrir = 0;
    for grupo in &FUENTES {
        let rutas = grupo.archivos.iter().map(|a| format!("fuentes/{a}"));
        let pesa: u64 = rutas.map(|r| web.tamano(&r)).sum::<Result<_, _>>()?;
        if grupo.cuando == "al abrir" {
            al_abrir += pesa;
        }
        let que = format!("Fuentes {}: {}", grupo.cuando, grupo.nombre);
        revision
            .medidas
            .push(Medida::nueva(que, pesa, grupo.presupuesto));
    }

    let indice = web.brotli(["contenido/indice.json"])?;
    // Los de «Lectura fácil» solo se descargan con ese ajuste.
    let son_faciles = |ruta: &&str| ruta.contains(".facil.");
    let del_prologo = web.que_empiezan("contenido/distritos/00-");
    let prologo = web.brotli(del_prologo.filter(|r| !son_faciles(r)))?;
    revision.medidas.extend([
        Medida::nueva("Contenido: índice", indice, 20 * KB),
        Medida::nueva("Contenido: índice y prólogo", indice + prologo, 40 * KB),
        Medida::nueva(
            "Contenido: colección",
            web.brotli(web.que_empiezan("contenido/coleccion."))?,
            24 * KB,
        ),
        Medida::nueva(
            "Contenido: el Cuaderno",
            web.brotli(web.que_empiezan("contenido/cuaderno."))?,
            24 * KB,
        ),
    ]);
    let (faciles, distritos): (Vec<&str>, Vec<&str>) = web
        .que_empiezan("contenido/distritos/")
        .partition(son_faciles);
    let que_mas_pesa = |rutas: &[&str]| -> Result<(String, u64), String> {
        let mut mayor = ("", 0);
        for &ruta in rutas {
            let pesa = web.brotli([ruta])?;
            if pesa > mayor.1 {
                mayor = (ruta, pesa);
            }
        }
        let archivo = mayor.0.rsplit('/').next().unwrap_or_default();
        let nombre = archivo.split('.').next().unwrap_or_default();
        Ok((nombre.to_string(), mayor.1))
    };
    let (nombre, pesa) = que_mas_pesa(&distritos)?;
    revision.medidas.push(Medida::nueva(
        format!("Contenido: el distrito que más pesa ({nombre})"),
        pesa,
        40 * KB,
    ));
    let (nombre, pesa) = que_mas_pesa(&faciles)?;
    revision.medidas.push(Medida::nueva(
        format!("Contenido: los textos de «Lectura fácil» que más pesan ({nombre})"),
        pesa,
        12 * KB,
    ));

    // CodeMirror y los datos de uso llegan solo cuando hacen falta. Se cuenta lo que añaden.
    let aparte = |clave: &'static str| -> Result<u64, String> {
        web.que_hace(clave)?;
        web.brotli(web.descarga([clave]).difference(&siempre).copied())
    };
    revision.medidas.push(Medida::nueva(
        "Editor (CodeMirror)",
        aparte(EDITOR)?,
        160 * KB,
    ));
    if con_datos_de_uso {
        revision.medidas.push(Medida::nueva(
            "Módulo de los datos de uso",
            aparte(DATOS_DE_USO)?,
            8 * KB,
        ));
    }
    let paginas = web
        .trozos
        .keys()
        .filter(|c| c.contains("/nodes/"))
        .map(String::as_str);
    let de_entrada = web.descarga(paginas);
    for (clave, que) in [
        (EDITOR, "CodeMirror"),
        (DATOS_DE_USO, "el módulo de los datos de uso"),
    ] {
        if web
            .trozos
            .get(clave)
            .is_some_and(|t| de_entrada.contains(t.file.as_str()))
        {
            revision.errores.push(format!(
                "alguna página carga {que} nada más abrirse: impórtalo con import()"
            ));
        }
    }

    // La portada tiene que caber entera, con el arte que todavía no está.
    let primera = interfaz + nucleo + al_abrir + indice + prologo;
    revision.medidas.push(Medida::nueva(
        "**Primera pantalla jugable** (sin su arte, al que se le guardan 60 KB)",
        primera,
        PRIMERA_PANTALLA - ARTE_PRIMERA_PANTALLA,
    ));
    Ok(())
}

/// El número que SvelteKit le ha dado a la página `/`.
fn pagina_de_inicio(app: &Path) -> Result<u32, String> {
    let ruta = app.join(".svelte-kit/generated/build/client-optimized/app.js");
    let texto = fs::read_to_string(&ruta)
        .map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    let numero = texto.split_once("\"/\": [").and_then(|(_, resto)| {
        let cifras = resto.split(|c: char| !c.is_ascii_digit()).next()?;
        cifras.parse().ok()
    });
    numero.ok_or_else(|| format!("no encuentro la página de inicio en {}", ruta.display()))
}

/// Lo que pesa un conjunto de archivos que se descargan juntos y el mayor de ellos.
#[derive(Default)]
struct Grupo<'a> {
    total: u64,
    mayor: (&'a str, u64),
}

impl<'a> Grupo<'a> {
    fn sumar(&mut self, archivo: &'a str, pesa: u64) {
        self.total += pesa;
        if pesa > self.mayor.1 {
            self.mayor = (archivo, pesa);
        }
    }
}

/// Imágenes, SVG y sonidos. Cada navegador descarga un formato, una escala y un modo: por eso se mide el
/// AVIF, que es el que usan casi todos, y cada grupo por separado.
fn arte_y_audio(web: &Web, revision: &mut Revision) -> Result<(), String> {
    let ultimo = |ruta: &str| ruta.rsplit('/').next().unwrap_or_default().to_string();
    // Por lo que son, el nombre del grupo; con sus dos límites: por archivo y por grupo.
    let mut grupos: BTreeMap<(String, u64, u64), Grupo> = BTreeMap::new();
    let mut parejas: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for archivo in web.que_empiezan("arte/") {
        let nombre = ultimo(archivo);
        let Some((tallo, extension)) = archivo.rsplit_once('.') else {
            continue;
        };
        if !["avif", "webp"].contains(&extension) {
            continue;
        }
        let Some(imagen) = Imagen::leer(&nombre) else {
            revision.errores.push(format!(
                "{archivo} no sigue la forma de los nombres del arte (5.10.10)"
            ));
            continue;
        };
        let sin_huella = tallo.rsplit_once('.').map_or(tallo, |(t, _)| t);
        parejas
            .entry(sin_huella.to_string())
            .or_default()
            .insert(extension);
        if extension != "avif" {
            continue;
        }
        let Imagen {
            ambito,
            recurso,
            modo,
            escala,
            fotograma,
            ..
        } = imagen;
        let (que, por_archivo, por_grupo) = match (ambito, fotograma.is_some(), escala) {
            // La corta lleva la mitad de fotogramas (ART-S01b).
            ("comun", true, "2x") if recurso.ends_with("-corta") => {
                (format!("Apertura {recurso}, {modo}, 2x"), 30 * KB, 260 * KB)
            }
            ("comun", true, "2x") => (format!("Apertura {recurso}, {modo}, 2x"), 30 * KB, 520 * KB),
            ("comun", false, "2x") => {
                ("Renders fijos comunes a 2x".to_string(), 120 * KB, u64::MAX)
            }
            ("comun", _, _) => continue,
            _ => (
                format!("Arte de {ambito}, {modo}, {escala}"),
                80 * KB,
                300 * KB,
            ),
        };
        let grupo = grupos.entry((que, por_archivo, por_grupo)).or_default();
        grupo.sumar(archivo, web.tamano(archivo)?);
    }
    for (imagen, formatos) in parejas.iter().filter(|(_, f)| f.len() == 1) {
        let falta = if formatos.contains("avif") {
            "WebP"
        } else {
            "AVIF"
        };
        revision
            .errores
            .push(format!("a {imagen} le falta su {falta}"));
    }

    for archivo in web.que_empiezan("audio/").filter(|a| a.ends_with(".webm")) {
        let nombre = ultimo(archivo);
        let ambito = nombre.split('_').next().unwrap_or_default();
        let clase = if nombre.starts_with("banco_musica-camara.") {
            // Es otra pieza entera, y solo se descarga al llegar a la cámara: no se suma con la de las fases.
            ("Música de la cámara".to_string(), 340 * KB, u64::MAX)
        } else if es_parada(ambito) {
            (format!("Audio de {ambito}"), 340 * KB, 1229 * KB)
        } else if nombre.starts_with("comun_musica-") {
            // La de la portada no es de ninguna parada, pero es una pieza tan larga como las demás.
            ("Música de la portada".to_string(), 340 * KB, u64::MAX)
        } else {
            ("Efectos de sonido".to_string(), 60 * KB, u64::MAX)
        };
        grupos
            .entry(clase)
            .or_default()
            .sumar(archivo, web.tamano(archivo)?);
    }
    for ((que, por_archivo, por_grupo), grupo) in grupos {
        let mayor = ultimo(grupo.mayor.0);
        let mayor = mayor.split('.').next().unwrap_or_default();
        if por_grupo != u64::MAX {
            revision
                .medidas
                .push(Medida::nueva(que.clone(), grupo.total, por_grupo));
        }
        revision.medidas.push(Medida::nueva(
            format!("{que}: el mayor ({mayor})"),
            grupo.mayor.1,
            por_archivo,
        ));
    }

    let de_iconos = |a: &str| ultimo(a).starts_with("iconos.");
    let svg: Vec<&str> = web
        .archivos
        .iter()
        .map(String::as_str)
        .filter(|a| a.ends_with(".svg"))
        .collect();
    for (que, maximo, suyos) in [
        (
            "El SVG que más pesa",
            20 * KB,
            svg.iter().filter(|a| !de_iconos(a)).collect::<Vec<_>>(),
        ),
        (
            "Los iconos",
            15 * KB,
            svg.iter().filter(|a| de_iconos(a)).collect(),
        ),
    ] {
        let pesos: Vec<u64> = suyos
            .iter()
            .map(|a| web.brotli([**a]))
            .collect::<Result<_, _>>()?;
        if let Some(mayor) = pesos.into_iter().max() {
            revision.medidas.push(Medida::nueva(que, mayor, maximo));
        }
    }
    Ok(())
}

/// Lo que admite Cloudflare.
fn publicado(web: &Web, revision: &mut Revision) -> Result<(), String> {
    let mut todo = Grupo::default();
    for archivo in &web.archivos {
        todo.sumar(archivo, web.tamano(archivo)?);
    }
    let (archivo, pesa) = todo.mayor;
    revision.medidas.push(Medida::nueva(
        format!("El archivo que más pesa ({archivo})"),
        pesa,
        MAXIMO_ARCHIVO,
    ));
    let cuantos = web.archivos.len() as u64;
    if cuantos > MAXIMO_ARCHIVOS {
        revision.errores.push(format!(
            "hay {cuantos} archivos y Cloudflare admite {MAXIMO_ARCHIVOS}"
        ));
    }
    Ok(())
}

/// La dirección de los datos de uso está si se pidieron, y si no, no. Lo primero también se comprueba: si
/// un día cambiara la dirección, lo segundo pasaría siempre sin mirar nada.
fn donde_van_los_datos(
    web: &Web,
    con_datos_de_uso: bool,
    revision: &mut Revision,
) -> Result<(), String> {
    let mut donde = Vec::new();
    for archivo in web
        .archivos
        .iter()
        .filter(|a| a.ends_with(".js") || a.ends_with(".html"))
    {
        if String::from_utf8_lossy(&web.bytes(archivo)?).contains(DIRECCION_DATOS) {
            donde.push(archivo.as_str());
        }
    }
    match (con_datos_de_uso, &donde[..]) {
        (false, []) => {}
        (false, _) => revision.errores.push(format!(
            "esta compilación sabe enviar datos de uso y no debería: «{DIRECCION_DATOS}» sale en {}",
            donde.join(", ")
        )),
        (true, []) => revision.errores.push(format!(
            "se compiló con datos de uso, pero «{DIRECCION_DATOS}» no sale en ningún sitio"
        )),
        (true, _) => {
            let suyo = web.que_hace(DATOS_DE_USO)?;
            let otros: Vec<&str> = donde.into_iter().filter(|a| *a != suyo).collect();
            if !otros.is_empty() {
                revision.errores.push(format!(
                    "«{DIRECCION_DATOS}» tendría que estar solo en el módulo que se carga al aceptar, y está en {}",
                    otros.join(", ")
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Una web compilada de mentira, con lo mínimo que se mira.
    struct DeMentira(tempfile::TempDir);

    impl DeMentira {
        fn nueva() -> DeMentira {
            let web = DeMentira(tempfile::tempdir().unwrap());
            web.manifiesto(
                r#"{
                "kit/client/entry.js": { "file": "_app/start.js", "imports": ["_comun.js"] },
                "kit/client/client-entry.js": { "file": "_app/kit.js" },
                "kit/client/payload.js": { "file": "_app/payload.js" },
                "gen/client-optimized/app.js": { "file": "_app/app.js" },
                "gen/client-optimized/nodes/0.js": { "file": "_app/0.js", "css": ["_app/0.css"] },
                "gen/client-optimized/nodes/2.js": { "file": "_app/2.js", "imports": ["_comun.js"] },
                "_comun.js": { "file": "_app/comun.js" },
                "src/lib/codigo/editor.ts": { "file": "_app/editor.js", "imports": ["_comun.js"] },
                "src/lib/nucleo/generado/nucleo_bg.wasm": { "file": "_app/nucleo.wasm" },
                "src/lib/nucleo/generado/laminas_bg.wasm": { "file": "_app/laminas.wasm" }
            }"#,
            );
            for archivo in [
                "index.html",
                "tema-inicial.js",
                "_app/start.js",
                "_app/kit.js",
                "_app/payload.js",
                "_app/app.js",
                "_app/0.js",
                "_app/0.css",
                "_app/2.js",
                "_app/comun.js",
                "_app/editor.js",
                "_app/nucleo.wasm",
                "_app/laminas.wasm",
                "contenido/indice.json",
                "contenido/coleccion.1.json",
                "contenido/distritos/00-ejemplo.1.json",
                "contenido/distritos/05-el-puerto.1.json",
                "contenido/distritos/05-el-puerto.facil.1.json",
                "fuentes/archivo.woff2",
                "fuentes/besley.woff2",
                "fuentes/recursive-codigo.woff2",
            ] {
                web.archivo(archivo, 100);
            }
            web
        }

        fn escribir(&self, ruta: &str, datos: impl AsRef<[u8]>) {
            let ruta = self.0.path().join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, datos).unwrap();
        }

        fn manifiesto(&self, texto: &str) {
            self.escribir(".svelte-kit/output/client/.vite/manifest.json", texto);
            let diccionario = "export const dictionary = {\n\t\"/\": [2],\n\t\"/taller\": [12]\n};";
            self.escribir(
                ".svelte-kit/generated/build/client-optimized/app.js",
                diccionario,
            );
        }

        /// Un archivo de `bytes` bytes que brotli no sabe comprimir.
        fn archivo(&self, ruta: &str, bytes: usize) {
            let mut azar = 0x9e37_79b9_u32 ^ bytes as u32;
            let al_azar = |_| {
                azar ^= azar << 13;
                azar ^= azar >> 17;
                azar ^= azar << 5;
                (azar >> 8) as u8
            };
            self.escribir(
                &format!("build/{ruta}"),
                (0..bytes).map(al_azar).collect::<Vec<u8>>(),
            );
        }

        fn fallos(&self) -> Vec<String> {
            revisar(self.0.path(), false).unwrap().fallos()
        }
    }

    #[test]
    fn lo_que_cabe_no_falla() {
        let web = DeMentira::nueva();
        assert_eq!(web.fallos(), [""; 0]);
        let tabla = revisar(web.0.path(), false).unwrap().tabla();
        assert!(
            tabla.contains("| Interfaz inicial | 1.0 KB | 100.0 KB | bien |"),
            "{tabla}"
        );
    }

    #[test]
    fn se_dice_lo_que_se_pasa() {
        let web = DeMentira::nueva();
        // Lo comparten el editor y la portada: se cuenta en la portada, que es quien lo trae.
        web.archivo("_app/comun.js", 101 * 1024);
        web.archivo("contenido/distritos/05-el-puerto.1.json", 41 * 1024);
        web.archivo("contenido/distritos/05-el-puerto.facil.1.json", 13 * 1024);
        let fallos = web.fallos();
        assert_eq!(fallos.len(), 3, "{fallos:?}");
        assert!(
            fallos[0].starts_with("Interfaz inicial pesa 101."),
            "{fallos:?}"
        );
        assert!(
            fallos[1].contains("(05-el-puerto) pesa 41.0 KB"),
            "{fallos:?}"
        );
        assert!(
            fallos[2].contains("(05-el-puerto) pesa 13.0 KB"),
            "{fallos:?}"
        );
    }

    #[test]
    fn el_editor_no_puede_ir_en_una_pagina() {
        let web = DeMentira::nueva();
        let manifiesto = web
            .0
            .path()
            .join(".svelte-kit/output/client/.vite/manifest.json");
        let texto = fs::read_to_string(manifiesto).unwrap();
        web.manifiesto(&texto.replace(
            r#""file": "_app/2.js", "imports": ["#,
            r#""file": "_app/2.js", "imports": ["src/lib/codigo/editor.ts", "#,
        ));
        let fallos = web.fallos();
        assert!(
            fallos
                .iter()
                .any(|f| f.contains("carga CodeMirror nada más abrirse")),
            "{fallos:?}"
        );
    }

    #[test]
    fn el_arte_se_mide_por_grupos() {
        let web = DeMentira::nueva();
        for formato in ["avif", "webp"] {
            for n in 1..=4 {
                web.archivo(
                    &format!("arte/p05/p05_fondo-capa{n}_noche_1x.0c55e9f1.{formato}"),
                    79 * 1024,
                );
            }
            web.archivo(
                &format!("arte/caja/comun_caja-apertura_dia_2x_01.0c55e9f1.{formato}"),
                31 * 1024,
            );
        }
        web.archivo("arte/p05/p05_carta_noche_1x.0c55e9f1.avif", 10);
        web.archivo("arte/p05/fondo.avif", 10);
        let fallos = web.fallos();
        assert_eq!(fallos.len(), 4, "{fallos:?}");
        assert!(
            fallos[0].starts_with("Apertura caja-apertura, dia, 2x: el mayor (comun_"),
            "{fallos:?}"
        );
        assert!(
            fallos[1].starts_with("Arte de p05, noche, 1x pesa 316.0 KB"),
            "{fallos:?}"
        );
        assert!(
            fallos[2].starts_with("arte/p05/fondo.avif no sigue la forma"),
            "{fallos:?}"
        );
        assert_eq!(fallos[3], "a arte/p05/p05_carta_noche_1x le falta su WebP");
    }

    #[test]
    fn la_musica_puede_pesar_mas_que_un_efecto() {
        let web = DeMentira::nueva();
        web.archivo("audio/comun_musica-portada.0c55e9f1.webm", 339 * 1024);
        web.archivo("audio/p01_musica.0c55e9f1.webm", 341 * 1024);
        web.archivo("audio/comun_efectos-caja.0c55e9f1.webm", 61 * 1024);
        let fallos = web.fallos();
        assert_eq!(fallos.len(), 2, "{fallos:?}");
        assert!(
            fallos[0].starts_with("Audio de p01: el mayor (p01_musica) pesa 341.0 KB"),
            "{fallos:?}"
        );
        assert!(
            fallos[1].starts_with("Efectos de sonido: el mayor (comun_efectos-caja)"),
            "{fallos:?}"
        );
    }

    #[test]
    fn la_musica_de_la_camara_no_se_suma_con_la_del_banco() {
        let web = DeMentira::nueva();
        for pieza in ["ambiente", "musica", "musica-base", "musica-melodia"] {
            web.archivo(&format!("audio/banco_{pieza}.0c55e9f1.webm"), 300 * 1024);
        }
        web.archivo("audio/banco_musica-camara.0c55e9f1.webm", 339 * 1024);
        assert_eq!(web.fallos(), Vec::<String>::new());
        web.archivo("audio/banco_sueltos.0c55e9f1.webm", 30 * 1024);
        let fallos = web.fallos();
        assert_eq!(fallos.len(), 1, "{fallos:?}");
        assert!(fallos[0].starts_with("Audio de banco"), "{fallos:?}");
    }

    #[test]
    fn la_direccion_de_los_datos_solo_esta_si_se_pide() {
        let web = DeMentira::nueva();
        let con_datos = |web: &DeMentira| revisar(web.0.path(), true);
        // Sin el módulo, una compilación «con datos» no es lo que dice ser.
        assert!(con_datos(&web).is_err());
        web.escribir("build/_app/2.js", "fetch('/datos/v1/lotes')");
        let fallos = web.fallos();
        assert!(
            fallos[0].contains("no debería: «datos/v1/» sale en _app/2.js"),
            "{fallos:?}"
        );
    }
}
