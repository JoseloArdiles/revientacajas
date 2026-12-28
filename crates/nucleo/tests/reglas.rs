//! Las reglas de la cerradura, una a una: el botín, las alarmas, las pistas, el silenciador, la
//! pregunta del porqué, los refuerzos de Reme y las llaves (canon d.3 a d.9).

mod comun;

use comun::ciudad::*;
use comun::*;
use nucleo::contenido::*;
use nucleo::*;

const HUCHA: &str = "01/hucha";

fn monedas(ciudad: &Ciudad) -> u32 {
    ciudad.vista().monedas
}

/// Lo que ha entrado en la bolsa con la última respuesta.
fn a_la_bolsa(eventos: &[Evento]) -> u32 {
    let botin = eventos.iter().find_map(|e| match e {
        Evento::BotinALaBolsa { monedas } => Some(*monedas),
        _ => None,
    });
    botin.expect("la rueda ha dado botín")
}

// ---------------------------------------------------------------------------------------------
// Botín y alarmas
// ---------------------------------------------------------------------------------------------

#[test]
fn una_hucha_limpia_da_cuarenta_monedas_y_la_cuarta_parte_de_prima() {
    let mut ciudad = Ciudad::nueva(1);
    assert_eq!(monedas(&ciudad), 60);
    ciudad.empezar(HUCHA);
    assert_eq!(a_la_bolsa(&ciudad.contestar(true)), 10);
    // Hasta abrir la caja, el dinero está en la bolsa y no en el bolsillo.
    assert_eq!((ciudad.cerradura().bolsa, monedas(&ciudad)), (10, 60));
    let eventos = ciudad.acertar_todo();
    let cobrado = Evento::BotinCobrado {
        monedas: 40,
        prima: 10,
    };
    assert!(eventos.contains(&cobrado));
    assert_eq!(monedas(&ciudad), 110);
    let resumen = ciudad.cerradura().resumen.unwrap();
    assert_eq!((resumen.cobro.bolsa, resumen.cobro.prima), (40, 10));
    assert_eq!((resumen.aciertos, resumen.a_la_primera), (4, 4));
    let perfecta = Composicion {
        valian: 40,
        porcentaje_de_prima: 25,
        prima_posible: 10,
        ..Composicion::default()
    };
    assert_eq!(
        (resumen.repetida, resumen.composicion),
        (false, Some(perfecta))
    );

    // Repetirla da la cuarta parte y no tiene prima.
    ciudad.empezar(HUCHA);
    assert_eq!(a_la_bolsa(&ciudad.contestar(true)), 2);
    ciudad.acertar_todo();
    assert_eq!(monedas(&ciudad), 118);
    let resumen = ciudad.cerradura().resumen.unwrap();
    let repetida = Composicion {
        valian: 8,
        ..Composicion::default()
    };
    assert_eq!(
        (resumen.repetida, resumen.composicion),
        (true, Some(repetida))
    );
}

#[test]
fn el_resumen_dice_por_donde_se_ha_ido_cada_moneda() {
    let mut ciudad = Ciudad::nueva(2);
    ciudad.empezar(HUCHA);
    // La 1 se falla, y vuelve por el 40 %: 4 monedas. En la 2 se paga el estetoscopio: 7 de 10.
    ciudad.contestar(false);
    pedir_pista(&mut ciudad);
    let segunda = ciudad.cerradura().reto.unwrap().id;
    ciudad.acertar_todo();
    let resumen = ciudad.cerradura().resumen.unwrap();
    assert_eq!((resumen.cobro.bolsa, resumen.cobro.prima), (31, 3));
    let composicion = resumen.composicion.unwrap();
    assert_eq!(
        composicion,
        Composicion {
            valian: 40,
            por_tropiezos: 6,
            por_pistas: 3,
            porcentaje_de_prima: 10,
            prima_posible: 10,
        }
    );
    let como: Vec<_> = resumen
        .ruedas
        .iter()
        .map(|r| (r.intentos, r.pista, r.botin))
        .collect();
    assert_eq!(como, [(2, 0, 4), (1, 1, 7), (1, 0, 10), (1, 0, 10)]);
    assert_eq!(resumen.ruedas[1].reto, segunda);
}

#[test]
fn las_cuentas_del_resumen_cuadran_con_una_alarma_general_y_una_marcha_menos() {
    let mut ciudad = Ciudad::nueva(3);
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    ciudad.contestar(true);
    for _ in 0..3 {
        ciudad.contestar(false);
    }
    ciudad.hacer(Accion::BajarMarcha {
        caja: CajaId(HUCHA.into()),
        aceptar: true,
    });
    ciudad.acertar_todo();
    let resumen = ciudad.cerradura().resumen.unwrap();
    let suyo = resumen.composicion.unwrap();
    assert_eq!((suyo.valian, suyo.por_pistas), (40, 0));
    assert_eq!(resumen.cobro.bolsa + suyo.por_tropiezos, 40);
    assert_eq!((suyo.porcentaje_de_prima, resumen.cobro.prima), (0, 0));
}

