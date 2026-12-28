//! Fase 13 (6.6.9 y 6.8.2): el JSON que viaja a la web, en `app/static/contenido/`.
//!
//! - `indice.json`: distritos, cajas, conceptos y secciones del Libro. Se descarga al abrir el juego.
//! - `coleccion.<huella>.json`: las insignias, los cosméticos y el glosario. Se descarga después: para
//!   jugar no hace falta.
//! - `cuaderno.<huella>.json`: los ejemplos del Cuaderno. Se descarga al abrirlo. Ver [`super::cuaderno`].
//! - `distritos/<distrito>.<huella>.json`: su plan del Jefe, sus escenas, sus retos, los malentendidos
//!   que citan, los guiones de sus láminas y sus minijuegos. El Archivo Municipal se parte por salas, y lo
//!   que solo usa la caja blindada va en su propio archivo, que se descarga al abrirla. La huella cambia con
//!   el contenido, así que el navegador nunca usa una copia vieja.
//! - `distritos/<distrito>.facil.<huella>.json`: sus textos de «Lectura fácil». Se descarga con ese ajuste
//!   puesto. Ver [`super::facil`].
//!
//! Las formas son las de `nucleo::contenido`, y antes de darlo por bueno se carga todo en un
//! `Catalogo`: lo que se escribe es lo que el núcleo sabe leer. No se versiona: lo genera
//! `cargo xtask contenido`.
//!
//! **Rust que se ve aquí:** `IndiceDeLaWeb` guarda una referencia al índice en vez de una copia:
//! solo existe mientras se escribe el archivo (parada 13).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use memoria::{Guion, Laminas, Minijuego};
use nucleo::contenido::{
    ArchivoDistrito, ArchivoIndice, Concepto, CuandoEscena, Cuerpo, Distrito, Escena, Indice,
    LA_BLINDADA, Malentendido, Ranura, Reto, SeccionLibro, VERSION_CONTENIDO,
};
use nucleo::{Caja, CajaId, Catalogo, ClaseCaja, ConceptoId, Parada, RetoId};
use serde::Serialize;

use super::Problemas;
use super::compilar::{self, nivel};
use super::cuaderno;
use super::distrito::{Aspecto, ClaseFuente, DistritoFuente, Sala, parada_de, salas};
use super::escena::EscenaLeida;
use super::escribano;
use super::facil;
use super::fuente::Estado;
use super::leer::{self, Contenido, RetoLeido};
use super::plan::{self, PlanLeido};
use super::referencias::{capitulo_de, malentendidos_citados};
use crate::peso::{con_brotli, kb};

/// Presupuestos del canon (d.17), comprimido con brotli.
const MAXIMO_INDICE: u64 = 20 * 1024;
const MAXIMO_DISTRITO: u64 = 40 * 1024;
/// Las insignias, los cosméticos y el glosario. No está en el canon: hoy son 8 KB, y faltan casi todos los
/// textos de ambiente y los 120 términos.
const MAXIMO_COLECCION: u64 = 24 * 1024;
/// Los ejemplos del Cuaderno. Tampoco está en el canon.
const MAXIMO_CUADERNO: u64 = 24 * 1024;
/// Los textos de «Lectura fácil» de un distrito o de una sala. Tampoco está en el canon: los más largos son 9 KB.
const MAXIMO_FACIL: u64 = 12 * 1024;

/// La etiqueta de los retos con un comportamiento que sorprende: uno sale en cada golpe del día.
const ETIQUETA_RAREZA: &str = "rareza";

/// Qué contenido sale (7.8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perfil {
    /// Todo menos los retos retirados, para probar lo que está a medias.
    Desarrollo,
    /// Lo que ve quien juega: de los distritos publicados, los retos publicados; de los demás, solo su
    /// nombre y sus conceptos.
    Publicacion,
}

