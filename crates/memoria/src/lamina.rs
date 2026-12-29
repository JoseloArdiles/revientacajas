//! Lo que la web pide: «el guion X resuelto», cada paso con su escena, su disposición y su error
//! si lo hay (plan 6.9.1 y 6.9.9). La piel de Svelte no decide nada: solo dibuja esto.
//!
//! **Rust que se ve aquí:** `into_iter()` se lleva los pasos en vez de prestarlos. Así, la
//! narración de cada uno pasa a la lámina sin copiarse (paradas 5 y 15).

use serde::{Deserialize, Serialize};

use crate::codigo;
use crate::disponer::{Disposicion, Reserva, disponer_con};
use crate::escena::{
    Casillero, Clase, Contenido, ErrorPrestamo, Escena, EstadoCasillero, EstadoTaquilla, Id, Modo,
};
use crate::guion::{Guion, ResultadoDeclarado, TipoPase};
use crate::minijuegos::Minijuego;
use crate::resolver::{Cinta, ErrorGuion, PasoResuelto, resolver};

/// Lo de este *crate* que viaja en el JSON de cada distrito.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Laminas {
    pub guiones: Vec<Guion>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub minijuegos: Vec<Minijuego>,
}
json::campos! { Laminas { guiones; minijuegos } }

/// Un guion resuelto y dispuesto para un ancho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct GuionResuelto {
    pub id: String,
    pub titulo: String,
    pub codigo: String,
    /// Ejecución (compila) o revisión («Así lo lee el Escribano»).
    pub modo: Modo,
    /// Si existe, la lámina lleva el sello «Simplificado» con este texto.
    pub simplificado: Option<String>,
    /// Compilado con `cargo run --release`. La lámina lo dice con un sello.
    pub optimizado: bool,
    pub ancho: i32,
    /// El alto mayor de todos los pasos: así el dibujo no cambia de tamaño al girar la manivela.
    pub alto: i32,
    pub pasos: Vec<PasoGuion>,
    /// Las cintas de tiempo de los pases, para el margen del código.
    pub cintas: Vec<Cinta>,
    /// Las de los dueños: desde el `let` hasta que se vacía su casillero.
    pub duenos: Vec<CintaDeDueno>,
    /// Qué casilleros ilumina cada nombre del código, y al revés.
    pub enlaces: Vec<Enlace>,
    /// Las columnas de «Ver como tabla»: las variables, en el orden en que aparecen.
    pub columnas: Vec<String>,
    /// La escena no dibuja la memoria: las variables se siguen en una tabla de traza.
    pub traza: bool,
    /// El error del Escribano, si el programa no compila.
    pub error: Option<ErrorPrestamo>,
}

/// Un paso listo para dibujar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PasoGuion {
    /// Desde 1: «Paso 2 de 5».
    pub numero: usize,
    pub linea: u16,
    pub narracion: String,
    pub hipotesis: Option<String>,
    /// Lo de `hipotesis` sí pasa, pero en otra ejecución del mismo programa.
    pub otra_vez: bool,
    pub texto_equivalente: String,
    pub error: Option<ErrorPrestamo>,
    pub despues_del_error: bool,
    /// Lo impreso hasta ahora.
    pub terminal: Vec<String>,
    pub disposicion: Disposicion,
    /// La fila de este paso en «Ver como tabla».
    pub tabla: FilaDeTabla,
}

/// El mismo paso, sin dibujo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct FilaDeTabla {
    /// Una por cada columna: «dueño de la taquilla 08», «movido en la línea 3», «—»...
    pub casillas: Vec<String>,
    /// Qué hay en la consigna.
    pub consigna: String,
    /// Los pases vivos.
    pub pases: String,
    /// Lo que entra y sale de cada taller.
    pub talleres: String,
}

/// Cuánto dura una variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct CintaDeDueno {
    pub casillero: Id,
    pub variable: String,
    pub desde: u16,
    /// La línea en la que se retira su casillero. `None`: el guion acaba antes.
    pub hasta: Option<u16>,
    /// La línea en la que entregó la llave: desde ahí la cinta va rayada.
    pub movido: Option<u16>,
}

/// Un nombre del código y las piezas que se iluminan con él.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Enlace {
    pub linea: u16,
    /// Desde 1, en letras.
    pub columna: u16,
    pub largo: u16,
    pub casilleros: Vec<Id>,
}

