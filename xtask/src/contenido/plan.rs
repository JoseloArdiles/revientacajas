//! El plan del Jefe (plan 6.6.7): la mini-lección de cada distrito, en Markdown con directivas.
//!
//! ````markdown
//! +++
//! titulo = "Una llave, un dueño"
//! personaje = "jefe"
//! libro = ["4.1"]
//! minutos = 6
//! sin_chuleta = ["R05.54", "R05.55"]
//! +++
//!
//! :::pantalla Esta noche, en el Puerto
//!
//! :::dialogo jefe
//! En el puerto, cada taquilla tiene una sola llave.
//! :::
//!
//! ```rust fragmento
//! let maleta = botin;
//! ```
//! ````
//!
//! No hace falta un lector de Markdown: los bloques son pocos y siempre empiezan una línea, y lo que va
//! dentro de un texto (`**negrita**`, `[[término]]`) lo pinta la interfaz igual que en los retos.
//!
//! Todo el código se comprueba con `rustc`: la etiqueta de cada bloque dice qué tiene que pasar.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use nucleo::contenido::{BloquePlan, ErrorRustc, PantallaPlan, Personaje, PlanDelJefe};
use nucleo::{Parada, RetoId};
use regex::Regex;
use serde::Deserialize;

use super::Problemas;
use super::distrito::Sala;
use super::ejecucion::{Encargo, Entorno, Programa, compilar_y_ejecutar};
use super::fuente::*;
use super::leer::{Contenido, Distrito, traducir_error};
use super::referencias::comprobar_publicado;
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;
use super::verificar::{comparar_declarado, en_paralelo, linea_sin_formato};

const PANTALLAS: std::ops::RangeInclusive<usize> = 4..=8;
/// 90 segundos de lectura.
const PALABRAS_POR_PANTALLA: usize = 120;
const PALABRAS_POR_MINUTO: usize = 180;
const PALABRAS_DE_LA_REGLA: usize = 12;
const PALABRAS_DEL_CUADERNO: usize = 40;
/// Cuántas pantallas seguidas puede haber sin preguntar nada.
const PANTALLAS_SIN_PREGUNTA: usize = 3;

/// Lo que va entre las dos líneas `+++`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CabeceraPlan {
    pub titulo: String,
    #[allow(dead_code, reason = "se escribe para que se sepa quién habla")]
    personaje: QuienDaElPlan,
    pub libro: Vec<String>,
    pub minutos: u8,
    /// Las dos preguntas del final.
    pub sin_chuleta: Vec<String>,
}

/// El plan lo da siempre el Jefe.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum QuienDaElPlan {
    Jefe,
}

/// Un plan leído.
#[derive(Debug, Clone)]
pub struct PlanLeido {
    pub ruta: String,
    /// El archivo tal cual (para buscar comentarios `# lint: permitir`).
    pub texto: String,
    pub cabecera: CabeceraPlan,
    pub pantallas: Vec<PantallaLeida>,
}

#[derive(Debug, Clone)]
pub struct PantallaLeida {
    pub linea: usize,
    pub titulo: String,
    pub bloques: Vec<BloqueLeido>,
}

#[derive(Debug, Clone)]
pub struct BloqueLeido {
    /// La línea del archivo en la que empieza.
    pub linea: usize,
    pub bloque: BloquePlan,
    /// Lo que hay que comprobar, si es código.
    prueba: Option<Prueba>,
}

/// Un bloque de código y lo que tiene que pasar con él.
#[derive(Debug, Clone)]
struct Prueba {
    programa: String,
    declarado: Declarado,
    /// Un trozo: se ha metido en un `fn main` y basta con que compile.
    fragmento: bool,
}

impl PlanLeido {
    fn bloques(&self) -> impl Iterator<Item = &BloqueLeido> {
        self.pantallas.iter().flat_map(|p| &p.bloques)
    }

