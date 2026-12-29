+++
titulo = "Un resguardo para cada maleta"
personaje = "jefe"
libro = ["8.1", "8.2", "8.3"]
minutos = 10
sin_chuleta = ["R11.9", "R11.10"]
+++

:::pantalla El estante que crece

:::dialogo jefe
«En un hotel nunca se sabe cuántas maletas van a llegar. Por eso el estante de la consigna puede crecer.»
:::

Un [[array]] tiene los huecos contados. Un [[vec|`Vec`]] no: es un estante extensible. Sus huecos van seguidos, se numeran desde el 0 y guardan todos lo mismo: o números, o textos.

`Vec::new()` lo da vacío. [[push|`push`]] guarda algo en el siguiente hueco, siempre **al final**, y `len()` dice cuántos hay ocupados:

:::facil
Un [[array]] tiene un número fijo de huecos. No crece.
Un [[vec|`Vec`]] sí puede crecer. Es como un estante extensible:

- Sus huecos van seguidos y se numeran desde el 0.
- Todos guardan lo mismo: o números, o textos.

`Vec::new()` crea un `Vec` vacío.
[[push|`push`]] guarda algo en el hueco siguiente, siempre **al final**.
`len()` dice cuántos huecos están ocupados:
:::

:::visual G11-el-estante

Como el estante cambia, la variable lleva `mut`.

Si ya sabes qué va dentro, `vec!` lo da lleno:

:::facil
El estante cambia. Por eso la variable lleva `mut`.

Si ya sabes qué va dentro, usa `vec!`:
:::

```rust fragmento
let pesos: Vec<i32> = vec![12, 30, 7];
```

En su tipo, entre `<>` va el molde de lo que guarda. Si fueran textos, sería un `Vec<String>`.

:::facil
Entre `<>` va el tipo de lo que guarda: aquí, `i32`.
Con textos, el tipo es `Vec<String>`.
:::

:::pregunta R11.8

:::pantalla Leer y recorrer

Si `codigo` guarda tres números, ¿qué da `codigo[5]`? Ni «nada» ni un 0:

:::facil
`codigo` guarda 3 números. ¿Qué da `codigo[5]`? No da un 0:
:::

:::visual G11-el-hueco-que-no-existe

El Escribano no lo ve venir, y al ejecutar llega la inspectora: es un [[panico|pánico]].

[[get|`codigo.get(5)`]] pregunta sin arriesgar. Contesta con un [[option|`Option`]], el apartado de correos: `Some` si ahí hay algo, y `None` si no.

Para recorrerlo entero está `for`. Lo que cambia es qué recibe cada vuelta:

- `&v`: un pase de visita a cada hueco.
- `&mut v`: un pase de obra, para cambiar con `*` lo que hay dentro.
- `v`, a secas: lo que había en el hueco. El estante se entrega, y después ya no se puede usar.

Con el pase de obra, el cambio se queda en el estante:

:::facil
El Escribano (el compilador) no avisa.
Al ejecutar, llega la inspectora: es un [[panico|pánico]], y el programa se para.

[[get|`codigo.get(5)`]] pregunta sin peligro. Da un [[option|`Option`]]:

- `Some`, si en ese hueco hay algo.
- `None`, si no hay nada.

`for` recorre la lista entera. Cada vuelta recibe una de estas cosas:

- `&v`: un pase de visita, el permiso para mirar un hueco.
- `&mut v`: un pase de obra, el permiso para cambiarlo con `*`.
- `v`, a secas: el valor del hueco. La lista se entrega, y después ya no la puedes usar.

Con el pase de obra, el cambio se queda en la lista:
:::

:::visual G11-cambiar-en-su-sitio

:::pantalla El estante se muda

Los huecos que tiene un estante, llenos o libres, son su [[capacidad]]. `Vec::with_capacity(2)` lo pide vacío y con sitio para dos. ¿Y si llega una tercera maleta?

:::facil
Los huecos de un estante, llenos o libres, son su [[capacidad]].
`Vec::with_capacity(2)` crea un `Vec` vacío con sitio para 2 cosas.
¿Y si llega la tercera maleta?
:::

:::visual G11-el-estante-se-muda

No cabe, así que `push` busca otro sitio y **el estante entero se muda**.

¿Y si en ese momento alguien está mirando el primer hueco? Su pase de visita apuntaría a donde ya no hay nada. El Escribano lo corta antes, con el artículo E0502:

