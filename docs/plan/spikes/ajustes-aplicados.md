# Ajustes de H0 aplicados al plan maestro

Seguimiento de los 146 ajustes que dejaron los doce *spikes* de H0 en el [informe](informe.md)
(apartados «Lo que el plan tiene que ajustar»). Se aplicaron el 21-12-2026 y forman la versión 1.6 de
[`PLAN_MAESTRO.md`](../../PLAN_MAESTRO.md). La 1.7, del mismo día, añade tus respuestas a lo que quedó
abierto; esta tabla ya las recoge.

- **Ninguna decisión tuya anterior cambia** (U, FP y K). El [canon](../canon.md) pasa a la versión 1.6
  solo con lo que aprobaste (e.12).
- Los datos que salen de una prueba llevan `[medido en Sn]` o `[verificado en Sn]`.
- La desviación del criterio 4 de H0 (el código de los *spikes* entró en `main`) está en 7.4.2 y 7.8.1.
- Donde un ajuste también tocaba una sección de detalle, se cambió allí. Las tres propuestas de
  arquitectura descartadas no se tocaron.

## Recuento

| *Spike* | Ajustes | Aplicado | Pregunta para el usuario | Conflicto con el canon | No aplica |
|---|---|---|---|---|---|
| [S1. Esqueleto de punta a punta](informe.md#s1-esqueleto-de-punta-a-punta) | 6 | 6 | 0 | 0 | 0 |
| [S2. Taller en un Windows limpio](informe.md#s2-taller-en-un-windows-limpio) | 9 | 9 | 0 | 0 | 0 |
| [S3. Motor didáctico](informe.md#s3-motor-didáctico) | 13 | 13 | 0 | 0 | 0 |
| [S4. Editor](informe.md#s4-editor) | 13 | 13 | 0 | 0 | 0 |
| [S5. Contenido](informe.md#s5-contenido) | 12 | 12 | 0 | 0 | 0 |
| [S6. Arte y apertura](informe.md#s6-arte-y-apertura) | 13 | 12 | 1 | 0 | 0 |
| [S7. Despliegue](informe.md#s7-despliegue) | 18 | 17 | 0 | 0 | 1 |
| [S8. Tema y accesibilidad](informe.md#s8-tema-y-accesibilidad) | 10 | 9 | 0 | 0 | 1 |
| [S9. Pruebas del escritorio de extremo a extremo](informe.md#s9-pruebas-del-escritorio-de-extremo-a-extremo) | 11 | 10 | 1 | 0 | 0 |
| [S10. Taller ampliado](informe.md#s10-taller-ampliado) | 10 | 10 | 0 | 0 | 0 |
| [S11. Regresión visual y tipografía](informe.md#s11-regresión-visual-y-tipografía) | 12 | 11 | 0 | 0 | 1 |
| [S12. Datos de uso](informe.md#s12-datos-de-uso) | 19 | 19 | 0 | 0 | 0 |
| **Total** | **146** | **141** | **2** | **0** | **3** |

«Aplicado» quiere decir que el plan ya lo recoge, no que el código esté hecho. Antes de tus
respuestas eran 136 aplicados, 6 preguntas, 1 conflicto y 3 que no aplican.

## Tus respuestas (21-12-2026)

Anotadas en [`decisiones.md`](../decisiones.md), «Revisión 1.7». En el plan llevan la marca
[usuario rev. 1.7].

| Ajuste | Pregunta | Respuesta |
|---|---|---|
| S3.9 | Movimiento reducido del sistema | Empieza en Reducidas (canon d.14) |
| S6.4 | Apertura corta | Una secuencia propia; hasta que esté, los fotogramas 1 a 5 |
| S6.10 | Luz de día de la caja | **Pendiente:** la decides al verla en pantalla ([guía](s6-revision.md)) |
| S6.11 | Tono del dial | Se baja la exposición del marfil en Blender |
| S11.1 | Notas a lápiz | Un archivo aparte de unos 22 KB, con la primera lámina que las use |
| S11.2 | Cursivas de Archivo y Besley | No se cargan: basta la inclinada |
| S10.5 | Etapas 09 a 14 en T14 | El límite cuenta solo el código (canon d.17) |
| S10.7 | El atraco de la fase 6 | Todos los turnos de una vez |
| S9.6 | Recordatorio de repaso (U17) | **Pendiente:** la decides al empezar H2 |
| S5.6 | Columnas de los retos | 60 sin aviso y 72 como máximo, como `xtask` (canon d.17) |
| S8.1 | Colores del granate | `granate-texto` y `sobre-granate`, en el canon d.13 |
| S12.2 | Forma del `id` de distrito | `[0-9]` también en K115 |

## Tabla de seguimiento

La columna «Apartado del plan» dice dónde está el cambio; si no se aplicó, qué apartado toca. Las
secciones de detalle son las de [`secciones/`](../secciones/).

### S1. Esqueleto de punta a punta

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S1 | 1 | `$lib` pasa a `#lib` y la configuración va en `vite.config.ts` | 6.3.2, 6.9.9 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S1 | 2 | `tsify`: usar `Ts<T>` | 6.3.1 | — | Aplicado | — |
| S1 | 3 | `ra-ap-rustc_lexer` se importa como `rustc_lexer` | 6.3.1 | — | Aplicado | — |
| S1 | 4 | `'wasm-unsafe-eval'` en la CSP | 6.11.1 | — | Aplicado | Unido a S7.1 |
| S1 | 5 | `wasm-opt` no está instalado | 6.3.3 | — | Aplicado | Se medirá en la compilación de publicación |
| S1 | 6 | `tauri-build` 2.8.1 | 6.3.1 | — | Aplicado | — |

### S2. Taller en un Windows limpio

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S2 | 1 | `windows-sys` en lugar de `win32job` | 6.3.1 | [arquitectura](../secciones/arquitectura-decision.md) | Aplicado | — |
| S2 | 2 | Nombres confirmados de wasmtime 48 | 6.3.1, 6.10.5, 6.15 | — | Aplicado | — |
| S2 | 3 | Cortar por la hora real (1,8 s) y no por épocas | 4.6.4, 4.11.6, 6.10.5 | [arquitectura](../secciones/arquitectura-decision.md), [UX](../secciones/ux-pantallas-y-componentes.md) | Aplicado | También el tiempo que ve quien juega |
| S2 | 4 | La salida llena termina la instancia, sin pánico | 6.10.5 | — | Aplicado | — |
| S2 | 5 | La bomba de memoria se reconoce por el mensaje | 6.10.5 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S2 | 6 | CRT estático en los ejecutables auxiliares | 6.10.5 | — | Aplicado | — |
| S2 | 7 | `rustup-init -y` no se para sin Visual Studio | 6.10.1 | — | Aplicado | — |
| S2 | 8 | `<vGPU>Disable</vGPU>` en la plantilla `.wsb` | 6.13, 7.3 | — | Aplicado | En la fila de FP8 y en la de S2 (6.13) |
| S2 | 9 | Lo que S2 deja pendiente | 6.10.4, 6.10.5, 6.13, 7.5.1 | — | Aplicado | Repartido en los paquetes TA01 a TA03 |

### S3. Motor didáctico

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S3 | 1 | `aplicar` devuelve un `Fallo` con la escena | 6.9.1 | [arquitectura](../secciones/arquitectura-decision.md), [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S3 | 2 | Una línea sin paso no puede nombrar un pase | 6.8.2, 6.9.8 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | Regla de validación nueva |
| S3 | 3 | Las taquillas no caben siempre de tres en tres | 6.9.6 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S3 | 4 | La consigna no se mueve: se reserva el alto mayor | 6.9.6 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S3 | 5 | E0597: la línea principal es la del préstamo | 6.9.4, 6.9.7 | — | Aplicado | — |
| S3 | 6 | `usar` no crea un pase temporal | 6.9.3, 6.9.11 | — | Aplicado | — |
| S3 | 7 | Asignar no alarga un pase | 6.9.3, 6.9.4 | — | Aplicado | — |
| S3 | 8 | Formato del guion (`lineas_sin_paso`, `mutable`, `tapado`) | 6.9.2, 6.9.3, 6.9.8 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S3 | 9 | Qué nivel toca con `prefers-reduced-motion` | 5.7.5, 7.13 | — | Aplicado | Reducidas, como ya decía el plan [usuario rev. 1.7]. Falta corregir la lámina (VI01) |
| S3 | 10 | Peso del WASM: 116,6 y 132,4 KB | 6.12.1 | — | Aplicado | — |
| S3 | 11 | `medir-editor.mjs` cuenta el *runtime* de Svelte | 6.12.1, 7.5.1 | — | Aplicado | En el plan. El guion es código: tarea de CI05 |
| S3 | 12 | Integración con `xtask contenido` | 7.5.1 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | En los paquetes del motor y de `xtask` |
| S3 | 13 | Lo que S3 deja pendiente | 6.9.9, 7.5.1 | — | Aplicado | En los paquetes del motor |

### S4. Editor

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S4 | 1 | AltGr y `Mod-Alt-\`: `sinChoquesConAltGr` | 6.5.9 | — | Aplicado | — |
| S4 | 2 | Paquetes de CodeMirror y `@types/node` | 6.3.2 | [arquitectura](../secciones/arquitectura-decision.md) | Aplicado | — |
| S4 | 3 | `column_start` cuenta puntos de código | 6.5.9 | — | Aplicado | — |
| S4 | 4 | `tagHighlighter` en lugar de `HighlightStyle` | 4.12.4, 6.5.8 | [arquitectura](../secciones/arquitectura-decision.md), [UX](../secciones/ux-pantallas-y-componentes.md) | Aplicado | — |
| S4 | 5 | `CodigoLeible` cuesta 39,4 KB | 6.12.1, 7.5.1 | — | Aplicado | El dato y los dos caminos. Se decide en AP10, como propone S4 |
| S4 | 6 | `setTabFocusMode` confirmado | 4.12.4, 4.17 | [UX](../secciones/ux-pantallas-y-componentes.md) | Aplicado | — |
| S4 | 7 | `indentUnit` a 4 | 4.12.4, 6.5.9 | [UX](../secciones/ux-pantallas-y-componentes.md) | Aplicado | — |
| S4 | 8 | Subrayado y marcas sin SVG en `data:` | 6.5.9, 6.11.1 | — | Aplicado | — |
| S4 | 9 | K87 vale para las fichas, no para los marcos | 4.12.4, 5.3.6 | — | Aplicado | Aclaración: K87 no cambia |
| S4 | 10 | Ficha del Escribano para `´` | 6.8.6 | — | Aplicado | — |
| S4 | 11 | `--mode` propio para el perfil `desarrollo` | 6.3.3 | — | Aplicado | — |
| S4 | 12 | Los tres navegadores en cada PR, de momento | 7.6.1 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | — |
| S4 | 13 | Lo que S4 deja pendiente | 7.5.1 | — | Aplicado | En los paquetes de AP10 y del taller |

### S5. Contenido

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S5 | 1 | Solo los tipos compilados van en `nucleo` | 6.6.9, 7.5.1 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S5 | 2 | Cada TOML empieza por `#:schema` | 6.4.1, 6.5.11, 6.6.1 | [arquitectura](../secciones/arquitectura-decision.md), [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S5 | 3 | Los mensajes de Taplo están en inglés | 6.8.2 | — | Aplicado | — |
| S5 | 4 | Esquema del borrador 7 | 6.3.1, 6.6.9 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S5 | 5 | Instantáneas `.snap` de `insta` | 6.6.1, 6.8.6, 6.8.7 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S5 | 6 | 72 columnas como máximo permitido | 6.6.3, 6.8.2 | — | Aplicado | El canon d.17 pasa a decir lo mismo que `xtask` [usuario rev. 1.7] |
| S5 | 7 | `rustup component add rustfmt` en la CI | 6.3.3, 6.4.1, 6.4.2, 6.8.7 | — | Aplicado | — |
| S5 | 8 | Qué se compila en nativo y qué necesita | 6.8.3 | — | Aplicado | — |
| S5 | 9 | T07 y los tipos sin `Display` | 6.6.8 | — | Aplicado | — |
| S5 | 10 | «ala norte» y «ala sur» están prohibidas | 6.6.8, 6.9.12 | [temario](../secciones/pedagogia-temario.md) | Aplicado | Cambiadas en el ejemplo R06.51 y en el temario |
| S5 | 11 | Versiones de `toml`, `schemars`, `insta`, `regex` y otras | 6.3.1 | — | Aplicado | — |
| S5 | 12 | Lo que queda para XT02 | 7.5.1 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | — |

### S6. Arte y apertura

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S6 | 1 | Nombre `comun_caja-fuerte-frontal` | 5.10.9 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S6 | 2 | Qué zona mide cada objetivo de color | 5.10.8, 5.10.9 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S6 | 3 | AVIF con `speed = 4`; 458 y 456 KB | 5.7.4, 5.10.10, 5.12.1 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | El 493 solo queda en la tabla comparativa de la prueba previa |
| S6 | 4 | La apertura corta, con los fotogramas 1 a 9 | 4.7.5, 5.7.4, 5.12.1, 7.13 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | De otra forma: una secuencia propia [usuario rev. 1.7]. Se hace en A303 |
| S6 | 5 | Calentar el lienzo y pedir los fotogramas a la vez | 5.7.4, 5.14.3, 6.12.3 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S6 | 6 | El respaldo WebP pasa de 500 KB a 2x | 5.14.1, 5.14.4, 7.6.9 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | El presupuesto se mide en AVIF |
| S6 | 7 | `convertir` no reescribe lo que no cambia | 5.10.1, 5.10.9 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S6 | 8 | Biblioteca enlazada: dos cosas de la API | 5.10.3 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S6 | 9 | Tinta del dial: citar el token `tinta-esfera` | 5.10.4 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S6 | 10 | Luz de día: 3400 K y 45 W | 4.7.5, 5.10.5, 7.13 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Pregunta para el usuario | La decides al ver la caja en pantalla. Mientras tanto, esos valores |
| S6 | 11 | El tono del dial frente al fotograma 01 | 5.16, 7.5.1, 7.13 | — | Aplicado | Se corrige en Blender [usuario rev. 1.7]. Se hace en A303 |
| S6 | 12 | El móvil medio queda como pendiente; Threlte, sin probar | 6.13 | — | Aplicado | — |
| S6 | 13 | Git LFS no hace falta todavía | 5.10.1, 5.15, 6.4.1, 7.8.7, 7.10 | [arquitectura](../secciones/arquitectura-decision.md), [arte y audio](../secciones/arte-y-audio-produccion.md), [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | Umbral: un `.blend` de más de 5 MB |

### S7. Despliegue

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S7 | 1 | La CSP de `_headers` rompía la web | 6.11.1 | [arquitectura](../secciones/arquitectura-decision.md) | Aplicado | — |
| S7 | 2 | `manifiesto.json` con `no-cache` | 6.11.1 | — | Aplicado | — |
| S7 | 3 | El respaldo de la SPA responde 200 a lo que no existe | 6.11.1 | — | Aplicado | — |
| S7 | 4 | El *service worker* en SvelteKit 3 | 6.11.1 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S7 | 5 | H1 sin *service worker*, con el código dentro | 6.11.1, 7.5.1 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S7 | 6 | Cómo se encienden y apagan las URL de versión | 6.11.1, 6.15 | — | Aplicado | — |
| S7 | 7 | El primer despliegue va por `vista-previa` | 6.11.5 | — | Aplicado | Como se hizo en S7 |
| S7 | 8 | Qué es «4G» | 5.14.1, 6.12.1, 7.6.9 | — | Aplicado | Marcado como propuesta de S7 |
| S7 | 9 | La prueba de Safari dura más de un día | 6.5.7, 6.13 | — | Aplicado | — |
| S7 | 10 | `manifest.webmanifest` no existe todavía | 6.5.7 | — | Aplicado | Consta como tarea de la interfaz |
| S7 | 11 | Dependabot para `deploy/cloudflare` | 6.11.4, 7.5.1 | — | Aplicado | En el plan. El archivo no existe todavía |
| S7 | 12 | `web.yml` no usa cachés | 6.11.4 | — | Aplicado | — |
| S7 | 13 | `ci.yml` sin SHA y sin el trabajo `sensibles` | 6.11.4, 7.5.1 | — | Aplicado | En el plan. Falta hacerlo en el flujo |
| S7 | 14 | Borrar las muestras de S7 de `static/` | — | — | No aplica | Es código, no plan. Va en los seguimientos |
| S7 | 15 | El WebKit de Playwright no reproduce audio en Windows | 5.13.8, 7.6.4 | — | Aplicado | — |
| S7 | 16 | Salida nula de PulseAudio en la CI | 5.13.7, 5.13.8, 7.6.4 | — | Aplicado | También: sin salida de sonido no hay error a la vista |
| S7 | 17 | Subdominio `workers.dev` como paso previo | 6.11.5 | — | Aplicado | — |
| S7 | 18 | `X-Robots-Tag: noindex` lo pone Cloudflare | 6.11.5, 6.15 | — | Aplicado | — |

### S8. Tema y accesibilidad

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S8 | 1 | Tokens `granate-texto` y `sobre-granate` | 5.3.3, 6.5.8 | — | Aplicado | También en el canon d.13 [usuario rev. 1.7] |
| S8 | 2 | Los semánticos, medidos también sobre su fondo | 5.3.4 | — | Aplicado | — |
| S8 | 3 | `tokens.css` solo lleva variables; tokens nuevos | 6.5.8 | — | Aplicado | — |
| S8 | 4 | `tema-inicial.js` son unas 60 líneas | 5.3.11, 6.5.8 | — | Aplicado | — |
| S8 | 5 | `--escala-texto`, solo en la raíz | 4.12.4, 5.4.3 | [UX](../secciones/ux-pantallas-y-componentes.md) | Aplicado | — |
| S8 | 6 | Leer el color ya resuelto, no la variable | 6.5.8 | [arquitectura](../secciones/arquitectura-decision.md) | Aplicado | — |
| S8 | 7 | El destello solo se comprueba en una compilación | 6.5.8, 7.4.4, 7.6.4 | — | Aplicado | — |
| S8 | 8 | Lo que S8 no hace | 6.5.8 | — | Aplicado | Asignado a sus paquetes |
| S8 | 9 | `@axe-core/playwright` 4.14.1 | 6.3.2 | — | No aplica | 6.3.2 ya lo fijaba. Faltaba en `app/package.json`, y S8 lo añadió |
| S8 | 10 | Partir palabras largas al 200 % | 5.4.3 | — | Aplicado | — |

### S9. Pruebas del escritorio de extremo a extremo

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S9 | 1 | La variable de WebView2 que abre el puerto | 6.10.3, 6.10.8 | — | Aplicado | — |
| S9 | 2 | La ventana se crea en el código | 6.10.3 | — | Aplicado | — |
| S9 | 3 | Nunca `opener:default` | 6.10.3 | — | Aplicado | — |
| S9 | 4 | Versiones de los *plugins* de Tauri | 6.3.1, 6.3.2 | — | Aplicado | — |
| S9 | 5 | Playwright por CDP y la *feature* `depuracion-remota` | 6.11.4, 7.5.1, 7.6.1 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | — |
| S9 | 6 | En escritorio el *plugin* no programa avisos | 3.15, 6.15, 7.12.3, 7.13 | — | Pregunta para el usuario | El hecho está en el plan. U17 la decides al empezar H2 |
| S9 | 7 | Fijar `mainBinaryName` antes de la primera versión | 6.11.3, 7.5.1 | — | Aplicado | — |
| S9 | 8 | El ejecutable pesa 22,9 MB | 6.10.5, 6.11.3 | — | Aplicado | — |
| S9 | 9 | La versión de Rust depende de la carpeta de trabajo | 6.10.3 | — | Aplicado | — |
| S9 | 10 | «Carga una partida», cuando existan los comandos | 7.5.1, 7.6.4 | — | Aplicado | — |
| S9 | 11 | El núcleo, listo a los 400 ms | 6.12.1, 7.6.9 | — | Aplicado | — |

### S10. Taller ampliado

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S10 | 1 | Texto exacto de `os error 44` y `os error 63` | 2.8 | — | Aplicado | — |
| S10 | 2 | Cómo se hace el arnés propio | 6.10.4, 7.5.1 | [motor](../secciones/motor-de-retos-y-contenido.md) | Aplicado | — |
| S10 | 3 | `syn` 3.0.10 y sus *features* | 6.3.1 | — | Aplicado | — |
| S10 | 4 | `syn` suma 2,1 MB | 6.10.5 | — | Aplicado | K71 no cambia |
| S10 | 5 | El módulo `azar` y las etapas 05 a 14 | 2.4.3, 2.13, 6.6.8, 6.10.5, 6.15, 7.2.5, 7.13 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | El límite de T14 cuenta solo el código [usuario rev. 1.7] |
| S10 | 6 | `preopened_dir` en wasmtime-wasi 48 | 2.13, 6.10.8 | — | Aplicado | — |
| S10 | 7 | Un atraco, una instancia con todos los turnos | 2.8, 6.10.8, 7.13 | [arquitectura](../secciones/arquitectura-decision.md), [temario](../secciones/pedagogia-temario.md) | Aplicado | Todos los turnos de una vez [usuario rev. 1.7] |
| S10 | 8 | Varios archivos, nombre de la biblioteca y barras de Windows | 2.8, 6.6.6, 6.8.5, 6.10.5 | — | Aplicado | — |
| S10 | 9 | Comandos de Tauri que faltan | 6.10.3, 7.5.1 | — | Aplicado | — |
| S10 | 10 | `.wsb` sin `--` en los comentarios; `.ps1` con BOM | 6.13 | — | Aplicado | En la fila de S2 |

### S11. Regresión visual y tipografía

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S11 | 1 | Recursive recortada a 39 KB | 5.4.3, 6.12.1, 7.13 | [dirección](../secciones/direccion-creativa.md) | Aplicado | Las notas a lápiz van en un archivo aparte de unos 22 KB [usuario rev. 1.7] |
| S11 | 2 | Las cursivas de Archivo y Besley no caben | 5.4.2, 6.12.1, 7.13 | [dirección](../secciones/direccion-creativa.md) | Aplicado | No se cargan: basta la inclinada [usuario rev. 1.7] |
| S11 | 3 | El cero con barra, como glifo | 5.4.2 | [dirección](../secciones/direccion-creativa.md) | Aplicado | — |
| S11 | 4 | `font-display: swap` y precarga | 5.4.2 | — | Aplicado | — |
| S11 | 5 | Comprobar que cada familia está `loaded` | 7.6.5 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | — |
| S11 | 6 | Fijar `Date` y no el reloj de Playwright | 7.6.5 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | — |
| S11 | 7 | Fallo de `Escenario` antes de 320 ms | 7.5.1 | — | Aplicado | Como tarea del paquete. El arreglo es código de H1 |
| S11 | 8 | Noche y día a la vez necesitan `iframe` | 5.3.11 | — | Aplicado | — |
| S11 | 9 | Tolerancia 0 hasta la primera falsa alarma | 7.6.5, 7.10 | [hoja de ruta](../secciones/hoja-de-ruta.md) | Aplicado | — |
| S11 | 10 | La CI compila Rust en el contenedor; falta la etiqueta | 7.5.1, 7.6.5 | — | Aplicado | — |
| S11 | 11 | Los TTF no se versionan | 5.10.11 | [arte y audio](../secciones/arte-y-audio-produccion.md) | Aplicado | — |
| S11 | 12 | Dos textos de S8 desfasados | — | — | No aplica | `tokens.toml` y `s8-revision.md` no son el plan. Va en los seguimientos |

### S12. Datos de uso

| *Spike* | N.º | Qué pedía | Apartado del plan | Sección de detalle | Estado | Motivo o detalle |
|---|---|---|---|---|---|---|
| S12 | 1 | H04: `tipo_reto` | 6.11.6 | — | Aplicado | — |
| S12 | 2 | `[0-9]` en lugar de `\d` | 6.6.2 | — | Aplicado | También en K115 del canon [usuario rev. 1.7] |
| S12 | 3 | La marca de A17 tiene forma de id | 6.11.6, 7.4.4 | — | Aplicado | — |
| S12 | 4 | `build.cwd` es relativo a la carpeta de ejecución | 6.11.4, 6.11.6 | — | Aplicado | — |
| S12 | 5 | `worker-build` 0.9 descarga herramientas | 6.11.6 | — | Aplicado | — |
| S12 | 6 | `sesion` con `WITHOUT ROWID` | 6.11.6 | — | Aplicado | — |
| S12 | 7 | 49 hechos por sentencia, 6 sentencias por lote | 6.11.6 | — | Aplicado | — |
| S12 | 8 | Respuestas que faltaban en la tabla de rutas | 6.11.6 | — | Aplicado | — |
| S12 | 9 | El interruptor falla cerrado | 6.11.6 | — | Aplicado | — |
| S12 | 10 | Bytes por fila y sesiones al día | 6.11.6 | — | Aplicado | — |
| S12 | 11 | El pegamento de `worker-build` escribe en la consola | 6.11.6, 7.4.4 | — | Aplicado | — |
| S12 | 12 | `workers-rs` toca `cf` sin leer sus campos | 6.11.6, 7.4.4 | — | Aplicado | — |
| S12 | 13 | El borrado diario recorre `sesion` entera | 6.11.6 | — | Aplicado | — |
| S12 | 14 | `servicio-datos` se prueba en nativo | 6.4.2, 6.11.4, 7.6.2 | — | Aplicado | — |
| S12 | 15 | 48 KiB, y partir el lote por bytes | 5.14.1, 6.11.6, 6.12.1, 7.6.2, 7.6.9, 7.13 | — | Aplicado | — |
| S12 | 16 | Qué es el «modo de fallo» de una ruta | 6.11.4, 6.11.6 | — | Aplicado | — |
| S12 | 17 | Web Analytics estaba encendido | 6.11.5, 6.11.6 | — | Aplicado | — |
| S12 | 18 | El arranque en frío pasa de 10 ms | 6.11.6 | — | Aplicado | — |
| S12 | 19 | La latencia la pone D1 | 6.11.6 | — | Aplicado | — |

## Las copias de `maestro/`

Los siete capítulos iban por detrás del plan: no incluían las revisiones 1.1 a 1.5, así que aplicarles
solo estos ajustes no los habría igualado. Se han vuelto a copiar enteros desde `PLAN_MAESTRO.md`, y
por eso su diferencia en Git es mucho mayor que los ajustes. Lo que decían antes sigue en el historial.

## Seguimientos que son código

Salieron al aplicar los ajustes y no se han tocado, porque esta tarea era solo de documentos:

- `crates/memoria/tests/rustc.rs` (líneas 112 y 134) usa «ala norte», prohibido por b.10 del canon.
- `xtask/src/contenido/fuente.rs` (líneas 19 a 24): las formas de los ids usan `\d`; pasarlas a `[0-9]`
  (S12.2). `crates/datos-uso` ya lo hace.
- `Escenario.svelte`: el fallo al saltar en los primeros 320 ms (S11.7).
- La lámina de S3 con `prefers-reduced-motion`: tiene que empezar en Reducidas, con fundidos (S3.9).
- La secuencia propia de la apertura corta y el marfil del dial, en la receta de Blender; después,
  `Apertura.svelte` (S6.4 y S6.11).
- El archivo de la fuente de las notas a lápiz, con la primera lámina que las use (S11.1).
- El límite de T14 contando solo el código, en `crates/taller` (S10.5; TA04).
- `app/static/audio/prueba/` y `app/static/dev/s7.webmanifest`: borrarlos cuando no hagan falta (S7.14).
- `tokens.toml` (y el `tokens.css` que genera) y [`s8-revision.md`](s8-revision.md) dicen que las
  fuentes llegan en S11, y ya están (S11.12).
- `ci.yml`: fijar las acciones por SHA y añadir los trabajos `flujos` y `sensibles`; falta también
  `dependabot.yml` (S7.11 y S7.13).
- `medir-editor.mjs`: descontar los trozos que ya carga la entrada (S3.11).
