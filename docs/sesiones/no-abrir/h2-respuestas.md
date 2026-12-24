# Respuestas del pre-test y del post-test de H2

> **ALTO. Este archivo se abre después de hacer el post-test, nunca antes.** Tampoco entre una prueba y la
> otra: las dos preguntan lo mismo con distinto código, y leer las respuestas del pre-test es leer las del
> post-test. Si todavía te falta alguna de las dos, ciérralo ahora.













































## 1. Corregir

Compara tus letras. Un acierto es la letra buena. Todo lo demás es un fallo: otra letra, la E y lo que quedó
en blanco.

| Ítem | Pre-test | Post-test | Ítem | Pre-test | Post-test |
|---|---|---|---|---|---|
| 1 | C | B | 11 | C | B |
| 2 | A | D | 12 | D | C |
| 3 | B | C | 13 | A | D |
| 4 | D | A | 14 | B | C |
| 5 | B | D | 15 | C | A |
| 6 | A | B | 16 | D | B |
| 7 | D | A | 17 | C | A |
| 8 | C | D | 18 | A | D |
| 9 | A | C | 19 | D | B |
| 10 | B | A | 20 | B | C |

Apunta los aciertos por parada:

| Parada | Ítems | Cuántos | Aciertos en el pre-test | Aciertos en el post-test |
|---|---|---|---|---|
| 0. Estación del Norte | 1 | 1 | | |
| 1. Barrio de los Casilleros | 2 | 1 | | |
| 2. Mercado de Pesos y Medidas | 3 y 4 | 2 | | |
| 3. Calle de los Oficios | 5 a 7 | 3 | | |
| 4. Cocheras del Tranvía | 8 a 10 | 3 | | |
| 5. El Puerto (propiedad) | 11 a 15 | 5 | | |
| 6. Archivo Municipal (préstamos y recortes) | 16 a 20 | 5 | | |
| **Total** | 1 a 20 | **20** | | |

La mitad de la prueba son el Puerto y el Archivo, porque ahí están la propiedad y los préstamos: es lo que
más cuesta de Rust y lo que H2 quiere enseñar. Las paradas 0 a 2 solo suman cuatro, porque ya las conocías
al hacer el pre-test.

## 2. Calcular el resultado

**Paso 1. Los porcentajes.** Aciertos entre 20, por 100. Cada ítem vale 5 puntos.

**Paso 2. La ganancia.** Dice qué parte de lo que no sabías has aprendido. Con los aciertos:

```text
ganancia = (aciertos del post - aciertos del pre) / (20 - aciertos del pre)
```

**Ejemplo inventado.** 6 aciertos en el pre-test (30 %) y 15 en el post-test (75 %):

```text
ganancia = (15 - 6) / (20 - 6) = 9 / 14 = 0,64
```

De 14 ítems que faltaban, 9 han pasado a estar bien.

**Paso 3. ¿Se cumple B1?** El plan pide las dos cosas a la vez:

- post-test del **70 % o más**: 14 aciertos o más;
- ganancia de **0,4 o más**.

Con esta tabla no hace falta la calculadora. Busca tus aciertos del pre-test: al lado está el mínimo del
post-test para cumplir las dos.

| Aciertos en el pre-test | Mínimo en el post-test |
|---|---|
| 0 a 10 | 14 |
| 11 | 15 |
| 12 o 13 | 16 |
| 14 | 17 |
| 15 | 17 |
| 16 | 18 |
| 17 o 18 | 19 |
| 19 | 20 |

Con 20 en el pre-test la ganancia no se puede calcular: no quedaba nada por aprender. Dilo en el informe.

**Si has quitado algún ítem** porque lo viste antes de tiempo, quítalo de las dos pruebas. Pon en las cuentas los que
quedan en vez de 20, y no uses la tabla. Con 19 ítems, por ejemplo: `(post - pre) / (19 - pre)`, y el 70 % son 14.

B1 pide además que ninguna lámina que hayas anotado como confusa llegue a publicarse sin rediseñar. Eso sale
de tus notas, no de aquí.

## 3. Leer el resultado

- **Calcula también la ganancia de cada parada**, con la misma cuenta. La peor dice qué distrito hay que
  revisar primero. En una parada con 1, 2 o 3 ítems, un fallo pesa mucho: mira el ítem antes de sacar
  conclusiones.
