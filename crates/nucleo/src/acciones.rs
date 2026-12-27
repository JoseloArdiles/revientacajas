//! La frontera entre la interfaz y el núcleo: **acciones** que entran y **eventos** que salen.
//!
//! La interfaz pide algo («el jugador respondió esto»), el núcleo decide y devuelve qué pasó, en
//! orden. Una misma lista de acciones produce siempre la misma lista de eventos, así que una
//! partida se puede probar y reproducir (plan maestro 6.5.2).
//!
//! Los nombres siguen el canon: `PonerSilenciador` y no «montar» (K55), `CajaDistritoAbierta` y no
//! «bóveda» (K73), el refuerzo es de Reme (K07).
//!
//! **Rust que se ve aquí:** dos `enum` con datos. Cada variante lleva justo lo que necesita, y un
//! `match` que se olvide de una acción no compila (parada 8).

use serde::Serialize;

use crate::adaptacion::Zona;
use crate::ajustes::AjustesDeJuego;
use crate::clasico::Intento;
use crate::contenido::{CajaId, ConceptoId, CosmeticoId, Ejemplo, LogroId, Parada, RetoId};
use crate::dominio::{Oxido, Talla};
use crate::evaluar::{Explicacion, Respuesta};
use crate::maquina::JugadaMaquina;
use crate::medida::MedidaRueda;
use crate::oficio::MotivoOficio;
use crate::perfil::Perfil;
use crate::rubrica::{MedidasProyecto, Rubrica};
use crate::vista::{VistaPartida, VistaPista};

/// Lo que la interfaz le pide al núcleo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Accion {
    /// Abrir el juego o volver a él. Solo pasa el tiempo: así la portada ya cuenta lo que toca hoy.
    Entrar,
    /// Ponerse delante de una caja. Si estaba a medias, sigue donde se dejó; si ya se abrió (o en la
    /// taquilla saltó la alarma), empieza de nuevo.
    EmpezarCaja {
        parada: Parada,
        caja: CajaId,
    },
    /// Empezar una ronda: el repaso, el golpe del día, la práctica... Si ya estaba empezada hoy,
    /// sigue donde se dejó.
    EmpezarRonda {
        asunto: Asunto,
    },
    /// «Dejar la mesa»: termina la práctica, o aparta lo que haya delante para seguir después.
    Dejar,
    /// Quien juega probó una combinación en una rueda: su respuesta al reto.
    Responder {
        reto: RetoId,
        respuesta: Respuesta,
        /// Lo que marcó en «¿Lo sabes?», si marcó algo.
        #[serde(default)] // En TypeScript se puede omitir.
        seguridad: Option<Seguridad>,
        tiempo_ms: u32,
        /// Lo que dijo el compilador del taller de una respuesta que no estaba en ninguna lista: si
        /// funciona. Sin taller no se manda, y esa respuesta se queda sin corregir.
        #[serde(default)]
        compilada: Option<bool>,
    },
    /// Pulsó «No lo sé todavía».
    NoLoSe {
        reto: RetoId,
    },
    /// La razón elegida en la pregunta del porqué, contando desde 0 y en el orden en que se ve.
    ResponderPorque {
        reto: RetoId,
        razon: u8,
    },
    /// La pista siguiente: siempre van en orden, no se puede saltar a la chuleta.
    PedirPista {
        reto: RetoId,
    },
    ComprarSilenciador,
    PonerSilenciador {
        caja: CajaId,
    },
    /// La respuesta a «Bajar una marcha», que se ofrece cuando salta la alarma general.
    BajarMarcha {
        caja: CajaId,
        aceptar: bool,
    },
    /// Se ha visto entero el refuerzo de Reme.
    TerminarRefuerzo {
        concepto: ConceptoId,
    },
    /// Probó una combinación en la taquilla de la estación. Llega tal como se tecleó: leerla y
    /// decir qué le falta es cosa del núcleo.
    ProbarCombinacion {
        caja: CajaId,
        combinacion: String,
    },
    /// Una jugada en la máquina del Tuerto, el juego de la terminal.
    Maquina {
        jugada: JugadaMaquina,
    },
    /// Alias, trato, silueta y pañuelo (P03 y Ajustes).
    CambiarPerfil {
        perfil: Perfil,
    },
    /// Los ajustes que cambian las reglas, todos. Los de presentación son de la interfaz (6.5.5).
    CambiarAjustesDeJuego {
        ajustes: AjustesDeJuego,
    },
    Comprar {
        cosmetico: CosmeticoId,
    },
    /// «Devolver al Tuerto», mientras no se haga otra cosa que mirar el mercado.
    Devolver {
        cosmetico: CosmeticoId,
    },
    Equipar {
        cosmetico: CosmeticoId,
    },
    Quitar {
        cosmetico: CosmeticoId,
    },
    /// El título que se lleva bajo el alias: el de una insignia conseguida, o ninguno.
    PonerTitulo {
        titulo: Option<LogroId>,
    },
    /// Se han mirado las insignias nuevas: dejan de anunciarse.
    VerInsignias,
    RegistrarLectura {
        lectura: Lectura,
    },
    RegistrarExploracion {
        exploracion: Exploracion,
    },
    /// Lo que ha pasado en el taller. Solo lo manda la app de escritorio, que tiene el compilador.
    RegistrarTaller {
        informe: InformeTaller,
    },
}
json::variantes! {
    Accion {
        Entrar, EmpezarCaja { parada, caja }, EmpezarRonda { asunto }, Dejar,
        Responder { reto, respuesta, seguridad, tiempo_ms, compilada }, NoLoSe { reto },
        ResponderPorque { reto, razon }, PedirPista { reto }, ComprarSilenciador,
        PonerSilenciador { caja }, BajarMarcha { caja, aceptar }, TerminarRefuerzo { concepto },
        ProbarCombinacion { caja, combinacion }, Maquina { jugada }, CambiarPerfil { perfil },
        CambiarAjustesDeJuego { ajustes }, Comprar { cosmetico }, Devolver { cosmetico },
        Equipar { cosmetico }, Quitar { cosmetico }, PonerTitulo { titulo }, VerInsignias,
        RegistrarLectura { lectura }, RegistrarExploracion { exploracion },
        RegistrarTaller { informe },
    }
}

