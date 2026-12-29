//! La verificación de los retos que juzga el taller (plan 6.8.4): los de escribir código (T13) y los
//! encargos sobre las etapas (T14). Se hace con el mismo código que los juzga en el escritorio.
//!
//! De un reto de escribir se comprueba que:
//!
//! - la **plantilla** compila, que no está resuelto ya y que los avisos con los que se empieza están traducidos;
//! - la **solución** del Jefe pasa todas las pruebas; si es un programa, hace lo mismo en la terminal, y si es la
//!   cerradura entera, saca pan de oro en toda la rúbrica: nadie va a pulir más que el modelo;
//! - cada **impostor** cae en alguna prueba oculta. Si no cae, las pruebas dan por bueno código malo.
//!
//! Y de un encargo, que la etapa tal como viene no lo cumple y que los errores que pide existen.

use std::process::Command;

use nucleo::contenido::ClaseParte;
use serde::Serialize;
use taller::correr::UltimoPrograma;
use taller::escribano::{Articulos, Escribano};
use taller::etapas::{self, EncargoTaller};
use taller::informe::Diagnostico;
use taller::proyecto;
use taller::retos::{self, Chapuza, Forma, InformeReto, Mesa, QuePrueba, RetoTaller};
use taller::{Archivo, ResultadoPrueba};

use super::Problemas;
use super::ejecucion::{self, Encargo, Entorno, Programa};
use super::fuente::Estado;
use super::leer::{Contenido, RetoLeido};
use super::taller::{encargo_del_taller, reto_del_taller};
use super::verificar::{determinismo, en_paralelo};

/// Cuántos se han verificado.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DelTaller {
    pub retos: usize,
    pub impostores: usize,
    pub encargos: usize,
}

