//! El prólogo jugado de principio a fin, paso a paso: qué pasa y en qué orden.

mod comun;

use comun::*;
use nucleo::*;

struct Juego {
    catalogo: Catalogo,
    partida: Partida,
}

impl Juego {
    fn nuevo(semilla: u64) -> Juego {
        Juego {
            catalogo: prologo(),
            partida: Partida::nueva(semilla),
        }
    }

    fn hacer(&mut self, accion: Accion) -> Resultado {
        self.partida.despachar(&self.catalogo, accion, 600).unwrap()
    }

    fn contestar(&mut self, bien: bool) -> Vec<Evento> {
        let accion = contestar(&self.catalogo, &self.partida, bien);
        de_la_cerradura(self.hacer(accion).eventos)
    }

    fn vista(&self) -> VistaPartida {
        self.partida.vista(&self.catalogo)
    }

    fn accesos(&self) -> Vec<AccesoCaja> {
        self.vista().cajas.iter().map(|c| c.acceso).collect()
    }

    fn abrir_taquilla(&mut self) {
        self.hacer(empezar(TAQUILLA));
        let secreta = combinacion_secreta(&self.partida);
        self.hacer(probar(&secreta));
    }
}

fn ruedas(vista: &VistaPartida) -> (Vec<VistaRueda>, Option<u8>, u8, u8) {
    match &vista.en_juego.as_ref().unwrap().cerradura {
        VistaCerradura::Ruedas {
            ruedas,
            rueda,
            alineadas,
            pilotos,
            ..
        } => (
            ruedas.clone(),
            *rueda,
            *alineadas,
            pilotos.expect("la historia tiene alarmas"),
        ),
        otra => panic!("no es una caja con ruedas: {otra:?}"),
    }
}

fn veredicto(evento: &Evento) -> Veredicto {
    match evento {
        Evento::ExplicacionLista { explicacion, .. } => explicacion.veredicto,
        otro => panic!("no es la explicación: {otro:?}"),
    }
}

#[test]
fn el_prologo_se_juega_entero_y_cada_caja_abre_la_siguiente() {
    use AccesoCaja::*;
    let mut juego = Juego::nuevo(1);
    assert_eq!(
        juego.accesos(),
        [Disponible, Bloqueada, Bloqueada, Bloqueada]
    );
    // K103: la taquilla es la caja 1 de 4.
    let placas: Vec<_> = juego
        .vista()
        .cajas
        .iter()
        .map(|c| {
            let contador = c.contador.unwrap();
            (contador.numero, contador.total)
        })
        .collect();
    assert_eq!(placas, [(1, 4), (2, 4), (3, 4), (4, 4)]);

    juego.hacer(empezar(TAQUILLA));
    assert_eq!(juego.accesos()[0], AMedias);
    let secreta = combinacion_secreta(&juego.partida);
    let eventos = de_la_cerradura(juego.hacer(probar(&secreta)).eventos);
    assert!(matches!(eventos[0], Evento::CombinacionProbada { .. }));
    assert_eq!(
        eventos[1..],
        [Evento::CajaAbierta {
            caja: CajaId(TAQUILLA.into())
        }]
    );
    assert_eq!(juego.accesos(), [Abierta, Disponible, Bloqueada, Bloqueada]);

    for hucha in [HUCHA_1, HUCHA_2] {
        juego.hacer(empezar(hucha));
        for _ in 0..3 {
            assert_eq!(juego.contestar(true).len(), 2);
        }
        let eventos = juego.contestar(true);
        assert!(matches!(eventos[0], Evento::ExplicacionLista { .. }));
        assert_eq!(
            eventos[1..],
            [
                Evento::RuedaAlineada {
                    rueda: 4,
                    alineadas: 4,
                    total: 4
                },
                Evento::CajaAbierta {
                    caja: CajaId(hucha.into())
                }
            ]
        );
    }

    juego.hacer(empezar(J00));
    juego.contestar(true);
    juego.contestar(true);
    // La caja del distrito tiene su propia apertura.
    assert_eq!(
        juego.contestar(true).last(),
        Some(&Evento::CajaDistritoAbierta {
            parada: Parada::Numero(0)
        })
    );
    assert_eq!(juego.accesos(), [Abierta; 4]);
    assert!(juego.vista().en_juego.unwrap().abierta);
}

