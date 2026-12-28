//! Fase 3 (6.8.2): lo que un archivo cita de otro. Los retos, los distritos, los catálogos y los
//! guiones se escriben por separado y se nombran con identificadores; aquí se comprueba que lo que se
//! nombra existe y encaja.
//!
//! **Rust que se ve aquí:** en `necesita_guion_propio`, un `match` mira la parada y el nivel a la
//! vez, y `5 | 6` junta dos paradas en el mismo brazo (parada 8).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use nucleo::Parada;
use serde_json::Value;

use super::Problemas;
use super::catalogos::{MalentendidoFuente, buscar_ciclo};
use super::codigo::{fichas_significativas, sin_pruebas};
use super::compilar::tabla_de_la_traza;
use super::distrito::{Aspecto, ClaseFuente};
use super::escribano;
use super::fuente::*;
use super::glosario;
use super::leer::{Contenido, Distrito, RetoLeido};
use super::validar::{codigo_canonico, codigo_resuelto};

/// Los retos N2 y N3 que necesitan un guion propio (canon K96): propiedad, préstamos y tiempos de vida, donde lo que cuenta es
/// seguir la llave línea a línea. En las paradas 5 y 6 son todos. En la 13, los que van de cintas: cuánto dura cada cosa (C14.1 y
/// C14.2) y los difíciles de `'a` (C14.3). En los demás se lee una firma o un tipo, y basta la lámina de su concepto: con una por
/// reto, el JSON de la Torre pasaría de los 40 KB que se descargan.
fn necesita_guion_propio(parada: Parada, llave: &str, nivel: Nivel) -> bool {
    match (parada, nivel) {
        (Parada::Numero(5 | 6), Nivel::N2 | Nivel::N3) => true,
        (Parada::Numero(13), Nivel::N2) => matches!(llave, "C14.1" | "C14.2"),
        (Parada::Numero(13), Nivel::N3) => matches!(llave, "C14.1" | "C14.2" | "C14.3"),
        _ => false,
    }
}

/// La primera caja del distrito con un reto de escribir: hasta `J02` solo hay montaje (canon K98).
const PRIMER_J_DE_ESCRIBIR: u32 = 3;

/// `repo` es la raíz del repositorio: ahí están las etapas del juego de terminal que se citan.
pub fn validar(contenido: &Contenido, repo: &Path, problemas: &mut Problemas) {
    validar_catalogos(contenido, problemas);
    escribano::validar_referencias(contenido, problemas);
    glosario::validar_referencias(contenido, problemas);
    for distrito in &contenido.distritos {
        validar_distrito(contenido, distrito, repo, problemas);
        for reto in &distrito.retos {
            validar_reto(contenido, distrito, reto, repo, problemas);
        }
    }
    validar_orden_de_los_distritos(contenido, problemas);
    validar_ranuras(contenido, problemas);
    avisar_de_titulos_repetidos(contenido, problemas);
}

/// En el Archivo y en el Cuaderno, un reto se reconoce por su título. Pueden llamarse igual los que salen de una misma plantilla
/// y la caja del distrito con su montaje, `J05` y `J05m`.
fn avisar_de_titulos_repetidos(contenido: &Contenido, problemas: &mut Problemas) {
    let mut vistos: BTreeMap<String, &RetoLeido> = BTreeMap::new();
    for reto in contenido.distritos.iter().flat_map(|d| &d.retos) {
        let clave = reto.fuente.titulo.to_lowercase();
        let Some(otro) = vistos.get(&clave) else {
            vistos.insert(clave, reto);
            continue;
        };
        let sin_m = |r: &RetoLeido| r.fuente.id.trim_end_matches('m').to_string();
        if otro.ruta != reto.ruta && sin_m(otro) != sin_m(reto) {
            let mensaje = format!("«{}» ya es el de {}", reto.fuente.titulo, otro.fuente.id);
            problemas.aviso(&reto.ruta, "titulo", mensaje);
        }
    }
}

/// El capítulo del temario de un identificador: `R05.51`, `C05.4`, `G05-mover-string`, `J05` y `PL05.1`
/// son del 5.
pub fn capitulo_de(id: &str) -> Option<u32> {
    let desde = id.find(|c: char| c.is_ascii_digit())?;
    id.get(desde..desde + 2)?.parse().ok()
}

fn validar_catalogos(contenido: &Contenido, problemas: &mut Problemas) {
    let catalogos = &contenido.catalogos;
    let ruta = &catalogos.conceptos.ruta;
    for c in &catalogos.conceptos.fuente.concepto {
        let campo = format!("[[concepto]] {}", c.id);
        if catalogos.seccion(&c.libro).is_none() {
            problemas.error(ruta, &campo, falta_seccion(&c.libro));
        }
        if let Some(guion) = &c.guion
            && contenido.guion(guion).is_none()
        {
            problemas.error(ruta, &campo, format!("el guion {guion} no existe"));
        }
        // Los conceptos se pueden apuntar antes de que exista su distrito.
        if let Some(distrito) = contenido.distritos.iter().find(|d| d.carpeta == c.distrito)
            && let Some(capitulo) = capitulo_de(&c.id)
            && !distrito.fuente.capitulos_temario.contains(&capitulo)
        {
            problemas.error(
                ruta,
                &campo,
                format!("es del capítulo {capitulo}, que no se da en {}", c.distrito),
            );
        }
    }
    for m in &catalogos.malentendidos.fuente.malentendido {
        if let Err(mensaje) = comprobar_contraste(contenido, m) {
            let campo = format!("[[malentendido]] {}", m.id);
            problemas.error(&catalogos.malentendidos.ruta, campo, mensaje);
        }
    }
}

