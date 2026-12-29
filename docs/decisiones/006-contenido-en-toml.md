# 006. El contenido, en TOML y comprobado con el `rustc` real

**Estado:** en uso. **Fecha:** 18-12-2026. **Dónde está:** `contenido/` y `xtask/src/contenido/`.

## Qué pasaba

El juego tiene cientos de retos, y cada uno afirma algo de Rust: que esto compila, que esto imprime 5, que aquí sale
E0382. Si uno está mal, enseña algo falso, y quien empieza no puede saberlo.

Y escribir un reto tiene que poder hacerse sin tocar el código del juego.

## Qué se decidió

Los retos, las escenas, los planes y el glosario son archivos TOML, con sus textos en Markdown. `cargo xtask contenido` los
lee, los comprueba y los convierte en un JSON por distrito, que es lo que descarga el juego. Tiene dos velocidades:

- **Rápida**, sin `rustc`: campos, longitudes, palabras prohibidas y referencias, y se corrige cada reto con el mismo
  núcleo que lo corregirá en el juego.
- **Con `--verificar`**: compila y ejecuta el código de cada reto con el `rustc` real y compara con lo que el reto
  afirma. Lo que dijo `rustc` se guarda en `contenido/instantaneas/`, para ver si una versión nueva lo cambia.

La versión de Rust está fijada en `rust-toolchain.toml`: los mensajes de error no cambian sin querer.

## Otras opciones, y por qué no

- **Retos dentro del código Rust**: obligaría a saber Rust para corregir una errata.
- **Una base de datos o un editor en la web**: haría falta un servidor, y los cambios no pasarían por una revisión.
- **Fiarse de quien escribe**: en un juego que enseña, un reto equivocado es el peor fallo.

## Qué se paga

- La comprobación completa tarda. Para no repetir lo que no ha cambiado, hay una caché.
- Las respuestas viajan dentro del JSON: quien abra las herramientas del navegador puede verlas. Es un juego para una
  persona y sin clasificaciones, así que no se esconden.
- Los identificadores no se cambian después de publicar, porque las partidas guardadas los usan. Si hace falta, el
  cambio se apunta en `contenido/renombres.toml`.

## Cuándo se revisa

Al cambiar la versión de Rust fijada: se vuelve a verificar todo y se miran las diferencias una a una.
