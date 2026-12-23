//! Las opciones de «leer la ficha del Escribano» (T11): salen del propio mensaje de `rustc`.
//!
//! Quien escribe el reto solo dice qué se pregunta. La respuesta buena está en el mensaje y las demás
//! se sacan de sus otras líneas y notas, porque equivocarse aquí es justo eso: mirar en otro sitio de
//! la ficha.

use std::collections::{BTreeMap, BTreeSet};

use nucleo::contenido::{Conocida, ErrorRustc, TipoPregunta};

/// Cuántas opciones se ofrecen, con la buena.
const OPCIONES: usize = 4;

/// Errores que salen en el temario, para acompañar al de la ficha.
const CODIGOS: [&str; 20] = [
    "E0106", "E0277", "E0282", "E0308", "E0381", "E0382", "E0384", "E0423", "E0425", "E0433",
    "E0499", "E0502", "E0505", "E0507", "E0515", "E0596", "E0597", "E0599", "E0603", "E0716",
];

/// Propuestas que `rustc` hace en otros errores, para cuando el mensaje no tiene bastantes notas.
const PROPUESTAS: [&str; 5] = [
    "consider removing this semicolon",
    "a local variable with a similar name exists",
    "consider changing this to be mutable",
    "consider introducing a named lifetime parameter",
    "if this is intentional, prefix it with an underscore",
];

/// Un mensaje de `rustc`, con lo que se puede preguntar de él.
struct Mensaje {
    /// Las líneas del programa que enseña, con lo que dicen sus marcas.
    lineas: BTreeMap<u32, Vec<String>>,
    ayudas: Vec<String>,
    notas: Vec<String>,
}

impl Mensaje {
    fn leer(errores: &[ErrorRustc]) -> Mensaje {
        let mut mensaje = Mensaje {
            lineas: BTreeMap::new(),
            ayudas: Vec::new(),
            notas: Vec::new(),
        };
        let mut linea_actual = None;
        // Lo que va detrás de una propuesta es el programa ya cambiado, no el del reto.
        let mut en_propuesta = false;
        for linea in errores.iter().flat_map(|e| e.texto.lines()) {
            let texto = linea.trim_start().trim_start_matches("= ");
            if let Some(ayuda) = texto.strip_prefix("help: ") {
                mensaje.ayudas.push(ayuda.to_string());
                en_propuesta = true;
            } else if let Some(nota) = texto.strip_prefix("note: ") {
                mensaje.notas.push(nota.to_string());
                en_propuesta = false;
            } else if texto.starts_with("error") || texto.starts_with("warning") {
                en_propuesta = false;
            } else if let Some((margen, resto)) = linea.split_once('|')
                && !en_propuesta
            {
                if let Ok(numero) = margen.trim().parse() {
                    mensaje.lineas.entry(numero).or_default();
                    linea_actual = Some(numero);
                } else if let Some(etiquetas) =
                    linea_actual.and_then(|n| mensaje.lineas.get_mut(&n))
                {
                    let etiqueta = resto.trim_start_matches([' ', '|', '-', '^', '_']).trim();
                    // Una propuesta corta va en la propia marca: «^ help: add `;` here».
                    if let Some(ayuda) = etiqueta.strip_prefix("help: ") {
                        mensaje.ayudas.push(ayuda.to_string());
                    } else if !etiqueta.is_empty() {
                        etiquetas.push(etiqueta.to_string());
                    }
                }
            }
        }
        mensaje
    }
}

/// Lo que se ofrece en una pregunta. Vacío si el mensaje no la contesta: sin instantánea no hay texto
/// en el que buscar.
pub fn opciones(
    tipo: TipoPregunta,
    etiqueta: Option<&str>,
    errores: &[ErrorRustc],
    programa: &str,
) -> Vec<Conocida> {
    let Some(principal) = errores.first() else {
        return Vec::new();
    };
    let mensaje = Mensaje::leer(errores);
    match tipo {
        TipoPregunta::Codigo => de_codigo(principal, errores),
        TipoPregunta::LineaPrincipal => de_linea(principal.linea, &mensaje, programa),
        TipoPregunta::LineaDeEtiqueta => {
            let etiqueta = etiqueta.unwrap_or_default();
            mensaje
                .lineas
                .iter()
                .find(|(_, etiquetas)| etiquetas.iter().any(|e| e.contains(etiqueta)))
                .map(|(linea, _)| de_linea(*linea, &mensaje, programa))
                .unwrap_or_default()
        }
        TipoPregunta::QueProponeHelp => de_ayuda(&mensaje),
    }
}

