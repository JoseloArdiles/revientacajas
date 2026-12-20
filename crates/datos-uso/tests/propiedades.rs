//! Prueba de propiedades de `datos-uso` (plan 6.11.6, «La garantía sin texto libre», y A17 punto 4):
//! 10 000 lotes válidos al azar se serializan y ninguna cadena queda fuera de su forma; uno con un
//! campo inventado o con texto libre en un id se rechaza.
//!
//! Las formas se comprueban con las expresiones regulares del plan (6.6.2), no con las funciones
//! escritas a mano del *crate*: así la prueba no depende de lo que prueba.

use datos_uso::hechos::*;
use datos_uso::ids::*;
use datos_uso::valores::*;
use datos_uso::{CONSENTIMIENTO, ESQUEMA, ErrorLote, Lote, MAX_BYTES};
use proptest::prelude::*;
use proptest::string::string_regex;
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::LazyLock;

const CASOS: u32 = 10_000;
/// Las otras dos propiedades, con menos casos: cada caso ya toca un campo al azar de un lote al azar.
const CASOS_RECHAZO: u32 = 1_000;

/// La marca de A17, con mayúsculas y un espacio. Ojo: `zz-marca-unica`, la del plan, tiene la forma
/// de un id de malentendido (`^[a-z0-9]+(-[a-z0-9]+)*$`) y pasaría la validación en ese campo.
const MARCA: &str = "ZZ marca única";

// Las expresiones del plan (6.6.2 y catálogo de hechos de 6.11.6).
const RE_SESION: &str = "^[0-9a-f]{32}$";
const RE_RETO: &str = r"^R[0-9]{2}\.[0-9]{1,3}[a-z]?$";
const RE_CAJA: &str = r"^(J[0-9]{2}m?|([0-9]{2}-[a-z0-9-]+|banco-central)/[a-z0-9]+(-[a-z0-9]+)*)$";
const RE_LAMINA: &str = r"^L[0-9]{2}$";
const RE_PANTALLA: &str = r"^P[0-9]{2}$";
const RE_ERROR: &str = r"^P28-[0-9]{1,2}$";
const RE_MALENTENDIDO: &str = "^[a-z0-9]+(-[a-z0-9]+)*$";
const RE_VERSION: &str = r"^[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}(-pre\.[0-9]{1,3})?$";
const RE_CONTENIDO: &str =
    r"^([0-9a-f]{7,16}|[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}(-pre\.[0-9]{1,3})?)$";

/// Para generar, las mismas formas con las repeticiones acotadas (si no, casi todo pasaría de la
/// longitud máxima). Para comprobar se usan las de arriba, sin acotar.
const GEN_CAJA: &str =
    r"^(J[0-9]{2}m?|([0-9]{2}-[a-z0-9-]{1,16}|banco-central)/[a-z0-9]{1,8}(-[a-z0-9]{1,8}){0,3})$";
const GEN_MALENTENDIDO: &str = "^[a-z0-9]{1,8}(-[a-z0-9]{1,8}){0,4}$";

fn generar(expresion: &str, maximo: usize) -> impl Strategy<Value = String> {
    string_regex(&expresion[1..expresion.len() - 1])
        .unwrap()
        .prop_filter("longitud máxima", move |s| s.len() <= maximo)
}

fn id<T: 'static + std::fmt::Debug>(
    expresion: &'static str,
    maximo: usize,
    nuevo: fn(&str) -> Result<T, FormaIncorrecta>,
) -> impl Strategy<Value = T> {
    generar(expresion, maximo).prop_map(move |s| nuevo(&s).expect("el plan y el crate coinciden"))
}

fn de<T: Copy + std::fmt::Debug + 'static>(todos: &'static [T]) -> impl Strategy<Value = T> {
    proptest::sample::select(todos)
}

fn acotado<const MIN: u16, const MAX: u16>() -> impl Strategy<Value = Acotado<MIN, MAX>> {
    (MIN..=MAX).prop_map(|v| Acotado::nuevo(v).unwrap())
}

