+++
titulo = "Un molde y una insignia"
personaje = "jefe"
libro = ["10.1", "10.2", "18.2"]
minutos = 10
sin_chuleta = ["R13.8", "R13.9"]
+++

:::pantalla El molde ajustable

:::dialogo jefe
«En esta fragua no hay un molde para cada pieza. Hay uno, y se ajusta.»
:::

Una función con `lista: &[i32]` solo vale para números. Para textos habría que escribir otra casi igual, o hacer un solo [[generico|genérico]]. El `<T>` de detrás del nombre anuncia un hueco:

:::facil
Una función con `lista: &[i32]` solo vale para números.
Para textos hace falta otra función.
O una sola función [[generico|genérica]], que vale para los 2.
Es como un molde con un hueco. `<T>` anuncia el hueco:
:::

:::visual G13-el-molde

Al compilar, el cerrajero talla **una copia por cada tipo** que se usa. No una por llamada. Cuando el programa empieza ya están hechas: no hay nada que adivinar, y no se tarda más.

`T` no es un tipo en el que quepa todo, sino un hueco. En cada uso lo ocupa uno concreto. Y sin el `<T>`, el Escribano buscaría un tipo llamado `T`, que no existe: artículo E0425.

:::facil
Al compilar, el cerrajero (el compilador) talla **una copia por cada tipo** que usas.
No hace una por llamada.
Al ejecutar ya están hechas. Por eso el programa no tarda más.

En `T` no cabe todo. En cada uso, `T` es un solo tipo.
Sin el `<T>`, el Escribano busca un tipo llamado `T`. No existe: artículo E0425.
:::

:::pregunta R13.38

:::pantalla Formularios ajustables

Ya has usado moldes así. En un `Vec<char>`, la `T` de `Vec<T>` es `char`. En un `Option<f64>`, es `f64`. Y `Result<T, E>` tiene dos huecos: uno para el valor, y otro para el motivo.

Un `struct` tuyo también puede llevar un hueco. Se anuncia detrás de su nombre, y se usa en los campos:

:::facil
Ya has usado moldes así:

- En un `Vec<char>`, la `T` de `Vec<T>` es `char`.
- En un `Option<f64>`, es `f64`.
- `Result<T, E>` tiene 2 huecos: el valor y el motivo del error.

Un `struct` tuyo también puede tener un hueco.
Se anuncia detrás de su nombre y se usa en los campos:
:::

:::visual G13-el-par-a-medida

Los dos pares caben en el mismo programa, porque son dos tipos distintos: un `Par<i32>` y un `Par<char>`.

:::facil
Los 2 pares caben en el mismo programa.
Son 2 tipos distintos: `Par<i32>` y `Par<char>`.
:::

:::dialogo palanca
«Si `T` puede ser cualquier cosa, meto un número a la izquierda y una letra a la derecha.»
:::

:::dialogo reme
«Cualquier cosa, pero una sola en cada par. Para dos tipos hacen falta dos letras: `struct Par<T, U>`.»
:::

:::pantalla La insignia

:::dialogo jefe
«En este barrio nadie pregunta de qué familia vienes. Miran la insignia de tu puerta, que dice lo que sabes hacer.»
:::

Eso es un [[trait|*trait*]]: la lista de lo que promete saber hacer quien lo lleva. Cada firma acaba en `;`, porque aún no se dice cómo. [[impl-for|`impl … for …`]] es el examen, y ahí se demuestra:

:::facil
La insignia es un [[trait|trait]]: una lista de lo que hay que saber hacer.
Cada firma acaba en `;`. Todavía no dice cómo se hace.
Eso se dice en el examen, que es el [[impl-for|`impl … for …`]]:
:::

:::visual G13-el-examen

Si falta algo de la lista, no hay insignia: artículo E0046, aunque el programa no lo use. Y si sobra algo, tampoco: E0407.

Un *trait* **no es una clase** de la que se hereda. No da datos ni parentesco: un yunque y una campana pueden llevar la misma insignia, y cada uno pasa su examen.

:::facil
Si falta algo de la lista, no compila: artículo E0046.
Si sobra algo, tampoco: E0407.

