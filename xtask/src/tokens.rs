//! `cargo xtask tokens`: los colores y medidas del juego desde una sola fuente (plan 6.5.8).
//!
//! `app/src/lib/tema/tokens.toml` declara cada token con su valor de día y de noche, las variantes
//! (esmaltes, daltonismo, contraste alto, movimiento) y la lista de parejas de texto y fondo que
//! tienen que contrastar. Este módulo:
//!
//! 1. lee y valida el TOML ([`leer`]);
//! 2. mide cada pareja con la fórmula de las WCAG 2.x ([`medir_contrastes`]) y comprueba que llega
//!    al mínimo de su tipo y, si el canon declara una cifra, que coincide con la medida;
//! 3. mide lo que se parecen entre sí los colores que significan cosas distintas
//!    ([`medir_distancias`]), también como los ve quien tiene daltonismo (módulo [`vision`]);
//! 4. genera `tokens.css` ([`generar_css`]) con un solo mecanismo (canon K105): cada color se
//!    escribe una vez con `light-dark(día, noche)` y el atributo `data-tema` solo fuerza
//!    `color-scheme`. Sin atributo manda el sistema, así que «Como el sistema» funciona incluso
//!    antes de que cargue el JavaScript.
//!
//! Todo es puro (texto que entra, texto que sale) para poder probarlo sin tocar el disco; la orden
//! que lee y escribe archivos vive en `main.rs`.
//!
//! **Rust que se ve aquí:** el `match` de [`Tipo::minimo`] no lleva `_`. Una clase nueva de pareja
//! no compila hasta que se dice cuánto contraste pide (parada 8).

use std::collections::HashSet;
use std::fmt::Write as _;

use serde::Deserialize;

pub mod vision;
pub use vision::Vision;

// ---------------------------------------------------------------------------------------------
// El formato de tokens.toml
// ---------------------------------------------------------------------------------------------

/// El archivo entero. Los `Vec` conservan el orden del TOML, que es el orden del CSS generado:
/// así el CSS se lee en el mismo orden que la fuente.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tokens {
    /// Grupos de tokens de `:root` («Color base», «Semánticos», «Movimiento»...).
    pub grupo: Vec<Grupo>,
    /// Bloques que sustituyen algunos tokens cuando la página tiene un atributo.
    #[serde(default)]
    pub variante: Vec<Variante>,
    /// Parejas de texto (o elemento) y fondo que deben contrastar.
    #[serde(default)]
    pub contraste: Vec<Contraste>,
    /// Colores que significan cosas distintas y no se pueden parecer.
    #[serde(default)]
    pub distancia: Vec<Distancia>,
}

/// Unos tokens que van juntos en el CSS, debajo de su título.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grupo {
    /// Sale como comentario en el CSS.
    pub titulo: String,
    pub tokens: Vec<Token>,
}

/// Un token. O tiene `dia` y `noche` (un color que cambia con la luz), o tiene `valor` (igual con
/// cualquier luz: un color fijo, una medida, una duración o `var(--otro)`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Token {
    pub nombre: String,
    pub dia: Option<String>,
    pub noche: Option<String>,
    pub valor: Option<String>,
    /// Sale como comentario al final de la línea del CSS.
    pub nota: Option<String>,
}

/// Los tokens que cambian cuando la página lleva un atributo.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variante {
    /// Nombre con el que la citan las parejas de contraste (`variante = "contraste-alto"`).
    pub nombre: String,
    /// Selector CSS del bloque, por ejemplo `:root[data-contraste="alto"]`.
    pub selector: String,
    pub nota: Option<String>,
    pub tokens: Vec<Token>,
}

/// Qué mínimo de las WCAG 2.x pide una pareja.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tipo {
    /// Texto normal: 4,5:1 (criterio 1.4.3, AA).
    Texto,
    /// Texto grande (24 px, o 18,66 px en negrita): 3:1.
    TextoGrande,
    /// Bordes, iconos, anillo de foco y otras piezas de la interfaz: 3:1 (criterio 1.4.11).
    Interfaz,
}

