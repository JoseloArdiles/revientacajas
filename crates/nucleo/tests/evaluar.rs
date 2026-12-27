//! La corrección de cada tipo (plan maestro 6.7.6), con respuestas buenas, malas y mal formadas.

mod comun;

use comun::*;
use nucleo::contenido::*;
use nucleo::evaluar::{Estado, Explicacion, evaluar, para_el_taller, sin_responder, soluciones};
use nucleo::*;

/// Todas las pruebas barajan igual: lo que importa es que se corrija lo que se ve.
const BARAJA: Baraja = Baraja(7);

fn corregir(reto: &Reto, respuesta: Respuesta) -> Explicacion {
    evaluar(reto, BARAJA, &respuesta).unwrap()
}

fn estados(explicacion: &Explicacion) -> Vec<Estado> {
    explicacion.partes.iter().map(|p| p.estado).collect()
}

/// Lo que se dice de cada parte y del conjunto, sin las que no dicen nada.
fn comentarios(explicacion: &Explicacion) -> Vec<&str> {
    let partes = explicacion.partes.iter().chain(&explicacion.conjunto);
    partes.filter_map(|p| p.comentario.as_deref()).collect()
}

fn vista(reto: &Reto) -> VistaCuerpo {
    VistaReto::de(reto, BARAJA).cuerpo
}

/// En qué puesto se ve `valor`.
fn puesto<T: PartialEq>(lista: &[T], valor: &T) -> u8 {
    lista.iter().position(|v| v == valor).unwrap() as u8
}

/// Lo mismo, con el texto entero de unas líneas de código.
fn puesto_de_linea(lineas: &[Vec<Ficha>], texto: &str) -> u8 {
    let juntas: Vec<String> = lineas
        .iter()
        .map(|fichas| fichas.iter().map(|f| f.texto.as_str()).collect())
        .collect();
    puesto(&juntas, &texto.to_string())
}

// ---------------------------------------------------------------------------------------------
// Lo que vale para todos
// ---------------------------------------------------------------------------------------------

/// Toda solución que se enseña vale, y vale con cualquier baraja.
#[test]
fn cada_solucion_abre_su_reto() {
    for reto in uno_de_cada() {
        for baraja in (0..30).map(Baraja) {
            let lista = soluciones(&reto, baraja).unwrap();
            assert!(!lista.is_empty(), "{:?}", reto.cuerpo);
            for solucion in lista {
                let explicacion = evaluar(&reto, baraja, &solucion.respuesta).unwrap();
                assert_eq!(explicacion.veredicto, Veredicto::Abierta, "{solucion:?}");
                assert!(explicacion.diferencias.is_empty());
            }
        }
    }
}

#[test]
fn estropear_la_solucion_enciende_la_alarma() {
    for reto in uno_de_cada() {
        for baraja in (0..30).map(Baraja) {
            let buena = soluciones(&reto, baraja).unwrap().remove(0).respuesta;
            let mala = estropear(&reto, buena);
            let explicacion = evaluar(&reto, baraja, &mala).unwrap();
            assert_eq!(explicacion.veredicto, Veredicto::Alarma, "{mala:?}");
        }
    }
}

#[test]
fn quien_no_lo_sabe_recibe_la_misma_explicacion_sin_correccion() {
    for reto in uno_de_cada() {
        let explicacion = sin_responder(&reto, BARAJA).unwrap();
        assert_eq!(explicacion.veredicto, Veredicto::NoLoSe);
        assert_eq!(explicacion.explicacion, reto.explicacion);
        assert!(explicacion.explicacion_facil.is_some());
        assert_eq!(explicacion.explicacion_facil, reto.explicacion_facil);
        assert_eq!(explicacion.guion, reto.guion);
        assert_eq!(explicacion.dictamen, reto.dictamen);
        assert!(!explicacion.soluciones.is_empty() && explicacion.partes.is_empty());
    }
}

