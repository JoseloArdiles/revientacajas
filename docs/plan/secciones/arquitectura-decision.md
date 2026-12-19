# Decisión de arquitectura: Revientacajas gráfico

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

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
| Contenido | TOML (retos, niveles, guiones, logros) + Markdown (briefings), validados en CI con el `rustc` real y compilados a un JSON por nivel. |
| Web | Cloudflare Workers con archivos estáticos en `revientacajas.joseardiles.online`. **No compila código de nadie.** |
| VM de Oracle | Se queda sirviendo el modo clásico de terminal en `revientacajas-terminal.joseardiles.online`. Nunca compila código. |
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
| C1 | Riqueza de UI, animación y sensación de juego | **12** | Es lo primero que pide el usuario: menús, barras, logros, detalles. |
| C2 | Visualizaciones didácticas (propiedad, préstamos, pila y montón, tiempos de vida) | **12** | Es el corazón pedagógico: «explicaciones visuales». |
| C3 | Editor de código | **8** | Imprescindible para «rellena el hueco», «arregla el error» y el reto final, pero el 80-90 % de los retos no necesita un editor completo. |
| C4 | Web + escritorio | **10** | La web da alcance; el escritorio es el único sitio donde se compila código real. |
| C5 | Velocidad para llegar a un MVP bonito | **14** | Un solo desarrollador que está aprendiendo, con ayuda de IA. Ver algo bonito pronto es lo que mantiene vivo el proyecto. |
| C6 | Mantenibilidad (2-3 años, por un principiante con ayuda) | **10** | Rotura de APIs, dependencias, facilidad para encontrar ayuda. |
| C7 | Valor pedagógico de la arquitectura | **10** | Mide solo lo que *cambia* entre opciones: que el propio código del juego sea un ejemplo de Rust legible. El valor pedagógico del *contenido* (tipos de reto, explicaciones, CI con `rustc`) es igual en las tres y no puntúa aquí. |
| C8 | Accesibilidad | **10** | Público principiante; contraste AA, teclado, lector de pantalla, movimiento reducido. |
| C9 | Rendimiento y tamaño | **6** | Importa en móvil y en la primera visita, pero ninguna opción es inviable. |
| C10 | Riesgo técnico (10 = riesgo mínimo) | **8** | Probabilidad de quedarse atascado o de tener que rehacer. |

Una aclaración sobre C7: el brief dice que el objetivo es **un videojuego que enseñe Rust**, «no un
juego que solo esté hecho en Rust». Por eso C7 pesa lo mismo que la accesibilidad y no el doble.
El análisis de sensibilidad (1.4) muestra qué pasaría si pesara el doble.

### 1.2 Puntuación por celda (escala 1-10, con justificación)

| Criterio (peso) | A. Leptos + Tauri | B. Bevy | C. Svelte + núcleo Rust + Tauri |
|---|---|---|---|
| **C1** UI y animación (12) | **8.** HTML, CSS, SVG y Web Animations desde Rust: cubre todo lo que pide el diseño. Pierde frente a C en ecosistema (no hay biblioteca de componentes accesibles ni utilidades de transición tan maduras) y obliga a escribir más a mano. | **7.** La mejor sensación de «videojuego» (luz, cámara, 3D), pero menús, formularios, listas y texto largo cuestan mucho más y quedan menos pulidos; dos sistemas de UI (`bevy_ui` + egui) con aspecto distinto. Las partículas GPU (`bevy_hanabi`) no funcionan en WebGL2 según su propio README. | **9.** DOM + CSS + transiciones de Svelte (`crossfade`, `flip`, `tween`, `spring`) + bits-ui + Threlte para el 3D puntual. Lo más maduro que existe para interfaces animadas. No es 10 porque los efectos de motor (post-procesado, partículas masivas) cuestan más que en Bevy. |
| **C2** Visualizaciones didácticas (12) | **9.** SVG nítido, temas por variables CSS, y un modelo `Escena`/`Operacion` en Rust con comprobador de préstamos de juguete y disposición probada con instantáneas. La mejor ingeniería de las tres para que el diagrama no mienta. | **8.** Escenas animadas e interactivas nativas; los minijuegos (repartir llaves, estirar turnos) son su mejor idea. Pero el texto vive en un lienzo (no se amplía ni se lee con lector de pantalla en la web) y todo eso también se puede hacer con SVG y eventos de puntero. | **9.** SVG + Svelte, narración accesible y vista de tabla. Su modelo de datos (una foto completa por paso en TOML) es más frágil que el de A; con el motor de A dentro del núcleo (como se decide aquí) queda igual de sólido. |
| **C3** Editor de código (8) | **7.** CodeMirror 6 por interoperabilidad (`wasm-bindgen` + ESM empaquetado con esbuild): funciona, pero es una isla de JavaScript con API manual y depende de un patrón que la guía oficial no cubre. | **4.** `egui_code_editor` fijado en la 0.4.2 porque `bevy_egui` 0.43 exige egui 0.36 mientras egui va por la 0.38.1 [verificado]. Riesgo real con AltGr y teclas muertas del teclado español; sin accesibilidad en la web; teclado móvil «áspero». Su plan B es... CodeMirror superpuesto. | **9.** CodeMirror 6 nativo: huecos editables, diagnósticos, tema con variables CSS, móvil, accesible; el teclado español lo resuelve el propio navegador. |
| **C4** Web + escritorio (10) | **9.** El mismo `.wasm` corre en el navegador y en WebView2; Tauri 2 es maduro (instalador, actualizador, capacidades). | **6.** Mismo código en ambos y escritorio nativo directo, pero la web pesa 5-9 MB comprimidos [de la propuesta, sin medir], exige GPU y WebGL2, y obliga a esquivar el límite de 25 MiB por archivo de Cloudflare [verificado]. | **9.** La misma compilación de la web dentro de Tauri. La propuesta se restaba un punto porque la web no compila código real, pero eso es igual en las tres opciones (es una decisión de seguridad del brief), así que el comité lo normaliza. |
| **C5** Velocidad hasta un MVP bonito (14) | **5.** Recompilación incremental de 4-15 s [estimación] por cada cambio en un componente, sin recarga en caliente real (el *hot-patch* con `dx` es una prueba de concepto que reinicia el estado). Componentes hechos desde cero. Mucho material de Leptos en internet es de la 0.6/0.7 y ya no vale. | **3.** Toda la UI se programa a mano en Rust, sin inspector del navegador; hay que escribir un renderizador de Markdown; compilaciones web de 20-60 s por cambio [de la propuesta]. | **8.** Vite recarga un componente en menos de un segundo sin perder el estado; componentes accesibles ya hechos; la lógica se prueba en nativo en segundos. Resta: dos cadenas de herramientas y la frontera WASM. |
| **C6** Mantenibilidad (10) | **7.** Un solo lenguaje y tipos de punta a punta. Resta: Leptos antes de la 1.0 con la 0.9 en RC [verificado]; la guía de Tauri para Leptos dice estar al día solo para Leptos 0.6 [verificado]; pocas personas mantienen el núcleo del framework. | **5.** Bevy rompe API en cada versión (tres versiones en 2026); cadena de versiones en bloque `bevy → bevy_egui → egui → egui_code_editor`; crates de terceros que se quedan atrás. | **7.** Piezas muy usadas y fáciles de buscar. Resta: dos ecosistemas que actualizar; SvelteKit 3 acaba de mover su configuración y no admite TypeScript 7.0 [verificado]; la herramienta de WASM de Rust está en transición (sin `wasm-pack`). |
| **C7** Valor pedagógico de la arquitectura (10) | **9.** Todo el juego es Rust y se puede enseñar («Ver cómo está hecho» en cada pantalla). No es 10: el código de Leptos (closures `move`, genéricos, macros) no es legible para un principiante hasta el final del temario; el Rust didáctico de verdad está en los crates puros, que existen igual en C. | **8.** Todo es Rust, pero el ECS (`Query<(&A, &mut B), With<C>>`) está lejos del Rust Book. | **6.** El núcleo, el motor didáctico, el taller y las herramientas son Rust «de libro», legibles desde el juego (rayos X). La interfaz que se ve es TypeScript. |
| **C8** Accesibilidad (10) | **9.** DOM semántico, `<dialog>` nativo, regiones `aria-live`, axe en CI. | **3.** En la web el lienzo es una caja negra: AccessKit no tiene adaptador web oficial en diciembre de 2026 [verificado]; solo hay proyectos de terceros. La capa espejo que propone cubre los retos de elegir, no el mapa, los minijuegos ni el editor. | **9.** DOM semántico, el compilador de Svelte avisa de errores de accesibilidad, bits-ui con roles correctos, axe en CI. |
| **C9** Rendimiento y tamaño (6) | **7.** WASM de 300-400 KB comprimido [estimación]; Trunk no permite dividir el WASM de Leptos [de la propuesta]. | **4.** 5-9 MB comprimidos [estimación], GPU obligatoria, batería. | **8.** Primera pantalla útil por debajo de 450 KB [estimación], división de código por ruta automática, 3D y editor bajo demanda. |
| **C10** Riesgo técnico (8) | **6.** Framework antes de la 1.0, integración con Tauri sin guía actualizada, editor por interoperabilidad. | **4.** Varios riesgos altos a la vez: editor, teclado español, accesibilidad web, tamaño, API cambiante, posible retirada de WebGL2. | **7.** Piezas estables y muy usadas. Resta (la propuesta se daba un 8): dos ecosistemas para un principiante en solitario, SvelteKit 3 recién salido (octubre de 2026) y herramientas WASM de Rust en transición. |

