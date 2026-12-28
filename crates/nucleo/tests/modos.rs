//! Lo que hay fuera de la historia: el repaso, el golpe del día, la práctica y las pruebas de acceso
//! (canon d.10), las insignias, el mercado, el taller y la partida guardada.

mod comun;

use comun::ciudad::*;
use comun::*;
use nucleo::contenido::*;
use nucleo::*;

const REPASO: Asunto = Asunto::Repaso {
    filtro: FiltroRepaso::Todo,
};

fn empezar_ronda(asunto: Asunto) -> Accion {
    Accion::EmpezarRonda { asunto }
}

fn no_se_puede(ciudad: &mut Ciudad, asunto: Asunto) -> bool {
    let error = ciudad.error(empezar_ronda(asunto));
    matches!(error, ErrorNucleo::NoPermitido(_))
}

/// La parada 1 terminada y varias llaves que piden repaso.
fn con_llaves(semilla: u64) -> Ciudad {
    let mut ciudad = Ciudad::nueva(semilla);
    ciudad.terminar(&[1, 2]);
    ciudad.poner_llave("C01.1", 3, -1, false);
    ciudad.poner_llave("C01.2", 1, -2, false);
    ciudad.poner_llave("C02.1", 2, -4, false);
    ciudad.poner_llave("C02.2", 4, 9, true);
    ciudad.hacer(Accion::Entrar);
    ciudad
}

// ---------------------------------------------------------------------------------------------
// El repaso
// ---------------------------------------------------------------------------------------------

#[test]
fn el_trabajito_de_la_noche_repasa_lo_que_toca_y_paga_una_vez_al_dia() {
    let mut ciudad = con_llaves(1);
    ciudad.ajustar(|a| a.repaso_nuevas = false);
    let hoy = ciudad.vista().hoy;
    assert_eq!((hoy.llaves_por_repasar, hoy.llaves_del_repaso), (3, 3));
    assert_eq!(hoy.minutos_del_repaso, 4);

    ciudad.ronda(REPASO);
    let cerradura = ciudad.cerradura();
    assert_eq!((cerradura.pilotos, cerradura.silenciador), (None, None));
    // Primero la de la caja más baja; las de una misma parada, separadas.
    assert_eq!(cerradura.llaves, ["C01.2", "C02.1", "C01.1"].map(llave));
    let eventos = ciudad.contestar(true);
    assert!(hay!(
        eventos,
        Evento::BotinCobrado {
            monedas: 8,
            prima: 0
        }
    ));
    // Fallar no enciende nada: la rueda vuelve y ya está.
    assert!(!hay!(
        ciudad.contestar(false),
        Evento::PilotoEncendido { .. }
    ));
    let eventos = ciudad.acertar_todo();
    let terminada = Evento::RondaTerminada {
        aciertos: 2,
        total: 3,
    };
    assert!(eventos.contains(&terminada));
    let premio = Evento::OficioSube {
        puntos: 30,
        motivo: MotivoOficio::TrabajitoDeLaNoche,
    };
    assert!(eventos.contains(&premio));
    // 8, 8 y 3 (el 40 %), y 20 al terminar.
    assert_eq!(ciudad.vista().monedas, 60 + 8 + 8 + 3 + 20);
    // La fallada se queda para hoy mismo; las otras dos, no.
    assert_eq!(ciudad.vista().hoy.llaves_por_repasar, 0);
    assert!(no_se_puede(&mut ciudad, REPASO));
}

#[test]
fn el_repaso_se_filtra_y_nunca_pasa_del_limite() {
    let mut ciudad = con_llaves(2);
    ciudad.ronda(Asunto::Repaso {
        filtro: FiltroRepaso::Parada { parada: DOS },
    });
    assert_eq!(ciudad.cerradura().llaves, [llave("C02.1")]);
    ciudad.ronda(Asunto::Repaso {
        filtro: FiltroRepaso::Llave {
            concepto: llave("C01.1"),
        },
    });
    assert_eq!(ciudad.cerradura().llaves, [llave("C01.1")]);
    // Con sitio de sobra se añaden dos de la parada en curso, si ya se han visto.
    ciudad.poner_llave("C06.1", 1, 3, false);
    ciudad.ronda(REPASO);
    assert_eq!(ciudad.cerradura().llaves.len(), 4);
    assert!(ciudad.cerradura().llaves.contains(&llave("C06.1")));
}

#[test]
fn repasar_puede_pedir_varios_distritos() {
    let (indice, archivos) = ciudad_por_partes(|_| {});
    let mut sin_cargar = Catalogo::nuevo(indice).unwrap();
    let mut partida = con_llaves(3).partida;
    let ahora = 100 * 24 * 60 + 600;
    let mut pedidos = Vec::new();
    while let Some(archivo) = partida.falta_para(&sin_cargar, empezar_ronda(REPASO), ahora) {
        let suyo = archivos.iter().find(|a| a.distrito == archivo).unwrap();
        sin_cargar.cargar(suyo.clone()).unwrap();
        pedidos.push(archivo);
    }
    pedidos.sort();
    assert_eq!(pedidos, ["01-descampado", "02-metro"]);
    partida
        .despachar(&sin_cargar, empezar_ronda(REPASO), ahora)
        .unwrap();
    // Al recargar la página, la ronda sigue a medias y los distritos hay que volver a pedirlos.
    let (indice, _) = ciudad_por_partes(|_| {});
    let otra_vez = Catalogo::nuevo(indice).unwrap();
    let falta = partida.falta_para(&otra_vez, empezar_ronda(REPASO), ahora);
    assert!(pedidos.contains(&falta.unwrap()));
}

/// Solo con el Archivo cargado, y con dos llaves de otras paradas por repasar.
fn en_el_archivo() -> (Catalogo, Vec<ArchivoDistrito<()>>, Partida, Accion) {
    let (indice, archivos) = ciudad_por_partes(|_| {});
    let mut catalogo = Catalogo::nuevo(indice).unwrap();
    catalogo.cargar(archivos[2].clone()).unwrap();
    let mut ciudad = Ciudad::nueva(5);
    ciudad.terminar(&[1, 2]);
    ciudad.poner_llave("C01.1", 2, -1, false);
    ciudad.poner_llave("C02.1", 3, -1, false);
    let empezar = Accion::EmpezarCaja {
        parada: SEIS,
        caja: CajaId("06/hucha".into()),
    };
    (catalogo, archivos, ciudad.partida, empezar)
}

/// De qué paradas vienen las ruedas que hay delante, además de la suya.
fn ruedas_de_fuera(partida: &Partida, catalogo: &Catalogo) -> Vec<ConceptoId> {
    let en_juego = partida.vista(catalogo).en_juego.unwrap();
    let VistaCerradura::Ruedas { mut llaves, .. } = en_juego.cerradura else {
        panic!("es la taquilla");
    };
    llaves.retain(|id| !id.0.starts_with("C06"));
    llaves.sort();
    llaves
}

