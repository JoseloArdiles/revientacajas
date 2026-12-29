//! Ejecutar el programa compilado dentro de wasmtime (plan 6.10.5).
//!
//! El `Engine` se crea una vez con combustible e interrupción por época; el módulo se compila una
//! vez; cada prueba usa un `Store` nuevo, con entrada y salidas en tuberías de memoria, el número
//! de prueba como argumento, sin variables de entorno, sin carpetas y sin red, 64 MB de memoria y
//! relojes y azar fijados (una prueba no falla «a veces»).
//!
//! La única excepción son las [`Capacidades`] que declara un reto (la fase 5 del Banco Central,
//! «El chivato»): una carpeta temporal **nueva**, solo con los archivos declarados y abierta de
//! solo lectura, y las variables de entorno declaradas, nada más (plan 6.10.8).

use std::collections::BTreeMap;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use wasmtime::{
    Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap, UpdateDeadline,
};
use wasmtime_wasi::p1::WasiP1Ctx;
use wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe};
use wasmtime_wasi::{FsPerms, HostMonotonicClock, HostWallClock, I32Exit, WasiCtxBuilder};

use serde::{Deserialize, Serialize};

use crate::entrada::{EntradaViva, FaltaEntrada};
use crate::informe::ResultadoPrueba;
use crate::turnos::Testigo;

/// Límites de cada prueba (canon d.17).
pub const SALIDA_MAXIMA: usize = 64 * 1024;
pub const MEMORIA_MAXIMA: usize = 64 * 1024 * 1024;
/// La época avanza cada 20 ms. En cada aviso se mira la **hora real** que lleva la prueba, en lugar
/// de contar avisos: si el equipo va cargado, el hilo del reloj puede despertarse tarde y 19 avisos
/// de 100 ms llegaron a durar 2,02 s en la CI de GitHub. Así el corte llega a los 1,8 s más, como
/// mucho, el retraso de un aviso.
const TICK: Duration = Duration::from_millis(20);
/// Tiempo máximo de una prueba (canon d.17: 2 s), con margen para el último aviso.
pub const TIEMPO_POR_PRUEBA: Duration = Duration::from_millis(1_800);
/// Lo más que puede pedir un reto para cada prueba (`tiempo_por_prueba_ms`).
pub const TIEMPO_MAXIMO_DE_RETO: Duration = Duration::from_secs(5);
/// Lo que se descuenta al tiempo de un reto para que el corte llegue antes de que se cumpla.
const MARGEN: Duration = Duration::from_millis(200);
/// Combustible de reserva, por si la época fallara: de sobra para cualquier reto honrado.
const COMBUSTIBLE: u64 = 20_000_000_000;

struct Estado {
    wasi: WasiP1Ctx,
    limites: StoreLimits,
}

/// Lo que dejó una instancia al terminar: cómo acabó, lo que escribió y cuánto tardó.
struct Corrida {
    resultado: wasmtime::Result<()>,
    salida: String,
    errores: String,
    ms: u64,
}

/// Cómo terminó un programa ejecutado con su propio `main`, sin arnés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum FinPrograma {
    /// `main` llegó al final (o el programa llamó a `std::process::exit(0)`).
    Termina,
    /// El programa llamó a `std::process::exit` con un código distinto de 0.
    Codigo { codigo: i32 },
    /// Pánico: el mensaje entero (sin la línea `thread 'main' panicked at`) y dónde.
    Panico {
        mensaje: String,
        linea: Option<u32>,
        #[serde(default)]
        archivo: Option<String>,
    },
    /// Ha pedido una línea que todavía no se ha escrito ([`crate::entrada`]).
    EsperaEntrada,
    /// Se cortó al pasar el tiempo máximo (unos 2 s).
    SinTiempo,
    /// Recursión sin fin u otra forma de agotar la pila.
    PilaAgotada,
    /// Pidió más memoria de la permitida (64 MB).
    SinMemoria,
    /// Escribió más de 64 KB.
    SalidaDemasiadoLarga,
    /// Terminó de otra forma que el taller no reconoce.
    Otro { detalle: String },
}

/// Lo que hizo un programa completo: su salida estándar, su salida de error y cómo acabó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Ejecucion {
    pub salida: String,
    pub errores: String,
    pub fin: FinPrograma,
    pub ms: u64,
}

