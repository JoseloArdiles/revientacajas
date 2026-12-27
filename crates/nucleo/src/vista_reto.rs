//! Un reto tal como lo ve quien juega: con todo lo que hace falta para responder y **sin** nada que
//! diga cuál es la respuesta.
//!
//! Es otro tipo, y no el mismo [`Reto`] con campos vacíos, a propósito: así no hay manera de
//! olvidarse de borrar la respuesta. Quien lo recibe solo tiene lo que [`VistaReto::de`] ha
//! copiado.
//!
//! **Rust que se ve aquí:** [`VistaCuerpo`] es un `enum` con datos: cada tipo de reto lleva los
//! suyos, y la interfaz pinta uno u otro según cuál le llega (parada 8).

use serde::Serialize;

use crate::baraja::Baraja;
use crate::contenido::{
    ArchivoExtra, CodigoMarcado, Cuerpo, Dictamen, Ensayo, ErrorRustc, ModoRespuesta, Reto, RetoId,
    Salida,
};
use crate::contenido::{Conocida, Linea, TipoPregunta, Vocabulario};
use crate::evaluar::{hueco, mensaje_real, ofrecer, ordenar, salida_real, traza};
use crate::fichas::{ClaseFicha, Ficha, separar_en_fichas};

/// Un reto listo para pintarlo, con las opciones ya barajadas.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaReto {
    pub id: RetoId,
    pub titulo: String,
    pub enunciado: String,
    /// El de «Lectura fácil», si lo hay: la interfaz enseña uno de los dos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enunciado_facil: Option<String>,
    /// El programa. Vacío si no hay o si la gracia está en ordenarlo.
    pub fichas: Vec<Ficha>,
    /// Los demás archivos del programa, si tiene más de uno: `src/tienda.rs`, `Cargo.toml`...
    pub archivos: Vec<ArchivoExtra>,
    /// Si se prueba con `cargo test`.
    pub ensayo: Option<Ensayo>,
    pub cuerpo: VistaCuerpo,
}

/// Lo propio de cada tipo. Con cada uno se responde con su forma de `Respuesta`, y los índices son
/// los puestos en estas listas.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
        /// Solo al escribir: con cuál se detiene, para quien marque que entra en pánico.
        mensajes: Vec<String>,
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
        /// Al elegir, todas las que hay. Al escribir, las que se ofrecen a quien prefiera no teclear: con sus
        /// trampas, y sin que nadie tenga que usarlas.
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
    /// Se responde con `Opcion` al elegir y con `Zonas` al escribir.
    Arreglar {
        modo: ModoRespuesta,
        /// Los trozos del programa que cambian. Lo demás no se toca.
        zonas: Vec<VistaZona>,
        /// Solo al elegir: lo que cada arreglo pone en cada zona.
        arreglos: Vec<Vec<String>>,
        /// Lo que tiene que imprimir ya arreglado.
        salida_esperada: String,
        /// Lo que no vale usar: `clone`.
        prohibido: Vec<String>,
        /// La ficha del Escribano, que aquí es el enunciado.
        errores: Vec<ErrorRustc>,
        /// En el escritorio se puede cambiar el programa entero.
        edicion_libre: bool,
    },
    /// Se responde con `Bug`: primero se toca la línea y después se arregla.
    EncontrarBug {
        modo: ModoRespuesta,
        salida_esperada: String,
        /// Lo que hace de verdad.
        salida: Salida,
        /// Solo al elegir: la línea entera, ya arreglada.
        arreglos: Vec<String>,
    },
    /// Se responde con `Brazos`.
    CompletarMatch {
        modo: ModoRespuesta,
        /// Solo al elegir.
        paleta: Vec<String>,
        brazos: Vec<VistaHueco>,
    },
    /// Se responde con `Casillas`: una fila por línea y una casilla por columna.
    Traza {
        columnas: Vec<String>,
        lineas: Vec<u32>,
        /// Lo que se puede poner. Vacío: se escribe cuánto vale cada variable.
        estados: Vec<String>,
    },
    /// Escribir un programa «con red». Se responde con `Programa`.
    Escribir {
        plantilla: Option<String>,
        /// Los nombres que el programa tiene que usar.
        nombres: Vec<String>,
    },
    /// Un tipo que no se corrige aquí: lo hace el taller.
    Pendiente,
}

