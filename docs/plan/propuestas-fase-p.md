# Propuestas para cerrar FP12 y FP13 (Fase P)

> **Respondido el 18-12-2026:** elegiste la opción A en las seis decisiones (anotadas en
> [`decisiones.md`](decisiones.md)) y ya están aplicadas al canon 1.3, al plan maestro 1.3 y a las
> secciones. Este documento queda como registro de las opciones y sus motivos.
>
> El apartado C, al final, prepara las cinco decisiones pequeñas de la revisión 1.4 (K129 a K133):
> también respondidas el 18-12-2026, con la opción A en las cinco, y aplicadas.
>
> **Nota de la versión 1.5 del plan (18-12-2026).** Donde este registro habla de «rondas con
> principiantes», de la «ronda 1» o del criterio A11 con varias personas, léase la sesión de juego
> del propio usuario en H1 y, tras publicar, los datos de uso: no hay probadores externos
> [usuario FP9] (plan 7.6.8). El razonamiento de cada opción no cambia.
>
> Documento de trabajo del 18-12-2026. Prepara las seis decisiones que piden las tareas **FP12** y
> **FP13** de la Fase P (plan maestro, apartado 7.3) para que puedas elegir sin leerte el plan
> entero. No cambia nada por sí mismo: cuando decidas, el agente de documentación lleva tu
> respuesta al canon y a las secciones (lista de archivos al final de cada punto).
>
> **Plazo:** las reglas de FP13 tienen que estar escritas **antes del 8-01-2027** (plan 7.3, FP13)
> y K97 y K103 se cierran antes de que empiece H1a, el 8-02-2027 (plan 7.13) [verificado].
>
> **Marcas:** **[verificado]** = lo he comprobado en el archivo que se cita (o, si es código,
> compilándolo con `rustc` 1.100); **[propuesta]** = lo propone este documento y no vale hasta que
> lo apruebes; **[sin verificar]** = no lo he podido comprobar.
>
> **Cómo responder:** escribe en la columna «Tu respuesta» la letra de la opción (A, B o C), o
> «otra» y una frase. Si apruebas la recomendada, basta con «A».

---

## Resumen

| Decisión | Qué se decide | Recomendación | Tu respuesta |
|---|---|---|---|
| **K97** | Cuántos retos lleva el MVP para que cada rueda fallada vuelva con otra pregunta | **A.** Subir a 73 retos (17 + 28 + 28): solo 2 son retos nuevos; los otros 8 se adelantan de H2 | **A** (18-12-2026) |
| **K103** | Si la taquilla de la estación cuenta como caja del prólogo | **A.** Sí cuenta: el prólogo tiene 4 cajas, como las demás paradas | **A** (18-12-2026) |
| **Regla 1** | Aprobar la lista de llaves `C00.1` a `C00.9` del prólogo | **A.** Aprobarla tal cual (9 llaves, las 148 no cambian), con 4 precisiones que no tocan ninguna cifra | **A** (18-12-2026) |
| **Regla 2** | Cómo enseña la pantalla el contador del prólogo | **A.** «Caja 1 de 4: La taquilla de la estación», con el mismo formato que en todas las paradas | **A** (18-12-2026) |
| **Regla 3** | Si el silenciador se gasta cuando la combinación acierta | **A.** Sí: se gasta al probar la combinación, salga como salga | **A** (18-12-2026) |
| **Regla 4** | Cómo se ve en el plano una parada «Convalidada» | **A.** Disco sin rellenar con sus cajas reales y un sello propio, no como terminada | **A** (18-12-2026) |

**Lo más importante que he encontrado al prepararlo:**

1. **La alternativa de K97, tal como está escrita, no cierra el conflicto** [verificado]. Una
   excepción «solo para el prólogo» deja a los Casilleros y al Mercado con 24 retos para 14 ranuras
   cada uno, así que la regla se seguiría incumpliendo en 8 ranuras. La cifra de 63 del criterio A2
   solo sale si la excepción vale para todo el MVP (opción C de K97).
2. **La lista `C00` es coherente** y cuadra con las 148 llaves, pero tiene cuatro cabos sueltos
   pequeños (regla 1, apartado «Revisión de la lista»).
3. **No las cuatro reglas de FP13 bloquean H1a** [verificado]. Las reglas 1 y 2 sí. La regla 3
   hace falta para H1, porque el silenciador llega con el mercado mínimo, y la regla 4 hace falta
   para H2, cuando llega la prueba de acceso (plan 7.4.1, tabla g). Decidirlas ahora es barato,
   pero si quieres priorizar, empieza por K97, K103 y las reglas 1 y 2.

---

## A) FP12: los dos conflictos abiertos del canon

### K97. Cuántos retos lleva el MVP

**Qué hay que decidir.** Cada hueco de una caja (una **ranura**) tiene que tener al menos dos retos
distintos (dos **variantes**). Así, cuando fallas una rueda, vuelve un poco después con otro
programa del mismo concepto, nunca con la misma pregunta. El MVP tiene menos retos de los que pide
esa regla, y hay que elegir entre escribir los que faltan o permitir una excepción.

**Lo que verías al jugar.** En la primera hucha de los Casilleros fallas «¿Qué imprime este
programa?». Dos ruedas después la rueda vuelve:

- con dos variantes, vuelve **otro programa** que pregunta lo mismo con otras cifras;
- con una sola, vuelve **el mismo programa** con las opciones barajadas. Ya sabes que la que
  elegiste no era, así que puedes acertar descartando sin haber entendido nada.

**Las cuentas** [verificado con canon c.2, d.2 y plan 7.13]:

| Parada | Ranuras (ruedas de las cajas obligatorias) | Retos que pide la regla | Retos previstos en el MVP | Faltan |
|---|---|---|---|---|
| 0 Estación del Norte | 8 (dos huchas de 4) | 16, más R00.6, que se usa dentro de `J00`: **17** | 15 | 2 |
| 1 Barrio de los Casilleros | 14 (4 + 5 + 5) | **28** | 24 | 4 |
| 2 Mercado de Pesos y Medidas | 14 (4 + 5 + 5) | **28** | 24 | 4 |
| **Total** | **36** | **73** | **63** | **10** |

