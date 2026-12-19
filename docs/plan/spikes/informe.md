# Informe de los *spikes* de H0

Cada *spike* de la fase H0 se mide contra su criterio de éxito de la tabla 6.13 del
[plan maestro](../../PLAN_MAESTRO.md#613-spikes-técnicos), que es la que manda. Regla de decisión:
si fallan S1 o S2 sin un arreglo razonable, o dos cualesquiera de S3 a S8, se reabre la decisión de
arquitectura con estos datos.

| *Spike* | Estado | Fecha |
|---|---|---|
| S1. Esqueleto de punta a punta | **Superado**, a falta de que la CI pase en GitHub | 19-12-2026 |
| S2 a S12 | Sin empezar | |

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
