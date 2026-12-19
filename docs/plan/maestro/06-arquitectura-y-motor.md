# 6. Arquitectura técnica y motor de retos

Este capítulo explica cómo está hecho el juego por dentro: qué herramientas se usan y por qué, cómo
se reparte el trabajo entre Rust y la interfaz web, cómo se guarda la partida, cómo se escriben los
retos, cómo se corrige una respuesta, cómo se garantiza que nada de lo que el juego afirma sobre un
programa sea falso, cómo se dibujan las láminas de memoria, cómo funciona el taller de escritorio
con código real y cómo se publica todo.

Sigue el **canon** del plan (`plan/canon.md`), que manda sobre todo lo demás, y destila la decisión
de arquitectura (`arquitectura-decision.md`) y el motor de retos y contenido
(`motor-de-retos-y-contenido.md`). Donde esas secciones decían otra cosa que el canon (nombres en
el código, carpeta del contenido, paleta, tipografías, presupuesto del instalador, pistas que
descartaban opciones, botones de la manivela), aquí ya aparece corregido y se indica el conflicto
(Knn) que lo decidió.

Dos reglas resumen el capítulo entero:

> **El juego piensa en Rust y se dibuja en la web.** Si algo puede estar *mal* (si una respuesta es
> correcta, cuánto botín se gana, qué insignia salta, si un préstamo es ilegal, dónde va cada pieza
> de una lámina), vive en Rust y tiene una prueba. Si algo solo puede *verse* mal (un color, una
> curva de animación, un sonido), vive en la interfaz.

> **Lo que el juego afirma sobre un programa lo ha dicho antes `rustc`.** Ninguna respuesta,
> salida, código de error, línea marcada o paso de una lámina llega al jugador sin que la
> integración continua haya compilado y ejecutado ese programa con el `rustc` fijado y haya
> comprobado que coincide.

Marcas que usa el capítulo:

- **[verificado]**: comprobado con `rustc 1.100.0 (0ef1bc386 2026-11-09)`, edición 2024, en el
  equipo del usuario, o en la documentación oficial. Todos los programas Rust de este capítulo que
  se presentan como reales se han compilado y ejecutado así.
- **[estimación]**: cifra razonada sin medir; se recalibra.
- **[spike Sn]**: se resuelve en la prueba técnica Sn (apartado 6.13).
- **[canon]** y **[usuario Uxx]**: decisión del canon o pendiente del usuario.
- **Esquema**: código que muestra la forma de algo y todavía no se ha compilado (sus nombres finales
  se fijan en un *spike*).

**Palabras de este capítulo.** Quien construya el juego las conoce; quien aprende Rust desde cero,
quizá no.

| Palabra | Qué quiere decir aquí |
|---|---|
| *Crate* | Un paquete de código Rust: una biblioteca o un programa. Este proyecto tiene varios (`nucleo`, `memoria`, `taller`...). |
| *Workspace* | Un grupo de *crates* que se compilan juntos y comparten `Cargo.lock`. |
| WASM (WebAssembly) | Formato de programa que ejecuta el navegador. El núcleo de Rust se compila a WASM para correr dentro de la web. |
| `wasm32-wasip1` | Variante de WASM con una interfaz mínima de sistema (entrada, salida, argumentos). La usa el taller para ejecutar aislado el código del jugador. |
| Svelte y TypeScript | Las herramientas de la interfaz. Svelte convierte componentes en HTML, CSS y JavaScript; TypeScript es JavaScript con tipos. |
| Tauri | Programa que convierte la web del juego en una aplicación de Windows y le añade capacidades (por ejemplo, llamar al `rustc` del jugador). |
| Frontera | El punto exacto por el que la interfaz habla con el núcleo de Rust. Aquí es una sola función: `despachar`. |
| TOML y JSON | Formatos de texto para datos. Los retos se escriben en TOML (el formato de `Cargo.toml`); el juego los lee convertidos a JSON. |
| CI (integración continua) | Las comprobaciones automáticas que GitHub ejecuta en cada cambio. |
| *Lexer* | La parte del compilador que corta el código en fichas (`fn`, `main`, `(`...). El juego usa el *lexer* real de `rustc` para comparar respuestas. |
| *Sandbox* | Caja de arena: un entorno cerrado donde un programa se ejecuta sin poder tocar archivos, red ni nada de fuera. |
| NLL | *Non-lexical lifetimes*: la regla actual de Rust por la que un préstamo dura hasta su último uso, no hasta la llave `}` que cierra el bloque. |
| Instantánea | Lo que dijo `rustc` de verdad sobre un programa (errores, salida), guardado en el repositorio para detectar cambios. |
| *Spike* | Prototipo corto y medible que se hace antes de construir para comprobar una suposición. |

---

## 6.1 La decisión en un minuto

Se eligió la arquitectura **«C+»**: interfaz web con **Svelte 5 y TypeScript**; todo lo que decide
(reglas, corrección de retos, progreso, insignias y el modelo de las láminas de memoria) en
**crates de Rust compilados a WebAssembly**; la misma web empaquetada como **aplicación de
escritorio con Tauri 2**, que añade un **taller local** donde el código del jugador se compila con
su propio `rustc` y se ejecuta aislado en **wasmtime**.

| Pregunta | Respuesta |
|---|---|
| Ganadora | **C** (8,14 sobre 10 ponderado), por delante de **A**, Rust de punta a punta con Leptos (7,60), y de **B**, motor Bevy (5,30). |
| Qué se toma de las perdedoras | De A: el motor didáctico en Rust (escenas, operaciones, comprobador de préstamos de juguete, disposición), la escalera de contribución, «Ver cómo está hecho» y el taller con wasmtime. De B: los minijuegos didácticos, el único momento audaz (la apertura), el repaso con cajas de Leitner, el *lexer* real de `rustc` para comparar respuestas y no tocar el paquete raíz. |
| Qué se descarta de la ganadora | GSAP (licencia no libre e innecesario), Paraglide (un solo idioma), los guiones de lámina como fotos completas por paso, el subdominio de dos niveles (sin certificado), el script de tema en línea (choca con la CSP) y convertir el juego de terminal en cliente del núcleo. |
| Repositorio | El mismo `revientacajas`. El `Cargo.toml` raíz sigue siendo el juego de terminal y además declara un *workspace*. `src/` y `examples/` no se tocan. |
| Contenido | TOML (retos, distritos, guiones, insignias) y Markdown (el plan del Jefe), validados en CI con el `rustc` real y compilados a un JSON por distrito. |
| Web | Archivos estáticos en Cloudflare Workers, en `revientacajas.joseardiles.online`. **No compila código de nadie.** |
| VM de Oracle | Sirve solo el modo clásico de terminal, en `revientacajas-terminal.joseardiles.online`. Nunca compila código. |
| Escritorio | Instalador NSIS de Tauri (por usuario, sin administrador) en GitHub Releases, con actualizaciones firmadas. **Hasta 60 MB** [canon, K71]. |
| Plan B | Si el spike S1 demuestra que la frontera Rust-TypeScript es inmanejable, se reescribe solo `app/` con Leptos; los crates y el contenido no cambian. |

```mermaid
flowchart LR
  subgraph AUTOR["Quien escribe retos"]
    T["contenido/<br/>TOML + Markdown"]
  end
  subgraph CI["GitHub Actions"]
    V["cargo xtask contenido --verificar<br/>(rustc 1.100 real)"]
    J["JSON por distrito<br/>+ núcleo WASM + interfaz"]
  end
  subgraph WEB["Navegador (web)"]
    W["Svelte + núcleo WASM<br/>retos cerrados y montaje"]
  end
  subgraph ESC["Windows (escritorio, Tauri)"]
    E["La misma interfaz y el mismo núcleo"]
    TA["Taller: rustc del jugador<br/>→ wasm32-wasip1 → wasmtime"]
  end
  subgraph VM["VM de Oracle"]
    K["Modo clásico de terminal (ttyd)"]
  end
  T --> V --> J
  J -->|"Cloudflare Workers<br/>(solo archivos)"| W
  J -->|"instalador NSIS"| E
  E --> TA
  W -.->|"enlace"| K
```

