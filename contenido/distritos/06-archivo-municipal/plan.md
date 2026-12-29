+++
titulo = "Mirar sin llevarse nada"
personaje = "jefe"
libro = ["4.2", "4.3", "8.2"]
minutos = 10
sin_chuleta = ["R06.10", "R07.9"]
+++

:::pantalla La ventanilla de consulta

:::dialogo jefe
«En el Archivo Municipal nadie se lleva un expediente. Lo pides en la ventanilla, lo miras y sigue en su sitio.»
:::

En El Puerto, si una función necesitaba un `String`, había que darle la llave. Y para recuperarla, la función tenía que devolverla.

Hay otra manera: dejar mirar sin entregar nada. Eso es [[prestar]]. Se pone un `&` delante y se da un **pase de visita**:

:::facil
En El Puerto, una función recibía el `String` con su llave.
Para recuperar la llave, la función tenía que devolverla.

Hay otra manera: dejar mirar el valor sin entregar la llave. Eso es [[prestar]].
Se pone un `&` delante, y se da un **pase de visita**: un permiso para mirar.
:::

:::visual G06-pase-de-visita

Un pase no copia nada. Es una flecha que lleva hasta el dueño, y el dueño conserva su llave. Por eso, cuando el pase ya no se usa, no hay nada que devolver.

En Rust, un pase se llama [[referencia]]. El de un `String` es de tipo `&String`.

:::facil
Un pase es una flecha que lleva hasta el dueño. El valor no se copia.
El dueño conserva su llave.
Cuando el pase ya no se usa, no hay que devolverlo.

En Rust, un pase se llama [[referencia]].
El pase de un `String` es de tipo `&String`.
:::

:::pantalla Un pase de obra

Con un `&` solo se mira. Para cambiar algo hace falta un **pase de obra**, `&mut`:

:::facil
Con un `&` solo puedes mirar.
Para cambiar un valor necesitas un **pase de obra**: `&mut`.
:::

:::visual G06-pase-de-obra

Hay dos `mut`, y dicen cosas distintas. El de `let mut plano` dice que el valor puede cambiar. El de `&mut plano`, que se presta para cambiarlo. Sin el primero no se puede dar el segundo: artículo E0596.

Con un número se ve bien que un pase es una flecha:

:::facil
Hay 2 `mut`, y dicen cosas distintas:

- `let mut plano` dice que el valor puede cambiar.
- `&mut plano` dice que se presta para cambiarlo.

Sin el primero no puedes dar el segundo. Es el artículo E0596.

Con un número se ve bien que un pase es una flecha:
:::

:::visual G06-seguir-la-flecha

`pase` es la flecha y `*pase`, lo que hay al final. Seguirla se llama [[desreferenciar]]. Al llamar a un método, como `push_str`, o al imprimir, Rust la sigue solo. Para sumar hay que pedirlo: `*pase += 20`.

:::facil
`pase` es la flecha. `*pase` es el valor que hay al final.
Seguir la flecha se llama [[desreferenciar]].
Rust la sigue solo al llamar a un método, como `push_str`, y al imprimir.
Para sumar tienes que pedirlo con el `*`: `*pase += 20`.
:::

:::pregunta R06.9

:::pantalla Muchas visitas o una obra

:::dialogo reme
«Si uno tacha mientras otro lee, el que lee se equivoca. Y si tachan dos a la vez, se equivocan todos.»
:::

De un mismo valor, en cada momento, puede haber:

- muchos pases de visita,
- **o** un solo pase de obra.

Nunca las dos cosas. Durante una obra, la puerta está cerrada para todos, también para el dueño.

:::facil
De un mismo valor, en cada momento, puede haber una de estas 2 cosas:

- Muchos pases de visita.
- Un **solo** pase de obra.

Las 2 a la vez, nunca.
Mientras dura una obra, nadie más puede usar el valor. Tampoco su dueño.
:::

:::visual G06-visitas

Las cintas enseñan desde qué línea y hasta cuál dura cada pase. Prueba a colocarlas:

:::facil
Cada cinta es un pase. Enseña en qué línea empieza y en cuál acaba.
Coloca tú estas cintas:
:::

