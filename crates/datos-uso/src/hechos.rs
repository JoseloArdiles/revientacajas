//! Los 17 hechos (catálogo de 6.11.6). El principal es H04 `rueda`, el que calibra los retos.
//!
//! Cada estructura lleva `deny_unknown_fields`: un campo inventado hace fallar la lectura del lote.
//!
//! **La caja puede faltar.** El catálogo pide siempre un `caja`, pero un repaso o una prueba de acceso
//! no son ninguna caja: allí no hay ninguna que decir, y dónde se está lo dice el `contexto` del H03
//! `caja_empieza` anterior.
//!
//! **Una lámina es su guion** (`G05-mover-string`). El catálogo le daba además un número (`L05`), que es
//! del temario: en el contenido no está, así que el juego no lo sabe.

use crate::ids::*;
use crate::valores::*;
use serde::{Deserialize, Serialize};

/// H01 `inicio`: al empezar la sesión (va en el primer lote).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Inicio {
    pub pantalla: Pantalla,
    pub dificultad: Dificultad,
    pub ajuste_automatico: bool,
    pub ofrecer_pista: OfrecerPista,
    pub preguntar_seguridad: bool,
    pub porques: Porques,
    pub prologo_terminado: bool,
    pub distritos_terminados: TramoDistritos,
    pub antiguedad: Antiguedad,
    pub ausencia: Ausencia,
    pub noches: Noches,
}

/// H02 `plan_del_jefe`: al salir del plan de una parada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct PlanVisto {
    pub parada: Parada,
    pub pantallas_vistas: Acotado<0, 50>,
    pub pantallas_total: Acotado<0, 50>,
    pub micro_acertadas: Acotado<0, 50>,
    pub micro_total: Acotado<0, 50>,
    /// Las dos preguntas finales, sin la chuleta delante.
    pub sin_chuleta_acertadas: Acotado<0, 2>,
    pub saltado: bool,
    /// Segundos, redondeados a 5, tope 1800.
    pub tiempo_s: Redondeado<5, 1800>,
}

/// H03 `caja_empieza`: al pulsar «Empezar la caja» o al empezar un repaso, una prueba de acceso...
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct CajaEmpieza {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caja: Option<IdCaja>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspecto: Option<Aspecto>,
    pub contexto: Contexto,
    pub repetida: bool,
}

/// H04 `rueda`: cada rueda respondida o con «No lo sé todavía». El que calibra los retos.
///
/// El catálogo llama `tipo` al tipo de reto, pero `tipo` ya es la etiqueta del hecho: aquí es
/// `tipo_reto` (ver el informe de S12, «Lo que el plan tiene que ajustar»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Rueda {
    pub reto: IdReto,
    pub revision: Acotado<1, 999>,
    pub tipo_reto: TipoReto,
    pub nivel: Nivel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caja: Option<IdCaja>,
    pub posicion: Acotado<1, 50>,
    pub total: Acotado<1, 50>,
    pub intercalada: bool,
    pub vez: Acotado<1, 9>,
    pub vuelve: bool,
    pub visto_hace: VistoHace,
    pub resultado: ResultadoRueda,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eleccion: Option<Eleccion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub malentendido: Option<IdMalentendido>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub porque: Option<ResultadoPorque>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seguridad: Option<Seguridad>,
    pub pista: Acotado<0, 3>,
    pub estetoscopio_gratis: bool,
    pub silenciador: bool,
    pub lamina_antes: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modo_respuesta: Option<ModoRespuesta>,
    /// Segundos, redondeados a 5, tope 900.
    pub tiempo_s: Redondeado<5, 900>,
    pub tanteo: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leitner: Option<Acotado<0, 5>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intervalo: Option<Intervalo>,
}

/// H05 `explicacion`: al cerrar el resultado de una rueda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Explicacion {
    /// El `n` de su H04 `rueda`, que va antes en la misma sesión.
    pub rueda: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ficha: Option<Ficha>,
    /// `0` si son menos de 3 s; si no, redondeados a 5 con un mínimo de 5 (tope 600).
    pub ficha_s: Redondeado<5, 600>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guion: Option<IdGuion>,
    pub pasos_vistos: Acotado<0, 50>,
    pub pasos_total: Acotado<0, 50>,
    pub mensaje_original: bool,
    pub inspectora: bool,
}

