//! `disponer`: dónde va cada pieza de la escena (plan 6.9.6).
//!
//! Es una función pura y determinista: la misma escena y el mismo ancho dan siempre las mismas
//! coordenadas. Las coordenadas son enteros en unidades SVG, así las instantáneas no dependen de
//! cómo redondea cada máquina los decimales.
//!
//! Reglas:
//!
//! - **Zonas.** Con 360 de ancho o más, mostrador a la izquierda (46 %), consigna a la derecha
//!   (46 %) y un 8 % de calle. Con menos (móvil), el mostrador encima y la consigna debajo.
//! - **Bandejas.** La de la función actual queda arriba. Dentro, los casilleros en orden de
//!   declaración; uno movido o tapado no se quita hasta que se cierra su bloque, así nada salta.
//! - **Taquillas.** En orden de creación, hasta 3 por fila si caben. Un texto ocupa una casilla por
//!   byte (la `ñ`, dos: cinta de teletipo); si no cabe en una fila, sigue en la siguiente.
//! - **Llaves y pases.** Un icono en el casillero que los guarda; un pase temporal flota junto al
//!   casillero del dueño. Cada uno con su conector (una curva de Bézier) hasta lo que abre o mira.
//!
//! Cada pieza conserva su `id`: si la llave pasa de `botin` a `maleta`, cambian sus coordenadas
//! pero no su `id`, y la piel la desliza de un sitio a otro.

use serde::{Deserialize, Serialize};

use crate::escena::{
    Casillero, Contenido, Destino, Escena, EstadoCasillero, EstadoTaquilla, FormaTaquilla, Id,
    Pase, Taquilla,
};
use crate::guion::TipoPase;

/// Ancho de referencia: la columna de la lámina en escritorio.
pub const ANCHO_REFERENCIA: i32 = 480;
/// Por debajo de este ancho, las zonas van una encima de otra.
pub const ANCHO_MINIMO_LADO_A_LADO: i32 = 360;

const MARGEN: i32 = 8;
const TITULO_ZONA: i32 = 28;
const HUECO: i32 = 8;
const RELLENO_BANDEJA: i32 = 10;
const CABECERA_BANDEJA: i32 = 26;
const ALTO_CASILLERO: i32 = 48;
const CABECERA_AMBITO: i32 = 22;
const SANGRIA_AMBITO: i32 = 10;
const ICONO: i32 = 28;
const CELDA: i32 = 16;
const CELDA_ESTANTE: i32 = 40;
const ALTO_CELDA: i32 = 22;
const CABECERA_TAQUILLA: i32 = 22;
const PIE_TAQUILLA: i32 = 20;
const RELLENO_TAQUILLA: i32 = 6;
const ANCHO_MINIMO_TAQUILLA: i32 = 76;
const TAQUILLAS_POR_FILA: usize = 3;

/// Todo lo que la piel necesita para dibujar un paso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Disposicion {
    pub ancho: i32,
    pub alto: i32,
    /// ¿Mostrador y consigna lado a lado (`true`) o uno encima del otro?
    pub lado_a_lado: bool,
    /// En orden de dibujo: zonas, bandejas, ámbitos, casilleros, taquillas, llaves y pases.
    pub nodos: Vec<Nodo>,
    pub conectores: Vec<Conector>,
}

/// Una pieza colocada: su caja y lo que es.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Nodo {
    pub id: Id,
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub alto: i32,
    /// ¿Cambió en este paso? Lleva halo, con cualquier nivel de animación (canon K60).
    pub halo: bool,
    pub marca: Marca,
    pub pieza: Pieza,
}

/// Si la pieza tiene que ver con el error del Escribano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Marca {
    Ninguna,
    /// La ✕: aquí para el Escribano.
    Culpable,
    /// Realce: tiene que ver con las líneas relacionadas del error.
    Relacionada,
}

/// Qué pieza es, con lo que la piel necesita para dibujarla.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "clase", rename_all = "snake_case")]
pub enum Pieza {
    Zona {
        titulo: String,
        vacia: bool,
    },
    Bandeja {
        funcion: String,
    },
    /// Un bloque interior: recuadro discontinuo «bloque de la línea 3».
    Ambito {
        linea: u16,
    },
    Casillero {
        nombre: String,
        tipo: String,
        mutable: bool,
        estado: EstadoCasillero,
        tapado: bool,
        /// El valor si vive en la bandeja (`5`), o `None` si es una llave o un pase.
        valor: Option<String>,
    },
    Taquilla {
        numero: u16,
        estado: EstadoTaquilla,
        estante: bool,
        ocupado: usize,
        /// `None`: «capacidad: suficiente».
        capacidad: Option<usize>,
        celdas: Vec<Celda>,
    },
    Llave {
        /// El número de la taquilla que abre, para la descripción.
        taquilla: u16,
    },
    Pase {
        tipo: TipoPase,
        vivo: bool,
        temporal: bool,
        motivo: Option<String>,
    },
}

