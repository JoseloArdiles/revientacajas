//! Los totales de cada mes, que suma el Worker antes de que los hechos caduquen a los 180 días (WE07).

use std::fmt::Write;

use datos_uso::metricas::Minimos;
use serde::{Deserialize, Serialize};

/// Un reto, en una de sus revisiones, sumando todos los meses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Total {
    pub reto: String,
    pub revision: u32,
    /// El primer mes y el último con datos: `2027-06`.
    pub desde: String,
    pub hasta: String,
    pub aciertos: u32,
    pub casos: u32,
}

/// El apartado de los totales. Vacío si todavía no hay ningún mes sumado.
pub fn redactar(totales: &[Total], minimos: Minimos) -> String {
    let mut texto = String::new();
    let caben: Vec<&Total> = totales
        .iter()
        .filter(|t| t.casos >= minimos.ruedas)
        .collect();
    if caben.is_empty() {
        return texto;
    }
    texto.push_str("\n## Desde el principio, con los totales de cada mes\n\n");
    texto.push_str("| Reto | Revisión | Meses | A la primera |\n|---|---|---|---|\n");
    for t in caben {
        let parte = f64::from(t.aciertos) / f64::from(t.casos) * 100.0;
        let _ = writeln!(
            texto,
            "| {} | {} | {} a {} | {parte:.0} % de {} |",
            t.reto, t.revision, t.desde, t.hasta, t.casos
        );
    }
    texto
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_con_casos_de_sobra() {
        let total = |reto: &str, casos: u32| Total {
            reto: reto.into(),
            revision: 1,
            desde: "2027-06".into(),
            hasta: "2027-11".into(),
            aciertos: casos / 2,
            casos,
        };
        let texto = redactar(
            &[total("R05.1", 80), total("R05.2", 8)],
            Minimos::DATOS_DE_USO,
        );
        assert!(texto.contains("| R05.1 | 1 | 2027-06 a 2027-11 | 50 % de 80 |"));
        assert!(!texto.contains("R05.2"));
        assert_eq!(redactar(&[total("R05.2", 8)], Minimos::DATOS_DE_USO), "");
    }
}