#[test]
fn una_caja_pide_los_distritos_de_las_ruedas_que_mezcla() {
    let (mut catalogo, archivos, mut partida, empezar) = en_el_archivo();
    let ahora = 100 * 24 * 60 + 600;
    let mut pedidos = Vec::new();
    while let Some(archivo) = partida.falta_para(&catalogo, empezar.clone(), ahora) {
        let suyo = archivos.iter().find(|a| a.distrito == archivo).unwrap();
        catalogo.cargar(suyo.clone()).unwrap();
        pedidos.push(archivo);
    }
    pedidos.sort();
    assert_eq!(pedidos, ["01-descampado", "02-metro"]);
    partida
        .despachar(&catalogo, empezar.clone(), ahora)
        .unwrap();
    assert_eq!(
        ruedas_de_fuera(&partida, &catalogo),
        ["C01.1", "C02.1"].map(llave)
    );

    // Al volver otro día a la caja a medias, sus ruedas de fuera sí hacen falta.
    let (sin_cargar, ..) = en_el_archivo();
    let falta = partida.falta_para(&sin_cargar, empezar.clone(), ahora);
    assert!(pedidos.contains(&falta.unwrap()));
    let error = partida.despachar(&sin_cargar, empezar, ahora);
    assert!(matches!(error, Err(ErrorNucleo::SinCargar { .. })));
}

#[test]
fn sin_conexion_la_caja_se_empieza_con_las_ruedas_que_haya() {
    let (mut catalogo, archivos, partida, empezar) = en_el_archivo();
    let ahora = 100 * 24 * 60 + 600;
    let mut sola = partida.clone();
    sola.despachar(&catalogo, empezar.clone(), ahora).unwrap();
    assert!(ruedas_de_fuera(&sola, &catalogo).is_empty());
    // Con uno solo de los dos distritos, entra la suya.
    catalogo.cargar(archivos[1].clone()).unwrap();
    let mut con_una = partida;
    con_una.despachar(&catalogo, empezar, ahora).unwrap();
    assert_eq!(ruedas_de_fuera(&con_una, &catalogo), [llave("C02.1")]);
}

#[test]
fn tras_mas_de_una_semana_sin_jugar_hay_una_puesta_al_dia() {
    let mut ciudad = con_llaves(4);
    ciudad.hacer(Accion::Dejar);
    assert!(no_se_puede(&mut ciudad, Asunto::PuestaAlDia));
    ciudad.pasar_dias(9);
    // Abrir el juego y cerrarlo no cuenta como jugar.
    ciudad.hacer(Accion::Entrar);
    ciudad.pasar_dias(1);
    ciudad.hacer(Accion::Entrar);
    assert_eq!(ciudad.vista().hoy.ausencia, Some(10));
    ciudad.ronda(Asunto::PuestaAlDia);
    // La más oxidada va primero.
    assert_eq!(ciudad.cerradura().llaves[0], llave("C02.1"));
    ciudad.acertar_todo();
    assert_eq!(ciudad.vista().hoy.ausencia, None);
    // Y nada se ha perdido por no venir: solo tenían óxido.
    assert!(no_se_puede(&mut ciudad, Asunto::PuestaAlDia));
}

// ---------------------------------------------------------------------------------------------
// El golpe del día
// ---------------------------------------------------------------------------------------------

#[test]
fn el_golpe_del_dia_se_abre_con_la_parada_1_y_es_uno_al_dia() {
    let mut ciudad = Ciudad::nueva(5);
    assert_eq!(ciudad.vista().hoy.golpe_del_dia, EstadoGolpe::Cerrado);
    assert!(no_se_puede(&mut ciudad, Asunto::GolpeDelDia));

    let mut ciudad = con_llaves(5);
    ciudad.poner_llave("C06.1", 1, 1, false);
    ciudad.poner_llave("C06.2", 1, 1, false);
    assert_eq!(ciudad.vista().hoy.golpe_del_dia, EstadoGolpe::Disponible);
    ciudad.ronda(Asunto::GolpeDelDia);
    assert_eq!(ciudad.cerradura().ruedas.len(), 5);
    // Tiene pilotos, pero ninguna bolsa que se caiga.
    for n in 1..=3 {
        let eventos = ciudad.contestar(false);
        assert!(eventos.contains(&Evento::PilotoEncendido { pilotos: n }));
        assert!(!hay!(eventos, Evento::AlarmaGeneral { .. }));
    }
    let eventos = ciudad.acertar_todo();
    assert!(hay!(eventos, Evento::SelloPegado { .. }));
    assert!(hay!(eventos, Evento::BotinCobrado { monedas: 30, .. }));
    assert_eq!(ciudad.vista().hoy.golpe_del_dia, EstadoGolpe::Hecho);
    assert!(no_se_puede(&mut ciudad, Asunto::GolpeDelDia));
    ciudad.pasar_dias(1);
    ciudad.hacer(Accion::Entrar);
    assert_eq!(ciudad.vista().hoy.golpe_del_dia, EstadoGolpe::Disponible);
}

/// El mismo día y la misma partida dan el mismo golpe, se haya jugado antes a lo que se haya jugado.
#[test]
fn el_golpe_del_dia_sale_de_la_fecha() {
    let golpe = |antes: bool, dias: u32| {
        let mut ciudad = con_llaves(6);
        ciudad.pasar_dias(dias);
        if antes {
            // Gasta azar sin tocar ninguna llave.
            ciudad.empezar("06/hucha");
        }
        ciudad.ronda(Asunto::GolpeDelDia);
        guardada(&ciudad.partida)["rondas"]["golpe_del_dia"]["ruedas"].clone()
    };
    assert_eq!(golpe(false, 0), golpe(true, 0));
    assert_ne!(golpe(false, 0), golpe(false, 1));
}

#[test]
fn la_rareza_del_escribano_remata_el_golpe() {
    let (mut indice, archivos) = ciudad_por_partes(|_| {});
    let rareza = indice.cajas[1].ranuras[3].variantes[2].clone();
    indice.rarezas = vec![rareza.clone()];
    let mut catalogo = Catalogo::nuevo(indice).unwrap();
    for archivo in archivos {
        catalogo.cargar(archivo).unwrap();
    }
    let mut ciudad = con_llaves(7);
    ciudad.catalogo = catalogo;
    ciudad.ronda(Asunto::GolpeDelDia);
    let json = guardada(&ciudad.partida);
    let ruedas = json["rondas"]["golpe_del_dia"]["ruedas"]["ruedas"]
        .as_array()
        .unwrap();
    assert_eq!(ruedas.last().unwrap()["variante"], rareza.0);
}

// ---------------------------------------------------------------------------------------------
// Practicar, y contra el reloj
// ---------------------------------------------------------------------------------------------

