//! Las órdenes `cargo xtask datos` y `cargo xtask diario` (plan 6.11.6 y 7.6.8). El trabajo lo hace
//! `xtask::datos`; aquí se leen los argumentos, se pregunta y se escriben los archivos.
//!
//! Lo que sale de la base se guarda **fuera del repositorio**, en `revientacajas-datos/` de tu carpeta
//! personal: `informes/`, solo con cuentas, y `exportaciones/`, que se borran a los 7 días.

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use datos_uso::dias;
use datos_uso::metricas::{Minimos, Sesion, calcular};
use nucleo::Reto;
use xtask::contenido::leer::Contenido;
use xtask::contenido::{Problemas, compilar};
use xtask::datos::base::{Base, Volumen};
use xtask::datos::diario;
use xtask::datos::informe::{self, Cabecera};
use xtask::datos::totales::{self, Total};

use crate::orden_contenido::leer_y_validar;

pub const USO: &str = "Uso: cargo xtask datos informe --semana | --hito
     cargo xtask datos exportar [--limpiar]
     cargo xtask datos retencion
     cargo xtask datos purgar --dia 2027-06-15 [--juego 0.1.0]
       (todas admiten --carpeta CARPETA, y --local ESTADO para probar con una base local)
     cargo xtask diario analizar ARCHIVO";

/// Lo mismo que en el Worker: 180 días para los hechos, 20 000 filas al día.
const DIAS_RETENCION: i64 = 180;
const CUPO_FILAS: u32 = 20_000;
/// Lo que dura una exportación en tu equipo.
const DIAS_EXPORTACION: i64 = 7;
const DIAS_DE_LA_SEMANA: i64 = 7;
/// Tres años de totales, los que guarda la base.
const DIAS_DE_TOTALES: i64 = 3 * 366;
const INCIDENTES: &str = "docs/privacidad/incidentes.md";

#[derive(Default)]
struct Opciones {
    semana: bool,
    hito: bool,
    limpiar: bool,
    dia: Option<String>,
    juego: Option<String>,
    carpeta: Option<PathBuf>,
    local: Option<PathBuf>,
}

fn leer_opciones(argumentos: &[&str]) -> Result<Opciones, String> {
    let mut leidas = Opciones::default();
    let mut resto = argumentos.iter();
    while let Some(argumento) = resto.next() {
        let mut valor = || {
            let valor = resto.next().map(|v| v.to_string());
            valor.ok_or_else(|| format!("a «{argumento}» le falta su valor.\n{USO}"))
        };
        match *argumento {
            "--semana" => leidas.semana = true,
            "--hito" => leidas.hito = true,
            "--limpiar" => leidas.limpiar = true,
            "--dia" => leidas.dia = Some(valor()?),
            "--juego" => leidas.juego = Some(valor()?),
            "--carpeta" => leidas.carpeta = Some(absoluta(&valor()?)?),
            "--local" => leidas.local = Some(absoluta(&valor()?)?),
            otra => return Err(format!("no conozco la opción «{otra}».\n{USO}")),
        }
    }
    Ok(leidas)
}

fn absoluta(ruta: &str) -> Result<PathBuf, String> {
    std::path::absolute(ruta).map_err(|e| format!("{ruta}: {e}"))
}

pub fn ejecutar(argumentos: &[String], repo: &Path) -> Result<(), String> {
    let partes: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    match partes.as_slice() {
        ["diario", "analizar", archivo] => analizar(archivo, repo),
        ["datos", orden, opciones @ ..] => {
            let opciones = leer_opciones(opciones)?;
            let base = Base::nueva(repo, opciones.local.clone());
            match (*orden, opciones.semana, opciones.hito) {
                ("informe", true, false) => semanal(&base, &opciones, repo),
                ("informe", false, true) => de_hito(&opciones, repo),
                ("exportar", false, false) if opciones.limpiar => limpiar(&opciones, repo),
                ("exportar", false, false) => exportar(&base, &opciones, repo),
                ("retencion", false, false) => retencion(&base, &opciones, repo),
                ("purgar", false, false) => purgar(&base, &opciones, repo),
                _ => Err(format!("no entiendo la orden.\n{USO}")),
            }
        }
        _ => Err(format!("no entiendo la orden.\n{USO}")),
    }
}

// ---------------------------------------------------------------------------------------------
// Dónde y cuándo
// ---------------------------------------------------------------------------------------------

fn hoy() -> i64 {
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH);
    ahora.map_or(0, |t| t.as_secs() as i64 / 86_400)
}