Un trait **no es una clase** de la que se hereda. No da datos ni parentesco.
Un yunque y una campana pueden llevar la misma insignia.
Cada uno tiene su propio `impl`.
:::

:::pregunta R13.37

:::pantalla Lo que ya viene hecho

Un *trait* también puede traer un método con su cuerpo. Es un [[metodo-por-defecto|método por defecto]], y viene con la insignia: quien no escribe el suyo se queda con ese. Quien quiera lo hace a su manera:

:::facil
Un trait también puede traer un método ya escrito.
Es un [[metodo-por-defecto|método por defecto]].
Si un tipo no escribe el suyo, usa ese:
:::

:::visual G13-viene-con-la-insignia

En el examen solo es obligatorio lo que acaba en `;`.

Lo que viene hecho puede llamar a lo que falta. En su cuerpo se puede escribir `self.nombre()` aunque el *trait* solo lo prometa: cada tipo pondrá el suyo.

:::facil
En el `impl` solo es obligatorio lo que acaba en `;`.

Un método por defecto puede llamar a los que faltan.
Puede usar `self.nombre()`, aunque el trait solo lo prometa.
Cada tipo pondrá el suyo.
:::

:::dialogo reme
«El aprendiz de la fragua copió el mismo horario en doce puertas. Y venía con la insignia.»
:::

:::pregunta R13.39

:::pantalla Solo con la insignia

Dentro de un molde solo se puede hacer lo que sepa hacer **cualquier** `T`. ¿Comparar con `>`, o sumar? No todos los tipos saben: artículo E0369, aunque hoy solo lo uses con números. El Escribano revisa el molde, no las llamadas.

Se arregla con una oferta de trabajo «solo con la insignia». Es una [[restriccion|restricción]], y [[partial-ord|`PartialOrd`]] es la insignia de saber comparar:

:::facil
Dentro de un molde solo puedes hacer lo que sabe hacer **cualquier** `T`.
No todos los tipos se pueden comparar con `>`, ni sumar: artículo E0369.
El Escribano (el compilador) revisa el molde, no las llamadas.

Se arregla con una [[restriccion|restricción]]: pides una insignia en la firma.
[[partial-ord|`PartialOrd`]] es la insignia de saber comparar:
:::

:::visual G13-solo-con-insignia

Se pueden pedir varias, `T: Clone + PartialOrd`. Si no caben, van debajo, con [[where|`where`]]:

:::facil
Puedes pedir varias: `T: Clone + PartialOrd`.
Si no caben, van debajo, con [[where|`where`]]:
:::

```rust fragmento
fn menor<T>(a: T, b: T) -> T
where
    T: PartialOrd,
{
    if a < b { a } else { b }
}
```

Con un *trait* tuyo, `fn contratar<T: Oficio>(quien: &T)` tiene una forma corta: [[impl-trait|`fn contratar(quien: &impl Oficio)`]]. A quien no lleve la insignia no se le contrata: artículo E0277.

:::facil
La firma `fn contratar<T: Oficio>(quien: &T)` tiene una forma corta: [[impl-trait|`fn contratar(quien: &impl Oficio)`]].
Un tipo sin la insignia no puede entrar: artículo E0277.
:::

:::pantalla Las insignias de la casa

La biblioteca de Rust trae las suyas:

- [[debug|`Debug`]]: enseñarse con `{:?}`.
- `Clone`: encargar una taquilla gemela con `.clone()`.
- `Copy`: fotocopiarse al asignar. Pide también `Clone`.
- [[partial-eq|`PartialEq`]]: comparar con `==`.

Con `#[derive(...)]`, el Escribano hace ese examen por ti, campo por campo.

En la Jefatura, una ficha con dos números **no** se fotocopiaba: con `let otra = caja;`, `caja` ya no servía, y era el E0382. El tamaño no cuenta. `Copy` se pide:

:::facil
Rust trae sus propias insignias:

- [[debug|`Debug`]]: enseñarse con `{:?}`.
- `Clone`: hacer una copia con `.clone()`.
- `Copy`: copiarse sola al asignar. Pide también `Clone`.
- [[partial-eq|`PartialEq`]]: comparar con `==`.