#[test]
fn la_mesa_de_trabajo_no_tiene_fin_ni_botin_ni_engana_al_calendario() {
    let mut ciudad = con_llaves(8);
    let practica = |id| Asunto::Practica {
        concepto: llave(id),
    };
    assert!(no_se_puede(&mut ciudad, practica("C06.1")));
    ciudad.ronda(practica("C02.2"));
    let antes = ciudad.guardado_de("C02.2");
    let monedas = ciudad.vista().monedas;
    let mut preguntas = Vec::new();
    for _ in 0..6 {
        preguntas.push(ciudad.reto().id.clone());
        assert!(!hay!(ciudad.contestar(true), Evento::BotinCobrado { .. }));
    }
    // Seis seguidas y ninguna repetida.
    preguntas.sort();
    preguntas.dedup();
    assert_eq!(preguntas.len(), 6);
    let ahora = ciudad.guardado_de("C02.2");
    assert_eq!(ahora["caja"], antes["caja"]);
    assert_eq!(ahora["proximo_repaso"], antes["proximo_repaso"]);
    // Las pistas son gratis.
    assert_eq!(
        ciudad.cerradura().tuerto.unwrap().siguiente.unwrap().coste,
        0
    );
    ciudad.contestar(false);
    let eventos = ciudad.hacer(Accion::Dejar);
    assert_eq!(
        eventos,
        [Evento::RondaTerminada {
            aciertos: 6,
            total: 6
        }]
    );
    // Al dejarla queda su resumen, con la llave que se ha trabajado. Dejarla otra vez ya no hace nada.
    assert!(ciudad.vista().en_juego.unwrap().abierta);
    let llaves = ciudad.cerradura().resumen.unwrap().llaves;
    assert_eq!((llaves.len(), &llaves[0].concepto), (1, &llave("C02.2")));
    assert_eq!(ciudad.hacer(Accion::Dejar), []);
    assert_eq!(ciudad.vista().en_juego, None);
    assert_eq!(ciudad.vista().monedas, monedas);
}

const TODA_LA_DOS: Asunto = Asunto::PracticaDeParada { parada: DOS };

/// La llave de la rueda que toca.
fn llave_puesta(ciudad: &Ciudad) -> ConceptoId {
    ciudad.reto().conceptos[0].clone()
}

#[test]
fn una_parada_entera_mezcla_sus_llaves_talladas_en_la_mesa() {
    let mut ciudad = con_llaves(8);
    let sin_tallar = Asunto::PracticaDeParada { parada: SEIS };
    assert!(no_se_puede(&mut ciudad, sin_tallar));
    ciudad.ronda(TODA_LA_DOS);
    let monedas = ciudad.vista().monedas;
    let antes = ["C02.1", "C02.2"].map(|id| ciudad.guardado_de(id)["caja"].clone());
    let mut jugadas = Vec::new();
    for vez in 0..9 {
        // La que se falla vuelve en la misma vuelta.
        let bien = vez != 2;
        jugadas.push(llave_puesta(&ciudad));
        assert_eq!(ciudad.cerradura().pilotos, None);
        assert!(!hay!(ciudad.contestar(bien), Evento::BotinCobrado { .. }));
    }
    assert!(
        jugadas.windows(2).all(|dos| dos[0] != dos[1]),
        "{jugadas:?}"
    );
    assert!(jugadas.iter().all(|l| l.0.starts_with("C02.")));

    // Ocho alineadas: la que se falló no lo fue a la primera.
    let eventos = ciudad.hacer(Accion::Dejar);
    let fin = Evento::RondaTerminada {
        aciertos: 7,
        total: 8,
    };
    assert_eq!(eventos, [fin]);
    assert_eq!(ciudad.vista().monedas, monedas);
    let llaves = ciudad.cerradura().resumen.unwrap().llaves;
    let trabajadas: Vec<&str> = llaves.iter().map(|l| l.concepto.0.as_str()).collect();
    assert_eq!(trabajadas, ["C02.1", "C02.2"]);
    // Solo se mueve la que tocaba repasar. La otra no ha subido por practicarla.
    let ahora = ["C02.1", "C02.2"].map(|id| ciudad.guardado_de(id)["caja"].clone());
    assert_ne!(ahora[0], antes[0]);
    assert!(ahora[1].as_u64() <= antes[1].as_u64());
}

#[test]
fn si_las_llaves_no_caben_en_una_vuelta_las_que_faltan_abren_la_siguiente() {
    // Una parada con una llave distinta en cada una de las once ruedas que se practican.
    let (mut indice, mut archivos) = ciudad_por_partes(|_| {});
    let suyas = indice
        .cajas
        .iter_mut()
        .filter(|c| c.parada == DOS && c.clase != ClaseCaja::Distrito);
    let ranuras: Vec<&mut Ranura> = suyas.flat_map(|c| &mut c.ranuras).collect();
    let mut llaves = Vec::new();
    for (n, ranura) in ranuras.into_iter().enumerate() {
        let id = format!("C02.{}", n + 1);
        ranura.concepto = llave(&id);
        for reto in &mut archivos[1].retos {
            if ranura.variantes.contains(&reto.id) {
                reto.conceptos = vec![llave(&id)];
            }
        }
        llaves.push(id);
    }
    assert_eq!(llaves.len(), 11);
    for id in &llaves[2..] {
        let otra = indice.conceptos.iter().find(|c| c.id == llave("C02.1"));
        let otra = Concepto {
            id: llave(id),
            ..otra.unwrap().clone()
        };
        indice.conceptos.push(otra);
    }
    let mut ciudad = Ciudad::por_partes(8, (indice, archivos));
    for id in &llaves {
        ciudad.poner_llave(id, 2, 5, false);
    }

    ciudad.ronda(TODA_LA_DOS);
    assert_eq!(ciudad.cerradura().llaves.len(), 10);
    let mut jugadas = Vec::new();
    for _ in 0..11 {
        jugadas.push(llave_puesta(&ciudad));
        ciudad.contestar(true);
    }
    jugadas.sort();
    jugadas.dedup();
    assert_eq!(jugadas.len(), 11);
}

#[test]
fn la_ronda_del_sereno_esta_apagada_y_pide_diez_llaves_pulidas() {
    let mut ciudad = con_llaves(9);
    assert_eq!(ciudad.vista().hoy.contrarreloj, None);
    assert!(no_se_puede(&mut ciudad, Asunto::Contrarreloj));
    ciudad.ajustar(|a| {
        a.contrarreloj = true;
        a.contrarreloj_tiempo = TiempoContrarreloj::Justo;
    });
    let faltan = |ciudad: &Ciudad| ciudad.vista().hoy.contrarreloj.unwrap().llaves_que_faltan;
    assert_eq!(faltan(&ciudad), 9);
    assert!(no_se_puede(&mut ciudad, Asunto::Contrarreloj));

    for id in ["C01.1", "C01.2", "C02.1", "C02.2", "C06.1", "C06.2"] {
        ciudad.poner_llave(id, 4, 5, true);
    }
    // En esta ciudad no hay diez llaves: las que faltan son de otra parte.
    for n in 0..4 {
        ciudad.poner_llave(&format!("C20.{n}"), 4, 5, true);
    }
    assert_eq!(faltan(&ciudad), 0);
    ciudad.ronda(Asunto::Contrarreloj);
    let cerradura = ciudad.cerradura();
    assert_eq!(cerradura.ruedas.len(), 10);
    assert!(cerradura.tuerto.is_none() && !cerradura.turno.seguridad);
    // 30 segundos las de opción múltiple y 45 las de predecir la salida.
    assert!([30_000, 45_000].contains(&cerradura.tiempo_ms.unwrap()));

    // Una bien, una tarde y una mal: cada rueda sale una sola vez.
    let accion = ciudad.responder(true, None, 10_000);
    ciudad.hacer(accion);
    let accion = ciudad.responder(true, None, 50_000);
    assert!(!hay!(ciudad.hacer(accion), Evento::RuedaAlineada { .. }));
    let accion = ciudad.responder(false, None, 10_000);
    ciudad.hacer(accion);
    assert_eq!(ciudad.cerradura().ruedas[2], VistaRueda::Fallada);
    loop {
        let accion = ciudad.responder(true, None, 10_000);
        let eventos = ciudad.hacer(accion);
        if hay!(
            eventos,
            Evento::RondaTerminada {
                aciertos: 8,
                total: 10
            }
        ) {
            break;
        }
    }
    let marcas = ciudad.vista().hoy.contrarreloj.unwrap().marcas;
    assert_eq!((marcas.len(), marcas[0].aciertos), (1, 8));
    // Ni dinero, ni oficio, ni cambios en las cajas.
    assert_eq!(ciudad.vista().monedas, 60);
    assert_eq!(ciudad.guardado_de("C01.1")["caja"], 4);
}

