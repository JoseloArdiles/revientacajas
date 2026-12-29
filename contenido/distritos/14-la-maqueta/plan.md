+++
titulo = "Primero se ensaya"
personaje = "jefe"
libro = ["11.1", "11.2", "11.3"]
minutos = 10
sin_chuleta = ["R15.7", "R15.10"]
+++

:::pantalla Un ensayo

:::dialogo montero
«Una cerradura que nadie ha probado no está cerrada. Solo lo parece.»
:::

Una [[prueba]] es un **ensayo**: una función con `#[test]` encima, que llama a otra y mira si hace lo que debe. No es cosa de expertos. Son tres líneas, y es como tener a alguien que revisa la cerradura por ti:

:::facil
Una [[prueba]] es un **ensayo**: una función con `#[test]` encima.
Llama a otra función y mira si hace lo que debe.
Son 3 líneas. Es como tener a alguien que revisa la cerradura por ti:
:::

```rust pruebas
fn relevos(horas: u32) -> u32 {
    horas / 2
}

#[test]
fn seis_horas_son_tres_relevos() {
    assert_eq!(relevos(6), 3);
}

#[test]
fn sin_horas_no_hay_relevos() {
    assert_eq!(relevos(0), 0);
}
```

```text
running 2 tests
test seis_horas_son_tres_relevos ... ok
test sin_horas_no_hay_relevos ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`ok` es una luz verde. Si falla, pone `FAILED`: una luz roja, que no para a las demás.

[[cargo-test|`cargo test`]] pasa todos los ensayos **a la vez**, y acaban en cualquier orden. Ninguno espera a otro, ni usa lo que otro ha dejado:

:::facil
- `ok` es una luz verde: la prueba va bien.
- `FAILED` es una luz roja: la prueba falla. Las demás siguen.

[[cargo-test|`cargo test`]] pasa todos los ensayos **a la vez**, y acaban en cualquier orden.
Ninguno espera a otro, ni usa lo que otro ha dejado:
:::

:::visual G15-tres-ensayos-a-la-vez

:::pantalla Tres maneras de comprobar

Lo que mira un ensayo es una [[asercion|aserción]]. Hay tres:

- `assert!(a)`: `a` es un `bool`, y tiene que ser `true`.
- `assert_eq!(a, b)`: tienen que ser iguales (*equal*).
- `assert_ne!(a, b)`: tienen que ser distintos (*not equal*).

Si no se cumple, llega la inspectora: hay un pánico, y la prueba acaba ahí, en rojo. Detrás de los valores cabe un **mensaje propio**, que solo se ve si falla:

:::facil
Lo que mira un ensayo es una [[asercion|aserción]]. Hay 3:

- `assert!(a)`: `a` es un `bool`, y tiene que ser `true`.
- `assert_eq!(a, b)`: los 2 valores tienen que ser iguales.
- `assert_ne!(a, b)`: los 2 valores tienen que ser distintos.

Si no se cumple, llega la inspectora: hay un pánico.
La prueba acaba ahí, en rojo.

Detrás de los valores puedes poner un **mensaje propio**. Solo se ve si falla:
:::

```rust pruebas
fn clave(dia: u32) -> u32 {
    dia * 4
}

#[test]
fn la_clave_de_cada_dia() {
    assert_eq!(clave(1), 4);
    assert_ne!(clave(1), clave(2));
    assert!(clave(2) < 10, "la rueda solo llega a 9");
}
```

```text
test la_clave_de_cada_dia ... ok
```

:::dialogo palanca
«¿Y si no compruebo nada?»
:::

:::dialogo montero
«Que sale verde, y no sirve para nada.»
:::

:::pantalla Leer una luz roja

Esta prueba falla, y la inspectora deja su parte:

:::facil
Esta prueba falla. Debajo está el mensaje del pánico:
:::

```rust pruebas
fn guardias(plantas: u32) -> u32 {
    plantas * 2
}

#[test]
fn en_tres_plantas() {
    assert_eq!(guardias(3), 8, "dos en cada planta");
}
```

```text
test en_tres_plantas ... FAILED

---- en_tres_plantas stdout ----
panicked at src/lib.rs:7:5:
assertion `left == right` failed: dos en cada planta
  left: 6
 right: 8
