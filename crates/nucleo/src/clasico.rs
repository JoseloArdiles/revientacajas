//! El **modo clásico**: la caja del juego de terminal, con sus pistas `#`, `~` y `.`.
//!
//! La usa la taquilla de la estación, la primera caja del prólogo (canon c.2 y K103). Más adelante
//! la usarán la máquina del Tuerto y el proyecto final (plan 6.4.3).
//!
//! Es una **copia a propósito** de `src/caja.rs` y `src/comandos.rs`: aquel código está congelado
//! porque es material de aprendizaje, y este puede cambiar con el juego. Que las reglas sigan siendo
//! las mismas lo comprueba `tests/clasico_terminal.rs`, que juega las dos cajas a la vez.
//!
//! Aquí solo está **la caja**. Lo que la rodea en la terminal (dinero, tienda, alarmas de la noche y
//! rangos) está en `maquina.rs`, la máquina del Tuerto.
//!
//! **Rust que se ve aquí:** la combinación es un campo privado, y solo sale por
//! [`Caja::combinacion_descubierta`], cuando ya no importa (parada 9). [`calcular_pistas`] recorre
//! dos listas a la vez con `zip` (parada 15).
//!
//! ```
//! use nucleo::clasico::{Pista, calcular_pistas};
//!
//! let pistas = calcular_pistas(&[4, 8, 1, 6], &[4, 1, 9, 0]);
//! let marcas: String = pistas.iter().map(Pista::simbolo).collect();
//! assert_eq!(marcas, "#~..");
//! ```

use serde::Serialize;

use crate::azar::Azar;

/// Cuántos intentos más da el silenciador del modo clásico.
pub const INTENTOS_SILENCIADOR: u8 = 3;

/// Los tres tipos de caja del juego de terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoCaja {
    Hucha,
    Fuerte,
    Banco,
}
json::nombres! { TipoCaja { Hucha, Fuerte, Banco } }

impl TipoCaja {
    /// Cuántas cifras tiene la combinación.
    pub fn cifras(self) -> usize {
        match self {
            TipoCaja::Hucha => 3,
            TipoCaja::Fuerte => 4,
            TipoCaja::Banco => 5,
        }
    }

    /// Intentos antes de que salte la alarma.
    pub fn intentos(self) -> u8 {
        match self {
            TipoCaja::Hucha => 6,
            TipoCaja::Fuerte => 7,
            TipoCaja::Banco => 8,
        }
    }
}

/// Lo que dice la cerradura de cada cifra que pruebas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Pista {
    /// `#`: la cifra está en su sitio.
    EnSuSitio,
    /// `~`: la cifra está en la combinación, pero en otro sitio.
    EnOtroSitio,
    /// `.`: la cifra no está.
    NoEsta,
}
json::nombres! { Pista { EnSuSitio, EnOtroSitio, NoEsta } }

impl Pista {
    /// Como se escribe en la terminal.
    pub fn simbolo(&self) -> char {
        match self {
            Pista::EnSuSitio => '#',
            Pista::EnOtroSitio => '~',
            Pista::NoEsta => '.',
        }
    }
}

/// Compara la combinación secreta con un intento y da una pista por cifra.
///
/// Las dos listas tienen que medir lo mismo; [`leer_combinacion`] lo garantiza.
pub fn calcular_pistas(combinacion: &[u8], intento: &[u8]) -> Vec<Pista> {
    combinacion
        .iter()
        .zip(intento)
        .map(|(correcta, probada)| {
            if probada == correcta {
                Pista::EnSuSitio
            } else if combinacion.contains(probada) {
                Pista::EnOtroSitio
            } else {
                Pista::NoEsta
            }
        })
        .collect()
}

/// Convierte lo que se ha tecleado en una lista de cifras: `"4 8 2"` y `"482"` valen lo mismo.
///
/// Si no vale, el error es una frase para quien juega. Son las reglas de la terminal: la longitud
/// justa, solo cifras y ninguna repetida.
pub fn leer_combinacion(texto: &str, longitud: usize) -> Result<Vec<u8>, String> {
    let mut cifras: Vec<u8> = Vec::new();
    for letra in texto.trim().chars().filter(|c| *c != ' ') {
        let Some(cifra) = letra.to_digit(10) else {
            return Err(format!("«{letra}» no es una cifra."));
        };
        let cifra = cifra as u8; // `to_digit(10)` da de 0 a 9: siempre cabe
        if cifras.contains(&cifra) {
            return Err(format!(
                "El {cifra} está repetido. Las combinaciones nunca repiten cifras."
            ));
        }
        cifras.push(cifra);
    }
    if cifras.is_empty() {
        return Err("No has escrito nada.".into());
    }
    if cifras.len() != longitud {
        return Err(format!(
            "Esta caja tiene {longitud} cifras y has escrito {}.",
            cifras.len()
        ));
    }
    Ok(cifras)
}

/// Un intento ya hecho, con sus pistas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Intento {
    pub cifras: Vec<u8>,
    pub pistas: Vec<Pista>,
}
json::campos! { Intento { cifras, pistas } }

