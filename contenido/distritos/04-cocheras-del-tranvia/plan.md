+++
titulo = "Las vías de las cocheras"
personaje = "jefe"
libro = ["3.5", "2"]
minutos = 10
sin_chuleta = ["R04.8", "R04.11"]
+++

:::pantalla La aguja de desvío

:::dialogo jefe
«Un tranvía no decide por dónde va. Lo deciden las agujas, y se ponen antes de que salga.»
:::

Ya has visto `if` de pasada, para salir antes de una función. Es una aguja con un semáforo: su [[condicion|condición]] da `true` o `false`, y con eso el programa toma una vía u otra.

:::facil
Un `if` elige por dónde sigue el programa.
Es como una aguja en la vía del tranvía.

Su [[condicion|condición]] es una pregunta.
Da `true` (sí) o `false` (no).
Según la respuesta, el programa va por un camino o por otro.
:::

:::visual G04-la-aguja

Se toma **una** sola, la primera que se cumple. El `else` es para cuando no se cumple ninguna. Si no hace falta, no se pone.

En otros lenguajes, la condición puede ser un número. Aquí tiene que ser un `bool`:

:::facil
El programa toma **un solo** camino: el primero que se cumple.
El `else` es para cuando no se cumple ninguno.
Si no hace falta, no se pone.

La condición tiene que ser un `bool`.
En Rust, un número no vale:
:::

:::visual G04-el-semaforo-en-gris

:::pantalla Preguntas de sí o no

Para preguntar se compara:

- `==` pregunta si son iguales y `!=`, si son distintos.
- `<` y `>` son menor y mayor.
- `<=` y `>=` son lo mismo, pero también se cumplen con dos números iguales.

Ojo con el doble igual: `=` guarda y `==` pregunta.

Dos preguntas se pueden unir. `&&` es «y»: se tienen que cumplir las dos. `||` es «o»: basta con una. Y `!` le da la vuelta a la respuesta.

:::facil
Para preguntar se comparan 2 valores:

- `==` pregunta si son iguales. `!=` pregunta si son distintos.
- `<` pregunta si el primero es menor. `>` pregunta si es mayor.
- `<=` y `>=` hacen lo mismo, pero también se cumplen si son iguales.

Un solo `=` guarda un valor.
El doble, `==`, pregunta.

Dos preguntas se pueden unir:

- `&&` es «y»: se tienen que cumplir las 2.
- `||` es «o»: basta con una.

`!` le da la vuelta a la respuesta.
:::

```rust salida
fn main() {
    let llaves = 2;
    let guardia = false;
    println!("{}", llaves > 0 && !guardia);
    println!("{}", llaves == 0 || guardia);
}
```

```text
true
false
```

La primera se lee: hay llaves **y no** hay guardia.

:::facil
La línea 4 se lee así: hay llaves **y no** hay guardia.
:::

:::pregunta R04.9

:::pantalla Un desvío que entrega algo

En la Calle de los Oficios, un bloque `{ }` valía lo que su última línea sin `;`. Cada [[rama]] de un `if` es un bloque. Así que un `if` también puede ir detrás de un `=`:

:::facil
Un bloque `{ }` vale lo mismo que su última línea, si no lleva `;`.
Cada camino de un `if` es un bloque.
Se llama [[rama]].
Por eso un `if` también vale algo, y puede ir detrás de un `=`:
:::

```rust salida
fn main() {
    let alarmas = 2;
    let paso = if alarmas == 0 {
        "deprisa"
    } else {
        "con cuidado"
    };
    println!("Vamos {paso}");
}
```

```text
Vamos con cuidado
```

Hay dos condiciones. La primera: todas las ramas entregan el mismo tipo, aunque por alguna no se vaya a pasar.

:::facil
Hay 2 reglas.
La primera regla: todas las ramas entregan el mismo tipo.
También cuentan las ramas por las que el programa no va a pasar.
:::

:::visual G04-dos-vias-y-dos-moldes

La segunda: aquí el `else` sí es obligatorio. Sin él, a la variable podría no llegarle nada.

:::facil
La segunda regla: aquí el `else` es obligatorio.
Sin él, la variable puede quedarse sin valor.
:::

:::visual G04-una-via-sin-paquete

:::pantalla La vía circular

:::dialogo jefe
«El Palanca encontró la palanca de arrancar. La de frenar está al lado, y pone “freno”. No llegó a leerlo.»
:::

Para repetir algo hay tres [[bucle|bucles]]. El primero es `loop`: una vía circular, sin final. Cada pasada es una [[vuelta]], y solo se sale con `break`, la palanca de freno.

`break` puede llevar un valor detrás. Entonces, ese es el valor del `loop`:

:::facil
Un [[bucle]] repite algo.
En Rust hay 3 clases de bucle.

El primero es `loop`.
Repite sin final, como un tranvía en una vía circular.
Cada repetición es una [[vuelta]].
Para salir se usa `break`: es la palanca de freno.

`break` puede llevar un valor detrás.
Ese es el valor del `loop`:
:::

:::visual G04-la-palanca-de-freno

Un `loop` sin `break` también compila: el Escribano no lo ve como un error. En una terminal, un programa que no para se corta con Ctrl + C.

