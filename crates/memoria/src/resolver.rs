//! Resolver un guion entero: la escena de cada paso, con el comprobador de juguete (plan 6.9.4).
//!
//! Dos pasadas: primero los tiempos de vida de los pases ([`crate::vidas`]) y después, paso a paso,
//! [`aplicar`] cada operación. El primer error del Escribano se guarda; los pasos siguientes se
//! siguen calculando, sin comprobar nada, para dibujar «Lo que vendría después» (6.9.7).

use serde::{Deserialize, Serialize};

use crate::aplicar::{Contexto, Fallo, aplicar};
use crate::escena::{ErrorPrestamo, Escena, Id, Modo};
use crate::guion::{Guion, ResultadoDeclarado, TipoPase};
use crate::vidas;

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
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PasoResuelto {
    /// Desde 1, como lo cuenta la manivela: «Paso 2 de 5».
    pub numero: usize,
    pub linea: u16,
    pub narracion: String,
    pub hipotesis: Option<String>,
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
    pub tipo: TipoPase,
    pub desde: u16,
    pub hasta: u16,
}

/// Un guion que el motor no puede resolver: está mal escrito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorGuion {
    /// Paso (desde 1) donde está el problema, si es de un paso.
    pub paso: Option<usize>,
    pub mensaje: String,
}

impl std::fmt::Display for ErrorGuion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.paso {
            Some(paso) => write!(f, "paso {paso}: {}", self.mensaje),
            None => write!(f, "{}", self.mensaje),
        }
    }
}

impl std::error::Error for ErrorGuion {}

/// Resuelve el guion: aplica todos sus pasos y devuelve la escena de cada uno.
pub fn resolver(guion: &Guion) -> Result<Resuelto, ErrorGuion> {
    let modo = match guion.resultado {
        ResultadoDeclarado::Compila { .. } => Modo::Ejecucion,
        ResultadoDeclarado::NoCompila { .. } => Modo::Revision,
    };
    let vidas = vidas::calcular(&guion.pasos);
    let mut escena = Escena::nueva(modo);
    let mut primer_error: Option<ErrorPrestamo> = None;
    let mut pasos = Vec::with_capacity(guion.pasos.len());
    let mut cintas = Vec::new();

    for (k, paso) in guion.pasos.iter().enumerate() {
        escena.cambios.clear();
        escena.conflicto = None;
        caducar_pases(&mut escena, k);
        let despues_del_error = primer_error.is_some();
        let mut error_del_paso = None;

        for (j, op) in paso.ops.iter().enumerate() {
            let ctx = Contexto {
                paso: k,
                linea: paso.linea,
                fin_del_pase: vidas[k][j],
                sin_comprobar: primer_error.is_some(),
            };
            let antes = escena.pases.len();
            escena = match aplicar(&escena, op, &ctx) {
                Ok(nueva) => nueva,
                Err(fallo) => match *fallo {
                    Fallo::Prestamo { error, escena } => {
                        primer_error = Some(error.clone());
                        error_del_paso = Some(error);
                        *escena
                    }
                    Fallo::Guion(mensaje) => {
                        return Err(ErrorGuion {
                            paso: Some(k + 1),
                            mensaje: format!("línea {}: {mensaje}", paso.linea),
                        });
                    }
                },
            };
            // Las cintas de los pases que acaba de crear esta operación.
            for p in &escena.pases[antes.min(escena.pases.len())..] {
                cintas.push(Cinta {
                    pase: p.id.clone(),
                    variable: p
                        .titular
                        .as_deref()
                        .and_then(|t| escena.casillero(t))
                        .map(|c| c.nombre.clone()),
                    tipo: p.tipo,
                    desde: p.desde,
                    hasta: p.ultimo_uso,
                });
            }
        }
        escena.conflicto = error_del_paso.clone();
        pasos.push(PasoResuelto {
            numero: k + 1,
            linea: paso.linea,
            narracion: paso.narracion.clone(),
            hipotesis: paso.hipotesis.clone(),
            texto_equivalente: texto_equivalente(&escena, paso.linea, despues_del_error),
            escena: escena.clone(),
            error: error_del_paso,
            despues_del_error,
        });
    }
    Ok(Resuelto {
        pasos,
        error: primer_error,
        cintas,
    })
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
