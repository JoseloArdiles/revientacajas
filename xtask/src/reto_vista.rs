//! `cargo xtask reto vista ID` (plan 6.8.9): un reto en la terminal, tal como se verá en el juego y de una sola vez. La
//! pregunta, lo que se ofrece, las pistas, lo que se dice de cada respuesta y la explicación, sin tener que contestar.
//!
//! Para contestarlo está `reto jugar`; para verlo dibujado, la página `/dev/reto/ID`, cuya dirección va al final.

use std::fmt::Write as _;
use std::path::Path;

use nucleo::contenido::{Dictamen, ModoRespuesta, Salida};
use nucleo::evaluar::{evaluar, sin_responder, soluciones};
use nucleo::{Baraja, Ficha, Respuesta, Reto, Veredicto, VistaCuerpo, VistaReto};
use xtask::contenido::jugar::{self, Mesa};
use xtask::contenido::leer::{Contenido, RetoLeido};
use xtask::contenido::{Problemas, compilar};

/// Con esta baraja salen las opciones en la página: así están en el mismo orden en los dos sitios.
const BARAJA: Baraja = Baraja(1);
const PISTAS: [&str; 3] = ["Estetoscopio", "Rayos X", "Chuleta"];

/// Compila el reto, con sus instantáneas de `rustc`, y lo describe.
pub fn de(
    contenido: &Contenido,
    leido: &RetoLeido,
    problemas: &mut Problemas,
    repo: &Path,
) -> Result<String, String> {
    let instantaneas = repo.join("contenido/instantaneas");
    let compilado = compilar::compilar(contenido, leido, &instantaneas, problemas)
        .map_err(|e| format!("{}: {e}", leido.ruta))?;
    describir(&compilado.reto)
}

fn describir(reto: &Reto) -> Result<String, String> {
    let vista = VistaReto::de(reto, BARAJA);
    let mut texto = en_la_mesa(|mesa| jugar::presentar(reto, &vista, mesa))?;

    for (titulo, cosas) in lo_que_se_ofrece(&vista.cuerpo) {
        apartado(&mut texto, &titulo, &cosas);
    }
    let pistas = reto.pistas.iter().zip(PISTAS).map(|(pista, nombre)| {
        let mut entera = format!("{nombre}. {}", pista.texto);
        if !pista.lineas.is_empty() {
            let lineas: Vec<String> = pista.lineas.iter().map(u32::to_string).collect();
            let _ = write!(entera, "\nMarca las líneas: {}.", lineas.join(", "));
        }
        if let (Some(paso), Some(guion)) = (pista.paso_guion, &reto.guion) {
            let _ = write!(entera, "\nAbre la lámina {guion} por el paso {paso}.");
        }
        if let Some(ejemplo) = &pista.ejemplo {
            let _ = write!(
                entera,
                "\n{}\n{}",
                ejemplo.codigo.trim_end(),
                ejemplo.salida
            );
        }
        entera
    });
    apartado(&mut texto, "Las pistas", &pistas.collect::<Vec<_>>());

    let mut dichas = Vec::new();
    for (que, respuesta) in respuestas_sueltas(reto, &vista.cuerpo) {
        let dice = evaluar(reto, BARAJA, &respuesta).map_err(|e| e.to_string())?;
        let mut dicha = format!("{que}\n{}", en_corto(dice.veredicto));
        for parte in dice.partes.iter().chain(&dice.conjunto) {
            if let Some(comentario) = &parte.comentario {
                let _ = write!(dicha, " {}", comentario.trim());
            }
            if let Some(idea) = &parte.malentendido {
                let _ = write!(dicha, " [{idea}]");
            }
        }
        dichas.push(dicha);
    }
    apartado(&mut texto, "Lo que se dice de cada respuesta", &dichas);
    let razones = reto.porque.iter().map(|razon| {
        let vale = if razon.correcta { "Bien." } else { "No." };
        let comentario = razon.comentario.as_deref().unwrap_or_default();
        format!("{}\n{vale} {comentario}", razon.valor)
    });
    apartado(
        &mut texto,
        "Y después, «¿Por qué?»",
        &razones.collect::<Vec<_>>(),
    );

    // Lo que se ve al acertar. Lo que solo se corrige en el taller se cuenta sin respuesta.
    let mejor = soluciones(reto, BARAJA).ok().and_then(|todas| {
        let mejor = todas.into_iter().next()?;
        evaluar(reto, BARAJA, &mejor.respuesta).ok()
    });
    let mut explicacion = match mejor {
        Some(explicacion) => explicacion,
        None => sin_responder(reto, BARAJA).map_err(|e| e.to_string())?,
    };
    // Diez casillas bien, sin nada que decir de ninguna, solo son ruido.
    if explicacion.partes.iter().all(|p| p.comentario.is_none()) {
        explicacion.partes.clear();
    }
    texto += "── Al acertar ──\n";
    texto += &en_la_mesa(|mesa| jugar::explicar(&explicacion, &vista, mesa))?;
    let _ = write!(
        texto,
        "\nDibujado, con `npm run dev` en marcha dentro de `app`:\n  http://localhost:5173/dev/reto/{}\n",
        reto.id.0
    );
    Ok(texto)
}

