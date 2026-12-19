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

mod ajustes; // números para ajustar la dificultad (y la pantalla)
mod arte; // los dibujos hechos con letras y sus colores
mod caja; // la caja fuerte, su código y sus pistas
mod comandos; // entender lo que escribe el jugador
mod entrada; // leer del teclado
mod estilo; // colores, marcos y efectos de la pantalla
mod jugador; // el ladrón (tú)
mod pantalla; // las pantallas grandes: título, alarma, final...
mod tienda; // el mercado negro

use ajustes::{ALARMAS_MAXIMAS, BONUS_POR_INTENTO, INTENTOS_SILENCIADOR};
use caja::{Caja, Pista, TipoCaja};
use comandos::Comando;
use jugador::{Jugador, Resultado};

/// La noche: las cajas en orden de dificultad.
///
/// Es una CONSTANTE (`const`) con un "array": una lista de tamaño fijo.
/// `[TipoCaja; 5]` se lee "5 elementos de tipo TipoCaja". Al estar
/// fuera de `main`, otros archivos pueden usarla con `crate::NOCHE`
/// (`crate` significa "la raíz del proyecto", o sea, este archivo).
const NOCHE: [TipoCaja; 5] = [
    TipoCaja::Hucha,
    TipoCaja::Hucha,
    TipoCaja::Fuerte,
    TipoCaja::Fuerte,
    TipoCaja::Banco,
];

