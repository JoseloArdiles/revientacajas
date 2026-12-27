//! `coleccion.json`: las insignias, los cosméticos (sistemas §6 y §8) y el glosario.
//!
//! Va en un archivo aparte porque no hace falta para jugar la primera rueda. Hasta que se carga no se
//! entrega ninguna insignia; en cuanto llega, se entregan las que ya tocaban.
//!
//! Qué hay que hacer para ganar una insignia es un dato, no código: cada [`Condicion`] dice qué
//! [`Medida`] se mira y hasta dónde. Así se añade una insignia sin tocar el núcleo.
//!
//! **Rust que se ve aquí:** lo que puede faltar es un `Option`. Un cosmético sin `precio` no cuesta
//! 0 monedas: no está a la venta, y quien lo usa tiene que decidir qué hace en ese caso (parada 8).

// `Deserialize`: estas listas de nombres también se leen de los TOML del contenido.
use serde::{Deserialize, Serialize};

use super::indice::Parada;

/// Todo lo que se puede coleccionar.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Coleccionables {
    pub version: u32,
    pub logros: Vec<Logro>,
    pub cosmeticos: Vec<Cosmetico>,
    /// Lo que abren las etiquetas de equipaje, por orden alfabético.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub glosario: Vec<Termino>,
}
json::campos! { Coleccionables { version, logros, cosmeticos; glosario } }

/// Un término del glosario. En los textos se cita como `[[mover]]` o `[[mover|entregar la llave]]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Termino {
    /// Lo que va entre corchetes: `"mover"`.
    pub id: String,
    /// Como se lee: `"monticulo"` es «montículo».
    pub termino: String,
    /// En inglés. No se enseña si el ajuste «Mostrar términos en inglés» está apagado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    /// Lo que es en Ferrán: «entregar la llave».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metafora: Option<String>,
    /// En Markdown en línea.
    pub definicion: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub libro: Option<String>,
    /// Dónde aparece por primera vez.
    pub parada: Parada,
}
json::campos! { Termino { id, termino, original, metafora, definicion, libro, parada } }

/// El identificador de una insignia: `"primer_clac"`. En el código se llaman «logros» y en la
/// pantalla, «insignias».
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct LogroId(pub String);
json::envoltura!(LogroId);

/// El identificador de un cosmético: `"esmalte_cobalto"`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(transparent)]
pub struct CosmeticoId(pub String);
json::envoltura!(CosmeticoId);

/// Una insignia: lo que pide y lo que da.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Logro {
    pub id: LogroId,
    pub nombre: String,
    pub descripcion: String,
    /// La frase de Herrumbre que se lee en su ficha al conseguirla.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ambiente: Option<String>,
    pub categoria: CategoriaLogro,
    pub metal: Metal,
    /// «Insignia secreta: sigue jugando».
    #[serde(skip_serializing_if = "es_falso")]
    pub oculto: bool,
    /// En la web no se puede conseguir: no cuenta en el total.
    #[serde(skip_serializing_if = "es_falso")]
    pub solo_escritorio: bool,
    /// Solo existe con el contrarreloj encendido.
    #[serde(skip_serializing_if = "es_falso")]
    pub del_contrarreloj: bool,
    /// El título que da, para llevarlo bajo el alias.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub titulo: Option<String>,
    /// Los cosméticos que da.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recompensas: Vec<CosmeticoId>,
    /// Lo que hay que cumplir, todo a la vez.
    pub condiciones: Vec<Condicion>,
}
json::campos! {
    Logro {
        id, nombre, descripcion, ambiente, categoria, metal, titulo, condiciones; oculto,
        solo_escritorio, del_contrarreloj, recompensas
    }
}

fn es_falso(valor: &bool) -> bool {
    !*valor
}

/// El apartado en el que sale en la pantalla de las insignias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum CategoriaLogro {
    Distritos,
    Habitos,
    Maestria,
    Perseverancia,
    Exploracion,
    Curiosidad,
    Secretos,
    Coleccionismo,
}
json::nombres! {
    CategoriaLogro {
        Distritos, Habitos, Maestria, Perseverancia, Exploracion, Curiosidad, Secretos,
        Coleccionismo
    }
}

/// De menos a más valioso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Metal {
    Hierro,
    Laton,
    Plata,
    PanDeOro,
}
json::nombres! { Metal { Hierro, Laton, Plata, PanDeOro } }

