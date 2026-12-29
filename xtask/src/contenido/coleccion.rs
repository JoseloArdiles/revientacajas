//! Lo que se colecciona: las insignias (`logros.toml`) y los cosméticos (`cosmeticos.toml`), y los
//! identificadores que han cambiado (`renombres.toml`).
//!
//! Ninguno hace falta para jugar una rueda, así que un contenido de pruebas puede no traerlos. Las
//! insignias y los cosméticos salen en `coleccion.json`, y los renombres, en el índice.
//!
//! **Rust que se ve aquí:** en [`Coleccion::renombres`], `CajaId` se pasa como si fuera una
//! función, porque lo es: recibe un `String` y devuelve un `CajaId`. Así `pares` sirve para los
//! tres identificadores (paradas 7 y 12).

use std::collections::{BTreeMap, BTreeSet};

use nucleo::contenido::{
    CategoriaCosmetico, CategoriaLogro, Coleccionables, Condicion, Cosmetico, Logro, Medida, Metal,
    Renombres, VERSION_CONTENIDO,
};
use nucleo::{CajaId, ConceptoId, CosmeticoId, LogroId, Mapa, Parada, RetoId};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Problemas;
use super::catalogos::Leido;
use super::fuente::PATRON_INSIGNIA;
use super::glosario::{self, GlosarioFuente};
use super::leer::{Contenido, Distrito};
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;

/// Las insignias del estuche, en `contenido/logros.toml`. Plan maestro 3.10.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Insignias de Revientacajas")]
pub struct LogrosFuente {
    #[serde(default)]
    pub logro: Vec<LogroFuente>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogroFuente {
    /// En minúsculas y con guiones bajos: `primer_clac`.
    #[schemars(regex(pattern = PATRON_INSIGNIA))]
    pub id: String,
    /// Hasta 40 caracteres.
    #[schemars(length(min = 1, max = 40))]
    pub nombre: String,
    /// Qué hay que hacer, en Markdown en línea, hasta 160 caracteres.
    #[schemars(length(min = 1, max = 160))]
    pub descripcion: String,
    /// La frase de Herrumbre que se lee al conseguirla, hasta 80 caracteres.
    #[serde(default)]
    #[schemars(length(min = 1, max = 80))]
    pub ambiente: Option<String>,
    /// `distritos`, `habitos`, `maestria`, `perseverancia`, `exploracion`, `curiosidad`, `secretos` o
    /// `coleccionismo`.
    #[schemars(with = "String")]
    pub categoria: CategoriaLogro,
    /// `hierro`, `laton`, `plata` o `pan_de_oro`.
    #[schemars(with = "String")]
    pub metal: Metal,
    /// Es un secreto: hasta conseguirla no se ve ni su nombre.
    #[serde(default)]
    pub oculto: bool,
    /// Pide la app de escritorio: en la web no cuenta en el total.
    #[serde(default)]
    pub solo_escritorio: bool,
    /// Solo existe con el contrarreloj encendido en los ajustes.
    #[serde(default)]
    pub del_contrarreloj: bool,
    /// El título que da, para llevarlo bajo el alias. Hasta 40 caracteres.
    #[serde(default)]
    #[schemars(length(min = 1, max = 40))]
    pub titulo: Option<String>,
    /// Los cosméticos que da, por su `id` en `cosmeticos.toml`.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_INSIGNIA)))]
    pub recompensas: Vec<String>,
    /// Lo que hay que cumplir, todo a la vez.
    #[schemars(length(min = 1))]
    pub condiciones: Vec<CondicionFuente>,
}

/// Una medida de la partida y hasta dónde tiene que llegar.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CondicionFuente {
    /// Qué se mide: `ruedas_alineadas`, `pestillos`, `exploraciones`...
    #[schemars(with = "String")]
    pub de: Medida,
    /// De qué, en las medidas que lo necesitan: la parada `"5"`, el capítulo `"C06"`...
    #[serde(default)]
    pub con: Option<String>,
    /// Vale con llegar a este número.
    #[serde(default)]
    pub al_menos: Option<u32>,
    /// No puede pasar de este número. Con 0, que no falte ninguna.
    #[serde(default)]
    pub como_mucho: Option<u32>,
}

