//! Lo que la interfaz necesita para pintar, ya calculado (plan maestro 6.5.5).
//!
//! La regla de estos tipos: **nunca** llevan nada que no se deba saber todavía, ni la respuesta de
//! un reto ni la combinación de la taquilla. Quien los rellena es la partida.
//!
//! [`VistaPartida`] llega con cada acción. Las pantallas grandes (el llavero, el expediente, las
//! insignias y la trastienda) se piden aparte, cuando se abren.
//!
//! **Rust que se ve aquí:** cada situación es una variante de un `enum` con sus propios datos. Una
//! rueda «en espera» dice tras cuál vuelve, y las demás no tienen ese campo vacío: no lo tienen
//! (parada 8).

use serde::Serialize;

use crate::acciones::Asunto;
use crate::adaptacion::Zona;
use crate::ajustes::{AjustesDeJuego, OfertaDePista, TiempoContrarreloj};
use crate::clasico::{Intento, Situacion};
use crate::contenido::{
    CajaId, CategoriaLogro, ClaseCaja, ConceptoId, Cosmetico, CosmeticoId, Ejemplo, LogroId, Metal,
    Parada, RetoId, TipoReto,
};
use crate::dominio::{Apunte, Oxido, Talla};
use crate::maquina::VistaMaquina;
use crate::perfil::Perfil;
use crate::ruedas::{Cobro, Marcha};
use crate::vista_reto::VistaReto;

/// Lo que hace falta para pintar el plano, la portada y la caja que hay delante.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaPartida {
    pub perfil: Perfil,
    pub ajustes: AjustesDeJuego,
    pub monedas: u32,
    pub silenciadores: u8,
    pub oficio: VistaOficio,
    /// Lo que se ofrece hoy en la portada.
    pub hoy: VistaHoy,
    pub paradas: Vec<VistaParada>,
    /// Todas las cajas, en el orden en que se juegan.
    pub cajas: Vec<VistaCaja>,
    /// Lo que hay delante, si hay algo. Sigue aquí después de abrirlo, hasta empezar otra cosa.
    pub en_juego: Option<CajaEnJuego>,
    /// Las insignias conseguidas que aún no se han mirado.
    pub insignias_nuevas: Vec<LogroId>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaOficio {
    pub puntos: u32,
    /// Del 1 al 12.
    pub rango: u8,
    /// Los puntos del rango actual y los del siguiente, para la barra. En el 12, los de sus estrellas. En el
    /// 11 no hay siguiente: al último se llega con el reto final.
    pub desde: u32,
    pub hasta: Option<u32>,
    pub estrellas: u32,
}

/// Lo que hay para hoy: el repaso, el golpe del día y la ronda del sereno.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaHoy {
    /// El día de juego, contado desde la época.
    pub dia: u32,
    /// Las llaves que piden repaso y las que entran en el de hoy.
    pub llaves_por_repasar: u32,
    pub llaves_del_repaso: u32,
    /// Lo que se tarda, en minutos.
    pub minutos_del_repaso: u32,
    /// Días sin jugar antes de hoy, si son tantos que toca una puesta al día.
    pub ausencia: Option<u32>,
    pub golpe_del_dia: EstadoGolpe,
    /// Solo si está encendido en los ajustes.
    pub contrarreloj: Option<VistaContrarreloj>,
}

/// El golpe del día: uno al día, el mismo hasta que cambia la fecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum EstadoGolpe {
    /// Se abre al terminar la parada 1.
    Cerrado,
    Disponible,
    /// «El de mañana estará a partir de las 4:00.»
    Hecho,
}

/// La ronda del sereno, vista desde la portada.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaContrarreloj {
    /// «Te faltan 4 llaves pulidas.»
    pub llaves_que_faltan: u32,
    pub marcas: Vec<MarcaContrarreloj>,
}

/// La mejor ronda con un tiempo: primero cuentan los aciertos y luego lo que se tardó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct MarcaContrarreloj {
    pub tiempo: TiempoContrarreloj,
    pub aciertos: u8,
    pub tardado_ms: u32,
}
json::campos! { MarcaContrarreloj { tiempo, aciertos, tardado_ms } }

