//! Compilar un programa y ejecutarlo tal cual: el taller libre, las etapas de `examples/` y las
//! respuestas que el juego no conocía.

use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use wasmtime::Module;

use crate::compilar::{Archivo, Fallo, Opciones, compilar_archivos};
use crate::ejecutar::{Ejecucion, Ejecutor, FinPrograma};
use crate::informe::Diagnostico;
use crate::prefiltro;
use crate::propias;
use crate::retos::{Mesa, PropiaHecha, contar_propias};

/// Lo que se cuenta al ejecutar un programa.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformeEjecucion {
    pub parado: bool,
    pub error: Option<String>,
    pub rechazo: Option<String>,
    pub compila: bool,
    pub diagnosticos: Vec<Diagnostico>,
    /// Lo que hizo, si compila. Con `EsperaEntrada`, falta que alguien escriba la línea siguiente.
    pub ejecucion: Option<Ejecucion>,
    pub ms_compilacion: u64,
}

impl InformeEjecucion {
    fn de_un_fallo(fallo: Fallo) -> InformeEjecucion {
        InformeEjecucion {
            parado: fallo == Fallo::Parado,
            error: (fallo != Fallo::Parado).then(|| fallo.to_string()),
            ..InformeEjecucion::default()
        }
    }
}

/// Las pruebas `#[test]` de un programa, sin ningún reto detrás.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformePruebas {
    pub informe: InformeEjecucion,
    pub propias: Vec<PropiaHecha>,
}

/// Un programa ya compilado.
#[derive(Clone)]
pub(crate) struct Listo {
    archivos: Vec<Archivo>,
    pub ejecutor: Ejecutor,
    pub modulo: Module,
    diagnosticos: Vec<Diagnostico>,
}

/// El último programa compilado. Al jugar línea a línea se ejecuta muchas veces el mismo: con esto solo
/// se compila la primera.
#[derive(Default)]
pub struct UltimoPrograma(Mutex<Option<Listo>>);

/// Un programa compilado, o lo que hay que contar si no se puede.
pub(crate) enum Preparado {
    Listo(Box<Listo>, u64),
    No(InformeEjecucion),
}

/// Compila `archivos`, que ya han pasado su prefiltro, o reutiliza lo último si es lo mismo.
pub(crate) fn preparar(
    mesa: &Mesa,
    archivos: &[Archivo],
    opciones: &Opciones,
    ultimo: &UltimoPrograma,
) -> Preparado {
    let mut guardado = ultimo.0.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(listo) = guardado.as_ref().filter(|l| l.archivos == archivos) {
        return Preparado::Listo(Box::new(listo.clone()), 0);
    }
    let opciones = Opciones {
        testigo: mesa.testigo.clone(),
        ..opciones.clone()
    };
    let compilado = match compilar_archivos(mesa.rustc, archivos, &opciones) {
        Ok(compilado) => compilado,
        Err(fallo) => return Preparado::No(InformeEjecucion::de_un_fallo(fallo)),
    };
    if !compilado.compila {
        return Preparado::No(InformeEjecucion {
            diagnosticos: compilado.diagnosticos,
            ms_compilacion: compilado.ms,
            ..InformeEjecucion::default()
        });
    }
    let cargado = Ejecutor::nuevo().and_then(|e| e.cargar(&compilado.wasm).map(|m| (e, m)));
    match cargado {
        Ok((ejecutor, modulo)) => {
            let listo = Listo {
                archivos: archivos.to_vec(),
                ejecutor,
                modulo,
                diagnosticos: compilado.diagnosticos,
            };
            *guardado = Some(listo.clone());
            Preparado::Listo(Box::new(listo), compilado.ms)
        }
        Err(error) => Preparado::No(InformeEjecucion::de_un_fallo(Fallo::Otro(error))),
    }
}

/// Compila y ejecuta un programa que se juega línea a línea: `escrito` es lo tecleado hasta ahora
/// ([`crate::entrada`]).
pub fn ejecutar(
    mesa: &Mesa,
    archivos: &[Archivo],
    escrito: &str,
    ultimo: &UltimoPrograma,
) -> InformeEjecucion {
    if let Err(rechazo) = prefiltro::revisar_archivos(archivos) {
        return InformeEjecucion {
            rechazo: Some(rechazo),
            ..InformeEjecucion::default()
        };
    }
    correr(mesa, archivos, escrito, ultimo)
}

/// Como [`ejecutar`], con el prefiltro ya pasado.
pub(crate) fn correr(
    mesa: &Mesa,
    archivos: &[Archivo],
    escrito: &str,
    ultimo: &UltimoPrograma,
) -> InformeEjecucion {
    let (listo, ms_compilacion) = match preparar(mesa, archivos, &Opciones::default(), ultimo) {
        Preparado::Listo(listo, ms) => (listo, ms),
        Preparado::No(informe) => return informe,
    };
    let ejecutor = listo.ejecutor.con_testigo(mesa.testigo.clone());
    let ejecucion = ejecutor.ejecutar_conversando(&listo.modulo, escrito, &[]);
    if mesa.testigo.parado() {
        return InformeEjecucion::de_un_fallo(Fallo::Parado);
    }
    InformeEjecucion {
        compila: true,
        diagnosticos: listo.diagnosticos,
        ejecucion: Some(ejecucion),
        ms_compilacion,
        ..InformeEjecucion::default()
    }
}

