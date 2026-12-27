//! Corregir una respuesta (plan maestro 6.7).
//!
//! La interfaz manda una [`Respuesta`] y recibe una [`Explicacion`]: nunca compara nada por su cuenta.
//! Aquí se decide **qué ha pasado**; lo que cuesta un fallo lo decide la partida.
//!
//! El orden es siempre el mismo:
//!
//! 1. ¿Tiene sentido la respuesta para este reto? Si no, es un error y la partida no cambia.
//! 2. Se corrige cada cosa que se ha enviado: cada opción, cada hueco, cada línea ([`Parte`]).
//! 3. La peor de todas da el [`Veredicto`].
//!
//! La explicación llega siempre, se acierte o no.
//!
//! **Rust que se ve aquí:** `corregir` hace un `match` sobre la pareja que forman el reto y la
//! respuesta; las que no casan son un error (parada 8). La peor parte sale con `max()`: [`Estado`]
//! deriva `Ord` y sus variantes van de mejor a peor (parada 12).

use serde::Serialize;

use crate::baraja::Baraja;
use crate::contenido::{Conocida, Cuerpo, Dictamen, ErrorRustc, ModoRespuesta, Reto, Salida};
use crate::error::ErrorNucleo;

mod arreglos;
mod brazos;
pub(crate) mod hueco;
pub(crate) mod ofrecer;
pub(crate) mod ordenar;
mod parejas;
mod programa;
mod salida;
pub(crate) mod taller;
pub(crate) mod traza;

pub use salida::{LineaComparada, Trozo, comparar_salidas, misma_salida, normalizar_salida};
pub use taller::{ParaElTaller, para_el_taller};

/// Lo que responde quien juega. Cada tipo de reto tiene su forma.
///
/// Los índices empiezan en 0 y siguen el orden **en que se ven** las opciones, que están barajadas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Respuesta {
    /// Una opción: opción múltiple (T01) o la salida del programa al elegir (T02).
    Opcion { indice: u8 },
    /// Todas las que valen: opción múltiple con varias correctas (T01).
    Opciones { indices: Vec<u8> },
    /// La salida del programa, escrita (T02).
    Texto {
        texto: String,
        /// «Y se detiene con un error».
        panico: bool,
        /// Con qué mensaje, si se ha marcado que se detiene.
        #[serde(skip_serializing_if = "Option::is_none")]
        mensaje: Option<u8>,
    },
    /// «Compila» (T03) y esto es lo que pasa al ejecutarlo.
    Compila { salida: u8 },
    /// «No compila» (T03), por qué y, si se pide, en qué línea.
    NoCompila { motivo: u8, linea: Option<u32> },
    /// Lo que va en cada hueco (T04).
    Huecos { valores: Vec<String> },
    /// Las líneas elegidas, de arriba abajo (T05). Las fijas no se mandan.
    Orden { lineas: Vec<u8> },
    /// El tipo de cada fila (T07).
    Tipos { por_fila: Vec<String> },
    /// La opción elegida en cada pregunta sobre la ficha del Escribano (T11).
    Preguntas { por_pregunta: Vec<u8> },
    /// Las líneas señaladas, numeradas desde 1 (T12).
    Lineas { lineas: Vec<u32> },
    /// Lo que queda en cada zona del programa (T06). Al elegir entre arreglos se manda `Opcion`.
    Zonas { valores: Vec<String> },
    /// La línea culpable y la línea entera, ya arreglada (T08).
    Bug { linea: u32, arreglo: String },
    /// El patrón de cada brazo (T09).
    Brazos { patrones: Vec<String> },
    /// La tabla de la traza, fila a fila (T10).
    Casillas { valores: Vec<Vec<String>> },
    /// Un programa entero: escrito «con red» (T13) o, en el escritorio, arreglado a mano (T06).
    Programa { texto: String },
}
json::variantes! {
    Respuesta {
        Opcion { indice }, Opciones { indices }, Texto { texto, panico; mensaje }, Compila { salida },
        NoCompila { motivo, linea }, Huecos { valores }, Orden { lineas }, Tipos { por_fila },
        Preguntas { por_pregunta }, Lineas { lineas }, Zonas { valores }, Bug { linea, arreglo },
        Brazos { patrones }, Casillas { valores }, Programa { texto },
    }
}

