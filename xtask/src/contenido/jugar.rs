//! Jugar un reto en la terminal (`cargo xtask reto jugar`), con la vista y la corrección del núcleo: lo
//! mismo que en el juego, sin abrirlo. Sirve para probar un reto mientras se escribe.
//!
//! **Rust que se ve aquí:** [`Mesa`] no sabe si habla con una terminal. Pide cualquier cosa que se
//! pueda leer y cualquiera en la que se pueda escribir, con `dyn`, y por eso las pruebas le dan un
//! texto (paradas 12 y 14).

use std::io::{self, BufRead, Write};

use nucleo::contenido::ModoRespuesta;
use nucleo::evaluar::{Explicacion, Parte};
use nucleo::{Respuesta, Reto, Veredicto, VistaCuerpo, VistaReto};

/// Con lo que se habla: la terminal o, en las pruebas, un texto.
pub struct Mesa<'a> {
    pub entrada: &'a mut dyn BufRead,
    pub salida: &'a mut dyn Write,
}

impl Mesa<'_> {
    fn decir(&mut self, texto: impl AsRef<str>) -> io::Result<()> {
        writeln!(self.salida, "{}", texto.as_ref())
    }

    fn preguntar(&mut self, texto: &str) -> io::Result<String> {
        write!(self.salida, "{texto} ")?;
        self.salida.flush()?;
        let mut linea = String::new();
        if self.entrada.read_line(&mut linea)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(linea.trim_end_matches(['\n', '\r']).to_string())
    }

    /// Pregunta hasta que `leer` entienda la respuesta.
    fn insistir<T>(&mut self, texto: &str, leer: impl Fn(&str) -> Option<T>) -> io::Result<T> {
        loop {
            let respuesta = self.preguntar(texto)?;
            match leer(respuesta.trim()) {
                Some(valor) => return Ok(valor),
                None => self.decir("Eso no lo entiendo.")?,
            }
        }
    }

    fn numero(&mut self, texto: &str, maximo: usize) -> io::Result<usize> {
        self.insistir(texto, |t| {
            t.parse().ok().filter(|n| (1..=maximo).contains(n))
        })
    }

    fn numeros(&mut self, texto: &str) -> io::Result<Vec<usize>> {
        self.insistir(texto, |t| {
            let sueltos = t.split([' ', ',']).filter(|n| !n.is_empty());
            let numeros: Option<Vec<usize>> = sueltos.map(|n| n.parse().ok()).collect();
            numeros.filter(|n| !n.is_empty() && !n.contains(&0))
        })
    }

    fn si_o_no(&mut self, texto: &str) -> io::Result<bool> {
        self.insistir(texto, |t| match t.to_lowercase().as_str() {
            "s" | "sí" | "si" => Some(true),
            "n" | "no" => Some(false),
            _ => None,
        })
    }

    /// Varias líneas, hasta una que sea solo un punto.
    fn parrafo(&mut self, texto: &str) -> io::Result<String> {
        self.decir(format!("{texto} Para terminar, una línea con un punto."))?;
        let mut lineas = String::new();
        loop {
            let linea = self.preguntar(">")?;
            if linea == "." {
                return Ok(lineas);
            }
            lineas.push_str(&linea);
            lineas.push('\n');
        }
    }

    /// De una lista de opciones, el puesto de la elegida.
    fn elegir<T: AsRef<str>>(&mut self, texto: &str, opciones: &[T]) -> io::Result<usize> {
        self.listar(opciones)?;
        Ok(self.numero(texto, opciones.len())? - 1)
    }

    fn listar<T: AsRef<str>>(&mut self, opciones: &[T]) -> io::Result<()> {
        for (opcion, n) in opciones.iter().zip(1..) {
            let mut lineas = opcion.as_ref().trim_end().lines();
            self.decir(format!("  {n}. {}", lineas.next().unwrap_or("(nada)")))?;
            for linea in lineas {
                self.decir(format!("     {linea}"))?;
            }
        }
        Ok(())
    }

    /// Lo que va en cada hueco: una ficha de la lista o, si no hay, lo que se escriba.
    fn rellenar(&mut self, cuantos: usize, fichas: &[String]) -> io::Result<Vec<String>> {
        self.listar(fichas)?;
        (1..=cuantos)
            .map(|n| {
                let texto = format!("Hueco {n}:");
                if fichas.is_empty() {
                    self.preguntar(&texto)
                } else {
                    let puesto = self.numero(&texto, fichas.len())?;
                    Ok(fichas[puesto - 1].clone())
                }
            })
            .collect()
    }
}

