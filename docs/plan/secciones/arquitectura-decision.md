# Decisión de arquitectura: Revientacajas gráfico

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.
>
> Ajustada al canon 1.2 el 18-12-2026 (tarea FP3). Los cambios citan su conflicto (Knn, canon
> apartado e). Los datos de uso [usuario U04] y la publicación en el dominio principal [usuario U05]
> son posteriores a esta sección: en esos temas manda el plan maestro (6.11.5, 6.11.6 y 4.11.8).

> Sección del plan maestro de **Revientacajas: el golpe del siglo**, la versión gráfica para
> aprender Rust jugando.
>
> **Quién habla aquí:** un comité técnico imparcial que ha leído completas las tres propuestas
> candidatas, ha contrastado sus afirmaciones con fuentes primarias y con comprobaciones en el
> propio equipo del usuario, y decide.
>
> **Propuestas evaluadas:**
>
> - **A.** Rust de punta a punta con interfaz web: Leptos 0.8 + Trunk + Tauri 2
>   (`arquitectura-propuesta-rust-web.md`).
> - **B.** Motor de videojuegos Bevy 0.20 + egui (`arquitectura-propuesta-bevy.md`).
> - **C.** Híbrido: interfaz Svelte 5 + TypeScript y núcleo Rust a WebAssembly + Tauri 2
>   (`arquitectura-propuesta-hibrido.md`).
>
> **Fecha de verificación:** 16 de diciembre de 2026. Lo que el comité comprobó por su cuenta va
> marcado como **[verificado]**; lo que viene de una propuesta y no se pudo comprobar, como
> **[de la propuesta]**; las estimaciones, como **[estimación]**; y lo que se resuelve en un spike,
> como **[spike Sn]**.

---

## Índice