/// Cómo ha ido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Veredicto {
    /// Bien.
    Abierta,
    /// Vale, pero había algo mejor.
    AbiertaConNota,
    /// «¿Compila?» con el primer paso bien y el segundo mal (canon K34).
    Casi,
    /// Mal.
    Alarma,
    /// No está entre las respuestas conocidas y aquí no hay compilador para probarla: ni acierto ni
    /// fallo (canon K41).
    Desconocida,
    /// Se pulsó «No lo sé todavía».
    NoLoSe,
}

/// Todo lo que se cuenta después de responder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Explicacion {
    pub veredicto: Veredicto,
    /// Una por cada cosa enviada, en el mismo orden: por opción, por hueco, por fila... En
    /// «¿Compila?», el lado, lo elegido en el segundo paso y la línea si se pide.
    pub partes: Vec<Parte>,
    /// Lo que se dice de la respuesta entera: «Faltan 2 líneas».
    pub conjunto: Option<Parte>,
    /// Al fallar una salida, la real junto a la respondida. Vacía en los demás casos.
    pub diferencias: Vec<LineaComparada>,
    /// Las respuestas que valen. La primera es la mejor.
    pub soluciones: Vec<Solucion>,
    /// Lo que pasa de verdad con el programa del reto.
    pub dictamen: Option<Dictamen>,
    /// Los avisos del compilador, que van como nota al margen.
    pub avisos: Vec<ErrorRustc>,
    /// La explicación del Escribano, en Markdown.
    pub explicacion: String,
    /// La de «Lectura fácil», si la hay: la interfaz enseña una de las dos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicacion_facil: Option<String>,
    /// El guion de su lámina.
    pub guion: Option<String>,
    /// La corrección de la pregunta del porqué, si la hubo.
    pub porque: Option<RespuestaPorque>,
}

/// Lo que se cuenta de la razón elegida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct RespuestaPorque {
    /// Si no lo está, la rueda «encaja con dudas».
    pub bien: bool,
    pub comentario: Option<String>,
    pub razon_buena: String,
}

/// La corrección de una de las cosas enviadas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Parte {
    pub estado: Estado,
    /// Por qué está bien, qué sería mejor o por qué tentaba. En Markdown en línea.
    pub comentario: Option<String>,
    /// El malentendido que delata.
    pub malentendido: Option<String>,
    /// Lo que pasa al compilar el programa con esto, si se comprobó.
    pub dictamen: Option<Dictamen>,
}

/// De mejor a peor: el veredicto sale de la peor de las partes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Estado {
    Bien,
    /// Vale, pero no es lo mejor.
    BienConNota,
    Desconocida,
    Mal,
}

/// Una respuesta que vale, lista para enseñarla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Solucion {
    pub respuesta: Respuesta,
    pub comentario: Option<String>,
}

impl Estado {
    fn segun(bien: bool) -> Estado {
        if bien { Estado::Bien } else { Estado::Mal }
    }
}

impl Parte {
    fn nueva(estado: Estado, comentario: Option<String>) -> Parte {
        Parte {
            estado,
            comentario,
            malentendido: None,
            dictamen: None,
        }
    }

    /// Lo que el contenido ya sabe de una respuesta: bien o mal.
    fn de<T>(conocida: &Conocida<T>) -> Parte {
        Parte {
            estado: Estado::segun(conocida.correcta),
            comentario: conocida.comentario.clone(),
            malentendido: conocida.malentendido.clone(),
            dictamen: conocida.dictamen.clone(),
        }
    }

    /// Como [`Parte::de`], cuando el comentario de una correcta dice qué sería mejor.
    fn con_nota<T>(conocida: &Conocida<T>) -> Parte {
        let mut parte = Parte::de(conocida);
        if conocida.correcta && conocida.comentario.is_some() {
            parte.estado = Estado::BienConNota;
        }
        parte
    }
}

