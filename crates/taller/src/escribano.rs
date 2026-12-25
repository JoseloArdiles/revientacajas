//! El Escribano: `rustc` habla en inglés y aquí se traduce, parte por parte (plan maestro 6.6.9 y
//! 6.8.6).
//!
//! Las reglas salen de `contenido/errores-rustc.toml`. Cada una es un **patrón** (una expresión
//! regular) y el texto que le corresponde:
//!
//! ```text
//! patron = 'borrow of moved value: `(?P<v>[^`]+)`'      ← lo que dice rustc
//! texto  = "Se presta `{v}`, pero su llave ya se entregó."
//! ```
//!
//! `(?P<v>...)` le pone nombre a un trozo y `{v}` lo copia en la traducción. Un patrón tiene que
//! encajar con la parte **entera**: media traducción confunde más que ninguna.
//!
//! Lo usan dos: `cargo xtask contenido`, con los mensajes de los retos, y el programa de escritorio, con
//! los del código de quien juega. Ahí puede salir algo que nadie ha traducido: se queda en inglés.

use nucleo::contenido::{ClaseParte, FichaError, ParteFicha, Valoracion};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::correr::{InformeEjecucion, InformePruebas, InformeRespuesta};
use crate::etapas::InformeEtapa;
use crate::informe::{Diagnostico, InformeTaller};
use crate::proyecto::InformeProyecto;
use crate::retos::{InformeComprobacion, InformeReto};

/// Cómo se llama a los errores que no tienen código: casi todos son de escritura.
pub const SINTAXIS: &str = "sintaxis";

/// Un patrón y su traducción.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regla {
    pub patron: String,
    pub texto: String,
    /// Solo en las ayudas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valoracion: Option<Valoracion>,
}

/// Todo lo de un código de error: su ficha y cómo se traducen sus mensajes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Articulo {
    pub ficha: FichaError,
    pub mensajes: Vec<Regla>,
    pub etiquetas: Vec<Regla>,
    /// Los `help:` y los `note:`.
    pub ayudas: Vec<Regla>,
}

/// Las reglas, tal como viajan en el archivo del taller.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Articulos {
    #[serde(default)]
    pub articulos: Vec<Articulo>,
    /// Lo que `rustc` dice con cualquier error.
    #[serde(default)]
    pub etiquetas_comunes: Vec<Regla>,
    #[serde(default)]
    pub ayudas_comunes: Vec<Regla>,
}

/// Una regla lista para usarse.
#[derive(Debug)]
struct Preparada {
    patron: Regex,
    texto: String,
    valoracion: Option<Valoracion>,
}

/// Las reglas de un código, listas.
#[derive(Debug)]
struct Tomo {
    ficha: FichaError,
    mensajes: Vec<Preparada>,
    etiquetas: Vec<Preparada>,
    ayudas: Vec<Preparada>,
}

/// El traductor. Preparar los patrones cuesta: se hace una vez.
#[derive(Debug, Default)]
pub struct Escribano {
    tomos: Vec<Tomo>,
    etiquetas: Vec<Preparada>,
    ayudas: Vec<Preparada>,
}

impl Regla {
    /// El patrón, que tiene que encajar de principio a fin.
    pub fn expresion(&self) -> Result<Regex, String> {
        // `(?s)`: que un punto pueda ser también un salto de línea.
        Regex::new(&format!(r"\A(?s:{})\z", self.patron))
            .map_err(|e| format!("el patrón «{}» no vale: {e}", self.patron))
    }

    fn preparar(&self) -> Result<Preparada, String> {
        Ok(Preparada {
            patron: self.expresion()?,
            texto: self.texto.clone(),
            valoracion: self.valoracion,
        })
    }

    /// Los `{nombres}` del texto que no son ningún grupo del patrón.
    pub fn grupos_que_faltan(&self) -> Result<Vec<String>, String> {
        let patron = self.expresion()?;
        let grupos: Vec<&str> = patron.capture_names().flatten().collect();
        let faltan = nombres_entre_llaves(&self.texto).filter(|n| !grupos.contains(n));
        Ok(faltan.map(String::from).collect())
    }
}

