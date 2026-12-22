//! Un prólogo de mentira, con la forma del de verdad (canon c.2 y d.2): la taquilla, dos huchas de
//! 4 ruedas con 2 variantes cada una y `J00`, con 3 pasos. En total, 19 retos inventados.

use nucleo::*;

pub const TAQUILLA: &str = "00-estacion-del-norte/taquilla";
pub const HUCHA_1: &str = "00-estacion-del-norte/hucha-1";
pub const HUCHA_2: &str = "00-estacion-del-norte/hucha-2";
pub const J00: &str = "J00";

pub fn prologo() -> Catalogo {
    let mut retos = Vec::new();
    let mut caja = |id: &str, nombre: &str, clase, ruedas: usize, variantes: usize| {
        let ranuras = (0..ruedas)
            .map(|_| Ranura {
                variantes: (0..variantes)
                    .map(|_| {
                        let numero = retos.len() + 1;
                        let id = RetoId(format!("R00.{numero}"));
                        // Una de cada tres compila: para acertar hay que mirar el reto.
                        let respuesta = match numero % 3 {
                            0 => Respuesta::Compila,
                            _ => Respuesta::NoCompila,
                        };
                        retos.push(Reto {
                            id: id.clone(),
                            titulo: format!("Reto {numero}"),
                            enunciado: "¿Compila este programa?".into(),
                            codigo: "fn main() {}\n".into(),
                            respuesta,
                            explicacion: format!("Explicación del reto {numero}"),
                        });
                        id
                    })
                    .collect(),
            })
            .collect();
        Caja {
            id: CajaId(id.into()),
            parada: 0,
            nombre: nombre.into(),
            clase,
            ranuras,
        }
    };
    let cajas = vec![
        caja(
            TAQUILLA,
            "La taquilla de la estación",
            ClaseCaja::Taquilla,
            0,
            0,
        ),
        caja(HUCHA_1, "La primera hucha", ClaseCaja::Hucha, 4, 2),
        caja(HUCHA_2, "La segunda hucha", ClaseCaja::Hucha, 4, 2),
        caja(J00, "La prueba de la banda", ClaseCaja::Distrito, 3, 1),
    ];
    Catalogo::nuevo(cajas, retos).unwrap()
}

pub fn empezar(caja: &str) -> Accion {
    Accion::EmpezarCaja {
        parada: 0,
        caja: CajaId(caja.into()),
    }
}

pub fn probar(combinacion: &str) -> Accion {
    Accion::ProbarCombinacion {
        caja: CajaId(TAQUILLA.into()),
        combinacion: combinacion.into(),
    }
}

/// El reto que hay puesto, si hay alguno.
pub fn reto_en_juego(vista: &VistaPartida) -> Option<RetoId> {
    match &vista.en_juego.as_ref()?.cerradura {
        VistaCerradura::Ruedas { reto, .. } => reto.as_ref().map(|r| r.id.clone()),
        VistaCerradura::Taquilla { .. } => None,
    }
}

/// Contesta al reto que hay puesto, bien o mal según se pida.
pub fn contestar(catalogo: &Catalogo, vista: &VistaPartida, bien: bool) -> Accion {
    let reto = reto_en_juego(vista).expect("hay un reto en juego");
    let correcta = catalogo.reto(&reto).unwrap().respuesta;
    let respuesta = match (correcta, bien) {
        (Respuesta::Compila, true) | (Respuesta::NoCompila, false) => Respuesta::Compila,
        _ => Respuesta::NoCompila,
    };
    Accion::Responder {
        reto,
        respuesta,
        tiempo_ms: 1000,
    }
}

/// La combinación secreta. Solo está en la partida guardada, nunca en la vista.
pub fn combinacion_secreta(partida: &Partida) -> String {
    let json: serde_json::Value = serde_json::from_str(&partida.exportar()).unwrap();
    json["cajas"][TAQUILLA]["taquilla"]["combinacion"]
        .as_array()
        .expect("la taquilla está empezada")
        .iter()
        .map(ToString::to_string)
        .collect()
}
