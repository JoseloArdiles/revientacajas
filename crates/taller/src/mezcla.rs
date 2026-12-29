//! Las chapuzas del Palanca (canon: los *impostores*): poner una función con un fallo en lugar de la
//! buena, sin tocar lo demás.
//!
//! Sirve para saber si las pruebas que escribe quien juega descubren los fallos (la caja `J15` y la
//! rúbrica del proyecto final). Se quita del código cada elemento que la chapuza trae con el mismo
//! nombre y la chapuza se añade al final. Lo quitado se cambia por espacios: **ninguna línea se
//! mueve**, así que los errores siguen señalando el sitio de siempre.

use std::collections::BTreeSet;
use std::ops::Range;

use syn::parse::{Parse, ParseStream};
use syn::{ImplItem, Item, Type, UseTree, Visibility};

use crate::propias::es_de_pruebas;

/// `codigo` con los elementos de `chapuza` en lugar de los suyos. `Err` si alguno de los dos no se
/// puede leer.
///
/// ```
/// let codigo = "fn sumar(a: u32) -> u32 {\n    a + 1\n}\n\nfn main() {}\n";
/// let chapuza = "fn sumar(a: u32) -> u32 { a + 2 }\n";
/// let mezcla = taller::mezcla::sustituir(codigo, chapuza).unwrap();
/// assert!(!mezcla.contains("a + 1") && mezcla.contains("a + 2"));
/// assert_eq!(mezcla.lines().nth(4), Some("fn main() {}")); // sigue en su línea
/// ```
pub fn sustituir(codigo: &str, chapuza: &str) -> Result<String, String> {
    let resultado = mezclar(codigo, chapuza).map_err(|e| {
        let lugar = e.span().start();
        format!("Línea {}: {e}", lugar.line)
    });
    // Ver `propias::adaptar`: soltar las copias del texto que guarda `syn`.
    proc_macro2::extra::invalidate_current_thread_spans();
    resultado
}

/// ¿Trae `codigo` algún elemento que también está en `chapuza`? Con varios archivos, dice en cuál hay
/// que ponerla.
pub fn comparte_elementos(codigo: &str, chapuza: &str) -> bool {
    let nombres = |texto: &str| -> BTreeSet<Clave> {
        let elementos = syn::parse_str::<Elementos>(texto);
        let elementos = elementos.map(|e| e.0).unwrap_or_default();
        let elementos = elementos.iter().filter(|e| !es_prueba(&e.item));
        let claves = elementos.flat_map(|e| claves(&e.item));
        claves.collect()
    };
    let comparten = !nombres(codigo).is_disjoint(&nombres(chapuza));
    proc_macro2::extra::invalidate_current_thread_spans();
    comparten
}

/// ¿Están en `codigo`, tal cual, todos los elementos de `otro`? Sin contar las pruebas ni los `use`.
pub fn trae_lo_mismo(codigo: &str, otro: &str) -> bool {
    let elementos = syn::parse_str::<Elementos>(otro).map(|e| e.0);
    let igual = elementos.is_ok_and(|elementos| {
        elementos
            .iter()
            .filter(|e| !es_prueba(&e.item) && !matches!(e.item, Item::Use(_)))
            .all(|e| codigo.contains(otro[e.sitio.clone()].trim()))
    });
    proc_macro2::extra::invalidate_current_thread_spans();
    igual
}

