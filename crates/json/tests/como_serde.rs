//! Se lee lo mismo que con `serde`, que aquí hace de árbitro.

use json::{Valor, analizar, leer};
use proptest::prelude::*;
use serde::{Deserialize, Serialize};

/// Lo mismo, analizado por `serde_json`.
fn de_serde(valor: serde_json::Value) -> Valor {
    use serde_json::Value;
    match valor {
        Value::Null => Valor::Nulo,
        Value::Bool(b) => Valor::Logico(b),
        Value::Number(n) => match (n.as_u64(), n.as_i64()) {
            (Some(cifras), _) => Valor::Entero {
                negativo: false,
                cifras,
            },
            (_, Some(n)) => Valor::Entero {
                negativo: true,
                cifras: n.unsigned_abs(),
            },
            _ => Valor::OtroNumero,
        },
        Value::String(s) => Valor::Texto(s),
        Value::Array(l) => Valor::Lista(l.into_iter().map(de_serde).collect()),
        Value::Object(o) => Valor::Objeto(o.into_iter().map(|(n, v)| (n, de_serde(v))).collect()),
    }
}

/// `serde_json` guarda los campos por orden alfabético; aquí van como venían.
fn ordenado(valor: Valor) -> Valor {
    match valor {
        Valor::Objeto(mut campos) => {
            campos.sort_by(|a, b| a.0.cmp(&b.0));
            Valor::Objeto(campos.into_iter().map(|(n, v)| (n, ordenado(v))).collect())
        }
        Valor::Lista(l) => Valor::Lista(l.into_iter().map(ordenado).collect()),
        otro => otro,
    }
}

/// Con un campo repetido, `serde` se queda con el último.
fn sin_repetir(valor: Valor) -> Valor {
    match valor {
        Valor::Objeto(campos) => {
            let mut nuevos: Vec<(String, Valor)> = Vec::new();
            for (nombre, valor) in campos {
                let valor = sin_repetir(valor);
                match nuevos.last_mut() {
                    Some(ultimo) if ultimo.0 == nombre => ultimo.1 = valor,
                    _ => nuevos.push((nombre, valor)),
                }
            }
            Valor::Objeto(nuevos)
        }
        Valor::Lista(l) => Valor::Lista(l.into_iter().map(sin_repetir).collect()),
        otro => otro,
    }
}