impl Tipo {
    /// Lo que pide la norma: 4.5 quiere decir 4,5:1.
    pub fn minimo(self) -> f64 {
        match self {
            Tipo::Texto => 4.5,
            Tipo::TextoGrande | Tipo::Interfaz => 3.0,
        }
    }

    fn rotulo(self) -> &'static str {
        match self {
            Tipo::Texto => "texto",
            Tipo::TextoGrande => "texto grande",
            Tipo::Interfaz => "interfaz",
        }
    }
}

/// Una cifra para cada modo. Sirve para las cifras de contraste que declara el canon.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PorModo {
    pub dia: Option<f64>,
    pub noche: Option<f64>,
}

/// Dos tokens que van uno encima del otro, y cuánto tienen que contrastar.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contraste {
    /// El token que va delante: el texto, el borde, el anillo de foco...
    pub texto: String,
    /// El token que va detrás.
    pub fondo: String,
    pub tipo: Tipo,
    /// Un mínimo más exigente que el del tipo (el canon pide 7:1 al texto principal, d.16).
    pub minimo: Option<f64>,
    /// Medir con los tokens de esta variante (si no, con los de `:root`).
    pub variante: Option<String>,
    /// Lo que dice el canon (d.13). Si no coincide con lo medido, la orden falla: o el canon o el
    /// TOML están mal copiados.
    pub canon: Option<PorModo>,
    pub nota: Option<String>,
}

impl Contraste {
    /// El suyo, si lo tiene; si no, el de su tipo.
    pub fn minimo(&self) -> f64 {
        self.minimo.unwrap_or(self.tipo.minimo())
    }
}

/// Unos colores que tienen que verse distintos. O lleva `entre` (cada uno con todos los demás de la
/// lista) o lleva `de` y `a` (cada uno de los primeros con cada uno de los segundos).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Distancia {
    #[serde(default)]
    pub entre: Vec<String>,
    #[serde(default)]
    pub de: Vec<String>,
    #[serde(default)]
    pub a: Vec<String>,
    /// Con qué ojos se miden.
    pub vision: Vec<Vision>,
    /// Lo menos que se pueden parecer, en CIEDE2000: 0 es el mismo color y 100, blanco y negro.
    pub minimo: f64,
    /// Medir con los tokens de esta variante (si no, con los de `:root`).
    pub variante: Option<String>,
    pub nota: Option<String>,
}

impl Distancia {
    /// Las parejas que hay que medir.
    pub fn parejas(&self) -> Vec<(&str, &str)> {
        let entre = self.entre.iter().enumerate().flat_map(|(i, uno)| {
            let demas = self.entre[i + 1..].iter();
            demas.map(move |otro| (uno.as_str(), otro.as_str()))
        });
        let de_a = self
            .de
            .iter()
            .flat_map(|uno| self.a.iter().map(move |otro| (uno.as_str(), otro.as_str())));
        entre.chain(de_a).collect()
    }
}

// ---------------------------------------------------------------------------------------------
// Colores y la fórmula de contraste de las WCAG 2.x
// ---------------------------------------------------------------------------------------------

/// Un color sRGB opaco, de 0 a 255 por canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Lee `#RRGGBB`. Solo ese formato: los tokens de color se escriben siempre así, para que se
    /// puedan medir y buscar con el mismo texto que el canon.
    pub fn desde_hex(texto: &str) -> Option<Rgb> {
        let cifras = texto.strip_prefix('#')?;
        if cifras.len() != 6 || !cifras.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let canal = |i: usize| u8::from_str_radix(&cifras[i..i + 2], 16).ok();
        Some(Rgb(canal(0)?, canal(2)?, canal(4)?))
    }

    /// Como se escribe en CSS: `#RRGGBB`.
    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }

    /// La luz de cada canal, de 0 a 1: los valores de un `#hex` no son proporcionales a ella.
    pub fn lineal(self) -> [f64; 3] {
        [self.0, self.1, self.2].map(|canal| {
            let c = f64::from(canal) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    }
}

/// Luminancia relativa de las WCAG 2.x: cuánta luz emite el color, de 0 (negro) a 1 (blanco).
///
/// Primero se deshace la curva gamma de sRGB (los valores de un `#hex` no son proporcionales a la
/// luz) y después se suman los canales con el peso que tienen para el ojo: el verde pesa mucho más
/// que el azul. El umbral 0,04045 es el de la norma sRGB; las WCAG citan 0,03928, que da el mismo
/// resultado con colores de 8 bits.
pub fn luminancia(color: Rgb) -> f64 {
    let [r, g, b] = color.lineal();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Contraste de las WCAG 2.x entre dos colores: de 1:1 (iguales) a 21:1 (negro y blanco). No
/// importa el orden: siempre se divide el más claro entre el más oscuro.
pub fn contraste(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminancia(a), luminancia(b));
    let (claro, oscuro) = if la >= lb { (la, lb) } else { (lb, la) };
    (claro + 0.05) / (oscuro + 0.05)
}

// ---------------------------------------------------------------------------------------------
// Lectura y validación
// ---------------------------------------------------------------------------------------------

/// Día o noche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Noche,
    Dia,
}

