//! Un prólogo de mentira, con la forma del de verdad (canon c.2 y d.2): la taquilla, dos huchas de
//! 4 ruedas con 2 variantes cada una y `J00`, con 3 pasos. En total, 19 retos inventados, casi uno de
//! cada tipo de los que se corrigen.

// Cada archivo de pruebas compila este módulo entero y usa solo una parte.
#![allow(dead_code)]

use nucleo::contenido::*;
use nucleo::evaluar::soluciones;
use nucleo::*;

pub mod ciudad;

pub const TAQUILLA: &str = "00-estacion-del-norte/taquilla";
pub const HUCHA_1: &str = "00-estacion-del-norte/hucha-1";
pub const HUCHA_2: &str = "00-estacion-del-norte/hucha-2";
pub const J00: &str = "J00";

/// Va haciendo cajas con retos inventados y al final las reúne en un catálogo.
#[derive(Default)]
pub struct Fabrica {
    pub cajas: Vec<Caja>,
    pub retos: Vec<Reto>,
}

impl Fabrica {
    /// Una caja de la parada 0 con `ruedas` ranuras de `variantes` retos cada una.
    pub fn caja(
        &mut self,
        id: &str,
        clase: ClaseCaja,
        ruedas: usize,
        variantes: usize,
    ) -> &mut Caja {
        let ranuras = (0..ruedas)
            .map(|_| Ranura {
                concepto: ConceptoId("C00.1".into()),
                nivel: Nivel::N1,
                variantes: (0..variantes).map(|_| self.reto()).collect(),
            })
            .collect();
        self.cajas.push(Caja {
            id: CajaId(id.into()),
            parada: Parada::Numero(0),
            sala: None,
            nombre: format!("La caja {id}"),
            clase,
            ranuras,
            intercaladas: 0,
            montaje: None,
            reto: None,
        });
        self.cajas.last_mut().unwrap()
    }

    /// Un reto de cada tipo que se corrige, por turno.
    fn reto(&mut self) -> RetoId {
        let numero = self.retos.len();
        let mut uno = uno_de_cada();
        let mut reto = uno.swap_remove(numero % uno.len());
        reto.id = RetoId(format!("R00.{}", numero + 1));
        reto.explicacion = format!("{SECRETO}: la explicación de {}", reto.id.0);
        self.retos.push(reto.clone());
        reto.id
    }
}

/// Lo que no se puede ver antes de responder lleva esta marca: así las pruebas lo encuentran si se
/// escapa.
pub const SECRETO: &str = "SECRETO";

pub const PROGRAMA: &str = "fn main() {
    let a = 1;
    let b = 2;
    println!(\"{a} {b}\");
}
";

pub fn reto(cuerpo: Cuerpo, dictamen: Dictamen) -> Reto {
    Reto {
        id: RetoId("R00.1".into()),
        titulo: "Un reto inventado".into(),
        nivel: Nivel::N1,
        conceptos: vec![ConceptoId("C00.1".into())],
        plataformas: vec![Plataforma::Web, Plataforma::Escritorio],
        revision: 1,
        personaje: Personaje::Jefe,
        etiquetas: Vec::new(),
        enunciado: "¿Qué hace este programa?".into(),
        enunciado_facil: None,
        codigo: Some(CodigoMarcado {
            texto: PROGRAMA.into(),
            marcas: Vec::new(),
        }),
        archivos: Vec::new(),
        ensayo: None,
        dictamen: Some(dictamen),
        avisos: Vec::new(),
        pistas: Vec::new(),
        porque: Vec::new(),
        explicacion: format!("{SECRETO}: la explicación"),
        explicacion_facil: Some(format!("{SECRETO}: la explicación fácil")),
        libro: "1.2".into(),
        guion: Some("L00".into()),
        cuerpo,
    }
}

pub fn buena<T>(valor: T) -> Conocida<T> {
    Conocida {
        valor,
        correcta: true,
        comentario: None,
        malentendido: None,
        dictamen: None,
    }
}

