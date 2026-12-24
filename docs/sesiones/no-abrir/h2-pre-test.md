# Pre-test de H2

> **ALTO. Este archivo se abre una sola vez: el día que empieza H2, antes de leer o jugar nada de la
> parada 3.** Si todavía no toca, ciérralo ahora: aquí arriba no hay ninguna pregunta.

Cuando toque, ten a mano un cronómetro, papel y [el guion de H2](../guion-h2.md), y sigue bajando.













































## Cómo se hace

- Son **20 preguntas y 10 minutos**. Pon el cronómetro cuando llegues a la primera.
- Cada pregunta tiene **una sola respuesta buena**. Apunta la letra en papel.
- **No ejecutes nada** y no busques nada. Sí puedes hacer cuentas en el papel.
- Es normal no saber muchas: preguntan cosas que todavía no has visto. Para eso está la **E**.
- Si dudas entre dos, elige una. Si no tienes ni idea, marca la E: cuenta como fallo, pero no engaña a nadie.
- Lo que hay a la izquierda de cada programa es el número de línea. No forma parte del código.
- Cuando un programa no compila, es por un solo motivo.
- Donde pone `▢` falta algo.
- A los 5 minutos deberías ir por la 10. Cuando suene el cronómetro, para, aunque queden preguntas.

## Las preguntas

### 1

La línea 4 pide `{anden}`, pero ninguna variable se llama así: la que hay es `andenes`. Tecleas
`cargo run`. ¿Qué aparece en la pantalla?

```text
1 | fn main() {
2 |     let andenes = 4;
3 |     println!("Hay {andenes} andenes");
4 |     println!("El último es el {anden}");
5 | }
```

- **A)** `Hay 4 andenes`, y después el error de la línea 4.
- **B)** `Hay 4 andenes` y `El último es el 4`: se entiende cuál querías decir.
- **C)** Solo la ficha del error. Ninguna de las dos frases.
- **D)** `Hay 4 andenes` y `El último es el 0`: lo que no tiene valor vale 0.
- **E)** No lo sé todavía.

### 2

¿Qué imprime?

```text
1 | fn main() {
2 |     let mut cuerda = 8;
3 |     let nudos = cuerda / 2;
4 |     cuerda += 6;
5 |     println!("{cuerda} {nudos}");
6 | }
```

- **A)** `14 4`
- **B)** `14 7`
- **C)** `6 4`
- **D)** `10 4`
- **E)** No lo sé todavía.

### 3

¿Qué imprime?

```text
1 | fn main() {
2 |     let minutos = 170;
3 |     let horas = minutos / 60;
4 |     println!("{}", horas * 60);
5 | }
```

- **A)** `170`
- **B)** `120`
- **C)** `180`
- **D)** No compila: 170 entre 60 lleva decimales, y los dos números son enteros.
- **E)** No lo sé todavía.

### 4

¿Qué imprime?

```text
1 | fn main() {
2 |     let ronda = ("Muelle", [5, 8, 2]);
3 |     println!("{}", ronda.1[1]);
4 | }
```

- **A)** `5`
- **B)** `u`
- **C)** No compila: una tupla no puede juntar un texto y unos números.
- **D)** `8`
- **E)** No lo sé todavía.

### 5

¿Compila? Si no compila, ¿por qué?

```text
1 | fn peaje(ruedas: u32) -> u32 {
2 |     let base = 2;
3 |     base + ruedas * 3;
4 | }
5 |
6 | fn main() {
7 |     println!("{}", peaje(4));
8 | }
```

- **A)** Compila e imprime `14`.
- **B)** No compila: con el `;` del final de la línea 3, la función no entrega nada.
- **C)** No compila: una función siempre necesita `return` para entregar algo.
- **D)** No compila: en la línea 2 falta escribir el tipo de `base`.
- **E)** No lo sé todavía.

### 6

¿Qué imprime?

```text
1 | fn subir(mut piso: u32) -> u32 {
2 |     piso += 3;
3 |     piso
4 | }
5 |
6 | fn main() {
7 |     let piso = 1;
8 |     println!("{} {}", subir(piso), piso);
9 | }
```