/// Una carpeta de las tuyas, `informes` o `exportaciones`, siempre fuera del repositorio.
fn carpeta(opciones: &Opciones, repo: &Path, cual: &str) -> Result<PathBuf, String> {
    let raiz = match &opciones.carpeta {
        Some(raiz) => raiz.clone(),
        None => std::env::home_dir()
            .ok_or("no se sabe cuál es tu carpeta: dila con --carpeta")?
            .join("revientacajas-datos"),
    };
    let raiz_real =
        |ruta: &Path| fs::canonicalize(ruta).map_err(|e| format!("{}: {e}", ruta.display()));
    let suya = raiz.join(cual);
    fs::create_dir_all(&suya).map_err(|e| format!("{}: {e}", suya.display()))?;
    if raiz_real(&suya)?.starts_with(raiz_real(repo)?) {
        return Err("los datos se guardan fuera del repositorio: elige otra --carpeta".into());
    }
    Ok(suya)
}

fn escribir(ruta: &Path, texto: &str) -> Result<(), String> {
    fs::write(ruta, texto).map_err(|e| format!("{}: {e}", ruta.display()))
}

/// El contenido de ahora, para decir qué opción es la que no tienta. Si no se puede leer, el informe
/// sale igual, sin ese apartado.
fn con_retos<T>(repo: &Path, hacer: impl FnOnce(&dyn Fn(&str) -> Option<Reto>) -> T) -> T {
    let leido = leer_y_validar(&repo.join("contenido"), repo);
    let contenido: Option<Contenido> = match leido {
        Ok((contenido, _)) => Some(contenido),
        Err(e) => {
            eprintln!("aviso: sin el contenido no se dice nada de las opciones: {e}");
            None
        }
    };
    let instantaneas = repo.join("contenido/instantaneas");
    hacer(&|id: &str| {
        let contenido = contenido.as_ref()?;
        let leido = contenido.buscar(id)?;
        let compilado =
            compilar::compilar(contenido, leido, &instantaneas, &mut Problemas::default());
        Some(compilado.ok()?.reto)
    })
}

// ---------------------------------------------------------------------------------------------
// informe
// ---------------------------------------------------------------------------------------------

/// Los siete últimos días completos.
fn semanal(base: &Base, opciones: &Opciones, repo: &Path) -> Result<(), String> {
    let informes = carpeta(opciones, repo, "informes")?;
    let hasta = hoy() - 1;
    let pedidos: Vec<String> = (hasta - DIAS_DE_LA_SEMANA + 1..=hasta)
        .map(dias::dia)
        .collect();
    let (primero, ultimo) = (&pedidos[0], &pedidos[pedidos.len() - 1]);
    let (sacado, volumen) = base.con_sesion(|| {
        let sacado = base.sesiones(&pedidos)?;
        Ok((sacado, base.volumen(primero)?))
    })?;
    let titulo = format!("Datos de uso, del {primero} al {ultimo}");
    let mut texto = redactar(&sacado.sesiones, titulo, sacado.ilegibles, repo);
    texto.push_str(&cuotas(&volumen));
    let ruta = informes.join(format!("semana-{ultimo}.md"));
    escribir(&ruta, &texto)?;
    println!("Informe en {}", ruta.display());
    Ok(())
}

/// El de cierre de hito sale de la última exportación, sin tocar la base.
fn de_hito(opciones: &Opciones, repo: &Path) -> Result<(), String> {
    let exportaciones = carpeta(opciones, repo, "exportaciones")?;
    let ultima = las_exportaciones(&exportaciones)?
        .into_iter()
        .max_by_key(|(numero, _)| *numero)
        .ok_or("no hay ninguna exportación: haz antes `cargo xtask datos exportar`")?;
    let dia = dias::dia(ultima.0);
    let lineas = leer_archivo(&ultima.1.join("sesiones.jsonl"))?;
    let rota = |e: serde_json::Error| format!("la exportación del {dia} no se entiende: {e}");
    let sesiones = lineas
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<Vec<Sesion>, _>>()
        .map_err(rota)?;
    let totales: Vec<Total> =
        serde_json::from_str(&leer_archivo(&ultima.1.join("totales.json"))?).map_err(rota)?;
    let titulo = format!("Datos de uso, con lo que había el {dia}");
    let mut texto = redactar(&sesiones, titulo, 0, repo);
    texto.push_str(&totales::redactar(&totales, Minimos::DATOS_DE_USO));
    let ruta = carpeta(opciones, repo, "informes")?.join(format!("hito-{dia}.md"));
    escribir(&ruta, &texto)?;
    println!("Informe en {}", ruta.display());
    Ok(())
}

