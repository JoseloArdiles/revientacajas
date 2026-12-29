//! Más propiedades del núcleo (plan 7.6.2), en la ciudad de mentira y con todas las reglas a la vez: guardar y cargar
//! en cualquier momento no cambia lo que viene después, el monedero nunca se queda a deber y las pistas van en orden y
//! no tocan el dinero. Las del prólogo y las de lo que no se pierde están en `propiedades.rs`.

mod comun;

use std::collections::BTreeMap;

use comun::ciudad::*;
use comun::*;
use nucleo::contenido::ClaseCaja;
use nucleo::*;
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;

/// Un mercado pequeño: algo que no se puede pagar siempre, algo que aún no se vende y algo que no se vende nunca.
const COLECCION: &str = r#"{
    "version": 1,
    "logros": [
        {"id": "primer_clac", "nombre": "Primer clac", "descripcion": "Alinea una rueda",
         "categoria": "distritos", "metal": "hierro", "titulo": "Quien empieza",
         "recompensas": ["trofeo_clac"], "condiciones": [{"de": "ruedas_alineadas", "al_menos": 1}]},
        {"id": "diez_ruedas", "nombre": "Diez", "descripcion": "Alinea diez", "categoria": "habitos",
         "metal": "laton", "condiciones": [{"de": "ruedas_alineadas", "al_menos": 10}]}
    ],
    "cosmeticos": [
        {"id": "verde", "nombre": "Verde botella", "categoria": "esmalte_dial", "de_serie": true},
        {"id": "granate", "nombre": "Granate", "categoria": "esmalte_dial", "precio": 50},
        {"id": "cobalto", "nombre": "Cobalto", "categoria": "esmalte_dial", "precio": 10, "desde": 6},
        {"id": "gorro", "nombre": "Gorro", "categoria": "ferro", "precio": 35},
        {"id": "gafas", "nombre": "Gafas", "categoria": "ferro", "precio": 5},
        {"id": "farolas", "nombre": "Farolas", "categoria": "obra", "precio": 8},
        {"id": "trofeo_clac", "nombre": "La primera", "categoria": "trofeo"}
    ]
}"#;
const COSMETICOS: [&str; 7] = [
    "verde",
    "granate",
    "cobalto",
    "gorro",
    "gafas",
    "farolas",
    "trofeo_clac",
];

/// Qué se intenta y un número para elegir entre lo que haya en ese momento. `proptest` acorta mejor los números que
/// un `enum`: el cero es contestar bien.
type Intento = (u8, u8);

fn intentos() -> impl Strategy<Value = Vec<Intento>> {
    prop::collection::vec((0..44u8, any::<u8>()), 20..120)
}

/// Con el porqué en todos los retos, la primera parada terminada y una llave oxidada: así se puede ir a cualquier sitio.
fn ciudad_abierta(semilla: u64) -> Ciudad {
    let mut ciudad = Ciudad::con_retos(semilla, |reto| {
        reto.porque = vec![
            buena("Porque sí".to_string()),
            mala("Porque no".into(), "idea-C01.1"),
        ];
    });
    ciudad.catalogo.cargar_coleccion(COLECCION).unwrap();
    ciudad.terminar(&[1]);
    ciudad.poner_llave("C01.1", 3, -3, false);
    ciudad.empezar("02/hucha");
    ciudad
}

