//! Pruebas de propiedades (plan 7.4.3, criterio 3, y 7.6.2): lo que tiene que cumplirse con
//! **cualquier** lista de acciones, no solo con las que se nos ocurren. `proptest` inventa las
//! listas y, si alguna falla, busca la más corta que también falle.

mod comun;

use comun::ciudad::*;
use comun::*;
use nucleo::contenido::ClaseCaja;
use nucleo::*;
use proptest::prelude::*;

// ---------------------------------------------------------------------------------------------
// El prólogo
// ---------------------------------------------------------------------------------------------

const CAJAS: [&str; 4] = [TAQUILLA, HUCHA_1, HUCHA_2, J00];

/// Lo que puede intentar alguien. Es una intención y no una `Accion` porque «contestar bien» depende
/// del reto que haya puesto en ese momento.
#[derive(Debug, Clone)]
enum Intencion {
    Empezar(usize),
    Contestar {
        bien: bool,
    },
    /// Una respuesta con cualquier forma, encaje o no con el reto.
    Inventar(Respuesta),
    NoLoSe,
    /// Contestar a un reto cualquiera, que casi nunca será el que está puesto.
    ContestarAOtro(u8),
    AbrirTaquilla,
    Teclear(String),
    CambiarAlias(String),
}

fn respuesta() -> impl Strategy<Value = Respuesta> {
    // Casi siempre índices que existen, y de vez en cuando uno que no.
    let indice = || prop_oneof![9 => 0..4u8, 1 => any::<u8>()];
    let indices = move || prop::collection::vec(indice(), 0..5);
    let linea = || prop_oneof![9 => 0..7u32, 1 => any::<u32>()];
    let codigo = || prop_oneof!["2", "mal", "[ -~]{0,8}", "\\PC{0,8}"];
    let tipo = prop_oneof!["u8", "u64", "char", "[a-z]{0,3}"];
    prop_oneof![
        indice().prop_map(|indice| Respuesta::Opcion { indice }),
        indices().prop_map(|indices| Respuesta::Opciones { indices }),
        (
            prop_oneof!["1 2", "\\PC{0,20}"],
            any::<bool>(),
            prop::option::of(indice())
        )
            .prop_map(|(texto, panico, mensaje)| Respuesta::Texto {
                texto,
                panico,
                mensaje,
            }),
        indice().prop_map(|salida| Respuesta::Compila { salida }),
        (indice(), prop::option::of(linea()))
            .prop_map(|(motivo, linea)| Respuesta::NoCompila { motivo, linea }),
        prop::collection::vec(codigo(), 0..3).prop_map(|valores| Respuesta::Huecos { valores }),
        indices().prop_map(|lineas| Respuesta::Orden { lineas }),
        prop::collection::vec(tipo, 0..4).prop_map(|por_fila| Respuesta::Tipos { por_fila }),
        indices().prop_map(|por_pregunta| Respuesta::Preguntas { por_pregunta }),
        prop::collection::vec(linea(), 0..3).prop_map(|lineas| Respuesta::Lineas { lineas }),
    ]
}

fn intencion() -> impl Strategy<Value = Intencion> {
    prop_oneof![
        3 => (0..CAJAS.len()).prop_map(Intencion::Empezar),
        8 => any::<bool>().prop_map(|bien| Intencion::Contestar { bien }),
        8 => respuesta().prop_map(Intencion::Inventar),
        2 => Just(Intencion::NoLoSe),
        1 => (0..25u8).prop_map(Intencion::ContestarAOtro),
        2 => Just(Intencion::AbrirTaquilla),
        3 => "[0-9 a]{0,5}".prop_map(Intencion::Teclear),
        1 => "\\PC{0,30}".prop_map(Intencion::CambiarAlias),
    ]
}

/// Listas que empiezan con la taquilla abierta y una hucha delante, para que la mayoría de las
/// respuestas lleguen de verdad a un reto, y listas que empiezan desde cero.
fn intenciones() -> impl Strategy<Value = Vec<Intencion>> {
    let libres = || prop::collection::vec(intencion(), 0..60);
    prop_oneof![
        1 => libres(),
        4 => libres().prop_map(|resto| {
            let mut todas = vec![
                Intencion::Empezar(0),
                Intencion::AbrirTaquilla,
                Intencion::Empezar(1),
            ];
            todas.extend(resto);
            todas
        }),
    ]
}

