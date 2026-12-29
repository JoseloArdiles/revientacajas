//! Lo que contesta el Escribano a los avisos que salen al escribir código. Los de los retos ya los mira
//! `contenido --verificar`; estos dependen de lo que escriba quien juega.

use std::path::Path;

use nucleo::contenido::{ClaseParte, ParteFicha};
use xtask::contenido::{Problemas, leer};

/// Los textos son los de `rustc` 1.100, tal cual.
#[test]
fn lo_que_sobra_se_cuenta_en_espanol() {
    use ClaseParte::{Etiqueta, Mensaje, Nota};
    const MUERTO: &str = "dead_code";
    const USE: &str = "unused_imports";
    const FALTA: &str = "E0063";

    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let contenido = leer::leer(&repo.join("contenido"), &repo, &mut Problemas::default());
    for (codigo, clase, original, traduccion) in [
        (
            MUERTO,
            Mensaje,
            "field `a` is never read",
            "Nadie lee el campo `a`.",
        ),
        (
            MUERTO,
            Mensaje,
            "fields `a` and `b` are never read",
            "Nadie lee los campos `a` y `b`.",
        ),
        (
            MUERTO,
            Mensaje,
            "fields `a`, `b`, and `c` are never read",
            "Hay varios campos que nadie lee.",
        ),
        (
            MUERTO,
            Mensaje,
            "multiple fields are never read",
            "Hay varios campos que nadie lee.",
        ),
        (
            MUERTO,
            Mensaje,
            "method `a` is never used",
            "Nadie llama al método `a`.",
        ),
        (
            MUERTO,
            Mensaje,
            "methods `a` and `b` are never used",
            "Nadie llama a los métodos `a` y `b`.",
        ),
        (
            MUERTO,
            Mensaje,
            "methods `a`, `b`, and `c` are never used",
            "Hay varios métodos a los que nadie llama.",
        ),
        (
            MUERTO,
            Mensaje,
            "function `a` is never used",
            "Nadie llama a la función `a`.",
        ),
        (
            MUERTO,
            Mensaje,
            "associated function `a` is never used",
            "Nadie llama a la función `a`.",
        ),
        (
            MUERTO,
            Mensaje,
            "associated functions `a` and `b` are never used",
            "Nadie llama a las funciones `a` y `b`.",
        ),
        (
            MUERTO,
            Mensaje,
            "associated items `a`, `b`, and `c` are never used",
            "Hay varias funciones a las que nadie llama.",
        ),
        (
            MUERTO,
            Mensaje,
            "struct `A` is never constructed",
            "En todo el programa no se crea ningún `A`.",
        ),
        (
            MUERTO,
            Mensaje,
            "variants `A`, `B`, and `C` are never constructed",
            "En todo el programa no se crea ninguna de estas variantes.",
        ),
        (
            MUERTO,
            Mensaje,
            "constant `A` is never used",
            "Nadie usa la constante `A`.",
        ),
        (MUERTO, Mensaje, "enum `A` is never used", "Nadie usa `A`."),
        (MUERTO, Mensaje, "trait `A` is never used", "Nadie usa `A`."),
        (
            MUERTO,
            Etiqueta,
            "field in this struct",
            "Está en este formulario.",
        ),
        (
            MUERTO,
            Etiqueta,
            "associated items in this implementation",
            "Está en este `impl`.",
        ),
        (
            MUERTO,
            Nota,
            "`A` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis",
            "Lo que `#[derive]` escribe para `A` no cuenta como uso.",
        ),
        (
            MUERTO,
            Nota,
            "`A` has derived impls for the traits `Clone` and `Debug`, but these are intentionally ignored during dead code analysis",
            "Lo que `#[derive]` escribe para `A` no cuenta como uso.",
        ),
        (
            USE,
            Mensaje,
            "unused import: `super::*`",
            "Nadie usa lo que trae `super::*`.",
        ),
        (
            USE,
            Mensaje,
            "unused imports: `A` and `B`",
            "Nadie usa ni `A` ni `B`.",
        ),
        (
            USE,
            Mensaje,
            "unused imports: `A`, `B`, and `C`",
            "Trae varias cosas que nadie usa.",
        ),
        (
            FALTA,
            Mensaje,
            "missing field `a` in initializer of `T`",
            "Falta por rellenar `a`, que está en el formulario `T`.",
        ),
        (
            FALTA,
            Mensaje,
            "missing fields `a` and `b` in initializer of `T`",
            "Faltan por rellenar `a` y `b`, que están en el formulario `T`.",
        ),
        (
            FALTA,
            Mensaje,
            "missing fields `a`, `b` and `c` in initializer of `T`",
            "Faltan por rellenar varios campos del formulario `T`.",
        ),
        (FALTA, Etiqueta, "missing `a`", "En esta ficha falta `a`."),
        (
            FALTA,
            Etiqueta,
            "missing `a` and `b`",
            "En esta ficha faltan `a` y `b`.",
        ),
        (
            FALTA,
            Etiqueta,
            "missing `a`, `b` and `c`",
            "En esta ficha faltan varios campos.",
        ),
    ] {
        let mut partes = [ParteFicha {
            clase,
            original: original.into(),
            traduccion: None,
            linea: None,
            archivo: None,
            en: None,
            valoracion: None,
        }];
        contenido.escribano.traducir(codigo, &mut partes);
        assert_eq!(
            partes[0].traduccion.as_deref(),
            Some(traduccion),
            "{original}"
        );
    }
}
