//! Las escenas de la historia: cuál toca, qué pasa al verlas y las pistas del giro (plan maestro 1.11.4 y
//! 1.11.7).

mod comun;

use comun::ciudad::*;
use nucleo::contenido::*;
use nucleo::*;

fn de(id: &str, cuando: CuandoEscena, pistas: &[u8]) -> Escena {
    let mirar = |pista: &u8| BloqueEscena::Detalle {
        pista: *pista,
        texto: "Se ve de cerca.".into(),
    };
    Escena {
        id: id.into(),
        titulo: format!("La escena {id}"),
        cuando,
        bloques: pistas.iter().map(mirar).collect(),
    }
}

fn antes_de(caja: &str) -> CuandoEscena {
    CuandoEscena::AntesDe {
        caja: CajaId(caja.into()),
    }
}

fn tras(caja: &str) -> CuandoEscena {
    CuandoEscena::Tras {
        caja: CajaId(caja.into()),
    }
}

/// Las escenas de cada distrito, desordenadas a propósito.
fn escenas(distrito: &str) -> Vec<Escena> {
    use CuandoEscena::*;
    match distrito {
        "01-descampado" => vec![
            de("a_despedida", AlTerminar, &[]),
            de("b_presentacion", antes_de("01/fuerte"), &[1]),
            de("c_brindis", tras("01/hucha"), &[]),
            de("d_escondida", Secreta { tras: None }, &[3]),
            de("e_llegada", AlLlegar, &[4]),
        ],
        "02-metro" => vec![de("al_metro", AlLlegar, &[5])],
        "banco" => vec![
            de("a_final", Epilogo, &[]),
            de("b_ultima_caja", antes_de("banco/J"), &[]),
            de("c_dentro", Giro, &[6]),
        ],
        _ => Vec::new(),
    }
}

/// El plan del metro, con la pista 2 en una de sus páginas.
fn plan_con_pista() -> PlanDelJefe {
    let detalle = BloquePlan::Detalle {
        pista: 2,
        texto: "Asoma una quemadura.".into(),
    };
    PlanDelJefe {
        titulo: "El metro".into(),
        minutos: 4,
        libro: Vec::new(),
        etapa: None,
        pantallas: vec![PantallaPlan {
            titulo: "Esta noche".into(),
            bloques: vec![detalle],
        }],
        sin_chuleta: Vec::new(),
    }
}

/// La ciudad con sus escenas y solo los `cargados` primeros distritos.
fn ciudad_con(cargados: usize) -> (Ciudad, Vec<ArchivoDistrito<()>>) {
    let (indice, mut archivos) = ciudad_por_partes(|_| {});
    for archivo in &mut archivos {
        archivo.escenas = escenas(&archivo.distrito);
        archivo.plan = (archivo.distrito == "02-metro").then(plan_con_pista);
    }
    let mut ciudad = Ciudad::nueva(7);
    ciudad.catalogo = Catalogo::nuevo(indice).unwrap();
    let faltan = archivos.split_off(cargados);
    for archivo in archivos {
        ciudad.catalogo.cargar(archivo).unwrap();
    }
    (ciudad, faltan)
}

fn ciudad() -> Ciudad {
    ciudad_con(4).0
}

fn registrar(exploracion: Exploracion) -> Accion {
    Accion::RegistrarExploracion { exploracion }
}

fn escena(id: &str) -> Accion {
    registrar(Exploracion::Escena { escena: id.into() })
}

fn pista(numero: u8) -> Accion {
    registrar(Exploracion::PistaDelGiro { numero })
}

fn pendiente(ciudad: &Ciudad, parada: Parada) -> Option<String> {
    ciudad.parada(parada).escena_pendiente
}

/// Ve lo que esté pendiente en una parada, hasta que no quede nada. Devuelve lo que ha salido.
fn ver_todo(ciudad: &mut Ciudad, parada: Parada) -> Vec<String> {
    let mut vistas = Vec::new();
    while let Some(id) = pendiente(ciudad, parada) {
        ciudad.hacer(escena(&id));
        vistas.push(id);
    }
    vistas
}

// ---------------------------------------------------------------------------------------------
// Cuándo toca cada una
// ---------------------------------------------------------------------------------------------

#[test]
fn cada_escena_sale_sola_una_vez_y_en_su_momento() {
    let mut ciudad = ciudad();
    assert_eq!(ver_todo(&mut ciudad, UNO), ["e_llegada"]);
    // Al metro todavía no se puede ir.
    assert_eq!(pendiente(&ciudad, DOS), None);

    // Primero lo que ya ha pasado y después lo que viene.
    ciudad.abrir("01/hucha");
    assert_eq!(ver_todo(&mut ciudad, UNO), ["c_brindis", "b_presentacion"]);
    ciudad.abrir("01/fuerte");
    ciudad.abrir("01/otra");
    assert_eq!(pendiente(&ciudad, UNO), None);

    ciudad.abrir("01/J");
    assert_eq!(ver_todo(&mut ciudad, UNO), ["a_despedida"]);
    assert_eq!(ver_todo(&mut ciudad, DOS), ["al_metro"]);

    // Repetir la caja no repite la escena.
    ciudad.abrir("01/hucha");
    assert_eq!(pendiente(&ciudad, UNO), None);
}