#[test]
fn cada_caja_dice_cuantas_de_sus_ruedas_estan_alineadas() {
    let mut ciudad = Ciudad::nueva(1);
    let ruedas = |ciudad: &Ciudad| {
        let vista = ciudad.vista();
        let hucha = vista.cajas.iter().find(|c| c.id.0 == HUCHA).unwrap();
        (hucha.ruedas.cuantas, hucha.ruedas.total)
    };
    assert_eq!(ruedas(&ciudad), (0, 4));
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    ciudad.contestar(false);
    assert_eq!(ruedas(&ciudad), (1, 4));
    ciudad.acertar_todo();
    assert_eq!(ruedas(&ciudad), (4, 4));
    // Al repetirla no se pierde lo que ya se había hecho.
    ciudad.empezar(HUCHA);
    assert_eq!(ruedas(&ciudad), (4, 4));
}

#[test]
fn un_fallo_deja_la_rueda_en_el_40_y_no_saberlo_en_el_60() {
    let mut ciudad = Ciudad::nueva(2);
    ciudad.empezar(HUCHA);
    ciudad.contestar(false);
    let reto = ciudad.cerradura().reto.unwrap().id;
    ciudad.hacer(Accion::NoLoSe { reto });
    // Toca la 3, vuelven la 1 y la 2, y al final va la 4.
    let botines: Vec<u32> = (0..4)
        .map(|_| a_la_bolsa(&ciudad.contestar(true)))
        .collect();
    assert_eq!(botines, [10, 4, 6, 10]);
    // Con un piloto, la prima es del 10 %: 3 monedas de 30.
    assert_eq!(monedas(&ciudad), 60 + 30 + 3);
}

#[test]
fn a_la_tercera_alarma_se_cae_la_mitad_de_la_bolsa_una_sola_vez() {
    let mut ciudad = Ciudad::nueva(3);
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    ciudad.contestar(true);
    assert!(hay!(
        ciudad.contestar(false),
        Evento::PilotoEncendido { pilotos: 1 }
    ));
    assert!(hay!(
        ciudad.contestar(false),
        Evento::PilotoEncendido { pilotos: 2 }
    ));
    let eventos = ciudad.contestar(false);
    assert!(hay!(eventos, Evento::AlarmaGeneral { bolsa_perdida: 10 }));
    assert_eq!(ciudad.cerradura().bolsa, 10);
    assert_eq!(ciudad.cerradura().marcha, Marcha::Ofrecida);
    // La cuarta ya no hace nada: nunca se castiga dos veces.
    let eventos = ciudad.contestar(false);
    assert!(!hay!(
        eventos,
        Evento::PilotoEncendido { .. } | Evento::AlarmaGeneral { .. }
    ));
    assert_eq!(ciudad.cerradura().bolsa, 10);
    // Y sin prima.
    assert!(hay!(
        ciudad.acertar_todo(),
        Evento::BotinCobrado { prima: 0, .. }
    ));
}

#[test]
fn con_una_marcha_menos_no_hay_mas_alarmas_y_el_botin_es_la_mitad() {
    let mut ciudad = Ciudad::nueva(4);
    ciudad.empezar("01/hucha");
    ciudad.acertar_todo();
    ciudad.empezar("01/fuerte");
    let bajar = |aceptar| Accion::BajarMarcha {
        caja: CajaId("01/fuerte".into()),
        aceptar,
    };
    // Sin alarma general nadie lo ha ofrecido.
    assert!(matches!(
        ciudad.error(bajar(true)),
        ErrorNucleo::NoPermitido(_)
    ));
    for _ in 0..3 {
        ciudad.contestar(false);
    }
    ciudad.hacer(bajar(true));
    let cerradura = ciudad.cerradura();
    assert_eq!(
        (cerradura.marcha, cerradura.silenciador),
        (Marcha::Baja, None)
    );
    // Las preguntas que quedan son de los dos primeros niveles.
    while !ciudad.vista().en_juego.unwrap().abierta {
        assert!(ciudad.reto().nivel <= Nivel::N2);
        ciudad.contestar(true);
    }
    // Una sin fallar vale 7 (la mitad de 15); las tres falladas, 3 cada una (el 40 %).
    assert_eq!(ciudad.cerradura().resumen.unwrap().cobro.bolsa, 7 + 3 * 3);
}

#[test]
fn en_aprendiz_las_alarmas_se_encienden_pero_no_cuestan_nada() {
    let mut ciudad = Ciudad::nueva(5);
    ciudad.dificultad(Dificultad::Aprendiz);
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    for _ in 0..2 {
        ciudad.contestar(false);
    }
    let eventos = ciudad.contestar(false);
    assert!(hay!(eventos, Evento::AlarmaGeneral { bolsa_perdida: 0 }));
    assert_eq!(ciudad.cerradura().silenciador, None);
    // 10 + 3 × 4 y su cuarta parte: 22 + 6 (5,5 redondeado).
    let eventos = ciudad.acertar_todo();
    assert!(hay!(
        eventos,
        Evento::BotinCobrado {
            monedas: 22,
            prima: 6
        }
    ));
}

