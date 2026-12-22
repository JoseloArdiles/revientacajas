# Informe de los *spikes* de H0

Cada *spike* de la fase H0 se mide contra su criterio de éxito de la tabla 6.13 del
[plan maestro](../../PLAN_MAESTRO.md#613-spikes-técnicos), que es la que manda. Regla de decisión:
si fallan S1 o S2 sin un arreglo razonable, o dos cualesquiera de S3 a S8, se reabre la decisión de
arquitectura con estos datos.

| *Spike* | Estado | Fecha |
|---|---|---|
| S1. Esqueleto de punta a punta | **Superado** (CI en verde, PR #1 fusionada) | 19-12-2026 |
| S2. Taller en un Windows limpio | **Superado** en Windows Sandbox (PR #2 fusionada) | 19-12-2026 |
| S4. Editor | **Superado** en las pruebas automáticas (Chromium, Firefox, WebKit y WebView2) y en la prueba manual con teclado latinoamericano en Chromium. Quedan Firefox y la app de escritorio con teclado físico. PR #4 fusionada con la CI en verde | 19-12-2026 |
| S5. Contenido | **Superado**: Taplo marca los errores y la verificación caza los 3 retos mal etiquetados en 2 s. Falta verlo en VS Code. PR #3 fusionada con la CI en verde | 19-12-2026 |
| S3. Motor didáctico | **Superado** en las pruebas automáticas: triple coherencia con rustc 1.100, instantáneas, Chromium, Firefox y WebKit, y 60 fps con la CPU frenada 4×. Queda la prueba con NVDA. PR #5 fusionada con la CI en verde | 19-12-2026 |
| S8. Tema y accesibilidad | **Superado** en las pruebas automáticas (Chromium, Firefox y WebKit): sin destello, axe sin violaciones en noche y día, texto al 200 % sin cortes a 1280 y 390 px, foco visible y 54 parejas de contraste comprobadas por `cargo xtask tokens`. Ningún color del canon tuvo que cambiar. Falta que el usuario revise los dos modos en su pantalla ([guía](s8-revision.md)) | 19-12-2026 |
| S9. Pruebas del escritorio | **Superado** en local: las pruebas de humo (y las de los enlaces) pasan 126 veces seguidas sin reintentos contra la app real por CDP; la compilación de publicación no abre el puerto de depuración, ni siquiera con `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`; el enlace del Libro se abre en el navegador del sistema sin mover la ventana. En `windows-latest` el trabajo nuevo pasó en 16,5 min. Falta el aviso de U17 con la app instalada. PR #7 fusionada con la CI en verde | 19-12-2026 |
| S10. Taller ampliado | **Superado** en el equipo de desarrollo y en Windows Sandbox sin Build Tools (9 de 9 criterios): arnés propio de `#[test]` con los tres casos de `should_panic`, carpeta de solo lectura, `win.ini` con «Operation not permitted», tu cerradura por tuberías, etapa 05 con `azar`, varios archivos y biblioteca más binario. Programa del instalador: 21,6 MB (unos 23,7 MB cuando la app use el arnés propio) | 19-12-2026 |
| S6. Arte y apertura | **Superado** en las pruebas automáticas: capa frontal de 19,3 KB, apertura de 458 KB a 2x, los 24 fotogramas listos en 78 a 307 ms (Chromium y Firefox) y sin fotogramas saltados, axe sin violaciones de noche y de día. Biblioteca de materiales y luces, receta, anclajes, conversión y reproductor. Falta que apruebes el aspecto ([guía](s6-revision.md)), Safari de verdad y un móvil | 19-12-2026 |
| S11. Regresión visual y tipografía | **Superado** en el equipo, dentro de la imagen oficial de Playwright con Docker: la misma captura 10 veces seguidas da 0 píxeles de diferencia (130 de 130 con tolerancia 0, y 100 de 100 en una réplica limpia del trabajo nuevo de la CI); Archivo y Besley pesan 82,8 KB de 90 y Recursive 39,0 KB de 40, con ejes recortados (el plan B); el cero lleva barra siempre. Las capturas han cazado un fallo de la lámina de S3. Falta que apruebes la tipografía ([guía](s11-revision.md)) y ver el trabajo nuevo en la CI | 19-12-2026 |
| S7. Despliegue | **Superado en Cloudflare**, salvo Safari. En la URL de versión, en Chromium, Firefox y WebKit: enlace profundo, cero violaciones de CSP, **cero peticiones a otros orígenes** (de 181 a 256 por recorrido), sin conexión tras la primera visita (58 archivos precargados), Opus en WebM elegido y reproducido. Núcleo listo a los 1,7 s con el 4G rápido y a los 4,9 s con el lento (CPU ×4, 298 KB). Cloudflare pone `X-Robots-Tag: noindex`; apagada, la URL da 404. Lighthouse de accesibilidad 100 (en local). Falta Safari de verdad ([guía](s7-prueba-safari.md)) | 20-12-2026 |
| S12. Datos de uso | **Superado en Cloudflare.** El Worker en Rust (`workers-rs` 0.9.0) comparte `Cargo.lock` con `nucleo-web` con la misma `wasm-bindgen` 0.2.130. Desplegado en la ruta del ensayo con D1 en la UE (el plan gratuito lo deja): un lote de 100 hechos gasta **3,8 ms de CPU de mediana** (una sola petición, probablemente en frío, 19,6 ms), 2 llamadas a D1, ≈ 340 bytes por fila; arranque de 12 ms; **0 registros de invocación**; la ruta viene en modo cerrado; la regla del WAF bloquea la petición 21. Borrado en dos pasos y errores como en local. Se apagó Web Analytics (RUM) en `joseardiles.online`. Lo del ensayo (Worker, base y DNS) ya está borrado | 20-12-2026 |

## Cierre de H0

**H0 está cerrada desde el 20-12-2026.** Los doce *spikes* se superaron: ninguno de S1 a S8 falló,
así que la regla de decisión no reabre la arquitectura, y la
[ADR-001](../secciones/arquitectura-decision.md#2-adr-001-decisión-final) pasa de «aceptada,
condicionada a los *spikes*» a **confirmada**. Lo que sí cambia son los detalles: los
146 ajustes al plan que fueron saliendo (abajo).

### Criterios de aceptación de H0 (7.4.2)

| Criterio | Estado |
|---|---|
| 1. Un informe con cada criterio medido como número | Este documento |
| 2. La regla de decisión de la arquitectura | No falló ningún *spike*: no se reabre |
| 3. La ADR-001, confirmada o sustituida | Confirmada el 20-12-2026 |
| 4. El esqueleto de S1 en `main`; el resto del código de los *spikes* en ramas `spike/*`, sin fusionar sin reescribirlo con pruebas | **Se hizo de otra forma**: cada *spike* entró en `main` por su PR, con sus pruebas y su trabajo de CI obligatorio (8 comprobaciones requeridas), en vez de quedarse en ramas aparte. El plan tiene que recogerlo: el código de los *spikes* ya es la base de H1, y lo que no valga se reescribe en su paquete |
| 5. La CI comprueba que `src/` y `examples/` no cambian respecto a `clasico-v0.1.0` | Añadido al trabajo «Rust (juego de terminal, etapas y núcleo)»: `git diff --exit-code clasico-v0.1.0 -- src examples`. Hoy no hay ningún cambio |

**Entregables:** este informe; el esqueleto en `main`; las versiones fijadas (`rust-toolchain.toml`,
los `package-lock.json` de `app/` y `deploy/cloudflare/`, `Cargo.lock`); la ADR actualizada; y las
capturas de la caja fuerte de noche y de día, en `/dev/apertura` con la compilación de pruebas
(Chromium, 1280 × 900):

| Noche | Día |
|---|---|
| ![La caja fuerte de noche](capturas/caja-fuerte-noche.png) | ![La caja fuerte de día](capturas/caja-fuerte-dia.png) |

**Calendario:** el plan ponía H0 del 11-01-2027 al 5-02-2027; se hizo entre el 19 y el 20-12-2026,
con agentes en paralelo. El resto del calendario no se mueve solo por eso: lo recalibra el cierre de
H1 (U02).

**Decisión U12** (encargos del taller con las etapas de `examples/`): **(A)**, compilarlas a
WebAssembly sin red con el módulo `azar` en lugar de `rand`, como avaló S10 [usuario U12]. Va en
el paquete TA04, en H2.

### Ajustes al plan

Cada *spike* tiene su apartado «Lo que el plan tiene que ajustar». En total son **146**. Se
aplican al plan maestro en una tarea aparte, antes de empezar H1a, sin cambiar las decisiones:

| *Spike* | Ajustes |
|---|---|
| [S1. Esqueleto de punta a punta](#s1-esqueleto-de-punta-a-punta) | 6 |
| [S2. Taller en un Windows limpio](#s2-taller-en-un-windows-limpio) | 9 |
| [S3. Motor didáctico](#s3-motor-didáctico) | 13 |
| [S4. Editor](#s4-editor) | 13 |
| [S5. Contenido](#s5-contenido) | 12 |
| [S6. Arte y apertura](#s6-arte-y-apertura) | 13 |
| [S7. Despliegue](#s7-despliegue) | 18 |
| [S8. Tema y accesibilidad](#s8-tema-y-accesibilidad) | 10 |
| [S9. Pruebas del escritorio de extremo a extremo](#s9-pruebas-del-escritorio-de-extremo-a-extremo) | 11 |
| [S10. Taller ampliado](#s10-taller-ampliado) | 10 |
| [S11. Regresión visual y tipografía](#s11-regresión-visual-y-tipografía) | 12 |
| [S12. Datos de uso](#s12-datos-de-uso) | 19 |

### Lo que te toca a ti (sin fecha)

- NVDA con las láminas ([guía](s3-prueba-nvda.md)).
- El editor con teclado físico en Firefox y en la app de escritorio ([guía](s4-prueba-manual.md)).
- Ver la validación del contenido en VS Code (S5).
- Revisar los dos modos en tu pantalla ([guía](s8-revision.md)), aprobar la caja fuerte
  ([guía](s6-revision.md)) y la tipografía ([guía](s11-revision.md)).
- El aviso de U17 con la app instalada (S9).
- Safari en un iPhone o un Mac, si tienes ([guía](s7-prueba-safari.md)).

Ninguna bloquea H1a.

---

## S12. Datos de uso

**Rama:** `h0/s12-datos-uso` (fase local). **Dónde se midió:** en el equipo de desarrollo (Windows 11
Pro), con Rust 1.100.0, Node 24.22.1, `wrangler` 4.173.1 (el fijado de S7) y D1 local de Miniflare
dentro de `wrangler dev`, **sin cuenta de Cloudflare**; además, una réplica del trabajo nuevo de la
CI en un contenedor Linux limpio (`mcr.microsoft.com/playwright:v1.66.0-noble`, con rustup, `gcc`,
`npm ci` y las mismas órdenes). Después, el 20-12-2026, **en Cloudflare**: el Worker desplegado con
`datos.yml` en `revientacajas-ensayo.joseardiles.online/datos/*`, con una base D1 de usar y tirar en
la UE, probado desde el equipo de desarrollo (sale por el centro de datos de Río, `GIG`). Ver
«Resultados en Cloudflare».

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| *Crate* `datos-uso` | `crates/datos-uso` | Rust puro (solo `serde` y `serde_json`): el lote, 8 de los 17 hechos (H01 `inicio`, H03, H04 `rueda`, H05, H07, H09, H16 y H17), `Lote::desde_json` y `Lote::validar` (≤ 100 hechos, ≤ 48 KiB, `n` creciente y ≤ 10 000, lote 1 a 300, esquema y consentimiento, coherencia entre campos) y `PeticionBorrar`. **Ningún campo es un `String` suelto**: los ids son tipos con su forma y su longitud máxima (escritas a mano, sin `regex`), las listas cerradas son enums y los números redondeados (`t` a 10, `tiempo_s` a 5...) son `Redondeado<PASO, TOPE>`, que rechaza un 7 donde va un múltiplo de 5. Todo con `deny_unknown_fields`. Los errores no repiten nada de lo recibido. Un generador determinista de lotes de ejemplo (`ejemplo::lote_de_100`) |
| Prueba de propiedades | `crates/datos-uso/tests/propiedades.rs` | `proptest` 1.12.0: **10 000 lotes válidos al azar** se validan, vuelven iguales de su JSON y ninguna cadena queda fuera de su forma, comprobada con las expresiones regulares del plan (no con las funciones del *crate*); 1000 lotes con un campo inventado y 1000 con texto libre en un id se rechazan. Más límites, números sin redondear y que el error no repite la marca |
| Worker de datos | `servicios/datos` (*crate* `servicio-datos`) | `workers-rs` 0.9.0 con D1. `POST /datos/v1/lotes`: comprueba origen, interruptor, tipo y tamaño **antes** de leer el cuerpo; valida con `datos-uso`; lee la sesión y el cupo del día en **una** consulta y lo escribe todo (sesión, hechos y cupo) en **un `batch`**, que es una transacción. `POST /datos/v1/borrar`: hasta 100 sesiones en dos pasos (buscar su `dia` por la clave; un `batch` con un `DELETE` por sesión y el de las sesiones). Cron diario: 180 días (y 7 para el cupo). Límites por sesión, tope diario (20 000 filas y 500 sesiones nuevas), 400 MB de `size_after`, `410` con `RECOGIDA` cerrada, respuestas con `no-store` y `nosniff`. Solo lee `Content-Type`, `Content-Length` y `Origin`, desde un único módulo (`cabeceras.rs`) |
| SQL | `servicios/datos/src/consultas.rs` | Sin nada de Cloudflare, probado en nativo. Inserciones en bloque: `?1` (día) y `?2` (sesión) compartidos y dos parámetros por hecho (reto y `datos`); `n`, `t` y `tipo` van escritos porque sus tipos solo admiten cifras o un nombre de una lista cerrada. **49 hechos por sentencia** |
| Migración | `servicios/datos/migraciones/0001_inicio.sql` | El esquema de 6.11.6, con `sesion` `WITHOUT ROWID` (ver «Lo que el plan tiene que ajustar», 6) y la tabla `cupo` |
| Compilación | `servicios/datos/compilar.mjs` | La orden de `build.command`. Llama a `worker-build` 0.9.0 con el perfil `wasm` del *workspace* y **sin descargar nada**: le pasa el `wasm-bindgen` 0.2.130 instalado y el `esbuild` 0.28.2 del wrangler fijado, y no usa `wasm-opt` (`--no-opt`), que bajaría de GitHub. Falla con un mensaje claro si falta algo |
| Configuración | `deploy/cloudflare/datos/wrangler.jsonc` | `main` y `build.cwd` hacia `servicios/datos`, D1 `DATOS` con un **marcador** en `database_id`, ruta **solo** `revientacajas-ensayo.joseardiles.online/datos/*`, `workers_dev` y `preview_urls` en `false`, `observability.enabled`, `logs.enabled` e `invocation_logs` en `false`, Cron `17 3 * * *`, `RECOGIDA` y `ORIGENES` |
| Comprobación antes del *token* | `deploy/cloudflare/datos/comprobar-datos.sh` | Falla con el marcador de la base, con cualquier otro nombre de `joseardiles.online`, con un dominio propio, con `workers.dev` o las URL de versión encendidas, con los registros encendidos, si `main` no es el Worker compilado o si falta `RECOGIDA`. Hoy falla, a propósito, solo por el marcador |
| Pruebas del Worker | `servicios/datos/pruebas/` | `lanzar.mjs` genera los lotes, compila, crea una D1 local nueva (`migrations apply --local`), arranca `wrangler dev` y pasa `codigo.test.mjs` (4 pruebas sobre el código y la configuración) y `worker.test.mjs` (11 contra el Worker). `espia.mjs`, **solo de pruebas**, envuelve el Worker compilado sin tocarlo y anota qué cabeceras lee, si toca el objeto `cf` y cada llamada a D1 con su `meta` |
| CI | `.github/workflows/ci.yml`, trabajo `datos` | «Datos de uso (datos-uso y el Worker con D1 local)», en `ubuntu-latest`, sin secretos. Solo trabaja si el cambio toca `crates/datos-uso`, `servicios/datos`, `deploy/cloudflare/datos`, el wrangler fijado, `Cargo.*` o el propio flujo; si no, termina en verde. Formato y clippy de los dos *crates* (el Worker, a `wasm32`), `cargo test`, `lanzar.mjs` y las mediciones en el resumen. Instala `pkg-config` y `libssl-dev`, que `worker-build` necesita para compilar en Linux (lo encontró la réplica). Los flujos de S7 no cambian |
| *Workspace* | `Cargo.toml`, `Cargo.lock` | `members` con `"servicios/datos"`. El `Cargo.lock` solo **añade** 18 paquetes; ninguno de los que había cambia de versión |

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| El Worker comparte `Cargo.lock` con `nucleo-web` sin forzar otra versión de `wasm-bindgen` | `worker` 0.9.0 (publicado el 11-11-2026) pide `wasm-bindgen ^0.2.130`, `js-sys` y `web-sys ^0.3.107`: las mismas que ya fijaba `nucleo-web` (`=0.2.130`). El `Cargo.lock` tiene **una sola** versión de `wasm-bindgen` (0.2.130), y `cargo tree` la da para los dos. `servicios/datos` es miembro del *workspace*; no hace falta sacarlo | **Sí** |
| `build.cwd` y `main` de `deploy/cloudflare/datos/wrangler.jsonc` compilan desde `servicios/datos` | `wrangler deploy --dry-run` (no despliega ni usa *token*) compila y empaqueta: 565 KiB, **149 KiB con gzip**. `wrangler dev` con esa misma configuración arranca y responde. **Pero solo ejecutado desde `deploy/cloudflare/datos`**: wrangler 4.173.1 resuelve `build.cwd` desde la carpeta en la que se ejecuta, no desde el archivo (`main` sí es relativo al archivo); desde la raíz falla con un engañoso `spawn cmd.exe ENOENT` (ajuste 4) | **Sí**, desde su carpeta |
| Validar e insertar 100 hechos en ≤ 8 consultas | **2 llamadas a D1** (una lectura y un `batch`) con **6 sentencias**: la lectura, la sesión, 3 inserciones de hechos (49, 49 y 1) y el cupo. Ninguna pasa de 100 parámetros (2, 8, 100, 100, 4 y 3) | **Sí** |
| Validar e insertar 100 hechos en ≤ 10 ms de CPU | `wrangler dev` no da la CPU de un Worker. Medido aparte, con el lote de 100 hechos (24 574 bytes), leer, validar y preparar la columna `datos`: **0,37-0,39 ms** de mediana en WebAssembly sobre V8 (Node 24, `wasm32-wasip1`, perfil `wasm`), 0,46-0,50 ms el p95 y **3,3-3,6 ms la primera vez** (código frío); en nativo, 0,18 ms. **En Cloudflare** (métricas del Worker, 33 lotes de 40 a 100 hechos): **3,8 ms de mediana**, 4,2 ms el p75 y una sola petición por encima de 10 ms, **19,6 ms**, probablemente la primera en frío (tardó 1,2 s de ida y vuelta); sin ella, como mucho 8,9 ms. Ningún error | **Sí** en la mediana; el arranque en frío pasa de 10 ms (ajuste 18) |
| El panel no muestra registros de invocación | En la configuración, apagados; el código no escribe registros (lo comprueba `codigo.test.mjs`). El pegamento que genera `worker-build` sí tiene dos `console.log`/`console.error`, solo tras un pánico (ajuste 11). **En Cloudflare**: Workers Logs no tiene **ningún evento** del Worker tras más de 60 peticiones; la configuración del Worker no tiene `observability`, `logpush` ni *tail consumers* | **Sí** |
| La ruta en modo de fallo cerrado no cae en la web | La ruta que crea `wrangler deploy` **ya viene en modo cerrado** (`request_limit_fail_open: false`; en el panel, «Fail closed (block)»), así que no hubo que cambiarla. Ese modo solo decide qué pasa al agotar las 100 000 peticiones diarias del plan gratuito (ajuste 16). No se pudo agotar el límite para verlo | **Sí** (por defecto) |
| D1 creada con jurisdicción `eu` en el plan gratuito | En el panel, «Specify jurisdiction: The European Union»; la API la devuelve con `jurisdiction: "eu"` y `migrations apply --remote` funciona con el `database_id` (sin poner la jurisdicción en `wrangler.jsonc`) | **Sí** |
| Web Analytics, *Browser Insights* y Zaraz apagados | **Estaban encendidos**: Web Analytics (RUM) con instalación automática en `joseardiles.online`, en el modo «Enable, excluding visitor data in the EU», y también en `joseloardiles.online`. Se **apagó en `joseardiles.online`** («Disable»; el ajuste `rum` de la zona queda en `off`) y la página del juego de terminal ya no lleva `beacon.min.js`. Zaraz no tiene ninguna herramienta y no inyecta nada (ajuste 17) | **Sí**, tras apagarlo |
| Filas escritas y leídas reales, bytes por fila y `meta.size_after` | **En D1 local**: un lote de 100 hechos escribe **101 filas** (99 hechos, la sesión y el cupo; el `inicio` va en la fila de la sesión) y lee 0; el mismo lote reenviado escribe 2 (sesión y cupo) y ningún hecho repetido. **329 bytes por fila en disco** (20 sesiones de 100 hechos: 1980 filas, `size_after` de 217 088 a 868 352) y 261 de texto (el JSON de `datos`, 208 de media y 427 como mucho). `meta.size_after` llega a `workers-rs` (`D1ResultMeta`) y el Worker lo usa para el tope de 400 MB. Borrar 2 sesiones: el primer paso lee 5 filas; en total, 208 leídas y 200 escritas. **En Cloudflare**, tras 33 lotes (31 sesiones): **3109 hechos**, ninguno repetido por el reintento; la base ocupa **1 073 152 bytes**, ≈ 340 por fila (329 en local); 269 bytes de texto por hecho | **Sí** |
| `wrangler d1 execute --remote` con un *token* de solo lectura | No se probó: haría falta otro *token* (solo lectura de D1). Las consultas de comprobación se hicieron desde el panel | **Sin comprobar** |

Lo demás que pide el plan para S12 y RT21:

| Qué | Resultado |
|---|---|
| Tamaño del Worker (6.15, punto 16) | Perfil `wasm` sin `wasm-opt`: **538 KB de WASM, 144 KB con gzip** (113 KB con brotli); con el JavaScript, 565 KiB y 149 KiB con gzip según wrangler. Con `--release` serían 739 KB y 191 KB. Cabe de sobra en el plan gratuito (3 MB comprimido y 64 MiB sin comprimir, según la documentación de Cloudflare [sin verificar en esta revisión]). El **arranque**, en Cloudflare: **12 ms** (lo dice `wrangler deploy`) |
| Cabeceras que el Worker lee (regla 1) | Con `CF-Connecting-IP`, `X-Forwarded-For`, `User-Agent`, `Accept-Language`, `Referer`, `Cookie` y `CF-IPCountry` en la petición, el espía ve **solo** `get("origin")`, `get("content-type")` y `get("content-length")`, ninguna lectura del objeto `cf` y ningún recorrido de las cabeceras; ninguno de esos valores aparece en la base. Lo comprueban todas las peticiones de las pruebas, no solo esa |
| Borrado en dos pasos | Deja **0 filas** de las sesiones borradas (hechos y sesión) y no toca las demás; una sesión desconocida o repetida no cuenta |
| Retención | El Cron (`/__scheduled` de `wrangler dev --test-scheduled`) borra la sesión de hace 181 días y sus hechos, deja la de hace 179 y lo de hoy, y borra el cupo de hace 8 días |
| Respuestas de error | `400 {"error": "esquema"}` para 10 lotes mal formados distintos, sin tocar la base; `413` sin leer el cuerpo; `415`; `410 {"recogida": "cerrada"}` (y borrar sigue); `403` con otro `Origin`; `405` con `Allow: POST`, también a `OPTIONS`; `404`; `503 {"error": "cupo"}` con `Retry-After` hasta las 00:00 UTC; ninguna cabecera de CORS |
| Pruebas | `cargo test -p datos-uso`: 12 (7 de integración, 4 unitarias y el ejemplo de la documentación; la de 10 000 lotes tarda unos 100 s sin optimizar). `cargo test -p servicio-datos`: 3. `lanzar.mjs`: **15 de 15** (4 de código y configuración y 11 contra el Worker). **En el contenedor Linux** (Ubuntu noble, Node 26), las mismas órdenes que el trabajo `datos`: formato y clippy sin avisos, `cargo test` de los dos *crates* en verde (la de 10 000 lotes, 91 s) y `lanzar.mjs` 15 de 15; el WASM compilado allí pesa 539 198 bytes (144 023 con gzip) |
| Versiones fijadas | `worker` `=0.9.0` y `worker-build` 0.9.0 (11-11-2026), `proptest` `=1.12.0` (10-10-2026), `wasm-bindgen` 0.2.130 y `esbuild` 0.28.2 (los que ya había). Los 18 paquetes nuevos del `Cargo.lock` se publicaron hace más de 7 días (el más reciente, `chrono` 0.4.46, el 10-12-2026) |

Lo que ya había sigue en pie: `cargo test -p nucleo -p datos-uso` y
`cargo build -p nucleo-web --target wasm32-unknown-unknown` pasan sin cambios.

### Resultados en Cloudflare

El 20-12-2026, desde `main`, con cada trabajo con *token* aprobado a mano en el entorno `datos`:

| Paso | Ejecución | Resultado |
|---|---|---|
| `migrar` | 50582089788 | `0001_inicio.sql` aplicada a la base de la UE |
| `desplegar` (recogida abierta) | 50582193620 | Versión `0983b237`. **149,08 KiB con gzip** (566,25 KiB sin comprimir), **arranque de 12 ms**, ruta `revientacajas-ensayo.joseardiles.online/datos/*` y el Cron `17 3 * * *` registrado. Compilar el Worker en el ejecutor tarda ≈ 2,5 min |
| Lotes | Desde el equipo, con `Origin` del ensayo, cada 0,7 s | El lote de 100 hechos, su reintento, un segundo lote de 40 y 30 sesiones de 100: todos **202**. Ida y vuelta ≈ 500 ms (la primera, 1,2 s): el Worker corre en Río y D1 está en la UE (*wall time* de 382 ms de mediana) |
| Errores | | `400 esquema`, `415 tipo`, `403 origen`, `405 metodo` y `404 ruta`, todos en JSON. Fuera de `/datos/` responde el túnel (404) |
| Borrado | | `{"borradas":2}` y 0 filas de esas sesiones; quedan 2911 hechos y 29 sesiones |
| Regla del WAF | 30 peticiones seguidas | Las 20 primeras llegan al Worker; de la 21 a la 30, **429**. A los 11 s vuelve a pasar |
| Panel | | Ruta en «Fail closed», sin registros, Web Analytics apagado en la zona (ver la tabla de criterios) |

Al terminar, el juego de terminal (`revientacajas.joseardiles.online`) sigue respondiendo 200.
Después **se borró lo del ensayo** (paso 8 de abajo).

### La fase desplegada, paso a paso

Cada paso que use el *token* espera tu aprobación. Los ocho pasos se hicieron el 20-12-2026:

1. **El *token* del entorno `datos`** (el entorno de GitHub ya existe, FP6): en Cloudflare, un
   *token* con *Workers Scripts: Edit* y *D1: Edit* en la cuenta y *Workers Routes: Edit* en la zona
   `joseardiles.online`; en GitHub, sus secretos en el entorno `datos`. **Hecho**: «revientacajas
   datos (GitHub)», sin caducidad, con esos tres permisos; `CLOUDFLARE_API_TOKEN` y
   `CLOUDFLARE_ACCOUNT_ID` en el entorno `datos`.
2. **La base de usar y tirar** `revientacajas-datos-s12`, en el panel (*Storage & Databases > D1*),
   con **jurisdicción `eu`**. **Hecho: el plan gratuito sí deja crearla con jurisdicción `eu`**
   (el panel ofrece «The European Union», «The United States» y «FedRAMP»; la API la devuelve con
   `jurisdiction: "eu"`). Su id está en `database_id` y `comprobar-datos.sh` ya pasa.
3. **El nombre `revientacajas-ensayo.joseardiles.online`**: el registro DNS con *proxy* que necesita
   una ruta, según la regla 2 de «Las versiones internas». **Solo ese nombre**: ni
   `revientacajas.joseardiles.online` ni otro. **Hecho**: un CNAME con *proxy* al túnel de la VM,
   igual que el del juego de terminal (lo que hace `cloudflared tunnel route dns` en la fase 2 del
   cambio de dominio). Sin regla en el *ingress*, el túnel responde **404**; el juego de terminal
   sigue respondiendo 200.
4. **La regla del WAF** (la única del plan Free): más de 20 peticiones a `/datos/` en 10 s desde una
   IP, bloqueo de 10 s. **Hecho**: «revientacajas datos: ráfagas a /datos/», con
   `(http.host eq "revientacajas-ensayo.joseardiles.online" and starts_with(http.request.uri.path, "/datos/"))`.
   En el plan Free la característica no se elige: cuenta por IP **y por centro de datos**
   (`ip.src` y `cf.colo.id`), y el periodo y el bloqueo solo pueden ser 10 s.
5. **Los despliegues, uno a uno con tu aprobación**, con `.github/workflows/datos.yml` (CI07,
   entorno `datos`; añadido después de la fase local, con `actionlint` 1.7.12 y `zizmor` 1.33.1 sin
   avisos). Solo a mano y desde `main`, sin cachés y con wrangler ejecutado **desde
   `deploy/cloudflare/datos`** (ajuste 4). Tres acciones:
   - `compilar` (sin secretos): compila el Worker y hace `wrangler deploy --dry-run`.
   - `migrar`: `comprobar-datos.sh` y `wrangler d1 migrations apply DATOS --remote`. Va antes del
     primer despliegue.
   - `desplegar`: `comprobar-datos.sh`, compila y `wrangler deploy`. La entrada `recogida`
     (`abierta` o `cerrada`) es el interruptor general. El resumen recuerda mirar en el panel que la
     ruta sigue en modo de fallo cerrado.

   Borrar el Worker, la base y el registro DNS al terminar se hace en el panel: el flujo no borra
   nada. Comandos:
   `gh workflow run datos.yml --ref main -f accion=migrar` y, después,
   `gh workflow run datos.yml --ref main -f accion=desplegar -f recogida=abierta`.
6. **En el panel, después de desplegar**: la ruta en **modo de fallo cerrado**; Web Analytics,
   *Browser Insights* y Zaraz apagados; y, tras unos lotes, que **no hay registros de invocación**.
7. **Qué medir allí**: la **CPU** por petición de un lote de 100 hechos (métricas del Worker, mediana
   y p99) frente a los 10 ms; el **arranque** (lo dice `wrangler deploy`); filas leídas y escritas y
   `size_after` reales (el `meta` de D1 y las métricas de la base) frente a las de local; que la
   ruta cerrada no cae en ninguna web; si un nuevo despliegue conserva el modo cerrado; el texto del
   error de cuota de D1, si se puede provocar; y si `wrangler d1 execute --remote` funciona con un
   *token* de solo lectura. Las pruebas de `worker.test.mjs` sirven contra la dirección del ensayo
   quitando el espía [propuesta].
8. **Al terminar, borrar**: el registro DNS de `revientacajas-ensayo` (y su certificado), la ruta,
   la base `revientacajas-datos-s12` y el Worker `revientacajas-datos` (o dejarlo sin ruta). La
   regla del WAF y el *token* pueden quedarse para WE06. **Hecho**, en el panel: el Worker (con él se
   fueron su ruta y su Cron; la zona no tiene rutas de Workers), la base (la cuenta no tiene ninguna
   D1) y el registro DNS (la zona vuelve a sus 6 registros; el nombre ya no resuelve). **No había
   certificado que borrar**: el ensayo usó el universal de la zona (`joseardiles.online` y
   `*.joseardiles.online`), no uno avanzado. Se quedan la regla del WAF (no hace nada sin ese nombre),
   el *token* del entorno `datos` y Web Analytics apagado. El juego de terminal sigue respondiendo 200.

### Lo que el plan tiene que ajustar

1. **H04 `rueda` tiene dos `tipo`.** El catálogo usa `tipo` para el nombre del hecho y también para
   el tipo de reto (`T01`…). En JSON no pueden convivir: aquí el segundo es **`tipo_reto`**.
2. **`\d` no es «una cifra» en las expresiones de 6.6.2.** En Rust (`regex`) y en JavaScript con
   `u`, `\d` admite cifras de cualquier alfabeto (`R٠٥.1`): la prueba de propiedades las generó. Las
   formas de los ids deben escribirse con `[0-9]`.
3. **La marca de A17 (`zz-marca-unica`) tiene forma de id de malentendido** (`^[a-z0-9]+(-[a-z0-9]+)*$`)
   y pasaría la validación en ese campo; también cualquier palabra en minúsculas que la persona
   teclee. La forma no basta para los campos con forma de palabra: o `datos-uso` lleva la lista
   cerrada de malentendidos del catálogo (generada del contenido), o se acepta y la marca de A17
   lleva mayúsculas y un espacio (como en estas pruebas).
4. **`build.cwd` es relativo a la carpeta en la que se ejecuta wrangler**, no al archivo (wrangler
   4.173.1); `main` y `migrations_dir` sí son relativos al archivo. El comentario de 6.11.6 («las
   rutas son relativas a este archivo») vale para estos dos. `datos.yml` y quien lo pruebe a mano
   tienen que ejecutar wrangler desde `deploy/cloudflare/datos`.
5. **`worker-build` 0.9 no es solo `worker-build --release`.** Deja `build/index.js` (el
   `build/worker/shim.mjs` del plan solo queda como alias) y, si no se le dan, **descarga**
   `wasm-bindgen`, `esbuild` y `wasm-opt` de GitHub y de npm al compilar. `compilar.mjs` le pasa las
   versiones fijadas y no usa `wasm-opt`. Con el perfil `wasm` del *workspace* el WASM pesa un 27 %
   menos que con `--release` (538 frente a 739 KB).
6. **`sesion` sin `rowid`.** Con `id TEXT PRIMARY KEY` en una tabla normal, D1 cuenta **2 filas
   escritas** por sesión (la tabla y el índice de la clave); con `WITHOUT ROWID`, 1. La migración ya
   lo lleva.
7. **Las cuentas de «8 consultas».** El plan contaba 7 parámetros por hecho y 14 hechos por
   sentencia (8 sentencias para 100 hechos). Con el día y la sesión compartidos y `n`, `t` y `tipo`
   escritos en la sentencia salen **49 hechos por sentencia**: 3 sentencias de hechos y 6 en total
   por lote, en 2 llamadas. Y el `inicio` va solo en la fila de la sesión (99 filas de `hecho` por
   lote de 100), como dice el esquema; el plan debería decirlo también en el catálogo.
8. **Respuestas que la tabla de rutas no lista:** `403 {"error": "origen"}` (otro `Origin`), `411`
   (sin `Content-Length`), `400 {"error": "limite"}` (sesión de más de 300 lotes: el plan no decía
   el código; el cliente la descarta como un `400`) y `503 {"error": "base"}` con `Retry-After: 60`
   (otro error de D1). Y el error de cuota de D1 se reconoce por su texto (`exceeded`, `limit`,
   `quota`) [sin verificar: en local no se puede provocar].
9. **El interruptor falla cerrado:** sin la variable `RECOGIDA`, o con cualquier valor que no sea
   `abierta`, el Worker responde `410`.
10. **El tamaño por fila cuadra con el cálculo:** 329 bytes por fila en disco en D1 local (el plan
    estimaba unos 300). Con 80 hechos por sesión, ≈ 26 KB por sesión y **≈ 104 sesiones con datos
    al día sostenidas** en 500 MB y 180 días (el plan decía ≈ 100). En Cloudflare salen ≈ 340 bytes
    por fila (1 073 152 bytes con 3141 filas, contando la base vacía): ≈ 28 KB por sesión y **≈ 100
    sesiones al día**, lo que decía el plan.
11. **El pegamento de `worker-build` escribe en la consola tras un pánico** (`Reinitializing Wasm
    application` y `Critical`). No es código del proyecto y solo pasa si el Worker entra en pánico;
    que con los registros apagados no se guarde está [sin verificar]. La regla 2 debería decir
    «sin registros propios».
12. **`workers-rs` coge el objeto `cf` al convertir la petición** (`From<web_sys::Request>`), aunque
    no lea nada de él: el espía lo ve tocar la propiedad `cf`, pero ninguno de sus campos. La regla 1
    se cumple en lo que importa (no se lee país, ciudad ni red) y la prueba lo comprueba así.
13. **El borrado diario de sesiones recorre la tabla `sesion` entera** (su clave es `id`, no
    `dia`): con 50 sesiones al día, ≈ 9000 filas leídas por día. Es poco; si creciera, un índice por
    `dia` (una escritura más por sesión). La regla «toda consulta sobre `hecho` filtra por `dia`» se
    cumple.
14. **`servicio-datos` también compila en nativo**, así que su SQL tiene pruebas con `cargo test`
    (en el trabajo `datos`; el trabajo `rust` no lo toca). 6.4.2 decía que quedaba fuera de las
    pruebas nativas.
15. **«48 KB» es 48 KiB** (49 152 bytes) en `datos-uso`. Un lote de 100 hechos de ejemplo ocupa
    24 574 bytes: el doble de margen. Con todos los campos opcionales llenos, 100 ruedas pueden
    pasar de 48 KiB (la prueba de propiedades lo encuentra y `validar` las rechaza): el cliente
    tiene que partir el lote por bytes, no solo por número de hechos.
16. **El «modo de fallo» de una ruta solo cuenta al agotar el límite diario** del plan gratuito
    (100 000 peticiones de Workers): el panel lo llama *Request limit failure mode*. No protege de un
    Worker que falla. La ruta que crea `wrangler deploy` ya viene en «Fail closed»; un despliegue
    nuevo la conserva [sin verificar: solo hubo uno]. 6.11.6 tiene que decirlo así.
17. **Web Analytics estaba encendido en la cuenta** (RUM con instalación automática en las dos
    zonas, sin que nadie lo pidiera en este proyecto), y mete `beacon.min.js` en el HTML. El plan
    tiene que contar con apagarlo en `joseardiles.online` (hecho en S12) y comprobarlo antes del día
    del cambio; en `joseloardiles.online` sigue encendido.
18. **El arranque en frío pasa de 10 ms de CPU** (19,6 ms una vez) aunque la mediana se queda en
    3,8 ms. Cloudflare no cortó esa petición. El presupuesto de 10 ms vale para el caso normal; el
    plan debería decir que se mide la mediana y el p99 sin el arranque, y vigilar los `1102`
    (límite de CPU) en las métricas.
19. **La latencia la pone D1 en la UE, no el Worker**: ≈ 380 ms de *wall time* desde Río frente a
    3,8 ms de CPU. Para quien juega no importa (el envío es en segundo plano), pero el cliente no debe
    esperar la respuesta para seguir.

### Cómo probarlo en tu equipo

Sin cuenta de Cloudflare. Una vez, las herramientas fijadas (wasm-bindgen 0.2.130 ya lo tienes):

```powershell
cargo install worker-build@0.9.0 --locked
cd deploy/cloudflare
npm ci --ignore-scripts
cd ../..
```

Las pruebas:

```powershell
cargo test -p datos-uso          # la de 10 000 lotes tarda ~100 s
cargo test -p servicio-datos
node servicios/datos/pruebas/lanzar.mjs
Get-Content target/s12/medidas.json
```

Las mediciones de la validación, en nativo y en WebAssembly:

```powershell
cargo run --release -p datos-uso --example medir_validacion
cargo build --profile wasm -p datos-uso --example medir_validacion --target wasm32-wasip1
node servicios/datos/pruebas/medir-wasm.mjs target/wasm32-wasip1/wasm/examples/medir_validacion.wasm
```

Que la configuración de despliegue compila (no despliega ni usa *token*; desde su carpeta):

```powershell
cd deploy/cloudflare/datos
npx --no-install wrangler deploy --dry-run --config wrangler.jsonc --outdir ../../../target/s12/dry
& "$env:ProgramFiles\Git\bin\bash.exe" comprobar-datos.sh   # falla, a propósito, por el marcador de la base
cd ../../..
```

Para mirarlo a mano, con `lanzar.mjs` hecho una vez (deja la base local y el lote de 100 hechos en
`target/s12`):

```powershell
cd servicios/datos/pruebas
node ../../../deploy/cloudflare/node_modules/wrangler/bin/wrangler.js dev --config wrangler.pruebas.jsonc --persist-to ../../../target/s12/estado --test-scheduled
# en otra terminal, desde la raíz:
Invoke-WebRequest -Method Post -Uri http://localhost:8787/datos/v1/lotes -ContentType application/json -InFile target/s12/l100.json -UseBasicParsing
```

La respuesta trae la cabecera `x-espia` (solo en esta configuración de pruebas) con las cabeceras
leídas y las llamadas a D1.

---

## S7. Despliegue

**Rama:** `h0/s7-despliegue` (fase local, PR #11) y `h0/s7-desplegada` (los resultados en
Cloudflare). **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro), con Node 24.22.1,
Playwright 1.66.0 (Chromium 1259, Firefox y WebKit de Playwright), `wrangler` 4.173.1 y Lighthouse
13.9.1 con el Chromium de Playwright. Primero **en local**, contra `wrangler dev` con
`deploy/cloudflare/wrangler.jsonc` y el `_headers` de verdad; después, el 20-12-2026, **contra una
URL de versión de Cloudflare**, encendida para la prueba y apagada al terminar (ver «Resultados en
Cloudflare»). Falta Safari en un iPhone o un Mac.

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Configuración del Worker | `deploy/cloudflare/wrangler.jsonc` | El estado «antes del cambio» de 6.11.1: archivos estáticos sin código de Worker, `not_found_handling: "single-page-application"`, `workers_dev: false` y `preview_urls: false`. Sin rutas, sin dominio |
| Wrangler fijado | `deploy/cloudflare/package.json` y `package-lock.json` | `wrangler` **4.173.1**, versión exacta. Es la más reciente con más de 7 días publicada (la última, 4.176.0, salió el 17-12-2026), como el `cooldown` de Dependabot de 6.11.4 |
| Comprobaciones antes de usar el *token* | `deploy/cloudflare/comprobar-estado-antes.sh` y `comprobar-artefacto.sh` | La primera falla si `wrangler.jsonc` declara rutas, `custom_domain`, un nombre de `joseardiles.online`, `main` o `build`, o si `workers_dev` o `preview_urls` no están en `false`. La segunda falla si el artefacto no trae `index.html` o un `_headers` sellado, o si trae `_worker.js`, `_routes.json`, `_redirects`, `.assetsignore` o enlaces simbólicos |
| Cabeceras | `app/static/_headers` | La CSP de 6.11.1 **con `script-src` y `style-src`** (ver «Lo que el plan tiene que ajustar», 1), `nosniff`, `Referrer-Policy`, `Permissions-Policy` y la caché de cada tipo. El manifiesto del arte y `/service-worker.js`, sin caché larga |
| Sellado de la CSP | `app/scripts/sellar-cabeceras.mjs`, dentro de `npm run build` | Copia a la cabecera los *hashes* del script de arranque que SvelteKit pone en su `<meta>`. Falla si falta la `<meta>`, si un script en línea no tiene su *hash* o si la cabecera y la `<meta>` no dicen lo mismo |
| CSP de SvelteKit | `app/vite.config.ts` | `csp: { mode: 'hash', directives: { 'script-src': ['self', 'wasm-unsafe-eval'], 'style-src': ['self', 'unsafe-inline'] } }`, como dice el plan |
| *Service worker* | `app/src/service-worker/index.ts` (con su `tsconfig.json`) | El de SvelteKit, sin Workbox. Precarga la interfaz, el WASM, las fuentes, el contenido y la página; el arte, el audio y los distritos con *hash*, caché primero y se guardan al pasar; las páginas, red primero con la SPA de respaldo. **Lista blanca** de prefijos: lo demás no se intercepta y el archivo no nombra la ruta de los datos de uso. No guarda nunca HTML con el nombre de otro archivo y corta trozos (206) para los `<audio>` de Safari |
| Quién lo registra | `app/src/lib/sin-conexion.ts`, desde `+layout.svelte` | Solo con la bandera `VITE_SERVICE_WORKER=si`; nunca en el escritorio ni en `npm run dev`. Sin la bandera (la compilación de publicación de H1) da de baja cualquier *service worker* del origen y borra sus cachés: es la «versión que se retira sola» de 6.11.1 |
| Diagnóstico | `app/src/routes/dev/despliegue/` y `app/static/dev/s7.webmanifest` | Estado del *service worker* y sus cachés, la «partida de prueba» en IndexedDB y localStorage, `persist()`, si se abrió desde la pantalla de inicio, el audio (Opus en WebM con AAC de respaldo) y el AVIF de 10 bits. Un resumen para copiar. Solo en compilaciones de desarrollo, como las otras `/dev` |
| Muestras | `app/static/audio/prueba/` y la carpeta de la página | `tic_dial` de `docs/plan/arte/audio-prueba/` en Opus/WebM y AAC/M4A, con el *hash* en el nombre (2,6 KB); `avif10_noche.avif` de `docs/plan/arte/pruebas/` |
| Pruebas | `app/playwright.despliegue.config.ts`, `app/test/despliegue/despliegue.spec.ts`, `npm run e2e:despliegue` | Contra `REVIENTACAJAS_URL_BASE` o, sin ella, contra `wrangler dev` (compila con la bandera y sella). También en la CI: dos pasos nuevos al final del trabajo «Web» |
| Flujos | `.github/workflows/web-vista-previa.yml` y `web.yml` | Ver abajo. Acciones fijadas por SHA, permisos mínimos, `persist-credentials: false`; `actionlint` 1.7.12 y `zizmor` 1.33.1 sin avisos |
| Guía de Safari | `docs/plan/spikes/s7-prueba-safari.md` | La prueba de 6.5.7 en un iPhone o un Mac |

**`web-vista-previa.yml`** (solo `workflow_dispatch`, solo desde `main`) tiene una entrada `accion`:

| Acción | Trabajos | Qué hace |
|---|---|---|
| `compilar` | `compilar` (sin secretos) | Deja el artefacto `web` para probarlo en local |
| `crear` | `compilar` y `crear` (entorno `vista-previa`) | El primer despliegue: `wrangler deploy` de la compilación de publicación con el estado «antes». El Worker existe y no responde en ninguna dirección |
| `subir` | `compilar` y `subir` (entorno `vista-previa`) | `wrangler versions upload --preview-alias <alias>-<sufijo>`. El sufijo (8 hexadecimales) se genera en el trabajo y se enmascara; la salida de wrangler no se imprime |
| `encender` | `interruptor` (entorno `vista-previa`) | `wrangler triggers deploy` con una copia de `wrangler.jsonc` que solo cambia `preview_urls` a `true` (el flujo comprueba que cambia una sola línea) |
| `apagar` | `interruptor` (entorno `vista-previa`) | `wrangler triggers deploy` con `wrangler.jsonc` tal cual (`preview_urls: false`) |

`compilacion: desarrollo` compila con `--mode desarrollo` (rutas `/dev`) y el *service worker*. El
trabajo sin secretos puede compilar una PR (`pr`), sin escribir en la caché de Rust; los trabajos con
*token* hacen *checkout* de `main`, instalan el wrangler fijado con `npm ci --ignore-scripts` y solo
toman de la PR el artefacto. `web.yml` (a mano o con `web-v*`, entorno `produccion`) compila sin
cachés y despliega; mientras dure el estado «antes» se para si `wrangler.jsonc` tiene rutas o dominio.

### Criterios medidos

| Criterio (tabla 6.13) | Resultado (en local y en Cloudflare) | ¿Cumple? |
|---|---|---|
| Un enlace profundo funciona | `/ajustes/aspecto` responde 200 y pinta Ajustes; `/plano` responde 200 y la web enseña su 404. En los 3 motores, en local y en Cloudflare | Sí |
| Cero errores de CSP | Recorrido por `/` (respondiendo una rueda con el WASM), `/ajustes/aspecto`, `/dev/apertura` (girando la manivela), `/dev/editor` (CodeMirror), `/dev/lamina` y `/dev/despliegue`: **0** eventos `securitypolicyviolation` y **0** errores en la consola, en los 3 motores, en local y en Cloudflare. La cabecera lleva los mismos *hashes* que la `<meta>` | Sí |
| Cero peticiones a otros orígenes | En ese recorrido, contando las del *service worker*: en Cloudflare, **0** de 256 (Chromium), 0 de 181 (Firefox) y 0 de 218 (WebKit); en local, 0 de 290, 183 y 218 | Sí |
| Funciona sin conexión tras la primera visita | 58 archivos en la caché de la versión. Con `context.setOffline(true)`: la portada recarga, el WASM responde una rueda, `/ajustes/aspecto` escrito a mano sale y `/dev/despliegue` dice «controla esta página». En los 3 motores, en local y en Cloudflare | Sí |
| Opus en WebM suena, con AAC de respaldo en WebKit | Chromium y Firefox: `canPlayType` «probably» para los dos, eligen **Opus en WebM** y suena hasta el final, en local y en Cloudflare. El WebKit de Playwright para Windows dice «probably» para los dos y no carga ninguno: no tiene reproductor de audio | Chromium y Firefox, sí; **Safari, pendiente** |
| AVIF de 10 bits en Safari | Se descodifica en Chromium y Firefox (1600 × 1000), en local y en Cloudflare. El WebKit de Playwright para Windows no trae AVIF (como en S6) | **Pendiente de Safari** |
| Lighthouse de accesibilidad ≥ 95 | **100** en `/` y en `/ajustes/aspecto` (Lighthouse 13.9.1, móvil por defecto, contra `wrangler dev`). No se repitió en Cloudflare: es la misma compilación | Sí, en local |
| Carga ≤ 4 s en 4G simulado | **En Cloudflare**, Playwright por CDP hasta que el núcleo está listo (la marca `nucleo-listo`), con la CPU ×4: **1,67 s** con el 4G rápido de las DevTools y **4,86 s** con su 4G lento aplicado (562,5 ms de latencia por petición); 298 KB transferidos. En local: 1,55 s y 5,3 s; Lighthouse móvil, **LCP 3,6 s**, FCP 0,9 s, TBT 20 ms, rendimiento 90 en `/`. Ver «Lo que el plan tiene que ajustar», 8 | Sí con el 4G de Lighthouse (en local) y el rápido (en Cloudflare); no con el lento aplicado |
| Una URL de versión con alias abre la web encendida y deja de responder apagada | Encendida, `https://s7-<sufijo>-revientacajas.revientacajas.workers.dev/` sirve la web (200) y pasa todas las pruebas de arriba. Apagada con `accion=apagar`, responde **HTTP 404** (una página de Cloudflare de 19 984 bytes) y la prueba «la URL apagada ya no sirve la web» pasa contra esa dirección. La dirección principal `revientacajas.revientacajas.workers.dev` dio 404 todo el rato | Sí |
| Safari: la partida tras 7 días, con y sin `persist()`, y en la pantalla de inicio | [Guía](s7-prueba-safari.md) y la página `/dev/despliegue` | **Pendiente** (te toca, si tienes iPhone o Mac) |

Además: `npm run e2e:despliegue -- --repeat-each=3` pasa 57 de 57 (24 saltadas a propósito: lo que
solo se mide una vez o solo en Chromium); también sin `app/static/contenido` (como en la CI). Las
pruebas que ya había siguen pasando con la CSP nueva: `npm run e2e`, **220 pasan** y 6 se saltan;
`npm run check` sin avisos (ahora también comprueba el *service worker* con `tsc`);
`cargo xtask tokens --comprobar`, `cargo xtask fuentes` (82,8 KB de 90 y 39,0 KB de 40) y
`medir-editor.mjs` (140,7 KB de 160). **La app de escritorio** con la `<meta>` de la CSP dentro:
compilada en depuración (`tauri build --debug --no-bundle --features depuracion-remota`, sin
publicación), las 6 pruebas de humo de S9 pasan; no registra el *service worker*. `wrangler deploy
--dry-run`, `versions upload --dry-run` y `triggers deploy --dry-run` leen la configuración sin
errores; el último dice «No targets to deploy»: no hay rutas que tocar.

### Resultados en Cloudflare

El 19 y el 20-12-2026, desde `main` (60e7b8b), con cada trabajo con *token* aprobado a mano en el
entorno `vista-previa`:

| Paso | Ejecución | Resultado |
|---|---|---|
| `crear` (compilación de publicación) | 50552597568 | El Worker `revientacajas` existe, sin rutas ni dominios, con `workers_dev` apagado. `revientacajas.joseardiles.online` sigue sirviendo el juego de terminal (200, `ttyd - Terminal`) |
| `subir` (`alias=s7`, compilación `desarrollo`) | 50553729724 | Versión `f2ff95e4` con el alias `s7-<sufijo>`; el sufijo no sale en el registro |
| `encender` | 50553943783 | Bien, pero **la cuenta no tenía subdominio `workers.dev`** y la URL de versión no tenía dónde vivir. Ver «Lo que el plan tiene que ajustar», 17 |
| Subdominio de la cuenta | En el panel | Cloudflare lo crea al abrir *Workers & Pages* por primera vez, **con el nombre del correo**; se cambió a `revientacajas.workers.dev`. El certificado tardó unos 3 minutos |
| Pruebas | `npm run e2e:despliegue` con `REVIENTACAJAS_URL_BASE` | **19 pasan, 0 fallan**, 8 saltadas a propósito (lo que solo se mide en Chromium y la URL apagada). Cabeceras: la CSP sellada, `nosniff` y **`X-Robots-Tag: noindex`, que pone Cloudflare** (`_headers` no la lleva) |
| `apagar` | 50572698435 | La URL de versión responde 404; la prueba de la URL apagada pasa contra ella |

Al terminar, el Worker sigue con `enabled: false` (sin `workers.dev`) y `previews_enabled: false`,
sin rutas ni dominios. El *token* de `vista-previa` (solo *Workers Scripts: Edit* de la cuenta) bastó
para `deploy`, `versions upload` y `triggers deploy`.

### Cómo repetir la fase desplegada

Desde `main`. Cada trabajo con *token* espera tu aprobación en el entorno `vista-previa`. La cuenta
necesita un subdominio `workers.dev` (ya lo tiene: `revientacajas`).

1. **Crear el Worker sin dirección** (una vez; ya está hecho):
   `gh workflow run web-vista-previa.yml --ref main -f accion=crear -f compilacion=publicacion`.
   Apruebas `crear`. Comprueba en el panel que `revientacajas` existe sin rutas ni dominios y con
   `workers.dev` y las URL de versión apagadas.
2. **Subir la versión de la prueba:**
   `gh workflow run web-vista-previa.yml --ref main -f accion=subir -f alias=s7 -f compilacion=desarrollo`.
   Apruebas `subir`. (Para Safari, también `-f alias=s7-safari` y `-f alias=s7-persist`.)
3. **Encender:** `gh workflow run web-vista-previa.yml --ref main -f accion=encender`. Apruebas
   `interruptor`. La dirección es `https://<alias>-revientacajas.revientacajas.workers.dev`, con el
   alias completo (`s7-<sufijo>`) que se ve en el panel (*Deployments*, la versión). Tarda unos segundos.
4. **Probar** desde `app/` (PowerShell), con `cargo xtask wasm` y `npm ci` hechos y los navegadores
   de Playwright instalados:
   `$env:REVIENTACAJAS_URL_BASE = "https://s7-<sufijo>-revientacajas.revientacajas.workers.dev"; npm run e2e:despliegue`.
   Apunta las anotaciones (peticiones, 4G, `x-robots-tag`). Si quieres, Lighthouse (comando en
   «Cómo probarlo»). Y el día 0 de la guía de Safari.
5. **Apagar:** `gh workflow run web-vista-previa.yml --ref main -f accion=apagar`. Apruebas.
6. **Comprobar que deja de responder:**
   `$env:REVIENTACAJAS_URL_APAGADA = $env:REVIENTACAJAS_URL_BASE; npm run e2e:despliegue -- -g "apagada" --project=chromium`.
   Apunta lo que responde Cloudflare (la anotación `apagada`).
7. **Safari, día 8 o después:** encender (3), la guía, apagar (5).

**Si algo sale mal:** `accion=apagar` deja las URL de versión apagadas; si el apagado fallara, en el
panel: *Workers & Pages > revientacajas > Settings > Domains & Routes*, desactivar *Preview URLs* [sin verificar: el nombre exacto en el panel].
Como último recurso, borrar el Worker `revientacajas` en el panel: no tiene rutas ni dominio, así que
**`revientacajas.joseardiles.online` no se entera** (sigue sirviendo el juego de terminal por el
túnel; ningún paso toca el DNS ni las rutas, y el *token* de `vista-previa` no podría). En el
repositorio, revertir el *commit* de la PR.

### Lo que el plan tiene que ajustar

1. **La CSP de `_headers` de 6.11.1 rompe la web.** Sin `script-src`, la cabecera cae en
   `default-src 'self'`, y el navegador aplica la cabecera y la `<meta>` a la vez: bloquea el script
   de arranque de SvelteKit (en línea), WebAssembly (`'wasm-unsafe-eval'`) y los estilos en línea. La
   cabecera necesita `script-src 'self' 'wasm-unsafe-eval'` con los *hashes* y `style-src 'self'
   'unsafe-inline'`. Como el *hash* cambia en cada compilación (el script lleva la versión), lo pone
   `scripts/sellar-cabeceras.mjs` dentro de `npm run build`. Una compilación sin sellar no arranca:
   `comprobar-artefacto.sh` la para antes de subirla.
2. **`/arte/*` inmutable atrapa `manifiesto.json`**, que no lleva *hash*: quedaría un año en la
   caché. Se añade `/arte/:carpeta/manifiesto.json` con `no-cache`. Lo mismo valdrá para los
   manifiestos de cada parada y del audio.
3. **El respaldo de la SPA responde 200 con `index.html` a cualquier archivo que no existe** (un
   arte, un JSON), también a peticiones que no son navegaciones (comprobado con `wrangler dev`; en
   Cloudflare, [sin verificar]). El *service worker* no guarda HTML con el nombre de otro archivo, y
   la web debería mirar el `content-type` antes de leer un JSON.
4. **SvelteKit 3 cambió el *service worker*:** va en `src/service-worker/index.ts` con su propio
   `tsconfig.json` (`$app/tsconfig/service-worker`), y los módulos son `$app/manifest` (`immutable`,
   `assets`), `$app/env` (`version`) y `$app/service-worker` (`self`), no `$service-worker`.
   `svelte-check` no lo mira: `npm run check` añade `tsc -p src/service-worker`.
5. **H1 sin *service worker*, pero con el código dentro.** La bandera `VITE_SERVICE_WORKER=si` lo
   enciende (S7, compilación `desarrollo`); la de publicación va sin ella y, al cargar, da de baja
   cualquier *service worker* del origen. La «versión que se retira sola» vive en la página, no en
   el *service worker*: funciona porque las páginas van siempre red primero, así que el HTML de una
   vuelta atrás llega. AP19 (H2) solo tiene que poner la bandera en `web.yml`.
6. **Cómo se encienden y se apagan las URL de versión** (6.11.1 lo dejaba [sin verificar]):
   `wrangler versions upload` no cambia el ajuste; `wrangler triggers deploy` sí, con `preview_urls`
   explícito, y con esta configuración no toca nada más (en el *dry run*: «No targets»). Wrangler
   4.173.1 lo marca como experimental. El *token* de solo *Workers Scripts: Edit* basta para ese
   ajuste y para `versions upload` (comprobado en la fase desplegada). Al encender se
   encienden **todos** los alias guardados (hasta 1000), no solo el de la prueba: más razón para el
   sufijo enmascarado.
7. **El primer despliegue.** Si `versions upload` puede crear el Worker está [sin verificar]; para no
   depender de ello, `crear` hace un `wrangler deploy` en `vista-previa` con la compilación de
   publicación. La tabla de «Las versiones internas» dice que el Worker lo despliega `web.yml`: el
   plan tiene que decir si ese primer despliegue va por `vista-previa` (así se ha hecho) o por
   `produccion`.
8. **«4G» necesita definición.** Con el 4G simulado de Lighthouse (móvil, el de serie) el LCP de
   `/` es 3,6 s; midiendo hasta que el núcleo está listo con el 4G lento aplicado por las DevTools
   (562,5 ms por petición) salen 5,3 s, y con el 4G rápido, 1,55 s. Propuesta: el criterio es el LCP
   de Lighthouse móvil y la marca `nucleo-listo` con el 4G rápido y la CPU ×4. En Cloudflare salen
   1,67 s con el rápido y 4,86 s con el lento: casi igual que en local, así que el límite lo pone la
   red simulada, no el servidor.
9. **La prueba de Safari no cabe en «1 día»:** necesita 7 días de uso de Safari entre dos visitas, y
   cada variante (sin `persist()`, con `persist()`) es un origen distinto, así que son dos alias. Las
   URL de versión se encienden dos veces (día 0 y día 8).
10. **El `manifest.webmanifest` de 6.5.7 no existe todavía.** La prueba de la pantalla de inicio usa
    uno propio, solo en `/dev/despliegue` (`/dev/s7.webmanifest`, con el icono de la app de
    escritorio). El de verdad (nombre, iconos, colores) es una tarea de la interfaz.
11. **Dependabot** necesita una entrada para `deploy/cloudflare` (npm), que tiene su propio
    `package-lock.json`, como proponía 6.11.5.
12. **`web.yml` no usa cachés** (ni la de Rust ni la de npm): `zizmor` las marca como
    envenenamiento de caché en un flujo que publica. Compila más despacio que la CI.
13. **Los flujos nuevos fijan las acciones por SHA; `ci.yml` todavía no** (usa `@v4`). Y el trabajo
    `sensibles` de 6.11.4 no existe todavía: esta PR toca `deploy/**` y `.github/workflows/*`.
14. **Las muestras de S7 van en todas las compilaciones** (`static/audio/prueba/`, 2,6 KB, y
    `static/dev/s7.webmanifest`): lo que hay en `static/` no se puede dejar fuera de la de
    publicación. Se pueden borrar cuando termine la fase desplegada de S7.
15. **El WebKit de Playwright para Windows no reproduce audio** aunque `canPlayType` diga «probably»
    para Opus y AAC: el audio de WebKit solo se puede medir en Safari.
16. **Los ejecutores de Linux de GitHub no tienen tarjeta de sonido**, y sin ninguna salida de audio
    Firefox no reproduce nada: da `MediaError` 3 «OnMediaSinkAudioError» y, con varios `<source>`,
    se quedaba «sonando» sin avisar. Falló en la CI de la PR y se reprodujo en la imagen de
    Playwright (12 de 12); en Windows no pasa. Arreglo: la CI crea una salida nula de PulseAudio
    antes de las pruebas, y la página elige la fuente con `canPlayType` y la pone en `src` para que
    el error se vea. Las pruebas de audio de la CI (también las de H1 en adelante) necesitan esa
    salida nula; y el juego debe tratar «no hay salida de sonido» como un caso normal (sin sonido,
    sin error a la vista).
17. **Las URL de versión necesitan un subdominio `workers.dev` en la cuenta**, aunque el Worker
    tenga `workers_dev: false`. Esta cuenta no lo tenía: `encender` salió bien y la dirección no
    existía. Cloudflare lo crea al abrir *Workers & Pages* en el panel por primera vez y le pone **el
    nombre del correo**, que luego sale en todas las direcciones de prueba. Se cambió a
    `revientacajas` (*Workers & Pages > Account details > Subdomain*). El plan (6.11.1) tiene que
    contarlo como paso previo y fijar el nombre. Cambiar el subdominio rompe al momento las
    direcciones del anterior; el certificado del nuevo tarda unos minutos.
18. **Cloudflare pone `X-Robots-Tag: noindex` en las URL de versión** (regla 4 de 6.11.5): no hace
    falta ponerlo en `_headers`. La prueba lo apunta; si un día no viniera, habría que añadirlo.

### Cómo probarlo en tu equipo

Las pruebas del despliegue, en local (sin *token*):

```powershell
cargo xtask wasm
cargo xtask contenido
cd deploy/cloudflare
npm ci --ignore-scripts
cd ../../app
npm ci
npm run e2e:despliegue
npm run build   # deja app/build con la compilación de publicación otra vez
```

Para mirarlo a mano: `npm run build` en `app/` y, en `deploy/cloudflare`,
`npx wrangler dev --config wrangler.jsonc`; abre <http://localhost:8787/>. Lighthouse (no está en
las dependencias; con el Chromium de Playwright):

```powershell
$env:CHROME_PATH = (node -e "console.log(require('@playwright/test').chromium.executablePath())")
npx lighthouse@13.9.1 http://localhost:8787/ --only-categories=accessibility,performance --chrome-flags="--headless=new" --view
```

---

## S11. Regresión visual y tipografía

**Rama:** `h0/s11-visual`. **Dónde se midió:** las capturas, dentro de la imagen oficial
`mcr.microsoft.com/playwright:v1.66.0-noble` (Chromium 1259, Node 26) con Docker Desktop 4.34 en el
equipo de desarrollo (Windows 11 Pro); además, una réplica del trabajo nuevo de la CI en un
contenedor limpio de la misma imagen (rustup, `gcc`, WASM compilado en Linux, `npm ci` y las
capturas). Las fuentes, con fontTools 4.69.1 y brotli 1.2.1. Las pruebas que ya había, en el equipo
con Playwright 1.66.0 en Chromium, Firefox y WebKit. La guía para tu revisión está en
[`s11-revision.md`](s11-revision.md).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Fuentes | `app/static/fuentes/` | `archivo.woff2`, `besley.woff2` y `recursive-codigo.woff2`, con el `OFL.txt` de cada familia (`OFL-*.txt`) y `LICENCIAS.md` (origen, autores y cambios) |
| Guion de las fuentes | `herramientas/fuentes/generar.py` y `requisitos.txt` | Descarga los TTF variables de `google/fonts` en un commit fijo y comprueba su SHA-256; recorta los ejes (`instancer`), los caracteres y las características (`subset`); pone el cero con barra de Recursive como glifo del `0`, y escribe los `woff2`. Crea su propio entorno virtual en `target/fuentes/` con las versiones exactas. La salida es idéntica byte a byte; con `--comprobar` falla si lo versionado no es lo que genera. Se eligió un guion de Python y no una orden de `xtask` porque fontTools no tiene equivalente en Rust |
| `@font-face` | `app/src/lib/tema/fuentes.css`, importado en `routes/+layout.svelte` | Las tres familias con los nombres de `--fuente-*`, `font-display: swap` y los rangos de peso y anchura que se guardan. Recursive declara de 420 a 600: un `font-weight: normal` se queda en 420, el peso de `t-codigo`, sin tocar ningún CSS |
| Precarga | `app/src/app.html` | `<link rel="preload">` de Archivo y Besley. Recursive no se precarga: el navegador la pide cuando algo visible la usa |
| Presupuesto | `cargo xtask fuentes` (`xtask/src/orden_fuentes.rs`) y un paso en el trabajo «Web» | Mide cada `woff2` y falla si un grupo pasa de su presupuesto, si un archivo falta o no es `woff2` o si aparece un `woff2` sin grupo. La tabla va al resumen del trabajo |
| Muestrario | `app/src/routes/dev/tipografia/` | La escala de 5.4.3 a su tamaño real, el cero frente a la O a 16 px, el código y los caracteres del español, con el conmutador de noche y día y el estado de carga de cada fuente |
| Regresión visual | `app/playwright.visual.config.ts`, `app/test/visual/capturas.spec.ts` y `referencias/` | 10 capturas versionadas: la lámina G05 en su último paso, la portada, Ajustes (Aspecto), el muestrario de tipografía y el cero a 16 px, de noche y de día, en Chromium a 1280 px y 1x. Se niega a ejecutarse fuera del contenedor |
| Cuándo llega cada fuente | `app/test/visual/fuentes.spec.ts` | La precarga está en el `<head>`; una pantalla sin código (Ajustes, Movimiento) pide solo Archivo y Besley y deja Recursive sin cargar; la portada pide las tres, cada una una vez |
| Docker en el equipo | `app/test/visual/en-contenedor.mjs`, `npm run visual:docker` | Lanza las capturas en la imagen de la versión exacta de `@playwright/test`, con `node_modules` de Linux en un volumen aparte. `--exacto` pone la tolerancia a 0 |
| CI | `.github/workflows/ci.yml`, trabajo «Regresión visual (Playwright en contenedor)» | `ubuntu-latest` con `container:` la imagen oficial. Instala `gcc` y rustup (la imagen no los trae), compila el WASM de desarrollo y pasa las capturas 10 veces seguidas, sin reintentos y con tolerancia 0. Si falla, sube las capturas y las diferencias |

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| La misma captura 10 veces seguidas da 0 píxeles de diferencia | `npm run visual:docker -- --exacto --repeat-each=10`: **130 de 130** (las 10 capturas y las 3 pruebas de carga, 10 veces cada una, 2 a la vez), con `maxDiffPixelRatio: 0` y `threshold: 0` (ni un píxel distinto, tampoco por debajo del umbral de color). Las referencias se hicieron en otro contenedor. En la réplica de la CI, con el WASM compilado en Linux en vez de en Windows: **100 de 100** | Sí |
| Archivo y Besley ≤ 90 KB en `woff2` | `archivo.woff2` 49 772 bytes (48,6 KB) + `besley.woff2` 34 980 bytes (34,2 KB) = **84 752 bytes (82,8 KB)** | Sí |
| Recursive ≤ 40 KB en `woff2` | `recursive-codigo.woff2`: **39 968 bytes (39,0 KB)**, con 992 bytes de margen. No cabe la variable de 5 ejes: ver abajo | Sí, con ejes recortados (el plan B) |
| `0` y `O` distinguibles a 16 px en Recursive | El `0` es el cero con barra (`zero.slash`, de la característica `zero`) siempre, sin activar nada en el CSS. Captura de referencia: `app/test/visual/referencias/cero-16px-noche.png` y `cero-16px-dia.png` (la prueba comprueba además que la muestra está a 16 px y en Recursive) | Sí |
| Las pruebas que ya había siguen pasando | `npm run e2e`: 191 pasan y 2 se saltan (el rendimiento de la lámina fuera de Chromium, como antes), dos veces seguidas: editor, lámina, tema, axe en noche y día, texto al 200 % a 1280 y 390 px y foco. `cargo xtask tokens --comprobar`, `npm run check` sin avisos y `medir-editor.mjs` (140,4 KB de 160) también. Ninguna dependía de la métrica de las fuentes del sistema | Sí |
| Apruebas la tipografía en pantalla | Guía en [`s11-revision.md`](s11-revision.md) | Te toca |

### Los ejes y los pesos de cada fuente

| Fuente | Se guarda | Caracteres | Peso |
|---|---|---|---|
| Archivo | Peso 400 a 700; anchura 75 a 100 (`t-hud` a 75) | Latín para el español: ASCII, Latin-1 entero, Œ œ, guiones, comillas, `…`, `€`, flechas y signo menos | 48,6 KB (la variable entera con el subconjunto «latin» de Google: 92,2 KB) |
| Besley | Peso 400 a 800 (`t-placa` es 800) | Los mismos | 34,2 KB (entera: 37,1 KB) |
| Recursive | `MONO 1`, `CRSV 0`, `slnt 0`; peso 420 a 600; `CASL` 0 a 1 (comentarios) | ASCII y lo que usa el español en comentarios y cadenas (`á é í ó ú ü ñ` en las dos cajas, `¿ ¡ « » º ª ° ·`, rayas, comillas, `…`, `€`). Lo que falte sale, letra a letra, de la siguiente fuente de `--fuente-codigo` | 39,0 KB |

Lo que se midió con Recursive por el camino (latín de Google completo y con más características):
los 5 ejes, 312,6 KB; con `MONO 1` y `CRSV 0`, 202,3 KB; sin inclinación, 111,5 KB; peso 400 a 700
con `CASL` fijo, 72,0 KB. Con los caracteres del código: una instancia estática de 420, 12,5 KB; la
informal, 13,7 KB; peso 400 a 700, 21,5 KB; `CASL` 0 a 1 con el peso fijo, 24,4 KB; y `CASL` más
peso de 420 a 600, 39,4 KB, que es la que queda (sin `kern`, que con `MONO 1` vale 0 en sus 8320
parejas). La inclinación de verdad (`slnt` −15 a 0) suma unos 12 KB.

### Lo que el plan tiene que ajustar

1. **Recursive solo cabe en 40 KB recortada.** Con `MONO 1` fijo, sin cursiva de verdad (las cadenas
   y los *lifetimes* salen en oblicua sintética), peso de 420 a 600 y un juego de caracteres propio
   del código. 5.4.3 pide además las **notas a lápiz** (`t-lapiz`: `MONO 0`, `CASL 1`, 500), que no
   están: serían otro archivo de unos 22 KB, diferido a la primera lámina con notas, y 6.12.1 no le
   da presupuesto. Si se quiere la cursiva de verdad, hay que subir Recursive a unos 52 KB.
2. **Las cursivas de Archivo y Besley no caben en los 90 KB.** Archivo cursiva (anchura 100, peso
   400 a 700) pesa unos 35 KB y Besley cursiva unos 40 KB. Hoy no se sirven y el navegador inclina
   la redonda. 5.4.2 usa la cursiva para los términos en inglés y el logo secundario la usa en
   Besley: el plan tiene que decir si son diferidas (al aparecer la primera cursiva) y con qué
   presupuesto, o si basta la oblicua.
3. **El cero distinguible ya tiene nombre (5.4.2):** `zero` da el cero con barra (`zero.slash`) y
   `ss10`, con punto (`zero.dotted`). Activarlo desde el CSS no basta: `font-variant-numeric` no se
   suma, así que el `tabular-nums` de `.cr-numero` lo quitaría justo en los números. Por eso el guion
   lo deja como glifo del `0`. Si prefieres el punto, es una línea del guion.
4. **`font-display` no estaba en el plan.** Se usa `swap` en las tres y precarga de Archivo y Besley
   en `app.html`. Al abrir sin caché se ve un instante la fuente de respaldo.
5. **«Esperar a que carguen las fuentes» no es solo `document.fonts.ready`.** Una fuente que todavía
   no se ha usado no está «cargando», así que `ready` puede resolver antes de que llegue. Las pruebas
   comprueban además que cada familia que la página usa está `loaded`.
6. **«Fecha fija» no puede ser el reloj de Playwright.** `page.clock.setFixedTime` también para
   `performance.now()`, y las transiciones de Svelte, que miden el tiempo con él, no terminan nunca.
   Las pruebas fijan `Date` y `Math.random` con un guion propio antes de cargar la página.
7. **Fallo de la lámina (S3) que han cazado las capturas.** Si se avanza en los primeros 320 ms
   después de abrir la lámina («Hasta el final», «Paso adelante» o la tecla `Fin`), `Escenario`
   lo toma por un avance durante el deslizamiento (`saltar`) y, en el Chromium de la imagen, el
   dibujo queda fuera de su recuadro: un SVG de 1280 px de ancho en `y = −100`, ampliado encima del
   título, el código y la ficha, y así se queda. Pasó en 14 de 15 intentos y nunca esperando 500 ms.
   En Windows salió en una captura de página entera. La prueba espera 400 ms antes de saltar; hay
   que arreglarlo en `Escenario.svelte` (H1) y quitar esa espera.
   **Arreglado tras H0, y la causa era otra:** no es del Chromium de la imagen. La clase `saltar` del
   dibujo se llamaba igual que la del enlace «Saltar a…» de `base.css`, que coloca lo que la lleva en
   (16, −100). Pasaba en cualquier navegador y también con dos pasos rápidos en cualquier momento.
8. **No se pueden ver la noche y el día a la vez con `color-scheme`.** Un panel con
   `color-scheme: dark` dentro de una página de día sigue con los colores de día: el `light-dark()`
   de los tokens se resuelve en `:root`, donde se declaran. Las maquetas o muestrarios que quieran los
   dos modos lado a lado necesitan `iframe` o capturas. El muestrario usa el conmutador.
9. **Tolerancias.** Con la imagen oficial y las fuentes propias no ha hecho falta ninguna: la CI
   corre con tolerancia 0 (`REVIENTACAJAS_VISUAL_EXACTO`). Las del plan (0,1 % y 1 %) quedan para
   ejecutarlo sin `--exacto`. Propuesta: mantener 0 hasta la primera falsa alarma (R24).
10. **El trabajo de la CI compila Rust dentro del contenedor** (la imagen no trae Rust ni `gcc`).
    Si tarda demasiado, el trabajo «Web» podría pasarle el WASM como artefacto; no se ha hecho para
    no tocar ese trabajo. La regla de 7.6.5 de actualizar referencias solo con la etiqueta
    `actualizar-capturas` tampoco está: hoy se actualizan a mano con `--update-snapshots`.
11. **Los TTF de origen no se versionan.** El guion los descarga por SHA-256 a
    `target/fuentes/origen/`. 5.16 pide copiarlos a `arte/fuentes/` para los renders de Blender
    (Besley en placas y dial): eso queda para quien haga los renders (S6), con el mismo commit.
12. **Quedan dos textos de S8 desfasados**, que este *spike* no podía tocar: la nota del grupo de
    tipografía de `tokens.toml` («Las fuentes llegan en S11; mientras, las de respaldo») y el aviso
    de `s8-revision.md` de que las fuentes no se cargan.

### Cómo probarlo en tu equipo

Las fuentes y su presupuesto:

```powershell
python herramientas/fuentes/generar.py --comprobar
cargo xtask fuentes
```

Las capturas, con Docker Desktop abierto (la primera vez descarga la imagen, unos 3,7 GB):

```powershell
cargo xtask wasm --desarrollo
cd app
npm ci
npm run visual:docker -- --exacto --repeat-each=10
```

Las pruebas que ya había:

```powershell
cargo xtask tokens --comprobar
cd app
npm run check
npm run e2e
```

Para mirarlo tú, sigue [`s11-revision.md`](s11-revision.md).

---

## S6. Arte y apertura

**Rama:** `h0/s6-arte`. **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro, portátil con
i7-13620H y RTX 4060), con Blender 5.2.3 LTS (EEVEE), Python 3.15.1 con Pillow 13.0.0 (libavif
1.4.2), Node 24.22.1 y Playwright 1.66.0 (Chromium 160, Firefox 162 y WebKit 27.2). **WebKit de
Playwright no es Safari**: es el puerto de WebKit para Windows, sin tarjeta gráfica y sin AVIF.
**El móvil medio no se ha medido**: la aproximación es Chromium con la CPU frenada 4 veces, que
además frena poco esta medida (ver abajo). La guía para tu revisión está en
[`s6-revision.md`](s6-revision.md).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Biblioteca `herrumbre` | `arte/scripts/herrumbre/` | Módulos de Python para Blender: `tokens` (lee `app/src/lib/tema/tokens.toml` con `tomllib`, el mismo que usa `cargo xtask tokens`), `materiales` (los 13 de 5.10.4; los colores base salen de los tokens `esmalte`, `placa`, `pan-de-oro`, `marfil-esfera`, `tinta-esfera` y `granate`), `luces` (montajes de 5.10.5 y lo que cambia con cada modo), `camaras`, `contorno` (Line Art), `biblioteca`, `escena`, `anclajes`, `curva` y `acciones` |
| Biblioteca de materiales y luces | `arte/blender/biblioteca/herrumbre.blend` (105 KB), la hace `arte/scripts/construir_biblioteca.py` | Materiales, colecciones `luz_noche` y `luz_dia` y mundos `mundo_noche` y `mundo_dia` (HDRI `studio.exr` teñido). Vista AgX «Medium High Contrast» en todos los renders |
| La caja fuerte | `arte/blender/cajas/caja_fuerte.blend` (323 KB), la hace `arte/scripts/construir_caja_fuerte.py` | El modelo de la prueba previa, por guion, con las colecciones de 5.10.3 (`caja/puerta/dial/dial_detalle` sin contorno) y la biblioteca **enlazada** con ruta relativa (no copiada). Vacíos `ancla_dial`, `ancla_manivela` y `ancla_placa` con su radio |
| Receta | `arte/recetas/caja-fuerte.toml` | La de 5.10.9: capa frontal sin dial (64 muestras) y apertura de 24 fotogramas a 30 fps (48 muestras), en noche y día, a 960 × 1200, con transparencia, exposición por modo, anclajes y zona de control de color |
| Render por lotes | `arte/scripts/render_lote.py` | Abre el `.blend`, aplica cada modo (excluye la otra colección de luces, cambia mundo, fondo, opacidad del contorno y luz de dentro) y escribe PNG de 16 bits en `arte/.maestros/caja-fuerte/` (en `.gitignore`), `anclajes.json` y `registro.jsonl`. La apertura usa la `cubic-bezier(0.5, 0, 0.1, 1)` **exacta** del CSS (pendiente 11 de la sección de arte) |
| Anclajes | `arte/.maestros/caja-fuerte/anclajes.json`, copiados al manifiesto | Proyección con `world_to_camera_view`: dial en (527,2; 478,7) con radio 126,7 px a 2x, **los mismos números que la prueba previa**; manivela en (641,8; 734,8), radio 99,1; placa en (527,2; 313,5), radio 121,3. El fotograma 01 da el mismo anclaje del dial |
| Conversión | `arte/scripts/convertir.py` y `arte/scripts/medir_color.py` | AVIF y WebP a 2x y 1x (Lanczos) con la huella SHA-256 en el nombre (5.10.10), `manifiesto.json` con archivos, pesos y anclajes, comprobación del presupuesto y de las zonas de control (ΔE 2000). Falla si algo se pasa. Salida en `app/static/arte/caja-fuerte/` (201 archivos, 4,4 MB entre los dos modos, las dos escalas y los dos formatos) |
| Dial en SVG | `arte/scripts/generar_svg.py` → `arte/svg/generados/dial.svg` y `app/src/lib/caja/dial.svg` | El de la prueba 2D, con los colores de los tokens y la geometría del dial 3D (cero arriba, numeración antihoraria, 100 marcas). 5977 bytes; 1,7 KB con brotli |
| Todo de una vez | `arte/scripts/rehacer.py` | Biblioteca, caja, render, conversión y SVG, en orden: **2 min 26 s** |
| Reproductor | `app/src/lib/caja/apertura.ts` y `app/src/lib/caja/Apertura.svelte` | Donde dice 5.7.4 (`caja/`, no `boveda/`, K73). Al montarse descarga los 24 fotogramas a la vez y los descodifica con `createImageBitmap` en cuanto llega cada uno; prueba AVIF y, si el navegador no puede, WebP. Escala por la regla de 5.7.4 (2x con densidad ≥ 1,5 y 4 GB o más). Capas de 5.9: capa frontal del modo que se ve (`<picture>` AVIF y WebP), dial SVG en su anclaje con un tinte de luz por modo, `<canvas>` y luz de dentro (degradado en modo `screen`, un único fundido). Reloj de la página (el del audio llegará con el sonido). Salta con clic, Espacio, Intro, Escape o cualquier tecla (K59); el foco pasa a «Saltar la animación» y después a «Volver a cerrar». «Reducidas»: fundido de 200 ms al estado abierto; «Mínimas»: el estado abierto sin más (sigue a `prefers-reduced-motion` a través de los ajustes). Libera los `ImageBitmap` al terminar. Versión corta (fotogramas 1 a 5) |
| Página de revisión | `app/src/routes/dev/apertura/` | Como `/dev/tema` y `/dev/lamina`: solo en desarrollo. Conmutador de noche y día, movimiento, versión, escala, formato y una casilla para cambiar el dial SVG por el fotograma 01 y compararlos. Enseña las medidas de ese navegador y la tabla de pesos |
| Pruebas | `app/test/e2e/apertura.spec.ts` (11 por navegador) | Las recoge `npm run e2e`: la suite entera, con ellas, da 220 pasadas y 6 saltadas (las de un solo navegador). `npm run check` sin avisos |

**Threlte y `.glb` (opcional en 6.13): no probado.** La fase 2 se queda con imágenes.

### Criterios medidos

Pesos en KB de 1024 bytes, transferidos, a 2x y en AVIF salvo donde se dice. Tiempos con la prueba
sola (`npx playwright test test/e2e/apertura --workers=1`), servidos por `vite preview` en el mismo
equipo (sin red de verdad).

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| Capa frontal ≤ 25 KB | Noche **19,3 KB**, día **18,7 KB** (a 1x: 9,2 y 9,1 KB; WebP a 2x: 25,9 y 25,7 KB) | Sí |
| Apertura ≤ 500 KB a 2x | Noche **458,2 KB**, día **455,5 KB** (a 1x: 216,1 y 207,1 KB). Con los ajustes de la prueba previa (`speed` 6) pasaban: 506 y 523 KB; ver «ajustar», punto 3. El WebP de respaldo pesa 775 y 874 KB | Sí, en AVIF |
| Arte de una parada ≤ 300 KB | De esta parada solo existe la caja: capa frontal + dial = **21,0 KB** (19,3 + 1,7). Los fondos y retratos de una parada aún no existen | Sí (lo que hay) |
| Dial ≤ 4 KB (ART-U05) | **1,7 KB** con brotli | Sí |
| Descodificada antes de 1300 ms | Los 24 a 2x, descargados y descodificados, desde que la caja empieza a prepararlos: Chromium **78 a 125 ms**, Firefox **177 a 307 ms**, WebKit para Windows (WebP) **546 a 886 ms**. Chromium con la CPU frenada 4×: **131 a 345 ms** a 2x y **71 a 193 ms** a 1x. Memoria: 24 × 4,4 MiB = 105 MiB a 2x (presupuesto: 150) | Sí |
| Apertura fluida | Fotogramas saltados de 24: Chromium **0** (peor hueco entre fotogramas de pantalla 18 a 27 ms), Firefox **0** (8 a 16 ms), Chromium con la CPU frenada 4× **0** (18 a 40 ms). WebKit para Windows: **0 a 7** (huecos de 30 a 77 ms, ver abajo) | Sí en Chromium y Firefox; WebKit para Windows no, sin que diga nada de Safari |
| Sin violaciones de axe | WCAG 2.2 A y AA y buenas prácticas, con la caja cerrada y abierta, de noche y de día, en los 3 motores: **0** | Sí |
| Noche y día, AgX | Los dos modos con la vista AgX y los colores de los tokens. Zona de control de la receta: ΔE00 **0,0** (ver punto 2 de «ajustar») | Sí |
| (Opcional) Threlte ≥ 50 fps con ≤ 250 KB | No probado | — |
| **Apruebas el aspecto en pantalla, noche y día** | Pendiente: [`s6-revision.md`](s6-revision.md) | Pendiente |

Además, en los tres motores: «Reducidas» y «Mínimas» (también con `prefers-reduced-motion`), Escape
salta y deja la caja abierta, la versión corta pinta 5 fotogramas, el cambio de modo trae la capa y
los fotogramas del otro modo, y el dial SVG cae en el anclaje a menos de medio píxel.

**Tiempos de render** (RTX 4060, EEVEE): capa frontal 4,7 a 5,8 s la primera (compila los
sombreadores) y 1,1 s la del otro modo; apertura de 24 fotogramas, 31 s de noche y 25 s de día (1,0
a 1,9 s por fotograma). La conversión tarda 65 s.

**Lo que se vio al medir:**

- **El WebKit de Playwright para Windows no descodifica AVIF** (ni en `<img>`): la apertura llega
  ahí con el WebP de respaldo, y la prueba lo comprueba. Safari descodifica AVIF desde la versión 16
  [sin verificar aquí]: sigue pendiente el Safari de verdad (pendiente 7, en S7).
- **WebKit para Windows compone sin tarjeta gráfica** y con el perfil «Desktop Safari» (densidad 2):
  con la luz de dentro encima del lienzo baja a unos 30 fps y se salta de 0 a 7 fotogramas según la
  carga del equipo. Sin la luz, va a 15-16 ms por fotograma. La prueba ahí solo exige que se vea al
  menos la mitad y apunta la medida.
- **El primer dibujo del lienzo paraba Chromium 1,26 s** (22 fotogramas saltados) la primera vez:
  crear el contexto y subir la imagen. Se arregla pintando el fotograma 01 en cuanto están listos (el
  lienzo sigue oculto). Y la luz de dentro se pintaba por primera vez en mitad de la apertura (un
  fotograma perdido): va en su propia capa desde el principio (`will-change: opacity`).
- **Con varias pruebas a la vez** (`npm run e2e`, 3 navegadores en paralelo y otro agente
  compilando) se llegaron a saltar 13 fotogramas en Firefox y a tardar 1552 ms en descodificar. Por
  eso los umbrales del criterio solo se exigen con la prueba sola; en paralelo la prueba caza un
  desastre (4 s y que la puerta se mueva), como la del rendimiento de la lámina.
- **Frenar la CPU 4× apenas frena esto**: `createImageBitmap` descodifica fuera del hilo principal,
  que es el único que frena el protocolo de DevTools. No sustituye a un móvil (pendiente 8).
- **EEVEE no da los mismos bytes dos veces**: al volver a renderizar cambian las huellas de los 199
  archivos (4,4 MB nuevos en Git), aunque a simple vista sea igual.

### Lo que el plan tiene que ajustar

1. **5.10.9, la receta de ejemplo:** el nombre `comun_caja-fuerte_frontal` no sigue la regla de
   5.10.10 (`<ámbito>_<recurso>[-<variante>]_...`): es `comun_caja-fuerte-frontal`. Y conviene decir
   que con `transparente = true` la colección `escenario` se excluye sola.
2. **5.10.8 y 5.10.9, la zona de control:** el ejemplo mide la zona `[445, 415, 470, 425]` (el panel
   de la puerta, que mira a la cámara, dentro del hueco del dial) contra los objetivos de «la cara
   lateral en sombra» (`#2A5349` y `#1C3121`), que en la vista frontal no se ve. Falla con ΔE00 9,3
   y 19,6, **también con la caja de la prueba previa, con los mismos píxeles**. La receta usa los
   colores medidos (`#3F5739` y `#3A6C5E`) como vigía de que el aspecto no cambie; la tabla de 5.10.8
   tiene que decir qué zona mide cada objetivo.
3. **5.10.10, secuencias:** AVIF de calidad 55 con `speed = 4`, no 6: la misma calidad pesa un 13 %
   menos. Con `speed` 6 la apertura con la curva exacta **no cabía** (506 y 523 KB). Cuesta unos 40 s
   más por modo al convertir. Y cambiar «medido: 493 KB» por 458 y 456 KB.
4. **5.7.4 y P13, la versión corta:** con la curva exacta la puerta va muy despacio al principio: en
   el fotograma 5 ha girado unos 6,6° (progreso 0,063); en el 9, 52°. «Los fotogramas 1 a 5» apenas
   entreabren la caja. Propuesta: la corta con los fotogramas 1 a 9 (unos 270 ms) o una secuencia
   propia; lo decides al revisarla.
5. **5.7.4 y 6.12.3, el reproductor:** añadir al esquema de `apertura.ts` que, al tener los
   fotogramas, se pinta el 01 una vez en el lienzo oculto (calentarlo), y que la luz de sodio va en
   su capa (`will-change: opacity`). Y que los fotogramas se piden todos a la vez y cada uno se
   descodifica al llegar (en serie, uno detrás de otro, sumaría las esperas de la red).
6. **5.7.4, el respaldo WebP sí hace falta** (WebKit para Windows no tiene AVIF), pero a 2x pesa
   775 y 874 KB: por encima de los 500 KB. Decir que el presupuesto se mide en AVIF, o servir el WebP
   solo a 1x (344 y 351 KB).
7. **5.10.1 y 5.10.9, nombres con huella y renders que no se repiten al byte:** cada vuelta de
   render cambia las 199 huellas. `cargo xtask arte render` tiene que saltar lo que no ha cambiado
   (ya lo dice) y, además, `convertir` no debería volver a escribir lo que viene de un maestro sin
   cambios; si no, cada ajuste de una receta mete 4,4 MB nuevos en Git.
8. **5.10.3, biblioteca enlazada:** dos cosas de la API. Al guardar una caja, Blender no conserva lo
   enlazado que nadie usa (el mundo y el fondo del otro modo): el guion vuelve a enlazarlos al
   renderizar. Y lo enlazado no se puede modificar, así que los montajes de luz se encienden y
   apagan excluyendo su colección de la capa de vista (`LayerCollection.exclude`), no con
   `hide_render`.
9. **5.10.4, tinta:** la tabla dice `#13281F`; el token de las marcas del dial es `tinta-esfera`
   (`#16332C`), y es el que usa el guion. El contorno sí es `#13281F` (`texto` de día). Citar los
   tokens en la tabla en vez de los hex.
10. **P13, la luz de día:** el plan solo dice «más neutra». El guion usa 3400 K y 45 W (de noche,
    2200 K y 55 W); lo apruebas o lo cambias al revisar.
11. **5.9, el dial SVG frente al fotograma 01:** casan en posición y tamaño al píxel, pero no en
    tono: la esfera del render sale casi blanca y sus números más finos que los del SVG, y el pomo
    3D es latón pulido oscuro. Según lo que digas al revisarlo, bajar la exposición del marfil en
    Blender o aclarar `--dial-esfera`.
12. **6.13, la fila de S6:** el móvil medio no se puede aproximar con la CPU frenada (punto de
    arriba): queda solo como pendiente 8. Threlte, sin probar: la fase 2 se queda con imágenes.
13. **5.10.1, Git LFS:** no hace falta todavía (105 y 323 KB los dos `.blend`). Si un `.blend` pasa
    de unos 5 MB, entonces.

---

## S10. Taller ampliado

**Rama:** `h0/s10-taller`. **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro, Rust
1.100.0, con Build Tools) con `cargo test -p taller`, y en **Windows Sandbox**: Windows 11 Enterprise
10.0.26100 recién creado, sin Rust, sin Build Tools y sin Visual Studio (`link.exe` y `cl.exe`
ausentes), tras `rustup-init -y` (rustc 1.100.1) y `rustup target add wasm32-wasip1`. El resultado
tal cual está en [`s10-sandbox-informe.txt`](s10-sandbox-informe.txt). El guion para repetirlo está
en `herramientas/sandbox/` (`prueba-s10.ps1` y su plantilla).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| (a) Arnés propio | `crates/taller/src/propias.rs` | Lee con `syn` 3.0.10 las funciones `#[test]` (en la raíz y en módulos con cuerpo, como `#[cfg(test)] mod tests`), su `#[should_panic]`, `#[should_panic(expected = "...")]` o `#[should_panic = "..."]` y su `#[ignore]`. Borra esos atributos **con espacios** (ninguna línea ni columna se mueve), añade antes de la llave que cierra cada módulo una función puente `pub(crate) fn __arnes_prueba_N()` en la misma línea, renombra el `main` del jugador a `_ain` (mismo largo) y pone detrás un `main` que elige la prueba por número. Compila con `--cfg test` (no `--test`) y ejecuta cada prueba en su instancia. Resultados: `Pasa`, `Ignorada`, `Panico`, `PanicoConOtroMensaje`, `SinPanico`, `DevolvioError` (pruebas que devuelven `Result`) y `Cortada` (tiempo, pila, memoria, salida), cada uno con su explicación en español y el texto que daría `cargo test` |
| (b) Capacidades | `ejecutar.rs`: `Capacidades` y `Ejecutor::ejecutar_programa_con` | La forma del `[escribir.capacidades]` de 6.10.8 (`archivos` y `entorno`). Por ejecución, una carpeta temporal **nueva** con solo esos archivos, abierta en WASI como `.` con `FsPerms::ReadOnly`, y solo esas variables. Rechaza nombres con `/`, `\`, `:` o `..` |
| (c) Tu cerradura | `cerradura.rs`: `jugar_atraco` | Manda los turnos (`<secreto> <intento>`, una línea cada uno) por la entrada estándar del módulo WASM, lee una respuesta por línea y la compara con la cerradura del Jefe (una función que pasa el juego). Devuelve las respuestas, la primera discrepancia (la alarma) y cómo terminó el programa. Sin procesos externos (K43) |
| (d) Módulo `azar` | `azar.rs`: `MODULO_AZAR` y `copia_con_azar` | La copia de la etapa cambia `rand::` por `azar::` (por `crate::azar::` dentro de un `mod x { }`) y añade el módulo **al final**: ninguna línea de la etapa se mueve. *Xorshift* de 64 bits con `rng()`, `Rng::random_range` (para `a..=b` de `u32` y `0..n` de `usize`) y `seq::SliceRandom::shuffle`. La semilla es el primer argumento (el número de prueba) |
| (e) Varios archivos | `compilar.rs`: `Archivo`, `Opciones` y `compilar_archivos`; `prefiltro::revisar_archivos` | Escribe `src/*.rs` en la carpeta temporal. Con `src/lib.rs`, dos invocaciones de `rustc`: `--crate-type lib` (deja `libgolpe.rlib`) y el binario con `--extern golpe=libgolpe.rlib`, con el tope de 20 s compartido. El prefiltro admite `mod banda;` solo si `src/banda.rs` es del reto, cuenta los 16 KB y las 400 líneas entre todos y admite hasta 6 archivos. `Diagnostico` trae ahora `archivo` |
| Pruebas | `crates/taller/tests/criterios_s10.rs` y `tests/casos_s10/` | 10 pruebas (más 5 unitarias en `propias`, `prefiltro` y `azar`). Corren en los trabajos «Rust» y «Taller en Windows» de la CI, que ya pasan `cargo test -p taller` |
| Sandbox | `crates/taller/examples/prueba_sandbox_s10.rs` | Pasa los mismos programas que las pruebas (los de `tests/casos_s10/`) y escribe «CUMPLE» o «NO CUMPLE» por criterio |

La diferencia de la copia de la etapa 05 con la original es esta (más el módulo, al final):

```diff
-use rand::Rng; // Para `random_range`.
-use rand::seq::SliceRandom; // Para `shuffle` (barajar).
+use azar::Rng; // Para `random_range`.
+use azar::seq::SliceRandom; // Para `shuffle` (barajar).
-            let botin = rand::rng().random_range(120..=200);
+            let botin = azar::rng().random_range(120..=200);
-    todos.shuffle(&mut rand::rng());
+    todos.shuffle(&mut azar::rng());
-//  4. `let mut intentos_restantes = rand::rng().random_range(5..=9);`.
+//  4. `let mut intentos_restantes = azar::rng().random_range(5..=9);`.
```

### Criterios medidos

| Criterio (tabla 6.13) | Equipo de desarrollo | Windows Sandbox limpio | ¿Cumple? |
|---|---|---|---|
| Todo funciona en Windows Sandbox sin Build Tools | `cargo test -p taller`: 30 pruebas en verde | 9 de 9 criterios «CUMPLE», en 13,7 s tras instalar Rust | Sí |
| **El arnés propio distingue pánico esperado, pánico con otro mensaje y ausencia de pánico** | `Pasa`, `PanicoConOtroMensaje { mensaje: "la caja está llena", esperado: "vacía", linea: Some(3) }` y `SinPanico`. También: `should_panic` sin texto, `assert_eq!` que falla (con su línea, 48, sin mover), `Err(...)`, `#[ignore]`, bucle sin fin cortado a 1,8 s y la prueba siguiente, que pasa. Compila en 1,9 s | Igual (compila en 5,2 s la primera vez) | Sí |
| Abrir `C:\Windows\win.ini` desde el programa da error de permiso | `Operation not permitted (os error 63)`, `PermissionDenied`. Igual con `C:/Windows/win.ini`, `/C:/Windows/win.ini` y `../secreto.txt` | Igual (y `win.ini` existe) | Sí |
| La fase 5 lee su archivo y su variable, y nada más | «El chivato» lee `radio-policia.txt` e `IGNORAR_MAYUSCULAS`; `env::vars().count()` = 1. Escribir, añadir, borrar y crear carpeta: `os error 63` | Igual | Sí |
| La etapa 05 con el módulo `azar` compila y se juega | Compila en 0,3 s. Con la semilla 3 el código es 3465; se abre a la primera con 159 monedas, y dos partidas con la misma semilla escriben lo mismo. Las semillas 0 a 5 dan 6 códigos distintos | Igual (compila en 0,6 s; mismo código y botín) | Sí |
| El texto exacto del error de archivo queda anotado | Ver «Los textos exactos» | Igual | Sí |
| Tu cerradura por tuberías (fase 6) | La buena: sin alarma. El impostor (solo mira a su izquierda): alarma en el turno 1, `4072 1234`, «...~» frente a «.~.~». Una que entra en pánico en el turno 3: alarma en el 3 | Igual | Sí |
| Varios archivos y biblioteca más binario | Tres archivos: 0,35 s. `mod otro;` rechazado por el prefiltro. Un error en `banda.rs` llega con `archivo = "src/banda.rs"` y su línea. Biblioteca + binario: 0,43 s, y con otro nombre (`banco`) | Tres archivos 0,5 s; biblioteca + binario 0,6 s | Sí |
| El programa del instalador sigue ≤ 25 MB (instalador ≤ 60 MB) | `escritorio.exe` de publicación: **21,6 MB** (22 616 576 bytes; S2: 21,3). Instalador NSIS: **4,9 MB**. Ojo: la app todavía no llama al arnés propio, así que `syn` no está dentro; medido aparte, enlazarlo suma **unos 2,1 MB** → unos 23,7 MB | | Sí, con poco margen |

**Plan B** (encargos T14 a la 1.1 y fases 5 y 6 en montaje): no hace falta.

### Los textos exactos

Dentro del taller (`wasm32-wasip1` en wasmtime 48), iguales en el equipo de desarrollo y en el Sandbox:

```text
Archivo que no existe, con fs::read_to_string o File::open:
  {error}    No such file or directory (os error 44)
  {error:?}  Os { code: 44, kind: NotFound, message: "No such file or directory" }
  .unwrap()  called `Result::unwrap()` on an `Err` value: Os { code: 44, kind: NotFound, message: "No such file or directory" }

Fuera de la carpeta (C:\Windows\win.ini, ../secreto.txt) o escribir dentro de ella:
  Operation not permitted (os error 63)                         kind: PermissionDenied
Una ruta absoluta de estilo Unix (/etc/passwd):
  No such file or directory (os error 44)
En un reto sin capacidades, cualquier archivo (incluido radio-policia.txt):
  No such file or directory (os error 44)
```

Los de `cargo test` (Rust 1.100.0 en Windows, comprobados con un proyecto nativo), que el arnés
reproduce con `src/main.rs`:

```text
panic did not contain expected string
      panic message: "la caja está llena"
 expected substring: "vacía"

test did not panic as expected at src\lib.rs:10:8      (la línea y la columna del nombre de la prueba)

Error: "mal"                                          (una prueba que devuelve Err)
```

### Lo que el plan tiene que ajustar

1. **2.8, «Un momento pedagógico de la fase 5»:** quitar «[sin verificar, spike S10]» y «se espera
   algo como». El texto es exactamente `No such file or directory (os error 44)`. Vale la pena
   añadir que salir de la carpeta da `Operation not permitted (os error 63)`, no «no existe».
2. **6.10.4, el arnés propio.** Añadir cómo se hace sin mover líneas: atributos borrados con
   espacios, funciones puente antes de la llave de cada módulo, `main` del jugador renombrado a
   `_ain`, compilación con `--cfg test` (no `--test`, que trae libtest). Y los textos exactos de
   arriba: desde hace poco, libtest añade **dónde** está la prueba que no entró en pánico
   (`test did not panic as expected at src\lib.rs:10:8`). Límites de esta versión: no busca pruebas
   en archivos aparte (`mod tests;`) ni dentro de funciones, y una prueba que llame a `main()` no
   compila (se llama `_ain`).
3. **6.3.1, `syn` 3.0.10:** existe. Hace falta `features = ["full", "parsing"]` sin las de por
   defecto y `proc-macro2` con `span-locations` para tener bytes, líneas y columnas. Después de
   leer, hay que llamar a `proc_macro2::extra::invalidate_current_thread_spans()`, porque si no
   guarda una copia de cada código leído mientras la app esté abierta.
4. **K71 y el peso:** `syn` con `full` suma unos 2,1 MB al programa: unos 23,7 MB de 25. Si otro
   paquete aprieta, buscar las `#[test]` con las fichas de `rustc_lexer` (ya es dependencia) en lugar
   de con `syn` ahorraría esos 2 MB.
5. **6.10.5, las etapas con `rand` (K82, U12 opción A): sí se puede.** Las diez etapas con `rand`
   (05 a 14) compilan con su copia en el taller, en 0,3 s cada una. Pero:
   - El módulo `azar` tiene **unas 55 líneas**, no 20: dos formas de rango (`a..=b` y `0..n`) y los
     *traits* `Rng` y `seq::SliceRandom`, para que las líneas `use` sigan iguales.
   - Dentro de un módulo (etapa 09) hay que escribir `crate::azar::`.
   - **Las etapas 09 a 14 pasan del límite**: de 17 a 21 KB y de 510 a 626 líneas, sobre todo por
     los comentarios. Para T14 hace falta otra regla: contar sin comentarios, subir el límite para
     el código que viene del juego o recortar los bloques «RETOS» y «PISTAS» de la copia.
6. **6.10.8, capacidades:** en wasmtime-wasi 48 es
   `preopened_dir(carpeta, ".", FsPerms::ReadOnly)` (no hay `DirPerms` ni `FilePerms`). La carpeta
   se crea y se borra en cada ejecución.
7. **2.8 y K43, la fase 6:** el protocolo no guarda estado (cada línea trae el secreto), así que
   basta **una instancia por atraco con todos los turnos de una vez**. Si el atraco tiene que ser
   turno a turno (el jugador decide el siguiente intento al ver la respuesta), hay dos opciones:
   volver a ejecutar con los turnos acumulados, que es barato y vale porque no hay estado, o una
   entrada en *streaming*, que obliga a cambiar el tope de 1,8 s de reloj por uno de CPU, porque el
   programa espera mientras el jugador piensa.
8. **6.10.5, varios archivos:** el tope de 20 s cuenta para las dos invocaciones juntas. La
   biblioteca se llama `golpe`, como el binario (Cargo hace lo mismo con un paquete que tiene los
   dos). Un reto que quiera otro nombre (`use banco::...`) tiene que declararlo: falta un campo en
   `[[archivo]]` (K82). En Windows, el texto de `rustc` dice `--> src\banda.rs:6:27`, con barra
   invertida, para los módulos. El campo `archivo` va normalizado; el Escribano debe normalizar
   también el texto.
9. **Comandos de Tauri que faltan (6.10.3),** sin añadir porque `escritorio/` es de S9:
   `probar_pruebas_propias` (La Maqueta, PF2, J15), un `probar_programa` con `Capacidades` y
   archivos (PF5) y `jugar_atraco` (PF6). También `probar_reto` con `[[archivo]]`, y el tipo
   TypeScript de `Diagnostico` necesita `archivo` (`app/src/lib/taller.ts`).
10. **Las plantillas `.wsb` no pueden llevar `--` en el comentario.** Un comentario de XML no lo
    admite, y Windows Sandbox no arrancaba, sin dar ningún error. La de S2 tenía `--release`: se ha
    corregido, y las órdenes para compilar están ahora en la cabecera de cada ejemplo. Además, los
    `.ps1` necesitan BOM para que PowerShell 5.1 escriba bien las tildes (`prueba-s10.ps1` ya lo
    lleva).

### Cómo probarlo en tu equipo

```powershell
cargo test -p taller --test criterios_s10 -- --nocapture
```

En Windows Sandbox: sigue la cabecera de `herramientas/sandbox/prueba-s10.wsb.plantilla`. El
ejecutable se compila así:

```powershell
$env:RUSTFLAGS="-C target-feature=+crt-static"
cargo build --release -p taller --example prueba_sandbox_s10 --target x86_64-pc-windows-msvc
```

---

## S9. Pruebas del escritorio de extremo a extremo

**Rama:** `h0/s9-escritorio`. **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro, Rust
1.100.0, Node 24.22.1, Tauri 2.13.1 y WebView2 159.0.4402.72), con Playwright 1.66.0 conectado a la
app por CDP. El trabajo nuevo de la CI está escrito, pero todavía no se ha visto en `windows-latest`.
El plan B, por si las pruebas automáticas dejan de servir, es [`s9-humo-manual.md`](s9-humo-manual.md).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Ventana creada en el código | `escritorio/tauri.conf.json` (`"create": false`) y `escritorio/src/main.rs` | La ventana se crea en `setup` con la misma configuración, para poder engancharle `on_navigation`, `on_new_window` y, en depuración, el puerto |
| Navegación | `escritorio/src/navegacion.rs` | `on_navigation` solo deja cargar el origen de la app (`http(s)://tauri.localhost`, o `tauri://localhost`) y, con `tauri dev`, el `devUrl`. `on_new_window` deniega siempre. Lo bloqueado queda en la salida de errores. 3 pruebas unitarias con 19 direcciones (subdominios parecidos, otro puerto, `file:`, `javascript:`, `data:`...) |
| Puerto de depuración | `escritorio/src/depuracion.rs` y la *feature* `depuracion-remota` | Solo existe con `debug_assertions` (`tauri dev`) o con la *feature*, y solo abre el puerto si se pide con `REVIENTACAJAS_PUERTO_CDP`. Repite los argumentos que wry pone por defecto, porque los suyos se sustituyen, no se suman |
| La publicación borra `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` | `escritorio/src/main.rs` | La primera línea de `main`, solo en publicación. Ver «Lo que el plan tiene que ajustar», punto 1 |
| Enlaces externos | `tauri-plugin-opener` 2.7.3, `@tauri-apps/plugin-opener` 2.7.3 y `capabilities/predeterminada.json` | Solo `opener:allow-open-url` (nunca `opener:default`) con 5 direcciones: `doc.rust-lang.org`, `book.rustlang-es.org`, `play.rust-lang.org`, `github.com/JoseloArdiles/revientacajas` y `rustup.rs` |
| Interceptar los clics | `app/src/lib/plataforma.ts` y `app/src/routes/+layout.svelte` | En el escritorio, un clic (o un clic con la rueda) en un enlace a otro origen se cancela y va a `openUrl` con la dirección normalizada. En la web no hace nada. 3 pruebas unitarias en `app/test/unidad/plataforma.spec.ts` |
| Enlaces del Libro | Portada («El Libro») y `/taller` (capítulo 3.3 y rustup.rs) | Los que usan las pruebas y la lista manual |
| Recordatorio de U17 | `escritorio/src/recordatorio.rs` y la *feature* `recordatorio` | `tauri-plugin-notification` 2.8.1 y un comando `probar_recordatorio` que lanza el aviso **desde Rust**: la ventana no tiene ningún permiso `notification:*`. La publicación no lo lleva |
| Pruebas de extremo a extremo | `app/test/escritorio/` y `app/playwright.escritorio.config.ts` | Cada prueba arranca su propio `escritorio.exe` con un puerto libre, conecta Playwright por CDP y cierra el árbol de procesos al acabar. Sin reintentos y con trazas, captura y salida de la app si falla. `npm run e2e:escritorio` |
| Comprobación del puerto | `app/scripts/comprobar-puerto-publicacion.mjs` | Arranca un ejecutable con las dos variables que piden el puerto y mira tres cosas: si algo responde al protocolo de DevTools, si algún proceso de WebView2 lleva `--remote-debugging-port` y si la app o sus procesos escuchan en algún puerto TCP. Con `--debe-abrir` es el control: el ejecutable de pruebas tiene que dar positivo en las tres |
| Compilar la web una sola vez | `escritorio/tauri.sin-web.conf.json` | Quita el `beforeBuildCommand` para que `tauri build` use `app/build` tal como está |
| CI | `.github/workflows/ci.yml` | Trabajo nuevo «Escritorio (pruebas de humo en Windows)» en `windows-latest`: formato, la web una vez, la app de publicación (`--no-bundle`), las pruebas unitarias, la app de pruebas, la comprobación del puerto y su control, las pruebas de humo con `--repeat-each=5` y, una vez, las que abren el navegador y lanzan el aviso. Sube las trazas si falla |

**¿Por qué Playwright por CDP y no `tauri-driver`?** `tauri-driver` habla WebDriver y en Windows
necesita un `msedgedriver.exe` de la misma versión que el WebView2 instalado. WebView2 se actualiza
solo, así que en `windows-latest` se rompería cada pocas semanas, además de añadir otra pila de
pruebas (WebdriverIO o Selenium). CDP viene dentro de WebView2, Playwright ya está en el proyecto
con su `expect`, sus trazas y `page.route`, y S4 ya lo había usado. El coste es el puerto, que se
resuelve con la *feature* y con la comprobación de la publicación.

**Cómo se prueba el enlace sin abrir el navegador en cada pasada.** El objeto
`__TAURI_INTERNALS__.invoke` no se puede sustituir (Tauri lo define como no modificable), pero la
IPC de Tauri en Windows es un `fetch` a `http://ipc.localhost/plugin%3Aopener%7Copen_url`, y
Playwright lo puede interceptar con `page.route`. La prueba responde «bien» sin llamar al *backend*
y apunta la dirección pedida. Antes de pulsar el enlace hace una sonda con `https://example.com/`:
si la intercepción fallara, esa llamada llegaría al *backend*, que la rechaza, y la prueba se pararía
sin abrir nada.

### Las pruebas

| Prueba | Qué comprueba |
|---|---|
| Arranca | El reto «Dos pases de obra sobre el mismo plano», la placa «núcleo 0.0.1 · escritorio», la marca `nucleo-listo` y el aviso `nucleo_listo` en la salida del *backend* (de **394 a 428 ms** desde que arranca el proceso, en 10 arranques) |
| Carga una partida | No hay guardado todavía: carga la partida inicial, responde «No compila», ve «¡Clac! Rueda alineada» con E0499, pasa a «Rueda 2 de 2 · alineadas: 1» |
| Taller | Va a `/taller` por el enlace (sin salir del origen), escribe `saludo`, pulsa «Compilar y probar» y espera «✓ Saluda a Reme: Pasa» y «✓ Saluda al Tuerto: Pasa». Unos 3 s; 20 s la primera vez tras compilar |
| Enlace del Libro | Al pulsar «El Libro», opener recibe exactamente `https://book.rustlang-es.org/` y la dirección de la ventana no cambia |
| `on_navigation` | `location.href = 'https://example.com/'` y `window.open(...)` desde la página, saltándose la interfaz: la ventana sigue en la portada, no aparece otra y la app escribe «navegación bloqueada» y «ventana nueva bloqueada» |
| Permiso de opener | El *backend* rechaza con `Not allowed to open url` 8 direcciones: `example.com`, el Libro por `http`, `book.rustlang-es.org.malo.com`, otro repositorio de GitHub, `revientacajas-falso`, `file:`, `ms-settings:` y el Libro «con» `notepad.exe`. `open_path` no está en la capacidad |
| Efectos en el sistema (una vez) | Sin interceptar: `open_url` del Libro se resuelve bien y el navegador del sistema (aquí Chrome) abre la pestaña; `probar_recordatorio` devuelve bien y el aviso aparece en el historial de notificaciones de Windows |

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| Las 3 pruebas pasan 5 veces seguidas en `windows-latest` | En local, **126 de 126 sin reintentos ni fallos**: una ronda, `--repeat-each=5` dos veces (30 de 30, en unos 52 s cada vez) y `--repeat-each=10` (60 de 60 en 1,7 min), con las tres de humo y las tres de enlaces. El trabajo de la CI hace lo mismo con `--repeat-each=5` | Sí en local. Falta ver la CI en GitHub |
| La compilación de publicación **no** abre el puerto de depuración | `comprobar-puerto-publicacion.mjs`, 3 de 3: con `REVIENTACAJAS_PUERTO_CDP` y `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` puestas, nada responde, ningún proceso lleva el argumento y nada escucha. El control con el ejecutable de pruebas lo detecta por las tres vías. **Sin borrar la variable de WebView2, la publicación sí lo abría** (medido antes de añadirlo) | Sí |
| Al pulsar un enlace del Libro se abre el navegador del sistema y la ventana no cambia de dirección | Interceptado, en cada pasada: opener recibe la dirección y la ventana sigue igual. `on_navigation` bloquea la navegación directa. Una vez de verdad: Chrome abrió `book.rustlang-es.org` | Sí |
| Verificación del *plugin* de notificaciones para U17 | `tauri-plugin-notification` 2.8.1 compila con Tauri 2.13.1, el permiso queda en «Granted» y el aviso llega al centro de notificaciones. Desde `target\release` sale con la identidad de PowerShell; instalada con NSIS, el acceso directo lleva el AUMID `online.joseardiles.revientacajas` (visto en el `installer.nsi` que genera Tauri), que es el que usa el *plugin*. **En escritorio el *plugin* no programa avisos** (ver punto 6) | Verificado en lo técnico. Falta verlo con la app instalada (lista manual, punto 7) |

**Plan B** (humo manual): no hace falta, pero la lista queda escrita, porque el navegador del
sistema, el aviso con el nombre de la app y el instalador solo se ven a mano.

### Lo que el plan tiene que ajustar

1. **6.10.8: la variable `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` abre el puerto en la app
   publicada.** WebView2 la lee del entorno de cualquier programa y la pone por encima de los
   argumentos que da la app (los sustituye enteros: con las dos, el puerto de la app no se abría y
   el de la variable sí). Medido: la publicación sin más abría el puerto. La app ahora la borra en
   la primera línea de `main`, solo en publicación. Añadirlo a la tabla de amenazas (proceso local
   que maneja la ventana y sus comandos) y a 6.10.3. Quedan sin tocar
   `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` y `WEBVIEW2_USER_DATA_FOLDER`, y las políticas de WebView2
   del registro [sin verificar si alguna abre algo parecido]; quien puede cambiar el entorno o el
   registro del jugador ya controla su cuenta.
2. **6.10.3: la ventana se crea en el código.** `on_navigation` no se puede poner desde
   `tauri.conf.json`: la ventana lleva `"create": false` y se crea en `setup` con
   `WebviewWindowBuilder::from_config`. Añadir también `on_new_window` → `Deny`.
3. **6.10.3: nunca `opener:default`.** Permite cualquier `http`, `https`, `mailto` y `tel`, y
   enseñar archivos en el Explorador. Solo `opener:allow-open-url` con su lista. El *plugin*
   compara el texto tal cual con un *glob* (el `*` también cruza `/`), así que la interfaz manda la
   dirección normalizada (`new URL(href).href`): `https://rustup.rs` sin barra no encajaría.
4. **6.3.1: versiones.** `tauri-plugin-opener` **2.7.3** (pide `tauri ^2.12`) y
   `@tauri-apps/plugin-opener` 2.7.3; `tauri-plugin-notification` **2.8.1**. Los dos tienen ya una
   3.0 en alfa, como Tauri. Ya no hace falta «[sin verificar la versión exacta]».
5. **7.6: la herramienta de «Escritorio de extremo a extremo» es Playwright por CDP**, con la
   *feature* `depuracion-remota` en el perfil de publicación (así la app de pruebas y la publicada
   comparten las dependencias compiladas; solo cambia el *crate* `escritorio`). El flujo de
   publicación (ES) debe pasar `comprobar-puerto-publicacion.mjs` sobre el ejecutable que empaqueta
   y no puede llevar esa *feature*. Frecuencia: el plan dice «con cada etiqueta `v*` y una vez por
   semana», y este trabajo corre en cada PR, como pedía el *spike*. Cuando se vea su tiempo en la
   CI [sin medir], propongo dejar en las PR una sola ronda y las 5 rondas en la semanal.
6. **U17: en escritorio el *plugin* no programa avisos.** Su documentación lo dice: en escritorio
   ignora `schedule`. Un aviso «a una hora» solo puede salir si la app está abierta a esa hora. Para
   avisar con la app cerrada haría falta otra cosa (una tarea programada de Windows o un
   `ScheduledToastNotification` con el *crate* `windows`) [sin verificar]. Esto cambia la pregunta de
   U17: «recordatorio con la app abierta» o «recordatorio con tarea programada». Además: el aviso
   debe lanzarlo el *backend* (como aquí), sin permisos `notification:*` en la capacidad; y sin
   instalar (ejecutable suelto) sale como PowerShell.
7. **El ejecutable instalado se llama `escritorio.exe`.** NSIS lo pone en
   `%LOCALAPPDATA%\Revientacajas\escritorio.exe`. Conviene fijar `mainBinaryName` (o renombrar el
   *crate*) antes de la primera versión, porque cambiarlo después obliga al instalador a limpiar el
   antiguo.
8. **Tamaño:** el ejecutable de publicación pesa **22,9 MB** (8,4 MB en S1; la diferencia es
   wasmtime y el taller) y el instalador NSIS, unos 5,2 MB. El criterio de S10 pide «el programa del
   instalador ≤ 25 MB»: queda poco margen.
9. **El taller usa la carpeta de trabajo.** `rustup which rustc` elige la versión según
   `rust-toolchain.toml` de la carpeta desde la que se arranca la app. Las pruebas la arrancan desde
   la raíz del repositorio (1.100.0 con `wasm32-wasip1`); el jugador, desde el menú Inicio, usa su
   versión por defecto, que es lo correcto.
10. **«Carga una partida» todavía no carga nada.** Cuando existan `guardar_partida` y
    `cargar_partida` (6.10.3), la prueba pasa a: jugar una rueda, cerrar la app, volver a abrirla y
    seguir en la rueda 2. El accesorio ya arranca y cierra la app en cada prueba; solo falta usar una
    carpeta de datos temporal para no tocar la del equipo.
11. **Arranque:** el núcleo está listo a los **~400 ms** de lanzar el proceso (653 ms en S1).

### Cómo probarlo en tu equipo

Desde la raíz del repositorio, en PowerShell. Compila la web una vez y las dos apps (la de
publicación y la de pruebas):

```powershell
cargo xtask wasm
npm ci --ignore-scripts --prefix app
npm run build --prefix app
app\node_modules\.bin\tauri build --no-bundle -c escritorio\tauri.sin-web.conf.json
Copy-Item target\release\escritorio.exe target\release\escritorio-publicacion.exe
app\node_modules\.bin\tauri build --no-bundle --features depuracion-remota,recordatorio -c escritorio\tauri.sin-web.conf.json
```

Las pruebas unitarias del escritorio y de los enlaces:

```powershell
cargo test --release -p escritorio --features tauri/custom-protocol,depuracion-remota,recordatorio
cd app
npx playwright test test/unidad/plataforma.spec.ts --project=unidad
```

El puerto (desde `app/`):

```powershell
node scripts/comprobar-puerto-publicacion.mjs ..\target\release\escritorio-publicacion.exe
node scripts/comprobar-puerto-publicacion.mjs ..\target\release\escritorio.exe --debe-abrir
```

Las pruebas de humo, 5 veces seguidas, y una vez las que abren tu navegador y lanzan un aviso:

```powershell
npm run e2e:escritorio -- --repeat-each=5
$env:REVIENTACAJAS_EFECTOS_DEL_SISTEMA = "1"
npm run e2e:escritorio -- -g "efectos en el sistema"
Remove-Item Env:REVIENTACAJAS_EFECTOS_DEL_SISTEMA
```

Con `tauri dev` el puerto también se puede abrir para mirar con Playwright o con
`edge://inspect`: `$env:REVIENTACAJAS_PUERTO_CDP = "9223"` antes de `app\node_modules\.bin\tauri dev`.

---

## S3. Motor didáctico

**Rama:** `h0/s3-memoria`. **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro, Rust
1.100.0, Node 24.22.1), con el taller de S2 compilando con el `rustc` 1.100.0 de verdad, y con
Playwright 1.66.0 y sus navegadores (Chromium, Firefox y WebKit). La guía de la prueba con NVDA
está en [`s3-prueba-nvda.md`](s3-prueba-nvda.md).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Guion | `crates/memoria/src/guion.rs` | El formato de 6.9.11 con `serde`: pasos con operaciones (`entrar`, `abrir_ambito`, `cerrar_ambito`, `declarar`, `asignar`, `mover`, `copiar`, `clonar`, `prestar`, `usar`, `modificar` e `imprimir`), valores `{ texto = "oro" }`... Rechaza los campos y las operaciones desconocidos. `leer_toml` (con la *feature* `toml`) lee el TOML |
| Escena | `escena.rs` | Mostrador con bandejas y ámbitos, consigna con taquillas, casilleros, llaves y pases con su cinta (`desde`, `ultimo_uso`). Cada pieza tiene un `id` que no cambia en toda la lámina |
| Comprobador | `aplicar.rs` y `vidas.rs` | Dos pasadas, como pide 6.9.4: `vidas` calcula hasta qué paso vive cada pase (NLL: de la creación al último uso; el sombreado corta la vida) y `aplicar` comprueba y cambia la escena. Da E0382, E0384, E0499, E0502, E0505, E0506, E0596 y E0597 con su línea principal y sus relacionadas; E0381, sin verificar |
| Resolver | `resolver.rs` | El guion entero: la escena de cada paso, el primer error y los pasos de «Lo que vendría después» (sin comprobar nada). Genera el **texto equivalente** de cada paso a partir de los cambios |
| Disposición | `disponer.rs` | Coordenadas enteras a 480 (lado a lado) y 320 (una zona encima de otra), conectores de Bézier, halo y marcas del error (✕ y realce) |
| Triple coherencia | `validar.rs` y `verificar.rs` | `validar`: forma, cobertura de líneas, ni `imprimir` en un programa que no compila, y que cada variable de un paso aparezca en su línea (con el *lexer* de `rustc`). `verificar`: guion = comprobador = `rustc`, con las líneas relacionadas |
| Guiones | `crates/memoria/guiones/` | `G05-mover-string` (E0382) y `G06-dos-pases-de-obra`, el programa de R06.51 (E0499) |
| Guion falso | `crates/memoria/tests/falsos/G06-dos-pases-falso.toml` | R06.51 con la línea 5 en `lineas_sin_paso` «porque solo escribe»: dice «compila», el comprobador le da la razón y `rustc` da E0499 |
| Pruebas | `crates/memoria/tests/` | 6 instantáneas `insta` (escenas y disposición a 480 y 320 de los dos guiones), 13 programas comparados con `rustc`, el guion falso y propiedades con 2000 guiones al azar (generador propio) |
| Taller | `crates/taller/src/compilar.rs` e `informe.rs` | `Diagnostico` trae ahora `relacionadas`: las líneas de las marcas `---` de `main.rs` |
| Fachada | `crates/nucleo-web/` | `guion_resuelto(id, ancho)` y `guiones_disponibles()`, con tipos de `tsify`. `build.rs` pasa los guiones de TOML a JSON (y los valida) antes de compilar: el WASM no lleva lector de TOML |
| Lámina | `app/src/lib/visual/` | `Lamina.svelte` (código, escenario, narración, ficha del Escribano, hipótesis y terminal), `Escenario.svelte` (el SVG, con animación por diferencias), `Manivela.svelte`, `Definiciones.svelte` (trama e iconos) y la piel `piel/herrumbre/Pieza.svelte`. `CodigoLeible` acepta `lineaActual` (flecha de latón y `aria-current="step"`) y `relacionadas` |
| Banco de pruebas | `app/src/routes/dev/lamina/` | Guion, movimiento y modo de color. Da un 404 en la compilación de publicación |
| Pruebas web | `app/test/e2e/lamina.spec.ts` y `lamina-rendimiento.spec.ts` | 7 pruebas en los tres navegadores y la medida de fotogramas en Chromium |
| CI | `.github/workflows/ci.yml` | Trabajo nuevo «Láminas (motor de memoria y triple coherencia con rustc)»: `rustfmt`, `clippy -D warnings` y `cargo test -p memoria`. Las pruebas de Playwright van en el paso que ya existía en «Web» |

### Qué cubre la prueba automática y qué no

La triple coherencia se prueba de verdad: cada programa se compila con el taller y se compara lo que
dice `rustc` (código, línea de la marca `^^^` y líneas de las marcas `---`) con lo que dicen el
guion y el comprobador. En la CI no se puede saltar: si no hay taller, la prueba falla.

NVDA no se puede automatizar. Playwright comprueba la mitad que sí: que la región `aria-live`
(educada y atómica) cambia en cada paso con «Paso 2 de 5. Línea 2:» y la narración del guion (leída
del propio TOML), que ese texto está en el árbol de accesibilidad, y que el dibujo es una imagen
con su descripción completa. Queda oír qué dice NVDA de verdad: [`s3-prueba-nvda.md`](s3-prueba-nvda.md).

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| Instantáneas estables | 6 instantáneas de texto (escenas y disposición a 480 y 320) más una prueba de que dos resoluciones dan lo mismo. Coordenadas enteras: no dependen de cómo redondea cada máquina | Sí |
| E0382 y E0499 donde los da `rustc`, con las mismas relacionadas | G05: E0382 en la línea 5, relacionadas 2 y 3, igual que `rustc`. G06: E0499 en la 4, relacionadas 3 y 5, igual. Además, los 11 programas del prototipo del plan y dos más: E0502 (dos), E0505, E0506, E0596, E0597, E0384, E0382 y tres que compilan. **13 de 13 iguales a `rustc` a la primera** | Sí |
| La CI detecta un guion falso puesto a propósito | `verificar` lo rechaza: «el guion dice «compila», el comprobador de juguete dice «compila» y rustc dice «E0499 en la línea 4 (relacionadas: 3 y 5)»». La prueba exige ese mensaje | Sí en local. Falta ver la CI en GitHub |
| 60 fps en un portátil modesto | Chromium con la CPU frenada 4×, solo: **60,0 fps** de media en las 10 transiciones de los dos guiones, peor fotograma 16,8 ms, ninguno por encima de 20 ms. La respuesta al clic tarda como mucho 50 ms (el paso que crea la primera taquilla). Con todas las pruebas a la vez baja a unos 50 fps, por el reparto de la CPU | Sí (simulado). Falta un portátil modesto de verdad |
| Movimiento reducido y halo fijo | Con `prefers-reduced-motion: reduce`, ninguna animación en marcha y `transition-duration` 0 s; los 3 halos del paso 3 (`botin`, `maleta` y la llave) siguen ahí, fijos. En los tres navegadores | Sí |
| NVDA lee la narración de cada paso | Región `aria-live="polite"` y `aria-atomic="true"` con el texto correcto en los tres navegadores | Falta la prueba manual con NVDA |

**Plan B** (Motion): no hace falta. Las transiciones de CSS sobre piezas con `id` estable bastan: la
llave se desliza y la medida da 60 fps con la CPU frenada.

### Lo que el plan tiene que ajustar

1. **`aplicar` no puede devolver solo `Result<Escena, ErrorPrestamo>` (6.9.1).** Con un error, la
   lámina necesita la escena **con** el choque dibujado (los dos pases de obra a la vez) y los pasos
   de «Lo que vendría después». `aplicar` devuelve un `Fallo` que trae el error y la escena, o un
   error del autor del guion (variable sin declarar, `mover` un tipo `Copy`...).
2. **El guion falso enseña un agujero de `lineas_sin_paso` (6.9.8, garantía 5).** Saltar una línea
   que usa un pase acorta su vida: el comprobador deja de ver el choque y la lámina dibujaría como
   válido algo que `rustc` rechaza. Lo caza la tercera pata (`rustc`), pero conviene una regla de
   validación: una línea sin paso no puede nombrar una variable que guarde un pase.
3. **«Taquillas: rejilla de 3 por fila» (6.9.6) no cabe.** A 480, la consigna mide 213 unidades: un
   tercio son 4 letras. Ahora caben hasta 3 por fila si caben, y un texto largo sigue en la fila
   siguiente de la cinta (16 unidades por byte, la `ñ` ocupa dos).
4. **La consigna no debe moverse en móvil.** Con las zonas una encima de otra, la consigna bajaba
   cada vez que el mostrador crecía. `preparar` reserva para el mostrador el alto mayor de todos los
   pasos (`disponer_con`). Lo mismo con el alto del dibujo: es el mayor de todos los pasos.
5. **E0597 se detecta en el paso de la `}` pero su línea principal es la del préstamo.** La lámina
   tiene que marcar como principal la línea 5 mientras la flecha está en la 6. El plan lo da por
   hecho; conviene decirlo en 6.9.7.
6. **`usar` no crea un pase temporal (tabla de G05, paso 4).** Si lo creara, contaría para el
   comprobador y lo separaría del prototipo verificado. Para dibujarlo haría falta un pase
   «decorativo» que el comprobador no mire.
7. **Asignar no alarga un pase (6.9.4).** El prototipo contaba `asignar` como uso; con NLL,
   sobrescribir una variable no usa el valor viejo. Aquí no cuenta, y el sombreado corta la vida.
8. **Formato del guion.** `lineas_sin_paso` es una lista de `{ linea, motivo }` en vez de una lista
   más `motivo_saltos`. `mover` acepta `mutable` (para `let mut a = b;`). `tapado` es un campo
   aparte y no un estado: un casillero tapado puede estar también movido.
9. **Movimiento reducido (6.9.7 y canon d.13).** El plan dice que «Reducidas» funde y «Mínimas» no
   anima nada, pero no dice qué nivel toca con `prefers-reduced-motion`. Aquí: preferencia del
   sistema = sin ninguna animación (como pedía el criterio); `data-movimiento="reducido"`, solo
   fundidos. Conviene fijarlo en d.14.
10. **Peso del WASM (6.12.1).** El motor añade 46 KB con brotli: de 70,6 a **116,6 KB** (132,4 KB
    con la superficie completa), dentro de los 200 KB. 20 KB son solo leer los guiones en JSON: los
    `enum` con `#[serde(tag = "op")]` generan mucho código. Si el presupuesto aprieta en H2, que
    `xtask contenido` entregue las operaciones en una forma plana o las escenas ya resueltas.
11. **`medir-editor.mjs` cuenta ahora el *runtime* de Svelte.** Al usar `CodigoLeible` dos páginas,
    Vite lo junta con la gramática de Lezer y el trozo pasa a depender del de Svelte. La medida sube
    de 119,8 a 142,6 KB sin que el editor pese más (lo propio sigue en 80,2 KB). El guion debería
    descontar los trozos que ya carga la entrada.
12. **Integración con `xtask contenido` (S5).** Cuando S5 esté en `main`: los guiones pasan a
    `contenido/distritos/*/guiones/`; `xtask contenido` los lee con `memoria::leer_toml`, los valida
    con `memoria::validar` y comprueba la triple coherencia con `memoria::verificar` y el taller,
    como hace hoy `tests/rustc.rs`; las instantáneas pasan a `contenido/instantaneas/`; el JSON va
    con el resto del contenido, y el `build.rs` de `nucleo-web` desaparece.
13. **Pendiente, sin ser criterio de S3:** las cintas de tiempo en el margen del código (los datos
    ya salen en `cintas`), «Reproducir» y «Pausar», la vista de tabla, el enlace código-lámina en
    los dos sentidos, Ferro, las sondas de liberación y capacidad, y las operaciones `volver`,
    `empujar`, `declarar_funcion`, `panico` y `soltar_ficha`.

### Cómo probarlo en tu equipo

El motor, con `rustc` de verdad (necesita `wasm32-wasip1`, que ya instala `rust-toolchain.toml`):

```powershell
cargo test -p memoria -- --nocapture
```

Si cambias el motor a propósito, revisa las instantáneas con `cargo insta review` (o
`$env:INSTA_UPDATE="always"; cargo test -p memoria`) y mira el *diff* antes de aceptarlo.

La lámina en el navegador:

```powershell
cargo xtask wasm --desarrollo
cd app
npm run dev
```

y abre <http://localhost:5173/dev/lamina>. Las pruebas de Playwright, desde `app/`:

```powershell
npx playwright test test/e2e/lamina.spec.ts
npx playwright test test/e2e/lamina-rendimiento --project=chromium --workers=1
```

La prueba con NVDA: [`s3-prueba-nvda.md`](s3-prueba-nvda.md).

---

## S8. Tema y accesibilidad

**Rama:** `h0/s8-tema`. **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro, Node 24,
rustc 1.100.0), con Playwright 1.66.0 en Chromium, Firefox y WebKit y `@axe-core/playwright` 4.14.1.
La guía para tu revisión está en [`s8-revision.md`](s8-revision.md).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Fuente de los tokens | `app/src/lib/tema/tokens.toml` | Los tokens de d.13 en grupos (color base, semánticos, memoria, código, decorativos, materiales, relieve, tipografía, forma, foco y movimiento), cada color con su valor de día y de noche. Seis variantes: Azul telégrafo, Gris acero, daltonismo rojo y verde, contraste alto, movimiento reducido y mínimo. Y 54 parejas de texto y fondo con su mínimo y, cuando el canon la da, su cifra |
| `cargo xtask tokens` | `xtask/src/tokens.rs` y `orden_tokens.rs` | Valida el TOML (nombres repetidos, colores mal escritos, `var(--x)` que no existe, variantes que cambian un token inexistente), mide cada pareja en noche y día con la fórmula de las WCAG 2.x y falla si una no llega a su mínimo (4,5:1 texto, 3:1 texto grande e interfaz, 7:1 si se pide) o si la cifra del canon no coincide con la medida. Si todo cumple, escribe `tokens.css`. Con `--comprobar` no escribe: falla si el CSS no está al día. Imprime la tabla de medidas en Markdown |
| `tokens.css` | `app/src/lib/tema/tokens.css` (generado) | Un solo mecanismo (K105): `light-dark(día, noche)` por token, `color-scheme: light dark` sin atributo y `data-tema` que solo fuerza `color-scheme`. Las variantes son bloques aparte. Al final, la lista de contrastes comprobados |
| Base del tema | `app/src/lib/tema/base.css` | Escala del texto en la raíz (`font-size: calc(100% * var(--escala-texto))`), fondo y texto, `:focus-visible` con el anillo de latón de 3 px y 2 px de separación, botones, teclas de opción, campos, el fundido de 400 ms al cambiar de modo y «Mínimas» sin animaciones |
| Arranque sin destello | `app/static/tema-inicial.js`, `app/src/app.html` | Síncrono y externo, en el `<head>` antes que nada. Lee de `rc.ajustes.v1` la partida activa o el bloque `equipo` (3.12.13), resuelve «Como el sistema» y «Según la hora» y pone `data-tema`, `data-esmalte`, `data-movimiento`, `data-contraste`, `data-daltonismo` y `--escala-texto`. Con la clave dañada usa los valores por defecto. Deja sus funciones en `window.rcTema` para que la interfaz aplique los cambios con la misma lógica |
| Estado de los ajustes | `app/src/lib/estado/ajustes.svelte.ts` | Runas `$state` con modo de color (4 valores), horas de «Según la hora», esmalte, tamaño del texto (7 pasos), animaciones (Como el sistema, Completas, Reducidas, Mínimas) y contraste alto (Como el sistema, Sí, No). Guarda al momento en el bloque que manda sin tocar las demás claves, sigue al sistema en vivo, mira la hora cada minuto y se entera de los cambios de otras pestañas |
| Pantallas | `routes/ajustes/[seccion]` (Aspecto, Lectura, Movimiento), `routes/dev/tema`, `lib/tema/ConmutadorTema.svelte` | Ajustes con etiqueta y ayuda por fila, vista previa, «Restablecer esta sección» con «Deshacer» y el aviso de «No podemos guardar tus ajustes…». El muestrario `/dev/tema` enseña cada pieza y todos los colores como se ven ahora |
| Pantallas ya existentes | `/`, `/taller`, `/dev/editor` | Pasadas a los tokens: ningún color escrito a mano. Se borró `tokens-provisionales.css` de S4 |
| Pruebas | `xtask/tests/tokens.rs` (15) y `app/test/e2e/tema.spec.ts` (39 por navegador) | Ver abajo |
| CI | `.github/workflows/ci.yml` | En «Web», el paso `cargo xtask tokens --comprobar` (con la tabla en el resumen del trabajo). Las pruebas nuevas van en el mismo `npm run e2e` |

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| Sin destello de tema al recargar | Con el sistema en oscuro y «Día» guardado, y al revés, en `/` y en `/ajustes/aspecto`: `data-tema` ya está puesto cuando aparece el `<body>`, y el primer fotograma (el primer `requestAnimationFrame`, que el navegador no da mientras falte una hoja de estilos del `<head>`) y los 39 siguientes tienen el fondo del modo guardado, al abrir y al recargar. Comprobado que la prueba falla si se quita el guion de `app.html` | Sí, en los 3 navegadores |
| Texto al 200 % sin cortes | En `/`, las tres secciones de Ajustes y `/dev/tema`, a 1280 y a 390 px de ancho: la raíz mide 32 px y el texto base 36; ni la página desborda de lado ni hay elementos con `overflow` oculto que recorten texto, puntos suspensivos o piezas que se salgan (solo la ventanilla de código puede desplazarse). Firefox encontró dos casos a 390 px que Chromium no veía (un título de una palabra y un regulador), ya corregidos | Sí, en los 3 navegadores |
| Axe sin violaciones en noche y día | 5 pantallas × 2 modos con las reglas WCAG 2.0, 2.1 y 2.2 A y AA y las buenas prácticas: 0 violaciones. Además, `/dev/tema` con contraste alto en noche y día | Sí, en los 3 navegadores |
| Foco visible en todo | Recorrido con Tab de `/`, `/ajustes/aspecto`, `/ajustes/movimiento` y `/dev/tema` en los dos modos: cada pieza enfocada tiene un contorno sólido de 3 px (en las teclas de opción, la tecla entera). En WebKit, que con Tab solo visita campos de formulario, como Safari, cada pieza se enfoca desde el guion después de pulsar una tecla | Sí |
| Contrastes de `tokens.toml` comprobados en CI | 54 parejas × 2 modos, todas por encima de su mínimo; las 33 cifras del canon coinciden con la medida. `cargo xtask tokens --comprobar` en el trabajo «Web» | Sí |
| El usuario revisa los dos modos en su pantalla | Guía en [`s8-revision.md`](s8-revision.md) | Te toca |

### Contrastes medidos

Fórmula de las WCAG 2.x, redondeada a dos decimales. **Ningún color del canon falló**, así que no
hubo que proponer alternativas. Las parejas más justas son el bronce de los enlaces de día (4,87:1
sobre el celadón y 4,86:1 sobre el gris acero), el error naranja de daltonismo de día sobre su fondo
(4,58:1) y el borde de noche sobre el esmalte alto (3,70:1, para un mínimo de 3).

| Pareja | Variante | Noche | Día | Mínimo |
|---|---|---|---|---|
| `texto` sobre `esmalte` | de serie | 11,13 | 11,88 | 7 |
| `texto` sobre `esmalte-alto` | de serie | 8,94 | 13,93 | 7 |
| `texto` sobre `pizarra` | de serie | 13,02 | 14,64 | 7 |
| `texto-tenue` sobre `esmalte` | de serie | 7,42 | 5,94 | 4,5 |
| `texto-tenue` sobre `esmalte-alto` | de serie | 5,96 | 6,97 | 4,5 |
| `texto-tenue` sobre `pizarra` | de serie | 8,68 | 7,32 | 4,5 |
| `laton` sobre `esmalte` | de serie | 7,51 | 4,87 | 4,5 |
| `laton` sobre `esmalte-alto` | de serie | 6,03 | 5,71 | 4,5 |
| `laton` sobre `pizarra` (foco, zonas editables) | de serie | 8,78 | 6,00 | 3 |
| `sobre-laton` sobre `laton` | de serie | 7,51 | 6,16 | 4,5 |
| `sobre-placa` sobre `placa` | de serie | 7,51 | 8,58 | 4,5 |
| `sobre-granate` sobre `granate` | de serie | 8,35 | 8,18 | 4,5 |
| `granate-texto` sobre `esmalte` | de serie | 6,14 | 6,47 | 4,5 |
| `borde` sobre `esmalte` | de serie | 4,61 | 3,88 | 3 |
| `borde` sobre `esmalte-alto` | de serie | 3,70 | 4,55 | 3 |
| `borde` sobre `pizarra` | de serie | 5,39 | 4,78 | 3 |
| `texto` sobre `linea-actual` | de serie | 9,56 | 13,16 | 7 |
| `codigo-comentario` sobre `pizarra` | de serie | 9,43 | 8,43 | 4,5 |
| `codigo-comentario` sobre `linea-actual` | de serie | 6,92 | 7,58 | 4,5 |
| `exito` sobre `esmalte` / sobre `exito-fondo` | de serie | 8,58 / 6,16 | 4,79 / 5,03 | 4,5 |
| `error` sobre `esmalte` / sobre `error-fondo` | de serie | 6,65 / 6,54 | 5,49 / 5,46 | 4,5 |
| `aviso` sobre `esmalte` / sobre `aviso-fondo` | de serie | 6,95 / 5,91 | 5,20 / 5,45 | 4,5 |
| `info` sobre `esmalte` / sobre `info-fondo` | de serie | 7,66 / 6,65 | 5,46 / 5,61 | 4,5 |
| `texto` sobre `exito-fondo`, `error-fondo`, `aviso-fondo`, `info-fondo` | de serie | 8,00; 10,93; 9,47; 9,67 | 12,49; 11,81; 12,46; 12,22 | 4,5 |
| `mem-compartido`, `mem-mutable`, `mem-movido` sobre `pizarra` | de serie | 8,96; 7,14; 4,78 | 6,72; 5,67; 3,93 | 3 |
| `texto` sobre `esmalte` | azul telégrafo | 11,74 | 11,88 | 7 |
| `texto-tenue`, `laton` sobre `esmalte-alto` | azul telégrafo | 6,42; 6,50 | 6,97; 5,71 | 4,5 |
| `borde` sobre `esmalte-alto` | azul telégrafo | 3,99 | 4,55 | 3 |
| `codigo-comentario` sobre `pizarra` | azul telégrafo | 9,72 | 8,43 | 4,5 |
| `texto` sobre `esmalte` | gris acero | 11,13 | 11,87 | 7 |
| `texto-tenue`, `laton` sobre `esmalte` | gris acero | 7,42; 7,51 | 5,94; 4,86 | 4,5 |
| `borde` sobre `esmalte` | gris acero | 4,61 | 3,88 | 3 |
| `codigo-comentario` sobre `pizarra` | gris acero | 9,43 | 8,48 | 4,5 |
| `error`, `aviso`, `exito` sobre su fondo | daltonismo rojo y verde | 5,99; 7,85; 8,00 | 4,58; 5,39; 12,49 | 4,5 |
| `texto` sobre `esmalte` | contraste alto | 16,65 | 18,84 | 7 |
| `laton` sobre `esmalte` y `sobre-laton` sobre `laton` | contraste alto | 12,10 | 9,89 | 7 |
| `texto` sobre `linea-actual` | contraste alto | 12,08 | 16,80 | 7 |
| `codigo-comentario` sobre `pizarra` | contraste alto | 9,87 | 8,96 | 4,5 |
| `error`, `exito` sobre `esmalte` | contraste alto | 8,14; 10,50 | 7,19; 6,26 | 4,5 |

`cargo xtask tokens` imprime la tabla completa, fila a fila, con los hex de cada pareja.

### Lo que el plan tiene que ajustar

1. **La columna «Contraste» de d.13 mezcla dos medidas en el granate.** De noche, 8,35:1 es el
   marfil **sobre** el granate (una superficie); de día, 6,47:1 es el granate **como texto** sobre el
   celadón. El granate de noche como texto sobre el esmalte no se lee (es oscuro sobre oscuro), y por
   eso la maqueta ya usaba `--granate-texto` (`#EC979E` de noche, 6,14:1) y un texto claro sobre el
   botón granate. El canon debería recoger los dos tokens: **`granate-texto`** y **`sobre-granate`**
   (`#FFFBF0` de día, 8,18:1; marfil de noche, 8,35:1). Están en `tokens.toml`.
2. **Los semánticos se miden sobre el esmalte, pero se usan sobre su fondo.** Las cifras de d.13 son
   sobre `esmalte`; sobre su propio fondo también cumplen (tabla de arriba), y ahora las dos se
   comprueban. El error naranja de daltonismo de día queda en 4,58:1 sobre su fondo: es el margen más
   pequeño de todo el tema.
3. **`tokens.css` solo lleva variables.** El extracto de 6.5.8 pone la regla `:focus-visible` dentro
   de `tokens.css`; aquí va en `base.css`, porque `tokens.css` es entero generado. Se añadieron los
   tokens `--foco-anillo` y `--foco-separacion`, `--zona-pulsable` (44 px) y `--dur-tema` (400 ms; 120
   con Reducidas, 0 con Mínimas).
4. **`tema-inicial.js` no son «unas 15 líneas»**, sino unas 60 de código: resuelve seis atributos,
   «Según la hora» con las horas guardadas y la partida activa, y deja sus funciones en
   `window.rcTema` para que la interfaz no repita la lógica. Sigue siendo síncrono, externo y sin
   dependencias.
5. **`--escala-texto` solo se aplica en la raíz.** El tema escala el `font-size` de `<html>` y todo
   lo que está en `rem` crece con él. Los componentes de S4 multiplicaban además por
   `--escala-texto`, con lo que al 200 % el código salía al 400 %. Corregido con un cambio mínimo en
   `lib/codigo/` (`tema.ts`, `CodigoLeible.svelte`, `EditorRust.svelte`). El plan (CMP-15 y 5.4.3)
   debería decir que nadie más multiplica por la escala.
6. **Leer un color desde JavaScript.** 6.5.8 dice que la escena 3D y los lienzos leen los tokens
   con `getComputedStyle(document.documentElement)`. No funciona tal cual: la variable devuelve el
   texto `light-dark(#D8E4DC, #16332C)` sin resolver, en los tres navegadores. Hay que leer el color
   ya resuelto de un elemento que lo use (por ejemplo, el `background-color` de una muestra), como
   hace `/dev/tema`. Y las duraciones: el minificador de Vite reescribe `400ms` como `.4s`, así que
   quien las lea tiene que entender las dos unidades (`milisegundos()` en `ajustes.svelte.ts`).
7. **El destello solo se puede comprobar en una compilación.** Con `vite dev` el CSS llega por
   JavaScript y siempre hay un destello; con `vite build` SvelteKit enlaza el CSS del `+layout` raíz
   en el `<head>` y el navegador no pinta hasta tenerlo. Por eso `tokens.css` y `base.css` se importan
   en `routes/+layout.svelte` y no en otro sitio. La prueba A8 de 22707 debería decirlo.
8. **Lo que no hace este *spike*:** las distancias CIEDE2000 del gris de lápiz y de los semánticos de
   daltonismo (5.3.6 y 4.14.4) que 6.5.8 también pide a `cargo xtask tokens`; las fuentes (S11), con
   las que habrá que volver a pasar la prueba del 200 %; «Fuente» y «Lectura fácil» (`data-fuente`);
   el ajuste de daltonismo en pantalla (los tokens y el atributo sí están); las horas de «Según la
   hora» solo en punto; el aviso de «Deshacer» sin los 10 s ni «Avisos recientes», y el contraste de
   Windows (`forced-colors`), que hay que probar a mano.
9. **`@axe-core/playwright` no estaba en `app/package.json`.** Se añadió la 4.14.1 exacta de 6.3.2.
10. **Partir palabras.** Con el texto al 200 % en 390 px, una palabra larga no cabe. El cuerpo usa
    `overflow-wrap: break-word` y `hyphens: auto` (`lang="es"`), y los títulos `overflow-wrap:
    anywhere`, que también cuenta dentro de las filas flexibles. 5.4.3 habla de pasar a una columna
    con `data-texto-grande`; con `flex-wrap` y estas reglas no ha hecho falta.

### Cómo probarlo en tu equipo

```powershell
cargo xtask tokens --comprobar
```

```powershell
cargo test -p xtask --test tokens
```

```powershell
cargo xtask wasm --desarrollo
cd app
npm ci
npm run check
npx playwright test test/e2e/tema.spec.ts
```

Para mirarlo tú, sigue [`s8-revision.md`](s8-revision.md).

---

## S5. Contenido

**Rama:** `h0/s5-contenido`. **Equipo:** el de desarrollo (Windows 11 Pro, Rust 1.100.0, 16 hilos).
Taplo se probó con su CLI nativa (`taplo-cli` 0.10.0) y con la de npm (`@taplo/cli`, que trae
Taplo 0.9.0), las dos instaladas en una carpeta temporal.

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Tipos fuente | `xtask/src/contenido/fuente.rs` | `RetoFuente` con `serde` y `schemars`: la cabecera común, `[verificacion]`, `[[pistas]]`, `[porque]` y las tablas de los 15 tipos (14 y el montaje). Rechazan los campos desconocidos. Los comentarios `///` salen en el esquema, y VS Code los enseña al pasar el ratón |
| Lectura | `xtask/src/contenido/leer.rs` | UTF-8 sin BOM, LF y la primera línea `#:schema`. Los errores de `toml`/`serde` se traducen: «línea 16: el campo «explicasion» no existe aquí. ¿Querías decir «explicacion»?» |
| Validación rápida | `validar.rs`, `codigo.rs`, `textos.rs` | Formato de los identificadores, nombre del archivo y capítulo del distrito, longitudes, enunciado con `?` o `:`, tabla del tipo y ninguna otra, código (líneas por capítulo, aviso a partir de 60 columnas y error a partir de 73, sin tabuladores ni emoji, nombres ASCII con el *lexer* de `rustc`, ni `std::time` ni `rand`), marcadores `@@`, 3 pistas en orden y sin la respuesta, chuleta parecida a lo sumo en un 80 % (por fichas), `[porque]`, reglas de cada tipo y términos prohibidos de `contenido/terminos-prohibidos.toml`, con sus excepciones y `# lint: permitir <id>` |
| Esquema | `cargo xtask esquema` → `contenido/esquema/{reto,distrito}.schema.json` | `schemars` en borrador 7, más un `allOf` con 15 cláusulas `if`/`then`: `tipo = "hueco"` exige `[hueco]` y prohíbe las otras 14 tablas. También exige o prohíbe `codigo`, `[verificacion]` y `[porque]` según el tipo |
| Taplo | `.taplo.toml` y la primera línea de cada TOML | Asocia retos y distritos con su esquema |
| `cargo xtask contenido` | `xtask/src/orden_contenido.rs`, `json.rs` | Valida en 0,05 s y escribe `app/static/contenido/indice.json` y un JSON por distrito con *hash* en el nombre (no se versiona). Cada reto lleva sus resultados precalculados, sacados de las instantáneas |
| `--verificar` | `verificar.rs`, `ejecucion.rs` | Desglosa cada reto en programas: el original, la chuleta, cada aceptada e incorrecta del hueco, los órdenes libres, las trampas y los intercambios de líneas vecinas al ordenar, los arreglos, la paleta del `match` y las filas de elegir el tipo. Los compila en el taller (`wasm32-wasip1`, wasmtime con límites) y los que deben imprimir, también en nativo, ejecutándolos 3 veces. Compara el resultado, el conjunto exacto de `{codigo, linea}`, los avisos, la salida normalizada (6.7.2), el pánico, el determinismo, que el taller imprima lo mismo que la terminal y el formato de `rustfmt` |
| Instantáneas | `instantaneas.rs` → `contenido/instantaneas/<distrito>/<id>.snap` | Con `insta`, en su propia ruta. Guardan los diagnósticos (código, línea, columna y el texto de `rustc` sin rutas del equipo), la salida, cómo terminó y cuántas ejecuciones nativas coincidieron |
| Taller | `crates/taller/src/ejecutar.rs` y `compilar.rs` | `Ejecutor::ejecutar_programa(modulo, entrada, argumentos)` ejecuta un programa con su `main` y devuelve la salida tal cual y `FinPrograma`. El código se escribe ahora en `src/main.rs`: los mensajes dicen `--> src/main.rs:5:16`, como en un proyecto de Cargo (6.8.3). Lleva 5 pruebas nuevas (`tests/programa.rs`) |
| Contenido | `contenido/distritos/04-cocheras-del-tranvia` y `05-el-puerto` | 10 retos `borrador` de 10 tipos distintos: ordenar, encontrar el *bug*, opción múltiple, arreglar, ¿compila?, señalar, predecir la salida, hueco, elegir el tipo y leer la ficha. Hay un `distrito.toml` mínimo en cada distrito |
| Mal etiquetados | `xtask/tests/mal-etiquetados/` y `xtask/tests/mal_etiquetados.rs` | Tres retos que mienten: R05.91, código de error equivocado; R05.92, salida equivocada, y R05.93, «compila» falso. La prueba exige un error por reto con el mensaje exacto |
| Guía | `contenido/COMO-ESCRIBIR-UN-RETO.md` | El peldaño 1, paso a paso, con `R05.60` reservado |
| CI | `.github/workflows/ci.yml` | El trabajo «Rust» añade `cargo test -p xtask`. Hay un trabajo nuevo, «Contenido», que comprueba que el esquema está al día, ejecuta `cargo xtask contenido --verificar --hilos 4` y falla si una instantánea cambia |

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| VS Code autocompleta y marca un campo mal escrito | Con la CLI de Taplo, que es el motor de Even Better TOML: `explicasion` da «Additional properties are not allowed ('explicasion' was unexpected)» y «"explicacion" is a required property»; `herramienta = "rayos-x"` da «"rayos-x" is not one of ["estetoscopio","rayos_x","chuleta"]». Los 10 retos y los 2 distritos: 0 errores. **VS Code no se pudo abrir desde aquí** | Sí en Taplo; falta que lo veas en VS Code |
| … incluida la cláusula `if`/`then` por tipo | `tipo = "hueco"` con la tabla `[compila]` da «"hueco" is a required property» y «False schema does not allow {…}» sobre `[compila]` | Sí (en Taplo) |
| La verificación detecta 3 retos mal etiquetados | Los 3, en 0,6 s. R05.91: «rustc da E0382 en la línea 4, pero declaras E0505 en la línea 4». R05.92: «la salida real es «ron añejo⏎ron», pero declaras «ron añejo⏎ron añejo» (línea 2 de la salida: rustc imprime «ron» y declaras «ron añejo»)». R05.93: «declaras `resultado = "compila"`, pero no compila: E0382 en la línea 4». La prueba automática lo comprueba en cada `cargo test` | Sí |
| `insta` con ruta propia de instantáneas | `contenido/instantaneas/<distrito>/<id>.snap`. `cargo insta pending-snapshots` (cargo-insta 1.49.0, desde la raíz) encontró las 10 nuevas y `cargo insta accept` las aceptó. Una segunda pasada no cambia nada | Sí |
| Tarda ≤ 2 min | 10 retos, 57 trabajos: 57 compilaciones en el taller y 14 programas también en nativo (3 ejecuciones cada uno). **15,8 s** la primera vez tras compilar `xtask`; después, **1,7 s** con 16 hilos y **2,9 s** con 4. La validación rápida, **0,05 s** | Sí, con mucho margen |
| Forma del campo `[porque]` | Fijada (ver abajo) y comprobada en 4 retos | Sí |
| El usuario escribe un reto (peldaño 1) | Guía lista e identificador `R05.60` reservado | Te toca |

Todo lo que afirman los 10 retos lo confirmó `rustc` 1.100.0. Entre otras cosas, que en R04.51
intercambiar `paradas -= 1;` con la `}` produce un bucle sin fin (se corta a los 64 KB) y que cada
tipo no clasificado de R05.57 da E0308. El JSON de los dos distritos pesa 26,4 KB sin comprimir:
5,5 KB con gzip para los 8 retos de El Puerto.

### La forma de `[porque]`

La que proponía 6.6.8, ya comprobada:

```toml
[porque]
razones = [
    { texto = "Solo vacía su taquilla quien conserva la llave al cerrar la `}`", correcta = true },
    { texto = "`println!` vacía la taquilla después de imprimir", malentendido = "imprimir-consume" },
    { texto = "Rust vacía las taquillas en orden alfabético", malentendido = "orden-de-liberacion-inventado" },
]
```

- Lleva **exactamente 3** razones; **una** tiene `correcta = true` y no lleva `malentendido`. Las
  otras dos llevan `malentendido`, que va al Cuaderno como idea a revisar.
- Cada texto es Markdown en línea de hasta 120 caracteres, y no puede haber dos iguales. Se avisa si
  la correcta es la más larga y supera en un 40 % la media de las otras: se acertaría por la longitud.
- No hay `feedback`. Si se falla el porqué, la rueda «encaja con dudas» y se enseña la razón
  correcta, que ya es la frase que explica (sistemas §3.8).
- Es **obligatorio** en los retos de elegir: `opcion_multiple`, `elegir_tipo`, `senalar` y
  `predecir_salida` con `modo = "elegir"`. En los demás tipos está **prohibido**, porque nunca se
  pregunta. Se escribe con la misma forma que las opciones de T01 (`correcta = true`), que quien
  escribe retos ya conoce.

### Lo que el plan tiene que ajustar

1. **Dónde viven los tipos.** El plan (6.6.9) pone `RetoFuente` en `xtask` y el `Reto` compilado en
   `nucleo`. Así se ha hecho, para que el WASM no cargue con `toml` ni con `schemars`. NR02 debería
   decir que solo los tipos **compilados** van en `nucleo`. El JSON de S5 lleva la forma fuente más
   los precalculados; el `Reto` con los marcadores resueltos en posiciones sigue pendiente en NR02.
2. **Las reglas de `.taplo.toml` no funcionan en Windows.** Taplo 0.10 compara los patrones de
   `include` (que en Windows quedan como `C:\...`) con la ruta de la URL del archivo (`/C:/...`), y
   nunca coinciden. Las dos CLI ignoran las reglas, y con toda probabilidad la extensión también,
   porque usa el mismo código. La solución es que **cada TOML empiece por**
   `#:schema ../../../esquema/reto.schema.json`, la directiva de Taplo. La validación lo exige y
   dice qué línea poner. `.taplo.toml` se queda para Linux y macOS, donde no se ha probado.
   Además, la CLI de npm no encuentra archivos con rutas relativas en Windows: hay que pasarle
   rutas absolutas.
3. **Los mensajes de Taplo están en inglés y son genéricos.** Por ejemplo, «False schema does not
   allow {…}» vuelca la tabla entera. Los mensajes en español con archivo, campo y arreglo solo
   salen de `cargo xtask contenido`.
4. **El esquema tiene que ser del borrador 7**, el que mejor entiende Taplo; `schemars` 1.x genera el
   2020-12 por defecto. Además, se quitan los `null` de los `Option`, porque en TOML no existen.
5. **Instantáneas.** `insta` (1.49.0) guarda `.snap` con una cabecera YAML, no `.json`, así que la
   ruta es `contenido/instantaneas/<distrito>/<id>.snap`. Como no se ejecuta dentro de un `#[test]`,
   `xtask` compara primero por su cuenta y solo llama a `insta` si algo cambia. `cargo insta review`
   se lanza desde la **raíz** del repositorio. Para aceptar todas: `--aceptar` o
   `INSTA_UPDATE=always`. El paso `git diff --exit-code contenido/instantaneas` de 6.8.7 sobra (con
   `CI=true`, `insta` no escribe y la orden ya falla), aunque se ha dejado. Las instantáneas no
   llevan `huella`, y las relacionadas y los hijos `help:`/`note:` no van estructurados: van en el
   texto de `rustc`.
6. **Columnas.** 6.6.3 dice «error desde 72», y el ejemplo de 6.8.2, «74 columnas (máximo 72)». Se
   ha tomado 72 como máximo permitido, igual que `max_width = 72` de `rustfmt`, y el aviso a partir
   de 61.
7. **`rustfmt` en la CI.** `rust-toolchain.toml` no pide componentes, así que el trabajo
   «Contenido» añade `rustup component add rustfmt`. La otra opción es poner
   `components = ["rustfmt"]` en `rust-toolchain.toml`.
8. **Ejecución nativa.** Necesita el enlazador del sistema (Build Tools en Windows, `cc` en Linux).
   Solo se compila en nativo lo que tiene que imprimir algo (14 de 57). Los diagnósticos salen de
   la compilación a `wasm32-wasip1`, que es lo que verá el jugador en el taller.
9. **T07 genera `println!("{variable}")`.** Las tuplas y los *arrays* no tienen `Display`: para
   ellos habría que generar `{variable:?}`.
10. **El ejemplo R06.51 de 6.6.8 usa «ala norte» y «ala sur»**, prohibido por el canon (b.10, K10).
    El reto equivalente de S5 no lo copia.
11. **Versiones:** `toml` 1.2.3, `schemars` 1.2.3 e `insta` 1.49.0 existen y funcionan, así que se
    pueden marcar como V. Fijar `regex` = 1.13.2 (6.3.1 decía «a fijar»). `xtask` usa además
    `tempfile` 3.27.0 y la herramienta `cargo-insta` 1.49.0, que se instala aparte.
12. **Queda para XT02:**
    - las referencias a `conceptos.toml`, `malentendidos.toml`, `libro.toml` y los guiones, que
      todavía no existen;
    - las cajas y las ranuras de `distrito.toml`;
    - `[[archivo]]`;
    - verificar `traza`, `escribir`, `encargo`, `montaje` y las plantillas;
    - la caché por SHA-256;
    - las 200 permutaciones al azar de ordenar (ahora: órdenes libres, trampas, intercambios de
      líneas vecinas y todo con `exhaustivo`);
    - la traducción de las fichas del Escribano;
    - el presupuesto con brotli.

    `completar_match` ya se verifica (toda la paleta en todos los brazos), pero ningún reto de los
    10 lo usa.

### Cómo probarlo en tu equipo

```powershell
cargo xtask esquema
```

```powershell
cargo xtask contenido --verificar
```

```powershell
cargo xtask contenido --verificar --raiz xtask/tests/mal-etiquetados --sin-instantaneas
```

```powershell
cargo test -p xtask -p taller
```

En VS Code, con Even Better TOML, abre un reto de `contenido/distritos/05-el-puerto/retos/` y cambia
`explicacion` por `explicasion`, o `tipo = "compila"` por `tipo = "hueco"`: tiene que subrayarlo.
Para revisar las instantáneas una a una: `cargo install cargo-insta --version 1.49.0 --locked` y
`cargo insta review`.

---

## S4. Editor

**Rama:** `h0/s4-editor`. **Dónde se midió:** en el equipo de desarrollo (Windows 11 Pro, Node
24.22.1, rustc 1.100.0), con Playwright 1.66.0 y sus navegadores (Chromium 160, Firefox 162 y WebKit
27.2 para Windows), y en **WebView2** (Edge 159) dentro de la app de escritorio, conectando Playwright
por el protocolo de DevTools. La guía de la prueba manual está en
[`s4-prueba-manual.md`](s4-prueba-manual.md).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| `EditorRust` | `app/src/lib/codigo/EditorRust.svelte` y `editor.ts` | CodeMirror 6 cargado con `import()` al montar el componente; mientras llega, el mismo código como texto. Números de línea, línea activa, historial, cierre de paréntesis, sangría de 4 espacios, `Ctrl` + `Intro`, línea de estado («Línea 4, columna 9», en caracteres, como `rustc`) y autocompletado apagado. `editor.ts` es el único archivo que importa CodeMirror |
| Tema | `tema.ts`, `codigo.css` y `resaltado.ts` | Todo con `var(--...)`: el modo noche o día cambia sin recrear el editor. Sintaxis sobria (K87): `tagHighlighter` con clases fijas (`cr-clave`, `cr-tipo`...) que comparten el editor y `CodigoLeible`; solo los comentarios cambian de color. Subrayado ondulado y ✕ o ! en el margen con `--error` y `--aviso` |
| Diagnósticos | `columnas.ts` y `diagnosticos.ts` | Convierten un diagnóstico de `rustc --error-format=json` en un subrayado de `@codemirror/lint`, por línea y columna. No importan CodeMirror |
| Zonas editables | `marcadores.ts` y `zonas.ts` | Leen `@@id@@` y `@@id:texto@@`. Un `StateField` sigue cada zona y un `changeFilter` anula cualquier cambio fuera de ellas (teclado, pegar, deshacer, barra). Contorno discontinuo de latón y un aviso educado si se intenta escribir fuera |
| Teclado | `teclado.ts` | Quita los atajos que chocan con AltGr (ver el ajuste 1) y hace que `Escape` y después `Tab` salgan del editor sin el límite de 2 s de CodeMirror |
| `CodigoLeible` | `CodigoLeible.svelte` y `leible.ts` | El código sin CodeMirror: lista ordenada con una línea por elemento, números ocultos al lector de pantalla, la misma gramática (`@lezer/rust`) y un `<input>` etiquetado por hueco («Hueco 2 de 3, línea 4») |
| Barra de teclas de Rust | `BarraTeclasRust.svelte` | `{ } [ ] ( ) < > \| & &mut ; : :: ' " # ! ? = -> => \ ~`. Barra de herramientas ARIA: una parada de Tab, flechas dentro, cada botón con su nombre en palabras. Escribe en el cursor sin quitarle el foco al editor |
| Banco de pruebas | `app/src/routes/dev/editor/` | Zona editable con el diagnóstico real de `rustc` sobre una línea con tildes, editor libre con cada carácter y su código Unicode, código con huecos y registro de `keydown`, `beforeinput` y composición, que se copia como texto. Da un 404 en la compilación de publicación |
| Pruebas | `app/test/` y `app/playwright.config.ts` | 13 pruebas de unidad y 12 de extremo a extremo en cada uno de los tres navegadores. Se lanzan con `npm run e2e` |
| WebView2 | `app/scripts/probar-webview2.mjs` | Las mismas simulaciones dentro de la app de escritorio |
| Peso | `app/scripts/medir-editor.mjs` | Suma con brotli todo lo que necesita `import('./editor.ts')` según el manifiesto de Vite, y falla si alguna página importa CodeMirror de forma estática o si pasa de 160 KB |
| CI | `.github/workflows/ci.yml` | Tres pasos nuevos en el trabajo «Web»: el peso de CodeMirror, los navegadores de Playwright y `npm run e2e` |

### Qué cubre la prueba automática y qué no

Playwright no puede pulsar un teclado físico español: sus teclas son las de EE. UU. y, con Ctrl o Alt
pulsados, no escribe texto. Cada cosa que hace el teclado se reproduce en dos mitades que sí se
pueden comprobar:

- **AltGr:** en Windows llega como Ctrl + Alt. Se envía un `keydown` real con Ctrl + Alt y la tecla, y
  se comprueba que el editor **no lo detiene**. Después, el carácter llega con `insertText`, que es
  como el sistema entrega el texto ya resuelto por la distribución del teclado.
- **Teclas muertas al estilo de Windows:** un `keydown` con `key: "Dead"` y, después, el carácter
  compuesto.
- **Teclas muertas con composición** (macOS, Linux, IME): composición de verdad en Chromium y en
  WebView2 (`Input.imeSetComposition`); en Firefox y WebKit, solo eventos sintéticos, que prueban poco.

Queda para la prueba manual: qué eventos manda de verdad cada navegador con AltGr y con cada tecla
muerta, y el teclado físico en WebView2. WebKit en Windows no es Safari: Safari de verdad (Mac,
iPhone) sigue sin probar.

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| AltGr: `{ } [ ] \| \ # ~ @` en Chromium, Firefox y WebKit | Los 9 llegan al editor; ningún `keydown` con Ctrl + Alt queda detenido. Prueba de control: con los atajos de serie de CodeMirror, `\` **sí** queda detenido | Sí (simulado). Falta el teclado físico |
| Teclas muertas (`^`, `` ` ``, `´`, `¨` con vocal o espacio) en los tres | `` âàéü^`´¨ `` al estilo de Windows y `éü^ñ` con composición | Sí (simulado). Falta el teclado físico |
| AltGr y teclas muertas en WebView2 | Las mismas 7 comprobaciones, todas bien, en la app de escritorio (Edge 159) | Sí (simulado). Falta el teclado físico |
| Teclados de España y Latinoamérica | Simulación independiente de la distribución. **Prueba manual del 19-12-2026 con un teclado físico latinoamericano en Chromium** (el navegador de la app de escritorio de Claude): `{` (Quote), `}` (Backslash), `[` y `]` (con Mayús), `|` (Backquote), `#`, `@` (AltGr + Q), `<`, `+`, `*`, `ñ`, `´` + a → á y `¨` + a → ä llegan al editor; ninguna tecla queda detenida. `\`, `~`, `^`, `â` y `à` los escribió con los códigos Alt del teclado numérico (Alt+92, Alt+126, Alt+94…), que también funcionan. Una vez, AltGr + `´` seguido de `a` dio `a` y no `â`: falta comprobar en el Bloc de notas si es cosa de la distribución | Sí en Chromium con teclado latinoamericano. Falta el teclado de España, Firefox y la app de escritorio con teclado físico |
| Diagnóstico bien colocado en una línea con tildes | Diagnóstico real de rustc 1.100.0 (E0425) en `println!("¿Cuántas monedas quedan en el año? {}", monedass);`: `column_start` 55; contando bytes saldría 58. El subrayado cubre exactamente `monedass` en los cuatro motores | Sí |
| CodeMirror ≤ 160 KB con brotli | **119,8 KB** (427,3 KB sin comprimir): 80,4 KB del editor y 39,4 KB de la gramática de Lezer, que comparte con `CodigoLeible`. La portada no descarga nada de CodeMirror (comprobado en los tres navegadores) | Sí, sin recortar nada |

**Plan B** (barra de teclas): no hace falta como arreglo, pero está construida, porque CMP-16 la pide
siempre (y en pantallas táctiles).

### Lo que el plan tiene que ajustar

1. **«En un editor del DOM lo resuelve el navegador» (6.5.9) no es del todo cierto.** En Windows,
   AltGr llega como Ctrl + Alt. El `defaultKeymap` de `@codemirror/commands` trae `Mod-Alt-\`
   (reindentar), que en Windows es Ctrl-Alt-\. Con un teclado español, AltGr + º lanza ese atajo y
   la `\` no se escribe nunca. CodeMirror solo protege AltGr en su segundo intento de buscar atajo,
   no en el primero. `sinChoquesConAltGr` quita todos los atajos con Ctrl (o Mod), Alt y un solo
   carácter. Cualquier mapa de teclas que se añada después tiene que pasar por ahí. Por ejemplo, el
   de plegado trae `Ctrl-Alt-[` y `Ctrl-Alt-]`, que son AltGr + `` ` `` y AltGr + `+` en el teclado
   español.
2. **Paquetes (6.3.2).** No hace falta el paquete `codemirror` (su `basicSetup` arrastra búsqueda,
   plegado y autocompletado). Hay que fijar `@codemirror/commands` 6.11.2 y `@codemirror/language`
   6.13.1, que se importan directamente y el plan no fija, y `@types/node` 24.19.5 para los tipos de
   la configuración de Playwright.
3. **`column_start` cuenta puntos de código Unicode**, comprobado: «caracteres» es correcto. La
   conversión a UTF-16 trata igualmente los emoji (dos unidades), por si llegan desde el taller.
4. **Resaltado: `tagHighlighter` en lugar de `HighlightStyle` (6.5.8).** `HighlightStyle` inventa sus
   propios nombres de clase. Con `tagHighlighter`, el editor y `CodigoLeible` usan las mismas clases
   y el mismo `codigo.css`: el código se ve igual por construcción.
5. **`CodigoLeible` con Lezer cuesta 39,4 KB con brotli**: el 40 % de los 100 KB de la interfaz de
   la primera pantalla (6.12.1). Para la portada hay dos caminos: pintar el código con las fichas
   del *lexer* de `rustc`, que ya están en el WASM (como en S1, aunque no distinguen tipos ni
   macros sin reglas propias), o aceptar ese peso. Conviene decidirlo en AP10 con la portada real.
6. **`setTabFocusMode(to?: boolean | number)` confirmado** (CMP-16 lo marcaba como sin verificar).
   De serie, CodeMirror solo deja salir durante 2 s después de `Escape`. Aquí el modo dura hasta la
   siguiente tecla o hasta perder el foco.
7. **Sangría:** CodeMirror usa 2 espacios por defecto; hay que fijar `indentUnit` a 4 (`rustfmt`).
8. **El subrayado y las marcas de `@codemirror/lint` son imágenes SVG en `data:` con el color
   escrito dentro.** Se cambian por `text-decoration` y por ✕ y ! en texto, que aceptan variables y
   respetan los colores forzados. De paso, el editor ya no necesita `img-src data:` en la CSP (S7).
9. **K87 y el latón.** K87 prohíbe el latón en los colores de la sintaxis, y CMP-15 pone un contorno
   discontinuo de latón en las zonas editables. No chocan: el contorno marca lo que se puede tocar,
   que es justo lo que significa el latón. Conviene que el plan diga que K87 vale para las fichas
   del código, no para los marcos.
10. **`´` no es `'`.** Con el teclado español, la tecla de la tilde seguida de espacio da `´`
    (U+00B4). `rustc` responde «unknown start of token: \u{b4}» y sugiere la comilla. Es un error
    típico de principiante hispanohablante: merece su ficha del Escribano traducida.
11. **Rutas `/dev/...`.** Dan un 404 cuando `import.meta.env.MODE` es `production`. Las pruebas
    compilan con `vite build --mode pruebas`. El perfil `desarrollo` de `cargo xtask web` (6.3.3)
    debería ser un `--mode` de Vite distinto de `production`.
12. **Playwright en la CI.** El plan (7.6.1) pide solo Chromium en cada PR y los tres navegadores en
    `main`. De momento, los tres tardan menos de un minuto y van en cada PR; habrá que separarlos
    cuando crezca la batería. En local, con 8 procesos a la vez, Firefox no llega a abrir la página:
    la configuración usa 3.
13. **Pendiente, sin ser criterio de S4:**
    - el panel de diagnósticos accesible y el anuncio del resumen al compilar (CMP-16);
    - las fichas táctiles de los huecos en móvil;
    - la fuente Recursive (S11) y los `tokens.css` de verdad (S8; ahora hay una copia provisional en
      el banco de pruebas);
    - NVDA y Narrador con la lista ordenada y con el editor (S8);
    - conectar `comprobar_codigo` (`--emit=metadata`) al editor del taller.

### Cómo probarlo en tu equipo

Las pruebas automáticas, desde `app/` (la primera vez, `npx playwright install chromium firefox
webkit`):

```powershell
npm run e2e
```

El peso de CodeMirror, después de `npm run build`:

```powershell
npm run medir-editor
```

La prueba manual, con tu teclado: [`s4-prueba-manual.md`](s4-prueba-manual.md).

---

## S2. Taller en un Windows limpio

**Rama:** `h0/s2-taller`. **Dónde se midió:** en el equipo de desarrollo (`cargo test -p taller`) y en
**Windows Sandbox**: Windows 11 Enterprise 10.0.26100 recién creado, sin Rust, sin Build Tools y sin
Visual Studio (`link.exe` y `cl.exe` ausentes). El resultado tal cual está en
[`s2-sandbox-informe.txt`](s2-sandbox-informe.txt). El guion para repetirlo está en
`herramientas/sandbox/`.

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| `taller` | `crates/taller/` | `estado` busca el `rustc` real sin depender del `PATH` heredado: `CARGO_HOME`, `%USERPROFILE%\.cargo\bin` y el `PATH` de usuario leído del registro, y luego `rustup which rustc`. `prefiltro` trabaja sobre las fichas del *lexer* de `rustc`. `arnes` pone el código del jugador primero y detrás las pruebas, con una ficha aleatoria. `compilar` usa `rustc` directo hacia `wasm32-wasip1` con entorno vacío y un Job Object. `ejecutar` crea una instancia de wasmtime 48 por prueba, con época, combustible, 64 MB, salidas de 64 KB y relojes y azar fijos |
| Comandos de Tauri | `escritorio/src/main.rs` | `estado_taller`, `preparar_taller` y `probar_codigo`. Los argumentos de `rustc` los pone el taller |
| Pantalla del taller | `app/src/routes/taller/` | Estado de Rust, «Preparar el taller», editor de texto, «Compilar y probar» y resultado de cada prueba con los textos de 6.10.4 |
| Pruebas | `crates/taller/tests/criterios_s2.rs` | Los criterios de S2. La CI las pasa en Linux y en Windows (trabajo `taller-windows`) |

### Criterios medidos

| Criterio (tabla 6.13) | Equipo de desarrollo | Windows Sandbox limpio | ¿Cumple? |
|---|---|---|---|
| Compila y ejecuta un «hola» sin Build Tools | Sí, compila en 145 ms | Sí, compila en 1,6 s la primera vez | Sí |
| Un bucle infinito se corta en ≤ 2 s | 1,88 s, y la prueba siguiente se ejecuta | 1,87 s | Sí |
| Una salida de 10 MB se recorta a 64 KB | 65 536 bytes guardados, «salida demasiado larga» | Igual | Sí |
| Un `panic!` en la prueba 3 no oculta la 4 y su mensaje llega entero | La 4 pasa; el mensaje de dos líneas llega completo, con su línea | Igual | Sí |
| Una recursión sin fin da «pila agotada» | `Trap::StackOverflow` → «pila agotada» | Igual | Sí |
| `include_str!("C:/Windows/win.ini")` se rechaza con mensaje claro | «Línea 2: `include_str!` lee archivos o variables al compilar…» | Igual | Sí |
| Una bomba de memoria se detiene | `vec![1u8; 1 << 30]` → «sin memoria» (64 MB) | Igual | Sí |
| Instalador ≤ 60 MB con el programa ≤ 25 MB (K71) | Instalador NSIS: **4,7 MB**. Programa: **21,3 MB** | Se instala en 1,2 s y abre su ventana (28 MB de memoria) | Sí |
| Nombres de la API de wasmtime 48 LTS confirmados | Ver «Lo que el plan tiene que ajustar» | | Sí |
| Recorrido completo: instalar `rustup` con el juego abierto, «Preparar el taller» y compilar sin reiniciar | | Un proceso arrancado **antes** de instalar Rust, con un `PATH` sin `.cargo`, pasa de `SinRust` a `FaltaObjetivo` sin reiniciar. «Preparar el taller» (`rustup target add wasm32-wasip1`) tarda 6 s y queda `Listo` | Sí |
| Nombre de la variable que impide a `rustup` instalar en mitad de una compilación | `RUSTUP_AUTO_INSTALL=0`, comprobado en el código de rustup (`src/config.rs`: cualquier valor distinto de `"0"` lo permite) | | Sí |

**Plan B** (wasmi): no hace falta, porque el programa ocupa 21,3 MB y el límite es 25.

### Lo que el plan tiene que ajustar

1. **`win32job` 2.1 no basta.** Solo expone el *working set*, «matar al cerrar», la prioridad y la
   afinidad. No permite limitar la memoria total del trabajo (`JOB_OBJECT_LIMIT_JOB_MEMORY`) ni el
   número de procesos (`JOB_OBJECT_LIMIT_ACTIVE_PROCESS`). El taller usa `windows-sys` 0.61.2
   directamente, con unas 40 líneas de `unsafe` revisadas en `compilar.rs`. Hay que quitar `win32job`
   de 6.3.1.
2. **wasmtime 48: los nombres confirmados.**
   - Combustible: `Config::consume_fuel` y `Store::set_fuel`.
   - Época: `Config::epoch_interruption`, `Store::set_epoch_deadline`, `Store::epoch_deadline_trap` y
     `Engine::increment_epoch`.
   - Tuberías: `wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe}`.
   - Límites: `StoreLimitsBuilder`.
   - Contexto WASI p1: `WasiCtxBuilder::build_p1` y `wasmtime_wasi::p1::add_to_linker_sync`.
   - Errores de la instancia: `Trap::{StackOverflow, Interrupt, OutOfFuel}` e `I32Exit`.
   - La *feature* `p1` de `wasmtime-wasi` arrastra `component-model` y `async` de wasmtime. Aun así,
     el programa cabe.
3. **No hay que contar épocas: hay que mirar la hora real.** Con 20 épocas de 100 ms el corte
   llegaba a los 2,13 s, y con 19 a los 1,88 s en este equipo, pero a los 2,02 s en la CI de GitHub
   tras fusionar S2: si el equipo va cargado, el hilo del reloj se despierta tarde. Desde S5, la
   época avanza cada 20 ms y en cada aviso un `epoch_deadline_callback` compara el tiempo real con
   1,8 s (`UpdateDeadline::Interrupt` o `Continue(1)`). El bucle infinito se corta a los 1,82 s.
4. **La salida llena no hace entrar en pánico al programa.** En wasmtime-wasi 48, cuando la tubería
   se llena, la escritura falla y la instancia termina con error. El taller lo reconoce porque hay
   64 KB de salida, y no porque haya un `panic!`.
5. **La bomba de memoria se reconoce por el mensaje de Rust** («memory allocation of N bytes failed»)
   y no por el tipo de error de wasmtime.
6. **Cualquier ejecutable auxiliar que se reparta tiene que enlazar el CRT estático**
   (`-C target-feature=+crt-static`). Un Windows limpio no trae `VCRUNTIME140.dll`, y el programa de
   prueba no arrancó hasta compilarlo así. La app de Tauri ya lo enlaza estático.
7. **`rustup-init -y` sin Visual Studio no se para:** avisa con «installing msvc toolchain without
   its prerequisites» y sigue. La guía de 6.10.1 (opción 3) vale para quien lo instala a mano.
8. **Windows Sandbox necesita `<vGPU>Disable</vGPU>` en este equipo.** Si no, la sesión se corta con
   el error 0x80072746 al arrancar. Lo dice la plantilla `.wsb` de `herramientas/sandbox/`.
9. **Pendiente, sin ser criterio de S2:**
   - el texto de «firma cambiada»;
   - varios archivos (`[[archivo]]`);
   - el arnés de `should_panic` (S10);
   - `comprobar_codigo` con `--emit=metadata`;
   - `on_navigation` y `tauri-plugin-opener`;
   - los tipos TypeScript del taller generados desde Rust (hoy copiados en `app/src/lib/taller.ts`).

   Además, el proceso `rustc` se mete en el Job Object justo después de lanzarlo. En ese instante
   todavía no ha lanzado el enlazador, pero si se quiere cerrar del todo, habría que crearlo
   suspendido.

---

## S1. Esqueleto de punta a punta

**Rama:** `h0/s1-esqueleto`. **Equipo:** el de desarrollo (Windows 11 Pro, Rust 1.100.0, Node 24.22.1).

### Qué se ha construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| *Workspace* | `Cargo.toml` raíz | El paquete del juego de terminal sigue igual. Se añade `[workspace]` con `default-members = ["."]`, el perfil `wasm` y `rust-toolchain.toml` (1.100.0 con los dos *targets* WASM) |
| `nucleo` | `crates/nucleo/` | Rust puro: una partida con dos retos «¿Compila?», `despachar(accion, ahora)`, la vista sin soluciones y las fichas de código con el analizador léxico real de `rustc` (`ra-ap-rustc_lexer` =0.190.0). Tiene 8 pruebas y un ejemplo en la documentación |
| `nucleo-web` | `crates/nucleo-web/` | Fachada con `wasm-bindgen` =0.2.130. Los tipos de TypeScript se generan con `tsify` 0.5.8 usando `Ts<T>`, sin `serde_json` intermedio (*feature* `js`, `serde-wasm-bindgen`) |
| `xtask` | `xtask/` | `cargo xtask wasm [--desarrollo]` compila y genera `app/src/lib/nucleo/generado/`. `cargo xtask medir` compara el peso con brotli con el presupuesto, también con la superficie completa |
| Interfaz | `app/` | SvelteKit 3.5.3 en modo SPA (`adapter-static` con respaldo `index.html`), Svelte 5.61.1 y TypeScript 6.0.3. La página pinta el reto, deja responder o pulsar «No lo sé todavía» y muestra el veredicto y la explicación |
| Escritorio | `escritorio/` | Tauri 2.13.1 con la misma web. Un comando `nucleo_listo` mide el arranque. CSP propia y permisos mínimos (`core:default`) |
| CI | `.github/workflows/ci.yml` | Dos trabajos: Rust (terminal, etapas y núcleo) y web (WASM dentro del presupuesto, `svelte-check` y compilación) |

### Criterios medidos

| Criterio (tabla 6.13) | Resultado | ¿Cumple? |
|---|---|---|
| `cargo run` en la raíz sigue lanzando el juego de terminal | Arranca la pantalla de título del juego de terminal | Sí |
| `cargo run --example etapa01_hola` sigue funcionando | Imprime lo de siempre. Las 14 etapas compilan (`cargo build --examples`) | Sí |
| Cambiar un campo en Rust hace fallar `svelte-check` | Al renombrar `explicacion` a `texto_del_escribano` en `Evento::ExplicacionLista`, `svelte-check` da 1 error en `+page.svelte`, línea 97. Revertido | Sí |
| Recarga de un componente < 1 s | **61 ms** desde guardar `+page.svelte` hasta ver el cambio en el navegador (medido con un `MutationObserver`) | Sí |
| Un cambio en Rust visible en la interfaz ≤ 10 s | **1,2 s** desde guardar `contenido.rs` hasta ver el texto nuevo, con `cargo xtask wasm --desarrollo` lanzado a mano. Con un vigilante como `bacon` o `watchexec`, se suma su tiempo de detección | Sí |
| WASM ≤ 200 KB con brotli, con el *lexer* de `rustc`, perfil `wasm` | **70,7 KB** con brotli (303,8 KB sin comprimir), sin `wasm-opt` | Sí, con margen |
| WASM con la superficie completa, medido y anotado | **87,6 KB** con brotli (642,7 KB sin comprimir) con todas las variantes de `Accion` y `Evento` de 6.5.2 (*feature* `superficie-completa`). No incluye todavía todos los campos de `Partida` | Medido (parcial) |
| Tauri arranca | `escritorio.exe` abre la ventana «Revientacajas» y avisa de que el núcleo está listo a los **653 ms** de arrancar. Usa 29 MB de memoria. El ejecutable de publicación pesa 8,4 MB | Sí |

**Plan B** (`ts-rs` o Leptos): no hace falta.

### Lo que el plan tiene que ajustar

1. **SvelteKit 3 ya no tiene `$lib`.** La carpeta `src/lib` se importa con `#lib/...`, con *subpath
   imports* de Node (`"imports": { "#lib/*": "./src/lib/*" }` en `app/package.json`), y la
   configuración va en `vite.config.ts` dentro de `sveltekit({...})`, sin `svelte.config.js`. Donde
   el plan diga `$lib`, debería decir `#lib`.
2. **`tsify`: usar `Ts<T>`, no `into_wasm_abi` ni `from_wasm_abi`.** Están desaconsejados en 0.5.8
   porque, si falla la conversión, se pierde memoria del WASM. Con `Ts<T>`, el error llega como un
   `Result` normal.
3. **`ra-ap-rustc_lexer` se importa con otro nombre.** Se declara como
   `rustc_lexer = { package = "ra-ap-rustc_lexer", version = "=0.190.0" }`. Ya existe la 0.191.0;
   seguimos en la versión fijada.
4. **La CSP de la web y de Tauri necesita `'wasm-unsafe-eval'` en `script-src`** para instanciar el
   WASM. Habrá que tenerlo en cuenta en la CSP de 6.11.
5. **`wasm-opt` no está instalado.** El plan lo usa solo para la versión que se publica. Sin él ya
   cabemos de sobra. Se medirá cuando entre en la compilación de publicación.
6. **`tauri-build` va por la 2.8.1**, que es la compatible con Tauri 2.13.1. El plan no la fijaba.

### Cómo probarlo en tu equipo

```powershell
cargo xtask wasm --desarrollo
```

```powershell
npm install --ignore-scripts --prefix app
```

```powershell
npm run dev --prefix app
```

Abre `http://localhost:5173`. Para la app de escritorio, desde la raíz del repositorio:

```powershell
app\node_modules\.bin\tauri dev
```