/// Una casilla de una taquilla, con coordenadas relativas a la taquilla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Celda {
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub texto: String,
}

/// Una curva desde una llave o un pase hasta lo que abre o mira.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Conector {
    pub id: Id,
    pub clase: ClaseConector,
    /// Curva de Bézier cúbica: `M desde C control1 control2 hasta`.
    pub desde: Punto,
    pub control1: Punto,
    pub control2: Punto,
    pub hasta: Punto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ClaseConector {
    Llave,
    Visita,
    Obra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Punto {
    pub x: i32,
    pub y: i32,
}

/// Un rectángulo de trabajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Caja {
    x: i32,
    y: i32,
    ancho: i32,
    alto: i32,
}

/// Calcula dónde va cada pieza de `escena` en una lámina de `ancho` unidades.
pub fn disponer(escena: &Escena, ancho: i32) -> Disposicion {
    disponer_con(escena, ancho, 0)
}

/// Como [`disponer`], con el mostrador de `alto_mostrador` unidades como mínimo. Al preparar una
/// lámina entera se usa el alto mayor de todos los pasos: así, en móvil, la consigna (que va
/// debajo) no baja cada vez que el mostrador crece, y nada salta de sitio.
pub fn disponer_con(escena: &Escena, ancho: i32, alto_mostrador: i32) -> Disposicion {
    let ancho = ancho.max(240);
    let lado_a_lado = ancho >= ANCHO_MINIMO_LADO_A_LADO;
    let util = ancho - 2 * MARGEN;
    let (ancho_mostrador, x_consigna, ancho_consigna) = if lado_a_lado {
        let m = util * 46 / 100;
        let c = util * 46 / 100;
        (m, MARGEN + util - c, c)
    } else {
        (util, MARGEN, util)
    };

    let mut d = Disposicion {
        ancho,
        alto: 0,
        lado_a_lado,
        nodos: Vec::new(),
        conectores: Vec::new(),
    };

    // 1. El mostrador. Las zonas se meten al principio cuando se sabe su alto.
    let mostrador = Caja {
        x: MARGEN,
        y: MARGEN,
        ancho: ancho_mostrador,
        alto: 0,
    };
    let mut piezas = Vec::new();
    let fondo_mostrador =
        colocar_mostrador(escena, mostrador, &mut piezas).max(MARGEN + alto_mostrador);

    // 2. La consigna: a la derecha o debajo.
    let y_consigna = if lado_a_lado {
        MARGEN
    } else {
        fondo_mostrador + 2 * HUECO
    };
    let consigna = Caja {
        x: x_consigna,
        y: y_consigna,
        ancho: ancho_consigna,
        alto: 0,
    };
    let fondo_consigna = colocar_consigna(escena, consigna, &mut piezas);

    // 3. Las zonas, con el alto que ha quedado. Lado a lado, las dos igual de altas.
    let (alto_mostrador, alto_consigna) = if lado_a_lado {
        let alto = fondo_mostrador.max(fondo_consigna) - MARGEN;
        (alto, alto)
    } else {
        (fondo_mostrador - MARGEN, fondo_consigna - y_consigna)
    };
    d.nodos.push(nodo(
        "zona-mostrador",
        Caja {
            alto: alto_mostrador,
            ..mostrador
        },
        Pieza::Zona {
            titulo: "Mostrador (pila)".into(),
            vacia: escena.bandejas.is_empty(),
        },
    ));
    d.nodos.push(nodo(
        "zona-consigna",
        Caja {
            alto: alto_consigna,
            ..consigna
        },
        Pieza::Zona {
            titulo: "Consigna (montículo)".into(),
            vacia: escena.taquillas.is_empty(),
        },
    ));
    d.nodos.extend(piezas);

    // 4. Llaves y pases, encima de todo, y sus conectores.
    colocar_llaves_y_pases(escena, &mut d);

    d.alto = fondo_mostrador.max(fondo_consigna) + MARGEN;
    marcar(escena, &mut d);
    d
}

fn nodo(id: &str, caja: Caja, pieza: Pieza) -> Nodo {
    Nodo {
        id: id.into(),
        x: caja.x,
        y: caja.y,
        ancho: caja.ancho,
        alto: caja.alto,
        halo: false,
        marca: Marca::Ninguna,
        pieza,
    }
}

