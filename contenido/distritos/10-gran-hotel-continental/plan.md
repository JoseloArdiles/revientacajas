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

:::visual G11-el-estante

Como el estante cambia, la variable lleva `mut`.

Si ya sabes qué va dentro, `vec!` lo da lleno:

```rust fragmento
let pesos: Vec<i32> = vec![12, 30, 7];
```

En su tipo, entre `<>` va el molde de lo que guarda. Si fueran textos, sería un `Vec<String>`.

:::pregunta R11.8

:::pantalla Leer y recorrer

Si `codigo` guarda tres números, ¿qué da `codigo[5]`? Ni «nada» ni un 0:

:::visual G11-el-hueco-que-no-existe

El Escribano no lo ve venir, y al ejecutar llega la inspectora: es un [[panico|pánico]].

[[get|`codigo.get(5)`]] pregunta sin arriesgar. Contesta con un [[option|`Option`]], el apartado de correos: `Some` si ahí hay algo, y `None` si no.

Para recorrerlo entero está `for`. Lo que cambia es qué recibe cada vuelta:

- `&v`: un pase de visita a cada hueco.
- `&mut v`: un pase de obra, para cambiar con `*` lo que hay dentro.
- `v`, a secas: lo que había en el hueco. El estante se entrega, y después ya no se puede usar.

Con el pase de obra, el cambio se queda en el estante:

:::visual G11-cambiar-en-su-sitio

:::pantalla El estante se muda

Los huecos que tiene un estante, llenos o libres, son su [[capacidad]]. `Vec::with_capacity(2)` lo pide vacío y con sitio para dos. ¿Y si llega una tercera maleta?

:::visual G11-el-estante-se-muda

No cabe, así que `push` busca otro sitio y **el estante entero se muda**.

¿Y si en ese momento alguien está mirando el primer hueco? Su pase de visita apuntaría a donde ya no hay nada. El Escribano lo corta antes, con el artículo E0502:

:::visual G11-alguien-esta-mirando

:::dialogo palanca
«¿Y si queda un hueco libre? Entonces no hay mudanza.»
:::

:::dialogo jefe
«El Escribano no mira si queda sitio. Con alguien mirando, no hay `push`.»
:::

Primero se acaba de mirar, y después se guarda.

:::pregunta R11.38

:::pantalla Pegar textos

Un `String` es una cinta de teletipo, y también crece. [[push-str|`push_str`]] le pega detrás un texto, `"bis"`. `push`, una sola letra, `'A'`.

Con `+` se pegan dos textos, pero uno de los dos no vuelve:

:::visual G11-el-mas-que-se-come-el-apodo

`+` se **queda** con la cinta de la izquierda y le pega detrás una copia de la otra, a la que solo mira. Por eso la de la izquierda tiene que ser un `String`. En `"El " + "Gato"` no lo es ninguna de las dos: artículo E0369.

[[format|`format!`]] no se queda con nada. Se escribe como `println!`, y entrega una cinta nueva:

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

:::visual G11-letras-y-casillas

`chars()` va letra por letra, y `count()` las cuenta. Usa `len()` para saber cuánto ocupa un texto, y `chars().count()` para saber cuántas letras se leen.

:::simplificado
Lo que se cuenta son `char`, y casi siempre es lo mismo. Pero una tilde puede ir suelta, detrás de su letra, y algunos emojis están hechos de varias piezas: `👍🏽` son dos `char`.
:::

:::pregunta R11.37

:::pantalla El guardarropa

:::dialogo jefe
«En el guardarropa nadie te pregunta en qué percha está tu abrigo. Enseñas el resguardo y te lo dan.»
:::

Eso es un [[hashmap|`HashMap`]]. El resguardo es la [[clave]], y el abrigo, el [[valor-de-un-mapa|valor]]. No viene puesto: se trae con `use std::collections::HashMap;`. Así se usa:

:::visual G11-el-guardarropa

- `insert(8, "abrigo")` cuelga una pareja. Si el 8 ya estaba, cambia el abrigo.
- `get(&8)` solo mira el resguardo, y por eso lleva `&`. Un texto entre comillas ya es un pase: `get("Gato")`. Da un `Option`, no el abrigo: a lo mejor no hay ninguno.
- `contains_key(&8)` dice si está, con `true` o `false`.

Lo que guardas se queda dentro. Un `String` entrega su llave, igual aquí que en el `push` de un `Vec`:

:::visual G11-el-abrigo-se-queda-dentro

:::pantalla Una cuenta en cada percha

En el libro de huéspedes, cada uno firma con su inicial. ¿Cuántas veces sale cada una? Para contarlas está [[entry|`entry`]]:

:::visual G11-contar-por-apodo

`entry(inicial)` busca la percha. `or_insert(0)` cuelga una con un 0 **solo si no estaba**: si ya estaba, no la toca. Y da un pase de obra para el abrigo. Por eso la línea empieza por `*`.

Falta un detalle: las perchas no están en ningún orden. Estas guardan cuántas camas tiene cada habitación. Son las mismas, en dos ejecuciones:

:::visual G11-sin-orden

No van como se colgaron, ni de menor a mayor, ni como ayer. Si necesitas un orden, pasa las claves a un `Vec` y ordénalo con `sort()`.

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
