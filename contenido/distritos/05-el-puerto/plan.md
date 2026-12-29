+++
titulo = "Una llave, un dueño"
personaje = "jefe"
libro = ["4.1"]
minutos = 10
sin_chuleta = ["R05.8", "R05.10"]
+++

:::pantalla El mostrador y la consigna

:::dialogo jefe
«En el Puerto, cada taquilla tiene una sola llave. Una. Ni copias ni duplicados de feria.»
:::

Un programa guarda sus valores en dos sitios. El mostrador es la [[pila]]: cada función pone encima su bandeja y la retira al terminar. Ahí va lo que ocupa siempre lo mismo. La consigna es el [[monticulo|montículo]]: taquillas a medida, para lo que puede crecer.

:::facil
Un programa guarda sus valores en 2 sitios:

- El mostrador es la [[pila]]. Cada función pone ahí su bandeja y la retira al terminar.
- La consigna es el [[monticulo|montículo]]. Ahí hay taquillas: trozos de memoria a medida.

En la bandeja va lo que ocupa siempre lo mismo.
En una taquilla va lo que puede crecer.
:::

:::visual G05-mostrador-y-consigna

Un `Vec`, una lista que puede crecer, se reparte igual: los números van a un estante de la consigna y la llave, a la bandeja. Un array no crece, así que va entero en la bandeja.

Prueba a cargar el furgón:

:::facil
Un `Vec` es una lista que puede crecer. Usa los 2 sitios:

- Los números van a una taquilla.
- La llave va a la bandeja. Sirve para abrir la taquilla.

Un array no crece. Por eso va entero en la bandeja.

Ahora carga tú el furgón:
:::

:::visual M1-carga-del-furgon

:::pantalla Un texto que puede crecer

Un texto entre comillas, como `"Muelle 3"`, es un [[literal]]: viene escrito en el programa y no cambia. Su tipo es `&str`.

Para un texto que pueda crecer está `String`. `String::from` encarga una taquilla y copia dentro las letras. Si la variable lleva `mut`, `push_str` añade más:

:::facil
`"Muelle 3"` es un [[literal]]: un texto escrito en el programa.
Un literal no cambia. Su tipo es `&str`.

Un `String` es un texto que puede crecer.
`String::from` encarga una taquilla y copia dentro las letras.
`push_str` añade más letras. Para eso, la variable tiene que llevar `mut`:
:::

:::visual G05-la-taquilla-que-crece

`String` no es «el largo» ni `&str`, «el corto». La diferencia es de quién son las letras. Un `String` tiene las suyas, en su taquilla. Un `&str` mira unas letras que están en otro sitio. De momento basta con reconocerlo: se ve despacio en la próxima parada.

:::facil
Un `String` y un `&str` no se diferencian por su tamaño.
Se diferencian por el dueño de las letras:

- Un `String` tiene las suyas, en su taquilla.
- Un `&str` mira unas letras que están en otro sitio.

De momento, basta con reconocerlos.
En la próxima parada los verás despacio.
:::

:::pregunta R05.7

:::pantalla Tres reglas

:::dialogo reme
«Con dos llaves, la taquilla se vaciaría dos veces. Y a la segunda, lo de dentro ya podría ser de otro.»
:::

Por eso Rust tiene la [[propiedad]]. Son tres reglas:

- Cada valor tiene un dueño: la variable que guarda su llave.
- Solo hay un dueño a la vez.
- Cuando el dueño se va, el valor se va con él: su taquilla se vacía.

Entonces, ¿qué hace un `=` con un `String`? No copia las letras. Entrega la llave. Eso es [[mover]]:

:::facil
Para evitarlo, Rust tiene la [[propiedad]].
Son 3 reglas:

- Cada valor tiene un dueño: la variable que tiene su llave.
- Solo hay un dueño a la vez.
- Cuando el dueño desaparece, su taquilla se vacía.

