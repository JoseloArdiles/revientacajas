//! Las reglas del Escribano: propiedad y préstamos (plan 6.9.4).
//!
//! Cada regla da el mismo código que `rustc`, en la misma línea y con las mismas líneas
//! relacionadas. Está comprobado contra `rustc` 1.100, caso por caso, en `tests/rustc.rs`.
//!
//! **Rust que se ve aquí:** la regla de los préstamos (parada 6) cabe en el `match` de [`choque`]:
//! una pareja, el pase que vive y el que se pide, y tres brazos (parada 8).

use super::Mesa;
use super::sitio::{Permiso, Sitio};
use crate::escena::{
    Casillero, Contenido, Deuda, ErrorPrestamo, Escena, EstadoCasillero, Id, Pase,
};
use crate::guion::TipoPase;
use crate::vidas::Uso;

/// Lo que se quiere hacer con un sitio que quizá esté prestado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Acceso {
    Mirar,
    /// Leerlo para sacar una fotocopia.
    Fotocopiar,
    Prestar(TipoPase),
    Asignar,
    Entregar,
}

/// Qué artículo da pedir un pase `nuevo` mientras otro pase `vivo` sigue en uso sobre el mismo
/// casillero. `None`: se pueden tener a la vez (el núcleo de la regla, plan 6.9.4).
///
/// ```
/// use memoria::TipoPase::{Obra, Visita};
/// use memoria::choque;
///
/// assert_eq!(choque(Visita, Visita), None); // muchos `&` a la vez, sin problema
/// assert_eq!(choque(Visita, Obra), Some("E0502"));
/// assert_eq!(choque(Obra, Obra), Some("E0499"));
/// ```
pub fn choque(vivo: TipoPase, nuevo: TipoPase) -> Option<&'static str> {
    match (vivo, nuevo) {
        (TipoPase::Visita, TipoPase::Visita) => None,
        (TipoPase::Obra, TipoPase::Obra) => Some("E0499"),
        _ => Some("E0502"),
    }
}

/// «de visita» o «de obra».
pub(super) fn clase(tipo: TipoPase) -> &'static str {
    match tipo {
        TipoPase::Visita => "de visita",
        TipoPase::Obra => "de obra",
    }
}

