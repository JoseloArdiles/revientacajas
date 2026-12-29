# Post-test de H2

> **ALTO. Este archivo se abre una sola vez: al final de la última sesión de H2, en el minuto que dice
> el guion.** Si todavía no toca, ciérralo ahora: aquí arriba no hay ninguna pregunta.

Cuando toque, ten a mano un cronómetro, papel y [el guion de H2](../guion-h2.md), y sigue bajando.













































## Cómo se hace

- Son **20 preguntas y 10 minutos**. Pon el cronómetro cuando llegues a la primera.
- Cada pregunta tiene **una sola respuesta buena**. Apunta la letra en papel.
- **No ejecutes nada** y no busques nada, tampoco en el juego. Sí puedes hacer cuentas en el papel.
- Si dudas entre dos, elige una. Si no tienes ni idea, marca la E: cuenta como fallo, pero no engaña a nadie.
- Lo que hay a la izquierda de cada programa es el número de línea. No forma parte del código.
- Cuando un programa no compila, es por un solo motivo.
- Donde pone `▢` falta algo.
- A los 5 minutos deberías ir por la 10. Cuando suene el cronómetro, para, aunque queden preguntas.

## Las preguntas

### 1

La línea 4 pide `{farola}`, pero ninguna variable se llama así: la que hay es `farolas`. Tecleas
`cargo run`. ¿Qué aparece en la pantalla?

```text
1 | fn main() {
2 |     let farolas = 9;
3 |     println!("Hay {farolas} farolas");
4 |     println!("La última es la {farola}");
5 | }
```

- **A)** `Hay 9 farolas` y `La última es la 0`: lo que no tiene valor vale 0.
- **B)** Solo la ficha del error. Ninguna de las dos frases.
- **C)** `Hay 9 farolas`, y después el error de la línea 4.
- **D)** `Hay 9 farolas` y `La última es la 9`: se entiende cuál querías decir.
- **E)** No lo sé todavía.

### 2

¿Qué imprime?

```text
1 | fn main() {
2 |     let mut tela = 12;
3 |     let parches = tela / 3;
4 |     tela += 9;
5 |     println!("{tela} {parches}");
6 | }
```

- **A)** `21 7`
- **B)** `13 4`
- **C)** `9 4`
- **D)** `21 4`
- **E)** No lo sé todavía.

### 3

¿Qué imprime?

```text
1 | fn main() {
2 |     let dias = 27;
3 |     let semanas = dias / 7;
4 |     println!("{}", semanas * 7);
5 | }
```

- **A)** `27`
- **B)** No compila: 27 entre 7 lleva decimales, y los dos números son enteros.
- **C)** `21`
- **D)** `28`
- **E)** No lo sé todavía.

### 4

¿Qué imprime?

```text
1 | fn main() {
2 |     let faro = ("Norte", [7, 3, 9]);
3 |     println!("{}", faro.1[1]);
4 | }
```

- **A)** `3`
- **B)** `7`
- **C)** No compila: una tupla no puede juntar un texto y unos números.
- **D)** `o`
- **E)** No lo sé todavía.

### 5

¿Compila? Si no compila, ¿por qué?

```text
1 | fn tarifa(noches: u32) -> u32 {
2 |     let limpieza = 5;
3 |     noches * 4 + limpieza;
4 | }
5 |
6 | fn main() {
7 |     println!("{}", tarifa(3));
8 | }
```

- **A)** No compila: una función siempre necesita `return` para entregar algo.
- **B)** Compila e imprime `17`.
- **C)** No compila: en la línea 2 falta escribir el tipo de `limpieza`.
- **D)** No compila: con el `;` del final de la línea 3, la función no entrega nada.
- **E)** No lo sé todavía.

### 6

¿Qué imprime?

```text
1 | fn usar(mut cerillas: u32) -> u32 {
2 |     cerillas -= 2;
3 |     cerillas
4 | }
5 |
6 | fn main() {
7 |     let cerillas = 9;
8 |     println!("{} {}", usar(cerillas), cerillas);
9 | }
```