/// `"de {f} a {t}"` → `f` y `t`. Unas llaves con otra cosa dentro (`{}`, `{ x: 1 }`) son texto normal.
fn nombres_entre_llaves(texto: &str) -> impl Iterator<Item = &str> {
    texto.split('{').skip(1).filter_map(|tras| {
        let (nombre, _) = tras.split_once('}')?;
        es_nombre(nombre).then_some(nombre)
    })
}

fn es_nombre(texto: &str) -> bool {
    !texto.is_empty() && texto.chars().all(|c| c.is_ascii_lowercase() || c == '_')
}

impl Preparada {
    fn traducir(&self, original: &str) -> Option<String> {
        let grupos = self.patron.captures(original)?;
        let mut traducido = self.texto.clone();
        for nombre in self.patron.capture_names().flatten() {
            let valor = grupos.name(nombre).map_or("", |g| g.as_str());
            traducido = traducido.replace(&format!("{{{nombre}}}"), valor);
        }
        Some(traducido)
    }
}

fn preparar(reglas: &[Regla]) -> Result<Vec<Preparada>, String> {
    reglas.iter().map(Regla::preparar).collect()
}

impl Escribano {
    pub fn nuevo(articulos: &Articulos) -> Result<Escribano, String> {
        let tomos = articulos.articulos.iter().map(|a| {
            Ok(Tomo {
                ficha: a.ficha.clone(),
                mensajes: preparar(&a.mensajes)?,
                etiquetas: preparar(&a.etiquetas)?,
                ayudas: preparar(&a.ayudas)?,
            })
        });
        Ok(Escribano {
            tomos: tomos.collect::<Result<_, String>>()?,
            etiquetas: preparar(&articulos.etiquetas_comunes)?,
            ayudas: preparar(&articulos.ayudas_comunes)?,
        })
    }

    pub fn ficha(&self, codigo: &str) -> Option<&FichaError> {
        self.tomo(codigo).map(|t| &t.ficha)
    }

    fn tomo(&self, codigo: &str) -> Option<&Tomo> {
        self.tomos.iter().find(|t| t.ficha.codigo == codigo)
    }

    /// Traduce las partes de un mensaje. Las que no conoce se quedan como estaban.
    pub fn traducir(&self, codigo: &str, partes: &mut [ParteFicha]) {
        let tomo = self.tomo(codigo);
        for parte in partes {
            let (suyas, comunes) = match parte.clase {
                ClaseParte::Mensaje => (tomo.map(|t| &t.mensajes), None),
                ClaseParte::Principal | ClaseParte::Etiqueta => {
                    (tomo.map(|t| &t.etiquetas), Some(&self.etiquetas))
                }
                ClaseParte::Ayuda | ClaseParte::Nota => {
                    (tomo.map(|t| &t.ayudas), Some(&self.ayudas))
                }
            };
            let reglas = suyas.into_iter().chain(comunes).flatten();
            let hecha = reglas.into_iter().find_map(|regla| {
                let traduccion = regla.traducir(&parte.original)?;
                Some((traduccion, regla.valoracion))
            });
            if let Some((traduccion, valoracion)) = hecha {
                parte.traduccion = Some(traduccion);
                parte.valoracion = valoracion;
            }
        }
    }

    /// Pone a cada mensaje su ficha y su traducción.
    pub fn anotar(&self, diagnosticos: &mut [Diagnostico]) {
        for diagnostico in diagnosticos {
            let codigo = diagnostico.codigo.as_deref().unwrap_or(SINTAXIS);
            self.traducir(codigo, &mut diagnostico.partes);
            diagnostico.ficha = self.ficha(codigo).cloned();
        }
    }
}

/// Un informe del taller con mensajes de `rustc` dentro.
pub trait ConMensajes {
    fn mensajes(&mut self) -> &mut [Diagnostico];
}

macro_rules! con_mensajes {
    ($($informe:ident: $($camino:ident).+;)*) => {
        $(impl ConMensajes for $informe {
            fn mensajes(&mut self) -> &mut [Diagnostico] {
                &mut self.$($camino).+
            }
        })*
    };
}

con_mensajes! {
    InformeTaller: diagnosticos;
    InformeEjecucion: diagnosticos;
    InformePruebas: informe.diagnosticos;
    InformeEtapa: informe.diagnosticos;
    InformeComprobacion: diagnosticos;
    InformeReto: diagnosticos;
    InformeProyecto: diagnosticos;
    InformeRespuesta: informe.diagnosticos;
}

