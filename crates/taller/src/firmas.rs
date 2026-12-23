//! ¿Son las firmas que esperan las pruebas? (plan 6.10.4)
//!
//! Si quien juega cambia una firma (`mochila: String` en vez de `mochila: &mut String`), `rustc` se
//! queja en las líneas del arnés, que no se ven. En vez de enseñar un error en una línea que no
//! existe, el taller busca la función y compara las dos firmas.
//!
//! No hace falta `syn`: basta con separar el código en fichas y buscar `fn nombre (...) -> ...`.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use serde::{Deserialize, Serialize};

/// Una función que las pruebas no encuentran como esperan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct FirmaDistinta {
    /// La que pide el reto, tal como se enseña en «Lo que esperan las pruebas».
    pub esperada: String,
    /// La escrita. `None`: no hay ninguna función con ese nombre.
    pub escrita: Option<String>,
}

/// Una función leída de su firma.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Firma {
    nombre: String,
    /// Los tipos de los parámetros. Sus nombres dan igual.
    parametros: Vec<String>,
    devuelve: String,
    /// Como está escrita, en una línea.
    texto: String,
}

/// Compara las firmas que pide un reto con las del código. Solo las que empiezan por `fn` (con `pub`
/// o sin él) se comparan enteras; de lo demás (`enum Pista`, `struct Caja`) se mira que exista.
pub fn comparar(esperadas: &[String], codigo: &str) -> Vec<FirmaDistinta> {
    let escritas = leer(codigo);
    let nombres = tipos_declarados(codigo);
    let distintas = esperadas
        .iter()
        .filter_map(|esperada| {
            let mal = |escrita: Option<String>| FirmaDistinta {
                esperada: esperada.clone(),
                escrita,
            };
            let Some(pedida) = leer(esperada).into_iter().next() else {
                let tipo = tipos_declarados(esperada).into_iter().next()?;
                return (!nombres.contains(&tipo)).then(|| mal(None));
            };
            let mut con_su_nombre = escritas.iter().filter(|e| e.nombre == pedida.nombre);
            let igual =
                |e: &&Firma| e.parametros == pedida.parametros && e.devuelve == pedida.devuelve;
            // Puede haber dos con el mismo nombre en tipos distintos: basta con que una encaje.
            match con_su_nombre.clone().find(igual) {
                Some(_) => None,
                None => Some(mal(con_su_nombre.next().map(|e| e.texto.clone()))),
            }
        })
        .collect();
    proc_macro2::extra::invalidate_current_thread_spans();
    distintas
}

/// ¿Hay un `fn main` en la raíz del código?
pub fn trae_main(codigo: &str) -> bool {
    let fichas: Vec<TokenTree> = codigo
        .parse()
        .map(|t: TokenStream| t.into_iter().collect())
        .unwrap_or_default();
    let trae = fichas
        .windows(2)
        .any(|par| es_palabra(&par[0], "fn") && es_palabra(&par[1], "main"));
    proc_macro2::extra::invalidate_current_thread_spans();
    trae
}

fn es_palabra(ficha: &TokenTree, palabra: &str) -> bool {
    matches!(ficha, TokenTree::Ident(i) if i == palabra)
}

fn es_signo(ficha: Option<&TokenTree>, signo: char) -> bool {
    matches!(ficha, Some(TokenTree::Punct(p)) if p.as_char() == signo)
}

/// Todas las funciones del código, también las de dentro de un `impl` o de un módulo.
fn leer(codigo: &str) -> Vec<Firma> {
    fn recorrer(fichas: TokenStream, codigo: &str, firmas: &mut Vec<Firma>) {
        let fichas: Vec<TokenTree> = fichas.into_iter().collect();
        for (n, ficha) in fichas.iter().enumerate() {
            if let TokenTree::Group(grupo) = ficha
                && grupo.delimiter() == Delimiter::Brace
            {
                recorrer(grupo.stream(), codigo, firmas);
            }
            if es_palabra(ficha, "fn") {
                firmas.extend(una(&fichas[n..], codigo));
            }
        }
    }
    let mut firmas = Vec::new();
    if let Ok(fichas) = codigo.parse::<TokenStream>() {
        recorrer(fichas, codigo, &mut firmas);
    }
    firmas
}

/// Lee una firma. `fichas[0]` es `fn`.
fn una(fichas: &[TokenTree], codigo: &str) -> Option<Firma> {
    let TokenTree::Ident(nombre) = fichas.get(1)? else {
        return None;
    };
    // Entre el nombre y los paréntesis puede ir `<T: Display>`.
    let (en, parentesis) = fichas
        .iter()
        .enumerate()
        .skip(2)
        .find_map(|(n, f)| match f {
            TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => Some((n, g)),
            _ => None,
        })?;
    let mut fin = en + 1;
    let mut devuelve = Vec::new();
    if es_signo(fichas.get(fin), '-') && es_signo(fichas.get(fin + 1), '>') {
        fin += 2;
        while let Some(ficha) = fichas.get(fin) {
            let acaba = match ficha {
                TokenTree::Group(g) => g.delimiter() == Delimiter::Brace,
                TokenTree::Punct(p) => p.as_char() == ';',
                TokenTree::Ident(i) => i == "where",
                TokenTree::Literal(_) => false,
            };
            if acaba {
                break;
            }
            devuelve.push(ficha.clone());
            fin += 1;
        }
    }
    let bytes = fichas[0].span().byte_range().start..fichas[fin - 1].span().byte_range().end;
    let texto = codigo.get(bytes).unwrap_or_default();
    Some(Firma {
        nombre: nombre.to_string(),
        parametros: parametros(parentesis.stream()),
        devuelve: tipo(&devuelve),
        texto: texto.split_whitespace().collect::<Vec<_>>().join(" "),
    })
}

