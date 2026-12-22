//! Un reto tal como lo ve quien juega: con todo lo que hace falta para responder y **sin** nada que
//! diga cuál es la respuesta.

use serde::{Deserialize, Serialize};

use crate::baraja::Baraja;
use crate::contenido::{CodigoMarcado, Cuerpo, ErrorRustc, ModoRespuesta, Reto, RetoId, Salida};
use crate::contenido::{Conocida, Linea, TipoPregunta};
use crate::evaluar::{ofrecer, ordenar, salida_real};
use crate::fichas::{ClaseFicha, Ficha, separar_en_fichas};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaReto {
    pub id: RetoId,
    pub titulo: String,
    pub enunciado: String,
    /// El programa. Vacío si no hay o si la gracia está en ordenarlo.
    pub fichas: Vec<Ficha>,
    pub cuerpo: VistaCuerpo,
}

/// Lo propio de cada tipo. Con cada uno se responde con su forma de `Respuesta`, y los índices son
/// los puestos en estas listas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum VistaCuerpo {
    /// Se responde con `Opcion`, o con `Opciones` si `varias`.
    OpcionMultiple { varias: bool, opciones: Vec<String> },
    /// Se responde con `Opcion` al elegir y con `Texto` al escribir.
    PredecirSalida {
        modo: ModoRespuesta,
        /// Solo al elegir.
        salidas: Vec<Salida>,
        mostrar_espacios: bool,
    },
    /// Se responde con `Compila` o con `NoCompila`.
    Compila {
        /// A quien dice «No compila» se le pide también la línea.
        pide_linea: bool,
        salidas: Vec<Salida>,
        motivos: Vec<String>,
    },
    /// Se responde con `Huecos`.
    Hueco {
        modo: ModoRespuesta,
        /// Solo al elegir.
        fichas: Vec<String>,
        huecos: Vec<VistaHueco>,
    },
    /// Se responde con `Orden`.
    Ordenar {
        fijas: Vec<VistaFija>,
        /// Las que se colocan, sin sangría: la pone la interfaz.
        lineas: Vec<Vec<Ficha>>,
    },
    /// Se responde con `Tipos`.
    ElegirTipo {
        /// Con el programa delante, en vez de una tabla.
        firma: bool,
        opciones: Vec<String>,
        filas: Vec<VistaFila>,
    },
    /// Se responde con `Preguntas`.
    LeerFicha {
        errores: Vec<ErrorRustc>,
        preguntas: Vec<VistaPregunta>,
    },
    /// Se responde con `Lineas`.
    Senalar { pregunta: String, varias: bool },
    /// Un tipo que el núcleo todavía no sabe corregir.
    Pendiente,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaHueco {
    /// Cuántas letras caben en su caja.
    pub ancho: u32,
    /// Va justo antes de esta ficha del programa. Si es el número de fichas, va al final.
    pub antes_de: u32,
}

/// Una línea que ya está en su sitio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaFija {
    /// Cuántas de las que se colocan van antes.
    pub van_antes: u8,
    pub fichas: Vec<Ficha>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaFila {
    /// «Edad del Jefe».
    pub dato: String,
    pub variable: String,
    /// `65`.
    pub valor: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaPregunta {
    pub pregunta: TipoPregunta,
    /// La etiqueta por la que se pregunta: `value moved here`.
    pub etiqueta: Option<String>,
    pub opciones: Vec<String>,
}

impl VistaReto {
    /// La vista de un reto con sus opciones en el orden de `baraja`.
    pub fn de(reto: &Reto, baraja: Baraja) -> VistaReto {
        let texto = |codigo: &Option<CodigoMarcado>| match codigo {
            Some(codigo) => separar_en_fichas(&codigo.texto),
            None => Vec::new(),
        };
        let (fichas, cuerpo) = match &reto.cuerpo {
            Cuerpo::Hueco {
                modo,
                fichas,
                huecos,
                ..
            } => {
                let (programa, puestos) = partir_por_los_huecos(reto.codigo.as_ref());
                let cuerpo = VistaCuerpo::Hueco {
                    modo: *modo,
                    fichas: baraja.barajar(fichas.clone()),
                    huecos: huecos
                        .iter()
                        .zip(puestos)
                        .map(|(hueco, antes_de)| VistaHueco {
                            ancho: hueco.ancho,
                            antes_de,
                        })
                        .collect(),
                };
                (programa, cuerpo)
            }
            // El programa entero sería la solución.
            Cuerpo::Ordenar {
                fijas,
                libres,
                trampas,
            } => (
                Vec::new(),
                vista_ordenar(&ordenar::Lineas::de(reto, fijas, libres), baraja, trampas),
            ),
            // El programa es el del reto del que sale la ficha.
            Cuerpo::LeerFicha { codigo, .. } => {
                (separar_en_fichas(codigo), vista_cuerpo(reto, baraja))
            }
            _ => (texto(&reto.codigo), vista_cuerpo(reto, baraja)),
        };
        VistaReto {
            id: reto.id.clone(),
            titulo: reto.titulo.clone(),
            enunciado: reto.enunciado.clone(),
            fichas,
            cuerpo,
        }
    }
}

/// Los tipos que no cambian cómo se enseña el programa.
fn vista_cuerpo(reto: &Reto, baraja: Baraja) -> VistaCuerpo {
    match &reto.cuerpo {
        Cuerpo::OpcionMultiple {
            varias,
            orden_fijo,
            opciones,
        } => VistaCuerpo::OpcionMultiple {
            varias: *varias,
            opciones: ofrecer::opciones(baraja, *orden_fijo, opciones).valores(),
        },
        Cuerpo::PredecirSalida {
            modo,
            salidas,
            mostrar_espacios,
        } => VistaCuerpo::PredecirSalida {
            modo: *modo,
            salidas: match (modo, salida_real(reto)) {
                (ModoRespuesta::Elegir, Ok(real)) => {
                    ofrecer::candidatas(baraja, &real, salidas).valores()
                }
                // Al escribir, las equivocadas conocidas no se enseñan: darían pistas.
                _ => Vec::new(),
            },
            mostrar_espacios: *mostrar_espacios,
        },
        Cuerpo::Compila {
            pide_linea,
            motivos,
            salidas,
        } => VistaCuerpo::Compila {
            pide_linea: *pide_linea,
            salidas: ofrecer::barajadas(baraja, salidas).valores(),
            motivos: ofrecer::barajadas(baraja, motivos).valores(),
        },
        Cuerpo::ElegirTipo {
            firma,
            opciones,
            filas,
        } => VistaCuerpo::ElegirTipo {
            firma: *firma,
            opciones: opciones.clone(),
            filas: filas
                .iter()
                .map(|f| VistaFila {
                    dato: f.dato.clone(),
                    variable: f.variable.clone(),
                    valor: f.valor.clone(),
                })
                .collect(),
        },
        Cuerpo::LeerFicha {
            errores, preguntas, ..
        } => VistaCuerpo::LeerFicha {
            errores: errores.clone(),
            preguntas: preguntas
                .iter()
                .map(|p| VistaPregunta {
                    pregunta: p.tipo,
                    etiqueta: p.etiqueta.clone(),
                    opciones: ofrecer::en_orden(&p.opciones).valores(),
                })
                .collect(),
        },
        Cuerpo::Senalar { pregunta, lineas } => VistaCuerpo::Senalar {
            pregunta: pregunta.clone(),
            varias: lineas.len() > 1,
        },
        _ => VistaCuerpo::Pendiente,
    }
}

fn vista_ordenar<'a>(
    lineas: &ordenar::Lineas<'a>,
    baraja: Baraja,
    trampas: &'a [Conocida<Linea>],
) -> VistaCuerpo {
    VistaCuerpo::Ordenar {
        fijas: lineas
            .fijas()
            .into_iter()
            .map(|(van_antes, texto)| VistaFija {
                van_antes,
                fichas: separar_en_fichas(texto),
            })
            .collect(),
        lineas: lineas
            .ofrecidas(baraja, trampas)
            .into_iter()
            .map(separar_en_fichas)
            .collect(),
    }
}

