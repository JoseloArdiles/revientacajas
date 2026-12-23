//! Las consultas a la base de los datos de uso, con el `wrangler` fijado del repositorio.
//!
//! - Solo se ejecutan las consultas guardadas en `servicios/datos/consultas/`. Lo único que se pone en
//!   ellas es un día o una versión, y los dos se comprueban antes.
//! - **El número de sesión no sale de la base**: en su lugar va el puesto entre las de su día. Con lo que
//!   se guarda en tu equipo no se puede buscar la sesión de nadie.
//! - La sesión de `wrangler` dura lo que dura la orden: deja en tu perfil un permiso para escribir en la
//!   base, y nadie más tiene que encontrárselo.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use datos_uso::metricas::Sesion;
use datos_uso::{Hecho, HechoEnSesion, dias};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::totales::Total;

const SESIONES_DEL_DIA: &str =
    include_str!("../../../servicios/datos/consultas/sesiones-del-dia.sql");
const HECHOS_DEL_DIA: &str = include_str!("../../../servicios/datos/consultas/hechos-del-dia.sql");
const RETENCION: &str = include_str!("../../../servicios/datos/consultas/retencion.sql");
const VOLUMEN: &str = include_str!("../../../servicios/datos/consultas/volumen.sql");
const TOTALES: &str = include_str!("../../../servicios/datos/consultas/totales.sql");
const PURGAR_CONTAR: &str = include_str!("../../../servicios/datos/consultas/purgar-contar.sql");
const PURGAR: &str = include_str!("../../../servicios/datos/consultas/purgar.sql");

/// Los días que se piden en cada llamada: una por día tardaría minutos.
const DIAS_POR_LLAMADA: usize = 7;
/// Los permisos justos: saber qué cuenta es y llegar a D1. No hay uno de solo lectura para D1.
const PERMISOS: [&str; 3] = ["account:read", "user:read", "d1:write"];
/// Con esta variable no hace falta iniciar sesión.
const PERMISO_DE_ENTORNO: &str = "CLOUDFLARE_API_TOKEN";

pub struct Base {
    repo: PathBuf,
    /// La carpeta de una base local, para probar. Sin ella, la de verdad.
    local: Option<PathBuf>,
}

/// Lo que ha salido de la base.
#[derive(Debug, Default)]
pub struct Sacado {
    pub sesiones: Vec<Sesion>,
    /// Filas que este `xtask` no entiende: son de otra versión del catálogo.
    pub ilegibles: usize,
}

