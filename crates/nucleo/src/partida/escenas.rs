//! Las escenas de la historia: cuál toca, cuáles se han visto y qué pistas del giro se pueden mirar
//! (plan maestro 1.11.4 y 1.11.7).
//!
//! Dos reglas mandan aquí. Una escena **nunca** cierra el paso: lo que se puede jugar lo decide
//! `historia` sin mirarlas. Y solo se sabe de las de los distritos cargados: para contar una no se
//! descarga otro.
//!
//! **Rust que se ve aquí:** `escena_pendiente<'a>` recibe dos préstamos, y el `'a` dice de cuál
//! sale la respuesta: la escena es del catálogo, no de la partida (parada 13).

use super::Partida;
use crate::contenido::{Catalogo, CuandoEscena, Escena, Medida, Parada};
use crate::error::ErrorNucleo;

const PISTAS_DEL_GIRO: std::ops::RangeInclusive<u8> = 1..=6;

impl Partida {
    pub(super) fn escena_vista(&self, id: &str) -> bool {
        let vistas = self.cuentas.lista(Medida::EscenasVistas);
        vistas.is_some_and(|v| v.contains(id))
    }

    /// La escena que sale sola en una parada: la primera de las que tocan y no se han visto.
    pub(super) fn escena_pendiente<'a>(
        &self,
        catalogo: &'a Catalogo,
        parada: Parada,
    ) -> Option<&'a Escena> {
        let mut suyas = catalogo.escenas_de(parada);
        suyas.find(|escena| {
            let sale_sola = match &escena.cuando {
                cuando if cuando.es_secreta() => false,
                // Presentar una caja que ya se ha abierto no tiene gracia.
                CuandoEscena::AntesDe { .. } => !self.se_abrio_su_caja(catalogo, escena),
                _ => true,
            };
            sale_sola && !self.escena_vista(&escena.id) && self.ha_llegado(catalogo, parada, escena)
        })
    }

    /// La que está escondida en una parada y ya se puede encontrar.
    pub(super) fn escena_escondida<'a>(
        &self,
        catalogo: &'a Catalogo,
        parada: Parada,
    ) -> Option<&'a Escena> {
        let mut suyas = catalogo.escenas_de(parada);
        suyas.find(|escena| {
            escena.cuando.es_secreta()
                && !self.escena_vista(&escena.id)
                && self.ha_llegado(catalogo, parada, escena)
        })
    }

    /// ¿Ha llegado su momento? Cuando llega, ya no se va.
    fn ha_llegado(&self, catalogo: &Catalogo, parada: Parada, escena: &Escena) -> bool {
        match &escena.cuando {
            CuandoEscena::AlLlegar | CuandoEscena::Secreta { tras: None } => {
                self.parada_abierta(catalogo, parada)
            }
            CuandoEscena::AntesDe { caja } => {
                let se_puede_empezar = catalogo
                    .caja(caja)
                    .is_some_and(|c| !self.bloqueada(catalogo, c));
                se_puede_empezar || self.se_abrio_su_caja(catalogo, escena)
            }
            CuandoEscena::Tras { .. } | CuandoEscena::Secreta { .. } => {
                self.se_abrio_su_caja(catalogo, escena)
            }
            CuandoEscena::AlTerminar => self.terminada(parada),
            CuandoEscena::Giro => self.historia.camara_abierta,
            CuandoEscena::Epilogo | CuandoEscena::SecretaTrasElFinal => {
                self.historia.final_superado
            }
        }
    }

    fn se_abrio_su_caja(&self, catalogo: &Catalogo, escena: &Escena) -> bool {
        let caja = escena.cuando.caja().and_then(|id| catalogo.caja(id));
        caja.is_some_and(|c| self.abierta_alguna_vez(c))
    }

    /// Apunta que una escena se ha visto. Saltarla es lo mismo.
    pub(super) fn ver_escena(
        &mut self,
        catalogo: &Catalogo,
        id: String,
    ) -> Result<(), ErrorNucleo> {
        // Desde el Cuaderno se puede volver a ver, y ya está apuntada.
        if self.escena_vista(&id) {
            return Ok(());
        }
        let Some((parada, escena)) = catalogo.escena_y_parada(&id) else {
            return Err(ErrorNucleo::EscenaDesconocida(id));
        };
        if !self.ha_llegado(catalogo, parada, escena) {
            return Err(ErrorNucleo::NoPermitido("Esa escena todavía no toca."));
        }
        self.cuentas.anotar(Medida::EscenasVistas, id);
        Ok(())
    }

    /// Apunta una pista del giro que se ha «mirado de cerca».
    pub(super) fn mirar_pista(
        &mut self,
        catalogo: &Catalogo,
        numero: u8,
    ) -> Result<(), ErrorNucleo> {
        if !PISTAS_DEL_GIRO.contains(&numero) {
            return Err(ErrorNucleo::NoPermitido("Las pistas del giro son 6."));
        }
        if !self.pista_a_la_vista(catalogo, numero) {
            let motivo = "Esa pista del giro todavía no está a la vista.";
            return Err(ErrorNucleo::NoPermitido(motivo));
        }
        // Después del final ya no se adivina nada.
        if !self.historia.final_superado {
            self.cuentas.anotar(Medida::PistasGiro, numero.to_string());
        }
        Ok(())
    }

    /// Una pista se ve en el plan del Jefe de una parada abierta y en una escena que se ha visto o que
    /// está saliendo ahora.
    fn pista_a_la_vista(&self, catalogo: &Catalogo, numero: u8) -> bool {
        catalogo.indice().distritos.iter().any(|distrito| {
            let parada = distrito.parada;
            let plan = catalogo.plan_del_jefe(&distrito.id);
            if plan.is_some_and(|p| p.pistas().any(|n| n == numero)) {
                return self.parada_abierta(catalogo, parada);
            }
            let ahora = self.escena_pendiente(catalogo, parada).map(|e| &e.id);
            catalogo
                .escenas_de(parada)
                .filter(|e| ahora == Some(&e.id) || self.escena_vista(&e.id))
                .any(|e| e.pistas().any(|n| n == numero))
        })
    }
}