/// Lo que escribe `jugar` en la terminal, en un texto. Aquí no se pregunta nada: no hay de dónde leer.
fn en_la_mesa(hablar: impl FnOnce(&mut Mesa<'_>) -> std::io::Result<()>) -> Result<String, String> {
    let mut escrito = Vec::new();
    let mut mesa = Mesa {
        entrada: &mut std::io::empty(),
        salida: &mut escrito,
    };
    hablar(&mut mesa).map_err(|e| e.to_string())?;
    String::from_utf8(escrito).map_err(|e| e.to_string())
}

/// Un título y sus cosas, numeradas si hay más de una. Las líneas que siguen a la primera van metidas hacia dentro.
fn apartado(texto: &mut String, titulo: &str, cosas: &[String]) {
    if cosas.is_empty() {
        return;
    }
    let _ = writeln!(texto, "── {titulo} ──");
    for (cosa, n) in cosas.iter().zip(1..) {
        let (principio, margen) = match cosas.len() {
            1 => ("  ".to_string(), "  "),
            _ => (format!("{n:>3}. "), "     "),
        };
        let mut lineas = cosa.trim_end().lines();
        let primera = lineas.next().unwrap_or("(nada)");
        let _ = writeln!(texto, "{principio}{primera}");
        for linea in lineas {
            let _ = writeln!(texto, "{margen}{linea}");
        }
    }
    texto.push('\n');
}

fn en_corto(veredicto: Veredicto) -> &'static str {
    match veredicto {
        Veredicto::Abierta => "Bien.",
        Veredicto::AbiertaConNota => "Bien, con nota.",
        Veredicto::Casi => "Casi.",
        Veredicto::Alarma => "No.",
        Veredicto::Desconocida => "No se sabe: la probaría el taller.",
        Veredicto::NoLoSe => "Sin responder.",
    }
}

fn salida(s: &Salida) -> String {
    let detenido = if s.panico {
        "(y se detiene con un error)"
    } else {
        ""
    };
    format!("{}{detenido}", s.texto).trim_end().to_string()
}

fn ficha(fichas: &[Ficha]) -> String {
    let texto: String = fichas.iter().map(|f| f.texto.as_str()).collect();
    texto.trim().to_string()
}