impl Perfil {
    pub(super) fn trae_distrito(self, distrito: &leer::Distrito) -> bool {
        distrito.fuente.publicado || (self == Perfil::Desarrollo && !distrito.solo_apuntado())
    }

    pub(super) fn trae_reto(self, reto: &RetoLeido) -> bool {
        match self {
            Perfil::Desarrollo => reto.fuente.estado != Estado::Retirado,
            Perfil::Publicacion => reto.fuente.estado == Estado::Publicado,
        }
    }
}

/// `indice.json`: el índice que lee el núcleo y lo que solo mira la interfaz.
#[derive(Serialize)]
struct IndiceDeLaWeb<'a> {
    #[serde(flatten)]
    indice: &'a Indice,
    /// Dónde están los ejemplos del Cuaderno: `"cuaderno.3f9a1c.json"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    cuaderno: Option<String>,
    /// Dónde están los textos de «Lectura fácil» de cada distrito: en el Archivo Municipal, uno por sala. Los que no
    /// tienen ninguno no salen.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    textos_faciles: BTreeMap<&'a str, Vec<String>>,
}

/// Un JSON listo para escribir.
#[derive(Debug)]
pub struct ArchivoJson {
    /// Desde la carpeta del contenido: `indice.json` o `distritos/05-el-puerto.3f9a1c.json`.
    pub ruta: String,
    pub texto: String,
    /// Bytes comprimido con brotli.
    pub brotli: u64,
}

