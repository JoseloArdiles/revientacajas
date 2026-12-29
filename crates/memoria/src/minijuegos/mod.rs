//! Los cuatro **minijuegos** (plan 6.9.10): el mismo motor que las láminas, con las piezas en las
//! manos de quien juega.
//!
//! | Minijuego | Qué se coloca | Qué puede salir mal |
//! |---|---|---|
//! | [`furgon`] | cada dato, en el mostrador o en la consigna | va al sitio que no es |
//! | [`reparto`] | cada pase, en una línea de tiempo | E0499 y E0502, si se solapan |
//! | [`puertas`] | las puertas de un `match`, en orden | E0004, si una variante no tiene puerta |
//! | [`guardia`] | hasta cuándo dura cada pase | E0597, si dura más que su dueño |
//!
//! Una **jugada** es dónde está cada pieza, nada más: la web la guarda y pide la vista cada vez que
//! cambia algo. Aquí se convierte en un programa de verdad, con su guion, y decide el comprobador de
//! préstamos. La interfaz nunca juzga.
//!
//! **Rust que se ve aquí:** todo lo que cambia de un minijuego a otro es un `match` sobre [`Juego`]
//! que nombra los cuatro. Si un día hay un quinto, el compilador dirá en qué sitios falta (parada
//! 8).

pub mod furgon;
pub mod guardia;
pub mod puertas;
pub mod reparto;

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::escena::{ErrorPrestamo, Escena};
use crate::guion::{Guion, Op, Paso, ResultadoDeclarado};
use crate::mal::{Mal, mal};
use crate::resolver::{Resuelto, resolver};
use furgon::Carga;
use guardia::{DuenoDeTurno, PaseDeGuardia};
use puertas::{FichaQueCae, PuertaSuelta};
use reparto::PaseSuelto;

/// Un minijuego tal como se escribe en `contenido/distritos/*/minijuegos/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Minijuego {
    /// `M2-plano-del-archivo`: M, el número del minijuego y un nombre.
    pub id: String,
    pub titulo: String,
    /// Qué hay que conseguir.
    pub enunciado: String,
    /// Lo que se cuenta al resolverlo.
    pub explicacion: String,
    pub juego: Juego,
}
json::campos! { Minijuego { id, titulo, enunciado, explicacion, juego } }

/// Cuál de los cuatro es, con sus piezas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
pub enum Juego {
    /// M1, la carga del furgón.
    Furgon { cargas: Vec<Carga> },
    /// M2, el reparto de llaves.
    Reparto {
        /// Cuántos huecos tiene la línea de tiempo.
        huecos: u8,
        /// Los dueños: cada uno, un `String` que se llama así.
        duenos: Vec<String>,
        pases: Vec<PaseSuelto>,
    },
    /// M3, las puertas del `match`.
    Puertas {
        /// Lo que se mira: `Ficha`, `Option<u8>`...
        selector: String,
        /// Las variantes del `enum`. Vacío, si es uno de la biblioteca estándar.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        variantes: Vec<String>,
        puertas: Vec<PuertaSuelta>,
        fichas: Vec<FichaQueCae>,
    },
    /// M4, el turno de guardia.
    Guardia {
        horas: u8,
        duenos: Vec<DuenoDeTurno>,
        pases: Vec<PaseDeGuardia>,
        /// De qué hora a qué hora tiene que haber siempre alguien de guardia.
        cubrir: (u8, u8),
    },
}
json::variantes! {
    Juego {
        Furgon { cargas }, Reparto { huecos, duenos, pases },
        Puertas { selector, puertas, fichas; variantes }, Guardia { horas, duenos, pases, cubrir },
    }
}

/// Lo que hace falta para pintar un minijuego al abrirlo. No lleva nada que dé la solución.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct FichaMinijuego {
    pub id: String,
    pub titulo: String,
    pub enunciado: String,
    pub tablero: TableroMinijuego,
    /// Con qué jugada se empieza, y lo que se ve con ella.
    pub inicio: Jugada,
    pub vista: VistaMinijuego,
}

/// Lo que no se mueve.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum TableroMinijuego {
    /// Dos sitios: el 0 es el mostrador y el 1, la consigna.
    Furgon,
    /// Los huecos van del 1 a `huecos`.
    Reparto { huecos: u8, duenos: Vec<String> },
    /// Las puertas se ponen en los puestos 1, 2, 3...
    Puertas {
        selector: String,
        variantes: Vec<String>,
        fichas: Vec<FichaQueCae>,
    },
    /// Las horas van de la 1 a `horas`.
    Guardia {
        horas: u8,
        duenos: Vec<DuenoDeTurno>,
        cubrir: (u8, u8),
    },
}

