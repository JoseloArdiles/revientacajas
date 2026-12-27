//! La Torre del Reloj (lámina L17): una firma con sus hilos de latón, y los tres sellos con los que el Escribano los pone
//! solo (la elisión de *lifetimes*).
//!
//! Cada pase que entra es un cabo, y el que sale, otro. La salida tiene que acabar atada a alguno de los que entran.
//!
//! **Rust que se ve aquí:** los *lifetimes* son la parada 13. Y un `Option` se recorre como una
//! lista de ninguno o uno: `cabos.iter().chain(&salida)` pasa por los cabos y, si la hay, por la
//! salida (parada 15).

use super::tablero::{en_lista, pases_sin_nombre};
use super::{Hecho, Mesa};
use crate::escena::{Cabo, ClaseTablero, ClaseTarjeta, EstadoTarjeta, Firma, Id, Sello, Tarjeta};
use crate::mal::mal;

impl Mesa<'_> {
    /// Cuelga la firma de una función (`fn`) o la ficha de un `struct`, con los hilos que ya lleven escritos.
    pub(super) fn colgar_firma(
        &mut self,
        clase: &str,
        nombre: &str,
        cabos: &[String],
        retorno: &str,
    ) -> Id {
        let cabos: Vec<Cabo> = cabos.iter().map(|p| cabo(p)).collect();
        let salida = (!retorno.is_empty()).then(|| Cabo {
            texto: format!("-> {retorno}"),
            ..cabo(retorno)
        });
        // En los campos de un `struct` no hay sellos: los hilos se escriben siempre.
        let sellables = clase == "fn" && cabos.iter().chain(&salida).any(|c| c.sueltos > 0);
        let id = self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Firma,
                titulo: nombre.into(),
                detalle: String::new(),
                estado: EstadoTarjeta::Quieta,
                fila: self.fila_nueva(),
                sangria: 0,
            },
            String::new(),
        );
        self.e.definiciones.firmas.push(Firma {
            tarjeta: id.clone(),
            titulo: format!("{clase} {nombre}"),
            linea: self.ctx.linea,
            cabos,
            salida,
            sellos: vec![Sello::Pendiente; if sellables { 3 } else { 0 }],
        });
        id
    }

    fn la_firma(&mut self, op: &str) -> Hecho<&mut Firma> {
        self.tablero(ClaseTablero::Sellos, op)?;
        match self.e.definiciones.firmas.last_mut() {
            Some(firma) => Ok(firma),
            None => Err(mal!("`{op}`: no hay ninguna firma colgada")),
        }
    }

    /// Una de las tres reglas de elisión. E0106: ha pasado la última y la salida sigue sin hilo.
    pub(super) fn sellar(&mut self, regla: u8) -> Hecho {
        let firma = self.la_firma("sellar")?;
        let puestos = (firma.sellos.iter())
            .filter(|s| **s != Sello::Pendiente)
            .count();
        if usize::from(regla) != puestos + 1 || puestos >= firma.sellos.len() {
            return Err(mal!(
                "`sellar`: los sellos van en orden, del 1 al 3, y solo si falta algún hilo por escribir"
            ));
        }
        let entran: Vec<&Cabo> = firma.cabos.iter().filter(|c| c.pase).collect();
        let cuantos: usize = entran.iter().map(|c| c.hilos.len()).sum();
        // A quién se ata la salida, si este sello la ata.
        let a: Option<Cabo> = match regla {
            2 if cuantos == 1 => entran.into_iter().find(|c| !c.hilos.is_empty()).cloned(),
            3 => entran.into_iter().find(|c| c.nombre == "self").cloned(),
            _ => None,
        };
        let mut nuevos = Vec::new();
        if regla == 1 {
            for c in &mut firma.cabos {
                for _ in 0..std::mem::take(&mut c.sueltos) {
                    nuevos.push(format!("'{}", nuevos.len() + 1));
                    c.hilos.extend(nuevos.last().cloned());
                }
            }
        }
        let salida = firma.salida.as_mut().filter(|s| s.sueltos > 0);
        let suelta = salida.is_some();
        let mut toca = true;
        let frase = match (salida, a) {
            _ if regla == 1 => {
                toca = !nuevos.is_empty();
                if toca {
                    format!("estrenan hilo los pases que entran: {}", en_lista(&nuevos))
                } else {
                    "a los pases que entran no les falta ningún hilo".into()
                }
            }
            (Some(salida), Some(a)) => {
                salida.sueltos = 0;
                salida.hilos.extend(a.hilos.first().cloned());
                format!("la salida va atada a `{}`", a.nombre)
            }
            (salida, _) => {
                toca = false;
                if salida.is_none() {
                    "a la salida no le falta ningún hilo".into()
                } else if regla == 2 {
                    format!("no toca, porque entran {cuantos} hilos")
                } else {
                    "no toca, porque no hay `&self`".into()
                }
            }
        };
        let frase = format!("Sello {regla}: {frase}.");
        let sello = if toca { Sello::Puesto } else { Sello::NoToca };
        firma.sellos[puestos] = sello;
        let (id, titulo) = (firma.tarjeta.clone(), firma.titulo.clone());
        self.cambio(&id, frase);
        if regla == 3 && suelta && !toca {
            self.poner_estado(&id, EstadoTarjeta::Mal);
            self.sin_saber_de_quien(&titulo, cuantos, &id);
        }
        Ok(())
    }

    /// El cuerpo devuelve lo que entró por `de`, que tiene que llevar el hilo de la salida. Si no lo lleva, el error no tiene
    /// código, salvo que falte escribirlo: entonces es E0621.
    pub(super) fn sale_por(&mut self, de: &str) -> Hecho {
        let firma = self.la_firma("salir")?;
        let Some(salida) = firma.salida.clone().filter(|s| s.sueltos == 0) else {
            return Err(mal!(
                "`salir`: la salida de `{}` no tiene hilo",
                firma.titulo
            ));
        };
        let Some(cabo) = firma.cabos.iter_mut().find(|c| c.nombre == de && c.pase) else {
            return Err(mal!("`salir`: por `{de}` no entra ningún pase"));
        };
        let cabe = cabo.hilos.iter().any(|h| salida.hilos.contains(h));
        cabo.sale = Some(cabe);
        let suyo = cabo.hilos.join(" ");
        let (id, linea) = (firma.tarjeta.clone(), firma.linea);
        let promete = salida.hilos.join(" ");
        if cabe {
            self.cambio(
                &id,
                format!("Sale `{de}`, que lleva el hilo de la salida, `{promete}`."),
            );
            return Ok(());
        }
        self.cambio(&id, format!("Sale `{de}`."));
        self.poner_estado(&id, EstadoTarjeta::Mal);
        let de_un_sello = |hilos: &str| hilos.chars().any(|c| c.is_ascii_digit());
        let sin_escribir = de != "self" && de_un_sello(&suyo) && !de_un_sello(&promete);
        let (codigo, relacionadas): (&str, &[u16]) = if sin_escribir {
            ("E0621", &[])
        } else {
            ("sintaxis", &[linea])
        };
        self.falla(
            codigo,
            relacionadas,
            format!(
                "la firma ata la salida al hilo `{promete}`, y lo que sale aquí es `{de}`, que lleva otro: `{suyo}`."
            ),
            &id,
            Vec::new(),
        );
        Ok(())
    }
}

/// `saludo: &'a str`, `&self`, `n: usize`: cómo se llama, y sus hilos.
fn cabo(escrito: &str) -> Cabo {
    let escrito = escrito.trim();
    let (nombre, tipo) = match escrito.split_once(':') {
        Some((nombre, tipo)) => (nombre.trim(), tipo),
        None if escrito.ends_with("self") => ("self", escrito),
        None => ("", escrito),
    };
    let mut hilos: Vec<String> = Vec::new();
    for resto in tipo.split('\'').skip(1) {
        let letras = resto.chars().take_while(|c| c.is_alphanumeric());
        let hilo: String = "'".chars().chain(letras).collect();
        if !hilos.contains(&hilo) {
            hilos.push(hilo);
        }
    }
    let sueltos = pases_sin_nombre(tipo);
    Cabo {
        texto: escrito.into(),
        nombre: nombre.into(),
        pase: sueltos > 0 || !hilos.is_empty(),
        hilos,
        sueltos,
        sale: None,
    }
}
