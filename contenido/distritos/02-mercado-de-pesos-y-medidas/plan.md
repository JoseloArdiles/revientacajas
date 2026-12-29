+++
titulo = "Las básculas del mercado"
personaje = "jefe"
libro = ["3.2"]
minutos = 10
sin_chuleta = ["R02.10", "R02.11"]
+++

:::pantalla Cada número, en su molde

:::dialogo jefe
«Anoche el Palanca reventó una báscula: le puso más peso del que marca. Aquí todo tiene un tope. Apréndetelo antes de pesar nada.»
:::

En Rust, cada valor va en un molde de tamaño fijo: su [[tipo]]. Para los números [[entero|enteros]] hay varios, y el nombre los describe:

- La letra: con `i` caben negativos; con `u`, no.
- El número: cuántos bits ocupa. Con 8, un `u8` va del 0 al 255 y un `i8`, del -128 al 127.
- `i32` y `u32` pasan de los dos mil millones. `usize` es el de las [[posicion|posiciones]] y los tamaños.

:::facil
En Rust, cada valor tiene un [[tipo]].
Un tipo es como un molde: dice qué valores caben.

Los números [[entero|enteros]] no llevan decimales.
Tienen varios tipos:

- La letra `i` dice que caben negativos. La letra `u` dice que no.
- El número dice cuántos bits ocupa.
- Un `u8` va del 0 al 255. Un `i8` va del -128 al 127.
- `i32` y `u32` llegan a más de 2000 millones.
- `usize` es para las [[posicion|posiciones]] y los tamaños.
:::

:::visual G02-moldes-de-numeros

Para elegir, piensa en el dato: ¿puede bajar de cero? ¿Hasta dónde puede llegar?

:::facil
Para elegir un tipo, hazte 2 preguntas:

- ¿El dato puede bajar de 0?
- ¿Hasta dónde puede llegar?
:::

:::pantalla El tipo que no escribes

Casi nunca hace falta escribir el tipo. El Escribano lo [[deducir|deduce]] del valor y de cómo se usa:

:::facil
Casi nunca hace falta escribir el tipo.
El Escribano (el compilador) lo [[deducir|deduce]].
Se fija en el valor y en cómo se usa:
:::

```rust salida
fn main() {
    let cerrojos = 12; // un entero: i32
    let peso = 2.5; // con punto: f64
    let planta: i8 = -3; // este lo eliges tú
    println!("{cerrojos} {peso} {planta}");
}
```

```text
12 2.5 -3
```

Sin más pistas, un entero es `i32` y un número con decimales, `f64`. No busca el molde más pequeño: elige siempre esos dos. Si quieres otro, escríbelo detrás de dos puntos. Es una [[anotacion|anotación de tipo]].

Lo elijas tú o lo deduzca él, el tipo ya no cambia: `planta` será un `i8` hasta el final.

:::facil
Si nada dice otra cosa, el tipo es este:

- Un número entero es un `i32`.
- Un número con decimales es un `f64`.

Rust no busca el tipo más pequeño.
Si quieres otro tipo, escríbelo detrás de `:`.
Es una [[anotacion|anotación de tipo]].

El tipo de una variable no cambia nunca.
`planta` es un `i8` hasta el final.
:::

:::pantalla La báscula no marca más

Cuando un número no cabe en su tipo hay un [[desbordamiento]]. Cómo acaba depende de quién lo vea primero.

Si se puede saber leyendo, lo para el Escribano. Un `let llave: u8 = 300;` no compila. Y si conoce los dos números de una cuenta, la hace:

:::facil
Un número puede no caber en su tipo.
Eso es un [[desbordamiento]].

A veces el Escribano (el compilador) lo ve antes de ejecutar nada.
`let llave: u8 = 300;` no compila, porque un `u8` llega hasta 255.
Si el Escribano conoce los 2 números de una cuenta, la hace.
Esta tampoco compila:
:::

