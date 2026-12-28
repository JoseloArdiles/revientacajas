+++
titulo = "La cinta tiene que caber"
personaje = "jefe"
libro = ["10.3"]
minutos = 10
sin_chuleta = ["R14.9", "R14.12"]
+++

:::pantalla Cada cosa tiene su cinta

:::dialogo jefe
«Aquí arriba se ve pasar el tiempo. En un programa también, si sabes dónde mirar.»
:::

Imagina una **cinta de tiempo** junto al código, que dice de qué línea a qué línea vale cada cosa:

- La de un dueño va de su `let` a la `}` de su bloque.
- La de un pase, de donde nace a su **último uso**.

En inglés se llama [[lifetime|*lifetime*]], y hay una sola regla: la cinta de un pase tiene que caber dentro de la de su dueño. Aquí cabe:

:::facil
Imagina una **cinta de tiempo** al lado del código.
Dice de qué línea a qué línea vale cada cosa:

- La de un dueño va de su `let` a la `}` de su bloque.
- La de un pase (una referencia) va de donde nace a su **último uso**.

En inglés se llama [[lifetime|lifetime]].
Hay una sola regla: la cinta del pase cabe dentro de la cinta de su dueño.
Aquí cabe:
:::

:::visual G14-dos-cintas

Nadie alarga una cinta: solo se mira lo que ya pone en el código. Si no cabe, lo que se cambia es el código.

:::facil
Una cinta solo cuenta lo que ya pone en el código. No se puede alargar.
Si no cabe, cambias el código.
:::

:::pantalla El dueño se va antes

A veces el pase se usa cuando su dueño ya no está. Su cinta sobresale por abajo:

:::facil
A veces usas un pase cuando su dueño ya no está.
La cinta del pase sobresale por abajo:
:::

```rust no-compila E0597@5
fn main() {
    let mut toques = Vec::new();
    for hora in 1..4 {
        let toque = hora * 2;
        toques.push(&toque);
    }
    println!("{toques:?}");
}
```

Cada `toque` se va en la `}` de su vuelta, y la lista guarda pases a algo que ya no existe: artículo E0597. Un pase no retiene a nadie. Se arregla de tres maneras:

- Usar el pase antes de esa `}`.
- Declarar antes al dueño, fuera del bloque.
- No prestar, y guardar el valor: `toques.push(toque)`.

Prueba a ajustar las cintas:

:::facil
Cada `toque` desaparece en la `}` de su vuelta.
La lista guarda pases a algo que ya no existe: artículo E0597.
Un pase no retiene a su dueño. Hay 3 arreglos:

- Usar el pase antes de esa `}`.
- Crear antes al dueño, fuera del bloque.
- No prestar, y guardar el valor: `toques.push(toque)`.

Prueba a ajustar las cintas:
:::

:::visual M4-turno-de-guardia

:::pregunta R14.37

:::pantalla El hilo de latón

Una función recibe dos pases y devuelve uno de los dos. Quien la llama necesita saber qué dueños tienen que seguir ahí, y eso se dice en la firma.

La [[anotacion-de-lifetime|anotación `'a`]] es un **hilo de latón** que ata cintas. Se lee «a», y se anuncia en `<'a>`, como la `T` de los moldes:

:::facil
Una función recibe 2 pases y devuelve uno de ellos.
Quien la llama necesita saber qué dueños tienen que seguir ahí.
Lo dice la firma, con la [[anotacion-de-lifetime|anotación `'a`]].

`'a` es como un **hilo de latón** que ata cintas.
Se lee «a». Se anuncia en `<'a>`, como la `T` de los moldes:
:::

:::visual G14-el-hilo-de-laton

La salida vale mientras valgan **las dos** entradas atadas. El Escribano no mira cuál saldrá esta noche: solo lee la firma. Y una entrada que nunca sale no se ata.

:::facil
La salida vale mientras valgan **las 2** entradas atadas.
El Escribano (el compilador) solo lee la firma. No mira cuál sale.
Una entrada que nunca sale no se ata.
:::

:::dialogo palanca
«Pues un `'a` bien largo, y que el texto aguante hasta mañana.»
:::

:::dialogo reme
«Un hilo no retiene a nadie. `'a` no es un rato que elijas: es un nombre, y dice qué va atado a qué.»
:::

:::pregunta R14.38

:::pantalla Los tres sellos

:::dialogo jefe
«Ya has devuelto pases sin escribir un solo hilo. ¿Quién los ponía?»
:::

El Escribano. Tiene tres sellos, y los pone en este orden. Es la [[elision|elisión]]:

1. Cada pase que entra recibe su hilo.
2. Si solo entra uno, la salida se ata a él.
3. Si uno es `&self`, la salida se ata a `self`.

Con un solo pase, basta el segundo:

:::facil
Los ponía el Escribano (el compilador).
Tiene 3 sellos, que son 3 reglas. Las usa en este orden.
Es la [[elision|elisión]]:

1. Cada pase que entra recibe su hilo.
2. Si solo entra uno, la salida se ata a él.
3. Si uno es `&self`, la salida se ata a `self`.

Con un solo pase, basta el segundo sello:
:::

:::visual G14-los-tres-sellos

En un método manda el tercero, aunque entre otro pase:

:::facil
En un método manda el tercero, aunque entre otro pase:
:::

:::visual G14-el-sello-de-la-ficha

¿Sigue suelta después de los tres? Entonces el hilo lo escribes tú: artículo E0106. Y también si un método devuelve algo que no es de `self`, porque el tercer sello lo ata mal. Casi nunca hace falta más.