/// La acción que corresponde. `None` si ahora mismo no se puede ni plantear.
fn plantear((que, cual): Intento, ciudad: &Ciudad) -> Option<Accion> {
    let vista = ciudad.vista();
    let reto = reto_en_juego(&vista);
    let caja = || Some(vista.en_juego.as_ref()?.caja.as_ref()?.id.clone());
    let cosmetico = CosmeticoId(COSMETICOS[usize::from(cual) % COSMETICOS.len()].into());
    let numero = usize::from(cual);
    // Lo comprado solo se puede devolver justo después: sin ayuda, las listas al azar no llegarían nunca.
    let trastienda = ciudad.partida.trastienda(&ciudad.catalogo);
    if let Some(cosmetico) = trastienda.se_puede_devolver.last()
        && cual % 4 == 0
    {
        let cosmetico = cosmetico.clone();
        return Some(Accion::Devolver { cosmetico });
    }
    Some(match que {
        0..=11 => {
            reto?;
            // Unas veces deprisa y otras no: probar al azar y muy rápido tiene su propia regla.
            let seguridad = [
                None,
                Some(Seguridad::LoSe),
                Some(Seguridad::CreoQueSi),
                Some(Seguridad::LoDudo),
            ];
            let tiempo_ms = if cual % 5 == 0 { 200 } else { 30_000 };
            ciudad.responder(cual % 10 < 7, seguridad[numero % 4], tiempo_ms)
        }
        12..=16 => Accion::ResponderPorque {
            reto: reto?,
            razon: cual % 3,
        },
        17..=22 => Accion::PedirPista { reto: reto? },
        23 | 24 => Accion::NoLoSe { reto: reto? },
        25..=27 => {
            let abiertas = vista.cajas.iter();
            let abiertas: Vec<_> = abiertas
                .filter(|c| c.acceso != AccesoCaja::Bloqueada)
                .collect();
            let elegida = abiertas[numero % abiertas.len()];
            Accion::EmpezarCaja {
                parada: elegida.parada,
                caja: elegida.id.clone(),
            }
        }
        28 | 29 => {
            let parada = Parada::Numero([1, 2, 6][numero / 8 % 3]);
            Accion::EmpezarRonda {
                asunto: match cual % 8 {
                    0 => Asunto::Repaso {
                        filtro: FiltroRepaso::Todo,
                    },
                    1 => Asunto::PuestaAlDia,
                    2 => Asunto::GolpeDelDia,
                    3 if cual % 16 < 8 => Asunto::Practica {
                        concepto: llave("C01.1"),
                    },
                    3 => Asunto::PracticaDeParada { parada },
                    4 => Asunto::Contrarreloj,
                    5 => Asunto::Revision { parada },
                    6 => Asunto::PruebaDeAcceso { parada },
                    _ => Asunto::ExamenDeAcceso { parada },
                },
            }
        }
        30..=33 => Accion::Comprar { cosmetico },
        34 | 35 => Accion::Devolver { cosmetico },
        36 if cual % 2 == 0 => Accion::Equipar { cosmetico },
        36 => Accion::Quitar { cosmetico },
        37 => Accion::ComprarSilenciador,
        38 => Accion::PonerSilenciador { caja: caja()? },
        39 => Accion::BajarMarcha {
            caja: caja()?,
            aceptar: cual % 2 == 0,
        },
        40 => {
            let mut ajustes = vista.ajustes;
            ajustes.dificultad = [
                Dificultad::Aprendiz,
                Dificultad::Oficial,
                Dificultad::Maestro,
            ][numero % 3];
            Accion::CambiarAjustesDeJuego { ajustes }
        }
        41 => {
            let cajas = ciudad.catalogo.cajas().iter();
            let mut del_distrito = cajas.filter(|c| c.clase == ClaseCaja::Distrito);
            Accion::RegistrarTaller {
                informe: InformeTaller::Escrito {
                    reto: del_distrito.nth(numero % 4)?.reto.clone()?,
                    superado: true,
                    compilaciones: 1,
                    pruebas_propias: 2,
                    impostores: None,
                },
            }
        }
        42 if cual % 2 == 0 => Accion::Dejar,
        42 => Accion::RegistrarExploracion {
            exploracion: Exploracion::ToqueFerro,
        },
        _ => Accion::Entrar,
    })
}

/// Lo que se espera antes de un intento, en minutos: casi siempre nada, y a veces días.
fn espera((que, cual): Intento) -> u32 {
    match (que, cual) {
        (43.., 0..=127) => u32::from(cual),
        (43.., _) => u32::from(cual % 10) * 24 * 60,
        _ => u32::from(cual % 2),
    }
}

