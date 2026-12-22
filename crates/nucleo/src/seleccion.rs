//! Qué variante de una ranura sale esta vez (plan maestro 3.3.1; sistemas §4.6).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::azar::Azar;
use crate::contenido::{Ranura, RetoId};

/// Un reto respondido hace menos días que estos se evita, si hay otro.
const DIAS_SIN_REPETIR: u32 = 14;

/// Lo que se recuerda de un reto ya respondido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct HistorialReto {
    pub veces: u32,
    pub ultimo_dia: u32,
}

/// Elige la variante. `vistas` son las que ya han salido en esta rueda, de la más antigua a la más
/// reciente; la última es la que se acaba de fallar.
///
/// El orden de preferencia: nunca la misma pregunta dos veces seguidas (salvo que no haya otra),
/// mejor una sin ver en esta caja, si no la vista hace más tiempo, mejor una de otro tipo y mejor una
/// no respondida en 14 días. Lo que quede empatado lo decide la semilla. Los malentendidos y el ajuste
/// automático llegan con NR08.
///
/// `otro_tipo` dice si una variante se responde de otra manera que la que se acaba de fallar.
pub(crate) fn elegir_variante(
    ranura: &Ranura,
    vistas: &[RetoId],
    historial: &BTreeMap<RetoId, HistorialReto>,
    otro_tipo: impl Fn(&RetoId) -> bool,
    hoy: u32,
    azar: &mut Azar,
) -> RetoId {
    let mut candidatas: Vec<&RetoId> = ranura.variantes.iter().collect();
    preferir(&mut candidatas, |v| Some(*v) != vistas.last());
    preferir(&mut candidatas, |v| !vistas.contains(v));
    // Si todas las que quedan ya han salido, la primera de `vistas` es la menos reciente.
    let menos_reciente = vistas.iter().find(|v| candidatas.contains(v));
    preferir(&mut candidatas, |v| Some(*v) == menos_reciente);
    preferir(&mut candidatas, |v| otro_tipo(v));
    preferir(&mut candidatas, |v| {
        historial
            .get(*v)
            .is_none_or(|h| hoy.saturating_sub(h.ultimo_dia) >= DIAS_SIN_REPETIR)
    });
    (*azar.elegir(&candidatas)).clone()
}

/// Se queda con las que cumplen, pero solo si hay alguna: así nunca deja la lista vacía.
fn preferir<T>(candidatas: &mut Vec<T>, cumple: impl Fn(&T) -> bool) {
    if candidatas.iter().any(&cumple) {
        candidatas.retain(cumple);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::{ConceptoId, Nivel};

    fn ids(nombres: &[&str]) -> Vec<RetoId> {
        nombres.iter().map(|n| RetoId((*n).into())).collect()
    }

    fn ranura(variantes: &[&str]) -> Ranura {
        Ranura {
            concepto: ConceptoId("C00.1".into()),
            nivel: Nivel::N1,
            variantes: ids(variantes),
        }
    }

    /// Las variantes que pueden salir de `{a, b, c}`, probando muchas semillas.
    fn posibles(vistas: &[&str], respondidas: &[(&str, u32)], hoy: u32) -> Vec<String> {
        let ranura = ranura(&["a", "b", "c"]);
        let historial = respondidas
            .iter()
            .map(|(id, dia)| {
                let datos = HistorialReto {
                    veces: 1,
                    ultimo_dia: *dia,
                };
                (RetoId((*id).into()), datos)
            })
            .collect();
        let mut salen: Vec<String> = (0..60)
            .map(|semilla| {
                let mut azar = Azar::desde_semilla(semilla);
                // «c» es de otro tipo que las demás, pero solo importa si se ha fallado alguna.
                let otro_tipo = |v: &RetoId| !vistas.is_empty() && v.0 == "c";
                elegir_variante(&ranura, &ids(vistas), &historial, otro_tipo, hoy, &mut azar).0
            })
            .collect();
        salen.sort();
        salen.dedup();
        salen
    }

    #[test]
    fn al_empezar_puede_salir_cualquiera() {
        assert_eq!(posibles(&[], &[], 0), ["a", "b", "c"]);
    }

    #[test]
    fn tras_un_fallo_sale_otra_sin_ver_y_mejor_de_otro_tipo() {
        assert_eq!(posibles(&["a"], &[], 0), ["c"]);
        assert_eq!(posibles(&["a", "c"], &[], 0), ["b"]);
        assert_eq!(posibles(&["c"], &[], 0), ["a", "b"]);
    }

    #[test]
    fn si_estan_todas_vistas_sale_la_menos_reciente() {
        assert_eq!(posibles(&["b", "c", "a"], &[], 0), ["b"]);
    }

    #[test]
    fn evita_las_respondidas_hace_menos_de_14_dias() {
        assert_eq!(posibles(&[], &[("a", 10), ("b", 1)], 15), ["b", "c"]);
        // Si todas son recientes, no se queda sin ninguna.
        let todas = [("a", 10), ("b", 11), ("c", 12)];
        assert_eq!(posibles(&[], &todas, 15), ["a", "b", "c"]);
    }

    #[test]
    fn con_una_sola_variante_se_repite() {
        let ranura = ranura(&["a"]);
        let mut azar = Azar::desde_semilla(0);
        let vistas = ids(&["a"]);
        let elegida = elegir_variante(&ranura, &vistas, &BTreeMap::new(), |_| false, 0, &mut azar);
        assert_eq!(elegida.0, "a");
    }
}