/// El repaso busca los dos retos de `contraste` entre los de la llave de la idea: los que se corrigen sin el taller,
/// en la primera parada que la practica. Uno de fuera no saldría nunca. Los de la caja blindada tampoco valen: es
/// opcional, y puede que nadie la haya abierto.
fn comprobar_contraste(contenido: &Contenido, m: &MalentendidoFuente) -> Result<(), String> {
    for id in &m.contraste {
        let Some(reto) = contenido.buscar(id) else {
            return Err(format!("`contraste` cita el reto {id}, que no existe"));
        };
        if matches!(
            reto.fuente.tipo,
            TipoReto::Escribir | TipoReto::Encargo | TipoReto::Montaje
        ) {
            return Err(format!(
                "`contraste` cita el reto {id}, que es de los que no salen al repasar"
            ));
        }
        if !variantes_del_repaso(contenido, &m.concepto).contains(&id) {
            return Err(format!(
                "`contraste` cita el reto {id}, que no está en las ruedas de {}",
                m.concepto
            ));
        }
    }
    match m.contraste.as_slice() {
        [uno, otro] if uno == otro => Err(format!("`contraste` cita dos veces el reto {uno}")),
        _ => Ok(()),
    }
}

/// Los retos de las ruedas de una llave en la primera parada que la practica, sin la caja blindada.
fn variantes_del_repaso<'a>(contenido: &'a Contenido, concepto: &str) -> Vec<&'a String> {
    let ruedas = || {
        let cajas = contenido.distritos.iter().flat_map(|d| {
            let cajas = d.fuente.cajas.iter();
            cajas.map(move |caja| ((&d.carpeta, caja.sala), caja))
        });
        cajas
            .filter(|(_, caja)| caja.clase == ClaseFuente::Obligatoria)
            .flat_map(|(parada, caja)| caja.ranuras.iter().map(move |r| (parada, r)))
            .filter(|(_, ranura)| ranura.concepto == concepto)
    };
    let primera = ruedas().next().map(|(parada, _)| parada);
    ruedas()
        .filter(|(parada, _)| Some(*parada) == primera)
        .flat_map(|(_, ranura)| &ranura.variantes)
        .collect()
}

fn falta_seccion(id: &str) -> String {
    format!("la sección {id} del Libro no está en libro.toml")
}

/// Las líneas del guion en las que pasa algo: `mover` con `botin` da la línea en la que `botin`
/// entrega su llave. Vacía si no pasa nunca.
pub fn lineas_del_evento(guion: &memoria::Guion, evento: &EventoGuion) -> Vec<u32> {
    let es_el_evento = |op: &memoria::Op| {
        // El TOML del guion llama a cada operación y a cada campo igual que aquí: se compara con esa
        // forma en vez de repetir la lista de operaciones.
        let op = serde_json::to_value(op).unwrap_or_default();
        op["op"] == evento.evento.as_str()
            && ["de", "variable"]
                .iter()
                .any(|campo| op[campo] == evento.variable.as_str())
    };
    let lineas: BTreeSet<u32> = guion
        .pasos
        .iter()
        .filter(|paso| paso.ops.iter().any(es_el_evento))
        .map(|paso| u32::from(paso.linea))
        .collect();
    lineas.into_iter().collect()
}

// ---------------------------------------------------------------------------------------------
// Los distritos
// ---------------------------------------------------------------------------------------------

