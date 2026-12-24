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

:::visual G04-la-aguja

Se toma **una** sola, la primera que se cumple. El `else` es para cuando no se cumple ninguna. Si no hace falta, no se pone.

En otros lenguajes, la condición puede ser un número. Aquí tiene que ser un `bool`:

:::visual G04-el-semaforo-en-gris

:::pantalla Preguntas de sí o no

Para preguntar se compara:

- `==` pregunta si son iguales y `!=`, si son distintos.
- `<` y `>` son menor y mayor.
- `<=` y `>=` son lo mismo, pero también se cumplen con dos números iguales.

Ojo con el doble igual: `=` guarda y `==` pregunta.

Dos preguntas se pueden unir. `&&` es «y»: se tienen que cumplir las dos. `||` es «o»: basta con una. Y `!` le da la vuelta a la respuesta.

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

:::pregunta R04.9

:::pantalla Un desvío que entrega algo

En la Calle de los Oficios, un bloque `{ }` valía lo que su última línea sin `;`. Cada [[rama]] de un `if` es un bloque. Así que un `if` también puede ir detrás de un `=`:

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

:::visual G04-dos-vias-y-dos-moldes

La segunda: aquí el `else` sí es obligatorio. Sin él, a la variable podría no llegarle nada.

:::visual G04-una-via-sin-paquete

:::pantalla La vía circular

:::dialogo jefe
«El Palanca encontró la palanca de arrancar. La de frenar está al lado, y pone “freno”. No llegó a leerlo.»
:::

Para repetir algo hay tres [[bucle|bucles]]. El primero es `loop`: una vía circular, sin final. Cada pasada es una [[vuelta]], y solo se sale con `break`, la palanca de freno.

`break` puede llevar un valor detrás. Entonces, ese es el valor del `loop`:

:::visual G04-la-palanca-de-freno

Un `loop` sin `break` también compila: el Escribano no lo ve como un error. En una terminal, un programa que no para se corta con Ctrl + C.

:::pregunta R04.10

:::pantalla Vueltas con condición

Con `while`, la aguja va en la entrada del circuito. Se repite **mientras** se cumpla la condición:

:::visual G04-mirar-antes-de-cada-vuelta

La condición se mira antes de cada vuelta, nunca en mitad de una. Si la primera vez ya da `false`, lo de dentro no se hace.

Dentro tiene que cambiar algo de lo que pregunta la condición. Es el despiste de siempre: falta la línea que resta, la aguja se queda en verde y el tranvía no para.

`while` acaba solo y no entrega ningún valor. Eso es cosa de `loop`.

:::pantalla De parada en parada

Con `for`, las paradas se saben antes de salir. Se le da un [[rango]] de números:

:::visual G04-las-paradas-del-for

`1..4` se queda en el 3; `1..=4` llega al 4. Un rango solo cuenta hacia arriba: `4..1` está vacío. Para ir hacia atrás, se le da la vuelta con `.rev()`.

También recorre un [[array]]. Va pieza por pieza, sin pedir posiciones, y por eso no se puede salir de él:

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

:::visual G04-saltarse-una-vuelta

Un bucle puede llevar otro dentro. Ahí, `break` y `continue` hablan del más cercano: el de dentro. Para hablar del de fuera se le pone nombre, con una [[etiqueta-de-bucle|etiqueta]]:

:::visual G04-frenar-los-dos-circuitos

La etiqueta lleva una comilla delante, y solo una. Se escribe donde empieza el bucle, con dos puntos, y detrás del `break`, sin ellos.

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
