//! Resolver un guion entero: la escena de cada paso, con el comprobador de juguete (plan 6.9.4).
//!
//! Dos pasadas: la primera averigua hasta dónde vive cada pase ([`crate::vidas`]) y la segunda aplica
//! cada operación comprobándolo todo ([`aplicar()`]). El primer error del Escribano se guarda; los
//! pasos siguientes se siguen calculando, sin comprobar nada, para dibujar «Lo que vendría después»
//! (6.9.7).
//!
//! **Rust que se ve aquí:** las dos pasadas son el mismo código. Lo que cambia es un campo,
//! `vidas`: un `Option<&'a Vidas>` que en la primera es `None` (paradas 8 y 13).

use serde::{Deserialize, Serialize};

use crate::aplicar::{Contexto, Fallo, aplicar, suponer};
use crate::escena::{Clase, ErrorPrestamo, Escena, Id, Modo, Pase, Tablero};
use crate::guion::{Guion, Op, Paso, ResultadoDeclarado, TipoPase};
use crate::mal::{Mal, mal};
use crate::vidas::{self, Vidas};

/// Un guion ya resuelto: cada paso con su escena.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resuelto {
    pub pasos: Vec<PasoResuelto>,
    /// El primer error del comprobador de juguete, o `None` si para él el programa compila.
    pub error: Option<ErrorPrestamo>,
    /// Las cintas de tiempo de todos los pases (van en el margen del código, 6.9.6).
    pub cintas: Vec<Cinta>,
}

/// Un paso con la memoria tal como queda **después** de su línea.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PasoResuelto {
    /// Desde 1, como lo cuenta la manivela: «Paso 2 de 5».
    pub numero: usize,
    pub linea: u16,
    pub narracion: String,
    pub hipotesis: Option<String>,
    /// Lo de `hipotesis` sí pasa, pero en otra ejecución del mismo programa.
    pub otra_vez: bool,
    /// La descripción completa y exacta del paso, generada a partir de los cambios. Va en la
    /// descripción accesible del dibujo, aunque la narración del autor tenga humor (6.9.7).
    pub texto_equivalente: String,
    pub escena: Escena,
    /// El error del Escribano, solo en el paso donde para.
    pub error: Option<ErrorPrestamo>,
    /// Paso posterior al error: se dibuja en gris con el rótulo «Lo que vendría después».
    pub despues_del_error: bool,
}

/// La cinta de tiempo de un pase: de la línea en que nace a la de su último uso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Cinta {
    pub pase: Id,
    /// La variable que lo guarda, o `None` si es un pase temporal.
    pub variable: Option<String>,
    /// El casillero de esa variable: puede haber dos con el mismo nombre, como un parámetro y la variable que se le presta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub titular: Option<Id>,
    pub tipo: TipoPase,
    pub desde: u16,
    pub hasta: u16,
    /// E0597: la línea en la que desaparece lo que mira. Desde ahí, la cinta va en rojo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sobresale: Option<u16>,
    /// El hilo de latón, si una firma lo ata a otros: `'a`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hilo: Option<String>,
    /// Los casilleros de los dueños a los que lo ata: tiene que caber en la cinta de todos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub atado: Vec<Id>,
}

/// Un guion que el motor no puede resolver: está mal escrito.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(not(target_arch = "wasm32"))]
pub struct ErrorGuion {
    /// Paso (desde 1) donde está el problema, si es de un paso.
    pub paso: Option<usize>,
    pub mensaje: String,
}

/// En la web no puede haber ninguno: ver [`crate::mal`].
#[cfg(target_arch = "wasm32")]
pub type ErrorGuion = Mal;

