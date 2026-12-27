//! Qué pregunta sale esta vez en una rueda (plan maestro 3.3.1; sistemas §4.6).
//!
//! No se busca la pregunta perfecta: se va reduciendo la lista, de la preferencia más importante a
//! la menos. Una que no cumple nadie no cuenta, y así siempre sale alguna.
//!
//! **Rust que se ve aquí:** cada preferencia es un *closure* que se pasa a `preferir`, y `retain`
//! se queda con las que lo cumplen (parada 15).

use crate::mapa::Mapa;

use serde::Serialize;

use crate::azar::Azar;
use crate::contenido::{Nivel, Reto, RetoId, TipoReto};

/// Un reto respondido hace menos días que estos se evita, si hay otro.
const DIAS_SIN_REPETIR: u32 = 14;

/// Lo que se recuerda de un reto ya respondido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct HistorialReto {
    pub veces: u32,
    pub ultimo_dia: u32,
}
json::campos! { HistorialReto { veces, ultimo_dia } }

/// Lo que se busca en la pregunta siguiente.
pub(crate) struct Busqueda<'a> {
    /// Las que ya han salido en esta rueda, de la más antigua a la más reciente.
    pub vistas: &'a [RetoId],
    /// Mejor de otro tipo que este: el de la que se acaba de fallar o el último de esa llave.
    pub otro_tipo_que: Option<TipoReto>,
    /// Después de un refuerzo de Reme, una de completar.
    pub de_completar: bool,
    pub nivel: Nivel,
    /// Los retos que ponen a prueba una idea que hay que revisar.
    pub contraste: &'a [&'a RetoId],
    pub historial: &'a Mapa<RetoId, HistorialReto>,
    pub hoy: u32,
}

/// Elige la variante. `None` solo si no hay ninguna candidata.
///
/// El orden de preferencia: nunca la misma pregunta dos veces seguidas (salvo que no haya otra),
/// mejor una sin ver en esta rueda, si no la vista hace más tiempo, mejor una de otro tipo, mejor una
/// no respondida en 14 días, mejor una que trate una idea a revisar y mejor una del nivel que se
/// busca. Lo que quede empatado lo decide la semilla.
pub(crate) fn elegir_variante(
    mut candidatas: Vec<&Reto>,
    busqueda: &Busqueda,
    azar: &mut Azar,
) -> Option<RetoId> {
    if candidatas.is_empty() {
        return None;
    }
    let vistas = busqueda.vistas;
    preferir(&mut candidatas, |r| Some(&r.id) != vistas.last());
    preferir(&mut candidatas, |r| !vistas.contains(&r.id));
    // Si todas las que quedan ya han salido, la primera de `vistas` es la menos reciente.
    let menos_reciente = vistas
        .iter()
        .find(|v| candidatas.iter().any(|r| r.id == **v));
    preferir(&mut candidatas, |r| Some(&r.id) == menos_reciente);
    if busqueda.de_completar {
        let de_completar = [TipoReto::RellenarHueco, TipoReto::OrdenarLineas];
        preferir(&mut candidatas, |r| de_completar.contains(&r.cuerpo.tipo()));
    }
    preferir(&mut candidatas, |r| {
        Some(r.cuerpo.tipo()) != busqueda.otro_tipo_que
    });
    preferir(&mut candidatas, |r| {
        busqueda
            .historial
            .get(&r.id)
            .is_none_or(|h| busqueda.hoy.saturating_sub(h.ultimo_dia) >= DIAS_SIN_REPETIR)
    });
    preferir(&mut candidatas, |r| busqueda.contraste.contains(&&r.id));
    preferir(&mut candidatas, |r| r.nivel == busqueda.nivel);
    Some(azar.elegir(&candidatas).id.clone())
}

/// Se queda con las que cumplen, pero solo si hay alguna: así nunca deja la lista vacía.
pub(crate) fn preferir<T>(candidatas: &mut Vec<T>, cumple: impl Fn(&T) -> bool) {
    if candidatas.iter().any(&cumple) {
        candidatas.retain(cumple);
    }
}

#[cfg(test)]
mod pruebas {
    use std::collections::BTreeSet;

    use super::*;
    use crate::contenido::{Cuerpo, Personaje};