/// Lo que cambia de un tipo a otro al corregir. Lo común lo pone [`evaluar`].
#[derive(Default)]
struct Correccion {
    partes: Vec<Parte>,
    conjunto: Option<Parte>,
    diferencias: Vec<LineaComparada>,
}

impl From<Vec<Parte>> for Correccion {
    fn from(partes: Vec<Parte>) -> Correccion {
        Correccion {
            partes,
            ..Correccion::default()
        }
    }
}

// ---------------------------------------------------------------------------------------------
// La puerta de entrada
// ---------------------------------------------------------------------------------------------

/// Corrige una respuesta. `baraja` es la de la rueda: dice en qué orden se veían las opciones.
///
/// Es un error si la respuesta no tiene la forma que pide el reto. No es lo mismo que una respuesta
/// mala: con la interfaz bien hecha, no pasa nunca.
///
/// ```
/// use nucleo::evaluar::evaluar;
/// use nucleo::{Baraja, Catalogo, Respuesta, RetoId, Veredicto};
///
/// let catalogo = Catalogo::de_ejemplo();
/// let reto = catalogo.reto(&RetoId("R06.51".into())).unwrap(); // no compila: E0499
/// let dice_que_compila = Respuesta::Compila { salida: 0 };
/// let explicacion = evaluar(reto, Baraja(1), &dice_que_compila).unwrap();
/// assert_eq!(explicacion.veredicto, Veredicto::Alarma);
/// ```
pub fn evaluar(
    reto: &Reto,
    baraja: Baraja,
    respuesta: &Respuesta,
) -> Result<Explicacion, ErrorNucleo> {
    let Correccion {
        partes,
        conjunto,
        diferencias,
    } = corregir(reto, baraja, respuesta)?;
    let peor = match &reto.cuerpo {
        // Una casilla mal no estropea la tabla: lo que cuenta es cuántas hay bien.
        Cuerpo::Traza { .. } => conjunto.as_ref().map(|p| p.estado),
        _ => partes.iter().chain(&conjunto).map(|p| p.estado).max(),
    };
    let veredicto = match peor {
        None | Some(Estado::Bien) => Veredicto::Abierta,
        Some(Estado::BienConNota) => Veredicto::AbiertaConNota,
        Some(Estado::Desconocida) => Veredicto::Desconocida,
        Some(Estado::Mal) => match &reto.cuerpo {
            Cuerpo::Compila { .. } if partes[0].estado == Estado::Bien => Veredicto::Casi,
            _ => Veredicto::Alarma,
        },
    };
    Ok(Explicacion {
        veredicto,
        partes,
        conjunto,
        diferencias,
        ..sin_responder(reto, baraja)?
    })
}

/// Lo que se cuenta a quien pulsa «No lo sé todavía»: todo menos la corrección.
pub fn sin_responder(reto: &Reto, baraja: Baraja) -> Result<Explicacion, ErrorNucleo> {
    Ok(Explicacion {
        veredicto: Veredicto::NoLoSe,
        partes: Vec::new(),
        conjunto: None,
        diferencias: Vec::new(),
        soluciones: soluciones(reto, baraja)?,
        dictamen: reto.dictamen.clone(),
        avisos: reto.avisos.clone(),
        explicacion: reto.explicacion.clone(),
        explicacion_facil: reto.explicacion_facil.clone(),
        guion: reto.guion.clone(),
        porque: None,
    })
}

/// Lo que dice el núcleo de los tipos que llegan con otros paquetes.
const SIN_CORREGIR: ErrorNucleo = ErrorNucleo::NoDisponible("corregir este tipo de reto");

