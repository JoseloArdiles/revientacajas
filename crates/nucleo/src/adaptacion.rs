//! «El ojo del Jefe»: lo que el juego nota de cómo va quien juega (canon d.9 y d.4).
//!
//! Nunca cambia **qué** se aprende ni qué hace falta para avanzar: solo qué variante sale y qué ayuda
//! se ofrece. Y nada de esto toca el botín.
//!
//! **Rust que se ve aquí:** para empezar otra sesión se cambia el valor entero, con
//! `*self = Sesion { .. }`. Se nombra lo que se conserva y `..Sesion::default()` pone lo demás
//! (parada 7).

use crate::mapa::ordenar;
use serde::Serialize;

use crate::contenido::Nivel;
use crate::perfil::Dificultad;

/// Sin hacer nada durante estos minutos, lo siguiente es otra sesión.
const PAUSA_ENTRE_SESIONES: u32 = 30;

/// Las respuestas que se miran para ver si alguien está probando al azar.
const VENTANA_DE_TANTEO: usize = 6;
const FALLOS_DE_TANTEO: usize = 4;
/// Responder en menos de este % del tiempo que se tarda en leer el reto es no haberlo leído.
const RAPIDEZ_DE_TANTEO: u32 = 35;
/// Cuántas ruedas dura «Primero, tu corazonada».
const RUEDAS_CON_CORAZONADA: u8 = 3;

const FALLOS_PARA_GUIAR: u8 = 3;

/// Las ruedas de un distrito que se miran para el ajuste automático, y con cuántas se empieza a opinar.
pub(crate) const VENTANA_DE_ZONA: usize = 10;
const MINIMO_PARA_LA_ZONA: usize = 5;

/// Lo que se recuerda mientras dura una sesión.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(crate) struct Sesion {
    /// El minuto de la última acción.
    ultima_accion: u32,
    /// Las últimas respuestas a retos de elegir: si se falló y qué % del tiempo de lectura se tardó.
    respuestas: Vec<(bool, u32)>,
    /// «Para un momento» se dice como mucho una vez por sesión.
    avisada: bool,
    /// Las ruedas que quedan de «Primero, tu corazonada».
    pub corazonada: u8,
    fallos_seguidos: u8,
    /// `"noche"` o `"dia"`, si la interfaz lo ha dicho.
    pub modo_color: Option<String>,
    pub toques_ferro: u8,
}
json::campos! {
    Sesion {
        ultima_accion, respuestas, avisada, corazonada, fallos_seguidos, modo_color, toques_ferro
    }
}

impl Sesion {
    /// Pasa el tiempo. Devuelve los minutos jugados desde la acción anterior; si ha pasado mucho rato,
    /// empieza otra sesión.
    pub fn seguir(&mut self, ahora: u32) -> u32 {
        let pasados = ahora.saturating_sub(self.ultima_accion);
        if pasados > PAUSA_ENTRE_SESIONES || self.ultima_accion > ahora {
            *self = Sesion {
                modo_color: self.modo_color.take(),
                ..Sesion::default()
            };
        }
        self.ultima_accion = ahora;
        // «Tiempo de juego» cuenta los minutos con alguna acción cerca (sistemas §7.1).
        if pasados <= 2 { pasados } else { 0 }
    }

    /// Apunta un fallo o un acierto. Devuelve `true` al llegar a tres fallos seguidos, sean de lo que
    /// sean: «Vamos a bajar una marcha. Una rueda más guiada y seguimos.»
    pub fn contar_fallo(&mut self, fallo: bool) -> bool {
        self.fallos_seguidos = match fallo {
            true => self.fallos_seguidos.saturating_add(1),
            false => 0,
        };
        self.fallos_seguidos == FALLOS_PARA_GUIAR
    }

    /// ¿Conviene que la pregunta siguiente sea de las sencillas?
    pub fn pide_guia(&self) -> bool {
        self.fallos_seguidos >= FALLOS_PARA_GUIAR
    }

    /// Apunta una respuesta a un reto de elegir. Devuelve `true` si parece que se está tanteando.
    pub fn responder(&mut self, fallo: bool, tiempo_ms: u32, lectura_ms: u32) -> bool {
        let porcentaje = u64::from(tiempo_ms) * 100 / u64::from(lectura_ms.max(1));
        self.respuestas
            .push((fallo, u32::try_from(porcentaje).unwrap_or(u32::MAX)));
        if self.respuestas.len() > VENTANA_DE_TANTEO {
            self.respuestas.remove(0);
        }
        let fallos = self.respuestas.iter().filter(|(fallo, _)| *fallo).count();
        let mut tiempos: Vec<u32> = self.respuestas.iter().map(|(_, t)| *t).collect();
        ordenar(&mut tiempos);
        let tantea = !self.avisada
            && tiempos.len() == VENTANA_DE_TANTEO
            && fallos >= FALLOS_DE_TANTEO
            && tiempos[VENTANA_DE_TANTEO / 2] < RAPIDEZ_DE_TANTEO;
        if tantea {
            self.avisada = true;
            self.corazonada = RUEDAS_CON_CORAZONADA;
        }
        tantea
    }
}