```

Dice qué prueba es y en qué línea ha fallado. [[left-y-right|`left`]] es **el primer** valor que has escrito, y `right`, **el segundo**. No quieren decir «lo que ha salido» y «lo que se esperaba»: con `assert_eq!(8, guardias(3))` saldrían al revés.

Dos por tres son seis, así que aquí se equivoca la prueba. Una luz roja solo dice que la función y la prueba **no están de acuerdo**. Cuál de las dos está mal lo miras tú.

Un `assert!` no enseña valores: repite lo que no se ha cumplido.

Con dos textos parecidos, hay que ir letra a letra:

:::facil
El mensaje dice qué prueba es y en qué línea ha fallado.

- [[left-y-right|`left`]] es **el primer** valor que has escrito.
- `right` es **el segundo**.

No quieren decir «lo que ha salido» y «lo que se esperaba».
Con `assert_eq!(8, guardias(3))` saldrían al revés.

3 por 2 son 6. Aquí se equivoca la prueba.
Una luz roja solo dice que la función y la prueba **no están de acuerdo**.
Tú miras cuál de las 2 está mal.

Un `assert!` no enseña valores. Repite lo que no se ha cumplido.

Compara 2 textos parecidos letra a letra:
:::

:::visual G15-letra-a-letra

:::pantalla Los bastidores

Las pruebas pueden ir sueltas, como hasta ahora. Pero lo normal es guardarlas al final del mismo `.rs`, en una habitación aparte: los [[mod-tests|bastidores]]. La hace `mod`, y es un [[modulo|módulo]]: un trozo del programa con su nombre y su puerta. Lo de fuera no se ve desde dentro si no se trae:

:::facil
Las pruebas pueden ir sueltas, como hasta ahora.
Lo normal es guardarlas aparte, al final del mismo `.rs`. Son los [[mod-tests|bastidores]].

Los bastidores son un [[modulo|módulo]]: un trozo del programa con su nombre. Se hace con `mod`.
Desde dentro no se ve lo de fuera. Hay que traerlo:
:::

```rust pruebas
fn llaves(puertas: u32) -> u32 {
    puertas + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siempre_sobra_una() {
        assert_eq!(llaves(4), 5);
    }
}
```

```text
test tests::siempre_sobra_una ... ok
```

- `use super::*;` baja los planos de la sala de al lado. `super` es lo de fuera, y `*`, todo lo que haya. Sin esa línea, `llaves` no se encuentra: artículo E0425.
- [[cfg-test|`#[cfg(test)]`]] monta la habitación solo para `cargo test`. Con `cargo run`, ni se compila.

Si las pruebas no compilan, no se pasa ninguna.

:::facil
- `use super::*;` trae lo de fuera. `super` es lo de fuera, y `*`, todo lo que haya.
- [[cfg-test|`#[cfg(test)]`]] compila los bastidores solo con `cargo test`. Con `cargo run`, no.

Sin el `use`, `llaves` no se encuentra. Es el artículo E0425.
Si las pruebas no compilan, no se pasa ninguna.
:::

:::visual G15-la-habitacion-de-al-lado

:::pregunta R15.18

:::pantalla Comparar fichas

Con un `struct` o un `enum` tuyo, `assert_eq!` tiene que hacer dos cosas: compararlos y, si falla, enseñarlos. No sabe hacer ninguna de las dos:

:::facil
Con un `struct` o un `enum` tuyo, `assert_eq!` tiene que hacer 2 cosas:

- Comparar los valores.
- Enseñarlos, si la prueba falla.

Con este `struct` no puede hacer ninguna de las 2:
:::

```rust pruebas-no-compila E0369@9 E0277@9
struct Caja {
    ruedas: u32,
}

#[test]
fn la_maqueta_es_como_el_banco() {
    let maqueta = Caja { ruedas: 4 };
    let banco = Caja { ruedas: 4 };
    assert_eq!(maqueta, banco);
}
```

Le faltan dos **insignias**, que dicen lo que sabe hacer una ficha. Se ponen encima: `#[derive(Debug, PartialEq)]`.

- [[debug|`Debug`]] la enseña, como con `{:?}`.
- [[partial-eq|`PartialEq`]] la compara con `==`. Dos fichas son iguales si lo son todos sus campos.

Los números, los `bool` y los `String` ya traen las dos.

:::facil
Le faltan 2 **insignias**. Una insignia dice lo que sabe hacer un tipo.
Se ponen encima: `#[derive(Debug, PartialEq)]`.

- [[debug|`Debug`]] enseña el valor, como con `{:?}`.
- [[partial-eq|`PartialEq`]] lo compara con `==`. Los 2 son iguales si lo son todos sus campos.

Los números, los `bool` y los `String` ya traen las 2.
:::

:::dialogo palanca
«Pues escribo `assert!(maqueta == banco)`.»
:::

:::dialogo reme
«Entonces te basta con `PartialEq`. Pero si sale roja, no verás en qué no coinciden.»
:::

:::visual G15-campo-a-campo

:::pantalla Ensayar la alarma

A veces lo correcto es que llegue la inspectora. Si alguien fuerza la rueda, la función tiene que parar, y eso también se ensaya.

Con [[should-panic|`#[should_panic]`]] debajo de `#[test]`, la prueba sale verde si hay un pánico, y roja si no lo hay.

