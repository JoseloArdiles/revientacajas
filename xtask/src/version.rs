//! La versión del juego (plan 7.8.4): un solo número, en `[workspace.package]` del `Cargo.toml` de la raíz.
//! De ahí la toman los crates, el instalador de Windows y la interfaz, que se la pregunta al núcleo.
//!
//! El juego de terminal no cuenta: se queda en la 0.1.0.
//!
//! **Rust que se ve aquí:** dos *traits* de la biblioteca estándar. Con `FromStr`, un texto se
//! convierte en [`Version`] con `parse`; con `Display`, una [`Version`] se escribe con `{}`
//! (parada 12).

use std::fmt;
use std::str::FromStr;

/// `0.MENOR.PARCHE`, o `0.MENOR.PARCHE-pre.N` en las versiones internas. Se ordenan como en Cargo: una
/// previa va antes que la suya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    numeros: [u32; 3],
    previa: Option<u32>,
}

impl Version {
    fn orden(&self) -> ([u32; 3], u32) {
        (self.numeros, self.previa.unwrap_or(u32::MAX))
    }

    /// ¿Va después de `otra`? Lo que ya está instalado solo se actualiza a una versión mayor.
    pub fn sigue_a(&self, otra: &Version) -> bool {
        self.orden() > otra.orden()
    }
}

impl FromStr for Version {
    type Err = String;

    fn from_str(texto: &str) -> Result<Version, String> {
        // Sin ceros delante, que en otra parte se leerían como otro número.
        let numero = |t: &str| t.parse::<u32>().ok().filter(|n| n.to_string() == t);
        let leer = || {
            let (principal, previa) = match texto.split_once("-pre.") {
                Some((principal, n)) => (principal, Some(numero(n)?)),
                None => (texto, None),
            };
            let numeros: Vec<u32> = principal.split('.').map(numero).collect::<Option<_>>()?;
            let numeros = numeros.try_into().ok()?;
            Some(Version { numeros, previa })
        };
        leer().ok_or_else(|| {
            format!(
                "«{texto}» no es una versión: se escribe como 0.2.0 o, si es interna, 0.2.0-pre.1"
            )
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let [mayor, menor, parche] = self.numeros;
        write!(f, "{mayor}.{menor}.{parche}")?;
        match self.previa {
            Some(n) => write!(f, "-pre.{n}"),
            None => Ok(()),
        }
    }
}

/// Dónde está el número dentro del `Cargo.toml` de la raíz, sin las comillas.
fn hueco(cargo: &str) -> Result<std::ops::Range<usize>, String> {
    let buscar = || {
        let seccion = cargo.find("[workspace.package]")?;
        let final_ = cargo[seccion + 1..].find("\n[").map(|n| seccion + 1 + n);
        let texto = &cargo[seccion..final_.unwrap_or(cargo.len())];
        let empieza = texto.find("\nversion = \"")? + "\nversion = \"".len();
        let acaba = empieza + texto[empieza..].find('"')?;
        Some(seccion + empieza..seccion + acaba)
    };
    buscar()
        .ok_or("no encuentro la versión en [workspace.package] del Cargo.toml de la raíz".into())
}

/// La que hay.
pub fn leer(cargo: &str) -> Result<Version, String> {
    cargo[hueco(cargo)?].parse()
}

/// El mismo `Cargo.toml` con la nueva. Nunca se va hacia atrás.
pub fn poner(cargo: &str, nueva: Version) -> Result<String, String> {
    let actual = leer(cargo)?;
    if !nueva.sigue_a(&actual) {
        return Err(format!(
            "la versión es la {actual}: la {nueva} no va después"
        ));
    }
    let mut cambiado = cargo.to_string();
    cambiado.replace_range(hueco(cargo)?, &nueva.to_string());
    Ok(cambiado)
}

#[cfg(test)]
mod pruebas {
    use std::fs;
    use std::path::Path;

    use super::*;

    #[test]
    fn se_ordenan_como_en_cargo() {
        let orden = [
            "0.0.1",
            "0.1.0-pre.1",
            "0.1.0-pre.2",
            "0.1.0",
            "0.1.1",
            "0.10.0",
            "1.0.0",
        ];
        let versiones = orden.map(|v| v.parse::<Version>().unwrap());
        for par in versiones.windows(2) {
            assert!(par[1].sigue_a(&par[0]), "{} y {}", par[0], par[1]);
            assert!(!par[0].sigue_a(&par[1]) && !par[0].sigue_a(&par[0]));
        }
        assert_eq!(versiones.map(|v| v.to_string()), orden);
    }

    #[test]
    fn lo_que_no_es_una_version_no_vale() {
        for mala in [
            "",
            "1",
            "0.1",
            "0.1.0.0",
            "v0.1.0",
            "0.01.0",
            "0.1.0-beta",
            "0.1.0-pre.",
            "0.1.-1",
        ] {
            assert!(mala.parse::<Version>().is_err(), "{mala}");
        }
    }

    #[test]
    fn solo_cambia_el_numero_del_juego_nuevo() {
        let cargo = "[package]\nversion = \"0.1.0\"\n\n[workspace.package]\nedition = \"2024\"\nversion = \"0.0.1\"\n\n[otra]\nversion = \"9.0.0\"\n";
        let cambiado = poner(cargo, "0.1.0-pre.1".parse().unwrap()).unwrap();
        assert_eq!(cambiado, cargo.replace("0.0.1", "0.1.0-pre.1"));
        let error = poner(cargo, "0.0.1".parse().unwrap()).unwrap_err();
        assert_eq!(error, "la versión es la 0.0.1: la 0.0.1 no va después");
    }

    /// Un número suelto en otro archivo sería una segunda versión que nadie se acordaría de cambiar.
    #[test]
    fn no_hay_ningun_otro_numero() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let leer = |ruta: &str| fs::read_to_string(raiz.join(ruta)).unwrap();
        super::leer(&leer("Cargo.toml")).unwrap();
        let mut crates = vec![
            "escritorio".into(),
            "servicios/datos".into(),
            "xtask".to_string(),
        ];
        for entrada in fs::read_dir(raiz.join("crates")).unwrap() {
            crates.push(format!("crates/{}", entrada.unwrap().file_name().display()));
        }
        for paquete in crates {
            let cargo = leer(&format!("{paquete}/Cargo.toml"));
            assert!(cargo.contains("\nversion.workspace = true"), "{paquete}");
        }
        for archivo in ["escritorio/tauri.conf.json", "app/package.json"] {
            let json: serde_json::Value = serde_json::from_str(&leer(archivo)).unwrap();
            assert!(json.get("version").is_none(), "{archivo}");
        }
    }
}