fn validar_distrito(
    contenido: &Contenido,
    distrito: &Distrito,
    repo: &Path,
    problemas: &mut Problemas,
) {
    let f = &distrito.fuente;
    let ruta = distrito.ruta.as_str();
    let catalogos = &contenido.catalogos;

    for seccion in &f.capitulos_libro {
        if catalogos.seccion(seccion).is_none() {
            problemas.error(ruta, "capitulos_libro", falta_seccion(seccion));
        }
    }
    if let Some(etapa) = &f.etapa_relacionada {
        validar_etapa(etapa, repo, ruta, "etapa_relacionada", problemas);
    }

    let suyos: BTreeSet<&str> = catalogos
        .conceptos
        .fuente
        .concepto
        .iter()
        .filter(|c| c.distrito == f.id)
        .map(|c| c.id.as_str())
        .collect();
    let citados: BTreeSet<&str> = f.conceptos.iter().map(String::as_str).collect();
    let lista = |ids: Vec<&str>| ids.join(", ");
    let sobran: Vec<&str> = citados.difference(&suyos).copied().collect();
    if !sobran.is_empty() {
        problemas.error(
            ruta,
            "conceptos",
            format!("conceptos.toml no pone en este distrito {}", lista(sobran)),
        );
    }
    let faltan: Vec<&str> = suyos.difference(&citados).copied().collect();
    // El Banco Central no estrena llaves: usa todas las de los demás.
    let en_el_banco = f.parada == Parada::Banco;
    if (!faltan.is_empty() || (suyos.is_empty() && !en_el_banco)) && !distrito.solo_apuntado() {
        let mensaje = if suyos.is_empty() {
            "conceptos.toml no tiene ninguno de este distrito".into()
        } else {
            format!("faltan {}", lista(faltan))
        };
        f.falta(ruta, "conceptos", mensaje, problemas);
    }

    if let Some(caja) = &f.caja_del_distrito {
        let cajas = CajaMontada {
            campo: "[caja_del_distrito]".into(),
            reto: caja.reto.as_deref(),
            montaje: &caja.montaje,
        };
        validar_caja_montada(distrito, &cajas, problemas);
    }
    for caja in &f.cajas_de_sala {
        let cajas = CajaMontada {
            campo: format!("[[cajas_de_sala]] {}", caja.montaje),
            reto: caja.reto.as_deref(),
            montaje: &caja.montaje,
        };
        validar_caja_montada(distrito, &cajas, problemas);
    }

    for fase in &f.fases {
        let cajas = CajaMontada {
            campo: format!("[[fases]] {}", fase.montaje),
            reto: Some(&fase.reto),
            montaje: &fase.montaje,
        };
        validar_caja_montada(distrito, &cajas, problemas);
    }

    let usados: BTreeSet<&str> = f
        .caja_del_distrito
        .iter()
        .flat_map(|c| c.reto.iter().chain([&c.montaje]))
        .chain(f.fases.iter().flat_map(|c| [&c.reto, &c.montaje]))
        .chain(
            f.cajas_de_sala
                .iter()
                .flat_map(|c| c.reto.iter().chain([&c.montaje])),
        )
        .map(String::as_str)
        .collect();
    for reto in distrito.retos.iter().filter(|r| r.de_la_caja) {
        if !usados.contains(reto.fuente.id.as_str()) {
            problemas.aviso(&reto.ruta, "id", "ninguna caja de distrito.toml lo usa");
        }
    }
}

/// La caja del distrito o la de una sala: un montaje y, desde `J03`, el reto de escribirla.
struct CajaMontada<'a> {
    campo: String,
    reto: Option<&'a str>,
    montaje: &'a str,
}

fn validar_caja_montada(distrito: &Distrito, caja: &CajaMontada, problemas: &mut Problemas) {
    let ruta = distrito.ruta.as_str();
    let buscar = |id: &str| {
        distrito
            .retos
            .iter()
            .find(|r| r.de_la_caja && r.fuente.id == id)
    };
    let Some(montaje) = buscar(caja.montaje) else {
        problemas.error(
            ruta,
            &caja.campo,
            format!("el montaje {} no está en caja-distrito/", caja.montaje),
        );
        return;
    };
    let Some(tabla) = &montaje.fuente.montaje else {
        problemas.error(
            ruta,
            &caja.campo,
            format!("{} tiene que ser de tipo «montaje»", caja.montaje),
        );
        return;
    };
    comprobar_publicado(distrito, montaje, ruta, &caja.campo, problemas);
    if tabla.de.as_deref() != caja.reto {
        problemas.error(
            &montaje.ruta,
            "[montaje].de",
            format!(
                "dice {} y distrito.toml dice {}: tienen que ser el mismo reto",
                tabla.de.as_deref().unwrap_or("ninguno"),
                caja.reto.unwrap_or("ninguno")
            ),
        );
    }

    // Las fases del Banco Central no llevan capítulo, y se escriben todas.
    let con_escribir = capitulo_de(caja.montaje).is_none_or(|c| c >= PRIMER_J_DE_ESCRIBIR);
    match caja.reto {
        None if con_escribir => distrito.fuente.falta(
            ruta,
            &caja.campo,
            "falta `reto`: desde J03, la caja también se escribe entera en el taller",
            problemas,
        ),
        Some(reto) if !con_escribir => problemas.error(
            ruta,
            &caja.campo,
            format!("sobra `reto = \"{reto}\"`: hasta J02 la caja solo se monta"),
        ),
        _ => {}
    }
    let Some(id) = caja.reto else { return };
    let Some(reto) = buscar(id) else {
        problemas.error(
            ruta,
            &caja.campo,
            format!("el reto {id} no está en caja-distrito/"),
        );
        return;
    };
    comprobar_publicado(distrito, reto, ruta, &caja.campo, problemas);
    let Some(escribir) = &reto.fuente.escribir else {
        problemas.error(
            ruta,
            &caja.campo,
            format!("{id} tiene que ser de tipo «escribir»"),
        );
        return;
    };
    if let Some(solucion) = &escribir.solucion
        && !lleva_dentro(&tabla.programa, solucion, &reto.fuente.archivo)
        && !lleva_lo_escrito(&montaje.fuente, &tabla.programa, &reto.fuente, escribir)
    {
        problemas.error(
            &montaje.ruta,
            "[montaje].programa",
            format!("tiene que llevar dentro la solución de {id}, letra por letra"),
        );
    }
}

