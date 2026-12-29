//! Lo de las láminas: los guiones (`guiones/`) y los minijuegos (`minijuegos/`) de cada distrito.
//!
//! Los dos formatos son del *crate* `memoria`, que es quien los lee y quien los entiende: aquí no se
//! repite nada. Por eso tampoco tienen esquema ni llevan la directiva `#:schema`.
//!
//! - **Deprisa** ([`validar`]): bien escritos, en su distrito, y con el resultado que saca el
//!   comprobador de préstamos de `memoria`. Los minijuegos, además, con solución.
//! - **Con `rustc`** ([`verificar`]): lo que dibuja cada lámina es lo que pasa de verdad. Se compilan y
//!   se ejecutan el programa de cada guion, su sonda y sus ensayos; y de cada minijuego, una jugada de
//!   cada clase.

use std::collections::BTreeMap;

use memoria::guion::ResultadoDeclarado;
use memoria::{Ejecucion, EnsayoReal, ErrorCompilador, Fin, Guion, Minijuego, Realidad, Veredicto};
use taller::FinPrograma;

use super::Problemas;
use super::codigo::COLUMNAS_AVISO;
use super::ejecucion::{
    Corrida, Encargo, Entorno, Hecho, Programa, compilar_y_ejecutar, ejecutar_optimizado, formatear,
};
use super::ensayos;
use super::fuente::PATRON_ARCHIVO;
use super::leer::{Contenido, LaminaLeida};
use super::referencias::capitulo_de;
use super::salida::misma_salida;
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;
use super::verificar::en_paralelo;

/// Lo que se comprueba deprisa, sin `rustc`.
pub fn validar(contenido: &Contenido, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    let mut vistos: BTreeMap<&str, &str> = BTreeMap::new();
    for distrito in &contenido.distritos {
        for leido in &distrito.guiones {
            let id = leido.lamina.id.as_str();
            nombre_y_repetidos(leido, id, &mut vistos, problemas);
            if let Some(capitulo) = capitulo_de(id)
                && !distrito.fuente.capitulos_temario.contains(&capitulo)
            {
                problemas.error(
                    &leido.ruta,
                    "id",
                    format!(
                        "es del capítulo {capitulo}, que no se da en {}",
                        distrito.carpeta
                    ),
                );
            }
            validar_guion(leido, problemas);
            for (campo, texto) in textos_del_guion(&leido.lamina) {
                revisar(leido, &campo, texto, terminos, problemas);
            }
        }
        for leido in &distrito.minijuegos {
            let m = &leido.lamina;
            nombre_y_repetidos(leido, &m.id, &mut vistos, problemas);
            for problema in memoria::validar_minijuego(m) {
                problemas.error(&leido.ruta, "", problema);
            }
            textos::corto(&m.titulo, 48, &leido.ruta, "titulo", problemas);
            textos::en_linea(&m.enunciado, 280, &leido.ruta, "enunciado", problemas);
            textos::en_linea(&m.explicacion, 280, &leido.ruta, "explicacion", problemas);
            for (campo, texto) in [
                ("titulo", &m.titulo),
                ("enunciado", &m.enunciado),
                ("explicacion", &m.explicacion),
            ] {
                revisar(leido, campo, texto, terminos, problemas);
            }
        }
    }
}

fn nombre_y_repetidos<'a, T>(
    leido: &'a LaminaLeida<T>,
    id: &'a str,
    vistos: &mut BTreeMap<&'a str, &'a str>,
    problemas: &mut Problemas,
) {
    let ruta = leido.ruta.as_str();
    if let Some(anterior) = vistos.insert(id, ruta) {
        problemas.error(ruta, "id", format!("{id} ya está en {anterior}"));
    }
    if leido.archivo != format!("{id}.toml") {
        problemas.error(
            ruta,
            "",
            format!("el archivo se tiene que llamar «{id}.toml»"),
        );
    }
}

fn revisar<T>(
    leido: &LaminaLeida<T>,
    campo: &str,
    texto: &str,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    textos::revisar_terminos(texto, &leido.texto, terminos, &leido.ruta, campo, problemas);
}

/// Lo que se lee en una lámina, con el campo del que sale.
pub(super) fn textos_del_guion(guion: &Guion) -> Vec<(String, &str)> {
    let mut textos = vec![("titulo".to_string(), guion.titulo.as_str())];
    if let Some(texto) = &guion.simplificado {
        textos.push(("simplificado".into(), texto));
    }
    for (paso, n) in guion.pasos.iter().zip(1..) {
        textos.push((format!("[[paso]] {n}.narracion"), &paso.narracion));
        if let Some(hipotesis) = &paso.hipotesis {
            textos.push((format!("[[paso]] {n}.hipotesis"), hipotesis));
        }
    }
    textos
}