/// Convierte el contenido en sus JSON; el índice es el primero. Lo que pesa de más se apunta en
/// `problemas`. Falla si el núcleo no puede leer el resultado, que no debería pasar con un contenido
/// validado.
pub fn generar(
    contenido: &Contenido,
    instantaneas: &Path,
    perfil: Perfil,
    problemas: &mut Problemas,
) -> Result<Vec<ArchivoJson>, String> {
    let mut indice = Indice {
        version: VERSION_CONTENIDO,
        distritos: Vec::new(),
        cajas: Vec::new(),
        conceptos: conceptos(contenido),
        libro: contenido
            .catalogos
            .libro
            .fuente
            .seccion
            .iter()
            .map(|s| SeccionLibro {
                id: s.id.clone(),
                titulo: s.titulo.clone(),
                es: s.es.clone(),
                en: s.en.clone(),
            })
            .collect(),
        rarezas: Vec::new(),
        coleccion: None,
        renombres: contenido.coleccion.renombres(),
    };
    let mut de_distritos = Vec::new();
    let mut textos_faciles: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for distrito in &contenido.distritos {
        let f = &distrito.fuente;
        let publicado = perfil.trae_distrito(distrito);
        let mut archivos = Vec::new();
        for parte in partes(f).into_iter().filter(|_| publicado) {
            let suyos = retos_de(distrito, parte, perfil);
            let mut retos = Vec::new();
            // En el Archivo Municipal, con la primera sala.
            let plan = distrito.plan.as_ref().filter(|_| parte.es_la_entrada());
            let mut codigos = plan.map(PlanLeido::codigos).unwrap_or_default();
            for &reto in &suyos {
                let compilado = compilar::compilar(contenido, reto, instantaneas, problemas)
                    .map_err(|e| format!("{}: {e}", reto.ruta))?;
                retos.push(sin_lo_que_no_se_ensena(compilado.reto));
                codigos.extend(compilado.codigos);
            }
            let archivo = ArchivoDistrito {
                version: VERSION_CONTENIDO,
                distrito: f.id.clone(),
                sala: parte.nombre().map(str::to_string),
                retos,
                malentendidos: malentendidos(contenido, &suyos),
                escribano: escribano::fichas(&contenido.escribano, &codigos),
                plan: plan.map(|p| plan::compilar(p, f.etapa_relacionada.clone())),
                escenas: escenas(distrito, parte),
                laminas: Laminas {
                    guiones: guiones(contenido, distrito, parte, &suyos, plan),
                    minijuegos: minijuegos(distrito, parte),
                },
            };
            let nombre = parte.archivo(f);
            let json = a_json(&archivo)?;
            let archivo = ArchivoJson {
                ruta: format!("distritos/{nombre}.{}.json", huella(&json.0)),
                texto: json.0,
                brotli: json.1,
            };
            if archivo.brotli > MAXIMO_DISTRITO {
                let consejo = if f.parada == Parada::Numero(6) && !f.con_salas() {
                    "pártelo por salas"
                } else {
                    "quita retos o acorta sus textos"
                };
                problemas.error(
                    &distrito.ruta,
                    "",
                    format!(
                        "{}: {consejo}",
                        pesa_de_mas(&nombre, archivo.brotli, MAXIMO_DISTRITO)
                    ),
                );
            }
            archivos.push(ArchivoIndice {
                ruta: archivo.ruta.clone(),
                sala: parte.nombre().map(str::to_string),
            });
            de_distritos.push(archivo);
        }
        for sala in salas(f).into_iter().filter(|_| publicado) {
            let suyo = |r: &&RetoLeido| {
                perfil.trae_reto(r) && sala.is_none_or(|s| s == sala_de(distrito, &r.fuente.id))
            };
            let parte = Parte::Sala(sala);
            let plan = distrito.plan.as_ref().filter(|_| parte.es_la_entrada());
            let Some(faciles) = facil::compilar(distrito.retos.iter().filter(suyo), plan) else {
                continue;
            };
            let (texto, brotli) = a_json(&faciles)?;
            let nombre = format!("{}.facil", parte.archivo(f));
            if brotli > MAXIMO_FACIL {
                let mensaje = pesa_de_mas(&nombre, brotli, MAXIMO_FACIL);
                problemas.error(&distrito.ruta, "", mensaje);
            }
            let ruta = format!("distritos/{nombre}.{}.json", huella(&texto));
            let suyas = textos_faciles.entry(&f.id).or_default();
            suyas.push(ruta.clone());
            de_distritos.push(ArchivoJson {
                ruta,
                texto,
                brotli,
            });
        }
        if publicado {
            indice.cajas.extend(cajas(distrito));
            indice.rarezas.extend(rarezas(distrito, perfil));
        }
        indice.distritos.push(Distrito {
            id: f.id.clone(),
            parada: f.parada,
            nombre: f.nombre.clone(),
            // En desarrollo se cargan también los que están a medias, pero sin cajas no hay adónde ir.
            publicado: f.publicado || (publicado && !cajas(distrito).is_empty()),
            pestillo: f.pestillo.clone(),
            insignia: f.insignia.clone(),
            tras: f
                .desbloqueo
                .iter()
                .flat_map(|d| &d.tras)
                .filter_map(|id| parada_de(id))
                .collect(),
            archivos,
        });
    }

    let mut sueltos = Vec::new();
    let glosario = &contenido.catalogos.glosario.fuente;
    if let Some(coleccion) = contenido.coleccion.compilar(glosario) {
        let (texto, brotli) = a_json(&coleccion)?;
        if brotli > MAXIMO_COLECCION {
            problemas.error(
                &contenido.coleccion.logros.ruta,
                "",
                pesa_de_mas("coleccion", brotli, MAXIMO_COLECCION),
            );
        }
        let ruta = format!("coleccion.{}.json", huella(&texto));
        indice.coleccion = Some(ruta.clone());
        sueltos.push(ArchivoJson {
            ruta,
            texto,
            brotli,
        });
    }

    let mut de_la_web = IndiceDeLaWeb {
        indice: &indice,
        cuaderno: None,
        textos_faciles,
    };
    if let Some(del_cuaderno) = cuaderno::compilar(&contenido.catalogos) {
        let (texto, brotli) = a_json(&del_cuaderno)?;
        if brotli > MAXIMO_CUADERNO {
            problemas.error(
                &contenido.catalogos.glosario.ruta,
                "",
                pesa_de_mas("cuaderno", brotli, MAXIMO_CUADERNO),
            );
        }
        let ruta = format!("cuaderno.{}.json", huella(&texto));
        de_la_web.cuaderno = Some(ruta.clone());
        sueltos.push(ArchivoJson {
            ruta,
            texto,
            brotli,
        });
    }

    let (texto, brotli) = a_json(&de_la_web)?;
    if brotli > MAXIMO_INDICE {
        problemas.error(
            &contenido.catalogos.conceptos.ruta,
            "",
            pesa_de_mas("indice", brotli, MAXIMO_INDICE),
        );
    }
    let mut todos = vec![ArchivoJson {
        ruta: "indice.json".into(),
        texto,
        brotli,
    }];
    todos.extend(sueltos);
    todos.extend(de_distritos);
    comprobar(&todos)?;
    Ok(todos)
}