/// Si el programa de un montaje lleva dentro la solución del reto de escribir. Cuando la solución está repartida en
/// varios archivos, el montaje la tiene de una pieza: cada `mod tienda;` es allí un `mod tienda { … }` con lo de
/// `src/tienda.rs`. Entonces cambia la sangría, y se comparan las fichas.
fn lleva_dentro(programa: &str, solucion: &str, archivos: &[ArchivoExtra]) -> bool {
    if archivos.is_empty() {
        return programa.contains(solucion.trim());
    }
    let mut entera = solucion.to_string();
    for archivo in archivos {
        let modulo = archivo
            .ruta
            .trim_start_matches("src/")
            .trim_end_matches(".rs");
        entera = entera.replace(
            &format!("mod {modulo};"),
            &format!("mod {modulo} {{\n{}}}\n", archivo.contenido),
        );
    }
    let entera = fichas_significativas(&entera);
    fichas_significativas(programa)
        .windows(entera.len().max(1))
        .any(|trozo| trozo == entera)
}

/// Sin espacios, sin comentarios y sin la coma que `rustfmt` pone al final de una lista cuando la parte en
/// varias líneas: un comentario de más o de menos la hace aparecer o desaparecer.
fn fichas_que_cuentan(codigo: &str) -> Vec<String> {
    let mut fichas = fichas_significativas(codigo);
    let cierra = |f: Option<&String>| f.is_some_and(|f| matches!(f.as_str(), "}" | ")" | "]"));
    let sobran: Vec<bool> = (0..fichas.len())
        .map(|i| fichas[i] == "," && cierra(fichas.get(i + 1)))
        .collect();
    let mut sobran = sobran.into_iter();
    fichas.retain(|_| !sobran.next().unwrap_or(false));
    fichas
}

/// En las fases del Banco Central, el taller escribe un archivo y los demás ya vienen hechos. En el montaje, lo
/// que se escribe está dentro del programa, ficha por ficha, o en un archivo igual. Sin sus comentarios ni sus
/// pruebas, que alargan lo que hay que leer en un paso.
fn lleva_lo_escrito(
    montaje: &RetoFuente,
    programa: &str,
    reto: &RetoFuente,
    escribir: &Escribir,
) -> bool {
    let programa = fichas_que_cuentan(programa);
    let esta = |ruta: &str, codigo: &str| {
        let codigo = fichas_que_cuentan(&sin_pruebas(codigo));
        let igual = |a: &ArchivoExtra| a.ruta == ruta && fichas_que_cuentan(&a.contenido) == codigo;
        let mut trozos = programa.windows(codigo.len().max(1));
        trozos.any(|trozo| trozo == codigo) || montaje.archivo.iter().any(igual)
    };
    let escritos = reto.archivo.iter().filter(|a| a.plantilla.is_some());
    let mut escritos: Vec<(&str, &str)> = escritos
        .map(|a| (a.ruta.as_str(), a.contenido.as_str()))
        .collect();
    if let Some(solucion) = &escribir.solucion
        && escribir.plantilla.as_ref() != Some(solucion)
    {
        escritos.push(("src/main.rs", solucion));
    }
    !escritos.is_empty() && escritos.iter().all(|(ruta, codigo)| esta(ruta, codigo))
}

fn validar_etapa(etapa: &str, repo: &Path, ruta: &str, campo: &str, problemas: &mut Problemas) {
    if !repo.join("examples").join(format!("{etapa}.rs")).is_file() {
        problemas.error(ruta, campo, format!("no existe examples/{etapa}.rs"));
    }
}

fn validar_orden_de_los_distritos(contenido: &Contenido, problemas: &mut Problemas) {
    let tras = |id: &str| -> Vec<String> {
        contenido
            .distritos
            .iter()
            .find(|d| d.carpeta == id)
            .and_then(|d| d.fuente.desbloqueo.as_ref())
            .map(|d| d.tras.clone())
            .unwrap_or_default()
    };
    for distrito in &contenido.distritos {
        for id in tras(&distrito.carpeta) {
            if contenido.distritos.iter().all(|d| d.carpeta != id) {
                problemas.error(
                    &distrito.ruta,
                    "desbloqueo",
                    format!("va detrás de «{id}», que no existe"),
                );
            }
        }
    }
    let todos = contenido.distritos.iter().map(|d| d.carpeta.as_str());
    if let Some(ciclo) = buscar_ciclo(todos, tras)
        && let Some(primero) = contenido
            .distritos
            .iter()
            .find(|d| ciclo.contains(&d.carpeta))
    {
        problemas.error(
            &primero.ruta,
            "desbloqueo",
            format!("se esperan en círculo: {}", ciclo.join(" → ")),
        );
    }
}

