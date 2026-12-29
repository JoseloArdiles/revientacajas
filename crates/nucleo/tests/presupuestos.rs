//! El presupuesto de tiempo de `despachar` (plan 7.6.9): 5 ms como mucho, con la ciudad entera y una partida acabada, que
//! es cuando más hay que mirar. Dentro va también la vista que acompaña a cada resultado.
//!
//! Se compara la mediana de muchas acciones: si el equipo está ocupado con otra cosa, alguna sale mal y no dice nada del
//! código. Se cumple hasta sin optimizar, y el WASM de la web va optimizado. En un navegador se paga además pasar el
//! resultado a JavaScript, que aquí no se mide.

mod comun;

use std::time::{Duration, Instant};

use comun::*;
use nucleo::contenido::*;
use nucleo::*;

const TOPE: Duration = Duration::from_millis(5);
const DIA: u32 = 24 * 60;

/// Algo más grande que la de verdad, que tiene 17 distritos, 74 cajas, 148 llaves y 557 retos: aquí hay 85 cajas, 153
/// llaves y 629 retos, de todos los tipos.
fn ciudad_grande() -> Catalogo {
    let paradas = (0..16).map(Parada::Numero).chain([Parada::Banco]);
    let mut indice = Indice {
        version: VERSION_CONTENIDO,
        distritos: Vec::new(),
        cajas: Vec::new(),
        conceptos: Vec::new(),
        libro: Vec::new(),
        rarezas: Vec::new(),
        coleccion: None,
        renombres: Renombres::default(),
    };
    let mut archivos = Vec::new();
    let moldes = uno_de_cada();
    let mut anterior = None;
    for (numero, parada) in paradas.enumerate() {
        let id = format!("{numero:02}-distrito");
        let llave = |n: usize| ConceptoId(format!("C{numero:02}.{}", n % 9 + 1));
        indice.conceptos.extend((0..9).map(|n| Concepto {
            id: llave(n),
            nombre: format!("El concepto {n}"),
            llave: format!("La llave {n}"),
            parada,
            libro: "1.1".into(),
            prerrequisitos: Vec::new(),
            guion: None,
        }));
        let mut retos: Vec<Reto> = Vec::new();
        for cual in 0..5 {
            let (clase, ranuras, variantes) = match cual {
                0 => (ClaseCaja::Hucha, 4, 2),
                4 => (ClaseCaja::Distrito, 5, 1),
                _ => (ClaseCaja::CajaFuerte, 4, 2),
            };
            let ranuras = (0..ranuras).map(|ranura| {
                let concepto = llave(cual * 4 + ranura);
                let nivel = if cual == 4 { Nivel::J } else { Nivel::N1 };
                let variantes = (0..variantes).map(|_| {
                    let reto = Reto {
                        id: RetoId(format!("R{numero:02}.{}", retos.len() + 1)),
                        nivel,
                        conceptos: vec![concepto.clone()],
                        pistas: ["Escucha", "Mira dentro", "Copia"]
                            .map(|texto| Pista {
                                texto: texto.into(),
                                lineas: vec![2],
                                paso_guion: None,
                                ejemplo: None,
                            })
                            .to_vec(),
                        ..moldes[(retos.len() + numero) % moldes.len()].clone()
                    };
                    retos.push(reto);
                    retos.last().unwrap().id.clone()
                });
                Ranura {
                    variantes: variantes.collect(),
                    concepto: concepto.clone(),
                    nivel,
                }
            });
            let ranuras = ranuras.collect();
            indice.cajas.push(Caja {
                id: CajaId(format!("{id}/{cual}")),
                parada,
                sala: None,
                nombre: format!("La caja {cual}"),
                clase,
                ranuras,
                intercaladas: if numero > 2 && cual < 4 { 2 } else { 0 },
                montaje: None,
                reto: None,
            });
        }
        let tras: Vec<Parada> = anterior.into_iter().collect();
        indice.distritos.push(distrito(&id, parada, &tras));
        archivos.push(archivo(&id, None, retos));
        anterior = Some(parada);
    }
    let mut catalogo = Catalogo::nuevo(indice).unwrap();
    for archivo in archivos {
        catalogo.cargar(archivo).unwrap();
    }
    catalogo
}

/// Una partida que apunta lo que tarda cada acción.
struct Cronometro {
    catalogo: Catalogo,
    partida: Partida,
    ahora: u32,
    medidas: Vec<Duration>,
}

impl Cronometro {
    fn hacer(&mut self, accion: Accion) -> Resultado {
        self.ahora += 1;
        let empieza = Instant::now();
        let resultado = self.partida.despachar(&self.catalogo, accion, self.ahora);
        self.medidas.push(empieza.elapsed());
        resultado.unwrap()
    }

    /// Juega la caja entera. Con `mal`, en la primera rueda pide una pista y falla.
    fn abrir(&mut self, caja: &Caja, mal: bool) {
        let mut vista = self
            .hacer(Accion::EmpezarCaja {
                parada: caja.parada,
                caja: caja.id.clone(),
            })
            .vista;
        let mut por_fallar = mal;
        while let Some(reto) = reto_en_juego(&vista) {
            let falla = std::mem::take(&mut por_fallar);
            if falla {
                self.hacer(Accion::PedirPista { reto });
            }
            let accion = contestar(&self.catalogo, &self.partida, !falla);
            vista = self.hacer(accion).vista;
        }
        assert!(vista.en_juego.unwrap().abierta, "{}", caja.id.0);
    }

    /// La mediana y lo que tardan como mucho 95 de cada 100 de las medidas apuntadas hasta ahora, que se olvidan.
    fn resumir(&mut self) -> (usize, Duration, Duration) {
        let mut medidas = std::mem::take(&mut self.medidas);
        medidas.sort();
        let cuantas = medidas.len();
        (cuantas, medidas[cuantas / 2], medidas[cuantas * 95 / 100])
    }
}

#[test]
fn despachar_cabe_en_su_presupuesto_con_la_ciudad_entera() {
    let mut reloj = Cronometro {
        catalogo: ciudad_grande(),
        partida: Partida::nueva(7),
        ahora: 100 * DIA + 10 * 60,
        medidas: Vec::new(),
    };
    let cajas = reloj.catalogo.cajas().to_vec();
    for caja in &cajas {
        reloj.abrir(caja, false);
        reloj.ahora += DIA;
    }
    let (cuantas, normal, casi_todas) = reloj.resumir();
    println!(
        "La partida entera: {cuantas} acciones, mediana {normal:?}, el 95 % en {casi_todas:?}"
    );

    // Ya está todo abierto, con sus llaves oxidadas y meses de diario: es lo más que puede pesar.
    for caja in cajas.iter().step_by(3) {
        reloj.abrir(caja, true);
        reloj.hacer(Accion::Entrar);
    }
    let (cuantas, normal, casi_todas) = reloj.resumir();
    println!("Con todo abierto: {cuantas} acciones, mediana {normal:?}, el 95 % en {casi_todas:?}");
    assert!(cuantas > 150);
    assert!(
        normal <= TOPE,
        "lo normal son {normal:?} y hay {TOPE:?} (el 95 %, en {casi_todas:?})"
    );
}