/// La interfaz recibe los dos enunciados y enseña uno. Lo que no tiene versión fácil no ocupa nada en el JSON.
#[test]
fn el_enunciado_facil_llega_si_lo_hay() {
    let mut reto = uno_de_cada().remove(0);
    let vista = |reto: &Reto| serde_json::to_string(&VistaReto::de(reto, BARAJA)).unwrap();
    assert!(!vista(&reto).contains("enunciado_facil"));
    reto.enunciado_facil = Some("Lee el programa. ¿Qué imprime?".into());
    let con_los_dos = vista(&reto);
    assert!(con_los_dos.contains(&reto.enunciado));
    assert!(con_los_dos.contains(r#""enunciado_facil":"Lee el programa. ¿Qué imprime?""#));
}

/// Las opciones no salen siempre en el mismo orden, salvo que lo tengan.
#[test]
fn las_opciones_se_barajan() {
    let ordenes = |reto: &Reto| {
        let vistas = (0..50).map(|n| VistaReto::de(reto, Baraja(n)));
        let distintas: std::collections::BTreeSet<String> = vistas
            .map(|v| serde_json::to_string(&v.cuerpo).unwrap())
            .collect();
        distintas.len()
    };
    for reto in uno_de_cada() {
        let barajado = match &reto.cuerpo {
            Cuerpo::OpcionMultiple { orden_fijo, .. } => !orden_fijo,
            // En los que se escriben, las fichas para quien no quiera teclear.
            Cuerpo::Hueco { .. } => true,
            Cuerpo::PredecirSalida { modo, .. }
            | Cuerpo::Arreglar { modo, .. }
            | Cuerpo::EncontrarBug { modo, .. }
            | Cuerpo::CompletarMatch { modo, .. } => *modo == ModoRespuesta::Elegir,
            Cuerpo::Compila { .. } | Cuerpo::Ordenar { .. } => true,
            _ => false,
        };
        assert_eq!(ordenes(&reto) > 1, barajado, "{:?}", reto.cuerpo);
    }
}

#[test]
fn una_respuesta_que_no_encaja_es_un_error() {
    let retos = uno_de_cada();
    let todas = [
        Respuesta::Opcion { indice: 9 },
        Respuesta::Opciones { indices: vec![] },
        Respuesta::Opciones {
            indices: vec![0, 0],
        },
        Respuesta::Opciones { indices: vec![9] },
        Respuesta::Compila { salida: 9 },
        Respuesta::NoCompila {
            motivo: 9,
            linea: Some(3),
        },
        Respuesta::Huecos { valores: vec![] },
        Respuesta::Huecos {
            valores: vec![" ".into()],
        },
        Respuesta::Huecos {
            valores: vec!["2".into(), "3".into()],
        },
        Respuesta::Orden { lineas: vec![] },
        Respuesta::Orden { lineas: vec![1, 1] },
        Respuesta::Orden { lineas: vec![9] },
        Respuesta::Tipos {
            por_fila: vec!["u8".into()],
        },
        Respuesta::Tipos {
            por_fila: vec!["u8".into(), "String".into()],
        },
        Respuesta::Preguntas {
            por_pregunta: vec![],
        },
        Respuesta::Preguntas {
            por_pregunta: vec![9],
        },
        Respuesta::Lineas { lineas: vec![] },
        Respuesta::Lineas { lineas: vec![3, 3] },
        Respuesta::Lineas { lineas: vec![0] },
        Respuesta::Lineas { lineas: vec![6] },
        Respuesta::Zonas { valores: vec![] },
        // Lo mismo que había, aunque cambien los espacios: no se ha arreglado nada.
        Respuesta::Zonas {
            valores: textos(&["a", " 2 "]),
        },
        Respuesta::Bug {
            linea: 0,
            arreglo: "let b = 3;".into(),
        },
        Respuesta::Bug {
            linea: 3,
            arreglo: "let b = 2;".into(),
        },
        Respuesta::Brazos { patrones: vec![] },
        Respuesta::Brazos {
            patrones: textos(&[" "]),
        },
        Respuesta::Casillas { valores: vec![] },
        Respuesta::Casillas {
            valores: vec![textos(&["1"]); 3],
        },
        Respuesta::Casillas {
            valores: vec![textos(&["1", " "]); 3],
        },
        Respuesta::Programa { texto: " ".into() },
    ];
    for reto in &retos {
        for respuesta in &todas {
            let error = evaluar(reto, BARAJA, respuesta).unwrap_err();
            assert!(
                matches!(error, ErrorNucleo::RespuestaNoEncaja(_)),
                "{respuesta:?} en {:?}",
                reto.cuerpo
            );
        }
    }
    // La línea se da si se pide, y solo si se pide.
    for reto in &retos {
        let Cuerpo::Compila { pide_linea, .. } = reto.cuerpo else {
            continue;
        };
        for linea in [None, Some(3), Some(99)] {
            let respuesta = Respuesta::NoCompila { motivo: 0, linea };
            let vale = match linea {
                None => !pide_linea,
                Some(linea) => pide_linea && linea == 3,
            };
            assert_eq!(evaluar(reto, BARAJA, &respuesta).is_ok(), vale);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// T01: opción múltiple
// ---------------------------------------------------------------------------------------------

fn opcion_multiple(varias: bool) -> Reto {
    let opciones = vec![
        con_nota("Bien".to_string(), "al acertar"),
        mala("Mal".into(), "un-lio"),
        Conocida {
            correcta: varias,
            ..mala("Según".into(), "otro-lio")
        },
    ];
    let cuerpo = Cuerpo::OpcionMultiple {
        varias,
        orden_fijo: false,
        opciones,
    };
    reto(cuerpo, compila(""))
}

#[test]
fn opcion_multiple_dice_por_que_tentaba_la_elegida() {
    let reto = opcion_multiple(false);
    let VistaCuerpo::OpcionMultiple { opciones, .. } = vista(&reto) else {
        panic!("es de opciones");
    };
    let elegir = |texto: &str| {
        let indice = puesto(&opciones, &texto.to_string());
        corregir(&reto, Respuesta::Opcion { indice })
    };
    let bien = elegir("Bien");
    assert_eq!(bien.veredicto, Veredicto::Abierta);
    // La frase de una correcta explica por qué lo es: no es una pega.
    assert!(comentarios(&bien)[0].contains("al acertar"));
    let mal = elegir("Mal");
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(mal.partes[0].malentendido.as_deref(), Some("un-lio"));
    assert!(comentarios(&mal)[0].contains("por qué tentaba"));
}

#[test]
fn con_varias_correctas_hay_que_marcarlas_todas_y_ninguna_mas() {
    let reto = opcion_multiple(true);
    let VistaCuerpo::OpcionMultiple { opciones, .. } = vista(&reto) else {
        panic!("es de opciones");
    };
    let marcar = |textos: &[&str]| {
        let indices = textos
            .iter()
            .map(|t| puesto(&opciones, &t.to_string()))
            .collect();
        corregir(&reto, Respuesta::Opciones { indices })
    };
    use Estado::*;
    // El orden en que se marcan da igual.
    assert_eq!(marcar(&["Según", "Bien"]).veredicto, Veredicto::Abierta);
    let falta = marcar(&["Bien"]);
    assert_eq!(falta.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&falta), [Bien]);
    assert_eq!(comentarios(&falta).last(), Some(&"Falta 1 opción."));
    let sobra = marcar(&["Bien", "Mal", "Según"]);
    assert_eq!(sobra.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&sobra), [Bien, Mal, Bien]);
    assert_eq!(sobra.conjunto, None);
}

// ---------------------------------------------------------------------------------------------
// T02: predecir la salida
// ---------------------------------------------------------------------------------------------

fn predecir(modo: ModoRespuesta, dictamen: Dictamen) -> Reto {
    let cuerpo = Cuerpo::PredecirSalida {
        modo,
        salidas: vec![
            mala(salida("2\n1\n", false), "al-reves"),
            mala(salida("1\n2\n3\n", false), "una-de-mas"),
        ],
        mostrar_espacios: false,
        mensajes: Vec::new(),
    };
    reto(cuerpo, dictamen)
}

/// Lo escrito. Si se detiene, con su mensaje, que es otro si el programa no se detiene.
fn escribir(reto: &Reto, texto: &str, panico: bool) -> Explicacion {
    let buena = nucleo::evaluar::soluciones(reto, BARAJA).unwrap().remove(0);
    let Respuesta::Texto { mensaje, .. } = buena.respuesta else {
        panic!("es de escribir");
    };
    corregir(
        reto,
        Respuesta::Texto {
            texto: texto.into(),
            panico,
            mensaje: panico.then_some(mensaje.unwrap_or(0)),
        },
    )
}

#[test]
fn la_salida_escrita_se_compara_con_las_reglas_de_la_terminal() {
    let reto = predecir(ModoRespuesta::Escribir, compila("1\n2\n"));
    assert_eq!(
        escribir(&reto, "1  \r\n2\n\n", false).veredicto,
        Veredicto::Abierta
    );
    let conocida = escribir(&reto, "2\n1", false);
    assert_eq!(conocida.veredicto, Veredicto::Alarma);
    assert_eq!(conocida.partes[0].malentendido.as_deref(), Some("al-reves"));
    // De una que no se conoce no se sabe la causa, pero está mal: la real sí se conoce.
    let otra = escribir(&reto, "1\n", false);
    assert_eq!(otra.veredicto, Veredicto::Alarma);
    assert!(comentarios(&otra).is_empty());
    let lineas: Vec<(bool, bool)> = otra
        .diferencias
        .iter()
        .map(|l| (l.real.is_some(), l.escrita.is_some()))
        .collect();
    assert_eq!(lineas, [(true, true), (true, false)]);
    // No imprimir nada es una respuesta.
    assert_eq!(escribir(&reto, "", false).veredicto, Veredicto::Alarma);
}

#[test]
fn acabar_en_panico_es_parte_de_la_salida() {
    let panico = Dictamen::Panico {
        linea: 3,
        mensaje: "attempt to divide by zero".into(),
        salida: "1\n2\n".into(),
    };
    let reto = predecir(ModoRespuesta::Escribir, panico);
    assert_eq!(escribir(&reto, "1\n2", true).veredicto, Veredicto::Abierta);
    let sin_panico = escribir(&reto, "1\n2", false);
    assert_eq!(sin_panico.veredicto, Veredicto::Alarma);
    assert!(comentarios(&sin_panico)[0].contains("después se detiene con un error"));
    let reto = predecir(ModoRespuesta::Escribir, compila("1\n2\n"));
    let de_mas = escribir(&reto, "1\n2", true);
    assert!(comentarios(&de_mas)[0].contains("no se detiene"));
}

#[test]
fn al_elegir_la_real_se_mezcla_con_las_equivocadas() {
    let reto = predecir(ModoRespuesta::Elegir, compila("1\n2\n"));
    let VistaCuerpo::PredecirSalida { salidas, .. } = vista(&reto) else {
        panic!("es de predecir");
    };
    assert_eq!(salidas.len(), 3);
    let elegir = |texto: &str| {
        let indice = puesto(&salidas, &salida(texto, false));
        corregir(&reto, Respuesta::Opcion { indice })
    };
    assert_eq!(elegir("1\n2\n").veredicto, Veredicto::Abierta);
    let mal = elegir("1\n2\n3\n");
    assert_eq!(mal.partes[0].malentendido.as_deref(), Some("una-de-mas"));
    assert_eq!(mal.diferencias.len(), 3);

    // Al escribir no se enseña ninguna.
    let VistaCuerpo::PredecirSalida { salidas, .. } =
        vista(&predecir(ModoRespuesta::Escribir, compila("1\n2\n")))
    else {
        panic!("es de predecir");
    };
    assert!(salidas.is_empty());
}

#[test]
fn si_se_detiene_se_elige_con_que_mensaje() {
    use Estado::{Bien, Mal};
    let mut reto = predecir(
        ModoRespuesta::Escribir,
        Dictamen::Panico {
            linea: 3,
            mensaje: "attempt to divide by zero".into(),
            salida: "1\n2\n".into(),
        },
    );
    let Cuerpo::PredecirSalida { mensajes, .. } = &mut reto.cuerpo else {
        unreachable!()
    };
    mensajes.push(mala("no se puede".into(), "habla-en-espanol"));
    let mensajes_de = |reto: &Reto| match vista(reto) {
        VistaCuerpo::PredecirSalida { mensajes, .. } => mensajes,
        otro => panic!("{otro:?}"),
    };
    let con = |reto: &Reto, texto: &str, panico: bool, mensaje: Option<u8>| {
        let respuesta = Respuesta::Texto {
            texto: texto.into(),
            panico,
            mensaje,
        };
        evaluar(reto, BARAJA, &respuesta)
    };

    let vistos = mensajes_de(&reto);
    assert_eq!(vistos.len(), 2);
    let de = |texto: &str| Some(puesto(&vistos, &texto.to_string()));
    let bien = con(&reto, "1\n2", true, de("attempt to divide by zero")).unwrap();
    assert_eq!(bien.veredicto, Veredicto::Abierta);
    assert_eq!(estados(&bien), [Bien, Bien]);
    // La salida está bien, y aun así no abre: la segunda parte dice por qué.
    let mal = con(&reto, "1\n2", true, de("no se puede")).unwrap();
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&mal), [Bien, Mal]);
    assert_eq!(
        mal.partes[1].malentendido.as_deref(),
        Some("habla-en-espanol")
    );
    // Falta el mensaje, o sobra.
    assert!(con(&reto, "1\n2", true, None).is_err());
    assert!(con(&reto, "1\n2", false, Some(0)).is_err());
    assert!(con(&reto, "1\n2", true, Some(9)).is_err());

    // Si el programa no se detiene, también hay mensajes: que falten lo delataría.
    let tranquilo = predecir(ModoRespuesta::Escribir, compila("1\n2\n"));
    assert!(mensajes_de(&tranquilo).len() > 2);
    let de_mas = con(&tranquilo, "1\n2", true, Some(0)).unwrap();
    assert_eq!(de_mas.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&de_mas), [Mal, Mal]);
    // Al elegir, el mensaje no se pregunta.
    assert!(mensajes_de(&predecir(ModoRespuesta::Elegir, compila("1\n"))).is_empty());
}

