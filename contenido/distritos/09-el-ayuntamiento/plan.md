+++
titulo = "Atención al público"
personaje = "jefe"
libro = ["7.1", "7.2", "7.3", "7.4", "7.5", "2"]
minutos = 10
sin_chuleta = ["R10.8", "R10.10"]
+++

:::pantalla El edificio entero

:::dialogo jefe
«El Ayuntamiento es un solo edificio, con muchos departamentos y casi todas las puertas cerradas. Así se ordena también un programa grande.»
:::

El edificio entero es un [[crate|*crate*]], y los hay de dos clases:

- Un [[binario]] tiene puerta a la calle, `main`. Es un programa: empieza en `src/main.rs` y se ejecuta.
- Una [[biblioteca]] no tiene `main`: solo atiende en ventanilla a otros programas. Empieza en `src/lib.rs`.

El programa que escribes tú también es un *crate*.

Vive dentro de un [[paquete]], que puede llevar uno de cada clase. Es una carpeta con un papel que lo describe: [[cargo-toml|`Cargo.toml`]]. Ahí pone cómo se llama, qué versión es y, debajo de `[dependencies]`, qué necesita de fuera.

:::facil
Un [[crate|crate]] es como un edificio entero. Hay 2 clases:

- Un [[binario]] es un programa que se ejecuta. Tiene `main`, y empieza en `src/main.rs`.
- Una [[biblioteca]] no tiene `main`. La usan otros programas. Empieza en `src/lib.rs`.

El programa que escribes tú también es un crate.

Un [[paquete]] es una carpeta con crates dentro. Puede llevar uno de cada clase.
Lo describe [[cargo-toml|`Cargo.toml`]]: su nombre y su versión.
Debajo de `[dependencies]` dice qué necesita de fuera.
:::

:::pregunta R10.7

:::pantalla Por departamentos

Cuando el programa crece, se reparte en departamentos. Son los [[modulo|módulos]]: se escriben con `mod`, un nombre y unas llaves. Dentro van sus despachos, que son funciones, constantes y tipos. Y también otros departamentos.

Al dibujarlos sale un [[arbol-de-modulos|árbol]], como el organigrama de la pared:

:::facil
Un programa grande se reparte en [[modulo|módulos]]. Son como los departamentos del edificio.
Un módulo se escribe con `mod`, un nombre y unas llaves.
Dentro van funciones, constantes y tipos. También puede llevar otros módulos.

Si los dibujas, sale un [[arbol-de-modulos|árbol]]:
:::

:::visual G10-el-edificio

Un `mod` no se ejecuta. Solo dice dónde está cada cosa, así que su orden da igual.

Y cada uno tiene sus propios nombres:

:::facil
Un `mod` no se ejecuta. Solo dice dónde está cada cosa.
Por eso el orden de los `mod` da igual.

Cada módulo tiene sus propios nombres:
:::

:::dialogo palanca
«He pedido turno, y me han dicho que cuál de los dos.»
:::

:::dialogo reme
«Hay uno en Padrón y otro en Multas. `padron::turno()` y `multas::turno()` son dos funciones distintas.»
:::

:::pantalla Cerrado por defecto

Dentro de un módulo todo es [[privado]]. Desde fuera no se puede usar, aunque esté en el mismo programa y unas líneas más arriba. Para abrir un despacho se le pone el letrero de «Atención al [[publico|público]]», que es [[pub|`pub`]]:

:::facil
Lo que hay dentro de un módulo es [[privado]]: desde fuera no puedes usarlo.
Es así aunque esté en el mismo programa.
Para abrirlo, pones delante [[pub|`pub`]], de [[publico|público]].
Es como el letrero de «Atención al público»:
:::

:::visual G10-la-puerta-cerrada

Es el artículo E0603. Se para en la primera puerta cerrada del camino. Si hay un departamento dentro de otro, el de dentro también necesita su letrero: `pub mod`.

:::facil
Es el artículo E0603.
El Escribano (el compilador) se para en la primera puerta cerrada del camino.
Un módulo que está dentro de otro también necesita su letrero: `pub mod`.
:::