fn mezclar(codigo: &str, chapuza: &str) -> syn::Result<String> {
    let mut nuevos = syn::parse_str::<Elementos>(chapuza)?.0;
    // Las pruebas son de quien juega: aunque la solución traiga las suyas, no se tocan.
    nuevos.retain(|e| !es_prueba(&e.item));
    let quitar: BTreeSet<Clave> = nuevos.iter().flat_map(|e| claves(&e.item)).collect();
    // Los `use` que trae la chapuza: solo los que falten, o el nombre estaría importado dos veces.
    let suyos = syn::parse_str::<Elementos>(codigo)?.0;
    let importados: BTreeSet<String> = suyos
        .iter()
        .filter_map(|e| match &e.item {
            Item::Use(u) => Some(nombres_de_use(&u.tree)),
            _ => None,
        })
        .flatten()
        .map(|(_, nombre)| nombre)
        .collect();

    let mut fuera: Vec<Range<usize>> = Vec::new();
    for elemento in &suyos {
        match &elemento.item {
            // De un `impl Caja { ... }` solo se quitan los métodos que trae la chapuza.
            Item::Impl(bloque) if bloque.trait_.is_none() => {
                let tipo = nombre_de_tipo(&bloque.self_ty);
                for parte in &bloque.items {
                    let Some((nombre, sitio)) = parte_de_impl(parte) else {
                        continue;
                    };
                    if quitar.contains(&Clave::Metodo(tipo.clone(), nombre)) {
                        fuera.push(sitio);
                    }
                }
            }
            otro => {
                if claves(otro).iter().any(|c| quitar.contains(c)) {
                    fuera.push(elemento.sitio.clone());
                }
            }
        }
    }

    let mut mezcla = String::with_capacity(codigo.len() + chapuza.len());
    let mut posicion = 0;
    for sitio in fuera {
        mezcla.push_str(&codigo[posicion..sitio.start]);
        let hueco = codigo[sitio.clone()].chars();
        mezcla.extend(hueco.map(|c| if matches!(c, '\n' | '\r') { c } else { ' ' }));
        posicion = sitio.end;
    }
    mezcla.push_str(&codigo[posicion..]);
    if !mezcla.ends_with('\n') {
        mezcla.push('\n');
    }
    for elemento in &nuevos {
        match &elemento.item {
            Item::Use(u) => {
                for (ruta, nombre) in nombres_de_use(&u.tree) {
                    if nombre == "*" || !importados.contains(&nombre) {
                        mezcla.push_str(&format!("use {ruta};\n"));
                    }
                }
            }
            _ => {
                mezcla.push_str(chapuza[elemento.sitio.clone()].trim_end());
                mezcla.push('\n');
            }
        }
    }
    Ok(mezcla)
}

/// Un elemento del código (función, `struct`, `impl`...) y los bytes que ocupa, con los atributos y
/// comentarios `///` de delante y lo que haya hasta el siguiente.
struct Elemento {
    item: Item,
    sitio: Range<usize>,
}

/// Los elementos de un archivo. `syn` no dice dónde empieza cada uno sin su función de escribir
/// código, que aquí sobra: se apunta por dónde va la lectura antes de leerlo.
struct Elementos(Vec<Elemento>);

impl Parse for Elementos {
    fn parse(entrada: ParseStream) -> syn::Result<Elementos> {
        syn::Attribute::parse_inner(entrada)?;
        let mut elementos: Vec<Elemento> = Vec::new();
        while !entrada.is_empty() {
            let inicio = entrada.span().byte_range().start;
            if let Some(anterior) = elementos.last_mut() {
                anterior.sitio.end = inicio;
            }
            let item: Item = entrada.parse()?;
            // Al final del archivo ya no hay nada que leer: ese es el último sitio.
            let fin = entrada.span().byte_range().start.max(inicio);
            elementos.push(Elemento {
                item,
                sitio: inicio..fin,
            });
        }
        if let Some(ultimo) = elementos.last_mut() {
            ultimo.sitio.end = ultimo.sitio.end.max(fin_de(&ultimo.item));
        }
        Ok(Elementos(elementos))
    }
}

/// Dónde acaba el último elemento: `syn` no sabe cuánto mide el archivo.
fn fin_de(item: &Item) -> usize {
    let cierre = match item {
        Item::Fn(x) => x.block.brace_token.span.close(),
        Item::Impl(x) => x.brace_token.span.close(),
        Item::Trait(x) => x.brace_token.span.close(),
        Item::Enum(x) => x.brace_token.span.close(),
        Item::Struct(x) => match (&x.semi_token, &x.fields) {
            (Some(punto), _) => punto.span,
            (None, syn::Fields::Named(campos)) => campos.brace_token.span.close(),
            _ => return 0,
        },
        Item::Const(x) => x.semi_token.span,
        Item::Static(x) => x.semi_token.span,
        Item::Type(x) => x.semi_token.span,
        Item::Use(x) => x.semi_token.span,
        Item::Mod(x) => match (&x.content, &x.semi) {
            (Some((llaves, _)), _) => llaves.span.close(),
            (None, Some(punto)) => punto.span,
            (None, None) => return 0,
        },
        _ => return 0,
    };
    cierre.byte_range().end
}