// ---------------------------------------------------------------------------------------------
// T03: ¿compila?
// ---------------------------------------------------------------------------------------------

fn reto_compila(pide_linea: bool, dictamen: Dictamen) -> Reto {
    let no = matches!(dictamen, Dictamen::NoCompila { .. });
    let panico = matches!(dictamen, Dictamen::Panico { .. });
    let cuerpo = Cuerpo::Compila {
        pide_linea,
        motivos: vec![
            Conocida {
                correcta: no,
                ..mala("El bueno".to_string(), "motivo-1")
            },
            mala("Otro".into(), "motivo-2"),
        ],
        salidas: vec![
            Conocida {
                correcta: !no,
                ..mala(salida("1 2\n", panico), "salida-1")
            },
            mala(salida("2 1\n", panico), "salida-2"),
        ],
    };
    reto(cuerpo, dictamen)
}

fn motivo(reto: &Reto, texto: &str, linea: Option<u32>) -> Explicacion {
    let VistaCuerpo::Compila { motivos, .. } = vista(reto) else {
        panic!("es de compila");
    };
    let motivo = puesto(&motivos, &texto.to_string());
    corregir(reto, Respuesta::NoCompila { motivo, linea })
}

fn compila_y(reto: &Reto, elegida: Salida) -> Explicacion {
    let VistaCuerpo::Compila { salidas, .. } = vista(reto) else {
        panic!("es de compila");
    };
    let salida = puesto(&salidas, &elegida);
    corregir(reto, Respuesta::Compila { salida })
}

/// K34: el primer paso manda; con él bien, fallar el segundo es «casi».
#[test]
fn compila_en_dos_pasos() {
    use Estado::*;
    let no = reto_compila(false, no_compila(&[3]));
    let bien = motivo(&no, "El bueno", None);
    assert_eq!(bien.veredicto, Veredicto::Abierta);
    let casi = motivo(&no, "Otro", None);
    assert_eq!(casi.veredicto, Veredicto::Casi);
    assert_eq!(estados(&casi), [Bien, Mal]);
    assert_eq!(casi.partes[1].malentendido.as_deref(), Some("motivo-2"));
    let mal = compila_y(&no, salida("1 2\n", false));
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&mal), [Mal, Mal]);
    // Sin compilar no hay salida con la que comparar.
    assert!(mal.diferencias.is_empty());

    let si = reto_compila(false, compila("1 2\n"));
    assert_eq!(
        compila_y(&si, salida("1 2\n", false)).veredicto,
        Veredicto::Abierta
    );
    let casi = compila_y(&si, salida("2 1\n", false));
    assert_eq!(casi.veredicto, Veredicto::Casi);
    assert_eq!(casi.diferencias.len(), 1);
    let mal = motivo(&si, "Otro", None);
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(mal.partes[1].malentendido.as_deref(), Some("motivo-2"));
}

#[test]
fn un_programa_que_entra_en_panico_compila() {
    let panico = Dictamen::Panico {
        linea: 3,
        mensaje: "¡uy!".into(),
        salida: "1 2\n".into(),
    };
    let reto = reto_compila(false, panico);
    let bien = compila_y(&reto, salida("1 2\n", true));
    assert_eq!(bien.veredicto, Veredicto::Abierta);
}

#[test]
fn la_linea_del_error_es_parte_del_segundo_paso() {
    use Estado::*;
    let reto = reto_compila(true, no_compila(&[3, 4]));
    assert_eq!(
        motivo(&reto, "El bueno", Some(3)).veredicto,
        Veredicto::Abierta
    );
    // Hay dos errores: vale la línea de cualquiera.
    assert_eq!(
        motivo(&reto, "El bueno", Some(4)).veredicto,
        Veredicto::Abierta
    );
    let casi = motivo(&reto, "El bueno", Some(1));
    assert_eq!(casi.veredicto, Veredicto::Casi);
    assert_eq!(estados(&casi), [Bien, Bien, Mal]);
    let Respuesta::NoCompila { linea, .. } = casi.soluciones[0].respuesta else {
        panic!("la solución es que no compila");
    };
    assert_eq!(linea, Some(3));
}

// ---------------------------------------------------------------------------------------------
// T04: rellenar el hueco
// ---------------------------------------------------------------------------------------------

fn textos(valores: &[&str]) -> Vec<String> {
    valores.iter().map(ToString::to_string).collect()
}

