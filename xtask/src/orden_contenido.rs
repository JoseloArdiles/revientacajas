//! Las órdenes `cargo xtask contenido` y `cargo xtask esquema`: leer los argumentos, llamar a las
//! fases de `xtask::contenido` en orden y contar lo que pasó en español.

use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::contenido::{Problemas, esquema, json, leer, textos, validar, verificar};

struct Argumentos {
    verificar: bool,
    aceptar: bool,
    instantaneas: bool,
    hilos: usize,
    raiz: Option<PathBuf>,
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
    };
    let mut resto = argumentos.iter();
    while let Some(argumento) = resto.next() {
        match argumento.as_str() {
            "--verificar" => leidos.verificar = true,
            "--aceptar" => leidos.aceptar = true,
            "--sin-instantaneas" => leidos.instantaneas = false,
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

/// `cargo xtask contenido [--verificar]`.
pub fn ejecutar(argumentos: &[String], repo: &Path) -> Result<(), String> {
    let opciones = leer_argumentos(argumentos)?;
    let raiz_por_defecto = repo.join("contenido");
    let raiz = match &opciones.raiz {
        Some(r) if r.is_absolute() => r.clone(),
        Some(r) => std::env::current_dir().map_err(|e| e.to_string())?.join(r),
        None => raiz_por_defecto.clone(),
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

    // Fases 1 a 4: sin rustc.
    let inicio = Instant::now();
    let mut problemas = Problemas::default();
    let terminos = textos::cargar_terminos(&raiz_por_defecto.join("terminos-prohibidos.toml"))?;
    let contenido = leer::leer(&raiz, repo, &mut problemas);
    validar::validar(&contenido, &terminos, &mut problemas);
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
        let entorno = verificar::preparar(repo)?;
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
        problemas.juntar(resumen.problemas);
        cambiadas = resumen.instantaneas_nuevas_o_cambiadas;
    }

    if es_el_contenido && problemas.errores() == 0 {
        let destino = repo.join("app/static/contenido");
        let escritos = json::generar(&contenido, &raiz.join("instantaneas"), &destino)?;
        let total: usize = escritos.iter().map(|(_, b)| b).sum();
        println!(
            "JSON en app/static/contenido/: {} archivos, {:.1} KB sin comprimir.",
            escritos.len(),
            total as f64 / 1024.0
        );
    }
    terminar(&problemas, &cambiadas, "")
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

/// `cargo xtask esquema`.
pub fn esquema(repo: &Path) -> Result<(), String> {
    let carpeta = repo.join("contenido/esquema");
    for ruta in esquema::escribir(&carpeta)? {
        println!("Escrito {}", leer::mostrar(&ruta, repo));
    }
    Ok(())
}