fn redondeado<const PASO: u32, const TOPE: u32>() -> impl Strategy<Value = Redondeado<PASO, TOPE>> {
    (0..=TOPE / PASO).prop_map(|k| Redondeado::try_from(k * PASO).unwrap())
}

fn caja() -> impl Strategy<Value = IdCaja> {
    id(GEN_CAJA, IdCaja::MAXIMO, IdCaja::nuevo)
}

fn inicio() -> impl Strategy<Value = Inicio> {
    (
        (
            de(Pantalla::TODOS),
            de(Dificultad::TODOS),
            any::<bool>(),
            de(OfrecerPista::TODOS),
            any::<bool>(),
        ),
        (
            de(Porques::TODOS),
            any::<bool>(),
            de(TramoDistritos::TODOS),
            de(Antiguedad::TODOS),
        ),
        (de(Ausencia::TODOS), de(Noches::TODOS)),
    )
        .prop_map(
            |(
                (pantalla, dificultad, ajuste_automatico, ofrecer_pista, preguntar_seguridad),
                (porques, prologo_terminado, distritos_terminados, antiguedad),
                (ausencia, noches),
            )| Inicio {
                pantalla,
                dificultad,
                ajuste_automatico,
                ofrecer_pista,
                preguntar_seguridad,
                porques,
                prologo_terminado,
                distritos_terminados,
                antiguedad,
                ausencia,
                noches,
            },
        )
}

fn rueda() -> impl Strategy<Value = Rueda> {
    (
        (
            id(RE_RETO, IdReto::MAXIMO, IdReto::nuevo),
            acotado::<1, 999>(),
            de(TipoReto::TODOS),
            de(Nivel::TODOS),
            caja(),
        ),
        (
            acotado::<1, 50>(),
            acotado::<1, 50>(),
            any::<bool>(),
            acotado::<1, 9>(),
            any::<bool>(),
            de(VistoHace::TODOS),
        ),
        (
            de(ResultadoRueda::TODOS),
            proptest::option::of(
                proptest::collection::vec(0u8..=63, 0..=16)
                    .prop_map(|v| Eleccion::nueva(v).unwrap()),
            ),
            proptest::option::of(id(
                GEN_MALENTENDIDO,
                IdMalentendido::MAXIMO,
                IdMalentendido::nuevo,
            )),
            proptest::option::of(de(ResultadoPorque::TODOS)),
            proptest::option::of(de(Seguridad::TODOS)),
        ),
        (
            acotado::<0, 3>(),
            any::<bool>(),
            any::<bool>(),
            any::<bool>(),
            proptest::option::of(de(ModoRespuesta::TODOS)),
        ),
        (
            redondeado::<5, 900>(),
            any::<bool>(),
            proptest::option::of(acotado::<0, 5>()),
            proptest::option::of(de(Intervalo::TODOS)),
        ),
    )
        .prop_map(
            |(
                (reto, revision, tipo_reto, nivel, caja),
                (a, b, intercalada, vez, vuelve, visto_hace),
                (resultado, eleccion, malentendido, porque, seguridad),
                (pista, estetoscopio_gratis, silenciador, lamina_antes, modo_respuesta),
                (tiempo_s, tanteo, leitner, intervalo),
            )| Rueda {
                reto,
                revision,
                tipo_reto,
                nivel,
                caja,
                posicion: a.min(b),
                total: a.max(b),
                intercalada,
                vez,
                vuelve,
                visto_hace,
                resultado,
                eleccion,
                malentendido,
                porque,
                seguridad,
                pista,
                estetoscopio_gratis,
                silenciador,
                lamina_antes,
                modo_respuesta,
                tiempo_s,
                tanteo,
                leitner,
                intervalo,
            },
        )
}

