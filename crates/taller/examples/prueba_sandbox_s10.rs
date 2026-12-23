//! Prueba del *spike* S10 («Taller ampliado») en un Windows limpio (Windows Sandbox), sin Build
//! Tools. Pasa los mismos casos que `tests/criterios_s10.rs` (los programas están en
//! `tests/casos_s10/`) y escribe lo que ve, tal cual, en el archivo de `--salida`.
//!
//! Se compila con el CRT estático, porque un Windows limpio no trae `VCRUNTIME140.dll` (S2):
//!
//! ```powershell
//! $env:RUSTFLAGS="-C target-feature=+crt-static"
//! cargo build --release -p taller --example prueba_sandbox_s10 --target x86_64-pc-windows-msvc
//! ```
//!
//! Uso: `prueba_sandbox_s10 --salida C:\ruta\informe.txt`

#[path = "../tests/casos_s10/mod.rs"]
mod casos_s10;

use std::path::PathBuf;
use std::time::Instant;

use casos_s10::*;
use taller::cerradura::jugar_atraco;
use taller::compilar::{compilar, compilar_archivos};
use taller::ejecutar::Ejecutor;
use taller::propias::ResultadoPropia;
use taller::{Archivo, EstadoTaller, Opciones, buscar_rustc, prefiltro};

/// Lo que se va escribiendo: por pantalla y en el archivo, tras cada línea (si el Sandbox se
/// cierra a medias, lo escrito queda).
struct Informe {
    archivo: PathBuf,
    texto: String,
    criterios: Vec<(String, bool)>,
}

impl Informe {
    fn linea(&mut self, texto: impl AsRef<str>) {
        println!("{}", texto.as_ref());
        self.texto.push_str(texto.as_ref());
        self.texto.push('\n');
        let _ = std::fs::write(&self.archivo, &self.texto);
    }

    fn criterio(&mut self, nombre: &str, cumple: bool) {
        self.linea(format!(
            "   => {nombre}: {}",
            if cumple { "CUMPLE" } else { "NO CUMPLE" }
        ));
        self.criterios.push((nombre.to_string(), cumple));
    }
}

