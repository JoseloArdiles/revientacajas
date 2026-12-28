//! La cerradura por dentro: responder, decir por qué, pedir pistas y lo que gana o pierde cada rueda.
//!
//! Todo pasa sobre una [`Mesa`]: las ruedas que hay delante, con las reglas del sitio en el que se
//! juegan. Una caja de la historia y un repaso se corrigen igual; lo que cambia son esas reglas.
//!
//! **Rust que se ve aquí:** las reglas de cada sitio parten de las de otro, con `..historia`, y
//! solo se escribe lo que cambia (parada 7). `std::mem::take` saca las ruedas de la partida
//! mientras dura la acción y deja otras vacías en su lugar: detrás de un `&mut` no puede quedar un
//! hueco (paradas 5 y 6).

use crate::mapa::{Mapa, ordenar};

use super::rondas::ClaseRonda;
use super::{EnJuego, EstadoCaja, Partida};
use crate::acciones::{Accion, Evento, Seguridad};
use crate::adaptacion::{Zona, nivel_buscado};
use crate::ajustes::Porques;
use crate::baraja::Baraja;
use crate::contenido::{
    Caja, CajaId, Catalogo, ClaseCaja, ConceptoId, Cuerpo, Dictamen, Medida, Nivel, Parada, Reto,
    RetoId, TipoReto,
};
use crate::dominio::{CambioDeLlave, Desenlace, Llave, Origen, Oxido};
use crate::economia::{Botin, Tropiezo, factor_tras, valor_de_la_rueda};
use crate::error::ErrorNucleo;
use crate::evaluar::{Explicacion, Respuesta, RespuestaPorque, Veredicto};
use crate::evaluar::{evaluar, ofrecer, sin_responder, taller::dictar};
use crate::medida::{self, MedidaRueda};
use crate::oficio::MotivoOficio;
use crate::perfil::Dificultad;
use crate::ruedas::{EstadoRueda, Fuente, LlaveAntes, Marcha, PILOTOS_POR_CAJA};
use crate::ruedas::{PorquePendiente, Ruedas};
use crate::seleccion::{Busqueda, HistorialReto, elegir_variante, preferir};
use crate::vista::{SiguientePista, VistaPista};

/// Lo que da cada rueda del repaso y del golpe del día.
const BOTIN_REPASO: u32 = 8;
const BOTIN_GOLPE: u32 = 12;
/// Minutos sin responder antes de que el estetoscopio salga gratis.
const MINUTOS_PARA_LA_GRATIS: u32 = 3;
/// Los repasos de este intervalo en adelante se mueven si su día está lleno, y como mucho esto.
const INTERVALO_QUE_SE_MUEVE: u32 = 7;
/// Desde esta caja de Leitner, un repaso dice si se recuerda después de una semana.
const CAJA_DE_LA_RETENCION: u8 = 3;

const SIN_PISTAS: ErrorNucleo = ErrorNucleo::NoPermitido("Aquí no se puede pedir pista.");
const FALTA_LA_RAZON: ErrorNucleo = ErrorNucleo::NoPermitido("Falta decir por qué.");

/// Lo que se puede contestar a un reto.
pub(super) enum Contestacion {
    Respuesta {
        respuesta: Respuesta,
        seguridad: Option<Seguridad>,
        tiempo_ms: u32,
        compilada: Option<bool>,
    },
    NoLoSe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pistas {
    /// El Tuerto se queda con parte de la rueda.
    Pagadas,
    Gratis,
    Ninguna,
}

/// Lo que cambia de un sitio a otro.
#[derive(Debug, Clone, Copy)]
pub(super) struct Reglas {
    /// Cómo cuenta para las llaves. `None`: no las mueve.
    pub origen: Option<Origen>,
    pub pilotos: bool,
    pub alarma_general: bool,
    pub pistas: Pistas,
    /// Cada rueda sale una sola vez, se acierte o no.
    pub una_vez: bool,
    pub porques: bool,
    pub oficio: Option<MotivoOficio>,
}

impl Reglas {
    /// Las de una ronda o, sin ronda, las de las cajas de la historia.
    pub fn de(clase: Option<ClaseRonda>) -> Reglas {
        let historia = Reglas {
            origen: Some(Origen::Historia),
            pilotos: true,
            alarma_general: true,
            pistas: Pistas::Pagadas,
            una_vez: false,
            porques: true,
            oficio: Some(MotivoOficio::Rueda),
        };
        let sin_alarmas = Reglas {
            pilotos: false,
            alarma_general: false,
            ..historia
        };
        let examen = Reglas {
            origen: None,
            pistas: Pistas::Ninguna,
            una_vez: true,
            porques: false,
            oficio: None,
            ..sin_alarmas
        };
        match clase {
            None => historia,
            Some(ClaseRonda::GolpeDelDia) => Reglas {
                origen: Some(Origen::GolpeDelDia),
                alarma_general: false,
                ..historia
            },
            Some(ClaseRonda::Repaso | ClaseRonda::PuestaAlDia) => Reglas {
                origen: Some(Origen::Repaso),
                oficio: Some(MotivoOficio::RuedaDeRepaso),
                ..sin_alarmas
            },
            Some(ClaseRonda::Practica | ClaseRonda::Revision) => Reglas {
                origen: Some(Origen::Practica),
                pistas: Pistas::Gratis,
                oficio: Some(MotivoOficio::RuedaDePractica),
                ..sin_alarmas
            },
            Some(ClaseRonda::PruebaDeAcceso | ClaseRonda::ExamenDeAcceso) => examen,
            Some(ClaseRonda::Contrarreloj) => Reglas {
                origen: Some(Origen::Contrarreloj),
                ..examen
            },
        }
    }
}

/// Las ruedas que hay delante, sacadas de la partida mientras dura la acción.
pub(super) struct Mesa<'a> {
    pub catalogo: &'a Catalogo,
    /// La caja, si es de la historia.
    pub caja: Option<&'a Caja>,
    pub clase: Option<ClaseRonda>,
    pub reglas: Reglas,
    pub ruedas: Ruedas,
    /// La rueda que toca y su reto.
    pub numero: u8,
    pub reto: &'a Reto,
}

impl Mesa<'_> {
    fn rueda(&mut self) -> &mut EstadoRueda {
        &mut self.ruedas.ruedas[usize::from(self.numero)]
    }

    /// La llave principal del reto.
    fn llave(&self) -> &ConceptoId {
        &self.reto.conceptos[0]
    }

    /// La parada de la que es la rueda.
    fn parada(&self) -> Option<Parada> {
        match self.caja {
            Some(caja) if matches!(self.fuente(), Fuente::Ranura(_)) => Some(caja.parada),
            _ => self.catalogo.parada_de(self.llave()),
        }
    }

    fn fuente(&self) -> &Fuente {
        &self.ruedas.ruedas[usize::from(self.numero)].fuente
    }
}

/// Una medida a la que le falta saber qué día es: lo dice la acción.
pub(super) struct PorMedir {
    pub de_la_rueda: MedidaRueda,
    /// El último día que se vio el reto y el último que se practicó su llave.
    visto: Option<u32>,
    practicada: Option<u32>,
}

