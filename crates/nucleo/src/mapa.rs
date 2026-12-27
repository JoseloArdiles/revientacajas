//! Un mapa, un conjunto y una forma de ordenar que ocupan poco en el WASM (plan maestro 6.12.1).
//!
//! `BTreeMap`, `BTreeSet` y `sort` son rápidos con millones de datos, y para eso el compilador copia
//! mucho código por cada tipo que guardan: aquí eran 200 KB sin comprimir. Lo que se guarda en una
//! partida son cientos de cosas, así que basta con una lista ordenada en la que se busca partiendo por
//! la mitad.
//!
//! Se usan como los de la biblioteca estándar: las funciones se llaman igual y hacen lo mismo. La
//! excepción son `get_or_default` y `get_or_insert_with`, que allí serían `entry(...)`.
//!
//! **Rust que se ve aquí:** buscar da un `Result` que no habla de fallos: `Ok` con el sitio de la
//! clave o `Err` con el sitio en el que iría (parada 11). `K: Ord` pide claves que se puedan
//! ordenar (parada 12); por eso este mapa, al revés que un `HashMap`, se recorre siempre en el
//! mismo orden (parada 10).

use std::borrow::Borrow;
use std::ops::Index;

use json::{Error, Leer, Valor};
use serde::ser::{Serialize, Serializer};

/// Parejas de clave y valor, ordenadas por la clave y sin claves repetidas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapa<K, V>(Vec<(K, V)>);

impl<K, V> Default for Mapa<K, V> {
    fn default() -> Self {
        Mapa::new()
    }
}

impl<K, V> Mapa<K, V> {
    pub const fn new() -> Self {
        Mapa(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> Parejas<'_, K, V> {
        Parejas(self.0.iter())
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.0.iter().map(|(clave, _)| clave)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        self.0.iter().map(|(_, valor)| valor)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.0.iter_mut().map(|(_, valor)| valor)
    }

    /// Las parejas, para cambiar los valores. Las claves no se tocan: están en orden.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.0.iter_mut().map(|(clave, valor)| (&*clave, valor))
    }

    /// Se queda solo con las parejas para las que `queda` dice que sí.
    pub fn retain(&mut self, mut queda: impl FnMut(&K, &mut V) -> bool) {
        self.0.retain_mut(|(clave, valor)| queda(clave, valor));
    }
}

impl<K: Ord, V> Mapa<K, V> {
    /// `Ok` con el sitio de la clave o `Err` con el sitio en el que iría.
    fn sitio<Q: Ord + ?Sized>(&self, clave: &Q) -> Result<usize, usize>
    where
        K: Borrow<Q>,
    {
        self.0
            .binary_search_by(|(otra, _)| otra.borrow().cmp(clave))
    }

    pub fn get<Q: Ord + ?Sized>(&self, clave: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let sitio = self.sitio(clave).ok()?;
        Some(&self.0[sitio].1)
    }

    pub fn get_mut<Q: Ord + ?Sized>(&mut self, clave: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let sitio = self.sitio(clave).ok()?;
        Some(&mut self.0[sitio].1)
    }

    pub fn contains_key<Q: Ord + ?Sized>(&self, clave: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.sitio(clave).is_ok()
    }

    /// Guarda un valor. Si ya había otro con esa clave, lo devuelve.
    pub fn insert(&mut self, clave: K, valor: V) -> Option<V> {
        match self.sitio(&clave) {
            Ok(sitio) => Some(std::mem::replace(&mut self.0[sitio].1, valor)),
            Err(sitio) => {
                self.0.insert(sitio, (clave, valor));
                None
            }
        }
    }

    pub fn remove<Q: Ord + ?Sized>(&mut self, clave: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let sitio = self.sitio(clave).ok()?;
        Some(self.0.remove(sitio).1)
    }