/// Lo que se ve después de cada jugada.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaMinijuego {
    pub piezas: Vec<PiezaDeJuego>,
    /// El programa que forman las piezas colocadas.
    pub codigo: String,
    /// Lo que dice el Escribano de ese programa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorPrestamo>,
    /// Lo que falta o no cuadra y no es cosa del Escribano: una pieza sin colocar, una hora sin
    /// nadie...
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pega: Option<String>,
    pub resuelto: bool,
    /// Al resolverlo, lo que hay que llevarse de él.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicacion: Option<String>,
    /// Lo que lee el lector de pantalla.
    pub anuncio: String,
}

/// Una pieza que se puede mover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PiezaDeJuego {
    pub clase: ClasePieza,
    /// «pase de obra `cambio` sobre `plano`»
    pub nombre: String,
    /// El dueño al que mira, si es un pase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sobre: Option<String>,
    /// Dónde está. `None`: todavía en la mano.
    pub puesta: Option<u8>,
    /// Dónde está, con palabras: «en los huecos 3 a 5».
    pub donde: String,
    /// Cuántos huecos ocupa.
    pub largo: u8,
    /// Los sitios en los que cabe. Vacío: viene puesta y no se mueve.
    pub sitios: Vec<u8>,
    /// Tiene que ver con lo que no cuadra.
    pub mal: bool,
}

/// De qué es una pieza: cada clase se pinta a su manera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ClasePieza {
    Dato,
    Visita,
    Obra,
    Puerta,
}

impl PiezaDeJuego {
    /// Una pieza todavía sin colocar, que cabe en esos sitios.
    fn nueva(clase: ClasePieza, nombre: String, sitios: Vec<u8>) -> PiezaDeJuego {
        PiezaDeJuego {
            clase,
            nombre,
            sobre: None,
            puesta: None,
            donde: String::new(),
            largo: 1,
            sitios,
            mal: false,
        }
    }
}

/// Dónde está cada pieza, en el orden del minijuego: el lado del furgón, el hueco en el que empieza
/// el pase, el puesto de la puerta o la hora a la que acaba la guardia.
pub type Jugada = Vec<Option<u8>>;

impl Minijuego {
    /// La jugada con la que se empieza.
    pub fn inicio(&self) -> Jugada {
        match &self.juego {
            Juego::Furgon { cargas } => vec![None; cargas.len()],
            Juego::Reparto { pases, .. } => pases.iter().map(|p| p.fijo).collect(),
            Juego::Puertas { puertas, .. } => vec![None; puertas.len()],
            Juego::Guardia { pases, .. } => pases.iter().map(|p| Some(p.desde)).collect(),
        }
    }

    /// Lo que se pinta al abrirlo.
    pub fn ficha(&self) -> Result<FichaMinijuego, Mal> {
        let inicio = self.inicio();
        Ok(FichaMinijuego {
            id: self.id.clone(),
            titulo: self.titulo.clone(),
            enunciado: self.enunciado.clone(),
            tablero: match &self.juego {
                Juego::Furgon { .. } => TableroMinijuego::Furgon,
                Juego::Reparto { huecos, duenos, .. } => TableroMinijuego::Reparto {
                    huecos: *huecos,
                    duenos: duenos.clone(),
                },
                Juego::Puertas {
                    selector,
                    variantes,
                    fichas,
                    ..
                } => TableroMinijuego::Puertas {
                    selector: selector.clone(),
                    variantes: variantes.clone(),
                    fichas: fichas.clone(),
                },
                Juego::Guardia {
                    horas,
                    duenos,
                    cubrir,
                    ..
                } => TableroMinijuego::Guardia {
                    horas: *horas,
                    duenos: duenos.clone(),
                    cubrir: *cubrir,
                },
            },
            vista: self.ver(&inicio)?,
            inicio,
        })
    }

    /// Por qué no vale esa jugada, si es imposible. No depende de lo que se ha escrito, sino de lo que se toca: hay que
    /// mirarlo antes de [`ver`](Self::ver), que en la web da por buena la jugada.
    pub fn no_cabe(&self, jugada: &[Option<u8>]) -> Option<String> {
        let piezas = self.piezas(jugada);
        if piezas.len() != jugada.len() {
            return Some(format!(
                "hay {} piezas y la jugada coloca {}",
                piezas.len(),
                jugada.len()
            ));
        }
        let mut puestas = piezas.iter().zip(self.inicio());
        let mal_puesta = puestas.find(|(pieza, inicial)| match pieza.puesta {
            None => inicial.is_some(),
            Some(sitio) => !pieza.sitios.contains(&sitio) && *inicial != Some(sitio),
        });
        mal_puesta.map(|(pieza, _)| format!("ahí no cabe {}", pieza.nombre))
    }

