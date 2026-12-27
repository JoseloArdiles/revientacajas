//! Validación rápida del guion, sin compilar nada (plan 6.9.8, garantías 5, 6, 7 y 10).
//!
//! Lo que se comprueba aquí es la **forma**: que cada línea con código tenga su paso, que un guion
//! que no compila no imprima, que cada variable que nombra un paso aparezca de verdad en su línea...
//! Lo que el programa **hace** (si compila, qué error da) lo comprueba [`mod@crate::verificar`]
//! contra el comprobador de juguete y contra `rustc`.
//!
//! **Rust que se ve aquí:** un `Vec<String>` en vez de un `Result`: interesan todos los problemas,
//! no solo el primero. Y `if no_compila && let Some(que) = ...` junta una condición con un patrón
//! (parada 8).

use crate::codigo;
use crate::escena::Clase;
use crate::guion::{Etapa, Guion, Op, ResultadoDeclarado, Valor};

/// Largo máximo del título (6.6 y formato de guion).
pub const MAXIMO_TITULO: usize = 48;
/// Largo máximo de una narración.
pub const MAXIMO_NARRACION: usize = 220;

/// Devuelve todos los problemas de forma del guion. Vacío: el guion está bien escrito.
pub fn validar(guion: &Guion) -> Vec<String> {
    let mut problemas = Vec::new();
    if !id_valido(&guion.id) {
        problemas.push(format!(
            "id «{}»: tiene que ser G + dos cifras + guion + minúsculas, como G05-mover-string",
            guion.id
        ));
    }
    let largo = guion.titulo.chars().count();
    if largo == 0 || largo > MAXIMO_TITULO {
        problemas.push(format!(
            "titulo: {largo} caracteres; tiene que tener entre 1 y {MAXIMO_TITULO}"
        ));
    }
    if Clase::de(&guion.escena).is_none() {
        problemas.push(format!(
            "escena «{}»: tiene que ser memoria, molde, taller, vias, rampas, cinta, organigrama, insignias, sellos, ensayos o maquina",
            guion.escena
        ));
    }
    if guion.pasos.is_empty() {
        problemas.push("el guion no tiene ningún [[paso]]".into());
    }

    let lineas: Vec<&str> = guion.codigo.lines().collect();
    let variables = variables_por_linea(&guion.codigo);
    let alcance = codigo::lineas(&guion.codigo);
    let navajas: Vec<&str> = guion
        .pasos
        .iter()
        .flat_map(|p| &p.ops)
        .filter(|op| lleva_navaja(op))
        .filter_map(|op| op.variables().first().copied())
        .collect();
    let no_compila = matches!(guion.resultado, ResultadoDeclarado::NoCompila { .. });
    if let ResultadoDeclarado::NoCompila { errores } = &guion.resultado
        && errores.is_empty()
    {
        problemas.push("resultado: «no_compila» sin ningún error declarado".into());
    }
    if no_compila && guion.optimizado {
        problemas.push(
            "`optimizado` en un guion que no compila: ese programa no llega a ejecutarse".into(),
        );
    }

    // Las líneas en las que se declaran los parámetros de cada función a la que se entra.
    let mut firmas = Vec::new();
    for (i, paso) in guion.pasos.iter().enumerate() {
        let n = i + 1;
        let linea = paso.linea as usize;
        if linea == 0 || linea > lineas.len() {
            problemas.push(format!(
                "paso {n}: la línea {linea} no existe (el código tiene {})",
                lineas.len()
            ));
            continue;
        }
        let largo = paso.narracion.chars().count();
        if largo == 0 || largo > MAXIMO_NARRACION {
            problemas.push(format!(
                "paso {n}: la narración tiene {largo} caracteres; tiene que tener entre 1 y {MAXIMO_NARRACION}"
            ));
        }
        if paso.ops.is_empty() {
            problemas.push(format!("paso {n}: no tiene ninguna operación"));
        }
        for op in &paso.ops {
            if no_compila && let Some(que) = solo_al_ejecutar(op) {
                problemas.push(format!(
                    "paso {n}: {que} en un guion que no compila: ese programa no llega a ejecutarse (garantía 7)"
                ));
            }
            if !no_compila && let Op::Rechazar { .. } = op {
                problemas.push(format!("paso {n}: `rechazar` en un guion que compila"));
            }
            if let Op::Entrar {
                firma: Some(firma), ..
            } = op
            {
                firmas.push(*firma);
                if usize::from(*firma) > lineas.len() || *firma == 0 {
                    problemas.push(format!(
                        "paso {n}: la firma, en la línea {firma}, no existe"
                    ));
                }
            }
            // Lo que entrega una función depende de su `;`: la operación no puede contar otra cosa.
            if let Op::Entregar { valor, .. } = op {
                let ultima = usize::from(alcance[linea - 1].sentencia).max(linea);
                let con_punto = lineas[ultima - 1].trim_end().ends_with(';');
                if con_punto == valor.is_some() {
                    problemas.push(format!(
                        "paso {n}: `entregar` {}: «{}»",
                        if con_punto {
                            "con `valor` en una línea que acaba en `;`"
                        } else {
                            "sin `valor` en una línea que no acaba en `;`"
                        },
                        lineas[ultima - 1].trim()
                    ));
                }
            }
            // En las cocheras no se dibuja la memoria: lo que se cuenta es lo que está escrito.
            if let Some(escrito) = escrito_en_las_vias(op, guion.escena == "vias")
                && !lineas[linea - 1].contains(escrito)
            {
                problemas.push(format!(
                    "paso {n}: la línea {linea} no dice `{escrito}` («{}»)",
                    lineas[linea - 1].trim()
                ));
            }
            // Cada variable que nombra el paso tiene que estar escrita en su línea de código (o en
            // las que siguen, si la sentencia no cabe en una). Así un paso no puede contar algo de
            // una variable que esa línea ni menciona.
            let es_navaja = lleva_navaja(op);
            let hasta = if es_navaja {
                alcance[linea - 1].cuerpo
            } else {
                alcance[linea - 1].sentencia
            };
            let tramo = linea - 1..usize::from(hasta);
            let escritas = &variables[tramo.clone()];
            let nombres = op.variables();
            for (i, v) in nombres.iter().enumerate() {
                // El cuerpo de una navaja nombra lo que lleva (`contar.n`), pero no a ella.
                let de_la_navaja = !matches!(op, Op::Llamar { .. }) && navajas.contains(v);
                // `Ladron { botin: 0, ..gato }` toma `gato.apodo` sin escribir `apodo`.
                let de_lo_demas = i > 0
                    && lineas[tramo.clone()]
                        .iter()
                        .any(|l| toma_lo_demas(l, nombres[i - 1]));
                if !de_la_navaja && !de_lo_demas && !escritas.iter().flatten().any(|x| x == v) {
                    problemas.push(format!(
                        "paso {n}: la línea {linea} no menciona `{v}` («{}»)",
                        lineas[linea - 1].trim()
                    ));
                }
            }
        }
    }

    // Las pruebas no se recorren línea a línea: empiezan todas a la vez, y de cada una se cuenta cómo acaba.
    if guion.escena == "ensayos" {
        return problemas;
    }

    // Cobertura (garantía 5): cada línea con código tiene un paso o un motivo para saltarla. Un paso
    // cubre su sentencia entera, y entrar en una función, la firma.
    let mut cubiertas = vec![false; lineas.len()];
    for inicio in guion.pasos.iter().map(|p| p.linea).chain(firmas) {
        if let Some(l) = usize::from(inicio)
            .checked_sub(1)
            .and_then(|n| alcance.get(n))
        {
            cubiertas[usize::from(inicio) - 1..usize::from(l.sentencia)].fill(true);
        }
    }
    for (i, linea) in alcance.iter().enumerate() {
        let n = (i + 1) as u16;
        let con_paso = guion.pasos.iter().any(|p| p.linea == n);
        let saltada = guion.lineas_sin_paso.iter().find(|s| s.linea == n);
        match (linea.con_codigo, saltada) {
            (true, None) if !cubiertas.get(i).copied().unwrap_or(true) => problemas.push(format!(
                "la línea {n} tiene código y ningún paso: añade un paso o ponla en lineas_sin_paso con su motivo"
            )),
            (_, Some(_)) if con_paso => problemas.push(format!(
                "la línea {n} está en lineas_sin_paso pero tiene un paso"
            )),
            (false, Some(_)) => problemas.push(format!(
                "la línea {n} está en lineas_sin_paso pero no tiene código"
            )),
            (_, Some(s)) if s.motivo.trim().is_empty() => problemas.push(format!(
                "la línea {n} está en lineas_sin_paso sin motivo"
            )),
            _ => {}
        }
    }
    problemas
}

