//! Las escenas de la historia (plan 1.11.7 y 4.4.4), en Markdown con directivas. Cada una es un archivo
//! de `contenido/distritos/<distrito>/escenas/` y su nombre es su identificador: `llegada.md`.
//!
//! ````markdown
//! +++
//! titulo = "Llegas tarde"
//! cuando = "al_llegar"
//! +++
//!
//! :::dialogo jefe serio
//! «Llegas tarde. El tren de la noche nunca llega tarde, así que la culpa es tuya.»
//! :::
//!
//! :::eleccion
//! - prudente: Perdón por la hora.
//! - chulesco: El tren tampoco es puntual.
//! - curioso: ¿Y esa taquilla?
//! :::
//!
//! :::dialogo jefe si=chulesco
//! «Con esa boca llegarás lejos. O a la comisaría.»
//! :::
//! ````
//!
//! `cuando` es `al_llegar`, `al_terminar`, `{ antes_de = "caja" }`, `{ tras = "caja" }`, `secreta`,
//! `{ secreta = "caja" }` (se puede encontrar cuando se abre esa caja), `secreta_tras_el_final`, `giro` o `epilogo`. Las directivas son `dialogo`, `eleccion`, `acotacion` y `detalle`, que llevan algo dentro, y
//! `pregunta`, que va sola en su línea: `:::pregunta R14.1`.

use std::collections::BTreeMap;

use nucleo::contenido::{
    BloqueEscena, CuandoEscena, Escena, Expresion, Personaje, RespuestaEscena, Tono,
};
use nucleo::{CajaId, RetoId};
use serde::Deserialize;
use toml::{Spanned, Value};

use super::Problemas;
use super::directivas::{
    Lineas, avisar_del_usted, en_la_linea, es_permiso, palabras, personaje, pista,
    validar_preguntas,
};
use super::fuente::{PATRON_INSIGNIA, PATRON_RETO};
use super::json;
use super::leer::{Contenido, Distrito, parecido};
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;

/// A partir de aquí, un bocadillo cansa.
const PALABRAS_POR_BOCADILLO: usize = 40;

const DIRECTIVAS: [&str; 5] = ["dialogo", "eleccion", "acotacion", "detalle", "pregunta"];

const TONOS: [(&str, Tono); 3] = [
    ("prudente", Tono::Prudente),
    ("chulesco", Tono::Chulesco),
    ("curioso", Tono::Curioso),
];

const EXPRESIONES: [(&str, Expresion); 6] = [
    ("neutral", Expresion::Neutral),
    ("contento", Expresion::Contento),
    ("preocupado", Expresion::Preocupado),
    ("sorprendido", Expresion::Sorprendido),
    ("pensativo", Expresion::Pensativo),
    ("serio", Expresion::Serio),
];

/// Los momentos que no dependen de una caja.
const MOMENTOS: [(&str, CuandoEscena); 6] = [
    ("al_llegar", CuandoEscena::AlLlegar),
    ("al_terminar", CuandoEscena::AlTerminar),
    ("secreta", CuandoEscena::Secreta { tras: None }),
    ("secreta_tras_el_final", CuandoEscena::SecretaTrasElFinal),
    ("giro", CuandoEscena::Giro),
    ("epilogo", CuandoEscena::Epilogo),
];

/// Lo que va entre las dos líneas `+++`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cabecera {
    titulo: String,
    /// Se interpreta aparte ([`leer_cuando`]) para que los errores digan todo lo que se puede poner.
    cuando: Spanned<Value>,
}

/// Una escena leída.
#[derive(Debug, Clone)]
pub struct EscenaLeida {
    pub ruta: String,
    /// El nombre del archivo, sin `.md`.
    pub id: String,
    /// El archivo tal cual (para buscar comentarios `# lint: permitir`).
    pub texto: String,
    pub titulo: String,
    pub cuando: CuandoEscena,
    /// La línea de `cuando`.
    linea_de_cuando: usize,
    bloques: Vec<BloqueLeido>,
}

