// =====================================================================
//  PANTALLA: las pantallas "grandes" del juego
// =====================================================================
//  Título, instrucciones, botín, alarma, policía, amanecer y el
//  expediente final. Aquí no se decide NADA de las reglas: main.rs
//  decide qué pasa, y estas funciones solo lo enseñan bonito.
// =====================================================================

use crate::ajustes::{ALARMAS_MAXIMAS, INTENTOS_SILENCIADOR};
use crate::arte;
use crate::caja::Pista;
use crate::estilo;
use crate::jugador::Jugador;

// ---------------------------------------------------------------------
//  AYUDANTES
// ---------------------------------------------------------------------

/// Escribe `texto` centrado en una línea del ancho de los marcos.
fn centrado(texto: &str) -> String {
    // Los marcos miden ANCHO + 4 columnas en total.
    let total = estilo::ANCHO + 4;
    let sangria = total.saturating_sub(estilo::ancho_visible(texto)) / 2;
    format!("{}{texto}", estilo::repetir(" ", sangria))
}

/// Separa las letras con espacios: "BANCO" -> "B A N C O".
fn espaciado(texto: &str) -> String {
    let mut resultado = String::new();
    for letra in texto.chars() {
        // Antes de cada letra (menos la primera) ponemos un espacio.
        if !resultado.is_empty() {
            resultado.push(' ');
        }
        resultado.push(letra);
    }
    resultado
}

/// Una línea del marco doble (un atajo para escribir menos).
fn linea(texto: &str, color: &str) {
    println!("{}", estilo::marco_linea(&estilo::DOBLE, texto, color));
}

/// Dibuja un logo de letras gigantes con un color distinto en cada
/// fila (el degradado) y las "sombras" en rojo oscuro.
fn mostrar_logo(logo: &str, sangria: usize) {
    for (fila, texto) in logo.trim_start_matches('\n').lines().enumerate() {
        // `%` es el resto de la división: si hubiera más filas que
        // colores, volveríamos a empezar por el primero.
        let color = arte::DEGRADADO_LOGO[fila % arte::DEGRADADO_LOGO.len()];
        let mut pintada = String::new();
        for caracter in texto.chars() {
            let trozo = caracter.to_string();
            if caracter == '█' {
                pintada.push_str(&estilo::pintar(&trozo, color));
            } else if caracter == ' ' {
                pintada.push(' ');
            } else {
                pintada.push_str(&estilo::pintar(&trozo, estilo::ROJO_OSCURO));
            }
        }
        println!("{}{pintada}", estilo::repetir(" ", sangria));
        estilo::esperar(45);
    }
}

// ---------------------------------------------------------------------
//  TÍTULO E INSTRUCCIONES
// ---------------------------------------------------------------------

pub fn mostrar_titulo() {
    estilo::limpiar_pantalla();
    println!();
    estilo::mostrar_dibujo(arte::CIUDAD_NOCHE, arte::paleta_noche, true);
    println!();
    mostrar_logo(arte::LOGO_REVIENTA, 4);
    // "CAJAS" mide 40 columnas y "REVIENTA" 63: lo centramos debajo.
    mostrar_logo(arte::LOGO_CAJAS, 4 + (63 - 40) / 2);
    println!();
    let raya = estilo::pintar(&estilo::repetir("─", 12), estilo::ROJO_OSCURO);
    println!(
        "    {raya}  {}  {raya}",
        estilo::titulo(&espaciado("EL GOLPE DEL SIGLO"))
    );
    println!();
    estilo::teclear(
        "             Una noche. Cinco cajas. Ni una alarma de más.",
        estilo::GRIS,
    );
    println!();
}

