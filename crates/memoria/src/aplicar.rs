//! `aplicar`: una operación sobre la escena, con el comprobador de préstamos de juguete
//! (plan 6.9.3 y 6.9.4).
//!
//! Cada operación hace dos cosas, en este orden:
//!
//! 1. **Comprueba** las reglas de propiedad y préstamo, como el Escribano: ¿se movió ya esa
//!    llave?, ¿hay un pase de obra vivo?... Si algo falla, prepara el error con el mismo código,
//!    la misma línea principal y las mismas líneas relacionadas que `rustc`.
//! 2. **Cambia** la escena: casilleros nuevos, llaves que pasan de mano, taquillas que se vacían...
//!
//! Aunque haya error, el cambio se hace igual. Así la lámina puede dibujar el choque (los dos pases
//! de obra a la vez) y los pasos de «Lo que vendría después», que hacen falta para entender el
//! error.
//!
//! ## Qué significa «vivo» (préstamos no léxicos, NLL)
//!
//! Un pase vive desde que se crea hasta su **último uso**, no hasta la `}`. Ese último uso lo
//! calcula antes [`crate::vidas`] recorriendo el guion entero, y llega aquí en
//! [`Contexto::fin_del_pase`]. Un pase está vivo en el paso `k` si su `paso_final` es `k` o
//! posterior.

use crate::escena::{
    Ambito, Bandeja, Cambio, Casillero, Contenido, Destino, ErrorPrestamo, Escena, EstadoCasillero,
    EstadoTaquilla, FormaTaquilla, Id, Pase, Taquilla, es_copia,
};
use crate::guion::{Op, TipoPase, Valor};

/// Lo que `aplicar` necesita saber además de la escena.
#[derive(Debug, Clone, Copy)]
pub struct Contexto {
    /// Índice del paso (desde 0).
    pub paso: usize,
    /// Línea del código del paso.
    pub linea: u16,
    /// Para `prestar`: el paso y la línea del último uso del pase que se crea (NLL).
    pub fin_del_pase: Option<(usize, u16)>,
    /// `true` después del primer error: se dibuja «lo que vendría después» sin comprobar nada,
    /// porque el Escribano ya paró.
    pub sin_comprobar: bool,
}

/// Por qué no se pudo aplicar una operación.
#[derive(Debug, Clone, PartialEq)]
pub enum Fallo {
    /// El programa no compila: el Escribano para aquí. `escena` es como quedaría la memoria si la
    /// operación siguiera adelante, para dibujar el choque.
    Prestamo {
        error: ErrorPrestamo,
        escena: Box<Escena>,
    },
    /// El guion está mal escrito: una variable que no existe, `mover` un tipo `Copy`...
    /// No es un error del programa sino del autor: lo para la CI.
    Guion(String),
}

/// Aplica `op` a una copia de `escena` y devuelve la escena nueva.
///
/// Es una función pura: no cambia `escena` y, con los mismos datos, da siempre lo mismo.
pub fn aplicar(escena: &Escena, op: &Op, ctx: &Contexto) -> Result<Escena, Box<Fallo>> {
    let mut e = escena.clone();
    let error = match op {
        Op::Entrar { funcion } => {
            entrar(&mut e, funcion, ctx);
            None
        }
        Op::AbrirAmbito => abrir_ambito(&mut e, ctx)?,
        Op::CerrarAmbito => cerrar_ambito(&mut e, ctx)?,
        Op::Declarar {
            variable,
            tipo,
            mutable,
            valor,
        } => {
            declarar(
                &mut e,
                variable,
                tipo.as_deref(),
                *mutable,
                valor.as_ref(),
                ctx,
            )?;
            None
        }
        Op::Asignar { variable, valor } => asignar(&mut e, variable, valor, ctx)?,
        Op::Mover { de, a, mutable } => mover(&mut e, de, a, *mutable, ctx)?,
        Op::Copiar { de, a } => copiar(&mut e, de, a, ctx)?,
        Op::Clonar { de, a } => clonar(&mut e, de, a, ctx)?,
        Op::Prestar {
            de,
            a,
            tipo,
            elemento,
            motivo,
        } => prestar(
            &mut e,
            de,
            a.as_deref(),
            *tipo,
            *elemento,
            motivo.as_deref(),
            ctx,
        )?,
        Op::Usar { variable } => usar(&mut e, variable, ctx)?,
        Op::Modificar {
            variable,
            nuevo,
            capacidad,
        } => modificar(&mut e, variable, nuevo, *capacidad, ctx)?,
        Op::Imprimir { texto } => {
            e.terminal.push(texto.clone());
            None
        }
    };
    match error {
        Some(error) if !ctx.sin_comprobar => {
            e.conflicto = Some(error.clone());
            Err(Box::new(Fallo::Prestamo {
                error,
                escena: Box::new(e),
            }))
        }
        _ => Ok(e),
    }
}