/// Una función `#[test]` o un módulo `#[cfg(test)]`.
fn es_prueba(item: &Item) -> bool {
    match item {
        Item::Fn(x) => es_de_pruebas(&x.attrs),
        Item::Mod(x) => es_de_pruebas(&x.attrs),
        _ => false,
    }
}

/// Lo que identifica a un elemento: dos con la misma clave no caben en el mismo módulo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Clave {
    Nombre(String),
    /// Un método o constante de `impl Tipo { ... }`.
    Metodo(String, String),
    /// `impl Rasgo for Tipo`.
    Rasgo(String, String),
}

fn claves(item: &Item) -> Vec<Clave> {
    let nombre = match item {
        Item::Fn(x) => &x.sig.ident,
        Item::Struct(x) => &x.ident,
        Item::Enum(x) => &x.ident,
        Item::Trait(x) => &x.ident,
        Item::Type(x) => &x.ident,
        Item::Const(x) => &x.ident,
        Item::Static(x) => &x.ident,
        Item::Mod(x) => &x.ident,
        Item::Impl(x) => {
            let tipo = nombre_de_tipo(&x.self_ty);
            return match &x.trait_ {
                Some((rasgo, _)) => vec![Clave::Rasgo(nombre_de_ruta(rasgo), tipo)],
                None => x
                    .items
                    .iter()
                    .filter_map(parte_de_impl)
                    .map(|(nombre, _)| Clave::Metodo(tipo.clone(), nombre))
                    .collect(),
            };
        }
        _ => return Vec::new(),
    };
    vec![Clave::Nombre(nombre.to_string())]
}

/// El nombre de un método o constante y los bytes que ocupa, con sus atributos.
fn parte_de_impl(parte: &ImplItem) -> Option<(String, Range<usize>)> {
    let (atributos, visible, palabra, nombre, fin) = match parte {
        ImplItem::Fn(f) => {
            let firma = &f.sig;
            let palabra = [
                firma.constness.as_ref().map(|c| c.span),
                firma.asyncness.as_ref().map(|a| a.span),
                Some(firma.fn_token.span),
            ];
            let palabra = palabra.into_iter().flatten().next()?;
            let fin = f.block.brace_token.span.close();
            (&f.attrs, &f.vis, palabra, &firma.ident, fin)
        }
        ImplItem::Const(c) => (
            &c.attrs,
            &c.vis,
            c.const_token.span,
            &c.ident,
            c.semi_token.span,
        ),
        _ => return None,
    };
    let primero = atributos.first().map(|a| a.pound_token.span);
    let visible = match visible {
        Visibility::Public(p) => Some(p.span),
        Visibility::Restricted(r) => Some(r.pub_token.span),
        Visibility::Inherited => None,
    };
    let inicio = primero.or(visible).unwrap_or(palabra).byte_range().start;
    Some((nombre.to_string(), inicio..fin.byte_range().end))
}

/// `&'a mut std::vec::Vec<Pista>` → `&Vec<Pista>`: lo justo para reconocer el mismo tipo escrito de
/// dos maneras.
fn nombre_de_tipo(tipo: &Type) -> String {
    match tipo {
        Type::Path(t) => nombre_de_ruta(&t.path),
        Type::Reference(t) => format!("&{}", nombre_de_tipo(&t.elem)),
        Type::Slice(t) => format!("[{}]", nombre_de_tipo(&t.elem)),
        Type::Array(t) => format!("[{}; _]", nombre_de_tipo(&t.elem)),
        Type::Tuple(t) => {
            let partes: Vec<String> = t.elems.iter().map(nombre_de_tipo).collect();
            format!("({})", partes.join(", "))
        }
        Type::Paren(t) => nombre_de_tipo(&t.elem),
        Type::Group(t) => nombre_de_tipo(&t.elem),
        _ => "_".into(),
    }
}

/// El último tramo de una ruta, con sus tipos: `std::convert::From<io::Error>` → `From<Error>`.
fn nombre_de_ruta(ruta: &syn::Path) -> String {
    let Some(ultimo) = ruta.segments.last() else {
        return String::new();
    };
    let nombre = ultimo.ident.to_string();
    let syn::PathArguments::AngleBracketed(argumentos) = &ultimo.arguments else {
        return nombre;
    };
    let tipos: Vec<String> = argumentos
        .args
        .iter()
        .filter_map(|a| match a {
            syn::GenericArgument::Type(t) => Some(nombre_de_tipo(t)),
            _ => None,
        })
        .collect();
    match tipos.is_empty() {
        true => nombre,
        false => format!("{nombre}<{}>", tipos.join(", ")),
    }
}