/// Enseña el reto: su pregunta y su programa.
pub fn presentar(reto: &Reto, vista: &VistaReto, mesa: &mut Mesa) -> io::Result<()> {
    mesa.decir(format!("{} «{}»", vista.id.0, vista.titulo))?;
    mesa.decir(format!("\n{}\n", vista.enunciado))?;
    let huecos: Vec<u32> = match &vista.cuerpo {
        VistaCuerpo::Hueco { huecos, .. } => huecos.iter().map(|h| h.antes_de).collect(),
        VistaCuerpo::CompletarMatch { brazos, .. } => brazos.iter().map(|h| h.antes_de).collect(),
        _ => Vec::new(),
    };
    let mut programa = String::new();
    for n in 0..=vista.fichas.len() {
        for (hueco, puesto) in huecos.iter().zip(1..) {
            if *hueco as usize == n {
                programa.push_str(&format!("[ {puesto} ]"));
            }
        }
        if let Some(ficha) = vista.fichas.get(n) {
            programa.push_str(&ficha.texto);
        }
    }
    for (linea, n) in programa.lines().zip(1..) {
        mesa.decir(format!("{n:>4}  {linea}"))?;
    }
    for archivo in &reto.archivos {
        mesa.decir(format!("\n{}", archivo.ruta))?;
        for (linea, n) in archivo.codigo.lines().zip(1..) {
            mesa.decir(format!("{n:>4}  {linea}"))?;
        }
    }
    mesa.decir("")
}

