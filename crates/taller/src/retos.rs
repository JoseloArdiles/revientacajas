//! Los retos que se juzgan compilando (T13, las cajas del distrito y las fases del Banco Central).
//!
//! [`RetoTaller`] es lo que el taller sabe de un reto y la interfaz no: las pruebas ocultas, la
//! solución del Jefe y las chapuzas. Lo escribe `cargo xtask contenido` y viaja **dentro** del
//! programa de escritorio; a la web solo van el enunciado, las firmas y las pruebas visibles.
//!
//! Hay cuatro formas ([`Forma`]) y todas siguen el mismo camino: prefiltro, compilar, juzgar.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::arnes;
use crate::cerradura::{self, Atraco};
use crate::compilar::{Archivo, Compilado, Fallo, Opciones, compilar_archivos};
use crate::ejecutar::{Capacidades, Ejecucion, Ejecutor, FinPrograma};
use crate::estado::Rustc;
use crate::firmas::{self, FirmaDistinta};
use crate::informe::{Diagnostico, Prueba, ResultadoPrueba};
use crate::mezcla;
use crate::prefiltro;
use crate::propias::{self, InformePropias, PruebaPropia, ResultadoPropia};
use crate::turnos::Testigo;

/// Qué se escribe y, por tanto, cómo se juzga.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Forma {
    /// Funciones sueltas: el taller pone detrás un arnés con las pruebas.
    Funciones,
    /// Un programa con su `main`: se juzga por su salida, sus errores y su código de salida.
    Programa,
    /// Solo las pruebas. El código ya está bien y hay que descubrir las chapuzas (`J15`).
    Pruebas,
    /// Tu cerradura: el juego le habla por tuberías (`PF6`).
    Cerradura,
}

/// Un archivo del reto: con qué se empieza y cómo lo hizo el Jefe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ArchivoDeReto {
    pub ruta: String,
    pub plantilla: String,
    pub solucion: String,
}

/// Una prueba del reto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruebaReto {
    pub nombre: String,
    pub visible: bool,
    pub que: QuePrueba,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuePrueba {
    /// Código que llama a las funciones y usa `comparar(obtenido, esperado)`.
    Codigo(String),
    /// Ejecutar el programa y mirar lo que hace.
    Programa(PruebaPrograma),
}

/// Con qué se ejecuta un programa y qué tiene que hacer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruebaPrograma {
    #[serde(default)]
    pub entrada: String,
    #[serde(default)]
    pub argumentos: Vec<String>,
    /// Los archivos y las variables de entorno que ve (plan 6.10.8).
    #[serde(default)]
    pub capacidades: Capacidades,
    /// Lo que tiene que escribir. `None`: da igual.
    #[serde(default)]
    pub salida: Option<String>,
    /// Trozos que tienen que salir por la salida de error.
    #[serde(default)]
    pub errores_contienen: Vec<String>,
    #[serde(default)]
    pub codigo_de_salida: i32,
}

/// Una versión con un fallo sutil: la escribió el Palanca.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapuza {
    pub nombre: String,
    /// Solo lo que cambia: `fn repartir(...) { ... }`.
    pub codigo: String,
}

/// Todo lo que hace falta para juzgar un reto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetoTaller {
    pub id: String,
    pub forma: Forma,
    #[serde(default)]
    pub firmas: Vec<String>,
    /// El primero es `src/main.rs`.
    pub archivos: Vec<ArchivoDeReto>,
    /// Se pueden añadir módulos propios, como en el proyecto final.
    #[serde(default)]
    pub archivos_libres: bool,
    /// Cómo se llama la biblioteca si hay `src/lib.rs`.
    #[serde(default)]
    pub biblioteca: Option<String>,
    #[serde(default)]
    pub pruebas: Vec<PruebaReto>,
    /// Cuántas pruebas `#[test]` tiene que escribir quien juega, como poco.
    #[serde(default)]
    pub pruebas_propias: u8,
    #[serde(default)]
    pub chapuzas: Vec<Chapuza>,
    /// Palabras de Rust que la solución no puede llevar: `for`, en un reto que va de iteradores (`J16`).
    #[serde(default)]
    pub sin_palabras: Vec<String>,
    #[serde(default)]
    pub tiempo_por_prueba_ms: Option<u32>,
}

/// Lo que se enseña de un reto antes de jugarlo. Nada de esto dice cómo se resuelve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct VistaRetoTaller {
    pub id: String,
    pub forma: Forma,
    pub firmas: Vec<String>,
    /// Con lo que se empieza.
    pub archivos: Vec<Archivo>,
    /// Los que ya vienen hechos: se enseñan, pero no hay que tocarlos.
    pub hechos: Vec<String>,
    pub archivos_libres: bool,
    pub visibles: Vec<PruebaVisible>,
    /// Cuántas hay además de las visibles.
    pub ocultas: u32,
    /// Cuántas pruebas `#[test]` hay que escribir, como poco.
    pub pruebas_propias: u8,
    /// Cuántas chapuzas hay que descubrir. 0 si no va de eso.
    pub chapuzas: u32,
}

