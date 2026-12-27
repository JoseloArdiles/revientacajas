//! De la fuente al compilado (6.6.9): convierte cada `RetoFuente` del TOML en el `Reto` que lee el
//! núcleo.
//!
//! Tres cosas cambian por el camino: los marcadores `@@id@@` pasan a ser posiciones, cada respuesta
//! conocida lleva lo que dijo `rustc` de ella, y lo que solo sirve para comprobar el reto (la solución
//! de escribir, sus pruebas ocultas, los impostores) se queda aquí.
//!
//! Lo que dijo `rustc` sale de las instantáneas de `--verificar`. Si falta la de un reto o ya no
//! coincide con lo que declara, se usa lo declarado y se avisa: se puede ir probando un reto en la web
//! antes de verificarlo.
//!
//! **Rust que se ve aquí:** `conocida` es genérica, porque una respuesta puede ser un texto, el
//! número de una línea o varios textos en orden (parada 12). `aceptada` parte de ella con
//! `..conocida(…)` y solo cambia un campo (parada 7).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use nucleo::contenido as nc;
use nucleo::contenido::{ArchivoExtra, ClaseParte, Conocida, Cuerpo, Dictamen, ErrorRustc};
use nucleo::contenido::{ModoRespuesta, ParteFicha};
use nucleo::{ConceptoId, RetoId};
use taller::FinPrograma;

use super::Problemas;
use super::codigo;
use super::correccion;
use super::ejecucion::Diag;
use super::ensayos;
use super::escribano::Traductor;
use super::ficha;
use super::fuente::{self, *};
use super::instantaneas::{self, Instantanea, TrabajoGuardado};
use super::leer::{Contenido, RetoLeido};
use super::nombres;
use super::referencias::lineas_del_evento;
use super::salida::misma_salida;
use super::validar::codigo_canonico;

/// Un reto convertido y los errores que salen en él, para que viajen sus fichas.
#[derive(Debug, Clone, PartialEq)]
pub struct Compilado {
    pub reto: nc::Reto,
    pub codigos: BTreeSet<String>,
}

