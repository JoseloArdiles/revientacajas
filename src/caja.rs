// =====================================================================
//  CAJA: la caja fuerte, su código secreto y las pistas
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;

use crate::arte;
use crate::estilo;

// ---------------------------------------------------------------------
//  TIPOS DE CAJA
// ---------------------------------------------------------------------
// Un `enum` (enumeración) es un tipo que solo puede ser UNA de varias
// opciones. Una caja es una Hucha, O una Fuerte, O un Banco. Nunca dos.
//
// `#[derive(...)]` le pide a Rust que escriba automáticamente código
// útil: `Clone, Copy` permiten copiar el valor sin problemas, y
// `PartialEq` permite compararlo con `==`.
#[derive(Clone, Copy, PartialEq)]
pub enum TipoCaja {
    Hucha,
    Fuerte,
    Banco,
}

// `impl` sirve para añadir funciones (llamadas MÉTODOS) a un tipo.
// `&self` significa "la caja sobre la que me llaman, solo para mirarla".
impl TipoCaja {
    pub fn nombre(&self) -> &str {
        // `match` mira qué opción es y ejecuta la rama correspondiente.
        // Rust te OBLIGA a cubrir todas las opciones: si añades un tipo
        // de caja nuevo y se te olvida aquí, el programa no compila.
        match self {
            TipoCaja::Hucha => "hucha",
            TipoCaja::Fuerte => "caja fuerte",
            TipoCaja::Banco => "cámara del banco",
        }
    }

    /// Cuántos dígitos tiene el código. `usize` es el tipo que Rust usa
    /// para tamaños y posiciones de listas.
    pub fn digitos(&self) -> usize {
        match self {
            TipoCaja::Hucha => 3,
            TipoCaja::Fuerte => 4,
            TipoCaja::Banco => 5,
        }
    }

    /// Intentos antes de que salte la alarma.
    pub fn intentos(&self) -> u32 {
        match self {
            TipoCaja::Hucha => 6,
            TipoCaja::Fuerte => 7,
            TipoCaja::Banco => 8,
        }
    }

    /// El botín es aleatorio: un número entre un mínimo y un máximo.
    pub fn botin_aleatorio(&self) -> u32 {
        // Una "tupla" agrupa varios valores: (mínimo, máximo).
        let (minimo, maximo) = match self {
            TipoCaja::Hucha => (40, 80),
            TipoCaja::Fuerte => (120, 200),
            TipoCaja::Banco => (400, 600),
        };
        // `..=` significa "desde mínimo hasta máximo, ambos incluidos".
        rand::rng().random_range(minimo..=maximo)
    }