/// H06 `lamina`: una lámina abierta fuera del resultado de una rueda.
///
/// No dice **cómo** se miró (manivela, tabla o narración): eso son ajustes de accesibilidad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct LaminaVista {
    pub guion: IdGuion,
    pub origen: OrigenLamina,
    pub pasos_vistos: Acotado<0, 50>,
    pub pasos_total: Acotado<0, 50>,
    pub hasta_el_final: bool,
    /// Segundos, redondeados a 5, tope 1800.
    pub tiempo_s: Redondeado<5, 1800>,
}

/// H07 `alarma`: al encenderse un piloto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Alarma {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caja: Option<IdCaja>,
    pub piloto: Acotado<1, 3>,
    pub general: bool,
    pub silenciador: bool,
}

/// H08 `ayuda`: el juego ofreció una ayuda y se sabe si se aceptó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Ayuda {
    pub clase: ClaseAyuda,
    pub aceptada: bool,
}

/// H09 `caja_termina`: al abrir la caja o salir de ella sin abrirla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct CajaTermina {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caja: Option<IdCaja>,
    pub abierta: bool,
    pub alineadas: Acotado<0, 50>,
    pub total: Acotado<1, 50>,
    pub alarmas: Acotado<0, 3>,
    pub ruedas_con_pista: Acotado<0, 50>,
    pub botin: TramoBotin,
    pub marcha_baja: bool,
    /// Segundos, redondeados a 5, tope 7200.
    pub tiempo_s: Redondeado<5, 7200>,
}

/// H10 `distrito_termina`: al retirar el pestillo de una parada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct DistritoTermina {
    pub parada: Parada,
    pub pestillo_dorado: bool,
    /// Se abrió la caja blindada, que es opcional.
    pub blindada: bool,
    pub antiguedad: Antiguedad,
}

/// H11 `compra`: al comprar en el mercado del Tuerto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Compra {
    pub cosmetico: IdCosmetico,
    pub precio: Acotado<0, 50_000>,
    pub minutos_partida: MinutosPartida,
    pub monedas_tras: TramoMonedas,
}

/// H12 `insignia`: al clavarse una insignia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct InsigniaConseguida {
    pub logro: IdLogro,
    pub antiguedad: Antiguedad,
}

/// H13 `ajuste_de_juego`: al cambiar un ajuste que cambia reglas. Los de presentación y los de
/// accesibilidad no están en la lista, así que no se pueden enviar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(
    tag = "clave",
    content = "valor",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum AjusteDeJuego {
    Dificultad(Dificultad),
    AjusteAutomatico(bool),
    OfrecerPista(OfrecerPista),
    Porques(Porques),
    PreguntarSeguridad(bool),
    Intercalado(bool),
    LimiteRepaso(Acotado<4, 15>),
    RepasoNuevas(bool),
    Contrarreloj(bool),
}

/// H14 `repaso`: al empezar y al terminar el trabajito de la noche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Repaso {
    pub fase: FaseRepaso,
    pub llaves: Acotado<0, 50>,
    pub ruedas: Acotado<0, 50>,
    pub aciertos: Acotado<0, 50>,
    /// Segundos, redondeados a 5, tope 3600.
    pub tiempo_s: Redondeado<5, 3600>,
}

/// H15 `taller`: al cerrar un reto de código de verdad, en el escritorio.
///
/// **Nunca** el código, ni el texto de los mensajes de `rustc`, ni rutas, ni la versión de Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Taller {
    pub reto: IdRetoTaller,
    /// Las veces que se compiló.
    pub compilaciones: Acotado<0, 99>,
    pub errores: Errores,
    pub pruebas_pasan: Acotado<0, 99>,
    pub pruebas_total: Acotado<0, 99>,
    pub resultado: ResultadoTaller,
    /// Segundos, redondeados a 5, tope 7200.
    pub tiempo_s: Redondeado<5, 7200>,
}

/// H16 `error`: al mostrarse un error del sistema. Sin trazas, sin mensajes, sin URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct ErrorSistema {
    pub error: IdErrorSistema,
    pub pantalla: IdPantalla,
}