/// Resuelve el guion y dispone cada paso para `ancho` unidades.
pub fn preparar(guion: &Guion, ancho: i32) -> Result<GuionResuelto, ErrorGuion> {
    let resuelto = resolver(guion)?;
    // Primera vuelta: cuánto pide cada zona en todos los pasos. Segunda: todos los pasos con el alto
    // mayor de cada una, para que nada cambie de sitio al girar la manivela.
    let en_columna = matches!(Clase::de(&guion.escena), Some(Clase::Molde | Clase::Taller));
    let vacia = Reserva {
        en_columna,
        sin_consigna: true,
        sin_memoria: true,
        ..Reserva::default()
    };
    let reserva = resuelto.pasos.iter().fold(vacia, |reserva, p| {
        reserva.juntar(disponer_con(&p.escena, ancho, vacia).1)
    });
    let columnas = columnas(&resuelto.pasos);
    let duenos = cintas_de_duenos(&resuelto.pasos);
    let enlaces = enlazar(&guion.codigo, &resuelto.pasos);
    let mut pasos: Vec<PasoGuion> = resuelto
        .pasos
        .into_iter()
        .map(|p| PasoGuion {
            disposicion: disponer_con(&p.escena, ancho, reserva).0,
            tabla: fila_de_tabla(&p.escena, &columnas),
            numero: p.numero,
            linea: p.linea,
            narracion: p.narracion,
            hipotesis: p.hipotesis,
            otra_vez: p.otra_vez,
            texto_equivalente: p.texto_equivalente,
            error: p.error,
            despues_del_error: p.despues_del_error,
            terminal: p.escena.terminal,
        })
        .collect();
    let alto = pasos.iter().map(|p| p.disposicion.alto).max().unwrap_or(0);
    for p in &mut pasos {
        p.disposicion.alto = alto;
    }
    Ok(GuionResuelto {
        id: guion.id.clone(),
        titulo: guion.titulo.clone(),
        codigo: guion.codigo.clone(),
        modo: match guion.resultado {
            ResultadoDeclarado::Compila { .. } => Modo::Ejecucion,
            ResultadoDeclarado::NoCompila { .. } => Modo::Revision,
        },
        simplificado: guion.simplificado.clone(),
        optimizado: guion.optimizado,
        ancho: pasos.first().map(|p| p.disposicion.ancho).unwrap_or(ancho),
        alto,
        pasos,
        cintas: resuelto.cintas,
        duenos,
        enlaces,
        traza: guion.escena == "vias",
        columnas: columnas.into_iter().map(|c| c.titulo).collect(),
        error: resuelto.error,
    })
}

/// Las variables de un paso, con el nombre de su función.
fn variables(escena: &Escena) -> impl Iterator<Item = (&str, &Casillero)> {
    escena.bandejas.iter().flat_map(|b| {
        let casilleros = b.ambitos.iter().flat_map(|a| &a.casilleros);
        // El casillero escondido de un `for` no es una variable del programa.
        casilleros
            .filter(|c| c.nombre != "for")
            .map(|c| (b.funcion.as_str(), c))
    })
}

struct Columna {
    funcion: String,
    nombre: String,
    /// El nombre, o `nombre (función)` si hay dos iguales.
    titulo: String,
}

fn columnas(pasos: &[PasoResuelto]) -> Vec<Columna> {
    let mut columnas: Vec<Columna> = Vec::new();
    for (funcion, c) in pasos.iter().flat_map(|p| variables(&p.escena)) {
        if !(columnas.iter()).any(|x| x.funcion == funcion && x.nombre == c.nombre) {
            columnas.push(Columna {
                funcion: funcion.into(),
                nombre: c.nombre.clone(),
                titulo: c.nombre.clone(),
            });
        }
    }
    for n in 0..columnas.len() {
        let nombre = columnas[n].nombre.clone();
        if columnas.iter().filter(|c| c.nombre == nombre).count() > 1 {
            columnas[n].titulo = format!("{nombre} ({})", columnas[n].funcion);
        }
    }
    columnas
}