Un dato que abarata la opción A [verificado, canon c.2]: el banco completo ya prevé 30 retos para
los Casilleros y 35 para el Mercado; en el MVP solo se escribían 24 de cada uno y el resto en H2. Los
8 retos que faltan en esas dos paradas **no son trabajo nuevo: se adelantan de H2 a H1**. Solo los
2 del prólogo son retos nuevos para el proyecto.

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Subir a 73 retos (17 + 28 + 28) (Recomendada)** | Se cumple la regla en todas las ranuras desde el primer día. Las rondas con principiantes (criterio A11; desde la 1.5, tu sesión de H1 [usuario FP9]) y los datos de uso miden retos que no se pueden acertar descartando. La CI no necesita excepciones | Unas **6 a 10 horas** más de escritura en H1 (10 retos a 0,6-1 h cada uno, plan 7.5), de ellas 1,2 a 2 h en H1a. En el conjunto del proyecto solo se suman 2 retos | Banco: **555 → 557 retos** y piezas evaluables **578 → 580** (canon d.1). Prólogo: 15 → 17 (canon c.2, temario §3.1, sistemas §1.2, CO02). H1: «entre 63 y 73» pasa a **73** (resumen ejecutivo, 7.4.4 y A2). Criterio 4 de H1a: 17. Las fechas no se mueven: es menos del 1 % de las 170-290 JP de H1 [propuesta] |
| B. Excepción solo en el prólogo (la alternativa tal como la escribe el plan) | Ahorra 2 retos (1,2 a 2 h) | **No cierra K97**: los Casilleros y el Mercado tienen que subir a 28 igualmente, así que el total queda en **71** (15 + 28 + 28). En 2 ranuras del prólogo la rueda fallada vuelve con la misma pregunta, justo en los primeros 30 minutos de quien nunca ha programado | Excepción escrita en canon d.1 («en el prólogo, una ranura puede tener una sola variante en H1a y H1»). La CI tiene que aceptar esa excepción. H1: 71 retos. El banco sigue en 555 |
| C. Excepción en todo el MVP (63 retos, 15 + 24 + 24) | Ahorra 6 a 10 h en H1 | **10 ranuras** con una sola variante (2 + 4 + 4): en la versión que se publica y con la que se mide la ronda 1 (desde la 1.5, tu sesión de H1 [usuario FP9]), una de cada cuatro ranuras deja acertar descartando. En H2 hay que volver a esas cajas | Excepción en canon d.1 para las paradas 0 a 2 hasta H2. La CI acepta una sola variante en esas paradas. A2 queda en 63. El riesgo R49 sigue abierto hasta H2 |

**Recomendación: A (Recomendada).** El coste real son 2 retos nuevos y adelantar 8 que ya estaban
previstos. A cambio, la regla que sostiene «nunca la misma pregunta» (canon d.4) se cumple en la
versión pública, que es la que van a probar los principiantes.

**Un aviso** [sin verificar]: si `J01` y `J02` usan un reto del banco dentro de la caja del
distrito, como `J00` usa R00.6, cada una de esas paradas necesitaría 29 y el total sería 75. El
plan no lo dice; hay que confirmarlo al repartir los retos (CO10).

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: c.2 (filas 0, 1 y 2 y total), d.1 (555 → 557 y 578 → 580), e.7 (fila K97,
  cerrada) y el párrafo de entrada de e.7 («dos quedan abiertos»).
- `docs/PLAN_MAESTRO.md`: línea de estado del principio (K97 abierto), resumen ejecutivo («Entre 63
  y 73 retos»), tabla de JP por hito («Más de 63 retos»), 7.4.1 a (filas 0 a 2), 7.4.3 (Retos y
  criterio 4), 7.4.4 (Retos y A2), 7.5 (CO02: 15 retos), 7.13 n.º 1, registro de riesgos (R49) y
  las menciones a «K97 y K103 abiertos» del anexo de documentos y del registro de cambios.
- `docs/plan/secciones/pedagogia-temario.md` §3.1 (15 → 17 en el capítulo 0).
- `docs/plan/secciones/sistemas-de-juego.md` §1.2 (tabla y recuento).
- `docs/plan/secciones/hoja-de-ruta.md`: H1 («63+ retos»), criterio 4 de H1a, A2 y CO02.

---

### K103. ¿La taquilla de la estación cuenta como caja del prólogo?

**Qué hay que decidir.** El prólogo empieza con la **taquilla de la estación**, el juego clásico de
adivinar la combinación, todavía sin Rust. Después vienen dos huchas y la caja del distrito `J00`.
Hay que decidir si el prólogo tiene **4 cajas** (la taquilla cuenta) o **3** (la taquilla es un
calentamiento que no entra en la cuenta).

**Lo que verías al jugar.** Al empezar la taquilla, la placa de arriba diría «Caja 1 de 4: La
taquilla de la estación» (si cuenta) o solo «La taquilla de la estación» y, después, «Caja 1 de 3»
en la primera hucha (si no cuenta). En el plano, el disco de la Estación del Norte tendría un anillo
de 4 trozos o de 3.

**Lo que ya dice el plan** [verificado]:

- El canon llama a la taquilla «Primera caja del prólogo», con apertura corta y 20 monedas fijas
  (canon d.2).
- La regla del contador (canon d.2, K24) dice que el anillo de cada parada tiene una muesca por caja
  obligatoria y que la caja del distrito entra en la cuenta: 4 en todas las paradas menos el
  Archivo Municipal, que cuenta por sala.
- La maqueta del plano (`maquetas/plano.html`) pone 3 cajas en la parada 0 y es anterior al canon.
- El plano solo se abre al abrir `J00` (al recibir el carné de la banda, plan 2.6). Es decir: la
  primera vez que juegas, el anillo del prólogo no se ve hasta que está completo. Lo que se ve
  mientras juegas es la placa con «Caja N de...».
- La insignia `primer_clac` («Abre tu primera caja», con la frase «Todos empezamos por una hucha»)
  se gana con la primera caja abierta (plan 1.14.8 y 3.10.4). Si la taquilla cuenta, se gana en la taquilla y
  la frase ya no es exacta.

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Cuenta: el prólogo tiene 4 cajas (Recomendada)** | Una sola regla en todo el juego: 4 muescas por parada. El canon ya la llama caja y se comporta como una (apertura, botín). El núcleo no necesita casos especiales. «Primer clac» llega en los primeros minutos: un éxito temprano para quien empieza | Corregir la maqueta del plano (3 → 4), que ya estaba pendiente en FP3. Cambiar la frase de `primer_clac`, por ejemplo a «Todos empezamos por la taquilla de la estación» [propuesta] | Canon d.2 (una línea que lo diga) y e.7 (K103 cerrado). Plan 1.10, 1.15 n.º 6 y 7.13 n.º 3. Maqueta del plano |
| B. No cuenta: el prólogo tiene 3 cajas | Coincide con la maqueta. «Caja» queda reservada a las ruedas con Rust | Una excepción a K24 y a d.2. El núcleo y la interfaz tienen que saltarse un tipo de caja al contar. Decidir si `cajas_abiertas` la cuenta. Quien abre la taquilla y sale ve «0 de 3» después de haber abierto algo | Canon d.2 (la taquilla deja de ser «caja» en el contador), e.7, sistemas §1.2, plan 1.10 y 3.9 (`primer_clac`) |
| C. Cuenta aparte, como la caja blindada | Distingue a la vista el juego sin Rust del resto | Una tercera clase de muesca en el anillo solo para una parada. Más diseño, más arte y más pruebas, y una cosa más que explicar en los primeros 10 minutos | Canon d.2 (nueva marca en el anillo), UX P05, arte (icono), maqueta del plano |