/// Coloca bandejas, ámbitos y casilleros. Devuelve la `y` donde acaba el mostrador.
fn colocar_mostrador(escena: &Escena, zona: Caja, nodos: &mut Vec<Nodo>) -> i32 {
    let mut y = zona.y + TITULO_ZONA;
    // La bandeja de la función actual (la última) va arriba.
    for bandeja in escena.bandejas.iter().rev() {
        let y_bandeja = y;
        let indice_bandeja = nodos.len();
        nodos.push(nodo(
            &bandeja.id,
            Caja {
                alto: 0,
                y: y_bandeja,
                ..zona
            },
            Pieza::Bandeja {
                funcion: bandeja.funcion.clone(),
            },
        ));
        let mut x = zona.x + RELLENO_BANDEJA;
        let mut ancho = zona.ancho - 2 * RELLENO_BANDEJA;
        y += CABECERA_BANDEJA;
        // Cada ámbito interior va dentro del anterior: se apuntan para cerrarlos al final.
        let mut abiertos: Vec<usize> = Vec::new();
        for (i, ambito) in bandeja.ambitos.iter().enumerate() {
            if i > 0 {
                abiertos.push(nodos.len());
                nodos.push(nodo(
                    &ambito.id,
                    Caja {
                        x,
                        y,
                        ancho,
                        alto: 0,
                    },
                    Pieza::Ambito {
                        linea: ambito.linea_apertura,
                    },
                ));
                y += CABECERA_AMBITO;
                x += SANGRIA_AMBITO;
                ancho -= 2 * SANGRIA_AMBITO;
            }
            for c in &ambito.casilleros {
                nodos.push(nodo(
                    &c.id,
                    Caja {
                        x,
                        y,
                        ancho,
                        alto: ALTO_CASILLERO,
                    },
                    pieza_casillero(c),
                ));
                y += ALTO_CASILLERO + HUECO;
            }
        }
        for indice in abiertos.into_iter().rev() {
            y += RELLENO_BANDEJA / 2;
            nodos[indice].alto = y - nodos[indice].y;
            y += HUECO / 2;
        }
        y = y.max(y_bandeja + CABECERA_BANDEJA + ALTO_CASILLERO / 2);
        y += RELLENO_BANDEJA - HUECO / 2;
        nodos[indice_bandeja].alto = y - y_bandeja;
        y += HUECO;
    }
    // Un mostrador vacío conserva algo de alto, para que el título no quede solo.
    y.max(zona.y + TITULO_ZONA + ALTO_CASILLERO)
}

fn pieza_casillero(c: &Casillero) -> Pieza {
    Pieza::Casillero {
        nombre: c.nombre.clone(),
        tipo: c.tipo.clone(),
        mutable: c.mutable,
        estado: c.estado,
        tapado: c.tapado,
        valor: match &c.contenido {
            Contenido::Valor { texto } => Some(texto.clone()),
            _ => None,
        },
    }
}

/// Coloca las taquillas. Devuelve la `y` donde acaba la consigna.
fn colocar_consigna(escena: &Escena, zona: Caja, nodos: &mut Vec<Nodo>) -> i32 {
    let mut x = zona.x;
    let mut y = zona.y + TITULO_ZONA;
    let mut alto_fila = 0;
    let mut en_fila = 0;
    for t in &escena.taquillas {
        let (ancho, alto, celdas) = medir_taquilla(t, zona.ancho);
        let no_cabe = x + ancho > zona.x + zona.ancho;
        if en_fila > 0 && (en_fila == TAQUILLAS_POR_FILA || no_cabe) {
            x = zona.x;
            y += alto_fila + HUECO;
            alto_fila = 0;
            en_fila = 0;
        }
        nodos.push(nodo(
            &t.id,
            Caja { x, y, ancho, alto },
            Pieza::Taquilla {
                numero: t.numero,
                estado: t.estado,
                estante: matches!(t.forma, FormaTaquilla::Estante { .. }),
                ocupado: t.ocupado,
                capacidad: t.capacidad,
                celdas,
            },
        ));
        x += ancho + HUECO;
        alto_fila = alto_fila.max(alto);
        en_fila += 1;
    }
    (y + alto_fila).max(zona.y + TITULO_ZONA + ALTO_CASILLERO)
}