/// Pregunta lo que pida el tipo. `None` si ese tipo solo se juega en el taller.
pub fn responder(vista: &VistaReto, mesa: &mut Mesa) -> io::Result<Option<Respuesta>> {
    let puesto = |n: usize| n as u8;
    let respuesta = match &vista.cuerpo {
        VistaCuerpo::OpcionMultiple { varias, opciones } => {
            if *varias {
                mesa.listar(opciones)?;
                let elegidas = mesa.numeros("Todas las que valen (1 3):")?;
                let indices = elegidas.into_iter().map(|n| puesto(n - 1)).collect();
                Respuesta::Opciones { indices }
            } else {
                let indice = puesto(mesa.elegir("Tu combinación:", opciones)?);
                Respuesta::Opcion { indice }
            }
        }
        VistaCuerpo::PredecirSalida {
            modo,
            salidas,
            mensajes,
            ..
        } => match modo {
            ModoRespuesta::Elegir => {
                let salidas: Vec<String> = salidas.iter().map(decir_salida).collect();
                let indice = puesto(mesa.elegir("Tu combinación:", &salidas)?);
                Respuesta::Opcion { indice }
            }
            ModoRespuesta::Escribir => {
                let texto = mesa.parrafo("¿Qué aparece en la pantalla?")?;
                let panico = mesa.si_o_no("¿Y se detiene con un error? (s/n)")?;
                let mensaje = match panico {
                    true => Some(puesto(mesa.elegir("¿Con qué mensaje?", mensajes)?)),
                    false => None,
                };
                Respuesta::Texto {
                    texto,
                    panico,
                    mensaje,
                }
            }
        },
        VistaCuerpo::Compila {
            pide_linea,
            salidas,
            motivos,
        } => {
            if mesa.si_o_no("¿Compila? (s/n)")? {
                let salidas: Vec<String> = salidas.iter().map(decir_salida).collect();
                let salida = puesto(mesa.elegir("¿Qué imprime?", &salidas)?);
                Respuesta::Compila { salida }
            } else {
                let motivo = puesto(mesa.elegir("¿Por qué no?", motivos)?);
                let linea = match pide_linea {
                    true => Some(mesa.numero("¿En qué línea?", 999)? as u32),
                    false => None,
                };
                Respuesta::NoCompila { motivo, linea }
            }
        }
        VistaCuerpo::Hueco {
            modo,
            fichas,
            huecos,
        } => Respuesta::Huecos {
            valores: match modo {
                ModoRespuesta::Elegir => mesa.rellenar(huecos.len(), fichas)?,
                ModoRespuesta::Escribir => mesa.rellenar(huecos.len(), &[])?,
            },
        },
        VistaCuerpo::CompletarMatch { paleta, brazos, .. } => Respuesta::Brazos {
            patrones: mesa.rellenar(brazos.len(), paleta)?,
        },
        VistaCuerpo::Ordenar { fijas, lineas } => {
            let texto = |fichas: &[nucleo::Ficha]| -> String {
                fichas.iter().map(|f| f.texto.as_str()).collect()
            };
            for fija in fijas {
                mesa.decir(format!(
                    "  Ya colocada, con {} antes: {}",
                    fija.van_antes,
                    texto(&fija.fichas).trim()
                ))?;
            }
            let sueltas: Vec<String> = lineas.iter().map(|l| texto(l)).collect();
            mesa.listar(&sueltas)?;
            let orden = mesa.numeros("De arriba abajo (3 1 2):")?;
            Respuesta::Orden {
                lineas: orden.into_iter().map(|n| puesto(n - 1)).collect(),
            }
        }
        VistaCuerpo::ElegirTipo {
            opciones, filas, ..
        } => {
            mesa.listar(opciones)?;
            let mut por_fila = Vec::new();
            for fila in filas {
                let texto = format!("{}: `{}` = {}.", fila.dato, fila.variable, fila.valor);
                let elegida = mesa.numero(&texto, opciones.len())?;
                por_fila.push(opciones[elegida - 1].clone());
            }
            Respuesta::Tipos { por_fila }
        }
        VistaCuerpo::LeerFicha { errores, preguntas } => {
            for error in errores {
                mesa.decir(&error.texto)?;
            }
            let mut por_pregunta = Vec::new();
            for p in preguntas {
                let etiqueta = p.etiqueta.as_deref().unwrap_or_default();
                mesa.decir(format!("{:?} {etiqueta}", p.pregunta))?;
                por_pregunta.push(puesto(mesa.elegir("Tu combinación:", &p.opciones)?));
            }
            Respuesta::Preguntas { por_pregunta }
        }
        VistaCuerpo::Senalar { pregunta, .. } => {
            let lineas = mesa.numeros(&format!("{pregunta} (número de línea)"))?;
            Respuesta::Lineas {
                lineas: lineas.into_iter().map(|n| n as u32).collect(),
            }
        }
        VistaCuerpo::Arreglar {
            modo,
            zonas,
            arreglos,
            salida_esperada,
            ..
        } => {
            mesa.decir(format!(
                "Tiene que imprimir:\n{}",
                salida_esperada.trim_end()
            ))?;
            match modo {
                ModoRespuesta::Elegir => {
                    let arreglos: Vec<String> = arreglos.iter().map(|a| a.join("  ·  ")).collect();
                    let indice = puesto(mesa.elegir("Tu arreglo:", &arreglos)?);
                    Respuesta::Opcion { indice }
                }
                ModoRespuesta::Escribir => {
                    let mut valores = Vec::new();
                    for zona in zonas {
                        let texto = format!("En vez de `{}` (vacío: se queda):", zona.texto);
                        let escrito = mesa.preguntar(&texto)?;
                        let igual = escrito.is_empty();
                        valores.push(if igual { zona.texto.clone() } else { escrito });
                    }
                    Respuesta::Zonas { valores }
                }
            }
        }
        VistaCuerpo::EncontrarBug {
            salida_esperada,
            salida,
            arreglos,
            ..
        } => {
            mesa.decir(format!(
                "Tendría que imprimir:\n{}",
                salida_esperada.trim_end()
            ))?;
            mesa.decir(format!("Y hace esto:\n{}", decir_salida(salida).trim_end()))?;
            let linea = mesa.numero("¿En qué línea está el fallo?", 999)? as u32;
            let arreglo = if arreglos.is_empty() {
                mesa.preguntar("La línea entera, arreglada:")?
            } else {
                arreglos[mesa.elegir("¿Cómo queda?", arreglos)?].clone()
            };
            Respuesta::Bug { linea, arreglo }
        }
        VistaCuerpo::Traza {
            columnas,
            lineas,
            estados,
        } => {
            mesa.listar(estados)?;
            let mut valores = Vec::new();
            for linea in lineas {
                let mut fila = Vec::new();
                for columna in columnas {
                    let texto = format!("Después de la línea {linea}, `{columna}`:");
                    fila.push(if estados.is_empty() {
                        mesa.preguntar(&texto)?
                    } else {
                        estados[mesa.numero(&texto, estados.len())? - 1].clone()
                    });
                }
                valores.push(fila);
            }
            Respuesta::Casillas { valores }
        }
        VistaCuerpo::Escribir { plantilla, .. } => {
            if let Some(plantilla) = plantilla {
                mesa.decir(plantilla)?;
            }
            let texto = mesa.parrafo("Tu programa.")?;
            Respuesta::Programa { texto }
        }
        VistaCuerpo::Pendiente => return Ok(None),
    };
    Ok(Some(respuesta))
}

fn decir_salida(salida: &nucleo::contenido::Salida) -> String {
    let detenido = match salida.panico {
        true => "(y se detiene con un error)",
        false => "",
    };
    format!("{}{detenido}", salida.texto)
}

