//! El SQL del Worker, sin nada de Cloudflare: se puede probar en nativo.
//!
//! Las inserciones van en bloque (varias filas por sentencia). D1 admite 100 parámetros por
//! sentencia [verificado en los límites de D1]; el día y la sesión son los mismos para todo el lote
//! (`?1` y `?2`) y cada hecho solo necesita dos más: el reto y el JSON de `datos`. `n`, `t` y `tipo`
//! van escritos en la sentencia porque sus tipos solo admiten cifras (`u32`) o un nombre de una lista
//! cerrada (`&'static str`): nada de lo recibido llega al SQL sin parámetro. Con 49 hechos por
//! sentencia, un lote de 100 hechos son 3 sentencias.

use datos_uso::{Hecho, HechoEnSesion};

/// Parámetros por sentencia, como mucho (límite de D1).
pub const MAX_PARAMETROS: usize = 100;
/// Hechos por sentencia de inserción: `?1` (día) y `?2` (sesión) más dos por hecho.
pub const HECHOS_POR_SENTENCIA: usize = (MAX_PARAMETROS - 2) / 2;
/// Días que se guardan los hechos (regla 7 del Worker).
pub const DIAS_RETENCION: i64 = 180;
/// Días que se guarda el contador diario `cupo`.
pub const DIAS_CUPO: i64 = 7;
/// Tope diario de la cuenta (regla 9 del Worker).
pub const CUPO_FILAS: i64 = 20_000;
pub const CUPO_SESIONES: i64 = 500;
/// Tamaño de la base a partir del cual no se aceptan lotes nuevos (regla 9).
pub const TOPE_BYTES_BASE: u64 = 400 * 1000 * 1000;

/// El estado de la sesión y del cupo del día, en una sola lectura (dos filas como mucho).
pub const LEER_ESTADO: &str = "SELECT s.dia AS dia, s.lotes AS lotes, c.filas AS filas, c.sesiones AS sesiones \
     FROM (SELECT ?1 AS id, ?2 AS hoy) AS p \
     LEFT JOIN sesion AS s ON s.id = p.id \
     LEFT JOIN cupo AS c ON c.dia = p.hoy";

/// Crea la sesión o suma un lote; el `inicio` se guarda la primera vez que llega.
pub const GUARDAR_SESION: &str = "INSERT INTO sesion (id, dia, esquema, consentimiento, plataforma, juego, contenido, inicio, lotes) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1) \
     ON CONFLICT (id) DO UPDATE SET lotes = lotes + 1, inicio = COALESCE(sesion.inicio, excluded.inicio)";

/// Suma filas y sesiones nuevas al cupo del día.
pub const SUMAR_CUPO: &str = "INSERT INTO cupo (dia, filas, sesiones) VALUES (?1, ?2, ?3) \
     ON CONFLICT (dia) DO UPDATE SET filas = filas + excluded.filas, sesiones = sesiones + excluded.sesiones";

/// Borrado, paso 1: el día de cada sesión (solo lee esas filas, por su clave).
pub fn buscar_sesiones(cuantas: usize) -> String {
    format!(
        "SELECT id, dia FROM sesion WHERE id IN ({})",
        marcadores(1, cuantas)
    )
}

/// Borrado, paso 2: los hechos de una sesión, por el prefijo de la clave (`dia`, `sesion`).
pub const BORRAR_HECHOS_DE_SESION: &str = "DELETE FROM hecho WHERE dia = ?1 AND sesion = ?2";

/// Borrado, paso 2: las filas de sesión.
pub fn borrar_sesiones(cuantas: usize) -> String {
    format!(
        "DELETE FROM sesion WHERE id IN ({})",
        marcadores(1, cuantas)
    )
}

/// Retención (Cron diario): hechos y sesiones de antes del día límite. D1 rechaza una sentencia con
/// más parámetros de los que usa: cada una lleva solo el suyo.
pub const RETENCION: [&str; 2] = [
    "DELETE FROM hecho WHERE dia < ?1",
    "DELETE FROM sesion WHERE dia < ?1",
];
/// Retención del contador diario: los días de antes del límite del cupo.
pub const RETENCION_CUPO: &str = "DELETE FROM cupo WHERE dia < ?1";

