//! Lo que construye la interfaz tiene que valerle al servidor. `lote-de-la-interfaz.json` lo escribe la
//! prueba de TypeScript (`app/test/unidad/datos-uso.spec.ts`) jugando con el motor de verdad: allí se
//! comprueba que no ha cambiado y aquí, que pasa el mismo validador que usa el Worker.

use std::collections::BTreeSet;

use datos_uso::Lote;
use datos_uso::ejemplo::lote_de_100;

fn tipos(lote: &Lote) -> BTreeSet<String> {
    let nombre = |hecho| {
        serde_json::to_value(hecho).unwrap()["tipo"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    lote.hechos.iter().map(|h| nombre(&h.hecho)).collect()
}

#[test]
fn el_servidor_entiende_lo_que_envia_la_interfaz() {
    let lote = Lote::desde_json(include_bytes!("lote-de-la-interfaz.json")).unwrap();
    // Ninguno de los 17 hechos se queda sin comprobar.
    assert_eq!(tipos(&lote).len(), 17, "{:?}", tipos(&lote));
    assert!(tipos(&lote).is_superset(&tipos(&lote_de_100())));
}
