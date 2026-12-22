//! Pruebas de propiedades (plan 7.4.3, criterio 3, y 7.6.2): lo que tiene que cumplirse con
//! **cualquier** lista de acciones, no solo con las que se nos ocurren. `proptest` inventa las
//! listas y, si alguna falla, busca la más corta que también falle.

mod comun;

use comun::*;
use nucleo::*;
use proptest::prelude::*;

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
        (prop_oneof!["1 2", "\\PC{0,20}"], any::<bool>())
            .prop_map(|(texto, panico)| Respuesta::Texto { texto, panico }),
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
        tiempo_ms: 0,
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
                prop_assert_eq!(&cargada, &repetida);
                repetida = cargada;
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