#[derive(Debug, Clone)]
struct BloqueLeido {
    /// La línea del archivo en la que empieza.
    linea: usize,
    bloque: BloqueEscena,
    /// En una elección, la línea de cada respuesta.
    respuestas: Vec<usize>,
}

/// Algo que se lee en una escena: su línea, quién lo dice, si lo dice alguien, y el texto.
type Frase<'a> = (usize, Option<Personaje>, &'a str);

impl EscenaLeida {
    /// Todo lo que se dice y se cuenta, en orden.
    fn frases(&self) -> Vec<Frase<'_>> {
        let mut lista: Vec<Frase> = Vec::new();
        for b in &self.bloques {
            match &b.bloque {
                BloqueEscena::Dialogo { quien, texto, .. } => {
                    lista.push((b.linea, Some(*quien), texto));
                }
                BloqueEscena::Eleccion { respuestas } => {
                    let suyas = b.respuestas.iter().zip(respuestas);
                    lista.extend(suyas.map(|(linea, r)| (*linea, None, r.texto.as_str())));
                }
                BloqueEscena::Acotacion { texto } | BloqueEscena::Detalle { texto, .. } => {
                    lista.push((b.linea, None, texto));
                }
                BloqueEscena::Pregunta { .. } => {}
            }
        }
        lista
    }

    /// Las pistas del giro que esconde, con la línea de cada una.
    fn pistas(&self) -> impl Iterator<Item = (usize, u8)> {
        self.bloques.iter().filter_map(|b| match b.bloque {
            BloqueEscena::Detalle { pista, .. } => Some((b.linea, pista)),
            _ => None,
        })
    }

    /// Los retos que pregunta, con la línea en la que lo hace.
    fn preguntas(&self) -> impl Iterator<Item = (String, &str)> {
        self.bloques.iter().filter_map(|b| match &b.bloque {
            BloqueEscena::Pregunta { reto } => Some((en_la_linea(b.linea), reto.0.as_str())),
            _ => None,
        })
    }

    /// Como viaja a la web.
    pub fn compilar(&self) -> Escena {
        Escena {
            id: self.id.clone(),
            titulo: self.titulo.clone(),
            cuando: self.cuando.clone(),
            bloques: self.bloques.iter().map(|b| b.bloque.clone()).collect(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Leer
// ---------------------------------------------------------------------------------------------

/// Lee una escena de `distrito`. Lo que está mal escrito se apunta con su línea; sin cabecera no hay
/// escena.
pub fn leer(
    texto: &str,
    ruta: &str,
    id: &str,
    distrito: &str,
    problemas: &mut Problemas,
) -> Option<EscenaLeida> {
    let errores = problemas.errores();
    let sin_cabecera =
        "una escena empieza con su cabecera entre dos líneas «+++»: `titulo` y `cuando`";
    let (cabecera, lineas) =
        Lineas::con_cabecera::<Cabecera>(texto, ruta, sin_cabecera, problemas)?;
    // La cabecera empieza en la línea 2 del archivo.
    let antes = texto.lines().skip(1).collect::<Vec<_>>().join("\n");
    let linea_de_cuando = 2 + antes[..cabecera.cuando.span().start].matches('\n').count();
    let cuando = leer_cuando(cabecera.cuando.get_ref(), distrito).unwrap_or_else(|mensaje| {
        problemas.error(ruta, en_la_linea(linea_de_cuando), mensaje);
        // Da igual cuál: con un error, el contenido no se compila. Así se revisa también el resto.
        CuandoEscena::Secreta { tras: None }
    });
    let mut lector = Lector {
        lineas,
        ruta,
        bloques: Vec::new(),
        hay_eleccion: false,
        problemas,
    };
    lector.leer();
    let bloques = lector.bloques;
    if bloques.is_empty() && problemas.errores() == errores {
        problemas.error(
            ruta,
            "",
            "está vacía: escribe al menos un `:::dialogo` o una `:::acotacion`",
        );
    }
    Some(EscenaLeida {
        ruta: ruta.into(),
        id: id.into(),
        texto: texto.into(),
        titulo: cabecera.titulo,
        cuando,
        linea_de_cuando,
        bloques,
    })
}

fn leer_cuando(valor: &Value, distrito: &str) -> Result<CuandoEscena, String> {
    let de_una_caja = || {
        let tabla = valor.as_table().filter(|t| t.len() == 1)?;
        let (momento, escrita) = tabla.iter().next()?;
        let caja = caja_completa(escrita.as_str()?, distrito);
        match momento.as_str() {
            "antes_de" => Some(CuandoEscena::AntesDe { caja }),
            "tras" => Some(CuandoEscena::Tras { caja }),
            "secreta" => Some(CuandoEscena::Secreta { tras: Some(caja) }),
            _ => None,
        }
    };
    let escrito = valor.as_str().unwrap_or_default();
    let suelto = MOMENTOS.into_iter().find(|(nombre, _)| *nombre == escrito);
    let suelto = suelto.map(|(_, cuando)| cuando);
    suelto.or_else(de_una_caja).ok_or_else(|| {
        let momentos = MOMENTOS.map(|(nombre, _)| format!("\"{nombre}\""));
        format!(
            "`cuando` es {}, {{ antes_de = \"caja\" }}, {{ tras = \"caja\" }} o {{ secreta = \"caja\" }}",
            momentos.join(", ")
        )
    })
}

/// En la cabecera se escribe el `id` que la caja tiene en `distrito.toml`, `consigna`, y en el juego lleva
/// delante el distrito. La que termina el distrito se llama igual en los dos sitios: `J05`.
fn caja_completa(escrita: &str, distrito: &str) -> CajaId {
    CajaId(match coincide(PATRON_RETO, escrita) {
        true => escrita.to_string(),
        false => format!("{distrito}/{escrita}"),
    })
}

/// Busca un nombre en una lista cerrada. Si no está, dice cuál se parece o cuáles hay.
fn de_la_lista<T: Copy>(escrito: &str, lista: &[(&str, T)], que_es: &str) -> Result<T, String> {
    if let Some((_, valor)) = lista.iter().find(|(nombre, _)| *nombre == escrito) {
        return Ok(*valor);
    }
    let nombres: Vec<&str> = lista.iter().map(|(nombre, _)| *nombre).collect();
    Err(format!(
        "«{escrito}» no es {que_es}{}",
        ayuda(escrito, &nombres)
    ))
}

/// Cómo acaba el mensaje de un nombre que no vale.
fn ayuda(escrito: &str, nombres: &[&str]) -> String {
    let validos: Vec<String> = nombres.iter().map(|n| n.to_string()).collect();
    match parecido(escrito, &validos) {
        Some(nombre) => format!(". ¿Querías decir «{nombre}»?"),
        None => format!(". Hay: {}", nombres.join(", ")),
    }
}

fn sin_nada_detras(partes: &[&str]) -> Result<(), String> {
    match partes {
        [] => Ok(()),
        _ => Err(format!("sobra «{}»: el texto va debajo", partes.join(" "))),
    }
}

struct Lector<'a> {
    lineas: Lineas<'a>,
    ruta: &'a str,
    bloques: Vec<BloqueLeido>,
    /// Ya ha habido una elección: lo que sigue puede llevar `si=`.
    hay_eleccion: bool,
    problemas: &'a mut Problemas,
}

impl Lector<'_> {
    fn leer(&mut self) {
        // De un párrafo suelto se dice solo su primera línea.
        let mut en_parrafo = false;
        while let Some((numero, linea)) = self.lineas.siguiente() {
            if let Some(directiva) = linea.strip_prefix(":::") {
                en_parrafo = false;
                self.directiva(directiva, numero);
                continue;
            }
            let hay_texto = !linea.trim().is_empty();
            if hay_texto && !en_parrafo {
                self.error(
                    numero,
                    "este texto está suelto: mételo en un `:::dialogo` o en una `:::acotacion`",
                );
            }
            en_parrafo = hay_texto;
        }
    }

    fn error(&mut self, linea: usize, mensaje: impl Into<String>) {
        self.problemas
            .error(self.ruta, en_la_linea(linea), mensaje.into());
    }

    fn directiva(&mut self, directiva: &str, linea: usize) {
        let mut partes = directiva.split_whitespace();
        let Some(nombre) = partes.next() else {
            return self.error(linea, "sobra este «:::»: no hay ningún bloque abierto");
        };
        let partes: Vec<&str> = partes.collect();
        if !DIRECTIVAS.contains(&nombre) {
            let ayuda = ayuda(nombre, &DIRECTIVAS);
            self.error(linea, format!("no hay ninguna directiva «{nombre}»{ayuda}"));
            // Se salta lo que lleva dentro: el error es uno solo.
            self.lineas.hasta(":::", linea, &mut Problemas::default());
            return;
        }
        match nombre {
            "eleccion" => return self.eleccion(&partes, linea),
            // La única que no lleva nada dentro.
            "pregunta" => return self.poner(linea, pregunta(&partes)),
            _ => {}
        }
        let Some(texto) = self.lineas.texto(linea, self.problemas) else {
            return;
        };
        let bloque = match nombre {
            "dialogo" => self.dialogo(&partes, texto),
            "detalle" => {
                pista(&partes.join(" ")).map(|pista| BloqueEscena::Detalle { pista, texto })
            }
            _ => sin_nada_detras(&partes).map(|()| BloqueEscena::Acotacion { texto }),
        };
        self.poner(linea, bloque);
    }

    fn poner(&mut self, linea: usize, bloque: Result<BloqueEscena, String>) {
        match bloque {
            Ok(bloque) => self.bloques.push(BloqueLeido {
                linea,
                bloque,
                respuestas: Vec::new(),
            }),
            Err(mensaje) => self.error(linea, mensaje),
        }
    }

    /// `:::dialogo jefe serio si=chulesco`: quién, con qué cara y a qué respuesta contesta.
    fn dialogo(&self, partes: &[&str], texto: String) -> Result<BloqueEscena, String> {
        let Some((quien, resto)) = partes.split_first() else {
            return Err("falta quién habla: `:::dialogo jefe`".into());
        };
        let quien = personaje(quien)
            .map_err(|mensaje| mensaje + ". Quien juega solo habla en una `:::eleccion`")?;
        let (mut expresion, mut si) = (None, None);
        for parte in resto {
            let repetido = match parte.strip_prefix("si=") {
                Some(tono) => si.replace(de_la_lista(tono, &TONOS, "un tono")?).is_some(),
                None => expresion
                    .replace(de_la_lista(parte, &EXPRESIONES, "una expresión")?)
                    .is_some(),
            };
            if repetido {
                return Err(format!(
                    "sobra «{parte}»: como mucho, una expresión y un `si=`"
                ));
            }
        }
        if si.is_some() && !self.hay_eleccion {
            return Err("`si=` contesta a una elección y antes no hay ninguna: pon encima una `:::eleccion` o quítalo".into());
        }
        Ok(BloqueEscena::Dialogo {
            quien,
            expresion,
            si,
            texto,
        })
    }

    fn eleccion(&mut self, partes: &[&str], linea: usize) {
        // Aunque esté mal escrita: así, los `si=` de debajo no dan otro error.
        self.hay_eleccion = true;
        let Some(dentro) = self.lineas.hasta(":::", linea, self.problemas) else {
            return;
        };
        if let Err(mensaje) = sin_nada_detras(partes) {
            self.error(linea, mensaje);
        }
        let mut respuestas: Vec<RespuestaEscena> = Vec::new();
        let mut lineas = Vec::new();
        let mut entendidas = true;
        for (numero, escrita) in (linea + 1..).zip(dentro.lines()) {
            if escrita.trim().is_empty() || es_permiso(escrita) {
                continue;
            }
            if escrita.starts_with(":::") {
                entendidas = false;
                self.error(
                    numero,
                    "antes de este bloque falta el «:::» que cierra la elección",
                );
                break;
            }
            match respuesta(escrita.trim()) {
                Ok(nueva) if respuestas.iter().any(|r| r.tono == nueva.tono) => {
                    self.error(
                        numero,
                        "este tono está repetido: va una respuesta de cada uno",
                    );
                }
                Ok(nueva) => {
                    respuestas.push(nueva);
                    lineas.push(numero);
                }
                Err(mensaje) => {
                    entendidas = false;
                    self.error(numero, mensaje);
                }
            }
        }
        let faltan = TONOS.iter().filter(|(_, tono)| {
            let contesta = |r: &RespuestaEscena| r.tono == *tono;
            !respuestas.iter().any(contesta)
        });
        let faltan: Vec<&str> = faltan.map(|(nombre, _)| *nombre).collect();
        if entendidas && !faltan.is_empty() {
            let mensaje = format!(
                "falta la respuesta de: {}. Una elección lleva los tres tonos, uno por línea",
                faltan.join(", ")
            );
            self.error(linea, mensaje);
        }
        self.bloques.push(BloqueLeido {
            linea,
            bloque: BloqueEscena::Eleccion { respuestas },
            respuestas: lineas,
        });
    }
}

/// `- prudente: Perdón por la hora.`
fn respuesta(escrita: &str) -> Result<RespuestaEscena, String> {
    let partida = escrita.strip_prefix("- ").and_then(|r| r.split_once(':'));
    let Some((tono, texto)) = partida else {
        return Err(format!(
            "«{escrita}» no se entiende: cada respuesta es una línea como `- prudente: Perdón por la hora.`"
        ));
    };
    Ok(RespuestaEscena {
        tono: de_la_lista(tono.trim(), &TONOS, "un tono")?,
        texto: texto.trim().into(),
    })
}

/// `:::pregunta R14.1`, con un solo reto.
fn pregunta(partes: &[&str]) -> Result<BloqueEscena, String> {
    match partes {
        [reto] => Ok(BloqueEscena::Pregunta {
            reto: RetoId(reto.to_string()),
        }),
        _ => Err("va con el reto que pregunta, uno solo: `:::pregunta R14.1`".into()),
    }
}

// ---------------------------------------------------------------------------------------------
// Comprobar
// ---------------------------------------------------------------------------------------------

/// Lo que se lee en una escena, con su línea.
pub fn textos_visibles(escena: &EscenaLeida) -> Vec<(String, &str)> {
    let mut lista = vec![("titulo".to_string(), escena.titulo.as_str())];
    let frases = escena.frases().into_iter();
    lista.extend(frases.map(|(linea, _, texto)| (en_la_linea(linea), texto)));
    lista
}

/// La forma de cada escena, la caja a la que va y lo que no se puede repetir en todo el juego.
pub fn validar(contenido: &Contenido, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    // Lo que no se puede repetir en todo el juego, y dónde salió por primera vez.
    let mut ids: BTreeMap<&str, &str> = BTreeMap::new();
    let mut finales: BTreeMap<&str, &str> = BTreeMap::new();
    for distrito in &contenido.distritos {
        for escena in &distrito.escenas {
            validar_forma(escena, terminos, problemas);
            validar_caja(distrito, escena, problemas);

            let ruta = escena.ruta.as_str();
            let sitio = (
                "la escena",
                Some(json::sala_de_la_escena(distrito, &escena.cuando)),
            );
            validar_preguntas(escena.preguntas(), distrito, sitio, ruta, problemas);
            if let Some(otra) = ids.insert(&escena.id, ruta) {
                let mensaje = format!(
                    "ya hay otra escena con este nombre, {otra}: llama a una de otra manera"
                );
                problemas.error(ruta, "", mensaje);
            }
            let unica = match escena.cuando {
                CuandoEscena::Giro => Some("giro"),
                CuandoEscena::Epilogo => Some("epilogo"),
                _ => None,
            };
            if let Some(cual) = unica
                && let Some(otra) = finales.insert(cual, ruta)
            {
                let mensaje = format!("solo hay un «{cual}» en todo el juego, y ya es {otra}");
                problemas.error(ruta, en_la_linea(escena.linea_de_cuando), mensaje);
            }
        }
    }
    validar_pistas(contenido, problemas);
}

/// Cada pista del giro sale una vez en todo el juego, en una escena o en un plan del Jefe.
fn validar_pistas(contenido: &Contenido, problemas: &mut Problemas) {
    let mut vistas: BTreeMap<u8, String> = BTreeMap::new();
    for distrito in &contenido.distritos {
        let plan = distrito.plan.iter();
        let del_plan = plan.flat_map(|p| p.pistas().map(|pista| (p.ruta.as_str(), pista)));
        let escenas = distrito.escenas.iter();
        let suyas = escenas.flat_map(|e| e.pistas().map(|pista| (e.ruta.as_str(), pista)));
        for (ruta, (linea, pista)) in del_plan.chain(suyas) {
            let aqui = format!("{ruta}, línea {linea}");
            if let Some(otra) = vistas.insert(pista, aqui) {
                let mensaje = format!("la pista {pista} ya está en {otra}: cada una sale una vez");
                problemas.error(ruta, en_la_linea(linea), mensaje);
            }
        }
    }
}

/// Lo que se puede saber mirando solo la escena.
fn validar_forma(escena: &EscenaLeida, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    let ruta = escena.ruta.as_str();
    if !coincide(PATRON_INSIGNIA, &escena.id) {
        let mensaje = format!(
            "«{}»: el nombre del archivo va en minúsculas y con «_», sin tildes (primo_de_ferro.md)",
            escena.id
        );
        problemas.error(ruta, "", mensaje);
    }
    if escena.titulo.is_empty() {
        problemas.error(ruta, "titulo", "está vacío");
    }
    textos::corto(&escena.titulo, 48, ruta, "titulo", problemas);
    for (linea, quien, texto) in escena.frases() {
        let donde = en_la_linea(linea);
        textos::en_linea(texto, 600, ruta, &donde, problemas);
        let suyas = palabras(texto);
        if suyas > PALABRAS_POR_BOCADILLO {
            let mensaje = format!(
                "tiene {suyas} palabras, y a partir de {PALABRAS_POR_BOCADILLO} cuesta seguirlo: acórtalo o pártelo en dos"
            );
            problemas.aviso(ruta, &donde, mensaje);
        }
        avisar_del_usted(quien, texto, ruta, &donde, problemas);
    }
    for (campo, texto) in textos_visibles(escena) {
        textos::revisar_terminos(texto, &escena.texto, terminos, ruta, &campo, problemas);
    }
}

/// La caja de `antes_de` y de `tras` es del mismo distrito.
fn validar_caja(distrito: &Distrito, escena: &EscenaLeida, problemas: &mut Problemas) {
    let Some(caja) = escena.cuando.caja() else {
        return;
    };
    let cajas = json::cajas(distrito);
    if cajas.iter().any(|c| c.id == *caja) {
        return;
    }
    // Se nombran como se escriben: sin el distrito delante.
    let del_distrito = format!("{}/", distrito.carpeta);
    let corta = |id: &CajaId| {
        id.0.strip_prefix(&del_distrito)
            .unwrap_or(&id.0)
            .to_string()
    };
    let suyas: Vec<String> = cajas.iter().map(|c| corta(&c.id)).collect();
    let suyas = match suyas.is_empty() {
        true => "todavía no tiene ninguna en distrito.toml".into(),
        false => format!("tiene {}", suyas.join(", ")),
    };
    problemas.error(
        &escena.ruta,
        en_la_linea(escena.linea_de_cuando),
        format!(
            "la caja «{}» no está en {}, que {suyas}",
            corta(caja),
            distrito.carpeta
        ),
    );
}