    /// Los retos que pregunta, con la línea en la que lo hace. Los del final están en la cabecera.
    fn preguntas(&self) -> impl Iterator<Item = (String, &str)> {
        let sueltas = self.bloques().filter_map(|b| match &b.bloque {
            BloquePlan::Pregunta { reto } => Some((en_la_linea(b.linea), reto.0.as_str())),
            _ => None,
        });
        let del_final = self.cabecera.sin_chuleta.iter();
        sueltas.chain(del_final.map(|id| ("sin_chuleta".to_string(), id.as_str())))
    }

    /// Las láminas que enseña.
    pub fn guiones(&self) -> impl Iterator<Item = &str> {
        self.bloques().filter_map(|b| match &b.bloque {
            BloquePlan::Lamina { guion, .. } => Some(guion.as_str()),
            _ => None,
        })
    }

    /// Los códigos de los errores que salen.
    pub fn codigos(&self) -> BTreeSet<String> {
        let errores = self.bloques().filter_map(|b| match &b.bloque {
            BloquePlan::Codigo { errores, .. } => Some(errores),
            _ => None,
        });
        errores.flatten().map(|e| e.codigo.clone()).collect()
    }
}

fn en_la_linea(linea: usize) -> String {
    format!("línea {linea}")
}

// ---------------------------------------------------------------------------------------------
// Leer
// ---------------------------------------------------------------------------------------------

/// Lee un plan. Lo que está mal escrito se apunta con su línea; sin cabecera no hay plan.
pub fn leer(texto: &str, ruta: &str, problemas: &mut Problemas) -> Option<PlanLeido> {
    let lineas: Vec<&str> = texto.lines().collect();
    let fin = lineas.iter().skip(1).position(|l| l.trim_end() == "+++");
    let (Some(&"+++"), Some(fin)) = (lineas.first(), fin) else {
        problemas.error(
            ruta,
            en_la_linea(1),
            "un plan empieza con su cabecera entre dos líneas «+++»: titulo, personaje, libro, minutos y sin_chuleta",
        );
        return None;
    };
    let escrita = lineas[1..=fin].join("\n");
    let cabecera = match toml::from_str::<CabeceraPlan>(&escrita) {
        Ok(cabecera) => cabecera,
        Err(error) => {
            let (linea, mensaje) = traducir_error(error.message(), error.span(), &escrita);
            // La primera línea del archivo es «+++».
            let donde = linea.map_or(1, |(numero, _)| numero + 1);
            problemas.error(ruta, en_la_linea(donde), mensaje);
            return None;
        }
    };
    let mut lector = Lector {
        lineas: &lineas,
        siguiente: fin + 2,
        ruta,
        pantallas: Vec::new(),
        problemas,
    };
    lector.leer();
    let pantallas = lector.pantallas;
    Some(PlanLeido {
        ruta: ruta.into(),
        texto: texto.into(),
        cabecera,
        pantallas,
    })
}

struct Lector<'a> {
    lineas: &'a [&'a str],
    /// La línea que toca, desde 0.
    siguiente: usize,
    ruta: &'a str,
    pantallas: Vec<PantallaLeida>,
    problemas: &'a mut Problemas,
}

impl<'a> Lector<'a> {
    fn leer(&mut self) {
        let mut parrafo: Vec<&str> = Vec::new();
        let mut desde = 0;
        while let Some(&linea) = self.lineas.get(self.siguiente) {
            self.siguiente += 1;
            let numero = self.siguiente;
            let es_bloque = linea.starts_with(":::") || linea.starts_with("```");
            if es_bloque {
                self.poner_texto(&mut parrafo, desde);
            }
            if let Some(directiva) = linea.strip_prefix(":::") {
                self.directiva(directiva.trim(), numero);
            } else if let Some(etiqueta) = linea.strip_prefix("```") {
                self.codigo(etiqueta.trim(), numero);
            } else {
                if parrafo.is_empty() {
                    desde = numero;
                }
                parrafo.push(linea);
            }
        }
        self.poner_texto(&mut parrafo, desde);
    }

    fn error(&mut self, linea: usize, mensaje: impl Into<String>) {
        self.problemas
            .error(self.ruta, en_la_linea(linea), mensaje.into());
    }