#[test]
fn acertar_con_el_farol_apagado_no_adelanta_el_repaso_de_la_llave() {
    let mut ciudad = con_llaves(9);
    ciudad.ajustar(|a| a.contrarreloj = true);
    for id in ["C01.1", "C01.2", "C02.1", "C02.2", "C06.1", "C06.2"] {
        ciudad.poner_llave(id, 4, 5, true);
    }
    for n in 0..4 {
        ciudad.poner_llave(&format!("C20.{n}"), 4, 5, true);
    }
    ciudad.ronda(Asunto::Contrarreloj);
    let llaves = |ciudad: &Ciudad| guardada(&ciudad.partida)["conceptos"].clone();
    let antes = llaves(&ciudad);
    let tarde = ciudad.cerradura().tiempo_ms.unwrap() + 1;
    let accion = ciudad.responder(true, None, tarde);
    assert!(!hay!(ciudad.hacer(accion), Evento::RuedaAlineada { .. }));
    assert_eq!(ciudad.cerradura().ruedas[0], VistaRueda::Fallada);
    assert_eq!(llaves(&ciudad), antes, "la rueda no cuenta, y nada más");
    // Fallar, sí: lo deja para mañana.
    let fallada = ciudad.reto().conceptos[0].0.clone();
    ciudad.contestar(false);
    let proximo = |llaves: &serde_json::Value| llaves[&fallada]["proximo_repaso"].as_u64();
    assert!(proximo(&llaves(&ciudad)) < proximo(&antes));
}

// ---------------------------------------------------------------------------------------------
// Pruebas de acceso, exámenes y la revisión del Jefe
// ---------------------------------------------------------------------------------------------

/// Juega una ronda entera fallando `fallos` ruedas.
fn examinarse(ciudad: &mut Ciudad, asunto: Asunto, fallos: usize) -> Vec<Evento> {
    ciudad.ronda(asunto);
    let ruedas = ciudad.cerradura().ruedas.len();
    let mut todos = Vec::new();
    for n in 0..ruedas {
        todos.extend(ciudad.contestar(n >= fallos));
    }
    assert!(ciudad.vista().en_juego.unwrap().abierta);
    todos
}

#[test]
fn la_prueba_de_acceso_convalida_la_parada_y_se_intenta_una_vez_al_dia() {
    let prueba = || Asunto::PruebaDeAcceso { parada: UNO };
    let mut ciudad = Ciudad::nueva(10);
    assert!(ciudad.parada(UNO).prueba_de_acceso);
    assert!(!ciudad.parada(DOS).prueba_de_acceso);
    let eventos = examinarse(&mut ciudad, prueba(), 2);
    assert!(!hay!(eventos, Evento::AccesoAprobado { .. }));
    // No cuesta nada: ni las llaves se enteran.
    assert_eq!(ciudad.guardado_de("C01.1"), serde_json::Value::Null);
    assert!(no_se_puede(&mut ciudad, prueba()));

    ciudad.pasar_dias(1);
    let eventos = examinarse(&mut ciudad, prueba(), 1);
    assert!(eventos.contains(&Evento::AccesoAprobado { parada: UNO }));
    assert!(eventos.contains(&Evento::ParadaAbierta { parada: DOS }));
    assert_eq!(ciudad.parada(UNO).estado, EstadoParada::Convalidada);
    assert_eq!(ciudad.guardado_de("C01.1")["caja"], 2);
    // Se puede ir directo a la caja del distrito, que es la que retira el pestillo.
    assert!(ciudad.abrir("01/J").contains(&Evento::PestilloRetirado {
        parada: UNO,
        dorado: false
    }));
}

#[test]
fn un_acceso_a_medias_se_sigue_y_terminado_no_se_repite_hasta_manana() {
    let prueba = || Asunto::PruebaDeAcceso { parada: UNO };
    let mut ciudad = Ciudad::nueva(10);
    ciudad.ronda(prueba());
    ciudad.contestar(true);
    ciudad.hacer(Accion::Dejar);
    assert!(ciudad.parada(UNO).prueba_de_acceso);
    ciudad.ronda(prueba());
    assert_eq!(ciudad.cerradura().ruedas[0], VistaRueda::Alineada);

    let examen = || Asunto::ExamenDeAcceso { parada: UNO };
    let mut ciudad = Ciudad::nueva(11);
    ciudad.abrir("01/hucha");
    ciudad.abrir("01/fuerte");
    ciudad.ronda(examen());
    ciudad.contestar(false);
    ciudad.hacer(Accion::Dejar);
    assert!(ciudad.parada(UNO).examen_de_acceso);
    // Es el mismo, con su fallo: con otro más, suspende.
    ciudad.ronda(examen());
    ciudad.contestar(false);
    let eventos = ciudad.acertar_todo();
    assert!(!hay!(eventos, Evento::AccesoAprobado { .. }));
    assert!(!ciudad.parada(UNO).examen_de_acceso);
    assert!(no_se_puede(&mut ciudad, examen()));
    ciudad.pasar_dias(1);
    ciudad.hacer(Accion::Entrar);
    assert!(ciudad.parada(UNO).examen_de_acceso);
    ciudad.ronda(examen());
}

#[test]
fn quien_va_sobrado_puede_ir_directo_a_la_caja_del_distrito() {
    let examen = || Asunto::ExamenDeAcceso { parada: UNO };
    let mut ciudad = Ciudad::nueva(11);
    ciudad.abrir("01/hucha");
    assert!(no_se_puede(&mut ciudad, examen()));
    ciudad.abrir("01/fuerte");
    assert!(ciudad.parada(UNO).examen_de_acceso);
    let eventos = examinarse(&mut ciudad, examen(), 1);
    assert!(eventos.contains(&Evento::AccesoAprobado { parada: UNO }));
    ciudad.empezar("01/J");
    // La que se ha saltado sigue ahí para quien la quiera.
    ciudad.empezar("01/otra");

    // Con algún fallo de más, no se ofrece.
    let mut ciudad = Ciudad::nueva(11);
    ciudad.empezar("01/hucha");
    ciudad.contestar(false);
    ciudad.acertar_todo();
    ciudad.abrir("01/fuerte");
    assert!(!ciudad.parada(UNO).examen_de_acceso);
}

