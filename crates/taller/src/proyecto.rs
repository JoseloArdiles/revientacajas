//! Medir el proyecto final para su rúbrica (plan 2.8 y canon K38).
//!
//! El taller **mide** y el núcleo **juzga**: de aquí salen números y síes o noes
//! ([`MedidasProyecto`]), y `nucleo::Rubrica` los convierte en metales.
//!
//! Casi todo se mide de verdad: se compila, se ejecuta y se mira. Hay dos cosas que solo se pueden
//! aproximar, y conviene saber cómo:
//!
//! - **Mensajes claros:** cada error lleva al menos tres palabras, o dos si enseña entre comillas lo que
//!   sobra («sobra 'a'»), no es un texto en inglés de la biblioteca estándar ni un valor pintado con
//!   `{:?}`, y no se dice lo mismo para todo.
//! - **Nombres claros:** ninguna función, tipo ni campo se llama con una o dos letras (`id` sí vale).

use std::collections::BTreeSet;

use nucleo::MedidasProyecto;
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use serde::Serialize;
use syn::{GenericArgument, ImplItem, Item, PathArguments, ReturnType, TraitItem, Type};

use crate::cerradura::{self, Atraco};
use crate::compilar::{Archivo, Fallo, Opciones, compilar_archivos};
use crate::ejecutar::{Ejecutor, FinPrograma};
use crate::informe::Diagnostico;
use crate::prefiltro;
use crate::propias::{self, es_de_pruebas, nombra};
use crate::retos::{self, Avance, ChapuzaProbada, Mesa, PropiaHecha, RetoTaller};

/// Desde esta línea, una función es larga. La misma cuenta que hace el núcleo.
const LINEAS_DE_MAS: usize = 30;
/// Palabras que tiene, como poco, un error que se explica.
const PALABRAS_DE_UN_ERROR: usize = 3;
/// Con ellas se enseña el carácter o el texto que ha fallado: entonces, con una palabra menos se entiende igual.
const COMILLAS: [char; 4] = ['\'', '"', '«', '`'];
/// Trozos de los errores de la biblioteca estándar y de un `{:?}`.
const NO_SE_EXPLICAN: [&str; 9] = [
    "invalid digit",
    "cannot parse",
    "number too",
    "called `",
    "os error",
    "failed to",
    "::",
    "{",
    "(\"",
];

/// Lo que se cuenta del proyecto.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformeProyecto {
    pub parado: bool,
    pub error: Option<String>,
    pub rechazo: Option<String>,
    pub compila: bool,
    pub diagnosticos: Vec<Diagnostico>,
    /// `None` si no compila: todavía no hay nada que medir.
    pub medidas: Option<MedidasProyecto>,
    /// Dónde está lo que se puede mejorar, en Markdown en línea.
    pub detalles: Vec<String>,
    pub atraco: Option<Atraco>,
    pub propias: Vec<PropiaHecha>,
    pub chapuzas: Vec<ChapuzaProbada>,
    /// Lo que hay que contarle al núcleo (`RegistrarTaller`), que contesta con la rúbrica.
    #[cfg_attr(feature = "ts", tsify(type = "ApunteTaller | null"))]
    pub apunte: Option<nucleo::InformeTaller>,
}

/// Mide el proyecto. `reto` es la fase 6: de él salen el nombre de la biblioteca y las chapuzas.
pub fn medir(mesa: &Mesa, reto: &RetoTaller, archivos: &[Archivo]) -> InformeProyecto {
    let mut informe = InformeProyecto::default();
    if let Err(rechazo) = prefiltro::revisar_archivos(archivos) {
        informe.rechazo = Some(rechazo);
        return informe;
    }
    match medirlo(mesa, reto, archivos, &mut informe) {
        Ok(medidas) => {
            informe.apunte = medidas
                .clone()
                .map(|medidas| nucleo::InformeTaller::Rubrica { medidas });
            informe.medidas = medidas;
            informe
        }
        Err(fallo) => InformeProyecto {
            parado: fallo == Fallo::Parado,
            error: (fallo != Fallo::Parado).then(|| fallo.to_string()),
            ..InformeProyecto::default()
        },
    }
}

