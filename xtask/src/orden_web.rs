//! La orden `cargo xtask web`: la web entera en una sola orden y sin olvidos, desde los WASM hasta el
//! presupuesto. El resultado queda en `app/build`.
//!
//! - `--perfil publicacion` (el de serie): lo que se publica. Solo lleva los distritos terminados (plan
//!   7.8.1), y antes de compilar nada comprueba que todo tiene una licencia que permite publicarlo.
//! - `--perfil desarrollo`: con los borradores, las páginas `/dev` y el *service worker*, para probar.
//! - `--con-datos-de-uso`: compila también la pregunta y el envío de los datos de uso (plan 6.11.6).
//!
//! Se para en el primer paso que falla. No instala nada: `npm ci` se hace aparte.

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use xtask::contenido::json::Perfil;

use crate::{
    comprobar_presupuesto, ejecutar as lanzar, orden_contenido, orden_creditos, orden_wasm,
};

pub const USO: &str = "Uso: cargo xtask web [--perfil publicacion|desarrollo] [--con-datos-de-uso]";

/// En Windows, `npm` no es un `.exe`.
const NPM: &str = if cfg!(windows) { "npm.cmd" } else { "npm" };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Opciones {
    perfil: Perfil,
    con_datos_de_uso: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Paso {
    Creditos,
    Dependencias,
    Wasm,
    Contenido,
    Interfaz,
    Cabeceras,
    Presupuesto,
}

impl Paso {
    fn nombre(self) -> &'static str {
        match self {
            Paso::Creditos => "los créditos y las licencias",
            Paso::Dependencias => "las dependencias de la interfaz",
            Paso::Wasm => "los WASM",
            Paso::Contenido => "el contenido",
            Paso::Interfaz => "la interfaz",
            Paso::Cabeceras => "el sello de las cabeceras",
            Paso::Presupuesto => "el presupuesto",
        }
    }
}

/// Lo que puede fallar deprisa va delante: así no se compila para nada.
fn pasos(perfil: Perfil) -> &'static [Paso] {
    match perfil {
        // `npm run build` ya sella las cabeceras.
        Perfil::Publicacion => &[
            Paso::Creditos,
            Paso::Dependencias,
            Paso::Wasm,
            Paso::Contenido,
            Paso::Interfaz,
            Paso::Presupuesto,
        ],
        Perfil::Desarrollo => &[
            Paso::Dependencias,
            Paso::Wasm,
            Paso::Contenido,
            Paso::Interfaz,
            Paso::Cabeceras,
            Paso::Presupuesto,
        ],
    }
}

/// Lo que se le pide a npm. Con `--no`, si falta Vite falla en vez de descargarlo.
fn de_npm(perfil: Perfil) -> &'static [&'static str] {
    match perfil {
        Perfil::Publicacion => &["run", "build"],
        Perfil::Desarrollo => &[
            "exec",
            "--no",
            "--",
            "vite",
            "build",
            "--mode",
            "desarrollo",
        ],
    }
}