#[test]
fn el_examen_pregunta_antes_las_llaves_que_tienen_ruedas_dificiles() {
    // Una tercera llave, que solo sale en la primera rueda de la hucha, de las fáciles.
    let (mut indice, archivos) = ciudad_por_partes(|r| {
        if r.nivel == Nivel::N1 && r.id.0.starts_with("01/hucha") {
            r.conceptos = vec![llave("C01.3")];
        }
    });
    let suya = Concepto {
        id: llave("C01.3"),
        ..indice.conceptos[0].clone()
    };
    indice.conceptos.insert(0, suya);
    let hucha = indice.cajas.iter_mut().find(|c| c.id.0 == "01/hucha");
    hucha.unwrap().ranuras[0].concepto = llave("C01.3");

    for semilla in 0..20 {
        let partes = (indice.clone(), archivos.clone());
        let mut ciudad = Ciudad::por_partes(semilla, partes);
        ciudad.abrir("01/hucha");
        ciudad.abrir("01/fuerte");
        ciudad.ronda(Asunto::ExamenDeAcceso { parada: UNO });
        let llaves = ciudad.cerradura().llaves;
        assert_eq!(llaves.len(), 5);
        let facil = llaves.iter().position(|id| *id == llave("C01.3"));
        assert_eq!(facil, Some(2), "{llaves:?}");
    }
}

#[test]
fn el_jefe_propone_repasar_las_llaves_flojas_antes_de_la_caja_del_distrito() {
    let mut ciudad = Ciudad::nueva(12);
    for caja in ["01/hucha", "01/fuerte", "01/otra"] {
        ciudad.abrir(caja);
    }
    assert!(!ciudad.parada(UNO).revision_del_jefe);
    ciudad.poner_llave("C01.2", 1, 1, false);
    assert!(ciudad.parada(UNO).revision_del_jefe);
    ciudad.ronda(Asunto::Revision { parada: UNO });
    let cerradura = ciudad.cerradura();
    assert_eq!(cerradura.llaves, [llave("C01.2"), llave("C01.2")]);
    assert_eq!(cerradura.pilotos, None);
    let monedas = ciudad.vista().monedas;
    ciudad.acertar_todo();
    assert_eq!(ciudad.vista().monedas, monedas);
    // Es una propuesta: la caja del distrito nunca ha estado cerrada.
    ciudad.empezar("01/J");
}

// ---------------------------------------------------------------------------------------------
// Insignias y mercado
// ---------------------------------------------------------------------------------------------

const COLECCION: &str = r#"{
    "version": 1,
    "logros": [
        {"id": "primer_clac", "nombre": "Primer clac", "descripcion": "Alinea una rueda",
         "ambiente": "Clac.", "categoria": "distritos", "metal": "hierro", "titulo": "Quien empieza",
         "recompensas": ["trofeo_clac"], "condiciones": [{"de": "ruedas_alineadas", "al_menos": 1}]},
        {"id": "diez_ruedas", "nombre": "Diez", "descripcion": "Alinea diez", "categoria": "habitos",
         "metal": "laton", "condiciones": [{"de": "ruedas_alineadas", "al_menos": 10}]},
        {"id": "secreta", "nombre": "Shh", "descripcion": "Toca a Ferro 3 veces",
         "categoria": "secretos", "metal": "hierro", "oculto": true,
         "condiciones": [{"de": "toques_ferro_seguidos", "al_menos": 3}]},
        {"id": "del_reloj", "nombre": "Reloj", "descripcion": "Haz una ronda", "del_contrarreloj": true,
         "categoria": "habitos", "metal": "hierro",
         "condiciones": [{"de": "rondas_del_sereno", "al_menos": 1}]},
        {"id": "todas", "nombre": "Todas", "descripcion": "Consigue las demás",
         "categoria": "coleccionismo", "metal": "pan_de_oro",
         "condiciones": [{"de": "logros_que_faltan", "como_mucho": 0}]}
    ],
    "cosmeticos": [
        {"id": "verde", "nombre": "Verde botella", "categoria": "esmalte_dial", "de_serie": true},
        {"id": "granate", "nombre": "Granate", "categoria": "esmalte_dial", "precio": 50},
        {"id": "cobalto", "nombre": "Cobalto", "categoria": "esmalte_dial", "precio": 10, "desde": 2},
        {"id": "gorro", "nombre": "Gorro", "categoria": "ferro", "rango": 4},
        {"id": "gafas", "nombre": "Gafas", "categoria": "ferro", "precio": 5},
        {"id": "farolas", "nombre": "Farolas", "categoria": "obra", "precio": 8},
        {"id": "panuelo_laton", "nombre": "Latón", "categoria": "panuelo", "de_serie": true},
        {"id": "panuelo_granate", "nombre": "Granate", "categoria": "panuelo", "de_serie": true},
        {"id": "panuelo_lunares", "nombre": "Lunares", "categoria": "panuelo", "precio": 5},
        {"id": "trofeo_clac", "nombre": "La primera", "categoria": "trofeo"}
    ]
}"#;

fn conseguidas(eventos: &[Evento]) -> Vec<&str> {
    let ids = eventos.iter().filter_map(|e| match e {
        Evento::InsigniaConseguida { logro } => Some(logro.0.as_str()),
        _ => None,
    });
    ids.collect()
}

#[test]
fn las_insignias_llegan_solas_tambien_las_que_se_ganaron_antes_de_cargarlas() {
    let mut ciudad = Ciudad::nueva(13);
    ciudad.empezar("01/hucha");
    assert!(conseguidas(&ciudad.contestar(true)).is_empty());
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    assert_eq!(conseguidas(&ciudad.contestar(true)), ["primer_clac"]);
    assert_eq!(
        ciudad.vista().insignias_nuevas,
        [LogroId("primer_clac".into())]
    );
    ciudad.hacer(Accion::VerInsignias);
    assert!(ciudad.vista().insignias_nuevas.is_empty());

    let insignias = ciudad.partida.insignias(&ciudad.catalogo);
    // La del contrarreloj no está: está apagado.
    let ids: Vec<&str> = insignias.iter().map(|i| i.id.0.as_str()).collect();
    assert_eq!(ids, ["primer_clac", "diez_ruedas", "secreta", "todas"]);
    let texto = insignias[0].texto.as_ref().unwrap();
    assert_eq!(texto.ambiente.as_deref(), Some("Clac."));
    assert_eq!((insignias[0].lugar, insignias[1].lugar), (Some(UNO), None));
    let progreso = Cuenta {
        cuantas: 2,
        total: 10,
    };
    assert_eq!(insignias[1].progreso, Some(progreso));
    assert_eq!(insignias[2].texto, None);

    // Los toques a Ferro cuentan si son seguidos.
    let tocar = || Accion::RegistrarExploracion {
        exploracion: Exploracion::ToqueFerro,
    };
    ciudad.hacer(tocar());
    ciudad.hacer(tocar());
    ciudad.contestar(true);
    assert!(conseguidas(&ciudad.hacer(tocar())).is_empty());
    ciudad.hacer(tocar());
    assert_eq!(conseguidas(&ciudad.hacer(tocar())), ["secreta"]);

    // La última depende de las demás y llega con ellas.
    ciudad.acertar_todo();
    ciudad.empezar("01/fuerte");
    let mut ultimas = Vec::new();
    while !ciudad.vista().en_juego.unwrap().abierta {
        let eventos = ciudad.contestar(true);
        ultimas.extend(conseguidas(&eventos).into_iter().map(str::to_string));
    }
    assert!(ultimas.is_empty(), "van 8 ruedas");
    ciudad.empezar("01/otra");
    ciudad.contestar(true);
    assert_eq!(
        conseguidas(&ciudad.contestar(true)),
        ["diez_ruedas", "todas"]
    );
}

