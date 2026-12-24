# Cómo contribuir

Revientacajas enseña Rust desde cero, y se puede ayudar sin saber Rust: el primer peldaño es escribir un reto.
Aquí está qué se puede hacer con lo que ya sabes, cómo se prueba y qué pasa después.

¿Has visto un error y no te apetece tocar nada? Cuéntalo en
[una incidencia](https://github.com/JoseloArdiles/revientacajas/issues/new/choose). También es contribuir.

## Qué hay en cada carpeta

| Carpeta | Qué es |
|---|---|
| `contenido/` | Los retos, los planes del Jefe, las escenas, el glosario y las fichas del Escribano. TOML y Markdown |
| `crates/nucleo` | Las reglas del juego: corregir, monedas, repaso, insignias. Rust sin nada de fuera |
| `crates/memoria` | El motor que calcula las láminas: qué hay en la memoria a cada paso |
| `crates/taller` | Compilar y ejecutar Rust en el equipo de quien juega (solo en la app de escritorio) |
| `app/` | Lo que se ve: Svelte y TypeScript |
| `escritorio/` | La app de Windows, con Tauri |
| `arte/` | Los dibujos, los sonidos y los guiones que los generan |
| `xtask/` | Las órdenes del proyecto: `cargo xtask …` |
| `src/` y `examples/` | El juego de terminal con el que empezó todo. **Congelado**: no se cambia |
| `docs/PLAN_MAESTRO.md` | Por qué cada cosa es como es. Es largo: se busca en él, no se lee entero |

## La escalera

Cada peldaño pide lo que enseña una parada del juego. No hace falta subirlos en orden.

| Peldaño | Cuando sepas lo de | Por ejemplo | Dónde | Se comprueba con |
|---|---|---|---|---|
| **1. Un reto** | El prólogo | Un «¿Qué imprime?» nuevo, o corregir una errata | `contenido/` | `cargo xtask contenido --verificar` |
| **2. Una explicación** | Parada 1 | Mejorar la explicación de un reto que te costó, otra pista, una entrada del glosario | `contenido/` | Lo mismo |
| **Puente A. Un caso de prueba** | Parada 2 | Que `& str` y `&str` cuenten como la misma respuesta | `crates/nucleo` | `cargo test -p nucleo` |
| **Puente B. Una función pequeña** | Paradas 3 y 4 | Una función sin efectos, con su prueba | `crates/nucleo` | `cargo test -p nucleo` |
| **Puente C. Préstamos** | Paradas 5 y 6 | Que una función reciba `&str` en vez de `String` | `crates/` | `cargo clippy` |
| **Puente D. Un campo nuevo** | Parada 7 | Una estadística más, y que las partidas viejas se sigan abriendo | `crates/nucleo` | Pruebas de migración |
| **3. Una insignia** | Parada 8 | Medir algo nuevo y dar una insignia por ello | `crates/nucleo`, `contenido/logros.toml` | `cargo test -p nucleo` |
| **4. Un tipo de reto** | Paradas 11 y 14 | Otra manera de preguntar, con su corrección | `crates/nucleo` | Pruebas y un reto de ejemplo |
| **5. Una operación de las láminas** | Paradas 12, 13 y 15 | Dibujar algo que hoy no se puede | `crates/memoria` | `cargo test -p memoria` |
| **6. El taller** | El Banco Central | Un límite más, probado en Windows | `crates/taller` | `cargo test -p taller` |
| **7. La interfaz** | Fuera del juego: Svelte y TypeScript | Un detalle de un componente | `app/` | `npm run check` y `npm run e2e` |

Para el peldaño 1 hay una guía paso a paso:
[Cómo escribir tu primer reto](contenido/COMO-ESCRIBIR-UN-RETO.md). Para saber qué hace falta escribir:

```powershell
cargo xtask cobertura
```

## Preparar el equipo

Para los peldaños del 1 al 6 basta con [Rust](https://rustup.rs): la versión exacta está en `rust-toolchain.toml` y
se instala sola. Para ver el juego hacen falta además [Node 24](https://nodejs.org) y una herramienta que se
instala una vez:

```powershell
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

La primera vez, y cada vez que cambien las reglas o el contenido, desde la raíz:

```powershell
cargo xtask wasm
```

```powershell
cargo xtask contenido
```

Y desde `app/`:

```powershell
npm ci --ignore-scripts
```

```powershell
npm run dev
```

El juego queda en <http://localhost:5173>.

## Antes de mandar el cambio

- **Que pasen las pruebas de lo que has tocado.** Son las de la última columna de la escalera. La CI las repite todas,
  así que no hace falta pasarlas todas en casa.
- **El formato**, solo del paquete que has cambiado: `cargo fmt -p nucleo`. Sin `-p` se toca también el juego de
  terminal, que está congelado.
- **Todo en español**: nombres, comentarios, mensajes y textos. En el código, sin tildes ni eñes.
- **Se habla de tú y sin suponer el género de quien juega**: «te damos la bienvenida» en vez de «bienvenido».
- **Un cambio, una idea.** El mensaje del commit empieza por el área: `contenido: Un reto de la parada 2 sobre u8`.
  Las áreas `contenido`, `app`, `visual`, `arte` y `audio` salen en las notas de la versión en «Para jugar».
- **Sin dependencias nuevas** si no se explica por qué hacen falta. Pesan, y hay que vigilarlas.
- **Lo que no es tuyo se declara.** Una imagen, un sonido o una letra de otra persona necesita su línea en
  `arte/CREDITOS.toml` con el origen y la licencia; `cargo xtask creditos` dice si falta alguna.

Los cambios en el taller, el despliegue, los datos de uso o los flujos de la CI se revisan con más calma, y la CI no los
deja pasar hasta que esa revisión se ha hecho.

## Con qué licencia

Al mandar un cambio aceptas que se publique con la licencia de esa parte del proyecto:

- **El código**, también el de los retos: [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE), a elección de quien lo use.
- **El contenido didáctico, el arte y la documentación**: [CC BY-SA 4.0](contenido/LICENSE).

Lo que mandes sigue siendo tuyo. No hay que firmar nada.

## Si publicas tu propia versión

Puedes hacerlo: para eso son las licencias. Ten en cuenta una cosa: **los datos de uso**.

Tal como está el repositorio, el juego no envía nada a nadie: la opción está apagada y ni siquiera entra en la
compilación. Se enciende con la variable `PUBLIC_DATOS_USO`, y si la enciendes en una versión que publiques tú:

- Necesitas **tu propio Worker** (`servicios/datos/`) y tu propia base de datos. La dirección de este proyecto no acepta
  envíos de otras páginas.
- Necesitas **tu propia política de privacidad**. La de `app/src/routes/privacidad/` cuenta lo que hace este proyecto y
  quién responde de los datos: en tu versión, esa persona eres tú.
- La pregunta a quien juega no se puede quitar ni venir contestada: compartir los datos es voluntario y empieza apagado.
