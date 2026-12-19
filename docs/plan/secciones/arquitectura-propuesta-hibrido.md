# Propuesta de arquitectura: híbrido web TypeScript + núcleo Rust a WASM

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Para quién es este documento:** para el juez que compara las tres arquitecturas candidatas
> y para quien construya el juego después. Defiende la opción híbrida con honestidad: dice
> dónde gana, dónde pierde y qué cuesta.
>
> **Fecha de verificación de versiones:** 16 de diciembre de 2026 (consultadas en crates.io,
> npm y GitHub ese mismo día; ver la sección 9).

---

## Índice

0. [Ficha rápida](#0-ficha-rápida)
1. [Resumen de la propuesta y por qué encaja](#1-resumen-de-la-propuesta-y-por-qué-encaja)
2. [Stack concreto y estructura del proyecto](#2-stack-concreto-y-estructura-del-proyecto)
3. [Cómo cumple cada requisito](#3-cómo-cumple-cada-requisito)
4. [Despliegue y CI](#4-despliegue-y-ci)
5. [Experiencia de desarrollo](#5-experiencia-de-desarrollo)
6. [Riesgos y debilidades honestas](#6-riesgos-y-debilidades-honestas)
7. [Autoevaluación](#7-autoevaluación)
8. [Plan por fases](#8-plan-por-fases)
9. [Fuentes y verificaciones](#9-fuentes-y-verificaciones)

---

## 0. Ficha rápida

| Pieza | Elección | Versión verificada |
|---|---|---|
| Interfaz | **Svelte 5** + **SvelteKit 3** en modo SPA (adapter-static) | svelte 5.61.1, @sveltejs/kit 3.5.3, adapter-static 4.0.1 |
| Lenguaje de la interfaz | TypeScript (fijado en la rama 6) | typescript 6.0.3 |
| Empaquetador | Vite | vite 8.4.4 |
| Núcleo del juego | Crate Rust puro `nucleo`, compilado a `wasm32-unknown-unknown` | Rust 1.100 estable |
| Puente Rust ↔ TS | wasm-bindgen + tsify (tipos TS generados desde Rust) | wasm-bindgen 0.2.130, tsify 0.5.8 |
| Escritorio | **Tauri 2** (instalador NSIS para Windows) | tauri 2.13.1, @tauri-apps/cli 2.13.1 |
| Editor de código | **CodeMirror 6** + `@codemirror/lang-rust` | codemirror 6.0.2, lang-rust 6.0.2, view 6.44.3 |
| Animación didáctica | GSAP (líneas de tiempo con etiquetas por paso) sobre SVG | gsap 3.15.1 |
| 3D (en un único sitio) | Threlte 8 sobre three.js, modelos glTF hechos en Blender | @threlte/core 8.7.0, three 0.187.0 |
| Componentes accesibles | bits-ui (diálogos, pestañas, deslizadores, interruptores) | bits-ui 2.24.1 |
| Textos de la interfaz | Paraglide JS (mensajes compilados y tipados) | @inlang/paraglide-js 3.5.1 |
| Guardado web | IndexedDB con idb-keyval | idb-keyval 6.3.0 |
| Taller local (escribir código real) | `rustc` del jugador → `wasm32-wasip1` → ejecución en **wasmtime** con límites | wasmtime 51.0.1 (alternativa ligera: wasmi 2.0.6) |
| Web estática | Cloudflare Workers con *static assets* (Pages sigue siendo válido) | wrangler 4.173.1 |
| CI | GitHub Actions + tauri-action + wrangler-action | tauri-action v1, wrangler-action v4.1.3 |

**La tesis en una frase:** las reglas del juego, la corrección de los retos, el progreso y los
logros viven en Rust (el idioma que el jugador aprende); todo lo que se ve, se oye y se toca vive
en la plataforma web, que es la mejor herramienta que existe hoy para interfaces ricas,
accesibles y animadas.

---

## 1. Resumen de la propuesta y por qué encaja

### 1.1 Qué es

Un juego de una sola base de código que se publica de dos formas:

- **Web** (navegador, también móvil): `revientacajas.joseardiles.online`, estática, sin servidor
  que ejecute código. Todo corre en el navegador del jugador.
- **Escritorio** (Windows primero): la misma web dentro de Tauri, con un poder extra: el
  **Taller**, que compila y ejecuta código Rust real escrito por el jugador, aislado en una
  *sandbox* WebAssembly en su propio ordenador.

```mermaid
flowchart LR
    subgraph UI["Interfaz: SvelteKit 3 + TypeScript"]
        P["Pantallas y menús"] --> D["Director de escena<br/>(cola de eventos)"]
        E["Editor CodeMirror 6"]
        V["Visualizador SVG + GSAP<br/>(Mesa y Almacén)"]
        T["Escena 3D Threlte<br/>(carga diferida)"]
        A["Audio Web Audio"]
    end
    subgraph N["nucleo.wasm (Rust)"]
        R["Catálogo de retos"]
        EV["Evaluador"]
        PR["Progreso y economía"]
        L["Motor de logros"]
        TR["Trazas para visualizaciones"]
    end
    subgraph PL["Plataforma (detectada al arrancar)"]
        W["Web: IndexedDB"]
        TA["Tauri: archivo en %APPDATA%<br/>+ Taller (rustc → wasm32-wasip1 → wasmtime)"]
    end
    UI <-->|"tipos generados con tsify"| N
    UI --> PL
```

Vista en capas (de arriba abajo, cada capa solo conoce a la de abajo):

```
┌──────────────────────────────────────────────────────────────────┐
│ PANTALLAS (Svelte)  menú, mapa, cerradura, vitrina, ajustes      │
├──────────────────────────────────────────────────────────────────┤
│ PIEZAS DE UI        botones, barras, medallas, editor, visual    │
├──────────────────────────────────────────────────────────────────┤
│ ESTADO DE UI (TS)   tema, ajustes, cola de animaciones, audio    │
├───────────────────────────────┬──────────────────────────────────┤
│ NÚCLEO (Rust → WASM)          │ PLATAFORMA (TS + Rust de Tauri)  │
│ retos, evaluación, progreso,  │ guardar/cargar, taller local,    │
│ logros, economía, trazas      │ detectar rustc, abrir enlaces    │
└───────────────────────────────┴──────────────────────────────────┘
```

**Regla de oro de la frontera:** la interfaz nunca decide si una respuesta es correcta, cuánto
botín se gana ni qué logro se desbloquea. Pregunta al núcleo y anima lo que el núcleo responde.
Así la lógica se prueba con `cargo test`, sin navegador, y el mismo núcleo puede alimentar
también la versión de terminal.

### 1.2 Por qué encaja con un juego para aprender Rust con interfaz rica

| Necesidad del brief | Por qué el híbrido la resuelve bien |
|---|---|
| Menús, barras, logros, ajustes, modo día/noche | El DOM + CSS es la tecnología más madura del mundo para esto. Temas con variables CSS, transiciones nativas de Svelte, componentes accesibles ya hechos. |
| Explicaciones visuales animadas (ownership, préstamos, stack/heap) | SVG + líneas de tiempo GSAP con una etiqueta por paso: se pueden **reproducir, pausar, avanzar y retroceder** como un depurador. Texto nítido a cualquier tamaño y legible por lectores de pantalla. |
| Editor de código Rust con resaltado | CodeMirror 6 es JavaScript: se integra de forma nativa, sin capas de interoperabilidad. Tiene gramática de Rust, marcadores de errores, huecos editables y soporte móvil. |
| Web y escritorio | Una sola base de código. Tauri reutiliza el mismo `build/` de la web y añade solo lo que exige el sistema operativo. |
| Que fallar enseñe | El núcleo devuelve un veredicto con explicación, pista siguiente y eventos; la UI orquesta alarma + explicación siempre visible. |
| Compilar código real solo en local | Tauri tiene un backend Rust nativo: puede invocar `rustc` y ejecutar el resultado en una *sandbox* WASM con límites de tiempo y memoria. En la web no hay servidor que compilar: no hay riesgo que gestionar. |
| Accesibilidad para principiantes | HTML semántico, foco visible, lector de pantalla y tamaño de texto funcionan "gratis" en el DOM; en un lienzo (canvas) de motor de juegos hay que reconstruirlos a mano. |
| Rust como protagonista | El núcleo es Rust "de libro", comentado en español, ordenado como el Rust Book. Se puede leer desde el propio juego (modo rayos X, sección 3.15). |

### 1.3 Por qué Svelte (y no React ni SolidJS)

| Criterio | Svelte 5 | React 19.3 | SolidJS 2.0 |
|---|---|---|---|
| Animación de UI integrada | `svelte/transition`, `svelte/animate`, clases `Spring` y `Tween` (desde 5.8) y `prefersReducedMotion` (desde 5.7) en el propio framework | Requiere librerías externas (Motion, etc.) | Primitivas mínimas; casi todo externo |
| Accesibilidad | El **compilador avisa** de errores de accesibilidad (falta `alt`, clic sin teclado, roles mal puestos) | Depende de linters externos | Depende de linters externos |
| Peso del runtime | Muy pequeño (compila a JS directo) | El mayor de los tres | Muy pequeño |
| Legibilidad para alguien que empieza | Plantillas casi HTML; reactividad con `$state` / `$derived` explícita | JSX + reglas de hooks (fuente clásica de errores sutiles) | JSX + señales; muy limpio, pero menos material didáctico en español |
| Ecosistema relevante | Threlte (3D declarativo), bits-ui (accesible), SvelteKit (rutas, *service worker*, prerender) | El más grande (react-three-fiber, Radix) | El más pequeño; 2.0 es reciente (diciembre 2026: 2.0.5) |
| Plantilla oficial con Tauri | Sí (`create-tauri-app`) | Sí | Sí |

**Decisión: Svelte 5 + SvelteKit 3 en modo SPA.** React ganaría en tamaño de ecosistema, pero
para este juego lo que más pesa es animar la interfaz con poco código, el aviso de accesibilidad
en compilación y un runtime ligero. SolidJS es técnicamente excelente, pero su 2.0 es muy
reciente y su ecosistema de 3D y componentes accesibles es menor.

> **Nota de versiones:** SvelteKit 3 (estable desde octubre de 2026) elimina `svelte.config.js`:
> la configuración del adaptador pasa al plugin `sveltekit()` de `vite.config.ts`. Además, Kit 3
> declara compatibilidad con TypeScript `^6.0.0 || ^7.1.0`, y la última estable de TS es la
> 7.0.2, que **no** entra en ese rango. Por eso se fija TypeScript 6.0.3 hasta que salga la 7.1
> estable (hoy está en RC).

---

## 2. Stack concreto y estructura del proyecto

### 2.1 Crates de Rust (versiones verificadas en crates.io)

| Crate | Versión | Dónde | Para qué |
|---|---|---|---|
| `serde` | 1.0.230 | núcleo | Serializar retos, progreso y veredictos |
| `serde_json` | 1.0.157 | núcleo | Formato de guardado y de contenido compilado |
| `thiserror` | 2.0.21 | núcleo | Errores del núcleo con mensajes en español |
| `rand` | 0.10.5 | núcleo | Azar del modo clásico (códigos de caja). Ver nota de semilla abajo |
| `wasm-bindgen` | 0.2.130 | fachada wasm | Exportar la API del núcleo a JavaScript |
| `wasm-bindgen-cli` | 0.2.130 | herramienta | Generar el "pegamento" JS. **Debe coincidir exactamente** con la versión del crate |
| `tsify` | 0.5.8 | fachada wasm | Generar tipos TypeScript desde los `struct`/`enum` de Rust |
| `serde-wasm-bindgen` | 0.6.5 | fachada wasm | Pasar datos entre Rust y JS sin JSON intermedio |
| `console_error_panic_hook` | 0.1.7 | fachada wasm | Mostrar los `panic!` en la consola del navegador (crate antiguo pero estable) |
| `wasm-bindgen-test` | 0.3.80 | pruebas | Probar la fachada dentro de un navegador real |
| `toml` | 1.2.3 | xtask | Leer los retos escritos en TOML |
| `pulldown-cmark` | 0.13.6 | xtask | Convertir briefings en Markdown a HTML **en tiempo de compilación** |
| `syn` | 3.0.10 | xtask y taller | Analizar código Rust: validar contenido y prefiltrar el código del Taller |
| `insta` | 1.49.0 | pruebas | Instantáneas de salidas del compilador y de veredictos |
| `proptest` | 1.12.0 | pruebas | Pruebas de propiedades del evaluador (normalización de respuestas) |
| `tauri` | 2.13.1 | escritorio | Ventana, comandos, canales de eventos |
| `tauri-build` | 2.8.1 | escritorio | Script de compilación de Tauri |
| `tauri-plugin-store` | 2.5.1 | escritorio | (Opcional) guardado clave-valor; se propone archivo propio, ver 3.8 |
| `tauri-plugin-updater` | 2.14.1 | escritorio | Actualizaciones firmadas desde GitHub Releases |
| `tauri-plugin-window-state` | 2.5.1 | escritorio | Recordar tamaño y posición de la ventana |
| `tauri-plugin-single-instance` | 2.5.5 | escritorio | Evitar dos copias abiertas pisándose el guardado |
| `wasmtime` + `wasmtime-wasi` | 51.0.1 | taller | Ejecutar el programa del jugador con límites de combustible, tiempo y memoria |
| `wasmi` + `wasmi_wasi` | 2.0.6 | taller (alternativa) | Intérprete más pequeño si wasmtime engorda demasiado el instalador |
| `tempfile` | 3.27.0 | taller | Carpeta temporal aislada para cada compilación |

> **Tauri 3 ya existe en alfa** (3.0.0-alpha.7, 13-dic-2026). Se usa la rama 2.x estable y se
> aísla el código específico de Tauri en `src-tauri/` y `app/src/lib/plataforma/` para que la
> migración futura toque pocos archivos.
>
> **Azar y WASM:** `getrandom` en `wasm32-unknown-unknown` exige activar explícitamente el
> *backend* `wasm_js`, y el mecanismo ha cambiado entre versiones. Para evitarlo, el núcleo **no
> pide azar al sistema**: recibe una semilla desde JS (`crypto.getRandomValues`) y usa un
> generador determinista. Ventaja extra: partidas reproducibles y pruebas sin aleatoriedad.

### 2.2 Paquetes npm (versiones verificadas en npm)

| Paquete | Versión | Para qué |
|---|---|---|
| `svelte` | 5.61.1 | Componentes y reactividad |
| `@sveltejs/kit` | 3.5.3 | Rutas, *service worker*, prerender del glosario |
| `@sveltejs/adapter-static` | 4.0.1 | Salida estática con `fallback: "index.html"` (SPA) |
| `@sveltejs/vite-plugin-svelte` | 7.3.3 | Integración con Vite (incluye el inspector de componentes) |
| `vite` | 8.4.4 | Servidor de desarrollo con recarga en caliente y build |
| `typescript` | 6.0.3 (fijado) | Tipos; Kit 3 aún no admite la 7.0 |
| `svelte-check` | 4.8.1 | Comprobación de tipos y accesibilidad en CI |
| `codemirror` | 6.0.2 | Meta-paquete del editor |
| `@codemirror/lang-rust` / `@lezer/rust` | 6.0.2 / 1.0.3 | Gramática y resaltado de Rust |
| `@codemirror/lint` | 6.9.8 | Subrayar errores de `rustc` en el código |
| `@codemirror/autocomplete` | 6.20.4 | Autocompletado básico (palabras clave, `println!`, etc.) |
| `@codemirror/lsp-client` | 6.3.2 | (Fase avanzada) conectar con rust-analyzer en escritorio |
| `@lezer/highlight` | 1.2.5 | Resaltar bloques de código estáticos sin crear un editor |
| `gsap` | 3.15.1 | Líneas de tiempo de las visualizaciones (gratis incluso con todos los plugins desde la 3.13) |
| `three` / `@threlte/core` / `@threlte/extras` | 0.187.0 / 8.7.0 / 9.25.1 | La cerradura 3D |
| `@gltf-transform/cli` | 4.5.1 | Comprimir los `.glb` exportados de Blender (meshopt, texturas KTX2/WebP) |
| `bits-ui` | 2.24.1 | Diálogos, pestañas, *sliders*, interruptores y menús accesibles sin estilo impuesto |
| `@inlang/paraglide-js` | 3.5.1 | Textos de la interfaz compilados, tipados y sin peso de lo no usado |
| `idb-keyval` | 6.3.0 | Guardado en IndexedDB con una API mínima |
| `@fontsource-variable/big-shoulders-display` | 5.3.1 | Tipografía de títulos (autoalojada) |
| `@fontsource-variable/atkinson-hyperlegible-next` | 5.3.1 | Tipografía de lectura |
| `@fontsource-variable/recursive` | 5.3.1 | Código (eje Mono) y notas del jefe (eje Casual) |
| `@tauri-apps/api` / `@tauri-apps/cli` | 2.13.0 / 2.13.1 | Puente JS de Tauri y CLI |
| `vitest` | 5.1.2 | Pruebas unitarias de la UI |
| `@testing-library/svelte` | 5.4.2 | Pruebas de componentes |
| `@playwright/test` + `@axe-core/playwright` | 1.66.0 / 4.14.1 | Pruebas de extremo a extremo y auditoría automática de accesibilidad |
| `size-limit` | 14.3.0 | Presupuesto de tamaño en CI |
| `wrangler` | 4.173.1 | Despliegue en Cloudflare |
| `binaryen` (wasm-opt) | 132.0.0 | Optimizar `nucleo.wasm` (`-Oz`) |

Descartados a propósito:

- **wasm-pack** (0.15.1 existe en crates.io): la organización `rustwasm` se cerró en 2025;
  wasm-bindgen pasó a una organización nueva con más mantenedores, pero wasm-pack quedó con un
  solo mantenedor. Se sustituye por una tarea `cargo xtask wasm` que llama directamente a
  `cargo build`, `wasm-bindgen` y `wasm-opt`. Es más transparente y además es Rust que el
  jugador puede leer.
- **Monaco**: ver 3.5.
- **howler.js** (2.2.4, sin publicar desde septiembre de 2023): se escribe un módulo propio de
  ~150 líneas sobre Web Audio. Ver 3.9.
- **trunk** y **dx**: son las herramientas de las opciones "Rust de punta a punta"; aquí Vite
  hace ese papel.

### 2.3 Herramientas de build

| Herramienta | Uso |
|---|---|
| `rustup` con `rust-toolchain.toml` | Fija Rust 1.100 y los objetivos `wasm32-unknown-unknown` (núcleo) y `wasm32-wasip1` (CI de contenido y Taller) |
| `cargo xtask wasm` | `cargo build -p nucleo-wasm --target wasm32-unknown-unknown --release` → `wasm-bindgen --target web` → `wasm-opt -Oz` → copia a `app/src/lib/nucleo/generado/` |
| `cargo xtask contenido` | Valida todos los TOML, **compila cada fragmento de código con `rustc` real** y genera `contenido/<nivel>.json` |
| `cargo xtask arte` | Lanza Blender en modo sin ventana para exportar `.glb` y renderizar *sprites*; luego `gltf-transform` |
| `watchexec-cli` 2.9.1 o `bacon` 3.27.0 | Recompilar el WASM al guardar un `.rs` (cargo-watch está sin publicar desde 2024) |
| `npm run dev` | Vite + vigilancia del núcleo en paralelo |
| `npm run tauri dev` | La app de escritorio apuntando al mismo servidor de Vite |

### 2.4 Estructura de carpetas propuesta

```
revientacajas/
├─ Cargo.toml                    # workspace de Rust
├─ rust-toolchain.toml           # Rust 1.100 + wasm32-unknown-unknown + wasm32-wasip1
├─ package.json                  # workspaces de npm (app/)
├─ crates/
│  ├─ nucleo/                    # Rust PURO: sin wasm-bindgen, sin E/S. Se prueba con cargo test
│  │  ├─ src/
│  │  │  ├─ lib.rs               # índice del crate, comentado como un capítulo del libro
│  │  │  ├─ reto.rs              # enum TipoReto, Reto, RetoVista (sin solución)
│  │  │  ├─ evaluar.rs           # normalizar y comparar respuestas → Veredicto
│  │  │  ├─ progreso.rs          # Progreso versionado + migraciones
│  │  │  ├─ logros.rs            # enum Condicion + motor de reglas
│  │  │  ├─ economia.rs          # botín, precios, rangos, calor policial
│  │  │  ├─ pistas.rs            # el estetoscopio: pistas por niveles
│  │  │  ├─ traza.rs             # pasos de Mesa (stack) y Almacén (heap)
│  │  │  ├─ caja_clasica.rs      # el minijuego original (#, ~, .) migrado de src/caja.rs
│  │  │  └─ error.rs
│  │  └─ tests/                  # pruebas de integración + instantáneas insta
│  ├─ nucleo-wasm/               # fachada fina: lo ÚNICO que sabe que existe JavaScript
│  ├─ taller/                    # compilar con rustc y ejecutar en sandbox (solo escritorio y CI)
│  ├─ terminal/                  # el juego de terminal actual, ahora cliente de `nucleo`
│  └─ xtask/                     # tareas: wasm, contenido, arte, release
├─ contenido/                    # lo que más crecerá; editable sin programar
│  ├─ niveles/
│  │  ├─ 01-variables/
│  │  │  ├─ nivel.toml           # nombre del distrito, orden, retos, recompensa
│  │  │  ├─ briefing.md          # la mini-lección del jefe
│  │  │  ├─ retos/*.toml
│  │  │  └─ trazas/*.toml        # guiones de las visualizaciones
│  │  ├─ 05-ownership/ …
│  ├─ logros.toml
│  ├─ glosario.toml              # términos del Archivo del jefe
│  └─ errores-rustc.toml         # E0382 → explicación en español, ejemplo y arreglo
├─ app/                          # SvelteKit 3 (SPA)
│  ├─ vite.config.ts             # aquí va la config de Kit 3 (ya no hay svelte.config.js)
│  ├─ messages/es.json           # textos de la interfaz (Paraglide)
│  ├─ src/
│  │  ├─ routes/
│  │  │  ├─ +layout.svelte       # HUD, tema, foco, audio, toasts de logros
│  │  │  ├─ +page.svelte         # menú principal
│  │  │  ├─ mapa/                # la ciudad: selección de nivel
│  │  │  ├─ nivel/[id]/          # briefing del jefe
│  │  │  ├─ nivel/[id]/reto/[reto]/  # la cerradura
│  │  │  ├─ taller/[reto]/       # reto final (escribir código)
│  │  │  ├─ vitrina/             # logros
│  │  │  ├─ archivo/             # glosario y errores del compilador (prerenderizado)
│  │  │  └─ ajustes/
│  │  ├─ lib/
│  │  │  ├─ nucleo/              # carga del wasm + tipos generados + envoltura amable
│  │  │  ├─ plataforma/          # almacen.web.ts, almacen.tauri.ts, taller.ts, entorno.ts
│  │  │  ├─ director/            # cola de eventos del núcleo → animaciones y sonidos en orden
│  │  │  ├─ ui/                  # Boton, Dialogo, Barra, Medalla, Placa, Toast, Atajo…
│  │  │  ├─ editor/              # tema, huecos editables, diagnósticos, modo fichas (móvil)
│  │  │  ├─ visual/              # MesaYAlmacen, Prestamo, Mecha, motor de pasos
│  │  │  ├─ escena3d/            # PuertaCaja.svelte (Threlte), carga diferida
│  │  │  ├─ audio/               # buses música/efectos/voz sobre Web Audio
│  │  │  └─ tema/                # tokens.css, modos, escala tipográfica
│  │  └─ service-worker.ts       # caché para jugar sin conexión (soporte nativo de Kit)
│  └─ static/                    # fuentes, audio, .glb, sprites WebP, medallas SVG
├─ src-tauri/
│  ├─ tauri.conf.json
│  ├─ capabilities/default.json  # permisos mínimos: solo nuestros comandos
│  └─ src/{main.rs, comandos.rs, guardado.rs}
├─ arte/                         # FUENTES de arte (no se publican)
│  ├─ blender/{caja_hucha.blend, caja_fuerte.blend, camara_banco.blend,
│  │           exportar_glb.py, renderizar_sprites.py}
│  └─ inkscape/{medallas.svg, mapa_ciudad.svg, retratos.svg}
├─ examples/                     # las 14 etapas actuales se conservan
├─ deploy/                       # (versión terminal con ttyd, si se mantiene)
└─ .github/workflows/{ci.yml, web.yml, escritorio.yml}
```

Migración desde el código actual: `calcular_pistas`, `Caja`, `TipoCaja`, `Jugador::pagar` y sus
pruebas pasan a `crates/nucleo` casi sin cambios (ya son lógica pura). Lo que pinta en terminal
(`mostrar`, `dibujo`, `paleta`, `estilo.rs`, `arte.rs`, `pantalla.rs`) pasa a `crates/terminal`.

### 2.5 El contrato entre Rust y TypeScript

Los tipos se definen **una sola vez**, en Rust, y TypeScript los recibe generados. Si alguien
cambia un campo en Rust y olvida la UI, `svelte-check` falla en CI.

```rust
// crates/nucleo/src/reto.rs  (Rust puro)
use serde::{Deserialize, Serialize};

/// Lo que el jugador envía al probar una combinación.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "valor")]
pub enum Respuesta {
    /// Índice de la opción elegida (empieza en 0).
    Opcion(usize),
    /// Texto libre: la salida que predice el jugador.
    Texto(String),
    /// Un texto por cada hueco, en orden.
    Huecos(Vec<String>),
    /// ¿Compila o no?
    Compila(bool),
}

/// Lo que el núcleo contesta. La UI solo lo anima.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Veredicto {
    pub correcto: bool,
    /// Siempre presente, aciertes o falles: fallar enseña.
    pub explicacion: String,
    /// Respuesta "casi correcta": qué revisar (espacios, comillas, mayúsculas…).
    pub casi: Option<String>,
    /// Lo que ha pasado, en orden: la UI lo convierte en animaciones y sonidos.
    pub eventos: Vec<Evento>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum Evento {
    CerraduraAbierta { botin: u32 },
    AlarmaSube { calor: u8, maximo: u8 },
    Redada,
    LogroDesbloqueado { id: String },
    RangoNuevo { rango: String },
    NivelCompletado { id: String, estrellas: u8 },
}
```

```rust
// crates/nucleo-wasm/src/lib.rs  (la fachada: lo único que conoce a JavaScript)
use tsify::Tsify;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Partida {
    interna: nucleo::Partida,
}

#[wasm_bindgen]
impl Partida {
    /// Crea una partida nueva o carga una guardada (JSON). `semilla` llega desde JS.
    #[wasm_bindgen(constructor)]
    pub fn new(guardado: Option<String>, semilla: u64) -> Result<Partida, JsError> {
        let interna = nucleo::Partida::cargar_o_nueva(guardado.as_deref(), semilla)?;
        Ok(Partida { interna })
    }

    /// El reto tal y como lo ve el jugador (sin la solución).
    pub fn reto(&self, id: &str) -> Result<RetoVistaJs, JsError> { /* … */ }

    /// Evalúa una respuesta y actualiza el progreso.
    pub fn responder(&mut self, id: &str, respuesta: RespuestaJs) -> Result<VeredictoJs, JsError> { /* … */ }

    /// Pide una pista al estetoscopio (cuesta botín).
    pub fn pista(&mut self, id: &str) -> Result<PistaJs, JsError> { /* … */ }

    /// Estado serializado para guardarlo donde diga la plataforma.
    pub fn guardar(&self) -> String { self.interna.a_json() }
}
```

```ts
// app/src/lib/nucleo/index.ts — envoltura amable para Svelte
import init, { Partida } from "./generado/nucleo_wasm.js";
import type { Respuesta, Veredicto } from "./generado/nucleo_wasm";

export async function arrancarNucleo(guardado: string | null): Promise<Partida> {
  await init(); // descarga y compila nucleo.wasm en streaming
  const semilla = crypto.getRandomValues(new BigUint64Array(1))[0];
  return new Partida(guardado ?? undefined, semilla);
}
```

### 2.6 Un reto como dato (TOML)

```toml
# contenido/niveles/05-ownership/retos/03-bolsa-cambia-de-manos.toml
id = "ownership-03"
tipo = "compila"
titulo = "La bolsa que cambió de manos"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let otro = botin;
    println!("{botin}");
}
'''
respuesta = false
error_esperado = "E0382"          # CI comprueba que rustc da exactamente este error
traza = "trazas/mover-string.toml" # visualización que se ofrece tras responder

explicacion = """
En la línea 3, `botin` **entrega** su `String` a `otro`: eso es un *movimiento*.
Desde ese momento `botin` está vacío y el vigilante (el compilador) no te deja usarlo.
Si querías dos copias, usa `botin.clone()`. Si solo querías mirarlo, presta: `&botin`.
"""

[[pistas]]   # el estetoscopio: de lo general a lo concreto
texto = "Fíjate en qué le pasa a `botin` en la línea 3."
coste = 10
[[pistas]]
texto = "`let otro = botin;` no copia un String: lo mueve."
coste = 25
```

---

## 3. Cómo cumple cada requisito

### 3.0 Sistema visual (base de todo lo que sigue)

Siguiendo las directrices de diseño, primero el sistema y después la revisión contra los
*defaults*.

**Concepto: "La mesa del jefe".** El juego ocurre sobre la mesa de un despacho: tapete de
fieltro verde, placas de latón grabadas, expedientes de cartulina manila, sellos de goma, una
lámpara de banquero y, por la ventana, la ciudad. El modo noche y el modo día no son solo dos
paletas: son **dos momentos del mismo despacho** (de noche, lámpara encendida y neón entrando por
la persiana; de día, expediente manila bajo luz de ventana).

**Paleta con nombre (contraste WCAG calculado sobre el fondo indicado):**

| Rol | Noche ("Fieltro") | Contraste | Día ("Expediente") | Contraste |
|---|---|---|---|---|
| Fondo | **fieltro** `#15291F` | — | **manila** `#E7D2A0` | — |
| Superficie (paneles, expediente abierto) | **fieltro alto** `#21402F` | — | **cartulina** `#F3E6C4` | — |
| Texto principal | **papel** `#EEE6D0` | 12.3 : 1 | **tinta carbón** `#1E2B52` | 9.3 : 1 |
| Texto secundario | **papel gastado** `#B8C2AE` | 8.3 : 1 | **tinta gastada** `#4A4F5E` | 5.5 : 1 |
| Acento, foco, progreso, dueño | **latón** `#D9A93F` | 7.1 : 1 | **latón viejo** `#6F4F0E` | 5.0 : 1 |
| Alarma, error | **sirena** `#FF8478` | 6.5 : 1 (4.8 sobre superficie) | **sello** `#A8231C` | 4.8 : 1 |
| Préstamo compartido `&`, información | **vidrio** `#8CC7CF` | 8.2 : 1 | **vidrio oscuro** `#1F5E66` | 5.0 : 1 |
| Préstamo mutable `&mut` | **neón** `#E29BE8` | 5.5 : 1 (sobre superficie) | **neón apagado** `#7A2C86` | 5.6 : 1 |
| Éxito | **verde mesa** `#7CC77F` | 7.6 : 1 | **verde archivo** `#285C2D` | 5.3 : 1 |

Todas las combinaciones de texto superan AA (4.5 : 1). El latón y la sirena se distinguen poco
entre sí por luminosidad (1.45 : 1), así que **nunca** se distinguen solo por color: la alarma
lleva siempre icono de sirena y texto.

**Tipografía (autoalojada con Fontsource, licencias OFL):**

| Rol | Familia | Por qué |
|---|---|---|
| Títulos, placas de las cajas, nombres de distrito | **Big Shoulders Display** (variable) | Condensada, de rótulo urbano y placa de fabricante de cajas fuertes. Se usa en tipo oración, no en mayúsculas espaciadas. |
| Lectura (briefings, explicaciones, menús) | **Atkinson Hyperlegible Next** (variable) | Diseñada para distinguir letras parecidas (I/l/1, O/0): ideal para principiantes y para leer código mezclado con texto. |
| Código | **Recursive** con eje `MONO=1`, `CASL=0` | Monoespaciada clara. Solo para código, nunca para etiquetas. |
| Notas del jefe al margen | **Recursive** con `MONO=0`, `CASL=1` | La misma familia en su versión "casual": parece escrita a mano sin cambiar de fuente. |

Escala tipográfica: base 18 px (principiantes leen mucho), razón 1.25: 14.4 / 18 / 22.5 / 28.1 /
35.2 / 44 / 55 px. Texto de lectura a 1.55 de interlineado y como máximo 68 caracteres por
línea. Código a 16–17 px con interlineado 1.6.

**Materiales en vez de tarjetas:** cada tipo de objeto tiene su forma, y la forma informa.

| Objeto | Forma | Qué significa |
|---|---|---|
| Expediente (texto, briefing, explicación) | Papel con pestaña, radio 2 px, sombra tintada `rgba(74,52,10,.18)` | Se lee |
| Placa de latón (botones principales, rangos) | Radio 8 px, bisel interior | Se pulsa |
| Sello de goma (veredictos) | Círculo u óvalo girado unos grados | El juego ha decidido |
| Ficha de préstamo (`&`, `&mut`) | Ticket con muesca, icono de ojo o de lápiz | Algo prestado |
| Dial de la cerradura | Círculo | El reto activo |

**Layout:** contenido alineado a la izquierda; solo el dial va centrado en su columna.

```
Escritorio (≥ 1024 px)                       Móvil (< 640 px)
┌──────────────────────────────────────┐     ┌──────────────────┐
│ HUD: botín | calor | progreso | ⏸    │     │ HUD compacto     │
├────────────────┬─────────────────────┤     ├──────────────────┤
│ EXPEDIENTE     │   CERRADURA         │     │ CERRADURA (dial  │
│ (5/12)         │   (7/12)            │     │ pequeño, 2D)     │
│ enunciado,     │   dial + puerta     │     ├──────────────────┤
│ código,        │   estetoscopio      │     │ EXPEDIENTE       │
│ opciones       │                     │     │ enunciado,       │
│                │                     │     │ código, opciones │
└────────────────┴─────────────────────┘     └──────────────────┘
```

**Principios:**

1. **La audacia va en un solo sitio: la cerradura.** El dial de latón en 3D y el momento en que
   la puerta se abre (los pernos caen uno a uno, la luz de la lámpara entra en la caja, un
   "clac" grave) es el único momento orquestado y espectacular del juego. Todo lo demás es
   sobrio.
2. **Las visualizaciones didácticas son planas y claras**, nunca 3D: la claridad gana al
   espectáculo cuando se está aprendiendo.
3. **El movimiento responde al jugador** (abrir, prestar, mover, fallar). Nada se mueve por
   decorar.
4. **Fallar enseña:** la alarma dura menos de un segundo y deja paso a la explicación, que
   siempre se queda en pantalla.

**Revisión contra los defaults (qué cambié y por qué):**

| Default a evitar | Riesgo en este tema | Qué decidí |
|---|---|---|
| Fondo casi negro con un único acento ácido | Es **exactamente** la paleta de la versión de terminal actual (negro + neón magenta + dorado). Mi primer impulso fue trasladarla tal cual. | Cambié el negro por **fieltro verde** `#15291F` y repartí el color en roles semánticos (latón = dueño, vidrio = `&`, neón = `&mut`, sirena = alarma). El neón se conserva, pero solo con significado. |
| Crema + serif display + terracota | El modo día "papel" lleva directo ahí. | El día es **manila saturado** `#E7D2A0` con **tinta azul carbón**, sin serif display y sin terracota. |
| Maquetación de periódico con filetes finos | "Expediente policial" invita a columnas densas y reglas finas. | Objetos físicos con volumen (pestañas, placas, sellos) y radios distintos por material. Sin filetes decorativos. |
| Kit SaaS de tarjetas idénticas | El mapa de niveles y la vitrina de logros suelen acabar en rejillas de tarjetas. | El mapa es una **ilustración de la ciudad** con distritos; los logros son **medallas en una vitrina**. |
| Etiquetas en mayúsculas espaciadas, `·`, `→`, monoespaciada para etiquetas | Big Shoulders invita a rótulos en mayúsculas. | Tipo oración siempre; monoespaciada solo para código; los botones dicen la acción sin flechas ("Probar combinación", "Pedir pista"). |

### 3.1 Menús y navegación

**Mapa de pantallas** (rutas de SvelteKit; en la web funcionan el botón Atrás y los enlaces
profundos):

```mermaid
flowchart TD
    T["Título<br/>(ciudad, logo en placa)"] --> M["Menú principal"]
    M --> C["Continuar el golpe"] --> B
    M --> MAPA["Mapa de la ciudad"] --> B["Briefing del jefe"] --> R["Cerradura (reto)"]
    R -->|"siguiente"| R
    R -->|"último reto"| TA["Taller: reto final"]
    TA --> F["Nivel completado<br/>(estrellas, botín, logros)"] --> MAPA
    M --> V["Vitrina de logros"]
    M --> AR["Archivo del jefe<br/>(glosario + errores del compilador)"]
    M --> AJ["Ajustes"]
    R -.->|"Esc"| PAUSA["Pausa: seguir, ajustes, volver al mapa"]
```

**Menú principal:**

```
┌──────────────────────────────────────────────────────────────┐
│   [ilustración: la ciudad vista desde la ventana del jefe]   │
│                                                              │
│   Revientacajas                                              │
│   el golpe del siglo                                         │
│                                                              │
│   [ Continuar el golpe ]   Distrito 5: Ownership, 3 de 8     │
│     Nuevo golpe                                              │
│     Mapa de la ciudad                                        │
│     Vitrina de logros                                        │
│     Archivo del jefe                                         │
│     Ajustes                                                  │
│                                                              │
│   Rango: Ratero  [████████░░░░] 62 %        Noche ◐ Día      │
└──────────────────────────────────────────────────────────────┘
```

**Mapa de la ciudad** (selección de nivel): una ilustración 2D (SVG de Inkscape) con un distrito
por capítulo del Rust Book. Cada distrito es un `<a>` real dentro del SVG, con foco visible y
nombre accesible ("Distrito 5, Ownership: 3 de 8 cerraduras abiertas"). Los distritos
bloqueados se ven de noche sin luces en las ventanas; al completarse, las ventanas se encienden
(ese es el "progreso" visible del mapa).

| Distrito | Capítulo del Rust Book |
|---|---|
| 1. Barrio de las Variables | 3.1 Variables y mutabilidad |
| 2. Mercado de los Tipos | 3.2 Tipos de datos |
| 3. Calle de las Funciones | 3.3 Funciones |
| 4. Cruce del Control | 3.5 Control de flujo |
| 5. Puerto del Ownership | 4.1 Propiedad |
| 6. Casa de Empeños (préstamos) | 4.2 Referencias y préstamos |
| 7. Taller de Rebanadas | 4.3 Slices |
| 8. Almacenes Struct | 5 Structs |
| 9. Club Enum | 6 Enums y `match` |
| 10. Archivo Municipal | 7 Módulos |
| 11. Lonja de Colecciones | 8 `Vec`, `String`, `HashMap` |
| 12. Comisaría | 9 Errores: `panic!`, `Option`, `Result`, `?` |
| 13. Banco Central | 10 Genéricos, traits y lifetimes |
| 14. Laboratorio | 11 Pruebas |
| 15. Azotea | 13 Closures e iteradores |

**Teclado** (atajos visibles en pantalla y desactivables en Ajustes, criterio WCAG 2.1.4):

| Tecla | Acción |
|---|---|
| `1`–`4` | Elegir opción |
| `Intro` | Probar combinación |
| `E` | Pedir pista al estetoscopio |
| `V` | Ver la explicación visual |
| `Esc` | Pausa |
| `?` | Ver todos los atajos |

Implementación: rutas de SvelteKit con `ssr = false` y `prerender` solo para el Archivo del jefe
(texto estático, útil para buscadores). Al cambiar de pantalla, el foco va al título `<h1>` de la
nueva pantalla y una región `aria-live` anuncia el nombre. Las transiciones entre pantallas usan
la API nativa *View Transitions* del navegador (Chromium, que es también el motor de WebView2) con
caída a cambio instantáneo donde no exista o cuando el ajuste de movimiento sea "Reducido" o
"Ninguno".

### 3.2 Barras de progreso y logros

**Barras** (todas son el mismo componente `Barra.svelte` con `role="progressbar"`,
`aria-valuenow` y texto visible; la forma cambia según lo que mide):

| Barra | Dónde | Forma | Dato que la alimenta (del núcleo) |
|---|---|---|---|
| Progreso del nivel | HUD | Pernos de cerradura que se rellenan (8 pernos = 8 retos) | `progreso.nivel(id).abiertas / total` |
| Calor policial | HUD | Termómetro con sirena al final | `calor / maximo` (sube al fallar, baja al acertar sin pistas) |
| Rango | Menú y final de nivel | Placa de latón que se graba | Experiencia acumulada → `Novato`, `Ratero`, `Revientacajas`, `Cerebro del golpe` (rangos del juego actual) |
| Mapa | Mapa | Ventanas encendidas por distrito | Retos resueltos por nivel |
| Descarga | Taller y carga inicial | Barra simple con porcentaje y megas | Progreso de `fetch` (núcleo, modelos, toolchain opcional) |

**Logros** definidos como datos y evaluados en Rust:

```toml
# contenido/logros.toml
[[logro]]
id = "mano-de-seda"
nombre = "Mano de seda"
descripcion = "Abre 5 cerraduras seguidas sin que salte la alarma."
condicion = { tipo = "racha_sin_alarma", cantidad = 5 }
medalla = "medallas/mano-de-seda.svg"

[[logro]]
id = "lector-de-errores"
nombre = "Lector de errores"
descripcion = "Arregla 10 errores del compilador."
condicion = { tipo = "errores_arreglados", cantidad = 10 }

[[logro]]
id = "prestamista"
nombre = "Prestamista"
descripcion = "Completa la Casa de Empeños sin usar el estetoscopio."
condicion = { tipo = "nivel_sin_pistas", nivel = "06-prestamos" }
secreto = true
```

```rust
// crates/nucleo/src/logros.rs — un enum con datos y un match exhaustivo:
// exactamente lo que el jugador aprende en el distrito 9.
pub enum Condicion {
    RachaSinAlarma { cantidad: u32 },
    ErroresArreglados { cantidad: u32 },
    NivelSinPistas { nivel: String },
    NivelCompletado { nivel: String, estrellas_minimas: u8 },
}

impl Condicion {
    pub fn se_cumple(&self, e: &Estadisticas) -> bool {
        match self {
            Condicion::RachaSinAlarma { cantidad } => e.racha_sin_alarma >= *cantidad,
            Condicion::ErroresArreglados { cantidad } => e.errores_arreglados >= *cantidad,
            Condicion::NivelSinPistas { nivel } => e.nivel_sin_pistas(nivel),
            Condicion::NivelCompletado { nivel, estrellas_minimas } =>
                e.estrellas(nivel) >= *estrellas_minimas,
        }
    }
}
```

Presentación: al desbloquear, el *director de escena* encola un aviso (toast) con la medalla
que baja como una placa colgada, sonido metálico corto y anuncio `aria-live="polite"`. La
**Vitrina** muestra las medallas en estantes; las no conseguidas aparecen como silueta con la
condición visible (salvo las secretas, que muestran "Logro secreto: sigue jugando"). Las
medallas son SVG de Inkscape con dos variantes de color por modo.

### 3.3 Ajustes y modo día/noche

**Tokens como variables CSS** (una sola fuente de verdad que también usan CodeMirror, el
visualizador y las luces de la escena 3D):

```css
/* app/src/lib/tema/tokens.css */
:root,
:root[data-tema="noche"] {
  --c-fondo: #15291f;        /* fieltro */
  --c-superficie: #21402f;   /* fieltro alto */
  --c-texto: #eee6d0;        /* papel */
  --c-texto-tenue: #b8c2ae;  /* papel gastado */
  --c-acento: #d9a93f;       /* latón: dueño, foco, progreso */
  --c-alarma: #ff8478;       /* sirena */
  --c-prestamo: #8cc7cf;     /* vidrio: & */
  --c-prestamo-mut: #e29be8; /* neón: &mut */
  --c-exito: #7cc77f;
  --sombra-papel: 0 2px 0 rgb(0 0 0 / .25), 0 10px 24px rgb(5 20 12 / .45);
}
:root[data-tema="dia"] {
  --c-fondo: #e7d2a0;        /* manila */
  --c-superficie: #f3e6c4;   /* cartulina */
  --c-texto: #1e2b52;        /* tinta carbón */
  --c-texto-tenue: #4a4f5e;
  --c-acento: #6f4f0e;       /* latón viejo */
  --c-alarma: #a8231c;       /* sello */
  --c-prestamo: #1f5e66;
  --c-prestamo-mut: #7a2c86;
  --c-exito: #285c2d;
  --sombra-papel: 0 1px 0 rgb(74 52 10 / .25), 0 8px 20px rgb(74 52 10 / .18);
}
:root { --escala-texto: 1; font-size: calc(112.5% * var(--escala-texto)); }
:focus-visible { outline: 3px solid var(--c-acento); outline-offset: 2px; }
```

El modo **Automático** sigue `prefers-color-scheme`; el jugador puede fijar Noche o Día. El
cambio es instantáneo (un atributo en `<html>`), y un script en línea dentro de `app.html` aplica
el tema guardado **antes** de pintar, para que no haya parpadeo. En la escena 3D, el modo cambia
la luz (lámpara de banquero cálida de noche, luz de ventana fría de día), no solo el color.

**Pantalla de Ajustes** (pestañas accesibles de bits-ui; cada cambio se aplica al momento y se
guarda solo; no hay botón "Guardar"):

| Pestaña | Ajuste | Valores |
|---|---|---|
| Pantalla | Tema | Automático, Noche, Día |
| | Tamaño del texto | 100 % a 200 % (deslizador con vista previa) |
| | Tipografía de lectura | Atkinson Hyperlegible Next (por defecto) o la del sistema |
| | Movimiento | Como el sistema, Completo, Reducido, Ninguno |
| | Destellos de alarma | Activados, Sin destellos |
| | Escena 3D | Automática, Siempre, Nunca (usa imágenes) |
| Sonido | Volumen general, música, efectos, voces | 0–100 % |
| | Subtítulos de las voces | Sí / No |
| Juego | Dificultad | Aprendiz (sin calor policial), Normal, Profesional (pistas más caras) |
| | Límite de tiempo por reto | Desactivado por defecto |
| | Atajos de teclado | Activados / Desactivados |
| Partida | Exportar partida | Descarga un archivo `.json` |
| | Importar partida | Sube un archivo (valida la versión antes de aplicar) |
| | Borrar progreso | Diálogo de confirmación: "Se borrarán 23 retos y 4 logros. No se puede deshacer." Botón: "Borrar progreso" |
| Taller (solo escritorio) | Estado de Rust | "rustc 1.100.0 encontrado" / "No encuentro Rust: cómo instalarlo" |
| | Objetivo `wasm32-wasip1` | "Instalado" / botón "Instalar objetivo" (ejecuta `rustup target add` solo al pulsarlo, mostrando la salida) |

### 3.4 Explicaciones visuales animadas

Es la pieza pedagógica más importante, y la que mejor aprovecha la web.

**Metáfora única para todo el temario: "La Mesa y el Almacén".**

| Concepto Rust | En el juego | Dibujo |
|---|---|---|
| Stack (pila) | **La mesa del jefe**: una pila de expedientes; cada función llamada pone uno encima y se retira al terminar | Carpetas apiladas con el nombre de la función en la pestaña |
| Variable en el stack | Un hueco con nombre en el expediente | Casilla con etiqueta (`botin`) |
| Heap (montón) | **El almacén**: estanterías numeradas donde se guardan las cosas grandes | Estantes con dirección (`0x1A`) |
| Puntero | **Una llave con etiqueta** del estante | Llave de latón unida por un hilo al estante |
| Dueño (owner) | Quien tiene la llave | La casilla tiene la llave en color latón |
| Movimiento (`let b = a;`) | La llave pasa de mano; `a` queda vacío | La llave se desliza; en `a` queda una silueta punteada |
| `clone()` | Se copia la mercancía a otro estante y se hace otra llave | Aparece un estante nuevo |
| Préstamo compartido `&` | Un **ticket para mirar** (icono de ojo), puede haber varios | Tickets color vidrio con hilo fino |
| Préstamo mutable `&mut` | Un **ticket para tocar** (icono de lápiz), solo uno y sin tickets para mirar a la vez | Ticket neón; los demás quedan atenuados |
| `drop` al salir del ámbito | El expediente se retira y el estante se vacía | El estante se vacía; la llave se funde |
| Lifetime | **La mecha**: cada ticket tiene una mecha; no puede durar más que la llave | Barra que se consume; si sobrevive a la llave, salta el vigilante |
| El borrow checker | **El vigilante**: detiene la jugada ilegal antes de que ocurra | Silbato + sello "Detenido por el vigilante: E0505" |

**Pantalla del visualizador:**

```
┌ Código ─────────────────────────────────────────────────────────┐
│  1  let botin = String::from("lingotes");                       │
│  2  let otro = botin;               ◀ estás aquí                │
│  3  println!("{botin}");                                        │
└─────────────────────────────────────────────────────────────────┘
┌ Mesa (stack) ───────────────┐      ┌ Almacén (heap) ────────────┐
│ main                        │      │ estante 0x1A               │
│   botin  [ · · vacío · · ]  │      │  ┌──────────────────────┐  │
│   otro   [ llave 0x1A ]─────┼─────▶│  │ l i n g o t e s      │  │
│                             │      │  └──────────────────────┘  │
└─────────────────────────────┘      └────────────────────────────┘
  [◀ Paso anterior]  Paso 2 de 3  [Paso siguiente ▶]  [Reproducir]
  [Ver como tabla]

  botin entrega su llave a otro. botin se queda vacío:
  si intentas usarlo, el vigilante te detiene.
```

**Cómo se dibuja:** componentes Svelte que generan **SVG** a partir de un estado: `Mesa.svelte`,
`Almacen.svelte`, `Llave.svelte`, `Ticket.svelte`, `Mecha.svelte`. El SVG escala sin perder
nitidez, se tematiza con las mismas variables CSS y su texto es texto real (seleccionable,
ampliable, legible por lectores de pantalla).

**De dónde salen los datos:** el núcleo Rust define la traza; la UI solo la pinta.

```toml
# contenido/niveles/05-ownership/trazas/mover-string.toml
codigo = "ownership-03"   # reutiliza el código del reto

[[paso]]
linea = 1
narracion = "Se crea un String. Sus letras van al almacén, estante 0x1A; botin guarda la llave."
mesa = [{ marco = "main", variables = [{ nombre = "botin", llave = "0x1A" }] }]
almacen = [{ dir = "0x1A", contenido = "lingotes" }]

[[paso]]
linea = 2
evento = { tipo = "mover", de = "botin", a = "otro" }
narracion = "botin entrega su llave a otro. botin se queda vacío."
mesa = [{ marco = "main", variables = [
  { nombre = "botin", vacio = true },
  { nombre = "otro", llave = "0x1A" },
] }]
almacen = [{ dir = "0x1A", contenido = "lingotes" }]

[[paso]]
linea = 3
evento = { tipo = "detenido", error = "E0382", sobre = "botin" }
narracion = "Intentas usar botin, pero está vacío. El vigilante te detiene: error E0382."
```

`nucleo::traza` valida cada guion en CI: que las llaves apunten a estantes que existen, que no
haya dos tickets `&mut` vivos a la vez salvo en un paso marcado como `detenido`, que cada paso
corresponda a una línea real del código. Así una visualización nunca enseña algo que Rust no
haría. (En una fase posterior, un **mini-vigilante** escrito en Rust podría generar estas trazas
automáticamente para un subconjunto de Rust; ver la sección 8.)

**Cómo se anima:** el `MotorDePasos` construye una línea de tiempo GSAP con **una etiqueta por
paso** (`paso-1`, `paso-2`…). Avanzar es `linea.tweenTo("paso-3")`; retroceder, lo mismo hacia
atrás; el deslizador usa `linea.progress(x)`. Esto convierte la animación en un **depurador
visual**: el jugador controla el tiempo.

```ts
// app/src/lib/visual/motor.ts (resumen)
import { gsap } from "gsap";

export function crearMotor(pasos: Paso[], escena: SVGSVGElement, movimiento: Movimiento) {
  const linea = gsap.timeline({ paused: true });
  pasos.forEach((paso, i) => {
    linea.addLabel(`paso-${i + 1}`);
    for (const ev of paso.eventos) linea.add(animacionDe(ev, escena, movimiento));
  });
  return {
    ir: (n: number) =>
      movimiento === "ninguno" ? linea.seek(`paso-${n}`) : linea.tweenTo(`paso-${n}`),
    linea,
  };
}
```

**Movimiento reducido:** con "Reducido", las llaves no vuelan: aparecen en su nuevo sitio con un
fundido de 150 ms y un contorno latón que marca qué cambió. Con "Ninguno", el cambio es
instantáneo y el resaltado se queda fijo hasta el siguiente paso. Se combina el ajuste del juego
con `prefersReducedMotion` de `svelte/motion` y con `gsap.matchMedia()`.

**Lector de pantalla:** cada paso actualiza una región `aria-live` con la narración. El botón
"Ver como tabla" muestra la misma información como tabla HTML (variable, estado, apunta a) para
quien no pueda o no quiera ver el dibujo.

**Momentos de visualización por distrito:**

| Distrito | Visualización |
|---|---|
| Variables | Una casilla con candado (`let`) frente a una sin candado (`let mut`); *shadowing* como una casilla nueva que tapa a la anterior |
| Tipos | Cajas de distinto tamaño en la mesa (`u8` pequeña, `i64` grande); desbordamiento como una caja que revienta |
| Funciones | Expedientes que se apilan y se retiran (pila de llamadas) |
| Control de flujo | Un camino con desvíos (`if`) y una rotonda (`loop`) |
| Ownership | Llaves que pasan de mano, `clone`, `drop` |
| Préstamos | Tickets para mirar y para tocar; el vigilante interviniendo |
| Slices | Una ventana sobre una parte del estante |
| Lifetimes (Banco Central) | Mechas comparando duraciones; referencia colgante detenida |
| `Option` / `Result` | Una caja que puede venir vacía, con botín o con una nota de error |
| Iteradores | Una cinta transportadora con estaciones `map`, `filter`, `sum` |

### 3.5 Editor de código con resaltado de Rust

**Elección: CodeMirror 6.**

| Criterio | CodeMirror 6 | Monaco 0.58 |
|---|---|---|
| Peso | Modular: se carga solo lo usado (estimación: ~120–160 KB gzip con Rust, lint y autocompletado) | Varios MB; arrastra la arquitectura de VS Code |
| Móvil y pantallas táctiles | Soportado (basado en `contenteditable`) | Soporte móvil muy limitado |
| Accesibilidad | Pensado para lectores de pantalla y teclado | Bueno en escritorio |
| Huecos editables dentro de código fijo | Sí: `EditorState.changeFilter` permite bloquear todo salvo ciertos rangos | Posible, más trabajo |
| Tematizar con nuestras variables CSS | `EditorView.theme` admite `var(--c-…)` | Temas JSON aparte |
| Rust | `@codemirror/lang-rust` (gramática Lezer) | Resaltado Monarch incluido |
| LSP (rust-analyzer) | `@codemirror/lsp-client` 6.3.2 | Muy bueno (es VS Code) |

**Integración en Svelte** (un componente que crea la vista al montarse y la destruye al salir):

```ts
// app/src/lib/editor/crear.ts (resumen)
import { EditorView, keymap } from "@codemirror/view";
import { EditorState } from "@codemirror/state";
import { rust } from "@codemirror/lang-rust";
import { linter, lintGutter } from "@codemirror/lint";
import { temaRevientacajas } from "./tema";       // usa var(--c-...)
import { soloHuecos } from "./huecos";            // changeFilter + decoraciones
import { diagnosticosDe } from "./diagnosticos";  // rustc JSON → Diagnostic[]

export function crearEditor(padre: HTMLElement, reto: RetoVista) {
  return new EditorView({
    parent: padre,
    state: EditorState.create({
      doc: reto.codigo,
      extensions: [
        rust(),
        temaRevientacajas,
        EditorView.lineWrapping,
        EditorView.contentAttributes.of({ "aria-label": `Código del reto: ${reto.titulo}` }),
        reto.huecos ? soloHuecos(reto.huecos) : [],
        lintGutter(),
      ],
    }),
  });
}
```

**Modos del editor según el reto:**

| Modo | Uso | Detalle técnico |
|---|---|---|
| Lectura | "¿Qué imprime?", "¿Compila?" | `readOnly` + `editable: false` + `tabindex` para poder recorrerlo con teclado |
| Huecos | Rellenar huecos | Rangos editables marcados con decoración de "ranura de cerradura"; `Tab` salta al siguiente hueco; el resto del código no se puede tocar |
| Arreglar | Arreglar el error del compilador | Todo editable; los diagnósticos originales se pintan como subrayado sirena con la explicación en español |
| Taller | Reto final | Editor completo, autocompletado básico, diagnósticos reales de `rustc` (escritorio) |
| Fichas (móvil) | Huecos en pantallas táctiles | En lugar de teclear, se tocan fichas con las opciones (`&`, `mut`, `clone()`) que encajan en el hueco |

**Errores del compilador en español:** `rustc` habla inglés. El juego muestra **las dos cosas**:
el mensaje original (hay que aprender a leerlo) y la "traducción del jefe", buscada por el
código de error en `contenido/errores-rustc.toml`:

```
┌ El vigilante te ha detenido ─────────────────────────────────────┐
│ Lo que dice el compilador (en inglés):                           │
│   error[E0382]: borrow of moved value: `botin`                   │
│                                                                  │
│ Lo que significa:                                                │
│   Usas botin después de haber entregado su llave en la línea 2.  │
│   Arreglos posibles: presta con &botin o copia con botin.clone() │
│                                                                  │
│ [Ver en el Archivo del jefe]  [Ver la explicación visual]        │
└──────────────────────────────────────────────────────────────────┘
```

Para los bloques de código estáticos de los briefings no se crea un editor: se resaltan con
`@lezer/highlight` + `@lezer/rust` (mucho más ligero).

### 3.6 Evaluación de retos cerrados (opción múltiple, huecos, predecir salida, ¿compila?, elegir tipo)

Toda la evaluación ocurre en `nucleo::evaluar` (Rust, dentro del WASM, en el navegador o en
Tauri). Es instantánea y no necesita compilar nada en el momento, porque **las respuestas
correctas se calcularon con `rustc` real durante la CI** (ver más abajo).

| Tipo de reto | Respuesta | Cómo se evalúa | Retroalimentación "casi" |
|---|---|---|---|
| Opción múltiple | `Opcion(i)` | Igualdad con la correcta | Cada opción incorrecta tiene su propia explicación ("Elegiste `mut`: no es eso porque…") |
| ¿Compila? | `Compila(bool)` | Igualdad; si no compila, se muestra el código de error esperado | — |
| Predecir salida | `Texto` | Normaliza saltos de línea (`\r\n` → `\n`) y espacios al final de línea; compara exacto | Si la distancia de edición es ≤ 2, dice qué revisar: "Casi: sobra un espacio" o "Casi: fíjate en las comillas" |
| Rellenar huecos | `Huecos(vec)` | *Tokeniza* cada hueco con un léxico mínimo propio (para que `x+1` y `x + 1` cuenten igual) y compara con la lista de alternativas aceptadas | Si un hueco es correcto y otro no, marca solo el incorrecto |
| Elegir el tipo | `Opcion` o `Texto` | Lista de equivalentes (`&str` y `& str`) | Explica la diferencia con el tipo elegido |
| Ordenar líneas | `Huecos` (índices) | Igualdad con alguno de los órdenes válidos | Señala la primera línea fuera de sitio |
| Arreglar el error (sin compilar) | `Texto` | Normaliza y compara con los **arreglos aceptados**, cada uno verificado en CI compilándolo de verdad | Si el arreglo no está en la lista: "No puedo comprobar este arreglo sin compilar. Pruébalo en el Taller o en el Playground oficial." |

**Contenido que se autoverifica (la garantía pedagógica clave):** `cargo xtask contenido`, en
cada *push*, recorre todos los retos y:

1. Compila cada fragmento con el `rustc` fijado en `rust-toolchain.toml`
   (`--error-format=json`).
2. Si el reto dice `respuesta = false` (no compila), exige que falle **con el código de error
   declarado** (por ejemplo `E0382`).
3. Si es "predecir salida", ejecuta el programa (compilado a `wasm32-wasip1`, con el mismo
   *sandbox* del Taller) y compara con la salida declarada.
4. Compila cada "arreglo aceptado" y cada hueco rellenado con cada alternativa: todos deben
   compilar.
5. Guarda los mensajes de `rustc` como instantáneas `insta`: si al actualizar Rust cambia un
   mensaje, la CI lo enseña para revisarlo.

Así nunca se publica un reto con la respuesta mal, que sería lo peor que puede hacer un juego
para aprender.

**Sobre las trampas:** en la web, la solución viaja dentro del WASM o del JSON y un jugador
curioso podría encontrarla. Es un juego para una persona sin premios; no merece la pena
ofuscarla. Si algún día hay un ranking global, la validación de ese ranking iría a un servidor.

### 3.7 Evaluación de "escribir código real"

#### 3.7.1 Escritorio (Tauri): el Taller local

```mermaid
sequenceDiagram
    participant J as Jugador
    participant UI as Interfaz (Svelte)
    participant T as Tauri (Rust nativo)
    participant R as rustc del jugador
    participant S as Sandbox wasmtime
    J->>UI: Pulsa "Comprobar mi código"
    UI->>T: comprobar_codigo(reto, codigo) + canal de progreso
    T->>T: Prefiltro con syn (rechaza include_str!, env!, etc.)
    T->>T: Escribe harness + código en carpeta temporal
    T->>R: rustc --edition 2024 --target wasm32-wasip1 --error-format=json
    R-->>T: main.wasm o diagnósticos JSON
    alt No compila
        T-->>UI: Diagnósticos (línea, columna, código E0xxx)
        UI-->>J: Subrayados en el editor + traducción del jefe
    else Compila
        T->>S: Ejecutar con combustible, tiempo y memoria limitados, sin archivos ni red
        S-->>T: Salida del harness (una línea JSON por prueba)
        T-->>UI: Informe: pruebas superadas / falladas
        UI-->>J: Pernos que caen uno por prueba superada
    end
```

**Por qué compilar a WebAssembly y no a un `.exe`:**

- **Aislamiento real:** el programa del jugador se ejecuta dentro de wasmtime **sin carpetas
  abiertas (sin *preopens*), sin red y sin variables de entorno**. Aunque el código intente leer
  o borrar archivos, no puede. Un `.exe` nativo tendría los mismos permisos que el usuario.
- **Límites precisos:** combustible (`Config::consume_fuel` + `store.set_fuel`) para cortar
  bucles infinitos de forma determinista, interrupción por época (`epoch_interruption`) como
  límite de tiempo real y `StoreLimits` para la memoria (por ejemplo, 64 MB).
- **Sin Visual Studio para enlazar:** los objetivos wasm32 enlazan con `rust-lld`, que viene con
  rustup, así que el código del jugador no necesita el enlazador de MSVC (no hay *build scripts*
  ni macros procedurales porque es un único archivo sin dependencias). **Verificar en la fase 0.**

**El harness** (código que envuelve al del jugador): el reto pide, por ejemplo, escribir
`fn abrir(codigo: &[u32], intento: &[u32]) -> Vec<Pista>`. El harness añade un `main` que llama
a la función con cada caso de prueba e imprime una línea JSON por resultado **antes** de cada
llamada (`{"prueba":3,"empieza":true}`), porque en `wasm32-wasip1` un `panic!` aborta todo el
proceso: si el programa muere, la última línea dice en qué prueba fue, y el jugador ve "Tu código
entró en pánico en la prueba 3: índice fuera de rango".

**Medidas adicionales:**

| Riesgo | Medida |
|---|---|
| Leer archivos al compilar con `include_str!` / `include_bytes!` o variables con `env!` | Prefiltro con `syn`: se rechazan esas macros con un mensaje claro; además `rustc` se lanza con el entorno vacío (`env_clear`, solo `PATH`, `RUSTUP_HOME`, `CARGO_HOME`) y con la carpeta temporal como directorio de trabajo |
| `rustc` colgado o gastando memoria | Tiempo máximo 20 s y, en Windows, un *Job Object* con límite de memoria y "matar al cerrar" |
| Salidas gigantes | Se cortan en 64 KB |
| Que la interfaz (JavaScript) pueda ejecutar comandos | Tauri **no** expone el plugin `shell` a la web: solo existen nuestros comandos (`comprobar_codigo`, `estado_toolchain`, `instalar_objetivo_wasm`) declarados en `capabilities/default.json` |
| No hay Rust instalado | La UI lo detecta (`rustc --version`) y muestra la guía de instalación de rustup. El juego sigue funcionando entero salvo el Taller |
| Falta el objetivo `wasm32-wasip1` | Botón "Instalar objetivo" que ejecuta `rustup target add wasm32-wasip1` solo al pulsarlo, mostrando la salida en una consola dentro del juego |

**Tamaño:** wasmtime con Cranelift añade varios MB al ejecutable. Si el instalador supera el
presupuesto (25 MB), se cambia a **wasmi 2.0.6 + wasmi_wasi** (intérprete, mucho más pequeño,
con medición de combustible; de sobra rápido para los programas de un principiante). Es una
decisión que se toma con números en la fase 0.

**Bonus pedagógico (modo contribuidor):** como el Taller compila Rust real, el último distrito
puede pedir al jugador que modifique **funciones reales del núcleo del juego** (por ejemplo,
`calcular_pistas`) y pasar sus pruebas reales. El jugador termina el juego mejorando el juego.

#### 3.7.2 Web: opciones analizadas

| Opción | Cómo funciona | Seguridad | Términos de uso | Coste | Veredicto |
|---|---|---|---|---|---|
| **A. No compilar; verificación estructural** | En la web el reto final se convierte en huecos amplios, ordenar y "arreglos aceptados" verificados en CI. Opcionalmente un segundo WASM con `syn` (carga diferida, en un *Web Worker*) que da errores de **sintaxis** con línea y columna | Total (nada sale del navegador) | Ninguno | Cero | **Base recomendada** |
| **B. Enlace al Playground oficial** | Botón "Probar en el Playground oficial": abre `play.rust-lang.org/?edition=2024&code=…` en una pestaña nueva, igual que el botón *Run* de la documentación de Rust | Total (lo ejecuta rust-lang, el jugador lo lanza) | Es el mismo mecanismo que usa rustdoc | Cero | **Recomendada** como complemento; sin verificación automática |
| **C. Llamada directa desde el navegador a la API del Playground** | Como hace el botón *Run* de mdBook (`evaluate.json`, con CORS), pero con el harness de pruebas | Buena (*sandbox* de rust-lang, sin red) | El README del Playground **no publica** términos de uso, límites ni política para terceros. Es un recurso comunitario | Cero para nosotros, no para ellos | Solo con **permiso explícito** de los mantenedores; nunca automático; límite por jugador |
| **D. Proxy propio en Cloudflare Worker hacia el Playground** | El Worker recibe el código, aplica límites (Rate Limiting de Workers, Turnstile, caché por hash, tamaño máximo) y lo reenvía | Nuestro Worker no ejecuta código; el riesgo es el abuso (usar el proxy como cómputo gratis) | Concentra todo el tráfico desde IPs de Cloudflare: más probable que lo limiten o bloqueen; más claramente "usarlo como backend" | Capa gratuita de Workers (100 000 peticiones dinámicas al día) | **No recomendada** salvo acuerdo con el equipo del Playground |
| **E. rustc dentro del navegador (WASM)** | Proyectos como *rust-playground-inbrowser* compilan `rustc` a `wasm32-wasip1-threads` (parches de bjorn3, enlazador *wild*, backend Cranelift). Hola mundo en ~0,3 s tras cargar | Excelente: todo ocurre en el navegador del jugador | Apache-2.0 | ~58 MB en la primera carga, ~76 MB en caché; requiere cabeceras COOP/COEP; Safari serializa compilaciones; memoria limitada en móvil | **Prometedora pero experimental** (nightly parcheado, terceros). Opción "Taller del navegador (beta)" con descarga voluntaria, en la fase 3 |
| F. Servidor propio en la VM de Oracle | Compilar en la VM | Riesgo alto (código de desconocidos) y 1 GB de RAM | — | — | **Descartada** por el brief |

**Decisión para la web:** A + B desde el principio; E como función voluntaria y etiquetada como
beta cuando se haya probado; C y D solo si el equipo del Playground da permiso por escrito.

Notas para la opción E: si se aloja la toolchain en Cloudflare, `rustc.wasm` (98 MB sin
comprimir) supera el límite por archivo de los *static assets* (25 MiB, **verificar**), así que
iría en R2. Las cabeceras COOP/COEP obligan a que todo recurso sea del mismo origen o declare
CORP; como todo se autoaloja, no es problema, pero se activarían **solo en la ruta del Taller**
para no afectar al resto.

### 3.8 Guardado de progreso

**Un solo formato**, definido en Rust y versionado:

```rust
// crates/nucleo/src/progreso.rs (resumen)
#[derive(Serialize, Deserialize)]
pub struct Progreso {
    pub version: u32,                       // para migrar partidas antiguas
    pub alias: String,
    pub botin: u32,
    pub experiencia: u32,
    pub retos: BTreeMap<String, EstadoReto>, // intentos, resuelto, pistas usadas
    pub logros: BTreeSet<String>,
    pub estadisticas: Estadisticas,
}

pub fn migrar(json: &str) -> Result<Progreso, ErrorGuardado> {
    // v1 → v2 → v3 … cada paso es una función pequeña con su prueba.
}
```

| | Web | Escritorio (Tauri) |
|---|---|---|
| Dónde | IndexedDB (`idb-keyval`), clave `progreso` | Archivo `partida.json` en la carpeta de datos de la app (`%APPDATA%\<identificador>\`) |
| Cuándo | Tras cada veredicto y al cambiar ajustes | Igual |
| Seguridad del dato | `navigator.storage.persist()` para pedir que el navegador no lo borre; copia en `localStorage` como respaldo | Escritura atómica (archivo temporal + renombrar) y 3 copias rotativas `partida.1.json`… |
| Exportar / importar | Archivo `.json` descargable | El mismo archivo: **las partidas se pueden pasar de la web al escritorio y al revés** |
| Aviso | En modo privado o sin persistencia: "Tu navegador puede borrar esta partida. Exporta una copia desde Ajustes." | — |

En TypeScript hay una interfaz `Almacen` con dos implementaciones (`almacen.web.ts`,
`almacen.tauri.ts`) elegidas al arrancar con `isTauri()` de `@tauri-apps/api/core`. Los ajustes
de la interfaz (tema, volumen) se guardan aparte, con el mismo mecanismo.

Sincronización entre dispositivos: fuera de alcance. Si se quisiera, lo natural sería un Worker
de Cloudflare con D1 y un código de partida anónimo, no la VM.

### 3.9 Audio

Módulo propio `app/src/lib/audio/` sobre **Web Audio** (funciona igual en navegador y en
WebView2):

- Un `AudioContext` que se crea tras el primer gesto del jugador (requisito de los navegadores).
- Tres buses con `GainNode`: música, efectos y voces, conectados a uno general. Los volúmenes de
  Ajustes mueven estos nodos.
- Efectos cortos (clic del dial, pernos cayendo, sirena breve, medalla) en un *sprite* de audio
  Opus/WebM; música en streaming con `<audio>` conectado al contexto.
- El *director de escena* sincroniza sonido y animación: el "clac" suena exactamente cuando cae
  el último perno.
- **Accesibilidad:** cada sonido con significado tiene equivalente visual (la alarma también es
  icono y texto); las voces del jefe tienen subtítulos; la música se apaga sola cuando la
  pestaña está oculta.

Por qué no howler.js: lleva sin publicar desde 2023 y lo que necesitamos son ~150 líneas. Si en
la práctica hiciera falta más (audio espacial, por ejemplo), se reevalúa.

### 3.10 Assets 2D y 3D

**2D (la mayor parte del juego):**

| Asset | Herramienta | Formato | Notas |
|---|---|---|---|
| Medallas, iconos, fichas de préstamo, llaves | Inkscape | SVG optimizado, colores con `currentColor` o variables CSS | Se tematizan sin duplicar archivos |
| Mapa de la ciudad | Inkscape | SVG con un grupo `<a>` por distrito | Interactivo y accesible |
| Retratos (el jefe, El Tuerto, el vigilante) | Blender (render *toon* con contorno Freestyle) o Inkscape | WebP en dos tamaños | Estilo de novela gráfica coherente con la escena 3D |
| Fondos de pantalla de título | Blender render | WebP/AVIF, versiones noche y día | Un solo fotograma, peso controlado |

**3D (solo en la cerradura, la pieza audaz):**

```
arte/blender/caja_fuerte.blend
   │  blender -b caja_fuerte.blend -P exportar_glb.py      (sin ventana, desde xtask)
   ▼
caja_fuerte.glb  (glTF 2.0: puerta, dial, pernos como nodos con nombre)
   │  gltf-transform optimize --compress meshopt --texture-compress webp
   ▼
app/static/modelos/caja_fuerte.glb   (objetivo: < 1,5 MB)
   │  Threlte <GLTF> carga diferida solo en la ruta de la cerradura
   ▼
<PuertaCaja> en Svelte: el dial gira con la interacción; los pernos son nodos animables
```

- Tres modelos: **hucha** (3 pernos), **caja fuerte** (4), **cámara del banco** (5), como las
  cajas del juego actual.
- Render bajo demanda (`renderMode: 'on-demand'` de Threlte): la GPU solo trabaja cuando algo se
  mueve; se pausa con la pestaña oculta; resolución de píxel limitada a 1,5×.
- **Caída a 2D:** el mismo script de Blender (`renderizar_sprites.py`) renderiza secuencias de
  fotogramas (dial girando, puerta abriéndose) a WebP. Se usan si el dispositivo es modesto, si
  el jugador elige "Escena 3D: Nunca" o si el movimiento está en "Ninguno" (entonces solo se
  muestran el primer y el último fotograma).
- El lienzo 3D es decorativo para el lector de pantalla (`aria-hidden="true"`); todo lo que
  comunica (pernos abiertos, estado) está también en el HUD como texto.

### 3.11 Idioma español (i18n)

| Capa | Dónde vive | Herramienta |
|---|---|---|
| Textos de la interfaz (botones, menús, avisos) | `app/messages/es.json` | Paraglide JS: mensajes compilados a funciones tipadas; un texto que falta es un error de compilación |
| Contenido didáctico (briefings, retos, explicaciones, logros) | `contenido/` (TOML + Markdown) | Validado por `xtask`; Markdown convertido a HTML en compilación con `pulldown-cmark` |
| Mensajes del núcleo (errores de guardado, etc.) | Rust, en español | `thiserror` |
| Errores de `rustc` | En inglés (no se pueden cambiar) | Traducción por código de error en `errores-rustc.toml` |
| Números, plurales | — | `Intl.NumberFormat("es")`, `Intl.PluralRules("es")` ("1 cerradura", "3 cerraduras") |

`<html lang="es">` para que los lectores de pantalla pronuncien bien. El sistema queda preparado
para otros idiomas sin hacer nada más por ahora (una carpeta de mensajes y una de contenido por
idioma).

**Guía de redacción** (aplica a todo el copy): voz activa, tuteo, botones que dicen lo que hacen
("Probar combinación", "Pedir pista", "Ver la explicación visual"), errores que explican qué pasó
y cómo arreglarlo, sin disculpas ni relleno.

### 3.12 Accesibilidad

| Área | Medidas |
|---|---|
| Teclado | Todo es alcanzable con `Tab`; foco visible de 3 px en latón; enlace "Saltar al reto"; foco al `<h1>` al cambiar de pantalla; opciones con *roving tabindex*; atajos documentados y desactivables |
| Lector de pantalla | HTML semántico; componentes bits-ui con roles ARIA correctos; veredictos anunciados en `aria-live` ("Cerradura abierta. Ganas 50 de botín."); narración por paso y vista de tabla en las visualizaciones; diagnósticos del compilador como lista enlazada a las líneas |
| Movimiento | Ajuste propio (Como el sistema, Completo, Reducido, Ninguno) + `prefers-reduced-motion`; sin destellos de más de 3 por segundo (la sirena pulsa a 1 Hz como máximo y se puede apagar) |
| Tamaño del texto | Escala del 100 % al 200 % sin romper el diseño (criterio WCAG 1.4.4); unidades `rem` en todo |
| Color | Contraste AA calculado en ambos modos (tabla de 3.0); nada se comunica solo por color: las pistas del modo clásico conservan sus símbolos `#`, `~`, `.` además del color |
| Tiempo | Sin límite de tiempo por defecto (WCAG 2.2.1); contrarreloj opcional |
| Audio | Subtítulos; equivalentes visuales de todos los sonidos con significado |
| Lectura | Atkinson Hyperlegible Next; 18 px de base; líneas de ≤ 68 caracteres |
| Verificación | El compilador de Svelte avisa de errores de accesibilidad; `svelte-check` en CI; `@axe-core/playwright` en cada pantalla en CI; prueba manual con NVDA (gratis en Windows) en cada hito |

Este es uno de los puntos donde la opción híbrida (y cualquier opción basada en DOM) saca más
ventaja a un motor de juegos que pinta todo en un lienzo.

### 3.13 Rendimiento y tamaño del bundle WASM

**Perfil de compilación del núcleo:**

```toml
# Cargo.toml (workspace)
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

Luego `wasm-opt -Oz`. El contenido **no** va dentro del WASM: se publica como un JSON por nivel
(con hash en el nombre y caché inmutable), así el WASM no crece al añadir retos.

**Presupuesto** (estimaciones a confirmar con medición real en la fase 0; `size-limit` falla la
CI si se superan):

| Recurso | Cuándo se carga | Presupuesto (gzip/brotli) |
|---|---|---|
| Interfaz inicial (Svelte, rutas, UI, tema) | Al abrir | ≤ 120 KB |
| `nucleo.wasm` | Durante la pantalla de título (precarga) | ≤ 150 KB |
| Fuentes (3 variables, subconjunto latino) | Al abrir | ≤ 150 KB |
| JSON de un nivel | Al entrar al distrito | ≤ 30 KB |
| CodeMirror (Rust, lint, autocompletado) | Primer reto con código | ≤ 160 KB |
| GSAP | Primera visualización | ≤ 35 KB |
| three.js + Threlte | Primera cerradura 3D | ≤ 220 KB |
| Modelo `.glb` por caja | Primera cerradura de ese tipo | ≤ 1,5 MB |
| Audio | Bajo demanda, música en streaming | Efectos ≤ 400 KB |
| **Primera pantalla útil** | | **≤ 450 KB** |

Otras medidas: `WebAssembly.instantiateStreaming` (Cloudflare sirve `application/wasm`), el
analizador `syn` de la web en un WASM aparte y en un Web Worker, división de código por ruta
(automática en SvelteKit), imágenes en AVIF/WebP con `srcset`, y el *service worker* de
SvelteKit cachea todo para jugar sin conexión tras la primera visita.

### 3.14 Móvil y responsive

- Tres puntos de corte: < 640 px (una columna, la cerradura arriba en pequeño), 640–1023 px (dos
  columnas compactas), ≥ 1024 px (la mesa completa).
- Objetivos táctiles de al menos 44 × 44 px; el dial se gira arrastrando con el dedo.
- **Modo fichas** para los huecos (tocar en lugar de teclear), porque escribir código en el
  teclado de un móvil es frustrante para un principiante.
- La escena 3D usa *sprites* por defecto en móvil ("Automática").
- `visualViewport` para que el teclado virtual no tape el editor.
- PWA instalable (manifest + *service worker*): en el móvil se juega como una app, sin tienda.
- Tauri 2 también compila para Android e iOS; no se propone ahora porque la web ya cubre el
  móvil, pero la puerta queda abierta.

### 3.15 Que el propio juego enseñe Rust (modo rayos X)

La debilidad conocida de esta opción es que la interfaz no está escrita en Rust. Para compensar:

1. **Modo rayos X** (guiño a la etapa 10 del juego actual): tras resolver un reto, el botón
   "Ver cómo lo comprobó el juego" muestra la función **real** del núcleo que evaluó la
   respuesta (por ejemplo `evaluar_prediccion`), extraída del código fuente en compilación
   mediante marcas `// rayos-x: inicio` / `// rayos-x: fin`. El jugador ve Rust de verdad que
   acaba de ejecutarse con su respuesta.
2. **El núcleo se escribe como un libro:** comentarios en español, un módulo por concepto,
   sin macros complejas, ordenado como el temario. Cada distrito enlaza al módulo del núcleo que
   usa ese concepto (`logros.rs` en el Club Enum, `progreso.rs` en la Comisaría por `Result`).
3. **El juego de terminal sigue vivo** como `crates/terminal`: un cliente 100 % Rust del mismo
   núcleo. Las 14 etapas de `examples/` se conservan.
4. **Modo contribuidor** en el Taller (3.7.1): el jugador modifica funciones reales del juego.

---

## 4. Despliegue y CI

### 4.1 Web estática

**Recomendación: Cloudflare Workers con *static assets*.** Desde 2026, Cloudflare recomienda
empezar los proyectos nuevos en Workers (Pages sigue funcionando y es igual de válido para un
sitio estático; los *static assets* no consumen peticiones de pago en ninguno de los dos).

```jsonc
// wrangler.jsonc
{
  "name": "revientacajas",
  "compatibility_date": "2026-12-01",
  "assets": {
    "directory": "./app/build",
    "not_found_handling": "single-page-application"  // sin esto, los enlaces profundos dan 404
  },
  "routes": [{ "pattern": "revientacajas.joseardiles.online", "custom_domain": true }]
}
```

```
# app/static/_headers  (respetado también por Workers static assets)
/*
  Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-ancestors 'none'
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
/_app/immutable/*
  Cache-Control: public, max-age=31536000, immutable
```

- `'wasm-unsafe-eval'` es lo mínimo que necesita WebAssembly en la CSP.
- Si algún día se activa el Taller del navegador (opción E), la ruta `/taller-navegador/*`
  añadiría `Cross-Origin-Opener-Policy: same-origin` y `Cross-Origin-Embedder-Policy:
  require-corp`.

**Dominios:**

| Subdominio | Qué sirve | Dónde |
|---|---|---|
| `revientacajas.joseardiles.online` | El juego nuevo (web) | Cloudflare Workers static assets |
| `terminal.revientacajas.joseardiles.online` (propuesta) | La versión de terminal con ttyd, ya como cliente de `nucleo` | VM de Oracle por el túnel actual, o se retira para liberar la VM |

La VM de Oracle **no hace falta** para el juego nuevo. Servir los estáticos desde ella sería
posible (Caddy/nginx), pero peor: sin CDN, con mantenimiento de sistema y con 1 GB de RAM.

### 4.2 Escritorio (Windows)

| Aspecto | Propuesta |
|---|---|
| Instalador | **NSIS** (`.exe`), instalación por usuario (sin pedir administrador). MSI opcional |
| WebView2 | `downloadBootstrapper` (por defecto): Windows 11 ya trae WebView2, así que no añade peso |
| Tamaño esperado | Un "hola mundo" de Tauri ronda 3–10 MB; con wasmtime, fuentes, modelos y audio, estimación de **12–25 MB** (medir en la fase 0; si se pasa, wasmi) |
| Actualizaciones | `tauri-plugin-updater` con `latest.json` firmado en GitHub Releases (la clave de firma del *updater* es propia de Tauri y obligatoria, distinta de la firma de Windows) |
| Firma de código | Sin firma, Windows SmartScreen avisará ("Windows protegió tu PC"). Opciones: **Azure Artifact Signing** (antes Trusted Signing, 9,99 USD/mes; para particulares solo en EE. UU. y Canadá), certificado OV (~200–400 USD/año, con clave en hardware o HSM en la nube). Ninguna da confianza instantánea: la reputación se gana con el tiempo. Para un proyecto personal, publicar sin firmar con instrucciones claras y el hash SHA-256 es razonable al principio |
| Datos del jugador | `%APPDATA%\<identificador>\partida.json` (no se borran al desinstalar salvo que el jugador lo elija) |

### 4.3 CI en GitHub Actions

```yaml
# .github/workflows/ci.yml (resumen)
name: ci
on: [push, pull_request]
jobs:
  nucleo:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with: { components: "clippy, rustfmt", targets: "wasm32-unknown-unknown, wasm32-wasip1" }
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace --exclude revientacajas-escritorio
      - run: cargo xtask contenido        # compila TODOS los retos con rustc real

  web:
    needs: nucleo
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: "wasm32-unknown-unknown" }
      - uses: actions/setup-node@v7
        with: { node-version: 24, cache: npm }
      - run: cargo install wasm-bindgen-cli --version 0.2.130 --locked
      - run: npm ci
      - run: cargo xtask wasm
      - run: npm run check            # svelte-check (tipos + accesibilidad)
      - run: npm run test             # vitest
      - run: npx playwright install --with-deps chromium firefox webkit
      - run: npm run e2e              # Playwright + axe en cada pantalla
      - run: npm run build && npx size-limit
      - uses: actions/upload-artifact@v4
        with: { name: web, path: app/build }
```

```yaml
# .github/workflows/web.yml: despliegue (solo en main) y vista previa en PR
      - uses: cloudflare/wrangler-action@v4
        with:
          apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          command: deploy            # en PR: "versions upload" para una URL de vista previa
```

```yaml
# .github/workflows/escritorio.yml: al crear una etiqueta v*
jobs:
  windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: "wasm32-unknown-unknown" }
      - uses: actions/setup-node@v7
        with: { node-version: 24, cache: npm }
      - run: npm ci && cargo xtask wasm
      - uses: tauri-apps/tauri-action@v1   # última publicación: action-v1.0.0; comprobar etiqueta
        env:
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
        with:
          tagName: ${{ github.ref_name }}
          releaseName: "Revientacajas ${{ github.ref_name }}"
          releaseDraft: true
```

Las etiquetas de las acciones (`checkout@v7`, `setup-node@v7`, `wrangler-action@v4`,
`tauri-action`) se verificaron el 16-dic-2026; `upload-artifact@v4` no se verificó y conviene
comprobarla. Renovate o Dependabot, una vez al mes, agrupando npm y cargo.

---

## 5. Experiencia de desarrollo

### 5.1 Tiempos (estimaciones para el equipo del usuario; confirmar en la fase 0)

| Acción | Tiempo esperado | Por qué |
|---|---|---|
| Cambiar un componente Svelte o un estilo | < 0,2 s, sin perder el estado de la pantalla | Recarga en caliente de Vite |
| Cambiar un texto de un reto (TOML) | ~1 s | `xtask` regenera solo ese JSON; Vite recarga |
| Cambiar lógica del núcleo y ver el efecto en la UI | ~3–8 s | Compilación incremental a WASM + `wasm-bindgen` |
| `cargo test -p nucleo` | ~1–3 s incremental | Rust nativo, sin navegador |
| Primera compilación de Tauri | 2–5 min | Cientos de crates la primera vez |
| `npm run tauri dev` incremental | 10–30 s si cambia Rust de Tauri; instantáneo si solo cambia la UI | El backend de Tauri cambia poco |
| `cargo xtask contenido` (todo el temario) | 1–3 min | Compila cada fragmento; en paralelo |

Comparado con una interfaz escrita en Rust (Leptos/Dioxus) o con Bevy, la diferencia más grande
está en la primera fila: iterar el aspecto visual es inmediato, y el diseño de un juego así se
hace a base de cientos de pequeños retoques.

### 5.2 Depuración

- **Interfaz:** DevTools del navegador (y de WebView2 con clic derecho → Inspeccionar en modo
  desarrollo); inspector de componentes de `vite-plugin-svelte` (Alt+clic lleva al archivo).
- **Núcleo:** se depura **en nativo** con pruebas y `dbg!`, sin navegador, porque es Rust puro.
  Los `panic!` dentro del WASM aparecen legibles en consola gracias a
  `console_error_panic_hook`.
- **Frontera:** `wasm-bindgen-test` ejecuta pruebas de la fachada en un navegador real (en CI).
- **Tauri:** registros con `tauri-plugin-log`; los comandos se prueban como funciones Rust
  normales.
- **Visualizaciones:** GSDevTools de GSAP (ahora gratuito) para inspeccionar líneas de tiempo.

### 5.3 Curva de aprendizaje para el jugador que quiera contribuir

El usuario está aprendiendo Rust desde cero. Esta arquitectura le ofrece una **escalera de
contribución** donde cada peldaño coincide con lo que ya sabe:

| Peldaño | Qué toca | Qué necesita saber | Distrito en el que ya lo aprendió |
|---|---|---|---|
| 1 | Escribir un reto nuevo en TOML | Nada de programación; la CI le dice si la respuesta está mal | — |
| 2 | Mejorar un briefing o una explicación | Markdown | — |
| 3 | Añadir un tipo de condición de logro | `enum` con datos y `match` | Club Enum (9) |
| 4 | Añadir un tipo de reto al evaluador | `struct`, `impl`, `Result`, pruebas | Comisaría (12) y Laboratorio (14) |
| 5 | Cambiar el cálculo del botín o los rangos | Funciones, tipos numéricos | Distritos 2–3 |
| 6 | Tocar la interfaz | Svelte + TypeScript (otra disciplina) | — |

Los peldaños 1–5 son **Rust puro y normal**, sin saber nada de WebAssembly ni de JavaScript
(eso está encerrado en `nucleo-wasm`, ~200 líneas). El peldaño 6 exige aprender otro lenguaje:
es el precio de esta opción y se reconoce abiertamente en la sección 6.

### 5.4 Herramientas recomendadas

VS Code con rust-analyzer y la extensión oficial de Svelte; Node 24 (ya instalado; Kit 3 exige
≥ 22.17); Rust 1.100 (ya instalado) más los objetivos wasm; nada más. Sin Docker, sin `just`,
sin servicios externos para desarrollar.

---

## 6. Riesgos y debilidades honestas

| # | Riesgo o debilidad | Gravedad | Mitigación |
|---|---|---|---|
| 1 | **Dos lenguajes y dos ecosistemas** (Rust + TypeScript/Svelte). Más conceptos, más herramientas, más cambios de contexto para un desarrollador que está empezando | Alta | Frontera estrecha y única (`nucleo-wasm`); tipos generados desde Rust; la UI no contiene reglas; escalera de contribución (5.3) que permite aportar mucho sin tocar TS |
| 2 | **Valor pedagógico reducido de la interfaz**: el jugador no puede leer la UI como ejemplo de Rust (en "Rust de punta a punta" sí podría) | Media | Modo rayos X, núcleo escrito como libro, juego de terminal 100 % Rust, modo contribuidor (3.15) |
| 3 | **Cambios frecuentes del ecosistema JS**: SvelteKit 3 acaba de mover la configuración; TypeScript 7.0 aún no es compatible con Kit; Vite 8 es reciente | Media | Versiones fijadas con *lockfile*; actualizaciones mensuales agrupadas; solo dependencias con motivo claro (se descartaron howler y wasm-pack) |
| 4 | **Herramientas WASM de Rust en transición**: cierre de `rustwasm` en 2025; `wasm-bindgen-cli` debe coincidir exactamente con el crate | Media | Sin wasm-pack; `xtask` instala la versión exacta de `wasm-bindgen-cli`; CI falla si no coinciden |
| 5 | **Tauri 3 en alfa**: habrá migración | Baja-media | Quedarse en 2.x; código de Tauri aislado en dos carpetas |
| 6 | **La web no compila código real** (por decisión de seguridad) | Media | Verificación estructural + enlace al Playground oficial + mensaje honesto; Taller completo en escritorio; opción E en el futuro |
| 7 | **rustc en el navegador es experimental**: nightly parcheado por terceros, ~58 MB, COOP/COEP, memoria en móvil | Media (si se adopta) | Función voluntaria, marcada como beta, detrás de un interruptor; no es requisito para terminar el juego |
| 8 | **Términos de uso del Playground no publicados** | Media | No automatizar llamadas sin permiso; solo enlace (mismo mecanismo que rustdoc) |
| 9 | **Contenido incorrecto enseña mal** | Alta si ocurre | CI que compila y ejecuta cada fragmento con el `rustc` fijado; instantáneas de mensajes; al actualizar Rust se revisan los cambios |
| 10 | **Exceso de ambición visual** (3D, audio, arte) que retrase lo pedagógico | Alta | 3D solo en la cerradura; *vertical slice* primero; caída a 2D preparada desde el principio |
| 11 | **Sandbox local**: un fallo en wasmtime o en el prefiltro | Baja | Ejecución sin carpetas ni red; límites de combustible, tiempo y memoria; entorno vacío para `rustc`; solo el propio jugador ejecuta su propio código |
| 12 | **Rendimiento 3D en equipos modestos** | Media | Render bajo demanda, DPR limitado, *sprites* de Blender como alternativa, "Escena 3D: Nunca" |
| 13 | **Pérdida de partida en el navegador** (borrado de datos, modo privado) | Media | `storage.persist()`, respaldo, exportar/importar, aviso visible |
| 14 | **GSAP no es software libre** (licencia propia gratuita de Webflow) en un repositorio público | Baja | Uso permitido gratis, también comercial; aislado tras el `MotorDePasos`; Motion (`motion` 15.0.3, MIT) como sustituto si cambiara la licencia |
| 15 | **SmartScreen** sin firma de código | Baja-media | Instrucciones y hash; firma cuando el proyecto lo justifique |
| 16 | **Un solo desarrollador que aprende** (riesgo de abandono por complejidad) | Alta | Fases cortas con algo jugable al final de cada una; decisiones documentadas; la versión de terminal sigue funcionando durante toda la migración |
| 17 | El repositorio **no declara licencia** | Baja | Elegir una al empezar (por ejemplo, MIT/Apache-2.0 para el código y CC BY-SA para el contenido didáctico) |

**Lo que esta opción hace peor que las otras dos (sin maquillar):**

- Frente a **Rust de punta a punta con UI web** (Leptos/Dioxus): pierde en coherencia de un
  solo lenguaje y en "el juego entero es un ejemplo de Rust". Gana en velocidad de iteración
  visual, en ecosistema de animación/3D/componentes accesibles y en que el editor, que es
  JavaScript en cualquier caso, se integra sin interoperabilidad.
- Frente a **Bevy**: pierde en "sensación de videojuego" (partículas, física, cámara, *shaders*
  sin esfuerzo) y en que todo sería Rust. Gana con claridad en texto, formularios, editor de
  código, accesibilidad, tamaño de la web y velocidad para construir menús y ajustes, que son la
  mayor parte de este juego.

---

## 7. Autoevaluación

Escala 1–10, donde 10 es lo mejor. En "riesgo técnico", 10 significa **riesgo más bajo**.

| Criterio | Nota | Justificación |
|---|---|---|
| Riqueza de UI y animación | **9** | El DOM + Svelte + GSAP + View Transitions es lo más maduro que existe para menús, barras, avisos y animación de interfaz. No llega a 10 porque efectos de "videojuego" puro (partículas, post-procesado) cuestan más que en Bevy. |
| Calidad de las visualizaciones didácticas | **9** | SVG nítido y tematizable, líneas de tiempo controlables paso a paso, narración accesible y vista de tabla, trazas validadas por Rust. |
| Editor de código | **9** | CodeMirror 6 nativo en este entorno: huecos editables, diagnósticos de rustc, móvil, accesible, LSP posible. |
| Web + escritorio | **8** | Una base de código y un instalador pequeño. Resta: la web no compila código real (decisión de seguridad compartida por las tres opciones) y Tauri 3 obligará a migrar. |
| Velocidad de desarrollo | **8** | Recarga en caliente instantánea en la UI y lógica probada en nativo. Resta: dos lenguajes y la frontera WASM. |
| Mantenibilidad | **7** | Arquitectura limpia (núcleo puro, fachada fina, contenido como datos validado por CI). Resta: más dependencias y más cambios de versión en el lado JS. |
| Valor pedagógico (el juego como ejemplo de Rust) | **6** | El núcleo es Rust ejemplar y legible desde el juego (rayos X), y el modo contribuidor es único; pero la mitad visible del código no es Rust. |
| Accesibilidad | **9** | DOM semántico, avisos del compilador de Svelte, bits-ui, axe en CI, lectores de pantalla y escalado de texto reales. |
| Tamaño y rendimiento | **8** | Primera pantalla ≤ 450 KB, WASM pequeño, 3D diferido, instalador de pocos MB. Resta: three.js y los modelos pesan cuando se cargan. |
| Riesgo técnico (10 = más bajo) | **8** | Todas las piezas principales son estables y muy usadas. Los riesgos están acotados en piezas opcionales (rustc en el navegador) o en migraciones previsibles (Tauri 3, TS 7). |
| **Media** | **8,1** | |

---

## 8. Plan por fases

Cada fase termina con algo jugable y publicado. Las duraciones son orientativas para alguien a
tiempo parcial.

| Fase | Objetivo | Entregable | Criterio de salida |
|---|---|---|---|
| **0. Prueba de concepto** (1–2 semanas) | Validar la tubería completa con lo mínimo | Workspace; `nucleo` con un tipo de reto; WASM en una página Svelte con CodeMirror; una traza animada; Tauri abriendo la app; Taller compilando un hola mundo a `wasm32-wasip1` y ejecutándolo en wasmtime | Medidas reales de tamaño (WASM, instalador) y tiempos; decisión wasmtime o wasmi; confirmación de que `wasm32-wasip1` enlaza sin MSVC |
| **1. Rebanada vertical** (4–6 semanas) | Un juego pequeño pero completo | Distritos 1–2; menú, mapa, briefing, cerradura 2D, barras, 3 logros, ajustes con tema, guardado, sonido básico; web publicada | Un principiante juega 30 minutos sin ayuda; axe sin errores |
| **2. El corazón del temario** (6–8 semanas) | Ownership y préstamos, la parte más difícil de Rust | Distritos 3–6; Mesa y Almacén completo; cerradura 3D desde Blender; instalador de Windows con Taller | Retos verificados en CI; prueba con NVDA |
| **3. Resto del temario** (continuo) | Distritos 7–15 | Contenido; vitrina completa; modo contribuidor; rustc en el navegador como beta si las pruebas lo avalan | — |
| **4. Pulido** | Calidad | Auditoría de accesibilidad, rendimiento en móvil, firma de código si procede | Presupuestos de tamaño cumplidos |

Ideas para después (no comprometidas): **mini-vigilante** (un pequeño analizador de propiedad
escrito en Rust que genere las trazas automáticamente para un subconjunto del lenguaje, y que a
su vez sea material de estudio), rust-analyzer vía `@codemirror/lsp-client` en escritorio, y
sincronización de partidas con Workers + D1.

---

## 9. Fuentes y verificaciones

**Verificado el 16-dic-2026:**

- Versiones de crates: consultas a `cargo search` y a la API de crates.io (versión estable más
  reciente frente a prerelease). Destacado: tauri 2.13.1 estable y 3.0.0-alpha.7 en prerelease;
  wasmtime 51.0.1 estable y 52.0.0-rc.1 en prerelease.
- Versiones de npm: `npm view <paquete> version` y `peerDependencies` (de ahí la incompatibilidad
  de SvelteKit 3.5.3 con TypeScript 7.0.x).
- Etiquetas de GitHub Actions: API de *releases* de GitHub.
- Contrastes de color: calculados con la fórmula de luminancia relativa de WCAG 2.x.

**Documentación y artículos consultados:**

- [Sunsetting the rustwasm GitHub org (blog de Rust, 2025)](https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org)
- [Life after wasm-pack: an opinionated deconstruction](https://nickb.dev/blog/life-after-wasm-pack-an-opinionated-deconstruction/)
- [Future of Rust WASM (foro de usuarios de Rust)](https://users.rust-lang.org/t/future-of-rust-wasm/133089)
- [rust-lang/rust-playground (README: límites del sandbox; sin términos de uso de API)](https://github.com/rust-lang/rust-playground)
- [Issue #194 del Playground: CORS desde documentación local](https://github.com/rust-lang/rust-playground/issues/194)
- [mdbook-exercises (usa la API del Playground desde el navegador)](https://github.com/guyernest/mdbook-exercises)
- [rust-playground-inbrowser: rustc en el navegador (58 MB, COOP/COEP, 0,3 s)](https://github.com/ryancbuckley/rust-playground-inbrowser)
- [rust-web-offline: PWA con rustc + Cranelift + wild](https://github.com/claudelesniewski/rust-web-offline)
- [rubri: Miri en el navegador](https://github.com/LyonSyonII/rubri)
- [Svelte: `svelte/motion` (Spring, Tween, prefersReducedMotion)](https://svelte.dev/docs/svelte/svelte-motion)
- [CodeMirror: ejemplo de solo lectura](https://codemirror.net/examples/readonly/)
- [SvelteKit 3 y adapter-static 4 en proyectos Tauri (ejemplo de migración)](https://github.com/esoltys/luminous/pull/1578)
- [Tauri v2: instalador de Windows y modos de WebView2](https://v2.tauri.app/distribute/windows-installer/)
- [Microsoft: opciones de firma de código](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
- [Microsoft: reputación de SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)
- [Azure Artifact Signing: precio y requisitos](https://my-ssl.com/learn/azure-trusted-signing-vs-code-signing-certificate)
- [Cloudflare Pages vs Workers en 2026](https://dev.to/rickcogley/cloudflare-pages-vs-workers-in-2026-migration-guide-ka7)
- [Workers static assets para sitios nuevos](https://www.hesham.us/cloudflare-field-manual/cloudflare-pages-vs-workers-static-assets-start-new-on-workers)
- [GSAP: 100 % gratis con todos los plugins (repositorio oficial)](https://github.com/greensock/GSAP)
- [GSAP 3.13 release](https://gsap.com/blog/3-13/)
- [Wasmtime: `Store` (combustible, épocas, límites)](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html)

**No verificado (comprobar en la fase 0):**

- Que `rustc --target wasm32-wasip1` enlace en Windows sin las Build Tools de MSVC para un
  archivo sin dependencias (muy probable por `rust-lld`, pero no probado en este equipo: no se
  modificó la instalación de Rust del usuario).
- Los tamaños del presupuesto (3.13) y del instalador (4.2): son estimaciones.
- El límite exacto de 25 MiB por archivo en Workers static assets.
- La etiqueta exacta de `actions/upload-artifact` y la forma de la etiqueta mayor de
  `tauri-action` (la última publicación es `action-v1.0.0`).
- El mecanismo actual para activar `getrandom` en `wasm32-unknown-unknown` (se evita con la
  semilla inyectada desde JS).