/// En qué paso está y qué le pasa.
fn error_de_guion(paso: Option<usize>, mensaje: Mal) -> ErrorGuion {
    #[cfg(not(target_arch = "wasm32"))]
    {
        ErrorGuion { paso, mensaje }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = paso;
        mensaje
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl std::fmt::Display for ErrorGuion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.paso {
            Some(paso) => write!(f, "paso {paso}: {}", self.mensaje),
            None => write!(f, "{}", self.mensaje),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl std::error::Error for ErrorGuion {}

/// Resuelve el guion: aplica todos sus pasos y devuelve la escena de cada uno.
pub fn resolver(guion: &Guion) -> Result<Resuelto, ErrorGuion> {
    let modo = match guion.resultado {
        ResultadoDeclarado::Compila { .. } => Modo::Ejecucion,
        ResultadoDeclarado::NoCompila { .. } => Modo::Revision,
    };
    let mut escena = Escena::nueva(modo);
    escena.optimizado = guion.optimizado;
    match Clase::de(&guion.escena) {
        Some(Clase::Tablero(clase)) => {
            escena.tablero = Some(Tablero {
                clase,
                tarjetas: Vec::new(),
            });
        }
        Some(clase) => {
            escena.molde = clase == Clase::Molde;
            escena.con_talleres = clase == Clase::Taller;
        }
        None => {
            return Err(error_de_guion(
                None,
                mal!("no existe la escena «{}»", guion.escena),
            ));
        }
    }
    let mut primera = Pasada::nueva(escena.clone(), None);
    for (k, paso) in guion.pasos.iter().enumerate() {
        primera.dar(k, paso)?;
    }
    let vidas = vidas::calcular(primera.escena.apuntes);

    let mut segunda = Pasada::nueva(escena, Some(&vidas));
    segunda.pesada = guion.pasos.iter().flat_map(|p| &p.ops).find_map(|op| {
        let Op::Calcular { variable, .. } = op else {
            return None;
        };
        Some(variable.as_str())
    });
    let mut pasos = Vec::with_capacity(guion.pasos.len());
    for (k, paso) in guion.pasos.iter().enumerate() {
        pasos.push(segunda.dar(k, paso)?);
    }
    Ok(Resuelto {
        pasos,
        error: segunda.error,
        cintas: segunda.cintas,
    })
}

/// Una de las dos vueltas al guion.
struct Pasada<'a> {
    escena: Escena,
    /// `None` en la primera, que no comprueba nada.
    vidas: Option<&'a Vidas>,
    error: Option<ErrorPrestamo>,
    cintas: Vec<Cinta>,
    /// La variable de las cuentas: está en la báscula desde que se declara.
    pesada: Option<&'a str>,
}

impl<'a> Pasada<'a> {
    fn nueva(escena: Escena, vidas: Option<&'a Vidas>) -> Pasada<'a> {
        Pasada {
            escena,
            vidas,
            error: None,
            cintas: Vec::new(),
            pesada: None,
        }
    }

    /// Da el paso `k` (desde 0).
    fn dar(&mut self, k: usize, paso: &Paso) -> Result<PasoResuelto, ErrorGuion> {
        let mal_escrito =
            |mensaje: Mal| error_de_guion(Some(k + 1), mal!("línea {}: {mensaje}", paso.linea));
        self.escena.cambios.clear();
        self.escena.conflicto = None;
        self.escena.aviso = None;
        self.escena.supuesta = None;
        self.escena.hueco = None;
        self.escena.bascula = None;
        self.escena.viajes.clear();
        self.escena.definiciones.camino.clear();
        let gremio = self.escena.definiciones.gremio.iter_mut();
        gremio.for_each(|g| g.lista.iter_mut().for_each(|h| h.activa = false));
        for t in &mut self.escena.talleres {
            t.entra.clear();
            // Lo que entregó sigue en el mostrador hasta que termina.
            if self.escena.bandejas.iter().all(|b| b.funcion != t.nombre) {
                t.sale = None;
            }
        }
        caducar_pases(&mut self.escena, k);
        let despues_del_error = self.error.is_some();
        let mut error_del_paso = None;

        for op in &paso.ops {
            let ctx = Contexto {
                paso: k,
                linea: paso.linea,
                vidas: self.vidas.map(Vec::as_slice),
                sin_comprobar: self.error.is_some() || self.vidas.is_none(),
            };
            self.escena = match aplicar(&self.escena, op, &ctx) {
                Ok(nueva) => nueva,
                Err(fallo) => match *fallo {
                    Fallo::Prestamo { error, escena } => {
                        self.error = Some(error.clone());
                        error_del_paso = Some(error);
                        *escena
                    }
                    Fallo::Guion(mensaje) => return Err(mal_escrito(mensaje)),
                },
            };
            self.apuntar_cintas();
        }
        self.escena.conflicto.clone_from(&error_del_paso);
        if let Some(error) = error_del_paso.iter().find(|e| e.codigo == "E0597") {
            for c in &mut self.cintas {
                if error.piezas_relacionadas.contains(&c.pase) {
                    c.sobresale = Some(paso.linea);
                }
            }
        }
        if let (None, Some(variable)) = (&self.escena.bascula, self.pesada) {
            self.escena.bascula = self.escena.en_la_bascula(variable, None);
        }
        if let Some(valor) = &paso.supuesta {
            self.escena.supuesta = Some(suponer(&self.escena, valor).map_err(mal_escrito)?);
        }
        Ok(PasoResuelto {
            numero: k + 1,
            linea: paso.linea,
            narracion: paso.narracion.clone(),
            hipotesis: paso.hipotesis.clone(),
            otra_vez: paso.otra_vez,
            texto_equivalente: texto_equivalente(&self.escena, paso.linea, despues_del_error),
            escena: self.escena.clone(),
            error: error_del_paso,
            despues_del_error,
        })
    }

    /// Las cintas de los pases que acaban de nacer. El que devuelve una función empieza otra: para
    /// quien la llamó, nace en la línea de la llamada.
    fn apuntar_cintas(&mut self) {
        for p in &self.escena.pases {
            let ultima = self.cintas.iter().rev().find(|c| c.pase == p.id);
            if ultima.is_some_and(|c| c.desde == p.desde) {
                continue;
            }
            self.cintas.push(Cinta {
                pase: p.id.clone(),
                variable: p
                    .titular
                    .as_deref()
                    .and_then(|t| self.escena.casillero(t))
                    .map(|c| c.nombre.clone()),
                titular: p.titular.clone(),
                tipo: p.tipo,
                desde: p.desde,
                hasta: p.ultimo_uso,
                sobresale: None,
                hilo: p.hilo.clone(),
                atado: match p.hilo {
                    Some(_) => duenos(p),
                    None => Vec::new(),
                },
            });
        }
    }
}

/// De quién es lo que un pase mantiene prestado, sin repetir.
fn duenos(p: &Pase) -> Vec<Id> {
    let mut duenos: Vec<Id> = Vec::new();
    for deuda in p.deudas.iter().filter(|d| !d.lugar.ajeno()) {
        if !duenos.contains(&deuda.lugar.casillero) {
            duenos.push(deuda.lugar.casillero.clone());
        }
    }
    duenos
}

/// Al empezar el paso `k`, los pases cuyo último uso ya pasó caducan: dejan de bloquear. Los
/// temporales desaparecen; los guardados en una variable se quedan dibujados como caducados.
fn caducar_pases(escena: &mut Escena, k: usize) {
    escena
        .pases
        .retain(|p| p.titular.is_some() || p.paso_final >= k);
    for p in &mut escena.pases {
        if p.paso_final < k {
            p.vivo = false;
        }
    }
}

/// «Línea 3: La llave de la taquilla 08 pasa de `botin` a `maleta`. ...».
fn texto_equivalente(escena: &Escena, linea: u16, despues_del_error: bool) -> String {
    let mut frases: Vec<&str> = escena
        .cambios
        .iter()
        .map(|c| c.texto.as_str())
        .filter(|t| !t.is_empty())
        .collect();
    if let Some(error) = &escena.conflicto {
        frases.push(&error.mensaje);
    }
    if frases.is_empty() {
        frases.push("No cambia nada en la memoria.");
    }
    let cabeza = if despues_del_error {
        format!("Línea {linea}, lo que vendría después (el programa no llega a existir)")
    } else {
        format!("Línea {linea}")
    };
    format!("{cabeza}: {}", frases.join(" "))
}