/// Cada ranura con sus variantes, y cada reto en una sola ranura de todo el juego (6.6.4). Los pasos
/// de un montaje también son ruedas.
fn validar_ranuras(contenido: &Contenido, problemas: &mut Problemas) {
    let mut usados: BTreeMap<&str, String> = BTreeMap::new();
    for distrito in &contenido.distritos {
        let f = &distrito.fuente;
        let ruta = distrito.ruta.as_str();
        for caja in &f.cajas {
            for (n, ranura) in caja.ranuras.iter().enumerate() {
                let campo = format!("[[cajas]] {}, ranura {}", caja.id, n + 1);
                if ranura.nivel == Nivel::J {
                    problemas.error(ruta, &campo, "`nivel` es N1, N2 o N3");
                }
                if contenido.catalogos.concepto(&ranura.concepto).is_none() {
                    problemas.error(ruta, &campo, falta_concepto(&ranura.concepto));
                }
                match ranura.variantes.len() {
                    0 => problemas.error(ruta, &campo, "no tiene ninguna variante"),
                    1 => f.falta(
                        ruta,
                        &campo,
                        "tiene una sola variante: tras un fallo no hay otra con la que volver",
                        problemas,
                    ),
                    _ => {}
                }
                let mut tipos = BTreeSet::new();
                for id in &ranura.variantes {
                    let Some(reto) = distrito.retos.iter().find(|r| &r.fuente.id == id) else {
                        problemas.error(
                            ruta,
                            &campo,
                            format!("el reto {id} no está en {}", distrito.carpeta),
                        );
                        continue;
                    };
                    tipos.insert(reto.fuente.tipo);
                    validar_variante(
                        distrito,
                        reto,
                        &ranura.concepto,
                        ranura.nivel,
                        &campo,
                        problemas,
                    );
                    apuntar(
                        &mut usados,
                        id,
                        format!("{}/{}", f.id, caja.id),
                        ruta,
                        &campo,
                        problemas,
                    );
                }
                if ranura.variantes.len() > 1 && tipos.len() == 1 {
                    problemas.aviso(
                        ruta,
                        &campo,
                        "todas sus variantes son del mismo tipo: es mejor que cambie",
                    );
                }
            }
            if caja.ranuras.is_empty() && caja.aspecto != Aspecto::Taquilla {
                problemas.error(
                    ruta,
                    format!("[[cajas]] {}", caja.id),
                    "no tiene ninguna ranura: apúntala cuando tenga la primera",
                );
            }
        }
        for montaje in distrito.retos.iter().filter(|r| r.fuente.montaje.is_some()) {
            validar_pasos(distrito, montaje, &mut usados, problemas);
        }
    }
}

fn apuntar<'a>(
    usados: &mut BTreeMap<&'a str, String>,
    id: &'a str,
    donde: String,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    if let Some(anterior) = usados.get(id) {
        problemas.error(
            ruta,
            campo,
            format!("el reto {id} ya sale en {anterior}: cada reto va en una sola ranura"),
        );
    } else {
        usados.insert(id, donde);
    }
}

fn validar_variante(
    distrito: &Distrito,
    reto: &RetoLeido,
    concepto: &str,
    nivel: Nivel,
    campo: &str,
    problemas: &mut Problemas,
) {
    let f = &reto.fuente;
    let ruta = distrito.ruta.as_str();
    let principal = f.conceptos.first().map_or("ninguno", String::as_str);
    if principal != concepto {
        problemas.error(
            ruta,
            campo,
            format!(
                "es de {concepto} y el concepto principal de {} es {principal}",
                f.id
            ),
        );
    }
    if f.nivel != nivel {
        problemas.error(
            ruta,
            campo,
            format!("es {nivel:?} y {} es {:?}", f.id, f.nivel),
        );
    }
    comprobar_publicado(distrito, reto, ruta, campo, problemas);
    if f.plataformas
        .as_ref()
        .is_some_and(|p| !p.contains(&Plataforma::Web))
    {
        problemas.error(
            ruta,
            campo,
            format!(
                "{} no se juega en la web, y las cajas se abren en las dos",
                f.id
            ),
        );
    }
}

/// Una caja no puede usar un reto retirado. Y si el distrito está publicado, tampoco uno a medias: la
/// versión publicada solo trae los retos `publicado`.
pub(super) fn comprobar_publicado(
    distrito: &Distrito,
    reto: &RetoLeido,
    ruta: &str,
    campo: &str,
    problemas: &mut Problemas,
) {
    let f = &reto.fuente;
    if f.estado == Estado::Retirado {
        problemas.error(ruta, campo, format!("{} está retirado", f.id));
    } else if distrito.fuente.publicado && f.estado != Estado::Publicado {
        problemas.error(
            ruta,
            campo,
            format!("{} no está publicado, y el distrito sí", f.id),
        );
    }
}

