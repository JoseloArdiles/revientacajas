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
- **[canon]** y **[usuario Uxx]**: decisión del canon o del usuario. U01 a U06 están decididas
  desde el 16-12-2026 (7.12); las demás siguen pendientes.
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
| Worker | Programa pequeño que Cloudflare ejecuta en sus servidores al recibir una petición. Aquí hay dos: el de la web, que solo sirve archivos, y el de los datos de uso, que solo recibe JSON con tipos cerrados (6.11.6). Ninguno compila ni ejecuta código de nadie. |
| D1 | La base de datos (SQLite) de Cloudflare donde el Worker de datos guarda los hechos que alguien decide compartir (6.11.6). |
| URL de versión | Dirección de prueba de `workers.dev` con un alias (`candidata`, `pr-12`). Solo se enciende para pruebas técnicas sin personas y se trata como pública; sin Cloudflare Access [usuario FP14]; nunca el dominio principal (6.11.5). |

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
| Web | Archivos estáticos en Cloudflare Workers, en `revientacajas.joseardiles.online` desde el MVP (H1) [usuario U05]. **No compila código de nadie.** Los datos de uso que alguien decide compartir van a un Worker aparte que solo recibe JSON con tipos cerrados [usuario U04] (6.11.6). |
| VM de Oracle | Sirve solo el modo clásico de terminal, en `revientacajas-terminal.joseardiles.online` desde el cierre de H1a; hasta el día de publicar la `v0.1.0` lo sirve también el dominio principal (6.11.5) [usuario U05]. Nunca compila código. |
| Escritorio | Instalador NSIS de Tauri (por usuario, sin administrador) en GitHub Releases, con actualizaciones firmadas. **Hasta 60 MB** [canon, K71]. |
| Plan B | Reescribir solo `app/` con Leptos si la frontera Rust-TypeScript fuera inmanejable; los crates y el contenido no cambian. No hace falta: S1 superó la frontera [verificado en S1]. |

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
  subgraph VM["VM de Oracle (revientacajas-terminal)"]
    K["Modo clásico de terminal (ttyd)"]
  end
  subgraph DAT["Cloudflare: Worker aparte"]
    DU["Datos de uso + D1<br/>solo si la persona los comparte"]
  end
  T --> V --> J
  J -->|"Cloudflare Workers<br/>(solo archivos)"| W
  J -->|"instalador NSIS"| E
  E --> TA
  W -.->|"enlace"| K
  W -.->|"/datos/* (mismo origen)"| DU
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
| CA1 | Riqueza de la interfaz, animación y sensación de juego | 12 | Es lo primero que pidió el usuario: menús, barras, insignias, detalles. |
| CA2 | Visualizaciones didácticas (propiedad, préstamos, pila y montículo, *lifetimes*) | 12 | Es el corazón pedagógico: «explicaciones visuales». |
| CA3 | Editor de código | 8 | Imprescindible para huecos, arreglos y el taller, aunque el 80-90 % de los retos no necesita un editor completo. |
| CA4 | Web y escritorio | 10 | La web da alcance; el escritorio es el único sitio donde se compila código real. |
| CA5 | Velocidad hasta un MVP bonito | 14 | Una sola persona que aprende, con ayuda de IA: ver algo bonito pronto mantiene vivo el proyecto. |
| CA6 | Mantenibilidad durante 2 o 3 años | 10 | Rotura de APIs, dependencias, facilidad para encontrar ayuda. |
| CA7 | Valor pedagógico de la arquitectura | 10 | Solo lo que cambia entre opciones: que el propio código del juego sea Rust legible. |
| CA8 | Accesibilidad | 10 | Público principiante: contraste, teclado, lector de pantalla, movimiento reducido. |
| CA9 | Rendimiento y tamaño | 6 | Importa en móvil y en la primera visita; ninguna opción es inviable. |
| CA10 | Riesgo técnico (10 = mínimo) | 8 | Probabilidad de quedarse atascado o de tener que rehacer. |

CA7 no pesa el doble porque el encargo es **un videojuego que enseñe Rust**, «no un juego que solo
esté hecho en Rust».

### 6.2.2 Puntuaciones y totales

| Criterio (peso) | A. Leptos + Tauri | B. Bevy + egui | C. Svelte + núcleo Rust + Tauri | Lo que decidió la nota |
|---|---|---|---|---|
| CA1 Interfaz (12) | 8 | 7 | **9** | C tiene el ecosistema más maduro para interfaces animadas (transiciones de Svelte, bits-ui, Threlte para el 3D puntual). B se siente más «videojuego», pero menús, listas y texto largo cuestan mucho más. |
| CA2 Láminas (12) | **9** | 8 | **9** | A trae la mejor ingeniería del modelo (`Escena`/`Operacion` con comprobador de juguete). C la iguala al adoptarla dentro del núcleo. En B el texto vive en un lienzo que no se amplía ni lee un lector de pantalla. |
| CA3 Editor (8) | 7 | 4 | **9** | CodeMirror 6 nativo en C. En B, egui va dos versiones por detrás [verificado] y hay riesgo con AltGr y las teclas muertas del teclado español. |
| CA4 Web y escritorio (10) | **9** | 6 | **9** | La misma compilación en el navegador y en WebView2. B pesa varios MB y exige WebGL2. |
| CA5 Velocidad (14) | 5 | 3 | **8** | Vite recarga un componente en menos de un segundo sin perder el estado; A recompila de 4 a 15 s por retoque [estimación]; B, de 20 a 60 s. |
| CA6 Mantenibilidad (10) | **7** | 5 | **7** | Leptos va por la 0.8 con la 0.9 en RC [verificado]; Bevy rompe su API cada pocos meses; C tiene dos ecosistemas que actualizar. |
| CA7 Pedagogía (10) | **9** | 8 | 6 | En C la interfaz es TypeScript; el Rust «de libro» está en los crates puros, que se pueden leer desde el juego. |
| CA8 Accesibilidad (10) | **9** | 3 | **9** | DOM semántico en A y C. AccessKit no tiene adaptador web oficial [verificado], así que el lienzo de B es una caja negra. |
| CA9 Rendimiento (6) | 7 | 4 | **8** | C: primera pantalla útil por debajo de 500 KB con código dividido por ruta. |
| CA10 Riesgo (8) | 6 | 4 | **7** | C: piezas estables y muy usadas; resta por dos ecosistemas y SvelteKit 3 recién salido. |
| **Total ponderado** | **7,60** | **5,30** | **8,14** | |

La opción elegida, **C+** (C con el motor didáctico de A dentro del núcleo), sube CA7 a 7 y baja un
poco CA5 por el trabajo extra en Rust: total estimado **8,17**.

### 6.2.3 ¿Aguanta si cambian las prioridades?

| Escenario | Cambios de peso | A | B | C | Gana |
|---|---|---|---|---|---|
| Base | Ninguno | 7,60 | 5,30 | **8,14** | C |
| «Todo en Rust» | CA7 de 10 a 20; CA5 de 14 a 7; CA9 de 6 a 3 | **7,94** | 5,77 | **7,94** | Empate A y C |
| «Sensación de videojuego» | CA1 a 24; CA2 a 14; CA3 a 4; CA8 a 4; CA9 a 2 | 7,64 | 5,80 | **8,18** | C |
| «MVP rápido» | CA5 a 24; CA6 a 5; CA7 a 5 | 7,30 | 4,95 | **8,29** | C |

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
| `serde`, `serde_json` | 1.0.230, 1.0.157 | Todos | **Escribir** partidas y contenido compilado, y leer los TOML en `xtask`. En la web, leer es cosa de `crates/json` (5.14.1) | P |
| `thiserror` | 2.0.21 | `nucleo` | Errores con mensajes en español | P |
| `ra-ap-rustc_lexer` | **=0.190.0** (exacta: no promete estabilidad) | `nucleo` | El *lexer* real de `rustc` para comparar respuestas por fichas. Se importa con otro nombre: `rustc_lexer = { package = "ra-ap-rustc_lexer", version = "=0.190.0" }`. Ya existe la 0.191.0; se sigue en la fijada [verificado en S1] | V |
| `wasm-bindgen` y `wasm-bindgen-cli` | **=0.2.130** (tienen que coincidir) | `nucleo-web` | Exportar el núcleo a JavaScript | V |
| `tsify` | 0.5.8 (reserva: `ts-rs` 12.0.1) | `nucleo-web` | Tipos TypeScript generados desde Rust. En la frontera se usa `Ts<T>` y no `into_wasm_abi` ni `from_wasm_abi`, desaconsejados en la 0.5.8: si la conversión falla, pierden memoria del WASM; con `Ts<T>` el error llega como un `Result` normal [verificado en S1] | V |
| `js-sys` | 0.3.107 | `nucleo-web` | `JSON.stringify` de lo que llega. Lo que cruza la frontera va como texto JSON, y lo lee el mismo lector que el contenido (6.12.1). Sustituye a `serde-wasm-bindgen`, que era un segundo lector entero: 10 KB menos | V |
| `console_error_panic_hook` | 0.1.7 | `nucleo-web` | Pánicos legibles en la consola | P |
| `toml`, `pulldown-cmark`, `schemars` | 1.2.3, 0.13.6, 1.2.3 | `xtask` | Leer el contenido, el Markdown del plan del Jefe y generar el esquema JSON (del borrador 7, el que mejor entiende Taplo; `schemars` genera el 2020-12 si no se le dice nada) [verificado en S5] | V, P, V |
| `syn` | 3.0.10 | `taller` (nativo) | Comprobaciones de estructura del código del jugador y arnés de sus `#[test]` (6.10.4). Sin las *features* por defecto y con `features = ["full", "parsing"]`, más `proc-macro2` 1.0.107 con `span-locations` para tener bytes, líneas y columnas. Después de leer cada código hay que llamar a `proc_macro2::extra::invalidate_current_thread_spans()`: si no, guarda una copia de cada uno mientras la app esté abierta [verificado en S10] | V |
| `tauri` | **2.13.1** (la 3.0 está en alfa desde septiembre de 2026; `3.0.0-alpha.7`, 13-12-2026). Punto de decisión al empezar H2, antes de ES02 a ES04: «Tauri 2.x o 3.0 estable», para no migrar dos veces | `escritorio` | Aplicación de escritorio. Su compañera de compilación, `tauri-build`, va por la **2.8.1** [verificado en S1] | V |
| `tauri-plugin-updater`, `-dialog`, `-window-state`, `-single-instance` | 2.14.1, 2.9.0, 2.5.1, 2.5.5 | `escritorio` | Actualizaciones firmadas, exportar e importar, recordar la ventana, evitar dos copias pisándose la partida | P |
| `reqwest` | 0.13.5 | `escritorio` (solo con la *feature* `datos-uso`) | Enviar los datos de uso desde el programa, con el TLS de Windows (`native-tls`): así no entra otra biblioteca de criptografía (6.11.6) | V |
| `tauri-plugin-opener` | 2.7.3 (pide `tauri ^2.12`) [verificado en S9] | `escritorio` | Abrir enlaces externos en el navegador del sistema (el Libro, el Playground, GitHub, rustup.rs), con un permiso limitado a esas direcciones (6.10.3) | V |
| `tauri-plugin-notification` | 2.8.1 [verificado en S9] | `escritorio` (solo si U17 lo pide) | El recordatorio de repaso. En escritorio no programa avisos: ignora `schedule` (U17, 7.12.3). Este *plugin* y el anterior tienen ya una 3.0 en alfa, como Tauri | V |
| `wasmtime`, `wasmtime-wasi` | **`~48.0`** (hoy 48.0.11), la versión con soporte largo (LTS) | `taller` | Ejecutar aislado el programa del jugador. wasmtime saca una versión mayor cada mes y solo da parches a las dos últimas, salvo las LTS (una de cada 12, con 24 meses de soporte): con la 51, el *sandbox* se quedaría sin parches hacia febrero de 2027. Tarea con fecha: saltar a la siguiente LTS, la 60, prevista hacia agosto de 2027. Dependabot solo propone parches dentro de la LTS. Los nombres de la API de la 48 están en 6.10.5 [verificado en S2]. `wasmtime-wasi` va con la *feature* `p1`, que arrastra `component-model` y `async` de wasmtime; aun así el programa cabe | V |
| `wasmi`, `wasmi_wasi` | 2.0.6 | `taller` (reserva) | Intérprete más ligero si el programa del instalador pasa de 25 MB | V |
| `windows-sys` | 0.61.2 | `taller` (solo Windows) | Job Object de Windows: memoria total, número de procesos, matar al cerrar. Son unas 40 líneas de `unsafe` revisadas en `compilar.rs`. Sustituye a `win32job` 2.1, que no permite limitar la memoria del trabajo ni el número de procesos [verificado en S2] | V |
| `tempfile`, `regex` | 3.27.0, 1.13.2 | `taller`, `xtask` | Carpeta temporal por compilación; traducción en vivo de las fichas del Escribano y formas de los identificadores (6.6.2) [verificado en S5] | V |
| `insta`, `proptest`, `wasm-bindgen-test` | 1.49.0, 1.12.0, 0.3.80 | Pruebas y `xtask` | Instantáneas (también las del contenido, 6.8.6), propiedades del comprobador de préstamos, pruebas de la fachada. La herramienta `cargo-insta` 1.49.0 se instala aparte [verificado en S5] | V, V, P |
| `worker` (`workers-rs`), `worker-build` | **=0.9.0**, 0.9 [verificado en S12] | `servicios/datos` | El Worker de datos de uso en Rust, con enlace a D1 (*feature* `d1`) [usuario U04] (6.11.6) | V |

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
| `@codemirror/view`, `@codemirror/state`, `@codemirror/commands`, `@codemirror/language` | 6.44.3, 6.7.6, 6.11.2, 6.13.1 | Editor. Sin el paquete `codemirror`: su `basicSetup` arrastra búsqueda, plegado y autocompletado que no se usan [verificado en S4] | V |
| `@codemirror/lang-rust`, `@lezer/rust`, `@lezer/highlight` | 6.0.2, 1.0.3, 1.2.5 | Gramática de Rust y resaltado estático con la misma gramática | V, P, P |
| `@codemirror/lint`, `@codemirror/autocomplete` | 6.9.8, 6.20.4 | Diagnósticos y cierre de paréntesis | P |
| `bits-ui` | 2.24.1 | Diálogos, pestañas, deslizadores e interruptores accesibles sin estilo impuesto | V |
| `idb-keyval` | 6.3.0 | Partidas en IndexedDB | P |
| `@tauri-apps/api`, `@tauri-apps/cli`, `@tauri-apps/plugin-opener` | 2.13.0, 2.13.1, 2.7.3 | Puente y herramienta de Tauri; abrir enlaces externos [verificado en S9] | V |
| `three`, `@threlte/core`, `@threlte/extras` | 0.187.0, 8.7.0, 9.25.1 | **Solo fase 2**: la puerta 3D en tiempo real | V |
| `vitest`, `@testing-library/svelte` | 5.1.2, 5.4.2 | Pruebas de componentes | P |
| `@playwright/test`, `@axe-core/playwright` | 1.66.0, 4.14.1 | Recorridos de extremo a extremo y accesibilidad | V |
| `@types/node` | 24.19.5 | Tipos para la configuración de Playwright [verificado en S4] | V |
| `size-limit`, `wrangler` | 14.3.0, 4.173.1 | Presupuesto de tamaño; despliegue en Cloudflare | P, V |

**SvelteKit 3 cambia dos cosas** [verificado en S1]: `src/lib` se importa con `#lib/...` (*subpath
imports* de Node: `"imports": { "#lib/*": "./src/lib/*" }` en `app/package.json`) y ya no con
`$lib`, y la configuración va dentro de `sveltekit({...})` en `vite.config.ts`, sin
`svelte.config.js`.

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
| `cargo xtask wasm` | `cargo build -p nucleo-web -p laminas-web --target wasm32-unknown-unknown --profile wasm` (6.4.2), después `wasm-bindgen --target web` y `wasm-opt -Oz` (solo en publicación); deja el resultado en `app/src/lib/nucleo/generado/`. `wasm-opt` todavía no está instalado: sin él el WASM ya cabe de sobra [medido en S1], y su ahorro se medirá cuando entre en la compilación de publicación. Después escribe el JSON del contenido, igual que `cargo xtask contenido`, y el código de «Ver cómo está hecho» (6.5.11): sin ellos, la interfaz no se puede compilar ni probar |
| `cargo xtask contenido [--verificar] [--publicacion]` | Valida y compila `contenido/` a JSON; con `--verificar`, contrasta cada programa con `rustc` (6.8). Por defecto salen también los borradores, que hacen falta en `/dev` y en las pruebas; con `--publicacion`, solo lo publicado (7.8.1) |
| `cargo xtask esquema` | Genera los esquemas JSON del contenido (retos, distritos y catálogos) para que VS Code valide y autocomplete |
| `cargo xtask tokens` | Genera `tokens.css` desde `tokens.toml` y comprueba los contrastes declarados (6.5.8) [propuesta de este capítulo] |
| `cargo xtask arte render`, `convertir` y `comprobar` | Lanza Blender sin ventana y prepara las imágenes, solo si algo ha cambiado (con `--simular` dice qué haría y por qué); la última mira lo ya publicado, sin Blender (5.10.9) |
| `cargo xtask sonidos [--comprobar]` | Genera lo que lee el motor de sonido desde `contenido/sonidos.toml` (5.13.3) |
| `cargo xtask creditos [--comprobar] [--publicacion]` | Comprueba que cada archivo que se publica tiene dueño y una licencia aceptada, y genera `CREDITS.md` y los datos de la pantalla Créditos (5.13.9) |
| `cargo xtask web [--perfil publicacion\|desarrollo] [--con-datos-de-uso]` | La web entera, y se para en lo primero que falla: licencias, WASM, contenido, interfaz y presupuesto; es el `beforeBuildCommand` de Tauri. De serie compila lo que se publica, solo con los distritos terminados; con `--perfil desarrollo`, también los borradores y las páginas `/dev`, para las URL de versión (6.11.5) [usuario U05]. El perfil `desarrollo` es un `--mode` de Vite distinto de `production`: las rutas `/dev/...` responden 404 cuando `import.meta.env.MODE` es `production` (las pruebas compilan con `vite build --mode pruebas`) [verificado en S4] |
| `cargo xtask presupuesto [--con-datos-de-uso]` | Mide la web ya compilada (`app/build`) y falla si algo supera su presupuesto (6.12.1 y 5.14.4), si alguna página carga CodeMirror nada más abrirse o si los datos de uso están donde no deben (6.11.6). Avisa desde el 80 % |
| `cargo xtask version [X.Y.Z]` | Dice la versión del juego o la cambia (7.8.4) |
| `cargo xtask datos informe`, `exportar`, `retencion` y `purgar` | Datos de uso [usuario U04]: informe semanal o de hito solo con agregados, exportación fuera del repositorio, comprobación de la retención y borrado de un día de basura; las lanzas tú, y la sesión de `wrangler` dura lo que la orden (6.11.6) |
| `cargo xtask diario analizar ARCHIVO` | Las mismas métricas sobre un diario de sesión exportado (7.6.8) |
| `bacon` o `watchexec` | Recompila el WASM al guardar un `.rs` durante el desarrollo |

Preparación del equipo de desarrollo, una sola vez. Desde rustup 1.28, `rustup show` ya no instala
la toolchain activa; la instala `rustup toolchain install` sin argumentos, que lee
`rust-toolchain.toml`:

```powershell
rustup toolchain install          # lee rust-toolchain.toml: instala 1.100.0 y sus targets
rustup show                       # solo comprueba qué toolchain está activa
rustup component add rustfmt clippy
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install tauri-cli --version "^2.13" --locked
npm ci --ignore-scripts --prefix app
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
├─ rust-toolchain.toml        # 1.100.0 + wasm32-unknown-unknown + wasm32-wasip1 (rustfmt y clippy, aparte: 6.4.2)
├─ .cargo/config.toml         # alias: xtask = "run -p xtask --"
├─ .taplo.toml                # asocia cada TOML con su esquema en Linux y macOS (en Windows no: 6.6.1)
├─ .gitattributes             # eol=lf en contenido/** (un autor en Windows no mete \r\n)
├─ README.md                  # el día de publicar la v0.1.0: «Juega» y «Modo clásico» [usuario U05]
├─ CONTRIBUIR.md              # escalera de contribución (6.5.11)
├─ LICENSE-MIT                # el código: «MIT o Apache-2.0», a elección de quien lo usa [usuario U01]
├─ LICENSE-APACHE             # (tarea FP5)
│
├─ src/                       # JUEGO DE TERMINAL: intacto (modo clásico)
├─ examples/                  # ETAPAS 01-14: intactas (ruta de lectura)
│
├─ crates/
│  ├─ nucleo/                 # Rust puro: Partida, evaluar, dominio, economía, insignias,
│  │                          # pistas, repaso, tipos de contenido, clasico (pistas #, ~, .)
│  ├─ memoria/                # motor didáctico: Escena, Operacion, comprobador de juguete, disponer
│  ├─ json/                   # leer JSON ocupando poco en el WASM (5.14.1)
│  ├─ nucleo-web/             # fachada wasm-bindgen + tsify de las reglas del juego
│  ├─ laminas-web/            # fachada de `memoria`, en su propio WASM diferido (6.12.1)
│  ├─ taller/                 # escritorio y CI: rustc → wasm32-wasip1 → wasmtime + arnés
│  └─ datos-uso/              # Rust puro: lotes y hechos sin texto libre, validar, métricas [usuario U04]
├─ xtask/                     # wasm, contenido, esquema, tokens, arte, web, presupuesto, datos
├─ servicios/
│  └─ datos/                  # Worker de datos de uso (Rust): src/, migraciones/, consultas/ [usuario U04]
│
├─ contenido/                 # lo que más crecerá; se edita sin programar (6.6)
│  ├─ distritos/05-el-puerto/{distrito.toml, plan.md, retos/, guiones/, plantillas/, caja-distrito/}
│  ├─ conceptos.toml, malentendidos.toml, glosario.toml, libro.toml
│  ├─ logros.toml             # insignias (en el código se llaman «logros»)
│  ├─ errores-rustc.toml      # fichas del Escribano
│  ├─ renombres.toml          # identificadores cambiados (para migrar partidas)
│  ├─ LICENSE                 # contenido didáctico: CC BY-SA 4.0; los fragmentos de código de los retos, con la licencia del código [usuario U01]
│  ├─ textos/privacidad.md    # política de privacidad (P37), con su versión [usuario U04]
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
│  │  ├─ datos-uso/           # proyección del diario a hechos, cola, envío, P38; solo si la compilación lo trae [usuario U04]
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
├─ arte/                      # FUENTES de arte (.blend y .svg; Git LFS solo si hace falta, 5.10.1) + scripts bpy
├─ deploy/                    # VM y ttyd (lo actual), aviso-terminal.sh, aviso.txt, comprobar-dominios.sh [usuario U05]
│  └─ cloudflare/             # wrangler.jsonc (la web, 6.11.1) y datos/wrangler.jsonc (datos de uso, 6.11.6)
├─ docs/plan/
└─ .github/workflows/{ci.yml, escritorio-pr.yml, web.yml, web-vista-previa.yml, datos.yml, escritorio.yml, sensibles.yml} y .github/dependabot.yml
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
members = ["crates/*", "xtask", "escritorio", "servicios/datos"]   # servicios/datos: confirmado en S12 (6.11.6)
# `cargo run` y `cargo test` en la raíz siguen actuando SOLO sobre el juego de terminal,
# como dice el README. Para todo lo demás: `cargo test --workspace` o `-p nombre`.
default-members = ["."]

[profile.wasm]                 # el WASM de la web: cargo build --profile wasm
inherits = "release"
lto = true                     # lto no se puede fijar para un solo paquete: por eso, un perfil propio
codegen-units = 1
opt-level = "z"                # optimizado por tamaño (presupuesto de 6.12.1)

[profile.escritorio]           # la app que se publica: tauri build -- --profile escritorio
inherits = "release"
opt-level = "s"                # el programa, 21 MB en vez de 32; el taller va igual [medido, 23-12-2026]
lto = "thin"
codegen-units = 1
strip = true
```

Más `[workspace.package]` con edición 2024 y `rust-version = "1.100"`, la misma versión que la
toolchain fijada, las dependencias compartidas (`serde`, `serde_json`) y `opt-level = 2` para las
dependencias en desarrollo, para que Tauri y wasmtime vayan fluidos.

**El Worker de datos de uso** [usuario U04]. `crates/datos-uso` entra con `crates/*`.
`servicios/datos` es miembro del *workspace*: `workers-rs` comparte `Cargo.lock` con `nucleo-web` sin
forzar otra versión de `wasm-bindgen` [verificado en S12]. También compila en nativo, así que su SQL
tiene pruebas con `cargo test`; las lanza su propio trabajo de la CI (`datos`, 6.11.4), junto con la
compilación a `wasm32-unknown-unknown`, y el trabajo `rust` no lo toca.

**Por qué no `rust-version = "1.85"`.** Con `resolver = "3"`, Cargo elige versiones de las
dependencias compatibles con el `rust-version` declarado. Probado con un *workspace* de prueba
(`rust-version = "1.85"`, wasmtime y `tauri-build`): Cargo informa «Locking 305 packages to highest
Rust 1.85 compatible versions», baja `idna_adapter`, los `icu_*`, `encoding_rs`, `plist`, `postcard`
y otros a versiones antiguas (algunas de red y de Unicode, donde importan los parches de seguridad)
y aun así añade 60 paquetes que exigen Rust 1.88 a 1.97. El 1.85 que importa es el del jugador en el
taller (la edición 2024 lo exige), y eso lo comprueba `estado_taller`, no el `Cargo.toml`. La
versión exacta para verificar el contenido se fija con `RUSTUP_TOOLCHAIN=1.100.0` en `xtask` y en la
CI (6.8.3).

**`rust-toolchain.toml`** declara solo `channel = "1.100.0"` y los dos *targets* WASM; `rustfmt` y
`clippy` los instala quien desarrolla, y en la CI los añade cada trabajo que los usa con
`rustup component add` (el de contenido necesita `rustfmt`, 6.8.7) [verificado en S5]. Así quien clona el repositorio para hacer `cargo run` del
clásico descarga lo mínimo; el README dice cuánto pesa esa primera descarga.

### 6.4.3 Convivencia con el juego de terminal y con `examples/`

| Pieza | Qué pasa | Por qué |
|---|---|---|
| `src/` (juego de terminal) | **No se toca.** Sigue compilando con `cargo run` en la raíz. | Es el final de la ruta de las 14 etapas (la etapa 14 se parece a `src/`). Convertirlo en cliente del núcleo rompería esa correspondencia. |
| `examples/etapa01..14` | **No se tocan.** `cargo run --example etapa07_struct_caja` sigue igual. CI comprueba que compilan (`cargo build --examples`). | Son la ruta de lectura del README. |
| Mecánica clásica (`#`, `~`, `.`) | Se **copia** a `nucleo::clasico`, con sus pruebas, para la taquilla de la estación y la máquina del Tuerto (`/clasico`). Duplicación pequeña e intencionada. | El terminal es un artefacto de aprendizaje congelado; el núcleo evoluciona. |
| Enlace juego-etapas | Cada `distrito.toml` declara `etapa_relacionada`; el plan del Jefe termina con «Para verlo en un programa completo: `cargo run --example etapa07_struct_caja`». Los encargos del taller (T14) trabajan sobre una copia de una etapa. | El juego nuevo y la ruta de lectura se refuerzan. |
| Despliegue del clásico | Sigue en la VM con ttyd, en `revientacajas-terminal.joseardiles.online` desde el cierre de H1a; el día de publicar la `v0.1.0`, el dominio principal pasa al juego nuevo (6.11.2 y 6.11.5) [usuario U05]. | Coste cero y sigue siendo útil. |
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
    INF["datos informe y diario analizar"]
  end
  subgraph CORE["crates puros (Rust, sin entrada ni salida)"]
    NU["nucleo: Partida, evaluar, dominio, economía, insignias, pistas, repaso"]
    ME["memoria: Escena, Operacion, comprobador de juguete, disponer"]
    DU["datos-uso: lotes y hechos sin texto libre, validar, métricas"]
  end
  subgraph WEBC["nucleo-web (wasm-bindgen + tsify)"]
    MOT["Motor: despachar(Accion, ahora) → Resultado"]
  end
  subgraph WEBL["laminas-web (wasm-bindgen + tsify), diferido"]
    MOL["MotorLaminas: guion(id, ancho), jugar(id, jugada)"]
  end
  subgraph APP["app/ (Svelte 5, TypeScript)"]
    RUT[rutas y pantallas]
    EST["estado: juego, ajustes"]
    DIR["director: eventos → animación, sonido, anuncio"]
    VIS["visual: láminas SVG + minijuegos"]
    COD["codigo: CodigoLeible + EditorRust"]
    PLA["plataforma: web o tauri"]
    DUC["datos-uso: proyección, cola, envío<br/>(solo si la partida comparte)"]
  end
  subgraph ESC["escritorio/ (Tauri 2)"]
    CMD["comandos: guardar, cargar, taller, datos de uso (H2)"]
    TAL["taller: rustc → wasip1 → wasmtime"]
  end
  subgraph SRV["servicios/datos (Cloudflare, ruta /datos/*)"]
    WD["Worker de datos: valida y guarda en D1"]
  end
  CONT --> VAL --> GEN -->|"JSON estático"| APP
  NU --> MOT
  ME --> MOL
  MOL <-->|"tipos generados"| VIS
  NU --> TAL
  MOT <-->|"tipos generados"| EST
  RUT --> EST --> DIR --> VIS
  RUT --> COD
  EST --> PLA
  PLA -.->|"invoke (solo escritorio)"| CMD --> TAL
  DU -->|"tipos generados"| DUC
  DU --> WD
  DU --> CMD
  DU --> INF
  DUC -.->|"POST /datos/v1/lotes, mismo origen<br/>(en escritorio, por el backend)"| WD
```

**Reglas de dependencias** (CI las comprueba con `cargo tree`):

- `nucleo` y `memoria` no dependen de `wasm-bindgen`, `web-sys`, `tauri` ni de entrada y salida. Se
  prueban con `cargo test` en segundos y no leen el reloj.
- `nucleo-web` y `laminas-web` son las únicas que dependen de `wasm-bindgen`. Son finas y no se conocen
  entre sí: una lleva la partida y la otra, las láminas, que no saben nada de la partida.
- `taller` depende de `nucleo` (tipos de reto e informe) y de wasmtime; no de Tauri. Compila
  también en Linux, con el Job Object de Windows detrás de `cfg(windows)`, porque la CI ejecuta en
  WASM con su mismo código (6.8.3).
- `escritorio` depende de `nucleo` y `taller`; la interfaz le habla solo por comandos declarados.
- En `app/`, **ningún componente** evalúa respuestas ni calcula botín, insignias ni errores de
  préstamo.
- `datos-uso` [usuario U04] es puro, como `nucleo`: no depende de `nucleo`, de `wasm-bindgen` ni de
  entrada y salida. Lo usan el Worker de datos (`servicios/datos`, que solo depende de `datos-uso` y
  de `worker`), el escritorio (el comando de envío, desde H2) y `xtask` (las métricas); la interfaz
  recibe sus tipos generados, como los de `nucleo` (6.11.6).

**Rutas.** SvelteKit en modo SPA (`ssr = false`) con las rutas canónicas del canon (b.8): `/`,
`/partidas`, `/bienvenida`, `/plano`, `/distrito/[id]`, `/distrito/[id]/plan`,
`/distrito/[id]/caja/[caja]/rueda/[n]`, `/distrito/[id]/lamina/[guion]`, `/llavero`, `/repaso`,
`/insignias`, `/expediente`, `/cuaderno/...`, `/ajustes/[seccion]`, `/taller` (solo escritorio),
`/escritorio` (solo web), `/mercado`, `/trastienda`, `/clasico`, `/banco`, `/privacidad` y
`/ajustes/datos/enviados` (P37 y P38, 4.11.8) [usuario U04] y, solo en desarrollo,
`/dev/galeria`, `/dev/reto/[id]` y `/dev/guion/[id]`. Las rutas `/ciudad`, `/nivel/...`,
`/archivo` y `/final` de la sección de arquitectura quedan sustituidas (K27). La ruta `/datos/` está
reservada al Worker de datos de uso: ninguna pantalla puede usarla y el *service worker* la ignora
(6.11.6).

### 6.5.2 La frontera: `despachar(Accion, ahora)` y los eventos

La interfaz y el núcleo se hablan por **una clase y pocas funciones**; todo lo demás son tipos
generados desde Rust. Es el patrón de **acciones y eventos**: la interfaz pide algo («el jugador
probó esta combinación»), el núcleo decide y devuelve qué pasó, en orden. Una lista de acciones
produce siempre la misma lista de eventos: se puede probar, registrar y reproducir una partida.

El núcleo **no tiene reloj**: cada `despachar` recibe `ahora` (minutos locales desde una época
fija) desde TypeScript. Así el día de juego, el óxido y el repaso son reproducibles con `cargo test`
(sistemas DS12, K76).

```rust
// crates/nucleo-web/src/lib.rs (esquema)
#[wasm_bindgen]
pub struct Motor { partida: nucleo::Partida, catalogo: nucleo::Catalogo }

#[wasm_bindgen]
impl Motor {
    /// Partida nueva o cargada. El índice (distritos, cajas, conceptos y Libro, sin retos) entra aquí
    /// porque una partida guardada se comprueba contra él. La semilla llega de
    /// `crypto.getRandomValues` y solo cuenta para las nuevas.
    #[wasm_bindgen(constructor)]
    pub fn new(
        indice: Option<String>,        // `indice.json`; sin él, el contenido de ejemplo
        guardada: Option<String>,
        semilla: u64,
    ) -> Result<Motor, JsError>;

    /// Retos y malentendidos de un distrito (se descarga al entrar en él).
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError>;
    /// El archivo que falta por cargar para jugar esa caja, si falta alguno.
    pub fn por_cargar(&self, caja: String) -> Option<String>;
    /// Lo mismo para cualquier acción: el repaso y el golpe del día mezclan distritos.
    pub fn falta_para(&self, accion: Accion, ahora: u32) -> Result<Option<String>, JsError>;
    /// Las insignias y los cosméticos, en su archivo: no hacen falta para jugar la primera rueda.
    pub fn coleccion_por_cargar(&self) -> Option<String>;
    pub fn cargar_coleccion(&mut self, json: &str) -> Result<(), JsError>;

    /// La única puerta para cambiar la partida.
    pub fn despachar(&mut self, accion: Accion, ahora: u32) -> Result<Resultado, JsError>;
    /// Lo que la interfaz pinta en todas partes, sin soluciones.
    pub fn vista(&self) -> VistaPartida;
    /// Lo de cada pantalla grande, que se pide al abrirla: P16, P17, P18 y P20.
    pub fn llavero(&self) -> VistaLlavero;
    pub fn expediente(&self) -> VistaExpediente;
    pub fn estuche(&self) -> VistaEstuche;
    pub fn trastienda(&self) -> VistaTrastienda;
    pub fn exportar(&self) -> String;
    /// Al abrir una guardada: ¿era de otra versión?, ¿qué cajas a medias hay que empezar de nuevo?
    pub fn migrada(&self) -> bool;
    pub fn apartadas(&self) -> Vec<String>;
}
```

```rust
// crates/laminas-web/src/lib.rs (esquema): el otro WASM, el que se descarga con la primera lámina
#[wasm_bindgen]
impl MotorLaminas {
    /// El mismo JSON de distrito que se le da a `Motor`: cada uno coge lo suyo.
    pub fn cargar_distrito(&mut self, json: &str) -> Result<(), JsError>;
    pub fn guiones(&self) -> Vec<String>;
    /// Un guion ya resuelto: cada paso con su escena, su disposición y su error si lo hay.
    pub fn guion(&self, id: &str, ancho: i32) -> Result<GuionResuelto, JsError>;
    pub fn minijuegos(&self) -> Vec<String>;
    pub fn minijuego(&self, id: &str) -> Result<FichaMinijuego, JsError>;
    /// La jugada dice dónde está cada pieza (`null`: sin colocar). No se guarda nada.
    pub fn jugar(&self, id: &str, jugada: Jugada) -> Result<VistaMinijuego, JsError>;
}
```

```rust
// crates/nucleo/src/acciones.rs (esquema; cada variante está explicada allí)
#[serde(tag = "tipo")]
pub enum Accion {
    Entrar,                                                    // abrir el juego: solo pasa el tiempo
    EmpezarCaja { parada: Parada, caja: CajaId },              // de 0 a 15, o `"banco"` (K92)
    EmpezarRonda { asunto: Asunto },                           // repaso, golpe del día, práctica...
    Dejar,                                                     // apartar lo que hay delante
    Responder { reto: RetoId, respuesta: Respuesta, seguridad: Option<Seguridad>, tiempo_ms: u32 },
    NoLoSe { reto: RetoId },
    ResponderPorque { reto: RetoId, razon: u8 },
    PedirPista { reto: RetoId },               // siempre la siguiente: estetoscopio, rayos X, chuleta
    ComprarSilenciador, PonerSilenciador { caja: CajaId },
    BajarMarcha { caja: CajaId, aceptar: bool },
    TerminarRefuerzo { concepto: ConceptoId },
    ProbarCombinacion { caja: CajaId, combinacion: String },    // la taquilla de la estación
    Maquina { jugada: JugadaMaquina },                          // la máquina del Tuerto
    CambiarPerfil { perfil: Perfil }, CambiarAjustesDeJuego { ajustes: AjustesDeJuego },
    Comprar { cosmetico: CosmeticoId }, Devolver { .. }, Equipar { .. }, Quitar { .. },
    PonerTitulo { titulo: Option<LogroId> }, VerInsignias,
    RegistrarLectura { lectura: Lectura },     // ficha leída, lámina recorrida, Libro abierto...
    RegistrarExploracion { exploracion: Exploracion },
    RegistrarTaller { informe: InformeTaller },                 // solo escritorio
}

pub enum Asunto {
    Repaso { filtro: FiltroRepaso }, PuestaAlDia, GolpeDelDia, Practica { concepto: ConceptoId },
    Contrarreloj, Revision { parada: Parada }, PruebaDeAcceso { parada: Parada },
    ExamenDeAcceso { parada: Parada },
}

#[serde(tag = "tipo")]
pub enum Evento {
    ExplicacionLista { reto: RetoId, explicacion: Explicacion },  // SIEMPRE, aciertes o falles
    PreguntaPorque { reto: RetoId, razones: Vec<String> },
    RuedaAlineada { rueda: u8, alineadas: u8, total: u8 },        // cuál, cuántas van y de cuántas
    PilotoEncendido { pilotos: u8 },                              // con los 3 encendidos, ya no llega
    SilenciadorGastado { quedan: u8 },
    AlarmaGeneral { bolsa_perdida: u32 },
    RuedaEnEspera { rueda: u8, vuelve_tras: u8 },                 // no llega si vuelve en el momento
    BotinALaBolsa { monedas: u32 }, BotinCobrado { monedas: u32, prima: u32 },
    PistaAbierta { pista: VistaPista, gratis: bool },
    TanteoDetectado, RuedaMasGuiada,
    RefuerzoOfrecido { concepto: ConceptoId, guion: Option<String>, .. },  // el refuerzo de Reme
    IdeaAnotada { malentendido: String, texto: String }, IdeaCorregida { malentendido: String },
    LlaveCambia { concepto: ConceptoId, talla: Talla, dientes: u8, oxido: Oxido },
    AjusteCerraduras { parada: Parada, zona: Zona },
    CajaAbierta { caja: CajaId }, CajaDistritoAbierta { parada: Parada },  // apertura corta y completa
    PestilloRetirado { parada: Parada, dorado: bool }, PestilloDorado { parada: Parada },
    ParadaAbierta { parada: Parada }, CamaraAbierta, FinalSuperado,
    RondaTerminada { aciertos: u8, total: u8 }, AccesoAprobado { parada: Parada },
    SelloPegado { sello: u8 },
    CombinacionProbada { intento: Intento, quedan: u8 },          // la taquilla: una pista por cifra
    CombinacionRechazada { motivo: String },                      // faltan cifras...: no gasta intento
    AlarmaClasica { combinacion: Vec<u8> },
    NocheClasicaTerminada { monedas: u32, rango: u8, detenido: bool },
    OficioSube { puntos: u32, motivo: MotivoOficio }, RangoNuevo { rango: u8 },
    InsigniaConseguida { logro: LogroId },
}
```

Lo que se responde y lo que se recibe son otros dos tipos con nombre, `Respuesta` y `Explicacion`, y
lo que se pinta es `VistaReto`, que lleva todo lo necesario para responder y **nada** que diga cuál es
la respuesta (6.7.6) [NR04]. Los nombres de los tipos no se pueden repetir entre módulos de Rust: en
TypeScript van todos al mismo archivo y uno taparía al otro. `cargo xtask wasm` lo comprueba.

Los nombres siguen el canon: `CajaDistritoAbierta` y no `BovedaAbierta` (K73); `PonerSilenciador`
y no «montar» (K55); el refuerzo es de Reme (K07). La taquilla tiene su propia acción,
`ProbarCombinacion`, porque ahí no hay reto que responder ni explicación que dar. Cada variante lleva
sus campos **con nombre**: con la etiqueta `tipo`, una variante como `RegistrarLectura(Lectura)`
mezclaría en el mismo objeto dos campos `tipo`. En TypeScript, una envoltura de unas decenas de
líneas carga el WASM en *streaming* y expone `motor`. Si alguien cambia un campo en Rust y olvida
la interfaz, `svelte-check` falla en CI.

**El contenido llega en dos tiempos** [NR02]. No hay un `cargar_indice` aparte: con él existiría un
motor sin índice, y `Partida::cargar` no podría comprobar una partida guardada. La interfaz descarga
`indice.json`, crea el `Motor` con él y pinta el plano; antes de `EmpezarCaja` pregunta
`por_cargar(caja)` y, si falta un archivo, lo descarga y lo pasa a `cargar_distrito`. Si se le
olvida, el núcleo no se rompe: devuelve un error que dice qué archivo falta, y la partida se queda
como estaba. Los guiones y los minijuegos van en el mismo archivo, en `laminas`; viajan sin resolver y
los resuelve `MotorLaminas.guion(id, ancho)` al pedirlos, porque la disposición depende del ancho de la
lámina. En TypeScript, `abrirLaminas()` descarga ese WASM la primera vez y le da los distritos que el
núcleo ya tenía, sin volver a pedirlos [ME02].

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
  D->>D: InsigniaConseguida → la insignia se clava + sonido + anuncio
  E->>P: guardar(motor.exportar()), una escritura cada 500 ms como mucho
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
| `RuedaAlineada` | La rueda gira hasta alinear la muesca (240 ms, curva mecánica) | Aparece alineada | Clic de rueda | «La rueda encaja. +15 monedas a la bolsa.» |
| `PilotoEncendido` | El piloto rojo late 2 veces (500 ms por latido, K58) | Se enciende fijo | Campanilla de máquina de escribir | «Alarmas: 1 de 3.» |
| `AlarmaGeneral` | 3 latidos y la campana (o la versión elegida en Sonido) | Fijo | Timbre, campanilla suave o nada | «Alarma general. La bolsa pierde 20 monedas.» |
| `CajaDistritoAbierta` | La apertura completa (2600 ms), se salta con cualquier tecla | Cambio directo al estado abierto | Secuencia de la apertura | «Caja del distrito abierta. Pestillo 5 retirado.» |
| `InsigniaConseguida` | Escala de 0,9 a 1 y un único destello del metal | Aparece clavada | Pin y tres notas con sordina | «Insignia conseguida: Ojo de tasador.» |

Los subtítulos de sonido no van en `aria-live`: son una **banda visual** con `aria-hidden`; el
lector de pantalla recibe el texto propio de cada evento (arte, desviación 6, K75). Nada parpadea
más de 2 veces por segundo. Los textos de los anuncios son los de 4.15.4.

| Archivo de `lib/director/` | Qué hace |
|---|---|
| `puesta.ts` | Convierte los eventos del núcleo en pasos: qué se enseña, cuánto dura, qué suena y qué se anuncia. Si el núcleo añade un evento, no compila hasta decidir cómo se cuenta |
| `director.ts` | La cola: un paso detrás de otro. Saltar una animación o cambiar de pestaña no pierde ningún paso ni ningún anuncio |
| `anunciador.ts` | Las dos regiones que leen los lectores de pantalla (4.15.4) |

Una pantalla llama a `director.encolar(puesta(...))` y pinta cada paso. Tras la última rueda, la cola espera a
«Girar la manivela». Las frases con números o nombres están en `lib/textos.ts`. Falta comprobar que SvelteKit,
que pone su propia región de anuncios al cambiar de página, no lea nada dos veces.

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
| Consentimiento de los datos de uso: `datos.compartir_uso` (por defecto `no`), `datos.pregunta` y `datos.consentimiento` [usuario U04] | TypeScript | `estado/ajustes.svelte.ts` | `localStorage` (`rc.ajustes.v1`, bloque de la partida); nunca en la exportación |
| Cola de datos de uso, solo si la partida comparte (6.11.6) | TypeScript, `lib/datos-uso/` | IndexedDB, `datos-uso/cola/<partida>` | Hasta enviarse; tope de 2000 hechos o 14 días; se borra al apagar |
| Copia de lo enviado (P38) | TypeScript, `lib/datos-uso/` | IndexedDB, `datos-uso/enviados/<partida>` | 180 días |

### 6.5.6 La partida en Rust

La partida tiene versión y migraciones, y la valida Rust al cargar. Esquema recortado (el
completo, con sus invariantes y un JSON de ejemplo, está en sistemas §10.2 y §10.3):

```rust
// crates/nucleo/src/partida/mod.rs (esquema)
pub const VERSION_PARTIDA: u32 = 1;

pub struct Partida {
    version: u32,
    id: String,                                  // "p-3f9a1c2e", sale de la semilla
    perfil: Perfil,                              // alias, trato, silueta, pañuelo
    juego: AjustesDeJuego,                       // lo que cambia reglas vive aquí, en Rust
    reloj: Reloj,                                // día de juego (empieza a las 4:00)
    historia: Historia,                          // paradas, pestillos, cámara, final
    cajas: Mapa<CajaId, EstadoCaja>,             // ruedas, pilotos, bolsa: se guarda tras cada rueda
    rondas: Mapa<ClaseRonda, Ronda>,             // la última de cada clase: repaso, golpe del día...
    en_juego: Option<EnJuego>,                   // la caja o la ronda de delante: al volver, se sigue
    retos: Mapa<RetoId, HistorialReto>,          // para elegir variantes (no repetir en 14 días)
    conceptos: Mapa<ConceptoId, Llave>,          // el Leitner canónico, por llave
    malentendidos: Mapa<String, Idea>,
    economia: Economia,
    oficio: Oficio,
    sesion: Sesion,                              // cómo va la noche: para ofrecer pistas y ajustar
    cuentas: Cuentas,                            // lo que miden las insignias
    diario: Vec<DiaJugado>,
    logros: Mapa<LogroId, LogroObtenido>,
    coleccion: Coleccion,                        // cosméticos, sellos, título
    marcas: Vec<MarcaContrarreloj>,
    maquina: Maquina,                            // la máquina del Tuerto
    rng: u64,                                    // estado del generador determinista
}
```

`Mapa` es una lista ordenada con las mismas funciones que un `BTreeMap`, que ocupa mucho menos en el WASM.

Los campos son **privados**: así el compilador garantiza que solo `despachar` cambia la partida (6.5.3).
Fuera de Rust, la partida es un **texto opaco**: se guarda y se devuelve tal cual, sin pasarla por
`JSON.parse`. `rng` usa los 64 bits, y un número de JavaScript solo guarda enteros exactos hasta 2^53.

**Migraciones.** Si cambia el formato, sube `VERSION_PARTIDA`; el `struct` antiguo se queda en
`partida/guardado.rs` y una función pura lo convierte en el nuevo, con partidas reales de la versión
anterior guardadas en `crates/nucleo/pruebas/partidas/`. Nunca se borra una migración. Antes de escribir una
partida migrada se guarda la original: el motor avisa con `migrada`. Una partida de una versión **más nueva**
que el juego no se sobrescribe nunca: «Esta partida es de una versión más nueva del juego. Actualiza el
juego para abrirla.» Los identificadores de contenido que cambian se declaran en
`contenido/renombres.toml` y se cambian todos a la vez al abrir la partida. Lo que habla de contenido que ya
no existe se conserva; solo se aparta una caja a medias cuyas preguntas ya no están (`apartadas`).

**Tamaño:** como mucho 300 KB tras un año de juego diario [estimación]; hasta 6 partidas por equipo
(K70).

### 6.5.7 Persistencia en la web y en el escritorio

| | Web | Escritorio (Tauri) |
|---|---|---|
| Partidas | IndexedDB con `idb-keyval`: una ficha por partida, `partidas/<id>`, con su copia y sus respaldos. La partida activa va en `rc.ajustes.v1` (3.12.13), que hace falta antes de abrir IndexedDB | Una carpeta por partida, `%APPDATA%\online.joseardiles.revientacajas\partidas\<id>\`, con `partida.json` y sus copias |
| Cuándo se guarda | Tras cada `Resultado` con `guardar: true`, agrupando 500 ms; como mínimo tras cada rueda | Igual |
| Integridad | Se lee con el núcleo antes de guardar y al cargar; una sola transacción por cambio; la última copia buena. Una partida solo se abre en una pestaña a la vez (`navigator.locks`): con dos, la última en guardar borraría lo de la otra | Escritura atómica (archivo temporal y renombrar), 3 copias rotativas; el *backend* valida con los tipos de `nucleo` antes de escribir; una sola instancia de la app |
| Antes de migrar | Respaldo dentro de la ficha, uno por versión | `partida.v1.respaldo.json` |
| Protección | `navigator.storage.persist()`; aviso en modo privado: «Tu navegador puede borrar esta partida. Guarda una copia desde Ajustes.» | Permanente; no se borra al desinstalar salvo que el jugador lo pida |
| Exportar e importar | Archivo `.json`: la partida guardada, con `tipo` y `version_juego` delante | El mismo archivo, con el diálogo nativo |
| Partidas borradas | Se recuperan durante 30 días (`borradas/<id>`) | Igual, en `partidas-borradas\<id>\` |
| Ajustes de presentación | `localStorage` | `localStorage` de WebView2 (persistente) |
| *Service worker* | Sí, desde H2 (AP19): juego sin conexión tras la primera visita. En H1 no hay, así que una vuelta atrás del cambio de dominio no deja a nadie atrapado con una versión vieja (6.11.5) [usuario U05]. Nunca intercepta `/datos/` | No (los archivos van en el instalador) |
| Instalar en la pantalla de inicio | `manifest.webmanifest` con nombre, iconos y colores, para añadir la web a la pantalla de inicio del móvil. **Todavía no existe:** es una tarea de la interfaz (AP14); la prueba de S7 usa uno propio, solo en `/dev/despliegue` | No aplica |
| Datos de uso [usuario U04] | Solo si la partida comparte: `datos-uso/cola/<id>` y `datos-uso/enviados/<id>` en IndexedDB (6.11.6) | Igual, en el IndexedDB de WebView2; el envío lo hace el *backend* (desde H2) |

**Safari borra lo que no se abre en 7 días.** En iOS y macOS, Safari borra todo el almacenamiento que
escribe un script (IndexedDB, `localStorage` y el registro del *service worker*) de un sitio con el
que la persona no interactúa durante 7 días de uso del navegador; las web apps añadidas a la
pantalla de inicio llevan su propia cuenta y no se ven afectadas. No hay documentación de que
`navigator.storage.persist()` libre de ese borrado [sin verificar: S7 dejó la prueba preparada, con y
sin `persist()` concedido, y queda pendiente porque pide un Safari real y 7 días de uso entre dos
visitas]. Por eso: la web publica `manifest.webmanifest`; en
Safari fuera de la pantalla de inicio, «Antes de subir al tren» (P03) y Ajustes, sección Tus datos,
muestran un aviso propio («En iPhone, añade el juego a tu pantalla de inicio o guarda una copia:
Safari borra los datos de las webs que no abres en 7 días»); el juego recuerda exportar cada pocos
días; y P28-14 cubre el caso «No encontramos tu partida en este navegador», con «Importar una
copia». Justo quien vuelve tras más de 7 días es quien recibe la puesta al día del repaso.

**Las copias se hacen cada 30 minutos de juego**, no en cada guardado: se guarda tras cada rueda, y tres
copias de las tres últimas ruedas no servirían para volver atrás. Una partida que no se puede leer no
desplaza a una copia buena, y encima de una de una versión más nueva no se escribe nunca. Al cerrar la
app se guarda lo pendiente, con un máximo de 3 segundos; en la web, al dejar de verse la página.

**Importar nunca pisa otra partida.** «Crear una partida nueva» le da otro identificador; «Sustituir esta
partida» lleva primero la de antes a las borradas, así que también se puede deshacer.

El código está en `app/src/lib/partidas/`: `almacen.ts` es lo que ve la interfaz, con una versión para el
navegador y otra para el escritorio; `guardado.ts` decide cuándo se escribe, y `partida.ts` abre, crea,
importa y sustituye. El banco de pruebas es `/dev/partidas`.

Una partida exportada en la web se importa en el escritorio y al revés: es el mismo `struct`. La
sincronización en la nube queda fuera de la 1.0 (sin cuentas, K79); si algún día llega, sería un
Worker con D1 y un código de partida anónimo, nunca la VM. Los datos de uso (6.11.6) no son eso: no
guardan la partida ni sirven para restaurarla [usuario U04].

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

**Un solo mecanismo** **[canon K105]**: cada color se declara una vez con `light-dark(día, noche)` y
el atributo `data-tema` solo fuerza `color-scheme`, como en 4.14.2 y 5.3.11. Sin atributo, manda el
sistema, así que «Como el sistema» funciona antes de que cargue el JavaScript. El contraste alto, el
daltonismo y los esmaltes son bloques aparte que vuelven a usar `light-dark()`. `cargo xtask tokens`
genera todo desde `tokens.toml`: un par día y noche por token, y cada variante como un conjunto de
sustituciones.

**Sin destello al cargar:** un archivo externo de unas 60 líneas de código [medido en S8],
síncrono y sin dependencias, `static/tema-inicial.js`, se
carga en el `<head>` antes que nada, lee de `rc.ajustes.v1` el campo `activa` (la partida activa,
3.12.13) y el bloque de esa partida, resuelve «Como el
sistema» con `matchMedia` y «Según la hora» con las horas de Ajustes (8:00 y 20:00 por defecto), y
pone los seis atributos. Deja sus funciones en `window.rcTema` para que la interfaz no repita la
lógica. Es externo, no en línea, para que la política de seguridad de contenidos (CSP)
no tenga que permitir scripts en línea. Con «Según la hora», la interfaz vuelve a mirar la hora cada
minuto. El cambio de modo es un fundido de 400 ms, como una lámpara (`--dur-tema`; 120 ms con
«Reducidas» y 0 con «Mínimas»). `tokens.css` y `base.css` se importan en `routes/+layout.svelte` y no
en otro sitio: así SvelteKit enlaza el CSS en el `<head>` y el navegador no pinta hasta tenerlo. Por
eso el destello solo se puede comprobar en una compilación: con `vite dev` el CSS llega por JavaScript
y siempre hay uno [verificado en S8].

**Una sola fuente para los tokens** [propuesta de este capítulo]: `app/src/lib/tema/tokens.toml`
declara cada token con su valor de noche y de día y la lista de pares que deben contrastar (texto
sobre esmalte, latón sobre esmalte...). `cargo xtask tokens` genera `tokens.css` y la CI recalcula
los contrastes con la fórmula de las WCAG 2.x y falla si alguno baja del mínimo del canon. Además
comprueba las **distancias de color** (CIEDE2000, en visión normal y simulada con las matrices de
Machado y colaboradores): que los colores de sintaxis solo sean `texto` o el gris de lápiz, que el
gris de lápiz quede a 18 o más de cada `--mem-*`, de cada semántico y de `--laton` en visión normal
y a 15 o más de los `--mem-*` en las tres simuladas (5.3.6), y que en el modo de daltonismo ningún
semántico coincida con un `--mem-*` (4.14.4). La
dirección creativa pedía esta fuente única y dejaba su forma a la técnica. S8 dejó hechos la
generación y los contrastes (también los semánticos sobre su propio fondo, 5.3.4); **quedan para
AP02**: las distancias CIEDE2000, «Fuente» y «Lectura fácil» (`data-fuente`), el ajuste de daltonismo
en pantalla (los tokens y el atributo ya están), las horas de «Según la hora» que no sean en punto,
los 10 s del aviso de «Deshacer», «Avisos recientes» y probar a mano el contraste de Windows
(`forced-colors`).

```css
/* app/src/lib/tema/tokens.css (generado por `cargo xtask tokens`; extracto con los valores del canon, d.13) */
:root {
  color-scheme: light dark;                   /* sin atributo, manda el sistema */
  --esmalte: light-dark(#D8E4DC, #16332C);    --esmalte-alto: light-dark(#EEF4EF, #1F433A);
  --pizarra: light-dark(#F6F9F4, #0F2621);
  --texto: light-dark(#13281F, #F1E8CF);      /* 11,88:1 de día y 11,13:1 de noche */
  --texto-tenue: light-dark(#3D584D, #BCC2AC);
  --laton: light-dark(#7A5A10, #E2BC5E);      --sobre-laton: light-dark(#FFFBF0, #16332C);
  --granate: light-dark(#8B2A36, #7A1F2B);    --borde: light-dark(#5F7368, #8C9C72);
  --granate-texto: light-dark(#8B2A36, #EC979E);   /* el granate como texto: 6,47:1 de día y 6,14:1 de noche */
  --sobre-granate: light-dark(#FFFBF0, #F1E8CF);   /* texto sobre granate: 8,18:1 de día y 8,35:1 de noche */
  --linea-actual: light-dark(#E8EFD9, #1F3E34);
  --codigo-comentario: light-dark(#4A4A40, #C4C8C8);   /* el gris de lápiz de 5.3.6 */
  --mem-dueno: var(--texto);
  --mem-compartido: light-dark(#1D5A94, #8CC8FF);
  --mem-mutable: light-dark(#A4470F, #F4975A);
  --mem-movido: light-dark(#6F8078, #7E918A);
}
:root[data-tema="noche"] { color-scheme: dark; }   /* el ajuste fuerza el modo */
:root[data-tema="dia"]   { color-scheme: light; }
/* Variantes: bloques aparte, también con light-dark() */
:root[data-esmalte="azul-telegrafo"] {          /* esmalte de noche: de día se queda el de serie */
  --esmalte: light-dark(#D8E4DC, #172C3D);  --esmalte-alto: light-dark(#EEF4EF, #203A50);
  --pizarra: light-dark(#F6F9F4, #0F2130);
}
:root[data-esmalte="gris-acero"] {              /* esmalte de día: de noche se queda el de serie */
  --esmalte: light-dark(#DCE2E4, #16332C);  --esmalte-alto: light-dark(#F0F3F4, #1F433A);
  --pizarra: light-dark(#F7F9FA, #0F2621);
}
:root[data-contraste="alto"] {
  --esmalte: light-dark(#FFFFFF, #0C221C);  --texto: light-dark(#06140F, #FFFFFF);
  --laton: light-dark(#5A3E00, #FFD866);
}
:root[data-daltonismo="rojo-verde"] {           /* ningún semántico coincide con un --mem-* (K88) */
  --exito: var(--texto);  --info: var(--texto);
  --error: light-dark(#A4470F, #F4975A);  --aviso: light-dark(#6E5A00, #F2D35B);
}
:root {
  --escala-texto: 1;
  --fuente-titulos: "Besley", Georgia, serif;
  --fuente-texto: "Archivo", system-ui, sans-serif;
  --fuente-codigo: "Recursive", ui-monospace, monospace;
  --dur-instante: 80ms; --dur-rapida: 120ms; --dur-base: 200ms;
  --dur-media: 320ms;   --dur-lenta: 480ms;  --dur-escena: 2600ms;
  --dur-tema: 400ms;    --zona-pulsable: 44px;
  --foco-anillo: 3px solid var(--laton);  --foco-separacion: 2px;
  --curva-mecanica: cubic-bezier(0.5, 0, 0.1, 1);
}
:root[data-movimiento="reducido"] { --dur-media: var(--dur-base); --dur-escena: var(--dur-base); --dur-tema: 120ms; }
:root[data-movimiento="ninguno"]  { --dur-media: 0ms; --dur-escena: 0ms; --dur-tema: 0ms; }
```

`tokens.css` es entero generado y **solo lleva variables**. Las reglas van en `base.css`, escrito a
mano: la del foco (`:focus-visible { outline: var(--foco-anillo); outline-offset:
var(--foco-separacion); }`, nunca animada) y la que aplica `--escala-texto` **solo en la raíz**, al
`font-size` de `<html>`. Todo lo que está en `rem` crece con ella y ningún componente vuelve a
multiplicar por la escala: hacerlo dejaba el código al 400 % con el texto al 200 % [verificado en S8].

**Quién consume los tokens:**

| Consumidor | Cómo |
|---|---|
| Componentes Svelte y CSS | `var(--...)` directamente |
| SVG de las láminas | `fill="var(--esmalte-alto)"`, `stroke="var(--mem-compartido)"`: cambiar de modo no redibuja nada |
| CodeMirror | `EditorView.theme` con `var(--...)` y, para el resaltado, `tagHighlighter` en lugar de `HighlightStyle` (que inventa sus propios nombres de clase): el editor y `CodigoLeible` usan las mismas clases y el mismo `codigo.css` [verificado en S4] |
| Resaltado estático | Clases de Lezer asignadas a las mismas variables |
| Escena 3D (fase 2) y lienzos | El color **ya resuelto** de un elemento que lo use (por ejemplo, el `background-color` de una muestra), al cambiar de modo. Leer la variable con `getComputedStyle(document.documentElement)` no vale: devuelve el texto `light-dark(...)` sin resolver, en los tres navegadores. Quien lea duraciones debe entender `ms` y `s`: el minificador de Vite escribe `.4s` por `400ms` [verificado en S8] |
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

- **Teclado español.** `{ } [ ] | # \ ~` van con AltGr y las tildes con teclas muertas. El navegador
  no lo resuelve todo: en Windows, AltGr llega como Ctrl + Alt, y el `defaultKeymap` de CodeMirror
  trae `Mod-Alt-\`, así que AltGr + º reindentaba y la `\` no se escribía nunca.
  `sinChoquesConAltGr` quita todos los atajos con Ctrl (o Mod), Alt y un solo carácter; **cualquier
  mapa de teclas que se añada pasa por ahí** (el de plegado, por ejemplo, choca con AltGr + `` ` `` y
  AltGr + `+`) [verificado en S4]. Barra opcional de teclas de Rust (`{ }`, `&`, `&mut`, `::`, `->`, `=>`).
- **Columnas de los errores.** `rustc` cuenta columnas en caracteres (puntos de código Unicode
  [verificado en S4]) y CodeMirror en unidades UTF-16; para el español coinciden, y la conversión
  trata igualmente los emoji por si llegan desde el taller. Por eso se prohíben en el código de los retos los caracteres
  fuera del plano básico de Unicode (los emoji). Nunca se usa `byte_start`.
- **Sangría y marcas.** CodeMirror usa 2 espacios por defecto: se fija `indentUnit` a 4, como
  `rustfmt`. El subrayado y las marcas de `@codemirror/lint` son imágenes SVG en `data:` con el color
  escrito dentro: se cambian por `text-decoration` y por ✕ y ! en texto, que aceptan variables,
  respetan los colores forzados y no necesitan `img-src data:` en la CSP [verificado en S4].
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
a 2x y la apertura completa de 24 fotogramas, 458 KB a 2x [medido en S6].*

![Hoja de contactos de la apertura](plan/arte/pruebas/apertura_hoja_contactos.jpg)

### 6.5.11 «Ver cómo está hecho» y escalera de contribución

El usuario aprende Rust mientras se construye el juego. La arquitectura le abre la puerta por
peldaños:

| Peldaño | Qué toca | Qué necesita saber | Dónde lo aprende en el juego |
|---|---|---|---|
| 1 | Un reto nuevo en TOML | Nada de programación: VS Code valida el esquema (por la línea `#:schema` del principio, 6.6.1) y la CI le dice si una respuesta es falsa | Spike S5: escribe uno él mismo |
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

La marca de inicio dice de qué tipos de reto es el trozo (`// rayos-x: inicio completar_match`), y un tipo
puede tener varios. `cargo xtask wasm` los junta en `como-esta-hecho.json`, que se descarga la primera
vez que se pide, y falla si un tipo se queda sin ninguno. La interfaz los lee con
`app/src/lib/nucleo/como-esta-hecho.ts`; el enlace apunta a la etiqueta de la versión que se juega, porque
en `main` las líneas ya serán otras. En la cerradura va plegado, debajo de la explicación.

[Detalle: diseño de alto nivel](plan/secciones/arquitectura-decision.md#4-diseño-de-alto-nivel)
y [guardado y eventos](plan/secciones/sistemas-de-juego.md#10-modelo-de-datos-del-guardado-y-eventos)

### 6.5.12 Lo que se decidió al programar las reglas [propuesta, 22-12-2026]

El canon y sistemas dejaban huecos que hubo que llenar para programar las reglas. Están en el código y en
sus pruebas; si algo no te convence, se cambia.

| Tema | Cómo ha quedado |
|---|---|
| Repaso | Como mucho 10 ruedas, aunque el ajuste admita 15 llaves. «Nuevas» son las llaves ya vistas de la parada en curso a las que aún no les toca. El premio (20 monedas y 30 de oficio) se da una vez al día; la puesta al día da lo mismo |
| Silenciador | No se puede poner en el golpe del día, ni con los 3 pilotos encendidos, ni con la marcha baja |
| Pruebas y exámenes de acceso | No mueven llaves ni dan botín u oficio. Se admite 1 fallo. Al aprobar se convalidan las llaves acertadas. Un intento por parada y día |
| Mesa de trabajo | Una sola rueda que se renueva sin fin |
| Revisión del Jefe | Pistas gratis y reglas de práctica. «Llaves flojas» son las de la caja 0 o 1 |
| Qué variante sale en una rueda de llave | Caja 0 y 1, N1; 2 y 3, N2; 4 y 5, N3 |
| Insignias de «Todas las…» | No se consiguen mientras queden distritos (o el glosario) sin publicar |
| Escribir una caja en el taller | Paga entera si no estaba abierta y el 25 % si ya se montó; 10 monedas por prueba propia (hasta 5) y 30 de oficio, más 5 por prueba (hasta 10). Repetirla no paga |
| Abrir el juego | No cuenta como noche trabajada: hay que hacer algo |
| Contrarreloj | Programado, pero apagado hasta que se decida U18 |
| `contenido/logros.toml` | Cada condición es una medida con `al_menos` o `como_mucho` y, si hace falta, `con`. Más sencillo que el `enum` de sistemas §6.11, y se comprueba igual |
| Insignias y cosméticos | Van en `coleccion.json` (7,7 KB), que se descarga después de la portada |

**Lo que falta es contenido, no código:** 106 de los 118 textos de ambiente de las insignias, el glosario,
y repasar los nombres de los cosméticos, que son una propuesta.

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
paradas anteriores, con etiqueta de origen («Del Puerto»). Por eso 557 retos alcanzan para 298
ranuras (canon d.1; el Archivo se ha quedado en 24 y no en 28: 6.15, punto 61). El Archivo Municipal tiene dos **salas** (`p06a` «Ventanillas de consulta» y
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
│     ├─ plantillas/PL05.1-cuantas-letras.toml
│     └─ caja-distrito/J05-el-contrabando-del-muelle.toml
├─ conceptos.toml                   # las 148 llaves (C00.1 a C16.10)
├─ malentendidos.toml               # ideas equivocadas documentadas (unas 300)
├─ glosario.toml                    # términos con su metáfora y su definición (unos 120)
├─ libro.toml                       # sección del Libro → URL en español y en inglés
├─ logros.toml                      # las 118 insignias (formato de sistemas §6.11)
├─ errores-rustc.toml               # fichas del Escribano (unas 47)
├─ instantaneas/05-el-puerto/R05.51.snap   # GENERADO y versionado (6.8.6)
└─ esquema/reto.schema.json ...            # GENERADO
```

Reglas: el nombre de cada archivo empieza por su `id` seguido de un *slug* sin tildes (el *slug*
puede cambiar; el `id`, no); UTF-8 sin BOM y finales de línea LF; `instantaneas/` se versiona a
propósito, porque su *diff* es exactamente lo que hay que revisar al cambiar de versión de Rust.

**Cada TOML empieza por la directiva de Taplo** con su esquema, por ejemplo
`#:schema ../../../esquema/reto.schema.json` en un reto. Es obligatoria: la validación la exige y dice
qué línea poner. Las reglas de `.taplo.toml` no funcionan en Windows (Taplo 0.10 compara `C:\...` con
`/C:/...` y nunca coinciden); el archivo se queda para Linux y macOS, donde no se ha probado
[verificado en S5]. `sonidos.toml` todavía no tiene esquema: lo comprueba `cargo xtask sonidos`, pero
VS Code no ayuda a escribirlo.

### 6.6.2 Identificadores

| Entidad | Formato | Ejemplo | Estabilidad |
|---|---|---|---|
| Distrito | `^([0-9]{2}-[a-z0-9-]+\|banco-central)$` | `05-el-puerto`, `banco-central` | Estable desde que se publica: la partida guarda progreso por distrito. El Banco Central no lleva número, ni en la carpeta ni en `parada` (K92, K115) |
| Concepto (llave) | `^C[0-9]{2}\.[0-9]{1,2}$` | `C05.4` | Del temario; nunca se reutiliza un número retirado |
| Reto | `^R[0-9]{2}\.[0-9]{1,3}[a-z]?$` | `R05.1`, `R06.1b` | **Inmutable.** Si un reto cambia de significado, se retira y se crea otro con número nuevo |
| Caja del distrito | `^J[0-9]{2}m?$` | `J05` (escribir), `J05m` (su montaje web) | Inmutable |
| Fase del Banco Central | `^PF[1-6]m?$`; sus pasos y las preguntas de su plan, `^PF[1-6]\.[0-9]{1,2}$` | `PF3` (escribir), `PF3m` (montarla), `PF3.2` (un paso) | Inmutable |
| Guion | `^G[0-9]{2}-[a-z0-9-]+$` | `G05-mover-string` | Estable |
| Plantilla | `^PL[0-9]{2}\.[0-9]{1,3}$` | `PL11.1`; variantes `PL11.1~1`, `PL11.1~2` | Estable |
| Malentendido, término | `^[a-z0-9]+(-[a-z0-9]+)*$` | `mover-borra-datos` | Estable: el Cuaderno los cita |
| Insignia (logro) | `^[a-z0-9]+(_[a-z0-9]+)*$` | `una_llave_un_dueno` | Estable: la partida las guarda |

Las formas se escriben con `[0-9]` y no con `\d`: en Rust (`regex`) y en JavaScript con la bandera
`u`, `\d` admite cifras de cualquier alfabeto, y `R٠٥.1` pasaría por un reto [verificado en S12].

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
| Columnas por línea | Hasta 60, sin aviso; de 61 a 72, aviso; desde 73, error, como `rustfmt` con `max_width = 72` (canon d.17) [usuario rev. 1.7] | Ventanilla de 60 caracteres; las firmas de las cajas del distrito llegan a 64 |
| Líneas | 8, 15, 25 o 35 según el capítulo; 60 en las cajas del distrito | Carga cognitiva del temario |
| Identificadores | ASCII y `snake_case`, sin tildes ni eñes | Lo que un principiante encontrará en cualquier proyecto |
| Tabuladores y emoji | Prohibidos | Columnas exactas en CodeMirror |
| Formato | `rustfmt` con `max_width = 72`, edición 2024 | Salvo `rustfmt = false` con motivo (un reto sobre el punto y coma que falta) |
| Lo que ves es lo que compila | El código visible es el programa completo que se verifica; no hay líneas ocultas | Las líneas de los errores coinciden y el jugador puede copiar el programa y obtener lo mismo |
| Marcadores | `@@id@@` hueco vacío; `@@id:texto inicial@@` zona editable | `@@` nunca es Rust válido; una sola sintaxis para huecos, brazos y zonas |

### 6.6.4 `distrito.toml`

| Campo | Obligatorio | Validación |
|---|---|---|
| `id`, `parada`, `nombre` | Sí | `id` igual al nombre de la carpeta; `nombre` el del canon (c.1). `parada` es un número de 0 a 15 para las paradas y el texto `"banco"` para el Banco Central, que en el núcleo es la variante `Parada::Banco` (no un número): el 16 queda para Los Muelles de la Grúa de la temporada 2 (canon c.5), y los eventos y condiciones que guardan la parada (`PestilloRetirado { parada }`) no pueden chocar **[canon K92]** |
| `publicado` | Sí | `true` o `false` (7.8.1). Con `false`, los campos obligatorios que falten son avisos, para poder escribir el distrito poco a poco; con `true`, son errores, y sus cajas solo pueden usar retos `publicado` |
| `capitulos_libro`, `capitulos_temario`, `conceptos` | Sí | Están todos los conceptos de esos capítulos, sin faltar ninguno |
| `etapa_relacionada` | No | Existe `examples/<etapa>.rs` |
| `plan` | Sí | Existe y pasa la validación de 6.6.5 |
| `desbloqueo = { tras = [...] }` | Sí | Sin ciclos; refleja las dos ramas del canon (c.4) |
| `pestillo` | Sí, en las paradas 1 a 15 | Texto grabado en el pestillo que retira (≤ 28 caracteres). Ni el prólogo ni el Banco Central retiran ninguno: son 15 (canon b.2 y K21) |
| `insignia` | Sí | El identificador de la insignia de terminar el distrito |
| `[[cajas]]` | Sí | 3 de clase `obligatoria` (3 por sala en el Archivo) y como mucho 1 `blindada` |
| `[caja_del_distrito]` | Sí | `montaje` de tipo `montaje` siempre; `reto` de tipo `escribir` desde `J03` y **opcional** en `J00` a `J02`, que son siempre de montaje **[canon K98]**. Los dos, sobre el mismo programa |
| `[[cajas_de_sala]]` | Solo en el Archivo | Las cajas de sala que no retiran pestillo, como `J06`: `sala` (`p06a` o `p06b`), `reto`, `montaje` y `retira_pestillo = false`. La caja del distrito (`J07`) sigue en `[caja_del_distrito]` |

Cada caja lleva `id` (aparece en la ruta), `nombre` (título de frase, no «Caja 1»: en la placa y en
el título de la ventana va detrás del tipo y su contador, «Caja fuerte 2 de 4: La aduana del
muelle», y en el resumen P14), `aspecto`
(`taquilla`, `hucha`, `caja_fuerte` o `caja_blindada`: fija el arte de la cerradura), `clase`, `sala`
(solo en el Archivo: `p06a` o `p06b`), `intercaladas` (0 a 2, desde la parada 6) y `ranuras` (4 a 6; la
blindada, 6). `taquilla` es la de la estación, solo en el prólogo: el juego clásico, que cuenta como
una de sus 3 cajas obligatorias (K103) y no lleva ranuras [propuesta]. Cada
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
publicado = false                          # `true` cuando cumple la definición de terminado (7.7)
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
guion = "G05-mover-string"              # la lámina canónica, para los retos sin la suya (K96)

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
`personaje = "jefe"`, `libro`, `minutos` de 3 a 10 y `sin_chuleta`, los dos retos del final [propuesta,
22-12-2026]). `xtask` lo convierte en un **árbol tipado**,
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
| `rust pruebas`, seguido de un bloque `text` | Pasa sus `#[test]`, y `cargo test` dice exactamente lo del bloque `text` (6.15, punto 122) |
| `rust pruebas-no-compila E0425@9` | Como `no-compila`, con sus pruebas |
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
| `conceptos` | Sí, 1 a 3 | El primero es el **principal**, el de la ranura; los demás son secundarios. Un acierto sube todas las llaves del reto [usuario FP13, regla 1]; un fallo no baja las secundarias, pero adelanta su repaso a mañana [usuario rev. 1.4, K130] |
| `plataformas` | No (ambas) | `encargo` solo `escritorio`; `escribir` solo `escritorio`, salvo los retos «con red» de las paradas 0 a 4 (`[escribir] red = true`, 6.6.8), que van en las dos |
| `estado` | Sí | `borrador`, `revisado`, `publicado` o `retirado`; la web solo empaqueta `publicado` |
| `revision` | No (1) | Se sube si cambia algo que afecta a la respuesta |
| `personaje` | No (`jefe`) | `palanca` marca un «desastre del Palanca» |
| `etiquetas` | No | Para insignias y estadísticas |
| `enunciado` | Sí | ≤ 280 caracteres; termina en `?` o en `:` |
| `codigo` | Según el tipo | Programa completo (`src/main.rs`); marcadores solo en los tipos que los usan |
| `[[archivo]]` | No | Archivos adicionales del programa, con `ruta = "src/tienda.rs"` y `contenido = '''...'''` **[canon K82]**. La CI escribe todos los archivos en la carpeta temporal junto a `src/main.rs` (así sale el `help:` real de E0432, que solo aparece si `tienda.rs` existe) y el taller acepta varios archivos del jugador. Si hay un `src/lib.rs`, la CI y el taller lo compilan primero como biblioteca (`rustc --crate-type lib`) y después el binario con `--extern`. La biblioteca se llama `golpe`, como el binario [verificado en S10]; un reto que quiera otro nombre (`use banco::...`) lo dice con `biblioteca = "banco"` en ese `[[archivo]]` [verificado en XT02]. En las fases del Banco Central, `de = "PF1"` en vez de `contenido` trae el que se escribió en esa fase (6.15, punto 134). La ruta es siempre `src/<nombre>.rs`, sin subcarpetas; o `Cargo.toml`, que solo se enseña. El error que declara un reto tiene que estar en `src/main.rs`, que es lo que se ve |
| `guion` | No, salvo en los N2 y N3 de las paradas 5 y 6, y en los de cintas de la 13 (C14.1, C14.2 y los N3 de C14.3; 6.15, punto 117), donde la CI lo exige | El guion usa este mismo código, byte a byte. **Sin `guion`**, la lámina usa el guion canónico del concepto principal (campo `guion` de `conceptos.toml`, uno por llave), sin sincronía de líneas y con el sello «Simplificado»; los rayos X solo resaltan líneas **[canon K96]** |
| `libro` | Sí | Sección del Libro; ningún texto lleva una URL escrita a mano |
| `explicacion` | Sí | ≤ 900 caracteres; se muestra **siempre**; explica el porqué |
| `[verificacion]` | Sí, salvo los tipos que la heredan (6.6.8) | Lo que dirá `rustc` |
| `[[pistas]]` | Sí, exactamente 3 | Estetoscopio, rayos X y chuleta, en ese orden |
| `[porque]` | En los retos de elegir | Razones de la pregunta del porqué. El campo se llama `[porque]` en todo el plan (no `porques` ni `razones`); su forma interna quedó fijada en S5: exactamente 3 `razones`, una con `correcta = true` y las otras dos con `malentendido` (6.6.8) |

**`[verificacion]`: lo que dirá `rustc`.** Es la afirmación central del reto; la CI la comprueba
compilando y ejecutando el programa.

| Campo | Obligatorio | Qué afirma |
|---|---|---|
| `resultado` | Sí | `compila`, `no_compila`, `panico`, `pruebas_pasan` o `pruebas_fallan` |
| `errores` | Si `no_compila` | **Conjunto exacto** de `{ codigo, linea }`: ni falta ni sobra ninguno. `codigo` es `E` y cuatro cifras, el nombre de un *lint* que deniega (`arithmetic_overflow`) o `sintaxis`; `linea` es la de la marca `^^^` principal |
| `avisos` | No (ninguno) | Conjunto exacto de avisos: un aviso no declarado sería una nota al margen del Escribano que nadie escribió |
| `salida` | Si `compila` o `panico` | Salida exacta tras normalizar (6.7.2) |
| `panico` | Si `panico` | `{ linea, mensaje }` del pánico |
| `entrada`, `argumentos`, `entorno` | No | Lo que recibe el programa |
| `codigo_de_salida` | No (0) | Con qué código acaba. Si lo declara, terminar con ese código es terminar bien (6.15, punto 134) |
| `determinista` | No (sí) | La CI lo ejecuta 3 veces y exige la misma salida |
| `pruebas` | No | `lista` o `detalle`: el programa no se ejecuta, se prueba, y `salida` es lo que dice `cargo test` (6.15, punto 122) |
| `se_ve` | No | Con `pruebas`, enseña esa `salida` con la pregunta |

**`[[pistas]]`: la escalera del Tuerto** (canon d.5). Tres peldaños escritos a mano para cada reto,
siempre en orden:

| Peldaño | `herramienta` | Qué da | Campos | Lo que no da nunca |
|---|---|---|---|---|
| 1 | `estetoscopio` | El concepto en juego y una pregunta guía | `texto` | La respuesta (la CI busca la respuesta canónica en el texto y falla si la encuentra) |
| 2 | `rayos_x` | Dónde mirar: resalta líneas y abre la lámina justo antes de la línea conflictiva, con las cintas de tiempo abiertas (6.9.7) | `texto`, `lineas`, `paso_guion` | Eliminar opciones; enseñar el solape, la cinta que sobresale o el contenido de un `Err`. La CI rechaza un `paso_guion` que pase de la línea decisiva |
| 3 | `chuleta` | Un ejemplo **parecido, no igual**, resuelto y comentado | `texto`, `codigo` y `salida` | El remate de este reto; eliminar opciones |

La sección del motor permitía que la chuleta descartara opciones (`descarta`) y tuviera un remate:
el canon lo prohíbe (K31, K32), así que ese campo **no existe**. La CI compara las fichas del código
de la chuleta con las del reto y falla si coinciden en más de un 80 %. El silenciador no es una
pista de texto: lo gestiona la mecánica (canon d.5).

**Respuesta a cada error.** Cada opción, ficha, combinación o salida incorrecta conocida lleva
`malentendido` y `feedback` (≤ 280 caracteres): el bloque «por qué tentaba tu opción», que empieza
reconociendo la lógica de quien la eligió («Tiene sentido: con números funcionaría así») y termina
con la regla. Las correctas pueden llevar `al_acertar` (no `refuerzo`, que es de Reme, K121); las válidas pero no ideales, `nota` (cuentan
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
| T13 | `escribir` | Solo «con red», en las paradas 0 a 4 (K81) | Sí | No | Pruebas ocultas en el taller; «con red», los programas aceptados que compila la CI (6.6.8) |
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
al_acertar = "Eso es: una llave, un dueño, una sola liberación."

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

Si un programa imprime algo y después se detiene con un error, su salida lleva `panico = true`: dos
programas pueden imprimir lo mismo y acabar de distinta manera, y eso también se pregunta [NR04].

#### T03. ¿Compila?

«Ser el Escribano». Siempre en dos pasos: «Compila» o «No compila» y, después, el motivo (si se dice
que no compila) o la salida (si se dice que compila). En N3 se toca además la línea de la marca `^^^`.

El archivo trae siempre los dos lados, compile o no: 3 o 4 motivos y 2 o 3 salidas. Si faltara uno, el
segundo paso vacío ya diría la respuesta. En un programa que compila, ninguno de los motivos es
`correcto` y todos llevan su `feedback` [NR04].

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
    pase_a.push_str(", patio norte");
    pase_b.push_str(", patio sur");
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
planta baja, patio norte, patio sur
'''
malentendido = "obras-seguidas-no-chocan"
feedback = "Las dos escrituras van una detrás de otra, pero cuenta cuándo **nace** cada pase y cuándo se usa por última vez: se solapan."

[[compila.salidas]]
salida = '''
planta baja, patio sur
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
nota = "Compila, pero encarga una taquilla gemela con las mismas letras solo para mirarlas. Funciona; cuesta más."

[[arreglar.incorrectos]]
zonas = { firma = "&String", llamada = "botin" }
malentendido = "basta-con-la-firma"
feedback = "La firma ya pide un pase, pero la llamada sigue entregando la llave. Falta el `&` en la línea 7."
resultado = "no_compila"
errores = [{ codigo = "E0308", linea = 7 }]
```

#### T07. Elegir el tipo

Decidir qué molde necesita cada dato. El código **lo genera el juego**: una línea
`let variable: [tipo] = valor;` por fila. Por eso no lleva `codigo` ni `[verificacion]`. Para usar la
variable genera `println!("{variable}")`; las tuplas y los *arrays* no tienen `Display`, así que para
ellos tiene que generar `{variable:?}` [verificado en S5].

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

Las opciones no se escriben: salen de la ficha real [NR04]. En la pregunta de la línea, las equivocadas
son las otras líneas que la ficha nombra, y su comentario es lo que dice de cada una («En la 7, la ficha
dice «value moved here»»); en la del código, códigos parecidos; en la del `help:`, sus propias `note:` y
propuestas de otras fichas.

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

#### T13. Escribir código real (escritorio; «con red» también en la web)

Transferir lo aprendido a código propio. Es el tipo de las cajas del distrito. **Con red**
(paradas 0 a 4, web y escritorio, 2.4.3): la tabla `[escribir]` lleva `red = true`, el
`enunciado`, los `nombres` obligatorios y `aceptados`, una lista de programas completos que la CI
compila y ejecuta (todos tienen que dar la `salida` declarada); el núcleo compara por fichas del
*lexer* y una respuesta que no está en la lista es un intento neutro. **Sin red**, se juzga en el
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

**Las cuatro formas** de `[escribir]` sin red:

| `forma` | Qué se escribe | Cómo se juzga | Ejemplo |
|---|---|---|---|
| `funciones` | Funciones sueltas | Cada prueba lleva `codigo`, que las llama y usa `comparar` | `J06` |
| `programa` | Un programa con su `main` | Cada prueba lo ejecuta: `entrada`, `argumentos`, `archivos` y `entorno`; mira `salida`, `errores_contienen` y `codigo_de_salida` | `PF5` |
| `pruebas` | Solo pruebas `#[test]`, sobre un código que ya está bien | Pasan con el código bueno y cazan a cada impostor. `pruebas_propias` dice cuántas hacen falta | `J15` |
| `cerradura` | La cerradura del Banco Central | El juego le lanza un atraco entero y compara cada respuesta con las reglas del juego original | `PF6` |

Además, en cualquiera: `[[archivo]]` con `plantilla`, para los programas en varios archivos;
`archivos_libres = true`, si se pueden añadir módulos propios; `[escribir.capacidades]`, lo que ve el
programa en todas sus pruebas (6.10.8); y `tiempo_por_prueba_ms`.

Todo esto **no va en el JSON de la web**: la solución y las pruebas ocultas se quedan en
`escritorio/generado/taller.json`, que escribe `cargo xtask contenido` y se mete en el programa al
compilarlo. A la interfaz solo le llega lo que se puede ver (`reto_del_taller`).

#### T14. Encargo del taller (solo escritorio)

Trabajar sobre una copia de una etapa de `examples/`. La validación puede ser `sabotaje` (provocar
un error concreto), `salida_contiene`, `pruebas` o `manual`. Se compilan a WASM sin red, con el
módulo `azar` en lugar de `rand` [usuario U12] [verificado en S10]; en estos encargos, el límite de tamaño
cuenta solo el código (6.10.5).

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

Con `salida_contiene` van `texto` y, si hace falta, `entrada` (lo que se teclea); con `pruebas`,
`pruebas_nuevas`, cuántas hay que añadir a las de la etapa. El `manual` se da por hecho al marcarlo, sin
compilar nada y sin contar para el llavero.

#### Montaje: la caja del distrito en la web

La web no compila, así que la caja del distrito se **monta**: encadena de 3 a 6 retos normales
(`ordenar`, `hueco`, `predecir_salida`, `traza`, `arreglar`, `completar_match`) sobre **el mismo
programa** (el de `arreglar`, ya arreglado), que es la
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
ejecutándola** (`salida_de = "ejecucion"`), no el autor. Unas 98 de las 557 variantes serán de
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
texto = "Sugerencia: encargue una taquilla gemela con `.clone()`, si el coste le parece aceptable."
valoracion = "a_veces"

[[error.arreglos]]
texto = "Presta en vez de entregar: `&botin`, y que quien lo recibe pida `&str` o `&String`."
coste = "Ninguno."
```

Un reto con parámetros dice cómo se juntan sus valores en la cabecera (`combinar`). Las reglas que valen para
cualquier código de error (el `help:` de `.clone()`, por ejemplo) van una sola vez, en `[comunes]`.

La traducción se aplica **al compilar el contenido**, no en el navegador: el JSON lleva la ficha ya
traducida parte por parte (así el WASM no necesita un motor de expresiones regulares). En el taller
de escritorio, donde el código es del jugador, la traducción en vivo la hace el *backend* nativo con
las mismas reglas.

**Tres representaciones, tres responsabilidades:**

| Representación | Dónde | Para qué |
|---|---|---|
| Fuente (`RetoFuente`) | `xtask` (nativo) | Leer el TOML tal cual; rechaza campos desconocidos. Vive solo aquí, para que el WASM no cargue con `toml` ni con `schemars` [verificado en S5] |
| Compilado (`Reto`) | `nucleo`, también en WASM | Lo que viaja en el JSON: el tipo como `enum` con datos, marcadores resueltos en posiciones (en bytes, dentro del código ya sin marcadores), resultados precalculados, fichas traducidas |
| Vista (`VistaReto`) | Frontera con TypeScript | Lo que pinta la interfaz: enunciado, código con huecos, opciones barajadas con la semilla. **Sin** aceptadas ni tabla de resultados |

Las pruebas ocultas de `escribir` **no viajan** en el JSON de la web; en escritorio van en un
archivo del instalador que solo lee el *backend*. El esquema JSON lo genera `cargo xtask esquema`
con `schemars`, con una cláusula `if`/`then` por tipo para que VS Code marque una tabla que falta. El
esquema es del borrador 7, el que mejor entiende Taplo, y sin los `null` de los campos opcionales,
porque en TOML no existen [verificado en S5].

```text
app/static/contenido/
├─ indice.json                         # distritos, cajas, conceptos, Libro (sin retos)
├─ coleccion.674083.json               # insignias, cosméticos y glosario: se descarga después de la portada
└─ distritos/
   ├─ 05-el-puerto.3f9a1c.json         # retos + malentendidos que citan + láminas (guiones y minijuegos) + fichas del Escribano
   ├─ 06-archivo-municipal-p06a.….json # el Archivo se parte por salas para no pasar de 40 KB
   └─ ...
```

| Archivo | Tamaño estimado (brotli) | Presupuesto del canon (d.17) |
|---|---|---|
| `indice.json` | 14-18 KB [estimación] | ≤ 20 KB |
| `coleccion.json` | 7,8 KB, sin el glosario ni los textos de ambiente que faltan [medido] | ≤ 24 KB [propuesta: no está en el canon] |
| Distrito medio (35 retos, 4 guiones) | 25-35 KB [estimación] | ≤ 40 KB |
| Archivo Municipal entero (70 retos, 12 guiones) | 50-60 KB [estimación] | Se pasa: un archivo por sala |

La estimación aguanta la primera medida: 8 retos de El Puerto y su guion pesan 5,6 KB, y el índice con
34 conceptos, 1,8 [medido en XT02]. Pasarse del presupuesto es un error de `cargo xtask contenido`.
Los guiones van **sin resolver**, como operaciones: resueltos dependerían del ancho de la lámina, así
que los resuelve el WASM (6.5.2). Cada distrito lleva las fichas del Escribano de los errores que salen en
sus retos y en su plan.

[Detalle: esquema formal del contenido](plan/secciones/motor-de-retos-y-contenido.md#1-esquema-formal-del-contenido)
y [guía de autoría](plan/secciones/motor-de-retos-y-contenido.md#6-guía-de-autoría-de-retos)

---

## 6.7 Corrección de respuestas

### 6.7.1 Principios

1. **El núcleo decide.** Toda corrección vive en `nucleo::evaluar`, en Rust compilado a WASM. La
   interfaz envía una `Respuesta` y recibe una `Explicacion`; nunca compara nada por su cuenta.
2. **Lo precalculado manda.** Si la respuesta, una vez normalizada, está en la tabla que la CI
   calculó con `rustc`, el veredicto y la ficha del Escribano salen de esa tabla. Y al revés: al
   generar el contenido, `cargo xtask contenido` pasa cada solución y cada respuesta conocida por esta
   misma corrección, así que un reto que el juego corregiría mal no llega a salir [NR04].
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

/// ¿Son la misma salida tras normalizar?
pub fn misma_salida(a: &str, b: &str) -> bool {
    normalizar_salida(a) == normalizar_salida(b)
}
```

**Diferencias en el panel.** Al fallar, el panel pone la salida real y la escrita una al lado de la
otra. El núcleo (`comparar_salidas`) devuelve la comparación línea a línea y, dentro de cada línea
distinta, la diferencia por caracteres. Las líneas iguales van juntas aunque antes falte o sobre
alguna: olvidar la primera no marca todas las demás como malas. No hace falta el *crate* `similar`: lo
hacen unas 60 líneas propias, que también sirven para ver qué líneas de T05 están en su sitio, y así el
WASM no engorda [NR04]. La interfaz solo pinta: línea distinta con fondo de error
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
   al anterior **y forma otro con él**; sin esa marca, `- >` contaría como `->`, y `- >` no compila
   [verificado]. Si no forman ninguno, el espacio da igual: `(&x)` y `( & x )` son lo mismo [NR04].
5. Dos respuestas son iguales si sus listas de `(clase, texto, pegada)` son iguales.
6. Si el *lexer* devuelve una ficha desconocida o unas comillas sin cerrar, la respuesta se trata
   como desconocida y se dice por qué: «Hay unas comillas sin cerrar», o que en Rust las comillas son
   rectas, porque muchos móviles las escriben curvas.
7. **Al elegir entre fichas no hay respuestas desconocidas.** La CI compila todas las combinaciones
   (como mucho, 216) y, si alguna funciona y no está entre las aceptadas, no deja pasar el reto. Por eso
   lo que no está en la lista es un fallo, y no una duda [NR04].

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

En el JSON, las aceptadas y las incorrectas conocidas viajan como se escribieron, porque también se
enseñan, y las fichas se calculan al comparar: son pocas y muy cortas [NR04]. La CI usa la misma función
para rechazar una incorrecta que sea igual, ficha a ficha, que una aceptada. El *crate* del *lexer* cabe
en el presupuesto del WASM [medido en S1].

### 6.7.4 Ordenar líneas con varias soluciones válidas

1. Si el jugador usó una línea trampa, es un fallo con el malentendido de esa trampa.
2. Si sobran o faltan fichas, fallo («Faltan 2 líneas»).
3. Se recorre el orden correcto: fuera de un grupo libre, la ficha tiene que ser la misma (se
   compara el texto, así dos `}` son intercambiables); dentro de un grupo libre, el conjunto tiene
   que coincidir en cualquier orden.

Está en `evaluar/ordenar.rs`, y no se comparan ni la sangría, que se pone sola, ni las líneas vacías.
Las fichas bien colocadas llevan ✓; las demás, ✕ y, si el núcleo la conoce, la dependencia rota
(«Esta línea usa `paradas`, que todavía no existe»). «Bien colocada» se mide respecto a las demás, no
por su número de línea: si falta la primera, las otras no pasan a estar mal [NR04]. La CI garantiza que **todos** los órdenes que el núcleo aceptará compilan y dan la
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
| `predecir_salida` | `Texto { texto, panico }` u `Opcion { indice }` | Igual a la real tras 6.7.2 y acaba igual | Ninguno | Feedback de la conocida si coincide, y diferencias línea a línea |
| `compila` | `Compila { salida }` o `NoCompila { motivo, linea }` | Paso 1 y paso 2 bien (y la línea si se pide: vale la de cualquiera de los errores) | Ninguno | Paso 1 mal: fallo. Paso 1 bien y paso 2 mal: **«casi»** (K34) |
| `hueco` | `Huecos { valores }` | Cada valor en las aceptadas de su hueco (o la tupla en `soluciones`) | Aceptada con `nota` | Incorrecta conocida, combinación de la tabla o desconocida |
| `ordenar` | `Orden { lineas }` | 6.7.4 | Ninguno | Trampa, ficha mal colocada, faltan o sobran |
| `arreglar` | `Zonas { valores }` u `Opcion { indice }` | Arreglo aceptado y sin fichas prohibidas | Aceptado no recomendado | Incorrecto conocido o desconocido |
| `elegir_tipo` | `Tipos { por_fila }` | Todas las filas con `mejor` | Alguna en `validos` | Alguna desaconsejada o imposible |
| `encontrar_bug` | `Bug { linea, arreglo }` | Línea culpable y arreglo aceptado | Arreglo con `nota` | Línea tentadora (con su feedback), arreglo incorrecto o desconocido |
| `completar_match` | `Brazos { patrones }` | Fila aceptada de la tabla | Aceptada con nota (`_` con matiz) | Cualquier otra fila, con su error real |
| `traza` | `Casillas { valores }` | ≥ 90 % de casillas | Ninguno | Menos: se marcan las casillas mal. Se admite hasta un 10 % de despistes |
| `leer_ficha` | `Preguntas { por_pregunta }` | Todas | Ninguno | Alguna mal |
| `senalar` | `Lineas { lineas }` | El conjunto exacto | Ninguno | Otro conjunto |
| `escribir` con red | `Programa { texto }` | Es uno de los programas `aceptados`, con los nombres que sean | Aceptado con `nota` | Nunca: lo que no se conoce es una respuesta desconocida |
| `escribir` en el taller | `RegistrarTaller { informe }` | Todas las pruebas pasan | Ninguno | Alguna falla o no compila (sin piloto) |

```rust
// crates/nucleo/src/evaluar/mod.rs [NR04]
pub struct Explicacion {
    pub veredicto: Veredicto,           // Abierta | AbiertaConNota | Casi | Alarma | Desconocida | NoLoSe
    pub partes: Vec<Parte>,             // una por cada cosa enviada: opción, hueco, línea, fila...
    pub conjunto: Option<Parte>,        // lo que se dice de la respuesta entera: «Faltan 2 líneas»
    pub diferencias: Vec<LineaComparada>, // al fallar una salida, la real junto a la respondida
    pub soluciones: Vec<Solucion>,      // las que valen; la primera es la mejor
    pub dictamen: Option<Dictamen>,     // lo que pasa de verdad con el programa del reto
    pub explicacion: String,            // siempre
    pub guion: Option<String>,          // su lámina
}
pub struct Parte {
    pub estado: Estado,                 // Bien | BienConNota | Desconocida | Mal
    pub comentario: Option<String>,     // por qué está bien, qué sería mejor o por qué tentaba
    pub malentendido: Option<String>,
    pub dictamen: Option<Dictamen>,     // lo que pasa al compilar el programa con esto
}
```

El veredicto sale de la **peor** de las partes. Lo que mueve la llave (6.7.7) no está aquí: depende
también de las pistas y de los intentos, y eso lo sabe la partida.

**Los tipos con varias piezas** [NR05]:

- **T06, arreglar.** El primer arreglo aceptado es el recomendado y abre sin nota; los demás llevan la suya.
  Usar algo prohibido es un fallo aunque compile. En la interfaz se envía el texto de cada zona, y no se puede
  enviar sin haber cambiado nada: sería un error, no un fallo.
- **T08, encontrar el error.** Son dos partes, la línea y el arreglo. Una línea que no es la culpable ni la
  tentadora está mal, sin explicación propia.
- **T09, completar el `match`.** Cada brazo se corrige aparte, y el error real de `rustc` de la combinación
  entera va en `conjunto`. La primera combinación declarada es la canónica.
- **T10, traza.** Las casillas no se escriben: `cargo xtask contenido` las saca del guion, igual que la
  lámina. Los estados son «—», dueño, movido, pase de visita, pase de obra y liberado; un pase que se devuelve
  queda en «—». El contenido no puede tener dos funciones a la vez con una variable del mismo nombre.
- **T13 con red.** Se comparan programas enteros, como mucho de 8 líneas, por el **papel** de cada nombre: da
  igual llamar `botin` o `oro` a una variable, salvo que el reto obligue a un nombre.

**Las opciones se barajan, y la baraja se guarda** [NR04]. Los índices de una `Respuesta` son los puestos
en que se **ven** las opciones. Cada rueda guarda el número con el que barajó las suyas, así que al
recuperar una partida a medias salen en el mismo orden. No se barajan las de T01 con `orden_fijo`, los
tipos de T07 ni las de T11.

**Lo que no tiene sentido no cuenta.** Una respuesta de otro tipo, con un índice que no existe o con un
hueco vacío no es un fallo de quien juega, sino de la interfaz: `despachar` devuelve un error y la
partida se queda como estaba.

### 6.7.7 De la corrección al botín y a la llave

`nucleo::evaluar` solo dice qué pasó; las consecuencias las aplican otros módulos del núcleo con
las reglas del canon (d.3, d.4, d.5 y d.8):

| Situación | Piloto | Botín de la rueda | Para la llave (Leitner) |
|---|---|---|---|
| Acierto limpio al primer intento, sin pistas (en los retos de elegir N1 y N2, con la seguridad en «Lo sé» o «Creo que sí» y el porqué bien; con el selector oculto, el porqué sale siempre) | No | 100 % | +1 caja (desde la 2, como mucho una subida por día de juego) |
| Acierto con la pregunta del porqué fallada («encaja con dudas») | No | × 0,5 | Se queda |
| Acierto tras usar el estetoscopio | No | Lo que deja la pista (75 % en Oficial) | Se queda |
| Acierto tras rayos X o chuleta | No | 50 % o 25 % en Oficial | −1 caja (mínimo 1) |
| Acierto en la variante que vuelve tras un fallo | No | El que tenga | Se queda |
| Fallo | Sí (salvo silenciador puesto) | 40 %, 16 %, 10 % (nunca menos) | A la caja 1 (a la 2 si estaba en la 4 o la 5) |
| «Casi» | No | 60 % | Como un fallo |
| «No lo sé todavía» | No | 60 % | No sube; desde la caja 3 baja una; repaso mañana. Mejor que un fallo **[canon K86]** |
| Respuesta desconocida en la web | No | Sin cambios | Intento neutro; el siguiente acierto cuenta como con chuleta (K41) |
| Error de compilación o prueba que falla en el taller | **Nunca** | Sin cambios | Según el resultado final |

El silenciador no cambia la corrección: solo evita que una combinación fallida encienda el piloto
(la rueda vuelve igual con otra variante y, para la llave, es un fallo normal; K30). Un acierto
con el silenciador puesto es un acierto como cualquier otro, no `ConPistas(2)`. El silenciador se
gasta al probar la combinación, acierte o falle, también con un «casi»; con «No lo sé todavía» no se
gasta y sigue puesto (el estado de la caja lo guarda, sistemas §9) [usuario FP13].

### 6.7.8 Respuestas desconocidas

| Plataforma | Qué ve el jugador | Qué cuenta |
|---|---|---|
| Web | «No tengo esa respuesta en mis planos. Estas son las que sí abren la caja: [...]. Si crees que la tuya también vale, pruébala en la versión de escritorio o en el Playground oficial.» Botones: «Ver las respuestas válidas» y «Abrir en el Playground oficial» (con su aviso, 6.10.8) | **Intento neutro**: ni acierto ni fallo; no se enciende piloto ni se pierde botín. El reto vuelve más tarde en la misma caja |
| Escritorio | El taller compila el programa con esa respuesta y lo ejecuta. Si funciona: «Tu respuesta no estaba en mis planos y funciona: la apunto». Si no: fallo con la ficha real del Escribano | Lo que diga la compilación |

El escritorio guarda las respuestas nuevas válidas en `propuestas.json`, en la carpeta de datos del
juego. En Ajustes, «Exportar propuestas» crea un archivo que el jugador puede enviar a quien
mantiene el contenido; la CI las compila y, si valen, se añaden. **Nada de esto se envía solo:**
lo tecleado nunca viaja en los datos de uso; de una respuesta desconocida, quien comparte datos de
uso solo envía que era desconocida (6.11.6) [usuario U04].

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
| 5. Guiones | Cada guion pasa el comprobador de juguete; los pasos cubren todas las líneas con código salvo las justificadas, y ninguna línea sin paso nombra una variable que guarde un pase (6.9.8). En los minijuegos, que se pueda ganar y que no empiecen ganados (6.9.10) | `G06-estante: el paso de la línea 4 da E0502 pero el guion declara que compila` |
| 6. Trabajos | Expande cada reto en las compilaciones necesarias (6.8.4) | Ninguno |
| 7. Caché | Clave: SHA-256 de código, opciones de `rustc`, versión y objetivo | Ninguno |
| 8. Compilar | `rustc` en nativo con las opciones fijas (6.8.3) | Ninguno |
| 9. Ejecutar | Tres veces en nativo y una en `wasm32-wasip1` con el *sandbox* del taller | `R11.4: la salida cambia entre ejecuciones (¿un HashMap recorrido en orden?)` |
| 10. Comparar | Resultado, errores, avisos, salida, pánico; aceptadas equivalentes; incorrectas de verdad incorrectas; órdenes; paleta; impostores cazados | `R03.51: la incorrecta «n * 3;» da E0308 en la línea 1, pero declaras la línea 2` |
| 11. Coherencia | Guion = comprobador = `rustc` (código, línea principal y relacionadas); salida simulada = real; sonda = orden de liberación; ensayos verdes y rojos. En los minijuegos, una jugada de cada clase | `G05-mover-string: rustc marca como relacionadas las líneas 2 y 3; el comprobador, solo la 3` |
| 12. Instantáneas | Se regeneran y se comparan con las del repositorio; cada mensaje, etiqueta y `help:` tiene traducción | `Falta traducir la etiqueta «value used here after partial move» (E0382, en R08.5)` |
| 13. Generar | JSON por distrito con *hash*, índice, esquema; presupuesto de tamaño | `06-archivo-municipal.json pesa 58 KB con brotli (máximo 40 KB): pártelo por salas` |

Todos los mensajes de la CI están en español y dicen el archivo, la línea, qué se esperaba y qué
se encontró. Son el primer profesor de quien escribe retos: un principiante tiene que entenderlos.
Los que enseña VS Code no: los da Taplo, en inglés y genéricos («False schema does not allow {…}»
vuelca la tabla entera). El mensaje en español con archivo, campo y arreglo solo sale de `cargo xtask
contenido` [verificado en S5].

### 6.8.3 Cómo se compila y ejecuta cada programa

Cada trabajo se compila en una carpeta temporal propia, con el código en `src/main.rs` y, si el
reto los declara, los archivos de `[[archivo]]` junto a él (6.6.6), para que los mensajes digan
`--> src/main.rs:5:16` como en un proyecto de Cargo. Si hay un `src/lib.rs`, se compila primero como
biblioteca (`--crate-type lib`) y después el binario con `--extern`. El *crate* se llama `golpe`, y la
biblioteca también, salvo que el reto le ponga otro nombre con `biblioteca` (6.6.6).

```text
rustc --edition 2024 --crate-name golpe --crate-type bin
      --error-format=json --color never
      -C debug-assertions=on -C overflow-checks=on
      src/main.rs -o golpe
```

- **Sin `-O`:** los desbordamientos entran en pánico como con `cargo run` en modo depuración, que es
  lo que enseña el temario. Con `-O`, R02.9 (`cerrojos += 10` sobre un `mut`) imprime `4`; en
  cambio, `250u8 + 10` con valores que el compilador conoce no compila ni con `-O`, porque lo
  rechaza el aviso que deniega `arithmetic_overflow` [verificado con `rustc` 1.100]. Por eso la
  regla de 2.2.8 pide que el valor de un pánico por desbordamiento venga de un parámetro, de la
  entrada o de una variable `mut` con asignación compuesta, y la CI lo vigila.
- `--test` en los retos de La Maqueta. Los binarios de prueba se ejecutan con `--test-threads=1`, la
  línea `finished in <n>s` se normaliza y se compara **el resultado de cada prueba** (nombre y
  `ok`, `FAILED` o `ignored`), no el texto entero: con varios hilos, el orden de las líneas cambia
  entre ejecuciones.
- **`should_panic` no se compara entre nativo y WASM con libtest.** En libtest de Rust 1.100.0
  (`library/test/src/lib.rs`, regla `ignore_because_no_process_support`), cualquier objetivo
  `target_family = "wasm"` que no sea emscripten marca como ignoradas las pruebas con
  `should_panic`. Esas pruebas se verifican con el arnés propio del taller (6.10.4), igual en nativo
  y en WASM, o solo en nativo.
- Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME` y `RUSTUP_TOOLCHAIN=1.100.0`; nunca
  `RUSTC_BOOTSTRAP` (desbloquearía funciones inestables). Tope de 30 s por compilación.
- **Ejecución en nativo:** tres veces, 5 s de tope cada una, salida cortada a 64 KB; se exige la
  misma salida las tres veces. Necesita el enlazador del sistema (Build Tools en Windows, `cc` en
  Linux), así que solo se compila en nativo lo que tiene que imprimir algo (14 de 57 programas en S5).
  Los diagnósticos salen de la compilación a `wasm32-wasip1`, que es lo que verá el jugador en el
  taller [verificado en S5].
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
| Hora y azar | `SystemTime::now()`, `rand` | Relojes y azar de WASI fijados; el validador rechaza `std::time` y `rand`. `std::env` solo se admite en los retos que declaran `capacidades.entorno` o argumentos (6.10.8) | Prohibidos fuera del proyecto final |
| Hilos | `std::thread::spawn` | El validador lo rechaza | Fuera del temario de la 1.0 |
| Identificador de hilo en los pánicos | `thread 'main' (16456) panicked at` | Se normaliza | Ninguna |
| Versión del jugador | Mensajes con otra redacción | La web muestra siempre la instantánea de 1.100; el taller juzga por pruebas | La ficha dice «Mensaje de rustc 1.100.0; en tu versión puede cambiar alguna palabra» |
| Rutas de la biblioteca estándar en las notas | `--> /rustc/0ef1bc386.../library/core\src\str\mod.rs:2776:4` en E0284, E0283, E0277, E0530 o el E0382 de un `for` [verificado]; el texto cambia entre Windows y Linux (barras invertidas, también en los módulos del reto: `--> src\banda.rs:6:27` [verificado en S10]) y si está instalado `rust-src` (entonces `rustc` imprime además un fragmento del código de la biblioteca) | Normaliza la ruta a `<biblioteca estándar de Rust>`, convierte `\` en `/` y trabaja sin `rust-src` en la CI y en `xtask` (o quita siempre esas líneas de fragmento). Así las instantáneas regeneradas en Windows coinciden con las de la CI en Ubuntu | En la ficha, esas notas van plegadas |
| Desbordamiento de pila | Una recursión sin fin (`fn f(n: u64) -> u64 { f(n + 1) }`): en nativo, `has overflowed its stack` [verificado]; en `wasm32-wasip1`, una trampa de wasmtime sin mensaje de pánico | Las dos se normalizan al mismo resultado, «pila agotada» | Ninguna |

### 6.8.6 Instantáneas y fichas del Escribano

Por cada reto se guarda en `contenido/instantaneas/<distrito>/<id>.snap` lo que pasó de verdad: los
diagnósticos estructurados (código, línea y columna principal con su etiqueta), el texto tal cual lo
imprime `rustc` (en él van las líneas relacionadas y los hijos `help:` y `note:`, todavía sin
estructurar) y, para los que compilan, la salida nativa, la de WASM y cuántas ejecuciones
coincidieron. Son archivos generados pero **versionados**, gestionados con `insta`, que los guarda con
una cabecera YAML: `cargo insta review`, lanzado desde la raíz del repositorio, sirve para aceptarlos
uno a uno, y `--aceptar` o `INSTA_UPDATE=always`, para aceptarlos todos. Como no se ejecuta dentro de
un `#[test]`, `xtask` compara primero por su cuenta y solo llama a `insta` si algo cambia [verificado
en S5]. Por ejemplo, la de R05.52 guarda que el original no compila con E0382 en la línea 8, columna 31
(«value borrowed here after move»), con las líneas 6 y 7 como relacionadas, y que cada arreglo
imprime lo mismo en nativo, en WASM y en las tres ejecuciones.

**Las fichas citadas en este plan se regeneran desde las instantáneas de la CI** en la Fase P, y las
que se abrevian llevan «(extracto)». Las dos últimas líneas de `rustc` («error: aborting due to...»
y «For more information about this error...») no se enseñan nunca en una ficha, y las notas que
apuntan a la biblioteca estándar van plegadas (6.8.5). Los avisos que acompañan a un error (como el
`unused_mut` de R08.4 o el `unused_variables` de R05.1) se declaran en `avisos` y se citan enteros.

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
   jugador); ahí se enseña el original con una guía general de lectura. **Mientras se escriben las 47
   fichas (CO04; hoy hay 4), es un aviso** en los retos en borrador y un error en los publicados.
5. **Avisos.** Usan la misma ficha en versión «nota al margen».
6. **Un error propio del teclado español.** La tecla de la tilde seguida de espacio da `´` (U+00B4),
   que no es `'`: `rustc` responde «unknown start of token: \u{b4}» y sugiere la comilla [verificado en
   S4]. Tiene su ficha traducida en `errores-rustc.toml`.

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
      - uses: actions/checkout@<sha> # v7.0.1   (acciones fijadas por SHA, 6.11.4)
        with:
          persist-credentials: false
      - run: rustup toolchain install         # lee rust-toolchain.toml: 1.100.0 + wasm32-wasip1
      - run: rustup component add rustfmt     # rust-toolchain.toml no pide componentes (6.4.2) [verificado en S5]
      - uses: Swatinem/rust-cache@<sha> # v2.9.3
      - uses: actions/cache@<sha> # v6.1.0
        with:
          path: target/contenido-cache
          key: contenido-${{ hashFiles('rust-toolchain.toml') }}-${{ hashFiles('contenido/**', 'crates/taller/**') }}
          restore-keys: contenido-${{ hashFiles('rust-toolchain.toml') }}-
      - run: cargo xtask contenido --verificar --jobs 4
      - run: git diff --exit-code contenido/instantaneas   # red de seguridad: con CI=true la orden anterior ya falla
```

En la caché hay un archivo por programa y uno por reto, con el nombre de la huella de todo lo que influye
en el resultado: el código, las opciones, `rustc`, el taller y el propio `xtask`. Lo que ya no se usa se
borra al terminar, y `--regenerar` la ignora.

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
| `cargo xtask reto vista R05.52` | Abre `/dev/reto/R05.52` en el navegador. Falta: llega con esa página |
| `cargo xtask plantilla ver PL05.1` | Los retos que salen de una plantilla, con sus valores |
| `cargo xtask guion tabla G06-estante` | Imprime la tabla de pasos con lo que dicen el comprobador y `rustc` |
| `cargo xtask fichas faltan` | Mensajes, etiquetas y `help:` sin traducir |
| `cargo xtask cobertura` | Conceptos con menos de 3 retos o de 2 tipos, malentendidos que ningún distractor ataca, errores sin ficha |
| `cargo xtask diario analizar ARCHIVO` | Dificultad real en tus sesiones de prueba. No hay `estadisticas --partidas`: una partida guarda el progreso, no los tiempos ni las respuestas, y el diario trae todo eso. Los diarios se miden con esta orden, y los datos de uso de quien decide compartirlos, con `cargo xtask datos informe`: las mismas métricas del *crate* `datos-uso` para las dos fuentes (6.11.6) [usuario U04] |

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
 │ + narración          │    │   Escena, Fallo>                      │    │ la Disposicion en SVG con │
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

`aplicar` devuelve la escena o un **`Fallo`**, que es una de dos cosas: el error de préstamo **junto
con la escena** (la lámina necesita dibujar el choque, con los dos pases a la vez, y los pasos de «Lo
que vendría después») o un error de quien escribió el guion (variable sin declarar, `mover` un tipo
`Copy`...) [verificado en S3].

Los guiones son **operaciones, no fotos**: el guion dice qué pasa y el estado se calcula en Rust.
Así un guion no puede contradecirse a sí mismo, que era el punto débil de la propuesta C.

### 6.9.2 Escenas

| `escena` | Paradas | Qué representa | Vocabulario visual (canon b.6) |
|---|---|---|---|
| `memoria` | 3, 5, 6, 7, 10, 11, 13, 15 | Pila, montículo, dueños, préstamos, liberación | Mostrador con bandejas (pila), consigna con taquillas (montículo), casilleros con etiqueta, llave patentada, pases de visita y de obra, cintas de tiempo |
| `molde` | 1, 2 | Tipos, tamaños, mutabilidad, desbordamiento | Casillero con su molde, lacre o tapa, báscula que no marca más |
| `rampas` | 8 | `enum` y `match` | Selector rotativo, rampas clasificadoras, cajón de restos `_` |
| `cinta` | 15 | Iteradores perezosos | Cinta transportadora con sus estaciones y quien recoge al final |
| `organigrama` | 9 | Módulos, `pub`, `use` | Despachos del Ayuntamiento, unos dentro de otros, con su puerta cerrada o su ventanilla (`pub`), y el camino que se sigue hasta uno |
| `insignias` | 12 | *Traits* y genéricos | Insignias de gremio y moldes tallados para cada tipo |
| `ensayos` | 14 | `#[test]` | Maqueta con ensayos verdes y rojos |
| `maquina` | 0 | Del código al ejecutable | Las cuatro paradas de la máquina del Escribano |
| `taller` | 3 | Funciones: lo que entra y lo que sale | Ventanilla (parámetros), banco de trabajo y mostrador de salida |
| `vias` | 4 | `if` y bucles | Vía con sus paradas, aguja con semáforo, vía circular, palanca de freno y andén |

**Las diez escenas ya tienen motor** [ME01, ME03, VI03]. `rampas`, `cinta`, `organigrama`, `insignias`, `ensayos`,
`maquina` y `vias` ponen un **tablero** encima del
mostrador (`Escena.tablero`), así que un mismo guion puede enseñar a la vez la memoria y las rampas. El
apartado de `Option` y el telegrama de `Result` no son escenas: son la pieza de una variante de `enum`, y salen en
cualquiera. En `rampas`, cada `enum` tiene además su dial, con la aguja en el último valor que se ha creado o soltado, y
el `Option`, su apartado abierto o cerrado.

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
    pub tablero: Option<Tablero>,   // rampas, cinta, organigrama, insignias, ensayos o máquina
    pub aviso: Option<Aviso>,       // solo en este paso: por qué vía sigue el `if`, qué vuelta es
    pub linterna: Option<Linterna>, // el pánico: dónde alumbra la inspectora
}
pub struct Casillero {
    pub id: Id, pub nombre: String, pub tipo: String, pub mutable: bool,
    pub estado: EstadoCasillero,    // SinValor | Vivo | Movido { linea }
    pub tapado: bool,               // sombreado; campo aparte: un casillero tapado puede estar también movido
    pub contenido: Contenido,       // Valor(Copia) | Llave(Id) | Pase(Id) | Nada, o un compuesto con
                                    // sus campos dentro: struct, enum, tupla, array, closure
}
pub struct Taquilla {
    pub id: Id, pub numero: u16,    // de ejemplo: se numeran desde 08 y se avisa una vez
    pub forma: FormaTaquilla,       // Texto { texto } | Estante { elementos } | Guardarropa { perchas }
    pub ocupado: usize, pub capacidad: usize,
    pub estado: EstadoTaquilla,     // Ocupada | Vaciada { linea }
}
pub struct Pase {
    pub id: Id, pub tipo: TipoPase, // Visita (&) | Obra (&mut)
    pub sobre: Destino,             // Casillero(Id) | Elemento { taquilla, indice }
    pub titular: Option<Id>,        // casillero que lo guarda; None = pase temporal de un método
    pub desde: u16, pub ultimo_uso: u16, // la cinta de tiempo (NLL)
    pub hilo: Option<String>,       // el hilo de latón que lo ata a otros: `'a`
}
```

### 6.9.3 Operaciones

Cada operación es una tabla en línea con `op` y sus campos. Hay 44 [ME01-ME03, VI03]: las 17 de la primera
tabla, que son las del plan original, 21 más que piden las láminas L08 a L19 y 6 que pidieron L02, L03 y L04. Cada operación nueva es
el peldaño 5 de la escalera de contribución.

| `op` | Campos | Efecto en la escena | Errores que puede dar |
|---|---|---|---|
| `entrar` | `funcion`, `argumentos` (`{ parametro, valor }`, y `tipo` si no se deduce), `firma` (su línea, si no es la del paso) | Pone una bandeja encima; cada argumento se mueve, copia o presta a su parámetro | Los de mover y prestar |
| `volver` | `valor`, `a`, `hilos` (los parámetros atados al resultado con el mismo `'a`), `tubo` (vuelve por `?`), todos opcionales | Retira la bandeja de arriba, liberando lo suyo, y entrega el valor abajo | E0515 (devolver un pase a algo de la bandeja que se retira; verificado: ``cannot return reference to local variable``) y, antes, E0106 por `declarar_funcion` si la firma no dice de quién es el pase |
| `abrir_ambito` | Ninguno | Abre un bloque `{` dentro de la bandeja | Ninguno |
| `cerrar_ambito` | Ninguno | Cierra el bloque más interno: vacía, **en orden inverso**, las taquillas de los casilleros que aún tienen llave | E0597 |
| `declarar` | `variable`, `tipo`, `mutable`, `valor` (sin él, `let x;`) | Casillero nuevo; si ya hay uno con ese nombre, el viejo queda tapado | Ninguno |
| `asignar` | `variable`, `valor` | Cambia el valor o da el primero. No cuenta como uso (6.9.4). Con E0384, un valor de los que se copian no entra: el casillero se queda como estaba | E0384, E0506 |
| `mover` | `de`, `a`, `mas` (para `let a = de + &mas;`), `mutable` (para `let mut a = b;`) | La llave pasa de `de` a `a`; `de` queda con el gancho vacío y el sello «Movido». Con `mas`, su texto crece con una copia del otro, que solo se mira | E0382, E0505; error de validación si el tipo es `Copy` |
| `copiar` | `de`, `a` | Fotocopia: los dos valen | E0382; error de validación si el tipo no es `Copy` |
| `clonar` | `de`, `a` | Taquilla nueva con el mismo contenido y llave nueva; relojito «esto cuesta» | E0382, E0502 |
| `prestar` | `de`, `a` (sin él, pase temporal), `tipo` (`visita` u `obra`), `elemento` o `tramo` (`&palabra[0..3]`), `motivo` | Crea un pase cuya cinta va desde esta línea hasta su último uso | E0382, E0596, E0499, E0502 |
| `usar` | `variable` | Mira el valor o usa el pase que guarda. No crea un pase temporal: contaría para el comprobador y lo separaría del prototipo verificado [verificado en S3] | E0382, E0381, E0502 |
| `modificar` | `variable`, `nuevo`, `capacidad` | Cambia el contenido a través del dueño `mut` o de un pase de obra | E0596, E0502, E0499 |
| `empujar` | `vec`, `valor`, `capacidad` | Añade al estante; si estaba lleno, se muda entero a otra taquilla (con la capacidad que diga la sonda) y la de antes queda vacía | Los de prestar (obra) |
| `imprimir` | `texto` | Añade una línea a la terminal de la lámina | Error de validación en modo revisión |
| `declarar_funcion` | `nombre`, `parametros`, `retorno` | Comprueba las reglas de elisión de *lifetimes* | E0106 |
| `panico` | `mensaje`, y lo que alumbra (`variable`, `elemento`, `tramo`) | Llega la inspectora con la linterna a esta línea | Ninguno (es de ejecución) |
| `soltar_ficha` | `valor`, `puerta` (solo si depende de un `if`) | Escena `rampas`: la ficha cae por la primera rampa que encaja, y se ve lo que sale de su compartimento. Sin `else`, en un `if let` puede seguir de largo | Ninguno: E0004 lo da `rampas`, antes de que caiga nada |

Las demás:

| `op` | Para qué | Errores que puede dar |
|---|---|---|
| `insertar`, `sacar` | `mapa.insert(clave, valor)`; `pop` y `remove`, por hueco o por clave | Los de prestar (obra); E0382 de lo que se guardó |
| `recorrer` | Una vuelta de `for x in &v`, `&mut v` o `v`; sin `elemento`, el bucle termina | Los de prestar o mover |
| `llamar` | Llamar a una *closure*; con `una_vez`, entrega lo que lleva | E0382, E0596 |
| `calcular` | Cambiar un número con otro: `total += 5` | E0384; el pánico, si no cabe |
| `entregar` | Lo que vale un bloque o una función por su última línea | Ninguno |
| `decidir`, `vuelta` | Por qué vía sigue un `if`, y qué vuelta del bucle es. Sin `resultado`, la aguja aún no se sabe hacia dónde va: es el semáforo en gris de un `if` que no recibe un `bool` | Ninguno |
| `circuito`, `frenar`, `saltar`, `acabar` | Un bucle con sus paradas (`loop`, `while` o `for`), `break` (con `valor` y etiqueta), `continue`, y el final de un `while` o un `for` | Ninguno; el guion no compila si la línea no dice de verdad `break`, `continue` o la condición |
| `rechazar` | El Escribano para por algo que no es de préstamos (E0308, E0425, un `;`...). Con `tubo`, dibuja el de un `?` que no lleva a ninguna parte | El que declara el guion: el motor no lo calcula, y lo confirma `rustc` |
| `declarar_formulario`, `declarar_selector` | Un `struct` y un `enum`, con `copia` si llevan `#[derive(Clone, Copy)]` | E0106, si guarda un pase sin `'a` |
| `rampas` | `match` con sus puertas. Con `forma = "if_let"` o `"let_else"`, una sola puerta y, si lo hay, un `"else"` | E0004, con las variantes que faltan. Una rampa a la que no llega nada sale con su aviso |
| `cinta`, `arrancar`, `pasar`, `recoger` | Un iterador: se monta, alguien recoge, pasa cada pieza | Ninguno; sin `arrancar`, no se mueve nada |
| `despacho`, `visitar` | Módulos, funciones, constantes, formularios, selectores, campos y variantes; un `archivo` sin dar de alta (un `modulo` encima lo da de alta) y otro `edificio` (otro *crate*). Se piden por su ruta, escrita como en el código, `desde` donde se está | E0603, E0616, E0433 |
| `tarjeta_de_visita` | `use`, con `como` si lleva `as`. El camino se recorre una vez y queda apuntado | E0603, E0432 |
| `insignia`, `otorgar`, `trabajar` | `trait`, `impl … for …` y usar una habilidad | E0046; dentro de un molde que no la pide, E0369, E0277 o E0599 |
| `oferta`, `tallar`, `contratar` | Un genérico (o un estante de `Box<dyn …>`), usarlo con un tipo y meter a alguien en el estante | E0277 |
| `ensayo` | Una prueba, verde o roja | Ninguno; `rustc` ejecuta la prueba de verdad |
| `etapa` | Una de las cuatro paradas de la máquina del Escribano | Ninguno |

**Valores.** Los mismos en todas partes: al declarar, al asignar, en un argumento, dentro de otro valor
y en lo que devuelve `volver`. Los que salen de una variable dicen cómo: `{ mover = "botin" }`,
`{ copiar = "n" }`, `{ clonar = "botin" }` y `{ pase = { de = "botin", tipo = "visita" } }`; por eso
`entrar` no necesita un `modo` aparte. Los compuestos llevan valores dentro: `formulario` (un `struct`),
`variante` (un `enum`, `Some`, `Err`...), `tupla`, `fila` (un *array*), `estante` (un `Vec` de cualquier
cosa), `guardarropa` (un `HashMap`) y `navaja` (lo que captura una *closure*). Un sitio puede ser un
campo, `ficha.dueno`, o lo que mira un pase, `*ficha`. Los sencillos: `{ entero = 5 }`,
`{ decimal = "2.5" }`, `{ booleano = true }`, `{ caracter = "G" }`,
`{ literal = "Línea 1" }` (un `&'static str`, rótulo fuera de la consigna), `{ texto = "oro" }` (un
`String` en la consigna) y `{ lista = [100, 250] }` (un `Vec` en la consigna). Con `String::from` o
`vec!`, la capacidad es igual a la longitud en `rustc 1.100` [verificado con una sonda], pero no es
una promesa del lenguaje: cualquier capacidad que un guion escriba después de modificar o empujar
necesita una **sonda** que la imprima (6.9.8). Si no la hay, la chapa dice «capacidad: suficiente».

### 6.9.4 El comprobador de préstamos de juguete

**Qué modela:** las reglas de propiedad y préstamo del Libro con **préstamos no léxicos** (NLL): un
pase vive desde que se crea hasta su **último uso**, no hasta la `}`. Enseñar la regla antigua sería
enseñar algo falso desde 2018. Trabaja en dos pasadas:

1. **Tiempos de vida** (*lifetimes*). Antes de aplicar nada, recorre el guion entero y calcula,
   para cada pase guardado en una variable, el último paso en que se usa esa variable. Un pase
   temporal (el `&mut` implícito de `botines.push(...)`) vive solo en su paso. **Asignar no es usar**:
   sobrescribir una variable no lee el valor viejo, así que no alarga la vida de su pase, y el
   sombreado la corta [verificado en S3].
2. **Aplicación.** Recorre los pasos en orden y, antes de cada operación, mira qué pases están vivos.

Que los tiempos de vida se calculen para todo el programa **no significa que se dibujen enteras desde el
principio**: antes de responder, la lámina solo enseña las cintas hasta la línea actual, con el
extremo abierto (6.9.7). Si no, la cinta completa enseñaría el solape, que es justo la respuesta de
«¿Compila?».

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

**Reglas y lo que responden**, comparadas con `rustc 1.100` en los mismos programas [verificado en
ME02 con 136 programas escritos a mano y miles al azar]:

| Situación | Código | Línea principal | Líneas relacionadas |
|---|---|---|---|
| Usar o mover algo cuya llave se entregó | E0382 | El uso | Donde se movió; donde se declaró («no es `Copy`») |
| Dar valor dos veces a un casillero sin `mut` | E0384 | La segunda asignación | La primera |
| Pedir un pase de obra de un casillero sin `mut` | E0596 | El préstamo. Si se piden en dos o más líneas, un solo error, en la **declaración** | Ninguna; o, si son varias, todas esas líneas |
| Cambiar algo a través de un pase de visita, o un campo de algo sin `mut` | E0594 | La asignación | Ninguna |
| Pase de obra con otro pase de obra vivo | E0499 | El segundo préstamo | El primero; su último uso |
| Pase de obra con uno de visita vivo, o al revés | E0502 | El préstamo nuevo | El que estaba vivo; su último uso |
| Mover algo que tiene un pase vivo | E0505 | El movimiento | La declaración; el préstamo; su último uso |
| Asignar a algo que tiene un pase vivo | E0506 | La asignación | El préstamo; su último uso |
| Cerrar un bloque cuando un pase a algo de dentro se usa después | E0597 | El préstamo | La declaración; la `}`; el uso posterior |
| Devolver un pase a algo de la bandeja que se retira | E0515 | El `&` devuelto | Ninguna |
| Usar un `let x;` antes de darle valor | E0381 | El uso | La declaración |
| Devolver una referencia sin decir de quién la toma | E0106 | El `&` de la firma | Los parámetros prestados, si los hay |

**E0597 se detecta en un sitio y se marca en otro:** el comprobador lo encuentra en el paso de la `}`,
pero su línea principal es la del préstamo, como en `rustc` (6.9.7) [verificado en S3].

**Los detalles que solo se ven preguntando a `rustc`** [ME02]. «Su último uso» de la tabla es, en
realidad, el **primer uso posterior** al choque. Además:

- **E0382: un solo aviso por entrega.** Si después se usan varias partes de lo entregado, señala el
  último de los usos de otra parte. Darle valor a un campo de algo entregado (`v.a = …`) ya es el error,
  pero desde ahí ese campo vuelve a contar como bueno.
- **Si chocan varios pases a la vez**, elige el que se pidió antes; y entre los que lo mantienen en pie
  (copias, re-préstamos), el más cercano al original.
- **Asignar a una variable prestada y sin `mut`** da solo E0506, sin E0384, si hay que vaciar su valor
  viejo.
- **E0597 con un `Vec`:** si el pase se guardó con `push`, también señala la declaración del `Vec`; con
  `insert` en un `HashMap`, no.
- **Al cerrar un bloque o una función** se vacían las variables en orden inverso, después los parámetros
  en orden inverso, y dentro de cada una sus campos y elementos en su orden.

La CI compara también el **conjunto de líneas relacionadas**, que son las que la lámina ilumina en
el paso del error: si la lámina iluminara una línea que `rustc` no menciona, enseñaría un motivo
inventado.

**Lo que no modela** (y por eso un guion no puede usarlo; si lo intenta, la CI lo para):

| Caso | Por qué el juguete se equivocaría |
|---|---|
| Préstamos en dos fases | `rustc` acepta `botines.push(botines.len())` aunque parezca un `&mut` con un `&` vivo [verificado]. Se escribe al revés, `usar` y después `empujar`, y sale bien |
| Bucles y ramas | Un guion es **una** ejecución; el comprobador real mira todos los caminos. Un bucle se escribe como pasos repetidos con la misma línea, y solo si `rustc` da el mismo resultado |
| Tipos con `Drop` propio que guardan referencias | Alargan la vida del préstamo hasta la `}` |
| Programas con varios errores | Un guion declara uno, y `rustc` tiene que dar solo ese |
| Entregar un `&mut` a otra variable y usar la vieja en la línea siguiente a un `push` | `rustc` señala como entrega la línea del `push`, y no la del `let`. Es una rareza de su mensaje: 1 de cada 12 000 programas al azar |

Los **campos separados** (`caja.a` y `caja.b` a la vez), los **re-préstamos** (`&mut *p`), los préstamos
que **pasan por funciones** y las ***closures*** ya se modelan [ME02]: cada pase lleva la lista de los
préstamos que mantiene en pie, y las funciones dicen cuáles devuelven con los `hilos` de `volver`.

**Cómo se vigila** [ME02]. En vez de `proptest`, un generador propio y determinista, sin dependencias:

- **Propiedades** (`tests/propiedades.rs`), con 2000 guiones al azar y con los 136 escritos: cada
  taquilla tiene como mucho una llave, una vaciada no tiene pases vivos, lo movido no guarda nada, se
  vacía en orden inverso y resolver dos veces da lo mismo. Con variables sueltas, además, nunca hay dos
  pases de obra vivos sobre el mismo casillero.
- **Contra `rustc`** (`tests/azar.rs`): programas al azar que respetan los tipos pero no la propiedad.
  Si el programa tiene un error, los dos tienen que dar el mismo, con las mismas líneas. `AZAR=5000`
  prueba más y `SEMILLA=7`, otros.
- **Un caso por regla** (`tests/casos/*.toml`): 136 programas, cada uno con lo que dice `rustc`.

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
| Taquillas | Hasta 3 por fila **si caben**, en orden de creación, numeradas desde 08; una vaciada queda como contorno punteado. A 480, la consigna mide 213 unidades: un tercio son 4 letras [medido en S3] |
| Texto | Una casilla por carácter, de 16 unidades por byte; las letras de 2 bytes ocupan casilla doble (cinta de teletipo). Un texto largo sigue en la fila siguiente de la cinta |
| Estante (`Vec`) | Una casilla por elemento y huecos libres hasta la capacidad; con más de 8 libres, se dibujan 8 y se dice cuántos faltan |
| Llave y pase | Curva desde la llave o el icono del pase hasta lo que abre o mira; un pase temporal flota junto al dueño con su motivo |
| Cintas de tiempo | No van en la lámina sino en el margen del código, alineadas con las líneas |
| Compuestos (`struct`, tupla, *closure*) | Si guardan alguna llave o algún pase, un casillero más alto con una fila por campo; si no, una sola línea [ME03] |
| Guardarropa (`HashMap`) | Una percha por pareja, con su resguardo y su abrigo |
| Tableros | Encima de todo lo demás, en filas de tarjetas |
| Conflicto | ✕ sobre el nodo culpable y realce de los nodos de las líneas relacionadas |

**Nada baja ni sube entre pasos.** En móvil, con las zonas una encima de otra, la consigna bajaría cada
vez que creciera el mostrador. Por eso `preparar` reserva para el mostrador el alto mayor de todos los
pasos (`disponer_con`), y el alto del dibujo es también el mayor de todos [verificado en S3].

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

- **Antes de responder** (en Aprendiz, con «Ver el mecanismo mientras pienso» y con los rayos X):
  las cintas de tiempo se dibujan **solo hasta la línea actual**, con el extremo abierto y la
  pregunta «¿hasta dónde llega?», y la narración no menciona usos posteriores. La cinta completa y
  la trama del solape aparecen solo **después de responder**. Regla de CI: una pista con
  `paso_guion` no puede pasar de la línea decisiva, y la narración de los pasos visibles antes de
  responder no puede citar líneas posteriores.
- **Pasos después del error:** se dibujan en gris con el rótulo «Lo que vendría después» y la
  narración en condicional (hacen falta para calcular los tiempos de vida).
- **E0597, la excepción:** la flecha está en la `}`, que es donde se detecta, y la línea marcada como
  principal es la del préstamo, unas líneas más arriba [verificado en S3].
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
| 3 | El orden de liberación es el real | **Sonda**: un programa gemelo con un tipo que imprime al vaciarse; la CI exige el mismo orden que la lámina. Es **obligatoria** si en un mismo paso se vacían dos o más taquillas [ME01] |
| 4 | Las capacidades dibujadas son las reales | Solo con una sonda que las imprima; sin ella, `--verificar` lo da por malo [ME01] |
| 5 | Ninguna línea con código se salta sin motivo | Cada línea con código tiene un paso o está en `lineas_sin_paso`, una lista de `{ linea, motivo }`. Una línea sin paso **no puede nombrar una variable que guarde un pase**: saltarla acortaría la vida del pase, y la lámina daría por válido algo que `rustc` rechaza (lo cazaría la triple coherencia, pero tarde) [verificado en S3]. Una sentencia de varias líneas la cubre el paso de cualquiera de ellas, y la firma de una función, su `entrar` [ME01] |
| 6 | Mover y copiar no se confunden | `mover` sobre un tipo `Copy` o `copiar` sobre uno que no lo es son errores de validación |
| 7 | Compilar y ejecutar no se mezclan | Un guion que no compila no puede tener `imprimir` ni `panico` |
| 8 | Lo hipotético se ve hipotético | Hipótesis y pasos posteriores al error, en discontinuo o en gris y rotulados |
| 9 | Lo simplificado se declara | Si el guion omite algo, `simplificado` es obligatorio y la lámina lleva el sello «Simplificado» |
| 10 | El motor no improvisa | Solo existen las 45 operaciones; un caso que no modela no se puede escribir. La única que no calcula nada es `rechazar`, y `rustc` tiene que dar justo ese error |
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
  import type { PasoGuion } from '#lib/nucleo/generado/tipos';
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

**Hecho todo VI01** (lo que cambió está en 6.15, punto 34): las cintas de tiempo en el margen del código,
«Reproducir» y «Pausar», la vista de tabla, el enlace código-lámina en los dos sentidos y Ferro. Los datos salen
del motor: `cintas` (con su dueño), `enlaces` (qué letras de cada línea son cada pieza) y `tabla` (las
columnas de la tabla accesible) [ME01-ME03].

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

**Cómo están hechos** [ME04]. Un minijuego es un TOML en `contenido/distritos/*/minijuegos/`: qué piezas
hay y dónde pueden ir. El motor no guarda nada: `minijuego(id)` da el tablero y la jugada inicial, y
`jugar(id, jugada)` recibe **dónde está cada pieza** y devuelve la vista entera: las piezas con sus
sitios válidos, el código que sale de esa jugada, el error del Escribano si lo hay, qué falta, y la frase
que se anuncia. Coger, mover y soltar es cosa de la interfaz; deshacer es volver a pedir la jugada
anterior.

- Cada jugada se convierte en un **programa de Rust** y en un guion, y decide el mismo comprobador que
  en las láminas. `cargo xtask contenido --verificar` compila con `rustc` una jugada de cada clase
  (la que gana y una por cada error), y las pruebas del *crate*, muchas al azar.
- Al validar se prueban **todas** las jugadas (hasta 10 000): tiene que haber alguna que gane, y la
  inicial no puede ser una de ellas.
- **No dan nada ni guardan nada**: el plan no dice qué recompensa tienen ni si cuentan para el dominio.
  Si se decide, es una acción nueva del núcleo.
- **La pantalla vale para los cuatro** [VI05]: se coge una pieza y se elige un sitio, arrastrando, tocando o con el
  teclado, y siempre se puede deshacer. Son `M1-carga-del-furgon` (El Puerto),
  `M2-plano-del-archivo` (el Archivo), `M3-puertas-del-casino` (el Casino) y `M4-turno-de-guardia` (la Torre del Reloj). Un plan
  del Jefe los pide como una lámina: `:::visual M1-carga-del-furgon`.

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
| 4 | 4 | Igual; `maleta` mira su taquilla (`usar` no crea un pase temporal; dibujarlo pediría uno «decorativo» que el comprobador no mire) | Igual | `maleta` |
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

#### G05-clonar: encargar una taquilla gemela (compila, con sonda)

```toml
# contenido/distritos/05-el-puerto/guiones/G05-clonar.toml
id = "G05-clonar"
titulo = "Encargar una taquilla gemela"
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
narracion = "Un estante en la taquilla 08 con dos huecos, los dos ocupados."

[[paso]]
linea = 3
ops = [{ op = "prestar", de = "botines", a = "primero", tipo = "visita", elemento = 0 }]
narracion = "`primero` recibe un pase de visita al hueco 0. Su cinta empieza aquí. ¿Hasta dónde llega?"

[[paso]]
linea = 4
ops = [{ op = "prestar", de = "botines", tipo = "obra", motivo = "push necesita un pase de obra" }]
narracion = "`push` necesita un pase de obra, pero el pase de visita de `primero` sigue vivo. Artículo E0502. No mira si queda sitio: mientras alguien visite, no hay obras."
hipotesis = "Si no quedara sitio, `push` podría tener que mudar el estante a otra taquilla más grande, y el pase de `primero` miraría un estante vacío. Por eso existe la regla, aunque hoy quedara sitio."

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

La hipótesis dice «podría», no «se muda»: que la memoria cambie de sitio depende del asignador, y la
lámina no afirma lo que no se puede comprobar. La mudanza explica **por qué existe** la regla, no
**cuándo se aplica**: el Escribano no mira la capacidad. Por eso hay una variante de contraste,
`G06-estante-hueco`, con `Vec::with_capacity(10)` y huecos de sobra, que da el mismo E0502
[verificado con `rustc` 1.100], con su «¿Compila?» en el banco para el malentendido «con hueco
libre, sí se puede». Antes de responder, la cinta de `primero` se dibuja abierta (6.9.7): el paso
3 no dice que llega hasta la línea 5.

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

**Retos sin guion propio** **[canon K96]**. Hay 69 guiones para 557 retos y el campo `guion` es
opcional, pero el juego promete lámina tras cada fallo, en los rayos X y en el refuerzo de Reme.
La regla de respaldo: un reto sin `guion` usa el **guion canónico de su concepto principal** (uno
por llave, campo `guion` de `conceptos.toml`), con su propio ejemplo y no con el código del reto:
sin sincronía de líneas y con el sello «Simplificado»; los rayos X de ese reto solo resaltan
líneas. Los retos N2 y N3 de las paradas 5 y 6 (propiedad y préstamos) y los de cintas de la 13 (6.15, punto 117) llevan
siempre guion propio, y la CI lo exige. La cifra de 69 guiones se recalcula con esta regla al
repartir los retos (CO10), y el reparto de guiones por parada se lleva a 7.4.1 c.

| Guion | Programa | Resultado real [verificado] | Lo que enseña la lámina |
|---|---|---|---|
| `G06-visitas` | Dos pases de visita a la vez y, cuando terminan, un `push_str` | Compila: «planta baja y planta baja» y «planta baja, patio sur»; la sonda imprime capacidades 11 y 22 | Muchos pases de visita conviven; el de obra llega cuando ya no queda ninguno vivo. Es la mitad «compila» del par de contraste con G06-estante |
| `G14-pase-colgante` | Un pase a una variable de un bloque interior, usado fuera | E0597 en 5:16, con relacionadas 4, 6 y 7 | La cinta de `pase` **sobresale** de la de `llave` entre las líneas 6 y 7: rayado rojo en el margen del código |
| `G06-firma-sin-dueno` | `fn crear_llave() -> &String` | E0106 en 1:21 | Un solo paso: el Escribano para en la firma y no lee los cuerpos; la hipótesis explica por qué el arreglo es devolver el `String` entero |

[Detalle: motor de visualizaciones y los seis guiones](plan/secciones/motor-de-retos-y-contenido.md#4-motor-de-visualizaciones)
y [prototipo verificado del comprobador](plan/secciones/motor-de-retos-y-contenido.md#apéndice-a-prototipo-verificado-del-comprobador-de-préstamos-de-juguete)

---

## 6.10 Taller de escritorio y seguridad

### 6.10.1 Qué es

El **taller** solo existe en la versión de escritorio. Allí el jugador escribe código Rust de
verdad y lo compila con **su propio `rustc`**: las cajas del distrito en modo escritura (`J03` a
`J16`; `J00` a `J02` son siempre de montaje y, sin el taller preparado, cualquier caja se juega con
el montaje **[canon K98]**), los encargos sobre las etapas de `examples/`, las fases del Banco
Central y el taller libre.
El código se compila hacia `wasm32-wasip1` y se ejecuta dentro de wasmtime, sin acceso a archivos,
red ni variables de entorno.

Instalar Rust es parte de aprender Rust: si el equipo no lo tiene, el taller lo detecta y abre
**«Preparar el taller»** (`/taller/preparar`; antes «golpe 0», K20), que explica cómo instalar
`rustup` y, tras confirmar, ejecuta `rustup target add wasm32-wasip1` mostrando su salida en vivo.
La guía explica qué contestar cuando `rustup-init.exe` pregunta si instalar Visual Studio
Community (varios GB y permisos de administrador), porque un principiante elegiría la primera
opción: **solo para el taller**, la opción 3 (no instalarlo), porque los *targets* WASM enlazan con
`rust-lld`; **también para las 14 etapas y el clásico con `cargo run`**, instalar las Build Tools,
con el aviso del tamaño y de los permisos. Con `rustup-init -y` no hay pregunta: sin Visual Studio
avisa con «installing msvc toolchain without its prerequisites» y sigue, así que esta parte de la guía
es para quien lo instala a mano [verificado en S2]. Si se instala `rustup` con el juego abierto, «Preparar el
taller» lo encuentra sin reiniciar el juego (6.10.3). El resto del juego funciona sin Rust instalado.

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

Son los **únicos** que la interfaz puede llamar. Cada uno está en tres sitios: `build.rs` (con
`AppManifest::commands`, Tauri rechaza los que no estén), su permiso en
`capabilities/predeterminada.json` y el `generate_handler!` de `main.rs`; una prueba comprueba que
coinciden. Sin *plugins* `shell` ni `fs`: la interfaz no puede lanzar procesos ni leer archivos. El
*plugin* de los diálogos solo lo usa Rust, y la interfaz nunca ve una ruta.

**Enlaces externos.** El escritorio abre el Libro en español, «Abrir en el Playground oficial», el
repositorio de «Ver cómo está hecho», rustup.rs y la página de descargas con `tauri-plugin-opener`
(6.3.1), con un permiso de capacidad limitado a `https://doc.rust-lang.org/*`, la dirección de la
traducción al español, `https://play.rust-lang.org/*`, `https://github.com/<repositorio>/*` y
`https://rustup.rs/*`. La interfaz intercepta los enlaces externos para que pasen por `openUrl`, y
el *backend* bloquea con `on_navigation` cualquier navegación de la ventana fuera del origen de la
app: un `<a href>` nunca saca la ventana del juego a una página remota.

Tres cosas que S9 dejó fijadas [verificado en S9]:

- **La ventana se crea en el código.** `on_navigation` no se puede poner desde `tauri.conf.json`: la
  ventana lleva `"create": false` y se crea en `setup` con `WebviewWindowBuilder::from_config`. Lleva
  también `on_new_window`, que lo deniega todo (`Deny`).
- **Nunca `opener:default`**, que permite cualquier `http`, `https`, `mailto` y `tel` y enseñar archivos
  en el Explorador. Solo `opener:allow-open-url` con su lista. El *plugin* compara el texto tal cual con
  un patrón, así que la interfaz manda la dirección normalizada (`new URL(href).href`):
  `https://rustup.rs`, sin la barra final, no encajaría.
- **La publicación borra `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`** en la primera línea de `main`: con
  esa variable, cualquiera abriría el puerto de depuración de la app (6.10.8).

| Comando | Qué hace |
|---|---|
| `estado_taller` | Busca Rust **sin depender del PATH heredado** (un programa de Windows se queda con el PATH que tenía al arrancar): primero en `%CARGO_HOME%\bin` o `%USERPROFILE%\.cargo\bin`, después en el PATH de usuario leído del registro (`HKCU\Environment`). Resuelve la ruta real con `rustup which rustc` (o `rustc --print sysroot`) y desde ahí llama a ese `rustc.exe` directamente, sin el proxy de `rustup`. Comprueba `rustc --version` (exige 1.85 o posterior por la edición 2024) y el objetivo con `--print target-libdir --target wasm32-wasip1`. `rustup which rustc` depende de la carpeta de trabajo: desde el repositorio elige la 1.100.0 de `rust-toolchain.toml`; desde el menú Inicio, la versión por defecto del jugador, que es lo correcto [verificado en S9] |
| `preparar_taller`, `parar_taller` | Solo tras pulsar «Preparar el taller» y confirmar: `rustup target add wasm32-wasip1`, con cada línea en cuanto sale, por un `Channel`. `parar_taller` corta lo que se esté compilando o ejecutando |
| `reto_del_taller` | Con qué se empieza un reto: archivos, firmas y pruebas visibles. De las ocultas, solo el nombre |
| `comprobar_codigo` | `rustc --emit=metadata`: tipos y préstamos sin generar código, para avisar mientras se escribe. Usa **el mismo prefiltro, el mismo entorno, la misma carpeta temporal (con `--out-dir` dentro de ella) y el mismo Job Object** que `probar_reto`, porque las macros se expanden igual. Solo puede haber un `rustc` vivo por ventana: el nuevo cierra al anterior |
| `probar_reto` | El recorrido del diagrama, con uno o varios archivos y en las cuatro formas de T13. Avisa por un `Channel` de por dónde va. Con `forma = "cerradura"` lanza los atracos: por eso no hay `jugar_atraco` |
| `medir_proyecto` | Lo que mira la rúbrica del Banco Central (K38): el atraco, las pruebas propias y las chapuzas que cazan, los avisos, los nombres, las funciones largas, los comentarios y los módulos. La nota la pone el núcleo |
| `probar_respuesta` | Una respuesta que el juego no conocía (2.4.5). Si funciona, la apunta en `propuestas.json` |
| `probar_programa`, `probar_pruebas_propias` | El taller libre: ejecuta un programa con lo que se teclea, o pasa sus `#[test]` |
| `etapas_del_taller`, `copia_de_etapa`, `ejecutar_etapa`, `probar_etapa`, `comprobar_encargo` | Las 14 etapas y los encargos T14 |
| `leer_trabajo`, `guardar_trabajo`, `olvidar_trabajo`, `abrir_en_editor` | El código a medias (2.11.2). `abrir_en_editor` usa Visual Studio Code si está y, si no, abre la carpeta |
| `cuantas_propuestas`, `exportar_propuestas` | «Exportar propuestas» |
| `lista_de_partidas`, `cargar_partida`, `guardar_partida`, `copias_de_partida`, `restaurar_copia`, `borrar_partida`, `partidas_borradas`, `recuperar_partida`, `vaciar_borradas`, `exportar_partida`, `importar_partida` | Persistencia (6.5.7). El identificador solo puede tener la forma `p-3f9a1c2e`: es el nombre de la carpeta |
| `guardar_archivo` | «Guardar como» para lo que se exporta como texto: el diario de sesión y lo que se ha enviado. La interfaz pone el contenido y un nombre; la carpeta la elige quien juega en el diálogo de Windows |
| `datos_uso_enviar`, `datos_uso_borrar` [usuario U04] | Solo en la compilación de publicación con la *feature* `datos-uso` y si la partida comparte (desde H2, ES07): validan con `datos-uso` y envían con un `POST` a una dirección fija en el código, que la interfaz no puede elegir. Sale lo que entendió el validador, no el texto que llegó. La CSP de la ventana no cambia (6.11.6) |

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
| Se queda sin tiempo | Combustible agotado o interrupción por época | «Tu programa lleva 2 segundos en la prueba “Dos herramientas...” y lo hemos parado» |
| Trampa sin mensaje de pánico (pila agotada u otra causa) | El taller distingue el tipo de trampa que devuelve wasmtime. En `wasm32-wasip1` una recursión sin fin acaba en una trampa por pila agotada o acceso fuera de memoria, sin texto en la salida de error | «Tu programa se ha quedado sin pila en la prueba “...”. Suele pasar cuando una función se llama a sí misma sin parar.» |

La ficha `rc-...` cambia en cada compilación. Es una **barrera contra accidentes, no contra trampas
deliberadas**: el código del jugador está en el mismo *crate* y podría leer `__arnes::FICHA`
[verificado: una función del jugador con `println!("{} ok", __arnes::FICHA)` y
`std::process::exit(0)` produce el «ok»]. Por eso el prefiltro rechaza los identificadores que
empiezan por `__arnes` o `__pruebas` (6.10.8), y el módulo puede llevar un nombre aleatorio por
compilación. Como el taller juzga en el equipo del propio jugador, hacer trampa solo le engaña a él. **Una instancia nueva por prueba:** el módulo se compila una vez y se instancia N veces
con el número de prueba como argumento; así un pánico en la prueba 3 no oculta el resultado de la 4.

**Regla de las firmas.** Si el jugador cambia una firma (por ejemplo, `mochila: String`), los
errores de compilación caen en líneas del **arnés**, que el jugador no ve [verificado: tres E0308
en líneas del arnés]. El taller entonces no enseña esas líneas, sino: «Las pruebas esperan esta
firma: `fn anadir_herramienta(mochila: &mut String, herramienta: &str)`. La tuya es distinta. El
Escribano dice: expected `String`, found `&mut String`.»

**Otras formas:** en los retos de forma `programa` (el jugador escribe `main`) no hay arnés: cada
prueba ejecuta el módulo con su entrada y sus argumentos y compara la salida con las reglas de
6.7.2. En La Maqueta, donde el jugador escribe pruebas `#[test]`, **el taller no usa libtest**: en
libtest de Rust 1.100.0 (`library/test/src/lib.rs`, regla `ignore_because_no_process_support`),
cualquier objetivo `target_family = "wasm"` que no sea emscripten marca como **ignoradas** las
pruebas con `should_panic`, así que una prueba correcta del jugador saldría «ignorada» y no cazaría
ninguna chapuza [verificado en S10]. En su lugar, el taller lee con `syn` las funciones `#[test]` y su
`should_panic(expected = "...")`, genera un `main` que elige la prueba por número (igual que el arnés
de `J06`) y ejecuta cada prueba en su propia instancia. Una prueba `should_panic` pasa si la
instancia acaba en trampa y la salida de error trae un mensaje de pánico que contiene `expected`; si
no lo contiene, el taller enseña la traducción de `panic did not contain expected string`. El arnés
distingue tres casos: pánico esperado, pánico con otro mensaje y ausencia de pánico. Para el jefe
de los impostores (`J15`), las pruebas del jugador deben pasar con la implementación buena y
fallar con cada impostor.

**Cómo se hace sin mover ninguna línea** [verificado en S10]: los atributos `#[test]` y
`#[should_panic]` se borran con espacios; antes de la llave de cierre de cada módulo se ponen funciones
puente hacia sus pruebas; el `main` del jugador pasa a llamarse `_ain`, y se compila con `--cfg test`
(no con `--test`, que trae libtest). Límites de esta versión: no busca pruebas en archivos aparte (`mod
tests;`) ni dentro de funciones, y una prueba que llame a `main()` no compila. Al comparar textos con
libtest, cuidado: desde hace poco añade **dónde** está la prueba que no entró en pánico (`test did not
panic as expected at src\lib.rs:10:8`).

### 6.10.5 Compilación, ejecución y límites

```text
rustc --edition 2024 --crate-name golpe --crate-type bin
      --target wasm32-wasip1 --error-format=json --color never
      -C debug-assertions=on -C overflow-checks=on
      src/main.rs -o golpe.wasm
```

Los argumentos los pone el *backend*, nunca la interfaz. Límites del canon (d.17), calibrados en S2:

| Fase | Medida | Valor |
|---|---|---|
| Antes de compilar | Tamaño máximo del código | 16 KB y 400 líneas en total (en T14, solo el código: abajo); hasta 6 archivos si el reto los admite |
| | Prefiltro (6.10.8) | Mensaje claro, sin compilar |
| Compilación | `rustc` directo, sin Cargo (sin dependencias ni `build.rs`), llamado por su ruta real (6.10.3); con varios archivos si el reto los declara (`[[archivo]]`) y con biblioteca (que se llama `golpe`, como el binario) y binario en dos invocaciones si hay `src/lib.rs` | El tope de 20 s cuenta para las dos invocaciones juntas [verificado en S10] |
| | Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME`, `RUSTUP_TOOLCHAIN` y `RUSTUP_AUTO_INSTALL=0` (para que `rustup` nunca intente instalar una versión en mitad de una compilación con tope de 20 s; nombre de la variable [verificado en S2]); trabajo en la carpeta temporal | Ninguno |
| | Job Object de Windows: memoria, procesos activos, matar al cerrar | 1 GB; **≤ 8 procesos**; 20 s de reloj |
| Ejecución | wasmtime sin carpetas abiertas, sin red, sin variables de entorno | Ninguno |
| | Combustible e interrupción por época | ≈ 2 a 5 s por prueba (2000 ms por defecto; el bucle infinito se corta a los 1,82 s [medido en S2]) |
| | Memoria lineal | 64 MB |
| | Salida estándar y de error a tuberías en memoria con tope | 64 KB |
| | Azar y relojes de WASI fijados | Un `HashMap` se recorre siempre igual; una prueba no falla «a veces» |

**Cómo se ejecuta cada prueba** (`crates/taller/src/ejecutar.rs`): el `Engine` de wasmtime se crea
una vez con combustible e interrupción por época activados (un hilo avanza la época cada 20 ms);
el `Module` se compila una vez; por cada prueba se crea un `Store` nuevo con un contexto WASI que
solo tiene entrada y salidas en tuberías de memoria (`MemoryInputPipe`, `MemoryOutputPipe` de 64 KB)
y el número de prueba como argumento, sin variables de entorno, sin carpetas abiertas y sin red, y
con `StoreLimits` de 64 MB y una sola instancia.

**Los nombres en la LTS 48** [verificado en S2], que es la que se usa (6.3.1):

| Pieza | Nombre |
|---|---|
| Combustible | `Config::consume_fuel` y `Store::set_fuel` |
| Época | `Config::epoch_interruption`, `Store::set_epoch_deadline`, `Store::epoch_deadline_callback` y `Engine::increment_epoch` |
| Tuberías | `wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe}` |
| Límites | `StoreLimitsBuilder` |
| Contexto WASI p1 | `WasiCtxBuilder::build_p1` y `wasmtime_wasi::p1::add_to_linker_sync` |
| Cómo acabó la instancia | `Trap::{StackOverflow, Interrupt, OutOfFuel}` e `I32Exit` |

**El tiempo se mira en el reloj, no contando épocas** [medido en S2]. Contando 20 épocas de 100 ms, el
corte llegaba a los 2,13 s, y con 19, a los 1,88 s en el equipo de desarrollo pero a los 2,02 s en la
CI: en un equipo cargado, el hilo que avanza la época se despierta tarde. Por eso, en cada aviso, un
`epoch_deadline_callback` compara el tiempo real con 1,8 s y decide si interrumpe o sigue
(`UpdateDeadline::Interrupt` o `Continue(1)`).

**La falta de memoria se reconoce por el mensaje de Rust** («memory allocation of N bytes failed»), no
por el tipo de error de wasmtime [verificado en S2].

**Por qué así:**

- **`wasm32-wasip1` y no un `.exe`:** aislamiento real (el programa no puede tocar archivos ni red
  aunque lo intente) y no hace falta el enlazador de MSVC, porque los *targets* WASM enlazan con
  `rust-lld`, que viene con `rustup` [verificado: está en la *toolchain* del usuario]. Compila
  también en un Windows **sin** Build Tools [verificado en S2, en Windows Sandbox].
- **Hasta 8 procesos, no 1:** `rustc` lanza el enlazador como proceso hijo; con un límite de un
  proceso fallarían todas las compilaciones. `rustc` se crea en pausa, entra en el Job Object y solo
  entonces empieza a correr: no hay ningún momento en que esté fuera.
- **La versión de Rust del jugador puede no ser la 1.100.** El taller juzga por **pruebas** (pasa o
  no pasa), no por el texto de los mensajes, así que es robusto. Si es anterior a la 1.85, pide
  `rustup update`.
- **wasmtime o wasmi:** se empieza con wasmtime 48, la versión con soporte largo (el *sandbox* es su
  producto principal y está muy auditado; 6.3.1 explica por qué la LTS). Si el **programa** del instalador pasa de 25 MB, se cambia a wasmi 2.0.6,
  un intérprete pequeño también con combustible (K71). Hoy cabe: 21,0 MB con el perfil `escritorio`
  (6.4.2) [medido, 23-12-2026], de los que `syn` con `full` ponía unos 2 [medido en S10, con el perfil de serie]. Antes de cambiar de intérprete, buscar las
  `#[test]` con las fichas de `rustc_lexer`, que ya es dependencia, ahorraría esos 2 MB.
- **Salida demasiado larga:** cuando el programa escribe más de la capacidad de la tubería, la
  escritura falla y la instancia termina con error, **sin** ningún `panic!` [verificado en S2 con
  wasmtime-wasi 48]. El taller lo distingue mirando si la salida llegó al tope de 64 KB y lo cuenta
  como «salida demasiado larga», no como un fallo de su código.
- **Ejecutables auxiliares:** cualquiera que se reparta enlaza el CRT estático (`-C
  target-feature=+crt-static`), porque un Windows limpio no trae `VCRUNTIME140.dll`. La app de Tauri ya
  lo hace [verificado en S2].
- **Barras en los mensajes:** en Windows, `rustc` dice `--> src\banda.rs:6:27` en los módulos. El campo
  `archivo` va normalizado, y el Escribano normaliza también el texto [verificado en S10].
- **Las etapas con `rand` (encargos T14).** Con «`rustc` directo, sin Cargo» no hay forma de enlazar
  `rand`, y con Cargo tampoco sin Build Tools: el árbol real del clásico es `rand 0.9.5`, con
  `rand_chacha`, `ppv-lite86`, `zerocopy 0.8.66`, `rand_core` y `getrandom 0.3.4`, y `zerocopy` y
  `getrandom` tienen `build.rs`, que se compila para el propio Windows y necesita el enlazador de
  MSVC; además harían falta las fuentes sin red, y una biblioteca precompilada no sirve porque el
  Rust del jugador puede no ser la 1.100. Por eso **la copia de la etapa que recibe el jugador
  cambia `rand` por un módulo `azar` de unas 55 líneas [medido en S10] incluido en la plantilla**: un
  generador *xorshift* con las mismas llamadas que usa la etapa, que toma la semilla del número de
  prueba. Trae las dos formas de rango (`a..=b` y `0..n`) y los *traits* `Rng` y `seq::SliceRandom`,
  para que las líneas `use` sigan iguales; dentro de un módulo (etapa 09) se escribe `crate::azar::`.
  Una nota del reto explica por qué. Así T14 compila sin red ni Build Tools y da resultados
  deterministas en las pruebas **[canon K82]**. Las diez etapas con `rand` (05 a 14) compilan así, en
  0,3 s cada una [medido en S10].
- **En los encargos T14, el límite cuenta solo el código** [usuario rev. 1.7]. Con sus comentarios, las etapas
  09 a 14 ocupan de 17 a 21 KB y de 510 a 626 líneas [medido en S10], y el canon (d.17) fija 16 KB y 400
  líneas. Sin contar los comentarios de línea, las líneas vacías ni el módulo `azar`, entran las seis: la
  mayor, la 14, queda en 363 líneas y unos 12 KB [medido el 21-12-2026]. Los demás retos cuentan todo, como
  hasta ahora. El archivo entero necesita además un tope técnico, que fija TA04 [propuesta].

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
| Pila agotada | **Tu programa se ha quedado sin pila en la prueba «...».** Suele pasar cuando una función se llama a sí misma sin parar. |
| Nombre reservado del arnés | **Los nombres que empiezan por `__arnes` o `__pruebas` son del taller.** Usa otro nombre. |
| Atributo no admitido | **El taller no admite el atributo `#[...]` en este reto.** Se admiten `derive`, `allow`, `warn`, `deny`, `test`, `cfg(test)`, `should_panic`, `ignore`, `must_use`, `inline` y `doc`. |
| Mensaje sin traducción | «Este mensaje todavía no está en mi archivo. Te ayudo a leerlo: la primera línea dice qué pasó; la flecha `-->`, dónde.» |
| Solución válida no prevista | **Tu solución no estaba en mis planos y funciona.** La apunto para revisarla. |

### 6.10.8 Seguridad

**Modelo de amenazas.** La regla no negociable del encargo: **nunca se compila ni se ejecuta código
de desconocidos en un servidor.** El código real solo se compila en el equipo del jugador.

| Activo | Amenaza | Probabilidad | Medida |
|---|---|---|---|
| Servidores propios (Cloudflare, VM) | Ejecutar código de desconocidos | **Eliminada por diseño** | La web son archivos estáticos y un Worker aparte que solo recibe JSON con tipos cerrados [usuario U04]; ninguno ejecuta ni compila lo que recibe. La VM solo sirve el juego de terminal, ya aislado con systemd |
| Equipo del jugador | Su propio código con un bucle infinito, una bomba de memoria o una salida gigante | Alta (accidental) | Límites de 6.10.5. Equivale a `cargo run`, pero más seguro |
| Equipo del jugador | Código que intenta leer archivos al compilar o al ejecutarse | Baja (es su propio código) | Prefiltro, `rustc` con entorno vacío y ejecución WASM sin carpetas ni red. Aunque se colara algo, solo se vería en su propia pantalla |
| Equipo del jugador | Contenido malicioso en un arnés | Muy baja | El contenido viene dentro del instalador firmado; **no hay distritos de la comunidad en la 1.0** |
| Equipo del jugador | Que la interfaz lance procesos o salga de la app | Baja | Sin *plugins* `shell` ni `fs`; solo los comandos de 6.10.3; argumentos fijados por el *backend*; CSP estricta (6.11.1); nunca se cargan URL remotas en la ventana: `on_navigation` bloquea cualquier navegación fuera del origen de la app y los enlaces externos se abren en el navegador del sistema con `tauri-plugin-opener`, limitado a las direcciones de 6.10.3 |
| Equipo del jugador | Otro programa local que maneje la ventana y sus comandos por el puerto de depuración de WebView2 | Baja | WebView2 lee `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` del entorno y la pone por encima de los argumentos de la app: sin tocar nada, la publicación abría el puerto [medido en S9]. La app la borra en la primera línea de `main` (solo en publicación) y `comprobar-puerto-publicacion.mjs` lo comprueba sobre el ejecutable que se empaqueta (6.11.4). Quedan sin tocar `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`, `WEBVIEW2_USER_DATA_FOLDER` y las políticas del registro [sin verificar si alguna abre algo parecido]: quien puede cambiarlas ya controla la cuenta del jugador |
| Actualizaciones | Instalador falsificado | Baja | `tauri-plugin-updater` con firma propia (clave privada como secreto de GitHub) y SHA-256 publicado en cada versión |
| Partida | Pérdida o corrupción | Media | Validación en Rust, escritura atómica, copias rotativas, exportación |
| Privacidad | Datos personales | Baja | Sin cuentas (K79) y la partida solo en el equipo. Los datos de uso [usuario U04] vienen apagados y solo salen tras pulsar «Compartir datos de uso», desde los 16 años: sin texto libre y sin identificadores persistentes; el proyecto no guarda la IP (Cloudflare la ve al llevar la conexión y su regla contra abusos la enseña en el panel si bloquea una petición); son seudónimos (un número de sesión al azar) y se tratan como datos personales; la persona ve, descarga y borra lo enviado (6.11.6, 4.11.8). Fuera de eso, sin red salvo descargar el juego y, si lo permites, buscar actualizaciones; el único envío a terceros es el botón explícito del Playground (Cloudflare, que aloja la web y los datos de uso, actúa como encargado). El comprobador de actualizaciones conecta con GitHub: Ajustes, sección Información, ofrece «Buscar actualizaciones al abrir: Sí / No» (por defecto No; siempre queda «Buscar ahora»). La CSP (6.11.1) impide técnicamente las peticiones a otros orígenes; los datos de uso van al mismo origen (`/datos/`) |
| Datos de uso | Se envía algo de más (texto tecleado, alias, código, un ajuste de accesibilidad) por un fallo de programación | Baja | Tipos sin texto libre en `datos-uso`; prueba de propiedades; Playwright con una marca única (A17); etiqueta `seguridad-revisada` en `crates/datos-uso` y `servicios/datos`; interruptor general en minutos; borrado de las sesiones afectadas con una consulta (R56) |
| Worker de datos | Lotes inventados o ráfagas que envenenan la calibración o gastan la cuota | Baja | Tipos cerrados y límites por sesión; sin CORS; una regla de limitación de tasa del WAF; análisis con n mínimo y contraste con tu ronda 0 y tus sesiones; interruptor general (R58). El juego no se entera: va en otro Worker |
| Playground oficial | Abuso de un servicio comunitario | Ninguna | No se automatiza ninguna llamada a su API |

**Prefiltro.** Se hace sobre las fichas del *lexer* de `rustc`, que nunca falla aunque el código
esté a medio escribir; `syn` solo se usa para comprobaciones de estructura (¿hay `fn main`?).

| Se rechaza | Por qué |
|---|---|
| Las **invocaciones de macro** (identificador seguido de `!`) `include_str!`, `include_bytes!`, `include!`, `option_env!`, `env!`, `asm!`, `global_asm!` y `naked_asm!` (también como `r#...`), y cualquier `use` que importe o renombre una de esas macros (`use std::include_str as leer;`, `use std::env as e;` seguido de `e!`) | Leen archivos o variables **al compilar**, o meten ensamblador. El módulo `std::env` como ruta no se rechaza: `std::env::args()` y `std::env::var(...)` se admiten en los retos que declaran `capacidades.entorno` o argumentos (como la fase 5 del Banco), y en WASI ven un entorno vacío o el que declara el reto **[canon K82]** |
| Los identificadores que empiezan por `__arnes` o `__pruebas` | Son del arnés del taller (6.10.4) |
| Las palabras clave `unsafe` y `extern` | Sin ellas no se puede saltar el sistema de tipos ni enlazar código ajeno |
| **Cualquier atributo que no esté en la lista blanca**: `derive`, `allow`, `warn`, `deny`, `test`, `cfg(test)`, `should_panic`, `ignore`, `must_use`, `inline` y `doc` sin `include`. `cfg_attr` incluido | Una lista negra (`#[path]`, `#[link]`, `#[no_mangle]`...) no cubre los atributos que genera `cfg_attr(...)` ni atributos estables que leen archivos, como `debugger_visualizer`, y cada versión de Rust puede añadir más. Hoy no hay un agujero práctico (la edición 2024 exige `unsafe(...)` en `no_mangle`, `export_name` y `link_section`), pero la lista blanca no depende de eso |
| `mod nombre;` sin cuerpo, **salvo** que `nombre.rs` sea uno de los archivos del jugador que admite el reto (`[[archivo]]`, como en `J10`) | Buscaría un archivo en disco fuera de la carpeta del reto |
| Atributos internos `#![...]` salvo `#![allow(...)]` | `no_std`, `recursion_limit`, `crate_type`... |
| Más de 16 KB o de 400 líneas (en T14, contando solo el código, 6.10.5) | Límite del canon |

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
juego, nunca del disco del jugador), la abre en WASI **de solo lectura** (`preopened_dir(carpeta, ".",
FsPerms::ReadOnly)` en wasmtime-wasi 48), pasa solo esas variables y la borra al terminar [verificado
en S10]. La fase 6 («el juego juega con tu cerradura») es un módulo WASM con entrada y salida por
tuberías, sin procesos externos (K43): como el protocolo no guarda estado, basta **una instancia por
atraco**, con todos los turnos de una vez [verificado en S10] [usuario rev. 1.7] (2.8).

**Pruebas del trabajo `taller-windows` de la CI:**

| Prueba | Debe pasar |
|---|---|
| `loop {}` en la prueba 1 | Se corta en ≤ 2 s y la prueba 2 se ejecuta igual |
| `println!` de 10 MB | Se recorta a 64 KB y se informa como «salida demasiado larga» |
| `panic!` en la prueba 3 | La prueba 4 se ejecuta y su resultado llega |
| `include_str!("C:/Windows/win.ini")` y `use std::include_str as leer;` | Rechazados por el prefiltro con su mensaje |
| `env!("PATH")` y `use std::env as e;` con `e!(...)` | Rechazados por el prefiltro |
| La fase 5 del Banco con `std::env::args()` y `std::env::var("IGNORAR_MAYUSCULAS")` | Compila y funciona |
| `#[cfg_attr(test, path = "x.rs")]` y `#[debugger_visualizer(...)]` | Rechazados por la lista blanca de atributos, también en `comprobar_codigo` |
| `include!` mientras se escribe (`comprobar_codigo`) | Rechazado: el prefiltro corre antes de `--emit=metadata` |
| Un programa en tres archivos (`main.rs`, `banda.rs`, `tienda.rs`) con `mod banda;` y `mod tienda;` | Compila; `mod otro;` sin su archivo se rechaza |
| Una prueba `should_panic(expected = "vacía")` correcta, otra con un mensaje distinto y otra sin pánico | Pasa, falla con la traducción de `panic did not contain expected string` y falla, respectivamente (arnés propio, 6.10.4) |
| `fn f(n: u64) -> u64 { f(n + 1) }` | «Pila agotada», con su mensaje |
| Una función del jugador que imprime `__arnes::FICHA` | Rechazada por el prefiltro |
| `vec![0u8; 1 << 30]` | Se detiene por memoria |
| Firma cambiada | Mensaje de firmas, sin enseñar líneas del arnés |
| `rustc` ausente o sin `wasm32-wasip1` | `estado_taller` lo dice bien |
| `rustup` instalado con el juego abierto | «Preparar el taller» lo encuentra sin reiniciar (lee el registro, 6.10.3) |

### 6.10.9 Lo que la web no hace

| Se hace en la web | No se hace en la web | Por qué |
|---|---|---|
| Todos los retos cerrados (T01 a T12), «escribir con red» (T13 en las paradas 0 a 4, comparado con programas aceptados) y los minijuegos | Compilar o ejecutar código escrito libremente | No hay servidor que compile (prohibido) y `rustc` en el navegador es experimental |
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
mayor archivo previsto ronda los 320 KB y el total, unos 1500 archivos. «Sin código de
Worker» vale para el Worker del juego; los datos de uso que alguien decide compartir van a un
Worker aparte, en la ruta `/datos/*` del mismo nombre (6.11.6) [usuario U04].

**Dominio** [usuario U05]: el MVP se publica en el dominio principal,
`revientacajas.joseardiles.online`, el día de publicar la `v0.1.0` (H1). Hasta ese día, el dominio
principal sigue sirviendo el juego de terminal (con un aviso desde el cierre de H1a) y la web nueva
se prueba **en local, en tu equipo** (servidor de desarrollo y `wrangler dev`); nadie más juega una
versión interna antes de publicarla [usuario FP14]. Las URL de versión de `workers.dev` con alias
(`pr-N`, `candidata`...) solo se encienden para pruebas técnicas sin personas, se apagan al terminar
y se tratan como públicas: Cloudflare Access no se usa (6.11.5). El cambio se hace con una **ruta**
del Worker delante del registro que ya existe, sin hueco de DNS, y entre 7 y 14 días después la ruta pasa a
**dominio personalizado**; el modo clásico se muda antes a `revientacajas-terminal.joseardiles.online`
(6.11.2 y, paso a paso, 6.11.5). El subdominio `revientacajas-beta` no se crea nunca.

`deploy/cloudflare/wrangler.jsonc` pasa por **tres estados** [propuesta]. Antes del cambio (desde
S7 hasta el día de publicar):

```jsonc
// deploy/cloudflare/wrangler.jsonc
{
  "name": "revientacajas",
  "compatibility_date": "2026-12-01",
  "assets": {
    "directory": "../../app/build",
    "not_found_handling": "single-page-application"   // los enlaces profundos devuelven index.html
  },
  "workers_dev": false,    // sin dirección pública en revientacajas.<cuenta>.workers.dev [usuario FP14]
  "preview_urls": false    // URL de versión apagadas; se encienden solo durante una prueba técnica sin personas
}
```

**El primer despliegue (S7) no abre ninguna dirección** [usuario FP14]: con `workers_dev` y
`preview_urls` en `false`, el Worker existe pero no responde en `workers.dev`. Las pruebas de S7 que
necesitan HTTPS (CSP, *service worker*, Safari en un móvil real) encienden las URL de versión, suben
una compilación `desarrollo` con un alias difícil de adivinar, se hacen sin participantes y las
apagan al terminar (regla 4 de «Las versiones internas antes del MVP», 6.11.5). Sin Cloudflare
Access, ya no hace falta desplegar antes una página vacía.

**Cómo se encienden y se apagan** [verificado en S7]:

- `wrangler versions upload` no cambia el ajuste. Lo cambia `wrangler triggers deploy` con
  `preview_urls` explícito, y con esta configuración no toca nada más. Wrangler 4.173.1 lo marca como
  experimental. Basta el *token* de solo **Workers Scripts: Edit**.
- Al encender se encienden **todos** los alias guardados (hasta 1000), no solo el de la prueba: una
  razón más para el sufijo difícil de adivinar.
- **Paso previo: el subdominio `workers.dev` de la cuenta.** Las URL de versión lo necesitan aunque el
  Worker tenga `workers_dev: false`. Cloudflare lo crea al abrir *Workers & Pages* por primera vez y le
  pone el nombre del correo, que saldría en todas las direcciones de prueba; se cambió a
  `revientacajas` (*Workers & Pages > Account details > Subdomain*). Cambiarlo otra vez rompe al momento
  las direcciones anteriores, y el certificado del nuevo tarda unos minutos.
- **El primer despliegue** lo hizo `web-vista-previa.yml`, en el entorno `vista-previa`, con un
  `wrangler deploy` de la compilación de publicación. Así no depende de si `versions upload` puede
  crear el Worker, que sigue [sin verificar].

Día del cambio (PR (a) de la fase 3 de 6.11.5):

```jsonc
  "workers_dev": false,    // producción ya no se duplica en workers.dev (otro origen, otra partida)
  "preview_urls": false,   // apagadas; se encienden solo durante una prueba técnica sin personas
  "routes": [
    { "pattern": "revientacajas.joseardiles.online/*", "zone_name": "joseardiles.online" }
  ]
```

Tras la limpieza (PR de la fase 4 de 6.11.5):

```jsonc
  "routes": [{ "pattern": "revientacajas.joseardiles.online", "custom_domain": true }]
```

El estado del día del cambio no se despliega antes (6.11.5). La ruta `/datos/*` del Worker de
datos de uso va en otro archivo, `deploy/cloudflare/datos/wrangler.jsonc`, y ninguno de estos
estados la toca (6.11.6).

**Caché del HTML.** Los archivos estáticos de un Worker salen por defecto con `Cache-Control:
public, max-age=0, must-revalidate` [verificado de forma indirecta: varias fuentes citan la
documentación]: el navegador revalida el HTML en cada visita, así que tras el cambio de dominio (o
una vuelta atrás) nadie se queda con la página vieja. Por eso `_headers` no fija la caché del HTML.

```text
# app/static/_headers
/*
  Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval' <hashes>; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data: blob:; media-src 'self' blob:; font-src 'self'; worker-src 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'self'; object-src 'none'; form-action 'none'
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
/arte/:carpeta/manifiesto.json
  ! Cache-Control
  Cache-Control: no-cache
/audio/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
```

El `! Cache-Control` quita la cabecera antes de volver a ponerla: en Workers, si dos reglas aplican
la misma cabecera, los valores se unen con una coma y el navegador recibe directivas
contradictorias [verificado en la documentación de Cloudflare]. Los `manifiesto.json` no llevan
*hash*: con la regla de `/arte/*` se quedarían un año en la caché, así que tienen la suya con
`no-cache` [verificado en S7]. Lo mismo vale para los manifiestos de cada parada y del audio.

**Un archivo que no existe responde 200, no 404.** El respaldo de la SPA devuelve `index.html` para
cualquier ruta que falte (una imagen, un JSON), también en peticiones que no son navegaciones
[verificado en S7 con `wrangler dev`; en Cloudflare, sin verificar]. Por eso el *service worker* no
guarda HTML con el nombre de otro archivo y la web mira el `content-type` antes de leer un JSON.

**CSP de scripts.** SvelteKit arranca con un script en línea, así que la parte de scripts la genera
SvelteKit con *hashes* en una etiqueta `<meta>`
(`csp: { mode: "hash", directives: { "script-src": ["self", "wasm-unsafe-eval"], "style-src":
["self", "unsafe-inline"] } }`); la cabecera añade lo que una `<meta>` no puede expresar
(`frame-ancestors`) y cierra todo lo demás. **El navegador aplica la cabecera y la `<meta>` a la vez**:
sin `script-src` en la cabecera, `default-src 'self'` bloquearía el script de arranque de SvelteKit,
WebAssembly y los estilos en línea. Por eso la cabecera repite `script-src` y `style-src`, con los
mismos *hashes*. Como cambian en cada compilación, los pone `scripts/sellar-cabeceras.mjs` dentro de
`npm run build`; una compilación sin sellar no arranca, y `comprobar-artefacto.sh` la para antes de
subirla [verificado en S7]. Con esas dos piezas, `default-src 'self'` y `connect-src 'self'` impiden
técnicamente que una dependencia o un contenido inyectado haga peticiones a terceros. Así la
promesa de privacidad [usuario U04] («ningún otro origen; solo el mismo origen, y `/datos/` solo si
compartes datos de uso», 6.11.6) la garantiza la CSP y no solo la disciplina. Los datos de uso no la
cambian: `/datos/` es del mismo origen, `connect-src 'self'` sigue igual y este `_headers` tampoco
cambia (las respuestas de `/datos/` llevan las cabeceras que pone el Worker de datos).
`'wasm-unsafe-eval'` es lo mínimo que necesita WebAssembly, en la web y en Tauri [verificado en S1]; los estilos en línea se aceptan porque
CodeMirror y las transiciones los inyectan (riesgo bajo frente a scripts). El editor ya no necesita
`img-src data:` (6.5.9) [verificado en S4]. Cero errores de CSP en la
consola y **cero peticiones a otros orígenes** durante el recorrido de Playwright son criterios de
S7; con la opción de datos de uso apagada, además, cero peticiones a `/datos/` (A17). El escritorio
lleva la misma política en `tauri.conf.json`, con `ipc:` y `http://ipc.localhost` añadidos a
`connect-src`.

**Service worker** (el de SvelteKit, sin Workbox). Llega en H2 (AP19), con una versión que se retira
sola (se da de baja y borra sus cachés) por si hiciera falta volver atrás o un *service worker*
saliera roto [propuesta, usuario U05]. Cómo quedó en S7 [verificado en S7]:

- **El código ya está dentro, apagado.** Lo enciende la bandera `VITE_SERVICE_WORKER=si` (hoy, solo en
  la compilación `desarrollo`). La de publicación va sin ella y, al cargar, da de baja cualquier
  *service worker* del origen: la «versión que se retira sola» vive en la página, no en el *service
  worker*, y funciona porque las páginas van siempre red primero. AP19 solo tiene que poner la bandera
  en `web.yml`.
- **SvelteKit 3 lo cambió de sitio:** `src/service-worker/index.ts`, con su propio `tsconfig.json`
  (`$app/tsconfig/service-worker`), y los módulos son `$app/manifest` (`immutable`, `assets`), `$app/env`
  (`version`) y `$app/service-worker` (`self`), no `$service-worker`. `svelte-check` no lo mira: `npm
  run check` añade `tsc -p src/service-worker`.

Qué hace con cada recurso:

| Recurso | Estrategia |
|---|---|
| Interfaz, WASM, fuentes, arte de la primera pantalla | Precarga al instalar (caché por versión) |
| `/arte/*`, `/audio/*`, `/contenido/distritos/*` (con *hash*) | Caché primero; si falta, red y se guarda |
| Manifiestos e `indice.json` | Red primero; caché si no hay red |
| Lo demás, incluido `/datos/*` | Nunca se intercepta: va siempre a la red (6.11.6) [usuario U04]. El *service worker* solo atiende una **lista blanca** de lo que nombran sus manifiestos (`/_app/`, `/arte/`, `/audio/`, `/contenido/` y las páginas), así que su código no lleva escrita la ruta de los datos de uso y la comprobación XT07 sigue valiendo |
| Limpieza | Al activar, se borran las cachés de versiones viejas y lo que ningún manifiesto nombra |

El ajuste «Guardar el juego en este equipo» descarga todo para jugar sin conexión, con el tamaño a la
vista antes de empezar («Unos 29 MB») y una barra de progreso.

### 6.11.2 La VM de Oracle y el modo clásico

**Decisión:** la VM se queda con un solo papel: servir el **modo clásico** de terminal (ttyd) en
`revientacajas-terminal.joseardiles.online`, desde el cierre de H1a (WE04) [usuario U05]. Hasta el
día de publicar la `v0.1.0` sirve el mismo juego también en el dominio principal, con un aviso de
mudanza; desde ese día, el dominio principal es del juego nuevo. No compila ni sirve nada del juego
nuevo.

- **Por qué ese nombre** y no `terminal.revientacajas.joseardiles.online`: el certificado universal
  gratuito de Cloudflare cubre el dominio raíz y un solo nivel de subdominio [verificado].
- **Por qué no apagarla:** cuesta cero (Always Free), el modo clásico sigue siendo útil y es el final
  de la ruta de lectura. Si nadie lo usa, se apaga sin afectar al juego nuevo. Oracle puede reclamar
  instancias gratuitas inactivas: lo verifica el usuario; no es crítico.
- **La IP de la VM** es efímera: se conserva al parar y arrancar la instancia y solo cambia si se
  recrea [verificado en la documentación de Oracle]. El túnel no depende de ella (es una conexión
  saliente); solo el SSH, y para eso está el atajo `revientacajas-vm` (6.11.5). Si la VM se pierde
  y no vuelve en una semana, una PR quita los enlaces al modo clásico en línea (R27).

**La mudanza, en cinco fases** [propuesta, usuario U05]. El paso a paso, con las órdenes, las
comprobaciones y la vuelta atrás de cada fase, está en 6.11.5.

| Fase | Cuándo | Qué | Corte |
|---|---|---|---|
| 0. Foto de partida (FP14) | Fase P, como muy tarde antes de S7 (25-01-2027) | Solo lectura: exportar los registros DNS fuera del repositorio; anotar HSTS, «Always Use HTTPS», las horas de menos tráfico y el subdominio de `workers.dev`; copiar `config.yml`. Access no se usa [usuario FP14] | Ninguno |
| 1. Segundo nombre (WE04) | Cierre de H1a, semana del 22 al 26-03-2027 | El modo clásico responde también en `revientacajas-terminal` (regla nueva en el túnel y su registro DNS); aviso «antes» dentro de la terminal; redirección a HTTPS | Segundos en la terminal por cada reinicio |
| 2. Ensayo general (WE04) | La misma semana | La ruta, su vuelta atrás y el dominio personalizado, ensayados en `revientacajas-ensayo`, con los segundos anotados | Ninguno |
| 3. El cambio (WE05) | El día de publicar la `v0.1.0` (objetivo 28-05-2027) | Una **ruta** `revientacajas.joseardiles.online/*` del Worker delante del registro que ya existe; aviso «después» en la terminal; README | Sin hueco de DNS; vuelta atrás borrando la ruta |
| 4. Limpieza (WE05) | Entre 7 y 14 días después, a la hora de menos tráfico | De ruta a **dominio personalizado**; quitar el nombre viejo del túnel | Hueco de 20 a 60 s [estimación]; hasta 30 min para quien preguntó en él [verificado: mínimo del SOA, 1800 s] |

**Si el MVP se retrasa**, el dominio principal sigue con el juego de terminal (y su aviso) hasta que
la `v0.1.0` cumpla su definición de terminado: el cambio depende de que H1 esté terminado, no de la
fecha. **Ya no hay mudanza de partidas**: las del MVP nacen en su origen definitivo, así que el
subdominio `revientacajas-beta` no se crea nunca y el paquete WE03 desaparece.

**Quién lo hace:** los pasos del panel de Cloudflare y de GitHub, tú; los de la VM, un agente con
SSH si la ficha de encargo lo autoriza y estás delante, o tú (6.11.5). En el juego, la máquina del
Tuerto (`/clasico`) reproduce el clásico con `nucleo::clasico` y enlaza a la terminal real.

### 6.11.3 El instalador de Windows

| Aspecto | Decisión |
|---|---|
| Formato | Instalador **NSIS** (`Revientacajas_x.y.z_x64-setup.exe`) «solo para este usuario», sin permisos de administrador. MSI no en la 1.0 |
| WebView2 | `downloadBootstrapper`: Windows 10 y 11 ya lo traen; no añade peso |
| Tamaño | **≤ 60 MB** [canon, K71]: recursos ≤ 32 MB (arte de los dos modos ≈ 6 MB, solo 2x, y audio Opus ≈ 21 MB) y programa ≤ 25 MB (Tauri, wasmtime, interfaz y núcleo). Hoy el programa ocupa **21,0 MB** y el instalador, con los 3,7 MB de arte que ya hay, 9,2 MB [medido, 23-12-2026]. Lo consigue el perfil `escritorio` (6.4.2): con el de serie serían 32. Lo vigila `app/scripts/medir-programa.mjs` en cada publicación. Si el programa se pasa, wasmi; si los recursos se pasan, se baja la tasa del audio. **Nunca hay descargas obligatorias tras instalar**: el escritorio juega sin conexión desde el primer minuto |
| Dónde | **GitHub Releases**, creadas como **borrador**: el usuario decide cuándo publicar. La web enlaza a la última: «Descargar para Windows (necesario para el taller)» |
| Actualizaciones | `tauri-plugin-updater` con `latest.json` firmado, solo con la *feature* `actualizaciones`. El juego mira GitHub cuando se pulsa «Buscar actualizaciones», descarga, comprueba la firma y **lanza el instalador al cerrarse**, con la partida ya guardada y sin volver a abrirse. La firma lleva dentro el número de versión: una versión vieja no puede anunciarse como nueva. La clave privada va como secreto `TAURI_SIGNING_PRIVATE_KEY`, nunca en el repositorio; cómo se crea, en `escritorio/ACTUALIZACIONES.md` |
| Firma de código | Sin firma hasta la 1.0 [usuario U11]: SmartScreen avisará de «editor desconocido». La página de descarga lo explica con capturas y publica el SHA-256 |
| Configuración | `identifier: "online.joseardiles.revientacajas"`, `frontendDist: "../app/build"`, `devUrl: "http://localhost:5173"`, `beforeBuildCommand: "cargo xtask web"`, la CSP de la web (6.11.1) con `ipc:` y `http://ipc.localhost` en `connect-src`, sin `withGlobalTauri` |
| Nombre del ejecutable | `Revientacajas.exe` (`mainBinaryName`): cambiarlo después de publicar obligaría al instalador a limpiar el antiguo. El juego de terminal se llama igual, así que en Windows `cargo build --release` en la raíz pisa el de `target/release`, que es el de las pruebas. El que se publica queda aparte, en `target/escritorio/` |
| Ventana | Se abre donde se cerró, con el mismo tamaño (`ventana.json`, en `%LOCALAPPDATA%`). Si ese sitio ya no se ve, porque se ha quitado un monitor, sale centrada |
| Arranque | ≤ 3 s en el equipo de referencia; el núcleo está listo unos 400 ms después de lanzar el proceso [medido en S9] |
| Otras plataformas | macOS y Linux fuera de la 1.0: Tauri lo permite, pero falta probar el equivalente del Job Object |

### 6.11.4 CI/CD con GitHub Actions

**Política:** la integración continua corre sola en cada *push* y *pull request*; **el despliegue y
las publicaciones nunca son automáticos**: los lanza el usuario a mano o con una etiqueta, y el
entorno `produccion` de GitHub exige su aprobación. Los cambios se fusionan con *squash*
[usuario U06]: cada PR queda en `main` como un solo *commit*.

| Archivo | Cuándo | Trabajos |
|---|---|---|
| `ci.yml` | Cada *push* a `main` y cada *pull request* | `rust` (formato y clippy **solo de los crates nuevos**; `cargo build`, `cargo test` y `cargo build --examples` del juego de terminal; pruebas de `nucleo` y `memoria`; el `git diff` contra `clasico-v0.1.0`); `contenido` (6.8.7); `web` (WASM, contenido, compilación, `svelte-check`, vitest, presupuesto, `npm audit signatures`, Playwright con axe en noche, día y movimiento reducido); `taller-windows` (6.10.8, más clippy del escritorio); `dependencias` (licencias y avisos de seguridad con `cargo-deny`, 7.6.2); Lighthouse, dentro de `web` (7.6.9); `flujos` (`zizmor`, que analiza los propios flujos de la CI); `datos` [usuario U04] (el Worker de datos compilado a `wasm32-unknown-unknown`, sus pruebas con D1 local y las nativas de su SQL, Playwright con la opción de datos de uso apagada y encendida, y la comparación de lo capturado con P38; 6.11.6). |
| `sensibles.yml` | Cada *pull request*, y al poner o quitar una etiqueta | La comprobación de archivos sensibles, abajo. Va aparte para que poner la etiqueta repita solo esto y no toda la CI |
| `escritorio-pr.yml` | En las PR que tocan `escritorio/`, `crates/` o la frontera de `app/`, y una vez por semana | `cargo tauri build --debug --no-bundle` en Windows, para que un cambio del núcleo no rompa la app sin que nadie lo vea hasta el día de publicar. De momento lo hace, con las pruebas de humo por CDP (7.6.1), un trabajo de `ci.yml` en cada PR [verificado en S9] |
| `web.yml` | A mano o con una etiqueta `web-v*` | Dos trabajos [usuario U05]: `compilar` (como `ci.yml`, sin secretos; sube `app/build` como artefacto) y `desplegar` (entorno `produccion`, con tu aprobación: descarga el artefacto y ejecuta `wrangler deploy`). Sin cachés de Rust ni de npm: en un flujo que publica, `zizmor` las marca como envenenamiento de caché, así que compila más despacio que la CI [verificado en S7]. Lleva la bandera de los datos de uso (`PUBLIC_DATOS_USO=si`) solo desde que el Worker de datos (WE06) está desplegado y la `v0.1.0` sale con la opción (regla de 7.4.4); hasta entonces, vacía. El destino real no se compila: lo decide la web al cargar, y solo es real en el dominio principal (6.11.6) [usuario U04] |
| `web-vista-previa.yml` [usuario U05] | Solo a mano, siempre **desde `main`** (nunca en `pull_request` ni desde un *fork*) | Compila sin secretos (`publicacion` o `desarrollo`; para una PR, la cabeza de esa PR) y deja el artefacto para descargarlo y probarlo en local; solo para una prueba técnica sin personas, sube una URL de versión con alias (`pr-N`, `candidata`) con `wrangler versions upload --preview-alias`, en el entorno `vista-previa` y con tu aprobación [usuario FP14]; el trabajo con el *token* solo toma de la PR el artefacto `app/build` (6.11.5). La candidata es la misma compilación que se publicará: fuera del dominio principal la web usa el destino simulado y nada sale del equipo [usuario U04] |
| `datos.yml` [usuario U04] | A mano, desde `main`, con aprobación | Despliega el Worker de datos (`deploy/cloudflare/datos/wrangler.jsonc`) y aplica las migraciones de D1 (`wrangler d1 migrations apply`) en el entorno `datos`, el único con el permiso de D1 (6.11.6). Ejecuta wrangler desde `deploy/cloudflare/datos`, porque `build.cwd` es relativo a la carpeta de ejecución [verificado en S12]. Después de cada despliegue, comprueba en el panel que la ruta `/datos/*` sigue en modo de fallo **cerrado** |
| `escritorio.yml` | Con una etiqueta `v*` | Dos trabajos, como `web.yml`: `compilar`, en `windows-latest` y sin secretos, hace el instalador y las notas; `publicar`, con tu aprobación, lo firma y crea la versión como borrador. No usa `tauri-action`, que compila y firma en el mismo sitio: así la clave nunca está donde corre el código de cientos de paquetes. Falla antes de compilar si la etiqueta no es la versión del juego o falta la clave pública. Compila con el perfil `escritorio` (6.4.2) y falla si el programa o el instalador no caben (6.11.3). Es la única compilación con las *features* `datos-uso` [usuario U04] y `actualizaciones`. Nunca lleva la *feature* `depuracion-remota`, y antes de empaquetar pasa `comprobar-puerto-publicacion.mjs` sobre el ejecutable (6.10.8) |
| `dependabot.yml` | Mensual | Actualizaciones agrupadas por ecosistema (cargo, npm en `app/` y en `deploy/cloudflare`, que tiene su propio `package-lock.json`, y actions), con `cooldown` de 7 días (no propone una versión hasta que lleva una semana publicada); las acciones, por SHA; wasmtime, **solo parches dentro de la LTS 48** (el salto a la LTS 60 es una tarea con fecha, 6.3.1); las mayores (Tauri 3, TypeScript 7.1), en rama aparte. Lo que va unido a otra cosa se sube a mano: `wasm-bindgen` (con su CLI), `worker` (con `worker-build`), `ra-ap-rustc_lexer` (con Rust), `@playwright/test` (con la imagen de la CI y sus capturas), Tauri (los *crates* y los paquetes de npm, a la misma menor) y `rand` (juego congelado) |

```yaml
# .github/workflows/ci.yml (resumen; cada acción fijada por SHA, con su versión en el comentario)
name: ci
on:
  push: { branches: [main] }
  pull_request:
permissions: {}                               # cada trabajo pide solo lo que necesita
jobs:
  rust:
    runs-on: ubuntu-latest
    permissions: { contents: read }
    steps:
      - uses: actions/checkout@<sha> # v7.0.1
        with:
          fetch-depth: 0                      # el git diff necesita la etiqueta clasico-v0.1.0
          persist-credentials: false
      - run: rustup toolchain install         # lee rust-toolchain.toml: 1.100.0 + targets
      - uses: Swatinem/rust-cache@<sha> # v2.9.3
      # formato y lint SOLO de los crates nuevos: src/ y examples/ están congelados
      - run: cargo fmt --check -p nucleo -p memoria -p nucleo-web -p taller -p xtask -p revientacajas-escritorio -p datos-uso
      # el Worker de datos (paquete servicio-datos) se comprueba en el trabajo `datos`, también en nativo (6.11.6)
      - run: cargo clippy --workspace --exclude revientacajas --exclude revientacajas-escritorio --exclude revientacajas-datos --all-targets -- -D warnings
      - run: cargo build                      # el juego de terminal compila
      - run: cargo test                       # el juego de terminal, como dice el README
      - run: cargo build --examples           # las 14 etapas siguen compilando
      - run: git diff --exit-code clasico-v0.1.0 -- src examples
      - run: cargo test -p nucleo -p memoria -p datos-uso  # lógica, motor didáctico y datos de uso
  web:
    needs: rust
    runs-on: ubuntu-latest
    permissions: { contents: read }
    steps:
      # checkout (sin credenciales), toolchain, caché, Node 24 y wasm-bindgen-cli 0.2.130, como arriba
      - run: cargo xtask web                   # wasm + contenido + npm ci --ignore-scripts + build
      - run: npm audit signatures --prefix app # firmas y procedencia de los paquetes
      - run: npm run --prefix app check        # svelte-check: tipos y accesibilidad
      - run: npm run --prefix app test         # vitest
      - run: cargo xtask presupuesto
      - run: npm run --prefix app e2e          # Playwright + axe en noche, día y movimiento reducido
  taller-windows:                             # el Job Object y wasmtime solo se prueban en Windows
    needs: rust
    runs-on: windows-latest
    permissions: { contents: read }
    env:
      RUSTUP_TOOLCHAIN: "1.100.0"            # las carpetas temporales del taller no ven rust-toolchain.toml
    steps:
      - uses: actions/checkout@<sha> # v7.0.1
        with: { persist-credentials: false }
      - run: rustup toolchain install
      - uses: Swatinem/rust-cache@<sha> # v2.9.3
      - run: cargo test -p taller             # las pruebas de la tabla de 6.10.8
      - shell: bash
        run: mkdir -p app/build && echo "<!doctype html>" > app/build/index.html  # frontendDist mínimo
      - run: cargo clippy -p revientacajas-escritorio -- -D warnings
  flujos:
    runs-on: ubuntu-latest
    permissions: { contents: read }
    steps:
      - uses: actions/checkout@<sha> # v7.0.1
        with: { persist-credentials: false }
      - run: pipx run zizmor==<versión> --offline .github   # permisos, inyecciones, acciones sin fijar
  # contenido: ver 6.8.7. datos: ver 6.11.6. sensibles: en sensibles.yml, ver abajo
```

**Formato y lint del juego de terminal.** `cargo fmt --check` da hoy diferencias en 16 archivos de
`src/` y `examples/`, y `cargo clippy --all-targets -- -D warnings` falla en 7 etapas (01, 04, 05,
06, 07, 10 y 14) por `ptr_arg`, `needless_range_loop`, `manual_range_contains`,
`assign_op_pattern` y `manual_find` [verificado con `rustc` 1.100.0]. Varios de esos avisos son
deliberados (las primeras etapas usan `&Vec` e índices a propósito) y el plan congela `src/` y
`examples/`. Por eso formato y lint solo pasan por los crates nuevos: si no, la CI estaría en rojo
desde H0 y solo se pondría en verde tocando lo que no se puede tocar. **Clippy no se pasa nunca a
las etapas**: sus avisos forman parte de la ruta de aprendizaje (el Puente C ya los usa como
ejercicio). Lo único opcional es pasar `cargo fmt` **una sola vez** a `src/` y `examples/` antes de
crear la etiqueta `clasico-v0.1.0` (decisión explícita en la tarea FP4).

**Cadena de suministro.** Quien aprueba cada PR todavía está aprendiendo a programar, así que hay
cambios de seguridad que ninguna revisión humana puede juzgar. Por eso: cada acción de terceros se
fija por SHA con su versión en un comentario (`actions/checkout@<sha> # v7.0.1`,
`actions/cache@<sha> # v6.1.0`, `Swatinem/rust-cache@<sha> # v2.9.3`) y Dependabot las actualiza; cada trabajo declara
sus permisos mínimos y `checkout` lleva `persist-credentials: false`; `zizmor` analiza los flujos;
`npm ci --ignore-scripts` es lo normal (con una lista corta de excepciones justificadas en
`app/package.json`) y la CI ejecuta `npm audit signatures`. El trabajo `sensibles` falla si una PR
cambia `escritorio/capabilities/*.json`, la CSP de `tauri.conf.json` (cuenta el archivo entero), lo que
firma y comprueba las versiones nuevas (`escritorio/src/actualizaciones.rs` y
`app/scripts/firmar-instalador.mjs`),
`.github/workflows/*`, `.github/dependabot.yml`, los límites de `crates/taller` (cuentan todo su
`src/` y su `Cargo.toml`), `deploy/**` (incluidos `deploy/cloudflare/wrangler.jsonc` y
`deploy/cloudflare/datos/**`) [usuario U05], `crates/datos-uso/**`, `servicios/datos/**`,
`xtask/src/datos*` (las órdenes que leen la base y deciden qué sale de ella) o
`contenido/textos/privacidad.md` [usuario U04] sin la etiqueta `seguridad-revisada`, que **solo
pones tú**, después de
leer un resumen en llano que escribe el agente revisor. Dos límites: si después se suben más cambios,
la etiqueta sigue puesta (hay que quitarla y volver a mirar); y una PR que cambie `sensibles.yml` se
comprueba con su propia versión.

**Entornos y secretos** (los crea el usuario en GitHub) [propuesta, usuarios U04 y U05]. Tres
entornos, cada uno con su *token* de Cloudflare (`CLOUDFLARE_API_TOKEN`) y tu aprobación, y los tres
con «Deployment branches and tags: Selected»: solo `main` y las etiquetas `web-v*` y `v*`. Así un
flujo lanzado a mano desde una rama sin fusionar no llega nunca a un *token*.

| Entorno | Lo usan | Permisos del *token* |
|---|---|---|
| `vista-previa` | `web-vista-previa.yml` | Solo **Workers Scripts: Edit** en la cuenta: sube versiones, no toca rutas ni D1 |
| `produccion` | `web.yml` y `escritorio.yml` | **Workers Scripts: Edit** en la cuenta y **Workers Routes: Edit** en la zona `joseardiles.online` (sin este, la ruta del cambio de dominio falla, 6.11.5) [usuario U05]; además `TAURI_SIGNING_PRIVATE_KEY` |
| `datos` | `datos.yml` | Lo de `produccion` y el permiso de **D1** en la cuenta, para las migraciones del Worker de datos [usuario U04]. Se crea en S12 |

`CLOUDFLARE_ACCOUNT_ID` va en los tres. Las consultas a la base de datos de uso no usan ninguno de
estos *tokens*: las lanzas tú (6.11.6, «Quién hace qué»), y los agentes no leen la base ni sus
exportaciones (7.9.6). La clave de firma de Tauri no se guarda nunca en el disco del equipo de
desarrollo: solo en el entorno `produccion` de GitHub y en la copia fuera de línea.

### 6.11.5 El cambio de dominio, paso a paso [usuario U05]

Decidiste publicar el MVP en el dominio principal, `revientacajas.joseardiles.online`, ya en H1
[usuario U05]. Este apartado dice cómo se hace sin dejar a nadie sin juego. 6.11.2 resume las fases
y la decisión sobre la VM; 7.8.8 dice **cuándo** sirve cada nombre qué cosa y remite aquí para el
**cómo**. Todo lo que sigue es [propuesta] hasta que lo apruebes; las cifras llevan su marca.

En un minuto:

- **El modo clásico se muda antes del MVP, sin prisas.** En la semana del **22 al 26-03-2027**
  (cierre de H1a) el juego de terminal pasa a responder **también** en
  `revientacajas-terminal.joseardiles.online`, con un aviso dentro de la terminal. El dominio
  principal sigue con el juego de terminal hasta el día de publicar la `v0.1.0`.
- **El día de publicar la `v0.1.0`, el cambio se hace con una ruta del Worker, no con el DNS.** Una
  ruta `revientacajas.joseardiles.online/*` se pone delante del registro que ya existe: el dominio
  principal pasa a servir la web nueva en segundos, **sin hueco de DNS**, y la vuelta atrás es
  borrar la ruta [propuesta, apoyada en la documentación de Cloudflare].
- **Una o dos semanas después, limpieza:** la ruta pasa a **dominio personalizado** (lo que
  Cloudflare recomienda cuando el Worker es el origen) y se quita el nombre viejo del túnel. Ese paso
  sí deja un hueco de DNS de segundos, y un resolvedor que pregunte en ese hueco puede recordar «no
  existe» **hasta 30 minutos** [verificado: mínimo del SOA de la zona, 1800 s]. Por eso va a una hora
  de poco tráfico y no el día del lanzamiento.
- **Antes del MVP nada interno toca el dominio principal.** H1a «La consigna», las PR y la versión
  candidata de tu sesión de H1 se juegan **en local, en tu equipo**; nadie más juega una versión interna
  antes de publicarla [usuario FP14]. Las **URL de versión de `workers.dev`** con alias (`pr-12`,
  `candidata`...) solo se encienden para pruebas técnicas sin personas y se apagan al terminar; sin
  Cloudflare Access. El subdominio `revientacajas-beta` **no se crea nunca**.
- **En el dominio principal, el MVP se presenta como lo que es:** placa «Versión temprana 0.1» en la
  portada, apartado «Esta versión» en Créditos, paradas 3 a 15 «Sin servicio todavía» en el plano,
  final propio al terminar el Mercado y enlace «Jugar al modo clásico (terminal)». Sin fechas (las
  pantallas, en el capítulo 4; el paquete, AP25).

**Lo que cuesta, con honestidad.** Un juego con 3 de las 16 paradas a la vista de todos unos cinco
meses antes de la alfa (R51); los jugadores del juego de terminal pierden su dirección cinco meses
antes (R52); unas **6 a 12 horas más de tu tiempo antes del MVP** [estimación], que mueven la P50 de
H1 de unos 2 a 4 días y la P80 de 2 a 5 días [cálculo, 7.2.4]; y una segunda operación de DNS (la
limpieza). No hace falta registrar ningún método de pago: Cloudflare Access no se usa [usuario
FP14]. A cambio, las partidas del MVP nacen ya en su origen definitivo: desaparecen la
mudanza de partidas de la vista previa al dominio principal (el antiguo paso 0 de 6.11.2), el
paquete WE03 y el criterio B7 de H2.

**Un hallazgo que hay que arreglar en cualquier caso.** Hoy `http://revientacajas.joseardiles.online`
responde 200 sin redirigir a HTTPS [verificado con `curl` el 16-12-2026]. Para la web nueva eso sería
una trampa: `http://` y `https://` son orígenes distintos y cada uno tendría su propia partida. La
redirección a HTTPS va en la fase 1, antes del cambio.

#### Lo que se ha comprobado del dominio

Consultado el 16-12-2026. Los pasos de este apartado citan estos hechos por su número.

| # | Hecho | Estado | Fuente |
|---|---|---|---|
| 1 | No se puede crear un dominio personalizado de Worker en un nombre que ya tiene un registro CNAME. La guía de migración de Cloudflare borra primero el CNAME y después añade el dominio | [verificado en la documentación] | [Custom Domains](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/) |
| 2 | Al asignar el dominio personalizado, Cloudflare crea solo el registro DNS y un certificado avanzado para ese nombre. Al quitar el dominio, **el certificado no se borra solo** | [verificado en la documentación] | Ídem |
| 3 | La opción `override_existing_dns_record` no está documentada. Dos proyectos informan en noviembre de 2026 de que Cloudflare rechaza igual el dominio si el nombre tiene registros (error 409, código 100117), también con esa opción, y de que no reemplaza un CNAME normal | [sin verificar: informes de terceros] | [EsoCore #114](https://github.com/newmatik/EsoCore/pull/114), [osn #2116](https://github.com/englishstreetventures/osn/issues/2116) |
| 4 | Una ruta de Worker necesita un registro DNS con proxy y se ejecuta **delante** del origen. Las rutas mandan sobre un dominio personalizado en el mismo nombre | [verificado en la documentación] | [Routes](https://developers.cloudflare.com/workers/configuration/routing/routes/) |
| 5 | Una ruta sobre el registro que ya existe cambia lo que sirve el nombre sin tocar el DNS: no hay hueco. Un proyecto lo usó así en noviembre de 2026 por ese motivo | [verificado de forma indirecta: la documentación lo permite y un tercero lo usó] | Routes; [EsoCore #114](https://github.com/newmatik/EsoCore/pull/114) |
| 6 | El mínimo del SOA de Cloudflare (la duración de la caché de respuestas negativas) es **1800 s** por defecto y solo se cambia en el plan Enterprise. En la zona `joseardiles.online` vale 1800 s | [verificado en la documentación y con `nslookup` el 16-12-2026] | [DNS record types](https://developers.cloudflare.com/dns/manage-dns-records/reference/dns-record-types/) |
| 7 | Servidores de nombres de la zona: `alaric.ns.cloudflare.com` e `itzel.ns.cloudflare.com`. `revientacajas-terminal.joseardiles.online` no existe hoy | [verificado con `nslookup` el 16-12-2026] | Consulta propia |
| 8 | Hoy el dominio principal **no envía HSTS**; `http://` responde **200** sin redirigir; el HTML de ttyd no se guarda en la caché de Cloudflare (`cf-cache-status: DYNAMIC`) y no lleva `Cache-Control` ni `Last-Modified`; su título es `ttyd - Terminal`; `/token` responde `{"token": ""}` | [verificado con `curl` el 16-12-2026] | Consulta propia |
| 9 | HSTS se aplica **por nombre**. Con `includeSubDomains`, un subdominio sin HTTPS queda inaccesible; el *preload* exige 12 meses y puede dejar inaccesible un sitio sin HTTPS | [verificado en la documentación] | [HSTS](https://developers.cloudflare.com/ssl/edge-certificates/additional-options/http-strict-transport-security/) |
| 10 | Los archivos estáticos de un Worker salen por defecto con `Cache-Control: public, max-age=0, must-revalidate` (el navegador revalida el HTML en cada visita) | [verificado de forma indirecta: varias fuentes citan la documentación] | [Default headers](https://developers.cloudflare.com/workers/static-assets/headers/#default-headers), [opennextjs #624](https://github.com/opennextjs/opennextjs-cloudflare/issues/624) |
| 11 | `cloudflared tunnel route dns <túnel> <nombre>` crea un CNAME hacia `<UUID>.cfargotunnel.com` y necesita `cert.pem`. El registro no se borra solo. `--overwrite-dns` existe, pero hay informes de que no funciona | [verificado en la documentación; lo de `--overwrite-dns`, terceros] | [DNS del túnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/dns/), [cloudflared #963](https://github.com/cloudflare/cloudflared/issues/963) |
| 12 | El *ingress* admite una regla `hostname` por nombre y tiene que terminar con una regla general. `cloudflared tunnel ingress validate` comprueba el archivo e `ingress rule <url>` dice qué regla atiende una dirección. Al parar `cloudflared` se cortan las conexiones WebSocket abiertas | [verificado en la documentación] | [Archivo de configuración](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/local-management/configuration-file/) |
| 13 | El servicio que crea `cloudflared service install` arranca con `cloudflared --no-autoupdate --config /etc/cloudflared/config.yml tunnel run`; `--config` va delante de `tunnel` | [verificado de forma indirecta: varias guías coinciden] | Guías de instalación de `cloudflared` |
| 14 | URL de versión (antes «preview URLs»): `<alias>-<worker>.<subdominio>.workers.dev`; **públicas por defecto**; alias con `wrangler versions upload --preview-alias`; alias y nombre del Worker juntos ≤ 63 caracteres; se conservan los 1000 alias más recientes. Si no hay ajuste propio, siguen a `workers_dev`; `preview_urls` explícito manda | [verificado en la documentación] | [Version URLs](https://developers.cloudflare.com/workers/configuration/previews/) |
| 15 | **No se usa** [usuario FP14]. Access se activa con un clic para `workers.dev` y para las URL de versión (*Settings > Domains & Routes > Enable Cloudflare Access*). Todas las URL de versión de la cuenta comparten una política | [verificado en el registro de cambios de Cloudflare, 2025] | [Un clic](https://developers.cloudflare.com/changelog/post/2025-10-03-one-click-access-for-workers/), [políticas](https://developers.cloudflare.com/changelog/post/2025-12-03-reusable-access-policies/) |
| 16 | **No se usa** [usuario FP14]: por esto no se da de alta. Zero Trust (incluye Access) es gratis hasta 50 usuarios, pero **pide un método de pago** al darse de alta, sin cobrar | [verificado en la página de alta de Zero Trust, a través del buscador; el límite de 50, en fuentes de terceros de diciembre de 2026] | [Alta](https://www.cloudflare.com/zero-trust/trial), [freetier.wiki](https://freetier.wiki/services/cloudflare-zero-trust/) |
| 17 | «Previews» (función nueva, página del 30-11-2026): `wrangler preview` por rama; en `workers.dev` llevan `X-Robots-Tag: noindex`; en un dominio propio crean un registro comodín y un certificado. **No se usa** en este diseño | [verificado en la documentación] | [Previews](https://developers.cloudflare.com/workers/previews/) |
| 18 | La plantilla de token «Edit Cloudflare Workers» incluye Workers Scripts (cuenta) y **Workers Routes (zona)**; cambiar rutas o dominios exige Workers Routes en la zona | [verificado en la documentación para la plantilla; lo de los dominios, terceros] | [Plantillas](https://developers.cloudflare.com/fundamentals/api/reference/template/), [svetek](https://svetek.com/docs/Configuration/Cloudflare/authorize-wrangler-github-website-deployments/) |
| 19 | La IP pública efímera de Oracle se conserva al parar y arrancar la instancia; se pierde si se termina la instancia o su VNIC | [verificado en la documentación de Oracle; dos guías de terceros dicen lo contrario] | [Public IP Addresses](https://docs.oracle.com/en-us/iaas/Content/Network/Tasks/managingpublicIPs.htm) |
| 20 | `cloudflared` 2026.4.0 cambia el valor por defecto de `--edge-ip-version` de `4` a `auto` | [verificado en `CHANGES.md`] | [CHANGES.md](https://github.com/cloudflare/cloudflared/blob/master/CHANGES.md) |

#### Quién hace qué en el cambio de dominio

| Parte | Dónde | Quién |
|---|---|---|
| Registros DNS, rutas y dominios del Worker, encender y apagar las URL de versión, reglas de redirección, analítica del panel | Panel de Cloudflare (inicias sesión tú, con autenticación en dos pasos) | **Tú** |
| Fusionar PR, crear la etiqueta `web-vX.Y.Z`, aprobar el despliegue en el entorno `produccion`, hacer *push* | GitHub | **Tú** |
| Copia y edición de `/etc/cloudflared/config.yml`, validar el *ingress*, reiniciar servicios, `actualizar.sh`, comprobaciones | VM de Oracle por SSH | **Un agente con SSH**, si la ficha de encargo lo autoriza y estás delante; si no, tú |
| `cloudflared tunnel route dns` | VM | Tú, o el agente **solo si la ficha de encargo lo dice expresamente**: la orden usa el certificado de la cuenta (`/root/.cloudflared/cert.pem`), aunque no lo muestra |
| Guiones, textos, `wrangler.jsonc`, flujos de GitHub Actions, README | PR | Agentes |
| Comprobaciones desde fuera | Cualquier equipo con `bash` y `curl` (la VM o Git Bash en Windows) | Cualquiera, con `deploy/comprobar-dominios.sh` |

**Reglas para los agentes en la VM:** nunca abren, copian ni muestran `/etc/cloudflared/*.json` ni
`/root/.cloudflared/cert.pem`; nunca ejecutan `wrangler` con un *token* en tu equipo; no aprueban
despliegues ni hacen *push*. `config.yml` no tiene secretos (el identificador del túnel y la ruta
del archivo de credenciales no lo son).

**Atajo de SSH** [propuesta]. En lugar de escribir la IP en cada orden, un alias en
`C:\Users\<tú>\.ssh\config` (si la VM se recrea, solo cambia la línea `HostName`):

```text
Host revientacajas-vm
    HostName <IP-pública-de-la-VM>      # la de deploy/README.md
    User ubuntu
    IdentityFile ~/.ssh/oracle_revientacajas
```

Con eso: `ssh revientacajas-vm "sudo bash /opt/revientacajas/deploy/actualizar.sh"`.

#### Fase 0. Foto de partida (FP14; solo lectura; 1-2 h)

**En el panel de Cloudflare (tú):**

1. *DNS > Records* de `joseardiles.online`: exporta los registros (*Import and Export > Export*) y
   guarda el archivo **fuera del repositorio**. Comprueba que `revientacajas` es un CNAME hacia
   `<UUID>.cfargotunnel.com` con **proxy activado** (nube naranja). La ruta de la fase 3 lo necesita.
2. *SSL/TLS > Edge Certificates*: anota si están activos «Always Use HTTPS» y HSTS. A 16-12-2026, el
   dominio principal no envía HSTS y `http://` no redirige [verificado]. **No actives HSTS** durante
   la mudanza; si algún día se activa, sin *preload* (hecho 9).
3. *Analytics & Logs > Traffic* de los últimos 30 días: anota las horas de menos tráfico (para la
   limpieza de la fase 4).
4. *Workers & Pages*: anota el subdominio de `workers.dev` de la cuenta (`<cuenta>` en este
   apartado). Es `revientacajas`: Cloudflare lo crea con el nombre del correo y se cambió en S7 (6.11.1)
   [verificado en S7].
5. **Access: no se usa.** Respondido el 18-12-2026 [usuario FP14]: no registras ningún método de
   pago en Zero Trust. Las versiones internas se prueban solo en local y tus sesiones de prueba se
   juegan en tu equipo (reglas de «Las versiones internas antes del MVP», al final de este apartado).
6. **Funciones de la zona que tocan al HTML** [usuario U05]. Al pasar de `workers.dev` a
   `joseardiles.online`, el juego queda bajo los ajustes de la zona. Anota el estado de **Bot Fight
   Mode** (*Security > Bots*), **Email Address Obfuscation** (*Scrape Shield*), **Rocket Loader**,
   **Always Online** y la inyección automática de **Web Analytics** (*Browser Insights*). Esta última
   **estaba encendida** en las dos zonas de la cuenta sin que nadie la pidiera, y mete `beacon.min.js`
   en el HTML: se apagó en `joseardiles.online` y en `joseloardiles.online` sigue encendida [verificado
   en S12]. Con Bot
   Fight Mode activo, las *JavaScript detections* se encienden solas y no se pueden apagar: meten
   un `<script>` en cada página HTML, cargan `/cdn-cgi/challenge-platform/…` y ponen la *cookie*
   `cf_clearance` [verificado en la documentación de JavaScript detections]. Email Address
   Obfuscation viene activa desde el alta, reescribe los correos del HTML (P37 llevará la dirección
   de privacidad) y mete `email-decode.min.js` [verificado en su documentación]. Con la CSP por
   *hashes*, cualquiera de las dos daría errores de CSP (A12), mandaría datos a Cloudflare sin
   consentimiento y rompería la promesa «sin *cookies*» (R62). Qué funciones se aplican también a
   las respuestas de un Worker en ruta o en dominio propio está [sin verificar]: lo dice el
   Playwright de humo de la fase 2. Lo que hay que dejar antes de la fase 3, en la fase 3.

**En la VM (agente con SSH o tú), solo lectura:**

```bash
cloudflared --version
systemctl cat cloudflared --no-pager        # qué archivo de configuración usa el servicio
sudo cat /etc/cloudflared/config.yml        # el ingress actual (sin secretos)
sudo cloudflared tunnel list                # nombre e ID del túnel «revientacajas»
sudo cloudflared tunnel info revientacajas  # conexiones activas
curl -sI http://localhost:7681/ | head -n 1 # ttyd responde en la propia máquina
sudo cp -a /etc/cloudflared/config.yml /etc/cloudflared/config.yml.fase0
```

Si `cloudflared` es anterior a 2026.4.0 y se actualiza más adelante, comprueba después que el túnel
conecta: desde esa versión intenta IPv6 si el sistema lo ofrece primero (hecho 20) [sin verificar en
esta VM; si falla, `--edge-ip-version 4`].

#### Fase 1. El modo clásico, también en `revientacajas-terminal` (WE04; semana del 22-03-2027)

**1.1 PR del agente** (antes, con la etiqueta `seguridad-revisada`, porque toca `deploy/`):
`deploy/aviso-terminal.sh`, los textos de `deploy/avisos/`, `revientacajas-web.service` apuntando al
envoltorio, `deploy/comprobar-dominios.sh` y el apartado nuevo de `deploy/README.md` (**escritos**, sin
fusionar). Qué hace cada uno está en «Archivos nuevos y cambios en `deploy/`», más abajo. Fusionarlos no enseña
ningún aviso: el día de la fase, otra PR copia `deploy/avisos/antes.txt` a `deploy/aviso.txt`.

**1.2 Segundo nombre en el túnel (VM):**

```bash
# Copia con fecha
sudo cp -a /etc/cloudflared/config.yml /etc/cloudflared/config.yml.antes-de-WE04

# Añadir la regla nueva justo antes de la regla general (la del 404)
sudo sed -i 's|^  - service: http_status:404$|  - hostname: revientacajas-terminal.joseardiles.online\n    service: http://localhost:7681\n  - service: http_status:404|' /etc/cloudflared/config.yml
sudo diff -u /etc/cloudflared/config.yml.antes-de-WE04 /etc/cloudflared/config.yml

# Validar y ver qué regla atiende cada nombre
sudo cloudflared --config /etc/cloudflared/config.yml tunnel ingress validate
sudo cloudflared --config /etc/cloudflared/config.yml tunnel ingress rule https://revientacajas-terminal.joseardiles.online
sudo cloudflared --config /etc/cloudflared/config.yml tunnel ingress rule https://revientacajas.joseardiles.online

# Aplicar (corta unos segundos las partidas abiertas de la terminal)
sudo systemctl restart cloudflared
systemctl is-active cloudflared

# Crear el registro DNS del nombre nuevo (CNAME con proxy hacia el túnel)
sudo cloudflared tunnel route dns revientacajas revientacajas-terminal.joseardiles.online

# Poner el aviso «antes» (reinicia el juego: otros segundos de corte en la terminal)
sudo bash /opt/revientacajas/deploy/actualizar.sh
```

El `sed` supone la sangría de dos espacios del ejemplo de `deploy/README.md`. Si el `diff` no
enseña las dos líneas nuevas, se edita a mano con `sudoedit /etc/cloudflared/config.yml`. El
resultado tiene que ser:

```yaml
tunnel: <ID-DEL-TUNEL>
credentials-file: /etc/cloudflared/<ID-DEL-TUNEL>.json
ingress:
  - hostname: revientacajas.joseardiles.online
    service: http://localhost:7681
  - hostname: revientacajas-terminal.joseardiles.online
    service: http://localhost:7681
  - service: http_status:404
```

El orden importa: primero la regla y el reinicio, después el registro DNS. Al revés, durante unos
segundos el nombre nuevo daría el 404 de la regla general.

**1.3 Redirección a HTTPS (tú, panel).** Hoy `http://` sirve el juego sin redirigir. Para la web
nueva hay que cerrarlo antes del cambio: `http://` y `https://` son orígenes distintos, así que una
partida empezada en `http://` no aparecería en `https://`, y el *service worker* y
`navigator.storage.persist()` solo funcionan en HTTPS. Dos formas:

- **Si ningún nombre de `joseardiles.online` depende de HTTP:** *SSL/TLS > Edge Certificates >
  Always Use HTTPS*: activado. Afecta a toda la zona.
- **Si hay dudas:** *Rules > Redirect Rules*, una regla solo para estos nombres. Filtro:
  `(not ssl and http.host in {"revientacajas.joseardiles.online" "revientacajas-terminal.joseardiles.online"})`.
  Destino dinámico: `concat("https://", http.host, http.request.uri.path)`, código 301, conservar
  la cadena de consulta. [sin verificar: los nombres exactos de la pantalla de reglas]

**1.4 Comprobaciones:**

```bash
bash /opt/revientacajas/deploy/comprobar-dominios.sh antes
curl -fsS https://revientacajas-terminal.joseardiles.online/token      # {"token": ""}
curl -fsS https://revientacajas-terminal.joseardiles.online/ | grep -o '<title>[^<]*</title>'   # ttyd - Terminal
# En la VM: el aviso está y el juego arranca (/token lo responde ttyd aunque el juego no arranque)
systemctl cat revientacajas-web | grep -q aviso-terminal.sh && test -r /opt/revientacajas/deploy/aviso.txt && echo "Envoltorio y aviso puestos"
sudo -u juego timeout 10 /usr/local/bin/revientacajas </dev/null 2>&1 | grep -q 'Bienvenido' && echo "El juego arranca"
```

Sin nombre, el juego usa «El Gato» y saluda con «Bienvenido, El Gato.» (`src/main.rs`); que llegue
al saludo con la entrada cerrada está [sin verificar]: si la línea no lo encuentra, vale con jugar en
el navegador, abajo.

Y en el navegador (tú): abre los dos nombres, lee el aviso, pulsa Intro y juega una caja en cada uno.
**La fase no se da por cerrada** hasta haber jugado en los dos.

**1.5 Vuelta atrás:** `sudo cp -a /etc/cloudflared/config.yml.antes-de-WE04 /etc/cloudflared/config.yml`
y `sudo systemctl restart cloudflared`; en el panel, borrar el registro `revientacajas-terminal`; una
PR que quite `deploy/aviso.txt`, y después ejecutar `actualizar.sh`. El dominio principal no se ha tocado.

**Corte:** ninguno en el dominio principal. Las partidas abiertas de la terminal se cortan unos
segundos en cada reinicio (hecho 12); ttyd vuelve a conectar al recargar.

#### Fase 2. Ensayo general en `revientacajas-ensayo` (WE04; la misma semana; 60-90 min)

Se ensaya todo con un nombre que no usa nadie: la ruta del día del cambio, su vuelta atrás, la
limpieza con dominio personalizado y la ruta `/datos/*` del Worker de datos conviviendo con las dos.
Durante el ensayo, la versión que tenga desplegada el Worker queda visible en ese nombre unos
minutos, como en cualquier prueba técnica sin personas (regla 4 de «Las versiones internas antes del
MVP»): se acepta, porque nadie juega en él [usuario FP14]. Es el mismo nombre que usó el *spike* S12 (6.13), que lo creó y lo
borró dentro del *spike*.

1. **Un registro igual que el real (VM):**
   `sudo cloudflared tunnel route dns revientacajas revientacajas-ensayo.joseardiles.online`.
   Sin regla en el *ingress*: el túnel responde 404. Comprueba
   `curl -s -o /dev/null -w '%{http_code}\n' https://revientacajas-ensayo.joseardiles.online/` → `404`.
2. **Dos bucles de medida (en dos terminales, en la VM o en Git Bash):**

   ```bash
   # DNS, preguntando directamente a Cloudflare (sin la caché de tu resolvedor)
   NS=alaric.ns.cloudflare.com   # o el primero de: dig +short NS joseardiles.online
   while true; do
     printf '%s  ' "$(date +%T)"
     dig +short @"$NS" revientacajas-ensayo.joseardiles.online A | head -n 1 | grep . || echo "NO EXISTE"
     sleep 2
   done | tee -a ~/ensayo-dns.log

   # HTTP
   while true; do
     printf '%s  %s\n' "$(date +%T)" "$(curl -s -o /dev/null --max-time 5 -w '%{http_code}' https://revientacajas-ensayo.joseardiles.online/plano)"
     sleep 2
   done | tee -a ~/ensayo-http.log
   ```

   Si en la VM falta `dig`: `sudo apt-get install -y bind9-dnsutils` [sin verificar si viene
   instalado].
3. **Ruta (lo del día del cambio):** *Workers & Pages > revientacajas > Settings > Domains & Routes >
   Add > Route*, patrón `revientacajas-ensayo.joseardiles.online/*`, zona `joseardiles.online`.
   Anota cuántos segundos pasan del 404 al 200 y que `/plano` devuelve la web (enlace profundo).
   Añade también la ruta `revientacajas-ensayo.joseardiles.online/datos/*` del Worker de datos con
   `RECOGIDA = "cerrada"` [usuario U04] (si WE06 todavía no está desplegado, el Worker del *spike*
   S12, que no necesita base para responder `410`) y comprueba que
   `curl -s -X POST -H 'Content-Type: application/json' -d '{}' https://revientacajas-ensayo.joseardiles.online/datos/v1/lotes`
   devuelve `410` con JSON y no la web. Y pasa el **Playwright de humo de A12** contra
   `https://revientacajas-ensayo.joseardiles.online`: cero errores de CSP y cero peticiones a otros
   orígenes (el paso 6 de la fase 0 dice por qué: las funciones de la zona ya se aplican aquí).
4. **Vuelta atrás de la ruta:** borra la ruta `/*` (la de `/datos/*`, no). Anota cuántos segundos
   tarda en volver el 404.
5. **Dominio personalizado (lo de la limpieza):** *DNS > Records*, borra `revientacajas-ensayo`;
   enseguida, en el Worker, *Add > Custom Domain* `revientacajas-ensayo.joseardiles.online`. Anota en
   `ensayo-dns.log` cuántos segundos dura «NO EXISTE» y comprueba el certificado:
   `curl -svI https://revientacajas-ensayo.joseardiles.online 2>&1 | grep -iE 'subject:|issuer:|HTTP/'`.
   Repite el `curl` del `POST` del paso 3: con el dominio personalizado, `/datos/*` sigue dando
   `410` con JSON.
6. **Cómo trata `wrangler` lo añadido en el panel:** lanza un despliegue con `web.yml` (con tu
   aprobación) sin rutas en `wrangler.jsonc` y mira si el dominio de ensayo sigue asignado. Esa
   respuesta fija la regla «panel y repositorio» de la fase 4 [sin verificar hoy].
7. **Desmontar:** quita la ruta `/datos/*` de ensayo del Worker de datos; quita el dominio
   personalizado del Worker (su registro DNS se borra solo); en
   *SSL/TLS > Edge Certificates*, borra a mano el certificado avanzado de `revientacajas-ensayo`
   (hecho 2); comprueba que el nombre ya no existe.
8. **Anotar** en `deploy/README.md`, apartado «Registro de cambios de dominio»: fecha, segundos de
   cada paso, incidencias.

**Si algo sale mal en el ensayo:** si la ruta no sirve la web (paso 3), el día del cambio se hace con
dominio personalizado directamente, aceptando el hueco (fase 3, alternativa). Si el dominio
personalizado falla (error 100117 o certificado que no llega), la limpieza se cancela y se queda la
ruta para siempre (fase 4, plan B permanente).

#### Fase 3. El cambio: la `v0.1.0` en el dominio principal (WE05; día de publicar)

**Condiciones para empezar:** criterios A1 a A16 de H1 en verde salvo A12, que se comprueba aquí
(A17 y A18 solo deciden si la `v0.1.0` sale con la bandera de los datos de uso encendida o apagada,
7.4.4); la versión `candidata` jugada en local con el mismo artefacto [usuario FP14]; ensayo hecho y
anotado; tres PR listas: (a) `wrangler.jsonc` con la ruta, `workers_dev: false` y
`preview_urls: false` (etiqueta `seguridad-revisada`), (b) aviso
«después», (c) `README.md` y `deploy/README.md`; dos horas libres después del cambio para mirar. Si
la `v0.1.0` lleva encendidos los datos de uso [usuario U04], además: el Worker de datos desplegado
unos días antes y probado con `curl` (mientras el nombre sigue sirviendo el juego de terminal, nadie
llama a `/datos/`) y P37 Privacidad publicada (DO07, FP15; 6.11.6). **En la zona** (tú, panel):
**Bot Fight Mode apagado** (en el plan gratuito es un ajuste de toda la zona) y una *Configuration
Rule* para `revientacajas.joseardiles.online` que apague Email Address Obfuscation y Rocket Loader
(fase 0, paso 6), y comprobar que **Web Analytics sigue apagado** en la zona [S12]; si quedara activa alguna *cookie* de seguridad de Cloudflare estrictamente
necesaria, P37 la nombra. Otra forma de frenar la ofuscación es servir el HTML con `Cache-Control:
no-transform` [verificado: la ofuscación no se aplica con esa cabecera], pero cómo se combina en
`_headers` con la cabecera de caché por defecto está [sin verificar]. **No hace falta hora
tranquila:** no hay hueco de DNS.

| # | Quién | Qué |
|---|---|---|
| 3.1 | Tú | Fusionas la PR (a) y creas la etiqueta `web-v0.1.0`. `web.yml` compila sin secretos y el trabajo `desplegar` espera tu aprobación |
| 3.2 | Tú | Apruebas el despliegue en `produccion`. `wrangler deploy` sube la `v0.1.0` y crea la ruta `revientacajas.joseardiles.online/*`. Desde ese momento el dominio principal sirve la web nueva; el DNS no cambia |
| 3.3 | Cualquiera | `bash deploy/comprobar-dominios.sh despues`; Playwright de humo contra el dominio principal (cero errores de CSP y cero peticiones a otros orígenes; `/dev/galeria` lleva a la página de error 404); en una ventana privada: portada con «Versión temprana 0.1», primera rueda del prólogo, enlace al modo clásico. Si la `v0.1.0` lleva los datos de uso [usuario U04], el humo con la opción encendida es el **primer envío real**: termina con «Borrar lo enviado» y un `curl` a `/datos/v1/borrar` con sus números de sesión que tiene que devolver `{"borradas": 0}` (ya no queda nada) |
| 3.4 | Agente con SSH o tú | Fusionas la PR (b) y `sudo bash /opt/revientacajas/deploy/actualizar.sh`: la terminal enseña el aviso «después» |
| 3.5 | Tú | Fusionas la PR (c) y haces *push* |
| 3.6 | Tú | Anotas la hora, los segundos y las incidencias en el registro de `deploy/README.md` |

Si la ruta no se pudiera crear desde `wrangler` (por ejemplo, por un permiso del *token*), se crea en
el panel como en el ensayo (paso 3) y la PR (a) se despliega después para que el repositorio diga lo
mismo que el panel.

La ruta del Worker de datos de uso, `revientacajas.joseardiles.online/datos/*` [usuario U04], va en
su propio `wrangler.jsonc` (`deploy/cloudflare/datos/`) y **no se toca** ni en este cambio ni en la
limpieza: entre dos rutas que coinciden gana la más concreta, y una ruta se ejecuta antes que un
dominio personalizado [verificado], así que sigue funcionando en las dos fases (6.11.6).

**Corte:** ninguno de DNS. La ruta tarda segundos en activarse [estimación; lo mide el ensayo]. Las
partidas del modo clásico abiertas en el dominio principal pueden seguir hasta que se recargue la
página [sin verificar]; al recargar llega la web nueva.

**Vuelta atrás** (mientras el túnel conserve la regla vieja, es decir, hasta la fase 4): panel,
*Worker > Settings > Domains & Routes*, borrar la ruta `revientacajas.joseardiles.online/*`. En
segundos, el dominio principal vuelve a servir el modo clásico. Después, **antes de cualquier otro
despliegue**, una PR que devuelva `wrangler.jsonc` al estado anterior y el aviso «antes». No hay
*service worker* en H1 (AP19 llega en H2), así que ningún navegador se queda atrapado con la web
nueva en caché: el HTML se revalida en cada visita (hecho 10).

**Cuándo volver atrás:** si la web no carga en dos navegadores distintos, o si en las primeras horas
aparece un defecto G1 (pierde partidas o bloquea el avance) que no se arregla ese mismo día. Un G2 a
G4 se corrige hacia delante con una `v0.1.1`.

**Alternativa, solo si el ensayo descarta la ruta:** dominio personalizado directo (pasos 4.1 y 4.2
de la fase 4, el mismo día y a la hora de menos tráfico). Corte de 20 a 60 segundos [estimación] y
hasta 30 minutos para quien preguntó en ese hueco (hecho 6); vuelta atrás: quitar el dominio del
Worker y `sudo cloudflared tunnel route dns revientacajas revientacajas.joseardiles.online`, con
otro hueco igual.

#### Fase 4. Limpieza (WE05; entre 7 y 14 días después; a la hora de menos tráfico)

| # | Quién | Qué |
|---|---|---|
| 4.1 | Tú | Deja corriendo el bucle de DNS del ensayo, con `revientacajas` en lugar de `revientacajas-ensayo`. **No abras la web desde tu red hasta el paso 4.3**: tu propio resolvedor recordaría «no existe» |
| 4.2 | Tú | *DNS > Records*: borra el CNAME `revientacajas`. Enseguida, en el Worker: *Add > Custom Domain* `revientacajas.joseardiles.online`. Cuando el bucle vuelva a dar direcciones, borra la ruta `revientacajas.joseardiles.online/*` (la de `/datos/*`, no) |
| 4.3 | Cualquiera | `bash deploy/comprobar-dominios.sh despues` y el certificado con `curl -svI` |
| 4.4 | Agente y tú | PR de `wrangler.jsonc` con `{ "pattern": "revientacajas.joseardiles.online", "custom_domain": true }` en lugar de la ruta. La despliegas con tu aprobación y compruebas que no cambia nada (el dominio ya es de este Worker) [sin verificar; lo responde el paso 6 del ensayo] |
| 4.5 | Agente con SSH o tú | Quitar el nombre viejo del túnel (abajo). Va al final: es lo que cierra la vuelta atrás al modo clásico |

```bash
sudo cp -a /etc/cloudflared/config.yml /etc/cloudflared/config.yml.antes-de-limpieza
# Borra la línea «- hostname: revientacajas.joseardiles.online» y la siguiente (su «service»).
# El patrón exige un punto justo después de «revientacajas»: no toca «revientacajas-terminal».
sudo sed -i '/^  - hostname: revientacajas\.joseardiles\.online$/,+1d' /etc/cloudflared/config.yml
sudo diff -u /etc/cloudflared/config.yml.antes-de-limpieza /etc/cloudflared/config.yml
sudo cloudflared --config /etc/cloudflared/config.yml tunnel ingress validate
sudo cloudflared --config /etc/cloudflared/config.yml tunnel ingress rule https://revientacajas.joseardiles.online   # ahora, la regla general (404)
sudo systemctl restart cloudflared
bash /opt/revientacajas/deploy/comprobar-dominios.sh despues
```

**Corte:** hueco de DNS entre borrar el CNAME y asignar el dominio, de unos 20 a 60 segundos con el
panel [estimación; el ensayo da la cifra real]. Quien pregunte en ese hueco puede ver «no existe»
hasta 30 minutos (hecho 6). Las partidas abiertas del modo clásico se cortan unos segundos con el
reinicio de `cloudflared`.

**Vuelta atrás:** si el dominio personalizado no se asigna (error 100117) o el certificado no llega,
`sudo cloudflared tunnel route dns revientacajas revientacajas.joseardiles.online` vuelve a crear el
CNAME; la ruta sigue puesta, así que la web vuelve a servirse por la ruta (el estado de la fase 3).

**Plan B permanente:** si el dominio personalizado falla dos veces, se queda la ruta para siempre,
con el CNAME del túnel como registro que la sostiene. Funciona igual para quien juega; el
inconveniente es que el panel enseña un registro «del túnel» para un nombre que sirve el Worker.
`deploy/README.md` lo explica.

#### Cuánto dura cada corte y cómo se vuelve atrás

| Fase | Dominio principal | Modo clásico | Estado |
|---|---|---|---|
| 1. Segundo nombre | Sin corte | Segundos por cada reinicio | [verificado: `cloudflared` corta los WebSocket al parar] |
| 2. Ensayo | Sin corte | Sin corte | Solo toca `revientacajas-ensayo` |
| 3. Cambio con ruta | Sin hueco de DNS; segundos hasta que la ruta se activa | Sin corte (ya está en su nombre) | [estimación; lo mide el ensayo] |
| 4. Limpieza | Hueco de 20 a 60 s; hasta 30 min para quien preguntó en él | Segundos por el reinicio | [estimación del hueco; los 30 min, verificados] |

El criterio B7 de H2 pedía «corte ≤ 5 min, anotado». Pasa a H1 dentro de A12 y a la limpieza (7.4.4).

| Estás en | Para volver al estado anterior | Hueco |
|---|---|---|
| Fase 1 | Restaurar `config.yml`, reiniciar, borrar el registro `revientacajas-terminal`, PR sin aviso | Ninguno en el dominio principal |
| Fase 3 | Borrar la ruta en el panel; PR que devuelve `wrangler.jsonc` | Ninguno |
| Fase 4 | `cloudflared tunnel route dns ...` para recrear el CNAME (la ruta sigue) | El de la propia limpieza |
| Después de la fase 4 | Quitar el dominio del Worker, recrear el CNAME y la regla del túnel | Otro hueco de DNS; desde H2, además, un *service worker* que se retire solo (AP19) |

#### Archivos nuevos y cambios en `deploy/`

| Archivo | Qué hace |
|---|---|
| `aviso-terminal.sh` | Enseña `deploy/aviso.txt`, si existe, espera a que se pulse Intro y abre el juego. Sin la espera, el juego limpiaría la pantalla y nadie lo leería. `src/` no se toca |
| `avisos/antes.txt` y `avisos/despues.txt` | Los dos textos: que el juego se muda, y que esto es ya el modo clásico. Sin fechas (regla 2 de 7.2.6). Para enseñar uno se copia a `deploy/aviso.txt`; para quitarlo, se borra |
| `revientacajas-web.service` | Al final de `ExecStart`, `/bin/sh /opt/revientacajas/deploy/aviso-terminal.sh` en vez del binario. Mismo usuario `juego` y mismo aislamiento |

**Nada se copia a `/usr/local`** [corregido, 22-12-2026]. La primera versión de este plan instalaba el
envoltorio y el aviso con `actualizar.sh`. Tenía una trampa: `actualizar.sh` se actualiza a sí mismo a mitad de
camino, y la versión vieja habría instalado el servicio nuevo sin el envoltorio que necesita, con el juego caído
hasta repetirlo. Al leerlos del repositorio, un `git pull` trae a la vez el servicio y lo que usa, e
`instalar.sh` y `actualizar.sh` no cambian.

**`deploy/comprobar-dominios.sh`** (lo usan las fases 1, 3 y 4 y cualquiera que quiera mirar):

```bash
#!/usr/bin/env bash
# Comprueba qué sirve cada nombre del proyecto.
# Uso: bash deploy/comprobar-dominios.sh antes|despues
set -u
FASE="${1:-despues}"
PRINCIPAL="revientacajas.joseardiles.online"
TERMINAL="revientacajas-terminal.joseardiles.online"
fallos=0

ok()    { printf 'OK     %s\n' "$1"; }
falla() { printf 'FALLA  %s\n' "$1"; fallos=$((fallos + 1)); }

es_terminal() { curl -fsS --max-time 10 "https://$1/token" | grep -q '"token"'; }
es_web()      { curl -fsS --max-time 10 "https://$1$2" | grep -q 'el golpe del siglo'; }
redirige() {
    local r
    r="$(curl -sS -o /dev/null --max-time 10 -w '%{http_code} %{redirect_url}' "http://$1/")"
    case "$r" in "301 https://$1/" | "308 https://$1/") return 0 ;; *) return 1 ;; esac
}

if es_terminal "$TERMINAL"; then ok "El modo clásico responde en $TERMINAL"; else falla "El modo clásico no responde en $TERMINAL"; fi
if redirige "$TERMINAL";    then ok "http://$TERMINAL redirige a HTTPS"; else falla "http://$TERMINAL no redirige a HTTPS"; fi
if redirige "$PRINCIPAL";   then ok "http://$PRINCIPAL redirige a HTTPS"; else falla "http://$PRINCIPAL no redirige a HTTPS"; fi

if [ "$FASE" = "antes" ]; then
    if es_terminal "$PRINCIPAL"; then ok "$PRINCIPAL sigue con el modo clásico"; else falla "$PRINCIPAL ya no sirve el modo clásico"; fi
else
    if es_web "$PRINCIPAL" "/";      then ok "La web nueva responde en $PRINCIPAL"; else falla "La web nueva no responde en $PRINCIPAL"; fi
    if es_web "$PRINCIPAL" "/plano"; then ok "Un enlace profundo (/plano) devuelve la web"; else falla "/plano no devuelve la web"; fi
    if curl -fsSI --max-time 10 "https://$PRINCIPAL/" | grep -qi '^content-security-policy:'; then
        ok "La cabecera CSP está puesta"
    else
        falla "Falta la cabecera CSP"
    fi
fi
exit "$fallos"
```

Supone que `app.html` lleva el título canónico de la portada, «Revientacajas: el golpe del siglo»
(canon b.8), y que ttyd responde `{"token": ""}` en `/token` (hecho 8).

#### `wrangler.jsonc` y los flujos de GitHub Actions

Los tres estados de `deploy/cloudflare/wrangler.jsonc` (antes del cambio, día del cambio y tras la
limpieza) están en 6.11.1. **Regla:** el estado del día del cambio **no se despliega antes**. Según
informes de terceros, `wrangler deploy` sin terminal interactiva pide sobrescribir los registros DNS
por su cuenta [sin verificar]: un despliegue adelantado con `custom_domain` podría intentar quitar el
CNAME del túnel. Por eso `deploy/cloudflare/wrangler.jsonc` entra en la lista de archivos sensibles
(etiqueta `seguridad-revisada`, 6.11.4) y los despliegues siguen siendo solo a mano y con tu
aprobación.

**`web.yml` en dos trabajos:** `compilar` (sin secretos; sube `app/build` como artefacto) y
`desplegar` (entorno `produccion`, descarga el artefacto y ejecuta `wrangler deploy`). Así tu
aprobación llega justo antes del despliegue y no espera a la compilación.

**`web-vista-previa.yml` [nuevo]** (resumen; acciones fijadas por SHA como en 6.11.4). El flujo
vive en `main` y se lanza siempre **desde `main`**: para jugar una PR recibe su número y solo el
trabajo sin secretos toca su código. El trabajo que tiene el *token* nunca hace *checkout* de la
rama de la PR, no ejecuta nada de ella (ni su `wrangler.jsonc`, que podría declarar un
`build.command`, ni sus paquetes) y solo toma de ella el artefacto `app/build`:

```yaml
name: web-vista-previa
on:
  workflow_dispatch:
    inputs:
      alias:
        description: "Nombre de la URL de versión: pr-12, consigna, candidata, semana"
        required: true
      pr:
        description: "Número de la PR que se compila (vacío: se compila main)"
        required: false
      compilacion:
        description: "publicacion (igual que producción) o desarrollo (con /dev)"
        type: choice
        options: [publicacion, desarrollo]
        default: publicacion
permissions: {}
jobs:
  compilar:                            # sin secretos: puede ver código sin revisar
    runs-on: ubuntu-latest
    permissions: { contents: read }
    steps:
      - name: Comprobar las entradas
        env: { ALIAS: "${{ inputs.alias }}", PR: "${{ inputs.pr }}" }
        run: |
          [[ "$ALIAS" =~ ^[a-z0-9-]{1,40}$ ]] || { echo "Alias no válido"; exit 1; }
          [[ -z "$PR" || "$PR" =~ ^[0-9]{1,6}$ ]] || { echo "PR no válida"; exit 1; }
      - uses: actions/checkout@<sha> # v7.0.1
        with:
          persist-credentials: false
          ref: ${{ inputs.pr && format('refs/pull/{0}/head', inputs.pr) || github.sha }}
      # toolchain, caché y Node, como en ci.yml
      - run: cargo xtask web --perfil "$PERFIL"          # [propuesta: la opción --perfil]
        env: { PERFIL: "${{ inputs.compilacion }}" }
      - uses: actions/upload-artifact@<sha> # vN
        with: { name: web, path: app/build }
  subir:
    needs: compilar
    runs-on: ubuntu-latest
    environment: vista-previa          # token solo con Workers Scripts; solo desde main; pide tu aprobación
    permissions: { contents: read }
    steps:
      - uses: actions/checkout@<sha> # v7.0.1
        with: { persist-credentials: false }              # main, nunca la rama de la PR
      - run: npm ci --ignore-scripts                      # wrangler fijado en su package-lock.json [propuesta]
        working-directory: deploy/cloudflare
      - uses: actions/download-artifact@<sha> # vN
        with: { name: web, path: app/build }              # lo único que llega de la PR
      - name: Subir la versión
        working-directory: deploy/cloudflare
        env:
          ALIAS: "${{ inputs.alias }}"
          CLOUDFLARE_API_TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          CLOUDFLARE_ACCOUNT_ID: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
        run: npx --no-install wrangler versions upload --config wrangler.jsonc --preview-alias "$ALIAS" --message "$GITHUB_SHA" > /dev/null
```

El alias y el número de la PR pasan por variables de entorno y se validan (lo que pide `zizmor`); 40
caracteres como mucho, porque alias, guion y `revientacajas` no pueden pasar de 63 (hecho 14).
`wrangler` se instala con `npm ci --ignore-scripts` desde un `package-lock.json` de `main`, con la
misma versión fijada que `web.yml`, y `npx --no-install` impide que descargue otra al vuelo. La
salida de `wrangler` no se imprime: los registros de Actions de un repositorio público los lee
cualquiera. Nunca se lanza en `pull_request` ni desde un *fork*: solo a mano, y el entorno
`vista-previa` rechaza cualquier rama que no sea `main` (6.11.4). `zizmor` (trabajo `flujos`) revisa
el flujo con sus reglas de disparadores peligrosos, inyecciones y permisos; que tenga una regla
propia para el envenenamiento de artefactos está [sin verificar]: hasta saberlo, la revisión de la
PR que toque este flujo comprueba a mano que `subir` no ejecuta nada de lo descargado.

**Tokens de Cloudflare** (los creas tú: el de `vista-previa` y el de `produccion` en S7; el de
`datos`, en S12): `vista-previa`, solo **Workers Scripts: Edit** en la cuenta; `produccion`, además
**Workers Routes: Edit** en la zona `joseardiles.online` (hecho 18; sin este permiso, el paso 3.2
falla); `datos`, además el permiso de **D1** (6.11.4).

#### Las versiones internas antes del MVP

Respondido el 18-12-2026 [usuario FP14]: **Cloudflare Access no se usa** (no registras un método de
pago en Zero Trust) y las versiones internas se prueban **solo en local, en tu equipo**.

| Qué | Dónde | Compilación | Quién la sube |
|---|---|---|---|
| El trabajo de cada día, H1a «La consigna» (`v0.1.0-pre.1`), una PR que quieras jugar, la demo de la semana (7.9.7) | Tu equipo: el servidor de desarrollo (`http://localhost:5173`) o `wrangler dev` con la compilación ya hecha | `desarrollo` (con `/dev`) o `publicacion` | Nadie: se compila en tu equipo |
| Candidata de cada versión pública (`v0.1.0`, `v0.1.1`...), también la de tu sesión de H1 | Tu equipo, con `wrangler dev` y el artefacto de la CI | `publicacion`, del mismo *commit* que llevará la etiqueta | `web-vista-previa.yml` la compila; la descargas con `gh run download` y rechazas la subida [propuesta] |
| Pruebas técnicas sin personas que necesitan HTTPS: S7 (CSP, *service worker*, Safari en un móvil real) y, si alguna prueba lo exige, la candidata | `https://<alias>-<sufijo>-revientacajas.<cuenta>.workers.dev`, solo mientras dura la prueba | `desarrollo` (la candidata, `publicacion`) | `web-vista-previa.yml`, con tu aprobación |
| El Worker `revientacajas` (de S7 al día del cambio) | Ninguna dirección pública (`workers_dev: false`); solo responde en el ensayo de la fase 2, por su ruta en `revientacajas-ensayo` | `publicacion` | El primer despliegue, `web-vista-previa.yml` (acción `crear`, entorno `vista-previa`) [verificado en S7]; los siguientes, `web.yml`. Siempre con tu aprobación |

**Reglas:**

1. **El dominio principal no sirve nunca una versión interna.** Hasta el día del cambio sirve el
   modo clásico; desde ese día, solo la última versión publicada.
2. **No se crean más nombres en `joseardiles.online` para pruebas.** Ni `revientacajas-beta` ni las
   «Previews» con dominio propio (hecho 17), que crearían un registro comodín y su certificado. La
   única excepción es `revientacajas-ensayo`, que existe solo mientras dura el *spike* S12 (6.13) y
   el ensayo de la fase 2, y se borra al terminar cada uno (registro DNS y certificado avanzado).
3. **Nadie más que tú juega una versión interna antes de publicarla** [usuario FP14]. Durante el
   desarrollo, la web se prueba en local: el servidor de desarrollo y `wrangler dev`. Tus sesiones de
   prueba también se juegan **en tu equipo**, nunca en una URL de `workers.dev`: no hay probadores
   externos [usuario FP9], así que no hay correos ni registros de acceso de nadie.
4. **`workers.dev` y las URL de versión, solo para pruebas técnicas sin personas** [usuario FP14]:
   el *spike* S7 (CSP, *service worker*, Safari en un móvil real, que necesita HTTPS) y el ensayo del
   día del cambio (fase 2, que además usa su ruta en `revientacajas-ensayo`). En ellas solo van
   compilaciones `desarrollo`, salvo la candidata de la regla 5. Se encienden para la prueba y se
   apagan al terminar: `workers_dev: false` y `preview_urls: false` salvo durante esas pruebas. Mientras
   están encendidas son **públicas a todos los efectos**: el repositorio es público y los registros
   de GitHub Actions también, así que el alias (una entrada del flujo) lo puede leer cualquiera. Por
   eso los alias llevan un sufijo difícil de adivinar, que se genera dentro del trabajo y se
   enmascara con `::add-mask::`; la salida de `wrangler` (la URL completa) no se imprime (ya no se
   imprime en `web-vista-previa.yml`). Cloudflare pone `X-Robots-Tag: noindex` en las URL de versión:
   no hace falta en `_headers`, y la prueba avisa si un día no viniera [verificado en S7]. Apagadas,
   responden 404 [verificado en S7]. La dirección completa la ves en el panel de Cloudflare.
5. **La candidata se comprueba en local con el mismo artefacto** [propuesta]. `web-vista-previa.yml`
   la compila del *commit* que llevará la etiqueta; la descargas y la sirves con `wrangler dev`. Si
   una prueba técnica de la candidata exige HTTPS, va a una URL de versión sin participantes, que se
   apaga al terminar (regla 4).
6. **Cada alias es un origen distinto y tiene sus propias partidas.** La web lo dice con una franja
   en cuanto detecta que se abre desde `*.workers.dev`: «Versión de prueba: candidata. Lo que
   juegues aquí se queda en esta dirección; para llevártelo, exporta tu progreso desde Ajustes.» La
   franja y el destino de los datos de uso se deciden **al cargar**, según el origen (6.11.6), así
   que la candidata es, byte a byte, la misma compilación que se publica: mismo *commit* y mismo
   artefacto.
7. **Tu sesión de H1 juega en tu equipo, con la candidata** [usuario FP14] [usuario FP9]. Empieza
   con una partida nueva: en local todas las sesiones comparten origen, así que cada una se abre en
   una ventana privada o en un perfil del navegador limpio [propuesta]. Al cerrar la sesión,
   «Exportar progreso» guarda la partida; tras publicar, se importa en el dominio principal (mismo
   formato de partida, versión 1). Desde tu equipo no se envían datos de uso: fuera del dominio
   principal la web usa el destino simulado (6.11.6).
8. **Tras el cambio,** producción solo vive en el dominio principal; `workers_dev` y `preview_urls`
   siguen apagados salvo durante una prueba técnica sin personas (regla 4).

### 6.11.6 Datos de uso anónimos opcionales [usuario U04]

Decidiste que el juego pueda enviar **datos de uso anónimos**, **opcionales y apagados por
defecto**, a un **Worker** de Cloudflare con una **base de datos** (D1) [usuario U04]. Exige
consentimiento, política de privacidad y mantenimiento. Este apartado es el diseño completo:
principios, catálogo de hechos, arquitectura, privacidad y ley, mantenimiento y coste. Todo lo que
añade es [propuesta] hasta que lo apruebes; las cifras llevan su marca ([estimación], [cálculo],
[verificado …] o [sin verificar]). Las fuentes están al final del apartado, con la fecha de
consulta.

No discute la decisión: la incorpora. Donde la decisión cuesta horas, riesgos u obligaciones
legales, lo dice con números.

**Una precisión sobre «anónimos».** La decisión conserva su nombre, pero lo que se guarda no es
anónimo en sentido estricto: es **seudónimo**. Cada fila lleva un número de sesión al azar, el
equipo de quien juega conserva la lista de los suyos y, con pocos jugadores, el contenido de dos
sesiones de una misma partida podría bastar para unirlas. Por eso el juego no dice «anónimos» en
ninguna pantalla (4.11.8, K110), el diseño reduce lo que permitiría unir sesiones (principio 10) y
el plan trata estos datos como datos personales («Privacidad y ley»).

**Dónde está el resto.** Las pantallas (la pregunta en P05, P37 Privacidad, P38 Lo que se ha
enviado, P27-11, P28-15 y su accesibilidad), en 4.11.8. Para qué sirve cada dato y cómo se calibran
los retos, en 2.10.3. El *spike* S12, en 6.13. La tarea FP15, en 7.3. Los criterios A17, A18 y B13
y la regla «U04 no retrasa el MVP», en 7.4.4 y 7.4.5. Los paquetes NR16, WE06, AP26, XT07, CI07, ES07
y WE07, en 7.5.1. Los riesgos R56 a R62, en 7.10. El coste, también en 7.11.

**Cómo queda, en diez líneas:**

1. Nada sale del equipo hasta que la persona pulsa **«Compartir datos de uso»**. La pregunta se hace
   **una sola vez por partida**, en el plano, **después** del prólogo, con **«Ahora no»** igual de
   visible. Solo desde los 16 años, con la casilla «Tengo 16 años o más» sin marcar.
2. Se envían **hechos** del juego (qué rueda, si encajó, qué pista, cuánto tardó, qué ficha leyó),
   nunca lo que la persona escribe, ni su alias, ni su código, ni sus ajustes de accesibilidad.
3. **Sin identificadores persistentes**: cada sesión lleva un número al azar que solo conoce ese
   equipo. Sirve para ordenar los hechos y para que la persona pueda **borrar lo enviado**. Por ese
   número los datos son **seudónimos**, no anónimos, y se tratan como datos personales.
4. La partida **sigue guardándose solo en el equipo**. Sin cuentas en la v1 (K79).
5. En **Ajustes, Tus datos** se apaga en un clic, se ve **todo lo enviado** tal cual salió, se
   descarga y se borra.
6. El destino es una ruta del **mismo origen**, `revientacajas.joseardiles.online/datos/*`, servida
   por un **Worker aparte** (el del juego sigue siendo solo archivos estáticos). La CSP
   (`connect-src 'self'`) **no cambia**.
7. **D1** y no Analytics Engine: recuentos exactos con muestras pequeñas, retención que decides tú y,
   sobre todo, **se pueden borrar las filas de una sesión** (Analytics Engine no permite borrar).
8. Los hechos se guardan **180 días**; después solo quedan totales sin número de sesión.
9. Coste: **0 €** en el plan gratuito hasta unas 100 sesiones con datos al día sostenidas
   [cálculo]; si se supera la cuota de D1, se pierden o retrasan datos, nunca el juego [sin
   verificar si se agotan las 100 000 peticiones diarias de Workers de la cuenta: «Coste», más
   abajo]. Quizá haga falta pagar un representante en la UE (art. 27 del RGPD) [sin verificar].
10. Cuesta **≈ 12-24 JP** de agentes y **≈ 70-115 h tuyas** hasta la 1.0 (construir ≈ 30-60 h y
    mantener ≈ 40-55 h) [cálculo]. Con 20 h por semana [usuario U02], eso mueve la P50 del MVP
    **unas 2 semanas** y la de la 1.0 **unas 5 semanas**, salvo que se aplique la regla «U04 no
    retrasa el MVP» (7.4.4; fechas en 7.2.4).

#### Principios de los datos de uso

Cada principio dice qué obliga a hacer. Si una implementación no cumple uno, es un defecto **G1**
(7.6.10): toca la privacidad de quien juega. Se citan como «principio 1» a «principio 12» (sin
prefijo, para no confundirlos con las pantallas `P01` a `P38`).

| # | Principio | Qué obliga a hacer |
|---|---|---|
| 1 | **Opcional y apagado por defecto** | El ajuste empieza en «No». Ninguna pantalla lo preselecciona en «Sí». Ningún premio por encenderlo: ni monedas, ni insignia, ni cosmético (también lo exige la ley peruana para menores: un consentimiento a cambio de un regalo no es libre, reglamento de la Ley 29733, art. 3.3) |
| 2 | **Nada se envía antes de consentir** | Sin consentimiento no existe la cola, no se calcula ningún hecho para enviar y no se hace ninguna petición a `/datos/`. Decir «Ahora no» tampoco se envía: no sabremos cuánta gente dice que no |
| 3 | **Sin cuentas** | Se mantiene K79: sin cuentas en la v1. Los datos de uso no son una cuenta ni una copia en la nube |
| 4 | **La partida sigue en el equipo** | La partida, sus ajustes y su exportación no cambian. Los datos de uso no se usan nunca para restaurar ni sincronizar nada |
| 5 | **Nunca texto libre ni nada que identifique** | Ni alias, ni trato, ni nada de lo que se teclea (huecos, salidas, código, búsquedas), ni mensajes de `rustc`, ni rutas, ni IP, ni país, ni navegador. Se garantiza con **tipos**: los hechos no tienen campos de texto libre («Tipos compartidos: el *crate* `datos-uso`», más abajo) |
| 6 | **Sin identificadores persistentes** | Ni de equipo, ni de partida, ni de instalación. Solo un **número de sesión** al azar que cambia en cada sesión (justificación abajo) |
| 7 | **Se apaga en cualquier momento** | Un interruptor en Ajustes, Tus datos. Al apagar, la cola pendiente se borra al momento, sin enviarse |
| 8 | **Se ve y se descarga lo enviado** | P38 «Lo que se ha enviado» enseña la copia exacta de lo que salió, y «Descargar lo enviado» la guarda en un archivo |
| 9 | **Se puede borrar lo enviado** | «Borrar lo enviado» pide al servidor que borre las sesiones de esa partida; y todo se borra solo a los 180 días |
| 10 | **Mínimo necesario y difícil de enlazar** | Cada campo del catálogo dice para qué métrica sirve. Un campo sin métrica no entra. Los valores que podrían afinar demasiado o servir para unir dos sesiones van redondeados o en tramos: `t` a 10 s; `tiempo_s` y `ficha_s` a 5 s (las medianas de 2.10.3 no necesitan más); días, noches, monedas y botín en tramos; **ningún contador acumulado exacto**. La prueba de enlazabilidad de A17 lo comprueba |
| 11 | **Lo mismo en web y escritorio** | La misma pregunta, el mismo ajuste y los mismos hechos. El taller **nunca** envía código |
| 12 | **Se puede quitar entera** | Una bandera de compilación apagada por defecto: los *forks* y las compilaciones de prueba no llevan ni la pregunta ni el código que envía («Banderas», más abajo). Y un interruptor general en el servidor que cierra la recogida en minutos («El Worker de datos») |

**El número de sesión: por qué existe y cómo se rota y se borra.**

*Qué es.* 128 bits al azar (`crypto.getRandomValues`), escritos como 32 cifras hexadecimales. Se
crea al abrir el juego con una partida que comparte datos, y **cambia**: al cerrar el juego, al
cambiar de partida y tras 30 minutos sin actividad [propuesta].

*Por qué hace falta.* Sin él, cada hecho llegaría suelto y no se podría saber:

- si quien falló una rueda leyó después la ficha del Escribano y acertó la variante siguiente (RD7 y
  la regla «fichas leídas tras un fallo ≥ 80 %»);
- dónde **se deja** una caja o una sesión (RD1: abandonos; RD2: sesiones que acaban tras una alarma
  general);
- la **discriminación** de un reto (2.10.3), que compara acertar ese reto con acertar los demás de
  la misma sesión;
- y, sobre todo, **qué borrar** cuando alguien pulsa «Borrar lo enviado».

*Por qué no es persistente.* Dos sesiones de la misma persona llevan números distintos y el servidor
no guarda nada que las una: ni IP, ni equipo, ni partida. Pero con pocos jugadores el **contenido**
de las sesiones podría permitir unirlas (los mismos ajustes en H01, un tramo de antigüedad que
encaja, el día de llegada). Por eso el principio 10 pone en tramos todo lo que serviría para
encadenarlas, A17 lo prueba con 20 partidas simuladas, y el plan trata los datos como personales
aunque nadie busque unirlos. Los datos no se usan para seguir a nadie de un día a otro, y por eso
algunas métricas (retención a dos semanas, cuántas **personas** usan «No lo sé todavía») salen solo
de tus sesiones de prueba (2.10.3, 7.6.8) [usuario FP9].

*Dónde vive y cuándo se borra.*

| Dónde | Qué guarda | Cuánto tiempo |
|---|---|---|
| Memoria del juego | El número de la sesión en curso | Hasta que la sesión termina |
| Este equipo, IndexedDB (`datos-uso/enviados/<partida>`) | Los números de las sesiones enviadas y una copia de cada lote, para P38 y para poder borrarlos | 180 días; se borra antes con «Borrar lo enviado», al apagar si la persona lo pide, y con la partida cuando se vacía de «Partidas borradas», después de ofrecer «Borrar también lo enviado» (4.11.8) |
| Servidor (D1) | El número como clave de cada hecho | 180 días; después, solo totales sin número («Retención y borrado», más abajo) |

Si la persona borra los datos del navegador (o Safari los borra tras 7 días sin abrir el juego,
6.5.7), sus números se pierden: nadie, tampoco el proyecto, puede encontrar ya qué filas eran suyas,
y se borran solas al cumplir 180 días. La política lo dice así.

#### Catálogo de hechos

**Palabras de este catálogo.**

| Palabra | Qué es |
|---|---|
| **Hecho** | Una cosa que pasó en el juego y que se puede enviar: «la rueda R01.2 no encajó». En la interfaz se dice «hecho» (P38) |
| **Lote** | Un paquete de hechos que se envía de una vez, con un sobre común |
| **Sesión** | El tiempo entre abrir el juego con una partida y cerrarlo, cambiar de partida o pasar 30 minutos sin actividad |
| **Diario de sesión** | El registro local completo que ya preveía el plan para las pruebas con principiantes, hoy tus sesiones de prueba (7.6.8) [usuario FP9]. Los hechos son una **proyección reducida** del diario: misma fuente, mucho menos detalle |

**El sobre de cada lote.**

| Campo | Tipo | Qué es | Por qué hace falta |
|---|---|---|---|
| `esquema` | entero de 16 bits | Versión del formato de los hechos (empieza en 1) | Que el servidor sepa validar y que un cambio de formato no mezcle datos |
| `consentimiento` | entero de 16 bits | Versión del texto de la pregunta que la persona aceptó | Prueba del consentimiento sin saber quién es (la carga de la prueba es del responsable: reglamento de la Ley 29733, art. 9) |
| `sesion` | 32 cifras hexadecimales | Número de sesión | Ordenar hechos, deduplicar reintentos y poder borrar |
| `lote` | entero de 16 bits | Orden del lote en la sesión | Reintentos sin duplicados y límites por sesión |
| `plataforma` | `web` \| `escritorio` | Dónde se juega | RD16: web y escritorio desequilibrados |
| `juego` | versión, p. ej. `0.1.0` | Versión del juego | Atribuir un fallo (P28) o un cambio de dificultad a una versión |
| `contenido` | versión o *hash* corto del índice | Versión del contenido | Cada reto lleva además su `revision` |
| `hechos` | lista de 1 a 100 | Los hechos | Ninguno: es la carga |

Límites del lote: **≤ 100 hechos y ≤ 48 KiB** (49 152 bytes), para caber en el envío al cerrar la
pestaña («El cliente», más abajo). Un lote de 100 hechos de ejemplo ocupa 24 574 bytes, la mitad; pero
100 ruedas con todos los campos opcionales llenos pueden pasarse, así que el cliente parte el lote
**por bytes**, no solo por número de hechos [medido en S12].

**Campos comunes de cada hecho.**

| Campo | Tipo | Qué es | Por qué |
|---|---|---|---|
| `tipo` | texto de una lista cerrada | El nombre del hecho (lista de abajo) | Distinguirlos |
| `n` | entero ≥ 1 | Orden del hecho en la sesión | Reconstruir secuencias («falló, leyó la ficha, acertó») y no duplicar |
| `t` | segundos desde el inicio de la sesión, redondeados a 10 (tope 43 200) | Momento relativo | Duraciones **sin** la hora del reloj: la hora del día no se envía. El orden fino lo da `n` |

**Los hechos.** Los ids son los del contenido (6.6.2): retos `R01.2`, cajas del distrito `J00`,
`J05m`, cajas `05-el-puerto/aduana`, llaves `C05.4`, láminas `L05`, guiones `G05-mover-string`,
malentendidos `mover-borra-datos`, insignias `primer_clac`, pantallas de error `P28-5`. Los tipos de
reto son `T01` a `T14` y `montaje`. Los hechos se numeran `H01` a `H17` (dos cifras, como los
riesgos `R01`; los hitos llevan una: `H1`) **[canon K113]**. Al final de cada título va el hito desde el que se
envía.

**H01 `inicio`**: al empezar la sesión (va en el primer lote). Desde H1. En la base se guarda solo en la
fila de la sesión, no en `hecho` [S12].

| Campo | Tipo | Por qué hace falta |
|---|---|---|
| `pantalla` | `estrecha` (< 768 px), `media` o `ancha` (≥ 1280 px) | Móvil frente a escritorio: RD16, fallos de disposición, tiempos por tamaño de pantalla |
| `dificultad` | `aprendiz`, `oficial`, `maestro` | Calibrar el acierto por dificultad (3.6.5) |
| `ajuste_automatico` | sí o no | Saber si el «ojo del Jefe» (3.6.6) está actuando |
| `ofrecer_pista` | `nunca`, `tras_2`, `tras_1` | Interpretar el uso de pistas |
| `preguntar_seguridad` | sí o no | Interpretar la calibración «Lo sé / Lo dudo» |
| `porques` | `automaticas`, `siempre`, `nuevos` | Interpretar la pregunta del porqué (RD13) |
| `prologo_terminado` | sí o no | Curva de avance sin identificadores |
| `distritos_terminados` | `0`, `1-2`, `3-6`, `7-11`, `12-15` (tramos: es un contador acumulado) | Ídem |
| `antiguedad` | `hoy`, `2-7`, `8-30`, `31-90`, `mas_90` días desde que empezó la partida | Ídem; ritmo real de avance |
| `ausencia` | `primera`, `0`, `1`, `2-7`, `8-30`, `mas_30` días desde la sesión anterior | Señal de vuelta («ganas de volver» en el campo; RD5) |
| `noches` | `1`, `2-3`, `4-7`, `8-15`, `16-30`, `mas_30` noches trabajadas | Constancia sin rachas (K36) |

Solo ajustes que **cambian reglas** (columna P de 3.12). Nunca los de presentación ni de
accesibilidad («Lo que nunca se envía», más abajo).

**H02 `plan_del_jefe`**: al salir de P07. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `parada` | 0 a 15 o `banco` | Qué plan |
| `pantallas_vistas`, `pantallas_total` | enteros | RD3: demasiado texto |
| `micro_acertadas`, `micro_total` | enteros | Comprensión antes de jugar |
| `sin_chuleta_acertadas` | 0 a 2 | Las dos preguntas finales (2.2.3) |
| `saltado` | sí o no | «Saltar el plan» y su efecto en el acierto |
| `tiempo_s` | segundos, redondeados a 5 (tope 1800) | RD3 |

**H03 `caja_empieza`**: al pulsar «Empezar la caja». Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `caja` | id de caja | Qué caja |
| `aspecto` | `hucha`, `caja_fuerte`, `caja_blindada`, `caja_distrito` | Comparar por tipo de caja |
| `contexto` | `golpe`, `repaso`, `prueba_acceso`, `examen_acceso`, `revision_jefe`, `golpe_del_dia`, `mesa_de_trabajo`, `ronda_del_sereno`, `maquina_del_tuerto`, `practicar_sin_alarma` | Separar el acierto «de verdad» del de práctica |
| `repetida` | sí o no | RD8: granjas de botín |

**H04 `rueda`**: cada rueda respondida o con «No lo sé todavía». Desde H1 (los campos de repaso,
desde H2). Es el hecho principal: el que calibra los retos.

| Campo | Tipo | Por qué |
|---|---|---|
| `reto`, `revision` | id de reto y entero | La unidad de calibración; `revision` separa versiones de un reto (6.6.6) |
| `tipo_reto`, `nivel` | `T01`…`T14`, `montaje`; `N1`, `N2`, `N3`, `J` | Medianas por tipo y nivel (2.10.3) sin cruzar con el contenido. Se llama `tipo_reto` porque `tipo` ya es el nombre del hecho, y en JSON no pueden convivir [verificado en S12] |
| `caja`, `posicion`, `total` | id de caja; rueda n de m | Curva dentro de la caja (canon d.2) |
| `intercalada` | sí o no | Desde la parada 6 (3.3.1) |
| `vez` | 1 a 9 (tope) | Cuántas veces ha visto esta partida este reto: el «primer intento» es `vez = 1` |
| `vuelve` | sí o no | Rueda que vuelve tras un fallo con otra variante |
| `visto_hace` | `nunca`, `menos_14`, `mas_14` días | RD4: variantes repetidas en 14 días |
| `resultado` | `acierto`, `fallo`, `casi`, `no_lo_se`, `desconocida` | La métrica p (2.10.3); `desconocida` = intento neutro de la web (6.7.8) |
| `eleccion` | lista de hasta 16 enteros (0 a 63) | **Índices del archivo del reto** de las opciones, fichas o líneas elegidas (T01, T02 en N1, T03, T04 con fichas, T07, T09, T12). Nunca lo tecleado. Sirve para el reparto de distractores |
| `malentendido` | id de malentendido o nada | El que reconoció el núcleo en una respuesta incorrecta conocida, también en las tecleadas. Reparto de ideas equivocadas (6.6.6) |
| `porque` | `acierto`, `fallo` o nada | RD13 y la regla «acierto con el porqué fallado» |
| `seguridad` | `lo_se`, `creo_que_si`, `lo_dudo` o nada | Calibración (2.10.2) |
| `pista` | 0 a 3 | La más profunda usada: 1 estetoscopio, 2 rayos X, 3 chuleta (2.10.2, RD12) |
| `estetoscopio_gratis` | sí o no | La regla de los 3 minutos (1.14.10) |
| `silenciador` | sí o no | Uso del silenciador |
| `lamina_antes` | sí o no | Si abrió la lámina antes de responder («Ver el mecanismo mientras pienso») |
| `modo_respuesta` | `fichas`, `teclado` o nada | Solo T02 en N2, T04 y T06: escribir es más difícil que arrastrar |
| `tiempo_s` | segundos, redondeados a 5 (tope 900) | Tiempo mediano por tipo y nivel (2.10.3) |
| `tanteo` | sí o no | Lo detecta el núcleo (3.3.6): RD6 |
| `leitner` | 0 a 5 o nada | Solo en el repaso (H2): caja de Leitner de la llave |
| `intervalo` | `1`, `2-3`, `4-6`, `7-13`, `14-29`, `30_mas` días o nada | Solo en el repaso (H2): **retención** = acierto con intervalo ≥ 7 días (2.10.1) |

**H05 `explicacion`**: al cerrar el resultado de una rueda. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `rueda` | el `n` de la rueda | Enlazar con su H04 |
| `ficha` | `leida`, `cerrada_antes` o nada | «Leída» con la regla del núcleo (6 s y final visto, 3.13.5). RD7 y el umbral «≥ 80 % tras un fallo» |
| `ficha_s` | segundos: `0` si son menos de 3; si no, redondeados a 5, con un mínimo de 5 (tope 600) | RD3: fichas cerradas en menos de 3 s |
| `lamina`, `pasos_vistos`, `pasos_total` | id de lámina y enteros | Si la explicación visual se recorrió |
| `mensaje_original` | sí o no | Abrió el mensaje original de `rustc` (lectura de errores) |
| `inspectora` | sí o no | Abrió el parte de la inspectora (pánicos) |

**H06 `lamina`**: una lámina abierta fuera del resultado. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `lamina`, `guion` | id de lámina; id de guion o nada | Qué láminas se consultan |
| `origen` | `rayos_x`, `cuaderno`, `plan`, `reto` | Desde dónde |
| `pasos_vistos`, `pasos_total`, `hasta_el_final` | enteros y sí o no | Señal indirecta de lámina confusa (se abandona a mitad) |
| `tiempo_s` | segundos, redondeados a 5 (tope 1800) | Ídem |

No se envía **cómo** se miró (manivela, tabla o narración): la vista de tabla y la narración son
ajustes de accesibilidad.

**H07 `alarma`**: al encenderse un piloto. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `caja` | id de caja | Dónde |
| `piloto` | 1 a 3 | RD2: las alarmas agobian |
| `general` | sí o no | El tercer piloto: «sesiones que acaban tras una alarma general» |
| `silenciador` | sí o no | Si el silenciador evitó el piloto |

**H08 `ayuda`**: al ofrecerse una ayuda del sistema. Desde H1 (algunas, desde H2).

| Campo | Tipo | Por qué |
|---|---|---|
| `clase` | `refuerzo_reme`, `bajar_marcha`, `revision_jefe`, `pista_ofrecida`, `prueba_acceso`, `examen_acceso` | Saber si las redes de seguridad (3.6) se usan |
| `aceptada` | sí o no | Ídem |

**H09 `caja_termina`**: al abrir la caja o salir de ella sin abrirla. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `caja` | id de caja | Qué caja |
| `abierta` | sí o no | Abandono (RD1: «más del 25 % de abandonos ahí») |
| `alineadas`, `total` | enteros | Dónde se deja |
| `alarmas` | 0 a 3 | RD2 |
| `ruedas_con_pista` | entero | Uso de pistas por caja (7.6.8: ≤ 50 %) |
| `botin` | `0`, `1-49`, `50-99`, `100-199`, `200_mas` (tramos según canon d.6) | Economía (RD8, RD10) |
| `marcha_baja` | sí o no | «Bajar una marcha» |
| `tiempo_s` | segundos, redondeados a 5 (tope 7200) | Sesión mediana; duración de una caja |

**H10 `distrito_termina`**: al retirar un pestillo. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `parada` | 0 a 15 o `banco` | Curva de avance |
| `pestillo_dorado` | sí o no | Dominio del distrito (2.10.1) |
| `blindada` | sí o no | Si abrió la caja blindada |
| `antiguedad` | tramos de H01 | Cuánto tarda la gente en terminar cada distrito |

**H11 `compra`**: al comprar en el mercado del Tuerto. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `cosmetico`, `precio` | id del catálogo; entero | RD10: economía sin sentido |
| `minutos_partida` | `0-30`, `31-60`, `61-90`, `91-180`, `mas_180` minutos de juego acumulados | Criterio «primera compra antes de 90 minutos» (3.14) |
| `monedas_tras` | `0-999`, `1000-2999`, `3000_mas` (tramos: una cifra exacta permitiría encadenar la sesión con la compra de la siguiente) | «Más de 3000 sin gastar» (RD10) |

**H12 `insignia`**: al clavarse una insignia. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `logro` | id de insignia | Calibrar la **rareza interna** del catálogo (3.15 #13). Nunca se muestra un porcentaje al jugador (3.10.1) |
| `antiguedad` | tramos de H01 | Cuándo llega cada insignia |

**H13 `ajuste_de_juego`**: al cambiar un ajuste que cambia reglas. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `clave` | `dificultad`, `ajuste_automatico`, `ofrecer_pista`, `porques`, `preguntar_seguridad`, `intercalado`, `limite_repaso`, `repaso_nuevas`, `contrarreloj` | Bajar a Aprendiz o apagar pistas son señales de dificultad |
| `valor` | el valor canónico (lista cerrada o entero) | Ídem |

Solo la columna P de 3.12. Ningún ajuste de la columna L (presentación) se envía.

**H14 `repaso`**: al empezar y al terminar el trabajito de la noche. Desde H2.

| Campo | Tipo | Por qué |
|---|---|---|
| `fase` | `empieza`, `termina` | RD5: el repaso se vive como deber |
| `llaves`, `ruedas`, `aciertos` | enteros | Carga del repaso y acierto |
| `tiempo_s` | segundos, redondeados a 5 (tope 3600) | Minutos reales frente a los 70 s por rueda de canon d.12 |

**H15 `taller`**: al cerrar un reto de código real en escritorio. Desde H2.

| Campo | Tipo | Por qué |
|---|---|---|
| `reto` | id (`J03`…, retos T13 y T14) | Qué reto |
| `compilaciones` | entero (tope 99) | «Lectura de errores: compilaciones hasta compilar» (2.10.2) |
| `errores` | lista de hasta 10 códigos `E0000` o nombres de *lint* de una lista cerrada | Qué fichas del Escribano aparecen al escribir |
| `pruebas_pasan`, `pruebas_total` | enteros | Transferencia (2.10.1) |
| `resultado` | `resuelto`, `dejado`, `limite_tiempo`, `limite_memoria`, `limite_salida` | Si los límites del taller (6.10.5) estorban |
| `tiempo_s` | segundos, redondeados a 5 (tope 7200) | Ídem |

**Nunca** el código, ni el texto de los mensajes de `rustc` (pueden contener nombres que tecleó la
persona), ni rutas de archivos, ni la versión de Rust del equipo.

**H16 `error`**: al mostrarse un error del sistema. Desde H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `error` | id `P28-n` | Detectar fallos G1 y G2 en el campo (por ejemplo, P28-5: el núcleo no pudo comprobar) |
| `pantalla` | id `Pnn` donde ocurrió | Ídem |

Sin trazas, sin mensajes internos, sin URL.

**H17 `arranque`**: al quedar lista la primera rueda del prólogo o la pantalla de la partida. Desde
H1.

| Campo | Tipo | Por qué |
|---|---|---|
| `primera_pantalla_ms` | milisegundos redondeados a 250 (tope 30 000) | Criterio A6 y riesgo R20 en dispositivos reales |

Sin memoria del dispositivo, número de núcleos ni datos del navegador: son huellas.

**Lo que nunca se envía.**

| Nunca se envía | Por qué |
|---|---|
| Alias, trato (femenino, masculino o neutro), silueta, pañuelo, título | Identifican o revelan el género |
| Nada de lo que se teclea: huecos, salidas predichas, programas de «escribir con red», código del taller, búsquedas del Cuaderno | Texto libre: puede contener cualquier cosa, también datos personales. De una respuesta tecleada solo viaja si encajó, si era una incorrecta conocida (con su malentendido) o si era desconocida |
| Mensajes de `rustc`, salidas de programas, rutas de archivos | Pueden contener nombres que escribió la persona o su nombre de usuario de Windows |
| La partida, su `id`, su semilla, su exportación | La partida es de la persona (principio 4) |
| Ajustes de presentación y de accesibilidad: tamaño del texto, fuente, espaciado, contraste, colores para daltonismo, lectura fácil, animaciones, foco, zonas, atajos, lector, láminas como tabla, subtítulos, audio mono, modo calma, volúmenes | Pueden revelar una discapacidad o un dato de salud, que la ley protege más (RGPD, art. 9; reglamento de la Ley 29733, art. III, definiciones 5 y 6). Su efecto lo estudias en tus sesiones de prueba, con el diario, que no sale de tu equipo (7.6.8) [usuario FP9] |
| La respuesta a «¿Has programado alguna vez?» (P03) | P03 promete que «solo sirve para recomendarte una dificultad» |
| Fecha y hora exactas | Basta con segundos desde el inicio de la sesión; el servidor solo guarda el **día** de llegada |
| IP, país, ciudad, navegador (*User-Agent*), idioma, zona horaria, resolución exacta, memoria o núcleos del dispositivo, página de origen, *cookies* | Son identificadores o huellas. El Worker no los lee ni los guarda («El Worker de datos», más abajo) |
| Identificadores persistentes de equipo, partida o instalación | Principio 6 |
| Que alguien dijo «Ahora no» o apagó la opción | Principio 2 |
| Respuestas de los cuestionarios de tus sesiones, tus notas, pre y post test | Se quedan en tu equipo; en el repositorio, solo los informes (7.6.8) [usuario FP9] |

**Cómo se cambia el catálogo.**

1. Cada cambio del catálogo sube `esquema` y pasa por una PR con la etiqueta `seguridad-revisada`
   («Banderas» y 6.11.4).
2. Si el cambio **amplía** lo que se envía (un hecho o un campo nuevo), sube también
   `consentimiento`: a quien compartía se le **pausa** el envío y se le vuelve a preguntar una vez,
   con lo que cambia en una línea («Ahora también se comparte: …»). Si el cambio **reduce** lo que
   se envía, no se pregunta.
3. La política de privacidad (P37) lleva el mismo número de versión que `consentimiento`.

**Volumen estimado.** Una sesión de 45 minutos da unos **80 hechos** (≈ 30 ruedas, 30
explicaciones, cajas, alarmas y algún otro), unos **20 KB** en **3 a 5 lotes** [estimación]. Con eso
se calculan las cuotas de «Cuotas y capacidad», más abajo.

#### Arquitectura de los datos de uso

**Vista general.**

```mermaid
flowchart LR
  subgraph EQ["Equipo de quien juega"]
    NU["Núcleo (WASM)<br/>despachar → eventos"] --> DI["Diario de sesión<br/>(local, completo)"]
    DI -->|"solo con consentimiento"| PR["Proyección a hechos<br/>(tipos de datos-uso)"]
    PR --> CO["Cola por partida<br/>(IndexedDB)"]
    CO --> EN["Copia de lo enviado<br/>(P38, 180 días)"]
  end
  CO -->|"POST mismo origen<br/>/datos/v1/lotes"| W["Worker revientacajas-datos<br/>(Rust, ruta /datos/*)"]
  W -->|"valida con datos-uso"| D1[("D1 revientacajas-datos<br/>jurisdicción UE")]
  CR["Cron diario"] --> D1
  TU["Tú: cargo xtask datos informe<br/>(solo lectura)"] --> D1
  G["Worker revientacajas<br/>(solo archivos estáticos)"] -.->|"sin cambios"| EQ
```

**El destino: una ruta del mismo origen en un Worker aparte.**

Decisión [propuesta]: un Worker nuevo, `revientacajas-datos`, en la **ruta**
`revientacajas.joseardiles.online/datos/*`. El Worker del juego sigue siendo «archivos estáticos,
sin código de Worker» (6.11.1).

Cloudflare permite que un Worker en una ruta con ruta de acceso se ejecute **antes** que el Worker
del dominio propio, que actúa como origen [verificado en la documentación de Custom Domains].

| Opción | A favor | En contra |
|---|---|---|
| **Worker aparte en la ruta `/datos/*`** (elegida) | El juego no lleva código de servidor y su despliegue no cambia. Si el Worker de datos falla o agota su cuota, el juego no se entera. La base D1 solo está enlazada a este Worker (mínimo privilegio). Se despliega y se revisa aparte | Un segundo Worker y un segundo flujo de despliegue |
| El mismo Worker con `run_worker_first: ["/datos/*"]` | Un solo despliegue | El Worker del juego pasa a tener código; un error en él toca el despliegue del juego; al superar la cuota gratuita, esas rutas devuelven 429 [verificado en la documentación de archivos estáticos] |
| Un Worker en `*.workers.dev` o en otro subdominio | Separado del todo | Otro origen: hay que abrir `connect-src` en la CSP y añadir CORS; rompe la promesa de 6.11.1 |

**Ruta en modo «falla cerrada».** El modo de fallo de una ruta (en el panel, *Request limit failure
mode*) solo cuenta **al agotar el límite diario** del plan gratuito, 100 000 peticiones de Workers: en
modo abierto, la petición seguiría al origen, que aquí es la web y devolvería `index.html`. **No protege
de un Worker que falla.** Para eso está el cliente, que solo da un lote por recibido si la respuesta es
el JSON esperado («El cliente», más abajo). La ruta que crea `wrangler deploy` ya viene en modo cerrado
(«Fail closed») [verificado en S12]. Que un despliegue nuevo lo conserve está [sin verificar: solo hubo
uno]: por eso se comprueba en el panel (*Workers Routes* de la zona) después de cada despliegue. No se
puede poner en `wrangler.jsonc`.

**La ruta `/datos/` queda reservada:** ninguna pantalla puede usarla (canon b.8). El *service
worker* la ignora.

**Cómo encaja con el cambio de dominio [usuario U05].** El cambio (6.11.5) sirve la `v0.1.0` el día
de publicar con una **ruta** `revientacajas.joseardiles.online/*` y, de 7 a 14 días después, la pasa
a **dominio propio**. La ruta de datos funciona en las dos fases: entre dos rutas que coinciden gana
la más concreta (`/datos/*` frente a `/*`) [verificado en la documentación de rutas], y una ruta se
ejecuta antes que un dominio propio [verificado]. La ruta necesita un registro DNS con *proxy*, que
el nombre ya tiene [verificado]. Como va en su propio `wrangler.jsonc`, el Worker de datos se puede
desplegar y probar con `curl` **unos días antes** de publicar (mientras el nombre sigue sirviendo el
juego de terminal, nadie llama a `/datos/`), y la limpieza de la fase 4 de 6.11.5 no debe tocar esa
ruta. Tu sesión de H1 se juega en tu equipo, en local (otro origen) [usuario FP14]: ver «Banderas».

**D1 o Analytics Engine.** Límites del plan gratuito [verificado en la documentación de Cloudflare,
consultada el 16-12-2026]:

| | D1 | Workers Analytics Engine |
|---|---|---|
| ¿En el plan gratuito? | Sí | Sí (y hoy «no se factura») |
| Escrituras | 100 000 filas escritas al día (los índices cuentan como escrituras extra) | 100 000 puntos de datos al día; 250 por invocación |
| Lecturas | 5 millones de filas leídas al día (filas recorridas, no devueltas) | 10 000 consultas al día |
| Almacenamiento | 500 MB por base, 5 GB por cuenta, 10 bases | Sin cifra en la página consultada |
| Retención | La que tú decidas | **3 meses**, fija (más, solo pidiéndolo) |
| Borrar filas concretas | Sí (`DELETE`) | **No** |
| Al superar la cuota | D1 devuelve errores hasta las 00:00 UTC | [sin verificar] |
| Consultas | SQL de SQLite, con funciones JSON | Un subconjunto de SQL por una API con *token* |
| Exactitud | Exacta | Muestreo adaptativo a gran volumen |
| Por invocación | 50 consultas; 100 parámetros por consulta | 20 *blobs*, 20 números y 1 índice por punto |
| Copias | *Time Travel* de 7 días | No aplica |

Decisión [propuesta]: **D1**. Tres razones, en orden:

1. **«Borrar lo enviado» solo es posible con D1.** Analytics Engine no borra filas: no se podría
   atender un derecho de supresión («Derechos y cómo se ejercen», más abajo).
2. **Muestras pequeñas.** Con decenas de sesiones al día, el muestreo no compensa; hacen falta
   recuentos exactos por reto.
3. **Retención propia** (180 días y totales después) y **exportación local** con `wrangler d1
   export` para analizar sin gastar cuota.

Analytics Engine queda como **plan B** si algún día el volumen pasa de lo que cabe en D1 («Cuotas y
capacidad»); solo para los hechos agregables, y diciendo en la política que esos no se pueden borrar
uno a uno.

**Esquema de la base** [propuesta]:

```sql
-- servicios/datos/migraciones/0001_inicio.sql
CREATE TABLE sesion (
  id             TEXT    PRIMARY KEY,  -- número de sesión (32 cifras hexadecimales)
  dia            TEXT    NOT NULL,     -- día UTC en que llegó su primer lote (AAAA-MM-DD)
  esquema        INTEGER NOT NULL,
  consentimiento INTEGER NOT NULL,     -- versión del texto aceptado
  plataforma     TEXT    NOT NULL,     -- web | escritorio
  juego          TEXT    NOT NULL,
  contenido      TEXT    NOT NULL,
  inicio         TEXT,                 -- JSON del hecho «inicio»
  lotes          INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;                       -- sin esto, D1 cuenta 2 filas escritas por sesión, y no 1 [medido en S12]

CREATE TABLE hecho (
  dia    TEXT    NOT NULL,             -- el de su sesión: el borrado por fecha recorre solo lo viejo
  sesion TEXT    NOT NULL,
  n      INTEGER NOT NULL,
  t      INTEGER NOT NULL,
  tipo   TEXT    NOT NULL,
  reto   TEXT,                         -- solo en «rueda»: acelera las consultas por reto
  datos  TEXT    NOT NULL,             -- el resto del hecho, en JSON ya validado
  PRIMARY KEY (dia, sesion, n)
) WITHOUT ROWID;
```

- **Sin columnas** para IP, país, navegador ni hora del reloj: no hay dónde guardarlos.
- **Sin índices extra** al empezar: cada índice cuesta una escritura más por fila [verificado]. La
  clave primaria empieza por `dia`, así el borrado de lo antiguo no recorre toda la tabla. El `dia`
  de `hecho` es una copia del de su sesión: no añade nada que permita unir sesiones.
- **Toda consulta sobre `hecho` filtra por `dia`** (el prefijo de la clave). D1 cuenta las filas
  **recorridas**, no las devueltas [verificado en la página de precios de D1], y una consulta por
  `sesion` o por reto sin `dia` recorre la tabla entera: con 50 sesiones al día durante 180 días son
  ≈ 720 000 filas, y las 12 consultas del informe semanal leerían ≈ 8,6 millones, por encima de los
  5 millones diarios de la cuenta [cálculo]. Al superarlos, D1 no acepta más consultas hasta las
  00:00 UTC y se pierden los lotes de ese día [verificado]. Por eso: el informe semanal usa
  `WHERE dia >= ?` (≈ 30 000 filas por consulta [cálculo]); el borrado busca primero el `dia` de
  cada sesión («El Worker de datos», más abajo); y el informe de hito se hace sobre la exportación
  local, a una hora sin juego, porque una exportación en curso bloquea las demás peticiones a la
  base [verificado en la documentación de importar y exportar de D1].
- **La tabla `sesion` sí se recorre entera** en el borrado diario, porque su clave es `id` y no `dia`:
  con 50 sesiones al día son ≈ 9000 filas leídas por día. Es poco; si creciera, un índice por `dia`
  costaría una escritura más por sesión [S12].
- **Reintentos sin duplicados:** `INSERT OR IGNORE` sobre la clave `(dia, sesion, n)`.
- **Inserciones en bloque:** el día y la sesión van una vez por sentencia, y `n`, `t` y `tipo`, escritos
  en ella (sus tipos solo admiten cifras o un nombre de una lista cerrada): quedan 2 parámetros por
  hecho y **49 hechos por sentencia**, con el máximo de 100 parámetros. Un lote de 100 hechos son 3
  sentencias de hechos (99 filas: el `inicio` va en la sesión) y 6 en total, en **2 llamadas** a D1,
  lejos de las 50 por invocación del plan gratuito [medido en S12].
- **Consultas sobre `datos`** con `json_extract` o `->>` [verificado: D1 admite las funciones JSON
  de SQLite]; si una consulta se repite mucho, una columna generada con índice.
- **H2:** tabla `total_mensual` (mes, reto, revisión, tipo, nivel, recuentos por resultado, por
  pista, por elección, tramos de tiempo), sin número de sesión, que calcula el Cron.

**El Worker de datos.**

Lenguaje [propuesta]: **Rust**, con el *crate* `worker` (`workers-rs`) y `worker-build`, que
Cloudflare documenta y que tiene enlace a D1 [verificado en la documentación de Rust para Workers].
Motivo: valida con **los mismos tipos** del *crate* `datos-uso` que usa el cliente y mantiene el
proyecto en Rust, como el resto de las reglas. **S12 lo confirmó** y se queda en Rust. El plan B, un
Worker en TypeScript con un validador generado desde el esquema JSON de `datos-uso` (`schemars`, que
el proyecto ya usa para el contenido), no hace falta.

```jsonc
// deploy/cloudflare/datos/wrangler.jsonc [propuesta]
{
  "name": "revientacajas-datos",
  // main y migrations_dir son relativos a este archivo; build.cwd, a la carpeta desde la que se ejecuta wrangler
  "main": "../../../servicios/datos/build/index.js",
  "compatibility_date": "2027-01-15",
  "build": { "command": "node compilar.mjs",        // llama a worker-build 0.9.0 sin descargar nada
             "cwd": "../../../servicios/datos" },   // wrangler se ejecuta desde deploy/cloudflare/datos [verificado en S12]
  "workers_dev": false,                             // nunca en *.workers.dev: otro origen
  "routes": [{ "pattern": "revientacajas.joseardiles.online/datos/*", "zone_name": "joseardiles.online" }],
  "d1_databases": [{ "binding": "DATOS", "database_name": "revientacajas-datos",
                     "database_id": "<id>", "migrations_dir": "../../../servicios/datos/migraciones" }],
  "triggers": { "crons": ["17 3 * * *"] },          // retención diaria a las 03:17 UTC
  "observability": { "enabled": false, "logs": { "invocation_logs": false } },
  "vars": { "RECOGIDA": "abierta" }                 // «cerrada» = interruptor general
}
```

**Compilar el Worker** [verificado en S12]. `worker-build` 0.9 deja `build/index.js` y, si no se le dan,
**descarga** `wasm-bindgen`, `esbuild` y `wasm-opt` al compilar. Por eso la orden es
`servicios/datos/compilar.mjs`, que le pasa las versiones fijadas y no usa `wasm-opt`. Con el perfil
`wasm` del *workspace*, el WASM pesa 538 KB, un 27 % menos que con `--release` (739 KB).

| Ruta | Qué hace | Respuestas |
|---|---|---|
| `POST /datos/v1/lotes` | Valida el lote, crea la sesión si no existe, comprueba los límites, inserta los hechos en una sola transacción | `202 {"recibidos": n}`; `400 {"error": "esquema"}` (el cliente lo descarta: es un fallo del juego); `400 {"error": "limite"}` (sesión de más de 300 lotes; el cliente lo descarta igual); `403 {"error": "origen"}` (otro `Origin`); `411` (sin `Content-Length`); `413` (> 48 KiB); `415` (no es `application/json`); `410 {"recogida": "cerrada"}`; `503 {"error": "cupo"}` con `Retry-After` si D1 devuelve el error de cuota, que se reconoce por su texto (`exceeded`, `limit`, `quota`) [sin verificar: en local no se puede provocar]; `503 {"error": "base"}` con `Retry-After: 60` en cualquier otro error de D1 [S12] |
| `POST /datos/v1/borrar` | Recibe **hasta 100** números de sesión (el cliente manda varias peticiones si tiene más) y borra sus hechos y su fila de sesión en dos pasos: `SELECT id, dia FROM sesion WHERE id IN (…)`, que solo lee esas filas, y un `batch` con un `DELETE FROM hecho WHERE dia = ? AND sesion = ?` por sesión y el `DELETE FROM sesion` (un `batch` cuenta como una sola consulta y admite 100 parámetros por sentencia [verificado en los límites de D1]) | `200 {"borradas": n}` |
| Cualquier otra | Nada | `404` o `405` |

**Reglas del Worker:**

1. **No lee** `CF-Connecting-IP`, `User-Agent`, `Accept-Language`, `Referer`, *cookies* ni el
   objeto `cf` (país, ciudad, red). Solo `Content-Type`, `Content-Length` y `Origin`. Lo comprueba
   una prueba y la revisión de la PR. `workers-rs` toca la propiedad `cf` al convertir la petición, pero
   ninguno de sus campos: la prueba exige que no se lea ninguno [verificado en S12].
2. **Sin registros propios**: registros de invocación apagados (`invocation_logs = false`) y sin
   `console_log!` de peticiones. Los registros de invocación de Cloudflare incluyen las cabeceras y
   pueden conservar la IP en `cf-connecting-ip` [verificado en la documentación de Workers Logs].
   `enabled = false` los apaga del todo: ningún evento tras más de 60 peticiones [verificado en S12]. El
   código que genera `worker-build` escribe dos líneas en la consola si el Worker entra en pánico; que
   con los registros apagados no se guarden está [sin verificar].
3. **No ejecuta ni compila nada** de lo que recibe: solo JSON con tipos cerrados.
4. **Sin CORS**: no responde a peticiones de otros orígenes del navegador; un `Origin` distinto del
   juego se rechaza (el escritorio no manda `Origin`, «El escritorio», más abajo).
5. **Límites por sesión** [propuesta]: hasta 300 lotes y `n` hasta 10 000; un lote fuera de límite
   se rechaza con `400`.
6. **Interruptor general, que falla cerrado:** con `RECOGIDA = "cerrada"` responde `410` a todo envío
   (borrar sigue funcionando); también sin la variable o con cualquier valor que no sea `abierta`
   [verificado en S12]. Se cambia con un despliegue aprobado por ti, en minutos.
7. **Cron diario:** borra los hechos y las sesiones con `dia` de hace más de 180 días. Desde H2, el
   día 1 de cada mes suma el mes anterior en `total_mensual` antes de que caduque.
8. **Cabeceras de respuesta:** `Cache-Control: no-store`, `Content-Type: application/json`,
   `X-Content-Type-Options: nosniff`.
9. **Tope diario de la cuenta** [propuesta]: como mucho **20 000 filas y 500 sesiones nuevas al
   día**, con un contador por día en una tabla `cupo` de D1 (una escritura más por lote); por encima,
   `503 {"error": "cupo"}`. Y si la base pasa de 400 MB (lo dice el `meta.size_after` de cada
   respuesta de D1, que `workers-rs` entrega [verificado en S12]), `503` a todo lote nuevo. Así un
   envío masivo de basura no gasta la cuota de escritura del día ni llena los 500 MB en semanas.

**Tipos compartidos: el *crate* `datos-uso`.** Un *crate* nuevo y puro, `crates/datos-uso` (sin
entrada ni salida, como `nucleo`), es la **única fuente** de la forma de los datos [propuesta]:

```rust
// crates/datos-uso/src/lib.rs (esquema) [propuesta]
pub const ESQUEMA: u16 = 1;
pub const CONSENTIMIENTO: u16 = 1;

/// Un lote. Ningún campo es texto libre: los ids son tipos propios que solo
/// admiten su forma (R05.1, J05m, mover-borra-datos...).
#[derive(Serialize, Deserialize, Tsify)]
pub struct Lote {
    pub esquema: u16,
    pub consentimiento: u16,
    pub sesion: NumeroSesion,          // 128 bits al azar
    pub lote: u16,
    pub plataforma: Plataforma,        // Web | Escritorio
    pub juego: VersionJuego,
    pub contenido: VersionContenido,
    pub hechos: Vec<HechoEnSesion>,    // de 1 a 100
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Hecho {
    Inicio(Inicio),
    PlanDelJefe(PlanDelJefe),
    CajaEmpieza(CajaEmpieza),
    Rueda(Rueda),
    Explicacion(Explicacion),
    Lamina(LaminaVista),
    Alarma(Alarma),
    Ayuda(Ayuda),
    CajaTermina(CajaTermina),
    DistritoTermina(DistritoTermina),
    Compra(Compra),
    Insignia(InsigniaConseguida),
    AjusteDeJuego(AjusteDeJuego),
    Repaso(Repaso),                    // H2
    Taller(Taller),                    // H2, solo escritorio
    Error(ErrorSistema),
    Arranque(Arranque),
}

impl Lote {
    /// Rechaza campos desconocidos, ids mal formados, números fuera de rango,
    /// más de 100 hechos o un tamaño de más de 48 KiB.
    pub fn validar(&self) -> Result<(), ErrorLote>;
}
```

| Pieza | Quién la usa |
|---|---|
| Los tipos, con TypeScript generado por `tsify` como el resto de la frontera (6.5.2) | El cliente (no puede construir un hecho con un campo que no existe: `svelte-check` falla) |
| `Lote::validar` | El Worker (siempre) y el escritorio antes de enviar |
| Las métricas (p, distractores, tiempos, discriminación aproximada) | `cargo xtask datos informe` y `cargo xtask diario analizar`: la misma cuenta para las dos fuentes (2.10.3) |

**La proyección** (diario de sesión → hechos) vive en el cliente, en
`app/src/lib/datos-uso/proyeccion.ts`, porque el diario ya es de la interfaz (AP08) y así el WASM
del núcleo no crece (presupuesto de 200 KB, 6.12.1) [propuesta; si S1 mide margen, puede pasar a
Rust]. Los ids que usa salen siempre del catálogo cargado, nunca de lo que teclea la persona.

**La garantía «sin texto libre»** se prueba de tres formas:

1. **Tipos:** ningún campo de `Hecho` es un `String` sin forma; cada id tiene su expresión regular
   (6.6.2) y una longitud máxima.
2. **Prueba de propiedades** (`proptest`) en `datos-uso`: 10 000 lotes válidos al azar se
   serializan y ninguna cadena queda fuera de su forma; uno con un campo inventado se rechaza.
3. **Prueba de extremo a extremo** (A17): con un alias y unas respuestas tecleadas que contienen una
   marca única **con mayúsculas y un espacio** (`ZZ marca única`), se juega el recorrido con la opción
   encendida y la marca no aparece en ningún cuerpo enviado. Una marca como `zz-marca-unica` no sirve:
   tiene forma de id de malentendido y pasaría la validación en ese campo [verificado en S12]. Lo mismo
   haría cualquier palabra en minúsculas, así que lo que protege ese campo es que su valor sale del
   catálogo cargado; `datos-uso` no lleva la lista cerrada de malentendidos («Cómo ha quedado al programarlos»).

**El cliente: cola, lotes y envío.**

| Aspecto | Diseño [propuesta] |
|---|---|
| Dónde | `app/src/lib/datos-uso/` (proyección, cola, envío, P38), importado **solo** si la bandera está encendida y la partida comparte. ≤ 8 KB brotli, fuera de la primera pantalla |
| Cola | IndexedDB, `datos-uso/cola/<partida>`. Tope: 2000 hechos o 14 días; lo más viejo se descarta |
| Cuándo se envía | Al terminar cada caja (P14) y cada distrito; cada 5 minutos si hay 20 hechos o más; al ocultar la pestaña (`visibilitychange`) con `fetch(…, { keepalive: true })`; y al abrir el juego si quedó algo pendiente |
| Ritmo | Como mucho un lote por minuto, salvo al ocultar la pestaña. Siempre en segundo plano: el juego nunca espera la respuesta, que tarda ≈ 380 ms desde Río, casi todo por la distancia a D1 en la UE (el Worker gasta 3,8 ms de CPU) [medido en S12] |
| Tamaño | ≤ 100 hechos y ≤ 48 KiB por lote; se parte por bytes, no solo por número de hechos (el envío con `keepalive` admite 64 KiB en vuelo [sin verificar en esta revisión]) |
| Reintentos | Tras 1, 5 y 30 minutos; después, en la sesión siguiente. Con `410` se para, se borra la cola, Tus datos dice que la recogida está cerrada y la partida lo anota (vuelve a intentarlo una vez con la siguiente versión del juego); es la única forma de saberlo, porque antes de consentir no se consulta al servidor (4.11.8). Con `400` (también el de `limite`) se descarta ese lote y P38 lo dice |
| Destino | Lo decide la web **al cargar**, según el origen: en `https://revientacajas.joseardiles.online`, `/datos/v1/lotes`; en cualquier otro (URL de versión de `workers.dev`, `localhost`), el destino **simulado** («Banderas», más abajo). El escritorio usa la dirección fija de su *backend* |
| Recibo | Un lote solo sale de la cola con `202` y el JSON `{"recibidos": n}` correcto: un `200` con HTML (la web por error) no cuenta |
| Copia de lo enviado | Cada lote recibido se copia tal cual en `datos-uso/enviados/<partida>` (180 días) para P38 |
| Sin conexión | La cola espera; nunca bloquea el juego ni enseña errores (solo el estado de P38) |
| *Service worker* | No intercepta `/datos/`: solo atiende su lista blanca (6.11.1), que no nombra esa ruta |

**Protección contra abuso con el plan Free.** Nadie puede impedir del todo que alguien envíe lotes
inventados a una dirección pública. El diseño busca que **no rompa nada** y que **no engañe** al
análisis:

| Medida | Qué cubre | Estado |
|---|---|---|
| Tipos cerrados, ids con forma, números con tope, ≤ 48 KiB | Basura y lotes enormes | [propuesta] |
| Sin CORS y `Origin` del juego | Que otra web use el navegador de sus visitantes para enviar | [propuesta] |
| Límites por sesión (300 lotes, `n` ≤ 10 000) | Una sesión que no para | [propuesta] |
| **Una regla de limitación de tasa del WAF**: más de 20 peticiones a `/datos/` en 10 s desde una misma IP, bloqueo 10 s | Ráfagas. El plan Free trae **1 regla**, contando por IP, con periodo y bloqueo de 10 s [verificado en la documentación del WAF]. La IP la usa Cloudflare, nunca el Worker. 20 deja margen para un aula detrás de una sola IP | [propuesta] |
| Análisis robusto: medianas, n mínimo, descartar sesiones imposibles (tiempos < 1 s en N3, cientos de ruedas por minuto) y contrastar con tu ronda 0 y tus sesiones | Envenenar la calibración (R58) | [propuesta] |
| Interruptor general (`410`) | Un ataque sostenido | [propuesta] |
| No se usa el enlace de límites de tasa de Workers | Es aproximado por ubicación y su disponibilidad en el plan Free no consta [sin verificar] | Descartado |
| Sin Turnstile ni retos al navegador | Añadirían un tercero y *cookies* | Descartado |

**CSP y cabeceras.**

- **`connect-src 'self'` no cambia**: `/datos/` es del mismo origen. La promesa de 6.11.1 se
  mantiene en su forma técnica: **el juego no puede hablar con ningún otro origen**.
- **`_headers` del juego no cambia.** Las respuestas de `/datos/` las pone el Worker de datos.
- **Comprobación de Playwright** (criterio S7 y A12): con la opción apagada, **cero** peticiones a
  `/datos/` y cero a otros orígenes; con la opción encendida, solo `POST /datos/v1/lotes` (y
  `/borrar` al borrar).
- **En el panel de Cloudflare:** Web Analytics, *Browser Insights* y Zaraz **apagados** para el dominio
  (inyectarían un *script* que la CSP bloquearía y serían analítica de terceros). **No vienen apagados:**
  Web Analytics estaba encendido con instalación automática y se apagó en `joseardiles.online`; Zaraz no
  tenía ninguna herramienta [verificado en S12]. Se vuelve a mirar antes del día del cambio (fase 3 de
  6.11.5). Además, **Bot Fight
  Mode apagado** en la zona y Email Address Obfuscation y Rocket Loader apagados para el nombre del
  juego: las dos primeras meten *scripts* en el HTML y la primera, la *cookie* `cf_clearance`
  [verificado en la documentación de Cloudflare]. FP14 anota su estado y la fase 3 de 6.11.5 los
  deja así; el Playwright de humo los vigila desde el ensayo de la fase 2.

**El escritorio (Tauri).**

- **La misma pregunta, el mismo ajuste, P37 y P38.** La cola y la copia de lo enviado viven en el
  IndexedDB de WebView2, como en la web.
- **El envío lo hace el *backend* en Rust** [propuesta]: un comando `datos_uso_enviar(lote)` que
  valida con `datos-uso` y hace el `POST` a una dirección **fija en el código** (no la elige la
  interfaz). Así la CSP de la ventana **no** añade ningún origen (sigue `'self'` más `ipc:` y
  `http://ipc.localhost`, 6.11.3) y el Worker no necesita CORS. El cliente HTTP sería el que ya trae
  el actualizador de Tauri [sin verificar: que se pueda reutilizar sin añadir peso; lo mide ES07].
- **El taller nunca envía código:** su hecho (H15) solo admite contadores, códigos `E0000` y nombres
  de *lint* de una lista cerrada. ES07 añade una prueba: un programa con una marca única en un
  comentario y en un nombre de variable, compilado con errores; la marca no aparece en el lote.
- **Capacidades:** el comando nuevo entra en `escritorio/capabilities/predeterminada.json`, así que
  la PR necesita la etiqueta `seguridad-revisada` (6.11.4).
- **Sin conexión**, el escritorio juega igual; la cola espera.

**Banderas: *forks*, pruebas y entornos.**

| Pieza | Por defecto | Quién la enciende |
|---|---|---|
| Variable de compilación `PUBLIC_DATOS_USO` (SvelteKit) | **Vacía**: ni la pregunta, ni el ajuste, ni P38, ni el código de envío entran en la compilación | `si`: `web.yml` (desde que WE06 está desplegado y la `v0.1.0` sale con la opción, 7.4.4) y `web-vista-previa.yml` en las candidatas, con tu aprobación. `pruebas`: solo la prueba de A17 en la CI |
| Destino de los envíos | **No se compila**: lo decide la web al cargar, según el origen. En `https://revientacajas.joseardiles.online`, `/datos/v1/lotes`; en cualquier otro origen, incluido `*.workers.dev`, el destino **simulado** | Con `pruebas`, también `http://localhost` envía de verdad, contra el Worker local de A17 |
| *Feature* de Cargo `datos-uso` en `escritorio` | **Apagada**: no existe el comando de envío | Solo `escritorio.yml` (publicación) |
| CI, Playwright, `/dev/galeria`, `cargo xtask web` en local | Apagadas | Una prueba concreta de A17 compila con `pruebas` y envía a un Worker local (`wrangler dev` con D1 local) |

- **Una sola compilación para la candidata y para producción.** Como el destino se decide al
  cargar, la `candidata` de tu sesión de H1 en tu equipo [usuario FP14] es byte a byte el
  artefacto que se publica: en local (y en una URL de versión, si una prueba técnica la sube) los
  lotes no salen del equipo y en el dominio principal sí. Antes del cambio, el Worker del juego no
  tiene dirección pública (`workers_dev: false`) y, fuera del dominio principal, no envía nada
  aunque lleve la bandera. El envío real
  se comprueba con A17, contra el Worker local, y con el humo de producción del día de publicar (paso
  3.3 de 6.11.5 y recorrido E2E-24), que termina con «Borrar lo enviado».
- **Comprobación en la CI:** la compilación por defecto no contiene la cadena `/datos/v1/` (XT07).
  Se busca `/datos/v1/` y no `/datos/` porque la ruta de P38 (`/ajustes/datos/enviados`) contiene
  `/datos/` y daría un falso positivo. Un *fork* que compile el juego tal cual **no** envía nada.
- **`CONTRIBUIR.md`** lo explica: quien publique un *fork* y encienda la bandera debe usar **su**
  Worker y **su** política, porque pasa a ser responsable de esos datos.
- **Una sola base remota:** `revientacajas-datos` (producción). Las pruebas automáticas usan D1 en
  local (`wrangler dev`) y S12, una base de usar y tirar que se borra al terminar.
- **Tus sesiones de prueba no envían nada** [propuesta]. La de H1 juega la `candidata` en tu equipo,
  en local [usuario FP14], que es otro origen: enviar desde allí
  obligaría a abrir la CSP y a poner CORS en una compilación. En su lugar, fuera del dominio
  principal la web usa el destino simulado: la compilación lleva la pregunta, el ajuste y P38, pero
  los lotes no salen del equipo y P38 los enseña marcados «Prueba: no se ha enviado». Así se prueba
  lo que importa en la sesión (si se entiende la pregunta, A18) sin mezclar tus datos con los
  públicos y sin tocar la CSP.

**Lo que no cambia.**

- **La web sigue sin compilar código de nadie.** El Worker de datos solo recibe JSON con tipos
  cerrados; no compila ni ejecuta nada de lo que recibe (6.10.8).
- La VM de Oracle no interviene: ni recibe datos ni los guarda.
- La partida, su formato y su exportación no cambian (no sube `VERSION_PARTIDA`).

**Cuotas y capacidad** [cálculo]:

| Recurso gratuito | Por sesión (≈ 80 hechos) | Sesiones con datos al día que caben |
|---|---|---|
| Peticiones a Workers: 100 000 al día | 3 a 5 lotes | ≈ 20 000-33 000 |
| Filas escritas en D1: 100 000 al día | ≈ 90 (80 hechos, la sesión, la cuenta de lotes y el contador `cupo`) | **≈ 1 100** (el tope diario del Worker lo deja en 500 sesiones o 20 000 filas) |
| Almacenamiento: 500 MB por base, con 180 días | ≈ 28 KB (≈ 340 B por fila en Cloudflare, contando la base vacía, y 329 en D1 local: el JSON de `datos`, 208 B de media, más `dia`, `sesion` de 32 caracteres, `n`, `t`, `tipo`, `reto` y lo que ocupa SQLite) [medido en S12] | **≈ 100 sostenidas** |
| Filas leídas: 5 millones al día | El informe semanal con `WHERE dia >= ?`: ≈ 30 000 filas por consulta, ≈ 360 000 las 12; un borrado de 100 sesiones, ≈ 8 500 (solo sus filas) | Sobra **si toda consulta filtra por `dia`**; sin ese filtro, el informe semanal solo ya pasaría de 8 millones (esquema de la base) |
| CPU: 10 ms por invocación | 3,8 ms de mediana para lotes de 40 a 100 hechos [medido en S12]. El arranque en frío se pasa: 19,6 ms una vez, y Cloudflare no cortó la petición. Se vigilan la mediana y el p99 sin el arranque, y los errores `1102` (límite de CPU) en las métricas | No limita |

**Lo que limita es el almacenamiento**: por encima de unas **100 sesiones con datos al día
sostenidas**, los 180 días no caben en 500 MB. Demanda esperada en 2027: **5 a 50 sesiones con datos
al día** [estimación; la proporción de gente que acepta una analítica opcional varía mucho: sin
verificar]. Margen: de 2 a 20 veces. Se puede ganar espacio con claves cortas en el JSON de `datos`
(`r` en lugar de `resultado`) o con columnas tipadas para los campos de `rueda` [propuesta]; con las
filas reales de S12 no hace falta todavía. Qué hacer si se acerca, en orden: acortar la retención a 90
días; muestrear (solo una de cada dos sesiones envía `rueda` y `explicacion`); repartir por
semestres en varias bases (10 bases y 5 GB por cuenta); y solo si tú lo decides, el plan de pago
(«Coste», más abajo).

#### Cómo ha quedado al programarlos [propuesta, 22-12-2026]

Todo lo de arriba está programado y probado de punta a punta: la interfaz de verdad, en Chromium, contra
el Worker de verdad con D1 en local. Falta desplegarlo y las pantallas (la pregunta, P37 y P38); lo que
hacen por dentro está en `DatosDeUso` (`app/src/lib/datos-uso/compartir.ts`). Donde el código se aparta de
este apartado, o lo que decía no se podía hacer tal cual, ha quedado así:

| Tema | Cómo ha quedado |
|---|---|
| Hechos con caja (H03, H04, H07 y H09) | `caja` y `aspecto` son opcionales: el repaso, el golpe del día y la mesa de trabajo no ocurren en ninguna caja |
| H03 `caja_empieza` | Sale también al retomar en otra sesión una caja a medias: sin él, sus ruedas no se sabría de dónde vienen |
| H05 y H06 | Llevan el guion (`G05-mover-string`), que ya dice de qué lámina es. No va `L05` |
| H14 `repaso` | `termina` solo si se acaba; dejarlo a medias no es terminarlo |
| `eleccion` | También en T06 y T11 cuando se elige de una lista |
| Malentendidos | No hay lista cerrada en `datos-uso`: cambiaría con cada reto nuevo, y habría que desplegar el Worker a la vez que el contenido. Se comprueban la forma y que el valor salga del catálogo cargado |
| Tiempos y tanteo | Los mide el núcleo y llegan en `Resultado.medida`: la interfaz no calcula nada |
| Consultas | Siete, por días, en vez de las doce de «Cómo se consultan los datos»: sacan los hechos sin el número de sesión, y las cuentas las hace `datos_uso::metricas` en Rust, igual que con el diario. Así no hay dos versiones de cada métrica, una en SQL y otra en Rust |
| Exportación | Un archivo JSONL por consulta y sin el número de sesión, en vez de `wrangler d1 export`: aquel lo escribía en el disco antes de poder quitarlo |
| Sesión de `wrangler` | `cargo xtask datos` la abre y la cierra. **No hay permiso de solo lectura para D1**: el más corto es `d1:write` |
| Totales mensuales (WE07) | Los suma el Worker cada noche antes de borrar, en una tabla larga, `total_mensual`: por reto y revisión, una fila por cada `clase` y `valor`, con su `cuenta` |
| Lote rechazado en el escritorio | El comando contesta `400`, como el Worker: la cola lo trata igual en los dos sitios |
| Bandera | `PUBLIC_DATOS_USO` se lee al compilar con `define` de Vite. Sin ella el módulo ni se genera; lo comprueba `cargo xtask presupuesto`, que con la bandera exige lo contrario |
| Diario de sesión | El de la sesión en curso está siempre en memoria y se puede exportar. **Guardarlo de una sesión a otra viene apagado** y se enciende por partida (`datos.diario`): lleva lo que se teclea |

#### Privacidad y ley

> Este apartado no es asesoramiento jurídico. Resume lo que dicen las normas consultadas y marca lo
> que debe confirmar un especialista o la autoridad peruana (tarea FP15, 7.3).

**La postura del plan.**

1. **El diseño reduce lo que se puede saber de cada persona, pero lo guardado es seudónimo, no
   anónimo**: sin IP guardada, sin identificadores persistentes, sin texto libre, con tramos en
   lugar de cifras finas; aun así, cada fila lleva un número de sesión y, con pocos jugadores, el
   contenido de dos sesiones podría permitir unirlas. Según el RGPD, la información
   anónima queda fuera de su ámbito, también para fines estadísticos; pero los datos seudonimizados
   que se pueden atribuir a una persona con información adicional **sí** son datos personales, y la
   identificabilidad se mide con «todos los medios razonablemente probables» (considerando 26)
   [verificado]. La Ley 29733 define los datos personales con el mismo criterio de medios razonables
   (reglamento, art. III, definición 4) y llama **disociación** al procedimiento reversible y
   **anonimización** al irreversible (ley, art. 2; reglamento, art. 41) [verificado en el texto del
   reglamento y en copias de la ley].
2. **Por eso se trata todo como datos personales**: el número de sesión que guarda el equipo
   permite a la persona (no al proyecto) volver a unir sus hechos, el contenido podría permitir
   enlazar sesiones, y los datos viajan por internet con la IP, que Cloudflare ve aunque el Worker no
   la lea. Tratarlos como datos personales no cuesta casi nada más (consentimiento, política y
   derechos ya están en el diseño), evita depender de una interpretación y es coherente con lo que
   se promete en pantalla, donde nunca se dice «anónimos»: un consentimiento dado sobre unos «datos
   anónimos» que no lo son no sería plenamente informado (RGPD, considerando 26 y art. 4.11).

**Base legal.**

| Norma | Base | Notas |
|---|---|---|
| RGPD (público de España y del resto de la UE) | Consentimiento (art. 6.1.a) | Libre, específico, informado e inequívoco; retirarlo es tan sencillo como darlo (principio 7). Se aplica porque el juego se ofrece en español a España (art. 3.2), y eso trae dos obligaciones para un responsable sin establecimiento en la UE: **designar un representante en la Unión** (art. 27), salvo que el tratamiento sea ocasional (art. 27.2.a), y una recogida continua difícilmente lo es [sin verificar si la excepción cabe aquí; lo responde la revisión de DO07]; y **notificar las brechas** a la autoridad en 72 horas (art. 33) |
| Directiva sobre privacidad electrónica, art. 5.3 (en España, LSSI art. 22.2) | Consentimiento para guardar en el equipo la cola y la copia de lo enviado | Guardar o leer información en el equipo exige consentimiento salvo que sea estrictamente necesario [verificado en las directrices 2/2023 del CEPD]. La partida y los ajustes son necesarios para el juego; la cola y la copia **solo existen tras consentir** (principio 2) |
| Ley 29733 de Perú y su reglamento (D. S. 016-2024-JUS, en vigor desde el 30 o 31 de marzo de 2025) [verificado: la fecha exacta varía entre fuentes; la autoridad dice el 31] | Consentimiento libre, previo, expreso e inequívoco, e informado (reglamento, arts. 2 a 6); «hacer clic» vale como consentimiento expreso (art. 5.1) | Se aplica porque el responsable está en Perú (art. VI.1). La ley no exige consentimiento si se aplicó anonimización o disociación (ley, art. 14.8) [verificado en copias de la ley], pero aquí se pide igual porque así lo decidiste (opcional) [usuario U04] |

**Menores.**

| Norma | Qué dice | Fuente |
|---|---|---|
| Reglamento peruano, art. 22.2 y 25.2 | Desde los 14 y hasta los 18 años pueden consentir si la información está en un lenguaje comprensible para ellos | [verificado] |
| Reglamento peruano, art. 25.3 y 25.4 | Por debajo de 14, hace falta el consentimiento de quien ejerce la patria potestad, y el responsable debe hacer «esfuerzos razonables» para verificar quién consiente | [verificado] |
| Reglamento peruano, art. 3.3 | Con menores, un consentimiento dado a cambio de regalos o beneficios no es libre | [verificado] |
| RGPD, art. 8 | 16 años por defecto en servicios ofrecidos directamente a menores; cada Estado puede bajarlo hasta 13 | [verificado] |
| España, LOPDGDD art. 7 | Desde los 14 años | [verificado en el BOE] |

Diseño [propuesta]:

- La opción es **solo desde los 16 años**, dicho en la pregunta, en el ajuste y en P37. El diseño
  no lee el país (a propósito), así que una sola edad tiene que valer para todo el público: 16 es la
  edad por defecto del RGPD, la que mantienen, entre otros, Alemania, Países Bajos e Irlanda
  (Francia fija 15) [sin verificar en esta revisión la lista de países], y cubre a Perú y a España,
  donde basta con 14. El público principal es una persona adulta (1.2.1), así que subir de 14 a 16
  cuesta pocos datos.
- **Una confirmación explícita**: la casilla «Tengo 16 años o más», **sin marcar**, junto a la
  pregunta; sin ella, «Compartir datos de uso» no enciende nada (4.11.8). El reglamento peruano pide
  «esfuerzos razonables» para verificar quién consiente también entre los 14 y los 18 años (arts.
  25.2 y 25.4); una frase encima del botón no lo era, y la casilla es lo más que se puede hacer sin
  recoger ningún dato [propuesta; lo confirma la revisión de DO07]. El registro local guarda que la
  casilla estaba marcada.
- **Por debajo de 16 no se ofrece** una vía con permiso de los padres: verificar quién consiente
  obligaría a recoger datos de los padres (art. 23.2), justo lo que este diseño evita. Una persona
  menor de 16 juega igual, sin compartir nada.
- **Ningún premio** por compartir (principio 1).
- **Lenguaje comprensible:** la versión de lectura fácil de la pregunta y de P37 (art. 22.2; textos
  en 4.11.8).
- **Pendiente para la revisión de DO07** [sin verificar]: si la casilla basta como esfuerzo
  razonable; la edad en Colombia y México; y si conviene subir a 18.

**Retención y borrado.**

| Qué | Dónde | Cuánto tiempo | Cómo se borra |
|---|---|---|---|
| Hechos y sesiones | D1 (servidor) | **180 días** desde el día de su sesión [propuesta] | El Cron diario; antes, con «Borrar lo enviado» |
| Copias de seguridad de D1 (*Time Travel*) | Cloudflare | Hasta **7 días** más tras un borrado [verificado: retención de *Time Travel* en el plan gratuito] | Caducan solas; la política lo dice |
| Totales mensuales (sin número de sesión) | D1 | Mientras el reto exista y **como mucho 3 años** [propuesta] | El Cron; no se pueden separar por persona |
| Cola pendiente | Este equipo | Hasta enviarse; tope de 14 días | Al apagar, se borra al momento |
| Copia de lo enviado | Este equipo | 180 días | Con «Borrar lo enviado», con la partida o al borrar los datos del navegador |
| Informes agregados | Tu equipo (y en el repositorio, si decides publicarlos) | Sin límite: no contienen datos personales (n ≥ 10 por celda) | No aplica |
| Exportaciones de la base | Tu equipo, fuera del repositorio y del alcance de los agentes | **Como mucho 7 días**, y **sin la columna `sesion`** (se sustituye por un número nuevo en cada exportación), así que una exportación no sirve para encontrar las sesiones de nadie [propuesta] | Las borra `cargo xtask datos exportar --limpiar` |

**El plazo máximo real**, el que dicen P37 y P38: lo enviado está en el servidor como mucho 180
días, y sus copias de *Time Travel*, 7 días más. Las exportaciones no lo alargan para nadie, porque
no llevan números de sesión.

El art. 31.2 del reglamento peruano regula lo que conserva el **encargado** (hasta dos años después
del encargo) y, en esa misma frase, recoge la regla general de no conservar datos personales de
forma indefinida [según el texto citado en la revisión del 17-12-2026; sin comprobar en esta]: los
180 días, los 7 de las copias y los 3 años de los totales cumplen esa regla.

**Lo que no se guarda.**

- **El Worker no lee ni guarda** IP, país, ciudad, navegador, idioma, página de origen ni *cookies*
  (regla 1 del Worker). La base **no tiene columnas** para ellos.
- **Sin registros**: registros de invocación apagados (regla 2 del Worker); `wrangler tail` solo se
  usa a mano para depurar y su salida no se guarda.
- **Cloudflare sí ve la IP** al llevar la conexión, igual que con cualquier visita a la web del
  juego, y puede tratarla para la seguridad de su red. La política lo dice.
- **La regla de limitación de tasa del WAF sí deja rastro**: cada petición que bloquea aparece en
  *Security Events* del panel durante 31 días, también en el plan gratuito, con columnas como la IP,
  el país, el *user agent* y la ruta [verificado en la documentación de Security Events]. Un aula
  tras una sola IP puede llegar a esa regla. P37 lo dice: «El proyecto no guarda tu IP. Cloudflare
  la usa para llevar la conexión y para su regla contra abusos; si una petición se bloquea, su panel
  la enseña al responsable durante 31 días.» Tú no exportas ni copias esos eventos.

**Derechos y cómo se ejercen.**

| Derecho | Cómo se ejerce | Plazo |
|---|---|---|
| Información | P37 y la pregunta | Inmediato |
| Revocar el consentimiento | Apagar el interruptor: efecto inmediato en el equipo (la ley peruana da hasta 10 días, art. 10.2) | Inmediato |
| Acceso y portabilidad | P38 y «Descargar lo enviado» | Inmediato |
| Supresión | «Borrar lo enviado»; o escribir a la dirección de privacidad con los números de sesión del archivo descargado | Inmediato en el juego; por correo, 10 días hábiles en Perú (art. 69.3) y un mes en la UE |
| Rectificación | No aplica: no hay datos **de la persona** que corregir (solo hechos del juego) | No aplica |
| Reclamar | Ante la Autoridad Nacional de Protección de Datos Personales (Perú) o la Agencia Española de Protección de Datos (España), o la autoridad de su país | No aplica |

Plazos peruanos [verificado, reglamento art. 69]: información, 8 días; acceso, 20 días;
rectificación, cancelación u oposición, 10 días (días hábiles, art. III.8).

**Por qué no se puede borrar «lo mío» sin los números.** Nada en la base dice quién es nadie. Lo
único que une unos hechos con una persona son los **números de sesión que guarda su equipo**. Si esos
números se pierden (otro equipo, datos del navegador borrados, Safari tras 7 días sin abrir el
juego), nadie puede saber qué filas eran suyas, tampoco el proyecto. Esas filas se borran solas a los
180 días. Y lo que ya se sumó en los totales mensuales no se puede separar, porque ya no lleva
número. La política lo explica con estas mismas palabras.

**Cloudflare como encargado del tratamiento.**

- **Quién:** Cloudflare, Inc. (Estados Unidos) presta la red, el Worker y la base D1.
- **Contrato:** su Acuerdo de tratamiento de datos (DPA, versión 6.4 del 3-04-2026) dice que
  Cloudflare actúa como **encargado** (cláusula 2.3), aplica las cláusulas contractuales tipo de la
  UE para las transferencias (cláusula 6.2) y declara cumplir el Marco de Privacidad de Datos UE-EE.
  UU. (cláusula 6.4) [verificado en el texto del DPA]. El DPA se incorpora por referencia al acuerdo
  de suscripción de autoservicio [verificado en una copia del acuerdo y en el blog de Cloudflare];
  que ese acuerdo cubra también las cuentas del plan gratuito está [sin verificar].
- **Ubicación:** la base D1 se crea con **jurisdicción `eu`**, que fija dónde se ejecuta y guarda
  los datos (solo se puede elegir al crearla) [verificado en la documentación de D1], y está
  disponible en el plan gratuito [verificado en S12].
- **Perú:** enviar datos a Cloudflare es un **flujo transfronterizo** (reglamento, arts. 18 a 21):
  el receptor debe estar en un país con nivel adecuado o el emisor debe dar garantías (cláusulas
  modelo), y el flujo **debe comunicarse** a la Dirección General de Transparencia, Acceso a la
  Información Pública y Protección de Datos Personales (art. 21.2) [verificado]. Si los datos son
  anónimos, no habría datos personales que transferir; como el plan los trata como personales, la
  revisión de DO07 decide si se comunica.

**FP15 y DO07: quién responde qué.** FP15 (Fase P, antes del 8-01-2027) son **tres respuestas**: la
dirección de contacto para la privacidad, quién revisa la política (la autoridad peruana o un
especialista) y la edad mínima. La **revisión en sí** es DO07, en H1, con la autoridad peruana [usuario FP15], y
tiene que estar hecha **antes del 30-04-2027**. Las preguntas de abajo son las de esa revisión.

**Perú y la UE: lo que debe confirmar la revisión de la política (DO07, con la autoridad peruana [usuario FP15]).**

| Pregunta | Por qué importa | Fuente |
|---|---|---|
| ¿Hay que **inscribir el banco de datos** en el Registro Nacional? | Quien crea un banco de datos personales debe inscribirlo; la inscripción es gratuita | Reglamento, arts. 42 y 43.3 [verificado] |
| ¿Hay que **comunicar el flujo transfronterizo** a Cloudflare? | Art. 21.2 | [verificado] |
| ¿Qué **dirección** se publica como responsable? | La información obligatoria pide «identidad y domicilio o dirección» del responsable (art. 6.1.1). Publicar tu domicilio no es deseable: ¿basta una dirección electrónica? | [sin verificar] |
| ¿Basta la casilla «Tengo 16 años o más»? | Art. 25.4: esfuerzos razonables, también entre los 14 y los 18 años (art. 25.2) | [sin verificar] |
| ¿Conviene una **evaluación de impacto**? | Es facultativa, pero se recomienda con menores (art. 40.1) | [verificado]; propuesta: una página dentro de DO07 |
| ¿Hace falta un **oficial de datos personales**? | El reglamento lo introduce por tramos según el tamaño | [sin verificar para una persona natural sin ventas] |
| ¿Hace falta un **representante en la UE** (RGPD, art. 27)? ¿Cuánto cuesta? | Responsable fuera de la UE que ofrece el juego a España; la excepción del tratamiento «ocasional» difícilmente cabe en una recogida continua | [sin verificar: si se aplica y su coste] |
| ¿Cómo se gestionan los **incidentes**? | El reglamento peruano obliga a documentar todo incidente (art. 35) y a notificar a la autoridad en 48 horas los que afectan a muchas personas (art. 34.1); el RGPD, en 72 horas (art. 33) | [según la revisión del 17-12-2026; sin comprobar en esta] |

Cómo se resuelve [usuario FP15]: se pide opinión a la autoridad peruana (el reglamento prevé una opinión
sobre el flujo transfronterizo en 30 días, art. 21.1), con la descripción del tratamiento de este
apartado, como tarde el 15-03-2027 para tener la respuesta antes del 30-04-2027 [propuesta, cálculo].
La autoridad peruana no responde por la UE: si hace falta un representante en la UE (art. 27) y
cuánto cuesta sigue [sin verificar]. Si decides no consultar a un especialista o no pagar ese
representante, se dice como riesgo (R59) y decides tú si la opción se publica igual. **Si la política no está revisada (DO07) el
30-04-2027, la opción no se activa en el MVP** (regla «U04 no retrasa el MVP», 7.4.4).

**Esquema de la política de privacidad (P37).** Archivo `contenido/textos/privacidad.md`, con
versión y fecha, en el registro de interfaz y con su versión de lectura fácil. Se ofrece en tres
capas: el resumen (capa 1), los apartados (capa 2) y las tablas de detalle (capa 3).

1. **Resumen en cinco líneas.** Sin cuentas; la partida en tu equipo; datos de uso solo si los
   compartes, sin tu nombre; nunca lo que escribes; puedes verlo, descargarlo, apagarlo y borrarlo.
   Nunca dice «anónimos».
2. **Quién es responsable.** Identidad, país (Perú) y dirección de contacto para la privacidad
   [usuario FP15: tu correo personal; la dirección exacta se escribe al redactar P37 en DO07]; si hace falta, el representante en la UE.
3. **Lo que no recogemos.** Cuentas, correo, nombre, ubicación, *cookies* de terceros, analítica de
   terceros, publicidad. Sobre la IP: «El proyecto no guarda tu IP. Cloudflare la usa para llevar
   la conexión y para su regla contra abusos; si una petición se bloquea, su panel la enseña al
   responsable durante 31 días.» Si alguna *cookie* de seguridad de Cloudflare estrictamente
   necesaria siguiera activa en el dominio (6.11.5, fase 3), se nombra aquí.
4. **Lo que guarda tu equipo y por qué.** Partida, ajustes, partidas borradas (30 días); y, solo si
   compartes, la cola y la copia de lo enviado.
5. **Los datos de uso.** Qué se comparte (el catálogo de hechos en lenguaje llano), qué no (la tabla
   «Lo que nunca se envía»), cuándo se envía y para qué: mejorar los retos, la dificultad, las
   explicaciones y los fallos del juego. Que llevan un **número de sesión al azar**, que por eso son
   **seudónimos** (con pocos jugadores, dos sesiones podrían unirse por su contenido) y que por eso
   se tratan como datos personales. Que la recogida puede estar cerrada aunque se vea la pregunta: el
   juego lo sabe al primer envío. Sin perfiles, sin decisiones automáticas sobre ti, sin publicidad,
   sin venta, sin ceder a nadie.
6. **Por qué podemos hacerlo.** Tu consentimiento; la versión del texto que aceptaste.
7. **Edad mínima.** 16 años, con la casilla «Tengo 16 años o más».
8. **Quién más interviene.** Cloudflare como encargado, dónde se guardan los datos y con qué
   garantías; que Cloudflare ve la IP al llevar la conexión.
9. **Cuánto tiempo.** La tabla «Retención y borrado»: 180 días en el servidor y, como mucho, 7 más
   en las copias de seguridad; las exportaciones no llevan números de sesión.
10. **Tus derechos y cómo ejercerlos.** La tabla de derechos y «por qué no se puede borrar lo tuyo
    sin los números»; que «Borrar mi progreso» ofrece borrar también lo enviado; las autoridades
    ante las que reclamar.
11. **Seguridad.** HTTPS; el proyecto no guarda la IP (con la salvedad del punto 3); acceso solo del
    responsable; borrado automático; registro de incidentes y aviso en esta página si alguno te
    afecta; código abierto del Worker y del juego, para que cualquiera lo compruebe.
12. **El escritorio.** Lo mismo; el taller nunca envía código; «Buscar actualizaciones» conecta con
    GitHub; el botón del Playground abre otra web.
13. **Cambios en esta política.** Número de versión y fecha; si se amplía lo que se comparte, se
    vuelve a preguntar («Cómo se cambia el catálogo»).

#### Mantenimiento y coste de los datos de uso

**Qué se revisa y cada cuánto.**

| Cada | Qué | Quién | Tiempo [estimación] |
|---|---|---|---|
| Semana | Leer el informe automático (`cargo xtask datos informe --semana`): retos que cruzan un umbral, errores P28 nuevos, abandonos, volumen. Mirar en el panel de Cloudflare las filas escritas y leídas, el almacenamiento y los errores del Worker de datos | Tú lanzas la orden; un agente lee el informe agregado y propone *issues* | 15-20 min |
| Mes | Comprobar la retención (`cargo xtask datos retencion`: debe dar 0 filas de más de 180 días) y que no queden exportaciones de más de 7 días; leer el correo de privacidad; revisar Dependabot del Worker | Tú | 30 min |
| Si pasa algo | Un **incidente** (algo se envió o se expuso sin deber, R56): se anota en `docs/privacidad/incidentes.md` (qué pasó, cuándo, a cuántas sesiones afecta y qué se hizo; nunca datos de nadie); si afecta a muchas personas, se notifica a la autoridad peruana en 48 horas y a la española en 72; P37 lo dice | Tú, con un agente que redacta | Lo que haga falta |
| Cierre de hito | Informe de calibración para la replanificación (2.10.3); actualizar la política si cambió el esquema | Tú con un agente | 1-2 h |
| Año | Releer el DPA de Cloudflare y los límites del plan gratuito; decidir si la recogida sigue siendo útil (R60) | Tú | 1 h |

**Cómo se consultan los datos.** Las consultas guardadas en `servicios/datos/consultas/` sacan los hechos
por días y sin el número de sesión; las cuentas de esta tabla las hace `datos_uso::metricas`, en Rust, y
salen todas en el informe. El nombre es el de la consulta que iba a haber («Cómo ha quedado al
programarlos», más arriba):

| Archivo | Qué saca |
|---|---|
| `acierto-primer-intento.sql` | p por reto y revisión, con n; marca p < 0,30 y p > 0,95 en N2 y N3 |
| `distractores.sql` | Reparto de elecciones y malentendidos por reto; marca < 3 % |
| `tiempos.sql` | Tiempos por tipo y nivel (la mediana la calcula `xtask`: SQLite no la trae) |
| `fichas-tras-fallo.sql` | RD7 |
| `abandonos.sql` | Cajas no abiertas y último hecho de cada sesión |
| `alarmas.sql` | Sesiones que acaban tras una alarma general |
| `desconocidas.sql` | Retos con 3 o más respuestas desconocidas |
| `errores.sql` | P28 por versión del juego |
| `economia.sql` | Primera compra y monedas sin gastar |
| `discriminacion.sql` | Aproximación dentro de la sesión |
| `retencion.sql` | Filas de más de 180 días (debe dar 0) |
| `volumen.sql` | Filas por día, para vigilar las cuotas |

Órdenes de `cargo xtask datos`:

| Orden | Qué hace |
|---|---|
| `informe --semana` | Ejecuta contra la base remota (`wrangler d1 execute --remote`) **solo las consultas `SELECT` guardadas y revisadas** de `servicios/datos/consultas/`, todas con `WHERE dia >= ?`, y escribe un informe en Markdown **solo con agregados** de n ≥ 10. Lo guarda fuera del repositorio y del alcance de los agentes; al agente le llega solo ese Markdown |
| `informe --hito` | Lo mismo sobre la última exportación local, sin tocar la base remota |
| `exportar` | Las mismas consultas, día a día, a un archivo JSONL en `revientacajas-datos/`, en tu carpeta personal. El número de sesión no sale de la base: en su lugar va el puesto entre las de su día. `--limpiar` borra las exportaciones de más de 7 días |
| `purgar --dia AAAA-MM-DD [--juego X.Y.Z]` | Borra todo lo llegado un día (y, si se indica, de una versión del juego), con `WHERE dia = ?`: el procedimiento de R58 para quitar un día de basura o de abuso. Pide confirmación y lo anota en el registro de incidentes |
| `retencion` | La comprobación mensual |

`.gitignore` excluye `datos/` y cualquier `*.sqlite` o exportación de la base.

**Quién hace qué.**

- **Tú** lanzas las órdenes que tocan la base y apruebas los despliegues y migraciones del Worker de
  datos en el entorno `datos` (flujo `datos.yml`, 6.11.4). **Sin una sesión persistente**: `wrangler
  login` deja en tu perfil de Windows un *token* con permiso de escritura en D1 que cualquier
  proceso de tu usuario podría usar, también un agente que trabaje en el mismo equipo. Por eso, o
  `wrangler login` solo para la orden y `wrangler logout` al terminar (`cargo xtask datos` lo hace
  solo), o un *token* en la variable `CLOUDFLARE_API_TOKEN` de esa terminal, que no se guarda en
  disco. `wrangler login` no ofrece un permiso de solo lectura para D1 [verificado en XT07]. Mejor aún, los agentes trabajan con un usuario de Windows aparte.
- **Los agentes** escriben consultas y código, y leen **solo los informes agregados**. Nunca leen la
  base ni sus exportaciones, ni tienen el *token* (regla 10 de 7.9.6). Como el código de `cargo
  xtask datos` decide qué sale de la base y con qué n mínimo, `xtask/src/datos*` está en la lista de
  archivos sensibles (`seguridad-revisada`, 6.11.4). Hoy «los agentes nunca leen la base» se apoya
  en estas medidas y en la disciplina: con el mismo usuario de Windows, nada lo impide del todo.
- **Si decides publicar los totales** (opcional [usuario]), van a `docs/datos/` con n ≥ 10 por
  celda: no contienen datos personales y dan transparencia a quien juega.

**Coste.**

- **0 €** de infraestructura dentro de los límites gratuitos («Cuotas y capacidad») [cálculo], sin
  contar la revisión legal ni un posible representante en la UE (abajo). Figura en la tabla de
  7.11.1.
- **Si se supera una cuota:** D1 devuelve errores hasta las 00:00 UTC [verificado]; el Worker
  responde `503`; la cola espera (hasta 14 días) y vuelve a intentarlo. Se retrasan o se pierden
  datos; **el juego no se entera**, porque va en otro Worker y los archivos estáticos son gratis e
  ilimitados [verificado en la página de precios]. Que el juego siga sirviéndose si la cuenta agota
  sus 100 000 peticiones diarias de Workers está [sin verificar]: la regla del WAF y los límites del
  cliente hacen ese caso muy improbable.
- **El plan gratuito no cobra solo:** para pagar hay que cambiar de plan. El de pago cuesta **5 USD
  al mes como mínimo** e incluye 50 millones de filas escritas al mes y 5 GB [verificado en la
  página de precios]. Solo si tú lo decides, con los datos del panel en la mano.
- **La revisión legal (DO07)** la hace la autoridad peruana [usuario FP15], cuya opinión no consta que
  cueste; solo costaría dinero si, tras su respuesta, contratas un especialista para la parte de la
  UE [sin verificar].
- **Un representante en la UE** (RGPD, art. 27), si la revisión dice que hace falta: suele ser un
  servicio de pago [sin verificar: cifra]. Si no quieres pagarlo, es un riesgo que decides tú (R59).
- **Una dirección de correo para la privacidad**: Cloudflare ofrece reenvío de correo gratuito para
  dominios propios [sin verificar en esta revisión].

**Horas tuyas** [cálculo]. Con la regla de 7.2.3 (código, 25-35 % del tamaño en tus horas; pruebas
con personas, 80-100 %):

| Parte | Tus horas |
|---|---|
| FP15 (Fase P) y S12 (H0) | 2-4 |
| Construir en H1: NR16, WE06, AP26, XT07, CI07, DO07 y la prueba de comprensión de tu sesión de H1 | 24-47 |
| Construir en H2: ES07 y WE07 | 5-10 |
| Mantener desde la publicación hasta la 1.0 (≈ 87 semanas de trabajo) | 40-55 |
| **Total hasta la 1.0** | **≈ 70-115** |

El efecto en las fechas P50 y P80 está en 7.2.4; la regla «U04 no retrasa el MVP», en 7.4.4.

#### Fuentes de los datos de uso

Consultadas el 16-12-2026.

**Cloudflare:**

- Límites de Workers (100 000 peticiones al día en el plan gratuito, 10 ms de CPU, 5 Cron Triggers
  por cuenta, modos «falla abierta» y «falla cerrada»):
  <https://developers.cloudflare.com/workers/platform/limits/>
- Precios de Workers (archivos estáticos gratis e ilimitados; plan de pago desde 5 USD al mes; D1
  en el plan de pago): <https://developers.cloudflare.com/workers/platform/pricing/>
- Archivos estáticos, facturación y `run_worker_first` (429 al superar la cuota):
  <https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/>
- Dominios propios y rutas (un Worker en una ruta se ejecuta antes que el del dominio propio):
  <https://developers.cloudflare.com/workers/configuration/routing/custom-domains/>
- Límites de D1 (10 bases, 500 MB por base, 5 GB por cuenta, 50 consultas por invocación, 100
  parámetros, *Time Travel* de 7 días): <https://developers.cloudflare.com/d1/platform/limits/>
- Precios de D1 (5 millones de filas leídas y 100 000 escritas al día; reinicio a las 00:00 UTC;
  los índices cuentan como escrituras): <https://developers.cloudflare.com/d1/platform/pricing/>
- Ubicación de D1 (jurisdicciones `eu`, `fedramp`, `us`; sugerencias de ubicación):
  <https://developers.cloudflare.com/d1/configuration/data-location/>
- JSON en D1: <https://developers.cloudflare.com/d1/sql-api/query-json/>
- Límites de Analytics Engine (retención de 3 meses, 250 puntos por invocación):
  <https://developers.cloudflare.com/analytics/analytics-engine/limits/>
- Precios de Analytics Engine (100 000 puntos y 10 000 consultas al día en el plan gratuito; hoy no
  se factura): <https://developers.cloudflare.com/analytics/analytics-engine/pricing/>
- Reglas de limitación de tasa del WAF (1 regla en el plan gratuito, por IP, 10 s):
  <https://developers.cloudflare.com/waf/rate-limiting-rules/>
- Enlace de límites de tasa de Workers (aproximado, por ubicación):
  <https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/>
- Rust en Workers (`workers-rs`, `worker-build`, enlace a D1):
  <https://developers.cloudflare.com/workers/languages/rust/>
- Workers Logs (los registros de invocación incluyen cabeceras y pueden conservar la IP):
  <https://developers.cloudflare.com/workers/observability/logs/workers-logs/>
- Acuerdo de tratamiento de datos de Cloudflare (versión 6.4, 3-04-2026):
  <https://www.cloudflare.com/cloudflare-customer-dpa/>
- Acuerdo de suscripción de autoservicio que incorpora el DPA (copia de OpenTermsArchive):
  <https://github.com/OpenTermsArchive/contrib-versions/blob/main/Cloudflare/Terms%20of%20Service.md>

**Perú:**

- Reglamento de la Ley 29733, D. S. 016-2024-JUS (El Peruano, 30-11-2024), copia en LP Derecho:
  <https://img.lpderecho.pe/wp-content/uploads/2024/11/Decreto-Supremo-016-2024-JUS-LPDerecho.pdf>
  (artículos citados: III.4, III.5, III.6, III.8, VI, 2 a 10, 18 a 25, 31.2, 40, 41, 42, 43.3 y 69).
- Autoridad Nacional de Protección de Datos Personales, campaña del nuevo reglamento (fecha de
  entrada en vigor): <https://www.gob.pe/institucion/anpd/campa%C3%B1as/128319-nuevo-reglamento-de-proteccion-de-datos-personales>
- Ley 29733 (arts. 2 y 14.8), texto en gob.pe:
  <https://cdn.www.gob.pe/uploads/document/file/272360/Ley%20N%C2%BA%2029733.pdf.pdf>

**Unión Europea y España:**

- RGPD, considerando 26: <https://gdpr-info.eu/recitals/no-26/>
- RGPD, art. 8: <https://gdpr-info.eu/art-8-gdpr/>
- LOPDGDD, art. 7: <https://www.boe.es/buscar/act.php?id=BOE-A-2018-16673#a7>
- CEPD, directrices 2/2023 sobre el art. 5.3 de la Directiva sobre privacidad electrónica (versión
  2.0, 7-10-2024): <https://www.edpb.europa.eu/system/files/2024-10/edpb_guidelines_202302_technical_scope_art_53_eprivacydirective_v2_en_0.pdf>

Lo que queda sin verificar está en 6.15.

[Detalle: despliegue y CI/CD](plan/secciones/arquitectura-decision.md#6-despliegue-y-cicd)

---

## 6.12 Rendimiento

### 6.12.1 Presupuestos

La CI falla si se superan (`cargo xtask presupuesto`, sobre la web ya compilada). Son los del canon (d.17):

| Recurso | Cuándo se carga | Presupuesto (brotli) |
|---|---|---|
| Interfaz inicial (Svelte, rutas, tema) | Al abrir | ≤ 100 KB |
| `nucleo_bg.wasm`: las reglas del juego (incluye el *lexer* de `rustc`) | Durante la portada (precarga) | ≤ 200 KB (hoy, 140,3, con la corrección de todos los tipos de reto. Leer JSON era lo que más pesaba, y se adelgazó con un lector propio, 5.14.1. Los nombres de las funciones, que solo sirven para depurar y pesaban más de 30 KB, ya no van en publicación) |
| `laminas_bg.wasm`: el motor de las láminas y los minijuegos (`memoria`) | Con la primera lámina o el primer minijuego | ≤ 120 KB [propuesta] (hoy, 118,7, con las láminas de las paradas 1 a 15; 6.15, puntos 105, 115, 123 y 129). Juntos en un solo archivo eran 217,6: por eso se separaron [ME02] |
| Fuentes al abrir: Archivo y Besley (subconjunto latino; `woff2`, que ya viene comprimido) | Al abrir | ≤ 90 KB (82,8 sin cursivas [medido en S11]) |
| Fuentes diferidas: Recursive / Atkinson | Al mostrar el primer código / al activar la lectura fácil | ≤ 40 KB (39,0 recortada, 5.4.3 [medido en S11]) / ≤ 30 KB |
| Fuente diferida: notas a lápiz (Recursive, `t-lapiz`) [usuario rev. 1.7] | Con la primera lámina que tenga notas | ≤ 25 KB [propuesta] (unos 22 [medido en S11]) |
| Arte de la primera pantalla (portada a 1x, logotipo, iconos, dial, taquilla de la estación) | Al abrir | ≤ 60 KB |
| Contenido de la primera rueda: `indice.json` y el JSON del prólogo | Al abrir | ≤ 40 KB |
| **Primera pantalla jugable**: la primera rueda del prólogo, lista para responder (canon d.17) | | **≤ 490 KB (la suma de las cinco filas de arriba) y ≤ 4 s en un móvil medio con 4G** |
| `indice.json` / JSON de un distrito | Al abrir / al entrar en la parada | ≤ 20 KB / ≤ 40 KB |
| Arte de una parada / audio de una parada | Al entrar / después, solo con sonido | ≤ 300 KB / ≤ 1,2 MB |
| Por tipo de caja: capa frontal + cerradura / apertura a 2x | En la primera caja de ese tipo | ≤ 25 + 60 KB / ≤ 500 KB |
| CodeMirror | Primer reto con edición | ≤ 160 KB (121,7, sin contar lo que ya trae cualquier página [medido, 22-12-2026]) |
| Módulo de datos de uso (`app/src/lib/datos-uso/`) [usuario U04] | Al abrir una partida, solo en las compilaciones que lo llevan y fuera de la primera pantalla | ≤ 8 KB [propuesta] (7,1 con lo que comparte con el diario; 3,2 lo suyo [medido, 22-12-2026]) |
| Lote de datos de uso (sin comprimir) | Al enviarse | ≤ 100 hechos y ≤ 48 KiB [propuesta] |
| Cámara final | Al entrar en el Banco | ≤ 1,4 MB |
| three.js, Threlte y `.glb` (fase 2) | Primera caja del distrito en 3D | ≤ 250 KB + ≤ 1,5 MB |
| Web completa visitada en un modo | A lo largo del juego | ≈ 29 MB (≈ 21 MB de audio) |
| Instalador de Windows | | ≤ 60 MB |
| Arranque del escritorio | | ≤ 3 s (el núcleo está listo a los ~400 ms [medido en S9]) |
| Partida guardada | | ≤ 300 KB tras un año |

**Cómo se protege el presupuesto del WASM.** `lto` no se puede fijar para un solo paquete, así que los
dos módulos se compilan con un perfil propio en el `Cargo.toml` raíz: `[profile.wasm]` con
`inherits = "release"`, `lto = true`, `codegen-units = 1` y `opt-level = "z"`. El *spike* S1 midió
además un WASM con **la superficie completa** (todos los tipos de `Accion`, `Evento` y `Partida`, el
*lexer* y `serde` para todos ellos), porque el final lleva 14 evaluadores: aprobar S1 con un solo reto no garantiza el presupuesto en H2. La CI
mide el tamaño en cada PR y avisa al llegar al 80 % de cada presupuesto. Si los datos medidos dicen
que 490 KB no caben, la alternativa es subir el total a 650 KB y el tiempo a 5 s, con la medida en
la mano.

**Lo que ya se sabe del peso** [medido en H0]:

- **Los guiones en JSON costaban 20 KB** de los 46 que añadía `memoria` al WASM. Ya no: los lee `crates/json`,
  como todo lo demás (5.14.1).
- **`CodigoLeible` con Lezer pesa 39,4 KB**, el 40 % de los 100 de la interfaz. Para la portada hay dos
  caminos: pintar el código con las fichas del *lexer* de `rustc`, que ya están en el WASM (no
  distinguen tipos ni macros sin reglas propias), o aceptar ese peso. Se decide en AP10 con la portada
  real (S4).
- **La primera pantalla pesa 287 KB** sin su arte, de los 430 que le quedan sin él [medido, 22-12-2026].
  Lo que más se acerca a su límite es el WASM de las láminas: 118,7 de 120 KB (6.15, puntos 49, 82 y 105).
- **El glosario tiene un solo término**, `mover`, de los ≈ 120: la colección crecerá al escribirlos.
- **Las cursivas de Archivo y de Besley no se cargan** (unos 35 y 40 KB [medido en S11]): el navegador
  inclina la redonda [usuario rev. 1.7] (5.4.2).

**Qué es «4G»** [propuesta de S7]. «4G» son dos cosas distintas según quién lo simule, así que el
criterio de los 4 s se mide así: el **LCP** de Lighthouse móvil con sus ajustes de serie, y la marca
`nucleo-listo` con el **4G rápido** de las DevTools y la CPU frenada 4 veces. En Cloudflare, `nucleo-listo`
llega a los 1,67 s con el 4G rápido y a los 4,86 s con el lento (562,5 ms por petición); en local, el
LCP es de 3,6 s [medido en S7]. Son casi los mismos tiempos en local, 1,55 y 5,3 s: el límite lo pone la
red simulada, no el servidor.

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
| Descodificación de la apertura | Terminada antes de 1300 ms tras «Girar la manivela» | Empieza al entrar en la caja. Los 24 fotogramas se piden a la vez y cada uno se descodifica al llegar: de 78 a 307 ms a 2x en Chromium y Firefox, contando la descarga en local [medido en S6]. Al tenerlos, el 01 se pinta una vez en el lienzo oculto para calentarlo (5.7.4) |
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
la hoja de ruta añade S9 a S11, y los datos de uso, S12 [usuario U04]. Los criterios ya incorporan
las decisiones del canon (instalador de
60 MB, arte de la apertura en 24 fotogramas, audio Opus).

| Spike | Qué se construye | Criterio de éxito | Si falla | Días | El usuario |
|---|---|---|---|---|---|
| **S1. Esqueleto de punta a punta** | *Workspace* con el paquete raíz intacto; `nucleo` con un reto «¿Compila?»; `nucleo-web` con `tsify`; página Svelte que lo pinta, responde y muestra el veredicto; la misma compilación dentro de Tauri | `cargo run` en la raíz sigue lanzando el juego de terminal y `cargo run --example etapa01_hola` sigue funcionando; cambiar un campo en Rust hace fallar `svelte-check`; recarga de un componente < 1 s; un cambio en Rust visible en la interfaz ≤ 10 s; WASM ≤ 200 KB brotli con el *lexer* de `rustc` dentro, compilado con el perfil `wasm` (6.4.2); **además, un WASM con la superficie completa** (todos los tipos de `Accion`, `Evento` y `Partida`, el *lexer* y `serde`) medido y anotado, para vigilar el presupuesto de H2 (6.12.1); Tauri arranca | Probar `ts-rs`; si sigue mal, plan B: `app/` en Leptos con los mismos crates | 2-3 | Comprueba los tiempos en su equipo |
| **S2. Taller en un Windows limpio** | `crates/taller` y su comando de Tauri, probados en **Windows Sandbox** (viene con Windows 11 Pro; en este equipo, la plantilla `.wsb` necesita `<vGPU>Disable</vGPU>` o la sesión se corta con el error 0x80072746 [verificado en S2], y sus comentarios no pueden llevar `--` [verificado en S10]) con solo `rustup` y `wasm32-wasip1`, **sin** Build Tools | Compila y ejecuta un «hola»; un bucle infinito se corta en ≤ 2 s; una salida de 10 MB se recorta a 64 KB; un `panic!` en la prueba 3 no oculta la 4 y su mensaje llega entero; una recursión sin fin da «pila agotada»; `include_str!("C:/Windows/win.ini")` se rechaza con mensaje claro; una bomba de memoria se detiene; **instalador ≤ 60 MB con el programa ≤ 25 MB** (K71); confirmados los nombres de la API de wasmtime 48 LTS (contexto WASI p1, combustible, época, `MemoryOutputPipe`, `StoreLimits`). **El recorrido completo de un principiante:** instalar `rustup` con el juego abierto, pulsar «Preparar el taller» y compilar sin reiniciar el juego (Rust encontrado sin el PATH heredado, 6.10.3); confirmado el nombre de la variable que impide a `rustup` instalar en mitad de una compilación (`RUSTUP_AUTO_INSTALL=0`) | Sin Build Tools no enlaza: «Preparar el taller» guía su instalación. Programa grande: wasmi | 2-3 | **Activa y usa Windows Sandbox** |
| **S3. Motor didáctico** | `memoria` con `aplicar`, NLL y `disponer`; guiones G05-mover-string y uno de `&mut` doble; `Escenario.svelte` | Instantáneas estables; el comprobador da E0382 y E0499 donde `rustc` los da, con las mismas líneas relacionadas; la CI detecta un guion falso puesto a propósito; 60 fps en un portátil modesto; versión con movimiento reducido y halo fijo; NVDA lee la narración de cada paso | Si la animación por diferencias no basta: Motion (MIT) | 3-4 | Escucha la narración con NVDA |
| **S4. Editor** | `EditorRust` diferido con tema por variables, diagnósticos y zonas editables; `CodigoLeible` con huecos | AltGr y teclas muertas (teclados de España y Latinoamérica) en Chromium, Firefox, WebKit y WebView2; diagnóstico bien colocado en una línea con tildes; CodeMirror ≤ 160 KB brotli | Barra de teclas de Rust como red de seguridad | 2 | Prueba con su teclado español |
| **S5. Contenido** | 10 retos de todos los tipos en TOML, esquema con `schemars` y `.taplo.toml`, `xtask contenido --verificar`, forma del campo `[porque]` | VS Code autocompleta y marca un campo mal escrito (incluida la cláusula `if`/`then` por tipo); la verificación detecta 3 retos mal etiquetados a propósito (código de error equivocado, salida equivocada, «compila» falso); `insta` con ruta propia de instantáneas; tarda ≤ 2 min | Ajustar el formato **antes** de escribir el temario | 2 | Escribe un reto él mismo (peldaño 1) |
| **S6. Arte** | Un `.blend` de caja fuerte; script `bpy` que renderiza la capa frontal sin dial y la apertura en **24 fotogramas sueltos**, en noche y día (AgX); dial en SVG; opcional `.glb` con Threlte | Capa frontal ≤ 25 KB y apertura ≤ 500 KB a 2x; arte de una parada ≤ 300 KB; apertura fluida y descodificada antes de 1300 ms; (opcional) Threlte ≥ 50 fps en gráfica integrada con ≤ 250 KB de JavaScript diferido. Medido: capa de 19,3 KB, apertura de 458 KB (noche) y 456 (día), fotogramas listos en 78 a 307 ms [medido en S6]. Threlte no se probó, así que **la fase 2 se queda con imágenes**. El móvil medio no se puede aproximar con la CPU frenada: queda como pendiente (5.16) | Sin Threlte: la fase 2 se queda con imágenes | 2-3 | Aprueba el aspecto en pantalla, noche y día |
| **S7. Despliegue** | Worker con `_headers`, CSP y *service worker*, desplegado con `workers_dev` y `preview_urls` en `false`; para las pruebas que necesitan HTTPS (CSP, *service worker*, Safari en un móvil real), una **URL de versión** con alias y sufijo difícil de adivinar y una compilación `desarrollo`, sin participantes, que se enciende para la prueba y se apaga al terminar. Sin Cloudflare Access [usuario FP14] (6.11.1 y 6.11.5) | Un enlace profundo funciona; una URL de versión con alias abre la web mientras está encendida y deja de responder al apagarla; cero errores de CSP; **cero peticiones a otros orígenes** durante el recorrido de Playwright (6.11.1); Lighthouse de accesibilidad ≥ 95; carga ≤ 4 s en 4G simulado; funciona sin conexión tras la primera visita; Opus en WebM suena, con AAC de respaldo en WebKit; AVIF de 10 bits en Safari; en un Safari real, qué pasa con la partida tras 7 días sin abrir la web, con y sin `navigator.storage.persist()` concedido, y que la web añadida a la pantalla de inicio la conserva (6.5.7) | Ajustar CSP o caché; si Safari borra la partida, el aviso de 6.5.7 se queda y se insiste en exportar | 1, y aparte la prueba de Safari: 7 días de uso entre dos visitas, con dos alias (sin y con `persist()`, porque cada variante es un origen) y las URL de versión encendidas el día 0 y el día 8 [S7] | **Crea los tokens de Cloudflare** de los entornos `vista-previa` (Workers Scripts: Edit) y `produccion` (además, Workers Routes: Edit en la zona `joseardiles.online`), con las ramas limitadas a `main` y las etiquetas (6.11.4), y crea los secretos; enciende y apaga las URL de versión de la prueba |
| **S8. Tema y accesibilidad** | Tokens del canon (d.13), `tema-inicial.js`, ajustes de modo, esmalte, texto, movimiento y contraste | Sin destello de tema al recargar; texto al 200 % sin cortes; axe sin violaciones en noche y día; foco visible en todo; contrastes de `tokens.toml` comprobados en CI | Corregir tokens con la dirección creativa | 1-2 | Revisa los dos modos en su pantalla |
| **S9. Pruebas del escritorio de extremo a extremo** | Tres pruebas de humo sobre la aplicación Tauri real: arranca, carga una partida, abre el taller y compila «hola» (Playwright por CDP con el puerto de depuración solo en depuración, o `tauri-driver`); y la verificación del *plugin* de notificaciones para U17 | Las 3 pruebas pasan 5 veces seguidas en `windows-latest`; la compilación de publicación **no** abre el puerto de depuración; al pulsar un enlace del Libro se abre el navegador del sistema y la ventana del juego no cambia de dirección (`tauri-plugin-opener` y `on_navigation`, 6.10.3) | Humo manual con lista de comprobación | 1-2 | Ninguno |
| **S10. Taller ampliado** | (a) El arnés propio de pruebas del jugador, sin libtest: lee con `syn` las funciones `#[test]` y su `should_panic(expected)`, genera un `main` que elige la prueba por número y ejecuta cada una en su instancia (6.10.4); (b) carpeta de solo lectura con un archivo y una variable fijada (fase 5); (c) «tu cerradura» como módulo WASM con tuberías (fase 6); (d) la etapa 05 con el módulo `azar` en lugar de `rand` (6.10.5); (e) un programa de varios archivos y una biblioteca más binario con dos invocaciones de `rustc`; (f) el mensaje real de un archivo que no existe dentro del *sandbox* (2.8) | Todo funciona en Windows Sandbox sin Build Tools; **el arnés propio distingue pánico esperado, pánico con otro mensaje y ausencia de pánico**; abrir `C:\Windows\win.ini` desde el programa da error de permiso; la etapa 05 con el módulo `azar` compila y se juega; el texto exacto del error de archivo queda anotado; el programa del instalador sigue ≤ 25 MB | Los encargos T14 se posponen (U12, opción C); fases 5 y 6 en montaje | 2-3 | Usa Windows Sandbox |
| **S11. Regresión visual y tipografía** | Capturas de Playwright de una lámina y dos pantallas, en la imagen oficial de Playwright, con las fuentes propias en `woff2` | La misma captura 10 veces seguidas da 0 píxeles de diferencia; fuentes de la carga inicial (Archivo y Besley) ≤ 90 KB y Recursive ≤ 40 KB, en `woff2` (6.12.1); `0` y `O` distinguibles a 16 px en Recursive | Instancias estáticas de Recursive; tolerancia de píxeles | 1-2 | Aprueba la tipografía en pantalla |
| **S12. Datos de uso de punta a punta** [usuario U04] | Un Worker en Rust (`workers-rs`) con D1 en la ruta `/datos/*` de `revientacajas-ensayo.joseardiles.online`, el único nombre de pruebas permitido, que se crea y se borra (registro DNS y certificado avanzado) dentro del *spike* (regla 2 de «Las versiones internas», 6.11.5); un lote de 100 hechos de ejemplo validado con `datos-uso`; el Cron de retención; borrado por sesión en dos pasos | El Worker comparte `Cargo.lock` con `nucleo-web` sin forzar otra versión de `wasm-bindgen` (o se decide sacarlo del *workspace*); `build.cwd` y `main` de `deploy/cloudflare/datos/wrangler.jsonc` compilan desde `servicios/datos`; validar e insertar 100 hechos en ≤ 10 ms de CPU y ≤ 8 consultas; el panel no muestra registros de invocación; la ruta en modo de fallo cerrado (puesto en el panel) no cae en la web; D1 creada con jurisdicción `eu` en el plan gratuito (o se anota que no se puede); Web Analytics, *Browser Insights* y Zaraz apagados; filas escritas y leídas reales, bytes por fila y `meta.size_after` anotados para recalcular las cuotas; si `wrangler d1 execute --remote` funciona con un *token* de solo lectura (6.11.6) | Worker en TypeScript con validador generado del esquema JSON; ubicación `weur` | 1-2 | Crea el entorno `datos` con su *token* (el de `produccion` más el permiso de D1), la base D1 y la regla del WAF en el panel; aprueba |

**Resultado** [medido en H0]: los doce *spikes* se superaron el 19 y el 20-12-2026 y ninguno de S1 a S8
falló, así que la arquitectura no se reabre. Los números de cada criterio y lo que queda por probar a
mano (NVDA, Safari, un móvil medio, el teclado físico en Firefox) están en el
[informe](plan/spikes/informe.md); qué cambió aquí por cada uno, en
[`ajustes-aplicados.md`](plan/spikes/ajustes-aplicados.md).

**Regla de decisión** (la misma que el criterio 2 de H0 en 7.4.2): si fallan **S1** o **S2** sin
arreglo razonable, o dos cualesquiera de **S3 a S8**, se reabre la decisión de arquitectura con los
datos medidos. Un fallo de S9, S10, S11 o S12 no la reabre: cambia el calendario o el alcance
(el de S12, el cómo de U04). **Esta
tabla es la que manda** para los *spikes*; 7.4.2 solo la resume. El resultado se recoge en un
informe de *spikes* (propuesto: `docs/plan/spikes/informe.md`) con cada criterio medido.

| Semana | Núcleo | Interfaz | Taller | Arte técnico | QA y web |
|---|---|---|---|---|---|
| 1 (11-15 ene.) | S1 (núcleo y fachada) | S1 (aplicación) y S8 | Ninguno | S6 (materiales) | CI base |
| 2 (18-22 ene.) | S3 (`memoria`) | S3 (escenario) y S4 | S2 | S6 (dial y apertura) | Ninguno |
| 3 (25-29 ene.) | S5 (`xtask`) | S4 (cierre) | S2 (cierre) | S6 (cierre) | S7 |
| 4 (1-5 feb.) | Informe | S11 | S10 | Ninguno | S9 y S12 |

**Después de los spikes**, el orden técnico de construcción es: rebanada vertical (paradas 0 a 2
[usuario U03], la cerradura completa, ajustes de modo y movimiento, guardado, apertura con imágenes,
web publicada en el dominio principal [usuario U05], con los datos de uso opcionales [usuario U04]);
el corazón de Rust (paradas 3 a 6, motor didáctico completo y minijuegos, taller e
instalador); el temario completo con el repaso y «Ver cómo está hecho»; y el pulido (auditoría con
NVDA, rendimiento en móvil, firma si procede). Las fechas están en el capítulo de la hoja de ruta.

[Detalle: spikes de la arquitectura](plan/secciones/arquitectura-decision.md#7-riesgos-mitigaciones-y-spikes-iniciales)
y [fase H0 de la hoja de ruta](plan/secciones/hoja-de-ruta.md#31-h0-fase-0-spikes)

---

## 6.14 Riesgos técnicos

| # | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| RT1 | **Dos lenguajes para un principiante** en solitario: más herramientas y cambios de contexto | Alta | Medio | Frontera única y estrecha (`despachar`); tipos generados; la interfaz no contiene reglas; seis peldaños de contribución antes de tocar TypeScript |
| RT2 | **Contenido que enseña algo falso** (respuesta mal marcada, guion que contradice al compilador) | Media | **Alto** | `xtask contenido --verificar` con `rustc` real en cada cambio; triple coherencia de guiones; instantáneas al actualizar Rust; ningún mensaje ni salida se escribe a mano |
| RT3 | **El comprobador de juguete se equivoca** en un caso no previsto | Media | Alto | Solo se usa con guiones escritos a mano y contrastados con `rustc`; modela NLL; `proptest`; lo que no modela no se puede escribir |
| RT4 | **Ambición visual** que retrasa lo pedagógico (3D, arte, sonido) | Alta | Alto | Un solo momento audaz; imágenes prerenderizadas en la fase 1 y 3D en tiempo real solo en la fase 2; «aprender va antes que adornar» |
| RT5 | **Frontera Rust-TypeScript con fricción** (enums de `tsify`, `serde-wasm-bindgen` sin versiones nuevas desde 2024) | Media | Medio | S1; alternativa `ts-rs`; plan B Leptos solo para `app/` |
| RT6 | **Cambios del ecosistema JavaScript** (SvelteKit 3 recién salido, TypeScript 7) | Media | Bajo-medio | Versiones fijadas con *lockfile*; TypeScript 6.0.3 hasta que Kit acepte la 7.1; actualizaciones agrupadas y en rama |
| RT7 | **El taller no funciona en un Windows sin Build Tools** | Baja | Medio | S2 en Windows Sandbox; si falla, «Preparar el taller» guía la instalación |
| RT8 | **Seguridad del taller** (fallo en el prefiltro o en los límites, o un *sandbox* sin parches) | Baja | Medio | Ejecución WASM sin capacidades; prefiltro con lista blanca de atributos; pruebas en `taller-windows`; sin contenido de terceros en la 1.0; wasmtime en la versión LTS 48, con el salto a la LTS 60 como tarea con fecha (6.3.1) |
| RT9 | **Instalador grande** | Media | Bajo | Presupuesto de 60 MB con dos sub-presupuestos (K71); wasmi como reserva; audio de escritorio a menor tasa si hace falta |
| RT10 | **Pérdida de la partida en el navegador** (también porque Safari borra los datos de las webs que no se abren en 7 días, o porque una partida empezada en `http://` es de otro origen que la de `https://`) | Media | Medio | `storage.persist()`, aviso visible en modo privado, `manifest.webmanifest` para instalar en la pantalla de inicio, aviso propio en Safari, recordatorio de exportar, P28-14, redirección a HTTPS antes del cambio de dominio (6.11.5) [usuario U05], exportación en un clic, copias antes de migrar; S7 lo mide en Safari |
| RT11 | **CSP que rompe el arranque** de SvelteKit o los estilos de CodeMirror | Media | Bajo | Modo `hash` de SvelteKit; S7 sin errores de consola |
| RT12 | **SmartScreen asusta** con el instalador sin firmar | Alta | Bajo | Explicación con capturas en la página de descarga, SHA-256; firma cuando compense (U11) |
| RT13 | **El proyecto final o los encargos chocan con el *sandbox*** (archivos, variables de entorno, `rand`, `should_panic`) | Media | Medio | S10; carpeta de solo lectura; tuberías; posponer T14 (U12) |
| RT14 | **Rendimiento en móviles modestos** | Media | Medio | Presupuestos en CI; imágenes en vez de 3D en móvil; solo `transform` y `opacity`; versión 1x con poca memoria |
| RT15 | **El repositorio todavía no declara licencia** | Segura hasta FP5 | Bajo | Decidida [usuario U01]: código «MIT o Apache-2.0» y contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código. Los archivos `LICENSE-*` llegan con la tarea FP5, antes de aceptar contribuciones; fuentes OFL y sonidos listados en `/creditos` |
| RT16 | **La IA inventa un comportamiento de Rust** al redactar retos | Media | **Alto** | Todo lo que se puede compilar se compila; las opciones en lenguaje natural exigen guion o revisión humana; nada pasa a `revisado` sin jugarlo |
| RT17 | **Fatiga de revisión**: aceptar instantáneas sin mirar | Media | Alto | Clases A a F; las A a D se revisan una a una; las F se muestrean |
| RT18 | **Regresión visual inestable** (falsos positivos) | Media | Medio | S11; imagen oficial de Playwright; fuentes propias; tolerancias por tipo |
| RT19 | **Las fuentes superan su presupuesto** (Recursive variable con 5 ejes) | Media | Bajo | S11; instancias estáticas o ejes recortados |
| RT20 | **Un cambio de versión de Rust invalida muchos retos** | Baja por trimestre | Medio | Versión fijada; revisión trimestral en rama aparte con las clases de 6.8.8; los `id` no cambian |
| RT21 | **El Worker de datos de uso en Rust no encaja** (otra versión de `wasm-bindgen` en el *workspace*, tamaño o arranque fuera de los límites, registros de invocación que no se apagan del todo) [usuario U04] | Media [estimación] | Bajo | S12; sacarlo del *workspace*; plan B en TypeScript con un validador generado del esquema JSON de `datos-uso`; si A17 no se cumple, la web se publica con la bandera apagada (regla «U04 no retrasa el MVP», 7.4.4). Los riesgos de privacidad y de servicio están en 7.10 (R56 a R62) |

---

## 6.15 Pendientes de este capítulo

**Decisiones del usuario que afectan a la técnica** (canon f.1). U01, U04, U05 y U06 se decidieron
el 16-12-2026 (7.12) y este capítulo ya las incorpora:

| Id | Decisión | Dónde queda aquí |
|---|---|---|
| U01 | Decidida (a): código «MIT o Apache-2.0» y contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código [usuario U01] | Archivos `LICENSE-*` (6.4.1, tarea FP5), contribuciones y la firma gratuita de SignPath, que exige licencia libre (RT15) |
| U04 | Decidida (b): datos de uso anónimos opcionales, apagados por defecto [usuario U04] | Worker aparte, D1, consentimiento y política (6.11.6); *spike* S12 (6.13) |
| U05 | Decidida (c): el MVP se publica en H1 en `revientacajas.joseardiles.online` [usuario U05] | `wrangler.jsonc` en tres estados (6.11.1) y el cambio de dominio paso a paso (6.11.5) |
| U06 | Decidida: *squash* [usuario U06] | Configuración del repositorio (6.11.4) |

**Siguen pendientes:**

| Id | Qué falta decidir | Qué bloquea aquí |
|---|---|---|
| U11 | Firma del instalador | Configuración de `escritorio.yml` y página de descarga (al cerrar H4) |
| U12 | Encargos del taller con las etapas de `examples/`: **(A)**, según el [cierre de H0](plan/spikes/informe.md#cierre-de-h0). Entran las 14 etapas: en T14, el límite de 16 KB y 400 líneas cuenta solo el código [usuario rev. 1.7] | Tipo T14 completo (TA04) |
| U17 | Recordatorio de repaso en escritorio | El *plugin* funciona, pero en escritorio no programa avisos [verificado en S9]: cambia la pregunta (7.12.3) |

**Pendientes técnicos que se cierran en los spikes:**

1. **Cerrado** en S2: nombres exactos de la API de wasmtime 48 LTS para combustible, época y código de
   salida de un proceso WASI (tabla de 6.10.5).
2. **Cerrado** en S2 y S10: el mensaje de pánico llega entero a la salida de error antes de la trampa en
   WASM. Ya no hace falta que libtest funcione en `wasm32-wasip1`: el taller usa su propio arnés
   para las pruebas del jugador, porque libtest ignora ahí las pruebas `should_panic` (6.10.4).
3. **Cerrado** en S1 y S3: `ra-ap-rustc_lexer` cabe en los 200 KB del WASM; con el motor de láminas eran
   116,6 KB, con la partida y `despachar` fueron
   160,1, con el contenido por distritos, 154,2, con la corrección de respuestas, 181,5, y con todas las reglas
   y un lector de JSON propio, 160,0 (6.12.1).
4. **Cerrado** en S5, salvo verlo en VS Code: Taplo, el motor de Even Better TOML, respeta las cláusulas
   `if`/`then` del esquema, y `insta` acepta una ruta propia de instantáneas.
5. **Cerrado** en S5: la forma interna del campo `[porque]` de los retos de elegir (informe, S5). El
   nombre ya estaba fijado: `[porque]`, no `porques` ni `razones` (6.6.6).
6. **Cerrado** en S5: `taller` compila en Linux con el Job Object detrás de `cfg(windows)`, y la CI
   ejecuta en WASM con él.

**Propuestas de este capítulo que deben confirmarse:**

7. `tokens.toml` como fuente única de los tokens, con `cargo xtask tokens` y comprobación de
   contrastes en CI (6.5.8).
8. Nombre y valores del atributo `data-daltonismo` (6.5.8).
9. Nombres de carpetas y archivos que siguen al canon: `plan.md` en vez de `briefing.md`,
   `caja-distrito/` en vez de `boveda/` y `app/src/lib/apertura/`; y los valores de `aspecto`
   (`hucha`, `caja_fuerte`, `caja_blindada`) frente a los nombres del arte (T02 y T03).
10. Nombres de acciones y eventos de la frontera ajustados al canon (`EmpezarCaja`,
    `PonerSilenciador`, `CajaDistritoAbierta`, `RuedaAlineada`), fijados en S1.

**Trabajo que queda fuera de la 1.0 o depende de otros capítulos:**

11. El reparto exacto de los 557 retos en ranuras y su `id` definitivo (temario y sistemas).
12. Las escenas de la fase 3 (cinta transportadora, apartado y telegrama, organigrama) y sus
    operaciones.
13. Las URL de cada sección del Libro en español: se comprueban a mano, porque la web de la
    traducción bloquea las peticiones automáticas.
14. macOS y Linux, sincronización en la nube, distritos de la comunidad y `rustc` en el navegador:
    después de la 1.0.
15. Las secciones de origen deben aplicar los cambios del canon que este capítulo ya incorpora
    (arquitectura: K11, K27, K49, K50, K53, K59, K71 a K76; motor: K09, K10, K19, K31, K32, K73).

**Lo que dejan por verificar los diseños de U04 y U05** (6.11.5 y 6.11.6):

16. **Cerrado** en S12 [usuario U04]: `observability.enabled = false` apaga del todo los registros de
    Workers; la jurisdicción `eu` de D1 está disponible en el plan gratuito; `workers-rs` convive con la
    versión de `wasm-bindgen` de `nucleo-web` en un solo `Cargo.lock`; el Worker pesa 149 KiB con gzip y
    arranca en 12 ms, lejos de los límites (la página consultada da 64 MiB sin comprimir y 1 s para el
    arranque). Lo que no se cumplía: Web Analytics **no** venía apagado en el dominio, y se apagó
    (6.11.6).
17. Sin *spike* propio [usuario U04]: que el Worker del juego siga sirviendo archivos estáticos si
    la cuenta agota sus 100 000 peticiones diarias de Workers; el límite de 64 KiB de `fetch` con
    `keepalive`; que el cliente HTTP del actualizador de Tauri se pueda reutilizar sin añadir peso
    (ES07); la proporción de personas que aceptan una analítica opcional (afecta a las cuotas y a
    R60).
18. En la revisión de la política (DO07, con la autoridad peruana [usuario FP15]) [usuario U04]: que el DPA de
    Cloudflare cubra las cuentas del plan gratuito; si hay que inscribir el banco de datos y
    comunicar el flujo transfronterizo en Perú; qué dirección del responsable basta; si la casilla
    «Tengo 16 años o más» es un esfuerzo razonable; si hace falta un oficial de datos personales; si
    hace falta un representante en la UE (RGPD, art. 27) y cuánto cuesta; los plazos de notificación
    de incidentes; la edad en Colombia y México; el coste de una consulta con un especialista; y el
    reenvío de correo gratuito de Cloudflare para la dirección de privacidad. De lo que miraba S12
    siguen abiertos dos puntos: si `wrangler d1 execute --remote` funciona con un *token* de solo lectura
    (no se probó) y si un segundo despliegue conserva el modo de fallo cerrado de la ruta (solo hubo
    uno). `build.cwd` y `meta.size_after` están comprobados (6.11.6).
19. En el ensayo del cambio de dominio (fase 2 de 6.11.5) [usuario U05]: cuántos segundos tarda una
    ruta nueva en servir la web y cuántos dura el hueco del dominio personalizado con el panel; que
    un Worker solo de archivos estáticos sirva bien por una ruta de zona, enlaces profundos
    incluidos; que el certificado universal cubra el nombre mientras llega el certificado avanzado,
    sin errores de TLS; y cómo trata `wrangler deploy` una ruta o un dominio añadidos en el panel
    que no están en `wrangler.jsonc`, y si sin terminal interactiva intenta sobrescribir registros
    DNS.
20. Fuera del ensayo [usuario U05]. **Cerrado** en S7: cómo se encienden y se apagan las URL de versión
    (`wrangler triggers deploy` con `preview_urls` explícito, 6.11.1), que apagadas responden 404
    [usuario FP14] y que llevan `X-Robots-Tag: noindex`. **Siguen abiertos:** los nombres exactos de las pantallas de reglas de redirección en el panel de 2027; si las partidas abiertas del modo clásico
    siguen conectadas tras activar la ruta hasta que se recarga la página; si la VM trae `dig` y si
    `cloudflared` 2026.4.0 o posterior conecta en esa VM con `--edge-ip-version auto`; que «Always
    Use HTTPS» de la zona se aplique también a la ruta y al dominio personalizado del Worker; y que
    el certificado avanzado que crea el dominio personalizado no tenga coste en el plan gratuito.

**Lo que dejó abierto NR04:**

21. **Cerrado**: el WASM se adelgazó antes de NR05 y NR06, de 188,4 a 145,7 KB con la superficie completa
    (6.12.1).
22. En T02 de nivel 2, después de marcar la casilla del pánico, el diseño pide elegir también su mensaje
    (5.6). El núcleo ya corrige la casilla, pero el contenido todavía no tiene dónde poner los mensajes
    equivocados. Va con la pantalla de T02 (AP08).

**Lo que dejó abierto el prólogo jugable (CO02):**

23. **Publicarlo.** Está marcado como `publicado = false`: se juega en el servidor de desarrollo, y la web
    publicada todavía no lo ofrece. El estado `revisado` pide que alguien lo haya jugado, y eso es tu
    primera sesión (7.4.1, criterio 1).
24. **El sonido. Cerrado:** suenan los efectos, los ambientes y la música (punto 32).
25. **Los términos del glosario. Cerrado:** abren su explicación y están en el Cuaderno.
26. **Pantallas que faltaban alrededor. Cerrado:** el expediente (P02), el estuche, los ajustes (P15), el
    Cuaderno (P24) y el repaso.

**Lo que dejó abierto la parada 1 (CO03):**

27. **Publicarla**, igual que el prólogo (punto 23): `publicado = false` y los retos en `borrador` hasta que
    alguien la juegue.
28. **La escena secreta** del nombre de la ciudad y su insignia (parada 1, «Cómo quedó al construirla»).
29. **El golpe del día. Cerrado:** tiene su pantalla y la última escena lo anuncia.

**Lo que dejaron las pantallas, el sonido y la parada 2 (23-12-2026):**

30. **Publicar la parada 2**, igual que las otras (puntos 23 y 27).
31. **Ajustes que todavía no están, porque no harían nada:** la fuente Atkinson, los términos en inglés, cómo aparece el texto, el avance solo de los diálogos, el paralaje, los pilotos que laten, el recordatorio,
    reasignar atajos y las teclas de Rust. Cada uno llega con lo que cambia.
32. **Oír los sonidos y la música.** Los hace `arte/audio/generar.mjs`, sin grabaciones, y se han comprobado con números
    (volumen, picos, que los bucles casen), pero nadie los ha escuchado. Van en Opus a 16-20 kbps y no a 48, para que
    quepan. Los 60 KB de 5.13 son «en total» en un sitio y «por archivo» en `xtask`: manda `xtask` hasta que lo decidas.
33. **Ferro es un dibujo en SVG**, no un render en 3D (A306), y todavía no lleva los accesorios de la trastienda.
34. **La lámina:** el enlace entre el código y el dibujo va con el puntero; con el teclado, lo mismo está en la
    descripción y en la tabla. Las cintas de tiempo salen enteras, así que solo se ponen en láminas con pases y después
    de responder. La manivela no se queda fija abajo en el móvil.
35. **Las insignias por conseguir** enseñan su dibujo hundido en el esmalte; 5.6.4 solo hablaba de la silueta.
36. **El plano** es una misma lista en las dos formas, colocada con CSS. Faltan la vista Ciudad y la ficha al lado.
37. **Rutas que cambian respecto a 4.2:** el resumen del repaso no tiene la suya (`/repaso` lo enseña al terminar), la
    puesta al día es `/repaso?puesta=si`, y la revisión y los exámenes son `/distrito/[id]/revision`, `prueba` y
    `examen`.
38. **La política de privacidad** es una página de la web con listas, sin versión de lectura fácil. Falta la dirección de
    contacto (`CONTACTO_PRIVACIDAD`, en `app/src/lib/enlaces.ts`) y tu revisión (DO07) antes de encender nada.
39. **«Ver cómo actualizar» (P28-1)** no está: no hay una página de confianza y en español a la que mandar.
40. **«Sí» y «No», o «Encendido» y «Apagado»:** CMP-20 y 5.6.3 no dicen lo mismo de los interruptores. Dicen «Sí» y «No».
41. **«Deshacer»** sale en la propia página, donde ha pasado, y no en un telegrama de 10 segundos (CMP-10): así no hay
    prisa.
42. **La lectura fácil** cambia la presentación (4.15.6): letra normal en vez de cursiva, más aire, 56 caracteres, menos
    adorno, iconos con su palabra, una instrucción debajo de cada pregunta, sin el selector de seguridad y «Leer en voz
    alta» si el sistema tiene una voz en español. Faltan su fuente (Atkinson, que hay que descargar) y los textos
    `facil` del contenido: todavía no hay ninguno, y por eso Ajustes no habla de cobertura.
43. **El mercado y la trastienda (AP23)** están en su versión mínima. Por decidir: desde qué parada se vende cada esmalte
    (ninguno tiene `desde`, así que salen todos), y si el golpe del día da «unas 80» monedas (3.4.8) o «unas 90» (P34).
    El mercado se abre al acabar el prólogo, pero el Tuerto se presenta en la parada 1. Los esmaltes de la interfaz
    todavía no se venden.
44. **Cada resultado enlaza con el Playground oficial**, con el programa puesto. Es un enlace: no se manda nada hasta que
    se pulsa.
45. **La máquina del Tuerto (P36)** ya tiene su pantalla, y se entra por la trastienda. La taquilla de la estación y ella
    comparten la combinación y las respuestas. Con cuatro y cinco cifras, las respuestas van con el signo y la leyenda
    debajo: las palabras no caben.
46. **El refuerzo de las paradas 0 a 2 (CO10):** 18 retos más, y cada ranura tiene dos tipos o más. El motor elige la
    variante sin mirar la rueda de antes, así que dos seguidas pueden ser del mismo tipo.
47. **La lámina L03** sale de una escena nueva del motor, el taller, con la operación `entregar`. El WASM de las láminas
    queda en 118,9 de sus 120 KB: la próxima escena obliga a recortar o a subir el tope (6.12.1).
48. **El decorado F03** está hecho en SVG con las variables del tema, como los otros tres (6,4 KB).
49. **La lámina L04** sale de la escena `vias`. Para que cupiera, las láminas de la web ya no llevan el analizador de
    `rustc`: los nombres que hay en una línea los busca uno propio y pequeño (`crates/memoria/src/codigo.rs`), que las
    pruebas comparan con el de `rustc` en todos los guiones. El WASM bajó de 118,9 a 112,8 KB, y con la escena nueva va
    por 117,1 de 120. Si hace falta más sitio, el siguiente recorte son las tablas de `{:?}` en `Valor::codigo`
    (2 o 3 KB).
50. **La traza de L04** es una tabla debajo del código, con una fila por vuelta, y ocupa el sitio de la terminal: con las
    dos no cabía la manivela en la pantalla.
51. **El diario de sesión** se enciende en Ajustes, Tus datos, con «Guardar el diario» (3.12.11). Está apagado por
    defecto. El plan no decía cómo se encendía.
52. **Los guiones de las sesiones de prueba (CO09)** están en `docs/sesiones/`. Los que no conviene leer antes de la
    sesión van en `docs/sesiones/no-abrir/`. El cuestionario de después dura 10 minutos, y no 7. Para H2, las paradas 0
    a 6 no caben en dos o tres sesiones con una partida nueva: se entra en las paradas 1 a 4 con la prueba de acceso.
    En el escritorio, a la pregunta de los datos de uso hay que contestar «Ahora no»: irían al servidor de verdad.
53. **La Calle de los Oficios (parada 3)** tiene su plan, 46 retos sueltos, tres cajas con 14 ranuras de tres variantes, `J03`
    en tres pasos y cuatro escenas. Es la primera parada en la que se escriben funciones enteras con red. R03.42 parte de
    un programa que compila y no hace lo que debe: un «arreglar» no tiene por qué empezar con un error. R03.5 se titula
    «Cuarenta monedas menos», porque el título del temario daba la respuesta.
54. **T08 y T09 ya tienen pantalla.** En T08 se toca la línea y, solo después, sale el arreglo: verlo antes diría cuál es
    la línea. T09 usa los huecos de T04, y el resultado enseña el error de la combinación elegida. Falta la traza del
    caso que falla en T08 (4.6.4), que hoy se cuenta con el parte de la inspectora o con la salida.
55. **Las Cocheras del Tranvía (parada 4)** tienen su plan, 46 retos sueltos, tres cajas con 14 ranuras de tres variantes,
    `J04` en tres pasos y cuatro escenas. Es la primera parada en la que la caja del distrito es un programa entero, con
    su `main`. «Salir de dos bucles a la vez» cierra la primera caja fuerte y no la última: así las dos tienen el reparto
    de niveles del canon. R04.7 imprime `2-3` y no «Pasillo 2, caja 3», como en el temario, para caber en 42 columnas.
    C04.7 y C04.10 no tienen guion propio.
56. **El decorado F04** y el ambiente y la música de la parada 4 son propios, hechos con los mismos generadores que los
    de las paradas 0 a 3. Nada viene de Freesound.
57. **El taller (AP16)** está entero: práctica libre, «Preparar el taller», las 14 etapas y la caja del distrito escrita.
    Con el taller listo, entrar en la caja del distrito lleva a escribirla, y siempre se ofrece montarla por piezas; las
    dos cosas abren lo mismo. En el taller las pistas no cuestan nada: no hay botín que perder. Los encargos de las etapas
    (T14), el gran golpe y las chapuzas de los jefes tienen motor, pero ningún contenido los usa y por eso no tienen
    pantalla. El comando `probar_codigo` se ha quedado sin uso.
58. **La versión de escritorio (P33)** no tiene todavía instalador que descargar, y la página lo dice. Al publicarlo, basta
    con poner su dirección en `INSTALADOR`, en `app/src/routes/escritorio/+page.svelte`.
59. **El código en un móvil.** A 390 px, el número y la sangría se llevaban un tercio del ancho y las líneas con cuatro
    niveles se partían por la mitad de una palabra. En pantallas estrechas, el margen es más corto y cada nivel entra
    dos letras en vez de cuatro; lo que se copia lleva los cuatro espacios. De paso, en el ordenador caben 44 columnas en
    la ventanilla de código a 1280 px, tres más que antes (después, las 60 del punto 63).
60. **El Puerto (parada 5)** tiene su plan de 8 pantallas, sus láminas, tres cajas con 14 ranuras, `J05` en tres pasos y
    cinco escenas. Para cumplir el reparto de niveles, C05.7 en N3 va en la aduana y el muelle lleva dos ranuras de
    C05.8. R05.52 «Guardar sin perder el botín» se arregla con un préstamo, que se enseña una parada después: es ahora
    **R06.30**, del Archivo, y en este documento queda como ejemplo de formato. «Las correcciones válidas son dos de
    cuatro» (2.4) se juega eligiendo una, y valen las dos. En `J05`, las copias escondidas no se buscan por el nombre de la función: dos pruebas ocultas
    comparan con `as_ptr()` si la taquilla es la misma. Y en la tabla de la traza, lo que una función devuelve queda
    «movido» en su parámetro, no «liberado».
61. **El Archivo Municipal (parada 6)** está entero en sus dos salas: un plan para las dos, tres cajas por sala, `J06` para
    cerrar la primera, `J07` y cinco escenas. Cada caja lleva cuatro ranuras propias y 1, 2 y 2 ruedas intercaladas: son
    24 ranuras y no 28, porque con más las cajas pasarían de 6 ruedas. `J06` no retira el pestillo. R06.27 es de «¿compila?» y no de arreglar:
    al arreglar, la ficha del Escribano sale antes, y ahí `rustc` da la solución. R06.18 empieza por E0308 y no
    por E0596.
62. **El Archivo se descarga en dos archivos**, uno por sala, para no pasar de 40 KB. El plan es de las dos y va con el
    primero, así que los retos que pregunta están en los dos: el núcleo admite el mismo reto en las dos salas de un
    distrito si es idéntico. Las escenas van con su sala y solo pueden preguntar retos de ella. El decorado
    lo elige también la sala (`app/src/lib/escena/salas.ts`).
    La primera sala pesa 39,8 KB: para añadir algo ahí hay que quitar otra cosa.
63. **La lámina de cada reto** ya se ve al jugar (4.7.4): «Ver la lámina paso a paso» en el resultado, la tecla `L`, los
    rayos X, la dificultad Aprendiz, el ajuste «Ver el mecanismo mientras pienso» y el refuerzo de Reme. Antes de
    contestar se para en `paso_guion`, sin terminal, sin el sello del Escribano y con las cintas abiertas; si los rayos X
    no dicen dónde parar, no se enseña. El validador comprueba que hasta ahí la narración no da la respuesta. **P12** es un
    diálogo a pantalla completa con dirección propia: atrás, Escape y «Volver a la rueda» lo cierran sin perder
    lo contestado. El código de la mesa recibe el ancho de su línea más larga, y a 1280 px caben las 60 columnas de 2.4.
    Falta `lamina_antes` en los datos de uso (3.12) y la lámina en el parte de la inspectora.
64. **Límites del dibujo de las láminas**, conocidos y sin resolver: las casillas de una taquilla no llevan número, y las
    letras de dos bytes no llevan grapa; de un literal se señala el rótulo entero y no el trozo; un `&str` que mira un
    literal se rotula como dueño; lo que se cambia con un pase de visita se dibuja como una obra; una lámina que no compila
    admite un solo error; y una función no puede devolver un trozo de un literal. De las fichas (parada 7): el formulario
    en blanco no se dibuja, solo las rellenas; y una ficha sin rótulos sale con el renglón `0`.
65. **El decorado, el ambiente y la música** de las paradas 5 y 6 son propios, con los generadores de siempre. El
    Archivo tiene un decorado por sala. La tabla de 5.13.2 pide «Grabación propia» para el Archivo: de momento es
    síntesis, como en los demás.
66. **Las ruedas mezcladas (canon d.8) no salían en una sesión nueva**: el núcleo solo mezclaba retos de distritos ya
    descargados, y la aplicación solo descarga el que se juega. Ahora `falta_para` dice también qué distrito conviene
    descargar antes de empezar una caja (dos como mucho); si no se puede, la caja se empieza con las ruedas que haya. Y al
    volver a una caja o a una ronda a medias se vuelven a pedir los distritos de las ruedas que le quedan, que antes
    dejaban la mesa sin pregunta.
67. **La política de privacidad (DO07)** tiene un borrador en `app/src/routes/privacidad/+page.svelte`, con el contacto
    vacío a propósito. Hay que revisarla antes de publicar nada que recoja datos.
68. **Lo que casi nadie abre no viaja con la portada.** La interfaz inicial llegó a 103,4 KB, con el tope en 100 (6.12.1).
    Los atajos (P31), los avisos recientes (P32), el cajón secreto de la portada e «Importar progreso» se descargan la
    primera vez que se piden, y vuelve a haber 2,5 KB de margen. Sin conexión siguen estando: el service worker los
    guarda al instalarse. Lo nuevo que se ponga en el marco (`+layout.svelte`) o en la portada tiene que ganarse el sitio.
69. **Safari no da el foco a un botón pulsado con el ratón**: se queda en la página. Lo que devuelva el foco a «donde
    estaba» necesita un sitio de repuesto, y nada puede suponer que lo que tiene el foco es pequeño. Por eso los avisos
    saltaban de una punta a otra sin parar cuando el foco estaba en la página entera, también al «Saltar al contenido» en
    cualquier navegador; está arreglado. WebKit para Windows se comporta como Safari y el de Linux, que es el de la CI,
    no siempre: conviene pasar las pruebas también en Windows.
70. **Un solo archivo para lo que cargan todas las pantallas.** SvelteKit pone aparte cada módulo que comparten dos o más,
    y la portada llegó a pedir 58 archivos, muchos de menos de 1 KB. En `vite.config.ts`, el grupo `marco` junta lo que
    ya descargaban todas (el marco y la página de error): 33 archivos y unos 6 KB menos en cada pantalla. Juntar por
    tamaño, que es lo que se suele proponer, triplicaba el peso de la portada. Lo que importa el arranque de SvelteKit va
    en otro grupo, `arranque`: dentro del `marco`, el juego no sabía su versión y se recargaba sin parar.
71. **La primera visita no espera al núcleo.** Saber si hay partidas guardadas ya no lo necesita (`hayAlguna` en
    `almacen.ts`): el menú y los ajustes salen enseguida, y el núcleo se descarga después de pintarlos. Y el pie de la
    portada, en estrecho, no se ve hasta que está el menú: antes daba un salto (0,15, con el tope en 0,1).
72. **Curiosear espera a la lista de insignias.** Se descarga aparte, y sin ella el núcleo no da ninguna: la daba, sin
    aviso, con lo siguiente que se hiciera. Lo que se lee y lo que se curiosea se apunta cuando ya está
    (`juego.coleccion`, en `lecturas.ts`).
73. **Volver a intentarlo tiene que volver a intentarlo.** Si fallaba la descarga del núcleo o la de las láminas, el fallo
    se quedaba guardado y el botón repetía el mismo error hasta recargar la página. Lo que se descarga una sola vez pasa
    ahora por `unaVez` (`descargas.ts`), que no recuerda los fallos, y los cortes de la red se cuentan en español.
74. **La Jefatura (parada 7)** tiene su plan de 8 pantallas, diez láminas, tres cajas, `J08` en tres pasos y cuatro escenas,
    con decorado, ambiente y música propios. Cada caja lleva cuatro ranuras suyas y 1, 2 y 2 mezcladas: son 12 y no 14, por
    lo mismo que en el Archivo (con más, pasarían de 6 ruedas). R08.7 es «La ficha que no se fotocopia», y el R08.7 del
    temario, **R08.8**. `J08` tiene un método más que el temario, `renovar(self, intentos)`: con los otros tres, `self` no
    era la respuesta buena en ninguno. En esta parada la lámina de cada reto no es obligatoria: la llevan los que usan el
    programa de una de las diez. Su JSON pesa 39,4 KB de los 40 que caben: lo que dice `rustc` de cada opción incorrecta
    también va dentro, así que un reto más obligaría a quitar algo.
75. **Lo que el Escribano prohíbe no se dibuja hecho.** Al escribir en un campo sin permiso (E0594), la lámina enseñaba el
    valor nuevo junto a la marca del error. Ahora se queda el que había, como ya pasaba con un casillero lacrado (E0384).
    Además, un paso puede mover `gato.apodo` en una línea que solo dice `..gato`.
76. **Treinta líneas para elegir firmas.** El validador ya deja las 30 que pide 2.2.8 en los retos de huecos de C08.6; antes
    se quedaba en 25. En esos retos no hay lámina mientras se piensa: `paso_guion` no se admite en los huecos, así que los
    rayos X de R08.4 (2.7.8) señalan líneas en vez de enseñar la lámina.
77. **Una ficha por artículo.** Cuando el mismo error salía en dos líneas, el resultado repetía la ficha del Escribano
    entera, con los mismos arreglos. Ahora es una sola: dice en qué líneas sale y guarda dentro todos los mensajes de
    `rustc`. Vale para los retos, el plan del Jefe y el taller (`articulos.ts`).
78. **El Casino Oriente (parada 8)** tiene su plan de 8 pantallas con el minijuego M3, diez láminas, tres cajas, `J09` en tres
    pasos y cuatro escenas, con decorado, ambiente y música propios. Como en la Jefatura, son 12 ranuras suyas y 1, 2 y 2
    mezcladas, y no las 14 del canon. Las llaves no van por orden de número: C09.4 cierra la hucha, C09.5 (N3) la ruleta y
    C09.7 (N1) abre la banca, para que cada caja siga la curva de niveles; solo la banca se aparta de ella, porque empieza con
    un N1. R09.2, R09.6, R09.7 y R09.8 preguntan lo mismo que en el temario con otros programas. Su JSON pesa 36,5 KB de 40: en
    un «completar el `match`», cada hueco de más multiplica las combinaciones que hay que compilar y guardar, así que casi todos
    tienen uno.
79. **La lámina de las rampas (L12)** es un tablero propio (`rampas`), con `match`, `if let` y `let ... else`. El motor sabe por
    qué rampa baja la ficha, porque compara el patrón con el valor; lo que dice un portero (`if`) lo escribe el guion, que el
    motor no hace cuentas. En un `match` no se puede soltar una ficha que no encaja en ninguna rampa: ese programa no compila, y
    la lámina lo cuenta en pasos grises. A 390 px, los patrones largos bajan de renglón.
80. **Al arreglar, se cuenta lo que hace el arreglo.** Cuando se elegía entre varias propuestas, el resultado enseñaba siempre
    el error que había antes, con un «todavía no compila», aunque la elegida compilara o acabara en pánico. Ahora se lee el
    dictamen de la propuesta (`tipos.ts`). De un cambio que nadie había previsto no se dice nada que no se sepa: se recuerda el
    error, si lo había. Pasaba en todas las paradas.
81. **La ayuda que `rustc` escribe junto a la marca** (`^^^ help: use this instead: ...`) se quedaba sin su traducción: no se
    encontraba su sitio en el mensaje. Había casos en seis paradas (`colocar`, en `crates/taller`).
82. **El motor de las láminas vuelve a caber.** Con L12 llegó a 122,8 KB y su tope son 120; ahora son 119,1. Salieron las
    tablas de todos los alfabetos (los nombres de los programas del juego están en español), los mensajes de error de
    `serde_json`, que nadie llegaba a ver, y el `{:?}` de los textos, que era el recorte apuntado en el punto 49 y dio menos de
    lo previsto (0,4 KB). La próxima lámina nueva obliga a otro recorte: quedan las tablas que usa Rust para contar que un texto
    se ha cortado a mitad de una letra (menos de 2 KB), y para quitarlas hay que cambiar todos los `texto[a..b]` por `get`.
83. **El Ayuntamiento (parada 9)** tiene su plan de 8 pantallas, siete láminas, tres cajas, `J10` y cuatro escenas, con
    decorado, ambiente y música propios. Como en las dos anteriores, son 12 ranuras suyas y 1, 2 y 2 mezcladas. Su JSON pesa
    32,5 KB de 40. Tres detalles no son los del temario: en R10.2 el error está en la línea 23, y no en la 20, porque el formato
    de los retos parte la línea del constructor; R10.6 da el aviso `dead_code`, y lo explica; y C10.8 enlaza con el capítulo 2
    del Libro, que es donde se usa `rand`, y no con el 14. `J10m` es un programa de una pieza y `J10` lo reparte en cuatro
    archivos: `xtask` comprueba que son el mismo sin mirar la sangría.
84. **La lámina del organigrama (L13)** dibuja los módulos uno dentro de otro, porque es lo que decide quién puede pasar, y el
    camino por los pasillos, de puerta en puerta. Una ruta se escribe en el guion **como en el código** (`crate::`, `super::`,
    `self::` o relativa al departamento desde el que se pide), y el motor calcula hasta dónde se llega: E0603, E0616, E0432 y
    E0433. `use` tiene su operación, `tarjeta_de_visita`, con `como` para el `as`. Un método que se llama igual que un campo se
    escribe con paréntesis: `banda::Ladron::dinero()`. De otro *crate* solo se dibuja la fachada.
85. **Un guion puede llevar más archivos** (`[[archivo]]`, como un reto), para que la lámina de `mod tienda;` compile de verdad. Solo
    los usa la CI: no viajan en el JSON.
86. **Varios archivos a la vista.** Un reto enseña `src/main.rs` y los demás, cada uno con su nombre encima. También puede
    enseñar un `Cargo.toml`, que es lo único que se lee y no se compila: así se pregunta por las dependencias sin tener que
    instalarlas. La regla que prohibía `rand::` en los retos (el azar cambia en cada ejecución) se quitó: aquí se compila sin
    Cargo, así que un programa con `rand` solo puede enseñar su error. Un reto con más archivos no se puede llevar al Playground
    oficial: allí cabe uno, y trae `rand` puesto. Y las rutas que escribe `rustc` en Windows (`src\tienda.rs`) se guardan con `/`,
    para que la CI, que verifica en Linux, diga lo mismo.
87. **El orden de la línea es el del mapa.** En los archivos de cada parada, el Gran Hotel seguía esperando al Ayuntamiento,
    La Maqueta a la Torre y La Conservera solo a La Maqueta. Ahora es como en 2.5.2: tras el Casino se abren a la vez el
    Ayuntamiento y el Gran Hotel; tras Correos, los Gremios y La Maqueta; y La Conservera pide la Torre y La Maqueta.
88. **El motor de las láminas, en 116,0 KB de 120.** Se hizo el recorte que anunciaba el punto 82: los textos se cortan con un
    ayudante propio (`crates/memoria/src/texto.rs`) que no puede entrar en pánico a mitad de una letra.
89. **«¿Compila este programa?», y nada más.** En 55 retos de todas las paradas, el enunciado seguía con «Si no compila, ¿por
    qué?» casi solo en los que no compilan, y con «Si compila, ¿qué imprime?» en los que sí: se acertaba el lado sin leer el
    código. Se ha quitado, porque la mesa ya pide el porqué o la salida, y `xtask` no deja que vuelva.
90. **El Gran Hotel Continental (parada 10)** tiene su plan de 8 pantallas, doce láminas, tres cajas, `J11` y cuatro escenas,
    con decorado, ambiente y música propios. Como en las anteriores, son 12 ranuras suyas y 1, 2 y 2 mezcladas. Su JSON pesa
    33,3 KB de 40. Cambian cinco títulos del temario, porque daban la respuesta o una pista clara: R11.1 «Un botín más en el
    estante», R11.2 «La cinta del año», R11.4 «El diario de la banda», R11.5 «El Gato pide habitación» y R11.6 «Los intentos, por
    diez». Los cuatro N2 de predecir se escriben, como manda 6.6. Y un `Vec` o un `HashMap` del que no se sabe qué guarda da
    E0282, no E0283.
91. **La lámina del estante, la cinta y el guardarropa (L14)** es la escena de memoria de siempre con tres piezas nuevas. El estante
    enseña los huecos libres a trazos; cuando no cabe nada más, `empujar` **se lo lleva entero a otra taquilla** y la de antes
    queda vacía: así se ve a qué apuntaría un pase viejo. El guardarropa dibuja la clave en
    una chapa y el valor en su percha. Y `mover` admite `mas`, que es `let a = de + &mas;`: el `+` se queda con la llave de la
    izquierda y le pega una copia de la derecha.
92. **«En otra ejecución».** Un paso con `otra_vez = true` dibuja lo de `supuesta` como algo que sí pasa, pero en otra ejecución del
    mismo programa. Es como se enseña que las perchas de un `HashMap` no guardan ningún orden, sin que la lámina dependa del
    azar de verdad.
93. **Las líneas de las láminas no pasan por encima de otra taquilla.** La que va a la segunda taquilla de una fila llega por
    debajo; la que sale de un estante o de una percha, por el canto más cercano; y en columna, van lo más rectas que se puede.
    Mejora también las láminas del Puerto y del Archivo. Con todo esto, el motor de las láminas pesa 117,2 KB de 120: la
    próxima parada con lámina nueva tendrá que recortar antes o llevar parte del dibujo a la app.
94. **La lámina del plan no enseña la respuesta de una ventanilla.** La de contar letras y bytes usa «piñón», y la de R11.2, «año».
    Cuando el plan sí enseña el programa de un reto base (como en las paradas 6 a 9), es porque el reto pide decir en qué línea y
    por qué.
95. **En los retos de arreglar, lo que dice `rustc` se ve antes de contestar**, con su ayuda, y a veces la ayuda trae escrita la
    solución (E0507, o un `&mut` que falta). El programa roto se elige para que no pase: R11.18 parte de `precios` a secas, y R11.34, de
    la variable que ya se entregó.
96. **Las fichas largas, enteras en el móvil.** Una ficha de 25 letras o más no cabía en su hueco a 390 de ancho y se veía cortada.
    Ahora ese hueco empieza donde empieza el código y su letra encoge lo justo.
97. **`J11` compara por clave.** Las pruebas de una función que da un `HashMap` nunca lo comparan entero: si fallaran, saldría escrito cada
    vez en un orden distinto. Su programa se aparta del temario en dos nombres y en dónde se parte la firma, para que quepa en 60
    columnas.
98. **Correos y Telégrafos (parada 11)** tiene su plan de 8 pantallas, once láminas, tres cajas, `J12` y cuatro escenas, con decorado,
    ambiente y música propios. Como en las anteriores, son 12 ranuras suyas y 1, 2 y 2 mezcladas. Su JSON pesa 34,4 KB de 40.
    Cambian los títulos de R12.1, R12.4, R12.5, R12.7 y R12.8, porque los del temario daban la respuesta. R12.6 empareja con un
    hueco de tres fichas, porque no hay un tipo de emparejar. Y dos nombres de los programas se acortan para no pasar de 60 columnas.
99. **La lámina del telegrama y el tubo (L15).** El `Result` es un telegrama doblado: el que trae un `Err` lleva una franja y el
    triángulo de aviso, además del color. Cuando `?` devuelve un error, el telegrama vuelve por el tubo a la bandeja de quien
    llamó; con `rechazar … tubo`, el tubo se dibuja punteado y no lleva a ninguna parte. El tablero de rampas, el de la L12, vale
    también para `Result<T, E>`. Lo que pide 2.7.12 de atenuar las líneas a las que ya no se llega no está dibujado: lo dice la
    narración del paso. Con todo esto, el motor de las láminas pesa 117,5 KB de 120: la próxima parada con lámina nueva
    **tiene que recortar antes** o llevar parte del dibujo a la app.
100. **`unwrap` se enseña con el telegrama cerrado.** La lámina de R12.2 se para en la línea del `unwrap`, con el telegrama sin
    abrir: en los rayos X se ve lo que se sabe hasta ahí, y en el paso siguiente, la inspectora.
101. **`leer_combinacion` contesta con el primer fallo de izquierda a derecha**, y la longitud se mira al final, como en el temario:
    `"4a"` da `NoEsDigito('a')`, y no `Longitud`. El enunciado de `J12` lo dice, y hay impostores que lo hacen en otro orden.
102. **El Escribano traduce los E0277 de `?`**: la función que no promete un `Result`, el motivo que no encaja y el `Option` donde iba
    un `Result`. La ficha del E0277 llegaba ya a los tres arreglos que caben, así que el del trozo de texto y el de los números van juntos.
103. **En `completar_match` con paleta viaja a la web lo que dice `rustc` de cada combinación de fichas**, y crece muy deprisa: tres
    huecos y cinco fichas son 125. No conviene pasar de dos huecos y tres fichas.
104. **El sonido de Correos dice algo de verdad.** El telégrafo del ambiente transmite «HERRUMBRE» en morse, y en la música un motivo
    va en los violines y vuelve del revés en los violonchelos. Los sonidos sueltos de la tabla de ambientes van dentro del bucle, como en
    las paradas 8 a 10.
105. **El motor de las láminas da por validado lo que recibe.** En el WASM, el error de un guion mal escrito y el de un JSON mal
    escrito son tipos sin ningún valor posible, y el compilador quita los caminos que solo servían para devolverlos: de 117,5 a
    108,8 KB. Si algo llegara mal, el motor se para y la lámina dice que no se ha podido abrir; el motivo lo da `xtask contenido`.
    La jugada de un minijuego sí se comprueba en la web, porque no sale del contenido. `wasm-opt` sigue sin usarse.
106. **El Barrio de los Gremios (parada 12)** tiene su plan de 8 pantallas, doce láminas, tres cajas, `J13` y cuatro escenas, con
    decorado, ambiente y música propios. Como en las anteriores, son 12 ranuras suyas y 1, 2 y 2 mezcladas. Su JSON pesa 37,5 KB de 40.
    Cambian los títulos de R13.1, R13.2, R13.5 y R13.6, porque los del temario daban la respuesta.
107. **La lámina de los gremios (L16).** Una insignia es una tarjeta con su lista de habilidades, y cada `impl`, otra con las mismas
    casillas: demostrada, «viene con la insignia», «a su manera» o sin demostrar. Una oferta colgada es un genérico o un estante
    de `Box<dyn …>`, y debajo va lo que se usa dentro. Las copias del molde salen al usarlo, y no todas a la vez al compilar: lo aclara la
    narración. El motor pesa 113,2 KB de 120.
108. **Las láminas no pintan cursivas ni negritas**: `*trait*` salía con sus asteriscos en tres. Ahora `xtask contenido` lo da por error, y el sello
    «Simplificado» pinta el código como el resto de los textos.
109. **Dentro de `fmt`, una ficha equivocada con `println!(f, …)` no se puede declarar**: el E0308 sale en un archivo de la biblioteca
    estándar. Se deja sin su resultado, con su comentario. Y en los retos de «arreglar», la ficha del Escribano se lee antes de contestar:
    con E0425 y E0046 su sugerencia es la respuesta entera, así que esos errores van en otros tipos de reto. En R13.17 se deja a
    propósito, porque el objetivo es seguir esa sugerencia.
110. **El decorado F12 es el primero que se mueve**: de noche, el fuego de la fragua cambia de forma tres o cuatro veces por segundo. Con el
    movimiento reducido y de día, no. Su ambiente (fragua, martillo y lima) se sintetiza como los demás, sin la biblioteca de la tabla.
111. **`xtask contenido` avisa si dos retos se llaman igual.** Había una pareja: R02.2 pasa a «El tasador del mercado». Quedan
    fuera los que salen de una misma plantilla y la caja del distrito con su montaje.
112. **`J13` pide elegir qué se exige y qué viene hecho.** Su plantilla trae las tres firmas del *trait* con un `todo!()` dentro y los tres `impl`
    vacíos, porque las pruebas tienen que compilar desde el principio. `usar` recibe `&mut Caja` en las tres herramientas, aunque dos solo
    miren: la insignia pide una sola forma. `J13m` tiene 59 líneas, porque un montaje lleva dentro la solución del escritorio letra por letra.
113. **`derive` y `Copy` se preguntan con «¿Compila?».** E0382 no sirve para «arreglar» un `derive`: la ficha que se ve antes de contestar ya
    dice que el tipo no es `Copy`. Y `elegir_tipo` no sirve con `Vec` ni con `Option`, porque la verificación escribe cada valor con `{}`.
114. **La Torre del Reloj (parada 13)** tiene su plan de 8 pantallas con el minijuego M4, 19 láminas, tres cajas, `J14` y cuatro escenas, con
    decorado, ambiente y música propios. Como en las anteriores, son 12 ranuras suyas y 1, 2 y 2 mezcladas. Su JSON pesa 36,8 KB de 40.
    Cambian los títulos de los ocho retos del temario, porque varios daban la respuesta. En R14.3 y R14.4 se llama a `mas_largo(&plano, &rumor)`,
    sin `as_str()`, y la nota de R14.2 es más corta: así el código cabe en 60 columnas.
115. **La lámina del hilo y los sellos (L17).** Hay dos dibujos. En el margen del código, un hilo de latón une la cinta del resultado con las de sus
    dueños, y una marca dice hasta qué línea puede llegar. Y en la escena `sellos`, la firma va sobre la mesa del Escribano, con una anilla por
    pase: se ponen los tres sellos de uno en uno y se ve qué anilla queda suelta (E0106) o atada a otro hilo. El motor pesa 116,5 KB de 120.
116. **El código de las láminas se lee entero.** Dibujo y código iban a mitades, y una firma con hilos se cortaba a 1280. Ahora la columna del
    código crece hasta el 58 % si alguna línea lo pide, sin dejar el dibujo en menos de 440 px. Vale para todas las paradas.
117. **Láminas propias en la 13 (cambia K96).** La regla pedía un guion propio en todos los N2 y N3 de las paradas 5, 6 y 13. En la Torre faltarían
    dieciséis, unos 6 KB más, y no caben en los 40. Se exige donde lo que cuenta es la cinta: C14.1 y C14.2, y los N3 de C14.3. En los demás se lee
    una firma o un tipo, y usan la lámina de su concepto. En las paradas 5 y 6 no cambia nada.
118. **Los errores sin número.** «Lifetime may not live long enough» no lleva artículo, y sale en R14.8. En los retos se declara como `sintaxis`, que
    es como se llaman todos los que no lo llevan. Por eso su ficha de «Para aprender más» ya no dice que sean solo faltas de escritura.
119. **`J14`.** Su plantilla no puede llevar la firma sin hilos, porque no compila (E0106), y el taller lo exige: trae un `'static` del Palanca, que
    hay que quitar. Una de sus pruebas lee el resultado cuando la palabra ya no está: es la que distingue atar `contenido` de atar los dos.
    `lines()` y `contains` no salen en ningún plan, y los explica la propia plantilla.
120. **Dos cosas para quien escriba láminas.** `xtask contenido` avisa si una línea del código de un guion pasa de 60 columnas. Y si un parámetro se
    llama igual que una variable de fuera, cada cinta se busca por su casillero, y no por el nombre.
121. **La Maqueta (parada 14)** tiene su plan de 8 pantallas, siete láminas, tres cajas, `J15` y cinco escenas, una de ellas secreta, con decorado,
    ambiente y música propios. Como en las anteriores, son 12 ranuras suyas y 1, 2 y 2 mezcladas. Su JSON pesa 33,6 KB de 40. Cambian los títulos de
    los seis retos del temario. En R15.3 las pruebas se llaman `aviso_en_plural` y `aviso_en_singular`, porque con los nombres del temario se veía la
    respuesta. Y R15.4 da por buena también la línea 4: que un hueco se compare consigo mismo se arregla en cualquiera de las dos.
122. **Los retos se prueban con `cargo test`.** `[verificacion]` tiene un campo más, `pruebas`: con `lista`, la salida es la lista de pruebas (`... ok` o
    `... FAILED`, por orden alfabético); con `detalle`, también lo que dice cada una que falla. Valen los mismos tipos de reto de siempre: la lista hace
    de salida del programa. Sin `fn main`, el código sale como `src/lib.rs`; con `ruta = "tests/robo.rs"` y la biblioteca en un `[[archivo]]`, es una
    prueba de las de fuera. Con `se_ve = true`, la salida se enseña con la pregunta. En el plan, el bloque se llama `rust pruebas`. Lo ejecuta el arnés
    del taller, no `libtest`, y no se escriben ni tiempos ni recuentos, que cambian de un equipo a otro.
123. **La lámina de los ensayos (L18)** es una operación nueva, `Ensayo`: la maqueta con un letrero y una luz por prueba. Se encienden en el orden en que
    acaban, que no es el de la lista. Una roja abre el parte de la inspectora, con `left` y `right` letra a letra; una con `should_panic` enseña el
    trozo esperado subrayado dentro del mensaje, o que falta. El motor pesa 117,0 KB de 120.
124. **Escenas secretas.** Una escena con `cuando = { secreta = "bastidores" }` no sale sola: después de abrir esa caja, su título aparece en la ficha del
    distrito, sin anunciarse, y se ve si alguien lo pulsa. Y una escena puede llevar una pregunta dentro, que no gasta fichas ni baja llaves. Así está
    la de `el_palanca_ensaya`. Las insignias que dé salen en un telegrama, como las de leer.
125. **Un error dentro de una macro se dice en la línea que la usa.** Un `assert_eq!` con tipos sin `PartialEq` señalaba una línea de la biblioteca
    estándar. Ahora el taller busca la del código de quien juega, y mejoran diez instantáneas antiguas. Además, cada `#[test]` se cambia por un atributo que
    no hace nada y mide lo mismo (`#[cold]`) en vez de por espacios: así el `use` que propone `rustc` va en el sitio en que iría con `cargo test`.
126. **`J15` no empieza vacía.** En el escritorio, la plantilla trae la primera prueba con `todo!()`: la primera vez que se compila sale una luz roja que se
    puede leer. La tercera chapuza no comprueba el cero, y también para, porque divide entre cero: un `#[should_panic]` a secas no la descubre. En la web,
    y sin el taller, se abre con `J15m`, un montaje como los demás, en vez de la lista de seis aserciones de 2.7.15: se completa una prueba, se dice
    qué luces se encienden y se arregla la última. Cada explicación dice qué chapuza se escaparía sin esa prueba.
127. **Decorado, ambiente y música de la 14.** F14 es el almacén con la maqueta bajo el flexo; de día, la luz entra por la claraboya. El ambiente (almacén
    vacío, goteras y tiza) y la música se sintetizan como los demás, en vez de grabarse. Falta que alguien los escuche.
128. **La Conservera del Muelle (parada 15)** tiene su plan de 8 pantallas, diez láminas, tres cajas, `J16` y cinco escenas, una de ellas secreta, con
    decorado, ambiente y música propios. Son 14 ranuras suyas (4, 5 y 5) y 1, 2 y 2 mezcladas. No lleva la caja blindada que pide la tabla de 1.3: como
    en las paradas 10, 11 y 12, falta su contenido. Su JSON pesa 37,5 KB de 40. Cambian cinco títulos del temario (R16.1, R16.3, R16.5, R16.7 y R16.8),
    que repetían el de una llave o contaban la respuesta. En R16.3 y R16.7 cambian los nombres de dos variables, para
    que `rustfmt` parta las líneas y quepan junto al dibujo: el error de `rustc` sale en la 3 y en la 7. R16.5 se contesta escribiendo, como piden los
    N3. En R16.8 la ficha `sum` es `len`, y con `map` no contaría 4, como dice el temario: no compila (E0614).
129. **La lámina de la cinta (L19)** usa las operaciones que ya había, con dos campos más. `arrancar` lleva `en`, el cartel del carro de `collect`: sin él
    (`en = "?"`) es el E0283. `pasar` lleva `sigue`, para dejar una lata a medio camino: así se ve que la primera recorre todas las estaciones antes de
    que entre la segunda. Si nadie recoge, al final hay un hueco que lo dice. De dónde salen las latas se ve en su tarjeta: con pases de visita, con
    pases de obra o con su llave. Y una *closure* es una ficha en forma de navaja, con lo que usa en el bolsillo. El motor pesa 118,7 KB de 120.
130. **Un reto del Taller puede prohibir palabras.** `[escribir]` tiene un campo más, `sin_palabras = ["for", "while", "loop"]`. En `J16` hace falta: con
    un `for` se pasan todas las pruebas, y el reto es escribirlo como una cadena. Solo se mira el código, no los comentarios ni los textos, y el
    rechazo dice la palabra y la línea. `xtask contenido` exige que el enunciado lo diga y que la solución del Jefe lo cumpla.
131. **`J16` y sus escenas.** Las tres funciones son las de 2.7.16. La plantilla dice además dos cosas que no se adivinan: que salen todos, también quien
    lleva 0, y que en un empate se conserva el orden de llegada. De los ocho impostores, uno ordena al revés y le da la vuelta a la lista: solo lo caza
    la prueba oculta de los empates. En la web, `J16m` tiene tres pasos (`R16.47` a `R16.49`): las dos cuentas cortas, la cadena larga y lo que
    imprime. El atajo «inseguro» del Palanca (1.9.3) es un papel que pone `unsafe`, y el Escribano explica qué permite esa palabra y qué no. La escena
    del primo de Ferro aparece con la caja de las estaciones abierta.
132. **Decorado, ambiente y música de la 15.** F15 es la nave de azulejo, con la caldera, la cinta llena de latas y la etiquetadora bajo
    fluorescentes verdosos; por el portón del muelle se ven la barca y el gato. De día, las naves están abiertas. De los 19 fondos
    quedan `Fbanco` y `Fepi`. El ambiente y la música se sintetizan como los demás, y falta que alguien los escuche. `comprobar.mjs --solo p15` mira
    los de un solo lugar en unos 20 segundos.
133. **El Banco Central** tiene su plan de 8 pantallas con seis preguntas (`PF1.11` a `PF1.16`), las seis fases y siete escenas, dos de ellas secretas y una
    en otra parada. En `distrito.toml`, las cinco primeras son una lista `[[fases]]`, y la sexta es la caja del distrito. Cada una se puede escribir en el
    taller (`PF1` a `PF6`) o montar por piezas (`PF1m` a `PF6m`), y abre lo mismo. Los 24 pasos de los montajes se llaman `PF1.1` a `PF6.3`. Su JSON pesa
    39,8 KB de 40.
134. **Una fase usa lo que se escribió en las de antes.** Un `[[archivo]]` puede llevar `de = "PF1"` en vez de contenido: en el taller sale el que haya
    escrito quien juega, o el del Jefe si no lo ha escrito, y el comprobador usa siempre el del Jefe. Un programa de una fase puede tener hasta 75 líneas
    por archivo, y sus pruebas no cuentan. `[verificacion]` lleva tres campos más, `argumentos`, `entorno` y `codigo_de_salida`: acabar con el código que
    se declara es acabar bien. En un montaje, cada paso puede ejecutarse con datos distintos, pero el programa es el mismo en todos.
135. **La cerradura de `PF6`.** El proyecto se llama `cerradura` en las dos versiones, y `src/main.rs` la usa por ese nombre (`use cerradura::caja::Caja`). Los
    mensajes son `sobra 'a'`, `se repite 4`, `son 3 y hay 2` y `sin intentos`. Las pruebas ocultas de `PF3` no piden la frase exacta: miran que lleve el
    dato. En la web, el atraco final no se juega con la cerradura de referencia, como decían 1.11.5 y 2.8: es el último paso, `PF6.3`, donde se escribe lo que
    contesta la cerradura a cuatro líneas que manda el juego. Es lo mismo visto desde dentro, y se corrige igual que los demás retos.
136. **La cámara se abre al terminar todas las fases que están delante de ella**, y no con una caja concreta. Hay un momento más para las escenas,
    `cuando = "secreta_tras_el_final"`: una secreta de cualquier parada que solo aparece con el Banco terminado. Una escena de una parada no puede depender
    de la caja de otra, y por eso hacía falta.
137. **Pantallas del final.** En el Banco no se habla de cajas, sino de fases: en la ficha, en el plano, en el resumen y en el taller. La apertura de la cámara
    es la puerta redonda de la portada, con lo que lleva grabado cada pestillo. Dura 2,6 segundos, como las demás. Con las animaciones quitadas se queda abierta hasta
    que se pide seguir, porque hay quince nombres que leer. Su escena es la única que pregunta antes de saltarse. Tras el epílogo salen los
    créditos y, desde entonces, el menú de la portada es el de las noches libres. Tres cosas no son como se planeó: la puerta es un SVG de unos pocos KB y no una
    secuencia de 36 fotogramas (`ART-S04`), la ruta es `/distrito/banco`, como en las demás paradas, y las estrellas de oficio se dicen con el rango (en el resumen y en el expediente), pero el carné dibujado de 4.8.4 está sin hacer.
138. **Decorado, ambiente y música del final.** Fbanco tiene dos vistas en un solo fondo, el vestíbulo y la cámara, y Fepi es la ciudad al amanecer. Con
    ellos están los 19. El Banco lleva dos músicas: la del vestíbulo, «El golpe del siglo» con toda la orquesta, y la de la cámara, un piano solo a menos de la mitad de
    velocidad. Suena mientras dura esa escena, y después vuelve la otra. Falta que alguien las escuche. El presupuesto de audio cuenta el Banco como una parada más.
139. **El JSON lleva solo lo que se enseña.** En los retos de completar huecos y de ordenar líneas, lo que contesta el Escribano a cada respuesta mala viajaba
    entero, y ninguna pantalla lo usaba: se dice por qué falla, no su salida. `xtask contenido` lo sigue comprobando con `rustc`, pero ya no lo escribe. Con eso, La
    Jefatura bajó de 40,3 a 38,0 KB, y el Banco, de 42,2 a 39,8.
140. **Ordenar un programa largo.** En T05, los programas con líneas puestas dicen dónde cae la siguiente. Las funciones de arriba y de abajo en las que no hay
    nada que colocar empiezan plegadas si suman 8 líneas o más, y las líneas sueltas acompañan al bajar por la página. La sangría cuenta también
    paréntesis, corchetes y las llamadas que siguen debajo (`.collect()`). Los demás archivos de una fase se pliegan si entre todos pasan de 20 líneas.