fn de_codigo(principal: &ErrorRustc, errores: &[ErrorRustc]) -> Vec<Conocida> {
    let numero = |codigo: &str| codigo.get(1..).and_then(|n| n.parse::<i32>().ok());
    let Some(bueno) = numero(&principal.codigo) else {
        return Vec::new(); // un error de sintaxis no lleva código
    };
    let mut otros: Vec<&str> = CODIGOS
        .into_iter()
        .filter(|c| errores.iter().all(|e| e.codigo != *c))
        .collect();
    // Los que más se parecen: E0381 y E0384 tientan más que E0106 a quien lee deprisa E0382.
    otros.sort_by_key(|c| numero(c).map_or(i32::MAX, |n| (n - bueno).abs()));
    en_orden(
        principal.codigo.clone(),
        otros.into_iter().map(|c| (c.to_string(), None)),
    )
}

fn de_linea(buena: u32, mensaje: &Mensaje, programa: &str) -> Vec<Conocida> {
    let nombre = |linea: u32| format!("Línea {linea}");
    // Primero, las que salen en la ficha; si no bastan, las del programa que estén más cerca.
    let en_la_ficha = mensaje.lineas.iter().map(|(linea, etiquetas)| {
        let dice = etiquetas
            .first()
            .map(|e| format!("En la {linea}, la ficha dice «{e}»."));
        (*linea, dice)
    });
    let mut del_programa: Vec<u32> = (1..)
        .zip(programa.lines())
        .filter(|(n, texto)| {
            !texto.trim().is_empty() && !mensaje.lineas.contains_key(n) && *n != buena
        })
        .map(|(n, _)| n)
        .collect();
    del_programa.sort_by_key(|n| n.abs_diff(buena));
    let mut elegidas: Vec<(u32, Option<String>)> = en_la_ficha
        .filter(|(linea, _)| *linea != buena)
        .chain(del_programa.into_iter().map(|n| (n, None)))
        .take(OPCIONES - 1)
        .collect();
    elegidas.push((buena, None));
    elegidas.sort_by_key(|(linea, _)| *linea);
    elegidas
        .into_iter()
        .map(|(linea, dice)| opcion(nombre(linea), linea == buena, dice))
        .collect()
}

fn de_ayuda(mensaje: &Mensaje) -> Vec<Conocida> {
    let Some(buena) = mensaje.ayudas.first() else {
        return Vec::new();
    };
    let notas = mensaje
        .notas
        .iter()
        .map(|n| (n.clone(), Some("Eso lo cuenta una `note:`.".to_string())));
    let de_otros = PROPUESTAS.map(|p| (p.to_string(), Some("Esta ficha no lo dice.".to_string())));
    // Si el mensaje hace varias propuestas, las demás también lo son: no se ofrecen como malas.
    let otras = notas
        .chain(de_otros)
        .filter(|(texto, _)| !mensaje.ayudas.contains(texto));
    en_orden(buena.clone(), otras)
}

/// La buena y las primeras de `otras`, sin repetir y por orden alfabético: así el puesto no dice nada.
fn en_orden(buena: String, otras: impl Iterator<Item = (String, Option<String>)>) -> Vec<Conocida> {
    let mut vistas = BTreeSet::from([buena.clone()]);
    let mut lista: Vec<Conocida> = otras
        .filter(|(texto, _)| vistas.insert(texto.clone()))
        .take(OPCIONES - 1)
        .map(|(texto, comentario)| opcion(texto, false, comentario))
        .collect();
    lista.push(opcion(buena, true, None));
    lista.sort_by(|a, b| a.valor.cmp(&b.valor));
    lista
}