/// Una de las pruebas que se ven antes de jugar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PruebaVisible {
    pub nombre: String,
    /// Las que llaman a las funciones: su código.
    pub codigo: Option<String>,
    /// Las que ejecutan el programa: cómo y qué se espera.
    pub programa: Option<ProgramaVisible>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ProgramaVisible {
    pub entrada: String,
    pub argumentos: Vec<String>,
    /// Los archivos que puede leer, con su contenido.
    pub archivos: Vec<(String, String)>,
    pub entorno: Vec<(String, String)>,
    pub salida: Option<String>,
    pub errores_contienen: Vec<String>,
    pub codigo_de_salida: i32,
}

impl From<&PruebaPrograma> for ProgramaVisible {
    fn from(prueba: &PruebaPrograma) -> ProgramaVisible {
        let parejas = |mapa: &std::collections::BTreeMap<String, String>| {
            mapa.iter().map(|(a, b)| (a.clone(), b.clone())).collect()
        };
        ProgramaVisible {
            entrada: prueba.entrada.clone(),
            argumentos: prueba.argumentos.clone(),
            archivos: parejas(&prueba.capacidades.archivos),
            entorno: parejas(&prueba.capacidades.entorno),
            salida: prueba.salida.clone(),
            errores_contienen: prueba.errores_contienen.clone(),
            codigo_de_salida: prueba.codigo_de_salida,
        }
    }
}

impl RetoTaller {
    pub fn vista(&self) -> VistaRetoTaller {
        let hechos = self.archivos.iter().filter(|a| a.plantilla == a.solucion);
        let visibles: Vec<PruebaVisible> = self
            .pruebas
            .iter()
            .filter(|p| p.visible)
            .map(|p| {
                let (codigo, programa) = match &p.que {
                    QuePrueba::Codigo(codigo) => (Some(codigo.clone()), None),
                    QuePrueba::Programa(prueba) => (None, Some(prueba.into())),
                };
                PruebaVisible {
                    nombre: p.nombre.clone(),
                    codigo,
                    programa,
                }
            })
            .collect();
        VistaRetoTaller {
            id: self.id.clone(),
            forma: self.forma,
            firmas: self.firmas.clone(),
            archivos: self.plantilla(),
            hechos: hechos.map(|a| a.ruta.clone()).collect(),
            archivos_libres: self.archivos_libres,
            ocultas: (self.pruebas.len() - visibles.len()) as u32,
            visibles,
            pruebas_propias: self.pruebas_propias,
            chapuzas: match self.pide_pruebas() {
                true => self.chapuzas.len() as u32,
                false => 0,
            },
        }
    }

    pub fn plantilla(&self) -> Vec<Archivo> {
        let archivos = self.archivos.iter();
        archivos
            .map(|a| Archivo::new(a.ruta.as_str(), a.plantilla.as_str()))
            .collect()
    }

    pub fn solucion(&self) -> Vec<Archivo> {
        let archivos = self.archivos.iter();
        archivos
            .map(|a| Archivo::new(a.ruta.as_str(), a.solucion.as_str()))
            .collect()
    }

    /// En esta forma hacen falta pruebas de quien juega.
    fn pide_pruebas(&self) -> bool {
        self.forma == Forma::Pruebas || self.pruebas_propias > 0
    }

    /// El prefiltro y lo que cada forma no admite. El mensaje es para quien juega.
    fn revisar(&self, archivos: &[Archivo]) -> Result<(), String> {
        let del_reto = |ruta: &str| self.archivos.iter().any(|a| a.ruta == ruta);
        if let Some(falta) = self
            .archivos
            .iter()
            .find(|a| !archivos.iter().any(|b| b.ruta == a.ruta))
            && !self.archivos_libres
        {
            return Err(format!("Falta el archivo `{}`.", falta.ruta));
        }
        if let Some(sobra) = archivos.iter().find(|a| !del_reto(&a.ruta))
            && !self.archivos_libres
        {
            return Err(format!("Este reto no lleva el archivo `{}`.", sobra.ruta));
        }
        prefiltro::revisar_archivos(archivos)?;
        let mut codigos = archivos.iter().map(|a| a.codigo.as_str());
        if let Some((linea, palabra)) =
            codigos.find_map(|c| prefiltro::buscar_palabra(c, &self.sin_palabras))
        {
            return Err(format!(
                "**En este reto no puede salir `{palabra}`**, y está en la línea {linea}. Lo pide el \
                 enunciado: el mismo trabajo se puede hacer de otra manera."
            ));
        }
        if self.forma == Forma::Funciones && firmas::trae_main(principal(archivos)) {
            return Err(
                "**En este reto no escribas `fn main`: las pruebas traen la suya.** Escribe solo \
                 las funciones de «Lo que esperan las pruebas»."
                    .into(),
            );
        }
        Ok(())
    }