pub fn con_nota<T>(valor: T, nota: &str) -> Conocida<T> {
    Conocida {
        comentario: Some(format!("{SECRETO}: {nota}")),
        ..buena(valor)
    }
}

pub fn mala<T>(valor: T, malentendido: &str) -> Conocida<T> {
    Conocida {
        valor,
        correcta: false,
        comentario: Some(format!("{SECRETO}: por qué tentaba")),
        malentendido: Some(malentendido.into()),
        dictamen: None,
    }
}

pub fn salida(texto: &str, panico: bool) -> Salida {
    Salida {
        texto: texto.into(),
        panico,
    }
}

pub fn compila(texto: &str) -> Dictamen {
    Dictamen::Compila {
        salida: texto.into(),
    }
}

pub fn no_compila(lineas: &[u32]) -> Dictamen {
    Dictamen::NoCompila {
        errores: lineas
            .iter()
            .map(|linea| ErrorRustc {
                codigo: "E0384".into(),
                linea: *linea,
                texto: "error[E0384]: cannot assign twice".into(),
                partes: Vec::new(),
            })
            .collect(),
    }
}

/// Un reto de arreglar lo que va entre `‹` y `›`.
pub fn de_zonas(
    programa: &str,
    modo: ModoRespuesta,
    prohibido: &[&str],
    arreglos: Vec<Conocida<Vec<String>>>,
) -> Reto {
    let mut codigo = CodigoMarcado {
        texto: String::new(),
        marcas: Vec::new(),
    };
    for (n, trozo) in programa.split(['‹', '›']).enumerate() {
        let desde = codigo.texto.len();
        codigo.texto.push_str(trozo);
        // Los trozos impares son los de dentro.
        if n % 2 == 1 {
            codigo.marcas.push(Marca {
                id: format!("z{n}"),
                desde,
                hasta: codigo.texto.len(),
            });
        }
    }
    let cuerpo = Cuerpo::Arreglar {
        modo,
        salida_esperada: "1 2\n".into(),
        edicion_libre_escritorio: true,
        prohibido: prohibido.iter().map(ToString::to_string).collect(),
        arreglos,
    };
    Reto {
        codigo: Some(codigo),
        ..reto(cuerpo, no_compila(&[3]))
    }
}

/// Un `match` con un hueco en cada `▯`. Las combinaciones son todas las de la paleta.
pub fn de_match(
    programa: &str,
    modo: ModoRespuesta,
    paleta: &[&str],
    fichas: Vec<Conocida>,
    vale: impl Fn(&[u8]) -> bool,
) -> Reto {
    let brazos = programa.matches('▯').count() as u32;
    let total = (paleta.len() as u32).pow(brazos);
    let mut combinaciones: Vec<Conocida<Vec<u8>>> = (0..total)
        .map(|n| {
            let puesto = |brazo| (n / (paleta.len() as u32).pow(brazo) % paleta.len() as u32) as u8;
            let puestos: Vec<u8> = (0..brazos).map(puesto).collect();
            match vale(&puestos) {
                true => buena(puestos),
                false => Conocida {
                    correcta: false,
                    dictamen: Some(no_compila(&[4])),
                    ..buena(puestos)
                },
            }
        })
        .collect();
    combinaciones.sort_by_key(|c| !c.correcta);
    let huecos = de_huecos(programa, modo, &[], Vec::new(), Vec::new());
    Reto {
        cuerpo: Cuerpo::CompletarMatch {
            modo,
            paleta: paleta.iter().map(ToString::to_string).collect(),
            fichas,
            combinaciones,
        },
        ..huecos
    }
}

/// Una traza de dos variables en tres líneas.
pub fn de_traza(vocabulario: Vocabulario, valores: [[&str; 2]; 3]) -> Reto {
    let filas = (2..).zip(valores).map(|(linea, valores)| FilaTraza {
        linea,
        valores: valores.map(String::from).to_vec(),
    });
    reto(
        Cuerpo::Traza {
            columnas: vec!["a".into(), "b".into()],
            vocabulario,
            filas: filas.collect(),
        },
        compila("1 2\n"),
    )
}