/// Un hueco o el patrón de un brazo: dónde va, no lo que lleva.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaHueco {
    /// Cuántas letras caben en su caja.
    pub ancho: u32,
    /// Va justo antes de esta ficha del programa. Si es el número de fichas, va al final.
    pub antes_de: u32,
}

/// Un trozo del programa que se puede cambiar: las fichas de `desde` a `hasta`, sin contar esta.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaZona {
    pub desde: u32,
    pub hasta: u32,
    /// Lo que hay ahora.
    pub texto: String,
}

/// Una línea que ya está en su sitio.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaFija {
    /// Cuántas de las que se colocan van antes.
    pub van_antes: u8,
    pub fichas: Vec<Ficha>,
}

/// Un dato de la ciudad al que hay que ponerle su tipo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaFila {
    /// «Edad del Jefe».
    pub dato: String,
    pub variable: String,
    /// `65`.
    pub valor: String,
}

/// Una de las preguntas sobre la ficha del Escribano.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
                combinaciones,
            } => {
                let (programa, zonas) = partir_por_las_marcas(reto.codigo.as_ref());
                let cuerpo = VistaCuerpo::Hueco {
                    modo: *modo,
                    fichas: baraja.barajar(match modo {
                        ModoRespuesta::Elegir => fichas.clone(),
                        ModoRespuesta::Escribir => hueco::fichas(huecos, combinaciones),
                    }),
                    huecos: vista_huecos(huecos.iter().map(|h| h.ancho), &zonas),
                };
                (programa, cuerpo)
            }
            Cuerpo::CompletarMatch { modo, paleta, .. } => {
                let (programa, zonas) = partir_por_las_marcas(reto.codigo.as_ref());
                // Todos los brazos, igual de anchos: si no, se sabría cuál va en cada uno.
                let ancho = paleta.iter().map(|p| p.chars().count()).max().unwrap_or(0) as u32;
                let cuerpo = VistaCuerpo::CompletarMatch {
                    modo: *modo,
                    paleta: match modo {
                        ModoRespuesta::Elegir => baraja.barajar(paleta.clone()),
                        ModoRespuesta::Escribir => Vec::new(),
                    },
                    brazos: vista_huecos(std::iter::repeat(ancho), &zonas),
                };
                (programa, cuerpo)
            }
            Cuerpo::Arreglar {
                modo,
                salida_esperada,
                edicion_libre_escritorio,
                prohibido,
                arreglos,
            } => {
                let (programa, zonas) = partir_por_las_marcas(reto.codigo.as_ref());
                let cuerpo = VistaCuerpo::Arreglar {
                    modo: *modo,
                    zonas,
                    arreglos: match modo {
                        ModoRespuesta::Elegir => ofrecer::barajadas(baraja, arreglos).valores(),
                        ModoRespuesta::Escribir => Vec::new(),
                    },
                    salida_esperada: salida_esperada.clone(),
                    prohibido: prohibido.clone(),
                    errores: match &reto.dictamen {
                        Some(Dictamen::NoCompila { errores }) => errores.clone(),
                        _ => Vec::new(),
                    },
                    edicion_libre: *edicion_libre_escritorio,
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
            enunciado_facil: reto.enunciado_facil.clone(),
            fichas,
            archivos: reto.archivos.clone(),
            ensayo: reto.ensayo.clone(),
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
            mensajes,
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
            mensajes: match modo {
                ModoRespuesta::Elegir => Vec::new(),
                ModoRespuesta::Escribir => {
                    ofrecer::mensajes(baraja, mensaje_real(reto), mensajes).valores()
                }
            },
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
        Cuerpo::EncontrarBug {
            salida_esperada,
            modo,
            arreglos,
            ..
        } => VistaCuerpo::EncontrarBug {
            modo: *modo,
            salida_esperada: salida_esperada.clone(),
            salida: salida_real(reto).unwrap_or_else(|_| Salida {
                texto: String::new(),
                panico: false,
            }),
            arreglos: match modo {
                ModoRespuesta::Elegir => {
                    let lineas = ofrecer::barajadas(baraja, arreglos).valores();
                    lineas.into_iter().map(|l| l.texto).collect()
                }
                ModoRespuesta::Escribir => Vec::new(),
            },
        },
        Cuerpo::Traza {
            columnas,
            vocabulario,
            filas,
        } => VistaCuerpo::Traza {
            columnas: columnas.clone(),
            lineas: filas.iter().map(|f| f.linea).collect(),
            estados: match vocabulario {
                Vocabulario::Propiedad => traza::ESTADOS.map(String::from).to_vec(),
                Vocabulario::Valores => Vec::new(),
            },
        },
        Cuerpo::Escribir {
            con_red: true,
            plantilla,
            nombres,
            ..
        } => VistaCuerpo::Escribir {
            plantilla: plantilla.clone(),
            nombres: nombres.clone(),
        },
        _ => VistaCuerpo::Pendiente,
    }
}

