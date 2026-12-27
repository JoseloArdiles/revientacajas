//! Las órdenes `cargo xtask contenido` y `cargo xtask esquema`: leer los argumentos, llamar a las
//! fases de `xtask::contenido` en orden y contar lo que pasó en español.

use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::contenido::cache::Cache;
use xtask::contenido::json::Perfil;
use xtask::contenido::leer::Contenido;
use xtask::contenido::{
    Problemas, diferencias, esquema, json, leer, taller, textos, validar, verificar,
};
use xtask::peso::kb;

struct Argumentos {
    verificar: bool,
    aceptar: bool,
    instantaneas: bool,
    hilos: usize,
    raiz: Option<PathBuf>,
    perfil: Perfil,
    /// Volver a compilarlo todo, aunque esté en la caché.
    regenerar: bool,
}

fn leer_argumentos(argumentos: &[String]) -> Result<Argumentos, String> {
    let mut leidos = Argumentos {
        verificar: false,
        aceptar: false,
        instantaneas: true,
        hilos: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4),
        raiz: None,
        perfil: Perfil::Desarrollo,
        regenerar: false,
    };
    let mut resto = argumentos.iter();
    while let Some(argumento) = resto.next() {
        match argumento.as_str() {
            "--verificar" => leidos.verificar = true,
            "--aceptar" => leidos.aceptar = true,
            "--publicacion" => leidos.perfil = Perfil::Publicacion,
            "--sin-instantaneas" => leidos.instantaneas = false,
            "--regenerar" => leidos.regenerar = true,
            "--hilos" | "--jobs" => {
                leidos.hilos = resto
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|n| *n > 0)
                    .ok_or("--hilos necesita un número mayor que 0")?;
            }
            "--raiz" => {
                leidos.raiz = Some(PathBuf::from(
                    resto.next().ok_or("--raiz necesita una carpeta")?,
                ));
            }
            otro => return Err(format!("no conozco la opción «{otro}»")),
        }
    }
    Ok(leidos)
}

/// `cargo xtask contenido [--verificar]` y `cargo xtask contenido diferencias`.
pub fn ejecutar(argumentos: &[String], repo: &Path) -> Result<(), String> {
    if argumentos == ["diferencias"] {
        return ver_diferencias(repo);
    }
    let opciones = leer_argumentos(argumentos)?;
    let raiz = match &opciones.raiz {
        Some(r) if r.is_absolute() => r.clone(),
        Some(r) => std::env::current_dir().map_err(|e| e.to_string())?.join(r),
        None => repo.join("contenido"),
    };
    let es_el_contenido = opciones.raiz.is_none();

    // insta busca la raíz del repositorio con `cargo metadata` si no se le dice, y decide si
    // escribir las instantáneas según INSTA_UPDATE. Se fijan aquí, antes de lanzar ningún hilo.
    // SAFETY: todavía no hay más hilos en el proceso que puedan leer el entorno a la vez.
    unsafe {
        std::env::set_var("INSTA_WORKSPACE_ROOT", repo);
        if opciones.aceptar {
            std::env::set_var("INSTA_UPDATE", "always");
        }
    }

    let inicio = Instant::now();
    let (contenido, mut problemas) = leer_y_validar(&raiz, repo)?;
    let retos = contenido.retos().count();
    println!(
        "Contenido: {} distritos y {retos} retos leídos y validados en {:.2} s.",
        contenido.distritos.len(),
        inicio.elapsed().as_secs_f64()
    );
    if problemas.errores() > 0 {
        return terminar(
            &problemas,
            &[],
            "Arregla estos errores antes de verificar con rustc.",
        );
    }

    let mut cambiadas = Vec::new();
    if opciones.verificar {
        let mut entorno = verificar::preparar(repo)?;
        entorno.cache = Cache::nueva(repo, &entorno.rustc.version, opciones.regenerar)?;
        println!(
            "Verificando con {} en {} hilos (taller wasm32-wasip1 y nativo)...",
            entorno.rustc.version, opciones.hilos
        );
        let resumen = verificar::verificar(
            &contenido,
            &entorno,
            &verificar::Opciones {
                hilos: opciones.hilos,
                repo: repo.to_path_buf(),
                instantaneas: opciones.instantaneas.then(|| raiz.join("instantaneas")),
            },
        );
        println!(
            "Verificación: {} retos, {} trabajos, {} programas compilados en el taller y {} también en nativo (3 ejecuciones cada uno), en {:.1} s.",
            resumen.retos,
            resumen.trabajos,
            resumen.compilaciones,
            resumen.compilaciones_nativas,
            resumen.segundos
        );
        println!(
            "Láminas: {} guiones y {} minijuegos dibujan lo mismo que hace rustc, salvo lo que se diga abajo.",
            resumen.laminas.guiones, resumen.laminas.minijuegos
        );
        if resumen.planes.planes > 0 {
            println!(
                "Planes del Jefe: {}, con {} programas.",
                resumen.planes.planes, resumen.planes.programas
            );
        }
        if resumen.ejemplos > 0 {
            println!("Cuaderno: {} ejemplos.", resumen.ejemplos);
        }
        let del_taller = resumen.del_taller;
        if del_taller != Default::default() {
            println!(
                "Taller: {} retos de escribir con {} impostores, y {} encargos.",
                del_taller.retos, del_taller.impostores, del_taller.encargos
            );
        }
        // Con otra carpeta (`--raiz`) no se ha pasado por todo: lo del juego se queda.
        if es_el_contenido {
            entorno.cache.podar();
        }
        problemas.juntar(resumen.problemas);
        cambiadas = resumen.instantaneas_nuevas_o_cambiadas;
    }

    if es_el_contenido && problemas.errores() == 0 {
        generar_json(&contenido, opciones.perfil, repo, &mut problemas)?;
    }
    terminar(&problemas, &cambiadas, "")
}