/// Una condición: una medida de la partida y hasta dónde tiene que llegar.
///
/// ```toml
/// condiciones = [{ de = "ruedas_alineadas", al_menos = 100 }]
/// condiciones = [{ de = "pestillos", con = "5", al_menos = 1 }]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Condicion {
    pub de: Medida,
    /// De qué se mide, en las medidas que lo necesitan: una parada, un color, una escena...
    #[serde(skip_serializing_if = "Option::is_none")]
    pub con: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub al_menos: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub como_mucho: Option<u32>,
}
json::campos! { Condicion { de, con, al_menos, como_mucho } }

/// Lo que se puede medir de una partida. Hay tres clases:
///
/// - **cuentas**, que solo suben;
/// - **listas** de cosas distintas: se mide cuántas hay o, con `con`, si está una (1) o no (0);
/// - **estados**, que se calculan en el momento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Medida {
    // Cuentas.
    RuedasAlineadas,
    RuedasTrasFalloConFicha,
    RuedasConChuleta,
    FichasLeidas,
    MensajesOriginalesLeidos,
    ArreglosConHelpSinPistas,
    PasosAtras,
    Hipercorrecciones,
    NoLoSeYLuegoBien,
    PorquesAcertados,
    DistractoresExplorados,
    OtrosArreglosVistos,
    ClasificacionesCompilarEjecutarBien,
    MalentendidosCorregidos,
    DesastresPalancaArreglados,
    PruebasPropiasPasadas,
    LlavesConsolidadasAlgunaVez,
    LlavesDesoxidadas,
    RepasosTerminados,
    GolpesDelDia,
    CajasAbiertas,
    CajasSinPistas,
    CajasConAlarmaGeneral,
    CajasConMarchaBaja,
    CajasDelDistritoLimpias,
    CajasDelDistritoEscritas,
    PestillosSinAlarmas,
    RefuerzosAprovechados,
    AccesosAprobados,
    PuestasAlDiaLargas,
    AvisosLeidos,
    ToquesFerroSeguidos,
    RondasDelSereno,
    RondasDelSerenoRedondas,
    NochesClasicas,
    LeyendasClasicas,
    ImpostoresDescubiertos,
    RubricasDeOro,
    // Listas.
    CodigosOriginales,
    GuionesCompletos,
    LaminasCuaderno,
    LibroSecciones,
    GlosarioTerminos,
    CuadernoApuntesLeidos,
    PlanesVistos,
    PlanesSinChuleta,
    PanicosVistos,
    RuedasNoneSinUnwrap,
    ModosColorConCaja,
    FuncionesNucleoVistas,
    ExplicacionesLargas,
    EtapasEjecutadas,
    EtapasConEncargo,
    Encargos,
    EscenasVistas,
    PistasGiro,
    Exploraciones,
    // Estados.
    /// Los pestillos retirados, o el de la parada `con`. El prólogo también vale: con `"0"`.
    Pestillos,
    LlavesTalladas,
    LlavesPulidasAlgunaVez,
    LlavesOxidadas,
    /// Las que nunca se han pulido, de las paradas `con` (`"1-4"`) o de un capítulo (`"C06"`).
    LlavesSinPulir,
    LlavesSinTallar,
    /// Paradas con todas sus llaves pulidas alguna vez.
    ArosCompletos,
    /// De las últimas 40 respuestas marcadas «Lo sé», cuántas estaban bien.
    LoSeAcertados,
    CamaraAbierta,
    FinalEscrito,
    PistasGiroAntesDelFinal,
    SeccionesDelLibroSinAbrir,
    TerminosSinAbrir,
    CajasSinEscribir,
    /// Los cosméticos que se tienen de la categoría `con`.
    Cosmeticos,
    /// Los que se llevan puestos de la categoría `con` y no son los de serie.
    CosmeticosPuestos,
    Sellos,
    Logros,
    /// Las que quedan por conseguir sin contar las secretas ni esta misma.
    LogrosQueFaltan,
}
json::nombres! {
    Medida {
        RuedasAlineadas, RuedasTrasFalloConFicha, RuedasConChuleta, FichasLeidas,
        MensajesOriginalesLeidos, ArreglosConHelpSinPistas, PasosAtras, Hipercorrecciones,
        NoLoSeYLuegoBien, PorquesAcertados, DistractoresExplorados, OtrosArreglosVistos,
        ClasificacionesCompilarEjecutarBien, MalentendidosCorregidos, DesastresPalancaArreglados,
        PruebasPropiasPasadas, LlavesConsolidadasAlgunaVez, LlavesDesoxidadas, RepasosTerminados,
        GolpesDelDia, CajasAbiertas, CajasSinPistas, CajasConAlarmaGeneral, CajasConMarchaBaja,
        CajasDelDistritoLimpias, CajasDelDistritoEscritas, PestillosSinAlarmas,
        RefuerzosAprovechados, AccesosAprobados, PuestasAlDiaLargas, AvisosLeidos,
        ToquesFerroSeguidos, RondasDelSereno, RondasDelSerenoRedondas, NochesClasicas,
        LeyendasClasicas, ImpostoresDescubiertos, RubricasDeOro, CodigosOriginales,
        GuionesCompletos, LaminasCuaderno, LibroSecciones, GlosarioTerminos, CuadernoApuntesLeidos,
        PlanesVistos, PlanesSinChuleta, PanicosVistos, RuedasNoneSinUnwrap, ModosColorConCaja,
        FuncionesNucleoVistas, ExplicacionesLargas, EtapasEjecutadas, EtapasConEncargo, Encargos,
        EscenasVistas, PistasGiro, Exploraciones, Pestillos, LlavesTalladas, LlavesPulidasAlgunaVez,
        LlavesOxidadas, LlavesSinPulir, LlavesSinTallar, ArosCompletos, LoSeAcertados,
        CamaraAbierta, FinalEscrito, PistasGiroAntesDelFinal, SeccionesDelLibroSinAbrir,
        TerminosSinAbrir, CajasSinEscribir, Cosmeticos, CosmeticosPuestos, Sellos, Logros,
        LogrosQueFaltan
    }
}