/// Un reto de encontrar el fallo: la línea 3 dice 2 y tenía que decir 3.
pub fn de_bug(modo: ModoRespuesta) -> Reto {
    let linea = |texto: &str| Linea {
        linea: 3,
        texto: format!("    let b = {texto};"),
    };
    reto(
        Cuerpo::EncontrarBug {
            salida_esperada: "1 3\n".into(),
            lineas: vec![buena(3), mala(4, "imprime-mal")],
            modo,
            arreglos: vec![buena(linea("3")), mala(linea("4"), "cuenta-mal")],
        },
        compila("1 2\n"),
    )
}

/// Un reto de rellenar los `▯` del programa.
pub fn de_huecos(
    programa: &str,
    modo: ModoRespuesta,
    fichas: &[&str],
    huecos: Vec<Vec<Conocida>>,
    combinaciones: Vec<Conocida<Vec<String>>>,
) -> Reto {
    let cuerpo = Cuerpo::Hueco {
        modo,
        fichas: fichas.iter().map(ToString::to_string).collect(),
        huecos: huecos
            .into_iter()
            .map(|respuestas| Hueco {
                ancho: 8,
                respuestas,
            })
            .collect(),
        combinaciones,
    };
    let mut codigo = CodigoMarcado {
        texto: String::new(),
        marcas: Vec::new(),
    };
    for (n, trozo) in programa.split('▯').enumerate() {
        if n > 0 {
            codigo.marcas.push(Marca {
                id: format!("h{n}"),
                desde: codigo.texto.len(),
                hasta: codigo.texto.len(),
            });
        }
        codigo.texto.push_str(trozo);
    }
    Reto {
        codigo: Some(codigo),
        ..reto(cuerpo, compila("1 2\n"))
    }
}