/// Un hecho cualquiera, en la posición `n` (la explicación apunta a un `n` anterior).
fn hecho(n: u32) -> impl Strategy<Value = Hecho> {
    let explicacion = (
        1..n.max(2),
        proptest::option::of(de(Ficha::TODOS)),
        redondeado::<5, 600>(),
        proptest::option::of(id(RE_LAMINA, IdLamina::MAXIMO, IdLamina::nuevo)),
        acotado::<0, 50>(),
        acotado::<0, 50>(),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(
            |(rueda, ficha, ficha_s, lamina, a, b, mensaje_original, inspectora)| {
                Hecho::Explicacion(Explicacion {
                    rueda,
                    ficha,
                    ficha_s,
                    lamina,
                    pasos_vistos: a.min(b),
                    pasos_total: a.max(b),
                    mensaje_original,
                    inspectora,
                })
            },
        );
    let caja_termina = (
        caja(),
        any::<bool>(),
        0u16..=50,
        1u16..=50,
        acotado::<0, 3>(),
        0u16..=50,
        de(TramoBotin::TODOS),
        any::<bool>(),
        redondeado::<5, 7200>(),
    )
        .prop_map(
            |(
                caja,
                abierta,
                alineadas,
                total,
                alarmas,
                con_pista,
                botin,
                marcha_baja,
                tiempo_s,
            )| {
                Hecho::CajaTermina(CajaTermina {
                    caja,
                    abierta,
                    alineadas: Acotado::nuevo(alineadas.min(total)).unwrap(),
                    total: Acotado::nuevo(total).unwrap(),
                    alarmas,
                    ruedas_con_pista: Acotado::nuevo(con_pista.min(total)).unwrap(),
                    botin,
                    marcha_baja,
                    tiempo_s,
                })
            },
        );
    let base = prop_oneof![
        3 => rueda().prop_map(Hecho::Rueda),
        1 => inicio().prop_map(Hecho::Inicio),
        1 => (caja(), de(Aspecto::TODOS), de(Contexto::TODOS), any::<bool>())
            .prop_map(|(caja, aspecto, contexto, repetida)| Hecho::CajaEmpieza(CajaEmpieza { caja, aspecto, contexto, repetida })),
        1 => (caja(), acotado::<1, 3>(), any::<bool>(), any::<bool>())
            .prop_map(|(caja, piloto, general, silenciador)| Hecho::Alarma(Alarma { caja, piloto, general, silenciador })),
        1 => caja_termina,
        1 => (id(RE_ERROR, IdErrorSistema::MAXIMO, IdErrorSistema::nuevo), id(RE_PANTALLA, IdPantalla::MAXIMO, IdPantalla::nuevo))
            .prop_map(|(error, pantalla)| Hecho::Error(ErrorSistema { error, pantalla })),
        1 => redondeado::<250, 30_000>().prop_map(|primera_pantalla_ms| Hecho::Arranque(Arranque { primera_pantalla_ms })),
    ];
    if n > 1 {
        prop_oneof![6 => base, 2 => explicacion].boxed()
    } else {
        base.boxed()
    }
}

fn lote() -> impl Strategy<Value = Lote> {
    // Los `n`: un primero de 1 a 9000 y saltos de 1 a 3, de 1 a 100 hechos.
    (1u32..=9000, proptest::collection::vec(1u32..=3, 1..=100))
        .prop_map(|(primero, saltos)| {
            let mut n = primero;
            saltos
                .iter()
                .map(|s| {
                    let actual = n;
                    n += s;
                    actual
                })
                .collect::<Vec<u32>>()
        })
        .prop_flat_map(|ns| {
            let hechos: Vec<_> = ns
                .iter()
                .map(|&n| (Just(n), redondeado::<10, 43_200>(), hecho(n)))
                .collect();
            (
                hechos,
                id(RE_SESION, NumeroSesion::MAXIMO, NumeroSesion::nuevo),
                1u16..=300,
                de(Plataforma::TODOS),
                id(RE_VERSION, VersionJuego::MAXIMO, VersionJuego::nuevo),
                id(
                    RE_CONTENIDO,
                    VersionContenido::MAXIMO,
                    VersionContenido::nuevo,
                ),
            )
        })
        .prop_map(
            |(hechos, sesion, lote, plataforma, juego, contenido)| Lote {
                esquema: ESQUEMA,
                consentimiento: CONSENTIMIENTO,
                sesion,
                lote,
                plataforma,
                juego,
                contenido,
                hechos: hechos
                    .into_iter()
                    .map(|(n, t, hecho)| HechoEnSesion { n, t, hecho })
                    .collect(),
            },
        )
}

/// La forma que debe tener cada cadena según la clave que la lleva. `None`: una clave que no debe
/// llevar nunca una cadena.
fn forma_de(clave: &str) -> Option<&'static Regex> {
    static FORMAS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
        fn cerrada<T: Copy>(todos: &[T], texto: fn(T) -> &'static str) -> String {
            let valores: Vec<String> = todos.iter().map(|v| regex::escape(texto(*v))).collect();
            format!("^({})$", valores.join("|"))
        }
        let tipos = "^(inicio|caja_empieza|rueda|explicacion|alarma|caja_termina|error|arranque)$"
            .to_owned();
        vec![
            ("sesion", RE_SESION.to_owned()),
            ("juego", RE_VERSION.to_owned()),
            ("contenido", RE_CONTENIDO.to_owned()),
            (
                "plataforma",
                cerrada(Plataforma::TODOS, Plataforma::como_str),
            ),
            ("tipo", tipos),
            ("reto", RE_RETO.to_owned()),
            ("caja", RE_CAJA.to_owned()),
            ("lamina", RE_LAMINA.to_owned()),
            (
                "pantalla",
                format!(
                    "{}|{}",
                    RE_PANTALLA,
                    cerrada(Pantalla::TODOS, Pantalla::como_str)
                ),
            ),
            ("error", RE_ERROR.to_owned()),
            ("malentendido", RE_MALENTENDIDO.to_owned()),
            (
                "dificultad",
                cerrada(Dificultad::TODOS, Dificultad::como_str),
            ),
            (
                "ofrecer_pista",
                cerrada(OfrecerPista::TODOS, OfrecerPista::como_str),
            ),
            ("porques", cerrada(Porques::TODOS, Porques::como_str)),
            (
                "distritos_terminados",
                cerrada(TramoDistritos::TODOS, TramoDistritos::como_str),
            ),
            (
                "antiguedad",
                cerrada(Antiguedad::TODOS, Antiguedad::como_str),
            ),
            ("ausencia", cerrada(Ausencia::TODOS, Ausencia::como_str)),
            ("noches", cerrada(Noches::TODOS, Noches::como_str)),
            ("aspecto", cerrada(Aspecto::TODOS, Aspecto::como_str)),
            ("contexto", cerrada(Contexto::TODOS, Contexto::como_str)),
            ("tipo_reto", cerrada(TipoReto::TODOS, TipoReto::como_str)),
            ("nivel", cerrada(Nivel::TODOS, Nivel::como_str)),
            ("visto_hace", cerrada(VistoHace::TODOS, VistoHace::como_str)),
            (
                "resultado",
                cerrada(ResultadoRueda::TODOS, ResultadoRueda::como_str),
            ),
            (
                "porque",
                cerrada(ResultadoPorque::TODOS, ResultadoPorque::como_str),
            ),
            ("seguridad", cerrada(Seguridad::TODOS, Seguridad::como_str)),
            (
                "modo_respuesta",
                cerrada(ModoRespuesta::TODOS, ModoRespuesta::como_str),
            ),
            ("intervalo", cerrada(Intervalo::TODOS, Intervalo::como_str)),
            ("ficha", cerrada(Ficha::TODOS, Ficha::como_str)),
            ("botin", cerrada(TramoBotin::TODOS, TramoBotin::como_str)),
        ]
        .into_iter()
        .map(|(clave, re)| (clave, Regex::new(&re).unwrap()))
        .collect()
    });
    FORMAS.iter().find(|(c, _)| *c == clave).map(|(_, re)| re)
}