#[test]
fn si_se_dejan_todas_para_luego_salen_en_el_orden_de_la_historia() {
    let mut ciudad = ciudad();
    for caja in ["01/hucha", "01/fuerte", "01/otra", "01/J"] {
        ciudad.abrir(caja);
        assert_eq!(pendiente(&ciudad, UNO).as_deref(), Some("e_llegada"));
    }
    // La que presentaba una caja ya abierta no sale, pero se puede ver.
    let salen = ["e_llegada", "c_brindis", "a_despedida"];
    assert_eq!(ver_todo(&mut ciudad, UNO), salen);
    ciudad.hacer(escena("b_presentacion"));
}

#[test]
fn el_giro_sale_al_abrir_la_camara_y_el_epilogo_al_terminar() {
    let mut ciudad = ciudad();
    ciudad.terminar(&[1, 2, 6]);
    for caja in ["banco/hucha", "banco/fuerte", "banco/otra"] {
        ciudad.abrir(caja);
        assert_eq!(pendiente(&ciudad, Parada::Banco), None);
    }
    ciudad.abrir("banco/camara");
    // Lo que hay dentro de la cámara, antes que la presentación del reto final.
    let salen = ["c_dentro", "b_ultima_caja"];
    assert_eq!(ver_todo(&mut ciudad, Parada::Banco), salen);
    ciudad.abrir("banco/J");
    assert_eq!(ver_todo(&mut ciudad, Parada::Banco), ["a_final"]);
}

/// Con las mismas respuestas se llega al mismo sitio, se vean o no: ni cierran cajas ni dan nada.
#[test]
fn quien_no_ve_ninguna_escena_juega_igual() {
    let (mut las_ve, mut las_ignora) = (ciudad(), ciudad());
    for caja in ["01/hucha", "01/fuerte", "01/otra", "01/J", "02/hucha"] {
        ver_todo(&mut las_ve, UNO);
        ver_todo(&mut las_ve, DOS);
        las_ve.abrir(caja);
        las_ignora.abrir(caja);
        let (con, sin) = (las_ve.vista(), las_ignora.vista());
        assert_eq!(con.cajas, sin.cajas);
        assert_eq!((con.monedas, con.oficio), (sin.monedas, sin.oficio));
    }
    assert!(las_ignora.parada(UNO).escenas_vistas.is_empty());
}

#[test]
fn las_secretas_no_salen_solas_y_piden_la_parada_abierta() {
    let mut ciudad = ciudad();
    ver_todo(&mut ciudad, UNO);
    assert_eq!(pendiente(&ciudad, UNO), None);
    ciudad.hacer(escena("d_escondida"));
    assert_eq!(
        ciudad.parada(UNO).escenas_vistas,
        ["e_llegada", "d_escondida"]
    );

    let (indice, mut archivos) = ciudad_por_partes(|_| {});
    archivos[1].escenas = vec![de("en_el_tunel", CuandoEscena::Secreta { tras: None }, &[])];
    ciudad.catalogo = Catalogo::nuevo(indice).unwrap();
    ciudad.catalogo.cargar(archivos.swap_remove(1)).unwrap();
    let error = ciudad.error(escena("en_el_tunel"));
    assert_eq!(error.to_string(), "Esa escena todavía no toca.");
    ciudad.terminar(&[1]);
    ciudad.hacer(escena("en_el_tunel"));
}

/// Una secreta puede esperar a que se abra una caja. Hasta que se ve, la ficha del distrito dice que está ahí.
#[test]
fn una_escena_secreta_se_encuentra_despues_de_su_caja() {
    let mut ciudad = ciudad();
    let (indice, mut archivos) = ciudad_por_partes(|_| {});
    let cuando = CuandoEscena::Secreta {
        tras: Some(CajaId("01/hucha".into())),
    };
    archivos[0].escenas = vec![de("a_solas", cuando, &[])];
    ciudad.catalogo = Catalogo::nuevo(indice).unwrap();
    ciudad.catalogo.cargar(archivos.swap_remove(0)).unwrap();
    assert_eq!(ciudad.parada(UNO).escena_escondida, None);
    let error = ciudad.error(escena("a_solas"));
    assert_eq!(error.to_string(), "Esa escena todavía no toca.");

    ciudad.terminar(&[1]);
    assert_eq!(pendiente(&ciudad, UNO), None);
    let escondida = ciudad.parada(UNO).escena_escondida;
    assert_eq!(escondida.as_deref(), Some("a_solas"));
    ciudad.hacer(escena("a_solas"));
    assert_eq!(ciudad.parada(UNO).escena_escondida, None);
}

