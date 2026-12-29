//! Uno cada vez, y siempre se puede parar.
//!
//! Mientras se escribe, el taller comprueba el código cada poco. Si llega una comprobación nueva, la
//! anterior ya no interesa: se para y entra la nueva. Así nunca hay dos `rustc` a la vez (plan
//! 6.10.3). «Parar la compilación» usa lo mismo.
//!
//! ```
//! use taller::turnos::Turnos;
//!
//! let turnos = Turnos::default();
//! let turno = turnos.entrar();
//! assert!(!turno.testigo().parado());
//! turnos.parar(); // el botón «Parar»
//! assert!(turno.testigo().parado());
//! ```

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Dice a un trabajo en marcha que lo deje. Las copias comparten el mismo aviso.
#[derive(Debug, Clone, Default)]
pub struct Testigo(Arc<AtomicBool>);

impl Testigo {
    pub fn parar(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn parado(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// La puerta del taller: solo pasa uno.
#[derive(Debug, Default)]
pub struct Turnos {
    /// El testigo de quien entró el último.
    actual: Mutex<Testigo>,
    /// Lo tiene cogido quien está dentro.
    puerta: Mutex<()>,
}

/// Mientras exista, nadie más está dentro.
pub struct Turno<'a> {
    testigo: Testigo,
    _dentro: MutexGuard<'a, ()>,
}

impl Turno<'_> {
    pub fn testigo(&self) -> &Testigo {
        &self.testigo
    }
}

impl Turnos {
    /// Para a quien esté dentro, espera a que salga y entra. Si mientras espera llega otro, sale de la
    /// cola con el testigo ya parado: su trabajo ni empieza.
    pub fn entrar(&self) -> Turno<'_> {
        let testigo = Testigo::default();
        // Un hilo que entró en pánico no estropea estos datos: se sigue con ellos.
        let anterior = std::mem::replace(
            &mut *self.actual.lock().unwrap_or_else(PoisonError::into_inner),
            testigo.clone(),
        );
        anterior.parar();
        Turno {
            testigo,
            _dentro: self.puerta.lock().unwrap_or_else(PoisonError::into_inner),
        }
    }

    /// Para a quien esté dentro, sin que entre nadie.
    pub fn parar(&self) {
        self.actual
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .parar();
    }
}

#[cfg(test)]
mod pruebas {
    use std::time::Duration;

    use super::*;

    #[test]
    fn el_nuevo_para_al_anterior_y_espera_a_que_salga() {
        let turnos = Turnos::default();
        std::thread::scope(|hilos| {
            let primero = turnos.entrar();
            let segundo = hilos.spawn(|| turnos.entrar().testigo().parado());
            while !primero.testigo().parado() {
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(!segundo.is_finished(), "entró sin esperar");
            drop(primero);
            assert!(!segundo.join().unwrap(), "el nuevo no tiene por qué parar");
        });
    }
}