/// Traduce la intención a una acción, según cómo esté la partida.
fn traducir(intencion: &Intencion, catalogo: &Catalogo, partida: &Partida) -> Accion {
    let vista = partida.vista(catalogo);
    let puesto = reto_en_juego(&vista);
    let responder = |reto, respuesta| Accion::Responder {
        reto,
        respuesta,
        seguridad: None,
        tiempo_ms: 0,
        compilada: None,
    };
    let cualquiera = Respuesta::Opcion { indice: 0 };
    match intencion {
        Intencion::Empezar(caja) => empezar(CAJAS[*caja]),
        Intencion::Contestar { bien } if puesto.is_some() => contestar(catalogo, partida, *bien),
        Intencion::Contestar { .. } => responder(RetoId("R00.1".into()), cualquiera),
        Intencion::Inventar(respuesta) => {
            responder(puesto.unwrap_or(RetoId("R00.1".into())), respuesta.clone())
        }
        Intencion::NoLoSe => Accion::NoLoSe {
            reto: puesto.unwrap_or(RetoId("R00.1".into())),
        },
        Intencion::ContestarAOtro(numero) => responder(RetoId(format!("R00.{numero}")), cualquiera),
        Intencion::AbrirTaquilla if partida.exportar().contains("\"combinacion\":[") => {
            probar(&combinacion_secreta(partida))
        }
        Intencion::AbrirTaquilla => probar("012"),
        Intencion::Teclear(texto) => probar(texto),
        Intencion::CambiarAlias(alias) => Accion::CambiarPerfil {
            perfil: Perfil {
                alias: alias.clone(),
                ..Perfil::default()
            },
        },
    }
}

fn explicaciones(eventos: &[Evento]) -> usize {
    eventos
        .iter()
        .filter(|e| matches!(e, Evento::ExplicacionLista { .. }))
        .count()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2_000,
        // Sin archivos de regresiones: un caso que falle se copia a una prueba con nombre.
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Criterio 3 de H1a: cada respuesta produce **exactamente una** explicación, la de su reto y la
    /// primera de todas. Y nada más que una respuesta (o un «No lo sé todavía») la produce.
    #[test]
    fn cada_respuesta_trae_exactamente_una_explicacion(
        semilla: u64,
        intenciones in intenciones(),
    ) {
        let catalogo = prologo();
        let mut partida = Partida::nueva(semilla);
        for (minuto, intencion) in intenciones.iter().enumerate() {
            let accion = traducir(intencion, &catalogo, &partida);
            let puesto = reto_en_juego(&partida.vista(&catalogo));
            let contestado = match &accion {
                Accion::Responder { reto, .. } | Accion::NoLoSe { reto } => Some(reto.clone()),
                _ => None,
            };
            let resultado = partida.despachar(&catalogo, accion, minuto as u32);
            match (contestado, resultado) {
                (Some(reto), Ok(resultado)) => {
                    prop_assert_eq!(explicaciones(&resultado.eventos), 1);
                    let Evento::ExplicacionLista { reto: explicado, explicacion } =
                        &resultado.eventos[0]
                    else {
                        return Err(TestCaseError::fail("la explicación no es lo primero"));
                    };
                    prop_assert_eq!(explicado, &reto);
                    let reto = catalogo.reto(&reto).unwrap();
                    prop_assert_eq!(&explicacion.explicacion, &reto.explicacion);
                    prop_assert!(!explicacion.soluciones.is_empty());
                }
                // Una respuesta solo se rechaza si no era para el reto que está puesto o si no tiene
                // la forma que pide.
                (Some(_), Err(ErrorNucleo::RespuestaNoEncaja(_))) => {
                    prop_assert!(matches!(
                        intencion,
                        Intencion::Inventar(_) | Intencion::ContestarAOtro(_)
                    ));
                }
                (Some(reto), Err(_)) => prop_assert_ne!(Some(reto), puesto),
                (None, Ok(resultado)) => prop_assert_eq!(explicaciones(&resultado.eventos), 0),
                (None, Err(_)) => {}
            }
        }
    }

    /// La misma semilla y las mismas acciones dan los mismos resultados y la misma partida. Y da
    /// igual cerrar el juego a mitad: guardar y cargar no cambia lo que viene después.
    #[test]
    fn misma_semilla_y_mismas_acciones_misma_partida(
        semilla: u64,
        intenciones in intenciones(),
        corte in 0..60usize,
    ) {
        let catalogo = prologo();
        let mut original = Partida::nueva(semilla);
        let mut grabacion = Vec::new();
        for (minuto, intencion) in intenciones.iter().enumerate() {
            let accion = traducir(intencion, &catalogo, &original);
            let resultado = original.despachar(&catalogo, accion.clone(), minuto as u32);
            grabacion.push((accion, resultado));
        }
        let mut repetida = Partida::nueva(semilla);
        for (minuto, (accion, esperado)) in grabacion.into_iter().enumerate() {
            if minuto == corte {
                let cargada = Partida::cargar(&repetida.exportar(), &catalogo).unwrap();
                prop_assert_eq!(&cargada.partida, &repetida);
                prop_assert!(!cargada.migrada && cargada.apartadas.is_empty());
                repetida = cargada.partida;
            }
            let resultado = repetida.despachar(&catalogo, accion, minuto as u32);
            prop_assert_eq!(resultado, esperado);
        }
        prop_assert_eq!(repetida.exportar(), original.exportar());
    }

    /// Una acción rechazada no toca nada, `guardar` dice la verdad y la vista que acompaña a los
    /// eventos es la de la partida.
    #[test]
    fn un_error_no_cambia_la_partida(semilla: u64, intenciones in intenciones()) {
        let catalogo = prologo();
        let mut partida = Partida::nueva(semilla);
        for intencion in &intenciones {
            let accion = traducir(intencion, &catalogo, &partida);
            let antes = partida.clone();
            match partida.despachar(&catalogo, accion, 9_999) {
                Err(_) => prop_assert_eq!(&partida, &antes),
                Ok(resultado) => {
                    prop_assert_eq!(resultado.guardar, partida != antes);
                    prop_assert_eq!(resultado.vista, partida.vista(&catalogo));
                }
            }
        }
    }

    /// La vista nunca adelanta soluciones: ni la respuesta del reto, ni la combinación de la taquilla
    /// antes de tiempo.
    #[test]
    fn la_vista_no_lleva_soluciones(semilla: u64, intenciones in intenciones()) {
        let catalogo = prologo();
        let mut partida = Partida::nueva(semilla);
        for intencion in &intenciones {
            let accion = traducir(intencion, &catalogo, &partida);
            let _ = partida.despachar(&catalogo, accion, 0);
            let vista = partida.vista(&catalogo);
            let json = serde_json::to_string(&vista).unwrap();
            prop_assert!(!json.contains(SECRETO) && !json.contains("malentendido"));
            prop_assert!(!json.contains("correcta") && !json.contains("dictamen"));
            if let Some(en_juego) = &vista.en_juego
                && let VistaCerradura::Taquilla { situacion, combinacion, .. } = &en_juego.cerradura
            {
                let en_curso = *situacion == clasico::Situacion::EnJuego;
                prop_assert_eq!(combinacion.is_none(), en_curso);
            }
        }
    }
}