    /// Un dibujo para cada caja. `r"..."` es un texto "crudo": las
    /// barras `\` se muestran tal cual en vez de tener significado especial.
    /// Truco: ninguna línea debe pasar de 76 columnas, para que quepa en
    /// cualquier terminal (hay una prueba automática que lo comprueba).
    pub fn dibujo(&self) -> &str {
        match self {
            TipoCaja::Hucha => {
                r"
                  .---------------------.    /\
              _.-'         [ $ ]         '-./  \
            .'                                  '.
      ~~~~~(        H  U  C  H  A           ·    (oo)
            '.                                  .'
              '-._   _.---------------._   _.-'
                  |_|                   |_|
"
            }
            TipoCaja::Fuerte => {
                r"
        ╔══════════════════════════════════╗
        ║ ┌──────────────────────────────┐ ║
        ║ │        .-'''-.               │ ║
        ║ │      .' 0 · 5 '.      ═╗     │ ║
        ║ │     |  ( (@) )  |      ║     │ ║
        ║ │      '. 7 · 3 .'      ═╝     │ ║
        ║ │        '-...-'               │ ║
        ║ │    C A J A   F U E R T E     │ ║
        ║ └──────────────────────────────┘ ║
        ╚══╤════════════════════════════╤══╝
           ╧                            ╧
"
            }
            TipoCaja::Banco => {
                r"
   ┌────────────────────────────────────────────────────┐
   │▓▓▓▓▓▓▓▓▓    B A N C O   C E N T R A L    ▓▓▓▓▓▓▓▓▓▓│
   ├────────────────────────────────────────────────────┤
   │ ║║║    .-''''''''''''-.                      ║║║   │
   │ ║║║  .'   .--------.   '.       ╔══════╗     ║║║   │
   │ ║║║ /   .'  \    /  '.   \      ║ $$$$ ║     ║║║   │
   │ ║║║|   |  ----(@)----  |   |    ║ $$$$ ║     ║║║   │
   │ ║║║ \   '.  /    \  .'   /      ╚══════╝     ║║║   │
   │ ║║║  '.   '--------'   .'                    ║║║   │
   │ ║║║    '-............-'                      ║║║   │
   └────────────────────────────────────────────────────┘
"
            }
        }
    }

    /// Qué colores usa el dibujo de esta caja. Devuelve una FUNCIÓN (la
    /// "paleta"): `fn(char) -> &'static str` se lee "una función que
    /// recibe un carácter y devuelve un código de color".
    pub fn paleta(&self) -> fn(char) -> &'static str {
        match self {
            TipoCaja::Hucha => arte::paleta_hucha,
            TipoCaja::Fuerte | TipoCaja::Banco => arte::paleta_metal,
        }
    }
}

// ---------------------------------------------------------------------
//  PISTAS
// ---------------------------------------------------------------------
/// Lo que "dice" la cerradura sobre cada dígito que pruebas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pista {
    /// El dígito es correcto y está en su sitio.
    Exacto,
    /// El dígito está en el código, pero en otra posición.
    Desplazado,
    /// El dígito no aparece en el código.
    Nada,
}

impl Pista {
    pub fn simbolo(&self) -> char {
        match self {
            Pista::Exacto => '#',
            Pista::Desplazado => '~',
            Pista::Nada => '.',
        }
    }

    /// Devuelve el símbolo con color (verde, amarillo o gris) si
    /// `USAR_COLORES` está activado. Los colores son "códigos ANSI":
    /// textos especiales que la terminal entiende como "cambia de color"
    /// (en `estilo.rs` tienes la explicación completa).
    pub fn pintar(&self) -> String {
        let color = match self {
            Pista::Exacto => estilo::VERDE,
            Pista::Desplazado => estilo::DORADO,
            Pista::Nada => estilo::GRIS,
        };
        estilo::pintar_negrita(&self.simbolo().to_string(), color)
    }

    /// El color de fondo de la "ficha" (como en el juego Wordle):
    /// verde si está en su sitio, amarillo si está en otro, gris si no está.
    pub fn color_ficha(&self) -> &'static str {
        match self {
            Pista::Exacto => estilo::FICHA_EXACTA,
            Pista::Desplazado => estilo::FICHA_DESPLAZADA,
            Pista::Nada => estilo::FICHA_NADA,
        }
    }
}

/// Compara el código secreto con un intento y devuelve una pista por dígito.
///
/// `&[u32]` es una "porción" (slice): una vista prestada de una lista de
/// números. La función solo MIRA las listas, no se queda con ellas.
pub fn calcular_pistas(codigo: &[u32], intento: &[u32]) -> Vec<Pista> {
    let mut pistas = Vec::new();
    for posicion in 0..codigo.len() {
        let digito = intento[posicion];
        if digito == codigo[posicion] {
            pistas.push(Pista::Exacto);
        } else if codigo.contains(&digito) {
            pistas.push(Pista::Desplazado);
        } else {
            pistas.push(Pista::Nada);
        }
    }
    pistas
}

// ---------------------------------------------------------------------
//  LA CAJA
// ---------------------------------------------------------------------
/// Un intento que ya has hecho, con sus pistas.
pub struct Intento {
    pub digitos: Vec<u32>,
    pub pistas: Vec<Pista>,
}

/// Un `struct` (estructura) agrupa varios datos relacionados bajo un
/// mismo nombre, como una ficha con varios campos.
pub struct Caja {
    pub tipo: TipoCaja,
    // Sin `pub`: el código secreto es PRIVADO. Ningún otro archivo puede
    // mirarlo directamente. ¡Ni siquiera main.rs puede hacer trampas!
    codigo: Vec<u32>,
    pub intentos_restantes: u32,
    pub historial: Vec<Intento>,
    /// Posiciones que el estetoscopio ya ha revelado.
    reveladas: Vec<usize>,
}

impl Caja {
    /// Crea una caja nueva con un código aleatorio de dígitos distintos.
    /// No recibe `self` porque la caja todavía no existe: la está creando.
    pub fn nueva(tipo: TipoCaja) -> Caja {
        // Truco: hacemos una lista con 0,1,2,...,9, la barajamos como
        // una baraja de cartas y nos quedamos con los primeros dígitos.
        let mut todos: Vec<u32> = (0..10).collect();
        todos.shuffle(&mut rand::rng());
        let codigo = todos[0..tipo.digitos()].to_vec();

        Caja {
            tipo,
            codigo,
            intentos_restantes: tipo.intentos(),
            historial: Vec::new(),
            reveladas: Vec::new(),
        }
    }

    /// Prueba una combinación. Devuelve `true` si la caja se abre.
    ///
    /// `&mut self` significa "préstame la caja y déjame MODIFICARLA",
    /// porque probar gasta un intento y lo apunta en el historial.
    pub fn probar(&mut self, digitos: Vec<u32>) -> bool {
        let pistas = calcular_pistas(&self.codigo, &digitos);
        self.intentos_restantes -= 1;

        // Comprobamos si TODAS las pistas son `Exacto`.
        let mut abierta = true;
        for pista in &pistas {
            if *pista != Pista::Exacto {
                abierta = false;
            }
        }

        // `digitos` se MUEVE dentro del historial: a partir de aquí este
        // método ya no puede usarlo. Así funciona la "propiedad" en Rust.
        self.historial.push(Intento { digitos, pistas });
        abierta
    }

    /// Revela un dígito que todavía no se conocía.
    ///
    /// `Option` significa "puede que haya un resultado o puede que no":
    ///   - `Some((posicion, digito))` si se ha revelado algo.
    ///   - `None` si ya estaban todos revelados.
    pub fn usar_estetoscopio(&mut self) -> Option<(usize, u32)> {
        let mut ocultas = Vec::new();
        for posicion in 0..self.codigo.len() {
            if !self.reveladas.contains(&posicion) {
                ocultas.push(posicion);
            }
        }

        if ocultas.is_empty() {
            return None;
        }

        let elegida = ocultas[rand::rng().random_range(0..ocultas.len())];
        self.reveladas.push(elegida);
        Some((elegida, self.codigo[elegida]))
    }

    /// El código como texto, para enseñarlo cuando salta la alarma.
    pub fn codigo_texto(&self) -> String {
        let mut texto = String::new();
        for digito in &self.codigo {
            texto.push_str(&digito.to_string());
        }
        texto
    }

    /// El código como fichas doradas (para enseñarlo cuando salta la alarma).
    pub fn codigo_fichas(&self) -> String {
        let mut fichas = Vec::new();
        // Reutilizamos `codigo_texto` y recorremos sus letras una a una.
        for letra in self.codigo_texto().chars() {
            fichas.push(estilo::ficha(letra, estilo::FICHA_DORADA));
        }
        // `join(" ")` une todas las fichas poniendo un espacio entre ellas.
        fichas.join(" ")
    }

    /// Dibuja en pantalla el panel de la caja: un marco con todos los
    /// intentos (con fichas de colores, como en Wordle), lo que ha
    /// revelado el estetoscopio y una barra con los intentos que quedan.
    ///
    ///   ╔══[ CAJA FUERTE · 4 DÍGITOS ]══════════════════════════════╗
    ///   ║    Nº   COMBINACIÓN       PISTAS                          ║
    ///   ║     1    4   8   2   0    # ~ . .                         ║
    ///   ║  oído    ?   ?   1   ?    <- estetoscopio                 ║
    ///   ╟───────────────────────────────────────────────────────────╢
    ///   ║  intentos  ██████░  6 de 7                                ║
    ///   ╚═══════════════════════════════════════════════════════════╝
    pub fn mostrar(&self) {
        let borde = &estilo::DOBLE;
        let color_marco = estilo::ACERO;
        let digitos = self.codigo.len();
        // Las fichas ocupan 3 columnas y hay 1 espacio entre ellas.
        let ancho_fichas = digitos * 4 - 1;

        // Un atajo para no repetir tanto: escribe una línea del marco.
        // (Es una función dentro de otra función; solo existe aquí.)
        fn linea(texto: &str) {
            println!(
                "{}",
                estilo::marco_linea(&estilo::DOBLE, texto, estilo::ACERO)
            );
        }

        let nombre = format!(
            "{} · {} DÍGITOS",
            self.tipo.nombre().to_uppercase(),
            digitos
        );
        println!();
        println!(
            "{}",
            estilo::marco_arriba(borde, &estilo::titulo(&nombre), color_marco)
        );

        if self.historial.is_empty() {
            linea("");
            linea(&estilo::tenue(
                "   La cerradura espera tu primera combinación...",
            ));
            linea("");
        } else {
            // Cabecera de la tabla. `{:>4}` alinea a la derecha en 4
            // columnas; `{:<ancho_fichas$}` alinea a la izquierda en
            // tantas columnas como diga la variable `ancho_fichas`.
            linea(&estilo::tenue(&format!(
                "  {:>4}   {:<ancho_fichas$}    PISTAS",
                "Nº", "COMBINACIÓN"
            )));
        }

        // `enumerate` nos da cada elemento junto a su número de orden.
        for (numero, intento) in self.historial.iter().enumerate() {
            // Cada dígito, en una ficha del color de su pista.
            let mut fichas = Vec::new();
            let mut simbolos = Vec::new();
            // `zip` recorre dos listas a la vez, por parejas.
            for (digito, pista) in intento.digitos.iter().zip(&intento.pistas) {
                // `char::from_digit(7, 10)` convierte el número 7 en la
                // letra '7' (en base 10). Devuelve un `Option`, así que
                // `unwrap_or('?')` pone '?' si algo fallara.
                let letra = char::from_digit(*digito, 10).unwrap_or('?');
                fichas.push(estilo::ficha(letra, pista.color_ficha()));
                simbolos.push(pista.pintar());
            }
            linea(&format!(
                "  {}   {}    {}",
                estilo::tenue(&format!("{:>4}", numero + 1)),
                fichas.join(" "),
                simbolos.join(" ")
            ));
        }

        // Lo que ha "oído" el estetoscopio, alineado debajo de las fichas.
        if !self.reveladas.is_empty() {
            let mut fichas = Vec::new();
            for posicion in 0..digitos {
                if self.reveladas.contains(&posicion) {
                    let letra = char::from_digit(self.codigo[posicion], 10).unwrap_or('?');
                    fichas.push(estilo::ficha(letra, estilo::FICHA_EXACTA));
                } else {
                    fichas.push(estilo::ficha('?', estilo::FICHA_OCULTA));
                }
            }
            linea(&format!(
                "  {}   {}    {}",
                estilo::info("oído"),
                fichas.join(" "),
                estilo::info("<- estetoscopio")
            ));
        }

        // Parte de abajo: la barra de intentos y la leyenda de pistas.
        // Los usados son los del historial; el total incluye silenciadores.
        let usados = self.historial.len() as u32;
        let total = usados + self.intentos_restantes;
        let color_barra = if self.intentos_restantes * 2 > total {
            estilo::VERDE
        } else if self.intentos_restantes > 1 {
            estilo::AMBAR
        } else {
            estilo::ROJO
        };
        println!("{}", estilo::marco_separador(borde, color_marco));
        linea(&format!(
            "  {}  {}  {}",
            estilo::tenue("intentos"),
            estilo::barra(self.intentos_restantes, total, color_barra),
            estilo::pintar_negrita(
                &format!("quedan {} de {}", self.intentos_restantes, total),
                color_barra
            )
        ));
        linea(&format!(
            "  {} en su sitio   {} en otro sitio   {} no está",
            Pista::Exacto.pintar(),
            Pista::Desplazado.pintar(),
            Pista::Nada.pintar()
        ));
        println!("{}", estilo::marco_abajo(borde, color_marco));
    }
}

// =====================================================================
//  PRUEBAS AUTOMÁTICAS
// =====================================================================
//  Ejecútalas con:   cargo test
//  Son pequeños programas que comprueban que el código hace lo correcto.
//  Si rompes `calcular_pistas` sin querer, estas pruebas te avisarán.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_correcto() {
        let pistas = calcular_pistas(&[1, 2, 3], &[1, 2, 3]);
        assert_eq!(pistas, vec![Pista::Exacto, Pista::Exacto, Pista::Exacto]);
    }

    #[test]
    fn digitos_cambiados_de_sitio() {
        let pistas = calcular_pistas(&[1, 2, 3], &[3, 1, 2]);
        assert_eq!(
            pistas,
            vec![Pista::Desplazado, Pista::Desplazado, Pista::Desplazado]
        );
    }

    #[test]
    fn mezcla_de_pistas() {
        let pistas = calcular_pistas(&[4, 8, 1, 6], &[4, 1, 9, 0]);
        assert_eq!(
            pistas,
            vec![Pista::Exacto, Pista::Desplazado, Pista::Nada, Pista::Nada]
        );
    }

    #[test]
    fn la_caja_nueva_no_repite_digitos() {
        let caja = Caja::nueva(TipoCaja::Banco);
        for (i, a) in caja.codigo.iter().enumerate() {
            for b in &caja.codigo[i + 1..] {
                assert_ne!(a, b, "el código no debería repetir dígitos");
            }
        }
    }

    #[test]
    fn probar_el_codigo_correcto_abre_la_caja() {
        let mut caja = Caja::nueva(TipoCaja::Fuerte);
        // Probamos un código seguro que falla: los 4 dígitos al revés.
        let mut al_reves = caja.codigo.clone();
        al_reves.reverse();
        assert!(!caja.probar(al_reves));
        // Y ahora el código correcto.
        let correcto = caja.codigo.clone();
        assert!(caja.probar(correcto));
        assert_eq!(caja.intentos_restantes, TipoCaja::Fuerte.intentos() - 2);
        assert_eq!(caja.historial.len(), 2);
    }

    #[test]
    fn el_estetoscopio_se_agota() {
        let mut caja = Caja::nueva(TipoCaja::Hucha);
        // Una hucha tiene 3 dígitos: 3 usos funcionan, el cuarto no.
        assert!(caja.usar_estetoscopio().is_some());
        assert!(caja.usar_estetoscopio().is_some());
        assert!(caja.usar_estetoscopio().is_some());
        assert!(caja.usar_estetoscopio().is_none());
    }
}