// ---------------------------------------------------------------------------------------------
// Ayudas
// ---------------------------------------------------------------------------------------------

/// Un error del autor del guion.
fn guion<T>(mensaje: impl Into<String>) -> Result<T, Box<Fallo>> {
    Err(Box::new(Fallo::Guion(mensaje.into())))
}

/// El casillero visible con ese nombre, copiado para poder cambiar la escena mientras se mira.
fn buscar(e: &Escena, nombre: &str) -> Result<Casillero, Box<Fallo>> {
    match e.buscar(nombre) {
        Some(c) => Ok(c.clone()),
        None => guion(format!(
            "`{nombre}` no está declarada en la bandeja actual: falta un `declarar` antes"
        )),
    }
}

/// Construye un error del Escribano con las líneas relacionadas ordenadas y sin repetir.
fn error(
    codigo: &str,
    linea: u16,
    relacionadas: &[u16],
    mensaje: String,
    culpable: &Casillero,
    piezas: Vec<Id>,
) -> Option<ErrorPrestamo> {
    // En orden y sin repetir. Con `sort`, estas tres líneas pesarían 2 KB en el WASM.
    let mut en_orden: Vec<u16> = Vec::new();
    for &otra in relacionadas.iter().filter(|&&l| l != linea) {
        if let Err(sitio) = en_orden.binary_search(&otra) {
            en_orden.insert(sitio, otra);
        }
    }
    Some(ErrorPrestamo {
        codigo: codigo.into(),
        linea,
        relacionadas: en_orden,
        mensaje,
        culpable: Some(culpable.id.clone()),
        piezas_relacionadas: piezas,
    })
}

/// E0382: usar, mover o prestar algo cuya llave ya se entregó. Relacionadas: donde se movió y
/// donde se declaró (la marca «move occurs because ... does not implement the `Copy` trait»).
fn comprobar_movido(e: &Escena, c: &Casillero, ctx: &Contexto) -> Option<ErrorPrestamo> {
    let EstadoCasillero::Movido { linea: movido } = c.estado else {
        return None;
    };
    // La pieza relacionada: el casillero que se quedó con la llave.
    let piezas = match &c.contenido {
        Contenido::Nada => e
            .casilleros()
            .filter(|otro| otro.linea_declaracion == movido && otro.id != c.id)
            .map(|otro| otro.id.clone())
            .collect(),
        _ => Vec::new(),
    };
    error(
        "E0382",
        ctx.linea,
        &[movido, c.linea_declaracion],
        format!(
            "Artículo E0382: `{}` se usa en la línea {}, pero entregó su llave en la línea {movido}.",
            c.nombre, ctx.linea
        ),
        c,
        piezas,
    )
}

/// E0381: usar un `let x;` que todavía no tiene valor. **Sin verificar con `rustc`** (plan 6.9.4).
fn comprobar_sin_valor(c: &Casillero, ctx: &Contexto) -> Option<ErrorPrestamo> {
    if c.estado != EstadoCasillero::SinValor {
        return None;
    }
    error(
        "E0381",
        ctx.linea,
        &[c.linea_declaracion],
        format!(
            "Artículo E0381: `{}` se usa antes de tener valor.",
            c.nombre
        ),
        c,
        Vec::new(),
    )
}

/// Las líneas de la cinta de un pase vivo: donde nace y donde se usa por última vez.
fn cinta(p: &Pase) -> [u16; 2] {
    [p.desde, p.ultimo_uso]
}

/// Las piezas de un pase: el propio pase y, si lo guarda una variable, su casillero.
fn piezas_del_pase(p: &Pase) -> Vec<Id> {
    let mut piezas = vec![p.id.clone()];
    if let Some(t) = &p.titular {
        piezas.push(t.clone());
    }
    piezas
}

/// Qué artículo da pedir un pase `nuevo` mientras otro pase `vivo` sigue en uso sobre el mismo
/// casillero. `None`: se pueden tener a la vez (el núcleo de la regla, plan 6.9.4).
pub fn choque(vivo: TipoPase, nuevo: TipoPase) -> Option<&'static str> {
    match (vivo, nuevo) {
        (TipoPase::Visita, TipoPase::Visita) => None,
        (TipoPase::Obra, TipoPase::Obra) => Some("E0499"),
        _ => Some("E0502"),
    }
}

