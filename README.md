# Revientacajas: el golpe del siglo

Un videojuego de terminal hecho en **Rust** para aprender a programar **desde cero**.

Eres un ladrón y esta noche tienes que abrir cinco cajas fuertes. Cada una tiene un
código secreto de dígitos distintos. Escribes una combinación y la cerradura te da
pistas:

| Símbolo | Significado                                   |
|---------|-----------------------------------------------|
| `#`     | Dígito correcto y en su sitio                 |
| `~`     | El dígito está en el código, pero en otro sitio |
| `.`     | Ese dígito no está en el código               |

Si se te acaban los intentos, salta la alarma. Con el botín compras herramientas en
el mercado negro (estetoscopios y silenciadores) para las cajas más difíciles.

**Juega online:** https://revientacajas.joseardiles.online
(cómo está publicado: [deploy/README.md](deploy/README.md))

---

## Paso 0: juega primero

Abre una terminal (PowerShell) en esta carpeta y escribe:

```powershell
cargo run
```

La primera vez tardará un poco porque Cargo descarga y compila todo. Juega una partida
o dos: es mucho más fácil entender un código cuando ya sabes qué hace.

> **¿Qué es Cargo?** Es la herramienta que viene con Rust. Compila tu código
> (lo traduce a un programa que el ordenador entiende), lo ejecuta, descarga
> bibliotecas y pasa las pruebas. Casi todo lo harás con `cargo`.

---

## Cómo aprender con este proyecto

El juego está construido en **14 etapas**. Cada etapa es un programa completo y
jugable que añade unos pocos conceptos nuevos. Están en la carpeta `examples/`.

**Para cada etapa:**

1. **Ejecútala** y juega un rato.
2. **Abre el archivo** y léelo de arriba abajo. Los comentarios (líneas que empiezan
   por `//`) te lo explican todo.
3. **Haz los RETOS** del final del archivo. Este es el paso más importante: se
   aprende a programar escribiendo código, no leyéndolo.
4. **Rompe algo a propósito.** Cada etapa te propone un error. Léelo con calma:
   los mensajes de error de Rust son de los mejores que existen.

No pasa nada si estropeas un archivo: siempre puedes compararlo con la etapa
siguiente, que contiene el mismo código y algo más.

### La ruta

| Etapa | Comando | Lo que aprendes |
|-------|---------|-----------------|
| 1 | `cargo run --example etapa01_hola` | `fn main`, `println!`, variables, `let mut`, tipos |
| 2 | `cargo run --example etapa02_primera_caja` | Leer el teclado, `String`, `parse`, `if` / `else` |
| 3 | `cargo run --example etapa03_alarma` | Bucles `loop`, `break`, contadores |
| 4 | `cargo run --example etapa04_pistas` | Listas (`Vec`), `for`, tus propias funciones |
| 5 | `cargo run --example etapa05_azar` | Bibliotecas (crates), `Cargo.toml`, azar, `const` |
| 6 | `cargo run --example etapa06_entrada_segura` | `Option`, `Result`, `match`, manejar errores |
| 7 | `cargo run --example etapa07_struct_caja` | `struct`, `impl`, **propiedad y préstamos** (`&`, `&mut`) |
| 8 | `cargo run --example etapa08_enums` | `enum`, `enum` con datos, `match` exhaustivo |
| 9 | `cargo run --example etapa09_modulos` | Módulos (`mod`, `pub`, `use`, `crate::`), privacidad · *el mercado negro* |
| 10 | `cargo run --example etapa10_traits` | `trait`, `impl Trait for`, `Box<dyn Trait>`, `Display` · *rayos X* |
| 11 | `cargo run --example etapa11_pruebas` | Pruebas automáticas: `#[test]`, `assert_eq!`, `#[cfg(test)]` · *cámara acorazada* |
| 12 | `cargo run --example etapa12_iteradores` | Closures (`\|x\| ...`), iteradores: `map`, `filter`, `count`, `sum`, `all`... · *el cuaderno* |
| 13 | `cargo run --example etapa13_archivos` | Archivos (`std::fs`), el operador `?`, `map_err` · *el récord* |
| 14 | `cargo run --example etapa14_hashmap` | `HashMap`, `entry().or_insert()`, ordenar con `sort_by` · *la banda y el ranking* |
| Final | `cargo run` | Todo junto, con cada módulo en su propio archivo |

Desde la etapa 11, las etapas traen sus propias pruebas automáticas. Se pasan
cambiando `run` por `test`, por ejemplo:

```powershell
cargo test --example etapa11_pruebas
```

Las etapas 13 y 14 guardan el récord y el ranking en `record_revientacajas.txt` y
`ranking_revientacajas.txt`, en la carpeta desde la que ejecutas el juego. Puedes
abrirlos con el Bloc de notas o borrarlos para empezar de cero.

Tómate tu tiempo. Hacer una etapa por día está muy bien.

### El juego completo (`src/`)

| Archivo | Qué contiene |
|---------|--------------|
| `src/main.rs` | El flujo de la noche: cajas, golpes y final |
| `src/ajustes.rs` | **Todos los números de dificultad. ¡Empieza tocando aquí!** |
| `src/caja.rs` | La caja fuerte, el código secreto y las pistas |
| `src/comandos.rs` | Cómo se entiende lo que escribe el jugador |
| `src/jugador.rs` | El ladrón: dinero y herramientas |
| `src/tienda.rs` | El mercado negro |
| `src/entrada.rs` | Leer del teclado |

