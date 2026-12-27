//! La mesa de las rampas (lámina L12): el selector de cada `enum`, el tubo por el que caen las fichas y sus
//! rampas.
//!
//! De arriba abajo: los selectores, la boca del tubo (`match orden`) y un renglón por rampa. El tubo baja por la
//! izquierda de todos los renglones, y cada rampa acaba a la derecha, en su bandeja. La ficha está en la boca o en
//! la bandeja de la rampa por la que ha bajado; si no ha encajado en ninguna, al final del tubo.
//!
//! **Rust que se ve aquí:** `Caja { y, ..dentro }` copia una caja cambiando solo lo que se dice
//! (parada 7). Vale porque `Caja` es `Copy`: `dentro` se puede seguir usando (parada 5).

use super::{
    ALTO_CASILLERO, Caja, Celda, HUECO, LETRA, Pieza, Plano, RELLENO_BANDEJA, TITULO_ZONA,
    envolver, nodo,
};
use crate::codigo::{de_nombre, es_minuscula};
use crate::escena::{ClaseTarjeta, Tablero, Tarjeta};
use crate::guion::FormaRampas;
use crate::texto::Texto;

/// Lo que ocupa el tubo, a la izquierda de cada rampa.
const TUBO: i32 = 34;
/// Lo que ocupa el final de cada rampa, la bandeja, y lo que añade delante su portero.
const BANDEJA: i32 = 52;
const PORTERO: i32 = 40;
const ALTO_RAMPA: i32 = 54;
/// Un renglón para `match orden` y otro para la ficha que entra.
const ALTO_BOCA: i32 = 46;
/// Entre una rampa y la de abajo.
const ENTRE_RAMPAS: i32 = 4;
/// El final del tubo, cuando la ficha puede seguir de largo.
const SALIDA: i32 = 34;
const FICHA: i32 = 26;
/// El dial del selector, con su nombre encima.
const DIAL: i32 = 56;
const NOMBRE_SELECTOR: i32 = 24;
const ALTO_POSICION: i32 = 24;

