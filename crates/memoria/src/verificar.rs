//! La **triple coherencia** (plan 6.9.8, garantía 1): lo que declara el guion, lo que dice el
//! comprobador de juguete y lo que dice `rustc` tienen que coincidir en el código del error, en la
//! línea principal y en las líneas relacionadas.
//!
//! Y lo mismo con lo que pasa al ejecutarlo: lo que imprime (garantía 2), en qué orden se vacían las
//! taquillas (3), cuánto cabe en ellas (4), dónde entra en pánico y qué ensayos pasan.
//!
//! Este módulo no compila ni ejecuta nada: recibe lo que pasó de verdad ([`Realidad`]). Quien lo
//! averigua es el taller, en las pruebas y en `cargo xtask contenido --verificar`. Así `memoria`
//! sigue siendo Rust puro y entra en el WASM de la web.
//!
//! **Rust que se ve aquí:** los tres veredictos son del mismo tipo, con `#[derive(PartialEq)]`:
//! compararlos enteros, con sus listas, es escribir `!=` (parada 12).

use std::collections::BTreeSet;

use crate::codigo;
use crate::escena::{Contenido, Escena, EstadoTaquilla, FormaTaquilla, Id, Taquilla};
use crate::guion::{Guion, Op, ResultadoDeclarado};
use crate::resolver::{Resuelto, resolver};
use crate::validar::validar;

/// Lo que pasa de verdad con un guion, según el taller.
#[derive(Debug, Clone, PartialEq)]
pub struct Realidad {
    pub rustc: Veredicto,
    /// El programa, si compiló y se ejecutó.
    pub programa: Option<Ejecucion>,
    /// La sonda, si el guion la lleva. `Err`: por qué no se pudo ejecutar.
    pub sonda: Option<Result<Ejecucion, String>>,
    /// Cada `#[test]` del programa, en la escena `ensayos`.
    pub ensayos: Vec<EnsayoReal>,
}

/// Un `#[test]` del programa y cómo acaba.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnsayoReal {
    /// Como lo llama `cargo test`, con su módulo: `pruebas::suma`.
    pub nombre: String,
    pub pasa: bool,
    /// Lo que dice `cargo test` de él, para compararlo con lo que enseña el guion. `None`: no se sabe.
    pub dice: Option<String>,
}

impl EnsayoReal {
    /// En el guion basta con el nombre, sin el módulo.
    fn se_llama(&self, nombre: &str) -> bool {
        self.nombre == nombre || self.nombre.rsplit("::").next() == Some(nombre)
    }
}

/// Lo que imprimió un programa y cómo terminó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ejecucion {
    pub salida: String,
    pub fin: Fin,
}

/// Cómo acaba un programa que ha llegado a ejecutarse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fin {
    Bien,
    Panico {
        mensaje: String,
        linea: u16,
    },
    /// Se quedó sin tiempo, sin memoria...
    Mal(String),
}

/// Lo que dice un compilador (el de verdad o el de juguete) de un programa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredicto {
    Compila,
    NoCompila(Vec<ErrorCompilador>),
}

/// Un error de compilación: el código, la línea de la marca `^^^` y las de las marcas `---`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCompilador {
    pub codigo: String,
    pub linea: u16,
    /// Ordenadas y sin repetir.
    pub relacionadas: Vec<u16>,
}

impl Veredicto {
    /// «compila» o «E0499 en la línea 4 (relacionadas: 3 y 5)».
    pub fn describir(&self) -> String {
        match self {
            Veredicto::Compila => "compila".into(),
            Veredicto::NoCompila(errores) => errores
                .iter()
                .map(|e| {
                    let rel = if e.relacionadas.is_empty() {
                        "sin relacionadas".into()
                    } else {
                        format!("relacionadas: {}", lista(&e.relacionadas))
                    };
                    format!("{} en la línea {} ({rel})", e.codigo, e.linea)
                })
                .collect::<Vec<_>>()
                .join("; "),
        }
    }
}