/// Lo que se cuenta después de responder.
pub fn explicar(explicacion: &Explicacion, vista: &VistaReto, mesa: &mut Mesa) -> io::Result<()> {
    let titulo = match explicacion.veredicto {
        Veredicto::Abierta => "Bien.",
        Veredicto::AbiertaConNota => "Bien, pero había algo mejor.",
        Veredicto::Casi => "Casi: el primer paso está bien.",
        Veredicto::Alarma => "No encaja.",
        Veredicto::Desconocida => {
            "No está entre las respuestas conocidas. En el escritorio, lo diría el taller."
        }
        Veredicto::NoLoSe => "Sin responder.",
    };
    mesa.decir(format!("\n{titulo}"))?;
    let partes = explicacion.partes.iter().zip(1..);
    for (parte, n) in partes {
        contar(parte, &format!("{n}"), mesa)?;
    }
    if let Some(parte) = &explicacion.conjunto {
        contar(parte, "En conjunto", mesa)?;
    }
    mesa.decir(format!("\n{}", explicacion.explicacion.trim()))?;
    if let Some(solucion) = explicacion.soluciones.first() {
        let respuesta = decir_respuesta(&vista.cuerpo, &solucion.respuesta);
        mesa.decir(format!("\nLa respuesta buena:\n{respuesta}"))?;
    }
    Ok(())
}

/// Una respuesta en palabras: los puestos se cambian por lo que hay en ellos.
fn decir_respuesta(cuerpo: &VistaCuerpo, respuesta: &Respuesta) -> String {
    let de = |opciones: &[String], indice: u8| {
        let opcion = opciones.get(usize::from(indice));
        opcion.cloned().unwrap_or_default()
    };
    match (cuerpo, respuesta) {
        (VistaCuerpo::OpcionMultiple { opciones, .. }, Respuesta::Opcion { indice }) => {
            de(opciones, *indice)
        }
        (VistaCuerpo::OpcionMultiple { opciones, .. }, Respuesta::Opciones { indices }) => {
            let todas: Vec<String> = indices.iter().map(|i| de(opciones, *i)).collect();
            todas.join("\n")
        }
        (VistaCuerpo::PredecirSalida { salidas, .. }, Respuesta::Opcion { indice })
        | (VistaCuerpo::Compila { salidas, .. }, Respuesta::Compila { salida: indice }) => {
            let salida = salidas.get(usize::from(*indice));
            salida.map(decir_salida).unwrap_or_default()
        }
        (VistaCuerpo::Compila { motivos, .. }, Respuesta::NoCompila { motivo, linea }) => {
            let linea = linea.map_or(String::new(), |l| format!(" (línea {l})"));
            format!("No compila: {}{linea}", de(motivos, *motivo))
        }
        (VistaCuerpo::Arreglar { arreglos, .. }, Respuesta::Opcion { indice }) => {
            let arreglo = arreglos.get(usize::from(*indice));
            arreglo.map(|a| a.join("  ·  ")).unwrap_or_default()
        }
        (VistaCuerpo::LeerFicha { preguntas, .. }, Respuesta::Preguntas { por_pregunta }) => {
            let pares = preguntas.iter().zip(por_pregunta);
            let todas: Vec<String> = pares.map(|(p, i)| de(&p.opciones, *i)).collect();
            todas.join("\n")
        }
        (
            cuerpo,
            Respuesta::Texto {
                texto,
                panico,
                mensaje,
            },
        ) => {
            let salida = decir_salida(&nucleo::contenido::Salida {
                texto: texto.clone(),
                panico: *panico,
            });
            match (cuerpo, mensaje) {
                (VistaCuerpo::PredecirSalida { mensajes, .. }, Some(cual)) => {
                    format!("{salida}\n{}", de(mensajes, *cual))
                }
                _ => salida,
            }
        }
        (_, Respuesta::Orden { lineas }) => {
            let orden: Vec<String> = lineas.iter().map(|l| (l + 1).to_string()).collect();
            orden.join(" ")
        }
        (_, Respuesta::Lineas { lineas }) => {
            let lineas: Vec<String> = lineas.iter().map(u32::to_string).collect();
            format!("línea {}", lineas.join(" o "))
        }
        (_, Respuesta::Bug { linea, arreglo }) => format!("línea {linea}: {}", arreglo.trim()),
        (_, Respuesta::Huecos { valores: textos })
        | (_, Respuesta::Zonas { valores: textos })
        | (_, Respuesta::Brazos { patrones: textos })
        | (_, Respuesta::Tipos { por_fila: textos }) => textos.join("  ·  "),
        (_, Respuesta::Casillas { valores }) => {
            let filas: Vec<String> = valores.iter().map(|fila| fila.join("  ·  ")).collect();
            filas.join("\n")
        }
        (_, Respuesta::Programa { texto }) => texto.clone(),
        (_, otra) => format!("{otra:?}"),
    }
}

fn contar(parte: &Parte, cual: &str, mesa: &mut Mesa) -> io::Result<()> {
    let comentario = parte.comentario.as_deref().unwrap_or_default();
    let delata = match &parte.malentendido {
        Some(id) => format!(" [{id}]"),
        None => String::new(),
    };
    mesa.decir(format!(
        "  {cual}: {:?}. {comentario}{delata}",
        parte.estado
    ))
}
