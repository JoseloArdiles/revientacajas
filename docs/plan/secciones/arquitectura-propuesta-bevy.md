# Arquitectura propuesta: motor de videojuegos Bevy

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> Documento de defensa de la opción **"Revientacajas hecho con Bevy"** (2D + un toque de 3D,
> ECS, exportado a WebAssembly para la web y nativo para Windows).
> Compite con otras dos opciones: *Rust de punta a punta con UI web* e *Híbrido: frontend
> TypeScript + núcleo Rust a WASM*. Aquí se hace el mejor caso posible para Bevy **sin esconder
> sus debilidades**; el apartado 7 y la autoevaluación del apartado 8 son deliberadamente severos.
>
> Fecha de redacción: 16 de diciembre de 2026. Las versiones del apartado 2 se consultaron ese día
> en la API de crates.io y en las notas de versión oficiales. Lo que no se pudo verificar está
> marcado como **(sin verificar)** o **(estimación)**.

---

## Índice

0. [Ficha rápida para el juez](#0-ficha-rápida-para-el-juez)
1. [Resumen de la propuesta y por qué encaja](#1-resumen-de-la-propuesta-y-por-qué-encaja)
2. [Stack concreto, herramientas y estructura de carpetas](#2-stack-concreto-herramientas-y-estructura-de-carpetas)
3. [Sistema visual: tokens de diseño y cómo se implementan en Bevy](#3-sistema-visual-tokens-de-diseño-y-cómo-se-implementan-en-bevy)
4. [Cómo cumple cada requisito](#4-cómo-cumple-cada-requisito)
5. [Despliegue y CI](#5-despliegue-y-ci)
6. [Experiencia de desarrollo](#6-experiencia-de-desarrollo)
7. [Riesgos y debilidades honestas](#7-riesgos-y-debilidades-honestas)
8. [Autoevaluación](#8-autoevaluación)
9. [Plan por fases (específico de esta arquitectura)](#9-plan-por-fases-específico-de-esta-arquitectura)
10. [Qué está verificado y qué no](#10-qué-está-verificado-y-qué-no)
11. [Fuentes](#11-fuentes)

---

## 0. Ficha rápida para el juez

| Aspecto | Propuesta Bevy |
|---|---|
| Motor | **Bevy 0.20.1** (28-10-2026), ECS, render wgpu |
| Lenguajes | **Solo Rust** en el juego. HTML/CSS mínimos para la pantalla de carga web. Unas 80 líneas de JavaScript si se activa el proxy del Playground (opcional) |
| UI | `bevy_ui` + widgets sin estilo de `bevy_ui_widgets` (menús, HUD, ajustes, logros) y **`bevy_egui` 0.43 (egui 0.36)** solo para el editor de código y paneles densos |
| Visualizaciones didácticas | Escenas 2D del propio motor (sprites, formas, flechas, línea de tiempo) dirigidas por **guiones en RON**, sincronizadas con el código paso a paso. Minijuegos interactivos de préstamos |
| 3D | Una sola escena 3D en tiempo real: **la puerta de la cámara acorazada** (glTF exportado desde Blender 5.2), incrustada en la UI con `ViewportNode` |
| Editor de código | `egui_code_editor` 0.4.2 para empezar; widget propio sobre `egui::TextEdit` con resaltado del lexer de rustc en la versión final. Plan B en web: CodeMirror 6 superpuesto al canvas |
| Retos de código real | Escritorio: `rustc` local en un sandbox (carpeta temporal, Job Object de Windows, límites de tiempo y memoria). Web: no se compila en el MVP; más adelante, Rust Playground oficial a través de un Worker de Cloudflare con límites, **solo si los mantenedores lo aprueban** |
| Guardado | `bevy_settings` (ajustes) + `bevy_pkv` 0.17 (progreso): `localStorage` en web y archivo en `%APPDATA%` en escritorio. Código de exportación para pasar la partida de la web al escritorio |
| Web | `trunk` 0.22.2 → WebGL2 → Cloudflare (Pages o Workers con assets estáticos) |
| Escritorio | `cargo-packager` 0.11.8 → instalador NSIS para Windows |
| Punto más fuerte | Sensación de **juego de verdad** y visualizaciones de memoria interactivas. Todo el juego es un ejemplo de Rust que el jugador puede leer (modo "rayos X") |
| Punto más débil | **Accesibilidad en la web** (un canvas no existe para los lectores de pantalla), **editor de código** inferior a CodeMirror, **tamaño de descarga** (5–9 MB comprimido, estimación) y velocidad de desarrollo de la UI con mucho texto |
| Nota media de la autoevaluación | **6,3 / 10** (ver apartado 8) |

---

## 1. Resumen de la propuesta y por qué encaja

### 1.1 La propuesta en una frase

Convertir *Revientacajas* en un **videojuego de verdad** hecho con Bevy, el motor de juegos más
usado del ecosistema Rust: cada caja fuerte es un reto de Rust, la puerta de la cámara se abre en
3D cuando aciertas, la memoria del programa se ve como un archivador (la pila) y un almacén del
puerto (el montón), y **todo lo que el jugador ve está escrito en el lenguaje que está aprendiendo**.

### 1.2 Por qué un motor de juegos y no una página web

El usuario pidió literalmente: menús, barras de progreso, logros, ajustes, modo noche,
explicaciones visuales y *"un buen juego"*. Las tres arquitecturas pueden hacer menús y ajustes.
La diferencia está en las otras dos cosas:

1. **"Jugar = aprender" exige sensación de juego.** El bucle que engancha (elegir golpe →
   resolver cerraduras → ver abrirse la puerta → contar el botín → subir de rango) vive de luz,
   sonido, cámara, partículas y ritmo. Un motor está construido para eso; en una web cada efecto
   es una pieza suelta (CSS, una librería de animación, un canvas aparte, WebAudio...).
2. **Las explicaciones de Rust son espaciales y temporales.** Ownership, préstamos, pila/montón y
   lifetimes se entienden viendo **cosas que se mueven en el espacio a lo largo del tiempo**:
   un ticket que pasa de una mano a otra, un pase de visita que caduca, un cajón que se cierra al
   llegar a `}`. Eso es una escena con objetos, capas, cámara, interpolación y arrastrar y soltar:
   el terreno natural de un motor. Además permite **minijuegos didácticos** (repartir llaves sin
   conflictos, estirar turnos de vigilancia) en vez de solo animaciones que se miran.
3. **Un solo lenguaje.** El jugador no tiene que aprender HTML, CSS ni TypeScript para entender o
   modificar su juego. Cada pantalla tiene un botón "Rayos X" que enseña el código Rust que la
   dibuja (apartado 4.16). El núcleo del juego (`rc_nucleo`) se escribe a propósito en el orden
   del Rust Book (structs, enums, `match`, `Option`, `Result`, traits) para que sea material de
   lectura después de cada nivel.
4. **Escritorio nativo de verdad.** El reto final de cada nivel (escribir código Rust real que se
   compila) necesita invocar `rustc` en la máquina del jugador. Un binario nativo de Bevy lo hace
   con `std::process::Command`, sin capas intermedias (Tauri, Electron, servidores locales).
5. **Mismo código para web y escritorio.** El mismo crate se compila a `x86_64-pc-windows-msvc`
   y a `wasm32-unknown-unknown`; solo cambian dos módulos con `#[cfg(target_arch = "wasm32")]`
   (corrector y guardado).
6. **Continuidad con lo que ya existe.** El proyecto actual es Rust con Cargo, tiene una paleta
   noir muy reconocible (ámbar `38;5;214`, dorado, neón magenta `38;5;170`, sirenas roja y azul)
   y un tono de comentarios didácticos en español. La propuesta conserva esa identidad y la lleva a
   píxeles, luz y sonido.

### 1.3 Por qué Bevy y no otro motor

| Alternativa | Por qué no es la elegida |
|---|---|
| Godot 4 + `gdext` (Rust) | La lógica quedaría repartida entre GDScript, escenas `.tscn` y Rust. El jugador vería poco Rust. Exportación web con hilos compartidos más delicada |
| Fyrox | Buena UI y editor propio, pero comunidad mucho menor, menos ejemplos y menos crates de terceros |
| macroquad / notan | Muy ligeros y rápidos de compilar, pero sin sistema de UI serio, sin ECS ni glTF completo. Habría que construir demasiado a mano |
| Unity / Unreal | No son Rust. Contradicen el valor pedagógico |

Bevy, además, es en sí mismo un ejemplo de Rust avanzado (traits, genéricos, macros) que el
jugador podrá estudiar cuando termine el temario.

### 1.4 Lo que esta propuesta NO es (para que nadie se lleve sorpresas)

- **No es la mejor herramienta para pantallas con mucho texto.** Los briefings, las explicaciones
  y el editor son texto. Bevy dibuja texto bien, pero no tiene maquetación tipo documento, ni
  selección de texto en etiquetas normales, ni "buscar en la página", ni traductor del navegador.
- **No es accesible para lectores de pantalla en la web** sin trabajo extra (apartado 4.13).
- **No pesa poco.** La primera visita web descarga varios megas de WebAssembly.
- **No es la opción más rápida de construir.** La UI se programa en Rust, sin CSS ni inspector
  del navegador. Se compensa con widgets propios reutilizables y recarga en caliente de contenido.

---

## 2. Stack concreto, herramientas y estructura de carpetas

### 2.1 Crates y versiones verificadas (crates.io, 16-12-2026)

La columna "Compatibilidad" se comprobó leyendo las dependencias declaradas de cada versión en la
API de crates.io, no de memoria.

| Pieza | Crate | Versión | Compatibilidad comprobada | Para qué |
|---|---|---|---|---|
| Motor | `bevy` | **0.20.1** (28-10-2026, MSRV 1.97.1) | El usuario tiene Rust 1.100: OK | ECS, render, UI, texto, audio, assets, estados |
| UI inmediata | `bevy_egui` | **0.43.2** (11-12-2026) | bevy `^0.20`, **egui `^0.36`** | Editor de código, paneles densos, depuración |
| Editor | `egui_code_editor` | **0.4.2** (no la 0.5.1) | egui `^0.36` (la 0.4.3 y la 0.5.x ya piden egui 0.37) | Editor con números de línea y `Syntax::rust()` |
| Extras egui | `egui_extras` | **0.36.2** | egui `^0.36.2`; `syntect` opcional | Tablas, imágenes; resaltado alternativo |
| Markdown en egui | `egui_commonmark` | **0.25.0** (opcional) | egui `^0.36` | Solo si algún panel egui necesita Markdown |
| Markdown propio | `pulldown-cmark` | 0.13.6 | Rust puro | Convertir briefings `.md` en texto rico de `bevy_ui` |
| Guardado | `bevy_pkv` | **0.17.0** | bevy 0.20 (tabla oficial del README) | `localStorage` (web, JSON) y `redb` (escritorio) |
| Ajustes | `bevy` con la feature `bevy_settings` | 0.20 | Integrado desde 0.19 | Ajustes como recursos; archivo o `localStorage` según plataforma |
| Animación UI | `bevy_tweening` | 0.17.0 | bevy `^0.20` | Transiciones de interfaz, contadores, toasts |
| Carga | `iyes_progress` | 0.18.0 | bevy 0.20 | Estados de carga con progreso real |
| Idioma | `bevy_fluent` | 0.16.0 | bevy `^0.20` | Textos de interfaz en Fluent (`.ftl`), plurales |
| Formas 2D | `bevy_vector_shapes` | 0.14.0 | bevy `^0.20` | Flechas, arcos, líneas de tiempo de las visualizaciones |
| SVG | `bevy_svg` | 0.20.0 | bevy `^0.20` | Iconos vectoriales teselados (funciona en WebGL2) |
| Inspector (solo desarrollo) | `bevy-inspector-egui` | 0.38.0 | bevy 0.20, bevy_egui 0.43 | Inspeccionar entidades en caliente |
| Assets embebidos (escritorio) | `bevy_embedded_assets` | 0.17.0 | bevy 0.20 | Un `.exe` que no depende de la carpeta `assets/` |
| Ritmo de fotogramas | `bevy_framepace` | 0.23.0 (opcional) | bevy 0.20 | Limitar FPS en portátiles |
| Contenido | `serde` 1.0.230, `ron` 0.12.3 | | | Niveles, retos, logros y guiones en RON |
| Lexer de Rust | `ra-ap-rustc_lexer` | 0.190.0 (fijar versión exacta) | Sin garantías de estabilidad | **El mismo lexer que usa rustc** para el resaltado |
| Análisis sintáctico | `syn` | 3.0.10 | Rust puro, compila a wasm | Filtro del sandbox y comprobación de sintaxis en la web |
| Sandbox Windows | `win32job` 2.1.0, `wait-timeout` 0.2.1, `tempfile` 3.27.0 | | Solo escritorio | Límites de memoria, tiempo y procesos |
| Rutas | `directories` | 6.0.0 | Solo escritorio | `%APPDATA%\Revientacajas` |
| Web | `wasm-bindgen` 0.2.130, `web-sys` 0.3.107, `gloo-net` 0.8.0 | | Solo wasm | Preferencias del sistema, `fetch` al proxy, capa accesible |
| Worker (opcional) | JavaScript plano o `worker` 0.9.0 (workers-rs) | | | Proxy del Playground con límites |

**Cadena de compatibilidad crítica (hay que respetarla al pie de la letra):**

```text
bevy 0.20.1 ──► bevy_egui 0.43.x ──► egui 0.36.x ──► egui_code_editor =0.4.2
                                                 ├─► egui_extras 0.36.2
                                                 └─► egui_commonmark =0.25.0
```

La última `egui` es la 0.38.1 (15-12-2026), pero `bevy_egui` todavía no la usa. Si alguien añade
`egui_code_editor = "0.5"` sin mirar, Cargo meterá dos `egui` distintas y nada compilará. Esto se
fija con `=` en `Cargo.toml` y una nota en el README.

**Crates descartadas a propósito (y por qué):**

| Crate | Motivo |
|---|---|
| `bevy_hanabi` 0.20 (partículas GPU) | Su README dice que en wasm **solo funciona con WebGPU**. La web irá con WebGL2 |
| `bevy_vello` 0.15 (vectores) | Vello se basa en shaders de cómputo: en la web **necesita WebGPU** |
| `bevy_cosmic_edit` 0.26 | Su última versión depende de **bevy 0.15**: abandonada para nuestro uso |
| `bevy_lunex` 0.7 | Va por bevy 0.19: un paso por detrás |
| `bevy_mod_picking` | Obsoleta: el picking está dentro de Bevy desde la 0.15 |
| `bevy_kira_audio` 0.27 | Funciona con bevy 0.20, pero el audio integrado basta para el MVP y viene en la colección `2d` |

### 2.2 Herramientas de build

| Herramienta | Versión | Uso | Notas |
|---|---|---|---|
| `rustup` + Rust estable | 1.100 (instalado) | Todo | Añadir `rustup target add wasm32-unknown-unknown` |
| **`trunk`** | **0.22.2** (18-11-2026) | Build y servidor de desarrollo web | Llama a `wasm-bindgen` y `wasm-opt` por nosotros. Estable y muy usado con Bevy |
| `wasm-bindgen-cli` | 0.2.130 | Lo descarga `trunk` | Debe coincidir con la versión de la crate `wasm-bindgen` |
| `wasm-opt` (binaryen) | Lo descarga `trunk` | Reducir el `.wasm` (`-Oz`) | Lento: solo en builds de publicación |
| Bevy CLI | `cli-v0.1.0-alpha.2` (24-09-2025) | Alternativa a trunk (`bevy run web`) | **Alfa, no está en crates.io y no se actualiza desde hace 15 meses**: no se elige como base |
| Dioxus CLI (`dx`) | La que coincida con `subsecond` en `Cargo.lock` | Hot patching de sistemas en escritorio | Opcional. No funciona en wasm. En Windows tiene incompatibilidades conocidas (apartado 6.2) |
| `cargo-packager` | 0.11.8 | Instalador Windows (NSIS `.exe` o MSI) | Alternativas: `cargo-dist` 0.34.0, `cargo-wix` 0.3.9 |
| `wrangler` | 4.36 o posterior | Publicar en Cloudflare y el Worker opcional | El binding de rate limiting pide wrangler ≥ 4.36 |
| Blender | 5.2 (instalado) | Modelo de la puerta (glTF) y sprites renderizados | Scripts `bpy` en modo `-b` (sin ventana) |
| Inkscape | instalado | Iconos y arte 2D en SVG | Exportación a PNG por línea de comandos |

### 2.3 `Cargo.toml` propuestos (esquema)

El juego de terminal actual **no se toca**: el `Cargo.toml` raíz sigue siendo el paquete
`revientacajas` y además declara un *workspace* con los crates nuevos. Así `cargo run` y
`cargo run --example etapa07_struct_caja` siguen funcionando igual que hoy.

```toml
# Cargo.toml (raíz) — se añade la sección [workspace]; lo demás queda igual
[workspace]
members = ["crates/*", "xtask"]
resolver = "3"

[workspace.package]
edition = "2024"
rust-version = "1.97"

# Compilar rápido en desarrollo: nuestro código un poco optimizado y las
# dependencias (Bevy) muy optimizadas. Recomendación de la guía oficial de Bevy.
[profile.dev]
opt-level = 1
[profile.dev.package."*"]
opt-level = 3

[profile.release]
lto = "thin"
codegen-units = 1

# Perfil para la web: lo más pequeño posible. Medir "z" contra "s" en la Fase 0.
[profile.web-release]
inherits = "release"
opt-level = "z"
lto = "fat"
panic = "abort"
strip = "debuginfo"
```

```toml
# crates/rc_juego/Cargo.toml — el juego Bevy
[package]
name = "rc_juego"
version = "0.1.0"
edition.workspace = true
rust-version.workspace = true

[features]
default = []
dev = ["bevy/dynamic_linking", "bevy/file_watcher", "dep:bevy-inspector-egui"]
web = ["bevy/webgl2", "bevy/web"]

[dependencies]
rc_nucleo = { path = "../rc_nucleo" }
# Colecciones de features de Bevy 0.18+: compilamos solo lo que usamos.
# En la Fase 0 se sustituye "3d" por las features sueltas que de verdad
# necesite la puerta (pbr + gltf) y se mide el tamaño del .wasm.
bevy = { version = "=0.20.1", default-features = false, features = [
    "2d", "3d", "ui", "bevy_settings", "png", "vorbis",
] }
bevy_egui = "0.43.2"
egui_code_editor = "=0.4.2"
bevy_pkv = "0.17"
bevy_fluent = "0.16"
bevy_tweening = "0.17"
bevy_vector_shapes = "0.14"
bevy_svg = "0.20"
iyes_progress = "0.18"
serde = { version = "1", features = ["derive"] }
ron = "0.12"
pulldown-cmark = { version = "0.13", default-features = false }
bevy-inspector-egui = { version = "0.38", optional = true }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "=0.2.130"
web-sys = { version = "0.3", features = ["Window", "MediaQueryList", "Document", "Element"] }
gloo-net = "0.8"

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
rc_sandbox = { path = "../rc_sandbox" }
directories = "6"
bevy_embedded_assets = "0.17"
```

```toml
# .cargo/config.toml
[target.x86_64-pc-windows-msvc]
linker = "rust-lld.exe"          # enlazador rápido (guía oficial de Bevy)

[target.wasm32-unknown-unknown]
# getrandom necesita saber que está en el navegador. En getrandom 0.3 era así;
# con getrandom 0.4 hay que confirmarlo (sin verificar).
rustflags = ['--cfg', 'getrandom_backend="wasm_js"']

[alias]
xtask = "run -p xtask --"
```

### 2.4 Estructura de carpetas propuesta

```text
revientacajas/
├─ Cargo.toml                    # paquete de terminal actual + [workspace]
├─ src/  examples/  deploy/      # EL JUEGO DE TERMINAL ACTUAL, intacto ("modo clásico")
├─ rust-toolchain.toml           # canal estable + target wasm32
├─ .cargo/config.toml
│
├─ crates/
│  ├─ rc_nucleo/                 # Rust puro, SIN Bevy. Se prueba con `cargo test` en segundos
│  │  └─ src/
│  │     ├─ lib.rs
│  │     ├─ reto.rs              # enum Reto y sus variantes (opción múltiple, huecos...)
│  │     ├─ evaluar.rs           # fn evaluar(&Reto, &Respuesta) -> Veredicto
│  │     ├─ progreso.rs          # struct Progreso, versiones y migraciones
│  │     ├─ logros.rs            # catálogo y fn comprobar_logros(...)
│  │     ├─ repaso.rs            # cajas de Leitner para el "repaso nocturno"
│  │     ├─ contenido.rs         # carga y validación de RON
│  │     ├─ resaltado.rs         # tokens de Rust con ra-ap-rustc_lexer
│  │     └─ diagnosticos.rs      # E0382, E0499, E0502... explicados en español
│  │
│  ├─ rc_juego/                  # La aplicación Bevy (un plugin por carpeta)
│  │  └─ src/
│  │     ├─ main.rs              # App::new().add_plugins(...)
│  │     ├─ estados.rs           # enum Pantalla, enum FaseGolpe (SubStates)
│  │     ├─ tema/                # tokens.rs, fuentes.rs, apariencia.rs, egui_visuals.rs
│  │     ├─ ui/                  # boton.rs, barra_pines.rs, interruptor.rs, deslizador.rs,
│  │     │                       # foco.rs, texto_rico.rs, toast.rs, vista_codigo.rs
│  │     ├─ pantallas/           # titulo.rs, mapa.rs, briefing.rs, golpe.rs, explicacion.rs,
│  │     │                       # resultado.rs, logros.rs, ajustes.rs, rayos_x.rs, creditos.rs
│  │     ├─ cerradura/           # escena_3d.rs, dial.rs, pines.rs, apertura.rs
│  │     ├─ visualizador/        # guion.rs, archivador.rs (pila), almacen.rs (montón),
│  │     │                       # tickets.rs (flechas), turnos.rs (lifetimes), minijuegos/
│  │     ├─ editor/              # editor_egui.rs, barra_teclas.rs, web_codemirror.rs (plan B)
│  │     ├─ corrector/           # mod.rs (trait Corrector), local.rs, playground.rs
│  │     ├─ guardado.rs  audio.rs  i18n.rs  accesibilidad.rs  rendimiento.rs
│  │     └─ web.rs               # solo wasm: preferencias del sistema, capa accesible
│  │
│  ├─ rc_sandbox/                # Solo escritorio: ejecutar rustc y el programa con límites
│  └─ xtask/                     # validar-contenido, presupuesto-web, empaquetar, copiar-fuentes
│
├─ contenido/                    # Lo editable sin saber Bevy (ideal para contribuir pronto)
│  ├─ niveles/
│  │  ├─ 01_barrio_variables/
│  │  │  ├─ nivel.ron            # nombre, orden, conceptos, cerraduras
│  │  │  ├─ briefing.md          # la mini-lección del jefe
│  │  │  ├─ retos/*.ron
│  │  │  ├─ explicaciones/*.md
│  │  │  └─ visualizaciones/*.ron + *.rs   # guion + código que se valida en CI
│  │  └─ ...
│  └─ logros.ron
│
├─ assets/                       # Lo que carga el motor
│  ├─ fuentes/                   # Big Shoulders, Atkinson Hyperlegible Next y Mono + OFL.txt
│  ├─ i18n/es-ES/*.ftl
│  ├─ sprites/  iconos/  modelos/camara.glb  sonido/*.ogg
│  └─ codigo_fuente/             # copia generada por xtask para el modo "rayos X"
│
├─ arte/                         # Fuentes originales: .blend, .svg (Git LFS)
├─ herramientas/blender/         # render_sprites.py, exportar_puerta.py
├─ web/                          # index.html, carga.css, _headers, worker/ (opcional)
└─ .github/workflows/            # ci.yml, web.yml, escritorio.yml
```

**Por qué esta división importa para un principiante:** `rc_nucleo` y `contenido/` no necesitan
saber nada de Bevy. Son el sitio donde el usuario puede contribuir desde el nivel 7 (structs) del
temario; `rc_juego` llega más tarde.

### 2.5 Capas de la arquitectura

```mermaid
flowchart TB
    subgraph C["contenido/ (RON + Markdown, en español)"]
        N[niveles, retos, briefings]
        G[guiones de visualización]
        L[logros.ron]
    end
    subgraph NU["rc_nucleo (Rust puro, sin Bevy)"]
        R[Reto y evaluar]
        P[Progreso y repaso]
        LO[Logros]
        D[Diagnósticos en español]
        RS[Resaltado con el lexer de rustc]
    end
    subgraph J["rc_juego (Bevy 0.20)"]
        E[Estados y pantallas]
        UI[bevy_ui: menús, HUD, ajustes]
        EG[bevy_egui: editor]
        V[Visualizador 2D y minijuegos]
        PU[Puerta 3D glTF]
        CO[trait Corrector]
    end
    subgraph PL["Plataforma"]
        SB["rc_sandbox: rustc local (Windows)"]
        PW["Worker de Cloudflare: Playground (opcional)"]
        AL["Guardado: APPDATA o localStorage"]
    end
    C --> NU
    NU --> J
    CO --> SB
    CO --> PW
    J --> AL
```

### 2.6 Máquina de estados de las pantallas

Bevy 0.20 tiene `States`, `SubStates`, `OnEnter`/`OnExit` y `DespawnOnExit` (comprobado en
docs.rs). Cada pantalla crea sus entidades al entrar y Bevy las borra al salir.

```mermaid
stateDiagram-v2
    [*] --> Cargando
    Cargando --> Titulo
    Titulo --> Mapa: Continuar o Nueva partida
    Titulo --> Ajustes
    Mapa --> Briefing: Elegir golpe
    Mapa --> Logros
    Mapa --> Repaso: Repaso nocturno
    Briefing --> Golpe: Empezar el golpe
    state Golpe {
        [*] --> Reto
        Reto --> Explicacion: Comprobar respuesta
        Explicacion --> Visualizador: Verlo paso a paso
        Visualizador --> Explicacion
        Explicacion --> Reto: Siguiente cerradura
        Reto --> Taller: Cerradura final (escribir código)
        Taller --> Apertura: Pruebas superadas
        Reto --> Apertura: Último pin
    }
    Golpe --> Resultado
    Resultado --> Mapa
```

```rust
// crates/rc_juego/src/estados.rs (esquema)
use bevy::prelude::*;

/// La pantalla en la que está el jugador. Solo puede haber una a la vez:
/// por eso es un `enum` y no varios `bool`.
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Pantalla {
    #[default]
    Cargando,
    Titulo,
    Mapa,
    Briefing,
    Golpe,
    Resultado,
    Logros,
    Ajustes,
    Repaso,
}

/// Dentro de un golpe hay fases. Este estado solo existe mientras
/// `Pantalla` vale `Golpe` (eso es un SubState).
#[derive(SubStates, Default, Debug, Clone, PartialEq, Eq, Hash)]
#[source(Pantalla = Pantalla::Golpe)]
pub enum FaseGolpe {
    #[default]
    Reto,
    Explicacion,
    Visualizador,
    Taller,
    Apertura,
}
```

---

## 3. Sistema visual: tokens de diseño y cómo se implementan en Bevy

> Aplicando las directrices de diseño del equipo: identidad propia del tema, tokens con nombre,
> audacia en un solo sitio, movimiento escaso e intencional y accesibilidad AA.

### 3.1 Concepto: "Sodio y plano"

El mundo de un atraco tiene dos caras, y son exactamente los dos modos de color:

- **Noche (sodio):** la calle mojada bajo farolas de vapor de sodio, el brillo naranja sobre el
  asfalto azul, el neón magenta del mercado negro de El Tuerto, las sirenas. Es la noche del golpe.
- **Día (plano):** la mesa del jefe la mañana anterior. Papel de calco gris azulado sobre un plano
  del banco, tinta azul de Prusia, sellos ámbar. Es la planificación.

El jugador no cambia solo de colores: cambia de **momento del atraco**. En modo noche la puerta 3D
se ilumina con luces de sodio y luna; en modo día, con la luz fría de una oficina.

### 3.2 Color (tokens con nombre, por modo)

Los contrastes se calcularon con la fórmula WCAG 2.x (luminancia relativa) para este documento.

**Modo noche: "Sodio"**

| Token | Hex | Rol | Contraste sobre `asfalto` | Contraste sobre `acero` |
|---|---|---|---|---|
| `asfalto` | `#172231` | Fondo general (azul tinta, **no** negro) | | |
| `acero` | `#26374A` | Paneles, expediente, barra superior | | |
| `niebla` | `#DCE5EA` | Texto principal | 12,55 : 1 | 9,51 : 1 |
| `humo` | `#9FB0BE` | Texto secundario | 7,20 : 1 | 5,46 : 1 |
| `sodio` | `#F0A23A` | **Acción principal**, progreso, foco | 7,59 : 1 | 5,75 : 1 |
| `neon` | `#F07AB4` | Mercado negro, pistas del estetoscopio | 6,22 : 1 | 4,72 : 1 |
| `abierto` | `#57C285` | Éxito, caja abierta | 7,22 : 1 | 5,48 : 1 |
| `sirena_roja` | `#FF7A7A` | Alarma, error | 6,35 : 1 | 4,81 : 1 |
| `sirena_azul` | `#7DB2F8` | Información, policía | 7,33 : 1 | 5,55 : 1 |

Texto `asfalto` sobre botón `sodio`: 7,59 : 1.

**Modo día: "Plano"**

| Token | Hex | Rol | Contraste sobre `calco` | Contraste sobre `papel` |
|---|---|---|---|---|
| `calco` | `#E3ECF1` | Fondo (papel de calco azulado, **no** crema) | | |
| `papel` | `#F6F9FB` | Paneles y expediente | | |
| `prusia` | `#1B3352` | Texto principal (tinta azul de Prusia) | 10,68 : 1 | 12,10 : 1 |
| `grafito` | `#4A5D70` | Texto secundario | 5,67 : 1 | 6,43 : 1 |
| `sello` | `#9A5400` | **Acción principal** (ámbar oscuro de sello) | 4,81 : 1 | 5,45 : 1 |
| `neon_dia` | `#A1235F` | Mercado negro, pistas | 6,00 : 1 | 6,80 : 1 |
| `abierto_dia` | `#1E6E44` | Éxito | 5,20 : 1 | 5,90 : 1 |
| `alarma_dia` | `#B42323` | Alarma, error | 5,47 : 1 | 6,20 : 1 |
| `info_dia` | `#1F52B0` | Información | 6,06 : 1 | 6,87 : 1 |

Texto `papel` sobre botón `sello`: 5,45 : 1.

**Regla de oro del color:** ningún significado depende solo del color. Las pistas clásicas del
juego (`#`, `~`, `.`) se conservan como **forma + color + texto**: pin subido con marca, pin
ladeado, pin caído; y cada una tiene su nombre accesible ("en su sitio", "en otro sitio", "no
está"). Hay además un ajuste de **alto contraste** que sube el texto secundario al principal y
engorda bordes y foco.

### 3.3 Tipografía

| Rol | Familia | Por qué esta y no otra |
|---|---|---|
| Títulos grandes (≥ 44 px): nombre del juego, nombre de cada golpe | **Big Shoulders Stencil** (variable, OFL) | La letra de plantilla es la de las cajas de carga, los furgones blindados y los sellos de mercancía: vocabulario del atraco. Gótica condensada de Chicago, ciudad de gánsteres |
| Encabezados (22–35 px) | **Big Shoulders Display** (misma superfamilia, sin plantilla) | Mantiene el carácter condensado sin cansar |
| Texto, botones, menús | **Atkinson Hyperlegible Next** (OFL, Braille Institute) | Diseñada para distinguir letras parecidas (I/l/1, O/0). Ideal para principiantes y para baja visión. Tiene todos los signos del español (¿ ¡ ñ á ü) |
| Código | **Atkinson Hyperlegible Mono** (OFL) | La misma familia legible, en monoespaciada. La monoespaciada se usa **solo para código**, nunca para etiquetas |

Escala tipográfica: base **18 px** (más grande de lo habitual porque el público lee mucho y
empieza de cero), razón **1,25** (tercera mayor), redondeada:

| Paso | px | Uso |
|---|---|---|
| −1 | 14 | Notas al pie, atajos de teclado |
| 0 | 18 | Texto normal, botones |
| 1 | 22 | Enunciado del reto |
| 2 | 28 | Títulos de panel |
| 3 | 35 | Títulos de pantalla |
| 4 | 44 | Nombre del golpe en el mapa |
| 5 | 55 | Nombre del golpe en el briefing |
| 6 | 69 | Logotipo en la pantalla de título |

Interlineado 1,5 en texto, 1,45 en código, 1,0 en títulos de plantilla. Líneas de lectura de
**68 caracteres como máximo** en briefings y explicaciones. Todo alineado a la izquierda; nada de
párrafos centrados. En Bevy 0.20 los tamaños se expresan en `Val::Rem` para que el ajuste de
"Tamaño del texto" escale la tipografía sin romper la maquetación.

### 3.4 Maquetación: "La puerta y el expediente"

Concepto: la pantalla de juego se divide por una **costura de acero vertical**. A la izquierda
(≈ 40 %), **la puerta**: el mundo, la cerradura 3D, los pines. A la derecha (≈ 60 %), **el
expediente**: lo que se lee y se responde. Arriba, una barra fina con dónde estás y qué tienes.
Las acciones principales van abajo a la derecha del expediente; las herramientas (estetoscopio,
cuaderno), abajo a la izquierda.

Los contenedores no son tarjetas idénticas: cada uno es **un objeto del mundo** con su forma.
El expediente es una carpeta con pestaña; las pistas son tickets con esquinas troqueladas; los
paneles de la puerta son placas de acero con un bisel de 1 px (2 px de radio); los logros son
objetos en una vitrina. Los radios cambian según el objeto, no hay uno global.

```text
Ancho ≥ 1100 px                                     Ancho < 900 px (móvil, tableta vertical)
┌──────────────────────────────────────────────┐    ┌─────────────────────────┐
│ barra: ‹ Mapa | golpe | cerradura | alarmas  │    │ ‹ Mapa       ●●○  1.240$│
├──────────────────┬───────────────────────────┤    ├─────────────────────────┤
│                  │ EXPEDIENTE (pestaña)      │    │ puerta en franja: dial  │
│   LA PUERTA      │ enunciado                 │    │ y pines ▮▮▮▯▯▯▯         │
│   (3D, dial,     │ código                    │    ├─────────────────────────┤
│    pines)        │ opciones                  │    │ expediente a lo ancho   │
│                  │                           │    │ código (desplazable)    │
│ [herramientas]   │       [acción principal]  │    │ opciones grandes        │
└──────────────────┴───────────────────────────┘    │ [acción principal]      │
                                                    └─────────────────────────┘
```

Espaciado en múltiplos de 4: 4, 8, 12, 16, 24, 32, 48, 64. Sombras: en noche **no hay sombras
grises**; la profundidad la dan la luz (superficie más clara + filo superior de 1 px). En día, la
sombra del papel se tiñe de `prusia` al 18 %, nunca gris neutro.

### 3.5 Principios

1. **El atraco es el interfaz.** Cada elemento es un objeto del mundo del golpe (expediente,
   ticket, pin, sello) antes que un componente genérico.
2. **Aprender va antes que adornar.** Si un efecto no ayuda a entender o a sentir el progreso,
   se quita.
3. **Fallar es la mitad del juego.** La alarma suena, pero la explicación aparece siempre y es lo
   más visible de la pantalla tras un error.
4. **Movimiento que responde.** Se anima lo que el jugador provoca (girar el dial al elegir una
   opción, levantar un pin al acertar, mover un ticket en el visualizador). Nada se mueve solo
   salvo la lluvia de fondo en el título y el momento audaz.
5. **Legible para quien empieza.** Texto grande, frases cortas, voz activa, sin jerga sin explicar.

### 3.6 El único momento audaz: "La apertura"

Cuando se levanta el último pin de un golpe:

1. El dial 3D gira solo hasta la combinación final (0,6 s).
2. Los pines, uno por cerradura resuelta, encajan en secuencia con un clic metálico cada uno.
3. Los cerrojos se retiran, la puerta pivota y **la luz de sodio del interior se derrama sobre la
   interfaz**: el fondo del expediente se calienta durante un instante (1,2 s).
4. El contador de botín sube hasta la cifra final y aparece "Caja abierta".

Duración total ≈ 2,4 s, se salta con cualquier tecla o clic. Con "Animaciones: reducidas" se
muestra la puerta ya abierta con un fundido de 150 ms y el sonido; con "Ninguna", solo el texto y
la cifra. **Es el único sitio donde el juego se permite el espectáculo**; todo lo demás es sobrio.

### 3.7 Revisión de la propuesta contra los "defaults" genéricos

| Primera idea | Por qué era genérica | Qué se cambió |
|---|---|---|
| Fondo casi negro `#0E0E10` con un solo acento ámbar | Es el default nº 2 (casi negro + un acento) | Fondo `asfalto` azul tinta, que es el color real de una calle de noche bajo sodio; dos acentos con funciones distintas (`sodio` = actuar, `neon` = mercado negro y pistas) |
| Modo día en papel crema de expediente con acento terracota | Es el default nº 1 | Papel de calco gris azulado con tinta de Prusia: el vocabulario del plano de un golpe |
| Menús y niveles como tarjetas iguales con radio 12 px y sombra gris | Default nº 4 (kit SaaS) | Objetos con forma propia (carpeta, ticket, placa de acero, vitrina) y radios según el objeto |
| Etiquetas tipo `NIVEL 05 — OWNERSHIP` en monoespaciada | Default nº 5 | Etiquetas en minúscula normal con Atkinson. La monoespaciada queda reservada al código. Numeración solo en el mapa, porque los golpes **sí** son una secuencia |
| Botones "Empezar →" | Default nº 5 | Botones que dicen lo que hacen, sin flecha: "Empezar el golpe", "Comprobar respuesta", "Verlo paso a paso" |
| Animaciones de entrada en cada panel | Movimiento repartido por todas partes | Un solo momento orquestado (la apertura); el resto, movimiento solo como respuesta |

### 3.8 Cómo se implementa la tematización en Bevy

Un recurso `Tema` guarda la paleta activa. Cada entidad de UI declara **qué token** usa (no un
color fijo) con un componente `Pintado`. Un sistema repinta solo cuando cambia el tema. egui
recibe los mismos tokens convertidos a `egui::Visuals`.

```rust
// crates/rc_juego/src/tema/tokens.rs (esquema)
use bevy::prelude::*;

/// Los nombres de los colores que usa la interfaz. La interfaz nunca
/// dice "naranja": dice "el color de la acción principal".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Fondo, Superficie, Texto, TextoSuave, Accion, Mercado, Exito, Alarma, Info,
}

/// Una paleta completa. Hay dos: NOCHE y DIA.
pub struct Paleta {
    pub fondo: Color,
    pub superficie: Color,
    pub texto: Color,
    pub texto_suave: Color,
    pub accion: Color,
    pub mercado: Color,
    pub exito: Color,
    pub alarma: Color,
    pub info: Color,
}

pub const NOCHE: Paleta = Paleta {
    fondo: Color::srgb_u8(0x17, 0x22, 0x31),       // asfalto
    superficie: Color::srgb_u8(0x26, 0x37, 0x4A),  // acero
    texto: Color::srgb_u8(0xDC, 0xE5, 0xEA),       // niebla
    texto_suave: Color::srgb_u8(0x9F, 0xB0, 0xBE), // humo
    accion: Color::srgb_u8(0xF0, 0xA2, 0x3A),      // sodio
    mercado: Color::srgb_u8(0xF0, 0x7A, 0xB4),     // neón
    exito: Color::srgb_u8(0x57, 0xC2, 0x85),       // abierto
    alarma: Color::srgb_u8(0xFF, 0x7A, 0x7A),      // sirena roja
    info: Color::srgb_u8(0x7D, 0xB2, 0xF8),        // sirena azul
};
// pub const DIA: Paleta = Paleta { ... calco, papel, prusia, grafito, sello ... };

/// Se pone en cada nodo de la interfaz: "pinta mi fondo con este token".
#[derive(Component, Clone, Copy)]
pub enum Pintado {
    Fondo(Token),
    Texto(Token),
    Borde(Token),
}
```

- **Transición día/noche:** Bevy 0.18 añadió interpolación para `Color` y `Val`; el cambio de modo
  hace un fundido de 200 ms (0 ms con animaciones reducidas).
- **Modo automático:** en la web se lee `matchMedia("(prefers-color-scheme: dark)")` con
  `web-sys`; en escritorio, el tema de la ventana que informa `winit`.
- **La escena 3D también cambia:** el sistema de tema cambia la luz ambiental y las luces
  puntuales de la cámara acorazada (sodio y luna de noche; luz fría difusa de día).

---

## 4. Cómo cumple cada requisito

### 4.1 Menús y navegación

**Piezas de Bevy 0.20 que se usan (comprobadas en las notas de versión 0.17–0.20):**

- `bevy_ui` con Flexbox y Grid, `Val::Rem` y `Val::Em` (0.20), degradados de fondo y borde
  (0.17), `UiTransform` para escalar y rotar nodos (0.17), radios elípticos (0.20).
- **Widgets sin estilo** de `bevy_ui_widgets` (activos por defecto en la colección `ui`):
  `Button`, `Slider`, `Checkbox`, `RadioGroup`, `Scrollbar`, pestañas (`TabList`, 0.20),
  `Popover` y `MenuPopup` (0.18). Les ponemos **nuestro** estilo; Feathers (los widgets con estilo
  de Bevy) se descarta porque tiene aspecto de herramienta de editor.
- **Foco y teclado:** `bevy_input_focus` (Tab / Mayús+Tab entre elementos) y
  `AutoDirectionalNavigation` (0.18) para moverse con flechas o mando sin programar los vecinos.
- **Picking** integrado para ratón y táctil.
- **Estados** (`States`, `SubStates`, `DespawnOnExit`) para entrar y salir de pantallas.

**Mapa de navegación:**

| Pantalla | Se llega desde | Contenido | Atajos |
|---|---|---|---|
| Título | Inicio | Continuar, Elegir golpe, Vitrina de logros, Ajustes, Salir (solo escritorio) | Flechas + Intro |
| Mapa de la ciudad | Título | Barrios del temario conectados por calles, progreso de cada golpe, botín | Flechas entre edificios, Intro para abrir |
| Briefing | Mapa | La mini-lección del jefe, con código de ejemplo y un "pruébalo" | Intro: Empezar el golpe |
| Golpe | Briefing | Retos uno tras otro, explicación, visualizador, taller | 1–4 elegir opción, Intro comprobar, `E` estetoscopio |
| Resultado | Golpe | Botín, alarmas, rango, logros nuevos, conceptos a repasar | Intro: Volver al mapa |
| Vitrina de logros | Mapa, Título | Logros conseguidos y ocultos | |
| Ajustes | Cualquier pantalla (tecla `Esc` → menú de pausa) | Pantalla, sonido, editor, dificultad, mis datos | |
| Rayos X | Cualquier pantalla (`F2`) | El código Rust de la pantalla actual | |

`Esc` siempre hace lo mismo: abre el menú de pausa (Seguir, Ajustes, Volver al mapa, Salir).
La barra superior siempre muestra **dónde estás** y un botón "‹ Mapa".

**Pantalla de título (noche):**

```text
┌──────────────────────────────────────────────────────────────────────────┐
│  (escena 2D: calle mojada, farola de sodio, lluvia fina, letrero de neón │
│   de "Mercado" apagado al fondo)                                         │
│                                                                          │
│  REVIENTACAJAS                                ┌───────────────────────┐  │
│  el golpe del siglo                           │ ▸ Continuar el golpe  │  │
│  (Big Shoulders Stencil, 69 px,               │   Muelle del Préstamo │  │
│   alineado a la izquierda)                    │   3 de 7 cerraduras   │  │
│                                               │   Elegir golpe        │  │
│                                               │   Vitrina de logros   │  │
│                                               │   Ajustes             │  │
│                                               │   Salir               │  │
│                                               └───────────────────────┘  │
│                                                                          │
│  Temario completado  ▰▰▰▰▱▱▱▱▱▱▱▱  34 %              Apariencia: Noche   │
└──────────────────────────────────────────────────────────────────────────┘
```

Los elementos del menú son letreros: el seleccionado **enciende su neón** (respuesta a la
acción del jugador, 120 ms). En modo día los letreros están pintados, sin luz.

**Mapa de la ciudad (un barrio por bloque del Rust Book):**

```text
┌ Plano de la ciudad ───────────────────────────────────────── Botín 1.240 $ ┐
│                                                                            │
│  1 Barrio de las      2 Calle de       3 Avenida de      4 Plaza del       │
│    Variables ━━━━━━━━━  los Tipos ━━━━━  las Funciones ━━━ Control         │
│    [x][x][x]            [x][x][x]        [x][x][ ]         [x][ ][ ]       │
│                                                               ┃            │
│  8 Mercado de         7 Fábrica de     6 Muelle del      5 Puerto del      │
│    los Enums ━━━━━━━━━  Structs ━━━━━━━  Préstamo ━━━━━━━  Dueño           │
│    (cerrado)            (cerrado)        (aquí estás)      [x][x][x]       │
│                                                                            │
│ ┌ Muelle del Préstamo ───────────────────────────────────────────────────┐ │
│ │ Referencias, & y &mut, slices. Siete cerraduras y un taller.           │ │
│ │ Cerraduras ▮▮▮▯▯▯▯  3 de 7     Mejor resultado: 1 alarma               │ │
│ │                                   [Leer el briefing]  [Seguir el golpe]│ │
│ └────────────────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────────────┘
```

Los edificios son sprites isométricos renderizados en Blender; las ventanas encendidas de cada
edificio indican sus cerraduras resueltas. Los barrios siguientes al 8 (Aduana de Option/Result,
Almacén de Colecciones, Banco de los Traits, Cámara de los Iteradores...) se descubren al avanzar.

**Pantalla de golpe (reto "¿compila?"):**

```text
┌────────────────────────────────────────────────────────────────────────────┐
│ ‹ Mapa   Muelle del Préstamo   Cerradura 4 de 7   Alarmas ●●○   1.240 $    │
├──────────────────────────────┬─────────────────────────────────────────────┤
│                              │ ┌ Expediente ─┐                             │
│   PUERTA 3D (ViewportNode)   │ ¿Compila este código?                       │
│   dial con A B C D           │ ┌─────────────────────────────────────────┐ │
│                              │ │ 1  fn main() {                          │ │
│   pines  ▮ ▮ ▮ ▯ ▯ ▯ ▯       │ │ 2      let botin = String::from("oro"); │ │
│                              │ │ 3      let otro = botin;                │ │
│                              │ │ 4      println!("{botin}");             │ │
│                              │ │ 5  }                                    │ │
│                              │ └─────────────────────────────────────────┘ │
│                              │  A  Sí, imprime "oro"                       │
│                              │  B  No: botin se movió a otro               │
│                              │  C  No: falta mut en botin                  │
│                              │  D  No: println! no acepta un String        │
│                              │                                             │
│ [Estetoscopio: pista, 40 $]  │                       [Comprobar respuesta] │
│ [Cuaderno]                   │                                             │
└──────────────────────────────┴─────────────────────────────────────────────┘
```

Al elegir una opción el dial 3D gira hasta esa letra (respuesta a la acción). Con teclado: `1`–`4`
o flechas; `Intro` comprueba.

### 4.2 Barras de progreso

No hay una sola barra genérica: cada medida tiene la forma de un objeto del juego.

| Barra | Forma | Dónde | Qué mide |
|---|---|---|---|
| **Barra de pines** | Fila de pines de cerradura; cada pin sube con un clic al resolver una cerradura | Puerta del golpe, ficha del golpe en el mapa | Cerraduras resueltas del golpe |
| Ruta del temario | La calle iluminada del mapa hasta el barrio actual + porcentaje | Mapa, título | Temario completado |
| Ventanas encendidas | 0–3 ventanas por edificio | Mapa | Calidad del golpe (alarmas, pistas usadas) |
| Dominio por concepto | Medidores de "ganzúa" (vacía → afilada) en el *Expediente del ladrón* | Perfil | Aciertos recientes por concepto (move, `&mut`, `match`...) |
| Botín | Contador que rueda (con `bevy_tweening`) | Barra superior | Monedas |
| Carga | Barra HTML/CSS antes del wasm; luego barra de Bevy con `iyes_progress` | Arranque | Bytes descargados y assets cargados |
| Compilación (taller) | Indicador indeterminado con texto: "El cerrajero está probando tu ganzúa..." | Taller | Mientras `rustc` trabaja en segundo plano |

Implementación: la barra de pines es un widget propio (`ui/barra_pines.rs`): un nodo flex con N
hijos; al cambiar `Progreso`, un sistema anima el pin correspondiente con `UiTransform` (sube 6 px
y cambia a `exito`). Cada barra tiene `AccessibilityNode` con rol de barra de progreso y valor
textual ("3 de 7 cerraduras").

### 4.3 Logros

Catálogo en datos (`contenido/logros.ron`), evaluación pura en `rc_nucleo` (se prueba sin Bevy):

```ron
// contenido/logros.ron (extracto)
[
    Logro(id: "primer-golpe", nombre: "Primer golpe",
          descripcion: "Abre tu primera caja.",
          icono: "logros/lingote.png", oculto: false,
          condicion: GolpesCompletados(1)),
    Logro(id: "aprender-del-ruido", nombre: "Aprender del ruido",
          descripcion: "Lee 10 explicaciones después de fallar.",
          icono: "logros/sirena.png", oculto: false,
          condicion: ExplicacionesTrasFallo(10)),
    Logro(id: "manos-limpias", nombre: "Manos limpias",
          descripcion: "Termina un golpe sin que salte ninguna alarma.",
          icono: "logros/guantes.png", oculto: false,
          condicion: GolpeSinAlarmas),
    Logro(id: "a-la-primera", nombre: "A la primera",
          descripcion: "Tu código compila y pasa las pruebas en el primer intento.",
          icono: "logros/ganzua.png", oculto: false,
          condicion: TallerALaPrimera),
    Logro(id: "dueno-legitimo", nombre: "El dueño legítimo",
          descripcion: "Completa el Puerto del Dueño sin usar el estetoscopio.",
          icono: "logros/ticket.png", oculto: true,
          condicion: GolpeSinPistas("puerto-del-dueno")),
    Logro(id: "tres-noches", nombre: "Tres noches seguidas",
          descripcion: "Juega tres días seguidos.",
          icono: "logros/luna.png", oculto: false,
          condicion: RachaDias(3)),
]
```

```rust
// crates/rc_nucleo/src/logros.rs (esquema)
/// Mira un evento del juego y devuelve los logros que se acaban de conseguir.
/// No sabe nada de Bevy: recibe datos y devuelve datos. Por eso se prueba fácil.
pub fn comprobar_logros(
    progreso: &Progreso,
    evento: &EventoJuego,
    catalogo: &[Logro],
) -> Vec<LogroId> { /* ... */ }
```

- Se premia **aprender del error** (leer explicaciones tras fallar), no solo acertar.
- Al conseguir uno: aviso en la esquina superior derecha (3 s, sonido de caja registradora,
  anunciado al lector de pantalla), y el objeto aparece en la **Vitrina de logros**: cada logro es
  un objeto robado (un lingote, unos guantes, un ticket del almacén).
- Logros ocultos con texto "Sigue jugando para descubrirlo", nunca "???".

```text
┌ Vitrina de logros ───────────────────────────────── 9 de 32 conseguidos ┐
│  [lingote]  Primer golpe          Abriste tu primera caja.   12 dic 2026 │
│  [sirena ]  Aprender del ruido    Leíste 10 explicaciones tras fallar.   │
│  [guantes]  Manos limpias         Aún no: termina un golpe sin alarmas.  │
│  [ vitrina vacía ]  Logro oculto  Sigue jugando para descubrirlo.        │
└──────────────────────────────────────────────────────────────────────────┘
```

### 4.4 Ajustes y modo día/noche

Se guardan con el **framework de ajustes de Bevy** (`bevy_settings`, nuevo en 0.19): grupos de
ajustes que son recursos con `Reflect`, se cargan al arrancar y se guardan con un comando; en la
web van a `localStorage`, en escritorio a archivo. Los cambios **se aplican al instante** (no hay
botón "Guardar"), con vista previa en la misma pantalla.

| Sección | Ajuste | Valores | Por defecto |
|---|---|---|---|
| Pantalla | Apariencia | Automática, Noche, Día | Automática |
| | Tamaño del texto | 100 % – 200 % | 100 % |
| | Animaciones | Completas, Reducidas, Ninguna | Completas (Reducidas si el sistema lo pide) |
| | Alto contraste | Sí / No | No |
| | Calidad gráfica | Puerta 3D, Puerta dibujada (2D) | Automática según la GPU |
| Sonido | Volumen general, música, efectos, interfaz | 0–100 | 80 / 60 / 80 / 60 |
| | Subtítulos de sonidos ("[suena la alarma]") | Sí / No | No |
| Editor | Tamaño del código, números de línea, barra de teclas de Rust | | Barra visible |
| Dificultad | Alarmas permitidas por golpe | 2, 3, sin límite ("modo práctica") | 3 |
| | Coste del estetoscopio | Normal, gratis | Normal |
| Mis datos | Exportar partida, Importar partida, Borrar progreso | | Borrar pide confirmación escrita |
| Escritorio | Compilador de Rust | Detectado en `C:\Users\...\.cargo\bin\rustc.exe` (versión) | Botón "Comprobar otra vez" |

```text
┌ Ajustes ────────────────────────────────────────────────────────────────────┐
│ Pantalla     │ Apariencia          ( ) Automática  (•) Noche  ( ) Día        │
│ Sonido       │ Tamaño del texto    ├──────●─────────┤ 125 %                  │
│ Editor       │ Animaciones         ( ) Completas (•) Reducidas ( ) Ninguna   │
│ Dificultad   │ Alto contraste      [ ] Activar                               │
│ Mis datos    │                                                               │
│              │ Vista previa: (mini expediente con un reto de ejemplo)        │
│              │                                                               │
│              │                      [Restablecer esta sección]  [Cerrar]     │
└─────────────────────────────────────────────────────────────────────────────┘
```

```rust
// crates/rc_juego/src/ajustes.rs (esquema; nombres según bevy_settings 0.19+)
#[derive(Resource, Reflect, Default, SettingsGroup)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct AjustesPantalla {
    pub apariencia: Apariencia,      // Automatica, Noche, Dia
    pub escala_texto: f32,           // 1.0 ..= 2.0
    pub animaciones: NivelAnimacion, // Completas, Reducidas, Ninguna
    pub alto_contraste: bool,
}
// app.add_plugins(SettingsPlugin::new("online.joseardiles.revientacajas"));
```

### 4.5 Explicaciones visuales animadas

Esta es la parte donde Bevy saca más ventaja. Se construye un **visualizador de memoria** con
metáforas del atraco, coherentes con las que ya usa `examples/etapa07_struct_caja.rs` ("te DOY la
caja", "te PRESTO la caja para que la MIRES", "puedes TOCARLA").

#### Las metáforas

| Concepto de Rust | Objeto del juego | Cómo se ve y se mueve |
|---|---|---|
| Pila (stack) | **El archivador**: un cajón por cada función en marcha | Llamar a una función abre un cajón encima; `return` o `}` lo cierra. El último en abrirse es el primero en cerrarse |
| Montón (heap) | **El almacén del puerto** | Cajas de tamaño variable en estanterías; se reservan y se liberan |
| Variable dueña de un `String`/`Vec` | **Ticket de consigna** en el cajón (dirección, longitud, capacidad) que apunta a una caja del almacén | Flecha curva del ticket a la caja |
| Mover (`let b = a;`) | El ticket **pasa de mano**; el cajón de `a` queda con un sello "movido" | El ticket vuela de un hueco a otro; el texto del almacén **no se copia** |
| `clone()` | Una carretilla **duplica la caja** en el almacén y se emite un ticket nuevo | La carretilla tarda: se ve que copiar cuesta |
| Tipos `Copy` (`i32`, `bool`) | Notas en papel dentro del cajón | Se fotocopian al instante; cada uno tiene la suya |
| `&T` (préstamo compartido) | **Pase de visita** con cordón | Puede haber muchos a la vez; mientras haya pases, la caja tiene cinta amarilla: nadie la cambia |
| `&mut T` (préstamo exclusivo) | **Llave maestra** | Solo una; mientras está fuera, no se emiten pases y las puertas se ponen rojas |
| `drop` al llegar a `}` | **La trituradora** | El cajón se cierra y su caja del almacén cae en la trituradora |
| Lifetimes | **Turnos de vigilancia**: barras en una línea de tiempo | La barra de un préstamo tiene que acabar antes que la del dueño; si se pasa, suena la alarma (E0597, E0106) |
| Error del compilador | **La alarma** | Luz roja barriendo la escena sobre la línea culpable y el código del error (E0382...) |

#### Pantalla del visualizador

```text
┌ Paso a paso: mover un String ─────────────────────────────────────────────┐
│ Código                 │ Archivador (pila)         Almacén (montón)       │
│   1  fn main() {       │ ┌ cajón: main ─────────┐                         │
│   2    let botin = ... │ │ botin  [sello: movido]│     ┌───────────────┐  │
│ ▶ 3    let otro = botin│ │ otro   [ticket] ──────┼───▶ │ "oro"         │  │
│   4    println!(...)   │ └───────────────────────┘     │ lon 3, cap 3  │  │
│   5  }                 │                               └───────────────┘  │
├────────────────────────┴──────────────────────────────────────────────────┤
│ El ticket pasa a `otro`. El texto no se copia: solo cambia quién manda.   │
│ [Paso anterior]  [Paso siguiente]  [Reproducir]     Paso 3 de 5 ━━━━○──── │
└───────────────────────────────────────────────────────────────────────────┘
```

- La línea activa del código se resalta y la narración cambia con cada paso.
- Se avanza **a mano** por defecto (paso anterior/siguiente, rueda del ratón, flechas). El botón
  "Reproducir" encadena pasos con 1,2 s entre ellos. La barra de la línea de tiempo se puede
  arrastrar para ir a cualquier paso.
- Con animaciones reducidas, cada paso es un cuadro estático con fundido de 150 ms; la narración
  textual es completa, así que nada se pierde.

#### Los guiones: datos, no código

Cada visualización es un **guion en RON** que se reproduce con un intérprete genérico del
visualizador. Escribir una visualización nueva no requiere tocar Rust ni Bevy.

```ron
// contenido/niveles/05_puerto_del_dueno/visualizaciones/mover-string.ron
Guion(
    titulo: "Mover un String",
    codigo: "mover-string.rs",           // se compila en CI para comprobar el error esperado
    resultado_esperado: NoCompila("E0382", linea: 4),
    pasos: [
        Paso(linea: 2, acciones: [
            AbrirCajon(marco: "main"),
            CrearEnAlmacen(id: "c1", texto: "oro", capacidad: 3),
            CrearVariable(nombre: "botin", marco: "main", ticket_de: Some("c1")),
        ], narracion: "`botin` es dueño de un String. El texto vive en el almacén; en el cajón solo está el ticket."),
        Paso(linea: 3, acciones: [
            MoverTicket(de: "botin", a: "otro"),
        ], narracion: "El ticket pasa a `otro`. El texto no se copia: solo cambia quién manda."),
        Paso(linea: 4, acciones: [
            Alarma(codigo: "E0382", sobre: "botin"),
        ], narracion: "Usar `botin` ahora hace saltar la alarma: su ticket ya no está."),
        Paso(linea: 5, acciones: [
            Triturar(id: "c1"), CerrarCajon(marco: "main"),
        ], narracion: "Al llegar a `}`, el dueño (`otro`) suelta la caja y se tritura."),
    ],
)
```

#### Cómo se dibuja y se anima en Bevy

| Elemento | Técnica |
|---|---|
| Cajones, cajas, tickets, carretilla, trituradora | Sprites PNG renderizados en Blender (atlas 1x y 2x) o SVG de Inkscape con `bevy_svg` |
| Flechas ticket → caja | Curvas de Bézier con `bevy_vector_shapes` (grosor y color por token) |
| Textos (nombres de variables, valores) | `Text2d` con Atkinson Hyperlegible Mono |
| Línea de tiempo de lifetimes | Rectángulos y barras con `bevy_vector_shapes` |
| Movimiento | Cada `Accion` se traduce en una o varias interpolaciones con curvas de `bevy_math` (`EaseFunction`), o con `bevy_tweening` |
| Ir hacia atrás | El estado de cada paso se calcula desde cero aplicando las acciones `0..=n` (determinista): retroceder es reconstruir, no deshacer |
| Arrastrar y soltar (minijuegos) | Picking integrado de Bevy con observadores `Pointer<Drag>` |
| Cámara | `Camera2d` propia del visualizador; zoom con la rueda; se incrusta en el expediente con `ViewportNode` |

#### Minijuegos didácticos (jugar, no solo mirar)

| Minijuego | Concepto | Mecánica |
|---|---|---|
| **El reparto de llaves** | `&` y `&mut` | Una línea de tiempo con carriles por variable. Colocas pases de visita y la llave maestra; si se solapan una llave y un pase, salta la alarma y se señala el conflicto (E0502/E0499) |
| **El turno de guardia** | Lifetimes | Estiras o encoges barras de préstamo para que ninguna dure más que su dueño |
| **Carga del furgón** | Pila y montón | Decides qué datos van al cajón (tamaño fijo y conocido) y cuáles al almacén (`String`, `Vec`) |
| **Las puertas del `match`** | `enum` y `match` exhaustivo | Diriges cada variante a una puerta; si queda alguna sin puerta, el compilador (el vigilante) no te deja pasar |

Cada minijuego cuenta como una cerradura del golpe y comparte el mismo motor de guiones.

### 4.6 Editor de código con resaltado de Rust dentro del juego

#### Opciones estudiadas

| Opción | Escritorio | Web | Resaltado | Accesibilidad | Teclado español (AltGr, tildes) | Veredicto |
|---|---|---|---|---|---|---|
| **A. `egui_code_editor` 0.4.2** en `bevy_egui` | Sí | Sí | `Syntax::rust()` propio, temas, números de línea, autocompletado básico | AccessKit en escritorio; nada en la web | A probar (Fase 0) | **Para el prototipo** |
| **B. Widget propio** sobre `egui::TextEdit` + *layouter* con nuestro lexer | Sí | Sí | El lexer real de rustc (`ra-ap-rustc_lexer`); subrayado ondulado de errores con posiciones de `rustc` | Igual que A | Igual que A | **Para la versión final** (≈ 500 líneas, código que controlamos) |
| C. `EditableText` de Bevy (0.19+) | Sí | Sí | Habría que construirlo; sin deshacer/rehacer todavía | AccessKit en escritorio | Soporte de IME declarado | Inmaduro para un editor; sí sirve para campos cortos (nombre del ladrón) |
| D. **CodeMirror 6** en un `<div>` sobre el canvas (solo web) | No | Sí | Excelente (`@codemirror/lang-rust`) | Excelente (es DOM real) | Excelente | **Plan B para la web** si A/B fallan en la Fase 0. Mete JavaScript y dos caminos de código |
| E. Monaco | No | Sí | Excelente | Buena | Buena | Descartado: pesado y pensado para pantallas grandes |

**Recomendación:** A en la Fase 0 para validar; B como objetivo, porque reutiliza el mismo
resaltado que el visualizador y las explicaciones (un solo `rc_nucleo::resaltado`) y permite
pintar los errores de `rustc` exactamente en su sitio. D se mantiene preparado detrás de un trait
por si la web lo necesita:

```rust
// crates/rc_juego/src/editor/mod.rs (esquema)
/// Cualquier editor que sepa mostrar y devolver código.
/// Hoy lo implementa el editor de egui; mañana, en la web, podría hacerlo CodeMirror.
pub trait EditorDeCodigo {
    fn texto(&self) -> &str;
    fn poner_texto(&mut self, codigo: &str);
    fn marcar_errores(&mut self, errores: &[ErrorEnLinea]);
    fn solo_lectura(&mut self, si: bool);
}
```

#### Detalles que importan a un principiante hispanohablante

- **Teclado español:** en el teclado de España `{`, `}`, `[`, `]`, `|`, `#`, `\` y `~` se
  escriben con **AltGr**, y las tildes con **teclas muertas** (´ + a = á). En Windows, winit
  puede notificar AltGr como Ctrl+Alt y algunos widgets lo toman por un atajo. **Riesgo real que
  se prueba el primer día de la Fase 0** en escritorio y en web, con teclado de España y de
  Latinoamérica.
- **Barra de teclas de Rust** bajo el editor: botones para `{ }`, `[ ]`, `( )`, `&`, `&mut`,
  `|`, `;`, `::`, `->`, `=>`, `'`, `"`, `!`. Ayuda a quien no sabe dónde están esas teclas, y en
  móvil sustituye en parte al teclado virtual.
- **Errores en el sitio:** el código de error de `rustc` (E0382...) aparece subrayado en la línea
  correcta, con la explicación en español y un botón "Ver mensaje original de rustc" (hay que
  aprender a leer los errores reales, que están en inglés).
- **Fuente:** Atkinson Hyperlegible Mono cargada también en egui, con el tamaño del ajuste.
- **Colores del resaltado** salen de los tokens del tema (palabras clave en `sodio`, tipos en
  `sirena_azul`, cadenas en `abierto`, comentarios en `humo`), y se comprueba contraste AA.

### 4.7 Retos de opción múltiple, rellenar huecos y predecir la salida

Toda la lógica vive en `rc_nucleo` (Rust puro, sin Bevy):

```rust
// crates/rc_nucleo/src/reto.rs (esquema)
pub enum TipoReto {
    /// ¿Qué imprime este código?
    QueImprime { codigo: String, opciones: Vec<String>, correcta: usize },
    /// ¿Compila? Y si no, ¿por qué?
    Compila {
        codigo: String,
        compila: bool,
        codigo_error: Option<String>,      // "E0382"
        motivos: Vec<String>,
        motivo_correcto: usize,
    },
    /// Rellena los huecos marcados en la plantilla.
    RellenaHueco { plantilla: String, huecos: Vec<Hueco> },
    /// Elige el arreglo correcto para este error del compilador.
    ArreglaError { codigo: String, diagnostico: String, parches: Vec<Parche>, correcto: usize },
    /// Elige el tipo correcto (u8, i32, String, &str, Option<u32>...).
    EligeTipo { codigo: String, opciones: Vec<String>, correcta: usize },
    /// Ordena las líneas para que el programa funcione.
    Ordena { lineas: Vec<String>, orden_correcto: Vec<usize> },
    /// Escribe código de verdad (solo escritorio en el MVP).
    Taller { enunciado: String, plantilla: String, pruebas: String },
    /// Minijuego del visualizador (reparto de llaves, turnos...).
    Minijuego { guion: String },
}

pub enum Veredicto {
    Correcto,
    Incorrecto { explicacion: String, pista_siguiente: Option<String> },
}
```

- **Opción múltiple / elige tipo / ¿compila?:** comparación directa del índice elegido.
- **Rellenar huecos:** la respuesta se normaliza con el lexer de rustc (se ignoran espacios y
  saltos de línea) y se compara con una **lista de respuestas válidas** (`&mut botin`,
  `&mut  botin`...). En la web se puede añadir una comprobación de sintaxis con `syn` (compila a
  wasm) para dar un mensaje útil ("falta cerrar un paréntesis") antes de comparar.
- **Ordenar líneas:** comparación del orden, aceptando órdenes alternativos válidos listados.
- **Fallar enseña:** al fallar salta la alarma (sonido, luz roja, contador), pero el panel
  "Lo que pasó" aparece **siempre** con: qué elegiste, por qué no funciona, cómo se arregla, y
  "Verlo paso a paso" si el reto tiene guion. El reto fallado entra en el **cuaderno** (repaso
  espaciado con cajas de Leitner para el modo "Repaso nocturno").
- **El estetoscopio** ya no revela dígitos: da pistas conceptuales en tres niveles (recordatorio
  del concepto → señala la línea → casi la respuesta), cada nivel más caro.

```text
┌ Saltó la alarma ──────────────────────────────────────────────────────────┐
│ Elegiste A. Este código no compila: error E0382, "uso de un valor movido". │
│                                                                            │
│ Lo que pasó: en la línea 3, `let otro = botin;` le da el ticket a `otro`.  │
│ Desde ese momento `botin` ya no tiene nada, y la línea 4 intenta usarlo.   │
│                                                                            │
│ Cómo arreglarlo: presta en vez de dar (`let otro = &botin;`) o haz una     │
│ copia (`let otro = botin.clone();`).                                       │
│                                                                            │
│ [Verlo paso a paso]   [Ver mensaje original de rustc]   [Siguiente cerradura]
└────────────────────────────────────────────────────────────────────────────┘
```

**Garantía de calidad del contenido (clave):** `cargo xtask validar-contenido` recorre todos los
retos y guiones y **compila cada fragmento con el `rustc` real** en CI:

| Tipo | Qué comprueba |
|---|---|
| `QueImprime` | Compila, ejecuta y compara la salida con la opción marcada como correcta |
| `Compila { compila: false }` | Falla con **exactamente** el código de error indicado |
| `Compila { compila: true }` | Compila sin errores |
| `RellenaHueco` | Cada respuesta válida, insertada en la plantilla, compila |
| `ArreglaError` | El parche correcto compila; los incorrectos no (o hacen otra cosa) |
| Guiones | El `.rs` del guion produce el resultado esperado |

Así nunca se publica un reto con la respuesta equivocada, y si una versión nueva de Rust cambia
algo (por ejemplo, la edición 2027), CI lo avisa.

### 4.8 Retos de "escribir código real"

#### Escritorio: `rustc` local en un sandbox

El jugador de escritorio necesita Rust instalado. Eso **no es un obstáculo, es la lección 0**:
el golpe 0 ("El equipo") enseña a instalar `rustup`, y el juego detecta `rustc --version` y
muestra en Ajustes la ruta y la versión encontradas. No se empaqueta un compilador con el juego.

```mermaid
sequenceDiagram
    participant J as Jugador
    participant T as Taller (Bevy)
    participant S as rc_sandbox (hilo aparte)
    participant R as rustc
    participant P as programa.exe
    J->>T: Compilar y probar
    T->>S: código + pruebas (AsyncComputeTaskPool)
    S->>S: 1. filtro con syn (unsafe, fs, net, process, include_bytes!...)
    S->>S: 2. carpeta temporal + main.rs con arnés de pruebas
    S->>R: 3. rustc --edition 2024 --error-format=json (Job Object, 20 s, 1 GB)
    R-->>S: diagnósticos JSON o programa.exe
    S->>P: 4. ejecutar (Job Object: 256 MB, 1 proceso, 5 s)
    P-->>S: líneas RC_OK / RC_FALLO
    S-->>T: Veredicto + errores con línea y columna
    T-->>J: pines, explicación en español, errores subrayados
```

| Capa de seguridad | Cómo | Qué evita |
|---|---|---|
| Filtro previo con `syn` | Rechaza `unsafe`, `extern`, `#[link]`, `std::process`, `std::net`, `std::fs` (salvo en el golpe de archivos), `include_str!`/`include_bytes!`/`env!` | Leer archivos del disco al compilar, lanzar procesos, red |
| Carpeta temporal | `tempfile`; se borra al terminar | Ensuciar el disco del jugador |
| `rustc` directo, sin Cargo | Sin dependencias ni `build.rs` | Descargas y scripts de compilación |
| Job Object de Windows (`win32job`) | Memoria máxima, un solo proceso activo, matar al cerrar | Bombas de memoria y de procesos |
| Tiempo máximo (`wait-timeout`) | 20 s compilar, 5 s ejecutar | Bucles infinitos |
| Salida truncada | 64 KB | Llenar la pantalla o la memoria con `println!` en bucle |
| Arnés propio | Se genera un `main` que llama a cada prueba con `catch_unwind` y escribe `RC_OK nombre` o `RC_FALLO nombre: mensaje` | No depender del formato de salida de libtest |

**Modelo de amenaza honesto:** el código lo escribe el propio jugador en su propio ordenador; es
equivalente a hacer `cargo run`. El sandbox protege sobre todo de **accidentes** (bucles
infinitos, memoria). Si algún día hay niveles de la comunidad, el riesgo cambia: en la v1 solo se
juega con contenido oficial incluido en el binario. Bloquear la red de verdad en Windows exigiría
AppContainer o reglas de firewall (fase posterior).

#### Web: análisis de opciones

| Opción | Seguridad para el usuario | Coste y mantenimiento | Términos de uso | Experiencia | Veredicto |
|---|---|---|---|---|---|
| **1. No compilar en la web** | Riesgo cero | Cero | N/A | El taller se muestra como "Taller de escritorio"; en la web se ofrece la misma tarea en formato de huecos o de ordenar líneas, más comprobación de sintaxis con `syn` | **MVP** |
| **2. Rust Playground oficial vía Worker de Cloudflare** | Nuestro servidor no compila nada; compila la infraestructura del Playground (contenedores Docker **sin red**, memoria y tiempo limitados, según su README) | Bajo (Worker en el plan gratuito) | **No hay política pública de uso de la API**. Hay precedente (el Rust Book y mdBook envían código a `play.rust-lang.org`), pero un juego con muchos jugadores es otra carga. **Pedir permiso al equipo de infraestructura de Rust antes de activarlo** | Buena: compila de verdad, con el `rustc` estable | **Fase 3, condicionada al permiso** |
| 3. Playground propio en la VM de Oracle | Expone un servidor que compila código de desconocidos: justo lo que el usuario no quiere | Alto (Docker, parches, vigilancia) | Propios | 1 GB de RAM es insuficiente para compilar en paralelo | **Descartada** |
| 4. `rustc` compilado a WebAssembly en el navegador del jugador | Riesgo cero de servidor | Muy alto | Licencias de Rust (MIT/Apache) | Proyectos de 2026 lo logran (`rustc.wasm` de unos 80 MB, compilaciones nocturnas parcheadas, exigen cabeceras COOP/COEP y archivos > 25 MiB) | **Experimento a vigilar**, no para el MVP |

**Diseño del proxy (opción 2), si se aprueba:**

- Endpoint propio `POST /api/ejecutar` en un Worker (mismo dominio: sin problemas de CORS).
- Límite de tamaño del código (8.000 caracteres), solo canal estable, edición 2024, modo debug.
- **Rate limiting** con el binding de Workers (`limit` por periodo de 10 o 60 s, clave = id
  anónimo del jugador guardado en `localStorage`) + tope diario con un contador en KV.
- **Caché por hash SHA-256 del código:** en ejercicios, muchas soluciones son idénticas; se
  responde sin molestar al Playground.
- Cortacircuitos: si el Playground devuelve 429 o 5xx, se desactiva 10 minutos y el juego
  muestra "El compilador en línea está ocupado. Tu respuesta se ha guardado; pruébala más tarde o
  en la versión de escritorio".
- `User-Agent` que identifica el proyecto y un enlace de contacto (el repositorio).
- Aviso de privacidad claro antes del primer envío: "Para comprobarlo, tu código se envía al Rust
  Playground oficial".

```js
// web/worker/ejecutar.js (esquema, ≈ 80 líneas en total)
export default {
  async fetch(peticion, env) {
    const url = new URL(peticion.url);
    if (url.pathname !== "/api/ejecutar" || peticion.method !== "POST") {
      return env.ASSETS.fetch(peticion); // el resto son archivos estáticos del juego
    }
    const { codigo, jugador } = await peticion.json();
    if (typeof codigo !== "string" || codigo.length > 8000) {
      return json({ error: "El código es demasiado largo: el máximo son 8000 caracteres." }, 413);
    }
    const { success } = await env.LIMITE.limit({ key: String(jugador ?? "anonimo") });
    if (!success) {
      return json({ error: "Has enviado muchas pruebas seguidas. Espera un minuto y vuelve a probar." }, 429);
    }
    // ... buscar en caché por SHA-256, si no: fetch a https://play.rust-lang.org/execute
    //     con { channel: "stable", mode: "debug", edition: "2024", crateType: "bin",
    //           tests: false, backtrace: false, code } (formato observado en clientes
    //     de terceros; no es una API documentada)
  },
};
```

### 4.9 Guardado de progreso

| Qué | Dónde (web) | Dónde (escritorio) | Herramienta |
|---|---|---|---|
| Ajustes | `localStorage` | Archivo de ajustes de la app | `bevy_settings` (integrado) |
| Progreso (niveles, retos, cuaderno, logros, botín, estadísticas) | `localStorage` (JSON) | `bevy_pkv` con `redb` en la carpeta de datos de la app | `bevy_pkv` 0.17 |
| Código escrito en el taller | `localStorage` | Archivo por reto en `%APPDATA%\Revientacajas\taller\` | Propio |

```rust
// crates/rc_nucleo/src/progreso.rs (esquema)
#[derive(Serialize, Deserialize)]
pub struct Progreso {
    /// Sube cada vez que cambia el formato. Al cargar, se migra paso a paso.
    pub version: u32,
    pub golpes: BTreeMap<GolpeId, EstadoGolpe>,
    pub retos: BTreeMap<RetoId, HistorialReto>, // intentos, aciertos, caja de Leitner
    pub logros: BTreeSet<LogroId>,
    pub botin: u32,
    pub racha: Racha,
}
```

- Se guarda **después de cada cerradura**, no solo al salir (en la web la pestaña se puede
  cerrar en cualquier momento).
- **Exportar e importar partida:** un código de texto (JSON → comprimido → base64url) para copiar
  y pegar, o un archivo `.revientacajas`. Sirve para pasar de la web al escritorio y como copia de
  seguridad (el navegador puede borrar `localStorage` si se limpian los datos del sitio).
- Sin cuentas ni servidores en la v1: cero datos personales fuera del equipo del jugador.

### 4.10 Audio

- **Motor:** el audio integrado de Bevy (incluido en la colección `2d`), OGG Vorbis. Categorías
  propias (música, efectos, interfaz, ambiente) con un componente `Categoria` y volúmenes
  multiplicados por los del ajuste. Si hiciera falta mezcla avanzada (por ejemplo, música
  "amortiguada" con filtro paso bajo cuando salta la alarma), se migra a `bevy_seedling` 0.9.
- **Paleta sonora:** lluvia y ciudad de fondo en el título; clics del dial y de los pines; cerrojos
  y bisagra de la apertura; alarma corta (no estridente, se puede bajar aparte); caja registradora
  para logros; jazz noir en bucles cortos y discretos.
- **Origen:** bibliotecas CC0 (o grabación propia); cada archivo con su licencia anotada en
  `assets/sonido/LICENCIAS.md`.
- **Web:** los navegadores no dejan sonar audio hasta el primer gesto del usuario; el botón
  "Entrar" de la pantalla de carga HTML resuelve eso de forma natural. **(Comprobar en la Fase 0
  que Bevy reanuda el contexto de audio tras ese gesto.)**
- **Subtítulos de sonidos** opcionales para jugar sin audio o con discapacidad auditiva.

### 4.11 Assets 2D y 3D

**3D (una sola escena, con intención):** la puerta de la cámara acorazada.

- Modelada en Blender 5.2: puerta, dial, cerrojos, bisagra, marco. Objetivo < 15.000 triángulos,
  texturas de 1024 px horneadas (iluminación base y oclusión ambiental). Animaciones del dial,
  cerrojos y puerta como acciones de Blender exportadas en el glTF.
- Exportación con un script (`herramientas/blender/exportar_puerta.py`, ejecutado con
  `blender -b arte/puerta.blend -P ...`) a `assets/modelos/camara.glb`.
- En Bevy: `SceneRoot` cargado desde el `.glb`, una `Camera3d` propia que se pinta en un nodo de
  la UI con `ViewportNode` (0.17). Luces de sodio/luna o de día según el tema.
- **Plan de respaldo:** si la GPU es débil o WebGL2 va mal, la misma puerta se usa como
  **secuencia de sprites prerenderizada** desde Blender (ajuste "Puerta dibujada (2D)").

**2D:**

| Asset | Herramienta | Formato final |
|---|---|---|
| Edificios del mapa, cajones, cajas, carretilla, trituradora, objetos de la vitrina | Blender (render isométrico con la misma luz) | Atlas PNG 1x y 2x |
| Iconos de interfaz | Inkscape | SVG (con `bevy_svg`) o PNG a 1x/2x |
| Fondo de la calle del título | Blender + retoque | PNG en capas para un ligero paralaje |
| Fuentes | Google Fonts (OFL) | TTF variables con `OFL.txt` |

El script `herramientas/blender/render_sprites.py` renderiza todos los sprites con la misma cámara
ortográfica, la misma luz y fondo transparente, para que el estilo sea coherente aunque se añadan
objetos meses después. Los `.blend` y `.svg` originales van en `arte/` con Git LFS; en el
repositorio normal solo van los resultados.

### 4.12 Idioma: todo en español

- **Interfaz:** `bevy_fluent` 0.16 con archivos `assets/i18n/es-ES/*.ftl`. Fluent resuelve los
  plurales ("1 intento", "3 intentos") y deja la puerta abierta a otras lenguas.
- **Contenido:** los retos, briefings y explicaciones se escriben directamente en español en
  `contenido/`. Los identificadores del código de los retos van en español, como en el juego
  actual (`botin`, `caja`, `intentos`), y las palabras clave de Rust en inglés, claro.
- **Errores del compilador:** `rustc` habla inglés. `rc_nucleo::diagnosticos` traduce los códigos
  más comunes (E0382, E0499, E0502, E0505, E0506, E0384, E0308, E0425, E0599, E0106, E0597...)
  con la metáfora del juego, y siempre deja ver el mensaje original.
- **Fuentes con todos los signos:** ¿ ¡ ñ á é í ó ú ü Ñ, comillas « ». Una prueba automática
  comprueba que todos los caracteres usados en `contenido/` y `.ftl` existen en las fuentes.
- **Formato regional:** números con separador de miles con punto (1.240 $) y fechas "12 dic 2026".

### 4.13 Accesibilidad

| Necesidad | Escritorio | Web | Cómo |
|---|---|---|---|
| Solo teclado | Sí | Sí | `bevy_input_focus` (Tab), `AutoDirectionalNavigation` (flechas), atajos documentados, `Esc` coherente |
| Foco visible | Sí | Sí | `Outline` de 3 px en `sodio` con 2 px de separación; solo se oculta si se navega con ratón (`InputFocusVisible`) |
| **Lector de pantalla** | **Parcial-bueno** | **Malo** | Escritorio: `bevy_a11y` → AccessKit → UI Automation de Windows (NVDA, Narrador); `bevy_egui` tiene soporte AccessKit. Web: **AccessKit no tiene adaptador web oficial (diciembre de 2026)**: el canvas es una caja negra |
| Movimiento reducido | Sí | Sí | Ajuste de 3 niveles; por defecto se lee `prefers-reduced-motion` (web) o la opción "Mostrar animaciones" de Windows |
| Tamaño del texto | Sí | Sí | 100–200 % con `Val::Rem` en `bevy_ui` y `zoom_factor` en egui |
| Contraste | Sí | Sí | Tokens AA verificados (apartado 3.2) + modo alto contraste |
| Daltonismo | Sí | Sí | Formas + texto en todas las señales (pines, alarmas, aciertos) |
| Sin prisas | Sí | Sí | Ningún reto tiene temporizador; dificultad ajustable; "modo práctica" sin alarmas |
| Audio | Sí | Sí | Subtítulos de sonidos; nada importante depende solo del sonido |

**Mitigación para la web (lectores de pantalla):** una **capa espejo** en el DOM, mínima pero
útil, generada desde los mismos datos:

- Una región `aria-live="polite"` donde se anuncian el enunciado del reto, el resultado ("Correcto,
  pin 4 de 7") y las explicaciones.
- En el golpe, las opciones se reflejan como `<button>` reales invisibles a la vista, que llaman a
  Bevy con `wasm-bindgen`. Así un usuario de lector de pantalla puede jugar los retos de opción
  múltiple.
- Se estudia `accesskit_web` (proyecto de terceros que refleja el árbol AccessKit en el DOM) en la
  Fase 0; si está maduro, sustituye a la capa manual. **(Sin verificar su madurez.)**

Esto **no iguala** a una interfaz web nativa: el mapa, los minijuegos y el editor seguirán siendo
poco accesibles con lector de pantalla en la web. La recomendación honesta para esas personas es
la versión de escritorio, o el "modo clásico" de terminal, que funciona con lectores de pantalla.

### 4.14 Rendimiento y tamaño del bundle WASM

**Datos públicos de referencia (no son medidas de este proyecto):**

| Fuente | Configuración | Tamaño |
|---|---|---|
| Artículo sobre Bevy 0.17.3 | Por defecto | 76,4 MB sin comprimir |
| Mismo artículo | `opt-level="z"`, LTO, `codegen-units=1`, `panic="abort"`, `strip` | 23,2 MB |
| Mismo artículo | + solo las features necesarias | 11,7 MB |
| Proyecto 3D con Bevy (septiembre 2026) | Features recortadas + `wasm-opt -Oz` + brotli | 31,5 MB crudo → **7,1 MB brotli** |

**Estimación para Revientacajas (a medir en la Fase 0):** 15–28 MB tras `wasm-opt`, **5–9 MB con
brotli**, más 1–3 MB de assets iniciales (fuentes, interfaz, puerta). Los assets de cada barrio se
cargan al entrar en él.

| Medida | Detalle |
|---|---|
| Presupuesto en CI | `cargo xtask presupuesto-web` falla si el `.wasm` comprimido supera 9 MB |
| Features mínimas | `default-features = false` + colecciones `2d`/`ui` + solo lo necesario de 3D (pbr, gltf) |
| Perfil `web-release` | `opt-level="z"` (medir también `"s"`), LTO completo, `panic="abort"`, `codegen-units=1` |
| `wasm-opt -Oz` | Lo ejecuta `trunk` en publicación |
| Compresión | Brotli nivel 11 precomprimido en el build (Cloudflare comprime al vuelo con un nivel menor) |
| Carga perceptible | Pantalla de carga HTML/CSS (< 20 KB) que aparece al instante con barra real de bytes descargados |
| Fuentes | Subconjunto de glifos latinos con `pyftsubset` (Python ya instalado) |
| Render bajo demanda | `WinitSettings::desktop_app()` (repinta solo cuando hay eventos) en menús y expediente; modo continuo solo durante animaciones. Ahorra batería en portátiles |
| Sombras y postproceso | Desactivados en WebGL2; la puerta lleva luz horneada |
| Objetivo | 60 FPS en un portátil con gráfica integrada de 2020; 30 FPS estables en un móvil de gama media |

**Límite de Cloudflare a tener en cuenta:** Pages y los assets estáticos de Workers no aceptan
archivos de más de **25 MiB**. Si el `.wasm` crudo lo supera, se sirve **solo la versión
`.wasm.br`** desde el Worker con `Content-Encoding: br` y `Content-Type: application/wasm`
(técnica documentada por varios proyectos en 2026), o se aloja en R2.

**WebGL2 o WebGPU:** en Bevy 0.20 el backend web se elige al compilar y no hay *fallback* en un
mismo binario. Se publica con **WebGL2** (máximo alcance). Si en el futuro se quiere WebGPU, se
publican dos builds y el HTML elige según `navigator.gpu`. Los mantenedores de Bevy hablan de
retirar WebGL2 "en 1–3 versiones": es un riesgo a vigilar (apartado 7).

### 4.15 Móvil y responsive

- **La maquetación se adapta** con Flexbox/Grid de `bevy_ui` y un recurso `Formato`
  (`Compacto` < 900 px, `Medio`, `Ancho` ≥ 1100 px) que recalcula la disposición al cambiar el
  tamaño de la ventana (wireframe del apartado 3.4).
- **Táctil:** el picking de Bevy trata los toques como punteros; los objetivos táctiles miden al
  menos 44 × 44 px.
- **Teclado virtual en la web:** `bevy_egui` lo abre con un campo oculto, pero su propia
  documentación lo describe como "todavía áspero". Por eso en móvil **el taller se ofrece en
  formato de fichas** (tocas fragmentos de código para insertarlos) y la barra de teclas de Rust.
- **Qué funciona bien en móvil:** retos de opción múltiple, huecos con fichas, briefings,
  visualizador (se avanza con toques) y minijuegos de arrastrar.
- **Qué no:** escribir programas largos. Es razonable: tampoco es cómodo en un IDE móvil.
- Apps nativas Android/iOS: Bevy las soporta, pero **no están en el plan**.

### 4.16 Extra pedagógico: el modo "Rayos X"

En el juego de terminal, la etapa 10 ya tenía "rayos X". Aquí se convierte en una función del
juego: `F2` (o el botón "Ver cómo está hecho") abre un panel con **el código Rust real que dibuja
la pantalla actual**, resaltado con el mismo editor en modo solo lectura y con enlace al archivo en
GitHub. En el mapa, cada barrio indica qué partes del propio juego usan lo que se aprende allí
("Este golpe usa `match`: mira `rc_nucleo/src/evaluar.rs`"). `xtask` copia los fuentes a
`assets/codigo_fuente/` y se cargan bajo demanda (no engordan el `.wasm`).

Esto **solo es posible porque todo es Rust**. Es el argumento pedagógico más fuerte de esta
propuesta.

---

## 5. Despliegue y CI

### 5.1 Web estática

```mermaid
flowchart LR
    A[GitHub: push o tag] --> B[GitHub Actions]
    B --> C["trunk build --release (perfil web-release)"]
    C --> D["xtask: presupuesto, brotli 11, cabeceras"]
    D --> E["Cloudflare (Pages o Workers con assets)"]
    E --> F["revientacajas.joseardiles.online"]
    G["VM Oracle (ttyd)"] --> H["revientacajas-terminal.joseardiles.online (modo clásico)"]
```

- **Dónde:** Cloudflare (gratis, CDN global, el dominio ya está allí). La VM de Oracle no hace
  falta para la versión Bevy (son archivos estáticos). Se queda sirviendo la **versión de terminal
  clásica** (ttyd), útil además para accesibilidad.
- **Subdominio del modo clásico:** `revientacajas-terminal.joseardiles.online` y no
  `terminal.revientacajas.joseardiles.online`, porque el certificado universal de Cloudflare cubre
  un solo nivel de subdominio.
- **Pages o Workers:** si el `.wasm` crudo cabe en 25 MiB, Cloudflare Pages basta. Si no, o si se
  activa el proxy del Playground, se usa un Worker con assets estáticos (un solo despliegue para
  archivos y API).
- **Cabeceras** (`web/_headers`): `Content-Type: application/wasm`, caché larga e inmutable para
  archivos con hash, caché corta para `index.html`, y `Content-Security-Policy` estricta
  (`script-src 'self' 'wasm-unsafe-eval'`).
- El despliegue lo dispara el usuario (un tag `web-v*` o "Run workflow" a mano), nunca un push
  normal.

### 5.2 Escritorio (Windows)

| Paso | Detalle |
|---|---|
| Build | `cargo build --release -p rc_juego` en `windows-latest` |
| Assets | Embebidos con `bevy_embedded_assets`: un único `.exe` |
| Instalador | `cargo-packager` 0.11.8 → instalador NSIS (`Revientacajas-Setup-x.y.z.exe`) con acceso directo en el menú Inicio y desinstalador; alternativa portable en `.zip` |
| Firma de código | Sin firmar, Windows SmartScreen avisará ("editor desconocido"). Opciones de pago (certificado o firma en la nube de Microsoft) se valoran más adelante. Se documenta en la página de descarga |
| Distribución | GitHub Releases, enlazado desde la web ("Descargar para Windows: necesario para el taller") |
| Rust del jugador | El juego no lo incluye; el golpe 0 guía la instalación de `rustup` |

### 5.3 CI en GitHub Actions (esquema)

```yaml
# .github/workflows/ci.yml (esquema; fijar las acciones a su versión mayor vigente)
name: ci
on: [push, pull_request]
jobs:
  nucleo:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { components: "clippy, rustfmt" }
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy -p rc_nucleo -p rc_sandbox -- -D warnings
      - run: cargo test -p rc_nucleo
      - run: cargo test            # el juego de terminal de siempre
      - run: cargo xtask validar-contenido   # compila cada reto con rustc real

  juego:
    runs-on: ubuntu-latest
    needs: nucleo
    steps:
      - uses: actions/checkout@v4
      - run: sudo apt-get update && sudo apt-get install -y libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo test -p rc_juego   # pruebas de sistemas con App sin ventana

  web:
    runs-on: ubuntu-latest
    needs: nucleo
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: wasm32-unknown-unknown }
      - uses: Swatinem/rust-cache@v2
      - uses: taiki-e/install-action@v2
        with: { tool: trunk }
      - run: trunk build --release web/index.html
      - run: cargo xtask presupuesto-web     # falla si el .wasm.br supera 9 MB
      - uses: actions/upload-artifact@v4
        with: { name: web, path: web/dist }

  escritorio:
    runs-on: windows-latest
    needs: nucleo
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo install cargo-packager --locked
      - run: cargo packager --release -p rc_juego --formats nsis
      - uses: actions/upload-artifact@v4
        with: { name: instalador-windows, path: target/release/packager }
```

Un segundo workflow (`publicar.yml`), solo con `workflow_dispatch` o tags, sube a Cloudflare con
`cloudflare/wrangler-action` (secreto `CLOUDFLARE_API_TOKEN`) y crea la Release de GitHub.

---

## 6. Experiencia de desarrollo

### 6.1 Tiempos de compilación (estimaciones, se miden en la Fase 0)

| Situación | Estimación | Cómo se reduce |
|---|---|---|
| Primera compilación de Bevy en escritorio | 3–8 min (según CPU) | Una vez; después la caché de `target/` |
| Cambio pequeño en `rc_juego` (escritorio, `--features dev`) | 2–10 s | `dynamic_linking`, `rust-lld`, `opt-level` del apartado 2.3 |
| Cambio en `rc_nucleo` + `cargo test -p rc_nucleo` | < 5 s | No depende de Bevy |
| Cambio en contenido (RON, Markdown, imágenes, sonido) | **0 s de compilación** | Recarga en caliente de assets (`file_watcher`) |
| Build web de desarrollo (`trunk serve`) | 20–60 s por cambio | Trabajar en escritorio y probar en web de vez en cuando |
| Build web de publicación (con `wasm-opt`) | 5–15 min | Solo en CI |
| Espacio en disco | `target/` de 5–15 GB | El usuario tiene 49 GB libres; `cargo clean` de vez en cuando |

### 6.2 Recarga en caliente

- **Contenido y assets:** cambiar un reto, un briefing, un guion de visualización, una textura o
  un sonido se ve **en el juego abierto** sin recompilar. Es la forma principal de iterar.
- **Código (hot patching):** desde Bevy 0.17, con la feature `hotpatching` y `dx serve
  --hot-patch`, se pueden cambiar sistemas con el juego en marcha. Limitaciones documentadas: solo
  el crate binario, **no en wasm**, no cambia parámetros de sistemas ni añade sistemas, y en
  **Windows** hay informes de que choca con `dynamic_linking` y falla con algunos enlazadores. Se
  trata como un extra, no como base del flujo de trabajo.
- **Ajustes de diseño:** los tokens de color y tamaños se pueden leer de un `tema.ron` en
  desarrollo para ajustar la paleta con el juego abierto.

### 6.3 Depuración

- `bevy-inspector-egui` 0.38: ver y editar entidades y recursos en vivo.
- Superposición de diagnósticos integrada (0.19): FPS, tiempos de fotograma.
- Registros con `tracing` (`info!`, `warn!`), que en la web salen en la consola del navegador.
- VS Code + rust-analyzer + CodeLLDB para depurar con puntos de ruptura en escritorio.
- Desde 0.20, los *panics* en sistemas van al manejador de errores: un fallo no tumba el juego
  entero y se puede mostrar un mensaje amable.
- Reordenación aleatoria de sistemas (0.20) para destapar errores de orden en pruebas.

### 6.4 Pruebas

| Capa | Tipo | Ejemplo |
|---|---|---|
| `rc_nucleo` | Unitarias, rápidas | `evaluar` con cada tipo de reto; migración de `Progreso` v1 → v2; logros |
| Contenido | Validación con `rustc` real | `xtask validar-contenido` (apartado 4.7) |
| `rc_sandbox` | Integración | Un bucle infinito se corta a los 5 s; `std::fs` se rechaza |
| `rc_juego` | Sistemas en un `App` sin ventana | "Al acertar el último reto, el estado pasa a `Apertura`" |
| Visual | Capturas manuales por versión | Lista de pantallas a revisar en noche y día |
| Accesibilidad | Manual con NVDA y solo teclado | Guion de prueba por pantalla |

### 6.5 Curva de aprendizaje para el usuario como futuro colaborador

Siendo honestos: **el código de Bevy no es el Rust del Rust Book.** Los sistemas usan genéricos,
consultas (`Query<(&A, &mut B), With<C>>`), recursos y macros derive. Los errores del compilador
con parámetros de sistemas pueden ser confusos para un principiante.

La arquitectura está pensada para que eso no sea un muro:

| Momento del temario | Qué puede tocar el usuario | Dónde |
|---|---|---|
| Desde el primer día | Textos, retos, briefings, logros | `contenido/` (RON y Markdown, sin compilar) |
| Tras variables y tipos | Números de dificultad y tokens de color | `tema.ron`, constantes con comentarios didácticos |
| Tras structs, enums y `match` | Nuevos tipos de reto, evaluación, logros | `rc_nucleo` (Rust puro, como el Rust Book) |
| Tras `Option`/`Result` y archivos | Guardado, migraciones, diagnósticos | `rc_nucleo::progreso`, `rc_nucleo::diagnosticos` |
| Tras traits y genéricos | Widgets y pantallas | `rc_juego/src/ui`, `rc_juego/src/pantallas` |
| Al terminar el temario | Visualizador, puerta 3D, shaders | Bevy a fondo |

Cada archivo de `rc_juego` empieza con un bloque de comentarios en español al estilo de los
actuales `src/estilo.rs` y `src/ajustes.rs`: qué hace, por qué, y qué tocar sin miedo.

---

## 7. Riesgos y debilidades honestas

| # | Riesgo o debilidad | Probabilidad | Impacto | Mitigación |
|---|---|---|---|---|
| 1 | **Bevy rompe la API en cada versión** (0.18 en enero, 0.19 en junio, 0.20 en octubre de 2026): cada actualización cuesta días | Segura | Medio | Fijar `bevy = "=0.20.1"`. Actualizar como mucho cada dos versiones y solo con motivo. Guías de migración oficiales. Lógica fuera de Bevy (`rc_nucleo`) |
| 2 | **Crates de terceros que se quedan atrás** (ej.: `bevy_cosmic_edit` sigue en Bevy 0.15) | Alta | Medio | Pocas dependencias y con historial (`bevy_egui`, `bevy_pkv`, `bevy_tweening`). Las pequeñas se pueden copiar al repo (licencias MIT/Apache) |
| 3 | **Editor de código peor que CodeMirror** (sin LSP, accesibilidad pobre en web, teclado móvil áspero) | Segura | Alto | Widget propio (opción B) + barra de teclas + errores en su sitio. Plan B: CodeMirror 6 superpuesto en la web detrás del trait `EditorDeCodigo` |
| 4 | **AltGr y teclas muertas del teclado español** fallan en el editor | Media | Alto | Prueba el primer día de la Fase 0 en Windows y en Chrome/Firefox. Barra de teclas como red de seguridad. Si falla en web: plan B CodeMirror |
| 5 | **Lectores de pantalla en la web** no ven nada del canvas | Segura | Alto | Capa espejo DOM con `aria-live` y botones reales para los retos; versión de escritorio con AccessKit; modo clásico de terminal |
| 6 | **Tamaño de descarga** (5–9 MB brotli estimado) y primera carga lenta en móviles | Alta | Medio | Presupuesto en CI, features mínimas, carga perezosa por barrio, pantalla de carga HTML inmediata |
| 7 | **Límite de 25 MiB por archivo** en Cloudflare | Media | Bajo | Servir el `.wasm.br` desde un Worker o desde R2 |
| 8 | **Bevy podría retirar WebGL2** en 1–3 versiones | Media | Medio | Quedarse en 0.20 mientras haga falta; preparar build WebGPU con elección en el HTML |
| 9 | **Dos sistemas de UI** (bevy_ui + egui) con aspecto distinto | Alta | Medio | egui solo en el editor y paneles técnicos; un único módulo de tokens que alimenta a los dos |
| 10 | **Mucho texto en un motor de juegos**: sin selección de texto general, sin buscar en la página, sin traductor del navegador; hay que escribir un renderizador de Markdown | Segura | Medio | `texto_rico.rs` con `pulldown-cmark` (títulos, negrita, código, listas); botón "Copiar código"; textos cortos por diseño |
| 11 | **Velocidad de desarrollo de la UI** menor que con HTML/CSS | Segura | Medio | Biblioteca de widgets propia desde el principio; recarga en caliente de contenido; las pantallas se parecen entre sí |
| 12 | **Tiempos de compilación** que frustran a un principiante | Alta | Medio | Configuración rápida del apartado 2.3; contribuir primero en `contenido/` y `rc_nucleo`, que compilan en segundos |
| 13 | **Hot patching inestable en Windows** | Alta | Bajo | No depender de él |
| 14 | **Crear visualizaciones lleva tiempo** | Alta | Medio | Guiones en RON con intérprete genérico; empezar con unas 15 visualizaciones clave (ownership, préstamos, pila/montón, lifetimes, `Option`) |
| 15 | **GPU o drivers problemáticos** (WebGL2 en equipos viejos) | Baja | Medio | Ajuste "Puerta dibujada (2D)" automático si los FPS caen |
| 16 | **Política del Playground** desconocida | Segura | Medio | No usarlo sin permiso; el MVP no lo necesita |
| 17 | **SmartScreen** asusta al instalar en Windows | Alta | Bajo | Explicarlo en la página de descarga; valorar firma más adelante |
| 18 | **Tentación de pulir gráficos** en vez de contenido | Alta | Alto | Principio "aprender va antes que adornar"; un solo momento audaz; el presupuesto de tiempo prioriza retos y explicaciones |
| 19 | **Consumo de batería** de un bucle de juego | Media | Bajo | `WinitSettings::desktop_app()` fuera de animaciones |
| 20 | **SEO y compartir enlaces**: un canvas no se indexa | Segura | Bajo | Página de inicio HTML estática con descripción, capturas y botón "Jugar" |

### 7.1 Fase 0: prueba de concepto con criterios de "seguir o cambiar" (2–3 semanas, estimación)

Antes de construir nada grande, un prototipo mínimo valida los riesgos 3, 4, 5, 6 y 8:

| Prueba | Criterio para seguir con Bevy |
|---|---|
| Build web de una pantalla de golpe con egui + puerta glTF + fuentes | `.wasm` brotli ≤ 9 MB; carga < 6 s con 20 Mbps |
| Editor con teclado español (España y Latinoamérica) en Windows nativo, Chrome y Firefox | `{ } [ ] | # \ ~ á é í ó ú ñ ü ¿ ¡` se escriben sin fallos |
| Puerta 3D en WebGL2 en un portátil con gráfica integrada | ≥ 50 FPS; "apertura" fluida |
| NVDA en escritorio recorre el menú y un reto | Lee botones, enunciado y resultado |
| Capa espejo `aria-live` en la web | NVDA/Narrador anuncian el reto y el resultado |
| Sandbox `rustc` local | Un bucle infinito se corta; los errores se muestran en su línea |

**Si falla el editor en la web,** se activa el plan B (CodeMirror superpuesto) y se re-evalúa.
**Si fallan a la vez el tamaño y la accesibilidad,** esta arquitectura pierde frente al híbrido y
conviene decirlo pronto.

---

## 8. Autoevaluación

Escala 1–10 (10 = mejor). En "riesgo técnico", 10 significa **riesgo mínimo**.

| Criterio | Nota | Justificación |
|---|---|---|
| Riqueza de UI y animación | **8** | Luz, 3D, sonido, cámaras, interpolación y picking de serie: la sensación de juego es la mejor de las tres opciones. No llega a 10 porque los widgets estándar (formularios, listas, texto largo) cuestan más que en HTML y quedan menos pulidos |
| Calidad de las visualizaciones didácticas | **9** | El motor está hecho para escenas animadas e interactivas; los minijuegos de préstamos y lifetimes son naturales aquí. Un canvas web con buenas librerías podría acercarse, pero no con la misma integración |
| Editor de código | **5** | Funcional (resaltado, números de línea, errores en su sitio), pero sin LSP, con accesibilidad pobre en la web y teclado móvil áspero. CodeMirror 6 es claramente superior |
| Web + escritorio | **8** | Un mismo código para ambos; escritorio nativo con `rustc` local sin intermediarios. Pierde puntos por el peso y la primera carga en la web |
| Velocidad de desarrollo | **4** | La UI se programa a mano en Rust, sin CSS ni inspector del navegador; compilaciones más lentas; hay que hacer el renderizador de Markdown. Lo compensan en parte la recarga de contenido y los guiones en datos |
| Mantenibilidad | **6** | Un solo lenguaje y tipos fuertes ayudan; la rotación de API de Bevy cada ~4 meses y las dependencias que se quedan atrás restan |
| Valor pedagógico (el juego como ejemplo de Rust) | **9** | Todo es Rust, incluido lo que se ve; modo Rayos X; `rc_nucleo` escrito en el orden del Rust Book. No es 10 porque el código ECS de Bevy no es Rust "de principiante" |
| Accesibilidad | **4** | Teclado, foco, contraste, tamaño de texto y movimiento reducido: bien. Lector de pantalla: aceptable en escritorio, **malo en la web** incluso con la capa espejo |
| Tamaño y rendimiento | **5** | Rendimiento nativo excelente; en la web, 5–9 MB comprimidos (estimación) y GPU obligatoria. Una web normal pesa mucho menos |
| Riesgo técnico (10 = mínimo) | **5** | Riesgos acotados y con plan B, pero varios a la vez: editor, teclado español, accesibilidad web, API cambiante, tamaño |
| **Media** | **6,3** | |

### 8.1 Dónde ganaría cada rival (para que el juez compare con justicia)

| Criterio | Bevy | Rust de punta a punta con UI web (estimación de este autor) | Híbrido TS + núcleo Rust (estimación de este autor) |
|---|---|---|---|
| Sensación de juego, 3D, minijuegos | **Gana** | Peor | Bueno con librerías (p. ej. un motor web), pero en otro lenguaje |
| Editor de código | Pierde | Bien si integra CodeMirror vía JS | **Gana** (CodeMirror/Monaco nativos) |
| Accesibilidad web | Pierde | Bien (DOM) | **Gana** (DOM y ecosistema maduro) |
| Tamaño y primera carga | Pierde | Mejor | **Gana** |
| Velocidad de construir menús y texto | Pierde | Media | **Gana** |
| Valor pedagógico "todo es Rust" | **Gana** | Empata o casi | Pierde (la UI es TypeScript) |
| Escritorio con `rustc` local | **Gana** (nativo directo) | Necesita Tauri o similar | Necesita Tauri o similar |

**Conclusión honesta:** Bevy es la mejor opción si se prioriza **"un buen juego"** y **"todo es
Rust"**, y la peor si se prioriza la **accesibilidad web**, el **editor** y la **velocidad de
construcción de la interfaz**. Un término medio razonable sería **Bevy con CodeMirror superpuesto
solo en la web** (plan B): subiría el editor web a ~8 y la accesibilidad a ~5, a cambio de
JavaScript y dos caminos de código en el editor.

---

## 9. Plan por fases (específico de esta arquitectura)

| Fase | Contenido | Resultado visible |
|---|---|---|
| 0. Prueba de concepto | Apartado 7.1: una pantalla de golpe, editor, puerta glTF, build web, NVDA, sandbox | Decisión "seguir o cambiar" con datos |
| 1. Esqueleto jugable | Estados, tema noche/día, widgets propios, título, mapa, briefing, golpe con 3 tipos de reto, explicación, guardado, ajustes básicos. Golpes 1–4 (variables a control de flujo) | Se puede jugar en web y escritorio |
| 2. El corazón de Rust | Visualizador con guiones, minijuegos de préstamos y lifetimes, golpes 5–6 (ownership y préstamos), taller local con sandbox, la apertura 3D, logros, audio | La parte que ninguna otra herramienta enseña igual |
| 3. Temario completo y pulido | Golpes 7–12 (structs, enums, Option/Result, colecciones, traits, iteradores), repaso nocturno, Rayos X, capa accesible web, instalador Windows, publicación | Versión 1.0 |
| 4. Opcionales | Proxy del Playground (si hay permiso), WebGPU, editor propio completo, experimento con `rustc` en wasm | Mejoras |

---

## 10. Qué está verificado y qué no

**Verificado el 16-12-2026:**

- Versiones y fechas de `bevy` (0.20.1, MSRV 1.97.1), `bevy_egui` 0.43.2 (→ egui 0.36),
  `egui_code_editor` (0.4.2 es la última para egui 0.36), `egui_extras` 0.36.2,
  `egui_commonmark` 0.25.0, `bevy_pkv` 0.17, `bevy_fluent` 0.16, `bevy_tweening` 0.17,
  `bevy_vector_shapes` 0.14, `bevy_svg` 0.20, `iyes_progress` 0.18, `bevy-inspector-egui` 0.38,
  `bevy_embedded_assets` 0.17, `trunk` 0.22.2, `cargo-packager` 0.11.8, etc.: **API de crates.io**
  (dependencias declaradas de cada versión).
- Funciones de Bevy citadas (colecciones `2d`/`3d`/`ui`, `AutoDirectionalNavigation`, `Popover`,
  `MenuPopup`, `EditableText`, `bevy_settings`, `Val::Rem`, `ViewportNode`, widgets sin estilo,
  pestañas, hot patching y sus limitaciones): **notas de versión oficiales 0.17–0.20** y docs.rs.
- `DespawnOnExit`, `SubStates`, `WinitSettings::desktop_app()` existen en 0.20.1: **docs.rs**.
- `bevy_hanabi` y `bevy_vello` necesitan WebGPU en la web: **sus README**.
- Bevy usa WebGL2 por defecto en la web y el backend se fija al compilar: issues de Bevy.
- AccessKit sin adaptador web oficial en diciembre de 2026: varias fuentes coinciden.
- `bevy_egui`: teclado virtual móvil "áspero", soporte AccessKit: **su README**.
- Límite de 25 MiB por archivo en Cloudflare Pages/Workers: fuentes de terceros que citan la
  documentación oficial.
- Rate limiting de Workers (periodos de 10 o 60 s, wrangler ≥ 4.36): **documentación oficial**.
- Playground: contenedores sin red y con límites (README oficial); **no hay política pública de
  uso de la API**.
- Fuentes Big Shoulders Stencil y Atkinson Hyperlegible Next/Mono: OFL, en Google Fonts.
- Contrastes de color: calculados para este documento.

**Sin verificar o estimado (se mide en la Fase 0):**

- Tamaño final del `.wasm` y tiempos de compilación de este proyecto.
- Comportamiento de AltGr y teclas muertas en `egui` 0.36 (escritorio y web).
- Calidad real de AccessKit con NVDA en una UI de Bevy 0.20.
- Configuración exacta de `getrandom` 0.4 para wasm y nombres exactos de atributos de `trunk`
  0.22 (perfil de Cargo, progreso de carga).
- Reanudación del audio web tras el primer gesto.
- Madurez de `accesskit_web` (tercero).
- Formato de petición al Playground (observado en clientes de terceros; no documentado).

---

## 11. Fuentes

- [Bevy 0.20 (notas de versión)](https://bevy.org/news/bevy-0-20/)
- [Bevy 0.19 (notas de versión)](https://bevy.org/news/bevy-0-19/)
- [Bevy 0.18 (notas de versión)](https://bevy.org/news/bevy-0-18/)
- [Bevy 0.17 (notas de versión)](https://bevy.org/news/bevy-0-17/)
- [Guía de migración 0.17 → 0.18](https://bevy.org/learn/migration-guides/0-17-to-0-18/)
- [Bevy: configuración para compilar rápido](https://bevy.org/learn/quick-start/getting-started/setup/)
- [Bevy + WebGPU (blog oficial)](https://bevy.org/news/bevy-webgpu/)
- [Issue de Bevy: WebGL2 y WebGPU en el mismo wasm (#13168)](https://github.com/bevyengine/bevy/issues/13168)
- [Features de bevy 0.20.1 en docs.rs](https://docs.rs/crate/bevy/latest/features)
- [`docs/cargo_features.md` de Bevy](https://github.com/bevyengine/bevy/blob/main/docs/cargo_features.md)
- [PR de hot patching con subsecond (#19309)](https://github.com/bevyengine/bevy/pull/19309)
- [Taller de Bevy: hot patching](https://vleue.github.io/bevy_workshop-eurorust-2025/0-intro/hot-patching.html)
- [Bevy CLI (releases)](https://github.com/TheBevyFlock/bevy_cli/releases)
- [bevy_egui (README y compatibilidad)](https://github.com/vladbat00/bevy_egui)
- [PR de bevy_egui sobre entrada de texto e IME (#512)](https://github.com/vladbat00/bevy_egui/pull/512)
- [PR de Bevy: entrada de texto (#20326)](https://github.com/bevyengine/bevy/pull/20326)
- [egui_code_editor 0.4.2 en docs.rs](https://docs.rs/egui_code_editor/0.4.2/egui_code_editor/)
- [bevy_pkv (README)](https://github.com/johanhelsing/bevy_pkv)
- [bevy_hanabi (README)](https://github.com/djeedai/bevy_hanabi)
- [bevy_vello (README)](https://github.com/linebender/bevy_vello)
- [Reducir el tamaño del wasm de Bevy (Zenn)](https://zenn.dev/cellfusion/articles/54e03352868f69?locale=en)
- [rusty-space PR #147: recortar features de Bevy en web](https://github.com/Zanderwohl/rusty-space/pull/147)
- [Extreme Bevy (web y tamaño)](https://johanhelsing.studio/posts/extreme-bevy)
- [Rust Playground (README)](https://github.com/rust-lang/rust-playground)
- [Issue del Playground sobre CORS (#194)](https://github.com/rust-lang/rust-playground/issues/194)
- [Rust Book: timeout del Playground (#2607)](https://github.com/rust-lang/book/issues/2607)
- [playground-api (cliente de terceros)](https://crates.io/crates/playground-api)
- [Cloudflare Workers: binding de rate limiting](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/)
- [Límites de Cloudflare Pages (resumen de terceros)](https://freecloudzone.com/articles/cloudflare-pages-free-tier-limits-2026/)
- [Compresión de wasm en Cloudflare](https://acceptencoding.com/cloudflare-compression)
- [Servir wasm precomprimido desde un Worker (ejemplo)](https://github.com/az1nn/growing-rio/pull/223)
- [rustc en el navegador: Mearman/wasm-rustc](https://github.com/Mearman/wasm-rustc)
- [rustc en el navegador: rubrc](https://github.com/oligamiq/rubrc)
- [Adaptador web de AccessKit (tercero): egui-accesskit-web](https://github.com/QCalentier/egui-accesskit-web)
- [Adaptador web de AccessKit (tercero): egui-web-accesskit](https://github.com/Spodeian/egui-web-accesskit)
- [Cranelift (estado en nightly)](https://github.com/rust-lang/rustc_codegen_cranelift)
- [Atkinson Hyperlegible Mono (licencia y detalles)](https://fontsource.org/fonts/atkinson-hyperlegible-mono/about)
- [Braille Institute: familia Atkinson Hyperlegible](https://www.brailleinstitute.org/freefont/)
- [Big Shoulders Stencil (licencia y detalles)](https://fontsource.org/fonts/big-shoulders-stencil/about)
- [Big Shoulders (repositorio)](https://github.com/xotypeco/big_shoulders)
- API de crates.io (`https://crates.io/api/v1/crates/<crate>/<versión>/dependencies`), consultada el 16-12-2026 para todas las versiones del apartado 2.1.
