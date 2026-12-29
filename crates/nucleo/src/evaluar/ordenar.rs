//! Corregir «ordenar las líneas» (T05; plan maestro 6.7.4).
//!
//! Las líneas del programa salen barajadas, a veces con alguna trampa. Hay retos en los que valen
//! varios órdenes; si el enviado no es ninguno, `parejas` dice qué líneas sí están bien puestas
//! respecto a las demás.
//!
//! **Rust que se ve aquí:** `Lineas<'a>` no copia el programa: guarda trozos suyos, y el `'a` dice
//! que no puede durar más que el reto del que salen (parada 13).

use super::parejas::parejas;
use super::{Correccion, Estado, Parte, no_encaja, si_faltan};
use crate::baraja::Baraja;
use crate::contenido::{Conocida, Linea, Reto};
use crate::error::ErrorNucleo;
use crate::fichas::nombres;
use crate::mapa::ordenar;

/// Las líneas del programa, en su orden. No cuentan ni la sangría, que se pone sola, ni las líneas
/// vacías.
pub(crate) struct Lineas<'a>(Vec<LineaDelPrograma<'a>>);

struct LineaDelPrograma<'a> {
    texto: &'a str,
    /// Ya está puesta: no se mueve ni se manda.
    fija: bool,
    /// Las del mismo grupo se pueden cambiar entre sí.
    grupo: Option<usize>,
}

/// Una línea de las que se ofrecen para colocar.
#[derive(Clone, Copy)]
enum Ofrecida<'a> {
    Buena { texto: &'a str },
    Trampa(&'a Conocida<Linea>),
}

impl<'a> Ofrecida<'a> {
    fn texto(self) -> &'a str {
        match self {
            Ofrecida::Buena { texto } => texto,
            Ofrecida::Trampa(trampa) => trampa.valor.texto.trim(),
        }
    }
}

/// Una línea del programa que ha quedado montado.
struct Puesta<'a> {
    texto: &'a str,
    /// Su puesto entre las enviadas. Las fijas no tienen.
    enviada: Option<usize>,
    trampa: bool,
}

impl<'a> Lineas<'a> {
    /// Las del programa del reto. `fijas` y `libres` llevan números de línea, que empiezan en 1.
    pub fn de(reto: &'a Reto, fijas: &[u32], libres: &[Vec<u32>]) -> Lineas<'a> {
        let codigo = reto.codigo.as_ref().map_or("", |c| c.texto.as_str());
        Lineas(
            (1..)
                .zip(codigo.lines())
                .filter(|(_, texto)| !texto.trim().is_empty())
                .map(|(numero, texto)| LineaDelPrograma {
                    texto: texto.trim(),
                    fija: fijas.contains(&numero),
                    grupo: libres.iter().position(|g| g.contains(&numero)),
                })
                .collect(),
        )
    }

    /// Las que ya están puestas, con cuántas de las que se colocan van antes de cada una.
    pub fn fijas(&self) -> Vec<(u8, &'a str)> {
        let mut antes = 0;
        let mut fijas = Vec::new();
        for linea in &self.0 {
            match linea.fija {
                true => fijas.push((antes, linea.texto)),
                false => antes += 1,
            }
        }
        fijas
    }

    fn moviles(&self) -> impl Iterator<Item = &LineaDelPrograma<'a>> {
        self.0.iter().filter(|l| !l.fija)
    }

    /// Las que hay que colocar y las trampas, barajadas. Con cada una, su puesto antes de barajar.
    fn barajadas(
        &self,
        baraja: Baraja,
        trampas: &'a [Conocida<Linea>],
    ) -> Vec<(usize, Ofrecida<'a>)> {
        let buenas = self.moviles().map(|l| Ofrecida::Buena { texto: l.texto });
        let lista = buenas.chain(trampas.iter().map(Ofrecida::Trampa));
        baraja.barajar(lista.enumerate().collect())
    }

