//! Los minijuegos: que cada jugada dice lo mismo que `rustc`, y que se resuelven como toca.

mod comun;

use std::path::Path;

use comun::{Azar, rustc, rustc_dice};
use memoria::minijuegos::{Juego, PiezaDeJuego};
use memoria::{
    Jugada, Minijuego, Veredicto, VistaMinijuego, leer_minijuego, muestra, validar_minijuego,
};

fn minijuego(id: &str) -> Minijuego {
    let ruta = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/minijuegos/{id}.toml"));
    let texto = std::fs::read_to_string(&ruta).expect("el minijuego");
    let minijuego = leer_minijuego(&texto).unwrap_or_else(|e| panic!("{id}: {e}"));
    assert_eq!(minijuego.id, id);
    minijuego
}

fn todos() -> [Minijuego; 4] {
    [
        "M1-carga-del-furgon",
        "M2-plano-del-archivo",
        "M3-puertas-del-casino",
        "M4-noche-en-la-torre",
    ]
    .map(minijuego)
}

fn ver(minijuego: &Minijuego, jugada: &[u8]) -> VistaMinijuego {
    // Un 0 es una pieza sin colocar, menos en el furgón, donde es el mostrador.
    let furgon = matches!(minijuego.juego, Juego::Furgon { .. });
    let jugada: Jugada = jugada
        .iter()
        .map(|&n| (furgon || n > 0).then_some(n))
        .collect();
    minijuego.ver(&jugada).unwrap_or_else(|e| panic!("{e}"))
}

fn malas(vista: &VistaMinijuego) -> Vec<&str> {
    let malas = vista.piezas.iter().filter(|p| p.mal);
    malas.map(|p| p.nombre.as_str()).collect()
}

#[test]
fn los_de_ejemplo_tienen_solucion() {
    for minijuego in todos() {
        assert_eq!(
            validar_minijuego(&minijuego),
            Vec::<String>::new(),
            "{}",
            minijuego.id
        );
    }
}

#[test]
fn el_furgon() {
    let m = minijuego("M1-carga-del-furgon");
    let vista = m.ver(&m.inicio()).unwrap();
    assert_eq!(vista.pega.as_deref(), Some("Quedan 5 piezas sin colocar."));
    let vista = ver(&m, &[0, 1, 1, 1, 0]);
    assert_eq!(malas(&vista), ["la llave de `mote`"]);
    assert_eq!(
        vista.anuncio,
        "la llave de `mote`: la llave ocupa 24 bytes, siempre los mismos: va en el mostrador. Lo de la consigna es lo que abre."
    );
    let vista = ver(&m, &[0, 0, 0, 1, 1]);
    assert_eq!(
        vista.anuncio,
        "las letras de `mote`: un texto puede crecer, así que va a la consigna. la fila `turnos`: ocupa 3 bytes, siempre los mismos: va en el mostrador."
    );
    let vista = ver(&m, &[0, 0, 1, 1, 0]);
    assert!(vista.resuelto, "{vista:?}");
    assert_eq!(vista.anuncio, "Todo cuadra: el programa compila.");
    assert_eq!(vista.explicacion, Some(m.explicacion));
}

#[test]
fn el_reparto() {
    let m = minijuego("M2-plano-del-archivo");
    // `cambio` empieza cuando `vistazo` todavía se usa.
    let vista = ver(&m, &[1, 0, 2, 0, 0]);
    let error = vista.error.as_ref().expect("se solapan");
    assert_eq!(error.codigo, "E0502");
    assert_eq!(
        malas(&vista),
        [
            "pase de visita `vistazo` sobre `plano`",
            "pase de obra `cambio` sobre `plano`"
        ]
    );
    assert_eq!(vista.piezas[2].donde, "en los huecos 2 a 3");
    assert_eq!(vista.pega.as_deref(), Some("Quedan 3 piezas sin colocar."));
    // Dos de obra a la vez.
    let vista = ver(&m, &[1, 0, 3, 4, 0]);
    assert_eq!(vista.error.unwrap().codigo, "E0499");
    // Las visitas, juntas; la obra, a solas; y `sello` es otra cosa.
    let vista = ver(&m, &[1, 1, 3, 5, 2]);
    assert!(vista.resuelto, "{vista:?}");
}

