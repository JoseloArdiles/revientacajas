+++
titulo = "La caja del siglo se escribe"
personaje = "jefe"
libro = ["12.1", "12.2", "12.3", "12.4", "12.5", "12.6"]
minutos = 9
sin_chuleta = ["PF1.15", "PF1.16"]
+++

:::pantalla Seis piezas

:::dialogo jefe
«Las otras cajas ya estaban hechas. Esta la haces tú, y con lo que ya sabes.»
:::

Una cerradura compara su secreto con cada intento, y contesta con una marca por cifra. Son las de la taquilla de la estación:

- `#`: está, y en su sitio.
- `~`: está, pero en otro.
- `.`: no está.

Con el secreto `409`, el intento `491` da `#~.`, una marca por cifra.

:::facil
Una cerradura compara su secreto con cada intento.
Contesta con una marca por cifra, como la taquilla de la estación:

- `#`: está, y en su sitio.
- `~`: está, pero en otro.
- `.`: no está.

Con el secreto `409`, el intento `491` da `#~.`.
:::

:::dialogo jefe
# lint: permitir codex-archivo
«Seis piezas, y un archivo para cada una. Lo que acabas en una ya no se toca en la siguiente.»
:::

La primera va en `src/pista.rs`, y `src/main.rs` la da de alta con `mod pista;`. Sin esa línea, el archivo está en la carpeta y nadie lo lee.

:::facil
La primera pieza va en `src/pista.rs`.
`src/main.rs` la da de alta con `mod pista;`.
Sin esa línea, el archivo está en la carpeta, pero nadie lo lee.
:::

:::pregunta PF1.11

:::pantalla Lo que se le dice al llamarlo

Hasta ahora, los programas se lanzaban a secas. También se les puede decir algo al llamarlos: `ascensor 3`. Lo que va detrás del nombre son sus [[argumentos-de-la-orden|argumentos]].

:::facil
A un programa también se le puede decir algo al llamarlo: `ascensor 3`.
Lo que va detrás del nombre son sus [[argumentos-de-la-orden|argumentos]].
:::

```rust salida
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1) {
        Some(planta) => println!("Subo a la {planta}"),
        None => println!("¿A qué planta?"),
    }
}
```

```text
¿A qué planta?
```

- `env::args()` es una cinta transportadora, y `collect` la guarda en un `Vec`. Con su cartel, `Vec<String>`.
- El **primero es el propio programa**. Lo que has escrito empieza en el 1.
- Todo llega como texto. Para tener un número, `parse`.

Con `args[1]`, si no han puesto nada, viene la inspectora. `get(1)` pregunta antes.

Con Cargo se separan con dos rayas: `cargo run -- 3`.

:::facil
- `env::args()` es una cinta transportadora (un iterador). `collect` la guarda en un `Vec<String>`.
- El **primero es el propio programa**. Lo que has escrito empieza en el 1.
- Todo llega como texto. Para tener un número, `parse`.

Si no han puesto nada, `args[1]` da un pánico. `get(1)` pregunta antes.

Con Cargo se separan con 2 rayas: `cargo run -- 3`.
:::

:::pregunta PF1.12

:::pantalla Leer un archivo

`fs::read_to_string` abre un archivo y da todo su texto. O no, porque puede que no esté. Por eso contesta con un [[result|`Result`]]:

:::facil
`fs::read_to_string` abre un archivo y da todo su texto.
Pero puede que el archivo no esté. Por eso contesta con un [[result|`Result`]]:
:::

```rust salida
use std::fs;

fn main() {
    let texto = match fs::read_to_string("turnos.txt") {
        Ok(texto) => texto,
        Err(_) => String::from("nadie"),
    };
    println!("De guardia: {texto}");
}
```

```text
De guardia: nadie
```

Compila aunque no haya ningún `turnos.txt`. El Escribano lee el código, y los archivos se buscan después, **al ejecutar**, en la carpeta desde la que se lanza el programa.

Para ir línea a línea está `texto.lines()`. No copia nada: da pases a trozos de ese texto.

:::facil
Compila aunque no haya ningún `turnos.txt`.
El Escribano (el compilador) solo lee el código.
Los archivos se buscan después, **al ejecutar**.
Se buscan en la carpeta desde la que se lanza el programa.

Para ir línea a línea está `texto.lines()`.
No copia nada: presta trozos de ese texto.
:::

:::pregunta PF1.13

:::pantalla `main` decide

:::dialogo palanca
«Yo lo pongo todo en `main`. Así no se pierde.»
:::

:::dialogo montero
«¿Y cómo lo pruebas?»
:::

:::dialogo palanca
«Entero. Y con los dedos cruzados.»
:::

Se reparte el trabajo. Las funciones contestan con un `Result`, y no imprimen ni paran nada. `main` lee la respuesta y decide:

:::facil
Se reparte el trabajo.
Las funciones contestan con un `Result`. No imprimen ni paran nada.
`main` lee la respuesta y decide:
:::

```rust salida
fn planta(args: &[String]) -> Result<u32, String> {
    let texto = args.get(1).ok_or("falta la planta")?;
    texto.parse().map_err(|_| format!("¿{texto}?"))
}

fn main() {
    let args = ["ascensor".to_string(), "tres".to_string()];
    match planta(&args) {
        Ok(numero) => println!("Subo a la {numero}"),
        Err(motivo) => println!("No subo: {motivo}"),
    }
}
```

```text
No subo: ¿tres?
```

Aquí se le han dado los argumentos a mano, sin lanzar nada desde fuera. Eso mismo puede hacer una prueba: lo que se separa se puede probar.