/// Las reglas, dentro de un marco, con fichas de ejemplo de colores.
pub fn mostrar_instrucciones() {
    let borde = &estilo::DOBLE;
    let color = estilo::ACERO;
    println!();
    println!(
        "{}",
        estilo::marco_arriba(borde, &estilo::titulo("CÓMO SE JUEGA"), color)
    );
    linea("", color);
    linea(
        "  Cada caja esconde un código de dígitos DISTINTOS (0 al 9).",
        color,
    );
    linea(
        &format!(
            "  Escribe una combinación (por ejemplo {}) y pulsa Enter.",
            estilo::dorado("482")
        ),
        color,
    );
    linea("  La cerradura te da una pista por cada dígito:", color);
    linea("", color);

    // Un ejemplo de cada pista, con su ficha de color y su símbolo.
    // Esto es una lista de tuplas: (dígito, pista, explicación).
    let ejemplos = [
        ('4', Pista::Exacto, "dígito correcto y en su sitio"),
        ('8', Pista::Desplazado, "está en el código, pero en otro sitio"),
        ('2', Pista::Nada, "no está en el código"),
    ];
    for (digito, pista, explicacion) in ejemplos {
        linea(
            &format!(
                "     {}   {}   {explicacion}",
                estilo::ficha(digito, pista.color_ficha()),
                pista.pintar()
            ),
            color,
        );
    }

    linea("", color);
    linea(
        &format!(
            "  Si se te acaban los intentos, salta la {}.",
            estilo::peligro("ALARMA")
        ),
        color,
    );
    linea(
        &format!(
            "  Si la alarma salta {ALARMAS_MAXIMAS} veces, te atrapa la {}.",
            estilo::pintar_negrita("POLICÍA", estilo::AZUL)
        ),
        color,
    );
    println!("{}", estilo::marco_separador(borde, color));
    linea(
        &format!(
            "  {} estetoscopio   revela un dígito del código",
            estilo::tecla("e")
        ),
        color,
    );
    linea(
        &format!(
            "  {} silenciador    +{INTENTOS_SILENCIADOR} intentos antes de la alarma",
            estilo::tecla("s")
        ),
        color,
    );
    linea(
        &format!(
            "  {} huir           te vas sin botín, pero sin alarma",
            estilo::tecla("h")
        ),
        color,
    );
    linea(
        &format!(
            "  {} ayuda          vuelve a ver estas reglas",
            estilo::tecla("?")
        ),
        color,
    );
    println!("{}", estilo::marco_abajo(borde, color));
}

// ---------------------------------------------------------------------
//  DURANTE EL GOLPE
// ---------------------------------------------------------------------

/// La celebración al abrir una caja: sonido, bolsa y cuentas del botín.
pub fn mostrar_botin(nombre_caja: &str, botin: u32, bonus: u32) {
    println!();
    estilo::teclear("  clic...  clic...  clic...", estilo::GRIS);
    estilo::esperar(250);
    println!("  {}", estilo::exito("¡CLAC!"));
    estilo::mostrar_dibujo(arte::BOLSA, arte::paleta_oro, true);
    let aviso = format!("¡LA {} SE ABRE!", nombre_caja.to_uppercase());
    println!("  {}", estilo::exito(&aviso));
    println!();
    // `{:>5}` alinea el número a la derecha en 5 columnas.
    println!(
        "     {}  {}",
        estilo::tenue("botín ..................."),
        estilo::dorado(&format!("{botin:>5} monedas"))
    );
    println!(
        "     {}  {}",
        estilo::tenue("bonus por rapidez ......."),
        estilo::dorado(&format!("{bonus:>5} monedas"))
    );
    println!("     {}", estilo::tenue(&estilo::repetir("─", 40)));
    println!(
        "     {}  {}",
        estilo::negrita("TOTAL                    "),
        estilo::dorado(&format!("{:>5} monedas", botin + bonus))
    );
}

/// La alarma: campana, sirena y el código que no supiste abrir.
pub fn mostrar_alarma(codigo_en_fichas: &str) {
    println!();
    estilo::mostrar_dibujo(arte::ALARMA, arte::paleta_alarma, true);
    estilo::sirena("   ¡¡RIIIIIIIIIIING!!   SALTA LA ALARMA   ");
    println!();
    println!("  {}  {codigo_en_fichas}", estilo::tenue("El código era"));
}

// ---------------------------------------------------------------------
//  EL FINAL DE LA NOCHE
// ---------------------------------------------------------------------