/// Convierte un reto. `instantaneas` es la carpeta con lo que dijo `rustc`
/// (`contenido/instantaneas`).
///
/// Solo falla con un contenido que no ha pasado la validación.
pub fn compilar(
    contenido: &Contenido,
    reto: &RetoLeido,
    instantaneas: &Path,
    problemas: &mut Problemas,
) -> Result<Compilado, String> {
    let f = &reto.fuente;
    let mut lo_que_dijo = LoQueDijoRustc::leer(contenido, reto, instantaneas);

    let dictamen = f
        .verificacion
        .as_ref()
        .and_then(|v| lo_que_dijo.de(nombres::ORIGINAL, Some(&v.declarado())));
    let codigo = f.codigo.as_deref().map(codigo::marcar).transpose()?;
    let ids: Vec<&str> = codigo
        .iter()
        .flat_map(|c| c.marcas.iter().map(|m| m.id.as_str()))
        .collect();
    let cuerpo = compilar_cuerpo(contenido, f, &ids, &mut lo_que_dijo, instantaneas)?;

    let compilado = nc::Reto {
        id: RetoId(f.id.clone()),
        titulo: f.titulo.clone(),
        nivel: nivel(f.nivel),
        conceptos: f.conceptos.iter().cloned().map(ConceptoId).collect(),
        plataformas: f
            .plataformas
            .as_deref()
            .unwrap_or(&[Plataforma::Web, Plataforma::Escritorio])
            .iter()
            .map(|p| match p {
                Plataforma::Web => nc::Plataforma::Web,
                Plataforma::Escritorio => nc::Plataforma::Escritorio,
            })
            .collect(),
        revision: f.revision,
        personaje: match f.personaje.unwrap_or(Personaje::Jefe) {
            Personaje::Jefe => nc::Personaje::Jefe,
            Personaje::Reme => nc::Personaje::Reme,
            Personaje::Tuerto => nc::Personaje::Tuerto,
            Personaje::Palanca => nc::Personaje::Palanca,
            Personaje::Montero => nc::Personaje::Montero,
        },
        etiquetas: f.etiquetas.clone(),
        enunciado: f.enunciado.trim().to_string(),
        enunciado_facil: f.enunciado_facil.as_ref().map(|t| t.trim().to_string()),
        codigo,
        // En un reto de escribir, los archivos llevan la solución: esos van con el taller.
        archivos: f
            .archivo
            .iter()
            .filter(|_| f.escribir.is_none())
            .map(|a| ArchivoExtra {
                ruta: a.ruta.clone(),
                codigo: a.contenido.clone(),
                biblioteca: a.biblioteca.clone(),
            })
            .collect(),
        ensayo: ensayos::ruta(f).map(|ruta| nc::Ensayo {
            ruta,
            dice: f
                .verificacion
                .as_ref()
                .filter(|v| v.se_ve)
                .and_then(|v| v.salida.clone()),
        }),
        dictamen,
        avisos: lo_que_dijo.avisos(f),
        pistas: f
            .pistas
            .iter()
            .map(|p| nc::Pista {
                texto: p.texto.clone(),
                lineas: p.lineas.clone(),
                paso_guion: p.paso_guion,
                ejemplo: p.codigo.clone().map(|codigo| nc::Ejemplo {
                    codigo,
                    salida: p.salida.clone().unwrap_or_default(),
                }),
            })
            .collect(),
        porque: f
            .porque
            .iter()
            .flat_map(|p| &p.razones)
            .map(|r| conocida(r.texto.clone(), r.correcta, &None, &r.malentendido))
            .collect(),
        explicacion: f.explicacion.trim().to_string(),
        explicacion_facil: f.explicacion_facil.as_ref().map(|t| t.trim().to_string()),
        libro: f.libro.clone(),
        guion: f.guion.clone(),
        cuerpo,
    };
    // Lo que juzga el taller no tiene instantánea: su programa lo escribe quien juega.
    let del_taller = f.escribir.as_ref().is_some_and(|t| !t.red);
    if lo_que_dijo.falta && f.salida_de.is_some() {
        problemas.error(
            &reto.ruta,
            "salida_de",
            format!(
                "falta saber qué imprime {}: ejecuta `cargo xtask contenido --verificar --aceptar` y revisa la instantánea",
                f.id
            ),
        );
    } else if lo_que_dijo.falta && !del_taller {
        problemas.aviso(
            &reto.ruta,
            "instantánea",
            "falta lo que dice rustc de este reto, o ha cambiado: ejecuta `cargo xtask contenido --verificar`",
        );
    } else {
        // Con lo que dijo rustc delante, ya se puede corregir como en el juego.
        correccion::comprobar(&compilado, &reto.ruta, problemas);
    }
    let traductor = lo_que_dijo.traductor;
    traductor.contar_lo_que_falta(f, &reto.ruta, problemas);
    Ok(Compilado {
        reto: compilado,
        codigos: traductor.codigos,
    })
}

/// El mismo nivel, en el tipo del núcleo, que no conoce el TOML.
pub fn nivel(nivel: Nivel) -> nc::Nivel {
    match nivel {
        Nivel::N1 => nc::Nivel::N1,
        Nivel::N2 => nc::Nivel::N2,
        Nivel::N3 => nc::Nivel::N3,
        Nivel::J => nc::Nivel::J,
    }
}

/// Una respuesta conocida, todavía sin lo que dijo `rustc`.
fn conocida<T>(
    valor: T,
    correcta: bool,
    comentario: &Option<String>,
    malentendido: &Option<String>,
) -> Conocida<T> {
    Conocida {
        valor,
        correcta,
        comentario: comentario.clone(),
        malentendido: malentendido.clone(),
        dictamen: None,
    }
}

fn aceptada<T>(valor: T, nota: &Option<String>, dictamen: Option<Dictamen>) -> Conocida<T> {
    Conocida {
        dictamen,
        ..conocida(valor, true, nota, &None)
    }
}

fn incorrecta<T>(
    valor: T,
    malentendido: &str,
    feedback: &str,
    dictamen: Option<Dictamen>,
) -> Conocida<T> {
    Conocida {
        dictamen,
        ..conocida(
            valor,
            false,
            &Some(feedback.to_string()),
            &Some(malentendido.to_string()),
        )
    }
}

fn salida(texto: &str, panico: bool) -> nc::Salida {
    nc::Salida {
        texto: texto.to_string(),
        panico,
    }
}

