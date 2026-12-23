//! Las 14 etapas de `examples/` y sus encargos (T14, plan 6.10.5 y canon K82).
//!
//! Quien juega trabaja sobre una **copia**: los archivos de `examples/` no se tocan nunca. La copia de
//! las que usan `rand` lleva detrás el módulo `azar` ([`crate::azar`]).

use serde::{Deserialize, Serialize};

use crate::azar;
use crate::compilar::Archivo;
use crate::correr::{self, InformeEjecucion, UltimoPrograma};
use crate::informe::Diagnostico;
use crate::prefiltro;
use crate::propias::{self, ResultadoPropia};
use crate::retos::{Mesa, PropiaHecha};

macro_rules! etapas {
    ($($nombre:literal),+ $(,)?) => {
        &[$(($nombre, include_str!(concat!("../../../examples/", $nombre, ".rs")))),+]
    };
}

/// El nombre de cada etapa y su código, tal como está en `examples/`.
const ETAPAS: &[(&str, &str)] = etapas![
    "etapa01_hola",
    "etapa02_primera_caja",
    "etapa03_alarma",
    "etapa04_pistas",
    "etapa05_azar",
    "etapa06_entrada_segura",
    "etapa07_struct_caja",
    "etapa08_enums",
    "etapa09_modulos",
    "etapa10_traits",
    "etapa11_pruebas",
    "etapa12_iteradores",
    "etapa13_archivos",
    "etapa14_hashmap",
];

/// Una etapa, para elegirla en la lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Etapa {
    /// `etapa01_hola`.
    pub id: String,
    pub numero: u8,
    /// «¡Hola, ladrón!»: sale de la cabecera del archivo.
    pub titulo: String,
    /// Usa `rand`, así que su copia lleva el módulo `azar`.
    pub con_azar: bool,
    pub con_pruebas: bool,
}

pub fn todas() -> Vec<Etapa> {
    ETAPAS
        .iter()
        .zip(1..)
        .map(|((id, codigo), numero)| Etapa {
            id: id.to_string(),
            numero,
            titulo: titulo(codigo),
            con_azar: codigo.contains("rand::"),
            con_pruebas: codigo.contains("#[test]"),
        })
        .collect()
}

/// `//  ETAPA 1 · ¡Hola, ladrón!` → «¡Hola, ladrón!».
fn titulo(codigo: &str) -> String {
    let linea = codigo.lines().find(|l| l.contains("ETAPA "));
    let titulo = linea.and_then(|l| l.split_once('·'));
    titulo.map_or_else(String::new, |(_, t)| t.trim().to_string())
}

/// La copia de una etapa con la que se trabaja. `None` si no existe.
pub fn copia(id: &str) -> Option<String> {
    let (_, codigo) = ETAPAS.iter().find(|(nombre, _)| *nombre == id)?;
    let codigo = codigo.replace("\r\n", "\n");
    Some(match codigo.contains("rand::") {
        true => azar::copia_con_azar(&codigo),
        false => codigo,
    })
}

/// Qué tiene que pasar para dar por hecho un encargo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Validacion {
    /// Que **no** compile, con unos códigos de error concretos.
    Sabotaje,
    /// Que su salida contenga un texto.
    SalidaContiene,
    /// Que pasen las pruebas de la etapa.
    Pruebas,
    /// No se puede comprobar: «Lo he hecho».
    Manual,
}

/// Un encargo sobre una etapa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncargoTaller {
    /// El identificador del reto: `R01.52`.
    pub id: String,
    pub etapa: String,
    pub validacion: Validacion,
    #[serde(default)]
    pub errores_minimos: Vec<String>,
    #[serde(default)]
    pub texto: Option<String>,
    /// Lo que se teclea al comprobarlo. `None`: lo que haya escrito quien juega.
    #[serde(default)]
    pub entrada: Option<String>,
    /// Cuántas pruebas nuevas hay que escribir, además de las que trae la etapa.
    #[serde(default)]
    pub pruebas_nuevas: u8,
}

const ENCARGO_HECHO: &str = "**Encargo hecho.** Conforme.";

impl EncargoTaller {
    fn apunte(&self) -> nucleo::InformeTaller {
        nucleo::InformeTaller::Encargo {
            etapa: self.etapa.clone(),
            encargo: self.id.clone(),
        }
    }
}

