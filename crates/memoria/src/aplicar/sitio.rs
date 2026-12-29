//! De cómo se escribe un sitio en el programa (`ficha.dueno`, `botines[0]`, `*pase`) a la pieza de la
//! escena que es.
//!
//! Un sitio se lee de izquierda a derecha: se empieza en el casillero de la variable y cada
//! `.campo`, `[0]` o `*` lleva a otra pieza. Por el camino se apunta con qué permiso se llega.
//!
//! **Rust que se ve aquí:** lo que falta por leer es siempre un trozo prestado del mismo texto,
//! cada vez más corto (parada 6). Y `hasta_el_final` recibe un `Sitio`, lo cambia y lo devuelve: su
//! dueño va y vuelve (parada 5).

use super::{Hecho, Mesa};
use crate::escena::{Contenido, Destino, FormaTaquilla, Id, Lugar};
use crate::guion::TipoPase;
use crate::mal::{Mal, mal};
use crate::texto::Texto;
use crate::tipos;

/// Con qué permiso se llega a un sitio. Decide si se puede cambiar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Permiso {
    /// Desde su variable, que es `mut`.
    Abierto,
    /// Desde su variable, que no lo es.
    Lacrado,
    /// A través de un pase de obra.
    Obra,
    /// A través de algún pase de visita: solo se puede mirar.
    Visita,
}

/// Un sitio del programa, ya encontrado.
#[derive(Debug, Clone)]
pub(super) struct Sitio {
    /// Tal como está escrito: `ficha.dueno`.
    pub escrito: String,
    /// El casillero de la variable por la que empieza.
    pub raiz: Id,
    /// El mismo sitio, como lo compara el comprobador.
    pub lugar: Lugar,
    pub destino: Destino,
    pub tipo: String,
    pub permiso: Permiso,
    /// Los pases por los que hay que pasar para llegar.
    pub pases: Vec<Id>,
    /// Está en un hueco de una colección. Para el Escribano, es como pedir la colección entera.
    pub en_hueco: bool,
    /// Por el camino hay algo que ya no está (se entregó) o que todavía no tiene valor.
    pub cortado: bool,
}