:::facil
No cabe. `push` busca otro sitio, y **el estante entero se muda**.
Los valores pasan a otro lugar de la memoria.

¿Y si alguien está mirando el hueco 0?
Su pase de visita señalaría un lugar donde ya no hay nada.
El Escribano no lo permite. Es el artículo E0502:
:::

:::visual G11-alguien-esta-mirando

:::dialogo palanca
«¿Y si queda un hueco libre? Entonces no hay mudanza.»
:::

:::dialogo jefe
«El Escribano no mira si queda sitio. Con alguien mirando, no hay `push`.»
:::

Primero se acaba de mirar, y después se guarda.

:::facil
Primero acaba de mirar. Después, guarda.
:::

:::pregunta R11.38

:::pantalla Pegar textos

Un `String` es una cinta de teletipo, y también crece. [[push-str|`push_str`]] le pega detrás un texto, `"bis"`. `push`, una sola letra, `'A'`.

Con `+` se pegan dos textos, pero uno de los dos no vuelve:

:::facil
Un `String` es un texto que puede crecer, como una cinta de teletipo.

- [[push-str|`push_str`]] pega un texto detrás: `"bis"`.
- `push` pega 1 sola letra: `'A'`.

`+` pega 2 textos, pero uno de los 2 no vuelve:
:::

:::visual G11-el-mas-que-se-come-el-apodo

`+` se **queda** con la cinta de la izquierda y le pega detrás una copia de la otra, a la que solo mira. Por eso la de la izquierda tiene que ser un `String`. En `"El " + "Gato"` no lo es ninguna de las dos: artículo E0369.

[[format|`format!`]] no se queda con nada. Se escribe como `println!`, y entrega una cinta nueva:

:::facil
`+` se **queda** con el texto de la izquierda.
Al de la derecha solo lo mira, y pega detrás una copia.

El de la izquierda tiene que ser un `String`.
En `"El " + "Gato"` no hay ninguno. Es el artículo E0369.

[[format|`format!`]] no se queda con nada.
Se escribe como `println!` y entrega un texto nuevo:
:::

```rust salida
fn main() {
    let nombre = String::from("Gato");
    let completo = format!("El {nombre}");
    println!("{completo} ({nombre})");
}
```

```text
El Gato (Gato)
```

:::pregunta R11.19

:::pantalla Casillas y letras

:::dialogo palanca
«He contado las letras de “piñón” con los dedos y salen cinco. `len()` dice que siete.»
:::

:::dialogo reme
«Tus dedos cuentan letras. `len()` cuenta casillas.»
:::

Cada casilla de la cinta es un [[byte]]. Ya lo viste en el Archivo Municipal: en [[utf-8|UTF-8]], la `ñ` y las vocales con tilde ocupan dos.

Las dos cuentas, con la misma cinta:

:::facil
Un texto ocupa casillas. Cada casilla es un [[byte]].
Ya lo viste en el Archivo Municipal: en [[utf-8|UTF-8]], la `ñ` y las vocales con tilde ocupan 2.

Aquí están las 2 cuentas del mismo texto:
:::

:::visual G11-letras-y-casillas

`chars()` va letra por letra, y `count()` las cuenta. Usa `len()` para saber cuánto ocupa un texto, y `chars().count()` para saber cuántas letras se leen.

:::facil
- `len()` cuenta las casillas. Dice cuánto ocupa un texto.
- `chars().count()` cuenta las letras. `chars()` las da una a una, y `count()` las cuenta.
:::

:::simplificado
Lo que se cuenta son `char`, y casi siempre es lo mismo. Pero una tilde puede ir suelta, detrás de su letra, y algunos emojis están hechos de varias piezas: `👍🏽` son dos `char`.
:::

:::pregunta R11.37

:::pantalla El guardarropa

:::dialogo jefe
«En el guardarropa nadie te pregunta en qué percha está tu abrigo. Enseñas el resguardo y te lo dan.»
:::

Eso es un [[hashmap|`HashMap`]]. El resguardo es la [[clave]], y el abrigo, el [[valor-de-un-mapa|valor]]. No viene puesto: se trae con `use std::collections::HashMap;`. Así se usa:

:::facil
El guardarropa es un [[hashmap|`HashMap`]]:

- El resguardo es la [[clave]].
- El abrigo es el [[valor-de-un-mapa|valor]].

Para usarlo, escribe antes `use std::collections::HashMap;`. Así funciona:
:::