fn fila_de_tabla(escena: &Escena, columnas: &[Columna]) -> FilaDeTabla {
    let casillas = columnas.iter().map(|columna| {
        // Con el mismo nombre dos veces, manda la última que se declaró.
        variables(escena)
            .filter(|(funcion, c)| *funcion == columna.funcion && c.nombre == columna.nombre)
            .last()
            .map_or_else(|| "—".into(), |(_, c)| en_palabras(escena, c))
    });
    let consigna = escena.taquillas.iter().map(|t| {
        let como = match t.estado {
            EstadoTaquilla::Ocupada => escena.forma_escrita(&t.forma),
            EstadoTaquilla::Vaciada { linea } => format!("vaciada en la línea {linea}"),
        };
        format!("{:02}: {como}", t.numero)
    });
    let pases = escena.pases.iter().filter(|p| p.vivo).map(|p| {
        let tipo = nombre_del_pase(p.tipo);
        let titular = p.titular.as_deref().and_then(|t| escena.casillero(t));
        let titular = titular.map_or("temporal".into(), |c| format!("de {}", c.nombre));
        format!("{tipo} {titular} sobre {}", escena.mirado(&p.sobre))
    });
    let talleres = escena.talleres.iter().flat_map(|t| {
        let entra = t.entra.iter().zip(&t.ventanillas).map(|(e, ventanilla)| {
            let copia = if e.1 { " (fotocopia)" } else { "" };
            format!("entra {} por `{ventanilla}`{copia}", e.0)
        });
        let sale = t.sale.iter().map(|c| format!("sale {}", escena.escrito(c)));
        entra.chain(sale).map(|que| format!("{}: {que}", t.nombre))
    });
    FilaDeTabla {
        casillas: casillas.collect(),
        talleres: juntar(talleres),
        consigna: juntar(consigna),
        pases: juntar(pases),
    }
}

fn juntar(cosas: impl Iterator<Item = String>) -> String {
    let cosas: Vec<String> = cosas.collect();
    if cosas.is_empty() {
        "—".into()
    } else {
        cosas.join("; ")
    }
}

fn nombre_del_pase(tipo: TipoPase) -> &'static str {
    match tipo {
        TipoPase::Visita => "pase de visita",
        TipoPase::Obra => "pase de obra",
    }
}

fn en_palabras(escena: &Escena, c: &Casillero) -> String {
    match (c.estado, &c.contenido) {
        (EstadoCasillero::SinValor, _) => "sin valor".into(),
        (EstadoCasillero::Movido { linea }, _) => format!("movido en la línea {linea}"),
        (_, Contenido::Llave { taquilla, .. }) => {
            let numero = escena.taquilla(taquilla).map_or(0, |t| t.numero);
            format!("dueño de la taquilla {numero:02}")
        }
        (_, Contenido::Pase { pase }) => escena.pase(pase).map_or_else(String::new, |p| {
            let caducado = if p.vivo { "" } else { " (caducado)" };
            let tipo = nombre_del_pase(p.tipo);
            format!("{tipo} sobre {}{caducado}", escena.mirado(&p.sobre))
        }),
        (_, otro) => escena.escrito(otro),
    }
}

/// Cuánto dura cada variable, mirando en qué pasos está.
fn cintas_de_duenos(pasos: &[PasoResuelto]) -> Vec<CintaDeDueno> {
    let mut cintas: Vec<CintaDeDueno> = Vec::new();
    for paso in pasos {
        for cinta in cintas.iter_mut().filter(|c| c.hasta.is_none()) {
            match paso.escena.casillero(&cinta.casillero) {
                None => cinta.hasta = Some(paso.linea),
                Some(c) => {
                    cinta.movido = match c.estado {
                        EstadoCasillero::Movido { linea } => Some(linea),
                        _ => None,
                    }
                }
            }
        }
        for (_, c) in variables(&paso.escena) {
            if !cintas.iter().any(|cinta| cinta.casillero == c.id) {
                cintas.push(CintaDeDueno {
                    casillero: c.id.clone(),
                    variable: c.nombre.clone(),
                    desde: c.linea_declaracion,
                    hasta: None,
                    movido: None,
                });
            }
        }
    }
    cintas
}

/// Qué casilleros son cada nombre del código. En una línea con paso, los que se ven antes o después
/// de darlo; en la línea de una firma, los de sus parámetros.
fn enlazar(codigo: &str, pasos: &[PasoResuelto]) -> Vec<Enlace> {
    let mut enlaces = Vec::new();
    for nombre in codigo::nombres(codigo) {
        let mut casilleros: Vec<Id> = Vec::new();
        for (k, paso) in pasos.iter().enumerate() {
            let antes = k.checked_sub(1).map(|k| &pasos[k].escena);
            for escena in antes.into_iter().chain([&paso.escena]) {
                for (_, c) in variables(escena) {
                    let aqui = paso.linea == nombre.linea && !c.tapado
                        || c.linea_declaracion == nombre.linea;
                    if aqui && c.nombre == nombre.texto && !casilleros.contains(&c.id) {
                        casilleros.push(c.id.clone());
                    }
                }
            }
        }
        if !casilleros.is_empty() {
            enlaces.push(Enlace {
                linea: nombre.linea,
                columna: nombre.columna,
                largo: nombre.texto.chars().count() as u16,
                casilleros,
            });
        }
    }
    enlaces
}
