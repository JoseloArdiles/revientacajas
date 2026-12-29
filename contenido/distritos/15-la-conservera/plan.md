+++
titulo = "Que trabaje la cinta"
personaje = "jefe"
libro = ["13.1", "13.2", "13.4"]
minutos = 10
sin_chuleta = ["R16.11", "R16.14"]
+++

:::pantalla Una función sin nombre

:::dialogo jefe
«Para un corte no se va al taller. Se saca la navaja.»
:::

Eso es una [[closure|*closure*]]: una **navaja**. Una función sin nombre, que se escribe donde hace falta. Se guarda en una variable y se usa como cualquier función:

:::facil
Una [[closure|closure]] es como una **navaja**: una función sin nombre.
Se escribe donde hace falta y se guarda en una variable.
Se usa como cualquier función:
:::

```rust salida
fn main() {
    let lavar = |latas| latas * 2;
    let cuadra = |llenas: u32, vacias: u32| {
        let total = llenas + vacias;
        total == 48
    };
    println!("{} segundos", lavar(30));
    println!("¿Cuadra? {}", cuadra(40, 8));
}
```

```text
60 segundos
¿Cuadra? true
```

Entre las **barras** van sus parámetros. Si no tiene, se ponen juntas: `||`. Detrás va lo que hace, y vale lo que su última expresión. Con más de una línea, lleva `{}`.

Los tipos casi nunca se escriben: el Escribano los deduce al ver cómo la usas. Pero una vez deducidos, no cambian. Después de `lavar(30)`, `lavar(0.5)` no compila.

:::facil
- Los parámetros van entre **barras**. Si no hay, van juntas: `||`.
- Detrás va lo que hace. Vale lo que su última expresión.
- Con más de una línea, lleva `{}`.

Los tipos casi nunca se escriben. El Escribano (el compilador) los deduce por cómo la usas.
Una vez deducidos, no cambian: después de `lavar(30)`, `lavar(0.5)` no compila.
:::

:::pantalla El bolsillo

Una `fn` solo ve lo que le das. Una navaja tiene **bolsillo**: puede usar las variables de su alrededor. Es la [[captura]].

:::facil
Una `fn` solo ve lo que le das.
Una closure puede usar las variables de su alrededor. Es la [[captura]].
Es como una navaja con **bolsillo**:
:::

```rust salida
fn main() {
    let envase = 40;
    let neto = |gramos: u32| gramos - envase;
    let mut caja = 0;
    let mut llenar = |latas| caja += latas;
    llenar(12);
    llenar(6);
    println!("{} gramos, {caja} latas", neto(240));
}
```

```text
200 gramos, 18 latas
```

- `neto` solo **mira** `envase`: lleva un pase de visita.
- `llenar` **cambia** `caja`: lleva un pase de obra.

:::facil
- `neto` solo **mira** `envase`. Lleva un pase de visita (`&`).
- `llenar` **cambia** `caja`. Lleva un pase de obra (`&mut`).
:::

:::dialogo palanca
«La que cambia es `caja`. ¿Por qué lleva `mut` también la navaja?»
:::

:::dialogo reme
«Porque la obra la hace ella, con el pase que lleva dentro. Sin ese `mut`, artículo E0596.»
:::

Y mientras quede alguna llamada a `llenar`, `caja` está en obras: nadie más la mira.

:::facil
`caja` está prestada hasta la última llamada a `llenar`.
Mientras tanto, nadie más la puede mirar.
:::

:::pantalla Se lo lleva puesto

Con [[move|`move`]] delante de las barras, la navaja no pide pases: se **queda** con lo que usa.

- Un `String` entrega su llave, y fuera ya no se puede usar.
- Un número se copia, porque es [[copy|`Copy`]]. Hay dos, y cada uno va por su lado.

Hace falta cuando la navaja va a durar más que lo que tiene alrededor. Aquí hay una de cada clase, sin `move` y con él:

:::facil
Con [[move|`move`]] delante de las barras, la closure se **queda** con lo que usa:

- Un `String` entrega su llave. Fuera ya no se puede usar.
- Un número es [[copy|`Copy`]]: se copia. Hay 2, y cada uno va por su lado.

Hace falta si la closure va a durar más que lo que tiene alrededor.
Aquí hay una sin `move` y otra con él:
:::

:::visual G16-el-bolsillo

Según lo que haga con su bolsillo, el Escribano le pone una [[fn-mut|insignia]]. Basta con reconocerlas:

- `Fn`: solo mira. Se usa las veces que quieras, también con `move`.
- `FnMut`: cambia algo.
- `FnOnce`: entrega lo que lleva, y solo sirve una vez.