- **Fallo con la E o en blanco:** ese concepto no ha llegado a verse, o no se recuerda. **Fallo con otra
  letra:** hay una idea equivocada. Son dos problemas distintos: el primero pide más práctica, y el segundo,
  otra explicación. Abajo está qué idea hay detrás de cada letra.
- **Fallado en las dos pruebas con la misma idea:** es lo más valioso de toda la prueba. Abre un *issue* para
  el distrito, con la etiqueta `sesion-propia`.
- **Acertado antes y fallado después:** pasa por azar con uno o dos. Con más, dilo en el informe.
- **Si te faltó tiempo** y dejaste tres o más en blanco al final, dilo en el informe: el resultado mide
  también la velocidad.
- Es una sola persona y 20 preguntas. Un ítem arriba o abajo no significa nada.

## 4. Ítem a ítem

El ítem de cada número pregunta lo mismo en las dos pruebas. «Lo que pasa de verdad» está comprobado con
`rustc` 1.100.0 y la edición 2024. El símbolo `⏎` separa las líneas de una salida. Los nombres como
`mover-copia` son los del catálogo de ideas equivocadas, `contenido/malentendidos.toml`; donde no hay
nombre, la idea sale del temario de esa parada.

### Ítem 1. Con un solo error no se ejecuta nada (parada 0, C00.3)

**Lo que pasa de verdad.** Pre-test: no compila (E0425, línea 4). Post-test: no compila (E0425, línea 4).

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **C** | **B** | La buena. |
| A | C | Se ejecuta lo que está bien hasta llegar al error: `compila-lo-que-puede`. |
| B | D | El ordenador entiende lo que se quería decir: `el-ordenador-adivina`. |
| D | A | Lo que no tiene valor vale 0: `sin-valor-es-cero`. |

`cargo run` hace dos cosas: primero compila y después ejecuta. El Escribano lee el programa entero antes de
dejar que empiece. Encuentra un nombre que no existe y no hay programa que ejecutar.

### Ítem 2. Guardar un valor no ata dos variables (parada 1, C01.3 y C01.5)

**Lo que pasa de verdad.** Pre-test: imprime `14 4`. Post-test: imprime `21 4`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **A** | **D** | La buena. |
| B | A | La segunda variable sigue a la primera para siempre: `asignar-ata-las-variables`. |
| C | C | `+=` guarda el número nuevo en vez de sumarlo: `el-compuesto-sustituye`. |
| D | B | Usar una variable en una cuenta la cambia: `leer-tambien-cambia`. |

La línea 3 hace la cuenta en ese momento y guarda el resultado. Lo que pase después con la primera variable
ya no le afecta.

### Ítem 3. Entre enteros, los decimales se pierden (parada 2, C02.4)

**Lo que pasa de verdad.** Pre-test: imprime `120`. Post-test: imprime `21`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **B** | **C** | La buena. |
| A | A | La división guarda los decimales, y al multiplicar se recupera todo: `la-division-da-decimales`. |
| C | D | La división redondea al más cercano: `la-division-redondea`. |
| D | B | Una cuenta con resto no se puede hacer entre enteros: `mezclar-enteros-y-decimales`. |

170 entre 60 son 2, y sobran 50. 27 entre 7 son 3, y sobran 6. Lo que sobra se ha perdido: multiplicar otra
vez no lo recupera.

### Ítem 4. Tuplas y arrays cuentan desde el 0 (parada 2, C02.7 y C02.8)

**Lo que pasa de verdad.** Pre-test: imprime `8`. Post-test: imprime `3`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **D** | **A** | La buena. |
| A | B | La primera posición del array es la 1: `posiciones-desde-uno`. |
| B | D | La primera pieza de la tupla es la `.1`: `la-tupla-empieza-en-uno`. |
| C | C | Todas las piezas de una tupla son del mismo tipo: `la-tupla-es-de-un-solo-tipo`. |

`.1` es la segunda pieza de la tupla: el array. `[1]` es la segunda posición de ese array.

### Ítem 5. El `;` de la última línea (parada 3, C03.3 y C03.5)