/// El guion por dentro: bien escrito, y con el resultado que saca el comprobador de juguete.
fn validar_guion(leido: &LaminaLeida<Guion>, problemas: &mut Problemas) {
    let ruta = leido.ruta.as_str();
    for (campo, texto) in textos_del_guion(&leido.lamina) {
        textos::avisar_de_las_largas(texto, ruta, &campo, problemas);
        // Lo de entre comillas de código sí se pinta bien: `a * b` vale.
        if texto.split('`').step_by(2).any(|t| t.contains('*')) {
            let mensaje = "las láminas no tienen negritas ni cursivas: `*` saldría tal cual";
            problemas.error(ruta, campo, mensaje);
        }
    }
    for (linea, n) in leido.lamina.codigo.lines().zip(1..) {
        let columnas = linea.chars().count();
        if columnas > COLUMNAS_AVISO {
            let mensaje = format!(
                "línea {n}: {columnas} columnas; a partir de {COLUMNAS_AVISO}, junto al dibujo no se lee entera"
            );
            problemas.aviso(ruta, "codigo", mensaje);
        }
    }
    let mal_escrito = memoria::validar(&leido.lamina);
    for problema in &mal_escrito {
        problemas.error(ruta, "", problema);
    }
    if !mal_escrito.is_empty() {
        return;
    }
    for archivo in &leido.lamina.archivos {
        let campo = format!("[[archivo]] {}", archivo.ruta);
        let es_codigo = coincide(PATRON_ARCHIVO, &archivo.ruta) && archivo.ruta.ends_with(".rs");
        if !es_codigo || archivo.ruta == "src/main.rs" {
            let mensaje = "en un guion, los demás archivos son `src/<nombre>.rs`";
            problemas.error(ruta, &campo, mensaje);
        }
    }
    let resuelto = match memoria::resolver(&leido.lamina) {
        Ok(resuelto) => resuelto,
        Err(error) => {
            problemas.error(ruta, "", format!("no se puede dibujar: {error}"));
            return;
        }
    };
    let declarados: Vec<(&str, u16)> = match &leido.lamina.resultado {
        ResultadoDeclarado::Compila { .. } => Vec::new(),
        ResultadoDeclarado::NoCompila { errores } => errores
            .iter()
            .map(|e| (e.codigo.as_str(), e.linea))
            .collect(),
    };
    let hallados: Vec<(&str, u16)> = resuelto
        .error
        .iter()
        .map(|e| (e.codigo.as_str(), e.linea))
        .collect();
    if declarados != hallados {
        let describir = |errores: &[(&str, u16)]| match errores {
            [] => "compila".to_string(),
            _ => errores
                .iter()
                .map(|(codigo, linea)| format!("da {codigo} en la línea {linea}"))
                .collect::<Vec<_>>()
                .join(" y "),
        };
        problemas.error(
            ruta,
            "resultado",
            format!(
                "según el guion, el programa {}; según sus pasos, {}",
                describir(&declarados),
                describir(&hallados)
            ),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Con el rustc de verdad
// ---------------------------------------------------------------------------------------------

/// Cuánto se ha verificado.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Verificadas {
    pub guiones: usize,
    pub minijuegos: usize,
}

/// Una comprobación con `rustc`, y la ruta del archivo al que pertenece.
enum Comprobacion<'a> {
    Guion(&'a LaminaLeida<Guion>),
    Jugada(&'a LaminaLeida<Minijuego>, Box<memoria::VistaMinijuego>),
}

/// Compila y ejecuta todas las láminas y apunta lo que no coincide con lo que dibujan.
pub fn verificar(
    contenido: &Contenido,
    entorno: &Entorno,
    hilos: usize,
    problemas: &mut Problemas,
) -> Verificadas {
    let minijuegos = || contenido.distritos.iter().flat_map(|d| &d.minijuegos);
    let jugadas = minijuegos().flat_map(|m| {
        let muestra = memoria::muestra(&m.lamina).into_iter();
        muestra.map(move |jugada| Comprobacion::Jugada(m, Box::new(jugada)))
    });
    let guiones = contenido.guiones().map(Comprobacion::Guion);
    let todas: Vec<Comprobacion> = guiones.chain(jugadas).collect();
    let fallos = en_paralelo(&todas, hilos, |comprobacion| match comprobacion {
        Comprobacion::Guion(leido) => (&leido.ruta, verificar_guion(entorno, &leido.lamina)),
        Comprobacion::Jugada(leido, vista) => (&leido.ruta, verificar_jugada(entorno, vista)),
    });
    for (ruta, fallos) in fallos {
        for fallo in fallos {
            problemas.error(ruta, "rustc", fallo);
        }
    }
    Verificadas {
        guiones: contenido.guiones().count(),
        minijuegos: minijuegos().count(),
    }
}

/// El programa de un guion, compilado y ejecutado como dice: en depuración u optimizado.
pub fn compilar_guion(entorno: &Entorno, guion: &Guion, nativo: bool) -> Hecho {
    if guion.optimizado {
        ejecutar_optimizado(entorno, &guion.codigo)
    } else {
        let codigo = [("src/main.rs".to_string(), guion.programa().into_owned())];
        let mas = guion.archivos.iter();
        let mas = mas.map(|a| (a.ruta.clone(), a.contenido.clone()));
        let programa = Programa::con(codigo.into_iter().chain(mas).collect(), None);
        compilar_programa(entorno, &programa, nativo)
    }
}

fn verificar_guion(entorno: &Entorno, guion: &Guion) -> Vec<String> {
    let programa = compilar_guion(entorno, guion, true);
    if let Some(fallo) = programa.fallo {
        return vec![fallo];
    }
    let sonda = guion.sonda.as_ref().map(|codigo| {
        let sonda = compilar(entorno, codigo, false);
        match (&sonda.fallo, &sonda.taller) {
            (Some(fallo), _) => Err(fallo.clone()),
            (None, Some(corrida)) => Ok(ejecucion(corrida)),
            (None, None) => Err(veredicto(&sonda).describir()),
        }
    });
    let ensayos = if guion.escena == "ensayos" {
        let probadas = ensayos::de_un_programa(entorno, &guion.codigo).into_iter();
        let real = |p: ensayos::Probada| EnsayoReal {
            nombre: p.nombre,
            pasa: p.pasa,
            dice: Some(p.dice.unwrap_or_default()),
        };
        probadas.map(real).collect()
    } else {
        Vec::new()
    };
    let realidad = Realidad {
        rustc: veredicto(&programa),
        programa: programa.taller.as_ref().map(ejecucion),
        sonda,
        ensayos,
    };
    let mut fallos = memoria::verificar(guion, &realidad)
        .err()
        .unwrap_or_default();
    // Lo que verá quien copie el programa en su terminal.
    if let Some(taller) = &programa.taller
        && let Some(otra) = programa
            .nativo
            .iter()
            .find(|c| !misma_salida(&c.salida, &taller.salida))
    {
        fallos.push(format!(
            "en la terminal imprime otra cosa: «{}» y no «{}». ¿Recorre un `HashMap`, que cada vez va en un orden?",
            otra.salida.trim_end(),
            taller.salida.trim_end()
        ));
    }
    if let Some(rustfmt) = &entorno.rustfmt {
        let archivos = guion.archivos.iter().map(|a| (&a.ruta, &a.contenido));
        let codigo = "codigo".to_string();
        for (nombre, codigo) in archivos.chain([(&codigo, &guion.codigo)]) {
            if formatear(rustfmt, codigo).is_ok_and(|bueno| bueno != *codigo) {
                fallos.push(format!(
                    "`{nombre}` no tiene el formato de rustfmt (max_width = 72)"
                ));
            }
        }
    }
    fallos
}

/// El programa de una jugada: compila, o da el error que se enseña. Si tiene varios, el motor enseña
/// uno.
fn verificar_jugada(entorno: &Entorno, vista: &memoria::VistaMinijuego) -> Vec<String> {
    let programa = compilar(entorno, &vista.codigo, false);
    if let Some(fallo) = programa.fallo {
        return vec![fallo];
    }
    let real = veredicto(&programa);
    let igual = match (&vista.error, &real) {
        (None, Veredicto::Compila) => true,
        (Some(e), Veredicto::NoCompila(errores)) => errores.iter().any(|r| {
            (&r.codigo, r.linea, &r.relacionadas) == (&e.codigo, e.linea, &e.relacionadas)
        }),
        _ => false,
    };
    if igual {
        return Vec::new();
    }
    vec![format!(
        "una jugada no coincide: el juego dice «{}» y rustc, «{}», de este programa:\n{}",
        vista.anuncio,
        real.describir(),
        vista.codigo
    )]
}

fn compilar(entorno: &Entorno, codigo: &str, nativo: bool) -> Hecho {
    compilar_programa(entorno, &Programa::suelto(codigo.into()), nativo)
}

fn compilar_programa(entorno: &Entorno, programa: &Programa, nativo: bool) -> Hecho {
    let encargo = Encargo {
        ejecutar: true,
        nativo,
    };
    compilar_y_ejecutar(entorno, programa, "", &[], encargo)
}

/// Solo cuentan los errores: los avisos, como «unused variable», no cambian el resultado.
fn veredicto(hecho: &Hecho) -> Veredicto {
    if hecho.compila {
        return Veredicto::Compila;
    }
    let errores = hecho.diagnosticos.iter().filter(|d| d.es_error());
    Veredicto::NoCompila(
        errores
            .map(|d| ErrorCompilador {
                codigo: d.codigo_o_sintaxis(),
                linea: d.linea.unwrap_or(0) as u16,
                relacionadas: d.relacionadas.iter().map(|&l| l as u16).collect(),
            })
            .collect(),
    )
}

fn ejecucion(corrida: &Corrida) -> Ejecucion {
    Ejecucion {
        salida: corrida.salida.clone(),
        fin: match &corrida.fin {
            FinPrograma::Termina => Fin::Bien,
            FinPrograma::Panico { mensaje, linea, .. } => Fin::Panico {
                mensaje: mensaje.clone(),
                linea: linea.unwrap_or(0) as u16,
            },
            otro => Fin::Mal(format!("{otro:?}")),
        },
    }
}