#[test]
fn la_lamina_se_ve_mientras_se_piensa_segun_la_dificultad_y_solo_hasta_donde_decide() {
    let mut ciudad = Ciudad::con_retos(7, |reto| {
        if !reto.pistas.is_empty() {
            reto.pistas[1].paso_guion = Some(2);
        }
    });
    ciudad.empezar(HUCHA);
    let hasta = |ciudad: &Ciudad| {
        let lamina = ciudad.cerradura().turno.lamina;
        lamina.map(|l| (l.guion, l.hasta))
    };
    // La primera rueda es de nivel N1.
    let entera = Some(("L00".to_string(), 2));
    assert_eq!(hasta(&ciudad), entera);
    ciudad.dificultad(Dificultad::Maestro);
    assert_eq!(hasta(&ciudad), None);
    ciudad.ajustar(|a| a.lamina_en_reto = LaminaEnReto::Siempre);
    assert_eq!(hasta(&ciudad), entera);
    ciudad.ajustar(|a| {
        a.dificultad = Dificultad::Oficial;
        a.lamina_en_reto = LaminaEnReto::SegunDificultad;
    });
    // La segunda es de N2: ahí la abren los rayos X, y en Aprendiz se ve siempre.
    ciudad.contestar(true);
    assert_eq!(hasta(&ciudad), None);
    ciudad.dificultad(Dificultad::Aprendiz);
    assert_eq!(hasta(&ciudad), entera);

    // Sin saber dónde parar no se enseña: regalaría la respuesta.
    let mut ciudad = Ciudad::nueva(7);
    ciudad.dificultad(Dificultad::Aprendiz);
    ciudad.empezar(HUCHA);
    assert_eq!(hasta(&ciudad), None);
}

#[test]
fn en_maestro_el_botin_es_vez_y_media_y_la_prima_solo_sin_alarmas() {
    let mut ciudad = Ciudad::nueva(6);
    ciudad.dificultad(Dificultad::Maestro);
    ciudad.empezar(HUCHA);
    ciudad.contestar(false);
    let eventos = ciudad.acertar_todo();
    assert!(hay!(
        eventos,
        Evento::BotinCobrado {
            monedas: 51,
            prima: 0
        }
    ));
}

// ---------------------------------------------------------------------------------------------
// Silenciador y pistas
// ---------------------------------------------------------------------------------------------

#[test]
fn el_silenciador_protege_de_una_alarma_y_se_gasta_al_probar() {
    let mut ciudad = Ciudad::nueva(7);
    ciudad.empezar(HUCHA);
    let poner = || Accion::PonerSilenciador {
        caja: CajaId(HUCHA.into()),
    };
    assert_eq!(ciudad.cerradura().silenciador, Some(Silenciador::Quitado));
    assert!(matches!(ciudad.error(poner()), ErrorNucleo::NoPermitido(_)));
    ciudad.hacer(Accion::ComprarSilenciador);
    ciudad.hacer(Accion::ComprarSilenciador);
    assert_eq!((monedas(&ciudad), ciudad.vista().silenciadores), (0, 2));
    // «Aquí no se fía, colega.»
    let sin_dinero = ErrorNucleo::FaltanMonedas { faltan: 30 };
    assert_eq!(ciudad.error(Accion::ComprarSilenciador), sin_dinero);

    ciudad.hacer(poner());
    assert_eq!(ciudad.cerradura().silenciador, Some(Silenciador::Puesto));
    // Decir «No lo sé todavía» no es probar: sigue puesto.
    let reto = ciudad.cerradura().reto.unwrap().id;
    ciudad.hacer(Accion::NoLoSe { reto });
    assert_eq!(ciudad.cerradura().silenciador, Some(Silenciador::Puesto));

    let eventos = ciudad.contestar(false);
    assert!(hay!(eventos, Evento::SilenciadorGastado { quedan: 1 }));
    assert!(!hay!(eventos, Evento::PilotoEncendido { .. }));
    assert_eq!(ciudad.cerradura().pilotos, Some(0));
    // Para la llave ha sido un fallo como otro cualquiera, y para el botín, también.
    assert_eq!(ciudad.guardado_de("C01.2")["fallos_seguidos"], 1);
    assert!(hay!(
        ciudad.contestar(false),
        Evento::PilotoEncendido { pilotos: 1 }
    ));
}

#[test]
fn en_el_bolsillo_caben_tres_silenciadores() {
    let mut ciudad = Ciudad::nueva(8);
    ciudad.retocar(|j| j["economia"]["monedas"] = 500.into());
    for _ in 0..3 {
        ciudad.hacer(Accion::ComprarSilenciador);
    }
    let error = ciudad.error(Accion::ComprarSilenciador);
    assert!(matches!(error, ErrorNucleo::NoPermitido(_)));
    assert_eq!(monedas(&ciudad), 410);
}

fn pedir_pista(ciudad: &mut Ciudad) -> Vec<Evento> {
    let reto = ciudad.cerradura().reto.unwrap().id;
    ciudad.hacer(Accion::PedirPista { reto })
}

