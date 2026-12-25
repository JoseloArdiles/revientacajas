//! Propiedades del comprobador con guiones al azar (plan 6.9.4).
//!
//! El plan pide `proptest`. Para el *spike* basta un generador propio y determinista (siempre la
//! misma semilla): no añade dependencias y, si algo falla, el guion que falla sale entero en el
//! mensaje. Pasar a `proptest` más adelante da además la reducción automática del caso.

mod comun;

use comun::{Azar, casos, guiones};
use memoria::escena::{Contenido, EstadoCasillero, EstadoTaquilla};
use memoria::guion::{Guion, Op, Paso, ResultadoDeclarado, TipoPase, Valor};
use memoria::{Resuelto, resolver};

const NOMBRES: [&str; 6] = ["botin", "maleta", "plano", "pase", "vistazo", "copia"];

fn guion_al_azar(azar: &mut Azar) -> Guion {
    // Los nombres visibles en cada bloque abierto, para que casi todas las operaciones usen
    // variables que existen (si no, el motor rechaza el guion y no se prueba nada).
    let mut bloques: Vec<Vec<String>> = vec![Vec::new()];
    let nuevo = |azar: &mut Azar| NOMBRES[azar.hasta(NOMBRES.len() as u64) as usize].to_string();
    let existente = |azar: &mut Azar, bloques: &Vec<Vec<String>>| {
        let todos: Vec<&String> = bloques.iter().flatten().collect();
        if todos.is_empty() {
            "nadie".to_string()
        } else {
            todos[azar.hasta(todos.len() as u64) as usize].clone()
        }
    };
    let mut pasos = vec![Paso {
        linea: 1,
        ops: vec![Op::Entrar {
            funcion: "main".into(),
            argumentos: Vec::new(),
            firma: None,
        }],
        narracion: "Empieza.".into(),
        hipotesis: None,
        supuesta: None,
        otra_vez: false,
    }];
    let n = 4 + azar.hasta(10);
    for i in 0..n {
        let op = match azar.hasta(10) {
            0 | 1 => {
                let v = nuevo(azar);
                bloques.last_mut().unwrap().push(v.clone());
                Op::Declarar {
                    variable: v,
                    tipo: None,
                    mutable: azar.hasta(2) == 0,
                    valor: Some(Valor::Texto("oro".into())),
                    capacidad: None,
                }
            }
            2 => {
                let de = existente(azar, &bloques);
                let a = nuevo(azar);
                bloques.last_mut().unwrap().push(a.clone());
                Op::Mover {
                    de,
                    a,
                    mas: None,
                    mutable: false,
                }
            }
            3 | 4 => {
                let de = existente(azar, &bloques);
                let a = (azar.hasta(3) > 0).then(|| nuevo(azar));
                if let Some(a) = &a {
                    bloques.last_mut().unwrap().push(a.clone());
                }
                Op::Prestar {
                    de,
                    a,
                    tipo: if azar.hasta(2) == 0 {
                        TipoPase::Visita
                    } else {
                        TipoPase::Obra
                    },
                    elemento: None,
                    tramo: None,
                    motivo: None,
                }
            }
            5 | 6 => Op::Usar {
                variable: existente(azar, &bloques),
            },
            7 => {
                bloques.push(Vec::new());
                Op::AbrirAmbito
            }
            8 if bloques.len() > 1 => {
                bloques.pop();
                Op::CerrarAmbito
            }
            _ => {
                let de = existente(azar, &bloques);
                let a = nuevo(azar);
                bloques.last_mut().unwrap().push(a.clone());
                Op::Clonar {
                    de,
                    a,
                    mutable: false,
                }
            }
        };
        pasos.push(Paso {
            linea: i as u16 + 2,
            ops: vec![op],
            narracion: "Paso.".into(),
            hipotesis: None,
            supuesta: None,
            otra_vez: false,
        });
    }
    Guion {
        id: "G00-azar".into(),
        titulo: "Azar".into(),
        escena: "memoria".into(),
        codigo: String::new(),
        resultado: ResultadoDeclarado::Compila { salida: None },
        sonda: None,
        simplificado: None,
        optimizado: false,
        lineas_sin_paso: Vec::new(),
        archivos: Vec::new(),
        pasos,
    }
}