**Recomendación: A (Recomendada).** Es la única opción que no crea una excepción. La diferencia
entre la taquilla y las huchas ya se ve en la propia pantalla: la taquilla solo enseña el dial y las
ruedas (plan 4.6.1, «Presentación de la cerradura») [verificado].

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: d.2 (frase «la taquilla cuenta como caja 1 del prólogo»), e.7 (fila K103,
  cerrada).
- `docs/PLAN_MAESTRO.md`: 1.10 (nota sobre la maqueta «3 de 3 cajas»), 1.15 n.º 6, 1.14.8 y 3.10.4 (frase de
  `primer_clac`), 4.3.1 (el diagrama de la primera vez pone la «primera apertura» después de `J00`),
  7.13 n.º 3.
- `docs/plan/secciones/sistemas-de-juego.md` §6 (`primer_clac`).
- `docs/plan/maquetas/plano.html` (`cajas: 3` → `cajas: 4` en la parada 0).
- La parte de pantalla va en la regla 2.

---

## B) FP13: cuatro reglas que bloquean H0 y H1a

### Regla 1. La lista de llaves `C00.1` a `C00.9`

**Qué hay que decidir.** Cada concepto que se aprende es una **llave** del llavero. El temario usa
nueve llaves en el prólogo (`C00.1` a `C00.9`) pero nunca las enumera; el plan maestro (2.6) dedujo
una lista de los retos ya escritos. Hay que aprobarla (o cambiarla) para poder escribir los retos
del prólogo y el archivo `conceptos.toml`.

**Lo que verías al jugar.** En el MVP el llavero todavía no se ve (llega en H2), pero el juego ya
apunta cada acierto en la llave que toca (plan 7.4.4). Cuando el llavero llegue, el aro de la
Estación del Norte enseñará estas nueve llaves, y cada rueda del prólogo sube o no una de ellas.

**La lista propuesta** (plan 2.6) [verificado]:

| Llave | Concepto |
|---|---|
| C00.1 | Un programa es una lista de instrucciones que se siguen en orden y al pie de la letra |
| C00.2 | Código fuente (texto que escribes) frente a programa ejecutable |
| C00.3 | Compilar (traducir y revisar) frente a ejecutar; `cargo run` hace las dos cosas |
| C00.4 | `fn main`: la puerta por la que empieza todo programa |
| C00.5 | `println!`: el `!`, las comillas y lo que aparece en pantalla |
| C00.6 | Comentarios `//`: notas para personas que el compilador ignora |
| C00.7 | La forma del código: llaves `{ }` y punto y coma `;` |
| C00.8 | Error al compilar (lo para el Escribano) frente a error al ejecutar (llega la inspectora) |
| C00.9 | Leer una ficha: la primera línea, `-->`, `^^^` y `help:` |

#### Revisión de la lista

**1. Cuadra con las 148 llaves** [verificado]. La tabla c.1 del canon da 9 llaves a la parada 0 y
la suma de todas las paradas es 148 (9 + 9 + 9 + 8 + 10 + 9 + 7 + 7 + 8 + 10 + 8 + 10 + 9 + 9 + 7 +
9 + 10). El temario (§3.1) también da 9.

**2. Cubre lo que dice el canon** [verificado]. La columna «Qué se aprende» de c.1 («qué es un
programa, `fn main`, `println!`, comentarios, compilar frente a ejecutar, leer un error») está
entera en la lista, y nada de la lista se sale del Libro 1 y 3.4.

**3. Coincide con los retos ya escritos** [verificado, temario §5.0 y plan 2.6]:

| Llave | Escena donde se enseña (temario §2.2) | Retos escritos que la usan | ¿Se enseña solo con lo anterior? |
|---|---|---|---|
| C00.1 | 0.1 | R00.5, R00.6 | Sí: no necesita nada |
| C00.2 | 0.2 | Ninguno propio (R00.6 dice «C00.1 a C00.6») | Sí, con C00.1 |
| C00.3 | 0.2 | Ninguno propio (R00.6) | Sí, con C00.2 |
| C00.4 | 0.3 | R00.4, R00.5 | Sí |
| C00.5 | 0.3 | R00.1, R00.2, R00.5 | Sí |
| C00.6 | 0.4 | R00.1 | Sí, con C00.5 |
| C00.7 | 0.3 | R00.3 | Sí, con C00.4 y C00.5 |
| C00.8 | 0.5 | R02.6 (parada 2); ninguno en el prólogo | Sí, con C00.3, pero ver el punto 4 b |
| C00.9 | 0.5 | R00.2, R00.3 y R14.8 (parada 14) | Sí, con C00.8, pero ver el punto 4 a |

El orden de los conceptos es bueno: va de lo que no lleva código (C00.1) a leer código (C00.4 a
C00.7) y a leer errores (C00.8 y C00.9), y cada llave se apoya solo en las anteriores. Las ideas
equivocadas del temario (§2.4) y los objetivos 1 a 6 tienen todos su llave.

**4. Los cabos sueltos** (ninguno obliga a cambiar la lista):

- **a) Un reto usa una llave antes de enseñarla** [verificado]. R00.2 pide leer la línea `help:`
  (C00.9), pero la anatomía de la ficha se enseña en la escena 0.5. Si R00.2 cae en la primera
  hucha, se pregunta algo que aún no se ha explicado. Solución [propuesta]: R00.2 va en la segunda
  hucha, después de la escena 0.5.
- **b) C00.8 no tiene reto propio en el prólogo** [verificado]. Su primer reto con código es R02.6,
  en el Mercado. En el prólogo solo se enseña clasificando situaciones descritas. Se puede hacer un
  reto con código usando `panic!` de forma explícita: lo he compilado con `rustc` 1.100 y el
  programa compila (con una nota al margen, `unreachable statement`), imprime la primera línea y se
  detiene al ejecutar con el mensaje del pánico [verificado]. Introduce la macro `panic!` antes de
  Correos, pero solo para leerla. Recomiendo que el agente de temario elija entre ese reto o dejar
  C00.8 en «clasificar situaciones» [propuesta]. Lo mismo hace falta para el paso 5 de la lámina
  L00, que enseña a la inspectora llegando a una línea que falla al ejecutar [sin verificar qué
  programa usa].
- **c) Hay 9 llaves y solo 8 ranuras** [verificado]. Las dos huchas del prólogo tienen 8 ruedas, y
  cada ranura tiene un solo concepto principal (sistemas §3.1). Al menos una llave no será la
  principal de ninguna ranura. Lo natural es que sea C00.2, como concepto secundario de C00.3
  [propuesta]. El plan no dice si un acierto sube también las llaves secundarias de un reto
  [sin verificar]; si no las sube, C00.2 no pasaría nunca de «en bruto». Hay que fijarlo en
  sistemas §4.7 al repartir los retos (CO10).