- **A)** `4 1`
- **B)** `4 4`
- **C)** No compila: el `piso` de `main` tendría que llevar `mut`.
- **D)** No compila: no puede haber dos variables `piso` en el mismo programa.
- **E)** No lo sé todavía.

### 7

¿Qué imprime?

```text
1 | fn numero(decenas: u32, unidades: u32) -> u32 {
2 |     decenas * 10 + unidades
3 | }
4 |
5 | fn main() {
6 |     let unidades = 4;
7 |     let decenas = 7;
8 |     println!("{}", numero(unidades, decenas));
9 | }
```

- **A)** `74`
- **B)** No compila: los nombres de la llamada no van en el mismo orden que los de la función.
- **C)** No compila: en la línea 2 falta `return`.
- **D)** `47`
- **E)** No lo sé todavía.

### 8

Tiene que imprimir `Andén 4`, `Andén 5` y `Andén 6`, uno por línea. ¿Qué va en el hueco?

```text
1 | fn main() {
2 |     for anden in ▢ {
3 |         println!("Andén {anden}");
4 |     }
5 | }
```

- **A)** `4..6`
- **B)** `3`
- **C)** `4..=6`
- **D)** `3..6`
- **E)** No lo sé todavía.

### 9

¿Qué imprime?

```text
1 | fn main() {
2 |     let sacos = 90;
3 |     if sacos > 10 {
4 |         println!("Carro");
5 |     } else if sacos > 50 {
6 |         println!("Camión");
7 |     }
8 | }
```

- **A)** `Carro`
- **B)** `Camión`
- **C)** `Carro` y, debajo, `Camión`
- **D)** No compila: falta un `else` al final.
- **E)** No lo sé todavía.

### 10

¿Qué imprime?

```text
1 | fn main() {
2 |     let mut bultos = 1;
3 |     while bultos < 20 {
4 |         bultos = bultos * 3;
5 |     }
6 |     println!("{bultos}");
7 | }
```

- **A)** `9`
- **B)** `27`
- **C)** `20`
- **D)** Nada: sin un `break`, el bucle no termina nunca.
- **E)** No lo sé todavía.

### 11

¿Compila? Si no compila, ¿por qué?

```text
1 | fn main() {
2 |     let sobre = String::from("recibo");
3 |     let cajon = sobre;
4 |     let caja = cajon;
5 |     println!("{cajon}");
6 | }
```

- **A)** Compila e imprime `recibo`.
- **B)** Compila e imprime una línea vacía.
- **C)** No compila: en la línea 4, `cajon` entregó el texto a `caja`.
- **D)** No compila: la línea 3 borró el texto, y ya no lo tiene nadie.
- **E)** No lo sé todavía.

### 12

En el hueco va un solo nombre. ¿Con cuáles compila?

```text
1 | fn main() {
2 |     let piso = 4;
3 |     let nombre = String::from("Vera");
4 |     let a = piso;
5 |     let b = nombre;
6 |     println!("{▢}");
7 | }
```

- **A)** Con los cuatro: `piso`, `nombre`, `a` y `b`.
- **B)** Con los cuatro, pero con `nombre` sale una línea vacía.
- **C)** Solo con `a` y con `b`.
- **D)** Con `piso`, con `a` y con `b`.
- **E)** No lo sé todavía.

### 13

No compila: el Escribano señala la línea 8. ¿Por qué?

```text
1 | fn pesar(bulto: String) -> usize {
2 |     bulto.len()
3 | }
4 |
5 | fn main() {
6 |     let bulto = String::from("cobre");
7 |     let peso = pesar(bulto);
8 |     println!("{bulto}: {peso}");
9 | }
```

- **A)** En la línea 7, `pesar` se quedó con el texto, y `main` ya no lo tiene.
- **B)** `len()` gasta el texto al medirlo.
- **C)** En la línea 6 falta `mut`.
- **D)** No puede haber dos variables `bulto`, una en cada función.
- **E)** No lo sé todavía.

### 14

El texto `verde` ocupa sitio en la memoria. ¿En qué línea se libera?

```text
1 | fn main() {
2 |     let lona = String::from("verde");
3 |     {
4 |         let toldo = lona;
5 |         println!("{toldo}");
6 |     }
7 |     println!("Fin");
8 | }
```