/// Una comprobación, que compila por su cuenta.
#[derive(Serialize)]
enum Prueba<'a> {
    /// Con las traducciones: si cambian, hay que volver a mirarla.
    Plantilla(&'a RetoTaller, &'a Articulos),
    Solucion(&'a RetoTaller),
    /// Solo con forma = "programa": la solución, también en nativo.
    Terminal(&'a RetoTaller),
    Impostor(&'a RetoTaller, &'a Chapuza),
    Encargo(&'a EncargoTaller),
}

/// Un fallo: el campo y qué hay que arreglar.
type Fallo = (String, String);

pub fn verificar(
    contenido: &Contenido,
    entorno: &Entorno,
    hilos: usize,
    problemas: &mut Problemas,
) -> DelTaller {
    let vivos = || {
        contenido
            .retos()
            .filter(|r| r.fuente.estado != Estado::Retirado)
    };
    let de_escribir: Vec<(&RetoLeido, RetoTaller)> = vivos()
        .filter_map(|r| Some((r, reto_del_taller(&r.fuente)?)))
        .collect();
    let encargos: Vec<(&RetoLeido, EncargoTaller)> = vivos()
        .filter_map(|r| Some((r, encargo_del_taller(&r.fuente)?)))
        .collect();

    let articulos = contenido.catalogos.errores.fuente.articulos();
    let mut pruebas: Vec<(&RetoLeido, Prueba)> = Vec::new();
    for (leido, reto) in &de_escribir {
        pruebas.push((leido, Prueba::Plantilla(reto, &articulos)));
        pruebas.push((leido, Prueba::Solucion(reto)));
        if reto.forma == Forma::Programa {
            pruebas.push((leido, Prueba::Terminal(reto)));
        }
        // Con las otras formas, los descubren las pruebas de la solución.
        if matches!(reto.forma, Forma::Funciones | Forma::Programa) {
            pruebas.extend(
                reto.chapuzas
                    .iter()
                    .map(|c| (*leido, Prueba::Impostor(reto, c))),
            );
        }
    }
    pruebas.extend(encargos.iter().map(|(r, e)| (*r, Prueba::Encargo(e))));

    let fallos = en_paralelo(&pruebas, hilos, |(_, prueba)| {
        // Solo se recuerda lo que está bien: lo demás hay que arreglarlo y volver a probarlo.
        let vale = |fallos: &Vec<Fallo>| fallos.is_empty();
        let hacer = || comprobar(entorno, &contenido.escribano, prueba);
        entorno.cache.recordar(prueba, vale, hacer)
    });
    for ((leido, _), suyos) in pruebas.iter().zip(fallos) {
        for (campo, mensaje) in suyos {
            problemas.error(&leido.ruta, campo, mensaje);
        }
    }
    DelTaller {
        retos: de_escribir.len(),
        impostores: de_escribir.iter().map(|(_, r)| r.chapuzas.len()).sum(),
        encargos: encargos.len(),
    }
}

fn comprobar(entorno: &Entorno, escribano: &Escribano, prueba: &Prueba) -> Vec<Fallo> {
    let mesa = Mesa::callada(&entorno.rustc);
    match prueba {
        Prueba::Plantilla(reto, _) => plantilla(&mesa, escribano, reto),
        Prueba::Solucion(reto) => solucion(&mesa, reto),
        Prueba::Terminal(reto) => en_la_terminal(entorno, reto),
        Prueba::Impostor(reto, impostor) => cazado(&mesa, reto, impostor),
        Prueba::Encargo(encargo) => sin_hacer(entorno, &mesa, encargo),
    }
}

fn fallo(campo: impl Into<String>, mensaje: impl Into<String>) -> Vec<Fallo> {
    vec![(campo.into(), mensaje.into())]
}

/// Por qué no se ha podido ni juzgar.
fn sin_juzgar(informe: &InformeReto) -> Option<String> {
    let motivo = informe.error.as_ref().or(informe.rechazo.as_ref());
    motivo.cloned()
}

fn primer_error(informe: &InformeReto) -> String {
    let error = informe.diagnosticos.iter().find(|d| d.nivel == "error");
    match (error, &informe.nota) {
        (Some(d), _) => d.texto.clone(),
        (None, Some(nota)) => nota.clone(),
        (None, None) => "rustc no dice por qué".into(),
    }
}

fn plantilla(mesa: &Mesa, escribano: &Escribano, reto: &RetoTaller) -> Vec<Fallo> {
    let campo = "[escribir].plantilla";
    let mut informe = retos::probar(mesa, reto, &reto.plantilla(), 1);
    if let Some(motivo) = sin_juzgar(&informe) {
        return fallo(campo, motivo);
    }
    if !informe.compila {
        let mensaje = format!(
            "tiene que compilar, aunque no pase las pruebas (usa `todo!()`): {}",
            primer_error(&informe)
        );
        return fallo(campo, mensaje);
    }
    match informe.superado {
        true => fallo(
            campo,
            "ya pasa todas las pruebas: no queda nada que escribir",
        ),
        false => sin_traducir(escribano, &mut informe.diagnosticos)
            .map(|que| (campo.into(), que))
            .collect(),
    }
}

/// Los avisos que saldrían en inglés. Los de la plantilla los ve todo el mundo nada más empezar.
fn sin_traducir<'a>(
    escribano: &Escribano,
    avisos: &'a mut [Diagnostico],
) -> impl Iterator<Item = String> + 'a {
    escribano.anotar(avisos);
    let en_espanol = |d: &Diagnostico| {
        let mut mensajes = d.partes.iter().filter(|p| p.clase == ClaseParte::Mensaje);
        d.ficha.is_some() && mensajes.all(|p| p.traduccion.is_some())
    };
    avisos
        .iter()
        .filter(move |d| d.linea.is_some() && !en_espanol(d))
        .map(|d| {
            let codigo = d.codigo.as_deref().unwrap_or("sin nombre");
            format!(
                "al empezar sale un aviso en inglés, «{}»: ponle ficha a `{codigo}` en errores-rustc.toml",
                d.mensaje
            )
        })
}

fn solucion(mesa: &Mesa, reto: &RetoTaller) -> Vec<Fallo> {
    let campo = "[escribir].solucion";
    let informe = retos::probar(mesa, reto, &reto.solucion(), 1);
    if let Some(motivo) = sin_juzgar(&informe) {
        return fallo(campo, motivo);
    }
    if !informe.compila {
        return fallo(campo, format!("no compila: {}", primer_error(&informe)));
    }
    let mut fallos = Vec::new();
    for p in informe.pruebas.iter().filter(|p| !p.resultado.pasa()) {
        let detalle = match &p.resultado {
            ResultadoPrueba::Falla { obtenido, esperado } => {
                format!("la solución da `{obtenido}` y se esperaba `{esperado}`")
            }
            _ => p.explicacion.clone(),
        };
        fallos.push((format!("[[escribir.pruebas]] «{}»", p.nombre), detalle));
    }
    for c in informe.chapuzas.iter().filter(|c| !c.descubierta) {
        let mensaje = "ninguna prueba de la solución lo descubre: añade una que falle con él";
        fallos.push((
            format!("[[escribir.impostores]] «{}»", c.nombre),
            mensaje.into(),
        ));
    }
    if fallos.is_empty() && !informe.superado {
        let nota = informe.nota.unwrap_or_default();
        fallos.push((campo.into(), format!("no supera el reto. {nota}")));
    }
    if fallos.is_empty() && reto.forma == Forma::Cerradura {
        fallos.extend(sin_pulir(mesa, reto).map(|que| (campo.into(), que)));
    }
    fallos
}

