//! Las etapas con `rand` en el taller (encargos T14, plan 6.10.5 y canon K82).
//!
//! Con `rustc` directo no hay forma de enlazar `rand`, y con Cargo tampoco sin Build Tools: sus
//! dependencias `zerocopy` y `getrandom` tienen `build.rs`, que se compila para el propio Windows y
//! necesita el enlazador de MSVC. Por eso **la copia de la etapa que recibe el jugador** cambia
//! `rand` por un módulo `azar` de unas 20 líneas con las mismas llamadas que usa la etapa
//! (`rand::rng()`, `Rng::random_range` y `seq::SliceRandom::shuffle`).
//!
//! El cambio es mínimo a propósito: `rand::` pasa a ser `azar::` y el módulo va **al final**, así
//! que ninguna línea de la etapa se mueve. La semilla sale del número de prueba (el primer
//! argumento del programa): con el mismo número, la misma partida; así las pruebas no fallan «a
//! veces».

/// El módulo `azar` que se añade al final de la copia. Un generador *xorshift* de 64 bits: no
/// sirve para criptografía, pero para barajar dígitos sobra.
pub const MODULO_AZAR: &str = r#"
// ---- Módulo `azar`: sustituye a `rand` en el taller, que compila sin Cargo ----
// Un generador xorshift. La semilla es el número de prueba (el primer argumento):
// con el mismo número, la misma partida.
mod azar {
    use std::ops::{Range, RangeInclusive};
    use std::sync::atomic::{AtomicU64, Ordering};
    static ESTADO: AtomicU64 = AtomicU64::new(0);
    fn siguiente() -> u64 {
        let mut x = ESTADO.load(Ordering::Relaxed);
        if x == 0 {
            let prueba: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(0);
            x = prueba.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        ESTADO.store(x, Ordering::Relaxed);
        x
    }
    pub struct Generador;
    pub fn rng() -> Generador {
        Generador
    }
    // Los rangos que usan las etapas: `120..=200` (u32) y `0..n` (usize).
    pub trait Rango {
        type Valor;
        fn elegir(self) -> Self::Valor;
    }
    impl Rango for RangeInclusive<u32> {
        type Valor = u32;
        fn elegir(self) -> u32 {
            self.start() + (siguiente() % u64::from(self.end() - self.start() + 1)) as u32
        }
    }
    impl Rango for Range<usize> {
        type Valor = usize;
        fn elegir(self) -> usize {
            self.start + (siguiente() % (self.end - self.start) as u64) as usize
        }
    }
    pub trait Rng {
        fn random_range<R: Rango>(&mut self, rango: R) -> R::Valor {
            rango.elegir()
        }
    }
    impl Rng for Generador {}
    pub mod seq {
        use super::Rango;
        pub trait SliceRandom {
            fn shuffle(&mut self, generador: &mut super::Generador);
        }
        impl<T> SliceRandom for [T] {
            fn shuffle(&mut self, _generador: &mut super::Generador) {
                for i in (1..self.len()).rev() {
                    self.swap(i, (0..i + 1).elegir());
                }
            }
        }
    }
}
"#;

/// La copia de una etapa con `rand` que compila en el taller: `rand::` → `azar::` y el módulo
/// [`MODULO_AZAR`] al final. Las líneas de la etapa no se mueven.
///
/// Dentro de un módulo (`mod caja { use rand::Rng; ... }`, como en la etapa 09) el cambio es a
/// `crate::azar::`: `rand` es un *crate* externo y se ve desde cualquier módulo, pero `azar` es un
/// módulo de la raíz y desde dentro de otro módulo hay que nombrarlo por su ruta completa.
pub fn copia_con_azar(etapa: &str) -> String {
    let dentro_de_modulos = cuerpos_de_modulos(etapa);
    let mut copia = String::with_capacity(etapa.len() + MODULO_AZAR.len());
    let mut posicion = 0;
    for (inicio, _) in etapa.match_indices("rand::") {
        copia.push_str(&etapa[posicion..inicio]);
        if dentro_de_modulos.iter().any(|r| r.contains(&inicio)) {
            copia.push_str("crate::azar::");
        } else {
            copia.push_str("azar::");
        }
        posicion = inicio + "rand::".len();
    }
    copia.push_str(&etapa[posicion..]);
    if !copia.ends_with('\n') {
        copia.push('\n');
    }
    copia.push_str(MODULO_AZAR);
    copia
}

/// Los trozos del código (en bytes) que están dentro del cuerpo de un `mod nombre { ... }`.
fn cuerpos_de_modulos(codigo: &str) -> Vec<std::ops::Range<usize>> {
    fn recorrer(items: &[syn::Item], rangos: &mut Vec<std::ops::Range<usize>>) {
        for item in items {
            if let syn::Item::Mod(modulo) = item
                && let Some((llaves, contenido)) = &modulo.content
            {
                rangos.push(
                    llaves.span.open().byte_range().end..llaves.span.close().byte_range().start,
                );
                recorrer(contenido, rangos);
            }
        }
    }
    let mut rangos = Vec::new();
    if let Ok(archivo) = syn::parse_str::<syn::File>(codigo) {
        recorrer(&archivo.items, &mut rangos);
    }
    // Ver `propias::preparar`: soltar la copia del texto que guarda `syn`.
    proc_macro2::extra::invalidate_current_thread_spans();
    rangos
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_copia_no_mueve_las_lineas_y_pasa_el_prefiltro() {
        let etapa =
            "use rand::Rng;\nfn main() {\n    let n = rand::rng().random_range(1..=6);\n}\n";
        let copia = copia_con_azar(etapa);
        assert!(copia.starts_with(
            "use azar::Rng;\nfn main() {\n    let n = azar::rng().random_range(1..=6);\n}\n"
        ));
        assert_eq!(crate::prefiltro::revisar(&copia), Ok(()));
        // Dentro de un módulo, con la ruta completa.
        let etapa = "mod caja {\n    use rand::Rng;\n}\nuse rand::seq::SliceRandom;\n";
        assert!(copia_con_azar(etapa).starts_with(
            "mod caja {\n    use crate::azar::Rng;\n}\nuse azar::seq::SliceRandom;\n"
        ));
        // El plan dice «unas 20 líneas»; con las dos formas de rango que usan las etapas y el
        // formato de `rustfmt` son algo más. Que no crezca sin darse cuenta.
        let lineas = MODULO_AZAR
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("//"))
            .count();
        assert!(lineas <= 60, "{lineas} líneas");
    }
}
