//! Los retos y el catálogo que los reúne.
//!
//! En el juego de verdad el contenido se escribe en TOML (`contenido/`) y `cargo xtask contenido`
//! lo convierte en JSON. Mientras llega el del prólogo hay un catálogo de ejemplo escrito a mano.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::ErrorNucleo;

/// Las ruedas que caben en una caja: el componente que las dibuja admite 10 (canon d.2).
const MAX_RUEDAS: usize = 10;

/// El identificador de un reto, por ejemplo `"R06.51"`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct RetoId(pub String);

/// Las dos respuestas de un reto «¿Compila?» (tipo T01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Respuesta {
    Compila,
    NoCompila,
}

/// Un reto «¿Compila?»: un programa corto y la pregunta de si el compilador lo acepta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reto {
    pub id: RetoId,
    pub titulo: String,
    pub enunciado: String,
    pub codigo: String,
    /// La respuesta correcta. Nunca sale del núcleo hacia la interfaz antes de responder.
    pub respuesta: Respuesta,
    /// Lo que explica el Escribano después de responder, se acierte o no.
    pub explicacion: String,
}

/// El identificador de una caja: `"00-estacion-del-norte/taquilla"` o `"J00"` (plan 6.6.2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct CajaId(pub String);

/// Las clases de caja que tiene el prólogo (canon c.2). La caja fuerte y la blindada llegan con las
/// demás paradas (NR02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum ClaseCaja {
    /// La taquilla de la estación: el juego clásico, sin retos de Rust.
    Taquilla,
    Hucha,
    /// La caja del distrito. Los pasos de su montaje son sus ruedas, con una sola variante.
    Distrito,
}

/// Una ranura de una caja: los retos que pueden salir en esa rueda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ranura {
    pub variantes: Vec<RetoId>,
}

/// Una caja tal como la describe el contenido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caja {
    pub id: CajaId,
    pub parada: u8,
    pub nombre: String,
    pub clase: ClaseCaja,
    /// Vacía en la taquilla; en las demás, una por rueda.
    #[serde(default)]
    pub ranuras: Vec<Ranura>,
}

/// Todo el contenido que el núcleo conoce: las cajas, en el orden en que se juegan, y sus retos.
///
/// Sus campos son privados porque un catálogo siempre está comprobado: solo se crea con
/// [`Catalogo::nuevo`] o leyendo un JSON, que pasa por las mismas comprobaciones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SinComprobar")]
pub struct Catalogo {
    cajas: Vec<Caja>,
    retos: Vec<Reto>,
}

/// La forma del JSON, antes de comprobarlo.
#[derive(Deserialize)]
struct SinComprobar {
    cajas: Vec<Caja>,
    retos: Vec<Reto>,
}

impl TryFrom<SinComprobar> for Catalogo {
    type Error = String;

    fn try_from(datos: SinComprobar) -> Result<Catalogo, String> {
        comprobar(&datos.cajas, &datos.retos)?;
        Ok(Catalogo {
            cajas: datos.cajas,
            retos: datos.retos,
        })
    }
}

/// Lo que el resto del núcleo da por hecho del contenido. Si algo falla, dice qué y dónde.
fn comprobar(cajas: &[Caja], retos: &[Reto]) -> Result<(), String> {
    let mut ids_retos = BTreeSet::new();
    for reto in retos {
        if !ids_retos.insert(&reto.id) {
            return Err(format!("el reto {} está repetido", reto.id.0));
        }
    }
    let mut ids_cajas = BTreeSet::new();
    let mut usados = BTreeSet::new();
    for caja in cajas {
        let id = &caja.id.0;
        if !ids_cajas.insert(&caja.id) {
            return Err(format!("la caja {id} está repetida"));
        }
        let ruedas = caja.ranuras.len();
        match caja.clase {
            ClaseCaja::Taquilla if ruedas > 0 => {
                return Err(format!("la caja {id} es una taquilla y no lleva ranuras"));
            }
            ClaseCaja::Hucha | ClaseCaja::Distrito if !(1..=MAX_RUEDAS).contains(&ruedas) => {
                return Err(format!(
                    "la caja {id} tiene {ruedas} ranuras y tiene que tener de 1 a {MAX_RUEDAS}"
                ));
            }
            _ => {}
        }
        for ranura in &caja.ranuras {
            if ranura.variantes.is_empty() {
                return Err(format!("la caja {id} tiene una ranura sin variantes"));
            }
            for reto in &ranura.variantes {
                if !ids_retos.contains(reto) {
                    return Err(format!(
                        "la caja {id} usa el reto {}, que no existe",
                        reto.0
                    ));
                }
                // Un reto aparece en una sola ranura de todo el juego (plan 6.6.4).
                if !usados.insert(reto) {
                    return Err(format!("el reto {} está en dos ranuras", reto.0));
                }
            }
        }
    }
    Ok(())
}

