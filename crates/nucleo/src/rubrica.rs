//! La rúbrica del proyecto final (plan 2.8 y canon K38): cinco criterios, cada uno en latón, plata o
//! pan de oro.
//!
//! El taller **mide** (cuántas pruebas hay, si algo entra en pánico, cuánto ocupa la función más larga)
//! y el núcleo **juzga**. No bloquea nada ni se compara con nadie: dice qué falta para el metal
//! siguiente.
//!
//! **Rust que se ve aquí:** las reglas son datos, un array de tuplas (parada 2), y un solo
//! recorrido con `map` pone todas las notas (parada 15).

use serde::Serialize;

use crate::contenido::Metal;

/// Lo que el taller mide del proyecto.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct MedidasProyecto {
    /// Jugó el gran golpe entero respondiendo lo mismo que la cerradura del Jefe.
    pub atraco_limpio: bool,
    /// Pruebas `#[test]` que pasan.
    pub pruebas_propias: u16,
    /// Alguna prueba mira qué pasa sin nada, con cifras repetidas y con tildes.
    pub prueba_vacio: bool,
    pub prueba_repetidos: bool,
    pub prueba_tildes: bool,
    /// Sus pruebas descubren todas las chapuzas del Palanca.
    pub descubre_chapuzas: bool,
    /// Se escriba lo que se escriba, no entra en pánico.
    pub sin_panicos: bool,
    /// Los errores explican qué pasa, en español.
    pub errores_claros: bool,
    /// Sus errores tienen su propio `Display`.
    pub display_de_errores: bool,
    /// Avisos de `rustc`.
    pub avisos: u16,
    /// Las líneas de la función más larga.
    pub funcion_mas_larga: u16,
    /// Nombres de una o dos letras en funciones, tipos y campos.
    pub nombres_cortos: u16,
    /// Lo público sin su comentario `///`.
    pub sin_documentar: u16,
    /// Módulos en su propio archivo.
    pub modulos_aparte: u8,
    /// Biblioteca (`lib.rs`) más binario.
    pub biblioteca: bool,
}
json::campos! {
    MedidasProyecto {
        atraco_limpio, pruebas_propias, prueba_vacio, prueba_repetidos, prueba_tildes,
        descubre_chapuzas, sin_panicos, errores_claros, display_de_errores, avisos,
        funcion_mas_larga, nombres_cortos, sin_documentar, modulos_aparte, biblioteca
    }
}

/// Lo que se mira de un proyecto. Cada uno tiene su metal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Criterio {
    Funciona,
    PruebasPropias,
    Errores,
    Legibilidad,
    Diseno,
}

/// Lo conseguido en un criterio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Nota {
    pub criterio: Criterio,
    /// `None`: todavía no llega al latón.
    pub metal: Option<Metal>,
    /// Lo que hace falta para el metal siguiente. `None` con el pan de oro.
    pub falta: Option<String>,
}

/// El juicio entero: una [`Nota`] por criterio, siempre en el mismo orden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Rubrica {
    pub notas: Vec<Nota>,
    /// Pan de oro en todo: la insignia «Trabajo de orfebre».
    pub orfebre: bool,
}

/// Las fases del Banco Central que ya se han escrito en el taller.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Fases {
    /// De `PF1` a `PF4`.
    pub cerradura: bool,
    /// `PF5`.
    pub chivato: bool,
}

impl MedidasProyecto {
    /// Lo que le falta para el pan de oro en todo, si las seis fases están escritas. Vacío: es un trabajo de orfebre.
    pub fn por_pulir(&self) -> Vec<String> {
        let fases = Fases {
            cerradura: true,
            chivato: true,
        };
        let notas = calcular(self, fases).notas.into_iter();
        notas.filter_map(|n| n.falta).collect()
    }
}

/// Las líneas a partir de las que una función es larga.
const FUNCION_LARGA: u16 = 30;