/// E0499 o E0502: pedir un pase `tipo` sobre `c` con otro pase vivo que choca.
fn comprobar_choque(
    e: &Escena,
    c: &Casillero,
    tipo: TipoPase,
    ctx: &Contexto,
) -> Option<ErrorPrestamo> {
    for p in e.pases_vivos_sobre(c, ctx.paso) {
        let Some(codigo) = choque(p.tipo, tipo) else {
            continue;
        };
        let quien = titular_de(e, p);
        let mensaje = if codigo == "E0499" {
            format!(
                "Artículo E0499: no puede haber dos pases de obra vivos sobre `{}`. El {quien}, de la línea {}, se usa todavía en la línea {}.",
                c.nombre, p.desde, p.ultimo_uso
            )
        } else {
            let (viejo, nuevo) = match p.tipo {
                TipoPase::Visita => ("de visita", "de obra"),
                TipoPase::Obra => ("de obra", "de visita"),
            };
            format!(
                "Artículo E0502: no se puede dar un pase {nuevo} sobre `{}` mientras el {quien} (pase {viejo}, línea {}) se usa todavía en la línea {}.",
                c.nombre, p.desde, p.ultimo_uso
            )
        };
        return error(codigo, ctx.linea, &cinta(p), mensaje, c, piezas_del_pase(p));
    }
    None
}

/// «pase de `pase_a`» o «pase temporal».
fn titular_de(e: &Escena, p: &Pase) -> String {
    match p.titular.as_deref().and_then(|t| e.casillero(t)) {
        Some(c) => format!("pase de `{}`", c.nombre),
        None => "pase temporal".into(),
    }
}

/// Mete un casillero nuevo en el ámbito de arriba. Si ya había otro con ese nombre, lo tapa.
fn nuevo_casillero(e: &mut Escena, mut c: Casillero) -> Result<Id, Box<Fallo>> {
    let nombre = c.nombre.clone();
    if e.bandejas.is_empty() {
        return guion(format!(
            "`{nombre}` se declara fuera de una función: falta `entrar` antes"
        ));
    }
    if let Some(viejo) = e.buscar(&nombre).map(|v| v.id.clone())
        && let Some(viejo) = e.casillero_mut(&viejo)
    {
        viejo.tapado = true;
    }
    if c.id.is_empty() {
        c.id = e.nuevo_id('c');
    }
    let id = c.id.clone();
    let bandeja = e.bandejas.last_mut().expect("hay bandeja");
    let ambito = bandeja
        .ambitos
        .last_mut()
        .expect("una bandeja tiene su ámbito");
    ambito.casilleros.push(c);
    Ok(id)
}

/// Una taquilla nueva con `valor` dentro. Devuelve la taquilla y la llave.
fn nueva_taquilla(e: &mut Escena, valor: &Valor) -> Option<(Id, Id, u16)> {
    let forma = forma_de(valor)?;
    let id = e.nuevo_id('t');
    let llave = e.nuevo_id('l');
    let numero = e.siguiente_numero_de_taquilla();
    let ocupado = ocupado(&forma);
    e.taquillas.push(Taquilla {
        id: id.clone(),
        numero,
        forma,
        ocupado,
        // Con `String::from` y `vec!`, la capacidad es la longitud en rustc 1.100 [verificado con
        // una sonda en el plan, 6.9.3].
        capacidad: Some(ocupado),
        estado: EstadoTaquilla::Ocupada,
    });
    Some((id, llave, numero))
}

/// La forma de la taquilla de un valor, o `None` si el valor vive en la bandeja.
fn forma_de(valor: &Valor) -> Option<FormaTaquilla> {
    match valor {
        Valor::Texto(t) => Some(FormaTaquilla::Texto { texto: t.clone() }),
        Valor::Lista(l) => Some(FormaTaquilla::Estante {
            elementos: l.iter().map(|n| n.to_string()).collect(),
        }),
        _ => None,
    }
}

fn ocupado(forma: &FormaTaquilla) -> usize {
    match forma {
        FormaTaquilla::Texto { texto } => texto.len(),
        FormaTaquilla::Estante { elementos } => elementos.len(),
    }
}

/// Vacía la taquilla (libera la memoria).
fn vaciar(e: &mut Escena, taquilla: &str, linea: u16) -> Option<u16> {
    let t = e.taquilla_mut(taquilla)?;
    if t.estado != EstadoTaquilla::Ocupada {
        return None;
    }
    t.estado = EstadoTaquilla::Vaciada { linea };
    let numero = t.numero;
    e.cambios.push(Cambio {
        id: taquilla.into(),
        texto: format!("La taquilla {numero:02} se vacía."),
    });
    Some(numero)
}

fn cambio(e: &mut Escena, id: &str, texto: String) {
    e.cambios.push(Cambio {
        id: id.into(),
        texto,
    });
}

// ---------------------------------------------------------------------------------------------
// Las operaciones
// ---------------------------------------------------------------------------------------------