/// Lo que un reto deja ver al programa del jugador (el `[escribir.capacidades]` del TOML, 6.10.8).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capacidades {
    /// Nombre del archivo → su contenido. Los copia el taller desde el contenido del juego,
    /// **nunca** del disco del jugador. Solo nombres sueltos, sin carpetas.
    #[serde(default)]
    pub archivos: BTreeMap<String, String>,
    /// Las variables de entorno que verá el programa. Ninguna más: ni `PATH` ni `USERPROFILE`.
    #[serde(default)]
    pub entorno: BTreeMap<String, String>,
}

impl Capacidades {
    /// Un nombre de archivo admitido: sin carpetas, sin unidades y sin `..`. Así un reto mal
    /// escrito tampoco puede hacer que el taller escriba fuera de su carpeta temporal.
    fn nombre_valido(nombre: &str) -> bool {
        !nombre.is_empty()
            && nombre != "."
            && nombre != ".."
            && !nombre.contains(['/', '\\', ':', '\0'])
    }
}

/// Una copia comparte el mismo motor: los módulos cargados con una valen en la otra.
#[derive(Clone)]
pub struct Ejecutor {
    engine: Engine,
    tiempo: Duration,
    testigo: Testigo,
}

/// Cómo se acaba la entrada de un programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlAcabar {
    /// Como con `cargo run < archivo.txt`: el programa lee «fin».
    Fin,
    /// Se corta: falta que alguien escriba.
    Esperar,
}

impl Ejecutor {
    pub fn nuevo() -> Result<Ejecutor, String> {
        let mut config = Config::new();
        config.consume_fuel(true).epoch_interruption(true);
        let engine =
            Engine::new(&config).map_err(|e| format!("No se pudo preparar wasmtime: {e}"))?;
        Ok(Ejecutor {
            engine,
            tiempo: TIEMPO_POR_PRUEBA,
            testigo: Testigo::default(),
        })
    }

    /// Con otro tiempo máximo por prueba, el que declara un reto. Nunca más de 5 s (canon d.17).
    pub fn con_tiempo(mut self, tiempo: Duration) -> Ejecutor {
        self.tiempo = tiempo
            .min(TIEMPO_MAXIMO_DE_RETO)
            .saturating_sub(MARGEN)
            .max(MARGEN);
        self
    }

    /// Para poder parar lo que esté corriendo. La prueba cortada sale como «sin tiempo»: quien la
    /// lanzó mira el testigo para saber que fue a propósito.
    pub fn con_testigo(mut self, testigo: Testigo) -> Ejecutor {
        self.testigo = testigo;
        self
    }

    pub fn cargar(&self, wasm: &[u8]) -> Result<Module, String> {
        Module::new(&self.engine, wasm)
            .map_err(|e| format!("wasmtime no pudo cargar el programa: {e}"))
    }

    /// Ejecuta la prueba `n` en una instancia nueva.
    pub fn ejecutar_prueba(&self, modulo: &Module, n: usize, ficha: &str) -> ResultadoPrueba {
        match self.correr(modulo, vec![n.to_string()]) {
            Ok(corrida) => clasificar(
                corrida.resultado,
                &corrida.salida,
                &corrida.errores,
                ficha,
                corrida.ms,
            ),
            Err(detalle) => ResultadoPrueba::Otro { detalle },
        }
    }

    /// Ejecuta un programa completo **con su propio `main`** (sin arnés) y devuelve lo que
    /// escribió tal cual, sin tocar. Lo usa `cargo xtask contenido --verificar` para comprobar la
    /// salida que declara un reto. Mismos límites que una prueba: tiempo, memoria y 64 KB.
    pub fn ejecutar_programa(
        &self,
        modulo: &Module,
        entrada: &str,
        argumentos: &[String],
    ) -> Ejecucion {
        self.ejecutar_programa_con(modulo, entrada, argumentos, &Capacidades::default())
    }

    /// Como [`Ejecutor::ejecutar_programa`], pero con las capacidades que declara el reto: una
    /// carpeta temporal nueva con sus archivos, abierta de **solo lectura** como la carpeta actual
    /// del programa (`.`), y sus variables de entorno. La carpeta se borra al terminar.
    pub fn ejecutar_programa_con(
        &self,
        modulo: &Module,
        entrada: &str,
        argumentos: &[String],
        capacidades: &Capacidades,
    ) -> Ejecucion {
        let entrada = (entrada.as_bytes().to_vec(), AlAcabar::Fin);
        self.contar(self.correr_con(modulo, entrada, argumentos.to_vec(), capacidades))
    }