fn compilar_cuerpo(
    contenido: &Contenido,
    f: &RetoFuente,
    ids: &[&str],
    lo_que_dijo: &mut LoQueDijoRustc<'_>,
    instantaneas: &Path,
) -> Result<Cuerpo, String> {
    // Los valores de unas zonas, en el orden de las marcas del código.
    let codigo = f.codigo.as_deref().unwrap_or_default();
    let iniciales = codigo::marcadores(codigo)?;
    let en_orden = |zonas: &BTreeMap<String, String>| -> Vec<String> {
        iniciales
            .iter()
            .map(|m| {
                zonas
                    .get(&m.id)
                    .or(m.inicial.as_ref())
                    .cloned()
                    .unwrap_or_default()
            })
            .collect()
    };

    if let Some(t) = &f.opcion_multiple {
        return Ok(Cuerpo::OpcionMultiple {
            varias: t.varias,
            orden_fijo: t.orden_fijo,
            opciones: t
                .opciones
                .iter()
                .map(|o| {
                    let comentario = if o.correcta {
                        &o.al_acertar
                    } else {
                        &o.feedback
                    };
                    conocida(o.texto.clone(), o.correcta, comentario, &o.malentendido)
                })
                .collect(),
        });
    }
    if let Some(t) = &f.predecir_salida {
        let (modo, salidas) = match t.modo {
            ModoSalida::Elegir => (ModoRespuesta::Elegir, &t.candidatas),
            ModoSalida::Escribir => (ModoRespuesta::Escribir, &t.conocidas),
        };
        return Ok(Cuerpo::PredecirSalida {
            modo,
            salidas: salidas
                .iter()
                .map(|s| {
                    let salida = salida(&s.salida, s.panico);
                    incorrecta(salida, &s.malentendido, &s.feedback, None)
                })
                .collect(),
            mostrar_espacios: t.mostrar_espacios,
            mensajes: t
                .mensajes
                .iter()
                .map(|m| incorrecta(m.texto.clone(), &m.malentendido, &m.feedback, None))
                .collect(),
        });
    }
    if let Some(t) = &f.compila {
        return Ok(Cuerpo::Compila {
            pide_linea: t.pide_linea,
            motivos: t
                .motivos
                .iter()
                .map(|m| conocida(m.texto.clone(), m.correcto, &m.feedback, &m.malentendido))
                .collect(),
            salidas: t
                .salidas
                .iter()
                .map(|s| {
                    let salida = salida(&s.salida, s.panico);
                    conocida(salida, s.correcta, &s.feedback, &s.malentendido)
                })
                .collect(),
        });
    }
    if let Some(t) = &f.hueco {
        return Ok(compilar_hueco(t, lo_que_dijo));
    }
    if let Some(t) = &f.ordenar {
        return Ok(Cuerpo::Ordenar {
            fijas: t.fijas.clone(),
            libres: t.libres.clone(),
            trampas: t
                .trampas
                .iter()
                .map(|tr| {
                    let linea = nc::Linea {
                        linea: tr.sustituye,
                        texto: tr.texto.trim().to_string(),
                    };
                    let dictamen = lo_que_dijo.de(&nombres::trampa(tr), Some(&tr.declarado()));
                    incorrecta(linea, &tr.malentendido, &tr.feedback, dictamen)
                })
                .collect(),
        });
    }
    if let Some(t) = &f.arreglar {
        let (modo, arreglos) = match t.modo {
            ModoArreglar::Elegir => {
                let propuestas = t.propuestas.iter().map(|p| Conocida {
                    dictamen: lo_que_dijo.de(&nombres::propuesta(p), None),
                    ..conocida(en_orden(&p.zonas), p.correcta, &p.feedback, &p.malentendido)
                });
                (ModoRespuesta::Elegir, propuestas.collect())
            }
            ModoArreglar::Editar => {
                // El recomendado se enseña primero; los demás conservan su orden.
                let mut buenos: Vec<&Arreglo> = t.arreglos.iter().collect();
                buenos.sort_by_key(|a| !a.recomendado);
                let mut arreglos: Vec<Conocida<Vec<String>>> = buenos
                    .into_iter()
                    .map(|a| {
                        let dictamen = lo_que_dijo.de(&nombres::arreglo(a), None);
                        aceptada(en_orden(&a.zonas), &a.nota, dictamen)
                    })
                    .collect();
                arreglos.extend(t.incorrectos.iter().map(|a| {
                    let dictamen =
                        lo_que_dijo.de(&nombres::arreglo_incorrecto(a), Some(&a.declarado()));
                    incorrecta(en_orden(&a.zonas), &a.malentendido, &a.feedback, dictamen)
                }));
                (ModoRespuesta::Escribir, arreglos)
            }
        };
        return Ok(Cuerpo::Arreglar {
            modo,
            salida_esperada: t.salida_esperada.clone(),
            edicion_libre_escritorio: t.edicion_libre_escritorio,
            prohibido: t.prohibido.clone(),
            arreglos,
        });
    }
    if let Some(t) = &f.elegir_tipo {
        return Ok(Cuerpo::ElegirTipo {
            firma: t.modo == ModoElegirTipo::Firma,
            opciones: t.opciones.clone(),
            filas: t.filas.iter().map(compilar_fila).collect(),
        });
    }
    if let Some(t) = &f.encontrar_bug {
        let culpables = t
            .lineas_culpables
            .iter()
            .map(|l| conocida(*l, true, &None, &None));
        let tentadoras = t
            .lineas_tentadoras
            .iter()
            .map(|l| incorrecta(l.linea, &l.malentendido, &l.feedback, None));
        let linea = |linea: u32, texto: &str| nc::Linea {
            linea,
            texto: texto.to_string(),
        };
        let mut arreglos: Vec<Conocida<nc::Linea>> = t
            .arreglos
            .iter()
            .map(|a| {
                let dictamen = lo_que_dijo.de(&nombres::arreglo_de_linea(a), None);
                aceptada(linea(a.linea, &a.texto), &a.nota, dictamen)
            })
            .collect();
        arreglos.extend(t.arreglos_incorrectos.iter().map(|a| {
            let nombre = nombres::arreglo_de_linea_incorrecto(a);
            let dictamen = lo_que_dijo.de(&nombre, Some(&a.declarado()));
            incorrecta(
                linea(a.linea, &a.texto),
                &a.malentendido,
                &a.feedback,
                dictamen,
            )
        }));
        return Ok(Cuerpo::EncontrarBug {
            salida_esperada: t.salida_esperada.clone(),
            lineas: culpables.chain(tentadoras).collect(),
            modo: match t.modo_arreglo {
                ModoArregloBug::Elegir => ModoRespuesta::Elegir,
                ModoArregloBug::Escribir => ModoRespuesta::Escribir,
            },
            arreglos,
        });
    }
    if let Some(t) = &f.completar_match {
        return Ok(compilar_match(t, ids, lo_que_dijo));
    }
    if let Some(t) = &f.traza {
        let id = f.guion.as_deref().unwrap_or_default();
        let guion = contenido
            .guion(id)
            .ok_or_else(|| format!("no existe el guion «{id}»"))?;
        let filas = t.lineas.iter().zip(tabla_de_la_traza(guion, t)?);
        return Ok(Cuerpo::Traza {
            columnas: t.columnas.clone(),
            vocabulario: match t.vocabulario {
                fuente::Vocabulario::Propiedad => nc::Vocabulario::Propiedad,
                fuente::Vocabulario::Valores => nc::Vocabulario::Valores,
            },
            filas: filas
                .map(|(linea, valores)| nc::FilaTraza {
                    linea: *linea,
                    valores,
                })
                .collect(),
        });
    }
    if let Some(t) = &f.leer_ficha {
        return compilar_ficha(contenido, t, lo_que_dijo, instantaneas);
    }
    if let Some(t) = &f.senalar {
        let lineas = match &t.de_guion {
            None => t.lineas.clone(),
            Some(evento) => {
                let id = f.guion.as_deref().unwrap_or_default();
                let guion = contenido
                    .guion(id)
                    .ok_or_else(|| format!("no existe el guion «{id}»"))?;
                lineas_del_evento(guion, evento)
            }
        };
        return Ok(Cuerpo::Senalar {
            pregunta: t.pregunta.clone(),
            lineas,
        });
    }
    if let Some(t) = &f.escribir {
        return Ok(Cuerpo::Escribir {
            programa: t.forma != FormaEscribir::Funciones,
            con_red: t.red,
            firmas: t.firmas.clone(),
            plantilla: t.plantilla.clone(),
            pruebas: t
                .pruebas
                .iter()
                .filter(|p| p.visible)
                .map(|p| nc::Prueba {
                    nombre: p.nombre.clone(),
                    codigo: p.codigo.clone().unwrap_or_default(),
                })
                .collect(),
            aceptados: t.aceptados.clone(),
            nombres: t.nombres.clone(),
            montaje: t.montaje.clone().map(RetoId),
        });
    }
    if let Some(t) = &f.encargo {
        return Ok(Cuerpo::Encargo {
            etapa: t.etapa.clone(),
            texto: t.texto.clone(),
        });
    }
    if let Some(t) = &f.montaje {
        return Ok(Cuerpo::Montaje {
            de: t.de.clone().map(RetoId),
            programa: t.programa.clone(),
            pasos: t.pasos.iter().cloned().map(RetoId).collect(),
            invitacion: t.invitacion.clone(),
        });
    }
    Err("no tiene la tabla de su tipo".into())
}