    /// Los textos que se ofrecen, en el orden en que se ven.
    pub fn ofrecidas(&self, baraja: Baraja, trampas: &'a [Conocida<Linea>]) -> Vec<&'a str> {
        self.barajadas(baraja, trampas)
            .into_iter()
            .map(|(_, linea)| linea.texto())
            .collect()
    }

    /// El orden del programa, con los índices de las ofrecidas.
    pub fn solucion(&self, baraja: Baraja, trampas: &'a [Conocida<Linea>]) -> Vec<u8> {
        let mut buenas: Vec<(usize, u8)> = (0u8..)
            .zip(self.barajadas(baraja, trampas))
            .filter(|(_, (_, linea))| matches!(linea, Ofrecida::Buena { .. }))
            .map(|(indice, (puesto, _))| (puesto, indice))
            .collect();
        ordenar(&mut buenas);
        buenas.into_iter().map(|(_, indice)| indice).collect()
    }

    // rayos-x: inicio ordenar_lineas
    /// Monta el programa con las líneas enviadas y mira si su orden vale. Si no vale, dice cuáles
    /// están en su sitio y cuáles usan un nombre que todavía no existe.
    pub(super) fn corregir(
        &self,
        baraja: Baraja,
        trampas: &'a [Conocida<Linea>],
        indices: &[u8],
    ) -> Result<Correccion, ErrorNucleo> {
        let ofrecidas = self.barajadas(baraja, trampas);
        let enviadas: Vec<Ofrecida> = indices
            .iter()
            .map(|i| ofrecidas.get(usize::from(*i)).map(|(_, linea)| *linea))
            .collect::<Option<_>>()
            .ok_or_else(|| no_encaja("esa línea no es de este reto"))?;

        let montado = self.montar(&enviadas);
        if self.es_valido(&montado) {
            return Ok(vec![Parte::nueva(Estado::Bien, None); enviadas.len()].into());
        }

        let mut en_su_sitio = vec![false; enviadas.len()];
        for (i, _) in parejas(montado.len(), self.0.len(), |i, j| {
            !montado[i].trampa && self.vale_en(montado[i].texto, j)
        }) {
            if let Some(n) = montado[i].enviada {
                en_su_sitio[n] = true;
            }
        }
        let mut partes = Vec::new();
        for (n, linea) in enviadas.iter().enumerate() {
            partes.push(match linea {
                Ofrecida::Trampa(trampa) => Parte::de(trampa),
                Ofrecida::Buena { .. } => {
                    let falta = self.nombre_que_falta(&montado, n);
                    let bien = en_su_sitio[n] && falta.is_none();
                    let motivo = falta
                        .map(|nombre| format!("Esta línea usa `{nombre}`, que todavía no existe."));
                    Parte::nueva(Estado::segun(bien), motivo)
                }
            });
        }
        let faltan = self.moviles().count().saturating_sub(enviadas.len());
        let conjunto = si_faltan(faltan, "línea", "líneas").or_else(|| {
            // El orden no vale: aunque ninguna línea destaque, no puede quedar todo en verde.
            partes
                .iter()
                .all(|p| p.estado == Estado::Bien)
                .then(|| Parte::nueva(Estado::Mal, None))
        });
        Ok(Correccion {
            partes,
            conjunto,
            ..Correccion::default()
        })
    }
    // rayos-x: fin

    /// El programa entero: las líneas enviadas, con las fijas en su sitio.
    fn montar(&self, enviadas: &[Ofrecida<'a>]) -> Vec<Puesta<'a>> {
        let total = self.moviles().count();
        let mut por_poner = enviadas
            .iter()
            .enumerate()
            .map(|(n, linea)| Puesta {
                texto: linea.texto(),
                enviada: Some(n),
                trampa: matches!(linea, Ofrecida::Trampa(_)),
            })
            .peekable();
        let mut montado = Vec::new();
        let mut antes = 0;
        for linea in &self.0 {
            if !linea.fija {
                antes += 1;
                montado.extend(por_poner.next());
                continue;
            }
            // Si sobran líneas, van antes de las fijas del final.
            if antes == total {
                montado.extend(por_poner.by_ref());
            }
            montado.push(Puesta {
                texto: linea.texto,
                enviada: None,
                trampa: false,
            });
        }
        montado.extend(por_poner);
        montado
    }

    /// ¿Vale este texto en el puesto `j`? Se compara el texto y no la línea: dos `}` son
    /// intercambiables sin tener que decirlo.
    fn vale_en(&self, texto: &str, j: usize) -> bool {
        let puesto = &self.0[j];
        puesto.texto == texto
            || puesto.grupo.is_some()
                && self
                    .0
                    .iter()
                    .any(|l| l.grupo == puesto.grupo && l.texto == texto)
    }

    /// Fuera de los grupos libres, cada línea en su sitio. Dentro, las mismas en cualquier orden.
    fn es_valido(&self, montado: &[Puesta]) -> bool {
        if montado.len() != self.0.len() || montado.iter().any(|p| p.trampa) {
            return false;
        }
        let puestos = || self.0.iter().zip(montado);
        let del_grupo = |grupo: usize| {
            let (mut buenas, mut puestas): (Vec<&str>, Vec<&str>) = puestos()
                .filter(|(linea, _)| linea.grupo == Some(grupo))
                .map(|(linea, puesta)| (linea.texto, puesta.texto))
                .unzip();
            ordenar(&mut buenas);
            ordenar(&mut puestas);
            buenas == puestas
        };
        puestos().all(|(linea, puesta)| match linea.grupo {
            Some(grupo) => del_grupo(grupo),
            None => linea.texto == puesta.texto,
        })
    }

    /// Un nombre que la línea enviada `n` usa antes de que exista, si hay alguno.
    fn nombre_que_falta(&self, montado: &[Puesta], n: usize) -> Option<String> {
        let puesto = montado.iter().position(|p| p.enviada == Some(n))?;
        let (_, usa) = declara_y_usa(montado[puesto].texto);
        let del_programa: Vec<String> = self
            .0
            .iter()
            .flat_map(|linea| declara_y_usa(linea.texto).0)
            .collect();
        let hasta_aqui: Vec<String> = montado[..puesto]
            .iter()
            .flat_map(|puesta| declara_y_usa(puesta.texto).0)
            .collect();
        usa.into_iter()
            .find(|nombre| del_programa.contains(nombre) && !hasta_aqui.contains(nombre))
    }
}

/// Las variables que crea una línea y las que usa. Solo mira `let` y `for`: lo demás (parámetros,
/// constantes, funciones) no se conoce, y de lo que no se conoce no se dice nada.
fn declara_y_usa(linea: &str) -> (Vec<String>, Vec<String>) {
    let sin_condicion = linea
        .strip_prefix("if ")
        .or(linea.strip_prefix("while "))
        .unwrap_or(linea);
    let partida = if let Some(resto) = sin_condicion.strip_prefix("let ") {
        resto.split_once('=').unwrap_or((resto, ""))
    } else if let Some(partes) = linea
        .strip_prefix("for ")
        .and_then(|resto| resto.split_once(" in "))
    {
        partes
    } else {
        return (Vec::new(), nombres(linea));
    };
    let (patron, valor) = partida;
    // `let botin: Vec<Joya>`: lo que va detrás de los dos puntos es el tipo.
    let patron = patron.split(": ").next().unwrap_or(patron);
    let mut crea = nombres(patron);
    // En `let Some(joya)`, `Some` ya existía: las variables van en minúscula.
    crea.retain(|n| !n.starts_with(char::is_uppercase));
    (crea, nombres(valor))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn que_crea_y_que_usa_cada_linea() {
        let caso = |linea| {
            let (crea, usa) = declara_y_usa(linea);
            (crea.join(" "), usa.join(" "))
        };
        let par = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(caso("let mut paradas = 3;"), par("paradas", ""));
        assert_eq!(
            caso("let total: u32 = paradas * 2;"),
            par("total", "paradas")
        );
        assert_eq!(caso("let dinero = dinero * 3;"), par("dinero", "dinero"));
        assert_eq!(caso("for joya in botin {"), par("joya", "botin"));
        assert_eq!(caso("while paradas > 0 {"), par("", "paradas"));
        assert_eq!(caso("if let Some(joya) = caja {"), par("joya", "caja"));
        assert_eq!(caso("println!(\"{paradas}\");"), par("", "paradas"));
        assert_eq!(caso("}"), par("", ""));
    }
}
