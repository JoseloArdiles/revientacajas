# 004. El taller compila con el `rustc` de quien juega y ejecuta en wasmtime

**Estado:** en uso. Cambia un punto de la 001, que decía wasmtime 51. **Fecha:** 19-12-2026.
**Dónde está:** `crates/taller`.

## Qué pasaba

En el taller se escribe código Rust de verdad, y hay que compilarlo y ejecutarlo. Hay dos riesgos: que ese código
haga algo en el equipo de quien juega (un programa copiado de internet, por ejemplo) y que alguien use un servidor
nuestro para ejecutar lo suyo. Lo segundo se descartó desde el principio: aquí no se compila nada en un servidor.

## Qué se decidió

El taller solo está en la versión de escritorio y hace tres cosas:

1. **Mira el código antes.** Rechaza lo que podría leer archivos al compilar (`include_str!`, `env!`…), `unsafe` y los
   atributos que no están en su lista.
2. **Compila** con el `rustc` instalado en el equipo, hacia `wasm32-wasip1`. El compilador va dentro de un *Job Object*
   de Windows, con límite de memoria, de procesos y de tiempo.
3. **Ejecuta** en wasmtime, sin archivos, sin red y sin variables de entorno, con límite de tiempo, de memoria y de
   salida. Cada prueba empieza de cero: que la tercera falle no esconde la cuarta.

wasmtime se queda en la 48 (`~48.0`), que tiene dos años de parches. Sale una versión mayor cada mes y las normales
dejan de recibirlos enseguida: con la 51, el aislamiento se habría quedado sin arreglos en unos dos meses.

## Otras opciones, y por qué no

- **Compilar a un `.exe`**: pide instalar las herramientas de Visual Studio y no aísla ni los archivos ni la red.
- **Mandarlo al Playground de Rust**: no publica condiciones para que lo usen otros programas. Hay un enlace para
  abrirlo allí, y ya está.
- **`rustc` dentro del navegador**: decenas de MB y todavía experimental.
- **wasmi en vez de wasmtime**: es más pequeño, pero wasmtime está más vigilado. Se guarda por si el programa del
  instalador pasa de 25 MB; el 23-12-2026 eran 21.

## Qué se paga

- Quien quiera el taller necesita Rust y añadir `wasm32-wasip1`. El juego dice cómo.
- En la web no hay taller: las cajas de distrito se montan con piezas.
- Un programa en WASI no puede abrir hilos, ni la red, ni leer un archivo que no se le dé.

## Cuándo se revisa

Antes de que se acaben los parches de la 48: hay que pasar a la siguiente versión de soporte largo, que será la 60. No
es un cambio que haga solo el aviso de actualizaciones.
