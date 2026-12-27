//! El presupuesto de tiempo de una lámina (plan 7.6.9): resolverla y colocar todos sus pasos, en 20 ms como mucho.
//!
//! De cada lámina se toma la mediana de varias medidas: si el equipo está ocupado con otra cosa, alguna sale mal y no
//! dice nada del código. Se cumple hasta sin optimizar, así que aquí hay margen de sobra: el WASM de la web va optimizado.

mod comun;

use std::time::{Duration, Instant};

use comun::guiones;
use memoria::{Guion, preparar};

const TOPE: Duration = Duration::from_millis(20);
const VECES: usize = 9;

fn mediana(mut medidas: Vec<Duration>) -> Duration {
    medidas.sort();
    medidas[medidas.len() / 2]
}

fn lo_que_tarda(guion: &Guion, ancho: i32) -> Duration {
    let medir = |_| {
        let empieza = Instant::now();
        let lamina = preparar(guion, ancho).expect("un guion del juego");
        let tarda = empieza.elapsed();
        assert!(!lamina.pasos.is_empty());
        tarda
    };
    mediana((0..VECES).map(medir).collect())
}

#[test]
fn preparar_una_lamina_cabe_en_su_presupuesto() {
    let mut medidas = Vec::new();
    for (nombre, guion) in guiones() {
        // Los dos anchos que pide la web.
        for ancho in [320, 480] {
            medidas.push((lo_que_tarda(&guion, ancho), format!("{nombre} a {ancho}")));
        }
    }
    medidas.sort();
    let normal = medidas[medidas.len() / 2].0;
    let (peor, cual) = medidas.last().unwrap();
    println!(
        "{} láminas: lo normal, {normal:?}; la que más, {peor:?} ({cual})",
        medidas.len()
    );
    assert!(*peor <= TOPE, "{cual} tarda {peor:?} y tiene {TOPE:?}");
}