:::visual M2-plano-del-archivo

Si coinciden dos obras, es el artículo E0499. Si coinciden una visita y una obra, el E0502. En los dos casos el programa no compila: el fallo no espera a que esté en marcha.

:::facil
Si 2 pases chocan, el programa no compila:

- 2 obras a la vez: artículo E0499.
- Una visita y una obra a la vez: artículo E0502.

El Escribano lo ve antes de ejecutar el programa.
:::

:::pantalla Hasta el último uso

Un dueño dura hasta la `}`. Un pase, no: dura hasta la última línea que lo usa.

:::facil
Un dueño dura hasta la `}`.
Un pase dura menos: hasta la última línea que lo usa.
:::

:::visual G06-mirar-y-luego-escribir

Hay un `&` y un `&mut` del mismo plano, y compila. Después de la línea 4 nadie vuelve a usar `vistazo`: la visita ha terminado y la obra puede empezar.

Este es el mismo programa, con una sola línea cambiada de sitio:

:::facil
Hay un `&` y un `&mut` del mismo plano, y el programa compila.
`vistazo` se usa por última vez en la línea 4. Ahí termina la visita.
Después puede empezar la obra.

Este es el mismo programa. Solo hay una línea cambiada de sitio:
:::

:::visual G06-mirar-mientras-otro-escribe

Ahora la visita llega hasta la línea 6, y la obra cae en medio.

Cuando te salga un E0502, busca dónde se pide el primer pase y cuál es la última línea que lo usa. A menudo se arregla moviendo una línea.

:::facil
Ahora la visita llega hasta la línea 6.
La obra empieza antes, y las 2 coinciden.

Cuando te salga un E0502, busca 2 líneas:

- La línea donde se pide el primer pase.
- La última línea que lo usa.

Muchas veces se arregla moviendo una línea.
:::

:::pantalla Lo que pide una función

Quien escribe una función elige qué necesita, y lo dice en la firma:

- `String`: se queda con el valor.
- `&String`: solo lo mira.
- `&mut String`: lo cambia, y sigue siendo de su dueño.

Pide siempre lo justo. La llamada repite lo mismo, y así se ve desde fuera quién puede cambiar qué:

:::facil
Quien escribe una función elige qué necesita. Lo dice en la firma:

- `String`: se queda con el valor.
- `&String`: solo lo mira.
- `&mut String`: lo cambia, y el valor sigue siendo de su dueño.

Pide siempre lo justo.
La llamada lleva los mismos signos que la firma.
Así se ve desde fuera qué función puede cambiar el valor:
:::

:::visual G06-las-dos-ventanillas

¿Y devolver un pase? Nunca a algo que ha creado la propia función:

:::facil
Una función no puede devolver un pase a algo que ha creado ella misma:
:::

:::visual G06-pase-a-ninguna-parte

La taquilla se vacía al terminar `buscar`, y quedaría una [[referencia-colgante|referencia colgante]]. En Rust no compila. Lo que se devuelve es el valor, con su llave: `-> String`, y `ficha` sin el `&`.

:::facil
Al terminar `buscar`, la taquilla se vacía.
El pase llevaría a una taquilla vacía. Eso es una [[referencia-colgante|referencia colgante]], y en Rust no compila.

Lo que se devuelve es el valor, con su llave.
La firma dice `-> String`, y la última línea dice `ficha`, sin el `&`.
:::

:::pantalla Un marco sobre el texto

:::dialogo jefe
«En la sala de recortes no hay tijeras. Se pone un marco encima de la página y se lee solo ese trozo.»
:::

Con `&plano` se mira un texto entero. Con un rango, solo un trozo: es un [[recorte]], en inglés *slice*.

:::facil
Con `&plano` miras un texto entero.
Con un rango, solo un trozo. Eso es un [[recorte]], en inglés *slice*:
:::

:::visual G07-la-ventanilla-y-la-cinta

`[0..6]` se para antes del 6. Si falta un número, se llega hasta ese borde: `[..6]`, `[7..]` o `[..]`, que es todo.

