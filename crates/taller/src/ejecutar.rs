//! Ejecutar el programa compilado dentro de wasmtime (plan 6.10.5).
//!
//! El `Engine` se crea una vez con combustible e interrupción por época; el módulo se compila una
//! vez; cada prueba usa un `Store` nuevo, con entrada y salidas en tuberías de memoria, el número
//! de prueba como argumento, sin variables de entorno, sin carpetas y sin red, 64 MB de memoria y
//! relojes y azar fijados (una prueba no falla «a veces»).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use wasmtime::{
    Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap, UpdateDeadline,
};
use wasmtime_wasi::p1::WasiP1Ctx;
use wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe};
use wasmtime_wasi::{HostMonotonicClock, HostWallClock, I32Exit, WasiCtxBuilder};

use serde::{Deserialize, Serialize};

use crate::informe::ResultadoPrueba;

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
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum FinPrograma {
    /// `main` llegó al final (o el programa llamó a `std::process::exit(0)`).
    Termina,
    /// El programa llamó a `std::process::exit` con un código distinto de 0.
    Codigo { codigo: i32 },
    /// Pánico: el mensaje entero (sin la línea `thread 'main' panicked at`) y su línea.
    Panico { mensaje: String, linea: Option<u32> },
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
pub struct Ejecucion {
    pub salida: String,
    pub errores: String,
    pub fin: FinPrograma,
    pub ms: u64,
}

pub struct Ejecutor {
    engine: Engine,
    parar_reloj: Arc<AtomicBool>,
}

impl Ejecutor {
    pub fn nuevo() -> Result<Ejecutor, String> {
        let mut config = Config::new();
        config.consume_fuel(true).epoch_interruption(true);
        let engine =
            Engine::new(&config).map_err(|e| format!("No se pudo preparar wasmtime: {e}"))?;
        // Un hilo avanza la época cada 100 ms mientras exista el ejecutor.
        let parar_reloj = Arc::new(AtomicBool::new(false));
        let (motor, parar) = (engine.clone(), parar_reloj.clone());
        std::thread::spawn(move || {
            while !parar.load(Ordering::Relaxed) {
                std::thread::sleep(TICK);
                motor.increment_epoch();
            }
        });
        Ok(Ejecutor {
            engine,
            parar_reloj,
        })
    }

    pub fn cargar(&self, wasm: &[u8]) -> Result<Module, String> {
        Module::new(&self.engine, wasm)
            .map_err(|e| format!("wasmtime no pudo cargar el programa: {e}"))
    }

    /// Ejecuta la prueba `n` en una instancia nueva.
    pub fn ejecutar_prueba(&self, modulo: &Module, n: usize, ficha: &str) -> ResultadoPrueba {
        match self.correr(modulo, Vec::new(), vec![n.to_string()]) {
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
        match self.correr(modulo, entrada.as_bytes().to_vec(), argumentos.to_vec()) {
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

    /// Crea una instancia nueva con sus límites, la ejecuta y recoge lo que escribió.
    fn correr(
        &self,
        modulo: &Module,
        entrada: Vec<u8>,
        argumentos: Vec<String>,
    ) -> Result<Corrida, String> {
        let inicio = Instant::now();
        let stdout = MemoryOutputPipe::new(SALIDA_MAXIMA);
        let stderr = MemoryOutputPipe::new(SALIDA_MAXIMA);
        // El primer argumento de un programa es siempre su nombre, como en la terminal.
        let mut args = vec!["golpe".to_string()];
        args.extend(argumentos);
        let wasi = WasiCtxBuilder::new()
            .stdin(MemoryInputPipe::new(entrada))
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
        store.epoch_deadline_callback(move |_| {
            if inicio.elapsed() >= TIEMPO_POR_PRUEBA {
                Ok(UpdateDeadline::Interrupt)
            } else {
                Ok(UpdateDeadline::Continue(1))
            }
        });

        let mut linker: Linker<Estado> = Linker::new(&self.engine);
        wasmtime_wasi::p1::add_to_linker_sync(&mut linker, |estado| &mut estado.wasi)
            .map_err(|e| e.to_string())?;
        let resultado = linker
            .instantiate(&mut store, modulo)
            .and_then(|instancia| instancia.get_typed_func::<(), ()>(&mut store, "_start"))
            .and_then(|inicio_wasm| inicio_wasm.call(&mut store, ()));
        let ms = inicio.elapsed().as_millis() as u64;

        Ok(Corrida {
            resultado,
            salida: String::from_utf8_lossy(&stdout.contents()).into_owned(),
            errores: String::from_utf8_lossy(&stderr.contents()).into_owned(),
            ms,
        })
    }
}

impl Drop for Ejecutor {
    fn drop(&mut self) {
        self.parar_reloj.store(true, Ordering::Relaxed);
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
    if let Some(ResultadoPrueba::Panico { mensaje, linea }) = mensaje_de_panico(errores) {
        return FinPrograma::Panico { mensaje, linea };
    }
    match error.downcast_ref::<Trap>() {
        Some(Trap::StackOverflow) | Some(Trap::MemoryOutOfBounds) => FinPrograma::PilaAgotada,
        Some(Trap::Interrupt) | Some(Trap::OutOfFuel) => FinPrograma::SinTiempo,
        _ => FinPrograma::Otro {
            detalle: format!("{error:#}"),
        },
    }
}

/// `thread 'main' panicked at src/main.rs:3:5:\nmensaje` → el mensaje entero y la línea.
fn mensaje_de_panico(errores: &str) -> Option<ResultadoPrueba> {
    let inicio = errores.find("panicked at ")?;
    let tras = &errores[inicio + "panicked at ".len()..];
    let (lugar, mensaje) = tras.split_once('\n').unwrap_or((tras, ""));
    let linea = lugar
        .trim_end_matches(':')
        .split(':')
        .nth(1)
        .and_then(|l| l.parse().ok());
    let mensaje = mensaje
        .lines()
        .take_while(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
        .collect::<Vec<_>>()
        .join("\n");
    Some(ResultadoPrueba::Panico {
        mensaje: mensaje.trim().into(),
        linea,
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