fn rellenar(reto: &Reto, valores: &[&str]) -> Explicacion {
    corregir(
        reto,
        Respuesta::Huecos {
            valores: textos(valores),
        },
    )
}

/// `fn triple(n: u32) ▯ { ▯ }`
fn el_triple() -> Reto {
    let no_compila = Conocida {
        dictamen: Some(no_compila(&[1])),
        ..mala("n * 3;".to_string(), "punto-y-coma-final")
    };
    de_huecos(
        "fn triple(n: u32) ▯ { ▯ }\n",
        ModoRespuesta::Escribir,
        &[],
        vec![
            vec![buena("-> u32".into())],
            vec![
                buena("n * 3".into()),
                con_nota("return n * 3;".into(), "`return` sobra en la última línea"),
                no_compila,
            ],
        ],
        Vec::new(),
    )
}

#[test]
fn los_huecos_se_comparan_como_codigo_y_no_como_texto() {
    use Estado::*;
    let reto = el_triple();
    let bien = rellenar(&reto, &["->u32", " n*3 // el triple"]);
    assert_eq!(bien.veredicto, Veredicto::Abierta);
    let nota = rellenar(&reto, &["-> u32", "return n*3;"]);
    assert_eq!(nota.veredicto, Veredicto::AbiertaConNota);
    assert_eq!(estados(&nota), [Bien, BienConNota]);
    let mal = rellenar(&reto, &["-> u32", "n * 3;"]);
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(
        mal.partes[1].malentendido.as_deref(),
        Some("punto-y-coma-final")
    );
    // Lo que dijo rustc de esa respuesta, no de la del reto.
    assert_eq!(mal.partes[1].dictamen, Some(no_compila(&[1])));
}

#[test]
fn un_hueco_desconocido_no_esta_mal() {
    use Estado::*;
    let reto = el_triple();
    let otra = rellenar(&reto, &["-> u32", "n + n + n"]);
    assert_eq!(otra.veredicto, Veredicto::Desconocida);
    assert_eq!(estados(&otra), [Bien, Desconocida]);
    // `- >` no es `->`, pero eso lo tendría que decir rustc.
    assert_eq!(
        rellenar(&reto, &["- > u32", "n * 3"]).veredicto,
        Veredicto::Desconocida
    );
    // Si ni siquiera se puede leer, se dice por qué.
    let rara = rellenar(&reto, &["-> u32", "\"n * 3"]);
    assert_eq!(comentarios(&rara), ["Hay unas comillas sin cerrar."]);
    // Con una mala conocida, es un fallo aunque la otra no se conozca.
    let las_dos = rellenar(&reto, &["-> i64", "n * 3;"]);
    assert_eq!(las_dos.veredicto, Veredicto::Alarma);
}

#[test]
fn las_soluciones_de_un_hueco_empiezan_por_la_canonica() {
    let lista: Vec<Respuesta> = soluciones(&el_triple(), BARAJA)
        .unwrap()
        .into_iter()
        .map(|s| s.respuesta)
        .collect();
    let huecos = |valores: &[&str]| Respuesta::Huecos {
        valores: textos(valores),
    };
    assert_eq!(
        lista,
        [
            huecos(&["-> u32", "n * 3"]),
            huecos(&["-> u32", "return n * 3;"])
        ]
    );
}

#[test]
fn un_hueco_que_se_escribe_tambien_tiene_fichas_con_sus_trampas() {
    let fichas = |reto: &Reto| match vista(reto) {
        VistaCuerpo::Hueco {
            modo, mut fichas, ..
        } => {
            assert_eq!(modo, ModoRespuesta::Escribir);
            fichas.sort();
            fichas
        }
        otro => panic!("{otro:?}"),
    };
    // Una por hueco y las malas conocidas. Que la otra también valga no hace falta decirlo.
    let triple = el_triple();
    assert_eq!(fichas(&triple), ["-> u32", "n * 3", "n * 3;"]);
    // Con ellas se contesta igual que tecleando.
    let bien = rellenar(&triple, &["-> u32", "n * 3"]);
    assert_eq!(bien.veredicto, Veredicto::Abierta);

    // Si los huecos se juzgan juntos, salen de las combinaciones, sin repetir ninguna.
    let enlazados = de_huecos(
        "let a: ▯ = ▯;",
        ModoRespuesta::Escribir,
        &[],
        vec![Vec::new(), Vec::new()],
        vec![
            mala(textos(&["u8", "'1'"]), "letra-por-numero"),
            buena(textos(&["u8", "1"])),
            buena(textos(&["u16", "1"])),
        ],
    );
    assert_eq!(fichas(&enlazados), ["'1'", "1", "u8"]);
}

#[test]
fn entre_fichas_la_que_no_vale_esta_mal() {
    let reto = de_huecos(
        "let a = ▯;",
        ModoRespuesta::Elegir,
        &["2", "dos", "\"2\""],
        vec![vec![buena("2".into()), mala("dos".into(), "un-nombre")]],
        Vec::new(),
    );
    assert_eq!(rellenar(&reto, &["2"]).veredicto, Veredicto::Abierta);
    assert_eq!(rellenar(&reto, &["dos"]).veredicto, Veredicto::Alarma);
    // Esta se ofrece y nadie ha escrito por qué tentaba.
    let sin_explicar = rellenar(&reto, &["\"2\""]);
    assert_eq!(sin_explicar.veredicto, Veredicto::Alarma);
    assert!(comentarios(&sin_explicar).is_empty());
    // Y una que no se ofrece no se puede haber elegido.
    let inventada = Respuesta::Huecos {
        valores: textos(&["3"]),
    };
    evaluar(&reto, BARAJA, &inventada).unwrap_err();
}

/// `let a: ▯ = ▯;`: el tipo y el valor dependen uno del otro.
#[test]
fn los_huecos_enlazados_se_juzgan_juntos() {
    use Estado::*;
    let reto = de_huecos(
        "let a: ▯ = ▯;",
        ModoRespuesta::Escribir,
        &[],
        vec![Vec::new(), vec![mala("uno".into(), "un-nombre")]],
        vec![
            buena(textos(&["u8", "1"])),
            con_nota(textos(&["char", "'1'"]), "se pedía un número"),
            mala(textos(&["u8", "'1'"]), "letra-por-numero"),
        ],
    );
    assert_eq!(rellenar(&reto, &["u8", "1"]).veredicto, Veredicto::Abierta);
    let nota = rellenar(&reto, &["char", "'1'"]);
    assert_eq!(nota.veredicto, Veredicto::AbiertaConNota);
    let mal = rellenar(&reto, &["u8", "'1'"]);
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(
        mal.conjunto.unwrap().malentendido.as_deref(),
        Some("letra-por-numero")
    );
    // Cada parte sale en una solución, pero juntas no se conocen.
    let cruzada = rellenar(&reto, &["char", "1"]);
    assert_eq!(cruzada.veredicto, Veredicto::Desconocida);
    // Una mala conocida lo es con cualquier pareja.
    let mala = rellenar(&reto, &["bool", "uno"]);
    assert_eq!(estados(&mala), [Desconocida, Mal]);
    assert_eq!(mala.veredicto, Veredicto::Alarma);
    assert_eq!(soluciones(&reto, BARAJA).unwrap().len(), 2);
}

// ---------------------------------------------------------------------------------------------
// T05: ordenar
// ---------------------------------------------------------------------------------------------