/// El tamaño de una taquilla y sus casillas. Si el texto no cabe en una fila, sigue debajo.
fn medir_taquilla(t: &Taquilla, ancho_zona: i32) -> (i32, i32, Vec<Celda>) {
    let vaciada = matches!(t.estado, EstadoTaquilla::Vaciada { .. });
    // (ancho de la casilla, texto)
    let piezas: Vec<(i32, String)> = match &t.forma {
        FormaTaquilla::Texto { texto } => texto
            .chars()
            .map(|c| (CELDA * c.len_utf8() as i32, c.to_string()))
            .collect(),
        FormaTaquilla::Estante { elementos } => {
            let huecos = t.capacidad.unwrap_or(elementos.len()).max(elementos.len());
            (0..huecos)
                .map(|i| (CELDA_ESTANTE, elementos.get(i).cloned().unwrap_or_default()))
                .collect()
        }
    };
    let maximo = ancho_zona - 2 * RELLENO_TAQUILLA;
    let mut celdas = Vec::with_capacity(piezas.len());
    let (mut x, mut fila, mut ancho_usado) = (0, 0, 0);
    for (ancho, texto) in piezas {
        if x > 0 && x + ancho > maximo {
            x = 0;
            fila += 1;
        }
        celdas.push(Celda {
            x: RELLENO_TAQUILLA + x,
            y: CABECERA_TAQUILLA + fila * ALTO_CELDA,
            ancho,
            texto: if vaciada { String::new() } else { texto },
        });
        x += ancho;
        ancho_usado = ancho_usado.max(x);
    }
    let filas = if celdas.is_empty() { 1 } else { fila + 1 };
    let ancho = (ancho_usado + 2 * RELLENO_TAQUILLA)
        .max(ANCHO_MINIMO_TAQUILLA)
        .min(ancho_zona);
    let alto = CABECERA_TAQUILLA + filas * ALTO_CELDA + PIE_TAQUILLA;
    (ancho, alto, celdas)
}

/// Coloca los iconos de llaves y pases y los conectores hasta lo que abren o miran.
fn colocar_llaves_y_pases(escena: &Escena, d: &mut Disposicion) {
    let caja_de = |d: &Disposicion, id: &str| {
        d.nodos.iter().find(|n| n.id == id).map(|n| Caja {
            x: n.x,
            y: n.y,
            ancho: n.ancho,
            alto: n.alto,
        })
    };
    let mut nuevos = Vec::new();
    let mut conectores = Vec::new();
    let mut temporales_por_dueno: Vec<(Id, i32)> = Vec::new();

    for c in escena.casilleros() {
        let Some(caja) = caja_de(d, &c.id) else {
            continue;
        };
        // El icono va a la derecha del casillero.
        let icono = Caja {
            x: caja.x + caja.ancho - ICONO - 8,
            y: caja.y + (ALTO_CASILLERO - ICONO) / 2,
            ancho: ICONO,
            alto: ICONO,
        };
        match &c.contenido {
            Contenido::Llave { llave, taquilla } => {
                let Some(t) = escena.taquilla(taquilla) else {
                    continue;
                };
                nuevos.push(nodo(llave, icono, Pieza::Llave { taquilla: t.numero }));
                if let Some(destino) = caja_de(d, taquilla)
                    && c.estado == EstadoCasillero::Vivo
                {
                    conectores.push(curva_hacia_taquilla(
                        format!("k-{llave}"),
                        ClaseConector::Llave,
                        icono,
                        destino,
                        d.lado_a_lado,
                    ));
                }
            }
            Contenido::Pase { pase } => {
                let Some(p) = escena.pase(pase) else {
                    continue;
                };
                nuevos.push(nodo(&p.id, icono, pieza_pase(p)));
                if p.vivo
                    && let Some(con) = conector_de_pase(d, p, icono)
                {
                    conectores.push(con);
                }
            }
            _ => {}
        }
    }

    // Los pases temporales flotan junto al casillero del dueño, a la izquierda de su icono.
    for p in escena.pases.iter().filter(|p| p.titular.is_none()) {
        let Some(dueno) = dueno_de(escena, p) else {
            continue;
        };
        let Some(caja) = caja_de(d, &dueno.id) else {
            continue;
        };
        let cuantos = match temporales_por_dueno
            .iter_mut()
            .find(|(id, _)| *id == dueno.id)
        {
            Some((_, n)) => {
                *n += 1;
                *n
            }
            None => {
                temporales_por_dueno.push((dueno.id.clone(), 1));
                1
            }
        };
        let icono = Caja {
            x: caja.x + caja.ancho - 8 - (ICONO + 6) * (cuantos + 1) + 6,
            y: caja.y + (ALTO_CASILLERO - ICONO) / 2,
            ancho: ICONO,
            alto: ICONO,
        };
        nuevos.push(nodo(&p.id, icono, pieza_pase(p)));
    }
    d.nodos.extend(nuevos);
    d.conectores = conectores;
}

