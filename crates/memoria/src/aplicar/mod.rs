//! `aplicar`: una operación sobre la escena, con el comprobador de préstamos de juguete
//! (plan 6.9.3 y 6.9.4).
//!
//! Cada operación hace dos cosas, en este orden:
//!
//! 1. **Comprueba** las reglas de propiedad y préstamo, como el Escribano: ¿se movió ya esa
//!    llave?, ¿hay un pase de obra vivo?... Si algo falla, prepara el error con el mismo código,
//!    la misma línea principal y las mismas líneas relacionadas que `rustc` (`comprobar.rs`).
//! 2. **Cambia** la escena: casilleros nuevos, llaves que pasan de mano, taquillas que se vacían...
//!
//! Aunque haya error, el cambio se hace igual. Así la lámina puede dibujar el choque (los dos pases
//! de obra a la vez) y los pasos de «Lo que vendría después», que hacen falta para entender el
//! error.
//!
//! ## Qué significa «vivo» (préstamos no léxicos, NLL)
//!
//! Un pase vive desde que se crea hasta su **último uso**, no hasta la `}`. Por eso el guion se
//! recorre dos veces: ver [`crate::vidas`].
//!
//! **Rust que se ve aquí:** la escena llega prestada, con `&`, y se trabaja sobre un `clone`: quien
//! llama conserva la suya tal como estaba (paradas 5 y 6).

mod comprobar;
mod gremio;
mod sellos;
mod sitio;
mod tablero;
mod valores;
mod vias;

pub use comprobar::choque;

use crate::escena::{
    Aguja, Ambito, Aviso, Bandeja, Cambio, CampoCompuesto, Casillero, ClaseCompuesto, ComoAcaba,
    Contenido, Cuenta, Destino, Deuda, ErrorPrestamo, Escena, EstadoCasillero, EstadoTaquilla,
    FormaTaquilla, Hueco, Id, Linterna, Modo, Percha, Taquilla,
};
use crate::guion::{Argumento, Op, Operador, Prestamo, TipoPase, Valor};
use crate::mal::{Mal, mal};
use crate::texto::Texto;
use crate::tipos;
use crate::vidas::Uso;
use comprobar::{Acceso, clase};
use sitio::{Permiso, Sitio};
use valores::Hallado;

/// El casillero escondido en el que un `for` guarda lo que recorre. Ninguna variable se puede llamar
/// así.
const DEL_FOR: &str = "for";

/// Lo que `aplicar` necesita saber además de la escena.
#[derive(Debug, Clone, Copy)]
pub struct Contexto<'a> {
    /// Índice del paso (desde 0).
    pub paso: usize,
    /// Línea del código del paso.
    pub linea: u16,
    /// Cuándo se usa cada pase. `None` en la primera pasada, que es la que lo averigua.
    pub vidas: Option<&'a [(Id, Vec<Uso>)]>,
    /// `true` después del primer error: se dibuja «lo que vendría después» sin comprobar nada,
    /// porque el Escribano ya paró.
    pub sin_comprobar: bool,
}

impl<'a> Contexto<'a> {
    /// Los usos de un pase, si ya se saben.
    fn usos(&self, pase: &str) -> &'a [Uso] {
        let vidas = self.vidas.unwrap_or_default();
        vidas
            .iter()
            .find(|(id, _)| id == pase)
            .map_or(&[], |(_, usos)| usos)
    }
}

/// Por qué no se pudo aplicar una operación.
#[derive(Debug, Clone, PartialEq)]
pub enum Fallo {
    /// El programa no compila: el Escribano para aquí. `escena` es como quedaría la memoria si la
    /// operación siguiera adelante, para dibujar el choque.
    Prestamo {
        error: ErrorPrestamo,
        escena: Box<Escena>,
    },
    /// El guion está mal escrito: una variable que no existe, `mover` un tipo `Copy`...
    /// No es un error del programa sino del autor: lo para la CI.
    Guion(Mal),
}

/// Lo que devuelve cada operación. El error es del **guion**, y se cuenta con una frase.
type Hecho<T = ()> = Result<T, Mal>;

/// Aplica `op` a una copia de `escena` y devuelve la escena nueva.
///
/// Es una función pura: no cambia `escena` y, con los mismos datos, da siempre lo mismo.
pub fn aplicar(escena: &Escena, op: &Op, ctx: &Contexto) -> Result<Escena, Box<Fallo>> {
    let mut mesa = Mesa {
        e: escena.clone(),
        ctx,
        fallo: None,
    };
    mesa.hacer(op).map_err(|m| Box::new(Fallo::Guion(m)))?;
    match mesa.fallo {
        Some(error) if !ctx.sin_comprobar => {
            mesa.e.conflicto = Some(error.clone());
            mesa.e.parar_la_maquina();
            Err(Box::new(Fallo::Prestamo {
                error,
                escena: Box::new(mesa.e),
            }))
        }
        _ => Ok(mesa.e),
    }
}

/// La taquilla de una hipótesis: no llega a existir, así que se calcula en una copia.
pub fn suponer(escena: &Escena, valor: &Valor) -> Result<FormaTaquilla, Mal> {
    let ctx = Contexto {
        paso: 0,
        linea: 0,
        vidas: None,
        sin_comprobar: true,
    };
    let mut mesa = Mesa {
        e: escena.clone(),
        ctx: &ctx,
        fallo: None,
    };
    let hallado = mesa.evaluar(valor, None, "supuesta")?;
    let forma = match &hallado.contenido {
        Contenido::Llave { taquilla, .. } => mesa.e.taquilla(taquilla).map(|t| t.forma.clone()),
        _ => None,
    };
    match forma {
        Some(forma)
            if forma
                .dentro()
                .iter()
                .all(|c| matches!(c, Contenido::Valor { .. })) =>
        {
            Ok(forma)
        }
        _ => Err(mal!(
            "`supuesta` tiene que ser un texto, una lista o un estante de valores sueltos"
        )),
    }
}

/// La escena sobre la que se trabaja mientras se aplica una operación.
struct Mesa<'a> {
    e: Escena,
    ctx: &'a Contexto<'a>,
    /// El primer error del Escribano que ha dado esta operación.
    fallo: Option<ErrorPrestamo>,
}