### 1.3 Totales ponderados

| Criterio | Peso | A | B | C |
|---|---|---|---|---|
| C1 UI y animación | 12 | 0,96 | 0,84 | 1,08 |
| C2 Visualizaciones didácticas | 12 | 1,08 | 0,96 | 1,08 |
| C3 Editor | 8 | 0,56 | 0,32 | 0,72 |
| C4 Web + escritorio | 10 | 0,90 | 0,60 | 0,90 |
| C5 Velocidad hasta un MVP | 14 | 0,70 | 0,42 | 1,12 |
| C6 Mantenibilidad | 10 | 0,70 | 0,50 | 0,70 |
| C7 Valor pedagógico | 10 | 0,90 | 0,80 | 0,60 |
| C8 Accesibilidad | 10 | 0,90 | 0,30 | 0,90 |
| C9 Rendimiento y tamaño | 6 | 0,42 | 0,24 | 0,48 |
| C10 Riesgo (10 = bajo) | 8 | 0,48 | 0,32 | 0,56 |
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
| «Todo en Rust» | C7 de 10 a 20; C5 de 14 a 7; C9 de 6 a 3 | **7,94** | 5,77 | **7,94** | Empate A-C |
| «Sensación de videojuego» | C1 de 12 a 24; C2 de 12 a 14; C3 de 8 a 4; C8 de 10 a 4; C9 de 6 a 2 | 7,64 | 5,80 | **8,18** | C |
| «MVP rápido» | C5 de 14 a 24; C6 de 10 a 5; C7 de 10 a 5 | 7,30 | 4,95 | **8,29** | C |

Lecturas:

- **A solo empata con C si «que todo sea Rust» pesa el doble y la velocidad la mitad.** El brief
  dice lo contrario («no un juego que solo esté hecho en Rust»). Aun así, el empate justifica
  mantener A como plan B y llevar a Rust todo lo que no sea dibujar (sección 2).
- **B no gana en ningún escenario.** Incluso dándole un 10 en C1 en el escenario «sensación de
  videojuego», llegaría a 6,52, por debajo de C.
- La opción elegida, **C+** (C con el motor didáctico de A dentro del núcleo), sube C7 a 7 y baja
  ligeramente C5 a 7,5 por el trabajo extra en Rust: total estimado **8,17**.

---

## 2. ADR-001: decisión final

**Título:** Interfaz web en Svelte 5 + núcleo y motor didáctico en Rust (WASM) + escritorio con Tauri 2 y taller local aislado.
**Estado:** aceptada, condicionada a los spikes S1-S8 (sección 7).
**Fecha:** 16-12-2026.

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
   a un JSON por nivel.
6. **Escritorio:** Tauri 2.13 (instalador NSIS por usuario). Taller local: `rustc` del jugador
   hacia `wasm32-wasip1`, ejecución en wasmtime 51 sin archivos, red ni variables de entorno, con
   límites de memoria, tiempo y salida.
7. **Web:** sitio estático en Cloudflare Workers. No compila código. El reto final en la web se
   juega en modo «montaje» (ordenar, huecos, predecir la salida del programa entero), con un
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
  hecho» (rayos X) sobre el código Rust real que evaluó cada respuesta o calculó cada diagrama.
- **Node es necesario para desarrollar** (ya instalado). El jugador nunca lo necesita.
- **Dos ecosistemas que actualizar.** Renovación mensual agrupada y versiones fijadas.

**Neutras**

