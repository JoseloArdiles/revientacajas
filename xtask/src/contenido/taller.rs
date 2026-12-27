//! Lo que el taller de escritorio necesita de los retos de escribir (T13) y de los encargos (T14):
//! las pruebas ocultas, la solución del Jefe y los impostores.
//!
//! No va con el resto del JSON, que lo puede leer cualquiera en la web: sale aparte, en un archivo que
//! el programa de escritorio lleva dentro ([`reunir`]). Aquí también se valida lo suyo, sin `rustc`.

use std::path::Path;

use taller::etapas::{EncargoTaller, Validacion};
use taller::retos::{
    ArchivoDeReto, Chapuza, Forma, PruebaPrograma, PruebaReto, QuePrueba, RetoTaller, todo_seguido,
};
use taller::{Archivo, Capacidades, ContenidoTaller, firmas, mezcla, prefiltro};

use super::Problemas;
use super::codigo;
use super::fuente::*;
use super::json::Perfil;
use super::leer::Contenido;

/// Dónde se escribe, desde la raíz del repositorio. No se versiona, como el resto del JSON.
pub const DESTINO: &str = "escritorio/generado/taller.json";

/// De cada clase (visibles y ocultas), las pruebas que lleva un reto como poco (plan 6.6.8).
const PRUEBAS_MINIMAS: usize = 2;
/// Lo que aguanta el taller esperando a una prueba.
const TIEMPO_MAXIMO_MS: u32 = 5000;

/// Lo del taller de todos los retos que salen con este perfil.
pub fn reunir(contenido: &Contenido, perfil: Perfil) -> ContenidoTaller {
    let distritos = contenido
        .distritos
        .iter()
        .filter(|d| perfil.trae_distrito(d));
    let retos = distritos.flat_map(|d| d.retos.iter().filter(|r| perfil.trae_reto(r)));
    let mut reunido = ContenidoTaller {
        // En el taller el código es de quien juega: puede salir cualquier error, no solo los de sus retos.
        escribano: contenido.catalogos.errores.fuente.articulos(),
        ..ContenidoTaller::default()
    };
    for reto in retos {
        reunido.retos.extend(reto_del_taller(&reto.fuente));
        reunido.encargos.extend(encargo_del_taller(&reto.fuente));
    }
    reunido
}

/// Lo guarda en [`DESTINO`].
pub fn escribir(contenido: &ContenidoTaller, repo: &Path) -> Result<(), String> {
    let destino = repo.join(DESTINO);
    if let Some(carpeta) = destino.parent() {
        std::fs::create_dir_all(carpeta)
            .map_err(|e| format!("no se pudo crear {}: {e}", carpeta.display()))?;
    }
    let texto = serde_json::to_string(contenido).map_err(|e| e.to_string())?;
    std::fs::write(&destino, texto).map_err(|e| format!("no se pudo escribir {DESTINO}: {e}"))
}

/// Un reto de escribir, como lo juzga el taller. `None` si no es de escribir o se juega «con red».
pub fn reto_del_taller(f: &RetoFuente) -> Option<RetoTaller> {
    let t = f.escribir.as_ref().filter(|t| !t.red)?;
    let solucion = t.solucion.clone().unwrap_or_default();
    let mut archivos = vec![ArchivoDeReto {
        ruta: "src/main.rs".into(),
        plantilla: t.plantilla.clone().unwrap_or_default(),
        solucion,
    }];
    archivos.extend(f.archivo.iter().map(|a| ArchivoDeReto {
        ruta: a.ruta.clone(),
        plantilla: a.plantilla.clone().unwrap_or_else(|| a.contenido.clone()),
        solucion: a.contenido.clone(),
    }));
    Some(RetoTaller {
        id: f.id.clone(),
        forma: match t.forma {
            FormaEscribir::Funciones => Forma::Funciones,
            FormaEscribir::Programa => Forma::Programa,
            FormaEscribir::Pruebas => Forma::Pruebas,
            FormaEscribir::Cerradura => Forma::Cerradura,
        },
        firmas: t.firmas.clone(),
        archivos,
        archivos_libres: t.archivos_libres,
        biblioteca: f.archivo.iter().find_map(|a| a.biblioteca.clone()),
        pruebas: t.pruebas.iter().map(|p| prueba(t, p)).collect(),
        pruebas_propias: t.pruebas_propias,
        chapuzas: t
            .impostores
            .iter()
            .map(|i| Chapuza {
                nombre: i.nombre.clone(),
                codigo: i.codigo.clone(),
            })
            .collect(),
        sin_palabras: t.sin_palabras.clone(),
        tiempo_por_prueba_ms: t.tiempo_por_prueba_ms,
    })
}