fn corregir(reto: &Reto, baraja: Baraja, respuesta: &Respuesta) -> Result<Correccion, ErrorNucleo> {
    match (&reto.cuerpo, respuesta) {
        // rayos-x: inicio opcion_multiple
        // T01
        (
            Cuerpo::OpcionMultiple {
                varias: false,
                orden_fijo,
                opciones,
            },
            Respuesta::Opcion { indice },
        ) => {
            let ofrecidas = ofrecer::opciones(baraja, *orden_fijo, opciones);
            Ok(vec![Parte::de(ofrecidas.elegida(*indice)?)].into())
        }
        (
            Cuerpo::OpcionMultiple {
                varias: true,
                orden_fijo,
                opciones,
            },
            Respuesta::Opciones { indices },
        ) => {
            sin_repetir(indices)?;
            let ofrecidas = ofrecer::opciones(baraja, *orden_fijo, opciones);
            let elegidas = ofrecidas.elegidas(indices)?;
            let marcadas = elegidas.iter().filter(|o| o.correcta).count();
            let faltan = opciones.iter().filter(|o| o.correcta).count() - marcadas;
            Ok(Correccion {
                partes: elegidas.into_iter().map(Parte::de).collect(),
                conjunto: si_faltan(faltan, "opción", "opciones"),
                ..Correccion::default()
            })
        }
        // rayos-x: fin
        // rayos-x: inicio predecir_salida
        // T02
        (
            Cuerpo::PredecirSalida {
                modo: ModoRespuesta::Elegir,
                salidas,
                ..
            },
            Respuesta::Opcion { indice },
        ) => {
            let real = salida_real(reto)?;
            let candidatas = ofrecer::candidatas(baraja, &real, salidas);
            corregir_salida(&real, candidatas.elegida(*indice)?)
        }
        (
            Cuerpo::PredecirSalida {
                modo: ModoRespuesta::Escribir,
                salidas,
                mensajes,
                ..
            },
            Respuesta::Texto {
                texto,
                panico,
                mensaje,
            },
        ) => {
            let real = salida_real(reto)?;
            let escrita = Salida {
                texto: texto.clone(),
                panico: *panico,
            };
            let conocida = salidas.iter().find(|s| s.valor.es_como(&escrita));
            let mut correccion = corregir_salida(
                &real,
                &conocida.cloned().unwrap_or_else(|| Conocida {
                    correcta: real.es_como(&escrita),
                    comentario: a_medias(&real, &escrita),
                    valor: escrita,
                    malentendido: None,
                    dictamen: None,
                }),
            )?;
            match (panico, mensaje) {
                (true, Some(cual)) => {
                    let ofrecidos = ofrecer::mensajes(baraja, mensaje_real(reto), mensajes);
                    correccion.partes.push(Parte::de(ofrecidos.elegida(*cual)?));
                }
                (true, None) => return Err(no_encaja("falta decir con qué mensaje se detiene")),
                (false, Some(_)) => return Err(no_encaja("si no se detiene, no hay mensaje")),
                (false, None) => {}
            }
            Ok(correccion)
        }
        // rayos-x: fin
        // rayos-x: inicio compila
        // T03
        (Cuerpo::Compila { salidas, .. }, Respuesta::Compila { salida }) => {
            let ofrecidas = ofrecer::barajadas(baraja, salidas);
            let elegida = ofrecidas.elegida(*salida)?;
            let compila = errores(reto)?.is_none();
            let mut correccion = match compila {
                true => corregir_salida(&salida_real(reto)?, elegida)?,
                false => vec![Parte::de(elegida)].into(),
            };
            let lado = Parte::nueva(Estado::segun(compila), None);
            correccion.partes.insert(0, lado);
            Ok(correccion)
        }
        (
            Cuerpo::Compila {
                pide_linea,
                motivos,
                ..
            },
            Respuesta::NoCompila { motivo, linea },
        ) => {
            let errores = errores(reto)?;
            let ofrecidos = ofrecer::barajadas(baraja, motivos);
            let mut partes = vec![
                Parte::nueva(Estado::segun(errores.is_some()), None),
                Parte::de(ofrecidos.elegida(*motivo)?),
            ];
            match (pide_linea, linea) {
                (false, None) => {}
                (true, Some(linea)) => {
                    comprobar_lineas(reto, &[*linea])?;
                    // Con dos errores, vale la línea de cualquiera.
                    let bien = errores
                        .unwrap_or_default()
                        .iter()
                        .any(|e| e.linea == *linea);
                    partes.push(Parte::nueva(Estado::segun(bien), None));
                }
                (true, None) => return Err(no_encaja("falta decir la línea del error")),
                (false, Some(_)) => return Err(no_encaja("en este reto no se pide la línea")),
            }
            Ok(partes.into())
        }
        // rayos-x: fin
        // rayos-x: inicio rellenar_hueco
        // T04
        (
            Cuerpo::Hueco {
                modo,
                fichas,
                huecos,
                combinaciones,
            },
            Respuesta::Huecos { valores },
        ) => hueco::corregir(*modo, fichas, huecos, combinaciones, valores),
        // rayos-x: fin
        // rayos-x: inicio ordenar_lineas
        // T05
        (
            Cuerpo::Ordenar {
                fijas,
                libres,
                trampas,
            },
            Respuesta::Orden { lineas },
        ) => {
            sin_repetir(lineas)?;
            ordenar::Lineas::de(reto, fijas, libres).corregir(baraja, trampas, lineas)
        }
        // rayos-x: fin
        // rayos-x: inicio elegir_tipo
        // T07
        (
            Cuerpo::ElegirTipo {
                opciones, filas, ..
            },
            Respuesta::Tipos { por_fila },
        ) => {
            misma_cantidad(filas.len(), por_fila.len(), "filas")?;
            if por_fila.iter().any(|tipo| !opciones.contains(tipo)) {
                return Err(no_encaja("ese tipo no está entre las opciones"));
            }
            let partes = filas.iter().zip(por_fila).map(|(fila, tipo)| {
                let Some(puesto) = fila.tipos.iter().position(|t| t.valor == *tipo) else {
                    // Ni siquiera compila: se explica la fila.
                    return Parte::nueva(Estado::Mal, Some(fila.explicacion.clone()));
                };
                let mut parte = Parte::de(&fila.tipos[puesto]);
                // El primero es el mejor. Los demás que valen, valen con nota.
                if parte.estado == Estado::Bien && puesto > 0 {
                    parte.estado = Estado::BienConNota;
                }
                parte
            });
            Ok(partes.collect::<Vec<_>>().into())
        }
        // rayos-x: fin
        // rayos-x: inicio leer_ficha
        // T11
        (Cuerpo::LeerFicha { preguntas, .. }, Respuesta::Preguntas { por_pregunta }) => {
            misma_cantidad(preguntas.len(), por_pregunta.len(), "preguntas")?;
            let partes: Result<Vec<Parte>, ErrorNucleo> = preguntas
                .iter()
                .zip(por_pregunta)
                .map(|(p, indice)| Ok(Parte::de(ofrecer::en_orden(&p.opciones).elegida(*indice)?)))
                .collect();
            Ok(partes?.into())
        }
        // rayos-x: fin
        // rayos-x: inicio senalar
        // T12
        (Cuerpo::Senalar { lineas: buenas, .. }, Respuesta::Lineas { lineas }) => {
            sin_repetir(lineas)?;
            comprobar_lineas(reto, lineas)?;
            let bien = |linea: &u32| buenas.contains(linea);
            let faltan = buenas.iter().filter(|l| !lineas.contains(l)).count();
            Ok(Correccion {
                partes: lineas
                    .iter()
                    .map(|l| Parte::nueva(Estado::segun(bien(l)), None))
                    .collect(),
                // Si solo había que tocar una y se tocó otra, no falta nada: está mal y ya.
                conjunto: si_faltan(
                    match lineas.iter().any(bien) {
                        true => faltan,
                        false => 0,
                    },
                    "línea",
                    "líneas",
                ),
                ..Correccion::default()
            })
        }
        // rayos-x: fin
        // rayos-x: inicio arreglar_error
        // T06
        (
            Cuerpo::Arreglar {
                modo: ModoRespuesta::Elegir,
                arreglos,
                ..
            },
            Respuesta::Opcion { indice },
        ) => {
            let ofrecidos = ofrecer::barajadas(baraja, arreglos);
            Ok(vec![Parte::de(ofrecidos.elegida(*indice)?)].into())
        }
        (
            Cuerpo::Arreglar {
                modo: ModoRespuesta::Escribir,
                prohibido,
                arreglos,
                ..
            },
            Respuesta::Zonas { valores },
        ) => arreglos::zonas(reto, prohibido, arreglos, valores),
        (
            Cuerpo::Arreglar {
                modo: ModoRespuesta::Escribir,
                edicion_libre_escritorio: true,
                prohibido,
                arreglos,
                ..
            },
            Respuesta::Programa { texto },
        ) => taller::programa_arreglado(reto, prohibido, arreglos, texto),
        // rayos-x: fin
        // rayos-x: inicio encontrar_bug
        // T08
        (
            Cuerpo::EncontrarBug {
                modo,
                lineas,
                arreglos,
                ..
            },
            Respuesta::Bug { linea, arreglo },
        ) => arreglos::bug(reto, *modo, lineas, arreglos, *linea, arreglo),
        // rayos-x: fin
        // rayos-x: inicio completar_match
        // T09
        (
            Cuerpo::CompletarMatch {
                modo,
                paleta,
                fichas,
                combinaciones,
            },
            Respuesta::Brazos { patrones },
        ) => brazos::corregir(*modo, paleta, fichas, combinaciones, patrones),
        // rayos-x: fin
        // rayos-x: inicio traza
        // T10
        (
            Cuerpo::Traza {
                columnas,
                vocabulario,
                filas,
            },
            Respuesta::Casillas { valores },
        ) => traza::corregir(columnas.len(), *vocabulario, filas, valores),
        // rayos-x: fin
        // rayos-x: inicio escribir_codigo
        // T13, solo «con red»
        (
            Cuerpo::Escribir {
                con_red: true,
                plantilla,
                aceptados,
                nombres,
                ..
            },
            Respuesta::Programa { texto },
        ) => programa::corregir(plantilla.as_deref(), aceptados, nombres, texto),
        // rayos-x: fin
        (cuerpo, _) if !cuerpo.se_corrige() => Err(SIN_CORREGIR),
        _ => Err(no_encaja("se esperaba otra clase de respuesta")),
    }
}