:::dialogo palanca
«¿Y la de fuera? `mod tienda` no lleva `pub`, y ahí no se ha parado.»
:::

:::dialogo jefe
«Porque `tienda` y `main` están los dos en la entrada del edificio, y desde allí se ve esa puerta. Lo que no se ve es lo de dentro.»
:::

:::pregunta R10.37

:::pantalla El sobre lacrado

Con `pub struct`, la ficha queda a la vista. Pero **cada campo decide** por su cuenta, y el que no lleva `pub` va en un sobre lacrado:

:::facil
Con `pub struct`, la ficha se ve desde fuera.
Pero **cada campo decide** por su cuenta.
Un campo sin `pub` es privado, como en un sobre lacrado:
:::

:::visual G10-el-sobre-lacrado

Es el artículo E0616. El sobre solo se abre en su departamento. Desde fuera se pide en ventanilla, con un método `pub`. Y como no se puede rellenar a mano, la ficha nueva también se pide allí: `Ladron::nuevo("El Gato")`.

:::facil
Es el artículo E0616. Ese campo solo se usa dentro de su módulo.
Desde fuera, se lo pides a un método con `pub`.

Tampoco puedes rellenar la ficha desde fuera.
La pides con una función: `Ladron::nuevo("El Gato")`.
:::

:::dialogo palanca
«¿Y qué secreto guardan?»
:::

:::dialogo jefe
«Ninguno. Se cierra para que nadie lo use mal. Con el dinero abierto, cualquiera se pone un millón por la cara.»
:::

Eso es la [[encapsulacion|encapsulación]].

Un `pub enum` es distinto: sus variantes se ven todas. Sin verlas, nadie podría ponerles una rampa.

:::facil
Cerrar los datos para que nadie los use mal se llama [[encapsulacion|encapsulación]].

Un `pub enum` es distinto: se ven todas sus variantes.
Sin verlas, no podrías escribir su `match`.
:::

:::pantalla El camino por los pasillos

Para llegar a un despacho se dice el camino, con `::` de puerta en puerta. Es la [[ruta]]. Lo que cambia es dónde se echa a andar:

- `tienda::precio()`: desde el departamento en el que estás. [[self-ruta|`self::`]] dice lo mismo.
- [[crate-ruta|`crate::`]]: desde la entrada del edificio.
- [[super|`super::`]]: desde el departamento padre, un piso más arriba.

Mira quién entra aquí sin pedir permiso:

:::facil
Para llegar a una función dices el camino, con `::` entre los nombres.
Ese camino es la [[ruta]]. Puede empezar en 3 sitios:

- `tienda::precio()` empieza en el módulo en el que estás. [[self-ruta|`self::`]] hace lo mismo.
- [[crate-ruta|`crate::`]] empieza en la entrada del edificio: el principio de tu programa.
- [[super|`super::`]] empieza en el módulo padre, que es el que contiene al tuyo.

Mira quién entra aquí sin necesitar un `pub`:
:::

:::visual G10-subir-al-departamento-padre

El que trabaja dentro entra en los despachos de sus antepasados, lleven letrero o no. Al revés, no: el departamento padre no ve lo privado de los que tiene dentro.

:::facil
Un módulo puede usar lo privado de los módulos que lo contienen.
Al revés, no: el padre no ve lo privado de los que tiene dentro.
:::

:::pregunta R10.9

:::pantalla La tarjeta de visita

Decir el camino entero cada vez cansa. Para eso está [[use|`use`]], que es una tarjeta de visita: `use tienda::precio;`, y a partir de ahí basta con `precio()`.

Una tarjeta no trae ni copia nada. El despacho sigue en su sitio, y el camino entero también vale. Tampoco abre puertas: si algo es privado, con tarjeta sigue siéndolo.

Con llaves se hacen varias a la vez. Y si dos se llaman igual, con [[as-en-use|`as`]] se le cambia el nombre a una:

:::facil
Repetir el camino entero cansa. Para eso está [[use|`use`]].
Es como una tarjeta de visita: un nombre corto que dice adónde ir.
Con `use tienda::precio;`, después basta con `precio()`.