/// Una secreta de cualquier distrito puede esperar al final de la historia.
#[test]
fn una_escena_secreta_puede_esperar_al_final() {
    let mut ciudad = ciudad();
    let (indice, mut archivos) = ciudad_por_partes(|_| {});
    archivos[0].escenas = vec![de("dos_tazas", CuandoEscena::SecretaTrasElFinal, &[])];
    ciudad.catalogo = Catalogo::nuevo(indice).unwrap();
    for archivo in archivos {
        ciudad.catalogo.cargar(archivo).unwrap();
    }
    ciudad.terminar(&[1, 2, 6]);
    assert_eq!(ciudad.parada(UNO).escena_escondida, None);
    let error = ciudad.error(escena("dos_tazas"));
    assert_eq!(error.to_string(), "Esa escena todavía no toca.");

    for caja in ["hucha", "fuerte", "otra", "camara", "J"] {
        ciudad.abrir(&format!("banco/{caja}"));
    }
    assert_eq!(pendiente(&ciudad, UNO), None);
    let escondida = ciudad.parada(UNO).escena_escondida;
    assert_eq!(escondida.as_deref(), Some("dos_tazas"));
    ciudad.hacer(escena("dos_tazas"));
}

/// Nunca hace falta descargar otro distrito para saber qué toca.
#[test]
fn solo_se_sabe_de_los_distritos_cargados() {
    let (mut ciudad, faltan) = ciudad_con(1);
    ciudad.terminar(&[1]);
    assert_eq!(pendiente(&ciudad, DOS), None);
    let sin_cargar = ciudad.error(escena("al_metro"));
    assert_eq!(
        sin_cargar.to_string(),
        "No hay ninguna escena «al_metro» en los distritos cargados"
    );
    for archivo in faltan {
        ciudad.catalogo.cargar(archivo).unwrap();
    }
    assert_eq!(pendiente(&ciudad, DOS).as_deref(), Some("al_metro"));
}

// ---------------------------------------------------------------------------------------------
// Verlas
// ---------------------------------------------------------------------------------------------

#[test]
fn una_escena_se_apunta_una_vez_y_la_que_no_toca_no() {
    let mut ciudad = ciudad();
    for (id, mensaje) in [
        ("no_existe", "No hay ninguna escena «no_existe»"),
        ("b_presentacion", "todavía no toca"),
        ("c_brindis", "todavía no toca"),
        ("a_despedida", "todavía no toca"),
        ("al_metro", "todavía no toca"),
        ("c_dentro", "todavía no toca"),
        ("a_final", "todavía no toca"),
    ] {
        let error = ciudad.error(escena(id)).to_string();
        assert!(error.contains(mensaje), "{id}: {error}");
    }

    let ver = |ciudad: &mut Ciudad| {
        let accion = escena("e_llegada");
        let hecho = ciudad.partida.despachar(&ciudad.catalogo, accion, 9_999);
        let hecho = hecho.unwrap();
        assert!(hecho.eventos.is_empty(), "{:?}", hecho.eventos);
        (hecho.guardar, hecho.vista.monedas)
    };
    assert_eq!(ver(&mut ciudad), (true, 60));
    assert_eq!(
        ver(&mut ciudad),
        (false, 60),
        "volver a verla no cambia nada"
    );
    assert_eq!(ciudad.parada(UNO).escenas_vistas, ["e_llegada"]);
}

fn una_insignia(id: &str, condicion: &str) -> String {
    format!(
        r#"{{"version": 1, "cosmeticos": [], "logros": [{{"id": "{id}", "nombre": "Una",
             "descripcion": "Una", "categoria": "secretos", "metal": "pan_de_oro",
             "condiciones": [{condicion}]}}]}}"#
    )
}

#[test]
fn hay_insignias_por_ver_una_escena() {
    let mut ciudad = ciudad();
    let condicion = r#"{"de": "escenas_vistas", "con": "d_escondida", "al_menos": 1}"#;
    let coleccion = una_insignia("curiosear", condicion);
    ciudad.catalogo.cargar_coleccion(&coleccion).unwrap();
    assert!(ciudad.hacer(escena("e_llegada")).is_empty());
    let eventos = ciudad.hacer(escena("d_escondida"));
    assert!(hay!(eventos, Evento::InsigniaConseguida { .. }));
    assert!(ciudad.hacer(escena("d_escondida")).is_empty());
}

// ---------------------------------------------------------------------------------------------
// Las pistas del giro
// ---------------------------------------------------------------------------------------------