:::facil
Aquí los argumentos van escritos a mano. No hay que lanzar nada desde fuera.
Una prueba puede hacer lo mismo. Lo que se separa se puede probar.
:::

:::pantalla Un papel en la puerta

Hay cosas que no se dicen cada vez, como que en esta casa se hable bajo. Para eso están las [[variable-de-entorno|variables de entorno]]: un papel en la puerta, que el programa lee si quiere.

:::facil
Hay cosas que no se dicen cada vez. Por ejemplo, que en esta casa se habla bajo.
Para eso están las [[variable-de-entorno|variables de entorno]].
Son como un papel en la puerta. El programa lo lee si quiere.
:::

```rust salida
use std::env;

fn main() {
    if env::var("SIN_RUIDO").is_ok() {
        println!("(muy bajito) Buenas noches");
    } else {
        println!("¡BUENAS NOCHES!");
    }
}
```

```text
¡BUENAS NOCHES!
```

`env::var` da un `Result`: `Ok` con lo que pone, o `Err` si no hay papel. `is_ok()` solo mira **si está**.

El papel se pone antes de lanzar el programa. En PowerShell, `$env:SIN_RUIDO = "1"`. En Linux o en un Mac, delante y en la misma línea: `SIN_RUIDO=1 portero`.

:::facil
`env::var` da un `Result`: `Ok` con lo que pone, o `Err` si no hay papel.
`is_ok()` solo mira **si está**.

El papel se pone antes de lanzar el programa:

- En PowerShell, `$env:SIN_RUIDO = "1"`.
- En Linux o en un Mac, delante y en la misma línea: `SIN_RUIDO=1 portero`.
:::

:::pregunta PF1.14

:::pantalla Dos salidas

`println!` y `eprintln!` se ven en la misma pantalla, pero no van por el mismo sitio. Lo que se busca sale por una puerta, y lo que falla, por otra: la [[salida-de-error|salida de error]].

:::facil
`println!` y `eprintln!` se ven en la misma pantalla, pero salen por sitios distintos.
Lo que se busca sale por la salida normal.
Lo que falla sale por la [[salida-de-error|salida de error]].
:::

```rust salida
fn main() {
    let plantas = 15;
    let pedida = 4;
    if pedida > plantas {
        eprintln!("No hay planta {pedida}");
        std::process::exit(1);
    }
    println!("Planta {pedida}, abierta");
}
```

```text
Planta 4, abierta
```

¿Para qué dos? Para esto: `chivato alarma radio.txt > apuntes.txt`. La `>` guarda en `apuntes.txt` solo la primera. Si algo falla, se ve en pantalla, y los apuntes quedan limpios.

`process::exit(1)` acaba el programa ahí mismo y deja un [[codigo-de-salida|código]]. `0` es que ha ido bien, y cualquier otro, que no.

:::facil
Las 2 salidas sirven para esto: `chivato alarma radio.txt > apuntes.txt`.
La `>` guarda en `apuntes.txt` solo la salida normal.
Si algo falla, se ve en la pantalla. Los apuntes quedan limpios.

`process::exit(1)` acaba el programa ahí mismo y deja un [[codigo-de-salida|código]].
Un `0` dice que ha ido bien. Cualquier otro dice que no.
:::

:::pantalla El motivo, en su idioma

Cuando un archivo no está, el motivo **no lo escribe Rust**. Lo pone el sistema en el que corre el programa:

- En un Windows en español: `El sistema no puede encontrar el archivo especificado. (os error 2)`.
- En Linux: `No such file or directory (os error 2)`.
- En el taller de este juego, que es un sitio cerrado y con sus propios números: `No such file or directory (os error 44)`.

Los de la biblioteca de Rust, como el de `parse`, salen siempre en inglés.

Por eso delante va tu frase, que dice qué se quería hacer:

:::facil
Cuando un archivo no está, el motivo **no lo escribe Rust**.
Lo pone el sistema en el que corre el programa:

- En un Windows en español: `El sistema no puede encontrar el archivo especificado. (os error 2)`.
- En Linux: `No such file or directory (os error 2)`.
- En el taller de este juego: `No such file or directory (os error 44)`. Es un sitio cerrado, con sus propios números.

Los de la biblioteca de Rust, como el de `parse`, salen siempre en inglés.
Por eso delante va tu frase. Dice qué querías hacer:
:::

```rust compila
use std::fs;

fn main() {
    let nombre = "turnos.txt";
    if let Err(motivo) = fs::read_to_string(nombre) {
        eprintln!("No puedo leer {nombre}: {motivo}");
    }
}
```

:::pantalla El plan de esta noche

:::dialogo jefe
«Cinco piezas aquí fuera. La sexta, dentro.»
:::

- **La cerradura, las pistas, la entrada y la caja** salen de otras paradas: un `enum`, una función, un `Result` y un `struct`.
- **El chivato** es un programa aparte, con todo lo de este plan.
- **La última** es la cerradura entera. Le llega la línea `409 491`, contesta `#~.` y espera otra.

:::facil
- **La cerradura, las pistas, la entrada y la caja** salen de otras paradas. Son un `enum`, una función, un `Result` y un `struct`.
- **El chivato** es un programa aparte, con todo lo de este plan.
- **La última** es la cerradura entera. Recibe la línea `409 491`, contesta `#~.` y espera otra.
:::

:::regla
`main` decide. Las funciones trabajan y contestan.
:::

:::escribano
Empezaré por `src/main.rs`. Lo que usted no dé de alta con `mod`, para mí no existe.
:::

:::cuaderno
`env::args()` da lo que se escribe al llamar al programa, y el primero es él. `read_to_string` y `env::var` dan un `Result`. `eprintln!` va por la salida de error, y `exit(1)` dice que algo ha fallado.
:::