/// Las operaciones que cuentan algo que solo pasa con el programa en marcha.
fn solo_al_ejecutar(op: &Op) -> Option<&'static str> {
    Some(match op {
        Op::Imprimir { .. } => "`imprimir`",
        Op::Panico { .. } => "`panico`",
        Op::Ensayo { .. } => "`ensayo`",
        Op::Etapa {
            etapa: Etapa::Maletin | Etapa::Ejecucion,
            ..
        } => "una `etapa` posterior a la revisión",
        _ => return None,
    })
}

/// Lo que una operación de la escena `vias` da por escrito en su línea.
fn escrito_en_las_vias(op: &Op, vias: bool) -> Option<&str> {
    match op {
        Op::Circuito { bucle, .. } => Some(bucle),
        Op::Frenar { .. } => Some("break"),
        Op::Saltar { .. } => Some("continue"),
        Op::Decidir { condicion, .. } if vias => Some(condicion),
        _ => None,
    }
}

/// ¿Rellena una ficha con lo que falta de `otra`, con `..otra`?
fn toma_lo_demas(linea: &str, otra: &str) -> bool {
    linea.split("..").skip(1).any(|detras| {
        detras
            .strip_prefix(otra)
            .is_some_and(|r| !r.starts_with(codigo::de_nombre))
    })
}