/// En los retos de huecos y de ordenar, a quien falla se le enseña el comentario de lo que ha puesto, y no lo
/// que dice `rustc` de ese programa. Es lo que más pesaba de un distrito, y no lo leía nadie.
fn sin_lo_que_no_se_ensena(mut reto: Reto) -> Reto {
    match &mut reto.cuerpo {
        Cuerpo::Hueco {
            huecos,
            combinaciones,
            ..
        } => {
            for respuesta in huecos.iter_mut().flat_map(|h| &mut h.respuestas) {
                respuesta.dictamen = None;
            }
            for combinacion in combinaciones {
                combinacion.dictamen = None;
            }
        }
        Cuerpo::Ordenar { trampas, .. } => {
            for trampa in trampas {
                trampa.dictamen = None;
            }
        }
        _ => {}
    }
    reto
}

/// Escribe los JSON en `destino` y borra los de antes: llevan otra huella y ya no los pide nadie.
pub fn escribir(archivos: &[ArchivoJson], destino: &Path) -> Result<(), String> {
    let carpeta = destino.join("distritos");
    std::fs::create_dir_all(&carpeta)
        .map_err(|e| format!("no se pudo crear {}: {e}", carpeta.display()))?;
    for carpeta in [destino, &carpeta] {
        let entradas = std::fs::read_dir(carpeta).map_err(|e| e.to_string())?;
        for entrada in entradas.flatten() {
            if entrada.path().extension().is_some_and(|e| e == "json") {
                let _ = std::fs::remove_file(entrada.path());
            }
        }
    }
    for archivo in archivos {
        std::fs::write(destino.join(&archivo.ruta), &archivo.texto)
            .map_err(|e| format!("no se pudo escribir {}: {e}", archivo.ruta))?;
    }
    Ok(())
}

/// Lo lee todo como lo leerá la web.
fn comprobar(archivos: &[ArchivoJson]) -> Result<(), String> {
    let (indice, demas) = archivos.split_first().ok_or("no hay índice")?;
    let mut catalogo = Catalogo::desde_json(&indice.texto).map_err(|e| e.to_string())?;
    let coleccion = catalogo.indice().coleccion.clone();
    // El del Cuaderno y los de «Lectura fácil» solo los lee la interfaz.
    let solo_interfaz = |ruta: &str| ruta.starts_with("cuaderno.") || ruta.contains(".facil.");
    let del_nucleo = demas.iter().filter(|a| !solo_interfaz(&a.ruta));
    for archivo in del_nucleo {
        let leido = if coleccion.as_ref() == Some(&archivo.ruta) {
            catalogo.cargar_coleccion(&archivo.texto)
        } else {
            catalogo.cargar_json::<Laminas>(&archivo.texto).map(drop)
        };
        leido.map_err(|e| format!("{}: {e}", archivo.ruta))?;
    }
    Ok(())
}