/// H17 `arranque`: al quedar lista la primera rueda o la pantalla de la partida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct Arranque {
    /// Milisegundos redondeados a 250, tope 30 000.
    pub primera_pantalla_ms: Redondeado<250, 30_000>,
}

/// Escribe el enum y lo que se hace igual con cada uno de sus hechos.
macro_rules! hechos {
    ($($variante:ident($tipo:ty) => $nombre:literal, $codigo:literal;)+) => {
        /// Un hecho. Viaja con su nombre en `tipo` (`{"tipo": "rueda", ...}`).
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[cfg_attr(feature = "ts", derive(tsify::Tsify))]
        #[serde(tag = "tipo")]
        pub enum Hecho {
            $(#[serde(rename = $nombre)] $variante($tipo),)+
        }

        impl Hecho {
            /// Los nombres con los que viajan, de H01 a H17.
            pub const NOMBRES: &'static [&'static str] = &[$($nombre),+];

            /// El nombre con el que viaja y con el que se guarda en la columna `tipo`.
            pub fn nombre(&self) -> &'static str {
                match self { $(Hecho::$variante(_) => $nombre),+ }
            }

            /// Su número del catálogo (`H01` a `H17`, canon K113).
            pub fn codigo(&self) -> &'static str {
                match self { $(Hecho::$variante(_) => $codigo),+ }
            }

            /// El resto del hecho en JSON, sin `tipo` (que tiene su columna): la columna `datos`.
            pub fn datos_json(&self) -> String {
                let resultado = match self { $(Hecho::$variante(h) => serde_json::to_string(h)),+ };
                // Solo tipos cerrados sin mapas ni flotantes: serializar no puede fallar.
                resultado.expect("un hecho siempre se puede serializar")
            }

            /// Lo contrario de guardarlo: el hecho de una fila, por su `tipo` y su `datos`.
            pub fn de_fila(tipo: &str, datos: &str) -> Result<Hecho, serde_json::Error> {
                match tipo {
                    $($nombre => serde_json::from_str(datos).map(Hecho::$variante),)+
                    _ => Err(serde::de::Error::custom("tipo de hecho desconocido")),
                }
            }
        }
    };
}

hechos! {
    Inicio(Inicio) => "inicio", "H01";
    PlanDelJefe(PlanVisto) => "plan_del_jefe", "H02";
    CajaEmpieza(CajaEmpieza) => "caja_empieza", "H03";
    Rueda(Rueda) => "rueda", "H04";
    Explicacion(Explicacion) => "explicacion", "H05";
    Lamina(LaminaVista) => "lamina", "H06";
    Alarma(Alarma) => "alarma", "H07";
    Ayuda(Ayuda) => "ayuda", "H08";
    CajaTermina(CajaTermina) => "caja_termina", "H09";
    DistritoTermina(DistritoTermina) => "distrito_termina", "H10";
    Compra(Compra) => "compra", "H11";
    Insignia(InsigniaConseguida) => "insignia", "H12";
    AjusteDeJuego(AjusteDeJuego) => "ajuste_de_juego", "H13";
    Repaso(Repaso) => "repaso", "H14";
    Taller(Taller) => "taller", "H15";
    Error(ErrorSistema) => "error", "H16";
    Arranque(Arranque) => "arranque", "H17";
}

impl Hecho {
    /// El reto, solo en `rueda`: va en su propia columna para las consultas por reto.
    pub fn reto(&self) -> Option<&IdReto> {
        match self {
            Hecho::Rueda(r) => Some(&r.reto),
            _ => None,
        }
    }
}

/// Un hecho con su orden (`n`) y su momento (`t`) en la sesión.
///
/// Su tipo de TypeScript va a mano en `ts.rs`: el que saca `tsify` de un `flatten` no vale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HechoEnSesion {
    /// Orden del hecho en la sesión, de 1 a 10 000.
    pub n: u32,
    /// Segundos desde el inicio de la sesión, redondeados a 10 (tope 43 200).
    pub t: SegundosSesion,
    #[serde(flatten)]
    pub hecho: Hecho,
}