#[derive(Debug, Deserialize)]
struct FilaSesion {
    orden: u32,
    plataforma: Value,
    juego: Value,
    inicio: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FilaHecho {
    orden: u32,
    n: u32,
    t: Value,
    tipo: String,
    datos: String,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct Retencion {
    pub hechos: u32,
    pub sesiones: u32,
    pub primer_dia: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct Volumen {
    pub dia: String,
    pub filas: u32,
    pub sesiones: u32,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct PorPurgar {
    pub sesiones: u32,
    pub hechos: u32,
}

impl Base {
    pub fn nueva(repo: &Path, local: Option<PathBuf>) -> Base {
        Base {
            repo: repo.to_path_buf(),
            local,
        }
    }

    pub fn es_local(&self) -> bool {
        self.local.is_some()
    }

    /// Hace algo con la sesión de `wrangler` abierta y la cierra al acabar, también si falla.
    pub fn con_sesion<T>(&self, hacer: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        let ya_hay = std::env::var_os(PERMISO_DE_ENTORNO).is_some_and(|v| !v.is_empty());
        if self.es_local() || ya_hay {
            return hacer();
        }
        let mut entrar = vec!["login", "--scopes"];
        entrar.extend(PERMISOS);
        self.a_la_vista(&entrar)?;
        let hecho = hacer();
        let cerrada = self.a_la_vista(&["logout"]);
        let hecho = hecho?;
        cerrada.map_err(|e| {
            format!("{e}\nLa sesión de Cloudflare sigue abierta: ciérrala con `wrangler logout`")
        })?;
        Ok(hecho)
    }

    /// Las sesiones que llegaron esos días, con sus hechos.
    pub fn sesiones(&self, dias: &[String]) -> Result<Sacado, String> {
        let mut sacado = Sacado::default();
        for tanda in dias.chunks(DIAS_POR_LLAMADA) {
            let consultas = tanda
                .iter()
                .flat_map(|dia| [SESIONES_DEL_DIA, HECHOS_DEL_DIA].map(|sql| (sql, dia)))
                .map(|(sql, dia)| rellenar(sql, dia, None))
                .collect::<Result<Vec<_>, _>>()?;
            let mut resultados = self.preguntar(&consultas)?.into_iter();
            for _ in tanda {
                let (Some(sesiones), Some(hechos)) = (resultados.next(), resultados.next()) else {
                    return Err(
                        "la base ha contestado a menos preguntas de las que se le han hecho".into(),
                    );
                };
                juntar(sesiones, hechos, &mut sacado)?;
            }
        }
        Ok(sacado)
    }

    /// Lo que queda de antes de ese día.
    pub fn retencion(&self, dia: &str) -> Result<Retencion, String> {
        self.una_fila(RETENCION, dia, None)
    }

    pub fn volumen(&self, desde: &str) -> Result<Vec<Volumen>, String> {
        self.filas(VOLUMEN, desde)
    }

    pub fn totales(&self, desde: &str) -> Result<Vec<Total>, String> {
        self.filas(TOTALES, desde)
    }

    pub fn por_purgar(&self, dia: &str, juego: Option<&str>) -> Result<PorPurgar, String> {
        self.una_fila(PURGAR_CONTAR, dia, Some(juego.unwrap_or("%")))
    }

    pub fn purgar(&self, dia: &str, juego: Option<&str>) -> Result<(), String> {
        let sql = rellenar(PURGAR, dia, Some(juego.unwrap_or("%")))?;
        self.preguntar(&[sql]).map(|_| ())
    }

    fn filas<T: DeserializeOwned>(&self, sql: &str, dia: &str) -> Result<Vec<T>, String> {
        let resultados = self.preguntar(&[rellenar(sql, dia, None)?])?;
        let filas = resultados.into_iter().next().unwrap_or_default();
        leer_filas(filas)
    }

    fn una_fila<T: DeserializeOwned>(
        &self,
        sql: &str,
        dia: &str,
        juego: Option<&str>,
    ) -> Result<T, String> {
        let resultados = self.preguntar(&[rellenar(sql, dia, juego)?])?;
        let filas = resultados.into_iter().next().unwrap_or_default();
        let fila = leer_filas(filas)?.into_iter().next();
        fila.ok_or_else(|| "la base no ha contestado".into())
    }

    /// Ejecuta unas consultas y devuelve las filas de cada una.
    fn preguntar(&self, consultas: &[String]) -> Result<Vec<Vec<Value>>, String> {
        let config = match self.local {
            Some(_) => "servicios/datos/pruebas/wrangler.pruebas.jsonc",
            None => "deploy/cloudflare/datos/wrangler.jsonc",
        };
        let mut orden = self.wrangler();
        orden
            .args(["d1", "execute", "DATOS", "--json", "--yes", "--config"])
            .arg(self.repo.join(config));
        match &self.local {
            Some(carpeta) => orden.args(["--local", "--persist-to"]).arg(carpeta),
            None => orden.arg("--remote"),
        };
        let salida = orden
            .args(["--command", &consultas.join(" ")])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("no se ha podido ejecutar `node`: {e}"))?;
        let texto = String::from_utf8_lossy(&salida.stdout);
        if !salida.status.success() {
            let error = String::from_utf8_lossy(&salida.stderr);
            return Err(format!("wrangler ha fallado:\n{texto}\n{error}"));
        }
        leer_respuesta(&texto)
    }

    /// Una orden que habla contigo: entrar abre el navegador.
    fn a_la_vista(&self, argumentos: &[&str]) -> Result<(), String> {
        let estado = self
            .wrangler()
            .args(argumentos)
            .status()
            .map_err(|e| format!("no se ha podido ejecutar `node`: {e}"))?;
        match estado.success() {
            true => Ok(()),
            false => Err(format!("`wrangler {}` ha fallado", argumentos[0])),
        }
    }

    fn wrangler(&self) -> Command {
        let mut orden = Command::new("node");
        orden
            .arg(
                self.repo
                    .join("deploy/cloudflare/node_modules/wrangler/bin/wrangler.js"),
            )
            .current_dir(&self.repo)
            .env("WRANGLER_SEND_METRICS", "false");
        orden
    }
}

/// Pone el día y la versión en una consulta guardada. Los dos se comprueban: es lo único que cambia.
fn rellenar(sql: &str, dia: &str, juego: Option<&str>) -> Result<String, String> {
    if dias::numero(dia).is_none() {
        return Err(format!("«{dia}» no es un día: escríbelo como 2027-06-15"));
    }
    if let Some(juego) = juego.filter(|j| *j != "%")
        && datos_uso::ids::VersionJuego::nuevo(juego).is_err()
    {
        return Err(format!(
            "«{juego}» no es una versión del juego: escríbela como 0.1.0"
        ));
    }
    // Sin comentarios: van todas en una línea de órdenes.
    let limpio: Vec<&str> = sql
        .lines()
        .filter(|l| !l.trim_start().starts_with("--"))
        .map(str::trim)
        .collect();
    let limpio = limpio.join(" ").replace("{dia}", dia);
    Ok(limpio
        .replace("{juego}", juego.unwrap_or("%"))
        .trim()
        .to_string())
}

/// Lee lo que escribe `wrangler d1 execute --json`: una lista con un resultado por sentencia.
fn leer_respuesta(texto: &str) -> Result<Vec<Vec<Value>>, String> {
    #[derive(Deserialize)]
    struct Resultado {
        #[serde(default)]
        results: Vec<Value>,
        success: bool,
    }
    // Delante puede ir algún aviso.
    let desde = texto.find('[').unwrap_or(0);
    let resultados: Vec<Resultado> = serde_json::from_str(&texto[desde..])
        .map_err(|e| format!("no se entiende lo que contesta wrangler: {e}\n{texto}"))?;
    if resultados.iter().any(|r| !r.success) {
        return Err("la base ha rechazado una consulta".into());
    }
    Ok(resultados.into_iter().map(|r| r.results).collect())
}

fn leer_filas<T: DeserializeOwned>(filas: Vec<Value>) -> Result<Vec<T>, String> {
    filas
        .into_iter()
        .map(|f| serde_json::from_value(f).map_err(|e| format!("una fila rara: {e}")))
        .collect()
}

/// Une las sesiones de un día con sus hechos.
fn juntar(sesiones: Vec<Value>, hechos: Vec<Value>, sacado: &mut Sacado) -> Result<(), String> {
    let sesiones: Vec<FilaSesion> = leer_filas(sesiones)?;
    let mut hechos = leer_filas::<FilaHecho>(hechos)?.into_iter().peekable();
    for fila in sesiones {
        let mut suyos = Vec::new();
        while let Some(hecho) = hechos.next_if(|h| h.orden == fila.orden) {
            let leido = Hecho::de_fila(&hecho.tipo, &hecho.datos);
            match (leido, serde_json::from_value(hecho.t)) {
                (Ok(leido), Ok(t)) => suyos.push(HechoEnSesion {
                    n: hecho.n,
                    t,
                    hecho: leido,
                }),
                _ => sacado.ilegibles += 1,
            }
        }
        let plataforma = serde_json::from_value(fila.plataforma);
        let juego = serde_json::from_value(fila.juego);
        let inicio = fila.inicio.map(|i| serde_json::from_str(&i)).transpose();
        match (plataforma, juego, inicio) {
            (Ok(plataforma), Ok(juego), Ok(inicio)) => sacado.sesiones.push(Sesion {
                plataforma,
                juego,
                inicio,
                hechos: suyos,
            }),
            _ => sacado.ilegibles += 1 + suyos.len(),
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use datos_uso::ejemplo::lote_de_100;
    use serde_json::json;

    #[test]
    fn solo_se_consulta_y_siempre_por_dias() {
        let consultas = [
            SESIONES_DEL_DIA,
            HECHOS_DEL_DIA,
            RETENCION,
            VOLUMEN,
            TOTALES,
            PURGAR_CONTAR,
        ];
        for sql in consultas {
            let sql = rellenar(sql, "2027-06-15", None).unwrap();
            assert!(sql.starts_with("SELECT ") && sql.ends_with(';'), "{sql}");
            assert_eq!(sql.matches(';').count(), 1, "{sql}");
            assert!(sql.contains("'2027-06-15'") && !sql.contains('{'), "{sql}");
            // Ni el número de una sesión ni nada con lo que buscarla.
            let columnas = sql[..sql.find(" FROM ").unwrap()].replace("(ORDER BY id)", "");
            let mut palabras = columnas.split(|c: char| !c.is_alphanumeric());
            assert!(!palabras.any(|p| p == "id" || p == "sesion"), "{sql}");
        }
        let purgar = rellenar(PURGAR, "2027-06-15", Some("0.1.0")).unwrap();
        assert_eq!(purgar.matches("WHERE dia = '2027-06-15'").count(), 3);
        assert_eq!(purgar.matches("LIKE '0.1.0'").count(), 2);
    }

    #[test]
    fn nada_raro_entra_en_una_consulta() {
        for dia in ["", "ayer", "2027-06-15' OR '1'='1", "2027-02-30"] {
            assert!(rellenar(PURGAR, dia, None).is_err(), "{dia}");
        }
        for juego in ["", "%%", "0.1", "0.1.0'; DROP TABLE hecho; --"] {
            assert!(
                rellenar(PURGAR, "2027-06-15", Some(juego)).is_err(),
                "{juego}"
            );
        }
    }

    /// Lo que se guardó de un lote vuelve a ser lo mismo.
    #[test]
    fn las_filas_vuelven_a_ser_hechos() {
        let lote = lote_de_100();
        let Hecho::Inicio(inicio) = &lote.hechos[0].hecho else {
            unreachable!("el primero es el inicio");
        };
        let sesiones = vec![
            json!({"orden": 1, "plataforma": "web", "juego": "0.1.0", "inicio": null}),
            json!({
                "orden": 2,
                "plataforma": lote.plataforma,
                "juego": lote.juego,
                "inicio": serde_json::to_string(inicio).unwrap(),
            }),
        ];
        let mut hechos: Vec<Value> = lote.hechos[1..]
            .iter()
            .map(|h| json!({"orden": 2, "n": h.n, "t": h.t, "tipo": h.hecho.nombre(), "datos": h.hecho.datos_json()}))
            .collect();
        hechos
            .push(json!({"orden": 2, "n": 200, "t": 10, "tipo": "de_otra_version", "datos": "{}"}));
        let mut sacado = Sacado::default();
        juntar(sesiones, hechos, &mut sacado).unwrap();
        assert_eq!((sacado.sesiones.len(), sacado.ilegibles), (2, 1));
        assert!(sacado.sesiones[0].hechos.is_empty());
        assert_eq!(sacado.sesiones[1].inicio.as_ref(), Some(inicio));
        assert_eq!(sacado.sesiones[1].hechos, lote.hechos[1..]);
    }

    #[test]
    fn lo_que_contesta_wrangler() {
        let bien = r#"aviso
[{"results": [{"a": 1}], "success": true, "meta": {}}, {"success": true}]"#;
        let filas = leer_respuesta(bien).unwrap();
        assert_eq!(filas, [vec![json!({"a": 1})], vec![]]);
        assert!(leer_respuesta(r#"[{"results": [], "success": false}]"#).is_err());
        assert!(leer_respuesta("nada").is_err());
    }
}