[Detalle: la decisión en un minuto](plan/secciones/arquitectura-decision.md#0-la-decisión-en-un-minuto)

---

## 6.2 Por qué esta arquitectura

### 6.2.1 Criterios y pesos

Un comité técnico leyó las tres propuestas completas, contrastó sus afirmaciones con fuentes
primarias y con el propio equipo del usuario, y puntuó cada opción de 1 a 10 en diez criterios. Los
pesos salen de lo que pidió el usuario («quiero una interfaz, quiero detalles, quiero visuales...
menús, barras de progreso, logros, configuraciones, modo noche, explicaciones visuales, un buen
juego») y suman 100.

| # | Criterio | Peso | Por qué pesa eso |
|---|---|---|---|
| C1 | Riqueza de la interfaz, animación y sensación de juego | 12 | Es lo primero que pidió el usuario: menús, barras, insignias, detalles. |
| C2 | Visualizaciones didácticas (propiedad, préstamos, pila y montículo, *lifetimes*) | 12 | Es el corazón pedagógico: «explicaciones visuales». |
| C3 | Editor de código | 8 | Imprescindible para huecos, arreglos y el taller, aunque el 80-90 % de los retos no necesita un editor completo. |
| C4 | Web y escritorio | 10 | La web da alcance; el escritorio es el único sitio donde se compila código real. |
| C5 | Velocidad hasta un MVP bonito | 14 | Una sola persona que aprende, con ayuda de IA: ver algo bonito pronto mantiene vivo el proyecto. |
| C6 | Mantenibilidad durante 2 o 3 años | 10 | Rotura de APIs, dependencias, facilidad para encontrar ayuda. |
| C7 | Valor pedagógico de la arquitectura | 10 | Solo lo que cambia entre opciones: que el propio código del juego sea Rust legible. |
| C8 | Accesibilidad | 10 | Público principiante: contraste, teclado, lector de pantalla, movimiento reducido. |
| C9 | Rendimiento y tamaño | 6 | Importa en móvil y en la primera visita; ninguna opción es inviable. |
| C10 | Riesgo técnico (10 = mínimo) | 8 | Probabilidad de quedarse atascado o de tener que rehacer. |

C7 no pesa el doble porque el encargo es **un videojuego que enseñe Rust**, «no un juego que solo
esté hecho en Rust».

### 6.2.2 Puntuaciones y totales

| Criterio (peso) | A. Leptos + Tauri | B. Bevy + egui | C. Svelte + núcleo Rust + Tauri | Lo que decidió la nota |
|---|---|---|---|---|
| C1 Interfaz (12) | 8 | 7 | **9** | C tiene el ecosistema más maduro para interfaces animadas (transiciones de Svelte, bits-ui, Threlte para el 3D puntual). B se siente más «videojuego», pero menús, listas y texto largo cuestan mucho más. |
| C2 Láminas (12) | **9** | 8 | **9** | A trae la mejor ingeniería del modelo (`Escena`/`Operacion` con comprobador de juguete). C la iguala al adoptarla dentro del núcleo. En B el texto vive en un lienzo que no se amplía ni lee un lector de pantalla. |
| C3 Editor (8) | 7 | 4 | **9** | CodeMirror 6 nativo en C. En B, egui va dos versiones por detrás [verificado] y hay riesgo con AltGr y las teclas muertas del teclado español. |
| C4 Web y escritorio (10) | **9** | 6 | **9** | La misma compilación en el navegador y en WebView2. B pesa varios MB y exige WebGL2. |
| C5 Velocidad (14) | 5 | 3 | **8** | Vite recarga un componente en menos de un segundo sin perder el estado; A recompila de 4 a 15 s por retoque [estimación]; B, de 20 a 60 s. |
| C6 Mantenibilidad (10) | **7** | 5 | **7** | Leptos va por la 0.8 con la 0.9 en RC [verificado]; Bevy rompe su API cada pocos meses; C tiene dos ecosistemas que actualizar. |
| C7 Pedagogía (10) | **9** | 8 | 6 | En C la interfaz es TypeScript; el Rust «de libro» está en los crates puros, que se pueden leer desde el juego. |
| C8 Accesibilidad (10) | **9** | 3 | **9** | DOM semántico en A y C. AccessKit no tiene adaptador web oficial [verificado], así que el lienzo de B es una caja negra. |
| C9 Rendimiento (6) | 7 | 4 | **8** | C: primera pantalla útil por debajo de 500 KB con código dividido por ruta. |
| C10 Riesgo (8) | 6 | 4 | **7** | C: piezas estables y muy usadas; resta por dos ecosistemas y SvelteKit 3 recién salido. |
| **Total ponderado** | **7,60** | **5,30** | **8,14** | |

La opción elegida, **C+** (C con el motor didáctico de A dentro del núcleo), sube C7 a 7 y baja un
poco C5 por el trabajo extra en Rust: total estimado **8,17**.

### 6.2.3 ¿Aguanta si cambian las prioridades?

| Escenario | Cambios de peso | A | B | C | Gana |
|---|---|---|---|---|---|
| Base | Ninguno | 7,60 | 5,30 | **8,14** | C |
| «Todo en Rust» | C7 de 10 a 20; C5 de 14 a 7; C9 de 6 a 3 | **7,94** | 5,77 | **7,94** | Empate A y C |
| «Sensación de videojuego» | C1 a 24; C2 a 14; C3 a 4; C8 a 4; C9 a 2 | 7,64 | 5,80 | **8,18** | C |
| «MVP rápido» | C5 a 24; C6 a 5; C7 a 5 | 7,30 | 4,95 | **8,29** | C |

A solo empata con C si «que todo sea Rust» pesa el doble y la velocidad la mitad, justo lo
contrario del encargo. Ese empate justifica dos cosas: mantener A como **plan B** para la interfaz y
llevar a Rust todo lo que no sea dibujar. B no gana en ningún escenario.

### 6.2.4 Alternativas descartadas

| Alternativa | Por qué se descarta | Qué se aprovecha |
|---|---|---|
| **A. Leptos + Trunk + Tauri** | Iteración visual lenta, sin recarga en caliente fiable, menos componentes y animación; la guía de Tauri para Leptos dice estar al día solo para Leptos 0.6 [verificado]. | Plan B para `app/`; el crate `memoria`; «Ver cómo está hecho»; el diseño del taller; los presupuestos de tamaño en CI; la galería de desarrollo; el subdominio correcto. |
| **B. Bevy + egui** | Accesibilidad web inviable; editor débil; varios MB de descarga; API que cambia cada pocos meses. | Los minijuegos, la apertura como único momento audaz, el repaso de Leitner, `ra-ap-rustc_lexer`, el respaldo de imágenes prerenderizadas en Blender. |
| Dioxus 0.7 | En escritorio cada evento cruza un canal hacia el webview; la 0.8 está en alfa con cambios incompatibles [verificado]. | Nada específico. |
| Bevy solo para la escena 3D | Varios MB de WASM y GPU obligatoria para una sola escena. Threlte y three.js lo hacen con unos 220 KB bajo demanda. | Nada. |
| React o SolidJS | React pesa más y sus reglas de *hooks* provocan errores sutiles; SolidJS 2.0 es muy reciente. Svelte trae transiciones, movimiento reducido y avisos de accesibilidad en el compilador. | Nada. |
| Electron | Instaladores de más de 100 MB y sin sistema de permisos por capacidades. Tauri reutiliza WebView2, que Windows 11 ya trae. | Nada. |
| Taller que compila a `.exe` nativo | Exige el enlazador de MSVC al jugador y no aísla archivos ni red. | Nada. |
| Compilar en la VM de Oracle | Es justo el riesgo prohibido (código de desconocidos en un servidor) y 1 GB de RAM no da para compilar Rust aislado. | Nada. |
| Proxy propio hacia el Rust Playground | Su README no publica condiciones para terceros [verificado]. | Se reevalúa solo con permiso escrito de sus mantenedores. |
| `rustc` compilado a WASM en el navegador | Experimental: decenas de MB, *nightly* parcheado por terceros, cabeceras especiales. | Línea de investigación después de la 1.0. |

### 6.2.5 Consecuencias aceptadas y cuándo se revisa

**A favor:** la interfaz se construye con la herramienta más madura para interfaces ricas,
accesibles y animadas, y el diseño se itera en tiempo real; todo lo que podría enseñar algo falso
está en Rust, probado y contrastado con `rustc`; web y escritorio comparten una sola interfaz; el
juego de terminal y las 14 etapas siguen intactos.

**En contra, a sabiendas:**

- **Dos lenguajes.** El usuario no podrá tocar la interfaz sin aprender Svelte y TypeScript. Se
  compensa con una escalera de contribución cuyos seis primeros peldaños son contenido o Rust
  (6.5.11).
- **La interfaz que se ve no es un ejemplo de Rust.** Se compensa con «Ver cómo está hecho», que
  enseña el código Rust real que evaluó cada respuesta.
- **Node es necesario para desarrollar** (ya instalado: 24.22.1). El jugador nunca lo necesita.
- **Dos ecosistemas que actualizar.** Renovación mensual agrupada y versiones fijadas.
- **El contenido viaja con la solución dentro.** Un jugador curioso puede verla en el JSON. Es un
  juego para una persona, sin clasificaciones ni premios: no se ofusca.

**Se reabre la decisión si:** S1 falla (tipos inservibles o un cambio en Rust tarda más de 20 s en
verse; primero se prueba `ts-rs` y después Leptos); se decide publicar apps móviles nativas pronto;
aparece un adaptador web oficial de AccessKit y el diseño pide un 3D omnipresente; o el equipo del
Playground da permiso escrito para usar su API.

[Detalle: comparativa ponderada](plan/secciones/arquitectura-decision.md#1-comparativa-ponderada)
y [decisión final (ADR-001)](plan/secciones/arquitectura-decision.md#2-adr-001-decisión-final)

---

## 6.3 Herramientas y versiones

Versiones fijadas el 16-12-2026. «V» = comprobada por el comité en crates.io o npm; «P» = tomada de
una propuesta y pendiente de confirmar al instalar.

### 6.3.1 Rust

| Pieza | Versión | Dónde | Para qué | |
|---|---|---|---|---|
| Rust | **1.100.0** con `wasm32-unknown-unknown` y `wasm32-wasip1` | Todo | Fijado en `rust-toolchain.toml` para que los errores esperados de los retos no cambien sin querer | V |
| `serde`, `serde_json` | 1.0.230, 1.0.157 | Todos | Partidas y contenido compilado | P |
| `thiserror` | 2.0.21 | `nucleo` | Errores con mensajes en español | P |
| `ra-ap-rustc_lexer` | **=0.190.0** (exacta: no promete estabilidad) | `nucleo` | El *lexer* real de `rustc` para comparar respuestas por fichas | V |
| `similar` | 3.3.0 | `nucleo` | Diferencias entre la salida esperada y la escrita | P |
| `wasm-bindgen` y `wasm-bindgen-cli` | **=0.2.130** (tienen que coincidir) | `nucleo-web` | Exportar el núcleo a JavaScript | V |
| `tsify` | 0.5.8 (reserva: `ts-rs` 12.0.1) | `nucleo-web` | Tipos TypeScript generados desde Rust | V |
| `serde-wasm-bindgen` | 0.6.5 | `nucleo-web` | Pasar datos sin JSON intermedio | V |
| `console_error_panic_hook` | 0.1.7 | `nucleo-web` | Pánicos legibles en la consola | P |
| `toml`, `pulldown-cmark`, `schemars` | 1.2.3, 0.13.6, 1.2.3 | `xtask` | Leer el contenido, el Markdown del plan del Jefe y generar el esquema JSON | P, P, V |
| `syn` | 3.0.10 | `taller` (nativo) | Comprobaciones de estructura del código del jugador | V |
| `tauri` | **2.13.1** (la 3.0 está en alfa: no se usa) | `escritorio` | Aplicación de escritorio | V |
| `tauri-plugin-updater`, `-dialog`, `-window-state`, `-single-instance` | 2.14.1, 2.9.0, 2.5.1, 2.5.5 | `escritorio` | Actualizaciones firmadas, exportar e importar, recordar la ventana, evitar dos copias pisándose la partida | P |
| `wasmtime`, `wasmtime-wasi` | **51.0.1** (la 52 está en RC) | `taller` | Ejecutar aislado el programa del jugador | V |
| `wasmi`, `wasmi_wasi` | 2.0.6 | `taller` (reserva) | Intérprete más ligero si el programa del instalador pasa de 25 MB | V |
| `win32job` | 2.1.0 | `taller` | Job Object de Windows: memoria, número de procesos, matar al cerrar | V |
| `tempfile`, `regex` | 3.27.0, a fijar | `taller` | Carpeta temporal por compilación; traducción en vivo de las fichas del Escribano | P |
| `insta`, `proptest`, `wasm-bindgen-test` | 1.49.0, 1.12.0, 0.3.80 | Pruebas | Instantáneas, propiedades del comprobador de préstamos, pruebas de la fachada | P |

**Descartados a propósito:** `wasm-pack` (lo sustituye `cargo xtask wasm`); `rand` en el núcleo
(la semilla llega desde JavaScript con `crypto.getRandomValues` y el núcleo usa un generador
determinista: partidas reproducibles); `syn` dentro del WASM de la web (dar solo errores de
sintaxis haría creer que «compila» cuando no); `unicode-normalization` (una tabla de 15 caracteres
del español basta, 6.7.2).

### 6.3.2 Interfaz (npm, solo en `app/`)

| Paquete | Versión | Para qué | |
|---|---|---|---|
| `svelte` | 5.61.1 | Componentes y reactividad (runas) | V |
| `@sveltejs/kit`, `@sveltejs/adapter-static` | 3.5.3, 4.0.1 | Rutas, *service worker*, salida estática con respaldo SPA | V |
| `vite` | 8.4.4 | Servidor de desarrollo y compilación | V |
| `typescript` | **6.0.3 fijado** (Kit 3.5.3 acepta `^6.0.0` o `^7.1.0`; la última es la 7.0.2) | Tipos | V |
| `svelte-check` | 4.8.1 | Tipos y accesibilidad en CI | P |
| `codemirror`, `@codemirror/view`, `@codemirror/state` | 6.0.2, 6.44.3, 6.7.6 | Editor | V |
| `@codemirror/lang-rust`, `@lezer/rust`, `@lezer/highlight` | 6.0.2, 1.0.3, 1.2.5 | Gramática de Rust y resaltado estático con la misma gramática | V, P, P |
| `@codemirror/lint`, `@codemirror/autocomplete` | 6.9.8, 6.20.4 | Diagnósticos y cierre de paréntesis | P |
| `bits-ui` | 2.24.1 | Diálogos, pestañas, deslizadores e interruptores accesibles sin estilo impuesto | V |
| `idb-keyval` | 6.3.0 | Partidas en IndexedDB | P |
| `@tauri-apps/api`, `@tauri-apps/cli` | 2.13.0, 2.13.1 | Puente y herramienta de Tauri | P, V |
| `three`, `@threlte/core`, `@threlte/extras` | 0.187.0, 8.7.0, 9.25.1 | **Solo fase 2**: la puerta 3D en tiempo real | V |
| `vitest`, `@testing-library/svelte` | 5.1.2, 5.4.2 | Pruebas de componentes | P |
| `@playwright/test`, `@axe-core/playwright` | 1.66.0, 4.14.1 | Recorridos de extremo a extremo y accesibilidad | V |
| `size-limit`, `wrangler` | 14.3.0, 4.173.1 | Presupuesto de tamaño; despliegue en Cloudflare | P, V |

**Descartados:** GSAP (licencia propia de Webflow, no libre [verificado]; si un *spike* demostrara
que hace falta una línea de tiempo, se usaría Motion 15.0.3, MIT); Paraglide (el juego es solo en
español: basta `textos.ts` con funciones tipadas e `Intl.PluralRules`); Monaco (varios MB y mal en
móvil); howler.js (sin publicar desde 2023; Web Audio directo son unas 150 líneas).

**Identidad visual:** la paleta provisional de la arquitectura («sodio y cianotipo») y sus
tipografías (Big Shoulders Stencil, Atkinson Hyperlegible Mono) **quedan anuladas** (K49, K50).
Mandan los tokens de «Esmalte y pan de oro» y las fuentes Besley, Archivo, Recursive y Atkinson
Hyperlegible Next, autoalojadas en `woff2` con subconjunto latino (sin CDN: privacidad y juego sin
conexión).

### 6.3.3 Órdenes del proyecto

| Orden | Qué hace |
|---|---|
| `cargo xtask wasm` | `cargo build -p nucleo-web --target wasm32-unknown-unknown`, después `wasm-bindgen --target web` y `wasm-opt -Oz` (solo en publicación); deja el resultado en `app/src/lib/nucleo/generado/` |
| `cargo xtask contenido [--verificar]` | Valida y compila `contenido/` a JSON; con `--verificar`, contrasta cada programa con `rustc` (6.8) |
| `cargo xtask esquema` | Genera el esquema JSON del contenido para que VS Code valide y autocomplete |
| `cargo xtask tokens` | Genera `tokens.css` desde `tokens.toml` y comprueba los contrastes declarados (6.5.8) [propuesta de este capítulo] |
| `cargo xtask arte` | Lanza Blender sin ventana y empaqueta las imágenes |
| `cargo xtask web` | Todo lo anterior más `npm run build`; es el `beforeBuildCommand` de Tauri |
| `cargo xtask presupuesto` | Falla si algún archivo supera su presupuesto de tamaño (6.12) |
| `bacon` o `watchexec` | Recompila el WASM al guardar un `.rs` durante el desarrollo |

Preparación del equipo de desarrollo, una sola vez (los *targets* los instala `rustup` al ver
`rust-toolchain.toml`):

```powershell
rustup show                       # instala 1.100.0 y los targets declarados
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install tauri-cli --version "^2.13" --locked
npm ci --prefix app
```

Equipo de desarrollo comprobado [verificado]: Windows 11 Pro, Rust 1.100.0 (solo
`x86_64-pc-windows-msvc`), Visual Studio Build Tools 2026, Node 24.22.1, Blender 5.2 e Inkscape.

[Detalle: stack definitivo](plan/secciones/arquitectura-decision.md#3-stack-definitivo-y-estructura-del-repositorio)

---

## 6.4 Estructura del repositorio y convivencia con lo que ya existe

### 6.4.1 El árbol

**Mismo repositorio y mismo `Cargo.toml` raíz, convertido también en *workspace*.** Así se
conserva lo que el README promete hoy a un principiante: abrir PowerShell en la carpeta y escribir
`cargo run`.

```text
revientacajas/
├─ Cargo.toml                 # [package] revientacajas (juego de terminal, igual que hoy) + [workspace]
├─ Cargo.lock
├─ rust-toolchain.toml        # 1.100.0 + wasm32-unknown-unknown + wasm32-wasip1 + rustfmt, clippy
├─ .cargo/config.toml         # alias: xtask = "run -p xtask --"
├─ .taplo.toml                # asocia cada TOML del contenido con su esquema
├─ .gitattributes             # eol=lf en contenido/** (un autor en Windows no mete \r\n)
├─ README.md                  # se actualiza al implementar: enlaza al juego nuevo y al clásico
├─ CONTRIBUIR.md              # escalera de contribución (6.5.11)
├─ LICENSE-*                  # pendiente de la licencia [usuario U01]
│
├─ src/                       # JUEGO DE TERMINAL: intacto (modo clásico)
├─ examples/                  # ETAPAS 01-14: intactas (ruta de lectura)
│
├─ crates/
│  ├─ nucleo/                 # Rust puro: Partida, evaluar, dominio, economía, insignias,
│  │                          # pistas, repaso, tipos de contenido, clasico (pistas #, ~, .)
│  ├─ memoria/                # motor didáctico: Escena, Operacion, comprobador de juguete, disponer
│  ├─ nucleo-web/             # fachada wasm-bindgen + tsify: lo ÚNICO que sabe que existe JavaScript
│  └─ taller/                 # escritorio y CI: rustc → wasm32-wasip1 → wasmtime + arnés
├─ xtask/                     # wasm, contenido, esquema, tokens, arte, web, presupuesto
│
├─ contenido/                 # lo que más crecerá; se edita sin programar (6.6)
│  ├─ distritos/05-el-puerto/{distrito.toml, plan.md, retos/, guiones/, plantillas/, caja-distrito/}
│  ├─ conceptos.toml, malentendidos.toml, glosario.toml, libro.toml
│  ├─ logros.toml             # insignias (en el código se llaman «logros»)
│  ├─ errores-rustc.toml      # fichas del Escribano
│  ├─ renombres.toml          # identificadores cambiados (para migrar partidas)
│  ├─ instantaneas/           # GENERADO por CI y versionado: lo que dijo rustc
│  └─ esquema/                # GENERADO por cargo xtask esquema
│
├─ app/                       # SvelteKit 3 en modo SPA
│  ├─ src/routes/             # una carpeta por ruta del canon (b.8)
│  ├─ src/lib/
│  │  ├─ nucleo/              # carga del WASM, tipos generados, envoltura motor.ts
│  │  ├─ estado/              # juego.svelte.ts, ajustes.svelte.ts (runas de Svelte 5)
│  │  ├─ director/            # cola de eventos del núcleo → animación + sonido + anuncio
│  │  ├─ plataforma/          # web.ts, tauri.ts, almacen.ts, taller.ts
│  │  ├─ ui/                  # Boton, Dialogo, Barra, Placa, Aviso, Atajo...
│  │  ├─ codigo/              # CodigoLeible (estático + huecos), EditorRust (CodeMirror diferido)
│  │  ├─ visual/              # Lamina, Escenario (SVG), piel/herrumbre/, minijuegos
│  │  ├─ apertura/            # imágenes de la apertura; escena3d/ en fase 2
│  │  ├─ audio/               # buses sobre Web Audio
│  │  ├─ tema/                # tokens.toml, tokens.css (generado), base.css, materiales.css
│  │  └─ textos.ts            # textos de interfaz y plurales
│  └─ static/                 # tema-inicial.js, fuentes/, arte/, audio/, _headers, contenido/ (generado)
│
├─ escritorio/                # Tauri 2 (no src-tauri/: ya hay un src/ en la raíz y confundiría)
│  ├─ tauri.conf.json, capabilities/predeterminada.json, icons/
│  └─ src/{main.rs, comandos.rs, guardado.rs}
├─ arte/                      # FUENTES de arte (.blend, .svg en Git LFS) + scripts bpy
├─ deploy/                    # lo actual (VM, ttyd) + cloudflare/wrangler.jsonc
├─ docs/plan/
└─ .github/workflows/{ci.yml, web.yml, escritorio.yml}, dependabot.yml
```

Cambios respecto a la sección de arquitectura, por el canon: la carpeta del contenido es
`contenido/distritos/` con `distrito.toml` y no `niveles/` con `nivel.toml` (K74); en el código se
dice `caja_distrito` y nunca `boveda` (K73), por eso la carpeta de la apertura es `apertura/`; la
mini-lección se guarda en `plan.md` porque la interfaz la llama «el plan del Jefe» (K14).

### 6.4.2 El `Cargo.toml` raíz

El archivo de hoy (`[package] revientacajas`, edición 2024, `rand = "0.9"`) se queda igual y se
le añade, en la fase de implementación:

```toml
[workspace]
resolver = "3"
members = ["crates/*", "xtask", "escritorio"]
# `cargo run` y `cargo test` en la raíz siguen actuando SOLO sobre el juego de terminal,
# como dice el README. Para todo lo demás: `cargo test --workspace` o `-p nombre`.
default-members = ["."]

[profile.release.package.nucleo-web]
opt-level = "z"                # el WASM de la web, optimizado por tamaño
```

Más `[workspace.package]` (edición 2024, `rust-version = "1.85"`, el mínimo para esa edición),
las dependencias compartidas (`serde`, `serde_json`) y `opt-level = 2` para las dependencias en
desarrollo, para que Tauri y wasmtime vayan fluidos.

### 6.4.3 Convivencia con el juego de terminal y con `examples/`

| Pieza | Qué pasa | Por qué |
|---|---|---|
| `src/` (juego de terminal) | **No se toca.** Sigue compilando con `cargo run` en la raíz. | Es el final de la ruta de las 14 etapas (la etapa 14 se parece a `src/`). Convertirlo en cliente del núcleo rompería esa correspondencia. |
| `examples/etapa01..14` | **No se tocan.** `cargo run --example etapa07_struct_caja` sigue igual. CI comprueba que compilan (`cargo build --examples`). | Son la ruta de lectura del README. |
| Mecánica clásica (`#`, `~`, `.`) | Se **copia** a `nucleo::clasico`, con sus pruebas, para la taquilla de la estación y la máquina del Tuerto (`/clasico`). Duplicación pequeña e intencionada. | El terminal es un artefacto de aprendizaje congelado; el núcleo evoluciona. |
| Enlace juego-etapas | Cada `distrito.toml` declara `etapa_relacionada`; el plan del Jefe termina con «Para verlo en un programa completo: `cargo run --example etapa07_struct_caja`». Los encargos del taller (T14) trabajan sobre una copia de una etapa. | El juego nuevo y la ruta de lectura se refuerzan. |
| Despliegue del clásico | Sigue en la VM con ttyd, en otro subdominio (6.11.2). | Coste cero y sigue siendo útil. |
| `Cargo.lock` y `target/` | Compartidos por el *workspace*. `cargo run` del terminal solo compila sus dependencias. | Efecto secundario avisado en el README: la primera vez, `rustup` descarga los *targets* WASM (decenas de MB). |

[Detalle: estructura y convivencia](plan/secciones/arquitectura-decision.md#3-stack-definitivo-y-estructura-del-repositorio)

---

## 6.5 Diseño de alto nivel

### 6.5.1 Componentes y reglas de dependencias

```mermaid
flowchart TB
  subgraph CONT["contenido/ (TOML + Markdown, en español)"]
    DIS[distritos, cajas, retos, guiones]
    CAT[insignias, glosario, fichas del Escribano]
  end
  subgraph XT["xtask (Rust, en desarrollo y CI)"]
    VAL[validar + verificar con rustc]
    GEN["JSON por distrito + esquema"]
  end
  subgraph CORE["crates puros (Rust, sin entrada ni salida)"]
    NU["nucleo: Partida, evaluar, dominio, economía, insignias, pistas, repaso"]
    ME["memoria: Escena, Operacion, comprobador de juguete, disponer"]
  end
  subgraph WEBC["nucleo-web (wasm-bindgen + tsify)"]
    MOT["Motor: despachar(Accion, ahora) → Resultado"]
  end
  subgraph APP["app/ (Svelte 5, TypeScript)"]
    RUT[rutas y pantallas]
    EST["estado: juego, ajustes"]
    DIR["director: eventos → animación, sonido, anuncio"]
    VIS["visual: láminas SVG + minijuegos"]
    COD["codigo: CodigoLeible + EditorRust"]
    PLA["plataforma: web o tauri"]
  end
  subgraph ESC["escritorio/ (Tauri 2)"]
    CMD["comandos: guardar, cargar, taller"]
    TAL["taller: rustc → wasip1 → wasmtime"]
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

- `nucleo` y `memoria` no dependen de `wasm-bindgen`, `web-sys`, `tauri` ni de entrada y salida. Se
  prueban con `cargo test` en segundos y no leen el reloj.
- `nucleo-web` es la única que depende de `wasm-bindgen`. Es fina: unas 200 a 300 líneas
  [estimación].
- `taller` depende de `nucleo` (tipos de reto e informe) y de wasmtime; no de Tauri. Compila
  también en Linux, con el Job Object de Windows detrás de `cfg(windows)`, porque la CI ejecuta en
  WASM con su mismo código (6.8.3).
- `escritorio` depende de `nucleo` y `taller`; la interfaz le habla solo por comandos declarados.
- En `app/`, **ningún componente** evalúa respuestas ni calcula botín, insignias ni errores de
  préstamo.

**Rutas.** SvelteKit en modo SPA (`ssr = false`) con las rutas canónicas del canon (b.8): `/`,
`/partidas`, `/bienvenida`, `/plano`, `/distrito/[id]`, `/distrito/[id]/plan`,
`/distrito/[id]/caja/[caja]/rueda/[n]`, `/distrito/[id]/lamina/[guion]`, `/llavero`, `/repaso`,
`/insignias`, `/expediente`, `/cuaderno/...`, `/ajustes/[seccion]`, `/taller` (solo escritorio),
`/escritorio` (solo web), `/mercado`, `/trastienda`, `/clasico`, `/banco` y, solo en desarrollo,
`/dev/galeria`, `/dev/reto/[id]` y `/dev/guion/[id]`. Las rutas `/ciudad`, `/nivel/...`,
`/archivo` y `/final` de la sección de arquitectura quedan sustituidas (K27).

### 6.5.2 La frontera: `despachar(Accion, ahora)` y los eventos

La interfaz y el núcleo se hablan por **una clase y pocas funciones**; todo lo demás son tipos
generados desde Rust. Es el patrón de **acciones y eventos**: la interfaz pide algo («el jugador
probó esta combinación»), el núcleo decide y devuelve qué pasó, en orden. Una lista de acciones
produce siempre la misma lista de eventos: se puede probar, registrar y reproducir una partida.

El núcleo **no tiene reloj**: cada `despachar` recibe `ahora` (minutos locales desde una época
fija) desde TypeScript. Así el día de juego, el óxido y el repaso son reproducibles con `cargo test`
(sistemas D12, K76).

```rust
// crates/nucleo-web/src/lib.rs (esquema)
#[wasm_bindgen]
pub struct Motor { partida: nucleo::Partida, catalogo: nucleo::Catalogo }

#[wasm_bindgen]
impl Motor {
    /// Partida nueva o cargada. La semilla llega de `crypto.getRandomValues`.
    #[wasm_bindgen(constructor)]
    pub fn new(guardado: Option<String>, semilla: u64) -> Result<Motor, JsError>;

    /// Índice: distritos, cajas, conceptos, insignias, glosario, Libro (sin retos).
    pub fn cargar_indice(&mut self, json: &str) -> Result<(), JsError>;
    /// Retos, guiones y fichas de un distrito (se descarga al entrar en él).
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError>;

    /// La única puerta para cambiar la partida.
    pub fn despachar(&mut self, accion: Accion, ahora: u32) -> Result<Resultado, JsError>;
    /// Lo que la interfaz pinta, sin soluciones.
    pub fn vista(&self) -> VistaPartida;
    /// Un guion ya resuelto: cada paso con su escena, su disposición y su error si lo hay.
    pub fn guion(&self, id: &str, ancho: f32) -> Result<VistaGuion, JsError>;

    pub fn exportar(&self) -> String;
    pub fn validar_importacion(json: &str) -> Result<ResumenPartida, JsError>;
}
```

```rust
// crates/nucleo/src/acciones.rs (esquema; la lista completa está en sistemas §10.5)
#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo")]
pub enum Accion {
    EmpezarCaja { parada: u8, caja: CajaId },
    Responder { reto: RetoId, respuesta: Respuesta, seguridad: Option<Seguridad>, tiempo_ms: u32 },
    NoLoSe { reto: RetoId },
    ResponderPorque { reto: RetoId, razon: u8 },
    PedirPista { reto: RetoId },               // siempre la siguiente: estetoscopio, rayos X, chuleta
    PonerSilenciador { caja: CajaId },
    BajarMarcha { caja: CajaId, aceptar: bool },
    JugadaMinijuego { reto: RetoId, jugada: Jugada },
    RegistrarTaller { reto: RetoId, informe: InformeTaller },   // solo escritorio
    EmpezarRepaso { filtro: FiltroRepaso },    // Todo | Parada(u8) | Llave(ConceptoId)
    Comprar { cosmetico: CosmeticoId },
    CambiarAjusteDeJuego(AjusteDeJuego),
    RegistrarLectura(Lectura),                 // ficha leída, lámina recorrida, Libro abierto...
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo")]
pub enum Evento {
    ExplicacionLista { reto: RetoId, explicacion: Explicacion },  // SIEMPRE, aciertes o falles
    RuedaAlineada { rueda: u8, total: u8 },
    PilotoEncendido { pilotos: u8 },
    AlarmaGeneral { bolsa_perdida: u32 },
    RuedaEnEspera { rueda: u8, vuelve_tras: u8 },
    PreguntaPorque { reto: RetoId, razones: Vec<String> },
    RefuerzoOfrecido { concepto: ConceptoId },                    // el refuerzo de Reme
    BolsaCobrada { monedas: u32, prima: u32 },
    CajaAbierta { caja: CajaId },                                 // apertura corta
    CajaDistritoAbierta { parada: u8, botin_total: u32 },         // la apertura completa
    PestilloRetirado { parada: u8, dorado: bool },
    LlaveCambia { concepto: ConceptoId, talla: Talla, oxido: Oxido },
    LogroDesbloqueado { logro: LogroId },                         // «insignia» en la interfaz
    OficioSube { puntos: u32, motivo: MotivoOficio },
    RangoNuevo { rango: u8 },
}
```

Los nombres siguen el canon: `CajaDistritoAbierta` y no `BovedaAbierta` (K73); `PonerSilenciador`
y no «montar» (K55); el refuerzo es de Reme (K07). En TypeScript, una envoltura de unas decenas de
líneas carga el WASM en *streaming* y expone `motor`. Si alguien cambia un campo en Rust y olvida
la interfaz, `svelte-check` falla en CI.

### 6.5.3 El recorrido de una respuesta

```mermaid
sequenceDiagram
  participant J as Jugador
  participant C as Cerradura.svelte
  participant E as estado/juego
  participant M as Motor (WASM)
  participant D as Director
  participant P as Plataforma
  J->>C: Pulsa «Probar combinación»
  C->>E: despachar({ tipo: "Responder", reto, respuesta }, ahora)
  E->>M: motor.despachar(accion, ahora)
  M->>M: evaluar (puro) → dominio → botín → insignias
  M-->>E: Resultado { eventos, vista, guardar: true }
  E->>E: vista = resultado.vista ($state)
  E->>D: encolar(eventos)
  D->>D: PilotoEncendido → piloto que late + anuncio
  D->>D: ExplicacionLista → panel del resultado (siempre)
  D->>D: LogroDesbloqueado → la insignia se clava + sonido + anuncio
  E->>P: guardar(motor.exportar()), agrupando escrituras 500 ms
```

Tres principios:

1. **Una sola puerta de entrada al estado del juego:** `despachar`. Nada más cambia la partida.
2. **El director pone en escena.** Los eventos llegan juntos, pero se muestran en orden, cada uno
   con su sonido, su animación y su anuncio para el lector de pantalla. Con «Animaciones: Mínimas»,
   el director aplica todos de golpe y solo anuncia.
3. **Fallar enseña:** `ExplicacionLista` llega siempre, aciertes o falles, y el director nunca la
   descarta.

### 6.5.4 El director de escena

El director (`app/src/lib/director/`) es una cola: recibe los eventos del núcleo y decide **cómo**
se ven y se oyen, nunca **qué** pasó. Ejemplos:

| Evento | Con «Completas» | Con «Mínimas» | Sonido | Anuncio (`aria-live`) |
|---|---|---|---|---|
| `RuedaAlineada` | La rueda gira hasta alinear la muesca (240 ms, curva mecánica) | Aparece alineada | Clic de rueda | «Rueda 3 alineada. Ruedas alineadas: 3 de 5.» |
| `PilotoEncendido` | El piloto rojo late 2 veces (500 ms por latido, K58) | Se enciende fijo | Campanilla de máquina de escribir | «Alarmas: 1 de 3.» |
| `AlarmaGeneral` | 3 latidos y la campana (o la versión elegida en Sonido) | Fijo | Timbre, campanilla suave o nada | «Alarma general. La bolsa pierde 20 monedas.» |
| `CajaDistritoAbierta` | La apertura completa (2600 ms), se salta con cualquier tecla | Cambio directo al estado abierto | Secuencia de la apertura | «Caja del distrito abierta. Pestillo 5 retirado.» |
| `LogroDesbloqueado` | Escala de 0,9 a 1 y un único destello del metal | Aparece clavada | Pin y tres notas con sordina | «Insignia nueva: Ojo de tasador.» |

Los subtítulos de sonido no van en `aria-live`: son una **banda visual** con `aria-hidden`; el
lector de pantalla recibe el texto propio de cada evento (arte, desviación 6, K75). Nada parpadea
más de 2 veces por segundo.

### 6.5.5 Estado: quién es dueño de qué

| Estado | Dueño | Dónde vive | Persistencia |
|---|---|---|---|
| Partida: progreso, botín, oficio, llaves, insignias con fecha y lugar, estadísticas, ajustes **de juego** (dificultad, pistas, porqués...) | Rust, `nucleo::Partida` | Memoria del WASM | IndexedDB (web) o archivo (escritorio) |
| Vista de la partida (lo que la interfaz necesita pintar) | Rust la calcula; TypeScript la guarda | `estado/juego.svelte.ts` con `$state` | No (se recalcula) |
| Ajustes **de presentación**: modo de color, esmalte, tamaño del texto, movimiento, contraste, volúmenes, subtítulos, atajos | TypeScript | `estado/ajustes.svelte.ts` | `localStorage` (`rc.ajustes.v1`, por partida): se leen **antes** de que cargue el WASM para no destellar |
| Contenido cargado | Rust (catálogo) | Memoria del WASM y caché HTTP | Caché del navegador o *service worker* |
| Pantalla actual | Router de SvelteKit | URL | Enlaces profundos |
| Cola de animaciones y sonidos | TypeScript, director | Memoria | No |
| Borradores del taller | TypeScript | Archivo por reto | Sí, solo en el equipo |

### 6.5.6 La partida en Rust

La partida tiene versión y migraciones, y la valida Rust al cargar. Esquema recortado (el
completo, con sus invariantes y un JSON de ejemplo, está en sistemas §10.2 y §10.3):

```rust
// crates/nucleo/src/partida.rs (esquema)
pub const VERSION_PARTIDA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partida {
    pub version: u32,
    pub id: String,                                   // "p-3f9a1c2e", sale de la semilla
    pub perfil: Perfil,                               // alias, trato, silueta, pañuelo, título
    pub juego: AjustesDeJuego,                        // lo que cambia reglas vive aquí, en Rust
    pub reloj: Reloj,                                 // día de juego (empieza a las 4:00)
    pub historia: Historia,                           // paradas, pestillos, escenas vistas
    pub cajas: BTreeMap<CajaId, EstadoCaja>,          // ruedas, pilotos, bolsa: se guarda tras cada rueda
    pub retos: BTreeMap<RetoId, HistorialReto>,       // para elegir variantes (no repetir en 14 días)
    pub conceptos: BTreeMap<ConceptoId, EstadoConcepto>, // el Leitner canónico, por llave
    pub malentendidos: BTreeMap<MalentendidoId, Malentendido>,
    pub economia: Economia,
    pub oficio: Oficio,
    pub logros: BTreeMap<LogroId, LogroObtenido>,     // con fecha y lugar (K76)
    pub contadores: Contadores,
    pub coleccion: Coleccion,                         // cosméticos, sellos, obras de Herrumbre
    pub diario: Vec<EntradaDiario>,
    pub taller: Taller,
    pub huerfanos: BTreeMap<String, serde_json::Value>, // contenido que ya no existe
    pub rng: u64,                                     // estado del generador determinista
}
```

**Migraciones.** Si cambia el formato, sube `version` y se añade una función pura
`Value -> Value` con su prueba y con partidas reales de la versión anterior guardadas en
`crates/nucleo/pruebas/partidas/`. Nunca se borra una migración. Antes de escribir una partida
migrada se guarda la original. Una partida de una versión **más nueva** que el juego no se
sobrescribe nunca: «Esta partida es de una versión más nueva del juego. Actualiza el juego para
abrirla.» Los identificadores de contenido que cambian se declaran en `contenido/renombres.toml`.

**Tamaño:** como mucho 300 KB tras un año de juego diario [estimación]; hasta 6 partidas por equipo
(K70).

### 6.5.7 Persistencia en la web y en el escritorio

| | Web | Escritorio (Tauri) |
|---|---|---|
| Partidas | IndexedDB con `idb-keyval`: claves `partidas/<id>` y `partida-activa` (UX D8) | `%APPDATA%\online.joseardiles.revientacajas\partidas\<id>.json` |
| Cuándo se guarda | Tras cada `Resultado` con `guardar: true`, agrupando 500 ms; como mínimo tras cada rueda | Igual |
| Integridad | `Partida::validar()` en Rust al cargar; si falla, se ofrece la última copia buena o importar una | Escritura atómica (archivo temporal y renombrar), 3 copias rotativas; el *backend* valida con los tipos de `nucleo` antes de escribir |
| Antes de migrar | Copia en `partida:<id>:v1` | `partida.v1.respaldo.json` |
| Protección | `navigator.storage.persist()`; aviso en modo privado: «Tu navegador puede borrar esta partida. Guarda una copia desde Ajustes.» | Permanente; no se borra al desinstalar salvo que el jugador lo pida |
| Exportar e importar | Archivo `.json` | El mismo archivo, con el diálogo nativo |
| Partidas borradas | Se recuperan durante 30 días | Igual |
| Ajustes de presentación | `localStorage` | `localStorage` de WebView2 (persistente) |
| *Service worker* | Sí: juego sin conexión tras la primera visita | No (los archivos van en el instalador) |

Una partida exportada en la web se importa en el escritorio y al revés: es el mismo `struct`. La
sincronización en la nube queda fuera de la 1.0 (sin cuentas, K79); si algún día llega, sería un
Worker con D1 y un código de partida anónimo, nunca la VM.

### 6.5.8 Temas: modo noche y modo día

**Mecanismo:** variables CSS como única fuente de verdad. Los valores son los del canon (d.13), que
toma la identidad «Esmalte y pan de oro» de la dirección creativa: verde botella esmaltado con
latón de noche, celadón con tinta verde de día. Nunca negro puro ni crema.

| Capa | Ejemplos | Quién la usa |
|---|---|---|
| Materiales y colores con nombre | `--esmalte`, `--esmalte-alto`, `--pizarra`, `--texto`, `--laton`, `--granate`, `--borde` | Todos los componentes |
| Semánticos | `--exito`, `--error`, `--aviso`, `--info` y sus fondos | Avisos, sellos, resultados |
| Memoria (el mismo color significa lo mismo en el código, en las láminas y en la interfaz) | `--mem-dueno`, `--mem-compartido`, `--mem-mutable`, `--mem-movido` (K72) | Láminas, resaltado, cintas de tiempo |
| Forma y tiempo | `--radio-*`, `--esp-*`, `--dur-*`, `--curva-*`, `--escala-texto` | Todo |

**Atributos en `<html>`:**

| Atributo | Valores | Lo pone |
|---|---|---|
| `data-tema` | `noche`, `dia` (K51) | Ajuste «Modo de color»: Como el sistema, Según la hora, Noche, Día |
| `data-esmalte` | `serie`, `azul-telegrafo` (noche), `gris-acero` (día) | Esmalte comprado en el mercado del Tuerto |
| `data-movimiento` | `completo`, `reducido`, `ninguno` (K52); en pantalla, Completas, Reducidas, Mínimas | Ajuste «Animaciones» |
| `data-contraste` | `normal`, `alto` | Ajuste «Contraste alto» |
| `data-daltonismo` | `no`, `rojo-verde`, `azul-amarillo` (nombre propuesto) | Ajuste «Colores para daltonismo» |
| `--escala-texto` | 0,9 a 2,0 en 7 pasos (K53) | Ajuste «Tamaño del texto» |

**Sin destello al cargar:** un archivo externo de unas 15 líneas, `static/tema-inicial.js`, se
carga en el `<head>` antes que nada, lee `rc.ajustes.v1` de la partida activa, resuelve «Como el
sistema» con `matchMedia` y «Según la hora» con las horas de Ajustes (8:00 y 20:00 por defecto), y
pone los atributos. Es externo, no en línea, para que la política de seguridad de contenidos (CSP)
no tenga que permitir scripts en línea. Con «Según la hora», la interfaz vuelve a mirar la hora cada
minuto. El cambio de modo es un fundido de 400 ms, como una lámpara.

**Una sola fuente para los tokens** [propuesta de este capítulo]: `app/src/lib/tema/tokens.toml`
declara cada token con su valor de noche y de día y la lista de pares que deben contrastar (texto
sobre esmalte, latón sobre esmalte...). `cargo xtask tokens` genera `tokens.css` y la CI recalcula
los contrastes con la fórmula de las WCAG 2.x y falla si alguno baja del mínimo del canon. La
dirección creativa pedía esta fuente única y dejaba su forma a la técnica.

```css
/* app/src/lib/tema/tokens.css (generado; extracto con los valores del canon, d.13) */
:root,
:root[data-tema="noche"] {
  --esmalte: #16332C;  --esmalte-alto: #1F433A;  --pizarra: #0F2621;
  --texto: #F1E8CF;    --texto-tenue: #BCC2AC;   /* 11,13:1 y 7,42:1 sobre el esmalte */
  --laton: #E2BC5E;    --sobre-laton: #16332C;
  --granate: #7A1F2B;  --borde: #8C9C72;         --linea-actual: #1F3E34;
  --mem-dueno: #F1E8CF; --mem-compartido: #8CC8FF;
  --mem-mutable: #F4975A; --mem-movido: #7E918A;
}
:root[data-tema="dia"] {
  --esmalte: #D8E4DC;  --esmalte-alto: #EEF4EF;  --pizarra: #F6F9F4;
  --texto: #13281F;    --texto-tenue: #3D584D;   /* 11,88:1 y 5,94:1 */
  --laton: #7A5A10;    --sobre-laton: #FFFBF0;
  --granate: #8B2A36;  --borde: #5F7368;         --linea-actual: #E8EFD9;
  --mem-dueno: #13281F; --mem-compartido: #1D5A94;
  --mem-mutable: #A4470F; --mem-movido: #6F8078;
}
:root[data-tema="noche"][data-esmalte="azul-telegrafo"] {
  --esmalte: #172C3D;  --esmalte-alto: #203A50;  --pizarra: #0F2130;
}
:root[data-tema="dia"][data-esmalte="gris-acero"] {
  --esmalte: #DCE2E4;  --esmalte-alto: #F0F3F4;  --pizarra: #F7F9FA;
}
:root[data-tema="noche"][data-contraste="alto"] { --esmalte: #0C221C; --texto: #FFFFFF; --laton: #FFD866; }
:root[data-tema="dia"][data-contraste="alto"]   { --esmalte: #FFFFFF; --texto: #06140F; --laton: #5A3E00; }
:root {
  --escala-texto: 1;
  --fuente-titulos: "Besley", Georgia, serif;
  --fuente-texto: "Archivo", system-ui, sans-serif;
  --fuente-codigo: "Recursive", ui-monospace, monospace;
  --dur-instante: 80ms; --dur-rapida: 120ms; --dur-base: 200ms;
  --dur-media: 320ms;   --dur-lenta: 480ms;  --dur-escena: 2600ms;
  --curva-mecanica: cubic-bezier(0.5, 0, 0.1, 1);
}
:root[data-movimiento="reducido"] { --dur-media: var(--dur-base); --dur-escena: var(--dur-base); }
:root[data-movimiento="ninguno"]  { --dur-media: 0ms; --dur-escena: 0ms; }
:focus-visible { outline: 3px solid var(--laton); outline-offset: 2px; }  /* nunca animado */
```

**Quién consume los tokens:**

| Consumidor | Cómo |
|---|---|
| Componentes Svelte y CSS | `var(--...)` directamente |
| SVG de las láminas | `fill="var(--esmalte-alto)"`, `stroke="var(--mem-compartido)"`: cambiar de modo no redibuja nada |
| CodeMirror | `EditorView.theme` y `HighlightStyle` con `var(--...)` |
| Resaltado estático | Clases de Lezer asignadas a las mismas variables |
| Escena 3D (fase 2) y lienzos | `getComputedStyle(document.documentElement)` al cambiar de modo |
| Imágenes con versión de noche y de día | `background-image: var(--render-caja)`: respeta el modo elegido a mano, cosa que `<picture media>` no haría |

![Portada en modo noche](plan/maquetas/capturas/portada-noche.png)

![Portada en modo día](plan/maquetas/capturas/portada-dia.png)

*La misma portada de la maqueta en los dos modos: solo cambian las variables CSS. La maqueta
todavía dice «9 de 33» insignias; el canon lo cambia a «9 de 116».*

### 6.5.9 Editor y código legible

La mayoría de los retos no necesita un editor completo, así que hay cuatro modos:

| Modo | Retos | Tecnología |
|---|---|---|
| **Lectura** | ¿Qué imprime?, ¿compila?, elegir el tipo, plan del Jefe, explicaciones | `CodigoLeible.svelte` con `@lezer/rust`: la misma gramática que el editor, así el código se ve igual en todas partes; números de línea fuera del texto que se lee |
| **Huecos cortos** | Rellenar el hueco | `CodigoLeible` con `<input>` reales dentro del código, etiquetados («Hueco 2 de 3, línea 4»); en móvil, **fichas** que se tocan en vez de teclear |
| **Edición** | Arreglar el error, huecos largos | `EditorRust.svelte`: CodeMirror 6 cargado con `import()` diferido; diagnósticos subrayados; solo se editan las zonas marcadas |
| **Taller** | Caja del distrito en escritorio, encargos, taller libre | CodeMirror completo con diagnósticos reales de `rustc` mientras escribes (`--emit=metadata` tras 800 ms sin teclear) |

Detalles que importan a un hispanohablante principiante:

- **Teclado español.** `{ } [ ] | # \ ~` van con AltGr y las tildes con teclas muertas. En un
  editor del DOM lo resuelve el navegador; se prueba igualmente en S4 con teclados de España y
  Latinoamérica. Barra opcional de teclas de Rust (`{ }`, `&`, `&mut`, `::`, `->`, `=>`).
- **Columnas de los errores.** `rustc` cuenta columnas en caracteres y CodeMirror en unidades
  UTF-16; para el español coinciden. Por eso se prohíben en el código de los retos los caracteres
  fuera del plano básico de Unicode (los emoji). Nunca se usa `byte_start`.
- **Lo que se ve y lo que se evalúa.** Lo que se *ve* usa Lezer; lo que se *evalúa* usa el *lexer*
  real de `rustc`, dentro del núcleo (6.7.3).
- **Errores en dos idiomas.** El mensaje original en inglés (hay que aprender a leerlo) y su
  traducción en la ficha del Escribano. Las 10 primeras fichas del juego salen con el original
  desplegado y anotado (K61).

### 6.5.10 Arte, 3D y audio: lo que toca a la arquitectura

- **Blender es la fuente; el tiempo real es opcional.** Cada tipo de caja se renderiza con scripts
  `bpy` lanzados por `cargo xtask arte`. En la fase 1: la **capa frontal sin dial** (el dial va en
  SVG encima, nítido y girable a cualquier ángulo) y la **apertura en 24 fotogramas sueltos**, en
  noche y día, con la vista de color AgX. En la fase 2, si S6 lo avala, un `.glb` comprimido con
  `gltf-transform` y cargado con Threlte solo en la caja del distrito; las imágenes siguen como
  alternativa (equipos modestos, movimiento «Mínimas»).
- **Un único momento orquestado: la apertura.** 2,6 s en la caja del distrito y la cámara final,
  unos 0,8 s en las demás; se salta con clic, Espacio, Escape o cualquier tecla (K59). Los 24
  fotogramas se descodifican como `ImageBitmap` al entrar en la caja, para estar listos antes de
  1300 ms tras pulsar «Girar la manivela».
- **2D:** Inkscape para el plano (SVG con un enlace real por parada), insignias e iconos con
  `currentColor` y variables CSS.
- **Audio:** módulo propio sobre Web Audio (igual en navegador y WebView2): buses de música,
  ambiente, efectos e interfaz con `GainNode`, contexto creado tras el primer gesto, música en pausa
  con la pestaña oculta. **Opus en WebM con AAC de respaldo** y sonda real de compatibilidad.
- **Nombres con *hash*** (`<ámbito>_<recurso>_<modo>_<escala>[_<fot.>].<hash>`) para la caché
  inmutable; fondos del plan del Jefe a 1280 × 720 sin versión 2x (se ven desenfocados).

Estas son las desviaciones 1 a 9 de la sección de arte, medidas en el equipo y aceptadas por el
canon frente a la arquitectura (dial de 36 imágenes, 48 fotogramas en hojas, MP3, subtítulos en
`aria-live`) (K75).

![Render de la caja fuerte, modo noche](plan/arte/renders/caja-fuerte_heroe_noche_1600x1000.png)

*Render real de la caja fuerte en Blender (modo noche). La capa frontal sin dial pesa 19 KB en AVIF
a 2x y la apertura completa de 24 fotogramas, unos 493 KB a 2x (medidas del spike de arte).*

![Hoja de contactos de la apertura](plan/arte/pruebas/apertura_hoja_contactos.jpg)

### 6.5.11 «Ver cómo está hecho» y escalera de contribución

El usuario aprende Rust mientras se construye el juego. La arquitectura le abre la puerta por
peldaños:

| Peldaño | Qué toca | Qué necesita saber | Dónde lo aprende en el juego |
|---|---|---|---|
| 1 | Un reto nuevo en TOML | Nada de programación: VS Code valida el esquema y la CI le dice si una respuesta es falsa | Spike S5: escribe uno él mismo |
| 2 | Un plan del Jefe o una explicación | Markdown | Antes de empezar |
| 3 | Una condición de insignia nueva | `enum` con datos y `match` | Casino Oriente (parada 8) |
| 4 | Un tipo de reto nuevo en `nucleo::evaluar` | `struct`, `impl`, `Result`, pruebas | Correos y La Maqueta (11 y 14) |
| 5 | Una operación nueva del motor (`memoria`) | Módulos, *traits*, iteradores, pruebas con `insta` | Paradas finales |
| 6 | El taller (`taller`) | Procesos, límites | Después del temario |
| 7 | La interfaz | Svelte y TypeScript (otra disciplina) | Fuera del juego |

**«Ver cómo está hecho»** (ajuste del Juego, apagado por defecto) enseña tras cada respuesta la
función real del núcleo que la evaluó, marcada en el código con `// rayos-x: inicio` y
`// rayos-x: fin`, extraída por `xtask` y con enlace al archivo en GitHub. En la interfaz nunca se
llama «rayos X»: ese nombre es solo de la pista del Tuerto (K11).

[Detalle: diseño de alto nivel](plan/secciones/arquitectura-decision.md#4-diseño-de-alto-nivel)
y [guardado y eventos](plan/secciones/sistemas-de-juego.md#10-modelo-de-datos-del-guardado-y-eventos)

---

## 6.6 Formato del contenido

Todo el contenido vive en `contenido/`, se escribe en TOML y Markdown sin programar, y lo valida
`cargo xtask contenido`. El formato lo fija el motor de retos (K74) con los nombres del canon.

### 6.6.1 Jerarquía: distrito, cajas, ranuras y variantes

```text
Distrito 05-el-puerto («Parada 5: El Puerto»)
├─ plan.md ............................ el plan del Jefe (mini-lección de 5 a 8 minutos)
├─ Caja 1: hucha (4 ranuras)
│   ├─ Ranura: C05.1, N1 ............... variantes R05.56, R05.57  ← la rueda vuelve con OTRA variante
│   ├─ Ranura: C05.4, N1 ............... variantes R05.58, R05.59
│   └─ ...
├─ Cajas 2 y 3: cajas fuertes (5 ranuras cada una; 4 en las paradas 9, 13 y 14)
├─ Caja blindada (opcional, 6 ranuras; 12 distritos la tienen)
└─ Caja del distrito: J05 (escribir código, escritorio) + J05m (montaje, web)
```

| Nivel | Qué es | Quién lo ve |
|---|---|---|
| **Distrito** | Una parada de la Línea 1 (0 a 15) o el Banco Central. | El plano |
| **Caja** | Grupo de 4 a 6 ruedas que se abren seguidas: hucha, caja fuerte, caja blindada (K09) o caja del distrito. | «Caja fuerte 2. Rueda 3 de 5» |
| **Ranura** | Hueco de una caja con su concepto principal, su nivel (N1, N2, N3) y **al menos 2 variantes**. | Solo el contenido |
| **Variante** | Un reto completo: un archivo TOML. Tras un fallo, la rueda vuelve con otra variante, a ser posible de otro tipo. | La rueda |

Desde la parada 6, 1 o 2 ruedas de cada caja son **intercaladas**: el núcleo las toma de llaves de
paradas anteriores, con etiqueta de origen («Del Puerto»). Por eso 555 retos alcanzan para 298
ranuras (canon d.1). El Archivo Municipal tiene dos **salas** (`p06a` «Ventanillas de consulta» y
`p06b` «Sala de recortes»), cada una con sus tres cajas, y un solo pestillo (K10, K21).

**Árbol de carpetas:**

```text
contenido/
├─ distritos/
│  └─ 05-el-puerto/
│     ├─ distrito.toml              # metadatos, cajas con sus ranuras y variantes, caja del distrito
│     ├─ plan.md                    # el plan del Jefe (Markdown con directivas, 6.6.5)
│     ├─ retos/R05.51-cuantas-veces-se-vacia.toml
│     ├─ guiones/G05-mover-string.toml
│     ├─ plantillas/P05.1-cuantas-letras.toml
│     └─ caja-distrito/J05-el-contrabando-del-muelle.toml
├─ conceptos.toml                   # las 148 llaves (C00.1 a C16.10)
├─ malentendidos.toml               # ideas equivocadas documentadas (unas 300)
├─ glosario.toml                    # términos con su metáfora y su definición (unos 120)
├─ libro.toml                       # sección del Libro → URL en español y en inglés
├─ logros.toml                      # las 118 insignias (formato de sistemas §6.11)
├─ errores-rustc.toml               # fichas del Escribano (unas 47)
├─ instantaneas/05-el-puerto/R05.51.json   # GENERADO y versionado (6.8.6)
└─ esquema/reto.schema.json ...            # GENERADO
```

Reglas: el nombre de cada archivo empieza por su `id` seguido de un *slug* sin tildes (el *slug*
puede cambiar; el `id`, no); UTF-8 sin BOM y finales de línea LF; `instantaneas/` se versiona a
propósito, porque su *diff* es exactamente lo que hay que revisar al cambiar de versión de Rust.

### 6.6.2 Identificadores

| Entidad | Formato | Ejemplo | Estabilidad |
|---|---|---|---|
| Distrito | `^\d{2}-[a-z0-9-]+$` | `05-el-puerto` | Estable desde que se publica: la partida guarda progreso por distrito |
| Concepto (llave) | `^C\d{2}\.\d{1,2}$` | `C05.4` | Del temario; nunca se reutiliza un número retirado |
| Reto | `^R\d{2}\.\d{1,3}[a-z]?$` | `R05.1`, `R06.1b` | **Inmutable.** Si un reto cambia de significado, se retira y se crea otro con número nuevo |
| Caja del distrito | `^J\d{2}m?$` | `J05` (escribir), `J05m` (su montaje web) | Inmutable |
| Fase del Banco Central | `^PF[1-6]$` | `PF3` | Inmutable |
| Guion | `^G\d{2}-[a-z0-9-]+$` | `G05-mover-string` | Estable |
| Plantilla | `^P\d{2}\.\d{1,3}$` | `P11.1`; variantes `P11.1~1`, `P11.1~2` | Estable |
| Malentendido, término | `^[a-z0-9]+(-[a-z0-9]+)*$` | `mover-borra-datos` | Estable: el Cuaderno los cita |
| Insignia (logro) | `^[a-z0-9]+(_[a-z0-9]+)*$` | `una_llave_un_dueno` | Estable: la partida las guarda |

Los identificadores de concepto y de reto **siguen el capítulo del temario, no el número de
parada**: el capítulo 9 es la parada 8, así que el Casino tiene retos `R09.x`. Los ejemplos de este
capítulo usan números desde el 51 para no chocar con los retos que el temario ya tiene escritos.

### 6.6.3 Convenciones de campo y límites del código

| Tipo de campo | Qué es | Validación común |
|---|---|---|
| `TextoCorto` | Una línea sin Markdown | Sin saltos de línea; longitud máxima indicada |
| `TextoEnLinea` | Markdown en línea: `*cursiva*`, `**negrita**`, `` `código` ``, `[[término]]` | Sin bloques, sin enlaces externos, sin HTML |
| `TextoLargo` | Markdown con párrafos y listas cortas | Sin títulos, HTML ni imágenes |
| `Codigo` | Programa Rust entre `'''` (cadena literal de TOML: no se escapa nada) | Ver la tabla siguiente |
| `Linea` | Número de línea del código, desde 1 | No puede ser una línea vacía |
| `Salida` | Texto que imprime un programa, entre `'''` | Ver 6.7.2 |

TOML elimina el salto de línea que va justo detrás de `'''`, así que la primera línea del programa
es la línea 1, igual que en `rustc`.

| Regla del código | Valor | Por qué |
|---|---|---|
| Columnas por línea | Aviso desde 60; error desde 72 (canon d.17) | Ventanilla de 60 caracteres; las firmas de las cajas del distrito llegan a 64 |
| Líneas | 8, 15, 25 o 35 según el capítulo; 60 en las cajas del distrito | Carga cognitiva del temario |
| Identificadores | ASCII y `snake_case`, sin tildes ni eñes | Lo que un principiante encontrará en cualquier proyecto |
| Tabuladores y emoji | Prohibidos | Columnas exactas en CodeMirror |
| Formato | `rustfmt` con `max_width = 72`, edición 2024 | Salvo `rustfmt = false` con motivo (un reto sobre el punto y coma que falta) |
| Lo que ves es lo que compila | El código visible es el programa completo que se verifica; no hay líneas ocultas | Las líneas de los errores coinciden y el jugador puede copiar el programa y obtener lo mismo |
| Marcadores | `@@id@@` hueco vacío; `@@id:texto inicial@@` zona editable | `@@` nunca es Rust válido; una sola sintaxis para huecos, brazos y zonas |

### 6.6.4 `distrito.toml`

| Campo | Obligatorio | Validación |
|---|---|---|
| `id`, `parada` (0 a 16; 16 = Banco Central), `nombre` | Sí | `id` igual al nombre de la carpeta; `nombre` el del canon (c.1) |
| `capitulos_libro`, `capitulos_temario`, `conceptos` | Sí | Están todos los conceptos de esos capítulos, sin faltar ninguno |
| `etapa_relacionada` | No | Existe `examples/<etapa>.rs` |
| `plan` | Sí | Existe y pasa la validación de 6.6.5 |
| `desbloqueo = { tras = [...] }` | Sí | Sin ciclos; refleja las dos ramas del canon (c.4) |
| `pestillo` | Sí, salvo el Banco | Texto grabado en el pestillo que retira (≤ 28 caracteres) |
| `insignia` | Sí | El identificador de la insignia de terminar el distrito |
| `[[cajas]]` | Sí | 3 de clase `obligatoria` (3 por sala en el Archivo) y como mucho 1 `blindada` |
| `[caja_del_distrito]` | Sí | `reto` de tipo `escribir` y `montaje` de tipo `montaje`, sobre el mismo programa |

Cada caja lleva `id` (aparece en la ruta), `nombre` (título de frase, no «Caja 1»), `aspecto`
(`hucha`, `caja_fuerte` o `caja_blindada`: fija el arte de la cerradura), `clase`, `sala` (solo en
el Archivo: `p06a` o `p06b`), `intercaladas` (0 a 2) y `ranuras` (4 a 6; la blindada, 6). Cada
ranura: `concepto`, `nivel` y `variantes` (al menos 2). La validación comprueba que cada variante
tiene ese concepto como principal y ese nivel, que un reto aparece en una sola ranura de todo el
juego, que no todas las variantes de una ranura son del mismo tipo (aviso) y que el reparto de
niveles se parece a la curva del canon (d.2: hucha N1 60 % y N2 40 %; caja fuerte 2, N1 20 %, N2
60 %, N3 20 %...).

```toml
# contenido/distritos/05-el-puerto/distrito.toml
id = "05-el-puerto"
parada = 5
nombre = "El Puerto"
capitulos_libro = ["4.1"]
capitulos_temario = [5]
conceptos = ["C05.1", "C05.2", "C05.3", "C05.4", "C05.5", "C05.6", "C05.7", "C05.8", "C05.9"]
etapa_relacionada = "etapa07_struct_caja"
plan = "plan.md"
desbloqueo = { tras = ["04-cocheras-del-tranvia"] }
pestillo = "Una llave, un dueño"
insignia = "una_llave_un_dueno"

[[cajas]]
id = "consigna"
nombre = "La consigna del muelle"
aspecto = "hucha"
clase = "obligatoria"
ranuras = [
    { concepto = "C05.1", nivel = "N1", variantes = ["R05.56", "R05.57"] },
    { concepto = "C05.4", nivel = "N1", variantes = ["R05.58", "R05.59"] },
    { concepto = "C05.8", nivel = "N2", variantes = ["R05.51", "R05.60"] },
    { concepto = "C05.7", nivel = "N2", variantes = ["R05.53", "R05.61"] },
]

[[cajas]]
id = "aduana"
nombre = "La aduana del muelle"
aspecto = "caja_fuerte"
clase = "obligatoria"
ranuras = [
    { concepto = "C05.6", nivel = "N1", variantes = ["R05.62", "R05.63"] },
    { concepto = "C05.4", nivel = "N2", variantes = ["R05.64", "R05.65"] },
    { concepto = "C05.5", nivel = "N2", variantes = ["R05.66", "R05.67"] },
    { concepto = "C05.9", nivel = "N2", variantes = ["R05.68", "R05.69"] },
    { concepto = "C05.5", nivel = "N3", variantes = ["R05.52", "R05.70"] },
]

# ... la tercera caja obligatoria y la caja blindada, igual

[caja_del_distrito]
reto = "J05"
montaje = "J05m"
```

### 6.6.5 Catálogos y plan del Jefe

Los catálogos se escriben una vez y los retos los citan por identificador.

```toml
# conceptos.toml: una llave del llavero
[[concepto]]
id = "C05.4"
nombre = "Mover al asignar (`let b = a;`)"
distrito = "05-el-puerto"
libro = "4.1"
llave = "Entregar la llave"
glosario = ["mover", "ownership"]
prerrequisitos = ["C05.3"]

# malentendidos.toml: cada opción incorrecta de cada reto apunta a uno
[[malentendido]]
id = "mover-borra-datos"
concepto = "C05.4"
descripcion = "Cree que mover un `String` borra o copia las letras de la consigna."
cuaderno = "Mover solo cambia quién tiene la llave: las letras no se tocan."
contraste = ["R05.1", "R05.2"]          # par que se programa si el malentendido se repite

# glosario.toml: lo que abre la etiqueta de equipaje de [[mover]]
[[termino]]
id = "mover"
termino = "mover"
original = "move"                       # se oculta si «Mostrar términos en inglés» está apagado
metafora = "entregar la llave"
definicion = "Pasar la propiedad de un valor a otra variable."
libro = "4.1"
distrito = "05-el-puerto"

# libro.toml: las URL del Libro se escriben en un solo sitio
[[seccion]]
id = "4.1"
titulo = "¿Qué es el ownership?"
es = "https://book.rustlang-es.org/ch04-01-what-is-ownership.html"
en = "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html"
```

Las insignias usan el formato de sistemas (§6.11: `logros.toml` con un `enum Condicion` alimentado
por los hechos del núcleo). El contenido solo aporta lo que filtran: etiquetas de los retos (por
ejemplo `palanca`), tipos de reto, guiones completos y fichas leídas. La CI comprueba que cada
etiqueta que filtra una insignia existe en algún reto publicado y que cada insignia de la web se
puede conseguir sin el taller.

**El plan del Jefe** es Markdown con una cabecera TOML entre dos líneas `+++` (`titulo`,
`personaje = "jefe"`, `libro`, `minutos` de 3 a 10). `xtask` lo convierte en un **árbol tipado**,
no en HTML suelto, y la interfaz pinta cada nodo con su componente:

| Directiva | Qué pinta | Reglas |
|---|---|---|
| `:::pantalla Título` | Empieza una pantalla («2 de 5») | Entre 4 y 8 pantallas; ≤ 120 palabras cada una |
| `:::dialogo jefe` ... `:::` | Bocadillo con retrato | `jefe`, `reme`, `tuerto`, `palanca`, `montero`, `escribano`; solo el Escribano habla de usted (la CI avisa) |
| `:::visual G05-mover-string paso=2` | Lámina con manivela incrustada | El guion existe |
| `:::pregunta R05.51` | Micro-pregunta | Reto N1 de la web; una cada 2 o 3 pantallas |
| `:::regla` ... `:::` | «La regla en una frase» | Obligatoria, una, ≤ 12 palabras |
| `:::escribano` ... `:::` | «Qué vigilará el Escribano» | Obligatoria, una |
| `:::simplificado` ... `:::` | Sello «Simplificado» con lo que se deja fuera | Obligatorio si el plan simplifica algo |
| `:::cuaderno` ... `:::` | Nota que se copia al Cuaderno | ≤ 40 palabras |
| `:::libro 4.1` | «Leer más en el Libro» | Existe en `libro.toml` |
| `:::ferro objetivo` | Ferro camina y señala ese elemento | Solo la primera vez que aparece una lámina de un tipo |
| `[[mover]]` o `[[mover\|entregar la llave]]` (en línea) | Etiqueta de equipaje con la definición | El término existe y ya apareció en esta parada o antes |

Los bloques de código del plan también se verifican, según la etiqueta que lleven tras las tres
comillas invertidas de apertura:

| Etiqueta del bloque | Qué comprueba la CI |
|---|---|
| `rust compila` | Programa completo que compila sin avisos |
| `rust salida`, seguido de un bloque `text` | Compila, se ejecuta y la salida es exactamente la del bloque `text` |
| `rust no-compila E0382@5` | No compila y los errores son exactamente esos (varios: `E0382@5 E0505@4`) |
| `rust panico` | Compila y entra en pánico al ejecutar |
| `rust fragmento` | Trozo sin `fn main`: la CI lo envuelve en `fn main() { ... }` y comprueba que compila |

Un bloque sin etiqueta es un error de validación.

### 6.6.6 La cabecera común de un reto

Todos los tipos comparten estos campos; lo propio de cada tipo va en una tabla con su nombre
(`[compila]`, `[hueco]`...). Así el autor ve en un sitio **qué afirma** el reto (`[verificacion]`)
y en otro **cómo se pregunta**.

| Campo | Obligatorio | Validación |
|---|---|---|
| `id`, `tipo`, `titulo` (3 a 48 caracteres, sin punto final) | Sí | Existe la tabla del tipo y ninguna otra |
| `nivel` | Sí | `N1` (reconocer), `N2` (aplicar), `N3` (analizar) o `J` (caja del distrito) |
| `conceptos` | Sí, 1 a 3 | El primero es el **principal**: el que mueve la llave en el repaso |
| `plataformas` | No (ambas) | `escribir` y `encargo` solo `escritorio` |
| `estado` | Sí | `borrador`, `revisado`, `publicado` o `retirado`; la web solo empaqueta `publicado` |
| `revision` | No (1) | Se sube si cambia algo que afecta a la respuesta |
| `personaje` | No (`jefe`) | `palanca` marca un «desastre del Palanca» |
| `etiquetas` | No | Para insignias y estadísticas |
| `enunciado` | Sí | ≤ 280 caracteres; termina en `?` o en `:` |
| `codigo` | Según el tipo | Programa completo; marcadores solo en los tipos que los usan |
| `guion` | No | El guion usa este mismo código, byte a byte |
| `libro` | Sí | Sección del Libro; ningún texto lleva una URL escrita a mano |
| `explicacion` | Sí | ≤ 900 caracteres; se muestra **siempre**; explica el porqué |
| `[verificacion]` | Sí, salvo los tipos que la heredan (6.6.8) | Lo que dirá `rustc` |
| `[[pistas]]` | Sí, exactamente 3 | Estetoscopio, rayos X y chuleta, en ese orden |
| `[porque]` | En los retos de elegir | Razones de la pregunta del porqué [propuesta: se fija en S5] |

**`[verificacion]`: lo que dirá `rustc`.** Es la afirmación central del reto; la CI la comprueba
compilando y ejecutando el programa.

| Campo | Obligatorio | Qué afirma |
|---|---|---|
| `resultado` | Sí | `compila`, `no_compila`, `panico`, `pruebas_pasan` o `pruebas_fallan` |
| `errores` | Si `no_compila` | **Conjunto exacto** de `{ codigo, linea }`: ni falta ni sobra ninguno. `codigo` es `E` y cuatro cifras, el nombre de un *lint* que deniega (`arithmetic_overflow`) o `sintaxis`; `linea` es la de la marca `^^^` principal |
| `avisos` | No (ninguno) | Conjunto exacto de avisos: un aviso no declarado sería una nota al margen del Escribano que nadie escribió |
| `salida` | Si `compila` o `panico` | Salida exacta tras normalizar (6.7.2) |
| `panico` | Si `panico` | `{ linea, mensaje }` del pánico |
| `entrada`, `argumentos` | No | Lo que recibe el programa |
| `determinista` | No (sí) | La CI lo ejecuta 3 veces y exige la misma salida |

**`[[pistas]]`: la escalera del Tuerto** (canon d.5). Tres peldaños escritos a mano para cada reto,
siempre en orden:

| Peldaño | `herramienta` | Qué da | Campos | Lo que no da nunca |
|---|---|---|---|---|
| 1 | `estetoscopio` | El concepto en juego y una pregunta guía | `texto` | La respuesta (la CI busca la respuesta canónica en el texto y falla si la encuentra) |
| 2 | `rayos_x` | Dónde mirar: resalta líneas y abre la lámina justo antes de la línea conflictiva | `texto`, `lineas`, `paso_guion` | Eliminar opciones |
| 3 | `chuleta` | Un ejemplo **parecido, no igual**, resuelto y comentado | `texto`, `codigo` y `salida` | El remate de este reto; eliminar opciones |

La sección del motor permitía que la chuleta descartara opciones (`descarta`) y tuviera un remate:
el canon lo prohíbe (K31, K32), así que ese campo **no existe**. La CI compara las fichas del código
de la chuleta con las del reto y falla si coinciden en más de un 80 %. El silenciador no es una
pista de texto: lo gestiona la mecánica (canon d.5).

**Respuesta a cada error.** Cada opción, ficha, combinación o salida incorrecta conocida lleva
`malentendido` y `feedback` (≤ 280 caracteres): el bloque «por qué tentaba tu opción», que empieza
reconociendo la lógica de quien la eligió («Tiene sentido: con números funcionaría así») y termina
con la regla. Las correctas pueden llevar `refuerzo`; las válidas pero no ideales, `nota` (cuentan
como acierto y la nota explica qué sería mejor).

### 6.6.7 Los 14 tipos de reto y el montaje

| Temario | `tipo` | Web | Escritorio | Marcadores | De dónde sale la respuesta correcta |
|---|---|---|---|---|---|
| T01 | `opcion_multiple` | Sí | Sí | No | La opción marcada `correcta` |
| T02 | `predecir_salida` | Sí | Sí | No | `verificacion.salida`, la real |
| T03 | `compila` | Sí | Sí | No | `verificacion.resultado` y `errores`, los reales |
| T04 | `hueco` | Sí | Sí | `@@id@@` | Lista de aceptadas, cada una compilada |
| T05 | `ordenar` | Sí | Sí | No | El orden del código y los grupos libres, todos compilados |
| T06 | `arreglar` | Sí | Sí | `@@id:texto@@` | Arreglos aceptados (compilados) o compilación real en escritorio |
| T07 | `elegir_tipo` | Sí | Sí | Se genera | Clasificación de cada tipo por fila, toda compilada |
| T08 | `encontrar_bug` | Sí | Sí | No | Líneas culpables y arreglos, compilados y ejecutados |
| T09 | `completar_match` | Sí | Sí | `@@id@@` | Tabla de resultados de toda la paleta, compilada |
| T10 | `traza` | Sí | Sí | No | El guion citado |
| T11 | `leer_ficha` (K19) | Sí | Sí | No | La instantánea del reto citado |
| T12 | `senalar` | Sí | Sí | No | El guion citado o líneas declaradas |
| T13 | `escribir` | No | Sí | No | Pruebas ocultas en el taller |
| T14 | `encargo` | No | Sí | No | Compilación de una etapa de `examples/` |
| Caja del distrito en la web | `montaje` | Sí | Sí | No | Los retos que encadena |

**Respuestas precalculadas.** Toda respuesta cerrada (opciones, fichas, órdenes, combinaciones de
paleta) se compila en CI y su resultado se guarda en el JSON. En la web, el núcleo solo busca en esa
tabla: la web no compila nada y aun así cada veredicto es el de `rustc`.

### 6.6.8 Un ejemplo completo de cada tipo

Todos los programas de estos ejemplos se compilaron y ejecutaron con `rustc 1.100.0`, edición
2024, como `src/main.rs` de un *crate* llamado `golpe`, y dan exactamente lo que declaran
[verificado]. Cada ejemplo lleva todos los campos obligatorios de su tipo; los comentarios `#`
explican campos y no hacen falta en los archivos reales. Las pistas de una sola línea pueden
escribirse como lista en línea (`pistas = [...]`, antes de la primera tabla) o como tablas
`[[pistas]]`: para TOML es lo mismo. Las versiones largas, con más opciones y más respuestas
conocidas, están en el anexo del motor.

#### T01. Opción múltiple

Reconocer un concepto con código delante. Cada distractor es un malentendido real y las opciones
tienen longitudes parecidas para que no se acierte por descarte.

```toml
# contenido/distritos/05-el-puerto/retos/R05.51-cuantas-veces-se-vacia.toml
id = "R05.51"
tipo = "opcion_multiple"
titulo = "¿Cuántas veces se vacía la taquilla?"
nivel = "N2"
conceptos = ["C05.8", "C05.4"]
estado = "revisado"
enunciado = "Al terminar `main`, ¿cuántas veces se libera la memoria de las letras «lingotes»?"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{maleta}");
}
'''
libro = "4.1"
explicacion = """
La taquilla tiene **una sola llave**. En la línea 3 pasa de `botin` a `maleta` ([[mover]]). Al
llegar a la `}`, Rust vacía las taquillas de quien **todavía tiene llave**: una sola liberación,
en un punto exacto que decide el compilador.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "Esto va de **quién tiene la llave** cuando se cierra la `}`." },
    { herramienta = "rayos_x", texto = "Mira la línea 3: después de ella, ¿quién guarda la llave?", lineas = [3, 5] },
    { herramienta = "chuleta", texto = "Parecido: tras `let copia = plano.clone();` hay dos taquillas con dos llaves, y en la `}` se vacía cada una una vez." },
]

[verificacion]
resultado = "compila"
salida = '''
lingotes
'''

[opcion_multiple]
varias = false                 # true: casillas; solo puntúa si se marcan todas las correctas

[[opcion_multiple.opciones]]
texto = "Una vez, al cerrar la `}` de la línea 5"
correcta = true
refuerzo = "Eso es: una llave, un dueño, una sola liberación."

[[opcion_multiple.opciones]]
texto = "Dos veces: una por `botin` y otra por `maleta`"
malentendido = "doble-liberacion"
feedback = "Tiene lógica si cada variable vaciara «su» taquilla. Pero solo hay una taquilla y una llave: `botin` la entregó en la línea 3."

[[opcion_multiple.opciones]]
texto = "Una vez, en la línea 3, al mover la llave"
malentendido = "mover-borra-datos"
feedback = "Mover no vacía nada: solo cambia quién tiene la llave. Las letras siguen ahí y `maleta` las imprime."

[[opcion_multiple.opciones]]
texto = "Ninguna: se recoge cuando termina el programa"
malentendido = "liberacion-diferida"
feedback = "Otros lenguajes tienen un recolector que pasa cuando le parece. En Rust la liberación tiene sitio fijo: la `}` del dueño."

[porque]                       # la pregunta del porqué tras acertar (canon d.4) [propuesta]
razones = [
    { texto = "Solo vacía su taquilla quien conserva la llave al cerrar la `}`", correcta = true },
    { texto = "`println!` vacía la taquilla después de imprimir", malentendido = "imprimir-consume" },
    { texto = "Rust vacía las taquillas en orden alfabético", malentendido = "orden-de-liberacion-inventado" },
]
```

#### T02. Predecir la salida

Leer código como lo ejecuta el ordenador. En N1 se elige entre candidatas (`modo = "elegir"`); en
N2 y N3 se escribe. Las salidas equivocadas típicas llevan su propio `feedback`. Este ejemplo usa
la forma `[[pistas]]`, necesaria cuando la chuleta trae código (la CI lo compila y comprueba su
salida como cualquier otro).

```toml
# contenido/distritos/01-barrio-de-los-casilleros/retos/R01.51-la-etiqueta-repetida.toml
id = "R01.51"
tipo = "predecir_salida"
titulo = "La etiqueta repetida"
nivel = "N2"
conceptos = ["C01.6", "C01.7"]
estado = "revisado"
enunciado = "Escribe exactamente lo que aparece en la pantalla:"
codigo = '''
fn main() {
    let botin = 5;
    {
        let botin = botin * 2;
        println!("Dentro: {botin}");
    }
    println!("Fuera: {botin}");
}
'''
libro = "3.1"
explicacion = """
La línea 4 pone **la misma etiqueta en un casillero nuevo** ([[sombreado]]): dentro del bloque,
`botin` vale 10. Al cerrar la `}`, ese casillero desaparece y vuelve a verse el de fuera, con 5.
"""

[verificacion]
resultado = "compila"
salida = '''
Dentro: 10
Fuera: 5
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "¿La línea 4 cambia un casillero que ya existe o crea uno nuevo?"

[[pistas]]
herramienta = "rayos_x"
texto = "Fíjate en dónde empieza y dónde termina el bloque de las líneas 3 a 6."
lineas = [3, 6]

[[pistas]]
herramienta = "chuleta"
texto = "Un caso parecido, ya resuelto:"
codigo = '''
fn main() {
    let precio = 3;
    {
        let precio = precio + 1;
        println!("{precio}");
    }
    println!("{precio}");
}
'''
salida = '''
4
3
'''

[predecir_salida]
modo = "escribir"

[[predecir_salida.conocidas]]
salida = '''
Dentro: 10
Fuera: 10
'''
malentendido = "sombreado-modifica-original"
feedback = "Tiene sentido si `let botin = ...` cambiara el casillero de fuera. Pero `let` siempre crea uno nuevo, que desaparece en la `}`."
```

#### T03. ¿Compila?

«Ser el Escribano». Siempre en dos pasos: «Compila» o «No compila» y, después, el motivo (si no
compila) o la salida (si compila). En N3 se toca además la línea de la marca `^^^`.

```toml
# contenido/distritos/06-archivo-municipal/retos/R06.51-dos-pases-de-obra.toml
id = "R06.51"
tipo = "compila"
titulo = "Dos pases de obra sobre el mismo plano"
nivel = "N2"
conceptos = ["C06.3", "C06.2"]
estado = "revisado"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
    let mut plano = String::from("planta baja");
    let pase_a = &mut plano;
    let pase_b = &mut plano;
    pase_a.push_str(", ala norte");
    pase_b.push_str(", ala sur");
    println!("{plano}");
}
'''
libro = "4.2"
explicacion = """
Solo puede haber **un pase de obra** (`&mut`) vivo a la vez. `pase_a` nace en la línea 3 y se usa
por última vez en la 5; `pase_b` nace en la 4, cuando `pase_a` sigue vivo: artículo E0499.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "Esto va de **pases de obra**. ¿Cuántos puede haber vivos a la vez?" },
    { herramienta = "rayos_x", texto = "Sigue a `pase_a`: ¿cuándo se usa por última vez? ¿Nace `pase_b` antes o después?", lineas = [3, 4, 5] },
    { herramienta = "chuleta", texto = "Parecido y sí compila: si `primero.push(3);` va antes de `let segundo = &mut caja;`, el primer pase ya terminó." },
]

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0499", linea = 4 }]

[compila]
pide_linea = false

[[compila.motivos]]
texto = "Hay dos pases de obra vivos a la vez sobre `plano`"
correcto = true

[[compila.motivos]]
texto = "Un `String` no se puede modificar después de crearlo"
malentendido = "string-inmutable"
feedback = "Un `String` sí puede crecer si su dueña es `mut`, como aquí. El problema no es cambiarlo, sino quién lo cambia y cuándo."

[[compila.motivos]]
texto = "Faltan `mut` en `pase_a` y en `pase_b`"
malentendido = "mut-en-la-variable-del-pase"
feedback = "El permiso de obra ya está en `&mut`. `pase_a` no necesita `mut` porque nunca se le asigna otro pase."

[[compila.salidas]]            # lo que se ofrece a quien dice «Compila»: aquí todas son incorrectas
salida = '''
planta baja, ala norte, ala sur
'''
malentendido = "obras-seguidas-no-chocan"
feedback = "Las dos escrituras van una detrás de otra, pero cuenta cuándo **nace** cada pase y cuándo se usa por última vez: se solapan."

[[compila.salidas]]
salida = '''
planta baja, ala sur
'''
malentendido = "segundo-pase-pisa"
feedback = "El segundo pase no borra lo del primero. Y de todas formas el Escribano no deja llegar a ejecutar: no compila."
```

#### T04. Rellenar el hueco

Producir la pieza justa. La primera aceptada es la **canónica**: con ella se compila el código para
`[verificacion]`. Las incorrectas conocidas declaran el error real que dan.

```toml
# contenido/distritos/03-calle-de-los-oficios/retos/R03.51-el-triple-sin-punto-y-coma.toml
id = "R03.51"
tipo = "hueco"
titulo = "El triple sin punto y coma"
nivel = "N2"
conceptos = ["C03.5", "C03.3"]
estado = "revisado"
enunciado = "Completa el cuerpo de `triple` para que el programa imprima `42`:"
codigo = '''
fn triple(n: u32) -> u32 {
    @@cuerpo@@
}

fn main() {
    println!("{}", triple(14));
}
'''
libro = "3.3"
explicacion = """
Lo último de una función, **sin `;`**, es lo que sale por el mostrador. `n * 3` es una expresión
que vale 42; con `;` pasa a ser una sentencia que no entrega nada (`()`), y la firma promete un `u32`.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "En el hueco va una **expresión** que valga el triple de `n`. ¿Lleva `;`?" },
    { herramienta = "rayos_x", texto = "La línea 1 promete devolver un `u32`: la línea 2 tiene que ser ese número.", lineas = [1, 2] },
    { herramienta = "chuleta", texto = "Para el doble sería `n * 2`, sin punto y coma." },
]

[verificacion]
resultado = "compila"
salida = '''
42
'''

[hueco]
modo = "escribir"              # "fichas" en N1 y en móvil si el jugador lo elige

[[hueco.huecos]]
id = "cuerpo"
aceptadas = [
    { texto = "n * 3" },
    { texto = "3 * n" },
    { texto = "return n * 3;", nota = "Funciona, pero en Rust lo habitual es dejar la expresión final sin `return` y sin `;`." },
]

[[hueco.huecos.incorrectas]]
texto = "n * 3;"
malentendido = "punto-y-coma-devuelve"
feedback = "Tiene sentido: casi todas las líneas acaban en `;`. Pero el `;` convierte la expresión en una sentencia que no entrega nada."
resultado = "no_compila"
errores = [{ codigo = "E0308", linea = 1 }]
```

La marca principal de ese error está en la **línea 1** (la promesa de la firma), no en la 2, donde
está el `;` [verificado]. Por eso los errores se declaran con la línea que da `rustc`. Para huecos
que deben ir de acuerdo (una firma y su llamada) existe `enlazados = true` con
`[[hueco.soluciones]]` y `[[hueco.combinaciones_incorrectas]]`.

#### T05. Ordenar líneas

La secuencia: qué va antes de qué. El programa correcto es `codigo`; cada línea no vacía es una
ficha salvo las `fijas`; los grupos `libres` son líneas consecutivas cuyo orden da igual. Las
trampas son líneas casi correctas que la CI coloca en su sitio para comprobar que de verdad fallan.

```toml
# contenido/distritos/04-cocheras-del-tranvia/retos/R04.51-la-cuenta-atras.toml
id = "R04.51"
tipo = "ordenar"
titulo = "La cuenta atrás de la Línea 1"
nivel = "N2"
conceptos = ["C04.5", "C01.4"]
estado = "revisado"
enunciado = "Ordena las líneas para que el tranvía anuncie 3, 2 y 1, y después el final de línea. Sobran dos."
codigo = '''
fn main() {
    let linea = "Línea 1";
    let mut paradas = 3;
    while paradas > 0 {
        println!("{linea}: quedan {paradas}");
        paradas -= 1;
    }
    println!("{linea}: fin");
}
'''
libro = "3.5"
explicacion = """
El `while` repite mientras la condición sea verdad. Dentro, primero se anuncia y después se
descuenta: al revés, diría 2, 1 y 0. Las dos primeras líneas no dependen una de otra.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "¿Qué tiene que existir antes de que el bucle pregunte por `paradas`?" },
    { herramienta = "rayos_x", texto = "Dentro del bucle hay dos líneas: ¿se anuncia antes o después de descontar?", lineas = [5, 6] },
    { herramienta = "chuleta", texto = "Un contador parecido: `let mut vuelta = 1;`, después `while vuelta <= 2 {`, se imprime y por último `vuelta += 1;`." },
]

[verificacion]
resultado = "compila"
salida = '''
Línea 1: quedan 3
Línea 1: quedan 2
Línea 1: quedan 1
Línea 1: fin
'''

[ordenar]
fijas = [1, 9]
libres = [[2, 3]]

[[ordenar.trampas]]
texto = "let paradas = 3;"
sustituye = 3
malentendido = "cambiar-sin-mut"
feedback = "`paradas` cambia en cada vuelta, así que su casillero necesita tapa: `let mut`."
resultado = "no_compila"
errores = [{ codigo = "E0384", linea = 6 }]

[[ordenar.trampas]]
texto = "while paradas >= 0 {"
sustituye = 4
malentendido = "condicion-incluye-el-limite"
feedback = "Con `>=` el bucle también entra cuando quedan 0 y el tranvía anunciaría «quedan 0»."
resultado = "compila"
salida = '''
Línea 1: quedan 3
Línea 1: quedan 2
Línea 1: quedan 1
Línea 1: quedan 0
Línea 1: fin
'''
```

#### T06. Arreglar el error

Leer la ficha del Escribano y actuar. En la web solo se edita dentro de las zonas marcadas, para que
la validación sea fiable; en escritorio, con `edicion_libre_escritorio = true`, se puede editar
todo y se juzga compilando. `[verificacion]` describe el programa **con el contenido inicial**, el
que no compila. Tras acertar, el panel enseña los otros arreglos válidos y cuándo conviene cada uno.

```toml
# contenido/distritos/05-el-puerto/retos/R05.52-guardar-sin-perder-el-botin.toml
id = "R05.52"
tipo = "arreglar"
titulo = "Guardar sin perder el botín"
nivel = "N3"
conceptos = ["C05.5", "C06.7"]
estado = "revisado"
enunciado = "El Escribano no deja compilar. Cambia solo las zonas marcadas para que `main` pueda seguir usando `botin`:"
codigo = '''
fn guardar(maletin: @@firma:String@@) {
    println!("Guardado: {maletin}");
}

fn main() {
    let botin = String::from("lingotes");
    guardar(@@llamada:botin@@);
    println!("Sigo teniendo: {botin}");
}
'''
libro = "4.1"
explicacion = """
`guardar` pide un `String`: al llamarla, `botin` **entrega su llave** y en la línea 8 ya no puede
abrir la taquilla (E0382). Si `guardar` solo mira, que pida un pase de visita y que la llamada lo
entregue con `&botin`. Un `.clone()` también compila, pero gasta una taquilla nueva.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "La línea 7 **entrega** algo. ¿Necesita `guardar` quedarse con la llave o le basta con mirar?" },
    { herramienta = "rayos_x", texto = "La ficha marca la línea 7 («value moved here») y la 8. Abre la lámina en la entrega.", lineas = [7, 8] },
    { herramienta = "chuleta", texto = "Parecido: `fn medir(texto: &str) -> usize` se llama con `medir(&carta)` y `carta` sigue siendo dueña." },
]

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 8 }]

[arreglar]
modo = "editar"                # "elegir" en N2, con [[arreglar.propuestas]]
salida_esperada = '''
Guardado: lingotes
Sigo teniendo: lingotes
'''

[[arreglar.arreglos]]
zonas = { firma = "&str", llamada = "&botin" }
recomendado = true
nota = "La firma más útil: acepta un `String` prestado y también un texto literal."

[[arreglar.arreglos]]
zonas = { firma = "String", llamada = "botin.clone()" }
nota = "Compila, pero encarga un duplicado de las letras solo para mirarlas. Funciona; cuesta más."

[[arreglar.incorrectos]]
zonas = { firma = "&String", llamada = "botin" }
malentendido = "basta-con-la-firma"
feedback = "La firma ya pide un pase, pero la llamada sigue entregando la llave. Falta el `&` en la línea 7."
resultado = "no_compila"
errores = [{ codigo = "E0308", linea = 7 }]
```

#### T07. Elegir el tipo

Decidir qué molde necesita cada dato. El código **lo genera el juego**: una línea
`let variable: [tipo] = valor;` por fila. Por eso no lleva `codigo` ni `[verificacion]`.

```toml
# contenido/distritos/02-mercado-de-pesos-y-medidas/retos/R02.51-el-tasador.toml
id = "R02.51"
tipo = "elegir_tipo"
titulo = "El tasador del mercado"
nivel = "N2"
conceptos = ["C02.1", "C02.5", "C02.6", "C02.4"]
estado = "revisado"
enunciado = "El tasador apunta cinco datos. Elige el molde más ajustado para cada uno:"
libro = "3.2"
explicacion = """
Cada tipo es un molde de tamaño fijo. Una edad cabe en un `u8` (0 a 255); un saldo negativo
necesita signo (`i32`); una letra es un `char`; sí o no, un `bool`; con decimales, un `f64`.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "Para cada dato: ¿puede ser negativo? ¿Lleva decimales? ¿Es una letra o un sí o no?" },
    { herramienta = "rayos_x", texto = "Mira los valores de ejemplo: `-1200` lleva signo y `12.5`, punto decimal." },
    { herramienta = "chuleta", texto = "Un número de puesto (de 1 a 40) iría en `u8`; una temperatura bajo cero, en `i32`." },
]

[elegir_tipo]
modo = "tabla"
opciones = ["u8", "i32", "u32", "f64", "char", "bool"]

[[elegir_tipo.filas]]
dato = "Edad del Jefe"
variable = "edad_del_jefe"
valor = "65"
mejor = "u8"
validos = ["i32", "u32"]       # compilan y son razonables: acierto con nota
nota_validos = "Vale, pero `u8` llega hasta 255: de sobra para una edad."
feedback_general = "Una edad es un número entero que nunca es negativo."

[[elegir_tipo.filas]]
dato = "Saldo de la cuenta (puede ser negativo)"
variable = "saldo"
valor = "-1200"
mejor = "i32"
feedback_general = "Los tipos que empiezan por `u` no tienen signo: no admiten negativos."

[[elegir_tipo.filas]]
dato = "Inicial del apodo"
variable = "inicial"
valor = "'G'"
mejor = "char"
feedback_general = "Una sola letra, entre comillas simples, es un `char`."

[[elegir_tipo.filas]]
dato = "¿La caja está abierta?"
variable = "caja_abierta"
valor = "false"
mejor = "bool"
feedback_general = "Las respuestas de sí o no son `bool`: `true` o `false`."

[[elegir_tipo.filas]]
dato = "Peso del lingote en kilos"
variable = "peso_en_kilos"
valor = "12.5"
mejor = "f64"
feedback_general = "Con decimales hace falta un tipo de coma flotante: `f64`."
```

La CI compila las 30 combinaciones (5 filas por 6 tipos): compilan exactamente las 7 clasificadas y
las 23 restantes no [verificado]. **Toda opción no clasificada tiene que no compilar**; si una
compila, la CI falla («`u16` compila con el valor 65: clasifícalo como válido o desaconsejado»). El
error real de cada imposible se guarda, porque a veces sorprende: `let saldo: char = -1200;` da
**dos** errores a la vez (E0600, que habla de `u8`, y E0308).

#### T08. Encontrar el *bug*

Depurar un programa que **compila** pero hace otra cosa. Dos pasos: tocar la línea culpable y
arreglarla.

```toml
# contenido/distritos/04-cocheras-del-tranvia/retos/R04.52-el-botin-que-no-cuadra.toml
id = "R04.52"
tipo = "encontrar_bug"
titulo = "El botín que no cuadra"
nivel = "N3"
conceptos = ["C04.6", "C02.8"]
estado = "revisado"
enunciado = "Debería imprimir `Total: 750`, pero imprime `Total: 650`. Toca la línea culpable y arréglala:"
codigo = '''
fn main() {
    let botines = [100, 250, 400];
    let mut total = 0;
    for i in 1..3 {
        total += botines[i];
    }
    println!("Total: {total}");
}
'''
libro = "3.5"
explicacion = """
Las posiciones de un array empiezan en **0**. `1..3` recorre 1 y 2 y se salta el primer botín.
Hace falta `0..3`, o mejor `0..botines.len()`, que no se rompe si mañana hay cuatro botines.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "Faltan exactamente 100. ¿Qué botín no se está sumando?" },
    { herramienta = "rayos_x", texto = "Apunta qué valores toma `i` en cada vuelta del bucle.", lineas = [4] },
    { herramienta = "chuleta", texto = "En un array de tres, las posiciones son 0, 1 y 2." },
]

[verificacion]
resultado = "compila"
salida = '''
Total: 650
'''

[encontrar_bug]
salida_esperada = '''
Total: 750
'''
lineas_culpables = [4]
modo_arreglo = "escribir"
arreglos = [
    { linea = 4, texto = "    for i in 0..3 {" },
    { linea = 4, texto = "    for i in 0..botines.len() {", nota = "El mejor: si el array cambia de tamaño, el bucle se adapta solo." },
]

[[encontrar_bug.arreglos_incorrectos]]
linea = 4
texto = "    for i in 1..=3 {"
malentendido = "posiciones-desde-uno"
feedback = "Tiene sentido si se cuenta desde 1, como las personas. Pero la posición 3 no existe: la inspectora te para al ejecutar."
resultado = "panico"
panico = { linea = 5, mensaje = "index out of bounds: the len is 3 but the index is 3" }

[[encontrar_bug.lineas_tentadoras]]
linea = 5
malentendido = "la-suma-esta-mal"
feedback = "La suma está bien escrita. El problema es **qué posiciones** recorre el bucle."
```

#### T09. Completar el `match`

Patrones y exhaustividad. Usa marcadores como un hueco, pero con una **paleta**: la CI compila
**cada combinación** de la paleta en los brazos vacíos y guarda el resultado, así el núcleo puede
enseñar el error real de cualquier combinación sin compilar en la web.

```toml
# contenido/distritos/08-casino-oriente/retos/R09.51-la-rampa-de-la-ficha-verde.toml
id = "R09.51"
tipo = "completar_match"
titulo = "La rampa de la ficha verde"
nivel = "N2"
conceptos = ["C09.3", "C09.4"]
estado = "revisado"
enunciado = "Falta una rampa en la mesa de la ruleta. Elige el patrón para que cada ficha caiga en su sitio:"
codigo = '''
enum Ficha {
    Roja,
    Negra,
    Verde(u32),
}

fn premio(ficha: Ficha) -> u32 {
    match ficha {
        Ficha::Roja => 2,
        Ficha::Negra => 2,
        @@verde@@ => cantidad,
    }
}

fn main() {
    let jugadas = [Ficha::Roja, Ficha::Verde(36), Ficha::Negra];
    for ficha in jugadas {
        println!("{}", premio(ficha));
    }
}
'''
libro = "6.2"
explicacion = """
`Ficha::Verde(cantidad)` deja caer por esa rampa **solo** las fichas verdes y saca el número de
dentro con el nombre `cantidad`, que es lo que usa el brazo. Un `match` necesita sitio para todas
las variantes.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "El brazo usa `cantidad`. ¿Qué patrón **crea** ese nombre?" },
    { herramienta = "rayos_x", texto = "Mira cómo se declara la variante (línea 4) y cómo se nombran las otras (9 y 10).", lineas = [4, 9, 10] },
    { herramienta = "chuleta", texto = "Para sacar el número de un `Option`, el patrón es `Some(n)`." },
]

[verificacion]
resultado = "compila"
salida = '''
2
36
2
'''

[completar_match]
modo = "paleta"
paleta = ["Ficha::Verde(cantidad)", "Ficha::Verde", "Verde(cantidad)", "_", "Ficha::Verde(_)"]
brazos = [{ id = "verde", aceptadas = ["Ficha::Verde(cantidad)"] }]

[[completar_match.fichas]]
texto = "Ficha::Verde"
malentendido = "variante-con-datos-sin-parentesis"
feedback = "`Verde` lleva un número dentro: su patrón necesita paréntesis, y sin `(cantidad)` el brazo no sabe qué es `cantidad`."

[[completar_match.fichas]]
texto = "_"
malentendido = "comodin-nombra-datos"
feedback = "El cajón de restos `_` recoge la ficha, pero no le pone nombre a nada: el brazo no puede usar `cantidad`."
```

Tabla que la CI guarda para este reto [verificado]: `Ficha::Verde(cantidad)` compila e imprime
`2`, `36` y `2`; `Ficha::Verde` da **dos** errores en la línea 11 (E0532 y E0425);
`Verde(cantidad)` da E0531 con un `help:` para importar la variante; `_` y `Ficha::Verde(_)` dan
E0425 (`cantidad` no existe).

#### T10. Traza

Rellenar una tabla con el estado de cada variable después de cada línea. **No lleva respuesta
escrita a mano**: la calcula el motor de memoria a partir del guion citado (G05-clonar, 6.9.11), así
que no puede mentir. Con `vocabulario = "propiedad"`, cada casilla es «—», «dueño», «movido»,
«pase de visita», «pase de obra» o «liberado». Acierto con el 90 % de las casillas.

```toml
# contenido/distritos/05-el-puerto/retos/R05.53-quien-tiene-cada-llave.toml
id = "R05.53"
tipo = "traza"
titulo = "¿Quién tiene cada llave?"
nivel = "N2"
conceptos = ["C05.7", "C05.8"]
estado = "revisado"
enunciado = "Rellena la tabla: ¿en qué estado está cada variable después de cada línea?"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let copia = botin.clone();
    println!("{botin} y {copia}");
}
'''
guion = "G05-clonar"           # la verificación y la respuesta se heredan del guion
libro = "4.1"
explicacion = """
`clone()` encarga una taquilla nueva con su propia llave: tras la línea 3 hay **dos dueños de dos
taquillas**. En la `}` se vacían en orden inverso: primero `copia`, después `botin`.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "¿`clone()` entrega la llave o encarga una nueva?" },
    { herramienta = "rayos_x", texto = "Abre la lámina en la línea 3 y cuenta las taquillas.", paso_guion = 3 },
    { herramienta = "chuleta", texto = "Tras un `clone()`, el original sigue siendo dueño de lo suyo y la copia, de lo suyo." },
]

[traza]
columnas = ["botin", "copia"]
lineas = [2, 3, 4, 5]
vocabulario = "propiedad"
```

#### T11. Leer la ficha del Escribano

Aprender a leer un error de `rustc` con calma. Las preguntas salen de un vocabulario fijo
(`codigo`, `linea_principal`, `linea_de_etiqueta`, `que_propone_help`) y **las respuestas se sacan
de la instantánea** del reto citado: el diagnóstico real de R05.52. Las opciones incorrectas se
generan con otras líneas y otros `help:` del mismo mensaje.

```toml
# contenido/distritos/05-el-puerto/retos/R05.54-la-ficha-del-maletin.toml
id = "R05.54"
tipo = "leer_ficha"
titulo = "La ficha del maletín"
nivel = "N1"
conceptos = ["C05.5"]
estado = "revisado"
enunciado = "Lee la ficha del Escribano de este programa y contesta a cada pregunta:"
libro = "4.1"
explicacion = """
La primera línea dice **qué pasó** (artículo E0382). La flecha `-->` dice **dónde**: línea 8. Las
marcas `---` cuentan la historia: en la 7 `botin` entrega la llave a `guardar`. El `help:` propone
`.clone()`: funciona, pero no siempre es lo mejor.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "Una ficha se lee de arriba abajo: primero el artículo, después la flecha." },
    { herramienta = "rayos_x", texto = "Busca la línea que empieza por `-->`: el número antes de los dos puntos es la línea." },
    { herramienta = "chuleta", texto = "En `--> src/main.rs:5:16`, la línea es la 5 y la columna, la 16." },
]

[leer_ficha]
de = "R05.52"                  # la instantánea de ese reto da las respuestas
preguntas = [
    { tipo = "codigo" },
    { tipo = "linea_principal" },
    { tipo = "linea_de_etiqueta", etiqueta = "value moved here" },
    { tipo = "que_propone_help" },
]
```

#### T12. Señalar

Tocar en el código el punto exacto donde pasa algo. Lo preferente es que la respuesta salga **de un
evento del guion** (dónde se mueve, se presta o se libera algo), no de líneas escritas a mano.

```toml
# contenido/distritos/05-el-puerto/retos/R05.55-donde-entrega-la-llave.toml
id = "R05.55"
tipo = "senalar"
titulo = "¿Dónde entrega la llave?"
nivel = "N1"
conceptos = ["C05.4"]
estado = "revisado"
enunciado = "Este programa no compila. Antes de leer la ficha, piensa como el Escribano:"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
'''
guion = "G05-mover-string"
libro = "4.1"
explicacion = """
En la línea 3, `let maleta = botin;` **entrega la llave**: un `String` no se fotocopia, se mueve.
Desde ahí `botin` tiene el gancho vacío, y por eso el Escribano para la línea 5.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "¿En qué línea deja `botin` de ser dueño de las letras?" },
    { herramienta = "rayos_x", texto = "Abre la lámina y avanza hasta que la llave cambie de casillero.", paso_guion = 3 },
    { herramienta = "chuleta", texto = "En `let b = a;` con un `String`, la llave pasa de `a` a `b` en esa misma línea." },
]

[senalar]
pregunta = "Toca la línea en la que `botin` entrega su llave."
de_guion = { evento = "mover", variable = "botin" }    # según el guion, la línea 3
```

#### T13. Escribir código real (solo escritorio)

Transferir lo aprendido a código propio. Es el tipo de las cajas del distrito. Se juzga en el
taller por **pruebas ocultas**, con al menos 2 visibles y 2 ocultas, y cada reto trae
**impostores**: soluciones erróneas que alguna prueba oculta tiene que cazar (la CI lo comprueba).
En los retos de escribir, la chuleta es pseudocódigo en español.

```toml
# contenido/distritos/06-archivo-municipal/caja-distrito/J06-el-pase-de-obra.toml
id = "J06"
tipo = "escribir"
titulo = "El pase de obra"
nivel = "J"
conceptos = ["C06.7", "C06.2", "C06.1"]
plataformas = ["escritorio"]
estado = "revisado"
enunciado = "Escribe las dos herramientas de la mochila. Ves algunas pruebas; el Escribano tiene más."
libro = "4.2"
explicacion = """
`anadir_herramienta` **cambia** la mochila: pide un pase de obra (`&mut String`).
`cuantas_herramientas` solo **mira**: le basta un pase de visita (`&String`).
"""
pistas = [
    { herramienta = "estetoscopio", texto = "¿Cuál de las dos funciones **cambia** la mochila y cuál solo la mira?" },
    { herramienta = "rayos_x", texto = "La prueba que falla dice qué esperaba y qué devolviste. Empieza por la mochila vacía." },
    { herramienta = "chuleta", texto = "En pseudocódigo: si la mochila no está vacía, añade una coma y un espacio; después, la herramienta." },
]

[verificacion]
resultado = "pruebas_pasan"

[escribir]
forma = "funciones"            # "programa": el jugador escribe main y se juzga por entrada y salida
firmas = [
    "fn anadir_herramienta(mochila: &mut String, herramienta: &str)",
    "fn cuantas_herramientas(mochila: &String) -> usize",
]
plantilla = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    todo!()
}

fn cuantas_herramientas(mochila: &String) -> usize {
    todo!()
}
'''
solucion = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    if !mochila.is_empty() {
        mochila.push_str(", ");
    }
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    if mochila.is_empty() {
        0
    } else {
        mochila.matches(", ").count() + 1
    }
}
'''
montaje = "J06m"

[[escribir.pruebas]]
nombre = "Una mochila vacía no tiene herramientas"
visible = true
codigo = '''
let mochila = String::new();
comparar(cuantas_herramientas(&mochila), 0);
'''

[[escribir.pruebas]]
nombre = "La primera herramienta va sin coma"
visible = true
codigo = '''
let mut mochila = String::new();
anadir_herramienta(&mut mochila, "ganzúa");
comparar(mochila.as_str(), "ganzúa");
comparar(cuantas_herramientas(&mochila), 1);
'''

[[escribir.pruebas]]
nombre = "Dos herramientas, separadas por coma y espacio"
visible = false
codigo = '''
let mut mochila = String::new();
anadir_herramienta(&mut mochila, "ganzúa");
anadir_herramienta(&mut mochila, "lupa");
comparar(mochila.as_str(), "ganzúa, lupa");
comparar(cuantas_herramientas(&mochila), 2);
'''

[[escribir.pruebas]]
nombre = "Una herramienta de dos palabras cuenta como una"
visible = false
codigo = '''
let mut mochila = String::new();
anadir_herramienta(&mut mochila, "ganzúa");
anadir_herramienta(&mut mochila, "llave inglesa");
anadir_herramienta(&mut mochila, "lupa");
comparar(cuantas_herramientas(&mochila), 3);
'''

[[escribir.impostores]]
nombre = "Cuenta palabras en vez de herramientas"
codigo = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    if !mochila.is_empty() {
        mochila.push_str(", ");
    }
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    mochila.split_whitespace().count()
}
'''
```

Con el arnés del taller (6.10.4), la solución pasa las 4 pruebas; el impostor pasa las tres
primeras y **solo lo caza la cuarta, que es oculta** (cuenta 4 en vez de 3); la plantilla entra en
pánico («not yet implemented») en todas [verificado en nativo]. Ese es el papel de los impostores:
demostrar que las pruebas ocultas no son decorativas.

#### T14. Encargo del taller (solo escritorio)

Trabajar sobre una copia de una etapa de `examples/`. La validación puede ser `sabotaje` (provocar
un error concreto), `salida_contiene`, `pruebas` o `manual`. Su alcance depende del spike S10 y de
la decisión U12.

```toml
# contenido/distritos/01-barrio-de-los-casilleros/retos/R01.52-rompe-la-cerradura.toml
id = "R01.52"
tipo = "encargo"
titulo = "Rompe la cerradura a propósito"
nivel = "N2"
conceptos = ["C01.4"]
plataformas = ["escritorio"]
estado = "revisado"
enunciado = "En la etapa 01, quita el `mut` de `let mut dinero` y compila. Consigue que el Escribano te dé el artículo E0384."
libro = "3.1"
explicacion = "Sin `mut`, el casillero queda lacrado: cada línea que intenta cambiar `dinero` es un E0384."
pistas = [
    { herramienta = "estetoscopio", texto = "Busca la línea donde nace `dinero` en `examples/etapa01_hola.rs`." },
    { herramienta = "rayos_x", texto = "Después de quitar `mut`, pulsa «Compilar y probar» y busca `error[E0384]`." },
    { herramienta = "chuleta", texto = "La línea queda como `let dinero: u32 = 60;`." },
]

[encargo]
etapa = "etapa01_hola"
validacion = "sabotaje"
errores_minimos = ["E0384"]
```

En la etapa real, quitar ese `mut` da tres E0384, en las líneas 51, 54 y 57 [verificado]: por eso
el encargo pide «al menos» ese artículo y no un número exacto de errores.

#### Montaje: la caja del distrito en la web

La web no compila, así que la caja del distrito se **monta**: encadena de 3 a 6 retos normales
(`ordenar`, `hueco`, `predecir_salida`, `completar_match`) sobre **el mismo programa**, que es la
solución de la caja de escritorio más un `main` de demostración. Cuenta igual que la de escritorio
(retira el pestillo si es la caja del distrito); la insignia de código real queda para quien la
escriba. En el ejemplo, `J06` es la caja de la sala «Ventanillas de consulta» y no retira pestillo:
lo retira `J07`, la caja del distrito del Archivo Municipal (canon c.1).

```toml
# contenido/distritos/06-archivo-municipal/caja-distrito/J06m-el-pase-de-obra-montaje.toml
id = "J06m"
tipo = "montaje"
titulo = "El pase de obra, pieza a pieza"
nivel = "J"
conceptos = ["C06.7", "C06.2", "C06.1"]
estado = "revisado"
enunciado = "Monta las herramientas de la mochila: ordena, rellena y predice."
libro = "4.2"
explicacion = "La función que **cambia** la mochila pide un pase de obra; la que solo **mira**, uno de visita."
pistas = [
    { herramienta = "estetoscopio", texto = "Cada paso trae sus pistas; esta es la de la caja entera: ¿quién cambia y quién mira?" },
    { herramienta = "rayos_x", texto = "Las firmas de las líneas 1 y 8 dicen qué pase pide cada función.", lineas = [1, 8] },
    { herramienta = "chuleta", texto = "Para escribir en algo ajeno: `&mut` en la firma y `&mut` al llamar." },
]

[verificacion]
resultado = "compila"
salida = '''
ganzúa, lupa
2
'''

[montaje]
de = "J06"
programa = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    if !mochila.is_empty() {
        mochila.push_str(", ");
    }
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    if mochila.is_empty() {
        0
    } else {
        mochila.matches(", ").count() + 1
    }
}

fn main() {
    let mut mochila = String::new();
    anadir_herramienta(&mut mochila, "ganzúa");
    anadir_herramienta(&mut mochila, "lupa");
    println!("{mochila}");
    println!("{}", cuantas_herramientas(&mochila));
}
'''
pasos = ["R06.61", "R06.62", "R06.63"]    # ordenar las líneas 2 a 5, hueco de `&mut mochila`, predecir la salida
invitacion = "Para escribir tu propia cerradura de verdad, prepara el taller en la versión de escritorio."
```

La CI comprueba que `programa` contiene byte a byte las funciones de la solución de `J06` y que cada
paso, con sus respuestas canónicas puestas, tiene exactamente ese código.

### 6.6.9 Plantillas, fichas del Escribano y lo que se genera

**Plantillas paramétricas.** Para el repaso hacen falta retos «parecidos pero no iguales». Una
plantilla es un reto con `{{parametro}}` en sus textos y su código, y una tabla `[parametros]`. Solo
se permiten en `predecir_salida` (modo escribir), `hueco`, `elegir_tipo` y `compila`, porque sus
distractores no dependen de los valores. La salida de cada variante **la calcula la CI
ejecutándola** (`salida_de = "ejecucion"`), no el autor. Unas 98 de las 555 variantes serán de
plantilla (canon d.1).

**Fichas del Escribano** (`errores-rustc.toml`). Una entrada por código de error: `titulo` en llano
y en tuteo, `articulo` (lo que dice el Escribano, de usted), `libro`, `guion` genérico y listas de
`patron` y `texto` para traducir el mensaje principal, cada etiqueta de las marcas y cada `help:`.
Cada ayuda lleva una `valoracion` (`util`, `a_veces` o `trampa`), porque el `help:` de `rustc` no
siempre acierta: en un E0505 propone `&plano.clone()`, que compila pero no arregla el orden de las
líneas [verificado]. Los arreglos van de más a menos recomendable, con su coste.

```toml
[[error]]
codigo = "E0382"
titulo = "Usas un valor después de haber entregado su llave"
articulo = "Artículo E0382: se usa un valor que ya se entregó."
libro = "4.1"
guion = "G05-mover-string"

[[error.mensajes]]
patron = 'borrow of moved value: `(?P<v>[^`]+)`'
texto = "Se presta `{v}`, pero su llave ya se entregó."

[[error.etiquetas]]
patron = 'value moved here'
texto = "Aquí entregó la llave."

[[error.ayudas]]
patron = 'consider cloning the value if the performance cost is acceptable'
texto = "Sugerencia: encargue un duplicado con `.clone()`, si el coste le parece aceptable."
valoracion = "a_veces"

[[error.arreglos]]
texto = "Presta en vez de entregar: `&botin`, y que quien lo recibe pida `&str` o `&String`."
coste = "Ninguno."
```

La traducción se aplica **al compilar el contenido**, no en el navegador: el JSON lleva la ficha ya
traducida parte por parte (así el WASM no necesita un motor de expresiones regulares). En el taller
de escritorio, donde el código es del jugador, la traducción en vivo la hace el *backend* nativo con
las mismas reglas.

**Tres representaciones, tres responsabilidades:**

| Representación | Dónde | Para qué |
|---|---|---|
| Fuente (`RetoFuente`) | `xtask` (nativo) | Leer el TOML tal cual; rechaza campos desconocidos |
| Compilado (`Reto`) | `nucleo`, también en WASM | Lo que viaja en el JSON: el tipo como `enum` con datos, marcadores resueltos en posiciones, resultados precalculados, fichas traducidas |
| Vista (`VistaReto`) | Frontera con TypeScript | Lo que pinta la interfaz: enunciado, código con huecos, opciones barajadas con la semilla. **Sin** aceptadas ni tabla de resultados |

Las pruebas ocultas de `escribir` **no viajan** en el JSON de la web; en escritorio van en un
archivo del instalador que solo lee el *backend*. El esquema JSON lo genera `cargo xtask esquema`
con `schemars`, con una cláusula `if`/`then` por tipo para que VS Code marque una tabla que falta
[spike S5].

```text
app/static/contenido/
├─ indice.json                         # distritos, cajas, conceptos, insignias, glosario, Libro (sin retos)
└─ distritos/
   ├─ 05-el-puerto.3f9a1c.json         # retos + guiones ya resueltos + fichas del Escribano
   ├─ 06-archivo-municipal-p06a.….json # el Archivo se parte por salas para no pasar de 40 KB
   └─ ...
```

| Archivo | Tamaño estimado (brotli) | Presupuesto del canon (d.17) |
|---|---|---|
| `indice.json` | 14-18 KB [estimación] | ≤ 20 KB |
| Distrito medio (35 retos, 4 guiones resueltos) | 25-35 KB [estimación] | ≤ 40 KB |
| Archivo Municipal entero (70 retos, 12 guiones) | 50-60 KB [estimación] | Se pasa: un archivo por sala |

[Detalle: esquema formal del contenido](plan/secciones/motor-de-retos-y-contenido.md#1-esquema-formal-del-contenido)
y [guía de autoría](plan/secciones/motor-de-retos-y-contenido.md#6-guía-de-autoría-de-retos)

---

## 6.7 Corrección de respuestas

### 6.7.1 Principios

1. **El núcleo decide.** Toda corrección vive en `nucleo::evaluar`, en Rust compilado a WASM. La
   interfaz envía una `Respuesta` y recibe una `Evaluacion`; nunca compara nada por su cuenta.
2. **Lo precalculado manda.** Si la respuesta, una vez normalizada, está en la tabla que la CI
   calculó con `rustc`, el veredicto y la ficha del Escribano salen de esa tabla.
3. **Desconocido no es incorrecto.** Si la respuesta no está en ninguna lista, la web lo dice con
   honradez (no puede compilar) y el escritorio la compila de verdad.
4. **La explicación llega siempre**, con acierto o con fallo.
5. **Lo que se ve usa Lezer; lo que se evalúa usa el *lexer* de `rustc`.**

```mermaid
flowchart TD
  R["Respuesta del jugador"] --> N["Normalizar según el tipo<br/>(salida, fichas, orden)"]
  N --> A{"¿Está entre las aceptadas?"}
  A -- sí --> OK["Acierto<br/>(con nota si es válida pero no la ideal)"]
  A -- no --> T{"¿Está en la tabla precalculada<br/>o entre las incorrectas conocidas?"}
  T -- sí --> F["Fallo con su malentendido,<br/>su feedback y el error real de rustc"]
  T -- no --> P{"¿Plataforma?"}
  P -- web --> D["Respuesta desconocida:<br/>intento neutro y respuestas válidas"]
  P -- escritorio --> C["Taller: compilar y probar"]
  C --> V{"¿Compila y hace lo esperado?"}
  V -- sí --> OK2["Acierto + se apunta<br/>como respuesta nueva válida"]
  V -- no --> F2["Fallo con la ficha real del Escribano"]
  OK & OK2 & F & F2 & D --> X["Explicación siempre"]
```

### 6.7.2 Salidas de texto

Se usa en «¿Qué imprime?» y en los programas de forma `programa` del taller. La salida esperada y
la escrita pasan por las mismas reglas:

| # | Regla | Por qué | Pasa a ser igual |
|---|---|---|---|
| 1 | `\r\n` y `\r` se convierten en `\n` | Quien pega texto en Windows trae `\r\n` | `"5\r\n"` y `"5\n"` |
| 2 | Se quitan espacios y tabuladores **al final** de cada línea | Son invisibles en la terminal | `"Total: 750  "` y `"Total: 750"` |
| 3 | Se quitan las líneas vacías **al final** | `println!` añade un salto final que nadie ve | `"lingotes\n\n"` y `"lingotes"` |
| 4 | Vocal y tilde combinante, `n` y virgulilla, `u` y diéresis se juntan en un carácter | Algunos sistemas pegan «año» como `n` + `◌̃` | `"an\u{303}o"` y `"año"` |

**Lo que sí cuenta:** mayúsculas, tildes, puntuación, comillas, espacios al principio de la línea o
repetidos dentro de ella (un reto de formato con `{:>5}` depende de ellos) y líneas vacías
intermedias. Así lo ve una persona en su terminal. La regla 4 usa una tabla de 15 caracteres del
español en vez de la normalización Unicode completa, que no cabe en el presupuesto del WASM.

Implementación de referencia, compilada con `rustc --edition 2024 --test` y con sus pruebas en
verde [verificado]:

```rust
/// Junta vocal + tilde combinante (y n + virgulilla, u + diéresis) en un solo carácter.
fn componer_espanol(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut letras = texto.chars().peekable();
    while let Some(c) = letras.next() {
        let compuesta = match (c, letras.peek()) {
            (base, Some(&'\u{301}')) => match base {
                'a' => Some('á'), 'e' => Some('é'), 'i' => Some('í'), 'o' => Some('ó'), 'u' => Some('ú'),
                'A' => Some('Á'), 'E' => Some('É'), 'I' => Some('Í'), 'O' => Some('Ó'), 'U' => Some('Ú'),
                _ => None,
            },
            ('n', Some(&'\u{303}')) => Some('ñ'),
            ('N', Some(&'\u{303}')) => Some('Ñ'),
            ('u', Some(&'\u{308}')) => Some('ü'),
            ('U', Some(&'\u{308}')) => Some('Ü'),
            _ => None,
        };
        match compuesta {
            Some(letra) => {
                salida.push(letra);
                letras.next(); // se salta la marca combinante
            }
            None => salida.push(c),
        }
    }
    salida
}

/// Reglas 1 a 4. Mayúsculas, tildes, puntuación y espacios iniciales o interiores SÍ cuentan.
pub fn normalizar_salida(texto: &str) -> Vec<String> {
    let texto = componer_espanol(&texto.replace("\r\n", "\n").replace('\r', "\n"));
    let mut lineas: Vec<String> = texto.split('\n').map(|l| l.trim_end().to_string()).collect();
    while lineas.last().is_some_and(|l| l.is_empty()) {
        lineas.pop();
    }
    lineas
}

/// ¿Coinciden? Y, para pintar las diferencias, qué líneas coinciden una a una.
pub fn comparar_salidas(esperada: &str, escrita: &str) -> (bool, Vec<bool>) {
    let (e, j) = (normalizar_salida(esperada), normalizar_salida(escrita));
    let marcas: Vec<bool> = (0..e.len().max(j.len())).map(|i| e.get(i) == j.get(i)).collect();
    (e == j, marcas)
}
```

**Diferencias en el panel.** Al fallar, el panel pone la salida real y la escrita una al lado de la
otra. El núcleo devuelve la comparación línea a línea y, dentro de cada línea distinta, la
diferencia por caracteres (con `similar`). La interfaz solo pinta: línea distinta con fondo de error
suave, icono ✕ y la parte distinta subrayada; línea que falta o sobra con «(falta esta línea)» o
«(sobra esta línea)». Nunca solo color.

**Pánicos.** Cuenta la salida estándar hasta el pánico. El mensaje de la inspectora se normaliza
aparte: `rustc 1.100` incluye en la primera línea un identificador de hilo que cambia en cada
ejecución (`thread 'main' (16456) panicked at src/main.rs:5:18:`) [verificado]; se sustituye por
`(…)` y se comparan solo la línea de `panicked at` y el mensaje. Regla de autoría: en «¿Qué
imprime?» no se mezclan `println!` y `eprintln!`, porque su orden en una tubería no está
garantizado.

### 6.7.3 Fichas: huecos, arreglos, brazos y líneas

Una respuesta de código no se compara como texto, sino como **lista de fichas** del *lexer* real
de `rustc` (`ra-ap-rustc_lexer` =0.190.0).

1. Se corta la respuesta en fichas con `tokenize(respuesta, FrontmatterAllowed::No)`.
2. Se descartan espacios y comentarios.
3. Cada ficha se guarda como `(clase, texto)`, con su texto exacto: `"hola"` y `"hola "` son
   literales distintos, y `1_000` y `1000` también.
4. **Regla de las fichas pegadas.** El *lexer* de `rustc` emite los signos de uno en uno: no tiene
   fichas para `->`, `::`, `..` ni `==` [verificado: las 43 variantes de `TokenKind`]. Es el
   analizador quien junta dos signos cuando van **pegados**. Por eso se marca si un signo va pegado
   al anterior; sin esa marca, `- >` contaría como `->`, y `- >` no compila [verificado].
5. Dos respuestas son iguales si sus listas de `(clase, texto, pegada)` son iguales.
6. Si el *lexer* devuelve una ficha desconocida o unas comillas sin cerrar, la respuesta se trata
   como desconocida y se dice por qué: «Hay unas comillas sin cerrar».

| Canónica | Escrita | ¿Igual? | Por qué |
|---|---|---|---|
| `&str` | `& str` | Sí | Un espacio entre `&` y un nombre no cambia nada (compila) |
| `n * 3` | `n*3` | Sí | Espacios entre fichas que no son signos pegados |
| `n * 3` | `n * 3 // el triple` | Sí | Los comentarios se descartan |
| `-> u32` | `- > u32` | **No** | `rustc` dice ``expected one of `->`, `where`, or `{`, found `-` `` |
| `String::from` | `String : : from` | **No** | Igual con `::` |
| `"hola"` | `"hola "` | **No** | El texto de un literal cuenta entero |
| `1000` | `1_000` | **No** | Mismo número, otra ficha: si valen las dos, se listan las dos |
| `Ficha::Verde(cantidad)` | `Ficha::Verde(c)` | **No** | No se renombran variables; el reto se diseña para que el nombre venga dado |

En la CI, la misma función normaliza las aceptadas y las incorrectas conocidas: en el JSON viajan ya
como listas de fichas y el núcleo solo compara listas. Que el *crate* del *lexer* quepa en el
presupuesto de 250 KB del WASM se mide en S1.

### 6.7.4 Ordenar líneas con varias soluciones válidas

1. Si el jugador usó una línea trampa, es un fallo con el malentendido de esa trampa.
2. Si sobran o faltan fichas, fallo («Faltan 2 líneas»).
3. Se recorre el orden correcto: fuera de un grupo libre, la ficha tiene que ser la misma (se
   compara el texto, así dos `}` son intercambiables); dentro de un grupo libre, el conjunto tiene
   que coincidir en cualquier orden.

La función de referencia, `orden_valido(correcto, libres, propuesto)`, ordena dentro de cada grupo
libre las fichas propuestas y las correctas y las compara; fuera de los grupos compara posición a
posición. Está compilada y probada con dos `let` intercambiables [verificado]; el código está en
el anexo del motor (§2.4). Las fichas bien colocadas llevan ✓;
las demás, ✕ y, si el núcleo la conoce, la dependencia rota («Esta línea usa `paradas`, que todavía
no existe»). La CI garantiza que **todos** los órdenes que el núcleo aceptará compilan y dan la
salida esperada, y que no hay órdenes válidos sin declarar (6.8.4).

### 6.7.5 Errores esperados: código, línea y avisos

`rustc --error-format=json` emite una línea JSON por diagnóstico. La CI y el taller la leen así
[verificado]:

| Paso | Regla | Por qué |
|---|---|---|
| 1 | Se ignoran los diagnósticos sin posición («aborting due to 1 previous error», que llega con nivel `error`) | Si se contaran, todo programa que no compila tendría un error de más |
| 2 | `codigo` = el código del diagnóstico; si no tiene, `sintaxis` | Los errores del analizador no tienen código (``expected `;`, found `println` ``) |
| 3 | Los *lints* que deniegan llegan como error con su nombre (`arithmetic_overflow`) | Se declaran con ese nombre |
| 4 | `linea` = la del primer tramo marcado como principal | Es la línea de la marca `^^^`; las de `---` son **relacionadas** y también se guardan, porque son las que ilumina la lámina |
| 5 | Las columnas cuentan **caracteres**, no bytes (con `let año_ñu = 1;` delante, columna 33 donde en bytes sería 35) | La interfaz las usa tal cual para subrayar |
| 6 | Se compara el **conjunto** de `(codigo, linea)` | `rustc` puede dar varios errores a la vez (`Ficha::Verde => cantidad` da E0532 y E0425 en la misma línea) |
| 7 | Los avisos se comparan como conjunto de nombres | Obliga a decidir: o se arregla el código o se declara y se explica el aviso |

En el juego, el jugador no escribe códigos de error: en «¿Compila?» elige un motivo en lenguaje
llano y, en N3, toca la línea.

### 6.7.6 Cómo se corrige cada tipo

| Tipo | Lo que envía la interfaz | Acierto | Acierto con nota | Fallo |
|---|---|---|---|---|
| `opcion_multiple` | `Opcion { indice }` u `Opciones { indices }` | La correcta (o exactamente las correctas) | Ninguno | Cualquier otra: feedback de esa opción |
| `predecir_salida` | `Texto { texto }` u `Opcion { indice }` | Igual a la real tras 6.7.2 | Ninguno | Feedback de la conocida si coincide; si no, diferencias línea a línea |
| `compila` | `Compila { compila, motivo, linea, salida }` | Paso 1 y paso 2 bien (y la línea si se pide) | Ninguno | Paso 1 mal: fallo. Paso 1 bien y paso 2 mal: **«casi»** (K34) |
| `hueco` | `Huecos { valores }` | Cada valor en las aceptadas de su hueco (o la tupla en `soluciones`) | Aceptada con `nota` | Incorrecta conocida, combinación de la tabla o desconocida |
| `ordenar` | `Orden { fichas }` | 6.7.4 | Ninguno | Trampa, ficha mal colocada, faltan o sobran |
| `arreglar` | `Zonas { valores }` u `Opcion { indice }` | Arreglo aceptado y sin fichas prohibidas | Aceptado no recomendado | Incorrecto conocido o desconocido |
| `elegir_tipo` | `Tipos { por_fila }` | Todas las filas con `mejor` | Alguna en `validos` | Alguna desaconsejada o imposible |
| `encontrar_bug` | `Bug { linea, arreglo }` | Línea culpable y arreglo aceptado | Arreglo con `nota` | Línea tentadora (con su feedback), arreglo incorrecto o desconocido |
| `completar_match` | `Brazos { patrones }` | Fila aceptada de la tabla | Aceptada con nota (`_` con matiz) | Cualquier otra fila, con su error real |
| `traza` | `Casillas { valores }` | ≥ 90 % de casillas | Ninguno | Menos: se marcan las casillas mal |
| `leer_ficha` | `Opciones { por_pregunta }` | Todas | Ninguno | Alguna mal |
| `senalar` | `Lineas { lineas }` | El conjunto exacto | Ninguno | Otro conjunto |
| `escribir` | `RegistrarTaller { informe }` | Todas las pruebas pasan | Ninguno | Alguna falla o no compila (sin piloto) |

```rust
// crates/nucleo/src/evaluar.rs (esquema)
pub struct Evaluacion {
    pub veredicto: Veredicto,                  // Abierta | AbiertaConNota | Casi | Alarma | Desconocida
    pub nota: Option<TextoRico>,               // válida pero no la ideal
    pub malentendidos: Vec<MalentendidoId>,    // los de la opción o ficha elegida
    pub feedback: Option<TextoRico>,           // «por qué tentaba tu opción»
    pub marcas: Vec<MarcaElemento>,            // por hueco, por línea, por fila, por casilla
    pub diferencias: Option<DiferenciaSalida>, // predecir la salida
    pub ficha: Option<FichaEscribano>,         // el error real de rustc, ya traducido
    pub explicacion: TextoRico,                // siempre
    pub para_dominio: Resultado,               // lo que mueve la llave (6.7.7)
}
```

### 6.7.7 De la corrección al botín y a la llave

`nucleo::evaluar` solo dice qué pasó; las consecuencias las aplican otros módulos del núcleo con
las reglas del canon (d.3, d.4, d.5 y d.8):

| Situación | Piloto | Botín de la rueda | Para la llave (Leitner) |
|---|---|---|---|
| Acierto limpio al primer intento, sin pistas | No | 100 % | +1 caja (desde la 2, como mucho una subida por día de juego) |
| Acierto con la pregunta del porqué fallada («encaja con dudas») | No | × 0,5 | Se queda |
| Acierto tras usar el estetoscopio | No | Lo que deja la pista (75 % en Oficial) | Se queda |
| Acierto tras rayos X o chuleta | No | 50 % o 25 % en Oficial | −1 caja (mínimo 1) |
| Acierto en la variante que vuelve tras un fallo | No | El que tenga | Se queda |
| Fallo | Sí (salvo silenciador puesto) | 40 %, 16 %, 10 % (nunca menos) | A la caja 1 (a la 2 si estaba en la 4 o la 5) |
| «Casi» | No | 60 % | Como un fallo |
| «No lo sé todavía» | No | 60 % | Como un fallo |
| Respuesta desconocida en la web | No | Sin cambios | Intento neutro; el siguiente acierto cuenta como con chuleta (K41) |
| Error de compilación o prueba que falla en el taller | **Nunca** | Sin cambios | Según el resultado final |

El silenciador no cambia la corrección: solo evita que una combinación fallida encienda el piloto
(la rueda vuelve igual con otra variante y, para la llave, es un fallo normal; K30).

### 6.7.8 Respuestas desconocidas

| Plataforma | Qué ve el jugador | Qué cuenta |
|---|---|---|
| Web | «No tengo esa respuesta en mis planos. Estas son las que sí abren la caja: [...]. Si crees que la tuya también vale, pruébala en la versión de escritorio o en el Playground oficial.» Botones: «Ver las respuestas válidas» y «Abrir en el Playground oficial» (con su aviso, 6.10.8) | **Intento neutro**: ni acierto ni fallo; no se enciende piloto ni se pierde botín. El reto vuelve más tarde en la misma caja |
| Escritorio | El taller compila el programa con esa respuesta y lo ejecuta. Si funciona: «Tu respuesta no estaba en mis planos y funciona: la apunto». Si no: fallo con la ficha real del Escribano | Lo que diga la compilación |

El escritorio guarda las respuestas nuevas válidas en `propuestas.json`, en la carpeta de datos del
juego. En Ajustes, «Exportar propuestas» crea un archivo que el jugador puede enviar a quien
mantiene el contenido; la CI las compila y, si valen, se añaden. **Nada se envía solo.**

[Detalle: normalización y corrección](plan/secciones/motor-de-retos-y-contenido.md#2-normalización-y-corrección-de-respuestas)

---

## 6.8 Validación en CI con el `rustc` real

### 6.8.1 Vista general

Dos velocidades: `cargo xtask contenido` al guardar un archivo (sin `rustc`, menos de 2 segundos)
y `cargo xtask contenido --verificar` en cada *push* y *pull request* (con `rustc 1.100.0`).

```mermaid
flowchart LR
  subgraph RAPIDO["Rápido: al guardar (sin rustc)"]
    L["1. Leer TOML y Markdown"] --> E["2. Esquema y campos"]
    E --> X["3. Referencias cruzadas"]
    X --> S["4. Estilo, código<br/>y términos prohibidos"]
    S --> G["5. Guiones: comprobador de juguete"]
  end
  subgraph LENTO["Completo: en CI (con rustc 1.100.0)"]
    J["6. Generar trabajos<br/>(variantes, huecos, órdenes, paleta)"] --> K{"7. ¿En la caché?"}
    K -- no --> C["8. Compilar en nativo"]
    C --> W["9. Ejecutar en nativo (3 veces)<br/>y en wasm32-wasip1"]
    K -- sí --> R
    W --> R["10. Comparar con lo declarado"]
    R --> T["11. Triple coherencia de guiones<br/>y sondas de liberación"]
    T --> I["12. Instantáneas y fichas<br/>del Escribano (traducción completa)"]
  end
  G --> J
  I --> O["13. JSON por distrito, índice, esquema<br/>+ presupuesto de tamaño"]
```

### 6.8.2 Qué comprueba cada fase

| Fase | Comprueba | Mensaje de ejemplo si falla |
|---|---|---|
| 1. Leer | TOML y Markdown bien formados; UTF-8 sin BOM; LF | `R05.52: línea 14 del TOML: se esperaba '=' después de 'zonas'` |
| 2. Esquema | Campos obligatorios, tipos, valores permitidos, ningún campo desconocido, una sola tabla de tipo | `R03.51: el campo «aceptada» no existe. ¿Querías decir «aceptadas»?` |
| 3. Referencias | Conceptos, malentendidos, guiones, insignias, Libro, etapas, distritos; cada reto en una sola ranura; 3 cajas obligatorias de 4 a 6 ruedas; al menos 2 variantes por ranura; sin ciclos de desbloqueo | `R06.51: el malentendido «mut-en-la-variable-del-pase» no está en malentendidos.toml` |
| 4. Estilo y código | Longitudes, columnas, líneas por capítulo, identificadores ASCII, marcadores, tres pistas en orden, pistas sin la respuesta, chuleta distinta del reto, plan del Jefe con `:::regla` y `:::escribano`, **términos prohibidos del canon** (b.10) en `contenido/` y en los textos de `app/` | `R04.52: línea 4 del código: 74 columnas (máximo 72)` |
| 5. Guiones | Cada guion pasa el comprobador de juguete; los pasos cubren todas las líneas con código salvo las justificadas | `G06-estante: el paso de la línea 4 da E0502 pero el guion declara que compila` |
| 6. Trabajos | Expande cada reto en las compilaciones necesarias (6.8.4) | Ninguno |
| 7. Caché | Clave: SHA-256 de código, opciones de `rustc`, versión y objetivo | Ninguno |
| 8. Compilar | `rustc` en nativo con las opciones fijas (6.8.3) | Ninguno |
| 9. Ejecutar | Tres veces en nativo y una en `wasm32-wasip1` con el *sandbox* del taller | `R11.4: la salida cambia entre ejecuciones (¿un HashMap recorrido en orden?)` |
| 10. Comparar | Resultado, errores, avisos, salida, pánico; aceptadas equivalentes; incorrectas de verdad incorrectas; órdenes; paleta; impostores cazados | `R03.51: la incorrecta «n * 3;» da E0308 en la línea 1, pero declaras la línea 2` |
| 11. Coherencia | Guion = comprobador = `rustc` (código, línea principal y relacionadas); salida simulada = real; sonda = orden de liberación | `G05-mover-string: rustc marca como relacionadas las líneas 2 y 3; el comprobador, solo la 3` |
| 12. Instantáneas | Se regeneran y se comparan con las del repositorio; cada mensaje, etiqueta y `help:` tiene traducción | `Falta traducir la etiqueta «value used here after partial move» (E0382, en R08.5)` |
| 13. Generar | JSON por distrito con *hash*, índice, esquema; presupuesto de tamaño | `06-archivo-municipal.json pesa 58 KB con brotli (máximo 40 KB): pártelo por salas` |

Todos los mensajes de la CI están en español y dicen el archivo, la línea, qué se esperaba y qué
se encontró. Son el primer profesor de quien escribe retos: un principiante tiene que entenderlos.

### 6.8.3 Cómo se compila y ejecuta cada programa

Cada trabajo se compila en una carpeta temporal propia, con el código en `src/main.rs`, para que
los mensajes digan `--> src/main.rs:5:16` como en un proyecto de Cargo. El *crate* se llama
`golpe`.

```text
rustc --edition 2024 --crate-name golpe --crate-type bin
      --error-format=json --color never
      -C debug-assertions=on -C overflow-checks=on
      src/main.rs -o golpe
```

- **Sin `-O`:** los desbordamientos entran en pánico como con `cargo run` en modo depuración, que es
  lo que enseña el temario (con `-O`, `250u8 + 10` imprime `4`).
- `--test` en los retos de La Maqueta.
- Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME` y `RUSTUP_TOOLCHAIN=1.100.0`; nunca
  `RUSTC_BOOTSTRAP` (desbloquearía funciones inestables). Tope de 30 s por compilación.
- **Ejecución en nativo:** tres veces, 5 s de tope cada una, salida cortada a 64 KB; se exige la
  misma salida las tres veces.
- **Ejecución en WASM:** se compila además con `--target wasm32-wasip1` y se ejecuta con **el mismo
  código del taller**, con sus límites, sin archivos ni red y con el azar y los relojes de WASI
  fijados. Si la salida difiere de la nativa, el reto falla: «Este programa no imprime lo mismo en
  el taller que en tu terminal».

Tiempos medidos en el equipo del usuario, programa de 13 líneas, media de 10 [verificado]:
compilar y enlazar, 306 ms; solo comprobar (`--emit=metadata`), 147 ms.

### 6.8.4 Trabajos por tipo de reto

| Tipo | Trabajos | Compilaciones típicas |
|---|---|---|
| Todos | El código con su contenido inicial o canónico; la chuleta, si trae código | 1 o 2 |
| `hueco` | Cada aceptada con el resto en su canónica; cada solución enlazada; cada incorrecta (con fichas: todas las combinaciones) | 3 a 8 (hasta 216) |
| `ordenar` | Todas las permutaciones de los grupos libres; cada trampa en su sitio; cada intercambio de líneas vecinas; hasta 200 permutaciones al azar con semilla fija (todas si `exhaustivo` y ≤ 6 fichas) | 20 a 220 (primero `--emit=metadata`; solo se enlaza lo que pasa) |
| `arreglar` | Original, cada arreglo, cada incorrecto, cada propuesta | 4 a 8 |
| `elegir_tipo` | Fila por opción | 15 a 48 |
| `encontrar_bug` | Original, cada arreglo, cada arreglo incorrecto | 4 a 6 |
| `completar_match` | Toda la paleta en todos los brazos | 3 a 216 |
| `escribir` | Plantilla (debe compilar); solución con cada prueba; cada impostor con cada prueba; en nativo **y** en WASM | 2 más impostores, por pruebas |
| `montaje` | El programa común y su coherencia con cada paso | 1 |
| Guion | `rustc` sobre su código y la sonda, si la hay | 1 o 2 |
| Plantilla | Cada variante como un reto normal | Variantes por lo de su tipo |
| Plan del Jefe | Cada bloque de código según su etiqueta | 2 a 6 |

Tres trampas que la CI tiene en cuenta:

- **Permutaciones que no terminan.** En R04.51, intercambiar `paradas -= 1;` con la `}` siguiente
  saca el descuento del bucle y el programa no acaba nunca [verificado: el verificador se quedó
  colgado hasta que se le puso tope]. Por eso toda ejecución lleva 5 s y 64 KB de tope, y «no
  termina» cuenta como resultado distinto.
- **Órdenes no declarados.** Si una permutación no permitida compila **y** da la misma salida, la CI
  falla: «el orden con las líneas 5 y 6 intercambiadas también funciona y no está declarado». Así el
  núcleo nunca rechaza un orden que `rustc` aceptaría.
- **Impostores.** Si un impostor pasa todas las pruebas ocultas, la CI falla: «añade una prueba que
  lo cace».

### 6.8.5 Determinismo y portabilidad

| Riesgo | Ejemplo real | Qué hace la CI | Regla de autoría |
|---|---|---|---|
| Orden de un `HashMap` | Tres ejecuciones, tres órdenes distintos [verificado] | Ejecuta 3 veces y exige la misma salida | Para imprimir, ordenar antes o usar `BTreeMap` |
| Ancho de puntero | `size_of::<String>()` es 24 en 64 bits [verificado]; en `wasm32-wasip1`, `usize` mide 32 bits | Compara nativo con WASM | Ningún reto imprime tamaños de punteros; las láminas dicen «en un sistema de 64 bits» |
| Hora y azar | `SystemTime::now()`, `rand` | Relojes y azar de WASI fijados; el validador rechaza `std::time`, `rand` y `std::env` | Prohibidos fuera del proyecto final |
| Hilos | `std::thread::spawn` | El validador lo rechaza | Fuera del temario de la 1.0 |
| Identificador de hilo en los pánicos | `thread 'main' (16456) panicked at` | Se normaliza | Ninguna |
| Versión del jugador | Mensajes con otra redacción | La web muestra siempre la instantánea de 1.100; el taller juzga por pruebas | La ficha dice «Mensaje de rustc 1.100.0; en tu versión puede cambiar alguna palabra» |

### 6.8.6 Instantáneas y fichas del Escribano

Por cada reto se guarda en `contenido/instantaneas/<distrito>/<id>.json` lo que pasó de verdad: los
diagnósticos estructurados (código, línea y columna principal con su etiqueta, líneas relacionadas,
hijos `help:` y `note:`), el texto tal cual lo imprime `rustc` y, para los que compilan, la salida
nativa, la de WASM y cuántas ejecuciones coincidieron. Son archivos generados pero **versionados**,
gestionados con `insta`: `cargo insta review` sirve para aceptarlos uno a uno [spike S5]. Por
ejemplo, la de R05.52 guarda que el original no compila con E0382 en la línea 8, columna 31
(«value borrowed here after move»), con las líneas 6 y 7 como relacionadas, y que cada arreglo
imprime lo mismo en nativo, en WASM y en las tres ejecuciones.

**Fichas del Escribano: captura, traducción y cobertura.**

1. **Captura.** La instantánea guarda el diagnóstico estructurado y el texto original, que es lo
   que la ficha enseña («Ver el mensaje original de `rustc`»).
2. **Traducción.** `xtask` recorre el mensaje principal, cada etiqueta y cada hijo, busca el primer
   `patron` de `errores-rustc.toml` que encaja y rellena el `texto`. El resultado es una lista de
   partes (original, traducción, posición) que la interfaz ilumina al pasar el ratón o el foco.
3. **Anotación del código.** Cada etiqueta traducida se coloca en el margen de su línea («← aquí
   la llave pasa a `guardar`»). Un reto puede sustituir una anotación con una tabla `[escribano]`.
4. **Cobertura obligatoria.** Si una parte de un mensaje que llega al jugador no tiene traducción,
   la CI falla. Un mensaje sin traducir solo puede aparecer en el taller (código del propio
   jugador); ahí se enseña el original con una guía general de lectura.
5. **Avisos.** Usan la misma ficha en versión «nota al margen».

![Ficha del Escribano en la maqueta del reto, modo noche](plan/maquetas/capturas/reto-fallo-noche.png)

*Maqueta de un fallo en «¿Compila?»: ficha del Escribano con el artículo, la cita del Escribano,
«por qué tentaba tu opción», los arreglos ordenados y el mensaje real de `rustc` parte por parte.
Por el canon, «Guardar y volver al plano» pasa a «Volver al plano» y, tras fallar, «Volver a
intentarlo» pasa a «Siguiente rueda» (K55).*

### 6.8.7 Caché y tiempo total

| Escenario | Trabajos | Tiempo en CI |
|---|---|---|
| Todo el contenido de la 1.0 sin caché (cambio de versión de Rust) | ≈ 4500 compilaciones y ≈ 2000 ejecuciones | 6-9 min con 4 núcleos [estimación] |
| *Pull request* típica (una caja nueva, 8 retos) | ≈ 70 compilaciones | Menos de 1 min |
| Al guardar (sin `rustc`) | 0 | Menos de 2 s |

```yaml
# .github/workflows/ci.yml: trabajo «contenido» (extracto)
  contenido:
    needs: rust
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show                      # 1.100.0 + wasm32-wasip1 (rust-toolchain.toml)
      - uses: Swatinem/rust-cache@v2
      - uses: actions/cache@v4                # versión a confirmar al implementar
        with:
          path: target/contenido-cache
          key: contenido-${{ hashFiles('rust-toolchain.toml') }}-${{ github.sha }}
          restore-keys: contenido-${{ hashFiles('rust-toolchain.toml') }}-
      - run: cargo xtask contenido --verificar --jobs 4
      - run: git diff --exit-code contenido/instantaneas   # instantáneas sin revisar = fallo
```

### 6.8.8 Cuando cambia la versión de Rust

La versión está fijada en `rust-toolchain.toml`. Se revisa cada trimestre, en una rama aparte:
se cambia la versión, `cargo xtask contenido --verificar --regenerar` recompila todo sin caché y
`cargo xtask contenido diferencias` clasifica cada cambio:

| Clase | Qué cambió | Gravedad | Qué se hace |
|---|---|---|---|
| A | Lo que compilaba ya no compila, o al revés; otra salida | **Bloquea** | Se corrige el reto o se retira y se crea otro con `id` nuevo |
| B | Código o línea principal de un error | **Bloquea** | Se actualiza `[verificacion]`; se revisan pistas, explicación y lámina |
| C | Redacción de un mensaje, etiqueta o `help:` | Bloquea si queda algo sin traducir | Se ajustan los patrones de `errores-rustc.toml` |
| D | Avisos nuevos | **Bloquea** | Se arregla el código o se declara el aviso |
| E | Formato de los pánicos | Normalmente solo normalización | Se ajusta 6.7.2 |
| F | Solo el texto renderizado (espaciado, orden de notas) | Informativa | Se acepta en bloque tras mirar 5 al azar |

Una persona revisa las clases A a D reto a reto y acepta las instantáneas. La nota de versión lo
cuenta en llano: «El Escribano habla ahora como rustc 1.10x». Las partidas no se tocan: los `id` no
cambian y un reto cuya respuesta cambia pasa a ser otro reto.

### 6.8.9 Herramientas de quien escribe retos

| Orden | Qué hace |
|---|---|
| `cargo xtask reto nuevo --tipo compila --distrito 05-el-puerto` | Crea el archivo con el siguiente `id` libre y la plantilla del tipo |
| `cargo xtask reto probar R05.52` | Ejecuta los trabajos de ese reto y los resume en una tabla legible |
| `cargo xtask reto jugar R05.52` | Juega el reto en la terminal con el mismo `nucleo::evaluar` del juego |
| `cargo xtask reto vista R05.52` | Abre `/dev/reto/R05.52` en el navegador |
| `cargo xtask guion tabla G06-estante` | Imprime la tabla de pasos con lo que dicen el comprobador y `rustc` |
| `cargo xtask fichas faltan` | Mensajes, etiquetas y `help:` sin traducir |
| `cargo xtask cobertura` | Conceptos con menos de 3 retos o de 2 tipos, malentendidos que ningún distractor ataca, errores sin ficha |
| `cargo xtask estadisticas --partidas <carpeta>` | Dificultad real a partir de partidas de prueba exportadas a mano (no hay telemetría, U04) |

```text
R05.52 «Guardar sin perder el botín» (arreglar, N3, El Puerto)

  Trabajo                                   Resultado                       Esperado
  original (firma=String, llamada=botin)    no compila: E0382 en 8          E0382 en 8   ✓
  arreglo firma=&str, llamada=&botin        compila; salida igual (x3)      salida       ✓
  arreglo firma=&String, llamada=&botin     compila; salida igual (x3)      salida       ✓
  arreglo firma=String, llamada=botin.clone compila; salida igual (x3)      salida       ✓
  incorrecto firma=&String, llamada=botin   no compila: E0308 en 7          E0308 en 7   ✓
  en wasm32-wasip1                          misma salida que en nativo                   ✓

  Fichas del Escribano: E0382 traducida (3 etiquetas, 2 ayudas); E0308 traducida.
  Avisos: ninguno.  Instantánea: sin cambios.
```

La vista previa `/dev/reto/[id]` enseña el reto en cada estado (sin responder, acierto, cada
incorrecta, desconocida, cada pista, la ficha), en noche y día, con los tres niveles de
movimiento, contraste alto, tres anchos y tres tamaños de texto, y abajo el resultado de la
verificación y de axe. **Nada pasa a `revisado` sin que una persona lo haya jugado**; la IA puede
redactar, pero nunca escribe mensajes de `rustc` ni salidas: los pone la CI.

[Detalle: pipeline de validación](plan/secciones/motor-de-retos-y-contenido.md#3-pipeline-de-validación-en-ci)
y [herramientas de autor](plan/secciones/motor-de-retos-y-contenido.md#7-herramientas-de-autor)

---

## 6.9 Motor de visualizaciones

Las **láminas** son la explicación visual paso a paso de lo que hace un programa en la memoria. Hay
20 láminas (L00 a L19, cada una un tema visual) y 69 guiones (cada uno, una lámina aplicada a un
programa concreto); las dos cifras valen (K28). Es la pieza que más enseña, así que es la que tiene
la arquitectura más cuidada.

### 6.9.1 Tres capas, una responsabilidad cada una

```text
 contenido/.../guiones/*.toml        crates/memoria (Rust puro)                  app/lib/visual (Svelte)
 ┌──────────────────────┐    ┌───────────────────────────────────────┐    ┌──────────────────────────┐
 │ pasos de operaciones │──▶│ aplicar(escena, op) -> Result<        │──▶│ Escenario.svelte dibuja   │
 │ + narración          │    │   Escena, ErrorPrestamo>              │    │ la Disposicion en SVG con │
 └──────────────────────┘    │ comprobador de préstamos de juguete   │    │ la piel de Herrumbre y    │
                             │ disponer(escena, ancho) -> Disposicion│    │ anima la DIFERENCIA entre │
                             └───────────────────────────────────────┘    │ dos pasos                 │
                                                                          └──────────────────────────┘
```

| Capa | Qué hace | Qué **no** hace |
|---|---|---|
| Guion | Dice **qué pasa** en cada línea con operaciones (declarar, mover, prestar...) y la narración | No dice dónde está nada ni cómo se ve; no guarda fotos del estado |
| Motor (`memoria`) | Aplica cada operación sobre la escena con el comprobador de préstamos de juguete y calcula dónde va cada pieza | No dibuja; no sabe de colores ni de Svelte |
| Piel (Svelte) | Dibuja la disposición en SVG con la metáfora de Herrumbre y anima lo que cambió | No decide nada: no sabe qué es un préstamo ilegal |

Los guiones son **operaciones, no fotos**: el guion dice qué pasa y el estado se calcula en Rust.
Así un guion no puede contradecirse a sí mismo, que era el punto débil de la propuesta C.

### 6.9.2 Escenas

| `escena` | Paradas | Qué representa | Vocabulario visual (canon b.6) |
|---|---|---|---|
| `memoria` | 3, 5, 6, 7, 10, 13 | Pila, montículo, dueños, préstamos, liberación | Mostrador con bandejas (pila), consigna con taquillas (montículo), casilleros con etiqueta, llave patentada, pases de visita y de obra, cintas de tiempo |
| `molde` | 1, 2 | Tipos, tamaños, mutabilidad, desbordamiento | Casillero con su molde, lacre o tapa, báscula que no marca más |
| `rampas` | 8 | `enum` y `match` | Selector rotativo, rampas clasificadoras, cajón de restos `_` |

El organigrama del Ayuntamiento, el apartado y el telegrama de Correos y la cinta transportadora
de la Conservera se añaden como escenas nuevas en la fase 3, con el mismo contrato: guion de
operaciones, motor en Rust, piel en Svelte.

```rust
// crates/memoria/src/escena.rs (esquema)
pub struct Escena {
    pub bandejas: Vec<Bandeja>,     // el mostrador: la de arriba es la función actual
    pub taquillas: Vec<Taquilla>,   // la consigna (montículo); nunca se reordenan
    pub rotulos: Vec<Rotulo>,       // literales &'static str: «rótulos pintados en la pared»
    pub pases: Vec<Pase>,           // préstamos que existen en este paso
    pub terminal: Vec<String>,      // lo impreso hasta ahora (solo si el programa compila)
    pub modo: Modo,                 // Ejecucion | Revision (no compila: lo lee el Escribano)
    pub cambios: Vec<Cambio>,       // qué cambió en este paso (halo y narración automática)
    pub conflicto: Option<ErrorPrestamo>,
}
pub struct Casillero {
    pub id: Id, pub nombre: String, pub tipo: String, pub mutable: bool,
    pub estado: EstadoCasillero,    // SinValor | Vivo | Movido { linea } | Tapado (sombreado)
    pub contenido: Contenido,       // Valor(Copia) | Llave(Id) | Pase(Id) | Nada
}
pub struct Taquilla {
    pub id: Id, pub numero: u16,    // de ejemplo: se numeran desde 08 y se avisa una vez
    pub forma: FormaTaquilla,       // Texto { bytes } | Estante { elementos }
    pub ocupado: usize, pub capacidad: usize,
    pub estado: EstadoTaquilla,     // Ocupada | Vaciada { linea }
}
pub struct Pase {
    pub id: Id, pub tipo: TipoPase, // Visita (&) | Obra (&mut)
    pub sobre: Destino,             // Casillero(Id) | Elemento { taquilla, indice }
    pub titular: Option<Id>,        // casillero que lo guarda; None = pase temporal de un método
    pub desde: u16, pub ultimo_uso: u16, // la cinta de tiempo (NLL)
}
```

### 6.9.3 Operaciones

Cada operación es una tabla en línea con `op` y sus campos. Hay 17; cada operación nueva es el
peldaño 5 de la escalera de contribución.

| `op` | Campos | Efecto en la escena | Errores que puede dar |
|---|---|---|---|
| `entrar` | `funcion`, `argumentos` (`{ parametro, de, modo }`) | Pone una bandeja encima; cada argumento se mueve, copia o presta a su parámetro | Los de mover y prestar |
| `volver` | `valor`, `a` (opcionales) | Retira la bandeja de arriba, liberando lo suyo, y entrega el valor abajo | E0597 |
| `abrir_ambito` | Ninguno | Abre un bloque `{` dentro de la bandeja | Ninguno |
| `cerrar_ambito` | Ninguno | Cierra el bloque más interno: vacía, **en orden inverso**, las taquillas de los casilleros que aún tienen llave | E0597 |
| `declarar` | `variable`, `tipo`, `mutable`, `valor` (sin él, `let x;`) | Casillero nuevo; si ya hay uno con ese nombre, el viejo queda tapado | Ninguno |
| `asignar` | `variable`, `valor` | Cambia el valor o da el primero | E0384, E0506 |
| `mover` | `de`, `a` | La llave pasa de `de` a `a`; `de` queda con el gancho vacío y el sello «Movido» | E0382, E0505; error de validación si el tipo es `Copy` |
| `copiar` | `de`, `a` | Fotocopia: los dos valen | E0382; error de validación si el tipo no es `Copy` |
| `clonar` | `de`, `a` | Taquilla nueva con el mismo contenido y llave nueva; relojito «esto cuesta» | E0382, E0502 |
| `prestar` | `de`, `a` (sin él, pase temporal), `tipo` (`visita` u `obra`), `elemento`, `motivo` | Crea un pase cuya cinta va desde esta línea hasta su último uso | E0382, E0596, E0499, E0502 |
| `usar` | `variable` | Mira el valor o usa el pase que guarda | E0382, E0381, E0502 |
| `modificar` | `variable`, `nuevo`, `capacidad` | Cambia el contenido a través del dueño `mut` o de un pase de obra | E0596, E0502, E0499 |
| `empujar` | `vec`, `valor`, `capacidad` | Añade al estante; si estaba lleno, **puede** mudarse a otra taquilla | Los de prestar (obra) |
| `imprimir` | `texto` | Añade una línea a la terminal de la lámina | Error de validación en modo revisión |
| `declarar_funcion` | `nombre`, `parametros`, `retorno` | Comprueba las reglas de elisión de *lifetimes* | E0106 |
| `panico` | `mensaje` | Llega la inspectora con la linterna a esta línea | Ninguno (es de ejecución) |
| `soltar_ficha` | `valor` | Escena `rampas`: la ficha cae por la primera rampa que encaja | E0004 si no hay rampa |

**Valores iniciales:** `{ entero = 5 }`, `{ booleano = true }`, `{ caracter = "G" }`,
`{ literal = "Línea 1" }` (un `&'static str`, rótulo fuera de la consigna), `{ texto = "oro" }` (un
`String` en la consigna) y `{ lista = [100, 250] }` (un `Vec` en la consigna). Con `String::from` o
`vec!`, la capacidad es igual a la longitud en `rustc 1.100` [verificado con una sonda], pero no es
una promesa del lenguaje: cualquier capacidad que un guion escriba después de modificar o empujar
necesita una **sonda** que la imprima (6.9.8). Si no la hay, la chapa dice «capacidad: suficiente».

### 6.9.4 El comprobador de préstamos de juguete

**Qué modela:** las reglas de propiedad y préstamo del Libro con **préstamos no léxicos** (NLL): un
pase vive desde que se crea hasta su **último uso**, no hasta la `}`. Enseñar la regla antigua sería
enseñar algo falso desde 2018. Trabaja en dos pasadas:

1. **Vidas.** Antes de aplicar nada, recorre el guion entero y calcula, para cada pase guardado en
   una variable, el último paso en que se usa esa variable. Un pase temporal (el `&mut` implícito de
   `botines.push(...)`) vive solo en su paso.
2. **Aplicación.** Recorre los pasos en orden y, antes de cada operación, mira qué pases están vivos.

El núcleo de la regla cabe en pocas líneas. Extracto compilado con `rustc --edition 2024 --test`,
con sus pruebas en verde [verificado]; el prototipo completo, que reproduce código, línea principal
y líneas relacionadas de `rustc` en 11 programas reales, está en el apéndice A del motor:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TipoPase {
    Visita, // &
    Obra,   // &mut
}

/// Artículo que da pedir un pase `nuevo` mientras otro pase `vivo` sigue en uso
/// sobre el mismo casillero. `None`: se pueden tener a la vez.
pub fn choque(vivo: TipoPase, nuevo: TipoPase) -> Option<&'static str> {
    match (vivo, nuevo) {
        (TipoPase::Visita, TipoPase::Visita) => None,
        (TipoPase::Obra, TipoPase::Obra) => Some("E0499"),
        _ => Some("E0502"),
    }
}

/// NLL: un pase guardado en una variable vive hasta el último paso que la usa.
/// `usos[i]` dice qué variables usa el paso `i`.
pub fn ultimo_uso(usos: &[Vec<&str>], variable: &str, desde: usize) -> usize {
    let mut fin = desde;
    for (i, paso) in usos.iter().enumerate().skip(desde + 1) {
        if paso.contains(&variable) {
            fin = i;
        }
    }
    fin
}
```

**Reglas y lo que responden**, comparadas con `rustc 1.100` en los mismos programas (las ocho
primeras, verificadas con el prototipo; E0106, verificada con `rustc`; E0381, sin verificar):

| Situación | Código | Línea principal | Líneas relacionadas |
|---|---|---|---|
| Usar o mover algo cuya llave se entregó | E0382 | El uso | Donde se movió; donde se declaró («no es `Copy`») |
| Dar valor dos veces a un casillero sin `mut` | E0384 | La segunda asignación | La primera |
| Pedir un pase de obra de un casillero sin `mut` | E0596 | El préstamo | Ninguna |
| Pase de obra con otro pase de obra vivo | E0499 | El segundo préstamo | El primero; su último uso |
| Pase de obra con uno de visita vivo, o al revés | E0502 | El préstamo nuevo | El que estaba vivo; su último uso |
| Mover algo que tiene un pase vivo | E0505 | El movimiento | La declaración; el préstamo; su último uso |
| Asignar a algo que tiene un pase vivo | E0506 | La asignación | El préstamo; su último uso |
| Cerrar un bloque cuando un pase a algo de dentro se usa después | E0597 | El préstamo | La declaración; la `}`; el uso posterior |
| Usar un `let x;` antes de darle valor | E0381 | El uso | La declaración |
| Devolver una referencia sin decir de quién la toma | E0106 | El `&` de la firma | Los parámetros prestados, si los hay |

La CI compara también el **conjunto de líneas relacionadas**, que son las que la lámina ilumina en
el paso del error: si la lámina iluminara una línea que `rustc` no menciona, enseñaría un motivo
inventado.

**Lo que no modela** (y por eso un guion no puede usarlo; si lo intenta, la CI lo para):

| Caso | Por qué el juguete se equivocaría |
|---|---|
| Préstamos en dos fases | `rustc` acepta `botines.push(botines.len())` aunque parezca un `&mut` con un `&` vivo [verificado] |
| Préstamos de campos separados | Prestar `caja.a` y `caja.b` a la vez es legal |
| Re-préstamos (`&mut *p`) y préstamos que pasan por funciones | Exigen seguir *lifetimes* entre firmas |
| Bucles y ramas | Un guion es **una** ejecución; el comprobador real mira todos los caminos. Un bucle se escribe como pasos repetidos con la misma línea, y solo si `rustc` da el mismo resultado |
| Tipos con `Drop` propio que guardan referencias | Alargan la vida del préstamo hasta la `}` |
| *Closures* | Escena propia en la fase 3 |

**Propiedades vigiladas con `proptest`** (guiones aleatorios de operaciones válidas): nunca hay dos
pases de obra vivos sobre el mismo casillero; un pase que no se vuelve a usar no bloquea al dueño;
cada taquilla tiene como mucho una llave; al cerrar un bloque, las taquillas se vacían en orden
inverso; una taquilla vaciada no tiene pases vivos; `aplicar` es determinista.

### 6.9.5 Elisión de *lifetimes*: el caso E0106

E0106 no es un error de préstamo sino de **firma**: aparece antes de que el comprobador mire nada.
El motor lo modela con `declarar_funcion` y las reglas de elisión del Libro (10.3).

| Firma | Qué dice el motor | Qué dice `rustc 1.100` [verificado] |
|---|---|---|
| `fn crear_llave() -> &String` | E0106: no hay de dónde tomar prestado | E0106 en 1:21 |
| `fn elegir(a: &String, b: &String) -> &String` | E0106: no se sabe si de `a` o de `b` | E0106 en 1:38, con `a` y `b` como relacionadas |
| `fn crear_llave() -> &'static String` (lo que propone el primer `help:`) | Fuera del motor: ya no es E0106 | E0515: no se puede devolver una referencia a una variable local. Ese `help:` era una trampa para este caso |

### 6.9.6 Disposición: dónde va cada cosa

`disponer(escena, ancho)` es una función pura y determinista. Coordenadas en unidades SVG; ancho de
referencia, 480 (la columna de la lámina en escritorio).

| Elemento | Regla de colocación |
|---|---|
| Zonas | Con ancho ≥ 360: mostrador a la izquierda (46 %), consigna a la derecha (46 %) y 8 % de calle. Con menos (móvil, pestaña «Ver el mecanismo»), una encima de otra |
| Bandejas | Se apilan desde abajo: la de la función actual queda arriba |
| Ámbitos interiores | Recuadro discontinuo dentro de la bandeja, rotulado «bloque de la línea 3» |
| Casilleros | Alto 48, en orden de declaración; uno movido o tapado **no se quita** hasta que se cierra su bloque (así nada salta de sitio) |
| Taquillas | Rejilla de 3 por fila, en orden de creación, numeradas desde 08; una vaciada queda como contorno punteado |
| Texto | Una casilla por carácter; las letras de 2 bytes ocupan casilla doble (cinta de teletipo) |
| Estante (`Vec`) | Una casilla por elemento y huecos libres hasta la capacidad |
| Llave y pase | Curva desde la llave o el icono del pase hasta lo que abre o mira; un pase temporal flota junto al dueño con su motivo |
| Cintas de tiempo | No van en la lámina sino en el margen del código, alineadas con las líneas |
| Conflicto | ✕ sobre el nodo culpable y realce de los nodos de las líneas relacionadas |

Cada casillero, llave, pase y taquilla conserva su `id` en todos los pasos: si la llave pasa de
`botin` a `maleta`, cambian sus coordenadas, no su `id`, y Svelte la desliza de un sitio a otro.
Cada paso de cada guion tiene una instantánea de su disposición a 480 y a 320 de ancho.

### 6.9.7 Sincronía con el código y con la manivela

- **Qué muestra cada paso:** el estado **después** de ejecutar o leer la línea del paso. La línea
  actual lleva la flecha de latón en el margen y el fondo `--linea-actual`; lo que cambió lleva un
  **halo**, que se mantiene con cualquier nivel de animación porque no es movimiento sino
  información (K60).
- **Dos modos, sin mezclarlos:**

  | Modo | Cuándo | Cómo se ve |
  |---|---|---|
  | **Ejecución** | El programa compila | Terminal debajo de la lámina; `imprimir` añade líneas; la inspectora aparece si hay `panico` |
  | **Revisión** | El programa no compila | Sello «Así lo lee el Escribano»; **sin terminal** (el programa nunca llega a existir); el paso del error abre la ficha del Escribano |

- **Pasos después del error:** se dibujan en gris con el rótulo «Lo que vendría después» y la
  narración en condicional (hacen falta para calcular las vidas).
- **Hipótesis:** un paso puede dibujar en discontinuo, y rotulado, algo que **no** ocurre pero
  explica el error («si el estante se mudara...»). Nunca como si fuera un hecho.
- **Manivela** (canon b.9 y d.15): «Al principio», «Paso atrás», «Paso adelante», «Hasta el final»,
  «Reproducir» y «Pausar», más «Ver la lámina como tabla» (tecla `T`). Teclado: `←` y `→`,
  `Espacio`, `Inicio` y `Fin`. Por defecto, paso a paso manual; velocidad de 0,5× a 2× si avanza
  sola. «Girar la manivela» queda solo para lanzar la apertura (K55).
- **Enlace en los dos sentidos:** el núcleo devuelve qué fichas del código son cada variable; pasar
  el ratón o el foco por `botin` en el código ilumina su casillero, y al revés.
- **Narración:** la `narracion` del autor es la voz del paso; además el motor genera un **texto
  equivalente** a partir de los cambios («Línea 3: la llave de la taquilla 08 pasa de `botin` a
  `maleta`. `botin` ya no se puede usar.»), que va en la descripción accesible y en la tabla. Aunque
  la narración tenga humor, la descripción accesible siempre es completa y exacta.
- **Movimiento:** con «Completas», lo que cambia de sitio se desliza (320 ms, curva mecánica) y la
  línea del código, 160 ms; con «Reducidas», aparece en su sitio con un fundido; con «Mínimas»,
  aparece sin transición. El halo, en los tres. Si el jugador avanza durante una animación, se
  salta al estado final.

![Lámina «Entregar la llave», paso 5, modo noche](plan/maquetas/capturas/lamina-paso4-noche.png)

*Maqueta de una lámina: código con la flecha en la línea actual, mostrador y consigna, sello
«Movido», leyenda que no depende del color y manivela con la narración. Por el canon, el botón
«Girar la manivela» de la maqueta pasa a «Paso adelante» y «Volver al principio» a «Al principio».*

![Lámina con movimiento reducido, modo día](plan/maquetas/capturas/lamina-reducido-dia.png)

### 6.9.8 Cómo se garantiza que la lámina no enseña algo falso

| # | Garantía | Cómo se comprueba |
|---|---|---|
| 1 | El resultado declarado es el de verdad | **Triple coherencia** en CI: guion = comprobador = `rustc` (código, línea principal y relacionadas) |
| 2 | Lo que imprime la terminal de la lámina es lo que imprime el programa | Las `imprimir` del guion, juntas, deben ser la salida real (nativa y en WASM) |
| 3 | El orden de liberación es el real | **Sonda**: un programa gemelo con un tipo que imprime al vaciarse; la CI exige el mismo orden que la lámina |
| 4 | Las capacidades dibujadas son las reales | Solo con una sonda que las imprima |
| 5 | Ninguna línea con código se salta sin motivo | Cada línea con código tiene un paso o está en `lineas_sin_paso` con su motivo |
| 6 | Mover y copiar no se confunden | `mover` sobre un tipo `Copy` o `copiar` sobre uno que no lo es son errores de validación |
| 7 | Compilar y ejecutar no se mezclan | Un guion que no compila no puede tener `imprimir` ni `panico` |
| 8 | Lo hipotético se ve hipotético | Hipótesis y pasos posteriores al error, en discontinuo o en gris y rotulados |
| 9 | Lo simplificado se declara | Si el guion omite algo, `simplificado` es obligatorio y la lámina lleva el sello «Simplificado» |
| 10 | El motor no improvisa | Solo existen las 17 operaciones; un caso que no modela no se puede escribir |
| 11 | Un cambio visual no pasa desapercibido | Instantáneas de la disposición |
| 12 | Contraste externo | Antes de publicar los guiones de las paradas 5, 6 y 13, una persona compara su lectura con Aquascope |

### 6.9.9 Cómo se dibuja en Svelte

```text
Lamina.svelte                 figura completa: título, sello, manivela, narración, tabla
├─ Manivela.svelte            Al principio, Paso atrás, Paso adelante, Hasta el final, Reproducir/Pausar
├─ Escenario.svelte           <svg> con la Disposicion del paso actual
│  ├─ Definiciones.svelte     <defs>: trama rayada, contornos, iconos (llave, ojo, llave inglesa, gancho)
│  └─ piel/herrumbre/         Mostrador, Bandeja, Casillero, Consigna, Taquilla, Llave, Pase,
│                             Conector, Conflicto, Hipotesis (otra metáfora = otra carpeta)
├─ Narracion.svelte           <p aria-live="polite">
└─ TablaLamina.svelte         la misma información sin dibujo
CodigoLeible.svelte           el código; flecha de latón; aria-current="step"
└─ Cintas.svelte              las cintas de tiempo en el margen
```

Cada estado tiene color, **forma** e icono, así la lámina se entiende en escala de grises
(canon d.13):

| Estado | Variable | Forma obligatoria | Icono |
|---|---|---|---|
| Dueño | `--mem-dueno` | Contorno sólido grueso | Llave patentada |
| Pase de visita (`&`) | `--mem-compartido` | Contorno discontinuo | Ojo |
| Pase de obra (`&mut`) | `--mem-mutable` | **Contorno doble** | **Llave inglesa** |
| Movido | `--mem-movido` | Trama diagonal y sello «Movido» | Gancho vacío |
| Liberado | `--mem-movido` | Solo contorno punteado | Taquilla abierta y vacía |

```svelte
<!-- app/src/lib/visual/Escenario.svelte (esquema) -->
<script lang="ts">
  import type { PasoGuion } from '$lib/nucleo/generado/tipos';
  import Definiciones from './Definiciones.svelte';
  import Pieza from './piel/herrumbre/Pieza.svelte';
  import Conector from './piel/herrumbre/Conector.svelte';
  import { getContext } from 'svelte';

  let { paso, titulo }: { paso: PasoGuion; titulo: string } = $props();
  const d = $derived(paso.disposicion);
  const enlace = getContext<{ resaltado: string | null }>('lamina'); // código <-> lámina
</script>

<svg viewBox="0 0 {d.ancho} {d.alto}" role="img" aria-labelledby="lamina-t lamina-d">
  <title id="lamina-t">{titulo}</title>
  <desc id="lamina-d">{paso.texto_equivalente}</desc>
  <Definiciones />
  {#each d.conectores as c (c.id)}
    <Conector {c} />
  {/each}
  {#each d.nodos as n (n.id)}
    <g class="nodo {n.clase} {n.estado}"
       class:halo={paso.cambios.includes(n.id)}
       class:resaltado={enlace.resaltado === n.id}
       style:transform="translate({n.x}px, {n.y}px)">
      <Pieza nodo={n} />
    </g>
  {/each}
</svg>

<style>
  .nodo { transition: transform var(--dur-media) var(--curva-mecanica); }
  .halo { outline: 2px solid var(--laton); outline-offset: 3px; }  /* también con «Mínimas» */
  :global([data-movimiento='reducido']) .nodo,
  :global([data-movimiento='ninguno']) .nodo { transition: none; }
</style>
```

**Accesibilidad:** `role="img"` con título y descripción; narración en `aria-live="polite"`; línea
actual con `aria-current="step"`; la vista de tabla da la misma información en una `<table>` con
columnas «Línea», «En la bandeja», «En la consigna», «Pases vivos» y «Qué pasó»; teclado completo.

### 6.9.10 Minijuegos sobre el mismo motor

Las jugadas del jugador se traducen en operaciones y el comprobador de juguete decide. Todos tienen
alternativa completa con teclado (seleccionar, mover con flechas, `Intro` para soltar) y no
dependen de arrastrar.

| Minijuego | Parada | Concepto | Lo que valida Rust |
|---|---|---|---|
| M1 Carga del furgón | 5 | Pila y montículo | Clasifica cada dato según tenga tamaño conocido o variable |
| M2 El reparto de llaves | 6 | `&` y `&mut` | Coloca pases en una línea de tiempo; si se solapan un `&mut` y otro préstamo vivo, salta E0499 o E0502 en el punto exacto |
| M3 Las puertas del `match` | 8 | `enum` y `match` exhaustivo | Si queda una variante sin puerta, el vigilante no deja pasar (E0004) |
| M4 El turno de guardia | 13 | *Lifetimes* | Estira o encoge préstamos; si uno sobrevive al dueño, E0597 |

### 6.9.11 Tres guiones completos

Los programas y mensajes son los reales de `rustc 1.100.0` [verificado], y los tres guiones están
reproducidos en las pruebas del prototipo del comprobador.

#### G05-mover-string: mover un `String` (no compila, E0382)

Lo que dice `rustc` del programa del guion:

```text
error[E0382]: borrow of moved value: `botin`
 --> src/main.rs:5:16
  |
2 |     let botin = String::from("lingotes");
  |         ----- move occurs because `botin` has type `String`, which does not implement the `Copy` trait
3 |     let maleta = botin;
  |                  ----- value moved here
4 |     println!("{maleta}");
5 |     println!("{botin}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let maleta = botin.clone();
  |                       ++++++++
```

```toml
# contenido/distritos/05-el-puerto/guiones/G05-mover-string.toml
id = "G05-mover-string"
titulo = "Mover un String"
escena = "memoria"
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
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "El Escribano empieza a leer por `main` y pone su bandeja en el mostrador."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "lingotes" } }]
narracion = "`botin` es dueño de un `String`. Las letras van a la taquilla 08; en la bandeja solo queda la llave."

[[paso]]
linea = 3
ops = [{ op = "mover", de = "botin", a = "maleta" }]
narracion = "La llave pasa a `maleta`. Las letras no se mueven ni se copian: solo cambia quién manda."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "maleta" }]
narracion = "`maleta` mira la taquilla: tiene la llave."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "botin" }]
narracion = "`botin` quiere mirar, pero su gancho está vacío. El Escribano lo para: artículo E0382."
```

| Paso | Línea | Bandeja de `main` | Consigna | Halo |
|---|---|---|---|---|
| 1 | 1 | Vacía | Nada | La bandeja |
| 2 | 2 | `botin: String`, dueño, llave hacia 08 | 08: «lingotes», 8 de 8 | `botin`, la llave, 08 |
| 3 | 3 | `botin`: gancho vacío, sello «Movido». `maleta`, dueño, llave hacia 08 | Sin cambios | La llave, que se desliza de `botin` a `maleta` |
| 4 | 4 | Igual; pase de visita temporal de `maleta` | Igual | `maleta` |
| 5 | 5 | ✕ sobre `botin` | Igual | `botin`; líneas 2 y 3 iluminadas como relacionadas; se abre la ficha E0382 |

Modo revisión (no compila): sin terminal. La CI comprueba E0382 en la línea 5 con relacionadas
{2, 3} en `rustc` y en el comprobador, y la cobertura de las líneas 1 a 5.

```text
  paso 3 (revisión)                        CONSIGNA
  ┌ bandeja de main ───────────────┐       ┌──────────────┐
  │ botin  ▨▨▨▨▨▨  [gancho vacío]  │       │ 08           │
  │        sello «Movido»          │       │ l i n g o t e s
  │ maleta [llave]─────────────────┼──────▶│              │
  └────────────────────────────────┘       └──────────────┘