- **d) Dos detalles menores** [verificado]. C00.7 se enseña en la escena 0.3, antes que C00.6
  (escena 0.4): los números no siguen el orden de las escenas, aunque sí el orden en que se evalúan
  por primera vez (R00.1 antes que R00.3). Y C00.7 es la única llave sin objetivo medible propio en
  el temario (§2.1). Se puede añadir uno: «Señala dónde falta un `;` en una ficha real» [propuesta].

Un reparto posible de las 8 ranuras, para que el agente de contenido no empiece de cero
[propuesta]: primera hucha, C00.1, C00.3 (con C00.2 como secundaria), C00.5 y C00.6; segunda
hucha, C00.4, C00.7, C00.8 y C00.9. `J00` reúne C00.1 a C00.6 y termina tecleando `fn main() {` y
el `println!`, con llaves y punto y coma (C00.7).

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Aprobar la lista tal cual, con las precisiones a, b y c (Recomendada)** | Las 148 llaves y los retos escritos no cambian. Desbloquea los retos del prólogo y `conceptos.toml` | Hay que escribir las precisiones en el temario y decidir el punto c en sistemas | Temario: tabla de llaves en §2, objetivo de C00.7, orden de R00.2. Plan 2.6 pierde la marca «[propuesta de este capítulo]» y 2.13 n.º 1 se cierra |
| B. Aprobarla y cambiar los números de C00.6 y C00.7 para que sigan el orden de las escenas | Los números cuentan la historia del prólogo en orden | Hay que renumerar R00.1, R00.3 y R00.6 en el temario y los títulos de los ejemplos del plan 2.6. Gana poco | Lo de A, más esos cambios de números |
| C. Juntar C00.2 con C00.3 y dar una llave a la estrategia de lectura de la escena 0.7 («una línea cada vez»), que hoy no tiene | Siguen siendo 9 llaves y 148. Cada llave tendría su ranura, y la estrategia que el juego repite en todas las paradas se mediría | Hay que renumerar C00.3 a C00.9 en 6 retos del prólogo, en R02.6 y en R14.8, y en el plan 2.6. Una estrategia es más difícil de evaluar con retos cerrados que un concepto | Temario §2 y §5, plan 2.6 y los retos citados |

**Recomendación: A (Recomendada).** La lista es coherente y no conviene renumerar retos ya
verificados a tres semanas del plazo. La opción C es una buena idea para revisar con los datos de la
ronda 1 (desde la 1.5, tu sesión de H1 y los datos de uso [usuario FP9]), no ahora.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/secciones/pedagogia-temario.md`: §2 (tabla de las 9 llaves y objetivo de C00.7) y §5.0
  (orden de R00.2; reto de C00.8 si se escribe).
- `docs/PLAN_MAESTRO.md`: 2.6 (quitar «[propuesta de este capítulo]») y 2.13 n.º 1.
- `docs/plan/secciones/sistemas-de-juego.md` §4.7 (si un acierto sube las llaves secundarias).
- `contenido/conceptos.toml`, cuando se cree (todavía no existe) [verificado].

---

### Regla 2. Cómo cuenta la pantalla las cajas del prólogo (la parte de UX de K103)

**Qué hay que decidir.** K103 dice si la taquilla cuenta; esta regla dice **cómo se enseña** en
pantalla: qué pone la placa en la taquilla y en las huchas, qué oye quien usa lector de pantalla y
qué pone el plano. Depende de lo que elijas en K103.

**Lo que verías al jugar.** Arriba de la pantalla de la cerradura hay una placa con el nombre de la
caja. En el resto del juego pone, por ejemplo, «Caja fuerte 2 de 4: La aduana del muelle» (canon
K92). La pregunta es qué pone en el prólogo.

**Lo que ya dice el plan** [verificado]: la ficha de UX del plano (P05) pone en la parada 0 la
palabra «prólogo» en lugar de «N de N cajas». En la taquilla solo se ven el dial y las ruedas: los
pilotos, la bolsa y las pistas aparecen después (plan 4.6.1, «Presentación de la cerradura»).

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Con K103 = A: el mismo formato que en todas las paradas (Recomendada)** | Quien juega sabe desde el primer minuto cuánto le falta. No hay que enseñar dos formas de contar. Las pruebas de extremo a extremo comprueban un solo formato | Ninguno importante: es una línea de texto en una pantalla que ya existe | Placa: «Caja 1 de 4: La taquilla de la estación», «Hucha 2 de 4», «Hucha 3 de 4» y «Caja del distrito 4 de 4: La prueba de la banda» [propuesta]. Lector de pantalla: «Caja 1 de 4: la taquilla de la estación. Juego clásico, todavía sin Rust.» [propuesta]. Plano: se queda «prólogo» y el anillo de 4; nombre accesible «Parada 0, Estación del Norte, prólogo: 4 de 4 cajas» [propuesta] |
| B. Con K103 = A, pero sin contador en la taquilla | Menos cosas en pantalla en el primer minuto, en línea con la presentación por partes | La primera hucha aparece como «Hucha 2 de 4» sin que antes se haya visto «1 de 4», y eso puede despistar | Una excepción en la ficha de la cerradura (P08) solo para la taquilla |
| C. Con K103 = B: la taquilla sin número y el contador empieza en la primera hucha | Coherente con «la taquilla no cuenta» | Las de K103 B: un caso especial en la placa, en el contador y en el plano | Placa: «La taquilla de la estación» y, después, «Hucha 1 de 3». Anillo de 3 |

**Recomendación: A (Recomendada).** Si eliges A en K103, esta es la forma más sencilla de cumplirla,
y saber cuánto falta tranquiliza a quien empieza. Si en K103 eliges B, la regla 2 pasa a ser la C.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/secciones/ux-pantallas-y-componentes.md`: P05 (estado del prólogo y nombre accesible)
  y P08 (placa de la taquilla).
- `docs/PLAN_MAESTRO.md`: 4.5.1 (P05) y 4.6.1 (P08: la placa y la tabla «Presentación de la
  cerradura», que diga que la placa con el contador se ve ya en la taquilla).
- `docs/plan/canon.md` d.2, párrafo «Contador visible (K24)»: una frase para el prólogo.
- `docs/plan/maquetas/plano.html`.

---

### Regla 3. ¿El silenciador se gasta si la combinación acierta?

**Qué hay que decidir.** El **silenciador** se compra al Tuerto (30 monedas, como mucho 3 en el
bolsillo) y se pone **antes** de probar una combinación: si esa combinación falla, no se enciende
piloto (canon d.5, K30) [verificado]. Nadie ha dicho qué pasa si la combinación **acierta**: si el
silenciador se pierde, si sigue puesto para la rueda siguiente o si vuelve al bolsillo.

**Lo que verías al jugar.** Llevas dos pilotos encendidos en una caja fuerte y dudas en una rueda.
Pones el silenciador, pruebas… y aciertas. ¿Te quedan 2 silenciadores en el bolsillo o 3? ¿Y en la
rueda siguiente, sigue puesto?

