// =====================================================================
//  REVIENTACAJAS · el golpe del siglo          (JUEGO COMPLETO)
// =====================================================================
//  Ejecútalo con:     cargo run
//  Pruebas:           cargo test
//
//  ¿Estás empezando desde cero? NO empieces leyendo este archivo.
//  Sigue las etapas de la carpeta `examples/` (lee el README.md).
//  Cuando llegues aquí al final, entenderás casi todo lo que hay.
//
//  El juego está repartido en MÓDULOS (varios archivos). Cada `mod`
//  de abajo le dice a Rust: "existe src/<nombre>.rs, inclúyelo".
// =====================================================================

mod ajustes; // números para ajustar la dificultad
mod caja; // la caja fuerte, su código y sus pistas
mod comandos; // entender lo que escribe el jugador
mod entrada; // leer del teclado
mod jugador; // el ladrón (tú)
mod tienda; // el mercado negro

use ajustes::{ALARMAS_MAXIMAS, BONUS_POR_INTENTO, INTENTOS_SILENCIADOR};
use caja::{Caja, TipoCaja};
use comandos::Comando;
use jugador::Jugador;

/// Las tres formas en que puede terminar el golpe a una caja.
enum Resultado {
    Abierta,
    Alarma,
    Huida,
}

/// `main` es donde empieza el programa. Siempre.
fn main() {
    mostrar_titulo();

    let nombre = entrada::preguntar("¿Cómo te llaman en el mundo del hampa?");
    // Si el jugador no escribe nada, le ponemos un apodo por defecto.
    let nombre = if nombre.is_empty() {
        String::from("El Gato")
    } else {
        nombre
    };
    let mut jugador = Jugador::nuevo(nombre);

    println!();
    println!(
        "Bienvenido, {}. Esta noche hay cinco cajas esperándote.",
        jugador.nombre
    );
    mostrar_instrucciones();
    entrada::pausa();

    // La noche: una lista con las cajas en orden de dificultad.
    let noche = [
        TipoCaja::Hucha,
        TipoCaja::Hucha,
        TipoCaja::Fuerte,
        TipoCaja::Fuerte,
        TipoCaja::Banco,
    ];

    for (indice, tipo) in noche.iter().enumerate() {
        println!();
        println!("===============  GOLPE {} DE {}  ===============", indice + 1, noche.len());
        jugador.mostrar();
        tienda::visitar(&mut jugador);

        // `*tipo` "saca" el valor de la referencia que nos da `iter()`.
        match asaltar_caja(&mut jugador, *tipo) {
            Resultado::Abierta => jugador.cajas_abiertas += 1,
            Resultado::Huida => println!("Sales por la ventana sin hacer ruido. Mejor no arriesgar..."),
            Resultado::Alarma => {
                jugador.alarmas += 1;
                if jugador.esta_detenido() {
                    break; // `break` sale del bucle `for`: se acabó la noche.
                }
                println!(
                    "Consigues escapar por los pelos. Alarmas: {}/{ALARMAS_MAXIMAS}",
                    jugador.alarmas
                );
            }
        }
        entrada::pausa();
    }

    mostrar_final(&mut jugador);
}

/// El golpe a UNA caja: se repite hasta que la abres, huyes o salta la alarma.
fn asaltar_caja(jugador: &mut Jugador, tipo: TipoCaja) -> Resultado {
    let mut caja = Caja::nueva(tipo);

    println!("{}", tipo.dibujo());
    println!(
        "Delante de ti, una {} de {} dígitos. Tienes {} intentos antes de que salte la alarma.",
        tipo.nombre(),
        tipo.digitos(),
        caja.intentos_restantes
    );

    // `loop` repite para siempre... hasta que un `return` nos saca.
    loop {
        println!();
        println!(
            "Escribe {} dígitos  (e = estetoscopio x{}, s = silenciador x{}, h = huir, ? = ayuda)",
            tipo.digitos(),
            jugador.estetoscopios,
            jugador.silenciadores
        );
        let texto = entrada::leer_linea();

        match comandos::interpretar(&texto, tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                let abierta = caja.probar(intento);
                caja.mostrar();

                if abierta {
                    let botin = tipo.botin_aleatorio();
                    let bonus = caja.intentos_restantes * BONUS_POR_INTENTO;
                    println!();
                    println!("  *** ¡CLIC! La {} se abre. ***", tipo.nombre());
                    println!("  Botín: {botin} monedas  +  bonus por rapidez: {bonus}");
                    jugador.dinero += botin + bonus;
                    return Resultado::Abierta;
                }

                if caja.intentos_restantes == 0 {
                    println!();
                    println!("  ¡¡RIIIIIIIIING!! ¡Salta la alarma!");
                    println!("  El código era {}.", caja.codigo_texto());
                    return Resultado::Alarma;
                }
            }
            Ok(Comando::Estetoscopio) => usar_estetoscopio(jugador, &mut caja),
            Ok(Comando::Silenciador) => usar_silenciador(jugador, &mut caja),
            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Ayuda) => mostrar_instrucciones(),
            Err(mensaje) => println!("  {mensaje}"),
        }
    }
}