```

#### G05-clonar: encargar un duplicado (compila, con sonda)

```toml
# contenido/distritos/05-el-puerto/guiones/G05-clonar.toml
id = "G05-clonar"
titulo = "Encargar un duplicado"
escena = "memoria"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let copia = botin.clone();
    println!("{botin} y {copia}");
}
'''
resultado = { tipo = "compila", salida = "oro y oro\n" }
sonda = '''
struct Taquilla(&'static str);

impl Drop for Taquilla {
    fn drop(&mut self) {
        println!("vaciada: {}", self.0);
    }
}

fn main() {
    let botin = Taquilla("botin");
    let copia = Taquilla("copia");
    println!("{} y {}", botin.0, copia.0);
}
'''

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "Empieza `main`: bandeja nueva en el mostrador."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }]
narracion = "`botin` guarda la llave de la taquilla 08, con «oro» dentro."

[[paso]]
linea = 3
ops = [{ op = "clonar", de = "botin", a = "copia" }]
narracion = "`clone()` encarga una taquilla nueva, la 09, con las mismas letras y una llave propia. Esto cuesta: hay que copiar."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "botin" }, { op = "usar", variable = "copia" }, { op = "imprimir", texto = "oro y oro" }]
narracion = "Los dos son dueños de lo suyo: se pueden usar a la vez."

[[paso]]
linea = 5
ops = [{ op = "cerrar_ambito" }]
narracion = "Al cerrar la `}`, Rust vacía las taquillas en orden inverso: primero la de `copia`, después la de `botin`."
```

| Paso | Línea | Bandeja de `main` | Consigna | Terminal |
|---|---|---|---|---|
| 1 | 1 | Vacía | Nada | Vacía |
| 2 | 2 | `botin`, dueño, hacia 08 | 08: «oro», 3 de 3 | Vacía |
| 3 | 3 | `botin` hacia 08; `copia`, dueño, hacia 09; relojito «esto cuesta» | 08 y 09: «oro» | Vacía |
| 4 | 4 | Igual | Igual | `oro y oro` |
| 5 | 5 | Bandeja retirada | 09 vaciada y después 08 vaciada (contornos punteados) | `oro y oro` |

La sonda imprime, en el equipo del usuario [verificado]:

```text
botin y copia
vaciada: copia
vaciada: botin
```

La CI extrae las líneas `vaciada: ...` y exige que sean, en ese orden, los vaciados del paso 5; la
salida del programa real (`oro y oro`) coincide con la operación `imprimir`. Este guion alimenta
también el reto de traza R05.53 (6.6.8).

#### G06-estante: un pase de obra con un pase de visita vivo (no compila, E0502)

Lo que dice `rustc` del programa del guion:

```text
error[E0502]: cannot borrow `botines` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let primero = &botines[0];
  |                    ------- immutable borrow occurs here
4 |     botines.push(400);
  |     ^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{primero}");
  |                ------- immutable borrow later used here
```

```toml
# contenido/distritos/06-archivo-municipal/guiones/G06-estante.toml
id = "G06-estante"
titulo = "El estante que se podría mudar"
escena = "memoria"
codigo = '''
fn main() {
    let mut botines = vec![100, 250];
    let primero = &botines[0];
    botines.push(400);
    println!("{primero}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0502", linea = 4 }] }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "El Escribano empieza a leer por `main`."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botines", tipo = "Vec<i32>", mutable = true, valor = { lista = [100, 250] } }]
