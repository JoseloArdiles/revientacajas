# Plan de pruebas

Qué se prueba, dónde está, con qué orden se lanza y cuándo. Al final, [lo que todavía no prueba nadie](#lo-que-falta).

La regla es sencilla: **cada fallo, en la prueba más barata que pueda verlo**. Si una regla del juego está mal, lo dice
`cargo test` en unos segundos, y no hace falta abrir un navegador. El navegador es para lo que solo se ve en él.

## Lo que hay que pasar según lo que cambies

| Has cambiado | Pasa |
|---|---|
| Un reto, un plan o el glosario (`contenido/`) | `cargo xtask contenido`, y antes de darlo por bueno, `cargo xtask contenido --verificar` |
| Las reglas del juego (`crates/nucleo`) | `cargo test -p nucleo` |
| Las láminas (`crates/memoria`) | `cargo test -p memoria` |
| El lector de JSON (`crates/json`) | `cargo test -p json -p nucleo` |
| El taller (`crates/taller`) | `cargo test -p taller`, en Windows |
| La interfaz (`app/`) | En `app/`: `npm run check`, las pruebas de unidad y la prueba de navegador de esa pantalla |
| Colores o tamaños (`tokens.toml`) | `cargo xtask tokens --comprobar` |
| Los datos de uso | `cargo test -p datos-uso -p servicio-datos` y `node servicios/datos/pruebas/lanzar.mjs` |
| La app de escritorio (`escritorio/`) | Compilarla para pruebas y `npm run e2e:escritorio` |
| Una versión que se va a publicar | Todo lo de arriba y las [pruebas a mano](#a-mano) |

Siempre con `-p`: `cargo test` a secas solo prueba el juego de terminal.

## Las pruebas, una a una

La columna «En la CI» dice qué trabajo de `.github/workflows/ci.yml` la pasa. Corren en cada petición de cambio y en cada
subida a `main`.

### Rust

| Qué se prueba | Dónde | Orden | En la CI |
|---|---|---|---|
| Que el juego de terminal y las 14 etapas no cambian y compilan | `src/`, `examples/` | `cargo test` y `cargo build --examples` | `rust` |
| Las reglas: evaluar, alarmas, botín, pistas, repaso, insignias, partidas. Con casos al azar | `crates/nucleo/` | `cargo test -p nucleo` | `rust` |
| Que el lector de JSON lee igual que `serde` | `crates/json/tests/` | `cargo test -p json` | `rust` |
| Las láminas: que dibujan lo que dice `rustc`, y dónde cae cada caja | `crates/memoria/tests/` | `cargo test -p memoria` | `laminas` |
| El taller: compila, ejecuta, corta los bucles y no deja salir nada | `crates/taller/tests/` | `cargo test -p taller` | `rust` y `taller-windows` |
| Que las órdenes del proyecto detectan un contenido roto a propósito | `xtask/` | `cargo test -p xtask` | `rust` |
| Los datos de uso: 10 000 lotes al azar, y nada fuera de la lista | `crates/datos-uso/tests/` | `cargo test -p datos-uso` | `datos` |
| Formato y avisos | Los paquetes nuevos | `cargo fmt -p … --check` y `cargo clippy -p …` | `laminas`, `escritorio` y `datos` |
| Licencias y fallos de seguridad de las dependencias | `deny.toml` | `cargo deny --workspace check` | `dependencias` |

### Contenido

| Qué se prueba | Orden | En la CI |
|---|---|---|
| Campos, longitudes, palabras prohibidas, y que cada reto se puede acertar | `cargo xtask contenido` | `contenido` |
| Que lo que afirma cada reto es verdad, con el `rustc` real | `cargo xtask contenido --verificar --hilos 4` | `contenido` |
| Que los mensajes de `rustc` no han cambiado | `git diff contenido/instantaneas` | `contenido` |

Cada tipo de fallo tiene un ejemplo en las pruebas de `xtask`. Si se encuentra uno nuevo, primero se añade ahí.

### La interfaz

Desde `app/`. Antes, una vez, `cargo xtask wasm`.

| Qué se prueba | Dónde | Orden | En la CI |
|---|---|---|---|
| Tipos y avisos de accesibilidad de los componentes. Un aviso cuenta como fallo | `app/src/` | `npm run check` | `web` |
| Funciones y componentes sueltos, sin abrir un navegador | `app/test/unidad/` | `npx playwright test --project=unidad` | `web` |
| Recorridos completos en Chromium, Firefox y WebKit | `app/test/e2e/` | `npm run e2e` | `web` |
| La web como se publica: cabeceras, sin conexión, enlaces y CSP | `app/test/despliegue/` | `npm run e2e:despliegue` | `web` |
| Datos de uso apagados y encendidos, con un servidor de mentira y con el de verdad | `app/test/datos-uso/` | `npx playwright test -c playwright.datos-uso.config.ts` | `datos` |
| La app de escritorio abierta de verdad | `app/test/escritorio/` | `npm run e2e:escritorio` | `escritorio`, cinco veces seguidas |
| Que nada cambia de aspecto sin querer | `app/test/visual/` | `npm run visual:docker` | `visual`, diez veces seguidas |

Para una sola pantalla: `npx playwright test puerto --project=chromium`. Y con `-g "trozo del título"`, una sola prueba.

La app de escritorio hay que compilarla antes de una forma especial, que deja a las pruebas entrar en ella. La orden está al
principio de `app/playwright.escritorio.config.ts`. La versión que se publica no se compila así, y la CI lo comprueba.

### Accesibilidad

| Qué se prueba | Dónde |
|---|---|
| axe en todas las pantallas, sin perdonar nada | `accesibilidad.spec.ts`, y en la mayoría de las demás, de noche y de día |
| Que todo cabe en 320 px y con el texto al 200 % | `accesibilidad.spec.ts` y `tema.spec.ts` |
| Que el foco se ve | `tema.spec.ts` |
| Contraste de cada pareja de colores: 7:1 en el texto principal | `cargo xtask tokens --comprobar` |
| Movimiento reducido y mínimo | `lamina.spec.ts`, `apertura.spec.ts` y `tema.spec.ts` |
| Nota de accesibilidad de la portada, los ajustes y el taller, 95 o más | Lighthouse, en el trabajo `web` |
| Si se entiende al oírlo y al usarlo | [A mano](accesibilidad.md) |

### Peso y velocidad

| Qué | Límite | Orden |
|---|---|---|
| WASM del juego, comprimido | 200 KB | `cargo xtask medir` |
| WASM de las láminas | 120 KB | `cargo xtask medir` |
| Interfaz de la primera pantalla | 100 KB | `cargo xtask presupuesto` |
| Fuentes de la primera pantalla | 90 KB | `cargo xtask fuentes` |
| Índice del contenido y cada distrito | 20 y 40 KB | `cargo xtask presupuesto` |
| Primera pantalla entera | 490 KB | `cargo xtask presupuesto` |
| Lo que tarda en verse, en un móvil medio | 4 s | Lighthouse, en el trabajo `web` (`herramientas/lighthouse/`) |
| Instalador | 60 MB | Al publicarlo |

`cargo xtask presupuesto` mide `app/build`, y también el arte y el sonido: antes hay que hacer `npm run build`.

### A mano

| Qué | Cuándo | Con qué |
|---|---|---|
| Teclado, NVDA, Narrador, zoom, colores y movimiento | Antes de cada versión | [Guion de accesibilidad](accesibilidad.md) |
| Jugar como quien empieza, con una partida nueva y el diario de sesión encendido | Al cerrar cada etapa del proyecto | `cargo xtask diario analizar` |
| El instalador en un Windows limpio | Antes de publicarlo | Windows Sandbox |
| Un iPhone y un Android de verdad | Antes de cada versión | El WebKit de las pruebas no es Safari: no abre las imágenes AVIF |

No hay personas de fuera que prueben el juego antes de publicarlo. Después, los fallos llegan por las incidencias del
repositorio.

## Los 24 recorridos

El plan maestro pide 24 recorridos de principio a fin, `E2E-01` a `E2E-24` (apartado 7.6.4). Esto es lo que los cumple el
27-12-2026. Los archivos sin carpeta están en `app/test/e2e/`.

| Recorrido | ¿Está? | Dónde |
|---|---|---|
| 01 Primera vez | Sí | `portada.spec.ts`, «la primera visita no pide nada» |
| 02 Prólogo con aciertos | Sí | `prologo.spec.ts`, «el prólogo de principio a fin». Cada distrito tiene el suyo |
| 03 Prólogo fallando cada reto una vez | Sí | La misma prueba, en su variante con fallos |
| 04 Pistas | Sí, repartido | Pedirlas: `prologo.spec.ts` y `lamina-del-reto.spec.ts`. El orden y el precio: `crates/nucleo/tests/reglas.rs` |
| 05 Guardado | Sí | `prologo.spec.ts`, «recargar en cualquier punto»; `partidas.spec.ts` |
| 06 Exportar e importar | Sí | `portada.spec.ts` y `partidas.spec.ts`, entre dos navegadores |
| 07 Partida dañada | En parte | `partidas.spec.ts`, «una partida estropeada»; `portada.spec.ts`, el archivo que no es una partida. Falta recorrer la pantalla que ofrece importar una copia |
| 08 Tema sin destello | Sí | `tema.spec.ts`, «el primer fotograma ya es de…» |
| 09 Solo teclado | En parte | Trozos en `prologo.spec.ts`, `casilleros.spec.ts` y `minijuegos.spec.ts`; el foco, en `tema.spec.ts`. No hay un recorrido entero sin ratón |
| 10 Movimiento reducido | En parte | `lamina.spec.ts`, `apertura.spec.ts` y `tema.spec.ts`. No se mira pantalla por pantalla |
| 11 Lámina paso a paso | Sí | `lamina.spec.ts` |
| 12 La apertura se salta | Sí | `apertura.spec.ts`, «se salta con cualquier tecla» |
| 13 Sin conexión | Sí | `app/test/despliegue/sin-conexion.spec.ts`: con una sola visita y sin red, se empieza el golpe y se juega una rueda. Con el service worker encendido, que hoy solo lleva la vista previa |
| 14 Enlaces profundos | Sí | `recorridos-rutas.spec.ts`: una rueda, una insignia, una llave, lo que todavía no se abre y lo que no existe. Con el servidor de verdad, `despliegue.spec.ts` |
| 15 Consola limpia | Sí | `recorridos-rutas.spec.ts`: todas las pantallas, una a una, sin errores ni peticiones a otros sitios. Una pantalla nueva sin su ejemplo hace fallar la prueba |
| 16 Repaso | Sí | `recorridos-repaso.spec.ts`, con el reloj adelantado: una llave vuelve al día siguiente, a los 3 días y a los 7, y no jugar no quita nada |
| 17 Minijuegos con teclado | Sí | `minijuegos.spec.ts`, los cuatro |
| 18 Escritorio | Sí | `app/test/escritorio/humo.spec.ts`, `cajas.spec.ts` y `banco.spec.ts` |
| 19 Atajos | Sí | `atajos.spec.ts` y el final de `recorridos-rutas.spec.ts` |
| 20 Verbos de los botones | Sí | `accesibilidad.spec.ts` aplica la regla `verbos-boton` de `contenido/terminos-prohibidos.toml` en todas las pantallas |
| 21 Partidas | Sí | `partidas.spec.ts`, «no caben más de seis» y «una borrada espera 30 días»; `ajustes.spec.ts` |
| 22 Modos | Sí, repartido | Jugarlos: `rondas.spec.ts`. La misma fecha da lo mismo: `crates/nucleo/tests/modos.rs` |
| 23 Datos de uso | Sí | `app/test/datos-uso/`, y `partidas.spec.ts` para la web sin ellos |
| 24 Humo de producción | Escrito, sin estrenar | Hace falta que esté publicada. Desde `app/`: `HUMO_URL=https://… npx playwright test -c test/despliegue/humo.config.ts`. Se ha ensayado en local |

## Cuando algo falla

1. **Lee el título de la prueba**: dice qué tenía que pasar. Si no se entiende, eso también se arregla.
2. En las de navegador, Playwright guarda lo que pasó. `npx playwright show-trace` y el archivo `trace.zip` lo enseñan paso
   a paso. En la CI está en los archivos del trabajo.
3. **No la repitas hasta que pase.** Si unas veces pasa y otras no, hay un fallo: en el juego o en la prueba.
4. Si arreglas un fallo que ninguna prueba veía, añade la que lo habría visto.

Las capturas de referencia solo se cambian cuando el cambio de aspecto es a propósito, con
`npm run visual:docker -- --update-snapshots`, y se explica en la petición.

**Gravedad.** Un fallo es **G1** si enseña algo falso, pierde una partida, no deja avanzar o envía datos sin permiso: se para
lo demás y no se publica nada. **G2** si hay otra forma de hacerlo, y se arregla antes de cerrar la etapa. **G3**, menor. **G4**,
una idea.

## Lo que falta

| Qué | Por qué importa |
|---|---|
| Un distrito entero solo con el teclado (09) | Hoy se prueba por trozos, y entre dos trozos se puede perder el foco |
| La pantalla de partida dañada (07) | Es el peor momento para que algo no funcione |
| Capturas de más pantallas | Hoy solo se comparan la portada, un ajuste, las letras y una lámina |
| Medir cuánto código prueban las pruebas de Rust | El plan pide un 85 % en `nucleo` y `memoria`. No está puesto |
| Un iPhone de verdad | WebKit en Windows no se comporta igual que Safari |