fn vista_huecos(anchos: impl IntoIterator<Item = u32>, zonas: &[VistaZona]) -> Vec<VistaHueco> {
    let huecos = anchos.into_iter().zip(zonas);
    huecos
        .map(|(ancho, zona)| VistaHueco {
            ancho,
            antes_de: zona.desde,
        })
        .collect()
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

/// El programa en fichas, cortado donde empiezan y donde acaban sus marcas, y qué fichas son de cada
/// una. Un hueco no tiene ninguna: empieza y acaba delante de la misma.
///
/// Una marca puede caer en medio de una ficha: en `"Hola, @@nombre@@"` parte el texto en dos.
fn partir_por_las_marcas(codigo: Option<&CodigoMarcado>) -> (Vec<Ficha>, Vec<VistaZona>) {
    let Some(codigo) = codigo else {
        return (Vec::new(), Vec::new());
    };
    let mut fichas = Vec::new();
    // Dónde hay que cortar, en orden, y delante de qué ficha ha caído cada corte.
    let cortes = codigo.marcas.iter().flat_map(|m| [m.desde, m.hasta]);
    let mut cortes = cortes.peekable();
    let mut puestos: Vec<u32> = Vec::new();
    let mut inicio = 0;
    for ficha in separar_en_fichas(&codigo.texto) {
        let fin = inicio + ficha.texto.len();
        while let Some(corte) = cortes.next_if(|c| *c < fin) {
            if corte > inicio {
                fichas.push(trozo(&codigo.texto[inicio..corte], ficha.clase));
                inicio = corte;
            }
            puestos.push(fichas.len() as u32);
        }
        fichas.push(trozo(&codigo.texto[inicio..fin], ficha.clase));
        inicio = fin;
    }
    puestos.extend(cortes.map(|_| fichas.len() as u32));
    let (parejas, _) = puestos.as_chunks();
    let zonas = parejas
        .iter()
        .zip(codigo.iniciales())
        .map(|(&[desde, hasta], texto)| VistaZona {
            desde,
            hasta,
            texto: texto.to_string(),
        })
        .collect();
    (fichas, zonas)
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
        let (fichas, zonas) = partir_por_las_marcas(Some(&codigo));
        let mut dibujo = Vec::new();
        for n in 0..=fichas.len() {
            dibujo.extend(zonas.iter().filter(|z| z.desde == n as u32).map(|_| "▯"));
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

    #[test]
    fn las_zonas_dicen_que_fichas_son_suyas() {
        let marca = |desde, hasta| Marca {
            id: "z".into(),
            desde,
            hasta,
        };
        // `&mut` son tres fichas, una zona puede ser media ficha y otra puede estar vacía.
        let codigo = CodigoMarcado {
            texto: "ver(&mut a, \"hola\")".into(),
            marcas: vec![marca(4, 8), marca(13, 15), marca(18, 18)],
        };
        let (fichas, zonas) = partir_por_las_marcas(Some(&codigo));
        let textos: Vec<&str> = zonas.iter().map(|z| z.texto.as_str()).collect();
        assert_eq!(textos, ["&mut", "ho", ""]);
        for zona in &zonas {
            let suyas = &fichas[zona.desde as usize..zona.hasta as usize];
            let junto: String = suyas.iter().map(|f| f.texto.as_str()).collect();
            assert_eq!(junto, zona.texto);
        }
        let entero: String = fichas.iter().map(|f| f.texto.as_str()).collect();
        assert_eq!(entero, codigo.texto);
        assert_eq!(fichas[zonas[2].desde as usize].texto, ")");
    }
}