/// Las cajas que no están en la historia (canon d.2 y d.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Asunto {
    /// «El trabajito de la noche»: las llaves que tocan hoy.
    Repaso {
        filtro: FiltroRepaso,
    },
    /// Después de más de una semana sin jugar: 5 ruedas con las llaves más oxidadas.
    PuestaAlDia,
    GolpeDelDia,
    /// «La mesa de trabajo»: ruedas sueltas de una llave, sin fin.
    Practica {
        concepto: ConceptoId,
    },
    /// La misma mesa con todas las llaves talladas de una parada, mezcladas.
    PracticaDeParada {
        parada: Parada,
    },
    /// «La ronda del sereno».
    Contrarreloj,
    /// La revisión del Jefe: 2 ruedas por cada llave floja de la parada.
    Revision {
        parada: Parada,
    },
    /// 8 ruedas. Con 7, la parada queda convalidada.
    PruebaDeAcceso {
        parada: Parada,
    },
    /// 5 ruedas difíciles. Con 4, se va directo a la caja del distrito.
    ExamenDeAcceso {
        parada: Parada,
    },
}
json::variantes! {
    Asunto {
        Repaso { filtro }, PuestaAlDia, GolpeDelDia, Practica { concepto },
        PracticaDeParada { parada }, Contrarreloj, Revision { parada }, PruebaDeAcceso { parada },
        ExamenDeAcceso { parada },
    }
}

/// De qué llaves se arma el repaso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum FiltroRepaso {
    Todo,
    Parada { parada: Parada },
    Llave { concepto: ConceptoId },
}
json::variantes! { FiltroRepaso { Todo, Parada { parada }, Llave { concepto } } }

/// Lo que se marca antes de responder. No toca el botín: así no hay motivo para mentir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Seguridad {
    LoSe,
    CreoQueSi,
    LoDudo,
}
json::nombres! { Seguridad { LoSe, CreoQueSi, LoDudo } }

