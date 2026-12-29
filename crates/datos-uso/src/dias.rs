//! Los días de los datos de uso: `AAAA-MM-DD`, siempre en UTC.
//!
//! Cada dato lleva el día en que llegó y nada más preciso. Contar días es lo único que hace falta, así
//! que no se trae ninguna librería de fechas. Las cuentas son las de los días civiles de Howard Hinnant.

/// El día de un instante, en milisegundos desde 1970.
pub fn dia_utc(milisegundos: i64) -> String {
    dia(milisegundos.div_euclid(86_400_000))
}

/// El día número `dias` desde el 1 de enero de 1970, que es el 0.
pub fn dia(dias: i64) -> String {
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

/// Lo contrario de [`dia`]: qué número tiene un día. `None` si no es un día del calendario escrito como
/// `AAAA-MM-DD`, así que también sirve para comprobar lo que alguien teclea.
pub fn numero(texto: &str) -> Option<i64> {
    let (y, resto) = texto.split_once('-')?;
    let (m, d) = resto.split_once('-')?;
    let cifras = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if (y.len(), m.len(), d.len()) != (4, 2, 2) || !cifras(y) || !cifras(m) || !cifras(d) {
        return None;
    }
    let (y, m, d): (i64, i64, i64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146_097 + doe - 719_468;
    // El 30 de febrero da otro día al volver.
    (dia(dias) == texto).then_some(dias)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn de_ida_y_de_vuelta() {
        assert_eq!(dia_utc(0), "1970-01-01");
        assert_eq!(dia_utc(1_797_724_800_000), "2026-12-20");
        assert_eq!(dia_utc(951_782_400_000), "2000-02-29");
        assert_eq!(dia_utc(-1), "1969-12-31");
        for dias in (-800..40_000).step_by(37) {
            assert_eq!(numero(&dia(dias)), Some(dias));
        }
    }

    #[test]
    fn lo_que_no_es_un_dia() {
        let malos = [
            "",
            "2026-02-30",
            "2026-13-01",
            "2026-00-10",
            "26-01-01",
            "2026-1-1",
            "2026-01-01'",
            "+026-01-01",
            "2026/01/01",
        ];
        for malo in malos {
            assert_eq!(numero(malo), None, "{malo}");
        }
    }
}
