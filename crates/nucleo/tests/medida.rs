//! Lo que se apunta de cada respuesta para el diario de la sesión (`Resultado::medida`).

mod comun;

use comun::ciudad::*;
use comun::*;
use nucleo::contenido::*;
use nucleo::evaluar::soluciones;
use nucleo::medida::{eleccion, equivocadas};
use nucleo::*;

const HUCHA: &str = "01/hucha";

/// Las opciones se barajan en cada rueda, pero lo que se apunta no puede depender de cómo salieran: si
/// no, no se podrían sumar las respuestas de dos partidas.
#[test]
fn lo_elegido_se_dice_con_los_puestos_del_archivo() {
    let mut de_elegir = 0;
    for reto in uno_de_cada() {
        let apuntada = |semilla: u64| {
            let baraja = Baraja(semilla);
            let solucion = soluciones(&reto, baraja).unwrap().remove(0);
            eleccion(&reto, baraja, &solucion.respuesta)
        };
        let primera = apuntada(0);
        de_elegir += u32::from(primera.is_some());
        for semilla in 1..30 {
            assert_eq!(apuntada(semilla), primera, "{:?}", reto.cuerpo.tipo());
        }
        // La buena nunca está entre las equivocadas.
        let malas = equivocadas(&reto);
        assert!(malas.iter().all(|(e, _)| Some(e) != primera.as_ref()));
        // Lo tecleado no se apunta.
        let respuesta = Respuesta::Texto {
            texto: "Paca".into(),
            panico: false,
            mensaje: None,
        };
        assert_eq!(eleccion(&reto, Baraja(1), &respuesta), None);
    }
    assert!(de_elegir >= 7, "solo {de_elegir}");
}

/// Cada opción que se ve es la que se apunta.
#[test]
fn cada_opcion_equivocada_tiene_su_puesto() {
    let reto = uno_de_cada()
        .into_iter()
        .find(|r| r.cuerpo.tipo() == TipoReto::OpcionMultiple)
        .unwrap();
    let malas = equivocadas(&reto);
    let textos: Vec<&str> = malas.iter().map(|(_, texto)| texto.as_str()).collect();
    assert_eq!(textos, ["Un texto", "Un decimal"]);
    for semilla in 0..10 {
        let baraja = Baraja(semilla);
        let VistaCuerpo::OpcionMultiple { opciones, .. } = VistaReto::de(&reto, baraja).cuerpo
        else {
            unreachable!()
        };
        for (indice, vista) in (0u8..).zip(&opciones) {
            let apuntada = eleccion(&reto, baraja, &Respuesta::Opcion { indice }).unwrap();
            let mala = malas.iter().find(|(_, texto)| texto == vista);
            assert_eq!(mala.is_some(), apuntada != [0]);
            assert!(mala.is_none_or(|(puesto, _)| *puesto == apuntada));
        }
    }
    // Una opción que no existe no se apunta: el núcleo la rechazará.
    assert_eq!(
        eleccion(&reto, Baraja(1), &Respuesta::Opcion { indice: 9 }),
        None
    );
}

fn medir(ciudad: &mut Ciudad, accion: Accion) -> MedidaRueda {
    let resultado = ciudad
        .partida
        .despachar(&ciudad.catalogo, accion, ciudad.ahora);
    *resultado
        .unwrap()
        .medida
        .expect("es la respuesta a un reto")
}

#[test]
fn la_medida_de_una_rueda() {
    let mut ciudad = Ciudad::nueva(1);
    ciudad.empezar(HUCHA);
    let reto = ciudad.cerradura().reto.unwrap().id;
    let mal = ciudad.responder(false, None, 60_000);
    let primera = medir(&mut ciudad, mal);
    assert_eq!((&primera.reto, primera.revision), (&reto, 1));
    assert_eq!(primera.caja, Some(CajaId(HUCHA.into())));
    assert_eq!((primera.posicion, primera.total), (1, 4));
    assert_eq!((primera.vez, primera.visto_hace), (1, None));
    assert!(!primera.vuelve && !primera.intercalada && primera.pista == 0);
    assert_eq!((primera.leitner, primera.intervalo), (None, None));

    // «No lo sé todavía», con una pista abierta: no se ha elegido nada.
    let reto = ciudad.cerradura().reto.unwrap().id;
    ciudad.hacer(Accion::PedirPista { reto: reto.clone() });
    let sin_saberlo = medir(&mut ciudad, Accion::NoLoSe { reto });
    assert_eq!((sin_saberlo.posicion, sin_saberlo.pista), (2, 1));
    assert_eq!(sin_saberlo.eleccion, None);
    ciudad.contestar(true);

    // La primera rueda vuelve con otra variante.
    let bien = ciudad.responder(true, None, 60_000);
    let vuelta = medir(&mut ciudad, bien);
    assert!(vuelta.vuelve && vuelta.posicion == 1, "{vuelta:?}");
    ciudad.acertar_todo();

    // Cada diez días salen primero las variantes que no se han visto. Cuando se acaban, se repiten.
    let mut repetidas = 0;
    for _ in 0..6 {
        ciudad.pasar_dias(10);
        ciudad.empezar(HUCHA);
        for _ in 0..4 {
            let bien = ciudad.responder(true, None, 60_000);
            let medida = medir(&mut ciudad, bien);
            assert_eq!(medida.visto_hace.is_some(), medida.vez >= 2, "{medida:?}");
            assert!(
                medida
                    .visto_hace
                    .is_none_or(|dias| dias > 0 && dias % 10 == 0)
            );
            repetidas += u32::from(medida.vez >= 2);
        }
    }
    assert!(repetidas > 0);

    // Lo que no es responder no se mide.
    let entrar = ciudad
        .partida
        .despachar(&ciudad.catalogo, Accion::Entrar, ciudad.ahora);
    assert_eq!(entrar.unwrap().medida, None);
}

/// En el repaso se apunta además cuánto hacía: así se sabe si se recuerda después de una semana.
#[test]
fn en_el_repaso_se_mide_el_intervalo() {
    let mut ciudad = Ciudad::nueva(2);
    ciudad.terminar(&[0]);
    ciudad.abrir(HUCHA);
    ciudad.pasar_dias(9);
    let filtro = FiltroRepaso::Todo;
    ciudad.ronda(Asunto::Repaso { filtro });
    let bien = ciudad.responder(true, None, 60_000);
    let medida = medir(&mut ciudad, bien);
    assert_eq!((medida.caja, medida.intercalada), (None, false));
    assert!(medida.leitner.unwrap() >= 1);
    assert_eq!(medida.intervalo, Some(9));
}