/// Lo que importa un `use`, uno a uno: la ruta completa (con su `as`) y el nombre con el que queda.
fn nombres_de_use(arbol: &UseTree) -> Vec<(String, String)> {
    fn recorrer(arbol: &UseTree, delante: &str, lista: &mut Vec<(String, String)>) {
        let con = |nombre: &str| match delante.is_empty() {
            true => nombre.to_string(),
            false => format!("{delante}::{nombre}"),
        };
        // `use std::fmt::{self}` importa `std::fmt`.
        let hoja = |nombre: &str| match nombre {
            "self" => delante.to_string(),
            _ => con(nombre),
        };
        let ultimo = |ruta: &str| ruta.rsplit("::").next().unwrap_or_default().to_string();
        match arbol {
            UseTree::Path(p) => recorrer(&p.tree, &con(&p.ident.to_string()), lista),
            UseTree::Name(n) => {
                let ruta = hoja(&n.ident.to_string());
                let nombre = ultimo(&ruta);
                lista.push((ruta, nombre));
            }
            UseTree::Rename(r) => {
                let ruta = hoja(&r.ident.to_string());
                let nombre = r.rename.to_string();
                lista.push((format!("{ruta} as {nombre}"), nombre));
            }
            UseTree::Glob(_) => lista.push((con("*"), "*".into())),
            UseTree::Group(g) => g.items.iter().for_each(|a| recorrer(a, delante, lista)),
        }
    }
    let mut lista = Vec::new();
    recorrer(arbol, "", &mut lista);
    lista
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const CODIGO: &str = r##"use std::fmt;

/// Una pista.
#[derive(Debug)]
enum Pista { Bien, Mal }

impl fmt::Display for Pista {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "#") }
}

struct Caja { codigo: Vec<u8> }

impl Caja {
    fn nueva() -> Caja { Caja { codigo: vec![1] } }
    /// Prueba un código.
    pub fn probar(&self) -> bool {
        self.codigo.len() == 1
    }
    fn mirar(&self) {}
}

#[cfg(test)]
mod tests { }
"##;

    #[test]
    fn quita_lo_que_trae_la_chapuza_y_no_mueve_ninguna_linea() {
        let chapuza = "use std::fmt::{self, Display};\n\
                       impl Display for Pista {\n    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, \"?\") }\n}\n\
                       impl Caja {\n    pub fn probar(&self) -> bool { false }\n}\n";
        let mezcla = sustituir(CODIGO, chapuza).unwrap();
        assert!(syn::parse_str::<syn::File>(&mezcla).is_ok(), "{mezcla}");
        assert!(!mezcla.contains("\"#\"") && mezcla.contains("\"?\""));
        assert!(!mezcla.contains("self.codigo.len()") && !mezcla.contains("Prueba un código"));
        // `use std::fmt` ya estaba; solo falta `Display`.
        assert_eq!(mezcla.matches("use std::fmt;").count(), 1);
        assert!(mezcla.contains("use std::fmt::Display;\n"));
        let linea = |texto: &str, que: &str| texto.lines().position(|l| l.contains(que));
        for que in ["enum Pista", "fn nueva", "fn mirar", "mod tests"] {
            assert_eq!(linea(&mezcla, que), linea(CODIGO, que), "{que}");
        }
    }

    #[test]
    fn el_ultimo_elemento_tambien_se_quita_entero() {
        let codigo = "fn a() {}\n\n/// La b.\nfn b() -> u8 {\n    1\n}\n// fin\n";
        let mezcla = sustituir(codigo, "fn b() -> u8 { 2 }").unwrap();
        assert_eq!(mezcla.matches("fn b()").count(), 1);
        assert!(mezcla.contains("// fin") && mezcla.contains("{ 2 }"));
    }

    #[test]
    fn dice_en_que_archivo_va_la_chapuza() {
        assert!(comparte_elementos(
            CODIGO,
            "impl Caja { fn mirar(&self) {} }"
        ));
        assert!(!comparte_elementos(CODIGO, "fn otra() {}"));
        assert!(!comparte_elementos("fn a( {", "fn a() {}"));
        assert!(sustituir("fn a( {", "fn a() {}").is_err());
    }
}
