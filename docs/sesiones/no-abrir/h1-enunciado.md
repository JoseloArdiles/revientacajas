# Enunciado de la sesión de H1

> **ALTO. Este archivo se abre una sola vez: durante la sesión de H1, en el minuto 75.** Si todavía no toca,
> ciérralo ahora: aquí arriba no hay nada que resolver.

Cuando toque, abre también el Playground oficial, <https://play.rust-lang.org>, y sigue bajando.













































## Cómo se hace

- Tienes **7 minutos para los dos programas**. Pon el cronómetro.
- Se escriben en el Playground, uno detrás de otro. **Borra antes todo lo que trae escrito.**
- Sin ayuda: ni el juego, ni tus notas, ni el plan, ni soluciones, ni un buscador, ni nada que escriba o corrija
  código por ti.
- Sí puedes pulsar **Run** las veces que quieras y leer lo que conteste el Escribano. Sus avisos amarillos no
  importan: lo que cuenta es que compile y que imprima lo que se pide.
- Cuando uno te salga, cópialo entero en tus notas y apunta el minuto.
- Si se acaba el tiempo, copia lo que tengas, aunque no compile.

## Programa 1. El cartel

Escribe un programa entero que imprima exactamente esta línea:

```text
*** REVIENTACAJAS ***
```

## Programa 2. Las campanadas

El reloj de la torre da 8 campanadas a las ocho, 9 a las nueve y 10 a las diez. Escribe un programa entero que
las cuente:

1. Crea una variable, `campanadas`, que empiece valiendo 8.
2. Súmale 9 con `+=`. Después súmale 10, también con `+=`.
3. Cada campanada dura 2 segundos. Guarda en otra variable, `segundos`, lo que duran todas.
4. Imprime estas dos líneas. Los dos números tienen que salir de las variables, no estar escritos en el texto:

```text
Campanadas: 27
Duran 54 segundos
```

## Al terminar

Copia los dos programas en tus notas, con estas dos líneas:

- Programa 1: compila sí / no. Imprime lo que se pide sí / no. Minuto en que salió.
- Programa 2: compila sí / no. Imprime lo que se pide sí / no. Minuto en que salió.

**No sigas bajando.** Vuelve al guion: ahora toca el cuestionario final. La corrección está más abajo y se lee
cuando la sesión haya terminado y el diario esté exportado.













































## La corrección, para después de la sesión

> **ALTO.** Desde aquí están la manera de corregir y una solución. Solo cuando hayas terminado la sesión.













































### Cómo se corrige

Pega cada programa otra vez en el Playground, tal como lo copiaste, y pulsa **Run**.

| Programa | Tiene que cumplir todo esto |
|---|---|
| 1 | Compila. Imprime exactamente el cartel: tres asteriscos, un espacio, `REVIENTACAJAS` en mayúsculas, un espacio y tres asteriscos |
| 2 | Compila. Imprime exactamente las dos líneas, en ese orden. Crea la variable con `let mut`. Usa `+=` al menos una vez. Los dos números salen de las variables |

- El orden de las líneas, los nombres y los espacios del código dan igual. También vale sumar los 19 de una vez,
  escribir la cuenta dentro del `println!` o poner el tipo de las variables: el enunciado las pide de una manera,
  pero el criterio solo mira lo de la tabla.
- `let campanadas = campanadas + 9;` imprime lo mismo, pero no cuenta: crea otra variable en vez de cambiar la
  que hay, y A16 pide justo cambiarla.
- Escribir `27` o `54` dentro del texto no cuenta: el programa ya no hace la cuenta.
- Un programa que compila y falla en una letra del texto **no cumple**. Apúntalo como «casi» en el informe,
  porque dice algo distinto de no saber escribirlo.

**A16 se cumple si los dos programas cumplen su fila, sin ayuda y dentro de los 7 minutos.** Si no, el plan pide
más ruedas de «escribir con red» y más pasos tecleados en las cajas del distrito.

### Una solución

Programa 1:

```rust
fn main() {
    println!("*** REVIENTACAJAS ***");
}
```

Programa 2:

```rust
fn main() {
    let mut campanadas = 8;
    campanadas += 9;
    campanadas += 10;
    let segundos = campanadas * 2;
    println!("Campanadas: {campanadas}");
    println!("Duran {segundos} segundos");
}
```

### Si algo no salió, qué mirar

| Lo que contestó el Escribano | Qué falta |
|---|---|
| `E0601`, no encuentra `main` | La puerta del programa: `fn main() {` y su `}` |
| `E0423`, sobre `println` | El `!` de `println!` |
| `E0384`, no se puede cambiar dos veces | El `mut` de `let mut campanadas` |
| `E0425`, no encuentra un nombre | Ese nombre está escrito de otra manera más arriba, o falta su `let` |
| `expected ;` | Un `;` al final de la línea que señala |
