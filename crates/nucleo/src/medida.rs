//! Lo que se apunta de cada respuesta para saber si un reto está bien hecho (plan 6.11.6, H04).
//!
//! Aquí va solo lo que nadie más que el núcleo sabe: cuántas veces se había visto el reto, qué opción del
//! **archivo** es la que se eligió (en pantalla van barajadas) o cuánto hacía del último repaso. La
//! interfaz lo junta con lo que sabe ella, como el tiempo, en el diario de la sesión.
//!
//! Nunca lleva nada de lo que se ha tecleado.
//!
//! **Rust que se ve aquí:** `collect::<Option<_>>()` junta muchos `Option` en uno: la lista entera
//! o, si falta alguno, `None` (paradas 8 y 15).

use serde::Serialize;

use crate::baraja::Baraja;
use crate::contenido::{CajaId, Cuerpo, ModoRespuesta, Nivel, Reto, RetoId, TipoReto};
use crate::evaluar::Respuesta;

/// Una rueda jugada: qué reto salió, en qué momento de la partida y con qué ayudas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct MedidaRueda {
    pub reto: RetoId,
    pub revision: u32,
    pub tipo: TipoReto,
    pub nivel: Nivel,
    /// La caja, si es de la historia.
    pub caja: Option<CajaId>,
    /// Rueda `posicion` de `total`, desde 1.
    pub posicion: u8,
    pub total: u8,
    /// Viene de otra parada, mezclada con las de esta.
    pub intercalada: bool,
    /// La vez que se ve este reto en la partida, contando esta: la primera es 1.
    pub vez: u32,
    /// La rueda ya se había jugado en esta caja y vuelve después de un tropiezo.
    pub vuelve: bool,
    /// Los días desde la última vez que se vio.
    pub visto_hace: Option<u32>,
    /// Lo elegido, con los puestos del archivo del reto (ver [`eleccion`]).
    pub eleccion: Option<Vec<u8>>,
    /// La pista más profunda que se ha abierto en la rueda, de 0 a 3, y si hubo estetoscopio gratis.
    pub pista: u8,
    pub estetoscopio_gratis: bool,
    pub silenciador: bool,
    /// Con fichas o tecleando, en los tipos que admiten las dos cosas.
    pub modo: Option<ModoRespuesta>,
    /// En el repaso: la caja de Leitner de su llave y los días desde la última vez que se practicó.
    pub leitner: Option<u8>,
    pub intervalo: Option<u32>,
}

