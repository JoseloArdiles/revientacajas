//! Las órdenes de quien escribe retos (plan 6.8.9): `reto`, `plantilla`, `guion`, `fichas` y `cobertura`.
//! El trabajo lo hace `xtask::contenido::{autoria, moldes, jugar}`; aquí se leen los argumentos.
//!
//! **Rust que se ve aquí:** un `match` también mira listas. `["reto", "nuevo", opciones @ ..]` pide
//! dos palabras exactas y se queda con todas las que vengan detrás (paradas 6 y 8).

use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use nucleo::evaluar::{evaluar, sin_responder};
use nucleo::{Baraja, VistaReto};
use xtask::contenido::cache::Cache;
use xtask::contenido::ejecucion::Entorno;
use xtask::contenido::fuente::TipoReto;
use xtask::contenido::jugar::{self, Mesa};
use xtask::contenido::leer::{Contenido, RetoLeido};
use xtask::contenido::{Problemas, autoria, compilar, moldes, verificar};

use crate::orden_contenido::leer_y_validar;
use crate::reto_vista;

pub const USO: &str = "Uso: cargo xtask reto nuevo --tipo TIPO --distrito 05-el-puerto [--concepto C05.4] [--id R05.90]
     cargo xtask reto probar R05.18
     cargo xtask reto jugar R05.18
     cargo xtask reto vista R05.18
     cargo xtask plantilla ver PL05.1
     cargo xtask guion tabla G05-mover-string
     cargo xtask fichas faltan
     cargo xtask cobertura";

pub fn ejecutar(argumentos: &[String], repo: &Path) -> Result<(), String> {
    let partes: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    match partes.as_slice() {
        ["reto", "nuevo", opciones @ ..] => nuevo(opciones, repo),
        ["reto", "probar", id] => probar(id, repo),
        ["reto", "jugar", id] => jugar(id, repo),
        ["reto", "vista", id] => {
            let (contenido, mut problemas) = leer(repo)?;
            let leido = buscar(&contenido, id)?;
            let vista = reto_vista::de(&contenido, leido, &mut problemas, repo)?;
            print!("{vista}");
            Ok(())
        }
        ["plantilla", "ver", id] => {
            let (contenido, _) = leer(repo)?;
            let variantes = autoria::variantes_de(&contenido, id)
                .ok_or_else(|| format!("no hay ninguna plantilla {id}, o no da variantes"))?;
            print!("{variantes}");
            Ok(())
        }
        ["guion", "tabla", id] => {
            let (contenido, _) = leer(repo)?;
            let guion = contenido
                .guion(id)
                .ok_or_else(|| format!("no hay ningún guion {id}"))?;
            // Sin `rustc`, la tabla sale igual: solo falta su última línea.
            let entorno = entorno(repo).map_err(|e| eprintln!("aviso: {e}")).ok();
            print!("{}", autoria::tabla_del_guion(guion, entorno.as_ref())?);
            Ok(())
        }
        ["fichas", "faltan"] => {
            let (contenido, _) = leer(repo)?;
            let instantaneas = repo.join("contenido/instantaneas");
            print!(
                "{}",
                autoria::faltan_por_traducir(&contenido, &instantaneas)
            );
            Ok(())
        }
        ["cobertura"] => {
            let (contenido, _) = leer(repo)?;
            print!("{}", autoria::cobertura(&contenido));
            Ok(())
        }
        _ => Err(format!("no entiendo la orden.\n{USO}")),
    }
}

fn leer(repo: &Path) -> Result<(Contenido, Problemas), String> {
    leer_y_validar(&repo.join("contenido"), repo)
}

fn entorno(repo: &Path) -> Result<Entorno, String> {
    let mut entorno = verificar::preparar(repo)?;
    entorno.cache = Cache::nueva(repo, &entorno.rustc.version, false)?;
    Ok(entorno)
}

fn buscar<'a>(contenido: &'a Contenido, id: &str) -> Result<&'a RetoLeido, String> {
    contenido
        .buscar(id)
        .ok_or_else(|| format!("no hay ningún reto {id}"))
}

// ---------------------------------------------------------------------------------------------
// reto nuevo
// ---------------------------------------------------------------------------------------------

