//! Propiedades del dibujo (plan 6.9.6): en ninguna lámina hay dos cajas que se pisen, nada se sale del papel y cada
//! pieza conserva su `id` de un paso al siguiente. Lo que mira son las cajas que calcula `disponer`; las letras y las
//! curvas las miran las instantáneas de `guiones.rs` y las pruebas de la web.
//!
//! Corre en varias tandas a la vez, con 10 000 programas al azar en total y con todos los guiones escritos a mano.

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::mem::{Discriminant, discriminant};

use comun::programas::programa;
use comun::{Azar, casos, guiones};
use memoria::disponer::{Celda, ClaseConector, Marca, Nodo, Unidad};
use memoria::escena::{ClaseTarjeta, EstadoTaquilla};
use memoria::{Disposicion, Guion, GuionResuelto, Pieza, preparar};

/// Los que pide el plan, el de un móvil estrecho y los dos que usa la web.
const ANCHOS: [i32; 6] = [320, 360, 390, 480, 768, 1280];

/// Lo que se puede dibujar encima de otra cosa: el tranvía va por su vía, la ventanilla enmarca unas casillas y el
/// camino va de puerta en puerta.
fn flota(n: &Nodo) -> bool {
    matches!(
        n.pieza,
        Pieza::Camino { .. }
            | Pieza::Ventanilla { .. }
            | Pieza::Tarjeta {
                tarjeta: ClaseTarjeta::Tranvia,
                ..
            }
    )
}

/// ¿Una pieza como `fuera` puede llevar dentro una como `dentro`?
fn puede_llevar(fuera: &Pieza, dentro: &Pieza) -> bool {
    use Pieza::*;
    match fuera {
        Zona { .. } => !matches!(dentro, Zona { .. }),
        Bandeja { .. } | Ambito { .. } => matches!(
            dentro,
            Ambito { .. }
                | Casillero { .. }
                | Campo { .. }
                | Casilla { .. }
                | Llave { .. }
                | Pase { .. }
        ),
        Casillero { .. } => matches!(
            dentro,
            Campo { .. } | Casilla { .. } | Llave { .. } | Pase { .. }
        ),
        Campo { .. } | Taquilla { .. } => matches!(dentro, Llave { .. } | Pase { .. }),
        Rampa { .. } | Salida { .. } => matches!(dentro, Ficha { .. }),
        Despacho { .. } => matches!(dentro, Despacho { .. }),
        _ => false,
    }
}

fn se_pisan(a: &Nodo, b: &Nodo) -> bool {
    a.x < b.x + b.ancho && b.x < a.x + a.ancho && a.y < b.y + b.alto && b.y < a.y + a.alto
}

fn contiene(a: &Nodo, b: &Nodo) -> bool {
    a.x <= b.x && a.y <= b.y && b.x + b.ancho <= a.x + a.ancho && b.y + b.alto <= a.y + a.alto
}

fn caja(n: &Nodo) -> String {
    format!("{} ({}, {}, {} x {})", n.id, n.x, n.y, n.ancho, n.alto)
}

/// Lo que está mal en el dibujo de un paso.
fn mirar_el_dibujo(d: &Disposicion, males: &mut Vec<String>) {
    let mut vistos = BTreeSet::new();
    for id in d.nodos.iter().map(|n| &n.id) {
        if !vistos.insert(id) {
            males.push(format!("dos piezas con el id {id}"));
        }
    }
    let mut vistos = BTreeSet::new();
    for id in d.conectores.iter().map(|c| &c.id) {
        if !vistos.insert(id) {
            males.push(format!("dos conectores con el id {id}"));
        }
    }
    for n in &d.nodos {
        let dentro = n.x >= 0 && n.y >= 0 && n.x + n.ancho <= d.ancho && n.y + n.alto <= d.alto;
        if !dentro || n.ancho <= 0 || n.alto <= 0 {
            males.push(format!("{} no cabe en {} x {}", caja(n), d.ancho, d.alto));
        }
        mirar_las_celdas(n, males);
    }
    for c in &d.conectores {
        for p in [c.desde, c.hasta] {
            if p.x < 0 || p.y < 0 || p.x > d.ancho || p.y > d.alto {
                males.push(format!("{} acaba fuera, en ({}, {})", c.id, p.x, p.y));
            }
        }
    }
    // Los nodos van en orden de dibujo: lo que contiene a otra cosa se dibuja antes.
    for (n, a) in d.nodos.iter().enumerate() {
        for b in &d.nodos[n + 1..] {
            if se_pisan(a, b)
                && !(flota(a) || flota(b))
                && !(puede_llevar(&a.pieza, &b.pieza) && contiene(a, b))
            {
                males.push(format!("{} y {} se pisan", caja(a), caja(b)));
            }
        }
    }
}

