//! Ejecutar el programa compilado dentro de wasmtime (plan 6.10.5).
//!
//! El `Engine` se crea una vez con combustible e interrupción por época; el módulo se compila una
//! vez; cada prueba usa un `Store` nuevo, con entrada y salidas en tuberías de memoria, el número
//! de prueba como argumento, sin variables de entorno, sin carpetas y sin red, 64 MB de memoria y
//! relojes y azar fijados (una prueba no falla «a veces»).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use wasmtime::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap};
use wasmtime_wasi::p1::WasiP1Ctx;
use wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe};
use wasmtime_wasi::{HostMonotonicClock, HostWallClock, I32Exit, WasiCtxBuilder};

use crate::informe::ResultadoPrueba;

/// Límites de cada prueba (canon d.17).
pub const SALIDA_MAXIMA: usize = 64 * 1024;
pub const MEMORIA_MAXIMA: usize = 64 * 1024 * 1024;
/// La época avanza cada 100 ms. Con 19, una prueba se corta entre 1,8 y 1,9 s más lo que tarde en
/// arrancar la instancia: dentro de los 2 s del canon.
const TICK: Duration = Duration::from_millis(100);
const EPOCAS_POR_PRUEBA: u64 = 19;
/// Combustible de reserva, por si la época fallara: de sobra para cualquier reto honrado.
const COMBUSTIBLE: u64 = 20_000_000_000;

struct Estado {
    wasi: WasiP1Ctx,
    limites: StoreLimits,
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
        let inicio = Instant::now();
        let stdout = MemoryOutputPipe::new(SALIDA_MAXIMA);
        let stderr = MemoryOutputPipe::new(SALIDA_MAXIMA);
        let wasi = WasiCtxBuilder::new()
            .stdin(MemoryInputPipe::new(Vec::<u8>::new()))
            .stdout(stdout.clone())
            .stderr(stderr.clone())
            .args(&["golpe".to_string(), n.to_string()])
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
        if let Err(e) = store.set_fuel(COMBUSTIBLE) {
            return ResultadoPrueba::Otro {
                detalle: e.to_string(),
            };
        }
        store.set_epoch_deadline(EPOCAS_POR_PRUEBA);
        store.epoch_deadline_trap();

        let mut linker: Linker<Estado> = Linker::new(&self.engine);
        if let Err(e) =
            wasmtime_wasi::p1::add_to_linker_sync(&mut linker, |estado| &mut estado.wasi)
        {
            return ResultadoPrueba::Otro {
                detalle: e.to_string(),
            };
        }
        let resultado = linker
            .instantiate(&mut store, modulo)
            .and_then(|instancia| instancia.get_typed_func::<(), ()>(&mut store, "_start"))
            .and_then(|inicio_wasm| inicio_wasm.call(&mut store, ()));
        let ms = inicio.elapsed().as_millis() as u64;

        let salida = String::from_utf8_lossy(&stdout.contents()).into_owned();
        let errores = String::from_utf8_lossy(&stderr.contents()).into_owned();
        clasificar(resultado, &salida, &errores, ficha, ms)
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

/// `thread 'main' panicked at main.rs:3:5:\nmensaje` → el mensaje entero y la línea.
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