:::facil
El Escribano (el compilador) le pone una [[fn-mut|insignia]], que es un trait.
Depende de lo que hace con su bolsillo. Basta con reconocerlas:

- `Fn`: solo mira. Se usa las veces que quieras, también con `move`.
- `FnMut`: cambia algo.
- `FnOnce`: entrega lo que lleva. Solo sirve una vez.
:::

:::pregunta R16.44

:::pantalla Tres maneras de empezar

:::dialogo jefe
«En esta casa las latas no se llevan en la mano. Se ponen en la cinta.»
:::

Un [[iterador]] es una **cinta transportadora**: trae las latas de un estante, de una en una. Hay tres maneras de ponerlas:

- `iter()`: pases de visita. El estante se queda como está.
- `iter_mut()`: pases de obra, para cambiar cada lata en su sitio.
- [[into-iter|`into_iter()`]]: las llaves. El estante queda con el sello Movido.

Cada una tiene su `for`: `for lata in &latas`, `in &mut latas` e `in latas`. El último, sin nada delante, llama por dentro a `into_iter()`. Por eso después el estante ya no se puede usar.

Aquí van las tres, con el mismo estante:

:::facil
Un [[iterador]] es como una **cinta transportadora**.
Trae las latas de un estante (un `Vec`), de una en una.
Hay 3 maneras de ponerlas:

- `iter()` da pases de visita. El estante se queda como está.
- `iter_mut()` da pases de obra, para cambiar cada lata.
- [[into-iter|`into_iter()`]] entrega las latas. El estante ya no se puede usar.

Cada una tiene su `for`: `for lata in &latas`, `in &mut latas` e `in latas`.
El último llama por dentro a `into_iter()`.

Aquí van las 3, con el mismo estante:
:::

:::visual G16-tres-maneras

:::pantalla Las estaciones

Por el camino, la cinta pasa por **estaciones**. En los libros se llaman [[adaptador|adaptadores]]: reciben una cinta y dan otra.

- [[map|`map`]] **transforma** cada lata. Entran tres y salen tres.
- [[filter|`filter`]] es una operaria que **deja pasar o retira**. No cambia ninguna.

:::facil
La cinta pasa por **estaciones**. Se llaman [[adaptador|adaptadores]].
Reciben una cinta y dan otra:

- [[map|`map`]] **transforma** cada lata. Entran 3 y salen 3.
- [[filter|`filter`]] **deja pasar o retira**. No cambia ninguna.
:::

```rust salida
fn main() {
    let latas = vec![80, 250, 120];
    for dos in latas.iter().map(|g| g * 2) {
        println!("Dos pesan {dos}");
    }
    for una in latas.into_iter().filter(|g| *g > 100) {
        println!("Pasa la de {una}");
    }
}
```

```text
Dos pesan 160
Dos pesan 500
Dos pesan 240
Pasa la de 250
Pasa la de 120
```

La operaria mira cada lata con un pase: por eso `*g`. Con `iter()` serían dos, `**g`, porque la cinta ya trae pases.

Otras cuatro: `enumerate` les pone número, desde el 0; `zip` junta dos cintas por parejas, hasta que se acaba la corta; `rev` empieza por el final, y `take(2)` deja pasar las dos primeras.

:::facil
`filter` mira cada lata con un pase: por eso `*g`.
Con `iter()` serían 2, `**g`, porque la cinta ya trae pases.

Hay otras 4:

- `enumerate` les pone número, desde el 0.
- `zip` junta 2 cintas por parejas, hasta que se acaba la corta.
- `rev` empieza por el final.
- `take(2)` deja pasar las 2 primeras.
:::

:::pregunta R16.45

:::pantalla Quien recoge al final

Al final de la cinta hay alguien que **recoge**. Es el [[consumidor]]:

- `sum` las suma y `count` las cuenta. `max` da la mayor, en un `Option`: puede no haber ninguna.
- `any` dice si alguna cumple algo, y `all`, si lo cumplen todas. `find` da la primera que cumple, o `None`.
- [[collect|`collect`]] llega con un **carro** y las guarda todas.

:::facil
Al final de la cinta alguien **recoge**. Es el [[consumidor]]:

- `sum` las suma y `count` las cuenta.
- `max` da la mayor, en un `Option`: puede no haber ninguna.
- `any` dice si alguna cumple algo. `all`, si lo cumplen todas.
- `find` da la primera que cumple, o `None`.
- [[collect|`collect`]] las guarda todas en un **carro**.
:::