fn prueba(t: &Escribir, p: &PruebaEscribir) -> PruebaReto {
    let que = match &p.codigo {
        Some(codigo) => QuePrueba::Codigo(codigo.clone()),
        None => {
            let comunes = t.capacidades.clone().unwrap_or_default();
            // Lo de la prueba se suma a lo del reto; con el mismo nombre, manda la prueba.
            let mut capacidades = Capacidades {
                archivos: comunes.archivos,
                entorno: comunes.entorno,
            };
            capacidades.archivos.extend(p.archivos.clone());
            capacidades.entorno.extend(p.entorno.clone());
            QuePrueba::Programa(PruebaPrograma {
                entrada: p.entrada.clone().unwrap_or_default(),
                argumentos: p.argumentos.clone(),
                capacidades,
                salida: p.salida.clone(),
                errores_contienen: p.errores_contienen.clone(),
                codigo_de_salida: p.codigo_de_salida,
            })
        }
    };
    PruebaReto {
        nombre: p.nombre.clone(),
        visible: p.visible,
        que,
    }
}

/// `None` si el reto no es un encargo.
pub fn encargo_del_taller(f: &RetoFuente) -> Option<EncargoTaller> {
    let t = f.encargo.as_ref()?;
    Some(EncargoTaller {
        id: f.id.clone(),
        etapa: t.etapa.clone(),
        validacion: match t.validacion {
            ValidacionEncargo::Sabotaje => Validacion::Sabotaje,
            ValidacionEncargo::SalidaContiene => Validacion::SalidaContiene,
            ValidacionEncargo::Pruebas => Validacion::Pruebas,
            ValidacionEncargo::Manual => Validacion::Manual,
        },
        errores_minimos: t.errores_minimos.clone(),
        texto: t.texto.clone(),
        entrada: t.entrada.clone(),
        pruebas_nuevas: t.pruebas_nuevas,
    })
}

// ---------------------------------------------------------------------------------------------
// Validar, sin `rustc`
// ---------------------------------------------------------------------------------------------

/// Un reto de escribir que se juzga en el taller.
pub fn validar_escribir(f: &RetoFuente, t: &Escribir, ruta: &str, problemas: &mut Problemas) {
    let reto = reto_del_taller(f).expect("es de escribir y sin red");
    for (campo, falta) in [
        ("[escribir].plantilla", t.plantilla.is_none()),
        ("[escribir].solucion", t.solucion.is_none()),
    ] {
        if falta {
            problemas.error(
                ruta,
                campo,
                "falta: con lo que se empieza y cómo lo hizo el Jefe",
            );
        }
    }
    if t.plantilla.is_none() || t.solucion.is_none() {
        return;
    }
    if !t.aceptados.is_empty() || !t.nombres.is_empty() {
        let mensaje = "`aceptados` y `nombres` son solo de «con red» (`red = true`)";
        problemas.error(ruta, "[escribir]", mensaje);
    }
    if reto.plantilla() == reto.solucion() {
        problemas.error(ruta, "[escribir].plantilla", "es igual que la solución");
    }
    for (que, archivos) in [
        ("plantilla", reto.plantilla()),
        ("solucion", reto.solucion()),
    ] {
        validar_codigo(&reto, que, &archivos, ruta, problemas);
    }
    for palabra in &t.sin_palabras {
        if !f.enunciado.contains(&format!("`{palabra}`")) {
            let mensaje = format!("el enunciado tiene que decir que no puede salir `{palabra}`");
            problemas.error(ruta, "[escribir].sin_palabras", mensaje);
        }
    }
    let solucion = t.solucion.as_deref().unwrap_or_default();
    if let Some((linea, palabra)) = prefiltro::buscar_palabra(solucion, &t.sin_palabras) {
        let mensaje = format!("línea {linea}: usa `{palabra}`, que está en `sin_palabras`");
        problemas.error(ruta, "[escribir].solucion", mensaje);
    }
    validar_forma(t, ruta, problemas);
    validar_pruebas(t, ruta, problemas);
    validar_impostores(t, &reto, ruta, problemas);
    if t.tiempo_por_prueba_ms
        .is_some_and(|ms| ms > TIEMPO_MAXIMO_MS)
    {
        let mensaje = format!("el taller espera como mucho {TIEMPO_MAXIMO_MS} ms");
        problemas.error(ruta, "[escribir].tiempo_por_prueba_ms", mensaje);
    }
}