/// Los caracteres de más que se ven en la caja de un hueco si el reto no dice su ancho.
const HOLGURA_DEL_HUECO: u32 = 2;

fn compilar_hueco(t: &Hueco, lo_que_dijo: &mut LoQueDijoRustc<'_>) -> Cuerpo {
    let canonica = |n: usize| -> &str {
        if t.enlazados {
            t.soluciones
                .first()
                .and_then(|s| s.valores.get(n))
                .map_or("", String::as_str)
        } else {
            t.huecos[n]
                .aceptadas
                .first()
                .map_or("", |a| a.texto.as_str())
        }
    };
    let huecos = t
        .huecos
        .iter()
        .enumerate()
        .map(|(n, h)| {
            let aceptadas = h.aceptadas.iter().enumerate().map(|(k, a)| {
                // La primera es la canónica: lo que dijo rustc de ella es el dictamen del reto.
                let dictamen = (k > 0)
                    .then(|| lo_que_dijo.de(&nombres::aceptada(&h.id, a), None))
                    .flatten();
                aceptada(a.texto.clone(), &a.nota, dictamen)
            });
            let mut respuestas: Vec<Conocida> = aceptadas.collect();
            respuestas.extend(h.incorrectas.iter().map(|i| {
                let dictamen = lo_que_dijo.de(&nombres::incorrecta(&h.id, i), Some(&i.declarado()));
                incorrecta(i.texto.clone(), &i.malentendido, &i.feedback, dictamen)
            }));
            nc::Hueco {
                ancho: h
                    .ancho
                    .unwrap_or(canonica(n).chars().count() as u32 + HOLGURA_DEL_HUECO),
                respuestas,
            }
        })
        .collect();
    let mut combinaciones = Vec::new();
    if t.enlazados {
        combinaciones.extend(t.soluciones.iter().enumerate().map(|(n, s)| {
            let dictamen = (n > 0)
                .then(|| lo_que_dijo.de(&nombres::solucion(n), None))
                .flatten();
            aceptada(s.valores.clone(), &s.nota, dictamen)
        }));
        combinaciones.extend(
            t.combinaciones_incorrectas
                .iter()
                .enumerate()
                .map(|(n, c)| {
                    let dictamen =
                        lo_que_dijo.de(&nombres::combinacion_incorrecta(n), Some(&c.declarado()));
                    incorrecta(c.valores.clone(), &c.malentendido, &c.feedback, dictamen)
                }),
        );
    }
    Cuerpo::Hueco {
        modo: match t.modo {
            ModoHueco::Fichas => ModoRespuesta::Elegir,
            ModoHueco::Escribir => ModoRespuesta::Escribir,
        },
        fichas: t.fichas.clone(),
        huecos,
        combinaciones,
    }
}