impl Plano<'_> {
    /// Devuelve el alto de la zona, como `colocar_tablero`.
    pub(super) fn colocar_rampas(&mut self, tablero: &Tablero, zona: Caja, reservado: i32) -> i32 {
        let definiciones = &self.escena.definiciones;
        let forma = definiciones.forma;
        let sitio = self.nodos.len();
        let dentro = Caja {
            x: zona.x + RELLENO_BANDEJA,
            y: zona.y + TITULO_ZONA,
            ancho: zona.ancho - 2 * RELLENO_BANDEJA,
            alto: 0,
        };
        let de = |clase| tablero.tarjetas.iter().filter(move |t| t.clase == clase);
        let mut y = dentro.y;
        for molde in de(ClaseTarjeta::Molde) {
            y += self.colocar_selector(molde, Caja { y, ..dentro }) + HUECO;
        }

        let rampas: Vec<&Tarjeta> = de(ClaseTarjeta::Rampa).collect();
        let ficha = de(ClaseTarjeta::Ficha).next();
        if !rampas.is_empty() {
            let caja = Caja {
                y,
                alto: ALTO_BOCA,
                ..dentro
            };
            let sobre = &definiciones.sobre;
            let boca = Pieza::Boca {
                rotulo: match forma {
                    FormaRampas::Match => format!("match {sobre}"),
                    FormaRampas::IfLet => format!("if let … = {sobre}"),
                    FormaRampas::LetElse => format!("let … = {sobre} else"),
                },
                valor: ficha.map(|f| f.titulo.clone()),
            };
            self.nodos.push(nodo("boca", caja, boca));
            y += ALTO_BOCA + ENTRE_RAMPAS;
        }
        // Un `if let` sin `else`: lo que no encaja sigue por el tubo.
        let con_salida = forma == FormaRampas::IfLet && rampas.len() == 1;
        let hasta = ficha.map(|f| f.fila);
        let mut parada = None;
        for (n, t) in rampas.iter().enumerate() {
            let portero = t.titulo.donde(" if ").is_some();
            let ancho = dentro.ancho - TUBO - BANDEJA - if portero { PORTERO } else { 0 };
            let titulo = envolver(&t.titulo, ancho / LETRA);
            let detalle = envolver(&t.detalle, ancho / 7);
            let alto = 21 + 18 * titulo.len() as i32 + 15 * detalle.len() as i32;
            let caja = Caja {
                y,
                alto: alto.max(ALTO_RAMPA),
                ..dentro
            };
            if hasta == Some(t.fila) {
                parada = Some(Caja {
                    x: caja.x + caja.ancho - FICHA - 9,
                    y: caja.y + caja.alto - FICHA - 9,
                    ancho: FICHA,
                    alto: FICHA,
                });
            }
            let pieza = Pieza::Rampa {
                estado: t.estado,
                portero,
                resto: es_resto(&t.titulo),
                titulo,
                detalle,
                recorrida: hasta.is_some_and(|fila| t.fila <= fila),
                ultima: n + 1 == rampas.len() && !con_salida,
            };
            self.nodos.push(nodo(&t.id, caja, pieza));
            y += caja.alto + ENTRE_RAMPAS;
        }
        if con_salida {
            let caja = Caja {
                y,
                alto: SALIDA,
                ..dentro
            };
            let de_largo = ficha.is_some() && parada.is_none();
            self.nodos
                .push(nodo("salida", caja, Pieza::Salida { de_largo }));
            if de_largo {
                parada = Some(Caja {
                    x: caja.x + (TUBO - 8 - FICHA) / 2,
                    y: caja.y + (SALIDA - FICHA) / 2 + 2,
                    ancho: FICHA,
                    alto: FICHA,
                });
            }
            y += SALIDA + ENTRE_RAMPAS;
        }
        if let (Some(ficha), Some(caja)) = (ficha, parada) {
            let valor = ficha.titulo.clone();
            self.nodos
                .push(nodo(&ficha.id, caja, Pieza::Ficha { valor }));
        }

        let alto = (y - zona.y + HUECO)
            .max(TITULO_ZONA + ALTO_CASILLERO / 2)
            .max(reservado);
        let titulo = match (forma, rampas.is_empty()) {
            (_, true) => "La mesa",
            (FormaRampas::Match, _) => "La mesa (match)",
            (FormaRampas::IfLet, _) => "La mesa (if let)",
            (FormaRampas::LetElse, _) => "La mesa (let … else)",
        };
        let pieza = Pieza::Zona {
            titulo: titulo.into(),
            vacia: tablero.tarjetas.is_empty(),
        };
        self.nodos
            .insert(sitio, nodo("zona-tablero", Caja { alto, ..zona }, pieza));
        alto
    }

    /// El selector de un `enum`: el dial a la izquierda y, a la derecha, sus posiciones, que siguen en el renglón de
    /// abajo si no caben. Devuelve su alto.
    fn colocar_selector(&mut self, molde: &Tarjeta, zona: Caja) -> i32 {
        // `Option` y `Result` vienen con Rust: el apartado y el telegrama.
        let apartado = molde.titulo.contains('<');
        let aguja = self.escena.definiciones.aguja.as_ref();
        let suyo = molde.titulo.split('<').next().unwrap_or(&molde.titulo);
        let aguja = aguja.filter(|a| a.selector == suyo);
        let (izquierda, derecha) = (DIAL + 18, zona.ancho - 6);
        let (mut x, mut y) = (izquierda, NOMBRE_SELECTOR + 2);
        let mut posiciones = Vec::new();
        let mut resto = molde.detalle.as_str();
        while !resto.is_empty() {
            let (texto, siguiente) = resto.partido(" · ").unwrap_or((resto, ""));
            resto = siguiente;
            let ancho = (texto.chars().count() as i32 * LETRA + 18).min(derecha - izquierda);
            if x > izquierda && x + ancho > derecha {
                x = izquierda;
                y += ALTO_POSICION + 4;
            }
            posiciones.push(Celda {
                x,
                y,
                ancho,
                texto: texto.into(),
            });
            x += ancho + 6;
        }
        let nombre = |p: &Celda| p.texto.split(['(', '{', ' ']).next().map(String::from);
        let actual = aguja.and_then(|a| {
            let buscada = Some(a.variante.clone());
            posiciones.iter().position(|p| nombre(p) == buscada)
        });
        let alto = (y + ALTO_POSICION + 8).max(NOMBRE_SELECTOR + DIAL + 6);
        let pieza = Pieza::Selector {
            titulo: if apartado {
                molde.titulo.clone()
            } else {
                format!("enum {}", molde.titulo)
            },
            apartado,
            posiciones,
            actual,
            valor: aguja.map(|a| a.valor.clone()),
        };
        self.nodos
            .push(nodo(&molde.id, Caja { alto, ..zona }, pieza));
        alto
    }
}

/// `_`, `else` o un nombre suelto: recoge todo lo que le llegue.
fn es_resto(patron: &str) -> bool {
    let patron = patron.partido(" if ").map_or(patron, |(p, _)| p).trim();
    patron.starts_with(|c: char| es_minuscula(c) || c == '_')
        && patron.chars().all(de_nombre)
        && !matches!(patron, "true" | "false")
}

/// ¿En qué posición del selector está este valor? El número de la posición, desde 0, y cuántas hay.
pub(super) fn posicion(
    selectores: &[(String, Vec<String>)],
    tipo: &str,
    variante: &str,
) -> Option<(usize, usize)> {
    let (_, variantes) = selectores.iter().find(|(nombre, _)| nombre == tipo)?;
    let suya = |v: &String| v.split(['(', '{', ' ']).next() == Some(variante);
    Some((variantes.iter().position(suya)?, variantes.len()))
}
