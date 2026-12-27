//! Las insignias: medir la partida y entregar las que tocan (sistemas §6).
//!
//! Las condiciones están en el contenido (`coleccion.json`), no aquí: esto solo sabe medir.
//!
//! **Rust que se ve aquí:** `all` pregunta si se cumplen todas las condiciones, y `is_none_or` da
//! por buenos los límites que no se han puesto (paradas 8 y 15).

use super::cuentas::nombre_de;
use super::{EnJuego, LogroObtenido, Partida};
use crate::acciones::Evento;
use crate::contenido::{
    CajaId, Catalogo, CategoriaCosmetico, Concepto, ConceptoId, Condicion, Logro, LogroId, Medida,
    Parada,
};
use crate::dominio::Oxido;
use crate::vista::Cuenta;

/// Las últimas respuestas «Lo sé» que se miran.
const VENTANA_LO_SE: usize = 40;

impl Partida {
    /// Entrega las insignias que ya se han ganado. Se mira después de cada acción, así que también
    /// llegan las que se ganaron antes de que `coleccion.json` estuviera cargado.
    pub(super) fn entregar_insignias(
        &mut self,
        catalogo: &Catalogo,
        lugar: Option<Parada>,
        eventos: &mut Vec<Evento>,
    ) {
        // Alguna depende de cuántas se tengan: se repasa la lista hasta que no salga ninguna más.
        loop {
            let ganadas: Vec<&Logro> = catalogo
                .coleccion()
                .logros
                .iter()
                .filter(|l| !self.logros.contains_key(&l.id) && self.la_ha_ganado(catalogo, l))
                .collect();
            if ganadas.is_empty() {
                return;
            }
            let nueva = LogroObtenido {
                dia: self.dia(),
                visto: false,
                lugar,
            };
            for logro in ganadas {
                self.logros.insert(logro.id.clone(), nueva.clone());
                self.coleccion
                    .poseidos
                    .extend(logro.recompensas.iter().cloned());
                self.hoy().logros.push(logro.id.clone());
                eventos.push(Evento::InsigniaConseguida {
                    logro: logro.id.clone(),
                });
            }
        }
    }

    /// La parada de la caja que se acaba de abrir, también si se ha escrito en el taller, o la de la que hay a medias
    /// delante. En un repaso, en el mercado o paseando no se está en ninguna.
    pub(super) fn donde_se_esta(&self, catalogo: &Catalogo, eventos: &[Evento]) -> Option<Parada> {
        let parada_de = |id: &CajaId| catalogo.caja(id).map(|caja| caja.parada);
        let recien_abierta = eventos.iter().find_map(|e| match e {
            Evento::CajaDistritoAbierta { parada } => Some(*parada),
            Evento::CajaAbierta { caja } => parada_de(caja),
            _ => None,
        });
        recien_abierta.or_else(|| match &self.en_juego {
            Some(EnJuego::Caja(id)) if !self.cajas.get(id)?.abierta() => parada_de(id),
            _ => None,
        })
    }

    fn la_ha_ganado(&self, catalogo: &Catalogo, logro: &Logro) -> bool {
        !logro.condiciones.is_empty()
            && logro.condiciones.iter().all(|condicion| {
                let valor = self.medir(catalogo, condicion, &logro.id);
                condicion.al_menos.is_none_or(|minimo| valor >= minimo)
                    && condicion.como_mucho.is_none_or(|maximo| valor <= maximo)
            })
    }

    /// «7 de 10», en las que se cumplen contando.
    pub(super) fn progreso_de(&self, catalogo: &Catalogo, logro: &Logro) -> Option<Cuenta> {
        let [condicion] = logro.condiciones.as_slice() else {
            return None;
        };
        let total = condicion.al_menos.filter(|minimo| *minimo > 1)?;
        let valor = self.medir(catalogo, condicion, &logro.id);
        Some(Cuenta {
            cuantas: valor.min(total),
            total,
        })
    }