/// Algo que se ha leído de verdad. Cuándo cuenta como leído lo decide la interfaz (sistemas §10.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Lectura {
    /// La ficha del Escribano, entera.
    Ficha {
        reto: RetoId,
    },
    /// El mensaje original de `rustc`.
    MensajeOriginal {
        codigo: String,
    },
    Lamina {
        guion: String,
        /// Se han visitado todos los pasos.
        entera: bool,
        /// Las veces que se ha pulsado «Paso atrás».
        pasos_atras: u16,
        desde_cuaderno: bool,
    },
    Libro {
        seccion: String,
    },
    Glosario {
        termino: String,
    },
    /// El apunte de una llave en el Cuaderno.
    Cuaderno {
        concepto: ConceptoId,
    },
    /// Por qué no era una opción que no se eligió.
    Distractor {
        reto: RetoId,
    },
    OtrosArreglos {
        reto: RetoId,
    },
    /// La explicación larga de un código en el índice oficial.
    ExplicacionLarga {
        codigo: String,
    },
    /// Una nota a lápiz del Escribano.
    Aviso {
        codigo: String,
    },
    PlanDelJefe {
        parada: Parada,
    },
    CuadernoDelJefe,
    /// Una función del núcleo, con «Ver cómo está hecho».
    FuncionNucleo {
        funcion: String,
    },
}
json::variantes! {
    Lectura {
        Ficha { reto }, MensajeOriginal { codigo },
        Lamina { guion, entera, pasos_atras, desde_cuaderno }, Libro { seccion },
        Glosario { termino }, Cuaderno { concepto }, Distractor { reto }, OtrosArreglos { reto },
        ExplicacionLarga { codigo }, Aviso { codigo }, PlanDelJefe { parada }, CuadernoDelJefe,
        FuncionNucleo { funcion },
    }
}

/// Lo que se ha visto o tocado por curiosidad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Exploracion {
    VistaCiudad,
    Playground {
        reto: RetoId,
    },
    CreditosCompletos,
    /// Un toque a Ferro. Cuentan los seguidos.
    ToqueFerro,
    /// El dial de la portada, tres veces al cero.
    DialAlCero,
    /// «Mirar de cerca» una de las 6 pistas del giro.
    PistaDelGiro {
        numero: u8,
    },
    Escena {
        escena: String,
    },
    /// El modo de color con el que se está jugando.
    ModoDeColor {
        noche: bool,
    },
    /// Las dos preguntas finales del plan del Jefe, bien.
    PlanSinChuleta {
        parada: Parada,
    },
}
json::variantes! {
    Exploracion {
        VistaCiudad, Playground { reto }, CreditosCompletos, ToqueFerro, DialAlCero,
        PistaDelGiro { numero }, Escena { escena }, ModoDeColor { noche },
        PlanSinChuleta { parada },
    }
}

/// Lo que cuenta el taller de escritorio, que es el que tiene compilador. El núcleo se lo cree:
/// solo decide lo que vale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum InformeTaller {
    /// Hay `rustc` y está instalado el destino `wasm32-wasip1`.
    Preparado { rustc: String },
    /// Un reto de escribir, después de pasar sus pruebas.
    Escrito {
        reto: RetoId,
        superado: bool,
        /// Cuántas veces se compiló hasta conseguirlo.
        compilaciones: u16,
        pruebas_propias: u8,
        /// En La Maqueta: si las pruebas propias han descubierto a todos los impostores.
        #[serde(default)] // En TypeScript se puede omitir.
        impostores: Option<bool>,
    },
    /// Una etapa de `examples/` ejecutada desde el taller.
    Etapa { etapa: String },
    /// Un encargo de una etapa, comprobado.
    Encargo { etapa: String, encargo: String },
    /// Lo que se ha medido del proyecto del Banco Central. El metal lo pone el núcleo.
    Rubrica { medidas: MedidasProyecto },
}
json::variantes! {
    InformeTaller {
        Preparado { rustc }, Escrito { reto, superado, compilaciones, pruebas_propias, impostores },
        Etapa { etapa }, Encargo { etapa, encargo }, Rubrica { medidas },
    }
}