/// Un reto de cada tipo que se corrige.
pub fn uno_de_cada() -> Vec<Reto> {
    let opciones = || {
        vec![
            con_nota("Un entero".to_string(), "cabe de sobra"),
            mala("Un texto".into(), "confunde-texto"),
            mala("Un decimal".into(), "confunde-decimal"),
        ]
    };
    let dos_buenas = || {
        let mut opciones = opciones();
        opciones.push(buena("Un número".into()));
        opciones
    };
    let salidas = || vec![mala(salida("2 1\n", false), "al-reves")];
    let compila_o_no = |bien: bool| Cuerpo::Compila {
        pide_linea: !bien,
        motivos: vec![
            Conocida {
                correcta: !bien,
                ..mala("Falta un `mut`".to_string(), "sin-mut")
            },
            mala("Sobra un `let`".into(), "sin-let"),
        ],
        salidas: vec![
            Conocida {
                correcta: bien,
                ..mala(salida("1 2\n", false), "si-compila")
            },
            mala(salida("2 1\n", false), "al-reves"),
        ],
    };
    let programa = PROGRAMA.replace("= 2", "= ▯");
    let respuestas = || {
        vec![vec![
            buena("2".to_string()),
            mala("mal".into(), "un-nombre"),
        ]]
    };
    let elegir_ficha = de_huecos(
        &programa,
        ModoRespuesta::Elegir,
        &["2", "mal"],
        respuestas(),
        Vec::new(),
    );
    // Los dos primeros son las variantes de la primera rueda del prólogo.
    let mut retos = vec![de_huecos(
        &programa,
        ModoRespuesta::Escribir,
        &[],
        respuestas(),
        Vec::new(),
    )];
    let los_demas = [
        (compila_o_no(false), no_compila(&[3])),
        (
            Cuerpo::OpcionMultiple {
                varias: false,
                orden_fijo: false,
                opciones: opciones(),
            },
            compila("1 2\n"),
        ),
        (compila_o_no(true), compila("1 2\n")),
        (
            Cuerpo::PredecirSalida {
                modo: ModoRespuesta::Elegir,
                salidas: salidas(),
                mostrar_espacios: false,
                mensajes: Vec::new(),
            },
            compila("1 2\n"),
        ),
        (
            Cuerpo::PredecirSalida {
                modo: ModoRespuesta::Escribir,
                salidas: salidas(),
                mostrar_espacios: false,
                mensajes: Vec::new(),
            },
            compila("1 2\n"),
        ),
        (
            Cuerpo::OpcionMultiple {
                varias: true,
                orden_fijo: true,
                opciones: dos_buenas(),
            },
            compila("1 2\n"),
        ),
        (
            Cuerpo::Ordenar {
                fijas: vec![1, 5],
                libres: vec![vec![2, 3]],
                trampas: vec![mala(
                    Linea {
                        linea: 4,
                        texto: "println!(\"{c}\");".into(),
                    },
                    "otro-nombre",
                )],
            },
            compila("1 2\n"),
        ),
        (
            Cuerpo::ElegirTipo {
                firma: false,
                opciones: ["u8", "u64", "char"].map(String::from).to_vec(),
                filas: vec![fila("edad"), fila("piso")],
            },
            compila(""),
        ),
        (
            Cuerpo::LeerFicha {
                de: RetoId("R01.1".into()),
                codigo: PROGRAMA.into(),
                errores: vec![ErrorRustc {
                    codigo: "E0384".into(),
                    linea: 3,
                    texto: "error[E0384]: cannot assign twice".into(),
                    partes: Vec::new(),
                }],
                preguntas: vec![PreguntaFicha {
                    tipo: TipoPregunta::Codigo,
                    etiqueta: None,
                    opciones: vec![mala("E0382".into(), "otro"), buena("E0384".into())],
                }],
            },
            no_compila(&[3]),
        ),
        (
            Cuerpo::Senalar {
                pregunta: "Toca la línea que crea `b`".into(),
                lineas: vec![3],
            },
            compila("1 2\n"),
        ),
    ];
    retos.extend(los_demas.map(|(cuerpo, dictamen)| reto(cuerpo, dictamen)));
    retos.push(elegir_ficha);
    let arreglar = |modo| {
        let zonas = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
        let arreglos = vec![
            con_nota(zonas("mut a", "3"), "el mejor"),
            mala(zonas("a", "mal"), "otra-cosa"),
        ];
        de_zonas(
            &PROGRAMA.replace("let a", "let ‹a›").replace("= 2", "= ‹2›"),
            modo,
            &["clone"],
            arreglos,
        )
    };
    let completar = |modo| {
        de_match(
            &PROGRAMA.replace("= 2", "= match a { ▯ => 1, _ => 2 }"),
            modo,
            &["mal", "1", "_"],
            vec![mala("mal".into(), "un-nombre")],
            |puestos| puestos == [1],
        )
    };
    let estados = [["dueño", "—"], ["dueño", "pase de visita"], ["movido", "—"]];
    retos.extend([
        arreglar(ModoRespuesta::Elegir),
        arreglar(ModoRespuesta::Escribir),
        de_bug(ModoRespuesta::Elegir),
        de_bug(ModoRespuesta::Escribir),
        completar(ModoRespuesta::Elegir),
        completar(ModoRespuesta::Escribir),
        de_traza(Vocabulario::Propiedad, estados),
        de_traza(Vocabulario::Valores, [["1", "—"], ["1", "2"], ["1", "2"]]),
    ]);
    retos
}

/// Una fila en la que `u8` es lo mejor, `u64` vale y `char` no compila.
pub fn fila(variable: &str) -> FilaTipos {
    FilaTipos {
        dato: format!("El dato {variable}"),
        variable: variable.into(),
        valor: "65".into(),
        tipos: vec![
            buena("u8".to_string()),
            con_nota("u64".into(), "`u8` basta"),
        ],
        explicacion: format!("{SECRETO}: nunca pasa de 255"),
    }
}

/// Un distrito con un solo archivo, que se llama como él.
pub fn distrito(id: &str, parada: Parada, tras: &[Parada]) -> Distrito {
    Distrito {
        id: id.into(),
        parada,
        nombre: format!("El distrito {id}"),
        publicado: true,
        pestillo: None,
        insignia: None,
        tras: tras.to_vec(),
        archivos: vec![ArchivoIndice {
            ruta: id.into(),
            sala: None,
        }],
    }
}