:::facil
Un `loop` sin `break` también compila.
El Escribano (el compilador) no lo ve como un error.
En una terminal, un programa que no para se corta con Ctrl + C.
:::

:::pregunta R04.10

:::pantalla Vueltas con condición

Con `while`, la aguja va en la entrada del circuito. Se repite **mientras** se cumpla la condición:

:::facil
`while` repite **mientras** se cumple una condición.
Es como una aguja en la entrada del circuito:
:::

:::visual G04-mirar-antes-de-cada-vuelta

La condición se mira antes de cada vuelta, nunca en mitad de una. Si la primera vez ya da `false`, lo de dentro no se hace.

Dentro tiene que cambiar algo de lo que pregunta la condición. Es el despiste de siempre: falta la línea que resta, la aguja se queda en verde y el tranvía no para.

`while` acaba solo y no entrega ningún valor. Eso es cosa de `loop`.

:::facil
`while` mira la condición antes de cada vuelta, nunca en mitad de una.
Si la primera vez da `false`, no hace ninguna vuelta.

Dentro del bucle tiene que cambiar algo de la condición.
Si falta esa línea, el bucle no para nunca.

`while` acaba solo y no entrega ningún valor.
De los 3 bucles, solo `loop` puede entregarlo.
:::

:::pantalla De parada en parada

Con `for`, las paradas se saben antes de salir. Se le da un [[rango]] de números:

:::facil
`for` pasa por varias cosas, una en cada vuelta.
Se sabe cuáles son antes de empezar.
Por ejemplo, los números de un [[rango]]:
:::

:::visual G04-las-paradas-del-for

`1..4` se queda en el 3; `1..=4` llega al 4. Un rango solo cuenta hacia arriba: `4..1` está vacío. Para ir hacia atrás, se le da la vuelta con `.rev()`.

También recorre un [[array]]. Va pieza por pieza, sin pedir posiciones, y por eso no se puede salir de él:

:::facil
- `1..4` acaba en el 3.
- `1..=4` acaba en el 4.
- `4..1` está vacío, porque un rango solo cuenta hacia arriba.
- `.rev()` le da la vuelta a un rango. Sirve para contar hacia atrás.

`for` también recorre un [[array]], pieza por pieza.
No se pide ninguna posición.
Por eso no se puede salir del array:
:::

```rust salida
fn main() {
    let vagones = ["correo", "carbón"];
    for vagon in vagones {
        println!("Vagón de {vagon}");
    }
}
```

```text
Vagón de correo
Vagón de carbón
```

:::pregunta R04.1

:::pantalla Saltarse una vuelta, salir de dos

A veces sobra una vuelta, y no el bucle entero. `continue` deja esa a medias y empieza la siguiente:

:::facil
A veces sobra una sola vuelta, no el bucle entero.
`continue` deja esa vuelta a medias y empieza la siguiente:
:::

:::visual G04-saltarse-una-vuelta

Un bucle puede llevar otro dentro. Ahí, `break` y `continue` hablan del más cercano: el de dentro. Para hablar del de fuera se le pone nombre, con una [[etiqueta-de-bucle|etiqueta]]:

:::facil
Un bucle puede estar dentro de otro.
Ahí, `break` y `continue` actúan sobre el más cercano: el de dentro.
Para actuar sobre el de fuera se le pone un nombre, con una [[etiqueta-de-bucle|etiqueta]]:
:::

:::visual G04-frenar-los-dos-circuitos

La etiqueta lleva una comilla delante, y solo una. Se escribe donde empieza el bucle, con dos puntos, y detrás del `break`, sin ellos.

:::facil
La etiqueta lleva una sola comilla, delante del nombre: `'vias`.
Donde empieza el bucle, lleva dos puntos detrás: `'vias:`.
En el `break` va sin los dos puntos: `break 'vias`.
:::

:::pantalla El plan de esta noche

El tranvía sigue dando vueltas. En la garita del vigilante hay una caja que contesta «más» o «menos» a cada número.

:::dialogo jefe
«En la taquilla de la Estación probabas tú. Esta vez, que pruebe el programa.»
:::

```rust salida
fn main() {
    let secreto = 37;
    let intentos = ["50", "25", "37", "40"];
    for texto in intentos {
        let intento: u32 = texto.parse().expect("número");
        if intento == secreto {
            println!("{intento}: clac");
            break;
        }
        let aviso = if intento < secreto {
            "pide más"
        } else {
            "pide menos"
        };
        println!("{intento}: {aviso}");
    }
}
```

```text
50: pide menos
25: pide más
37: clac
```

Lo que se teclea llega como texto. `parse` saca el número, y `: u32` dice de qué tipo.

:::regla
Antes de arrancar un bucle, busca su freno.
:::

:::escribano
Mis semáforos solo entienden `true` y `false`. Si me trae un número como condición, le entregaré mi artículo E0308.
:::

:::cuaderno
`if` toma la primera vía que se cumple, y puede entregar un valor. `loop` repite hasta un `break`; `while`, mientras se cumpla; `for`, pieza por pieza. `1..4` no llega al 4. `continue` salta a la vuelta siguiente.
:::