#[test]
fn la_rueda_fallada_vuelve_tras_otras_dos_y_con_otra_pregunta() {
    let mut juego = Juego::nuevo(2);
    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    let fallado = reto_en_juego(&juego.vista()).unwrap();

    let eventos = juego.contestar(false);
    assert_eq!(veredicto(&eventos[0]), Veredicto::Alarma);
    assert_eq!(
        eventos[1..],
        [
            Evento::PilotoEncendido { pilotos: 1 },
            Evento::RuedaEnEspera {
                rueda: 1,
                vuelve_tras: 3
            }
        ]
    );
    let (estados, toca, alineadas, pilotos) = ruedas(&juego.vista());
    assert_eq!((toca, alineadas, pilotos), (Some(2), 0, 1));
    assert_eq!(
        estados,
        [
            VistaRueda::EnEspera { vuelve_tras: 3 },
            VistaRueda::EnJuego,
            VistaRueda::PorJugar,
            VistaRueda::PorJugar
        ]
    );

    juego.contestar(true);
    juego.contestar(true);
    assert_eq!(ruedas(&juego.vista()).1, Some(1));
    assert_ne!(reto_en_juego(&juego.vista()), Some(fallado));
}

#[test]
fn no_lo_se_explica_y_aplaza_sin_encender_piloto() {
    let mut juego = Juego::nuevo(3);
    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    let reto = reto_en_juego(&juego.vista()).unwrap();
    let eventos = de_la_cerradura(juego.hacer(Accion::NoLoSe { reto }).eventos);
    assert_eq!(veredicto(&eventos[0]), Veredicto::NoLoSe);
    assert_eq!(
        eventos[1..],
        [Evento::RuedaEnEspera {
            rueda: 1,
            vuelve_tras: 3
        }]
    );
    assert_eq!(ruedas(&juego.vista()).3, 0);
}

fn responder(reto: &RetoId, respuesta: Respuesta) -> Accion {
    Accion::Responder {
        reto: reto.clone(),
        respuesta,
        seguridad: None,
        tiempo_ms: 60_000,
        compilada: None,
    }
}

/// Una hucha empezada con el reto que se pida en su primera rueda.
fn con_reto(semilla: u64, sirve: impl Fn(&Reto) -> bool) -> Juego {
    (semilla..semilla + 200)
        .find_map(|semilla| {
            let mut juego = Juego::nuevo(semilla);
            juego.abrir_taquilla();
            juego.hacer(empezar(HUCHA_1));
            let id = reto_en_juego(&juego.vista())?;
            sirve(juego.catalogo.reto(&id)?).then_some(juego)
        })
        .expect("ese reto sale con alguna semilla")
}

/// K41: en la web no hay compilador. Lo que no se conoce no es un fallo: no enciende piloto y vuelve
/// la misma pregunta.
#[test]
fn una_respuesta_desconocida_no_es_un_fallo_y_vuelve_la_misma_pregunta() {
    use nucleo::contenido::{Cuerpo, ModoRespuesta};
    let mut juego = con_reto(0, |reto| {
        matches!(
            reto.cuerpo,
            Cuerpo::Hueco {
                modo: ModoRespuesta::Escribir,
                ..
            }
        )
    });
    let reto = reto_en_juego(&juego.vista()).unwrap();
    let respuesta = Respuesta::Huecos {
        valores: vec!["1 + 1".into()],
    };
    let eventos = de_la_cerradura(juego.hacer(responder(&reto, respuesta)).eventos);
    assert_eq!(veredicto(&eventos[0]), Veredicto::Desconocida);
    assert_eq!(
        eventos[1..],
        [Evento::RuedaEnEspera {
            rueda: 1,
            vuelve_tras: 3
        }]
    );
    assert_eq!(ruedas(&juego.vista()).3, 0);
    juego.contestar(true);
    juego.contestar(true);
    assert_eq!(reto_en_juego(&juego.vista()), Some(reto));
}