/// Las casillas de una taquilla, de un tramo de cinta, de un selector o del pie de un molde: dentro de su pieza y una al
/// lado de otra.
fn mirar_las_celdas(n: &Nodo, males: &mut Vec<String>) {
    let (celdas, alto): (&[Celda], i32) = match &n.pieza {
        Pieza::Taquilla { celdas, .. } => (celdas, 22),
        Pieza::Rotulo { celdas, .. } => (celdas, n.alto),
        Pieza::Selector { posiciones, .. } => (posiciones, 1),
        Pieza::Casillero {
            molde: Some(pie), ..
        } => {
            if let (Some(regla), Some(byte)) = (&pie.regla, pie.bytes.last())
                && regla.x < byte.x + byte.ancho
            {
                males.push(format!("en {}, la regla pisa los bytes", n.id));
            }
            if let Some(regla) = &pie.regla
                && regla.x + regla.ancho > n.ancho
            {
                males.push(format!("en {}, la regla se sale", n.id));
            }
            (&pie.bytes, 26)
        }
        _ => return,
    };
    for (i, a) in celdas.iter().enumerate() {
        if a.x < 0 || a.y < 0 || a.x + a.ancho > n.ancho || a.y + alto > n.alto {
            males.push(format!("la casilla {i} se sale de {}", caja(n)));
        }
        for b in &celdas[i + 1..] {
            if a.y == b.y && a.x < b.x + b.ancho && b.x < a.x + a.ancho {
                males.push(format!("en {} se pisan dos casillas", n.id));
            }
        }
    }
    // Un pase a un trozo cuenta bytes: tiene que haber una casilla por cada uno.
    if let Pieza::Taquilla {
        unidad: Unidad::Bytes,
        ocupado,
        celdas,
        ..
    } = &n.pieza
    {
        let bytes: usize = celdas.iter().map(|c| c.texto.len()).sum();
        if bytes > 0 && bytes != *ocupado {
            males.push(format!("{} tiene {ocupado} bytes y dibuja {bytes}", n.id));
        }
    }
}

/// De qué casillero o de qué campo sale la línea de un rótulo: el más pequeño que tiene a la altura en la que empieza.
fn quien_mira(d: &Disposicion, y: i32) -> &str {
    let filas = d.nodos.iter().filter(|n| {
        matches!(n.pieza, Pieza::Casillero { .. } | Pieza::Campo { .. })
            && (n.y..n.y + n.alto).contains(&y)
    });
    filas.min_by_key(|n| n.alto).map_or("nadie", |n| &n.id)
}

/// Lo que se recuerda de una lámina mientras se gira la manivela.
#[derive(Default)]
struct Recuerdo {
    /// Un `id` es siempre la misma clase de pieza: un pase no pasa a ser una taquilla.
    clases: BTreeMap<String, Discriminant<Pieza>>,
    /// La taquilla que abre cada llave.
    llaves: BTreeMap<String, u16>,
    /// Las zonas no se mueven ni se estrechan: x, y, ancho.
    zonas: BTreeMap<String, (i32, i32, i32)>,
    /// La línea de cada rótulo, por quien lo mira.
    lineas: BTreeMap<(String, (i32, i32)), String>,
}

impl Recuerdo {
    fn mirar(&mut self, d: &Disposicion, males: &mut Vec<String>) {
        for n in &d.nodos {
            let clase = discriminant(&n.pieza);
            if *self.clases.entry(n.id.clone()).or_insert(clase) != clase {
                males.push(format!("{} cambia de clase de pieza", n.id));
            }
            match n.pieza {
                Pieza::Llave { taquilla } => {
                    // Un estante al que no le cabe nada más se muda: la misma llave abre otra taquilla, y la de antes
                    // se queda vacía.
                    let vacia = |numero: u16| {
                        d.nodos.iter().any(|n| {
                            matches!(n.pieza, Pieza::Taquilla { numero: suyo, estado, .. }
                                if suyo == numero && estado != EstadoTaquilla::Ocupada)
                        })
                    };
                    if let Some(antes) = self.llaves.insert(n.id.clone(), taquilla)
                        && antes != taquilla
                        && !vacia(antes)
                    {
                        males.push(format!(
                            "la llave {} pasa de la {antes} a la {taquilla}",
                            n.id
                        ));
                    }
                }
                Pieza::Zona { .. } => {
                    let sitio = (n.x, n.y, n.ancho);
                    // La de los rótulos va debajo de todo, y puede bajar.
                    let suya = *self.zonas.entry(n.id.clone()).or_insert(sitio);
                    if suya != sitio && n.id != "zona-rotulos" {
                        males.push(format!("{} salta de {suya:?} a {sitio:?}", n.id));
                    }
                }
                _ => {}
            }
        }
        for c in &d.conectores {
            if c.clase == ClaseConector::Rotulo {
                let quien = quien_mira(d, c.desde.y).to_string();
                let rotulo = (c.hasta.x, c.hasta.y);
                let suyo = self.lineas.entry((quien, rotulo)).or_insert(c.id.clone());
                if *suyo != c.id {
                    males.push(format!("la línea {suyo} pasa a ser {}", c.id));
                }
            }
        }
    }
}