- **A)** `7 7`
- **B)** `7 9`
- **C)** No compila: no puede haber dos variables `cerillas` en el mismo programa.
- **D)** No compila: el `cerillas` de `main` tendría que llevar `mut`.
- **E)** No lo sé todavía.

### 7

¿Qué imprime?

```text
1 | fn reloj(horas: u32, minutos: u32) -> u32 {
2 |     horas * 100 + minutos
3 | }
4 |
5 | fn main() {
6 |     let minutos = 5;
7 |     let horas = 8;
8 |     println!("{}", reloj(minutos, horas));
9 | }
```

- **A)** `508`
- **B)** No compila: en la línea 2 falta `return`.
- **C)** `805`
- **D)** No compila: los nombres de la llamada no van en el mismo orden que los de la función.
- **E)** No lo sé todavía.

### 8

Tiene que imprimir `Vagón 6`, `Vagón 7` y `Vagón 8`, uno por línea. ¿Qué va en el hueco?

```text
1 | fn main() {
2 |     for vagon in ▢ {
3 |         println!("Vagón {vagon}");
4 |     }
5 | }
```

- **A)** `6..8`
- **B)** `5..8`
- **C)** `3`
- **D)** `6..=8`
- **E)** No lo sé todavía.

### 9

¿Qué imprime?

```text
1 | fn main() {
2 |     let grados = 38;
3 |     if grados > 15 {
4 |         println!("Templado");
5 |     } else if grados > 30 {
6 |         println!("Calor");
7 |     }
8 | }
```

- **A)** No compila: falta un `else` al final.
- **B)** `Templado` y, debajo, `Calor`
- **C)** `Templado`
- **D)** `Calor`
- **E)** No lo sé todavía.

### 10

¿Qué imprime?

```text
1 | fn main() {
2 |     let mut copias = 1;
3 |     while copias < 50 {
4 |         copias = copias * 4;
5 |     }
6 |     println!("{copias}");
7 | }
```

- **A)** `64`
- **B)** `50`
- **C)** Nada: sin un `break`, el bucle no termina nunca.
- **D)** `16`
- **E)** No lo sé todavía.

### 11

¿Compila? Si no compila, ¿por qué?

```text
1 | fn main() {
2 |     let carta = String::from("aviso");
3 |     let buzon = carta;
4 |     let saca = buzon;
5 |     println!("{buzon}");
6 | }
```

- **A)** No compila: la línea 3 borró el texto, y ya no lo tiene nadie.
- **B)** No compila: en la línea 4, `buzon` entregó el texto a `saca`.
- **C)** Compila e imprime `aviso`.
- **D)** Compila e imprime una línea vacía.
- **E)** No lo sé todavía.

### 12

En el hueco va un solo nombre. ¿Con cuáles compila?

```text
1 | fn main() {
2 |     let calle = String::from("Mayor");
3 |     let placa = 77;
4 |     let c = calle;
5 |     let d = placa;
6 |     println!("{▢}");
7 | }
```

- **A)** Solo con `c` y con `d`.
- **B)** Con los cuatro: `calle`, `placa`, `c` y `d`.
- **C)** Con `placa`, con `c` y con `d`.
- **D)** Con los cuatro, pero con `calle` sale una línea vacía.
- **E)** No lo sé todavía.

### 13

No compila: el Escribano señala la línea 8. ¿Por qué?

```text
1 | fn contar(frase: String) -> usize {
2 |     frase.len()
3 | }
4 |
5 | fn main() {
6 |     let frase = String::from("sin prisa");
7 |     let letras = contar(frase);
8 |     println!("{frase}: {letras}");
9 | }
```

- **A)** En la línea 6 falta `mut`.
- **B)** No puede haber dos variables `frase`, una en cada función.
- **C)** `len()` gasta el texto al medirlo.
- **D)** En la línea 7, `contar` se quedó con el texto, y `main` ya no lo tiene.
- **E)** No lo sé todavía.

### 14

El texto `azul` ocupa sitio en la memoria. ¿En qué línea se libera?