    fn poner(&mut self, linea: usize, bloque: BloquePlan, prueba: Option<Prueba>) {
        let Some(pantalla) = self.pantallas.last_mut() else {
            let mensaje = "va antes de la primera pantalla: empieza con `:::pantalla Título`";
            return self.error(linea, mensaje);
        };
        pantalla.bloques.push(BloqueLeido {
            linea,
            bloque,
            prueba,
        });
    }

    /// Lo que se ha ido leyendo sin directiva: párrafos y listas.
    fn poner_texto(&mut self, parrafo: &mut Vec<&str>, desde: usize) {
        let texto = parrafo.join("\n").trim().to_string();
        let vacias = parrafo.iter().take_while(|l| l.trim().is_empty()).count();
        parrafo.clear();
        if !texto.is_empty() {
            self.poner(desde + vacias, BloquePlan::Texto { texto }, None);
        }
    }

    /// Las líneas hasta la que es exactamente `cierre`.
    fn hasta(&mut self, cierre: &str, desde: usize) -> Option<String> {
        let resto = self.lineas.get(self.siguiente..).unwrap_or_default();
        let Some(cuantas) = resto.iter().position(|l| l.trim_end() == cierre) else {
            self.siguiente = self.lineas.len();
            self.error(desde, format!("empieza un bloque y falta su «{cierre}»"));
            return None;
        };
        self.siguiente += cuantas + 1;
        Some(resto[..cuantas].join("\n"))
    }

    fn directiva(&mut self, directiva: &str, linea: usize) {
        let (nombre, resto) = directiva.split_once(' ').unwrap_or((directiva, ""));
        let resto = resto.trim();
        // Las que llevan texto dentro, hasta `:::`.
        let con_texto: Option<fn(String) -> BloquePlan> = match nombre {
            "regla" => Some(|texto| BloquePlan::Regla { texto }),
            "escribano" => Some(|texto| BloquePlan::Escribano { texto }),
            "simplificado" => Some(|texto| BloquePlan::Simplificado { texto }),
            "cuaderno" => Some(|texto| BloquePlan::Cuaderno { texto }),
            _ => None,
        };
        if con_texto.is_some() || nombre == "dialogo" {
            let Some(texto) = self.hasta(":::", linea) else {
                return;
            };
            let texto = texto.trim().to_string();
            if texto.contains("```") || texto.contains(":::") {
                self.error(linea, "dentro solo va texto: saca de aquí el otro bloque");
            }
            let bloque = match con_texto {
                Some(bloque) => bloque(texto),
                None => match personaje(resto) {
                    Some(quien) => BloquePlan::Dialogo { quien, texto },
                    None => {
                        return self.error(
                            linea,
                            format!(
                                "«{resto}» no es un personaje: jefe, reme, tuerto, palanca, montero o escribano"
                            ),
                        );
                    }
                },
            };
            return self.poner(linea, bloque, None);
        }
        if resto.is_empty() && !nombre.is_empty() {
            return self.error(linea, format!("a `:::{nombre}` le falta algo detrás"));
        }
        let bloque = match nombre {
            "pantalla" => {
                self.pantallas.push(PantallaLeida {
                    linea,
                    titulo: resto.into(),
                    bloques: Vec::new(),
                });
                return;
            }
            "visual" => {
                let (guion, paso) = resto.split_once(' ').unwrap_or((resto, ""));
                let paso = match paso.trim() {
                    "" => None,
                    paso => match paso.strip_prefix("paso=").and_then(|n| n.parse().ok()) {
                        Some(paso) => Some(paso),
                        None => {
                            let mensaje = format!("«{paso}» no se entiende: es `paso=3`");
                            return self.error(linea, mensaje);
                        }
                    },
                };
                let guion = guion.into();
                BloquePlan::Lamina { guion, paso }
            }
            "pregunta" => BloquePlan::Pregunta {
                reto: RetoId(resto.into()),
            },
            "libro" => BloquePlan::Libro {
                seccion: resto.into(),
            },
            "ferro" => BloquePlan::Ferro {
                objetivo: resto.into(),
            },
            "" => return self.error(linea, "sobra este «:::»: no hay ningún bloque abierto"),
            otra => {
                return self.error(
                    linea,
                    format!(
                        "no hay ninguna directiva «{otra}»: son pantalla, dialogo, visual, pregunta, regla, escribano, simplificado, cuaderno, libro y ferro"
                    ),
                );
            }
        };
        self.poner(linea, bloque, None);
    }