fn a_json(valor: &impl Serialize) -> Result<(String, u64), String> {
    let texto = serde_json::to_string(valor).map_err(|e| e.to_string())?;
    let brotli = con_brotli(texto.as_bytes())?;
    Ok((texto, brotli))
}

fn pesa_de_mas(nombre: &str, brotli: u64, maximo: u64) -> String {
    format!(
        "{nombre}.json pesa {} con brotli (máximo {})",
        kb(brotli),
        kb(maximo)
    )
}

// ---------------------------------------------------------------------------------------------
// Qué va en cada archivo
// ---------------------------------------------------------------------------------------------

/// Cada uno de los archivos en los que se parte un distrito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Parte {
    /// Todo el distrito o, en el Archivo Municipal, una de sus salas.
    Sala(Option<Sala>),
    /// Lo que solo usa la caja blindada.
    Blindada,
}

impl Parte {
    /// Como lo busca el núcleo en el índice.
    fn nombre(self) -> Option<&'static str> {
        match self {
            Parte::Sala(sala) => sala.map(Sala::nombre),
            Parte::Blindada => Some(LA_BLINDADA),
        }
    }

    /// El nombre de su archivo, sin la huella.
    fn archivo(self, f: &DistritoFuente) -> String {
        match self.nombre() {
            None => f.id.clone(),
            Some(parte) => format!("{}-{parte}", f.id),
        }
    }

    /// ¿Es lo primero que se descarga del distrito?
    fn es_la_entrada(self) -> bool {
        matches!(self, Parte::Sala(None | Some(Sala::P06a)))
    }
}

fn partes(f: &DistritoFuente) -> Vec<Parte> {
    let blindada = f.cajas.iter().any(|c| c.clase == ClaseFuente::Blindada);
    let salas = salas(f).into_iter().map(Parte::Sala);
    salas.chain(blindada.then_some(Parte::Blindada)).collect()
}

/// La sala de un reto del Archivo Municipal: la de la caja que lo usa o, si no lo usa ninguna, la de
/// su capítulo (el 6 en la primera y el 7 en la segunda).
pub(super) fn sala_de(distrito: &leer::Distrito, id: &str) -> Sala {
    let f = &distrito.fuente;
    let en_ranuras = f.cajas.iter().find_map(|caja| {
        caja.ranuras
            .iter()
            .any(|r| r.variantes.iter().any(|v| v == id))
            .then_some(caja.sala)
            .flatten()
    });
    let montajes = f
        .cajas_de_sala
        .iter()
        .map(|c| (c.sala, &c.reto, &c.montaje))
        .chain(
            f.caja_del_distrito
                .iter()
                .map(|c| (Sala::P06b, &c.reto, &c.montaje)),
        );
    let en_montajes = || {
        montajes.into_iter().find_map(|(sala, reto, montaje)| {
            let suyo = montaje == id
                || reto.as_deref() == Some(id)
                || pasos_de(distrito, montaje).iter().any(|p| p == id);
            suyo.then_some(sala)
        })
    };
    en_ranuras
        .or_else(en_montajes)
        .unwrap_or_else(|| sala_del_capitulo(id))
}

fn sala_del_capitulo(id: &str) -> Sala {
    match capitulo_de(id) {
        Some(7) => Sala::P06b,
        _ => Sala::P06a,
    }
}

fn pasos_de<'a>(distrito: &'a leer::Distrito, montaje: &str) -> &'a [String] {
    distrito
        .retos
        .iter()
        .find(|r| r.fuente.id == montaje)
        .and_then(|r| r.fuente.montaje.as_ref())
        .map_or(&[], |m| m.pasos.as_slice())
}