Un `use` no copia nada. El camino entero también vale.
Tampoco abre puertas: lo privado sigue siendo privado.

Con llaves haces varias tarjetas a la vez.
Si 2 nombres son iguales, cambias uno con [[as-en-use|`as`]]:
:::

:::visual G10-la-tarjeta-de-visita

Cada departamento tiene las suyas. La tarjeta que se hace en la entrada no vale dentro de un `mod`: allí hace falta otra.

:::facil
Cada módulo tiene sus propios `use`.
Los que escribes en la entrada no valen dentro de un `mod`. Allí hace falta otro.
:::

:::dialogo palanca
«Yo me he hecho una que pone “alcalde”.»
:::

:::dialogo reme
«Ya. Y la puerta sigue cerrada.»
:::

:::pantalla Dar de alta

Los departamentos grandes van en archivos propios. El código de la tienda pasa a `src/tienda.rs`, y en `src/main.rs` queda [[dar-de-alta|`mod tienda;`]], sin llaves. Eso es darla de alta:

:::facil
Los módulos grandes van en archivos propios.
El código de la tienda pasa a `src/tienda.rs`.
En `src/main.rs` queda [[dar-de-alta|`mod tienda;`]], sin llaves.
Eso es dar de alta el módulo: le dices a Rust que existe:
:::

:::visual G10-dar-de-alta

El papel puede estar en la carpeta, pero sin ese `mod` no cuenta: artículo E0432. Un `use` no lo arregla. Y dentro de `tienda.rs` no se repite el `mod`: todo lo que hay ahí ya es de la tienda.

Otro *crate* es otro edificio, y se apunta en `Cargo.toml`, debajo de `[dependencies]`: `rand = "0.9"`. Es una [[dependencia]]. También la apunta `cargo add rand`. Si falta, no hay adónde ir:

:::facil
Sin ese `mod`, el código de `src/tienda.rs` no cuenta. Es el artículo E0432.
Un `use` no lo arregla.
Dentro de `tienda.rs` no repites el `mod`.

Un crate de fuera es otro edificio.
Se apunta en `Cargo.toml`, debajo de `[dependencies]`: `rand = "0.9"`.
Es una [[dependencia]]. También la apunta `cargo add rand`.
Si no está apuntada, el programa no compila:
:::

:::visual G10-otro-edificio

:::pregunta R10.38

:::pantalla El plan de esta noche

Esta noche, el plano maestro del Banco Central. Está en Urbanismo, en un despacho sin letrero.

:::facil
Esta noche buscamos el plano maestro del Banco Central.
Está en Urbanismo, en un despacho cerrado: no lleva `pub`.
:::

:::dialogo jefe
«Esa puerta no se fuerza. Se pide número y se pregunta en su ventanilla, que está dentro y sí puede entrar.»
:::

```rust salida
mod urbanismo {
    const PLANTA: u32 = 4;

    pub mod ventanilla {
        pub struct Resguardo {
            pub turno: u32,
            planta: u32,
        }

        impl Resguardo {
            pub fn planta(&self) -> u32 {
                self.planta
            }
        }

        pub fn pedir(turno: u32) -> Resguardo {
            let planta = super::PLANTA;
            Resguardo { turno, planta }
        }
    }
}

use urbanismo::ventanilla;

fn main() {
    let papel = ventanilla::pedir(47);
    println!("Turno {}", papel.turno);
    println!("El plano: planta {}", papel.planta());
}
```

```text
Turno 47
El plano: planta 4
```

:::regla
Todo empieza cerrado: pon `pub` solo donde haga falta.
:::

:::escribano
Esta noche vigilaré las puertas. Si entra en un despacho privado, artículo E0603. Si abre un sobre lacrado, E0616. Y si nombra un departamento sin darlo de alta, E0432.
:::

:::cuaderno
Un `mod` reparte el programa, y todo lo suyo es privado si no lleva `pub`. La ruta dice el camino, y `use` lo acorta. `mod tienda;` da de alta `tienda.rs`. Otro *crate* se apunta en `Cargo.toml`.
:::
