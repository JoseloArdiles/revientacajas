# Propuesta de arquitectura A: Rust de punta a punta con interfaz web

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> Sección del plan maestro de **Revientacajas: el golpe del siglo**, versión gráfica para aprender Rust jugando.
>
> Esta sección defiende una de las tres arquitecturas candidatas: **toda la aplicación en Rust, compilada a WebAssembly, con la interfaz dibujada en HTML, CSS y SVG**, más una versión de escritorio que compila código Rust real. Las otras dos candidatas son (B) el motor de videojuegos Bevy y (C) un híbrido con interfaz en TypeScript y núcleo Rust en WASM.
>
> La defensa es honesta: cada punto fuerte va acompañado de su coste, y la sección 7 enumera las debilidades sin maquillaje.
>
> Versiones comprobadas el **16 de diciembre de 2026** contra la API de crates.io, el registro de npm y las páginas de versiones de GitHub. Lo que no se pudo comprobar está marcado como **[a verificar]** y lo que es una estimación, como **[estimación]**.

---

## Índice

0. [Resumen en un minuto](#0-resumen-en-un-minuto)
1. [La propuesta y por qué encaja](#1-la-propuesta-y-por-qué-encaja)
2. [Leptos frente a Dioxus: evaluación y elección](#2-leptos-frente-a-dioxus-evaluación-y-elección)
3. [Stack concreto y estructura del proyecto](#3-stack-concreto-y-estructura-del-proyecto)
4. [Cómo cumple cada requisito](#4-cómo-cumple-cada-requisito)
5. [Despliegue y CI](#5-despliegue-y-ci)
6. [Experiencia de desarrollo](#6-experiencia-de-desarrollo)
7. [Riesgos y debilidades](#7-riesgos-y-debilidades)
8. [Autoevaluación](#8-autoevaluación)
9. [Fase 0: prototipo de validación](#9-fase-0-prototipo-de-validación)
10. [Registro de verificación](#10-registro-de-verificación)
11. [Fuentes](#11-fuentes)

---

## 0. Resumen en un minuto

| Pregunta | Respuesta corta |
|---|---|
| ¿Qué es? | Un solo lenguaje, Rust, en todas las capas: lógica del juego, motor de retos, visualizaciones didácticas, interfaz, app de escritorio y hasta el proxy opcional en Cloudflare. |
| ¿Con qué se dibuja la interfaz? | HTML, CSS y SVG reales, generados por **Leptos 0.8** (modo CSR, compilado a `wasm32-unknown-unknown` con **Trunk 0.22**). |
| ¿Por qué Leptos y no Dioxus? | El **mismo archivo `.wasm`** funciona igual en el navegador y dentro de la ventana de escritorio; acceso directo a las APIs del navegador (animaciones, audio, SVG) sin pasar por un canal intermedio; reactividad fina, ideal para animar paso a paso; WASM más pequeño; más utilidades web maduras. Dioxus gana en recarga en caliente y en tener una sola herramienta; queda como plan B. |
| ¿Y el escritorio? | **Tauri 2.13** envuelve el mismo frontend y añade un «taller» nativo: compila el código del jugador con `rustc` hacia `wasm32-wasip1` y lo ejecuta dentro de **wasmtime 51** con límites de memoria, tiempo y salida. |
| ¿Se compila código en la web? | **No en v1.** Se usan retos de montaje, huecos y predicción. El Rust Playground oficial queda como opción con consentimiento del jugador, a través de un Worker con límites, y solo si sus mantenedores lo aprueban. |
| ¿Dónde se publica? | Web estática en **Cloudflare Workers (modo solo archivos)**; instalador de Windows (NSIS y MSI) generado en GitHub Actions. |
| Lo que más gana | Valor pedagógico (el juego entero es un ejemplo de Rust que el jugador puede leer y modificar), accesibilidad (DOM real), tipos compartidos sin duplicar entre web, escritorio y contenido. |
| Lo que más cuesta | Velocidad de desarrollo (compilación y recarga en caliente limitada), algo de JavaScript inevitable (el editor CodeMirror) y 3D en tiempo real débil (se compensa con renders de Blender). |

---

## 1. La propuesta y por qué encaja

### 1.1 Qué es

Un *workspace* de Cargo con varias piezas:

- **Crates puros** (sin interfaz, probados con `cargo test` en nativo): modelo de retos y evaluador, motor de las visualizaciones de memoria, resaltador de sintaxis de Rust, progreso, logros y ajustes.
- **`app/`**: la interfaz en Leptos. Se compila a WebAssembly y se sirve como sitio estático.
- **`escritorio/`**: una app Tauri 2 que carga exactamente el mismo `dist/` de la web dentro de WebView2 y añade comandos nativos (compilar y ejecutar código, guardar en disco).
- **`contenido/`**: niveles, retos, briefings y guiones de animación escritos en RON (*Rusty Object Notation*), validados en CI con el compilador real.
- **`arte/`**: fuentes de Blender e Inkscape y los scripts que generan los sprites.

```mermaid
flowchart TB
  subgraph CONT["contenido/ (RON, validado en CI con rustc real)"]
    N["niveles y retos"]
    G["guiones de visualización"]
    L["logros y diccionario de errores"]
  end
  subgraph NUC["crates/ (Rust puro, sin UI)"]
    RT["retos: modelo y evaluador"]
    ME["memoria: escenas, guiones, mini comprobador de préstamos"]
    RS["resaltador: tokenizador de Rust"]
    NU["nucleo: progreso, ajustes, logros, tipos compartidos"]
  end
  subgraph APP["app/ Leptos CSR a wasm32-unknown-unknown"]
    UI["pantallas y componentes"]
    VIS["visualizaciones SVG"]
    ED["editor: lectura en Rust + CodeMirror 6 diferido"]
    AU["audio con Web Audio"]
    AL["almacén: localStorage o Tauri"]
  end
  subgraph WEB["Navegador"]
    CF["Cloudflare Workers, archivos estáticos"]
    PX["Worker proxy opcional al Playground (workers-rs)"]
  end
  subgraph ESC["escritorio/ Tauri 2 en Windows"]
    TA["taller: rustc a wasm32-wasip1"]
    WT["wasmtime: ejecución aislada"]
    ST["guardado en disco"]
  end
  CONT --> NUC --> APP
  APP -->|"mismo .wasm"| CF
  APP -->|"mismo .wasm dentro de WebView2"| ESC
  ED -.->|"invoke"| TA --> WT
  ED -.->|"opcional, con consentimiento"| PX
```

### 1.2 Por qué encaja con un juego para APRENDER Rust con interfaz rica

1. **El juego es su propio libro de texto.** Todo lo que el jugador ve está escrito en Rust idiomático y comentado en español, igual que el juego de terminal actual (`src/estilo.rs`, `src/caja.rs`). Esto permite algo que las otras dos arquitecturas no pueden ofrecer igual: retos llamados **«Expedientes del código»** que muestran fragmentos reales del propio juego («este `match` decide qué logro te acaban de dar: ¿qué pasa si añadimos una variante?») y un botón **«Ver cómo está hecho»** en cada pantalla que enlaza al archivo exacto en GitHub. Al terminar el temario, el jugador puede abrir el proyecto y entender casi todo, como promete hoy el README.
2. **La interfaz rica sale del navegador, no de reinventarla.** HTML, CSS y SVG ya resuelven tipografía, texto largo en español con acentos y saltos de línea correctos, formularios, foco de teclado, lectores de pantalla, temas con variables CSS, animaciones aceleradas por GPU y diseño adaptable. Un juego que es sobre todo lectura, código y diagramas necesita exactamente eso.
3. **Las visualizaciones didácticas son datos, y Rust es bueno con datos.** La memoria (pila, montón, llaves de propiedad, pases de préstamo) se modela como un tipo `Escena` en un crate puro, con un mini comprobador de préstamos que lanza los mismos códigos de error que `rustc` (E0382, E0499, E0502, E0505, E0597). La interfaz solo dibuja escenas. Eso hace las animaciones comprobables con pruebas, y el CI puede verificar que la animación dice lo mismo que el compilador real.
4. **Un solo modelo de tipos de punta a punta.** El `struct` que describe un reto es el mismo en el validador de CI, en la web, en el backend de escritorio y en el proxy. Si cambias un campo, el compilador te avisa en todos los sitios. Con un frontend en TypeScript, esa frontera se duplica a mano o con generadores.
5. **Web y escritorio con una sola interfaz.** Tauri carga el mismo `dist/` que se publica en la web. El escritorio solo añade capacidades (compilar código real), no otra interfaz que mantener.

### 1.3 Qué no es (expectativas honestas)

- **No es 100 % sin JavaScript.** Hay tres piezas pequeñas de JS: el pegamento que genera `wasm-bindgen` (automático), un script de 15 líneas que aplica el tema antes de que cargue el WASM (para evitar el destello de color) y el editor CodeMirror 6, que es una biblioteca JS empaquetada y cargada solo cuando hace falta. Calculo que el código JS escrito a mano no pasará de 150 líneas **[estimación]**.
- **No es un motor de videojuegos.** No hay bucle de juego a 60 fps, ni físicas, ni escena 3D en tiempo real. Para este juego (retos, diagramas, menús) no hace falta. Para «sensación de juego» se usan animaciones CSS y de la Web Animations API, sprites renderizados en Blender y sonido.
- **No es la opción más rápida de construir.** Un frontend en TypeScript con Vite itera más deprisa. Esta propuesta cambia velocidad de desarrollo por coherencia y valor pedagógico.

---

## 2. Leptos frente a Dioxus: evaluación y elección

### 2.1 Estado comprobado (diciembre de 2026)

| | Leptos | Dioxus |
|---|---|---|
| Última estable | **0.8.23** (31-oct-2026) | **0.7.10** (crates, 27-nov-2026); CLI `dx` **0.7.12** (10-dic-2026) |
| Siguiente | **0.9.0-rc2** (4-dic-2026). Las notas de la rc0 dicen que 0.9 será «mayormente compatible» con el código de las aplicaciones. Un proyecto que la probó informó de que su WASM creció 2 KB. | **0.8.0-alpha.4** (27-nov-2026), con cambios incompatibles (por ejemplo `Key::Enter` pasa a `Key::Named(NamedKey::Enter)`; `new_window` ya no recibe un `VirtualDom`). |
| Modelo | Reactividad fina con señales, sin DOM virtual (parecido a SolidJS). | DOM virtual con señales y hooks (parecido a React). |
| Escritorio | A través de Tauri (guía oficial de Tauri 2 para Leptos con Trunk). | Propio: `dioxus-desktop` sobre wry y tao (las mismas bibliotecas que usa Tauri). |
| Recarga en caliente | Trunk recompila y recarga la página. Existe un ejemplo de *hot-patching* con `dx serve --hot-patch --platform web`, pero el propio repositorio lo llama «experimento/prueba de concepto» y reinicia el estado de las señales en cada parche. | `dx serve` aplica parches de código Rust en caliente (Subsecond) desde 0.7, además de recargar el marcado de `rsx!`. |

### 2.2 Comparación por criterio para ESTE juego

| Criterio | Leptos 0.8 + Trunk + Tauri 2 | Dioxus 0.7 (web + desktop) | Gana |
|---|---|---|---|
| Paridad web/escritorio | El mismo `.wasm` corre en el navegador y en WebView2. Un error que ves en la web es el mismo que verás en el escritorio. | El mismo código fuente, pero en escritorio el Rust corre **nativo** y el DOM vive en el webview; cada evento y cada cambio cruzan un canal IPC. Hay que separar con `cfg` el código que usa `web-sys`. | **Leptos** |
| Acceso a APIs del navegador (Web Animations, Web Audio, SVG, `matchMedia`) | `web-sys` directo en ambos destinos. | `web-sys` solo en web; en escritorio, vía `document::eval` con JavaScript en cadenas de texto. | **Leptos** |
| Animaciones paso a paso de la memoria | Cada señal actualiza solo el atributo que depende de ella; ideal para mover una llave sin recalcular nada más. | El DOM virtual compara el árbol; con pocas decenas de nodos no se nota, pero en escritorio cada actualización cruza el IPC. | Leptos (ligeramente) |
| Tamaño del WASM | Menor. Un banco de pruebas de agosto de 2026 midió 86 KB frente a 210 KB comprimidos en la misma app; otras fuentes dan rangos más próximos (100–280 KB frente a 120–300 KB). | Mayor. | **Leptos** |
| Recarga en caliente | Recompilar y recargar (varios segundos) **[estimación]**; el estado se pierde salvo que lo guardemos. | Parches de Rust en menos de un segundo según varias fuentes, sin perder estado. | **Dioxus, claramente** |
| Herramientas | Dos: `trunk` y `tauri-cli`. | Una: `dx` (servidor, recarga y empaquetado MSI/NSIS). | **Dioxus** |
| Utilidades web | `leptos-use` 0.20 (modo de color, movimiento reducido, almacenamiento, observadores), `leptos_animate` 0.1.15 (FLIP y transiciones de entrada y salida), router maduro. | `dioxus-sdk`, menos utilidades. | **Leptos** |
| Editor de código (CodeMirror 6) | `wasm-bindgen` + un ESM empaquetado. Hay al menos un proyecto público Tauri 2 + Leptos + CodeMirror 6 funcionando con este patrón. | Existe `dioxus_codemirror` 0.3.1 para web; en escritorio habría que ir por `eval`. | Leptos (ligeramente) |
| Seguridad del escritorio | Tauri tiene un sistema de **capacidades**: el frontend solo puede llamar a los comandos que declaras, con permisos por ventana. | El código nativo es la propia app; no hay una frontera equivalente entre interfaz y sistema. | **Leptos + Tauri** |
| Estabilidad próxima | 0.9 en RC, «mayormente compatible». | 0.8 en alfa con cambios incompatibles. | Leptos |
| Sintaxis para principiantes | `view!` parecido a HTML: se puede copiar marcado y CSS de cualquier referencia. | `rsx!` con sintaxis tipo Rust, formateable con `dx fmt`. | Empate (cuestión de gusto) |
| Accesibilidad | DOM real. | DOM real (en el webview). | Empate |
| Móvil futuro | Tauri 2 compila a Android e iOS. | Dioxus mobile. | Empate |

### 2.3 Decisión: **Leptos 0.8 (CSR) + Trunk + Tauri 2**

El argumento decisivo es la **paridad**: este juego vive de animaciones, audio y un editor de código que usan APIs del navegador. Con Leptos dentro de Tauri, el escritorio es literalmente la web más un taller nativo; no hay dos caminos de ejecución que mantener ni código JS en cadenas de texto. Las ventajas de Dioxus (recarga en caliente y una sola herramienta) son reales y se notan en el día a día, pero se pueden compensar con prácticas de desarrollo (sección 6.2), mientras que la falta de paridad no se compensa.

Por qué **0.8.23 y no 0.9-rc**: `leptos-use` 0.20, `leptos_animate` 0.1.15 y `leptos_i18n` 0.6.4 dependen de `leptos ^0.8`. Arrancar en 0.9-rc obligaría a renunciar a ellos. La migración a 0.9 se hace en una rama cuando salga la estable y el ecosistema la siga; una ventaja anunciada de 0.9 es que las señales se pueden llamar como funciones en Rust estable (`botin()` en vez de `botin.get()`), más amable para principiantes.

### 2.4 Cuándo cambiaría de opinión (plan B: Dioxus 0.7)

Cambiaría a Dioxus si en la fase 0 (sección 9) ocurre alguna de estas cosas:

1. La recompilación incremental de la app supera los **20 segundos** de forma habitual en el PC del usuario y frena el trabajo de diseño.
2. Se decide publicar pronto en móvil como app nativa y se prefiere una sola herramienta.
3. La migración a Leptos 0.9 deja sin soporte durante meses a las bibliotecas de las que dependemos.

El coste del cambio está acotado: los crates `nucleo`, `retos`, `memoria` y `resaltador`, y todo `contenido/`, no dependen del framework. Solo se reescribe `app/`.

### 2.5 Otras opciones descartadas dentro de «Rust + web»

- **Yew**: más antiguo, DOM virtual, menos actividad que Leptos y Dioxus.
- **Sycamore**: reactividad fina como Leptos, pero comunidad y ecosistema más pequeños.
- **egui (eframe)**: pinta en un `<canvas>`; muy cómodo para herramientas, pero el texto largo en español, la tipografía cuidada y la accesibilidad en web quedan por debajo del DOM. Se parece más a la opción Bevy que a esta.
- **Thaw (biblioteca de componentes)**: su versión estable 0.4.8 depende de `leptos ^0.7`. Además, una biblioteca de componentes genérica choca con la identidad visual propia que pide el diseño. Construimos nuestros componentes.

---

## 3. Stack concreto y estructura del proyecto

### 3.1 Crates de Rust (versiones estables comprobadas el 16-12-2026)

| Crate | Versión | Dónde | Para qué |
|---|---|---|---|
| `leptos` | 0.8.23 (feature `csr`) | app | Interfaz reactiva |
| `leptos_router` | 0.8.17 | app | Rutas: título, mapa, nivel, reto, expediente, ajustes |
| `leptos_meta` | 0.8.7 | app | `<title>` y metadatos por pantalla |
| `leptos-use-color-mode`, `leptos-use-preferences`, `leptos-use-storage`… | 0.20.x | app | Modo de color, `prefers-reduced-motion`, `prefers-contrast`, almacenamiento. En 0.20 las funciones se movieron a sub-crates y el crate paraguas `leptos-use` las reexporta marcadas como obsoletas; dependemos de los sub-crates directamente. |
| `leptos_animate` | 0.1.15 | app | Animaciones FLIP y de entrada y salida en listas (por ejemplo un `Vec` que crece) |
| `wasm-bindgen` | 0.2.130 | app | Puente con JavaScript |
| `wasm-bindgen-futures` | 0.4.80 | app | Esperar promesas (animaciones, `fetch`, Tauri) con `async`/`await` |
| `web-sys`, `js-sys` | 0.3.107 | app | APIs del navegador: Web Animations, Web Audio, Storage, `Intl` |
| `console_error_panic_hook` | 0.1.7 | app | Mostrar los `panic!` en la consola del navegador (crate antiguo pero estable) |
| `serde` | 1.0.230 | todos | Serialización de partidas, retos y mensajes con Tauri |
| `serde_json` | 1.0.157 | app, escritorio | Partida guardada, diagnósticos JSON de `rustc` |
| `ron` | 0.12.3 | herramientas, (app en desarrollo) | Formato de autoría del contenido |
| `postcard` | 1.2.0 | app | Contenido precompilado y compacto por nivel en la versión publicada (opcional, ver 4.14) |
| `similar` | 3.3.0 | retos | Diferencias entre la salida esperada y la del jugador |
| `tauri` | 2.13.1 | escritorio | App de escritorio |
| `tauri-build` | 2.8.1 | escritorio | Compilación de la app de escritorio |
| `tauri-plugin-store` | 2.5.1 | escritorio | Partida y ajustes en un archivo JSON en `%APPDATA%` |
| `tauri-plugin-dialog` | 2.9.0 | escritorio | Exportar e importar la partida a un archivo |
| `tauri-plugin-updater` | 2.14.1 | escritorio | Actualizaciones firmadas desde GitHub Releases |
| `wasmtime`, `wasmtime-wasi` | 51.0.1 | escritorio | Ejecutar el programa del jugador en una caja de arena |
| `tempfile` | 3.27.0 | escritorio | Carpeta temporal por compilación |
| `process-wrap` | 11.1.0 | escritorio | Lanzar `rustc` dentro de un *Job Object* de Windows (matar el árbol de procesos, límite de tiempo) |
| `ansi-to-html` | 0.2.4 | escritorio | Mostrar los errores de `rustc` con sus colores originales |
| `worker` | 0.9.0 | proxy (opcional) | Worker de Cloudflare escrito en Rust (workers-rs) |
| `image` | 0.25.10 | herramientas | Empaquetar los fotogramas de Blender en hojas de sprites |
| `usvg` | 0.51.0 | herramientas | Limpiar y normalizar los SVG exportados de Inkscape |
| `insta` | 1.49.0 | pruebas | Instantáneas de disposiciones de escenas y de evaluaciones |
| `proptest` | 1.12.0 | pruebas | Propiedades del mini comprobador de préstamos |
| `wasm-bindgen-test` | 0.3.80 | pruebas | Pruebas que necesitan un navegador |

Descartados a propósito: `leptos_i18n` 0.6.4 (depende de `leptos-use ^0.19`, lo que duplicaría `leptos-use` en el WASM; además el juego es solo en español, ver 4.12), `thaw` (ver 2.5), `syn` dentro del WASM (demasiado peso; se usa solo en las herramientas de CI) y `rand` en el WASM (para el azar del juego basta `js_sys::Math::random` detrás de un trait `FuenteAzar`, que en las pruebas se sustituye por una semilla fija).

### 3.2 Paquetes de npm (solo editor y pruebas)

| Paquete | Versión | Para qué |
|---|---|---|
| `@codemirror/view` | 6.44.3 | Editor del taller |
| `@codemirror/state` | 6.7.6 | Editor del taller |
| `@codemirror/lang-rust` | 6.0.2 (gramática `@lezer/rust` 1.0.3) | Resaltado de Rust en el editor |
| `@codemirror/lint` | 6.9.8 | Subrayar los errores del compilador en el código |
| `@codemirror/autocomplete` | 6.20.4 | Cerrar paréntesis y comillas, sugerencias simples |
| `esbuild` | 0.28.2 | Empaquetar CodeMirror en un solo ESM sin importaciones de npm |
| `@playwright/test` | 1.66.0 | Pruebas de extremo a extremo en CI |
| `@axe-core/playwright` | 4.14.1 | Auditoría automática de accesibilidad |
| `wrangler` | 4.173.1 | Publicar en Cloudflare |

Node 24, ya instalado en el equipo del usuario, solo se usa para esto. El jugador nunca necesita Node.

### 3.3 Herramientas de compilación

| Herramienta | Versión | Uso |
|---|---|---|
| Rust | 1.100 estable (instalado) | Todo |
| Targets nuevos | `wasm32-unknown-unknown`, `wasm32-wasip1` | La app web y los programas del jugador en el taller |
| `trunk` | 0.22.2 | Servidor de desarrollo, compilación WASM, `wasm-opt`, hashes en nombres de archivo |
| `tauri-cli` (`cargo tauri`) | 2.13.1 (también como `@tauri-apps/cli` 2.13.1 en npm) | Desarrollo y empaquetado del escritorio |
| `cargo-binstall` | 1.30.0 | Instalar las anteriores ya compiladas (minutos en vez de decenas de minutos) |
| Blender | 5.2 (instalado) | Renders de cajas fuertes, puertas y diales |
| Inkscape | instalado | Ilustraciones, iconos e insignias en SVG |
| `cargo-leptos` | 0.3.13 | **No se usa**: es para el modo con servidor (SSR). La división del WASM en trozos (`#[lazy]`) solo funciona con él, no con Trunk; lo asumimos (ver 4.14). |

Preparación del equipo del usuario (una sola vez):

```powershell
rustup target add wasm32-unknown-unknown wasm32-wasip1
cargo install cargo-binstall --locked
cargo binstall trunk@0.22.2 tauri-cli@2.13.1
# Sin binstall también vale, pero tarda bastante más:
# cargo install trunk --version 0.22.2 --locked
# cargo install tauri-cli --version "^2.13" --locked
```

Consejos específicos de Windows 11 que aceleran mucho la compilación: excluir la carpeta `target/` del análisis en tiempo real de Microsoft Defender y, si se quiere ir más allá, mover el proyecto a una **Unidad de desarrollo** (Dev Drive, ReFS).

### 3.4 Estructura de carpetas propuesta

```text
revientacajas/
├─ Cargo.toml                    # workspace (resolver 3, edition 2024)
├─ rust-toolchain.toml           # canal 1.100 + targets wasm32-unknown-unknown y wasm32-wasip1
├─ README.md                     # se conserva; enlaza a la ruta de aprendizaje
├─ CONTRIBUIR.md                 # escalera de contribución (ver 6.5)
│
├─ crates/                       # Rust puro, sin interfaz: lo primero que lee quien quiera contribuir
│  ├─ nucleo/                    # Partida, Ajustes, Logro, Evento, ids, tipos compartidos con Tauri
│  │  └─ src/{lib.rs, partida.rs, ajustes.rs, logros.rs, eventos.rs, migraciones.rs}
│  ├─ retos/                     # Reto, Respuesta, Veredicto, evaluador, carga de contenido
│  │  └─ src/{lib.rs, modelo.rs, evaluar.rs, huecos.rs, salida.rs, malentendidos.rs}
│  ├─ memoria/                   # Escena, Operacion, Guion, mini comprobador de préstamos, disposición
│  │  └─ src/{lib.rs, escena.rs, operaciones.rs, prestamos.rs, disponer.rs}
│  ├─ resaltador/                # tokenizador de Rust escrito a mano (resaltado + comparar respuestas)
│  ├─ juego_clasico/             # la mecánica actual de código secreto con pistas #, ~ y . (reutilizada)
│  └─ taller/                    # solo escritorio: rustc a wasm32-wasip1 + wasmtime + arnés de pruebas
│
├─ app/                          # Leptos CSR, compila a wasm32-unknown-unknown
│  ├─ Cargo.toml
│  ├─ index.html                 # directivas de Trunk, pantalla de carga solo con CSS
│  ├─ Trunk.toml
│  ├─ src/
│  │  ├─ main.rs                 # mount_to_body
│  │  ├─ app.rs                  # rutas y contexto global (partida, ajustes, audio)
│  │  ├─ rutas/                  # titulo.rs, mapa.rs, briefing.rs, caja.rs, expediente.rs, ajustes.rs, taller.rs
│  │  ├─ componentes/            # boton.rs, dial.rs, barra_botin.rs, medidor_alarma.rs, aviso_logro.rs, dialogo.rs
│  │  ├─ visual/                 # edificio.rs (pila y montón), turnos.rs (lifetimes), controles.rs
│  │  ├─ codigo/                 # codigo_leible.rs (Rust puro), editor_taller.rs (CodeMirror)
│  │  ├─ plataforma/             # almacen.rs, escritorio.rs (invoke de Tauri), audio.rs, tema.rs
│  │  └─ textos.rs               # textos de interfaz y plurales en español
│  ├─ estilos/                   # tokens.css, base.css, materiales.css, pantallas/*.css
│  ├─ js/
│  │  ├─ tema-inicial.js         # aplica data-tema antes de pintar (unas 15 líneas)
│  │  └─ editor/                 # package.json, editor.ts, construir.mjs (esbuild), dist/editor.js
│  └─ public/                    # fuentes woff2, sprites, renders, audio, favicon
│
├─ escritorio/                   # Tauri 2
│  ├─ Cargo.toml
│  ├─ tauri.conf.json
│  ├─ capabilities/predeterminada.json
│  ├─ icons/
│  └─ src/{main.rs, comandos.rs}
│
├─ contenido/                    # la parte que más crecerá; editable sin tocar código
│  ├─ niveles/01_variables.ron … 14_traits.ron
│  ├─ guiones/mover_string.ron, prestamo_exclusivo.ron, …
│  ├─ logros.ron
│  └─ errores_compilador.ron     # explicación en español por código de error (E0382, E0499…)
│
├─ arte/
│  ├─ blender/                   # cajas.blend, puerta_boveda.blend
│  ├─ inkscape/                  # ciudad.svg, insignias.svg, iconos.svg
│  └─ scripts/render_secuencias.py
│
├─ herramientas/xtask/           # cargo xtask verificar-retos | empaquetar-sprites | presupuesto
├─ proxy/                        # opcional: Worker en Rust hacia el Rust Playground
├─ deploy/                       # el actual (VM de Oracle y ttyd) + wrangler.jsonc + _headers
├─ .github/workflows/            # ci.yml, web.yml, escritorio.yml
│
├─ src/                          # el juego de terminal actual, intacto (modo clásico)
└─ examples/                     # las 14 etapas, intactas: siguen siendo la ruta de lectura
```

Reglas de dependencias, comprobadas en CI con `cargo tree`:

```mermaid
flowchart LR
  nucleo --> retos
  nucleo --> memoria
  resaltador --> retos
  retos --> app
  memoria --> app
  nucleo --> app
  nucleo --> taller --> escritorio
  retos --> xtask
  memoria --> xtask
  nucleo --> proxy
```

- `nucleo`, `retos`, `memoria` y `resaltador` **no dependen** de `leptos`, `web-sys` ni `tauri`. Se prueban en nativo en segundos.
- `app` no depende de `tauri`: habla con el escritorio mediante `invoke` y tipos de `nucleo`.
- El juego de terminal (`src/`) y las etapas (`examples/`) no se tocan. El crate `juego_clasico` copia y adapta la lógica de `caja.rs` para la mecánica de código secreto si el diseño de juego decide conservarla.

### 3.5 Fragmentos de configuración clave

`Cargo.toml` del workspace:

```toml
[workspace]
resolver = "3"
members = ["crates/*", "app", "escritorio", "herramientas/xtask"]
# `cargo test` a secas prueba solo lo rápido y nativo:
default-members = ["crates/nucleo", "crates/retos", "crates/memoria", "crates/resaltador"]

[workspace.package]
edition = "2024"
rust-version = "1.100"

[workspace.dependencies]
leptos = { version = "0.8.23", features = ["csr"] }
leptos_router = "0.8.17"
leptos_meta = "0.8.7"
serde = { version = "1.0.230", features = ["derive"] }
ron = "0.12.3"

[profile.release]
lto = true
codegen-units = 1
panic = "abort"

# La app web se optimiza por tamaño; el escritorio, por velocidad.
[profile.release.package.app]
opt-level = "z"

# En desarrollo, las dependencias optimizadas hacen la app más fluida sin frenar
# la recompilación de nuestro código.
[profile.dev.package."*"]
opt-level = 2
```

`app/Trunk.toml`:

```toml
[build]
target = "index.html"
dist = "dist"

[watch]
ignore = ["../escritorio", "../arte", "js/editor/node_modules"]

[serve]
port = 1420
open = false
ws_protocol = "ws"

# Empaqueta CodeMirror en un único ESM sin importaciones de npm antes de compilar.
[[hooks]]
stage = "pre_build"
command = "node"
command_arguments = ["js/editor/construir.mjs"]
```

`app/index.html` (resumen):

```html
<!doctype html>
<html lang="es" data-tema="noche">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>Revientacajas: el golpe del siglo</title>
  <script src="/tema-inicial.js"></script>   <!-- evita el destello de tema -->
  <link data-trunk rel="copy-file" href="js/tema-inicial.js">
  <link data-trunk rel="copy-file" href="public/_headers">   <!-- cabeceras para Cloudflare -->
  <link data-trunk rel="css" href="estilos/principal.css">
  <link data-trunk rel="copy-dir" href="public/fuentes">
  <link data-trunk rel="copy-dir" href="public/sprites">
  <link data-trunk rel="copy-dir" href="js/editor/dist">
  <link data-trunk rel="rust" data-bin="app" data-wasm-opt="z">
</head>
<body>
  <!-- Pantalla de carga hecha solo con HTML y CSS: se ve antes de que llegue el WASM -->
  <main id="carga" aria-busy="true">
    <p>Forzando la cerradura del juego…</p>
    <div class="ganzua" aria-hidden="true"></div>
  </main>
</body>
</html>
```

`escritorio/tauri.conf.json` (resumen):

```json
{
  "productName": "Revientacajas",
  "identifier": "online.joseardiles.revientacajas",
  "build": {
    "beforeDevCommand": { "script": "trunk serve", "cwd": "../app" },
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": { "script": "trunk build --release", "cwd": "../app" },
    "frontendDist": "../app/dist"
  },
  "app": {
    "withGlobalTauri": true,
    "security": {
      "csp": "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; img-src 'self' data:; media-src 'self'; connect-src 'self' ipc: http://ipc.localhost"
    }
  },
  "bundle": {
    "active": true,
    "targets": ["nsis", "msi"],
    "windows": {
      "webviewInstallMode": { "type": "downloadBootstrapper" },
      "nsis": { "installMode": "currentUser" }
    }
  }
}
```

La guía oficial de Tauri 2 para Leptos usa exactamente este esquema (Trunk en el puerto 1420, `ws_protocol = "ws"`, `withGlobalTauri: true`); la propia guía avisa de que se escribió para Leptos 0.6, así que la fase 0 confirma que sigue valiendo con 0.8 **[a verificar]**. Las rutas relativas de `cwd` se resuelven desde la carpeta de Tauri, según la documentación de desarrollo de Tauri.

Un componente de ejemplo, para que se vea el estilo del código (comentado como el juego actual):

```rust
use leptos::prelude::*;

/// La barra de botín del nivel: cuántos lingotes llevas de los que hay.
///
/// `Signal<u32>` es un valor que puede cambiar: cuando cambia, Leptos
/// actualiza SOLO las partes de la página que lo leen (el ancho de la
/// barra y el texto), nada más.
#[component]
pub fn BarraBotin(actual: Signal<u32>, objetivo: u32) -> impl IntoView {
    // `move ||` crea una closure que Leptos vuelve a ejecutar cuando
    // `actual` cambia. `.max(1)` evita dividir entre cero.
    let porcentaje = move || (actual.get() * 100 / objetivo.max(1)).min(100);

    view! {
        <div class="barra-botin">
            <div
                class="barra-botin__carril"
                role="progressbar"
                aria-label="Botín de este nivel"
                aria-valuemin="0"
                aria-valuemax=objetivo
                aria-valuenow=move || actual.get()
            >
                <div class="barra-botin__relleno"
                     style:inline-size=move || format!("{}%", porcentaje())></div>
            </div>
            <p class="barra-botin__texto">
                {move || format!("{} de {} lingotes", actual.get(), objetivo)}
            </p>
        </div>
    }
}
```

---

## 4. Cómo cumple cada requisito

### 4.1 Menús y navegación

**Mapa de pantallas** (rutas de `leptos_router`; en web funcionan con URLs normales gracias al modo SPA de Cloudflare, y en Tauri con el protocolo propio de la app):

| Ruta | Pantalla | Notas |
|---|---|---|
| `/` | Título | Ciudad nocturna, logo, «Seguir con el golpe», «Empezar de cero», «Expediente», «Ajustes» |
| `/ciudad` | Mapa de la ciudad | Cada edificio es un nivel; las ventanas encendidas son los retos resueltos |
| `/nivel/:id/briefing` | Briefing del jefe | Mini lección con viñetas, código y animaciones |
| `/nivel/:id/caja/:reto` | La cerradura | El reto; tras responder, la explicación siempre se muestra |
| `/nivel/:id/boveda` | Reto final del nivel | En escritorio, código real compilado; en web, montaje (ver 4.8) |
| `/expediente` | Logros y estadísticas | |
| `/glosario` | Glosario | Términos en español con su nombre en inglés (ownership, borrowing…) |
| `/ajustes` | Ajustes | |
| `/taller` | Taller libre | Solo escritorio: editor y compilador para experimentar |
| `/creditos` | Créditos y licencias | Fuentes, sonidos, bibliotecas |
| `/dev/galeria`, `/dev/reto/:id` | Herramientas de desarrollo | Solo en compilaciones de depuración (`#[cfg(debug_assertions)]`) |

**Menú de pausa**: un elemento `<dialog>` nativo abierto con `showModal()` (atrapa el foco y se cierra con Esc sin escribir código de foco). Opciones: «Seguir», «Volver al mapa», «Ajustes», «Ver cómo está hecha esta pantalla», «Salir al título».

**Atajos de teclado**, siempre visibles junto al botón que activan y desactivables en Ajustes:

| Tecla | Acción |
|---|---|
| `1`–`4` | Elegir opción |
| `Intro` | Probar la combinación |
| `E` | Escuchar una pista (estetoscopio) |
| `←` / `→` | Paso anterior / siguiente en una animación |
| `Espacio` | Reproducir o pausar la animación |
| `Esc` | Menú de pausa |

**Gestión del foco al cambiar de pantalla**: al navegar, el foco va al `<h1>` de la nueva pantalla y una región `aria-live` anuncia su nombre. Hay un enlace «Saltar al reto» al principio de cada pantalla.

### 4.2 Barras de progreso y logros

Tres indicadores distintos, cada uno con un significado propio (no la misma barra repetida):

| Indicador | Qué mide | Forma | Detalle técnico |
|---|---|---|---|
| **Barra de botín** | Progreso global del temario | Carril horizontal que se llena de lingotes apilados | `role="progressbar"` con `aria-valuenow`; el relleno se anima con `transition: inline-size`; con movimiento reducido salta directamente. |
| **Anillo del dial** | Progreso dentro del nivel | Dial de caja fuerte en SVG: cada muesca es un reto; las resueltas se iluminan | `stroke-dasharray` calculado en Rust; el número del centro con la tipografía de rótulos. |
| **Medidor de alarma** | Fallos en la cerradura actual | Tres segmentos que se encienden en rojo y azul de sirena | No castiga: tras cada fallo se muestra la explicación. Lleva texto («Alarma: 2 de 3») y trama rayada, no solo color. |

Además, la **pantalla de carga** inicial (antes de que llegue el WASM) es puro HTML y CSS: una ganzúa que trabaja en bucle y el texto «Forzando la cerradura del juego…». Con movimiento reducido es estática.

**Logros**, definidos como datos en `contenido/logros.ron` y evaluados en el crate `nucleo`:

```rust
/// Qué hay que hacer para ganar un logro. Es un `enum` con datos:
/// cada variante guarda lo que necesita comprobar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Condicion {
    CompletarNivel(NivelId),
    NivelSinAlarmas(NivelId),
    RetosSinPista(u32),
    AnimacionesVistas(u32),
    ErroresLeidos(u32),          // abrir N explicaciones de errores del compilador
    RachaDeDias(u32),
    TodosLosRetosDeTipo(TipoReto),
}

/// Cada cosa que pasa en el juego se convierte en un Evento. Los logros
/// se comprueban al recibir eventos: así se pueden probar sin interfaz.
pub fn logros_nuevos(partida: &Partida, evento: &Evento, catalogo: &[Logro]) -> Vec<LogroId> { /* … */ }
```

Al desbloquear un logro aparece un aviso que entra desde un lateral (respuesta a una acción del jugador, así que el movimiento está justificado), anunciado con `aria-live="polite"` y con sonido opcional. El **Expediente** muestra los logros como etiquetas de prueba policial colgadas de un tablero: los bloqueados se ven en silueta con una pista («Abre un banco entero sin que salte la alarma»). Las insignias se dibujan en Inkscape como SVG y se incrustan como componentes.

### 4.3 Ajustes y modo día/noche

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ajustes {
    pub tema: Tema,                    // Sistema | Noche | Dia
    pub tamano_texto: f32,             // 0.875 a 1.5 (multiplica la base de 18 px)
    pub movimiento: Movimiento,        // Sistema | Reducido | Completo
    pub alto_contraste: bool,
    pub volumen_musica: f32,           // 0.0 a 1.0
    pub volumen_efectos: f32,
    pub subtitulos_de_sonido: bool,    // «[Suena la alarma]» en pantalla
    pub ajuste_de_linea_en_codigo: bool,
    pub atajos_de_teclado: bool,
    pub velocidad_animaciones: f32,    // 0.5x a 2x
}
```

**Cómo funciona la tematización:**

1. Todos los colores son **variables CSS** en `estilos/tokens.css`, agrupadas por `:root[data-tema="noche"]` y `:root[data-tema="dia"]`.
2. Los SVG de las visualizaciones usan esas mismas variables (`fill="var(--c-superficie)"`), así que el cambio de tema no requiere volver a dibujar nada desde Rust.
3. `leptos-use-color-mode` sincroniza el atributo `data-tema` con la preferencia guardada y con `prefers-color-scheme` cuando el ajuste es «Sistema».
4. `js/tema-inicial.js` lee la preferencia de `localStorage` y pone `data-tema` **antes** de pintar la primera vez, para que no haya un destello de tema equivocado mientras descarga el WASM.
5. El tamaño de texto cambia una sola variable (`--escala-texto`) en la raíz; toda la escala tipográfica está en `rem`, así que el zoom del navegador también funciona.
6. Con `movimiento: Reducido` (o la preferencia del sistema), una clase en la raíz pone las duraciones a cero y sustituye desplazamientos por fundidos cortos.

Los sprites y renders con variante de día y de noche se eligen desde CSS (`background-image: var(--render-caja-banco)`), así que respetan el tema elegido manualmente, cosa que `<picture media="(prefers-color-scheme)">` no haría.

### 4.4 Sistema visual (tokens de diseño)

Esta arquitectura materializa la identidad visual con CSS; aquí va una propuesta concreta para que el juez pueda valorar qué permite. La sección de diseño del plan maestro puede ajustarla.

**Concepto:** *el plano del golpe*. De noche juegas en la calle, con la ciudad iluminada por farolas de vapor de sodio. De día estás en la mesa de planificación de la banda, donde todo es un plano en cianotipo. Las dos versiones comparten forma y distribución; cambian la luz y el material.

#### Color

| Token | Turno de noche | Turno de día | Uso |
|---|---|---|---|
| `--c-fondo` | **Tinta de medianoche** `#141A2E` | **Papel cianotipo** `#DCE5EF` | Fondo general |
| `--c-superficie` | **Asfalto mojado** `#1F2742` | **Mesa de dibujo** `#F4F7FB` | Paneles, código, cerradura |
| `--c-texto` | **Papel de expediente** `#ECE4D3` | **Tinta de plano** `#14264A` | Texto principal |
| `--c-acento` | **Luz de sodio** `#F4A940` | **Luz de sodio** `#F4A940` (solo como relleno, con texto `#14264A` encima) y **Ocre de sello** `#8A4F00` para texto | Progreso, botín, acción principal |
| `--c-alarma` | **Sirena roja** `#FF7A6B` | **Sello rojo** `#B42318` | Alarma, errores (siempre con texto y trama) |
| `--c-sirena` | **Sirena azul** `#6FA8FF` | **Azul de plano** `#1F4FB8` | Información, la policía, enlaces |
| `--c-billete` | **Verde billete** `#7CC49A` | **Verde de aprobado** `#1D6B43` | Caja abierta, éxito |

Contrastes calculados con la fórmula de WCAG 2.1 (todos pasan AA para texto normal, 4,5:1):

| Par | Noche | Día |
|---|---|---|
| Texto sobre fondo | 13,64:1 | 11,73:1 |
| Texto sobre superficie | 11,63:1 | 13,90:1 |
| Acento sobre fondo | 8,71:1 | Ocre 5,16:1 |
| Alarma sobre superficie | 5,78:1 | 6,12:1 |
| Sirena azul sobre superficie | 6,11:1 | 6,81:1 |
| Éxito sobre superficie | 7,16:1 | 6,04:1 |
| Texto oscuro sobre relleno de sodio | 8,71:1 | 7,54:1 |

El modo **alto contraste** sube la superficie al color del fondo, engrosa bordes a 2 px y quita texturas.

El magenta del mercado negro del juego actual se conserva como color **de lugar**, solo en la tienda de El Tuerto, no como token global.

#### Tipografía

| Rol | Familia | Por qué esta |
|---|---|---|
| Rótulos (logo, nombres de edificios y niveles, número del dial) | **Big Shoulders Stencil** (variable, peso 100–900, tamaño óptico; OFL) | Se diseñó para el sistema de diseño de la ciudad de Chicago, la ciudad de los gánsteres de los años 20, y su versión estarcida recuerda a las letras pintadas con plantilla en cajas fuertes y cajones de carga. |
| Texto (lecciones, interfaz) | **Atkinson Hyperlegible Next** (variable, 7 pesos; OFL) | Creada por el Braille Institute para distinguir al máximo cada letra. El público es principiante y va a leer mucho. |
| Código | **Atkinson Hyperlegible Mono** (OFL) | Misma familia que el texto: distingue `0`/`O` y `1`/`l`/`I`, y el código dentro de un párrafo no desentona. Se usa **solo** para código, nunca para etiquetas. |

Son dos familias claramente distintas (una condensada y estarcida, otra abierta y legible). Se sirven desde el propio sitio en `woff2` con subconjunto latino (sin CDN de Google: privacidad y funcionamiento sin conexión en escritorio).

Escala tipográfica (base 18 px, más grande de lo habitual porque se lee mucho; proporciones clásicas):

| Paso | Tamaño | Uso |
|---|---|---|
| -2 | 14 px | Notas al pie del código, créditos |
| -1 | 16 px | Texto secundario, ayudas de teclado |
| 0 | 18 px | Texto de lección y de interfaz; código |
| 1 | 21 px | Enunciado del reto |
| 2 | 24 px | Títulos de panel |
| 3 | 30 px | Título de pantalla |
| 4 | 36 px | Nombre de nivel |
| 5 | 48 px | Resultado («Caja abierta») |
| 6 | 72 px | Logo y número del dial |

Interlineado 1,5 en texto y 1,45 en código. Líneas de lección de 60 a 68 caracteres como máximo. Las líneas de código de los retos no pasan de **60 columnas** para caber en el móvil sin desplazamiento; una prueba lo comprueba, igual que hoy `arte.rs` comprueba sus 76 columnas.

#### Disposición

Concepto: **la mesa del golpe**. Cada reto es una mesa con dos zonas: a la izquierda *el plano* (el código, alineado a la izquierda como se lee el código), a la derecha *la cerradura* (cómo respondes). Debajo, una franja para el estetoscopio y el medidor de alarma. Todo el texto va alineado a la izquierda; solo el logo del título y el momento de la bóveda van centrados.

Materiales en vez de un único radio de esquina: el **papel** (briefings, expedientes) tiene esquinas de 2 px y textura sutil; el **metal** (cerraduras, botones de acción) tiene 10 px y bisel interior; las **fichas** (atajos, etiquetas de logro) son píldoras. Las sombras salen de la fuente de luz de cada modo (resplandor ámbar de farola arriba a la izquierda de noche; sombra azulada nítida, como papel sobre una mesa, de día), no una sombra gris genérica.

Pantalla de título:

```text
┌────────────────────────────────────────────────────────────────────────┐
│  ciudad de noche en capas (se desplaza un poco solo al mover el ratón) │
│                                                                        │
│                REVIENTACAJAS        rótulo estarcido con luz de neón   │
│                el golpe del siglo                                      │
│                                                                        │
│                [ Seguir con el golpe ]   nivel 4: Propiedad            │
│                [ Empezar de cero ]                                     │
│                [ Expediente ]   [ Ajustes ]                            │
│                                                                        │
│  Turno de noche (cambiar)                          Sonido: activado    │
└────────────────────────────────────────────────────────────────────────┘
```

Mapa de la ciudad (el nivel no es una cuadrícula de tarjetas iguales, sino un barrio):

```text
┌────────────────────────────────────────────────────────────────────────┐
│ [Pausa]   Botín: 1.240 lingotes  ▓▓▓▓▓▓░░░░░░  nivel 4 de 14  [Ajustes]│
├──────────────────────────────────────────────┬─────────────────────────┤
│   ┌─┐ Variables      ┌──┐ Tipos     ┌───┐    │ Banco de la Propiedad   │
│   │▪│                │▪▪│           │▪▪░│    │ Aprenderás quién es el  │
│   └─┘                └──┘           └───┘    │ dueño de cada valor y   │
│          Funciones          ┌────┐           │ qué pasa al moverlo.    │
│                             │▪░░░│ ← farola  │                         │
│                             └────┘ encendida │ Cerraduras: 1 de 6      │
│     Préstamos (cerrado: abre Propiedad antes)│ [Entrar al banco]       │
│                                              │ [Repasar el briefing]   │
└──────────────────────────────────────────────┴─────────────────────────┘
```

La cerradura en escritorio:

```text
┌────────────────────────────────────────────────────────────────────────┐
│ [Pausa]  Banco de la Propiedad, cerradura 3 de 6    Alarma ▮▮▯ 2 de 3  │
├─────────────────────────────────────┬──────────────────────────────────┤
│ El plano                            │ La cerradura                     │
│  1  fn main() {                     │ ¿Compila este programa?          │
│  2      let maletin =               │                                  │
│           String::from("lingotes"); │ ( ) Sí, e imprime «lingotes»     │
│  3      let socio = maletin;        │ ( ) No: `maletin` ya no es válido│
│  4      println!("{maletin}");      │ ( ) No: falta `mut`              │
│  5  }                               │                                  │
│                                     │ [Probar la combinación]  Intro   │
├─────────────────────────────────────┴──────────────────────────────────┤
│ [Escuchar una pista]  E        Te quedan 2 pistas en este banco        │
└────────────────────────────────────────────────────────────────────────┘
```

Tras responder (en un fallo, salta la alarma, pero la explicación aparece siempre):

```text
├────────────────────────────────────────────────────────────────────────┤
│ La cerradura no cede. Salta la alarma (2 de 3).                        │
│ En la línea 3 la llave del maletín pasa a `socio`. Desde ese momento   │
│ `maletin` está vacío y el compilador no te deja usarlo (error E0382).  │
│ [Ver la animación]   [Seguir con la cerradura 4]                       │
└────────────────────────────────────────────────────────────────────────┘
```

La cerradura en móvil (la zona de respuesta queda fija abajo):

```text
┌────────────────────────────┐
│ [Pausa]  Cerradura 3 de 6  │
│ Alarma ▮▮▯ 2 de 3          │
├────────────────────────────┤
│ 1 fn main() {              │
│ 2   let maletin = Stri…  ⇢ │  desplazamiento horizontal
│ 3   let socio = maletin;   │
│ 4   println!("{maletin}"); │
│ 5 }                        │
├────────────────────────────┤
│ ¿Compila este programa?    │
│ [Sí, e imprime «lingotes»] │
│ [No: `maletin` no es válido│
│ [No: falta `mut`]          │
│ [Probar la combinación]    │
└────────────────────────────┘
```

Ajustes:

```text
┌────────────────────────────────────────────────────────────────────────┐
│ Ajustes                                                    [Cerrar]    │
│                                                                        │
│ Aspecto      Tema           (•) Como el sistema ( ) Noche ( ) Día      │
│              Texto          A──────●────────A   118 %                  │
│              Alto contraste [ ]                                        │
│ Movimiento   Animaciones    (•) Como el sistema ( ) Reducidas ( ) Todas│
│              Velocidad      0,5x ───●─── 2x                            │
│ Sonido       Música         ────●──────                                │
│              Efectos        ──────●────                                │
│              Subtítulos de sonido [x]                                  │
│ Partida      [Exportar partida a un archivo]  [Importar partida]       │
│              [Borrar la partida…]  (pide confirmación)                 │
└────────────────────────────────────────────────────────────────────────┘
```

#### Principios

1. **La audacia se gasta en un solo sitio: el edificio en corte** (sección 4.5). Es la imagen que el jugador recordará y la que explica la memoria. El resto de la interfaz es sobrio.
2. **Un solo momento orquestado: la bóveda se abre** al resolver el reto final de un nivel (el dial gira, los cerrojos se retiran, la puerta gira en 3D con CSS, la luz de sodio entra y la barra de botín sube). Todo lo demás se mueve solo en respuesta a lo que hace el jugador.
3. **El color nunca va solo**: alarma = color + texto + trama rayada + sonido con subtítulo.
4. **Palabras que dicen lo que hacen**: «Probar la combinación», «Escuchar una pista», «Ver la animación», «Exportar partida a un archivo». Las mismas palabras en todo el flujo.

#### Revisión contra los diseños por defecto

| Primera idea | Por qué sonaba genérica | Cambio |
|---|---|---|
| Fondo casi negro con dorado (el `DORADO` del juego de terminal) | Es el patrón «fondo casi negro con un único acento». | Fondo azul tinta con matiz claro, un acento cálido (sodio) emparejado con uno frío (sirena azul) que tienen significado propio (recompensa frente a policía e información), y un modo día que no es «el mismo pero claro» sino un material distinto (cianotipo). |
| Estética de periódico negro: titulares en columnas, filetes finos, radio cero | El noir invita a la maquetación de periódico, uno de los diseños por defecto. | Objetos físicos (expedientes, placas de metal, fichas) con radios según el material. |
| Selección de niveles en tarjetas idénticas | Es el kit de tarjetas de SaaS. | Un mapa de barrio donde cada edificio es distinto. |
| Etiquetas en mayúsculas espaciadas sobre cada título y una monoespaciada para datos | Es la decoración de plantilla. | Mayúscula solo en la primera letra; el carácter lo pone la tipografía estarcida de los rótulos; la monoespaciada solo para código. |
| Botones «Continuar →» | Flecha por defecto. | Verbos concretos sin flecha: «Seguir con la cerradura 4». |

### 4.5 Explicaciones visuales animadas

Es el corazón didáctico y el lugar donde esta arquitectura brilla más.

#### La metáfora: el edificio en corte

La memoria del programa se dibuja como un **edificio visto en sección**, al estilo de un plano de arquitecto:

```text
            planta 2 ┃ fn abrir_caja    ┃  codigo: &String ──────┐ pase gris (solo mirar)
            planta 1 ┃ fn main          ┃  maletin: String  ─┐   │
                     ┃                  ┃  llave dorada ◆────┘   │
      ═══════════════╋════════════ la calle ═════════════════════╪═══════════
            sótano   ┃ cámara acorazada (el montón)              │
                     ┃ ┌──────────────────────────┐              │
                     ┃ │ caja n.º 1: "lingotes"   │◄─────────────┘
                     ┃ │ len 8   cap 8            │
                     ┃ └──────────────────────────┘
```

- **La pila** son las plantas del edificio, que crecen hacia arriba: llamar a una función es subir una planta; volver es bajarla.
- **El montón** es la cámara acorazada del sótano: las cajas de seguridad guardan lo que tiene tamaño variable (`String`, `Vec`, `Box`).
- **La propiedad** es la llave de la caja. Solo hay una.
- **Los préstamos** son pases: el pase gris de visitante (`&`, solo mirar, puede haber muchos) y el pase ámbar de mantenimiento (`&mut`, permite cambiar, solo uno a la vez).
- **Los tiempos de vida** son los turnos de vigilancia: barras horizontales junto al código.

| Concepto | Dibujo | Animación |
|---|---|---|
| `let x = 5;` (valor en la pila) | Despacho con placa de nombre en la planta actual | Se enciende la luz del despacho |
| `String::from(...)` | Despacho con llave + caja en el sótano con `len` y `cap` | La caja baja al sótano; la llave queda colgada en el despacho |
| Movimiento (`let b = a;`) | | La llave viaja de `a` a `b`; `a` queda con su contorno en discontinuo y la etiqueta «movido» |
| `Copy` (`i32`, `bool`) | | El valor se duplica en el despacho nuevo, sin llave (no hay caja) |
| `.clone()` | | El cerrajero hace una caja nueva en el sótano y una llave nueva |
| `&x` | Pase gris | Sale un pase del despacho del dueño al lector; el dueño queda con un pequeño candado (no puede cambiar el valor mientras haya pases) |
| `&mut x` | Pase ámbar | Solo uno; si se intenta un segundo, el guardia lo bloquea y aparece E0499 con trama rayada |
| Fin de ámbito (`}`) y `drop` | | La planta se apaga; las cajas cuya llave estaba allí se vacían y desaparecen |
| `Vec::push` que supera `cap` | | Mudanza: la caja se traslada a otra más grande del sótano (reasignación) y la llave se actualiza |
| Tiempos de vida | Barras de turno junto a cada línea | Si un pase dura más que el dueño, el tramo sobrante se marca con trama roja y aparece E0597 |
| `Option<T>` | Caja con ventanilla: `Some` con contenido, `None` vacía | `match` abre la ventanilla |
| `Result<T, E>` y `?` | Sobre del informante: `Ok` con datos o `Err` con motivo | `?` baja el sobre de error a la planta de abajo (quien llamó a la función) |

En **modo día** el mismo SVG se dibuja como plano en cianotipo (solo trazos y tramas); en **modo noche**, con ventanas iluminadas y la luz de sodio. Es el mismo componente con otra hoja de estilo.

#### Cómo se modela (crate `memoria`, Rust puro)

```rust
/// Una foto de la memoria en un paso del programa.
pub struct Escena {
    pub plantas: Vec<Planta>,          // la pila: la última es la de arriba
    pub cajas: Vec<CajaMonton>,        // el montón
    pub pases: Vec<Pase>,              // préstamos activos
    pub linea: u32,                    // línea del código que se está ejecutando
    pub narracion: String,             // texto del paso, también para lectores de pantalla
}

/// Lo que puede pasar entre un paso y el siguiente.
pub enum Operacion {
    LlamarFuncion { nombre: String },
    Volver,
    Declarar { variable: String, valor: ValorInicial },
    Mover { de: String, a: String },
    Copiar { de: String, a: String },
    Clonar { de: String, a: String },
    Prestar { de: String, a: String, tipo: TipoPase },   // Compartido | Exclusivo
    Devolver { pase: String },
    Usar { variable: String },
    Empujar { vec: String, valor: String },
    CerrarAmbito,
}

/// Aplica una operación. Si rompe una regla de Rust, devuelve el mismo
/// código de error que daría el compilador. Es un comprobador de préstamos
/// de juguete: sencillo a propósito, pero probado.
pub fn aplicar(escena: &Escena, op: &Operacion) -> Result<Escena, ErrorPrestamo> { /* … */ }

/// Calcula dónde va cada elemento (coordenadas SVG). Función pura:
/// se prueba con instantáneas de `insta` sin abrir un navegador.
pub fn disponer(escena: &Escena) -> Disposicion { /* … */ }
```

Los guiones se escriben a mano en `contenido/guiones/*.ron` junto al código que ilustran. No se intenta generar animaciones a partir de código arbitrario (haría falta interpretar MIR, como hace Miri), pero el CI **comprueba la coherencia**: compila el código del guion con `rustc` y verifica que, si el guion dice «aquí falla con E0382», el compilador real diga exactamente eso.

#### Cómo se dibuja y se anima (crate `app`, módulo `visual`)

1. **SVG en línea** generado por componentes de Leptos. Cada elemento (llave, pase, caja, despacho) tiene un **identificador estable**, y se dibuja con `<For each=… key=…>` en coordenadas absolutas del edificio, no anidado dentro de su planta. Así, cuando la llave cambia de dueño, es el **mismo nodo** el que cambia de posición.
2. **Transiciones CSS en `transform` y `opacity`** (las propiedades que el navegador anima en la GPU). Al cambiar la escena, Leptos actualiza solo el `transform` de los elementos que se movieron, y CSS los desliza: `transition: transform var(--t-paso) var(--curva-cerrojo)`.
3. **Pasos con varias fases** (la llave se suelta, viaja y encaja) se coreografían con la **Web Animations API** desde Rust asíncrono:

```rust
/// Anima la llave de un despacho a otro y ESPERA a que termine.
/// `element.animate(...)` devuelve una animación; su promesa `finished`
/// se convierte en un `Future` de Rust con `JsFuture`.
async fn viajar_llave(llave: &web_sys::Element, desde: Punto, hasta: Punto, ms: f64) {
    let fotogramas = fotogramas_de_viaje(desde, hasta);   // Vec de transform en JS
    let animacion = llave.animate_with_f64(Some(&fotogramas), ms);
    let _ = wasm_bindgen_futures::JsFuture::from(animacion.finished().unwrap()).await;
}
```

   Coreografiar animaciones con `async`/`await` es, de paso, un buen ejemplo de Rust asíncrono para el temario avanzado. Si el jugador pulsa «Paso siguiente» a mitad de animación, la tarea se cancela y la escena salta a su estado final.
4. **Controles**: «Paso anterior», «Reproducir»/«Pausar», «Paso siguiente», velocidad (0,5x a 2x) y «Ver como texto». Como cada paso es una `Escena` completa, ir hacia atrás es trivial.
5. **Sincronización con el código**: el panel de código recibe la señal `linea_activa`, resalta la línea y la marca con `aria-current="step"`.
6. **Movimiento reducido**: sin desplazamientos; cada paso hace un fundido de 120 ms y la narración se actualiza igual. El modo paso a paso es el predeterminado.
7. **Accesibilidad**: el SVG lleva `role="img"` con `<title>` y `<desc>`; la narración de cada paso se anuncia en una región `aria-live="polite"`; «Ver como texto» muestra el guion entero como lista ordenada.
8. **Listas que crecen** (`Vec`, `HashMap`): `leptos_animate` aplica la técnica FLIP para que los elementos se reordenen con suavidad.

### 4.6 Editor de código con resaltado de Rust

Dos niveles, porque el 90 % de los retos no necesita un editor completo:

| Nivel | Dónde se usa | Tecnología | Peso |
|---|---|---|---|
| **Código legible** | Retos de elegir, predecir salida, ¿compila?, huecos, briefings, explicaciones | Componente propio en Rust: el crate `resaltador` (tokenizador de Rust escrito a mano, unas 300–400 líneas **[estimación]**) produce `<span>` con clases; los huecos son `<input>` reales dentro del código | Casi nulo; sin JS |
| **Editor del taller** | Reto final de nivel en escritorio, taller libre, «arregla el error» largo | **CodeMirror 6** con `@codemirror/lang-rust`, cargado bajo demanda | Del orden de 100–200 KB comprimido **[estimación, se mide en la fase 0]** |

**Por qué un resaltador propio.** Es pequeño, rápido, funciona sin JS, y su código es material didáctico (un `enum Token`, un `match` sobre caracteres, iteradores con `peekable()`). Además se reutiliza para **comparar respuestas por fichas** en los huecos: `& str` y `&str` dan las mismas fichas, así que ambas son correctas.

**Por qué CodeMirror 6 y no Monaco.** Monaco 0.58 pesa varios megabytes, va mal en móvil y está pensado para un IDE. CodeMirror 6 es modular, ligero, funciona con pantallas táctiles, trae una gramática Lezer para Rust y está diseñado con accesibilidad (`contenteditable`, compatible con lectores de pantalla, se sale del editor con Esc y luego Tab).

**Cómo se integra con Leptos.** `wasm-bindgen` no resuelve importaciones de npm dentro de los módulos JS locales, así que el patrón probado (hay proyectos públicos Tauri 2 + Leptos + CodeMirror 6 que lo usan) es:

1. `app/js/editor/editor.ts` define una API mínima: `crearEditor(padre, codigo, alCambiar)`, `ponerDiagnosticos(lista)`, `leerCodigo()`, `destruir()`.
2. `construir.mjs` lo empaqueta con esbuild en **un solo ESM sin importaciones externas** (`dist/editor.js`). El gancho `pre_build` de Trunk lo ejecuta; también se puede subir al repositorio ya construido para que Node no sea necesario para compilar la app.
3. Para no descargarlo al arrancar, un módulo puente de tres líneas hace `import()` dinámico solo cuando se abre el taller:

```rust
#[wasm_bindgen(inline_js = "export function cargar_editor() { return import('/editor/editor.js'); }")]
extern "C" {
    fn cargar_editor() -> js_sys::Promise;
}

#[wasm_bindgen]
extern "C" {
    pub type ModuloEditor;
    #[wasm_bindgen(method, js_name = crearEditor)]
    pub fn crear_editor(this: &ModuloEditor, padre: &web_sys::HtmlElement, codigo: &str,
                        al_cambiar: &Closure<dyn FnMut(String)>) -> EditorJs;

    pub type EditorJs;
    #[wasm_bindgen(method, js_name = ponerDiagnosticos)]
    pub fn poner_diagnosticos(this: &EditorJs, diagnosticos: JsValue);
    #[wasm_bindgen(method)]
    pub fn destruir(this: &EditorJs);
}
```

4. Un componente `EditorTaller` crea el editor en un `NodeRef` cuando se monta y lo destruye con `on_cleanup`. El código vive en una señal de Leptos; CodeMirror es la fuente de verdad mientras escribes y avisa con `al_cambiar`.
5. Los errores de `rustc` (formato JSON, ver 4.8) se convierten en diagnósticos de `@codemirror/lint`: subrayado en el sitio exacto, con el mensaje original en inglés y la **explicación del jefe en español** sacada de `contenido/errores_compilador.ron`.
6. El tema de CodeMirror se define con las mismas variables CSS (`var(--c-superficie)`, etc.), así que sigue el modo día/noche. CodeMirror inyecta estilos en tiempo de ejecución; con la CSP estricta se usa su opción de *nonce* para estilos **[a verificar en la fase 0]**.

### 4.7 Evaluación de retos en el navegador

Todos los tipos de reto salvo «escribir código real» se evalúan en el WASM, sin red, de forma instantánea:

```rust
pub enum TipoReto {
    Eleccion   { codigo: String, opciones: Vec<Opcion>, correcta: usize },
    Compila    { codigo: String, respuesta: VeredictoCompilador },   // Compila | NoCompila { error: "E0382" }
    Predecir   { codigo: String, salida: String },
    Huecos     { plantilla: String, huecos: Vec<Hueco> },            // cada hueco acepta varias respuestas
    ElegirTipo { codigo: String, opciones: Vec<String>, correcta: usize },
    Arreglar   { codigo: String, error: String, arreglos: Vec<Opcion>, correcta: usize },
    Ordenar    { lineas: Vec<String>, distractores: Vec<String> },   // «problema de Parsons»
    Escribir   { enunciado: String, plantilla: String, pruebas: String },  // solo escritorio
}

pub struct Veredicto {
    pub correcto: bool,
    pub explicacion: Explicacion,            // siempre presente, también si aciertas
    pub malentendido: Option<MalentendidoId>,
    pub diferencias: Option<Vec<LineaDiff>>, // para «¿qué imprime?»
}
```

| Tipo | Cómo se comprueba |
|---|---|
| Elegir, ¿compila?, elegir tipo, arreglar (con opciones) | Índice correcto. Cada opción incorrecta está ligada a un **malentendido** concreto («crees que la variable sigue siendo válida tras moverla»), que decide qué explicación y qué animación se muestran. |
| Predecir salida | Comparación línea a línea normalizando espacios finales y saltos de línea de Windows; si falla, se muestran las diferencias con `similar` (en verde lo que acertaste). |
| Huecos | Comparación por fichas con el `resaltador`; varias respuestas aceptadas por hueco (`&str`, `& str`, `&'static str` según el reto). |
| Ordenar (Parsons) | Orden de líneas; se aceptan órdenes equivalentes declarados en el reto. Con teclado se reordena con flechas, y en pantallas táctiles arrastrando. |

**La verdad de cada reto la decide el compilador, no el autor.** `cargo xtask verificar-retos` recorre `contenido/`, compila cada fragmento con el `rustc` real y comprueba que: lo que dice «compila» compila; lo que dice «no compila con E0382» falla exactamente con E0382; y la salida de «¿qué imprime?» coincide con la ejecución real. Corre en cada *pull request*. Si Rust cambia un mensaje o un comportamiento en una versión nueva, el CI lo detecta antes que los jugadores.

### 4.8 Retos de «escribir código real»

#### En escritorio: el taller (Tauri + rustc + wasmtime)

```text
 [app wasm]  el jugador pulsa «Compilar y probar»
     │ invoke("compilar_reto", PeticionCompilar { reto, codigo })   (tipos del crate nucleo)
     ▼
 [escritorio: crate taller]
  1. Comprobación previa: tamaño ≤ 16 KB; rechaza include_str!, include_bytes!, env!,
     option_env! y #[path] (podrían leer archivos del equipo al compilar).
  2. Monta un archivo: código del jugador + arnés de pruebas oculto del reto,
     en una carpeta temporal nueva (tempfile).
  3. rustc --edition 2024 --target wasm32-wasip1 --error-format=json
          --json=diagnostic-rendered-ansi -C opt-level=0 -o reto.wasm reto.rs
     dentro de un Job Object de Windows (process-wrap): 20 s como máximo,
     se mata todo el árbol de procesos si se pasa.
  4. Si hay errores: se leen los diagnósticos JSON (código E0xxx, línea y columna,
     mensaje) y se devuelven para subrayarlos en el editor.
  5. Si compila: se ejecuta reto.wasm en wasmtime con WASI mínimo:
       - sin carpetas accesibles, sin red, sin variables de entorno;
       - entrada estándar preparada por el reto (para retos que leen del teclado);
       - salida estándar a una tubería en memoria con tope de 64 KB;
       - «combustible» (fuel) o interrupción por época para cortar bucles infinitos;
       - límite de memoria de 64 MB (StoreLimits).
  6. El arnés imprime líneas «PRUEBA|nombre|ok» o «PRUEBA|nombre|fallo|motivo»
     (formato propio y estable, en español; la salida JSON de libtest necesita nightly).
  7. Devuelve InformeCompilacion { diagnosticos, salida, pruebas, tiempo }.
```

Por qué compilar a **`wasm32-wasip1`** y no a un `.exe` nativo:

- **Aislamiento real**: el programa del jugador corre dentro de wasmtime, sin acceso a archivos ni red. Con un `.exe` nativo solo podríamos limitar tiempo y memoria.
- **Menos requisitos**: un `.exe` con el target `x86_64-pc-windows-msvc` necesita el enlazador de Visual Studio Build Tools, un obstáculo serio para un principiante. Para `wasm32-wasip1`, `rustup` incluye su propio enlazador (`rust-lld`), así que un programa de un solo archivo sin dependencias no debería necesitar MSVC **[a verificar en una máquina limpia con Windows Sandbox, fase 0]**.
- **Mismo comportamiento** en cualquier equipo.

Para dar avisos **mientras el jugador escribe**, el taller ejecuta `rustc --emit=metadata` (comprobación de tipos y préstamos sin generar código, lo mismo que usa `cargo check`) con una pausa de unos 800 ms tras la última tecla.

Si el equipo no tiene Rust, el taller lo detecta (`rustc --version`, `rustup target list --installed`) y muestra los pasos: instalar desde rustup.rs y pulsar «Comprobar de nuevo». Si falta el target, ofrece un botón «Preparar el taller» que, con la confirmación del jugador, ejecuta `rustup target add wasm32-wasip1` y muestra su salida. Instalar Rust forma parte de aprender Rust.

**Seguridad en Tauri**: el frontend no tiene el plugin `shell` ni permiso para lanzar procesos. Solo puede invocar los comandos que declaramos (`compilar_reto`, `comprobar_codigo`, `estado_del_taller`, `guardar_partida`, `cargar_partida`) según `capabilities/predeterminada.json`. Los argumentos de `rustc` los fija el backend; el jugador solo aporta el texto del código.

#### En la web: opciones analizadas

| Opción | Seguridad | Términos de uso | Coste | Experiencia | Veredicto |
|---|---|---|---|---|---|
| **A. No compilar en web.** El reto final web es de montaje: ordenar líneas, rellenar huecos y predecir la salida del programa completo, más un botón «Probar este reto con el compilador real» que lleva a la versión de escritorio. | Máxima | No aplica | 0 | Buena y honesta | **v1, por defecto** |
| **B. Rust Playground oficial (`play.rust-lang.org/execute`) a través de un Worker de Cloudflare** con límites. | El código se ejecuta en la infraestructura del proyecto Rust, diseñada para código no fiable: sin red, con límites de memoria y tiempo (según su README). Nuestro servidor no ejecuta nada. | El README no publica condiciones para terceros ni límites de uso. He comprobado que la API responde con `access-control-allow-origin: *` (acepta peticiones desde cualquier web), pero eso no equivale a permiso para un uso intensivo. | Gratis (plan gratuito de Workers) | Real; 1–3 s por compilación según experiencias de otros proyectos | **Opcional**, solo tras preguntar a los mantenedores del Playground, con consentimiento explícito del jugador |
| **C. `rustc` compilado a WebAssembly dentro del navegador** (proyectos como rubrc, wasm-rustc o CogWasm, activos en 2026). | Máxima: todo local. | Licencias de Rust (MIT/Apache) | Descarga de decenas de MB (unos 80 MB en una versión anterior); casi todos necesitan cabeceras COOP/COEP y `SharedArrayBuffer`. | Lenta la primera vez; experimental | **Investigación para v2** |
| **D. Playground propio en la VM de Oracle** | Ejecutar código de desconocidos en tu propia VM: es justo el riesgo que el brief quiere evitar. | — | 1 GB de RAM no da para compilar Rust con soltura y además aislar con Docker. | — | **Descartada** |
| **E. Intérprete de un subconjunto** (Miri en WASM o uno propio) | Alta | — | Miri en WASM es pesado; uno propio es mucho trabajo | Parcial y engañosa (no es el compilador real) | **Descartada** |

Si se activa la opción B, el proxy se escribe en Rust con `worker` 0.9.0 (workers-rs), lo que mantiene el «Rust de punta a punta»:

- Ruta única `POST /api/ejecutar`; el resto del sitio sigue siendo estático (`run_worker_first: ["/api/*"]`).
- Cuerpo de 16 KB como máximo; siempre `channel: stable`, `mode: debug`, `edition: 2024`, sin crates externos.
- Límite por IP con el *binding* de limitación de Cloudflare (periodos de 10 o 60 s; la documentación avisa de que los recuentos son aproximados y por ubicación; para un límite estricto haría falta un Durable Object).
- Caché por hash SHA-256 del código: el mismo programa enviado dos veces no vuelve a llegar al Playground.
- Interruptor de apagado con una variable de entorno, por si los mantenedores lo piden.
- Aviso previo al jugador: «Tu código se enviará a play.rust-lang.org, el servicio oficial del proyecto Rust, para compilarlo. No se guarda en nuestro servidor». Botón: «Enviar mi código al compilador».
- El formato exacto de la petición y la respuesta de `/execute` se toma del cliente oficial del Playground **[a verificar]**.

### 4.9 Guardado de progreso

Un solo tipo, versionado, en `nucleo`:

```rust
#[derive(Serialize, Deserialize)]
pub struct Partida {
    pub version: u32,                              // para migrar partidas antiguas
    pub alias: String,                             // «El Gato» por defecto, como hoy
    pub niveles: BTreeMap<NivelId, EstadoNivel>,
    pub logros: BTreeSet<LogroId>,
    pub botin: u32,
    pub estadisticas: Estadisticas,
    pub ajustes: Ajustes,
    pub actualizado_ms: f64,
}
```

Detrás de un trait con dos implementaciones, elegidas al arrancar según exista `window.__TAURI__`:

| | Web | Escritorio |
|---|---|---|
| Dónde | `localStorage` (vía `leptos-use-storage`), clave `revientacajas.partida.v1` | Archivo JSON en la carpeta de datos de la app (`tauri-plugin-store`) |
| Cuándo | Tras cada evento relevante, con un retardo de 500 ms para agrupar escrituras | Igual |
| Copia de seguridad | «Exportar partida a un archivo» (descarga un `.json`) e «Importar partida» | Igual, con el diálogo nativo (`tauri-plugin-dialog`) |
| Persistencia | Se pide `navigator.storage.persist()`; aun así, Safari puede borrar datos de sitios que no visitas en días, por eso se recuerda exportar | Permanente |
| Migraciones | `migraciones.rs`: funciones `v1_a_v2`, probadas con partidas de ejemplo guardadas en el repositorio | Igual |

Una partida exportada desde la web se puede importar en el escritorio y al revés: es el mismo `struct`. Sincronización en la nube: fuera de v1 (se podría añadir con Cloudflare D1 y un código de recuperación anónimo).

### 4.10 Audio

Un módulo `plataforma/audio.rs` sobre la **Web Audio API** (`web-sys`): un `AudioContext`, tres buses con su `GainNode` (música, efectos, ambiente) conectados a los volúmenes de Ajustes, y los sonidos cortos decodificados una vez en `AudioBuffer`.

- El contexto de audio se crea tras el primer clic («Seguir con el golpe»), como exigen los navegadores.
- La música se pausa cuando la pestaña queda oculta (`visibilitychange`).
- Formato: MP3 o M4A para máxima compatibilidad; Opus donde se compruebe que todos los destinos lo reproducen **[a verificar en Safari]**. WebView2 se basa en Chromium y lo reproduce.
- Inventario inicial: clic del dial, cerrojo que cede, alarma, sirena lejana, cajón de pistas, monedas, logro, ambiente de ciudad lluviosa, tema de jazz noir para el mapa. Fuentes con licencia CC0 o encargadas; todo listado en `/creditos`.
- **Subtítulos de sonido** opcionales («[Suena la alarma]») en una región `aria-live`. Ningún dato del juego depende solo del sonido.

### 4.11 Assets 2D y 3D

**2D:**

- Ilustraciones (ciudad, edificios del mapa, El Tuerto, insignias, iconos) en **Inkscape** como SVG. `cargo xtask` las limpia con `usvg` y las convierte en componentes de Leptos (`<Icono nombre=Icono::Llave/>`) para heredar colores del tema por `currentColor` y variables CSS.
- Iconos siempre acompañados de texto visible o `aria-label`; decorativos con `aria-hidden="true"`.
- La ciudad del título en capas SVG con un ligero paralaje que responde al puntero (no se mueve sola).

**3D (Blender 5.2, renderizado previo):**

- Las tres cajas (Hucha, Fuerte, Banco) y la puerta de la bóveda se modelan en Blender y se **renderizan a secuencias de fotogramas** con un script reproducible:

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b arte\blender\cajas.blend `
  -P arte\scripts\render_secuencias.py -- --caja banco --modo noche --salida arte\salida\banco_noche
```

- El mismo modelo da **dos estilos**: noche, con iluminación realista de farola de sodio y luna; día, con contornos tipo plano técnico (modificador Line Art de Grease Pencil o Freestyle), que encaja con el cianotipo. Así el 3D aporta coherencia entre modos sin coste en tiempo de ejecución.
- `cargo xtask empaquetar-sprites` (crate `image`) junta los fotogramas en hojas de sprites con un índice JSON. Formato final (AVIF o WebP) a decidir en la fase 0 según peso y calidad.
- **Dial interactivo**: arrastrar con el puntero o pulsar las flechas cambia el fotograma del dial (36 posiciones); el sonido del clic acompaña cada muesca. Es movimiento que responde a una acción, así que se mantiene incluso con movimiento reducido (sin inercia).
- **Puerta de la bóveda**: hoja de sprites para el giro de la rueda + transformaciones 3D de CSS (`perspective`, `rotateY`) para la apertura.

**3D en tiempo real**: no está en v1. Si más adelante se quiere una «vitrina de trofeos» girable, existen dos caminos: el crate `three-d` 0.19 (Rust, WebGL2) en una ruta cargada aparte, o el componente web `<model-viewer>` con archivos glTF exportados desde Blender (JavaScript). Es la debilidad más clara frente a Bevy (ver sección 7).

### 4.12 Español en todo

- **Contenido** (lecciones, retos, guiones, logros, errores explicados): en archivos RON de `contenido/`, en español neutro con tuteo y comillas angulares «» como el juego actual.
- **Textos de interfaz**: centralizados en `app/src/textos.rs` como funciones con tipos, no como cadenas sueltas. Los plurales se resuelven con un `match`, que es Rust didáctico y comprobado en compilación:

```rust
pub fn intentos_restantes(n: u32) -> String {
    match n {
        0 => "No te quedan intentos".to_string(),
        1 => "Te queda 1 intento".to_string(),
        n => format!("Te quedan {n} intentos"),
    }
}
```

- **Por qué no un sistema de traducción todavía**: el juego es solo en español; `leptos_i18n` duplicaría dependencias (ver 3.1). Si algún día se traduce, la migración natural es a Fluent (`fluent-templates` 0.15.1), el mismo formato que usa la infraestructura de diagnósticos de `rustc`.
- **Números**: `Intl.NumberFormat` del navegador (vía `js-sys`) con el idioma del navegador si empieza por `es`, y `es` en otro caso (1.240 en España, 1,240 en algunos países de América; el navegador sabe cuál usar).
- **Palabras clave de Rust** (`let`, `mut`, `match`) y nombres de la biblioteca estándar se mantienen en inglés, porque así se escriben. Los conceptos se dan en español con el término inglés la primera vez: «propiedad (*ownership*)», «préstamo (*borrowing*)», «tiempo de vida (*lifetime*)». El glosario recoge ambos.
- **Errores del compilador**: `rustc` no ofrece mensajes en español. Se muestra el mensaje original (para que el jugador aprenda a leerlo, como enseña hoy el README) junto a la **explicación del jefe** en español, elegida por el código de error.
- `<html lang="es">` para que los lectores de pantalla pronuncien bien; los fragmentos de código llevan `lang="en"` cuando se leen en voz alta.

### 4.13 Accesibilidad

| Área | Medida |
|---|---|
| Teclado | Todo se puede hacer sin ratón; orden de foco lógico; `<dialog>` nativo para menús; atajos visibles y desactivables; dial con flechas. |
| Foco visible | Anillo de foco propio de 3 px en `--c-sirena` con separación, contraste ≥ 3:1 sobre cualquier fondo; nunca `outline: none` sin sustituto. |
| Lectores de pantalla | HTML semántico (`<main>`, `<nav>`, `<button>`, `<fieldset>` con `<legend>` para opciones); regiones `aria-live` para resultados, logros y narración; SVG con `<title>` y `<desc>`; código con números de línea fuera del texto leído. Pruebas manuales con **NVDA** y **Narrador** de Windows. |
| Movimiento reducido | Respeta `prefers-reduced-motion` y además tiene ajuste propio; sin paralaje, sin desplazamientos, fundidos de 120 ms; la animación de la bóveda se sustituye por un fundido y el número de botín se actualiza directamente. |
| Tamaño de texto | De 87,5 % a 150 % desde Ajustes, además del zoom del navegador (todo en `rem`); el diseño se reorganiza en lugar de cortar texto. |
| Color | Contraste AA comprobado (4.4); alarma y éxito nunca dependen solo del color; modo de alto contraste. |
| Sonido | Subtítulos de sonido; nada importante solo por audio. |
| Tiempo | Ningún reto tiene límite de tiempo por defecto (si el diseño de juego añade un modo contrarreloj, es opcional). |
| Lectura | Atkinson Hyperlegible; líneas de 60–68 caracteres; párrafos cortos en los briefings. |
| Automatización | `@axe-core/playwright` en CI sobre todas las pantallas, en los dos temas y con movimiento reducido. |

Este es un punto fuerte estructural frente a la opción Bevy, que pinta en un lienzo y tendría que reconstruir a mano todo lo anterior.

### 4.14 Rendimiento y tamaño del WASM

Presupuestos (el CI falla si se superan):

| Recurso | Presupuesto | Notas |
|---|---|---|
| `app_bg.wasm` comprimido con gzip | **≤ 400 KB** (objetivo 300 KB) | **[estimación]** a confirmar en la fase 0 con la app esqueleto |
| JS de `wasm-bindgen` + `tema-inicial.js` | ≤ 30 KB | |
| CSS | ≤ 40 KB | |
| Fuentes (3 archivos `woff2`, subconjunto latino) | ≤ 150 KB | |
| Arte del primer nivel | ≤ 600 KB | El resto de niveles se descarga al entrar en ellos |
| CodeMirror | ≤ 200 KB comprimido | Solo al abrir el taller o un reto de escribir |
| Tiempo hasta poder jugar en un móvil medio con 4G | ≤ 4 s | Pantalla de carga en CSS mientras tanto |
| Animaciones | 60 fps en un portátil modesto | Solo se animan `transform` y `opacity` |

Técnicas:

- Perfil `release` con `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, y `wasm-opt -Oz` desde Trunk (`data-wasm-opt="z"`).
- Evitar `format!` en caminos calientes y dependencias pesadas en el WASM (nada de `syn`, `regex` o `serde_json` donde baste otra cosa).
- **Contenido por nivel**: en desarrollo, los `.ron` se leen con `fetch` (recarga sin recompilar); en la versión publicada, `xtask` los convierte a `postcard` (binario compacto) y cada nivel se descarga al entrar. El WASM no lleva dentro el temario entero.
- Trunk añade un hash a los nombres de archivo; Cloudflare los sirve con caché de un año y compresión Brotli automática.
- Lo que **no** se puede hacer con Trunk: dividir el propio WASM en trozos (`#[lazy]` de Leptos 0.8 solo funciona con `cargo-leptos --split`, y hay una incidencia abierta en Trunk). Si el WASM crece más de la cuenta, se valora pasar a cargo-leptos en modo CSR **[a verificar si cargo-leptos lo permite sin servidor]** o mover más peso a datos descargables.
- Rendimiento en ejecución: Leptos no tiene DOM virtual; una escena de memoria cambia unas decenas de atributos por paso. No es un cuello de botella.

### 4.15 Móvil y diseño adaptable

- Rejilla CSS con *container queries*: la mesa del golpe pasa de dos columnas a una por debajo de unos 720 px, con la cerradura fija abajo como hoja (ver el esquema de 4.4).
- Unidades `dvh` y `env(safe-area-inset-*)` para que la barra del navegador y la muesca del teléfono no tapen botones.
- Zonas táctiles de 44 × 44 px como mínimo.
- El código no se parte por defecto: desplazamiento horizontal, con el ajuste «Partir líneas de código» disponible. Las líneas de los retos no pasan de 60 columnas.
- En móvil se priorizan retos de tocar (elegir, ordenar, huecos con una paleta de fichas en vez del teclado del sistema). El taller no existe en móvil (es del escritorio).
- El edificio en corte usa `viewBox` y se reorganiza en vertical en pantallas estrechas (la función `disponer` recibe el ancho disponible).
- Tauri 2 puede generar apps de Android e iOS en el futuro con el mismo frontend; no está en el alcance.

---

## 5. Despliegue y CI

### 5.1 Web

**Recomendación: Cloudflare Workers con archivos estáticos (modo solo archivos)**, no Pages. A fecha de diciembre de 2026 Cloudflare no ha retirado Pages, pero su documentación recomienda Workers para proyectos nuevos y las funciones nuevas llegan a Workers. Las peticiones a archivos estáticos son gratuitas e ilimitadas en el plan gratuito.

`deploy/wrangler.jsonc`:

```jsonc
{
  "name": "revientacajas",
  "compatibility_date": "2026-12-01",
  "assets": {
    "directory": "../app/dist",
    "not_found_handling": "single-page-application"
  }
  // Solo si se activa el proxy del Playground:
  // "main": "../proxy/build/worker/shim.mjs",
  // "assets": { ..., "run_worker_first": ["/api/*"] }
}
```

`app/public/_headers` (Workers lo respeta si está en la carpeta de archivos):

```text
/*
  Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; img-src 'self' data:; media-src 'self'; connect-src 'self'; frame-ancestors 'none'
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()
/*.wasm
  Cache-Control: public, max-age=31536000, immutable
/index.html
  Cache-Control: no-cache
```

`'wasm-unsafe-eval'` es necesario para instanciar WebAssembly con una CSP estricta.

**Dominios.** Propuesta: `revientacajas.joseardiles.online` pasa a servir el juego nuevo (dominio personalizado del Worker) y el juego de terminal se mueve a un subdominio de primer nivel, por ejemplo `terminal-revientacajas.joseardiles.online`, que sigue apuntando por el túnel a ttyd en la VM de Oracle. Ojo: un subdominio de segundo nivel como `clasico.revientacajas.joseardiles.online` **no** lo cubre el certificado universal gratuito de Cloudflare (que cubre `*.joseardiles.online`, un solo nivel).

**Alternativa en la VM de Oracle**: servir `dist/` con Caddy o nginx detrás del túnel actual. Funciona, pero añade mantenimiento y no aporta nada frente a Workers para un sitio estático.

### 5.2 Escritorio (Windows)

- **Formatos**: instalador NSIS (`-setup.exe`) en modo «solo para este usuario» (no pide permisos de administrador) y MSI (WiX v3) para quien lo prefiera. El MSI solo se genera en Windows.
- **WebView2**: Windows 10 (desde abril de 2018) y Windows 11 ya lo incluyen; modo `downloadBootstrapper` (0 MB extra). Para equipos sin conexión, `offlineInstaller` añade unos 127 MB.
- **Tamaño del instalador**: el binario de Tauri + wasmtime + el `dist/` de la web. Wasmtime añade varios MB al binario **[estimación: 10–20 MB en total, se mide en la fase 0]**.
- **Firma de código**: sin firmar, Windows SmartScreen mostrará un aviso de «editor desconocido» las primeras veces. Opciones: aceptar el aviso al principio y explicarlo en la página de descarga, o un certificado de firma (Azure Trusted Signing u otro) con coste mensual. Decisión del usuario.
- **Actualizaciones**: `tauri-plugin-updater` con un manifiesto firmado (clave privada como secreto de GitHub) publicado en GitHub Releases.
- **Requisito para el taller**: Rust instalado con `rustup` y el target `wasm32-wasip1`. El taller guía la instalación (ver 4.8). El resto del juego funciona sin Rust.

### 5.3 CI/CD en GitHub Actions

Acciones con su última versión publicada comprobada: `Swatinem/rust-cache` v2.9.3, `taiki-e/install-action` v2.91.2, `cloudflare/wrangler-action` v4.1.3, `tauri-apps/tauri-action` v1.0.0, `dtolnay/rust-toolchain` (rama `stable`).

```yaml
# .github/workflows/ci.yml (resumen)
name: ci
on: [push, pull_request]
jobs:
  nucleo:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { components: "rustfmt, clippy" }
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --exclude escritorio -- -D warnings
      - run: cargo test            # crates puros, segundos

  verificar-retos:               # la verdad la decide rustc
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: "wasm32-wasip1" }
      - uses: Swatinem/rust-cache@v2
      - run: cargo xtask verificar-retos
      - run: cargo xtask verificar-guiones   # el comprobador de juguete coincide con rustc

  web:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: "wasm32-unknown-unknown" }
      - uses: Swatinem/rust-cache@v2
      - uses: taiki-e/install-action@v2
        with: { tool: trunk }
      - uses: actions/setup-node@v4
        with: { node-version: 24 }
      - run: npm ci --prefix app/js/editor
      - run: trunk build --release
        working-directory: app
      - run: cargo xtask presupuesto app/dist   # falla si el WASM supera el límite
      - run: npx playwright install --with-deps chromium webkit
      - run: npx playwright test              # recorridos + axe + capturas noche/día
      - if: github.ref == 'refs/heads/main'
        uses: cloudflare/wrangler-action@v4
        with:
          apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          command: deploy --config deploy/wrangler.jsonc
```

```yaml
# .github/workflows/escritorio.yml (resumen): al crear una etiqueta v*
on:
  push:
    tags: ["v*"]
jobs:
  windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: "wasm32-unknown-unknown" }
      - uses: Swatinem/rust-cache@v2
      - uses: taiki-e/install-action@v2
        with: { tool: trunk }
      - uses: tauri-apps/tauri-action@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
        with:
          projectPath: escritorio
          tagName: ${{ github.ref_name }}
          releaseName: "Revientacajas ${{ github.ref_name }}"
          releaseDraft: true
```

El usuario decide cuándo publicar (las versiones quedan en borrador) y cuándo desplegar; el despliegue web automático en `main` se puede cambiar a manual (`workflow_dispatch`) si lo prefiere. Las versiones exactas de `actions/checkout` y `actions/setup-node` se fijan al crear los archivos **[a verificar]**.

---

## 6. Experiencia de desarrollo

### 6.1 Tiempos de compilación

| Operación | Tiempo esperado | Fiabilidad |
|---|---|---|
| `cargo test` de los crates puros (incremental) | 2–6 s | [estimación] |
| Primera compilación de la app WASM | 1,5–4 min | [estimación] |
| Recompilación incremental de la app WASM tras cambiar un componente | 4–15 s | [estimación; criterio de la fase 0: ≤ 20 s] |
| Cambio solo de CSS | 1–2 s (Cargo no recompila nada) | [estimación] |
| Primera compilación de Tauri (cientos de crates) | 3–8 min | [estimación] |
| Recompilación incremental del backend de escritorio | 5–20 s | [estimación] |

Mitigaciones: los crates puros se prueban en nativo sin pasar por WASM; dependencias optimizadas en desarrollo (`[profile.dev.package."*"]`), carpeta `target/` excluida de Defender, Unidad de desarrollo de Windows 11 si hace falta, y `rust-cache` en CI.

### 6.2 Recarga en caliente

Es el punto débil de Leptos con Trunk, y se compensa así:

1. **CSS**: casi instantáneo. La mayor parte del trabajo visual (colores, espaciados, animaciones) es CSS.
2. **Contenido**: en desarrollo los `.ron` se leen con `fetch` y un botón «Recargar contenido» (o un sondeo cada segundo) los vuelve a cargar **sin recompilar**. Escribir retos, briefings y guiones no requiere esperar al compilador.
3. **Rust de la interfaz**: Trunk recompila y recarga. Para no perder el sitio, hay rutas de desarrollo que llevan directamente a cualquier estado (`/dev/reto/propiedad-03?estado=fallado`) y una **galería de componentes** propia (`/dev/galeria`) con cada componente en sus variantes, ambos temas y movimiento reducido.
4. **Experimental**: `dx serve --hot-patch --platform web` funciona con Leptos según un ejemplo del propio repositorio, pero está marcado como prueba de concepto y reinicia las señales. Se puede probar; no se depende de ello.

### 6.3 Depuración

- `console_error_panic_hook` para ver los `panic!` con su mensaje en la consola.
- `log` o `tracing` hacia la consola del navegador.
- Chrome y Edge pueden recorrer el código Rust dentro del WASM con información DWARF (extensión «C/C++ DevTools Support (DWARF)»), con limitaciones.
- Tauri abre las herramientas de desarrollo de WebView2 en compilaciones de depuración; el backend se depura con VS Code y el depurador de C++ de Microsoft o CodeLLDB.
- La mayoría de errores de lógica se cazan antes, en las pruebas nativas de los crates puros.

### 6.4 Pruebas

| Capa | Herramienta | Qué prueba |
|---|---|---|
| Lógica (retos, logros, migraciones) | `cargo test` | Evaluación de respuestas, logros por eventos, migración de partidas |
| Visualizaciones | `insta` + `proptest` | Instantáneas de `disponer(escena)`; propiedades del comprobador de préstamos (por ejemplo: nunca hay dos pases exclusivos a la vez) |
| Contenido | `cargo xtask verificar-retos` | Que cada reto diga la verdad según `rustc` |
| Código del navegador | `wasm-bindgen-test` | Almacenamiento, audio simulado, tema |
| De extremo a extremo | Playwright + axe | Recorridos completos, accesibilidad y capturas en noche y día |
| Taller | `cargo test -p taller` | Bucle infinito cortado a tiempo, salida enorme recortada, `include_str!` rechazado, errores JSON bien leídos |

### 6.5 Curva de aprendizaje y cómo podrá contribuir el jugador

Siendo honestos: **Leptos no es código de principiante.** Usa closures `move`, genéricos, `impl Trait` y macros, y sus errores de tipos pueden ocupar una pantalla. Por eso la arquitectura separa capas y propone una **escalera de contribución** en `CONTRIBUIR.md`:

| Escalón | Qué tocas | Rust que necesitas | Ejemplo |
|---|---|---|---|
| 1 | `contenido/*.ron` | Leer Rust (etapas 1–4) | Añadir un reto o corregir una explicación |
| 2 | `crates/nucleo`, `crates/retos` | Etapas 1–8: `struct`, `enum`, `match`, `Option`, `Result` | Un tipo de logro nuevo con su prueba |
| 3 | `crates/memoria`, `crates/resaltador` | Etapas 9–12: módulos, traits, pruebas, iteradores | Una operación nueva en el edificio en corte |
| 4 | `app/` (Leptos) | Closures, genéricos, señales | Un componente nuevo en la galería |
| 5 | `escritorio/`, `crates/taller` | `async`, procesos, seguridad | Mejorar el taller |

Medidas para suavizar el escalón 4: componentes pequeños con propiedades tipadas, `.into_any()` donde los tipos se disparan, y una sección de `CONTRIBUIR.md` con los errores típicos de Leptos explicados en español. Lo que el jugador aprende en el juego (propiedad, préstamos, `enum`, `match`, traits) es exactamente lo que necesita para leer los escalones 2 y 3, que es donde está la mayor parte de la lógica.

---

## 7. Riesgos y debilidades

| # | Riesgo o debilidad | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| 1 | **Desarrollo más lento** que con TypeScript: compilación, recarga en caliente limitada, menos bibliotecas | Alta | Medio | CSS y contenido sin recompilar; rutas de desarrollo y galería; criterio de la fase 0 (≤ 20 s); plan B Dioxus |
| 2 | **Cambios en Leptos** (0.9 en RC; ecosistema que tarda en seguir) | Media | Medio | Fijar versiones; migrar en una rama; lógica fuera de `app/` |
| 3 | **Ecosistema de animación más pobre** que JS (no hay GSAP, Motion o Rive nativos) | Alta | Bajo-medio | CSS + Web Animations API cubren lo que pide el diseño (un momento orquestado, movimiento escaso); si hiciera falta, Rive o Lottie por interop (sería más JS) |
| 4 | **No es todo Rust**: CodeMirror es JS | Segura | Bajo | Aislado en un módulo con una API de cuatro funciones; el 90 % de los retos usa el resaltador propio en Rust |
| 5 | **3D en tiempo real débil** | Segura | Bajo para este juego | Renders de Blender en dos estilos, CSS 3D; `three-d` o `<model-viewer>` si algún día hace falta |
| 6 | **WASM inicial mayor** que una app Svelte o React pequeña (cientos de KB frente a decenas) | Alta | Bajo | Presupuesto en CI; pantalla de carga en CSS; contenido y CodeMirror bajo demanda; caché de un año |
| 7 | **Leptos no permite dividir el WASM con Trunk** | Segura | Bajo | Mover peso a datos; valorar cargo-leptos si crece |
| 8 | **Contribuir a la interfaz es difícil para un principiante** | Alta | Medio | Escalera de contribución; la lógica didáctica está en crates sencillos |
| 9 | **Rust Playground**: sin condiciones publicadas para terceros, puede cambiar o pedir que no se use | Media | Bajo (es opcional) | v1 no depende de él; permiso previo; proxy con caché, límites e interruptor de apagado |
| 10 | **El taller exige instalar Rust** | Segura | Medio | Guía integrada; el resto del juego funciona sin Rust; compilar a `wasm32-wasip1` evita MSVC [a verificar] |
| 11 | **Seguridad del taller** (bucles infinitos, salidas gigantes, lectura de archivos al compilar) | Media | Medio | wasmtime sin carpetas ni red, combustible, límites de memoria y salida; Job Object para `rustc`; rechazo de `include_*!`/`env!`; pruebas específicas |
| 12 | **Diferencias entre WebView2 y otros navegadores** (Safari sobre todo) | Media | Bajo | Playwright con Chromium y WebKit en CI |
| 13 | **Safari puede borrar `localStorage`** de sitios poco visitados | Media | Medio | `navigator.storage.persist()`, recordatorio de exportar, exportación en un clic |
| 14 | **SmartScreen** avisa con instaladores sin firmar | Alta | Bajo-medio | Explicarlo en la página de descarga; firma de código si se decide pagarla |
| 15 | **Dependencia de pocas personas** en Leptos (mantenedor principal muy concentrado) | Baja-media | Alto si ocurre | El plan B y la separación por capas limitan el daño |
| 16 | **Guiones de animación escritos a mano** pueden contradecir al compilador | Media | Alto (enseñaría algo falso) | `cargo xtask verificar-guiones` compara el comprobador de juguete con `rustc` en cada cambio |

---

## 8. Autoevaluación

Escala de 1 a 10, donde 10 es mejor. En **riesgo técnico**, 10 significa riesgo mínimo.

| Criterio | Nota | Justificación |
|---|---|---|
| Riqueza de UI y animación | **8** | Todo el poder de HTML, CSS y SVG, animaciones aceleradas y Web Animations desde Rust. Pierde un punto frente al híbrido TypeScript por no tener GSAP, Motion o Rive nativos, y otro frente a Bevy en efectos de partículas o 3D. |
| Calidad de las visualizaciones didácticas | **9** | SVG nítido a cualquier tamaño, temas por variables CSS, modelo de escenas probado y comprobado contra `rustc`, texto accesible en cada paso. |
| Editor de código | **7** | CodeMirror 6 funciona bien, pero es una isla de JS con interop manual; el híbrido TypeScript lo integra de forma nativa (9). El resaltador propio en Rust es un extra pedagógico. |
| Web + escritorio | **9** | Mismo `.wasm` en ambos; Tauri 2 es maduro (instaladores, actualizador, capacidades). El taller con wasmtime da aislamiento real. |
| Velocidad de desarrollo | **5** | Compilaciones y recarga en caliente por detrás de Vite + TypeScript. Mitigado, no resuelto. |
| Mantenibilidad | **8** | Un solo lenguaje y un solo modelo de tipos; contenido como datos validados por el compilador real; capas sin dependencias cruzadas. Resta la evolución rápida del framework. |
| Valor pedagógico (el juego como ejemplo de Rust) | **10** | Todo el juego es Rust comentado en español; retos con código real del propio juego; ruta de contribución alineada con el temario. Ninguna otra opción llega aquí en la interfaz. |
| Accesibilidad | **9** | DOM semántico, lectores de pantalla, teclado, temas y movimiento reducido con herramientas estándar; axe en CI. |
| Tamaño y rendimiento | **7** | Rendimiento en ejecución excelente; descarga inicial mayor que un frontend JS ligero; sin división del WASM con Trunk. |
| Riesgo técnico | **6** | Framework antes de 1.0 con una versión mayor en camino, editor por interop, taller con piezas nuevas (wasmtime, `wasm32-wasip1`). Todo con mitigación y con plan B. |

**Dónde ganan las otras opciones, para que el juez lo tenga claro:**

- **Bevy** gana en «sensación de videojuego»: 3D en tiempo real, partículas, sombras, cámara, y un ECS que también es Rust didáctico. Pierde en texto largo, editor de código, accesibilidad y tamaño de descarga web.
- **El híbrido TypeScript + núcleo Rust** gana en velocidad de desarrollo, editor (CodeMirror o Monaco nativos), bibliotecas de animación y facilidad para encontrar ayuda. Pierde en valor pedagógico (la interfaz que el jugador ve no es Rust) y obliga a mantener la frontera de tipos entre dos lenguajes.
- **Esta propuesta** gana cuando el objetivo principal es que **el propio juego enseñe Rust**, incluido su código, y cuando se quiere una interfaz rica, accesible y coherente entre web y escritorio con un solo lenguaje.

---

## 9. Fase 0: prototipo de validación

Antes de comprometerse, una o dos semanas de prototipo que validan o tumban las afirmaciones marcadas como estimación o «a verificar».

| # | Qué se construye | Criterio de éxito |
|---|---|---|
| 1 | App Leptos 0.8 CSR con router, tres pantallas (título, mapa, cerradura), tokens de color y tema día/noche sin destello | WASM ≤ 300 KB comprimido; Lighthouse de accesibilidad ≥ 95 |
| 2 | Edificio en corte con el guion «mover un `String`» (6 pasos) | 60 fps en un portátil modesto; versión con movimiento reducido; NVDA lee la narración de cada paso |
| 3 | CodeMirror 6 cargado bajo demanda, con tema por variables CSS y diagnósticos subrayados | Funciona en Chrome, Firefox, Safari (WebKit) y WebView2; CSP estricta sin errores |
| 4 | Tauri 2 con el taller: `rustc` a `wasm32-wasip1` y ejecución en wasmtime | En **Windows Sandbox** sin Visual Studio Build Tools: compila y ejecuta un «hola»; un bucle infinito se corta en ≤ 2 s; una salida de 10 MB se recorta a 64 KB |
| 5 | Medición de tiempos en el PC del usuario | Recompilación incremental de la app ≤ 20 s |
| 6 | Despliegue de prueba en Workers (URL de vista previa) | Carga en ≤ 4 s en móvil 4G simulado |
| 7 | `cargo xtask verificar-retos` con 10 retos reales | Detecta un reto mal etiquetado a propósito |

Regla de decisión: si fallan el 4 o el 5, o dos cualesquiera de los demás, se reabre la elección (plan B Dioxus o arquitectura C).

---

## 10. Registro de verificación

| Afirmación | Estado | Cómo |
|---|---|---|
| Leptos estable 0.8.23; 0.9.0-rc2 del 4-dic-2026 | Verificado | API de crates.io, versiones de GitHub, búsqueda web |
| `leptos-use` 0.20 depende de `leptos ^0.8` y reparte sus funciones en sub-crates (reexportaciones obsoletas en el crate paraguas) | Verificado | Dependencias en crates.io, docs.rs |
| `leptos_i18n` 0.6.4 depende de `leptos-use ^0.19`; `thaw` 0.4.8 de `leptos ^0.7` | Verificado | Dependencias en crates.io |
| Dioxus estable 0.7.10 (CLI 0.7.12); 0.8.0-alpha.4 con cambios incompatibles | Verificado | crates.io, GitHub, notas de versión |
| Dioxus 0.7 aplica parches de Rust en caliente (Subsecond) | Verificado | Notas de la versión 0.7.0, docs.rs de `subsecond` |
| Hot-patch de Leptos con `dx` es una prueba de concepto que reinicia señales | Verificado | README del ejemplo en el repositorio de Leptos |
| División del WASM en Leptos solo con `cargo-leptos --split`, no con Trunk | Verificado | Libro de Leptos e incidencias públicas |
| Tauri estable 2.13.1 (3.0 en alfa); guía oficial para Leptos con Trunk, puerto 1420, `withGlobalTauri` | Verificado (la guía dice estar al día para Leptos 0.6) | crates.io, documentación de Tauri |
| Instaladores NSIS y MSI; MSI solo en Windows; modos de WebView2 y su tamaño | Verificado | Documentación de Tauri |
| CodeMirror 6: `@codemirror/view` 6.44.3, `lang-rust` 6.0.2; Monaco 0.58.0 | Verificado | Registro de npm |
| `wasm-bindgen` no resuelve importaciones de npm en módulos locales; patrón ESM empaquetado con esbuild | Verificado | Discusión en el repositorio de Leptos, proyectos públicos |
| La API del Playground responde con `access-control-allow-origin: *` | Verificado | Petición OPTIONS propia el 16-12-2026 |
| El README del Playground no publica condiciones para terceros; el contenedor no tiene red y limita memoria y tiempo | Verificado | README de rust-lang/rust-playground |
| Hay varios proyectos de `rustc` en el navegador activos en 2026 (descargas grandes, COOP/COEP) | Verificado | Búsqueda web |
| Cloudflare recomienda Workers para sitios nuevos; Pages sin fecha de retirada; archivos estáticos gratuitos | Verificado (fuentes mayoritariamente de terceros) | Búsqueda web |
| *Binding* de limitación de Cloudflare: periodos de 10 o 60 s, recuentos aproximados | Verificado | Documentación de Cloudflare |
| Atkinson Hyperlegible Next y Mono, y Big Shoulders Stencil, en Google Fonts con licencia OFL | Verificado | Búsqueda web |
| Contrastes de la paleta | Verificado | Cálculo con la fórmula de WCAG 2.1 |
| Targets `wasm32-wasip1` y `wasm32-unknown-unknown` disponibles en Rust 1.100 | Verificado | `rustup target list` en el equipo del usuario |
| Compilar a `wasm32-wasip1` en Windows sin MSVC | **A verificar** | Fase 0, prueba 4 |
| Tamaños del WASM y de CodeMirror, tiempos de compilación | **Estimación** | Fase 0, pruebas 1, 3 y 5 |
| Formato exacto de la API `/execute` del Playground | **A verificar** | Leer el cliente oficial antes de activar la opción B |
| Soporte de Opus en Safari | **A verificar** | Fase 0 |

---

## 11. Fuentes

- [Leptos: versión v0.9.0-rc0](https://github.com/leptos-rs/leptos/releases/tag/v0.9.0-rc0)
- [Seguimiento de versiones de Leptos v0.9.0-rc2 (rust-web-digest)](https://github.com/melokki/rust-web-digest/issues/234)
- [Ejemplo de hot-patch con Subsecond en Leptos](https://github.com/leptos-rs/leptos/blob/main/examples/subsecond_hot_patch/README.md)
- [Libro de Leptos: optimizar el tamaño del WASM](https://book.leptos.dev/deployment/binary_size.html)
- [Discusión de Leptos sobre dependencias JS de npm](https://github.com/leptos-rs/leptos/discussions/1708)
- [Versiones de Dioxus](https://github.com/dioxuslabs/dioxus/releases)
- [Dioxus v0.7.0](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.0)
- [Dioxus v0.8.0-alpha.3](https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.3)
- [Documentación de `subsecond`](https://docs.rs/subsecond/latest/subsecond/)
- [Comparativa Dioxus, Yew y Leptos en 2026 (pistack.xyz)](https://www.pistack.xyz/posts/2026-08-29-dioxus-vs-yew-vs-leptos-rust-wasm-frameworks-comparison/)
- [Leptos frente a Dioxus 2026 (rustify.rs)](https://rustify.rs/articles/leptos-vs-dioxus-rust-frontend-2026)
- [Tauri 2: guía para Leptos](https://v2.tauri.app/start/frontend/leptos/)
- [Tauri 2: desarrollo](https://v2.tauri.app/develop/)
- [Tauri 2: instalador de Windows](https://v2.tauri.app/distribute/windows-installer/)
- [Talkie: Tauri 2 + Leptos + CodeMirror 6](https://github.com/haakon-kohler/Talkie)
- [hero-web: Leptos + Trunk + esbuild con gancho pre_build](https://github.com/heroartz/hero-web)
- [RFC 006 de wasm-bindgen: dependencias JS locales](https://rustwasm.github.io/rfcs/006-local-js-dependencies.html)
- [rust-lang/rust-playground](https://github.com/rust-lang/rust-playground)
- [Ruta de aprendizaje de Rust con el Playground (borrador, otro proyecto)](https://github.com/tomahim/vibe-code-apps/issues/62)
- [Rust playground with the top 10k crates (foro de usuarios de Rust)](https://users.rust-lang.org/t/rust-playground-with-the-top-10k-crates/75746?page=2)
- [rubrc: compilador de Rust en el navegador](https://github.com/oligamiq/rubrc)
- [Mearman/wasm-rustc](https://github.com/Mearman/wasm-rustc)
- [iamacoffeepot/wasm-rustc](https://github.com/iamacoffeepot/wasm-rustc)
- [CogWasm](https://github.com/TeamNodeCraft/CogWasm)
- [Cloudflare: binding de limitación de peticiones](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/)
- [Cloudflare Pages frente a Workers en 2026 (cogley.jp)](https://cogley.jp/articles/cloudflare-pages-to-workers-migration)
- [Pages o Workers para un sitio nuevo (The Orange Cloud Report)](https://orangecloud.report/guides/pages-or-workers/)
- [Atkinson Hyperlegible (Wikipedia)](https://en.wikipedia.org/wiki/Atkinson_Hyperlegible)
- [Atkinson Hyperlegible Mono (fontpair)](https://fontpair.co/fonts/google/atkinson-hyperlegible-mono)
- [Big Shoulders (repositorio de XO Type)](https://github.com/xotypeco/big_shoulders)
- [Big Shoulders Stencil (typedex)](https://typedex.to/fonts/big-shoulders-stencil)
- Versiones de crates: API de crates.io (`https://crates.io/api/v1/crates/<nombre>`), consultada el 16-12-2026.
- Versiones de npm: `npm view <paquete> version`, consultado el 16-12-2026.
- Versiones de acciones y herramientas: API de versiones de GitHub, consultada el 16-12-2026.