/// Comprueba las propiedades en cada paso **antes** del primer error (después, la lámina dibuja
/// «lo que vendría después» sin comprobar nada).
fn comprobar(guion: &Guion, r: &Resuelto, solo_variables: bool) -> Result<(), String> {
    let mut anterior: Option<&memoria::Escena> = None;
    for paso in &r.pasos {
        if paso.error.is_some() || paso.despues_del_error {
            break;
        }
        let e = &paso.escena;
        let k = paso.numero - 1;
        // 1. Nunca hay dos pases de obra vivos sobre el mismo casillero. Con campos separados y con
        // pases que salen de otros sí que puede haberlos: eso ya se compara con `rustc`.
        for c in e.casilleros().filter(|_| solo_variables) {
            let obras = e
                .pases_vivos_sobre(c, k)
                .iter()
                .filter(|p| p.tipo == TipoPase::Obra)
                .count();
            if obras > 1 {
                return Err(format!(
                    "paso {}: {obras} pases de obra sobre {}",
                    paso.numero, c.nombre
                ));
            }
            // Y si hay uno de obra, no hay ninguno de visita.
            let todos = e.pases_vivos_sobre(c, k).len();
            if obras == 1 && todos > 1 {
                return Err(format!(
                    "paso {}: obra y visita a la vez sobre {}",
                    paso.numero, c.nombre
                ));
            }
        }
        // 2. Cada taquilla tiene como mucho una llave; un casillero movido no tiene llave.
        for t in &e.taquillas {
            let llaves = e
                .casilleros()
                .filter(|c| matches!(&c.contenido, Contenido::Llave { taquilla, .. } if *taquilla == t.id))
                .count();
            if llaves > 1 {
                return Err(format!(
                    "paso {}: la taquilla {} tiene {llaves} llaves",
                    paso.numero, t.numero
                ));
            }
        }
        for c in e.casilleros() {
            if matches!(c.estado, EstadoCasillero::Movido { .. })
                && !matches!(c.contenido, Contenido::Nada)
            {
                return Err(format!(
                    "paso {}: {} está movido y aún guarda algo",
                    paso.numero, c.nombre
                ));
            }
        }
        // 3. Una taquilla vaciada no tiene pases vivos que la miren a través de su dueño.
        for t in e
            .taquillas
            .iter()
            .filter(|t| matches!(t.estado, EstadoTaquilla::Vaciada { .. }))
        {
            let mirada = e.pases.iter().any(|p| {
                p.vivo
                    && p.paso_final > k
                    && matches!(&p.sobre, memoria::escena::Destino::Elemento { taquilla, .. } if *taquilla == t.id)
            });
            if mirada {
                return Err(format!(
                    "paso {}: la taquilla {} vaciada sigue mirada",
                    paso.numero, t.numero
                ));
            }
        }
        // 4. Al cerrar un bloque, las taquillas se vacían en orden inverso al de declaración. (Las que
        // cuelgan de un campo o de otra taquilla las comprueban la sonda y `rustc`.)
        if solo_variables
            && let (Some(antes), [Op::CerrarAmbito]) = (anterior, guion.pasos[k].ops.as_slice())
        {
            let bloque = antes.bandejas.last().and_then(|b| b.ambitos.last());
            let esperado: Vec<&str> = bloque
                .map(|a| {
                    a.casilleros
                        .iter()
                        .rev()
                        .filter(|c| c.estado == EstadoCasillero::Vivo)
                        .filter_map(|c| match &c.contenido {
                            Contenido::Llave { taquilla, .. } => Some(taquilla.as_str()),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let vaciadas: Vec<&str> = e
                .cambios
                .iter()
                .filter(|c| c.id.starts_with('t'))
                .map(|c| c.id.as_str())
                .collect();
            if esperado != vaciadas {
                return Err(format!(
                    "paso {}: se vacían {vaciadas:?} y tocaba {esperado:?}",
                    paso.numero
                ));
            }
        }
        anterior = Some(e);
    }
    Ok(())
}

#[test]
fn propiedades_del_comprobador_con_guiones_al_azar() {
    let mut azar = Azar::nuevo(42);
    let mut resueltos = 0;
    for intento in 0..2000 {
        let guion = guion_al_azar(&mut azar);
        // Muchos guiones al azar están mal escritos (usan variables que no existen...): esos los
        // rechaza el motor y no cuentan.
        let Ok(r) = resolver(&guion) else { continue };
        resueltos += 1;
        // 5. Determinista: el mismo guion da siempre lo mismo.
        assert_eq!(resolver(&guion).unwrap(), r, "intento {intento}");
        if let Err(problema) = comprobar(&guion, &r, true) {
            panic!("intento {intento}: {problema}\n{guion:#?}");
        }
    }
    assert!(
        resueltos > 300,
        "solo {resueltos} guiones al azar se pudieron resolver"
    );
    println!("{resueltos} guiones al azar resueltos y comprobados");
}

/// Las mismas propiedades, en los programas escritos a mano: ahí están todas las operaciones, que
/// el generador de arriba no usa (préstamos de partes, `Vec`, funciones, *closures*…).
#[test]
fn propiedades_del_comprobador_con_los_guiones_escritos() {
    let mut vistos = 0;
    let del_juego = guiones().into_iter().map(|(_, g)| g);
    for guion in del_juego.chain(casos().into_iter().map(|(g, _)| g)) {
        let r = resolver(&guion).unwrap_or_else(|e| panic!("{}: {e}", guion.id));
        assert_eq!(resolver(&guion).unwrap(), r, "{}", guion.id);
        if let Err(problema) = comprobar(&guion, &r, false) {
            panic!("{}: {problema}", guion.id);
        }
        vistos += 1;
    }
    assert!(vistos > 130, "solo hay {vistos} guiones escritos");
}