#[test]
fn el_tuerto_cobra_una_parte_de_la_rueda_y_las_pistas_van_en_orden() {
    let mut ciudad = Ciudad::nueva(9);
    ciudad.abrir(HUCHA);
    ciudad.empezar("01/fuerte");
    let siguiente = |ciudad: &Ciudad| {
        let pista = ciudad.cerradura().tuerto.unwrap().siguiente;
        pista.map(|p| (p.nivel, p.coste, p.de))
    };
    // 15 monedas: queda el 75 % (11), el 50 % (7) y el 25 % (3).
    assert_eq!(siguiente(&ciudad), Some((1, 4, 15)));
    let eventos = pedir_pista(&mut ciudad);
    assert!(
        hay!(eventos, Evento::PistaAbierta { pista, gratis: false } if pista.texto == "Escucha")
    );
    assert_eq!(siguiente(&ciudad), Some((2, 4, 11)));
    pedir_pista(&mut ciudad);
    assert_eq!(siguiente(&ciudad), Some((3, 4, 7)));
    pedir_pista(&mut ciudad);
    assert_eq!(siguiente(&ciudad), None);
    assert_eq!(ciudad.cerradura().tuerto.unwrap().abiertas.len(), 3);
    let reto = ciudad.cerradura().reto.unwrap().id;
    let error = ciudad.error(Accion::PedirPista { reto });
    assert!(matches!(error, ErrorNucleo::NoPermitido(_)));
    assert_eq!(a_la_bolsa(&ciudad.contestar(true)), 3);
    // Pedir pistas no enciende ningún piloto.
    assert_eq!(ciudad.cerradura().pilotos, Some(0));
}

#[test]
fn tras_tres_minutos_el_estetoscopio_es_gratis_una_vez_por_rueda() {
    let mut ciudad = Ciudad::nueva(10);
    ciudad.empezar(HUCHA);
    let desde = ciudad.ahora + 3;
    let siguiente = ciudad.cerradura().tuerto.unwrap().siguiente.unwrap();
    assert_eq!(siguiente.gratis_desde, Some(desde));
    ciudad.ahora = desde;
    let eventos = pedir_pista(&mut ciudad);
    assert!(hay!(eventos, Evento::PistaAbierta { gratis: true, .. }));
    // El botín, entero. Pero la llave no sube: la pista se ha visto igual.
    assert_eq!(a_la_bolsa(&ciudad.contestar(true)), 10);
    assert_eq!(ciudad.guardado_de("C01.1")["caja"], 1);
    assert_eq!(ciudad.guardado_de("C01.1")["dias_limpios"], 0);
}

#[test]
fn con_la_chuleta_la_llave_baja() {
    let mut ciudad = Ciudad::nueva(11);
    ciudad.poner_llave("C01.1", 3, 0, false);
    ciudad.empezar(HUCHA);
    for _ in 0..3 {
        pedir_pista(&mut ciudad);
    }
    ciudad.contestar(true);
    assert_eq!(ciudad.guardado_de("C01.1")["caja"], 2);
}

// ---------------------------------------------------------------------------------------------
// La pregunta del porqué y la seguridad
// ---------------------------------------------------------------------------------------------

/// Todos los retos preguntan por qué, y la primera razón es la buena.
fn con_porques(semilla: u64) -> Ciudad {
    Ciudad::con_retos(semilla, |reto| {
        reto.porque = vec![
            buena("Porque sí".to_string()),
            mala("Porque no".into(), "idea-C01.1"),
            mala("Porque a veces".into(), "idea-C01.1"),
        ];
    })
}

fn decir_por_que(ciudad: &mut Ciudad, bien: bool) -> Vec<Evento> {
    let cerradura = ciudad.cerradura();
    let razones = cerradura.turno.porque.expect("falta decir por qué");
    let razon = razones.iter().position(|r| (r == "Porque sí") == bien);
    ciudad.hacer(Accion::ResponderPorque {
        reto: cerradura.reto.unwrap().id,
        razon: razon.unwrap() as u8,
    })
}

#[test]
fn con_un_concepto_nuevo_se_pregunta_por_que_antes_de_abrir() {
    let mut ciudad = con_porques(12);
    ciudad.empezar(HUCHA);
    let eventos = ciudad.contestar(true);
    // La explicación espera: contarla ahora sería dar la respuesta.
    assert!(matches!(&eventos[0], Evento::PreguntaPorque { razones, .. } if razones.len() == 3));
    assert!(!hay!(
        eventos,
        Evento::ExplicacionLista { .. } | Evento::RuedaAlineada { .. }
    ));
    // Mientras tanto no se puede hacer otra cosa con esa rueda.
    let reto = ciudad.cerradura().reto.unwrap().id;
    let accion = ciudad.responder(true, None, 60_000);
    assert!(matches!(ciudad.error(accion), ErrorNucleo::NoPermitido(_)));
    let error = ciudad.error(Accion::PedirPista { reto });
    assert!(matches!(error, ErrorNucleo::NoPermitido(_)));

    let eventos = decir_por_que(&mut ciudad, true);
    let Evento::ExplicacionLista { explicacion, .. } = &eventos[0] else {
        panic!("primero, la explicación");
    };
    let porque = explicacion.porque.as_ref().unwrap();
    assert!(porque.bien && porque.razon_buena == "Porque sí");
    assert_eq!(a_la_bolsa(&eventos), 10);
}

