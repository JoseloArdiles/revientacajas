//! Fases 6 a 10 (6.8.2): expandir cada reto en los programas que hay que compilar (6.8.4),
//! compilarlos y ejecutarlos con el `rustc` real y contrastar lo que afirma el reto con lo que pasa.
//!
//! Lo que se comprueba de `[verificacion]`: el resultado, el conjunto exacto de errores
//! `{ codigo, linea }`, el conjunto exacto de avisos, la salida tras normalizar (6.7.2), el pánico y
//! que la salida no cambie entre ejecuciones. Y, según el tipo, las respuestas precalculadas:
//! aceptadas que de verdad funcionan, incorrectas que de verdad fallan, órdenes, paleta, filas...
//!
//! **Rust que se ve aquí:** `en_paralelo` reparte el trabajo entre varios hilos. Todos usan el
//! mismo *closure* a la vez, así que tiene que ser `Fn`: uno que cambie algo suyo no vale
//! (parada 15).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use taller::{EstadoTaller, FinPrograma};

use super::Problemas;
use super::cache::Cache;
use super::codigo;
use super::cuaderno;
use super::ejecucion::{self, Corrida, Encargo, Entorno, Hecho, Programa};
use super::ensayos::Ensayo;
use super::fuente::*;
use super::instantaneas;
use super::laminas::{self, Verificadas};
use super::leer::{Contenido, RetoLeido};
use super::nombres;
use super::plan;
use super::salida::{en_una_linea, misma_salida, normalizar_salida};
use super::validar::codigo_canonico;
use super::verificar_taller::{self, DelTaller};

/// Qué tiene que pasar con un programa.
#[derive(Debug, Clone)]
pub enum Espera {
    /// Lo que declara el reto o una respuesta incorrecta conocida.
    Declarado {
        declarado: Declarado,
        determinista: bool,
    },
    /// Tiene que compilar y dar esta salida: una aceptada, un arreglo, un orden libre.
    Correcta { salida: String },
    /// No puede compilar y dar esta salida: tiene que ser incorrecta de verdad.
    Incorrecta { salida_correcta: String },
    /// Tiene que compilar (elegir el tipo: el mejor, los válidos y los desaconsejados).
    Compila,
    /// No puede compilar (elegir el tipo: los tipos sin clasificar).
    NoCompila,
}

/// El programa, si se prueba, lo que se teclea y sus argumentos: dos trabajos con lo mismo se hacen una vez.
type LoQueSeHace<'a> = (&'a Programa, Option<&'a Ensayo>, &'a str, &'a [String]);

/// Un programa que hay que compilar para comprobar un reto.
#[derive(Debug, Clone)]
pub struct Trabajo {
    /// Nombre estable para la instantánea: `original`, `aceptada cuerpo=3 * n`...
    pub nombre: String,
    /// Dónde está en el TOML, para el mensaje.
    pub campo: String,
    pub programa: Programa,
    /// Si el reto se prueba con `cargo test`, eso es lo que se hace, y no ejecutar `programa`.
    pub ensayo: Option<Ensayo>,
    pub entrada: String,
    pub argumentos: Vec<String>,
    /// El código con el que tiene que terminar el programa: casi siempre, 0.
    pub codigo_de_salida: i32,
    pub espera: Espera,
    /// Qué hacer si una incorrecta resulta funcionar.
    pub consejo: &'static str,
    /// Un orden al azar: se comprueba, pero no llena la instantánea.
    pub al_azar: bool,
}

impl Trabajo {
    fn hacer(&self, entorno: &Entorno, encargo: Encargo) -> Hecho {
        if let Some(ensayo) = &self.ensayo {
            return ensayo.hacer(entorno);
        }
        let mut hecho = ejecucion::compilar_y_ejecutar(
            entorno,
            &self.programa,
            &self.entrada,
            &self.argumentos,
            encargo,
        );
        for corrida in hecho.taller.iter_mut().chain(&mut hecho.nativo) {
            corrida.fin = self.fin_esperado(&corrida.fin);
        }
        hecho
    }

    /// Terminar con el código que dice el reto es terminar bien, y terminar con 0 no lo es.
    fn fin_esperado(&self, fin: &FinPrograma) -> FinPrograma {
        match fin {
            FinPrograma::Codigo { codigo } if *codigo == self.codigo_de_salida => {
                FinPrograma::Termina
            }
            FinPrograma::Termina if self.codigo_de_salida != 0 => FinPrograma::Codigo { codigo: 0 },
            otro => otro.clone(),
        }
    }

    fn encargo(&self) -> Encargo {
        match &self.espera {
            Espera::Compila | Espera::NoCompila => Encargo {
                ejecutar: false,
                nativo: false,
            },
            Espera::Incorrecta { .. } => Encargo {
                ejecutar: true,
                nativo: false,
            },
            Espera::Correcta { .. } => Encargo {
                ejecutar: true,
                nativo: true,
            },
            Espera::Declarado {
                declarado,
                determinista,
            } => Encargo {
                ejecutar: true,
                nativo: *determinista
                    && matches!(
                        declarado.resultado,
                        Some(Resultado::Compila | Resultado::Panico)
                    ),
            },
        }
    }
}

/// Cómo verificar.
pub struct Opciones {
    /// Hilos a la vez. Cada uno lanza un `rustc`.
    pub hilos: usize,
    /// La raíz del repositorio (para `rust-toolchain.toml` y las rutas de las instantáneas).
    pub repo: PathBuf,
    /// Dónde van las instantáneas (`contenido/instantaneas`); `None` en las pruebas.
    pub instantaneas: Option<PathBuf>,
}

/// El resultado de verificar todo el contenido.
#[derive(Debug, Default)]
pub struct Resumen {
    pub problemas: Problemas,
    pub retos: usize,
    pub trabajos: usize,
    pub compilaciones: usize,
    /// Programas que además se compilaron y ejecutaron en nativo (3 veces cada uno).
    pub compilaciones_nativas: usize,
    pub laminas: Verificadas,
    pub del_taller: DelTaller,
    /// Los planes del Jefe y los programas que enseñan.
    pub planes: plan::Verificados,
    /// Los ejemplos del Cuaderno.
    pub ejemplos: usize,
    pub segundos: f64,
    pub instantaneas_nuevas_o_cambiadas: Vec<String>,
    pub rustc: String,
}

