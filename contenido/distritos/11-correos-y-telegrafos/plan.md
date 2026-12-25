+++
titulo = "Léelo antes de abrirlo"
personaje = "jefe"
libro = ["9.1", "9.2", "9.3"]
minutos = 10
sin_chuleta = ["R12.9", "R12.10"]
+++

:::pantalla Dos clases de fallo

:::dialogo jefe
«Si alguien escribe mal un impreso, se le da otro. Si se rompe la máquina de clasificar, se para todo. No confundas una cosa con la otra.»
:::

En un programa también hay dos clases de fallo:

- Lo que puede pasar en un uso normal, como un número mal escrito. Se **cuenta** a quien llamó, y el programa sigue. Para eso está `Result`, en la pantalla siguiente.
- Lo que solo puede pasar porque quien programó se equivocó. Seguir sería peor. Se **para** con [[panic|`panic!`]], que es llamar tú a la inspectora.

Aquí, a una función le llega un paquete que no puede existir:

:::visual G12-parar-en-seco

El [[panico|pánico]] no sale solo de `franqueo`, como un `return`: para el programa entero.

:::pregunta R12.11

:::pantalla Un telegrama

:::dialogo reme
«Aquí trabajé yo. Un telegrama trae lo que pediste, o el motivo de que no pueda ser.»
:::

Eso es un [[result|`Result`]], un `enum` con dos variantes: [[ok|`Ok(valor)`]] y [[err|`Err(motivo)`]]. Así contesta [[parse|`parse`]], que saca un número de un texto. Entre `<>` va el tipo:

:::visual G12-el-telegrama

Un `Err` **no detiene nada**. Y un `Result` no es su valor: `"7".parse::<u32>()` no es un 7, sino un telegrama que lo trae. Usarlo como número es el artículo E0308.

El motivo viene en inglés, porque lo escribe la biblioteca de Rust:

- `invalid digit found in string`: algún carácter no es una cifra.
- `cannot parse integer from empty string`: no hay nada escrito.

Los del sistema, como un disco lleno, salen en el idioma del equipo.

:::pregunta R12.12

:::pantalla Abrir a lo bruto

[[unwrap|`unwrap()`]] y [[expect|`expect("nota")`]] abren sin mirar, igual un apartado que un telegrama. De un `Some` o de un `Ok` sale el valor. El Palanca no ha mirado si lo hay:

:::visual G12-el-apartado-del-palanca

:::dialogo palanca
«¿Y yo qué sabía que el telegrama venía vacío?»
:::

`expect("falta la hora")` hace lo mismo, y añade tu nota al parte de la inspectora: `falta la hora: ParseIntError { kind: Empty }`. Esa nota es para quien **programa**. A quien usa el programa se le habla con un `match` y un `println!`.

¿Cuándo valen? En una prueba o en un borrador. También cuando sabes que el valor está: entonces, `expect`, y en la nota, por qué. Con lo que escribe otra persona, nunca.

:::pantalla El tubo neumático

A veces, tu función no sabe qué hacer con un error. Entonces se lo devuelve a quien la llamó: lo [[propagar|propaga]]. Eso hace [[interrogacion|`?`]], detrás de un telegrama:

- Si es un `Ok`, lo abre, y la función sigue con el valor.
- Si es un `Err`, lo devuelve por el tubo, y la función acaba ahí, como con un `return`.

La firma dice qué error puede volver. El de `parse` es [[parse-int-error|`ParseIntError`]], y su nombre se trae con `use std::num::ParseIntError;`. Aquí, el segundo número está mal escrito:

:::visual G12-el-tubo

`is_err()` dice si un telegrama es un `Err`.

:::dialogo palanca
«Entonces `?` atrapa los errores.»
:::

:::dialogo reme
«No se queda ninguno. Los manda a otra ventanilla, y allí alguien tiene que leerlos.»
:::

:::pregunta R12.37

:::pantalla ¿Adónde va el tubo?