**Lo que pasa de verdad.** Pre-test: no compila (E0308, línea 1). Post-test: no compila (E0308, línea 1).

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **B** | **D** | La buena. |
| A | B | El `;` del final da igual: `punto-y-coma-devuelve`. |
| C | A | Sin `return` no se devuelve nada: `return-es-obligatorio`. |
| D | C | Todas las variables llevan su tipo escrito: `el-tipo-se-escribe-siempre`. |

La firma promete un `u32`. Con el `;`, la última línea hace la cuenta y tira el resultado: la función entrega
la caja vacía, `()`. El Escribano señala la línea 1, donde está la promesa, y su `help:` propone quitar el
`;` de la línea 3. Con `return` también funcionaría, pero no hace falta: por eso esa opción, que dice
«siempre», es falsa.

### Ítem 6. La función trabaja con una copia (parada 3, C03.7)

**Lo que pasa de verdad.** Pre-test: imprime `4 1`. Post-test: imprime `7 9`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **A** | **B** | La buena. |
| B | A | La función cambia la variable de quien la llama: `la-funcion-cambia-el-original`. |
| C | D | El `mut` del parámetro obliga a poner `mut` fuera: `el-mut-de-dentro-sale-fuera`. |
| D | C | Un nombre no se puede repetir en el programa: `el-nombre-no-se-repite`. |

Los números entran copiados. La función cambia su copia y la entrega; la variable de `main` se queda como
estaba.

### Ítem 7. Los argumentos se reparten por orden (parada 3, C03.2)

**Lo que pasa de verdad.** Pre-test: imprime `47`. Post-test: imprime `508`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **D** | **A** | La buena. |
| A | C | Cada valor va al parámetro que se llama igual: `los-argumentos-van-por-nombre`. |
| B | D | El Escribano compara los nombres de los dos sitios: `los-argumentos-van-por-nombre`. |
| C | B | Sin `return` no se devuelve nada: `return-es-obligatorio`. |

El primer argumento va al primer parámetro, se llame como se llame. El Escribano mira que los tipos encajen,
y aquí los dos son `u32`. No puede saber que están cambiados.

### Ítem 8. El final del rango (parada 4, C04.6)

**Lo que pasa de verdad, opción por opción.**

| Pre-test | Resultado | Post-test | Resultado |
|---|---|---|---|
| `4..6` | imprime `Andén 4 ⏎ Andén 5` | `6..8` | imprime `Vagón 6 ⏎ Vagón 7` |
| `4..=6` | imprime `Andén 4 ⏎ Andén 5 ⏎ Andén 6` | `6..=8` | imprime `Vagón 6 ⏎ Vagón 7 ⏎ Vagón 8` |
| `3..6` | imprime `Andén 3 ⏎ Andén 4 ⏎ Andén 5` | `5..8` | imprime `Vagón 5 ⏎ Vagón 6 ⏎ Vagón 7` |
| `3` | no compila (E0277, línea 2) | `3` | no compila (E0277, línea 2) |

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **C** | **D** | La buena. |
| A | A | `4..6` incluye el 6. |
| B | C | Al `for` se le da el número de vueltas. |
| D | B | Lo que se queda fuera del rango es el principio, y no el final. |

`a..b` llega hasta **antes** de `b`. Para que entre, `a..=b`. Un número suelto no se puede recorrer.

### Ítem 9. Gana la primera condición que se cumple (parada 4, C04.1)

**Lo que pasa de verdad.** Pre-test: imprime `Carro`. Post-test: imprime `Templado`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **A** | **C** | La buena. |
| B | D | Gana la condición que más se ajusta al número. |
| C | B | Se hacen todas las ramas que se cumplen. |
| D | A | Todo `if` necesita un `else`. Eso solo pasa cuando el `if` da un valor que se guarda. |

Las condiciones se miran de arriba abajo. En cuanto una se cumple, se hace esa rama y las demás ni se miran.
Para que la segunda sirva de algo tendría que ir primero.

### Ítem 10. Cuándo mira la condición un `while` (parada 4, C04.5)

**Lo que pasa de verdad.** Pre-test: imprime `27`. Post-test: imprime `64`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **B** | **A** | La buena. |
| A | D | El bucle se para antes de pasarse del número. |
| C | B | El valor se queda en el límite: `se-queda-en-el-tope`. |
| D | C | Solo un `break` puede parar un bucle. Eso es de `loop`. |