    /// Cómo queda todo con esa jugada. Un error es una jugada imposible, que la web no deja hacer.
    pub fn ver(&self, jugada: &[Option<u8>]) -> Result<VistaMinijuego, Mal> {
        if let Some(motivo) = self.no_cabe(jugada) {
            return Err(mal!("{}: {motivo}", self.id));
        }
        let piezas = self.piezas(jugada);
        let mut programa = match &self.juego {
            Juego::Furgon { cargas } => furgon::programa(cargas),
            Juego::Reparto {
                huecos,
                duenos,
                pases,
            } => reparto::programa(*huecos, duenos, pases, jugada),
            Juego::Puertas {
                selector,
                variantes,
                puertas,
                fichas,
            } => puertas::programa(selector, variantes, puertas, fichas, jugada),
            Juego::Guardia {
                horas,
                duenos,
                pases,
                ..
            } => guardia::programa(*horas, duenos, pases, jugada),
        };
        let guion = programa.guion();
        let resuelto = resolver(&guion).map_err(|e| mal!("{}: {e}", self.id))?;
        let mut vista = VistaMinijuego {
            piezas,
            codigo: guion.codigo,
            error: resuelto.error.clone(),
            pega: None,
            resuelto: false,
            explicacion: None,
            anuncio: String::new(),
        };
        self.juzgar(&programa.lineas, &resuelto, jugada, &mut vista);
        vista.resuelto = vista.error.is_none() && vista.pega.is_none();
        vista.explicacion = vista.resuelto.then(|| self.explicacion.clone());
        vista.anuncio = vista.anunciar();
        Ok(vista)
    }

    fn piezas(&self, jugada: &[Option<u8>]) -> Vec<PiezaDeJuego> {
        let mut piezas: Vec<PiezaDeJuego> = match &self.juego {
            Juego::Furgon { cargas } => cargas.iter().map(Carga::pieza).collect(),
            Juego::Reparto { huecos, pases, .. } => {
                pases.iter().map(|p| p.pieza(*huecos)).collect()
            }
            Juego::Puertas { puertas, .. } => {
                puertas.iter().map(|p| p.pieza(puertas.len())).collect()
            }
            Juego::Guardia { horas, pases, .. } => pases.iter().map(|p| p.pieza(*horas)).collect(),
        };
        for (pieza, puesta) in piezas.iter_mut().zip(jugada) {
            pieza.puesta = *puesta;
            pieza.donde = match puesta {
                Some(sitio) => self.donde(*sitio, pieza.largo),
                None => "sin colocar".into(),
            };
        }
        piezas
    }

    /// El nombre de un sitio.
    fn donde(&self, sitio: u8, largo: u8) -> String {
        match &self.juego {
            Juego::Furgon { .. } if sitio == furgon::MOSTRADOR => "en el mostrador".into(),
            Juego::Furgon { .. } => "en la consigna".into(),
            Juego::Reparto { .. } if largo == 1 => format!("en el hueco {sitio}"),
            Juego::Reparto { .. } => format!("en los huecos {sitio} a {}", sitio + largo - 1),
            Juego::Puertas { .. } => format!("en el puesto {sitio}"),
            Juego::Guardia { .. } => format!("hasta la hora {sitio}"),
        }
    }

    /// Lo que no cuadra, además de lo que diga el Escribano, y las piezas que tienen la culpa.
    fn juzgar(
        &self,
        lineas: &[Linea],
        resuelto: &Resuelto,
        jugada: &[Option<u8>],
        vista: &mut VistaMinijuego,
    ) {
        if let Some(error) = &vista.error {
            // Las líneas del error llevan a las piezas que las escribieron.
            for (linea, n) in lineas.iter().zip(1..) {
                if (error.linea == n || error.relacionadas.contains(&n))
                    && let Some(pieza) = linea.pieza
                {
                    vista.piezas[pieza].mal = true;
                }
            }
        }
        let sin_poner = vista.piezas.iter().filter(|p| p.puesta.is_none()).count();
        match &self.juego {
            Juego::Furgon { cargas } => {
                if sin_poner > 0 {
                    vista.pega = Some(quedan(sin_poner));
                } else if let Some(escena) = ultima(resuelto) {
                    furgon::juzgar(cargas, escena, vista);
                }
            }
            Juego::Reparto { .. } => {
                if sin_poner > 0 {
                    vista.pega = Some(quedan(sin_poner));
                }
            }
            Juego::Puertas {
                selector,
                variantes,
                puertas,
                fichas,
            } => puertas::juzgar(selector, variantes, puertas, fichas, jugada, vista),
            Juego::Guardia { pases, cubrir, .. } => {
                guardia::juzgar(pases, *cubrir, jugada, vista);
            }
        }
    }
}