narracion = "Un estante en la taquilla 08 con dos huecos, los dos ocupados: está lleno."

[[paso]]
linea = 3
ops = [{ op = "prestar", de = "botines", a = "primero", tipo = "visita", elemento = 0 }]
narracion = "`primero` recibe un pase de visita al hueco 0. Se usará en la línea 5: su cinta llega hasta allí."

[[paso]]
linea = 4
ops = [{ op = "prestar", de = "botines", tipo = "obra", motivo = "push necesita un pase de obra" }]
narracion = "`push` necesita un pase de obra, pero el pase de visita de `primero` sigue vivo. Artículo E0502."
hipotesis = "Si el estante está lleno, `push` puede tener que mudarlo a otra taquilla más grande. El pase de `primero` miraría un estante vacío."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "primero" }]
narracion = "Aquí se usaría el pase de `primero`. Por eso choca con el `push` de la línea 4."
```

| Paso | Línea | Bandeja | Consigna | Pases y cintas |
|---|---|---|---|---|
| 2 | 2 | `botines` (tapa abierta), dueña, hacia 08 | 08: estante [100][250], 2 de 2 (lleno) | Ninguno |
| 3 | 3 | + `primero` con ojo | Igual | `primero` hacia el hueco 0 (cinta de 3 a 5) |
| 4 | 4 | ✕ sobre `botines` | Igual + **hipótesis** en discontinuo: «¿estante nuevo? [100][250][400]» | Pase de obra temporal que choca con la cinta de `primero`; líneas 3 y 5 iluminadas |
| 5 | 5 | En gris: «Lo que vendría después» | Igual | La cinta de `primero` termina aquí |

La hipótesis dice «puede», no «se muda»: que la memoria cambie de sitio depende del asignador, y la
lámina no afirma lo que no se puede comprobar.

```text
  paso 4 (revisión)                          CONSIGNA
  ┌ bandeja de main ─────────────────┐       ┌ 08 ─────────────┐
  │ botines [llave]──────────────────┼──────▶│ [100] [250]     │ lleno
  │ primero (ojo) ─ ─ ─ ─ ─ ─ ─ ─ ─ ─┼ ─ ─ ─▶│   ▲ hueco 0     │
  │   ✕ push pide pase de obra       │       └─────────────────┘
  └──────────────────────────────────┘        ┌ ¿estante nuevo? ┐  (hipótesis)
  cintas:  primero  ┆ 3 ═══════════ 5         ╎ [100][250][400] ╎
           push     ┆      ╳ 4                └ ─ ─ ─ ─ ─ ─ ─ ─ ┘