fn cualquiera() -> impl Strategy<Value = serde_json::Value> {
    use serde_json::{Value, json};
    let hoja = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        (-1e9..1e9f64)
            .prop_filter("con decimales", |n| n.fract() != 0.0)
            .prop_map(|n| json!(n)),
        ".*".prop_map(Value::from),
        "[\\u{0}-\\u{ff}\\\\\"😀𝕊]*".prop_map(Value::from),
    ];
    hoja.prop_recursive(5, 60, 6, |dentro| {
        prop_oneof![
            prop::collection::vec(dentro.clone(), 0..6).prop_map(Value::from),
            prop::collection::btree_map(".{0,4}", dentro, 0..6)
                .prop_map(|m| Value::Object(m.into_iter().collect())),
        ]
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Todo {
    numero: i64,
    pequeno: u8,
    texto: String,
    letra: char,
    si: bool,
    nada: Option<u8>,
    #[serde(default)]
    falta: Vec<u8>,
    #[serde(rename = "otro nombre")]
    pareja: (u8, String),
    tres: [u16; 3],
    formas: Vec<Forma>,
    ajustes: Ajustes,
}
json::campos! {
    Todo { numero, pequeno, texto, letra, si, nada, pareja = "otro nombre", tres, formas, ajustes; falta }
}

/// Las cuatro clases de variante, sin etiqueta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Forma {
    Sola,
    ConNombre(Nombre),
    ConCampos {
        a: u8,
        #[serde(default)]
        b: Vec<u8>,
    },
}
json::variantes! { Forma { Sola, ConNombre(_), ConCampos { a; b } } }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
struct Nombre(String);
json::envoltura!(Nombre);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Ajustes {
    volumen: u8,
    marcha: Marcha,
}
json::campos! { Ajustes por_defecto { volumen, marcha } }
impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            volumen: 7,
            marcha: Marcha::MuyBaja,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Marcha {
    Normal,
    MuyBaja,
}
json::nombres! { Marcha { Normal, MuyBaja } }

/// Con la etiqueta dentro, como los tipos de la frontera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
enum Etiquetado {
    Sola,
    ConCampos { a: u8, tambien: Option<String> },
}
json::variantes! { Etiquetado { Sola, ConCampos { a, tambien } } }

fn todo() -> impl Strategy<Value = Todo> {
    let forma = prop_oneof![
        Just(Forma::Sola),
        ".*".prop_map(|n| Forma::ConNombre(Nombre(n))),
        (any::<u8>(), any::<Vec<u8>>()).prop_map(|(a, b)| Forma::ConCampos { a, b }),
    ];
    let marcha = prop_oneof![Just(Marcha::Normal), Just(Marcha::MuyBaja)];
    let sueltos = (
        any::<i64>(),
        any::<u8>(),
        ".*",
        any::<char>(),
        any::<bool>(),
        any::<Option<u8>>(),
        any::<Vec<u8>>(),
        (any::<u8>(), ".*"),
    );
    let juntos = (
        any::<[u16; 3]>(),
        prop::collection::vec(forma, 0..4),
        (any::<u8>(), marcha).prop_map(|(volumen, marcha)| Ajustes { volumen, marcha }),
    );
    (sueltos, juntos).prop_map(|(s, j)| Todo {
        numero: s.0,
        pequeno: s.1,
        texto: s.2,
        letra: s.3,
        si: s.4,
        nada: s.5,
        falta: s.6,
        pareja: s.7,
        tres: j.0,
        formas: j.1,
        ajustes: j.2,
    })
}

proptest! {
    /// Bien escrito, se analiza igual, con espacios o sin ellos.
    #[test]
    fn analiza_lo_mismo_que_serde(valor in cualquiera()) {
        let esperado = ordenado(de_serde(valor.clone()));
        for texto in [valor.to_string(), serde_json::to_string_pretty(&valor).unwrap()] {
            prop_assert_eq!(ordenado(analizar(&texto).unwrap()), esperado.clone());
        }
    }

    /// Estropeado, los dos lo rechazan; o los dos lo aceptan y leen lo mismo.
    #[test]
    fn rechaza_lo_mismo_que_serde(
        valor in cualquiera(),
        donde in any::<prop::sample::Index>(),
        que in prop_oneof![Just(""), Just("\""), Just("\\"), Just(","), Just("0"), Just("\\ud83d"), Just("}"), Just("-"), Just("."), Just("e1")],
        quita in 0..3usize,
    ) {
        let texto = valor.to_string();
        let letras: Vec<char> = texto.chars().collect();
        let puesto = donde.index(letras.len());
        let mut roto: String = letras[..puesto].iter().collect();
        roto.push_str(que);
        roto.extend(letras.iter().skip(puesto + quita));
        let serde: Result<serde_json::Value, _> = serde_json::from_str(&roto);
        match (analizar(&roto), serde) {
            (Ok(suyo), Ok(otro)) => {
                prop_assert_eq!(sin_repetir(ordenado(suyo)), ordenado(de_serde(otro)), "{}", roto);
            }
            (Err(_), Err(_)) => {}
            // Un número enorme no cabe en un decimal: `serde` lo rechaza y aquí da igual.
            (Ok(_), Err(e)) if e.to_string().contains("out of range") => {}
            (suyo, serde) => prop_assert!(false, "{roto}\n{suyo:?}\n{serde:?}"),
        }
    }

    #[test]
    fn lee_los_tipos_igual_que_serde(todo in todo()) {
        let texto = serde_json::to_string(&todo).unwrap();
        prop_assert_eq!(&leer::<Todo>(&texto).unwrap(), &todo);
        prop_assert_eq!(serde_json::from_str::<Todo>(&texto).unwrap(), todo);
    }
}

#[test]
fn los_enteros_llegan_hasta_donde_caben() {
    for (texto, cabe) in [
        ("18446744073709551615", true),
        ("18446744073709551616", false),
        ("-9223372036854775808", true),
        ("-9223372036854775809", false),
    ] {
        let valor = analizar(texto).unwrap();
        assert_eq!(matches!(valor, Valor::Entero { .. }), cabe, "{texto}");
    }
}

#[test]
fn la_etiqueta_puede_ir_en_cualquier_sitio() {
    let con_campos = Etiquetado::ConCampos {
        a: 1,
        tambien: None,
    };
    for texto in [
        r#"{ "tipo": "ConCampos", "a": 1, "tambien": null }"#,
        r#"{ "a": 1, "tipo": "ConCampos" }"#,
        r#"{ "ConCampos": { "a": 1 } }"#,
    ] {
        assert_eq!(leer::<Etiquetado>(texto).unwrap(), con_campos, "{texto}");
    }
    assert_eq!(
        leer::<Etiquetado>(r#"{ "tipo": "Sola" }"#).unwrap(),
        Etiquetado::Sola
    );
    // La de los guiones puede llevar al lado un campo `tipo`, que no es la etiqueta.
    #[derive(Debug, PartialEq)]
    enum Op {
        Abrir,
        Declarar { tipo: String },
    }
    json::variantes! { Op { Abrir, Declarar { tipo } } }
    let ops = r#"[{ "op": "abrir" }, { "tipo": "String", "op": "declarar" }]"#;
    let tipo = "String".into();
    let esperadas = [Op::Abrir, Op::Declarar { tipo }];
    assert_eq!(leer::<Vec<Op>>(ops).unwrap(), esperadas);
}

#[test]
fn lo_que_puede_faltar_toma_su_valor() {
    let ajustes = |texto| leer::<Ajustes>(texto).unwrap();
    assert_eq!(ajustes("{}"), Ajustes::default());
    assert_eq!(ajustes(r#"{ "marcha": "normal" }"#).volumen, 7);
    assert_eq!(ajustes(r#"{ "marcha": "Normal" }"#).marcha, Marcha::Normal);
}

#[test]
fn dice_que_esta_mal_y_donde() {
    let falla = |texto: &str| leer::<Todo>(texto).unwrap_err().to_string();
    assert_eq!(falla("[]"), "hay una lista donde iba un objeto");
    assert_eq!(falla(r#"{ "numero": 1 }"#), "falta el campo «pequeno»");
    assert_eq!(
        falla(r#"{ "numero": 1.5 }"#),
        "en «numero»: hay un número con decimales donde iba un número entero"
    );
    assert_eq!(
        falla("{\n\"numero\": 1,\n}"),
        "el JSON está mal escrito en la línea 3: falta el nombre de un campo"
    );
    let error = leer::<Vec<Forma>>(r#"[{ "ConCampos": { "a": 256 } }]"#).unwrap_err();
    assert_eq!(error.to_string(), "en «a»: el número 256 no cabe aquí");
    for (texto, dice) in [
        (r#"["Otra"]"#, "«Otra» no existe"),
        ("[3]", "hay un número donde iba una de las variantes"),
        ("[{}]", "hay un objeto donde iba una de las variantes"),
    ] {
        let error = leer::<Vec<Forma>>(texto).unwrap_err().to_string();
        assert_eq!(error, dice);
    }
    assert!(leer::<Marcha>("\"muy__baja\"").is_err());
    assert!(leer::<[u8; 2]>("[1]").is_err());
    // El campo de fuera va primero.
    let dentro = r#"{ "ajustes": { "volumen": -1 } }"#;
    #[derive(Debug)]
    struct Fuera {
        #[allow(dead_code)]
        ajustes: Ajustes,
    }
    json::campos! { Fuera { ajustes } }
    let error = leer::<Fuera>(dentro).unwrap_err().to_string();
    assert_eq!(error, "en «ajustes», «volumen»: el número 1 no cabe aquí");
}

#[test]
fn mil_listas_anidadas_no_agotan_la_pila() {
    assert!(analizar(&"[".repeat(1_000_000)).is_err());
    let bien = format!("{}{}", "[".repeat(50), "]".repeat(50));
    assert!(analizar(&bien).is_ok());
}

#[test]
fn se_cambian_los_textos_enteros_y_a_la_vez() {
    let mut valor =
        analizar(r#"{"R05.1":{"nota":"dice \"R05.1\""},"visto":["R05.2","R05.10"]}"#).unwrap();
    let nuevo = |texto: &str| match texto {
        "R05.1" => Some("R05.2".to_string()),
        "R05.2" => Some("R05.1".to_string()),
        _ => None,
    };
    assert!(valor.cambiar_textos(&nuevo));
    let esperado =
        analizar(r#"{"R05.2":{"nota":"dice \"R05.1\""},"visto":["R05.1","R05.10"]}"#).unwrap();
    assert_eq!(valor, esperado);
    assert!(!valor.cambiar_textos(&|_| None));
}