impl Mesa<'_> {
    /// Encuentra un sitio, o explica por qué no existe (error del guion).
    pub fn sitio(&self, escrito: &str) -> Hecho<Sitio> {
        let sin_estrellas = escrito.trim_start_matches('*');
        let estrellas = escrito.len() - sin_estrellas.len();
        let corte = |texto: &str| texto.find(['.', '[']).unwrap_or(texto.len());
        let fin = corte(sin_estrellas);
        let (nombre, mut resto) = (sin_estrellas.hasta(fin), sin_estrellas.desde(fin));
        let Some(c) = self.e.buscar(nombre) else {
            return Err(mal!(
                "`{nombre}` no está declarada en la bandeja actual: falta un `declarar` antes"
            ));
        };
        let mut sitio = Sitio {
            escrito: escrito.into(),
            raiz: c.id.clone(),
            lugar: Lugar {
                casillero: c.id.clone(),
                camino: Vec::new(),
            },
            destino: Destino::Casillero {
                casillero: c.id.clone(),
            },
            tipo: c.tipo.clone(),
            permiso: if c.mutable {
                Permiso::Abierto
            } else {
                Permiso::Lacrado
            },
            pases: Vec::new(),
            en_hueco: false,
            cortado: false,
        };
        while !resto.is_empty() {
            // `pase.campo` y `pase[0]` pasan solos por el pase, sin escribir el `*`.
            sitio = self.hasta_el_final(sitio)?;
            if let Some(campo) = resto.strip_prefix('.') {
                let fin = corte(campo);
                let (campo, sigue) = (campo.hasta(fin), campo.desde(fin));
                self.entrar_en_campo(&mut sitio, campo)?;
                resto = sigue;
            } else {
                let hueco = resto
                    .strip_prefix('[')
                    .and_then(|r| r.split_once(']'))
                    .and_then(|(numero, sigue)| Some((numero.parse().ok()?, sigue)));
                let Some((hueco, sigue)) = hueco else {
                    return Err(mal!(
                        "«{escrito}» no es un sitio: se escribe `variable`, `variable.campo`, `variable[0]` o `*pase`"
                    ));
                };
                self.entrar_en_hueco(&mut sitio, hueco)?;
                resto = sigue;
            }
        }
        for _ in 0..estrellas {
            self.pasar_por_el_pase(&mut sitio)?;
        }
        Ok(sitio)
    }

    /// Pasa por todos los pases que haya, hasta lo que miran.
    pub fn hasta_el_final(&self, mut sitio: Sitio) -> Hecho<Sitio> {
        while !sitio.cortado
            && match self.e.contenido(&sitio.destino) {
                Some(Contenido::Pase { .. }) => true,
                // Aquí hubo un pase, o todavía no ha llegado.
                Some(Contenido::Nada) => sitio.tipo.starts_with('&'),
                _ => false,
            }
        {
            self.pasar_por_el_pase(&mut sitio)?;
        }
        Ok(sitio)
    }

    fn pasar_por_el_pase(&self, sitio: &mut Sitio) -> Hecho {
        let pase = match self.e.contenido(&sitio.destino) {
            Some(Contenido::Pase { pase }) => pase,
            Some(Contenido::Nada) => {
                sitio.cortado = true;
                sitio.permiso = if sitio.tipo.starts_with("&mut ") {
                    Permiso::Obra
                } else {
                    Permiso::Visita
                };
                sitio.lugar.camino.push("*".into());
                return Ok(());
            }
            _ => {
                return Err(mal!(
                    "`{}`: ahí no hay ningún pase por el que pasar",
                    sitio.escrito
                ));
            }
        };
        let Some(pase) = self.e.pase(pase) else {
            return Err(mal!("el pase de `{}` ya no existe", sitio.escrito));
        };
        sitio.permiso = match (sitio.permiso, pase.tipo) {
            (Permiso::Visita, _) | (_, TipoPase::Visita) => Permiso::Visita,
            (_, TipoPase::Obra) => Permiso::Obra,
        };
        sitio.cortado |= pase.roto;
        sitio.pases.push(pase.id.clone());
        sitio.destino = pase.sobre.clone();
        sitio.tipo = tipos::mirado(&sitio.tipo).to_string();
        if !sitio.en_hueco {
            sitio.lugar.camino.push("*".into());
        }
        Ok(())
    }

    fn entrar_en_campo(&self, sitio: &mut Sitio, campo: &str) -> Hecho {
        match self.e.contenido(&sitio.destino) {
            Some(Contenido::Compuesto { campos, .. }) if !sitio.cortado => {
                let Some(encontrado) = campos.iter().find(|c| c.nombre == campo) else {
                    return Err(no_tiene_campo(sitio, campo));
                };
                sitio.tipo = encontrado.tipo.clone();
            }
            // Lo que había aquí ya se entregó, o no ha llegado: el campo sigue teniendo nombre.
            Some(Contenido::Nada) => sitio.cortado = true,
            _ if sitio.cortado => {}
            _ => return Err(no_tiene_campo(sitio, campo)),
        }
        sitio.destino = match &sitio.destino {
            Destino::Casillero { casillero } => Destino::Campo {
                casillero: casillero.clone(),
                campo: campo.into(),
            },
            Destino::Campo {
                casillero,
                campo: fuera,
            } => Destino::Campo {
                casillero: casillero.clone(),
                campo: format!("{fuera}.{campo}"),
            },
            Destino::Elemento {
                taquilla,
                indice,
                campo: fuera,
            } => Destino::Elemento {
                taquilla: taquilla.clone(),
                indice: *indice,
                campo: Some(match fuera {
                    Some(fuera) => format!("{fuera}.{campo}"),
                    None => campo.into(),
                }),
            },
            otro => otro.clone(),
        };
        if !sitio.en_hueco {
            sitio.lugar.camino.push(campo.into());
        }
        Ok(())
    }

    fn entrar_en_hueco(&self, sitio: &mut Sitio, hueco: usize) -> Hecho {
        if sitio.cortado {
            return Ok(());
        }
        let no_existe = |sitio: &Sitio| {
            Err(mal!(
                "`{}`: no hay ningún hueco {hueco}. Si ahí el programa entra en pánico, usa `panico`",
                sitio.escrito
            ))
        };
        match self.e.contenido(&sitio.destino) {
            Some(Contenido::Llave { taquilla, .. }) => {
                let forma = self.e.taquilla(taquilla).map(|t| &t.forma);
                match forma {
                    Some(FormaTaquilla::Texto { .. }) => {
                        return Err(mal!(
                            "`{}`: a un texto no se le pide una letra por su número",
                            sitio.escrito
                        ));
                    }
                    Some(forma) if hueco < forma.ocupado() => {}
                    _ => return no_existe(sitio),
                }
                sitio.destino = Destino::Elemento {
                    taquilla: taquilla.clone(),
                    indice: hueco,
                    campo: None,
                };
                sitio.tipo = tipos::elemento(&sitio.tipo).to_string();
            }
            Some(Contenido::Nada) => return self.entrar_en_campo(sitio, &hueco.to_string()),
            Some(Contenido::Compuesto { campos, .. }) if hueco < campos.len() => {
                let en_hueco = std::mem::replace(&mut sitio.en_hueco, true);
                self.entrar_en_campo(sitio, &hueco.to_string())?;
                sitio.en_hueco = en_hueco;
            }
            None => match &sitio.destino {
                Destino::Tramo {
                    taquilla,
                    desde,
                    hasta,
                } if desde + hueco < *hasta => {
                    sitio.destino = Destino::Elemento {
                        taquilla: taquilla.clone(),
                        indice: desde + hueco,
                        campo: None,
                    };
                    sitio.tipo = tipos::elemento(&sitio.tipo).to_string();
                }
                _ => return no_existe(sitio),
            },
            _ => return no_existe(sitio),
        }
        sitio.en_hueco = true;
        Ok(())
    }
}

fn no_tiene_campo(sitio: &Sitio, campo: &str) -> Mal {
    mal!(
        "`{}`: un `{}` no tiene el campo `{campo}`",
        sitio.escrito,
        sitio.tipo
    )
}