```rust no-compila arithmetic_overflow@3
fn main() {
    let cerrojos: u8 = 250;
    let total = cerrojos + 10;
    println!("{total}");
}
```

Con `mut`, el valor puede cambiar por el camino. Ahí el Escribano no echa la cuenta, y el programa compila. Al ejecutarlo con `cargo run`, llega la inspectora:

:::facil
Una variable con `mut` puede cambiar.
Con ella, el Escribano no hace la cuenta, y el programa compila.
Al ejecutarlo con `cargo run`, el programa se para.
Es un pánico: llega la inspectora.
:::

:::visual G02-la-bascula-se-bloquea

En [[modo-optimizado|modo optimizado]] no llega nadie. La cuenta da la vuelta:

:::facil
En [[modo-optimizado|modo optimizado]], el programa no se para.
La cuenta da la vuelta: después del 255 viene el 0.
:::

:::visual G02-la-bascula-da-la-vuelta

Los cuatro casos se arreglan igual: con un tipo donde quepa el resultado.

:::facil
Todos estos casos se arreglan igual: elige un tipo donde quepa el resultado.
:::

:::pantalla Repartir, y lo que sobra

:::dialogo jefe
«Once monedas y cuatro ladrones: dos para cada uno y sobran tres. Las que sobran son mías.»
:::

```rust salida
fn main() {
    println!("Para cada uno: {}", 11 / 4);
    println!("Sobran: {}", 11 % 4);
    println!("Con decimales: {}", 11.0 / 4.0);
}
```

```text
Para cada uno: 2
Sobran: 3
Con decimales: 2.75
```

Entre enteros, `/` da otro entero. No redondea: corta. Lo que sobra se pide con `%`, que aquí no es un porcentaje: es el [[resto]].

Los números con punto son [[decimal|decimales]], y entre ellos la división sí conserva lo que hay detrás del punto. Lo que no se puede es mezclar: `10 + 2.5` no compila. O los dos con punto, o ninguno.

:::facil
Entre enteros, `/` da otro entero.
No redondea: quita los decimales.
Lo que sobra se pide con `%`.
Se llama [[resto]].
Aquí `%` no es un porcentaje.

Un número con punto es un [[decimal|decimal]].
Entre números con punto, la división guarda los decimales.

Rust no mezcla enteros y decimales: `10 + 2.5` no compila.
Escribe los 2 números con punto o los 2 sin punto.
:::

:::visual G02-repartir-y-lo-que-sobra

:::pregunta R02.1

:::pantalla Una ficha no es una cinta

Hay moldes que no son de números.

Un [[booleano|`bool`]] contesta a un sí o no. Solo vale `true` o `false`, sin comillas, y no se puede sumar.

Un `char` es una ficha suelta: un solo [[caracter|carácter]], entre comillas **simples**. Un texto es un tramo de cinta de teletipo, entre comillas **dobles**, con las letras que hagan falta.

:::facil
También hay tipos que no son de números.

Un [[booleano|`bool`]] contesta a una pregunta de sí o no.
Solo vale `true` (sí) o `false` (no).
Va sin comillas y no se puede sumar.

Un `char` es un solo [[caracter|carácter]]: por ejemplo, una letra.
Va entre comillas **simples**.
En la lámina es una ficha suelta.

Un texto puede tener muchas letras.
Va entre comillas **dobles**.
En la lámina es un trozo de cinta.
:::

:::visual G02-ficha-y-cinta

Una cinta de una letra sigue siendo una cinta. Por eso aquí el Escribano dice que no:

:::facil
Un texto de una sola letra sigue siendo un texto, no un `char`.
Por eso el Escribano (el compilador) no acepta este programa:
:::

```rust no-compila E0308@2
fn main() {
    let inicial: char = "G";
    println!("{inicial}");
}
```

El arreglo son dos comillas: `'G'`.

:::facil
Se arregla con comillas simples: `'G'`.
:::

:::pantalla Varios valores juntos