El tipo de un recorte es `&str`, el mismo que el de un literal. Un `&str` mira letras que están en otro sitio: en una taquilla o en la pared.

Por eso, una función que solo mira un texto pide `&str`, y no `&String`. Le sirven un `String` entero, un trozo y un literal:

:::facil
`[0..6]` se para antes del 6.
Si falta un número, se llega hasta ese borde:

- `[..6]` empieza por el principio.
- `[7..]` llega hasta el final.
- `[..]` es el texto entero.

Un recorte es de tipo `&str`, igual que un literal.
Un `&str` mira letras que están en otro sitio: en una taquilla o en el programa.

Por eso, una función que solo mira un texto pide `&str`, y no `&String`.
Le sirven un `String` entero, un trozo y un literal:
:::

:::visual G07-una-ventanilla-para-todo

:::pregunta R07.1

:::pantalla La eñe ocupa dos

:::dialogo reme
«La eñe es más ancha que las demás letras. Quien no lo sabe, corta mal.»
:::

En un texto, las posiciones no cuentan letras: cuentan bytes. En [[utf-8|UTF-8]], una letra sin tilde ocupa uno; la `ñ` y las vocales con tilde, dos.

:::facil
En un texto, las posiciones cuentan bytes, y no letras.
En [[utf-8|UTF-8]], una letra sin tilde ocupa 1 byte.
La `ñ` y las vocales con tilde ocupan 2:
:::

:::visual G07-la-letra-partida

El Escribano no puede avisar: no mira qué letras hay en un texto. Lo que sí para es `clave[0]`: ¿sería la primera letra o el primer byte? Artículo E0277.

Una lista de números también se recorta: `&botines[1..3]` mira dos. Ahí cada posición es un elemento, y el tipo es `&[u32]`.

Y un recorte no deja de ser un pase de visita. Mientras se use, nadie cambia el original: es el E0502 de antes.

:::facil
El Escribano no avisa si cortas una letra por la mitad, porque no mira las letras.
Sí rechaza `clave[0]`: no sabe si pides una letra o un byte. Es el artículo E0277.

Una lista de números también se recorta: `&botines[1..3]` mira 2.
Ahí cada posición es un elemento, y el tipo es `&[u32]`.

Un recorte también es un pase de visita.
Mientras se use, nadie puede cambiar el original. Es el E0502 de antes.
:::

:::pregunta R07.10

:::pantalla El plan de esta noche

Esta noche buscamos el plano del Banco. Se mira, se le añade un detalle y se queda en su cajón.

:::facil
Esta noche buscamos el plano del Banco.
Lo miramos y le añadimos un detalle.
Después, el plano se queda en su cajón.
:::

:::dialogo jefe
«Antes de tocar nada, pregunta: ¿voy a mirar o voy a cambiar?»
:::

```rust salida
fn main() {
    let mut plano = String::from("Banco, planta 3");
    leer(&plano); // solo mira
    corregir(&mut plano); // cambia algo
    let recorte = &plano[..5]; // mira solo un trozo
    println!("Recorte: {recorte}");
    println!("Queda: {plano}");
}

fn leer(hoja: &str) {
    println!("Dice: {hoja}");
}

fn corregir(hoja: &mut String) {
    hoja.push_str(", en obras");
}
```

```text
Dice: Banco, planta 3
Recorte: Banco
Queda: Banco, planta 3, en obras
```

`plano` es el dueño de principio a fin. `leer` pide un `&str`: le valdría también un recorte.

:::facil
`plano` es siempre el dueño.
`leer` pide un `&str`. Por eso también le valdría un recorte.
:::

:::regla
Muchas visitas o una sola obra. Nunca a la vez.
:::

:::escribano
Esta noche vigilaré los pases. Si coinciden dos obras, artículo E0499. Si alguien mira mientras otro cambia, artículo E0502.
:::

:::cuaderno
`&` deja mirar y `&mut`, cambiar: la llave no se mueve. Un pase dura hasta su último uso. `*` sigue la flecha. Una función pide lo justo. Un recorte es un pase a un trozo. La `ñ` ocupa dos bytes.
:::