fn medirlo(
    mesa: &Mesa,
    reto: &RetoTaller,
    archivos: &[Archivo],
    informe: &mut InformeProyecto,
) -> Result<Option<MedidasProyecto>, Fallo> {
    let opciones = Opciones {
        biblioteca: reto.biblioteca.clone(),
        testigo: mesa.testigo.clone(),
        ..Opciones::default()
    };
    let parar = || match mesa.testigo.parado() {
        true => Err(Fallo::Parado),
        false => Ok(()),
    };

    // 1. Compilar, pidiendo también los comentarios que faltan.
    (mesa.avisar)(Avance::Compilando);
    let pidiendo = Opciones {
        pedir_documentacion: true,
        ..opciones.clone()
    };
    let compilado = compilar_archivos(mesa.rustc, archivos, &pidiendo)?;
    let (sin_documentar, avisos): (Vec<Diagnostico>, Vec<Diagnostico>) = compilado
        .diagnosticos
        .into_iter()
        .partition(|d| d.codigo.as_deref() == Some("missing_docs"));
    informe.compila = compilado.compila;
    informe.diagnosticos = avisos;
    if !compilado.compila {
        return Ok(None);
    }
    for d in &sin_documentar {
        let que = d.mensaje.trim_start_matches("missing documentation for ");
        let que = match que.rsplit(' ').next().unwrap_or(que) {
            "crate" => "el archivo entero: empieza con `//!`",
            "module" => "un módulo",
            "struct" => "una `struct`",
            "enum" => "un `enum`",
            "variant" => "una variante",
            "field" => "un campo",
            "trait" => "un `trait`",
            "constant" => "una constante",
            "function" | "method" => "una función",
            _ => "algo público",
        };
        let falta = format!("Falta el comentario `///` de {que}");
        informe.detalles.push(en_su_sitio(d, &falta));
    }

    // 2. El gran golpe y lo que se teclea sin querer.
    let ejecutor = Ejecutor::nuevo()?.con_testigo(mesa.testigo.clone());
    let modulo = ejecutor.cargar(&compilado.wasm)?;
    let atraco = cerradura::atraco_de_prueba(&ejecutor, &modulo);
    parar()?;
    let mut sin_panicos = acaba_bien(&atraco.fin);
    for entrada in entradas_raras() {
        let ejecucion = ejecutor.ejecutar_programa(&modulo, &entrada, &[]);
        parar()?;
        if !acaba_bien(&ejecucion.fin) {
            sin_panicos = false;
            let linea = entrada.lines().next().unwrap_or_default();
            let linea: String = linea.chars().take(30).collect();
            informe.detalles.push(match &ejecucion.fin {
                FinPrograma::Panico { mensaje, .. } => {
                    format!("Con la entrada `{linea}` entra en pánico: «{mensaje}»")
                }
                _ => format!("Con la entrada `{linea}` no llega a terminar"),
            });
            break;
        }
    }
    let errores_claros = errores_claros(&atraco.respuestas);
    if let Err(que) = &errores_claros {
        informe.detalles.push(que.clone());
    }

    // 3. Las pruebas propias, con el código bueno y con las chapuzas.
    let suyas = propias::pasar(mesa.rustc, archivos, &opciones);
    if suyas.parado {
        return Err(Fallo::Parado);
    }
    if let Some(error) = &suyas.error {
        return Err(Fallo::Otro(error.clone()));
    }
    let limites = casos_limite(archivos, &suyas);
    if suyas.pasan() > 0 && suyas.todas_pasan() {
        let total = reto.chapuzas.len() as u16;
        for (n, chapuza) in reto.chapuzas.iter().enumerate() {
            let numero = n as u16 + 1;
            (mesa.avisar)(Avance::Chapuza { numero, total });
            let por = retos::descubrir(mesa.rustc, archivos, chapuza, &opciones)?;
            informe.chapuzas.push(ChapuzaProbada {
                nombre: chapuza.nombre.clone(),
                descubierta: por.is_some(),
                por,
            });
        }
    }

    // 4. Lo que se lee en el código, sin ejecutarlo.
    let leido = leer(archivos, reto.biblioteca.as_deref().unwrap_or("golpe"));
    informe.detalles.extend(leido.detalles);

    let hasta = |n: usize| n.min(usize::from(u16::MAX)) as u16;
    let medidas = MedidasProyecto {
        atraco_limpio: atraco.alarma.is_none() && acaba_bien(&atraco.fin),
        pruebas_propias: hasta(suyas.pasan()),
        prueba_vacio: limites.vacio,
        prueba_repetidos: limites.repetidos,
        prueba_tildes: limites.tildes,
        descubre_chapuzas: !informe.chapuzas.is_empty()
            && informe.chapuzas.iter().all(|c| c.descubierta),
        sin_panicos,
        errores_claros: errores_claros.is_ok(),
        display_de_errores: leido.display_de_errores,
        avisos: hasta(informe.diagnosticos.len()),
        funcion_mas_larga: hasta(leido.funcion_mas_larga),
        nombres_cortos: hasta(leido.nombres_cortos),
        sin_documentar: hasta(sin_documentar.len()),
        modulos_aparte: leido.modulos_aparte.min(usize::from(u8::MAX)) as u8,
        biblioteca: leido.biblioteca,
    };
    informe.propias = retos::contar_propias(&suyas);
    informe.atraco = Some(atraco);
    Ok(Some(medidas))
}