impl Modo {
    pub const LOS_DOS: [Modo; 2] = [Modo::Noche, Modo::Dia];

    pub fn nombre(self) -> &'static str {
        match self {
            Modo::Noche => "noche",
            Modo::Dia => "día",
        }
    }
}

/// Lee `tokens.toml` y comprueba que tiene sentido antes de medir nada. Devuelve todos los
/// problemas a la vez, cada uno en una línea, para arreglarlos de una pasada.
pub fn leer(texto: &str) -> Result<Tokens, String> {
    let tokens: Tokens =
        toml::from_str(texto).map_err(|e| format!("tokens.toml no se entiende: {e}"))?;
    let mut problemas = Vec::new();

    // Los nombres de :root, sin repetir.
    let mut nombres = HashSet::new();
    for token in tokens.grupo.iter().flat_map(|g| &g.tokens) {
        if !nombres.insert(token.nombre.as_str()) {
            problemas.push(format!(
                "el token «{}» está declarado dos veces",
                token.nombre
            ));
        }
        validar_token(token, &mut problemas);
    }

    let mut variantes = HashSet::new();
    for variante in &tokens.variante {
        if !variantes.insert(variante.nombre.as_str()) {
            problemas.push(format!(
                "la variante «{}» está declarada dos veces",
                variante.nombre
            ));
        }
        for token in &variante.tokens {
            // Una variante solo sustituye: si el token no existe en :root, seguramente el nombre
            // está mal escrito y la sustitución no haría nada.
            if !nombres.contains(token.nombre.as_str()) {
                problemas.push(format!(
                    "la variante «{}» cambia «{}», que no existe en ningún grupo",
                    variante.nombre, token.nombre
                ));
            }
            validar_token(token, &mut problemas);
        }
    }

    // Las referencias `var(--x)` apuntan a tokens que existen.
    let todos = tokens
        .grupo
        .iter()
        .flat_map(|g| &g.tokens)
        .chain(tokens.variante.iter().flat_map(|v| &v.tokens));
    for token in todos {
        for valor in [&token.valor, &token.dia, &token.noche]
            .into_iter()
            .flatten()
        {
            for referido in referencias(valor) {
                if !nombres.contains(referido) {
                    problemas.push(format!(
                        "«{}» usa var(--{referido}), que no existe",
                        token.nombre
                    ));
                }
            }
        }
    }

    for pareja in &tokens.contraste {
        if let Some(variante) = &pareja.variante
            && !variantes.contains(variante.as_str())
        {
            problemas.push(format!(
                "la pareja «{}» sobre «{}» cita la variante «{variante}», que no existe",
                pareja.texto, pareja.fondo
            ));
        }
        for nombre in [&pareja.texto, &pareja.fondo] {
            if !nombres.contains(nombre.as_str()) {
                problemas.push(format!(
                    "la pareja «{}» sobre «{}» usa «{nombre}», que no existe",
                    pareja.texto, pareja.fondo
                ));
            }
        }
    }

    for (i, distancia) in tokens.distancia.iter().enumerate() {
        let cual = format!("la distancia {}", i + 1);
        if let Some(variante) = &distancia.variante
            && !variantes.contains(variante.as_str())
        {
            problemas.push(format!(
                "{cual} cita la variante «{variante}», que no existe"
            ));
        }
        for nombre in [&distancia.entre, &distancia.de, &distancia.a]
            .into_iter()
            .flatten()
        {
            if !nombres.contains(nombre.as_str()) {
                problemas.push(format!("{cual} usa «{nombre}», que no existe"));
            }
        }
        if distancia.parejas().is_empty() || distancia.vision.is_empty() {
            problemas.push(format!(
                "{cual} no mide nada: necesita `vision` y, o dos o más en `entre`, o `de` y `a`"
            ));
        }
        if distancia.de.is_empty() != distancia.a.is_empty() {
            problemas.push(format!("{cual} necesita `de` y `a`, los dos"));
        }
    }
    problemas.extend(problemas_de_la_sintaxis(&tokens));

    if problemas.is_empty() {
        Ok(tokens)
    } else {
        Err(problemas.join("\n"))
    }
}