/// Un catálogo que solo tiene el índice: falta cargar los retos.
pub fn solo_indice(distritos: Vec<Distrito>, cajas: Vec<Caja>) -> Catalogo {
    Catalogo::nuevo(Indice {
        version: VERSION_CONTENIDO,
        distritos,
        cajas,
        conceptos: Vec::new(),
        libro: Vec::new(),
        rarezas: Vec::new(),
        coleccion: None,
        renombres: Renombres::default(),
    })
    .unwrap()
}

/// Lo que se descarga al entrar en un distrito.
pub fn archivo(distrito: &str, sala: Option<&str>, retos: Vec<Reto>) -> ArchivoDistrito<()> {
    ArchivoDistrito {
        version: VERSION_CONTENIDO,
        distrito: distrito.into(),
        sala: sala.map(Into::into),
        retos,
        malentendidos: Vec::new(),
        escribano: Vec::new(),
        plan: None,
        escenas: Vec::new(),
        laminas: (),
    }
}

/// El prólogo, sin cargar, y su archivo de retos.
pub fn prologo_por_partes() -> (Catalogo, ArchivoDistrito<()>) {
    let mut fabrica = Fabrica::default();
    fabrica.caja(TAQUILLA, ClaseCaja::Taquilla, 0, 0);
    fabrica.caja(HUCHA_1, ClaseCaja::Hucha, 4, 2);
    fabrica.caja(HUCHA_2, ClaseCaja::Hucha, 4, 2);
    fabrica.caja(J00, ClaseCaja::Distrito, 3, 1);
    let id = "00-estacion-del-norte";
    let distritos = vec![distrito(id, Parada::Numero(0), &[])];
    (
        solo_indice(distritos, fabrica.cajas),
        archivo(id, None, fabrica.retos),
    )
}

pub fn prologo() -> Catalogo {
    let (mut catalogo, archivo) = prologo_por_partes();
    catalogo.cargar(archivo).unwrap();
    catalogo
}

pub fn empezar(caja: &str) -> Accion {
    Accion::EmpezarCaja {
        parada: Parada::Numero(0),
        caja: CajaId(caja.into()),
    }
}

pub fn probar(combinacion: &str) -> Accion {
    Accion::ProbarCombinacion {
        caja: CajaId(TAQUILLA.into()),
        combinacion: combinacion.into(),
    }
}

/// El reto que hay puesto, si hay alguno.
pub fn reto_en_juego(vista: &VistaPartida) -> Option<RetoId> {
    match &vista.en_juego.as_ref()?.cerradura {
        VistaCerradura::Ruedas { reto, .. } => reto.as_ref().map(|r| r.id.clone()),
        VistaCerradura::Taquilla { .. } => None,
    }
}

/// Los eventos de la cerradura, sin los del dinero, las llaves y el oficio: esos tienen sus pruebas en
/// `reglas.rs`.
pub fn de_la_cerradura(eventos: Vec<Evento>) -> Vec<Evento> {
    use Evento::*;
    eventos
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                BotinALaBolsa { .. }
                    | BotinCobrado { .. }
                    | LlaveCambia { .. }
                    | OficioSube { .. }
                    | RangoNuevo { .. }
                    | RefuerzoOfrecido { .. }
                    | AjusteCerraduras { .. }
            )
        })
        .collect()
}

/// La partida guardada, para mirar o cambiar lo que desde fuera no se ve.
pub fn guardada(partida: &Partida) -> serde_json::Value {
    serde_json::from_str(&partida.exportar()).unwrap()
}

