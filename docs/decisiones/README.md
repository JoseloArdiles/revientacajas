# Decisiones de arquitectura

Aquí está el porqué de lo que ya se ha decidido y se usa. Cada decisión ocupa una página corta: qué pasaba,
qué se eligió, qué otras opciones había, qué se paga por ello y cuándo hay que volver a pensarlo. En inglés se llaman
ADR, de *architecture decision record*.

| N.º | Decisión | Estado |
|---|---|---|
| [001](../plan/secciones/arquitectura-decision.md#2-adr-001-decisión-final) | Interfaz en Svelte, núcleo y láminas en Rust compilado a WASM, y escritorio con Tauri | En uso, con los cambios de la 004 y la 007 |
| [002](002-lector-de-json-propio.md) | Leer el JSON con un paquete propio | En uso |
| [003](003-las-laminas-en-su-wasm.md) | Las láminas, en su propio WASM | En uso |
| [004](004-el-taller-compila-a-wasi.md) | El taller compila con el `rustc` de quien juega y ejecuta en wasmtime | En uso |
| [005](005-comparar-respuestas.md) | Comparar respuestas con el lexer de `rustc`, y las diferencias a mano | En uso |
| [006](006-contenido-en-toml.md) | El contenido, en TOML y comprobado con el `rustc` real | En uso |
| [007](007-pocas-piezas-de-fuera.md) | Pocas piezas de fuera en la interfaz | En uso |
| [008](008-la-apertura-en-fotogramas.md) | La apertura son 24 imágenes, no una escena en 3D | En uso |
| [009](009-datos-de-uso-aparte.md) | Los datos de uso, apagados y en un Worker aparte | Hecho, sin publicar |
| [010](010-el-juego-de-terminal-congelado.md) | El juego de terminal se queda como está, en el mismo repositorio | En uso |

La 001 vive en el plan porque se escribió con él. Las demás se escribieron el 27-12-2026 a partir del plan y del
código. En «Otras opciones» hay algunas que el plan no llegó a comparar: están porque es lo primero que pregunta quien
llega.

Las cifras son las que midió el plan en su día; las de hoy las dan `cargo xtask medir` y `cargo xtask presupuesto`.

## Cómo se añade otra

Merece una página lo que sería caro de deshacer, o lo que alguien preguntaría al ver el código. Copia una de estas,
ponle el número siguiente y añade su fila. Una decisión tomada no se reescribe: si cambia, se escribe otra y en la
antigua se apunta cuál la sustituye.