fn entrar(e: &mut Escena, funcion: &str, ctx: &Contexto) {
    let id = e.nuevo_id('b');
    let ambito = e.nuevo_id('a');
    e.bandejas.push(Bandeja {
        id: id.clone(),
        funcion: funcion.into(),
        ambitos: vec![Ambito {
            id: ambito,
            linea_apertura: ctx.linea,
            casilleros: Vec::new(),
        }],
    });
    cambio(
        e,
        &id,
        format!("Empieza `{funcion}`: su bandeja se pone encima del mostrador."),
    );
}

fn abrir_ambito(e: &mut Escena, ctx: &Contexto) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let id = e.nuevo_id('a');
    let Some(bandeja) = e.bandejas.last_mut() else {
        return guion("`abrir_ambito` fuera de una función: falta `entrar` antes");
    };
    bandeja.ambitos.push(Ambito {
        id: id.clone(),
        linea_apertura: ctx.linea,
        casilleros: Vec::new(),
    });
    cambio(e, &id, "Se abre un bloque dentro de la bandeja.".into());
    Ok(None)
}

/// Cierra el bloque más interno. Antes, E0597: un pase a algo de dentro que se usa después.
fn cerrar_ambito(e: &mut Escena, ctx: &Contexto) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let Some(bandeja) = e.bandejas.last() else {
        return guion("`cerrar_ambito` sin ningún bloque abierto");
    };
    let ambito = bandeja
        .ambitos
        .last()
        .expect("una bandeja tiene su ámbito")
        .clone();

    // 1. E0597: algo de este bloque tiene un pase que sigue vivo **después** de este paso.
    let mut fallo = None;
    for c in ambito.casilleros.iter().rev() {
        let sobrevive = e
            .pases_vivos_sobre(c, ctx.paso)
            .into_iter()
            .find(|p| p.paso_final > ctx.paso);
        if let Some(p) = sobrevive {
            let quien = titular_de(e, p);
            fallo = error(
                "E0597",
                p.desde,
                &[c.linea_declaracion, ctx.linea, p.ultimo_uso],
                format!(
                    "Artículo E0597: `{}` se libera al cerrar el bloque en la línea {}, pero el {quien} se usa todavía en la línea {}.",
                    c.nombre, ctx.linea, p.ultimo_uso
                ),
                c,
                piezas_del_pase(p),
            );
            break;
        }
    }

    // 2. Vaciar, en orden inverso al de declaración, las taquillas de quien aún tiene la llave.
    for c in ambito.casilleros.iter().rev() {
        if let (EstadoCasillero::Vivo, Contenido::Llave { taquilla, .. }) =
            (&c.estado, &c.contenido)
        {
            let taquilla = taquilla.clone();
            vaciar(e, &taquilla, ctx.linea);
        }
    }
    // Los pases que guardaban las variables del bloque desaparecen con ellas.
    let ids: Vec<&Id> = ambito.casilleros.iter().map(|c| &c.id).collect();
    e.pases
        .retain(|p| !p.titular.as_ref().is_some_and(|t| ids.contains(&t)));

    let bandeja = e.bandejas.last_mut().expect("hay bandeja");
    bandeja.ambitos.pop();
    if bandeja.ambitos.is_empty() {
        let bandeja = e.bandejas.pop().expect("hay bandeja");
        cambio(
            e,
            &bandeja.id,
            format!(
                "Termina `{}`: su bandeja se retira del mostrador.",
                bandeja.funcion
            ),
        );
    } else {
        cambio(e, &ambito.id, "Se cierra el bloque.".into());
    }
    Ok(fallo)
}

fn declarar(
    e: &mut Escena,
    variable: &str,
    tipo: Option<&str>,
    mutable: bool,
    valor: Option<&Valor>,
    ctx: &Contexto,
) -> Result<(), Box<Fallo>> {
    let tipo = match (tipo, valor) {
        (Some(t), _) => t.to_string(),
        (None, Some(v)) => v.tipo_por_defecto().to_string(),
        (None, None) => {
            return guion(format!(
                "`let {variable};` sin valor necesita `tipo`: el motor no lo puede deducir"
            ));
        }
    };
    let (contenido, frase) = match valor {
        None => (
            Contenido::Nada,
            format!("`{variable}` ({tipo}) tiene casillero, pero todavía no tiene valor."),
        ),
        Some(v) => match nueva_taquilla(e, v) {
            Some((taquilla, llave, numero)) => {
                let detalle = describir_taquilla(e, &taquilla);
                cambio(e, &taquilla, String::new());
                cambio(e, &llave, String::new());
                (
                    Contenido::Llave { llave, taquilla },
                    format!(
                        "`{variable}` ({tipo}) es dueño de la taquilla {numero:02}: {detalle}. En la bandeja solo queda la llave."
                    ),
                )
            }
            None => (
                Contenido::Valor {
                    texto: v.como_texto(),
                },
                format!(
                    "`{variable}` ({tipo}) guarda {} en la bandeja.",
                    v.como_texto()
                ),
            ),
        },
    };
    let con_valor = valor.is_some();
    let copia = es_copia(&tipo);
    let id = nuevo_casillero(
        e,
        Casillero {
            id: String::new(),
            nombre: variable.into(),
            tipo,
            mutable,
            copia,
            estado: if con_valor {
                EstadoCasillero::Vivo
            } else {
                EstadoCasillero::SinValor
            },
            tapado: false,
            contenido,
            linea_declaracion: ctx.linea,
            linea_valor: con_valor.then_some(ctx.linea),
        },
    )?;
    cambio(e, &id, frase);
    Ok(())
}