/// Una parada en el plano.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaParada {
    pub parada: Parada,
    pub nombre: String,
    pub estado: EstadoParada,
    pub pestillo: Pestillo,
    /// Cómo están las cerraduras para quien juega: «más guiadas», «normales» o «más exigentes».
    pub zona: Zona,
    pub llaves: u32,
    pub llaves_por_repasar: u32,
    /// Se puede hacer la prueba de acceso (hoy todavía no se ha hecho).
    pub prueba_de_acceso: bool,
    /// Se ofrece el examen: las dos primeras cajas han ido muy bien.
    pub examen_de_acceso: bool,
    /// El Jefe propone repasar antes de la caja del distrito: hay llaves flojas.
    pub revision_del_jefe: bool,
    /// La escena que sale ahora al estar en la parada, si toca alguna. Al registrarla como vista llega la
    /// siguiente. No cierra el paso a ninguna caja, y solo se sabe con el distrito cargado.
    pub escena_pendiente: Option<String>,
    /// Una secreta que ya se puede encontrar y todavía no se ha visto. No sale sola.
    pub escena_escondida: Option<String>,
    /// Las que ya se han visto, en el orden en que se cuentan, para volver a verlas desde el Cuaderno.
    /// También, solo las del distrito cargado.
    pub escenas_vistas: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum EstadoParada {
    /// «Sin servicio todavía»: no está en esta versión del juego.
    SinServicio,
    Bloqueada,
    Abierta,
    /// Se aprobó su prueba de acceso. Falta su caja del distrito.
    Convalidada,
    Terminada,
}

/// Los de la cámara del Banco Central: cada distrito retira uno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Pestillo {
    /// El prólogo y el Banco Central no tienen.
    Ninguno,
    Echado,
    Retirado,
    Dorado,
}

/// Una caja vista desde fuera: lo que hace falta para la placa y para el plano.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaCaja {
    pub id: CajaId,
    pub parada: Parada,
    /// La sala, en el Archivo Municipal: `"p06a"`.
    pub sala: Option<String>,
    pub nombre: String,
    pub clase: ClaseCaja,
    /// «Caja 2 de 4». La caja blindada no lleva: es opcional y va aparte (canon K24).
    pub contador: Option<Contador>,
    pub acceso: AccesoCaja,
    /// Las que se han alineado y las que tiene. En una caja que ya se abrió, todas, aunque se esté repitiendo.
    /// La taquilla no tiene ninguna.
    pub ruedas: Cuenta,
    /// El reto de escribirla entera, para quien tenga el taller preparado.
    pub reto_de_escribir: Option<RetoId>,
    /// Ese reto se ha superado alguna vez en el taller.
    pub escrita: bool,
}

/// «Caja `numero` de `total`» de su parada; en el Archivo Municipal, de su sala. La taquilla es la 1
/// de 4 (canon K103).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Contador {
    pub numero: u8,
    pub total: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum AccesoCaja {
    /// Falta abrir alguna caja anterior o terminar otra parada.
    Bloqueada,
    Disponible,
    /// Se empezó y todavía no se ha abierto nunca.
    AMedias,
    /// Ya se abrió alguna vez. Se puede repetir.
    Abierta,
}

/// Lo que hay delante: una caja de la historia o una ronda.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct CajaEnJuego {
    /// La caja, si es de la historia.
    pub caja: Option<VistaCaja>,
    /// La ronda, si no lo es.
    pub ronda: Option<Asunto>,
    /// ¿Está abierta ahora mismo? En una ronda, si ya ha terminado.
    pub abierta: bool,
    pub cerradura: VistaCerradura,
}