/// La policía llega (no se borra la pantalla: así sigues viendo la
/// alarma que acaba de saltar justo encima).
pub fn mostrar_detencion(dinero_antes: u32, dinero_despues: u32) {
    println!();
    estilo::sirena("   ¡ALTO! ¡POLICÍA!   ¡LAS MANOS DONDE PUEDA VERLAS!   ");
    estilo::mostrar_dibujo(arte::POLICIA, arte::paleta_policia, true);
    estilo::teclear(
        "  Las sirenas te rodean. Se acabó la noche.",
        estilo::ROJO,
    );
    estilo::teclear(
        "  Te confiscan la mitad del botín...",
        estilo::GRIS,
    );
    println!(
        "  {}  {}  {}",
        estilo::tenue(&format!("{dinero_antes} monedas")),
        estilo::peligro("->"),
        estilo::dorado(&format!("{dinero_despues} monedas"))
    );
}

/// Sale el sol y vuelves a casa.
pub fn mostrar_amanecer() {
    estilo::limpiar_pantalla();
    println!();
    estilo::mostrar_dibujo(arte::AMANECER, arte::paleta_amanecer, true);
    println!();
    estilo::teclear(
        "  Amanece. Vuelves a casa con los bolsillos llenos.",
        estilo::AMBAR,
    );
    estilo::teclear(
        "  Nadie te ha visto. O eso crees...",
        estilo::GRIS,
    );
}

/// El resumen final: un "expediente" con tus datos y tu rango.
/// `nivel` va del 1 (Ratero) al 4 (Leyenda).
pub fn mostrar_expediente(jugador: &Jugador, rango: &str, nivel: u32) {
    let borde = &estilo::DOBLE;
    let detenido = jugador.esta_detenido();
    // Si te han detenido, el expediente es de la policía (rojo).
    let (titulo, color) = if detenido {
        (estilo::peligro("EXPEDIENTE POLICIAL"), estilo::ROJO)
    } else {
        (estilo::dorado("INFORME DE LA NOCHE"), estilo::ACERO)
    };
    let estado = if detenido {
        estilo::peligro("ENTRE REJAS")
    } else {
        estilo::exito("EN PARADERO DESCONOCIDO")
    };

    // Los rombos del rango: llenos los conseguidos, puntos los que no.
    let mut rombos = String::new();
    for numero in 1..=4 {
        if numero <= nivel {
            rombos.push_str(&estilo::dorado("♦ "));
        } else {
            rombos.push_str(&estilo::pintar("· ", estilo::SOMBRA));
        }
    }

    println!();
    println!("{}", estilo::marco_arriba(borde, &titulo, color));
    linea("", color);
    linea(
        &format!(
            "  {} {}",
            estilo::tenue("alias ..............."),
            estilo::info(&jugador.nombre.to_uppercase())
        ),
        color,
    );
    linea(
        &format!(
            "  {} {}   {}",
            estilo::tenue("cajas abiertas ......"),
            estilo::negrita(&format!(
                "{} de {}",
                jugador.cajas_abiertas,
                crate::NOCHE.len()
            )),
            jugador.progreso()
        ),
        color,
    );
    linea(
        &format!(
            "  {} {}",
            estilo::tenue("botín final ........."),
            estilo::dorado(&format!("{} monedas", jugador.dinero))
        ),
        color,
    );
    linea(
        &format!(
            "  {} {}",
            estilo::tenue("estado .............."),
            estado
        ),
        color,
    );
    linea(
        &format!(
            "  {} {}  {}",
            estilo::tenue("rango ..............."),
            estilo::titulo(&rango.to_uppercase()),
            rombos
        ),
        color,
    );
    linea("", color);
    println!("{}", estilo::marco_abajo(borde, color));

    // El dibujo del rango y su nombre en letras grandes y separadas.
    let (dibujo, color_rango) = arte::dibujo_rango(nivel);
    for texto in dibujo.trim_start_matches('\n').lines() {
        println!("{}", estilo::pintar(texto, color_rango));
        estilo::esperar(40);
    }
    println!();
    println!(
        "{}",
        centrado(&estilo::pintar_negrita(
            &espaciado(&rango.to_uppercase()),
            color_rango
        ))
    );
    println!();
    println!(
        "{}",
        centrado(&estilo::tenue("Gracias por jugar. El hampa te espera otra noche."))
    );
    println!();
}
