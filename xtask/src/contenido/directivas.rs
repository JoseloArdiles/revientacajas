//! Lo que comparten los textos en Markdown con directivas: el plan del Jefe ([`super::plan`]) y las
//! escenas de la historia ([`super::escena`]).
//!
//! Los dos empiezan con una cabecera TOML entre dos líneas `+++` y siguen con bloques que abren con
//! `:::nombre` al principio de una línea y cierran con `:::`.
//!
//! **Rust que se ve aquí:** `find` da un `Option`, y `ok_or_else` lo convierte en un `Result` con
//! el mensaje para quien escribe (parada 11). El mensaje va en un *closure*: solo se prepara si
//! hace falta (parada 15).

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::sync::LazyLock;

use nucleo::Parada;
use nucleo::contenido::Personaje;
use regex::Regex;
use serde::de::DeserializeOwned;

use super::Problemas;
use super::distrito::Sala;
use super::fuente::{Nivel, Plataforma, TipoReto};
use super::json;
use super::leer::{Distrito, traducir_error};
use super::referencias::comprobar_publicado;

/// Las pistas sembradas del giro (plan 1.11.4).
const PISTAS: RangeInclusive<u8> = 1..=6;

/// Quién puede hablar, con el nombre que se le da al escribir.
const PERSONAJES: [(&str, Personaje); 6] = [
    ("jefe", Personaje::Jefe),
    ("reme", Personaje::Reme),
    ("tuerto", Personaje::Tuerto),
    ("palanca", Personaje::Palanca),
    ("montero", Personaje::Montero),
    ("escribano", Personaje::Escribano),
];

/// Cómo dicen todos los mensajes dónde está un problema.
pub fn en_la_linea(linea: usize) -> String {
    format!("línea {linea}")
}

/// Quién habla en un `:::dialogo jefe`, o por qué no puede.
pub fn personaje(nombre: &str) -> Result<Personaje, String> {
    let conocido = PERSONAJES.iter().find(|(escrito, _)| *escrito == nombre);
    conocido.map(|(_, quien)| *quien).ok_or_else(|| {
        format!("«{nombre}» no es un personaje: jefe, reme, tuerto, palanca, montero o escribano")
    })
}

/// El número de un `:::detalle 1`: cuál de las pistas del giro es.
pub fn pista(escrito: &str) -> Result<u8, String> {
    let numero = escrito.parse().ok().filter(|n| PISTAS.contains(n));
    numero.ok_or_else(|| {
        format!(
            "falta cuál de las pistas del giro es, de {} a {}: `:::detalle 1`",
            PISTAS.start(),
            PISTAS.end()
        )
    })
}

/// Comprueba los retos que se preguntan dentro de un texto, cada uno con dónde está y su `id`. `sitio` es
/// «el plan» o «la escena», y `sala`, aquella con la que se descarga en el Archivo Municipal. El plan no la dice:
/// es de las dos salas y se lleva consigo lo que pregunta.
pub fn validar_preguntas<'a>(
    preguntas: impl Iterator<Item = (String, &'a str)>,
    distrito: &Distrito,
    (sitio, sala): (&str, Option<Sala>),
    ruta: &str,
    problemas: &mut Problemas,
) {
    let mut vistas = BTreeSet::new();
    for (donde, id) in preguntas {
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
                "{id} es {:?}: en {sitio} solo se preguntan retos N1",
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
            error(format!("{id} no se juega en la web, y {sitio} sí"));
        }
        // Al Archivo Municipal se entra por salas: la pregunta tiene que llegar con quien la hace.
        let suya = json::sala_de(distrito, id);
        if let Some(sala) = sala
            && distrito.fuente.parada == Parada::Numero(6)
            && distrito.fuente.con_salas()
            && suya != sala
        {
            error(format!(
                "{id} se descarga con la sala {}, y {sitio}, con la {}",
                suya.nombre(),
                sala.nombre()
            ));
        }
        comprobar_publicado(distrito, reto, ruta, &donde, problemas);
    }
}

/// Las palabras de un texto. Una raya o un signo suelto no cuentan.
pub fn palabras(texto: &str) -> usize {
    texto
        .split_whitespace()
        .filter(|p| p.contains(char::is_alphanumeric))
        .count()
}

