//! `nucleo::clasico` contra el juego de terminal **de verdad**.
//!
//! Esta prueba no compara con una lista de resultados apuntados a mano: compila los archivos de
//! `src/` tal como están y juega las dos cajas a la vez. Si algún día se cambia `clasico` y deja de
//! comportarse como el original, falla.
//!
//! Los archivos de `src/` están congelados y aquí solo se leen. Entran con `include!` y no con
//! `#[path]` porque `cargo fmt` sigue los `#[path]` y les cambiaría el formato.

use nucleo::Azar;
use nucleo::clasico::{self, Pista, Situacion, TipoCaja};
use rand::Rng;

/// Los módulos del juego de terminal que hacen falta. Se buscan entre ellos con `crate::`, así que
/// tienen que estar en la raíz de esta prueba y llamarse igual.
macro_rules! del_terminal {
    ($($modulo:ident),*) => {$(
        #[allow(dead_code, clippy::all)]
        mod $modulo {
            include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/", stringify!($modulo), ".rs"));
        }
    )*};
}
del_terminal!(ajustes, arte, caja, comandos, estilo);

const TIPOS: [(TipoCaja, caja::TipoCaja); 3] = [
    (TipoCaja::Hucha, caja::TipoCaja::Hucha),
    (TipoCaja::Fuerte, caja::TipoCaja::Fuerte),
    (TipoCaja::Banco, caja::TipoCaja::Banco),
];

fn simbolos_nuestros(pistas: &[Pista]) -> String {
    pistas.iter().map(Pista::simbolo).collect()
}

fn simbolos_del_terminal(pistas: &[caja::Pista]) -> String {
    pistas.iter().map(|p| p.simbolo()).collect()
}

/// Lo mismo, con los números del tipo que usa cada uno.
fn en_u32(cifras: &[u8]) -> Vec<u32> {
    cifras.iter().map(|c| u32::from(*c)).collect()
}

/// Una combinación al azar de cifras distintas.
fn al_azar(longitud: usize, azar: &mut Azar) -> Vec<u8> {
    let mut cifras: Vec<u8> = (0..10).collect();
    azar.barajar(&mut cifras);
    cifras.truncate(longitud);
    cifras
}

fn como_texto(cifras: &[u8]) -> String {
    cifras.iter().map(ToString::to_string).collect()
}

#[test]
fn las_cajas_tienen_las_mismas_cifras_e_intentos() {
    for (nuestro, suyo) in TIPOS {
        assert_eq!(nuestro.cifras(), suyo.digitos());
        assert_eq!(u32::from(nuestro.intentos()), suyo.intentos());
    }
    assert_eq!(
        u32::from(clasico::INTENTOS_SILENCIADOR),
        ajustes::INTENTOS_SILENCIADOR
    );
}

/// Con 3 cifras se pueden probar **todas** las parejas: 720 combinaciones por 720 intentos.
#[test]
fn las_pistas_son_iguales_en_todos_los_casos_de_tres_cifras() {
    let todas: Vec<Vec<u8>> = (0..1000)
        .map(|n| vec![(n / 100) as u8, (n / 10 % 10) as u8, (n % 10) as u8])
        .filter(|c| c[0] != c[1] && c[0] != c[2] && c[1] != c[2])
        .collect();
    assert_eq!(todas.len(), 720);
    let todas_u32: Vec<Vec<u32>> = todas.iter().map(|c| en_u32(c)).collect();
    for (combinacion, combinacion_u32) in todas.iter().zip(&todas_u32) {
        for (intento, intento_u32) in todas.iter().zip(&todas_u32) {
            assert_eq!(
                simbolos_nuestros(&clasico::calcular_pistas(combinacion, intento)),
                simbolos_del_terminal(&caja::calcular_pistas(combinacion_u32, intento_u32)),
                "combinación {combinacion:?}, intento {intento:?}"
            );
        }
    }
}

