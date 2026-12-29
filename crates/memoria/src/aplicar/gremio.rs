//! El Barrio de los Gremios (lámina L16): los *traits* son insignias y los genéricos, moldes.
//!
//! Una insignia es una lista de habilidades. Quien la quiere las demuestra en el examen, salvo las que ya vienen hechas.
//! Un genérico es una oferta de trabajo: dentro solo se puede hacer lo que prometen las insignias que pide. Y cada tipo
//! que se presenta se lleva su propia copia del molde.
//!
//! **Rust que se ve aquí:** `DelGremio { nombre, lista, ..DelGremio::default() }`: se escriben los
//! campos que importan y los demás salen de otro valor (parada 7).

use super::tablero::en_lista;
use super::{Hecho, Mesa};
use crate::escena::{
    ClaseTablero, ClaseTarjeta, ComoHabilidad, DelGremio, EstadoTarjeta, Habilidad, Id, Tarjeta,
};
use crate::guion::Exigencia;
use crate::mal::mal;
use crate::tipos;

impl Mesa<'_> {
    /// Una tarjeta con su lista de habilidades.
    fn del_gremio(
        &mut self,
        nuevo: DelGremio,
        titulo: String,
        detalle: String,
        bien: Option<bool>,
        frase: String,
    ) -> Id {
        let id = self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: nuevo.clase,
                titulo,
                detalle,
                estado: match bien {
                    None => EstadoTarjeta::Quieta,
                    Some(true) => EstadoTarjeta::Bien,
                    Some(false) => EstadoTarjeta::Mal,
                },
                fila: self.fila_nueva(),
                sangria: 0,
            },
            frase,
        );
        self.e.definiciones.gremio.push(DelGremio {
            tarjeta: id.clone(),
            ..nuevo
        });
        id
    }

    /// ¿Lleva `tipo` esa insignia? Porque la ha ganado aquí o porque la trae puesta, como los números.
    fn lleva(&self, tipo: &str, insignia: &str) -> bool {
        let ganada = |g: &DelGremio| {
            g.clase == ClaseTarjeta::Gremial
                && g.nombre == tipo
                && g.insignias.iter().any(|i| i == insignia)
        };
        self.e.definiciones.gremio.iter().any(ganada) || tipos::lleva(tipo, insignia)
    }

    /// La oferta de trabajo de ese molde o de esa colección.
    fn la_oferta(&mut self, nombre: &str) -> Option<&mut DelGremio> {
        let mut gremio = self.e.definiciones.gremio.iter_mut();
        gremio.find(|g| g.clase == ClaseTarjeta::Oferta && g.nombre == nombre)
    }

    pub(super) fn insignia(
        &mut self,
        nombre: &str,
        exige: &[Exigencia],
        regala: &[String],
    ) -> Hecho {
        self.tablero(ClaseTablero::Insignias, "insignia")?;
        let exigidos: Vec<String> = exige.iter().map(|e| e.metodo.clone()).collect();
        let mut detalle = format!("exige {}", en_lista(&exigidos));
        if exige.is_empty() {
            detalle = "no exige nada".into();
        }
        if !regala.is_empty() {
            detalle.push_str(&format!("; regala {}", en_lista(regala)));
        }
        let mut lista = habilidades(&exigidos, ComoHabilidad::Pide);
        lista.extend(habilidades(regala, ComoHabilidad::DeSerie));
        let nuevo = DelGremio {
            clase: ClaseTarjeta::Insignia,
            nombre: nombre.into(),
            lista,
            lineas: exige.iter().map(|e| e.linea).collect(),
            ..DelGremio::default()
        };
        let frase = format!("La insignia `{nombre}` {detalle}.");
        self.del_gremio(nuevo, format!("trait {nombre}"), String::new(), None, frase);
        Ok(())
    }

    /// E0046: a la insignia le falta algún método de los que exige.
    pub(super) fn otorgar(&mut self, insignia: &str, a: &str, metodos: &[String]) -> Hecho {
        self.tablero(ClaseTablero::Insignias, "otorgar")?;
        let mut gremio = self.e.definiciones.gremio.iter();
        let declarada = gremio.find(|g| g.clase == ClaseTarjeta::Insignia && g.nombre == insignia);
        let mut faltan = Vec::new();
        let mut lineas = Vec::new();
        // Las de la biblioteca estándar, como `Display`, no se declaran en el guion: vale lo que se demuestre.
        let mut lista = habilidades(metodos, ComoHabilidad::Hecha);
        if let Some(declarada) = declarada {
            lista.clone_from(&declarada.lista);
            for (n, habilidad) in lista.iter_mut().enumerate() {
                let suya = metodos.contains(&habilidad.nombre);
                habilidad.como = match (habilidad.como, suya) {
                    (ComoHabilidad::Pide, true) => ComoHabilidad::Hecha,
                    (ComoHabilidad::Pide, false) => {
                        faltan.push(habilidad.nombre.clone());
                        lineas.extend(declarada.lineas.get(n));
                        ComoHabilidad::Falta
                    }
                    (_, true) => ComoHabilidad::ASuManera,
                    (como, false) => como,
                };
            }
            if let Some(m) = metodos
                .iter()
                .find(|m| lista.iter().all(|h| h.nombre != **m))
            {
                return Err(mal!("la insignia `{insignia}` no habla de `{m}`"));
            }
        }
        let bien = faltan.is_empty();
        let (detalle, frase) = if bien {
            (
                format!("lleva la insignia {insignia}"),
                format!("`{a}` se pone la insignia `{insignia}`: sabe hacer todo lo que exige."),
            )
        } else {
            (
                format!("sin la insignia {insignia}"),
                format!("`{a}` quiere la insignia `{insignia}`, pero le falta algo."),
            )
        };
        let nuevo = DelGremio {
            clase: ClaseTarjeta::Gremial,
            nombre: a.into(),
            insignias: vec![insignia.into()],
            lista,
            ..DelGremio::default()
        };
        let id = self.del_gremio(nuevo, a.into(), detalle, Some(bien), frase);
        if !bien {
            self.falla(
                "E0046",
                &lineas,
                format!(
                    "para llevar la insignia `{insignia}`, a `{a}` le falta {}.",
                    en_lista(&faltan)
                ),
                &id,
                Vec::new(),
            );
        }
        Ok(())
    }

    /// Un molde con su hueco (`<T>`), o un estante de `Box<dyn …>`: quién se puede presentar.
    pub(super) fn oferta(&mut self, nombre: &str, firma: &str, pide: &[String]) -> Hecho {
        self.tablero(ClaseTablero::Insignias, "oferta")?;
        let detalle = match pide {
            [] => "vale para cualquier tipo".into(),
            [una] => format!("solo con la insignia {una}"),
            varias => format!("solo con las insignias {}", varias.join(" y ")),
        };
        let nuevo = DelGremio {
            clase: ClaseTarjeta::Oferta,
            nombre: nombre.into(),
            insignias: pide.to_vec(),
            // Buscar «impl » costaría 3 KB más en la web: el buscador de textos entero.
            en_corto: !firma.contains('<'),
            ..DelGremio::default()
        };
        let frase = format!("Se cuelga la oferta de `{nombre}`: {detalle}.");
        self.del_gremio(nuevo, firma.into(), detalle, None, frase);
        Ok(())
    }

    /// Alguien usa una habilidad: quien lleva la insignia, la suya; un molde, solo la que promete lo que pide.
    ///
    /// E0369, E0277 y E0599: dentro del molde se usa algo que nadie ha prometido.
    pub(super) fn trabajar(&mut self, quien: &str, con: &str, insignia: Option<&str>) -> Hecho {
        self.tablero(ClaseTablero::Insignias, "trabajar")?;
        if let Some(oferta) = self.la_oferta(quien) {
            let Some(insignia) = insignia else {
                return Err(mal!(
                    "`trabajar` en el molde `{quien}` necesita la `insignia` que hace falta"
                ));
            };
            let sabe = oferta.insignias.iter().any(|i| i == insignia);
            oferta.lista.push(Habilidad {
                nombre: con.into(),
                como: if sabe {
                    ComoHabilidad::Hecha
                } else {
                    ComoHabilidad::Falta
                },
                activa: true,
            });
            let id = oferta.tarjeta.clone();
            if sabe {
                self.cambio(
                    &id,
                    format!(
                        "Dentro de `{quien}` se usa `{con}`: lo promete la insignia `{insignia}`."
                    ),
                );
                return Ok(());
            }
            self.cambio(&id, format!("Dentro de `{quien}` se usa `{con}`."));
            self.poner_estado(&id, EstadoTarjeta::Mal);
            let codigo = match con.chars().next() {
                Some('{') => "E0277",
                Some(c) if c.is_alphabetic() => "E0599",
                _ => "E0369",
            };
            self.falla(
                codigo,
                &[],
                format!(
                    "`{quien}` usa `{con}`, pero no pide la insignia que lo promete: `{insignia}`."
                ),
                &id,
                Vec::new(),
            );
            return Ok(());
        }
        let suya = self.e.definiciones.gremio.iter_mut().find_map(|g| {
            let es = g.clase == ClaseTarjeta::Gremial && g.nombre == quien;
            let habilidad = g.lista.iter_mut().find(|h| es && h.nombre == con)?;
            habilidad.activa = true;
            Some((g.tarjeta.clone(), habilidad.como))
        });
        let Some((id, como)) = suya else {
            return Err(mal!("`{quien}` no sabe hacer `{con}`: falta un `otorgar`"));
        };
        let de_donde = match como {
            ComoHabilidad::DeSerie => "tal como viene con la insignia",
            ComoHabilidad::ASuManera => "a su manera",
            _ => "como lo demostró en el examen",
        };
        self.cambio(&id, format!("`{quien}` hace `{con}` {de_donde}."));
        Ok(())
    }

    /// E0277: el molde pide una insignia que el tipo no lleva.
    pub(super) fn tallar(&mut self, funcion: &str, tipo: &str, insignias: &[String]) -> Hecho {
        self.tablero(ClaseTablero::Insignias, "tallar")?;
        // Si la oferta está colgada, manda lo que pide.
        let pide = match self.la_oferta(funcion) {
            Some(oferta) => oferta.insignias.clone(),
            None => insignias.to_vec(),
        };
        let falta = pide.into_iter().find(|i| !self.lleva(tipo, i));
        // `mayor::<i32>` y `Par<i32>`: cada uno, como se escribe. El tipo de un `impl Trait` no se puede escribir.
        let en_corto = self.la_oferta(funcion).is_some_and(|o| o.en_corto);
        let titulo = if en_corto {
            funcion.to_owned()
        } else if funcion.starts_with(char::is_uppercase) {
            format!("{funcion}<{tipo}>")
        } else {
            format!("{funcion}::<{tipo}>")
        };
        let nuevo = DelGremio {
            clase: ClaseTarjeta::Copia,
            nombre: funcion.into(),
            ..DelGremio::default()
        };
        let (detalle, frase) = match falta {
            Some(_) => (
                format!("no se talla para {tipo}"),
                format!("`{funcion}` no se puede tallar para `{tipo}`."),
            ),
            None => (
                format!("copia del molde para {tipo}"),
                format!("Se talla una copia de `{funcion}` para `{tipo}`."),
            ),
        };
        let id = self.del_gremio(nuevo, titulo, detalle, Some(falta.is_none()), frase);
        if let Some(falta) = falta {
            self.sin_insignia(funcion, tipo, &falta, &id);
        }
        Ok(())
    }

    /// Alguien entra en un estante de `Box<dyn …>`. E0277, si no lleva la insignia que se pide.
    pub(super) fn contratar(&mut self, en: &str, a: &str) -> Hecho {
        self.tablero(ClaseTablero::Insignias, "contratar")?;
        let Some(oferta) = self.la_oferta(en) else {
            return Err(mal!("`contratar`: no hay ninguna `oferta` de `{en}`"));
        };
        let (id, pide) = (oferta.tarjeta.clone(), oferta.insignias.clone());
        let falta = pide.into_iter().find(|i| !self.lleva(a, i));
        let como = match falta {
            Some(_) => ComoHabilidad::Falta,
            None => ComoHabilidad::Hecha,
        };
        if let Some(oferta) = self.la_oferta(en) {
            oferta.lista.push(Habilidad {
                nombre: a.into(),
                como,
                activa: true,
            });
        }
        self.cambio(&id, format!("`{a}` se presenta en `{en}`."));
        if let Some(falta) = falta {
            self.poner_estado(&id, EstadoTarjeta::Mal);
            self.sin_insignia(en, a, &falta, &id);
        }
        Ok(())
    }

    /// La última tarjeta del gremio, señalada: ahí se ha parado el Escribano. Vacío, si no hay gremio.
    pub(super) fn el_ultimo_del_gremio(&mut self) -> Id {
        // En la cinta, quien recoge; donde no hay ni lo uno ni lo otro, nada.
        let id = match self.e.definiciones.gremio.last() {
            Some(ultimo) => ultimo.tarjeta.clone(),
            None => self.e.definiciones.recoge.clone(),
        };
        self.poner_estado(&id, EstadoTarjeta::Mal);
        id
    }

    fn sin_insignia(&mut self, donde: &str, tipo: &str, falta: &str, id: &Id) {
        self.falla(
            "E0277",
            &[],
            format!("`{donde}` pide la insignia `{falta}` y `{tipo}` no la lleva."),
            id,
            Vec::new(),
        );
    }
}

fn habilidades(nombres: &[String], como: ComoHabilidad) -> Vec<Habilidad> {
    let una = |nombre: &String| Habilidad {
        nombre: nombre.clone(),
        como,
        activa: false,
    };
    nombres.iter().map(una).collect()
}