// ---------------------------------------------------------------------------------------------
// Las partes de un mensaje
// ---------------------------------------------------------------------------------------------

/// Los trozos de un mensaje de `--error-format=json`: el principal, lo que pone junto a cada marca y las
/// ayudas y notas, con las suyas. `archivo` es el del error.
pub(crate) fn partes(mensaje: &serde_json::Value, archivo: &str) -> Vec<ParteFicha> {
    let mut partes = vec![ParteFicha::nueva(
        ClaseParte::Mensaje,
        texto(mensaje, "message"),
    )];
    partes.extend(etiquetas(mensaje, archivo, ClaseParte::Principal));
    let hijos = mensaje.get("children").and_then(|h| h.as_array());
    for hijo in hijos.into_iter().flatten() {
        let clase = match hijo.get("level").and_then(|n| n.as_str()) {
            Some("help") => ClaseParte::Ayuda,
            _ => ClaseParte::Nota,
        };
        partes.push(ParteFicha::nueva(clase, texto(hijo, "message")));
        // Dentro de una nota, su marca principal es una etiqueta más.
        partes.extend(etiquetas(hijo, archivo, ClaseParte::Etiqueta));
    }
    partes.retain(|p| !p.original.is_empty());
    partes
}

/// Lo escrito junto a las marcas, con la principal delante y las demás por orden de línea.
fn etiquetas(mensaje: &serde_json::Value, archivo: &str, principal: ClaseParte) -> Vec<ParteFicha> {
    let marcas = mensaje.get("spans").and_then(|s| s.as_array());
    let mut todas: Vec<(bool, ParteFicha)> = marcas
        .into_iter()
        .flatten()
        .map(|marca| {
            let es_principal = marca.get("is_primary") == Some(&true.into());
            let clase = match es_principal {
                true => principal,
                false => ClaseParte::Etiqueta,
            };
            let donde = texto(marca, "file_name").replace('\\', "/");
            let linea = marca.get("line_start").and_then(|l| l.as_u64());
            let parte = ParteFicha {
                linea: linea.map(|l| l as u32),
                archivo: (donde != archivo).then_some(donde),
                ..ParteFicha::nueva(clase, texto(marca, "label"))
            };
            (!es_principal, parte)
        })
        .collect();
    todas.sort_by(|(a, una), (b, otra)| {
        (a, &una.archivo, una.linea).cmp(&(b, &otra.archivo, otra.linea))
    });
    todas.into_iter().map(|(_, parte)| parte).collect()
}

fn texto<'a>(valor: &'a serde_json::Value, campo: &str) -> &'a str {
    valor.get(campo).and_then(|t| t.as_str()).unwrap_or("")
}

/// Busca cada parte en el mensaje completo, para poder iluminarla. `rustc` parte las líneas largas y
/// dibuja las marcas a su manera: la que no se encuentra se queda sin sitio.
pub fn colocar(mensaje: &str, partes: &mut [ParteFicha]) {
    let mut ocupados = Vec::new();
    for parte in partes {
        let primera = parte.original.lines().next().unwrap_or_default();
        let sitios: Vec<usize> = mensaje
            .match_indices(primera)
            .map(|(en, _)| en)
            .filter(|en| !ocupados.contains(en) && encaja(mensaje, *en, primera, parte.clase))
            .collect();
        // Dos marcas pueden decir lo mismo: cada una está debajo de su línea.
        let suyo = sitios
            .iter()
            .find(|en| parte.linea.is_some() && linea_dibujada(mensaje, **en) == parte.linea)
            .or(sitios.first());
        if let Some(&en) = suyo {
            ocupados.push(en);
            parte.en = Some(mensaje[..en].encode_utf16().count() as u32);
        }
    }
}