/// Cómo va la caja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Situacion {
    EnJuego,
    Abierta,
    /// Se acabaron los intentos.
    Alarma,
}

/// Una caja clásica en juego.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Caja {
    tipo: TipoCaja,
    /// Sin `pub`, como en la terminal: nadie de fuera puede mirarla antes de tiempo.
    combinacion: Vec<u8>,
    intentos_restantes: u8,
    intentos: Vec<Intento>,
    /// Posiciones que ya ha revelado el estetoscopio.
    reveladas: Vec<usize>,
}
json::campos! { Caja { tipo, combinacion, intentos_restantes, intentos, reveladas } }

impl Caja {
    /// Una caja con una combinación al azar, sin cifras repetidas.
    pub fn nueva(tipo: TipoCaja, azar: &mut Azar) -> Caja {
        // El mismo truco que en la terminal: barajar 0, 1, 2... 9 y quedarse con las primeras.
        let mut cifras: Vec<u8> = (0..10).collect();
        azar.barajar(&mut cifras);
        cifras.truncate(tipo.cifras());
        Caja::cerrada(tipo, cifras)
    }

    /// Una caja con la combinación dada, escrita como la teclearía quien juega.
    pub fn con_combinacion(tipo: TipoCaja, combinacion: &str) -> Result<Caja, String> {
        Ok(Caja::cerrada(
            tipo,
            leer_combinacion(combinacion, tipo.cifras())?,
        ))
    }

    fn cerrada(tipo: TipoCaja, combinacion: Vec<u8>) -> Caja {
        Caja {
            tipo,
            combinacion,
            intentos_restantes: tipo.intentos(),
            intentos: Vec::new(),
            reveladas: Vec::new(),
        }
    }

    /// Prueba una combinación ya leída con [`leer_combinacion`]. Gasta un intento.
    ///
    /// Devuelve `None`, sin gastar nada, si la caja ya no está en juego o si `cifras` no mide lo que
    /// la combinación.
    pub fn probar(&mut self, cifras: Vec<u8>) -> Option<&Intento> {
        if self.situacion() != Situacion::EnJuego || cifras.len() != self.combinacion.len() {
            return None;
        }
        let pistas = calcular_pistas(&self.combinacion, &cifras);
        self.intentos_restantes -= 1;
        self.intentos.push(Intento { cifras, pistas });
        self.intentos.last()
    }

    /// El estetoscopio revela una cifra que no se conocía: su posición (desde 0) y cuál es.
    /// Devuelve `None` si ya estaban todas reveladas.
    pub fn usar_estetoscopio(&mut self, azar: &mut Azar) -> Option<(usize, u8)> {
        let ocultas: Vec<usize> = (0..self.combinacion.len())
            .filter(|posicion| !self.reveladas.contains(posicion))
            .collect();
        if ocultas.is_empty() {
            return None;
        }
        let elegida = *azar.elegir(&ocultas);
        self.reveladas.push(elegida);
        Some((elegida, self.combinacion[elegida]))
    }

    /// El silenciador da [`INTENTOS_SILENCIADOR`] intentos más.
    pub fn poner_silenciador(&mut self) {
        self.intentos_restantes = self.intentos_restantes.saturating_add(INTENTOS_SILENCIADOR);
    }

    /// Se calcula cada vez, sin guardarla: así no puede contradecir a los intentos.
    pub fn situacion(&self) -> Situacion {
        let acertada = self
            .intentos
            .last()
            .is_some_and(|i| i.cifras == self.combinacion);
        if acertada {
            Situacion::Abierta
        } else if self.intentos_restantes == 0 {
            Situacion::Alarma
        } else {
            Situacion::EnJuego
        }
    }

    pub fn cifras(&self) -> usize {
        self.combinacion.len()
    }

    /// Las cifras que ha dicho el estetoscopio, en su sitio.
    pub fn reveladas(&self) -> Vec<Option<u8>> {
        (0..self.combinacion.len())
            .map(|n| self.reveladas.contains(&n).then(|| self.combinacion[n]))
            .collect()
    }

    pub fn intentos(&self) -> &[Intento] {
        &self.intentos
    }

    pub fn intentos_restantes(&self) -> u8 {
        self.intentos_restantes
    }

    /// La combinación secreta, solo cuando ya no importa: con la caja abierta o tras la alarma.
    pub fn combinacion_descubierta(&self) -> Option<&[u8]> {
        (self.situacion() != Situacion::EnJuego).then_some(self.combinacion.as_slice())
    }

    /// ¿Tiene sentido esta caja? Se comprueba al cargar una partida guardada: el archivo pudo
    /// dañarse o editarse a mano, y una combinación más corta rompería el juego más tarde.
    pub(crate) fn es_valida(&self) -> bool {
        let sin_repetir = |cifras: &[u8]| {
            cifras.len() == self.tipo.cifras()
                && cifras
                    .iter()
                    .enumerate()
                    .all(|(i, c)| *c <= 9 && !cifras[..i].contains(c))
        };
        sin_repetir(&self.combinacion)
            && self.reveladas.iter().all(|p| *p < self.combinacion.len())
            && self.intentos.iter().all(|i| {
                sin_repetir(&i.cifras) && i.pistas == calcular_pistas(&self.combinacion, &i.cifras)
            })
    }
}