fn redactar(sesiones: &[Sesion], titulo: String, ilegibles: usize, repo: &Path) -> String {
    let mut origen = "De quien ha decidido compartir sus datos de uso.".to_string();
    if ilegibles > 0 {
        origen.push_str(&format!(
            " Hay {ilegibles} filas de otra versión del catálogo que aquí no se entienden."
        ));
    }
    let cuentas = calcular(sesiones, Minimos::DATOS_DE_USO);
    con_retos(repo, |reto| {
        let cabecera = Cabecera {
            titulo,
            origen,
            minimos: Minimos::DATOS_DE_USO,
            reto,
        };
        informe::redactar(&cuentas, &cabecera)
    })
}

fn cuotas(volumen: &[Volumen]) -> String {
    let mut texto = String::from("\n## Lo que ocupa\n\n");
    if volumen.is_empty() {
        texto.push_str("Estos días no ha llegado nada.\n");
        return texto;
    }
    texto.push_str("| Día | Filas | Del tope | Sesiones nuevas |\n|---|---|---|---|\n");
    for v in volumen {
        let parte = u64::from(v.filas) * 100 / u64::from(CUPO_FILAS);
        texto.push_str(&format!(
            "| {} | {} | {parte} % | {} |\n",
            v.dia, v.filas, v.sesiones
        ));
    }
    texto
}

// ---------------------------------------------------------------------------------------------
// exportar
// ---------------------------------------------------------------------------------------------

fn exportar(base: &Base, opciones: &Opciones, repo: &Path) -> Result<(), String> {
    limpiar(opciones, repo)?;
    let hoy = hoy();
    let pedidos: Vec<String> = (hoy - DIAS_RETENCION..=hoy).map(dias::dia).collect();
    let (sacado, totales) = base.con_sesion(|| {
        let sacado = base.sesiones(&pedidos)?;
        Ok((sacado, base.totales(&dias::dia(hoy - DIAS_DE_TOTALES))?))
    })?;
    let destino = carpeta(opciones, repo, "exportaciones")?.join(dias::dia(hoy));
    fs::create_dir_all(&destino).map_err(|e| format!("{}: {e}", destino.display()))?;
    let en_json = |e: serde_json::Error| e.to_string();
    let mut lineas = String::new();
    for sesion in &sacado.sesiones {
        lineas.push_str(&serde_json::to_string(sesion).map_err(en_json)?);
        lineas.push('\n');
    }
    escribir(&destino.join("sesiones.jsonl"), &lineas)?;
    let totales = serde_json::to_string_pretty(&totales).map_err(en_json)?;
    escribir(&destino.join("totales.json"), &totales)?;
    println!(
        "Exportadas {} sesiones, sin sus números, en {}",
        sacado.sesiones.len(),
        destino.display()
    );
    if sacado.ilegibles > 0 {
        println!(
            "Se han quedado fuera {} filas de otra versión.",
            sacado.ilegibles
        );
    }
    println!("Bórralas en {DIAS_EXPORTACION} días: `cargo xtask datos exportar --limpiar`.");
    Ok(())
}

/// Las exportaciones que hay, con el número de su día.
fn las_exportaciones(carpeta: &Path) -> Result<Vec<(i64, PathBuf)>, String> {
    let entradas = fs::read_dir(carpeta).map_err(|e| format!("{}: {e}", carpeta.display()))?;
    let con_dia = |ruta: PathBuf| Some((dias::numero(ruta.file_name()?.to_str()?)?, ruta));
    Ok(entradas
        .filter_map(Result::ok)
        .filter_map(|e| con_dia(e.path()))
        .collect())
}