    fn medir(&self, catalogo: &Catalogo, condicion: &Condicion, de: &LogroId) -> u32 {
        let con = condicion.con.as_deref();
        let cuantos = |n: usize| n as u32;
        // «Todas» las de algo no se puede cumplir mientras falten distritos por publicar.
        let por_publicar = || {
            let faltan = catalogo.indice().distritos.iter().filter(|d| !d.publicado);
            cuantos(faltan.count())
        };
        let anotadas = |lista: Medida| self.cuentas.lista(lista);
        let anotada = |lista: Medida, que: &str| anotadas(lista).is_some_and(|l| l.contains(que));
        match condicion.de {
            Medida::Pestillos => {
                let retirados = self.historia.paradas.iter().filter(|(p, progreso)| {
                    let cuenta = match con {
                        Some(parada) => nombre_de(**p) == parada,
                        None => !matches!(p, Parada::Numero(0) | Parada::Banco),
                    };
                    progreso.terminada && cuenta
                });
                cuantos(retirados.count())
            }
            Medida::LlavesTalladas => {
                cuantos(self.conceptos.values().filter(|l| l.aciertos > 0).count())
            }
            Medida::LlavesPulidasAlgunaVez => self.pulidas_alguna_vez(),
            Medida::LlavesOxidadas => {
                let hoy = self.dia();
                let oxidadas = self.conceptos.values();
                cuantos(oxidadas.filter(|l| l.oxido(hoy) != Oxido::Ninguno).count())
            }
            Medida::LlavesSinPulir => {
                self.sin_pulir(catalogo, con) + por_publicar_en(catalogo, con)
            }
            Medida::LlavesSinTallar => {
                let conceptos = catalogo.indice().conceptos.iter();
                let sin_tallar =
                    conceptos.filter(|c| self.conceptos.get(&c.id).is_none_or(|l| l.aciertos == 0));
                cuantos(sin_tallar.count()) + por_publicar()
            }
            Medida::ArosCompletos => {
                let distritos = catalogo.indice().distritos.iter();
                let completos =
                    distritos.filter(|d| self.todas_pulidas(catalogo.llaves_de(d.parada)));
                cuantos(completos.count())
            }
            Medida::LoSeAcertados => {
                let ventana = &self.cuentas.ventana_lo_se;
                let bien = cuantos(ventana.iter().filter(|bien| **bien).count());
                // Con menos de 40 respuestas todavía no se puede saber.
                match ventana.len() < VENTANA_LO_SE {
                    true => bien.min(condicion.al_menos.unwrap_or(0).saturating_sub(1)),
                    false => bien,
                }
            }
            Medida::CamaraAbierta => u32::from(self.historia.camara_abierta),
            Medida::FinalEscrito => u32::from(self.historia.final_escrito),
            // Después del final ya no se apunta ninguna (ver `escenas`).
            Medida::PistasGiroAntesDelFinal => {
                anotadas(Medida::PistasGiro).map_or(0, |l| cuantos(l.len()))
            }
            Medida::SeccionesDelLibroSinAbrir => {
                let secciones = catalogo.indice().libro.iter();
                let sin_abrir = secciones.filter(|s| !anotada(Medida::LibroSecciones, &s.id));
                cuantos(sin_abrir.count()) + por_publicar()
            }
            Medida::TerminosSinAbrir => {
                let terminos = catalogo.coleccion().glosario.iter();
                let sin_abrir = terminos.filter(|t| !anotada(Medida::GlosarioTerminos, &t.id));
                // Sin glosario en el contenido no hay nada que completar.
                let sin_glosario = u32::from(catalogo.coleccion().glosario.is_empty());
                cuantos(sin_abrir.count()) + por_publicar() + sin_glosario
            }
            Medida::CajasSinEscribir => {
                let sin_escribir = catalogo.cajas().iter().filter(|c| {
                    let escritas = self.historia.paradas.get(&c.parada).map(|p| &p.escritas);
                    c.reto.is_some() && escritas.is_none_or(|e| !e.contains(&c.id))
                });
                cuantos(sin_escribir.count()) + por_publicar()
            }
            Medida::Cosmeticos => {
                let suyos = catalogo.coleccion().cosmeticos.iter();
                let cuentan = suyos.filter(|c| es_de(c.categoria, con) && self.tiene(c));
                cuantos(cuentan.count())
            }
            Medida::CosmeticosPuestos => {
                let puestos = self.coleccion.puestos.iter();
                let cuentan = puestos.filter_map(|id| catalogo.coleccion().cosmetico(id));
                cuantos(cuentan.filter(|c| es_de(c.categoria, con)).count())
            }
            Medida::Sellos => cuantos(self.coleccion.sellos.len()),
            Medida::Logros => cuantos(self.logros.len()),
            Medida::LogrosQueFaltan => {
                let faltan = catalogo.coleccion().logros.iter().filter(|l| {
                    self.esta_en_su_estuche(l)
                        && !l.oculto
                        && l.id != *de
                        && !self.logros.contains_key(&l.id)
                });
                cuantos(faltan.count()) + por_publicar()
            }
            // Lo demás está contado o apuntado en una lista.
            medida => match con {
                Some(que) => u32::from(anotada(medida, que)),
                None => anotadas(medida).map_or(self.cuentas.numero(medida), |l| cuantos(l.len())),
            },
        }
    }