    /// El valor de una clave. Si no estaba, guarda antes el que diga `nuevo`.
    pub fn get_or_insert_with(&mut self, clave: K, nuevo: impl FnOnce() -> V) -> &mut V {
        let sitio = match self.sitio(&clave) {
            Ok(sitio) => sitio,
            Err(sitio) => {
                self.0.insert(sitio, (clave, nuevo()));
                sitio
            }
        };
        &mut self.0[sitio].1
    }

    /// El valor de una clave. Si no estaba, guarda antes el de serie.
    pub fn get_or_default(&mut self, clave: K) -> &mut V
    where
        V: Default,
    {
        self.get_or_insert_with(clave, V::default)
    }
}

impl<K: Ord + Borrow<Q>, V, Q: Ord + ?Sized> Index<&Q> for Mapa<K, V> {
    type Output = V;

    fn index(&self, clave: &Q) -> &V {
        self.get(clave).expect("la clave está en el mapa")
    }
}

/// Lo que da `Mapa::iter`.
pub struct Parejas<'a, K, V>(std::slice::Iter<'a, (K, V)>);

impl<'a, K, V> Iterator for Parejas<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(clave, valor)| (clave, valor))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<'a, K, V> IntoIterator for &'a Mapa<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Parejas<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<K, V> IntoIterator for Mapa<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<K: Ord, V> Extend<(K, V)> for Mapa<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, parejas: I) {
        for (clave, valor) in parejas {
            self.insert(clave, valor);
        }
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for Mapa<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(parejas: I) -> Self {
        let mut mapa = Mapa::new();
        mapa.extend(parejas);
        mapa
    }
}

impl<K: Ord, V, const N: usize> From<[(K, V); N]> for Mapa<K, V> {
    fn from(parejas: [(K, V); N]) -> Self {
        parejas.into_iter().collect()
    }
}

impl<K: Serialize, V: Serialize> Serialize for Mapa<K, V> {
    fn serialize<S: Serializer>(&self, serializador: S) -> Result<S::Ok, S::Error> {
        serializador.collect_map(self)
    }
}

impl<K: Leer + Ord, V: Leer> Leer for Mapa<K, V> {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        Ok(valor.parejas()?.into_iter().collect())
    }
}

/// Cosas distintas, ordenadas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conjunto<T>(Vec<T>);

impl<T> Default for Conjunto<T> {
    fn default() -> Self {
        Conjunto::new()
    }
}

impl<T> Conjunto<T> {
    pub const fn new() -> Self {
        Conjunto(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn retain(&mut self, queda: impl FnMut(&T) -> bool) {
        self.0.retain(queda);
    }
}

impl<T: Ord> Conjunto<T> {
    fn sitio<Q: Ord + ?Sized>(&self, cosa: &Q) -> Result<usize, usize>
    where
        T: Borrow<Q>,
    {
        self.0.binary_search_by(|otra| otra.borrow().cmp(cosa))
    }

    pub fn contains<Q: Ord + ?Sized>(&self, cosa: &Q) -> bool
    where
        T: Borrow<Q>,
    {
        self.sitio(cosa).is_ok()
    }

    /// Añade algo. Devuelve `false` si ya estaba.
    pub fn insert(&mut self, cosa: T) -> bool {
        match self.sitio(&cosa) {
            Ok(_) => false,
            Err(sitio) => {
                self.0.insert(sitio, cosa);
                true
            }
        }
    }

    /// Quita algo. Devuelve `false` si no estaba.
    pub fn remove<Q: Ord + ?Sized>(&mut self, cosa: &Q) -> bool
    where
        T: Borrow<Q>,
    {
        let sitio = self.sitio(cosa);
        if let Ok(sitio) = sitio {
            self.0.remove(sitio);
        }
        sitio.is_ok()
    }
}

impl<'a, T> IntoIterator for &'a Conjunto<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<T: Ord> Extend<T> for Conjunto<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, cosas: I) {
        for cosa in cosas {
            self.insert(cosa);
        }
    }
}

