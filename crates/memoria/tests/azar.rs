//! Programas al azar contra el `rustc` de verdad (plan 6.9.4).
//!
//! Los casos escritos a mano prueban lo que a alguien se le ocurrió. Aquí un generador
//! (`comun/programas.rs`) escribe programas que respetan los tipos pero no la propiedad ni los
//! préstamos, cada uno con su guion, y se exige que el comprobador de juguete y `rustc` estén de
//! acuerdo: si compila, para los dos; si tiene un error, el mismo, en la misma línea y con las mismas
//! relacionadas.
//!
//! El azar siempre es el mismo, para que un fallo se pueda repetir. `AZAR=5000` prueba más, y `SEMILLA=7`,
//! otros.

mod comun;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use comun::programas::{CABECERA, programa};
use comun::{Azar, rustc};
use memoria::verificar::veredicto_del_comprobador;
use memoria::{Guion, Veredicto, resolver};

#[test]
fn rustc_da_la_razon_al_comprobador() {
    let Some(rustc) = rustc() else { return };
    let cuantos: usize = std::env::var("AZAR").map_or(80, |n| n.parse().expect("un número"));
    let semilla = std::env::var("SEMILLA").map_or(6, |n| n.parse().expect("un número"));
    let mut azar = Azar::nuevo(semilla);
    let guiones: Vec<Guion> = (0..cuantos).map(|_| programa(&mut azar)).collect();
    let siguiente = AtomicUsize::new(0);
    let compilan = AtomicUsize::new(0);
    let varios = AtomicUsize::new(0);
    let reconocidos = AtomicUsize::new(0);
    let fallos = Mutex::new(Vec::new());
    std::thread::scope(|hilos| {
        for _ in 0..5 {
            hilos.spawn(|| {
                while let Some(guion) = guiones.get(siguiente.fetch_add(1, Ordering::Relaxed)) {
                    let real = comun::rustc_dice(&rustc, &guion.codigo);
                    let juguete = match resolver(guion) {
                        Ok(r) => veredicto_del_comprobador(&r),
                        Err(e) => {
                            let texto = format!("{e}\n{}", numerado(&guion.codigo));
                            fallos.lock().unwrap().push(texto);
                            continue;
                        }
                    };
                    let de_acuerdo = match (&juguete, &real) {
                        (Veredicto::Compila, Veredicto::Compila) => {
                            compilan.fetch_add(1, Ordering::Relaxed);
                            true
                        }
                        (Veredicto::NoCompila(j), Veredicto::NoCompila(r)) => {
                            if r.len() > 1 {
                                // Un guion declara un solo error. Con varios, basta con que ninguno
                                // de los dos lo dé por bueno; se cuenta cuántos se reconocen.
                                varios.fetch_add(1, Ordering::Relaxed);
                                reconocidos
                                    .fetch_add(usize::from(r.contains(&j[0])), Ordering::Relaxed);
                                true
                            } else {
                                r == j
                            }
                        }
                        _ => false,
                    };
                    if !de_acuerdo {
                        fallos.lock().unwrap().push(format!(
                            "el juguete dice «{}» y rustc, «{}»:\n{}",
                            juguete.describir(),
                            real.describir(),
                            numerado(&guion.codigo)
                        ));
                    }
                }
            });
        }
    });
    let compilan = compilan.into_inner();
    let mut fallos = fallos.into_inner().unwrap();
    fallos.sort_by_key(String::len);
    println!(
        "{cuantos} programas: {compilan} compilan y {varios:?} tienen varios errores ({reconocidos:?} con el del juguete entre ellos)"
    );
    assert!(
        fallos.is_empty(),
        "{} de {cuantos} no coinciden. Los más cortos:\n\n{}",
        fallos.len(),
        fallos[..fallos.len().min(8)].join("\n\n")
    );
    // Si casi todos compilaran, o casi ninguno, la prueba no probaría nada.
    assert!(compilan * 20 > cuantos && compilan * 20 < cuantos * 19);
}

fn numerado(codigo: &str) -> String {
    codigo
        .lines()
        .enumerate()
        .skip(CABECERA.len() - 1)
        .map(|(n, l)| format!("{:>3} {l}", n + 1))
        .collect::<Vec<_>>()
        .join("\n")
}
