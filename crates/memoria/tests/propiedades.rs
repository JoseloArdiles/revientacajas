//! Propiedades del comprobador con guiones al azar (plan 6.9.4): 10 000 guiones sencillos, otros 10 000 programas
//! enteros y todos los escritos a mano.
//!
//! El generador es propio y determinista: cada tanda empieza siempre con la misma semilla y, si algo falla, el
//! guion sale entero en el mensaje. Son varias tandas para que corran a la vez.

mod comun;

use std::collections::BTreeMap;

use comun::programas::programa;
use comun::{Azar, casos, guiones};
use memoria::escena::{Contenido, EstadoCasillero, EstadoTaquilla, FormaTaquilla};
use memoria::guion::{Guion, Op, Paso, ResultadoDeclarado, TipoPase, Valor};
use memoria::{Escena, Resuelto, resolver};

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
    let mut anterior: Option<&Escena> = None;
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
        // 5. De un paso al siguiente, cada pieza es la misma. Un paso con varias operaciones puede quitar una cosa y
        // poner otra en su sitio, y cada vuelta de un bucle estrena bloque.
        if let (Some(antes), [op]) = (anterior, guion.pasos[k].ops.as_slice())
            && !matches!(op, Op::Recorrer { .. } | Op::Vuelta { .. })
        {
            mismas_piezas(antes, e).map_err(|que| format!("paso {}: {que}", paso.numero))?;
        }
        anterior = Some(e);
    }
    // 6. Si el programa termina, no queda ninguna taquilla sin vaciar.
    if let (None, Some(e)) = (&r.error, anterior)
        && e.bandejas.is_empty()
        && let Some(t) = e
            .taquillas
            .iter()
            .find(|t| t.estado == EstadoTaquilla::Ocupada)
    {
        return Err(format!("acaba y la taquilla {} sigue llena", t.numero));
    }
    Ok(())
}

/// Lo que sigue en su sitio conserva su `id`, que es lo que permite a la lámina deslizarlo en vez de quitarlo y
/// ponerlo. Y lo que se ha vaciado no se vuelve a llenar.
fn mismas_piezas(antes: &Escena, ahora: &Escena) -> Result<(), String> {
    for (b, b2) in antes.bandejas.iter().zip(&ahora.bandejas) {
        if b.id != b2.id {
            return Err(format!("la bandeja {} pasa a ser {}", b.id, b2.id));
        }
        for (a, a2) in b.ambitos.iter().zip(&b2.ambitos) {
            if a.id != a2.id {
                return Err(format!("el bloque {} pasa a ser {}", a.id, a2.id));
            }
            if a2.casilleros.len() < a.casilleros.len() {
                return Err(format!("desaparece un casillero del bloque {}", a.id));
            }
            for (c, c2) in a.casilleros.iter().zip(&a2.casilleros) {
                if (&c.id, &c.nombre, c.linea_declaracion)
                    != (&c2.id, &c2.nombre, c2.linea_declaracion)
                {
                    return Err(format!(
                        "{} ({}) pasa a ser {} ({})",
                        c.nombre, c.id, c2.nombre, c2.id
                    ));
                }
                let cambia = ahora.cambios.iter().any(|x| x.id == c.id);
                let (mut filas, mut filas2) = (Vec::new(), Vec::new());
                filas_de(&c.contenido, &mut filas);
                filas_de(&c2.contenido, &mut filas2);
                if !cambia && filas != filas2 {
                    return Err(format!(
                        "las filas de {} cambian de {filas:?} a {filas2:?}",
                        c.nombre
                    ));
                }
            }
        }
    }
    if ahora.taquillas.len() < antes.taquillas.len() {
        return Err("desaparece una taquilla".into());
    }
    for (t, t2) in antes.taquillas.iter().zip(&ahora.taquillas) {
        if (&t.id, t.numero) != (&t2.id, t2.numero) {
            return Err(format!("la taquilla {} pasa a ser {}", t.numero, t2.numero));
        }
        if t.estado != EstadoTaquilla::Ocupada && t.estado != t2.estado {
            return Err(format!(
                "la taquilla {} ya estaba vaciada: {:?} y luego {:?}",
                t.numero, t.estado, t2.estado
            ));
        }
    }
    for p in &antes.pases {
        if let Some(p2) = ahora.pase(&p.id)
            && (p.tipo, p.desde) != (p2.tipo, p2.desde)
        {
            return Err(format!("el pase {} cambia de tipo o de línea", p.id));
        }
    }
    let ahora = llaves(ahora);
    for (taquilla, llave) in llaves(antes) {
        if let Some(otra) = ahora.get(taquilla)
            && *otra != llave
        {
            return Err(format!("la llave de {taquilla} pasa de {llave} a {otra}"));
        }
    }
    Ok(())
}