/// Lo que hay en el monedero, lo ganado y lo gastado.
fn cuentas(partida: &Partida) -> [i64; 3] {
    let economia = &guardada(partida)["economia"];
    ["monedas", "ganado", "gastado"].map(|que| economia[que].as_i64().unwrap())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 200,
        // Sin archivos de regresiones: un caso que falle se copia a una prueba con nombre.
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Con la misma semilla y las mismas acciones, los mismos resultados. Y se puede cerrar el juego donde sea y las veces
    /// que sea: lo que viene después sale igual que sin cerrarlo.
    #[test]
    fn da_igual_cuando_se_guarde_y_se_cargue(
        semilla: u64,
        intentos in intentos(),
        cortes in prop::collection::btree_set(0..120usize, 1..12),
    ) {
        let mut ciudad = ciudad_abierta(semilla);
        let mut repetida = ciudad.partida.clone();
        for (n, intento) in intentos.into_iter().enumerate() {
            ciudad.ahora += espera(intento);
            let Some(accion) = plantear(intento, &ciudad) else { continue };
            let (catalogo, ahora) = (&ciudad.catalogo, ciudad.ahora);
            let esperado = ciudad.partida.despachar(catalogo, accion.clone(), ahora);
            if cortes.contains(&n) {
                let cargada = Partida::cargar(&repetida.exportar(), catalogo).unwrap();
                prop_assert_eq!(&cargada.partida, &repetida);
                prop_assert!(!cargada.migrada && cargada.apartadas.is_empty());
                repetida = cargada.partida;
            }
            prop_assert_eq!(repetida.despachar(catalogo, accion, ahora), esperado);
        }
        prop_assert_eq!(repetida.exportar(), ciudad.partida.exportar());
    }

    /// El dinero siempre cuadra: se empieza con 60, todo lo que falta se ha gastado y nada se compra sin poder pagarlo.
    /// Lo que se devuelve vuelve entero, y un «no» no cuesta nada.
    #[test]
    fn el_monedero_cuadra_y_nunca_queda_a_deber(semilla: u64, intentos in intentos()) {
        let mut ciudad = ciudad_abierta(semilla);
        for intento in intentos {
            ciudad.ahora += espera(intento);
            let Some(accion) = plantear(intento, &ciudad) else { continue };
            let antes = ciudad.partida.clone();
            let [tenia, ganado, gastado] = cuentas(&antes);
            let trastienda = antes.trastienda(&ciudad.catalogo);
            let (catalogo, ahora) = (&ciudad.catalogo, ciudad.ahora);
            let resultado = ciudad.partida.despachar(catalogo, accion.clone(), ahora);
            let queda = cuentas(&ciudad.partida);
            prop_assert_eq!(queda[0], 60 + queda[1] - queda[2]);
            prop_assert!(queda[0] >= 0 && queda[1] >= ganado);

            let el_cosmetico = |id: &CosmeticoId| {
                trastienda.cosmeticos.iter().find(|c| c.cosmetico.id == *id).unwrap()
            };
            let precio = |id| i64::from(el_cosmetico(id).cosmetico.precio.unwrap_or(0));
            match (&accion, resultado) {
                (Accion::Comprar { cosmetico }, Ok(_)) => {
                    let precio = precio(cosmetico);
                    prop_assert!(precio > 0);
                    prop_assert_eq!(queda, [tenia - precio, ganado, gastado + precio]);
                }
                (Accion::ComprarSilenciador, Ok(_)) => {
                    prop_assert_eq!(queda, [tenia - 30, ganado, gastado + 30]);
                }
                (Accion::Devolver { cosmetico }, Ok(_)) => {
                    prop_assert!(trastienda.se_puede_devolver.contains(cosmetico));
                    let precio = precio(cosmetico);
                    prop_assert_eq!(queda, [tenia + precio, ganado, gastado - precio]);
                }
                (otra, Err(error)) => {
                    prop_assert_eq!(&ciudad.partida, &antes);
                    let cuesta = match otra {
                        Accion::Comprar { cosmetico } => precio(cosmetico),
                        _ => 30,
                    };
                    if let ErrorNucleo::FaltanMonedas { faltan } = error {
                        prop_assert_eq!(i64::from(faltan), cuesta - tenia);
                        prop_assert!(faltan > 0);
                    } else if let Accion::Comprar { cosmetico } = otra {
                        // Si no es por dinero, es que ya lo tiene o que no se vende.
                        let suyo = el_cosmetico(cosmetico);
                        prop_assert!(suyo.tuyo || !suyo.a_la_venta);
                    }
                }
                // Lo demás solo puede dar dinero.
                (_, Ok(_)) => prop_assert_eq!(queda[2], gastado),
            }
        }
    }

    /// Las pistas van en orden, de la que menos ayuda a la que más, y el Tuerto cobra de la rueda y no del monedero:
    /// nadie se queda sin una pista por no tener dinero.
    #[test]
    fn las_pistas_van_en_orden_y_no_tocan_el_monedero(semilla: u64, intentos in intentos()) {
        let mut ciudad = ciudad_abierta(semilla);
        for intento in intentos {
            ciudad.ahora += espera(intento);
            let Some(accion) = plantear(intento, &ciudad) else { continue };
            let antes = ciudad.partida.clone();
            let vista = ciudad.vista();
            let ofrecida = vista.en_juego.and_then(|e| match e.cerradura {
                VistaCerradura::Ruedas { tuerto, .. } => tuerto,
                VistaCerradura::Taquilla { .. } => None,
            });
            let pedida = matches!(accion, Accion::PedirPista { .. });
            let (catalogo, ahora) = (&ciudad.catalogo, ciudad.ahora);
            let resultado = ciudad.partida.despachar(catalogo, accion, ahora);
            if let Some(tuerto) = &ofrecida {
                let niveles: Vec<u8> = tuerto.abiertas.iter().map(|p| p.nivel).collect();
                let en_orden: Vec<u8> = (1..=niveles.len() as u8).collect();
                prop_assert_eq!(niveles, en_orden);
                if let Some(siguiente) = tuerto.siguiente {
                    prop_assert_eq!(usize::from(siguiente.nivel), tuerto.abiertas.len() + 1);
                    prop_assert!(siguiente.coste <= siguiente.de);
                    // Con menos de 7 monedas, el redondeo puede dejar la rueda a cero.
                    prop_assert!(siguiente.de < 7 || siguiente.coste < siguiente.de);
                }
            }
            if !pedida {
                continue;
            }
            prop_assert_eq!(cuentas(&ciudad.partida), cuentas(&antes));
            match resultado {
                Ok(resultado) => {
                    let siguiente = ofrecida.and_then(|t| t.siguiente).unwrap();
                    let abierta = resultado.eventos.iter().find_map(|e| match e {
                        Evento::PistaAbierta { pista, .. } => Some(pista.nivel),
                        _ => None,
                    });
                    prop_assert_eq!(abierta, Some(siguiente.nivel));
                }
                Err(ErrorNucleo::NoPermitido(_)) => {}
                Err(error) => prop_assert!(false, "{error}"),
            }
        }
    }
}