/// El código no usa los colores que significan algo en otra parte (canon K87): lo que sea del
/// resaltado va en el color del texto, menos los comentarios, que llevan el gris de lápiz.
fn problemas_de_la_sintaxis(tokens: &Tokens) -> Vec<String> {
    let del_codigo = tokens
        .grupo
        .iter()
        .flat_map(|g| &g.tokens)
        .filter(|t| t.nombre.starts_with("codigo-") && t.nombre != "codigo-comentario");
    del_codigo
        .filter(|t| t.valor.as_deref() != Some("var(--texto)"))
        .map(|t| {
            format!(
                "«{}» da color al código: solo puede ser var(--texto) (canon K87)",
                t.nombre
            )
        })
        .collect()
}

fn validar_token(token: &Token, problemas: &mut Vec<String>) {
    let nombre_valido = !token.nombre.is_empty()
        && token
            .nombre
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !nombre_valido {
        problemas.push(format!(
            "«{}» no vale como nombre: solo minúsculas sin tilde, cifras y guiones",
            token.nombre
        ));
    }
    match (&token.dia, &token.noche, &token.valor) {
        (Some(dia), Some(noche), None) => {
            for (modo, valor) in [("dia", dia), ("noche", noche)] {
                if valor.starts_with('#') && Rgb::desde_hex(valor).is_none() {
                    problemas.push(format!(
                        "«{}»: {modo} = \"{valor}\" no es un color #RRGGBB",
                        token.nombre
                    ));
                }
            }
        }
        (None, None, Some(valor)) => {
            if valor.starts_with('#') && Rgb::desde_hex(valor).is_none() {
                problemas.push(format!(
                    "«{}»: valor = \"{valor}\" no es un color #RRGGBB",
                    token.nombre
                ));
            }
        }
        _ => problemas.push(format!(
            "«{}» necesita `dia` y `noche`, o solo `valor`",
            token.nombre
        )),
    }
}

/// Los nombres que aparecen como `var(--nombre)` en un valor.
fn referencias(valor: &str) -> Vec<&str> {
    let mut encontrados = Vec::new();
    let mut resto = valor;
    while let Some(inicio) = resto.find("var(--") {
        let tras = &resto[inicio + 6..];
        let fin = tras
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(tras.len());
        encontrados.push(&tras[..fin]);
        resto = &tras[fin..];
    }
    encontrados
}

// ---------------------------------------------------------------------------------------------
// Medir los contrastes
// ---------------------------------------------------------------------------------------------

/// El resultado de medir una pareja en un modo.
#[derive(Debug, Clone)]
pub struct Medida {
    pub texto: String,
    pub fondo: String,
    pub variante: Option<String>,
    pub tipo: Tipo,
    pub modo: Modo,
    pub color_texto: Rgb,
    pub color_fondo: Rgb,
    pub contraste: f64,
    pub minimo: f64,
    pub canon: Option<f64>,
}

impl Medida {
    pub fn cumple_minimo(&self) -> bool {
        // Se compara con la cifra redondeada a dos decimales, que es como se publica: 4,499 no
        // llega a 4,5 en ninguna herramienta, y tampoco aquí.
        redondear(self.contraste) >= self.minimo
    }

    /// Si el canon declara una cifra, ¿coincide con la medida? Se admite una centésima de
    /// diferencia por el redondeo.
    pub fn coincide_con_canon(&self) -> bool {
        self.canon
            .is_none_or(|declarado| (redondear(self.contraste) - declarado).abs() <= 0.011)
    }