    fn codigo(&mut self, etiqueta: &str, linea: usize) {
        let Some(codigo) = self.hasta("```", linea) else {
            return;
        };
        let codigo = codigo + "\n";
        let mut partes = etiqueta.split_whitespace();
        let (lenguaje, que) = (partes.next(), partes.next());
        if lenguaje != Some("rust") {
            let mensaje = match lenguaje {
                Some("text") => "un bloque `text` va justo detrás de un `rust salida`",
                _ => {
                    "falta la etiqueta: ```rust compila, salida, no-compila E0382@5, panico o fragmento"
                }
            };
            return self.error(linea, mensaje);
        }
        let mut declarado = Declarado {
            resultado: Some(Resultado::Compila),
            ..Declarado::default()
        };
        let mut errores = Vec::new();
        let mut salida = None;
        let mut fragmento = false;
        match que {
            Some("compila") => declarado.avisos = Some(Vec::new()),
            Some("salida") => {
                declarado.avisos = Some(Vec::new());
                while self
                    .lineas
                    .get(self.siguiente)
                    .is_some_and(|l| l.trim().is_empty())
                {
                    self.siguiente += 1;
                }
                if self.lineas.get(self.siguiente).map(|l| l.trim_end()) != Some("```text") {
                    let mensaje =
                        "detrás de un `rust salida` va un bloque `text` con lo que imprime";
                    return self.error(linea, mensaje);
                }
                self.siguiente += 1;
                let Some(texto) = self.hasta("```", self.siguiente) else {
                    return;
                };
                salida = Some(texto + "\n");
                declarado.salida.clone_from(&salida);
            }
            Some("no-compila") => {
                declarado.resultado = Some(Resultado::NoCompila);
                for escrito in partes.by_ref() {
                    let leido = escrito.split_once('@');
                    let leido = leido.and_then(|(c, l)| Some((c.to_string(), l.parse().ok()?)));
                    let Some((codigo, linea_del_error)) = leido else {
                        let mensaje = format!("«{escrito}» no se entiende: es E0382@5");
                        return self.error(linea, mensaje);
                    };
                    errores.push(ErrorRustc {
                        codigo: codigo.clone(),
                        linea: linea_del_error,
                        texto: String::new(),
                        partes: Vec::new(),
                    });
                    declarado.errores.push(ErrorEsperado {
                        codigo,
                        linea: linea_del_error,
                    });
                }
                if errores.is_empty() {
                    return self.error(linea, "falta el error y su línea: `no-compila E0382@5`");
                }
            }
            Some("panico") => declarado.resultado = Some(Resultado::Panico),
            Some("fragmento") => fragmento = true,
            _ => {
                let mensaje = "falta decir qué pasa con el código: compila, salida, no-compila E0382@5, panico o fragmento";
                return self.error(linea, mensaje);
            }
        }
        if let Some(sobra) = partes.next() {
            return self.error(linea, format!("sobra «{sobra}» en la etiqueta del código"));
        }
        let programa = if fragmento {
            format!("#![allow(unused)]\nfn main() {{\n{codigo}}}\n")
        } else {
            codigo.clone()
        };
        let bloque = BloquePlan::Codigo {
            codigo,
            salida,
            errores,
            panico: que == Some("panico"),
        };
        let prueba = Prueba {
            programa,
            declarado,
            fragmento,
        };
        self.poner(linea, bloque, Some(prueba));
    }
}