:::visual G11-el-guardarropa

- `insert(8, "abrigo")` cuelga una pareja. Si el 8 ya estaba, cambia el abrigo.
- `get(&8)` solo mira el resguardo, y por eso lleva `&`. Un texto entre comillas ya es un pase: `get("Gato")`. Da un `Option`, no el abrigo: a lo mejor no hay ninguno.
- `contains_key(&8)` dice si está, con `true` o `false`.

Lo que guardas se queda dentro. Un `String` entrega su llave, igual aquí que en el `push` de un `Vec`:

:::facil
- `insert(8, "abrigo")` guarda una pareja. Si el 8 ya está, cambia el abrigo.
- `get(&8)` busca la clave 8. Solo la mira, y por eso lleva `&`.
- `contains_key(&8)` dice si la clave está: `true` o `false`.

`get` da un `Option`, porque la clave puede faltar.
Un texto entre comillas ya es un pase, y va sin `&`: `get("Gato")`.

Lo que guardas se queda dentro.
Un `String` entrega su llave, el permiso para usarlo. Igual que en el `push` de un `Vec`:
:::

:::visual G11-el-abrigo-se-queda-dentro

:::pantalla Una cuenta en cada percha

En el libro de huéspedes, cada uno firma con su inicial. ¿Cuántas veces sale cada una? Para contarlas está [[entry|`entry`]]:

:::facil
En el libro de huéspedes, cada persona firma con su inicial.
¿Cuántas veces sale cada inicial? Para contarlas está [[entry|`entry`]]:
:::

:::visual G11-contar-por-apodo

`entry(inicial)` busca la percha. `or_insert(0)` cuelga una con un 0 **solo si no estaba**: si ya estaba, no la toca. Y da un pase de obra para el abrigo. Por eso la línea empieza por `*`.

Falta un detalle: las perchas no están en ningún orden. Estas guardan cuántas camas tiene cada habitación. Son las mismas, en dos ejecuciones:

:::facil
- `entry(inicial)` busca la percha: el sitio de esa clave.
- `or_insert(0)` pone un 0 **solo si la clave no estaba**.

`or_insert` da un pase de obra, el permiso para cambiar el número.
Por eso la línea empieza por `*`.

Un `HashMap` no tiene orden.
Este guarda cuántas camas tiene cada habitación. Es el mismo en 2 ejecuciones:
:::

:::visual G11-sin-orden

No van como se colgaron, ni de menor a mayor, ni como ayer. Si necesitas un orden, pasa las claves a un `Vec` y ordénalo con `sort()`.

:::facil
El orden puede cambiar cada vez.
No es el de llegada, ni va de menor a mayor.
Si necesitas un orden, pasa las claves a un `Vec` y ordénalo con `sort()`.
:::

:::dialogo palanca
«¿Y entonces cómo encuentro lo mío?»
:::

:::dialogo reme
«Con el resguardo. Para eso te lo dan.»
:::

:::pantalla El plan de esta noche

Esta noche, la llave del director. Está en el guardarropa, en un bolsillo de su abrigo, con el resguardo número 8.

:::dialogo jefe
«Se coge la llave y se cuelga el abrigo donde estaba. Lo demás no es nuestro.»
:::

```rust salida
use std::collections::HashMap;

fn main() {
    let mut perchas = HashMap::new();
    perchas.insert(3, String::from("bombín"));
    perchas.insert(8, String::from("abrigo del director"));

    let mut bolsillo = vec!["pañuelo", "reloj"];
    bolsillo.push("llave");

    if let Some(prenda) = perchas.get(&8) {
        println!("{prenda}: {} cosas", bolsillo.len());
        println!("La última: {}", bolsillo[2]);
    }
}
```

```text
abrigo del director: 3 cosas
La última: llave
```

:::regla
Pregunta con `get`, y no cuentes con el orden de un `HashMap`.
:::

:::escribano
Esta noche vigilaré los estantes. Si hace `push` con alguien mirando, artículo E0502. Si suma dos textos y ninguno es un `String`, E0369. Y si pide un hueco que no existe, llegará la inspectora.
:::

:::cuaderno
Un `Vec` crece, y puede mudarse. `[i]` entra en pánico; `get` da un `Option`. `+` se queda con el `String` de la izquierda; `format!`, con nada. `len()` cuenta bytes. Un `HashMap` busca por clave y no tiene orden.
:::