/// Las pruebas del juego de terminal, copiadas con la mecánica (plan 6.4.3), y las de lo nuevo.
#[cfg(test)]
mod pruebas {
    use super::Pista::*;
    use super::*;

    #[test]
    fn todo_correcto() {
        assert_eq!(calcular_pistas(&[1, 2, 3], &[1, 2, 3]), [EnSuSitio; 3]);
    }

    #[test]
    fn cifras_cambiadas_de_sitio() {
        assert_eq!(calcular_pistas(&[1, 2, 3], &[3, 1, 2]), [EnOtroSitio; 3]);
    }

    #[test]
    fn mezcla_de_pistas() {
        assert_eq!(
            calcular_pistas(&[4, 8, 1, 6], &[4, 1, 9, 0]),
            [EnSuSitio, EnOtroSitio, NoEsta, NoEsta]
        );
    }

    #[test]
    fn la_caja_nueva_no_repite_cifras() {
        for semilla in 0..500 {
            let caja = Caja::nueva(TipoCaja::Banco, &mut Azar::desde_semilla(semilla));
            assert!(caja.es_valida(), "semilla {semilla}: {caja:?}");
        }
    }

    #[test]
    fn probar_la_combinacion_correcta_abre_la_caja() {
        let mut caja = Caja::con_combinacion(TipoCaja::Fuerte, "4816").unwrap();
        caja.probar(vec![6, 1, 8, 4]).unwrap();
        assert_eq!(caja.situacion(), Situacion::EnJuego);
        assert_eq!(caja.combinacion_descubierta(), None);
        caja.probar(vec![4, 8, 1, 6]).unwrap();
        assert_eq!(caja.situacion(), Situacion::Abierta);
        assert_eq!(caja.intentos_restantes(), TipoCaja::Fuerte.intentos() - 2);
        assert_eq!(caja.intentos().len(), 2);
        assert_eq!(caja.combinacion_descubierta(), Some(&[4, 8, 1, 6][..]));
    }

    #[test]
    fn el_estetoscopio_se_agota() {
        let mut azar = Azar::desde_semilla(1);
        let mut caja = Caja::con_combinacion(TipoCaja::Hucha, "482").unwrap();
        // Una hucha tiene 3 cifras: 3 usos funcionan, el cuarto no.
        let mut oidas: Vec<_> = (0..3)
            .map(|_| caja.usar_estetoscopio(&mut azar).unwrap())
            .collect();
        oidas.sort();
        assert_eq!(oidas, [(0, 4), (1, 8), (2, 2)]);
        assert_eq!(caja.usar_estetoscopio(&mut azar), None);
    }

    #[test]
    fn sin_intentos_salta_la_alarma_y_ya_no_se_puede_probar() {
        let mut caja = Caja::con_combinacion(TipoCaja::Hucha, "482").unwrap();
        for _ in 0..6 {
            caja.probar(vec![1, 3, 5]).unwrap();
        }
        assert_eq!(caja.situacion(), Situacion::Alarma);
        assert_eq!(caja.combinacion_descubierta(), Some(&[4, 8, 2][..]));
        assert_eq!(caja.probar(vec![4, 8, 2]), None);
        assert_eq!(caja.intentos().len(), 6);
    }

    #[test]
    fn acertar_con_el_ultimo_intento_abre() {
        let mut caja = Caja::con_combinacion(TipoCaja::Hucha, "482").unwrap();
        for _ in 0..5 {
            caja.probar(vec![1, 3, 5]).unwrap();
        }
        caja.probar(vec![4, 8, 2]).unwrap();
        assert_eq!(caja.intentos_restantes(), 0);
        assert_eq!(caja.situacion(), Situacion::Abierta);
    }

    #[test]
    fn el_silenciador_da_tres_intentos() {
        let mut caja = Caja::con_combinacion(TipoCaja::Hucha, "482").unwrap();
        caja.poner_silenciador();
        assert_eq!(caja.intentos_restantes(), 9);
    }

    #[test]
    fn leer_admite_espacios_y_explica_lo_que_no_vale() {
        assert_eq!(leer_combinacion(" 4 8 2 ", 3), Ok(vec![4, 8, 2]));
        let error = |texto| leer_combinacion(texto, 3).unwrap_err();
        assert_eq!(error("48"), "Esta caja tiene 3 cifras y has escrito 2.");
        assert_eq!(error("4a2"), "«a» no es una cifra.");
        assert!(error("442").starts_with("El 4 está repetido."));
        assert_eq!(error("  "), "No has escrito nada.");
    }

    #[test]
    fn una_caja_manipulada_no_es_valida() {
        let caja = Caja::con_combinacion(TipoCaja::Hucha, "482").unwrap();
        let mut corta = caja.clone();
        corta.combinacion.pop();
        assert!(caja.es_valida());
        assert!(!corta.es_valida());
    }
}