fn usar_estetoscopio(jugador: &mut Jugador, caja: &mut Caja) {
    if jugador.estetoscopios == 0 {
        println!("  No tienes estetoscopios. Se compran en el mercado negro.");
        return;
    }
    match caja.usar_estetoscopio() {
        Some((posicion, digito)) => {
            jugador.estetoscopios -= 1;
            println!(
                "  Apoyas el estetoscopio... clic, clic... ¡La posición {} es un {digito}!",
                posicion + 1
            );
            caja.mostrar();
        }
        None => println!("  Ya conoces todos los dígitos. ¡Guarda el estetoscopio!"),
    }
}

fn usar_silenciador(jugador: &mut Jugador, caja: &mut Caja) {
    if jugador.silenciadores == 0 {
        println!("  No tienes silenciadores. Se compran en el mercado negro.");
        return;
    }
    jugador.silenciadores -= 1;
    caja.intentos_restantes += INTENTOS_SILENCIADOR;
    println!(
        "  Cortas un cable de la alarma. +{INTENTOS_SILENCIADOR} intentos (ahora tienes {}).",
        caja.intentos_restantes
    );
}

fn mostrar_titulo() {
    println!();
    println!("  ====================================================");
    println!("        R E V I E N T A C A J A S");
    println!("              el golpe del siglo");
    println!("  ====================================================");
    println!();
}

fn mostrar_instrucciones() {
    println!();
    println!("CÓMO SE JUEGA");
    println!("  Cada caja tiene un código secreto de dígitos DISTINTOS (del 0 al 9).");
    println!("  Escribe una combinación (por ejemplo 482) y pulsa Enter.");
    println!("  La cerradura te da una pista por cada dígito:");
    println!("     #   dígito correcto y en su sitio");
    println!("     ~   el dígito está en el código, pero en otro sitio");
    println!("     .   ese dígito no está en el código");
    println!("  Si se te acaban los intentos, salta la alarma.");
    println!("  Si la alarma salta {ALARMAS_MAXIMAS} veces, te atrapa la policía.");
    println!();
    println!("COMANDOS DELANTE DE UNA CAJA");
    println!("  e   usar un estetoscopio (revela un dígito)");
    println!("  s   usar un silenciador (+{INTENTOS_SILENCIADOR} intentos)");
    println!("  h   huir (no te llevas nada, pero no salta la alarma)");
    println!("  ?   ver esta ayuda");
}

fn mostrar_final(jugador: &mut Jugador) {
    println!();
    println!("  ====================================================");
    if jugador.esta_detenido() {
        println!("  ¡SIRENAS! La policía te rodea. Se acabó la noche.");
        println!("  Te confiscan la mitad del botín...");
        jugador.dinero /= 2;
    } else {
        println!("  Amanece. Vuelves a casa con los bolsillos llenos.");
    }

    // Un `if` también puede DEVOLVER un valor, que guardamos en `rango`.
    let rango = if jugador.dinero < 200 {
        "Ratero de barrio"
    } else if jugador.dinero < 600 {
        "Carterista profesional"
    } else if jugador.dinero < 1200 {
        "Ladrón de guante blanco"
    } else {
        "LEYENDA DEL HAMPA"
    };

    println!();
    println!("  Ladrón:          {}", jugador.nombre);
    println!("  Cajas abiertas:  {} de 5", jugador.cajas_abiertas);
    println!("  Dinero final:    {} monedas", jugador.dinero);
    println!("  Rango:           {rango}");
    println!("  ====================================================");
    println!();
}