#[test]
fn las_puertas() {
    let m = minijuego("M3-puertas-del-casino");
    let vista = ver(&m, &[1, 2, 3, 0]);
    assert_eq!(vista.error.unwrap().codigo, "E0004");
    // La puerta `_`, la primera: se lleva todas las fichas.
    let vista = ver(&m, &[2, 3, 4, 1]);
    assert_eq!(
        vista.pega.as_deref(),
        Some("`Ficha::Roja(7)` cae por la puerta `_` y da 0: tenía que dar 100.")
    );
    let vista = ver(&m, &[2, 1, 3, 4]);
    assert_eq!(malas(&vista), ["puerta `Ficha::Roja(_)`, da 10"]);
    assert!(ver(&m, &[1, 3, 2, 4]).resuelto);
    // Una puerta que no se abre nunca no quita la razón a las fichas, pero sobra.
    let mut m = m;
    if let Juego::Puertas { puertas, .. } = &mut m.juego {
        let mut otra = puertas[2].clone();
        otra.da = 9;
        puertas.push(otra);
    }
    let vista = ver(&m, &[1, 2, 3, 5, 4]);
    assert_eq!(
        vista.pega.as_deref(),
        Some(
            "La puerta `Ficha::Verde` no se abre nunca: las de antes ya se llevan todas sus fichas."
        )
    );
}

#[test]
fn la_guardia() {
    let m = minijuego("M4-noche-en-la-torre");
    let vista = m.ver(&m.inicio()).unwrap();
    assert_eq!(
        vista.pega.as_deref(),
        Some("A la hora 2 no hay nadie de guardia.")
    );
    // `farola` se va a las 3.
    let vista = ver(&m, &[4, 6, 4]);
    let error = vista.error.as_ref().expect("dura más que su dueño");
    assert_eq!(error.codigo, "E0597");
    assert_eq!(malas(&vista), ["pase `primera` sobre `farola`"]);
    assert!(ver(&m, &[2, 6, 5]).resuelto);
}

/// Lo que se manda a la web al abrir uno no puede decir cómo se resuelve.
#[test]
fn la_ficha_no_lleva_la_solucion() {
    for m in todos() {
        let ficha = serde_json::to_string(&m.ficha().unwrap()).unwrap();
        assert!(
            !ficha.contains("dentro") && !ficha.contains(&m.explicacion),
            "{ficha}"
        );
        // Y el minijuego viaja en el JSON del distrito sin perder nada.
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(json::leer::<Minijuego>(&json).unwrap(), m);
        assert_eq!(serde_json::from_str::<Minijuego>(&json).unwrap(), m);
    }
}

/// `xtask` compila con `rustc` una jugada de cada clase.
#[test]
fn la_muestra() {
    let codigos = |m: &Minijuego| -> Vec<String> {
        let de = |v: VistaMinijuego| v.error.map_or("compila".into(), |e| e.codigo);
        muestra(m).into_iter().map(de).collect()
    };
    let [furgon, reparto, puertas, guardia] = todos();
    assert_eq!(codigos(&furgon), ["compila"]);
    assert_eq!(codigos(&reparto), ["E0502", "E0499", "compila"]);
    assert_eq!(codigos(&puertas), ["compila", "E0004"]);
    assert_eq!(codigos(&guardia), ["E0597", "compila"]);
}

#[test]
fn las_jugadas_imposibles() {
    let m = minijuego("M2-plano-del-archivo");
    for (jugada, dice) in [
        (vec![Some(1)], "hay 5 piezas y la jugada coloca 1"),
        (
            vec![Some(2), None, None, None, None],
            "ahí no cabe pase de visita `vistazo`",
        ),
        (
            vec![Some(1), Some(6), None, None, None],
            "ahí no cabe pase de visita `repaso`",
        ),
    ] {
        let error = m.ver(&jugada).unwrap_err();
        assert!(error.contains(dice), "{error}");
    }
}

