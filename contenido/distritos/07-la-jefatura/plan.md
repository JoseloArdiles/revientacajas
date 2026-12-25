+++
titulo = "Un formulario, muchas fichas"
personaje = "jefe"
libro = ["5.1", "5.2", "5.3"]
minutos = 10
sin_chuleta = ["R08.10", "R08.11"]
+++

:::pantalla El formulario y la ficha

:::dialogo jefe
«En la Jefatura hay una ficha de cada uno de nosotros. Y todas salen del mismo formulario.»
:::

Hasta ahora, cada dato iba en su variable: el apodo en una y el botín en otra. Una [[struct|estructura]] los junta y le pone nombre a cada uno. Se escribe con `struct`:

:::visual G08-el-formulario-y-la-ficha

El `struct` es el formulario en blanco. Dice qué [[campo|campos]] hay y de qué tipo son, y no guarda nada. Al rellenarlo sale una ficha: una [[instancia]].

Se rellena entero. Si falta un campo, no compila: artículo E0063. El orden da igual, porque cada valor va con su nombre.

:::pregunta R08.9

:::pantalla El lacre

Un campo se lee y se cambia con un punto: `caja.intentos`. Para leerlo no hace falta nada más. Para cambiarlo, sí:

:::visual G08-la-ficha-lacrada

:::dialogo jefe
«Una ficha sin `mut` está sellada con lacre. Entera, no por renglones.»
:::

¿Y si solo va a cambiar un campo? Dan ganas de ponerle `mut` a ese y dejar lo demás cerrado, pero en Rust no se puede. El `mut` va en la variable, `let mut caja`, y abre toda la ficha.

Así se ve de lejos cuáles pueden cambiar. Y cambiar un campo no toca los otros: siguen como estaban.

:::pantalla Lo demás, de la otra ficha

Hay dos maneras de escribir menos al rellenar una ficha.

La primera: si una variable se llama igual que el campo, basta con el nombre. En `Ladron { apodo, botin: 0 }`, el apodo sale de la variable `apodo`.

La segunda: `Ladron { botin: 0, ..gato }` toma de `gato` todo lo que no se ha escrito. Fíjate en cómo queda la ficha vieja:

:::visual G08-lo-demas-de-la-otra-ficha

Un número se fotocopia. Un `String` entrega su llave: `gato.botin` aún se lee, pero `gato` entero, no: es el E0382 de El Puerto.

Y con `let otra = caja;` se mueve la ficha completa, aunque dentro solo haya números.

:::pregunta R08.37

:::pantalla Fichas sin rótulos

:::dialogo reme
«En el guardarropa te dan una chapa con un 12. No pone de qué es. Ni falta que hace.»
:::

Si solo hay un dato, su nombre a veces sobra. Una [[struct-de-tupla|estructura de tupla]] dice qué lleva dentro y nada más:

:::visual G08-una-ficha-sin-rotulos

El campo se pide por su posición, desde el 0, como en una [[tupla]].

¿Y no bastaba con un `u32`? Bastaba, pero un `u32` puede ser cualquier cosa. Si una función pide un `Botin`, no se le puede entregar por error el número de una placa.

`struct Farol;` no lleva nada dentro. Parece inútil, y tendrá su sitio más adelante.

:::pregunta R08.12

:::pantalla Una copia para el taller

`println!("{gato}")` no compila: artículo E0277. Rust sabe escribir un número o un texto, pero no cómo quieres presentar una ficha tuya. ¿Con el botín? ¿Sin él?

Lo que sí puede preparar es una copia para quien programa. Se pide encima del `struct`, con `#[derive(Debug)]`. Eso es [[derivar]]:

:::visual G08-una-copia-para-el-taller

`{gato:?}` la escribe en una línea, y `{gato:#?}`, con un renglón por campo.

Salen el nombre del tipo, los campos y las comillas de los textos. No es para enseñársela a nadie: es para saber qué hay dentro cuando algo no cuadra.

:::pantalla Mirar, corregir o entregar

Un [[metodo|método]] es una función que trabaja sobre una ficha. Va dentro de `impl`, y su primer parámetro dice qué hará con ella:

- `&self` la mira: pase de visita.
- `&mut self` la corrige: pase de obra.
- `self` se la queda, con su llave. Después ya no se puede usar.

:::visual G08-mirar-corregir-o-entregar

Al llamar, [[self|self]] no se escribe entre los paréntesis. Es la ficha que va delante del punto:

```rust salida
struct Caja {
    intentos: u32,
}

impl Caja {
    fn gastar(&mut self, cuantos: u32) {
        self.intentos -= cuantos;
    }
}

fn main() {
    let mut caja = Caja { intentos: 5 };
    caja.gastar(2); // self es caja; cuantos es 2
    println!("Quedan {}", caja.intentos);
}
```

```text
Quedan 3
```

`gastar` tiene dos parámetros y se le da uno. El otro ya está dicho.

:::pregunta R08.38

:::pantalla La ventanilla de altas

Un método necesita una ficha. ¿Y quién hace la primera? Una función del propio tipo, sin `self`: una [[funcion-asociada|función asociada]]. Suele llamarse `nueva`, por costumbre.

:::visual G08-la-ventanilla-de-altas

`Self`, con mayúscula, es el tipo del `impl`: aquí, `Caja`. Ya conoces otra ventanilla: `String::from`.

Lo que cambia al llamar es el signo:

- `Caja::nueva(3)`: con `::`, se le pide al tipo.
- `caja.gastar(2)`: con un punto, a una ficha que ya existe.

:::visual G08-con-punto-o-con-dos-puntos

Una caja no da de alta otra caja: artículo E0599. Se arregla con `Caja::nueva(200)`.

:::pantalla El plan de esta noche

Esta noche corregimos la ficha del Palanca: siete robos, y no todos suyos.

:::dialogo jefe
«Antes de llamar a un método, lee su firma: ¿mira, corrige o se lleva la ficha?»
:::

```rust salida
#[derive(Debug)]
struct Ficha {
    apodo: String,
    robos: u32,
}

impl Ficha {
    fn nueva(apodo: String) -> Self {
        Self { apodo, robos: 7 }
    }

    fn corregir(&mut self) {
        self.robos -= 6;
    }

    fn entregar(self) -> String {
        self.apodo
    }
}

fn main() {
    let apodo = String::from("Palanca");
    let mut ficha = Ficha::nueva(apodo);
    ficha.corregir();
    println!("{ficha:?}");
    println!("Entregada: {}", ficha.entregar());
}
```

```text
Ficha { apodo: "Palanca", robos: 1 }
Entregada: Palanca
```

:::regla
Mira con `&self`, corrige con `&mut self` y entrega con `self`.
:::

:::escribano
Esta noche vigilaré las fichas. Si falta un campo, artículo E0063. Si está sellada y alguien escribe en ella, artículo E0594.
:::

:::cuaderno
`struct` es el formulario; cada instancia, una ficha dueña de sus campos. `mut` la abre entera. `..otra` mueve los `String`. Al tipo se le habla con `::`; a la ficha, con un punto.
:::