/// Lo que cambia el aspecto, en `contenido/cosmeticos.toml`. Plan maestro 3.11.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Cosméticos de Revientacajas")]
pub struct CosmeticosFuente {
    #[serde(default)]
    pub cosmetico: Vec<CosmeticoFuente>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CosmeticoFuente {
    /// En minúsculas y con guiones bajos: `esmalte_cobalto`.
    #[schemars(regex(pattern = PATRON_INSIGNIA))]
    pub id: String,
    /// Hasta 48 caracteres.
    #[schemars(length(min = 1, max = 48))]
    pub nombre: String,
    /// `esmalte_dial`, `placa`, `marco`, `panuelo`, `sonido_dial`, `ferro`, `terciopelo`,
    /// `esmalte_interfaz`, `portada`, `anilla`, `obra` o `trofeo`.
    #[schemars(with = "String")]
    pub categoria: CategoriaCosmetico,
    /// Se tiene desde el principio.
    #[serde(default)]
    pub de_serie: bool,
    /// Lo que cuesta en el mercado, en monedas.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub precio: Option<u32>,
    /// Sale a la venta al llegar a esta parada: un número o `"banco"`.
    #[serde(default)]
    #[schemars(with = "Option<ParadaEsquema>")]
    pub desde: Option<Parada>,
    /// Se regala al llegar a este rango, del 2 al 12.
    #[serde(default)]
    #[schemars(range(min = 2, max = 12))]
    pub rango: Option<u8>,
}

/// Una parada, solo para el esquema: un número o `"banco"`.
#[derive(JsonSchema)]
#[serde(untagged)]
#[allow(dead_code)]
enum ParadaEsquema {
    Numero(u8),
    Banco(String),
}

/// Los identificadores que han cambiado, del antiguo al nuevo, en `contenido/renombres.toml`.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Identificadores de Revientacajas que han cambiado")]
pub struct RenombresFuente {
    #[serde(default)]
    pub cajas: BTreeMap<String, String>,
    #[serde(default)]
    pub retos: BTreeMap<String, String>,
    #[serde(default)]
    pub conceptos: BTreeMap<String, String>,
}

/// Los tres archivos, leídos.
#[derive(Debug, Default)]
pub struct Coleccion {
    pub logros: Leido<LogrosFuente>,
    pub cosmeticos: Leido<CosmeticosFuente>,
    pub renombres: Leido<RenombresFuente>,
}

impl Coleccion {
    /// Lo que va en `coleccion.json`, si hay algo. El glosario también va ahí.
    pub fn compilar(&self, glosario: &GlosarioFuente) -> Option<Coleccionables> {
        let logros = self.logros.fuente.logro.iter().map(|l| Logro {
            id: LogroId(l.id.clone()),
            nombre: l.nombre.clone(),
            descripcion: l.descripcion.clone(),
            ambiente: l.ambiente.clone(),
            categoria: l.categoria,
            metal: l.metal,
            oculto: l.oculto,
            solo_escritorio: l.solo_escritorio,
            del_contrarreloj: l.del_contrarreloj,
            titulo: l.titulo.clone(),
            recompensas: l.recompensas.iter().cloned().map(CosmeticoId).collect(),
            condiciones: l.condiciones.iter().map(condicion).collect(),
        });
        let cosmeticos = self.cosmeticos.fuente.cosmetico.iter().map(|c| Cosmetico {
            id: CosmeticoId(c.id.clone()),
            nombre: c.nombre.clone(),
            categoria: c.categoria,
            de_serie: c.de_serie,
            precio: c.precio,
            desde: c.desde,
            rango: c.rango,
        });
        let coleccion = Coleccionables {
            version: VERSION_CONTENIDO,
            logros: logros.collect(),
            cosmeticos: cosmeticos.collect(),
            glosario: glosario::compilar(glosario),
        };
        let vacia = coleccion.logros.is_empty()
            && coleccion.cosmeticos.is_empty()
            && coleccion.glosario.is_empty();
        (!vacia).then_some(coleccion)
    }

