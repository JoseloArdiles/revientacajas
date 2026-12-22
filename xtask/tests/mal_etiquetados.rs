//! Criterio de éxito del *spike* S5: la verificación con el `rustc` real caza los tres retos mal
//! etiquetados a propósito de `tests/mal-etiquetados/` (código de error equivocado, salida
//! equivocada y «compila» falso), con un mensaje que dice qué arreglar.
//!
//! Necesita el `rustc` de `rust-toolchain.toml` con el objetivo `wasm32-wasip1`. Si no está, la
//! prueba lo dice y no falla, igual que las del taller.

use std::path::{Path, PathBuf};

use xtask::contenido::{Problemas, leer, textos, validar, verificar};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask está dentro del repositorio")
        .to_path_buf()
}

#[test]
fn la_verificacion_caza_los_tres_retos_mal_etiquetados() {
    let repo = repo();
    let raiz = repo.join("xtask/tests/mal-etiquetados");
    let terminos = textos::cargar_terminos(&repo.join("contenido/terminos-prohibidos.toml"))
        .expect("la lista del canon se lee");
    let mut problemas = Problemas::default();
    let contenido = leer::leer(&raiz, &repo, &mut problemas);
    validar::validar(&contenido, &repo, &terminos, &mut problemas);
    // La validación rápida no ve nada raro: los campos están bien escritos. Solo rustc sabe que
    // lo que afirman es falso.
    assert_eq!(problemas.errores(), 0, "{:#?}", problemas.lista);
    assert_eq!(contenido.retos().count(), 3);

    let entorno = match verificar::preparar(&repo) {
        Ok(entorno) => entorno,
        Err(motivo) => {
            eprintln!("Sin rustc para verificar ({motivo}): se salta esta prueba");
            return;
        }
    };
    let resumen = verificar::verificar(
        &contenido,
        &entorno,
        &verificar::Opciones {
            hilos: 3,
            repo: repo.clone(),
            instantaneas: None,
        },
    );
    let errores: Vec<String> = resumen
        .problemas
        .lista
        .iter()
        .map(|p| p.to_string())
        .collect();
    assert_eq!(errores.len(), 3, "un error por reto: {errores:#?}");

    let de = |id: &str| -> &String {
        errores
            .iter()
            .find(|e| e.contains(id))
            .unwrap_or_else(|| panic!("no hay error para {id}: {errores:#?}"))
    };
    assert!(
        de("R05.91").contains("rustc da E0382 en la línea 4, pero declaras E0505 en la línea 4"),
        "{}",
        de("R05.91")
    );
    assert!(
        de("R05.92").contains("rustc imprime «ron» y declaras «ron añejo»"),
        "{}",
        de("R05.92")
    );
    assert!(
        de("R05.93")
            .contains("declaras `resultado = \"compila\"`, pero no compila: E0382 en la línea 4"),
        "{}",
        de("R05.93")
    );
    // Cada mensaje dice el archivo y el campo.
    assert!(
        errores.iter().all(|e| e.contains(".toml: [verificacion]:")),
        "{errores:#?}"
    );
}