impl<T: Ord> FromIterator<T> for Conjunto<T> {
    fn from_iter<I: IntoIterator<Item = T>>(cosas: I) -> Self {
        let mut conjunto = Conjunto::new();
        conjunto.extend(cosas);
        conjunto
    }
}

impl<T: Serialize> Serialize for Conjunto<T> {
    fn serialize<S: Serializer>(&self, serializador: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializador)
    }
}

impl<T: Leer + Ord> Leer for Conjunto<T> {
    fn leer(valor: &Valor) -> Result<Self, Error> {
        Ok(Vec::leer(valor)?.into_iter().collect())
    }
}

/// Ordena una lista por lo que diga `clave`, de menor a mayor. Lo que empata se queda en el orden en
/// que estaba.
///
/// Es el método de quien ordena cartas en la mano: coge la siguiente y la mete en su sitio entre las que
/// ya están ordenadas. Con miles de cosas sería lento; aquí nunca pasan de unos cientos.
pub(crate) fn ordenar_por<T, K: Ord>(lista: &mut [T], clave: impl Fn(&T) -> K) {
    for ordenadas in 1..lista.len() {
        let mut sitio = ordenadas;
        while sitio > 0 && clave(&lista[sitio]) < clave(&lista[sitio - 1]) {
            lista.swap(sitio, sitio - 1);
            sitio -= 1;
        }
    }
}

/// Ordena una lista de menor a mayor.
pub(crate) fn ordenar<T: Ord>(lista: &mut [T]) {
    for ordenadas in 1..lista.len() {
        let mut sitio = ordenadas;
        while sitio > 0 && lista[sitio] < lista[sitio - 1] {
            lista.swap(sitio, sitio - 1);
            sitio -= 1;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use proptest::prelude::*;
    use std::collections::{BTreeMap, BTreeSet};

    proptest! {
        /// Lo mismo que hacen los de la biblioteca estándar, con cualquier mezcla de altas y bajas.
        #[test]
        fn se_portan_como_los_de_la_biblioteca_estandar(
            pasos in prop::collection::vec((any::<bool>(), 0_u8..20, any::<u16>()), 0..60)
        ) {
            let (mut mapa, mut patron) = (Mapa::new(), BTreeMap::new());
            let (mut conjunto, mut otro) = (Conjunto::new(), BTreeSet::new());
            for (poner, clave, valor) in pasos {
                if poner {
                    prop_assert_eq!(mapa.insert(clave, valor), patron.insert(clave, valor));
                    prop_assert_eq!(conjunto.insert(clave), otro.insert(clave));
                } else {
                    prop_assert_eq!(mapa.remove(&clave), patron.remove(&clave));
                    prop_assert_eq!(conjunto.remove(&clave), otro.remove(&clave));
                }
                prop_assert_eq!(mapa.get(&clave), patron.get(&clave));
                prop_assert!(mapa.iter().eq(patron.iter()));
                prop_assert!(conjunto.iter().eq(otro.iter()));
            }
            *mapa.get_or_default(7) += 0;
            patron.entry(7).or_default();
            prop_assert!(mapa.iter().eq(patron.iter()));

            let json = serde_json::to_string(&mapa).unwrap();
            prop_assert_eq!(&json, &serde_json::to_string(&patron).unwrap());
            prop_assert_eq!(json::leer::<Mapa<u8, u16>>(&json).unwrap(), mapa);
            let json = serde_json::to_string(&conjunto).unwrap();
            prop_assert_eq!(json::leer::<Conjunto<u8>>(&json).unwrap(), conjunto);
        }

        #[test]
        fn ordena_y_respeta_los_empates(lista in prop::collection::vec((0_u8..5, any::<u8>()), 0..40)) {
            let (mut mia, mut patron) = (lista.clone(), lista.clone());
            ordenar_por(&mut mia, |pareja| pareja.0);
            patron.sort_by_key(|pareja| pareja.0);
            prop_assert_eq!(&mia, &patron);
            ordenar(&mut mia);
            patron.sort();
            prop_assert_eq!(mia, patron);
        }
    }
}