/// El orden en que se ven las opciones de la rueda que toca. Solo está en la partida guardada.
pub fn baraja(partida: &Partida) -> Baraja {
    let json = guardada(partida);
    let ruedas = match json["en_juego"]["caja"].as_str() {
        Some(caja) => &json["cajas"][caja]["ruedas"],
        None => {
            let ronda = json["en_juego"]["ronda"]
                .as_str()
                .expect("hay algo en juego");
            &json["rondas"][ronda]["ruedas"]
        }
    };
    let actual = ruedas["cola"][0].as_u64().expect("queda alguna rueda");
    let baraja = &ruedas["ruedas"][actual as usize]["baraja"];
    json::leer(&baraja.to_string()).unwrap()
}

/// Contesta al reto que hay puesto, bien o mal según se pida.
pub fn contestar(catalogo: &Catalogo, partida: &Partida, bien: bool) -> Accion {
    let id = reto_en_juego(&partida.vista(catalogo)).expect("hay un reto en juego");
    let reto = catalogo.reto(&id).unwrap();
    let correcta = soluciones(reto, baraja(partida)).unwrap().remove(0);
    Accion::Responder {
        reto: id,
        respuesta: match bien {
            true => correcta.respuesta,
            false => estropear(reto, correcta.respuesta),
        },
        seguridad: None,
        tiempo_ms: 60_000,
        compilada: None,
    }
}

/// Convierte la respuesta correcta en un fallo de los que encienden un piloto.
pub fn estropear(reto: &Reto, correcta: Respuesta) -> Respuesta {
    let otro = |indice: u8| u8::from(indice == 0);
    match correcta {
        Respuesta::Opcion { indice } => Respuesta::Opcion {
            indice: otro(indice),
        },
        Respuesta::Opciones { indices } => Respuesta::Opciones {
            indices: indices[1..].to_vec(),
        },
        Respuesta::Texto {
            panico, mensaje, ..
        } => Respuesta::Texto {
            texto: "otra cosa".into(),
            panico,
            mensaje,
        },
        Respuesta::Compila { .. } => Respuesta::NoCompila {
            motivo: 0,
            linea: matches!(
                reto.cuerpo,
                Cuerpo::Compila {
                    pide_linea: true,
                    ..
                }
            )
            .then_some(1),
        },
        Respuesta::NoCompila { .. } => Respuesta::Compila { salida: 0 },
        Respuesta::Huecos { .. } => Respuesta::Huecos {
            valores: vec!["mal".into()],
        },
        Respuesta::Orden { mut lineas } => {
            lineas.reverse();
            Respuesta::Orden { lineas }
        }
        Respuesta::Tipos { mut por_fila } => {
            por_fila[0] = "char".into();
            Respuesta::Tipos { por_fila }
        }
        Respuesta::Preguntas { mut por_pregunta } => {
            por_pregunta[0] = otro(por_pregunta[0]);
            Respuesta::Preguntas { por_pregunta }
        }
        Respuesta::Lineas { .. } => Respuesta::Lineas { lineas: vec![1] },
        Respuesta::Zonas { .. } => Respuesta::Zonas {
            valores: vec!["a".into(), "mal".into()],
        },
        // El arreglo es bueno, pero se señala otra línea.
        Respuesta::Bug { arreglo, .. } => Respuesta::Bug { linea: 1, arreglo },
        Respuesta::Brazos { .. } => Respuesta::Brazos {
            patrones: vec!["mal".into()],
        },
        Respuesta::Casillas { mut valores } => {
            for casilla in valores.iter_mut().flatten() {
                *casilla = match casilla.as_str() {
                    "—" => "dueño".into(),
                    _ => "—".into(),
                };
            }
            Respuesta::Casillas { valores }
        }
        // Un programa que no se conoce no es un fallo, así que ningún reto de estos lo usa.
        Respuesta::Programa { .. } => panic!("«con red» no hay respuestas malas"),
    }
}

/// La combinación secreta. Solo está en la partida guardada, nunca en la vista.
pub fn combinacion_secreta(partida: &Partida) -> String {
    guardada(partida)["cajas"][TAQUILLA]["taquilla"]["combinacion"]
        .as_array()
        .expect("la taquilla está empezada")
        .iter()
        .map(ToString::to_string)
        .collect()
}
