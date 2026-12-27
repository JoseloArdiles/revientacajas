//! Las cocheras del tranvía (escena `vias`): los `if` y los bucles, sin dibujar la memoria.
//!
//! El programa es un tranvía. Un `if` es una **aguja** con un semáforo que solo entiende `true` y
//! `false`; un bucle, un **circuito** con una parada por vuelta; `break`, la palanca de freno, que con
//! un valor deja un paquete en el **andén**; y `continue`, volver al principio del circuito.
//!
//! El guion no dice qué paradas hay: escribe el bucle tal como está en el código (`for i in 1..4`) y las
//! calcula el motor. Así una lámina no puede dar una vuelta de más.
//!
//! **Rust que se ve aquí:** los bucles son la parada 4. Y `paradas_de` encadena `?` sobre `Option`:
//! si algo de `1..4` no se entiende, la función acaba con `None` en ese punto (parada 11).

use super::{Hecho, Mesa};
use crate::escena::{
    Circuito, ClaseTablero, ClaseTarjeta, Contenido, EstadoTarjeta, Id, Modo, Tarjeta,
};
use crate::guion::{Op, Valor};
use crate::mal::mal;
use crate::texto::Texto;

/// Con más paradas, el dibujo no se lee.
const MAXIMO_DE_PARADAS: i64 = 20;

/// Lo que pone en un bucle cuando se sale del que lo lleva dentro.
const A_MEDIAS: &str = "se deja a medias";

/// Las paradas de un `for` sobre un rango, en su orden, y el final si se queda fuera.
#[derive(Debug, Default, PartialEq, Eq)]
struct Paradas {
    numeros: Vec<i64>,
    /// El `4` de `1..4`, y si va delante (con `.rev()`).
    fuera: Option<(i64, bool)>,
}

/// `1..4`, `1..=4` o `(1..=4).rev()`. `None` si no son números escritos o son demasiados.
fn paradas_de(rango: &str) -> Option<Paradas> {
    let (rango, al_reves) = match rango.strip_suffix(".rev()") {
        Some(r) => (r.strip_prefix('(')?.strip_suffix(')')?, true),
        None => (rango, false),
    };
    let (desde, hasta) = rango.partido("..")?;
    let (hasta, incluido) = match hasta.strip_prefix('=') {
        Some(hasta) => (hasta, true),
        None => (hasta, false),
    };
    let (desde, hasta): (i64, i64) = (desde.parse().ok()?, hasta.parse().ok()?);
    let fin = if incluido { hasta } else { hasta - 1 };
    if fin - desde >= MAXIMO_DE_PARADAS {
        return None;
    }
    let mut numeros: Vec<i64> = (desde..=fin).collect();
    if al_reves {
        numeros.reverse();
    }
    // En un rango vacío (`3..1`) no hay paradas, así que tampoco una que se quede fuera.
    let fuera = (!incluido && !numeros.is_empty()).then_some((hasta, al_reves));
    Some(Paradas { numeros, fuera })
}

fn veces(n: usize) -> String {
    match n {
        1 => "1 vez".into(),
        n => format!("{n} veces"),
    }
}