/// Lo que se cuenta al ejecutar una etapa o al comprobar un encargo.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformeEtapa {
    pub etapa: String,
    /// ¿Está hecho el encargo? Al ejecutar sin encargo, siempre `false`.
    pub superado: bool,
    /// Por qué no está hecho todavía, o qué lo da por hecho.
    pub nota: Option<String>,
    pub informe: InformeEjecucion,
    pub propias: Vec<PropiaHecha>,
    /// Lo que hay que contarle al núcleo (`RegistrarTaller`).
    #[cfg_attr(feature = "ts", tsify(type = "ApunteTaller | null"))]
    pub apunte: Option<nucleo::InformeTaller>,
}

impl InformeEtapa {
    fn nuevo(etapa: &str) -> InformeEtapa {
        InformeEtapa {
            etapa: etapa.into(),
            ..InformeEtapa::default()
        }
    }

    fn rechazado(mut self, motivo: String) -> InformeEtapa {
        self.informe.rechazo = Some(motivo);
        self
    }
}

fn como_principal(codigo: &str) -> [Archivo; 1] {
    [Archivo::new("src/main.rs", codigo)]
}

/// Ejecuta la copia de una etapa con lo tecleado hasta ahora.
pub fn ejecutar(
    mesa: &Mesa,
    etapa: &str,
    codigo: &str,
    escrito: &str,
    ultimo: &UltimoPrograma,
) -> InformeEtapa {
    let mut hecho = InformeEtapa::nuevo(etapa);
    if !ETAPAS.iter().any(|(nombre, _)| *nombre == etapa) {
        return hecho.rechazado(format!("No hay ninguna etapa «{etapa}»."));
    }
    if let Err(motivo) = prefiltro::revisar_etapa(codigo) {
        return hecho.rechazado(motivo);
    }
    hecho.informe = correr::correr(mesa, &como_principal(codigo), escrito, ultimo);
    if hecho.informe.ejecucion.is_some() {
        hecho.apunte = Some(nucleo::InformeTaller::Etapa {
            etapa: etapa.into(),
        });
    }
    hecho
}

/// Pasa las pruebas `#[test]` de la copia de una etapa.
pub fn probar(mesa: &Mesa, etapa: &str, codigo: &str) -> InformeEtapa {
    let hecho = InformeEtapa::nuevo(etapa);
    match prefiltro::revisar_etapa(codigo) {
        Ok(()) => pasar_pruebas(mesa, hecho, codigo),
        Err(motivo) => hecho.rechazado(motivo),
    }
}

fn pasar_pruebas(mesa: &Mesa, mut hecho: InformeEtapa, codigo: &str) -> InformeEtapa {
    let pasadas = correr::pasar_pruebas(mesa, &como_principal(codigo));
    hecho.propias = pasadas.propias;
    hecho.informe = pasadas.informe;
    hecho
}

/// «Lo he hecho»: el encargo que no se puede comprobar se da por bueno. No hace falta tener Rust.
pub fn hecho_a_mano(encargo: &EncargoTaller) -> InformeEtapa {
    InformeEtapa {
        superado: true,
        nota: Some(ENCARGO_HECHO.into()),
        apunte: Some(encargo.apunte()),
        ..InformeEtapa::nuevo(&encargo.etapa)
    }
}

/// Comprueba un encargo. `escrito`: lo que ha tecleado quien juega, por si el encargo no trae su
/// propia entrada.
pub fn comprobar_encargo(
    mesa: &Mesa,
    encargo: &EncargoTaller,
    codigo: &str,
    escrito: &str,
    ultimo: &UltimoPrograma,
) -> InformeEtapa {
    if encargo.validacion == Validacion::Manual {
        return hecho_a_mano(encargo);
    }
    let mut hecho = InformeEtapa::nuevo(&encargo.etapa);
    if let Err(motivo) = prefiltro::revisar_etapa(codigo) {
        return hecho.rechazado(motivo);
    }
    let falta = match encargo.validacion {
        Validacion::Pruebas => {
            hecho = pasar_pruebas(mesa, hecho, codigo);
            falta_en_las_pruebas(encargo, &hecho)
        }
        _ => {
            let entrada = encargo.entrada.as_deref().unwrap_or(escrito);
            hecho.informe = correr::correr(mesa, &como_principal(codigo), entrada, ultimo);
            match encargo.validacion {
                Validacion::Sabotaje => falta_en_el_sabotaje(encargo, &hecho.informe),
                _ => falta_en_la_salida(encargo, &hecho.informe),
            }
        }
    };
    if hecho.informe.parado || hecho.informe.error.is_some() {
        return hecho;
    }
    hecho.superado = falta.is_none();
    hecho.nota = Some(falta.unwrap_or_else(|| ENCARGO_HECHO.into()));
    hecho.apunte = hecho.superado.then(|| encargo.apunte());
    hecho
}