/// Recorre el JSON y devuelve las cadenas que no tienen su forma (con su clave).
fn cadenas_fuera_de_forma(valor: &Value, clave: &str, fuera: &mut Vec<String>) {
    match valor {
        Value::String(s) => match forma_de(clave) {
            Some(re) if re.is_match(s) => {}
            _ => fuera.push(format!("{clave}={s}")),
        },
        Value::Array(v) => v
            .iter()
            .for_each(|x| cadenas_fuera_de_forma(x, clave, fuera)),
        Value::Object(m) => m
            .iter()
            .for_each(|(k, x)| cadenas_fuera_de_forma(x, k, fuera)),
        _ => {}
    }
}

/// Las claves que aparecen en el JSON (para inventar una que no exista).
fn claves(valor: &Value, todas: &mut BTreeSet<String>) {
    match valor {
        Value::Array(v) => v.iter().for_each(|x| claves(x, todas)),
        Value::Object(m) => m.iter().for_each(|(k, x)| {
            todas.insert(k.clone());
            claves(x, todas);
        }),
        _ => {}
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: CASOS, failure_persistence: None, ..ProptestConfig::default() })]

    /// Un lote válido pasa `validar` (salvo que pase de 48 KiB), vuelve igual de su JSON y ninguna
    /// de sus cadenas queda fuera de su forma.
    #[test]
    fn ningun_hecho_lleva_texto_libre(lote in lote()) {
        let json = serde_json::to_vec(&lote).unwrap();
        match lote.validar() {
            Ok(()) => prop_assert_eq!(Lote::desde_json(&json).unwrap(), lote.clone()),
            Err(ErrorLote::DemasiadoGrande { bytes }) => {
                prop_assert!(bytes > MAX_BYTES);
                prop_assert_eq!(Lote::desde_json(&json).unwrap_err(), ErrorLote::DemasiadoGrande { bytes });
            }
            Err(e) => prop_assert!(false, "un lote válido rechazado: {e}"),
        }
        let valor: Value = serde_json::from_slice(&json).unwrap();
        let mut fuera = Vec::new();
        cadenas_fuera_de_forma(&valor, "", &mut fuera);
        prop_assert!(fuera.is_empty(), "cadenas fuera de su forma: {fuera:?}");
    }

}

