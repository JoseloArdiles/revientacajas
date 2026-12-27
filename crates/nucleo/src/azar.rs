//! El azar del juego: un generador **determinista**.
//!
//! La semilla llega una sola vez, al crear la partida (la web la saca de `crypto.getRandomValues`).
//! A partir de ahí todo sale de ella: con la misma semilla y las mismas acciones, la partida es
//! siempre la misma, así que un problema se puede reproducir (plan maestro 6.3.1 y 6.5.2).
//!
//! El algoritmo es *SplitMix64*: un contador que avanza a saltos fijos y una mezcla de bits. Su
//! estado es un solo número, que se guarda con la partida. No sirve para criptografía; para barajar
//! cifras y elegir variantes, sobra.
//!
//! **Rust que se ve aquí:** `barajar` cambia la lista de quien llama sin quedársela, a través de un
//! préstamo `&mut [T]` (parada 6), y vale para listas de cualquier cosa porque `T` es un genérico
//! (parada 12).

use serde::Serialize;

/// El generador. Se guarda con la partida como un número: el estado de este momento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Azar(u64);
json::envoltura!(Azar);

impl Azar {
    /// Con la misma semilla, la serie es siempre la misma.
    pub fn desde_semilla(semilla: u64) -> Azar {
        Azar(semilla)
    }

    /// El siguiente número de la serie.
    ///
    /// Las constantes son las del algoritmo publicado: si se cambian, las partidas guardadas ya no
    /// se reproducen igual (lo vigila la prueba `la_serie_es_la_de_splitmix64`).
    pub fn siguiente(&mut self) -> u64 {
        // `wrapping_*`: si la cuenta no cabe en 64 bits, da la vuelta en vez de ser un error.
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Un número de `0` a `limite - 1`, todos igual de probables.
    ///
    /// `siguiente() % limite` a secas favorecería un poco a los números bajos: por eso se descartan
    /// los valores del final que no completan una vuelta entera.
    pub fn menor_que(&mut self, limite: usize) -> usize {
        assert!(limite > 0, "no se puede elegir entre cero opciones");
        let limite = limite as u64;
        let sobran = (u64::MAX % limite + 1) % limite;
        loop {
            let numero = self.siguiente();
            if numero <= u64::MAX - sobran {
                return (numero % limite) as usize;
            }
        }
    }

    /// Uno de los elementos de la lista, que no puede estar vacía.
    pub fn elegir<'a, T>(&mut self, lista: &'a [T]) -> &'a T {
        &lista[self.menor_que(lista.len())]
    }

    /// Baraja la lista (Fisher-Yates): recorre las posiciones desde el final y cambia cada una por
    /// otra elegida entre ella y las anteriores.
    pub fn barajar<T>(&mut self, lista: &mut [T]) {
        for i in (1..lista.len()).rev() {
            let j = self.menor_que(i + 1);
            lista.swap(i, j);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_serie_es_la_de_splitmix64() {
        // Valores de referencia publicados para la semilla 1234567.
        let mut azar = Azar::desde_semilla(1_234_567);
        assert_eq!(azar.siguiente(), 6_457_827_717_110_365_317);
        assert_eq!(azar.siguiente(), 3_203_168_211_198_807_973);
        assert_eq!(azar.siguiente(), 9_817_491_932_198_370_423);
    }

    #[test]
    fn menor_que_no_se_sale_y_llega_a_todos() {
        let mut azar = Azar::desde_semilla(7);
        let mut veces = [0u32; 6];
        for _ in 0..6_000 {
            veces[azar.menor_que(6)] += 1;
        }
        // Unas 1000 veces cada uno. El margen es muy ancho: solo caza un reparto roto.
        assert!(veces.iter().all(|v| (800..1200).contains(v)), "{veces:?}");
    }

    #[test]
    fn barajar_no_pierde_ni_repite() {
        let mut azar = Azar::desde_semilla(42);
        let mut lista: Vec<u32> = (0..10).collect();
        azar.barajar(&mut lista);
        assert_ne!(lista, (0..10).collect::<Vec<_>>());
        lista.sort();
        assert_eq!(lista, (0..10).collect::<Vec<_>>());
    }
}