/// Lo que se abre: ruedas con retos o la combinación de la taquilla.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum VistaCerradura {
    /// Una caja con ruedas: cada una es un reto.
    Ruedas {
        ruedas: Vec<VistaRueda>,
        /// La llave de cada rueda.
        llaves: Vec<ConceptoId>,
        /// La rueda que toca, desde 1. No hay ninguna si la caja está abierta.
        rueda: Option<u8>,
        /// Su reto. Si hay rueda y no hay reto, falta cargar su distrito.
        reto: Option<Box<VistaReto>>,
        alineadas: u8,
        /// `None` si esta caja no tiene alarmas.
        pilotos: Option<u8>,
        bolsa: u32,
        /// Cómo se responde ahora mismo.
        turno: Turno,
        marcha: Marcha,
        /// `None` si aquí no se puede poner.
        silenciador: Option<Silenciador>,
        /// El carrito del Tuerto. `None` si aquí no hay pistas.
        tuerto: Option<VistaTuerto>,
        /// La llave de la que Reme ofrece un refuerzo.
        refuerzo: Option<ConceptoId>,
        /// La rueda que toca viene de un refuerzo de Reme: fallarla no enciende ningún piloto.
        sin_alarma: bool,
        /// De qué parada viene la rueda, si no es de esta: «Del Puerto».
        viene_de: Option<Parada>,
        /// Los milisegundos que hay para responder, en la ronda del sereno.
        tiempo_ms: Option<u32>,
        /// Al terminar. En su propia taquilla, porque casi siempre falta y ocupa más que todo lo demás.
        resumen: Option<Box<VistaResumen>>,
    },
    /// La taquilla de la estación: el juego clásico.
    Taquilla {
        /// Cuántas cifras tiene la combinación.
        cifras: u8,
        intentos: Vec<Intento>,
        quedan: u8,
        situacion: Situacion,
        /// La combinación, solo cuando ya se ha abierto o ha saltado la alarma.
        combinacion: Option<Vec<u8>>,
    },
}

/// Lo que la interfaz tiene que pedir en esta rueda.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Turno {
    /// Las razones, si la respuesta ya está dada y falta decir por qué.
    pub porque: Option<Vec<String>>,
    /// Enseñar el selector «Lo sé», «Creo que sí», «Lo dudo».
    pub seguridad: bool,
    /// «Primero, tu corazonada»: las opciones aparecen después de pulsar «Ya tengo una idea».
    pub corazonada: bool,
    /// La lámina que se enseña mientras se piensa, si toca enseñarla.
    pub lamina: Option<LaminaParaPensar>,
}

/// Una lámina sin el final: se ve hasta justo antes de lo que decide, y el resto, al responder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct LaminaParaPensar {
    pub guion: String,
    /// El último paso que se enseña, desde 1.
    pub hasta: u32,
}

/// Si se puede poner en esta caja, cómo está. Protege la prima, no ayuda a responder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Silenciador {
    /// Se puede poner uno, si queda alguno en el bolsillo.
    Quitado,
    Puesto,
}

/// El carrito de las pistas: las que ya se han abierto en esta rueda y la que toca ahora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaTuerto {
    pub abiertas: Vec<VistaPista>,
    pub siguiente: Option<SiguientePista>,
    /// Cuándo ofrecerla sin que la pidan. `None`: hay que pedirla.
    pub ofrecer: Option<OfertaDePista>,
}

/// «El Tuerto se queda `coste` de las `de` monedas de esta rueda.»
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct SiguientePista {
    /// 1 estetoscopio, 2 rayos X, 3 chuleta.
    pub nivel: u8,
    pub coste: u32,
    pub de: u32,
    /// El minuto desde el que sale gratis, si esta rueda aún puede tener su estetoscopio gratis.
    pub gratis_desde: Option<u32>,
    /// Los rayos X de este reto, además de marcar líneas, abren su lámina.
    pub con_lamina: bool,
}

/// Una pista abierta. Cada nivel rellena unos campos: el texto va siempre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaPista {
    pub nivel: u8,
    pub texto: String,
    /// Las líneas que se resaltan (rayos X).
    pub lineas: Vec<u32>,
    /// La lámina y el paso por el que se abre (rayos X).
    pub guion: Option<String>,
    pub paso_guion: Option<u32>,
    pub ejemplo: Option<Ejemplo>,
}

/// La ficha de resumen al terminar (P14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaResumen {
    pub cobro: Cobro,
    pub oficio: u32,
    pub aciertos: u8,
    pub a_la_primera: u8,
    pub con_pistas: u8,
    pub llaves: Vec<CambioDeUnaLlave>,
    /// La caja ya se había abierto antes: ha dado la cuarta parte, y sin prima.
    pub repetida: bool,
    /// De dónde sale su botín. Las rondas no lo llevan.
    pub composicion: Option<Composicion>,
    /// Cómo ha ido cada rueda, en su orden.
    pub ruedas: Vec<RuedaHecha>,
}