fn marcadores(desde: usize, cuantos: usize) -> String {
    (desde..desde + cuantos)
        .map(|i| format!("?{i}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Una sentencia de inserción de hechos y sus parámetros a partir de `?3` (reto y datos de cada
/// hecho, en orden). `?1` es el día y `?2` la sesión.
pub struct Insercion {
    pub sql: String,
    pub parametros: Vec<Option<String>>,
}

/// Los hechos que van a la tabla `hecho`: todos menos H01 `inicio`, que va en la fila de la sesión.
pub fn hechos_a_guardar(hechos: &[HechoEnSesion]) -> Vec<&HechoEnSesion> {
    hechos
        .iter()
        .filter(|h| !matches!(h.hecho, Hecho::Inicio(_)))
        .collect()
}

/// Las sentencias de inserción, de [`HECHOS_POR_SENTENCIA`] hechos cada una.
pub fn insertar_hechos(hechos: &[&HechoEnSesion]) -> Vec<Insercion> {
    hechos
        .chunks(HECHOS_POR_SENTENCIA)
        .map(|trozo| {
            let mut sql = String::from(
                "INSERT OR IGNORE INTO hecho (dia, sesion, n, t, tipo, reto, datos) VALUES ",
            );
            let mut parametros = Vec::with_capacity(trozo.len() * 2);
            for (i, h) in trozo.iter().enumerate() {
                let p = 3 + 2 * i;
                if i > 0 {
                    sql.push_str(", ");
                }
                // n y t son u32; el tipo es un &'static str de una lista cerrada.
                sql.push_str(&format!(
                    "(?1, ?2, {}, {}, '{}', ?{}, ?{})",
                    h.n,
                    h.t.valor(),
                    h.hecho.nombre(),
                    p,
                    p + 1
                ));
                parametros.push(h.hecho.reto().map(|r| r.como_str().to_owned()));
                parametros.push(Some(h.hecho.datos_json()));
            }
            Insercion { sql, parametros }
        })
        .collect()
}

/// El día UTC (`AAAA-MM-DD`) de un instante en milisegundos desde 1970 (algoritmo de los días
/// civiles de Howard Hinnant). Sin `chrono`: el Worker solo necesita esto.
pub fn dia_utc(milisegundos: i64) -> String {
    let dias = milisegundos.div_euclid(86_400_000);
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Segundos hasta las 00:00 UTC siguientes (para `Retry-After` cuando se agota el cupo del día).
pub fn segundos_hasta_medianoche(milisegundos: i64) -> i64 {
    let dia = 86_400_000;
    ((milisegundos.div_euclid(dia) + 1) * dia - milisegundos + 999) / 1000
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use datos_uso::ejemplo::lote_de_100;

    #[test]
    fn un_lote_de_100_son_3_sentencias_dentro_del_limite() {
        let lote = lote_de_100();
        let hechos = hechos_a_guardar(&lote.hechos);
        assert_eq!(hechos.len(), 99, "el inicio va en la sesión");
        let sentencias = insertar_hechos(&hechos);
        assert_eq!(sentencias.len(), 3);
        for s in &sentencias {
            assert!(2 + s.parametros.len() <= MAX_PARAMETROS);
            let mayor = (3..=2 + s.parametros.len()).max().unwrap();
            assert!(
                s.sql.contains(&format!("?{mayor})"))
                    && !s.sql.contains(&format!("?{}", mayor + 1))
            );
        }
    }

    #[test]
    fn nada_recibido_va_en_el_sql_sin_parametro() {
        let lote = lote_de_100();
        let hechos = hechos_a_guardar(&lote.hechos);
        for s in insertar_hechos(&hechos) {
            // Fuera de los marcadores, el SQL solo tiene cifras, nombres de hechos y puntuación.
            let sin_marcadores: String = s
                .sql
                .split("?")
                .map(|t| t.trim_start_matches(|c: char| c.is_ascii_digit()))
                .collect();
            assert!(!sin_marcadores.contains(lote.sesion.como_str()));
            assert!(!sin_marcadores.contains('{'), "ningún JSON en el SQL");
            for h in &hechos {
                if let Some(reto) = h.hecho.reto() {
                    assert!(!sin_marcadores.contains(reto.como_str()));
                }
            }
        }
    }

    #[test]
    fn dias_utc() {
        assert_eq!(dia_utc(0), "1970-01-01");
        assert_eq!(dia_utc(1_797_724_800_000), "2026-12-20");
        assert_eq!(dia_utc(951_782_400_000), "2000-02-29");
        assert_eq!(dia_utc(-1), "1969-12-31");
        assert_eq!(segundos_hasta_medianoche(1_797_724_800_000), 86_400);
        assert_eq!(segundos_hasta_medianoche(1_797_724_800_000 + 86_399_500), 1);
    }
}