/// Borra las exportaciones de más de 7 días. Solo mira las carpetas con nombre de día, y solo borra los
/// dos archivos que se escriben en ellas.
fn limpiar(opciones: &Opciones, repo: &Path) -> Result<(), String> {
    let exportaciones = carpeta(opciones, repo, "exportaciones")?;
    for (dia, ruta) in las_exportaciones(&exportaciones)? {
        if hoy() - dia <= DIAS_EXPORTACION {
            continue;
        }
        for archivo in ["sesiones.jsonl", "totales.json"] {
            let archivo = ruta.join(archivo);
            if archivo.exists() {
                fs::remove_file(&archivo).map_err(|e| format!("{}: {e}", archivo.display()))?;
            }
        }
        fs::remove_dir(&ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
        println!("Borrada la exportación del {}.", dias::dia(dia));
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// retencion y purgar
// ---------------------------------------------------------------------------------------------

fn retencion(base: &Base, opciones: &Opciones, repo: &Path) -> Result<(), String> {
    // El Cron pasa una vez al día: lo de hoy puede estar todavía por borrar.
    let limite = dias::dia(hoy() - DIAS_RETENCION - 1);
    let queda = base.con_sesion(|| base.retencion(&limite))?;
    let viejas = las_exportaciones(&carpeta(opciones, repo, "exportaciones")?)?
        .into_iter()
        .filter(|(dia, _)| hoy() - dia > DIAS_EXPORTACION)
        .count();
    let primero = queda.primer_dia.unwrap_or_else(|| "ninguno".into());
    println!("Primer día con datos en la base: {primero}.");
    match (queda.hechos + queda.sesiones, viejas) {
        (0, 0) => {
            println!(
                "Todo en orden: nada de más de {DIAS_RETENCION} días ni exportaciones viejas."
            );
            Ok(())
        }
        (0, _) => Err(format!(
            "hay {viejas} exportaciones de más de {DIAS_EXPORTACION} días: bórralas con `cargo xtask datos \
             exportar --limpiar`"
        )),
        _ => Err(format!(
            "quedan {} hechos y {} sesiones de antes del {limite}: el borrado diario del Worker no está \
             funcionando",
            queda.hechos, queda.sesiones
        )),
    }
}

fn purgar(base: &Base, opciones: &Opciones, repo: &Path) -> Result<(), String> {
    let dia = opciones
        .dia
        .as_deref()
        .ok_or("hace falta --dia 2027-06-15")?;
    let juego = opciones.juego.as_deref();
    let version = juego.map_or(String::new(), |j| format!(" con la versión {j}"));
    let borradas = base.con_sesion(|| {
        let hay = base.por_purgar(dia, juego)?;
        if hay.sesiones == 0 {
            println!("El {dia} no llegó nada{version}: no hay nada que borrar.");
            return Ok(None);
        }
        println!(
            "Se van a borrar para siempre {} sesiones y {} hechos del {dia}{version}.",
            hay.sesiones, hay.hechos
        );
        if preguntar("Escribe el día para confirmarlo: ")? != dia {
            println!("No se ha borrado nada.");
            return Ok(None);
        }
        base.purgar(dia, juego)?;
        Ok(Some(hay))
    })?;
    let Some(borradas) = borradas else {
        return Ok(());
    };
    println!("Borrado.");
    if base.es_local() {
        return Ok(());
    }
    let motivo = preguntar("¿Por qué? (una línea, sin datos de nadie): ")?;
    let linea = format!(
        "- **{}**: borrado de lo llegado el {dia}{version}: {} sesiones y {} hechos. {motivo}\n",
        dias::dia(hoy()),
        borradas.sesiones,
        borradas.hechos
    );
    apuntar_incidente(repo, &linea)
}

fn preguntar(que: &str) -> Result<String, String> {
    print!("{que}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut linea = String::new();
    let leida = io::stdin().lock().read_line(&mut linea);
    leida.map_err(|e| e.to_string())?;
    Ok(linea.trim().to_string())
}

fn apuntar_incidente(repo: &Path, linea: &str) -> Result<(), String> {
    let ruta = repo.join(INCIDENTES);
    let mal = |e: io::Error| format!("{INCIDENTES}: {e}. Apúntalo tú:\n{linea}");
    let mut archivo = fs::OpenOptions::new()
        .append(true)
        .open(&ruta)
        .map_err(mal)?;
    archivo.write_all(linea.as_bytes()).map_err(mal)?;
    println!("Apuntado en {INCIDENTES}.");
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// diario
// ---------------------------------------------------------------------------------------------

/// Escribe el informe junto al archivo del diario, que no es de este repositorio.
fn analizar(archivo: &str, repo: &Path) -> Result<(), String> {
    let ruta = Path::new(archivo);
    let diario = diario::leer(&leer_archivo(ruta)?)?;
    let texto = con_retos(repo, |reto| diario::analizar(&diario, reto));
    let destino = ruta.with_extension("md");
    escribir(&destino, &texto)?;
    print!("{texto}");
    println!("\nGuardado en {}", destino.display());
    Ok(())
}

fn leer_archivo(ruta: &Path) -> Result<String, String> {
    fs::read_to_string(ruta).map_err(|e| format!("{}: {e}", ruta.display()))
}