/// El de la parada 4, con las dos primeras líneas intercambiables y dos `}` iguales.
fn la_cuenta_atras() -> Reto {
    let programa = "fn main() {
    let mut paradas = 3;
    let destino = \"Puerto\";
    while paradas > 0 {
        println!(\"{destino}: {paradas}\");
        paradas -= 1;
    }
    {
        println!(\"Fin\");
    }
}
";
    let cuerpo = Cuerpo::Ordenar {
        fijas: vec![1, 11],
        libres: vec![vec![2, 3]],
        trampas: vec![mala(
            Linea {
                linea: 2,
                texto: "let paradas = 3;".into(),
            },
            "falta-mut",
        )],
    };
    Reto {
        codigo: Some(CodigoMarcado {
            texto: programa.into(),
            marcas: Vec::new(),
        }),
        ..reto(cuerpo, compila("Puerto: 3\nPuerto: 2\nPuerto: 1\nFin\n"))
    }
}

const PARADAS: &str = "let mut paradas = 3;";
const TRAMPA: &str = "let paradas = 3;";
const DESTINO: &str = "let destino = \"Puerto\";";
const WHILE: &str = "while paradas > 0 {";
const PINTAR: &str = "println!(\"{destino}: {paradas}\");";
const RESTAR: &str = "paradas -= 1;";
const FIN: &str = "println!(\"Fin\");";

fn ordenar(lineas: &[&str]) -> Explicacion {
    let reto = la_cuenta_atras();
    let VistaCuerpo::Ordenar { lineas: vistas, .. } = vista(&reto) else {
        panic!("es de ordenar");
    };
    let mut usadas: Vec<u8> = Vec::new();
    for linea in lineas {
        // Las dos llaves de cierre son fichas distintas con el mismo texto.
        let indice = vistas
            .iter()
            .enumerate()
            .map(|(n, v)| (n as u8, std::slice::from_ref(v)))
            .find(|(n, v)| {
                let texto: String = v[0].iter().map(|f| f.texto.as_str()).collect();
                !usadas.contains(n) && texto == *linea
            })
            .unwrap()
            .0;
        usadas.push(indice);
    }
    corregir(&reto, Respuesta::Orden { lineas: usadas })
}

#[test]
fn ordenar_se_ve_sin_sangria_y_sin_pistas_del_orden() {
    let reto = la_cuenta_atras();
    let vista = VistaReto::de(&reto, BARAJA);
    assert!(vista.fichas.is_empty());
    let VistaCuerpo::Ordenar { fijas, lineas } = vista.cuerpo else {
        panic!("es de ordenar");
    };
    assert_eq!(lineas.len(), 10); // 9 que se colocan y la trampa
    assert!(
        lineas
            .iter()
            .all(|l| l[0].clase != ClaseFicha::Espacio && !l.is_empty())
    );
    let puestas: Vec<(u8, String)> = fijas
        .iter()
        .map(|f| {
            let texto = f.fichas.iter().map(|f| f.texto.as_str()).collect();
            (f.van_antes, texto)
        })
        .collect();
    assert_eq!(
        puestas,
        [(0, "fn main() {".to_string()), (9, "}".to_string())]
    );
    puesto_de_linea(&lineas, TRAMPA);
}

#[test]
fn vale_cualquier_orden_de_las_lineas_libres() {
    let cola = [WHILE, PINTAR, RESTAR, "}", "{", FIN, "}"];
    for principio in [[PARADAS, DESTINO], [DESTINO, PARADAS]] {
        let explicacion = ordenar(&[&principio[..], &cola[..]].concat());
        assert_eq!(explicacion.veredicto, Veredicto::Abierta);
        assert_eq!(estados(&explicacion), [Estado::Bien; 9]);
    }
}

#[test]
fn una_linea_fuera_de_sitio_no_estropea_las_demas() {
    use Estado::*;
    // `destino` se ha quedado detrás del `while` que lo usa.
    let explicacion = ordenar(&[PARADAS, WHILE, PINTAR, DESTINO, RESTAR, "}", "{", FIN, "}"]);
    assert_eq!(explicacion.veredicto, Veredicto::Alarma);
    let mal: Vec<usize> = estados(&explicacion)
        .iter()
        .enumerate()
        .filter(|(_, e)| **e == Mal)
        .map(|(n, _)| n)
        .collect();
    assert_eq!(mal, [2, 3]); // la que lo usa sin que exista y la que está tarde
    assert_eq!(
        comentarios(&explicacion),
        ["Esta línea usa `destino`, que todavía no existe."]
    );
}

#[test]
fn una_trampa_se_explica_y_no_confunde_al_resto() {
    let explicacion = ordenar(&[TRAMPA, DESTINO, WHILE, PINTAR, RESTAR, "}", "{", FIN, "}"]);
    assert_eq!(explicacion.veredicto, Veredicto::Alarma);
    assert_eq!(
        explicacion.partes[0].malentendido.as_deref(),
        Some("falta-mut")
    );
    // La trampa también crea `paradas`: las demás están en su sitio.
    assert_eq!(estados(&explicacion)[1..], [Estado::Bien; 8]);
    assert_eq!(explicacion.conjunto, None);
}

#[test]
fn si_faltan_lineas_se_dice_cuantas() {
    let explicacion = ordenar(&[PARADAS, DESTINO, WHILE, PINTAR, RESTAR, "}", "{"]);
    assert_eq!(explicacion.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&explicacion), [Estado::Bien; 7]);
    assert_eq!(comentarios(&explicacion), ["Faltan 2 líneas."]);
}

#[test]
fn con_todas_las_lineas_y_la_trampa_solo_falla_la_trampa() {
    let explicacion = ordenar(&[
        TRAMPA, PARADAS, DESTINO, WHILE, PINTAR, RESTAR, "}", "{", FIN, "}",
    ]);
    assert_eq!(explicacion.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&explicacion)[0], Estado::Mal);
    assert_eq!(estados(&explicacion)[1..], [Estado::Bien; 9]);
}

// ---------------------------------------------------------------------------------------------
// T07, T11 y T12
// ---------------------------------------------------------------------------------------------

#[test]
fn un_tipo_que_vale_sin_ser_el_mejor_es_un_acierto_con_nota() {
    use Estado::*;
    let filas = vec![
        fila("edad"),
        FilaTipos {
            tipos: vec![
                buena("char".to_string()),
                mala("u64".into(), "codigo-de-letra"),
            ],
            ..fila("inicial")
        },
    ];
    let cuerpo = Cuerpo::ElegirTipo {
        firma: false,
        opciones: textos(&["u8", "u64", "char", "bool"]),
        filas,
    };
    let reto = reto(cuerpo, compila(""));
    let elegir = |tipos: &[&str]| {
        corregir(
            &reto,
            Respuesta::Tipos {
                por_fila: textos(tipos),
            },
        )
    };
    assert_eq!(elegir(&["u8", "char"]).veredicto, Veredicto::Abierta);
    let nota = elegir(&["u64", "char"]);
    assert_eq!(nota.veredicto, Veredicto::AbiertaConNota);
    assert!(comentarios(&nota)[0].contains("`u8` basta"));
    let mal = elegir(&["bool", "u64"]);
    assert_eq!(estados(&mal), [Mal, Mal]);
    // El que no compila se explica con lo que se dice de la fila.
    assert!(comentarios(&mal)[0].contains("nunca pasa de 255"));
    assert_eq!(
        mal.partes[1].malentendido.as_deref(),
        Some("codigo-de-letra")
    );
}