pub(crate) fn calcular(m: &MedidasProyecto, fases: Fases) -> Rubrica {
    // De cada criterio, lo que pide cada metal: latón, plata y pan de oro, siempre en ese orden.
    let limites = m.prueba_vacio && m.prueba_repetidos && m.prueba_tildes;
    let criterios = [
        (
            Criterio::Funciona,
            [
                (fases.cerradura, "Supera las fases 1 a 4."),
                (fases.chivato, "Supera la fase 5, «El chivato»."),
                (
                    m.atraco_limpio,
                    "Juega el gran golpe sin que salte la alarma.",
                ),
            ],
        ),
        (
            Criterio::PruebasPropias,
            [
                (m.pruebas_propias >= 4, "Escribe al menos 4 pruebas."),
                (
                    m.pruebas_propias >= 8 && limites,
                    "Llega a 8 pruebas y prueba también lo raro: nada, cifras repetidas y tildes.",
                ),
                (
                    m.descubre_chapuzas,
                    "Consigue que tus pruebas descubran todas las chapuzas del Palanca.",
                ),
            ],
        ),
        (
            Criterio::Errores,
            [
                (
                    m.sin_panicos,
                    "Que nada de lo que se escriba acabe en pánico.",
                ),
                (
                    m.errores_claros,
                    "Explica cada error en español, con una frase.",
                ),
                (
                    m.display_de_errores,
                    "Dale a tus errores su propio `Display`.",
                ),
            ],
        ),
        (
            Criterio::Legibilidad,
            [
                (m.avisos == 0, "Que compile sin avisos."),
                (
                    m.funcion_mas_larga < FUNCION_LARGA && m.nombres_cortos == 0,
                    "Funciones de menos de 30 líneas y nombres que se entiendan.",
                ),
                (
                    m.sin_documentar == 0,
                    "Un comentario `///` en todo lo público.",
                ),
            ],
        ),
        (
            Criterio::Diseno,
            [
                (true, ""),
                (
                    m.modulos_aparte > 0,
                    "Lleva alguna parte a su propio archivo.",
                ),
                (
                    m.biblioteca,
                    "Separa la biblioteca (`lib.rs`) del programa que la usa.",
                ),
            ],
        ),
    ];
    let notas: Vec<Nota> = criterios
        .into_iter()
        .map(|(criterio, metales)| {
            let hechos = metales.iter().take_while(|(hecho, _)| *hecho).count();
            Nota {
                criterio,
                metal: [
                    None,
                    Some(Metal::Laton),
                    Some(Metal::Plata),
                    Some(Metal::PanDeOro),
                ][hechos],
                falta: metales.get(hechos).map(|(_, falta)| falta.to_string()),
            }
        })
        .collect();
    Rubrica {
        orfebre: notas.iter().all(|n| n.metal == Some(Metal::PanDeOro)),
        notas,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn perfecto() -> MedidasProyecto {
        MedidasProyecto {
            atraco_limpio: true,
            pruebas_propias: 9,
            prueba_vacio: true,
            prueba_repetidos: true,
            prueba_tildes: true,
            descubre_chapuzas: true,
            sin_panicos: true,
            errores_claros: true,
            display_de_errores: true,
            avisos: 0,
            funcion_mas_larga: 12,
            nombres_cortos: 0,
            sin_documentar: 0,
            modulos_aparte: 2,
            biblioteca: true,
        }
    }
    const TODAS: Fases = Fases {
        cerradura: true,
        chivato: true,
    };

    #[test]
    fn el_pan_de_oro_pide_todo_lo_anterior() {
        assert!(calcular(&perfecto(), TODAS).orfebre);
        assert!(perfecto().por_pulir().is_empty());
        // Con biblioteca pero en un solo archivo, el diseño se queda en latón: los metales no se saltan.
        let medidas = MedidasProyecto {
            modulos_aparte: 0,
            ..perfecto()
        };
        let rubrica = calcular(&medidas, TODAS);
        assert!(!rubrica.orfebre);
        let diseno = rubrica.notas.last().unwrap();
        assert_eq!(diseno.metal, Some(Metal::Laton));
        assert!(diseno.falta.as_ref().unwrap().contains("archivo"));
        assert_eq!(medidas.por_pulir().len(), 1);
    }

    #[test]
    fn sin_nada_solo_hay_laton_en_el_diseno() {
        let medidas = MedidasProyecto {
            avisos: 1,
            ..MedidasProyecto::default()
        };
        let rubrica = calcular(&medidas, Fases::default());
        let metales: Vec<Option<Metal>> = rubrica.notas.iter().map(|n| n.metal).collect();
        assert_eq!(metales, [None, None, None, None, Some(Metal::Laton)]);
        assert!(rubrica.notas.iter().all(|n| n.falta.is_some()));
    }
}