/// Dos semillas distintas no dan la misma partida: la semilla sirve para algo.
#[test]
fn otra_semilla_otra_partida() {
    let catalogo = prologo();
    let combinaciones: std::collections::BTreeSet<String> = (0..50)
        .map(|semilla| {
            let mut partida = Partida::nueva(semilla);
            partida.despachar(&catalogo, empezar(TAQUILLA), 0).unwrap();
            combinacion_secreta(&partida)
        })
        .collect();
    assert!(combinaciones.len() > 35, "{combinaciones:?}");
}

// ---------------------------------------------------------------------------------------------
// La ciudad, con todas las reglas a la vez
// ---------------------------------------------------------------------------------------------

/// Lo que se puede intentar con todo abierto. Los números eligen entre lo que haya en ese momento.
#[derive(Debug, Clone)]
enum Idea {
    Empezar(u8),
    Ronda(u8),
    Contestar {
        bien: bool,
        seguridad: Option<Seguridad>,
        tiempo_ms: u32,
    },
    NoLoSe,
    Porque(u8),
    Pista,
    ComprarSilenciador,
    PonerSilenciador,
    Marcha(bool),
    Refuerzo,
    Dejar,
    Leer(u8),
    Escribir(u8),
    Dificultad(u8),
    Esperar(u32),
}