    /// ¿Se puede conseguir jugando como juega? Las del taller piden la app de escritorio, y las de la
    /// ronda del sereno, encenderla en los ajustes.
    pub(super) fn esta_en_su_estuche(&self, logro: &Logro) -> bool {
        let exploraciones = self.cuentas.lista(Medida::Exploraciones);
        let con_taller = exploraciones.is_some_and(|e| e.contains("taller"));
        (!logro.solo_escritorio || con_taller)
            && (!logro.del_contrarreloj
                || self.juego.contrarreloj
                || self.logros.contains_key(&logro.id))
    }

    /// Las llaves que nunca se han pulido: todas, las de un capítulo (`"C06"`) o las de unas paradas
    /// (`"1-4"`).
    fn sin_pulir(&self, catalogo: &Catalogo, con: Option<&str>) -> u32 {
        let sin_pulir = |id: &ConceptoId| {
            self.conceptos
                .get(id)
                .is_none_or(|llave| llave.pulida_el.is_none())
        };
        let conceptos = catalogo.indice().conceptos.iter();
        let faltan = conceptos.filter(|c| {
            let entra = match con {
                None => true,
                Some(con) => match paradas(con) {
                    Some((desde, hasta)) => {
                        matches!(c.parada, Parada::Numero(n) if (desde..=hasta).contains(&n))
                    }
                    None => c.id.0.split('.').next() == Some(con),
                },
            };
            entra && sin_pulir(&c.id)
        });
        faltan.count() as u32
    }
}

/// `"1-4"` son las paradas de la 1 a la 4.
fn paradas(con: &str) -> Option<(u8, u8)> {
    let (desde, hasta) = con.split_once('-')?;
    Some((desde.parse().ok()?, hasta.parse().ok()?))
}

/// Los distritos que aún no están en esta versión del juego, de los que hacen falta.
fn por_publicar_en(catalogo: &Catalogo, con: Option<&str>) -> u32 {
    let indice = catalogo.indice();
    let entre = con.and_then(paradas);
    if let (Some(capitulo), None) = (con, entre) {
        // Un capítulo que no está en el contenido tampoco se puede completar.
        let esta = |c: &Concepto| c.id.0.split('.').next() == Some(capitulo);
        return u32::from(!indice.conceptos.iter().any(esta));
    }
    let faltan = indice.distritos.iter().filter(|d| {
        let entra = match (entre, d.parada) {
            (None, _) => true,
            (Some((desde, hasta)), Parada::Numero(n)) => (desde..=hasta).contains(&n),
            (Some(_), Parada::Banco) => false,
        };
        !d.publicado && entra
    });
    faltan.count() as u32
}

fn es_de(categoria: CategoriaCosmetico, con: Option<&str>) -> bool {
    con.is_none_or(|con| categoria.nombre() == con)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_paradas_de_una_condicion_van_de_una_a_otra() {
        assert_eq!(paradas("10-15"), Some((10, 15)));
        assert_eq!(paradas("C06"), None);
    }
}
