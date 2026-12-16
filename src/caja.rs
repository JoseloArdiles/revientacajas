// =====================================================================
//  CAJA: la caja fuerte, su código secreto y las pistas
// =====================================================================

use rand::Rng;
use rand::seq::SliceRandom;

use crate::ajustes::USAR_COLORES;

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

    /// Un dibujito para cada caja. `r"..."` es un texto "crudo": las
    /// barras `\` se muestran tal cual en vez de tener significado especial.
    pub fn dibujo(&self) -> &str {
        match self {
            TipoCaja::Hucha => {
                r"
         _______
       /   $$   \__
      |   HUCHA   __>
       \_________/
         ||   ||
"
            }
            TipoCaja::Fuerte => {
                r"
      +-------------+
      |   [ (O) ]   |
      |   FUERTE    |
      |  ::::::::   |
      +-------------+
"
            }
            TipoCaja::Banco => {
                r"
    _________________________
   |    BANCO CENTRAL        |
   |  ||   [ ( @ ) ]   ||    |
   |  ||   =========   ||    |
   |__||_______________||____|
"
            }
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
    /// textos especiales que la terminal entiende como "cambia de color".
    pub fn pintar(&self) -> String {
        let simbolo = self.simbolo();
        if !USAR_COLORES {
            return simbolo.to_string();
        }
        let color = match self {
            Pista::Exacto => "32",     // verde
            Pista::Desplazado => "33", // amarillo
            Pista::Nada => "90",       // gris
        };
        format!("\x1b[{color}m{simbolo}\x1b[0m")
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

    /// Dibuja en pantalla el estado de la caja: intentos y pistas.
    pub fn mostrar(&self) {
        println!();
        println!(
            "  [{}]  {} dígitos  ·  intentos restantes: {}",
            self.tipo.nombre().to_uppercase(),
            self.codigo.len(),
            self.intentos_restantes
        );

        if self.historial.is_empty() {
            println!("  (Todavía no has probado ninguna combinación)");
        }

        // `enumerate` nos da cada elemento junto a su número de orden.
        for (numero, intento) in self.historial.iter().enumerate() {
            let mut linea_digitos = String::new();
            for digito in &intento.digitos {
                linea_digitos.push_str(&format!("{digito} "));
            }

            let mut linea_pistas = String::new();
            for pista in &intento.pistas {
                linea_pistas.push_str(&pista.pintar());
                linea_pistas.push(' ');
            }

            // `{:>2}` alinea el número a la derecha ocupando 2 espacios.
            println!("  {:>2}.  {linea_digitos}  |  {linea_pistas}", numero + 1);
        }

        if !self.reveladas.is_empty() {
            let mut linea = String::new();
            for posicion in 0..self.codigo.len() {
                if self.reveladas.contains(&posicion) {
                    linea.push_str(&format!("{} ", self.codigo[posicion]));
                } else {
                    linea.push_str("_ ");
                }
            }
            println!("  Estetoscopio: {linea}");
        }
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
