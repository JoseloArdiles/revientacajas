+++
titulo = "La oficina de apartados"
personaje = "jefe"
libro = ["3.1"]
minutos = 8
sin_chuleta = ["R01.12", "R01.15"]
+++

:::pantalla Un casillero con etiqueta

:::dialogo jefe
«Esta noche, la oficina de apartados del barrio. Cada casillero tiene una etiqueta y algo dentro.»
:::

En Rust, eso es una [[variable]]: un nombre que guarda un valor. Se crea con `let`.

:::facil
El casillero es una [[variable]], y la etiqueta es su nombre.
Una variable guarda un valor. Se crea con `let`.
:::

```rust salida
fn main() {
    let botin = 10;
    println!("Llevo {botin} monedas");
}
```

```text
Llevo 10 monedas
```

- `let` pide un casillero nuevo.
- `botin` es la etiqueta. Va en minúsculas y sin tildes; si tiene varias palabras, se unen con `_`: `botin_total`.
- `=` significa «guarda esto aquí».
- `{botin}`, dentro del texto, enseña lo que hay guardado.

:::facil
- `let` crea una variable nueva.
- `botin` es su nombre. Va en minúsculas y sin tildes.
- Si el nombre tiene varias palabras, se unen con `_`: `botin_total`.
- `=` significa «guarda esto aquí».
- `{botin}`, dentro del texto, enseña el valor guardado.
:::

:::pregunta R01.9

:::pantalla Lacrado o con tapa

:::dialogo jefe
«Los casilleros de Ferrán salen lacrados: lo que metes, se queda. Si quieres poder cambiarlo, pide uno con tapa.»
:::

La tapa se pide con `mut`, de [[mutable]]: que puede cambiar.

:::facil
Un casillero lacrado es una variable que no puede cambiar.
Un casillero con tapa es una variable que sí puede cambiar.
La tapa se pide con `mut`, de [[mutable]]: que puede cambiar.
:::

```rust salida
fn main() {
    let mut intentos = 3;
    intentos = intentos - 1;
    println!("Quedan {intentos}");
}
```

```text
Quedan 2
```

La línea 3 se lee de derecha a izquierda: primero se calcula `intentos - 1` y después se guarda el resultado. Para lo mismo hay una forma corta: `intentos -= 1;`. Y para sumar, `+=`.

:::facil
La línea 3 se lee de derecha a izquierda:

1. Calcula `intentos - 1`.
2. Guarda el resultado en `intentos`.

Hay una forma corta de escribir lo mismo: `intentos -= 1;`.
Para sumar, la forma corta es `+=`.
:::

:::pantalla Cuando el lacre no cede

Sin `mut`, el mismo programa no pasa de la mesa del Escribano:

:::facil
Este es el mismo programa, pero sin `mut`.
El Escribano es el compilador, y no lo acepta:
:::

```rust no-compila E0384@3
fn main() {
    let intentos = 3;
    intentos = intentos - 1;
    println!("Quedan {intentos}");
}
```

Parece una molestia y es una ayuda: si algo cambia, lo ves escrito. Lo que no lleva `mut` no te va a dar sorpresas.

:::facil
Esta regla te ayuda a leer el código.
Si una variable lleva `mut`, sabes que puede cambiar.
Si no lleva `mut`, sabes que su valor es siempre el mismo.
:::

:::pregunta R01.1

:::pantalla La misma etiqueta, otro casillero

:::dialogo jefe
«Hay otra manera de empezar de nuevo sin romper ningún lacre: poner otro casillero delante.»
:::

Otro `let` con el mismo nombre crea un casillero **nuevo**, que tapa al anterior. El de antes no cambia: sigue detrás. A esto se le llama [[sombrear]].

:::facil
Otro `let` con el mismo nombre crea una variable **nueva**.
La nueva tapa a la anterior.
La anterior no cambia: sigue detrás.
A esto se le llama [[sombrear]].
:::

:::visual G01-los-casilleros-del-barrio

Fíjate en las líneas 7 a 10: lo que se crea dentro de un bloque `{ }` desaparece al cerrar la llave. Ese rato en el que existe es su [[ambito|ámbito]].

:::facil
Mira las líneas 7 a 10 de la lámina.
Un bloque es lo que va entre `{` y `}`.
Lo que se crea dentro de un bloque desaparece cuando el bloque se cierra.
La parte del programa donde existe una variable es su [[ambito|ámbito]].
:::

:::pantalla Grabado en la placa

Hay valores que no cambian nunca y que conoce todo el programa. Para eso están las constantes:

:::facil
Algunos valores no cambian nunca, y los conoce todo el programa.
Son las constantes. Una constante es como un número grabado en una placa:
:::

```rust salida
const CASILLEROS: u32 = 40;

fn main() {
    println!("Hay {CASILLEROS} casilleros");
}
```

```text
Hay 40 casilleros
```

Una [[constante]] se escribe en mayúsculas, puede ir fuera de `main` y lleva siempre su [[tipo]] escrito. `u32` es un número entero sin signo: 0, 1, 2... Los tipos se ven despacio en la próxima parada.

:::facil
Una [[constante]] tiene 3 reglas:

- Su nombre va en mayúsculas.
- Puede ir fuera de `main`.
- Siempre lleva escrito su [[tipo]]: la clase de valor que guarda.

`u32` es un número entero sin signo: 0, 1, 2...
En la próxima parada verás los tipos despacio.
:::

:::visual G01-grabado-en-la-placa

:::pantalla El plan de esta noche

:::dialogo jefe
«Antes de tocar nada, léelo entero. Dos casilleros, y uno de ellos cambia de manos.»
:::

```rust salida
fn main() {
    let cerrojos = 3; // lacrado: no cambia
    let mut intentos = 0; // con tapa: puede cambiar
    intentos += 1;
    let cerrojos = cerrojos * 2; // la misma etiqueta, delante
    println!("Cerrojos: {cerrojos}. Intentos: {intentos}.");
}
```

```text
Cerrojos: 6. Intentos: 1.
```

:::regla
Todo casillero nace lacrado. Para cambiarlo, pide la tapa con `mut`.
:::

:::escribano
Vigilaré que nadie escriba en un casillero lacrado. Si lo intenta, le entregaré mi artículo E0384.
:::

:::cuaderno
`let` crea una variable y `mut` deja que cambie. Otro `let` con el mismo nombre no la cambia: pone una nueva delante, hasta que se cierra su bloque.
:::