0. [La decisión en un minuto](#0-la-decisión-en-un-minuto)
1. [Comparativa ponderada](#1-comparativa-ponderada)
2. [ADR-001: decisión final](#2-adr-001-decisión-final)
3. [Stack definitivo y estructura del repositorio](#3-stack-definitivo-y-estructura-del-repositorio)
4. [Diseño de alto nivel](#4-diseño-de-alto-nivel)
5. [Retos de código real: escritorio, web y seguridad](#5-retos-de-código-real-escritorio-web-y-seguridad)
6. [Despliegue y CI/CD](#6-despliegue-y-cicd)
7. [Riesgos, mitigaciones y spikes iniciales](#7-riesgos-mitigaciones-y-spikes-iniciales)
8. [Anexo A: registro de verificación](#8-anexo-a-registro-de-verificación)
9. [Anexo B: errores encontrados en las propuestas](#9-anexo-b-errores-encontrados-en-las-propuestas)
10. [Anexo C: fuentes](#10-anexo-c-fuentes)

---

## 0. La decisión en un minuto

**Se elige la arquitectura C reforzada («C+»): interfaz web con Svelte 5 y TypeScript, y todo lo
que decide (reglas, corrección de retos, progreso, logros y el modelo de las visualizaciones de
memoria) en crates de Rust compilados a WebAssembly. La misma web se empaqueta como app de
escritorio con Tauri 2, que añade un taller local donde el código del jugador se compila con su
propio `rustc` y se ejecuta aislado en wasmtime.**

La regla que resume el reparto:

> **El juego piensa en Rust y se dibuja en la web.** Si algo puede estar *mal* (si una respuesta
> es correcta, cuánto botín se gana, qué logro salta, si un préstamo es ilegal, dónde va cada caja
> en el diagrama), vive en Rust y tiene una prueba. Si algo solo puede *verse* mal (un color, una
> curva de animación, un sonido), vive en Svelte.

| Pregunta | Respuesta |
|---|---|
| Ganadora | **C** (8,14 sobre 10 ponderado), por delante de **A** (7,60) y **B** (5,30). |
| ¿Qué se toma de las perdedoras? | De **A**: el motor didáctico en Rust (escenas, operaciones, comprobador de préstamos de juguete, disposición), la escalera de contribución, «Ver cómo está hecho», el taller con wasmtime. De **B**: los minijuegos didácticos, el único momento audaz («la apertura»), el repaso espaciado, el lexer real de `rustc` para comparar respuestas, no tocar el paquete raíz. |
| ¿Qué se descarta de la ganadora? | GSAP (licencia no libre e innecesario), Paraglide (un solo idioma), las trazas como fotos completas por paso, el subdominio de dos niveles (sin certificado), el script de tema en línea (choca con la CSP) y convertir el juego de terminal en cliente del núcleo. |
| Repositorio | El mismo `revientacajas`. El `Cargo.toml` raíz sigue siendo el juego de terminal y además declara un *workspace*. `src/` y `examples/` no se tocan; `cargo run` y `cargo run --example etapa07_struct_caja` siguen funcionando igual. |
| Contenido | TOML (retos, distritos, guiones, logros) + Markdown (el plan del Jefe), validados en CI con el `rustc` real y compilados a un JSON por distrito. El formato lo fija el motor (K74). |
| Web | Cloudflare Workers con archivos estáticos en `revientacajas.joseardiles.online`. **No compila código de nadie.** Los datos de uso opcionales los recibe un Worker aparte en `/datos/*` (plan maestro 6.11.6) [usuario U04]. |
| VM de Oracle | Se queda sirviendo el modo clásico de terminal en `revientacajas-terminal.joseardiles.online`. Nunca compila código. El calendario de la mudanza es el del plan maestro 6.11.2 y 6.11.5 [usuario U05]. |
| Escritorio | Instalador NSIS de Tauri (por usuario, sin administrador) en GitHub Releases, con actualizaciones firmadas. |
| Plan B | Si el spike S1 demuestra que la frontera Rust-TypeScript es inmanejable, se reescribe solo `app/` con Leptos (propuesta A); crates y contenido no cambian. |

---

## 1. Comparativa ponderada

### 1.1 Criterios y pesos

Los pesos salen del brief y del último mensaje del usuario («quiero una interfaz, quiero detalles,
quiero visuales... menús, barras de progreso, logros, configuraciones, modo noche, explicaciones
visuales, un buen juego»). Suman 100.

| # | Criterio | Peso | Por qué pesa eso |
|---|---|---|---|
| CA1 | Riqueza de UI, animación y sensación de juego | **12** | Es lo primero que pide el usuario: menús, barras, logros, detalles. |
| CA2 | Visualizaciones didácticas (propiedad, préstamos, pila y montón, tiempos de vida) | **12** | Es el corazón pedagógico: «explicaciones visuales». |
| CA3 | Editor de código | **8** | Imprescindible para «rellena el hueco», «arregla el error» y el reto final, pero el 80-90 % de los retos no necesita un editor completo. |
| CA4 | Web + escritorio | **10** | La web da alcance; el escritorio es el único sitio donde se compila código real. |
| CA5 | Velocidad para llegar a un MVP bonito | **14** | Un solo desarrollador que está aprendiendo, con ayuda de IA. Ver algo bonito pronto es lo que mantiene vivo el proyecto. |
| CA6 | Mantenibilidad (2-3 años, por un principiante con ayuda) | **10** | Rotura de APIs, dependencias, facilidad para encontrar ayuda. |
| CA7 | Valor pedagógico de la arquitectura | **10** | Mide solo lo que *cambia* entre opciones: que el propio código del juego sea un ejemplo de Rust legible. El valor pedagógico del *contenido* (tipos de reto, explicaciones, CI con `rustc`) es igual en las tres y no puntúa aquí. |
| CA8 | Accesibilidad | **10** | Público principiante; contraste AA, teclado, lector de pantalla, movimiento reducido. |
| CA9 | Rendimiento y tamaño | **6** | Importa en móvil y en la primera visita, pero ninguna opción es inviable. |
| CA10 | Riesgo técnico (10 = riesgo mínimo) | **8** | Probabilidad de quedarse atascado o de tener que rehacer. |

Una aclaración sobre CA7: el brief dice que el objetivo es **un videojuego que enseñe Rust**, «no un
juego que solo esté hecho en Rust». Por eso CA7 pesa lo mismo que la accesibilidad y no el doble.
El análisis de sensibilidad (1.4) muestra qué pasaría si pesara el doble.

### 1.2 Puntuación por celda (escala 1-10, con justificación)

| Criterio (peso) | A. Leptos + Tauri | B. Bevy | C. Svelte + núcleo Rust + Tauri |
|---|---|---|---|
| **CA1** UI y animación (12) | **8.** HTML, CSS, SVG y Web Animations desde Rust: cubre todo lo que pide el diseño. Pierde frente a C en ecosistema (no hay biblioteca de componentes accesibles ni utilidades de transición tan maduras) y obliga a escribir más a mano. | **7.** La mejor sensación de «videojuego» (luz, cámara, 3D), pero menús, formularios, listas y texto largo cuestan mucho más y quedan menos pulidos; dos sistemas de UI (`bevy_ui` + egui) con aspecto distinto. Las partículas GPU (`bevy_hanabi`) no funcionan en WebGL2 según su propio README. | **9.** DOM + CSS + transiciones de Svelte (`crossfade`, `flip`, `tween`, `spring`) + bits-ui + Threlte para el 3D puntual. Lo más maduro que existe para interfaces animadas. No es 10 porque los efectos de motor (post-procesado, partículas masivas) cuestan más que en Bevy. |
| **CA2** Visualizaciones didácticas (12) | **9.** SVG nítido, temas por variables CSS, y un modelo `Escena`/`Operacion` en Rust con comprobador de préstamos de juguete y disposición probada con instantáneas. La mejor ingeniería de las tres para que el diagrama no mienta. | **8.** Escenas animadas e interactivas nativas; los minijuegos (repartir llaves, estirar turnos) son su mejor idea. Pero el texto vive en un lienzo (no se amplía ni se lee con lector de pantalla en la web) y todo eso también se puede hacer con SVG y eventos de puntero. | **9.** SVG + Svelte, narración accesible y vista de tabla. Su modelo de datos (una foto completa por paso en TOML) es más frágil que el de A; con el motor de A dentro del núcleo (como se decide aquí) queda igual de sólido. |
| **CA3** Editor de código (8) | **7.** CodeMirror 6 por interoperabilidad (`wasm-bindgen` + ESM empaquetado con esbuild): funciona, pero es una isla de JavaScript con API manual y depende de un patrón que la guía oficial no cubre. | **4.** `egui_code_editor` fijado en la 0.4.2 porque `bevy_egui` 0.43 exige egui 0.36 mientras egui va por la 0.38.1 [verificado]. Riesgo real con AltGr y teclas muertas del teclado español; sin accesibilidad en la web; teclado móvil «áspero». Su plan B es... CodeMirror superpuesto. | **9.** CodeMirror 6 nativo: huecos editables, diagnósticos, tema con variables CSS, móvil, accesible; el teclado español lo resuelve el propio navegador. |
| **CA4** Web + escritorio (10) | **9.** El mismo `.wasm` corre en el navegador y en WebView2; Tauri 2 es maduro (instalador, actualizador, capacidades). | **6.** Mismo código en ambos y escritorio nativo directo, pero la web pesa 5-9 MB comprimidos [de la propuesta, sin medir], exige GPU y WebGL2, y obliga a esquivar el límite de 25 MiB por archivo de Cloudflare [verificado]. | **9.** La misma compilación de la web dentro de Tauri. La propuesta se restaba un punto porque la web no compila código real, pero eso es igual en las tres opciones (es una decisión de seguridad del brief), así que el comité lo normaliza. |
| **CA5** Velocidad hasta un MVP bonito (14) | **5.** Recompilación incremental de 4-15 s [estimación] por cada cambio en un componente, sin recarga en caliente real (el *hot-patch* con `dx` es una prueba de concepto que reinicia el estado). Componentes hechos desde cero. Mucho material de Leptos en internet es de la 0.6/0.7 y ya no vale. | **3.** Toda la UI se programa a mano en Rust, sin inspector del navegador; hay que escribir un renderizador de Markdown; compilaciones web de 20-60 s por cambio [de la propuesta]. | **8.** Vite recarga un componente en menos de un segundo sin perder el estado; componentes accesibles ya hechos; la lógica se prueba en nativo en segundos. Resta: dos cadenas de herramientas y la frontera WASM. |
| **CA6** Mantenibilidad (10) | **7.** Un solo lenguaje y tipos de punta a punta. Resta: Leptos antes de la 1.0 con la 0.9 en RC [verificado]; la guía de Tauri para Leptos dice estar al día solo para Leptos 0.6 [verificado]; pocas personas mantienen el núcleo del framework. | **5.** Bevy rompe API en cada versión (tres versiones en 2026); cadena de versiones en bloque `bevy → bevy_egui → egui → egui_code_editor`; crates de terceros que se quedan atrás. | **7.** Piezas muy usadas y fáciles de buscar. Resta: dos ecosistemas que actualizar; SvelteKit 3 acaba de mover su configuración y no admite TypeScript 7.0 [verificado]; la herramienta de WASM de Rust está en transición (sin `wasm-pack`). |
| **CA7** Valor pedagógico de la arquitectura (10) | **9.** Todo el juego es Rust y se puede enseñar («Ver cómo está hecho» en cada pantalla). No es 10: el código de Leptos (closures `move`, genéricos, macros) no es legible para un principiante hasta el final del temario; el Rust didáctico de verdad está en los crates puros, que existen igual en C. | **8.** Todo es Rust, pero el ECS (`Query<(&A, &mut B), With<C>>`) está lejos del Rust Book. | **6.** El núcleo, el motor didáctico, el taller y las herramientas son Rust «de libro», legibles desde el juego («Ver cómo está hecho», K11). La interfaz que se ve es TypeScript. |
| **CA8** Accesibilidad (10) | **9.** DOM semántico, `<dialog>` nativo, regiones `aria-live`, axe en CI. | **3.** En la web el lienzo es una caja negra: AccessKit no tiene adaptador web oficial en diciembre de 2026 [verificado]; solo hay proyectos de terceros. La capa espejo que propone cubre los retos de elegir, no el mapa, los minijuegos ni el editor. | **9.** DOM semántico, el compilador de Svelte avisa de errores de accesibilidad, bits-ui con roles correctos, axe en CI. |
| **CA9** Rendimiento y tamaño (6) | **7.** WASM de 300-400 KB comprimido [estimación]; Trunk no permite dividir el WASM de Leptos [de la propuesta]. | **4.** 5-9 MB comprimidos [estimación], GPU obligatoria, batería. | **8.** Primera pantalla útil por debajo de 450 KB [estimación], división de código por ruta automática, 3D y editor bajo demanda. |
| **CA10** Riesgo técnico (8) | **6.** Framework antes de la 1.0, integración con Tauri sin guía actualizada, editor por interoperabilidad. | **4.** Varios riesgos altos a la vez: editor, teclado español, accesibilidad web, tamaño, API cambiante, posible retirada de WebGL2. | **7.** Piezas estables y muy usadas. Resta (la propuesta se daba un 8): dos ecosistemas para un principiante en solitario, SvelteKit 3 recién salido (octubre de 2026) y herramientas WASM de Rust en transición. |

### 1.3 Totales ponderados

| Criterio | Peso | A | B | C |
|---|---|---|---|---|
| CA1 UI y animación | 12 | 0,96 | 0,84 | 1,08 |
| CA2 Visualizaciones didácticas | 12 | 1,08 | 0,96 | 1,08 |
| CA3 Editor | 8 | 0,56 | 0,32 | 0,72 |
| CA4 Web + escritorio | 10 | 0,90 | 0,60 | 0,90 |
| CA5 Velocidad hasta un MVP | 14 | 0,70 | 0,42 | 1,12 |
| CA6 Mantenibilidad | 10 | 0,70 | 0,50 | 0,70 |
| CA7 Valor pedagógico | 10 | 0,90 | 0,80 | 0,60 |
| CA8 Accesibilidad | 10 | 0,90 | 0,30 | 0,90 |
| CA9 Rendimiento y tamaño | 6 | 0,42 | 0,24 | 0,48 |
| CA10 Riesgo (10 = bajo) | 8 | 0,48 | 0,32 | 0,56 |
| **Total ponderado** | **100** | **7,60** | **5,30** | **8,14** |
| Media simple del comité | | 7,6 | 5,2 | 8,1 |
| Media de la autoevaluación de cada propuesta | | 7,8 | 6,3 | 8,1 |

**Dónde el comité corrigió las autoevaluaciones:**

| Propuesta | Criterio | Se daba | Comité | Motivo |
|---|---|---|---|---|
| A | Valor pedagógico | 10 | 9 | La interfaz de Leptos no es legible para un principiante hasta el final del temario; los crates puros, que son lo didáctico, existen igual en C. |
| A | Mantenibilidad | 8 | 7 | La guía oficial Tauri + Leptos dice estar al día para Leptos 0.6 [verificado]; la 0.9 está en RC. |
| B | UI y animación | 8 | 7 | Dos sistemas de UI; mucho texto en un motor. |
| B | Editor | 5 | 4 | egui fijado dos versiones por detrás [verificado]; riesgo con AltGr. |
| B | Web + escritorio | 8 | 6 | Peso, GPU obligatoria y límite de 25 MiB [verificado]. |
| B | Velocidad, accesibilidad, tamaño, riesgo | 4, 4, 5, 5 | 3, 3, 4, 4 | Sin adaptador web oficial de AccessKit [verificado]; el resto, por acumulación de riesgos. |
| C | Web + escritorio | 8 | 9 | No compilar en la web es común a las tres; no se penaliza solo a C. |
| C | Riesgo técnico | 8 | 7 | Dos ecosistemas para un principiante; SvelteKit 3 muy reciente. |

### 1.4 Análisis de sensibilidad

¿La decisión aguanta si cambian las prioridades? Se recalculan los totales con otros pesos (las
notas no cambian):

| Escenario | Cambios de peso | A | B | C | Ganadora |
|---|---|---|---|---|---|
| Base | — | 7,60 | 5,30 | **8,14** | C |
| «Todo en Rust» | CA7 de 10 a 20; CA5 de 14 a 7; CA9 de 6 a 3 | **7,94** | 5,77 | **7,94** | Empate A-C |
| «Sensación de videojuego» | CA1 de 12 a 24; CA2 de 12 a 14; CA3 de 8 a 4; CA8 de 10 a 4; CA9 de 6 a 2 | 7,64 | 5,80 | **8,18** | C |
| «MVP rápido» | CA5 de 14 a 24; CA6 de 10 a 5; CA7 de 10 a 5 | 7,30 | 4,95 | **8,29** | C |

Lecturas:

- **A solo empata con C si «que todo sea Rust» pesa el doble y la velocidad la mitad.** El brief
  dice lo contrario («no un juego que solo esté hecho en Rust»). Aun así, el empate justifica
  mantener A como plan B y llevar a Rust todo lo que no sea dibujar (sección 2).
- **B no gana en ningún escenario.** Incluso dándole un 10 en CA1 en el escenario «sensación de
  videojuego», llegaría a 6,52, por debajo de C.
- La opción elegida, **C+** (C con el motor didáctico de A dentro del núcleo), sube CA7 a 7 y baja
  ligeramente CA5 a 7,5 por el trabajo extra en Rust: total estimado **8,17**.

---

## 2. ADR-001: decisión final

**Título:** Interfaz web en Svelte 5 + núcleo y motor didáctico en Rust (WASM) + escritorio con Tauri 2 y taller local aislado.
**Estado:** **confirmada** el 20-12-2026 al cerrar H0: los doce *spikes* (S1 a S12) se superaron y
ninguno pide cambiar la decisión; lo que sí cambia en el plan está en el
[informe de *spikes*](../spikes/informe.md#cierre-de-h0). Antes: aceptada, condicionada a los spikes
S1-S8 (sección 7).
**Fecha:** 16-12-2026 (confirmada el 20-12-2026).

### 2.1 Contexto

- El usuario aprende Rust **desde cero** y quiere un videojuego cuyo propósito es **enseñar Rust
  jugando**, con interfaz gráfica rica (menús, barras, logros, ajustes, modo noche/día,
  explicaciones visuales, arte 2D y 3D), en español, en web y escritorio.
- El proyecto lo construye una sola persona con ayuda de IA. La motivación depende de ver algo
  bonito y jugable pronto.
- Hay una restricción de seguridad no negociable: **no compilar ni ejecutar código de
  desconocidos en un servidor.** El código real solo se compila en el equipo del jugador.
- Existe un juego de terminal en Rust (`src/`, unas 2.500 líneas) y 14 lecciones en `examples/`
  que forman hoy la ruta de aprendizaje del README. No deben romperse.
- Infraestructura disponible: Cloudflare (DNS, Workers, Pages), GitHub, una VM de Oracle de 1 GB
  con un túnel de Cloudflare que sirve el juego de terminal con ttyd.
- Equipo de desarrollo: Windows 11 Pro, Rust 1.100.0 (solo el target `x86_64-pc-windows-msvc`),
  Visual Studio Build Tools 2026, Node 24.22.1, Blender 5.2, Inkscape [verificado].

### 2.2 Decisión

1. **Interfaz:** Svelte 5 + SvelteKit 3 en modo SPA (`adapter-static`, sin SSR), TypeScript 6.0
   fijado, Vite 8. Componentes accesibles sin estilo de bits-ui; transiciones nativas de Svelte y
   Web Animations API. Sin GSAP en v1.
2. **Núcleo:** crates de Rust puros (`nucleo`, `memoria`) sin E/S ni dependencias del navegador,
   expuestos al navegador por una fachada fina (`nucleo-web`) con `wasm-bindgen` y tipos
   TypeScript generados con `tsify`. La interfaz **nunca** decide si algo es correcto: despacha
   acciones al núcleo y anima los eventos que este devuelve.
3. **Motor didáctico en Rust:** las visualizaciones de memoria se describen como guiones de
   operaciones; el crate `memoria` las aplica con un comprobador de préstamos de juguete que emite
   los mismos códigos que `rustc` (E0382, E0499, E0502...) y calcula la disposición del diagrama.
   Svelte solo dibuja el resultado en SVG.
4. **Editor:** CodeMirror 6 (cargado bajo demanda) para editar; resaltado estático con la misma
   gramática Lezer; comparación de respuestas con el lexer real de `rustc` dentro del núcleo.
5. **Contenido:** TOML + Markdown en `contenido/`, validado en CI con el `rustc` real, compilado
   a un JSON por distrito (formato del motor, K74).
6. **Escritorio:** Tauri 2.13 (instalador NSIS por usuario). Taller local: `rustc` del jugador
   hacia `wasm32-wasip1`, ejecución en wasmtime 51 sin archivos, red ni variables de entorno, con
   límites de memoria, tiempo y salida.
7. **Web:** sitio estático en Cloudflare Workers. No compila código. La caja del distrito en la
   web se juega en modo «montaje» (ordenar, huecos, predecir la salida del programa entero), con un
   enlace opcional al Playground oficial.
8. **Repositorio:** el mismo `revientacajas`, con *workspace* de Cargo cuya raíz sigue siendo el
   juego de terminal.

### 2.3 Alternativas descartadas y por qué

| Alternativa | Por qué se descarta | Qué se aprovecha de ella |
|---|---|---|
| **A. Leptos + Trunk + Tauri** (toda la interfaz en Rust) | Iteración visual lenta (recompilar en cada retoque), sin recarga en caliente fiable, ecosistema de componentes y animación más pobre, integración con Tauri documentada solo para Leptos 0.6 [verificado], 0.9 en RC [verificado]. Solo empata con C si «todo en Rust» pesa el doble que la velocidad. | **Plan B** para `app/`. Se adoptan: el crate `memoria` (`Escena`, `Operacion`, `aplicar`, `disponer`, pruebas con `insta` y `proptest`), la escalera de contribución, «Ver cómo está hecho», el diseño del taller (wasmtime, Job Object, rechazo de `include_str!`), los presupuestos de tamaño en CI, la galería de desarrollo, el script de tema externo y el subdominio correcto. |
| **B. Bevy + egui** | Accesibilidad web inviable sin adaptador oficial de AccessKit [verificado]; editor débil (egui dos versiones por detrás [verificado], AltGr); descarga de varios megas; UI de mucho texto lenta de construir; API que se rompe cada 4 meses. | Los **minijuegos didácticos** (reparto de llaves, turno de guardia, carga del furgón, puertas del `match`), el **único momento audaz** («la apertura»), el repaso con cajas de Leitner, `ra-ap-rustc_lexer` para normalizar respuestas, el *fallback* de sprites renderizados desde Blender, el despliegue manual y no tocar el paquete raíz. |
| **Dioxus 0.7** (variante de A) | En escritorio el Rust corre nativo y cada evento cruza un canal hacia el webview; la 0.8 está en alfa con cambios incompatibles [verificado]. Su recarga en caliente es mejor que la de Leptos, pero no compensa. | Nada específico. |
| **Bevy solo para la escena 3D**, incrustada en la web | Varios megas de WASM y GPU obligatoria para una sola escena. Threlte + three.js la resuelven con unos 220 KB bajo demanda [de la propuesta C]. | — |
| **React o SolidJS** en vez de Svelte | React: más peso y reglas de hooks propensas a errores sutiles. SolidJS 2.0 es muy reciente y su ecosistema 3D y de componentes accesibles es menor. Svelte trae transiciones, movimiento reducido y avisos de accesibilidad en el compilador. | — |
| **Electron** en vez de Tauri | Instaladores de más de 100 MB y sin sistema de capacidades. Tauri reutiliza WebView2, que Windows 11 ya trae. | — |
| **Taller que compila a `.exe` nativo** | Necesita el enlazador de MSVC en el equipo del jugador y no aísla archivos ni red. | — |
| **Compilar en la VM de Oracle** | Es justo el riesgo que el brief prohíbe; además 1 GB de RAM no da para compilar Rust aislado. | — |
| **Proxy propio hacia el Rust Playground** | Su README no publica condiciones para terceros [verificado]; concentrar tráfico desde un Worker es usarlo como *backend*. | Se reevalúa solo con permiso escrito de sus mantenedores. |
| **`rustc` compilado a WASM en el navegador** | Experimental: decenas de MB, *nightly* parcheado por terceros, cabeceras COOP/COEP. | Línea de investigación para después de la v1. |

### 2.4 Consecuencias

**Positivas**

- La interfaz se construye con la herramienta más madura para interfaces ricas, accesibles y
  animadas; el diseño se itera en tiempo real.
- Todo lo que puede enseñar algo falso (evaluación de retos y diagramas de memoria) está en Rust,
  probado en nativo y contrastado con `rustc` en CI.
- Web y escritorio comparten una sola interfaz; el escritorio solo añade capacidades.
- El juego de terminal y las 14 etapas siguen intactos y siguen siendo la ruta de lectura.

**Negativas (aceptadas a sabiendas)**

- **Dos lenguajes.** El usuario no podrá tocar la interfaz sin aprender Svelte y TypeScript. Se
  compensa con una escalera de contribución en la que los cinco primeros peldaños son Rust puro o
  contenido (sección 4.12).
- **La interfaz que se ve no es un ejemplo de Rust.** Se compensa con el modo «Ver cómo está
  hecho» sobre el código Rust real que evaluó cada respuesta o calculó cada diagrama.
- **Node es necesario para desarrollar** (ya instalado). El jugador nunca lo necesita.
- **Dos ecosistemas que actualizar.** Renovación mensual agrupada y versiones fijadas.

**Neutras**

- El contenido viaja con la solución dentro (JSON por distrito): un jugador curioso puede verla. Es
  un juego para una persona, sin clasificaciones ni premios; no se ofusca.

### 2.5 Cuándo se revisa esta decisión

- **S1 falla** (la frontera Rust-TypeScript genera tipos inservibles o el ciclo «cambio en Rust →
  se ve en la UI» supera 20 s): se prueba `ts-rs` y, si sigue mal, se activa el plan B (Leptos).
- Se decide publicar **apps móviles nativas** pronto: se reevalúa Tauri móvil frente a PWA.
- Aparece un **adaptador web oficial de AccessKit** y el diseño pide un 3D omnipresente: se
  reconsidera Bevy para una v2.
- El equipo del Playground ofrece **permiso escrito** para usar su API: se añade el proxy.

---

## 3. Stack definitivo y estructura del repositorio

### 3.1 Rust (crates)

Versiones fijadas el 16-12-2026. «V» = verificado por el comité con la API de crates.io o
`cargo search`; «P» = tomado de una propuesta.

| Crate | Versión | Dónde | Para qué | |
|---|---|---|---|---|
| Rust | **1.100.0** + `wasm32-unknown-unknown` + `wasm32-wasip1` | todo | Fijado en `rust-toolchain.toml` para que los errores esperados de los retos no cambien sin querer | V |
| `serde` | 1.0.230 | todos | Serialización | P |
| `serde_json` | 1.0.157 | núcleo, escritorio | Partidas y contenido compilado | P |
| `thiserror` | 2.0.21 | núcleo | Errores con mensajes en español | P |
| `ra-ap-rustc_lexer` | **=0.190.0** (versión exacta: no promete estabilidad) | núcleo | El lexer real de `rustc` para comparar respuestas por fichas (`& str` = `&str`) | V |
| `similar` | 3.3.0 | núcleo | Diferencias entre la salida esperada y la escrita | P |
| `wasm-bindgen` | **=0.2.130** | `nucleo-web` | Exportar el núcleo a JavaScript | V |
| `wasm-bindgen-cli` | **0.2.130** (debe coincidir exactamente) | herramienta | Generar el pegamento JS | V |
| `tsify` | 0.5.8 | `nucleo-web` | Tipos TypeScript generados desde Rust (alternativa si falla: `ts-rs` 12.0.1) | V |
| `serde-wasm-bindgen` | 0.6.5 (sin versiones nuevas desde 2024: estable, poco movimiento) | `nucleo-web` | Pasar datos sin JSON intermedio | V |
| `console_error_panic_hook` | 0.1.7 | `nucleo-web` | `panic!` legibles en la consola | P |
| `toml` | 1.2.3 | xtask | Leer el contenido | P |
| `pulldown-cmark` | 0.13.6 | xtask | El plan del Jefe (Markdown) a un árbol tipado | P |
| `schemars` | 1.2.3 | xtask | Esquema JSON del contenido para validar TOML en el editor | V |
| `syn` | 3.0.10 | taller (solo nativo) | Prefiltro del código del jugador | V |
| `tauri` | **2.13.1** (la 3.0 está en alfa: no se usa) | escritorio | App de escritorio | V |
| `tauri-build` | 2.8.1 | escritorio | | P |
| `tauri-plugin-updater` | 2.14.1 | escritorio | Actualizaciones firmadas | P |
| `tauri-plugin-dialog` | 2.9.0 | escritorio | Exportar e importar partida | P |
| `tauri-plugin-window-state` | 2.5.1 | escritorio | Recordar la ventana | P |
| `tauri-plugin-single-instance` | 2.5.5 | escritorio | Evitar dos copias pisándose la partida | P |
| `wasmtime`, `wasmtime-wasi` | **51.0.1** (la 52 está en RC: no se usa) | taller | Ejecutar el programa del jugador aislado | V |
| `wasmi`, `wasmi_wasi` | 2.0.6 | taller (reserva) | Intérprete más ligero si el instalador se pasa de presupuesto | V |
| `windows-sys` (en lugar de `win32job`) | 0.61.2 | taller | Job Object de Windows: memoria, número de procesos, matar al cerrar. `win32job` 2.1 no permite limitar la memoria total ni el número de procesos [verificado en S2] | V |
| `tempfile` | 3.27.0 | taller | Carpeta temporal por compilación | P |
| `insta` | 1.49.0 | pruebas | Instantáneas de disposiciones y mensajes de `rustc` | P |
| `proptest` | 1.12.0 | pruebas | Propiedades del comprobador de préstamos | P |
| `wasm-bindgen-test` | 0.3.80 | pruebas | Pruebas de la fachada en un navegador | P |

Descartados a propósito: `wasm-pack` (lo sustituye `cargo xtask wasm`), `rand` en el núcleo (la
semilla llega desde JS con `crypto.getRandomValues` y el núcleo usa un generador determinista:
partidas reproducibles y sin pelear con `getrandom` en WASM), `syn` dentro del WASM web (dar
errores solo de sintaxis confundiría: «compila sintácticamente» no es «compila»).

### 3.2 JavaScript y TypeScript (npm, solo en `app/`)

| Paquete | Versión | Para qué | |
|---|---|---|---|
| `svelte` | 5.61.1 | Componentes y reactividad | V |
| `@sveltejs/kit` | 3.5.3 | Rutas, *service worker* | V |
| `@sveltejs/adapter-static` | 4.0.1 | Salida estática con *fallback* SPA | V |
| `@sveltejs/vite-plugin-svelte` | 7.3.3 | Integración con Vite | P |
| `vite` | 8.4.4 | Servidor de desarrollo y compilación | V |
| `typescript` | **6.0.3 fijado** (Kit 3.5.3 exige `^6.0.0` o `^7.1.0`; la última es la 7.0.2) | Tipos | V |
| `svelte-check` | 4.8.1 | Tipos y accesibilidad en CI | P |
| `@codemirror/view`, `@codemirror/state`, `@codemirror/commands`, `@codemirror/language` | 6.44.3, 6.7.6, 6.11.2, 6.13.1 | Editor. El paquete `codemirror` no hace falta: su `basicSetup` arrastra búsqueda, plegado y autocompletado [verificado en S4] | V |
| `@codemirror/lang-rust` + `@lezer/rust` | 6.0.2 + 1.0.3 | Gramática de Rust | V, P |
| `@codemirror/lint`, `@codemirror/autocomplete` | 6.9.8, 6.20.4 | Diagnósticos y cierre de paréntesis | P |
| `@lezer/highlight` | 1.2.5 | Resaltar código estático con la misma gramática | P |
| `bits-ui` | 2.24.1 | Diálogos, pestañas, deslizadores, interruptores accesibles sin estilo impuesto | V |
| `idb-keyval` | 6.3.0 | Partida en IndexedDB | P |
| `@tauri-apps/api`, `@tauri-apps/cli` | 2.13.0, 2.13.1 | Puente y CLI de Tauri | P, V |
| `three` + `@threlte/core` + `@threlte/extras` | 0.187.0 + 8.7.0 + 9.25.1 | **Solo fase 2**: la puerta 3D en tiempo real | V, V, P |
| `@gltf-transform/cli` | 4.5.1 | **Solo fase 2**: comprimir los `.glb` de Blender | P |
| `vitest`, `@testing-library/svelte` | 5.1.2, 5.4.2 | Pruebas de UI | P |
| `@playwright/test`, `@axe-core/playwright` | 1.66.0, 4.14.1 | Extremo a extremo y accesibilidad | V |
| `size-limit` | 14.3.0 | Presupuesto de tamaño | P |
| `wrangler` | 4.173.1 | Despliegue en Cloudflare | V |

Descartados: **GSAP** 3.15.1 (licencia propia «sin coste» de Webflow, no es software libre
[verificado], y no hace falta: cada paso de una visualización es un estado discreto que calcula
Rust y Svelte anima la diferencia); si un spike demostrara que hace falta una línea de tiempo,
se usaría **Motion** 15.0.3 (MIT) [verificado]. **Paraglide** (el juego es solo en español: basta
un módulo `textos.ts` con funciones tipadas e `Intl.PluralRules`). **Monaco** (varios MB, mal en
móvil). **howler.js** (sin publicar desde 2023; Web Audio directo son unas 150 líneas).

### 3.3 Herramientas

| Herramienta | Uso |
|---|---|
| `cargo xtask wasm` | `cargo build -p nucleo-web --target wasm32-unknown-unknown` → `wasm-bindgen --target web` → `wasm-opt -Oz` (solo en publicación) → `app/src/lib/nucleo/generado/` |
| `cargo xtask contenido [--verificar]` | Valida y compila `contenido/` a JSON; con `--verificar`, contrasta cada fragmento con `rustc` (sección 4.6) |
| `cargo xtask esquema` | Genera el esquema JSON del contenido para el editor |
| `cargo xtask arte` | Lanza Blender sin ventana y empaqueta sprites |
| `cargo xtask web` | Todo lo anterior + `npm run build`; es el `beforeBuildCommand` de Tauri |
| `cargo xtask presupuesto` | Falla si algún archivo supera su presupuesto de tamaño |
| `bacon` o `watchexec` | Recompilar el WASM al guardar un `.rs` durante el desarrollo |
| Blender 5.2, Inkscape | Arte 3D y 2D (sección 4.10) |
| Python 3.15 + `pyftsubset` | Subconjuntos latinos de las fuentes |
| VS Code + rust-analyzer + extensión de Svelte + Even Better TOML | Edición, con validación del contenido por esquema |

Preparación del equipo de desarrollo (una vez; los targets los instala `rustup` solo al ver
`rust-toolchain.toml`):

```powershell
rustup show                       # instala 1.100.0 y los targets declarados
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install tauri-cli --version "^2.13" --locked
npm ci --prefix app
```

### 3.4 Estructura del repositorio

**Mismo repositorio, mismo `Cargo.toml` raíz convertido también en *workspace*.** Así se conserva
lo que hoy promete el README a un principiante: abrir PowerShell en la carpeta y escribir
`cargo run`.

```text
revientacajas/
├─ Cargo.toml                 # [package] revientacajas (juego de terminal, igual que hoy) + [workspace]
├─ Cargo.lock
├─ rust-toolchain.toml        # 1.100.0 + wasm32-unknown-unknown + wasm32-wasip1 + rustfmt, clippy
├─ .cargo/config.toml         # alias: xtask = "run -p xtask --"
├─ .taplo.toml                # asocia los TOML con su esquema en Linux y macOS; en Windows, la directiva #:schema de cada TOML [S5]
├─ README.md                  # se actualiza en la implementación: enlaza al juego nuevo y al clásico
├─ CONTRIBUIR.md              # escalera de contribución (4.12)
├─ LICENSE-MIT, LICENSE-APACHE, contenido/LICENSE (U01 decidida: MIT o Apache-2.0 y CC BY-SA 4.0)
│
├─ src/                       # JUEGO DE TERMINAL: intacto (modo clásico)
├─ examples/                  # ETAPAS 01-14: intactas (ruta de lectura)
│
├─ crates/
│  ├─ nucleo/                 # Rust puro: Partida, retos, evaluar, progreso, logros, economía,
│  │                          # pistas, repaso, tipos de contenido, clasico (pistas #, ~, .)
│  ├─ memoria/                # motor didáctico: Escena, Operacion, comprobador de juguete, disponer
│  ├─ nucleo-web/             # fachada wasm-bindgen + tsify: lo ÚNICO que sabe que existe JavaScript
│  └─ taller/                 # solo escritorio y CI: rustc → wasm32-wasip1 → wasmtime + arnés
├─ xtask/                     # wasm, contenido, esquema, arte, web, presupuesto
│
├─ contenido/                 # lo que más crecerá; editable sin programar (árbol completo: motor §1.1, K74)
│  ├─ distritos/
│  │  ├─ 05-el-puerto/
│  │  │  ├─ distrito.toml      # cajas, ranuras y variantes, caja del distrito
│  │  │  ├─ plan.md            # el plan del Jefe
│  │  │  ├─ retos/*.toml
│  │  │  └─ guiones/*.toml
│  │  └─ ...
│  ├─ logros.toml             # insignias (en el código se llaman logros)
│  ├─ glosario.toml
│  ├─ errores-rustc.toml      # E0382 → ficha del Escribano en español
│  └─ esquema/                # generado por xtask (no se edita a mano)
│
├─ app/                       # SvelteKit 3 (SPA)
│  ├─ package.json, package-lock.json, vite.config.ts, tsconfig.json, playwright.config.ts
│  ├─ src/
│  │  ├─ app.html
│  │  ├─ routes/              # ver 4.1
│  │  └─ lib/
│  │     ├─ nucleo/           # carga del WASM, tipos generados, envoltura `motor.ts`
│  │     ├─ estado/           # juego.svelte.ts, ajustes.svelte.ts (runas de Svelte 5)
│  │     ├─ director/         # cola de eventos del núcleo → animación + sonido + anuncio
│  │     ├─ plataforma/       # web.ts, tauri.ts, almacen.ts, taller.ts
│  │     ├─ ui/               # Boton, Dialogo, Barra, Placa, Aviso, Atajo...
│  │     ├─ codigo/           # CodigoLeible (estático + huecos), EditorRust (CodeMirror diferido)
│  │     ├─ visual/           # Escenario (SVG), pieles de la metáfora, minijuegos
│  │     ├─ apertura/         # imágenes de la apertura; escena3d/ en fase 2 (sin `boveda`, K73)
│  │     ├─ audio/            # buses sobre Web Audio
│  │     ├─ tema/             # tokens.css, base.css, materiales.css
│  │     └─ textos.ts         # textos de interfaz y plurales
│  └─ static/                 # tema-inicial.js, fuentes/, sprites/, audio/, _headers, contenido/ (generado)
│
├─ escritorio/                # Tauri 2 (no `src-tauri/`: ya hay un `src/` en la raíz y confundiría)
│  ├─ Cargo.toml, build.rs, tauri.conf.json
│  ├─ capabilities/predeterminada.json
│  ├─ icons/
│  └─ src/{main.rs, comandos.rs, guardado.rs}
│
├─ arte/                      # FUENTES de arte (no se publican): .blend, .svg (Git LFS solo si hace falta [S6]) + scripts bpy
├─ deploy/
│  ├─ (lo actual: VM, ttyd, scripts)   # se actualiza el hostname en la implementación
│  └─ cloudflare/wrangler.jsonc
├─ docs/plan/
└─ .github/{workflows/ci.yml, workflows/web.yml, workflows/escritorio.yml, dependabot.yml}
```

`Cargo.toml` raíz (esquema; lo escribe la fase de implementación, no este documento):

```toml
[package]
name = "revientacajas"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.9"

[workspace]
resolver = "3"
members = ["crates/*", "xtask", "escritorio"]
# `cargo run` y `cargo test` en la raíz siguen actuando SOLO sobre el juego de terminal,
# como dice el README. Para todo lo demás: `cargo test --workspace` o `-p nombre`.
default-members = ["."]

[workspace.package]
edition = "2024"
rust-version = "1.85"          # mínimo para la edición 2024

[workspace.dependencies]
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"

[profile.release.package.nucleo-web]
opt-level = "z"                # el WASM de la web, por tamaño

[profile.dev.package."*"]
opt-level = 2                  # dependencias optimizadas: Tauri y wasmtime más fluidos en desarrollo
```

### 3.5 Cómo convive con el juego de terminal y con `examples/`

| Pieza | Qué pasa | Por qué |
|---|---|---|
| `src/` (juego de terminal) | **No se toca.** Sigue compilando con `cargo run` en la raíz. | Es el final de la ruta de las 14 etapas (la etapa 14 se parece a `src/`). Convertirlo en cliente del núcleo (como proponía C) rompería esa correspondencia. |
| `examples/etapa01..14` | **No se tocan.** `cargo run --example etapa07_struct_caja` sigue igual. CI comprueba que compilan (`cargo build --examples`). | Son la ruta de lectura. |
| Mecánica clásica (`#`, `~`, `.`) | Se **copia** a `nucleo::clasico` (con sus pruebas) si el diseño de juego la usa como minijuego. Duplicación intencionada y pequeña. | El terminal es un artefacto de aprendizaje congelado; el núcleo evoluciona. |
| Enlace entre el juego y las etapas | Cada `distrito.toml` declara `etapa_relacionada`. El plan del Jefe termina con «Para verlo en un programa completo: `cargo run --example etapa07_struct_caja`». | El juego nuevo y la ruta de lectura se refuerzan. |
| Despliegue del clásico | Sigue en la VM con ttyd, en otro subdominio (6.2). | Coste cero y sigue siendo útil. |
| `Cargo.lock` y `target/` | Compartidos por el *workspace*. `cargo run` del terminal solo compila sus dependencias. | Efecto secundario: la primera vez que se abra la carpeta, `rustup` descargará los targets WASM (decenas de MB) por `rust-toolchain.toml`. Se avisa en el README. |

---

## 4. Diseño de alto nivel

### 4.1 Componentes y módulos

```mermaid
flowchart TB
  subgraph CONT["contenido/ (TOML + Markdown, en español)"]
    NIV[distritos, retos, guiones]
    LOG[logros, glosario, errores de rustc]
  end
  subgraph XT["xtask (Rust, en desarrollo y CI)"]
    VAL[validar + verificar con rustc]
    GEN["generar JSON por distrito + esquema"]
  end
  subgraph CORE["crates puros (Rust, sin E/S)"]
    NU["nucleo: Partida, evaluar, progreso, logros, economía, pistas, repaso"]
    ME["memoria: Escena, Operacion, comprobador de juguete, disponer"]
  end
  subgraph WEBC["nucleo-web (wasm-bindgen + tsify)"]
    MOT["Motor: despachar(Accion, ahora) -> Resultado"]
  end
  subgraph APP["app/ (Svelte 5, TypeScript)"]
    RUT[rutas y pantallas]
    EST["estado: juego, ajustes"]
    DIR["director: eventos -> animación, sonido, anuncio"]
    VIS["visual: Escenario SVG + minijuegos"]
    COD["codigo: CodigoLeible + EditorRust (CodeMirror)"]
    PLA["plataforma: web o tauri"]
  end
  subgraph ESC["escritorio/ (Tauri 2)"]
    CMD["comandos: guardar, cargar, taller"]
    TAL["taller: rustc -> wasip1 -> wasmtime"]
  end
  CONT --> VAL --> GEN -->|"JSON estático"| APP
  NU --> MOT
  ME --> MOT
  NU --> TAL
  MOT <-->|"tipos generados"| EST
  RUT --> EST --> DIR --> VIS
  RUT --> COD
  EST --> PLA
  PLA -.->|"invoke (solo escritorio)"| CMD --> TAL
```

**Reglas de dependencias** (CI las comprueba con `cargo tree`):

- `nucleo` y `memoria` no dependen de `wasm-bindgen`, `web-sys`, `tauri` ni de E/S. Se prueban
  con `cargo test` en segundos.
- `nucleo-web` es la única que depende de `wasm-bindgen`. Es fina: unas 200-300 líneas
  [estimación].
- `taller` depende de `nucleo` (tipos de reto e informe) y de wasmtime; no de Tauri.
- `escritorio` depende de `nucleo` y `taller`; la interfaz le habla solo por comandos declarados.
- En `app/`, ningún componente evalúa respuestas ni calcula botín, logros ni errores de préstamo.

**Pantallas (rutas de SvelteKit con `ssr = false`).** Las rutas son las del canon (b.8, K27), con
los identificadores de pantalla de UX; la tabla completa, con el título de cada ventana, está en el
canon. `[id]` es el número de parada (0 a 15). Las rutas antiguas de esta sección (`/ciudad`,
`/nivel/...`, `/nivel/[id]/boveda`, `/archivo`) quedan sustituidas.

| Ruta | Pantalla |
|---|---|
| `/` | P01 Portada: «Empezar el golpe» o «Seguir el golpe», «Repasar ahora», expediente, ajustes |
| `/partidas`, `/bienvenida` | P02 ¿Quién juega? (hasta 6 partidas) y P03 Antes de subir al tren |
| `/plano` y `/plano?vista=ciudad` | P05 Plano de Herrumbre: una parada de la Línea 1 por distrito |
| `/distrito/[id]` | P06 Ficha de distrito |
| `/distrito/[id]/plan` | P07 El plan del Jefe (mini lección con láminas incrustadas) |
| `/distrito/[id]/caja/[caja]/rueda/[n]` | P08 La cerradura: el reto; tras responder, la explicación siempre. La caja del distrito usa la misma ruta: «escribir» en escritorio, «montaje» en la web |
| `/distrito/[id]/caja/[caja]/resumen`, `/distrito/[id]/resumen` | P14 Resumen de la caja y P15 Resumen del distrito |
| `/distrito/[id]/lamina/[guion]` | P12 Lámina a pantalla completa, paso a paso |
| `/llavero`, `/repaso`, `/repaso/resumen` | P16 Llavero, P17 El trabajito de la noche y P17.1 su resumen |
| `/insignias`, `/expediente`, `/expediente/diario` | P18 Insignias (el estuche) y P19 Expediente (Resumen y Diario) |
| `/cuaderno/...` | P20 Cuaderno: apuntes, glosario, láminas, artículos del Escribano y sellos |
| `/golpe-del-dia`, `/practica/[concepto]`, `/contrarreloj` | P08.19, P08.18 y P08.17: los modos que usan la pantalla de la cerradura |
| `/mercado`, `/trastienda`, `/clasico` | P34 El mercado del Tuerto, P35 La trastienda y P36 La máquina del Tuerto |
| `/ajustes/[seccion]`, `/creditos` | P22 Ajustes y P24 Créditos (licencias de fuentes, sonidos y bibliotecas; apartado `#esta-version`) |
| `/privacidad`, `/ajustes/datos/enviados` | P37 Privacidad y P38 Lo que se ha enviado [usuario U04] |
| `/taller`, `/taller/preparar`, `/taller/etapa/[n]` | P25 Taller (solo escritorio) |
| `/escritorio` | P33 Versión de escritorio (solo web) |
| `/banco` | P30 El golpe del siglo: la cámara, el giro y el epílogo |
| `/dev/galeria`, `/dev/reto/[id]` | Solo en desarrollo: cada componente en sus variantes y modos de color; cualquier reto en cualquier estado |

**La ruta `/datos/` está reservada** para el Worker de los datos de uso: ninguna pantalla la usa y
el *service worker* no la intercepta (canon b.8) [usuario U04].

### 4.2 Flujo de datos: responder una rueda

```mermaid
sequenceDiagram
  participant J as Jugador
  participant C as Cerradura.svelte
  participant E as estado/juego
  participant M as Motor (WASM)
  participant D as Director
  participant P as Plataforma
  J->>C: Pulsa «Probar combinación»
  C->>E: despachar({ tipo: "Responder", reto, respuesta })
  E->>M: motor.despachar(accion, ahora)
  M->>M: evaluar (puro) → actualizar progreso → comprobar logros
  M-->>E: Resultado { eventos, vista, guardar: true }
  E->>E: vista = resultado.vista ($state)
  E->>D: encolar(eventos)
  D->>D: AlarmaSube → piloto + anuncio aria-live
  D->>D: ExplicacionLista → panel «Lo que pasó» (siempre)
  D->>D: LogroDesbloqueado → insignia + sonido + anuncio
  E->>P: guardar(motor.exportar()) con 500 ms de agrupación
```

Principios del flujo:

1. **Una sola puerta de entrada al estado del juego:** `despachar(Accion, ahora)`. `ahora` es la
   hora local que pasa TypeScript, porque el núcleo no lee el reloj (sistemas DS12 y §10.5, K76). Es
   el patrón de
   «acciones y eventos»: fácil de probar (una lista de acciones produce una lista de eventos) y de
   depurar (se puede registrar y reproducir una partida).
2. **El director serializa la puesta en escena.** Los eventos llegan juntos, pero se muestran en
   orden y con su sonido; con «Movimiento: ninguno», el director aplica todos de golpe y solo
   anuncia.
3. **Fallar enseña:** el evento `ExplicacionLista` llega siempre, aciertes o falles; el director
   nunca lo descarta.

### 4.3 Estado global: quién es dueño de qué

| Estado | Dueño | Dónde vive | Persistencia |
|---|---|---|---|
| Partida: cajas, historial por reto, dominio por concepto (el llavero, con su caja de Leitner), botín, oficio, insignias (`logros`) con fecha y lugar, estadísticas, ajustes **de juego** (dificultad y demás) | Rust, `nucleo::Partida` | Memoria del WASM | IndexedDB (web) o un archivo por partida (escritorio); hasta 6 partidas (4.5) |
| Vista de la partida (lo que la UI necesita pintar) | Rust la calcula; TS la guarda | `estado/juego.svelte.ts` con `$state` | No (se recalcula) |
| Ajustes **de presentación**: modo de color, tamaño del texto, movimiento, alto contraste, volúmenes, subtítulos, atajos | TypeScript | `estado/ajustes.svelte.ts` | `localStorage` (`rc.ajustes.v1`), porque hay que leerlos **antes** de que cargue el WASM para no destellar. Son **por partida**, con un bloque `equipo` para P02 y P03 y un campo `activa` (canon d.14, K94) |
| Contenido cargado | Rust (catálogo) | Memoria del WASM + caché HTTP | Caché del navegador o *service worker* |
| Pantalla actual | Router de SvelteKit | URL | Enlaces profundos |
| Cola de animaciones y sonidos | TS, director | Memoria | No |
| Borradores del taller | TS | IndexedDB o archivo por reto | Sí |

La partida se escribe en Rust con versión y migraciones. El esquema canónico es el de sistemas
§10.2 (sistemas DS12, K76); este extracto solo muestra la forma:

```rust
// crates/nucleo/src/partida.rs (extracto; el esquema completo está en sistemas §10.2)
/// Todo lo que hay que guardar para seguir otro día. Si cambia el formato,
/// sube `version` y se añade una función de migración con su prueba.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partida {
    pub version: u32,
    pub id: String,                                      // una partida de las 6 posibles
    pub perfil: Perfil,                                  // alias («Gato» por defecto), trato, pañuelo
    pub juego: AjustesDeJuego,                           // dificultad: afecta a las reglas, por eso es Rust
    pub retos: BTreeMap<RetoId, HistorialReto>,          // para elegir variantes
    pub conceptos: BTreeMap<ConceptoId, EstadoConcepto>, // dominio por concepto: el Leitner (canon d.8)
    pub logros: BTreeMap<LogroId, LogroObtenido>,        // cada insignia con su fecha y su lugar
    pub economia: Economia,
    pub oficio: Oficio,
    // … historia, cajas, malentendidos, diario y demás (sistemas §10.2)
}
```

### 4.4 La frontera Rust ↔ TypeScript

Una clase y pocas funciones. Todo lo demás son tipos generados.

```rust
// crates/nucleo-web/src/lib.rs (esquema)
#[wasm_bindgen]
pub struct Motor { partida: nucleo::Partida, catalogo: nucleo::Catalogo }

#[wasm_bindgen]
impl Motor {
    /// Partida nueva o cargada. La semilla llega desde `crypto.getRandomValues`.
    #[wasm_bindgen(constructor)]
    pub fn new(guardado: Option<String>, semilla: u64) -> Result<Motor, JsError>;

    /// Índice del temario: distritos, logros, glosario, errores explicados.
    pub fn cargar_indice(&mut self, json: &str) -> Result<(), JsError>;
    /// Retos y guiones de un distrito (se descarga al entrar en él).
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError>;

    /// La única puerta para cambiar la partida. `ahora`: hora local en minutos
    /// (el núcleo no lee el reloj; sistemas §10.5).
    pub fn despachar(&mut self, accion: Accion, ahora: u64) -> Result<Resultado, JsError>;
    /// Lo que la UI pinta (sin soluciones).
    pub fn vista(&self) -> VistaPartida;
    /// Un guion ya resuelto: cada paso con su escena, su disposición y su error si lo hay.
    pub fn guion(&self, id: &str, ancho: f32) -> Result<VistaGuion, JsError>;

    pub fn exportar(&self) -> String;
    pub fn validar_importacion(json: &str) -> Result<ResumenPartida, JsError>;
}
```

```rust
// crates/nucleo/src/acciones.rs (esquema; las acciones y eventos que añade sistemas están en su §10.5)
#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo")]
pub enum Accion {
    EmpezarCaja { distrito: DistritoId, caja: CajaId },
    Responder { reto: RetoId, respuesta: Respuesta },
    PedirPista { reto: RetoId },                 // las pistas del Tuerto, siempre en orden: estetoscopio, rayos X, chuleta
    VerLamina { guion: GuionId },
    JugadaMinijuego { reto: RetoId, jugada: Jugada },
    RegistrarTaller { reto: RetoId, informe: InformeTaller },   // solo escritorio
    CambiarDificultad { dificultad: Dificultad },
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo")]
pub enum Evento {
    ExplicacionLista { reto: RetoId, explicacion: Explicacion },  // siempre
    RuedaAlineada { reto: RetoId, botin: u32 },
    AlarmaSube { pilotos: u8, maximo: u8 },
    PinSube { indice: u8, total: u8 },
    CajaDistritoAbierta { distrito: DistritoId, botin_total: u32 }, // la apertura completa (K73)
    LogroDesbloqueado { logro: LogroId },
    RangoNuevo { rango: Rango },
    RepasoProgramado { concepto: ConceptoId, en_dias: u8 },       // el repaso es por llave (concepto)
}
```

En TypeScript, una envoltura de unas decenas de líneas carga el WASM en *streaming* y expone
`motor`. Si alguien cambia un campo en Rust y olvida la interfaz, `svelte-check` falla en CI.

### 4.5 Persistencia

| | Web | Escritorio (Tauri) |
|---|---|---|
| Partidas (hasta 6, UX D8, K70 y K76) | IndexedDB con `idb-keyval`, claves `partidas/<id>` y `partida-activa` | `%APPDATA%\online.joseardiles.revientacajas\partidas\<id>.json` |
| Cuándo | Tras cada `Resultado` con `guardar: true`, agrupando escrituras 500 ms | Igual |
| Integridad | Se valida al cargar (Rust); si falla, se ofrece importar una copia | Escritura atómica (archivo temporal + renombrar) y 3 copias rotativas; el backend valida con los tipos de `nucleo` antes de escribir |
| Protección | `navigator.storage.persist()`; aviso en modo privado: «Tu navegador puede borrar esta partida. Guarda una copia desde Ajustes.» | Permanente; no se borra al desinstalar salvo que el jugador lo pida |
| Exportar / importar | Archivo `.json` | El mismo archivo, con el diálogo nativo |
| Ajustes de presentación (por partida, K94) | `localStorage` | `localStorage` de WebView2 (persistente) |
| *Service worker* | Sí: juego sin conexión tras la primera visita | No se registra (los archivos ya están en el instalador) |

Una partida exportada en la web se importa en el escritorio y al revés: es el mismo `struct`.
Sincronización en la nube: fuera de la v1 (si algún día: Worker + D1 con un código de partida
anónimo; nunca la VM). **Nota (U04):** el Worker y la base D1 de los datos de uso opcionales no son
esa sincronización: la partida sigue guardándose solo en el equipo y los datos de uso nunca la
restauran ni la sincronizan, y sigue sin haber cuentas (K79; plan maestro 6.11.6) [usuario U04].

### 4.6 Contenido: formato, carga y validación

**Formato: TOML para datos, Markdown para prosa.** TOML porque es el formato de `Cargo.toml`
(el jugador lo va a usar igualmente), sus cadenas literales `'''` guardan código sin escapar nada
y hay validación por esquema en VS Code. Se descarta RON (A y B): sin validación por esquema en el
editor y más ajeno para alguien que empieza.

El formato canónico del contenido es el del motor (motor §1 y su desviación 9.1, K74):
`contenido/distritos/<parada>-<slug>/distrito.toml` con cajas, ranuras y variantes, y un archivo
TOML por reto con su tabla `[verificacion]`. Los dos extractos siguientes solo muestran la forma;
el detalle de cada campo está en el motor.

```toml
# contenido/distritos/05-el-puerto/distrito.toml (extracto; formato completo: motor §1.4)
id = "05-el-puerto"
parada = 5
nombre = "El Puerto"
capitulos_libro = ["4.1"]
capitulos_temario = [5]
etapa_relacionada = "etapa07_struct_caja"
plan = "plan.md"                        # el plan del Jefe

[[cajas]]
id = "consigna"
nombre = "La consigna del muelle"
aspecto = "hucha"                       # aspecto de la cerradura: hucha, caja_fuerte o banco
clase = "obligatoria"                   # o «blindada», la caja opcional (K09)
ranuras = [
    { concepto = "C05.4", nivel = "N1", variantes = ["R05.90", "R05.91"] },
    # ... de 4 a 6 ranuras, cada una con al menos 2 variantes
]

[caja_del_distrito]
reto = "J05"                            # escritorio: código real
montaje = "J05m"                        # web: montaje
```

```toml
# contenido/distritos/05-el-puerto/retos/R05.90-la-bolsa-cambia-de-manos.toml (extracto; motor §1.7 a §1.12)
id = "R05.90"
tipo = "compila"
titulo = "La bolsa cambia de manos"
nivel = "N1"
conceptos = ["C05.4"]
estado = "borrador"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let otro = botin;
    println!("{botin}");
}
'''
guion = "G05-mover-string"              # lámina que se ofrece tras responder
libro = "4.1"
explicacion = """
En la línea 3, `botin` **entrega** su `String` a `otro`: eso es un *movimiento*.
Desde ahí `botin` está vacío y el Escribano no te deja usarlo (artículo E0382).
Si querías dos copias, encarga una taquilla gemela: `botin.clone()`. Si solo querías mirarlo, presta: `&botin`.
"""

[verificacion]                          # CI exige que rustc falle exactamente así
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 4 }]

[[pistas]]                              # las pistas del Tuerto, siempre en orden (motor §1.9)
herramienta = "estetoscopio"
texto = "Esto va de quién tiene la llave. ¿Quién la tiene después de la línea 3?"
[[pistas]]
herramienta = "rayos_x"
texto = "Fíjate en qué le pasa a `botin` en la línea 3."
lineas = [3, 4]
[[pistas]]
herramienta = "chuleta"                 # un caso parecido, no igual; nunca elimina opciones (K31)
texto = "Con `let n = 5; let m = n;` las dos siguen valiendo: un número se fotocopia. Un `String`, no."

[compila]
[[compila.motivos]]
texto = "`botin` ya no es dueño de nada en la línea 4"
correcto = true
[[compila.motivos]]
texto = "Falta `mut`"
malentendido = "mut-lo-arregla-todo"
feedback = "Tiene sentido pensar en `mut`, pero aquí nadie cambia el texto: el problema es quién tiene la llave."
# ... y las salidas que se ofrecen si el jugador dice «Compila» (motor T03)
```

**Guiones de las láminas: operaciones, no fotos.** El guion dice *qué pasa*; el estado se
deriva en Rust. Así un guion no puede contradecirse a sí mismo. Formato canónico: motor §1.16 y §4
(el guion completo de este ejemplo es `G05-mover-string`, motor §4.10).

```toml
# contenido/distritos/05-el-puerto/guiones/G05-mover-string.toml (extracto)
id = "G05-mover-string"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0382", linea = 5 }] }

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "lingotes" } }]
narracion = "`botin` es dueño de un `String`. Las letras van a la taquilla 08; en la bandeja solo queda la llave."

[[paso]]
linea = 3
ops = [{ op = "mover", de = "botin", a = "maleta" }]
narracion = "La llave pasa a `maleta`. Las letras no se mueven ni se copian: solo cambia quién manda."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "botin" }]      # el comprobador de juguete produce E0382 aquí
narracion = "`botin` quiere mirar, pero su gancho está vacío. El Escribano lo para: artículo E0382."
```

**El plan del Jefe en Markdown con directivas propias** (en los archivos, `plan.md`; formato
completo en motor §1.6), que `xtask` convierte en un árbol tipado (no en HTML suelto): así la
interfaz lo pinta con componentes y se pueden incrustar elementos vivos.

```markdown
## Quién manda aquí

Cada valor en Rust tiene **un dueño**. Cuando el dueño se va, el valor se tira.

:::visual G05-mover-string

El [[mover|movimiento]] no copia nada: cambia quién tiene la llave.
```

`:::visual id` incrusta una lámina; `[[término]]` enlaza al glosario con una etiqueta de equipaje
accesible.

**Cómo se cargan:**

```mermaid
flowchart LR
  T["contenido/*.toml + *.md"] -->|"cargo xtask contenido"| J["app/static/contenido/indice.json<br/>distritos/05-el-puerto.HASH.json"]
  J -->|"fetch al arrancar"| I["motor.cargar_indice()"]
  J -->|"fetch al entrar al distrito"| N["motor.cargar_distrito()"]
  T -->|"cargo xtask esquema"| S["contenido/esquema/*.schema.json"] -->|"directiva #:schema"| V["VS Code valida y autocompleta"]
```

- `indice.json` sin caché (`no-cache`); cada distrito con *hash* en el nombre y caché de un año.
- En desarrollo, un pequeño *plugin* de Vite vigila `contenido/`, relanza `xtask contenido`
  (modo rápido, sin `rustc`) y recarga: escribir retos no exige recompilar nada.
- En escritorio, los mismos archivos van dentro del instalador y se cargan igual (sin red).

**Validación en dos velocidades** (el detalle de cada fase está en motor §3):

| Orden | Cuándo | Qué comprueba | Tiempo |
|---|---|---|---|
| `cargo xtask contenido` | Al guardar (desarrollo) | Esquema, referencias cruzadas (ids, guiones, logros, etapas), cada opción incorrecta tiene `malentendido`, líneas de código: aviso a partir de 61 columnas y error a partir de 73 (canon d.17), cada guion pasa el comprobador de juguete, cada caja del distrito de tipo «escribir» tiene su «montaje» para la web | < 2 s [estimación] |
| `cargo xtask contenido --verificar` | CI en cada *push* y *pull request* | Lo anterior + compila cada fragmento con `rustc` 1.100.0 (`--error-format=json`): lo que dice «compila» compila; lo que dice «no compila con E0382 en la línea 4» falla exactamente así; la salida de «¿qué imprime?» coincide al ejecutarlo en el mismo sandbox del taller; cada hueco rellenado con cada alternativa aceptada compila; cada arreglo aceptado compila; cada guion coincide con `rustc` **y** con el comprobador de juguete (triple coherencia); instantáneas `insta` de los mensajes de `rustc` | 1-3 min [estimación] |

### 4.7 Sistema de temas

**Mecanismo:** variables CSS como única fuente de verdad, en tres capas. Los nombres y valores
de los tokens son los de la dirección (§4.1 y §4.10) recogidos en el canon d.13; esta sección solo
fija el mecanismo.

1. **Primitivos con nombre** (los materiales decorativos: pan de oro, herrumbre, cardenillo, luz
   de sodio): solo se usan para definir semánticos y nunca para texto.
2. **Semánticos** (`--esmalte`, `--esmalte-alto`, `--pizarra`, `--texto`, `--laton`,
   `--granate`, `--borde`...): es lo único que usan los componentes.
3. **Estados de la memoria** (`--mem-dueno`, `--mem-compartido`, `--mem-mutable`,
   `--mem-movido`; K72): el mismo color significa lo mismo en las láminas, en los minijuegos y en la
   interfaz que habla de memoria. Es la idea más valiosa de la propuesta C y se adopta: el color se
   convierte en parte del lenguaje visual de Rust. Por eso **el resaltado de código no usa colores
   con significado** (K87): todo el código va en `--texto` y se distingue con peso, cursiva y
   fuente; solo los comentarios llevan un gris de lápiz propio, y la CI comprueba su distancia de
   color con los demás tokens. Los colores de error, éxito, aviso e información tampoco coinciden
   con ningún `--mem-*`, tampoco en el modo para daltonismo (K88).

**Atributos en `<html>`:** `data-tema="noche|dia"` (modo de color), `data-esmalte` (esmaltes
alternativos del mercado, K51), `data-movimiento="completo|reducido|ninguno"` (en pantalla:
Completas, Reducidas y Mínimas, K52), `data-contraste="normal|alto"` y la variable
`--escala-texto` (de 0,9 a 2,0, en 7 pasos: 90, 100, 110, 125, 150, 175 y 200 %; K53).

**Modo de color con `light-dark()` (K105).** Los colores se declaran con `light-dark(día, noche)`
y `data-tema` solo fuerza `color-scheme`: sin atributo, «Como el sistema» funciona antes de que
cargue el JavaScript; con `data-tema="noche"` o `"dia"`, manda la elección del jugador. Las
variantes (contraste alto, daltonismo, esmaltes alternativos) van en bloques aparte.

**Sin destello de tema:** un archivo externo de unas 15 líneas, `static/tema-inicial.js`, se carga
en el `<head>` antes que nada, lee `rc.ajustes.v1` de `localStorage` (los ajustes de la partida
activa, K94), resuelve «Según la hora» si hace falta y pone los atributos («Como el sistema» no
necesita script: lo resuelve `light-dark()`). Es externo (no en línea) para que la CSP no
necesite `'unsafe-inline'` en scripts.

**Quién consume los tokens:**

| Consumidor | Cómo |
|---|---|
| Componentes Svelte y CSS | `var(--...)` directamente |
| SVG de las láminas | `fill="var(--pizarra)"`, `stroke="var(--mem-compartido)"`: cambiar de modo no redibuja nada |
| CodeMirror | `EditorView.theme` y `tagHighlighter`, con las mismas clases y el mismo `codigo.css` que el código estático (K87) [S4] |
| Resaltado estático | Clases de Lezer mapeadas a pesos, cursivas y al gris de lápiz de los comentarios (K87) |
| Escena 3D (fase 2) y lienzos | El color ya resuelto de un elemento que lo use (por ejemplo, el `background-color` de una muestra), al cambiar de modo: leer la variable de `<html>` devuelve el texto `light-dark(...)` sin resolver [medido en S8] |
| Imágenes con versión de día y de noche | `background-image: var(--imagen-apertura)` (respeta el modo elegido a mano, cosa que `<picture media>` no haría) |

**Paleta: «Esmalte y pan de oro»** (canon d.13; dirección §4.1). La paleta provisional que
proponía esta sección («sodio de noche, cianotipo de día»: `#141A2E`, `#F4A940`, `#DCE5EF`,
`#E29BE8`...) **queda anulada** (K49): era «negro con un acento neón», un *default* que UX
prohíbe. Las cifras de contraste, medidas con la fórmula de WCAG 2.x, están en el canon d.13: el
texto principal pasa AAA (7:1) en los dos modos.

**El color nunca va solo** (dirección §4.1.3): cada estado lleva forma, icono y palabra. En las
láminas, `&` lleva contorno discontinuo y un ojo; `&mut`, contorno doble y una **llave inglesa**
(K72); lo movido, rayado y el sello «Movido». Los semánticos llevan su forma: éxito, círculo con ✓;
error, octógono con ✕; aviso, triángulo con ! (K106).

```css
/* app/src/lib/tema/tokens.css (extracto; valores completos en el canon d.13) */
:root {
  color-scheme: light dark;                               /* «Como el sistema» sin JavaScript */
  --escala-texto: 1;                                      /* de 0.9 a 2.0 (K53) */
  --texto-0: calc(1.125rem * var(--escala-texto));       /* 18 px: se lee mucho */
  --radio-puerta: 20px; --radio-ventanilla: 12px; --radio-boton: 8px;
  --radio-campo: 6px;   --radio-ficha: 4px;              /* radio según el material */
  --dur-instante: 80ms; --dur-rapida: 120ms; --dur-base: 200ms;
  --dur-media: 320ms;   --dur-lenta: 480ms;  --dur-escena: 2600ms;   /* apertura completa (K59) */

  --esmalte: light-dark(#D8E4DC, #16332C);
  --pizarra: light-dark(#F6F9F4, #0F2621);
  --texto:   light-dark(#13281F, #F1E8CF);
  --laton:   light-dark(#7A5A10, #E2BC5E);
  --sobre-laton: light-dark(#FFFBF0, #16332C);
  --mem-dueno:       light-dark(#13281F, #F1E8CF);
  --mem-compartido:  light-dark(#1D5A94, #8CC8FF);
  --mem-mutable:     light-dark(#A4470F, #F4975A);
  --mem-movido:      light-dark(#6F8078, #7E918A);
}
:root[data-tema="noche"] { color-scheme: dark; }
:root[data-tema="dia"]   { color-scheme: light; }
:root[data-movimiento="reducido"] { --dur-escena: 200ms; }   /* fundido al estado abierto (dirección §5.5) */
:root[data-movimiento="ninguno"]  { --dur-escena: 0ms; }
:root[data-contraste="alto"]      { /* bloque aparte con los valores de contraste alto (canon d.13) */ }
:focus-visible { outline: 3px solid var(--laton); outline-offset: 2px; }
```

**Tipografías (K50):** las de la dirección (§4.2): **Besley** (títulos y placas), **Archivo**
(interfaz y lectura), **Recursive** (código, con `MONO 1, CASL 0`; comentarios con `CASL 1`) y
**Atkinson Hyperlegible Next** (fuente de lectura fácil). Las provisionales de esta sección (Big
Shoulders Stencil y Atkinson Hyperlegible Mono) quedan anuladas. Autoalojadas en `woff2` con
subconjunto latino (sin CDN: privacidad y uso sin conexión).

### 4.8 Motor de visualizaciones

Es la pieza que más enseña, así que tiene la arquitectura más cuidada. Tres capas:

```text
 distritos/*/guiones/*.toml        crates/memoria (Rust puro)                 app/lib/visual (Svelte)
 ┌─────────────────────┐    ┌──────────────────────────────────────┐    ┌───────────────────────────┐
 │ pasos de operaciones │──▶│ aplicar(escena, op) -> Result<       │──▶│ Escenario.svelte: dibuja   │
 │ + narración          │    │   Escena, Fallo>                     │    │ la Disposicion en SVG con  │
 └─────────────────────┘    │ comprobador de préstamos de juguete  │    │ la «piel» de la metáfora;  │
                            │ disponer(escena, ancho) -> Disposicion│    │ anima la DIFERENCIA entre  │
                            └──────────────────────────────────────┘    │ dos pasos                  │
                                                                         └───────────────────────────┘
```

```rust
// crates/memoria/src/operaciones.rs (esquema)
pub enum Operacion {
    LlamarFuncion { nombre: String },
    Volver,
    Declarar { variable: String, valor: ValorInicial, mutable: bool },
    Mover { de: String, a: String },
    Copiar { de: String, a: String },      // tipos Copy: i32, bool...
    Clonar { de: String, a: String },
    Prestar { de: String, a: String, exclusivo: bool },
    Usar { variable: String },
    Modificar { variable: String },
    Empujar { vec: String, valor: String }, // puede reasignar si supera la capacidad
    CerrarAmbito,
}

/// Aplica una operación. Si rompe una regla de Rust, devuelve el MISMO código
/// que daría rustc (E0382, E0384, E0499, E0502, E0505, E0506, E0597).
/// `Fallo` trae el error y la escena con el choque dibujado, o un error del autor del guion (S3).
pub fn aplicar(escena: &Escena, op: &Operacion, vida: &Vida) -> Result<Escena, Fallo>;

/// Dónde va cada cosa (coordenadas SVG). Función pura: se prueba con `insta`.
pub fn disponer(escena: &Escena, ancho: f32) -> Disposicion;
```

Decisiones del motor:

- **Modela los préstamos no léxicos (NLL), no los antiguos.** Un préstamo vive hasta su *último
  uso*, no hasta la `}`. El comprobador calcula la vida de cada préstamo mirando el guion entero
  (`Vida`). Enseñar la regla antigua sería enseñar algo falso desde 2018; `proptest` lo vigila
  (por ejemplo: «nunca hay dos préstamos exclusivos vivos a la vez», «un préstamo que no se vuelve
  a usar no bloquea al dueño»).
- **No interpreta código arbitrario.** Los guiones se escriben a mano; la seguridad viene de la
  triple coherencia en CI (guion declarado = comprobador de juguete = `rustc` real).
- **Cada paso es un estado completo.** `motor.guion(id, ancho)` devuelve todos los pasos ya
  calculados (son pocos y pequeños): ir hacia atrás es elegir el paso anterior, no deshacer.
- **Identificadores estables.** Cada llave, pase o caja conserva su `id` entre pasos; Svelte
  dibuja los nodos con `{#each ... (id)}` en coordenadas absolutas, así que el mismo nodo se
  desliza de un sitio a otro.
- **Animación sin línea de tiempo global:** `crossfade` de Svelte para lo que cambia de dueño (la
  llave que pasa de `botin` a `otro`), `animate:flip` para reordenaciones (un `Vec` que crece),
  `tween` para barras y contadores, Web Animations API para coreografías de varias fases. Si el
  jugador pulsa «Paso adelante» durante una animación, salta al estado final.
- **Piel intercambiable.** `Disposicion` habla de conceptos (`Marco`, `Valor`, `Llave`,
  `Prestamo`, `CajaMonton`); la metáfora la fija la dirección (§6.2): el mostrador con bandejas
  (pila) y la consigna con sus taquillas (montículo), nunca «el almacén» (K05). Vive solo en los
  componentes Svelte de la piel.
- **Controles (la manivela, canon b.9 y K55):** «Al principio», «Paso atrás», «Paso adelante»,
  «Hasta el final», «Reproducir» o «Pausar», velocidad (0,5x-2x), «Ver como tabla». Teclado:
  flechas y espacio. Por defecto, paso a paso manual.
- **Accesibilidad:** `role="img"` con `<title>` y `<desc>`; la narración de cada paso en
  `aria-live="polite"`; la línea activa del código con `aria-current="step"`; la vista de tabla
  da la misma información sin dibujo.
- **Movimiento reducido:** sin desplazamientos; fundido de 120 ms y halo que marca qué cambió. El
  halo se mantiene en los tres niveles, también en «Mínimas» (K60).

**Minijuegos (de la propuesta B) sobre el mismo motor:** las jugadas del jugador se traducen en
`Operacion`es y el comprobador de juguete decide.

| Minijuego | Concepto | Lo que valida Rust |
|---|---|---|
| El reparto de llaves | `&` y `&mut` | Coloca pases en una línea de tiempo; si se solapan un `&mut` y otro préstamo vivo, salta E0499 o E0502 en el punto exacto |
| El turno de guardia | Tiempos de vida | Estira o encoge préstamos; si uno sobrevive al dueño, E0597 |
| Carga del furgón | Pila y montón | Clasifica datos según tamaño conocido o variable |
| Las puertas del `match` | `enum` y `match` exhaustivo | Si queda una variante sin puerta, el vigilante no deja pasar (E0004) |

Todos tienen alternativa completa con teclado (seleccionar elemento, mover con flechas, Intro para
soltar) y no dependen de arrastrar.

### 4.9 Editor de código

Dos niveles, porque la mayoría de retos no necesita un editor completo:

| Modo | Retos | Tecnología |
|---|---|---|
| **Lectura** | ¿Qué imprime?, ¿compila?, elige el tipo, el plan del Jefe, explicaciones | `CodigoLeible.svelte`: `@lezer/rust` + `@lezer/highlight` (la misma gramática que el editor: se ve igual en todas partes); números de línea fuera del texto leído |
| **Huecos cortos** (una palabra o expresión) | Rellena el hueco | `CodigoLeible` con `<input>` reales dentro del código, etiquetados («Hueco 2 de 3, línea 4»). En móvil, **fichas** que se tocan en vez de teclear |
| **Edición** | Arregla el error, huecos largos | `EditorRust.svelte`: CodeMirror 6 cargado con `import()` diferido; diagnósticos subrayados; `EditorState.changeFilter` si solo deben editarse ciertos rangos |
| **Taller** | Caja del distrito en escritorio, taller libre | CodeMirror completo + diagnósticos reales de `rustc` mientras escribes (`--emit=metadata` con 800 ms de pausa) |

Detalles que importan a un hispanohablante principiante:

- **Teclado español:** `{ } [ ] | # \ ~` van con AltGr y las tildes con teclas muertas. En un
  editor del DOM lo resuelve el navegador (en Bevy era un riesgo alto). Se prueba igualmente en S4
  con teclados de España y Latinoamérica. Barra opcional de teclas de Rust (`{ }`, `&`, `&mut`,
  `::`, `->`, `=>`) como ayuda.
- **Posiciones de los errores:** `rustc` da `byte_start` en bytes UTF-8; CodeMirror cuenta en
  unidades UTF-16. Con tildes en cadenas o comentarios, los bytes no coinciden. **Se convierte
  siempre por línea y columna** (`line_start`, `column_start`), nunca por `byte_start`.
- **Comparación de respuestas:** la decide el núcleo con `ra-ap-rustc_lexer` (el lexer real del
  compilador): `& str`, `&str` y `&  str` dan las mismas fichas. Lo que se *ve* usa Lezer; lo que
  se *evalúa* usa el lexer de `rustc`.
- **Errores en dos idiomas:** el mensaje original en inglés (hay que aprender a leerlo) y la
  ficha del Escribano en español, buscada por código en `errores-rustc.toml`.

### 4.10 Arte, 3D y audio (lo que afecta a la arquitectura)

Lo que sigue incorpora las desviaciones 1 a 9 de arte §10, medidas en este equipo (K75). El
formato y los presupuestos de cada recurso los fija arte.

- **Blender es la fuente; el tiempo real es opcional.** Un mismo `.blend` por tipo de caja
  (hucha, caja fuerte, caja del distrito) y la puerta de la cámara del Banco produce, con scripts
  `bpy` lanzados por `cargo xtask arte` (`blender -b ... -P ...`), con la vista de color **AgX**:
  1. **Fase 1:** la apertura en **24 fotogramas como imágenes sueltas** (no en hojas de sprites),
     en versión noche y día; el día es **la misma escena con luz de taller y celadón**, no un
     contorno de plano técnico. El **dial es SVG** sobre una capa de la caja sin dial: gira a
     cualquier ángulo y pesa unos 4 KB. Los fondos se exportan a 1280 × 720, sin versión 2x. Los
     nombres de archivo llevan *hash* (`<ámbito>_<recurso>_<modo>_<escala>[_<fot.>].<hash>`).
  2. **Fase 2 (si S6 lo avala):** `.glb` comprimido con `gltf-transform` y cargado con Threlte
     solo en la caja del distrito y en la cámara final, con *render* bajo demanda; las imágenes
     siguen como alternativa («Escena 3D: nunca», equipos modestos, movimiento «ninguno»).
- **El único momento orquestado es «la apertura»** (de B y A): se lanza con «Girar la manivela»;
  el dial gira a la combinación, la cerca cae en las muescas, los pestillos se retiran uno a uno,
  la luz de sodio entra en la interfaz y el botín sube. **2,6 s** completa (caja del distrito y
  cámara final) y unos 0,8 s corta (cajas normales); se salta con clic, Espacio, Escape o cualquier
  tecla (K59; dirección §5.2). Todo lo demás se mueve solo en respuesta al jugador.
- **2D:** Inkscape para el plano (SVG con un `<a>` real por parada), insignias e iconos
  (`currentColor` y variables CSS para heredar el modo de color).
- **Audio:** módulo propio sobre Web Audio (igual en navegador y WebView2): buses con `GainNode`
  (general, música, ambiente, efectos e interfaz; canon d.14), contexto creado tras el primer
  gesto, música en pausa con la pestaña oculta. Formato **Opus en WebM con AAC de respaldo**, con
  una sonda real de lo que el navegador reproduce. Los **subtítulos de sonido son una banda visual**
  con `aria-hidden`, no una región `aria-live`: los eventos se anuncian al lector de pantalla con su
  propio texto. Sonidos CC0 listados en `/creditos`.

### 4.11 Rendimiento: presupuestos (CI falla si se superan)

Las cifras son las del canon d.17 (K71 y K99).

| Recurso | Cuándo se carga | Presupuesto (brotli) |
|---|---|---|
| Interfaz inicial (Svelte, rutas, tema) | Al abrir | ≤ 100 KB |
| `nucleo_web_bg.wasm` | Durante la portada (precarga) | ≤ 200 KB, perfil `wasm` [estimación: incluye el lexer de rustc y `memoria`] |
| Fuentes de la primera pantalla (Archivo y Besley, subconjunto latino) | Al abrir | ≤ 90 KB; Recursive y Atkinson Hyperlegible Next, diferidas |
| Arte y contenido de la primera pantalla | Al abrir | ≤ 60 KB de arte y ≤ 40 KB de contenido |
| `indice.json` + JSON de un distrito | Al abrir / al entrar al distrito | ≤ 20 KB + ≤ 40 KB |
| Arte de una parada / audio de una parada | Al entrar en la parada | ≤ 300 KB / ≤ 1,2 MB (diferido, solo con sonido) |
| CodeMirror | Primer reto con edición | ≤ 160 KB |
| three.js + Threlte + `.glb` (fase 2) | Primera apertura en 3D | ≤ 250 KB + ≤ 1,5 MB |
| **Primera pantalla jugable** (la primera rueda del prólogo, lista para responder) | | **≤ 490 KB**, la suma de las cuatro primeras filas; ≤ 4 s en un móvil medio con 4G |
| Memoria total de la pestaña | | ≤ 250 MB tras 1 h de juego |
| Módulo de datos de uso [usuario U04] | Solo tras consentir, fuera de la primera pantalla | ≤ 8 KB (no cuenta en los 490 KB; plan maestro 6.11.6) |
| **Instalador de Windows** | | **≤ 60 MB** [canon K71]: recursos ≤ 32 MB (arte ≈ 6 MB y audio Opus ≈ 21 MB) y programa ≤ 25 MB (Tauri, wasmtime, interfaz y núcleo). Si el programa pasa de 25 MB, se prueba wasmi; si los recursos pasan de 32 MB, se baja la tasa del audio de escritorio. Nunca hay descarga obligatoria tras instalar: el escritorio funciona sin conexión desde la instalación |

### 4.12 Escalera de contribución (cómo el usuario participa mientras aprende)

| Peldaño | Qué toca | Qué necesita saber | Dónde lo aprendió |
|---|---|---|---|
| 1 | Un reto nuevo en TOML | Nada de programación; VS Code valida el esquema y CI le dice si la respuesta es falsa | — |
| 2 | Una página del plan del Jefe o una explicación | Markdown | — |
| 3 | Un tipo de insignia nuevo (`logro` en el código) | `enum` con datos y `match` | Parada 8, Casino Oriente |
| 4 | Un tipo de reto nuevo en `nucleo::evaluar` | `struct`, `impl`, `Result`, pruebas | Paradas 11 y 14 (Correos y Telégrafos, La Maqueta) |
| 5 | Una operación nueva del motor (`memoria`) | Módulos, traits, iteradores, pruebas con `insta` | Últimas paradas |
| 6 | El taller (`taller`) | Procesos, límites, `async` | Después del temario |
| 7 | La interfaz | Svelte y TypeScript (otra disciplina) | Fuera del juego |

Los peldaños 1-6 son contenido o Rust normal. El modo «Ver cómo está hecho» enseña, tras cada
respuesta, la función real del núcleo que la evaluó (marcada con `// rayos-x: inicio` y
`// rayos-x: fin`, extraída por `xtask`) con enlace al archivo en GitHub. Esos marcadores son lo
único que conserva el nombre antiguo, porque el jugador no los ve; en pantalla, «rayos X» es solo la
segunda pista del Tuerto (K11; canon b.10).

---

## 5. Retos de código real: escritorio, web y seguridad

### 5.1 Escritorio: el taller

```mermaid
sequenceDiagram
  participant J as Jugador
  participant UI as EditorRust (Svelte)
  participant T as Tauri: comando probar_reto
  participant R as rustc del jugador
  participant W as wasmtime
  J->>UI: Pulsa «Compilar y probar»
  UI->>T: invoke("probar_reto", { reto, codigo })
  T->>T: 1. Prefiltro con syn + tamaño ≤ 16 KB
  T->>T: 2. Carpeta temporal: codigo del jugador + arnés oculto del reto
  T->>R: 3. rustc --edition 2024 --target wasm32-wasip1 --error-format=json (Job Object, 20 s)
  alt No compila
    R-->>T: diagnósticos JSON
    T-->>UI: errores con línea, columna y código E0xxx
  else Compila
    R-->>T: reto.wasm
    loop una instancia nueva por prueba
      T->>W: ejecutar prueba n (combustible, época, 64 MB, sin archivos ni red)
      W-->>T: salida (≤ 64 KB) + estado de salida
    end
    T-->>UI: InformeTaller { pruebas, salida, tiempo }
  end
  UI->>UI: motor.despachar(RegistrarTaller) → pines que suben, explicación
```

**Comandos de Tauri (los únicos que la interfaz puede llamar, declarados en
`capabilities/predeterminada.json`):**

| Comando | Qué hace |
|---|---|
| `estado_taller` | `rustc --version` (exige ≥ 1.85 por la edición 2024) y si está el target `wasm32-wasip1` |
| `preparar_taller` | Solo tras pulsar «Preparar el taller» y confirmar: ejecuta `rustup target add wasm32-wasip1` y muestra su salida en vivo |
| `comprobar_codigo` | `rustc --emit=metadata` para avisos mientras se escribe (tipos y préstamos, sin generar código) |
| `probar_reto` | El flujo del diagrama |
| `guardar_partida`, `cargar_partida`, `exportar_partida`, `importar_partida` | Persistencia (4.5) |

**Límites y medidas:**

| Fase | Medida | Valor (comprobado en S2) |
|---|---|---|
| Antes de compilar | Tamaño máximo del código | 16 KB |
| | Prefiltro con `syn`: rechaza `include_str!`, `include_bytes!`, `env!`, `option_env!`, `#[path]`, `extern`, `#[link]`, `unsafe` (salvo en retos que lo enseñen) | Mensaje claro: «Este reto no permite leer archivos del ordenador mientras compila» |
| Compilación | `rustc` directo, sin Cargo (sin dependencias ni `build.rs`) | — |
| | Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME`, `RUSTUP_TOOLCHAIN`; directorio de trabajo = carpeta temporal | — |
| | Job Object (`windows-sys`): memoria del trabajo, **procesos activos ≤ 8**, matar al cerrar | 1 GB; 20 s de reloj |
| Ejecución | wasmtime sin carpetas abiertas (*preopens*), sin red, sin variables de entorno | — |
| | Combustible + interrupción por época | 1,8 s por prueba, contados con el reloj real y no por número de épocas [medido en S2] |
| | `StoreLimits`: memoria lineal | 64 MB |
| | Salida estándar y de error a tuberías en memoria con tope | 64 KB |
| | Entrada estándar preparada por el reto | — |
| | **Una instancia por prueba** (el módulo se compila una vez y se instancia N veces; el arnés recibe el número de prueba como argumento WASI) | Un `panic!` en la prueba 3 no oculta el resultado de la 4 |

Notas:

- **Por qué `wasm32-wasip1` y no un `.exe`:** aislamiento real (el programa no puede tocar archivos
  ni red aunque lo intente) y no hace falta el enlazador de MSVC: los targets WASM enlazan con
  `rust-lld`, que viene con `rustup`. El comité comprobó que `rust-lld.exe` y `wasm-component-ld.exe`
  están en la toolchain del usuario [verificado]; que compile en un Windows **sin** Build Tools se
  prueba en S2, porque el equipo de desarrollo sí las tiene [verificado] y no sirve de prueba.
- **Por qué no limitar a 1 proceso:** `rustc` lanza el enlazador como proceso hijo (y en los
  targets WASM hay además un envoltorio). Un límite de un solo proceso, como proponía B, haría
  fallar todas las compilaciones.
- **Versión de Rust del jugador:** puede no ser la 1.100. El taller juzga por **pruebas** (pasa o
  no pasa), no por el texto de los mensajes, así que es robusto a versiones. Si es anterior a la
  1.85, se pide `rustup update`.
- **Sin Rust instalado:** el taller lo detecta y muestra «Preparar el taller» (antes «golpe 0»,
  K20): cómo instalar `rustup` (instalar Rust es parte de aprender Rust). El resto del juego
  funciona sin Rust.
- **wasmtime o wasmi:** se empieza con wasmtime 51 (el *sandbox* es su producto principal y está
  muy auditado). Si S2 mide que el programa del instalador (Tauri, wasmtime, interfaz y núcleo)
  pasa de 25 MB, el sub-presupuesto de d.17 (K71), se cambia a wasmi 2.0.6 (intérprete pequeño,
  también con combustible; de sobra rápido para programas de principiante). Los nombres exactos de
  la API de WASI *preview 1* de wasmtime 51 se confirman en S2.
- **Retos de varios archivos (K82):** un reto puede traer varios archivos (`[[archivo]]`, motor §1
  y §5). El taller los acepta todos y su prefiltro admite `mod x;` solo si `x.rs` es uno de ellos.
  Biblioteca y binario se compilan en dos invocaciones de `rustc`. Sin Cargo no hay dependencias:
  `rand` se enseña con el mensaje real de `rustc` y las etapas que lo usan llevan un módulo propio
  `azar`. El prefiltro rechaza las macros que leen en tiempo de compilación (`include_str!`,
  `env!`...), no la ruta `std::env`.
- **La fase PF5 del Banco Central (K43):** es la única que recibe algo del exterior: una carpeta
  temporal y una variable de entorno fijadas por el arnés. La PF6 ejecuta el programa como módulo
  WASM con entrada y salida por tuberías, una sola vez por atraco y con todos los turnos juntos
  [verificado en S10] (los *spikes* S9 a S12 son del plan maestro, 6.13).

### 5.2 Web: qué se hace, qué no y por qué

| Se hace en la web | No se hace en la web | Por qué |
|---|---|---|
| Todos los tipos de reto cerrados: elegir, ¿compila?, ¿qué imprime?, huecos, elegir tipo, arreglar (con opciones o con arreglos aceptados), ordenar líneas, minijuegos | Compilar o ejecutar código escrito libremente | No hay servidor que compile (prohibido por el brief) y compilar `rustc` en el navegador es experimental |
| La caja del distrito en modo **montaje**: ordenar el programa completo, rellenar sus huecos y predecir su salida (todo verificado en CI con `rustc`); en `J00` a `J04` el último paso se teclea sin fichas (K81) | Comprobar un arreglo que no esté en la lista de aceptados | Sin compilar no se puede juzgar honestamente. Mensaje: «No puedo comprobar este arreglo sin compilarlo. Pruébalo en la versión de escritorio o en el Playground oficial.» |
| Botón «Abrir en el Playground oficial»: abre `play.rust-lang.org` en otra pestaña con el código del jugador, como el botón *Run* de la documentación de Rust. Antes, un aviso: «Tu código se abrirá en play.rust-lang.org, el servicio del proyecto Rust.» | Llamar a la API del Playground desde el juego o desde un Worker propio | Su README no publica condiciones de uso para terceros [verificado]; solo pide contactar si algo puede afectar al servicio. Solo con permiso escrito. |
| «Llévate este reto al escritorio»: exportar partida + enlace de descarga | Análisis de sintaxis con `syn` en el navegador | Dar solo errores de sintaxis haría creer que «compila» cuando no |
| «Escribir con red» (K81): en las paradas 0 a 4, el cuerpo de `main` de hasta 8 líneas, comparado por fichas del lexer con programas aceptados que la CI ya compiló | `rustc` en el navegador | Línea de investigación después de la v1: opcional, etiquetada como experimental, con descarga voluntaria de decenas de MB y cabeceras COOP/COEP solo en su ruta |

### 5.3 Postura de seguridad

**Modelo de amenazas:**

| Activo | Amenaza | Probabilidad | Medida |
|---|---|---|---|
| Servidores propios (Cloudflare, VM) | Ejecutar código de desconocidos | **Eliminada por diseño** | La web es solo archivos estáticos: no hay ningún punto que ejecute código enviado por jugadores. El Worker de los datos de uso [usuario U04] solo recibe hechos del juego, nunca código ni texto libre (plan maestro 6.11.6). La VM solo sirve el juego de terminal (ya aislado con systemd). |
| Equipo del jugador (escritorio) | Su propio código con un bucle infinito, una bomba de memoria o una salida gigante | Alta (accidental) | Límites de la tabla 5.1. Equivale a `cargo run`, pero más seguro. |
| Equipo del jugador | Código que intenta leer archivos al compilar (`include_str!`) o al ejecutarse | Baja (es su propio código) | Prefiltro + `rustc` con entorno vacío + ejecución WASM sin carpetas ni red. Aunque se colara algo, lo leído solo podría mostrarse en su propia pantalla. |
| Equipo del jugador | Contenido malicioso (arnés de pruebas) | Muy baja en v1 | El contenido viene dentro del instalador firmado por el actualizador; **no hay retos de la comunidad en v1**. Si algún día los hay, el sandbox WASM ya es la defensa principal y habrá que revisar el prefiltro. |
| Equipo del jugador | Que la interfaz (JavaScript) lance procesos | Baja | Sin plugins `shell` ni `fs`; solo los comandos de 5.1; argumentos de `rustc` fijados por el backend; CSP estricta; nunca se cargan URLs remotas en la ventana. |
| Actualizaciones | Instalador o actualización falsificados | Baja | `tauri-plugin-updater` con firma propia (clave privada como secreto de GitHub); SHA-256 publicado en cada Release. |
| Partida del jugador | Pérdida o corrupción | Media | Validación en Rust al cargar, escritura atómica, copias rotativas, exportación. |
| Privacidad | Datos personales | Muy baja | Sin cuentas. El único envío a terceros es el botón explícito del Playground. **Nota (U04):** esta fila decía «sin analítica, sin red salvo descargar el propio juego»; con la decisión U04 = (b) hay datos de uso opcionales, apagados por defecto, sin identificadores persistentes y sin texto libre, enviados a un Worker propio en `/datos/*`. Su diseño, la privacidad y la ley están en el plan maestro 6.11.6 (K79) [usuario U04]. |
| Infraestructura del Playground | Abuso de un servicio comunitario | — | No se automatiza ninguna llamada a su API. |

---

## 6. Despliegue y CI/CD

### 6.1 La web: Cloudflare Workers con archivos estáticos

Se usa **Workers con archivos estáticos (sin código de Worker)** y no Pages: según la propia
documentación de Pages citada por varias fuentes, Cloudflare recomienda empezar los proyectos
nuevos en Workers [verificado de forma indirecta]. Límites relevantes [verificado en la
documentación oficial]: 25 MiB por archivo y 20.000 archivos por versión en el plan gratuito; el
mayor archivo de C+ ronda los 250 KB. Las peticiones a archivos estáticos no consumen las 100.000
peticiones diarias dinámicas del plan gratuito [según fuentes de terceros].

**Nota (U04 y U05).** El Worker del juego sigue siendo solo archivos estáticos. Los datos de uso
opcionales los recibe **otro Worker**, con una base D1, en la ruta del mismo origen `/datos/*`,
reservada (canon b.8): la CSP `connect-src 'self'` no cambia y el *service worker* no intercepta
esa ruta. El diseño completo está en el plan maestro 6.11.6 [usuario U04]; el paso del dominio
principal al juego nuevo, en 6.11.5 [usuario U05].

```jsonc
// deploy/cloudflare/wrangler.jsonc
{
  "name": "revientacajas",
  "compatibility_date": "2026-12-01",
  "assets": {
    "directory": "../../app/build",
    "not_found_handling": "single-page-application"   // los enlaces profundos devuelven index.html
  },
  "routes": [{ "pattern": "revientacajas.joseardiles.online", "custom_domain": true }]
}
```

```text
# app/static/_headers
/*
  Content-Security-Policy: frame-ancestors 'none'; base-uri 'self'; object-src 'none'; form-action 'none'
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()
/_app/immutable/*
  Cache-Control: public, max-age=31536000, immutable
/contenido/distritos/*
  Cache-Control: public, max-age=31536000, immutable
/contenido/indice.json
  Cache-Control: no-cache
```

**CSP de scripts:** la página SPA de SvelteKit arranca con un script en línea, así que una
cabecera `script-src 'self'` como la de la propuesta C probablemente lo bloquearía. La parte de
scripts la genera SvelteKit con *hashes* (`csp: { mode: "hash", directives: { "script-src":
["self", "wasm-unsafe-eval"], "style-src": ["self", "unsafe-inline"] } }`) en una etiqueta
`<meta>`; la cabecera añade lo que una `<meta>` no puede expresar (`frame-ancestors`).
`'wasm-unsafe-eval'` es lo mínimo que necesita WebAssembly. `style-src 'unsafe-inline'` se acepta
porque CodeMirror y las transiciones inyectan estilos (riesgo bajo frente a scripts). S7 lo dejó en
cero errores de CSP. Si la cabecera lleva `default-src`, tiene que repetir `script-src` con los *hashes*
de cada compilación y `style-src`: el navegador aplica la cabecera y la `<meta>` a la vez [medido en S7]
(plan maestro, 6.11.1).

### 6.2 Qué pasa con la VM de Oracle y el túnel

**Decisión:** la VM se queda, con un solo papel: servir el **modo clásico** de terminal (ttyd) en
**`revientacajas-terminal.joseardiles.online`**. No compila ni sirve nada del juego nuevo.

> **Nota (U05).** Decidiste publicar el MVP en el dominio principal ya en H1 [usuario U05]. El
> calendario y el paso a paso vigentes son los del plan maestro 6.11.2 y 6.11.5: el modo clásico
> responde también en `revientacajas-terminal` desde el cierre de H1a (semana del 22-03-2027,
> WE04); el día de publicar la `v0.1.0`, una **ruta** del Worker se pone delante del registro que
> ya existe, sin hueco de DNS (WE05), y la limpieza (de ruta a dominio personalizado) llega 7 a 14
> días después. La tabla de migración de este apartado se conserva como historia: su corte entre
> los pasos 4 y 5 ya no se hace el día del lanzamiento.

- **Por qué ese nombre y no `terminal.revientacajas.joseardiles.online`** (propuesta C): el
  certificado universal gratuito de Cloudflare cubre solo el dominio raíz y un nivel de
  subdominio; los de dos niveles «no sirven un certificado válido» [verificado en la
  documentación de Cloudflare].
- **Por qué no apagarla:** cuesta cero (Always Free), el modo clásico sigue siendo útil y es el
  final de la ruta de lectura. Si con el tiempo nadie lo usa, se apaga sin afectar al juego nuevo.
  Oracle puede reclamar instancias Always Free inactivas según su política de uso [a verificar
  por el usuario]; no es crítico porque el juego principal no depende de la VM.

**Migración sin perder el servicio (la ejecuta el usuario; este plan solo la describe):**

| Paso | Dónde | Qué |
|---|---|---|
| 1 | VM | Añadir a `/etc/cloudflared/config.yml` una regla `hostname: revientacajas-terminal.joseardiles.online` → `http://localhost:7681`, **sin quitar** la actual. |
| 2 | VM | `cloudflared tunnel route dns revientacajas revientacajas-terminal.joseardiles.online` y reiniciar `cloudflared`. Comprobar que el clásico abre en el nombre nuevo. |
| 3 | GitHub Actions | Desplegar el Worker y probarlo en su URL `*.workers.dev`. |
| 4 | Panel de Cloudflare | Borrar el registro DNS `revientacajas` que apunta al túnel (un dominio personalizado de Worker no se puede crear si ya existe ese registro). |
| 5 | Panel o `wrangler` | Asignar `revientacajas.joseardiles.online` al Worker como dominio personalizado (Cloudflare crea el registro y el certificado). |
| 6 | VM | Quitar la regla antigua de `config.yml` y reiniciar `cloudflared`. |
| 7 | Repositorio | Actualizar `README.md` («Juega online» y «Modo clásico») y `deploy/README.md`. |

Entre los pasos 4 y 5 hay un corte de alrededor de un minuto [estimación]; conviene hacerlo a una
hora tranquila.

### 6.3 Escritorio: distribución

| Aspecto | Decisión |
|---|---|
| Formato | Instalador **NSIS** (`Revientacajas_x.y.z_x64-setup.exe`) en modo «solo para este usuario» (sin permisos de administrador). MSI no en v1. |
| WebView2 | `downloadBootstrapper`: Windows 10 y 11 ya lo traen, no añade peso. |
| Dónde | **GitHub Releases** del repositorio, creadas como **borrador**: el usuario decide cuándo publicar. La web enlaza a la última versión: «Descargar para Windows (necesario para el taller)». |
| Actualizaciones | `tauri-plugin-updater` con `latest.json` firmado en la Release. La clave privada va como secreto `TAURI_SIGNING_PRIVATE_KEY`; nunca en el repositorio. |
| Firma de código | Sin firma en v1: SmartScreen avisará de «editor desconocido». La página de descarga lo explica con capturas y publica el SHA-256. Firmar (certificado o servicio de firma de Microsoft) es una decisión de coste del usuario para más adelante. |
| Configuración clave de Tauri | `identifier: "online.joseardiles.revientacajas"`, `frontendDist: "../app/build"`, `devUrl: "http://localhost:5173"`, `beforeBuildCommand: "cargo xtask web"`, CSP propia (6.1 + `connect-src ipc: http://ipc.localhost`), sin `withGlobalTauri` (se usa `@tauri-apps/api`). |
| Otras plataformas | macOS y Linux: fuera de la v1 (Tauri lo permite; falta probar el Job Object equivalente). |

### 6.4 CI/CD con GitHub Actions

Versiones de las acciones comprobadas el 16-12-2026 [verificado]: `actions/checkout` v7.0.1,
`actions/setup-node` v7.2.0, `actions/upload-artifact` v7.0.2, `Swatinem/rust-cache` v2.9.3,
`taiki-e/install-action` v2.91.2, `tauri-apps/tauri-action` `action-v1.0.0`,
`cloudflare/wrangler-action` v4.1.3. (Las propuestas A y B usaban `checkout@v4`, ya antigua.)

**Política:** la integración continua corre sola en cada *push* y *pull request*; **el despliegue
y las publicaciones nunca son automáticos**: los lanza el usuario a mano o con una etiqueta, y el
entorno `produccion` de GitHub exige su aprobación.

```yaml
# .github/workflows/ci.yml (resumen)
name: ci
on:
  push: { branches: [main] }
  pull_request:
permissions: { contents: read }
jobs:
  rust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show                      # instala 1.100.0 + targets de rust-toolchain.toml
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --exclude revientacajas-escritorio --all-targets -- -D warnings
      - run: cargo test                       # el juego de terminal, como dice el README
      - run: cargo build --examples           # las 14 etapas siguen compilando
      - run: cargo test -p nucleo -p memoria  # lógica y motor didáctico, en segundos

  contenido:                                  # la verdad la decide rustc
    needs: rust
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show
      - uses: Swatinem/rust-cache@v2
      - run: cargo xtask contenido --verificar

  web:
    needs: rust
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show
      - uses: Swatinem/rust-cache@v2
      - uses: actions/setup-node@v7
        with: { node-version: 24, cache: npm, cache-dependency-path: app/package-lock.json }
      - run: cargo install wasm-bindgen-cli --version 0.2.130 --locked
      - run: cargo xtask web                   # wasm + contenido + npm ci + build
      - run: npm run --prefix app check        # svelte-check: tipos y accesibilidad
      - run: npm run --prefix app test         # vitest
      - run: cargo xtask presupuesto app/build
      - run: npx --prefix app playwright install --with-deps chromium firefox webkit
      - run: npm run --prefix app e2e          # recorridos + axe en noche, día y movimiento reducido
      - uses: actions/upload-artifact@v7
        with: { name: web, path: app/build }

  taller-windows:                             # el Job Object y wasmtime solo se prueban en Windows
    needs: rust
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show
      - uses: Swatinem/rust-cache@v2
      - run: cargo test -p taller             # bucle infinito cortado, salida recortada, include_str! rechazado
```

```yaml
# .github/workflows/web.yml: despliegue SOLO a mano o con etiqueta web-v*
name: web
on:
  workflow_dispatch:
  push: { tags: ["web-v*"] }
jobs:
  desplegar:
    runs-on: ubuntu-latest
    environment: produccion                   # requiere la aprobación del usuario
    steps:
      - uses: actions/checkout@v7
      # ... mismos pasos de compilación que en ci.yml ...
      - uses: cloudflare/wrangler-action@v4
        with:
          apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          accountId: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
          command: deploy --config deploy/cloudflare/wrangler.jsonc
```

```yaml
# .github/workflows/escritorio.yml: al crear una etiqueta v*
name: escritorio
on:
  push: { tags: ["v*"] }
jobs:
  windows:
    runs-on: windows-latest
    environment: produccion
    steps:
      - uses: actions/checkout@v7
      - run: rustup show
      - uses: Swatinem/rust-cache@v2
      - uses: actions/setup-node@v7
        with: { node-version: 24, cache: npm, cache-dependency-path: app/package-lock.json }
      - run: cargo install wasm-bindgen-cli --version 0.2.130 --locked
      - uses: tauri-apps/tauri-action@action-v1.0.0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
        with:
          projectPath: escritorio
          tagName: ${{ github.ref_name }}
          releaseName: "Revientacajas ${{ github.ref_name }}"
          releaseDraft: true
```

Mantenimiento: `dependabot.yml` mensual, agrupando por ecosistema (cargo, npm, actions). Las
actualizaciones mayores (Tauri 3, TypeScript 7.1, wasmtime 52) se hacen en una rama aparte.

Secretos necesarios (los crea el usuario en GitHub): `CLOUDFLARE_API_TOKEN` (permiso solo de
Workers en la cuenta), `CLOUDFLARE_ACCOUNT_ID`, `TAURI_SIGNING_PRIVATE_KEY`.

---

## 7. Riesgos, mitigaciones y spikes iniciales

### 7.1 Riesgos principales

Los riesgos técnicos llevan el prefijo `RT` (canon a.3, K91); hasta la tarea FP3 se numeraban R1
a R15, y el canon aún cita R9 y R15 con esa numeración (ahora RT9 y RT15). El registro general de
riesgos es el del plan maestro (7.10).

| # | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| RT1 | **Dos lenguajes para un principiante** en solitario: más herramientas y cambios de contexto | Alta | Medio | Frontera única y estrecha (`despachar`); tipos generados; la UI no contiene reglas; escalera de contribución con 6 peldaños antes de tocar TypeScript. |
| RT2 | **Contenido que enseña algo falso** (respuesta mal marcada, guion que contradice al compilador) | Media | **Alto** | `xtask contenido --verificar` con `rustc` real en cada *push*; triple coherencia de guiones; instantáneas de mensajes al actualizar Rust. |
| RT3 | **El comprobador de juguete se equivoca** en un caso no previsto | Media | Alto | Solo se usa con guiones escritos a mano y contrastados con `rustc`; modela NLL; `proptest` con propiedades; ante la duda, el guion manda y CI avisa. |
| RT4 | **Ambición visual** que retrasa lo pedagógico (3D, arte, sonido) | Alta | Alto | Un solo momento audaz; sprites prerenderizados en fase 1 y 3D en tiempo real solo en fase 2; regla «aprender va antes que adornar». |
| RT5 | **Frontera Rust-TS con fricción** (enums de `tsify`, `serde-wasm-bindgen` sin versiones nuevas desde 2024) | Media | Medio | Spike S1; alternativa `ts-rs`; plan B Leptos solo para `app/`. |
| RT6 | **Cambios del ecosistema JS** (Kit 3 recién salido, TS 7) | Media | Bajo-medio | Versiones fijadas con *lockfile*; TS 6.0.3 hasta que Kit acepte 7.1; actualizaciones agrupadas y en rama. |
| RT7 | **El taller no funciona en un Windows sin Build Tools** | Baja | Medio | S2 en Windows Sandbox; si falla, «Preparar el taller» (antes «golpe 0», K20) guía la instalación de las Build Tools desde el instalador de `rustup`. |
| RT8 | **Seguridad del taller** (fallo en el prefiltro o en los límites) | Baja | Medio | Ejecución WASM sin capacidades; pruebas específicas en `taller-windows`; sin contenido de terceros en v1. |
| RT9 | **Instalador grande** por wasmtime | Media | Bajo | Presupuesto de 60 MB con dos sub-presupuestos (canon d.17, K71); wasmi como reserva si el programa pasa de 25 MB. |
| RT10 | **Pérdida de la partida en el navegador** | Media | Medio | `storage.persist()`, aviso visible, exportación en un clic. |
| RT11 | **CSP que rompe el arranque** de SvelteKit o los estilos de CodeMirror | Media | Bajo | Modo `hash` de SvelteKit; S7 sin errores de consola. |
| RT12 | **SmartScreen asusta** con el instalador sin firmar | Alta | Bajo | Explicación en la página de descarga, SHA-256; firma cuando compense. |
| RT13 | **Migración del dominio** deja el juego sin servicio | Baja | Bajo | Paso a paso del plan maestro 6.11.5 [usuario U05]: el día del lanzamiento, una ruta del Worker sin hueco de DNS; la limpieza, días después y a una hora tranquila. |
| RT14 | **Rendimiento en móviles modestos** | Media | Medio | Presupuestos en CI; sprites en vez de 3D en móvil; animar solo `transform` y `opacity`. |
| RT15 | **El repositorio no declara licencia** | Segura | Bajo | **U01 decidida (a)** el 16-12-2026 [usuario U01]: código MIT o Apache-2.0 (la convención de Rust) y contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código; la aplica la tarea FP5. Fuentes OFL y sonidos CC0, listados en `/creditos`. |

### 7.2 Spikes de validación (fase 0, unas dos semanas [estimación])

Cada spike es un prototipo que se tira o se aprovecha, con un criterio de éxito medible. Se hacen
en este orden porque los primeros desbloquean a los demás. El plan maestro (6.13) añade S9 a S12;
S12 prueba de punta a punta los datos de uso [usuario U04].

| Spike | Qué se construye | Criterio de éxito | Si falla |
|---|---|---|---|
| **S1. Esqueleto de punta a punta** (2-3 días) | *Workspace* con el paquete raíz intacto; `nucleo` con un reto «¿compila?»; `nucleo-web` con `tsify`; página Svelte que lo pinta, responde y muestra el veredicto; la misma compilación dentro de Tauri | `cargo run` en la raíz sigue lanzando el juego de terminal y `cargo run --example etapa01_hola` sigue funcionando; cambiar un campo en Rust hace fallar `svelte-check`; recarga de un componente < 1 s; cambio en Rust visible en la UI ≤ 10 s; WASM ≤ 200 KB brotli (canon d.17); Tauri arranca en modo desarrollo | Probar `ts-rs`; si sigue mal, plan B: `app/` en Leptos con los mismos crates |
| **S2. Taller en un Windows limpio** (2-3 días) | `crates/taller` + comando de Tauri; probado en **Windows Sandbox** (incluido en Windows 11 Pro; lo activa el usuario) con solo `rustup` y `wasm32-wasip1`, **sin** Build Tools | Compila y ejecuta un «hola»; un bucle infinito se corta en ≤ 2 s; una salida de 10 MB se recorta a 64 KB; un `panic!` en la prueba 3 no oculta la 4; `include_str!("C:/Windows/win.ini")` se rechaza con mensaje claro; una bomba de memoria se detiene; programa del instalador ≤ 25 MB (instalador completo ≤ 60 MB, K71) | Sin Build Tools no enlaza: documentarlo en «Preparar el taller». Programa grande: wasmi |
| **S3. Motor didáctico** (3-4 días) | `memoria` con `aplicar`, NLL y `disponer`; guion «mover un String» y uno de `&mut` doble; `Escenario.svelte` con `crossfade` | Instantáneas `insta` estables; el comprobador produce E0382 y E0499 donde `rustc` los produce; `xtask` detecta un guion falso puesto a propósito; 60 fps en un portátil modesto; versión con movimiento reducido; NVDA lee la narración de cada paso | Si la animación por diferencias no basta: Motion (MIT) |
| **S4. Editor** (2 días) | `EditorRust` diferido con tema por variables, diagnósticos y rangos editables; `CodigoLeible` con huecos `<input>` | AltGr y teclas muertas (teclados de España y Latinoamérica) en Chrome, Firefox, WebKit (Playwright) y WebView2; diagnóstico bien colocado en una línea con tildes; CodeMirror ≤ 160 KB brotli | Barra de teclas de Rust como red de seguridad |
| **S5. Contenido** (2 días) | 10 retos de todos los tipos en TOML, esquema con `schemars` y `.taplo.toml`, `xtask contenido --verificar` | VS Code autocompleta y marca un campo mal escrito; la verificación detecta 3 retos mal etiquetados a propósito (código de error equivocado, salida equivocada, «compila» falso); tarda ≤ 2 min | Ajustar el formato antes de escribir el temario |
| **S6. Arte** (2-3 días) | Un `.blend` de caja fuerte; script `bpy` que renderiza la capa sin dial (el dial es SVG) y la apertura (24 fotogramas sueltos) en noche y día (K75); opcional: `.glb` + Threlte | Arte de la parada ≤ 300 KB; apertura fluida con imágenes sueltas y CSS 3D; (opcional) Threlte ≥ 50 fps en gráfica integrada con ≤ 250 KB de JS diferido | Sin Threlte: la fase 2 se queda con imágenes prerenderizadas |
| **S7. Despliegue** (1 día) | Worker en una URL `*.workers.dev` con `_headers`, CSP y *service worker* | Enlace profundo funciona; cero errores de CSP; Lighthouse accesibilidad ≥ 95; carga ≤ 4 s en 4G simulado; funciona sin conexión tras la primera visita; Opus en WebM y su respaldo AAC suenan en WebKit (K75) | Ajustar CSP o caché |
| **S8. Tema y accesibilidad** (1-2 días, junto a S1) | Tokens, `tema-inicial.js`, ajustes de modo de color, texto, movimiento y contraste | Sin destello de tema al recargar; texto al 200 % sin cortes; axe sin violaciones en noche y día; foco visible en todo | Corregir tokens con la dirección creativa |

**Regla de decisión:** si fallan **S1** o **S2** sin arreglo razonable, o dos cualesquiera de los
demás, se reabre esta ADR con los datos medidos.

### 7.3 Orden de construcción después de los spikes (resumen)

| Fase | Contenido | Resultado visible |
|---|---|---|
| 1. Rebanada vertical | Paradas 0 a 2, el alcance del MVP [usuario U03]; portada, plano, el plan del Jefe, la cerradura, explicación siempre visible; barras (botín, anillo de la parada, pilotos); 12 insignias (canon d.11); ajustes con noche/día, texto y movimiento; guardado y exportación; apertura con sprites; web publicada | Un principiante (el propio usuario, en su sesión de juego; no hay probadores externos [usuario FP9]) juega 30 minutos sin ayuda; axe sin errores |
| 2. El corazón de Rust | Paradas 3 a 6, con la propiedad, los préstamos y los *slices*; motor didáctico completo y minijuegos; taller e instalador de Windows; puerta 3D si S6 lo avaló | Lo que ninguna otra herramienta enseña igual |
| 3. Temario completo | Structs, enums y `match`, `Option`/`Result`, colecciones, traits, genéricos, tiempos de vida, iteradores; repaso nocturno; «Ver cómo está hecho» | Versión 1.0 |
| 4. Pulido | Auditoría de accesibilidad con NVDA, rendimiento en móvil, firma de código si procede | Presupuestos cumplidos |

El plan maestro detalla fechas y contenido; esta tabla solo fija el orden técnico.

---

## 8. Anexo A: registro de verificación

| # | Afirmación | Resultado | Cómo lo comprobó el comité |
|---|---|---|---|
| 1 | Leptos estable 0.8.23; 0.9.0-rc2 | **Cierto** | API de crates.io (`max_stable_version`) |
| 2 | `leptos-use` 0.20.0 depende de `leptos ^0.8`; sub-crate `leptos-use-color-mode` 0.20.1; `leptos_animate` 0.1.15 de `^0.8.20` | **Cierto** | Dependencias en la API de crates.io |
| 3 | La guía oficial de Tauri para Leptos está al día | **Falso**: dice «accurate as of Leptos version 0.6» | Documentación de Tauri 2 |
| 4 | Dioxus estable 0.7.10; 0.8.0-alpha.4 | **Cierto** | API de crates.io |
| 5 | Bevy 0.20.1; `bevy_egui` 0.43.2 exige egui `^0.36`; egui va por la 0.38.1 | **Cierto** | API de crates.io |
| 6 | AccessKit sin adaptador web oficial en diciembre de 2026 | **Cierto** (solo proyectos de terceros) | Búsqueda web; varias fuentes coinciden, una discrepa |
| 7 | Tauri 2.13.1 estable; 3.0.0-alpha.7 | **Cierto** | API de crates.io |
| 8 | wasmtime 51.0.1 estable (52 en RC); wasmi y `wasmi_wasi` 2.0.6 | **Cierto** | API de crates.io |
| 9 | SvelteKit 3.5.3 no admite TypeScript 7.0 | **Cierto**: `typescript: "^6.0.0 \|\| ^7.1.0"`, Node ≥ 22.17; la última TS es 7.0.2 | `npm view` |
| 10 | Svelte 5.61.1, Vite 8.4.4, CodeMirror 6.0.2 / view 6.44.3 / lang-rust 6.0.2, bits-ui 2.24.1, three 0.187.0, Threlte 8.7.0, Motion 15.0.3, wrangler 4.173.1, Playwright 1.66.0, axe 4.14.1 | **Cierto** | `npm view` |
| 11 | GSAP es gratis también para uso comercial | **Cierto**, pero con licencia propia de Webflow, no libre, con usos prohibidos | Página de la licencia estándar de GSAP |
| 12 | Límite de 25 MiB por archivo en los archivos estáticos de Workers | **Cierto** (y 20.000 archivos en el plan gratuito) | Documentación oficial de límites de Workers |
| 13 | Cloudflare recomienda Workers para proyectos nuevos | **Cierto** según fuentes que citan la documentación de Pages | Búsqueda web (indirecto) |
| 14 | El certificado universal cubre `terminal.revientacajas.joseardiles.online` | **Falso**: solo raíz y primer nivel | Documentación de Universal SSL |
| 15 | El README del Playground limita red, memoria y tiempo y no publica condiciones para terceros | **Cierto** | README de `rust-lang/rust-playground` |
| 16 | `actions/checkout@v4` es la versión actual | **Falso**: v7.0.1 (y `setup-node` v7.2.0, `upload-artifact` v7.0.2) | API de releases de GitHub |
| 17 | Toolchain del usuario: Rust 1.100.0, solo `x86_64-pc-windows-msvc`; `rust-lld.exe` y `wasm-component-ld.exe` incluidos | **Cierto** | `rustc`, `rustup`, carpeta de la toolchain |
| 18 | El equipo del usuario no tiene MSVC | **Falso**: tiene Visual Studio Build Tools 2026; por eso la prueba «sin MSVC» va a Windows Sandbox | `vswhere` |
| 19 | `tsify` 0.5.8 (actualizada en 2026), `ts-rs` 12.0.1, `schemars` 1.2.3, `ra-ap-rustc_lexer` 0.190.0, `win32job` 2.1.0 | **Cierto** | API de crates.io |
| 20 | Tamaño del WASM de Bevy de 5-9 MB comprimidos | **Sin verificar** (estimación de B) | — |
| 21 | `rustc --target wasm32-wasip1` enlaza sin MSVC | **Muy probable, sin verificar** (no se instalaron targets en el equipo del usuario) | Spike S2 |
| 22 | Contrastes de la paleta de arranque (anulada por el canon, K49) | **Calculados** (todos AA) | Fórmula de luminancia relativa de WCAG 2.x |

---

## 9. Anexo B: errores encontrados en las propuestas

| Propuesta | Error o punto débil | Corrección adoptada |
|---|---|---|
| C | Subdominio `terminal.revientacajas.joseardiles.online`: sin certificado válido con el plan gratuito | `revientacajas-terminal.joseardiles.online` |
| C | Script de tema en línea en `app.html` con una CSP `script-src 'self'` | Archivo externo `tema-inicial.js` |
| C | Cabecera CSP `script-src 'self'` que probablemente bloquea el arranque en línea de SvelteKit | CSP de scripts con *hashes* generados por SvelteKit (a verificar en S7) |
| C | Guiones como fotos completas del estado en cada paso: verbosos y pueden contradecirse | Guiones de operaciones + comprobador de juguete (de A y B) |
| C | Convertir el juego de terminal en cliente del núcleo | El terminal no se toca; la mecánica clásica se copia a `nucleo::clasico` |
| C | GSAP y Paraglide como dependencias | No se adoptan en v1 |
| C | `syn` en el navegador para errores de sintaxis | Descartado: induce a error |
| C | Se restaba un punto en «web + escritorio» por no compilar en la web | Es común a las tres; normalizado |
| A | Guía Tauri + Leptos presentada como vigente | Dice estar al día solo para Leptos 0.6 |
| A | Valor pedagógico 10 «ninguna otra llega» | Exagerado: lo didáctico está en los crates puros, que existen igual en C |
| A, B | `actions/checkout@v4` y similares | v7 |
| B | Job Object con «un solo proceso activo» para `rustc` | Rompería el enlazado: ≤ 8 procesos |
| B | Cadena de versiones egui fijada dos versiones por detrás | Motivo adicional para descartar egui como editor |
| B | Taller que compila a `.exe` nativo | Exige MSVC al jugador y no aísla: se usa `wasm32-wasip1` + wasmtime |
| C | Arnés que imprime una línea antes de cada prueba para sobrevivir a un `panic!` | Mejorado: una instancia nueva por prueba |

---

## 10. Anexo C: fuentes

- [Cloudflare Workers: límites de la plataforma (archivos estáticos)](https://developers.cloudflare.com/workers/platform/limits/)
- [Cloudflare Workers: archivos estáticos y modo SPA](https://developers.cloudflare.com/workers/static-assets/)
- [Cloudflare: limitaciones de Universal SSL](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/limitations/)
- [Pages o Workers para un sitio nuevo (The Orange Cloud Report)](https://orangecloud.report/guides/pages-or-workers/)
- [Cloudflare Pages vs Workers 2026 (mecanik.dev)](https://mecanik.dev/en/posts/cloudflare-pages-vs-workers-which-to-use-in-2026/)
- [Tauri 2: guía para Leptos](https://v2.tauri.app/start/frontend/leptos/)
- [rust-lang/rust-playground (README)](https://github.com/rust-lang/rust-playground)
- [GSAP: licencia estándar sin coste](https://gsap.com/standard-license)
- [egui-web-accesskit (adaptador de terceros)](https://github.com/Spodeian/egui-web-accesskit)
- [egui-accesskit-web (adaptador de terceros)](https://github.com/QCalentier/egui-accesskit-web)
- [Issue: árbol AccessKit en el DOM (fluent2-egui)](https://github.com/TheDancingDeveloper-org/fluent2-egui/issues/108)
- [Issue: la build web no expone árbol de accesibilidad (photocraft)](https://github.com/storytold/photocraft/issues/12444)
- API de crates.io (`https://crates.io/api/v1/crates/<crate>` y `/<versión>/dependencies`), consultada el 16-12-2026.
- Registro de npm (`npm view <paquete> version`, `peerDependencies`), consultado el 16-12-2026.
- API de releases de GitHub para las acciones, consultada el 16-12-2026.
- Las tres propuestas: `arquitectura-propuesta-rust-web.md`, `arquitectura-propuesta-bevy.md`, `arquitectura-propuesta-hibrido.md` (y sus fuentes, que el comité no repite aquí).