fn personaje(nombre: &str) -> Option<Personaje> {
    Some(match nombre {
        "jefe" => Personaje::Jefe,
        "reme" => Personaje::Reme,
        "tuerto" => Personaje::Tuerto,
        "palanca" => Personaje::Palanca,
        "montero" => Personaje::Montero,
        "escribano" => Personaje::Escribano,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------------
// Comprobar
// ---------------------------------------------------------------------------------------------

/// Lo que se lee en un plan, con su línea.
pub fn textos_visibles(plan: &PlanLeido) -> Vec<(String, &str)> {
    let mut lista = vec![("titulo".to_string(), plan.cabecera.titulo.as_str())];
    for pantalla in &plan.pantallas {
        lista.push((en_la_linea(pantalla.linea), &pantalla.titulo));
        for b in &pantalla.bloques {
            if let Some(texto) = texto_de(&b.bloque) {
                lista.push((en_la_linea(b.linea), texto));
            }
        }
    }
    lista
}

fn texto_de(bloque: &BloquePlan) -> Option<&str> {
    match bloque {
        BloquePlan::Texto { texto }
        | BloquePlan::Dialogo { texto, .. }
        | BloquePlan::Regla { texto }
        | BloquePlan::Escribano { texto }
        | BloquePlan::Simplificado { texto }
        | BloquePlan::Cuaderno { texto } => Some(texto),
        _ => None,
    }
}

fn palabras(texto: &str) -> usize {
    texto
        .split_whitespace()
        .filter(|p| p.contains(char::is_alphanumeric))
        .count()
}

pub fn validar(contenido: &Contenido, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    for distrito in &contenido.distritos {
        if let Some(plan) = &distrito.plan {
            validar_forma(plan, terminos, problemas);
            validar_citas(contenido, distrito, plan, problemas);
        }
    }
}

/// Lo que se puede saber mirando solo el plan.
fn validar_forma(plan: &PlanLeido, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    static DE_USTED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\busted(es)?\b").expect("vale"));
    let ruta = plan.ruta.as_str();
    let cabecera = &plan.cabecera;
    textos::corto(&cabecera.titulo, 48, ruta, "titulo", problemas);
    if !(3..=10).contains(&cabecera.minutos) {
        problemas.error(ruta, "minutos", "un plan se lee en 3 a 10 minutos");
    }
    if cabecera.libro.is_empty() {
        problemas.error(ruta, "libro", "falta al menos una sección del Libro");
    }
    if cabecera.sin_chuleta.len() != 2 {
        problemas.error(ruta, "sin_chuleta", "son 2 preguntas, ni más ni menos");
    }
    if !PANTALLAS.contains(&plan.pantallas.len()) {
        let mensaje = format!("tiene {} pantallas y van de 4 a 8", plan.pantallas.len());
        problemas.error(ruta, "", mensaje);
    }

    let mut total = 0;
    let mut sin_preguntar = 0;
    for pantalla in &plan.pantallas {
        let donde = en_la_linea(pantalla.linea);
        textos::corto(&pantalla.titulo, 48, ruta, &donde, problemas);
        if pantalla.bloques.is_empty() {
            problemas.error(ruta, &donde, "esta pantalla está vacía");
        }
        let suyas: usize = pantalla
            .bloques
            .iter()
            .filter_map(|b| texto_de(&b.bloque))
            .map(palabras)
            .sum();
        total += suyas;
        if suyas > PALABRAS_POR_PANTALLA {
            let mensaje = format!(
                "«{}» tiene {suyas} palabras (máximo {PALABRAS_POR_PANTALLA}): pártela en dos",
                pantalla.titulo
            );
            problemas.error(ruta, &donde, mensaje);
        }
        let pregunta = |b: &BloqueLeido| matches!(b.bloque, BloquePlan::Pregunta { .. });
        sin_preguntar = match pantalla.bloques.iter().any(pregunta) {
            true => 0,
            false => sin_preguntar + 1,
        };
        if sin_preguntar == PANTALLAS_SIN_PREGUNTA + 1 {
            let mensaje = "van más de 3 pantallas seguidas sin ninguna pregunta: pon un `:::pregunta` cada 2 o 3";
            problemas.aviso(ruta, &donde, mensaje);
        }
    }
    if total > PALABRAS_POR_MINUTO * usize::from(cabecera.minutos) {
        let mensaje = format!(
            "dice {} minutos, pero con {total} palabras son al menos {}",
            cabecera.minutos,
            total.div_ceil(PALABRAS_POR_MINUTO)
        );
        problemas.aviso(ruta, "minutos", mensaje);
    }

    let cuantas = |es: fn(&BloquePlan) -> bool| plan.bloques().filter(|b| es(&b.bloque)).count();
    for (nombre, hay) in [
        ("regla", cuantas(|b| matches!(b, BloquePlan::Regla { .. }))),
        (
            "escribano",
            cuantas(|b| matches!(b, BloquePlan::Escribano { .. })),
        ),
    ] {
        if hay != 1 {
            let mensaje = format!("cada plan lleva un `:::{nombre}`, y este tiene {hay}");
            problemas.error(ruta, "", mensaje);
        }
    }

    for b in plan.bloques() {
        let donde = en_la_linea(b.linea);
        let Some(texto) = texto_de(&b.bloque) else {
            if let BloquePlan::Ferro { objetivo } = &b.bloque
                && !coincide(PATRON_SLUG, objetivo)
            {
                let mensaje = format!("«{objetivo}»: minúsculas, cifras y guiones, sin tildes");
                problemas.error(ruta, &donde, mensaje);
            }
            continue;
        };
        textos::largo(texto, 2_000, ruta, &donde, problemas);
        let maximo = match &b.bloque {
            BloquePlan::Regla { .. } => PALABRAS_DE_LA_REGLA,
            BloquePlan::Cuaderno { .. } => PALABRAS_DEL_CUADERNO,
            _ => usize::MAX,
        };
        let suyas = palabras(texto);
        if suyas > maximo {
            let mensaje = format!("tiene {suyas} palabras (máximo {maximo}): acórtalo");
            problemas.error(ruta, &donde, mensaje);
        }
        let habla_el_escribano = matches!(
            b.bloque,
            BloquePlan::Dialogo {
                quien: Personaje::Escribano,
                ..
            }
        );
        if !habla_el_escribano && DE_USTED.is_match(texto) {
            let mensaje = "solo el Escribano habla de usted: los demás, y el texto, de tú";
            problemas.aviso(ruta, &donde, mensaje);
        }
    }
    for (campo, texto) in textos_visibles(plan) {
        textos::revisar_terminos(texto, &plan.texto, terminos, ruta, &campo, problemas);
    }
}

/// Los retos, las láminas y las secciones que cita.
fn validar_citas(
    contenido: &Contenido,
    distrito: &Distrito,
    plan: &PlanLeido,
    problemas: &mut Problemas,
) {
    let ruta = plan.ruta.as_str();
    let del_final = plan.cabecera.libro.iter().map(|s| ("libro".to_string(), s));
    let sueltas = plan.bloques().filter_map(|b| match &b.bloque {
        BloquePlan::Libro { seccion } => Some((en_la_linea(b.linea), seccion)),
        _ => None,
    });
    for (donde, seccion) in del_final.chain(sueltas) {
        if contenido.catalogos.seccion(seccion).is_none() {
            let mensaje = format!("la sección {seccion} del Libro no está en libro.toml");
            problemas.error(ruta, donde, mensaje);
        }
    }

    for b in plan.bloques() {
        let BloquePlan::Lamina { guion: id, paso } = &b.bloque else {
            continue;
        };
        let donde = en_la_linea(b.linea);
        match contenido.guion(id) {
            None => problemas.error(ruta, donde, format!("el guion {id} no existe")),
            Some(guion) => {
                let pasos = guion.pasos.len();
                if paso.is_some_and(|p| p == 0 || usize::from(p) > pasos) {
                    let mensaje = format!("{id} tiene {pasos} pasos, contando desde 1");
                    problemas.error(ruta, donde, mensaje);
                }
            }
        }
    }

    let mut vistas = BTreeSet::new();
    for (donde, id) in plan.preguntas() {
        if !vistas.insert(id) {
            problemas.error(ruta, &donde, format!("{id} ya se pregunta antes"));
        }
        let Some(reto) = distrito.retos.iter().find(|r| r.fuente.id == id) else {
            let mensaje = format!("el reto {id} no está en {}", distrito.carpeta);
            problemas.error(ruta, &donde, mensaje);
            continue;
        };
        let f = &reto.fuente;
        let mut error = |mensaje: String| problemas.error(ruta, &donde, mensaje);
        if f.nivel != Nivel::N1 {
            error(format!(
                "{id} es {:?}: en el plan solo se preguntan retos N1",
                f.nivel
            ));
        }
        if matches!(f.tipo, TipoReto::Montaje | TipoReto::Escribir) {
            error(format!(
                "{id} es de tipo «{}» y no se responde de una vez",
                f.tipo.nombre()
            ));
        }
        let plataformas = f.plataformas.as_ref();
        if plataformas.is_some_and(|p| !p.contains(&Plataforma::Web)) {
            error(format!("{id} no se juega en la web, y el plan sí"));
        }
        // El plan del Archivo Municipal se descarga con la primera sala.
        if distrito.fuente.parada == Parada::Numero(6)
            && distrito.fuente.con_salas()
            && super::json::sala_de(distrito, id) == Sala::P06b
        {
            error(format!("{id} es de la segunda sala, y el plan va antes"));
        }
        comprobar_publicado(distrito, reto, ruta, &donde, problemas);
    }
}

// ---------------------------------------------------------------------------------------------
// Con el rustc de verdad
// ---------------------------------------------------------------------------------------------

/// Cuánto se ha comprobado.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Verificados {
    pub planes: usize,
    pub programas: usize,
}

/// Compila y ejecuta todo el código de los planes.
pub fn verificar(
    contenido: &Contenido,
    entorno: &Entorno,
    hilos: usize,
    problemas: &mut Problemas,
) -> Verificados {
    let planes = || contenido.distritos.iter().filter_map(|d| d.plan.as_ref());
    let pruebas: Vec<(&PlanLeido, usize, &Prueba)> = planes()
        .flat_map(|plan| {
            let bloques = plan.bloques();
            bloques.filter_map(move |b| Some((plan, b.linea, b.prueba.as_ref()?)))
        })
        .collect();
    let fallos = en_paralelo(&pruebas, hilos, |(_, _, prueba)| comprobar(entorno, prueba));
    for ((plan, linea, _), fallos) in pruebas.iter().zip(fallos) {
        for fallo in fallos {
            problemas.error(&plan.ruta, en_la_linea(*linea), fallo);
        }
    }
    Verificados {
        planes: planes().count(),
        programas: pruebas.len(),
    }
}

fn comprobar(entorno: &Entorno, prueba: &Prueba) -> Vec<String> {
    let encargo = Encargo {
        ejecutar: !prueba.fragmento,
        nativo: prueba.declarado.salida.is_some(),
    };
    let programa = Programa::suelto(prueba.programa.clone());
    let hecho = compilar_y_ejecutar(entorno, &programa, "", &[], encargo);
    if let Some(fallo) = hecho.fallo {
        return vec![fallo];
    }
    let mut fallos = comparar_declarado(&prueba.declarado, encargo.nativo, &hecho);
    if prueba.fragmento {
        let nota = " (las líneas cuentan con las 2 que se ponen delante de un fragmento)";
        fallos.iter_mut().for_each(|f| f.push_str(nota));
    } else if let Some(rustfmt) = &entorno.rustfmt
        && let Ok(Some((linea, quedaria))) = linea_sin_formato(rustfmt, &prueba.programa)
    {
        fallos.push(format!(
            "no tiene el formato de rustfmt (max_width = 72): la línea {linea} quedaría «{quedaria}»"
        ));
    }
    fallos
}

// ---------------------------------------------------------------------------------------------
// Compilar
// ---------------------------------------------------------------------------------------------

/// Como viaja a la web.
pub fn compilar(plan: &PlanLeido, etapa: Option<String>) -> PlanDelJefe {
    PlanDelJefe {
        titulo: plan.cabecera.titulo.clone(),
        minutos: plan.cabecera.minutos,
        libro: plan.cabecera.libro.clone(),
        etapa,
        pantallas: plan
            .pantallas
            .iter()
            .map(|p| PantallaPlan {
                titulo: p.titulo.clone(),
                bloques: p.bloques.iter().map(|b| b.bloque.clone()).collect(),
            })
            .collect(),
        sin_chuleta: plan
            .cabecera
            .sin_chuleta
            .iter()
            .cloned()
            .map(RetoId)
            .collect(),
    }
}