```

### 6.9.12 Otros guiones de referencia

| Guion | Programa | Resultado real [verificado] | Lo que enseña la lámina |
|---|---|---|---|
| `G06-visitas` | Dos pases de visita a la vez y, cuando terminan, un `push_str` | Compila: «planta baja y planta baja» y «planta baja, ala norte»; la sonda imprime capacidades 11 y 22 | Muchos pases de visita conviven; el de obra llega cuando ya no queda ninguno vivo. Es la mitad «compila» del par de contraste con G06-estante |
| `G14-pase-colgante` | Un pase a una variable de un bloque interior, usado fuera | E0597 en 5:16, con relacionadas 4, 6 y 7 | La cinta de `pase` **sobresale** de la de `llave` entre las líneas 6 y 7: rayado rojo en el margen del código |
| `G06-firma-sin-dueno` | `fn crear_llave() -> &String` | E0106 en 1:21 | Un solo paso: el Escribano para en la firma y no lee los cuerpos; la hipótesis explica por qué el arreglo es devolver el `String` entero |

[Detalle: motor de visualizaciones y los seis guiones](plan/secciones/motor-de-retos-y-contenido.md#4-motor-de-visualizaciones)
y [prototipo verificado del comprobador](plan/secciones/motor-de-retos-y-contenido.md#apéndice-a-prototipo-verificado-del-comprobador-de-préstamos-de-juguete)

---

## 6.10 Taller de escritorio y seguridad

### 6.10.1 Qué es

El **taller** solo existe en la versión de escritorio. Allí el jugador escribe código Rust de
verdad y lo compila con **su propio `rustc`**: las cajas del distrito en modo escritura (`J00` a
`J16`), los encargos sobre las etapas de `examples/`, las fases del Banco Central y el taller libre.
El código se compila hacia `wasm32-wasip1` y se ejecuta dentro de wasmtime, sin acceso a archivos,
red ni variables de entorno.

Instalar Rust es parte de aprender Rust: si el equipo no lo tiene, el taller lo detecta y abre
**«Preparar el taller»** (`/taller/preparar`; antes «golpe 0», K20), que explica cómo instalar
`rustup` y, tras confirmar, ejecuta `rustup target add wasm32-wasip1` mostrando su salida en vivo.
El resto del juego funciona sin Rust instalado.

### 6.10.2 El recorrido de un reto de código real

```mermaid
sequenceDiagram
  participant J as Jugador
  participant E as EditorRust (Svelte)
  participant N as Núcleo (WASM)
  participant B as Backend Tauri (taller)
  participant R as rustc del jugador
  participant W as wasmtime
  J->>E: Abre la caja del distrito
  E->>N: vista del reto J06
  N-->>E: enunciado, firmas, plantilla, pruebas visibles
  loop mientras escribe (800 ms sin teclear)
    E->>B: comprobar_codigo(código)
    B->>R: rustc --emit=metadata
    B-->>E: avisos y errores reales, ya traducidos
  end
  J->>E: Pulsa «Compilar y probar»
  E->>B: probar_reto(J06, código)
  B->>B: 1. Prefiltro + tamaño ≤ 16 KB
  B->>B: 2. Carpeta temporal: código del jugador + arnés oculto
  B->>R: 3. rustc --target wasm32-wasip1 (Job Object, 20 s, 1 GB, ≤ 8 procesos)
  alt No compila
    R-->>B: diagnósticos JSON
    B-->>E: ficha del Escribano con el mensaje real
  else Compila
    R-->>B: golpe.wasm
    loop una instancia nueva por prueba
      B->>W: prueba n (combustible, época, 64 MB, sin archivos ni red)
      W-->>B: salida (≤ 64 KB) + estado
    end
    B-->>E: InformeTaller (por prueba: pasa, falla, pánico, tiempo)
  end
  E->>N: despachar(RegistrarTaller { reto, informe }, ahora)
  N-->>E: eventos (ruedas, explicación, CajaDistritoAbierta)