/// Con qué se contesta: cada lista, con lo que se pide.
fn lo_que_se_ofrece(cuerpo: &VistaCuerpo) -> Vec<(String, Vec<String>)> {
    let una = |titulo: &str, cosas: Vec<String>| vec![(titulo.to_string(), cosas)];
    match cuerpo {
        VistaCuerpo::OpcionMultiple { varias, opciones } => una(
            if *varias {
                "Todas las que valen"
            } else {
                "Una combinación"
            },
            opciones.clone(),
        ),
        VistaCuerpo::PredecirSalida {
            modo: ModoRespuesta::Elegir,
            salidas,
            ..
        } => una(
            "Qué aparece en la pantalla",
            salidas.iter().map(salida).collect(),
        ),
        VistaCuerpo::PredecirSalida { mensajes, .. } => vec![
            una_frase("Se escribe lo que aparece en la pantalla."),
            ("Si se detiene, con qué mensaje".into(), mensajes.clone()),
        ],
        VistaCuerpo::Compila {
            pide_linea,
            salidas,
            motivos,
        } => vec![
            (
                "Si compila, qué imprime".into(),
                salidas.iter().map(salida).collect(),
            ),
            (
                match pide_linea {
                    true => "Si no compila, en qué línea y por qué".into(),
                    false => "Si no compila, por qué".into(),
                },
                motivos.clone(),
            ),
        ],
        VistaCuerpo::Hueco { modo, fichas, .. } => una(
            match modo {
                ModoRespuesta::Elegir => "Las fichas para los huecos",
                ModoRespuesta::Escribir => "Se escribe en los huecos. A quien no quiera teclear",
            },
            fichas.clone(),
        ),
        VistaCuerpo::Ordenar { fijas, lineas } => vec![
            (
                "Ya colocadas".into(),
                fijas
                    .iter()
                    .map(|f| format!("{}\n(con {} antes)", ficha(&f.fichas), f.van_antes))
                    .collect(),
            ),
            (
                "Las líneas que hay que ordenar".into(),
                lineas.iter().map(|l| ficha(l)).collect(),
            ),
        ],
        VistaCuerpo::ElegirTipo {
            opciones, filas, ..
        } => vec![
            (
                "A qué hay que ponerle tipo".into(),
                filas
                    .iter()
                    .map(|f| format!("{}: `{}` = {}", f.dato, f.variable, f.valor))
                    .collect(),
            ),
            ("Los tipos".into(), opciones.clone()),
        ],
        VistaCuerpo::LeerFicha { errores, preguntas } => {
            let errores = errores.iter().map(|e| e.texto.clone()).collect();
            let mut todas = una("Lo que dice `rustc`", errores);
            todas.extend(preguntas.iter().map(|p| {
                let etiqueta = p.etiqueta.as_deref().unwrap_or_default();
                let titulo = format!("{:?} {etiqueta}", p.pregunta);
                (titulo.trim().to_string(), p.opciones.clone())
            }));
            todas
        }
        VistaCuerpo::Senalar { pregunta, .. } => vec![una_frase(pregunta)],
        VistaCuerpo::Arreglar {
            zonas,
            arreglos,
            salida_esperada,
            errores,
            ..
        } => vec![
            (
                "Lo que dice `rustc`".into(),
                errores.iter().map(|e| e.texto.clone()).collect(),
            ),
            (
                "Tiene que imprimir".into(),
                vec![salida_esperada.trim_end().to_string()],
            ),
            (
                "Lo que se puede cambiar".into(),
                zonas.iter().map(|z| z.texto.clone()).collect(),
            ),
            (
                "Los arreglos".into(),
                arreglos.iter().map(|a| a.join("  ·  ")).collect(),
            ),
        ],
        VistaCuerpo::EncontrarBug {
            salida_esperada,
            salida: hace,
            arreglos,
            ..
        } => vec![
            (
                "Tendría que imprimir".into(),
                vec![salida_esperada.trim_end().to_string()],
            ),
            ("Y hace esto".into(), vec![salida(hace)]),
            (
                "Se señala la línea, y queda así".into(),
                arreglos.iter().map(|a| a.trim().to_string()).collect(),
            ),
        ],
        VistaCuerpo::CompletarMatch { paleta, .. } => {
            una("Los patrones para los brazos", paleta.clone())
        }
        VistaCuerpo::Traza {
            columnas,
            lineas,
            estados,
        } => {
            let lineas: Vec<String> = lineas.iter().map(u32::to_string).collect();
            vec![
                una_frase(&format!(
                    "La tabla: {}, después de las líneas {}.",
                    columnas.join(" y "),
                    lineas.join(", ")
                )),
                ("En cada casilla".into(), estados.clone()),
            ]
        }
        VistaCuerpo::Escribir { plantilla, nombres } => vec![
            una_frase("Se escribe el programa entero."),
            ("Se empieza con".into(), plantilla.iter().cloned().collect()),
            ("Tiene que usar".into(), nombres.clone()),
        ],
        VistaCuerpo::Pendiente => vec![una_frase("Se juega en el taller del escritorio.")],
    }
}