/// Todo lo que está mal en una lámina, con el paso.
fn mirar(lamina: &GuionResuelto) -> Vec<String> {
    let mut recuerdo = Recuerdo::default();
    let mut todos = Vec::new();
    for paso in &lamina.pasos {
        let mut males = Vec::new();
        mirar_el_dibujo(&paso.disposicion, &mut males);
        recuerdo.mirar(&paso.disposicion, &mut males);
        let donde = format!("{} a {}, paso {}", lamina.id, lamina.ancho, paso.numero);
        todos.extend(males.into_iter().map(|mal| format!("{donde}: {mal}")));
    }
    todos
}

fn tanda_al_azar(semilla: u64) {
    let mut azar = Azar::nuevo(semilla);
    let mut miradas = 0;
    while miradas < 2_500 {
        let guion = programa(&mut azar);
        // La mitad, a los anchos de verdad; la otra mitad, a cualquiera.
        let ancho = match azar.hasta(2) {
            0 => ANCHOS[azar.hasta(ANCHOS.len() as u64) as usize],
            _ => 320 + azar.hasta(1081) as i32,
        };
        let Ok(lamina) = preparar(&guion, ancho) else {
            continue;
        };
        miradas += 1;
        let males = mirar(&lamina);
        assert!(males.is_empty(), "{}\n{}", guion.codigo, males.join("\n"));
    }
}

#[test]
fn nada_se_pisa_ni_cambia_de_id_al_azar_1() {
    tanda_al_azar(11);
}

#[test]
fn nada_se_pisa_ni_cambia_de_id_al_azar_2() {
    tanda_al_azar(12);
}

#[test]
fn nada_se_pisa_ni_cambia_de_id_al_azar_3() {
    tanda_al_azar(13);
}

#[test]
fn nada_se_pisa_ni_cambia_de_id_al_azar_4() {
    tanda_al_azar(14);
}

/// Los guiones escritos a mano, a todos los anchos: ahí están los tableros, los moldes y los talleres.
fn los_escritos(escritos: Vec<Guion>, al_menos: usize) {
    let mut males = Vec::new();
    for guion in &escritos {
        for ancho in ANCHOS {
            let lamina = preparar(guion, ancho).unwrap_or_else(|e| panic!("{}: {e}", guion.id));
            males.extend(mirar(&lamina));
        }
    }
    // Todos juntos: así se ve de una vez en cuántas láminas pasa lo mismo.
    let cuantos = males.len();
    males.truncate(60);
    assert!(cuantos == 0, "{cuantos} problemas:\n{}", males.join("\n"));
    assert!(escritos.len() > al_menos, "solo hay {}", escritos.len());
}

#[test]
fn nada_se_pisa_ni_cambia_de_id_en_los_guiones_del_juego() {
    los_escritos(guiones().into_iter().map(|(_, g)| g).collect(), 200);
}

#[test]
fn nada_se_pisa_ni_cambia_de_id_en_los_casos() {
    los_escritos(casos().into_iter().map(|(g, _)| g).collect(), 100);
}

/// Lo de arriba no vale de nada si no ve un dibujo mal hecho.
#[test]
fn un_dibujo_mal_hecho_se_nota() {
    let mut azar = Azar::nuevo(1);
    let lamina = preparar(&programa(&mut azar), 480).unwrap();
    let dibujo = lamina.pasos.last().unwrap().disposicion.clone();
    let mut males = Vec::new();
    mirar_el_dibujo(&dibujo, &mut males);
    assert_eq!(males, Vec::<String>::new());

    let pieza = |id: &str, x| Nodo {
        id: id.into(),
        x,
        y: 0,
        ancho: 20,
        alto: 20,
        halo: false,
        marca: Marca::Ninguna,
        pieza: Pieza::Llave { taquilla: 8 },
    };
    let mal = |nodos: Vec<Nodo>| {
        let mut males = Vec::new();
        let d = Disposicion {
            ancho: 100,
            alto: 100,
            lado_a_lado: false,
            nodos,
            conectores: Vec::new(),
        };
        mirar_el_dibujo(&d, &mut males);
        males.len()
    };
    assert_eq!(mal(vec![pieza("l1", 0), pieza("l2", 20)]), 0);
    assert_eq!(mal(vec![pieza("l1", 0), pieza("l2", 19)]), 1);
    assert_eq!(mal(vec![pieza("l1", 0), pieza("l1", 20)]), 1);
    assert_eq!(mal(vec![pieza("l1", 90)]), 1);
}