    /// Lo que se compila de verdad: el código de quien juega y, si la forma lo lleva, el arnés detrás.
    fn montar(&self, archivos: &[Archivo]) -> Montado {
        let escrito = principal(archivos);
        // A medio escribir, mejor sin arnés: el error de una llave sin cerrar saldría al final de él.
        let a_medias = !se_puede_leer(escrito);
        if self.forma != Forma::Funciones || a_medias {
            return Montado {
                archivos: archivos.to_vec(),
                ficha: String::new(),
                lineas: usize::MAX,
                a_medias,
            };
        }
        let pruebas: Vec<Prueba> = self
            .pruebas
            .iter()
            .filter_map(|p| match &p.que {
                QuePrueba::Codigo(codigo) => Some(Prueba {
                    nombre: p.nombre.clone(),
                    codigo: codigo.clone(),
                }),
                QuePrueba::Programa(_) => None,
            })
            .collect();
        let fuente = arnes::montar(escrito, &pruebas);
        let mut montados = archivos.to_vec();
        if let Some(main) = montados.iter_mut().find(|a| a.ruta == PRINCIPAL) {
            main.codigo = fuente.codigo;
        }
        Montado {
            archivos: montados,
            ficha: fuente.ficha,
            lineas: escrito.lines().count(),
            a_medias: false,
        }
    }
}

const PRINCIPAL: &str = "src/main.rs";

fn principal(archivos: &[Archivo]) -> &str {
    let main = archivos.iter().find(|a| a.ruta == PRINCIPAL);
    main.map_or("", |a| a.codigo.as_str())
}

/// El código de todos los archivos, uno detrás de otro: para buscar en él, no para compilarlo.
pub fn todo_seguido(archivos: &[Archivo]) -> String {
    let codigos: Vec<&str> = archivos.iter().map(|a| a.codigo.as_str()).collect();
    codigos.join("\n")
}

fn se_puede_leer(codigo: &str) -> bool {
    let bien = syn::parse_str::<syn::File>(codigo).is_ok();
    // Ver `propias::adaptar`: soltar la copia del texto que guarda `syn`.
    proc_macro2::extra::invalidate_current_thread_spans();
    bien
}

/// El proyecto con su arnés.
struct Montado {
    archivos: Vec<Archivo>,
    ficha: String,
    /// Hasta qué línea de `src/main.rs` escribió quien juega. Más abajo está el arnés.
    lineas: usize,
    /// No se puede leer todavía: va sin arnés.
    a_medias: bool,
}

impl Montado {
    fn es_del_arnes(&self, d: &Diagnostico) -> bool {
        d.archivo.as_deref() == Some(PRINCIPAL) && d.linea.is_some_and(|l| l as usize > self.lineas)
    }

    /// Separa lo que dijo `rustc`: lo del código de quien juega se enseña; lo del arnés se convierte en
    /// una nota.
    fn repartir(&self, reto: &RetoTaller, compilado: &Compilado, escrito: &[Archivo]) -> Dicho {
        let mut del_arnes = Vec::new();
        let mut diagnosticos = Vec::new();
        for d in &compilado.diagnosticos {
            // Sin arnés no hay `main`, y ya se sabe.
            let falta_main = self.a_medias && d.codigo.as_deref() == Some("E0601");
            if self.es_del_arnes(d) {
                del_arnes.push(d);
            } else if !falta_main || reto.forma == Forma::Programa {
                diagnosticos.push(d.clone());
            }
        }
        let hay_error = diagnosticos.iter().any(|d| d.nivel == "error");
        let primero = del_arnes.iter().find(|d| d.nivel == "error");
        let (Some(primero), false) = (primero, hay_error || compilado.compila) else {
            return Dicho {
                diagnosticos,
                ..Dicho::default()
            };
        };
        // Lo que piden las pruebas puede estar en `src/pista.rs` y no en `src/main.rs`.
        let distintas = firmas::comparar(&reto.firmas, &todo_seguido(escrito));
        let escribano = match &primero.etiqueta {
            Some(etiqueta) => format!("{}: {etiqueta}", primero.mensaje),
            None => primero.mensaje.clone(),
        };
        let nota = match distintas.first() {
            Some(FirmaDistinta {
                esperada,
                escrita: Some(escrita),
            }) => format!(
                "**Las pruebas esperan esta firma:** `{esperada}`. La tuya es distinta: \
                 `{escrita}`. El Escribano dice: «{escribano}»."
            ),
            Some(FirmaDistinta {
                esperada,
                escrita: None,
            }) => format!("**Falta una pieza:** las pruebas buscan `{esperada}` y no está."),
            None => format!(
                "**Tu código está bien escrito, pero las pruebas no pueden usarlo.** El Escribano \
                 dice: «{escribano}»."
            ),
        };
        Dicho {
            diagnosticos,
            firmas: distintas,
            nota: Some(nota),
        }
    }
}