Para pasar las pruebas automáticas (pequeños programas que comprueban que el juego
funciona bien):

```powershell
cargo test
```

---

## Cómo leer un error del compilador

Cuando algo falla, Rust muestra algo parecido a esto:

```text
error[E0384]: cannot assign twice to immutable variable `dinero`
  --> examples/etapa01_hola.rs:51:5
   |
48 |     let dinero: u32 = 60;
   |         ------ first assignment to `dinero`
...
51 |     dinero = dinero + 75;
   |     ^^^^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
   |
help: consider making this binding mutable
   |
48 |     let mut dinero: u32 = 60;
   |         +++
```

Léelo así:

1. **Primera línea:** qué ha pasado ("no se puede asignar dos veces a una variable inmutable").
2. **`-->`:** en qué archivo, línea y columna está el problema (`51:5`).
3. **El dibujo:** te señala el trozo exacto de código con `^^^^`.
4. **`help:`:** ¡muchas veces te dice la solución! Aquí: añade `mut` (los `+++`).

Consejo: arregla **siempre el primer error** y vuelve a compilar. A veces un solo
error provoca muchos más.

---

## Retos para el juego completo

Cuando termines las 14 etapas, intenta mejorar el juego de verdad:

- **Fácil:** cambia los números de `src/ajustes.rs` hasta que la dificultad te guste.
- **Fácil:** cambia los dibujos ASCII de las cajas en `src/caja.rs`.
- **Medio:** añade un tipo de caja nuevo (`Joyeria`) en `TipoCaja`. El compilador te
  dirá todos los sitios que tienes que actualizar.
- **Medio:** añade una herramienta nueva a la tienda: "Rayos X", que te dice si un
  dígito concreto está en el código. (En la etapa 10 ya hiciste unas parecidas.)
- **Medio:** añade un bonus: si abres la caja al primer intento, el botín se triplica.
- **Difícil:** guarda el récord de dinero en un archivo `record.txt` con
  `std::fs::write` y léelo al empezar con `std::fs::read_to_string`.
  (La etapa 13 te enseña cómo: ahora llévalo al juego completo.)
- **Difícil:** modo dos jugadores: uno escribe el código y el otro lo adivina.

---

## Recomendado

- Instala **Visual Studio Code** con la extensión **rust-analyzer**. Te marcará los
  errores mientras escribes y te mostrará los tipos de cada variable.
- El libro oficial de Rust, gratis y en español:
  <https://book.rustlang-es.org>
- Si te atascas con los préstamos (`&`, `&mut`), usar `.clone()` para hacer una copia
  casi siempre lo arregla. No es lo más eficiente, pero al principio no importa.

## Mini glosario

| Palabra | Qué es |
|---------|--------|
| **Compilar** | Traducir tu código a un programa ejecutable. Rust revisa muchos errores en este paso. |
| **Variable** | Un nombre que guarda un valor: `let dinero = 60;` |
| **Tipo** | La clase de dato: `u32` (entero positivo), `String` (texto), `bool` (sí/no)... |
| **Función** | Un bloque de código con nombre que puedes llamar: `fn saludar() { ... }` |
| **Bucle** | Código que se repite: `loop`, `while`, `for` |
| **struct** | Una ficha que agrupa varios datos: un `Jugador` con nombre, dinero... |
| **enum** | Un tipo que es UNA opción entre varias: `Hucha`, `Fuerte` o `Banco` |
| **match** | Elegir qué hacer según el caso, cubriendo todas las opciones |
| **Option** | "Puede que haya un valor (`Some`) o no (`None`)" |
| **Result** | "Ha salido bien (`Ok`) o mal (`Err`)" |
| **Préstamo** | Dejar usar un dato sin regalarlo: `&` para mirar, `&mut` para cambiar |
| **Crate** | Una biblioteca de Rust. Este juego usa `rand` para el azar. |
| **panic** | Cuando el programa se detiene de golpe por un error grave |
| **Módulo** | Un "cajón" con nombre para ordenar el código: `mod tienda { ... }` |
| **Trait** | Una lista de cosas que un tipo promete saber hacer: `trait Herramienta` |
| **Prueba (test)** | Una función que comprueba que otra funciona bien: `#[test]` |
| **Closure** | Una función pequeña y sin nombre: `\|x\| x * 2` |
| **Iterador** | Recorrer una lista encadenando pasos: `.iter().filter(...).count()` |
| **HashMap** | Una agenda de parejas clave -> valor: nombre -> dinero |

## Licencia

- **El código** (`src/`, `examples/` y el resto de programas y guiones) se puede usar con
  la licencia **MIT** o con la **Apache-2.0**, a tu elección: [`LICENSE-MIT`](LICENSE-MIT) y
  [`LICENSE-APACHE`](LICENSE-APACHE).
- **El contenido didáctico, el arte propio y la documentación** (`docs/` y `contenido/`) van con
  **CC BY-SA 4.0**: [`contenido/LICENSE`](contenido/LICENSE). Los fragmentos de código de los retos
  y las lecciones van con la licencia del código, y las obras de terceros conservan la suya.
