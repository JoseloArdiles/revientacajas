//! `contenido/errores-rustc.toml`: las fichas del Escribano (plan 6.6.9 y 6.8.6).
//!
//! Aquí está cómo se escriben y qué se comprueba de ellas. Traducir, lo que se dice traducir, lo hace
//! [`taller::escribano`], que es también quien traduce en el escritorio.

use std::collections::BTreeSet;

use nucleo::contenido::{ArregloFicha, ClaseParte, ErrorRustc, FichaError, Valoracion};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use taller::escribano::{self, Articulo, Articulos, Escribano, Regla, SINTAXIS};

use super::Problemas;
use super::catalogos::Leido;
use super::cuaderno;
use super::fuente::*;
use super::leer::Contenido;
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;

/// Las fichas del Escribano, en `contenido/errores-rustc.toml`: qué significa cada error de `rustc` y
/// cómo se traducen sus mensajes. Plan maestro 6.6.9.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Fichas del Escribano de Revientacajas")]
pub struct ErroresFuente {
    #[serde(default)]
    pub error: Vec<ErrorFuente>,
    /// Lo que `rustc` dice con cualquier error.
    #[serde(default)]
    pub comunes: Comunes,
}

/// Un código de error.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErrorFuente {
    /// `E0382`, el nombre de un *lint* (`unused_variables`) o `sintaxis`, para los que no tienen código.
    #[schemars(regex(pattern = PATRON_CODIGO_ERROR))]
    pub codigo: String,
    /// En llano y de tú, hasta 80 caracteres: «Usas un valor después de haber entregado su llave».
    #[schemars(length(min = 1, max = 80))]
    pub titulo: String,
    /// Lo que dice el Escribano, de usted, hasta 90 caracteres: «Artículo E0382: se usa un valor que ya
    /// se entregó.»
    #[schemars(length(min = 1, max = 90))]
    pub articulo: String,
    /// La sección del Libro: `4.1`.
    #[schemars(regex(pattern = PATRON_LIBRO))]
    pub libro: String,
    /// La lámina que lo explica: `G05-mover-string`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_GUION))]
    pub guion: Option<String>,
    /// Las traducciones de la primera línea del mensaje.
    #[schemars(length(min = 1))]
    pub mensajes: Vec<Traduccion>,
    /// Las de lo que pone junto a las marcas `^^^` y `---`.
    #[serde(default)]
    pub etiquetas: Vec<Traduccion>,
    /// Las de los `help:` y los `note:`.
    #[serde(default)]
    pub ayudas: Vec<Ayuda>,
    /// De 1 a 3 maneras de arreglarlo, de más a menos recomendable.
    #[schemars(length(min = 1, max = 3))]
    pub arreglos: Vec<Arreglo>,
    /// Para el Cuaderno: pocas líneas a las que `rustc` les pone este error y ningún otro. Las que empiezan por `# `
    /// no se enseñan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub ejemplo: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Comunes {
    #[serde(default)]
    pub etiquetas: Vec<Traduccion>,
    #[serde(default)]
    pub ayudas: Vec<Ayuda>,
}