fn en_su_sitio(d: &Diagnostico, que: &str) -> String {
    match (&d.archivo, d.linea) {
        (Some(archivo), Some(linea)) => format!("{que} (`{archivo}`, línea {linea})"),
        _ => que.to_string(),
    }
}

/// Terminar con un código de error está bien: es la forma educada de decir que algo no se puede.
fn acaba_bien(fin: &FinPrograma) -> bool {
    matches!(fin, FinPrograma::Termina | FinPrograma::Codigo { .. })
}

/// Líneas que no siguen el protocolo. Lo que se conteste da igual, mientras no acabe en pánico.
fn entradas_raras() -> Vec<String> {
    vec![
        String::new(),
        "\n".into(),
        "482\n".into(),
        "482 123 456\n".into(),
        "hola\n".into(),
        "ñandú 🦤🦤🦤\n".into(),
        " 482   123 \n\t\n".into(),
        format!("482 {}\n", "9".repeat(400)),
        "99999999999999999999999 1\n".into(),
        "482 123".into(),
    ]
}

/// ¿Se entienden los errores de la cerradura? `Err` dice qué falla.
fn errores_claros(respuestas: &[String]) -> Result<(), String> {
    let motivos: BTreeSet<&str> = respuestas
        .iter()
        .filter_map(|r| r.strip_prefix("ERROR"))
        .map(str::trim)
        .collect();
    let explica = |motivo: &&&str| {
        let ensena = usize::from(motivo.contains(COMILLAS));
        let palabras = motivo.split_whitespace().count();
        palabras + ensena >= PALABRAS_DE_UN_ERROR
            && !NO_SE_EXPLICAN.iter().any(|t| motivo.contains(t))
    };
    if motivos.is_empty() {
        return Err("La cerradura no contesta con ningún `ERROR`".into());
    }
    if let Some(malo) = motivos.iter().find(|m| !explica(m)) {
        return Err(format!("El error «{malo}» no explica qué ha pasado"));
    }
    if motivos.len() < 2 {
        return Err("Todos los errores dicen lo mismo, y no todos son lo mismo".into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Los casos límite de las pruebas
// ---------------------------------------------------------------------------------------------

/// Qué casos raros miran las pruebas que pasan.
#[derive(Debug, Default, PartialEq, Eq)]
struct Limites {
    vacio: bool,
    repetidos: bool,
    tildes: bool,
}

fn casos_limite(archivos: &[Archivo], suyas: &propias::InformePropias) -> Limites {
    let mut limites = Limites::default();
    for archivo in archivos {
        let pasan: Vec<&str> = suyas
            .pruebas
            .iter()
            .filter(|(p, r)| r.pasa() && p.archivo == archivo.ruta)
            .filter_map(|(p, _)| p.nombre.rsplit("::").next())
            .collect();
        if let Ok(fichas) = archivo.codigo.parse::<TokenStream>() {
            mirar_funciones(fichas, &pasan, &mut limites);
        }
        proc_macro2::extra::invalidate_current_thread_spans();
    }
    limites
}

/// Busca `fn nombre ... { cuerpo }` para cada nombre de la lista y mira su cuerpo.
fn mirar_funciones(fichas: TokenStream, nombres: &[&str], limites: &mut Limites) {
    let mut es_prueba = false;
    let mut anterior_fn = false;
    for ficha in fichas {
        match ficha {
            TokenTree::Ident(palabra) => {
                let palabra = palabra.to_string();
                if anterior_fn {
                    es_prueba = nombres.contains(&palabra.as_str());
                }
                anterior_fn = palabra == "fn";
            }
            TokenTree::Group(grupo) if grupo.delimiter() == Delimiter::Brace => {
                match std::mem::take(&mut es_prueba) {
                    true => mirar_cuerpo(grupo.stream(), limites),
                    false => mirar_funciones(grupo.stream(), nombres, limites),
                }
                anterior_fn = false;
            }
            _ => anterior_fn = false,
        }
    }
}

/// Los datos con los que se prueba: textos, listas y cifras. Los mensajes no cuentan: una tilde en
/// `assert!(x, "aquí falla")` no prueba nada.
fn mirar_cuerpo(fichas: TokenStream, limites: &mut Limites) {
    let fichas: Vec<TokenTree> = fichas.into_iter().collect();
    // Lo último que se ha leído: `Vec`, `new`, `assert_eq`...
    let mut palabras: [String; 2] = Default::default();
    for (n, ficha) in fichas.iter().enumerate() {
        match ficha {
            TokenTree::Ident(palabra) => {
                palabras.rotate_left(1);
                palabras[1] = palabra.to_string();
                let nuevo =
                    palabras[1] == "new" && ["Vec", "String"].contains(&palabras[0].as_str());
                limites.vacio |= nuevo;
            }
            TokenTree::Literal(literal) => {
                if let Some(texto) = texto_de(&literal.to_string()) {
                    limites.vacio |= texto.trim().is_empty();
                    limites.tildes |= texto.chars().any(|c| c.is_alphabetic() && !c.is_ascii());
                    limites.repetidos |= texto.split_whitespace().any(cifras_repetidas);
                }
            }
            TokenTree::Group(grupo) => {
                let es_macro = matches!(
                    n.checked_sub(1).and_then(|a| fichas.get(a)),
                    Some(TokenTree::Punct(p)) if p.as_char() == '!'
                );
                let con_datos = match (es_macro, palabras[1].as_str()) {
                    (true, "assert") => 1,
                    (true, "assert_eq" | "assert_ne") => 2,
                    (true, "println" | "eprintln" | "print" | "panic" | "todo" | "unreachable") => {
                        0
                    }
                    (false, "expect") => 0,
                    _ => usize::MAX,
                };
                let dentro = primeros(grupo.stream(), con_datos);
                if grupo.delimiter() == Delimiter::Bracket {
                    limites.vacio |= dentro.is_empty();
                    limites.repetidos |= numeros_repetidos(&dentro);
                }
                mirar_cuerpo(dentro, limites);
            }
            TokenTree::Punct(_) => {}
        }
    }
}

/// Los primeros `cuantos` argumentos, separados por comas.
fn primeros(fichas: TokenStream, cuantos: usize) -> TokenStream {
    let mut comas = 0;
    let es_coma = |f: &TokenTree| matches!(f, TokenTree::Punct(p) if p.as_char() == ',');
    fichas
        .into_iter()
        .take_while(|f| {
            comas += usize::from(es_coma(f));
            comas < cuantos
        })
        .collect()
}

/// El texto de un literal `"..."`. `None` si es otra cosa.
fn texto_de(literal: &str) -> Option<String> {
    syn::parse_str::<syn::LitStr>(literal)
        .ok()
        .map(|t| t.value())
}

/// `"4482"`: una combinación en la que se repite alguna cifra.
fn cifras_repetidas(palabra: &str) -> bool {
    let distintas: BTreeSet<char> = palabra.chars().collect();
    palabra.len() > 1
        && palabra.chars().all(|c| c.is_ascii_digit())
        && distintas.len() < palabra.len()
}

/// `[1, 1, 2]`: una lista de cifras en la que se repite alguna.
fn numeros_repetidos(dentro: &TokenStream) -> bool {
    let mut vistos = BTreeSet::new();
    let numeros = dentro.clone().into_iter().filter_map(|f| match f {
        TokenTree::Literal(l) => Some(l.to_string()),
        _ => None,
    });
    numeros
        .filter(|n| n.starts_with(|c: char| c.is_ascii_digit()))
        .any(|n| !vistos.insert(n))
}

// ---------------------------------------------------------------------------------------------
// Lo que se lee en el código
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Leido {
    funcion_mas_larga: usize,
    nombres_cortos: usize,
    display_de_errores: bool,
    modulos_aparte: usize,
    biblioteca: bool,
    detalles: Vec<String>,
    /// Los tipos `E` de cada `Result<_, E>` y los que implementan `Error`.
    de_error: BTreeSet<String>,
    con_display: BTreeSet<String>,
}

fn leer(archivos: &[Archivo], biblioteca: &str) -> Leido {
    let mut leido = Leido::default();
    let mut declarados = BTreeSet::new();
    let mut la_usa = false;
    for archivo in archivos {
        if let Ok(arbol) = syn::parse_file(&archivo.codigo) {
            leido.elementos(&arbol.items, &archivo.ruta);
            if ["src/main.rs", "src/lib.rs"].contains(&archivo.ruta.as_str()) {
                declarados.extend(arbol.items.iter().filter_map(|item| match item {
                    Item::Mod(m) if m.content.is_none() => Some(m.ident.to_string()),
                    _ => None,
                }));
            }
        }
        if archivo.ruta != "src/lib.rs" {
            la_usa |= archivo.codigo.parse().is_ok_and(|f| nombra(f, biblioteca));
        }
        proc_macro2::extra::invalidate_current_thread_spans();
    }
    let aparte = archivos.iter().filter_map(Archivo::modulo);
    leido.modulos_aparte = aparte.filter(|m| declarados.contains(*m)).count();
    leido.biblioteca = la_usa && archivos.iter().any(|a| a.ruta == "src/lib.rs");
    leido.display_de_errores = !leido.de_error.is_disjoint(&leido.con_display);
    leido
}

impl Leido {
    fn elementos(&mut self, items: &[Item], ruta: &str) {
        for item in items {
            match item {
                Item::Fn(f) if !es_de_pruebas(&f.attrs) => {
                    self.nombre(&f.sig.ident, ruta);
                    self.funcion(&f.sig, &f.block, ruta);
                }
                Item::Mod(m) if !es_de_pruebas(&m.attrs) => {
                    self.nombre(&m.ident, ruta);
                    if let Some((_, dentro)) = &m.content {
                        self.elementos(dentro, ruta);
                    }
                }
                Item::Struct(s) => {
                    self.nombre(&s.ident, ruta);
                    self.campos(&s.fields, ruta);
                }
                Item::Enum(e) => {
                    self.nombre(&e.ident, ruta);
                    for variante in &e.variants {
                        self.nombre(&variante.ident, ruta);
                        self.campos(&variante.fields, ruta);
                    }
                }
                Item::Const(c) => self.nombre(&c.ident, ruta),
                Item::Static(s) => self.nombre(&s.ident, ruta),
                Item::Type(t) => self.nombre(&t.ident, ruta),
                Item::Trait(t) => {
                    self.nombre(&t.ident, ruta);
                    for dentro in &t.items {
                        if let TraitItem::Fn(f) = dentro {
                            self.nombre(&f.sig.ident, ruta);
                            self.devuelve(&f.sig.output);
                        }
                    }
                }
                Item::Impl(bloque) => {
                    let rasgo = bloque.trait_.as_ref().and_then(|(r, _)| r.segments.last());
                    if let (Some(rasgo), Some(tipo)) = (rasgo, nombre_del_tipo(&bloque.self_ty)) {
                        match rasgo.ident.to_string().as_str() {
                            "Display" => drop(self.con_display.insert(tipo)),
                            "Error" => drop(self.de_error.insert(tipo)),
                            _ => {}
                        }
                    }
                    for dentro in &bloque.items {
                        if let ImplItem::Fn(f) = dentro {
                            // El nombre de un método de un `trait` no lo elige quien lo implementa.
                            if rasgo.is_none() {
                                self.nombre(&f.sig.ident, ruta);
                            }
                            self.funcion(&f.sig, &f.block, ruta);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn campos(&mut self, campos: &syn::Fields, ruta: &str) {
        for nombre in campos.iter().filter_map(|c| c.ident.as_ref()) {
            self.nombre(nombre, ruta);
        }
    }

    fn nombre(&mut self, nombre: &syn::Ident, ruta: &str) {
        let texto = nombre.to_string();
        if texto.trim_start_matches('_').chars().count() < 3 && texto != "id" {
            let linea = nombre.span().start().line;
            self.nombres_cortos += 1;
            self.detalles.push(format!(
                "`{texto}` es un nombre muy corto: no dice para qué sirve (`{ruta}`, línea {linea})"
            ));
        }
    }

    fn funcion(&mut self, firma: &syn::Signature, cuerpo: &syn::Block, ruta: &str) {
        self.devuelve(&firma.output);
        let primera = firma.fn_token.span.start().line;
        let ultima = cuerpo.brace_token.span.close().end().line;
        let lineas = ultima.saturating_sub(primera) + 1;
        self.funcion_mas_larga = self.funcion_mas_larga.max(lineas);
        if lineas >= LINEAS_DE_MAS {
            self.detalles.push(format!(
                "`{}` ocupa {lineas} líneas: se puede partir en varias (`{ruta}`, línea {primera})",
                firma.ident
            ));
        }
    }

    /// El `E` de `-> Result<T, E>`.
    fn devuelve(&mut self, salida: &ReturnType) {
        let ReturnType::Type(_, tipo) = salida else {
            return;
        };
        let Type::Path(ruta) = tipo.as_ref() else {
            return;
        };
        let Some(ultimo) = ruta.path.segments.last().filter(|s| s.ident == "Result") else {
            return;
        };
        if let PathArguments::AngleBracketed(argumentos) = &ultimo.arguments
            && let Some(GenericArgument::Type(error)) = argumentos.args.iter().nth(1)
        {
            self.de_error.extend(nombre_del_tipo(error));
        }
    }
}

fn nombre_del_tipo(tipo: &Type) -> Option<String> {
    match tipo {
        Type::Path(ruta) => ruta.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn limites_de(cuerpo: &str) -> Limites {
        let mut limites = Limites::default();
        let codigo = format!("mod tests {{ fn prueba() {{ {cuerpo} }} fn otra() {{ f(\"\"); }} }}");
        mirar_funciones(codigo.parse().unwrap(), &["prueba"], &mut limites);
        limites
    }

    #[test]
    fn los_casos_limite_se_leen_en_los_datos_y_no_en_los_mensajes() {
        let nada = Limites::default();
        assert_eq!(
            limites_de("assert_eq!(f(\"482\"), 3, \"aquí está vacía\");"),
            nada
        );
        assert_eq!(
            limites_de("f(\"482\").expect(\"no debería fallar\");"),
            nada
        );
        for vacio in [
            "f(\"\")",
            "f(&[])",
            "f(&Vec::new())",
            "assert!(f(vec![], &[1, 2]))",
        ] {
            let limites = limites_de(vacio);
            assert!(limites.vacio && !limites.repetidos, "{vacio}");
        }
        for repetidos in ["f(\"4482 12\")", "assert_eq!(f(&[1, 1, 2]), 3)"] {
            let limites = limites_de(repetidos);
            assert!(limites.repetidos && !limites.vacio, "{repetidos}");
        }
        assert!(limites_de("assert!(f(\"ñu\").is_err());").tildes);
    }

    #[test]
    fn un_error_claro_se_explica_y_no_vale_el_mismo_para_todo() {
        let claros = |motivos: &[&str]| {
            let respuestas: Vec<String> = motivos.iter().map(|m| format!("ERROR {m}")).collect();
            errores_claros(&respuestas)
        };
        assert!(claros(&["faltan 2 cifras", "«a» no es una cifra"]).is_ok());
        assert!(claros(&["son 3 y hay 0", "sobra 'a'", "se repite 4"]).is_ok());
        assert!(claros(&["faltan 2 cifras"]).is_err());
        assert!(claros(&["faltan 2 cifras", "algo falla"]).is_err());
        assert!(claros(&["faltan 2 cifras", "'a'"]).is_err());
        assert!(claros(&["faltan 2 cifras", "mal"]).is_err());
        assert!(claros(&["faltan 2 cifras", "invalid digit found in string"]).is_err());
        assert!(claros(&["faltan 2 cifras", "NoEsCifra { letra: 'a' }"]).is_err());
        assert!(claros(&[]).is_err());
    }

    #[test]
    fn lee_funciones_largas_nombres_cortos_y_errores_con_display() {
        let larga = format!("fn larga() {{\n{}}}\n", "    hacer();\n".repeat(29));
        let codigo = format!(
            "mod pistas;\nuse golpe::Caja;\n{larga}\
             struct Q {{ n: u8, id: u8 }}\n\
             fn leer() -> Result<u8, ErrorCaja> {{ Ok(1) }}\n\
             impl std::fmt::Display for ErrorCaja {{ fn fmt(&self) {{}} }}\n\
             #[cfg(test)]\nmod ts {{ fn a() {{}} }}\n"
        );
        let archivos = [
            Archivo::new("src/main.rs", codigo),
            Archivo::new("src/lib.rs", ""),
            Archivo::new("src/pistas.rs", "pub fn hacer() {}\n"),
            Archivo::new("src/suelto.rs", ""),
        ];
        let leido = leer(&archivos, "golpe");
        assert_eq!(leido.funcion_mas_larga, 31);
        assert_eq!(leido.nombres_cortos, 2, "{:?}", leido.detalles);
        assert_eq!(leido.modulos_aparte, 1);
        assert!(leido.display_de_errores && leido.biblioteca);
        assert!(!leer(&archivos, "banco").biblioteca);
    }
}