/// Lo que se cuenta de una compilación.
#[derive(Debug, Default)]
struct Dicho {
    diagnosticos: Vec<Diagnostico>,
    firmas: Vec<FirmaDistinta>,
    nota: Option<String>,
}

/// Lo que se ve mientras tanto: «Compilando...», «Probando 3 de 4».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo")]
pub enum Avance {
    Compilando,
    /// Va a empezar la prueba `numero`, desde 1.
    Probando {
        numero: u16,
        total: u16,
    },
    Probada {
        numero: u16,
        prueba: PruebaHecha,
    },
    /// Pasando las pruebas de quien juega a la chapuza `numero`.
    Chapuza {
        numero: u16,
        total: u16,
    },
}

/// Con qué se trabaja: el compilador, cómo pararlo y a quién se le cuenta.
pub struct Mesa<'a> {
    pub rustc: &'a Rustc,
    pub testigo: Testigo,
    pub avisar: &'a dyn Fn(Avance),
}

impl<'a> Mesa<'a> {
    /// Sin nadie mirando: para las pruebas y para `cargo xtask`.
    pub fn callada(rustc: &'a Rustc) -> Mesa<'a> {
        Mesa {
            rustc,
            testigo: Testigo::default(),
            avisar: &|_| {},
        }
    }

    fn opciones(&self, reto: &RetoTaller) -> Opciones {
        Opciones {
            biblioteca: reto.biblioteca.clone(),
            testigo: self.testigo.clone(),
            ..Opciones::default()
        }
    }
}

/// Lo que pasó en una prueba. De una oculta se ve el nombre, lo esperado y lo obtenido; su código, no.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PruebaHecha {
    pub nombre: String,
    pub visible: bool,
    pub resultado: ResultadoPrueba,
    /// En Markdown en línea.
    pub explicacion: String,
    /// De un programa, qué no coincide. Lo esperado y lo que ha salido van en `resultado`.
    pub distinto: Option<Distinto>,
}

/// En qué se fija la prueba de un programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub enum Distinto {
    /// Lo que escribe por la salida normal.
    Salida,
    /// Lo que avisa por la de error.
    Errores,
    /// El código con el que termina.
    Codigo,
}

/// Una prueba `#[test]` de quien juega, contada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PropiaHecha {
    pub prueba: PruebaPropia,
    pub resultado: ResultadoPropia,
    pub explicacion: String,
    /// Lo que habría dicho `cargo test`, si se aprende algo de verlo.
    pub cargo_test: Option<String>,
}

/// Lo que hicieron las pruebas propias con una chapuza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct ChapuzaProbada {
    pub nombre: String,
    pub descubierta: bool,
    /// La primera prueba que la descubrió.
    pub por: Option<String>,
}

/// Lo que se cuenta tras «Compilar y probar».
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformeReto {
    pub reto: String,
    pub superado: bool,
    /// Se paró a propósito: no hay nada que contar.
    pub parado: bool,
    /// Falló el propio taller.
    pub error: Option<String>,
    /// Lo que rechazó el prefiltro, antes de compilar.
    pub rechazo: Option<String>,
    pub compila: bool,
    pub diagnosticos: Vec<Diagnostico>,
    /// Las firmas que las pruebas no encuentran como esperan.
    pub firmas: Vec<FirmaDistinta>,
    /// Lo que falla sin que haya una línea que señalar: una firma cambiada, pocas pruebas propias...
    pub nota: Option<String>,
    pub pruebas: Vec<PruebaHecha>,
    pub propias: Vec<PropiaHecha>,
    pub chapuzas: Vec<ChapuzaProbada>,
    /// El gran golpe (`PF6`).
    pub atraco: Option<Atraco>,
    /// «Cómo lo hizo el Jefe». Solo si se ha superado.
    pub solucion: Vec<Archivo>,
    pub ms_compilacion: u64,
    pub ms_total: u64,
    /// Lo que hay que contarle al núcleo (`RegistrarTaller`), si se ha llegado a juzgar.
    #[cfg_attr(feature = "ts", tsify(type = "ApunteTaller | null"))]
    pub apunte: Option<nucleo::InformeTaller>,
}