/// Se clava con su lugar: el de la caja que hay delante o el de la que se acaba de escribir. En un repaso no hay ninguno,
/// y las partidas de antes no lo tienen apuntado.
#[test]
fn cada_insignia_recuerda_donde_se_consiguio() {
    let lugar = |ciudad: &Ciudad| ciudad.partida.insignias(&ciudad.catalogo)[0].lugar;
    // Con once ruedas alineadas y la colección sin descargar: la siguiente acción entrega lo que ya tocaba.
    let con_todo_por_entregar = || {
        let mut ciudad = Ciudad::nueva(19);
        for caja in ["01/hucha", "01/fuerte", "01/otra"] {
            ciudad.abrir(caja);
        }
        ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
        ciudad
    };
    let mut escribiendo = con_todo_por_entregar();
    let mut repasando = con_todo_por_entregar();
    escribiendo.hacer(Accion::RegistrarTaller {
        informe: InformeTaller::Escrito {
            reto: RetoId("01/escribir".into()),
            superado: true,
            compilaciones: 1,
            pruebas_propias: 0,
            impostores: None,
        },
    });
    assert_eq!(lugar(&escribiendo), Some(UNO));

    repasando.ronda(Asunto::Practica {
        concepto: llave("C01.1"),
    });
    assert!(!repasando.vista().insignias_nuevas.is_empty());
    assert_eq!(lugar(&repasando), None);

    // Con la caja de delante ya abierta, se está de paseo. Y al abrir el juego llegan las de otro día.
    let mut paseando = con_todo_por_entregar();
    paseando.hacer(Accion::RegistrarExploracion {
        exploracion: Exploracion::ToqueFerro,
    });
    let mut de_vuelta = Ciudad::nueva(19);
    de_vuelta.abrir("01/hucha");
    de_vuelta.empezar("01/fuerte");
    de_vuelta.catalogo.cargar_coleccion(COLECCION).unwrap();
    de_vuelta.hacer(Accion::Entrar);
    for ciudad in [&paseando, &de_vuelta] {
        assert!(!ciudad.vista().insignias_nuevas.is_empty());
        assert_eq!(lugar(ciudad), None);
    }

    escribiendo.retocar(|j| {
        let suya = j["logros"]["primer_clac"].as_object_mut().unwrap();
        assert!(suya.remove("lugar").is_some());
    });
    assert_eq!(lugar(&escribiendo), None);
}

#[test]
fn el_expediente_cuenta_el_codigo_escrito_y_los_errores_vistos() {
    let falla = |reto: &mut Reto| {
        if matches!(reto.cuerpo, Cuerpo::OpcionMultiple { .. }) {
            // Dos veces el mismo en un programa es verlo una vez.
            reto.dictamen = Some(no_compila(&[2, 3]));
        }
    };
    let mut ciudad = Ciudad::con_retos(20, falla);
    let expediente = |ciudad: &Ciudad| ciudad.partida.expediente(&ciudad.catalogo);
    assert_eq!(expediente(&ciudad).errores_vistos, []);
    let mut vistas = 0;
    for caja in ["01/hucha", "01/fuerte", "01/otra"] {
        ciudad.empezar(caja);
        while !ciudad.vista().en_juego.unwrap().abierta {
            vistas += u32::from(matches!(
                ciudad.reto().cuerpo,
                Cuerpo::OpcionMultiple { .. }
            ));
            ciudad.contestar(true);
        }
    }
    assert!(vistas > 1);
    let visto = ErrorVisto {
        codigo: "E0384".into(),
        veces: vistas,
    };
    assert_eq!(expediente(&ciudad).errores_vistos, [visto]);
    assert_eq!(expediente(&ciudad).cajas_escritas, 0);
    for informe in [
        InformeTaller::Encargo {
            etapa: "07".into(),
            encargo: "a".into(),
        },
        InformeTaller::Escrito {
            reto: RetoId("01/escribir".into()),
            superado: true,
            compilaciones: 1,
            pruebas_propias: 0,
            impostores: None,
        },
    ] {
        ciudad.hacer(Accion::RegistrarTaller { informe });
    }
    let expediente = expediente(&ciudad);
    assert_eq!((expediente.cajas_escritas, expediente.encargos), (1, 1));
}

#[test]
fn el_mercado_vende_devuelve_y_no_fia() {
    let mut ciudad = Ciudad::nueva(14);
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    let id = |id: &str| CosmeticoId(id.into());
    let comprar = |cual: &str| Accion::Comprar {
        cosmetico: id(cual),
    };
    let como_esta = |ciudad: &Ciudad, cual: &str| {
        let trastienda = ciudad.partida.trastienda(&ciudad.catalogo);
        let suyo = trastienda.cosmeticos.into_iter();
        let suyo = suyo
            .into_iter()
            .find(|c| c.cosmetico.id == id(cual))
            .unwrap();
        (suyo.tuyo, suyo.puesto, suyo.a_la_venta)
    };
    assert_eq!(como_esta(&ciudad, "verde"), (true, true, false));
    // El cobalto llega con la parada 2, y el gorro lo regala el rango 4.
    assert_eq!(como_esta(&ciudad, "cobalto"), (false, false, false));
    assert!(matches!(
        ciudad.error(comprar("cobalto")),
        ErrorNucleo::NoPermitido(_)
    ));
    assert_eq!(como_esta(&ciudad, "gorro"), (false, false, false));

    ciudad.hacer(comprar("granate"));
    ciudad.hacer(Accion::Equipar {
        cosmetico: id("granate"),
    });
    assert_eq!(como_esta(&ciudad, "granate"), (true, true, false));
    assert_eq!(como_esta(&ciudad, "verde"), (true, false, false));
    ciudad.hacer(comprar("gafas"));
    assert_eq!(
        ciudad.error(comprar("farolas")),
        ErrorNucleo::FaltanMonedas { faltan: 3 }
    );
}