#[test]
fn una_pista_solo_se_mira_donde_esta() {
    let mut ciudad = ciudad();
    let no_se_ve = |ciudad: &mut Ciudad, numero| {
        let error = ciudad.error(pista(numero)).to_string();
        assert!(
            error.contains("todavía no está a la vista"),
            "{numero}: {error}"
        );
    };
    for numero in [0, 7] {
        let error = ciudad.error(pista(numero)).to_string();
        assert_eq!(error, "Las pistas del giro son 6.");
    }
    // La de la escena que está saliendo, sí. Las demás, todavía no.
    ciudad.hacer(pista(4));
    for numero in [1, 2, 3, 5, 6] {
        no_se_ve(&mut ciudad, numero);
    }
    // Una secreta hay que encontrarla primero.
    ver_todo(&mut ciudad, UNO);
    no_se_ve(&mut ciudad, 3);
    ciudad.hacer(escena("d_escondida"));
    ciudad.hacer(pista(3));
    // La de una escena ya vista se puede mirar al volver a verla.
    ciudad.hacer(pista(4));
    // Y la del plan del Jefe, al abrirse su parada.
    ciudad.terminar(&[1]);
    ciudad.hacer(pista(2));
}

/// «Leer el plano»: las 6 pistas, antes del final.
#[test]
fn las_seis_pistas_dan_su_insignia_solo_antes_del_final() {
    let condicion = r#"{"de": "pistas_giro_antes_del_final", "al_menos": 6}"#;
    let coleccion = una_insignia("leer_el_plano", condicion);
    let con_cinco = || {
        let mut ciudad = ciudad();
        ciudad.catalogo.cargar_coleccion(&coleccion).unwrap();
        ciudad.terminar(&[1, 2, 6]);
        for id in ["b_presentacion", "d_escondida", "e_llegada", "al_metro"] {
            ciudad.hacer(escena(id));
        }
        for numero in 1..=5 {
            assert!(ciudad.hacer(pista(numero)).is_empty());
            // La misma otra vez no cuenta dos.
            assert!(ciudad.hacer(pista(numero)).is_empty());
        }
        for caja in ["banco/hucha", "banco/fuerte", "banco/otra", "banco/camara"] {
            ciudad.abrir(caja);
        }
        ciudad
    };
    let mut a_tiempo = con_cinco();
    let eventos = a_tiempo.hacer(pista(6));
    assert!(hay!(eventos, Evento::InsigniaConseguida { .. }));

    let mut tarde = con_cinco();
    tarde.abrir("banco/J");
    assert!(tarde.hacer(pista(6)).is_empty());
}

// ---------------------------------------------------------------------------------------------
// Partidas guardadas
// ---------------------------------------------------------------------------------------------

/// Lo que se ha visto ya tenía su sitio en la partida guardada: su forma no cambia, y una de antes de que
/// hubiera escenas se abre y las va encontrando.
#[test]
fn una_partida_de_antes_de_las_escenas_se_abre_y_las_encuentra() {
    let mut ciudad = ciudad();
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/pruebas/partidas/v1.json");
    let guardada = std::fs::read_to_string(ruta).expect("falta pruebas/partidas/v1.json");
    let cargada = Partida::cargar(&guardada, &ciudad.catalogo).unwrap();
    assert!(!cargada.migrada && cargada.apartadas.is_empty());
    ciudad.partida = cargada.partida;
    ciudad.pasar_dias(10);

    // El descampado ya estaba terminado.
    assert!(ciudad.parada(UNO).escenas_vistas.is_empty());
    let salen = ["e_llegada", "c_brindis", "a_despedida"];
    assert_eq!(ver_todo(&mut ciudad, UNO), salen);
    assert_eq!(ver_todo(&mut ciudad, DOS), ["al_metro"]);

    // Y no se olvidan al cerrar el juego.
    let otra_vez = Partida::cargar(&ciudad.partida.exportar(), &ciudad.catalogo).unwrap();
    assert_eq!(otra_vez.partida, ciudad.partida);
    ciudad.partida = otra_vez.partida;
    assert_eq!(ciudad.parada(UNO).escenas_vistas, salen);
}

/// Antes se apuntaba cualquier nombre sin mirarlo: lo apuntado se respeta.
#[test]
fn una_escena_apuntada_que_ya_no_existe_no_estorba() {
    let mut ciudad = ciudad();
    ciudad.hacer(Accion::Entrar);
    ciudad.retocar(|json| {
        json["cuentas"]["listas"]["escenas_vistas"] = serde_json::json!(["cafe_montero"]);
    });
    assert!(ciudad.parada(UNO).escenas_vistas.is_empty());
    assert!(ciudad.hacer(escena("cafe_montero")).is_empty());
}