```

El núcleo no se fía de la interfaz para decidir: recibe el informe que genera el *backend* nativo y
es quien decide si la caja se abre.

### 6.10.3 Comandos de Tauri

Son los **únicos** que la interfaz puede llamar, declarados en `capabilities/predeterminada.json`.
Sin *plugins* `shell` ni `fs`: la interfaz no puede lanzar procesos ni leer archivos.

| Comando | Qué hace |
|---|---|
| `estado_taller` | `rustc --version` (exige 1.85 o posterior por la edición 2024) y si está `wasm32-wasip1` |
| `preparar_taller` | Solo tras pulsar «Preparar el taller» y confirmar: `rustup target add wasm32-wasip1` con su salida en vivo |
| `comprobar_codigo` | `rustc --emit=metadata`: tipos y préstamos sin generar código, para avisar mientras se escribe |
| `probar_reto` | El recorrido del diagrama |
| `guardar_partida`, `cargar_partida`, `exportar_partida`, `importar_partida` | Persistencia (6.5.7) |

### 6.10.4 El arnés de pruebas

El taller escribe en la carpeta temporal un `src/main.rs` con **el código del jugador primero**
(sus líneas no se desplazan: los errores señalan sus números de línea) y, detrás, un arnés generado.
Para J06 (6.6.8), el arnés es este; compilado con la solución, con el impostor y con la plantilla, y
ejecutado prueba a prueba [verificado en nativo]:

```rust
// ---- arnés generado por el taller (el jugador no lo ve) ----
#[allow(dead_code)]
mod __arnes {
    pub const FICHA: &str = "rc-7f3a91"; // distinta en cada compilación
    pub fn comparar<T: PartialEq + std::fmt::Debug>(obtenido: T, esperado: T) {
        if obtenido != esperado {
            println!("{FICHA} fallo obtenido={obtenido:?} esperado={esperado:?}");
            std::process::exit(1);
        }
    }
}

