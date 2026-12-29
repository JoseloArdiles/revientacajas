# 010. El juego de terminal se queda como está, en el mismo repositorio

**Estado:** en uso. **Fecha:** 16-12-2026. **Dónde está:** `src/` y `examples/`.

## Qué pasaba

Antes del juego gráfico había uno de terminal y 14 etapas que enseñan a escribirlo, desde el primer `println!`. Son la
ruta de lectura del `README.md`, y el juego nuevo enlaza cada distrito con su etapa.

## Qué se decidió

Se quedan en el mismo repositorio y no se tocan:

- La raíz del *workspace* sigue siendo el juego de terminal (`default-members = ["."]`), así que `cargo run` y
  `cargo run --example etapa01_…` hacen lo de siempre.
- La CI compara `src/` y `examples/` con la etiqueta `clasico-v0.1.0` y falla si algo cambia.
- El juego nuevo no depende de ese código. La mecánica de `#`, `~` y `.` está copiada en el núcleo, con sus pruebas.
- El taller trabaja sobre una copia de las etapas: quien juega no puede estropearlas.

## Otras opciones, y por qué no

- **Otro repositorio**: se perderían la historia y los enlaces entre un distrito y su etapa.
- **Reescribirlo con lo del juego nuevo**: dejaría de ser un ejemplo que se lee de una vez.

## Qué se paga

- `cargo fmt` sin `-p` tocaría esos archivos. Hay que decir siempre el paquete.
- `cargo test` sin `-p` solo prueba el juego de terminal.
- Si aparece un fallo ahí, arreglarlo pide su propio cambio y otra etiqueta (`clasico-v0.1.1`).

## Cuándo se revisa

Si una versión nueva de Rust deja de compilarlo.