El tubo devuelve un telegrama. Por eso `?` solo se puede poner donde la firma promete uno, detrás de `->`. En una función que no devuelve nada, **el tubo no lleva a ninguna parte**: artículo E0277.

Con los apartados pasa igual. Detrás de un `Option`, `?` saca lo que hay en `Some`, o devuelve `None`. La función tiene que prometer un `Option`.

Un `main` corriente no devuelve nada, y ahí no se puede escribir `?`. Pero su firma también puede prometer un `Result`:

:::visual G12-main-tambien-contesta

Si llega un `Err`, el programa acaba y enseña el error como lo haría `{:?}`: `Error: ParseIntError { kind: Empty }`.

:::pregunta R12.38

:::pantalla Cambiar el motivo

Un apartado vacío no dice por qué. [[ok-or|`ok_or`]] lo convierte en un telegrama, con el motivo que tú le des:

:::visual G12-del-apartado-al-telegrama

[[map-err|`map_err`]] cambia el motivo de un `Err` por otro, y a un `Ok` no lo toca:

```rust salida
fn leer_piso(texto: &str) -> Result<u32, String> {
    texto.parse::<u32>().map_err(|e| format!("Piso: {e}"))
}

fn main() {
    println!("{:?}", leer_piso("4"));
    println!("{:?}", leer_piso("ático"));
}
```

```text
Ok(4)
Err("Piso: invalid digit found in string")
```

Lo de `|e|` es una navajita que se estudia en la Conservera. Aquí, `e` es el motivo de antes, y lo de detrás de las barras, el nuevo.

El motivo tiene que ser del tipo que promete la firma. `?` lleva un traductor, [[from|`From`]]: de un `&str` hace un `String`, pero de un `ParseIntError` no sabe, y es el artículo E0277. Primero `map_err(...)`, y detrás, `?`.

:::pantalla Los motivos de la casa

:::dialogo jefe
«Un motivo escrito en una frase lo entiende una persona. Un programa necesita casillas.»
:::

Con un `String`, quien recibe el error solo puede enseñarlo. Para hacer una cosa u otra según lo que haya pasado, el motivo es un `enum` tuyo, con una variante para cada fallo:

:::visual G12-los-motivos-de-la-casa

Cada variante lleva el dato que haga falta, y la frase la escribe quien habla con la gente.

El `match` pide una rampa para cada motivo. Si mañana añades otro, el Escribano te dirá dónde falta.

Estos motivos también sirven con `ok_or`: `ok_or(Fallo::SinSello)?` devuelve ese si el apartado está vacío.

:::pantalla El plan de esta noche

Esta noche, un telegrama: el que dice a qué hora se abre la cámara del Banco Central.

:::dialogo jefe
«Solo ese. Lo demás son cartas de otros, y no se leen.»
:::

```rust salida
fn leer_hora(apartado: Option<&str>) -> Result<u32, String> {
    let texto = apartado.ok_or("no ha llegado nada")?;
    texto.parse().map_err(|e| format!("{texto}: {e}"))
}

fn main() {
    for apartado in [None, Some("tarde"), Some("9")] {
        match leer_hora(apartado) {
            Ok(hora) => println!("Se abre a las {hora}"),
            Err(motivo) => println!("Otra vez: {motivo}"),
        }
    }
}
```

```text
Otra vez: no ha llegado nada
Otra vez: tarde: invalid digit found in string
Se abre a las 9
```

:::regla
Lo que puede pasar cualquier día, `Result`. Un programa mal escrito, pánico.
:::

:::escribano
Esta noche vigilaré los tubos. Si usa un telegrama como si fuera su valor, artículo E0308. Si pone un `?` donde la firma no promete nada, o con un motivo que no sé traducir, E0277.
:::

:::cuaderno
Un `Result` trae `Ok(valor)` o `Err(motivo)`: se lee con `match`. `unwrap` y `expect` entran en pánico con un `Err`. `?` lo devuelve a quien llamó, si la firma lo promete. `ok_or` y `map_err` ponen el motivo.
:::
