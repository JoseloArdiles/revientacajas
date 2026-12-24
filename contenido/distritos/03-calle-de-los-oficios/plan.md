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

:::pregunta R03.7

:::pantalla Una ventanilla por dato

Para hacer su trabajo, un taller suele necesitar datos. Cada uno entra por su ventanilla: es un [[parametro|parámetro]].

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

:::visual G03-la-ventanilla-sin-llenar

:::pantalla El mostrador de salida

:::dialogo jefe
«Un cerrajero que enseña la llave y se la guarda no me sirve. La llave, al mostrador.»
:::

Una función puede [[devolver]] un valor a quien la llamó. Su tipo se escribe detrás de una flecha, `->`. Esa primera línea, con lo que entra y lo que sale, es la [[firma]].

:::visual G03-la-llamada

Imprimir no es devolver. Lo que hace `println!` se ve en la pantalla, y ahí se queda. Lo que se devuelve llega a la línea que llamó, y allí se puede guardar, sumar o entregar a otra función.

:::pantalla Lo que hace y lo que vale

¿Por qué `botin / ladrones` no llevaba `;`? Porque en Rust hay dos clases de cosas:

- Una [[sentencia]] hace algo y no vale nada: `let hora = 20;`.
- Una [[expresion|expresión]] vale algo: `20`, `3 * 20`, una llamada como `parte(90, 3)`.

Detrás de un `=` hace falta algo que valga. Por eso `let precio = let hora = 20;` no compila: el segundo `let` no vale nada.

Un bloque `{ }` sí se puede guardar. Vale lo que vale su última línea, si no lleva `;`:

:::visual G03-el-bloque

:::pregunta R03.2

:::pantalla La caja vacía

El cuerpo de una función también es un bloque. Por eso entrega su última línea, y por eso un solo `;` lo estropea:

:::visual G03-la-caja-vacia

`()` es el [[valor-vacio|valor vacío]]: una caja en la que no hay nada. Poner `;` detrás de una expresión tira lo que valía.

A veces `()` es lo que toca. Una función sin flecha, como `cobrar`, hace su trabajo y entrega la caja vacía. No hace falta escribirlo.

:::pantalla Salir antes de tiempo

Casi siempre basta con llegar a la última línea. Para acabar antes está `return`: entrega su valor y sale en el acto.

Suele ir dentro de un `if`, que hace lo que hay entre sus llaves solo si se cumple algo. `==` pregunta si dos cosas son iguales. Los dos se ven despacio en la próxima parada.

:::visual G03-salir-antes

En la última línea no pongas `return`. Funcionaría, pero en Rust se escribe el valor y nada más.

:::pregunta R03.10

:::pantalla Dentro, una fotocopia

:::dialogo jefe
«El original no sale de tu bolsillo. Al taller se le da una copia, y con ella que haga lo que quiera.»
:::

Los números entran copiados. La función trabaja con su copia, y la variable de quien llamó se queda como estaba:

:::visual G03-la-copia

Un parámetro nace lacrado, como cualquier variable. Si la función va a cambiar su copia, el `mut` se pone en la firma.

Si quieres el número nuevo, que la función lo devuelva y guárdalo. Con los textos que crecen la historia es otra: se cuenta dos paradas más allá.

:::pantalla El plan de esta noche

Relojería La Puntual, cerrada hace años. Se entra por la trastienda. El Jefe saca su reloj de bolsillo.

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