/// Los `id` de las filas de un formulario, con los de los formularios que lleva dentro.
fn filas_de<'a>(contenido: &'a Contenido, filas: &mut Vec<&'a str>) {
    if let Contenido::Compuesto { campos, .. } = contenido {
        for c in campos {
            filas.push(&c.id);
            filas_de(&c.contenido, filas);
        }
    }
}

/// La llave de cada taquilla, esté donde esté: en un casillero, en un campo o dentro de otra taquilla.
fn llaves(e: &Escena) -> BTreeMap<&str, &str> {
    fn apuntar<'a>(contenido: &'a Contenido, llaves: &mut BTreeMap<&'a str, &'a str>) {
        match contenido {
            Contenido::Llave { llave, taquilla } => {
                llaves.insert(taquilla, llave);
            }
            Contenido::Compuesto { campos, .. } => {
                campos.iter().for_each(|c| apuntar(&c.contenido, llaves));
            }
            _ => {}
        }
    }
    let mut todas = BTreeMap::new();
    e.casilleros()
        .for_each(|c| apuntar(&c.contenido, &mut todas));
    for t in &e.taquillas {
        match &t.forma {
            FormaTaquilla::Texto { .. } => {}
            FormaTaquilla::Estante { elementos } => {
                elementos.iter().for_each(|c| apuntar(c, &mut todas));
            }
            FormaTaquilla::Guardarropa { perchas } => {
                for p in perchas {
                    apuntar(&p.clave, &mut todas);
                    apuntar(&p.valor, &mut todas);
                }
            }
        }
    }
    todas
}

/// Cuántos guiones comprueba cada una de las cuatro tandas: 10 000 entre todas.
const POR_TANDA: usize = 2_500;

/// Guiones de variables sueltas y bloques. Muchos están mal escritos (usan variables que no existen...): esos los
/// rechaza el motor y no cuentan.
fn tanda_sencilla(semilla: u64) {
    let mut azar = Azar::nuevo(semilla);
    let (mut intentos, mut resueltos, mut con_error) = (0, 0, 0);
    while resueltos < POR_TANDA {
        intentos += 1;
        assert!(
            intentos < 40 * POR_TANDA,
            "de {intentos} guiones al azar solo se pudieron resolver {resueltos}"
        );
        let guion = guion_al_azar(&mut azar);
        let Ok(r) = resolver(&guion) else { continue };
        resueltos += 1;
        con_error += usize::from(r.error.is_some());
        comprobar_todo(&guion, &r, true);
    }
    println!("{resueltos} guiones de {intentos}, {con_error} con un error del Escribano");
}

/// Programas enteros, con funciones, formularios, estantes y pases que salen de otros.
fn tanda_de_programas(semilla: u64) {
    let mut azar = Azar::nuevo(semilla);
    let (mut rechazados, mut resueltos, mut con_error) = (0, 0, 0);
    while resueltos < POR_TANDA {
        let guion = programa(&mut azar);
        let Ok(r) = resolver(&guion) else {
            rechazados += 1;
            assert!(rechazados < 10, "{}", guion.codigo);
            continue;
        };
        resueltos += 1;
        con_error += usize::from(r.error.is_some());
        comprobar_todo(&guion, &r, false);
        comprobar_colas(&mut azar, &guion, &r);
    }
    println!("{resueltos} programas, {con_error} con un error del Escribano");
}

fn comprobar_todo(guion: &Guion, r: &Resuelto, solo_variables: bool) {
    // 0. Determinista: el mismo guion da siempre lo mismo.
    assert_eq!(resolver(guion).as_ref(), Ok(r), "{}", guion.codigo);
    if let Err(problema) = comprobar(guion, r, solo_variables) {
        panic!("{problema}\n{}\n{:#?}", guion.codigo, guion.pasos);
    }
}