/// Los retos de un archivo: los de esa sala y, con la primera del Archivo Municipal, también los que pregunta el
/// plan, que habla de las dos. Esos van en los dos archivos: así ninguno necesita al otro. Lo mismo con un reto de
/// la caja blindada que también use otra caja o el plan.
fn retos_de(distrito: &leer::Distrito, parte: Parte, perfil: Perfil) -> Vec<&RetoLeido> {
    let preguntas = || distrito.plan.iter().flat_map(|p| p.preguntas());
    let del_plan: BTreeSet<&str> = preguntas().map(|(_, id)| id).collect();
    let en_cajas = |clase: ClaseFuente| -> BTreeSet<&str> {
        let cajas = distrito.fuente.cajas.iter().filter(|c| c.clase == clase);
        let ranuras = cajas.flat_map(|c| &c.ranuras);
        ranuras
            .flat_map(|r| r.variantes.iter().map(String::as_str))
            .collect()
    };
    let de_la_blindada = en_cajas(ClaseFuente::Blindada);
    let de_las_demas = en_cajas(ClaseFuente::Obligatoria);
    let suyo = |id: &str| match parte {
        Parte::Blindada => de_la_blindada.contains(id),
        Parte::Sala(_) if parte.es_la_entrada() && del_plan.contains(id) => true,
        Parte::Sala(sala) => {
            (!de_la_blindada.contains(id) || de_las_demas.contains(id))
                && sala.is_none_or(|s| s == sala_de(distrito, id))
        }
    };
    let salen = distrito.retos.iter().filter(|r| perfil.trae_reto(r));
    salen.filter(|r| suyo(&r.fuente.id)).collect()
}

/// Los retos de un distrito con la etiqueta de las rarezas.
fn rarezas(distrito: &leer::Distrito, perfil: Perfil) -> impl Iterator<Item = RetoId> {
    distrito
        .retos
        .iter()
        .filter(move |r| perfil.trae_reto(r))
        .filter(|r| r.fuente.etiquetas.iter().any(|e| e == ETIQUETA_RAREZA))
        .map(|r| RetoId(r.fuente.id.clone()))
}

/// Los malentendidos que citan esos retos, en el orden del catálogo.
fn malentendidos(contenido: &Contenido, retos: &[&RetoLeido]) -> Vec<Malentendido> {
    let citados: BTreeSet<String> = retos
        .iter()
        .flat_map(|r| malentendidos_citados(&r.fuente))
        .map(|(_, id)| id)
        .collect();
    contenido
        .catalogos
        .malentendidos
        .fuente
        .malentendido
        .iter()
        .filter(|m| citados.contains(&m.id))
        .map(|m| Malentendido {
            id: m.id.clone(),
            concepto: ConceptoId(m.concepto.clone()),
            cuaderno: m.cuaderno.clone(),
            contraste: m.contraste.iter().cloned().map(RetoId).collect(),
        })
        .collect()
}

/// Los guiones del distrito (o de la sala) y los que piden su plan y sus retos, que pueden ser de otro. Un
/// reto pide el suyo o, si no tiene, el de su concepto principal.
fn guiones(
    contenido: &Contenido,
    distrito: &leer::Distrito,
    parte: Parte,
    retos: &[&RetoLeido],
    plan: Option<&PlanLeido>,
) -> Vec<Guion> {
    let pedidos: BTreeSet<&str> = retos
        .iter()
        .filter_map(|r| {
            let del_concepto = || {
                let concepto = contenido.catalogos.concepto(r.fuente.conceptos.first()?)?;
                concepto.guion.as_deref()
            };
            r.fuente.guion.as_deref().or_else(del_concepto)
        })
        .chain(plan.iter().flat_map(|p| p.guiones()))
        .collect();
    // Los que no pide nadie van con el distrito, y no con la caja blindada. Los de sus retos solo viajan con ella.
    let de_la_blindada = guiones_de_la_blindada(contenido, distrito);
    let propio = |id: &str| match parte {
        Parte::Blindada => false,
        Parte::Sala(sala) => {
            distrito.guiones.iter().any(|g| g.lamina.id == id)
                && !de_la_blindada.contains(id)
                && sala.is_none_or(|s| s == sala_del_capitulo(id))
        }
    };
    contenido
        .guiones()
        .map(|g| &g.lamina)
        .filter(|g| pedidos.contains(g.id.as_str()) || propio(&g.id))
        .cloned()
        .collect()
}