/// ««lingotes», 8 de 8 bytes» o «un estante con [100, 250], 2 de 2 huecos». Sin capacidad
/// comprobada por una sonda, «capacidad: suficiente».
fn describir_taquilla(e: &Escena, id: &str) -> String {
    let Some(t) = e.taquilla(id) else {
        return String::new();
    };
    let (que, unidad) = match &t.forma {
        FormaTaquilla::Texto { texto } => (format!("«{texto}»"), "bytes"),
        FormaTaquilla::Estante { elementos } => (
            format!("un estante con [{}]", elementos.join(", ")),
            "huecos",
        ),
    };
    match t.capacidad {
        Some(c) => format!("{que}, {} de {c} {unidad}", t.ocupado),
        None => format!("{que}, {} {unidad} (capacidad: suficiente)", t.ocupado),
    }
}

fn asignar(
    e: &mut Escena,
    variable: &str,
    valor: &Valor,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, variable)?;
    // E0384: dar valor otra vez a un casillero lacrado (sin `mut`).
    let mut fallo = None;
    if c.estado != EstadoCasillero::SinValor && !c.mutable {
        let primera = c.linea_valor.unwrap_or(c.linea_declaracion);
        fallo = error(
            "E0384",
            ctx.linea,
            &[primera],
            format!(
                "Artículo E0384: `{variable}` ya recibió valor en la línea {primera} y su casillero está lacrado (no es `mut`)."
            ),
            &c,
            Vec::new(),
        );
    }
    // E0506: cambiar algo mientras un pase lo mira.
    if fallo.is_none()
        && let Some(p) = e.pases_vivos_sobre(&c, ctx.paso).first()
    {
        let quien = titular_de(e, p);
        fallo = error(
            "E0506",
            ctx.linea,
            &cinta(p),
            format!(
                "Artículo E0506: no se puede cambiar `{variable}` mientras el {quien} (línea {}) se usa todavía en la línea {}.",
                p.desde, p.ultimo_uso
            ),
            &c,
            piezas_del_pase(p),
        );
    }
    // El valor viejo, si tenía taquilla, se libera.
    if let (EstadoCasillero::Vivo, Contenido::Llave { taquilla, .. }) = (&c.estado, &c.contenido) {
        let taquilla = taquilla.clone();
        vaciar(e, &taquilla, ctx.linea);
    }
    let (contenido, frase) = match nueva_taquilla(e, valor) {
        Some((taquilla, llave, numero)) => {
            let detalle = describir_taquilla(e, &taquilla);
            (
                Contenido::Llave { llave, taquilla },
                format!("`{variable}` recibe la llave de la taquilla {numero:02}: {detalle}."),
            )
        }
        None => (
            Contenido::Valor {
                texto: valor.como_texto(),
            },
            format!("`{variable}` pasa a valer {}.", valor.como_texto()),
        ),
    };
    let casillero = e.casillero_mut(&c.id).expect("existe");
    casillero.contenido = contenido;
    casillero.estado = EstadoCasillero::Vivo;
    casillero.linea_valor.get_or_insert(ctx.linea);
    cambio(e, &c.id, frase);
    Ok(fallo)
}