/// Lo que haya delante no cambia las reglas: detrás de cualquier programa que vaya bien se puede seguir, y el
/// comprobador dice lo de siempre de lo que se añade.
fn comprobar_colas(azar: &mut Azar, guion: &Guion, r: &Resuelto) {
    let bien = r.pasos.iter().position(|p| p.error.is_some());
    // Al menos el paso que entra en `main`, y nunca el que sale de ella.
    let bien = bien.unwrap_or(r.pasos.len() - 1).max(1);
    let hasta = 1 + azar.hasta(bien as u64) as usize;
    let mut principio = guion.clone();
    principio.pasos.truncate(hasta);
    // Lo que hay en la memoria en un paso no depende de los que vengan detrás.
    let solo = resolver(&principio).unwrap_or_else(|e| panic!("{e}\n{}", guion.codigo));
    for (a, b) in solo.pasos.iter().zip(&r.pasos) {
        let (a, b) = (&a.escena, &b.escena);
        assert_eq!(
            (&a.bandejas, &a.taquillas),
            (&b.bandejas, &b.taquillas),
            "{}",
            guion.codigo
        );
    }

    let obra = |azar: &mut Azar| match azar.hasta(2) {
        0 => TipoPase::Visita,
        _ => TipoPase::Obra,
    };
    let (primero, segundo) = (obra(azar), obra(azar));
    let prestar = |a: &str, tipo| Op::Prestar {
        de: "cola".into(),
        a: Some(a.into()),
        tipo,
        elemento: None,
        tramo: None,
        motivo: None,
    };
    let declarar = |valor| Op::Declarar {
        variable: "cola".into(),
        tipo: None,
        mutable: true,
        valor: Some(valor),
        capacidad: None,
    };
    let usar = |variable: &str| Op::Usar {
        variable: variable.into(),
    };
    let choque = match (primero, segundo) {
        (TipoPase::Visita, TipoPase::Visita) => None,
        (TipoPase::Obra, TipoPase::Obra) => Some(("E0499", 3, 2)),
        _ => Some(("E0502", 3, 2)),
    };
    let texto = || declarar(Valor::Texto("oro".into()));
    let mover = Op::Mover {
        de: "cola".into(),
        a: "otra".into(),
        mas: None,
        mutable: false,
    };
    let copiar = Op::Copiar {
        de: "cola".into(),
        a: "otra".into(),
        mutable: false,
    };
    // Lo que se añade y lo que se espera: el código, la línea en la que para y la otra que señala, desde la primera
    // de la cola.
    let colas = [
        (vec![texto(), mover, usar("cola")], Some(("E0382", 3, 2))),
        (vec![declarar(Valor::Entero(5)), copiar, usar("cola")], None),
        // Un pase que ya no se usa no estorba.
        (
            vec![texto(), prestar("uno", primero), prestar("dos", segundo)],
            None,
        ),
        (
            vec![
                texto(),
                prestar("uno", primero),
                prestar("dos", segundo),
                usar("uno"),
            ],
            choque,
        ),
    ];
    for (ops, espera) in colas {
        let mut entero = principio.clone();
        for (n, op) in ops.iter().enumerate() {
            entero.pasos.push(Paso {
                linea: 501 + n as u16,
                ops: vec![op.clone()],
                narracion: "Cola.".into(),
                hipotesis: None,
                supuesta: None,
                otra_vez: false,
            });
        }
        let dice = resolver(&entero).unwrap_or_else(|e| panic!("{e}\n{}\n{ops:#?}", guion.codigo));
        let dice = dice.error.map(|e| (e.codigo, e.linea, e.relacionadas));
        let bien = match (&dice, espera) {
            (None, None) => true,
            (Some((codigo, linea, relacionadas)), Some((toca, donde, otra))) => {
                codigo == toca && *linea == 500 + donde && relacionadas.contains(&(500 + otra))
            }
            _ => false,
        };
        assert!(
            bien,
            "detrás de {hasta} pasos: dice {dice:?} y tocaba {espera:?}\n{}\n{ops:#?}",
            guion.codigo
        );
    }
}

#[test]
fn propiedades_del_comprobador_con_guiones_al_azar_1() {
    tanda_sencilla(42);
}

#[test]
fn propiedades_del_comprobador_con_guiones_al_azar_2() {
    tanda_sencilla(43);
}

#[test]
fn propiedades_del_comprobador_con_guiones_al_azar_3() {
    tanda_sencilla(44);
}

#[test]
fn propiedades_del_comprobador_con_guiones_al_azar_4() {
    tanda_sencilla(45);
}

#[test]
fn propiedades_del_comprobador_con_programas_al_azar_1() {
    tanda_de_programas(1);
}

#[test]
fn propiedades_del_comprobador_con_programas_al_azar_2() {
    tanda_de_programas(2);
}

#[test]
fn propiedades_del_comprobador_con_programas_al_azar_3() {
    tanda_de_programas(3);
}

#[test]
fn propiedades_del_comprobador_con_programas_al_azar_4() {
    tanda_de_programas(4);
}

/// Las mismas propiedades, en los programas escritos a mano: ahí están todas las operaciones, también las que los
/// generadores no usan (*closures*, mapas, bucles…).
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