    /// Ejecuta un programa que se juega línea a línea: si pide más de lo que hay en `escrito`, se
    /// corta con [`FinPrograma::EsperaEntrada`] ([`crate::entrada`]).
    pub fn ejecutar_conversando(
        &self,
        modulo: &Module,
        escrito: &str,
        argumentos: &[String],
    ) -> Ejecucion {
        let entrada = (escrito.as_bytes().to_vec(), AlAcabar::Esperar);
        let nada = Capacidades::default();
        self.contar(self.correr_con(modulo, entrada, argumentos.to_vec(), &nada))
    }

    /// Lo que se cuenta de un programa con su propio `main`.
    fn contar(&self, resultado: Result<Corrida, String>) -> Ejecucion {
        match resultado {
            Ok(corrida) => {
                let fin = clasificar_programa(corrida.resultado, &corrida.salida, &corrida.errores);
                Ejecucion {
                    salida: corrida.salida,
                    errores: corrida.errores,
                    fin,
                    ms: corrida.ms,
                }
            }
            Err(detalle) => Ejecucion {
                salida: String::new(),
                errores: String::new(),
                fin: FinPrograma::Otro { detalle },
                ms: 0,
            },
        }
    }

    /// Ejecuta la prueba `n` del arnés propio (las `#[test]` del jugador) en una instancia nueva y
    /// dice cómo acabó con las mismas reglas que las pruebas del reto. Decidir si eso es «pasa» o
    /// «falla» depende de si la prueba esperaba un pánico, y lo hace [`crate::propias`].
    pub(crate) fn ejecutar_prueba_propia(
        &self,
        modulo: &Module,
        n: usize,
        ficha: &str,
    ) -> ResultadoPrueba {
        match self.correr(modulo, vec![n.to_string()]) {
            Ok(corrida) => {
                // `Err(e)` de una prueba que devuelve `Result`: el arnés escribe «ficha error ...».
                let marca = format!("{ficha} error ");
                if let Some(linea) = corrida.salida.lines().find(|l| l.starts_with(&marca)) {
                    return ResultadoPrueba::Falla {
                        obtenido: linea[marca.len()..].to_string(),
                        esperado: "Ok(())".into(),
                    };
                }
                clasificar(
                    corrida.resultado,
                    &corrida.salida,
                    &corrida.errores,
                    ficha,
                    corrida.ms,
                )
            }
            Err(detalle) => ResultadoPrueba::Otro { detalle },
        }
    }

    /// Crea una instancia nueva con sus límites, sin entrada ni capacidades, y la ejecuta.
    fn correr(&self, modulo: &Module, argumentos: Vec<String>) -> Result<Corrida, String> {
        let nada = (Vec::new(), AlAcabar::Fin);
        self.correr_con(modulo, nada, argumentos, &Capacidades::default())
    }