/// Un trozo de un mensaje de `rustc` y lo que dice el Escribano en su lugar.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Traduccion {
    /// Una expresión regular que encaja con el trozo entero. `(?P<v>[^`]+)` guarda lo que haya ahí con el
    /// nombre `v`.
    #[schemars(length(min = 1))]
    pub patron: String,
    /// Lo que se lee, en Markdown en línea. `{v}` se cambia por lo que guardó el patrón.
    #[schemars(length(min = 1, max = 200))]
    pub texto: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ayuda {
    /// Una expresión regular que encaja con el trozo entero.
    #[schemars(length(min = 1))]
    pub patron: String,
    /// Lo que se lee, en Markdown en línea.
    #[schemars(length(min = 1, max = 200))]
    pub texto: String,
    /// Solo si propone un arreglo: `util`, `a_veces` o `trampa` (compila, pero esconde el problema).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valoracion: Option<ValoracionAyuda>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValoracionAyuda {
    Util,
    AVeces,
    Trampa,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arreglo {
    /// Qué hacer, en Markdown en línea, hasta 160 caracteres.
    #[schemars(length(min = 1, max = 160))]
    pub texto: String,
    /// Qué cuesta: «Ninguno», «Una taquilla nueva con una copia».
    #[schemars(length(min = 1, max = 80))]
    pub coste: String,
}

impl From<&Traduccion> for Regla {
    fn from(t: &Traduccion) -> Regla {
        Regla {
            patron: t.patron.clone(),
            texto: t.texto.clone(),
            valoracion: None,
        }
    }
}

impl From<&Ayuda> for Regla {
    fn from(a: &Ayuda) -> Regla {
        Regla {
            patron: a.patron.clone(),
            texto: a.texto.clone(),
            valoracion: a.valoracion.map(|v| match v {
                ValoracionAyuda::Util => Valoracion::Util,
                ValoracionAyuda::AVeces => Valoracion::AVeces,
                ValoracionAyuda::Trampa => Valoracion::Trampa,
            }),
        }
    }
}

impl ErroresFuente {
    /// Las reglas, como las quiere el taller.
    pub fn articulos(&self) -> Articulos {
        let articulos = self.error.iter().map(|e| Articulo {
            ficha: FichaError {
                codigo: e.codigo.clone(),
                titulo: e.titulo.clone(),
                articulo: e.articulo.clone(),
                libro: e.libro.clone(),
                guion: e.guion.clone(),
                arreglos: e
                    .arreglos
                    .iter()
                    .map(|a| ArregloFicha {
                        texto: a.texto.clone(),
                        coste: a.coste.clone(),
                    })
                    .collect(),
            },
            mensajes: e.mensajes.iter().map(Regla::from).collect(),
            etiquetas: e.etiquetas.iter().map(Regla::from).collect(),
            ayudas: e.ayudas.iter().map(Regla::from).collect(),
        });
        Articulos {
            articulos: articulos.collect(),
            etiquetas_comunes: self.comunes.etiquetas.iter().map(Regla::from).collect(),
            ayudas_comunes: self.comunes.ayudas.iter().map(Regla::from).collect(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Comprobar el catálogo
// ---------------------------------------------------------------------------------------------

/// Comprueba el catálogo por dentro.
pub fn validar(
    errores: &Leido<ErroresFuente>,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let ruta = &errores.ruta;
    let mut codigos = BTreeSet::new();
    for e in &errores.fuente.error {
        let campo = format!("[[error]] {}", e.codigo);
        if !coincide(PATRON_CODIGO_ERROR, &e.codigo) {
            let mensaje = "formato de `codigo`: E0382, unused_variables o sintaxis";
            problemas.error(ruta, &campo, mensaje);
        }
        if !codigos.insert(&e.codigo) {
            problemas.error(ruta, &campo, "está repetido");
        }
        textos::en_linea(&e.titulo, 80, ruta, &format!("{campo}.titulo"), problemas);
        textos::en_linea(
            &e.articulo,
            90,
            ruta,
            &format!("{campo}.articulo"),
            problemas,
        );
        if e.codigo != SINTAXIS && !e.articulo.contains(&e.codigo) {
            let mensaje = format!("tiene que nombrar el código: «Artículo {}: ...»", e.codigo);
            problemas.error(ruta, format!("{campo}.articulo"), mensaje);
        }
        if !(1..=3).contains(&e.arreglos.len()) {
            let mensaje = "lleva de 1 a 3 `[[error.arreglos]]`, de más a menos recomendable";
            problemas.error(ruta, &campo, mensaje);
        }
        if e.mensajes.is_empty() {
            problemas.error(ruta, &campo, "falta al menos un `[[error.mensajes]]`");
        }
        let mut visibles = vec![&e.titulo, &e.articulo];
        for a in &e.arreglos {
            let campo = format!("{campo}.arreglos");
            textos::en_linea(&a.texto, 160, ruta, &campo, problemas);
            textos::en_linea(&a.coste, 80, ruta, &campo, problemas);
            visibles.extend([&a.texto, &a.coste]);
        }
        for visible in visibles {
            textos::revisar_terminos(visible, &errores.texto, terminos, ruta, &campo, problemas);
            textos::avisar_de_las_largas(visible, ruta, &campo, problemas);
        }
        if let Some(ejemplo) = &e.ejemplo {
            let donde = (ruta.as_str(), errores.texto.as_str());
            cuaderno::validar_ejemplo(ejemplo, donde, terminos, &campo, problemas);
        }
    }
    let articulos = errores.fuente.articulos();
    let de_errores = articulos.articulos.iter().flat_map(|a| {
        let reglas = a.mensajes.iter().chain(&a.etiquetas).chain(&a.ayudas);
        reglas.map(|r| (format!("[[error]] {}", a.ficha.codigo), r))
    });
    let comunes = articulos
        .etiquetas_comunes
        .iter()
        .chain(&articulos.ayudas_comunes)
        .map(|r| ("[comunes]".to_string(), r));
    for (campo, regla) in de_errores.chain(comunes) {
        validar_regla(&campo, regla, errores, terminos, problemas);
    }
}

fn validar_regla(
    campo: &str,
    regla: &Regla,
    errores: &Leido<ErroresFuente>,
    terminos: &[TerminoProhibido],
    problemas: &mut Problemas,
) {
    let ruta = &errores.ruta;
    match regla.grupos_que_faltan() {
        Err(motivo) => problemas.error(ruta, campo, motivo),
        Ok(faltan) => {
            for nombre in faltan {
                let mensaje = format!(
                    "«{}»: el patrón no tiene ningún `(?P<{nombre}>...)`",
                    regla.texto
                );
                problemas.error(ruta, campo, mensaje);
            }
        }
    }
    textos::en_linea(&regla.texto, 200, ruta, campo, problemas);
    textos::avisar_de_las_largas(&regla.texto, ruta, campo, problemas);
    textos::revisar_terminos(
        &regla.texto,
        &errores.texto,
        terminos,
        ruta,
        campo,
        problemas,
    );
}

/// Que lo que citan las fichas exista.
pub fn validar_referencias(contenido: &Contenido, problemas: &mut Problemas) {
    let errores = &contenido.catalogos.errores;
    for e in &errores.fuente.error {
        let campo = format!("[[error]] {}", e.codigo);
        if contenido.catalogos.seccion(&e.libro).is_none() {
            let mensaje = format!("la sección {} del Libro no está en libro.toml", e.libro);
            problemas.error(&errores.ruta, &campo, mensaje);
        }
        if let Some(guion) = &e.guion
            && contenido.guion(guion).is_none()
        {
            let mensaje = format!("el guion {guion} no existe");
            problemas.error(&errores.ruta, &campo, mensaje);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Traducir lo que dijo rustc de un reto
// ---------------------------------------------------------------------------------------------

/// Traduce lo que dijo `rustc` de un reto y apunta lo que se queda sin traducir.
pub struct Traductor<'a> {
    escribano: &'a Escribano,
    /// Las anotaciones propias del reto, que mandan sobre las etiquetas de su línea.
    anotaciones: &'a [Anotacion],
    /// Las líneas de esas anotaciones en las que `rustc` pone alguna marca.
    con_marca: BTreeSet<u32>,
    /// ¿Se ha visto lo que dice `rustc` del programa del reto?
    visto: bool,
    faltan: BTreeSet<String>,
    /// Los errores que han salido: sus fichas viajan con el distrito.
    pub codigos: BTreeSet<String>,
}

impl<'a> Traductor<'a> {
    pub fn nuevo(escribano: &'a Escribano, reto: &'a RetoFuente) -> Traductor<'a> {
        Traductor {
            escribano,
            anotaciones: reto.escribano.as_ref().map_or(&[], |e| &e.anotaciones),
            con_marca: BTreeSet::new(),
            visto: false,
            faltan: BTreeSet::new(),
            codigos: BTreeSet::new(),
        }
    }

    /// `original`: es del programa del reto, y no del que queda con una respuesta puesta.
    pub fn traducir(&mut self, error: &mut ErrorRustc, original: bool) {
        let codigo = &error.codigo;
        let partes = &mut error.partes;
        self.escribano.traducir(codigo, partes);
        escribano::colocar(&error.texto, partes);
        self.visto |= original;
        for anotacion in self.anotaciones.iter().filter(|_| original) {
            let suya = partes
                .iter_mut()
                .find(|p| p.es_etiqueta() && p.linea == Some(anotacion.linea));
            if let Some(parte) = suya {
                parte.traduccion = Some(anotacion.texto.clone());
                self.con_marca.insert(anotacion.linea);
            }
        }
        if self.escribano.ficha(codigo).is_none() {
            self.faltan.insert(format!("la ficha de {codigo}"));
        }
        for parte in partes.iter().filter(|p| p.traduccion.is_none()) {
            let que = match parte.clase {
                ClaseParte::Mensaje => "el mensaje",
                ClaseParte::Principal | ClaseParte::Etiqueta => "la etiqueta",
                ClaseParte::Ayuda => "el `help:`",
                ClaseParte::Nota => "el `note:`",
            };
            let falta = format!("{que} «{}» ({codigo})", parte.original);
            self.faltan.insert(falta);
        }
        self.codigos.insert(codigo.clone());
    }

    /// Dice lo que se ha quedado sin traducir. En un borrador avisa; en lo que ya se juega, es un error:
    /// nada llega en inglés a quien juega.
    pub fn contar_lo_que_falta(&self, reto: &RetoFuente, ruta: &str, problemas: &mut Problemas) {
        let lineas = self.anotaciones.iter().map(|a| a.linea);
        for linea in lineas.filter(|l| self.visto && !self.con_marca.contains(l)) {
            let mensaje = format!("rustc no pone ninguna marca en la línea {linea}");
            problemas.error(ruta, "[escribano].anotaciones", mensaje);
        }
        for falta in &self.faltan {
            let mensaje = format!("falta traducir {falta}: ponlo en contenido/errores-rustc.toml");
            match reto.estado {
                Estado::Borrador => problemas.aviso(ruta, "Escribano", mensaje),
                _ => problemas.error(ruta, "Escribano", mensaje),
            }
        }
    }
}

/// Las fichas de unos códigos de error. De los que no tienen, ya se ha avisado.
pub fn fichas(escribano: &Escribano, codigos: &BTreeSet<String>) -> Vec<FichaError> {
    let fichas = codigos.iter().filter_map(|c| escribano.ficha(c));
    fichas.cloned().collect()
}