impl Catalogo {
    pub fn nuevo(cajas: Vec<Caja>, retos: Vec<Reto>) -> Result<Catalogo, ErrorNucleo> {
        Catalogo::try_from(SinComprobar { cajas, retos }).map_err(ErrorNucleo::ContenidoInvalido)
    }

    /// Lee un catálogo en JSON (lo que generará `cargo xtask contenido`).
    pub fn desde_json(json: &str) -> Result<Catalogo, ErrorNucleo> {
        serde_json::from_str(json).map_err(|e| ErrorNucleo::ContenidoInvalido(e.to_string()))
    }

    pub fn cajas(&self) -> &[Caja] {
        &self.cajas
    }

    pub fn caja(&self, id: &CajaId) -> Option<&Caja> {
        self.cajas.iter().find(|c| &c.id == id)
    }

    pub fn reto(&self, id: &RetoId) -> Option<&Reto> {
        self.retos.iter().find(|r| &r.id == id)
    }

    /// El catálogo de ejemplo del *spike* S1: una caja con dos retos «¿Compila?» ya verificados con
    /// `rustc`. Lo usa la portada provisional hasta que llegue el contenido del prólogo.
    pub fn de_ejemplo() -> Catalogo {
        let retos = vec![
         Reto {
             id: RetoId("R06.51".into()),
             titulo: "Dos pases de obra sobre el mismo plano".into(),
             enunciado: "¿Compila este programa?".into(),
             codigo: "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let pase_a = &mut plano;\n    let pase_b = &mut plano;\n    pase_a.push_str(\", torre norte\");\n    pase_b.push_str(\", torre sur\");\n    println!(\"{plano}\");\n}\n".into(),
             respuesta: Respuesta::NoCompila,
             explicacion: "Un pase de obra (`&mut`) deja cambiar el contenido, y solo puede haber uno vivo a la vez. `pase_b` nace en la línea 4, cuando `pase_a` todavía se usa en la 5. El Escribano lo para con E0499.".into(),
         },
         Reto {
             id: RetoId("G06.1".into()),
             titulo: "Muchos pases de visita a la vez".into(),
             enunciado: "¿Compila este programa?".into(),
             codigo: "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let vistazo_a = &plano;\n    let vistazo_b = &plano;\n    println!(\"{vistazo_a} y {vistazo_b}\");\n    plano.push_str(\", zona este\");\n    println!(\"{plano}\");\n}\n".into(),
             respuesta: Respuesta::Compila,
             explicacion: "Puede haber muchos pases de visita (`&`) a la vez. Los dos se usan por última vez en la línea 5, así que en la 6 ya no queda ninguno vivo y `push_str` puede pedir uno de obra.".into(),
         },
     ];
        let ranuras = retos
            .iter()
            .map(|reto| Ranura {
                variantes: vec![reto.id.clone()],
            })
            .collect();
        let caja = Caja {
            id: CajaId("00-ejemplo/hucha".into()),
            parada: 0,
            nombre: "La hucha de ejemplo".into(),
            clase: ClaseCaja::Hucha,
            ranuras,
        };
        Catalogo::nuevo(vec![caja], retos).expect("el catálogo de ejemplo es correcto")
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_catalogo_va_y_vuelve_en_json() {
        let catalogo = Catalogo::de_ejemplo();
        let json = serde_json::to_string(&catalogo).unwrap();
        assert_eq!(Catalogo::desde_json(&json).unwrap(), catalogo);
    }

    /// El catálogo de ejemplo con un cambio que lo estropea: devuelve la queja.
    fn queja(estropear: impl Fn(&mut Vec<Caja>, &mut Vec<Reto>)) -> String {
        let Catalogo {
            mut cajas,
            mut retos,
        } = Catalogo::de_ejemplo();
        estropear(&mut cajas, &mut retos);
        // Por el JSON, que es por donde llegará el contenido.
        let json = serde_json::json!({ "cajas": cajas, "retos": retos }).to_string();
        Catalogo::desde_json(&json).unwrap_err().to_string()
    }

    #[test]
    fn un_contenido_mal_hecho_no_entra() {
        let casos = [
            (queja(|_, retos| drop(retos.pop())), "que no existe"),
            (queja(|_, r| r.push(r[0].clone())), "está repetido"),
            (queja(|c, _| c.push(c[0].clone())), "está repetida"),
            (queja(|c, _| c[0].ranuras.clear()), "tiene 0 ranuras"),
            (
                queja(|c, _| c[0].ranuras[0].variantes.clear()),
                "sin variantes",
            ),
            (
                queja(|c, _| c[0].ranuras[1] = c[0].ranuras[0].clone()),
                "en dos ranuras",
            ),
            (
                queja(|c, _| c[0].clase = ClaseCaja::Taquilla),
                "no lleva ranuras",
            ),
        ];
        for (mensaje, parte) in casos {
            assert!(mensaje.contains(parte), "«{mensaje}» no dice «{parte}»");
        }
    }
}