**Lo que ya dice el plan** [verificado]:

- El silenciador solo protege la prima de la caja y la bolsa; la rueda fallada vuelve con otra
  variante y, para la llave, es un fallo normal (canon d.5).
- Sistemas §3.3 dice que el silenciador «absorbe un piloto», y el estado de la caja guarda si está
  puesto con un solo dato (`silenciador_montado`, sistemas §9). Las tres opciones caben en ese dato.
- La ficha de UX de la cerradura (P08) dice «puedes volver a intentarlo» y la de resultado (P09)
  tiene un botón «Volver a intentarlo». Las dos son anteriores al canon y contradicen K30: la rueda
  no se repite, vuelve con otra variante. Hay que corregirlas de todas formas (FP3).

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Se gasta al probar, salga como salga (Recomendada)** | Es una apuesta de verdad: lo pones cuando dudas, y eso entrena lo mismo que el selector de seguridad («Lo dudo»). La regla cabe en una frase. Sigue siendo un sumidero de monedas, que es su papel en la economía | Si aciertas, puede parecer que lo has «tirado». Se compensa con el texto: el aviso dice antes de probar que se gasta, y al acertar se celebra el acierto, no la pérdida | Canon d.5: «Se gasta al probar la combinación, acierte o falle. Con "No lo sé todavía" no se gasta y sigue puesto.» [propuesta]. Texto bajo el botón: «Silenciador puesto: si esta combinación falla, no se enciende piloto. Se gasta al probar.» [propuesta] |
| B. Solo se gasta si falla; si acierta, sigue puesto para las ruedas siguientes de esa caja | Nunca se pierde «para nada». Coincide con la frase «absorbe un piloto» de sistemas §3.3 | Se pone una vez y se olvida: con uno en el bolsillo, el primer fallo de cada caja sale gratis por 30 monedas y ya no hay decisión antes de probar. Los pilotos son información (sistemas §3.3) y así se encienden menos | Canon d.5 y sistemas §3.10: «se queda puesto hasta que evita un piloto o se abre la caja» |
| C. Solo se gasta si falla; si acierta, vuelve al bolsillo y hay que ponerlo otra vez | Nunca se pierde y la decisión es rueda a rueda | Como no cuesta nada ponerlo, lo lógico es ponerlo siempre: un clic más en cada rueda sin decisión de verdad | Canon d.5 y sistemas §3.10; un evento más en el núcleo (devolver al bolsillo) |

**Recomendación: A (Recomendada).** Con B y C no hay ninguna razón para no llevarlo siempre puesto,
así que deja de ser una decisión. Con A, el silenciador sirve para lo que el plan dice que sirve:
proteger la prima y la bolsa en el momento delicado, por ejemplo con dos pilotos ya encendidos.

Casos que conviene dejar escritos con la opción A [propuesta]:

- Pulsar «No lo sé todavía» no es probar: el silenciador sigue puesto.
- Un «casi» (primer paso bien y segundo mal) sí es probar: se gasta, aunque el «casi» no enciende
  piloto.
- Solo se puede poner en ruedas que pueden encender piloto: retos cerrados (T01 a T12) en cajas con
  alarmas (canon d.3). En Aprendiz no se ofrece (ya está en d.5).

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: d.5 (fila «Silenciador») y b.5 (definición).
- `docs/plan/secciones/sistemas-de-juego.md`: §3.10 (regla) y §3.3 («absorbe un piloto» → «evita un
  piloto si la combinación falla»).
- `docs/plan/secciones/motor-de-retos-y-contenido.md` §2.6: el acierto con silenciador no es
  `ConPistas(2)` (2.13 n.º 4 del plan; K30).
- `docs/plan/secciones/ux-pantallas-y-componentes.md`: P08 (estado «Silenciador puesto»), P09 (fila
  «Fallo con silenciador») y P21 (texto y precio: dice 20 monedas; el canon, 30).
- `docs/PLAN_MAESTRO.md`: 2.4.2, 2.13 n.º 4, 3.4.6 (añadir la fila «Si la combinación acierta»),
  4.6.6 (P21), 6.7.7 y el glosario («Silenciador»).

---

### Regla 4. Cómo se ve en el plano una parada «Convalidada»

**Qué hay que decidir.** Quien ya sabe algo puede hacer la **prueba de acceso** de una parada: 8
ruedas sin pistas ni alarmas. Con 7 aciertos, la parada queda **convalidada**: se abre la siguiente
y las llaves evaluadas suben, pero **el pestillo sigue echado** hasta abrir la caja del distrito
(sistemas §4.4, canon c.4) [verificado]. Hay que decidir cómo se dibuja ese estado en el plano.

**Lo que verías al jugar.** Ya programas en otro lenguaje, haces la prueba de acceso del Puerto y
sacas 8 de 8. Vuelves al plano: ¿el Puerto parece terminado, parece sin empezar o tiene una marca
propia?

**Lo que ya dice el plan** [verificado]: la tabla de estados (plan 1.10.3) propone, sin decidir,
«como terminada, con un sello». «Terminada» es disco relleno y anillo completo, y el anillo tiene un
trozo por caja **abierta** (canon d.2, K24). La ficha del distrito (P06, plan 4.5.2) no tiene todavía
una fila para «convalidada». En el formato de la partida el estado ya existe (`Convalidada` en
`Acceso`, sistemas §9).

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Disco sin rellenar, con sus cajas reales, y un sello propio (Recomendada)** | Dice la verdad: el anillo enseña las cajas que de verdad has abierto (0 de 4 al convalidar) y el sello reconoce lo que sabes. Recuerda que falta la caja del distrito: sin ella no hay pestillo, y sin los 15 pestillos no se abre el Banco Central | Un icono nuevo (un sello redondo con ✓, de forma propia y no solo de color) y una fila más en las fichas de P05 y P06 | Plano: sello junto al disco y el texto «Convalidada. El pestillo pide su caja del distrito.» [propuesta]. Nombre accesible: «Parada 5, El Puerto: convalidada con la prueba de acceso, 0 de 4 cajas.» [propuesta]. P06: botón principal «Empezar la caja del distrito» [propuesta]. Al abrir la caja del distrito pasa a «Terminada» |
| B. Como terminada, con un sello (la propuesta actual de 1.10.3) | La recompensa más visible. Casi no hay que diseñar nada | El anillo diría «4 de 4 cajas» sin haber abierto ninguna, y el contador de pestillos no la incluiría: el plano se contradice. Si parece terminada, se puede olvidar la caja del distrito y quedarse sin el pestillo que pide el Banco Central | Plan 1.10.3 (quitar «[propuesta]»), UX P05 |
| C. Sin estado propio: se ve como «Disponible» con una línea de texto | Cero diseño y cero arte nuevos | El reconocimiento casi no se ve, y la etiqueta «Empieza aquí» de «Disponible» no encaja con alguien que ya ha demostrado lo que sabe | Plan 1.10.3 y UX P05 (una línea de texto) |