fn nuevo(opciones: &[&str], repo: &Path) -> Result<(), String> {
    let mut tipo = None;
    let mut distrito = None;
    let mut concepto = None;
    let mut id = None;
    for par in opciones.chunks(2) {
        let &[nombre, valor] = par else {
            return Err(format!("a «{}» le falta su valor.\n{USO}", par[0]));
        };
        match nombre {
            "--tipo" => tipo = Some(valor),
            "--distrito" => distrito = Some(valor),
            "--concepto" => concepto = Some(valor),
            "--id" => id = Some(valor.to_string()),
            otra => return Err(format!("no conozco la opción «{otra}».\n{USO}")),
        }
    }
    let (Some(tipo), Some(distrito)) = (tipo, distrito) else {
        return Err(format!("hacen falta `--tipo` y `--distrito`.\n{USO}"));
    };
    let tipos = TipoReto::TODOS;
    let tipo = tipos.into_iter().find(|t| t.nombre() == tipo);
    let tipo = tipo.ok_or_else(|| {
        let nombres: Vec<&str> = tipos.iter().map(|t| t.nombre()).collect();
        format!("ese tipo no existe. Son: {}", nombres.join(", "))
    })?;

    let (contenido, _) = leer(repo)?;
    let capitulo = autoria::capitulo_del_distrito(&contenido, distrito, concepto)
        .ok_or_else(|| format!("no hay ningún distrito «{distrito}» con su capítulo"))?;
    let id = id.unwrap_or_else(|| autoria::siguiente_id(&contenido, capitulo));
    if contenido.buscar(&id).is_some() {
        return Err(format!("{id} ya está cogido"));
    }
    let del_distrito = autoria::primera_llave(&contenido, distrito);
    let (primera, libro) = del_distrito.unwrap_or(("C00.1".into(), "1.1".into()));
    let concepto = concepto.unwrap_or(&primera);
    let suyo = contenido.catalogos.concepto(concepto);
    let datos = moldes::Datos {
        id: &id,
        concepto,
        libro: suyo.map_or(&libro, |c| &c.libro),
    };
    let nombre = format!("{id}-sin-titulo.toml");
    let relativa = format!("contenido/distritos/{distrito}/retos/{nombre}");
    let ruta = repo.join(&relativa);
    let carpeta = ruta.parent().unwrap_or(repo);
    std::fs::create_dir_all(carpeta).map_err(|e| format!("{relativa}: {e}"))?;
    let mut archivo = std::fs::File::create_new(&ruta).map_err(|e| format!("{relativa}: {e}"))?;
    archivo
        .write_all(moldes::reto(tipo, &datos).as_bytes())
        .map_err(|e| format!("{relativa}: {e}"))?;
    println!("Creado {relativa}.");
    println!(
        "Cámbiale el nombre cuando tenga título, rellena los «...» y míralo con `cargo xtask reto probar {id}`."
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// reto probar
// ---------------------------------------------------------------------------------------------

/// Valida un reto y lo compila con todas sus respuestas, y lo cuenta en una tabla.
fn probar(id: &str, repo: &Path) -> Result<(), String> {
    let (mut contenido, mut problemas) = leer(repo)?;
    let reto = buscar(&contenido, id)?.clone();
    let f = &reto.fuente;
    println!(
        "{id} «{}» ({}, {:?}, {})\n",
        f.titulo,
        f.tipo.nombre(),
        f.nivel,
        reto.distrito
    );
    problemas.lista.retain(|p| p.archivo == reto.ruta);
    let entorno = entorno(repo)?;
    for trabajo in verificar::trabajos(&reto, &mut problemas) {
        let hecho = verificar::hacer(&entorno, &trabajo);
        println!("  {:<44} {}", trabajo.nombre, verificar::describir(&hecho));
    }

    // Los que hacen falta para juzgarlo: él y, si lee la ficha de otro, el otro.
    let de = f.leer_ficha.as_ref().map(|l| l.de.clone());
    for distrito in &mut contenido.distritos {
        distrito
            .retos
            .retain(|r| r.fuente.id == *id || de.as_ref().is_some_and(|de| *de == r.fuente.id));
        distrito.guiones.clear();
        distrito.minijuegos.clear();
        distrito.plan = None;
    }
    let opciones = verificar::Opciones {
        hilos: std::thread::available_parallelism().map_or(4, |n| n.get()),
        repo: repo.to_path_buf(),
        instantaneas: None,
    };
    let resumen = verificar::verificar(&contenido, &entorno, &opciones);
    let suyos = resumen.problemas.lista.into_iter();
    problemas
        .lista
        .extend(suyos.filter(|p| p.archivo == reto.ruta));
    println!();
    for problema in problemas.ordenados() {
        println!("{problema}");
    }
    match problemas.errores() {
        0 => {
            println!("Todo cuadra ({} avisos).", problemas.avisos());
            Ok(())
        }
        errores => Err(format!("{id} tiene {errores} errores")),
    }
}

// ---------------------------------------------------------------------------------------------
// reto jugar
// ---------------------------------------------------------------------------------------------

fn jugar(id: &str, repo: &Path) -> Result<(), String> {
    let (contenido, mut problemas) = leer(repo)?;
    let leido = buscar(&contenido, id)?;
    let instantaneas = repo.join("contenido/instantaneas");
    let compilado = compilar::compilar(&contenido, leido, &instantaneas, &mut problemas)
        .map_err(|e| format!("{}: {e}", leido.ruta))?;
    let reto = compilado.reto;
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH);
    let baraja = Baraja(ahora.map_or(1, |t| t.as_nanos() as u64));
    let vista = VistaReto::de(&reto, baraja);

    let mut entrada = io::stdin().lock();
    let mut salida = io::stdout().lock();
    let mut mesa = Mesa {
        entrada: &mut entrada,
        salida: &mut salida,
    };
    let en_la_terminal = |e: io::Error| format!("se cortó la partida: {e}");
    jugar::presentar(&reto, &vista, &mut mesa).map_err(en_la_terminal)?;
    let explicacion = match jugar::responder(&vista, &mut mesa).map_err(en_la_terminal)? {
        Some(respuesta) => evaluar(&reto, baraja, &respuesta),
        None => {
            println!("Este tipo se juega en el taller del escritorio. Aquí va su explicación.");
            sin_responder(&reto, baraja)
        }
    };
    let explicacion = explicacion.map_err(|e| e.to_string())?;
    jugar::explicar(&explicacion, &vista, &mut mesa).map_err(en_la_terminal)
}