    /// Crea una instancia nueva con sus límites, la ejecuta y recoge lo que escribió.
    fn correr_con(
        &self,
        modulo: &Module,
        (entrada, al_acabar): (Vec<u8>, AlAcabar),
        argumentos: Vec<String>,
        capacidades: &Capacidades,
    ) -> Result<Corrida, String> {
        let inicio = Instant::now();
        let stdout = MemoryOutputPipe::new(SALIDA_MAXIMA);
        let stderr = MemoryOutputPipe::new(SALIDA_MAXIMA);
        // El primer argumento de un programa es siempre su nombre, como en la terminal.
        let mut args = vec!["golpe".to_string()];
        args.extend(argumentos);
        let mut constructor = WasiCtxBuilder::new();
        // La carpeta vive hasta el final de esta función: al soltarla, se borra.
        let _carpeta = if capacidades.archivos.is_empty() {
            None
        } else {
            let carpeta = tempfile::Builder::new()
                .prefix("revientacajas-capacidades-")
                .tempdir()
                .map_err(|e| format!("No se pudo crear la carpeta del reto: {e}"))?;
            for (nombre, contenido) in &capacidades.archivos {
                if !Capacidades::nombre_valido(nombre) {
                    return Err(format!("Nombre de archivo no válido en el reto: {nombre}"));
                }
                std::fs::write(carpeta.path().join(nombre), contenido)
                    .map_err(|e| format!("No se pudo preparar {nombre}: {e}"))?;
            }
            // `.`: el programa abre `radio-policia.txt` como en la carpeta de su proyecto.
            // `ReadOnly`: ni crear, ni escribir, ni borrar, ni cambiar nada dentro.
            constructor
                .preopened_dir(carpeta.path(), ".", FsPerms::ReadOnly)
                .map_err(|e| format!("No se pudo abrir la carpeta del reto: {e}"))?;
            Some(carpeta)
        };
        match al_acabar {
            AlAcabar::Fin => constructor.stdin(MemoryInputPipe::new(entrada)),
            AlAcabar::Esperar => constructor.stdin(EntradaViva::nueva(entrada)),
        };
        let wasi = constructor
            .envs(
                &capacidades
                    .entorno
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect::<Vec<_>>(),
            )
            .stdout(stdout.clone())
            .stderr(stderr.clone())
            .args(&args)
            .wall_clock(RelojFijo)
            .monotonic_clock(RelojFijo)
            .insecure_random_seed(0x5245_5649_454e_5441)
            .secure_random(wasmtime_wasi::Deterministic::new(vec![7; 64]))
            .allow_tcp(false)
            .allow_udp(false)
            .allow_ip_name_lookup(false)
            .build_p1();
        let limites = StoreLimitsBuilder::new()
            .memory_size(MEMORIA_MAXIMA)
            .instances(1)
            .build();
        let mut store = Store::new(&self.engine, Estado { wasi, limites });
        store.limiter(|estado| &mut estado.limites);
        store.set_fuel(COMBUSTIBLE).map_err(|e| e.to_string())?;
        // En cada aviso del reloj: ¿ha pasado ya el tiempo de la prueba? Si no, otro aviso más.
        store.set_epoch_deadline(1);
        let (tiempo, testigo) = (self.tiempo, self.testigo.clone());
        store.epoch_deadline_callback(move |_| {
            if inicio.elapsed() >= tiempo || testigo.parado() {
                Ok(UpdateDeadline::Interrupt)
            } else {
                Ok(UpdateDeadline::Continue(1))
            }
        });

        let mut linker: Linker<Estado> = Linker::new(&self.engine);
        wasmtime_wasi::p1::add_to_linker_sync(&mut linker, |estado| &mut estado.wasi)
            .map_err(|e| e.to_string())?;
        // Un hilo avanza la época mientras corre el programa. Al soltar `seguir`, para.
        let (seguir, parar) = mpsc::channel::<()>();
        let motor = self.engine.clone();
        std::thread::spawn(move || {
            while parar.recv_timeout(TICK) == Err(RecvTimeoutError::Timeout) {
                motor.increment_epoch();
            }
        });
        let resultado = linker
            .instantiate(&mut store, modulo)
            .and_then(|instancia| instancia.get_typed_func::<(), ()>(&mut store, "_start"))
            .and_then(|inicio_wasm| inicio_wasm.call(&mut store, ()));
        drop(seguir);
        let ms = inicio.elapsed().as_millis() as u64;

        Ok(Corrida {
            resultado,
            salida: String::from_utf8_lossy(&stdout.contents()).into_owned(),
            errores: String::from_utf8_lossy(&stderr.contents()).into_owned(),
            ms,
        })
    }
}

/// Decide qué pasó a partir de cómo terminó la instancia y de lo que escribió.
fn clasificar(
    resultado: wasmtime::Result<()>,
    salida: &str,
    errores: &str,
    ficha: &str,
    ms: u64,
) -> ResultadoPrueba {
    // Un `comparar` que no coincide deja una línea «ficha fallo obtenido=... esperado=...».
    if let Some(linea) = salida
        .lines()
        .find(|l| l.starts_with(&format!("{ficha} fallo ")))
    {
        let resto = &linea[ficha.len() + " fallo ".len()..];
        let (obtenido, esperado) = resto
            .strip_prefix("obtenido=")
            .and_then(|r| r.split_once(" esperado="))
            .unwrap_or((resto, ""));
        return ResultadoPrueba::Falla {
            obtenido: obtenido.into(),
            esperado: esperado.into(),
        };
    }
    let salida_llena =
        salida.len() >= SALIDA_MAXIMA || errores.contains("failed printing to stdout");
    match resultado {
        Ok(()) if salida.lines().any(|l| l == format!("{ficha} ok")) => {
            ResultadoPrueba::Pasa { ms }
        }
        Ok(()) if salida_llena => ResultadoPrueba::SalidaDemasiadoLarga {
            salida: salida.into(),
        },
        Ok(()) => ResultadoPrueba::Otro {
            detalle: "El programa terminó sin llegar al final de la prueba".into(),
        },
        Err(error) => {
            if let Some(salida_exit) = error.downcast_ref::<I32Exit>() {
                return ResultadoPrueba::Otro {
                    detalle: format!("El programa terminó con el código {}", salida_exit.0),
                };
            }
            if salida_llena {
                return ResultadoPrueba::SalidaDemasiadoLarga {
                    salida: salida.into(),
                };
            }
            if errores.contains("memory allocation of") {
                return ResultadoPrueba::SinMemoria;
            }
            if let Some(mensaje) = mensaje_de_panico(errores) {
                return mensaje;
            }
            match error.downcast_ref::<Trap>() {
                Some(Trap::StackOverflow) => ResultadoPrueba::PilaAgotada,
                Some(Trap::Interrupt) | Some(Trap::OutOfFuel) => ResultadoPrueba::SinTiempo { ms },
                Some(Trap::MemoryOutOfBounds) => ResultadoPrueba::PilaAgotada,
                _ => ResultadoPrueba::Otro {
                    detalle: format!("{error:#}"),
                },
            }
        }
    }
}