```rust salida
fn main() {
    let kilos = vec![12, 45, 8];
    let total: u32 = kilos.iter().sum();
    let alguna = kilos.iter().any(|k| *k > 40);
    let mayor = kilos.iter().max();
    println!("{total}, {alguna}, {mayor:?}");
    let cinta = kilos.iter().map(|k| k - 2);
    let carro: Vec<u32> = cinta.collect();
    println!("{carro:?}");
}
```

```text
65, true, Some(45)
[10, 43, 6]
```

El carro puede ser un `Vec`, un `String`, un `HashMap`… Por eso lleva un **cartel** con su tipo: `Vec<u32>`. A `sum` le pasa igual. Sin cartel, artículo E0283:

:::facil
El carro puede ser un `Vec`, un `String` o un `HashMap`.
Por eso escribes su tipo, como en un **cartel**: `Vec<u32>`.
A `sum` le pasa igual. Sin el tipo, artículo E0283:
:::

:::dialogo escribano
«¿En qué lo guardo, si me permite?»
:::

:::pregunta R16.21

:::pantalla Lata a lata

Si nadie recoge, la cinta **no se mueve**. Da igual cuántas estaciones tenga, o que la guardes en una variable:

:::facil
Si nadie recoge, la cinta **no se mueve**.
Da igual cuántas estaciones tenga. Da igual que la guardes en una variable:
:::

```rust fragmento
let pedidos = vec![3, 1];
pedidos.iter().map(|p| p * 12);
```

Compila, no hace nada y sale un aviso: «unused `Map` that must be used», hay un `Map` sin usar. Y una nota: *iterators are lazy and do nothing unless consumed*. Los iteradores son perezosos: no hacen nada si nadie recoge. Es la [[pereza]].

Cuando alguien recoge, no se va por tandas. Se va **lata a lata**: la primera pasa por todas las estaciones antes de que entre la segunda, y no hay que guardar nada a medias. Aquí una lava y otra etiqueta:

:::facil
Compila, pero no hace nada. Sale un aviso: «unused `Map` that must be used».
Quiere decir que hay un `Map` sin usar.
Los iteradores son perezosos: no hacen nada si nadie recoge. Es la [[pereza]].

Cuando alguien recoge, se va **lata a lata**.
La primera pasa por todas las estaciones. Después entra la segunda.
No hay que guardar nada a medias.
Aquí una estación lava y otra etiqueta:
:::

:::visual G16-lavar-y-etiquetar

:::pregunta R16.43

:::pantalla El plan de esta noche

:::dialogo jefe
«El día del Banco se sale por este muelle. Y lo que más pesa, lo primero.»
:::

`sort_by` ordena el estante. Su navaja recibe dos latas y dice cuál va antes: con `a.cmp(b)`, la menor, y con `b.cmp(a)`, la mayor. `sort_by_key` compara un solo dato de cada una:

:::facil
`sort_by` ordena el estante. Su closure recibe 2 latas y dice cuál va antes:

- Con `a.cmp(b)`, la menor.
- Con `b.cmp(a)`, la mayor.

`sort_by_key` compara un solo dato de cada una:
:::

```rust salida
fn main() {
    let mut kilos = vec![4, 10, 6];
    kilos.sort_by(|a, b| b.cmp(a));
    println!("{kilos:?}");
    let mut latas = vec!["sardina", "mero", "bonito"];
    latas.sort_by_key(|lata| lata.len());
    println!("{latas:?}");
}
```

```text
[10, 6, 4]
["mero", "bonito", "sardina"]
```

Un bucle y una cadena de estaciones pueden dar lo mismo, e igual de rápido:

:::facil
Un bucle y una cadena de estaciones pueden dar lo mismo. Van igual de rápido:
:::

```rust salida
fn main() {
    let cajas = [4, 10, 6];
    let mut latas = 0;
    for c in &cajas {
        latas += c * 12;
    }
    let otra: i32 = cajas.iter().map(|c| c * 12).sum();
    println!("{latas} y {otra}");
}
```

```text
240 y 240
```

La cadena se lee mejor si cada paso hace una cosa. El `for`, si cada vuelta hace varias.

:::facil
Usa la cadena si cada paso hace una cosa.
Usa el `for` si cada vuelta hace varias.
:::

:::regla
Si nadie recoge, la cinta no se mueve.
:::

:::escribano
Esta noche miraré quién recoge al final. Un carro sin cartel, artículo E0283.
:::

:::cuaderno
Una *closure* usa lo que tiene alrededor. `iter()` presta e `into_iter()` entrega. Sin nadie que recoja, no pasa nada.
:::