fn quedan(sin_poner: usize) -> String {
    match sin_poner {
        1 => "Queda una pieza sin colocar.".into(),
        n => format!("Quedan {n} piezas sin colocar."),
    }
}

fn ultima(resuelto: &Resuelto) -> Option<&Escena> {
    resuelto.pasos.last().map(|p| &p.escena)
}

impl VistaMinijuego {
    fn anunciar(&self) -> String {
        let mut texto = String::new();
        if let Some(error) = &self.error {
            texto.clone_from(&error.mensaje);
        }
        if let Some(pega) = &self.pega {
            if !texto.is_empty() {
                texto.push(' ');
            }
            texto.push_str(pega);
        }
        if texto.is_empty() {
            texto.push_str("Todo cuadra: el programa compila.");
        }
        texto
    }
}

/// Un programa que se escribe línea a línea, cada una con lo que pasa en ella.
#[derive(Default)]
struct Programa {
    lineas: Vec<Linea>,
    escena: &'static str,
    /// Cuántos bloques hay abiertos.
    sangria: usize,
}

struct Linea {
    codigo: String,
    ops: Vec<Op>,
    /// La pieza que la escribió.
    pieza: Option<usize>,
}

impl Programa {
    fn nuevo(escena: &'static str) -> Programa {
        Programa {
            escena,
            ..Programa::default()
        }
    }

    /// Escribe una línea. Si acaba en `{`, las siguientes van más adentro; con `}`, más afuera.
    fn linea(&mut self, codigo: &str, pieza: Option<usize>, ops: Vec<Op>) {
        if codigo.starts_with('}') {
            self.sangria -= 1;
        }
        let mut texto = "    ".repeat(self.sangria);
        texto.push_str(codigo);
        if codigo.ends_with('{') {
            self.sangria += 1;
        }
        self.lineas.push(Linea {
            codigo: texto,
            ops,
            pieza,
        });
    }

    /// El guion del programa. Se lleva las operaciones de las líneas en vez de copiarlas: después solo
    /// hacen falta el código y la pieza, y la copia de `Op` pesaba 6 KB en el WASM.
    fn guion(&mut self) -> Guion {
        let mut codigo = String::new();
        for linea in &self.lineas {
            let _ = writeln!(codigo, "{}", linea.codigo);
        }
        Guion {
            id: String::new(),
            titulo: String::new(),
            escena: self.escena.into(),
            codigo,
            resultado: ResultadoDeclarado::Compila { salida: None },
            sonda: None,
            simplificado: None,
            optimizado: false,
            lineas_sin_paso: Vec::new(),
            archivos: Vec::new(),
            pasos: self
                .lineas
                .iter_mut()
                .zip(1..)
                .filter(|(linea, _)| !linea.ops.is_empty())
                .map(|(linea, n)| Paso {
                    linea: n,
                    ops: std::mem::take(&mut linea.ops),
                    narracion: String::new(),
                    hipotesis: None,
                    supuesta: None,
                    otra_vez: false,
                })
                .collect(),
        }
    }
}

/// Lee un minijuego escrito en TOML.
#[cfg(feature = "toml")]
pub fn leer_minijuego(texto: &str) -> Result<Minijuego, String> {
    toml::from_str(texto).map_err(|e| e.to_string())
}

/// Más jugadas que estas no se prueban: el minijuego es demasiado grande.
const MAXIMO_JUGADAS: usize = 10_000;