fn compilar_fila(fila: &FilaTipo) -> nc::FilaTipos {
    let mejor = conocida(fila.mejor.clone(), true, &None, &None);
    let validos = fila
        .validos
        .iter()
        .map(|t| conocida(t.clone(), true, &fila.nota_validos, &None));
    let desaconsejados = fila
        .desaconsejados
        .iter()
        .map(|d| incorrecta(d.tipo.clone(), &d.malentendido, &d.feedback, None));
    nc::FilaTipos {
        dato: fila.dato.clone(),
        variable: fila.variable.clone(),
        valor: fila.valor.clone(),
        tipos: std::iter::once(mejor)
            .chain(validos)
            .chain(desaconsejados)
            .collect(),
        explicacion: fila.feedback_general.clone(),
    }
}

/// Todas las combinaciones de la paleta (6.8.4), con el puesto de la ficha de cada brazo.
fn compilar_match(
    t: &CompletarMatch,
    ids: &[&str],
    lo_que_dijo: &mut LoQueDijoRustc<'_>,
) -> Cuerpo {
    // Los brazos, en el orden de las marcas del código.
    let brazos: Vec<&Brazo> = ids
        .iter()
        .filter_map(|id| t.brazos.iter().find(|b| b.id == *id))
        .collect();
    let mut puestos: Vec<Vec<u8>> = vec![Vec::new()];
    for _ in &brazos {
        puestos = puestos
            .into_iter()
            .flat_map(|combinacion| {
                (0..t.paleta.len() as u8).map(move |ficha| {
                    let mut nueva = combinacion.clone();
                    nueva.push(ficha);
                    nueva
                })
            })
            .collect();
    }
    // La canónica va la primera; las demás, en el orden de la paleta.
    let es_canonica = |combinacion: &[u8]| {
        let mut fichas = brazos.iter().zip(combinacion);
        fichas.all(|(b, p)| b.aceptadas.first() == Some(&t.paleta[usize::from(*p)]))
    };
    puestos.sort_by_key(|c| !es_canonica(c));
    let combinaciones = puestos
        .into_iter()
        .map(|combinacion| {
            let fichas = || {
                brazos
                    .iter()
                    .copied()
                    .zip(combinacion.iter().map(|p| &t.paleta[*p as usize]))
            };
            let correcta = fichas().all(|(b, ficha)| b.aceptadas.contains(ficha));
            let zonas = fichas()
                .map(|(b, ficha)| (b.id.clone(), ficha.clone()))
                .collect();
            let dictamen = (!es_canonica(&combinacion))
                .then(|| lo_que_dijo.de(&nombres::paleta(&zonas), None))
                .flatten();
            Conocida {
                dictamen,
                ..conocida(combinacion, correcta, &None, &None)
            }
        })
        .collect();
    let notas = t
        .notas
        .iter()
        .map(|(ficha, nota)| conocida(ficha.clone(), true, &Some(nota.clone()), &None));
    let malas = t.fichas.iter().map(|ficha| {
        incorrecta(
            ficha.texto.clone(),
            &ficha.malentendido,
            &ficha.feedback,
            None,
        )
    });
    Cuerpo::CompletarMatch {
        modo: match t.modo {
            ModoMatch::Paleta => ModoRespuesta::Elegir,
            ModoMatch::Escribir => ModoRespuesta::Escribir,
        },
        paleta: t.paleta.clone(),
        fichas: notas.chain(malas).collect(),
        combinaciones,
    }
}