#[test]
fn acertar_sin_saber_por_que_encaja_con_dudas() {
    let mut ciudad = con_porques(13);
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    let eventos = decir_por_que(&mut ciudad, false);
    assert_eq!(a_la_bolsa(&eventos), 5);
    assert!(!hay!(eventos, Evento::PilotoEncendido { .. }));
    // La llave se talla, pero ese acierto no es limpio.
    assert_eq!(ciudad.guardado_de("C01.1")["caja"], 1);
    assert_eq!(ciudad.guardado_de("C01.1")["dias_limpios"], 0);
}

#[test]
fn la_partida_guardada_recuerda_que_falta_el_porque() {
    let mut ciudad = con_porques(14);
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    let antes = ciudad.partida.clone();
    ciudad.retocar(|_| {});
    assert_eq!(ciudad.partida, antes);
    assert!(hay!(
        decir_por_que(&mut ciudad, true),
        Evento::RuedaAlineada { .. }
    ));
}

#[test]
fn la_pregunta_que_espera_su_porque_no_se_cambia_al_acabar_el_refuerzo() {
    let mut ciudad = con_porques(16);
    ciudad.empezar(HUCHA);
    ciudad.contestar(false);
    ciudad.contestar(true);
    decir_por_que(&mut ciudad, true);
    assert!(hay!(
        ciudad.contestar(false),
        Evento::RefuerzoOfrecido { .. }
    ));
    // Vuelve la primera, de la misma llave, y se acierta. El refuerzo cambia las que faltan, pero no esta.
    assert!(hay!(ciudad.contestar(true), Evento::PreguntaPorque { .. }));
    let contestada = ciudad.reto().id.clone();
    ciudad.hacer(Accion::TerminarRefuerzo {
        concepto: llave("C01.1"),
    });
    assert_eq!(ciudad.reto().id, contestada);
    assert!(hay!(
        decir_por_que(&mut ciudad, true),
        Evento::RuedaAlineada { .. }
    ));
}

#[test]
fn acertar_dudando_no_es_un_acierto_limpio_y_fallar_con_seguridad_se_repasa_primero() {
    let mut ciudad = Ciudad::nueva(15);
    ciudad.empezar(HUCHA);
    let accion = ciudad.responder(true, Some(Seguridad::LoDudo), 60_000);
    let eventos = ciudad.hacer(accion);
    // El botín no cambia: así no hay motivo para mentir.
    assert_eq!(a_la_bolsa(&eventos), 10);
    assert_eq!(ciudad.guardado_de("C01.1")["dias_limpios"], 0);

    let accion = ciudad.responder(false, Some(Seguridad::LoSe), 60_000);
    ciudad.hacer(accion);
    assert_eq!(ciudad.guardado_de("C01.2")["urgente"], true);
    let expediente = ciudad.partida.expediente(&ciudad.catalogo);
    assert_eq!(
        expediente.con_lo_dudo,
        Cuenta {
            cuantas: 1,
            total: 1
        }
    );
    assert_eq!(
        expediente.con_lo_se,
        Cuenta {
            cuantas: 0,
            total: 1
        }
    );
}

// ---------------------------------------------------------------------------------------------
// Reme, las ideas equivocadas y el ojo del Jefe
// ---------------------------------------------------------------------------------------------

#[test]
fn dos_tropiezos_con_la_misma_llave_traen_a_reme() {
    let mut ciudad = Ciudad::nueva(16);
    ciudad.empezar(HUCHA);
    assert!(!hay!(
        ciudad.contestar(false),
        Evento::RefuerzoOfrecido { .. }
    ));
    ciudad.contestar(true);
    // La tercera rueda es de la misma llave que la primera.
    let eventos = ciudad.contestar(false);
    assert!(hay!(
        eventos,
        Evento::RefuerzoOfrecido { concepto, se_abre: true, .. } if concepto.0 == "C01.1"
    ));
    assert_eq!(ciudad.cerradura().refuerzo, Some(llave("C01.1")));
    ciudad.hacer(Accion::TerminarRefuerzo {
        concepto: llave("C01.1"),
    });
    assert_eq!(ciudad.cerradura().refuerzo, None);

    // La siguiente de esa llave no enciende piloto, y la vista lo avisa: toca la 1, que vuelve.
    assert_eq!(ciudad.reto().conceptos[0], llave("C01.1"));
    assert!(ciudad.cerradura().sin_alarma);
    let eventos = ciudad.contestar(false);
    assert!(!ciudad.cerradura().sin_alarma);
    assert!(!hay!(eventos, Evento::PilotoEncendido { .. }));
    assert_eq!(ciudad.cerradura().pilotos, Some(2));
}