fn opcion(valor: String, correcta: bool, comentario: Option<String>) -> Conocida {
    Conocida {
        valor,
        correcta,
        comentario,
        malentendido: None,
        dictamen: None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const PROGRAMA: &str = r#"fn guardar(maletin: String) {
    println!("Guardado: {maletin}");
}

fn main() {
    let botin = String::from("lingotes");
    guardar(botin);
    println!("Sigo teniendo: {botin}");
}
"#;

    /// El de R05.52, tal cual lo da rustc 1.100.
    fn errores() -> Vec<ErrorRustc> {
        let texto = r#"error[E0382]: borrow of moved value: `botin`
 --> src/main.rs:8:31
  |
6 |     let botin = String::from("lingotes");
  |         ----- move occurs because `botin` has type `String`
7 |     guardar(botin);
  |             ----- value moved here
8 |     println!("Sigo teniendo: {botin}");
  |                               ^^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `guardar` to borrow instead
 --> src/main.rs:1:21
  |
1 | fn guardar(maletin: String) {
  |    -------          ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
7 |     guardar(botin.clone());
  |                  ++++++++"#;
        vec![ErrorRustc {
            codigo: "E0382".into(),
            linea: 8,
            texto: texto.into(),
            partes: Vec::new(),
        }]
    }

    /// Las opciones, con `*` en la buena.
    fn ver(tipo: TipoPregunta, etiqueta: Option<&str>) -> Vec<String> {
        opciones(tipo, etiqueta, &errores(), PROGRAMA)
            .into_iter()
            .map(|o| format!("{}{}", if o.correcta { "*" } else { "" }, o.valor))
            .collect()
    }

    #[test]
    fn los_codigos_malos_son_los_que_mas_se_parecen() {
        assert_eq!(
            ver(TipoPregunta::Codigo, None),
            ["E0381", "*E0382", "E0384", "E0423"]
        );
    }

    #[test]
    fn las_lineas_malas_son_las_otras_de_la_ficha() {
        let lineas = ["Línea 1", "Línea 6", "Línea 7", "*Línea 8"];
        assert_eq!(ver(TipoPregunta::LineaPrincipal, None), lineas);
        let lista = opciones(TipoPregunta::LineaPrincipal, None, &errores(), PROGRAMA);
        assert_eq!(
            lista[2].comentario.as_deref(),
            Some("En la 7, la ficha dice «value moved here».")
        );
        assert_eq!(
            ver(TipoPregunta::LineaDeEtiqueta, Some("value moved here")),
            ["Línea 1", "Línea 6", "*Línea 7", "Línea 8"]
        );
        // Una etiqueta que cuelga dos líneas más abajo de su línea.
        assert_eq!(
            ver(TipoPregunta::LineaDeEtiqueta, Some("in this function"))[0],
            "*Línea 1"
        );
    }

    #[test]
    fn la_propuesta_se_mezcla_con_las_notas() {
        let lista = opciones(TipoPregunta::QueProponeHelp, None, &errores(), PROGRAMA);
        assert_eq!(lista.len(), 4);
        let buena = lista.iter().find(|o| o.correcta).unwrap();
        assert!(buena.valor.starts_with("consider cloning the value"));
        let nota = lista.iter().find(|o| o.valor.contains("parameter type"));
        assert!(nota.unwrap().comentario.as_ref().unwrap().contains("note:"));
    }

    #[test]
    fn la_propuesta_puede_ir_en_la_propia_marca() {
        // El de R00.14, tal cual lo da rustc 1.100.
        let texto = r#"error: expected `;`, found `println`
 --> src/main.rs:2:30
  |
2 |     println!("Primera línea")
  |                              ^ help: add `;` here
3 |     println!("Segunda línea");
  |     ------- unexpected token"#;
        let errores = [ErrorRustc {
            codigo: "sintaxis".into(),
            linea: 2,
            texto: texto.into(),
            partes: Vec::new(),
        }];
        let lista = opciones(TipoPregunta::QueProponeHelp, None, &errores, PROGRAMA);
        assert_eq!(lista.len(), 4);
        let buena = lista.iter().find(|o| o.correcta).unwrap();
        assert_eq!(buena.valor, "add `;` here");
        // Y no es lo que dice la ficha de esa línea.
        let lineas = opciones(TipoPregunta::LineaPrincipal, None, &errores, PROGRAMA);
        let tercera = lineas.iter().find(|o| o.valor == "Línea 3").unwrap();
        let dice = tercera.comentario.as_deref();
        assert_eq!(dice, Some("En la 3, la ficha dice «unexpected token»."));
    }

    #[test]
    fn sin_lo_que_se_pregunta_no_hay_opciones() {
        assert!(ver(TipoPregunta::LineaDeEtiqueta, Some("no está")).is_empty());
        assert!(opciones(TipoPregunta::Codigo, None, &[], PROGRAMA).is_empty());
        let de_sintaxis = [ErrorRustc {
            codigo: "sintaxis".into(),
            linea: 2,
            texto: "error: expected `;`".into(),
            partes: Vec::new(),
        }];
        assert!(opciones(TipoPregunta::Codigo, None, &de_sintaxis, PROGRAMA).is_empty());
        assert!(opciones(TipoPregunta::QueProponeHelp, None, &de_sintaxis, PROGRAMA).is_empty());
        // La línea sí se sabe, y las demás se buscan alrededor.
        let lineas = opciones(TipoPregunta::LineaPrincipal, None, &de_sintaxis, PROGRAMA);
        let valores: Vec<&str> = lineas.iter().map(|o| o.valor.as_str()).collect();
        assert_eq!(valores, ["Línea 1", "Línea 2", "Línea 3", "Línea 5"]);
    }
}