/// La respuesta de una traza no la escribe nadie: sale del guion resuelto.
pub fn tabla_de_la_traza(guion: &memoria::Guion, t: &Traza) -> Result<Vec<Vec<String>>, String> {
    let resuelto = memoria::resolver(guion).map_err(|e| e.to_string())?;
    let pregunta = match t.vocabulario {
        fuente::Vocabulario::Propiedad => memoria::Pregunta::Propiedad,
        fuente::Vocabulario::Valores => memoria::Pregunta::Valor,
    };
    memoria::tabla(&resuelto, pregunta, &t.columnas, &t.lineas)
}

/// La ficha que se lee es de otro reto, que puede estar en otro distrito: su programa y sus errores
/// viajan aquí.
fn compilar_ficha(
    contenido: &Contenido,
    t: &LeerFicha,
    lo_que_dijo: &mut LoQueDijoRustc<'_>,
    instantaneas: &Path,
) -> Result<Cuerpo, String> {
    let otro = contenido
        .buscar(&t.de)
        .ok_or_else(|| format!("no existe el reto {}", t.de))?;
    let mut del_otro = LoQueDijoRustc::leer(contenido, otro, instantaneas);
    let declarado = otro.fuente.verificacion.as_ref().map(|v| v.declarado());
    let errores = match del_otro.de(nombres::ORIGINAL, declarado.as_ref()) {
        Some(Dictamen::NoCompila { errores }) => errores,
        _ => Vec::new(),
    };
    lo_que_dijo.falta |= del_otro.falta;
    let sus_codigos = del_otro.traductor.codigos;
    lo_que_dijo.traductor.codigos.extend(sus_codigos);
    let codigo = codigo_canonico(&otro.fuente)?.unwrap_or_default();
    let preguntas = t.preguntas.iter().map(|p| {
        let tipo = match p.tipo {
            TipoPregunta::Codigo => nc::TipoPregunta::Codigo,
            TipoPregunta::LineaPrincipal => nc::TipoPregunta::LineaPrincipal,
            TipoPregunta::LineaDeEtiqueta => nc::TipoPregunta::LineaDeEtiqueta,
            TipoPregunta::QueProponeHelp => nc::TipoPregunta::QueProponeHelp,
        };
        nc::PreguntaFicha {
            tipo,
            etiqueta: p.etiqueta.clone(),
            opciones: ficha::opciones(tipo, p.etiqueta.as_deref(), &errores, &codigo),
        }
    });
    Ok(Cuerpo::LeerFicha {
        de: RetoId(t.de.clone()),
        preguntas: preguntas.collect(),
        codigo,
        errores,
    })
}