fn mover(
    e: &mut Escena,
    de: &str,
    a: &str,
    mutable: bool,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, de)?;
    if c.copia {
        return guion(format!(
            "`{de}` es de tipo `{}`, que es `Copy`: se fotocopia, no se mueve. Usa `copiar`",
            c.tipo
        ));
    }
    let mut fallo = comprobar_movido(e, &c, ctx);
    // E0505: mover algo que tiene un pase vivo.
    if fallo.is_none()
        && let Some(p) = e.pases_vivos_sobre(&c, ctx.paso).first()
    {
        let quien = titular_de(e, p);
        fallo = error(
            "E0505",
            ctx.linea,
            &[c.linea_declaracion, p.desde, p.ultimo_uso],
            format!(
                "Artículo E0505: `{de}` no puede entregar su llave mientras el {quien} (línea {}) se usa todavía en la línea {}.",
                p.desde, p.ultimo_uso
            ),
            &c,
            piezas_del_pase(p),
        );
    }
    // La llave (o lo que hubiera) pasa al casillero nuevo, con el mismo `id`.
    let contenido = std::mem::replace(
        &mut e.casillero_mut(&c.id).expect("existe").contenido,
        Contenido::Nada,
    );
    if c.estado == EstadoCasillero::Vivo {
        e.casillero_mut(&c.id).expect("existe").estado =
            EstadoCasillero::Movido { linea: ctx.linea };
    }
    let frase = match &contenido {
        Contenido::Llave { llave, taquilla } => {
            let numero = e.taquilla(taquilla).map(|t| t.numero).unwrap_or_default();
            let llave = llave.clone();
            cambio(e, &llave, String::new());
            format!(
                "La llave de la taquilla {numero:02} pasa de `{de}` a `{a}`. `{de}` ya no se puede usar."
            )
        }
        _ => format!("`{de}` entrega lo que guarda a `{a}`. `{de}` ya no se puede usar."),
    };
    let nuevo = nuevo_casillero(
        e,
        Casillero {
            id: String::new(),
            nombre: a.into(),
            tipo: c.tipo.clone(),
            mutable,
            copia: false,
            estado: EstadoCasillero::Vivo,
            tapado: false,
            contenido,
            linea_declaracion: ctx.linea,
            linea_valor: Some(ctx.linea),
        },
    )?;
    cambio(e, &c.id, frase);
    cambio(e, &nuevo, String::new());
    Ok(fallo)
}

fn copiar(
    e: &mut Escena,
    de: &str,
    a: &str,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, de)?;
    if !c.copia {
        return guion(format!(
            "`{de}` es de tipo `{}`, que no es `Copy`: no se fotocopia. Usa `mover` o `clonar`",
            c.tipo
        ));
    }
    let fallo = comprobar_movido(e, &c, ctx).or_else(|| comprobar_sin_valor(&c, ctx));
    // Fotocopiar un pase de visita da otro pase de visita sobre lo mismo: aquí se dibuja como el
    // mismo contenido. Los pases copiados no se siguen (plan 6.9.4, re-préstamos).
    let contenido = c.contenido.clone();
    let nuevo = nuevo_casillero(
        e,
        Casillero {
            id: String::new(),
            nombre: a.into(),
            tipo: c.tipo.clone(),
            mutable: false,
            copia: true,
            estado: EstadoCasillero::Vivo,
            tapado: false,
            contenido,
            linea_declaracion: ctx.linea,
            linea_valor: Some(ctx.linea),
        },
    )?;
    cambio(
        e,
        &nuevo,
        format!("`{a}` recibe una fotocopia de `{de}`: las dos valen."),
    );
    Ok(fallo)
}

fn clonar(
    e: &mut Escena,
    de: &str,
    a: &str,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, de)?;
    // `clone()` mira el valor con un pase de visita temporal: choca con un pase de obra vivo.
    let fallo = comprobar_movido(e, &c, ctx)
        .or_else(|| comprobar_sin_valor(&c, ctx))
        .or_else(|| comprobar_obra_anterior(e, &c, ctx));
    let (contenido, frase) = match e.taquilla_de(&c).cloned() {
        Some(original) => {
            let valor = match &original.forma {
                FormaTaquilla::Texto { texto } => Valor::Texto(texto.clone()),
                FormaTaquilla::Estante { elementos } => {
                    Valor::Lista(elementos.iter().filter_map(|x| x.parse().ok()).collect())
                }
            };
            let (taquilla, llave, numero) = nueva_taquilla(e, &valor).expect("tiene taquilla");
            cambio(e, &taquilla, String::new());
            (
                Contenido::Llave { llave, taquilla },
                format!(
                    "`clone()` encarga una taquilla gemela, la {numero:02}, con lo mismo que la {:02} y una llave propia para `{a}`. Esto cuesta: hay que copiarlo todo.",
                    original.numero
                ),
            )
        }
        None => (
            c.contenido.clone(),
            format!("`{a}` recibe una copia de `{de}`."),
        ),
    };
    let nuevo = nuevo_casillero(
        e,
        Casillero {
            id: String::new(),
            nombre: a.into(),
            tipo: c.tipo.clone(),
            mutable: false,
            copia: c.copia,
            estado: EstadoCasillero::Vivo,
            tapado: false,
            contenido,
            linea_declaracion: ctx.linea,
            linea_valor: Some(ctx.linea),
        },
    )?;
    cambio(e, &nuevo, frase);
    Ok(fallo)
}