fn main() {
    let argumentos: Vec<String> = std::env::args().collect();
    let salida = argumentos
        .iter()
        .position(|a| a == "--salida")
        .and_then(|i| argumentos.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("informe-s10.txt"));
    let mut informe = Informe {
        archivo: salida,
        texto: String::new(),
        criterios: Vec::new(),
    };

    let mut estado = buscar_rustc();
    if let EstadoTaller::FaltaObjetivo { rustc } = &estado {
        let resultado = taller::estado::preparar(rustc, |linea| println!("  {linea}"));
        informe.linea(format!("Preparar el taller: {}", resultado.is_ok()));
        estado = buscar_rustc();
    }
    let EstadoTaller::Listo { rustc } = estado else {
        informe.linea(format!("FIN: el taller no quedó listo ({estado:?})"));
        return;
    };
    informe.linea(format!(
        "rustc: {} en {}",
        rustc.version,
        rustc.ruta.display()
    ));
    let ejecutor = Ejecutor::nuevo().expect("wasmtime arranca");
    let cargar = |codigo: &str| {
        let compilado = compilar(&rustc, codigo).expect("el taller compila");
        if !compilado.compila {
            panic!("no compila: {:#?}", compilado.diagnosticos);
        }
        ejecutor.cargar(&compilado.wasm).expect("wasmtime lo carga")
    };

    // (a) El arnés propio.
    informe.linea("\n(a) Arnés propio de las pruebas #[test] (sin libtest)");
    let inicio = Instant::now();
    let propias = taller::propias::probar(&rustc, CON_PRUEBAS);
    informe.linea(format!(
        "   compila={} en {} ms (total {} ms, medido fuera {} ms)",
        propias.compila,
        propias.ms_compilacion,
        propias.ms_total,
        inicio.elapsed().as_millis()
    ));
    for diagnostico in propias.diagnosticos.iter().filter(|d| d.nivel == "error") {
        informe.linea(format!("   ERROR: {}", diagnostico.texto));
    }
    for (prueba, resultado) in &propias.pruebas {
        informe.linea(format!("   {}: {resultado:?}", prueba.nombre));
        if let Some(texto) = resultado.texto_de_cargo_test(prueba) {
            informe.linea(format!("      cargo test: {}", texto.replace('\n', " / ")));
        }
    }
    let de = |nombre: &str| {
        propias
            .pruebas
            .iter()
            .find(|(p, _)| p.nombre == nombre)
            .map(|(_, r)| r.clone())
    };
    let tres_casos = de("tests::panico_esperado") == Some(ResultadoPropia::Pasa)
        && matches!(
            de("tests::panico_con_otro_mensaje"),
            Some(ResultadoPropia::PanicoConOtroMensaje { .. })
        )
        && matches!(
            de("tests::sin_panico"),
            Some(ResultadoPropia::SinPanico { .. })
        );
    informe.criterio(
        "El arnés propio distingue pánico esperado, pánico con otro mensaje y ausencia de pánico",
        tres_casos,
    );

    // (b) y (f) Las capacidades de la fase 5.
    informe.linea("\n(b) Fase 5: carpeta de solo lectura y una variable");
    let chivato = cargar(CHIVATO);
    let ejecucion = ejecutor.ejecutar_programa_con(
        &chivato,
        "",
        &["banco".to_string()],
        &capacidades_del_chivato(),
    );
    informe.linea(format!(
        "   El chivato «banco»: {:?} / salida: {:?} / errores: {:?}",
        ejecucion.fin, ejecucion.salida, ejecucion.errores
    ));
    informe.criterio(
        "Lee radio-policia.txt e IGNORAR_MAYUSCULAS (y ninguna variable más)",
        ejecucion.salida
            == "Sospechoso en el Banco Central.\nEl banco cierra a las 8.\nvariables: 1\n",
    );
    let intruso = cargar(INTRUSO);
    let ejecucion = ejecutor.ejecutar_programa_con(&intruso, "", &[], &capacidades_del_chivato());
    informe.linea(format!("   Fin: {:?}", ejecucion.fin));
    for linea in ejecucion.salida.lines() {
        informe.linea(format!("   {linea}"));
    }
    let resultado = |intento: &str| {
        ejecucion
            .salida
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{intento} => ")))
            .unwrap_or("")
            .to_string()
    };
    informe.criterio(
        "Abrir C:\\Windows\\win.ini da error de permiso",
        resultado("leer C:\\Windows\\win.ini").ends_with("PermissionDenied"),
    );
    informe.criterio(
        "Escribir, añadir, borrar y crear en la carpeta falla",
        [
            "escribir nuevo.txt",
            "añadir a radio-policia.txt",
            "borrar radio-policia.txt",
            "crear carpeta",
        ]
        .iter()
        .all(|i| resultado(i).ends_with("PermissionDenied")),
    );
    informe.linea("\n(f) El mensaje real de un archivo que no existe");
    let no_existe = resultado("read_to_string no-existe.txt");
    informe.linea(format!("   read_to_string: {no_existe}"));
    informe.linea(format!(
        "   File::open: {}",
        resultado("File::open no-existe.txt")
    ));
    informe.criterio(
        "El texto exacto es «No such file or directory (os error 44)»",
        no_existe.starts_with("No such file or directory (os error 44) | "),
    );

    // (c) Tu cerradura.
    informe.linea("\n(c) Fase 6: tu cerradura por tuberías");
    let buena = cargar(
        &CERRADURA
            .replace("CONTAINS", "secreto.contains(c)")
            .replace("(i, (s, c))", "(_, (s, c))"),
    );
    let atraco = jugar_atraco(&ejecutor, &buena, &turnos());
    informe.linea(format!(
        "   La buena: {:?}, alarma {:?}",
        atraco.respuestas, atraco.alarma
    ));
    let impostor = cargar(&CERRADURA.replace("CONTAINS", "secreto[..i].contains(c)"));
    let atraco_impostor = jugar_atraco(&ejecutor, &impostor, &turnos());
    informe.linea(format!(
        "   El impostor: {:?}, alarma {:?}",
        atraco_impostor.respuestas, atraco_impostor.alarma
    ));
    informe.criterio(
        "La cerradura responde por tuberías y la alarma salta con el impostor",
        atraco.alarma.is_none() && atraco_impostor.alarma.is_some_and(|a| a.turno == 1),
    );

    // (d) La etapa 05 con `azar`.
    informe.linea("\n(d) La etapa 05 con el módulo azar");
    let copia = taller::azar::copia_con_azar(ETAPA05);
    let compilado = compilar(&rustc, &copia).expect("el taller compila");
    informe.linea(format!(
        "   compila={} en {} ms",
        compilado.compila, compilado.ms
    ));
    let mut jugada = false;
    if compilado.compila {
        let etapa = ejecutor.cargar(&compilado.wasm).expect("wasmtime la carga");
        let semilla = ["3".to_string()];
        let fallida = ejecutor.ejecutar_programa(&etapa, &"9999\n".repeat(7), &semilla);
        let codigo = codigo_de_la_alarma(&fallida.salida).unwrap_or_default();
        let abierta = ejecutor.ejecutar_programa(&etapa, &format!("{codigo}\n"), &semilla);
        let otra_vez = ejecutor.ejecutar_programa(&etapa, &format!("{codigo}\n"), &semilla);
        informe.linea(format!("   Semilla 3: el código es {codigo}"));
        for linea in abierta.salida.lines() {
            informe.linea(format!("   | {linea}"));
        }
        jugada = abierta.salida.contains("¡CLIC!") && abierta.salida == otra_vez.salida;
    }
    informe.criterio(
        "La etapa 05 con azar compila y se juega (determinista)",
        jugada,
    );

    // (e) Varios archivos, y biblioteca más binario.
    informe.linea("\n(e) Varios archivos y biblioteca más binario");
    let archivos = banda_y_tienda(MAIN_TRES_ARCHIVOS);
    let compilado = prefiltro::revisar_archivos(&archivos).and_then(|()| {
        compilar_archivos(&rustc, &archivos, &Opciones::default()).map_err(String::from)
    });
    let tres = match compilado {
        Ok(compilado) if compilado.compila => {
            let modulo = ejecutor.cargar(&compilado.wasm).expect("wasmtime lo carga");
            let salida = ejecutor.ejecutar_programa(&modulo, "", &[]).salida;
            informe.linea(format!(
                "   Tres archivos: {} ms, salida {salida:?}",
                compilado.ms
            ));
            salida == "Reme paga 30\nTuerto paga 30\n"
        }
        otro => {
            informe.linea(format!(
                "   Tres archivos: MAL {:?}",
                otro.map(|c| c.diagnosticos)
            ));
            false
        }
    };
    let con_otro = banda_y_tienda(&format!("mod otro;\n{MAIN_TRES_ARCHIVOS}"));
    let rechazo = prefiltro::revisar_archivos(&con_otro);
    informe.linea(format!("   mod otro: {rechazo:?}"));
    informe.criterio(
        "Tres archivos compilan y `mod otro;` se rechaza",
        tres && rechazo.is_err(),
    );
    let biblioteca = vec![
        Archivo::new("src/lib.rs", "mod pistas;\n\npub use pistas::evaluar;\n"),
        Archivo::new(
            "src/pistas.rs",
            "pub fn evaluar(secreto: &str, intento: &str) -> String {\n    secreto\n        .chars()\n        .zip(intento.chars())\n        .map(|(s, i)| if s == i { '#' } else if secreto.contains(i) { '~' } else { '.' })\n        .collect()\n}\n",
        ),
        Archivo::new(
            "src/main.rs",
            "use golpe::evaluar;\n\nfn main() {\n    println!(\"{}\", evaluar(\"4072\", \"7042\"));\n}\n",
        ),
    ];
    let compilado = compilar_archivos(&rustc, &biblioteca, &Opciones::default());
    let dos = match compilado {
        Ok(compilado) if compilado.compila => {
            let modulo = ejecutor.cargar(&compilado.wasm).expect("wasmtime lo carga");
            let salida = ejecutor.ejecutar_programa(&modulo, "", &[]).salida;
            informe.linea(format!(
                "   Biblioteca + binario: {} ms, salida {salida:?}",
                compilado.ms
            ));
            salida == "~#~#\n"
        }
        otro => {
            informe.linea(format!(
                "   Biblioteca + binario: MAL {:?}",
                otro.map(|c| c.diagnosticos)
            ));
            false
        }
    };
    informe.criterio("Biblioteca y binario en dos invocaciones de rustc", dos);

    let todos = informe.criterios.iter().all(|(_, cumple)| *cumple);
    informe.linea(format!(
        "\nFIN: {} de {} criterios cumplen",
        informe.criterios.iter().filter(|(_, c)| *c).count(),
        informe.criterios.len()
    ));
    if !todos {
        std::process::exit(1);
    }
}