#[allow(unused_imports)]
mod __pruebas {
    use super::*;
    use super::__arnes::comparar;
    pub fn prueba_0() {
        let mochila = String::new();
        comparar(cuantas_herramientas(&mochila), 0);
    }
    pub fn prueba_1() {
        let mut mochila = String::new();
        anadir_herramienta(&mut mochila, "ganzúa");
        comparar(mochila.as_str(), "ganzúa");
        comparar(cuantas_herramientas(&mochila), 1);
    }
    // ... prueba_2 y prueba_3, en el orden del TOML
}

fn main() {
    let n = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok());
    match n {
        Some(0) => __pruebas::prueba_0(),
        Some(1) => __pruebas::prueba_1(),
        // ...
        _ => std::process::exit(2),
    }
    println!("{} ok", __arnes::FICHA);
}
```

| Lo que pasa | Cómo se detecta | Qué ve el jugador |
|---|---|---|
| La prueba pasa | La salida termina en `FICHA ok` | ✓ y el nombre de la prueba |
| Un `comparar` no coincide | Línea `FICHA fallo obtenido=... esperado=...` | ✕ «Se esperaba `"ganzúa, lupa"` y tu función dejó `"ganzúalupa"`» |
| Pánico (`todo!()`, índice fuera de rango, `unwrap` de `None`) | `panicked at src/main.rs:L:C` en la salida de error; en `wasm32-wasip1` un pánico aborta la instancia | La inspectora Montero con la linterna en la línea L, si es del jugador, y el mensaje traducido |
| Se queda sin tiempo | Combustible agotado o interrupción por época | «Tu programa lleva 2 segundos en la prueba "Dos herramientas..." y lo hemos parado» |

La ficha `rc-...` cambia en cada compilación para que el código del jugador no pueda imprimir un
«ok» falso. **Una instancia nueva por prueba:** el módulo se compila una vez y se instancia N veces
con el número de prueba como argumento; así un pánico en la prueba 3 no oculta el resultado de la 4.

**Regla de las firmas.** Si el jugador cambia una firma (por ejemplo, `mochila: String`), los
errores de compilación caen en líneas del **arnés**, que el jugador no ve [verificado: tres E0308
en líneas del arnés]. El taller entonces no enseña esas líneas, sino: «Las pruebas esperan esta
firma: `fn anadir_herramienta(mochila: &mut String, herramienta: &str)`. La tuya es distinta. El
Escribano dice: expected `String`, found `&mut String`.»

**Otras formas:** en los retos de forma `programa` (el jugador escribe `main`) no hay arnés: cada
prueba ejecuta el módulo con su entrada y sus argumentos y compara la salida con las reglas de
6.7.2. En La Maqueta, donde el jugador escribe pruebas `#[test]`, se compila con `--test` y cada
prueba corre en su instancia con `--exact nombre`; para el jefe de los impostores (`J15`), las
pruebas del jugador deben pasar con la implementación buena y fallar con cada impostor [spike S10].

### 6.10.5 Compilación, ejecución y límites

```text
rustc --edition 2024 --crate-name golpe --crate-type bin
      --target wasm32-wasip1 --error-format=json --color never
      -C debug-assertions=on -C overflow-checks=on
      src/main.rs -o golpe.wasm
```

Los argumentos los pone el *backend*, nunca la interfaz. Límites del canon (d.17), que se calibran
en S2:

| Fase | Medida | Valor inicial |
|---|---|---|
| Antes de compilar | Tamaño máximo del código | 16 KB y 400 líneas |
| | Prefiltro (6.10.8) | Mensaje claro, sin compilar |
| Compilación | `rustc` directo, sin Cargo (sin dependencias ni `build.rs`) | Ninguno |
| | Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME` y `RUSTUP_TOOLCHAIN`; trabajo en la carpeta temporal | Ninguno |
| | Job Object de Windows: memoria, procesos activos, matar al cerrar | 1 GB; **≤ 8 procesos**; 20 s de reloj |
| Ejecución | wasmtime sin carpetas abiertas, sin red, sin variables de entorno | Ninguno |
| | Combustible e interrupción por época | ≈ 2 a 5 s por prueba (2000 ms por defecto) |
| | Memoria lineal | 64 MB |
| | Salida estándar y de error a tuberías en memoria con tope | 64 KB |
| | Azar y relojes de WASI fijados | Un `HashMap` se recorre siempre igual; una prueba no falla «a veces» |

**Cómo se ejecuta cada prueba** (`crates/taller/src/ejecutar.rs`): el `Engine` de wasmtime se crea
una vez con combustible e interrupción por época activados (un hilo avanza la época cada 100 ms);
el `Module` se compila una vez; por cada prueba se crea un `Store` nuevo con un contexto WASI que
solo tiene entrada y salidas en tuberías de memoria (`MemoryInputPipe`, `MemoryOutputPipe` de 64 KB)
y el número de prueba como argumento, sin variables de entorno, sin carpetas abiertas y sin red, y
con `StoreLimits` de 64 MB y una sola instancia. Los nombres de esas piezas están comprobados en la
documentación de wasmtime-wasi 51.0.1; los de combustible y época se confirman en S2.

**Por qué así:**

- **`wasm32-wasip1` y no un `.exe`:** aislamiento real (el programa no puede tocar archivos ni red
  aunque lo intente) y no hace falta el enlazador de MSVC, porque los *targets* WASM enlazan con
  `rust-lld`, que viene con `rustup` [verificado: está en la *toolchain* del usuario]. Que compile
  en un Windows **sin** Build Tools se prueba en S2, porque el equipo de desarrollo sí las tiene.
- **Hasta 8 procesos, no 1:** `rustc` lanza el enlazador como proceso hijo; con un límite de un
  proceso fallarían todas las compilaciones.
- **La versión de Rust del jugador puede no ser la 1.100.** El taller juzga por **pruebas** (pasa o
  no pasa), no por el texto de los mensajes, así que es robusto. Si es anterior a la 1.85, pide
  `rustup update`.
- **wasmtime o wasmi:** se empieza con wasmtime 51 (el *sandbox* es su producto principal y está muy
  auditado). Si S2 mide que el **programa** del instalador pasa de 25 MB, se cambia a wasmi 2.0.6,
  un intérprete pequeño también con combustible (K71).
- **Salida demasiado larga:** cuando el programa escribe más de la capacidad de la tubería, la
  escritura da error y el `println!` del jugador entra en pánico [verificado en el código fuente de
  wasmtime-wasi 51.0.1]. El taller lo distingue mirando si la salida llegó al tope y lo cuenta como
  «salida demasiado larga», no como un fallo de su código.

### 6.10.6 Lo que ve el jugador

```text
┌─ El Archivo Municipal: El pase de obra ──────────────────────────────── Ayuda  ⚙ ┐
│                                                                                    │
│  Lo que esperan las pruebas                                                        │
│  fn anadir_herramienta(mochila: &mut String, herramienta: &str)                    │
│  fn cuantas_herramientas(mochila: &String) -> usize                                │
│                                                                                    │
│ ┌ ventanilla (editor) ───────────────────────┐ ┌ El ensayo: 2 de 4 pasan ───────┐ │
│ │ 1 fn anadir_herramienta(mochila: &mut Str… │ │ ✓ Una mochila vacía no tiene   │ │
│ │ 2     mochila.push_str(herramienta);       │ │   herramientas                 │ │
│ │ 3 }                                        │ │ ✓ La primera herramienta va    │ │
│ │ 4                                          │ │   sin coma                     │ │
│ │ 5 fn cuantas_herramientas(mochila: &Str…   │ │ ✕ Dos herramientas, separadas  │ │
│ │ 6     if mochila.is_empty() {              │ │   por coma y espacio (oculta)  │ │
│ │ 7         0                                │ │   Se esperaba "ganzúa, lupa".  │ │
│ │ 8     } else {                             │ │   Tu función dejó              │ │
│ │ 9         mochila.matches(", ").count() + 1│ │   "ganzúalupa".                │ │
│ │10     }                                    │ │ ✕ Una herramienta de dos       │ │
│ │11 }                                        │ │   palabras... (oculta)         │ │
│ └────────────────────────────────────────────┘ └────────────────────────────────┘ │
│  { } & &mut :: -> =>      (barra de teclas de Rust, opcional)                     │
│                                                                                    │
│  Piloto: ● ámbar «Compilando...»     [ Compilar y probar ]   [ Pedir pista al Tuerto ]
│                                      [ Volver a la plantilla ]                     │
└────────────────────────────────────────────────────────────────────────────────────┘
```

| Estado | Piloto (con texto, nunca solo color) | Lo que aparece |
|---|---|---|
| Escribiendo | Apagado | Subrayados y notas al margen de `comprobar_codigo` tras 800 ms sin teclear |
| Compilando | Ámbar «Compilando...» | «Compilar y probar» deshabilitado con su texto; se puede cancelar |
| No compila | Rojo «No compila» | La ficha del Escribano con el mensaje real traducido en vivo; ✕ en el margen de cada línea con error |
| Ensayo | Ámbar «Probando 3 de 4» | Cada prueba pasa de ○ a ✓ o ✕ según termina |
| Alguna falla | Rojo «2 de 4 pruebas pasan» | La primera que falla, desplegada; de las ocultas se ve el nombre, lo esperado y lo obtenido, nunca su código |
| Todas pasan | Verde «Conforme» | Sello «Conforme. Doy fe.» y, si es la caja del distrito, **la apertura** |

Ni un error de compilación ni una prueba que falla encienden piloto (canon d.3). El borrador se
guarda solo en el equipo; «Volver a la plantilla» pide confirmación.

### 6.10.7 Mensajes del taller

Siguen la voz de la dirección creativa: qué ha pasado, por qué y cómo arreglarlo.

| Situación | Texto |
|---|---|
| No hay Rust | **No encontramos Rust en este equipo.** Para compilar hace falta instalarlo con rustup. Sigue los pasos de «Preparar el taller» y vuelve aquí: tu código se queda guardado. |
| Rust anterior a 1.85 | **Tu Rust es la versión 1.80 y el taller necesita la 1.85 o posterior** (por la edición 2024). Abre una terminal y escribe `rustup update`. |
| Falta `wasm32-wasip1` | **Falta una pieza para que tu código se ejecute aislado.** Pulsa «Preparar el taller»: ejecutará `rustup target add wasm32-wasip1` y verás lo que hace. |
| `fn main` en un reto de funciones | **En este reto no escribas `fn main`: las pruebas traen la suya.** Escribe solo las funciones de «Lo que esperan las pruebas». |
| Nombre que empieza por `__` | **Los nombres que empiezan por dos guiones bajos están reservados para las pruebas.** Cambia `__total` por otro, por ejemplo `total`. |
| Prefiltro: lectura de archivos | **Este reto no permite leer archivos del ordenador mientras compila.** Quita `include_str!` de la línea 4. |
| Prefiltro: `unsafe` | **El taller no admite `unsafe` en este reto.** No hace falta: todo lo que pide se puede hacer con Rust seguro. |
| Tiempo agotado | **Tu programa lleva 2 segundos en la prueba «...» y lo hemos parado.** Suele pasar con un bucle que nunca termina. Revisa la condición de salida de tus bucles. |
| Memoria agotada | **Tu programa ha intentado usar más de 64 MB en la prueba «...».** Suele pasar cuando un bucle añade elementos sin parar. |
| Salida demasiado larga | **Tu programa ha escrito más de 64 KB en la prueba «...».** Revisa si hay un `println!` dentro de un bucle. |
| Pánico | La inspectora: «Línea 9: `index out of bounds: the len is 3 but the index is 3`. Pediste la posición 3 de una lista de 3; las posiciones van de 0 a 2.» |
| Mensaje sin traducción | «Este mensaje todavía no está en mi archivo. Te ayudo a leerlo: la primera línea dice qué pasó; la flecha `-->`, dónde.» |
| Solución válida no prevista | **Tu solución no estaba en mis planos y funciona.** La apunto para revisarla. |

### 6.10.8 Seguridad

**Modelo de amenazas.** La regla no negociable del encargo: **nunca se compila ni se ejecuta código
de desconocidos en un servidor.** El código real solo se compila en el equipo del jugador.

| Activo | Amenaza | Probabilidad | Medida |
|---|---|---|---|
| Servidores propios (Cloudflare, VM) | Ejecutar código de desconocidos | **Eliminada por diseño** | La web es solo archivos estáticos; la VM solo sirve el juego de terminal, ya aislado con systemd |
| Equipo del jugador | Su propio código con un bucle infinito, una bomba de memoria o una salida gigante | Alta (accidental) | Límites de 6.10.5. Equivale a `cargo run`, pero más seguro |
| Equipo del jugador | Código que intenta leer archivos al compilar o al ejecutarse | Baja (es su propio código) | Prefiltro, `rustc` con entorno vacío y ejecución WASM sin carpetas ni red. Aunque se colara algo, solo se vería en su propia pantalla |
| Equipo del jugador | Contenido malicioso en un arnés | Muy baja | El contenido viene dentro del instalador firmado; **no hay distritos de la comunidad en la 1.0** |
| Equipo del jugador | Que la interfaz lance procesos | Baja | Sin *plugins* `shell` ni `fs`; solo los comandos de 6.10.3; argumentos fijados por el *backend*; CSP estricta; nunca se cargan URL remotas en la ventana |
| Actualizaciones | Instalador falsificado | Baja | `tauri-plugin-updater` con firma propia (clave privada como secreto de GitHub) y SHA-256 publicado en cada versión |
| Partida | Pérdida o corrupción | Media | Validación en Rust, escritura atómica, copias rotativas, exportación |
| Privacidad | Datos personales | Muy baja | Sin cuentas, sin analítica (U04), sin red salvo descargar el juego; el único envío a terceros es el botón explícito del Playground |
| Playground oficial | Abuso de un servicio comunitario | Ninguna | No se automatiza ninguna llamada a su API |

**Prefiltro.** Se hace sobre las fichas del *lexer* de `rustc`, que nunca falla aunque el código
esté a medio escribir; `syn` solo se usa para comprobaciones de estructura (¿hay `fn main`?).

| Se rechaza | Por qué |
|---|---|
| Los identificadores `include_str`, `include_bytes`, `include`, `option_env`, `env`, `asm`, `global_asm` y `naked_asm`, **en cualquier sitio** (también como `r#...` o en un `use`) | Leen archivos o variables al compilar, o meten ensamblador. Rechazarlos en cualquier sitio cierra el atajo `use std::include_str as leer;` |
| Las palabras clave `unsafe` y `extern` | Sin ellas no se puede saltar el sistema de tipos ni enlazar código ajeno |
| Los atributos `#[path]`, `#[link]`, `#[link_name]`, `#[link_section]`, `#[export_name]`, `#[no_mangle]` y `#[global_allocator]` | Cargan archivos o tocan el enlazado |
| `mod nombre;` sin cuerpo | Buscaría un archivo en disco |
| Atributos internos `#![...]` salvo `#![allow(...)]` | `no_std`, `recursion_limit`, `crate_type`... |
| Más de 16 KB o de 400 líneas | Límite del canon |

**Capacidades del proyecto final.** La fase 5 del Banco Central («El chivato») lee un archivo y una
variable de entorno. Es la única excepción y se declara en el reto:

```toml
[escribir.capacidades]
archivos = { "radio-policia.txt" = '''
Atención, patrulla 3.
Sospechoso en el Banco Central.
''' }
entorno = { IGNORAR_MAYUSCULAS = "1" }
```

El taller crea una carpeta temporal **nueva** con solo esos archivos (copiados del contenido del
juego, nunca del disco del jugador), la abre en WASI **de solo lectura** y pasa solo esas variables.
La fase 6 («el juego juega con tu cerradura») es un módulo WASM con entrada y salida por tuberías,
sin procesos externos (K43) [spike S10].

**Pruebas del trabajo `taller-windows` de la CI:**

| Prueba | Debe pasar |
|---|---|
| `loop {}` en la prueba 1 | Se corta en ≤ 2 s y la prueba 2 se ejecuta igual |
| `println!` de 10 MB | Se recorta a 64 KB y se informa como «salida demasiado larga» |
| `panic!` en la prueba 3 | La prueba 4 se ejecuta y su resultado llega |
| `include_str!("C:/Windows/win.ini")` y `use std::include_str as leer;` | Rechazados por el prefiltro con su mensaje |
| `vec![0u8; 1 << 30]` | Se detiene por memoria |
| Firma cambiada | Mensaje de firmas, sin enseñar líneas del arnés |
| `rustc` ausente o sin `wasm32-wasip1` | `estado_taller` lo dice bien |

### 6.10.9 Lo que la web no hace