/// Los tipos de los parámetros: se separan por las comas que no están dentro de `<...>`.
fn parametros(fichas: TokenStream) -> Vec<String> {
    let fichas: Vec<TokenTree> = fichas.into_iter().collect();
    let mut lista = Vec::new();
    let mut angulos = 0;
    let mut desde = 0;
    for n in 0..=fichas.len() {
        let coma = es_signo(fichas.get(n), ',') && angulos == 0;
        if n == fichas.len() || coma {
            let uno = &fichas[desde..n];
            if !uno.is_empty() {
                // `mochila: &mut String` → `&mut String`. `&mut self` no lleva dos puntos.
                let dos_puntos = uno.iter().enumerate().position(|(i, f)| {
                    es_signo(Some(f), ':')
                        && !es_signo(uno.get(i + 1), ':')
                        && (i == 0 || !es_signo(uno.get(i - 1), ':'))
                });
                lista.push(tipo(&uno[dos_puntos.map_or(0, |i| i + 1)..]));
            }
            desde = n + 1;
        } else if es_signo(fichas.get(n), '<') {
            angulos += 1;
        } else if es_signo(fichas.get(n), '>') && (n == 0 || !es_signo(fichas.get(n - 1), '-')) {
            angulos -= 1;
        }
    }
    lista
}

/// Un tipo en una forma que se pueda comparar: sin espacios, sin tiempos de vida y sin la ruta de
/// delante (`std::collections::HashMap` es `HashMap`).
fn tipo(fichas: &[TokenTree]) -> String {
    let mut texto = String::new();
    let mut n = 0;
    while n < fichas.len() {
        match &fichas[n] {
            // `'a`: un signo `'` pegado a una palabra.
            TokenTree::Punct(p) if p.as_char() == '\'' => n += 1,
            TokenTree::Punct(p) => texto.push(p.as_char()),
            TokenTree::Ident(i) => {
                let ruta = es_signo(fichas.get(n + 1), ':') && es_signo(fichas.get(n + 2), ':');
                if ruta {
                    n += 2;
                } else {
                    // `mut String`, `dyn Error`: con su espacio.
                    if texto.ends_with(|c: char| c.is_alphanumeric()) {
                        texto.push(' ');
                    }
                    texto.push_str(&i.to_string());
                }
            }
            TokenTree::Group(g) => {
                let dentro: Vec<TokenTree> = g.stream().into_iter().collect();
                let (abre, cierra) = match g.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::None => ("", ""),
                };
                texto.push_str(&format!("{abre}{}{cierra}", tipo(&dentro)));
            }
            TokenTree::Literal(l) => texto.push_str(&l.to_string()),
        }
        n += 1;
    }
    texto
}

/// Los `struct`, `enum`, `trait` y `type` del código.
fn tipos_declarados(codigo: &str) -> Vec<String> {
    let Ok(fichas) = codigo.parse::<TokenStream>() else {
        return Vec::new();
    };
    let fichas: Vec<TokenTree> = fichas.into_iter().collect();
    fichas
        .windows(2)
        .filter(|par| {
            ["struct", "enum", "trait", "type"]
                .iter()
                .any(|p| es_palabra(&par[0], p))
        })
        .map(|par| par[1].to_string())
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn esperadas(lista: &[&str]) -> Vec<String> {
        lista.iter().map(|f| f.to_string()).collect()
    }

    #[test]
    fn los_nombres_de_los_parametros_y_las_rutas_dan_igual() {
        let pedidas = esperadas(&[
            "fn anadir(mochila: &mut String, cosa: &str)",
            "fn contar(precios: &HashMap<String, u32>) -> Option<usize>",
            "fn probar(&mut self, intento: &[u8]) -> Result<Vec<Pista>, ErrorCaja>",
            "enum Pista",
        ]);
        let codigo = "enum Pista { A }\n\
                      pub fn anadir<'a>(m: &'a mut String, _c: &str) { }\n\
                      fn contar(\n    p: &std::collections::HashMap<String, u32>,\n) -> Option<usize> { None }\n\
                      impl Caja { pub fn probar(&mut self, i: &[u8]) -> Result<Vec<Pista>, ErrorCaja> { todo!() } }\n";
        assert_eq!(comparar(&pedidas, codigo), []);
    }

    #[test]
    fn ensena_la_escrita_o_dice_que_falta() {
        let pedidas = esperadas(&[
            "fn anadir(mochila: &mut String, cosa: &str)",
            "fn cuantas(mochila: &String) -> usize",
            "struct Caja",
        ]);
        let codigo = "fn anadir(mochila: String,\n    cosa: &str) {}\nstruct Bolsa;\n";
        let distintas = comparar(&pedidas, codigo);
        let escritas: Vec<Option<&str>> = distintas.iter().map(|d| d.escrita.as_deref()).collect();
        assert_eq!(
            escritas,
            [Some("fn anadir(mochila: String, cosa: &str)"), None, None]
        );
    }

    #[test]
    fn un_main_dentro_de_un_modulo_no_cuenta() {
        assert!(trae_main("fn a() {}\nfn main() { a(); }"));
        assert!(!trae_main("mod x { fn main() {} }\nfn mainframe() {}"));
    }
}