/// Las propiedades no valen de nada si las listas al azar no llegan a comprar, a quedarse sin dinero o a la chuleta.
#[test]
fn los_intentos_al_azar_llegan_a_todo() {
    let mut azar = TestRunner::deterministic();
    let mut veces: BTreeMap<String, u32> = BTreeMap::new();
    for semilla in 0..30 {
        let mut ciudad = ciudad_abierta(semilla);
        for intento in intentos().new_tree(&mut azar).unwrap().current() {
            ciudad.ahora += espera(intento);
            let Some(accion) = plantear(intento, &ciudad) else {
                continue;
            };
            let (catalogo, ahora) = (&ciudad.catalogo, ciudad.ahora);
            let que = match (
                &accion,
                ciudad.partida.despachar(catalogo, accion.clone(), ahora),
            ) {
                (_, Err(ErrorNucleo::FaltanMonedas { .. })) => "sin dinero".into(),
                (Accion::Comprar { .. }, Ok(_)) => "compra".into(),
                (Accion::Devolver { .. }, Ok(_)) => "devolución".into(),
                (Accion::PonerSilenciador { .. }, Ok(_)) => "silenciador".into(),
                (Accion::PedirPista { .. }, Ok(r)) => match &r.eventos[0] {
                    Evento::PistaAbierta { pista, .. } => format!("pista {}", pista.nivel),
                    otro => panic!("{otro:?}"),
                },
                (_, Ok(r)) => {
                    let abre = r.vista.en_juego.is_some_and(|e| e.abierta);
                    if abre { "abierta" } else { "otra" }.into()
                }
                (_, Err(_)) => "no".into(),
            };
            *veces.entry(que).or_default() += 1;
        }
    }
    println!("{veces:?}");
    for que in [
        "sin dinero",
        "compra",
        "devolución",
        "silenciador",
        "pista 1",
        "pista 2",
        "pista 3",
        "abierta",
    ] {
        assert!(
            veces.contains_key(que),
            "ninguna lista llega a: {que}. {veces:?}"
        );
    }
}