fn pieza_pase(p: &Pase) -> Pieza {
    Pieza::Pase {
        tipo: p.tipo,
        vivo: p.vivo,
        temporal: p.titular.is_none(),
        motivo: p.motivo.clone(),
    }
}

/// El casillero dueño de lo que mira el pase.
fn dueno_de<'a>(escena: &'a Escena, p: &Pase) -> Option<&'a Casillero> {
    match &p.sobre {
        Destino::Casillero { casillero } => escena.casillero(casillero),
        Destino::Elemento { taquilla, .. } => escena.casilleros().find(
            |c| matches!(&c.contenido, Contenido::Llave { taquilla: t, .. } if t == taquilla),
        ),
    }
}

/// Curva del icono de un pase hasta lo que mira: el borde derecho de un casillero o una casilla.
fn conector_de_pase(d: &Disposicion, p: &Pase, icono: Caja) -> Option<Conector> {
    let clase = match p.tipo {
        TipoPase::Visita => ClaseConector::Visita,
        TipoPase::Obra => ClaseConector::Obra,
    };
    let id = format!("k-{}", p.id);
    match &p.sobre {
        Destino::Casillero { casillero } => {
            let n = d.nodos.iter().find(|n| n.id == *casillero)?;
            let desde = Punto {
                x: icono.x + icono.ancho,
                y: icono.y + icono.alto / 2,
            };
            let hasta = Punto {
                x: n.x + n.ancho,
                y: n.y + ALTO_CASILLERO / 2,
            };
            // Sale por la derecha del mostrador y vuelve, como un cordel.
            let x = desde.x.max(hasta.x) + 28;
            Some(Conector {
                id,
                clase,
                desde,
                control1: Punto { x, y: desde.y },
                control2: Punto { x, y: hasta.y },
                hasta,
            })
        }
        Destino::Elemento { taquilla, indice } => {
            let n = d.nodos.iter().find(|n| n.id == *taquilla)?;
            let Pieza::Taquilla { celdas, .. } = &n.pieza else {
                return None;
            };
            let celda = celdas.get(*indice)?;
            let destino = Caja {
                x: n.x + celda.x,
                y: n.y + celda.y,
                ancho: celda.ancho,
                alto: ALTO_CELDA,
            };
            let desde = Punto {
                x: icono.x + icono.ancho,
                y: icono.y + icono.alto / 2,
            };
            let hasta = Punto {
                x: destino.x + destino.ancho / 2,
                y: destino.y + destino.alto,
            };
            Some(Conector {
                id,
                clase,
                desde,
                control1: Punto {
                    x: desde.x + 40,
                    y: desde.y,
                },
                control2: Punto {
                    x: hasta.x,
                    y: hasta.y + 36,
                },
                hasta,
            })
        }
    }
}

/// Curva de la llave hasta su taquilla: hacia la derecha o hacia abajo, según las zonas.
fn curva_hacia_taquilla(
    id: String,
    clase: ClaseConector,
    icono: Caja,
    taquilla: Caja,
    lado_a_lado: bool,
) -> Conector {
    if lado_a_lado {
        let desde = Punto {
            x: icono.x + icono.ancho,
            y: icono.y + icono.alto / 2,
        };
        let hasta = Punto {
            x: taquilla.x,
            y: taquilla.y + CABECERA_TAQUILLA + ALTO_CELDA / 2,
        };
        let tramo = ((hasta.x - desde.x) / 2).max(24);
        Conector {
            id,
            clase,
            desde,
            control1: Punto {
                x: desde.x + tramo,
                y: desde.y,
            },
            control2: Punto {
                x: hasta.x - tramo,
                y: hasta.y,
            },
            hasta,
        }
    } else {
        let desde = Punto {
            x: icono.x + icono.ancho / 2,
            y: icono.y + icono.alto,
        };
        let hasta = Punto {
            x: taquilla.x + 24,
            y: taquilla.y,
        };
        Conector {
            id,
            clase,
            desde,
            control1: Punto {
                x: desde.x,
                y: desde.y + 40,
            },
            control2: Punto {
                x: hasta.x,
                y: hasta.y - 40,
            },
            hasta,
        }
    }
}

/// Halo en lo que cambió y marcas del error.
fn marcar(escena: &Escena, d: &mut Disposicion) {
    for n in &mut d.nodos {
        n.halo = escena.cambios.iter().any(|c| c.id == n.id);
        if let Some(error) = &escena.conflicto {
            if error.culpable.as_deref() == Some(n.id.as_str()) {
                n.marca = Marca::Culpable;
            } else if error.piezas_relacionadas.contains(&n.id) {
                n.marca = Marca::Relacionada;
            }
        }
    }
}
