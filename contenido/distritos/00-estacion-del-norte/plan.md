+++
titulo = "La entrevista"
personaje = "jefe"
libro = ["1.2", "1.3", "3.4"]
minutos = 7
sin_chuleta = ["R00.9", "R00.12"]
+++

:::pantalla Un plan es una lista

:::dialogo jefe
«Un buen plan no se improvisa. Se escribe, se lee y se sigue. En ese orden.»
:::

Un **programa** es un plan para el ordenador: una lista de instrucciones que sigue **en orden** y **al pie de la letra**.

- Llegar al banco.
- Abrir la caja.
- Volver a casa.

Si cambias dos líneas de sitio, intentará abrir la caja antes de llegar. Y si escribes «Hacer lo que haga falta», no hará nada: el ordenador no adivina lo que quieres decir.

:::facil
Un **programa** es un plan para el ordenador.
Es una lista de instrucciones.
El ordenador las sigue **en orden** y hace solo lo que está escrito.

- Llegar al banco.
- Abrir la caja.
- Volver a casa.

Si cambias 2 líneas de sitio, el ordenador intenta abrir la caja antes de llegar.
El ordenador no adivina lo que quieres decir.
Si escribes «Hacer lo que haga falta», no hace nada.
:::

:::pantalla El Escribano lee la receta

:::dialogo jefe
«En cada caja vive un autómata. Lee tu plan entero antes de dejar que se mueva nada.»
:::

El texto que escribes es el **código**. El Escribano lo revisa y lo traduce a un programa: eso es [[compilar]]. Después el programa se pone en marcha: eso es [[ejecutar]]. La orden `cargo run` hace las dos cosas seguidas.

:::facil
La receta es el **código**: el texto que escribes.
El Escribano es el compilador: revisa el código y lo traduce a un programa.
Eso es [[compilar]].

Después, el programa se pone en marcha.
Eso es [[ejecutar]].

La orden `cargo run` hace las 2 cosas seguidas.
:::

:::visual G00-el-escribano-lee-la-receta

:::pregunta R00.20

:::pantalla Tu primer programa

:::dialogo jefe
«Este es corto. Cuatro cosas, y ninguna sobra.»
:::

```rust salida
fn main() {
    println!("Bienvenido a Herrumbre");
}
```

```text
Bienvenido a Herrumbre
```

- `fn main()` es la **puerta**: por ahí empieza todo programa.
- Las llaves `{` y `}` dicen dónde empieza y dónde acaba lo que hay dentro.
- `println!` imprime en la pantalla el texto que va **entre comillas**.
- El `;` separa una instrucción de la siguiente.

:::pantalla Notas para humanos

:::dialogo jefe
«Yo apunto cosas en mis planes. El Escribano sabe que no son para él.»
:::

Lo que va detrás de `//` es un [[comentario]]: una nota para quien lea el código. El Escribano se la salta.

:::pregunta R00.1

:::pantalla Cuando el Escribano dice no

```rust no-compila E0423@2
fn main() {
    println("Hola, banda");
}
```

Falta un `!`, y ya no hay programa. El Escribano entrega una **ficha**: dice qué ha pasado, dónde y cómo se puede arreglar. Es un error **al compilar**.

:::facil
Falta un `!`. Por eso no hay programa.
El Escribano (el compilador) entrega una **ficha**.
La ficha dice qué pasa, dónde está el problema y cómo se puede arreglar.
Es un error **al compilar**.
:::

:::dialogo montero
«Él te avisa antes de ejecutar. Yo llego después, cuando ya está en marcha.»
:::

Otras veces el código está bien escrito, el programa empieza y se detiene a la mitad. Es un error **al ejecutar**, y lo trae la inspectora Montero.

:::facil
Otras veces, el código está bien escrito.
El programa empieza, pero se detiene a la mitad.
Es un error **al ejecutar**.
Ese error lo trae la inspectora Montero.
:::

:::pregunta R00.16

:::pantalla Una caja con nombre

:::dialogo jefe
«Esto es de mañana. Pero hoy ya puedes leerlo.»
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

`let botin = 10;` guarda un 10 en una caja con nombre. Dentro de las comillas, `{botin}` se cambia por lo que hay en ella. En la próxima parada las verás de cerca.

:::facil
`let botin = 10;` crea una variable.
Una variable es una caja con nombre que guarda un valor.
Esta se llama `botin` y guarda un 10.
Dentro de las comillas, `{botin}` se cambia por ese 10.
En la próxima parada verás las variables de cerca.
:::

:::pantalla Leer antes de escribir

:::dialogo jefe
«Quien lee despacio abre deprisa.»
:::

1. Busca `fn main`: ahí empieza todo.
2. Lee **una línea cada vez**, de arriba abajo.
3. Di qué hace esa línea.
4. Apunta lo que cambia: qué se imprime, qué hay en cada caja.
5. Solo entonces, contesta.

:::regla
Un plan se lee en orden y al pie de la letra.
:::

:::escribano
Comprobaré que haya una puerta `main` y que no falte ningún símbolo: ni un `!`, ni una comilla, ni un `;`.
:::

:::cuaderno
Un programa es una lista de instrucciones. El Escribano la revisa entera antes de ejecutarla; si se detiene en marcha, llega la inspectora.
:::