impl Mesa<'_> {
    fn hacer(&mut self, op: &Op) -> Hecho {
        if self.e.linterna.is_some() {
            return Err(mal!(
                "el programa ya entró en pánico: después no pasa nada más"
            ));
        }
        match op {
            Op::Entrar {
                funcion,
                argumentos,
                firma,
            } => self.entrar(funcion, argumentos, *firma),
            Op::Volver {
                valor,
                a,
                tipo,
                mutable,
                hilos,
                tubo,
            } => self.volver(
                valor.as_ref(),
                a.as_deref().map(|a| (a, *mutable)),
                tipo.as_deref(),
                hilos,
                *tubo,
            ),
            Op::Entregar { valor, a } => self.dejar_en_el_mostrador(valor.as_ref(), a.as_deref()),
            Op::AbrirAmbito => {
                let id = self.abrir_ambito(false)?;
                self.cambio(&id, "Se abre un bloque dentro de la bandeja.".into());
                Ok(())
            }
            Op::CerrarAmbito => self.cerrar_ambito(),
            Op::Declarar {
                variable,
                tipo,
                mutable,
                valor,
                capacidad,
            } => self.declarar(
                variable,
                tipo.as_deref(),
                *mutable,
                valor.as_ref(),
                *capacidad,
            ),
            Op::Asignar { variable, valor } => self.asignar(variable, valor),
            Op::Calcular {
                variable,
                operador,
                numero,
            } => self.calcular(variable, *operador, *numero),
            Op::Mover {
                de,
                a,
                mas: Some(mas),
                mutable,
            } => self.juntar(de, mas, a, *mutable),
            Op::Mover { de, a, mutable, .. } => {
                self.recibir(&Valor::Mover(de.clone()), a, *mutable)
            }
            Op::Copiar { de, a, mutable } => self.recibir(&Valor::Copiar(de.clone()), a, *mutable),
            Op::Clonar { de, a, mutable } => self.recibir(&Valor::Clonar(de.clone()), a, *mutable),
            Op::Prestar {
                de,
                a,
                tipo,
                elemento,
                tramo,
                motivo,
            } => {
                let prestamo = Prestamo {
                    de: de.clone(),
                    tipo: *tipo,
                    elemento: *elemento,
                    tramo: *tramo,
                };
                let hallado = self.dar_pase(&prestamo, a.as_deref(), motivo.as_deref())?;
                match a {
                    None => Ok(()),
                    // Un `let r;` declarado antes recibe aquí su pase; si no, casillero nuevo.
                    Some(a) => match self.e.buscar(a).filter(|v| v.sin_valor()) {
                        Some(_) => self.guardar_en(a, hallado),
                        None => self.estrenar(a, hallado, false),
                    },
                }
            }
            Op::Usar { variable } => self.usar(variable),
            Op::Modificar {
                variable,
                nuevo,
                capacidad,
            } => self.modificar(variable, nuevo, *capacidad),
            Op::Empujar {
                vec,
                valor,
                capacidad,
            } => self.empujar(vec, valor, *capacidad),
            Op::Insertar { mapa, clave, valor } => self.insertar(mapa, clave, valor),
            Op::Sacar {
                de,
                elemento,
                clave,
                a,
                tipo,
                mutable,
            } => self.sacar(
                de,
                *elemento,
                clave.as_ref(),
                a.as_deref().map(|a| (a, *mutable)),
                tipo.as_deref(),
            ),
            Op::Recorrer {
                de,
                a,
                tipo,
                elemento,
            } => self.recorrer(de, a, *tipo, *elemento),
            Op::Llamar { variable, una_vez } => self.llamar(variable, *una_vez),
            Op::Imprimir { texto } => {
                self.solo_si_compila("imprimir")?;
                self.e.terminal.push(texto.clone());
                Ok(())
            }
            Op::Decidir {
                condicion,
                resultado,
            } => {
                if self.hay_vias() {
                    return self.aguja(condicion, *resultado);
                }
                let Some(resultado) = resultado else {
                    return Err(mal!("`decidir` sin `resultado` fuera de la escena `vias`"));
                };
                let que = if *resultado {
                    "se cumple"
                } else {
                    "no se cumple"
                };
                self.cambio("aviso", format!("La condición `{condicion}` {que}."));
                self.e.aviso = Some(Aviso::Decision {
                    condicion: condicion.clone(),
                    resultado: *resultado,
                });
                Ok(())
            }
            Op::Vuelta { numero } if self.hay_vias() => self.vuelta_en_las_vias(*numero),
            Op::Vuelta { numero } => {
                self.cambio("aviso", format!("Vuelta {numero} del bucle."));
                self.e.aviso = Some(Aviso::Vuelta { numero: *numero });
                Ok(())
            }
            Op::Panico {
                mensaje,
                variable,
                elemento,
                tramo,
            } => self.panico(mensaje, variable.as_deref(), *elemento, *tramo),
            Op::Rechazar {
                codigo,
                relacionadas,
                mensaje,
                variable,
                elemento,
                tubo,
            } => {
                if self.e.modo == Modo::Ejecucion {
                    return Err(mal!("`rechazar` en un guion que compila"));
                }
                if *tubo {
                    let texto = String::new();
                    self.e.aviso = Some(Aviso::Tubo { texto });
                }
                let culpable = match (variable, elemento) {
                    (Some(v), Some(indice)) => self.abrir_hueco(&self.sitio(v)?, *indice)?,
                    (Some(v), None) => self.sitio(v)?.raiz,
                    (None, Some(_)) => {
                        return Err(mal!("`rechazar`: `elemento` necesita la `variable`"));
                    }
                    // En las cocheras no hay casilleros que señalar: se señala la aguja.
                    (None, None) if self.hay_vias() => {
                        self.e.definiciones.tranvia.clone().unwrap_or_default()
                    }
                    // Y en la casa del gremio, lo último que se ha puesto encima de la mesa.
                    (None, None) => self.el_ultimo_del_gremio(),
                };
                self.falla(codigo, relacionadas, mensaje.clone(), &culpable, Vec::new());
                Ok(())
            }
            otra if self.en_las_vias(otra)? => Ok(()),
            otra => self.en_el_tablero(otra),
        }
    }

    fn cambio(&mut self, id: &str, texto: String) {
        self.e.cambios.push(Cambio {
            id: id.into(),
            texto,
        });
    }

    fn solo_si_compila(&self, op: &str) -> Hecho {
        match self.e.modo {
            Modo::Ejecucion => Ok(()),
            Modo::Revision => Err(mal!(
                "`{op}` en un guion que no compila: ese programa no llega a ejecutarse"
            )),
        }
    }

    // -----------------------------------------------------------------------------------------
    // Funciones y bloques
    // -----------------------------------------------------------------------------------------

    fn entrar(&mut self, funcion: &str, argumentos: &[Argumento], firma: Option<u16>) -> Hecho {
        // Los argumentos se calculan todavía en la bandeja de quien llama.
        let antes = self.e.cambios.len();
        let mut llegan = Vec::new();
        // De qué casillero sale cada fotocopia.
        let mut originales = Vec::new();
        for a in argumentos {
            let original = match &a.valor {
                Valor::Copiar(v) => self.e.buscar(v).map(|c| c.id.clone()),
                _ => None,
            };
            originales.push(original);
            llegan.push(self.evaluar(&a.valor, a.tipo.as_deref(), &a.parametro)?);
        }
        let valores = llegan.iter().zip(&originales);
        let valores = valores.map(|(l, o)| (self.e.escrito(&l.contenido), o.is_some()));
        let valores: Vec<(String, bool)> = valores.collect();
        if self.pasar_por_las_ventanillas(funcion, valores) {
            return Ok(());
        }
        for llega in &llegan {
            self.usa_contenido(&llega.contenido);
        }

        let id = self.e.nuevo_id('b');
        self.e.bandejas.push(Bandeja {
            id: id.clone(),
            funcion: funcion.into(),
            ambitos: Vec::new(),
            llamada: self.ctx.linea,
        });
        self.abrir_ambito(false)?;
        self.e.cambios.insert(
            antes,
            Cambio {
                id,
                texto: format!("Empieza `{funcion}`: su bandeja se pone encima del mostrador."),
            },
        );
        for ((a, llega), original) in argumentos.iter().zip(llegan).zip(originales) {
            self.contar_llegada(&a.parametro, &llega);
            let tipo = a.tipo.clone().unwrap_or(llega.tipo);
            let linea = firma.unwrap_or(self.ctx.linea);
            let id =
                self.nuevo_casillero(&a.parametro, tipo, a.mutable, Some(llega.contenido), linea)?;
            if let Some(c) = self.e.casillero_mut(&id) {
                c.parametro = true;
            }
            if let Some(original) = original.filter(|_| self.e.con_talleres) {
                self.e.viajes.push((original, id));
            }
        }
        Ok(())
    }

    /// En la escena `taller`, los argumentos entran por las ventanillas de su función. Si no hay uno
    /// por ventanilla, E0061 y `true`: no se llega a llamar.
    fn pasar_por_las_ventanillas(&mut self, funcion: &str, valores: Vec<(String, bool)>) -> bool {
        let taller = self.e.talleres.iter_mut().find(|t| t.nombre == funcion);
        let Some(taller) = taller else {
            return false;
        };
        taller.entra = valores;
        let (pide, llegan) = (taller.ventanillas.len(), taller.entra.len());
        let puestos: Vec<Id> = (0..pide).map(|n| taller.puesto(n)).collect();
        for id in puestos.iter().take(llegan) {
            self.cambio(id, String::new());
        }
        if pide != llegan {
            self.falla(
                "E0061",
                &[],
                format!("tiene que haber un argumento por parámetro: `{funcion}` pide {pide} y la llamada le entrega {llegan}."),
                puestos.get(llegan).map_or("", |id| id),
                Vec::new(),
            );
        }
        pide != llegan
    }

    /// Lo último de una función, o de un bloque que se guarda en `a`.
    fn dejar_en_el_mostrador(&mut self, valor: Option<&Valor>, a: Option<&str>) -> Hecho {
        if let (Some(valor), Some(a)) = (valor, a) {
            return self.asignar(a, valor);
        }
        let retorno = self.e.taller_mut().map(|t| t.retorno.clone());
        let sale = match valor {
            Some(valor) => {
                let hallado = self.evaluar(valor, retorno.as_deref(), "el mostrador")?;
                if !matches!(hallado.contenido, Contenido::Valor { .. }) {
                    return Err(mal!(
                        "`entregar` es para valores sueltos: lo demás va en `volver`"
                    ));
                }
                hallado.contenido
            }
            None => Contenido::Valor { texto: "()".into() },
        };
        let Some(taller) = self.e.taller_mut() else {
            return Err(mal!(
                "`entregar` sin `a` necesita un taller: `declarar_funcion` antes"
            ));
        };
        let (nombre, retorno) = (taller.nombre.clone(), taller.retorno.clone());
        let (linea, mostrador) = (taller.linea, taller.mostrador());
        taller.sale = Some(sale.clone());
        let que = match valor {
            Some(_) => self.e.escrito(&sale),
            None => "la caja vacía, `()`".into(),
        };
        self.cambio(
            &mostrador,
            format!("En el mostrador de salida de `{nombre}` queda {que}."),
        );
        if valor.is_none() && !matches!(retorno.as_str(), "" | "()") {
            self.falla_en(
                linea,
                "E0308",
                &[],
                format!(
                    "`{nombre}` promete un `{retorno}`, pero su última línea acaba en `;`: en el mostrador solo queda la caja vacía, `()`."
                ),
                &mostrador,
                Vec::new(),
            );
        }
        Ok(())
    }

    fn abrir_ambito(&mut self, vuelta: bool) -> Hecho<Id> {
        let id = self.e.nuevo_id('a');
        let linea_apertura = self.ctx.linea;
        let Some(bandeja) = self.e.bandejas.last_mut() else {
            return Err(mal!(
                "`abrir_ambito` fuera de una función: falta `entrar` antes"
            ));
        };
        bandeja.ambitos.push(Ambito {
            id: id.clone(),
            linea_apertura,
            casilleros: Vec::new(),
            vuelta,
        });
        Ok(id)
    }

    /// Cierra el bloque más interno. Antes, E0597: un pase a algo de dentro que se usa después.
    fn cerrar_ambito(&mut self) -> Hecho {
        let ambito = self.e.bandejas.last().and_then(|b| b.ambitos.last());
        let Some(ambito) = ambito.cloned() else {
            return Err(mal!("`cerrar_ambito` sin ningún bloque abierto"));
        };

        // 1. ¿Algo de este bloque sigue prestado?
        let linea = self.ctx.linea;
        for c in ambito.casilleros.iter().rev() {
            let suyo = |d: &Deuda| (d.lugar.casillero == c.id && !d.lugar.ajeno()).then_some(());
            let Some(((), deuda, quien, uso)) = self.vivo(suyo) else {
                continue;
            };
            let Some(pase) = self.e.pase(&quien) else {
                continue;
            };
            let titular = comprobar::titular_de(&self.e, pase);
            let piezas = comprobar::piezas_del_pase(pase);
            let mut relacionadas = vec![c.linea_declaracion, linea, uso];
            relacionadas.extend(pase.coleccion);
            self.falla_en(
                deuda.linea,
                "E0597",
                &relacionadas,
                format!(
                    "`{}` se libera al cerrar el bloque en la línea {linea}, pero el {titular} se usa todavía en la línea {uso}.",
                    c.nombre
                ),
                &c.id,
                piezas,
            );
            break;
        }

        // 2. Vaciar, en orden inverso al de declaración, las taquillas de quien aún tiene la llave.
        for c in ambito.casilleros.iter().rev() {
            self.vaciar(&c.contenido);
        }
        self.retirar(&ambito.casilleros);

        let Some(bandeja) = self.e.bandejas.last_mut() else {
            return Ok(());
        };
        bandeja.ambitos.pop();
        if bandeja.ambitos.is_empty() {
            let (id, funcion) = (bandeja.id.clone(), bandeja.funcion.clone());
            self.e.bandejas.pop();
            let frase = format!("Termina `{funcion}`: su bandeja se retira del mostrador.");
            self.cambio(&id, frase);
        } else {
            self.cambio(&ambito.id, "Se cierra el bloque.".into());
        }
        Ok(())
    }

    /// Estos casilleros van a desaparecer. Los pases que guardaban se van con ellos, y las variables
    /// que tapaban se vuelven a ver.
    fn retirar(&mut self, casilleros: &[Casillero]) {
        let es_suyo = |id: &Id| casilleros.iter().any(|c| c.id == *id);
        self.e
            .pases
            .retain(|p| !p.titular.as_ref().is_some_and(es_suyo));
        let Some(bandeja) = self.e.bandejas.last_mut() else {
            return;
        };
        for se_va in casilleros.iter().rev() {
            let tapado = bandeja
                .ambitos
                .iter_mut()
                .flat_map(|a| a.casilleros.iter_mut())
                .take_while(|c| c.id != se_va.id)
                .filter(|c| c.nombre == se_va.nombre && !es_suyo(&c.id))
                .last();
            if let Some(tapado) = tapado {
                tapado.tapado = false;
            }
        }
    }

    fn volver(
        &mut self,
        valor: Option<&Valor>,
        a: Option<(&str, bool)>,
        tipo: Option<&str>,
        hilos: &[String],
        tubo: bool,
    ) -> Hecho {
        let Some(bandeja) = self.e.bandejas.last() else {
            return Err(mal!("`volver` fuera de una función: falta `entrar` antes"));
        };
        let (funcion, llamada) = (bandeja.id.clone(), bandeja.llamada);
        let locales: Vec<Id> = bandeja
            .ambitos
            .iter()
            .flat_map(|a| a.casilleros.iter().map(|c| c.id.clone()))
            .collect();
        let mut vuelve = None;
        let mut pases = Vec::new();
        // En la escena `taller`, el resultado sale por el mostrador de la función.
        let taller = self.e.taller_mut().map(|t| t.clone());
        if let Some(t) = &taller {
            vuelve = t.sale.clone().map(|contenido| Hallado {
                contenido,
                tipo: t.retorno.clone(),
                contado: false,
            });
        }
        // El tipo del resultado lo dice la firma.
        let promete = taller.as_ref().map(|t| t.retorno.as_str());
        let tipo = tipo.or(promete.filter(|r| !r.is_empty()));
        if let Some(valor) = valor {
            let para = a.map_or("quien llamó", |(a, _)| a);
            let hallado = self.evaluar(valor, tipo, para)?;
            self.usa_contenido(&hallado.contenido);
            self.pases_guardados(&hallado.contenido, &mut pases);
            self.que_no_sea_de_aqui(&pases, &locales);
            self.atar(&pases, hilos)?;
            if let Some(t) = self.e.taller_mut() {
                t.sale = Some(hallado.contenido.clone());
            }
            if tubo {
                let texto = self.e.escrito(&hallado.contenido);
                self.cambio("aviso", format!("`?` devuelve {texto} a quien llamó."));
                self.e.aviso = Some(Aviso::Tubo { texto });
            }
            vuelve = Some(hallado);
        }
        if a.is_some() && vuelve.is_none() {
            return Err(mal!(
                "`volver` con `a` y sin `valor`: no hay nada que recibir"
            ));
        }
        while self.e.bandejas.last().is_some_and(|b| b.id == funcion) {
            self.cerrar_ambito()?;
        }

        // Ya en la bandeja de quien llamó: para él, el pase nace en la línea de la llamada.
        for id in &pases {
            let Some(n) = self.e.pases.iter().position(|p| p.id == *id) else {
                continue;
            };
            let mut pase = self.e.pases[n].clone();
            pase.desde = llamada;
            self.medir_vida(&mut pase);
            self.e.pases[n] = pase;
        }
        let Some(vuelve) = vuelve else {
            return Ok(());
        };
        let Some((a, mutable)) = a else {
            // Nadie lo guarda: dura lo que dura la línea.
            self.vaciar(&vuelve.contenido);
            return Ok(());
        };
        let espera = self.e.buscar(a).filter(|c| c.sin_valor());
        let id = if let Some(id) = espera.map(|c| c.id.clone()) {
            self.guardar_en(a, vuelve)?;
            id
        } else {
            self.contar_llegada(a, &vuelve);
            let tipo = tipo.map_or(vuelve.tipo, String::from);
            self.nuevo_casillero(a, tipo, mutable, Some(vuelve.contenido), llamada)?
        };
        self.e.viajes.extend(taller.map(|t| (t.mostrador(), id)));
        Ok(())
    }

    /// E0515: devolver un pase a algo que se queda en la bandeja que se retira.
    fn que_no_sea_de_aqui(&mut self, pases: &[Id], locales: &[Id]) {
        for id in pases {
            let Some(pase) = self.e.pase(id) else {
                continue;
            };
            let suya = pase
                .deudas
                .iter()
                .find(|d| !d.lugar.ajeno() && locales.contains(&d.lugar.casillero));
            let Some(deuda) = suya.cloned() else {
                continue;
            };
            let nombre = self.e.casillero(&deuda.lugar.casillero);
            let nombre = nombre.map(|c| c.nombre.clone()).unwrap_or_default();
            self.falla(
                "E0515",
                &[deuda.linea],
                format!(
                    "la función devuelve un pase a `{nombre}`, pero `{nombre}` se queda en su bandeja y desaparece con ella."
                ),
                &deuda.lugar.casillero,
                vec![id.clone()],
            );
        }
    }

    /// Con el mismo `'a`, lo que miran los parámetros `hilos` tiene que durar lo que el resultado,
    /// aunque esta vez el resultado haya salido de otro.
    fn atar(&mut self, pases: &[Id], hilos: &[String]) -> Hecho {
        let mut deudas = Vec::new();
        for hilo in hilos {
            let sitio = self.sitio(hilo)?;
            let Some(contenido) = self.e.contenido(&sitio.destino).cloned() else {
                continue;
            };
            let mut atados = Vec::new();
            self.pases_guardados(&contenido, &mut atados);
            for id in atados {
                deudas.extend(self.deudas_de(&id));
            }
        }
        for p in self.e.pases.iter_mut().filter(|p| pases.contains(&p.id)) {
            for deuda in &deudas {
                if p.deudas.iter().all(|d| d.orden != deuda.orden) {
                    p.deudas.push(deuda.clone());
                }
            }
            if !hilos.is_empty() {
                p.hilo = Some("'a".into());
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // Variables
    // -----------------------------------------------------------------------------------------

    /// Mete un casillero nuevo en el ámbito de arriba. Si ya había otro con ese nombre, lo tapa.
    fn nuevo_casillero(
        &mut self,
        nombre: &str,
        tipo: String,
        mutable: bool,
        contenido: Option<Contenido>,
        linea: u16,
    ) -> Hecho<Id> {
        if let Some(viejo) = self.e.buscar(nombre).map(|v| v.id.clone())
            && let Some(viejo) = self.e.casillero_mut(&viejo)
        {
            viejo.tapado = true;
        }
        let id = self.e.nuevo_id('c');
        let con_valor = contenido.is_some();
        let contenido = contenido.unwrap_or(Contenido::Nada);
        self.poner_titular(&contenido, Some(&id));
        let copia = self.e.es_copia(&tipo);
        let bandeja = self.e.bandejas.last_mut();
        let Some(ambito) = bandeja.and_then(|b| b.ambitos.last_mut()) else {
            return Err(mal!(
                "`{nombre}` se declara fuera de una función: falta `entrar` antes"
            ));
        };
        ambito.casilleros.push(Casillero {
            id: id.clone(),
            nombre: nombre.into(),
            tipo,
            mutable,
            copia,
            estado: if con_valor {
                EstadoCasillero::Vivo
            } else {
                EstadoCasillero::SinValor
            },
            tapado: false,
            contenido,
            linea_declaracion: linea,
            linea_valor: con_valor.then_some(linea),
            parametro: false,
            gastado: false,
        });
        self.cambio(&id, String::new());
        Ok(id)
    }

    /// Una variable nueva con un valor que acaba de llegar.
    fn estrenar(&mut self, nombre: &str, hallado: Hallado, mutable: bool) -> Hecho {
        self.contar_llegada(nombre, &hallado);
        let linea = self.ctx.linea;
        let id = self.nuevo_casillero(
            nombre,
            hallado.tipo,
            mutable,
            Some(hallado.contenido),
            linea,
        )?;
        self.contar_molde(&id);
        Ok(())
    }

    /// En la escena `molde`, cuánto ocupa el casillero y qué números caben en él.
    fn contar_molde(&mut self, casillero: &str) {
        let molde = self.e.casillero(casillero).and_then(|c| self.e.molde_de(c));
        let Some(molde) = molde else { return };
        let bytes = if molde.bytes == 1 { "byte" } else { "bytes" };
        let tope = molde.tope.map_or_else(String::new, |(menor, mayor)| {
            format!(" y caben los números del {menor} al {mayor}")
        });
        self.cambio("", format!("Ocupa {} {bytes}{tope}.", molde.bytes));
    }

    fn recibir(&mut self, valor: &Valor, a: &str, mutable: bool) -> Hecho {
        let hallado = self.evaluar(valor, None, a)?;
        self.estrenar(a, hallado, mutable)
    }

    /// `let a = de + &mas;`: la llave de `de` pasa a `a`, y su texto crece con una copia del otro.
    fn juntar(&mut self, de: &str, mas: &str, a: &str, mutable: bool) -> Hecho {
        self.usar(mas)?;
        let mirado = self.hasta_el_final(self.sitio(mas)?)?.destino;
        let cola = match self.e.contenido(&mirado) {
            Some(Contenido::Llave { taquilla, .. }) => match self.e.taquilla(taquilla) {
                Some(t) => match &t.forma {
                    FormaTaquilla::Texto { texto } => Some(texto.clone()),
                    _ => None,
                },
                None => None,
            },
            Some(Contenido::Rotulo { rotulo }) => (self.e.rotulos.iter())
                .find(|r| r.id == *rotulo)
                .map(|r| r.texto.clone()),
            _ => None,
        };
        let hallado = self.entregar(de, a)?;
        let contenido = hallado.contenido.clone();
        self.estrenar(a, hallado, mutable)?;
        let Contenido::Llave { taquilla, .. } = contenido else {
            return Ok(());
        };
        let (Some(cola), Some(t)) = (cola, self.e.taquilla_mut(&taquilla)) else {
            return Ok(());
        };
        if let FormaTaquilla::Texto { texto } = &mut t.forma {
            texto.push_str(&cola);
            t.ocupado = texto.len();
            // Cuánto sitio pide para crecer, solo lo dice una sonda.
            t.capacidad = None;
        }
        self.contar_taquilla(&taquilla, &format!("`+` le pega detrás «{cola}»"));
        Ok(())
    }

    /// Cuenta qué guarda una variable nueva, si no se ha contado ya de dónde sale.
    fn contar_llegada(&mut self, variable: &str, hallado: &Hallado) {
        if hallado.contado {
            return;
        }
        let tipo = &hallado.tipo;
        let frase = match &hallado.contenido {
            Contenido::Llave { taquilla, .. } => format!(
                "`{variable}` ({tipo}) es dueño de la taquilla {:02}: {}. En la bandeja solo queda la llave.",
                self.numero(taquilla),
                self.describir_taquilla(taquilla)
            ),
            Contenido::Rotulo { .. } if self.e.molde => format!(
                "`{variable}` ({tipo}) mira un tramo de cinta con el texto {}. El casillero solo guarda dónde empieza el tramo y cuánto mide.",
                self.e.escrito(&hallado.contenido)
            ),
            Contenido::Rotulo { .. } => format!(
                "`{variable}` ({tipo}) mira un rótulo pintado, {}: no ocupa ninguna taquilla y dura todo el programa.",
                self.e.escrito(&hallado.contenido)
            ),
            otro => {
                let numeros: Vec<String> = otro
                    .taquillas()
                    .into_iter()
                    .map(|t| format!("{:02}", self.numero(t)))
                    .collect();
                let llaves = match numeros.len() {
                    0 => String::new(),
                    1 => format!(" Dentro va la llave de la taquilla {}.", numeros[0]),
                    _ => format!(
                        " Dentro van las llaves de las taquillas {}.",
                        numeros.join(", ")
                    ),
                };
                format!(
                    "`{variable}` ({tipo}) guarda {} en la bandeja.{llaves}",
                    self.e.escrito(otro)
                )
            }
        };
        self.cambio("", frase);
    }

    fn declarar(
        &mut self,
        variable: &str,
        tipo: Option<&str>,
        mutable: bool,
        valor: Option<&Valor>,
        capacidad: Option<usize>,
    ) -> Hecho {
        let Some(valor) = valor else {
            let Some(tipo) = tipo else {
                return Err(mal!(
                    "`let {variable};` sin valor necesita `tipo`: el motor no lo puede deducir"
                ));
            };
            let id = self.nuevo_casillero(variable, tipo.into(), mutable, None, self.ctx.linea)?;
            let frase =
                format!("`{variable}` ({tipo}) tiene casillero, pero todavía no tiene valor.");
            self.cambio("", frase);
            self.contar_molde(&id);
            return Ok(());
        };
        let mut hallado = self.evaluar(valor, tipo, variable)?;
        if let Some(tipo) = tipo {
            hallado.tipo = tipo.into();
        }
        if let Some(capacidad) = capacidad {
            let Contenido::Llave { taquilla, .. } = &hallado.contenido else {
                return Err(mal!(
                    "`{variable}` no tiene taquilla: `capacidad` no vale aquí"
                ));
            };
            self.poner_capacidad(taquilla, Some(capacidad))?;
        }
        self.estrenar(variable, hallado, mutable)
    }

    /// La capacidad que dice el guion. No puede ser menor que lo que hay dentro.
    fn poner_capacidad(&mut self, taquilla: &str, capacidad: Option<usize>) -> Hecho {
        let Some(t) = self.e.taquilla_mut(taquilla) else {
            return Ok(());
        };
        if let Some(c) = capacidad.filter(|c| *c < t.ocupado) {
            return Err(mal!(
                "capacidad {c}: en la taquilla {:02} hay {}",
                t.numero,
                t.ocupado
            ));
        }
        t.capacidad = capacidad;
        Ok(())
    }

    fn asignar(&mut self, variable: &str, valor: &Valor) -> Hecho {
        let tipo = self.sitio(variable)?.tipo;
        let hallado = self.evaluar(valor, Some(&tipo), variable)?;
        self.guardar_en(variable, hallado)
    }

    /// `cerrojos += 10;`. Al compilar en depuración, `rustc` añade a la cuenta la comprobación de que
    /// cabe, y si no cabe el programa entra en pánico sin guardarla. Con `--release` no la añade.
    fn calcular(&mut self, variable: &str, operador: Operador, numero: i64) -> Hecho {
        let sitio = self.hasta_el_final(self.sitio(variable)?)?;
        self.con_valor(&sitio);
        self.acceso(&sitio, Acceso::Fotocopiar);
        let tipo = sitio.tipo.clone();
        let antes = match self.e.contenido(&sitio.destino) {
            // No llegó a tener valor: el error ya está dicho.
            Some(Contenido::Nada) => return Ok(()),
            Some(Contenido::Valor { texto }) => texto.parse::<i64>().ok(),
            _ => None,
        };
        let (signo, en_ingles) = match operador {
            Operador::Suma => ("+", "add"),
            Operador::Resta => ("-", "subtract"),
            Operador::Producto => ("*", "multiply"),
        };
        let resultado = antes.zip(tipos::tope(&tipo)).and_then(|(antes, tope)| {
            let resultado = match operador {
                Operador::Suma => antes.checked_add(numero),
                Operador::Resta => antes.checked_sub(numero),
                Operador::Producto => antes.checked_mul(numero),
            }?;
            let vuelta = tipos::dar_la_vuelta(&tipo, resultado)?;
            Some((antes, tope, resultado, vuelta))
        });
        let Some((antes, (menor, mayor), resultado, vuelta)) = resultado else {
            return Err(mal!(
                "`{variable}`: `calcular` solo sabe de enteros, y no de los más grandes"
            ));
        };
        let escrita = format!("{antes} {signo} {numero} = {resultado}");
        let como = match vuelta == resultado {
            true => ComoAcaba::Cabe,
            false if self.e.optimizado => ComoAcaba::DaLaVuelta,
            false => ComoAcaba::Bloqueada,
        };
        let frase = match como {
            ComoAcaba::Cabe => format!("{escrita}: cabe en un `{tipo}`."),
            ComoAcaba::Bloqueada => format!(
                "{escrita} no cabe en un `{tipo}`, que va del {menor} al {mayor}: la cuenta no se guarda y `{variable}` sigue valiendo {antes}."
            ),
            ComoAcaba::DaLaVuelta => format!(
                "{escrita} no cabe en un `{tipo}`, que va del {menor} al {mayor}: en modo optimizado nadie lo comprueba y el número da la vuelta."
            ),
        };
        self.cambio("bascula", frase);
        if como == ComoAcaba::Bloqueada {
            if self.e.modo == Modo::Revision {
                return Err(mal!(
                    "{escrita} no cabe en un `{tipo}`, y ese programa no llega a ejecutarse: si lo para el Escribano, usa `rechazar`"
                ));
            }
            let mensaje = format!("attempt to {en_ingles} with overflow");
            self.panico(&mensaje, Some(variable), None, None)?;
        } else {
            let texto = vuelta.to_string();
            self.guardar_en(
                &sitio.escrito,
                Hallado {
                    contenido: Contenido::Valor { texto },
                    tipo,
                    contado: false,
                },
            )?;
        }
        let cuenta = Cuenta { escrita, como };
        self.e.bascula = self.e.en_la_bascula(variable, Some(cuenta));
        Ok(())
    }

    /// Guarda un valor en un sitio que ya existe. Lo que hubiera se vacía **después** de llegar lo
    /// nuevo, como en Rust.
    fn guardar_en(&mut self, variable: &str, hallado: Hallado) -> Hecho {
        // Se busca ahora: calcular el valor puede haberlo cambiado, como en `v = crecer(v)`.
        let sitio = self.sitio(variable)?;
        let Some(c) = self.e.casillero(&sitio.raiz).cloned() else {
            return Ok(());
        };
        let mut no_entra = false;
        if sitio.lugar.camino.is_empty() && !sitio.en_hueco {
            // Antes de guardar lo nuevo hay que vaciar lo viejo: si está prestado, el Escribano no
            // llega a mirar si el casillero está lacrado. Un número no se vacía.
            if !self.e.es_copia(&c.tipo) && !c.tipo.starts_with('&') {
                self.acceso(&sitio, Acceso::Asignar);
            }
            // E0384: dar valor otra vez a un casillero lacrado (sin `mut`).
            if !c.sin_valor() && !c.mutable {
                let primera = c.linea_valor.unwrap_or(c.linea_declaracion);
                // De un parámetro, `rustc` no señala otra línea: ya llegó con su valor.
                let relacionadas = if c.parametro { vec![] } else { vec![primera] };
                self.falla(
                    "E0384",
                    &relacionadas,
                    format!(
                        "`{variable}` ya recibió valor en la línea {primera} y su casillero está lacrado (no es `mut`)."
                    ),
                    &c.id,
                    Vec::new(),
                );
                // El lacre no cede: se queda lo que había. Solo con lo que se copia, que no cambia nada de lo
                // que viene detrás; a un casillero vaciado, para `rustc` esto le da un valor nuevo.
                no_entra = c.estado == EstadoCasillero::Vivo
                    && self.e.es_copia(&c.tipo)
                    && !c.tipo.starts_with('&');
            }
        } else {
            if c.estado != EstadoCasillero::Vivo {
                // `rustc` se queja del dueño del campo, no del campo.
                let mut dueno = sitio.clone();
                if dueno.lugar.camino.last().is_some_and(|c| c != "*") {
                    dueno.lugar.camino.pop();
                }
                self.con_valor(&dueno);
                if let EstadoCasillero::Movido { linea } = c.estado {
                    self.rellenar(&sitio, linea);
                }
            }
            // Igual que con un casillero: si no hay permiso, el campo se queda con lo que tenía.
            no_entra = !self.permiso_de_asignar(&sitio)
                && self.e.es_copia(&sitio.tipo)
                && !sitio.tipo.starts_with('&')
                && !sitio.cortado;
            self.usa(&sitio.raiz);
        }
        self.acceso(&sitio, Acceso::Asignar);

        if no_entra {
            let habia = self.e.contenido(&sitio.destino).unwrap_or(&c.contenido);
            let (nuevo, viejo) = (self.e.escrito(&hallado.contenido), self.e.escrito(habia));
            self.cambio(
                "",
                format!("El valor nuevo, {nuevo}, no entra: `{variable}` sigue valiendo {viejo}."),
            );
            self.halo(&sitio.destino);
            return Ok(());
        }
        if !hallado.contado {
            let frase = match &hallado.contenido {
                Contenido::Llave { taquilla, .. } => format!(
                    "`{variable}` recibe la llave de la taquilla {:02}: {}.",
                    self.numero(taquilla),
                    self.describir_taquilla(taquilla)
                ),
                otro => format!("`{variable}` pasa a valer {}.", self.e.escrito(otro)),
            };
            self.cambio("", frase);
        }
        // El pase viejo ya no está aquí: lo que salió de él deja de contar como prestado de esta
        // variable.
        for p in &mut self.e.pases {
            p.deudas.retain(|d| {
                let a_traves = d.lugar.camino.get(sitio.lugar.camino.len());
                !(d.lugar.se_pisa_con(&sitio.lugar) && a_traves.is_some_and(|c| c == "*"))
            });
        }
        if sitio.cortado {
            // Detrás de un error: el sitio ya no existe y lo nuevo se pierde.
            self.vaciar(&hallado.contenido);
            return Ok(());
        }
        let linea = self.ctx.linea;
        let dueno = self.e.dueno_de(&sitio.destino).map(|c| c.id.clone());
        self.poner_titular(&hallado.contenido, dueno.as_deref());
        let viejo = self.e.poner(&sitio.destino, hallado.contenido, None);
        if let Destino::Casillero { casillero } = &sitio.destino
            && let Some(c) = self.e.casillero_mut(casillero)
        {
            c.estado = EstadoCasillero::Vivo;
            c.gastado = false;
            c.linea_valor.get_or_insert(linea);
        }
        if let Some(viejo) = viejo {
            self.vaciar(&viejo);
            let mut sueltos = Vec::new();
            self.pases_guardados(&viejo, &mut sueltos);
            self.e.pases.retain(|p| !sueltos.contains(&p.id));
        }
        self.halo(&sitio.destino);
        Ok(())
    }

    /// E0594: cambiar algo de una variable que no es `mut`, o a través de un pase de visita. Dice si se
    /// puede.
    fn permiso_de_asignar(&mut self, sitio: &Sitio) -> bool {
        let motivo = match sitio.permiso {
            Permiso::Abierto | Permiso::Obra => return true,
            Permiso::Lacrado => "su casillero está lacrado (no es `mut`)",
            Permiso::Visita => "solo se tiene un pase de visita: se puede mirar, pero no cambiar",
        };
        let mensaje = format!("no se puede cambiar `{}`: {motivo}.", sitio.escrito);
        self.falla("E0594", &[], mensaje, &sitio.raiz, sitio.pases.clone());
        false
    }

    /// Halo en la pieza en la que está un sitio.
    fn halo(&mut self, sitio: &Destino) {
        match sitio {
            Destino::Casillero { casillero } | Destino::Campo { casillero, .. } => {
                self.cambio(&casillero.clone(), String::new());
            }
            Destino::Elemento { taquilla, .. } | Destino::Tramo { taquilla, .. } => {
                self.cambio(&taquilla.clone(), String::new());
            }
            Destino::Rotulo { rotulo } => self.cambio(&rotulo.clone(), String::new()),
        }
    }

    fn usar(&mut self, variable: &str) -> Hecho {
        let sitio = self.sitio(variable)?;
        self.con_valor(&sitio);
        self.acceso(&sitio, Acceso::Mirar);
        self.usa(&sitio.raiz);
        let frase = match self.e.contenido(&sitio.destino) {
            _ if self.fallo.is_some() => format!("`{variable}` quiere mirar, pero no puede."),
            Some(Contenido::Llave { taquilla, .. }) => format!(
                "`{variable}` mira su taquilla, la {:02}: tiene la llave.",
                self.numero(taquilla)
            ),
            Some(Contenido::Pase { pase }) => match self.e.pase(pase) {
                Some(p) => format!("`{variable}` usa su pase {}.", clase(p.tipo)),
                None => format!("`{variable}` usa su pase."),
            },
            Some(Contenido::Rotulo { .. }) => {
                format!("`{variable}` mira su rótulo.")
            }
            Some(Contenido::Nada) | None => format!("Se lee `{variable}`."),
            Some(otro) => format!("Se lee `{variable}`: vale {}.", self.e.escrito(otro)),
        };
        let pieza = self.casilla(&sitio.destino).unwrap_or(sitio.raiz);
        self.cambio(&pieza, frase);
        Ok(())
    }

    /// Lo que hace falta para cambiar una taquilla: que siga ahí, permiso y que nadie la mire.
    /// `None`: ya no está, o no hay permiso y no se cambia.
    fn con_obra(&mut self, sitio: &Sitio) -> Hecho<Option<Id>> {
        self.permiso_de_obra(sitio, "no se puede cambiar");
        self.acceso(sitio, Acceso::Prestar(TipoPase::Obra));
        self.usa(&sitio.raiz);
        match self.e.contenido(&sitio.destino).cloned() {
            Some(Contenido::Llave { taquilla, .. }) => {
                let porque = match sitio.permiso {
                    Permiso::Abierto | Permiso::Obra => return Ok(Some(taquilla)),
                    Permiso::Visita => "se llega con un pase de visita, y con él solo se mira",
                    Permiso::Lacrado => "el casillero de su dueño está lacrado (no es `mut`)",
                };
                // El Escribano ya ha dicho que no: lo de dentro se queda como estaba.
                let numero = self.numero(&taquilla);
                self.cambio(
                    &taquilla,
                    format!("La taquilla {numero:02} no cambia: {porque}."),
                );
                Ok(None)
            }
            Some(Contenido::Nada) => Ok(None),
            // Detrás de un error: era un campo de algo que ya se entregó.
            None if !matches!(
                sitio.destino,
                Destino::Tramo { .. } | Destino::Rotulo { .. }
            ) =>
            {
                Ok(None)
            }
            _ => Err(mal!(
                "`{}` no lleva a ninguna taquilla: aquí hace falta un texto, un estante o un guardarropa",
                sitio.escrito
            )),
        }
    }

    fn modificar(&mut self, variable: &str, nuevo: &Valor, capacidad: Option<usize>) -> Hecho {
        let sitio = self.hasta_el_final(self.sitio(variable)?)?;
        self.con_valor(&sitio);
        let Some(taquilla) = self.con_obra(&sitio)? else {
            return Ok(());
        };
        let forma = suponer(&self.e, nuevo).map_err(|_| {
            mal!("`modificar` necesita un `texto`, una `lista` o un estante de valores sueltos")
        })?;
        let Some(t) = self.e.taquilla_mut(&taquilla) else {
            return Ok(());
        };
        if t.forma.dentro().iter().any(|c| !c.taquillas().is_empty()) {
            return Err(mal!(
                "`{variable}` guarda llaves de otras taquillas: usa `empujar`, `sacar` o `asignar`"
            ));
        }
        t.ocupado = forma.ocupado();
        t.forma = forma;
        self.poner_capacidad(&taquilla, capacidad)?;
        let como = if sitio.pases.is_empty() {
            format!("a través de su dueño, `{variable}`")
        } else {
            format!("a través del pase de obra de `{variable}`")
        };
        let numero = self.numero(&taquilla);
        self.contar_taquilla(&taquilla, &format!("Cambia la taquilla {numero:02} {como}"));
        self.cambio(&sitio.raiz, String::new());
        Ok(())
    }

    /// «{frase}: ahora «oro», 3 de 3 bytes.»
    fn contar_taquilla(&mut self, taquilla: &str, frase: &str) {
        let detalle = self.describir_taquilla(taquilla);
        self.cambio(taquilla, format!("{frase}: ahora {detalle}."));
    }

    // -----------------------------------------------------------------------------------------
    // Colecciones y navajas
    // -----------------------------------------------------------------------------------------

    fn empujar(&mut self, vec: &str, valor: &Valor, capacidad: Option<usize>) -> Hecho {
        let sitio = self.hasta_el_final(self.sitio(vec)?)?;
        self.con_valor(&sitio);
        let hueco = match self.e.contenido(&sitio.destino) {
            Some(Contenido::Llave { taquilla, .. }) => match self.e.taquilla(taquilla) {
                Some(t) if matches!(t.forma, FormaTaquilla::Estante { .. }) => t.ocupado,
                _ => return Err(mal!("`{vec}` no es un estante: `empujar` no vale aquí")),
            },
            _ => 0,
        };
        let pista = tipos::elemento(&sitio.tipo).to_string();
        let hallado = self.evaluar(valor, Some(&pista), &format!("{vec}[{hueco}]"))?;
        self.usa_contenido(&hallado.contenido);
        let Some(taquilla) = self.con_obra(&sitio)? else {
            return Ok(());
        };
        self.guardar_en_coleccion(&sitio, &hallado.contenido, true);
        let escrito = self.e.escrito(&hallado.contenido);
        let Some(t) = self.e.taquilla_mut(&taquilla) else {
            return Ok(());
        };
        if let FormaTaquilla::Estante { elementos } = &mut t.forma {
            elementos.push(hallado.contenido);
        }
        t.ocupado += 1;
        // Mientras quepa, el estante es el mismo. Si no, se muda a uno mayor: cuánto, lo dice la
        // sonda.
        let cabe = t.capacidad.filter(|c| *c >= t.ocupado);
        // Un `Vec::new()` todavía no tiene taquilla de verdad: con el primer elemento la estrena.
        let se_muda = t.capacidad.is_some_and(|c| c > 0) && cabe.is_none();
        self.poner_capacidad(&taquilla, capacidad.or(cabe))?;
        let (taquilla, mudanza) = if se_muda {
            let nueva = self.mudar(&sitio.destino, taquilla);
            let numero = self.numero(&nueva);
            (
                nueva,
                format!(". No cabía, y el estante entero se muda a la {numero:02}"),
            )
        } else {
            (taquilla, String::new())
        };
        let frase = format!("`{vec}` recibe {escrito} en el hueco {hueco}{mudanza}");
        self.contar_taquilla(&taquilla, &frase);
        Ok(())
    }

    /// El estante que se quedó pequeño se muda entero a otra taquilla, y la de antes queda vacía.
    fn mudar(&mut self, dueno: &Destino, vieja: Id) -> Id {
        let nueva = self.e.nuevo_id('t');
        let numero = self.e.siguiente_numero_de_taquilla();
        let linea = self.ctx.linea;
        let Some(t) = self.e.taquilla_mut(&vieja) else {
            return vieja;
        };
        let mudada = Taquilla {
            id: nueva.clone(),
            numero,
            ..t.clone()
        };
        // Donde estaba quedan sus huecos, sin nada: lo que mirase aquí miraría una taquilla vacía.
        let huecos = t.ocupado.saturating_sub(1);
        t.forma = FormaTaquilla::Estante {
            elementos: vec![Contenido::Nada; huecos],
        };
        (t.ocupado, t.capacidad) = (0, Some(huecos));
        t.estado = EstadoTaquilla::Vaciada { linea };
        let numero = t.numero;
        self.e.taquillas.push(mudada);
        self.cambio(&vieja, format!("La taquilla {numero:02} se queda vacía."));
        if let Some(Contenido::Llave { llave, .. }) = self.e.contenido(dueno).cloned() {
            let taquilla = nueva.clone();
            (self.e).poner(dueno, Contenido::Llave { llave, taquilla }, None);
        }
        nueva
    }

    /// Lo que entra en una colección pasa a ser de quien tiene la colección.
    fn guardar_en_coleccion(&mut self, sitio: &Sitio, contenido: &Contenido, empujado: bool) {
        let dueno = self.e.dueno_de(&sitio.destino);
        let (id, linea) = match dueno {
            Some(c) => (Some(c.id.clone()), Some(c.linea_declaracion)),
            None => (None, None),
        };
        self.poner_titular(contenido, id.as_deref());
        if let (true, Contenido::Pase { pase }) = (empujado, contenido)
            && let Some(p) = self.e.pases.iter_mut().find(|p| p.id == *pase)
        {
            p.coleccion = linea;
        }
    }

    fn insertar(&mut self, mapa: &str, clave: &Valor, valor: &Valor) -> Hecho {
        let sitio = self.hasta_el_final(self.sitio(mapa)?)?;
        self.con_valor(&sitio);
        let pistas = tipos::partes(&sitio.tipo);
        let escrita = |texto: &str| format!("{mapa}[{texto}]");
        let clave = self.evaluar(clave, pistas.first().copied(), &escrita("clave"))?;
        let nombre = self.e.escrito(&clave.contenido);
        let valor = self.evaluar(valor, pistas.get(1).copied(), &escrita(&nombre))?;
        self.usa_contenido(&clave.contenido);
        self.usa_contenido(&valor.contenido);
        let Some(taquilla) = self.con_obra(&sitio)? else {
            return Ok(());
        };
        self.guardar_en_coleccion(&sitio, &clave.contenido, false);
        self.guardar_en_coleccion(&sitio, &valor.contenido, false);
        let percha = self.percha(&taquilla, &nombre)?;
        let abrigo = self.e.escrito(&valor.contenido);
        let Some(t) = self.e.taquilla_mut(&taquilla) else {
            return Ok(());
        };
        let FormaTaquilla::Guardarropa { perchas } = &mut t.forma else {
            return Ok(());
        };
        let (frase, sobra) = match percha {
            // Ya había un abrigo con ese resguardo: se cambia por el nuevo y el viejo se va.
            Some(n) => {
                let viejo = std::mem::replace(&mut perchas[n].valor, valor.contenido);
                (
                    format!("`{mapa}` ya tenía {nombre}: cambia lo que guardaba por {abrigo}"),
                    vec![viejo, clave.contenido],
                )
            }
            None => {
                perchas.push(Percha {
                    clave: clave.contenido,
                    valor: valor.contenido,
                });
                (
                    format!("`{mapa}` guarda {abrigo} con el resguardo {nombre}"),
                    vec![],
                )
            }
        };
        t.ocupado = t.forma.ocupado();
        for contenido in sobra {
            self.vaciar(&contenido);
        }
        self.contar_taquilla(&taquilla, &frase);
        Ok(())
    }

    /// La percha con ese resguardo, si la hay.
    fn percha(&self, taquilla: &str, clave: &str) -> Hecho<Option<usize>> {
        match self.e.taquilla(taquilla).map(|t| &t.forma) {
            Some(FormaTaquilla::Guardarropa { perchas }) => Ok(perchas
                .iter()
                .position(|p| self.e.escrito(&p.clave) == clave)),
            _ => Err(mal!("aquí hace falta un guardarropa (`HashMap`)")),
        }
    }

    fn sacar(
        &mut self,
        de: &str,
        elemento: Option<usize>,
        clave: Option<&Valor>,
        a: Option<(&str, bool)>,
        tipo: Option<&str>,
    ) -> Hecho {
        let sitio = self.hasta_el_final(self.sitio(de)?)?;
        self.con_valor(&sitio);
        let clave = match clave {
            Some(clave) => Some(clave_escrita(self, clave)?),
            None => None,
        };
        let Some(taquilla) = self.con_obra(&sitio)? else {
            return Ok(());
        };
        let hueco = match &clave {
            Some(clave) => self.percha(&taquilla, clave)?,
            None => None,
        };
        let Some(t) = self.e.taquilla_mut(&taquilla) else {
            return Ok(());
        };
        let sale = match &mut t.forma {
            FormaTaquilla::Texto { .. } => {
                return Err(mal!("`{de}` es un texto: usa `modificar`"));
            }
            FormaTaquilla::Estante { elementos } => {
                match elemento.or(elementos.len().checked_sub(1)) {
                    Some(n) if n < elementos.len() => Some(elementos.remove(n)),
                    Some(n) => {
                        return Err(mal!(
                            "`{de}` no tiene el hueco {n}. Si ahí el programa entra en pánico, usa `panico`"
                        ));
                    }
                    None => None,
                }
            }
            FormaTaquilla::Guardarropa { perchas } => {
                if clave.is_none() {
                    return Err(mal!(
                        "`{de}` es un guardarropa: `sacar` necesita la `clave`"
                    ));
                }
                hueco.map(|n| perchas.remove(n).valor)
            }
        };
        t.ocupado = t.forma.ocupado();
        let frase = match &sale {
            Some(c) => format!("De `{de}` sale {}", self.e.escrito(c)),
            None => format!("En `{de}` no hay nada que sacar"),
        };
        self.contar_taquilla(&taquilla, &frase);

        let suyo = tipos::elemento(&sitio.tipo).to_string();
        // `pop` y el `remove` de un `HashMap` no saben si había algo: lo dicen con un `Option`.
        let en_option = tipo.is_some_and(|t| t.starts_with("Option<"));
        let (contenido, tipo) = match (sale, en_option) {
            (sale, true) => {
                let id = self.e.nuevo_id('f');
                let tipo_de_fuera = tipo.map_or_else(String::new, String::from);
                (apartado(id, sale, &suyo), tipo_de_fuera)
            }
            (Some(sale), false) => (sale, tipo.map_or(suyo, String::from)),
            (None, false) => {
                return Err(mal!(
                    "de `{de}` no sale nada: pon `tipo = \"Option<...>\"` para guardar el `None`"
                ));
            }
        };
        self.poner_titular(&contenido, None);
        match a {
            None => self.vaciar(&contenido),
            Some((a, mutable)) => {
                let hallado = Hallado {
                    contenido,
                    tipo,
                    contado: false,
                };
                self.estrenar(a, hallado, mutable)?;
            }
        }
        Ok(())
    }

    /// Una vuelta de `for a in de`. El `for` guarda lo que recorre en un casillero escondido, y cada
    /// vuelta es un bloque nuevo.
    fn recorrer(
        &mut self,
        de: &str,
        a: &str,
        tipo: Option<TipoPase>,
        elemento: Option<usize>,
    ) -> Hecho {
        let linea = self.ctx.linea;
        let ultimo_ambito = |mesa: &Self| {
            mesa.e
                .bandejas
                .last()
                .and_then(|b| b.ambitos.last().cloned())
        };
        let del_for = |ambito: Option<&Ambito>| {
            let casillero = ambito.and_then(|a| a.casilleros.last());
            casillero.is_some_and(|c| c.nombre == DEL_FOR && c.linea_declaracion == linea)
        };
        // ¿Sigue abierta la vuelta anterior de este mismo `for`?
        if ultimo_ambito(self).is_some_and(|a| a.vuelta) {
            let fuera = self
                .e
                .bandejas
                .last()
                .and_then(|b| b.ambitos.iter().rev().nth(1));
            if del_for(fuera) {
                self.cerrar_ambito()?;
            }
        }
        if !del_for(ultimo_ambito(self).as_ref()) {
            // El bucle empieza: el `for` pide su pase, o se queda la colección entera.
            let valor = match tipo {
                Some(tipo) => Valor::Pase(Prestamo {
                    de: de.into(),
                    tipo,
                    elemento: None,
                    tramo: None,
                }),
                None => Valor::Mover(de.into()),
            };
            self.recibir(&valor, DEL_FOR, false)?;
        }
        self.usa_del_for();

        let Some(n) = elemento else {
            // Ya no quedan: el bucle termina y suelta lo que guardaba.
            self.soltar(DEL_FOR);
            self.cambio(
                "aviso",
                format!("En `{de}` ya no queda nada: el bucle termina."),
            );
            return Ok(());
        };
        let hueco = format!("{DEL_FOR}[{n}]");
        let hallado = match tipo {
            Some(tipo) => {
                let prestamo = Prestamo {
                    de: DEL_FOR.into(),
                    tipo,
                    elemento: Some(n),
                    tramo: None,
                };
                let antes = self.e.cambios.len();
                let hallado = self.dar_pase(&prestamo, Some(a), None)?;
                self.e.cambios.truncate(antes);
                hallado
            }
            // Cada elemento sale de la colección, que ya es del `for`.
            None => {
                let sitio = self.sitio(&hueco)?;
                let fuera = self.e.poner(&sitio.destino, Contenido::Nada, None);
                Hallado {
                    contenido: fuera.unwrap_or(Contenido::Nada),
                    tipo: sitio.tipo,
                    contado: true,
                }
            }
        };
        self.abrir_ambito(true)?;
        self.nuevo_casillero(a, hallado.tipo, false, Some(hallado.contenido), linea)?;
        let que = match tipo {
            Some(tipo) => format!("un pase {} al hueco {n}", clase(tipo)),
            None => format!("lo que había en el hueco {n}"),
        };
        self.cambio(
            "aviso",
            format!("Vuelta {} del `for`: `{a}` recibe {que}.", n + 1),
        );
        self.e.aviso = Some(Aviso::Vuelta {
            numero: n as u32 + 1,
        });
        Ok(())
    }

    /// Un bucle o una cinta terminan: se va lo que tenían cogido.
    fn soltar(&mut self, nombre: &str) {
        let bandeja = self.e.bandejas.last_mut();
        let Some(ambito) = bandeja.and_then(|b| b.ambitos.last_mut()) else {
            return;
        };
        if let Some(sitio) = ambito.casilleros.iter().rposition(|c| c.nombre == nombre) {
            let c = ambito.casilleros.remove(sitio);
            self.vaciar(&c.contenido);
            self.retirar(&[c]);
        }
    }

    /// Pedir la siguiente vuelta usa el pase que guarda el `for`.
    fn usa_del_for(&mut self) {
        if let Some(id) = self.e.buscar(DEL_FOR).map(|c| c.id.clone()) {
            self.usa(&id);
        }
    }

    fn llamar(&mut self, variable: &str, una_vez: bool) -> Hecho {
        let sitio = self.sitio(variable)?;
        self.con_valor(&sitio);
        let contenido = self.e.contenido(&sitio.destino).cloned();
        let lleva_obra = match &contenido {
            Some(Contenido::Nada) => false,
            Some(Contenido::Compuesto {
                clase: ClaseCompuesto::Navaja,
                ..
            }) => contenido
                .iter()
                .flat_map(Contenido::pases)
                .any(|id| self.e.pase(id).is_some_and(|p| p.tipo == TipoPase::Obra)),
            _ => return Err(mal!("`{variable}` no es una navaja (*closure*)")),
        };
        let tipo = if lleva_obra {
            TipoPase::Obra
        } else {
            TipoPase::Visita
        };
        // Una navaja que cambia algo se cambia a sí misma al usarse: tiene que ser `mut`.
        if lleva_obra && !una_vez && sitio.permiso == Permiso::Lacrado {
            let declarada = self.e.casillero(&sitio.raiz).map(|c| c.linea_declaracion);
            self.obra_sin_mut(
                &sitio.raiz,
                declarada,
                format!("`{variable}` cambia algo cada vez que se usa, pero su casillero está lacrado (no es `mut`)."),
            );
        }
        self.acceso(&sitio, Acceso::Prestar(tipo));
        self.usa(&sitio.raiz);
        self.cambio(
            &sitio.raiz,
            format!("Se abre la navaja `{variable}`, con lo que lleva en el bolsillo."),
        );
        if una_vez {
            // Entrega lo que llevaba: dura lo que dura la llamada.
            let linea = self.ctx.linea;
            if let Some(c) = self.e.casillero_mut(&sitio.raiz)
                && c.estado == EstadoCasillero::Vivo
            {
                c.estado = EstadoCasillero::Movido { linea };
                c.gastado = true;
                c.contenido = Contenido::Nada;
            }
            if let Some(contenido) = &contenido {
                self.vaciar(contenido);
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // El pánico
    // -----------------------------------------------------------------------------------------

    fn panico(
        &mut self,
        mensaje: &str,
        variable: Option<&str>,
        elemento: Option<usize>,
        tramo: Option<(usize, usize)>,
    ) -> Hecho {
        self.solo_si_compila("panico")?;
        // Un `unwrap` sobre un `Err`: el telegrama que había en la mesa queda abierto a lo bruto.
        if mensaje.donde("`Err` value").is_some() {
            self.e.definiciones.aguja = Some(Aguja {
                selector: "Result".into(),
                variante: "Err".into(),
                valor: "Err".into(),
            });
        }
        let mut sobre = None;
        if let Some(variable) = variable {
            let sitio = self.hasta_el_final(self.sitio(variable)?)?;
            if let Some(indice) = elemento
                && self.piezas_a_la_vista(&sitio).is_some()
            {
                self.abrir_hueco(&sitio, indice)?;
            }
            let taquilla = match self.e.contenido(&sitio.destino) {
                Some(Contenido::Llave { taquilla, .. }) => Some(taquilla.clone()),
                _ => None,
            };
            // Lo normal es que el hueco no exista: por eso hay pánico.
            sobre = Some(match (taquilla, elemento, tramo) {
                (Some(taquilla), Some(indice), _) => Destino::Elemento {
                    taquilla,
                    indice,
                    campo: None,
                },
                (Some(taquilla), None, Some((desde, hasta))) => Destino::Tramo {
                    taquilla,
                    desde,
                    hasta,
                },
                _ => sitio.destino,
            });
        } else if elemento.is_some() || tramo.is_some() {
            return Err(mal!(
                "`panico`: `elemento` y `tramo` necesitan la `variable`"
            ));
        }
        let linea = self.ctx.linea;
        self.cambio(
            "linterna",
            format!("El programa entra en pánico en la línea {linea}: «{mensaje}». Aquí se para."),
        );
        self.e.linterna = Some(Linterna {
            linea,
            mensaje: mensaje.into(),
            sobre,
        });
        Ok(())
    }

    /// En la escena `molde`, cuántas piezas tiene el *array* o la tupla de ese casillero, si se ven
    /// una a una.
    fn piezas_a_la_vista(&self, sitio: &Sitio) -> Option<usize> {
        match (self.e.contenido(&sitio.destino), &sitio.destino) {
            (Some(Contenido::Compuesto { clase, campos, .. }), Destino::Casillero { .. })
                if self.e.molde
                    && matches!(clase, ClaseCompuesto::Fila | ClaseCompuesto::Tupla) =>
            {
                Some(campos.len())
            }
            _ => None,
        }
    }

    /// La casilla en la que está `codigo[0]` o `placa.0`, si en la escena se dibuja aparte.
    fn casilla(&self, sitio: &Destino) -> Option<Id> {
        let Destino::Campo { casillero, campo } = sitio else {
            return None;
        };
        let Contenido::Compuesto { clase, campos, .. } = &self.e.casillero(casillero)?.contenido
        else {
            return None;
        };
        let en_fila = matches!(clase, ClaseCompuesto::Fila | ClaseCompuesto::Tupla);
        let pieza = campos.iter().find(|c| c.nombre == *campo);
        pieza
            .filter(|_| self.e.molde && en_fila)
            .map(|c| c.id.clone())
    }

    /// Se ha pedido una posición que no existe: la escena dibuja el hueco. Devuelve la pieza que lo
    /// señala.
    fn abrir_hueco(&mut self, sitio: &Sitio, indice: usize) -> Hecho<Id> {
        let variable = &sitio.escrito;
        let Some(piezas) = self.piezas_a_la_vista(sitio) else {
            return Err(mal!(
                "`{variable}`: `elemento` es para un *array* o una tupla en la escena `molde`"
            ));
        };
        if indice < piezas {
            return Err(mal!("`{variable}` sí tiene la posición {indice}"));
        }
        let ultima = piezas.saturating_sub(1);
        self.cambio(
            "hueco",
            format!(
                "Se pide la posición {indice} de `{variable}`, que no existe: tiene {piezas}, de la 0 a la {ultima}."
            ),
        );
        self.e.hueco = Some(Hueco {
            casillero: sitio.raiz.clone(),
            indice,
        });
        Ok("hueco".into())
    }
}

/// `Some(sale)` o `None`.
fn apartado(id: Id, sale: Option<Contenido>, tipo: &str) -> Contenido {
    let titulo = if sale.is_some() { "Some" } else { "None" };
    Contenido::Compuesto {
        clase: ClaseCompuesto::Apartado,
        titulo: titulo.into(),
        campos: sale
            .into_iter()
            .map(|contenido| CampoCompuesto {
                id: id.clone(),
                nombre: "0".into(),
                tipo: tipo.into(),
                contenido,
                movido: None,
            })
            .collect(),
    }
}

/// Una clave para buscar: se calcula en una copia, porque no se queda en ningún sitio.
fn clave_escrita(mesa: &Mesa, valor: &Valor) -> Hecho<String> {
    let mut copia = Mesa {
        e: mesa.e.clone(),
        ctx: mesa.ctx,
        fallo: None,
    };
    let hallado = copia.evaluar(valor, None, "clave")?;
    Ok(copia.e.escrito(&hallado.contenido))
}