    fn reto(id: &str, tipo: TipoReto, nivel: Nivel) -> Reto {
        let cuerpo = match tipo {
            TipoReto::Senalar => Cuerpo::Senalar {
                pregunta: String::new(),
                lineas: Vec::new(),
            },
            _ => Cuerpo::OpcionMultiple {
                varias: false,
                orden_fijo: false,
                opciones: Vec::new(),
            },
        };
        Reto {
            id: RetoId(id.into()),
            titulo: String::new(),
            nivel,
            conceptos: Vec::new(),
            plataformas: Vec::new(),
            revision: 1,
            personaje: Personaje::Reme,
            etiquetas: Vec::new(),
            enunciado: String::new(),
            enunciado_facil: None,
            codigo: None,
            archivos: Vec::new(),
            ensayo: None,
            dictamen: None,
            avisos: Vec::new(),
            pistas: Vec::new(),
            porque: Vec::new(),
            explicacion: String::new(),
            explicacion_facil: None,
            libro: String::new(),
            guion: None,
            cuerpo,
        }
    }

    /// `a` y `b` son de elegir y `c`, de señalar. Todas N1.
    fn abc() -> Vec<Reto> {
        use TipoReto::*;
        [("a", OpcionMultiple), ("b", OpcionMultiple), ("c", Senalar)]
            .map(|(id, tipo)| reto(id, tipo, Nivel::N1))
            .to_vec()
    }

    const SIN_HISTORIAL: &Mapa<RetoId, HistorialReto> = &Mapa::new();
    const CUALQUIERA: Busqueda = Busqueda {
        vistas: &[],
        otro_tipo_que: None,
        de_completar: false,
        nivel: Nivel::N1,
        contraste: &[],
        historial: SIN_HISTORIAL,
        hoy: 15,
    };

    /// Las que pueden salir, probando muchas semillas.
    fn salen(retos: &[Reto], busqueda: &Busqueda) -> String {
        let salen: BTreeSet<String> = (0..60)
            .map(|semilla| {
                let mut azar = Azar::desde_semilla(semilla);
                let sale = elegir_variante(retos.iter().collect(), busqueda, &mut azar);
                sale.unwrap().0
            })
            .collect();
        salen.into_iter().collect()
    }

    fn id(id: &str) -> RetoId {
        RetoId(id.into())
    }

    /// Las que pueden salir de `a`, `b` y `c` después de fallar la última de `vistas`.
    fn tras(vistas: &[&str]) -> String {
        let retos = abc();
        let vistas: Vec<RetoId> = vistas.iter().map(|v| id(v)).collect();
        let ultima = retos.iter().find(|r| Some(&r.id) == vistas.last());
        let busqueda = Busqueda {
            vistas: &vistas,
            otro_tipo_que: ultima.map(|r| r.cuerpo.tipo()),
            ..CUALQUIERA
        };
        salen(&retos, &busqueda)
    }

    #[test]
    fn al_empezar_puede_salir_cualquiera() {
        assert_eq!(tras(&[]), "abc");
    }

    #[test]
    fn tras_un_fallo_sale_otra_sin_ver_y_mejor_de_otro_tipo() {
        assert_eq!(tras(&["a"]), "c");
        assert_eq!(tras(&["a", "c"]), "b");
        assert_eq!(tras(&["c"]), "ab");
    }

    #[test]
    fn si_estan_todas_vistas_sale_la_menos_reciente() {
        assert_eq!(tras(&["b", "c", "a"]), "b");
    }

    #[test]
    fn evita_las_respondidas_hace_menos_de_14_dias() {
        let respondidas = |cuales: &[(&str, u32)]| {
            let historial = cuales
                .iter()
                .map(|(reto, dia)| {
                    let datos = HistorialReto {
                        veces: 1,
                        ultimo_dia: *dia,
                    };
                    (id(reto), datos)
                })
                .collect();
            let busqueda = Busqueda {
                historial: &historial,
                ..CUALQUIERA
            };
            salen(&abc(), &busqueda)
        };
        assert_eq!(respondidas(&[("a", 10), ("b", 1)]), "bc");
        // Si todas son recientes, no se queda sin ninguna.
        assert_eq!(respondidas(&[("a", 10), ("b", 11), ("c", 12)]), "abc");
    }

    #[test]
    fn se_prefiere_el_nivel_que_se_busca_y_lo_que_hay_que_revisar() {
        let mut retos = abc();
        retos[1].nivel = Nivel::N3;
        let de_nivel = |nivel| Busqueda {
            nivel,
            ..CUALQUIERA
        };
        assert_eq!(salen(&retos, &de_nivel(Nivel::N3)), "b");
        assert_eq!(salen(&retos, &de_nivel(Nivel::N2)), "abc");
        // Una idea a revisar pesa más que el nivel.
        let revisar = Busqueda {
            contraste: &[&id("c")],
            ..de_nivel(Nivel::N3)
        };
        assert_eq!(salen(&retos, &revisar), "c");
    }

    #[test]
    fn sin_candidatas_no_hay_pregunta() {
        let mut azar = Azar::desde_semilla(0);
        assert_eq!(elegir_variante(Vec::new(), &CUALQUIERA, &mut azar), None);
    }
}