impl PorMedir {
    /// Convierte los dos días apuntados en «hace cuántos días».
    pub fn contar_dias(&mut self, hoy: u32) {
        let desde = |dia: Option<u32>| dia.map(|d| hoy.saturating_sub(d));
        self.de_la_rueda.visto_hace = desde(self.visto);
        self.de_la_rueda.intervalo = desde(self.practicada);
    }
}

/// Lo que cambia la pregunta que sale, además de la llave.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Preferencias {
    pub marcha: Marcha,
    /// Después de un refuerzo de Reme.
    pub de_completar: bool,
    pub clase: Option<ClaseRonda>,
}

impl Partida {
    // -----------------------------------------------------------------------------------------
    // La mesa
    // -----------------------------------------------------------------------------------------

    /// Las ruedas de lo que hay delante, si son ruedas.
    fn ruedas_en_juego(&mut self) -> Option<&mut Ruedas> {
        match self.en_juego.as_ref()? {
            EnJuego::Caja(id) => match self.cajas.get_mut(id)? {
                EstadoCaja::Ruedas(ruedas) => Some(ruedas),
                EstadoCaja::Taquilla(_) => None,
            },
            EnJuego::Ronda(clase) => Some(&mut self.rondas.get_mut(clase)?.ruedas),
        }
    }