/// Las respuestas que valen, de la mejor a la peor.
pub fn soluciones(reto: &Reto, baraja: Baraja) -> Result<Vec<Solucion>, ErrorNucleo> {
    let una = |respuesta, comentario: &Option<String>| {
        vec![Solucion {
            respuesta,
            comentario: comentario.clone(),
        }]
    };
    Ok(match &reto.cuerpo {
        Cuerpo::OpcionMultiple {
            varias,
            orden_fijo,
            opciones,
        } => {
            let ofrecidas = ofrecer::opciones(baraja, *orden_fijo, opciones);
            if *varias {
                una(
                    Respuesta::Opciones {
                        indices: ofrecidas.correctas().map(|(indice, _)| indice).collect(),
                    },
                    &None,
                )
            } else {
                let (indice, opcion) = ofrecidas.correcta(reto)?;
                una(Respuesta::Opcion { indice }, &opcion.comentario)
            }
        }
        Cuerpo::PredecirSalida {
            modo,
            salidas,
            mensajes,
            ..
        } => {
            let real = salida_real(reto)?;
            let respuesta = match modo {
                ModoRespuesta::Elegir => Respuesta::Opcion {
                    indice: ofrecer::candidatas(baraja, &real, salidas)
                        .correcta(reto)?
                        .0,
                },
                ModoRespuesta::Escribir => Respuesta::Texto {
                    texto: real.texto,
                    panico: real.panico,
                    mensaje: match real.panico {
                        true => {
                            let ofrecidos = ofrecer::mensajes(baraja, mensaje_real(reto), mensajes);
                            Some(ofrecidos.correcta(reto)?.0)
                        }
                        false => None,
                    },
                },
            };
            una(respuesta, &None)
        }
        Cuerpo::Compila {
            pide_linea,
            motivos,
            salidas,
        } => match errores(reto)? {
            None => {
                let ofrecidas = ofrecer::barajadas(baraja, salidas);
                let (salida, conocida) = ofrecidas.correcta(reto)?;
                una(Respuesta::Compila { salida }, &conocida.comentario)
            }
            Some(errores) => {
                let ofrecidos = ofrecer::barajadas(baraja, motivos);
                let (motivo, conocida) = ofrecidos.correcta(reto)?;
                let linea = pide_linea
                    .then(|| errores.first().map(|e| e.linea))
                    .flatten();
                una(Respuesta::NoCompila { motivo, linea }, &conocida.comentario)
            }
        },
        Cuerpo::Hueco {
            huecos,
            combinaciones,
            ..
        } => alguna(reto, hueco::soluciones(huecos, combinaciones))?,
        Cuerpo::Ordenar {
            fijas,
            libres,
            trampas,
        } => una(
            Respuesta::Orden {
                lineas: ordenar::Lineas::de(reto, fijas, libres).solucion(baraja, trampas),
            },
            &None,
        ),
        Cuerpo::ElegirTipo { filas, .. } => {
            let mejores: Option<Vec<String>> = filas
                .iter()
                .map(|f| Some(f.tipos.iter().find(|t| t.correcta)?.valor.clone()))
                .collect();
            una(
                Respuesta::Tipos {
                    por_fila: mejores.ok_or_else(|| sin_correcta(reto))?,
                },
                &None,
            )
        }
        Cuerpo::LeerFicha { preguntas, .. } => {
            let buenas: Result<Vec<u8>, ErrorNucleo> = preguntas
                .iter()
                .map(|p| Ok(ofrecer::en_orden(&p.opciones).correcta(reto)?.0))
                .collect();
            una(
                Respuesta::Preguntas {
                    por_pregunta: buenas?,
                },
                &None,
            )
        }
        Cuerpo::Senalar { lineas, .. } => una(
            Respuesta::Lineas {
                lineas: lineas.clone(),
            },
            &None,
        ),
        Cuerpo::Arreglar {
            modo: ModoRespuesta::Elegir,
            arreglos,
            ..
        } => {
            let ofrecidos = ofrecer::barajadas(baraja, arreglos);
            let lista = ofrecidos.correctas().map(|(indice, arreglo)| Solucion {
                respuesta: Respuesta::Opcion { indice },
                comentario: arreglo.comentario.clone(),
            });
            alguna(reto, Some(lista.collect()))?
        }
        Cuerpo::Arreglar { arreglos, .. } => alguna(
            reto,
            arreglos::soluciones(arreglos, |zonas| Respuesta::Zonas {
                valores: zonas.clone(),
            }),
        )?,
        Cuerpo::EncontrarBug { arreglos, .. } => alguna(
            reto,
            arreglos::soluciones(arreglos, |linea| Respuesta::Bug {
                linea: linea.linea,
                arreglo: linea.texto.clone(),
            }),
        )?,
        Cuerpo::CompletarMatch {
            paleta,
            fichas,
            combinaciones,
            ..
        } => alguna(reto, brazos::soluciones(paleta, fichas, combinaciones))?,
        Cuerpo::Traza { filas, .. } => una(
            Respuesta::Casillas {
                valores: filas.iter().map(|f| f.valores.clone()).collect(),
            },
            &None,
        ),
        Cuerpo::Escribir {
            con_red: true,
            aceptados,
            ..
        } => alguna(reto, programa::soluciones(aceptados))?,
        _ => return Err(SIN_CORREGIR),
    })
}