impl Mesa<'_> {
    /// Las operaciones de esta escena. Devuelve `false` si no es una de ellas.
    pub(super) fn en_las_vias(&mut self, op: &Op) -> Hecho<bool> {
        match op {
            Op::Circuito {
                bucle,
                paradas,
                tipo,
            } => self.circuito(bucle, paradas, tipo.as_deref())?,
            Op::Frenar { valor, a, etiqueta } => {
                self.frenar(valor.as_ref(), a.as_deref(), etiqueta.as_deref())?;
            }
            Op::Saltar { etiqueta } => self.saltar(etiqueta.as_deref())?,
            Op::Acabar => self.acabar()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(super) fn hay_vias(&self) -> bool {
        let clase = self.e.tablero.as_ref().map(|t| t.clase);
        clase == Some(ClaseTablero::Vias)
    }

    /// La fila de debajo de todo, contando la de las paradas de un bucle que aún no ha dado ninguna vuelta.
    fn fila_de_vias(&self) -> u16 {
        let circuitos = self.e.definiciones.circuitos.iter();
        circuitos
            .map(|c| c.fila + 2)
            .max()
            .unwrap_or(0)
            .max(self.fila_nueva())
    }

    fn en_las_tarjetas(&mut self, id: &str, cambio: impl FnOnce(&mut Tarjeta)) {
        let tarjetas = self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas);
        if let Some(t) = tarjetas.into_iter().find(|t| t.id == id) {
            cambio(t);
        }
    }

    /// `for`, `while` o `loop`: pone el circuito. Las paradas de un `for` ya se saben; las de los otros
    /// salen vuelta a vuelta.
    fn circuito(&mut self, escrito: &str, dadas: &[String], tipo: Option<&str>) -> Hecho {
        self.tablero(ClaseTablero::Vias, "circuito")?;
        let bucle = match escrito.partido(": ") {
            Some((etiqueta, bucle)) if etiqueta.starts_with('\'') => bucle,
            _ => escrito,
        };
        let mut variable = None;
        let mut rotulos: Vec<String> = dadas.to_vec();
        let mut fuera = None;
        let detalle = if let Some(resto) = bucle.strip_prefix("for ") {
            let Some((nombre, rango)) = resto.partido(" in ") else {
                return Err(mal!("`circuito`: a «{bucle}» le falta el `in`"));
            };
            variable = Some(nombre.to_string());
            if dadas.is_empty() {
                let Some(paradas) = paradas_de(rango) else {
                    return Err(mal!(
                        "`circuito`: no sé sacar las paradas de «{rango}»; ponlas en `paradas` (como mucho {MAXIMO_DE_PARADAS})"
                    ));
                };
                rotulos = paradas.numeros.iter().map(i64::to_string).collect();
                fuera = paradas.fuera;
            }
            match rotulos.len() {
                0 => "no hay ninguna parada: el tranvía no entra".to_string(),
                n => format!("el tranvía para {}", veces(n)),
            }
        } else if bucle.starts_with("while ") {
            "da vueltas mientras la aguja esté en verde".into()
        } else if bucle == "loop" {
            "vía circular: solo se sale con el freno".into()
        } else {
            return Err(mal!(
                "`circuito`: «{bucle}» no es un `for`, un `while` ni un `loop`"
            ));
        };

        let fila = self.fila_de_vias();
        let sangria = self.e.definiciones.circuitos.len() as u16;
        let poner = |clase, titulo: String, detalle: &str, estado, fila| Tarjeta {
            id: Id::new(),
            clase,
            titulo,
            detalle: detalle.into(),
            estado,
            fila,
            sangria,
        };
        let cabecera = self.tarjeta(
            poner(
                ClaseTarjeta::Circuito,
                escrito.into(),
                &detalle,
                EstadoTarjeta::Activa,
                fila,
            ),
            format!("Empieza el circuito de `{bucle}`: {detalle}."),
        );
        let no_incluida = |n: i64| {
            let falta = EstadoTarjeta::Falta;
            poner(
                ClaseTarjeta::Parada,
                n.to_string(),
                "fuera",
                falta,
                fila + 1,
            )
        };
        if let Some((n, true)) = fuera {
            self.tarjeta(no_incluida(n), format!("La parada {n} no está incluida."));
        }
        let mut paradas = Vec::new();
        for rotulo in rotulos {
            let quieta = EstadoTarjeta::Quieta;
            let parada = poner(ClaseTarjeta::Parada, rotulo, "", quieta, fila + 1);
            paradas.push(self.tarjeta(parada, String::new()));
        }
        if let Some((n, false)) = fuera {
            self.tarjeta(no_incluida(n), format!("La parada {n} no está incluida."));
        }
        let ambitos = self.e.bandejas.last().map_or(0, |b| b.ambitos.len());
        self.e.definiciones.tranvia = Some(cabecera.clone());
        self.e.definiciones.circuitos.push(Circuito {
            cabecera,
            bucle: escrito.into(),
            de_for: variable.is_some(),
            circular: bucle == "loop",
            variable,
            tipo: tipo.unwrap_or("i32").into(),
            paradas,
            vuelta: 0,
            fila,
            ambitos,
        });
        Ok(())
    }

    /// Cierra los bloques que se abrieron dentro de un bucle: su variable y las que declaró esa vuelta.
    fn cerrar_vuelta(&mut self, ambitos: usize) -> Hecho {
        let antes = self.e.cambios.len();
        while ambitos > 0
            && self
                .e
                .bandejas
                .last()
                .is_some_and(|b| b.ambitos.len() > ambitos)
        {
            self.cerrar_ambito()?;
        }
        self.e.cambios.truncate(antes);
        Ok(())
    }

    pub(super) fn vuelta_en_las_vias(&mut self, numero: u32) -> Hecho {
        let Some(c) = self.e.definiciones.circuitos.last().cloned() else {
            return Err(mal!("`vuelta` sin ningún bucle: falta `circuito` antes"));
        };
        if numero != c.vuelta + 1 {
            return Err(mal!(
                "`vuelta` {numero} en «{}»: tocaba la {}",
                c.bucle,
                c.vuelta + 1
            ));
        }
        let puesto = c.vuelta as usize;
        if c.de_for && puesto >= c.paradas.len() {
            return Err(mal!(
                "`vuelta` {numero} en «{}», que solo da {}",
                c.bucle,
                c.paradas.len()
            ));
        }
        self.cerrar_vuelta(c.ambitos)?;
        self.dejar_la_parada(&c);
        // Lo que se decidió en la vuelta anterior ya no cuenta. La aguja de un `while` se acaba de mirar.
        let recientes: Vec<Id> = self.e.cambios.iter().map(|c| c.id.clone()).collect();
        if let Some(t) = &mut self.e.tablero {
            t.tarjetas
                .retain(|t| t.fila <= c.fila + 1 || recientes.contains(&t.id));
        }

        let parada = match c.paradas.get(puesto) {
            Some(id) => id.clone(),
            None => {
                let parada = Tarjeta {
                    id: Id::new(),
                    clase: ClaseTarjeta::Parada,
                    titulo: numero.to_string(),
                    detalle: String::new(),
                    estado: EstadoTarjeta::Activa,
                    fila: c.fila + 1,
                    sangria: self.e.definiciones.circuitos.len() as u16 - 1,
                };
                self.tarjeta(parada, String::new())
            }
        };
        let mut rotulo = String::new();
        self.en_las_tarjetas(&parada, |t| {
            t.estado = EstadoTarjeta::Activa;
            rotulo.clone_from(&t.titulo);
        });
        self.abrir_ambito(false)?;
        let mut frase = format!("Vuelta {numero}");
        if let Some(variable) = &c.variable {
            frase += &format!(" de {}: `{variable}` vale {rotulo}", c.paradas.len());
            let valor = Contenido::Valor { texto: rotulo };
            let linea = self.ctx.linea;
            self.nuevo_casillero(variable, c.tipo, false, Some(valor), linea)?;
        }
        self.cambio(&parada, frase + ".");
        self.e.definiciones.tranvia = Some(parada.clone());
        if let Some(c) = self.e.definiciones.circuitos.last_mut() {
            c.vuelta = numero;
            if puesto == c.paradas.len() {
                c.paradas.push(parada);
            }
        }
        Ok(())
    }

    /// La parada en la que está el tranvía, si la vuelta sigue a medias.
    fn parada_de(c: &Circuito) -> Option<&Id> {
        c.paradas.get((c.vuelta as usize).checked_sub(1)?)
    }

    /// Esa vuelta ya está hecha.
    fn dejar_la_parada(&mut self, c: &Circuito) {
        if let Some(id) = Self::parada_de(c) {
            self.en_las_tarjetas(id, |t| {
                if t.estado == EstadoTarjeta::Activa {
                    t.estado = EstadoTarjeta::Bien;
                }
            });
        }
    }

    /// De qué bucle hablan `break` y `continue`: el de dentro, o el que lleva la etiqueta.
    fn cual(&self, etiqueta: Option<&str>, op: &str) -> Hecho<usize> {
        let circuitos = &self.e.definiciones.circuitos;
        let suyo = |c: &Circuito| match etiqueta {
            Some(e) => c.bucle.strip_prefix(e).is_some_and(|r| r.starts_with(':')),
            None => true,
        };
        match circuitos.iter().rposition(suyo) {
            Some(n) => Ok(n),
            None => Err(mal!("`{op}`: no hay ningún bucle abierto del que hablar")),
        }
    }

    /// Sale del bucle `n`, que se queda con ese `detalle`, y de los que tiene dentro.
    fn salir(&mut self, n: usize, detalle: &str) -> Hecho {
        let fuera = self.e.definiciones.circuitos.split_off(n);
        let ambitos = fuera.first().map_or(0, |c| c.ambitos);
        for (dentro, c) in fuera.iter().enumerate() {
            self.dejar_la_parada(c);
            let suyo = if dentro == 0 { detalle } else { A_MEDIAS };
            self.en_las_tarjetas(&c.cabecera, |t| {
                t.estado = EstadoTarjeta::Bien;
                t.detalle = suyo.into();
            });
        }
        // Sigue por el bucle de fuera, si lo hay; si no, por la vía principal.
        let de_fuera = self.e.definiciones.circuitos.last();
        self.e.definiciones.tranvia = de_fuera.and_then(Self::parada_de).cloned();
        self.cerrar_vuelta(ambitos)
    }

    /// `break`, y `break valor`: lo recibe `a`.
    fn frenar(&mut self, valor: Option<&Valor>, a: Option<&str>, etiqueta: Option<&str>) -> Hecho {
        let n = self.cual(etiqueta, "frenar")?;
        let c = self.e.definiciones.circuitos[n].clone();
        if valor.is_some() && !c.circular {
            return Err(mal!("`frenar` con `valor`: solo un `loop` puede dar uno"));
        }
        let hallado = match valor {
            Some(valor) => {
                let hallado = self.evaluar(valor, None, a.unwrap_or("el andén"))?;
                self.usa_contenido(&hallado.contenido);
                Some(hallado)
            }
            None if a.is_some() => return Err(mal!("`frenar` con `a` y sin `valor`")),
            None => None,
        };
        self.salir(n, &format!("freno echado en la vuelta {}", c.vuelta))?;
        self.cambio(
            &c.cabecera,
            format!("Freno echado: el tranvía sale de `{}`.", c.bucle),
        );
        let Some(hallado) = hallado else {
            return Ok(());
        };
        let titulo = self.e.escrito(&hallado.contenido);
        let frase = format!("En el andén queda {titulo}: es lo que vale el `loop`.");
        let anden = Tarjeta {
            id: Id::new(),
            clase: ClaseTarjeta::Anden,
            titulo,
            detalle: "en el andén".into(),
            estado: EstadoTarjeta::Activa,
            fila: c.fila + 1,
            sangria: n as u16,
        };
        self.tarjeta(anden, frase);
        let Some(a) = a else { return Ok(()) };
        match self.e.buscar(a).filter(|v| v.sin_valor()) {
            Some(_) => self.guardar_en(a, hallado),
            None => self.estrenar(a, hallado, false),
        }
    }

    /// `continue`: lo que queda de la vuelta no se hace, y el tranvía vuelve al principio del circuito.
    fn saltar(&mut self, etiqueta: Option<&str>) -> Hecho {
        let n = self.cual(etiqueta, "saltar")?;
        // Con una etiqueta de fuera, los bucles de dentro se dejan a medias.
        if n + 1 < self.e.definiciones.circuitos.len() {
            self.salir(n + 1, A_MEDIAS)?;
        }
        let c = self.e.definiciones.circuitos[n].clone();
        let Some(parada) = Self::parada_de(&c) else {
            return Err(mal!("`saltar` antes de la primera `vuelta`"));
        };
        self.en_las_tarjetas(parada, |t| {
            t.estado = EstadoTarjeta::Mal;
            t.detalle = "salta".into();
        });
        self.cambio(
            parada,
            "El tranvía se salta el resto de esta vuelta y vuelve al principio del circuito."
                .into(),
        );
        self.e.definiciones.tranvia = Some(c.cabecera);
        self.cerrar_vuelta(c.ambitos)
    }

    /// El bucle acaba solo: a un `for` no le quedan paradas o la condición de un `while` no se cumple.
    fn acabar(&mut self) -> Hecho {
        let n = self.cual(None, "acabar")?;
        let c = self.e.definiciones.circuitos[n].clone();
        if c.circular {
            return Err(mal!("`acabar` en un `loop`: solo se sale con `frenar`"));
        }
        if c.de_for && (c.vuelta as usize) < c.paradas.len() {
            return Err(mal!(
                "`acabar` en «{}» después de {} y tiene {} paradas",
                c.bucle,
                veces(c.vuelta as usize),
                c.paradas.len()
            ));
        }
        let detalle = if c.de_for {
            "no quedan más paradas"
        } else {
            "la aguja está en rojo"
        };
        self.salir(n, detalle)?;
        self.cambio(
            &c.cabecera,
            format!("El circuito de `{}` termina: {detalle}.", c.bucle),
        );
        Ok(())
    }

    /// La aguja de un `if` o de un `while`. Sin resultado, la condición no es un `bool`: el semáforo se
    /// queda en gris.
    pub(super) fn aguja(&mut self, condicion: &str, resultado: Option<bool>) -> Hecho {
        let (estado, detalle, frase) = match resultado {
            Some(true) => (EstadoTarjeta::Bien, "true: por aquí", "se cumple"),
            Some(false) => (EstadoTarjeta::Mal, "false: pasa de largo", "no se cumple"),
            None if self.e.modo == Modo::Revision => (
                EstadoTarjeta::Falta,
                "ni true ni false",
                "no es ni verdadera ni falsa: el semáforo se queda en gris",
            ),
            None => return Err(mal!("`decidir` sin `resultado` en un guion que compila")),
        };
        let frase = format!("La condición `{condicion}` {frase}.");
        // Dentro de un bucle, la misma aguja se vuelve a mirar en cada vuelta.
        let circuitos = &self.e.definiciones.circuitos;
        let desde = circuitos.last().map_or(0, |c| c.fila + 2);
        let sangria = circuitos.len() as u16;
        let tarjetas = self.e.tablero.iter().flat_map(|t| &t.tarjetas);
        let vieja = tarjetas
            .filter(|t| t.clase == ClaseTarjeta::Aguja && t.fila >= desde)
            .find(|t| t.titulo == condicion)
            .map(|t| t.id.clone());
        let id = if let Some(id) = vieja {
            self.en_las_tarjetas(&id, |t| {
                t.estado = estado;
                t.detalle = detalle.into();
            });
            self.cambio(&id, frase);
            id
        } else {
            let aguja = Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Aguja,
                titulo: condicion.into(),
                detalle: detalle.into(),
                estado,
                fila: self.fila_de_vias(),
                sangria,
            };
            self.tarjeta(aguja, frase)
        };
        self.e.definiciones.tranvia = Some(id);
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn paradas(numeros: &[i64], fuera: Option<(i64, bool)>) -> Option<Paradas> {
        Some(Paradas {
            numeros: numeros.to_vec(),
            fuera,
        })
    }

    /// Lo que un guion no puede contar, porque el programa no lo haría.
    #[cfg(feature = "toml")]
    #[test]
    fn un_bucle_no_da_vueltas_de_mas_ni_de_menos() {
        let falla = |bucle: &str, ops: &str| {
            let texto = format!(
                r#"
id = "G04-x"
titulo = "x"
escena = "vias"
codigo = "x"
resultado = {{ tipo = "compila", salida = "" }}
[[paso]]
linea = 1
narracion = "x"
ops = [{{ op = "entrar", funcion = "main" }}, {{ op = "circuito", bucle = "{bucle}" }}, {ops}]
"#
            );
            let guion = crate::leer_toml(&texto).unwrap();
            crate::resolver(&guion).unwrap_err().mensaje
        };
        let vuelta = |n: u32| format!(r#"{{ op = "vuelta", numero = {n} }}"#);
        let acabar = r#"{ op = "acabar" }"#;
        let dos = format!("{}, {}", vuelta(1), vuelta(2));
        assert!(falla("for i in 1..2", &dos).contains("que solo da 1"));
        assert!(falla("for i in 3..1", &vuelta(1)).contains("que solo da 0"));
        assert!(falla("for i in 1..=2", &vuelta(2)).contains("tocaba la 1"));
        let pronto = format!("{}, {acabar}", vuelta(1));
        assert!(falla("for i in 1..=2", &pronto).contains("tiene 2 paradas"));
        assert!(falla("loop", &pronto).contains("solo se sale con `frenar`"));
        let con_valor = r#"{ op = "frenar", valor = { entero = 1 } }"#;
        assert!(falla("while true", con_valor).contains("solo un `loop`"));
    }

    #[test]
    fn las_paradas_de_un_rango() {
        assert_eq!(paradas_de("1..4"), paradas(&[1, 2, 3], Some((4, false))));
        assert_eq!(paradas_de("1..=4"), paradas(&[1, 2, 3, 4], None));
        assert_eq!(
            paradas_de("(1..4).rev()"),
            paradas(&[3, 2, 1], Some((4, true)))
        );
        assert_eq!(paradas_de("(1..=3).rev()"), paradas(&[3, 2, 1], None));
        assert_eq!(paradas_de("3..1"), paradas(&[], None), "un rango vacío");
        assert_eq!(paradas_de("0..20").map(|p| p.numeros.len()), Some(20));
        for no in ["0..21", "1..limite", "turnos", "1..=n", "(1..3)"] {
            assert_eq!(paradas_de(no), None, "{no}");
        }
    }
}