/// Las fases sin `rustc`. Los términos prohibidos son siempre los del juego, también al leer otra
/// carpeta con `--raiz`.
pub fn leer_y_validar(raiz: &Path, repo: &Path) -> Result<(Contenido, Problemas), String> {
    let terminos = textos::cargar_terminos(&repo.join("contenido/terminos-prohibidos.toml"))?;
    let mut problemas = Problemas::default();
    let contenido = leer::leer(raiz, repo, &mut problemas);
    validar::validar(&contenido, repo, &terminos, &mut problemas);
    Ok((contenido, problemas))
}

/// Escribe el JSON de la web si cabe en su presupuesto.
fn generar_json(
    contenido: &Contenido,
    perfil: Perfil,
    repo: &Path,
    problemas: &mut Problemas,
) -> Result<(), String> {
    let archivos = json::generar(
        contenido,
        &contenido.raiz.join("instantaneas"),
        perfil,
        problemas,
    )?;
    for archivo in &archivos {
        println!("  {}: {} con brotli", archivo.ruta, kb(archivo.brotli));
    }
    if problemas.errores() == 0 {
        json::escribir(&archivos, &repo.join("app/static/contenido"))?;
        println!("JSON del contenido en app/static/contenido/.");
        let del_taller = taller::reunir(contenido, perfil);
        taller::escribir(&del_taller, repo)?;
        println!(
            "Para el taller, {} retos y {} encargos en {}.",
            del_taller.retos.len(),
            del_taller.encargos.len(),
            taller::DESTINO
        );
    }
    Ok(())
}

/// Lo que necesita la web además del WASM: valida deprisa, sin `rustc`, y escribe el JSON. Los avisos
/// se callan, que para verlos está `cargo xtask contenido`.
pub fn solo_json(repo: &Path, perfil: Perfil) -> Result<(), String> {
    let (contenido, mut problemas) = leer_y_validar(&repo.join("contenido"), repo)?;
    if problemas.errores() == 0 {
        generar_json(&contenido, perfil, repo, &mut problemas)?;
    }
    match problemas.errores() {
        0 => Ok(()),
        errores => Err(format!(
            "el contenido tiene {errores} errores: míralos con `cargo xtask contenido`"
        )),
    }
}

fn terminar(problemas: &Problemas, cambiadas: &[String], consejo: &str) -> Result<(), String> {
    for problema in problemas.ordenados() {
        println!("{problema}");
    }
    if !cambiadas.is_empty() {
        println!();
        println!(
            "Instantáneas nuevas o distintas de las guardadas: {}.",
            cambiadas.join(", ")
        );
        println!(
            "Revísalas una a una con `cargo insta review` (o acepta todas con `cargo xtask contenido --verificar --aceptar`)."
        );
    }
    let errores = problemas.errores();
    println!(
        "{} errores y {} avisos.{}",
        errores,
        problemas.avisos(),
        if consejo.is_empty() {
            String::new()
        } else {
            format!(" {consejo}")
        }
    );
    if errores > 0 {
        return Err(format!("el contenido tiene {errores} errores"));
    }
    if !cambiadas.is_empty() {
        return Err("hay instantáneas sin revisar".into());
    }
    Ok(())
}

/// Qué ha cambiado en las instantáneas que esperan revisión.
fn ver_diferencias(repo: &Path) -> Result<(), String> {
    let cambios = diferencias::buscar(&repo.join("contenido/instantaneas"))?;
    if cambios.is_empty() {
        println!(
            "Nada que comparar: no hay instantáneas nuevas. Las deja `cargo xtask contenido --verificar --regenerar` al cambiar de versión de Rust."
        );
        return Ok(());
    }
    print!("{}", diferencias::informe(&cambios));
    let bloquean = cambios.iter().filter(|c| c.clase.bloquea()).count();
    match bloquean {
        0 => Ok(()),
        _ => Err(format!(
            "{bloquean} cambios tocan lo que afirma algún reto: hay que arreglarlos antes de aceptar las instantáneas"
        )),
    }
}

/// `cargo xtask esquema`.
pub fn esquema(repo: &Path) -> Result<(), String> {
    let carpeta = repo.join("contenido/esquema");
    for ruta in esquema::escribir(&carpeta)? {
        println!("Escrito {}", leer::mostrar(&ruta, repo));
    }
    Ok(())
}