¿Qué hace un signo `=` con un `String`?
No copia las letras. Entrega la llave a la otra variable.
La llave es el permiso para usar el valor.
Eso se llama [[mover]]:
:::

:::visual G05-mover-string

En la consigna no se copia ni se borra nada. Y `botin` no queda «vacío»: no se puede volver a leer. El Escribano lo comprueba antes de que el programa arranque.

:::facil
Las letras siguen igual, en la misma taquilla.
Pero `botin` ya no tiene la llave, y no se puede leer.
El Escribano (el compilador) lo comprueba antes de que el programa empiece.
:::

:::pantalla Fotocopias y taquillas gemelas

Con los números no hay nada que entregar: `let copia = sacos;` hace una fotocopia, y valen las dos. Pasa con todos los tipos [[copy|Copy]]: enteros, decimales, `bool`, `char` y las tuplas hechas solo con ellos.

:::facil
Los números no tienen llave.
`let copia = sacos;` hace una fotocopia: copia el número.
Después puedes usar las 2 variables.

Lo mismo pasa con todos los tipos [[copy|Copy]]:

- Los enteros y los decimales.
- `bool` y `char`.
- Las tuplas hechas solo con esos tipos.
:::

:::visual G05-copias-de-bolsillo

No depende de lo que ocupen: son los tipos que Rust sabe que puede copiar tal cual, sin peligro.

Un `String` no se fotocopia. Si de verdad hacen falta dos, se [[clonar|clona]]:

:::facil
El tamaño no importa.
Son los tipos que Rust puede copiar sin peligro.

Un `String` no se copia con un `=`.
Si necesitas 2 textos, lo [[clonar|clonas]]:
:::

:::visual G05-clonar

`.clone()` no duplica la llave: encarga una taquilla gemela, con la suya. Cuesta tiempo y memoria, y por eso Rust nunca lo hace por su cuenta.

:::facil
`.clone()` encarga una taquilla gemela: otra memoria, con las mismas letras y su propia llave.
Clonar cuesta tiempo y memoria.
Por eso Rust solo clona cuando lo pides.
:::

:::pregunta R05.4

:::pantalla La hora del cierre

:::dialogo jefe
«Cuando el dueño se va, la taquilla se vacía. Sola. Sin que nadie pase a recoger.»
:::

¿Y cuándo se va? Una variable dura hasta la `}` de su bloque: es su [[ambito|ámbito]]. Al llegar ahí, si tiene una llave, su taquilla se vacía. A eso se le llama [[liberar]] la memoria.

En otros lenguajes hay que acordarse de pedirlo, o esperar a que alguien pase a limpiar. En Rust tiene su sitio fijo: esa `}`. Aunque la variable se usara por última vez mucho antes.

Si se van varias a la vez, se recoge del revés:

:::facil
¿Cuándo se va el dueño? En la `}` que cierra su bloque.
La parte del programa donde existe una variable es su [[ambito|ámbito]].
Si la variable tiene una llave, en esa `}` se vacía su taquilla.
Eso se llama [[liberar]] la memoria.

En otros lenguajes, lo pides tú o se hace más tarde.
En Rust ocurre en esa `}`.
Da igual que la variable se usara por última vez mucho antes.

Si varias variables se van en la misma `}`, la última creada se va primero:
:::

:::visual G05-la-hora-del-cierre

Quien entregó su llave no vacía nada. Así, cada taquilla se vacía una vez, ni más ni menos.

:::facil
Una variable que entregó su llave ya no tiene taquilla que vaciar.
Así, cada taquilla se vacía una sola vez.
:::

:::pantalla La llave en la ventanilla

:::dialogo jefe
«Si le das la llave a otro, la taquilla ya no es tuya. Puedes acordarte del número, pero no abrirla.»
:::

En la Calle de los Oficios, los números entraban fotocopiados en los talleres. Un `String` entra con su llave:

:::facil
En la Calle de los Oficios, las funciones recibían números. Los números entran copiados.
Un `String` entra en la función con su llave:
:::