#[test]
fn salir_con_un_refuerzo_ofrecido_no_deja_sin_reme_el_resto_de_la_caja() {
    let mut ciudad = Ciudad::nueva(16);
    ciudad.empezar(HUCHA);
    ciudad.contestar(false);
    ciudad.contestar(true);
    assert!(hay!(
        ciudad.contestar(false),
        Evento::RefuerzoOfrecido { .. }
    ));
    // Se sale, o se recarga la página, sin pulsar «Siguiente rueda». Al volver, está visto.
    ciudad.empezar(HUCHA);
    assert_eq!(ciudad.cerradura().refuerzo, None);
    assert!(ciudad.cerradura().sin_alarma);
    // Y si se sigue tropezando con esa llave, Reme vuelve.
    let vuelve = (0..8).any(|_| {
        hay!(
            ciudad.contestar(false),
            Evento::RefuerzoOfrecido { concepto, .. } if concepto.0 == "C01.1"
        )
    });
    assert!(vuelve);
}

#[test]
fn una_idea_equivocada_se_anota_a_la_segunda_y_se_borra_al_acertar_su_contraste() {
    let mut ciudad = Ciudad::nueva(17);
    ciudad.empezar(HUCHA);
    let ideas = |ciudad: &Ciudad| {
        let expediente = ciudad.partida.expediente(&ciudad.catalogo);
        let ideas = expediente.ideas_a_revisar.into_iter();
        ideas.map(|i| i.malentendido).collect::<Vec<_>>()
    };
    assert!(!hay!(ciudad.contestar(false), Evento::IdeaAnotada { .. }));
    assert!(ideas(&ciudad).is_empty());
    ciudad.contestar(true);
    let eventos = ciudad.contestar(false);
    assert!(hay!(
        eventos,
        Evento::IdeaAnotada { texto, .. } if texto == "La idea equivocada de C01.1"
    ));
    assert_eq!(ideas(&ciudad), ["idea-C01.1"]);

    // Acertar la que vuelve no basta: se acaba de ver la explicación. A la primera, en otra caja, sí.
    ciudad.acertar_todo();
    assert_eq!(ideas(&ciudad), ["idea-C01.1"]);
    ciudad.empezar("01/fuerte");
    ciudad.contestar(true);
    assert!(hay!(ciudad.contestar(true), Evento::IdeaCorregida { .. }));
    assert!(ideas(&ciudad).is_empty());
}

#[test]
fn quien_prueba_al_azar_recibe_un_aviso_y_tiene_que_pensar_primero() {
    let mut ciudad = Ciudad::nueva(18);
    ciudad.empezar(HUCHA);
    let mut avisos = 0;
    for _ in 0..8 {
        let accion = ciudad.responder(false, None, 300);
        let eventos = ciudad.hacer(accion);
        avisos += usize::from(hay!(eventos, Evento::TanteoDetectado));
    }
    assert_eq!(avisos, 1);
    // Quedaban 3 ruedas de «Primero, tu corazonada» y se han jugado 2.
    assert!(ciudad.cerradura().turno.corazonada);
    ciudad.contestar(true);
    assert!(!ciudad.cerradura().turno.corazonada);
}

#[test]
fn tres_fallos_seguidos_traen_una_rueda_mas_sencilla() {
    let mut ciudad = Ciudad::nueva(19);
    ciudad.abrir(HUCHA);
    ciudad.empezar("01/fuerte");
    assert!(!hay!(ciudad.contestar(false), Evento::RuedaMasGuiada));
    assert!(!hay!(ciudad.contestar(false), Evento::RuedaMasGuiada));
    assert!(hay!(ciudad.contestar(false), Evento::RuedaMasGuiada));
}

#[test]
fn acertar_corta_la_racha_de_fallos_aunque_haya_que_decir_por_que() {
    let mut ciudad = con_porques(19);
    ciudad.empezar(HUCHA);
    ciudad.contestar(false);
    ciudad.contestar(false);
    assert!(hay!(ciudad.contestar(true), Evento::PreguntaPorque { .. }));
    decir_por_que(&mut ciudad, true);
    assert!(!hay!(ciudad.contestar(false), Evento::RuedaMasGuiada));
}

#[test]
fn las_cerraduras_se_ajustan_a_como_va_quien_juega() {
    let mut ciudad = Ciudad::nueva(20);
    ciudad.abrir(HUCHA);
    ciudad.empezar("01/fuerte");
    let eventos = ciudad.contestar(true);
    let ajuste = Evento::AjusteCerraduras {
        parada: UNO,
        zona: Zona::MasExigentes,
    };
    assert!(eventos.contains(&ajuste));
    assert_eq!(ciudad.parada(UNO).zona, Zona::MasExigentes);
    // Se puede apagar.
    ciudad.ajustar(|a| a.ajuste_automatico = false);
    assert_eq!(ciudad.parada(UNO).zona, Zona::Normales);
}

// ---------------------------------------------------------------------------------------------
// Las llaves y el oficio
// ---------------------------------------------------------------------------------------------