/// La plantilla o la solución: que el taller las admita y que tengan las firmas que se piden.
fn validar_codigo(
    reto: &RetoTaller,
    que: &str,
    archivos: &[Archivo],
    ruta: &str,
    problemas: &mut Problemas,
) {
    let campo = format!("[escribir].{que}");
    let principal = archivos.first().map_or("", |a| a.codigo.as_str());
    codigo::revisar(principal, prefiltro::MAX_LINEAS, ruta, &campo, problemas);
    if let Err(motivo) = prefiltro::revisar_archivos(archivos) {
        problemas.error(ruta, &campo, format!("el taller no la admite: {motivo}"));
    }
    let trae_main = firmas::trae_main(principal);
    match reto.forma {
        Forma::Funciones if trae_main => {
            let mensaje = "con forma = \"funciones\" no se escribe `fn main`: lo pone el arnés";
            problemas.error(ruta, &campo, mensaje);
        }
        Forma::Programa | Forma::Cerradura if !trae_main => {
            problemas.error(ruta, &campo, "falta su `fn main() { ... }`");
        }
        _ => {}
    }
    // Lo que piden las pruebas puede estar en otro archivo: `src/pista.rs`.
    for distinta in firmas::comparar(&reto.firmas, &todo_seguido(archivos)) {
        let mensaje = match distinta.escrita {
            Some(escrita) => format!("pide `{}` y tiene `{escrita}`", distinta.esperada),
            None => format!("falta `{}`, que está en `firmas`", distinta.esperada),
        };
        problemas.error(ruta, &campo, mensaje);
    }
}

fn validar_forma(t: &Escribir, ruta: &str, problemas: &mut Problemas) {
    if t.forma == FormaEscribir::Funciones && t.firmas.is_empty() {
        let mensaje = "falta: es lo que se enseña en «Lo que esperan las pruebas»";
        problemas.error(ruta, "[escribir].firmas", mensaje);
    }
    if t.forma == FormaEscribir::Pruebas && !t.pruebas.is_empty() {
        let mensaje = "sobran: con forma = \"pruebas\", las escribe quien juega";
        problemas.error(ruta, "[[escribir.pruebas]]", mensaje);
    }
    if t.capacidades.is_some() && !matches!(t.forma, FormaEscribir::Programa) {
        let mensaje = "solo un programa (forma = \"programa\") puede ver archivos y variables";
        problemas.error(ruta, "[escribir.capacidades]", mensaje);
    }
}