/// Pasa las pruebas `#[test]` de un programa: el taller libre.
pub fn probar_pruebas(mesa: &Mesa, archivos: &[Archivo]) -> InformePruebas {
    match prefiltro::revisar_archivos(archivos) {
        Ok(()) => pasar_pruebas(mesa, archivos),
        Err(rechazo) => InformePruebas {
            informe: InformeEjecucion {
                rechazo: Some(rechazo),
                ..InformeEjecucion::default()
            },
            propias: Vec::new(),
        },
    }
}

/// Como [`probar_pruebas`], con el prefiltro ya pasado.
pub(crate) fn pasar_pruebas(mesa: &Mesa, archivos: &[Archivo]) -> InformePruebas {
    let opciones = Opciones {
        testigo: mesa.testigo.clone(),
        ..Opciones::default()
    };
    let hechas = propias::pasar(mesa.rustc, archivos, &opciones);
    InformePruebas {
        propias: contar_propias(&hechas),
        informe: InformeEjecucion {
            parado: hechas.parado,
            error: hechas.error.filter(|_| !hechas.parado),
            rechazo: None,
            compila: hechas.compila,
            diagnosticos: hechas.diagnosticos,
            ejecucion: None,
            ms_compilacion: hechas.ms_compilacion,
        },
    }
}

/// El programa de un reto con una respuesta que no estaba en ninguna lista (plan 2.4.5). Lo monta el
/// núcleo (`nucleo::ParaElTaller`) y llega tal cual desde la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct RespuestaPorProbar {
    pub reto: String,
    pub archivos: Vec<ArchivoPorProbar>,
    pub salida: SalidaEsperada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ArchivoPorProbar {
    pub ruta: String,
    pub codigo: String,
    /// Solo en `src/lib.rs`: el nombre con el que se usa.
    #[serde(default)]
    pub biblioteca: Option<String>,
}

/// Lo que tiene que verse al ejecutarlo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct SalidaEsperada {
    pub texto: String,
    /// Después, entra en pánico.
    #[serde(default)]
    pub panico: bool,
}

/// Lo que dice el compilador de una respuesta desconocida.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformeRespuesta {
    /// Funciona: compila y hace lo que pedía el reto. `None` si no se ha podido saber.
    pub vale: Option<bool>,
    /// En Markdown en línea.
    pub nota: String,
    pub informe: InformeEjecucion,
}

/// Prueba el programa de un reto con una respuesta desconocida puesta.
pub fn probar_respuesta(mesa: &Mesa, respuesta: &RespuestaPorProbar) -> InformeRespuesta {
    let con = |vale: Option<bool>, nota: &str, informe: InformeEjecucion| InformeRespuesta {
        vale,
        nota: nota.into(),
        informe,
    };
    let archivos: Vec<Archivo> = respuesta
        .archivos
        .iter()
        .map(|a| Archivo::new(a.ruta.as_str(), a.codigo.as_str()))
        .collect();
    if let Err(rechazo) = prefiltro::revisar_archivos(&archivos) {
        let informe = InformeEjecucion {
            rechazo: Some(rechazo),
            ..InformeEjecucion::default()
        };
        return con(
            None,
            "**El taller no puede probar esta respuesta.**",
            informe,
        );
    }
    let opciones = Opciones {
        biblioteca: respuesta.archivos.iter().find_map(|a| a.biblioteca.clone()),
        ..Opciones::default()
    };
    let nada = UltimoPrograma::default();
    let (listo, ms_compilacion) = match preparar(mesa, &archivos, &opciones, &nada) {
        Preparado::Listo(listo, ms) => (listo, ms),
        Preparado::No(informe) if !informe.diagnosticos.is_empty() => {
            let nota = "**Con tu respuesta, el programa no compila.**";
            return con(Some(false), nota, informe);
        }
        Preparado::No(informe) => return con(None, "**No se ha podido probar.**", informe),
    };
    let ejecutor = listo.ejecutor.con_testigo(mesa.testigo.clone());
    let ejecucion = ejecutor.ejecutar_programa(&listo.modulo, "", &[]);
    if mesa.testigo.parado() {
        return con(None, "", InformeEjecucion::de_un_fallo(Fallo::Parado));
    }
    let esperada = &respuesta.salida;
    let acaba = match esperada.panico {
        true => matches!(ejecucion.fin, FinPrograma::Panico { .. }),
        false => ejecucion.fin == FinPrograma::Termina,
    };
    let misma = nucleo::evaluar::misma_salida(&esperada.texto, &ejecucion.salida);
    let nota = match (acaba, misma) {
        (true, true) => "**Tu respuesta no estaba en mis planos y funciona:** la apunto.",
        (true, false) => "**Compila, pero no escribe lo que pide el reto.**",
        (false, _) if esperada.panico => "**Compila, pero tenía que entrar en pánico.**",
        (false, _) => "**Compila, pero el programa no llega al final.**",
    };
    let informe = InformeEjecucion {
        compila: true,
        diagnosticos: listo.diagnosticos,
        ejecucion: Some(ejecucion),
        ms_compilacion,
        ..InformeEjecucion::default()
    };
    con(Some(acaba && misma), nota, informe)
}
