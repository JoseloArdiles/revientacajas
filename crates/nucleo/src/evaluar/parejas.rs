//! La subsecuencia común más larga: lo que dos listas tienen en común sin cambiar el orden.
//!
//! La usa `salida`, para poner dos salidas una al lado de la otra, y `ordenar`, para saber qué
//! líneas están bien puestas. Prueba todas las formas de emparejar, pero cada cuenta se hace una
//! sola vez y se guarda en una tabla.
//!
//! **Rust que se ve aquí:** no recibe las listas, sino un *closure* que dice si dos elementos valen
//! lo mismo. Por eso sirve igual para líneas que para letras (parada 15).

/// Empareja los elementos de una lista de `n` con los de otra de `m`, todos los que se pueda y sin
/// que se crucen. `iguales(i, j)` dice si el `i` de la primera vale como el `j` de la segunda.
///
/// ```text
/// t r e n
///   | |
///   r e d      ->  [(1, 0), (2, 1)]
/// ```
pub(super) fn parejas(
    n: usize,
    m: usize,
    iguales: impl Fn(usize, usize) -> bool,
) -> Vec<(usize, usize)> {
    // `largo(i, j)`: cuántas parejas salen, como mucho, de `i` y `j` en adelante. Se rellena desde el
    // final, porque cada casilla se calcula con las de después.
    let ancho = m + 1;
    let mut largo = vec![0u32; (n + 1) * ancho];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            largo[i * ancho + j] = if iguales(i, j) {
                largo[(i + 1) * ancho + j + 1] + 1
            } else {
                largo[(i + 1) * ancho + j].max(largo[i * ancho + j + 1])
            };
        }
    }
    let mut lista = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if iguales(i, j) {
            lista.push((i, j));
            (i, j) = (i + 1, j + 1);
        } else if largo[(i + 1) * ancho + j] >= largo[i * ancho + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    lista
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn empareja_lo_que_puede_sin_cruzarse() {
        let de = |a: &str, b: &str| {
            let (a, b) = (a.as_bytes(), b.as_bytes());
            parejas(a.len(), b.len(), |i, j| a[i] == b[j])
        };
        assert_eq!(de("tren", "red"), [(1, 0), (2, 1)]);
        assert_eq!(de("abc", "abc"), [(0, 0), (1, 1), (2, 2)]);
        assert_eq!(de("abcd", "bcda"), [(1, 0), (2, 1), (3, 2)]);
        assert_eq!(de("", "abc"), []);
    }
}