/// Un adorno. Se compra, se gana o viene de serie, y no cambia ninguna regla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Cosmetico {
    pub id: CosmeticoId,
    pub nombre: String,
    pub categoria: CategoriaCosmetico,
    /// Se tiene desde el principio.
    #[serde(skip_serializing_if = "es_falso")]
    pub de_serie: bool,
    /// Lo que cuesta en el mercado. Sin precio, no está a la venta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precio: Option<u32>,
    /// La parada a la que hay que llegar para que el Tuerto lo saque al mostrador.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desde: Option<Parada>,
    /// Se regala al llegar a este rango.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rango: Option<u8>,
}
json::campos! { Cosmetico { id, nombre, categoria, precio, desde, rango; de_serie } }

/// Qué se adorna con él. De casi todas se lleva puesto uno a la vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum CategoriaCosmetico {
    EsmalteDial,
    Placa,
    Marco,
    Panuelo,
    SonidoDial,
    /// Los accesorios de Ferro: se pueden llevar varios a la vez.
    Ferro,
    Terciopelo,
    EsmalteInterfaz,
    Portada,
    Anilla,
    /// Una mejora de la ciudad: se paga y se queda puesta.
    Obra,
    Trofeo,
}
json::nombres! {
    CategoriaCosmetico {
        EsmalteDial, Placa, Marco, Panuelo, SonidoDial, Ferro, Terciopelo, EsmalteInterfaz, Portada,
        Anilla, Obra, Trofeo
    }
}

impl CategoriaCosmetico {
    /// Como se escribe en el contenido.
    pub fn nombre(self) -> &'static str {
        match self {
            CategoriaCosmetico::EsmalteDial => "esmalte_dial",
            CategoriaCosmetico::Placa => "placa",
            CategoriaCosmetico::Marco => "marco",
            CategoriaCosmetico::Panuelo => "panuelo",
            CategoriaCosmetico::SonidoDial => "sonido_dial",
            CategoriaCosmetico::Ferro => "ferro",
            CategoriaCosmetico::Terciopelo => "terciopelo",
            CategoriaCosmetico::EsmalteInterfaz => "esmalte_interfaz",
            CategoriaCosmetico::Portada => "portada",
            CategoriaCosmetico::Anilla => "anilla",
            CategoriaCosmetico::Obra => "obra",
            CategoriaCosmetico::Trofeo => "trofeo",
        }
    }

    /// ¿Se pone y se quita?
    pub(crate) fn se_equipa(self) -> bool {
        !matches!(self, CategoriaCosmetico::Obra | CategoriaCosmetico::Trofeo)
    }
}

impl Coleccionables {
    pub fn logro(&self, id: &LogroId) -> Option<&Logro> {
        self.logros.iter().find(|l| l.id == *id)
    }

    pub fn cosmetico(&self, id: &CosmeticoId) -> Option<&Cosmetico> {
        self.cosmeticos.iter().find(|c| c.id == *id)
    }

    pub fn termino(&self, id: &str) -> Option<&Termino> {
        self.glosario.iter().find(|t| t.id == id)
    }
}