:::visual G05-la-llave-en-la-ventanilla

Llamar a `embarcar(caja)` mueve la llave, igual que un `=`. El dueño nuevo es el parámetro, y se va cuando la función termina. Si después `main` quiere leer `caja`, no compila: es el artículo E0382 de antes.

`println!` es distinto: solo mira. Después de imprimir, la llave sigue en su sitio.

:::facil
Llamar a `embarcar(caja)` mueve la llave, igual que un `=`.
El dueño nuevo es el parámetro. Se va cuando la función termina.
Si después `main` quiere leer `caja`, el programa no compila.
Es el artículo E0382.

`println!` es distinto: solo mira el valor.
Después de imprimir, la variable sigue teniendo su llave.
:::

:::pregunta R05.9

:::pantalla Llave de ida y vuelta

Si quieres recuperar la llave, la función tiene que devolverla. Se hace como siempre: el tipo detrás de `->` y el valor en la última línea, sin `;`.

:::facil
Para recuperar la llave, la función tiene que devolverla.
Se hace como siempre:

- El tipo va detrás de `->`.
- El valor va en la última línea, sin `;`.
:::

:::visual G05-llave-de-ida-y-vuelta

Devolver también es mover. La llave vuelve a `main`, y su dueño es quien guarda el resultado.

¿Y si la función tiene otra cosa que entregar? Las dos vuelven juntas, en una tupla:

:::facil
Devolver también es mover.
La llave vuelve a `main`.
Su dueño es la variable que guarda el resultado.

Una función puede devolver la llave y otra cosa.
Las 2 vuelven juntas en una tupla.
La tupla es como un estuche con varias piezas:
:::

:::visual G05-la-llave-en-el-estuche

El estuche también se puede abrir al recibirlo: `let (carga, letras) = medir(carga);` pone cada pieza en su variable.

Tanto ir y venir cansa. En la próxima parada, el Archivo Municipal, se aprende a dejar mirar una taquilla sin entregar la llave.

:::facil
Puedes abrir la tupla al recibirla: `let (carga, letras) = medir(carga);`.
Así, cada pieza queda en su variable.

Entregar la llave y recuperarla cansa.
La próxima parada es el Archivo Municipal.
Allí aprenderás a dejar mirar un valor sin entregar su llave.
:::

:::pantalla El plan de esta noche

Esta noche hay carga de contrabando en el muelle. Una parte embarca y la otra se queda, sellada.

:::facil
Esta noche hay carga de contrabando en el muelle.
Una parte sube al barco.
La otra se queda en el muelle, sellada.
:::

:::dialogo jefe
«En cada línea, la misma pregunta: ¿quién tiene la llave?»
:::

```rust salida
fn main() {
    let carga = String::from("relojes");
    let gemela = carga.clone(); // otra taquilla
    let carga = sellar(carga); // va y vuelve
    embarcar(gemela); // esta no vuelve
    println!("En el muelle: {carga}");
}

fn sellar(mut bulto: String) -> String {
    bulto.push_str(" [sellado]");
    bulto
}

fn embarcar(bulto: String) {
    println!("A bordo: {bulto}");
}
```

```text
A bordo: relojes
En el muelle: relojes [sellado]
```

El `mut` está en el parámetro: quien tiene la llave decide si cambia lo de dentro.

:::facil
El `mut` está en el parámetro de `sellar`.
Quien tiene la llave decide si el valor puede cambiar.
:::

:::regla
Una llave, un dueño. Si la entregas, ya no abres.
:::

:::escribano
Esta noche vigilaré una sola cosa: que nadie intente abrir con una llave que ya entregó. Es mi artículo E0382.
:::

:::cuaderno
Un `String` guarda las letras en la consigna y la llave en la bandeja. `=` y las funciones mueven la llave. Los tipos `Copy` se fotocopian. `.clone()` encarga una taquilla gemela. En la `}` se vacía.
:::