- El contenido viaja con la solución dentro (JSON por nivel): un jugador curioso puede verla. Es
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
| `pulldown-cmark` | 0.13.6 | xtask | Briefings en Markdown a un árbol tipado | P |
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
| `win32job` | 2.1.0 | taller | Job Object de Windows: memoria, número de procesos, matar al cerrar | V |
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
| `codemirror`, `@codemirror/view`, `@codemirror/state` | 6.0.2, 6.44.3, 6.7.6 | Editor | V, V, P |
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
├─ .taplo.toml                # asocia los TOML de contenido con su esquema
├─ README.md                  # se actualiza en la implementación: enlaza al juego nuevo y al clásico
├─ CONTRIBUIR.md              # escalera de contribución (4.12)
├─ LICENSE-MIT, LICENSE-APACHE, contenido/LICENSE (pendiente de decisión del usuario, 7.1)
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
├─ contenido/                 # lo que más crecerá; editable sin programar
│  ├─ niveles/
│  │  ├─ 01-variables/
│  │  │  ├─ nivel.toml
│  │  │  ├─ briefing.md
│  │  │  ├─ retos/*.toml
│  │  │  └─ guiones/*.toml
│  │  └─ ...
│  ├─ logros.toml
│  ├─ glosario.toml
│  ├─ errores-rustc.toml      # E0382 → explicación del jefe en español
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
│  │     ├─ boveda/           # sprites de la apertura; escena3d/ en fase 2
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
├─ arte/                      # FUENTES de arte (no se publican): .blend, .svg (Git LFS) + scripts bpy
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
| Enlace entre el juego y las etapas | Cada `nivel.toml` declara `etapa_relacionada`. El briefing termina con «Para verlo en un programa completo: `cargo run --example etapa07_struct_caja`». | El juego nuevo y la ruta de lectura se refuerzan. |
| Despliegue del clásico | Sigue en la VM con ttyd, en otro subdominio (6.2). | Coste cero y sigue siendo útil. |
| `Cargo.lock` y `target/` | Compartidos por el *workspace*. `cargo run` del terminal solo compila sus dependencias. | Efecto secundario: la primera vez que se abra la carpeta, `rustup` descargará los targets WASM (decenas de MB) por `rust-toolchain.toml`. Se avisa en el README. |

---

## 4. Diseño de alto nivel

### 4.1 Componentes y módulos

```mermaid
flowchart TB
  subgraph CONT["contenido/ (TOML + Markdown, en español)"]
    NIV[niveles, retos, guiones]
    LOG[logros, glosario, errores de rustc]
  end
  subgraph XT["xtask (Rust, en desarrollo y CI)"]
    VAL[validar + verificar con rustc]
    GEN["generar JSON por nivel + esquema"]
  end
  subgraph CORE["crates puros (Rust, sin E/S)"]
    NU["nucleo: Partida, evaluar, progreso, logros, economía, pistas, repaso"]
    ME["memoria: Escena, Operacion, comprobador de juguete, disponer"]
  end
  subgraph WEBC["nucleo-web (wasm-bindgen + tsify)"]
    MOT["Motor: despachar(Accion) -> Resultado"]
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

**Pantallas (rutas de SvelteKit con `ssr = false`):**

| Ruta | Pantalla |
|---|---|
| `/` | Título: seguir con el golpe, empezar de cero, expediente, ajustes |
| `/ciudad` | Mapa: un barrio o edificio por nivel del temario |
| `/nivel/[id]` | Briefing del jefe (mini lección con visualizaciones incrustadas) |
| `/nivel/[id]/cerradura/[reto]` | El reto; tras responder, la explicación siempre |
| `/nivel/[id]/boveda` | Reto final: «escribir» en escritorio, «montaje» en web |
| `/nivel/[id]/visual/[guion]` | Visualizador paso a paso a pantalla completa |
| `/expediente` | Logros, estadísticas, repaso pendiente |
| `/archivo` | Glosario y errores del compilador explicados |
| `/ajustes`, `/creditos` | Ajustes, licencias de fuentes, sonidos y bibliotecas |
| `/taller` | Taller libre (solo escritorio) |
| `/dev/galeria`, `/dev/reto/[id]` | Solo en desarrollo: cada componente en sus variantes y temas; cualquier reto en cualquier estado |

### 4.2 Flujo de datos: responder una cerradura

```mermaid
sequenceDiagram
  participant J as Jugador
  participant C as Cerradura.svelte
  participant E as estado/juego
  participant M as Motor (WASM)
  participant D as Director
  participant P as Plataforma
  J->>C: Pulsa «Probar la combinación»
  C->>E: despachar({ tipo: "Responder", reto, respuesta })
  E->>M: motor.despachar(accion)
  M->>M: evaluar (puro) → actualizar progreso → comprobar logros
  M-->>E: Resultado { eventos, vista, guardar: true }
  E->>E: vista = resultado.vista ($state)
  E->>D: encolar(eventos)
  D->>D: AlarmaSube → sirena + medidor + anuncio aria-live
  D->>D: ExplicacionLista → panel «Lo que pasó» (siempre)
  D->>D: LogroDesbloqueado → aviso + sonido + anuncio
  E->>P: guardar(motor.exportar()) con 500 ms de agrupación
```

Principios del flujo:

1. **Una sola puerta de entrada al estado del juego:** `despachar(Accion)`. Es el patrón de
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
| Partida: progreso por reto, botín, logros, estadísticas, cajas de repaso, ajustes **de juego** (dificultad, alarmas permitidas) | Rust, `nucleo::Partida` | Memoria del WASM | IndexedDB (web) o `partida.json` (escritorio) |
| Vista de la partida (lo que la UI necesita pintar) | Rust la calcula; TS la guarda | `estado/juego.svelte.ts` con `$state` | No (se recalcula) |
| Ajustes **de presentación**: tema, tamaño del texto, movimiento, alto contraste, volúmenes, subtítulos, atajos | TypeScript | `estado/ajustes.svelte.ts` | `localStorage` (`rc.ajustes.v1`), porque hay que leerlos **antes** de que cargue el WASM para no destellar |
| Contenido cargado | Rust (catálogo) | Memoria del WASM + caché HTTP | Caché del navegador o *service worker* |
| Pantalla actual | Router de SvelteKit | URL | Enlaces profundos |
| Cola de animaciones y sonidos | TS, director | Memoria | No |
| Borradores del taller | TS | IndexedDB o archivo por reto | Sí |

La partida se escribe en Rust con versión y migraciones:

```rust
// crates/nucleo/src/progreso.rs (esquema)
/// Todo lo que hay que guardar para seguir otro día. Si cambia el formato,
/// sube `version` y se añade una función de migración con su prueba.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partida {
    pub version: u32,
    pub alias: String,                          // «El Gato», como en el juego de terminal
    pub retos: BTreeMap<RetoId, EstadoReto>,    // intentos, resuelto, pistas usadas, caja de repaso
    pub logros: BTreeSet<LogroId>,
    pub botin: u32,
    pub estadisticas: Estadisticas,
    pub juego: AjustesDeJuego,                  // dificultad: afecta a las reglas, por eso es Rust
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

    /// Índice del temario: niveles, logros, glosario, errores explicados.
    pub fn cargar_indice(&mut self, json: &str) -> Result<(), JsError>;
    /// Retos y guiones de un nivel (se descarga al entrar en él).
    pub fn cargar_nivel(&mut self, json: &str) -> Result<(), JsError>;

    /// La única puerta para cambiar la partida.
    pub fn despachar(&mut self, accion: Accion) -> Result<Resultado, JsError>;
    /// Lo que la UI pinta (sin soluciones).
    pub fn vista(&self) -> VistaPartida;
    /// Un guion ya resuelto: cada paso con su escena, su disposición y su error si lo hay.
    pub fn guion(&self, id: &str, ancho: f32) -> Result<VistaGuion, JsError>;

    pub fn exportar(&self) -> String;
    pub fn validar_importacion(json: &str) -> Result<ResumenPartida, JsError>;
}
```

```rust
// crates/nucleo/src/acciones.rs (esquema)
#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo")]
pub enum Accion {
    EmpezarNivel { nivel: NivelId },
    Responder { reto: RetoId, respuesta: Respuesta },
    PedirPista { reto: RetoId },                 // el estetoscopio: pistas conceptuales por niveles
    VerAnimacion { guion: GuionId },
    JugadaMinijuego { reto: RetoId, jugada: Jugada },
    RegistrarTaller { reto: RetoId, informe: InformeTaller },   // solo escritorio
    CambiarDificultad { dificultad: Dificultad },
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo")]
pub enum Evento {
    ExplicacionLista { reto: RetoId, explicacion: Explicacion },  // siempre
    CerraduraAbierta { reto: RetoId, botin: u32 },
    AlarmaSube { nivel: u8, maximo: u8 },
    PinSube { indice: u8, total: u8 },
    BovedaAbierta { nivel: NivelId, botin_total: u32 },           // el momento audaz
    LogroDesbloqueado { logro: LogroId },
    RangoNuevo { rango: Rango },
    RepasoProgramado { reto: RetoId, en_dias: u8 },
}
```

En TypeScript, una envoltura de unas decenas de líneas carga el WASM en *streaming* y expone
`motor`. Si alguien cambia un campo en Rust y olvida la interfaz, `svelte-check` falla en CI.

### 4.5 Persistencia

| | Web | Escritorio (Tauri) |
|---|---|---|
| Partida | IndexedDB con `idb-keyval`, clave `partida` | `%APPDATA%\online.joseardiles.revientacajas\partida.json` |
| Cuándo | Tras cada `Resultado` con `guardar: true`, agrupando escrituras 500 ms | Igual |
| Integridad | Se valida al cargar (Rust); si falla, se ofrece importar una copia | Escritura atómica (archivo temporal + renombrar) y 3 copias rotativas; el backend valida con los tipos de `nucleo` antes de escribir |
| Protección | `navigator.storage.persist()`; aviso en modo privado: «Tu navegador puede borrar esta partida. Guarda una copia desde Ajustes.» | Permanente; no se borra al desinstalar salvo que el jugador lo pida |
| Exportar / importar | Archivo `.json` | El mismo archivo, con el diálogo nativo |
| Ajustes de presentación | `localStorage` | `localStorage` de WebView2 (persistente) |
| *Service worker* | Sí: juego sin conexión tras la primera visita | No se registra (los archivos ya están en el instalador) |

Una partida exportada en la web se importa en el escritorio y al revés: es el mismo `struct`.
Sincronización en la nube: fuera de la v1 (si algún día: Worker + D1 con un código de partida
anónimo; nunca la VM).

### 4.6 Contenido: formato, carga y validación

**Formato: TOML para datos, Markdown para prosa.** TOML porque es el formato de `Cargo.toml`
(el jugador lo va a usar igualmente), sus cadenas literales `'''` guardan código sin escapar nada
y hay validación por esquema en VS Code. Se descarta RON (A y B): sin validación por esquema en el
editor y más ajeno para alguien que empieza.

```toml
# contenido/niveles/05-propiedad/nivel.toml
id = "05-propiedad"
orden = 5
nombre = "Puerto del Dueño"
capitulo_libro = "4.1"
conceptos = ["propiedad", "movimiento", "clone", "drop"]
etapa_relacionada = "etapa07_struct_caja"
caja = "banco"                          # aspecto de la cerradura: hucha, fuerte o banco
retos = ["01-quien-manda", "02-la-bolsa-cambia-de-manos", "03-copia-o-mueve"]
boveda = "boveda-dueno"
botin = 400
```

```toml
# contenido/niveles/05-propiedad/retos/02-la-bolsa-cambia-de-manos.toml
id = "02-la-bolsa-cambia-de-manos"
tipo = "compila"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let otro = botin;
    println!("{botin}");
}
'''
compila = false
error_esperado = "E0382"            # CI exige que rustc falle exactamente con este código
linea_error = 4
guion = "mover-string"              # visualización que se ofrece tras responder

[[opciones]]
texto = "Sí, e imprime «lingotes»"
malentendido = "valor-sigue-valido-tras-mover"
[[opciones]]
texto = "No: `botin` ya no es dueño de nada en la línea 4"
correcta = true
[[opciones]]
texto = "No: falta `mut`"
malentendido = "mut-lo-arregla-todo"

explicacion = """
En la línea 3, `botin` **entrega** su `String` a `otro`: eso es un *movimiento*.
Desde ahí `botin` está vacío y el compilador no te deja usarlo (error E0382).
Si querías dos copias, usa `botin.clone()`. Si solo querías mirarlo, presta: `&botin`.
"""

[[pistas]]                          # el estetoscopio: de lo general a lo concreto
texto = "Fíjate en qué le pasa a `botin` en la línea 3."
[[pistas]]
texto = "`let otro = botin;` no copia un String: lo mueve."
```

**Guiones de visualización: operaciones, no fotos.** El guion dice *qué pasa*; el estado se
deriva en Rust. Así un guion no puede contradecirse a sí mismo.

```toml
# contenido/niveles/05-propiedad/guiones/mover-string.toml
id = "mover-string"
reto_codigo = "02-la-bolsa-cambia-de-manos"     # reutiliza el código del reto
resultado = { tipo = "no_compila", error = "E0382", linea = 4 }

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", valor = { string = "lingotes" } }]
narracion = "`botin` es dueño de un String. Las letras viven en el montón; en la pila solo está la llave."

[[paso]]
linea = 3
ops = [{ op = "mover", de = "botin", a = "otro" }]
narracion = "La llave pasa a `otro`. Las letras no se copian: solo cambia quién manda."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "botin" }]      # el comprobador de juguete produce E0382 aquí
narracion = "Usar `botin` hace saltar la alarma: ya no tiene la llave."
```

**Briefings en Markdown con directivas propias**, que `xtask` convierte en un árbol tipado (no
en HTML suelto): así la interfaz los pinta con componentes y se pueden incrustar elementos vivos.

```markdown
## Quién manda aquí

Cada valor en Rust tiene **un dueño**. Cuando el dueño se va, el valor se tira.

:::visual mover-string

El [[movimiento]] no copia nada: cambia quién tiene la llave.
```

`:::visual id` incrusta una visualización; `[[término]]` enlaza al glosario con una definición
emergente accesible.

**Cómo se cargan:**

```mermaid
flowchart LR
  T["contenido/*.toml + *.md"] -->|"cargo xtask contenido"| J["app/static/contenido/indice.json<br/>niveles/05-propiedad.HASH.json"]
  J -->|"fetch al arrancar"| I["motor.cargar_indice()"]
  J -->|"fetch al entrar al nivel"| N["motor.cargar_nivel()"]
  T -->|"cargo xtask esquema"| S["contenido/esquema/*.schema.json"] -->|".taplo.toml"| V["VS Code valida y autocompleta"]
```

- `indice.json` sin caché (`no-cache`); cada nivel con *hash* en el nombre y caché de un año.
- En desarrollo, un pequeño *plugin* de Vite vigila `contenido/`, relanza `xtask contenido`
  (modo rápido, sin `rustc`) y recarga: escribir retos no exige recompilar nada.
- En escritorio, los mismos archivos van dentro del instalador y se cargan igual (sin red).

**Validación en dos velocidades:**

| Orden | Cuándo | Qué comprueba | Tiempo |
|---|---|---|---|
| `cargo xtask contenido` | Al guardar (desarrollo) | Esquema, referencias cruzadas (ids, guiones, logros, etapas), cada opción incorrecta tiene `malentendido`, líneas de código ≤ 60 columnas (caben en móvil), cada guion pasa el comprobador de juguete, cada `boveda` de tipo «escribir» tiene su variante «montaje» para la web | < 2 s [estimación] |
| `cargo xtask contenido --verificar` | CI en cada *push* y *pull request* | Lo anterior + compila cada fragmento con `rustc` 1.100.0 (`--error-format=json`): lo que dice «compila» compila; lo que dice «no compila con E0382 en la línea 4» falla exactamente así; la salida de «¿qué imprime?» coincide al ejecutarlo en el mismo sandbox del taller; cada hueco rellenado con cada alternativa aceptada compila; cada arreglo aceptado compila; cada guion coincide con `rustc` **y** con el comprobador de juguete (triple coherencia); instantáneas `insta` de los mensajes de `rustc` | 1-3 min [estimación] |

### 4.7 Sistema de temas

**Mecanismo:** variables CSS como única fuente de verdad, en tres capas.

1. **Primitivos con nombre** (`--luz-sodio`, `--tinta-medianoche`): solo se usan para definir
   semánticos.
2. **Semánticos** (`--c-fondo`, `--c-accion`, `--c-alarma`...): es lo único que usan los
   componentes.
3. **Semánticos de Rust** (`--c-dueno`, `--c-prestamo`, `--c-prestamo-mut`): el mismo color
   significa lo mismo en el resaltado de código, en los diagramas de memoria y en la interfaz. Es
   la idea más valiosa de la propuesta C y se adopta tal cual: el color se convierte en parte del
   lenguaje visual de Rust.

**Atributos en `<html>`:** `data-tema="noche|dia"`, `data-movimiento="completo|reducido|ninguno"`,
`data-contraste="normal|alto"` y la variable `--escala-texto` (0,875 a 2,0).

**Sin destello de tema:** un archivo externo de unas 15 líneas, `static/tema-inicial.js`, se carga
en el `<head>` antes que nada, lee `rc.ajustes.v1` de `localStorage`, resuelve «Como el sistema»
con `matchMedia` y pone los atributos. Es externo (no en línea) para que la CSP no necesite
`'unsafe-inline'` en scripts.

**Quién consume los tokens:**

| Consumidor | Cómo |
|---|---|
| Componentes Svelte y CSS | `var(--c-...)` directamente |
| SVG de las visualizaciones | `fill="var(--c-superficie)"`, `stroke="var(--c-prestamo)"`: cambiar de tema no redibuja nada |
| CodeMirror | `EditorView.theme` y `HighlightStyle` con `var(--c-...)` |
| Resaltado estático | Clases de Lezer mapeadas a las mismas variables |
| Escena 3D (fase 2) y lienzos | `getComputedStyle(document.documentElement).getPropertyValue(...)` al cambiar de tema |
| Sprites con versión de día y de noche | `background-image: var(--render-boveda)` (respeta el tema elegido a mano, cosa que `<picture media>` no haría) |

**Paleta de arranque (provisional: la fija la sección de diseño).** Las propuestas A y B llegaron
por separado al mismo concepto, lo que indica que es la lectura natural del tema: **de noche, la
calle bajo farolas de vapor de sodio; de día, el plano del golpe en cianotipo sobre la mesa de la
banda.** A eso se le añaden los colores semánticos de Rust de C. Contrastes calculados por el
comité con la fórmula de WCAG 2.x:

| Token semántico | Noche | Contraste sobre fondo / superficie | Día | Contraste sobre fondo / superficie |
|---|---|---|---|---|
| `--c-fondo` | tinta de medianoche `#141A2E` | — | papel cianotipo `#DCE5EF` | — |
| `--c-superficie` | asfalto mojado `#1F2742` | — | mesa de dibujo `#F4F7FB` | — |
| `--c-texto` | papel de expediente `#ECE4D3` | 13,64 / 11,63 | tinta de plano `#14264A` | 11,73 / 13,90 |
| `--c-texto-tenue` | humo `#A9B4C8` | 8,26 / 7,04 | grafito azul `#46566E` | 5,86 / 6,94 |
| `--c-accion` = `--c-dueno` | luz de sodio `#F4A940` | 8,71 / 7,42 | ocre de sello `#8A4F00` (relleno: sodio con texto `#14264A`, 7,54) | 5,16 / 6,11 |
| `--c-alarma` | sirena `#FF7A6B` | 6,78 / 5,78 | sello rojo `#B42318` | 5,16 / 6,12 |
| `--c-prestamo` (`&`) | vidrio `#8CC7CF` | 9,19 / 7,84 | vidrio oscuro `#1F5E66` | 5,79 / 6,85 |
| `--c-prestamo-mut` (`&mut`) | neón `#E29BE8` | 8,29 / 7,07 | neón apagado `#7A2C86` | 6,52 / 7,72 |
| `--c-exito` | verde billete `#7CC49A` | 8,40 / 7,16 | verde aprobado `#1D6B43` | 5,10 / 6,04 |

Todo pasa AA para texto normal (4,5:1) en ambos modos. **Advertencia calculada:** la luz de sodio
y la sirena se parecen en luminosidad (1,28:1) y el vidrio y el neón también (1,11:1). Por eso la
regla «el color nunca va solo» es obligatoria: la alarma lleva icono, texto y trama rayada; `&`
lleva un ojo y `&mut` un lápiz.

```css
/* app/src/lib/tema/tokens.css (extracto) */
:root {
  --escala-texto: 1;
  --texto-0: calc(1.125rem * var(--escala-texto));       /* 18 px: se lee mucho */
  --radio-papel: 2px; --radio-metal: 10px; --radio-ficha: 999px;  /* radio según el material */
  --dur-respuesta: 120ms; --dur-paso: 420ms; --dur-fundido: 150ms; --dur-boveda: 2400ms;
}
:root[data-tema="noche"] {
  --luz-sodio: #F4A940; --tinta-medianoche: #141A2E; --asfalto-mojado: #1F2742;
  --c-fondo: var(--tinta-medianoche);
  --c-superficie: var(--asfalto-mojado);
  --c-accion: var(--luz-sodio);
  --c-sobre-accion: var(--tinta-medianoche);
  --c-dueno: var(--luz-sodio);
  --c-prestamo: #8CC7CF;
  --c-prestamo-mut: #E29BE8;
  /* La sombra sale de la farola (resplandor cálido), no es gris neutro. */
  --sombra-objeto: 0 0 0 1px rgb(244 169 64 / .08), 0 14px 30px rgb(4 8 20 / .55);
}
:root[data-movimiento="reducido"] { --dur-paso: var(--dur-fundido); --dur-boveda: var(--dur-fundido); }
:root[data-movimiento="ninguno"]  { --dur-paso: 0ms; --dur-boveda: 0ms; --dur-fundido: 0ms; }
:root[data-contraste="alto"]      { --c-superficie: var(--c-fondo); --grosor-borde: 2px; }
:focus-visible { outline: 3px solid var(--c-accion); outline-offset: 2px; }
```

Las tipografías también son provisionales y convergen en dos de las tres propuestas: **Big
Shoulders Stencil** (rótulos: letra de plantilla de cajas fuertes y furgones), **Atkinson
Hyperlegible Next** (lectura) y **Atkinson Hyperlegible Mono** (solo código). Autoalojadas en
`woff2` con subconjunto latino (sin CDN: privacidad y uso sin conexión).

### 4.8 Motor de visualizaciones

Es la pieza que más enseña, así que tiene la arquitectura más cuidada. Tres capas:

```text
 contenido/guiones/*.toml          crates/memoria (Rust puro)                 app/lib/visual (Svelte)
 ┌─────────────────────┐    ┌──────────────────────────────────────┐    ┌───────────────────────────┐
 │ pasos de operaciones │──▶│ aplicar(escena, op) -> Result<       │──▶│ Escenario.svelte: dibuja   │
 │ + narración          │    │   Escena, ErrorPrestamo>             │    │ la Disposicion en SVG con  │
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
pub fn aplicar(escena: &Escena, op: &Operacion, vida: &Vida) -> Result<Escena, ErrorPrestamo>;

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
  jugador pulsa «Paso siguiente» durante una animación, salta al estado final.
- **Piel intercambiable.** `Disposicion` habla de conceptos (`Marco`, `Valor`, `Llave`,
  `Prestamo`, `CajaMonton`); la metáfora (edificio en corte, archivador y almacén, mesa y almacén)
  la elige la sección de diseño y vive solo en los componentes Svelte de la piel.
- **Controles:** «Paso anterior», «Reproducir» o «Pausar», «Paso siguiente», velocidad
  (0,5x-2x), «Ver como tabla». Teclado: flechas y espacio. Por defecto, paso a paso manual.
- **Accesibilidad:** `role="img"` con `<title>` y `<desc>`; la narración de cada paso en
  `aria-live="polite"`; la línea activa del código con `aria-current="step"`; la vista de tabla
  da la misma información sin dibujo.
- **Movimiento reducido:** sin desplazamientos; fundido de 150 ms y contorno que marca qué cambió.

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
| **Lectura** | ¿Qué imprime?, ¿compila?, elige el tipo, briefings, explicaciones | `CodigoLeible.svelte`: `@lezer/rust` + `@lezer/highlight` (la misma gramática que el editor: se ve igual en todas partes); números de línea fuera del texto leído |
| **Huecos cortos** (una palabra o expresión) | Rellena el hueco | `CodigoLeible` con `<input>` reales dentro del código, etiquetados («Hueco 2 de 3, línea 4»). En móvil, **fichas** que se tocan en vez de teclear |
| **Edición** | Arregla el error, huecos largos | `EditorRust.svelte`: CodeMirror 6 cargado con `import()` diferido; diagnósticos subrayados; `EditorState.changeFilter` si solo deben editarse ciertos rangos |
| **Taller** | Bóveda en escritorio, taller libre | CodeMirror completo + diagnósticos reales de `rustc` mientras escribes (`--emit=metadata` con 800 ms de pausa) |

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
  «explicación del jefe» en español, buscada por código en `errores-rustc.toml`.

### 4.10 Arte, 3D y audio (lo que afecta a la arquitectura)

- **Blender es la fuente; el tiempo real es opcional.** Un mismo `.blend` por caja (hucha, fuerte,
  banco) y la puerta de la bóveda produce, con scripts `bpy` lanzados por `cargo xtask arte`
  (`blender -b ... -P ...`):
  1. **Fase 1:** secuencias prerenderizadas (dial de 36 posiciones, apertura de unos 48
     fotogramas), en versión noche (luz de farola) y día (contorno de plano técnico con Line Art),
     empaquetadas en hojas de sprites WebP o AVIF. La apertura de la puerta combina sprites y
     transformaciones 3D de CSS.
  2. **Fase 2 (si S6 lo avala):** `.glb` comprimido con `gltf-transform` y cargado con Threlte
     solo en la bóveda, con *render* bajo demanda; los sprites siguen como alternativa
     («Escena 3D: nunca», equipos modestos, movimiento «ninguno»).
- **El único momento audaz es «la apertura»** (de B y A): el dial gira a la combinación, los pines
  encajan uno a uno con su clic, los cerrojos se retiran, la luz de sodio entra en la interfaz y
  el botín sube. Unos 2,4 s, se salta con cualquier tecla. Todo lo demás se mueve solo en
  respuesta al jugador.
- **2D:** Inkscape para el mapa (SVG con un `<a>` real por nivel), insignias e iconos
  (`currentColor` y variables CSS para heredar el tema).
- **Audio:** módulo propio sobre Web Audio (igual en navegador y WebView2): tres buses (música,
  efectos, ambiente) con `GainNode`, contexto creado tras el primer gesto, música en pausa con la
  pestaña oculta, subtítulos de sonido opcionales en `aria-live`. Formato MP3 en v1 por
  compatibilidad; Opus si S7 confirma Safari. Sonidos CC0 listados en `/creditos`.

### 4.11 Rendimiento: presupuestos (CI falla si se superan)

| Recurso | Cuándo se carga | Presupuesto (brotli) |
|---|---|---|
| Interfaz inicial (Svelte, rutas, tema) | Al abrir | ≤ 120 KB |
| `nucleo_web_bg.wasm` | Durante el título (precarga) | ≤ 250 KB [estimación: incluye el lexer de rustc y `memoria`] |
| Fuentes (3, subconjunto latino) | Al abrir | ≤ 150 KB |
| `indice.json` + JSON de un nivel | Al abrir / al entrar al nivel | ≤ 20 KB + ≤ 40 KB |
| Arte de un nivel (sprites) | Al entrar al nivel | ≤ 600 KB |
| CodeMirror | Primer reto con edición | ≤ 160 KB |
| three.js + Threlte + `.glb` (fase 2) | Primera bóveda en 3D | ≤ 250 KB + ≤ 1,5 MB |
| **Primera pantalla jugable** | | **≤ 500 KB**; ≤ 4 s en un móvil medio con 4G |
| Instalador de Windows | | ≤ 35 MB (si se pasa con wasmtime, se prueba wasmi) |

### 4.12 Escalera de contribución (cómo el usuario participa mientras aprende)

| Peldaño | Qué toca | Qué necesita saber | Dónde lo aprendió |
|---|---|---|---|
| 1 | Un reto nuevo en TOML | Nada de programación; VS Code valida el esquema y CI le dice si la respuesta es falsa | — |
| 2 | Un briefing o una explicación | Markdown | — |
| 3 | Un tipo de logro nuevo | `enum` con datos y `match` | Nivel de enums |
| 4 | Un tipo de reto nuevo en `nucleo::evaluar` | `struct`, `impl`, `Result`, pruebas | Niveles de errores y pruebas |
| 5 | Una operación nueva del motor (`memoria`) | Módulos, traits, iteradores, pruebas con `insta` | Niveles finales |
| 6 | El taller (`taller`) | Procesos, límites, `async` | Después del temario |
| 7 | La interfaz | Svelte y TypeScript (otra disciplina) | Fuera del juego |

Los peldaños 1-6 son contenido o Rust normal. El modo «Ver cómo está hecho» enseña, tras cada
respuesta, la función real del núcleo que la evaluó (marcada con `// rayos-x: inicio` y
`// rayos-x: fin`, extraída por `xtask`) con enlace al archivo en GitHub.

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

| Fase | Medida | Valor inicial (se calibra en S2) |
|---|---|---|
| Antes de compilar | Tamaño máximo del código | 16 KB |
| | Prefiltro con `syn`: rechaza `include_str!`, `include_bytes!`, `env!`, `option_env!`, `#[path]`, `extern`, `#[link]`, `unsafe` (salvo en retos que lo enseñen) | Mensaje claro: «Este reto no permite leer archivos del ordenador mientras compila» |
| Compilación | `rustc` directo, sin Cargo (sin dependencias ni `build.rs`) | — |
| | Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME`, `RUSTUP_TOOLCHAIN`; directorio de trabajo = carpeta temporal | — |
| | Job Object (`win32job`): memoria del trabajo, **procesos activos ≤ 8**, matar al cerrar | 1 GB; 20 s de reloj |
| Ejecución | wasmtime sin carpetas abiertas (*preopens*), sin red, sin variables de entorno | — |
| | Combustible + interrupción por época | ≈ 2-5 s por prueba |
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
- **Sin Rust instalado:** el taller lo detecta y muestra el golpe 0 «El equipo»: cómo instalar
  `rustup` (instalar Rust es parte de aprender Rust). El resto del juego funciona sin Rust.
- **wasmtime o wasmi:** se empieza con wasmtime 51 (el *sandbox* es su producto principal y está
  muy auditado). Si S2 mide un instalador por encima de 35 MB, se cambia a wasmi 2.0.6 (intérprete
  pequeño, también con combustible; de sobra rápido para programas de principiante). Los nombres
  exactos de la API de WASI *preview 1* de wasmtime 51 se confirman en S2.

### 5.2 Web: qué se hace, qué no y por qué

| Se hace en la web | No se hace en la web | Por qué |
|---|---|---|
| Todos los tipos de reto cerrados: elegir, ¿compila?, ¿qué imprime?, huecos, elegir tipo, arreglar (con opciones o con arreglos aceptados), ordenar líneas, minijuegos | Compilar o ejecutar código escrito libremente | No hay servidor que compile (prohibido por el brief) y compilar `rustc` en el navegador es experimental |
| La bóveda en modo **montaje**: ordenar el programa completo, rellenar sus huecos y predecir su salida (todo verificado en CI con `rustc`) | Comprobar un arreglo que no esté en la lista de aceptados | Sin compilar no se puede juzgar honestamente. Mensaje: «No puedo comprobar este arreglo sin compilarlo. Pruébalo en la versión de escritorio o en el Playground oficial.» |
| Botón «Abrir en el Playground oficial»: abre `play.rust-lang.org` en otra pestaña con el código del jugador, como el botón *Run* de la documentación de Rust. Antes, un aviso: «Tu código se abrirá en play.rust-lang.org, el servicio del proyecto Rust.» | Llamar a la API del Playground desde el juego o desde un Worker propio | Su README no publica condiciones de uso para terceros [verificado]; solo pide contactar si algo puede afectar al servicio. Solo con permiso escrito. |
| «Llévate este reto al escritorio»: exportar partida + enlace de descarga | Análisis de sintaxis con `syn` en el navegador | Dar solo errores de sintaxis haría creer que «compila» cuando no |
| — | `rustc` en el navegador | Línea de investigación después de la v1: opcional, etiquetada como beta, con descarga voluntaria de decenas de MB y cabeceras COOP/COEP solo en su ruta |

### 5.3 Postura de seguridad

**Modelo de amenazas:**

| Activo | Amenaza | Probabilidad | Medida |
|---|---|---|---|
| Servidores propios (Cloudflare, VM) | Ejecutar código de desconocidos | **Eliminada por diseño** | La web es solo archivos estáticos: no hay ningún punto que ejecute código enviado por jugadores. La VM solo sirve el juego de terminal (ya aislado con systemd). |
| Equipo del jugador (escritorio) | Su propio código con un bucle infinito, una bomba de memoria o una salida gigante | Alta (accidental) | Límites de la tabla 5.1. Equivale a `cargo run`, pero más seguro. |
| Equipo del jugador | Código que intenta leer archivos al compilar (`include_str!`) o al ejecutarse | Baja (es su propio código) | Prefiltro + `rustc` con entorno vacío + ejecución WASM sin carpetas ni red. Aunque se colara algo, lo leído solo podría mostrarse en su propia pantalla. |
| Equipo del jugador | Contenido malicioso (arnés de pruebas) | Muy baja en v1 | El contenido viene dentro del instalador firmado por el actualizador; **no hay niveles de la comunidad en v1**. Si algún día los hay, el sandbox WASM ya es la defensa principal y habrá que revisar el prefiltro. |
| Equipo del jugador | Que la interfaz (JavaScript) lance procesos | Baja | Sin plugins `shell` ni `fs`; solo los comandos de 5.1; argumentos de `rustc` fijados por el backend; CSP estricta; nunca se cargan URLs remotas en la ventana. |
| Actualizaciones | Instalador o actualización falsificados | Baja | `tauri-plugin-updater` con firma propia (clave privada como secreto de GitHub); SHA-256 publicado en cada Release. |
| Partida del jugador | Pérdida o corrupción | Media | Validación en Rust al cargar, escritura atómica, copias rotativas, exportación. |
| Privacidad | Datos personales | Muy baja | Sin cuentas, sin analítica, sin red salvo descargar el propio juego. El único envío a terceros es el botón explícito del Playground. |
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
/contenido/niveles/*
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
porque CodeMirror y las transiciones inyectan estilos (riesgo bajo frente a scripts). **[spike
S7: cero errores de CSP en la consola.]**

### 6.2 Qué pasa con la VM de Oracle y el túnel

**Decisión:** la VM se queda, con un solo papel: servir el **modo clásico** de terminal (ttyd) en
**`revientacajas-terminal.joseardiles.online`**. No compila ni sirve nada del juego nuevo.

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

| # | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| R1 | **Dos lenguajes para un principiante** en solitario: más herramientas y cambios de contexto | Alta | Medio | Frontera única y estrecha (`despachar`); tipos generados; la UI no contiene reglas; escalera de contribución con 6 peldaños antes de tocar TypeScript. |
| R2 | **Contenido que enseña algo falso** (respuesta mal marcada, guion que contradice al compilador) | Media | **Alto** | `xtask contenido --verificar` con `rustc` real en cada *push*; triple coherencia de guiones; instantáneas de mensajes al actualizar Rust. |
| R3 | **El comprobador de juguete se equivoca** en un caso no previsto | Media | Alto | Solo se usa con guiones escritos a mano y contrastados con `rustc`; modela NLL; `proptest` con propiedades; ante la duda, el guion manda y CI avisa. |
| R4 | **Ambición visual** que retrasa lo pedagógico (3D, arte, sonido) | Alta | Alto | Un solo momento audaz; sprites prerenderizados en fase 1 y 3D en tiempo real solo en fase 2; regla «aprender va antes que adornar». |
| R5 | **Frontera Rust-TS con fricción** (enums de `tsify`, `serde-wasm-bindgen` sin versiones nuevas desde 2024) | Media | Medio | Spike S1; alternativa `ts-rs`; plan B Leptos solo para `app/`. |
| R6 | **Cambios del ecosistema JS** (Kit 3 recién salido, TS 7) | Media | Bajo-medio | Versiones fijadas con *lockfile*; TS 6.0.3 hasta que Kit acepte 7.1; actualizaciones agrupadas y en rama. |
| R7 | **El taller no funciona en un Windows sin Build Tools** | Baja | Medio | S2 en Windows Sandbox; si falla, el golpe 0 guía la instalación de las Build Tools desde el instalador de `rustup`. |
| R8 | **Seguridad del taller** (fallo en el prefiltro o en los límites) | Baja | Medio | Ejecución WASM sin capacidades; pruebas específicas en `taller-windows`; sin contenido de terceros en v1. |
| R9 | **Instalador grande** por wasmtime | Media | Bajo | Presupuesto de 35 MB; wasmi como reserva. |
| R10 | **Pérdida de la partida en el navegador** | Media | Medio | `storage.persist()`, aviso visible, exportación en un clic. |
| R11 | **CSP que rompe el arranque** de SvelteKit o los estilos de CodeMirror | Media | Bajo | Modo `hash` de SvelteKit; S7 sin errores de consola. |
| R12 | **SmartScreen asusta** con el instalador sin firmar | Alta | Bajo | Explicación en la página de descarga, SHA-256; firma cuando compense. |
| R13 | **Migración del dominio** deja el juego sin servicio | Baja | Bajo | Orden de pasos de 6.2; corte de un minuto a hora tranquila. |
| R14 | **Rendimiento en móviles modestos** | Media | Medio | Presupuestos en CI; sprites en vez de 3D en móvil; animar solo `transform` y `opacity`. |
| R15 | **El repositorio no declara licencia** | Segura | Bajo | Decisión del usuario antes de publicar contribuciones. Recomendación: código MIT o Apache-2.0 (la convención de Rust) y contenido didáctico CC BY-SA 4.0. Fuentes OFL y sonidos CC0, listados en `/creditos`. |

### 7.2 Spikes de validación (fase 0, unas dos semanas [estimación])

Cada spike es un prototipo que se tira o se aprovecha, con un criterio de éxito medible. Se hacen
en este orden porque los primeros desbloquean a los demás.

| Spike | Qué se construye | Criterio de éxito | Si falla |
|---|---|---|---|
| **S1. Esqueleto de punta a punta** (2-3 días) | *Workspace* con el paquete raíz intacto; `nucleo` con un reto «¿compila?»; `nucleo-web` con `tsify`; página Svelte que lo pinta, responde y muestra el veredicto; la misma compilación dentro de Tauri | `cargo run` en la raíz sigue lanzando el juego de terminal y `cargo run --example etapa01_hola` sigue funcionando; cambiar un campo en Rust hace fallar `svelte-check`; recarga de un componente < 1 s; cambio en Rust visible en la UI ≤ 10 s; WASM ≤ 250 KB brotli; Tauri arranca en modo desarrollo | Probar `ts-rs`; si sigue mal, plan B: `app/` en Leptos con los mismos crates |
| **S2. Taller en un Windows limpio** (2-3 días) | `crates/taller` + comando de Tauri; probado en **Windows Sandbox** (incluido en Windows 11 Pro; lo activa el usuario) con solo `rustup` y `wasm32-wasip1`, **sin** Build Tools | Compila y ejecuta un «hola»; un bucle infinito se corta en ≤ 2 s; una salida de 10 MB se recorta a 64 KB; un `panic!` en la prueba 3 no oculta la 4; `include_str!("C:/Windows/win.ini")` se rechaza con mensaje claro; una bomba de memoria se detiene; instalador ≤ 35 MB | Sin Build Tools no enlaza: documentarlo en el golpe 0. Instalador grande: wasmi |
| **S3. Motor didáctico** (3-4 días) | `memoria` con `aplicar`, NLL y `disponer`; guion «mover un String» y uno de `&mut` doble; `Escenario.svelte` con `crossfade` | Instantáneas `insta` estables; el comprobador produce E0382 y E0499 donde `rustc` los produce; `xtask` detecta un guion falso puesto a propósito; 60 fps en un portátil modesto; versión con movimiento reducido; NVDA lee la narración de cada paso | Si la animación por diferencias no basta: Motion (MIT) |
| **S4. Editor** (2 días) | `EditorRust` diferido con tema por variables, diagnósticos y rangos editables; `CodigoLeible` con huecos `<input>` | AltGr y teclas muertas (teclados de España y Latinoamérica) en Chrome, Firefox, WebKit (Playwright) y WebView2; diagnóstico bien colocado en una línea con tildes; CodeMirror ≤ 160 KB brotli | Barra de teclas de Rust como red de seguridad |
| **S5. Contenido** (2 días) | 10 retos de todos los tipos en TOML, esquema con `schemars` y `.taplo.toml`, `xtask contenido --verificar` | VS Code autocompleta y marca un campo mal escrito; la verificación detecta 3 retos mal etiquetados a propósito (código de error equivocado, salida equivocada, «compila» falso); tarda ≤ 2 min | Ajustar el formato antes de escribir el temario |
| **S6. Arte** (2-3 días) | Un `.blend` de caja fuerte; script `bpy` que renderiza el dial (36 posiciones) y la apertura (≈ 48 fotogramas) en noche y día; opcional: `.glb` + Threlte | Arte del nivel ≤ 600 KB; apertura fluida con sprites y CSS 3D; (opcional) Threlte ≥ 50 fps en gráfica integrada con ≤ 250 KB de JS diferido | Sin Threlte: la fase 2 se queda con sprites |
| **S7. Despliegue** (1 día) | Worker en una URL `*.workers.dev` con `_headers`, CSP y *service worker* | Enlace profundo funciona; cero errores de CSP; Lighthouse accesibilidad ≥ 95; carga ≤ 4 s en 4G simulado; funciona sin conexión tras la primera visita; MP3 y (si se quiere) Opus suenan en WebKit | Ajustar CSP o caché |
| **S8. Tema y accesibilidad** (1-2 días, junto a S1) | Tokens, `tema-inicial.js`, ajustes de tema, texto, movimiento y contraste | Sin destello de tema al recargar; texto al 200 % sin cortes; axe sin violaciones en noche y día; foco visible en todo | Corregir tokens con la sección de diseño |

**Regla de decisión:** si fallan **S1** o **S2** sin arreglo razonable, o dos cualesquiera de los
demás, se reabre esta ADR con los datos medidos.

### 7.3 Orden de construcción después de los spikes (resumen)

| Fase | Contenido | Resultado visible |
|---|---|---|
| 1. Rebanada vertical | Niveles 1-2; título, mapa, briefing, cerradura, explicación siempre visible; barras (botín, dial del nivel, alarma); 3 logros; ajustes con noche/día, texto y movimiento; guardado y exportación; apertura con sprites; web publicada | Un principiante juega 30 minutos sin ayuda; axe sin errores |
| 2. El corazón de Rust | Niveles de propiedad, préstamos y *slices*; motor didáctico completo y minijuegos; taller e instalador de Windows; puerta 3D si S6 lo avaló | Lo que ninguna otra herramienta enseña igual |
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
| 22 | Contrastes de la paleta de arranque | **Calculados** (todos AA) | Fórmula de luminancia relativa de WCAG 2.x |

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