/// Lo que el núcleo cuenta que ha pasado, en orden. Las ruedas se numeran desde 1, como se leen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Evento {
    /// Siempre llega, se acierte o no: la corrección y la explicación del Escribano. Si antes hay que
    /// decir por qué, llega después de decirlo.
    ExplicacionLista {
        reto: RetoId,
        /// En una caja (`Box`) porque pesa mucho más que los demás eventos. En JSON no se nota.
        explicacion: Box<Explicacion>,
    },
    /// «Conforme. Dígame por qué.» La respuesta estaba bien; la rueda encaja al contestar.
    PreguntaPorque {
        reto: RetoId,
        razones: Vec<String>,
    },
    /// Una rueda quedó alineada (acierto). `rueda` dice cuál y `alineadas`, cuántas van: no
    /// coinciden si alguna está en espera.
    RuedaAlineada {
        rueda: u8,
        alineadas: u8,
        total: u8,
    },
    /// Se encendió un piloto de alarma (fallo). Con los tres encendidos ya no llega: no hay más.
    PilotoEncendido {
        pilotos: u8,
    },
    /// El silenciador se ha gastado. Si la respuesta era mala, no se ha encendido el piloto.
    SilenciadorGastado {
        quedan: u8,
    },
    /// El tercer piloto: se cae la mitad de la bolsa, una sola vez, y Reme propone bajar una marcha.
    AlarmaGeneral {
        bolsa_perdida: u32,
    },
    /// La rueda vuelve después, con otra variante si la hay. No llega cuando no queda ninguna otra
    /// por delante: entonces vuelve en ese momento.
    RuedaEnEspera {
        rueda: u8,
        vuelve_tras: u8,
    },
    /// Botín para la bolsa de la caja, que se cobra al abrirla.
    BotinALaBolsa {
        monedas: u32,
    },
    /// Dinero que entra en el monedero.
    BotinCobrado {
        monedas: u32,
        prima: u32,
    },
    PistaAbierta {
        pista: VistaPista,
        gratis: bool,
    },
    /// «Para un momento.» Parece que se está probando al azar: las tres ruedas siguientes empiezan con
    /// «Primero, tu corazonada».
    TanteoDetectado,
    /// Tres fallos seguidos: la pregunta que vuelve es de las sencillas. «Vamos a bajar una marcha.»
    RuedaMasGuiada,
    /// Dos tropiezos seguidos con la misma llave: Reme la explica otra vez, gratis.
    RefuerzoOfrecido {
        concepto: ConceptoId,
        guion: Option<String>,
        ejemplo: Option<Ejemplo>,
        /// En Maestro se ofrece y ya está; en las demás, se abre solo.
        se_abre: bool,
    },
    /// Una idea equivocada que se repite: queda anotada en el Cuaderno.
    IdeaAnotada {
        malentendido: String,
        texto: String,
    },
    IdeaCorregida {
        malentendido: String,
    },
    LlaveCambia {
        concepto: ConceptoId,
        talla: Talla,
        dientes: u8,
        oxido: Oxido,
    },
    /// El ajuste automático ha cambiado cómo se eligen las preguntas de una parada.
    AjusteCerraduras {
        parada: Parada,
        zona: Zona,
    },
    /// Se abrió una caja: la apertura corta.
    CajaAbierta {
        caja: CajaId,
    },
    /// Se abrió la caja del distrito: la apertura completa.
    CajaDistritoAbierta {
        parada: Parada,
    },
    PestilloRetirado {
        parada: Parada,
        dorado: bool,
    },
    /// Un pestillo ya retirado pasa a dorado: todas las llaves del distrito se han pulido.
    PestilloDorado {
        parada: Parada,
    },
    ParadaAbierta {
        parada: Parada,
    },
    /// Se abrió la cámara del Banco Central.
    CamaraAbierta,
    FinalSuperado,
    /// Se acabó una ronda. Lo demás está en su resumen, en la vista.
    RondaTerminada {
        aciertos: u8,
        total: u8,
    },
    /// Una prueba de acceso o un examen aprobado.
    AccesoAprobado {
        parada: Parada,
    },
    /// El sello de hoy, del 1 al 40.
    SelloPegado {
        sello: u8,
    },
    /// La rúbrica del proyecto final: un metal por criterio y qué falta para el siguiente.
    RubricaLista {
        rubrica: Rubrica,
    },
    /// La taquilla (o la máquina del Tuerto) contestó a una combinación, con una pista por cifra.
    CombinacionProbada {
        intento: Intento,
        quedan: u8,
    },
    /// Lo tecleado no es una combinación (faltan cifras, hay una repetida...). No gasta intento.
    CombinacionRechazada {
        motivo: String,
    },
    /// Se acabaron los intentos. No se pierde nada: se enseña la combinación y se empieza otra.
    AlarmaClasica {
        combinacion: Vec<u8>,
    },
    /// Se acabó la noche en la máquina del Tuerto, con uno de los 4 rangos de la terminal.
    NocheClasicaTerminada {
        monedas: u32,
        rango: u8,
        detenido: bool,
    },
    OficioSube {
        puntos: u32,
        motivo: MotivoOficio,
    },
    RangoNuevo {
        rango: u8,
    },
    InsigniaConseguida {
        logro: LogroId,
    },
}

/// Lo que devuelve `despachar`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Resultado {
    /// Lo que pasó, en orden.
    pub eventos: Vec<Evento>,
    /// Cómo queda todo después.
    pub vista: VistaPartida,
    /// ¿Cambió algo que haya que guardar?
    pub guardar: bool,
    /// Si se respondió a un reto, lo que se apunta en el diario de la sesión. No se enseña.
    pub medida: Option<Box<MedidaRueda>>,
}