/// «3», «3 y 5», «2, 3 y 5».
fn lista(lineas: &[u16]) -> String {
    let textos: Vec<String> = lineas.iter().map(u16::to_string).collect();
    match textos.split_last() {
        None => String::new(),
        Some((ultima, [])) => ultima.clone(),
        Some((ultima, resto)) => format!("{} y {ultima}", resto.join(", ")),
    }
}

/// Lo que dice el comprobador de juguete del guion ya resuelto. Solo da el primer error: el
/// Escribano para ahí.
pub fn veredicto_del_comprobador(resuelto: &Resuelto) -> Veredicto {
    match &resuelto.error {
        None => Veredicto::Compila,
        Some(e) => Veredicto::NoCompila(vec![ErrorCompilador {
            codigo: e.codigo.clone(),
            linea: e.linea,
            relacionadas: e.relacionadas.clone(),
        }]),
    }
}

/// Comprueba el guion entero: su forma, que el motor lo puede resolver y que dice lo mismo que la
/// realidad. Devuelve el guion resuelto o la lista de problemas.
pub fn verificar(guion: &Guion, realidad: &Realidad) -> Result<Resuelto, Vec<String>> {
    let mut problemas = validar(guion);
    let resuelto = match resolver(guion) {
        Ok(r) => r,
        Err(e) => {
            problemas.push(format!("el motor no puede resolver el guion: {e}"));
            return Err(problemas);
        }
    };
    triple_coherencia(guion, &resuelto, &realidad.rustc, &mut problemas);
    lineas_saltadas(guion, &resuelto, &mut problemas);
    if matches!(guion.resultado, ResultadoDeclarado::Compila { .. }) {
        lo_que_imprime(guion, &resuelto, realidad.programa.as_ref(), &mut problemas);
        los_ensayos(guion, &realidad.ensayos, &mut problemas);
    }
    la_sonda(guion, &resuelto, realidad, &mut problemas);

    if problemas.is_empty() {
        Ok(resuelto)
    } else {
        Err(problemas)
    }
}

/// Garantía 1.
fn triple_coherencia(
    guion: &Guion,
    resuelto: &Resuelto,
    rustc: &Veredicto,
    problemas: &mut Vec<String>,
) {
    let juguete = veredicto_del_comprobador(resuelto);
    // El autor declara el código y la línea, no las relacionadas.
    let declarado = match &guion.resultado {
        ResultadoDeclarado::Compila { .. } => Veredicto::Compila,
        ResultadoDeclarado::NoCompila { errores } => Veredicto::NoCompila(
            errores
                .iter()
                .map(|e| ErrorCompilador {
                    codigo: e.codigo.clone(),
                    linea: e.linea,
                    relacionadas: Vec::new(),
                })
                .collect(),
        ),
    };
    let sin_relacionadas = |v: &Veredicto| match v {
        Veredicto::Compila => Veredicto::Compila,
        Veredicto::NoCompila(errores) => Veredicto::NoCompila(
            errores
                .iter()
                .map(|e| ErrorCompilador {
                    relacionadas: Vec::new(),
                    ..e.clone()
                })
                .collect(),
        ),
    };
    let tres = format!(
        "el guion dice «{}», el comprobador de juguete dice «{}» y rustc dice «{}»",
        resumen(&declarado),
        juguete.describir(),
        rustc.describir()
    );
    let mut no_coinciden = |quienes: &str| {
        problemas.push(format!("triple coherencia: {quienes} no coinciden: {tres}"));
    };
    if sin_relacionadas(&juguete) != declarado {
        no_coinciden("el guion y el comprobador de juguete");
    }
    if sin_relacionadas(rustc) != declarado {
        no_coinciden("el guion y rustc");
    }
    // Comprobador y rustc, **con** las líneas relacionadas: son las que ilumina la lámina, y una
    // línea que rustc no menciona sería un motivo inventado.
    if juguete != *rustc {
        no_coinciden("el comprobador de juguete y rustc");
    }
}