```text
1 | fn main() {
2 |     let tinta = String::from("azul");
3 |     {
4 |         let pluma = tinta;
5 |         println!("{pluma}");
6 |     }
7 |     println!("Firmado");
8 | }
```

- **A)** Dos veces: en la 6 y en la 8.
- **B)** En la 5: es la última vez que se usa.
- **C)** En la 6, al cerrarse el bloque.
- **D)** En la 8, al terminar `main`.
- **E)** No lo sé todavía.

### 15

¿Qué nombre hay que poner en el hueco para que imprima `lana`?

```text
1 | fn doblar(abrigo: String) -> String {
2 |     abrigo
3 | }
4 |
5 | fn main() {
6 |     let antes = String::from("lana");
7 |     let despues = doblar(antes);
8 |     println!("{▢}");
9 | }
```

- **A)** `despues`, y ningún otro.
- **B)** `antes` o `despues`, da igual: los dos tienen el texto.
- **C)** `antes`: la función se lo devuelve.
- **D)** `abrigo`: es lo que entrega la función.
- **E)** No lo sé todavía.

### 16

¿Qué pasa con este programa?

```text
1 | fn mirar(mapa: &String) {
2 |     println!("Veo: {mapa}");
3 | }
4 |
5 | fn main() {
6 |     let mapa = String::from("tres calles");
7 |     mirar(&mapa);
8 |     mirar(&mapa);
9 | }
```

- **A)** No compila: no puede haber dos `&` del mismo texto.
- **B)** Imprime `Veo: tres calles` dos veces.
- **C)** No compila: la línea 7 se queda con `mapa`, y la 8 ya no puede usarlo.
- **D)** Imprime `Veo: tres calles` y, debajo, `Veo:` sin nada más.
- **E)** No lo sé todavía.

### 17

¿Compila? Si no compila, ¿por qué?

```text
1 | fn main() {
2 |     let mut menu = String::from("Sopa");
3 |     let cartel = &menu;
4 |     menu.push_str(" y pan");
5 |     println!("{cartel}");
6 | }
```

- **A)** No compila: la línea 4 cambia el texto mientras `cartel` lo sigue mirando.
- **B)** Compila e imprime `Sopa`.
- **C)** No compila: `cartel` tendría que llevar `mut`.
- **D)** Compila e imprime `Sopa y pan`.
- **E)** No lo sé todavía.

### 18

Hay que añadir la línea `cesta.push_str(" y miel");` en uno de los tres sitios. ¿En cuáles compila?

```text
1 | fn main() {
2 |     let mut cesta = String::from("fruta");
3 |     // sitio 1
4 |     let ojo = &cesta;
5 |     // sitio 2
6 |     println!("{ojo}");
7 |     // sitio 3
8 | }
```

- **A)** En ninguno: en ese bloque ya hay un `&cesta`.
- **B)** En los tres: `cesta` lleva `mut`.
- **C)** Solo en el 1: desde que existe `ojo`, `cesta` ya no puede cambiar.
- **D)** En el 1 y en el 3.
- **E)** No lo sé todavía.

### 19

Tiene que imprimir `7`. ¿Qué va en el hueco?

```text
1 | fn llenar(vasos: &mut u32) {
2 |     *vasos += 4;
3 | }
4 |
5 | fn main() {
6 |     let mut vasos = 3;
7 |     llenar(▢);
8 |     println!("{vasos}");
9 | }
```

- **A)** `vasos`
- **B)** `&mut vasos`
- **C)** `&vasos`
- **D)** `mut vasos`
- **E)** No lo sé todavía.

### 20

¿Qué imprime?

```text
1 | fn main() {
2 |     let clave = String::from("K-5813");
3 |     let trozo = &clave[2..4];
4 |     println!("{trozo}");
5 | }
```

- **A)** `-5`
- **B)** No compila: a un texto no se le pueden pedir posiciones.
- **C)** `58`
- **D)** `581`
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

Sigue con el cuestionario final, como dice el guion. Las dos pruebas se corrigen después, con
[las respuestas](h2-respuestas.md).