proptest! {
    #![proptest_config(ProptestConfig { cases: CASOS_RECHAZO, failure_persistence: None, ..ProptestConfig::default() })]

    /// Un campo inventado, en el sobre o en cualquier hecho, hace rechazar el lote.
    #[test]
    fn un_campo_inventado_se_rechaza(lote in lote(), indice in any::<prop::sample::Index>(), en_el_sobre in proptest::bool::weighted(0.1)) {
        let mut valor = serde_json::to_value(&lote).unwrap();
        let mut existentes = BTreeSet::new();
        claves(&valor, &mut existentes);
        let inventada = (0..).map(|i| format!("alias{i}")).find(|c| !existentes.contains(c)).unwrap();
        if en_el_sobre {
            valor.as_object_mut().unwrap().insert(inventada, Value::from(MARCA));
        } else {
            let hechos = valor["hechos"].as_array_mut().unwrap();
            let i = indice.index(hechos.len());
            hechos[i].as_object_mut().unwrap().insert(inventada, Value::from(MARCA));
        }
        let json = serde_json::to_vec(&valor).unwrap();
        prop_assert!(Lote::desde_json(&json).is_err());
    }

    /// Texto libre en el sitio de un id (o de un valor de una lista cerrada) se rechaza.
    #[test]
    fn texto_libre_en_un_id_se_rechaza(lote in lote(), indice in any::<prop::sample::Index>()) {
        let mut valor = serde_json::to_value(&lote).unwrap();
        let hechos = valor["hechos"].as_array_mut().unwrap();
        let i = indice.index(hechos.len());
        let objeto = hechos[i].as_object_mut().unwrap();
        let con_texto: Vec<String> = objeto.iter().filter(|(_, v)| v.is_string()).map(|(k, _)| k.clone()).collect();
        let clave = con_texto[indice.index(con_texto.len())].clone();
        objeto.insert(clave, Value::from(MARCA));
        prop_assert!(Lote::desde_json(&serde_json::to_vec(&valor).unwrap()).is_err());
    }
}