/// La barra del botín (CMP-05): lo que valían las ruedas y por dónde se ha ido lo que falta.
/// `valian` = la bolsa + `por_tropiezos` + `por_pistas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Composicion {
    /// Lo que habrían dado sin un solo tropiezo ni una pista.
    pub valian: u32,
    /// Los fallos, los «No lo sé todavía», los aciertos con dudas, la marcha de menos y la alarma general.
    pub por_tropiezos: u32,
    /// Lo que se ha quedado el Tuerto.
    pub por_pistas: u32,
    /// El % de la prima que ha dado, y las monedas que habría dado con todo perfecto.
    pub porcentaje_de_prima: u32,
    pub prima_posible: u32,
}

/// Una rueda ya alineada: la pregunta con la que encajó y lo que costó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct RuedaHecha {
    pub reto: RetoId,
    /// Cuántas veces se ha jugado: con más de una, es que volvió.
    pub intentos: u8,
    /// La pista más profunda que se ha abierto: 0 ninguna, 1 estetoscopio, 2 rayos X, 3 chuleta.
    pub pista: u8,
    pub botin: u32,
}

/// Cómo estaba una llave al empezar la caja y cómo se queda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct CambioDeUnaLlave {
    pub concepto: ConceptoId,
    pub antes: Talla,
    pub dientes_antes: u8,
    pub ahora: Talla,
    pub dientes: u8,
    /// El día en que volverá al repaso.
    pub proximo_repaso: u32,
}

/// Cómo está una rueda, para pintarla.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "estado")]
pub enum VistaRueda {
    PorJugar,
    EnJuego,
    /// Falló o se dijo «No lo sé todavía»: «vuelve después de la rueda `vuelve_tras`».
    EnEspera {
        vuelve_tras: u8,
    },
    Alineada,
    /// No se acertó y no vuelve: en las pruebas de acceso y en el contrarreloj salen una sola vez.
    Fallada,
}

// ---------------------------------------------------------------------------------------------
// Las pantallas que se piden aparte
// ---------------------------------------------------------------------------------------------

/// Una llave del llavero (P16).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaLlave {
    pub concepto: ConceptoId,
    pub nombre: String,
    /// Lo que pone en su placa.
    pub llave: String,
    pub parada: Parada,
    pub talla: Talla,
    pub dientes: u8,
    pub oxido: Oxido,
    /// «Esta llave estuvo pulida el 3 de enero»: la estrellita que no se pierde.
    pub pulida_el: Option<u32>,
    /// Sin practicar nunca, no hay.
    pub proximo_repaso: Option<u32>,
    /// Se puede poner en la mesa de trabajo.
    pub se_practica: bool,
    /// Los tipos de reto con aciertos limpios, y en cuántos días: para pulirla hacen falta 2 y 2.
    pub tipos_limpios: Vec<TipoReto>,
    pub dias_limpios: u32,
    pub historial: Vec<Apunte>,
}

/// El expediente (P19).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaExpediente {
    pub llaves_talladas: u32,
    pub llaves_pulidas: u32,
    /// Las de las paradas abiertas y las de todo el juego.
    pub llaves_abiertas: u32,
    pub llaves_total: u32,
    /// Avance del golpe: ruedas obligatorias alineadas alguna vez.
    pub ruedas_historia: Cuenta,
    /// Acierto al primer intento en los últimos 30 días, y desde el principio.
    pub a_la_primera: Vec<AciertoPorParada>,
    pub a_la_primera_total: Cuenta,
    /// Ruedas con estetoscopio, con rayos X y con chuleta, sobre las jugadas.
    pub con_pista: [u32; 3],
    pub ruedas_jugadas: u32,
    /// «Lo que recuerdas tras una semana»: los últimos 28 días y los 28 anteriores.
    pub retencion: Cuenta,
    pub retencion_antes: Cuenta,
    /// «¿Sabes lo que sabes?»: aciertos con «Lo sé» y con «Lo dudo».
    pub con_lo_se: Cuenta,
    pub con_lo_dudo: Cuenta,
    pub ideas_a_revisar: Vec<IdeaARevisar>,
    pub fichas_leidas: u32,
    /// Programas que no compilaban, con un `help:` en su mensaje, arreglados sin pedir ninguna pista.
    pub arreglos_sin_pistas: u32,
    /// Cuántas veces se ha jugado una rueda con cada error. Solo salen los de los distritos cargados.
    pub errores_vistos: Vec<ErrorVisto>,
    /// «Código real»: las cajas del distrito escritas enteras en el taller, y sus encargos.
    pub cajas_escritas: u32,
    pub encargos: u32,
    pub mensajes_originales: u32,
    pub noches_trabajadas: u32,
    pub golpes_del_dia: u32,
    pub sellos: Vec<u8>,
    pub minutos: u32,
    pub diario: Vec<VistaDia>,
}

