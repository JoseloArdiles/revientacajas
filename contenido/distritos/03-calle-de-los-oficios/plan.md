+++
titulo = "Los talleres de la calle"
personaje = "jefe"
libro = ["3.3"]
minutos = 10
sin_chuleta = ["R03.8", "R03.9"]
+++

:::pantalla Un taller, un trabajo

:::dialogo jefe
«En esta calle cada uno sabe hacer una cosa y la hace bien. Llamas, trabaja y sigues con lo tuyo.»
:::

Una [[funcion|función]] es un trozo de programa con nombre. Ya conoces una: `main`. Las demás se definen igual, con `fn`, un nombre, unos paréntesis y unas llaves:

:::facil
Una [[funcion|función]] es un trozo de programa con nombre.
Es como un taller de la calle: sabe hacer un trabajo.

`main` es una función.
Las demás se escriben igual:

- Primero van `fn` y el nombre.
- Después van unos paréntesis y unas llaves.
:::

```rust salida
fn afilar() {
    println!("Lima preparada");
}

fn main() {
    afilar();
    afilar();
}
```

```text
Lima preparada
Lima preparada
```

Escribirla no la pone en marcha. Trabaja cuando alguien la [[llamar|llama]]: su nombre, con los paréntesis. Mientras tanto, `main` espera.

El nombre va en minúsculas. Si son varias palabras, se unen con un guion bajo: `abrir_caja`.

:::facil
Escribir una función no la pone en marcha.
La función trabaja cuando alguien la [[llamar|llama]].
Se llama con su nombre y los paréntesis: `afilar();`.
Mientras la función trabaja, `main` espera.

El nombre va en minúsculas.
Si tiene varias palabras, se unen con `_`: `abrir_caja`.
:::

:::pregunta R03.7

:::pantalla Una ventanilla por dato

Para hacer su trabajo, un taller suele necesitar datos. Cada uno entra por su ventanilla: es un [[parametro|parámetro]].

:::facil
Una función puede necesitar datos.
Cada dato entra por un [[parametro|parámetro]].
Un parámetro es como una ventanilla del taller:
:::

```rust salida
fn cobrar(horas: u32, precio: u32) {
    println!("Son {} monedas", horas * precio);
}

fn main() {
    cobrar(3, 20);
}
```

```text
Son 60 monedas
```

El **parámetro** es la ventanilla, `horas`. El [[argumento]] es lo que se entrega en ella, el 3. Se reparten por orden: el primero, a la primera.

En un `let`, el tipo se puede callar. Aquí no: `fn cobrar(horas, precio)` no compila. Y si en la llamada falta algo, tampoco:

:::facil
- `horas` es un **parámetro**: el nombre que tiene el dato dentro de la función.
- El 3 es su [[argumento]]: el valor que entrega la llamada.

Los argumentos se reparten por orden.
El primero va al primer parámetro.

Un parámetro lleva siempre su tipo.
`fn cobrar(horas, precio)` no compila.
Si en la llamada falta un argumento, tampoco compila:
:::

:::visual G03-la-ventanilla-sin-llenar

:::pantalla El mostrador de salida

:::dialogo jefe
«Un cerrajero que enseña la llave y se la guarda no me sirve. La llave, al mostrador.»
:::

Una función puede [[devolver]] un valor a quien la llamó. Su tipo se escribe detrás de una flecha, `->`. Esa primera línea, con lo que entra y lo que sale, es la [[firma]].

:::facil
Una función puede [[devolver]] un valor a quien la llama.
El tipo de ese valor se escribe detrás de la flecha `->`.
La primera línea dice qué entra y qué sale.
Se llama [[firma]].
:::

:::visual G03-la-llamada

Imprimir no es devolver. Lo que hace `println!` se ve en la pantalla, y ahí se queda. Lo que se devuelve llega a la línea que llamó, y allí se puede guardar, sumar o entregar a otra función.

:::facil
Imprimir y devolver son cosas distintas.
`println!` enseña algo en la pantalla, y nada más.
Un valor devuelto llega a la línea que llama a la función.
Ahí puedes guardarlo, sumarlo o entregarlo a otra función.
:::

:::pantalla Lo que hace y lo que vale

¿Por qué `botin / ladrones` no llevaba `;`? Porque en Rust hay dos clases de cosas:

- Una [[sentencia]] hace algo y no vale nada: `let hora = 20;`.
- Una [[expresion|expresión]] vale algo: `20`, `3 * 20`, una llamada como `parte(90, 3)`.

Detrás de un `=` hace falta algo que valga. Por eso `let precio = let hora = 20;` no compila: el segundo `let` no vale nada.

Un bloque `{ }` sí se puede guardar. Vale lo que vale su última línea, si no lleva `;`:

:::facil
En Rust hay 2 clases de cosas:

- Una [[sentencia]] hace algo y no vale nada. Por ejemplo, `let hora = 20;`.
- Una [[expresion|expresión]] vale algo. Por ejemplo, `20`, `3 * 20` o `parte(90, 3)`.

`botin / ladrones` es una expresión.
Por eso va sin `;`.

Detrás de un `=` va siempre algo que vale algo.
`let precio = let hora = 20;` no compila, porque el segundo `let` no vale nada.

Un bloque `{ }` sí se puede guardar.
Vale lo mismo que su última línea, si no lleva `;`:
:::

:::visual G03-el-bloque

:::pregunta R03.2

:::pantalla La caja vacía

El cuerpo de una función también es un bloque. Por eso entrega su última línea, y por eso un solo `;` lo estropea:

:::facil
Lo que hay entre las llaves de una función también es un bloque.
Por eso la función entrega el valor de su última línea.
Con un `;` al final, ya no lo entrega:
:::

:::visual G03-la-caja-vacia

`()` es el [[valor-vacio|valor vacío]]: una caja en la que no hay nada. Poner `;` detrás de una expresión tira lo que valía.

A veces `()` es lo que toca. Una función sin flecha, como `cobrar`, hace su trabajo y entrega la caja vacía. No hace falta escribirlo.

:::facil
`()` es el [[valor-vacio|valor vacío]].
Es como una caja sin nada dentro.
Un `;` detrás de una expresión tira su valor.

Una función sin flecha, como `cobrar`, entrega siempre `()`.
En esas funciones está bien, y no hace falta escribirlo.
:::

:::pantalla Salir antes de tiempo

Casi siempre basta con llegar a la última línea. Para acabar antes está `return`: entrega su valor y sale en el acto.

Suele ir dentro de un `if`, que hace lo que hay entre sus llaves solo si se cumple algo. `==` pregunta si dos cosas son iguales. Los dos se ven despacio en la próxima parada.

:::facil
Casi siempre, una función acaba en su última línea.
`return` sirve para acabar antes.
Entrega su valor y sale en el acto.

`return` suele ir dentro de un `if`.
Un `if` hace lo que hay entre sus llaves solo si se cumple algo.
`==` pregunta si 2 cosas son iguales.
En la próxima parada verás despacio `if` y `==`.
:::

:::visual G03-salir-antes

En la última línea no pongas `return`. Funcionaría, pero en Rust se escribe el valor y nada más.

:::facil
No pongas `return` en la última línea.
El programa funciona igual, pero en Rust se escribe solo el valor.
:::

:::pregunta R03.10

:::pantalla Dentro, una fotocopia

:::dialogo jefe
«El original no sale de tu bolsillo. Al taller se le da una copia, y con ella que haga lo que quiera.»
:::

Los números entran copiados. La función trabaja con su copia, y la variable de quien llamó se queda como estaba:

:::facil
Un número entra copiado en la función.
La función trabaja con su copia.
La variable de quien llama no cambia:
:::

:::visual G03-la-copia

Un parámetro nace lacrado, como cualquier variable. Si la función va a cambiar su copia, el `mut` se pone en la firma.

Si quieres el número nuevo, que la función lo devuelva y guárdalo. Con los textos que crecen la historia es otra: se cuenta dos paradas más allá.

:::facil
Un parámetro no puede cambiar, igual que una variable sin `mut`.
Si la función cambia su copia, el `mut` se pone en la firma.

Para usar el número nuevo, la función lo devuelve y tú lo guardas.
Con los textos que crecen pasa otra cosa.
Lo verás 2 paradas más allá.
:::

:::pantalla El plan de esta noche

Relojería La Puntual, cerrada hace años. Se entra por el callejón. El Jefe saca su reloj de bolsillo.

:::detalle 3
En la tapa hay un grabado: «F. y Cía.». El mismo que en todas las cerraduras.
:::

:::dialogo jefe
«Primero el plan y después los talleres. El orden de las puertas da igual.»
:::

```rust salida
fn main() {
    let relojes = 6;
    let piezas = contar(relojes, 4);
    println!("{relojes} relojes, {piezas} piezas");
    cerrar();
}

fn contar(relojes: u32, piezas: u32) -> u32 {
    relojes * piezas // sin punto y coma
}

fn cerrar() {
    println!("Persiana bajada");
}
```

```text
6 relojes, 24 piezas
Persiana bajada
```

`main` llama a funciones escritas más abajo: el Escribano lee antes el programa entero.

:::regla
Lo que se entrega va lo último, y sin punto y coma.
:::

:::escribano
Leeré sus firmas. Si promete un `u32` y me deja la caja vacía, le entregaré mi artículo E0308.
:::

:::cuaderno
`fn` define una función y `nombre()` la llama. Cada parámetro lleva su tipo; lo que sale, `->`. Entrega la última línea sin `;`. `return` sale antes. Los números entran copiados.
:::
