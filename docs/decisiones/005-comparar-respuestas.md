# 005. Comparar respuestas con el lexer de `rustc`, y las diferencias a mano

**Estado:** en uso. **Fecha:** 19-12-2026 el lexer y 22-12-2026 las diferencias. **Dónde está:**
`crates/nucleo/src/fichas.rs` y `crates/nucleo/src/evaluar/`.

## Qué pasaba

Hay que decidir si dos trozos de código son la misma respuesta. Comparar el texto no vale: `&str` y `& str` son lo
mismo, y dentro de unas comillas el espacio sí cuenta.

Además, al fallar una salida, hay que enseñar en qué se diferencia de la real.

## Qué se decidió

**Para comparar código**, partirlo en fichas con el lexer de verdad de `rustc` (`ra-ap-rustc_lexer`) y comparar las
fichas. Así un espacio de más no es un fallo, y lo que es una palabra, un texto o un comentario lo dice Rust.

**Para enseñar las diferencias**, unas 60 líneas propias: primero se emparejan las líneas iguales, y dentro de cada
línea distinta se buscan los caracteres que cambian. Las mismas líneas sirven para saber qué piezas están en su sitio
en los retos de ordenar.

## Otras opciones, y por qué no

- **Expresiones regulares** para quitar espacios: fallan con los textos y los comentarios.
- **Un analizador completo** (`syn`): pesa mucho más y no lee código roto, que aquí es lo normal. El taller sí lo usa,
  porque allí no hay límite de peso.
- **El paquete `similar`** para las diferencias: engordaba el WASM para algo que cabe en una pantalla.

## Qué se paga

- `ra-ap-rustc_lexer` no promete estabilidad. Va con la versión exacta (`=0.190.0`), igual en los tres paquetes que lo
  usan, y se cambia a propósito y con las pruebas delante.

## Cuándo se revisa

Si cambia la forma de escribir Rust (una edición nueva con palabras nuevas) o si ese paquete deja de publicarse.