/// `cuantas` de `total`. El porcentaje lo pone la interfaz, que con pocos casos no lo enseña.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Cuenta {
    pub cuantas: u32,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct AciertoPorParada {
    pub parada: Parada,
    pub aciertos: Cuenta,
}

/// Un código de error que ha salido en las ruedas jugadas.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ErrorVisto {
    /// `"E0382"`.
    pub codigo: String,
    pub veces: u32,
}

/// Una idea equivocada que han delatado varios retos. Se va cuando se corrige.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct IdeaARevisar {
    pub malentendido: String,
    /// Las veces que ha salido.
    pub veces: u32,
    /// La llave en la que se ve la diferencia. `None` si su distrito no está cargado.
    pub concepto: Option<ConceptoId>,
    /// La frase del Cuaderno. `None` si su distrito no está cargado.
    pub texto: Option<String>,
    /// Un reto en el que se ve la diferencia.
    pub contraste: Option<RetoId>,
}

/// Un día jugado.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaDia {
    pub dia: u32,
    pub minutos: u32,
    pub ruedas: u32,
    pub cajas: Vec<CajaId>,
    pub llaves_talladas: u32,
    pub llaves_pulidas: u32,
    pub llaves_desoxidadas: u32,
    pub repasos: u32,
    pub golpe_del_dia: bool,
    pub insignias: Vec<LogroId>,
    pub botin_ganado: u32,
    pub botin_gastado: u32,
    pub oficio: u32,
}

/// Una insignia en el estuche (P18).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaInsignia {
    pub id: LogroId,
    pub categoria: CategoriaLogro,
    pub metal: Metal,
    pub solo_escritorio: bool,
    /// `None` si es secreta y todavía no se ha conseguido.
    pub texto: Option<TextoInsignia>,
    /// El día en que se consiguió.
    pub conseguida: Option<u32>,
    /// En qué parada se estaba. `None` si no se estaba en ninguna caja, o si se consiguió antes de que se
    /// apuntara.
    pub lugar: Option<Parada>,
    /// «7 de 10», si se cuenta.
    pub progreso: Option<Cuenta>,
}

/// Lo que se lee de una insignia. De una secreta no llega hasta que se consigue.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct TextoInsignia {
    pub nombre: String,
    pub descripcion: String,
    /// Solo cuando ya se tiene.
    pub ambiente: Option<String>,
    pub titulo: Option<String>,
}

/// La trastienda y el mercado (P34 y P35).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaTrastienda {
    pub monedas: u32,
    pub cosmeticos: Vec<VistaCosmetico>,
    /// Los títulos que se pueden llevar, con su insignia.
    pub titulos: Vec<LogroId>,
    pub titulo: Option<LogroId>,
    /// Lo que todavía se puede devolver.
    pub se_puede_devolver: Vec<CosmeticoId>,
    pub maquina: VistaMaquina,
}

/// Un adorno, con lo que se puede hacer con él ahora mismo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaCosmetico {
    pub cosmetico: Cosmetico,
    pub tuyo: bool,
    pub puesto: bool,
    /// Está en el mostrador: tiene precio y se ha llegado a su parada.
    pub a_la_venta: bool,
    /// La insignia que lo da, si la hay.
    pub insignia: Option<LogroId>,
}
