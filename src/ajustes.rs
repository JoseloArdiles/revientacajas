// =====================================================================
//  AJUSTES DEL JUEGO
// =====================================================================
//  Aquí están todos los números que controlan la dificultad.
//  ¡Cámbialos sin miedo! Guarda el archivo, ejecuta `cargo run` y
//  mira qué pasa. Es la forma más rápida de empezar a "tocar" código.
//
//  `const` crea una CONSTANTE: un valor que nunca cambia mientras el
//  juego está funcionando. Por costumbre se escriben EN_MAYÚSCULAS.
//  `pub` (de "público") permite usarlas desde otros archivos.
//  `u32` es el tipo: un número entero sin signo (0, 1, 2, ... nunca negativo).
// =====================================================================

/// Monedas con las que empiezas la noche.
pub const DINERO_INICIAL: u32 = 60;

/// Cuántas veces puede saltar la alarma antes de que te atrape la policía.
pub const ALARMAS_MAXIMAS: u32 = 2;

/// Precio del estetoscopio (revela un dígito del código).
pub const PRECIO_ESTETOSCOPIO: u32 = 40;

/// Precio del silenciador (te da intentos extra).
pub const PRECIO_SILENCIADOR: u32 = 30;

/// Cuántos intentos extra da cada silenciador.
pub const INTENTOS_SILENCIADOR: u32 = 3;

/// Monedas extra por cada intento que te sobre al abrir una caja.
pub const BONUS_POR_INTENTO: u32 = 10;

/// `bool` solo puede ser `true` (verdadero) o `false` (falso).
/// Si tu terminal muestra símbolos raros como `[32m`, ponlo a `false`.
pub const USAR_COLORES: bool = true;
