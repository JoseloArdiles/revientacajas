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
/// Suma en `total_mensual` las ruedas de un mes: `?1` es el mes, y va de `?2` a `?3`, sin contar este
/// último día. Si el mes ya está sumado no hace nada, así que se puede repetir todos los días.
///
/// - `primera`: la primera vez que se ve el reto y sin pistas, que es lo que mide lo difícil que es.
/// - `tiempo`: de 15 en 15 segundos, hasta 300. Una mediana no se puede sumar; esto sí.
///
/// Cada rueda se abre en sus cuentas con `json_each`, y no con un `UNION ALL` por cuenta: D1 no admite más
/// de cinco.
pub const SUMAR_MES: &str = "INSERT INTO total_mensual (mes, reto, revision, tipo, nivel, clase, valor, cuenta) \
     WITH r AS ( \
       SELECT reto, datos ->> 'revision' AS revision, datos ->> 'tipo_reto' AS tipo, datos ->> 'nivel' AS nivel, \
         datos ->> 'resultado' AS resultado, datos ->> 'vez' AS vez, datos ->> 'pista' AS pista, \
         datos -> 'eleccion' AS eleccion, datos ->> 'malentendido' AS malentendido, datos ->> 'tiempo_s' AS tiempo \
       FROM hecho WHERE dia >= ?2 AND dia < ?3 AND tipo = 'rueda' \
         AND NOT EXISTS (SELECT 1 FROM total_mensual WHERE mes = ?1) \
     ) \
     SELECT ?1, reto, revision, min(tipo), min(nivel), c.key, c.value, count(*) \
     FROM r, json_each(json_object( \
       'resultado', resultado, \
       'primera', CASE WHEN vez = 1 AND pista = 0 THEN resultado END, \
       'pista', pista, \
       'eleccion', CASE WHEN resultado IN ('fallo', 'casi') THEN eleccion END, \
       'malentendido', malentendido, \
       'tiempo', CASE WHEN resultado <> 'no_lo_se' THEN min(tiempo / 15 * 15, 300) END \
     )) AS c \
     WHERE c.value IS NOT NULL \
     GROUP BY reto, revision, c.key, c.value";
/// Los meses completos hacia atrás que se intentan sumar: si el Cron falla unos días, o si esta tabla
/// llega más tarde que los datos, no se pierde ninguno. Son los que siguen enteros con 180 días.
pub const MESES_POR_SUMAR: u32 = 4;
/// Meses que se guardan los totales: tres años.
pub const MESES_DE_TOTALES: u32 = 36;
pub const RETENCION_TOTALES: &str = "DELETE FROM total_mensual WHERE mes < ?1";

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

/// El mes (`AAAA-MM`) de hace `atras` meses, contando desde el de un día (`AAAA-MM-DD`).
pub fn mes_de_hace(dia: &str, atras: u32) -> String {
    let mut cifras = dia.split('-').map(|n| n.parse::<u32>().unwrap_or(1));
    let (y, m) = (cifras.next().unwrap_or(1970), cifras.next().unwrap_or(1));
    let meses = (y * 12 + m - 1).saturating_sub(atras);
    format!("{:04}-{:02}", meses / 12, meses % 12 + 1)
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
    fn los_meses_hacia_atras() {
        assert_eq!(mes_de_hace("2027-11-01", 0), "2027-11");
        assert_eq!(mes_de_hace("2027-11-30", 1), "2027-10");
        assert_eq!(mes_de_hace("2027-02-10", 4), "2026-10");
        assert_eq!(mes_de_hace("2027-01-10", MESES_DE_TOTALES), "2024-01");
    }

    #[test]
    fn hasta_medianoche() {
        assert_eq!(segundos_hasta_medianoche(1_797_724_800_000), 86_400);
        assert_eq!(segundos_hasta_medianoche(1_797_724_800_000 + 86_399_500), 1);
    }
}