/// En el escritorio decide el compilador (plan 2.4.5). De lo que el contenido ya conoce, no.
#[test]
fn una_respuesta_desconocida_vale_lo_que_diga_el_compilador() {
    use nucleo::contenido::{Cuerpo, ModoRespuesta};
    let probar = |valor: &str, compilada| {
        let mut juego = con_reto(0, |reto| {
            matches!(
                reto.cuerpo,
                Cuerpo::Hueco {
                    modo: ModoRespuesta::Escribir,
                    ..
                }
            )
        });
        let reto = reto_en_juego(&juego.vista()).unwrap();
        let mut accion = responder(
            &reto,
            Respuesta::Huecos {
                valores: vec![valor.into()],
            },
        );
        let Accion::Responder {
            compilada: dicho, ..
        } = &mut accion
        else {
            unreachable!()
        };
        *dicho = compilada;
        let eventos = de_la_cerradura(juego.hacer(accion).eventos);
        (veredicto(&eventos[0]), ruedas(&juego.vista()).3)
    };
    assert_eq!(probar("1 + 1", None), (Veredicto::Desconocida, 0));
    assert_eq!(probar("1 + 1", Some(true)), (Veredicto::AbiertaConNota, 0));
    assert_eq!(probar("1 + 1", Some(false)), (Veredicto::Alarma, 1));
}

/// K34: «No compila» estaba bien y el motivo no. Ni abre ni enciende piloto, y vuelve otra pregunta.
#[test]
fn un_casi_no_enciende_piloto_y_vuelve_con_otra_pregunta() {
    use nucleo::contenido::{Cuerpo, Dictamen};
    let mut juego = con_reto(0, |reto| {
        matches!(reto.cuerpo, Cuerpo::Compila { .. })
            && matches!(reto.dictamen, Some(Dictamen::NoCompila { .. }))
    });
    let reto = reto_en_juego(&juego.vista()).unwrap();
    let Accion::Responder {
        respuesta: Respuesta::NoCompila { motivo, linea },
        ..
    } = contestar(&juego.catalogo, &juego.partida, true)
    else {
        panic!("la respuesta es que no compila");
    };
    let respuesta = Respuesta::NoCompila {
        motivo: 1 - motivo,
        linea,
    };
    let eventos = de_la_cerradura(juego.hacer(responder(&reto, respuesta)).eventos);
    assert_eq!(veredicto(&eventos[0]), Veredicto::Casi);
    assert!(matches!(eventos[1..], [Evento::RuedaEnEspera { .. }]));
    assert_eq!(ruedas(&juego.vista()).3, 0);
    juego.contestar(true);
    juego.contestar(true);
    assert_ne!(reto_en_juego(&juego.vista()), Some(reto));
}

#[test]
fn con_tres_pilotos_los_fallos_ya_no_encienden_mas_y_la_caja_se_sigue_pudiendo_abrir() {
    let mut juego = Juego::nuevo(4);
    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    let pilotos: usize = (0..6)
        .flat_map(|_| juego.contestar(false))
        .filter(|e| matches!(e, Evento::PilotoEncendido { .. }))
        .count();
    assert_eq!(pilotos, 3);
    for _ in 0..4 {
        juego.contestar(true);
    }
    assert!(juego.vista().en_juego.unwrap().abierta);
}

#[test]
fn si_se_acaban_los_intentos_de_la_taquilla_se_ensena_y_se_empieza_otra() {
    let mut juego = Juego::nuevo(5);
    juego.hacer(empezar(TAQUILLA));
    let secreta = combinacion_secreta(&juego.partida);
    // Tres cifras que no están en la combinación: seguro que no la abren.
    let mala: String = ('0'..='9')
        .filter(|c| !secreta.contains(*c))
        .take(3)
        .collect();
    let mut eventos = Vec::new();
    for _ in 0..6 {
        eventos = juego.hacer(probar(&mala)).eventos;
    }
    let cifras: Vec<u8> = secreta.bytes().map(|b| b - b'0').collect();
    assert_eq!(
        eventos[1..],
        [Evento::AlarmaClasica {
            combinacion: cifras
        }]
    );
    // Ya no admite más intentos, pero la partida sigue: se empieza otra.
    let error = juego
        .partida
        .despachar(&juego.catalogo, probar(&mala), 600)
        .unwrap_err();
    assert!(matches!(error, ErrorNucleo::CajaEquivocada(_)));
    juego.abrir_taquilla();
    assert_eq!(juego.accesos()[1], AccesoCaja::Disponible);
}