    /// Pone en la mesa las ruedas en juego, después de comprobar que se habla del reto que toca.
    /// `None` vale para las acciones que no son de un reto.
    fn mesa<'a>(
        &mut self,
        catalogo: &'a Catalogo,
        reto: Option<&RetoId>,
    ) -> Result<Mesa<'a>, ErrorNucleo> {
        let (caja, clase) = match &self.en_juego {
            Some(EnJuego::Caja(id)) => (Some(super::historia::buscar_caja(catalogo, id)?), None),
            Some(EnJuego::Ronda(clase)) => (None, Some(*clase)),
            None => return Err(ErrorNucleo::SinReto),
        };
        let ruedas = self.ruedas_en_juego().ok_or(ErrorNucleo::SinReto)?;
        let numero = ruedas.actual().ok_or(ErrorNucleo::SinReto)?;
        let en_juego = &ruedas.ruedas[usize::from(numero)].variante;
        if let Some(recibido) = reto
            && recibido != en_juego
        {
            return Err(ErrorNucleo::RetoEquivocado {
                esperado: en_juego.0.clone(),
                recibido: recibido.0.clone(),
            });
        }
        let reto = catalogo
            .reto(en_juego)
            .ok_or_else(|| falta_el_reto(catalogo, en_juego))?;
        Ok(Mesa {
            catalogo,
            caja,
            clase,
            reglas: Reglas::de(clase),
            ruedas: std::mem::take(ruedas),
            numero,
            reto,
        })
    }

    /// Lo que se apunta de la respuesta que se va a dar, con la rueda como está antes de darla.
    pub(super) fn medir_respuesta(&self, catalogo: &Catalogo, accion: &Accion) -> Option<PorMedir> {
        let (id, respuesta) = match accion {
            Accion::Responder {
                reto, respuesta, ..
            } => (reto, Some(respuesta)),
            Accion::NoLoSe { reto } => (reto, None),
            _ => return None,
        };
        let (caja, clase) = match self.en_juego.as_ref()? {
            EnJuego::Caja(caja) => (Some(caja), None),
            EnJuego::Ronda(clase) => (None, Some(*clase)),
        };
        let ruedas = match (caja, clase) {
            (Some(caja), _) => match self.cajas.get(caja)? {
                EstadoCaja::Ruedas(ruedas) => ruedas,
                EstadoCaja::Taquilla(_) => return None,
            },
            (_, Some(clase)) => &self.rondas.get(&clase)?.ruedas,
            _ => return None,
        };
        let numero = ruedas.actual()?;
        let rueda = &ruedas.ruedas[usize::from(numero)];
        let reto = catalogo.reto(id).filter(|r| r.id == rueda.variante)?;
        let antes = self.retos.get(id);
        let repaso = Reglas::de(clase).origen == Some(Origen::Repaso);
        let llave = self.conceptos.get(&reto.conceptos[0]).filter(|_| repaso);
        Some(PorMedir {
            de_la_rueda: MedidaRueda {
                reto: reto.id.clone(),
                revision: reto.revision,
                tipo: reto.cuerpo.tipo(),
                nivel: reto.nivel,
                caja: caja.cloned(),
                posicion: numero + 1,
                total: ruedas.total(),
                intercalada: caja.is_some() && matches!(rueda.fuente, Fuente::Llave(_)),
                vez: antes.map_or(0, |h| h.veces) + 1,
                vuelve: rueda.intentos > 0,
                visto_hace: None,
                eleccion: respuesta.and_then(|r| medida::eleccion(reto, rueda.baraja, r)),
                pista: rueda.pista_max,
                estetoscopio_gratis: rueda.gratis,
                silenciador: ruedas.silenciador,
                modo: medida::modo(reto),
                leitner: llave.map(|l| l.caja),
                intervalo: None,
            },
            visto: antes.map(|h| h.ultimo_dia),
            practicada: llave.and_then(|l| l.historial.last()).map(|a| a.dia),
        })
    }

    fn recoger(&mut self, mesa: Mesa) {
        if let Some(ruedas) = self.ruedas_en_juego() {
            *ruedas = mesa.ruedas;
        }
    }

    // -----------------------------------------------------------------------------------------
    // Responder
    // -----------------------------------------------------------------------------------------

    /// Responder y «No lo sé todavía» comparten todo menos la corrección. El primer evento es siempre
    /// la explicación, se acierte o no: es la promesa del juego (plan 6.7.1). Solo se retrasa si antes
    /// hay que decir por qué.
    pub(super) fn contestar(
        &mut self,
        catalogo: &Catalogo,
        reto: &RetoId,
        contestacion: Contestacion,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let mut mesa = self.mesa(catalogo, Some(reto))?;
        if mesa.ruedas.porque.is_some() {
            return Err(FALTA_LA_RAZON);
        }
        let baraja = mesa.rueda().baraja;
        let mut eventos = Vec::new();
        let (explicacion, respuesta, seguridad, tiempo_ms) = match contestacion {
            Contestacion::Respuesta {
                respuesta,
                seguridad,
                tiempo_ms,
                compilada,
            } => {
                let mut explicacion = evaluar(mesa.reto, baraja, &respuesta)?;
                if let Some(funciona) = compilada {
                    dictar(&mut explicacion, funciona);
                }
                (explicacion, Some(respuesta), seguridad, tiempo_ms)
            }
            Contestacion::NoLoSe => (sin_responder(mesa.reto, baraja)?, None, None, 0),
        };
        let veredicto = explicacion.veredicto;
        let probada = !matches!(veredicto, Veredicto::NoLoSe | Veredicto::Desconocida);
        let bien = matches!(veredicto, Veredicto::Abierta | Veredicto::AbiertaConNota);
        // En el contrarreloj, acertar tarde no cuenta.
        let a_tiempo = self.a_tiempo(&mesa, tiempo_ms);

        self.apuntar_reto(mesa.reto);
        let silenciada = respuesta.is_some() && self.gastar_silenciador(&mut mesa, &mut eventos);
        if let Some(seguridad) = seguridad {
            self.cuentas.marcar(seguridad, bien);
        }
        // Antes de elegir la pregunta que vuelve: si van tres fallos seguidos, será más guiada. Y antes de
        // preguntar por qué: la respuesta ya está bien, así que la racha se corta igual.
        let guiar = probada && !mesa.reglas.una_vez && self.sesion.contar_fallo(!bien);

        if let Some(respuesta) = respuesta
            && bien
            && self.pide_porque(&mesa, seguridad)
        {
            let razones = ofrecer::barajadas(baraja, &mesa.reto.porque).valores();
            mesa.ruedas.porque = Some(PorquePendiente {
                respuesta,
                dudaba: seguridad == Some(Seguridad::LoDudo),
            });
            eventos.insert(
                0,
                Evento::PreguntaPorque {
                    reto: mesa.reto.id.clone(),
                    razones,
                },
            );
            self.vigilar(&mesa, true, tiempo_ms, &mut eventos);
            self.recoger(mesa);
            return Ok(eventos);
        }

        let ideas = ideas_de(&explicacion);
        eventos.insert(0, explicacion_lista(mesa.reto, explicacion));
        if bien && a_tiempo {
            let dudas = seguridad == Some(Seguridad::LoDudo);
            self.acertar(&mut mesa, dudas, false, &mut eventos);
        } else if bien {
            // Con el farol del sereno ya apagado: la rueda no cuenta, pero saberla, se sabía. La llave se queda
            // como estaba.
            mesa.ruedas.sacar();
        } else if veredicto == Veredicto::Desconocida {
            // Ni acierto ni fallo: vuelve la misma pregunta, ahora que ya se han visto las respuestas
            // que valen (canon K41). Por eso acertarla después no demuestra nada.
            mesa.rueda().tras = Some(Desenlace::ConChuleta);
            mesa.rueda().desde = ahora;
            self.aplazar(&mut mesa, &mut eventos);
        } else {
            let seguro = seguridad == Some(Seguridad::LoSe);
            self.fallar(
                &mut mesa,
                veredicto,
                (seguro, silenciada),
                ahora,
                &mut eventos,
            )?;
            self.anotar_ideas(catalogo, ideas, &mesa.reto.id, &mut eventos);
        }
        if guiar {
            eventos.push(Evento::RuedaMasGuiada);
        }
        if probada {
            self.vigilar(&mesa, bien, tiempo_ms, &mut eventos);
        }
        self.acabar_turno(&mut mesa, ahora, &mut eventos)?;
        self.recoger(mesa);
        Ok(eventos)
    }

    /// «Conforme. Dígame por qué.» La respuesta ya estaba bien: aquí solo se sabe si se entendió.
    pub(super) fn responder_porque(
        &mut self,
        catalogo: &Catalogo,
        reto: &RetoId,
        razon: u8,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let mut mesa = self.mesa(catalogo, Some(reto))?;
        let pendiente = mesa
            .ruedas
            .porque
            .take()
            .ok_or(ErrorNucleo::NoPermitido("No se ha preguntado por qué."))?;
        let baraja = mesa.rueda().baraja;
        let Ok(mut explicacion) = evaluar(mesa.reto, baraja, &pendiente.respuesta) else {
            // El reto ha cambiado desde que se respondió: se vuelve a preguntar entero.
            self.recoger(mesa);
            return Ok(Vec::new());
        };
        let razones = ofrecer::barajadas(baraja, &mesa.reto.porque);
        let elegida = razones.elegida(razon)?;
        let bien = elegida.correcta;
        explicacion.porque = Some(RespuestaPorque {
            bien,
            comentario: elegida.comentario.clone(),
            razon_buena: razones.correcta(mesa.reto)?.1.valor.clone(),
        });
        let idea = elegida.malentendido.clone();

        let mut eventos = vec![explicacion_lista(mesa.reto, explicacion)];
        if bien {
            self.cuentas.sumar(Medida::PorquesAcertados);
        }
        self.acertar(&mut mesa, pendiente.dudaba, !bien, &mut eventos);
        self.anotar_ideas(catalogo, idea.into_iter().collect(), reto, &mut eventos);
        self.acabar_turno(&mut mesa, ahora, &mut eventos)?;
        self.recoger(mesa);
        Ok(eventos)
    }

    /// ¿Hay que decir por qué? (canon d.4; plan 3.3.7)
    fn pide_porque(&mut self, mesa: &Mesa, seguridad: Option<Seguridad>) -> bool {
        let reto = mesa.reto;
        if !mesa.reglas.porques || reto.porque.is_empty() || !reto.es_de_elegir() {
            return false;
        }
        let llave = self.conceptos.get(mesa.llave());
        let nueva = llave.is_none_or(|l| l.aciertos == 0);
        // Sin saber si se estaba seguro, el porqué es lo único que distingue saber de adivinar. En el
        // prólogo no se pide: allí el selector de seguridad todavía no se enseña.
        let sin_marcar = seguridad.is_none()
            && reto.nivel <= Nivel::N2
            && mesa.parada() != Some(Parada::Numero(0));
        if nueva || sin_marcar || reto.tiene_tres_opciones() || self.sesion.corazonada > 0 {
            return true;
        }
        let de_los_sorteados = matches!(
            reto.cuerpo.tipo(),
            TipoReto::OpcionMultiple
                | TipoReto::ElegirTipo
                | TipoReto::Senalar
                | TipoReto::PredecirSalida
        );
        match (self.juego.porques, self.juego.dificultad) {
            (Porques::Siempre, _) => true,
            (Porques::SoloNuevos, _) | (_, Dificultad::Aprendiz) => false,
            (_, Dificultad::Maestro) => self.azar.menor_que(2) == 0,
            (_, Dificultad::Oficial) => de_los_sorteados && self.azar.menor_que(3) == 0,
        }
    }

    /// Gasta el silenciador, si estaba puesto: se gasta al probar, salga como salga.
    fn gastar_silenciador(&mut self, mesa: &mut Mesa, eventos: &mut Vec<Evento>) -> bool {
        let puesto = std::mem::take(&mut mesa.ruedas.silenciador);
        if puesto {
            eventos.push(Evento::SilenciadorGastado {
                quedan: self.economia.silenciadores,
            });
        }
        puesto
    }

    /// Apunta que un reto ha salido, y el pánico que enseña si lo tiene.
    fn apuntar_reto(&mut self, reto: &Reto) {
        let hoy = self.dia();
        let historial = self
            .retos
            .get_or_insert_with(reto.id.clone(), || HistorialReto {
                veces: 0,
                ultimo_dia: hoy,
            });
        historial.veces = historial.veces.saturating_add(1);
        historial.ultimo_dia = hoy;
        if let Some(Dictamen::Panico { mensaje, .. }) = &reto.dictamen {
            // «index out of bounds: the len is 3 but the index is 7»: es el mismo con otros números.
            let sin_cifras: String = mensaje.chars().filter(|c| !c.is_ascii_digit()).collect();
            self.cuentas.anotar(Medida::PanicosVistos, sin_cifras);
        }
    }

    /// El ojo del Jefe: ¿se está probando al azar?
    fn vigilar(&mut self, mesa: &Mesa, bien: bool, tiempo_ms: u32, eventos: &mut Vec<Evento>) {
        if mesa.clase == Some(ClaseRonda::Contrarreloj) || !mesa.reto.es_de_elegir() {
            return;
        }
        self.sesion.corazonada = self.sesion.corazonada.saturating_sub(1);
        let lectura = mesa.reto.lectura_ms();
        if self.sesion.responder(!bien, tiempo_ms, lectura) {
            eventos.push(Evento::TanteoDetectado);
        }
    }

    // -----------------------------------------------------------------------------------------
    // Acertar
    // -----------------------------------------------------------------------------------------

    /// La rueda encaja. `dudaba`: marcó «Lo dudo». `sin_razon`: no supo decir por qué.
    fn acertar(
        &mut self,
        mesa: &mut Mesa,
        dudaba: bool,
        sin_razon: bool,
        eventos: &mut Vec<Evento>,
    ) {
        let botin = self.botin_de(mesa, sin_razon);
        let monedas = botin.calcular(self.juego.dificultad);
        let rueda = mesa.rueda();
        let a_la_primera = rueda.intentos == 0;
        let desenlace = match (rueda.pista_max, rueda.tras) {
            (3.., _) => Desenlace::ConChuleta,
            (2, _) => Desenlace::ConRayosX,
            (_, Some(tras)) => tras,
            (1, None) => Desenlace::ConEstetoscopio,
            (_, None) if dudaba || sin_razon => Desenlace::ConDudas,
            (_, None) => Desenlace::Limpio,
        };
        rueda.botin = monedas;
        let rueda = rueda.clone();

        mesa.ruedas.alinear();
        mesa.ruedas.bolsa += monedas;
        eventos.push(Evento::RuedaAlineada {
            rueda: mesa.numero + 1,
            alineadas: mesa.ruedas.alineadas(),
            total: mesa.ruedas.total(),
        });
        if monedas > 0 {
            match mesa.caja {
                Some(_) => eventos.push(Evento::BotinALaBolsa { monedas }),
                // Fuera de la historia no hay bolsa que se pueda caer.
                None => self.cobrar(monedas, 0, eventos),
            }
        }
        self.contar_acierto(mesa.reto, &rueda);
        self.apuntar_primer_intento(mesa, a_la_primera, rueda.pista_max == 0, eventos);

        let tocaba = self.mover_llaves(mesa, desenlace, a_la_primera, eventos);
        if let Some(motivo) = mesa.reglas.oficio {
            let practica = motivo == MotivoOficio::RuedaDePractica || mesa.ruedas.repetida;
            let motivo = match (practica, tocaba) {
                (true, true) => MotivoOficio::Rueda,
                (true, false) => MotivoOficio::RuedaDePractica,
                (false, _) => motivo,
            };
            mesa.ruedas.oficio += self.ganar_oficio(motivo, motivo.puntos(), eventos);
        }
        if a_la_primera && rueda.pista_max == 0 {
            self.corregir_ideas(mesa, eventos);
        }
    }

    /// Lo que vale ahora mismo la rueda que toca.
    fn botin_de(&self, mesa: &Mesa, con_dudas: bool) -> Botin {
        let rueda = &mesa.ruedas.ruedas[usize::from(mesa.numero)];
        botin_de(mesa.caja, mesa.clase, &mesa.ruedas, rueda, con_dudas)
    }

    fn contar_acierto(&mut self, reto: &Reto, rueda: &EstadoRueda) {
        use Medida as M;
        let sin_pistas = rueda.pista_max == 0;
        let etiqueta = |buscada: &str| reto.etiquetas.iter().any(|e| e == buscada);
        let cuentas = &mut self.cuentas;
        cuentas.sumar(M::RuedasAlineadas);
        let mut si = |cumple: bool, medida: Medida| {
            if cumple {
                cuentas.sumar(medida);
            }
        };
        let tras_fallo = rueda.tras == Some(Desenlace::TrasFallo);
        si(tras_fallo && rueda.ficha_leida, M::RuedasTrasFalloConFicha);
        si(rueda.lo_sabia, M::Hipercorrecciones);
        si(
            rueda.tras == Some(Desenlace::TrasNoLoSe) && sin_pistas,
            M::NoLoSeYLuegoBien,
        );
        si(rueda.pista_max >= 3, M::RuedasConChuleta);
        si(rueda.tras_refuerzo, M::RefuerzosAprovechados);
        // En la web, las pruebas de La Maqueta se montan: también cuentan.
        si(etiqueta("prueba-propia"), M::PruebasPropiasPasadas);
        si(etiqueta("desastre-palanca"), M::DesastresPalancaArreglados);
        let errores = match &reto.dictamen {
            Some(Dictamen::NoCompila { errores }) => errores.as_slice(),
            _ => &[],
        };
        let detenido = matches!(reto.dictamen, Some(Dictamen::Panico { .. }));
        match reto.cuerpo {
            Cuerpo::Compila { .. } => si(
                detenido || !errores.is_empty(),
                M::ClasificacionesCompilarEjecutarBien,
            ),
            Cuerpo::Arreglar { .. } => si(
                sin_pistas && errores.iter().any(|e| e.texto.contains("help:")),
                M::ArreglosConHelpSinPistas,
            ),
            _ => {}
        }
        if sin_pistas && etiqueta("none-sin-unwrap") {
            cuentas.anotar(M::RuedasNoneSinUnwrap, reto.id.0.clone());
        }
    }

    // -----------------------------------------------------------------------------------------
    // Fallar
    // -----------------------------------------------------------------------------------------

    fn fallar(
        &mut self,
        mesa: &mut Mesa,
        veredicto: Veredicto,
        (seguro, silenciada): (bool, bool),
        ahora: u32,
        eventos: &mut Vec<Evento>,
    ) -> Result<(), ErrorNucleo> {
        let (tropiezo, desenlace) = match veredicto {
            Veredicto::NoLoSe => (Tropiezo::NoLoSe, Desenlace::NoLoSe),
            // Al botín le duele menos; la llave no entiende de medias tintas.
            Veredicto::Casi => (Tropiezo::NoLoSe, Desenlace::Fallo),
            _ => (Tropiezo::Fallo, Desenlace::Fallo),
        };
        let rueda = mesa.rueda();
        let a_la_primera = rueda.intentos == 0;
        // Viene de un refuerzo de Reme: esa rueda es sin alarma, una vez.
        let protegida = std::mem::take(&mut rueda.tras_refuerzo);
        rueda.factor = factor_tras(rueda.factor, tropiezo);
        rueda.tras = match (desenlace, rueda.tras) {
            (Desenlace::NoLoSe, Some(Desenlace::TrasFallo)) => rueda.tras,
            (Desenlace::NoLoSe, _) => Some(Desenlace::TrasNoLoSe),
            _ => Some(Desenlace::TrasFallo),
        };
        rueda.lo_sabia |= seguro;
        rueda.ficha_leida = false;

        if veredicto == Veredicto::Alarma
            && mesa.reglas.pilotos
            && mesa.ruedas.marcha != Marcha::Baja
            && !silenciada
            && !protegida
        {
            self.encender_piloto(mesa, eventos);
        }
        if a_la_primera {
            self.apuntar_primer_intento(mesa, true, false, eventos);
        }
        self.mover_llaves(mesa, desenlace, a_la_primera, eventos);
        if seguro && let Some(llave) = self.conceptos.get_mut(mesa.llave()) {
            llave.urgente = true;
        }

        if mesa.reglas.una_vez {
            mesa.ruedas.sacar();
            return Ok(());
        }
        if !protegida {
            self.ofrecer_refuerzo(mesa, eventos);
        }
        let preferencias = Preferencias {
            marcha: mesa.ruedas.marcha,
            clase: mesa.clase,
            de_completar: false,
        };
        let rueda = mesa.rueda().clone();
        let otra = self.elegir(
            mesa.catalogo,
            mesa.caja,
            &rueda.fuente,
            Some(&rueda),
            preferencias,
        )?;
        self.aplazar(mesa, eventos);
        mesa.rueda().poner_variante(otra, ahora);
        Ok(())
    }

    fn encender_piloto(&mut self, mesa: &mut Mesa, eventos: &mut Vec<Evento>) {
        let ruedas = &mut mesa.ruedas;
        if !ruedas.encender_piloto() {
            return;
        }
        eventos.push(Evento::PilotoEncendido {
            pilotos: ruedas.pilotos,
        });
        if ruedas.pilotos == PILOTOS_POR_CAJA && mesa.reglas.alarma_general {
            ruedas.alarma_general = true;
            // En Aprendiz las alarmas se encienden, pero no cuestan nada.
            let perdida = match self.juego.dificultad {
                Dificultad::Aprendiz => 0,
                _ => ruedas.bolsa / 2,
            };
            ruedas.bolsa -= perdida;
            ruedas.marcha = Marcha::Ofrecida;
            eventos.push(Evento::AlarmaGeneral {
                bolsa_perdida: perdida,
            });
        }
    }

    /// Manda la rueda detrás de las dos siguientes.
    fn aplazar(&mut self, mesa: &mut Mesa, eventos: &mut Vec<Evento>) {
        mesa.ruedas.aplazar();
        if let Some(anterior) = mesa.ruedas.vuelve_tras(mesa.numero) {
            eventos.push(Evento::RuedaEnEspera {
                rueda: mesa.numero + 1,
                vuelve_tras: anterior + 1,
            });
        }
    }

    /// Dos tropiezos seguidos con la misma llave: Reme la explica otra vez.
    fn ofrecer_refuerzo(&mut self, mesa: &mut Mesa, eventos: &mut Vec<Evento>) {
        let concepto = mesa.llave().clone();
        let seguidos = self
            .conceptos
            .get(&concepto)
            .map_or(0, |l| l.fallos_seguidos);
        if seguidos < self.juego.fallos_para_el_refuerzo() || mesa.ruedas.refuerzo.is_some() {
            return;
        }
        mesa.ruedas.refuerzo = Some(concepto.clone());
        let del_concepto = || mesa.catalogo.concepto(&concepto)?.guion.clone();
        eventos.push(Evento::RefuerzoOfrecido {
            guion: mesa.reto.guion.clone().or_else(del_concepto),
            ejemplo: mesa.reto.pistas.iter().find_map(|p| p.ejemplo.clone()),
            se_abre: self.juego.dificultad != Dificultad::Maestro,
            concepto,
        });
    }

    // -----------------------------------------------------------------------------------------
    // Las llaves y las ideas
    // -----------------------------------------------------------------------------------------

    /// Apunta en el diario y en el ajuste automático cómo fue el primer intento de una rueda.
    fn apuntar_primer_intento(
        &mut self,
        mesa: &Mesa,
        es_el_primero: bool,
        bien: bool,
        eventos: &mut Vec<Evento>,
    ) {
        let rueda = &mesa.ruedas.ruedas[usize::from(mesa.numero)];
        let hoy = self.hoy();
        if rueda.alineada {
            hoy.ruedas += 1;
            hoy.noches = 1;
            if let Some(nivel) = rueda.pista_max.checked_sub(1) {
                hoy.pistas[usize::from(nivel.min(2))] += 1;
            }
        }
        // Practicar por gusto y los exámenes no dicen cuánto cuesta una parada.
        if !es_el_primero || mesa.reglas.una_vez || mesa.reglas.origen == Some(Origen::Practica) {
            return;
        }
        if let Some(parada) = mesa.parada() {
            let suma = hoy.primeras.get_or_default(parada);
            *suma = (suma.0 + 1, suma.1 + u32::from(bien));
        }
        if let (Some(caja), Fuente::Ranura(_), false) =
            (mesa.caja, &rueda.fuente, mesa.ruedas.repetida)
        {
            self.apuntar_para_la_zona(mesa.catalogo, caja, bien, eventos);
        }
    }

    /// Apunta el resultado en las llaves del reto. Devuelve si a la principal le tocaba repaso.
    fn mover_llaves(
        &mut self,
        mesa: &mut Mesa,
        como: Desenlace,
        primer_intento: bool,
        eventos: &mut Vec<Evento>,
    ) -> bool {
        let Some(origen) = mesa.reglas.origen else {
            return false;
        };
        let ruedas = &mut mesa.ruedas;
        let origen = (origen, ruedas.repetida);
        let (tocaba, oficio) = self.registrar_reto(
            mesa.reto,
            origen,
            (como, primer_intento),
            &mut ruedas.llaves,
            eventos,
        );
        ruedas.oficio += oficio;
        tocaba
    }

    /// Lo mismo sin mesa: también lo usan las cajas escritas en el taller. Devuelve si a la llave
    /// principal le tocaba repaso y el oficio ganado.
    pub(super) fn registrar_reto(
        &mut self,
        reto: &Reto,
        (origen, repetida): (Origen, bool),
        (como, primer_intento): (Desenlace, bool),
        tocadas: &mut Mapa<ConceptoId, LlaveAntes>,
        eventos: &mut Vec<Evento>,
    ) -> (bool, u32) {
        let hoy = self.dia();
        let tipo = reto.cuerpo.tipo();
        let (mut tocaba, mut oficio) = (false, 0);
        for (n, id) in reto.conceptos.iter().enumerate() {
            let antes = self.conceptos.get(id).cloned().unwrap_or_default();
            // Repetir una caja o adelantar un repaso no engaña al calendario.
            let origen = match origen {
                Origen::Repaso if !antes.vencida(hoy) => Origen::Practica,
                Origen::Historia if repetida => Origen::Practica,
                otro => otro,
            };
            let mut llave = antes.clone();
            let cambio = match n {
                0 => llave.registrar(como, tipo, hoy, origen),
                _ => llave.registrar_secundaria(como, tipo, hoy, origen),
            };
            if n == 0 {
                tocaba = antes.vencida(hoy);
                let repaso = matches!(origen, Origen::Repaso | Origen::GolpeDelDia);
                if repaso && primer_intento && tocaba && antes.caja >= CAJA_DE_LA_RETENCION {
                    let retencion = &mut self.hoy().retencion;
                    retencion.0 += 1;
                    retencion.1 += u32::from(como.es_acierto());
                }
            }
            if llave == antes {
                continue;
            }
            self.repartir(id, &mut llave, &antes);
            tocadas.get_or_insert_with(id.clone(), || LlaveAntes {
                talla: antes.talla(),
                dientes: antes.dientes(),
            });
            let se_ve = |l: &Llave| (l.talla(), l.dientes(), l.oxido(hoy));
            if se_ve(&llave) != se_ve(&antes) {
                eventos.push(Evento::LlaveCambia {
                    concepto: id.clone(),
                    talla: llave.talla(),
                    dientes: llave.dientes(),
                    oxido: llave.oxido(hoy),
                });
            }
            self.conceptos.insert(id.clone(), llave);
            oficio += self.premiar_llave(cambio, eventos);
        }
        (tocaba, oficio)
    }

    fn premiar_llave(&mut self, cambio: CambioDeLlave, eventos: &mut Vec<Evento>) -> u32 {
        // El óxido leve se va igual, pero no era para tanto.
        let desoxidada = matches!(cambio.desoxidada, Some(Oxido::Medio | Oxido::Fuerte));
        let hoy = self.hoy();
        hoy.llaves_talladas += u32::from(cambio.tallada);
        hoy.llaves_pulidas += u32::from(cambio.pulida);
        hoy.llaves_desoxidadas += u32::from(desoxidada);
        if desoxidada {
            self.cuentas.sumar(Medida::LlavesDesoxidadas);
        }
        if cambio.consolidada {
            self.cuentas.sumar(Medida::LlavesConsolidadasAlgunaVez);
        }
        [
            (cambio.tallada, MotivoOficio::LlaveTallada),
            (cambio.pulida, MotivoOficio::LlavePulida),
            (desoxidada, MotivoOficio::LlaveDesoxidada),
        ]
        .into_iter()
        .filter(|(si, _)| *si)
        .map(|(_, motivo)| self.ganar_oficio(motivo, motivo.puntos(), eventos))
        .sum()
    }

    /// Si el día que le ha tocado a una llave ya está lleno, un repaso lejano se mueve hasta dos días
    /// (canon d.8, «Reparto de la carga»).
    fn repartir(&self, id: &ConceptoId, llave: &mut Llave, antes: &Llave) {
        let dia = llave.proximo_repaso;
        if dia == antes.proximo_repaso || dia < self.dia() + INTERVALO_QUE_SE_MUEVE {
            return;
        }
        let hay_sitio = |dia: &u32| {
            let ese_dia = self
                .conceptos
                .iter()
                .filter(|(otra, l)| *otra != id && l.caja > 0 && l.proximo_repaso == *dia);
            ese_dia.count() < usize::from(self.juego.limite_repaso)
        };
        let cerca = [dia, dia - 1, dia + 1, dia - 2, dia + 2];
        llave.proximo_repaso = cerca.into_iter().find(hay_sitio).unwrap_or(dia);
    }

    /// Una idea equivocada se anota cuando sale en dos retos distintos: una vez puede ser un despiste.
    fn anotar_ideas(
        &mut self,
        catalogo: &Catalogo,
        ideas: Vec<String>,
        reto: &RetoId,
        eventos: &mut Vec<Evento>,
    ) {
        let hoy = self.dia();
        for id in ideas {
            let idea = self.malentendidos.get_or_default(id.clone());
            let ya_estaba = idea.activa();
            if !idea.retos.contains(reto) {
                idea.retos.push(reto.clone());
            }
            idea.veces = idea.veces.saturating_add(1);
            idea.ultimo_dia = hoy;
            if idea.activa()
                && !ya_estaba
                && let Some(malentendido) = catalogo.malentendido(&id)
            {
                eventos.push(Evento::IdeaAnotada {
                    malentendido: id,
                    texto: malentendido.cuaderno.clone(),
                });
            }
        }
    }

    /// Se corrige al acertar, sin ayuda, un reto en el que esa idea lleva a fallar.
    fn corregir_ideas(&mut self, mesa: &Mesa, eventos: &mut Vec<Evento>) {
        let reto = mesa.reto;
        for (id, idea) in self.malentendidos.iter_mut().filter(|(_, i)| i.activa()) {
            let lo_contrasta = mesa
                .catalogo
                .malentendido(id)
                .is_some_and(|m| m.contraste.contains(&reto.id));
            if lo_contrasta || reto.delata(id) {
                idea.retos.clear();
                self.cuentas.sumar(Medida::MalentendidosCorregidos);
                eventos.push(Evento::IdeaCorregida {
                    malentendido: id.clone(),
                });
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // La pregunta siguiente
    // -----------------------------------------------------------------------------------------

    /// Elige una pregunta para una rueda. `rueda` es la que ya está puesta, si se cambia.
    pub(super) fn elegir(
        &mut self,
        catalogo: &Catalogo,
        caja: Option<&Caja>,
        fuente: &Fuente,
        rueda: Option<&EstadoRueda>,
        preferencias: Preferencias,
    ) -> Result<(RetoId, Baraja), ErrorNucleo> {
        let Preferencias {
            marcha,
            de_completar,
            clase,
        } = preferencias;
        let dificultad = self.juego.dificultad;
        let buscar = |id: &RetoId| catalogo.reto(id).ok_or_else(|| falta_el_reto(catalogo, id));
        let (mut candidatas, nivel, llave) = match (fuente, caja) {
            (Fuente::Ranura(n), Some(caja)) => {
                let ranura = &caja.ranuras[usize::from(*n)];
                let suyas: Result<Vec<&Reto>, _> = ranura.variantes.iter().map(buscar).collect();
                let nivel = nivel_buscado(ranura.nivel, self.zona(caja.parada), dificultad);
                (suyas?, nivel, &ranura.concepto)
            }
            (Fuente::Llave(llave), _) => {
                let nivel = match self.conceptos.get(llave).map_or(0, |l| l.caja) {
                    0 | 1 => Nivel::N1,
                    2 | 3 => Nivel::N2,
                    _ => Nivel::N3,
                };
                let suyos = catalogo.retos_de(llave)?;
                (
                    suyos,
                    nivel_buscado(nivel, Zona::Normales, dificultad),
                    llave,
                )
            }
            (Fuente::Ranura(_), None) => return Err(ErrorNucleo::SinReto),
        };

        // Los pasos de un montaje son los que son.
        let de_montaje =
            caja.is_some_and(|c| matches!(c.clase, ClaseCaja::Sala | ClaseCaja::Distrito));
        let en_examen = clase.is_some_and(|c| Reglas::de(Some(c)).una_vez);
        let mas_guiada =
            !de_montaje && !en_examen && (marcha == Marcha::Baja || self.sesion.pide_guia());
        if mas_guiada && !candidatas.iter().any(|r| r.nivel <= Nivel::N2) {
            // Ninguna de las suyas es sencilla: valen las de otras ranuras de la misma llave.
            candidatas.extend(catalogo.retos_de(llave).unwrap_or_default());
        }
        match clase {
            _ if mas_guiada => preferir(&mut candidatas, |r| r.nivel <= Nivel::N2),
            Some(ClaseRonda::Contrarreloj) => candidatas.retain(|r| super::rondas::rapido(r)),
            Some(ClaseRonda::PruebaDeAcceso) => {
                preferir(&mut candidatas, |r| r.nivel >= Nivel::N2);
            }
            Some(ClaseRonda::ExamenDeAcceso) => {
                preferir(&mut candidatas, |r| r.nivel >= Nivel::N3);
            }
            _ => {}
        }

        let tipo_puesto = rueda.and_then(|r| Some(catalogo.reto(&r.variante)?.cuerpo.tipo()));
        let ultimo_tipo = || self.conceptos.get(llave).and_then(|l| l.ultimo_tipo);
        let contraste: Vec<&RetoId> = self
            .malentendidos
            .iter()
            .filter(|(_, idea)| idea.activa())
            .filter_map(|(id, _)| catalogo.malentendido(id))
            .flat_map(|m| &m.contraste)
            .collect();
        let busqueda = Busqueda {
            vistas: rueda.map_or(&[], |r| &r.vistas),
            otro_tipo_que: tipo_puesto.or_else(ultimo_tipo),
            de_completar,
            nivel: if mas_guiada { Nivel::N1 } else { nivel },
            contraste: &contraste,
            historial: &self.retos,
            hoy: self.reloj.dia_actual,
        };
        let elegida = elegir_variante(candidatas, &busqueda, &mut self.azar).ok_or_else(|| {
            ErrorNucleo::ContenidoInvalido(format!("no hay ningún reto para {}", llave.0))
        })?;
        Ok((elegida, Baraja::nueva(&mut self.azar)))
    }

    // -----------------------------------------------------------------------------------------
    // Pistas, silenciador, marcha y refuerzo
    // -----------------------------------------------------------------------------------------

    pub(super) fn pedir_pista(
        &mut self,
        catalogo: &Catalogo,
        reto: &RetoId,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let mut mesa = self.mesa(catalogo, Some(reto))?;
        if mesa.reglas.pistas == Pistas::Ninguna {
            return Err(SIN_PISTAS);
        }
        if mesa.ruedas.porque.is_some() {
            return Err(FALTA_LA_RAZON);
        }
        let siguiente = self
            .siguiente_pista(&mesa)
            .ok_or(ErrorNucleo::NoPermitido("Este reto no tiene más pistas."))?;
        let nivel = siguiente.nivel;
        let espera = siguiente.gratis_desde.is_some_and(|desde| ahora >= desde);
        let pista = vista_pista(mesa.reto, nivel).ok_or(SIN_PISTAS)?;
        let rueda = mesa.rueda();
        rueda.pistas = nivel;
        rueda.pista_max = rueda.pista_max.max(nivel);
        if espera {
            rueda.gratis = true;
        } else {
            rueda.pista_pagada = rueda.pista_pagada.max(nivel);
        }
        self.recoger(mesa);
        Ok(vec![Evento::PistaAbierta {
            pista,
            gratis: espera || siguiente.coste == 0,
        }])
    }

    fn siguiente_pista(&self, mesa: &Mesa) -> Option<SiguientePista> {
        let rueda = &mesa.ruedas.ruedas[usize::from(mesa.numero)];
        siguiente_pista(
            mesa.reto,
            self.botin_de(mesa, false),
            rueda,
            self.juego.dificultad,
        )
    }

    pub(super) fn poner_silenciador(
        &mut self,
        catalogo: &Catalogo,
        caja: CajaId,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        if self.en_juego != Some(EnJuego::Caja(caja.clone())) {
            return Err(ErrorNucleo::CajaEquivocada(caja.0));
        }
        let mut mesa = self.mesa(catalogo, None)?;
        if !cabe_silenciador(&mesa.ruedas, self.juego.dificultad) || mesa.ruedas.silenciador {
            return Err(ErrorNucleo::NoPermitido("Aquí no hace falta silenciador."));
        }
        self.economia.silenciadores = self
            .economia
            .silenciadores
            .checked_sub(1)
            .ok_or(ErrorNucleo::NoPermitido("No te queda ningún silenciador."))?;
        mesa.ruedas.silenciador = true;
        self.recoger(mesa);
        Ok(Vec::new())
    }

    /// La respuesta a «¿Bajamos una marcha?».
    pub(super) fn bajar_marcha(
        &mut self,
        catalogo: &Catalogo,
        caja: CajaId,
        aceptar: bool,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        if self.en_juego != Some(EnJuego::Caja(caja.clone())) {
            return Err(ErrorNucleo::CajaEquivocada(caja.0));
        }
        let mut mesa = self.mesa(catalogo, None)?;
        if mesa.ruedas.marcha != Marcha::Ofrecida {
            return Err(ErrorNucleo::NoPermitido(
                "Nadie ha ofrecido bajar la marcha.",
            ));
        }
        mesa.ruedas.marcha = match aceptar {
            true => Marcha::Baja,
            false => Marcha::Rechazada,
        };
        if aceptar {
            self.cambiar_preguntas(&mut mesa, ahora, |reto, _| reto.nivel == Nivel::N3)?;
        }
        self.recoger(mesa);
        Ok(Vec::new())
    }

    /// Se ha visto entero el refuerzo: la rueda siguiente de esa llave es de completar y sin alarma.
    pub(super) fn terminar_refuerzo(
        &mut self,
        catalogo: &Catalogo,
        concepto: &ConceptoId,
        ahora: u32,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let mut mesa = self.mesa(catalogo, None)?;
        if mesa.ruedas.refuerzo.as_ref() != Some(concepto) {
            return Err(ErrorNucleo::NoPermitido(
                "No hay ningún refuerzo de esa llave.",
            ));
        }
        mesa.ruedas.refuerzo = None;
        self.cambiar_preguntas(&mut mesa, ahora, |reto, rueda| {
            let suya = reto.conceptos[0] == *concepto && !rueda.tras_refuerzo;
            rueda.tras_refuerzo |= suya && rueda.intentos > 0;
            suya && rueda.intentos > 0
        })?;
        self.recoger(mesa);
        Ok(Vec::new())
    }

    /// Al volver a lo que se dejó a medias con un refuerzo ofrecido, se da por visto. La interfaz solo lo
    /// enseña en el resultado de la rueda que lo trajo, y sin cerrarlo Reme no ofrecería ninguno más.
    pub(super) fn cerrar_refuerzo(
        &mut self,
        catalogo: &Catalogo,
        ahora: u32,
    ) -> Result<(), ErrorNucleo> {
        let ofrecido = self.ruedas_en_juego().and_then(|r| r.refuerzo.clone());
        if let Some(concepto) = ofrecido {
            self.terminar_refuerzo(catalogo, &concepto, ahora)?;
        }
        Ok(())
    }

    /// Pone otra pregunta en las ruedas que faltan y cumplen `cual`.
    fn cambiar_preguntas(
        &mut self,
        mesa: &mut Mesa,
        ahora: u32,
        mut cual: impl FnMut(&Reto, &mut EstadoRueda) -> bool,
    ) -> Result<(), ErrorNucleo> {
        for n in 0..mesa.ruedas.ruedas.len() {
            // La que espera a que se diga por qué ya está contestada: esa no se cambia.
            let contestada = mesa.ruedas.porque.is_some() && mesa.numero == n as u8;
            if contestada || !mesa.ruedas.espera(n as u8) {
                continue;
            }
            let rueda = &mut mesa.ruedas.ruedas[n];
            let Some(reto) = mesa.catalogo.reto(&rueda.variante) else {
                continue;
            };
            if !cual(reto, rueda) {
                continue;
            }
            let rueda = rueda.clone();
            let preferencias = Preferencias {
                marcha: mesa.ruedas.marcha,
                de_completar: rueda.tras_refuerzo,
                clase: mesa.clase,
            };
            let fuente = &rueda.fuente;
            let otra = self.elegir(mesa.catalogo, mesa.caja, fuente, Some(&rueda), preferencias)?;
            mesa.ruedas.ruedas[n].poner_variante(otra, ahora);
        }
        Ok(())
    }

    /// Se ha leído la ficha de un reto: cuenta si era el que se falló en una rueda que aún espera.
    pub(super) fn leida_la_ficha(&mut self, reto: &RetoId) {
        if let Some(ruedas) = self.ruedas_en_juego() {
            for rueda in &mut ruedas.ruedas {
                rueda.ficha_leida |= !rueda.alineada && rueda.vistas.contains(reto);
            }
        }
    }

    /// Lo que pasa cuando ya no queda ninguna rueda.
    fn acabar_turno(
        &mut self,
        mesa: &mut Mesa,
        ahora: u32,
        eventos: &mut Vec<Evento>,
    ) -> Result<(), ErrorNucleo> {
        if mesa.ruedas.actual().is_some() {
            return Ok(());
        }
        match (mesa.caja, mesa.clase) {
            (Some(caja), _) => {
                self.abrir_caja(mesa.catalogo, caja, &mut mesa.ruedas, eventos);
                Ok(())
            }
            (None, Some(clase)) => self.acabar_ronda(mesa, clase, ahora, eventos),
            (None, None) => Ok(()),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Cuentas que también usa la vista
// ---------------------------------------------------------------------------------------------

pub(super) fn botin_de(
    caja: Option<&Caja>,
    clase: Option<ClaseRonda>,
    ruedas: &Ruedas,
    rueda: &EstadoRueda,
    con_dudas: bool,
) -> Botin {
    let base = match (caja, &rueda.fuente, clase) {
        (Some(caja), Fuente::Ranura(n), _) => valor_de_la_rueda(caja, *n),
        // Una intercalada vale lo que las demás de su caja.
        (Some(caja), Fuente::Llave(_), _) => valor_de_la_rueda(caja, 0),
        (None, _, Some(ClaseRonda::Repaso | ClaseRonda::PuestaAlDia)) => BOTIN_REPASO,
        (None, _, Some(ClaseRonda::GolpeDelDia)) => BOTIN_GOLPE,
        _ => 0,
    };
    Botin {
        base,
        factor: rueda.factor,
        pista: rueda.pista_pagada,
        con_dudas,
        marcha_baja: ruedas.marcha == Marcha::Baja,
        repetida: ruedas.repetida,
    }
}

/// La pista que se puede pedir ahora y lo que se quedaría el Tuerto.
pub(super) fn siguiente_pista(
    reto: &Reto,
    botin: Botin,
    rueda: &EstadoRueda,
    dificultad: Dificultad,
) -> Option<SiguientePista> {
    let nivel = rueda.pistas + 1;
    reto.pistas.get(usize::from(rueda.pistas))?;
    let de = botin.calcular(dificultad);
    let con_ella = Botin {
        pista: botin.pista.max(nivel),
        ..botin
    };
    Some(SiguientePista {
        nivel,
        coste: de - con_ella.calcular(dificultad),
        de,
        gratis_desde: (nivel == 1 && !rueda.gratis && rueda.pista_pagada == 0)
            .then_some(rueda.desde + MINUTOS_PARA_LA_GRATIS),
        con_lamina: reto.guion.is_some() && reto.pistas.iter().any(|p| p.paso_guion.is_some()),
    })
}

pub(super) fn vista_pista(reto: &Reto, nivel: u8) -> Option<VistaPista> {
    let pista = reto.pistas.get(usize::from(nivel.checked_sub(1)?))?;
    Some(VistaPista {
        nivel,
        texto: pista.texto.clone(),
        lineas: pista.lineas.clone(),
        guion: pista.paso_guion.and_then(|_| reto.guion.clone()),
        paso_guion: pista.paso_guion,
        ejemplo: pista.ejemplo.clone(),
    })
}

/// Solo se ofrece donde sirve de algo: en una caja con alarmas que aún pueden encenderse.
pub(super) fn cabe_silenciador(ruedas: &Ruedas, dificultad: Dificultad) -> bool {
    dificultad != Dificultad::Aprendiz
        && ruedas.marcha != Marcha::Baja
        && ruedas.pilotos < PILOTOS_POR_CAJA
        && ruedas.actual().is_some()
        && ruedas.porque.is_none()
}

fn explicacion_lista(reto: &Reto, explicacion: Explicacion) -> Evento {
    Evento::ExplicacionLista {
        reto: reto.id.clone(),
        explicacion: Box::new(explicacion),
    }
}

/// Los malentendidos que delata una respuesta, sin repetir.
fn ideas_de(explicacion: &Explicacion) -> Vec<String> {
    let mut ideas: Vec<String> = explicacion
        .partes
        .iter()
        .chain(&explicacion.conjunto)
        .filter_map(|p| p.malentendido.clone())
        .collect();
    ordenar(&mut ideas);
    ideas.dedup();
    ideas
}

/// Al volver a una caja o a una ronda a medias, sus ruedas pueden ser de un distrito que hoy todavía no
/// se ha descargado.
pub(super) fn comprobar_ruedas(catalogo: &Catalogo, ruedas: &Ruedas) -> Result<(), ErrorNucleo> {
    let mut retos = ruedas.pendientes().map(|rueda| &rueda.variante);
    match retos.find(|id| catalogo.reto(id).is_none()) {
        Some(id) => Err(falta_el_reto(catalogo, id)),
        None => Ok(()),
    }
}

/// Un reto que está en el índice y no se encuentra: casi siempre, porque falta cargar su distrito.
fn falta_el_reto(catalogo: &Catalogo, reto: &RetoId) -> ErrorNucleo {
    let archivo = catalogo
        .cajas()
        .iter()
        .find(|c| c.ranuras.iter().any(|r| r.variantes.contains(reto)))
        .and_then(|c| catalogo.por_cargar(c));
    match archivo {
        Some(archivo) => ErrorNucleo::SinCargar {
            archivo: archivo.to_string(),
        },
        None => ErrorNucleo::ContenidoInvalido(format!("falta el reto {}", reto.0)),
    }
}