- **A)** En la 5: es la última vez que se usa.
- **B)** En la 6, al cerrarse el bloque.
- **C)** En la 8, al terminar `main`.
- **D)** Dos veces: en la 6 y en la 8.
- **E)** No lo sé todavía.

### 15

¿Qué nombre hay que poner en el hueco para que imprima `cuero`?

```text
1 | fn revisar(maleta: String) -> String {
2 |     maleta
3 | }
4 |
5 | fn main() {
6 |     let vieja = String::from("cuero");
7 |     let nueva = revisar(vieja);
8 |     println!("{▢}");
9 | }
```

- **A)** `vieja`: la función se lo devuelve.
- **B)** `maleta`: es lo que entrega la función.
- **C)** `nueva`, y ningún otro.
- **D)** `vieja` o `nueva`, da igual: los dos tienen el texto.
- **E)** No lo sé todavía.

### 16

¿Qué pasa con este programa?

```text
1 | fn leer(nota: &String) {
2 |     println!("Leo: {nota}");
3 | }
4 |
5 | fn main() {
6 |     let nota = String::from("a las dos");
7 |     leer(&nota);
8 |     leer(&nota);
9 | }
```

- **A)** No compila: la línea 7 se queda con `nota`, y la 8 ya no puede usarla.
- **B)** No compila: no puede haber dos `&` del mismo texto.
- **C)** Imprime `Leo: a las dos` y, debajo, `Leo:` sin nada más.
- **D)** Imprime `Leo: a las dos` dos veces.
- **E)** No lo sé todavía.

### 17

¿Compila? Si no compila, ¿por qué?

```text
1 | fn main() {
2 |     let mut turno = String::from("Ada");
3 |     let apunte = &turno;
4 |     turno.push_str(" y Leo");
5 |     println!("{apunte}");
6 | }
```

- **A)** Compila e imprime `Ada`.
- **B)** Compila e imprime `Ada y Leo`.
- **C)** No compila: la línea 4 cambia el texto mientras `apunte` lo sigue mirando.
- **D)** No compila: `apunte` tendría que llevar `mut`.
- **E)** No lo sé todavía.

### 18

Hay que añadir la línea `lista.push_str(" y sal");` en uno de los tres sitios. ¿En cuáles compila?

```text
1 | fn main() {
2 |     let mut lista = String::from("pan");
3 |     // sitio 1
4 |     let vista = &lista;
5 |     // sitio 2
6 |     println!("{vista}");
7 |     // sitio 3
8 | }
```

- **A)** En el 1 y en el 3.
- **B)** Solo en el 1: desde que existe `vista`, `lista` ya no puede cambiar.
- **C)** En los tres: `lista` lleva `mut`.
- **D)** En ninguno: en ese bloque ya hay un `&lista`.
- **E)** No lo sé todavía.

### 19

Tiene que imprimir `5`. ¿Qué va en el hueco?

```text
1 | fn apagar(luces: &mut u32) {
2 |     *luces -= 1;
3 | }
4 |
5 | fn main() {
6 |     let mut luces = 6;
7 |     apagar(▢);
8 |     println!("{luces}");
9 | }
```

- **A)** `&luces`
- **B)** `luces`
- **C)** `mut luces`
- **D)** `&mut luces`
- **E)** No lo sé todavía.

### 20

¿Qué imprime?

```text
1 | fn main() {
2 |     let placa = String::from("HR-6031");
3 |     let trozo = &placa[3..5];
4 |     println!("{trozo}");
5 | }
```

- **A)** `603`
- **B)** `60`
- **C)** `-6`
- **D)** No compila: a un texto no se le pueden pedir posiciones.
- **E)** No lo sé todavía.

## Al terminar

Pasa tus letras a tus notas con esta tabla. Lo que quedó sin contestar, déjalo en blanco.

| Ítem | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Tu letra | | | | | | | | | | |

| Ítem | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|
| Tu letra | | | | | | | | | | |

- Fecha:
- Por qué ítem ibas cuando sonó el cronómetro:

**No lo corrijas todavía** y no ejecutes los programas para salir de dudas. El post-test pregunta lo mismo
con otro código: si miras hoy las respuestas, la segunda prueba ya no mide nada. Cierra este archivo y no lo
vuelvas a abrir hasta después del post-test.