/// Las láminas propias de los retos de la caja blindada. La de una llave no cuenta: también se ve fuera de ella.
fn guiones_de_la_blindada<'a>(
    contenido: &Contenido,
    distrito: &'a leer::Distrito,
) -> BTreeSet<&'a str> {
    let de_una_llave = |id: &str| {
        let mut conceptos = contenido.catalogos.conceptos.fuente.concepto.iter();
        conceptos.any(|c| c.guion.as_deref() == Some(id))
    };
    let retos = retos_de(distrito, Parte::Blindada, Perfil::Desarrollo);
    let suyos = retos.into_iter().filter_map(|r| r.fuente.guion.as_deref());
    suyos.filter(|id| !de_una_llave(id)).collect()
}

/// Las escenas de un distrito, o las de una de sus salas. Con la caja blindada no viaja ninguna.
fn escenas(distrito: &leer::Distrito, parte: Parte) -> Vec<Escena> {
    let suya = |e: &&EscenaLeida| match parte {
        Parte::Blindada => false,
        Parte::Sala(sala) => sala.is_none_or(|s| s == sala_de_la_escena(distrito, &e.cuando)),
    };
    let suyas = distrito.escenas.iter();
    suyas.filter(suya).map(EscenaLeida::compilar).collect()
}

/// En el Archivo Municipal, cada escena va con la sala en la que pasa: cuando le toca salir, esa ya se ha
/// descargado.
pub(super) fn sala_de_la_escena(distrito: &leer::Distrito, cuando: &CuandoEscena) -> Sala {
    let en_la_segunda = match cuando.caja() {
        Some(id) => cajas(distrito)
            .iter()
            .any(|c| c.id == *id && c.sala.as_deref() == Some(Sala::P06b.nombre())),
        // La caja que termina el distrito es de la segunda.
        None => *cuando == CuandoEscena::AlTerminar,
    };
    match en_la_segunda {
        true => Sala::P06b,
        false => Sala::P06a,
    }
}

/// Los minijuegos van con la entrada del distrito: en el Archivo, con la primera sala.
fn minijuegos(distrito: &leer::Distrito, parte: Parte) -> Vec<Minijuego> {
    let suyos = distrito.minijuegos.iter().filter(|_| parte.es_la_entrada());
    suyos.map(|m| m.lamina.clone()).collect()
}

