# Informe de los *spikes* de H0

Cada *spike* de la fase H0 se mide contra su criterio de éxito de la tabla 6.13 del
[plan maestro](../../PLAN_MAESTRO.md#613-spikes-técnicos), que es la que manda. Regla de decisión:
si fallan S1 o S2 sin un arreglo razonable, o dos cualesquiera de S3 a S8, se reabre la decisión de
arquitectura con estos datos.

| *Spike* | Estado | Fecha |
|---|---|---|
| S1. Esqueleto de punta a punta | **Superado** (CI en verde, PR #1 fusionada) | 19-12-2026 |
| S2. Taller en un Windows limpio | **Superado** en Windows Sandbox, a falta de que la CI pase en GitHub | 19-12-2026 |
| S3 a S12 | Sin empezar | |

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
3. **Con 20 épocas de 100 ms, el corte llega tarde: 2,13 s.** Con 19 llega a 1,88 s. El límite es
   «19 épocas».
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