/// Garantía 5: una línea sin paso no puede nombrar una variable que guarde un pase. Saltarla
/// acortaría la vida del pase, y la lámina daría por bueno algo que `rustc` rechaza.
///
/// Dos funciones pueden llamar igual a cosas distintas: cuenta la variable de la función de esa línea.
fn lineas_saltadas(guion: &Guion, resuelto: &Resuelto, problemas: &mut Vec<String>) {
    let bandejas = resuelto.pasos.iter().flat_map(|p| {
        let escena = &p.escena;
        escena.bandejas.iter().map(move |b| (escena, b))
    });
    // La función, sin el tipo de delante si es un método, y la variable.
    let con_pase: BTreeSet<(&str, &str)> = bandejas
        .flat_map(|(escena, b)| {
            let funcion = b.funcion.rsplit("::").next().unwrap_or_default();
            let suyos = b.ambitos.iter().flat_map(|a| &a.casilleros);
            suyos
                .filter(move |c| guarda_un_pase(escena, &c.contenido))
                .map(move |c| (funcion, c.nombre.as_str()))
        })
        .collect();
    let nombres = codigo::nombres(&guion.codigo);
    let detras_de_fn = nombres.windows(2).filter(|dos| dos[0].texto == "fn");
    let funciones: BTreeSet<&str> = detras_de_fn.map(|dos| dos[1].texto.as_str()).collect();
    let (mut funcion, mut anterior) = ("", "");
    for nombre in &nombres {
        let texto = nombre.texto.as_str();
        if anterior == "fn" {
            funcion = texto;
        }
        anterior = texto;
        let sin_paso = &guion.lineas_sin_paso;
        if !sin_paso.iter().any(|s| s.linea == nombre.linea) {
            continue;
        }
        // Una closure no tiene nombre en el código: por si acaso, la suya vale en cualquier sitio.
        let es_suyo = |f: &str| f == funcion || !funciones.contains(f);
        if con_pase
            .iter()
            .any(|&(f, suyo)| suyo == texto && es_suyo(f))
        {
            problemas.push(format!(
                "la línea {} está en lineas_sin_paso y nombra `{texto}`, que guarda un pase: saltarla acortaría su vida",
                nombre.linea
            ));
        }
    }
}

/// En la mano o dentro de una taquilla suya: un `Vec<&String>` también los guarda.
fn guarda_un_pase(escena: &Escena, contenido: &Contenido) -> bool {
    !contenido.pases().is_empty()
        || contenido
            .taquillas()
            .into_iter()
            .filter_map(|t| escena.taquilla(t))
            .flat_map(|t| t.forma.dentro())
            .any(|c| guarda_un_pase(escena, c))
}

/// Garantía 2: la terminal de la lámina, la salida declarada y la del programa son la misma, y si
/// el programa entra en pánico, es donde dice el guion y con el mismo mensaje.
fn lo_que_imprime(
    guion: &Guion,
    resuelto: &Resuelto,
    programa: Option<&Ejecucion>,
    problemas: &mut Vec<String>,
) {
    let impreso: String = operaciones(guion)
        .filter_map(|(_, op)| match op {
            Op::Imprimir { texto } => Some(format!("{texto}\n")),
            _ => None,
        })
        .collect();
    if let ResultadoDeclarado::Compila {
        salida: Some(salida),
    } = &guion.resultado
        // El salto de línea del final se puede escribir o no, como en los retos.
        && impreso.trim_end_matches('\n') != salida.trim_end_matches('\n')
    {
        problemas.push(format!(
            "las operaciones `imprimir` dan {impreso:?}, pero la salida declarada es {salida:?}"
        ));
    }
    let Some(programa) = programa else { return };
    if impreso != programa.salida {
        problemas.push(format!(
            "las operaciones `imprimir` dan {impreso:?}, pero el programa imprime {:?}",
            programa.salida
        ));
    }
    // Lo escriba el guion o lo calcule el motor, el pánico deja encendida la linterna.
    let mut linternas = resuelto
        .pasos
        .iter()
        .filter_map(|p| p.escena.linterna.as_ref());
    let contado = linternas.next().map_or(Fin::Bien, |l| Fin::Panico {
        mensaje: l.mensaje.clone(),
        linea: l.linea,
    });
    if contado != programa.fin {
        problemas.push(format!(
            "según el guion, el programa {}; de verdad, {}",
            contado.describir(),
            programa.fin.describir()
        ));
    }
}