impl Mesa<'_> {
    /// Anota un error del Escribano en la línea del paso. Solo cuenta el primero: el Escribano para
    /// ahí.
    pub fn falla(
        &mut self,
        codigo: &str,
        relacionadas: &[u16],
        mensaje: String,
        culpable: &str,
        piezas: Vec<Id>,
    ) {
        self.falla_en(
            self.ctx.linea,
            codigo,
            relacionadas,
            mensaje,
            culpable,
            piezas,
        );
    }

    /// Como `falla`, pero en otra línea: a veces `rustc` señala donde falta algo y no donde se
    /// nota.
    pub fn falla_en(
        &mut self,
        linea: u16,
        codigo: &str,
        relacionadas: &[u16],
        mensaje: String,
        culpable: &str,
        piezas: Vec<Id>,
    ) {
        if self.fallo.is_some() {
            return;
        }
        // En orden y sin repetir. Con `sort`, estas líneas pesarían 2 KB en el WASM.
        let mut en_orden: Vec<u16> = Vec::new();
        for &otra in relacionadas.iter().filter(|&&l| l != linea) {
            if let Err(sitio) = en_orden.binary_search(&otra) {
                en_orden.insert(sitio, otra);
            }
        }
        // Las normas sin número (los *lints*) no son artículos: van por su nombre. Y hay errores sin ninguna de las dos cosas.
        let clase = match codigo.as_bytes()[0] {
            b'E' => format!("Artículo {codigo}"),
            b's' if codigo == "sintaxis" => "Sin artículo".into(),
            _ => format!("Norma {codigo}"),
        };
        self.fallo = Some(ErrorPrestamo {
            codigo: codigo.into(),
            linea,
            relacionadas: en_orden,
            mensaje: format!("{clase}: {mensaje}"),
            culpable: (!culpable.is_empty()).then(|| culpable.into()),
            piezas_relacionadas: piezas,
        });
    }

    /// E0381 y E0382: usar algo que todavía no tiene valor, o que ya se entregó. Las relacionadas
    /// son donde se declaró y donde se entregó.
    pub fn con_valor(&mut self, sitio: &Sitio) {
        let Some(c) = self.e.casillero(&sitio.raiz).cloned() else {
            return;
        };
        match c.estado {
            EstadoCasillero::SinValor => self.falla(
                "E0381",
                &[c.linea_declaracion],
                format!("`{}` se usa antes de tener valor.", c.nombre),
                &c.id,
                Vec::new(),
            ),
            EstadoCasillero::Movido { linea: movido } if c.gastado => self.falla(
                "E0382",
                &[movido],
                format!(
                    "`{}` era de un solo uso y ya se usó en la línea {movido}: entregó lo que llevaba en el bolsillo.",
                    c.nombre
                ),
                &c.id,
                Vec::new(),
            ),
            EstadoCasillero::Movido { linea: movido } if self.rellenado(sitio, movido) => {}
            EstadoCasillero::Movido { linea: movido } => {
                let linea = self.ultimo_intento(sitio, movido);
                // La pieza relacionada: el casillero que se quedó con la llave.
                let piezas = self
                    .e
                    .casilleros()
                    .filter(|otro| otro.linea_declaracion == movido && otro.id != c.id)
                    .map(|otro| otro.id.clone())
                    .collect();
                self.falla_en(
                    linea,
                    "E0382",
                    &[movido, c.linea_declaracion],
                    format!(
                        "`{}` se usa en la línea {linea}, pero entregó su llave en la línea {movido}.",
                        c.nombre
                    ),
                    &c.id,
                    piezas,
                );
            }
            EstadoCasillero::Vivo => {
                if let Some((campo, movido)) = entregado(&c.contenido, &sitio.lugar.camino) {
                    let linea = self.ultimo_intento(sitio, movido);
                    self.falla_en(
                        linea,
                        "E0382",
                        &[movido],
                        format!(
                            "`{}` se usa en la línea {linea}, pero el campo `{campo}` entregó lo suyo en la línea {movido}.",
                            sitio.escrito
                        ),
                        &c.id,
                        Vec::new(),
                    );
                }
            }
        }
    }

    /// ¿Es una parte de algo entregado que ha vuelto a recibir valor? Con `caja` entregada,
    /// `caja.dueno = ...` ya es un error, pero a partir de ahí `rustc` da `caja.dueno` por bueno.
    fn rellenado(&self, sitio: &Sitio, movido: u16) -> bool {
        let clave = entrega(sitio, movido);
        let camino = &sitio.lugar.camino;
        let mut rellenos = self.e.rellenos.iter();
        rellenos.any(|(c, campo)| *c == clave && camino.starts_with(campo))
    }

    /// Apunta que esa parte de algo entregado recibe valor.
    pub fn rellenar(&mut self, sitio: &Sitio, movido: u16) {
        let relleno = (entrega(sitio, movido), sitio.lugar.camino.clone());
        self.e.rellenos.push(relleno);
    }

    /// La línea en la que `rustc` se queja de que se use algo ya entregado. Solo lo dice una vez por
    /// entrega: en el primer uso o, si después se toca **otra** parte, en el último de esos. Con
    /// `caja` entregada, de `caja.dueno` y luego `caja.capas` señala el segundo.
    fn ultimo_intento(&mut self, sitio: &Sitio, movido: u16) -> u16 {
        let clave = entrega(sitio, movido);
        if self.ctx.vidas.is_none() {
            let camino = &sitio.lugar.camino;
            let anterior = self.e.intentos.iter().position(|(c, _)| *c == clave);
            let otra_parte = anterior.is_none_or(|n| !self.e.intentos[n].1.starts_with(camino));
            if otra_parte {
                if let Some(n) = anterior {
                    self.e.intentos.swap_remove(n);
                }
                self.e.intentos.push((clave.clone(), camino.clone()));
                let uso = self.uso();
                self.e.apuntes.push((clave, uso));
            }
            return self.ctx.linea;
        }
        let bandeja = self.e.bandejas.len().saturating_sub(1);
        let ultimo = self.ctx.usos(&clave).last();
        ultimo.map_or(self.ctx.linea, |uso| uso.linea(bandeja))
    }

    /// E0499, E0502, E0503, E0505 y E0506: hacer algo con un sitio mientras un pase que choca sigue
    /// vivo, es decir, se va a volver a usar.
    ///
    /// Las relacionadas son la línea del préstamo y la de su **primer** uso a partir de ahora.
    pub fn acceso(&mut self, sitio: &Sitio, acceso: Acceso) {
        let hondo = sitio.lugar.camino.len();
        let choca = |deuda: &Deuda| {
            if !deuda.lugar.se_pisa_con(&sitio.lugar) {
                return None;
            }
            match acceso {
                Acceso::Mirar => choque(deuda.tipo, TipoPase::Visita),
                Acceso::Fotocopiar => choque(deuda.tipo, TipoPase::Visita).map(|_| "E0503"),
                Acceso::Prestar(tipo) => choque(deuda.tipo, tipo),
                Acceso::Entregar => Some("E0505"),
                // Guardar otro pase en la variable no toca lo que miraba el viejo.
                Acceso::Asignar => {
                    let a_traves = deuda.lugar.camino.iter().skip(hondo).any(|c| c == "*");
                    (!a_traves).then_some("E0506")
                }
            }
        };
        let Some((codigo, deuda, quien, uso)) = self.vivo(choca) else {
            return;
        };
        let (Some(c), Some(pase)) = (self.e.casillero(&sitio.raiz), self.e.pase(&quien)) else {
            return;
        };
        let culpable = c.id.clone();
        let piezas = piezas_del_pase(pase);
        let (que, titular, desde) = (&sitio.escrito, titular_de(&self.e, pase), deuda.linea);
        let mut relacionadas = vec![desde, uso];
        let mensaje = match acceso {
            Acceso::Prestar(TipoPase::Obra) if codigo == "E0499" => format!(
                "no puede haber dos pases de obra vivos sobre `{que}`. El {titular}, de la línea {desde}, se usa todavía en la línea {uso}."
            ),
            Acceso::Prestar(nuevo) => format!(
                "no se puede dar un pase {} sobre `{que}` mientras el {titular} (pase {}, línea {desde}) se usa todavía en la línea {uso}.",
                clase(nuevo),
                clase(deuda.tipo)
            ),
            Acceso::Mirar | Acceso::Fotocopiar => format!(
                "no se puede mirar `{que}` mientras el {titular} (pase de obra, línea {desde}) se usa todavía en la línea {uso}."
            ),
            Acceso::Asignar => format!(
                "no se puede cambiar `{que}` mientras el {titular} (línea {desde}) se usa todavía en la línea {uso}."
            ),
            Acceso::Entregar => {
                relacionadas.push(c.linea_declaracion);
                format!(
                    "`{que}` no puede entregar su llave mientras el {titular} (línea {desde}) se usa todavía en la línea {uso}."
                )
            }
        };
        self.falla(codigo, &relacionadas, mensaje, &culpable, piezas);
    }

    /// El primer préstamo en pie para el que `choca` da algo: eso que da, el préstamo, el pase que
    /// lo mantiene y la línea en la que ese pase se usa a continuación.
    ///
    /// `rustc` mira los préstamos en el orden en que se piden. Uno lo pueden mantener varios pases
    /// (el que nació con él y los que han salido de ese): cuenta el más cercano al original.
    pub fn vivo<T>(&self, choca: impl Fn(&Deuda) -> Option<T>) -> Option<(T, Deuda, Id, u16)> {
        let ahora = self.e.reloj;
        let mut elegida: Option<(T, &Deuda, &Pase, &Uso)> = None;
        for pase in &self.e.pases {
            let Some(uso) = pase.usos.iter().find(|u| u.reloj > ahora) else {
                continue;
            };
            for deuda in &pase.deudas {
                let antes = elegida.as_ref().is_none_or(|(_, otra, ..)| {
                    (deuda.orden, deuda.saltos) < (otra.orden, otra.saltos)
                });
                if antes && let Some(codigo) = choca(deuda) {
                    elegida = Some((codigo, deuda, pase, uso));
                }
            }
        }
        let (codigo, deuda, pase, uso) = elegida?;
        let bandeja = self.e.bandejas.len().saturating_sub(1);
        Some((codigo, deuda.clone(), pase.id.clone(), uso.linea(bandeja)))
    }

    /// E0596: un pase de obra (o un cambio que lo necesita) sobre algo que no se puede cambiar.
    pub fn permiso_de_obra(&mut self, sitio: &Sitio, para: &str) {
        let que = &sitio.escrito;
        match sitio.permiso {
            Permiso::Abierto | Permiso::Obra => {}
            Permiso::Lacrado => self.obra_sin_mut(
                &sitio.raiz,
                None,
                format!("`{que}` no es `mut`: su casillero está lacrado y {para}."),
            ),
            Permiso::Visita => self.falla(
                "E0596",
                &[],
                format!("`{que}` solo tiene un pase de visita: puede mirar, pero no cambiar."),
                &sitio.raiz.clone(),
                sitio.pases.clone(),
            ),
        }
    }

    /// E0596 sobre una variable sin `mut`. Si se le piden varios pases de obra en líneas distintas,
    /// `rustc` lo dice una sola vez: señala la declaración, que es donde falta el `mut`, y como
    /// relacionadas, todas las líneas que los piden.
    ///
    /// Quién más los pide se sabe por la primera pasada, que los apunta con el `id` del casillero.
    pub fn obra_sin_mut(&mut self, raiz: &str, navaja: Option<u16>, mensaje: String) {
        if self.ctx.vidas.is_none() {
            let uso = self.uso();
            self.e.apuntes.push((raiz.into(), uso));
            return;
        }
        let bandeja = self.e.bandejas.len().saturating_sub(1);
        let mut lineas: Vec<u16> = navaja.into_iter().collect();
        lineas.extend(self.ctx.usos(raiz).iter().map(|uso| uso.linea(bandeja)));
        let aqui = self.ctx.linea;
        let varias = lineas.iter().any(|&l| l != aqui && navaja != Some(l));
        let declarada = self.e.casillero(raiz).map(|c| c.linea_declaracion);
        let linea = declarada.filter(|_| varias).unwrap_or(aqui);
        self.falla_en(linea, "E0596", &lineas, mensaje, raiz, Vec::new());
    }

    /// Un uso, ahora mismo.
    fn uso(&self) -> Uso {
        // Cada función va por la línea en la que llamó a la siguiente; la última, por la del paso.
        let llamadas = self.e.bandejas.iter().skip(1).map(|b| b.llamada);
        Uso {
            reloj: self.e.reloj,
            paso: self.ctx.paso,
            lineas: llamadas.chain([self.ctx.linea]).collect(),
        }
    }

    /// Todos los pases que se usan al usar `contenido`: los que guarda, los de las taquillas que abre
    /// y los que haya detrás de esos pases.
    fn pases_de(&self, contenido: &Contenido, ids: &mut Vec<Id>) {
        for id in contenido.pases() {
            if ids.contains(id) {
                continue;
            }
            ids.push(id.clone());
            if let Some(mirado) = self.e.pase(id).and_then(|p| self.e.contenido(&p.sobre)) {
                self.pases_de(mirado, ids);
            }
        }
        for taquilla in contenido.taquillas() {
            if let Some(t) = self.e.taquilla(taquilla) {
                for dentro in t.forma.dentro() {
                    self.pases_de(dentro, ids);
                }
            }
        }
    }

    /// Apunta que se usan ahora todos los pases de `contenido`.
    pub fn usa_contenido(&mut self, contenido: &Contenido) {
        self.e.reloj += 1;
        if self.ctx.vidas.is_some() {
            return; // Segunda pasada: ya están apuntados.
        }
        let mut ids = Vec::new();
        self.pases_de(contenido, &mut ids);
        let uso = self.uso();
        for id in ids {
            self.e.apuntes.push((id, uso.clone()));
        }
    }

    /// Apunta que se usa la variable `raiz`. Aunque el programa solo toque un campo, para el
    /// Escribano cuentan todos los pases que guarde.
    pub fn usa(&mut self, raiz: &str) {
        let contenido = self
            .e
            .casillero(raiz)
            .map_or(Contenido::Nada, |c| c.contenido.clone());
        self.usa_contenido(&contenido);
    }
}