#[test]
fn limites_del_lote() {
    let bueno = datos_uso::ejemplo::lote_de_100();
    let mut l = bueno.clone();
    l.hechos.clear();
    assert_eq!(l.validar(), Err(ErrorLote::CuantosHechos(0)));
    let mut l = bueno.clone();
    l.hechos.push(l.hechos[99].clone());
    l.hechos[100].n += 1;
    assert_eq!(l.validar(), Err(ErrorLote::CuantosHechos(101)));
    let mut l = bueno.clone();
    l.hechos[5].n = l.hechos[4].n;
    assert_eq!(l.validar(), Err(ErrorLote::Orden { posicion: 5 }));
    let mut l = bueno.clone();
    l.hechos[99].n = 10_001;
    assert_eq!(l.validar(), Err(ErrorLote::Orden { posicion: 99 }));
    let mut l = bueno.clone();
    l.esquema = 2;
    assert_eq!(l.validar(), Err(ErrorLote::Esquema(2)));
    let mut l = bueno.clone();
    l.lote = 301;
    assert_eq!(l.validar(), Err(ErrorLote::NumeroDeLote(301)));
    let mut l = bueno.clone();
    l.consentimiento = 0;
    assert_eq!(l.validar(), Err(ErrorLote::Consentimiento(0)));
    // 48 KiB y un byte, aunque sea JSON válido: se rechaza antes de leerlo.
    let grande = vec![b' '; MAX_BYTES + 1];
    assert_eq!(
        Lote::desde_json(&grande),
        Err(ErrorLote::DemasiadoGrande {
            bytes: MAX_BYTES + 1
        })
    );
}

#[test]
fn numeros_sin_redondear_se_rechazan() {
    let json = serde_json::to_string(&datos_uso::ejemplo::lote_de_100()).unwrap();
    // `t` redondeado a 10: un 7 no vale.
    let t7 = json.replacen("\"t\":0", "\"t\":7", 1);
    assert_ne!(t7, json);
    assert!(matches!(
        Lote::desde_json(t7.as_bytes()),
        Err(ErrorLote::Forma { .. })
    ));
    // `tiempo_s` de una rueda redondeado a 5.
    let i = json.find("\"tiempo_s\":").unwrap() + "\"tiempo_s\":".len();
    let fin = i + json[i..].find(|c: char| !c.is_ascii_digit()).unwrap();
    let mal = format!(
        "{}{}{}",
        &json[..i],
        json[i..fin].parse::<u32>().unwrap() + 1,
        &json[fin..]
    );
    assert!(matches!(
        Lote::desde_json(mal.as_bytes()),
        Err(ErrorLote::Forma { .. })
    ));
}

#[test]
fn el_error_no_repite_lo_recibido() {
    let json = serde_json::to_string(&datos_uso::ejemplo::lote_de_100()).unwrap();
    let con_marca = json.replacen(
        "\"tipo\":\"rueda\"",
        "\"tipo\":\"rueda\",\"zz-marca-unica\":1",
        1,
    );
    let error = Lote::desde_json(con_marca.as_bytes()).unwrap_err();
    assert!(!format!("{error} {error:?}").contains("zz-marca-unica"));
}

/// Lo que la forma no puede impedir: una palabra suelta en minúsculas tiene la forma de un id de
/// malentendido. Solo una lista cerrada (los ids del catálogo) lo impediría: ver el informe de S12.
#[test]
fn la_forma_no_distingue_una_palabra_de_un_malentendido() {
    assert!(IdMalentendido::cumple("zz-marca-unica"));
    assert!(IdMalentendido::cumple("hola"));
    assert!(!IdMalentendido::cumple(MARCA));
}