/// Un reto sin ninguna solución es un error del contenido.
fn alguna(reto: &Reto, lista: Option<Vec<Solucion>>) -> Result<Vec<Solucion>, ErrorNucleo> {
    lista
        .filter(|l| !l.is_empty())
        .ok_or_else(|| sin_correcta(reto))
}

// ---------------------------------------------------------------------------------------------
// Salidas y dictámenes
// ---------------------------------------------------------------------------------------------

/// Lo que imprime de verdad el programa del reto.
pub(crate) fn salida_real(reto: &Reto) -> Result<Salida, ErrorNucleo> {
    let (texto, panico) = match &reto.dictamen {
        Some(Dictamen::Compila { salida }) => (salida, false),
        Some(Dictamen::Panico { salida, .. }) => (salida, true),
        _ => return Err(sin_correcta(reto)),
    };
    Ok(Salida {
        texto: texto.clone(),
        panico,
    })
}

/// Con qué mensaje entra en pánico el programa del reto, si entra.
pub(crate) fn mensaje_real(reto: &Reto) -> Option<&str> {
    match &reto.dictamen {
        Some(Dictamen::Panico { mensaje, .. }) => Some(mensaje),
        _ => None,
    }
}

/// Los errores que da `rustc`, o `None` si el programa compila. Uno que entra en pánico también
/// compila.
fn errores(reto: &Reto) -> Result<Option<&[ErrorRustc]>, ErrorNucleo> {
    match &reto.dictamen {
        Some(Dictamen::NoCompila { errores }) => Ok(Some(errores)),
        Some(_) => Ok(None),
        None => Err(sin_correcta(reto)),
    }
}