/// Avisa si alguien que no es el Escribano habla de usted. Lo que no dice nadie va sin `quien`.
pub fn avisar_del_usted(
    quien: Option<Personaje>,
    texto: &str,
    ruta: &str,
    donde: &str,
    problemas: &mut Problemas,
) {
    static DE_USTED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\busted(es)?\b").expect("vale"));
    if quien != Some(Personaje::Escribano) && DE_USTED.is_match(texto) {
        let mensaje = "solo el Escribano habla de usted: los demás, y el texto, de tú";
        problemas.aviso(ruta, donde, mensaje);
    }
}

/// Un comentario `# lint: permitir` dentro de un bloque: vale para la línea de debajo y no se lee en el
/// juego.
pub fn es_permiso(linea: &str) -> bool {
    linea.trim_start().starts_with("# lint: permitir ")
}

/// Un archivo que se va leyendo línea a línea.
pub struct Lineas<'a> {
    lineas: Vec<&'a str>,
    /// Cuántas se han leído ya: el número de la última.
    leidas: usize,
    ruta: &'a str,
}

impl<'a> Lineas<'a> {
    /// Lee la cabecera y se queda en la línea de debajo. Si está mal, lo apunta y no devuelve nada;
    /// `sin_cabecera` es lo que se dice si no la hay.
    pub fn con_cabecera<T: DeserializeOwned>(
        texto: &'a str,
        ruta: &'a str,
        sin_cabecera: &str,
        problemas: &mut Problemas,
    ) -> Option<(T, Lineas<'a>)> {
        let lineas: Vec<&str> = texto.lines().collect();
        let fin = lineas.iter().skip(1).position(|l| l.trim_end() == "+++");
        let (Some(&"+++"), Some(fin)) = (lineas.first(), fin) else {
            problemas.error(ruta, en_la_linea(1), sin_cabecera);
            return None;
        };
        let escrita = lineas[1..=fin].join("\n");
        match toml::from_str(&escrita) {
            Ok(cabecera) => {
                let leidas = fin + 2;
                Some((
                    cabecera,
                    Lineas {
                        lineas,
                        leidas,
                        ruta,
                    },
                ))
            }
            Err(error) => {
                let (linea, mensaje) = traducir_error(error.message(), error.span(), &escrita);
                // La primera línea del archivo es «+++».
                let donde = linea.map_or(1, |(numero, _)| numero + 1);
                problemas.error(ruta, en_la_linea(donde), mensaje);
                None
            }
        }
    }

    /// La línea que toca y su número, contando desde 1.
    pub fn siguiente(&mut self) -> Option<(usize, &'a str)> {
        let linea = self.mirar()?;
        self.leidas += 1;
        Some((self.leidas, linea))
    }

    /// La línea que toca, sin pasar a la siguiente.
    pub fn mirar(&self) -> Option<&'a str> {
        self.lineas.get(self.leidas).copied()
    }

    /// Lo que hay hasta la línea que es exactamente `cierre`. El bloque empezó en la línea `desde`.
    pub fn hasta(
        &mut self,
        cierre: &str,
        desde: usize,
        problemas: &mut Problemas,
    ) -> Option<String> {
        let resto = self.lineas.get(self.leidas..).unwrap_or_default();
        let Some(cuantas) = resto.iter().position(|l| l.trim_end() == cierre) else {
            self.leidas = self.lineas.len();
            let mensaje = format!("empieza un bloque y falta su «{cierre}»");
            problemas.error(self.ruta, en_la_linea(desde), mensaje);
            return None;
        };
        self.leidas += cuantas + 1;
        Some(resto[..cuantas].join("\n"))
    }

    /// El texto de una directiva, hasta su `:::`, sin los permisos del *lint*.
    pub fn texto(&mut self, desde: usize, problemas: &mut Problemas) -> Option<String> {
        let texto = self.hasta(":::", desde, problemas)?;
        if texto.contains("```") || texto.contains(":::") {
            let mensaje = "dentro solo va texto: saca de aquí el otro bloque";
            problemas.error(self.ruta, en_la_linea(desde), mensaje);
        }
        let visibles: Vec<&str> = texto.lines().filter(|l| !es_permiso(l)).collect();
        Some(visibles.join("\n").trim().to_string())
    }
}