La condición se mira al empezar cada vuelta, no en medio. Pre-test: 1, 3, 9 y 27. Con 9 todavía se cumple, así
que hay otra vuelta. Post-test: 1, 4, 16 y 64.

### Ítem 11. Un texto tiene un solo dueño (parada 5, C05.4)

**Lo que pasa de verdad.** Pre-test: no compila (E0382, línea 5). Post-test: no compila (E0382, línea 5).

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **C** | **B** | La buena. |
| A | C | Tras `let b = a;`, las dos variables tienen el texto: `mover-copia`. |
| B | D | La variable que entrega el texto se queda vacía: `mover-vacia-el-original`. |
| D | A | Mover borra las letras: `mover-borra-datos`. |

La llave pasa dos veces de mano. En la línea 3 llega a la segunda variable, y en la 4 se va a la tercera. La
línea 5 pregunta a quien ya no la tiene. El texto sigue entero: lo tiene la última.

### Ítem 12. Los números se copian y los textos se mueven (parada 5, C05.6 y C05.4)

**Lo que pasa de verdad, nombre por nombre.**

| Pre-test | Resultado | Post-test | Resultado |
|---|---|---|---|
| `piso` | imprime `4` | `placa` | imprime `77` |
| `nombre` | no compila (E0382, línea 6) | `calle` | no compila (E0382, línea 6) |
| `a` | imprime `4` | `d` | imprime `77` |
| `b` | imprime `Vera` | `c` | imprime `Mayor` |

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **D** | **C** | La buena. |
| A | B | Un `String` se copia al asignarlo, como un número: `asignar-copia-string`. |
| B | D | La variable que entrega el texto se queda vacía: `mover-vacia-el-original`. |
| C | A | Los números también se mueven. |

Los enteros son de tipo `Copy`: `=` hace una fotocopia y las dos variables valen. Un `String` entrega su llave,
y la variable de antes ya no se puede usar.

### Ítem 13. Pasar un `String` a una función es entregarlo (parada 5, C05.5)

**Lo que pasa de verdad.** Pre-test: no compila (E0382, línea 8). Post-test: no compila (E0382, línea 8).

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **A** | **D** | La buena. |
| B | C | Usar un valor lo gasta: `imprimir-consume`, aquí con `len()`. |
| C | A | Hace falta `mut` para mover un valor o para usarlo después: `mut-para-mover`. |
| D | B | Un nombre no se puede repetir en el programa: `el-nombre-no-se-repite`. |

El parámetro es un `String`, no un `&String`: la llave entra en la función y nadie la devuelve. Al terminar la
función, el texto se libera. En el Archivo se arregla con un `&`.

### Ítem 14. Se libera al cerrarse el ámbito de quien tiene la llave (parada 5, C05.8)

**Lo que pasa de verdad.** Pre-test: imprime `verde ⏎ Fin`. Post-test: imprime `azul ⏎ Firmado`. El texto se libera
una sola vez, en la línea 6.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **B** | **C** | La buena. |
| A | B | Una variable desaparece al usarla por última vez: `desaparece-al-usarla`. |
| C | D | La memoria espera al final del programa: `liberacion-diferida`. |
| D | A | Un valor movido se libera una vez por cada variable: `doble-liberacion`. |

La línea 4 entrega la llave a la variable de dentro del bloque. Esa variable acaba en la `}` de la línea 6, y
con ella el texto. La de la línea 2 llega al final de `main`, pero ya no tiene nada que liberar.

### Ítem 15. Lo que devuelve una función hay que recogerlo (parada 5, C05.9)

**Lo que pasa de verdad, nombre por nombre.**

| Pre-test | Resultado | Post-test | Resultado |
|---|---|---|---|
| `vieja` | no compila (E0382, línea 8) | `antes` | no compila (E0382, línea 8) |
| `nueva` | imprime `cuero` | `despues` | imprime `lana` |
| `maleta` | no compila (E0425, línea 8) | `abrigo` | no compila (E0425, línea 8) |

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **C** | **A** | La buena. |
| A | C | Lo devuelto vuelve a la variable de la que salió. |
| B | D | Las variables de dentro existen también fuera: `el-bloque-no-se-cierra`. |
| D | B | Al mover, las dos variables se quedan con el texto: `mover-copia`. |