// rayos-x: inicio predecir_salida, compila
fn corregir_salida(real: &Salida, elegida: &Conocida<Salida>) -> Result<Correccion, ErrorNucleo> {
    Ok(Correccion {
        partes: vec![Parte::de(elegida)],
        diferencias: match elegida.correcta {
            true => Vec::new(),
            false => comparar_salidas(&real.texto, &elegida.valor.texto),
        },
        ..Correccion::default()
    })
}
// rayos-x: fin

/// Cuando el texto está bien y solo se falla en si el programa se detiene con un error, comparar las
/// líneas no lo explica: hay que decirlo.
fn a_medias(real: &Salida, escrita: &Salida) -> Option<String> {
    if !misma_salida(&real.texto, &escrita.texto) || real.panico == escrita.panico {
        return None;
    }
    Some(match real.panico {
        true => "Imprime justo eso, y después se detiene con un error.".into(),
        false => "Imprime justo eso, pero no se detiene con ningún error.".into(),
    })
}

// ---------------------------------------------------------------------------------------------
// Comprobaciones
// ---------------------------------------------------------------------------------------------

fn no_encaja(motivo: impl Into<String>) -> ErrorNucleo {
    ErrorNucleo::RespuestaNoEncaja(motivo.into())
}

/// El contenido no dice qué respuesta es la buena. `cargo xtask contenido` no lo deja publicar.
fn sin_correcta(reto: &Reto) -> ErrorNucleo {
    ErrorNucleo::ContenidoInvalido(format!("el reto {} no tiene respuesta correcta", reto.id.0))
}