/// Lo que se cuenta mientras se escribe: ni pruebas ni ejecución.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct InformeComprobacion {
    pub parado: bool,
    pub error: Option<String>,
    pub rechazo: Option<String>,
    pub compila: bool,
    pub diagnosticos: Vec<Diagnostico>,
    pub firmas: Vec<FirmaDistinta>,
    pub nota: Option<String>,
    pub ms: u64,
}

/// Tipos y préstamos sin generar el programa, para avisar mientras se escribe. Con `reto`, detrás va
/// el mismo arnés que al probar; sin él (el taller libre), el código tal cual.
pub fn comprobar(
    mesa: &Mesa,
    reto: Option<&RetoTaller>,
    archivos: &[Archivo],
) -> InformeComprobacion {
    let revisado = match reto {
        Some(reto) => reto.revisar(archivos),
        None => prefiltro::revisar_archivos(archivos),
    };
    if let Err(rechazo) = revisado {
        return InformeComprobacion {
            rechazo: Some(rechazo),
            ..InformeComprobacion::default()
        };
    }
    let libre;
    let reto = match reto {
        Some(reto) => reto,
        None => {
            libre = sin_reto();
            &libre
        }
    };
    let montado = reto.montar(archivos);
    let opciones = Opciones {
        solo_comprobar: true,
        // Al escribir pruebas, que también se miren.
        cfg_test: reto.pide_pruebas() && reto.forma != Forma::Funciones,
        ..mesa.opciones(reto)
    };
    match compilar_archivos(mesa.rustc, &montado.archivos, &opciones) {
        Ok(compilado) => {
            let dicho = montado.repartir(reto, &compilado, archivos);
            InformeComprobacion {
                compila: compilado.compila,
                diagnosticos: dicho.diagnosticos,
                firmas: dicho.firmas,
                nota: dicho.nota,
                ms: compilado.ms,
                ..InformeComprobacion::default()
            }
        }
        Err(fallo) => InformeComprobacion {
            parado: fallo == Fallo::Parado,
            error: (fallo != Fallo::Parado).then(|| fallo.to_string()),
            ..InformeComprobacion::default()
        },
    }
}

/// El taller libre: un programa cualquiera.
fn sin_reto() -> RetoTaller {
    RetoTaller {
        id: String::new(),
        forma: Forma::Programa,
        firmas: Vec::new(),
        archivos: Vec::new(),
        archivos_libres: true,
        biblioteca: None,
        pruebas: Vec::new(),
        pruebas_propias: 0,
        chapuzas: Vec::new(),
        sin_palabras: Vec::new(),
        tiempo_por_prueba_ms: None,
    }
}

/// «Compilar y probar». `compilaciones`: cuántas van con este reto, contando esta.
pub fn probar(
    mesa: &Mesa,
    reto: &RetoTaller,
    archivos: &[Archivo],
    compilaciones: u16,
) -> InformeReto {
    let inicio = Instant::now();
    let mut informe = InformeReto {
        reto: reto.id.clone(),
        ..InformeReto::default()
    };
    if let Err(rechazo) = reto.revisar(archivos) {
        informe.rechazo = Some(rechazo);
        return informe;
    }
    match juzgar(mesa, reto, archivos, &mut informe) {
        Ok(()) => {
            informe.superado = informe.compila
                && informe.nota.is_none()
                && informe.pruebas.iter().all(|p| p.resultado.pasa());
            if informe.superado {
                informe.solucion = reto.solucion();
            }
            let propias = informe.propias.iter().filter(|p| p.resultado.pasa());
            informe.apunte = Some(nucleo::InformeTaller::Escrito {
                reto: nucleo::RetoId(reto.id.clone()),
                superado: informe.superado,
                compilaciones,
                pruebas_propias: propias.count().min(u8::MAX as usize) as u8,
                impostores: (!informe.chapuzas.is_empty())
                    .then(|| informe.chapuzas.iter().all(|c| c.descubierta)),
            });
        }
        Err(Fallo::Parado) => {
            // Lo que hubiera a medias no dice nada: puede estar cortado.
            return InformeReto {
                reto: reto.id.clone(),
                parado: true,
                ..InformeReto::default()
            };
        }
        Err(fallo) => informe.error = Some(fallo.to_string()),
    }
    informe.ms_total = inicio.elapsed().as_millis() as u64;
    informe
}