fn conceptos(contenido: &Contenido) -> Vec<Concepto> {
    contenido
        .catalogos
        .conceptos
        .fuente
        .concepto
        .iter()
        .filter_map(|c| {
            Some(Concepto {
                id: ConceptoId(c.id.clone()),
                nombre: c.nombre.clone(),
                llave: c.llave.clone(),
                parada: parada_de(&c.distrito)?,
                libro: c.libro.clone(),
                prerrequisitos: c.prerrequisitos.iter().cloned().map(ConceptoId).collect(),
                guion: c.guion.clone(),
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Las cajas
// ---------------------------------------------------------------------------------------------

/// Los identificadores de todas las cajas, también los de los distritos que aún no se publican.
pub(super) fn ids_de_cajas(contenido: &Contenido) -> Vec<String> {
    let todas = contenido.distritos.iter().flat_map(cajas);
    todas.map(|caja| caja.id.0).collect()
}

/// Las cajas de un distrito en el orden en que se juegan. En el Archivo Municipal: las de la primera
/// sala y la que la cierra, y después las de la segunda y la del distrito.
pub(super) fn cajas(distrito: &leer::Distrito) -> Vec<Caja> {
    let f = &distrito.fuente;
    let mut lista = Vec::new();
    for sala in salas(f) {
        lista.extend(f.cajas.iter().filter(|c| c.sala == sala).map(|c| {
            Caja {
                id: CajaId(format!("{}/{}", f.id, c.id)),
                parada: f.parada,
                sala: sala.map(|s| s.nombre().to_string()),
                nombre: c.nombre.clone(),
                clase: match c.aspecto {
                    Aspecto::Taquilla => ClaseCaja::Taquilla,
                    Aspecto::Hucha => ClaseCaja::Hucha,
                    Aspecto::CajaFuerte => ClaseCaja::CajaFuerte,
                    Aspecto::CajaBlindada => ClaseCaja::CajaBlindada,
                },
                ranuras: c
                    .ranuras
                    .iter()
                    .map(|r| Ranura {
                        concepto: ConceptoId(r.concepto.clone()),
                        nivel: nivel(r.nivel),
                        variantes: r.variantes.iter().cloned().map(RetoId).collect(),
                    })
                    .collect(),
                intercaladas: c.intercaladas,
                montaje: None,
                reto: None,
            }
        }));
        for c in f.cajas_de_sala.iter().filter(|c| Some(c.sala) == sala) {
            lista.push(caja_montada(
                distrito,
                sala,
                ClaseCaja::Sala,
                &c.reto,
                &c.montaje,
            ));
        }
    }
    for fase in &f.fases {
        let reto = Some(fase.reto.clone());
        let clase = ClaseCaja::Sala;
        lista.push(caja_montada(distrito, None, clase, &reto, &fase.montaje));
    }
    if let Some(c) = &f.caja_del_distrito {
        let sala = f.con_salas().then_some(Sala::P06b);
        lista.push(caja_montada(
            distrito,
            sala,
            ClaseCaja::Distrito,
            &c.reto,
            &c.montaje,
        ));
    }
    lista
}

/// La caja del distrito, la de una sala o una fase del Banco Central: sus ruedas son los pasos del montaje, y su nombre, el
/// título del montaje. Su identificador es el del reto de escribirla: `J05`.
fn caja_montada(
    distrito: &leer::Distrito,
    sala: Option<Sala>,
    clase: ClaseCaja,
    reto: &Option<String>,
    montaje: &str,
) -> Caja {
    let buscar = |id: &str| distrito.retos.iter().find(|r| r.fuente.id == id);
    let ranuras = pasos_de(distrito, montaje)
        .iter()
        .filter_map(|id| {
            let paso = &buscar(id)?.fuente;
            Some(Ranura {
                concepto: ConceptoId(paso.conceptos.first()?.clone()),
                nivel: nivel(paso.nivel),
                variantes: vec![RetoId(id.clone())],
            })
        })
        .collect();
    Caja {
        id: CajaId(montaje.trim_end_matches('m').to_string()),
        parada: distrito.fuente.parada,
        sala: sala.map(|s| s.nombre().to_string()),
        nombre: buscar(montaje).map_or_else(String::new, |r| r.fuente.titulo.clone()),
        clase,
        ranuras,
        intercaladas: 0,
        montaje: Some(RetoId(montaje.to_string())),
        reto: reto.clone().map(RetoId),
    }
}

/// FNV-1a de 64 bits, en 6 cifras hexadecimales: basta para que cambie el nombre del archivo
/// cuando cambia su contenido.
fn huella(texto: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in texto.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:06x}", h & 0xff_ffff)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_huella_cambia_con_el_contenido() {
        assert_ne!(huella("a"), huella("b"));
        assert_eq!(huella("a").len(), 6);
    }

    #[test]
    fn el_mensaje_dice_cuanto_pesa_y_cuanto_puede_pesar() {
        assert_eq!(
            pesa_de_mas("06-archivo-municipal", 58 * 1024, MAXIMO_DISTRITO),
            "06-archivo-municipal.json pesa 58.0 KB con brotli (máximo 40.0 KB)"
        );
    }
}