#[test]
fn abrir_la_primera_caja_talla_sus_llaves_y_da_oficio() {
    let mut ciudad = Ciudad::nueva(21);
    ciudad.abrir(HUCHA);
    // 4 ruedas de 10, 2 llaves talladas de 10 y 20 por la caja.
    assert_eq!(ciudad.vista().oficio.puntos, 80);
    assert_eq!(ciudad.cerradura().resumen.unwrap().oficio, 80);
    let llavero = ciudad.partida.llavero(&ciudad.catalogo);
    let primera = &llavero[0];
    assert_eq!((primera.talla, primera.dientes), (Talla::Tallada, 2));
    assert_eq!(llavero[2].talla, Talla::EnBruto);
    // Dos aciertos limpios en una tarde la llevan a la caja 2: vuelve en 3 días.
    assert_eq!(primera.proximo_repaso, Some(ciudad.vista().hoy.dia + 3));
}

#[test]
fn el_oxido_avisa_y_un_acierto_lo_quita() {
    let mut ciudad = Ciudad::nueva(22);
    ciudad.poner_llave("C01.1", 3, -8, false);
    ciudad.hacer(Accion::Entrar);
    let oxido = |ciudad: &Ciudad| ciudad.partida.llavero(&ciudad.catalogo)[0].oxido;
    assert_eq!(oxido(&ciudad), Oxido::Medio);
    ciudad.empezar(HUCHA);
    let eventos = ciudad.contestar(true);
    let desoxidada = Evento::OficioSube {
        puntos: 10,
        motivo: MotivoOficio::LlaveDesoxidada,
    };
    assert!(eventos.contains(&desoxidada));
    assert_eq!(oxido(&ciudad), Oxido::Ninguno);
}

#[test]
fn una_llave_se_pule_con_dos_tipos_de_reto_y_en_dos_dias() {
    let mut ciudad = Ciudad::nueva(23);
    ciudad.terminar(&[1]);
    let mut pulida_a_la = None;
    for vez in 1..=8 {
        ciudad.empezar("01/hucha");
        let eventos = ciudad.contestar(true);
        // Repetir una caja no engaña al calendario, pero una llave vencida cuenta entera.
        if hay!(
            eventos,
            Evento::OficioSube {
                motivo: MotivoOficio::LlavePulida,
                puntos: 40
            }
        ) {
            pulida_a_la = Some(vez);
            break;
        }
        ciudad.acertar_todo();
        ciudad.pasar_dias(40);
    }
    // Las cajas 1, 2, 3 y 4 se suben en cuatro días; la segunda es ya de otro tipo de reto.
    assert_eq!(pulida_a_la, Some(4));
    let pulida = &ciudad.partida.llavero(&ciudad.catalogo)[0];
    assert_eq!(pulida.talla, Talla::Pulida);
    assert_eq!(pulida.pulida_el, Some(ciudad.vista().hoy.dia));
}

#[test]
fn un_repaso_lejano_se_mueve_si_su_dia_esta_lleno() {
    let mut ciudad = Ciudad::nueva(24);
    // Ya hay 4 llaves para dentro de 7 días, y no se quieren más de 4 al día.
    ciudad.ajustar(|a| a.limite_repaso = 4);
    for id in ["C02.1", "C02.2", "C06.1", "C06.2"] {
        ciudad.poner_llave(id, 3, 7, false);
    }
    ciudad.poner_llave("C01.1", 2, 0, false);
    ciudad.empezar(HUCHA);
    ciudad.contestar(true);
    let hoy = u64::from(ciudad.vista().hoy.dia);
    let llave = ciudad.guardado_de("C01.1");
    assert_eq!(
        (&llave["caja"], &llave["proximo_repaso"]),
        (&3.into(), &(hoy + 6).into())
    );
}

#[test]
fn leer_da_un_poco_de_oficio_con_tope_y_sin_repetir() {
    let mut ciudad = Ciudad::nueva(25);
    let leer = |lectura| Accion::RegistrarLectura { lectura };
    let ficha = |n: u32| Lectura::Ficha {
        reto: RetoId(format!("R{n}")),
    };
    assert!(hay!(
        ciudad.hacer(leer(ficha(1))),
        Evento::OficioSube { puntos: 3, .. }
    ));
    assert!(ciudad.hacer(leer(ficha(1))).is_empty());
    for n in 2..40 {
        ciudad.hacer(leer(ficha(n)));
    }
    assert_eq!(ciudad.vista().oficio.puntos, 60);
    ciudad.pasar_dias(1);
    assert!(!ciudad.hacer(leer(ficha(1))).is_empty());
    assert_eq!(
        ciudad.partida.expediente(&ciudad.catalogo).fichas_leidas,
        40
    );
}