fn juzgar(
    mesa: &Mesa,
    reto: &RetoTaller,
    archivos: &[Archivo],
    informe: &mut InformeReto,
) -> Result<(), Fallo> {
    (mesa.avisar)(Avance::Compilando);
    if reto.forma != Forma::Pruebas {
        let montado = reto.montar(archivos);
        let compilado = compilar_archivos(mesa.rustc, &montado.archivos, &mesa.opciones(reto))?;
        let dicho = montado.repartir(reto, &compilado, archivos);
        informe.compila = compilado.compila;
        informe.ms_compilacion = compilado.ms;
        informe.diagnosticos = dicho.diagnosticos;
        informe.firmas = dicho.firmas;
        informe.nota = dicho.nota;
        if !compilado.compila {
            return Ok(());
        }
        let tiempo = reto.tiempo_por_prueba_ms.unwrap_or(2000);
        let ejecutor = Ejecutor::nuevo()?
            .con_tiempo(Duration::from_millis(u64::from(tiempo)))
            .con_testigo(mesa.testigo.clone());
        let modulo = ejecutor.cargar(&compilado.wasm)?;
        if reto.forma == Forma::Cerradura {
            let atraco = cerradura::atraco_de_prueba(&ejecutor, &modulo);
            if mesa.testigo.parado() {
                return Err(Fallo::Parado);
            }
            informe.pruebas = cerradura::contar(&atraco);
            informe.atraco = Some(atraco);
        }
        let total = reto.pruebas.len() as u16;
        for (n, prueba) in reto.pruebas.iter().enumerate() {
            let numero = n as u16 + 1;
            (mesa.avisar)(Avance::Probando { numero, total });
            let hecha = match &prueba.que {
                QuePrueba::Codigo(_) => {
                    let resultado = ejecutor.ejecutar_prueba(&modulo, n, &montado.ficha);
                    let resultado = sin_lineas_ajenas(resultado, montado.lineas);
                    PruebaHecha {
                        nombre: prueba.nombre.clone(),
                        visible: prueba.visible,
                        explicacion: resultado.explicacion(&prueba.nombre),
                        resultado,
                        distinto: None,
                    }
                }
                QuePrueba::Programa(como) => {
                    let ejecucion = ejecutor.ejecutar_programa_con(
                        &modulo,
                        &como.entrada,
                        &como.argumentos,
                        &como.capacidades,
                    );
                    let (resultado, explicacion, distinto) =
                        juzgar_programa(como, ejecucion, &prueba.nombre);
                    PruebaHecha {
                        nombre: prueba.nombre.clone(),
                        visible: prueba.visible,
                        resultado,
                        explicacion,
                        distinto,
                    }
                }
            };
            if mesa.testigo.parado() {
                return Err(Fallo::Parado);
            }
            let prueba = hecha.clone();
            (mesa.avisar)(Avance::Probada { numero, prueba });
            informe.pruebas.push(hecha);
        }
    }
    // Con las del reto en rojo, las propias todavía no dicen nada: se pasan cuando el código está bien.
    if reto.pide_pruebas() && informe.pruebas.iter().all(|p| p.resultado.pasa()) {
        juzgar_propias(mesa, reto, archivos, informe)?;
    }
    Ok(())
}

/// Un pánico dentro del arnés no tiene línea que enseñar: `todo!()` sí, un `unwrap` de la prueba no.
fn sin_lineas_ajenas(resultado: ResultadoPrueba, lineas: usize) -> ResultadoPrueba {
    match resultado {
        ResultadoPrueba::Panico {
            mensaje,
            linea,
            archivo,
        } => {
            let ajena =
                archivo.as_deref() == Some(PRINCIPAL) && linea.is_some_and(|l| l as usize > lineas);
            ResultadoPrueba::Panico {
                mensaje,
                linea: linea.filter(|_| !ajena),
                archivo: archivo.filter(|_| !ajena),
            }
        }
        otro => otro,
    }
}

/// ¿Hizo el programa lo que pedía la prueba? Devuelve también cómo contarlo y, si no, qué es lo distinto.
fn juzgar_programa(
    como: &PruebaPrograma,
    ejecucion: Ejecucion,
    nombre: &str,
) -> (ResultadoPrueba, String, Option<Distinto>) {
    let codigo = match &ejecucion.fin {
        FinPrograma::Termina => 0,
        FinPrograma::Codigo { codigo } => *codigo,
        _ => {
            let resultado = de_un_corte(ejecucion);
            let explicacion = resultado.explicacion(nombre);
            return (resultado, explicacion, None);
        }
    };
    let falla = |distinto, obtenido: String, esperado: String, explicacion: String| {
        let resultado = ResultadoPrueba::Falla { obtenido, esperado };
        (resultado, explicacion, Some(distinto))
    };
    if let Some(salida) = &como.salida
        && !nucleo::evaluar::misma_salida(salida, &ejecucion.salida)
    {
        return falla(
            Distinto::Salida,
            ejecucion.salida,
            salida.clone(),
            "Tu programa no escribe lo que se esperaba.".into(),
        );
    }
    if let Some(falta) = como
        .errores_contienen
        .iter()
        .find(|trozo| !ejecucion.errores.contains(trozo.as_str()))
    {
        return falla(
            Distinto::Errores,
            ejecucion.errores,
            falta.clone(),
            format!("La salida de error tenía que decir «{falta}». Se escribe con `eprintln!`."),
        );
    }
    if codigo != como.codigo_de_salida {
        return falla(
            Distinto::Codigo,
            codigo.to_string(),
            como.codigo_de_salida.to_string(),
            format!(
                "Tu programa ha terminado con el código de salida {codigo} y se esperaba {}.",
                como.codigo_de_salida
            ),
        );
    }
    let ms = ejecucion.ms;
    (ResultadoPrueba::Pasa { ms }, "Pasa.".into(), None)
}