/// Lo que le falta a la solución para el pan de oro, y dónde.
fn sin_pulir(mesa: &Mesa, reto: &RetoTaller) -> impl Iterator<Item = String> {
    let informe = proyecto::medir(mesa, reto, &reto.solucion());
    let falta = match &informe.medidas {
        Some(medidas) => medidas.por_pulir(),
        None => vec!["No se ha podido medir.".into()],
    };
    let donde = informe.detalles.join(". ");
    falta
        .into_iter()
        .map(move |que| format!("no saca pan de oro en la rúbrica: {que} {donde}"))
}

/// La solución, con lo que ve en cada prueba: también sus archivos y sus variables de entorno.
fn en_la_terminal(entorno: &Entorno, reto: &RetoTaller) -> Vec<Fallo> {
    for prueba in &reto.pruebas {
        let QuePrueba::Programa(como) = &prueba.que else {
            continue;
        };
        let programa = Programa::de_archivos(&reto.solucion(), reto.biblioteca.as_deref())
            .que_ve(&como.capacidades);
        let encargo = Encargo {
            ejecutar: true,
            nativo: true,
        };
        let hecho = ejecucion::compilar_y_ejecutar(
            entorno,
            &programa,
            &como.entrada,
            &como.argumentos,
            encargo,
        );
        // Que compile y qué escribe ya lo dice `solucion`.
        if let Some(mensaje) = hecho.fallo.clone().or_else(|| determinismo(&hecho)) {
            // Con una basta: las demás dirían lo mismo del mismo programa.
            return fallo(format!("[[escribir.pruebas]] «{}»", prueba.nombre), mensaje);
        }
    }
    Vec::new()
}

fn cazado(mesa: &Mesa, reto: &RetoTaller, impostor: &Chapuza) -> Vec<Fallo> {
    let campo = format!("[[escribir.impostores]] «{}»", impostor.nombre);
    let cazan = match retos::pruebas_que_la_cazan(mesa, reto, impostor) {
        Ok(cazan) => cazan,
        Err(motivo) => return fallo(campo, format!("no se puede probar: {motivo}")),
    };
    let oculta = reto
        .pruebas
        .iter()
        .any(|p| !p.visible && cazan.contains(&p.nombre));
    if oculta {
        return Vec::new();
    }
    let mensaje = match cazan.is_empty() {
        true => "pasa todas las pruebas: añade una oculta que lo cace".to_string(),
        false => format!(
            "solo lo caza una prueba que se ve (`{}`): añade una oculta",
            cazan[0]
        ),
    };
    fallo(campo, mensaje)
}

fn sin_hacer(entorno: &Entorno, mesa: &Mesa, encargo: &EncargoTaller) -> Vec<Fallo> {
    let mut fallos = Vec::new();
    for codigo in &encargo.errores_minimos {
        let existe = Command::new(&entorno.rustc.ruta)
            .args(["--explain", codigo])
            .output()
            .is_ok_and(|s| s.status.success());
        if !existe {
            let mensaje = format!("rustc no conoce ningún error {codigo}");
            fallos.push(("[encargo].errores_minimos".into(), mensaje));
        }
    }
    let Some(original) = etapas::copia(&encargo.etapa) else {
        let mensaje = format!("no hay ninguna etapa «{}»", encargo.etapa);
        fallos.push(("[encargo].etapa".into(), mensaje));
        return fallos;
    };
    if encargo.validacion == etapas::Validacion::Manual {
        return fallos;
    }
    let ultimo = UltimoPrograma::default();
    let informe = etapas::comprobar_encargo(mesa, encargo, &original, "", &ultimo);
    if let Some(motivo) = informe.informe.error.or(informe.informe.rechazo) {
        fallos.push(("[encargo]".into(), motivo));
    } else if informe.superado {
        let mensaje = "ya está hecho en la etapa original: no pide nada nuevo";
        fallos.push(("[encargo]".into(), mensaje.into()));
    }
    fallos
}

impl Programa {
    /// Los archivos de un reto de escribir.
    fn de_archivos(archivos: &[Archivo], biblioteca: Option<&str>) -> Programa {
        let parejas = archivos
            .iter()
            .map(|a| (a.ruta.clone(), a.codigo.clone()))
            .collect();
        Programa::con(parejas, biblioteca)
    }
}