/// Partidas enteras a las dos cajas, con la misma combinación y los mismos intentos.
#[test]
fn una_partida_entera_va_igual_en_las_dos() {
    let mut azar = Azar::desde_semilla(2027);
    let (mut abiertas, mut alarmas) = (0, 0);
    for vuelta in 0..3_000 {
        let (nuestro, suyo) = TIPOS[vuelta % 3];
        // La combinación la pone el juego de terminal, que es quien no deja elegirla.
        let mut terminal = caja::Caja::nueva(suyo);
        let secreta = terminal.codigo_texto();
        let mut nuestra = clasico::Caja::con_combinacion(nuestro, &secreta).unwrap();

        // A veces se pone un silenciador, que en la terminal es sumar intentos.
        if vuelta % 5 == 0 {
            nuestra.poner_silenciador();
            terminal.intentos_restantes += ajustes::INTENTOS_SILENCIADOR;
        }
        loop {
            // Uno de cada seis intentos es el bueno: así hay partidas ganadas y perdidas.
            let cifras = match azar.menor_que(6) {
                0 => secreta.bytes().map(|b| b - b'0').collect(),
                _ => al_azar(nuestro.cifras(), &mut azar),
            };
            let abierta = terminal.probar(en_u32(&cifras));
            let intento = nuestra.probar(cifras).expect("la caja está en juego");

            let ultimo = terminal.historial.last().unwrap();
            assert_eq!(en_u32(&intento.cifras), ultimo.digitos);
            assert_eq!(
                simbolos_nuestros(&intento.pistas),
                simbolos_del_terminal(&ultimo.pistas)
            );
            assert_eq!(
                u32::from(nuestra.intentos_restantes()),
                terminal.intentos_restantes
            );
            // El mismo orden que `asaltar_caja` en `src/main.rs`: primero se mira si se ha abierto.
            let esperada = if abierta {
                Situacion::Abierta
            } else if terminal.intentos_restantes == 0 {
                Situacion::Alarma
            } else {
                Situacion::EnJuego
            };
            assert_eq!(nuestra.situacion(), esperada);
            match esperada {
                Situacion::EnJuego => continue,
                Situacion::Abierta => abiertas += 1,
                Situacion::Alarma => alarmas += 1,
            }
            break;
        }
        assert_eq!(nuestra.intentos().len(), terminal.historial.len());
        assert_eq!(
            como_texto(nuestra.combinacion_descubierta().unwrap()),
            secreta
        );
    }
    // Que la prueba haya visto de verdad los dos finales.
    assert!(abiertas > 500 && alarmas > 500, "{abiertas} y {alarmas}");
}

#[test]
fn el_estetoscopio_revela_todas_las_cifras_y_se_agota_en_las_dos() {
    let mut azar = Azar::desde_semilla(9);
    for (nuestro, suyo) in TIPOS {
        let mut terminal = caja::Caja::nueva(suyo);
        let mut nuestra =
            clasico::Caja::con_combinacion(nuestro, &terminal.codigo_texto()).unwrap();
        let mut oidas_terminal = Vec::new();
        let mut oidas_nuestras = Vec::new();
        for _ in 0..nuestro.cifras() {
            oidas_terminal.push(terminal.usar_estetoscopio().unwrap());
            let (posicion, cifra) = nuestra.usar_estetoscopio(&mut azar).unwrap();
            oidas_nuestras.push((posicion, u32::from(cifra)));
        }
        // Cada una las revela en su orden, al azar: al final, las mismas.
        oidas_terminal.sort();
        oidas_nuestras.sort();
        assert_eq!(oidas_nuestras, oidas_terminal);
        assert_eq!(terminal.usar_estetoscopio(), None);
        assert_eq!(nuestra.usar_estetoscopio(&mut azar), None);
    }
}

/// Lo que se teclea se acepta o se rechaza igual. Los textos de error pueden ser distintos: la
/// terminal habla de comandos que aquí no existen.
#[test]
fn se_aceptan_y_se_rechazan_las_mismas_combinaciones() {
    let mut casos: Vec<String> = [
        "", " ", "482", " 4 8 2 ", "442", "4a2", "48", "48210", "٣21",
    ]
    .map(String::from)
    .into();
    // Y 5000 textos al azar con lo que más se confunde: cifras, espacios y alguna letra.
    let letras: Vec<char> = "0123456789 ax-".chars().collect();
    let mut generador = rand::rng();
    for _ in 0..5_000 {
        let longitud = generador.random_range(0..7);
        casos.push(
            (0..longitud)
                .map(|_| letras[generador.random_range(0..letras.len())])
                .collect(),
        );
    }
    let mut aceptadas = 0;
    for texto in casos {
        for longitud in 3..=5 {
            let nuestra = clasico::leer_combinacion(&texto, longitud).ok();
            let suya = match comandos::interpretar(&texto, longitud) {
                Ok(comandos::Comando::Probar(digitos)) => Some(digitos),
                _ => None,
            };
            aceptadas += usize::from(suya.is_some());
            assert_eq!(nuestra.map(|c| en_u32(&c)), suya, "texto {texto:?}");
        }
    }
    assert!(aceptadas > 100, "solo {aceptadas} aceptadas");
}