// ---------------------------------------------------------------------------------------------
// Lo que dijo rustc
// ---------------------------------------------------------------------------------------------

/// La instantánea de un reto, para consultarla por el nombre de cada programa.
struct LoQueDijoRustc<'a> {
    guardada: Option<Instantanea>,
    traductor: Traductor<'a>,
    /// Se ha pedido algo que no está o que ya no coincide con lo que declara el reto.
    falta: bool,
}

impl<'a> LoQueDijoRustc<'a> {
    fn leer(
        contenido: &'a Contenido,
        reto: &'a RetoLeido,
        instantaneas: &Path,
    ) -> LoQueDijoRustc<'a> {
        // La de otra versión de la plantilla no vale: era otro programa.
        let programa = instantaneas::programa_de_variante(reto);
        LoQueDijoRustc {
            guardada: instantaneas::leer(&instantaneas.join(&reto.distrito), &reto.fuente.id)
                .filter(|i| i.programa == programa),
            traductor: Traductor::nuevo(&contenido.escribano, &reto.fuente),
            falta: false,
        }
    }

    fn trabajo(&self, nombre: &str) -> Option<&TrabajoGuardado> {
        let trabajos = self.guardada.iter().flat_map(|i| &i.trabajos);
        trabajos.into_iter().find(|t| t.nombre == nombre)
    }

    /// Lo que pasó con el programa `nombre`. `declarado` es lo que afirma el reto de él, si afirma
    /// algo.
    fn de(&mut self, nombre: &str, declarado: Option<&Declarado>) -> Option<Dictamen> {
        let mut guardado = self
            .trabajo(nombre)
            .and_then(dictamen_guardado)
            .filter(|dictamen| declarado.is_none_or(|d| cumple(dictamen, d)));
        match &mut guardado {
            Some(Dictamen::NoCompila { errores }) => {
                for error in errores {
                    self.traductor.traducir(error, nombre == nombres::ORIGINAL);
                }
            }
            Some(_) => {}
            None => self.falta = true,
        }
        guardado.or_else(|| declarado.and_then(dictamen_declarado))
    }

    /// Los avisos que declara el reto, con lo que dice `rustc` de ellos si se sabe.
    fn avisos(&mut self, f: &RetoFuente) -> Vec<ErrorRustc> {
        let declarados = f.verificacion.iter().flat_map(|v| &v.avisos);
        let guardados: Vec<ErrorRustc> = self
            .trabajo(nombres::ORIGINAL)
            .into_iter()
            .flat_map(|t| &t.diagnosticos)
            .filter(|d| d.es_aviso())
            .map(error_rustc)
            .collect();
        let mut avisos = Vec::new();
        for codigo in declarados {
            let mut suyos: Vec<ErrorRustc> = guardados
                .iter()
                .filter(|a| a.codigo == *codigo)
                .cloned()
                .collect();
            for aviso in &mut suyos {
                self.traductor.traducir(aviso, true);
            }
            if suyos.is_empty() {
                suyos.push(sin_detalle(codigo, 0));
            }
            avisos.extend(suyos);
        }
        avisos
    }
}