:::facil
A veces, lo correcto es que haya un pánico.
Si alguien fuerza la rueda, la función tiene que parar. Eso también se ensaya.

Pon [[should-panic|`#[should_panic]`]] debajo de `#[test]`:

- Si hay un pánico, la prueba sale verde.
- Si no lo hay, sale roja.
:::

:::dialogo palanca
«Una alarma que suena, y todos contentos. Es la primera vez que me pasa.»
:::

Pero podría sonar por otra avería. Por eso se dice qué se espera oír: `#[should_panic(expected = "...")]`. Ahí va un **trozo** del mensaje, y no hace falta que sea entero. Eso sí, tiene que estar igual, letra por letra. Si no está, la prueba sale roja aunque haya pánico: `panic did not contain expected string`.

Aquí hay una de cada color:

:::facil
Pero el pánico puede venir de otro fallo.
Por eso se dice qué mensaje se espera: `#[should_panic(expected = "...")]`.

Ahí va un **trozo** del mensaje. Tiene que estar igual, letra por letra.
Si no está, la prueba sale roja aunque haya pánico: `panic did not contain expected string`.

Aquí hay una de cada color:
:::

:::visual G15-la-alarma-que-tiene-que-sonar

:::pregunta R15.37

:::pantalla Con telegrama, y desde la calle

Una prueba puede acabar en `-> Result<(), String>`. Entonces dentro se puede usar `?`, y la última línea es `Ok(())`. Si un `?` encuentra un `Err`, la prueba falla y enseña ese error:

:::facil
Una prueba puede acabar en `-> Result<(), String>`.
Entonces, dentro puedes usar `?`, y la última línea es `Ok(())`.
Si un `?` encuentra un `Err`, la prueba falla y enseña ese error:
:::

:::visual G15-con-interrogacion

Las de hasta aquí son [[prueba-unitaria|pruebas unitarias]]: se hacen desde dentro, y entran por todas partes.

Las [[prueba-de-integracion|de integración]] van en la carpeta `tests/`, y se hacen **desde la calle**. Usan tu biblioteca como lo haría otro programa, así que solo pueden tocar lo que lleva [[pub|`pub`]]: la puerta con atención al público. Empiezan con `use banco::abrir;`, y no necesitan `mod tests` ni `#[cfg(test)]`.

:::facil
Las pruebas de hasta aquí son [[prueba-unitaria|pruebas unitarias]].
Se hacen desde dentro, y llegan a todas partes.

Las [[prueba-de-integracion|de integración]] van en la carpeta `tests/`.
Usan tu biblioteca **desde la calle**: desde fuera, como otro programa.
Solo pueden usar lo que lleva [[pub|`pub`]].

Empiezan con `use banco::abrir;`.
No necesitan `mod tests` ni `#[cfg(test)]`.
:::

:::pregunta R15.38

:::pantalla El plan de esta noche

:::dialogo jefe
«Esta noche se ensaya: rojo, verde y mejorar.»
:::

Por el pasillo solo se pasa sin guardias y sin focos. La prueba del foco es nueva:

:::facil
Por el pasillo solo puedes pasar si no hay guardias ni focos.
La prueba del foco es nueva:
:::

```rust pruebas
fn se_pasa(guardias: u32, focos: u32) -> bool {
    guardias + focos < 2
}

#[test]
fn sin_nadie_se_pasa() {
    assert!(se_pasa(0, 0));
}

#[test]
fn con_un_foco_no_se_pasa() {
    assert!(!se_pasa(0, 1));
}
```

```text
test con_un_foco_no_se_pasa ... FAILED
test sin_nadie_se_pasa ... ok
```

- **Rojo**: primero la prueba, y se ve fallar. Así se sabe que comprueba algo.
- **Verde**: se cambia lo justo, `== 0` en vez de `< 2`.
- **Mejorar**: se [[refactorizar|ordena el código]] sin miedo. Las pruebas avisan.

Es el [[tdd|TDD]]. Y verde no quiere decir perfecto: solo que pasa lo que se ha probado.

:::facil
1. **Rojo**: escribe primero la prueba, y mira cómo falla. Así sabes que comprueba algo.
2. **Verde**: cambia lo justo, `== 0` en vez de `< 2`.
3. **Mejorar**: [[refactorizar|ordena el código]] sin miedo. Las pruebas avisan.

Es el [[tdd|TDD]].
Verde no quiere decir perfecto. Solo dice que pasa lo que has probado.
:::

:::pregunta R15.39

:::regla
Primero en rojo, después en verde.
:::

:::escribano
Esta noche leeré también las pruebas. Si no compilan, no se pasa ninguna.
:::

:::cuaderno
Una prueba es una función con `#[test]`. Sale verde si no hay pánico. `left` y `right` son el primer valor y el segundo.
:::