Con `#[derive(...)]`, el Escribano escribe ese `impl` por ti.

Una ficha con 2 números **no** se copia sola.
Con `let otra = caja;`, `caja` ya no sirve: artículo E0382.
El tamaño no cuenta. `Copy` se pide:
:::

:::visual G13-la-fotocopia-se-pide

:::dialogo palanca
«Pues se lo pido a todo.»
:::

:::dialogo reme
«A una ficha con un `String` dentro no puedes. Un `String` tiene llave, y las llaves no se fotocopian.»
:::

:::pregunta R13.7

:::pantalla Tu propio cartel

[[display|`Display`]] es la insignia de `{}`. **No se puede derivar**: `#[derive(Display)]` no existe, porque el Escribano no sabe cómo quieres presentarte. Lo escribes tú, con [[write|`write!`]]:

:::facil
[[display|`Display`]] es la insignia de `{}`.
**No se puede derivar**: `#[derive(Display)]` no existe.
El Escribano no sabe cómo quieres presentar tu tipo.
Lo escribes tú, con [[write|`write!`]]:
:::

:::visual G13-el-cartel-propio

`use std::fmt;` trae el nombre, para poder escribir `fmt::Display`. `write!` escribe en `f`, y no en la pantalla. Va sin `;`, porque lo que contesta es lo que devuelve `fmt`.

¿Y un estante con piezas de tipos distintos? En un `Vec<Relojera>` solo caben relojeras. Con [[dyn|`dyn`]] se contrata por insignia, sin saber quién vendrá:

:::facil
`use std::fmt;` trae el nombre, para escribir `fmt::Display`.
`write!` escribe en `f`, no en la pantalla.
Va sin `;`, porque su resultado es lo que devuelve `fmt`.

En un `Vec<Relojera>` solo caben relojeras.
Con [[dyn|`dyn`]] caben tipos distintos que lleven la misma insignia:
:::

:::visual G13-contratar-por-insignia

[[box|`Box::new(...)`]] mete cada pieza en una taquilla y guarda la llave. Así todas ocupan lo mismo en el estante.

:::facil
[[box|`Box::new(...)`]] mete cada pieza en una taquilla, en el montículo.
El `Vec` solo guarda las llaves. Todas ocupan lo mismo.
:::

:::simplificado
Aquí sí se mira algo al ejecutar: el libro del gremio, donde pone cómo lo hace cada cual.
:::

:::pantalla El plan de esta noche

Esta noche, el gremio de cerrajeros nos examina. Sin su visto bueno, en este barrio nadie presta una herramienta ni guarda un secreto.

:::dialogo jefe
«Aquí no se fuerza ninguna puerta. Se demuestra lo que sabes, y te abren.»
:::

```rust salida
trait Oficio {
    fn tarifa(&self) -> u32;

    fn cobrar(&self, horas: u32) -> u32 {
        self.tarifa() * horas
    }
}

struct Herrero;
struct Relojera;

impl Oficio for Herrero {
    fn tarifa(&self) -> u32 {
        6
    }
}

impl Oficio for Relojera {
    fn tarifa(&self) -> u32 {
        10
    }
}

fn contratar(quien: &impl Oficio) {
    println!("Dos horas: {} monedas", quien.cobrar(2));
}

fn main() {
    contratar(&Herrero);
    contratar(&Relojera);
}
```

```text
Dos horas: 12 monedas
Dos horas: 20 monedas
```

:::regla
Dentro de un molde, solo lo que prometa la insignia.
:::

:::escribano
Esta noche vigilaré los exámenes. Si falta algo de la lista, artículo E0046. Si su molde compara sin haberlo pedido, E0369. Y si contrata a quien no lleva la insignia, E0277.
:::

:::cuaderno
`<T>` es un hueco: en cada uso, un tipo. Un *trait* dice qué hay que saber hacer, y su `impl` lo demuestra. `T: PartialOrd` pide una insignia. `#[derive]` te la consigue; `Display` lo escribes tú.
:::