#[test]
fn hay_que_acertar_todas_las_preguntas_de_la_ficha() {
    let pregunta = |tipo, opciones| PreguntaFicha {
        tipo,
        etiqueta: None,
        opciones,
    };
    let cuerpo = Cuerpo::LeerFicha {
        de: RetoId("R01.1".into()),
        codigo: PROGRAMA.into(),
        errores: Vec::new(),
        preguntas: vec![
            pregunta(
                TipoPregunta::Codigo,
                vec![mala("E0382".into(), "x"), buena("E0384".into())],
            ),
            pregunta(
                TipoPregunta::LineaPrincipal,
                vec![buena("3".into()), mala("4".into(), "x")],
            ),
        ],
    };
    let reto = reto(cuerpo, no_compila(&[3]));
    let responder = |a, b| {
        let por_pregunta = vec![a, b];
        corregir(&reto, Respuesta::Preguntas { por_pregunta })
    };
    assert_eq!(responder(1, 0).veredicto, Veredicto::Abierta);
    let mal = responder(1, 1);
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&mal), [Estado::Bien, Estado::Mal]);
}

#[test]
fn senalar_pide_justo_las_lineas_que_son() {
    use Estado::*;
    let cuerpo = |lineas: &[u32]| Cuerpo::Senalar {
        pregunta: "¿Dónde?".into(),
        lineas: lineas.to_vec(),
    };
    let una = reto(cuerpo(&[3]), compila(""));
    let dos = reto(cuerpo(&[2, 3]), compila(""));
    let tocar = |reto: &Reto, lineas: &[u32]| {
        corregir(
            reto,
            Respuesta::Lineas {
                lineas: lineas.to_vec(),
            },
        )
    };
    assert_eq!(tocar(&una, &[3]).veredicto, Veredicto::Abierta);
    let mal = tocar(&una, &[4]);
    assert_eq!((mal.veredicto, mal.conjunto), (Veredicto::Alarma, None));
    assert_eq!(tocar(&dos, &[3, 2]).veredicto, Veredicto::Abierta);
    let falta = tocar(&dos, &[2]);
    assert_eq!(falta.veredicto, Veredicto::Alarma);
    assert_eq!(comentarios(&falta), ["Falta 1 línea."]);
    let sobra = tocar(&dos, &[1, 2, 3]);
    assert_eq!(estados(&sobra), [Mal, Bien, Bien]);
}

// ---------------------------------------------------------------------------------------------
// T06: arreglar el error
// ---------------------------------------------------------------------------------------------

/// El ejemplo del plan: `guardar` se queda con `botin` y después hace falta.
fn sin_perder_el_botin(modo: ModoRespuesta) -> Reto {
    let zonas = |firma: &str, llamada: &str| textos(&[firma, llamada]);
    let mut mal = mala(zonas("&String", "botin"), "basta-con-la-firma");
    mal.dictamen = Some(no_compila(&[7]));
    de_zonas(
        "fn guardar(maletin: ‹String›) {}\nfn main() {\n    guardar(‹botin›);\n}\n",
        modo,
        &["unsafe", "to_owned"],
        vec![
            con_nota(zonas("&str", "&botin"), "la firma más útil"),
            con_nota(zonas("String", "botin.clone()"), "gasta otra taquilla"),
            buena(zonas("&String", "&botin")),
            mal,
        ],
    )
}

#[test]
fn hay_varios_arreglos_y_solo_uno_es_el_recomendado() {
    use Estado::*;
    let reto = sin_perder_el_botin(ModoRespuesta::Escribir);
    let arreglar = |firma: &str, llamada: &str| {
        let valores = textos(&[firma, llamada]);
        corregir(&reto, Respuesta::Zonas { valores })
    };
    // La nota del recomendado no le quita nada.
    let mejor = arreglar("& str", "&botin");
    assert_eq!(mejor.veredicto, Veredicto::Abierta);
    assert_eq!(comentarios(&mejor), ["SECRETO: la firma más útil"]);
    assert_eq!(
        arreglar("String", "botin.clone()").veredicto,
        Veredicto::AbiertaConNota
    );
    assert_eq!(arreglar("&String", "&botin").veredicto, Veredicto::Abierta);

    let mal = arreglar("&String", "botin");
    assert_eq!(mal.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&mal), [Mal, Mal]);
    let conjunto = mal.conjunto.unwrap();
    assert_eq!(conjunto.dictamen, Some(no_compila(&[7])));
    assert_eq!(conjunto.malentendido.unwrap(), "basta-con-la-firma");

    // Puede que valga: aquí no se sabe.
    let raro = arreglar("impl AsRef<str>", "&botin");
    assert_eq!(raro.veredicto, Veredicto::Desconocida);
    assert_eq!(comentarios(&raro), [""; 0]);
    let sin_cerrar = arreglar("&str", "\"botin");
    assert_eq!(comentarios(&sin_cerrar), ["Hay unas comillas sin cerrar."]);

    // Lo que el reto prohíbe está mal, aunque compile. Dentro de un texto no cuenta.
    let prohibido = arreglar("String", "botin.to_owned()");
    assert_eq!(prohibido.veredicto, Veredicto::Alarma);
    assert_eq!(
        comentarios(&prohibido),
        ["En este reto no vale usar `to_owned`."]
    );
    let en_un_texto = arreglar("&str", "\"unsafe\"");
    assert_eq!(en_un_texto.veredicto, Veredicto::Desconocida);

    let valen: Vec<Respuesta> = mejor.soluciones.into_iter().map(|s| s.respuesta).collect();
    assert_eq!(valen.len(), 3);
    assert_eq!(
        valen[0],
        Respuesta::Zonas {
            valores: textos(&["&str", "&botin"])
        }
    );
}

#[test]
fn al_elegir_un_arreglo_se_ven_todos_y_al_escribir_ninguno() {
    let reto = sin_perder_el_botin(ModoRespuesta::Elegir);
    assert!(reto.es_de_elegir());
    let VistaCuerpo::Arreglar {
        arreglos,
        zonas,
        errores,
        ..
    } = vista(&reto)
    else {
        panic!("es de arreglar");
    };
    assert_eq!((arreglos.len(), errores[0].linea), (4, 3));
    let iniciales: Vec<&str> = zonas.iter().map(|z| z.texto.as_str()).collect();
    assert_eq!(iniciales, ["String", "botin"]);
    for (arreglo, veredicto) in [
        (["&str", "&botin"], Veredicto::Abierta),
        (["&String", "botin"], Veredicto::Alarma),
    ] {
        let indice = puesto(&arreglos, &textos(&arreglo));
        assert_eq!(
            corregir(&reto, Respuesta::Opcion { indice }).veredicto,
            veredicto
        );
    }
    // Las otras dos que valen también se cuentan.
    assert_eq!(soluciones(&reto, BARAJA).unwrap().len(), 3);

    let escrito = sin_perder_el_botin(ModoRespuesta::Escribir);
    assert!(!escrito.es_de_elegir());
    let json = serde_json::to_string(&VistaReto::de(&escrito, BARAJA)).unwrap();
    assert!(json.contains("botin") && !json.contains("&botin"), "{json}");
}

// ---------------------------------------------------------------------------------------------
// T08: encontrar el fallo
// ---------------------------------------------------------------------------------------------