/// ¿Es esa parte, y no las mismas palabras dentro de otra?
fn encaja(mensaje: &str, en: usize, primera: &str, clase: ClaseParte) -> bool {
    let antes = &mensaje[..en];
    let tras = &mensaje[en + primera.len()..];
    let empieza_bien = match clase {
        ClaseParte::Mensaje => antes.ends_with(": ") && !antes.contains('\n'),
        ClaseParte::Principal | ClaseParte::Etiqueta => antes.ends_with(' '),
        ClaseParte::Ayuda => antes.ends_with("help: "),
        ClaseParte::Nota => antes.ends_with("note: "),
    };
    // Una ayuda corta va al lado de la marca, con lo que propone detrás: `^^^ help: use this instead: `otro``.
    let con_propuesta = clase == ClaseParte::Ayuda && tras.starts_with(": `");
    empieza_bien && (tras.is_empty() || tras.starts_with('\n') || con_propuesta)
}

/// El número de la última línea de código dibujada antes de ese sitio: `4 |     println!(...)`.
fn linea_dibujada(mensaje: &str, en: usize) -> Option<u32> {
    mensaje[..en]
        .lines()
        .rev()
        .find_map(|l| l.split_once('|')?.0.trim().parse().ok())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const MOVIDO: &str = "error[E0382]: borrow of moved value: `plano`\n --> src/main.rs:4:16\n  |\n2 |     let plano = String::from(\"ñ\");\n  |         ----- move occurs because `plano` has type `String`, which does not implement the `Copy` trait\n3 |     let copia = plano;\n  |                 ----- value moved here\n4 |     println!(\"{plano} y {copia}\");\n  |                ^^^^^ value borrowed here after move\n  |\nhelp: consider cloning the value if the performance cost is acceptable\n  |\n3 |     let copia = plano.clone();\n  |                      ++++++++";

    fn regla(patron: &str, texto: &str, valoracion: Option<Valoracion>) -> Regla {
        Regla {
            patron: patron.into(),
            texto: texto.into(),
            valoracion,
        }
    }

    fn articulos() -> Articulos {
        Articulos {
            articulos: vec![Articulo {
                ficha: FichaError {
                    codigo: "E0382".into(),
                    titulo: "Usas un valor después de haber entregado su llave".into(),
                    articulo: "Artículo E0382: se usa un valor que ya se entregó.".into(),
                    libro: "4.1".into(),
                    guion: None,
                    arreglos: Vec::new(),
                },
                mensajes: vec![regla(
                    "borrow of moved value: `(?P<v>[^`]+)`",
                    "Se presta `{v}`, pero su llave ya se entregó.",
                    None,
                )],
                etiquetas: vec![regla("value moved here", "Aquí entregó la llave.", None)],
                ayudas: vec![regla(
                    "consider cloning the value.*",
                    "Encargue una gemela.",
                    Some(Valoracion::AVeces),
                )],
            }],
            etiquetas_comunes: vec![regla("value .* here .*", "Lo común.", None)],
            ayudas_comunes: Vec::new(),
        }
    }

    fn parte(clase: ClaseParte, original: &str, linea: Option<u32>) -> ParteFicha {
        ParteFicha {
            linea,
            ..ParteFicha::nueva(clase, original)
        }
    }

    #[test]
    fn traduce_cada_parte_y_deja_lo_que_no_conoce() {
        let escribano = Escribano::nuevo(&articulos()).unwrap();
        let mut partes = [
            parte(ClaseParte::Mensaje, "borrow of moved value: `plano`", None),
            parte(
                ClaseParte::Principal,
                "value borrowed here after move",
                None,
            ),
            parte(ClaseParte::Etiqueta, "value moved here", None),
            parte(
                ClaseParte::Ayuda,
                "consider cloning the value if the performance cost is acceptable",
                None,
            ),
            // Le sobra algo: el patrón tiene que encajar entero.
            parte(ClaseParte::Etiqueta, "value moved here, in loop", None),
            parte(ClaseParte::Nota, "otra cosa", None),
        ];
        escribano.traducir("E0382", &mut partes);
        let traducciones: Vec<_> = partes.iter().map(|p| p.traduccion.as_deref()).collect();
        assert_eq!(
            traducciones,
            [
                Some("Se presta `plano`, pero su llave ya se entregó."),
                Some("Lo común."),
                Some("Aquí entregó la llave."),
                Some("Encargue una gemela."),
                None,
                None
            ]
        );
        assert_eq!(partes[3].valoracion, Some(Valoracion::AVeces));

        // De otro código solo se sabe lo común.
        let mut partes = [parte(ClaseParte::Etiqueta, "value moved here", None)];
        escribano.traducir("E0308", &mut partes);
        assert_eq!(partes[0].traduccion, None);
        assert!(escribano.ficha("E0308").is_none());
    }

    #[test]
    fn una_regla_dice_que_grupos_le_faltan() {
        let bien = regla("`(?P<v>.+)` y `(?P<t>.+)`", "`{v}`, `{t}` y `{}`", None);
        assert!(bien.grupos_que_faltan().unwrap().is_empty());
        let mal = regla("`(?P<v>.+)`", "`{v}` y `{otra}`", None);
        assert_eq!(mal.grupos_que_faltan().unwrap(), ["otra"]);
        assert!(regla("(", "", None).grupos_que_faltan().is_err());
    }

    #[test]
    fn cada_parte_encuentra_su_sitio_en_el_mensaje() {
        let mut partes = [
            parte(ClaseParte::Mensaje, "borrow of moved value: `plano`", None),
            parte(
                ClaseParte::Principal,
                "value borrowed here after move",
                Some(4),
            ),
            parte(ClaseParte::Etiqueta, "value moved here", Some(3)),
            parte(
                ClaseParte::Ayuda,
                "consider cloning the value if the performance cost is acceptable",
                None,
            ),
            parte(ClaseParte::Nota, "no está", None),
        ];
        colocar(MOVIDO, &mut partes);
        // Como lo cuenta JavaScript: la «ñ» es una unidad, aunque ocupe dos bytes.
        let unidades: Vec<u16> = MOVIDO.encode_utf16().collect();
        for parte in &partes[..4] {
            let en = parte.en.unwrap() as usize;
            let largo = parte.original.encode_utf16().count();
            let trozo = String::from_utf16(&unidades[en..en + largo]).unwrap();
            assert_eq!(trozo, parte.original);
        }
        assert_eq!(partes[4].en, None);
    }

    #[test]
    fn una_ayuda_junto_a_la_marca_tambien_tiene_sitio() {
        let mensaje =
            "error: x\n  |\n9 |     Llena => n,\n  |     ^^^^^ help: use this instead: `Llena(_)`";
        let mut partes = [parte(ClaseParte::Ayuda, "use this instead", None)];
        colocar(mensaje, &mut partes);
        assert_eq!(partes[0].en, mensaje.find("use").map(|en| en as u32));
    }

    #[test]
    fn dos_marcas_iguales_van_cada_una_debajo_de_su_linea() {
        let mensaje = "error: x\n  |\n5 |     a\n  |     - aquí\n7 |     b\n  |     - aquí";
        let mut partes = [
            parte(ClaseParte::Etiqueta, "aquí", Some(7)),
            parte(ClaseParte::Etiqueta, "aquí", Some(5)),
        ];
        colocar(mensaje, &mut partes);
        assert!(partes[0].en > partes[1].en && partes[1].en.is_some());
    }

    #[test]
    fn lee_las_partes_del_json() {
        let json = serde_json::json!({
            "message": "borrow of moved value: `plano`",
            "spans": [
                { "file_name": "src\\main.rs", "line_start": 3, "is_primary": false, "label": "value moved here" },
                { "file_name": "src\\main.rs", "line_start": 4, "is_primary": true, "label": "value borrowed here after move" },
                { "file_name": "src\\main.rs", "line_start": 2, "is_primary": false, "label": null }
            ],
            "children": [
                { "level": "note", "message": "consider changing this", "spans": [
                    { "file_name": "src/banda.rs", "line_start": 1, "is_primary": true, "label": "this parameter" }
                ] },
                { "level": "help", "message": "consider cloning", "spans": [] }
            ]
        });
        let leidas = partes(&json, "src/main.rs");
        let resumen: Vec<_> = leidas
            .iter()
            .map(|p| (p.clase, p.original.as_str(), p.linea, p.archivo.as_deref()))
            .collect();
        use ClaseParte::*;
        assert_eq!(
            resumen,
            [
                (Mensaje, "borrow of moved value: `plano`", None, None),
                (Principal, "value borrowed here after move", Some(4), None),
                (Etiqueta, "value moved here", Some(3), None),
                (Nota, "consider changing this", None, None),
                (Etiqueta, "this parameter", Some(1), Some("src/banda.rs")),
                (Ayuda, "consider cloning", None, None),
            ]
        );
    }
}