fn codigos(diagnosticos: &[Diagnostico]) -> Vec<&str> {
    let errores = diagnosticos.iter().filter(|d| d.nivel == "error");
    let mut codigos: Vec<&str> = errores.filter_map(|d| d.codigo.as_deref()).collect();
    codigos.sort_unstable();
    codigos.dedup();
    codigos
}

fn falta_en_el_sabotaje(encargo: &EncargoTaller, informe: &InformeEjecucion) -> Option<String> {
    let pedidos = encargo.errores_minimos.join(" y ");
    if informe.compila {
        return Some(format!(
            "**Todavía compila.** El encargo es romperla hasta que salga {pedidos}."
        ));
    }
    let hay = codigos(&informe.diagnosticos);
    let faltan = |e: &&String| !hay.contains(&e.as_str());
    let faltan: Vec<&str> = encargo
        .errores_minimos
        .iter()
        .filter(faltan)
        .map(String::as_str)
        .collect();
    (!faltan.is_empty()).then(|| {
        let salen = match hay.is_empty() {
            true => "ninguno con código".to_string(),
            false => hay.join(", "),
        };
        format!(
            "**No compila, pero falta {}.** Ahora sale {salen}.",
            faltan.join(" y ")
        )
    })
}

fn falta_en_la_salida(encargo: &EncargoTaller, informe: &InformeEjecucion) -> Option<String> {
    let Some(ejecucion) = &informe.ejecucion else {
        return Some("**No compila.** Lee el primer error y vuelve a probar.".into());
    };
    let texto = encargo.texto.as_deref().unwrap_or_default();
    let normal = |t: &str| nucleo::evaluar::normalizar_salida(t).join("\n");
    (!normal(&ejecucion.salida).contains(&normal(texto)))
        .then(|| format!("**Todavía no sale el texto del encargo:** «{texto}»."))
}

fn falta_en_las_pruebas(encargo: &EncargoTaller, hecho: &InformeEtapa) -> Option<String> {
    if !hecho.informe.compila {
        return Some("**No compila.** Lee el primer error y vuelve a probar.".into());
    }
    let suyas = pruebas_de(&encargo.etapa);
    let estan = |nombre: &String| hecho.propias.iter().any(|p| p.prueba.nombre == *nombre);
    if let Some(falta) = suyas.iter().find(|n| !estan(n)) {
        return Some(format!(
            "**Falta la prueba `{falta}`,** que venía con la etapa. Vuelve a ponerla."
        ));
    }
    let fallan = hecho
        .propias
        .iter()
        .filter(|p| {
            !matches!(
                p.resultado,
                ResultadoPropia::Pasa | ResultadoPropia::Ignorada
            )
        })
        .count();
    if fallan > 0 {
        return Some(match fallan {
            1 => "**Falla una prueba.**".into(),
            _ => format!("**Fallan {fallan} pruebas.**"),
        });
    }
    let nuevas = hecho
        .propias
        .iter()
        .filter(|p| p.resultado.pasa() && !suyas.contains(&p.prueba.nombre))
        .count();
    let pedidas = usize::from(encargo.pruebas_nuevas);
    (nuevas < pedidas).then(|| match pedidas {
        1 => "**Falta tu prueba.** Las que venían con la etapa ya pasan.".into(),
        _ => format!("**Llevas {nuevas} pruebas nuevas y hacen falta {pedidas}.**"),
    })
}

/// Los nombres de las pruebas que trae una etapa.
fn pruebas_de(etapa: &str) -> Vec<String> {
    let codigo = copia(etapa).unwrap_or_default();
    let preparado = propias::preparar(&codigo).ok();
    let pruebas = preparado.map(|p| p.pruebas).unwrap_or_default();
    pruebas.into_iter().map(|p| p.nombre).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn estan_las_catorce_con_su_titulo() {
        let etapas = todas();
        assert_eq!(etapas.len(), 14);
        for (n, etapa) in etapas.iter().enumerate() {
            assert!(etapa.id.starts_with(&format!("etapa{:02}_", n + 1)));
            assert!(etapa.titulo.len() > 5, "{}", etapa.id);
            assert_eq!(etapa.con_azar, n >= 4, "{}", etapa.id);
            assert_eq!(etapa.con_pruebas, n >= 10, "{}", etapa.id);
            // Ninguna pasa del límite, que en las etapas cuenta solo el código.
            let copia = copia(&etapa.id).unwrap();
            assert_eq!(prefiltro::revisar_etapa(&copia), Ok(()), "{}", etapa.id);
        }
        assert_eq!(etapas[0].titulo, "¡Hola, ladrón!");
        assert_eq!(copia("etapa99"), None);
        assert!(!pruebas_de("etapa11_pruebas").is_empty());
    }
}