fn idea() -> impl Strategy<Value = Idea> {
    let seguridad = prop::option::of(prop_oneof![
        Just(Seguridad::LoSe),
        Just(Seguridad::CreoQueSi),
        Just(Seguridad::LoDudo),
    ]);
    let tiempo = prop_oneof![Just(200u32), 1_000..60_000u32];
    prop_oneof![
        4 => any::<u8>().prop_map(Idea::Empezar),
        3 => any::<u8>().prop_map(Idea::Ronda),
        24 => (prop::bool::weighted(0.7), seguridad, tiempo).prop_map(
            |(bien, seguridad, tiempo_ms)| Idea::Contestar { bien, seguridad, tiempo_ms }
        ),
        2 => Just(Idea::NoLoSe),
        8 => (0..4u8).prop_map(Idea::Porque),
        2 => Just(Idea::Pista),
        1 => Just(Idea::ComprarSilenciador),
        2 => Just(Idea::PonerSilenciador),
        2 => any::<bool>().prop_map(Idea::Marcha),
        2 => Just(Idea::Refuerzo),
        1 => Just(Idea::Dejar),
        1 => any::<u8>().prop_map(Idea::Leer),
        1 => (0..4u8).prop_map(Idea::Escribir),
        1 => (0..3u8).prop_map(Idea::Dificultad),
        2 => prop_oneof![1..40u32, (1..12u32).prop_map(|dias| dias * 24 * 60)]
            .prop_map(Idea::Esperar),
    ]
}

/// La acción que corresponde. `None` si ahora mismo no se puede ni plantear.
fn plantear(idea: &Idea, ciudad: &Ciudad) -> Option<Accion> {
    let vista = ciudad.vista();
    let reto = reto_en_juego(&vista);
    let caja = || Some(vista.en_juego.as_ref()?.caja.as_ref()?.id.clone());
    let paradas = [1, 2, 6].map(Parada::Numero);
    Some(match idea {
        Idea::Empezar(cual) => {
            let abiertas = vista.cajas.iter();
            let abiertas: Vec<_> = abiertas
                .filter(|c| c.acceso != AccesoCaja::Bloqueada)
                .collect();
            let elegida = abiertas[usize::from(*cual) % abiertas.len()];
            Accion::EmpezarCaja {
                parada: elegida.parada,
                caja: elegida.id.clone(),
            }
        }
        Idea::Ronda(cual) => {
            let parada = paradas[usize::from(*cual / 8) % paradas.len()];
            let concepto = llave(["C01.1", "C02.1"][usize::from(*cual / 8) % 2]);
            Accion::EmpezarRonda {
                asunto: match cual % 8 {
                    0 => Asunto::Repaso {
                        filtro: FiltroRepaso::Todo,
                    },
                    1 => Asunto::PuestaAlDia,
                    2 => Asunto::GolpeDelDia,
                    3 if cual % 16 < 8 => Asunto::Practica { concepto },
                    3 => Asunto::PracticaDeParada { parada },
                    4 => Asunto::Contrarreloj,
                    5 => Asunto::Revision { parada },
                    6 => Asunto::PruebaDeAcceso { parada },
                    _ => Asunto::ExamenDeAcceso { parada },
                },
            }
        }
        Idea::Contestar {
            bien,
            seguridad,
            tiempo_ms,
        } => {
            reto?;
            ciudad.responder(*bien, *seguridad, *tiempo_ms)
        }
        Idea::NoLoSe => Accion::NoLoSe { reto: reto? },
        Idea::Porque(razon) => Accion::ResponderPorque {
            reto: reto?,
            razon: *razon,
        },
        Idea::Pista => Accion::PedirPista { reto: reto? },
        Idea::ComprarSilenciador => Accion::ComprarSilenciador,
        Idea::PonerSilenciador => Accion::PonerSilenciador { caja: caja()? },
        Idea::Marcha(aceptar) => Accion::BajarMarcha {
            caja: caja()?,
            aceptar: *aceptar,
        },
        Idea::Refuerzo => Accion::TerminarRefuerzo {
            concepto: llave("C01.1"),
        },
        Idea::Dejar => Accion::Dejar,
        Idea::Leer(que) => Accion::RegistrarLectura {
            lectura: Lectura::Ficha {
                reto: RetoId(format!("01/hucha.{}", que % 16)),
            },
        },
        Idea::Escribir(cual) => {
            let del_distrito = ciudad.catalogo.cajas().iter();
            let mut del_distrito = del_distrito.filter(|c| c.clase == ClaseCaja::Distrito);
            Accion::RegistrarTaller {
                informe: InformeTaller::Escrito {
                    reto: del_distrito.nth(usize::from(*cual))?.reto.clone()?,
                    superado: true,
                    compilaciones: 1,
                    pruebas_propias: 2,
                    impostores: None,
                },
            }
        }
        Idea::Dificultad(cual) => {
            let mut ajustes = vista.ajustes;
            ajustes.dificultad = [
                Dificultad::Aprendiz,
                Dificultad::Oficial,
                Dificultad::Maestro,
            ][usize::from(*cual)];
            Accion::CambiarAjustesDeJuego { ajustes }
        }
        Idea::Esperar(_) => Accion::Entrar,
    })
}