/// Un programa que no llegó a terminar por sí mismo, contado como una prueba.
pub(crate) fn de_un_corte(ejecucion: Ejecucion) -> ResultadoPrueba {
    let ms = ejecucion.ms;
    match ejecucion.fin {
        FinPrograma::Termina => ResultadoPrueba::Pasa { ms },
        FinPrograma::Codigo { codigo } => ResultadoPrueba::Otro {
            detalle: format!("El programa terminó con el código {codigo}"),
        },
        FinPrograma::Panico {
            mensaje,
            linea,
            archivo,
        } => ResultadoPrueba::Panico {
            mensaje,
            linea,
            archivo,
        },
        FinPrograma::EsperaEntrada => ResultadoPrueba::Otro {
            detalle: "El programa espera que escribas algo".into(),
        },
        FinPrograma::SinTiempo => ResultadoPrueba::SinTiempo { ms },
        FinPrograma::PilaAgotada => ResultadoPrueba::PilaAgotada,
        FinPrograma::SinMemoria => ResultadoPrueba::SinMemoria,
        FinPrograma::SalidaDemasiadoLarga => ResultadoPrueba::SalidaDemasiadoLarga {
            salida: ejecucion.salida,
        },
        FinPrograma::Otro { detalle } => ResultadoPrueba::Otro { detalle },
    }
}

/// Las pruebas `#[test]` de quien juega: tienen que ser suficientes, pasar con el código bueno y (en
/// la forma `pruebas`) descubrir todas las chapuzas.
fn juzgar_propias(
    mesa: &Mesa,
    reto: &RetoTaller,
    archivos: &[Archivo],
    informe: &mut InformeReto,
) -> Result<(), Fallo> {
    let opciones = mesa.opciones(reto);
    // En `J15` el código bueno es el del Jefe, aunque alguien lo haya tocado: se juzgan las pruebas.
    let del_jefe = reto.solucion();
    let suyo = principal(archivos);
    let buenos = match reto.forma {
        Forma::Pruebas if !mezcla::trae_lo_mismo(suyo, principal(&del_jefe)) => {
            // Si no se puede leer, que lo cuente `rustc`.
            con_chapuza(archivos, principal(&del_jefe)).unwrap_or_else(|_| archivos.to_vec())
        }
        _ => archivos.to_vec(),
    };
    let mut propias = propias::pasar(mesa.rustc, &buenos, &opciones);
    if reto.forma == Forma::Pruebas {
        sin_lo_del_jefe(&mut propias, suyo.lines().count());
    }
    if propias.parado {
        return Err(Fallo::Parado);
    }
    if reto.forma == Forma::Pruebas {
        informe.compila = propias.compila;
        informe.diagnosticos = propias.diagnosticos.clone();
    } else if !propias.compila && propias.error.is_none() {
        // El código compila sin sus pruebas, pero con ellas no.
        informe.compila = false;
        informe.diagnosticos = propias.diagnosticos.clone();
    }
    informe.ms_compilacion += propias.ms_compilacion;
    informe.propias = contar_propias(&propias);
    if let Some(error) = propias.error {
        return Err(Fallo::Otro(error));
    }
    if !informe.compila {
        return Ok(());
    }
    let minimo = usize::from(reto.pruebas_propias.max(1));
    let pasan = informe
        .propias
        .iter()
        .filter(|p| p.resultado.pasa())
        .count();
    if !informe
        .propias
        .iter()
        .all(|p| p.resultado.pasa() || p.resultado == ResultadoPropia::Ignorada)
    {
        informe.nota = Some(
            "**Alguna de tus pruebas falla con el código bueno.** Repasa lo que esperaba.".into(),
        );
        return Ok(());
    }
    if pasan < minimo {
        informe.nota = Some(match (minimo, pasan) {
            (1, _) => "**Falta tu prueba.** Escribe una función con `#[test]` encima.".into(),
            (_, 0) => format!("**Faltan tus pruebas:** escribe al menos {minimo} con `#[test]`."),
            _ => format!("**Llevas {pasan} pruebas y hacen falta {minimo}.**"),
        });
        return Ok(());
    }
    let total = reto.chapuzas.len() as u16;
    for (n, chapuza) in reto.chapuzas.iter().enumerate() {
        let numero = n as u16 + 1;
        (mesa.avisar)(Avance::Chapuza { numero, total });
        let por = descubrir(mesa.rustc, archivos, chapuza, &opciones)?;
        informe.chapuzas.push(ChapuzaProbada {
            nombre: chapuza.nombre.clone(),
            descubierta: por.is_some(),
            por,
        });
    }
    let coladas = informe.chapuzas.iter().filter(|c| !c.descubierta).count();
    if reto.forma == Forma::Pruebas && coladas > 0 {
        informe.nota = Some(match coladas {
            1 => "**Se te ha colado una chapuza.** Ninguna de tus pruebas falla con ella.".into(),
            _ => format!("**Se te han colado {coladas} chapuzas.** Tus pruebas pasan con ellas."),
        });
    }
    Ok(())
}