/// `main` es donde empieza el programa. Siempre.
fn main() {
    pantalla::mostrar_titulo();

    let nombre = entrada::preguntar(&estilo::titulo(
        "  ¿Cómo te llaman en el mundo del hampa?",
    ));
    // Si el jugador no escribe nada, le ponemos un apodo por defecto.
    let nombre = if nombre.is_empty() {
        String::from("El Gato")
    } else {
        nombre
    };
    let mut jugador = Jugador::nuevo(nombre);

    estilo::limpiar_pantalla();
    println!();
    estilo::teclear(
        &format!(
            "  Bienvenido, {}. Esta noche hay cinco cajas esperándote.",
            jugador.nombre
        ),
        estilo::AMBAR,
    );
    pantalla::mostrar_instrucciones();
    entrada::pausa();

    // Recorremos la noche caja a caja. `for tipo in NOCHE` nos da cada
    // elemento de la lista, uno detrás de otro.
    for tipo in NOCHE {
        tienda::visitar(&mut jugador);

        let resultado = asaltar_caja(&mut jugador, tipo);
        // Apuntamos cómo acabó este golpe (para la cabecera y el final).
        jugador.ruta.push(resultado);

        match resultado {
            Resultado::Abierta => jugador.cajas_abiertas += 1,
            Resultado::Huida => {
                println!();
                estilo::teclear(
                    "  Sales por la ventana sin hacer ruido. Mejor no arriesgar...",
                    estilo::GRIS,
                );
            }
            Resultado::Alarma => {
                jugador.alarmas += 1;
                if jugador.esta_detenido() {
                    break; // `break` sale del bucle `for`: se acabó la noche.
                }
                println!();
                println!(
                    "  {} {}",
                    estilo::aviso("Consigues escapar por los pelos."),
                    estilo::peligro(&format!("Alarmas: {}/{ALARMAS_MAXIMAS}", jugador.alarmas))
                );
                println!(
                    "  {}",
                    estilo::tenue("La policía ya conoce tu cara. Una más y estás perdido.")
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
    // El mensaje que contestó la caja a lo último que hiciste. Lo
    // enseñamos debajo del panel después de redibujar la pantalla.
    let mut aviso = String::new();
    let mut ver_ayuda = false;
    let mut primera_vez = true;

    // `loop` repite para siempre... hasta que un `return` nos saca.
    loop {
        if ver_ayuda {
            // Con la ayuda no cabe todo en pantalla: enseñamos solo la
            // cabecera y las reglas. El panel vuelve en el siguiente turno.
            estilo::limpiar_pantalla();
            jugador.mostrar();
            pantalla::mostrar_instrucciones();
            ver_ayuda = false;
        } else {
            dibujar_escena(jugador, &caja, primera_vez);
            primera_vez = false;
        }
        if !aviso.is_empty() {
            println!();
            println!("{aviso}");
        }
        println!();
        println!(
            "  Escribe {} dígitos y pulsa Enter.",
            estilo::dorado(&tipo.digitos().to_string())
        );
        println!(
            "  {} estetoscopio x{}   {} silenciador x{}   {} huir   {} ayuda",
            estilo::tecla("e"),
            jugador.estetoscopios,
            estilo::tecla("s"),
            jugador.silenciadores,
            estilo::tecla("h"),
            estilo::tecla("?")
        );
        let texto = entrada::leer_linea();
        aviso = String::new();

        match comandos::interpretar(&texto, tipo.digitos()) {
            Ok(Comando::Probar(intento)) => {
                let abierta = caja.probar(intento);

                if abierta {
                    let botin = tipo.botin_aleatorio();
                    let bonus = caja.intentos_restantes * BONUS_POR_INTENTO;
                    jugador.dinero += botin + bonus;
                    dibujar_escena(jugador, &caja, false);
                    pantalla::mostrar_botin(tipo.nombre(), botin, bonus);
                    return Resultado::Abierta;
                }

                if caja.intentos_restantes == 0 {
                    dibujar_escena(jugador, &caja, false);
                    pantalla::mostrar_alarma(&caja.codigo_fichas());
                    return Resultado::Alarma;
                }

                aviso = comentar_intento(jugador, &caja);
            }
            Ok(Comando::Estetoscopio) => aviso = usar_estetoscopio(jugador, &mut caja),
            Ok(Comando::Silenciador) => aviso = usar_silenciador(jugador, &mut caja),
            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Ayuda) => ver_ayuda = true,
            Err(mensaje) => aviso = estilo::aviso(&format!("  ¡Ojo! {mensaje}")),
        }
    }
}

/// Borra la pantalla y dibuja la cabecera, la caja y su panel.
/// Mientras no hayas probado nada, también se ve el dibujo de la caja.
fn dibujar_escena(jugador: &Jugador, caja: &Caja, con_efectos: bool) {
    estilo::limpiar_pantalla();
    jugador.mostrar();

    if caja.historial.is_empty() {
        println!();
        let tipo = caja.tipo;
        estilo::mostrar_dibujo(tipo.dibujo(), tipo.paleta(), con_efectos);
        let frase_caja = format!(
            "  Delante de ti, una {} de {} dígitos.",
            tipo.nombre(),
            tipo.digitos()
        );
        let frase_intentos = format!(
            "  Tienes {} intentos antes de que salte la alarma.",
            caja.intentos_restantes
        );
        if con_efectos {
            estilo::teclear(&frase_caja, estilo::AMBAR);
            estilo::teclear(&frase_intentos, estilo::GRIS);
        } else {
            println!("{}", estilo::aviso(&frase_caja));
            println!("{}", estilo::tenue(&frase_intentos));
        }
    }

    caja.mostrar();
}

/// Un comentario sobre el último intento: cuántos aciertos hubo, con
/// un poco de teatro, y un aviso si queda un solo intento.
fn comentar_intento(jugador: &Jugador, caja: &Caja) -> String {
    let digitos = caja.tipo.digitos();
    let mut exactos = 0;
    let mut desplazados = 0;
    // `last()` devuelve el último elemento de la lista, si lo hay.
    if let Some(ultimo) = caja.historial.last() {
        for pista in &ultimo.pistas {
            match pista {
                Pista::Exacto => exactos += 1,
                Pista::Desplazado => desplazados += 1,
                Pista::Nada => {}
            }
        }
    }

    let frase = if exactos == 0 && desplazados == 0 {
        "Silencio total: ninguno de esos dígitos está en el código."
    } else if exactos + 1 == digitos {
        "¡Casi! Notas cómo la cerradura empieza a ceder..."
    } else if desplazados == digitos {
        "Todos los dígitos están... pero bailando de sitio."
    } else if exactos > 0 {
        "La rueda hace clic. Vas por buen camino."
    } else {
        "Algo suena dentro, pero nada encaja todavía."
    };

    let mut texto = format!(
        "  {}\n  {}",
        estilo::info(&format!(
            "{exactos} en su sitio · {desplazados} en otro sitio."
        )),
        estilo::tenue(frase)
    );

    if caja.intentos_restantes == 1 {
        texto.push_str(&format!(
            "\n  {}",
            estilo::peligro("¡ÚLTIMO INTENTO! La alarma está a punto de saltar.")
        ));
        if jugador.silenciadores > 0 {
            texto.push_str(&format!(
                "\n  {}",
                estilo::info("Consejo: usa un silenciador con la tecla s.")
            ));
        }
    }
    texto
}

fn usar_estetoscopio(jugador: &mut Jugador, caja: &mut Caja) -> String {
    if jugador.estetoscopios == 0 {
        return estilo::aviso("  No tienes estetoscopios. Se compran en el mercado negro.");
    }
    match caja.usar_estetoscopio() {
        Some((posicion, digito)) => {
            jugador.estetoscopios -= 1;
            println!();
            estilo::teclear(
                "  Apoyas el estetoscopio en la puerta... clic... clic...",
                estilo::GRIS,
            );
            estilo::esperar(300);
            format!(
                "  {} {}",
                estilo::info(&format!("¡La posición {} es un", posicion + 1)),
                estilo::exito(&format!("{digito}!"))
            )
        }
        None => estilo::aviso("  Ya conoces todos los dígitos. ¡Guarda el estetoscopio!"),
    }
}

fn usar_silenciador(jugador: &mut Jugador, caja: &mut Caja) -> String {
    if jugador.silenciadores == 0 {
        return estilo::aviso("  No tienes silenciadores. Se compran en el mercado negro.");
    }
    jugador.silenciadores -= 1;
    caja.intentos_restantes += INTENTOS_SILENCIADOR;
    println!();
    estilo::teclear(
        "  Cortas un cable de la alarma con mucho pulso... zzzt.",
        estilo::GRIS,
    );
    estilo::esperar(300);
    format!(
        "  {} {}",
        estilo::exito(&format!("+{INTENTOS_SILENCIADOR} intentos.")),
        estilo::info(&format!("Ahora tienes {}.", caja.intentos_restantes))
    )
}

fn mostrar_final(jugador: &mut Jugador) {
    if jugador.esta_detenido() {
        let antes = jugador.dinero;
        jugador.dinero /= 2; // la policía te quita la mitad
        pantalla::mostrar_detencion(antes, jugador.dinero);
    } else {
        pantalla::mostrar_amanecer();
    }

    // Un `if` también puede DEVOLVER un valor. Aquí devuelve una
    // "tupla" con dos cosas: el nombre del rango y su nivel (1 a 4).
    let (rango, nivel) = if jugador.dinero < 200 {
        ("Ratero de barrio", 1)
    } else if jugador.dinero < 600 {
        ("Carterista profesional", 2)
    } else if jugador.dinero < 1200 {
        ("Ladrón de guante blanco", 3)
    } else {
        ("Leyenda del hampa", 4)
    };

    pantalla::mostrar_expediente(jugador, rango, nivel);
}