    /// Cómo se cita la pareja en los mensajes: «texto-tenue sobre esmalte (contraste-alto, día)».
    pub fn describir(&self) -> String {
        let variante = self
            .variante
            .as_deref()
            .map(|v| format!("{v}, "))
            .unwrap_or_default();
        format!(
            "{} sobre {} ({variante}{})",
            self.texto,
            self.fondo,
            self.modo.nombre()
        )
    }
}

fn redondear(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// Escribe una cifra con coma decimal, como en el resto de documentos: 4,87.
pub fn con_coma(x: f64) -> String {
    format!("{:.2}", redondear(x)).replace('.', ",")
}

/// El color que tiene un token en un modo, con las sustituciones de una variante si se pide.
///
/// Sigue las referencias `var(--x)` como haría el navegador. Las variantes y `:root` se aplican al
/// mismo elemento (`<html>`), así que una referencia dentro de una variante también ve los valores
/// de esa variante.
fn color_de(
    tokens: &Tokens,
    nombre: &str,
    variante: Option<&Variante>,
    modo: Modo,
    profundidad: u8,
) -> Result<Rgb, String> {
    if profundidad > 8 {
        return Err(format!(
            "«{nombre}»: demasiadas referencias seguidas (¿un ciclo?)"
        ));
    }
    let token = variante
        .and_then(|v| v.tokens.iter().find(|t| t.nombre == nombre))
        .or_else(|| {
            tokens
                .grupo
                .iter()
                .flat_map(|g| &g.tokens)
                .find(|t| t.nombre == nombre)
        })
        .ok_or_else(|| format!("el token «{nombre}» no existe"))?;
    let valor = match (modo, &token.dia, &token.noche, &token.valor) {
        (Modo::Dia, Some(dia), _, _) => dia,
        (Modo::Noche, _, Some(noche), _) => noche,
        (_, _, _, Some(valor)) => valor,
        _ => return Err(format!("«{nombre}» no tiene valor para {}", modo.nombre())),
    };
    let valor = valor.trim();
    if let Some(color) = Rgb::desde_hex(valor) {
        return Ok(color);
    }
    if let Some(referido) = valor
        .strip_prefix("var(--")
        .and_then(|r| r.strip_suffix(')'))
    {
        return color_de(tokens, referido, variante, modo, profundidad + 1);
    }
    Err(format!(
        "«{nombre}» vale «{valor}» de {}: no es un color #RRGGBB y no se puede medir",
        modo.nombre()
    ))
}

/// Mide todas las parejas en los dos modos. Falla solo si una pareja no se puede medir (un token
/// que no es un color); si se puede medir pero no llega al mínimo, eso lo dice [`errores`].
pub fn medir_contrastes(tokens: &Tokens) -> Result<Vec<Medida>, String> {
    let mut medidas = Vec::new();
    for pareja in &tokens.contraste {
        let variante = pareja
            .variante
            .as_ref()
            .and_then(|n| tokens.variante.iter().find(|v| &v.nombre == n));
        for modo in Modo::LOS_DOS {
            let color_texto = color_de(tokens, &pareja.texto, variante, modo, 0)?;
            let color_fondo = color_de(tokens, &pareja.fondo, variante, modo, 0)?;
            let canon = pareja.canon.and_then(|c| match modo {
                Modo::Dia => c.dia,
                Modo::Noche => c.noche,
            });
            medidas.push(Medida {
                texto: pareja.texto.clone(),
                fondo: pareja.fondo.clone(),
                variante: pareja.variante.clone(),
                tipo: pareja.tipo,
                modo,
                color_texto,
                color_fondo,
                contraste: contraste(color_texto, color_fondo),
                minimo: pareja.minimo(),
                canon,
            });
        }
    }
    Ok(medidas)
}

/// Lo que se parecen dos colores en un modo, vistos con unos ojos.
#[derive(Debug, Clone)]
pub struct Parecido {
    pub uno: String,
    pub otro: String,
    pub variante: Option<String>,
    pub modo: Modo,
    pub vision: Vision,
    pub colores: [Rgb; 2],
    pub distancia: f64,
    pub minimo: f64,
}

impl Parecido {
    /// ¿Se distinguen lo bastante?
    pub fn cumple(&self) -> bool {
        self.distancia >= self.minimo
    }
}

/// Mide todas las distancias declaradas, de noche y de día. Como los contrastes, solo falla si
/// algo no se puede medir; lo que no llega a su mínimo lo dice [`errores_de_distancia`].
pub fn medir_distancias(tokens: &Tokens) -> Result<Vec<Parecido>, String> {
    let mut medidas = Vec::new();
    for declarada in &tokens.distancia {
        let variante = declarada
            .variante
            .as_ref()
            .and_then(|n| tokens.variante.iter().find(|v| &v.nombre == n));
        for (uno, otro) in declarada.parejas() {
            for modo in Modo::LOS_DOS {
                let colores = [
                    color_de(tokens, uno, variante, modo, 0)?,
                    color_de(tokens, otro, variante, modo, 0)?,
                ];
                medidas.extend(declarada.vision.iter().map(|&vision| Parecido {
                    uno: uno.to_string(),
                    otro: otro.to_string(),
                    variante: declarada.variante.clone(),
                    modo,
                    vision,
                    colores,
                    distancia: vision::distancia(colores[0], colores[1], vision),
                    minimo: declarada.minimo,
                }));
            }
        }
    }
    Ok(medidas)
}

/// Los mensajes de las distancias que se quedan cortas. Vacío si todo está bien.
pub fn errores_de_distancia(medidas: &[Parecido]) -> Vec<String> {
    medidas
        .iter()
        .filter(|m| !m.cumple())
        .map(|m| {
            let variante = m.variante.as_deref().map(|v| format!("{v}, "));
            format!(
                "{} y {} ({}{}, {}): {} y {} se parecen demasiado, {} de distancia y hacen falta {}. Cambia el tono de uno, o lo claro que es",
                m.uno,
                m.otro,
                variante.unwrap_or_default(),
                m.modo.nombre(),
                m.vision.nombre(),
                m.colores[0].hex(),
                m.colores[1].hex(),
                con_coma(m.distancia),
                con_coma(m.minimo),
            )
        })
        .collect()
}

/// Los mensajes de error de las parejas que no cumplen. Vacío si todo está bien.
pub fn errores(medidas: &[Medida]) -> Vec<String> {
    let mut errores = Vec::new();
    for m in medidas {
        if !m.cumple_minimo() {
            errores.push(format!(
                "{}: {} con {} da {}:1 y necesita al menos {}:1 ({}). Busca el tono más cercano que llegue y decídelo con la dirección creativa (canon d.13)",
                m.describir(),
                m.color_texto.hex(),
                m.color_fondo.hex(),
                con_coma(m.contraste),
                con_coma(m.minimo),
                m.tipo.rotulo(),
            ));
        }
        if !m.coincide_con_canon() {
            errores.push(format!(
                "{}: el canon declara {}:1, pero {} con {} da {}:1. Corrige la cifra o el color para que digan lo mismo",
                m.describir(),
                con_coma(m.canon.unwrap_or_default()),
                m.color_texto.hex(),
                m.color_fondo.hex(),
                con_coma(m.contraste),
            ));
        }
    }
    errores
}

/// Una tabla en Markdown con todas las medidas, para la consola y para el resumen de la CI.
pub fn tabla(medidas: &[Medida]) -> String {
    let mut salida = String::from(
        "| Pareja | Variante | Modo | Colores | Contraste | Mínimo | Canon | ¿Cumple? |\n|---|---|---|---|---|---|---|---|\n",
    );
    for m in medidas {
        let _ = writeln!(
            salida,
            "| `{}` sobre `{}` | {} | {} | {} / {} | {}:1 | {}:1 ({}) | {} | {} |",
            m.texto,
            m.fondo,
            m.variante.as_deref().unwrap_or("de serie"),
            m.modo.nombre(),
            m.color_texto.hex(),
            m.color_fondo.hex(),
            con_coma(m.contraste),
            con_coma(m.minimo),
            m.tipo.rotulo(),
            m.canon.map(con_coma).unwrap_or_default(),
            if m.cumple_minimo() && m.coincide_con_canon() {
                "Sí"
            } else {
                "**No**"
            },
        );
    }
    salida
}

// ---------------------------------------------------------------------------------------------
// Generar tokens.css
// ---------------------------------------------------------------------------------------------

/// El valor CSS de un token: `light-dark(día, noche)` si cambia con la luz, o el valor tal cual.
///
/// Ojo con el orden: `light-dark()` recibe primero el valor claro (día) y después el oscuro
/// (noche). Si los dos son iguales no hace falta la función.
fn valor_css(token: &Token) -> String {
    match (&token.dia, &token.noche, &token.valor) {
        (Some(dia), Some(noche), _) if dia == noche => dia.clone(),
        (Some(dia), Some(noche), _) => format!("light-dark({dia}, {noche})"),
        (_, _, Some(valor)) => valor.clone(),
        _ => String::new(),
    }
}

fn escribir_tokens(css: &mut String, lista: &[Token]) {
    for token in lista {
        let _ = write!(css, "\t--{}: {};", token.nombre, valor_css(token));
        if let Some(nota) = &token.nota {
            let _ = write!(css, " /* {nota} */");
        }
        css.push('\n');
    }
}

/// Genera el CSS completo. El mismo TOML da siempre el mismo texto, byte a byte: la CI lo
/// regenera y lo compara con el que está en el repositorio.
pub fn generar_css(tokens: &Tokens, medidas: &[Medida]) -> String {
    let mut css = String::new();
    css.push_str(
        "/*\n * Tokens del tema «Esmalte y pan de oro» (canon d.13; plan 6.5.8).\n *\n \
         * GENERADO por `cargo xtask tokens` desde `tokens.toml`. No lo edites a mano: cambia el TOML\n \
         * y vuelve a ejecutar la orden. La CI falla si este archivo no está al día.\n *\n \
         * Un solo mecanismo (canon K105): cada color se escribe una vez con light-dark(día, noche).\n \
         * Sin atributo en <html> manda el sistema; data-tema=\"noche|dia\" solo fuerza color-scheme.\n */\n\n",
    );

    css.push_str(":root {\n\t/* Sin atributo, manda el modo claro u oscuro del sistema. */\n\tcolor-scheme: light dark;\n");
    for grupo in &tokens.grupo {
        let _ = writeln!(css, "\n\t/* {} */", grupo.titulo);
        escribir_tokens(&mut css, &grupo.tokens);
    }
    css.push_str("}\n\n");
    css.push_str("/* El ajuste «Modo de color» fuerza un modo (canon K51). */\n");
    css.push_str(":root[data-tema='noche'] {\n\tcolor-scheme: dark;\n}\n");
    css.push_str(":root[data-tema='dia'] {\n\tcolor-scheme: light;\n}\n");

    for variante in &tokens.variante {
        css.push('\n');
        if let Some(nota) = &variante.nota {
            let _ = writeln!(css, "/* {nota} */");
        }
        let _ = writeln!(css, "{} {{", variante.selector);
        escribir_tokens(&mut css, &variante.tokens);
        css.push_str("}\n");
    }

    if !medidas.is_empty() {
        css.push_str("\n/*\n * Contrastes comprobados (WCAG 2.x), noche y día:\n");
        for pareja in medidas.chunks(2) {
            let variante = pareja[0]
                .variante
                .as_deref()
                .map(|v| format!(" [{v}]"))
                .unwrap_or_default();
            let cifras: Vec<String> = pareja
                .iter()
                .map(|m| format!("{} {}", m.modo.nombre(), con_coma(m.contraste)))
                .collect();
            let _ = writeln!(
                css,
                " * - {} sobre {}{variante}: {} (mínimo {})",
                pareja[0].texto,
                pareja[0].fondo,
                cifras.join(", "),
                con_coma(pareja[0].minimo),
            );
        }
        css.push_str(" */\n");
    }
    css
}

/// Compara dos textos sin fijarse en los finales de línea: en Windows, Git puede haber sacado el
/// archivo con `\r\n` aunque en el repositorio esté con `\n`.
pub fn mismo_texto(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}