/// Los pasos de un montaje: retos normales del mismo distrito cuyo programa, con la respuesta buena
/// puesta (o ya arreglado), es el que se monta.
fn validar_pasos<'a>(
    distrito: &'a Distrito,
    montaje: &'a RetoLeido,
    usados: &mut BTreeMap<&'a str, String>,
    problemas: &mut Problemas,
) {
    let Some(tabla) = &montaje.fuente.montaje else {
        return;
    };
    let ruta = montaje.ruta.as_str();
    let campo = "[montaje].pasos";
    for id in &tabla.pasos {
        let paso = distrito
            .retos
            .iter()
            .find(|r| !r.de_la_caja && &r.fuente.id == id);
        let Some(paso) = paso else {
            problemas.error(
                ruta,
                campo,
                format!("el reto {id} no está en los retos de {}", distrito.carpeta),
            );
            continue;
        };
        let f = &paso.fuente;
        if !matches!(
            f.tipo,
            TipoReto::Ordenar
                | TipoReto::Hueco
                | TipoReto::PredecirSalida
                | TipoReto::CompletarMatch
                | TipoReto::Arreglar
                | TipoReto::Traza
        ) {
            problemas.error(
                ruta,
                campo,
                format!(
                    "{id} es de tipo «{}»; un paso es de ordenar, hueco, predecir_salida, completar_match, arreglar o traza",
                    f.tipo.nombre()
                ),
            );
        }
        // Si el código está mal, ya se ha dicho en el propio reto.
        if let Ok(Some(codigo)) = codigo_resuelto(f)
            && codigo != tabla.programa
        {
            problemas.error(
                ruta,
                campo,
                format!("{id}, resuelto, no tiene el mismo programa que el montaje"),
            );
        }
        let archivos = |f: &RetoFuente| -> Vec<(String, String)> {
            let todos = f.archivo.iter();
            todos
                .map(|a| (a.ruta.clone(), a.contenido.clone()))
                .collect()
        };
        let del_montaje = archivos(&montaje.fuente);
        if !del_montaje.is_empty() && archivos(f) != del_montaje {
            let mensaje = format!("{id} no lleva los mismos `[[archivo]]` que el montaje");
            problemas.error(ruta, campo, mensaje);
        }
        let principal = f.conceptos.first().map_or("", String::as_str);
        validar_variante(distrito, paso, principal, f.nivel, campo, problemas);
        apuntar(
            usados,
            id,
            montaje.fuente.id.clone(),
            ruta,
            campo,
            problemas,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Los retos
// ---------------------------------------------------------------------------------------------

fn falta_concepto(id: &str) -> String {
    format!("el concepto {id} no está en conceptos.toml")
}

fn validar_reto(
    contenido: &Contenido,
    distrito: &Distrito,
    reto: &RetoLeido,
    repo: &Path,
    problemas: &mut Problemas,
) {
    let f = &reto.fuente;
    let ruta = reto.ruta.as_str();
    let catalogos = &contenido.catalogos;
    for id in &f.conceptos {
        if catalogos.concepto(id).is_none() {
            problemas.error(ruta, "conceptos", falta_concepto(id));
        }
    }
    if catalogos.seccion(&f.libro).is_none() {
        problemas.error(ruta, "libro", falta_seccion(&f.libro));
    }
    for (campo, id) in malentendidos_citados(f) {
        if catalogos.malentendido(&id).is_none() {
            problemas.error(
                ruta,
                campo,
                format!("el malentendido «{id}» no está en malentendidos.toml"),
            );
        }
    }
    if let Some(encargo) = &f.encargo {
        validar_etapa(&encargo.etapa, repo, ruta, "[encargo].etapa", problemas);
    }
    validar_guion_del_reto(contenido, distrito, reto, problemas);
    if let Some(ficha) = &f.leer_ficha {
        validar_ficha_leida(contenido, reto, ficha, problemas);
    }
}

/// Todos los malentendidos que cita un reto, con el campo en el que están. Se buscan en su forma de
/// JSON: así no hay que nombrar uno a uno los once sitios donde puede haberlos.
pub fn malentendidos_citados(f: &RetoFuente) -> Vec<(String, String)> {
    fn buscar(valor: &Value, campo: &str, lista: &mut Vec<(String, String)>) {
        match valor {
            Value::Object(tabla) => {
                for (clave, valor) in tabla {
                    match valor.as_str() {
                        Some(id) if clave == "malentendido" => {
                            lista.push((campo.to_string(), id.to_string()));
                        }
                        _ if campo.is_empty() => buscar(valor, clave, lista),
                        _ => buscar(valor, &format!("{campo}.{clave}"), lista),
                    }
                }
            }
            Value::Array(elementos) => {
                for (n, valor) in elementos.iter().enumerate() {
                    buscar(valor, &format!("{campo} {}", n + 1), lista);
                }
            }
            _ => {}
        }
    }
    let mut lista = Vec::new();
    buscar(&serde_json::to_value(f).unwrap_or_default(), "", &mut lista);
    lista
}

/// Los rayos X enseñan la lámina hasta `paso` a quien aún no ha contestado (6.9.7): ni la respuesta, ni que el
/// Escribano vaya a decir que no, ni lo que viene más abajo.
fn por_que_no_se_puede_ensenar(f: &RetoFuente, guion: &memoria::Guion, paso: usize) -> Vec<String> {
    if !(1..=guion.pasos.len()).contains(&paso) {
        return vec![format!("no hay paso {paso}: tiene {}", guion.pasos.len())];
    }
    if matches!(
        f.tipo,
        TipoReto::Hueco | TipoReto::CompletarMatch | TipoReto::Ordenar | TipoReto::Escribir
    ) {
        return vec![
            "la lámina lleva el programa ya resuelto: en este tipo de reto no se enseña antes"
                .into(),
        ];
    }
    let mut motivos = Vec::new();
    if let Ok(resuelto) = memoria::resolver(guion)
        && let Some(del_error) = resuelto.pasos.iter().find(|p| p.error.is_some())
        && paso >= del_error.numero
    {
        motivos.push(format!(
            "el paso {paso} enseña el error: tiene que parar en el {} como mucho",
            del_error.numero.saturating_sub(1)
        ));
    }
    // Las funciones van encima de `main`: la llamada que ya ha pasado puede estar más abajo.
    let mut la_ultima = 0;
    for (n, visto) in guion.pasos.iter().take(paso).enumerate() {
        la_ultima = visto.linea.max(la_ultima);
        if let Some(que) = lo_que_adelanta(&visto.narracion, la_ultima) {
            motivos.push(format!("la narración del paso {} {que}", n + 1));
        }
    }
    motivos
}

/// ¿Cuenta esta narración algo que aún no ha pasado? `linea` es la más baja por la que se ha ido.
fn lo_que_adelanta(narracion: &str, linea: u16) -> Option<String> {
    if narracion.contains("Escribano") || narracion.contains("compila") {
        return Some("dice si el programa compila".into());
    }
    if ["Artículo E", "artículo E"]
        .iter()
        .any(|a| narracion.contains(a))
    {
        return Some("nombra el error".into());
    }
    // «en la línea 3», «en la 9», «las líneas 4 y 5»: interesa el número que va detrás.
    let mut palabras = narracion.split_whitespace().peekable();
    while let Some(palabra) = palabras.next() {
        if !matches!(palabra, "línea" | "líneas" | "la") {
            continue;
        }
        let numero = palabras
            .peek()
            .map(|p| p.trim_matches(|c: char| !c.is_ascii_digit()));
        if let Some(Ok(n)) = numero
            .filter(|n| !n.starts_with('0'))
            .map(str::parse::<u16>)
            && n > linea
        {
            return Some(format!(
                "habla de la línea {n}, y todavía va por la {linea}"
            ));
        }
    }
    None
}

fn validar_guion_del_reto(
    contenido: &Contenido,
    distrito: &Distrito,
    reto: &RetoLeido,
    problemas: &mut Problemas,
) {
    let f = &reto.fuente;
    let ruta = reto.ruta.as_str();
    let Some(id) = &f.guion else {
        if f.traza.is_some() {
            problemas.error(
                ruta,
                "guion",
                "falta: la respuesta de una traza se calcula a partir de su guion",
            );
        } else if f.codigo.is_some()
            && f.conceptos
                .first()
                .is_some_and(|llave| necesita_guion_propio(distrito.fuente.parada, llave, f.nivel))
        {
            let mensaje = "falta: los retos N2 y N3 de propiedad, de préstamos y de cintas llevan su propia lámina";
            if f.estado == Estado::Borrador {
                problemas.aviso(ruta, "guion", mensaje);
            } else {
                problemas.error(ruta, "guion", mensaje);
            }
        }
        return;
    };
    let Some(guion) = contenido.guion(id) else {
        problemas.error(ruta, "guion", format!("el guion {id} no existe"));
        return;
    };
    if let Ok(Some(codigo)) = codigo_canonico(f)
        && codigo != guion.codigo
    {
        problemas.error(
            ruta,
            "guion",
            format!("el código de {id} tiene que ser igual que el del reto, letra por letra"),
        );
    }
    if let Some(paso) = f.pistas.iter().find_map(|p| p.paso_guion) {
        for motivo in por_que_no_se_puede_ensenar(f, guion, paso as usize) {
            problemas.error(ruta, "[[pistas]].paso_guion", format!("con {id}, {motivo}"));
        }
    }
    if let Some(traza) = &f.traza
        && let Err(motivo) = tabla_de_la_traza(guion, traza)
    {
        problemas.error(ruta, "[traza]", format!("con {id}, {motivo}"));
    }
    if let Some(evento) = f.senalar.as_ref().and_then(|s| s.de_guion.as_ref())
        && lineas_del_evento(guion, evento).is_empty()
    {
        problemas.error(
            ruta,
            "[senalar].de_guion",
            format!(
                "en {id} no hay ningún «{}» de `{}`",
                evento.evento, evento.variable
            ),
        );
    }
}

fn validar_ficha_leida(
    contenido: &Contenido,
    reto: &RetoLeido,
    ficha: &LeerFicha,
    problemas: &mut Problemas,
) {
    let mensaje = match contenido.buscar(&ficha.de) {
        None => format!("el reto {} no existe", ficha.de),
        Some(otro) if otro.fuente.id == reto.fuente.id => {
            "un reto no puede leer su propia ficha".into()
        }
        Some(otro)
            if otro
                .fuente
                .verificacion
                .as_ref()
                .is_none_or(|v| v.resultado != Resultado::NoCompila) =>
        {
            format!(
                "{} tiene que ser un reto que no compila: su ficha es la que se lee",
                ficha.de
            )
        }
        Some(_) => return,
    };
    problemas.error(&reto.ruta, "[leer_ficha].de", mensaje);
}

#[cfg(test)]
mod pruebas {
    use nucleo::Parada;

    use super::{
        ArchivoExtra, Nivel, RetoFuente, lleva_dentro, lo_que_adelanta, necesita_guion_propio,
    };

    #[test]
    fn el_montaje_lleva_de_una_pieza_lo_que_la_solucion_reparte_en_archivos() {
        let solucion = "mod caja;\nmod reloj;\n";
        let archivo = |ruta: &str, contenido: &str| ArchivoExtra {
            de: None,
            ruta: ruta.into(),
            contenido: contenido.into(),
            plantilla: None,
            biblioteca: None,
        };
        let archivos = [
            archivo("src/caja.rs", "pub fn abrir() -> u32 {\n    3\n}\n"),
            archivo("src/reloj.rs", "pub const HORA: u32 = 9;\n"),
        ];
        let montado = "mod caja {\n    pub fn abrir() -> u32 {\n        3 // monedas\n    }\n}\n\nmod reloj {\n    pub const HORA: u32 = 9;\n}\n\nfn main() {}\n";
        assert!(lleva_dentro(montado, solucion, &archivos));
        assert!(!lleva_dentro(
            &montado.replace("= 9", "= 8"),
            solucion,
            &archivos
        ));
        assert!(!lleva_dentro(solucion, solucion, &archivos));

        // De un solo archivo, letra por letra.
        assert!(lleva_dentro("fn a() {}\nfn main() {}", "fn a() {}\n", &[]));
        assert!(!lleva_dentro("fn  a() {}", "fn a() {}\n", &[]));
    }

    #[test]
    fn el_montaje_de_una_fase_lleva_lo_que_se_escribe_en_ella() {
        let toml = |texto: &str| -> RetoFuente { toml::from_str(texto).unwrap() };
        let cabecera = "titulo = 'Una'\nnivel = 'J'\nconceptos = ['C09.1']\nestado = 'borrador'\nlibro = '12.1'\nenunciado = '¿?'\nexplicacion = 'Sí'\npistas = []\n";
        let fase = toml(&format!(
            "id = 'PF1'\ntipo = 'escribir'\n{cabecera}
            [[archivo]]\nruta = 'src/pista.rs'\nplantilla = 'x'
            contenido = \"/// Una.\\npub struct Pista;\\n#[cfg(test)]\\nmod tests {{}}\\n\"
            [escribir]\nforma = 'funciones'\nplantilla = 'mod pista;'\nsolucion = 'mod pista;'\n"
        ));
        let montaje = |mas: &str| toml(&format!("id = 'PF1m'\ntipo = 'montaje'\n{cabecera}{mas}"));
        let escribir = fase.escribir.as_ref().unwrap();
        let lleva = |mas: &str, programa: &str| {
            super::lleva_lo_escrito(&montaje(mas), programa, &fase, escribir)
        };
        assert!(lleva("", "pub struct Pista;\nfn main() {}\n"));
        assert!(!lleva("", "struct Pista;\nfn main() {}\n"));
        // La coma que `rustfmt` pone o quita al final de una lista no cuenta.
        assert_eq!(
            super::fichas_que_cuentan("Largo { a: u8,\n b: u8, }, X"),
            super::fichas_que_cuentan("Largo { a: u8, b: u8 }, X")
        );
        let aparte = "[[archivo]]\nruta = 'src/pista.rs'\ncontenido = 'pub struct Pista;'\n";
        assert!(lleva(aparte, "mod pista;\nfn main() {}\n"));
        assert!(!lleva(&aparte.replace("Pista", "Otra"), "mod pista;\n"));
    }

    #[test]
    fn en_la_torre_solo_los_retos_de_cintas_piden_su_lamina() {
        let (archivo, torre) = (Parada::Numero(6), Parada::Numero(13));
        assert!(necesita_guion_propio(archivo, "C06.5", Nivel::N2));
        assert!(!necesita_guion_propio(archivo, "C06.5", Nivel::N1));
        assert!(necesita_guion_propio(torre, "C14.2", Nivel::N2));
        assert!(necesita_guion_propio(torre, "C14.3", Nivel::N3));
        for (llave, nivel) in [
            ("C14.1", Nivel::N1),
            ("C14.3", Nivel::N2),
            ("C14.4", Nivel::N3),
        ] {
            assert!(!necesita_guion_propio(torre, llave, nivel), "{llave}");
        }
        assert!(!necesita_guion_propio(
            Parada::Numero(12),
            "C13.3",
            Nivel::N3
        ));
    }

    #[test]
    fn una_narracion_de_antes_de_contestar_no_cuenta_lo_que_viene() {
        for bien in [
            "Empieza `main`.",
            "Se entregó en la línea 3, y en la 4 se lee.",
            "`carga` tiene la llave de la taquilla 08, y `miel`, la de la 09.",
        ] {
            assert_eq!(lo_que_adelanta(bien, 4), None, "{bien}");
        }
        for mal in [
            "El Escribano revisa `main` línea a línea.",
            "Hará falta en la línea 9.",
            "Entre la 3 y la 7, `ojo` mira.",
            "Artículo E0382.",
        ] {
            assert!(lo_que_adelanta(mal, 4).is_some(), "{mal}");
        }
    }
}