#[test]
fn el_rango_sube_con_el_oficio() {
    let mut ciudad = Ciudad::nueva(26);
    ciudad.retocar(|j| j["oficio"]["puntos"] = 145.into());
    ciudad.empezar(HUCHA);
    let eventos = ciudad.contestar(true);
    assert_eq!(eventos.last(), Some(&Evento::RangoNuevo { rango: 2 }));
    let oficio = ciudad.vista().oficio;
    assert_eq!(
        (oficio.rango, oficio.desde, oficio.hasta),
        (2, 150, Some(500))
    );
}

// ---------------------------------------------------------------------------------------------
// La historia
// ---------------------------------------------------------------------------------------------

#[test]
fn el_pestillo_se_dora_cuando_todas_sus_llaves_se_han_pulido() {
    let mut ciudad = Ciudad::nueva(27);
    ciudad.terminar(&[1]);
    ciudad.poner_llave("C01.1", 5, 20, true);
    assert_eq!(ciudad.parada(UNO).pestillo, Pestillo::Retirado);
    ciudad.poner_llave("C01.2", 5, 20, true);
    let eventos = ciudad.hacer(Accion::Dejar);
    assert!(eventos.contains(&Evento::PestilloDorado { parada: UNO }));
    assert_eq!(ciudad.parada(UNO).pestillo, Pestillo::Dorado);
}

#[test]
fn desde_la_parada_6_se_mezclan_ruedas_de_las_anteriores() {
    let mut ciudad = Ciudad::nueva(28);
    ciudad.terminar(&[1, 2]);
    ciudad.poner_llave("C01.1", 2, -1, false);
    ciudad.poner_llave("C02.1", 3, 5, false);
    ciudad.poner_llave("C02.2", 5, 5, true); // esta ya no hace falta mezclarla
    ciudad.empezar("06/hucha");
    let cerradura = ciudad.cerradura();
    let ids: Vec<&str> = cerradura.llaves.iter().map(|l| l.0.as_str()).collect();
    // Las suyas, y dos más en los puestos 3 y 6. Primero, la que ya tocaba.
    assert_eq!(ids, ["C06.1", "C06.2", "C01.1", "C06.1", "C06.2", "C02.1"]);
    assert_eq!(cerradura.viene_de, None);
    ciudad.contestar(true);
    ciudad.contestar(true);
    // «Del Descampado».
    assert_eq!(ciudad.cerradura().viene_de, Some(UNO));
    assert_eq!(a_la_bolsa(&ciudad.contestar(true)), 10);

    // Con el ajuste apagado, solo las suyas.
    let mut ciudad = Ciudad::nueva(28);
    ciudad.terminar(&[1, 2]);
    ciudad.poner_llave("C01.1", 2, -1, false);
    ciudad.ajustar(|a| a.intercalado = false);
    ciudad.empezar("06/hucha");
    assert_eq!(ciudad.cerradura().ruedas.len(), 4);
}

#[test]
fn la_camara_y_el_reto_final_dan_el_ultimo_rango() {
    let mut ciudad = Ciudad::nueva(29);
    // Con los pestillos sin retirar no se entra en el Banco.
    let entrar = Accion::EmpezarCaja {
        parada: Parada::Banco,
        caja: CajaId("banco/hucha".into()),
    };
    let error = ciudad.error(entrar);
    assert!(matches!(error, ErrorNucleo::CajaBloqueada(_)));
    ciudad.terminar(&[1, 2, 6]);
    for caja in ["banco/hucha", "banco/fuerte", "banco/otra"] {
        ciudad.abrir(caja);
    }
    let antes = monedas(&ciudad);
    let eventos = ciudad.abrir("banco/camara");
    assert!(eventos.contains(&Evento::CamaraAbierta));
    // Las 100 de una fase, su prima del 25 % y las 500 de la cámara.
    assert_eq!(monedas(&ciudad) - antes, 100 + 25 + 500);
    let eventos = ciudad.abrir("banco/J");
    assert!(eventos.contains(&Evento::FinalSuperado));
    assert_eq!(eventos.last(), Some(&Evento::RangoNuevo { rango: 12 }));
    // Ya no hay otro rango: lo siguiente es la primera estrella de oficio.
    assert_eq!(ciudad.vista().oficio.hasta, Some(21_000));
}

#[test]
fn la_camara_espera_a_todas_las_fases() {
    let (mut indice, archivos) = ciudad_por_partes(|_| {});
    let fases = ["banco/fuerte", "banco/otra", "banco/camara"];
    for caja in &mut indice.cajas {
        if fases.contains(&caja.id.0.as_str()) {
            caja.clase = ClaseCaja::Sala;
        }
    }
    let mut ciudad = Ciudad::por_partes(30, (indice, archivos));
    ciudad.terminar(&[1, 2, 6]);
    ciudad.abrir("banco/hucha");
    for fase in &fases[..2] {
        let eventos = ciudad.abrir(fase);
        assert!(!eventos.contains(&Evento::CamaraAbierta), "{fase}");
    }
    let eventos = ciudad.abrir(fases[2]);
    assert!(eventos.contains(&Evento::CamaraAbierta));
    // Repetir una no la vuelve a abrir.
    let eventos = ciudad.abrir(fases[0]);
    assert!(!eventos.contains(&Evento::CamaraAbierta));
}
