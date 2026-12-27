//! El mercado del Tuerto y la trastienda: comprar, devolver y ponerse las cosas (sistemas §8).
//!
//! Todo es de adorno. Lo único que ayuda a jugar es el silenciador, y solo protege la prima.
//!
//! **Rust que se ve aquí:** `ok_or(…)?` convierte un `Option` en un `Result`: si no hay nada, la
//! función acaba ahí con el motivo (parada 11).

use super::Partida;
use crate::acciones::Evento;
use crate::contenido::{Catalogo, CategoriaCosmetico, Cosmetico, CosmeticoId, LogroId, Parada};
use crate::economia::{MAX_SILENCIADORES, PRECIO_SILENCIADOR};
use crate::error::ErrorNucleo;
use crate::perfil::Panuelo;

const NO_SE_VENDE: ErrorNucleo = ErrorNucleo::NoPermitido("El Tuerto no vende eso.");

fn buscar<'a>(catalogo: &'a Catalogo, id: &CosmeticoId) -> Result<&'a Cosmetico, ErrorNucleo> {
    catalogo.coleccion().cosmetico(id).ok_or(NO_SE_VENDE)
}

impl Partida {
    /// ¿Lo tiene ya? Por ser de serie, por haberlo comprado o ganado, o por su rango.
    pub(super) fn tiene(&self, cosmetico: &Cosmetico) -> bool {
        cosmetico.de_serie
            || self.coleccion.poseidos.contains(&cosmetico.id)
            || cosmetico.rango.is_some_and(|rango| self.rango() >= rango)
    }

    /// El género crece con la historia: cada cosa sale al llegar a su parada.
    pub(super) fn a_la_venta(&self, catalogo: &Catalogo, cosmetico: &Cosmetico) -> bool {
        let ha_llegado = |parada: Parada| {
            catalogo.distrito(parada).is_some_and(|d| d.publicado)
                && self.parada_abierta(catalogo, parada)
        };
        cosmetico.precio.is_some() && cosmetico.desde.is_none_or(ha_llegado)
    }

    pub(super) fn comprar(
        &mut self,
        catalogo: &Catalogo,
        id: CosmeticoId,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let cosmetico = buscar(catalogo, &id)?;
        if self.tiene(cosmetico) {
            return Err(ErrorNucleo::NoPermitido("Eso ya es tuyo."));
        }
        let precio = cosmetico
            .precio
            .filter(|_| self.a_la_venta(catalogo, cosmetico))
            .ok_or(NO_SE_VENDE)?;
        self.gastar(precio)?;
        self.coleccion.poseidos.insert(id.clone());
        self.coleccion.recientes.push(id);
        Ok(Vec::new())
    }

    /// «Devolver al Tuerto»: solo lo que se acaba de comprar, y por todo su precio.
    pub(super) fn devolver(
        &mut self,
        catalogo: &Catalogo,
        id: &CosmeticoId,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let precio = buscar(catalogo, id)?.precio.ok_or(NO_SE_VENDE)?;
        let puesto = self.coleccion.recientes.iter().position(|r| r == id);
        let puesto = puesto.ok_or(ErrorNucleo::NoPermitido(
            "El Tuerto solo acepta lo que acabas de comprar.",
        ))?;
        self.coleccion.recientes.remove(puesto);
        self.coleccion.poseidos.remove(id);
        self.coleccion.puestos.remove(id);
        self.economia.devolver(precio);
        let hoy = self.hoy();
        hoy.botin_gastado = hoy.botin_gastado.saturating_sub(precio);
        Ok(Vec::new())
    }

    pub(super) fn equipar(
        &mut self,
        catalogo: &Catalogo,
        id: CosmeticoId,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let cosmetico = buscar(catalogo, &id)?;
        if !self.tiene(cosmetico) || !cosmetico.categoria.se_equipa() {
            return Err(ErrorNucleo::NoPermitido("Eso no te lo puedes poner."));
        }
        // De casi todo se lleva uno. Ferro es la excepción: puede ir con gorro y monóculo.
        if cosmetico.categoria != CategoriaCosmetico::Ferro {
            self.quitarse(catalogo, cosmetico.categoria);
        }
        // El de serie es el que se ve cuando no hay otro puesto: no hace falta apuntarlo. De los
        // pañuelos hay cuatro, y cuál es lo dice el perfil.
        if !cosmetico.de_serie {
            self.coleccion.puestos.insert(id);
        } else if let Some(liso) = Panuelo::con_id(&id.0) {
            self.perfil.panuelo = liso;
        }
        Ok(Vec::new())
    }

    /// Deja puesto lo de serie de una categoría.
    pub(super) fn quitarse(&mut self, catalogo: &Catalogo, categoria: CategoriaCosmetico) {
        let coleccion = catalogo.coleccion();
        let otra_clase = |id: &CosmeticoId| {
            coleccion
                .cosmetico(id)
                .is_none_or(|c| c.categoria != categoria)
        };
        self.coleccion.puestos.retain(otra_clase);
    }

    pub(super) fn poner_titulo(
        &mut self,
        catalogo: &Catalogo,
        titulo: Option<LogroId>,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        if let Some(id) = &titulo {
            let da_titulo = catalogo
                .coleccion()
                .logro(id)
                .is_some_and(|l| l.titulo.is_some());
            if !da_titulo || !self.logros.contains_key(id) {
                return Err(ErrorNucleo::NoPermitido("Ese título aún no es tuyo."));
            }
        }
        self.coleccion.titulo = titulo;
        Ok(Vec::new())
    }

    pub(super) fn comprar_silenciador(&mut self) -> Result<Vec<Evento>, ErrorNucleo> {
        if self.economia.silenciadores >= MAX_SILENCIADORES {
            return Err(ErrorNucleo::NoPermitido("No te caben más silenciadores."));
        }
        self.gastar(PRECIO_SILENCIADOR)?;
        self.economia.silenciadores += 1;
        Ok(Vec::new())
    }
}