    /// Lo que va en el índice: de cada identificador antiguo, el de ahora.
    pub fn renombres(&self) -> Renombres {
        fn pares<T: Ord>(de: &BTreeMap<String, String>, id: fn(String) -> T) -> Mapa<T, T> {
            de.iter()
                .map(|(antiguo, nuevo)| (id(antiguo.clone()), id(nuevo.clone())))
                .collect()
        }
        let f = &self.renombres.fuente;
        Renombres {
            cajas: pares(&f.cajas, CajaId),
            retos: pares(&f.retos, RetoId),
            conceptos: pares(&f.conceptos, ConceptoId),
        }
    }
}

fn condicion(c: &CondicionFuente) -> Condicion {
    Condicion {
        de: c.de,
        con: c.con.clone(),
        al_menos: c.al_menos,
        como_mucho: c.como_mucho,
    }
}

// ---------------------------------------------------------------------------------------------
// Comprobar
// ---------------------------------------------------------------------------------------------

pub fn validar(contenido: &Contenido, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    validar_logros(contenido, terminos, problemas);
    validar_cosmeticos(&contenido.coleccion, terminos, problemas);
    validar_renombres(contenido, problemas);
}

fn validar_logros(contenido: &Contenido, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    let Leido {
        ruta,
        texto,
        fuente,
    } = &contenido.coleccion.logros;
    let cosmeticos = &contenido.coleccion.cosmeticos.fuente.cosmetico;
    let mut ids = BTreeSet::new();
    let mut titulos = BTreeSet::new();
    for l in &fuente.logro {
        let campo = format!("[[logro]] {}", l.id);
        if !coincide(PATRON_INSIGNIA, &l.id) {
            problemas.error(ruta, &campo, "`id` en minúsculas y con «_», sin tildes");
        }
        if !ids.insert(&l.id) {
            problemas.error(ruta, &campo, "está repetido");
        }
        textos::corto(&l.nombre, 40, ruta, &format!("{campo}.nombre"), problemas);
        let descripcion = format!("{campo}.descripcion");
        textos::en_linea(&l.descripcion, 160, ruta, &descripcion, problemas);
        if let Some(ambiente) = &l.ambiente {
            textos::corto(ambiente, 80, ruta, &format!("{campo}.ambiente"), problemas);
        }
        if let Some(titulo) = &l.titulo {
            textos::corto(titulo, 40, ruta, &format!("{campo}.titulo"), problemas);
            if !titulos.insert(titulo) {
                problemas.error(
                    ruta,
                    &campo,
                    format!("el título «{titulo}» ya lo da otra insignia"),
                );
            }
        }
        let visibles = [Some(&l.nombre), Some(&l.descripcion)];
        for visible in visibles
            .into_iter()
            .chain([l.ambiente.as_ref(), l.titulo.as_ref()])
            .flatten()
        {
            textos::revisar_terminos(visible, texto, terminos, ruta, &campo, problemas);
        }
        for recompensa in &l.recompensas {
            if !cosmeticos.iter().any(|c| c.id == *recompensa) {
                problemas.error(
                    ruta,
                    &campo,
                    format!("la recompensa {recompensa} no está en cosmeticos.toml"),
                );
            }
        }
        if l.condiciones.is_empty() {
            problemas.error(ruta, &campo, "sin condiciones no se conseguiría nunca");
        }
        for c in &l.condiciones {
            validar_condicion(contenido, c, ruta, &campo, problemas);
        }
    }
    // Las insignias de los distritos también están en el estuche.
    if fuente.logro.is_empty() {
        return;
    }
    for distrito in &contenido.distritos {
        if let Some(insignia) = &distrito.fuente.insignia
            && !ids.contains(insignia)
        {
            problemas.error(
                &distrito.ruta,
                "insignia",
                format!("la insignia {insignia} no está en logros.toml"),
            );
        }
    }
}

fn validar_condicion(
    contenido: &Contenido,
    c: &CondicionFuente,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    let mut error = |mensaje: String| problemas.error(ruta, campo, mensaje);
    if c.al_menos.is_none() && c.como_mucho.is_none() {
        error("cada condición lleva `al_menos` o `como_mucho`".into());
    }
    if c.al_menos == Some(0) {
        error("`al_menos = 0` se cumple siempre".into());
    }
    let esperado = match c.de {
        Medida::Exploraciones => "una exploración",
        Medida::EscenasVistas => "una escena",
        Medida::ModosColorConCaja => "`dia` o `noche`",
        _ => "",
    };
    let Some(con) = c.con.as_deref() else {
        if !esperado.is_empty() {
            error(format!("falta `con`: {esperado}"));
        }
        return;
    };
    let vale = match c.de {
        Medida::Exploraciones => EXPLORACIONES.contains(&con),
        Medida::EscenasVistas => coincide(PATRON_INSIGNIA, con),
        Medida::ModosColorConCaja => ["dia", "noche"].contains(&con),
        Medida::Pestillos => es_parada(con),
        Medida::LlavesSinPulir => match con.split_once('-') {
            Some((desde, hasta)) => es_parada(desde) && es_parada(hasta),
            // El capítulo puede no estar escrito todavía.
            None => coincide(PATRON_CAPITULO, con),
        },
        Medida::Cosmeticos | Medida::CosmeticosPuestos => contenido
            .coleccion
            .cosmeticos
            .fuente
            .cosmetico
            .iter()
            .any(|cosmetico| cosmetico.categoria.nombre() == con),
        _ => {
            error("esta medida no lleva `con`".into());
            return;
        }
    };
    if !vale {
        error(format!("`con = \"{con}\"` no se puede medir"));
    } else if c.de == Medida::EscenasVistas {
        avisar_si_falta_la_escena(contenido, con, ruta, campo, problemas);
    }
}

/// Las insignias se apuntan antes que las escenas que piden: que falten no impide seguir.
fn avisar_si_falta_la_escena(
    contenido: &Contenido,
    id: &str,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    let es_de = |d: &&Distrito| d.escenas.iter().any(|e| e.id == id);
    let mensaje = match contenido.distritos.iter().find(es_de) {
        None => format!("la escena {id} todavía no está escrita (escenas/{id}.md de su distrito)"),
        Some(distrito) if !distrito.fuente.publicado => format!(
            "la escena {id} es de {}, que todavía no está publicado",
            distrito.carpeta
        ),
        Some(_) => return,
    };
    problemas.aviso(ruta, campo, mensaje);
}

/// Las llaves de un capítulo del temario: `C06`.
const PATRON_CAPITULO: &str = r"^C[0-9]{2}$";

/// Los sitios que el núcleo apunta cuando se visitan (`Medida::Exploraciones`).
const EXPLORACIONES: [&str; 7] = [
    "vista_ciudad",
    "playground",
    "creditos",
    "dial_al_cero",
    "cuaderno_del_jefe",
    "clasico",
    "taller",
];

fn es_parada(texto: &str) -> bool {
    texto == "banco" || texto.parse::<u8>().is_ok_and(|n| n <= 15)
}

fn validar_cosmeticos(
    coleccion: &Coleccion,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let Leido {
        ruta,
        texto,
        fuente,
    } = &coleccion.cosmeticos;
    let mut ids = BTreeSet::new();
    for c in &fuente.cosmetico {
        let campo = format!("[[cosmetico]] {}", c.id);
        if !coincide(PATRON_INSIGNIA, &c.id) {
            problemas.error(ruta, &campo, "`id` en minúsculas y con «_», sin tildes");
        }
        if !ids.insert(&c.id) {
            problemas.error(ruta, &campo, "está repetido");
        }
        textos::corto(&c.nombre, 48, ruta, &format!("{campo}.nombre"), problemas);
        textos::revisar_terminos(&c.nombre, texto, terminos, ruta, &campo, problemas);
        let de_insignias = coleccion.logros.fuente.logro.iter();
        let de_insignias = de_insignias.filter(|l| l.recompensas.contains(&c.id));
        let maneras = usize::from(c.de_serie)
            + usize::from(c.precio.is_some())
            + usize::from(c.rango.is_some())
            + de_insignias.count();
        match maneras {
            1 => {}
            0 => problemas.error(
                ruta,
                &campo,
                "no hay manera de conseguirlo: ponle `de_serie`, `precio` o `rango`, o dalo como \
                 recompensa de una insignia",
            ),
            _ => problemas.error(
                ruta,
                &campo,
                "se consigue de más de una manera: deja una sola (de serie, comprado, por rango o \
                 por una insignia)",
            ),
        }
        if c.desde.is_some() && c.precio.is_none() {
            problemas.error(
                ruta,
                &campo,
                "`desde` dice cuándo sale a la venta: falta el `precio`",
            );
        }
    }
}

fn validar_renombres(contenido: &Contenido, problemas: &mut Problemas) {
    let Leido { ruta, fuente, .. } = &contenido.coleccion.renombres;
    let conceptos = &contenido.catalogos.conceptos.fuente.concepto;
    let clases: [(&str, &BTreeMap<String, String>, BTreeSet<&str>); 2] = [
        (
            "retos",
            &fuente.retos,
            contenido.retos().map(|r| r.fuente.id.as_str()).collect(),
        ),
        (
            "conceptos",
            &fuente.conceptos,
            conceptos.iter().map(|c| c.id.as_str()).collect(),
        ),
    ];
    for (clase, renombres, existen) in clases {
        for (antiguo, nuevo) in renombres {
            revisar_renombre(ruta, clase, antiguo, nuevo, &existen, problemas);
        }
    }
    let cajas = super::json::ids_de_cajas(contenido);
    let existen = cajas.iter().map(String::as_str).collect();
    for (antiguo, nuevo) in &fuente.cajas {
        revisar_renombre(ruta, "cajas", antiguo, nuevo, &existen, problemas);
    }
}

fn revisar_renombre(
    ruta: &str,
    clase: &str,
    antiguo: &str,
    nuevo: &str,
    existen: &BTreeSet<&str>,
    problemas: &mut Problemas,
) {
    let campo = format!("[{clase}] {antiguo}");
    if existen.contains(antiguo) {
        problemas.error(
            ruta,
            &campo,
            "todavía existe: un nombre retirado no se vuelve a usar",
        );
    }
    if !existen.contains(nuevo) {
        problemas.error(
            ruta,
            &campo,
            format!("{nuevo} no existe: si también ha cambiado, pon aquí su nombre de ahora"),
        );
    }
}