/// Lo que se eligió, dicho con los puestos que las opciones tienen en el archivo, que no cambian de una
/// partida a otra. `None` si no era de elegir: lo tecleado no se apunta.
///
/// - Opciones, salidas, arreglos y preguntas sobre la ficha: el puesto de cada una. En «¿Qué imprime?»
///   la salida buena no está en la lista de equivocadas: es el puesto siguiente al último.
/// - «¿Compila?»: `[0, salida]` si se dice que compila y `[1, motivo]` si se dice que no.
/// - Huecos y patrones: el puesto de cada ficha en la paleta. Tipos: el de cada tipo en su lista.
/// - Señalar: las líneas.
pub fn eleccion(reto: &Reto, baraja: Baraja, respuesta: &Respuesta) -> Option<Vec<u8>> {
    // Como `ofrecer::barajadas`, con los puestos en vez de las opciones.
    let en_el_archivo = |cuantas: usize, puesto: u8| {
        let puestos = baraja.barajar((0..cuantas as u8).collect());
        puestos.get(usize::from(puesto)).copied()
    };
    let en_la_lista = |lista: &[String], valores: &[String]| -> Option<Vec<u8>> {
        let puesto = |valor: &String| lista.iter().position(|de| de == valor);
        valores.iter().map(|v| puesto(v).map(|p| p as u8)).collect()
    };
    match (&reto.cuerpo, respuesta) {
        (
            Cuerpo::OpcionMultiple {
                orden_fijo,
                opciones,
                ..
            },
            Respuesta::Opcion { .. } | Respuesta::Opciones { .. },
        ) => {
            let elegidas = match respuesta {
                Respuesta::Opciones { indices } => indices.clone(),
                Respuesta::Opcion { indice } => vec![*indice],
                _ => return None,
            };
            if *orden_fijo {
                return Some(elegidas);
            }
            let mut puestos: Vec<u8> = elegidas
                .into_iter()
                .map(|p| en_el_archivo(opciones.len(), p))
                .collect::<Option<_>>()?;
            // «Marca todas»: da igual en qué orden se marcaran.
            crate::mapa::ordenar(&mut puestos);
            Some(puestos)
        }
        (Cuerpo::PredecirSalida { salidas, .. }, Respuesta::Opcion { indice }) => {
            Some(vec![en_el_archivo(salidas.len() + 1, *indice)?])
        }
        (Cuerpo::Compila { salidas, .. }, Respuesta::Compila { salida }) => {
            Some(vec![0, en_el_archivo(salidas.len(), *salida)?])
        }
        (Cuerpo::Compila { motivos, .. }, Respuesta::NoCompila { motivo, .. }) => {
            Some(vec![1, en_el_archivo(motivos.len(), *motivo)?])
        }
        (Cuerpo::Arreglar { arreglos, .. }, Respuesta::Opcion { indice }) => {
            Some(vec![en_el_archivo(arreglos.len(), *indice)?])
        }
        (
            Cuerpo::Hueco {
                modo: ModoRespuesta::Elegir,
                fichas,
                ..
            },
            Respuesta::Huecos { valores },
        ) => en_la_lista(fichas, valores),
        (
            Cuerpo::CompletarMatch {
                modo: ModoRespuesta::Elegir,
                paleta,
                ..
            },
            Respuesta::Brazos { patrones },
        ) => en_la_lista(paleta, patrones),
        (Cuerpo::ElegirTipo { opciones, .. }, Respuesta::Tipos { por_fila }) => {
            en_la_lista(opciones, por_fila)
        }
        (Cuerpo::LeerFicha { .. }, Respuesta::Preguntas { por_pregunta }) => {
            Some(por_pregunta.clone())
        }
        (Cuerpo::Senalar { .. }, Respuesta::Lineas { lineas }) => {
            Some(lineas.iter().map(|l| (*l).min(63) as u8).collect())
        }
        _ => None,
    }
}

/// Cada respuesta equivocada que se ofrece en un reto de elegir una sola cosa: cómo la apunta
/// [`eleccion`] y qué dice. Vacía en los demás. Lo usan los informes, para saber qué opción no tienta a
/// nadie.
pub fn equivocadas(reto: &Reto) -> Vec<(Vec<u8>, String)> {
    fn malas<'a, T>(
        lista: &'a [crate::contenido::Conocida<T>],
        delante: &'a [u8],
        decir: impl Fn(&T) -> String + 'a,
    ) -> impl Iterator<Item = (Vec<u8>, String)> + 'a {
        (0u8..)
            .zip(lista)
            .filter(|(_, o)| !o.correcta)
            .map(move |(puesto, o)| ([delante, &[puesto]].concat(), decir(&o.valor)))
    }
    match &reto.cuerpo {
        Cuerpo::OpcionMultiple {
            varias: false,
            opciones,
            ..
        } => malas(opciones, &[], String::clone).collect(),
        Cuerpo::PredecirSalida {
            modo: ModoRespuesta::Elegir,
            salidas,
            ..
        } => malas(salidas, &[], |s| s.texto.clone()).collect(),
        Cuerpo::Compila {
            motivos, salidas, ..
        } => malas(salidas, &[0], |s| s.texto.clone())
            .chain(malas(motivos, &[1], String::clone))
            .collect(),
        Cuerpo::Arreglar {
            modo: ModoRespuesta::Elegir,
            arreglos,
            ..
        } => malas(arreglos, &[], |a| a.join(" · ")).collect(),
        _ => Vec::new(),
    }
}

/// Con fichas o tecleando, en los tipos en los que cambia lo difícil que es.
pub(crate) fn modo(reto: &Reto) -> Option<ModoRespuesta> {
    match &reto.cuerpo {
        Cuerpo::PredecirSalida { modo, .. }
        | Cuerpo::Hueco { modo, .. }
        | Cuerpo::Arreglar { modo, .. } => Some(*modo),
        _ => None,
    }
}