/// Las operaciones `ensayo` cuentan lo que pasa con cada `#[test]`, sin inventarse ninguno ni lo que
/// dice, y sin callarse los que salen rojos.
fn los_ensayos(guion: &Guion, ensayos: &[EnsayoReal], problemas: &mut Vec<String>) {
    let mut contados = Vec::new();
    for (_, op) in operaciones(guion) {
        let Op::Ensayo {
            nombre,
            pasa,
            mensaje,
        } = op
        else {
            continue;
        };
        let Some(real) = ensayos.iter().find(|e| e.se_llama(nombre)) else {
            problemas.push(format!(
                "el ensayo `{nombre}` no está entre los `#[test]` del programa"
            ));
            continue;
        };
        // Sin resultado todavía: está en marcha.
        let Some(pasa) = pasa else { continue };
        contados.push(nombre);
        if real.pasa != *pasa {
            problemas.push(format!(
                "el ensayo `{nombre}` sale {} y el guion dice que {}",
                verde_o_rojo(real.pasa),
                verde_o_rojo(*pasa)
            ));
        }
        let Some(dice) = &real.dice else { continue };
        for linea in mensaje.iter().flat_map(|m| m.lines()) {
            // «test did not panic as expected at src/main.rs:16:4»: dónde ya se ve en el código.
            let sin_lugar =
                |l: &str| l.split(" at src/").next().unwrap_or(l).trim() == linea.trim();
            if !dice
                .lines()
                .any(|l| l.trim() == linea.trim() || sin_lugar(l))
            {
                problemas.push(format!(
                    "el ensayo `{nombre}` no dice «{}». Dice: «{dice}»",
                    linea.trim()
                ));
            }
        }
    }
    for real in ensayos {
        if !real.pasa && !contados.iter().any(|c| real.se_llama(c)) {
            problemas.push(format!(
                "el ensayo `{}` sale rojo y el guion no lo cuenta",
                real.nombre
            ));
        }
    }
}

fn verde_o_rojo(pasa: bool) -> &'static str {
    if pasa { "verde" } else { "rojo" }
}

/// Garantías 3 y 4: el orden en que se vacían las taquillas y lo que cabe en ellas son los que
/// imprime la sonda, un programa gemelo.
fn la_sonda(guion: &Guion, resuelto: &Resuelto, realidad: &Realidad, problemas: &mut Vec<String>) {
    let vaciadas = orden_de_vaciado(resuelto);
    let capacidades = capacidades(guion, resuelto);
    let se_ejecuta = matches!(guion.resultado, ResultadoDeclarado::Compila { .. });
    let varias = se_ejecuta && vaciadas.iter().any(|(_, nombres)| nombres.len() > 1);
    if guion.sonda.is_none() {
        if varias {
            problemas.push(
                "en un mismo paso se vacían varias taquillas: hace falta una `sonda` que imprima `vaciada: ...` en el orden de verdad (garantía 3)"
                    .into(),
            );
        }
        if !capacidades.is_empty() {
            problemas.push(
                "hay una `capacidad` escrita y ninguna `sonda` que la imprima (garantía 4)".into(),
            );
        }
        return;
    }
    let sonda = match &realidad.sonda {
        None => return,
        Some(Ok(sonda)) => sonda,
        Some(Err(motivo)) => {
            problemas.push(format!("la sonda no se pudo ejecutar: {motivo}"));
            return;
        }
    };
    if sonda.fin != Fin::Bien {
        problemas.push(format!("la sonda {}", sonda.fin.describir()));
    }
    let reales: Vec<&str> = sonda
        .salida
        .lines()
        .filter_map(|l| l.strip_prefix("vaciada: "))
        .collect();
    let dibujadas: Vec<&str> = vaciadas
        .iter()
        .flat_map(|(_, nombres)| nombres.iter().copied())
        .collect();
    if (varias || !reales.is_empty()) && reales != dibujadas {
        problemas.push(format!(
            "la lámina vacía las taquillas en el orden «{}» y la sonda, en «{}»",
            dibujadas.join(", "),
            reales.join(", ")
        ));
    }
    // Las parejas «11 22» de la sonda. Puede imprimir más de las que dibuja la lámina.
    let mut parejas = sonda.salida.lines().filter_map(|l| {
        let (ocupado, capacidad) = l.split_once(' ')?;
        Some((ocupado.parse::<usize>().ok()?, capacidad.parse().ok()?))
    });
    for (linea, dibujada) in capacidades {
        if !parejas.any(|p| p == dibujada) {
            problemas.push(format!(
                "línea {linea}: la lámina dibuja «{} de {}» y la sonda no lo imprime (o no en ese orden)",
                dibujada.0, dibujada.1
            ));
            break;
        }
    }
}