/// El primer campo entregado en el camino, o dentro de lo que hay al final: su nombre y la línea.
fn entregado<'a>(contenido: &'a Contenido, camino: &[String]) -> Option<(&'a str, u16)> {
    let Contenido::Compuesto { campos, .. } = contenido else {
        return None;
    };
    campos
        .iter()
        .filter(|c| camino.first().is_none_or(|parte| *parte == c.nombre))
        .find_map(|c| match c.movido {
            Some(linea) => Some((c.nombre.as_str(), linea)),
            None => entregado(&c.contenido, camino.get(1..).unwrap_or_default()),
        })
}

/// «pase de `pase_a`» o «pase temporal».
pub(super) fn titular_de(e: &Escena, p: &Pase) -> String {
    match titular(e, p) {
        Some(c) => format!("pase de `{}`", c.nombre),
        None => "pase temporal".into(),
    }
}

fn titular<'a>(e: &'a Escena, p: &Pase) -> Option<&'a Casillero> {
    p.titular.as_deref().and_then(|t| e.casillero(t))
}

/// Las piezas de un pase: el propio pase y, si lo guarda una variable, su casillero.
pub(super) fn piezas_del_pase(p: &Pase) -> Vec<Id> {
    let mut piezas = vec![p.id.clone()];
    piezas.extend(p.titular.clone());
    piezas
}

/// El nombre de una entrega: qué se entregó y en qué línea.
fn entrega(sitio: &Sitio, movido: u16) -> Id {
    format!("{}@{movido}", sitio.raiz)
}