/// Decide cómo terminó un programa con su propio `main`. El orden importa: un pánico también
/// termina en una trampa de wasmtime, así que primero se mira lo que escribió.
fn clasificar_programa(
    resultado: wasmtime::Result<()>,
    salida: &str,
    errores: &str,
) -> FinPrograma {
    let salida_llena =
        salida.len() >= SALIDA_MAXIMA || errores.contains("failed printing to stdout");
    let error = match resultado {
        Ok(()) if salida_llena => return FinPrograma::SalidaDemasiadoLarga,
        Ok(()) => return FinPrograma::Termina,
        Err(error) => error,
    };
    if error.downcast_ref::<FaltaEntrada>().is_some() {
        return FinPrograma::EsperaEntrada;
    }
    if let Some(salida_exit) = error.downcast_ref::<I32Exit>() {
        return match salida_exit.0 {
            0 => FinPrograma::Termina,
            codigo => FinPrograma::Codigo { codigo },
        };
    }
    if salida_llena {
        return FinPrograma::SalidaDemasiadoLarga;
    }
    if errores.contains("memory allocation of") {
        return FinPrograma::SinMemoria;
    }
    if let Some(ResultadoPrueba::Panico {
        mensaje,
        linea,
        archivo,
    }) = mensaje_de_panico(errores)
    {
        return FinPrograma::Panico {
            mensaje,
            linea,
            archivo,
        };
    }
    match error.downcast_ref::<Trap>() {
        Some(Trap::StackOverflow) | Some(Trap::MemoryOutOfBounds) => FinPrograma::PilaAgotada,
        Some(Trap::Interrupt) | Some(Trap::OutOfFuel) => FinPrograma::SinTiempo,
        _ => FinPrograma::Otro {
            detalle: format!("{error:#}"),
        },
    }
}

/// `thread 'main' panicked at src/main.rs:3:5:\nmensaje` → el mensaje entero, el archivo y la línea.
/// Un pánico de dentro de la biblioteca estándar no está en el código de quien juega: sin sitio.
fn mensaje_de_panico(errores: &str) -> Option<ResultadoPrueba> {
    let inicio = errores.find("panicked at ")?;
    let tras = &errores[inicio + "panicked at ".len()..];
    let (lugar, mensaje) = tras.split_once('\n').unwrap_or((tras, ""));
    let lugar = lugar.trim_end_matches(':').replace('\\', "/");
    let mut trozos = lugar.split(':');
    let archivo = trozos.next().filter(|a| a.starts_with("src/"));
    let linea = archivo.and_then(|_| trozos.next()?.parse().ok());
    let mensaje = mensaje
        .lines()
        .take_while(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
        .collect::<Vec<_>>()
        .join("\n");
    Some(ResultadoPrueba::Panico {
        mensaje: mensaje.trim().into(),
        linea,
        archivo: archivo.map(String::from),
    })
}

/// Relojes fijos: la hora del programa del jugador siempre es la misma.
struct RelojFijo;

impl HostWallClock for RelojFijo {
    fn resolution(&self) -> Duration {
        Duration::from_millis(1)
    }
    fn now(&self) -> Duration {
        // 1-1-2027 a las 00:00 UTC.
        Duration::from_secs(1_798_761_600)
    }
}

impl HostMonotonicClock for RelojFijo {
    fn resolution(&self) -> u64 {
        1_000_000
    }
    fn now(&self) -> u64 {
        0
    }
}