fn dictamen_guardado(trabajo: &TrabajoGuardado) -> Option<Dictamen> {
    if !trabajo.compila {
        let errores = trabajo.diagnosticos.iter().filter(|d| d.es_error());
        return Some(Dictamen::NoCompila {
            errores: errores.map(error_rustc).collect(),
        });
    }
    let salida = trabajo.salida.clone().unwrap_or_default();
    Some(match trabajo.fin.as_ref()? {
        FinPrograma::Termina | FinPrograma::Codigo { .. } => Dictamen::Compila { salida },
        FinPrograma::Panico { mensaje, linea, .. } => Dictamen::Panico {
            linea: linea.unwrap_or_default(),
            mensaje: mensaje.clone(),
            salida,
        },
        FinPrograma::SinTiempo
        | FinPrograma::EsperaEntrada
        | FinPrograma::PilaAgotada
        | FinPrograma::SinMemoria
        | FinPrograma::SalidaDemasiadoLarga
        | FinPrograma::Otro { .. } => Dictamen::NoTermina,
    })
}

/// Un mensaje guardado, todavía sin traducir.
fn error_rustc(diagnostico: &Diag) -> ErrorRustc {
    let mensaje = ParteFicha::nueva(ClaseParte::Mensaje, &diagnostico.mensaje);
    ErrorRustc {
        codigo: diagnostico.codigo_o_sintaxis(),
        linea: diagnostico.linea.unwrap_or_default(),
        texto: diagnostico.texto.clone(),
        partes: std::iter::once(mensaje)
            .chain(diagnostico.partes.iter().cloned())
            .collect(),
    }
}

/// Lo que se sabe de un error antes de verificar el reto.
fn sin_detalle(codigo: &str, linea: u32) -> ErrorRustc {
    ErrorRustc {
        codigo: codigo.into(),
        linea,
        texto: String::new(),
        partes: Vec::new(),
    }
}

fn dictamen_declarado(d: &Declarado) -> Option<Dictamen> {
    let salida = d.salida.clone().unwrap_or_default();
    match d.resultado? {
        Resultado::Compila => Some(Dictamen::Compila { salida }),
        Resultado::NoCompila => Some(Dictamen::NoCompila {
            errores: d
                .errores
                .iter()
                .map(|e| sin_detalle(&e.codigo, e.linea))
                .collect(),
        }),
        Resultado::Panico => {
            let panico = d.panico.as_ref()?;
            Some(Dictamen::Panico {
                linea: panico.linea,
                mensaje: panico.mensaje.clone(),
                salida,
            })
        }
        Resultado::PruebasPasan | Resultado::PruebasFallan => None,
    }
}

/// ¿Es lo que declara el reto? Lo que no declara no cuenta, como en `--verificar`.
fn cumple(dictamen: &Dictamen, declarado: &Declarado) -> bool {
    let misma = |salida: &str| {
        declarado
            .salida
            .as_ref()
            .is_none_or(|d| misma_salida(d, salida))
    };
    match (declarado.resultado, dictamen) {
        (None, _) => true,
        (Some(Resultado::Compila), Dictamen::Compila { salida }) => misma(salida),
        (Some(Resultado::NoCompila), Dictamen::NoCompila { errores }) => {
            let reales: BTreeSet<(&str, u32)> = errores
                .iter()
                .map(|e| (e.codigo.as_str(), e.linea))
                .collect();
            let declarados: BTreeSet<(&str, u32)> = declarado
                .errores
                .iter()
                .map(|e| (e.codigo.as_str(), e.linea))
                .collect();
            reales == declarados
        }
        (
            Some(Resultado::Panico),
            Dictamen::Panico {
                linea,
                mensaje,
                salida,
            },
        ) => {
            misma(salida)
                && declarado
                    .panico
                    .as_ref()
                    .is_none_or(|p| p.linea == *linea && p.mensaje.trim() == mensaje.trim())
        }
        _ => false,
    }
}