/// Todo lo que nunca puede bajar ni perderse, pase lo que pase (canon d.3: «Lo que nunca se pierde»).
fn lo_que_no_se_pierde(ciudad: &Ciudad) -> [u32; 5] {
    let vista = ciudad.vista();
    let expediente = ciudad.partida.expediente(&ciudad.catalogo);
    let cuantas =
        |si: fn(&VistaParada) -> bool| vista.paradas.iter().filter(|p| si(p)).count() as u32;
    [
        vista.oficio.puntos,
        expediente.llaves_talladas,
        expediente.llaves_pulidas,
        expediente.ruedas_historia.cuantas,
        cuantas(|p| p.estado == EstadoParada::Terminada),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Se juegue como se juegue: cada respuesta aceptada trae su explicación (o, antes, la pregunta del
    /// porqué), un rechazo no cambia nada, lo conseguido no se pierde, las cuentas del dinero salen y
    /// la partida se puede guardar en cualquier momento.
    #[test]
    fn jugando_a_todo_las_reglas_se_cumplen(
        semilla: u64,
        ideas in prop::collection::vec(idea(), 20..120),
    ) {
        let mut ciudad = Ciudad::con_retos(semilla, |reto| {
            reto.porque = vec![
                buena("Porque sí".to_string()),
                mala("Porque no".into(), "idea-C01.1"),
                mala("Porque a veces".into(), "idea-C01.2"),
            ];
        });
        ciudad.terminar(&[1]);
        ciudad.poner_llave("C01.1", 3, -3, false);
        for idea in &ideas {
            if let Idea::Esperar(minutos) = idea {
                ciudad.ahora += minutos;
            }
            let Some(accion) = plantear(idea, &ciudad) else { continue };
            let antes = ciudad.partida.clone();
            let tenia = lo_que_no_se_pierde(&ciudad);
            let pide_porque = matches!(accion, Accion::Responder { .. });
            let explica = matches!(
                accion,
                Accion::Responder { .. } | Accion::NoLoSe { .. } | Accion::ResponderPorque { .. }
            );
            match ciudad.partida.despachar(&ciudad.catalogo, accion, ciudad.ahora) {
                Err(ErrorNucleo::SinCargar { .. } | ErrorNucleo::ContenidoInvalido(_)) => {
                    return Err(TestCaseError::fail("todo el contenido está cargado"));
                }
                Err(_) => prop_assert_eq!(&ciudad.partida, &antes),
                Ok(resultado) => {
                    let primero = resultado.eventos.first();
                    let explicada = matches!(primero, Some(Evento::ExplicacionLista { .. }));
                    let preguntada = matches!(primero, Some(Evento::PreguntaPorque { .. }));
                    prop_assert_eq!(explicaciones(&resultado.eventos), usize::from(explicada));
                    prop_assert_eq!(explicada || (preguntada && pide_porque), explica);
                    let ultima = resultado.eventos.iter().rposition(|e| {
                        matches!(e, Evento::PreguntaPorque { .. })
                    });
                    prop_assert!(ultima.is_none_or(|n| n == 0));
                }
            }
            let tiene = lo_que_no_se_pierde(&ciudad);
            prop_assert!(tenia.iter().zip(&tiene).all(|(a, b)| a <= b), "{tenia:?} {tiene:?}");

            let json = guardada(&ciudad.partida);
            let cuanto = |que: &str| json["economia"][que].as_i64().unwrap();
            prop_assert_eq!(cuanto("monedas"), 60 + cuanto("ganado") - cuanto("gastado"));
            prop_assert!(cuanto("silenciadores") <= 3);
            let vista = serde_json::to_string(&ciudad.vista()).unwrap();
            prop_assert!(!vista.contains(SECRETO) && !vista.contains("malentendido"));
        }
        let cargada = Partida::cargar(&ciudad.partida.exportar(), &ciudad.catalogo).unwrap();
        prop_assert_eq!(&cargada.partida, &ciudad.partida);
        prop_assert!(cargada.apartadas.is_empty());
    }
}
