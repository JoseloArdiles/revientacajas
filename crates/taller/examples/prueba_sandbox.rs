//! Prueba del *spike* S2 en un Windows limpio (Windows Sandbox), sin Build Tools.
//!
//! Simula el recorrido de un principiante con el juego abierto:
//!
//! 1. Arranca **antes** de que haya Rust: el taller dice «sin Rust».
//! 2. Espera a que aparezca el archivo `--esperar <archivo>` (el guion de la prueba lo crea cuando
//!    termina de instalar `rustup`). Este proceso conserva el `PATH` de cuando arrancó, sin Cargo.
//! 3. Vuelve a buscar Rust (tiene que encontrarlo sin reiniciar), «prepara el taller»
//!    (`rustup target add wasm32-wasip1`) y pasa los casos de la tabla de S2.
//!
//! Uso: `prueba_sandbox --esperar C:\ruta\rustup-listo.txt --salida C:\ruta\informe.txt`
//!
//! Se compila con el CRT estático, porque un Windows limpio no trae `VCRUNTIME140.dll`:
//!
//! ```powershell
//! $env:RUSTFLAGS="-C target-feature=+crt-static"
//! cargo build --release -p taller --example prueba_sandbox --target x86_64-pc-windows-msvc
//! ```

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use taller::{EstadoTaller, Prueba, ResultadoPrueba, buscar_rustc, probar};

fn main() {
    let argumentos: Vec<String> = std::env::args().collect();
    let valor = |nombre: &str| {
        argumentos
            .iter()
            .position(|a| a == nombre)
            .and_then(|i| argumentos.get(i + 1))
            .map(PathBuf::from)
    };
    let salida = valor("--salida").unwrap_or_else(|| PathBuf::from("informe-s2.txt"));
    let mut informe = String::new();
    let mut escribir = |texto: String| {
        println!("{texto}");
        informe.push_str(&texto);
        informe.push('\n');
        let _ = std::fs::write(&salida, &informe);
    };

    let path = std::env::var("PATH").unwrap_or_default();
    escribir(format!(
        "PATH heredado incluye .cargo: {}",
        path.to_lowercase().contains(".cargo")
    ));
    escribir(format!(
        "1. Estado al arrancar: {}",
        resumen(&buscar_rustc())
    ));

    if let Some(archivo) = valor("--esperar") {
        escribir(format!("2. Esperando a {} ...", archivo.display()));
        let inicio = Instant::now();
        while !archivo.exists() && inicio.elapsed() < Duration::from_secs(30 * 60) {
            std::thread::sleep(Duration::from_secs(2));
        }
        escribir(format!(
            "   rustup instalado tras {} s",
            inicio.elapsed().as_secs()
        ));
    }

    let mut estado = buscar_rustc();
    escribir(format!("3. Estado sin reiniciar: {}", resumen(&estado)));
    if let EstadoTaller::FaltaObjetivo { rustc } = &estado {
        let inicio = Instant::now();
        let resultado = taller::estado::preparar(rustc, |linea| println!("  {linea}"));
        escribir(format!(
            "4. Preparar el taller ({} s): {}",
            inicio.elapsed().as_secs(),
            match &resultado {
                Ok(texto) => format!("bien\n{}", texto.trim()),
                Err(texto) => format!("MAL\n{}", texto.trim()),
            }
        ));
        estado = buscar_rustc();
        escribir(format!("   Estado tras preparar: {}", resumen(&estado)));
    }
    let EstadoTaller::Listo { rustc } = estado else {
        escribir("FIN: el taller no quedó listo".into());
        return;
    };
    escribir(format!("   rustc real: {}", rustc.ruta.display()));

    let pruebas = vec![
        prueba(
            "Hola",
            "comparar(saludo(\"Reme\"), String::from(\"¡Hola, Reme!\"));",
        ),
        prueba("Bucle infinito", "loop {}"),
        prueba(
            "Después del bucle",
            "comparar(saludo(\"a\"), String::from(\"¡Hola, a!\"));",
        ),
        prueba("Pánico en la prueba 3", "caja_vacia();"),
        prueba(
            "La 4 tras el pánico",
            "comparar(saludo(\"b\"), String::from(\"¡Hola, b!\"));",
        ),
        prueba("Salida de 10 MB", "gritar();"),
        prueba("Recursión sin fin", "let _ = sin_fin(0);"),
        prueba("Bomba de memoria", "let _ = vec![1u8; 1 << 30].len();"),
    ];
    let codigo = r#"fn saludo(nombre: &str) -> String {
    format!("¡Hola, {nombre}!")
}

fn caja_vacia() {
    let cajas: Vec<u32> = Vec::new();
    if cajas.is_empty() {
        panic!("la caja está vacía\nsegunda línea del mensaje");
    }
}

fn gritar() {
    let linea = "A".repeat(1023);
    for _ in 0..10 * 1024 {
        println!("{linea}");
    }
}

fn sin_fin(n: u64) -> u64 {
    sin_fin(n + 1) + 1
}
"#;
    let resultado = probar(&rustc, codigo, &pruebas);
    let mut texto = format!(
        "5. Compilar y probar: compila={} en {} ms (total {} ms)\n",
        resultado.compila, resultado.ms_compilacion, resultado.ms_total
    );
    for diagnostico in resultado.diagnosticos.iter().filter(|d| d.nivel == "error") {
        let _ = writeln!(texto, "   ERROR: {}", diagnostico.texto);
    }
    if let Some(error) = &resultado.error {
        let _ = writeln!(texto, "   ERROR del taller: {error}");
    }
    for (nombre, r) in &resultado.pruebas {
        let corto = match r {
            ResultadoPrueba::SalidaDemasiadoLarga { salida } => {
                format!("SalidaDemasiadoLarga ({} bytes guardados)", salida.len())
            }
            otro => format!("{otro:?}"),
        };
        let _ = writeln!(texto, "   {nombre}: {corto}");
    }
    escribir(texto);

    let leer = probar(
        &rustc,
        "fn leer() -> &'static str { include_str!(\"C:/Windows/win.ini\") }\n",
        &[prueba("x", "let _ = leer();")],
    );
    escribir(format!("6. include_str!: {:?}", leer.rechazo));
    escribir("FIN".into());
}

fn prueba(nombre: &str, codigo: &str) -> Prueba {
    Prueba {
        nombre: nombre.into(),
        codigo: codigo.into(),
    }
}

fn resumen(estado: &EstadoTaller) -> String {
    match estado {
        EstadoTaller::Listo { rustc } => format!("Listo ({})", rustc.version),
        EstadoTaller::SinRust => "SinRust".into(),
        EstadoTaller::RustAntiguo { rustc } => format!("RustAntiguo ({})", rustc.version),
        EstadoTaller::FaltaObjetivo { rustc } => format!("FaltaObjetivo ({})", rustc.version),
    }
}
