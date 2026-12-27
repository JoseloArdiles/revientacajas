# 003. Las láminas, en su propio WASM

**Estado:** en uso. **Fecha:** 22-12-2026. **Dónde está:** `crates/laminas-web`, sobre `crates/memoria`.

## Qué pasaba

Una lámina es el dibujo que enseña, paso a paso, qué hay en la memoria. La calcula `crates/memoria`, que también
mueve los minijuegos. Para jugar la primera rueda no hace falta, pero iba en el mismo WASM que el juego y retrasaba
la portada.

## Qué se decidió

Hacer dos WASM. `nucleo-web` lleva las reglas y se descarga al abrir. `laminas-web` lleva las láminas y los
minijuegos, y se descarga con el primero que sale. Los dos reciben el mismo JSON de cada distrito, y cada uno coge
lo suyo.

El de las láminas no guarda nada de la partida: se le pregunta y contesta.

## Otras opciones, y por qué no

- **Un solo WASM**: más sencillo, pero se paga en la primera pantalla.
- **Calcular las láminas en TypeScript**: lo que puede enseñar algo falso está en Rust, donde se puede contrastar con
  `rustc`.

## Qué se paga

- Algunas piezas van repetidas en los dos, como el lector de JSON.
- El motor de las láminas va justo: su límite es de 120 KB y el 22-12-2026 pesaba 118,7; el 25 se le
  quitaron unos 8. Para ahorrar, no lleva el lector de TOML ni mensajes de error al leer: ese contenido ya lo
  ha comprobado `cargo xtask contenido`.

## Cuándo se revisa

Si el WASM de las láminas pasa de su límite. `cargo xtask medir` lo comprueba en cada cambio.
