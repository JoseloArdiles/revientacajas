//! Lo que el prólogo no tiene: paradas que se abren al terminar otras, cajas opcionales, salas y
//! distritos que todavía no se han descargado.

mod comun;

use comun::*;
use nucleo::contenido::*;
use nucleo::*;

const DOS: Parada = Parada::Numero(2);
const SEIS: Parada = Parada::Numero(6);

/// La parada 2 (una caja y la del distrito) y, detrás, la 6 con dos salas: en la primera, una caja,
/// una blindada y la de sala; en la segunda, una caja y la del distrito. La blindada tiene su archivo.
fn dos_paradas() -> (Catalogo, [ArchivoDistrito<()>; 4]) {
    let mut fabrica = Fabrica::default();
    let mut caja = |id: &str, clase, parada, sala: Option<&str>| {
        let caja = fabrica.caja(id, clase, 1, 1);
        caja.parada = parada;
        caja.sala = sala.map(Into::into);
    };
    use ClaseCaja::*;
    caja("a", Hucha, DOS, None);
    caja("J02", Distrito, DOS, None);
    caja("b", CajaFuerte, SEIS, Some("p06a"));
    caja("extra", CajaBlindada, SEIS, Some("p06a"));
    caja("J06", Sala, SEIS, Some("p06a"));
    caja("c", CajaFuerte, SEIS, Some("p06b"));
    caja("J07", Distrito, SEIS, Some("p06b"));

    let mut archivo_municipal = distrito("06-archivo", SEIS, &[DOS]);
    archivo_municipal.archivos = ["p06a", "p06b", LA_BLINDADA]
        .map(|sala| ArchivoIndice {
            ruta: sala.into(),
            sala: Some(sala.into()),
        })
        .to_vec();
    let distritos = vec![distrito("02-metro", DOS, &[]), archivo_municipal];
    let mut retos = fabrica.retos;
    let de_la_blindada = retos.remove(3);
    let mut retos = retos.into_iter();
    let archivos = [
        archivo("02-metro", None, retos.by_ref().take(2).collect()),
        archivo("06-archivo", Some("p06a"), retos.by_ref().take(2).collect()),
        archivo("06-archivo", Some("p06b"), retos.collect()),
        archivo("06-archivo", Some(LA_BLINDADA), vec![de_la_blindada]),
    ];
    (solo_indice(distritos, fabrica.cajas), archivos)
}

fn accesos(partida: &Partida, catalogo: &Catalogo) -> Vec<(String, AccesoCaja)> {
    let vista = partida.vista(catalogo);
    vista
        .cajas
        .into_iter()
        .map(|c| (c.id.0, c.acceso))
        .collect()
}

/// Empieza la caja y acierta su única rueda.
fn abrir(partida: &mut Partida, catalogo: &Catalogo, caja: &str) -> Vec<Evento> {
    let caja = catalogo.caja(&CajaId(caja.into())).unwrap();
    let empezar = Accion::EmpezarCaja {
        parada: caja.parada,
        caja: caja.id.clone(),
    };
    partida.despachar(catalogo, empezar, 600).unwrap();
    let accion = contestar(catalogo, partida, true);
    partida.despachar(catalogo, accion, 600).unwrap().eventos
}

#[test]
fn una_parada_se_abre_al_terminar_la_anterior_y_la_blindada_no_cierra_el_paso() {
    use AccesoCaja::*;
    let (mut catalogo, archivos) = dos_paradas();
    for archivo in archivos {
        catalogo.cargar(archivo).unwrap();
    }
    let mut partida = Partida::nueva(1);
    let acceso = |partida: &Partida, id: &str| {
        accesos(partida, &catalogo)
            .into_iter()
            .find(|(caja, _)| caja == id)
            .unwrap()
            .1
    };
    assert_eq!(acceso(&partida, "a"), Disponible);
    assert_eq!(acceso(&partida, "b"), Bloqueada);

    // La caja normal no basta: la parada se termina con la del distrito.
    abrir(&mut partida, &catalogo, "a");
    assert_eq!(acceso(&partida, "b"), Bloqueada);
    let eventos = abrir(&mut partida, &catalogo, "J02");
    // El pestillo sale en cuanto se abre su caja, y con él se abre la parada siguiente.
    assert!(eventos.contains(&Evento::CajaDistritoAbierta { parada: DOS }));
    let retirado = Evento::PestilloRetirado {
        parada: DOS,
        dorado: false,
    };
    assert!(eventos.contains(&retirado));
    assert!(eventos.contains(&Evento::ParadaAbierta { parada: SEIS }));
    assert_eq!(acceso(&partida, "b"), Disponible);
    assert_eq!(acceso(&partida, "extra"), Bloqueada);

    // Sin abrir la blindada se puede seguir.
    abrir(&mut partida, &catalogo, "b");
    assert_eq!(acceso(&partida, "extra"), Disponible);
    let eventos = abrir(&mut partida, &catalogo, "J06");
    assert!(
        eventos
            .iter()
            .any(|e| matches!(e, Evento::CajaAbierta { .. }))
    );
    abrir(&mut partida, &catalogo, "c");
    let eventos = abrir(&mut partida, &catalogo, "J07");
    assert!(eventos.contains(&Evento::CajaDistritoAbierta { parada: SEIS }));
    assert_eq!(acceso(&partida, "extra"), Disponible);

    // La partida guardada recuerda las dos paradas.
    let cargada = Partida::cargar(&partida.exportar(), &catalogo).unwrap();
    assert_eq!(cargada.partida, partida);
}