#[test]
fn teclear_mal_la_combinacion_se_explica_y_no_gasta_intento() {
    let mut juego = Juego::nuevo(6);
    juego.hacer(empezar(TAQUILLA));
    let antes = juego.vista();
    let resultado = juego.hacer(probar("44"));
    assert!(matches!(
        &resultado.eventos[..],
        [Evento::CombinacionRechazada { motivo }] if motivo.contains("repetido")
    ));
    assert_eq!(resultado.vista, antes);
    assert!(!resultado.guardar);
}

#[test]
fn se_puede_dejar_una_caja_a_medias_y_repetir_una_abierta() {
    let mut juego = Juego::nuevo(7);
    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    juego.contestar(true);
    let a_medias = juego.vista();
    // Repetir la taquilla y volver: la hucha sigue donde estaba.
    let repetida = juego.hacer(empezar(TAQUILLA)).vista.en_juego.unwrap();
    assert!(!repetida.abierta);
    assert_eq!(repetida.caja.unwrap().acceso, AccesoCaja::Abierta);
    assert_eq!(juego.hacer(empezar(HUCHA_1)).vista, a_medias);
    // Pulsar otra vez en la caja que ya se tiene delante no cambia nada que guardar.
    assert!(!juego.hacer(empezar(HUCHA_1)).guardar);
}

#[test]
fn lo_que_no_se_puede_hacer_da_su_error() {
    let mut juego = Juego::nuevo(8);
    let mut error = |accion| {
        juego
            .partida
            .despachar(&juego.catalogo, accion, 600)
            .unwrap_err()
    };
    let reto = RetoId("R00.1".into());
    assert_eq!(
        error(Accion::NoLoSe { reto: reto.clone() }),
        ErrorNucleo::SinReto
    );
    assert_eq!(
        error(empezar(J00)),
        ErrorNucleo::CajaBloqueada(J00.to_string())
    );
    assert_eq!(
        error(empezar("no-existe")),
        ErrorNucleo::CajaDesconocida("no-existe".into())
    );
    // La caja existe, pero no en esa parada.
    let otra_parada = Accion::EmpezarCaja {
        parada: Parada::Numero(5),
        caja: CajaId(TAQUILLA.into()),
    };
    assert_eq!(
        error(otra_parada),
        ErrorNucleo::CajaDesconocida(TAQUILLA.into())
    );
    assert_eq!(
        error(probar("123")),
        ErrorNucleo::CajaEquivocada(TAQUILLA.into())
    );

    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    let esperado = reto_en_juego(&juego.vista()).unwrap().0;
    let otro = RetoId("R00.19".into());
    let error = juego
        .partida
        .despachar(&juego.catalogo, Accion::NoLoSe { reto: otro }, 600)
        .unwrap_err();
    assert_eq!(
        error,
        ErrorNucleo::RetoEquivocado {
            esperado,
            recibido: "R00.19".into()
        }
    );
}

#[test]
fn el_perfil_y_la_dificultad_se_cambian_y_se_guardan() {
    let mut juego = Juego::nuevo(9);
    juego.hacer(Accion::CambiarPerfil {
        perfil: Perfil {
            alias: "  Reme  ".into(),
            trato: Trato::Femenino,
            silueta: Silueta::C,
            panuelo: Panuelo::PanueloCardenillo,
        },
    });
    juego.hacer(Accion::CambiarAjustesDeJuego {
        ajustes: AjustesDeJuego {
            dificultad: Dificultad::Aprendiz,
            limite_repaso: 99,
            ..AjustesDeJuego::default()
        },
    });
    let cargada = Partida::cargar(&juego.partida.exportar(), &juego.catalogo).unwrap();
    let vista = cargada.partida.vista(&juego.catalogo);
    assert_eq!(vista.perfil.alias, "Reme");
    assert_eq!(vista.perfil.trato, Trato::Femenino);
    assert_eq!(vista.ajustes.dificultad, Dificultad::Aprendiz);
    // Un número fuera de sus límites se arregla solo.
    assert_eq!(vista.ajustes.limite_repaso, 15);
}