/// `G05-mover-string`: G, dos cifras, guion y palabras en minúsculas separadas por guiones.
fn id_valido(id: &str) -> bool {
    let b = id.as_bytes();
    if b.len() < 5 || b[0] != b'G' || !b[1].is_ascii_digit() || !b[2].is_ascii_digit() {
        return false;
    }
    let Some(resto) = id.get(3..).and_then(|r| r.strip_prefix('-')) else {
        return false;
    };
    resto.split('-').all(|p| {
        !p.is_empty()
            && p.bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

/// ¿Declara una *closure*?
fn lleva_navaja(op: &Op) -> bool {
    matches!(
        op,
        Op::Declarar {
            valor: Some(Valor::Navaja(_)),
            ..
        }
    )
}

/// Los nombres que aparecen en cada línea del código.
pub fn variables_por_linea(codigo: &str) -> Vec<Vec<String>> {
    let mut lineas = vec![Vec::new(); codigo.lines().count().max(1)];
    for nombre in codigo::nombres(codigo) {
        if let Some(linea) = lineas.get_mut(usize::from(nombre.linea) - 1) {
            linea.push(nombre.texto);
        }
    }
    lineas
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_las_variables_de_cada_linea() {
        let codigo =
            "fn main() {\n    let botin = 5;\n    println!(\"{botin} y {{no}} {x:?}\");\n}\n";
        let v = variables_por_linea(codigo);
        assert_eq!(v[0], vec!["fn", "main"]);
        assert_eq!(v[1], vec!["let", "botin"]);
        assert_eq!(v[2], vec!["println", "botin", "x"]);
    }

    #[test]
    fn lo_que_se_toma_de_otra_ficha() {
        assert!(toma_lo_demas(
            "let clon = Ladron { botin: 0, ..gato };",
            "gato"
        ));
        assert!(!toma_lo_demas(
            "let clon = Ladron { botin: 0, ..gatos };",
            "gato"
        ));
        assert!(!toma_lo_demas("let clon = gato;", "gato"));
    }

    #[test]
    fn ids_validos() {
        assert!(id_valido("G05-mover-string"));
        assert!(id_valido("G06-dos-pases-de-obra"));
        assert!(!id_valido("G5-mover"));
        assert!(!id_valido("G05-Mover"));
        assert!(!id_valido("G05-mover--string"));
    }
}
