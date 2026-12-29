//! Leer una partida guardada (plan maestro 6.8). También las de otras versiones y las que hablan de
//! contenido que ya no existe.
//!
//! La regla: nunca se pierde nada que se pueda salvar, y nunca se da por buena una partida cuyas
//! cuentas no salen.
//!
//! **Rust que se ve aquí:** todo lo que puede ir mal al leer sale como `Err`, con `map_err` y `?`,
//! y no como un pánico. Un archivo dañado es algo que pasa, no un fallo del programa (parada 11).

use json::{Leer, Valor};

use super::archivo::comprobar_id;
use super::{EnJuego, EstadoCaja, Partida};
use crate::contenido::{CajaId, Catalogo, ClaseCaja, Renombres};
use crate::error::ErrorNucleo;
use crate::mapa::Mapa;

/// La versión de la forma de la partida guardada.
///
/// Cuando cambie: subir el número, dejar aquí la forma antigua con su propio `struct` y convertirla en
/// la nueva dentro de `leer_version`. En `crates/nucleo/pruebas/partidas/` hay partidas de cada
/// versión para comprobar que se siguen leyendo.
pub const VERSION_PARTIDA: u32 = 1;

/// Una partida recuperada.
#[derive(Debug, Clone, PartialEq)]
pub struct Cargada {
    pub partida: Partida,
    /// Era de una versión anterior, o usaba nombres antiguos: conviene guardarla otra vez.
    pub migrada: bool,
    /// Las cajas que estaban a medias y que el contenido nuevo ha cambiado tanto que hay que
    /// empezarlas otra vez. Lo que ya se había conseguido en ellas no se pierde.
    pub apartadas: Vec<CajaId>,
}

pub(super) fn danada(detalle: impl Into<String>) -> ErrorNucleo {
    ErrorNucleo::PartidaDanada(detalle.into())
}

/// Una partida leída y con sus cuentas comprobadas, antes de mirarla con el contenido.
pub(super) struct Leida {
    pub partida: Partida,
    /// La versión en la que estaba escrita.
    pub version: u32,
    pub renombrada: bool,
}

/// Lee una partida de cualquier versión conocida y la deja en la forma de ahora.
pub(super) fn leer_version(json: &str, renombres: &Renombres) -> Result<Leida, ErrorNucleo> {
    let leer_mal = |e: json::Error| danada(e.to_string());
    let mut valor = json::analizar(json).map_err(leer_mal)?;
    // Primero la versión: el resto de una partida más nueva puede tener otra forma.
    let version = valor.objeto().and_then(|campos| campos.campo("version"));
    let version: u32 = version.map_err(leer_mal)?;
    if version > VERSION_PARTIDA {
        return Err(ErrorNucleo::PartidaDeOtraVersion { version });
    }
    let renombrada = renombrar(&mut valor, renombres);
    let partida: Partida = match version {
        VERSION_PARTIDA => Leer::leer(&valor).map_err(leer_mal)?,
        _ => return Err(danada(format!("no existe la versión {version}"))),
    };
    partida.comprobar()?;
    Ok(Leida {
        partida,
        version,
        renombrada,
    })
}

impl Partida {
    /// Recupera una partida guardada y comprueba que tiene sentido con este contenido.
    pub fn cargar(json: &str, catalogo: &Catalogo) -> Result<Cargada, ErrorNucleo> {
        let Leida {
            mut partida,
            version,
            renombrada,
        } = leer_version(json, &catalogo.indice().renombres)?;
        let apartadas = partida.apartar(catalogo);
        partida.perfil = partida.perfil.arreglado();
        partida.juego = partida.juego.arreglados();
        Ok(Cargada {
            partida,
            migrada: version < VERSION_PARTIDA || renombrada,
            apartadas,
        })
    }

