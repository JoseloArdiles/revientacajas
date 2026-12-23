//! Los datos de uso y el contenido tienen que hablar de lo mismo: si un id del contenido no cupiera en
//! la forma que admite el servidor, ese lote entero se perdería sin que nadie se enterara.

use std::path::Path;

use datos_uso::ids::{IdCaja, IdCosmetico, IdGuion, IdLogro, IdMalentendido, IdReto, IdRetoTaller};
use xtask::contenido::{Problemas, leer};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn todos_los_ids_del_contenido_se_pueden_contar() {
    let mut problemas = Problemas::default();
    let contenido = leer::leer(&repo().join("contenido"), repo(), &mut problemas);
    let mut vistos = 0;
    let mut comprobar = |que: &str, id: &str, cumple: fn(&str) -> bool| {
        assert!(cumple(id), "{que} «{id}» no cabe en los datos de uso");
        vistos += 1;
    };
    for reto in contenido.retos() {
        let id = &reto.fuente.id;
        match reto.fuente.tipo.nombre() {
            "escribir" => comprobar("el reto del taller", id, IdRetoTaller::cumple),
            // Un montaje no se contesta entero: él cuenta como caja, y sus pasos, como retos.
            "montaje" => comprobar("el montaje", id, IdCaja::cumple),
            _ => comprobar("el reto", id, IdReto::cumple),
        }
    }
    for distrito in &contenido.distritos {
        for caja in &distrito.fuente.cajas {
            // Como se llama en el juego: `05-el-puerto/consigna`.
            let id = format!("{}/{}", distrito.carpeta, caja.id);
            comprobar("la caja", &id, IdCaja::cumple);
        }
    }
    for guion in contenido.guiones() {
        comprobar("el guion", &guion.lamina.id, IdGuion::cumple);
    }
    for idea in &contenido.catalogos.malentendidos.fuente.malentendido {
        comprobar("el malentendido", &idea.id, IdMalentendido::cumple);
    }
    for logro in contenido.coleccion.logros.fuente.logro.iter() {
        comprobar("la insignia", &logro.id, IdLogro::cumple);
    }
    for cosmetico in contenido.coleccion.cosmeticos.fuente.cosmetico.iter() {
        comprobar("el cosmético", &cosmetico.id, IdCosmetico::cumple);
    }
    assert!(vistos > 100, "solo se han mirado {vistos}");
}