/// Una lista de cosas elegidas: al menos una, y ninguna dos veces.
fn sin_repetir<T: PartialEq>(elegidas: &[T]) -> Result<(), ErrorNucleo> {
    if elegidas.is_empty() {
        return Err(no_encaja("no hay nada elegido"));
    }
    match (1..elegidas.len()).any(|i| elegidas[..i].contains(&elegidas[i])) {
        true => Err(no_encaja("hay algo elegido dos veces")),
        false => Ok(()),
    }
}

fn misma_cantidad(hay: usize, llegan: usize, que: &str) -> Result<(), ErrorNucleo> {
    match hay == llegan {
        true => Ok(()),
        false => Err(no_encaja(format!(
            "hay {hay} {que} y llegan {llegan} respuestas"
        ))),
    }
}

fn comprobar_lineas(reto: &Reto, lineas: &[u32]) -> Result<(), ErrorNucleo> {
    let total = reto.codigo.iter().flat_map(|c| c.texto.lines()).count();
    match lineas
        .iter()
        .find(|l| !(1..=total).contains(&(**l as usize)))
    {
        Some(linea) => Err(no_encaja(format!("el programa no tiene línea {linea}"))),
        None => Ok(()),
    }
}

/// «Falta 1 línea» o «Faltan 2 líneas».
fn si_faltan(cuantas: usize, una: &str, varias: &str) -> Option<Parte> {
    let texto = match cuantas {
        0 => return None,
        1 => format!("Falta 1 {una}."),
        n => format!("Faltan {n} {varias}."),
    };
    Some(Parte::nueva(Estado::Mal, Some(texto)))
}