#[test]
fn el_fallo_se_senala_y_se_arregla() {
    use Estado::*;
    let reto = de_bug(ModoRespuesta::Escribir);
    let arreglar = |linea, arreglo: &str| {
        let arreglo = arreglo.into();
        corregir(&reto, Respuesta::Bug { linea, arreglo })
    };
    assert_eq!(arreglar(3, "let b=3;").veredicto, Veredicto::Abierta);

    let mal = arreglar(3, "let b = 4;");
    assert_eq!(estados(&mal), [Bien, Mal]);
    assert_eq!(mal.partes[1].malentendido.as_deref(), Some("cuenta-mal"));

    // La línea que tienta tiene su explicación; las demás solo están mal.
    let tentadora = arreglar(4, "println!(\"1 3\");");
    assert_eq!(tentadora.veredicto, Veredicto::Alarma);
    assert_eq!(estados(&tentadora), [Mal, Desconocida]);
    assert_eq!(
        tentadora.partes[0].malentendido.as_deref(),
        Some("imprime-mal")
    );
    assert_eq!(comentarios(&arreglar(2, "let b = 3;")), [""; 0]);

    let otro = arreglar(3, "let b = 1 + 2;");
    assert_eq!(otro.veredicto, Veredicto::Desconocida);

    // Lo que pasa y lo que tenía que pasar se ven antes de responder. Los arreglos, solo al elegir.
    for (modo, cuantos) in [(ModoRespuesta::Escribir, 0), (ModoRespuesta::Elegir, 2)] {
        let VistaCuerpo::EncontrarBug {
            salida_esperada,
            salida,
            arreglos,
            ..
        } = vista(&de_bug(modo))
        else {
            panic!("es de encontrar el fallo");
        };
        assert_eq!(
            (salida.texto.as_str(), &*salida_esperada),
            ("1 2\n", "1 3\n")
        );
        assert_eq!(arreglos.len(), cuantos);
    }
    let ajeno = Respuesta::Bug {
        linea: 3,
        arreglo: "let b = 9;".into(),
    };
    assert!(evaluar(&de_bug(ModoRespuesta::Elegir), BARAJA, &ajeno).is_err());
}

// ---------------------------------------------------------------------------------------------
// T09: completar el `match`
// ---------------------------------------------------------------------------------------------

/// Dos brazos. En el último vale la variante, y también `_`, con su nota.
fn las_rampas(modo: ModoRespuesta) -> Reto {
    de_match(
        "match ficha {\n    ▯ => 2,\n    ▯ => 1,\n}\n",
        modo,
        &["Roja", "Negra", "_"],
        vec![
            con_nota("_".into(), "si llega otra ficha, no avisa"),
            mala("_".into(), "se-lo-traga-todo"),
        ],
        |puestos| puestos[0] == 0 && puestos[1] != 0,
    )
}

#[test]
fn cada_brazo_del_match_se_corrige_aparte() {
    use Estado::*;
    let reto = las_rampas(ModoRespuesta::Elegir);
    let completar = |patrones: [&str; 2]| {
        let patrones = textos(&patrones);
        corregir(&reto, Respuesta::Brazos { patrones })
    };
    let bien = completar(["Roja", "Negra"]);
    assert_eq!(bien.veredicto, Veredicto::Abierta);
    assert_eq!(bien.conjunto, None);

    // La misma ficha: en el último brazo vale, con su nota, y en el primero no.
    let con_resto = completar(["Roja", "_"]);
    assert_eq!(con_resto.veredicto, Veredicto::AbiertaConNota);
    assert_eq!(
        comentarios(&con_resto),
        ["SECRETO: si llega otra ficha, no avisa"]
    );
    let al_reves = completar(["_", "Negra"]);
    assert_eq!(estados(&al_reves), [Mal, Bien]);
    assert_eq!(
        al_reves.partes[0].malentendido.as_deref(),
        Some("se-lo-traga-todo")
    );
    // Con el error de verdad de esa combinación.
    let conjunto = al_reves.conjunto.unwrap();
    assert_eq!(conjunto.dictamen, Some(no_compila(&[4])));

    let VistaCuerpo::CompletarMatch { brazos, paleta, .. } = vista(&reto) else {
        panic!("es de completar el match");
    };
    assert_eq!((brazos.len(), paleta.len()), (2, 3));
    // Igual de anchos: si no, se adivinaría cuál va en cada uno.
    assert_eq!((brazos[0].ancho, brazos[1].ancho), (5, 5));
}

#[test]
fn un_patron_escrito_puede_no_conocerse() {
    use Estado::*;
    let reto = las_rampas(ModoRespuesta::Escribir);
    let VistaCuerpo::CompletarMatch { paleta, .. } = vista(&reto) else {
        panic!("es de completar el match");
    };
    assert!(paleta.is_empty());
    let completar = |patrones: [&str; 2]| {
        let patrones = textos(&patrones);
        corregir(&reto, Respuesta::Brazos { patrones })
    };
    assert_eq!(
        completar(["Roja", "Negra | Verde"]).veredicto,
        Veredicto::Desconocida
    );
    // Pero si el otro brazo está mal, está mal.
    let a_medias = completar(["Negra", "Negra | Verde"]);
    assert_eq!(estados(&a_medias), [Mal, Desconocida]);
    assert_eq!(a_medias.veredicto, Veredicto::Alarma);
}

// ---------------------------------------------------------------------------------------------
// T10: la traza
// ---------------------------------------------------------------------------------------------

#[test]
fn la_traza_se_supera_con_nueve_de_cada_diez_casillas() {
    use Estado::*;
    // Cinco filas de dos: diez casillas.
    let mut reto = de_traza(
        Vocabulario::Valores,
        [["60", "—"], ["60", "40"], ["20", "40"]],
    );
    let Cuerpo::Traza { filas, .. } = &mut reto.cuerpo else {
        panic!("es de traza");
    };
    filas.extend(filas[1..].to_vec());
    let bien: Vec<Vec<String>> = filas.iter().map(|f| f.valores.clone()).collect();
    let rellenar = |fallos: usize| {
        let mut valores = bien.clone();
        for casilla in valores.iter_mut().flatten().take(fallos) {
            *casilla = "7".into();
        }
        corregir(&reto, Respuesta::Casillas { valores })
    };
    for (fallos, veredicto, cuenta) in [
        (0, Veredicto::Abierta, "10 de 10 casillas bien."),
        (1, Veredicto::Abierta, "9 de 10 casillas bien."),
        (2, Veredicto::Alarma, "8 de 10 casillas bien."),
    ] {
        let explicacion = rellenar(fallos);
        assert_eq!(explicacion.veredicto, veredicto, "{fallos} fallos");
        assert_eq!(comentarios(&explicacion), [cuenta]);
        let mal = estados(&explicacion);
        assert_eq!(mal.iter().filter(|e| **e == Mal).count(), fallos);
    }
}

#[test]
fn en_la_traza_cuenta_el_valor_y_no_como_se_escribe() {
    let reto = de_traza(
        Vocabulario::Valores,
        [["\"oro\"", "—"], ["[1, 2]", "—"], ["movido", "'G'"]],
    );
    let rellenar = |valores: [[&str; 2]; 3]| {
        let valores = valores.map(|fila| textos(&fila)).to_vec();
        corregir(&reto, Respuesta::Casillas { valores }).veredicto
    };
    assert_eq!(
        rellenar([["oro", "-"], ["[1,2]", " – "], ["movido", "'G'"]]),
        Veredicto::Abierta
    );
    assert_eq!(
        rellenar([["Oro", "-"], ["[1,3]", "-"], ["movido", "'G'"]]),
        Veredicto::Alarma
    );

    // Con la propiedad se elige de una lista: otra palabra no es un fallo, es que no encaja.
    let reto = de_traza(Vocabulario::Propiedad, [["dueño", "—"]; 3]);
    let VistaCuerpo::Traza {
        estados, lineas, ..
    } = vista(&reto)
    else {
        panic!("es de traza");
    };
    assert_eq!((estados.len(), lineas), (6, vec![2, 3, 4]));
    let valores = vec![textos(&["dueña", "—"]); 3];
    let error = evaluar(&reto, BARAJA, &Respuesta::Casillas { valores }).unwrap_err();
    assert!(matches!(error, ErrorNucleo::RespuestaNoEncaja(_)));
}