/// Busca el `rustc` del taller y comprueba que es la versión de `rust-toolchain.toml`: los
/// errores esperados de los retos dependen de ella (6.8.8).
pub fn preparar(repo: &Path) -> Result<Entorno, String> {
    let rustc = match taller::buscar_rustc() {
        EstadoTaller::Listo { rustc } => rustc,
        EstadoTaller::FaltaObjetivo { .. } => {
            return Err(
                "falta el objetivo wasm32-wasip1: ejecuta `rustup toolchain install` en la raíz del repositorio"
                    .into(),
            );
        }
        otro => return Err(format!("no encuentro un rustc que sirva: {otro:?}")),
    };
    let fijada = version_fijada(repo)?;
    if !rustc.version.starts_with(&format!("rustc {fijada} ")) {
        return Err(format!(
            "el rustc que encontré es «{}», pero rust-toolchain.toml fija {fijada}. Los errores de los retos dependen de la versión: lanza la orden desde la raíz del repositorio",
            rustc.version
        ));
    }
    let rustfmt = rustc
        .ruta
        .parent()
        .map(|c| c.join(format!("rustfmt{}", std::env::consts::EXE_SUFFIX)))
        .filter(|r| r.is_file());
    let ejecutor = taller::ejecutar::Ejecutor::nuevo()?;
    Ok(Entorno {
        rustc,
        ejecutor,
        rustfmt,
        cache: Cache::default(),
    })
}

fn version_fijada(repo: &Path) -> Result<String, String> {
    let texto = std::fs::read_to_string(repo.join("rust-toolchain.toml"))
        .map_err(|e| format!("no se pudo leer rust-toolchain.toml: {e}"))?;
    let valor: toml::Value = toml::from_str(&texto).map_err(|e| e.to_string())?;
    valor
        .get("toolchain")
        .and_then(|t| t.get("channel"))
        .and_then(|c| c.as_str())
        .map(String::from)
        .ok_or_else(|| "rust-toolchain.toml no dice `channel`".into())
}

/// Verifica todos los retos y todas las láminas del contenido.
pub fn verificar(contenido: &Contenido, entorno: &Entorno, opciones: &Opciones) -> Resumen {
    let inicio = Instant::now();
    let mut resumen = Resumen {
        rustc: entorno.rustc.version.clone(),
        ..Resumen::default()
    };
    let retos: Vec<&RetoLeido> = contenido.retos().collect();
    resumen.retos = retos.len();

    // 6. Trabajos.
    let mut por_reto: Vec<Vec<Trabajo>> = Vec::new();
    for reto in &retos {
        por_reto.push(trabajos(reto, &mut resumen.problemas));
    }
    let todos: Vec<&Trabajo> = por_reto.iter().flatten().collect();
    resumen.trabajos = todos.len();

    // 7 a 9. Compilar y ejecutar, sin repetir programas iguales.
    let mut unicos: Vec<(&Trabajo, Encargo)> = Vec::new();
    let mut indice: HashMap<LoQueSeHace, usize> = HashMap::new();
    let mut de_trabajo: Vec<usize> = Vec::new();
    for trabajo in &todos {
        let clave = (
            &trabajo.programa,
            trabajo.ensayo.as_ref(),
            trabajo.entrada.as_str(),
            trabajo.argumentos.as_slice(),
        );
        let encargo = trabajo.encargo();
        let n = *indice.entry(clave).or_insert_with(|| {
            unicos.push((trabajo, encargo));
            unicos.len() - 1
        });
        // Si dos trabajos comparten programa, se hace lo que pida el más exigente.
        let (_, ya) = &mut unicos[n];
        ya.ejecutar |= encargo.ejecutar;
        ya.nativo |= encargo.nativo;
        de_trabajo.push(n);
    }
    resumen.compilaciones = unicos.len();
    let hechos = en_paralelo(&unicos, opciones.hilos, |(trabajo, encargo)| {
        trabajo.hacer(entorno, *encargo)
    });
    resumen.compilaciones_nativas = hechos.iter().filter(|h| !h.nativo.is_empty()).count();

    // 10. Comparar.
    let mut cursor = 0usize;
    let mut hechos_por_reto: Vec<Vec<&Hecho>> = Vec::new();
    for (reto, trabajos) in retos.iter().zip(&por_reto) {
        let mut suyos = Vec::new();
        for trabajo in trabajos {
            let hecho = &hechos[de_trabajo[cursor]];
            cursor += 1;
            comparar(reto, trabajo, hecho, &mut resumen.problemas);
            suyos.push(hecho);
        }
        hechos_por_reto.push(suyos);
    }

    // Formato de rustfmt del código canónico y de la chuleta.
    for reto in &retos {
        comprobar_formato(reto, entorno, &mut resumen.problemas);
    }

    // Leer la ficha: las preguntas tienen que tener respuesta en la ficha real del reto citado.
    for reto in &retos {
        if let Some(ficha) = &reto.fuente.leer_ficha
            && let Some(posicion) = retos.iter().position(|r| r.fuente.id == ficha.de)
            && let Some(original) = por_reto[posicion]
                .iter()
                .position(|t| t.nombre == nombres::ORIGINAL)
        {
            comprobar_ficha(
                reto,
                ficha,
                hechos_por_reto[posicion][original],
                &mut resumen.problemas,
            );
        }
    }

    // 12. Instantáneas.
    if let Some(carpeta) = &opciones.instantaneas {
        for ((reto, trabajos), hechos) in retos.iter().zip(&por_reto).zip(&hechos_por_reto) {
            let suyos: Vec<(&Trabajo, &Hecho)> = trabajos
                .iter()
                .zip(hechos.iter().copied())
                .filter(|(t, _)| !t.al_azar)
                .collect();
            let datos = instantaneas::construir(reto, &resumen.rustc, &suyos);
            match instantaneas::comprobar(
                &carpeta.join(&reto.distrito),
                &opciones.repo,
                reto,
                &datos,
            ) {
                Ok(true) => {}
                Ok(false) => resumen
                    .instantaneas_nuevas_o_cambiadas
                    .push(format!("{} ({})", reto.fuente.id, reto.distrito)),
                Err(error) => resumen.problemas.error(&reto.ruta, "instantánea", error),
            }
        }
    }
    // Las láminas: que dibujan lo que pasa de verdad.
    resumen.laminas =
        laminas::verificar(contenido, entorno, opciones.hilos, &mut resumen.problemas);
    resumen.planes = plan::verificar(contenido, entorno, opciones.hilos, &mut resumen.problemas);
    let catalogos = &contenido.catalogos;
    resumen.ejemplos =
        cuaderno::verificar(catalogos, entorno, opciones.hilos, &mut resumen.problemas);
    // Lo que juzga el taller: escribir código y los encargos.
    resumen.del_taller =
        verificar_taller::verificar(contenido, entorno, opciones.hilos, &mut resumen.problemas);
    resumen.segundos = inicio.elapsed().as_secs_f64();
    resumen
}