/// Cómo están las cerraduras de un distrito para quien juega.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Zona {
    MasGuiadas,
    #[default]
    Normales,
    MasExigentes,
}

/// La zona según las últimas ruedas: `true`, a la primera y sin pistas. La idea es que se acierte así
/// entre el 70 % y el 85 % de las veces: ni aburrido ni frustrante.
pub(crate) fn zona(ultimas: &[bool]) -> Zona {
    let a_la_primera = ultimas.iter().filter(|bien| **bien).count();
    if ultimas.len() < MINIMO_PARA_LA_ZONA {
        Zona::Normales
    } else if a_la_primera * 100 < ultimas.len() * 60 {
        Zona::MasGuiadas
    } else if a_la_primera * 100 > ultimas.len() * 90 {
        Zona::MasExigentes
    } else {
        Zona::Normales
    }
}

/// El nivel que se busca para una rueda que en el contenido es de `nivel`.
pub(crate) fn nivel_buscado(nivel: Nivel, zona: Zona, dificultad: Dificultad) -> Nivel {
    let nivel = match (zona, nivel) {
        (Zona::MasGuiadas, Nivel::N3) => Nivel::N2,
        (Zona::MasGuiadas, Nivel::N2) => Nivel::N1,
        (Zona::MasExigentes, Nivel::N1) => Nivel::N2,
        (Zona::MasExigentes, Nivel::N2) => Nivel::N3,
        _ => nivel,
    };
    match (dificultad, nivel) {
        (Dificultad::Aprendiz, Nivel::N3) | (Dificultad::Maestro, Nivel::N1) => Nivel::N2,
        _ => nivel,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_nota_quien_prueba_al_azar() {
        // Seis respuestas en un segundo a retos que se leen en diez, con cuatro fallos.
        let mut sesion = Sesion::default();
        let avisos: Vec<bool> = [true, true, false, true, false, true]
            .map(|fallo| sesion.responder(fallo, 1_000, 10_000))
            .to_vec();
        assert_eq!(avisos, [false, false, false, false, false, true]);
        assert_eq!(sesion.corazonada, 3);
        // Solo una vez por sesión.
        assert!(!sesion.responder(true, 1_000, 10_000));
    }

    #[test]
    fn fallar_despues_de_leer_no_es_tantear() {
        let mut sesion = Sesion::default();
        assert!((0..10).all(|_| !sesion.responder(true, 9_000, 10_000)));
        // Ni responder deprisa y bien.
        let mut sesion = Sesion::default();
        assert!((0..10).all(|_| !sesion.responder(false, 500, 10_000)));
    }

    #[test]
    fn la_sesion_acaba_tras_media_hora_sin_jugar() {
        let mut sesion = Sesion::default();
        sesion.seguir(1_000);
        sesion.fallos_seguidos = 2;
        assert_eq!([sesion.seguir(1_002), sesion.seguir(1_030)], [2, 0]);
        assert_eq!(sesion.fallos_seguidos, 2);
        sesion.seguir(1_061);
        assert_eq!(sesion.fallos_seguidos, 0);
        // Si el reloj retrocede, también.
        sesion.fallos_seguidos = 1;
        assert_eq!((sesion.seguir(5), sesion.fallos_seguidos), (0, 0));
    }

    #[test]
    fn la_zona_sale_de_las_ultimas_ruedas() {
        let con = |bien: usize, mal: usize| zona(&[vec![true; bien], vec![false; mal]].concat());
        assert_eq!(con(0, 4), Zona::Normales); // aún es pronto
        assert_eq!(con(5, 5), Zona::MasGuiadas);
        assert_eq!(con(6, 4), Zona::Normales);
        assert_eq!(con(9, 1), Zona::Normales);
        assert_eq!(con(10, 0), Zona::MasExigentes);
    }

    #[test]
    fn la_dificultad_acota_el_nivel() {
        use Dificultad::*;
        use Nivel::*;
        assert_eq!(nivel_buscado(N3, Zona::Normales, Aprendiz), N2);
        assert_eq!(nivel_buscado(N1, Zona::Normales, Maestro), N2);
        assert_eq!(nivel_buscado(N2, Zona::MasGuiadas, Oficial), N1);
        assert_eq!(nivel_buscado(J, Zona::MasExigentes, Oficial), J);
    }
}