| Se hace en la web | No se hace en la web | Por qué |
|---|---|---|
| Todos los retos cerrados (T01 a T12) y los minijuegos | Compilar o ejecutar código escrito libremente | No hay servidor que compile (prohibido) y `rustc` en el navegador es experimental |
| La caja del distrito en **montaje**: ordenar, rellenar y predecir sobre el programa completo, todo verificado en CI | Comprobar un arreglo que no esté en la lista de aceptados | Sin compilar no se puede juzgar con honradez: se trata como respuesta desconocida (6.7.8) |
| Botón «Abrir en el Playground oficial», que abre `play.rust-lang.org` en otra pestaña con el código, tras el aviso «Tu código se abrirá en play.rust-lang.org, el servicio del proyecto Rust.» | Llamar a la API del Playground desde el juego o desde un Worker propio | Su README no publica condiciones para terceros [verificado]; solo con permiso escrito. Lo que pase allí no cuenta para el juego |
| «Llévate este reto al escritorio»: exportar la partida y enlace de descarga (`/escritorio`) | Analizar sintaxis con `syn` en el navegador | Dar solo errores de sintaxis haría creer que «compila» cuando no |
| Ninguno | `rustc` en el navegador | Investigación para después de la 1.0: opcional, como beta, con descarga voluntaria de decenas de MB |

[Detalle: taller y seguridad (arquitectura)](plan/secciones/arquitectura-decision.md#5-retos-de-código-real-escritorio-web-y-seguridad)
y [taller de escritorio (motor)](plan/secciones/motor-de-retos-y-contenido.md#5-taller-de-escritorio-retos-de-código-real)

---

## 6.11 Despliegue y CI/CD

### 6.11.1 La web: Cloudflare Workers con archivos estáticos

Se usa **Workers con archivos estáticos, sin código de Worker**, y no Pages, porque Cloudflare
recomienda empezar los proyectos nuevos en Workers [verificado de forma indirecta]. Límites del plan
gratuito [verificado en la documentación]: 25 MiB por archivo y 20 000 archivos por versión. El
mayor archivo previsto ronda los 320 KB y el total, unos 1500 archivos.

**Dominio:** `revientacajas.joseardiles.online` para la versión pública. Dónde se publica el MVP es
la decisión **U05**; la recomendación del canon es `revientacajas-beta.joseardiles.online`, sin
tocar el juego de terminal hasta H2.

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
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/contenido/indice.json
  ! Cache-Control
  Cache-Control: no-cache
/arte/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/audio/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
```

El `! Cache-Control` quita la cabecera antes de volver a ponerla: en Workers, si dos reglas aplican
la misma cabecera, los valores se unen con una coma y el navegador recibe directivas
contradictorias [verificado en la documentación de Cloudflare].

**CSP de scripts.** SvelteKit arranca con un script en línea, así que la parte de scripts la genera
SvelteKit con *hashes* en una etiqueta `<meta>`
(`csp: { mode: "hash", directives: { "script-src": ["self", "wasm-unsafe-eval"], "style-src":
["self", "unsafe-inline"] } }`); la cabecera añade lo que una `<meta>` no puede expresar
(`frame-ancestors`). `'wasm-unsafe-eval'` es lo mínimo que necesita WebAssembly; los estilos en línea
se aceptan porque CodeMirror y las transiciones los inyectan (riesgo bajo frente a scripts). Cero
errores de CSP en la consola es un criterio de S7.

**Service worker** (el de SvelteKit, sin Workbox):

| Recurso | Estrategia |
|---|---|
| Interfaz, WASM, fuentes, arte de la primera pantalla | Precarga al instalar (caché por versión) |
| `/arte/*`, `/audio/*`, `/contenido/distritos/*` (con *hash*) | Caché primero; si falta, red y se guarda |
| Manifiestos e `indice.json` | Red primero; caché si no hay red |
| Limpieza | Al activar, se borran las cachés de versiones viejas y lo que ningún manifiesto nombra |

El ajuste «Guardar el juego en este equipo» descarga todo para jugar sin conexión, con el tamaño a la
vista antes de empezar («Unos 29 MB») y una barra de progreso.

### 6.11.2 La VM de Oracle y el modo clásico

**Decisión:** la VM se queda con un solo papel: servir el **modo clásico** de terminal (ttyd) en
`revientacajas-terminal.joseardiles.online`. No compila ni sirve nada del juego nuevo.

- **Por qué ese nombre** y no `terminal.revientacajas.joseardiles.online`: el certificado universal
  gratuito de Cloudflare cubre el dominio raíz y un solo nivel de subdominio [verificado].
- **Por qué no apagarla:** cuesta cero (Always Free), el modo clásico sigue siendo útil y es el final
  de la ruta de lectura. Si nadie lo usa, se apaga sin afectar al juego nuevo. Oracle puede reclamar
  instancias gratuitas inactivas: lo verifica el usuario; no es crítico.

**Migración sin perder el servicio** (la ejecuta el usuario; este plan solo la describe):

| Paso | Dónde | Qué |
|---|---|---|
| 1 | VM | Añadir a `/etc/cloudflared/config.yml` la regla `hostname: revientacajas-terminal.joseardiles.online` hacia `http://localhost:7681`, **sin quitar** la actual |
| 2 | VM | `cloudflared tunnel route dns revientacajas revientacajas-terminal.joseardiles.online` y reiniciar `cloudflared`; comprobar que el clásico abre en el nombre nuevo |
| 3 | GitHub Actions | Desplegar el Worker y probarlo en su URL `*.workers.dev` |
| 4 | Panel de Cloudflare | Borrar el registro DNS `revientacajas` que apunta al túnel (un dominio de Worker no se puede crear si existe) |
| 5 | Panel o `wrangler` | Asignar `revientacajas.joseardiles.online` al Worker (Cloudflare crea el registro y el certificado) |
| 6 | VM | Quitar la regla antigua y reiniciar `cloudflared` |
| 7 | Repositorio | Actualizar `README.md` («Juega online» y «Modo clásico») y `deploy/README.md` |

Entre los pasos 4 y 5 hay un corte de alrededor de un minuto [estimación]: mejor a una hora
tranquila. En el juego, la máquina del Tuerto (`/clasico`) reproduce el clásico con `nucleo::clasico`
y enlaza a la terminal real.

### 6.11.3 El instalador de Windows

| Aspecto | Decisión |
|---|---|
| Formato | Instalador **NSIS** (`Revientacajas_x.y.z_x64-setup.exe`) «solo para este usuario», sin permisos de administrador. MSI no en la 1.0 |
| WebView2 | `downloadBootstrapper`: Windows 10 y 11 ya lo traen; no añade peso |
| Tamaño | **≤ 60 MB** [canon, K71]: recursos ≤ 32 MB (arte de los dos modos ≈ 6 MB, solo 2x, y audio Opus ≈ 21 MB) y programa ≤ 25 MB (Tauri, wasmtime, interfaz y núcleo). Si el programa se pasa, wasmi; si los recursos se pasan, se baja la tasa del audio. **Nunca hay descargas obligatorias tras instalar**: el escritorio juega sin conexión desde el primer minuto |
| Dónde | **GitHub Releases**, creadas como **borrador**: el usuario decide cuándo publicar. La web enlaza a la última: «Descargar para Windows (necesario para el taller)» |
| Actualizaciones | `tauri-plugin-updater` con `latest.json` firmado. La clave privada va como secreto `TAURI_SIGNING_PRIVATE_KEY`, nunca en el repositorio |
| Firma de código | Sin firma hasta la 1.0 [usuario U11]: SmartScreen avisará de «editor desconocido». La página de descarga lo explica con capturas y publica el SHA-256 |
| Configuración | `identifier: "online.joseardiles.revientacajas"`, `frontendDist: "../app/build"`, `devUrl: "http://localhost:5173"`, `beforeBuildCommand: "cargo xtask web"`, CSP propia más `connect-src ipc: http://ipc.localhost`, sin `withGlobalTauri` |
| Arranque | ≤ 3 s en el equipo de referencia |
| Otras plataformas | macOS y Linux fuera de la 1.0: Tauri lo permite, pero falta probar el equivalente del Job Object |

### 6.11.4 CI/CD con GitHub Actions

**Política:** la integración continua corre sola en cada *push* y *pull request*; **el despliegue y
las publicaciones nunca son automáticos**: los lanza el usuario a mano o con una etiqueta, y el
entorno `produccion` de GitHub exige su aprobación. Los cambios se fusionan con *squash* si el
usuario lo confirma (U06).

| Archivo | Cuándo | Trabajos |
|---|---|---|
| `ci.yml` | Cada *push* a `main` y cada *pull request* | `rust` (formato, clippy, `cargo test` del juego de terminal, `cargo build --examples`, pruebas de `nucleo` y `memoria`); `contenido` (6.8.7); `web` (WASM, contenido, compilación, `svelte-check`, vitest, presupuesto, Playwright con axe en noche, día y movimiento reducido); `taller-windows` (6.10.8) |
| `web.yml` | A mano o con una etiqueta `web-v*` | Compila como `ci.yml` y despliega con `wrangler`, con aprobación |
| `escritorio.yml` | Con una etiqueta `v*` | Compila el instalador en `windows-latest` con `tauri-action` y crea la versión como borrador, con aprobación |
| `dependabot.yml` | Mensual | Actualizaciones agrupadas por ecosistema (cargo, npm, actions); las mayores (Tauri 3, TypeScript 7.1, wasmtime 52), en rama aparte |

```yaml
# .github/workflows/ci.yml (resumen; versiones de las acciones comprobadas el 16-12-2026)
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
      - run: rustup show                      # 1.100.0 + targets de rust-toolchain.toml
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --exclude revientacajas-escritorio --all-targets -- -D warnings
      - run: cargo test                       # el juego de terminal, como dice el README
      - run: cargo build --examples           # las 14 etapas siguen compilando
      - run: cargo test -p nucleo -p memoria  # lógica y motor didáctico, en segundos
  web:
    needs: rust
    runs-on: ubuntu-latest
    steps:
      # checkout, rustup show, caché, Node 24 y wasm-bindgen-cli 0.2.130, como arriba
      - run: cargo xtask web                   # wasm + contenido + npm ci + build
      - run: npm run --prefix app check        # svelte-check: tipos y accesibilidad
      - run: npm run --prefix app test         # vitest
      - run: cargo xtask presupuesto app/build
      - run: npm run --prefix app e2e          # Playwright + axe en noche, día y movimiento reducido
  taller-windows:                             # el Job Object y wasmtime solo se prueban en Windows
    needs: rust
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show
      - uses: Swatinem/rust-cache@v2
      - run: cargo test -p taller             # bucle cortado, salida recortada, include_str! rechazado
  # contenido: ver 6.8.7
```

**Secretos** (los crea el usuario en GitHub): `CLOUDFLARE_API_TOKEN` (permiso solo de Workers en la
cuenta), `CLOUDFLARE_ACCOUNT_ID` y `TAURI_SIGNING_PRIVATE_KEY`.

[Detalle: despliegue y CI/CD](plan/secciones/arquitectura-decision.md#6-despliegue-y-cicd)

---

## 6.12 Rendimiento

### 6.12.1 Presupuestos

La CI falla si se superan (`cargo xtask presupuesto` y `size-limit`). Son los del canon (d.17):

| Recurso | Cuándo se carga | Presupuesto (brotli) |
|---|---|---|
| Interfaz inicial (Svelte, rutas, tema) | Al abrir | ≤ 120 KB |
| `nucleo_web_bg.wasm` (incluye el *lexer* de `rustc` y `memoria`) | Durante la portada (precarga) | ≤ 250 KB |
| Fuentes (subconjunto latino) | Al abrir | ≤ 150 KB |
| Arte de la primera pantalla (portada, logotipo, iconos, dial) | Al abrir | ≤ 80 KB |
| **Primera pantalla jugable** | | **≤ 500 KB y ≤ 4 s en un móvil medio con 4G** |
| `indice.json` / JSON de un distrito | Al abrir / al entrar en la parada | ≤ 20 KB / ≤ 40 KB |
| Arte de una parada / audio de una parada | Al entrar / después, solo con sonido | ≤ 300 KB / ≤ 1,2 MB |
| Por tipo de caja: capa frontal + cerradura / apertura a 2x | En la primera caja de ese tipo | ≤ 25 + 60 KB / ≤ 500 KB |
| CodeMirror | Primer reto con edición | ≤ 160 KB |
| Cámara final | Al entrar en el Banco | ≤ 1,4 MB |
| three.js, Threlte y `.glb` (fase 2) | Primera caja del distrito en 3D | ≤ 250 KB + ≤ 1,5 MB |
| Web completa visitada en un modo | A lo largo del juego | ≈ 29 MB (≈ 21 MB de audio) |
| Instalador de Windows | | ≤ 60 MB |
| Arranque del escritorio | | ≤ 3 s |
| Partida guardada | | ≤ 300 KB tras un año |

### 6.12.2 Carga perezosa

- **Nada de audio en la primera pantalla** y nunca antes de un gesto del jugador.
- `fetchpriority="high"` solo para la imagen de la portada; `loading="lazy"` y `decoding="async"`
  para lo demás; `width` y `height` siempre, para que la maquetación no salte.
- El WASM se precarga mientras se ve la portada y se instancia en *streaming*.
- Cada parada se carga al entrar: primero su JSON y su arte (el plan del Jefe ya es visible con su
  arte), después el audio si el sonido está activo. La música entra cuando está descodificada;
  mientras tanto, silencio. Nunca se bloquea la pantalla.
- Con la parada actual al 50 %, se precarga en reposo (`requestIdleCallback`) el fondo de la
  siguiente, salvo que `navigator.connection.saveData` esté activo.
- Los manifiestos por parada listan archivos, *hash* y peso: si la red es lenta, la interfaz puede
  decir «Descargando El Puerto: 1,4 MB».

### 6.12.3 En ejecución

| Riesgo | Presupuesto | Medida |
|---|---|---|
| Memoria de imágenes descodificadas | ≤ 150 MiB en el pico de la apertura; ≤ 60 MiB fuera | `ImageBitmap.close()` al terminar; versión 1x en equipos con poca memoria |
| Memoria de audio | ≤ 40 MB por lugar | Capas en mono; bucles de ≤ 40 s; música simple si `deviceMemory ≤ 2` |
| Descodificación de la apertura | Terminada antes de 1300 ms tras «Girar la manivela» | Empieza al entrar en la caja (medido: 156 ms a 2x en escritorio) |
| Animación | 60 fps en un portátil modesto | Solo se animan `transform` y `opacity`; nada de `filter: blur()` sobre imágenes grandes (el desenfoque va horneado en el render) |
| Láminas | 60 fps al avanzar un paso (S3) | Los pasos llegan ya calculados; ir hacia atrás es elegir el paso anterior, no deshacer |
| Núcleo | Respuesta de `despachar` imperceptible | Crates puros probados en nativo; el JSON del distrito se carga una vez |

[Detalle: presupuestos de arte y audio](plan/secciones/arte-y-audio-produccion.md#6-presupuesto-de-tamaño-y-rendimiento)
y [presupuestos técnicos del canon](plan/canon.md#d17-presupuestos-técnicos)

---

## 6.13 Spikes técnicos

Antes de construir nada definitivo, la fase H0 comprueba con prototipos medibles las suposiciones
de esta arquitectura, del **11 de enero al 5 de febrero de 2027** [estimación]. Cada *spike* se tira
o se aprovecha y tiene un criterio de éxito que se puede medir. S1 a S8 son los de la arquitectura;
la hoja de ruta añade S9 a S11. Los criterios ya incorporan las decisiones del canon (instalador de
60 MB, arte de la apertura en 24 fotogramas, audio Opus).

| Spike | Qué se construye | Criterio de éxito | Si falla | Días | El usuario |
|---|---|---|---|---|---|
| **S1. Esqueleto de punta a punta** | *Workspace* con el paquete raíz intacto; `nucleo` con un reto «¿Compila?»; `nucleo-web` con `tsify`; página Svelte que lo pinta, responde y muestra el veredicto; la misma compilación dentro de Tauri | `cargo run` en la raíz sigue lanzando el juego de terminal y `cargo run --example etapa01_hola` sigue funcionando; cambiar un campo en Rust hace fallar `svelte-check`; recarga de un componente < 1 s; un cambio en Rust visible en la interfaz ≤ 10 s; WASM ≤ 250 KB brotli con el *lexer* de `rustc` dentro; Tauri arranca | Probar `ts-rs`; si sigue mal, plan B: `app/` en Leptos con los mismos crates | 2-3 | Comprueba los tiempos en su equipo |
| **S2. Taller en un Windows limpio** | `crates/taller` y su comando de Tauri, probados en **Windows Sandbox** (viene con Windows 11 Pro) con solo `rustup` y `wasm32-wasip1`, **sin** Build Tools | Compila y ejecuta un «hola»; un bucle infinito se corta en ≤ 2 s; una salida de 10 MB se recorta a 64 KB; un `panic!` en la prueba 3 no oculta la 4 y su mensaje llega entero; `include_str!("C:/Windows/win.ini")` se rechaza con mensaje claro; una bomba de memoria se detiene; **programa del instalador ≤ 25 MB**; confirmados los nombres de la API de combustible y época de wasmtime 51 | Sin Build Tools no enlaza: «Preparar el taller» guía su instalación. Programa grande: wasmi | 2-3 | **Activa y usa Windows Sandbox** |
| **S3. Motor didáctico** | `memoria` con `aplicar`, NLL y `disponer`; guiones G05-mover-string y uno de `&mut` doble; `Escenario.svelte` | Instantáneas estables; el comprobador da E0382 y E0499 donde `rustc` los da, con las mismas líneas relacionadas; la CI detecta un guion falso puesto a propósito; 60 fps en un portátil modesto; versión con movimiento reducido y halo fijo; NVDA lee la narración de cada paso | Si la animación por diferencias no basta: Motion (MIT) | 3-4 | Escucha la narración con NVDA |
| **S4. Editor** | `EditorRust` diferido con tema por variables, diagnósticos y zonas editables; `CodigoLeible` con huecos | AltGr y teclas muertas (teclados de España y Latinoamérica) en Chromium, Firefox, WebKit y WebView2; diagnóstico bien colocado en una línea con tildes; CodeMirror ≤ 160 KB brotli | Barra de teclas de Rust como red de seguridad | 2 | Prueba con su teclado español |
| **S5. Contenido** | 10 retos de todos los tipos en TOML, esquema con `schemars` y `.taplo.toml`, `xtask contenido --verificar`, forma del campo `[porque]` | VS Code autocompleta y marca un campo mal escrito (incluida la cláusula `if`/`then` por tipo); la verificación detecta 3 retos mal etiquetados a propósito (código de error equivocado, salida equivocada, «compila» falso); `insta` con ruta propia de instantáneas; tarda ≤ 2 min | Ajustar el formato **antes** de escribir el temario | 2 | Escribe un reto él mismo (peldaño 1) |
| **S6. Arte** | Un `.blend` de caja fuerte; script `bpy` que renderiza la capa frontal sin dial y la apertura en **24 fotogramas sueltos**, en noche y día (AgX); dial en SVG; opcional `.glb` con Threlte | Capa frontal ≤ 25 KB y apertura ≤ 500 KB a 2x; arte de una parada ≤ 300 KB; apertura fluida y descodificada antes de 1300 ms; (opcional) Threlte ≥ 50 fps en gráfica integrada con ≤ 250 KB de JavaScript diferido. Ya medido en parte: capa de 19 KB y apertura de 493 KB | Sin Threlte: la fase 2 se queda con imágenes | 2-3 | Aprueba el aspecto en pantalla, noche y día |
| **S7. Despliegue** | Worker en una URL `*.workers.dev` con `_headers`, CSP y *service worker* | Un enlace profundo funciona; cero errores de CSP; Lighthouse de accesibilidad ≥ 95; carga ≤ 4 s en 4G simulado; funciona sin conexión tras la primera visita; Opus en WebM suena, con AAC de respaldo en WebKit | Ajustar CSP o caché | 1 | **Crea el token de Cloudflare** y los secretos |
| **S8. Tema y accesibilidad** | Tokens del canon (d.13), `tema-inicial.js`, ajustes de modo, esmalte, texto, movimiento y contraste | Sin destello de tema al recargar; texto al 200 % sin cortes; axe sin violaciones en noche y día; foco visible en todo; contrastes de `tokens.toml` comprobados en CI | Corregir tokens con la dirección creativa | 1-2 | Revisa los dos modos en su pantalla |
| **S9. Pruebas del escritorio de extremo a extremo** | Tres pruebas de humo sobre la aplicación Tauri real: arranca, carga una partida, abre el taller y compila «hola» (Playwright por CDP con el puerto de depuración solo en depuración, o `tauri-driver`); y la verificación del *plugin* de notificaciones para U17 | Las 3 pruebas pasan 5 veces seguidas en `windows-latest`; la compilación de publicación **no** abre el puerto de depuración | Humo manual con lista de comprobación | 1-2 | Ninguno |
| **S10. Taller ampliado** | `rustc --test` hacia `wasm32-wasip1` con una instancia por prueba; `#[should_panic]` en un objetivo que aborta; carpeta de solo lectura con un archivo y una variable fijada (fase 5); «tu cerradura» como módulo WASM con tuberías (fase 6); `examples/etapa05_azar.rs` (usa `rand`) compilado a `wasm32-wasip1` sin red | Todo funciona en Windows Sandbox sin Build Tools; abrir `C:\Windows\win.ini` desde el programa da error de permiso; el programa del instalador sigue ≤ 25 MB con `rand` incluida | Los encargos T14 se posponen (U12, opción C); fases 5 y 6 en montaje | 2-3 | Usa Windows Sandbox |
| **S11. Regresión visual y tipografía** | Capturas de Playwright de una lámina y dos pantallas, en la imagen oficial de Playwright, con las fuentes propias en `woff2` | La misma captura 10 veces seguidas da 0 píxeles de diferencia; fuentes ≤ 150 KB brotli; `0` y `O` distinguibles a 16 px en Recursive | Instancias estáticas de Recursive; tolerancia de píxeles | 1-2 | Aprueba la tipografía en pantalla |

**Regla de decisión:** si fallan **S1** o **S2** sin arreglo razonable, o dos cualesquiera de los
demás, se reabre la decisión de arquitectura con los datos medidos. El resultado se recoge en un
informe de *spikes* (propuesto: `docs/plan/spikes/informe.md`) con cada criterio medido.

| Semana | Núcleo | Interfaz | Taller | Arte técnico | QA y web |
|---|---|---|---|---|---|
| 1 (11-15 ene.) | S1 (núcleo y fachada) | S1 (aplicación) y S8 | Ninguno | S6 (materiales) | CI base |
| 2 (18-22 ene.) | S3 (`memoria`) | S3 (escenario) y S4 | S2 | S6 (dial y apertura) | Ninguno |
| 3 (25-29 ene.) | S5 (`xtask`) | S4 (cierre) | S2 (cierre) | S6 (cierre) | S7 |
| 4 (1-5 feb.) | Informe | S11 | S10 | Ninguno | S9 |

**Después de los spikes**, el orden técnico de construcción es: rebanada vertical (paradas 0 a 2,
la cerradura completa, ajustes de modo y movimiento, guardado, apertura con imágenes, web
publicada); el corazón de Rust (paradas 3 a 6, motor didáctico completo y minijuegos, taller e
instalador); el temario completo con el repaso y «Ver cómo está hecho»; y el pulido (auditoría con
NVDA, rendimiento en móvil, firma si procede). Las fechas están en el capítulo de la hoja de ruta.

[Detalle: spikes de la arquitectura](plan/secciones/arquitectura-decision.md#7-riesgos-mitigaciones-y-spikes-iniciales)
y [fase H0 de la hoja de ruta](plan/secciones/hoja-de-ruta.md#31-h0-fase-0-spikes)

---

## 6.14 Riesgos técnicos

| # | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| R1 | **Dos lenguajes para un principiante** en solitario: más herramientas y cambios de contexto | Alta | Medio | Frontera única y estrecha (`despachar`); tipos generados; la interfaz no contiene reglas; seis peldaños de contribución antes de tocar TypeScript |
| R2 | **Contenido que enseña algo falso** (respuesta mal marcada, guion que contradice al compilador) | Media | **Alto** | `xtask contenido --verificar` con `rustc` real en cada cambio; triple coherencia de guiones; instantáneas al actualizar Rust; ningún mensaje ni salida se escribe a mano |
| R3 | **El comprobador de juguete se equivoca** en un caso no previsto | Media | Alto | Solo se usa con guiones escritos a mano y contrastados con `rustc`; modela NLL; `proptest`; lo que no modela no se puede escribir |
| R4 | **Ambición visual** que retrasa lo pedagógico (3D, arte, sonido) | Alta | Alto | Un solo momento audaz; imágenes prerenderizadas en la fase 1 y 3D en tiempo real solo en la fase 2; «aprender va antes que adornar» |
| R5 | **Frontera Rust-TypeScript con fricción** (enums de `tsify`, `serde-wasm-bindgen` sin versiones nuevas desde 2024) | Media | Medio | S1; alternativa `ts-rs`; plan B Leptos solo para `app/` |
| R6 | **Cambios del ecosistema JavaScript** (SvelteKit 3 recién salido, TypeScript 7) | Media | Bajo-medio | Versiones fijadas con *lockfile*; TypeScript 6.0.3 hasta que Kit acepte la 7.1; actualizaciones agrupadas y en rama |
| R7 | **El taller no funciona en un Windows sin Build Tools** | Baja | Medio | S2 en Windows Sandbox; si falla, «Preparar el taller» guía la instalación |
| R8 | **Seguridad del taller** (fallo en el prefiltro o en los límites) | Baja | Medio | Ejecución WASM sin capacidades; pruebas en `taller-windows`; sin contenido de terceros en la 1.0 |
| R9 | **Instalador grande** | Media | Bajo | Presupuesto de 60 MB con dos sub-presupuestos (K71); wasmi como reserva; audio de escritorio a menor tasa si hace falta |
| R10 | **Pérdida de la partida en el navegador** | Media | Medio | `storage.persist()`, aviso visible en modo privado, exportación en un clic, copias antes de migrar |
| R11 | **CSP que rompe el arranque** de SvelteKit o los estilos de CodeMirror | Media | Bajo | Modo `hash` de SvelteKit; S7 sin errores de consola |
| R12 | **SmartScreen asusta** con el instalador sin firmar | Alta | Bajo | Explicación con capturas en la página de descarga, SHA-256; firma cuando compense (U11) |
| R13 | **El proyecto final o los encargos chocan con el *sandbox*** (archivos, variables de entorno, `rand`, `should_panic`) | Media | Medio | S10; carpeta de solo lectura; tuberías; posponer T14 (U12) |
| R14 | **Rendimiento en móviles modestos** | Media | Medio | Presupuestos en CI; imágenes en vez de 3D en móvil; solo `transform` y `opacity`; versión 1x con poca memoria |
| R15 | **El repositorio no declara licencia** | Segura | Bajo | Decisión U01 antes de aceptar contribuciones (recomendada: código MIT o Apache-2.0 y contenido CC BY-SA 4.0); fuentes OFL y sonidos listados en `/creditos` |
| R16 | **La IA inventa un comportamiento de Rust** al redactar retos | Media | **Alto** | Todo lo que se puede compilar se compila; las opciones en lenguaje natural exigen guion o revisión humana; nada pasa a `revisado` sin jugarlo |
| R17 | **Fatiga de revisión**: aceptar instantáneas sin mirar | Media | Alto | Clases A a F; las A a D se revisan una a una; las F se muestrean |
| R18 | **Regresión visual inestable** (falsos positivos) | Media | Medio | S11; imagen oficial de Playwright; fuentes propias; tolerancias por tipo |
| R19 | **Las fuentes superan su presupuesto** (Recursive variable con 5 ejes) | Media | Bajo | S11; instancias estáticas o ejes recortados |
| R20 | **Un cambio de versión de Rust invalida muchos retos** | Baja por trimestre | Medio | Versión fijada; revisión trimestral en rama aparte con las clases de 6.8.8; los `id` no cambian |

---

## 6.15 Pendientes de este capítulo

**Decisiones del usuario que afectan a la técnica** (canon f.1):

| Id | Qué falta decidir | Qué bloquea aquí |
|---|---|---|
| U01 | Licencia del código y del contenido | Archivos `LICENSE-*`, contribuciones y la firma gratuita de SignPath (exige licencia libre) |
| U04 | Telemetría o datos de uso | Si se elige la opción (b), habría un Worker con base de datos, consentimiento y política de privacidad; con (a), ninguna red salvo descargar el juego |
| U05 | Dónde se publica el MVP | Dominio del primer despliegue (`wrangler.jsonc`) |
| U06 | *Squash* o *merge* | Configuración del repositorio |
| U11 | Firma del instalador | Configuración de `escritorio.yml` y página de descarga (al cerrar H4) |
| U12 | Encargos del taller con las etapas de `examples/` | Tipo T14 completo; depende de S10 |
| U17 | Recordatorio de repaso en escritorio | *Plugin* de notificaciones de Tauri; se verifica en S9 |

**Pendientes técnicos que se cierran en los spikes:**

1. Nombres exactos de la API de wasmtime 51 para combustible, época y código de salida de un
   proceso WASI (S2).
2. Que el mensaje de pánico llegue entero a la salida de error antes de la trampa en WASM, y que
   libtest funcione con `--exact` en `wasm32-wasip1` (S2 y S10).
3. Que `ra-ap-rustc_lexer` quepa en el presupuesto de 250 KB del WASM (S1).
4. Que Even Better TOML respete las cláusulas `if`/`then` del esquema y que `insta` acepte una ruta
   propia de instantáneas (S5).
5. La forma final del campo `[porque]` de los retos de elegir, que este capítulo propone como
   `razones` con una correcta y malentendidos (S5).
6. Que `taller` compile en Linux con el Job Object detrás de `cfg(windows)`, para ejecutar en WASM
   dentro de la CI.

**Propuestas de este capítulo que deben confirmarse:**

7. `tokens.toml` como fuente única de los tokens, con `cargo xtask tokens` y comprobación de
   contrastes en CI (6.5.8).
8. Nombre y valores del atributo `data-daltonismo` (6.5.8).
9. Nombres de carpetas y archivos que siguen al canon: `plan.md` en vez de `briefing.md`,
   `caja-distrito/` en vez de `boveda/` y `app/src/lib/apertura/`; y los valores de `aspecto`
   (`hucha`, `caja_fuerte`, `caja_blindada`) frente a los nombres del arte (T02 y T03).
10. Nombres de acciones y eventos de la frontera ajustados al canon (`EmpezarCaja`,
    `PonerSilenciador`, `CajaDistritoAbierta`, `RuedaAlineada`), que se fijan en S1.

**Trabajo que queda fuera de la 1.0 o depende de otros capítulos:**

11. El reparto exacto de los 555 retos en ranuras y su `id` definitivo (temario y sistemas).
12. Las escenas de la fase 3 (cinta transportadora, apartado y telegrama, organigrama) y sus
    operaciones.
13. Las URL de cada sección del Libro en español: se comprueban a mano, porque la web de la
    traducción bloquea las peticiones automáticas.
14. macOS y Linux, sincronización en la nube, distritos de la comunidad y `rustc` en el navegador:
    después de la 1.0.
15. Las secciones de origen deben aplicar los cambios del canon que este capítulo ya incorpora
    (arquitectura: K11, K27, K49, K50, K53, K59, K71 a K76; motor: K09, K10, K19, K31, K32, K73).