/// Compila y, si hace falta, ejecuta uno solo.
pub fn hacer(entorno: &Entorno, trabajo: &Trabajo) -> Hecho {
    trabajo.hacer(entorno, trabajo.encargo())
}

/// Hace `trabajo` con cada cosa, repartidas entre varios hilos. Los resultados salen en su orden.
pub(super) fn en_paralelo<T: Sync, R: Send>(
    cosas: &[T],
    hilos: usize,
    trabajo: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let siguiente = AtomicUsize::new(0);
    let resultados: Vec<Mutex<Option<R>>> = cosas.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|ambito| {
        for _ in 0..hilos.max(1) {
            ambito.spawn(|| {
                loop {
                    let n = siguiente.fetch_add(1, Ordering::Relaxed);
                    let Some(cosa) = cosas.get(n) else {
                        break;
                    };
                    let resultado = trabajo(cosa);
                    *resultados[n].lock().expect("sin hilos envenenados") = Some(resultado);
                }
            });
        }
    });
    resultados
        .into_iter()
        .map(|m| {
            m.into_inner()
                .expect("sin hilos envenenados")
                .expect("todos hechos")
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// 6. Trabajos por tipo de reto (6.8.4)
// ---------------------------------------------------------------------------------------------

/// Los programas que hay que compilar para comprobar un reto.
pub fn trabajos(reto: &RetoLeido, problemas: &mut Problemas) -> Vec<Trabajo> {
    let f = &reto.fuente;
    let mut lista = Vec::new();
    let (entrada, argumentos) = f
        .verificacion
        .as_ref()
        .map(|v| (v.entrada.clone().unwrap_or_default(), v.argumentos.clone()))
        .unwrap_or_default();
    let codigo_de_salida = f.verificacion.as_ref().map_or(0, |v| v.codigo_de_salida);
    let nuevo =
        |nombre: String, campo: String, codigo: String, espera: Espera, consejo: &'static str| {
            Trabajo {
                nombre,
                campo,
                ensayo: Ensayo::del_reto(f, &codigo),
                programa: Programa::del_reto(f, codigo),
                entrada: entrada.clone(),
                argumentos: argumentos.clone(),
                codigo_de_salida,
                espera,
                consejo,
                al_azar: false,
            }
        };
    let canonico = match codigo_canonico(f) {
        Ok(c) => c,
        Err(e) => {
            problemas.error(&reto.ruta, "codigo", e);
            return lista;
        }
    };
    let salida_correcta = f
        .verificacion
        .as_ref()
        .filter(|v| v.resultado == Resultado::Compila)
        .and_then(|v| v.salida.clone());

    if let (Some(v), Some(codigo)) = (&f.verificacion, &canonico) {
        lista.push(nuevo(
            nombres::ORIGINAL.into(),
            "[verificacion]".into(),
            codigo.clone(),
            Espera::Declarado {
                declarado: v.declarado(),
                determinista: v.determinista,
            },
            "",
        ));
    }
    // La chuleta, si trae código, se compila y ejecuta como cualquier otro programa.
    for pista in &f.pistas {
        if let (Some(codigo), Some(salida)) = (&pista.codigo, &pista.salida) {
            let trabajo = nuevo(
                nombres::CHULETA.into(),
                "[[pistas]] chuleta".into(),
                codigo.clone(),
                Espera::Declarado {
                    declarado: Declarado {
                        resultado: Some(Resultado::Compila),
                        avisos: Some(Vec::new()),
                        salida: Some(salida.clone()),
                        ..Declarado::default()
                    },
                    determinista: true,
                },
                "",
            );
            // Es otro programa: no lleva los archivos del reto.
            lista.push(Trabajo {
                programa: Programa::suelto(codigo.clone()),
                codigo_de_salida: 0,
                ensayo: trabajo.ensayo.as_ref().map(|e| e.con_otro(codigo)),
                ..trabajo
            });
        }
    }

    // Una respuesta incorrecta: con lo que declara si declara algo; si no, solo que falle.
    let incorrecta = |declarado: Declarado, salida_correcta: &Option<String>| -> Option<Espera> {
        if declarado.resultado.is_some() {
            Some(Espera::Declarado {
                declarado,
                determinista: false,
            })
        } else {
            salida_correcta
                .clone()
                .map(|s| Espera::Incorrecta { salida_correcta: s })
        }
    };

    if let (Some(t), Some(codigo)) = (&f.hueco, &f.codigo) {
        let canonicos: BTreeMap<String, String> = t
            .huecos
            .iter()
            .filter_map(|h| h.aceptadas.first().map(|a| (h.id.clone(), a.texto.clone())))
            .collect();
        let con = |id: &str, texto: &str| -> Option<String> {
            let mut valores = canonicos.clone();
            valores.insert(id.to_string(), texto.to_string());
            codigo::sustituir(codigo, &valores).ok()
        };
        for h in &t.huecos {
            for a in h.aceptadas.iter().skip(1) {
                if let (Some(programa), Some(salida)) = (con(&h.id, &a.texto), &salida_correcta) {
                    lista.push(nuevo(
                        nombres::aceptada(&h.id, a),
                        format!("[[hueco.huecos]] {}.aceptadas «{}»", h.id, a.texto),
                        programa,
                        Espera::Correcta {
                            salida: salida.clone(),
                        },
                        "",
                    ));
                }
            }
            for i in &h.incorrectas {
                if let (Some(programa), Some(espera)) = (
                    con(&h.id, &i.texto),
                    incorrecta(i.declarado(), &salida_correcta),
                ) {
                    lista.push(nuevo(
                        nombres::incorrecta(&h.id, i),
                        format!("[[hueco.huecos]] {}.incorrectas «{}»", h.id, i.texto),
                        programa,
                        espera,
                        "quítala de las incorrectas o pásala a las aceptadas",
                    ));
                }
            }
        }
        if t.enlazados {
            for (n, s) in t.soluciones.iter().enumerate().skip(1) {
                let valores = t
                    .huecos
                    .iter()
                    .map(|h| h.id.clone())
                    .zip(s.valores.clone())
                    .collect();
                if let (Ok(programa), Some(salida)) =
                    (codigo::sustituir(codigo, &valores), &salida_correcta)
                {
                    lista.push(nuevo(
                        nombres::solucion(n),
                        format!("[[hueco.soluciones]] {}", n + 1),
                        programa,
                        Espera::Correcta {
                            salida: salida.clone(),
                        },
                        "",
                    ));
                }
            }
            for (n, c) in t.combinaciones_incorrectas.iter().enumerate() {
                let valores = t
                    .huecos
                    .iter()
                    .map(|h| h.id.clone())
                    .zip(c.valores.clone())
                    .collect();
                if let (Ok(programa), Some(espera)) = (
                    codigo::sustituir(codigo, &valores),
                    incorrecta(c.declarado(), &salida_correcta),
                ) {
                    lista.push(nuevo(
                        nombres::combinacion_incorrecta(n),
                        format!("[[hueco.combinaciones_incorrectas]] {}", n + 1),
                        programa,
                        espera,
                        "quítala de las incorrectas o pásala a las soluciones",
                    ));
                }
            }
        }
    }

    // Al elegir entre fichas, la que no está entre las aceptadas está mal. Para poder decirlo hay que
    // haber probado todas las combinaciones.
    if let (Some(t), Some(codigo), Some(salida)) = (&f.hueco, &f.codigo, &salida_correcta)
        && t.modo == ModoHueco::Fichas
    {
        for combinacion in combinaciones_de_fichas(t) {
            let valores: Vec<&str> = combinacion.values().map(String::as_str).collect();
            let Ok(programa) = codigo::sustituir(codigo, &combinacion) else {
                continue;
            };
            let espera = if t.acepta(&combinacion) {
                Espera::Correcta {
                    salida: salida.clone(),
                }
            } else {
                Espera::Incorrecta {
                    salida_correcta: salida.clone(),
                }
            };
            lista.push(nuevo(
                nombres::fichas(&combinacion),
                format!("[hueco].fichas «{}»", valores.join("», «")),
                programa,
                espera,
                "esas fichas también funcionan: ponlas entre las aceptadas",
            ));
        }
    }

    if let (Some(t), Some(codigo)) = (&f.ordenar, &canonico) {
        trabajos_ordenar(t, codigo, &salida_correcta, &nuevo, &incorrecta, &mut lista);
    }

    // «Con red»: los programas que se dan por buenos, lo son. El primero es el canónico.
    if let (Some(t), Some(v)) = (&f.escribir, &f.verificacion)
        && t.red
    {
        for (n, programa) in t.aceptados.iter().enumerate() {
            let (nombre, espera) = match (n, &salida_correcta) {
                (0, _) => (
                    nombres::ORIGINAL.into(),
                    Espera::Declarado {
                        declarado: v.declarado(),
                        determinista: v.determinista,
                    },
                ),
                (_, Some(salida)) => (
                    nombres::solucion(n),
                    Espera::Correcta {
                        salida: salida.clone(),
                    },
                ),
                _ => continue,
            };
            let campo = format!("[escribir].aceptados[{n}]");
            lista.push(nuevo(nombre, campo, programa.clone(), espera, ""));
        }
    }

    if let (Some(t), Some(codigo)) = (&f.arreglar, &f.codigo) {
        for (n, a) in t.arreglos.iter().enumerate() {
            if let Ok(programa) = codigo::sustituir(codigo, &a.zonas) {
                lista.push(nuevo(
                    nombres::arreglo(a),
                    format!("[[arreglar.arreglos]] {}", n + 1),
                    programa,
                    Espera::Correcta {
                        salida: t.salida_esperada.clone(),
                    },
                    "",
                ));
            }
        }
        let esperada = Some(t.salida_esperada.clone());
        for (n, a) in t.incorrectos.iter().enumerate() {
            if let (Ok(programa), Some(espera)) = (
                codigo::sustituir(codigo, &a.zonas),
                incorrecta(a.declarado(), &esperada),
            ) {
                lista.push(nuevo(
                    nombres::arreglo_incorrecto(a),
                    format!("[[arreglar.incorrectos]] {}", n + 1),
                    programa,
                    espera,
                    "pásalo a los arreglos aceptados",
                ));
            }
        }
        for (n, p) in t.propuestas.iter().enumerate() {
            if let Ok(programa) = codigo::sustituir(codigo, &p.zonas) {
                let espera = if p.correcta {
                    Espera::Correcta {
                        salida: t.salida_esperada.clone(),
                    }
                } else {
                    Espera::Incorrecta {
                        salida_correcta: t.salida_esperada.clone(),
                    }
                };
                lista.push(nuevo(
                    nombres::propuesta(p),
                    format!("[[arreglar.propuestas]] {}", n + 1),
                    programa,
                    espera,
                    "márcala como correcta",
                ));
            }
        }
    }

    if let (Some(t), Some(codigo)) = (&f.encontrar_bug, &canonico) {
        let con_linea = |linea: u32, texto: &str| -> String {
            let mut lineas: Vec<&str> = codigo.lines().collect();
            if let Some(l) = lineas.get_mut(linea as usize - 1) {
                *l = texto;
            }
            lineas.join("\n") + "\n"
        };
        for (n, a) in t.arreglos.iter().enumerate() {
            lista.push(nuevo(
                nombres::arreglo_de_linea(a),
                format!("[[encontrar_bug.arreglos]] {}", n + 1),
                con_linea(a.linea, &a.texto),
                Espera::Correcta {
                    salida: t.salida_esperada.clone(),
                },
                "",
            ));
        }
        let esperada = Some(t.salida_esperada.clone());
        for (n, a) in t.arreglos_incorrectos.iter().enumerate() {
            if let Some(espera) = incorrecta(a.declarado(), &esperada) {
                lista.push(nuevo(
                    nombres::arreglo_de_linea_incorrecto(a),
                    format!("[[encontrar_bug.arreglos_incorrectos]] {}", n + 1),
                    con_linea(a.linea, &a.texto),
                    espera,
                    "pásalo a los arreglos aceptados",
                ));
            }
        }
    }

    if let (Some(t), Some(codigo), Some(salida)) = (&f.completar_match, &f.codigo, &salida_correcta)
    {
        let mut combinaciones: Vec<Vec<&String>> = vec![Vec::new()];
        for _ in &t.brazos {
            combinaciones = combinaciones
                .into_iter()
                .flat_map(|c| {
                    t.paleta.iter().map(move |ficha| {
                        let mut nueva = c.clone();
                        nueva.push(ficha);
                        nueva
                    })
                })
                .collect();
        }
        for combinacion in combinaciones {
            let es_canonica = t
                .brazos
                .iter()
                .zip(&combinacion)
                .all(|(b, ficha)| b.aceptadas.first() == Some(*ficha));
            if es_canonica {
                continue; // es el original
            }
            let aceptada = t
                .brazos
                .iter()
                .zip(&combinacion)
                .all(|(b, ficha)| b.aceptadas.contains(ficha));
            let valores: BTreeMap<String, String> = t
                .brazos
                .iter()
                .zip(&combinacion)
                .map(|(b, ficha)| (b.id.clone(), (*ficha).clone()))
                .collect();
            if let Ok(programa) = codigo::sustituir(codigo, &valores) {
                let espera = if aceptada {
                    Espera::Correcta {
                        salida: salida.clone(),
                    }
                } else {
                    Espera::Incorrecta {
                        salida_correcta: salida.clone(),
                    }
                };
                lista.push(nuevo(
                    nombres::paleta(&valores),
                    "[completar_match]".into(),
                    programa,
                    espera,
                    "acéptala en `aceptadas` de ese brazo o cambia la paleta",
                ));
            }
        }
    }

    if let Some(t) = &f.elegir_tipo
        && t.modo == ModoElegirTipo::Tabla
    {
        for fila in &t.filas {
            let clasificados: BTreeSet<&str> = std::iter::once(fila.mejor.as_str())
                .chain(fila.validos.iter().map(String::as_str))
                .chain(fila.desaconsejados.iter().map(|d| d.tipo.as_str()))
                .collect();
            for tipo in &t.opciones {
                // Lo que lleva cosas dentro (`Vec<i32>`, `(i32, char)`) no se puede enseñar con `{}`.
                let formato = if tipo.contains(['<', '(', '[']) {
                    ":?"
                } else {
                    ""
                };
                let programa = format!(
                    "fn main() {{\n    let {}: {tipo} = {};\n    println!(\"{{{}{formato}}}\");\n}}\n",
                    fila.variable, fila.valor, fila.variable
                );
                let espera = if clasificados.contains(tipo.as_str()) {
                    Espera::Compila
                } else {
                    Espera::NoCompila
                };
                lista.push(nuevo(
                    format!("fila {} tipo {tipo}", fila.variable),
                    format!("[[elegir_tipo.filas]] {}", fila.variable),
                    programa,
                    espera,
                    "",
                ));
            }
        }
    }
    lista
}

/// Todas las maneras de poner una ficha en cada hueco (como mucho, 216).
fn combinaciones_de_fichas(t: &Hueco) -> Vec<BTreeMap<String, String>> {
    let mut lista = vec![BTreeMap::new()];
    for hueco in &t.huecos {
        lista = lista
            .iter()
            .flat_map(|puestas: &BTreeMap<String, String>| {
                t.fichas.iter().map(|ficha| {
                    let mut otra = puestas.clone();
                    otra.insert(hueco.id.clone(), ficha.clone());
                    otra
                })
            })
            .collect();
    }
    lista
}

/// Ordenar líneas (6.7.4 y 6.8.4): los órdenes libres tienen que funcionar; las trampas y los
/// intercambios de líneas vecinas no declarados, fallar.
fn trabajos_ordenar(
    t: &Ordenar,
    codigo: &str,
    salida_correcta: &Option<String>,
    nuevo: &dyn Fn(String, String, String, Espera, &'static str) -> Trabajo,
    incorrecta: &dyn Fn(Declarado, &Option<String>) -> Option<Espera>,
    lista: &mut Vec<Trabajo>,
) {
    let lineas: Vec<&str> = codigo.lines().collect();
    let montar = |orden: &[usize]| -> String {
        orden
            .iter()
            .map(|&i| lineas[i])
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    let identidad: Vec<usize> = (0..lineas.len()).collect();
    let Some(salida) = salida_correcta else {
        return;
    };

    // Las permutaciones de cada grupo libre, combinadas (sin la del propio código).
    let mut ordenes: Vec<Vec<usize>> = vec![identidad.clone()];
    for grupo in &t.libres {
        let posiciones: Vec<usize> = grupo.iter().map(|l| *l as usize - 1).collect();
        let mut nuevos = Vec::new();
        for orden in &ordenes {
            for permutacion in permutaciones(&posiciones) {
                let mut o = orden.clone();
                for (destino, origen) in posiciones.iter().zip(&permutacion) {
                    o[*destino] = *origen;
                }
                nuevos.push(o);
            }
        }
        ordenes = nuevos;
        if ordenes.len() > 200 {
            ordenes.truncate(200);
        }
    }
    let validos: BTreeSet<String> = ordenes.iter().map(|o| montar(o)).collect();
    for orden in ordenes.iter().filter(|o| **o != identidad) {
        lista.push(nuevo(
            format!("orden libre {}", describir_orden(orden)),
            "[ordenar].libres".into(),
            montar(orden),
            Espera::Correcta {
                salida: salida.clone(),
            },
            "",
        ));
    }

    // Cada trampa, en el sitio de la línea a la que se parece y con su sangría.
    for (n, trampa) in t.trampas.iter().enumerate() {
        let indice = trampa.sustituye as usize - 1;
        let Some(original) = lineas.get(indice) else {
            continue;
        };
        let sangria: String = original.chars().take_while(|c| *c == ' ').collect();
        let mut nuevas: Vec<String> = lineas.iter().map(|l| l.to_string()).collect();
        nuevas[indice] = format!("{sangria}{}", trampa.texto.trim());
        if let Some(espera) = incorrecta(trampa.declarado(), salida_correcta) {
            lista.push(nuevo(
                nombres::trampa(trampa),
                format!("[[ordenar.trampas]] {}", n + 1),
                nuevas.join("\n") + "\n",
                espera,
                "quítala de las trampas: funciona",
            ));
        }
    }

    // Cada intercambio de dos fichas vecinas que no sea un orden declarado tiene que fallar.
    let moviles: Vec<usize> = lineas
        .iter()
        .enumerate()
        .filter(|(i, l)| !l.trim().is_empty() && !t.fijas.contains(&(*i as u32 + 1)))
        .map(|(i, _)| i)
        .collect();
    let mut intercambios: Vec<Vec<usize>> = Vec::new();
    if t.exhaustivo && moviles.len() <= 6 {
        for permutacion in permutaciones(&moviles) {
            let mut o = identidad.clone();
            for (destino, origen) in moviles.iter().zip(&permutacion) {
                o[*destino] = *origen;
            }
            intercambios.push(o);
        }
    } else {
        for par in moviles.windows(2) {
            let mut o = identidad.clone();
            o.swap(par[0], par[1]);
            intercambios.push(o);
        }
    }
    let mut vistos = validos.clone();
    let mut no_declarado = |orden: &[usize], al_azar: bool| {
        let programa = montar(orden);
        if !vistos.insert(programa.clone()) {
            return; // un orden declarado, o dos `}` intercambiadas: es el mismo programa
        }
        let trabajo = nuevo(
            format!("orden no declarado {}", describir_orden(orden)),
            "[ordenar]".into(),
            programa,
            Espera::Incorrecta {
                salida_correcta: salida.clone(),
            },
            "ese orden también funciona y no está declarado: añade esas líneas a `libres`",
        );
        lista.push(Trabajo { al_azar, ..trabajo });
    };
    for orden in &intercambios {
        no_declarado(orden, false);
    }
    // Y otros muchos al azar, siempre los mismos: la semilla es el propio código.
    if !t.exhaustivo {
        for orden in ordenes_al_azar(&identidad, &moviles, codigo) {
            no_declarado(&orden, true);
        }
    }
}

/// Hasta [`ORDENES_AL_AZAR`] formas distintas de barajar las líneas que se mueven.
fn ordenes_al_azar(identidad: &[usize], moviles: &[usize], codigo: &str) -> BTreeSet<Vec<usize>> {
    let mut azar = codigo
        .bytes()
        .fold(moviles.len() as u64, |s, b| siguiente(s ^ u64::from(b)));
    let mut ordenes = BTreeSet::new();
    // Con pocas líneas se repiten enseguida: por eso se cuentan los intentos y no los hallados.
    for _ in 0..ORDENES_AL_AZAR {
        let mut barajadas = moviles.to_vec();
        for i in (1..barajadas.len()).rev() {
            azar = siguiente(azar);
            barajadas.swap(i, (azar % (i as u64 + 1)) as usize);
        }
        let mut orden = identidad.to_vec();
        for (destino, origen) in moviles.iter().zip(&barajadas) {
            orden[*destino] = *origen;
        }
        ordenes.insert(orden);
    }
    ordenes
}

/// Plan 6.8.4.
const ORDENES_AL_AZAR: usize = 200;

/// Un número que parece al azar a partir del anterior (*splitmix64*).
fn siguiente(semilla: u64) -> u64 {
    let mut z = semilla.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn permutaciones(elementos: &[usize]) -> Vec<Vec<usize>> {
    if elementos.len() <= 1 {
        return vec![elementos.to_vec()];
    }
    let mut todas = Vec::new();
    for (i, primero) in elementos.iter().enumerate() {
        let mut resto = elementos.to_vec();
        resto.remove(i);
        for mut p in permutaciones(&resto) {
            p.insert(0, *primero);
            todas.push(p);
        }
    }
    todas
}

/// `[1, 2, 4, 3, 5]` → «líneas 4 y 5 intercambiadas» de forma legible.
fn describir_orden(orden: &[usize]) -> String {
    let movidas: Vec<String> = orden
        .iter()
        .enumerate()
        .filter(|(i, o)| i != *o)
        .map(|(i, o)| format!("{}←{}", i + 1, o + 1))
        .collect();
    movidas.join(",")
}

// ---------------------------------------------------------------------------------------------
// 10. Comparar con lo declarado
// ---------------------------------------------------------------------------------------------

/// Lo que pasó, en palabras: «no compila: E0382 en la línea 5».
pub fn describir(hecho: &Hecho) -> String {
    if let Some(fallo) = &hecho.fallo
        && hecho.taller.is_none()
        && !hecho.compila
        && hecho.diagnosticos.is_empty()
    {
        return format!("no se pudo compilar ({fallo})");
    }
    if !hecho.compila {
        let de_otro_archivo = hecho
            .diagnosticos
            .iter()
            .filter(|d| d.es_error())
            .find_map(|d| d.archivo.as_deref());
        let donde = match de_otro_archivo {
            Some(archivo) => format!(" (el error está en {archivo})"),
            None => String::new(),
        };
        return format!(
            "no compila: {}{donde}",
            lista_errores(&errores_reales(hecho))
        );
    }
    match &hecho.taller {
        None => "compila".into(),
        Some(c) => describir_corrida(c),
    }
}

fn describir_corrida(c: &Corrida) -> String {
    match &c.fin {
        FinPrograma::Termina => format!("compila e imprime {}", en_una_linea(&c.salida)),
        FinPrograma::Panico { mensaje, linea, .. } => format!(
            "entra en pánico en la línea {} («{mensaje}») tras imprimir {}",
            linea.map(|l| l.to_string()).unwrap_or("?".into()),
            en_una_linea(&c.salida)
        ),
        FinPrograma::Codigo { codigo } => format!("termina con el código {codigo}"),
        FinPrograma::SinTiempo => "no termina: se cortó a los 2 segundos".into(),
        FinPrograma::EsperaEntrada => "se queda esperando a que se escriba algo".into(),
        FinPrograma::PilaAgotada => "agota la pila".into(),
        FinPrograma::SinMemoria => "se queda sin memoria".into(),
        FinPrograma::SalidaDemasiadoLarga => "escribe más de 64 KB".into(),
        FinPrograma::Otro { detalle } => format!("termina de forma rara ({detalle})"),
    }
}

fn errores_reales(hecho: &Hecho) -> BTreeSet<(String, u32)> {
    hecho
        .diagnosticos
        .iter()
        .filter(|d| d.es_error())
        .map(|d| (d.codigo_o_sintaxis(), d.linea.unwrap_or(0)))
        .collect()
}

fn avisos_reales(hecho: &Hecho) -> BTreeSet<String> {
    hecho
        .diagnosticos
        .iter()
        .filter(|d| d.es_aviso())
        .map(|d| d.codigo.clone().unwrap_or_else(|| d.mensaje.clone()))
        .collect()
}

fn lista_errores(errores: &BTreeSet<(String, u32)>) -> String {
    if errores.is_empty() {
        return "ningún error".into();
    }
    errores
        .iter()
        .map(|(c, l)| format!("{c} en la línea {l}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// ¿Funciona como la correcta? Compila, termina y da esa salida.
fn funciona(hecho: &Hecho, salida: &str) -> bool {
    hecho.compila
        && hecho
            .taller
            .as_ref()
            .is_some_and(|c| c.fin == FinPrograma::Termina && misma_salida(&c.salida, salida))
}

fn comparar(reto: &RetoLeido, trabajo: &Trabajo, hecho: &Hecho, problemas: &mut Problemas) {
    let ruta = reto.ruta.as_str();
    let campo = trabajo.campo.as_str();
    if let Some(fallo) = &hecho.fallo {
        problemas.error(ruta, campo, format!("«{}»: {fallo}", trabajo.nombre));
        return;
    }
    match &trabajo.espera {
        Espera::Declarado {
            declarado,
            determinista,
        } => {
            for mensaje in comparar_declarado(declarado, *determinista, hecho) {
                let prefijo =
                    if [nombres::ORIGINAL, nombres::CHULETA].contains(&trabajo.nombre.as_str()) {
                        String::new()
                    } else {
                        format!("«{}»: ", nombre_corto(&trabajo.nombre))
                    };
                problemas.error(ruta, campo, format!("{prefijo}{mensaje}"));
            }
        }
        Espera::Correcta { salida } => {
            if !funciona(hecho, salida) {
                problemas.error(
                    ruta,
                    campo,
                    format!(
                        "«{}» tendría que compilar e imprimir {}, pero {}",
                        nombre_corto(&trabajo.nombre),
                        en_una_linea(salida),
                        describir(hecho)
                    ),
                );
            } else if let Some(mensaje) = determinismo(hecho) {
                problemas.error(
                    ruta,
                    campo,
                    format!("«{}»: {mensaje}", nombre_corto(&trabajo.nombre)),
                );
            }
        }
        Espera::Incorrecta { salida_correcta } => {
            if funciona(hecho, salida_correcta) {
                problemas.error(
                    ruta,
                    campo,
                    format!(
                        "«{}» también funciona: compila e imprime la salida correcta. {}",
                        nombre_corto(&trabajo.nombre),
                        trabajo.consejo
                    ),
                );
            }
        }
        Espera::Compila => {
            if !hecho.compila {
                problemas.error(
                    ruta,
                    campo,
                    format!(
                        "«{}» está clasificado, pero no compila ({}): quítalo de mejor, validos o desaconsejados",
                        nombre_corto(&trabajo.nombre),
                        lista_errores(&errores_reales(hecho))
                    ),
                );
            }
        }
        Espera::NoCompila => {
            if hecho.compila {
                problemas.error(
                    ruta,
                    campo,
                    format!(
                        "«{}» compila: clasifícalo como válido o desaconsejado",
                        nombre_corto(&trabajo.nombre)
                    ),
                );
            }
        }
    }
}

fn nombre_corto(nombre: &str) -> String {
    nombre.to_string()
}

/// Contrasta un programa con lo que se declara de él. Devuelve un mensaje por cada diferencia.
pub fn comparar_declarado(d: &Declarado, determinista: bool, hecho: &Hecho) -> Vec<String> {
    let mut mensajes = Vec::new();
    let Some(resultado) = d.resultado else {
        return mensajes;
    };
    let real = if !hecho.compila {
        Resultado::NoCompila
    } else {
        match hecho.taller.as_ref().map(|c| &c.fin) {
            Some(FinPrograma::Panico { .. }) => Resultado::Panico,
            Some(FinPrograma::Termina) | None => Resultado::Compila,
            Some(_) => {
                mensajes.push(format!(
                    "declaras «{}», pero {}",
                    resultado.nombre(),
                    describir(hecho)
                ));
                return mensajes;
            }
        }
    };
    if real != resultado {
        mensajes.push(format!(
            "declaras `resultado = \"{}\"`, pero {}",
            resultado.nombre(),
            describir(hecho)
        ));
        return mensajes;
    }

    if resultado == Resultado::NoCompila
        && let Some((archivo, d)) = hecho
            .diagnosticos
            .iter()
            .filter(|d| d.es_error())
            .find_map(|d| Some((d.archivo.as_ref()?, d)))
    {
        mensajes.push(format!(
            "rustc da {} en {archivo}: el error de un reto tiene que estar en src/main.rs, que es lo que se ve",
            d.codigo_o_sintaxis()
        ));
        return mensajes;
    }
    if resultado == Resultado::NoCompila {
        let reales = errores_reales(hecho);
        let declarados: BTreeSet<(String, u32)> = d
            .errores
            .iter()
            .map(|e| (e.codigo.clone(), e.linea))
            .collect();
        if reales != declarados {
            let mismo_codigo_otra_linea = reales.len() == 1
                && declarados.len() == 1
                && reales.iter().next().map(|r| &r.0) == declarados.iter().next().map(|d| &d.0);
            if mismo_codigo_otra_linea {
                let (codigo, linea) = reales.iter().next().expect("uno");
                let (_, declarada) = declarados.iter().next().expect("uno");
                mensajes.push(format!(
                    "rustc da {codigo} en la línea {linea}, pero declaras la línea {declarada} (la línea es la de la marca ^^^ principal)"
                ));
            } else {
                mensajes.push(format!(
                    "rustc da {}, pero declaras {}. Los errores se declaran exactos: ni falta ni sobra ninguno",
                    lista_errores(&reales),
                    lista_errores(&declarados)
                ));
            }
        }
    }

    if let Some(avisos) = &d.avisos {
        let reales = avisos_reales(hecho);
        let declarados: BTreeSet<String> = avisos.iter().cloned().collect();
        for sobra in reales.difference(&declarados) {
            let linea = hecho
                .diagnosticos
                .iter()
                .find(|x| x.es_aviso() && x.codigo.as_deref().unwrap_or(&x.mensaje) == sobra)
                .and_then(|x| x.linea)
                .map(|l| format!(" (línea {l})"))
                .unwrap_or_default();
            mensajes.push(format!(
                "rustc da el aviso {sobra}{linea} y no está declarado: arregla el código o añádelo a `avisos` y explícalo"
            ));
        }
        for falta in declarados.difference(&reales) {
            mensajes.push(format!("declaras el aviso {falta}, pero rustc no lo da"));
        }
    }

    if matches!(resultado, Resultado::Compila | Resultado::Panico)
        && let (Some(declarada), Some(corrida)) = (&d.salida, &hecho.taller)
        && !misma_salida(declarada, &corrida.salida)
    {
        mensajes.push(diferencia_salida(declarada, &corrida.salida));
    }

    if resultado == Resultado::Panico
        && let (
            Some(panico),
            Some(Corrida {
                fin: FinPrograma::Panico { mensaje, linea, .. },
                ..
            }),
        ) = (&d.panico, &hecho.taller)
    {
        if *linea != Some(panico.linea) {
            mensajes.push(format!(
                "el pánico es en la línea {}, pero declaras la {}",
                linea.map(|l| l.to_string()).unwrap_or("?".into()),
                panico.linea
            ));
        }
        if mensaje.trim() != panico.mensaje.trim() {
            mensajes.push(format!(
                "el mensaje del pánico es «{mensaje}», pero declaras «{}»",
                panico.mensaje
            ));
        }
    }

    if determinista && let Some(mensaje) = determinismo(hecho) {
        mensajes.push(mensaje);
    }
    mensajes
}

/// En nativo, las tres ejecuciones dan lo mismo, y lo mismo que en el taller (6.8.5).
pub(super) fn determinismo(hecho: &Hecho) -> Option<String> {
    let taller = hecho.taller.as_ref()?;
    let primera = hecho.nativo.first()?;
    if hecho
        .nativo
        .iter()
        .any(|c| normalizar_salida(&c.salida) != normalizar_salida(&primera.salida))
    {
        return Some(
            "la salida cambia entre ejecuciones (¿un HashMap recorrido en orden?): ordénala o usa BTreeMap"
                .into(),
        );
    }
    if !misma_salida(&primera.salida, &taller.salida) || !mismo_fin(&primera.fin, &taller.fin) {
        return Some(format!(
            "este programa no imprime lo mismo en el taller que en la terminal: en el taller {}, y en la terminal {}",
            describir_corrida(taller),
            describir_corrida(primera)
        ));
    }
    None
}

fn mismo_fin(a: &FinPrograma, b: &FinPrograma) -> bool {
    match (a, b) {
        (
            FinPrograma::Panico {
                mensaje: m1,
                linea: l1,
                ..
            },
            FinPrograma::Panico {
                mensaje: m2,
                linea: l2,
                ..
            },
        ) => m1.trim() == m2.trim() && l1 == l2,
        _ => a == b,
    }
}

/// «la salida real es ..., pero declaras ...», señalando la primera línea distinta.
fn diferencia_salida(declarada: &str, real: &str) -> String {
    let d = normalizar_salida(declarada);
    let r = normalizar_salida(real);
    let primera = (0..d.len().max(r.len())).find(|i| d.get(*i) != r.get(*i));
    let detalle = match primera {
        Some(i) => format!(
            " (línea {} de la salida: rustc imprime «{}» y declaras «{}»)",
            i + 1,
            r.get(i).map(String::as_str).unwrap_or("(nada)"),
            d.get(i).map(String::as_str).unwrap_or("(nada)")
        ),
        None => String::new(),
    };
    format!(
        "la salida real es {}, pero declaras {}{detalle}",
        en_una_linea(real),
        en_una_linea(declarada)
    )
}

// ---------------------------------------------------------------------------------------------
// Formato y leer la ficha
// ---------------------------------------------------------------------------------------------

/// La primera línea que `rustfmt` cambiaría, y cómo la dejaría. Ninguna si está bien.
pub(super) fn linea_sin_formato(
    rustfmt: &Path,
    programa: &str,
) -> Result<Option<(usize, String)>, String> {
    let formateado = ejecucion::formatear(rustfmt, programa)?;
    if formateado == programa {
        return Ok(None);
    }
    let original: Vec<&str> = programa.lines().collect();
    let nuevo: Vec<&str> = formateado.lines().collect();
    let i = (0..original.len().max(nuevo.len()))
        .find(|i| original.get(*i) != nuevo.get(*i))
        .unwrap_or(0);
    let quedaria = nuevo.get(i).copied().unwrap_or_default();
    Ok(Some((i + 1, quedaria.to_string())))
}

fn comprobar_formato(reto: &RetoLeido, entorno: &Entorno, problemas: &mut Problemas) {
    let f = &reto.fuente;
    let pide_formato = f.verificacion.as_ref().is_none_or(|v| v.rustfmt);
    let Some(rustfmt) = &entorno.rustfmt else {
        if pide_formato && f.codigo.is_some() {
            problemas.aviso(
                &reto.ruta,
                "codigo",
                "no se comprobó el formato: falta rustfmt (rustup component add rustfmt)",
            );
        }
        return;
    };
    let mut programas: Vec<(&str, String)> = Vec::new();
    if pide_formato && let Ok(Some(canonico)) = codigo_canonico(f) {
        programas.push(("codigo", canonico));
    }
    for pista in &f.pistas {
        if let Some(codigo) = &pista.codigo {
            programas.push(("[[pistas]] chuleta.codigo", codigo.clone()));
        }
    }
    for (campo, programa) in programas {
        match linea_sin_formato(rustfmt, &programa) {
            Ok(None) => {}
            Ok(Some((linea, quedaria))) => problemas.error(
                &reto.ruta,
                campo,
                format!(
                    "no tiene el formato de rustfmt (max_width = 72): la línea {linea} quedaría «{quedaria}». Si el reto trata del formato, pon `rustfmt = false` y `motivo_formato` en [verificacion]"
                ),
            ),
            Err(error) => problemas.aviso(
                &reto.ruta,
                campo,
                format!("rustfmt no pudo con este código: {error}"),
            ),
        }
    }
}

fn comprobar_ficha(reto: &RetoLeido, ficha: &LeerFicha, hecho: &Hecho, problemas: &mut Problemas) {
    let errores: Vec<_> = hecho.diagnosticos.iter().filter(|d| d.es_error()).collect();
    if errores.is_empty() {
        problemas.error(
            &reto.ruta,
            "[leer_ficha].de",
            format!("{} compila: no hay ficha del Escribano que leer", ficha.de),
        );
        return;
    }
    for (n, pregunta) in ficha.preguntas.iter().enumerate() {
        let campo = format!("[leer_ficha].preguntas[{n}]");
        match pregunta.tipo {
            TipoPregunta::Codigo => {
                if errores[0].codigo.is_none() {
                    problemas.error(
                        &reto.ruta,
                        &campo,
                        "el error es de sintaxis y no tiene código",
                    );
                }
            }
            TipoPregunta::LineaPrincipal => {}
            TipoPregunta::LineaDeEtiqueta => {
                let etiqueta = pregunta.etiqueta.as_deref().unwrap_or("");
                if !errores.iter().any(|d| d.texto.contains(etiqueta)) {
                    problemas.error(
                        &reto.ruta,
                        &campo,
                        format!(
                            "la ficha de {} no tiene la etiqueta «{etiqueta}»: copia el texto tal cual de la instantánea",
                            ficha.de
                        ),
                    );
                }
            }
            TipoPregunta::QueProponeHelp => {
                if !errores.iter().any(|d| d.texto.contains("help:")) {
                    problemas.error(
                        &reto.ruta,
                        &campo,
                        format!("la ficha de {} no tiene ningún `help:`", ficha.de),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_permutaciones_salen_todas() {
        assert_eq!(permutaciones(&[1, 2, 3]).len(), 6);
    }

    #[test]
    fn la_diferencia_de_salida_dice_la_linea() {
        let m = diferencia_salida("Dentro: 10\nFuera: 10\n", "Dentro: 10\nFuera: 5\n");
        assert!(m.contains("línea 2 de la salida"), "{m}");
        assert!(m.contains("«Fuera: 5»"), "{m}");
    }
}