fn una_frase(frase: &str) -> (String, Vec<String>) {
    ("Cómo se contesta".into(), vec![frase.to_string()])
}

/// Las respuestas que son una sola elección, con su texto. Las que juntan varias cosas (una tabla, un orden, dos
/// huecos) son demasiadas: de esas solo se enseña la buena.
fn respuestas_sueltas(reto: &Reto, cuerpo: &VistaCuerpo) -> Vec<(String, Respuesta)> {
    let puestos = |textos: Vec<String>, respuesta: fn(u8) -> Respuesta| {
        let con_puesto = textos.into_iter().zip(0..);
        con_puesto
            .map(|(texto, n)| (texto, respuesta(n)))
            .collect::<Vec<_>>()
    };
    let valores = |textos: &[String], respuesta: fn(Vec<String>) -> Respuesta| {
        let una = |texto: &String| (texto.clone(), respuesta(vec![texto.clone()]));
        textos.iter().map(una).collect::<Vec<_>>()
    };
    match cuerpo {
        VistaCuerpo::OpcionMultiple { varias, opciones } => puestos(
            opciones.clone(),
            match varias {
                true => |n| Respuesta::Opciones { indices: vec![n] },
                false => |indice| Respuesta::Opcion { indice },
            },
        ),
        VistaCuerpo::PredecirSalida { salidas, .. } => {
            puestos(salidas.iter().map(salida).collect(), |indice| {
                Respuesta::Opcion { indice }
            })
        }
        VistaCuerpo::Compila {
            pide_linea,
            salidas,
            motivos,
        } => {
            let compila = salidas.iter().map(|s| format!("Compila: {}", salida(s)));
            let mut todas = puestos(compila.collect(), |salida| Respuesta::Compila { salida });
            // La línea, siempre la buena: lo que se mira aquí es lo que se dice del motivo.
            let linea = match &reto.dictamen {
                Some(Dictamen::NoCompila { errores }) => errores.first().map(|e| e.linea),
                _ => None,
            };
            let linea = pide_linea.then_some(linea.unwrap_or(1));
            todas.extend(motivos.iter().zip(0..).map(|(motivo, n)| {
                let respuesta = Respuesta::NoCompila { motivo: n, linea };
                (format!("No compila: {motivo}"), respuesta)
            }));
            todas
        }
        VistaCuerpo::Arreglar { arreglos, .. } => {
            let arreglos = arreglos.iter().map(|a| a.join("  ·  "));
            puestos(arreglos.collect(), |indice| Respuesta::Opcion { indice })
        }
        VistaCuerpo::Hueco { fichas, huecos, .. } if huecos.len() == 1 => {
            valores(fichas, |valores| Respuesta::Huecos { valores })
        }
        VistaCuerpo::CompletarMatch { paleta, brazos, .. } if brazos.len() == 1 => {
            valores(paleta, |patrones| Respuesta::Brazos { patrones })
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use nucleo::contenido::{CodigoMarcado, Conocida, Cuerpo, ErrorRustc, Pista};

    fn conocida<T>(valor: T, correcta: bool, comentario: &str) -> Conocida<T> {
        Conocida {
            valor,
            correcta,
            comentario: Some(comentario.into()),
            malentendido: (!correcta).then(|| "sin-mut".into()),
            dictamen: None,
        }
    }

    fn reto(cuerpo: Cuerpo, dictamen: Dictamen) -> Reto {
        let pista = |texto: &str, lineas| Pista {
            texto: texto.into(),
            lineas,
            paso_guion: None,
            ejemplo: None,
        };
        Reto {
            id: nucleo::RetoId("R99.1".into()),
            titulo: "De prueba".into(),
            nivel: nucleo::contenido::Nivel::N1,
            conceptos: Vec::new(),
            plataformas: Vec::new(),
            revision: 1,
            personaje: nucleo::contenido::Personaje::Jefe,
            etiquetas: Vec::new(),
            enunciado: "¿Qué pasa aquí?".into(),
            enunciado_facil: None,
            codigo: Some(CodigoMarcado {
                texto: "fn main() {\n    let a = 1;\n    a = 2;\n}\n".into(),
                marcas: Vec::new(),
            }),
            archivos: Vec::new(),
            ensayo: None,
            dictamen: Some(dictamen),
            avisos: Vec::new(),
            pistas: vec![pista("Escucha.", vec![]), pista("Mira.", vec![2, 3])],
            porque: vec![conocida("Porque está lacrada".into(), true, "Eso es.")],
            explicacion: "Falta `mut`.".into(),
            explicacion_facil: None,
            libro: "3.1".into(),
            guion: None,
            cuerpo,
        }
    }

    #[test]
    fn ensenna_la_pregunta_las_pistas_y_lo_que_se_dice_de_cada_respuesta() {
        let opciones = vec![
            conocida("No compila".to_string(), true, "Está lacrada."),
            conocida("Compila".to_string(), false, "Tentaba."),
        ];
        let cuerpo = Cuerpo::OpcionMultiple {
            varias: false,
            orden_fijo: true,
            opciones,
        };
        let texto = describir(&reto(
            cuerpo,
            Dictamen::Compila {
                salida: String::new(),
            },
        ));
        let texto = texto.unwrap();
        for trozo in [
            "R99.1 «De prueba»",
            "   3      a = 2;",
            "── Una combinación ──\n  1. No compila\n  2. Compila\n",
            "  1. Estetoscopio. Escucha.\n  2. Rayos X. Mira.\n     Marca las líneas: 2, 3.\n",
            "  1. No compila\n     Bien. Está lacrada.\n",
            "  2. Compila\n     No. Tentaba. [sin-mut]\n",
            "  Porque está lacrada\n  Bien. Eso es.\n",
            "Falta `mut`.",
            "La respuesta buena:\nNo compila\n",
            "http://localhost:5173/dev/reto/R99.1",
        ] {
            assert!(texto.contains(trozo), "falta «{trozo}» en:\n{texto}");
        }
    }

    #[test]
    fn de_un_programa_que_no_compila_ensenna_los_dos_lados() {
        let cuerpo = Cuerpo::Compila {
            pide_linea: true,
            motivos: vec![conocida("Falta un `mut`".into(), true, "Justo.")],
            salidas: vec![conocida(
                Salida {
                    texto: "2\n".into(),
                    panico: false,
                },
                false,
                "No llega.",
            )],
        };
        let errores = vec![ErrorRustc {
            codigo: "E0384".into(),
            linea: 3,
            texto: "error[E0384]".into(),
            partes: Vec::new(),
        }];
        let texto = describir(&reto(cuerpo, Dictamen::NoCompila { errores })).unwrap();
        for trozo in [
            "── Si compila, qué imprime ──\n  2\n",
            "── Si no compila, en qué línea y por qué ──\n  Falta un `mut`\n",
            "Compila: 2\n     No. No llega.",
            "No compila: Falta un `mut`\n     Bien.",
        ] {
            assert!(texto.contains(trozo), "falta «{trozo}» en:\n{texto}");
        }
    }
}