:::facil
A veces los 3 sellos no bastan. Entonces el hilo lo escribes tú: artículo E0106.
También lo escribes si un método devuelve algo que no es de `self`.
Casi nunca hace falta más.
:::

:::pregunta R14.19

:::pantalla Una ficha que mira

Una ficha puede guardar un pase, y no un texto suyo. En los campos no hay sellos: el hilo se escribe siempre. Se anuncia detrás del nombre y se usa en el campo:

:::facil
Una ficha (un `struct`) puede guardar un pase a un texto de otro.
En los campos no hay sellos: el hilo se escribe siempre.
Se anuncia detrás del nombre y se usa en el campo:
:::

:::visual G14-una-ficha-con-un-recorte

La ficha va atada a ese texto. No puede durar más que él, y mientras alguien la use, el texto no se cambia ni se entrega.

Sus métodos van en `impl<'a> Aviso<'a>`: el primer `<'a>` anuncia el hilo, y el segundo lo usa.

:::facil
La ficha va atada a ese texto. No puede durar más que él.
Mientras alguien use la ficha, el texto no se cambia ni se entrega.

Sus métodos van en `impl<'a> Aviso<'a>`.
El primer `<'a>` anuncia el hilo. El segundo lo usa.
:::

:::dialogo reme
«¿No quieres hilos? Guarda un `String`. Hay que copiar el texto, pero es suyo, y se acabó. Para empezar vale igual.»
:::

:::pregunta R14.39

:::pantalla Pintado en la pared

Las letras de un [[literal]] no están en la taquilla de nadie. Están pintadas en la pared del programa, y ahí siguen toda la noche. Ese hilo tiene un nombre fijo: [[static|`'static`]].

Por eso una función puede devolver un rótulo sin haber recibido ningún pase:

:::facil
Las letras de un [[literal]] van dentro del propio programa.
Es como si estuvieran pintadas en la pared: siguen ahí toda la noche.
Ese hilo tiene un nombre fijo: [[static|`'static`]].

Por eso una función puede devolver un rótulo sin recibir ningún pase:
:::

:::visual G14-pintado-en-la-pared

:::dialogo palanca
«Entonces pongo `'static` en todas las firmas, y arreglado.»
:::

:::dialogo reme
«`'static` dice que las letras ya están en la pared. No las pinta. Con un `String`, no compila.»
:::

A veces lo propone el propio Escribano en su `help:`. Eso es una sugerencia, y no siempre acierta: se aplica si tiene sentido, se vuelve a compilar y se vuelve a leer lo que diga.

:::facil
A veces el Escribano (el compilador) propone `'static` en su `help:`.
Es una sugerencia, y no siempre acierta.
Aplícala si tiene sentido. Después compila otra vez y lee lo que diga.
:::

:::pantalla Se entrega entero

Lo que fabrica una función se va con ella, y ningún hilo lo evita:

:::facil
Lo que fabrica una función desaparece con ella. Ningún hilo lo evita:
:::

```rust no-compila E0515@3
fn repetir(toque: &str) -> &str {
    let doble = format!("{toque}, {toque}");
    &doble
}

fn main() {
    println!("{}", repetir("talán"));
}
```

`doble` se va en la `}`, y el pase no llevaría a nada: artículo E0515. Se entrega entero, con su llave: `-> String`, y al final `doble`, sin `&`.

Para decidir, mira de dónde sale. Si es un trozo de lo que ha entrado, un pase. Si lo acabas de fabricar, un `String`.

:::facil
`doble` desaparece en la `}`. El pase no llevaría a nada: artículo E0515.
Se entrega el texto entero: `-> String`, y al final `doble`, sin `&`.

Para decidir, mira de dónde sale:

- Si es un trozo de lo que ha entrado, devuelve un pase.
- Si lo acabas de fabricar, devuelve un `String`.
:::

:::dialogo jefe
«Y todo esto es papeleo del Escribano. Cuando el programa echa a andar, no queda ni un hilo.»
:::

No hay cintas que medir al ejecutar, y el programa no va más lento por ellas.

:::facil
Las cintas solo se miran al compilar.
El programa no va más lento por ellas.
:::

:::pantalla El plan de esta noche

Las agujas de la torre mandan sobre todos los relojes de Herrumbre, también sobre el de la cámara del Banco. Esta noche los ponemos de acuerdo.

:::facil
Las agujas de la torre mandan sobre todos los relojes de Herrumbre.
También sobre el de la cámara del Banco.
Esta noche los ponemos de acuerdo.
:::

:::dialogo jefe
«La hora buena está en los partes del vigilante. Se miran, y se dejan donde estaban.»
:::

```rust salida
struct Parte<'a> {
    hora: &'a str,
    texto: &'a str,
}

fn leer<'a>(linea: &'a str) -> Parte<'a> {
    Parte {
        hora: &linea[..5],
        texto: &linea[6..],
    }
}

fn main() {
    let linea = String::from("06:00 pasa el tranvía");
    let parte = leer(&linea);
    println!("A las {}, {}", parte.hora, parte.texto);
}
```

```text
A las 06:00, pasa el tranvía
```

`parte` no copia nada: mira dos trozos de `linea`.

:::facil
`parte` no copia nada. Mira 2 trozos de `linea`.
:::

:::regla
La cinta del pase cabe en la de su dueño.
:::

:::escribano
Esta noche mediré las cintas. Si un pase dura más que su dueño, artículo E0597. Si una firma no dice de quién es lo que devuelve, E0106.
:::

:::cuaderno
Un *lifetime* dice hasta dónde vale un pase. `'a` ata la salida a las entradas, y no alarga nada. Lo que fabrica una función se devuelve entero.
:::