// ---------------------------------------------------------------------------------------------
// T13: escribir con red
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Las respuestas desconocidas, en el escritorio
// ---------------------------------------------------------------------------------------------

#[test]
fn el_taller_recibe_el_programa_con_la_respuesta_puesta() {
    let hueco = el_triple();
    let rellenar = |segundo: &str| Respuesta::Huecos {
        valores: textos(&["-> u32", segundo]),
    };
    let encargo = para_el_taller(&hueco, &rellenar("n + n + n")).unwrap();
    assert_eq!(encargo.archivos.len(), 1);
    assert_eq!(encargo.archivos[0].ruta, "src/main.rs");
    assert_eq!(
        encargo.archivos[0].codigo,
        "fn triple(n: u32) -> u32 { n + n + n }\n"
    );
    // Lo que ya se sabe corregir no hay que compilarlo.
    assert_eq!(para_el_taller(&hueco, &rellenar("n * 3")), None);
    assert_eq!(para_el_taller(&hueco, &rellenar("n * 3;")), None);

    let arreglo = Respuesta::Zonas {
        valores: textos(&["impl AsRef<str>", "&botin"]),
    };
    let encargo = para_el_taller(&sin_perder_el_botin(ModoRespuesta::Escribir), &arreglo).unwrap();
    assert!(
        encargo.archivos[0]
            .codigo
            .starts_with("fn guardar(maletin: impl AsRef<str>) {}\n")
    );

    // «Con red»: si falta un nombre del enunciado, que compile no basta.
    let programa = |texto: &str| Respuesta::Programa {
        texto: texto.into(),
    };
    let con_nombre = programa("fn main() { let intentos = 3 - 1; println!(\"{intentos}\"); }");
    let encargo = para_el_taller(&con_red(), &con_nombre).unwrap();
    assert_eq!(encargo.salida.texto, "2\n");
    let sin_nombre = programa("fn main() { println!(\"2\"); }");
    assert_eq!(para_el_taller(&con_red(), &sin_nombre), None);
}

#[test]
fn en_el_escritorio_se_puede_cambiar_el_programa_entero() {
    let reto = sin_perder_el_botin(ModoRespuesta::Escribir);
    let escribir = |texto: &str| Respuesta::Programa {
        texto: texto.into(),
    };
    let con_la_firma = escribir(
        "fn guardar(maletin: &str) {}\nfn main() {\n    // sin perderlo\n    guardar(&botin);\n}\n",
    );
    // Escrito a mano, sigue siendo uno de los arreglos conocidos.
    let conocido = corregir(&reto, con_la_firma);
    assert_eq!(conocido.veredicto, Veredicto::AbiertaConNota);
    let igual = escribir("fn guardar(maletin: String) {}\nfn main() {\n    guardar(botin);\n}\n");
    assert!(evaluar(&reto, BARAJA, &igual).is_err());
    let prohibido = escribir("fn main() { guardar(botin.to_owned()); }");
    assert_eq!(corregir(&reto, prohibido).veredicto, Veredicto::Alarma);

    let otro = escribir("fn main() { println!(\"hola\"); }");
    assert_eq!(
        corregir(&reto, otro.clone()).veredicto,
        Veredicto::Desconocida
    );
    let encargo = para_el_taller(&reto, &otro).unwrap();
    assert_eq!(
        encargo.archivos[0].codigo,
        "fn main() { println!(\"hola\"); }"
    );

    // Si el reto no lo permite, solo se tocan las zonas.
    let mut cerrado = reto.clone();
    let Cuerpo::Arreglar {
        edicion_libre_escritorio,
        ..
    } = &mut cerrado.cuerpo
    else {
        panic!("es de arreglar");
    };
    *edicion_libre_escritorio = false;
    assert!(evaluar(&cerrado, BARAJA, &otro).is_err());
}

fn con_red() -> Reto {
    let programa = |linea: &str| {
        format!("fn main() {{\n    let mut intentos = 3;\n    let gasto = 1;\n    {linea}\n}}\n")
    };
    let cuerpo = Cuerpo::Escribir {
        programa: true,
        con_red: true,
        firmas: Vec::new(),
        plantilla: Some("fn main() {\n}\n".into()),
        pruebas: Vec::new(),
        aceptados: vec![
            programa("intentos -= gasto; println!(\"{intentos}\");"),
            programa("intentos = intentos - gasto; println!(\"{intentos}\");"),
        ],
        nombres: vec!["intentos".into()],
        montaje: None,
    };
    reto(cuerpo, compila("2\n"))
}

#[test]
fn con_red_vale_cualquiera_de_los_programas_conocidos() {
    let reto = con_red();
    let escribir = |texto: &str| {
        let texto = texto.into();
        corregir(&reto, Respuesta::Programa { texto })
    };
    let bien = escribir(
        "fn main() { let mut intentos = 3; let uno = 1; intentos -= uno; println!(\"{intentos}\"); }",
    );
    assert_eq!(bien.veredicto, Veredicto::Abierta);
    for solucion in soluciones(&reto, BARAJA).unwrap() {
        let otra = corregir(&reto, solucion.respuesta);
        assert_eq!(otra.veredicto, Veredicto::Abierta);
    }

    // Quizá funcione: no es un fallo.
    let otro = escribir("fn main() { let intentos = 3 - 1; println!(\"{intentos}\"); }");
    assert_eq!(otro.veredicto, Veredicto::Desconocida);
    assert_eq!(comentarios(&otro), [""; 0]);
    let sin_nombre = escribir("fn main() { println!(\"2\"); }");
    assert_eq!(sin_nombre.veredicto, Veredicto::Desconocida);
    assert!(comentarios(&sin_nombre)[0].contains("`intentos`"));

    // La plantilla sin tocar no es una respuesta. Y sin red, esto es cosa del taller.
    let vacio = Respuesta::Programa {
        texto: "fn main() {\n}".into(),
    };
    assert!(evaluar(&reto, BARAJA, &vacio).is_err());
    let mut sin_red = con_red();
    let Cuerpo::Escribir { con_red, .. } = &mut sin_red.cuerpo else {
        panic!("es de escribir");
    };
    *con_red = false;
    assert_eq!(vista(&sin_red), VistaCuerpo::Pendiente);
    assert!(matches!(
        evaluar(&sin_red, BARAJA, &vacio).unwrap_err(),
        ErrorNucleo::NoDisponible(_)
    ));
}

// ---------------------------------------------------------------------------------------------
// Contenido mal hecho
// ---------------------------------------------------------------------------------------------

#[test]
fn un_reto_sin_respuesta_correcta_es_un_error_del_contenido() {
    let mut reto = opcion_multiple(false);
    let Cuerpo::OpcionMultiple { opciones, .. } = &mut reto.cuerpo else {
        panic!("es de opciones");
    };
    opciones.remove(0);
    let respuesta = Respuesta::Opcion { indice: 0 };
    for error in [
        evaluar(&reto, BARAJA, &respuesta).unwrap_err(),
        sin_responder(&reto, BARAJA).unwrap_err(),
    ] {
        assert!(matches!(error, ErrorNucleo::ContenidoInvalido(_)));
    }
}