/// Las taquillas que se vacían en cada paso, por el nombre de quien las encargó. No cuentan las que
/// guardan otras ni un estante sin nada: la sonda solo ve lo que hay dentro.
fn orden_de_vaciado(resuelto: &Resuelto) -> Vec<(u16, Vec<&str>)> {
    let mut ya: Vec<&Id> = Vec::new();
    let mut pasos = Vec::new();
    for paso in &resuelto.pasos {
        let mut nombres = Vec::new();
        for (k, cambio) in paso.escena.cambios.iter().enumerate() {
            let Some(taquilla) = paso.escena.taquilla(&cambio.id) else {
                continue;
            };
            let ultimo = !paso.escena.cambios[k + 1..]
                .iter()
                .any(|c| c.id == cambio.id);
            if ultimo && taquilla.estado != EstadoTaquilla::Ocupada && !ya.contains(&&taquilla.id) {
                ya.push(&taquilla.id);
                let dentro = taquilla.forma.dentro();
                let vacia = !matches!(taquilla.forma, FormaTaquilla::Texto { .. })
                    && dentro.iter().all(|c| **c == Contenido::Nada);
                if !vacia && dentro.iter().all(|c| c.taquillas().is_empty()) {
                    nombres.push(taquilla.encargo.as_str());
                }
            }
        }
        pasos.push((paso.linea, nombres));
    }
    pasos
}

/// Cada «11 de 22» que escribe el guion, con su línea y en orden. Los que pone el motor (un
/// `String::from` o un `vec!` recién hechos no dejan hueco de más) no necesitan sonda.
fn capacidades(guion: &Guion, resuelto: &Resuelto) -> Vec<(u16, (usize, usize))> {
    let mut lista = Vec::new();
    let mut antes: &[Taquilla] = &[];
    for (paso, del_guion) in resuelto.pasos.iter().zip(&guion.pasos) {
        let escritas: Vec<usize> = del_guion.ops.iter().filter_map(Op::capacidad).collect();
        for (n, t) in paso.escena.taquillas.iter().enumerate() {
            if let Some(capacidad) = t.capacidad
                && escritas.contains(&capacidad)
                && t.estado == EstadoTaquilla::Ocupada
                && antes
                    .get(n)
                    .is_none_or(|a| (a.ocupado, a.capacidad) != (t.ocupado, t.capacidad))
            {
                lista.push((paso.linea, (t.ocupado, capacidad)));
            }
        }
        antes = &paso.escena.taquillas;
    }
    lista
}

/// Todas las operaciones del guion con su línea.
fn operaciones(guion: &Guion) -> impl Iterator<Item = (u16, &Op)> {
    guion
        .pasos
        .iter()
        .flat_map(|p| p.ops.iter().map(|op| (p.linea, op)))
}

impl Fin {
    fn describir(&self) -> String {
        match self {
            Fin::Bien => "termina bien".into(),
            Fin::Panico { mensaje, linea } => {
                format!("entra en pánico en la línea {linea} con {mensaje:?}")
            }
            Fin::Mal(motivo) => format!("no termina bien: {motivo}"),
        }
    }
}

/// Como [`Veredicto::describir`], sin las relacionadas (el autor no las declara).
fn resumen(v: &Veredicto) -> String {
    match v {
        Veredicto::Compila => "compila".into(),
        Veredicto::NoCompila(errores) => errores
            .iter()
            .map(|e| format!("{} en la línea {}", e.codigo, e.linea))
            .collect::<Vec<_>>()
            .join("; "),
    }
}