/// El programa en fichas, cortado donde van los huecos, y delante de qué ficha va cada uno.
///
/// Un hueco puede caer en medio de una ficha: en `"Hola, @@nombre@@"` parte el texto en dos.
fn partir_por_los_huecos(codigo: Option<&CodigoMarcado>) -> (Vec<Ficha>, Vec<u32>) {
    let Some(codigo) = codigo else {
        return (Vec::new(), Vec::new());
    };
    let mut fichas = Vec::new();
    let mut puestos = Vec::new();
    let mut huecos = codigo.marcas.iter().map(|m| m.desde).peekable();
    let mut inicio = 0;
    for ficha in separar_en_fichas(&codigo.texto) {
        let fin = inicio + ficha.texto.len();
        while let Some(hueco) = huecos.next_if(|h| *h < fin) {
            if hueco > inicio {
                fichas.push(trozo(&codigo.texto[inicio..hueco], ficha.clase));
                inicio = hueco;
            }
            puestos.push(fichas.len() as u32);
        }
        fichas.push(trozo(&codigo.texto[inicio..fin], ficha.clase));
        inicio = fin;
    }
    puestos.extend(huecos.map(|_| fichas.len() as u32));
    (fichas, puestos)
}

fn trozo(texto: &str, clase: ClaseFicha) -> Ficha {
    Ficha {
        texto: texto.to_string(),
        clase,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::Marca;

    /// El programa con `▯` en cada hueco y `|` entre fichas.
    fn dibujar(texto: &str) -> String {
        let mut codigo = CodigoMarcado {
            texto: texto.replace('▯', ""),
            marcas: Vec::new(),
        };
        let mut quitados = 0;
        for (desde, hueco) in texto.match_indices('▯') {
            codigo.marcas.push(Marca {
                id: "h".into(),
                desde: desde - quitados,
                hasta: desde - quitados,
            });
            quitados += hueco.len();
        }
        let (fichas, puestos) = partir_por_los_huecos(Some(&codigo));
        let mut dibujo = Vec::new();
        for n in 0..=fichas.len() {
            dibujo.extend(puestos.iter().filter(|p| **p == n as u32).map(|_| "▯"));
            dibujo.extend(fichas.get(n).map(|f| f.texto.as_str()));
        }
        dibujo.join("|")
    }

    #[test]
    fn los_huecos_cortan_el_programa_por_su_sitio() {
        assert_eq!(dibujar("x = ▯;"), "x| |=| |▯|;");
        assert_eq!(dibujar("▯x"), "▯|x");
        assert_eq!(dibujar("x▯"), "x|▯");
        assert_eq!(dibujar("x▯▯;"), "x|▯|▯|;");
        assert_eq!(dibujar("\"Hola, ▯!\""), "\"Hola, |▯|!\"");
        assert_eq!(dibujar("▯"), "▯");
        assert_eq!(dibujar("sin"), "sin");
    }
}