/// Las variables que cambian lo que se compila. Las que no tocan se quitan: una que se haya quedado puesta
/// en la terminal no puede acabar en la web.
fn variables(opciones: Opciones) -> [(&'static str, bool); 2] {
    [
        ("PUBLIC_DATOS_USO", opciones.con_datos_de_uso),
        // Lo mismo que hace web-vista-previa.yml.
        ("VITE_SERVICE_WORKER", opciones.perfil == Perfil::Desarrollo),
    ]
}

fn leer_opciones(argumentos: &[String]) -> Result<Opciones, String> {
    let mut leidas = Opciones {
        perfil: Perfil::Publicacion,
        con_datos_de_uso: false,
    };
    let mut resto = argumentos.iter().map(String::as_str);
    while let Some(argumento) = resto.next() {
        match argumento {
            "--con-datos-de-uso" => leidas.con_datos_de_uso = true,
            "--perfil" => {
                leidas.perfil = match resto.next() {
                    Some("publicacion") => Perfil::Publicacion,
                    Some("desarrollo") => Perfil::Desarrollo,
                    _ => return Err("--perfil tiene que ser publicacion o desarrollo".into()),
                }
            }
            otro => return Err(format!("no conozco la opción «{otro}».\n{USO}")),
        }
    }
    Ok(leidas)
}

pub fn ejecutar(argumentos: &[String], raiz: &Path) -> Result<(), String> {
    let opciones = leer_opciones(argumentos)?;
    let inicio = Instant::now();
    let pasos = pasos(opciones.perfil);
    let mut sin_borradores = false;
    let mut resultado = Ok(());
    for (i, paso) in pasos.iter().enumerate() {
        let cual = format!("paso {} de {}, {}", i + 1, pasos.len(), paso.nombre());
        println!("\n== Web: {cual}");
        if let Err(error) = dar(*paso, opciones, raiz) {
            resultado = Err(format!("la web se ha parado en el {cual}:\n{error}"));
            break;
        }
        sin_borradores |= *paso == Paso::Contenido && opciones.perfil == Perfil::Publicacion;
    }
    if resultado.is_ok() {
        println!(
            "\nLa web está en app/build, en {:.0} s.",
            inicio.elapsed().as_secs_f32()
        );
    }
    if sin_borradores {
        println!(
            "El contenido generado se queda solo con lo terminado. Para seguir trabajando con los borradores: `cargo xtask contenido`."
        );
    }
    resultado
}

fn dar(paso: Paso, opciones: Opciones, raiz: &Path) -> Result<(), String> {
    let app = raiz.join("app");
    match paso {
        Paso::Creditos => {
            let argumentos = ["--comprobar", "--publicacion"].map(String::from);
            orden_creditos::ejecutar(&argumentos, raiz).map_err(|e| {
                format!(
                    "{e}\nHasta que se arregle, no se puede publicar. Para probar la web mientras tanto: `cargo xtask web --perfil desarrollo`"
                )
            })
        }
        Paso::Dependencias => match app.join("node_modules").is_dir() {
            true => Ok(()),
            false => {
                Err("falta app/node_modules: ejecuta `npm ci --ignore-scripts` en app/".into())
            }
        },
        Paso::Wasm => orden_wasm(false, false).map(drop),
        Paso::Contenido => orden_contenido::solo_json(raiz, opciones.perfil),
        Paso::Interfaz => {
            let argumentos = de_npm(opciones.perfil);
            let mut npm = Command::new(NPM);
            npm.current_dir(&app).args(argumentos);
            for (variable, puesta) in variables(opciones) {
                match puesta {
                    true => npm.env(variable, "si"),
                    false => npm.env_remove(variable),
                };
            }
            lanzar(&mut npm, &format!("npm {}", argumentos.join(" ")))
        }
        Paso::Cabeceras => {
            let guion = "scripts/sellar-cabeceras.mjs";
            let mut node = Command::new("node");
            node.current_dir(&app).arg(guion);
            lanzar(&mut node, guion)
        }
        Paso::Presupuesto => comprobar_presupuesto(opciones.con_datos_de_uso),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn leer(argumentos: &[&str]) -> Result<Opciones, String> {
        let argumentos: Vec<String> = argumentos.iter().map(|a| a.to_string()).collect();
        leer_opciones(&argumentos)
    }

    #[test]
    fn sin_opciones_es_lo_que_se_publica() {
        let de_serie = leer(&[]).unwrap();
        assert_eq!(de_serie, leer(&["--perfil", "publicacion"]).unwrap());
        assert_eq!(de_serie.perfil, Perfil::Publicacion);
        assert!(!de_serie.con_datos_de_uso);
        let otra = leer(&["--con-datos-de-uso", "--perfil", "desarrollo"]).unwrap();
        assert_eq!(otra.perfil, Perfil::Desarrollo);
        assert!(otra.con_datos_de_uso);
        for malas in [
            &["--perfil"][..],
            &["--perfil", "pruebas"],
            &["desarrollo"],
            &["--desarrollo"],
        ] {
            assert!(leer(malas).is_err(), "{malas:?}");
        }
    }

    #[test]
    fn los_pasos_van_en_orden() {
        for perfil in [Perfil::Publicacion, Perfil::Desarrollo] {
            let pasos = pasos(perfil);
            let sitio = |paso| pasos.iter().position(|p| *p == paso);
            // La interfaz necesita los WASM y el contenido, y lo último es medir lo que ha salido.
            assert!(sitio(Paso::Dependencias) < sitio(Paso::Wasm), "{perfil:?}");
            assert!(sitio(Paso::Wasm) < sitio(Paso::Contenido), "{perfil:?}");
            assert!(sitio(Paso::Contenido) < sitio(Paso::Interfaz), "{perfil:?}");
            assert_eq!(pasos.last(), Some(&Paso::Presupuesto), "{perfil:?}");
        }
        // Las licencias solo hacen falta para publicar, y se miran antes que nada.
        assert_eq!(pasos(Perfil::Publicacion)[0], Paso::Creditos);
        assert!(!pasos(Perfil::Desarrollo).contains(&Paso::Creditos));
    }

    #[test]
    fn las_cabeceras_se_sellan_una_vez() {
        let paquete = concat!(env!("CARGO_MANIFEST_DIR"), "/../app/package.json");
        let paquete = std::fs::read_to_string(paquete).unwrap();
        let paquete: serde_json::Value = serde_json::from_str(&paquete).unwrap();
        let guion = paquete["scripts"]["build"].as_str().unwrap();
        assert!(guion.contains("sellar-cabeceras.mjs"), "{guion}");
        assert_eq!(de_npm(Perfil::Publicacion), ["run", "build"]);
        assert!(!pasos(Perfil::Publicacion).contains(&Paso::Cabeceras));
        assert!(pasos(Perfil::Desarrollo).contains(&Paso::Cabeceras));
    }

    #[test]
    fn los_datos_de_uso_solo_van_si_se_piden() {
        let con = |argumentos: &[&str]| variables(leer(argumentos).unwrap());
        assert_eq!(
            con(&[]),
            [("PUBLIC_DATOS_USO", false), ("VITE_SERVICE_WORKER", false)]
        );
        assert_eq!(
            con(&["--perfil", "desarrollo"]),
            [("PUBLIC_DATOS_USO", false), ("VITE_SERVICE_WORKER", true)]
        );
        assert_eq!(
            con(&["--con-datos-de-uso"]),
            [("PUBLIC_DATOS_USO", true), ("VITE_SERVICE_WORKER", false)]
        );
    }
}