    /// Las cuentas de dentro, que no dependen del contenido.
    fn comprobar(&self) -> Result<(), ErrorNucleo> {
        comprobar_id(&self.id)?;
        for (id, estado) in &self.cajas {
            let bien = match estado {
                EstadoCaja::Ruedas(ruedas) => ruedas.cuadra(),
                EstadoCaja::Taquilla(taquilla) => taquilla.es_valida(),
            };
            if !bien {
                return Err(danada(format!("la caja «{}» no encaja", id.0)));
            }
        }
        if self.rondas.values().any(|r| !r.ruedas.cuadra()) {
            return Err(danada("una ronda no encaja"));
        }
        if !self.maquina.es_valida() {
            return Err(danada("la máquina del Tuerto no encaja"));
        }
        let hay_algo = match &self.en_juego {
            Some(EnJuego::Caja(id)) => self.cajas.contains_key(id),
            Some(EnJuego::Ronda(clase)) => self.rondas.contains_key(clase),
            None => true,
        };
        match hay_algo {
            true => Ok(()),
            false => Err(danada("lo que estaba en juego no está")),
        }
    }

    /// Aparta lo que estaba a medias con preguntas que ya no existen.
    fn apartar(&mut self, catalogo: &Catalogo) -> Vec<CajaId> {
        let encaja = |id: &CajaId, estado: &EstadoCaja| {
            catalogo.caja(id).is_some_and(|caja| match estado {
                EstadoCaja::Ruedas(ruedas) => {
                    caja.clase != ClaseCaja::Taquilla && ruedas.encaja(Some(caja), catalogo)
                }
                EstadoCaja::Taquilla(_) => caja.clase == ClaseCaja::Taquilla,
            })
        };
        let mut apartadas = Vec::new();
        self.cajas.retain(|id, estado| {
            let queda = encaja(id, estado);
            // De una caja ya abierta solo se pierde poder volver a mirarla.
            if !queda && estado.a_medias() {
                apartadas.push(id.clone());
            }
            queda
        });
        self.rondas.retain(|_, r| r.ruedas.encaja(None, catalogo));
        let sigue = match &self.en_juego {
            Some(EnJuego::Caja(id)) => self.cajas.contains_key(id),
            Some(EnJuego::Ronda(clase)) => self.rondas.contains_key(clase),
            None => true,
        };
        if !sigue {
            self.en_juego = None;
        }
        apartadas
    }
}

/// Cambia los identificadores antiguos por los nuevos. Un identificador aparece en muchos sitios de la
/// partida y siempre igual: como un texto entero. Por eso se cambian en el JSON, antes de convertirlo en
/// una [`Partida`]. Dice si había alguno.
fn renombrar(partida: &mut Valor, renombres: &Renombres) -> bool {
    let mut nuevos: Mapa<&str, &str> = Mapa::new();
    nuevos.extend(renombres.cajas.iter().map(|(a, b)| (&*a.0, &*b.0)));
    nuevos.extend(renombres.retos.iter().map(|(a, b)| (&*a.0, &*b.0)));
    nuevos.extend(renombres.conceptos.iter().map(|(a, b)| (&*a.0, &*b.0)));
    partida.cambiar_textos(&|texto| nuevos.get(texto).map(|nuevo| nuevo.to_string()))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::RetoId;

    #[test]
    fn los_nombres_antiguos_se_cambian_todos_a_la_vez() {
        let reto = |id: &str| RetoId(id.into());
        let renombres = Renombres {
            // Uno ocupa el sitio del otro: cambiarlos de uno en uno los mezclaría.
            retos: Mapa::from([
                (reto("R05.1"), reto("R05.2")),
                (reto("R05.2"), reto("R05.1")),
            ]),
            ..Renombres::default()
        };
        let valor = |json| json::analizar(json).unwrap();
        let mut partida = valor(r#"{"R05.1":{"nota":"R05.1 va"},"visto":["R05.2","R05.10"]}"#);
        assert!(renombrar(&mut partida, &renombres));
        let nueva = valor(r#"{"R05.2":{"nota":"R05.1 va"},"visto":["R05.1","R05.10"]}"#);
        assert_eq!(partida, nueva);
        assert!(!renombrar(&mut partida, &Renombres::default()));
        assert!(!renombrar(&mut valor(r#"{"a":"b"}"#), &renombres));
    }
}