fn validar_pruebas(t: &Escribir, ruta: &str, problemas: &mut Problemas) {
    if matches!(t.forma, FormaEscribir::Funciones | FormaEscribir::Programa) {
        let visibles = t.pruebas.iter().filter(|p| p.visible).count();
        let ocultas = t.pruebas.len() - visibles;
        for (cuales, hay) in [("visibles", visibles), ("ocultas", ocultas)] {
            if hay < PRUEBAS_MINIMAS {
                let mensaje = format!("hay {hay} {cuales} y son al menos {PRUEBAS_MINIMAS}");
                problemas.error(ruta, "[[escribir.pruebas]]", mensaje);
            }
        }
    }
    let mut nombres = std::collections::BTreeSet::new();
    for p in &t.pruebas {
        let campo = format!("[[escribir.pruebas]] «{}»", p.nombre);
        if !nombres.insert(&p.nombre) {
            problemas.error(ruta, &campo, "hay dos con el mismo nombre");
        }
        let de_programa = p.entrada.is_some()
            || p.salida.is_some()
            || p.codigo_de_salida != 0
            || !(p.argumentos.is_empty()
                && p.archivos.is_empty()
                && p.entorno.is_empty()
                && p.errores_contienen.is_empty());
        match (&p.codigo, t.forma) {
            (None, FormaEscribir::Funciones) => {
                problemas.error(ruta, &campo, "falta su `codigo`, que llama a las funciones");
            }
            (Some(_), FormaEscribir::Funciones) if de_programa => {
                let mensaje = "`salida`, `argumentos`... son de forma = \"programa\"";
                problemas.error(ruta, &campo, mensaje);
            }
            (Some(codigo), FormaEscribir::Funciones) => {
                let comprueba = ["comparar(", "assert"].iter().any(|t| codigo.contains(t));
                if !comprueba {
                    let mensaje = "no comprueba nada: usa `comparar(obtenido, esperado)`";
                    problemas.error(ruta, &campo, mensaje);
                }
            }
            (Some(_), _) => {
                let mensaje =
                    "sin `codigo`: un programa se prueba con `argumentos`, `entrada` y `salida`";
                problemas.error(ruta, &campo, mensaje);
            }
            (None, _) => {
                let nada =
                    p.salida.is_none() && p.errores_contienen.is_empty() && p.codigo_de_salida == 0;
                if nada {
                    problemas.error(ruta, &campo, "no comprueba nada: falta su `salida`");
                }
            }
        }
    }
}

/// Cada impostor cambia algo de la solución y se puede leer. Que alguna prueba lo cace lo dice
/// `--verificar`.
fn validar_impostores(t: &Escribir, reto: &RetoTaller, ruta: &str, problemas: &mut Problemas) {
    if t.impostores.is_empty() {
        let mensaje = "falta al menos uno: demuestra que las pruebas sirven para algo";
        problemas.error(ruta, "[[escribir.impostores]]", mensaje);
    }
    let solucion = reto.solucion();
    for impostor in &t.impostores {
        let campo = format!("[[escribir.impostores]] «{}»", impostor.nombre);
        let suyo = solucion
            .iter()
            .find(|a| mezcla::comparte_elementos(&a.codigo, &impostor.codigo));
        let problema = match suyo {
            None => Err("no cambia ninguna función de la solución".to_string()),
            Some(archivo) => mezcla::sustituir(&archivo.codigo, &impostor.codigo).map(drop),
        };
        if let Err(motivo) = problema {
            problemas.error(ruta, &campo, motivo);
        }
    }
}

/// Cada clase de validación pide unos campos, y los de las otras sobran.
pub fn validar_encargo(t: &Encargo, ruta: &str, problemas: &mut Problemas) {
    let sabotaje = t.validacion == ValidacionEncargo::Sabotaje;
    let salida = t.validacion == ValidacionEncargo::SalidaContiene;
    let pruebas = t.validacion == ValidacionEncargo::Pruebas;
    let mut comprobar = |campo: &str, esta: bool, toca: bool, para: &str| {
        let mensaje = match (esta, toca) {
            (true, false) => format!("sobra: es de validacion = \"{para}\""),
            (false, true) => format!("falta: lo pide validacion = \"{para}\""),
            _ => return,
        };
        problemas.error(ruta, format!("[encargo].{campo}"), mensaje);
    };
    comprobar(
        "errores_minimos",
        !t.errores_minimos.is_empty(),
        sabotaje,
        "sabotaje",
    );
    comprobar("texto", t.texto.is_some(), salida, "salida_contiene");
    if t.entrada.is_some() {
        comprobar("entrada", true, salida, "salida_contiene");
    }
    if t.pruebas_nuevas > 0 {
        comprobar("pruebas_nuevas", true, pruebas, "pruebas");
    }
    for error in &t.errores_minimos {
        let cifras = error.strip_prefix('E').unwrap_or_default();
        if cifras.len() != 4 || !cifras.chars().all(|c| c.is_ascii_digit()) {
            let mensaje = format!("«{error}» no es un código de error: `E0384`");
            problemas.error(ruta, "[encargo].errores_minimos", mensaje);
        }
    }
}