Una [[tupla]] es un estuche: cada pieza puede ser de un tipo distinto. Se abre con un punto y su número.

:::facil
Una [[tupla]] junta varios valores, como un estuche con varias piezas.
Cada valor puede ser de un tipo distinto.
Para leer un valor, escribe un punto y su número:
:::

```rust salida
fn main() {
    let placa = (314, 'R');
    println!("Casillero {}, pasillo {}", placa.0, placa.1);
}
```

```text
Casillero 314, pasillo R
```

Un [[array]] es una fila de casilleros iguales: todos del mismo tipo, y siempre los mismos, porque no crece. Se abre con corchetes. Los dos cuentan **desde el 0**.

:::facil
Un [[array]] es una fila de valores.
Todos son del mismo tipo.
El array no crece: siempre tiene el mismo número de valores.
Para leer un valor, escribe su número entre corchetes.

Las tuplas y los arrays cuentan **desde el 0**.
:::

:::visual G02-el-casillero-que-no-existe

El Escribano también vería un `1 + 2`. Lo que no ve es lo que solo se sabe al ejecutar. Entonces llega la inspectora:

:::facil
Si la posición es `1 + 2`, el Escribano (el compilador) también ve el error.
No ve lo que solo se sabe al ejecutar.
Entonces el programa compila, pero se para en marcha.
Es un pánico: llega la inspectora.
:::

:::visual G02-la-posicion-calculada

:::pregunta R02.5

:::pantalla Cambiar de molde

Para pasar un número de un tipo a otro se escribe `as`. Es una [[conversion|conversión]] a lo bruto: ni redondea ni avisa.

:::facil
`as` cambia un número de un tipo a otro.
Es una [[conversion|conversión]].
`as` no redondea y no avisa.
:::

:::visual G02-as-recorta

Para sacar un número de un texto está `parse`. De momento basta con que lo reconozcas:

:::facil
`parse` saca un número de un texto.
Por ahora, basta con que lo reconozcas:
:::

```rust salida
fn main() {
    let llave: u32 = "42".parse().expect("un número");
    println!("{}", llave + 1);
}
```

```text
43
```

`expect` dice qué hacer si el texto no es un número; se ve más adelante. Fíjate en el `: u32`. Sin él no compila: `parse` sabe hacer muchos tipos, y alguien tiene que decir cuál. La ficha de ese error es el artículo E0284.

:::facil
`expect` dice qué hacer si el texto no es un número.
Lo verás más adelante.

Mira el `: u32`.
Sin él, el programa no compila.
`parse` puede dar muchos tipos, y tienes que decir cuál quieres.
La ficha de ese error es el artículo E0284.
:::

:::pantalla El plan de esta noche

El Jefe se remanga para señalar el plano. Los guantes no se los quita.

:::detalle 2
Entre el guante y el puño de la camisa asoma una quemadura vieja, de las que dejan las fraguas. No la explica.
:::

:::dialogo jefe
«Entramos en la casa del tasador. Pesa cada cosa en su molde.»
:::

```rust salida
fn main() {
    let pieza = ("Reloj de oro", 'B'); // un estuche
    let pesos = [120, 95]; // una fila de gramos
    let total = pesos[0] + pesos[1];
    let media = total as f64 / 2.0; // los dos con decimales
    println!("{}, estante {}", pieza.0, pieza.1);
    println!("Pesan {total} g: {media} de media");
}
```

```text
Reloj de oro, estante B
Pesan 215 g: 107.5 de media
```

:::regla
Cada valor, en su molde. Si no cabe, elige otro molde.
:::

:::escribano
Pesaré sus números antes de dejarlos pasar. Si mezcla enteros y decimales, le entregaré mi artículo E0277.
:::

:::cuaderno
El tipo dice cuánto ocupa un valor y qué cabe en él. Si una cuenta se pasa, no compila, entra en pánico o da la vuelta. Tuplas y arrays cuentan desde el 0. `as` corta y no avisa.
:::