**Recomendación: A (Recomendada).** El plano no puede decir dos cosas a la vez («terminada» y
«pestillo echado»), y la caja del distrito es imprescindible para llegar al Banco Central. Hace falta
para H2 (la prueba de acceso llega en H2, plan 7.4.1 g) [verificado], pero decidirlo ahora no cuesta
nada.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/PLAN_MAESTRO.md`: 1.10.3 (fila «Convalidada»), 1.15 n.º 13, 4.5.2 (P06, tabla «Estados del
  botón principal», fila nueva) y 4.5.1 (P05).
- `docs/plan/secciones/ux-pantallas-y-componentes.md`: P05 (tabla de estados y leyenda) y P06.
- `docs/plan/secciones/direccion-creativa.md` §2.3 (el plano de Herrumbre).
- `docs/plan/secciones/arte-y-audio-produccion.md`: el icono del sello en la lista de iconos (A203).
- `docs/plan/maquetas/plano.html` (estado nuevo).

---

## Notas para quien aplique las decisiones

- **Hay dos copias del plan maestro** [verificado]: `docs/PLAN_MAESTRO.md`, que es la de
  referencia, y los capítulos de `docs/plan/maestro/`, que según `docs/plan/README.md` son la
  versión anterior al ensamblado. Las decisiones se aplican en `PLAN_MAESTRO.md`.
- **Las secciones son anteriores al canon** y varias contradicen ya lo que aquí se propone, aunque
  decidas otra cosa: UX P08, P09 y P21 sobre el silenciador; la maqueta del plano sobre el prólogo.
  Son trabajo de FP3 en cualquier caso.
- Este documento no toca ningún otro archivo. Cuando respondas, hace falta una *pull request* que
  cambie a la vez el canon, su registro (e.7) y las secciones afectadas (canon a.4).

---

## C) Revisión 1.4: decisiones pequeñas (18-12-2026)

> **Respondido y aplicado el 18-12-2026:** elegiste la opción A, la recomendada, en las cinco
> (anotadas en [`decisiones.md`](decisiones.md)). Ya están aplicadas al canon 1.4 (e.10, marca
> [usuario rev. 1.4]), al plan maestro 1.4 y a las secciones. Lo que sigue queda como registro de
> las opciones y sus motivos.
>
> **Cómo se preparó.** Al ajustar las secciones al canon 1.3 salieron contradicciones.
> Las que tenían una sola respuesta razonable ya están arregladas en la revisión 1.4 (canon e.10,
> K114 a K128). Estas cinco eran de diseño y solo las podías decidir tú; el canon las tuvo
> anotadas como abiertas (K129 a K133) hasta tu respuesta. Ninguna mueve las fechas.

### Resumen de la revisión 1.4

| Decisión | Qué se decide | Recomendación | Tu respuesta |
|---|---|---|---|
| **K129** | Si una insignia puede pedir acertar sin pistas, cuando el canon dice que ninguna lo exige | **A.** Cambiar la frase del canon, no las insignias: ninguna exige jugar **siempre** sin pistas | **A** (18-12-2026) |
| **K130** | Si un fallo baja también las llaves secundarias de un reto | **A.** No las baja, pero las trae al repaso de mañana | **A** (18-12-2026) |
| **K131** | Si «No lo sé todavía» cuenta como un fallo para que llegue el refuerzo de Reme | **A.** Sí cuenta, como ya hace el código de sistemas | **A** (18-12-2026) |
| **K132** | La imagen que explica qué es un *crate* | **A.** «El Ayuntamiento entero», como ya dice la lámina L13 | **A** (18-12-2026) |
| **K133** | La palabra «taquilla», que hoy nombra tres cosas | **A.** Cambiar solo el título de R02.6: «El casillero que no existe» | **A** (18-12-2026) |

**Lo que se arregló sin preguntarte** (por si quieres revisarlo; detalle en el canon, e.10): el
reto `J02` pedía predecir `250u8 + 10`, que en realidad no compila, y ahora usa un programa que sí
lo hace (lo he comprobado con `rustc` 1.100); el llavero decía «unos 6 minutos» donde la fórmula da
4; varios códigos significaban dos cosas y tienen ya prefijo propio (`banco-central`, `PL05.1`,
`CA1`, `CE1`, `E2E-01`, `SJ1`, `DS1`, `PJ0`); T13 «con red» sale ya en la tabla de tipos; el campo
`refuerzo` pasa a `al_acertar` y «vidas» a «tiempos de vida»; la portada y la primera pantalla no
chocaban, pero el texto no lo decía; «Primer clac» dibuja la taquilla; «vitrina esmaltada» y la
linterna de la mochila tienen su excepción; la hucha entra en el MVP; y el formato de los retos ya
dice que un acierto sube las llaves secundarias.

---

### K129. ¿Puede una insignia pedir acertar sin pistas?

**Qué hay que decidir.** El canon promete que **ninguna insignia exige jugar sin pistas** (canon
d.11) [verificado]. Pero seis insignias del catálogo sí lo piden en un momento concreto, y dos de
ellas están en el MVP. Hay que cambiar la promesa o cambiar las insignias.

**Lo que verías al jugar.** Abres la primera hucha de los Casilleros. En una rueda dudas y usas el
estetoscopio. Al terminar, miras el estuche: «Manos limpias. Abre una caja sin pedir ninguna
pista.» sigue sin conseguir. Has hecho justo lo que el juego te anima a hacer (pedir ayuda cuando
dudas) y te has quedado sin una insignia de plata.

**Lo que ya dice el plan** [verificado]:

- Las seis: `manos_limpias` (abrir una caja sin pistas, plata, **MVP**), `todavia` (tras «No lo sé
  todavía», acertar la variante sin pistas, hierro, **MVP**), `amigo_del_escribano`, `sin_chuleta`,
  `ni_una_sola_alarma` y `nada_en_el_apartado` (sistemas §6).
- Las pistas ya se pagan con botín y nunca quitan oficio: «una rueda alineada da el mismo oficio
  con o sin pistas» (sistemas §3.9). El botín ya premia acertar sin ayuda.
- La frase de d.11 quiere evitar que una insignia obligue a jugar de una manera durante todo el
  juego (igual que «sin días seguidos» o «sin una dificultad»). El plan maestro (3.10.1) y sistemas
  (§6.1) ya lo escriben así: ninguna exige jugar sin pistas «en toda la partida». Solo el canon
  (d.11) y el resumen del plan (1.14.8) lo dicen sin matiz.

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Cambiar la frase del canon, no las insignias (Recomendada)** | Premiar que un día abras una caja sin ayuda es un reconocimiento normal y no obliga a nada: ninguna de las seis pide jugar **siempre** sin pistas. El catálogo no cambia | Quien usa mucho las pistas puede tardar más en llenar el estuche. Hay que cuidar los textos para que pedir pista nunca suene mal | Canon d.11 y plan 1.14.8: «Ninguna insignia exige jugar sin pistas en toda la partida; seis premian un momento concreto sin ellas» [propuesta], como ya dicen plan 3.10.1 y sistemas §6.1 |
| B. Cambiar las seis insignias para que no pidan «sin pistas» | La promesa de d.11 se cumple tal cual: pedir pista nunca cuesta nada más que botín | Hay que reinventar seis condiciones, y algunos nombres pierden sentido («Manos limpias», «Sin chuleta»). Varias se parecerían a otras que ya existen | Sistemas §6 (seis filas), plan 1.14.8 y 3.10, textos y dibujos de las seis |
| C. Permitir siempre la primera pista: ninguna insignia prohíbe el estetoscopio | La pista más ligera (solo dice qué concepto está en juego) nunca cuesta una insignia. Encaja con el canon d.8, donde el estetoscopio tampoco baja la llave | Hay que cambiar las seis condiciones (de «0 pistas» a «como mucho el estetoscopio») y la promesa de d.11 sigue sin cumplirse del todo | Canon d.11 y sistemas §6 (seis condiciones) |

**Recomendación: A (Recomendada).** La frase del canon es la que está mal escrita: lo que quería
decir es que ninguna insignia te obliga a jugar de una forma todo el tiempo. Las seis insignias
premian algo bueno (resolver sin ayuda alguna vez) y no castigan a nadie.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: d.11 (línea «Lo que ninguna insignia exige») y K129 en e.10 (cerrarlo).
- `docs/PLAN_MAESTRO.md`: 1.14.8 (última frase). 3.10.1 ya lo dice bien.
- `docs/plan/secciones/sistemas-de-juego.md` §6.1: ya lo dice bien; no hay que tocarlo.

---

### K130. ¿Un fallo baja también las llaves secundarias?

**Qué hay que decidir.** Cada reto tiene una llave **principal** (la de su hueco en la caja) y puede
tener hasta dos **secundarias**. El 18-12-2026 decidiste que **un acierto sube también las
secundarias** (FP13, regla 1, precisión c) [verificado]. Nadie ha dicho qué hace un **fallo**.

**Lo que verías al jugar.** En el Mercado (parada 2) fallas R02.6, «La taquilla que no existe». Su
llave principal es C02.8 (las posiciones de un *array*) y la secundaria, C00.8 (los tipos de
error), una llave del prólogo que ya tenías tallada con 3 dientes. ¿Pierde C00.8 sus dientes por un
fallo que seguramente era de *arrays*?

**Lo que ya dice el plan** [verificado]:

- Un fallo devuelve la llave principal a la caja de Leitner 1, o a la 2 si estaba en la 4 o la 5
  (canon d.8). Una caja de Leitner es un escalón del repaso: cuanto más alta, más tarda en volver.
- La práctica libre ya tiene una regla parecida: «un fallo no cambia la caja, pero adelanta el
  repaso a mañana» (canon d.8).
- El código de referencia de sistemas (apéndice A) registra un resultado para una llave y no dice
  nada de las secundarias.

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. No las baja, pero las trae al repaso de mañana (Recomendada)** | Un fallo casi siempre es del concepto principal, así que no se castiga a la secundaria; pero si de verdad no la sabías, el repaso de mañana lo comprueba. Reutiliza una regla que ya existe (la de la práctica) | El repaso de mañana puede traer una o dos llaves más. Si hay demasiadas, esperan sin perder nada (canon d.8, «Lo que sobra») | Canon d.8 (fila «Llaves secundarias»): «Un fallo no las baja de caja; adelanta su repaso a mañana» [propuesta]; sistemas §4.7 y apéndice A (una prueba más) |
| B. Las baja igual que a la principal | Simétrico con el acierto y fácil de explicar | Un solo fallo puede tirar dos o tres llaves, también llaves viejas de otras paradas; el llavero se vería peor de lo que sabes de verdad | Canon d.8; sistemas §4.7 y apéndice A |
| C. No les hace nada | Lo más sencillo de programar | Si la culpa era de la secundaria, nadie se entera hasta su repaso normal, que puede tardar semanas. Las secundarias suben con los aciertos y nunca bajan: el llavero podría inflarse | Canon d.8; sistemas §4.7 |

**Recomendación: A (Recomendada).** Ni castiga una llave por un error que seguramente no era suyo
ni deja pasar uno que sí lo era: el repaso de mañana lo aclara en un minuto.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: d.8 (fila «Llaves secundarias del reto») y K130 en e.10.
- `docs/plan/secciones/sistemas-de-juego.md`: §4.7 (párrafo «Llaves secundarias») y apéndice A
  (código y una prueba nueva).
- `docs/plan/secciones/motor-de-retos-y-contenido.md` §1.7 (campo `conceptos`).
- `docs/PLAN_MAESTRO.md`: 2.6 (precisión c de la regla 1), 3.7.2 (la talla: cajas de Leitner) y
  6.6.6 (campo `conceptos`).

---

### K131. ¿«No lo sé todavía» cuenta para el refuerzo de Reme?

**Qué hay que decidir.** Tras **dos fallos seguidos** en el mismo concepto, Reme ofrece gratis su
**refuerzo**: una lámina con el código del reto, un ejemplo resuelto y un reto de completar sin
alarma (canon b.5) [verificado]. La decisión K86 dice que pulsar «No lo sé todavía» es **mejor que
un fallo** para la llave, pero no dice si cuenta como uno de esos dos fallos.

**Lo que verías al jugar.** En El Puerto pulsas «No lo sé todavía» en una rueda de `clone()`, lees
la explicación y, dos ruedas después, fallas la variante. ¿Aparece Reme con su refuerzo, o tienes
que fallar otra vez?

**Lo que ya dice el plan** [verificado]:

- El código de referencia de sistemas (apéndice A) ya lo cuenta: «Sigue contando para ofrecer el
  refuerzo de Reme (es ayuda, no castigo)».
- En dificultad Aprendiz el refuerzo llega tras **un** fallo; en Maestro se ofrece y no se lanza
  solo (sistemas §4.5).
- «No lo sé todavía» ya abre la explicación completa, sin encender piloto (canon b.5).

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Sí cuenta, como ya hace el código (Recomendada)** | Quien dice «no lo sé» y luego falla es justo quien más necesita el refuerzo. El refuerzo es una ayuda, no un castigo, así que contar el «No lo sé» no empeora nada | La frase «tras dos fallos seguidos» deja de ser exacta y hay que escribir «tras dos fallos o "No lo sé" seguidos». En Aprendiz, un solo «No lo sé» ya trae a Reme justo después de la explicación | Canon b.5 y d.5 (fila «Refuerzo de Reme»): una frase [propuesta]; sistemas §3.9 y §4.6; plan 3.4.5 |
| B. No cuenta: solo los fallos | La regla de b.5 se queda tal cual | Quien pulsa «No lo sé» varias veces se queda sin la ayuda más completa del juego, y el código del apéndice A hay que cambiarlo | Sistemas apéndice A (código y prueba); canon K86 (una nota) |
| C. Cuenta, pero si los dos son «No lo sé» Reme solo **ofrece** el refuerzo, con un botón, sin lanzarlo | Respeta que ya has visto dos explicaciones seguidas y no te interrumpe | Dos comportamientos distintos que explicar y probar | Canon b.5 y d.5; sistemas §3.9, §4.6 y apéndice A |

**Recomendación: A (Recomendada).** Es lo que ya hace el código y es coherente con K86: decir «no lo
sé» es honrado y merece la misma ayuda que un fallo, nunca menos.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: b.5 y d.5 (fila «Refuerzo de Reme»), K86 (una nota) y K131 en e.10.
- `docs/plan/secciones/sistemas-de-juego.md`: §3.9 (reglas de las pistas) y §4.6 (tabla del ajuste
  automático).
- `docs/plan/secciones/pedagogia-temario.md` §6.6.
- `docs/PLAN_MAESTRO.md`: 2.4.2, 3.4.4 y 3.4.5, y el glosario.

---

### K132. La imagen del *crate*

**Qué hay que decidir.** Un ***crate*** es un paquete de código de Rust: un programa o una
biblioteca. La dirección creativa lo explica con «**el expediente del Ayuntamiento**» (dirección
§9.3) [verificado]. Pero «Expediente» ya es el nombre de una pantalla del juego: la de tus
estadísticas (P19). Hay que elegir otra imagen.

**Lo que verías al jugar.** En la parada 9, Reme te dice: «Un *crate* es el expediente del
Ayuntamiento». Un minuto antes has abierto tu Expediente para ver cuántas llaves tienes pulidas.
¿Tu Expediente es un *crate*?

**Lo que ya dice el plan** [verificado]:

- La lámina L13 del plan maestro (2.7.10) ya dice otra cosa: «El *crate* es el Ayuntamiento; los
  módulos, departamentos», con la ventanilla «Atención al público» para `pub`.
- La tabla de metáforas del canon (b.6) no tiene fila para el *crate*; el temario lo llama solo
  «*crate* (paquete de código)».
- En el prólogo, «`main` es la puerta» (canon c.1).

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. «El Ayuntamiento entero», el edificio (Recomendada)** | Es lo que ya dice la lámina L13. Encaja con todo lo demás: dentro del edificio, el organigrama ordena los departamentos (módulos) y la ventanilla «Atención al público» es `pub`. Un programa es un edificio con puerta a la calle (`main`); una biblioteca, uno sin puerta a la calle, que solo atiende en ventanilla | «Edificio» es menos concreto que un papel | Dirección §9.3 (una fila) y canon b.6 (una fila nueva: «El Ayuntamiento entero», *crate*, «un paquete de código: un programa o una biblioteca») [propuesta] |
| B. Sin imagen propia: «*crate* (paquete de código)», como el temario | Nada que pueda chocar y una cosa menos que recordar | Es la única palabra de la parada 9 sin imagen | Dirección §9.3 (quitar la fila o dejarla sin metáfora) |
| C. «El legajo del Ayuntamiento» (otra palabra de papeles) | Sigue siendo un papel y no choca con ninguna pantalla | Palabra poco conocida para quien empieza; un papel no tiene departamentos ni ventanillas, así que encaja peor con el organigrama | Dirección §9.3 y canon b.6 |

**Recomendación: A (Recomendada).** El plan ya usa esa imagen en la lámina de la parada 9; solo
hay que quitar la frase que choca y apuntarla en el canon.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/canon.md`: b.6 (fila nueva) y K132 en e.10.
- `docs/plan/secciones/direccion-creativa.md` §9.3 (fila *crate*).
- `docs/plan/secciones/pedagogia-temario.md`, glosario del capítulo 10, si se quiere citar la
  imagen.