#[test]
fn lo_recien_comprado_se_devuelve_por_todo_su_precio() {
    let mut ciudad = Ciudad::nueva(15);
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    let granate = || CosmeticoId("granate".into());
    let devolver = || Accion::Devolver {
        cosmetico: granate(),
    };
    let comprar = || Accion::Comprar {
        cosmetico: granate(),
    };
    ciudad.hacer(comprar());
    ciudad.hacer(Accion::Equipar {
        cosmetico: granate(),
    });
    ciudad.hacer(devolver());
    assert_eq!(ciudad.vista().monedas, 60);
    assert!(matches!(
        ciudad.error(devolver()),
        ErrorNucleo::NoPermitido(_)
    ));
    // Al salir del mercado, ya no.
    ciudad.hacer(comprar());
    ciudad.empezar("01/hucha");
    assert!(matches!(
        ciudad.error(devolver()),
        ErrorNucleo::NoPermitido(_)
    ));
    assert_eq!(ciudad.vista().monedas, 10);
}

#[test]
fn el_titulo_y_los_regalos_salen_de_las_insignias_y_del_rango() {
    let mut ciudad = Ciudad::nueva(16);
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    let titulo = || Accion::PonerTitulo {
        titulo: Some(LogroId("primer_clac".into())),
    };
    assert!(matches!(
        ciudad.error(titulo()),
        ErrorNucleo::NoPermitido(_)
    ));
    ciudad.empezar("01/hucha");
    ciudad.contestar(true);
    ciudad.hacer(titulo());
    ciudad.retocar(|j| j["oficio"]["puntos"] = 1000.into());
    let trastienda = ciudad.partida.trastienda(&ciudad.catalogo);
    assert_eq!(trastienda.titulo, Some(LogroId("primer_clac".into())));
    let tuyos = trastienda.cosmeticos.iter().filter(|c| c.tuyo);
    let tuyos: Vec<&str> = tuyos.map(|c| c.cosmetico.id.0.as_str()).collect();
    let de_serie = ["panuelo_laton", "panuelo_granate"];
    assert_eq!(
        tuyos,
        [&["verde", "gorro"][..], &de_serie, &["trofeo_clac"]].concat()
    );
}

/// Los pañuelos lisos son cuatro y todos de serie: cuál se lleva lo dice el perfil.
#[test]
fn el_panuelo_se_elige_en_el_perfil_o_en_la_trastienda() {
    let mut ciudad = Ciudad::nueva(16);
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    let puesto = |ciudad: &Ciudad| {
        let trastienda = ciudad.partida.trastienda(&ciudad.catalogo);
        let mut puestos = trastienda
            .cosmeticos
            .into_iter()
            .filter(|c| c.puesto && c.cosmetico.categoria == CategoriaCosmetico::Panuelo);
        let solo = puestos.next().unwrap().cosmetico.id.0;
        assert!(puestos.next().is_none());
        solo
    };
    let equipar = |id: &str| Accion::Equipar {
        cosmetico: CosmeticoId(id.into()),
    };
    assert_eq!(puesto(&ciudad), "panuelo_laton");
    ciudad.hacer(equipar("panuelo_granate"));
    assert_eq!(puesto(&ciudad), "panuelo_granate");
    ciudad.hacer(Accion::Comprar {
        cosmetico: CosmeticoId("panuelo_lunares".into()),
    });
    ciudad.hacer(equipar("panuelo_lunares"));
    assert_eq!(puesto(&ciudad), "panuelo_lunares");
    ciudad.hacer(Accion::CambiarPerfil {
        perfil: Perfil::default(),
    });
    assert_eq!(puesto(&ciudad), "panuelo_laton");
}

// ---------------------------------------------------------------------------------------------
// El taller
// ---------------------------------------------------------------------------------------------

#[test]
fn escribir_la_caja_del_distrito_la_abre_con_su_botin_entero() {
    let mut ciudad = Ciudad::nueva(17);
    let escrita = |superado| Accion::RegistrarTaller {
        informe: InformeTaller::Escrito {
            reto: RetoId("01/escribir".into()),
            superado,
            compilaciones: 4,
            pruebas_propias: 7,
            impostores: None,
        },
    };
    // Tampoco escribiéndola se salta lo de antes.
    assert!(matches!(
        ciudad.error(escrita(true)),
        ErrorNucleo::CajaBloqueada(_)
    ));
    for caja in ["01/hucha", "01/fuerte", "01/otra"] {
        ciudad.abrir(caja);
    }
    let antes = ciudad.vista();
    let esta_escrita = |ciudad: &Ciudad| {
        let vista = ciudad.vista();
        vista.cajas.iter().any(|c| c.parada == UNO && c.escrita)
    };
    assert!(ciudad.hacer(escrita(false)).is_empty());
    assert!(!esta_escrita(&ciudad));
    let eventos = ciudad.hacer(escrita(true));
    assert!(eventos.contains(&Evento::CajaDistritoAbierta { parada: UNO }));
    assert!(eventos.contains(&Evento::ParadaAbierta { parada: DOS }));
    assert!(esta_escrita(&ciudad));
    // 150 y 10 por cada prueba propia, hasta 5.
    assert_eq!(ciudad.vista().monedas - antes.monedas, 200);
    // El taller da 30 y 10 por las pruebas; la caja, 60; el pestillo, 100.
    assert!(ciudad.vista().oficio.puntos - antes.oficio.puntos >= 200);
    // Volver a escribirla está muy bien, pero ya se cobró.
    let monedas = ciudad.vista().monedas;
    ciudad.hacer(escrita(true));
    assert_eq!(ciudad.vista().monedas, monedas);
}

#[test]
fn un_encargo_se_cobra_una_vez() {
    let mut ciudad = Ciudad::nueva(18);
    let encargo = |cual: &str| Accion::RegistrarTaller {
        informe: InformeTaller::Encargo {
            etapa: "07".into(),
            encargo: cual.into(),
        },
    };
    ciudad.hacer(encargo("a"));
    ciudad.hacer(encargo("a"));
    ciudad.hacer(encargo("b"));
    assert_eq!(ciudad.vista().monedas, 60 + 2 * 25);
    assert_eq!(ciudad.vista().oficio.puntos, 40);
}

/// Sin las fases escritas, un proyecto redondo se queda sin el primer metal: no es de orfebre.
#[test]
fn la_rubrica_junta_lo_medido_en_el_taller_con_las_fases_de_la_partida() {
    let mut ciudad = Ciudad::nueva(18);
    let medidas = MedidasProyecto {
        atraco_limpio: true,
        pruebas_propias: 8,
        prueba_vacio: true,
        prueba_repetidos: true,
        prueba_tildes: true,
        descubre_chapuzas: true,
        sin_panicos: true,
        errores_claros: true,
        display_de_errores: true,
        modulos_aparte: 1,
        biblioteca: true,
        ..MedidasProyecto::default()
    };
    let eventos = ciudad.hacer(Accion::RegistrarTaller {
        informe: InformeTaller::Rubrica { medidas },
    });
    let Some(Evento::RubricaLista { rubrica }) = eventos.first() else {
        panic!("falta la rúbrica: {eventos:?}");
    };
    assert!(!rubrica.orfebre);
    let sin_metal = rubrica.notas.iter().filter(|n| n.metal.is_none());
    let criterios: Vec<Criterio> = sin_metal.map(|n| n.criterio).collect();
    assert_eq!(criterios, [Criterio::Funciona]);
}