/// El código bueno que pone el taller va detrás del de quien juega: sus avisos y sus líneas no se enseñan.
fn sin_lo_del_jefe(informe: &mut InformePropias, lineas: usize) {
    let detras = |linea: Option<u32>| linea.is_some_and(|l| l as usize > lineas);
    informe
        .diagnosticos
        .retain(|d| d.nivel != "warning" || !detras(d.linea));
    for (_, resultado) in &mut informe.pruebas {
        if let ResultadoPropia::Panico { linea, .. }
        | ResultadoPropia::PanicoConOtroMensaje { linea, .. } = resultado
            && detras(*linea)
        {
            *linea = None;
        }
    }
}

pub(crate) fn contar_propias(informe: &InformePropias) -> Vec<PropiaHecha> {
    let pruebas = informe.pruebas.iter();
    pruebas
        .map(|(prueba, resultado)| PropiaHecha {
            explicacion: resultado.explicacion(prueba),
            cargo_test: resultado.texto_de_cargo_test(prueba),
            prueba: prueba.clone(),
            resultado: resultado.clone(),
        })
        .collect()
}

/// El proyecto con la chapuza puesta en el archivo que tiene lo que cambia (si no, en el principal).
fn con_chapuza(archivos: &[Archivo], chapuza: &str) -> Result<Vec<Archivo>, String> {
    let donde = archivos
        .iter()
        .position(|a| mezcla::comparte_elementos(&a.codigo, chapuza))
        .or_else(|| archivos.iter().position(|a| a.ruta == PRINCIPAL))
        .ok_or("Falta src/main.rs")?;
    let mut mezclados = archivos.to_vec();
    mezclados[donde].codigo = mezcla::sustituir(&archivos[donde].codigo, chapuza)?;
    Ok(mezclados)
}

/// La primera prueba propia que falla con la chapuza puesta. `None`: no la descubre ninguna. Si con
/// ella el programa no compila tampoco cuenta: no la ha descubierto una prueba.
pub(crate) fn descubrir(
    rustc: &Rustc,
    archivos: &[Archivo],
    chapuza: &Chapuza,
    opciones: &Opciones,
) -> Result<Option<String>, Fallo> {
    let Ok(mezclados) = con_chapuza(archivos, &chapuza.codigo) else {
        return Ok(None);
    };
    let informe = propias::pasar(rustc, &mezclados, opciones);
    if informe.parado {
        return Err(Fallo::Parado);
    }
    let mut pruebas = informe.pruebas.into_iter();
    Ok(pruebas
        .find(|(_, r)| !matches!(r, ResultadoPropia::Pasa | ResultadoPropia::Ignorada))
        .map(|(prueba, _)| prueba.nombre))
}

/// Con una chapuza en lugar de la solución, ¿qué pruebas del reto fallan? Lo usa la verificación del
/// contenido: cada chapuza tiene que caer en alguna.
pub fn pruebas_que_la_cazan(
    mesa: &Mesa,
    reto: &RetoTaller,
    chapuza: &Chapuza,
) -> Result<Vec<String>, String> {
    let mezclados = con_chapuza(&reto.solucion(), &chapuza.codigo)?;
    let mut sin_propias = reto.clone();
    sin_propias.pruebas_propias = 0;
    let informe = probar(mesa, &sin_propias, &mezclados, 1);
    if let Some(error) = informe.error.or(informe.rechazo).or(informe.nota) {
        return Err(error);
    }
    if !informe.compila {
        let primero = informe.diagnosticos.first();
        return Err(primero.map_or("no compila".into(), |d| d.texto.clone()));
    }
    let fallan = informe.pruebas.into_iter().filter(|p| !p.resultado.pasa());
    Ok(fallan.map(|p| p.nombre).collect())
}
