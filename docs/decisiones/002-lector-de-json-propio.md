# 002. Leer el JSON con un paquete propio

**Estado:** en uso. **Fecha:** 22-12-2026. **Dónde está:** `crates/json`.

## Qué pasaba

El núcleo del juego viaja al navegador como WASM y no puede pasar de 200 KB comprimido. Lee JSON todo el rato: el
contenido de cada distrito, la partida guardada y cada acción que llega de la interfaz.

En Rust lo normal es `serde`. Funciona muy bien, pero escribe el código de un lector entero por cada tipo, y aquí
hay más de cien. Era la cuarta parte del WASM.

## Qué se decidió

Leer en dos pasos. `analizar` convierte el texto en un `Valor`, que es un solo tipo y se compila una vez. Luego
cada tipo coge de ahí sus campos. Ese código no se escribe a mano: lo hacen las macros `campos!`, `variantes!`,
`nombres!` y `envoltura!` a partir de la lista de campos. Si falta uno o sobra, no compila.

`serde` se queda para **escribir** JSON y para todo lo que no va a la web, como los TOML de `xtask`.

Con las mismas reglas y los mismos tipos, el WASM bajó de 189,3 a 160,0 KB.

## Otras opciones, y por qué no

- **Seguir con `serde`** y subir el límite: la portada tardaría más en abrirse en todos los móviles.
- **`serde-wasm-bindgen`** para lo que cruza entre JavaScript y Rust: era un segundo lector completo, unos 10 KB. Lo
  que cruza va como texto JSON y lo lee este mismo paquete.

## Qué se paga

- Un tipo nuevo que se lea en la web necesita su macro debajo.
- Es código propio en una pieza delicada. Por eso sus pruebas leen miles de JSON al azar, buenos y rotos, con este
  paquete y con `serde`, y comparan.
- Un `Option` vacío llega a TypeScript como `null`, no como `undefined`.

## Cuándo se revisa

Si `serde` u otro lector mantenido por más gente llega a ocupar lo mismo, o si el límite de peso deja de apretar.