/// Comprueba un minijuego: que tiene solución, que no empieza resuelto y que el motor entiende todas
/// sus jugadas. Prueba **todas** las combinaciones, así que es para `cargo xtask contenido`.
pub fn validar_minijuego(minijuego: &Minijuego) -> Vec<String> {
    let mut problemas = forma(minijuego);
    if !problemas.is_empty() {
        return problemas;
    }
    match minijuego.ver(&minijuego.inicio()) {
        Ok(vista) if vista.resuelto => problemas.push("empieza ya resuelto".into()),
        Ok(_) => {}
        Err(e) => return vec![e.to_string()],
    }
    let Some(jugadas) = todas_las_jugadas(minijuego) else {
        return vec![format!(
            "tiene más de {MAXIMO_JUGADAS} jugadas posibles: son demasiadas piezas o demasiados huecos"
        )];
    };
    let mut con_solucion = false;
    for jugada in jugadas {
        match minijuego.ver(&jugada) {
            Ok(vista) => con_solucion |= vista.resuelto,
            Err(e) => return vec![e.to_string()],
        }
    }
    if !con_solucion {
        problemas.push("no tiene solución".into());
    }
    problemas
}

/// Una jugada de cada clase: la primera que lo resuelve y la primera con cada error. Son las que
/// `cargo xtask contenido --verificar` compila con `rustc`.
pub fn muestra(minijuego: &Minijuego) -> Vec<VistaMinijuego> {
    let mut muestra: Vec<VistaMinijuego> = Vec::new();
    let codigo = |v: &VistaMinijuego| v.error.as_ref().map(|e| e.codigo.clone());
    for jugada in todas_las_jugadas(minijuego).unwrap_or_default() {
        if let Ok(vista) = minijuego.ver(&jugada)
            && (vista.resuelto || vista.error.is_some())
            && muestra.iter().all(|v| codigo(v) != codigo(&vista))
        {
            muestra.push(vista);
        }
    }
    muestra
}

/// Todas las jugadas con todas las piezas puestas. `None`: son demasiadas para probarlas.
fn todas_las_jugadas(minijuego: &Minijuego) -> Option<Vec<Jugada>> {
    // Las puertas, además, se pueden quedar sin poner.
    let sueltas = matches!(minijuego.juego, Juego::Puertas { .. });
    let opciones: Vec<Jugada> = minijuego
        .piezas(&minijuego.inicio())
        .into_iter()
        .map(|p| {
            let mut sitios: Jugada = p.sitios.into_iter().map(Some).collect();
            if sitios.is_empty() || sueltas {
                sitios.push(p.puesta);
            }
            sitios
        })
        .collect();
    let cuantas = opciones
        .iter()
        .try_fold(1usize, |n, o| n.checked_mul(o.len()))
        .filter(|&n| n <= MAXIMO_JUGADAS)?;
    // Como un candado de combinación: cada pieza es un disco con sus sitios.
    let combinacion = |mut n: usize| -> Jugada {
        let disco = |o: &Jugada| {
            let puesta = o[n % o.len()];
            n /= o.len();
            puesta
        };
        opciones.iter().map(disco).collect()
    };
    let jugadas = (0..cuantas).map(combinacion);
    Some(
        jugadas
            .filter(|j| !sueltas || puertas::en_fila(j))
            .collect(),
    )
}

/// Lo que se puede decir sin jugar.
fn forma(minijuego: &Minijuego) -> Vec<String> {
    let mut problemas = Vec::new();
    let numero = match minijuego.juego {
        Juego::Furgon { .. } => "M1-",
        Juego::Reparto { .. } => "M2-",
        Juego::Puertas { .. } => "M3-",
        Juego::Guardia { .. } => "M4-",
    };
    let nombre = minijuego.id.strip_prefix(numero).unwrap_or_default();
    let bueno = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if nombre.is_empty() || !nombre.chars().all(bueno) {
        problemas.push(format!(
            "id «{}»: tiene que ser {numero} y un nombre en minúsculas con guiones",
            minijuego.id
        ));
    }
    for (campo, texto) in [
        ("titulo", &minijuego.titulo),
        ("enunciado", &minijuego.enunciado),
        ("explicacion", &minijuego.explicacion),
    ] {
        if texto.trim().is_empty() {
            problemas.push(format!("{campo}: está vacío"));
        }
    }
    match &minijuego.juego {
        Juego::Furgon { cargas } => furgon::forma(cargas, &mut problemas),
        Juego::Reparto {
            huecos,
            duenos,
            pases,
        } => reparto::forma(*huecos, duenos, pases, &mut problemas),
        Juego::Puertas {
            puertas, fichas, ..
        } => {
            if puertas.is_empty() || fichas.is_empty() {
                problemas.push("necesita puertas y fichas".into());
            }
        }
        Juego::Guardia {
            horas,
            duenos,
            pases,
            cubrir,
        } => guardia::forma(*horas, duenos, pases, *cubrir, &mut problemas),
    }
    problemas
}