#[test]
fn el_dia_empieza_a_las_cuatro_y_nunca_retrocede() {
    let mut juego = Juego::nuevo(10);
    let mut dia_tras = |ahora: u32| {
        let accion = Accion::CambiarPerfil {
            perfil: Perfil::default(),
        };
        juego
            .partida
            .despachar(&juego.catalogo, accion, ahora)
            .unwrap();
        guardada(&juego.partida)["reloj"]["dia_actual"]
            .as_u64()
            .unwrap()
    };
    const DIA: u32 = 24 * 60;
    assert_eq!(dia_tras(3 * DIA + 90), 2); // la 1:30 cuenta como la noche anterior
    assert_eq!(dia_tras(3 * DIA + 4 * 60), 3);
    assert_eq!(dia_tras(DIA), 3); // el reloj del equipo ha retrocedido
}

#[test]
fn una_partida_danada_o_de_otra_version_no_se_carga() {
    let mut juego = Juego::nuevo(11);
    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    let buena = guardada(&juego.partida);
    let cargar = |estropear: &dyn Fn(&mut serde_json::Value)| {
        let mut json = buena.clone();
        estropear(&mut json);
        Partida::cargar(&json.to_string(), &juego.catalogo)
    };
    assert_eq!(cargar(&|_| {}).unwrap().partida, juego.partida);

    // De una versión más nueva: ni se intenta leer el resto.
    let nueva = Partida::cargar(r#"{"version":2,"lo_que_sea":true}"#, &juego.catalogo);
    assert_eq!(nueva, Err(ErrorNucleo::PartidaDeOtraVersion { version: 2 }));

    let danadas: [&dyn Fn(&mut serde_json::Value); 8] = [
        &|j| j["version"] = 0.into(),
        &|j| j["perfil"] = "nadie".into(),
        &|j| j["en_juego"]["caja"] = "J00".into(),
        &|j| j["economia"]["monedas"] = (-5).into(),
        &|j| j["cajas"][TAQUILLA]["taquilla"]["combinacion"] = serde_json::json!([1, 2]),
        &|j| j["cajas"][HUCHA_1]["ruedas"]["cola"] = serde_json::json!([0, 1, 2, 9]),
        &|j| j["cajas"][HUCHA_1]["ruedas"]["pilotos"] = 4.into(),
        &|j| j["rng"] = "azar".into(),
    ];
    for (caso, estropear) in danadas.into_iter().enumerate() {
        assert!(
            matches!(cargar(estropear), Err(ErrorNucleo::PartidaDanada(_))),
            "el caso {caso} se ha cargado"
        );
    }
}

/// Entre una versión y otra puede desaparecer una caja o cambiar por dentro: se aparta esa, y lo demás
/// sigue donde estaba.
#[test]
fn una_caja_que_ya_no_encaja_se_aparta_y_el_resto_sigue() {
    let mut juego = Juego::nuevo(12);
    juego.abrir_taquilla();
    juego.hacer(empezar(HUCHA_1));
    let mut json = guardada(&juego.partida);
    // Lo que se guardó de una pregunta que ya no existe.
    let rueda = &mut json["cajas"][HUCHA_1]["ruedas"]["ruedas"][2];
    rueda["variante"] = "R00.999".into();
    rueda["vistas"] = serde_json::json!(["R00.999"]);
    let cargada = Partida::cargar(&json.to_string(), &juego.catalogo).unwrap();
    assert_eq!(cargada.apartadas, [CajaId(HUCHA_1.into())]);
    let vista = cargada.partida.vista(&juego.catalogo);
    assert_eq!(vista.en_juego, None);
    assert_eq!(vista.cajas[0].acceso, AccesoCaja::Abierta);
    assert_eq!(vista.cajas[1].acceso, AccesoCaja::Disponible);
}
