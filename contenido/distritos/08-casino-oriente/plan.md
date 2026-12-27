+++
titulo = "Cada ficha, por su rampa"
personaje = "jefe"
libro = ["6.1", "6.2", "6.3", "19.3"]
minutos = 10
sin_chuleta = ["R09.10", "R09.12"]
+++

:::pantalla El selector

:::dialogo jefe
«En el Casino Oriente todo da vueltas. Pero fíjate en la ruleta: siempre se para en un solo sitio.»
:::

Un `struct` guarda todos sus datos a la vez. Otras veces hace falta lo contrario: esto **o** lo otro. Una caja es una hucha, o es la de un banco, pero no las dos cosas. Para eso están las [[enum|enumeraciones]], que se escriben con `enum`:

:::visual G09-el-selector

Cada posición es una [[variante]], y se nombra con su tipo delante: `TipoCaja::Hucha`.

No es el texto `"Hucha"`. En un texto cabe cualquier errata; una variante que no está en la lista no compila.

:::pregunta R09.9

:::pantalla Posiciones con compartimento

Una posición puede llevar algo dentro, y cada una decide qué:

:::visual G09-con-compartimento

`Probar(u32)` lleva un dato sin rótulo, como una [[struct-de-tupla|estructura de tupla]]. `Sonando { segundos: u32 }` lo lleva con nombre, como las fichas de la Jefatura. Y `Silencio` no lleva nada.

El compartimento se llena al crear el valor. Si lo hay, no se puede dejar para luego; si no lo hay, no cabe nada.

:::dialogo palanca
«Entonces, dos mensajes que llevan cosas distintas ¿son de dos tipos distintos?»
:::

:::dialogo jefe
«No. Son dos posiciones del mismo selector.»
:::

:::pregunta R09.11

:::pantalla Una rampa por posición

Para hacer una cosa u otra según la posición, está [[match|match]]. Son las rampas de debajo de la mesa:

:::visual G09-una-rampa-por-posicion

Cada línea es un [[brazo]]: a la izquierda de `=>`, lo que admite; a la derecha, lo que entrega.

Un `match` es [[exhaustivo]]: lleva una rampa para cada posición. ¿Y si una se queda sin la suya? El Escribano no deja abrir la mesa:

:::visual G09-falta-una-rampa

Es el artículo E0004, y viene muy bien. El día que añadas una variante, te dirá qué `match` tienes que cambiar.

Ahora te toca a ti poner las puertas:

:::visual M3-puertas-del-casino

:::pantalla La primera que encaja

El valor cae como una ficha de la ruleta: prueba las rampas de arriba abajo, entra por la **primera** que encaja y ya no toca las demás.

Lo que admite cada una es un [[patron|patrón]]. Puede pedir un valor exacto, como `Usar('e')`, o ponerle nombre a lo que haya en el compartimento, como `Usar(otra)`:

:::visual G09-la-primera-que-encaja

Una rampa puede admitir varios casos: `'a' | 'b'` es la `a` o la `b`. Con números vale también un rango, como `2..=8`.

El patrón `_` es el [[comodin|cajón de restos]]: lo admite todo. Mira lo que pasa si se pone arriba:

:::visual G09-el-cajon-de-restos

Deja `_` para el final. Y si las variantes son pocas, nómbralas: con `_`, la que añadas mañana caerá ahí sin que nadie te avise.

:::pregunta R09.37

:::pantalla El apartado de correos

:::dialogo reme
«En mi apartado de correos hoy no había carta. Y no haber carta no es lo mismo que una carta en blanco.»
:::

Un dato puede faltar: una pista que nadie ha encontrado, por ejemplo. Para eso Rust ya trae hecho un `enum`, [[option|Option]]. Si hay algo dentro, es [[some|`Some(7)`]]; si no, [[none|`None`]].

:::visual G09-el-apartado-cerrado

Un `Option<u32>` no es un número. Podría estar vacío, así que primero se mira. Con un `match` bastan dos brazos: `Some(n)` y `None`.

`None` tampoco es 0. Un 0 es una carta en la que alguien ha escrito un 0.

[[unwrap|`unwrap()`]] abre el apartado a lo bruto: si está vacío, llega la inspectora.

:::pantalla Mirar antes de abrir

Si solo te interesa que haya carta, un `match` entero es mucho. [[if-let|`if let`]] prueba un solo patrón:

:::visual G09-mirar-antes-de-abrir

Si encaja, entra con la carta en la mano. Si no, va al `else`; y si no hay `else`, el programa sigue adelante.

Con [[let-else|`let ... else`]], o hay carta o te vas:

:::visual G09-o-te-vas

La carta se queda en una variable para el resto de la función. A cambio, el bloque de `else` tiene que acabar saliendo, casi siempre con un `return`.

:::pregunta R09.38

:::pantalla La rampa con portero

A veces no basta con la posición: importa también lo que lleva. Entonces se pone un portero en la boca de la rampa, con un `if`. Es una [[guarda]]:

:::visual G09-la-rampa-con-portero

Si el portero no la deja pasar, la ficha prueba la rampa siguiente. Por eso el Escribano no cuenta con las que llevan `if`: pide otra debajo que recoja lo que ellas rechazan. Los dos puntos de `Sonando { .. }` significan «lleve lo que lleve».

Un `enum` también puede tener métodos, como las fichas de la Jefatura. El valor es `self`. Y `Self`, con mayúscula, es su tipo: `Self::Hucha` es lo mismo que `TipoCaja::Hucha`.

```rust salida
enum TipoCaja {
    Hucha,
    Banco,
}

impl TipoCaja {
    fn botin(&self) -> u32 {
        match self {
            Self::Hucha => 50,
            Self::Banco => 1000,
        }
    }
}

fn main() {
    println!("{}", TipoCaja::Hucha.botin());
    println!("{}", TipoCaja::Banco.botin());
}
```

```text
50
1000
```

:::pantalla El plan de esta noche

Esta noche, la cámara de la banca. El Palanca se ha jugado su parte en la ruleta y quiere recuperarla.

:::dialogo jefe
«Mientras la bola da vueltas, nadie mira hacia la banca. Con más de dos, da tiempo a cruzar.»
:::

```rust salida
enum Bola {
    Quieta,
    Gira(u32),
}

fn vueltas(bola: Bola) -> Option<u32> {
    match bola {
        Bola::Gira(n) if n > 2 => Some(n),
        Bola::Gira(_) => None,
        Bola::Quieta => None,
    }
}

fn main() {
    let mesas = [Bola::Gira(5), Bola::Gira(1), Bola::Quieta];
    for bola in mesas {
        if let Some(n) = vueltas(bola) {
            println!("Cruzamos: quedan {n} vueltas");
        } else {
            println!("Quietos");
        }
    }
}
```

```text
Cruzamos: quedan 5 vueltas
Quietos
Quietos
```

:::regla
Una rampa para cada variante, y gana la primera que encaja.
:::

:::escribano
Esta noche vigilaré las rampas. Si falta una, artículo E0004. Y si alguien suma con un apartado sin abrir, artículo E0369.
:::

:::cuaderno
Un `enum` está en una sola posición. `match` prueba las rampas en orden y pide una para cada variante. `Option` dice que algo puede faltar: míralo con `match`, `if let` o `let ... else`.
:::