#[test]
fn los_mal_escritos_se_rechazan() {
    let cambiado = |id: &str, cambio: fn(&mut Minijuego)| {
        let mut m = minijuego(id);
        cambio(&mut m);
        validar_minijuego(&m).join("\n")
    };
    let sin_sitio = cambiado("M2-plano-del-archivo", |m| {
        if let Juego::Reparto { huecos, .. } = &mut m.juego {
            *huecos = 4;
        }
    });
    assert_eq!(sin_sitio, "no tiene solución");
    let cruzados = cambiado("M4-noche-en-la-torre", |m| {
        if let Juego::Guardia { duenos, .. } = &mut m.juego {
            duenos[0].desde = 2;
            duenos[2].desde = 3;
        }
    });
    assert!(cruzados.contains("se cruzan"), "{cruzados}");
    let regalado = cambiado("M4-noche-en-la-torre", |m| {
        if let Juego::Guardia { cubrir, .. } = &mut m.juego {
            *cubrir = (3, 4);
        }
    });
    assert_eq!(regalado, "empieza ya resuelto");
    let otro_id = cambiado("M1-carga-del-furgon", |m| m.id = "M2-furgon".into());
    assert!(otro_id.contains("tiene que ser M1-"), "{otro_id}");
    let suelto = cambiado("M3-puertas-del-casino", |m| {
        if let Juego::Puertas { puertas, .. } = &mut m.juego {
            puertas[0].patron = "Ficha::(".into();
        }
    });
    assert!(!suelto.is_empty());
}

/// Lo que se ve de cada jugada es lo que diría `rustc` de ese programa.
#[test]
fn cada_jugada_dice_lo_mismo_que_rustc() {
    let Some(rustc) = rustc() else { return };
    let mut azar = Azar::nuevo(20);
    let mut jugadas: Vec<(String, VistaMinijuego)> = Vec::new();
    for m in todos() {
        let inicio = m.ver(&m.inicio()).unwrap();
        for _ in 0..30 {
            let jugada = al_azar(&m, &inicio.piezas, &mut azar);
            let vista = m.ver(&jugada).unwrap_or_else(|e| panic!("{e}"));
            if jugadas.iter().all(|(_, v)| v.codigo != vista.codigo) {
                jugadas.push((m.id.clone(), vista));
            }
        }
    }
    let con_error = jugadas.iter().filter(|(_, v)| v.error.is_some()).count();
    assert!(
        jugadas.len() > 60 && con_error > 20,
        "{} y {con_error}",
        jugadas.len()
    );
    let partes = jugadas.len().div_ceil(4);
    let fallos: Vec<String> = std::thread::scope(|s| {
        let tareas: Vec<_> = jugadas
            .chunks(partes)
            .map(|parte| {
                let rustc = &rustc;
                s.spawn(move || {
                    parte
                        .iter()
                        .filter_map(|(id, v)| comparar(rustc, id, v))
                        .collect()
                })
            })
            .collect();
        let juntas = tareas.into_iter().map(|t| t.join().expect("sin pánicos"));
        juntas.collect::<Vec<Vec<String>>>().concat()
    });
    assert!(fallos.is_empty(), "{}", fallos.join("\n\n"));
}

fn al_azar(m: &Minijuego, piezas: &[PiezaDeJuego], azar: &mut Azar) -> Jugada {
    if let Juego::Puertas { .. } = m.juego {
        // Unas cuantas puertas, en fila.
        let mut jugada = vec![None; piezas.len()];
        for puesto in 1..=azar.hasta(piezas.len() as u64 + 1) as u8 {
            let libres: Vec<usize> = (0..piezas.len()).filter(|&n| jugada[n].is_none()).collect();
            jugada[libres[azar.hasta(libres.len() as u64) as usize]] = Some(puesto);
        }
        return jugada;
    }
    let sitio = |p: &PiezaDeJuego| match p.sitios.len() as u64 {
        0 => p.puesta,
        n => Some(p.sitios[azar.hasta(n) as usize]),
    };
    piezas.iter().map(sitio).collect()
}

fn comparar(rustc: &taller::Rustc, id: &str, vista: &VistaMinijuego) -> Option<String> {
    let real = rustc_dice(rustc, &vista.codigo);
    let igual = match (&vista.error, &real) {
        (None, Veredicto::Compila) => true,
        // Una jugada puede tener varios errores; el motor enseña uno, que tiene que ser de verdad.
        (Some(e), Veredicto::NoCompila(errores)) => errores.iter().any(|r| {
            r.codigo == e.codigo && r.linea == e.linea && r.relacionadas == e.relacionadas
        }),
        _ => false,
    };
    let dice = vista.error.as_ref();
    (!igual).then(|| {
        format!(
            "{id}\n{}\nmotor: {dice:?}\nrustc: {}",
            vista.codigo,
            real.describir()
        )
    })
}