---

### K133. La palabra «taquilla», con tres sentidos

**Qué hay que decidir.** «Taquilla» nombra hoy tres cosas [verificado]: **la taquilla de la
estación**, la caja 1 del prólogo (K103); **una taquilla de la consigna**, la imagen del montículo
(*heap*) en El Puerto (canon b.6: «La consigna (con taquillas)», «Encargar una taquilla gemela»);
y, en el título de la rueda **R02.6 «La taquilla que no existe»**, un hueco de un *array*. Los dos
primeros encajan (en una estación hay consigna con taquillas), pero el tercero no.

**Lo que verías al jugar.** En el Mercado, R02.6 se llama «La taquilla que no existe» y trata de
pedir la posición 3 de un *array* de 3. Tres paradas después, en El Puerto, Reme te explica que las
taquillas están en la consigna, el montículo. Es fácil pensar que los *arrays* viven en el
montículo, y no es así: un *array* de tamaño fijo vive en la pila.

**Lo que ya dice el plan** [verificado]: la lámina L02 del Mercado dibuja el *array* como «una fila
de casilleros numerados desde 0» (plan 2.7.2; temario §3.6). Solo el título de R02.6 dice
«taquilla».

**Opciones.**

| Opción | Ventajas | Costes | Qué cambia en el plan |
|---|---|---|---|
| **A. Cambiar solo el título: R02.6 «El casillero que no existe» (Recomendada)** | Un solo cambio de texto. El *array* se queda con los casilleros, como en su lámina, y «taquilla» queda para la estación y la consigna, que sí casan | La taquilla de la estación sigue compartiendo palabra con el montículo. Se aprovecha: en El Puerto, Reme puede decir «¿Te acuerdas de la taquilla de la estación? La consigna está llena de ellas» | Temario §3.6 (título de R02.6) y plan 2.7.2 (rueda de ejemplo) |
| B. Cambiar también el nombre de la taquilla de la estación | «Taquilla» significaría una sola cosa | Toca lo que decidiste hoy en K103: la placa «Caja 1 de 4: La taquilla de la estación», la frase de «Primer clac», el modo clásico (canon b.7) y la maqueta | Canon b.7, d.2 y K103; plan 1.9, 1.14.8, 3.10.5 y 4.6.1; sistemas §5.7 y §6.5; maquetas |
| C. Dejarlo como está | Cero trabajo | El riesgo de la idea equivocada sobre dónde vive un *array* | Nada |

**Recomendación: A (Recomendada).** Arregla la única mezcla que puede enseñar algo falso y no toca
nada de lo que ya decidiste.

**Archivos y apartados que habrá que tocar** (con la opción A):

- `docs/plan/secciones/pedagogia-temario.md` §3.6 (título de R02.6).
- `docs/PLAN_MAESTRO.md` 2.7.2 (rueda de ejemplo R02.6).
- `docs/plan/canon.md`: K133 en e.10 (cerrarlo).