/// E0502 al **leer** algo que tiene un pase de obra vivo, creado en una línea anterior.
fn comprobar_obra_anterior(e: &Escena, c: &Casillero, ctx: &Contexto) -> Option<ErrorPrestamo> {
    let p = e
        .pases_vivos_sobre(c, ctx.paso)
        .into_iter()
        .find(|p| p.tipo == TipoPase::Obra && p.desde < ctx.linea)?;
    let quien = titular_de(e, p);
    error(
        "E0502",
        ctx.linea,
        &cinta(p),
        format!(
            "Artículo E0502: no se puede mirar `{}` mientras el {quien} (pase de obra, línea {}) se usa todavía en la línea {}.",
            c.nombre, p.desde, p.ultimo_uso
        ),
        c,
        piezas_del_pase(p),
    )
}

#[allow(clippy::too_many_arguments)]
fn prestar(
    e: &mut Escena,
    de: &str,
    a: Option<&str>,
    tipo: TipoPase,
    elemento: Option<usize>,
    motivo: Option<&str>,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, de)?;
    let mut fallo = comprobar_movido(e, &c, ctx).or_else(|| comprobar_sin_valor(&c, ctx));
    // E0596: un pase de obra de un casillero lacrado.
    if fallo.is_none() && tipo == TipoPase::Obra && !c.mutable {
        fallo = error(
            "E0596",
            ctx.linea,
            &[],
            format!(
                "Artículo E0596: `{de}` no es `mut`: su casillero está lacrado y no da pases de obra."
            ),
            &c,
            Vec::new(),
        );
    }
    if fallo.is_none() {
        fallo = comprobar_choque(e, &c, tipo, ctx);
    }

    let sobre = match elemento {
        None => Destino::Casillero {
            casillero: c.id.clone(),
        },
        Some(indice) => match e.taquilla_de(&c) {
            Some(t) if matches!(t.forma, FormaTaquilla::Estante { .. }) && indice < t.ocupado => {
                Destino::Elemento {
                    taquilla: t.id.clone(),
                    indice,
                }
            }
            _ => {
                return guion(format!(
                    "`{de}` no tiene un estante con el hueco {indice}: `elemento` no vale aquí"
                ));
            }
        },
    };
    // NLL: sin variable que lo guarde, el pase vive solo en este paso.
    let (paso_final, ultimo_uso) = match a {
        Some(_) => ctx.fin_del_pase.unwrap_or((ctx.paso, ctx.linea)),
        None => (ctx.paso, ctx.linea),
    };
    let pase = e.nuevo_id('p');
    let nombre_tipo = match tipo {
        TipoPase::Visita => "de visita",
        TipoPase::Obra => "de obra",
    };
    let hacia = match elemento {
        Some(i) => format!("al hueco {i} del estante de `{de}`"),
        None => format!("sobre `{de}`"),
    };
    let titular = match a {
        Some(nombre) => {
            let tipo_variable = match (tipo, elemento) {
                (TipoPase::Visita, None) => format!("&{}", c.tipo),
                (TipoPase::Obra, None) => format!("&mut {}", c.tipo),
                (TipoPase::Visita, Some(_)) => format!("&{}", tipo_elemento(&c.tipo)),
                (TipoPase::Obra, Some(_)) => format!("&mut {}", tipo_elemento(&c.tipo)),
            };
            // Un `let r;` declarado antes recibe aquí su pase; si no, casillero nuevo.
            let existente = e
                .buscar(nombre)
                .filter(|v| v.estado == EstadoCasillero::SinValor)
                .map(|v| v.id.clone());
            let id = match existente {
                Some(id) => {
                    let v = e.casillero_mut(&id).expect("existe");
                    v.estado = EstadoCasillero::Vivo;
                    v.contenido = Contenido::Pase { pase: pase.clone() };
                    v.linea_valor.get_or_insert(ctx.linea);
                    id
                }
                None => nuevo_casillero(
                    e,
                    Casillero {
                        id: String::new(),
                        nombre: nombre.into(),
                        copia: es_copia(&tipo_variable),
                        tipo: tipo_variable,
                        mutable: false,
                        estado: EstadoCasillero::Vivo,
                        tapado: false,
                        contenido: Contenido::Pase { pase: pase.clone() },
                        linea_declaracion: ctx.linea,
                        linea_valor: Some(ctx.linea),
                    },
                )?,
            };
            cambio(
                e,
                &id,
                format!(
                    "`{nombre}` recibe un pase {nombre_tipo} {hacia}. Su cinta de tiempo empieza aquí."
                ),
            );
            Some(id)
        }
        None => {
            let para = motivo.map(|m| format!(" ({m})")).unwrap_or_default();
            cambio(
                e,
                &pase,
                format!("Se pide un pase {nombre_tipo} temporal {hacia}{para}."),
            );
            None
        }
    };
    e.pases.push(Pase {
        id: pase.clone(),
        tipo,
        sobre,
        titular,
        desde: ctx.linea,
        ultimo_uso,
        paso_final,
        vivo: true,
        motivo: motivo.map(String::from),
    });
    if a.is_some() {
        cambio(e, &pase, String::new());
    }
    Ok(fallo)
}