La llave entra en la función, y la función la entrega otra vez. Pero no vuelve sola a su sitio: la recibe la
variable que está a la izquierda del `=`.

### Ítem 16. Un `&` se presta tantas veces como haga falta (parada 6, C06.1)

**Lo que pasa de verdad.** Pre-test: imprime `Leo: a las dos ⏎ Leo: a las dos`. Post-test: imprime
`Veo: tres calles ⏎ Veo: tres calles`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **D** | **B** | La buena. |
| A | C | Prestar con `&` es lo mismo que entregar. |
| B | A | La regla de «uno solo» vale también para los `&`, y no solo para los `&mut`. |
| C | D | Quien presta se queda sin nada: `mover-vacia-el-original`. |

Un `&` es un pase de visita: la función mira y `main` conserva la llave. Pases de visita puede haber los que
hagan falta, seguidos o a la vez.

### Ítem 17. No se cambia lo que otro está mirando (parada 6, C06.3)

**Lo que pasa de verdad.** Pre-test: no compila (E0502, línea 4). Post-test: no compila (E0502, línea 4).

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **C** | **A** | La buena. |
| A | B | `&` hace una copia del texto. |
| B | D | Se puede cambiar un texto mientras otro lo mira, como en otros lenguajes. |
| D | C | El permiso va en la variable que guarda el préstamo, y no en lo prestado. |

`push_str` necesita un pase de obra. El pase de visita de la línea 3 se usa todavía en la 5, así que en la 4
los dos coinciden: o visitas u obra, nunca las dos cosas.

### Ítem 18. Un préstamo dura hasta su último uso (parada 6, C06.4)

**Lo que pasa de verdad, sitio por sitio.**

| Pre-test | Resultado | Post-test | Resultado |
|---|---|---|---|
| `sitio 1` | imprime `pan y sal` | `sitio 1` | imprime `fruta y miel` |
| `sitio 2` | no compila (E0502, línea 5) | `sitio 2` | no compila (E0502, línea 5) |
| `sitio 3` | imprime `pan` | `sitio 3` | imprime `fruta` |

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **A** | **D** | La buena. |
| B | C | Un préstamo dura hasta el final del bloque. |
| C | B | Con `mut`, una variable se puede cambiar siempre. |
| D | A | La regla mira el bloque entero, y no el momento. |

El préstamo nace en la línea 4 y se usa por última vez en la 6. Antes de nacer y después de su último uso no
estorba. Es la pareja del ítem 17: el mismo programa compila o no según dónde se ponga una línea.

### Ítem 19. El permiso para cambiar se pide y se da (parada 6, C06.2 y C06.5)

**Lo que pasa de verdad, opción por opción.**

| Pre-test | Resultado | Post-test | Resultado |
|---|---|---|---|
| `&luces` | no compila (E0308, línea 7) | `&vasos` | no compila (E0308, línea 7) |
| `luces` | no compila (E0308, línea 7) | `vasos` | no compila (E0308, línea 7) |
| `mut luces` | no compila (sin código, línea 7) | `mut vasos` | no compila (sin código, línea 7) |
| `&mut luces` | imprime `5` | `&mut vasos` | imprime `7` |

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **D** | **B** | La buena. |
| A | C | Con un `&` también se puede cambiar lo prestado. |
| B | A | La función puede cambiar la variable de quien la llama: `la-funcion-cambia-el-original`. |
| C | D | Basta con decir `mut`, sin prestar nada. |

La función pide `&mut u32`, y la llamada tiene que decir lo mismo: `&mut` y el nombre. Así, quien lee `main` ve
qué función puede cambiarle una variable.

### Ítem 20. Un recorte no incluye el final (parada 6, C07.1)

**Lo que pasa de verdad.** Pre-test: imprime `60`. Post-test: imprime `58`.

| Pre | Post | Idea que hay detrás |
|---|---|---|
| **B** | **C** | La buena. |
| A | D | El final del rango entra en el recorte. |
| C | A | La primera posición es la 1: `posiciones-desde-uno`. |
| D | B | Como `texto[3]` no se puede escribir, un tramo tampoco. |

Las posiciones empiezan en 0 y la última no entra. Pre-test: `H` es la 0, `R` la 1, `-` la 2, `6` la 3 y `0` la 4.
Post-test: `K` es la 0, `-` la 1, `5` la 2 y `8` la 3.