// ---------------------------------------------------------------------------------------------
// La máquina del Tuerto y la partida guardada
// ---------------------------------------------------------------------------------------------

#[test]
fn la_maquina_del_tuerto_tiene_su_propio_monedero() {
    let mut ciudad = Ciudad::nueva(19);
    let jugar = |jugada| Accion::Maquina { jugada };
    ciudad.hacer(jugar(JugadaMaquina::NocheNueva));
    ciudad.hacer(jugar(JugadaMaquina::ComprarSilenciador));
    let maquina = ciudad.partida.trastienda(&ciudad.catalogo).maquina;
    assert_eq!(maquina.monedas, 30);
    assert_eq!(
        (ciudad.vista().monedas, ciudad.vista().silenciadores),
        (60, 0)
    );
}

/// Juega un buen rato de todo, para guardar una partida con de todo.
fn partida_vivida() -> Ciudad {
    let mut ciudad = recien_llegada();
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    for caja in ["01/hucha", "01/fuerte", "01/otra", "01/J"] {
        ciudad.empezar(caja);
        ciudad.contestar(false);
        ciudad.acertar_todo();
    }
    ciudad.pasar_dias(4);
    ciudad.ronda(REPASO);
    ciudad.contestar(true);
    ciudad.ronda(Asunto::GolpeDelDia);
    ciudad.acertar_todo();
    ciudad.hacer(Accion::Maquina {
        jugada: JugadaMaquina::NocheNueva,
    });
    ciudad.hacer(Accion::Comprar {
        cosmetico: CosmeticoId("granate".into()),
    });
    ciudad.empezar("02/hucha");
    ciudad.contestar(false);
    ciudad
}

fn recien_llegada() -> Ciudad {
    let mut ciudad = Ciudad::nueva(2026);
    ciudad.hacer(Accion::Entrar);
    ciudad
}

/// Lo que se ha guardado con cada versión del juego tiene que poder leerse siempre. Esta partida la
/// escribió la versión 1. Si alguna vez falla, **no se regenera**: hay que escribir la conversión en
/// `partida/guardado.rs` (plan maestro 6.8).
#[test]
fn las_partidas_guardadas_por_versiones_anteriores_se_siguen_leyendo() {
    let ciudad = partida_vivida();
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/pruebas/partidas/v1.json");
    let guardada = std::fs::read_to_string(ruta).expect("falta pruebas/partidas/v1.json");
    let cargada = Partida::cargar(&guardada, &ciudad.catalogo).unwrap();
    assert!(cargada.apartadas.is_empty());
    let vista = cargada.partida.vista(&ciudad.catalogo);
    assert_eq!(vista.paradas[0].estado, EstadoParada::Terminada);
    assert!(vista.en_juego.is_some_and(|e| !e.abierta));
    assert!(vista.monedas > 200);
    let expediente = cargada.partida.expediente(&ciudad.catalogo);
    assert_eq!(
        (expediente.golpes_del_dia, expediente.noches_trabajadas),
        (1, 2)
    );
}

/// Escribe la partida de ejemplo de la versión actual. Solo se usa al estrenar versión:
/// `cargo test -p nucleo --test modos -- --ignored escribir_la_partida`.
#[test]
#[ignore = "escribe un archivo: solo al estrenar versión de la partida"]
fn escribir_la_partida_de_esta_version() {
    let ruta = format!(
        "{}/pruebas/partidas/v{VERSION_PARTIDA}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::write(ruta, partida_vivida().partida.exportar() + "\n").unwrap();
}

/// La pantalla «¿Quién juega?» y los archivos que se exportan no necesitan el contenido del juego.
#[test]
fn de_quien_es_una_partida_y_su_archivo() {
    let ciudad = partida_vivida();
    let guardada = ciudad.partida.exportar();
    let resumen = Partida::examinar(&guardada).unwrap();
    assert_eq!(resumen.perfil, ciudad.vista().perfil);
    assert_eq!(resumen.pestillos, [1]);
    assert_eq!(
        (resumen.version, resumen.terminada),
        (VERSION_PARTIDA, false)
    );
    assert!(resumen.llaves > 0 && resumen.ultimo_dia.is_some());

    let archivo = Partida::archivo(&guardada, "1.2.3").unwrap();
    let principio = r#"{"tipo":"partida de Revientacajas","version_juego":"1.2.3","version":1,"#;
    assert!(archivo.starts_with(principio), "{archivo:.90}");
    // Sin semilla vuelve la misma, también con la marca que ponen algunos editores.
    let misma = Partida::importar(&format!("\u{feff}{archivo}\n"), None).unwrap();
    assert_eq!(
        (misma.partida, misma.resumen),
        (guardada.clone(), resumen.clone())
    );
    // Con ella es otra partida igual: cambia el identificador y nada más.
    let nueva = Partida::importar(&archivo, Some(7)).unwrap();
    assert_ne!(nueva.resumen.id, resumen.id);
    assert_eq!(
        nueva.partida,
        guardada.replace(&resumen.id, &nueva.resumen.id)
    );
    assert_eq!(Partida::importar(&guardada, None).unwrap().resumen, resumen);

    for ajeno in [
        "",
        "hola",
        "[1]",
        "{}",
        r#"{"tipo":"otra cosa","version":1}"#,
    ] {
        let error = Partida::importar(ajeno, None).unwrap_err();
        assert!(error.to_string().contains("no es una partida"), "{ajeno}");
    }
    // El identificador es el nombre de una carpeta: no puede ser una ruta.
    let ruta = guardada.replace(&resumen.id, "../../otra");
    let error = Partida::examinar(&ruta).unwrap_err().to_string();
    assert!(error.contains("identificador"), "{error}");
    // Y una de una versión más nueva se dice, sin tocarla.
    let nueva = guardada.replacen("\"version\":1", "\"version\":99", 1);
    let error = Partida::examinar(&nueva).unwrap_err();
    assert_eq!(error, ErrorNucleo::PartidaDeOtraVersion { version: 99 });
}

#[test]
fn guardar_y_cargar_no_cambia_nada() {
    let ciudad = partida_vivida();
    let cargada = Partida::cargar(&ciudad.partida.exportar(), &ciudad.catalogo).unwrap();
    assert_eq!(cargada.partida, ciudad.partida);
    assert!(!cargada.migrada);
}

/// Una llave o un reto que cambian de nombre en el contenido se cambian también en lo guardado.
#[test]
fn los_nombres_antiguos_se_cambian_al_cargar() {
    let ciudad = partida_vivida();
    let vieja = ciudad
        .partida
        .exportar()
        .replace("\"C01.1\"", "\"C01.viejo\"");
    let (mut indice, archivos) = ciudad_por_partes(|_| {});
    indice.renombres.conceptos = Mapa::from([(llave("C01.viejo"), llave("C01.1"))]);
    let mut catalogo = Catalogo::nuevo(indice).unwrap();
    for archivo in archivos {
        catalogo.cargar(archivo).unwrap();
    }
    let cargada = Partida::cargar(&vieja, &catalogo).unwrap();
    assert!(cargada.migrada);
    assert_eq!(cargada.partida, ciudad.partida);
}