/// `Vec<i32>` → `i32`. Para el tipo de `&botines[0]`.
fn tipo_elemento(tipo: &str) -> &str {
    tipo.strip_prefix("Vec<")
        .and_then(|t| t.strip_suffix('>'))
        .unwrap_or(tipo)
}

fn usar(
    e: &mut Escena,
    variable: &str,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, variable)?;
    let fallo = comprobar_movido(e, &c, ctx)
        .or_else(|| comprobar_sin_valor(&c, ctx))
        .or_else(|| comprobar_obra_anterior(e, &c, ctx));
    let frase = match &c.contenido {
        _ if fallo.is_some() => format!("`{variable}` quiere mirar, pero no puede."),
        Contenido::Llave { taquilla, .. } => {
            let numero = e.taquilla(taquilla).map(|t| t.numero).unwrap_or_default();
            format!("`{variable}` mira su taquilla, la {numero:02}: tiene la llave.")
        }
        Contenido::Pase { pase } => match e.pase(pase) {
            Some(p) => {
                let tipo = match p.tipo {
                    TipoPase::Visita => "de visita",
                    TipoPase::Obra => "de obra",
                };
                format!("`{variable}` usa su pase {tipo}.")
            }
            None => format!("`{variable}` usa su pase."),
        },
        Contenido::Valor { texto } => format!("Se lee `{variable}`: vale {texto}."),
        Contenido::Nada => format!("Se lee `{variable}`."),
    };
    cambio(e, &c.id, frase);
    Ok(fallo)
}

fn modificar(
    e: &mut Escena,
    variable: &str,
    nuevo: &Valor,
    capacidad: Option<usize>,
    ctx: &Contexto,
) -> Result<Option<ErrorPrestamo>, Box<Fallo>> {
    let c = buscar(e, variable)?;
    let mut fallo = comprobar_movido(e, &c, ctx).or_else(|| comprobar_sin_valor(&c, ctx));
    // ¿Qué taquilla se cambia? La del propio casillero o la del dueño al que apunta su pase.
    let (dueno, a_traves) = match &c.contenido {
        Contenido::Pase { pase } => {
            let Some(p) = e.pase(pase).cloned() else {
                return guion(format!("el pase de `{variable}` ya no existe"));
            };
            // E0596 al cambiar algo a través de un pase de visita. **Sin verificar con `rustc`.**
            if fallo.is_none() && p.tipo == TipoPase::Visita {
                fallo = error(
                    "E0596",
                    ctx.linea,
                    &[],
                    format!(
                        "Artículo E0596: `{variable}` solo tiene un pase de visita: puede mirar, pero no cambiar."
                    ),
                    &c,
                    vec![p.id.clone()],
                );
            }
            let dueno = match &p.sobre {
                Destino::Casillero { casillero } => e.casillero(casillero).cloned(),
                Destino::Elemento { taquilla, .. } => e
                    .casilleros()
                    .find(|d| matches!(&d.contenido, Contenido::Llave { taquilla: t, .. } if t == taquilla))
                    .cloned(),
            };
            (dueno, Some(p.id))
        }
        _ => {
            // A través del dueño: un `&mut` temporal (el de `push_str`). Choca como un préstamo.
            if fallo.is_none() && !c.mutable {
                fallo = error(
                    "E0596",
                    ctx.linea,
                    &[],
                    format!(
                        "Artículo E0596: `{variable}` no es `mut`: su casillero está lacrado y no se puede cambiar."
                    ),
                    &c,
                    Vec::new(),
                );
            }
            if fallo.is_none() {
                fallo = comprobar_choque(e, &c, TipoPase::Obra, ctx);
            }
            (Some(c.clone()), None)
        }
    };
    let Some(taquilla) = dueno
        .as_ref()
        .and_then(|d| e.taquilla_de(d))
        .map(|t| t.id.clone())
    else {
        return guion(format!(
            "`{variable}` no lleva a ninguna taquilla: `modificar` solo cambia textos y estantes"
        ));
    };
    let Some(forma) = forma_de(nuevo) else {
        return guion("`modificar` necesita un `texto` o una `lista` como valor nuevo");
    };
    let t = e.taquilla_mut(&taquilla).expect("existe");
    t.ocupado = ocupado(&forma);
    t.forma = forma;
    t.capacidad = capacidad;
    let numero = t.numero;
    let detalle = describir_taquilla(e, &taquilla);
    let como = match a_traves {
        Some(_) => format!("a través del pase de obra de `{variable}`"),
        None => format!("a través de su dueño, `{variable}`"),
    };
    cambio(
        e,
        &taquilla,
        format!("Cambia la taquilla {numero:02} {como}: ahora {detalle}."),
    );
    cambio(e, &c.id, String::new());
    Ok(fallo)
}