/// La caja blindada es opcional: sus retos solo se descargan para abrirla.
#[test]
fn la_blindada_se_descarga_aparte() {
    let (mut catalogo, [metro, primera, segunda, blindada]) = dos_paradas();
    for archivo in [metro, primera, segunda] {
        catalogo.cargar(archivo).unwrap();
    }
    let mut partida = Partida::nueva(1);
    for caja in ["a", "J02", "b"] {
        abrir(&mut partida, &catalogo, caja);
    }
    let empezar = Accion::EmpezarCaja {
        parada: SEIS,
        caja: CajaId("extra".into()),
    };
    let falta = ErrorNucleo::SinCargar {
        archivo: LA_BLINDADA.into(),
    };
    let error = partida.despachar(&catalogo, empezar, 600).unwrap_err();
    assert_eq!(error, falta);
    // Lo demás de la parada se juega sin ella.
    abrir(&mut partida, &catalogo, "J06");
    catalogo.cargar(blindada).unwrap();
    abrir(&mut partida, &catalogo, "extra");
}

#[test]
fn el_contador_va_por_sala_y_no_cuenta_la_blindada() {
    let (catalogo, _) = dos_paradas();
    let contadores: Vec<_> = Partida::nueva(1)
        .vista(&catalogo)
        .cajas
        .into_iter()
        .map(|c| (c.id.0, c.contador.map(|n| (n.numero, n.total))))
        .collect();
    let esperados = [
        ("a", Some((1, 2))),
        ("J02", Some((2, 2))),
        ("b", Some((1, 2))),
        ("extra", None),
        ("J06", Some((2, 2))),
        ("c", Some((1, 2))),
        ("J07", Some((2, 2))),
    ];
    assert_eq!(contadores, esperados.map(|(id, n)| (id.to_string(), n)));
}

#[test]
fn sin_descargar_el_distrito_no_se_puede_empezar_pero_la_taquilla_si() {
    let (mut catalogo, archivo) = prologo_por_partes();
    let mut partida = Partida::nueva(1);
    // La taquilla no tiene retos: se juega solo con el índice.
    partida
        .despachar(&catalogo, empezar(TAQUILLA), 600)
        .unwrap();
    let combinacion = combinacion_secreta(&partida);
    partida
        .despachar(&catalogo, probar(&combinacion), 600)
        .unwrap();

    let error = partida
        .despachar(&catalogo, empezar(HUCHA_1), 600)
        .unwrap_err();
    let falta = ErrorNucleo::SinCargar {
        archivo: "00-estacion-del-norte".into(),
    };
    assert_eq!(error, falta);
    catalogo.cargar(archivo).unwrap();
    partida.despachar(&catalogo, empezar(HUCHA_1), 600).unwrap();
}

/// Al volver al juego, la partida se abre con el índice y el distrito se descarga después.
#[test]
fn una_partida_a_medias_se_carga_solo_con_el_indice() {
    let (mut catalogo, archivo) = prologo_por_partes();
    let mut guardada = Partida::nueva(1);
    let entero = prologo();
    guardada.despachar(&entero, empezar(TAQUILLA), 600).unwrap();
    let combinacion = combinacion_secreta(&guardada);
    guardada
        .despachar(&entero, probar(&combinacion), 600)
        .unwrap();
    guardada.despachar(&entero, empezar(HUCHA_1), 600).unwrap();

    let mut partida = Partida::cargar(&guardada.exportar(), &catalogo)
        .unwrap()
        .partida;
    let vista = partida.vista(&catalogo);
    let VistaCerradura::Ruedas { rueda, reto, .. } = vista.en_juego.unwrap().cerradura else {
        panic!("la hucha tiene ruedas");
    };
    assert_eq!((rueda, reto), (Some(1), None));
    // Contestar sin el reto delante no se puede, y dice qué falta.
    let accion = contestar(&entero, &guardada, true);
    let error = partida
        .despachar(&catalogo, accion.clone(), 600)
        .unwrap_err();
    assert!(matches!(error, ErrorNucleo::SinCargar { .. }));

    catalogo.cargar(archivo).unwrap();
    assert_eq!(partida.vista(&catalogo), guardada.vista(&entero));
    partida.despachar(&catalogo, accion, 600).unwrap();
}

#[test]
fn los_tipos_de_reto_que_faltan_por_corregir_lo_dicen() {
    let (mut catalogo, mut archivo) = prologo_por_partes();
    for reto in &mut archivo.retos {
        reto.cuerpo = Cuerpo::Encargo {
            etapa: "01".into(),
            texto: None,
        };
    }
    catalogo.cargar(archivo).unwrap();
    let mut partida = Partida::nueva(1);
    partida
        .despachar(&catalogo, empezar(TAQUILLA), 600)
        .unwrap();
    let combinacion = combinacion_secreta(&partida);
    partida
        .despachar(&catalogo, probar(&combinacion), 600)
        .unwrap();
    let vista = partida
        .despachar(&catalogo, empezar(HUCHA_1), 600)
        .unwrap()
        .vista;
    let antes = partida.clone();
    let reto = reto_en_juego(&vista).unwrap();
    let error = partida
        .despachar(&catalogo, Accion::NoLoSe { reto }, 600)
        .unwrap_err();
    assert!(matches!(error, ErrorNucleo::NoDisponible(_)));
    assert_eq!(partida, antes);
}
