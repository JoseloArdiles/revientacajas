# 2. Pedagogía: cómo enseña Rust el juego

Este capítulo explica cómo convierte Revientacajas el aprendizaje de Rust en un juego: qué
principios lo guían y en qué mecánica se traduce cada uno, cómo es la primera hora para quien nunca
ha programado, qué se aprende en cada parada de la Línea 1 (con sus objetivos, sus errores de
`rustc`, sus ideas equivocadas típicas, su lámina y su caja del distrito), qué tipos de reto hay y
cómo se corrigen, cómo funciona el repaso espaciado, cómo se evalúa y cómo enlaza todo con las 14
etapas de `examples/` y con el Libro en español.

Sigue el **canon** del plan (`plan/canon.md`), que manda sobre todo lo demás, y destila la sección
del temario (`pedagogia-temario.md`), el catálogo de tipos de reto del motor
(`motor-de-retos-y-contenido.md` §1) y las reglas de juego de la sección de sistemas
(`sistemas-de-juego.md`). Donde el temario decía otra cosa que el canon (las pistas, el «remate» de
la chuleta, el silenciador, las rachas, las ganzúas de seguridad, «con polvo», el modo Leyenda, el
rango por capítulo, la prueba de salida), aquí ya aparece corregido y se marca con **[canon]**.

**Todos los programas Rust de este capítulo se compilaron y ejecutaron con `rustc 1.100.0`
(0ef1bc386 2026-11-09), edición 2024**, en una carpeta temporal fuera del repositorio, como
`src/main.rs` de un *crate* llamado `golpe` (así aparecen las rutas en los mensajes). Las salidas y
los mensajes de error que se citan son los reales; se omiten las dos líneas finales que `rustc`
añade siempre (`error: aborting due to...` y `For more information...`). En los pánicos, el número
entre paréntesis tras `thread 'main'` identifica el hilo y cambia en cada ejecución.

**Palabras de este capítulo.** Quien construya el juego las conoce; quien aprende, quizá no.

| Palabra | Qué quiere decir aquí |
|---|---|
| `rustc` | El compilador de Rust: lee tu código, lo revisa y lo traduce a un programa que se puede ejecutar. En el juego lo personifica **el Escribano**. |
| Compilar y ejecutar | Compilar es traducir y revisar el código. Ejecutar es poner en marcha el programa ya traducido. Son dos momentos distintos y el juego los separa siempre. |
| Pánico (*panic*) | Cuando un programa que sí compiló se detiene a la fuerza **al ejecutarse** (por ejemplo, al pedir la posición 3 de una lista de 3). Lo trae **la inspectora Montero**. |
| Llave | Un **concepto** del temario, con identificador (`C05.4`, «mover al asignar»). Hay 148. Es la unidad con la que se mide lo que sabes. |
| Rueda | Un reto tal como lo ves: una pregunta sobre código Rust real. Al acertar, su muesca se alinea. |
| Caja | Grupo de 4 a 6 ruedas que se abren seguidas: hucha, caja fuerte, caja blindada (opcional) y caja del distrito. |
| Caja del distrito | La última caja de cada parada (`J00` a `J16`; en el temario se llamaba «jefe»). En la web se **monta**; en escritorio se **escribe código real**. |
| N1, N2, N3 | Nivel de un reto: **reconocer**, **aplicar** y **analizar**. |
| Distractor | Una opción incorrecta. Aquí cada distractor representa una **idea equivocada real** y trae su propia explicación. |
| Concepción errónea | Una idea equivocada que mucha gente tiene al aprender («asignar siempre copia»). En la interfaz se llama **idea a revisar**. |
| Lámina | Explicación visual paso a paso de lo que hace el código, que avanza con la **manivela**. |
| Ficha del Escribano | Cómo se presenta un error de compilación real de `rustc`, anotado en español. |
| Parte de la inspectora | Cómo se presenta un pánico: cono de linterna sobre la línea, mensaje real y lámina. |
| Caja de Leitner | Escalón interno (0 a 5) del repaso espaciado de cada llave. No es una caja del juego. |
| CI | Integración continua: las comprobaciones automáticas que se ejecutan en cada cambio del contenido. |

---

## 2.1 La idea en una página

El juego enseña con un ciclo muy corto: **leer un poco, responder, ver por qué**. Nunca hay más de
unos 90 segundos de lectura seguida. Cada rueda es una pregunta sobre un programa Rust de verdad;
acertar alinea la muesca y fallar enciende un piloto rojo, pero **siempre** se muestra la
explicación, con la lámina que hace visible lo que el Escribano «ve».

Cuatro promesas sostienen todo el diseño:

1. **Lo que el juego afirma sobre un programa lo ha dicho antes `rustc`.** Ninguna respuesta,
   salida, código de error o paso de una lámina llega al jugador sin que la CI haya compilado y
   ejecutado ese programa con el `rustc` fijado del proyecto (motor §0).
2. **Se mide lo que entiendes, no lo que abres.** El progreso real son las 148 llaves de tu
   llavero, no las cajas: una llave solo queda **pulida** si la aciertas en limpio en dos tipos de
   reto distintos y en dos días distintos.
3. **Fallar nunca quita lo aprendido.** Un fallo cuesta botín y enciende un piloto; nunca baja el
   oficio, ni las llaves talladas, ni los pestillos, ni las insignias.
4. **Los errores son maestros.** Los mensajes de `rustc` se muestran tal cual, en inglés, como los
   verás en tu ordenador, con una lectura guiada al lado. Aprender a leerlos es un objetivo del
   juego, no un obstáculo.

**Del aula al juego.** Cada pieza clásica de un curso tiene su nombre en Herrumbre:

| Pieza de un curso | Nombre en el juego | Cuántas hay en la 1.0 |
|---|---|---|
| Unidad didáctica | Parada (distrito) de la Línea 1 | 16 paradas (0 a 15) más el Banco Central |
| Mini-lección inicial | El plan del Jefe (5 a 8 minutos) | 114 páginas |
| Concepto | Llave del llavero | 148 |
| Ejercicio | Rueda (cada una con varias variantes) | 557 retos del banco |
| Examen de unidad | Caja del distrito | 17 (`J00` a `J16`) |
| Proyecto final | El golpe del siglo (Banco Central) | 6 fases (`PF1` a `PF6`) |
| Explicación visual | Lámina con manivela | 20 láminas y 69 guiones |
| Mensaje del compilador | Ficha del Escribano (con su «artículo», el código `E0xxx`) | 47 artículos explicados |
| Ayuda graduada | Las tres pistas del Tuerto | Estetoscopio, rayos X y chuleta |
| Tutoría | Reme: refuerzo tras dos fallos seguidos | Gratis, siempre |
| Repaso espaciado | El trabajito de la noche | Unos 10 minutos al día |
| Malentendido detectado | Idea a revisar (en el Cuaderno) | Unos 300 catalogados |

Toda la historia dura unas **31 horas** más unos 10 minutos diarios de repaso. Va del cero absoluto
(«qué es un programa») a un nivel intermedio de Rust: los capítulos 1 a 13 del Libro, con avances
puntuales de los capítulos 18 y 19, y el proyecto del capítulo 12 como final.

[Detalle: temario, «resumen y decisiones clave»](plan/secciones/pedagogia-temario.md#0-resumen-y-decisiones-clave)

---

## 2.2 Principios pedagógicos convertidos en mecánicas

### 2.2.1 Tabla de principios

Cada principio de la investigación sobre aprendizaje se convierte en algo que se ve y se toca en el
juego. Si una mecánica no sale de esta tabla, no entra.

| Principio | Qué dice la investigación (resumen) | Mecánica concreta | Dónde se ve |
|---|---|---|---|
| **Aprendizaje activo** | Se aprende más haciendo y prediciendo que leyendo. | Jugar consiste en responder. El plan del Jefe intercala una micro-pregunta cada 2 o 3 páginas. | Plan del Jefe, cerradura |
| **Práctica de recuperación** | Recordar sin mirar fortalece la memoria más que releer. | Todos los retos piden **predecir antes de ver**. El plan del Jefe termina con 2 preguntas «sin chuleta» que ocultan el código anterior. En el repaso, el Cuaderno no se abre. | Plan del Jefe, repaso |
| **Repetición espaciada** | Repasar con intervalos crecientes retiene mucho más que repasar todo seguido. | Leitner de 6 escalones por llave (0, 1, 3, 7, 16 y 35 días). El trabajito de la noche trae las llaves que tocan hoy. Las llaves vencidas muestran **óxido**. | Llavero, repaso, plano |
| **Práctica intercalada** | Mezclar tipos de problema enseña a elegir la estrategia correcta. | Desde la parada 6, 1 o 2 ruedas de cada caja (≈ 30 %) son de paradas anteriores, con su etiqueta («Del Puerto»). El repaso mezcla paradas. | Cajas desde la parada 6 |
| **Carga cognitiva** | La memoria de trabajo es limitada: hay que quitar lo que no ayuda. | Un solo concepto nuevo por reto. Límite de líneas por parada (§2.2.8). Nombres del mundo del juego. El error se ancla en la línea del código, no en otra pantalla. Las láminas avanzan solo cuando tú giras la manivela. | Todos los retos |
| **Del ejemplo resuelto a escribir** (*fading*) | Para quien empieza, estudiar ejemplos resueltos rinde más que resolver desde cero; la ayuda se retira poco a poco. | Cada concepto sigue: ejemplo comentado en el plan del Jefe, el mismo patrón con huecos, y después arreglar o escribir. Si aciertas el primer «completar», te saltas los ejemplos siguientes (efecto de inversión de la pericia). | Plan del Jefe, hucha, cajas fuertes |
| **Feedback explicativo e inmediato** | Explicar el porqué es mucho más útil que «bien» o «mal». | Tras cada combinación: veredicto, porqué, **por qué tentaba tu opción** (cada distractor tiene su texto), lámina y ficha. | Panel de resultado (§2.2.4) |
| **Errores del compilador como maestros** | Leer mensajes de error es una habilidad que se entrena. | Fichas del Escribano con el mensaje real anotado; retos de «leer la ficha» y de «arreglar el error»; insignia «Con el favor del Escribano». | Ficha del Escribano (§2.2.5) |
| **Separar compilar de ejecutar** | Confundir «no compila» con «falla al ejecutar» bloquea a quien empieza. | Dos personajes: el Escribano (antes de ejecutar) y la inspectora (al ejecutar), cada uno con su forma visual. Insignia «¿Escribano o inspectora?». | Fichas, partes, láminas |
| **Mentalidad de crecimiento** | Atribuir el resultado al esfuerzo y a la estrategia mejora la persistencia. | Lenguaje del «todavía»; botón «No lo sé todavía» sin piloto; insignias por estrategia (leer la ficha, volver tras un fallo), no por velocidad; nada se pierde por fallar. | Textos, insignias |
| **Metacognición y calibración** | Saber lo que sabes mejora el estudio; corregir un error cometido con mucha seguridad se recuerda especialmente bien (hipercorrección). | Selector opcional de seguridad: «Lo sé», «Creo que sí», «Lo dudo» **[canon]**. Si fallas con «Lo sé», el juego lo destaca y esa llave encabeza el próximo repaso. | Cerradura, expediente |
| **Acierto honesto** | Si adivinar compensa, se aprende menos. | Pregunta del porqué, «¿Compila?» en dos pasos, 4 opciones, variante distinta tras un fallo, pistas que nunca eliminan opciones (§2.2.6). | Cerradura |
| **Autonomía** | Elegir y ver el propio progreso sostiene la motivación. | Tres dificultades que se cambian sin perder nada (Aprendiz, Oficial, Maestro **[canon]**); dos ramas en el plano; prueba de acceso para convalidar lo que ya sabes. | Plano, ajustes |
| **Transferencia** | Lo aprendido en un formato debe funcionar fuera del juego. | Cajas del distrito con código real en escritorio, taller con las 14 etapas de `examples/` y un proyecto final que se enchufa al juego. | Taller, Banco Central |

[Detalle: temario, «tabla de principios»](plan/secciones/pedagogia-temario.md#11-tabla-de-principios)

### 2.2.2 El ciclo de un distrito

```mermaid
flowchart TD
    A[Llegada a la parada] --> B{¿Ya lo sabes?}
    B -- quiero probar --> PA[Prueba de acceso<br/>8 ruedas N2-N3, sin pistas ni alarmas]
    PA -- 7 de 8 --> CV[Parada convalidada]
    PA -- menos --> P
    B -- no --> P[El plan del Jefe<br/>5-8 min, micro-preguntas]
    P --> H[Hucha<br/>4 ruedas: N1 60 %, N2 40 %]
    H --> F2[Caja fuerte 2<br/>5 ruedas: N1 20 %, N2 60 %, N3 20 %]
    F2 --> F3[Caja fuerte 3<br/>5 ruedas: N2 50 %, N3 50 %]
    F2 -. más del 90 % sin pistas .-> EX[Examen de acceso<br/>5 ruedas N3]
    EX -- 4 de 5 --> D
    F3 --> R{¿Llaves flojas?}
    R -- sí --> RJ[Revisión del Jefe<br/>ensayo corto sin alarmas, nunca bloquea]
    RJ --> D
    R -- no --> D[Caja del distrito<br/>web: montaje / escritorio: código real]
    F3 -. opcional .-> BL[Caja blindada<br/>6 ruedas N2-N3]
    D --> W[Pestillo retirado, insignia y trofeo]
    W --> N[El trabajito de la noche<br/>repaso espaciado diario]
    N -.-> H
    H -. 2 fallos seguidos en una llave .-> RR[Refuerzo de Reme<br/>lámina, ejemplo resuelto y reto sin alarma]
    RR -.-> H
```

| Pieza | Duración | Alarmas | Fuente |
|---|---|---|---|
| El plan del Jefe | 5 a 8 minutos | No | UX P07 |
| Una caja normal (4 a 6 ruedas) | 6 a 12 minutos | Sí (3 pilotos) | Sistemas §2.4 |
| Un distrito completo | De 1 a 2 horas | Sí | Temario §3.1 |
| El trabajito de la noche | 8 a 12 minutos | No | Sistemas §4.8 |
| La historia completa | Unas 31 horas | Sí | Canon d.1 |

El orden de las cajas es fijo: cada una abre la siguiente. El contador visible incluye la caja del
distrito («Caja 2 de 4») y la caja blindada va aparte. La rueda fallada vuelve, dos ruedas después,
con **otra variante** del mismo concepto: nunca con la misma pregunta.

[Detalle: sistemas, «desbloqueo de distritos lineal con atajos»](plan/secciones/sistemas-de-juego.md#44-desbloqueo-de-distritos-lineal-con-atajos)

### 2.2.3 El plan del Jefe: la mini-lección

Cada distrito empieza con una mini-lección de 5 a 8 minutos que siempre tiene la misma estructura:
**situación del distrito**, **concepto con su metáfora**, **ejemplo mínimo de código** (con su lámina),
**la regla en una frase** y **qué vigilará el Escribano esta noche**.

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ El Puerto   El plan del Jefe                                 340 monedas  Cuaderno  Pausa │
│  ╭──────────╮  ╭─ bocadillo ──────────────────────────────────────────────────────────╮   │
│  │ retrato  │  │ El Jefe: «En el puerto, cada taquilla tiene una sola llave. Una. Ni  │   │
│  │ del Jefe │  │ copias ni duplicados de feria.»                                      │   │
│  ╰──────────╯  ╰──────────────────────────────────────────────────────────────────────╯   │
│        ╭─ ventanilla de código ─────────────╮ ╭─ lámina ──────────────────────────╮       │
│        │ 1  let botin = String::from("oro");│ │ mostrador         consigna        │       │
│        │ 2  let maleta = botin;             │ │ botin  ░░ movido  [08] o r o      │       │
│        ╰────────────────────────────────────╯ │ maleta ═llave═▶                   │       │
│                                               ╰───────────────────────────────────╯       │
│        Manivela [ Paso atrás ] [ Paso adelante ]   Línea 2 de 2                           │
│        La regla: una llave, un dueño. Mover (en Rust, move) es entregar la llave.         │
│  [ Anterior ]                       Página 3 de 7                        [ Siguiente ]    │
│                                                                          Saltar el plan   │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Micro-preguntas.** Cada 2 o 3 páginas, una pregunta con el dial y el botón «Probar
  combinación». No da botín ni enciende pilotos: si no encaja, Reme lo explica y la página
  siguiente no se bloquea.
- **Dos preguntas «sin chuleta» al final**, que ocultan el código de las páginas anteriores
  (práctica de recuperación).
- **Última página:** la regla, lo que vigilará el Escribano, el enlace al capítulo del Libro y la
  etapa de `examples/` donde se ve el concepto en un programa completo. En escritorio, con el botón
  «Abrir la etapa en el taller», que la compila a WASM igual que tu código y no necesita nada más.
  En la web, con la orden (`cargo run --example etapa07_struct_caja`), el botón «Copiar orden» y la
  nota «Necesitas Rust instalado; en Windows, también las Build Tools de Visual Studio», enlazada a
  la guía de instalación (`cargo run` compila para tu sistema y, sin esas herramientas, Windows no
  puede enlazar el programa). Botón principal: «Empezar la primera caja».
- **«Saltar el plan»** lleva a la primera caja y deja la línea «El plan está aquí cuando lo
  quieras leer» en la ficha del distrito.

[Detalle: UX, «P07 el plan del Jefe»](plan/secciones/ux-pantallas-y-componentes.md#p07-el-plan-del-jefe)

### 2.2.4 La rueda y el panel de resultado

![La cerradura con una rueda de «¿Compila?» en El Puerto, modo noche](plan/maquetas/capturas/reto-pregunta-noche.png)

*Maqueta de la cerradura (P08), modo noche. A la izquierda, el código; a la derecha, la lámina
detenida antes de la línea decisiva; abajo, las opciones agrupadas en los dos pasos de «¿Compila?»,
el dial y el contador de ruedas. Según el canon, el enlace de la cabecera «Guardar y volver al
plano» pasa a «Volver al plano».*

Una rueda siempre ofrece lo mismo: el código (como texto real, no como imagen), la pregunta, las
opciones o el campo de respuesta, **«Probar combinación»** (`Intro`), **«No lo sé todavía»**
(`N`), **«Pedir pista al Tuerto»** (`P`) y, desde la parada 1, el selector de seguridad (`S`). Lo
que se ve de la lámina mientras piensas depende de la dificultad: en Aprendiz, siempre, hasta la
línea anterior a la decisiva; en Oficial, en las ruedas N1 (en N2 y N3 la abren los rayos X); en
Maestro, nunca.

Tras probar, aparece **siempre** el panel de resultado, se acierte o no, con un orden fijo:

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ [octógono con ✕] Esta vez no                       Artículo E0382  No compila │
│                                                                              │
│ 1. La respuesta     No compila: `plano` se movió a `copia` en la línea 3.     │
│ 2. Por qué          Un String guarda sus letras en la consigna. Con           │
│                     `let copia = plano;` la llave pasa a `copia` y `plano`    │
│                     se queda con el gancho vacío.                             │
│ 3. Tu combinación   Elegiste «Compila e imprime el plano». Tiene sentido: con │
│    (solo si falló)  números pasaría eso. Pero un String no se fotocopia.      │
│ 4. [ Ver la lámina paso a paso ]   [ Leer la ficha del Escribano ]            │
│ 5. [ Siguiente rueda ]   Esta rueda volverá después de la rueda 4 con otro    │
│                          código.                                              │
└──────────────────────────────────────────────────────────────────────────────┘
```

- El veredicto usa **icono, palabra y color**, nunca solo color: círculo con ✓ y «Rueda
  alineada»; octógono con ✕ y «Esta vez no».
- El bloque 3 solo aparece tras un fallo y su texto depende de la opción elegida. Empieza
  reconociendo la lógica de quien la eligió («Tiene sentido: ...») y termina con la regla.
- «Ver la lámina paso a paso» (`L`) reproduce la lámina **con el código de esa misma rueda**. Es
  el botón principal tras un fallo; tras un acierto, lo es «Siguiente rueda».
- En escritorio hay además «Probarlo en el taller»; en la web, «Abrir en el Playground oficial»,
  que compila en la infraestructura del proyecto Rust y nunca en el servidor del juego.

![Panel de resultado tras un fallo de «¿Compila?», con la ficha del Escribano anotada, modo día](plan/maquetas/capturas/reto-fallo-completo-dia.png)

*Maqueta del resultado tras un fallo, modo día: el Escribano firma el veredicto, el bloque
«Elegiste...» explica por qué tentaba la opción, «Cómo arreglarlo» propone dos arreglos y debajo
va el mensaje real de `rustc` con las notas numeradas. Según el canon (K55), el botón «Volver a
intentarlo» pasa a «Siguiente rueda» con la línea «Esta rueda volverá después de la rueda 4 con
otro código».*

[Detalle: temario, «anatomía del panel de resultado»](plan/secciones/pedagogia-temario.md#13-anatomía-del-panel-de-resultado)

### 2.2.5 La ficha del Escribano y el parte de la inspectora

El Escribano no reescribe los errores: enseña el mensaje **real** de `rustc`, en inglés, y al lado
una lectura guiada. Las **10 primeras fichas** del juego salen con el mensaje original desplegado
y anotado; después, plegado, y el ajuste «Mensaje original de `rustc`» permite «Plegado»,
«Desplegado» o «Al lado de la traducción» **[canon K61]**. La tecla `O` lo abre.

```text
┌─ Ficha del Escribano ───────────────────────┬─ Cómo leerlo ─────────────────────────┐
│ error[E0384]: cannot assign twice to        │ 1. Qué pasó: «no se puede asignar dos │
│   immutable variable `intentos`             │    veces a una variable inmutable».   │
│  --> src/main.rs:3:5                        │ 2. Dónde: archivo, línea 3, col. 5.   │
│   |                                         │                                       │
│ 2 |     let intentos = 3;                   │ 3. Por qué: aquí nació `intentos` sin │
│   |         -------- first assignment ...   │    `mut`, así que es de solo lectura. │
│ 3 |     intentos = intentos - 1;            │ 4. El choque: aquí intentas cambiarla.│
│   |     ^^^^^^^^^^^^^^^^^^^^^^^ cannot ...  │                                       │
│ help: consider making this binding mutable  │ 5. Cómo arreglarlo: el `help:` propone│
│ 2 |     let mut intentos = 3;               │    añadir `mut` (los `+++`).          │
│   |         +++                             │                                       │
└─────────────────────────────────────────────┴───────────────────────────────────────┘
```

Lo que el juego entrena, de forma explícita, a lo largo de las paradas:

1. **La primera línea dice qué pasó.** Se traduce siempre.
2. **`-->` dice dónde**: archivo, línea y columna. Al pulsarla, el código salta a esa línea.
3. **`^^^` marca el problema; `---` marca lo relacionado** («aquí se movió», «aquí empezó el
   préstamo»).
4. **`help:` suele traer la solución, pero no siempre la mejor.** Las líneas con `+` dicen qué
   añadir; las que empiezan por `-` y `+`, qué quitar y qué poner.
5. **Arregla el primer error y vuelve a compilar.** Los errores llegan **en oleadas**: dentro de
   una misma función, si hay errores de nombres o de tipos, el Escribano no llega a revisar sus
   préstamos ni sus asignaciones. Por eso, al arreglarlos, pueden aparecer errores nuevos. En otras
   funciones sí puede enseñarlos a la vez [verificado: un programa con E0308 en una función y E0384
   en otra da los dos errores juntos]. La caja del distrito de la parada 1 lo enseña con un programa
   que lo tiene todo en `main`, con tres errores, y solo enseña dos a la vez.
6. **`rustc --explain E0384`** abre la explicación larga; cada ficha enlaza el índice oficial de
   errores (`https://doc.rust-lang.org/error_codes/E0384.html`).

Además existe la **nota al margen**: un aviso (*warning*) de `rustc` que no impide compilar, con un
triángulo y la palabra «Aviso». Varias ruedas lo usan a propósito para enseñar que un aviso no es
un error.

**Compilar frente a ejecutar.** La frase de la inspectora en la parada 0 lo resume: «El Escribano
te avisa antes de ejecutar. Yo llego después».

| | Ficha del Escribano | Parte de la inspectora |
|---|---|---|
| Cuándo | Al compilar: el programa todavía no existe | Al ejecutar: el programa empezó y se detuvo |
| Qué lo provoca | Un error de sintaxis, de tipos, de préstamos... | Un pánico: índice fuera de rango, `unwrap()` sobre un error, desbordamiento en modo depuración |
| Cómo se ve | Ficha con el artículo (`E0382`), líneas marcadas y «Cómo arreglarlo» | Cono de linterna sobre la línea, mensaje real del pánico y lámina del estado |
| Ejemplo | `error[E0382]: borrow of moved value` | `index out of bounds: the len is 3 but the index is 3` |
| ¿Enciende un piloto? | No por sí misma: en una rueda, lo que enciende un piloto es elegir una combinación equivocada; en el taller, un error de compilación no cuesta nada | Igual: el pánico se ve en el parte, el piloto depende solo de tu combinación |

[Detalle: temario, «la ficha del Escribano por dentro»](plan/secciones/pedagogia-temario.md#14-la-ficha-del-escribano-por-dentro)

### 2.2.6 Honestidad: responder compensa más que adivinar

Un juego de preguntas tienta a probar opciones al azar. Revientacajas lo hace poco rentable y,
sobre todo, ofrece una salida mejor: decir que no lo sabes.

Las reglas exactas están en el capítulo 3, que es donde viven las mecánicas: qué pasa con «No lo sé
todavía», con el «casi» y con el selector de seguridad
([3.3.5](#335-no-lo-sé-todavía-casi-y-la-seguridad)); las once medidas contra la adivinanza, el
botín esperado de cada estrategia y la detección de tanteo con «Primero, tu corazonada»
([3.3.6](#336-anti-adivinanza-que-probar-al-azar-no-compense)); y la pregunta del porqué
([3.3.7](#337-la-pregunta-del-porqué)). Desde la pedagogía importan tres ideas:

- **No saber tiene una salida honesta, y es la mejor también para la llave.** «No lo sé todavía»
  (`N`) abre la explicación completa sin encender piloto y deja el 60 % del botín de la rueda;
  adivinar entre 4 opciones deja, de media, el 55 %. Para la llave es **mejor que un fallo**: no la
  sube, la baja como mucho un escalón (solo desde la caja de Leitner 3) y la programa para mañana,
  mientras que un fallo la manda a la caja 1. Y en los retos de elegir de nivel N1 y N2, un acierto
  al primer intento solo cuenta como «limpio» si la seguridad dice «Lo sé» o «Creo que sí» y la
  pregunta del porqué, si sale, está bien; con el selector oculto, la pregunta del porqué sale
  siempre. Así, quien juega por el llavero tampoco gana adivinando (3.3.6) **[canon K86]**. El
  «casi» (primer paso bien y segundo mal en un reto de dos pasos) no enciende piloto y cuenta como
  fallo, porque lo que se evalúa es el porqué **[canon K34]**.
- **La seguridad no toca el botín**, para que no haya motivo para mentir. Fallar con «Lo sé» activa
  la hipercorrección: el juego lo destaca («Marcaste “Lo sé” y no era así. Apúntalo: esto se
  recuerda muy bien después.») y esa llave encabeza el próximo repaso.
- **Responder compensa cuando la probabilidad de acertar supera un tercio.** Con 4 opciones el azar
  da un cuarto; saber un poco ya gana. La variante que vuelve es otra y con las opciones barajadas,
  «¿Compila?» siempre va en dos pasos, las pistas **nunca eliminan opciones** **[canon K31]** y pulir
  una llave por suerte exigiría cuatro aciertos limpios espaciados ((1/4)⁴ ≈ 0,4 %).

[Detalle: sistemas, «anti adivinanza que probar al azar no compense ni enseñe menos»](plan/secciones/sistemas-de-juego.md#37-anti-adivinanza-que-probar-al-azar-no-compense-ni-enseñe-menos)

### 2.2.7 Cómo habla el juego

| Situación | Evitar | Usar |
|---|---|---|
| Fallo | «Incorrecto.», «¡Error!», «¡Fallaste!» | «Esta vez no. Mira por qué:» |
| Fallo repetido | «Sigues fallando.» | «Todavía no. Vamos a verlo en la lámina.» |
| Acierto con pistas | «Correcto (con ayuda).», «La próxima vez, prueba sin pistas.» | «Rueda alineada. Los rayos X te ayudaron a verlo.» (Nunca se juzga haber pedido ayuda) |
| Coste de una pista | «Pista (−25 %)» | «El Tuerto se queda 10 de las 40 monedas de esta rueda (la cuarta parte).» |
| Botón de responder | «Enviar», «Comprobar respuesta» | «Probar combinación» |
| «No lo sé todavía» | «Te has rendido.» | «Mejor decirlo que adivinar. Vamos a mirarlo juntos.» |
| «Casi» | «Mal.» | «Casi. Has visto que no compila, pero el motivo es otro: ...» |
| Llave vencida | «Has olvidado esto.», «con polvo» | «Esta llave tiene óxido: hace 9 días que no la repasas.» |
| Fallo con «Lo sé» | «Te equivocaste.» | «Marcaste “Lo sé” y no era así. Apúntalo: esto se recuerda muy bien después.» |
| Respuesta escrita desconocida (web) | «Entrada inválida.» | «No tengo esa respuesta en mis planos. Estas son las que sí abren la caja.» |

Reglas: voz activa, frases cortas, tú (el Escribano es el único que habla de usted), ninguna jerga
sin explicar y una glosa en el primer uso de cada término («`mut`, de *mutable*: que puede
cambiar»). Palabras prohibidas en cualquier texto: «simplemente», «es fácil», «obviamente»,
«trivial».

[Detalle: temario, «copy en español cómo habla el juego»](plan/secciones/pedagogia-temario.md#15-copy-en-español-cómo-habla-el-juego)

### 2.2.8 Reglas de carga cognitiva para quien escribe retos

| Paradas (capítulos del temario) | Líneas máximas por reto | Conceptos nuevos por reto | Notas |
|---|---|---|---|
| 0 a 2 (caps. 0 a 2) | 8 | 1 | Solo `main`, sin funciones auxiliares |
| 3 a 6 (caps. 3 a 7) | 15 | 1 | Como mucho una función además de `main` |
| 7 a 11 (caps. 8 a 12) | 25 (30 en los retos de elegir firmas de métodos, que necesitan el `struct`, el `impl` y un `main` que lo use, como R08.4) | 1 | Se permiten `struct` o `enum` de apoyo ya vistos |
| 12 a 15 (caps. 13 a 16) | 35 | 1 (más repaso) | Se mezclan conceptos de paradas anteriores |
| Cajas del distrito | 60 | 0 (síntesis) | Integran lo de la parada |

- **Identificadores sin tildes ni eñes** (`botin`, `anadir`), como en el ecosistema y en
  `examples/`. Los **textos** sí llevan tildes y eñes, y se usan a propósito para enseñar UTF-8.
- **Un solo foco por reto.** Si un reto de préstamos necesita un `struct`, ese `struct` es mínimo
  y ya conocido.
- **Nada de trampas tipográficas.** Los distractores son errores de concepto plausibles, no erratas
  escondidas.
- **El código sigue `rustfmt`** salvo que el reto trate del formato (y entonces lo declara).
- **Se lee sin desplazarse** en 1366 × 768 con la letra por defecto. El validador admite
  60 columnas sin aviso, avisa de 61 a 72 y da error desde 73.
- **Lo que ves es lo que compila.** El código visible es siempre el programa completo que verifica
  la CI: sin líneas ocultas (motor D3). Si un reto necesita más líneas que su máximo, se recorta el
  programa, no se esconde nada.
- **Pánicos por desbordamiento, con valores que el Escribano no conoce.** Si el reto quiere un
  pánico por desbordamiento (o su vuelta en `--release`), el valor tiene que venir de un parámetro
  de función, de la entrada o de una variable `mut` con asignación compuesta (`cerrojos += 10`).
  Con valores que el compilador puede calcular (`let total = cerrojos + 10;` con `cerrojos`
  inmutable), `rustc` no compila: lo rechaza el aviso que deniega por defecto `arithmetic_overflow`
  [verificado con `rustc` 1.100, también con `-O`]. Lo mismo con los índices: `unconditional_panic`
  rechaza `codigo[i]` si `i` sale de una cuenta con números fijos. La CI lo vigila: un reto que
  declara pánico y no compila se rechaza.

[Detalle: temario, «reglas de carga cognitiva para quien escribe retos»](plan/secciones/pedagogia-temario.md#16-reglas-de-carga-cognitiva-para-quien-escribe-retos)

### 2.2.9 Accesibilidad pedagógica

- **Sin temporizadores por defecto.** El único modo con tiempo, la ronda del sereno, está apagado
  por defecto y solo usa llaves pulidas.
- **Las láminas tienen equivalentes**: narración paso a paso anunciada al lector de pantalla y una
  vista de tabla (`T`). Con el movimiento reducido, cada paso es un fotograma fijo y el halo de lo
  que cambió se mantiene en los tres niveles de movimiento **[canon K60]**.
- **El color nunca va solo:** pase de visita (`&`) con un ojo y contorno discontinuo; pase de obra
  (`&mut`) con llave inglesa y contorno doble; valor movido con gancho vacío y sello «Movido»;
  pánico con el cono de linterna.
- **Teclado completo:** `1` a `6` eligen opción, `Intro` prueba, `N` «No lo sé todavía», `P` pide
  pista, `S` cambia la seguridad, `L` abre la lámina y `O` el mensaje original. Los atajos de una
  tecla se pueden apagar o reasignar.
- **Escribir sin teclado de programador:** «Huecos con fichas en vez de escribir» y la barra de
  teclas de Rust (`{ } ; & ' ->`) aparecen solas en pantallas táctiles.
- **Lectura fácil** (inspirada en UNE 153101:2018 EX), fuente Atkinson Hyperlegible Next, texto
  hasta el 200 % y código con `0/O` y `l/1/I` bien distintos.

[Detalle: temario, «accesibilidad pedagógica»](plan/secciones/pedagogia-temario.md#17-accesibilidad-pedagógica)

---

## 2.3 Las explicaciones visuales: láminas y minijuegos

Las láminas son la mitad del juego. Una **lámina** es un tema visual (la consigna del puerto, las
cintas de tiempo...); un **guion** es su uso con un programa concreto, descrito paso a paso en un
archivo TOML. Hay **20 láminas y 69 guiones** **[canon K28]**. Se ven junto al código y avanzan
línea a línea con la **manivela**: «Al principio», «Paso atrás», «Paso adelante» y «Hasta el
final» (o `←`, `→`, `Inicio` y `Fin`). Llevan tres sellos posibles: **Conforme** (compila),
**Movido** (un valor cambió de dueño) y **Simplificado** (la metáfora deja algo fuera y lo dice).

![Lámina del Puerto: entregar la llave al mover un String, paso 5 de 7, modo noche](plan/maquetas/capturas/lamina-paso4-noche.png)

*Maqueta de la lámina a pantalla completa (P12), modo noche. La línea 3 cierra la función
`guardar`: su bandeja se retira y la taquilla 08 de la consigna se vacía; en la bandeja de `main`,
`botin` queda con el gancho vacío y el sello «Movido». Según el canon (K55), el botón «Girar la
manivela» pasa a «Paso adelante» (la frase «Girar la manivela» queda solo para la apertura de una
caja).*

**Reglas de veracidad** (dirección creativa §6.1). La metáfora nunca va sola: cada objeto lleva su
nombre real al lado («la llave (en Rust: el dueño)»). Lo que se dibuja, ocurre. Compilar y ejecutar
no se mezclan: lo que rechaza el Escribano lleva su ficha y lo que para la inspectora, su linterna.
Mover no copia ni borra los datos de la consigna. La liberación ocurre en un punto exacto, la `}`
del ámbito del dueño (no hay barrendero que pase de vez en cuando). Un préstamo dura hasta su
último uso. Los tamaños son reales (`u8` 1 byte, `i32` 4, un `String` en la pila son 24 bytes en
un sistema de 64 bits). Los números de taquilla son de ejemplo y se avisa.

**Triple coherencia.** Lo que declara cada guion, lo que calcula el **comprobador de préstamos de
juguete** del motor (una versión mínima del de `rustc`, escrita para las láminas) y lo que dice
`rustc` tienen que coincidir, incluidas las líneas relacionadas de cada mensaje. Si no coinciden, la
CI no deja publicar el guion (motor D9).

**Vocabulario visual.** Siempre los mismos objetos para los mismos conceptos:

| Rust | Objeto en la lámina | Forma o icono, además del color | Lo que la metáfora no dice |
|---|---|---|---|
| Pila (*stack*) | El mostrador con bandejas, una por llamada | Bandejas apiladas | No es «para cosas pequeñas»: es para lo de tamaño conocido al compilar |
| Montículo (*heap*) | La consigna del puerto, con taquillas numeradas | Taquillas | Los números son de ejemplo |
| Variable, `mut` | Casillero con etiqueta; lacrado o con tapa de bisagra | Lacre o tapa abierta | |
| *Shadowing* | Casillero nuevo con la misma etiqueta delante del viejo | El viejo, oscurecido | |
| Dueño | La llave patentada, con chapa de tres datos | Contorno sólido | |
| Mover | Entregar la llave | Gancho vacío y sello «Movido» | No se copian ni se borran los datos |
| `Copy` / `clone()` | Fotocopia / encargar una taquilla gemela | Dos hojas / dos taquillas y un relojito «esto cuesta» | `Copy` no depende del tamaño ni de estar en el mostrador: un formulario propio solo con números no se fotocopia salvo que lo pidas con `#[derive(Clone, Copy)]`. `clone()` no duplica la llave: crea otra taquilla con su propia llave |
| `&` / `&mut` | Pase de visita / pase de obra | Ojo y discontinuo / llave inglesa y contorno doble | Mientras haya pases en uso, ni el dueño puede cambiar el valor |
| *Drop* | Vaciar la taquilla en la `}` que cierra el bloque del dueño (si es la `}` de la función, a la vez que se retira su bandeja) | Contorno punteado | Una variable movida no vacía nada; un bloque interior no retira ninguna bandeja |
| *Lifetime*, `'a` | Cintas de tiempo junto al margen; hilo de latón que las ata | Cintas y trama donde sobresalen | `'a` no alarga la vida de nada |
| *Slice*, `&str` | Ventanilla que enmarca un tramo; rótulo pintado en la pared | Borde derecho punteado (no incluido) | |
| `struct`, métodos | Formulario y ficha; consultar, corregir o entregar | Pase, pase de obra o llave | |
| `enum`, `match` | Selector rotativo; rampas clasificadoras; cajón de restos (`_`) | Rampa punteada si falta | |
| `Option`, `Result`, `?` | Apartado de correos; telegrama; tubo neumático al remitente | Sobre; telegrama con franja | |
| *Trait*, genéricos | Insignia de gremio; oferta de trabajo «solo con la insignia X» | Insignia | |
| Iteradores, *closures* | Cinta transportadora con estaciones; navaja con bolsillo | Cinta quieta si nadie recoge | |
| Pánico | La inspectora con su linterna | Cono de linterna | No lo detecta el Escribano. No es la «alarma general» de la cerradura, que es el tercer piloto **[canon K85]** |

**Las 20 láminas.** Cada una se reutiliza en las paradas siguientes cuando hace falta.

| Lámina | Qué muestra | Parada | Error o pánico que enseña |
|---|---|---|---|
| L00 | La máquina del Escribano: código, revisión, ejecución | 0 | Errores de sintaxis del prólogo |
| L01 | El casillero: `let`, lacre, `mut`, *shadowing*, constantes | 1 | E0384 |
| L02 | El molde: tipos y tamaños reales, tuplas, arrays, desbordamiento | 2 | Pánico de desbordamiento |
| L03 | El taller y las bandejas: llamadas, parámetros, retorno | 3 | E0308 del `;` final, E0061 |
| L04 | Agujas y vías: `if`, `loop`, `while`, `for`, `break` con valor | 4 | E0308 de ramas, E0317 |
| L05 | Mostrador y consigna: pila, montículo y un `String` | 5 | Ninguno (base) |
| L06 | Mover, copiar y clonar | 5 | Ninguno (base) |
| L07 | Usar después de mover | 5 | E0382 |
| L08 | Pases de visita y de obra; el estante que se muda | 6 (sala A) | E0499, E0502, E0506 |
| L09 | La ventanilla: *slices*, `&str` como rótulo y como recorte | 6 (sala B) | E0502, pánico al cortar la `ñ` |
| L10 | Cintas de tiempo y referencia colgante | 6 (básica) y 13 (ampliada) | E0597, E0106 |
| L11 | Formulario y ficha: `&self`, `&mut self`, `self` | 7 | E0594, E0382 por método |
| L12 | Selector rotativo y rampas: `enum`, `Option`, `match` | 8 | E0004 |
| L13 | El organigrama: módulos, `pub`, `use` | 9 | E0603, E0616 |
| L14 | Estante extensible, cinta de teletipo y guardarropa | 10 | E0502, pánico UTF-8, E0382 tras `insert` |
| L15 | Apartado, telegrama y el tubo de `?` | 11 | E0277 de `?`, pánico de `unwrap()` |
| L16 | Insignias de gremio y molde ajustable | 12 | E0369, E0046, E0277 |
| L17 | Hilos de latón: anotaciones `'a` | 13 | E0106, E0597, E0515 |
| L18 | La maqueta: ensayos verdes y rojos | 14 | Fallos de `assert_eq!` |
| L19 | Cinta transportadora y navaja con bolsillo | 15 | Aviso de pereza, E0283, E0596 |

**Los 4 minijuegos**, todos jugables con teclado y con su texto equivalente:

| Minijuego | Concepto | Mecánica | Parada |
|---|---|---|---|
| M1 Carga del furgón | Pila y montículo | Clasificar datos por tamaño conocido o variable | 5 |
| M2 El reparto de llaves | `&` y `&mut` | Repartir pases en una línea de tiempo: E0499 o E0502 en el punto exacto del solape | 6 |
| M3 Las puertas del `match` | Exhaustividad | Si falta una variante, E0004 | 8 |
| M4 El turno de guardia | Tiempos de vida | Un préstamo que sobrevive a su dueño da E0597 | 13 |

![La misma lámina con el movimiento reducido, paso 6 de 7, modo día](plan/maquetas/capturas/lamina-reducido-dia.png)

*Con el movimiento reducido, cada paso es un fotograma fijo. En el paso 6 (línea 8), la lámina avisa
de lo que pasaría si se usara `botin`: «el Escribano no compila (E0382)».*

[Detalle: dirección creativa, «explicaciones visuales didácticas»](plan/secciones/direccion-creativa.md#6-explicaciones-visuales-didácticas) y
[motor de visualizaciones](plan/secciones/motor-de-retos-y-contenido.md#4-motor-de-visualizaciones)

---

## 2.4 Catálogo de los tipos de reto

### 2.4.1 Resumen

Hay **14 tipos de reto**: doce funcionan en la web y en escritorio; los dos últimos compilan tu
código de verdad en escritorio. T13 tiene además una forma web, **«escribir con red»**, en las
paradas 0 a 4: así nadie termina el juego sin haber escrito nunca un programa entero **[canon K81]**.
Además, el **montaje** encadena varios retos para la caja del distrito en la web.

| Tipo | Id en el TOML | Nivel típico | Web | Escritorio | Cómo se valida en la web | En escritorio |
|---|---|---|---|---|---|---|
| T01 Opción múltiple | `opcion_multiple` | N1 | Sí | Sí | Clave precalculada | Igual |
| T02 Predecir la salida | `predecir_salida` | N1-N2 | Sí | Sí | Comparación línea a línea con la salida real guardada por la CI | Igual, o ejecutar |
| T03 ¿Compila? | `compila` | N2 | Sí | Sí | Clave: sí o no, motivo o salida y, en N3, línea | Igual |
| T04 Rellenar el hueco | `hueco` | N2 | Sí | Sí | Lista de respuestas aceptadas, cada una compilada en la CI | Compilar con el hueco relleno |
| T05 Ordenar líneas | `ordenar` | N2-N3 | Sí | Sí | Órdenes aceptados, todos compilados en la CI | Compilar el orden elegido |
| T06 Arreglar el error | `arreglar` | N3 | Sí (zonas editables o elegir arreglo) | Sí | Arreglos aceptados compilados en la CI | Compilar y pasar pruebas |
| T07 Elegir el tipo (o la firma) | `elegir_tipo` | N2 | Sí | Sí | Tipos válidos por fila, con el más adecuado marcado | Igual |
| T08 Encontrar el *bug* | `encontrar_bug` | N3 | Sí | Sí | Línea culpable y arreglo aceptado | Igual y pruebas |
| T09 Completar el `match` | `completar_match` | N2-N3 | Sí | Sí | Tabla de resultados de toda la paleta, compilada | Compilar |
| T10 Traza | `traza` | N2 | Sí | Sí | Por casilla, sacada del guion | Igual |
| T11 Leer la ficha del Escribano | `leer_ficha` **[canon K19]** | N2 | Sí | Sí | Clave por pregunta, sacada del mensaje real | Igual |
| T12 Señalar en el código | `senalar` | N1-N2 | Sí | Sí | Conjunto de líneas, sacado del guion | Igual |
| T13 Escribir código real | `escribir` | N3 y cajas del distrito | «Con red», en las paradas 0 a 4 | Sí | Cuerpo de `main` de hasta 8 líneas, comparado por fichas del *lexer* con un conjunto de programas aceptados que compiló la CI | Compilar y pruebas ocultas |
| T14 Encargo del taller | `encargo` | N3 | No | Sí | No aplica | Compilar o ejecutar una etapa de `examples/` |
| Montaje | `montaje` | Síntesis | Sí | Sí | Los retos que encadena | Igual |

**Por qué la web no compila nada.** El servidor no ejecuta ni compila código del jugador: es una
decisión de seguridad de la arquitectura. Todas las respuestas de T01 a T12 se calculan **antes**
de publicar, con `rustc`, y el núcleo de la web solo las busca en una tabla; lo mismo vale para los
programas aceptados de «escribir con red». Así cada veredicto es el de `rustc` aunque la web no
tenga compilador. Quien quiera experimentar en la web tiene «Abrir en
el Playground oficial».

### 2.4.2 Lo común a todos: pistas, silenciador y refuerzo

**La escalera del Tuerto.** Tres pistas escritas a mano para cada reto, **siempre en orden** (no se
salta a la chuleta). Ninguna da la solución ni elimina opciones **[canon K31 y K32]**: quien quiere
ver la solución usa «No lo sé todavía».

| Pista | Botón | Qué da | Coste en Oficial (sale del botín de la rueda) | Efecto en la llave |
|---|---|---|---|---|
| 1. Estetoscopio | «Usar el estetoscopio» | El concepto en juego y una pregunta guía, con enlace a la página del plan del Jefe | El Tuerto se queda la cuarta parte | El acierto cuenta, pero no sube |
| 2. Rayos X | «Mirar con rayos X» | Resalta las líneas decisivas y abre la lámina parada justo antes de la línea conflictiva | La mitad | El acierto baja un escalón (mínimo 1) |
| 3. Chuleta | «Ver la chuleta» | Un ejemplo **parecido, no igual**, resuelto y comentado (en retos de escribir, pseudocódigo en español) | Tres cuartas partes | Igual que rayos X |

En Aprendiz el estetoscopio es gratis y los rayos X y la chuleta dejan el 75 % y el 50 %; en
Maestro dejan el 60 %, 35 % y 15 %. Nunca se paga con el monedero, así que nadie se queda sin pista
por falta de dinero **[canon K08]**. Tras 3 minutos sin responder, el estetoscopio es gratis una vez
por rueda. El juego **ofrece** la primera pista (tras 2 fallos o 3 minutos en Oficial) pero nunca la
abre sin pedirla. El oficio no cambia: una rueda alineada da lo mismo con o sin pistas.

**Qué da cada pista según el tipo de reto** (de T01 a T14): la tabla completa está en el capítulo 3,
apartado [3.4.2](#342-qué-da-cada-pista-según-el-tipo-de-reto). Quien escribe un reto redacta sus
tres pistas siguiendo esa tabla.

**El silenciador.** Consumible del mercado (30 monedas, como mucho 3 en el bolsillo; no se ofrece
en Aprendiz). Se pone **antes** de probar: si esa combinación falla, no se enciende piloto. La rueda
vuelve igual con otra variante, el botín de la rueda baja igual y, para la llave, es un fallo
normal: solo protege la prima de la caja y la bolsa. No es un segundo intento con la misma pregunta
**[canon K30]**. **Se gasta al probar la combinación, acierte o falle**; con «No lo sé todavía» no se
gasta y sigue puesto; un «casi» sí lo gasta. Solo se ofrece en las ruedas que pueden encender
piloto (retos cerrados T01 a T12 en cajas con alarmas) [usuario FP13].

**El refuerzo de Reme.** Gratis, tras 2 fallos seguidos en la misma llave, donde «No lo sé todavía»
cuenta como un fallo [usuario rev. 1.4, K131] (en Aprendiz, tras 1; en Maestro se ofrece y no se
lanza solo): la lámina con el código del reto, un ejemplo resuelto y un
reto de completar sin alarma. «Reme se sienta a tu lado: "A mí también me costó. Vamos a verlo en
la lámina".» **[canon K07]**

**La explicación completa sale siempre** al final, se usen pistas o no.

[Detalle: sistemas, «las pistas del estetoscopio»](plan/secciones/sistemas-de-juego.md#39-las-pistas-del-estetoscopio)

### 2.4.3 Fichas de cada tipo

Cada ficha dice cómo se presenta, cómo se valida y qué feedback da. Al final, la rueda de este
capítulo que sirve de ejemplo completo.

#### T01 Opción múltiple

- **Presentación:** pregunta y **4 opciones** (con 3, la pregunta del porqué es obligatoria),
  barajadas cada vez; puede llevar código. Teclas `1` a `4`. Variante «varias correctas» con
  casillas, que solo cuenta si se marcan todas y ninguna más.
- **Validación:** clave única.
- **Feedback:** al acertar, una frase con el porqué; al fallar, la explicación y el texto propio del
  distractor elegido.
- **Distractores:** cada uno es **una concepción errónea documentada**, con longitudes parecidas.
  Prohibidas las opciones absurdas y «todas las anteriores».
- **Ejemplo:** R02.8 «`as` no redondea» (parada 2, §2.7.2).

#### T02 Predecir la salida

- **Presentación:** programa completo y un recuadro con aspecto de terminal. En N1 se eligen entre 3
  o 4 salidas candidatas; en N2 se escribe.
- **Validación:** línea a línea contra la salida real verificada en la CI. Se ignoran los espacios
  al final de línea y las líneas vacías finales; mayúsculas, tildes y puntuación cuentan. Si el
  programa entra en pánico, la respuesta es «Se detiene con un error al ejecutar» y, en N2, hay que
  elegir además el mensaje. Variante «Predecir qué pasa»: no compila, compila y entra en pánico, o
  funciona.
- **Feedback:** al fallar, la salida real y la tuya **una al lado de la otra**, con las diferencias
  resaltadas, y la ejecución paso a paso en la lámina.
- **Ejemplos:** R00.1 (parada 0), R02.6 (parada 2), R12.2 (parada 11) y R16.5 (parada 15).

#### T03 ¿Compila?

- **Presentación:** programa completo y dos pasos. Paso 1: «Compila» o «No compila». Paso 2: si no
  compila, el motivo entre 3 o 4 explicaciones en lenguaje llano (cada una corresponde a un error
  real) y, en N3, la línea donde el Escribano pondrá `^^^`; si compila, qué imprime o si entra en
  pánico.
- **Validación:** clave. Los dos pasos bien: acierto. El primero bien y el segundo mal: **«casi»**,
  sin piloto, al 60 % y fallo para la llave **[canon K34]**.
- **Feedback:** siempre la ficha real de `rustc` (o «Compila sin errores» con la salida) y la lámina.
- **Por qué importa:** es el corazón del juego. Entrena a «ser el compilador», la habilidad que más
  acelera aprender Rust. Se presenta a menudo en **pares de contraste**: dos programas casi iguales,
  uno compila y otro no.
- **Ejemplos:** R01.2, R05.1, R06.4, R10.2, R11.5, R13.1 y R14.4.

#### T04 Rellenar el hueco

- **Presentación:** programa con 1 a 3 huecos. En N1 se rellenan arrastrando **fichas** de una
  paleta (con 1 o 2 fichas trampa); en N2 se escriben.
- **Validación web:** se normalizan los espacios (nunca se quitan `;` ni símbolos) y se compara por
  fichas, con el analizador léxico real de `rustc`, contra la lista de respuestas aceptadas (todas
  compiladas en la CI). Hay además una lista de **respuestas incorrectas conocidas** con su propio
  feedback. Una respuesta que no está en ninguna lista es un **intento neutro** (§2.4.5).
- **Validación escritorio:** se compila de verdad con el hueco relleno.
- **Ejemplo:** R03.4 «El triple» (parada 3).

#### T05 Ordenar líneas (*parsons*)

- **Presentación:** líneas desordenadas para arrastrar, con 1 o 2 **líneas trampa**. La sangría se
  coloca sola.
- **Validación:** el orden elegido se compara con el conjunto de órdenes aceptados; la CI genera las
  permutaciones válidas de las líneas independientes y compila cada una.
- **Feedback:** las líneas bien colocadas llevan ✓; cada trampa usada se explica una a una.
- **Variante de préstamos (parada 6):** al reordenar, las cintas de tiempo se actualizan en vivo.
- **Ejemplo:** R04.6 «La cuenta atrás» (parada 4).

#### T06 Arreglar el error

- **Presentación:** programa que no compila y su ficha real. En la web, el código solo es editable en
  **zonas marcadas** (para que la validación sea fiable); en N2 se elige entre 3 o 4 arreglos.
- **Validación:** web, contra los arreglos aceptados más las reglas del reto («sin `.clone()`»);
  escritorio, compilando y pasando las pruebas ocultas, para que «compila» no baste si el arreglo
  cambia el comportamiento.
- **Feedback al acertar:** **otros arreglos válidos** y cuándo conviene cada uno (para E0382:
  clonar, devolver la propiedad o prestar).
- **Ejemplo:** R07.5 «Gritar órdenes» (parada 6, sala B).

#### T07 Elegir el tipo (o la firma)

- **Presentación:** tabla de datos del juego («saldo que puede ser negativo», «inicial del apodo») y
  un desplegable de tipos por fila. En paradas avanzadas, elegir la firma: `&self`, `&mut self` o
  `self`; `T`, `&T` o `&mut T`; `String` o `&str`.
- **Validación:** tipos válidos por fila con uno marcado como el más adecuado. Uno válido pero no el
  mejor cuenta como acierto con nota («`u64` vale, pero `u8` basta para una edad»).
- **Ejemplo:** R08.4 «¿Lupa, bolígrafo o me lo llevo?» (parada 7).

#### T08 Encontrar el *bug*

- **Presentación:** programa que **compila** pero hace algo mal, con lo esperado y, a menudo, la
  salida de una prueba fallida. Se toca la línea culpable y se elige o escribe el arreglo.
- **Validación:** conjunto de líneas correctas y arreglo aceptado. Las líneas tentadoras traen su
  feedback.
- **Feedback:** traza paso a paso del caso que falla, con el punto donde lo esperado se separa de lo
  real.
- **Ejemplo:** R15.4 «El vigilante que se ve a sí mismo» (parada 14).

#### T09 Completar el `match`

- **Presentación:** un `match` con patrones o cuerpos en blanco sobre un *enum* del juego; en N1, con
  paleta de patrones.
- **Validación:** la CI compila **todas** las combinaciones de la paleta y guarda qué pasa con cada
  una (compila y da la salida, o el error real: E0004, E0308...). Se aceptan las que dan la salida
  pedida; `_` en el último brazo se acepta con nota.
- **Feedback:** la lámina de las rampas con los patrones elegidos.
- **Ejemplo:** R09.4 «El estetoscopio» (parada 8).

#### T10 Traza

- **Presentación:** tabla con una fila por línea y una columna por variable (o por estado de
  propiedad: dueño, movido, pase de visita, pase de obra, liberado). Se rellena casilla a casilla.
- **Validación:** por casilla, sacada del guion de la lámina; cuenta como acierto con el 90 % de
  casillas correctas o más.
- **Feedback:** la lámina avanza **en paralelo** a la tabla, línea a línea.
- **Ejemplo breve** (R01.6, parada 1): rellenar `dinero` y `precio` tras cada línea de este programa,
  que imprime `60 45`:

```rust
fn main() {
    let mut dinero = 60;
    let precio = 40;
    dinero = dinero - precio;
    let dinero = dinero * 3;
    let precio = precio + 5;
    println!("{dinero} {precio}");
}
```

| Tras la línea | `dinero` | `precio` |
|---|---|---|
| 2 | 60 | — |
| 3 | 60 | 40 |
| 4 | 20 | 40 |
| 5 | 60 (casillero nuevo) | 40 |
| 6 | 60 | 45 (casillero nuevo) |

Errores típicos: 120 en la línea 5 (multiplicar 40 en vez de 20) o 40 tras la línea 6 (no ver que
el *shadowing* crea un casillero nuevo).

#### T11 Leer la ficha del Escribano

- **Presentación:** un mensaje real de `rustc`, con o sin el código, y 2 o 3 preguntas: «¿En qué
  línea está el problema?», «¿Qué significa la primera línea?», «¿Qué propone el `help:`?», «¿Qué
  anotación marca dónde se movió el valor?».
- **Validación:** clave por pregunta, sacada del mensaje real guardado; las opciones incorrectas se
  generan con otras líneas y otros `help:` del mismo mensaje.
- **Objetivo:** que leer errores en inglés deje de dar miedo. Se usa sobre todo en las paradas 0 a 6.
- **Ejemplo:** R00.3 «El punto y coma» (parada 0).

#### T12 Señalar en el código

- **Presentación:** «Toca la línea donde se mueve el valor», «¿Dónde se libera la memoria de `b`?»,
  «¿Dónde termina el préstamo de `vistazo`?».
- **Validación:** el conjunto exacto de líneas, sacado del evento del guion (dónde se mueve, se
  presta o se libera).
- **Feedback:** la lámina salta exactamente a esa línea.
- **Ejemplo breve** (R05.5, parada 5): en este programa, que imprime `lingote perla` y `lingote`,
  `b` se libera en la línea 6 (la `}` del bloque) y `a` en la línea 8. El distractor «`b` en la
  línea 5, su último uso» mezcla el fin de un **préstamo** (último uso) con el fin de la
  **propiedad** (fin del ámbito).

```rust
fn main() {
    let a = String::from("lingote");
    {
        let b = String::from("perla");
        println!("{a} {b}");
    }
    println!("{a}");
}
```

#### T13 Escribir código real (en escritorio; «con red» también en la web)

**Escribir con red (paradas 0 a 4, web y escritorio)** **[canon K81]**. Reconocer código no es lo
mismo que producirlo, así que desde el prólogo hay ruedas en las que se escribe entero el cuerpo de
`main` (hasta 8 líneas) a partir de un enunciado: «Escribe un programa que guarde 3 intentos en una
variable que pueda cambiar, gaste uno con `-=` y diga cuántos quedan». Se teclea en un editor
ligero, sin fichas que arrastrar. **Validación:** el núcleo corta tu código en fichas con el
*lexer* (palabras, signos y literales, sin espacios ni comentarios) y las compara con un conjunto de
programas aceptados que la CI compiló y ejecutó; los nombres de variable que pide el enunciado son
obligatorios y los demás se comparan por su papel. Si tu programa no está en el conjunto, es un
**intento neutro** (como en 2.4.5): ves los programas aceptados y el botón «Abrir en el Playground
oficial» para probar el tuyo. En escritorio con el taller preparado, se compila de verdad. Cuenta
para la llave como cualquier T13.

- **Presentación:** enunciado, firma o esqueleto y casos de ejemplo **visibles**; las pruebas que
  validan son **ocultas** y más numerosas. Se edita en el editor del juego o en el de tu
  ordenador («Abrir en mi editor»).
- **Validación:** el taller compila con el `rustc` del jugador directo a `wasm32-wasip1` y ejecuta
  cada prueba oculta en un *sandbox* con wasmtime (20 s de compilación, 64 MB de memoria por prueba,
  sin red; límites comprobados en un Windows limpio [medido en S2]) **[canon K42]**. Primero se ven los
  errores con la ficha del Escribano; después, los ensayos de la parada 14 con nombres en español.
  Cada reto trae **impostores**: soluciones erróneas que alguna prueba oculta tiene que cazar.
- **Feedback al acertar:** «Cómo lo hizo el Jefe»: su solución junto a la tuya, con alternativas.
- **Lo que no cuenta:** los errores de compilación y las pruebas que fallan **no** encienden
  pilotos. El número de compilaciones hasta el éxito solo se usa para adaptar la dificultad.
- **Ejemplos:** las cajas del distrito de escritorio de cada parada.

#### T14 Encargo del taller (solo escritorio)

- **Presentación:** encargos basados en los RETOS escritos en los comentarios de cada etapa de
  `examples/`: «Cambia el apodo», «Rompe la cerradura a propósito y consigue el error E0384».
- **Validación:** según el encargo: compila y la salida contiene un texto; **no** compila y aparece
  un código concreto («sabotaje controlado»); pasan las pruebas de la etapa. Lo que no se puede
  comprobar solo se marca a mano («Lo he hecho») y no cuenta para el llavero.
- **Ejemplo** (R01.52): en la etapa 01, quitar el `mut` de `let mut dinero` y compilar hasta que el
  Escribano dé el artículo E0384 (verificado en el temario: produce 3 errores E0384).
- **Etapas con `rand`** (05 a 14): se compilan sin red con el módulo `azar` de la plantilla (6.10.5)
  [usuario U12] [verificado en S10].

### 2.4.4 El montaje web de la caja del distrito

En escritorio con el taller preparado, las cajas del distrito desde `J03` son retos T13 de código
real; `J00` a `J02` son siempre de montaje, también en escritorio, para que nadie tenga que instalar
Rust en el prólogo, y sin el taller preparado cualquier caja se juega con el montaje **[canon K98]**.
El **montaje** encadena entre **3 y 6 retos normales** (ordenar, rellenar, predecir la salida, rellenar la
tabla de traza, arreglar, completar el `match`) sobre **el mismo programa**: la solución de la caja de escritorio más un `main` de
demostración. La CI comprueba que cada paso, con su respuesta puesta, es exactamente ese programa.
El montaje abre la caja y retira el pestillo igual que en escritorio; la insignia «Código real» queda
para quien la escribe en escritorio. En las paradas 0 a 4 (`J00` a `J04`), el **último paso** pide
**teclear sin fichas** las líneas clave del programa (por ejemplo, `fn main() {` y el `println!` del
cartel en `J00`, o el `let mut` y el `+=` en `J01`), con la misma validación que «escribir con
red». Desde la parada 5, el último paso invita a escribirlo de verdad en la versión de escritorio. En total hay unos 70 pasos de montaje (3 a 6 por caja).

[Detalle: motor, «la caja del distrito y su montaje web»](plan/secciones/motor-de-retos-y-contenido.md#114-la-caja-del-distrito-y-su-montaje-web)

### 2.4.5 Respuestas desconocidas

Cuando una respuesta escrita (un hueco, un arreglo, un brazo) no está en ninguna lista:

| Plataforma | Qué ves | Qué cuenta |
|---|---|---|
| Web | «No tengo esa respuesta en mis planos. Estas son las que sí abren la caja: [...]. Si crees que la tuya también vale, pruébala en la versión de escritorio o en el Playground oficial.» | **Intento neutro**: sin piloto y sin perder botín. El reto vuelve más tarde en la misma caja y su siguiente acierto cuenta como acierto con chuleta, porque ya viste las respuestas **[canon K41]** |
| Escritorio | El taller compila el programa con tu respuesta y lo ejecuta. Si funciona: «Tu respuesta no estaba en mis planos y funciona: la apunto». Si no, la ficha real | Lo que diga la compilación |

El núcleo monta el programa con la respuesta puesta (`Motor.para_el_taller`), el taller lo ejecuta y la
interfaz le devuelve al núcleo lo que dijo (`compilada`, en la acción `Responder`). Si a la respuesta le
falta algo que el enunciado exige, como un nombre obligatorio, no se compila: seguiría sin valer.

Las respuestas nuevas válidas se guardan en `propuestas.json`; «Exportar propuestas» crea un archivo
que puedes enviar a quien mantiene el contenido. Tu respuesta nunca se envía sola: si compartes
datos de uso, solo sale que en ese reto hubo una respuesta desconocida, nunca cuál era (2.10.3)
[usuario U04].

[Detalle: motor, «respuestas desconocidas»](plan/secciones/motor-de-retos-y-contenido.md#28-respuestas-desconocidas) y
[tipos de reto en el TOML](plan/secciones/motor-de-retos-y-contenido.md#112-los-tipos-de-reto)

---

## 2.5 Mapa del temario

### 2.5.1 Vista general

Cada parada de la Línea 1 es un capítulo del temario y sigue el orden del Libro (*The Rust
Programming Language*, en su traducción <https://book.rustlang-es.org>). La única parada con dos
capítulos es la 6, el Archivo Municipal, que tiene dos salas y un solo pestillo. Los identificadores
de llave (`C05.4`) y de reto (`R05.1`) siguen el **capítulo del temario**, no el número de parada.

| Parada | Distrito | Qué se aprende | Libro | Llaves | Retos | Etapa de `examples/` | Duración | Láminas | Caja del distrito |
|---|---|---|---|---|---|---|---|---|---|
| 0 | Estación del Norte (prólogo) | Qué es un programa, `main`, `println!`, comentarios, compilar frente a ejecutar | 1 y 3.4 | 9 | 17 | 01 | 30-45 min | L00 | `J00` La prueba de la banda |
| 1 | Barrio de los Casilleros | `let`, `mut`, constantes, *shadowing* | 3.1 | 9 | 30 | 01 | 1 h | L01 | `J01` La hucha del quiosco |
| 2 | Mercado de Pesos y Medidas | Tipos, desbordamiento, tuplas, arrays | 3.2 | 9 | 35 | 01 y 02 | 1,5 h | L02 | `J02` El tasador |
| 3 | Calle de los Oficios | Funciones, retorno, expresiones | 3.3 | 8 | 30 | 04 | 1 h | L03 | `J03` Las herramientas del cerrajero |
| 4 | Cocheras del Tranvía | `if`, bucles, rangos; el juego de adivinar programado | 3.5 y 2 | 10 | 35 | 02 y 03 | 1,5 h | L04 | `J04` La ronda del vigilante |
| 5 | El Puerto | Propiedad: mover, copiar, clonar, liberar | 4.1 | 9 | 40 | 07 | 2 h | L05 a L07, M1 | `J05` El contrabando del muelle |
| 6 A | Archivo Municipal: sala «Ventanillas de consulta» | Referencias y préstamos | 4.2 | 7 | 40 | 07 | 2 h | L08, L10, M2 | `J06` El pase de obra (caja de la sala) |
| 6 B | Archivo Municipal: «Sala de recortes» | *Slices*, `&str`, UTF-8 | 4.3 (y 8.2) | 7 | 30 | 04 | 1,5 h | L09 | `J07` El último tramo (retira el pestillo 6) |
| 7 | La Jefatura | `struct`, métodos, `impl` | 5 | 8 | 35 | 07 | 1,5 h | L11 | `J08` La ficha de la caja |
| 8 | Casino Oriente | `enum`, `Option`, `match` | 6 (y 19.3) | 10 | 40 | 06 y 08 | 2 h | L12, M3 | `J09` La alarma del casino |
| 9 | El Ayuntamiento | Paquetes, *crates*, módulos, `pub`, `use` | 7 (y 14) | 8 | 25 | 05 y 09 | 1 h | L13 | `J10` El organigrama |
| 10 | Gran Hotel Continental | `Vec`, `String` en UTF-8, `HashMap` | 8 | 10 | 40 | 04 y 14 | 2 h | L14 | `J11` El inventario del hotel |
| 11 | Correos y Telégrafos | `panic!`, `Result`, `?` | 9 | 9 | 35 | 06 y 13 | 2 h | L15 | `J12` El interrogatorio |
| 12 | Barrio de los Gremios | Genéricos y *traits* | 10.1 y 10.2 (y 18.2) | 9 | 35 | 10 | 2 h | L16 | `J13` El gremio de herramientas |
| 13 | La Torre del Reloj | *Lifetimes* | 10.3 | 7 | 25 | Ninguna [usuario U14] | 1,5 h | L17, L10, M4 | `J14` El archivista |
| 14 | La Maqueta | Pruebas automáticas | 11 | 9 | 25 | 11 | 1,5 h | L18 | `J15` Las chapuzas del Palanca |
| 15 | La Conservera del Muelle | *Closures* e iteradores | 13 | 10 | 40 | 12 | 2 h | L19 | `J16` La cinta |
| ★ | Banco Central de Herrumbre | Proyecto de línea de órdenes completo | 12 y todo | Todas | 6 fases | `src/`, 13 y 14 | 4-6 h | Todas | `PF1` a `PF6` |
| | **Total** | | | **148** | **557** | | **≈ 31 h** | **20** | **17 + 6 fases** |

Las duraciones son las de una persona que empieza, sin contar el repaso diario. La temporada 2 (Libro
15 a 17: `Box`, `Rc`, `RefCell`, hilos y `async`) queda para después de la 1.0 [usuario U19]; el
sistema de paradas y llaves está pensado para añadirla sin cambiar nada.

[Detalle: canon.md, «c tabla maestra paradas temario Libro conceptos metáforas y cajas del distrito»](plan/canon.md#c-tabla-maestra-paradas-temario-libro-conceptos-metáforas-y-cajas-del-distrito)

### 2.5.2 Prerrequisitos y desbloqueo

```mermaid
flowchart LR
    P0[0 Estación del Norte<br/>programar] --> P1[1 Casilleros<br/>variables] --> P2[2 Mercado<br/>tipos] --> P3[3 Oficios<br/>funciones] --> P4[4 Cocheras<br/>control de flujo]
    P4 --> P5[5 El Puerto<br/>propiedad] --> P6A[6 Archivo, sala A<br/>préstamos] --> P6B[6 Archivo, sala B<br/>slices]
    P6B --> P7[7 Jefatura<br/>structs] --> P8[8 Casino<br/>enums y match]
    P8 --> P9[9 Ayuntamiento<br/>módulos]
    P8 --> P10[10 Gran Hotel<br/>colecciones]
    P10 --> P11[11 Correos<br/>errores]
    P11 --> P12[12 Gremios<br/>genéricos y traits]
    P11 --> P14[14 La Maqueta<br/>pruebas]
    P12 --> P13[13 Torre del Reloj<br/>lifetimes]
    P13 --> P15[15 Conservera<br/>iteradores]
    P14 --> P15
    P9 --> B[★ Banco Central<br/>15 pestillos]
    P15 --> B
```

El orden recomendado es el lineal del Libro. Para dar autonomía, tras **Casino Oriente (8)** se
abren a la vez **El Ayuntamiento (9)** y el **Gran Hotel (10)**; tras **Correos (11)**, los
**Gremios (12)** y **La Maqueta (14)**. La Torre (13) exige los Gremios y la Conservera (15) exige la
Torre y La Maqueta. El Banco exige los 15 pestillos. Una parada también se abre **convalidándola**
con la prueba de acceso. Nunca se bloquean el repaso, la práctica de llaves talladas, el Cuaderno,
el glosario, los enlaces al Libro, los ajustes ni el modo clásico.

### 2.5.3 Curva de dificultad dentro de un distrito

| Caja | Ruedas | N1 reconocer | N2 aplicar | N3 analizar | Qué aparece |
|---|---|---|---|---|---|
| Hucha | 4 | 60 % | 40 % | 0 % | Empieza con el ejemplo resuelto del plan del Jefe |
| Caja fuerte 2 | 5 (4 en las paradas 9, 13 y 14) | 20 % | 60 % | 20 % | Pares de contraste (R05.1 y R05.2; R06.3 y R06.4) |
| Caja fuerte 3 | 5 (4 en las paradas 9, 13 y 14) | 0 % | 50 % | 50 % | Arreglar, encontrar el *bug*, ordenar con trampas |
| Caja blindada (opcional, 12 distritos) | 6 | 0 % | 30 % | 70 % | Para quien quiere más antes de la caja del distrito |
| Caja del distrito | Montaje de 3 a 6 pasos o código real | Síntesis | | | Integra todo el distrito |

El **ajuste automático** («Ajustar las cerraduras a mi ritmo», activado por defecto) busca que el
acierto al primer intento quede entre el **70 % y el 85 %**. Solo cambia **qué variante** sale, nunca
qué se aprende, y el expediente lo dice («Ajuste de las cerraduras: más guiadas»).

### 2.5.4 Cómo leer cada ficha de parada

Cada parada de los apartados 2.6 y 2.7 tiene la misma estructura:

- **Ficha rápida:** capítulo del Libro, etapa de `examples/`, llaves, retos del banco, duración,
  láminas y requisitos.
- **Objetivos medibles**, cada uno con la **evidencia** que demuestra que se ha alcanzado.
- **Conceptos en orden**: las llaves de esa parada con su identificador.
- **Ideas equivocadas que se atacan** y el reto que lo hace.
- **Errores de `rustc` que enseña**, con el mensaje real de la versión 1.100.
- **La lámina**: qué se anima exactamente, paso a paso.
- **La caja del distrito**, en la web y en escritorio, y lo que da al abrirla.
- **Una rueda de ejemplo completa**: enunciado, código, respuesta, distractores con su porqué,
  explicación, las tres pistas (la chuleta, con su código verificado) y el mensaje real de `rustc`.

Las chuletas de los ejemplos son nuevas: el temario terminaba cada reto con un «remate» que daba
casi la solución y el canon lo suprime (K32). Aquí cada chuleta es un caso **parecido, no igual**,
resuelto y comentado, y también se compiló con `rustc` 1.100.

[Detalle: temario, «cómo leer cada ficha»](plan/secciones/pedagogia-temario.md#34-cómo-leer-cada-ficha)

---

## 2.6 Parada 0: Estación del Norte, para quien nunca ha programado

Acabas de bajar del tren nocturno y el Jefe te espera en el andén: antes de aceptarte en la banda,
te pone a prueba. En esta parada **no se escribe código todavía: se lee**. Es el capítulo pensado
para quien no sabe qué es un programa, y por eso empieza sin Rust: la primera caja es la **taquilla
de la estación**, el juego clásico de adivinar la combinación (el del capítulo 2 del Libro, que aquí
se **juega** y en la parada 4 se **programa**).

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Cajas | Requisitos |
|---|---|---|---|---|---|---|---|
| 1 (Empezando: «¡Hola, mundo!» y «¡Hola, Cargo!») y 3.4 (Comentarios) | `etapa01_hola` | 9 | 17 | 30-45 min | L00 | 4 cajas: la taquilla de la estación (caja 1, sin Rust, 20 monedas fijas), dos huchas de 4 ruedas y `J00`; sin caja blindada | Ninguno: saber usar el ratón y el teclado |

Personajes que aparecen: el Jefe, el Escribano y la inspectora Montero (escena 0.5).

**Objetivos medibles.** Al terminar, puedes:

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Explicar con tus palabras qué es un programa: instrucciones que el ordenador sigue **en orden** y **al pie de la letra** | Ordenas 5 tarjetas de un plan en el orden correcto |
| 2 | Explicar qué hace el compilador: **traducir** el código a un programa ejecutable **y revisarlo** antes | 2 de 2 en opción múltiple |
| 3 | Señalar dónde empieza un programa Rust (`fn main`) | Lo señalas en 3 programas distintos |
| 4 | Predecir la salida exacta de un programa de hasta 6 líneas con `println!` y comentarios | 4 de 5 aciertos |
| 5 | Distinguir un error al compilar de un error al ejecutar | Clasificas bien 4 de 5 situaciones |
| 6 | Localizar en un mensaje de error la línea afectada y la sugerencia `help:` | Señalas ambas en 2 mensajes reales |
| 7 | Describir una variable como «una caja con nombre que guarda un valor» (avance de la parada 1) | Eliges la imagen correcta |

**Conceptos en orden.** El temario usa `C00.1` a `C00.9` en sus retos pero no los enumera; esta es
la lista que se deduce de su uso, **aprobada tal cual el 18-12-2026** [usuario FP13]:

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

Con tres precisiones y un objetivo nuevo, que no cambian ninguna cifra (las 148 llaves siguen
siendo 148) [usuario FP13]:

- **a)** R00.2 pide leer la línea `help:` (C00.9), que se explica en la escena 0.5; por eso va en la
  **segunda hucha**, después de esa escena.
- **b)** C00.8 se practica con dos retos que llevan un `panic!` escrito a la vista (R00.15 y R00.16).
  Es solo para leerlo: nadie tiene que escribirlo, y el enunciado dice qué hace. El paso 5 de la lámina
  L00 usa lo mismo [CO02].
- **c)** Las dos huchas tienen 8 ranuras para 9 llaves: C00.2 es **concepto secundario** de C00.3, y
  un acierto sube también las llaves secundarias del reto. Un fallo, o «No lo sé todavía», no las baja
  de caja: adelanta su repaso a mañana [usuario rev. 1.4, K130].
- **Objetivo de C00.7:** «Señala dónde falta un `;` en una ficha real».

Y así quedó repartido al construirlo [CO02]: R00.2 tiene C00.9 como llave principal; R00.4 y R00.11
van en la primera hucha, que es la que practica `main` (C00.4); R00.6 es de nivel 2. `J00` tiene
tres ruedas, una por paso, y las dos últimas necesitan retos que solo existen para ella: R00.18 (ordenar la
ficha de ingreso) y R00.19 (teclear el cartel). Por eso la carpeta del prólogo tiene 19 retos, y no 17:
los 17 de K97 siguen siendo los mismos, y esos dos no ocupan ninguna ranura de las huchas.

**Escenas del prólogo.**

| Escena | Título | Qué se aprende | Cómo se juega |
|---|---|---|---|
| 0.1 | Un plan es una lista | El ordenador no adivina intenciones | Ordenar las tarjetas del plan en lenguaje natural («Llegar al banco», «Abrir la caja»...). Una tarjeta trampa: «Hacer lo que haga falta» (una instrucción vaga no sirve) |
| 0.2 | El Escribano lee la receta | Código fuente, programa ejecutable; compilar es traducir y revisar | Lámina L00 y una pregunta de opción múltiple |
| 0.3 | Tu primer programa | `fn main() { ... }`, `println!("...")`, comillas, `;` y llaves | Señalar: «¿dónde empieza?», «¿qué se va a imprimir?» |
| 0.4 | Notas para humanos | Los comentarios `//` no hacen nada | Predecir la salida (R00.1) |
| 0.5 | Cuando el Escribano dice no | Error al compilar frente a error al ejecutar; cómo es una ficha | R00.2 a R00.4; clasificar situaciones |
| 0.6 | Una caja con nombre | Avance: `let botin = 10;` y `{botin}` dentro de `println!` | Predecir qué imprime `println!("Llevo {botin} monedas");` |
| 0.7 | Leer antes de escribir | La estrategia de lectura en 5 pasos | «Modo dedo»: mueves un marcador línea a línea y dices qué pasa |

En el primer prólogo jugable, dos de estas escenas se cuentan sin su juego propio: la 0.1 muestra las
tarjetas y la trampa en el diálogo, y la 0.7 enseña los cinco pasos en una lista. Ordenar tarjetas en
lenguaje natural y mover el marcador necesitan una pieza que ningún reto usa todavía; se deciden después
de tu primera sesión de juego, si se echan en falta [CO02].

**La estrategia de lectura** que se enseña aquí y se repite en todo el juego: 1) busca `fn main`,
que es donde empieza todo; 2) lee **una línea cada vez**, de arriba abajo; 3) di (o piensa) qué hace
esa línea; 4) apunta lo que cambia (qué se imprime, qué vale cada caja); 5) solo entonces, responde.

**Lámina L00: «El Escribano lee la receta».** A la izquierda, la hoja de código; en el centro, el
ventanuco del Escribano; a la derecha, la terminal.

1. La hoja entra por el ventanuco. La pluma del Escribano recorre las líneas de arriba abajo; los
   comentarios se ven atenuados y la pluma pasa por encima sin detenerse.
2. Si hay un problema, el mecanismo se para y el Escribano entrega su **ficha**: el mensaje real
   anclado en la línea exacta, en inglés y con traducción. No hay programa que ejecutar.
3. Si todo está bien, estampa el sello **Conforme** y el programa queda listo.
4. En la ejecución, **Ferro** recorre la hoja señalando cada línea con la pinza y cada `println!`
   hace aparecer su texto en la terminal. Los comentarios no producen nada.
5. Si el programa se detiene **al ejecutar**, no aparece el Escribano: llega la **inspectora
   Montero** con su linterna a la línea del fallo. «El Escribano te avisa antes de ejecutar. Yo llego
   después.»

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| «El ordenador entiende lo que quiero decir.» | Tarjeta vaga de la escena 0.1 y R00.2 (`println` sin `!`: un símbolo lo cambia todo) |
| «Las líneas se ejecutan todas a la vez o en cualquier orden.» | Ferro baja línea a línea en la lámina; ordenar líneas (R00.5) |
| «Los comentarios también hacen cosas.» / «`println!` imprime el código.» | R00.1 |
| «Si compila, funciona perfectamente.» | Escena 0.5; se retoma en la parada 2 con los pánicos |
| «Un error significa que lo hago mal o que no valgo.» | Reme: «La ficha del Escribano explica; no pone nota». Insignia «Una ficha, no una nota» al leer entera la primera ficha |

**Errores de `rustc` que enseña** (verificados con 1.100):

| Código | Mensaje real | Situación |
|---|---|---|
| Sin código (sintaxis) | ``expected `;`, found `println` `` con ``help: add `;` here`` | Falta un `;` entre dos instrucciones |
| E0423 | ``cannot find function `println` in this scope `` con la nota ``a macro named `println` exists in another namespace `` y ``help: use `!` to invoke the macro `` | `println` sin `!` |
| E0601 | `` `main` function not found in crate `golpe` `` | La función principal no se llama `main` |
| E0765 | `unterminated double quote string` | Faltan las comillas de cierre |

**Caja del distrito `J00`: «La prueba de la banda».**

- **Web y escritorio** (las cajas `J00` a `J02` son siempre de montaje, para que nadie tenga que
  instalar Rust en el prólogo **[canon K98]**): predecir la salida exacta de un programa de 6 líneas
  con comentarios (R00.6), ordenar las líneas del programa que imprime tu ficha de ingreso, con dos
  líneas trampa, y, como último paso, **teclear sin fichas** `fn main() {` y el `println!` que
  imprime exactamente el cartel que se muestra. El juego compara tus fichas con los programas
  aceptados que compiló la CI y la salida, carácter a carácter, con las diferencias resaltadas.
- **Al abrirla:** 60 monedas en total, el **carné de la banda** (se abre el plano de la Línea 1) y la
  insignia «Ya eres de la banda». Al terminar el prólogo llega el rango 2, «Carné de la banda».

### Rueda de ejemplo: R00.1 «Notas para humanos» (predecir la salida, N1, C00.5 y C00.6)

El Jefe te enseña su primer plan escrito en Rust. ¿Qué aparece en la pantalla al ejecutarlo?

```rust
fn main() {
    println!("Abro la puerta.");
    // println!("Hago ruido.");
    println!("Cojo el botín.");
}
```

**Respuesta** (salida real):

```text
Abro la puerta.
Cojo el botín.
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Las tres frases, incluida «Hago ruido.» | Cree que los comentarios también se ejecutan |
| `// println!("Hago ruido.");` aparece tal cual en medio | Cree que el programa muestra su propio código |
| Las frases con comillas: `"Abro la puerta."` | Cree que las comillas forman parte del texto |

**Explicación.** Todo lo que va detrás de `//` es un **comentario**: una nota para personas que el
compilador ignora. `println!` muestra el texto que hay **entre** las comillas, sin las comillas.

### Rueda de ejemplo: R00.3 «El punto y coma» (leer la ficha del Escribano, N2, C00.7 y C00.9)

Este programa no compila. Mira la ficha del Escribano y responde: a) ¿en qué línea y columna está
el problema?, b) ¿qué propone el Escribano?

```rust
fn main() {
    println!("Primera línea")
    println!("Segunda línea");
}
```

**Ficha real del Escribano** (`rustc` 1.100):

```text
error: expected `;`, found `println`
 --> src/main.rs:2:30
  |
2 |     println!("Primera línea")
  |                              ^ help: add `;` here
3 |     println!("Segunda línea");
  |     ------- unexpected token
```

**Respuestas correctas:** a) línea 2, columna 30, justo al final de la primera instrucción; b) añadir
`;` ahí.

| Opción incorrecta | Por qué tienta |
|---|---|
| a) Línea 3, columna 5, donde pone `unexpected token` | La línea 3 aparece marcada, pero es donde el Escribano **se dio cuenta**, no donde falta el `;` (por eso va con `---` y no con `^`) |
| a) Línea 2, columna 5, donde empieza `println!` | Señala la instrucción, pero no el punto exacto |
| b) Quitar la tilde de «línea» | Desconfía de los caracteres especiales del texto; el texto entre comillas puede llevar tildes |
| b) Borrar la línea 3 | Ve que la línea 3 «molesta», pero el programa perdería una instrucción |

**Explicación.** El `;` separa instrucciones. Sin él, Rust lee la línea 2 y sigue con la 3 como si
fueran una sola cosa; al encontrar `println` donde esperaba un `;`, se detiene. Este error no tiene
código `E0xxx` porque es de **sintaxis** (de escritura): es el primer filtro del Escribano.

**Pistas.**

1. *Estetoscopio:* «Una ficha tiene tres partes: qué pasó, dónde y cómo arreglarlo. ¿Cuál de ellas
   dice "dónde"?»
2. *Rayos X:* resalta `--> src/main.rs:2:30` y el `^` de la línea 2; la lámina L00 se para en el
   paso en que la pluma del Escribano se detiene.
3. *Chuleta:* una ficha parecida, ya anotada.

```rust
fn main() {
    let botin = 10
    println!("Llevo {botin} monedas");
}
```

```text
error: expected `;`, found `println`
 --> src/main.rs:2:19
  |
2 |     let botin = 10
  |                   ^ help: add `;` here
3 |     println!("Llevo {botin} monedas");
  |     ------- unexpected token
```

«La flecha `-->` dice línea 2, columna 19: justo después del `10`. El `^` señala ese hueco y el
`help:` dice qué poner. La línea 3 sale con `---` porque es donde el Escribano se dio cuenta.»

[Detalle: temario, capítulo 0](plan/secciones/pedagogia-temario.md#2-capítulo-0-la-entrevista-para-quien-nunca-ha-programado)
y [retos del capítulo 0](plan/secciones/pedagogia-temario.md#50-capítulo-0-qué-es-programar)

---

## 2.7 El temario, parada a parada

### 2.7.1 Parada 1: Barrio de los Casilleros (variables y mutabilidad)

La oficina de apartados del barrio está llena de casilleros con etiqueta: unos sellados con lacre,
otros con tapa de bisagra. Aquí aparecen Reme, Ferro y el Tuerto, y la banda se reúne en el Bar La
Ganzúa. Desde esta parada se ve el selector de seguridad y, al terminarla, se abre el golpe del
día.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 3.1 Variables y mutabilidad | `etapa01_hola` | 9 | 30 | 1 h | L01 | Parada 0 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Declarar variables con `let` y mostrarlas con `{nombre}` en `println!` | 3 huecos seguidos sin error |
| 2 | Predecir el valor de cada variable tras hasta 6 asignaciones | Tabla de traza con el 90 % de casillas bien (el mismo umbral con el que T10 cuenta un acierto) |
| 3 | Decidir cuándo hace falta `mut` y arreglar E0384 | 3 de 3 retos de arreglar |
| 4 | Distinguir *shadowing* (sombreado) de mutación y predecir el resultado con bloques `{}` | 2 de 3 predicciones |
| 5 | Declarar una constante con tipo y nombre en mayúsculas | Rellenas el hueco del tipo |
| 6 | Explicar que una variable necesita valor antes de leerse (E0381) | Opción múltiple con la pregunta del porqué |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C01.1 | `let` y nombres de variable (`snake_case`, sin tildes) |
| C01.2 | Mostrar variables: `{nombre}` dentro de `println!` |
| C01.3 | Asignar no es una ecuación: se copia el valor **en ese momento** (con números; en El Puerto verás que con textos es distinto) |
| C01.4 | Inmutable por defecto; `mut` para poder cambiar |
| C01.5 | Operadores compuestos `+=`, `-=` |
| C01.6 | *Shadowing*: una variable nueva con el mismo nombre (puede cambiar de tipo) |
| C01.7 | Ámbito de bloque: lo creado dentro de `{}` desaparece al cerrar |
| C01.8 | `const`: tipo obligatorio, mayúsculas, valor fijo |
| C01.9 | Una variable debe tener valor antes de leerse |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| `=` es la igualdad de las matemáticas: `copia = botin` hace que `copia` siga a `botin` para siempre | R01.1 «La fotocopia» |
| Inmutable significa lo mismo que constante | R01.5 y el plan del Jefe |
| *Shadowing* es lo mismo que `mut` | R01.3 y R01.4 |
| Una variable creada dentro de un bloque sigue existiendo fuera | R01.3 |
| Hay que poner `mut` «por si acaso» | La nota al margen real `variable does not need to be mutable` |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0384 | ``cannot assign twice to immutable variable `intentos` `` con `help: consider making this binding mutable` | Cambiar una variable sin `mut` |
| E0425 | ``cannot find value `diner` in this scope `` con `help: a local variable with a similar name exists` | Nombre mal escrito o fuera de su ámbito |
| E0381 | ``used binding `botin` isn't initialized `` | Leer una variable declarada sin valor |
| E0308 | `mismatched types` (``expected `&str`, found `usize` ``) | Con `mut` no se puede cambiar el tipo |
| Sin código | ``missing type for `const` item `` con ``help: provide a type for the constant: `: i32` `` | `const` sin tipo |

**Lámina L01: «Los casilleros del barrio».**

1. `let botin = 10;` crea en la bandeja de `main` un casillero con etiqueta `botin` y un `10` dentro,
   **sellado con lacre** (inmutable). Con `let mut`, el casillero tiene **tapa de bisagra**.
2. `botin = botin + 5;`: la tapa se abre, el `10` sale, pasa por una sumadora y entra un `15`.
3. `let copia = botin;`: una **fotocopia** del valor entra en un casillero nuevo. Cambiar `botin`
   después no toca `copia` (su número se ilumina un instante para que lo veas).
4. *Shadowing*: `let codigo = codigo * 2;` coloca un casillero nuevo con la misma etiqueta delante
   del antiguo, que queda tapado. Al cerrar un bloque `}`, el de delante desaparece y el antiguo
   vuelve a verse.
5. E0384: intentar cambiar un casillero lacrado. El lacre no cede y el Escribano entrega su ficha.

**Caja del distrito `J01`: «La hucha del quiosco».**

- **Web:** una tabla de traza y después «arreglar en oleadas»: un programa con tres errores en el
  que el Escribano enseña primero dos (E0425 por `mensage` mal escrito y E0308) y, al arreglarlos,
  aparece el tercero (E0384). Enseña que los errores llegan por fases.
- **Escritorio:** el mismo programa en el editor real; vale cuando compila e imprime
  `150 1 Noche tranquila`. El validador acepta también `let mut alarmas` con `alarmas += 1` y
  comenta la diferencia con el *shadowing*.
- **Al abrirla:** pestillo 1, la insignia «Lacre y bisagra» y el trofeo del lacre de apartados.

**Cómo quedó al construirla [CO03].** Una hucha de 4 ruedas, dos cajas fuertes de 5 y `J01`: 14 ranuras
con dos variantes cada una (28 retos) y los tres pasos de `J01` (R01.29 a R01.31). Lo que cambia
respecto a lo escrito arriba y en el temario detallado:

- **`J01`.** El montaje exige que todos los pasos lleven, resueltos, exactamente el mismo programa, y las
  oleadas parten de uno con tres errores. Por eso el E0308 no viene de cambiarle el tipo a una variable:
  es una constante con el número entre comillas (`const PREMIO: u32 = "50";`), que se arregla quitándolas.
  Los tres pasos son arreglar en oleadas, la tabla de traza y teclear el `let mut` y el `+=`. Imprime lo
  previsto: `150 1 Noche tranquila`.
- **R01.3** pierde un casillero para caber en las 8 líneas que el temario pone de tope en los capítulos 0
  a 2 (tenía 9). **R01.25** compara `mut` y sombra sin bloque, por lo mismo.
- **R01.5** se escribe en vez de elegirse de una paleta: el tipo vale con cualquier entero en el que quepa el
  número, y así `u32` no parece la única respuesta. **R01.4** enseña el valor con un `println!`. **R01.21**
  se rehízo para que solo haya un orden que compile y dé esa salida.
- **La escena secreta** del nombre de la ciudad no está: Reme lo explica al llegar. La insignia «Herrumbre»
  sigue apuntada, y `cargo xtask contenido` avisa de que nadie la da todavía.

#### Rueda de ejemplo: R01.2 «El casillero lacrado» (¿Compila?, N2, C01.4)

¿Compila este programa? Si no compila, ¿por qué?

```rust
fn main() {
    let intentos = 3;
    intentos = intentos - 1;
    println!("Quedan {intentos} intentos");
}
```

**Paso 1:** «Compila» o «No compila». **Paso 2** (si eliges «No compila»): el motivo.

**Respuesta:** no compila, porque `intentos` nació sin `mut` y es de solo lectura.

```text
error[E0384]: cannot assign twice to immutable variable `intentos`
 --> src/main.rs:3:5
  |
2 |     let intentos = 3;
  |         -------- first assignment to `intentos`
3 |     intentos = intentos - 1;
  |     ^^^^^^^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut intentos = 3;
  |         +++
```

| Opción incorrecta | Por qué tienta | Qué responde el juego |
|---|---|---|
| Compila e imprime `Quedan 2 intentos` | En casi todos los lenguajes las variables se pueden cambiar | «Tiene sentido: en muchos lenguajes funciona así. En Rust, nada cambia salvo que lo pidas con `mut`.» |
| No compila: no se puede usar `intentos` a los dos lados del `=` | La línea parece circular | «Esa línea es válida con `mut`: primero se calcula `intentos - 1` y luego se guarda.» |
| No compila: falta el tipo `u32` | Ha visto tipos escritos en otros retos | «Rust deduce el tipo solo (aquí, `i32`). Lo que falta es otra cosa.» |

Si eliges «No compila» y uno de los dos motivos equivocados, es un **«casi»**: sin piloto, la rueda
vuelve después con otra variante al 60 % y, para la llave, cuenta como fallo.

**Explicación.** En Rust las variables **no cambian salvo que lo pidas** con `mut`; así, si algo
cambia, lo ves escrito. El `help:` propone justo el arreglo: `let mut intentos = 3;` (los `+++`
marcan lo que hay que añadir).

**Pistas.**

1. *Estetoscopio:* «¿Qué palabra necesita una variable de Rust para poder cambiar?»
2. *Rayos X:* resalta las líneas 2 y 3; la lámina L01 se para con el casillero `intentos` lacrado.
3. *Chuleta:* un caso parecido que sí compila.

```rust
fn main() {
    // Con «mut», el casillero tiene tapa de bisagra: se puede cambiar.
    let mut alarmas = 0;
    alarmas = alarmas + 1;
    println!("Alarmas: {alarmas}");
}
```

Imprime `Alarmas: 1`.

[Detalle: temario, capítulo 1](plan/secciones/pedagogia-temario.md#35-capítulo-1-barrio-de-los-casilleros-variables-y-mutabilidad)
y [retos](plan/secciones/pedagogia-temario.md#51-capítulo-1-variables-y-mutabilidad)

### 2.7.2 Parada 2: Mercado de Pesos y Medidas (tipos de datos)

Un mercado de abastos con básculas que no marcan más de lo que caben. Al fondo, la casa de empeños
y subastas del tasador. Aquí aparece el Palanca, reventando una báscula.

| Libro | Etapas | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 3.2 Tipos de datos | `etapa01_hola` (tipos) y `etapa02_primera_caja` (`parse`) | 9 | 35 | 1,5 h | L02 | Parada 1 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Elegir el tipo entero adecuado (con o sin signo, tamaño) para un dato del juego | 5 de 6 en «elegir el tipo» |
| 2 | Predecir `/` y `%` entre enteros y la división con `f64` | 3 de 3 predicciones |
| 3 | Explicar los cuatro casos de desbordamiento: literal fuera de rango (no compila); cuenta con valores que el Escribano conoce al compilar, como `let total = cerrojos + 10;` con `cerrojos` inmutable (no compila); cuenta con valores que solo se saben al ejecutar, como `cerrojos += 10` sobre un `mut`, en modo depuración (pánico); y lo mismo en modo optimizado, `--release` (da la vuelta) | Clasificas 4 casos |
| 4 | Diferenciar `char` (`'G'`) de texto (`"G"`) | Arreglas el E0308 con comillas simples |
| 5 | Acceder a tuplas (`.0`) y arrays (`[0]`) y saber cuándo un índice fuera de rango se detecta al compilar y cuándo al ejecutar | 2 de 2 |
| 6 | Saber que a veces hay que anotar el tipo porque la deducción no basta (`parse`) | Lees la ficha de E0284 y eliges lo que propone el `help:` (T11, con el resto de la ficha plegado); se practica a fondo en la parada 4, con el juego de adivinar |
| 7 | Convertir con `as` sabiendo que **trunca** y puede dar la vuelta | Predices `2.9 as u32` y `-1 as u8` |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C02.1 | Enteros con signo (`i32`, `i64`) y sin signo (`u8`, `u32`, `u64`, `usize`); rangos |
| C02.2 | Deducción de tipos y anotación `: tipo`; `i32` y `f64` por defecto |
| C02.3 | Desbordamiento en cuatro casos: literal fuera de rango (no compila), cuenta con valores conocidos al compilar (no compila), cuenta con valores que solo se saben al ejecutar en depuración (pánico) y en modo optimizado (da la vuelta) |
| C02.4 | `f64`; división entera frente a decimal; resto `%` |
| C02.5 | `bool` |
| C02.6 | `char` (comillas simples, un carácter Unicode) frente a texto (comillas dobles) |
| C02.7 | Tuplas: valores de tipos distintos; acceso con `.0`, `.1` |
| C02.8 | Arrays `[T; N]`: tamaño fijo, índice desde 0 |
| C02.9 | Conversiones: `as` (trunca) y, solo para reconocerlo, `parse` (necesita saber el tipo) |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| `7 / 2` da `3.5` | R02.1 «El reparto» |
| Se pueden mezclar enteros y decimales (`10 + 2.5`) | R02.3 |
| Un número es un número: cualquier tipo sirve para cualquier dato | R02.2 «El tasador» |
| `'G'` y `"G"` son lo mismo | R02.7 |
| Los arrays empiezan en 1 o pueden crecer | R02.5 y R02.6 |
| Rust detecta todos los errores al compilar | R02.6 (pánico al ejecutar) |
| Si el número está escrito tal cual, lo rechaza el Escribano; si se calcula, llega la inspectora | R02.6 y sus variantes: `let i = 1 + 2;` con `codigo[i]` no compila; un `vec!` con `[3]` compila y se detiene |
| Sumar dos números que no caben siempre se detiene al ejecutar | R02.9 frente a su variante `let total = cerrojos + 10;`, que no compila |
| `as` redondea | R02.8 |

**Errores de `rustc` y pánicos que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0277 | `cannot add a float to an integer` | `10 + 2.5` |
| *Lint* que deniega | ``literal out of range for `u8` `` con la nota ``the literal `300` does not fit into the type `u8` whose range is `0..=255` `` | `let llave: u8 = 300;` |
| E0308 | ``expected `char`, found `&str` `` con ``help: if you meant to write a `char` literal, use single quotes `` | `let inicial: char = "G";` |
| E0284 | `type annotations needed` (con ``help: consider giving `n` an explicit type``; el resto de la ficha, plegado) | `let n = "42".parse().expect("un número");` sin tipo. Solo como lectura de ficha (T11): `parse`, `Result` y `expect` se practican desde la parada 4 |
| *Lint* que deniega (`unconditional_panic`) | `this operation will panic at runtime` | Índice fuera de rango que el Escribano puede deducir sin ejecutar: un número escrito tal cual o una cuenta con números fijos (`let i = 1 + 2;`) |
| *Lint* que deniega (`arithmetic_overflow`) | `this arithmetic operation will overflow` | `let total = cerrojos + 10;` con `let cerrojos: u8 = 250;` (también con `-O`) |
| Pánico | `index out of bounds: the len is 3 but the index is 3` | Índice que solo se sabe al ejecutar (una llamada como `len()`, un `Vec`) |
| Pánico | `attempt to add with overflow` | R02.9: `cerrojos += 10` sobre `let mut cerrojos: u8 = 250;`, en modo depuración (con `-O` imprime `4`) |

**Lámina L02: «Las básculas del mercado».**

1. Cada tipo es un **molde de casillero**: un `u8` es una cajita de 8 compartimentos de bit con la
   regla `0..=255`; un `i8`, `-128..=127`. Tamaños reales: `u8` 1 byte, `i32` 4, `char` 4, `bool` 1.
2. Desbordamiento, con el código de R02.9 (`let mut cerrojos: u8 = 250;` y `cerrojos += 10;`): una
   báscula de tres ruedas marca `250` y se suman `10`. En modo depuración se bloquea y llega la
   inspectora (pánico). En modo optimizado (`cargo run --release`) las ruedas dan la vuelta y marcan
   `004` (verificado: imprime `4`). Un recuadro aparte recuerda el otro caso: si el Escribano puede
   hacer la cuenta sin ejecutar (`let total = cerrojos + 10;` con `cerrojos` sin `mut`), no compila.
3. `char` frente a texto: una **ficha suelta** (`'G'`) frente a un tramo de **cinta de teletipo**
   (`"G"`), aunque el tramo tenga una sola letra.
4. Array: una fila de casilleros numerados **desde 0**. Pedir el `[3]` de un array de 3 dibuja un
   hueco punteado: si el Escribano puede deducir el número sin ejecutar (un número escrito o una
   cuenta con números fijos), lo rechaza; si depende de algo que solo se sabe al ejecutar (una
   llamada como `len()`, lo que escribe el jugador, un `Vec`), llega la inspectora. Lleva el sello
   «Simplificado: el límite exacto depende del compilador» (el rechazo es un aviso que deniega por
   defecto, `unconditional_panic`, y su alcance puede cambiar entre versiones de `rustc`).

**Caja del distrito `J02`: «El tasador».**

- **Web:** clasificar 8 objetos del botín por tipo y predecir qué pasa con `cerrojos += 10` sobre
  `let mut cerrojos: u8 = 250;` (R02.9), en modo depuración y en modo optimizado.
- **Escritorio:** arreglar un programa con tres errores de tipos en dos oleadas (E0277 y E0308;
  después, el literal fuera de rango). Vale cuando imprime `666 256 T`; el Jefe comenta que `666.0`
  se imprime como `666` porque el valor es exacto.
- **Al abrirla:** pestillo 2, la insignia «Ojo de tasador» y el trofeo de la lupa de tasador.

<a id="rueda-de-ejemplo-r026-la-taquilla-que-no-existe-predecir-qué-pasa-n3-c028-y-c008"></a>

#### Rueda de ejemplo: R02.6 «El casillero que no existe» (predecir qué pasa, N3, C02.8 y C00.8)

¿Qué ocurre con cada programa: no compila, compila y se detiene al ejecutar, o funciona?

Programa A:

```rust
fn main() {
    let codigo = [4, 0, 9];
    println!("{}", codigo[3]);
}
```

Programa B:

```rust
fn main() {
    let codigo = [4, 0, 9];
    let posicion = codigo.len();
    println!("{}", codigo[posicion]);
}
```

**Respuesta:** A **no compila** porque el Escribano puede saber, sin ejecutar nada, que la posición
3 no existe en un array de 3. B **compila** porque `len()` es una llamada que el Escribano no
calcula, y al ejecutar llega la inspectora. Ficha de A y parte de la inspectora de B:

```text
error: this operation will panic at runtime
 --> src/main.rs:3:20
  |
3 |     println!("{}", codigo[3]);
  |                    ^^^^^^^^^ index out of bounds: the length is 3 but the index is 3
  |
  = note: `#[deny(unconditional_panic)]` on by default
```

```text
thread 'main' (14176) panicked at src/main.rs:4:20:
index out of bounds: the len is 3 but the index is 3
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Los dos imprimen `9` | Cuenta las posiciones desde 1 |
| Los dos no compilan | Cree que el compilador lo ve todo |
| Los dos compilan y se detienen al ejecutar | Cree que el compilador nunca mira los índices |

**Explicación.** Rust comprueba **siempre** los índices: si puede, al compilar; si no, al ejecutar,
y entonces se detiene en vez de leer memoria ajena. Con 3 elementos, las posiciones válidas son 0, 1
y 2. Ojo: lo que decide no es si el número está escrito tal cual, sino si el Escribano puede
deducirlo sin ejecutar. `let i = 1 + 2;` seguido de `codigo[i]` tampoco compila, y
`let codigo = vec![4, 0, 9];` seguido de `codigo[3]` compila y se detiene [verificado con `rustc`
1.100]. Las dos son variantes de esta rueda en el banco. El límite exacto lo marca un aviso del
compilador que deniega por defecto (`unconditional_panic`) y puede cambiar entre versiones: por eso
la lámina lleva el sello «Simplificado». Es el primer encuentro con la diferencia entre la ficha del Escribano y el parte de la
inspectora (cuenta para la insignia «¿Escribano o inspectora?»).

**Pistas.**

1. *Estetoscopio:* «¿Cuáles son las posiciones válidas de un array de 3? ¿Puede el Escribano saber
   cuánto vale `posicion` sin ejecutar nada?»
2. *Rayos X:* resalta `codigo[3]` en A y `codigo[posicion]` en B; la lámina L02 dibuja el hueco
   punteado de la posición 3.
3. *Chuleta:*

```rust
fn main() {
    let pisos = [1, 2, 3, 4];
    // Cuatro casilleros: posiciones 0, 1, 2 y 3. La última es len() - 1.
    let ultimo = pisos.len() - 1;
    println!("{}", pisos[ultimo]);
}
```

Imprime `4`.

#### Rueda breve: R02.8 «`as` no redondea» (opción múltiple, N2, C02.9)

```rust
fn main() {
    let peso = 2.9;
    let entero = peso as u32;
    let negativo = -1;
    let sin_signo = negativo as u8;
    println!("{entero} {sin_signo}");
}
```

¿Qué imprime? a) `3 0`, b) `2 255`, c) `3 255`, d) No compila. **Respuesta: b)**, salida real
`2 255`. La a) tienta a quien cree que `as` redondea y que los negativos «se quedan en 0»; la c), a
quien acierta la vuelta pero cree que redondea; la d), a quien espera que Rust prohíba conversiones
peligrosas (las permite si las pides con `as`). **Explicación:** `as` **trunca** los decimales y,
entre enteros, puede dar la vuelta (−1 en 8 bits es 255). Úsalo solo cuando sepas que el valor cabe.

[Detalle: temario, capítulo 2](plan/secciones/pedagogia-temario.md#36-capítulo-2-mercado-de-pesos-y-medidas-tipos-de-datos)
y [retos](plan/secciones/pedagogia-temario.md#52-capítulo-2-tipos-de-datos)

### 2.7.3 Parada 3: Calle de los Oficios (funciones)

Talleres de relojero, sastre y cerrajero. Cada taller tiene una ventanilla de entrada y un mostrador
de salida. En esta calle está la fachada de la Relojería La Puntual, cuya trastienda es la base del
Jefe. Al terminar la parada se abren los encargos y el taller libre de escritorio.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 3.3 Funciones | `etapa04_pistas` (funciones propias) | 8 | 30 | 1 h | L03 | Paradas 1 y 2 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Definir funciones con parámetros con tipo y llamarlas | Escribes la firma correcta en 2 de 2 huecos |
| 2 | Declarar el tipo de retorno con `->` y devolver con la última expresión | Rellenas el cuerpo sin `;` |
| 3 | Distinguir sentencia de expresión y predecir el valor de un bloque `{}` | 2 de 2 predicciones |
| 4 | Diagnosticar el `;` final que convierte el resultado en `()` (E0308) | 3 de 3 |
| 5 | Arreglar llamadas con un número de argumentos incorrecto (E0061) | 1 de 1 |
| 6 | Explicar que pasar un entero a una función pasa una **copia** | Predices la salida de R03.5 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C03.1 | Definir (`fn nombre() {}`) y llamar (`nombre()`) |
| C03.2 | Parámetros: el tipo es obligatorio |
| C03.3 | Retorno con `-> Tipo` |
| C03.4 | Expresión frente a sentencia; un bloque `{}` tiene valor |
| C03.5 | El `;` final convierte una expresión en sentencia (valor `()`, la «caja vacía») |
| C03.6 | `return` para salir antes |
| C03.7 | Paso por valor: con enteros, la función recibe una copia |
| C03.8 | Las funciones se pueden definir antes o después de usarse |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| Los parámetros no necesitan tipo | R03.6 |
| El `;` de la última línea da igual | R03.1 y R03.4 |
| `return` es obligatorio | R03.4 |
| Hacer `println!` dentro de la función es «devolver» el valor | R03.4 (respuesta incorrecta conocida) |
| La función cambia la variable de quien la llama | R03.5 |
| Hay que definir la función antes de usarla | Ejemplo del plan del Jefe (compila) |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0308 | ``expected `u32`, found `()` `` con ``implicitly returns `()` as its body has no tail or `return` expression `` y `help: remove this semicolon to return this value` | `;` al final de la expresión de retorno |
| E0061 | `this function takes 2 arguments but 1 argument was supplied` con ``argument #2 of type `u32` is missing `` | Falta un argumento |
| Sin código | ``expected one of `:`, `@`, or `\|`, found `)` `` con `help: if this is a parameter name, give it a type` | Parámetro sin tipo |
| Sin código | ``expected expression, found `let` statement `` | `let x = (let y = 6);` (el ejemplo del Libro) |

**Lámina L03: «El taller de la calle de los Oficios».**

1. La función es un **taller** con una ventanilla de entrada por parámetro (rótulo `botin: u32`) y un
   mostrador de salida con el tipo de retorno (`-> u32`).
2. Al llamarla, se pone una **bandeja nueva** encima de las demás y una **fotocopia** del valor
   entra por la ventanilla. El casillero original sigue en la bandeja de `main`.
3. La última línea **sin `;`** deja su resultado en el mostrador y llega a quien llamó.
4. Si la última línea lleva `;`, en el mostrador aparece una **caja vacía** `()`. El Escribano
   compara su forma con el rótulo `-> u32`: no encaja, y su ficha E0308 señala el `;`.
5. Al terminar, la bandeja del taller se retira; el casillero de `main` sigue con su valor.

**Caja del distrito `J03`: «Las herramientas del cerrajero».**

- **Web:** ordenar las líneas de tres funciones, con dos líneas trampa (una con `;` final y otra sin
  tipo en el parámetro), y predecir el resultado de llamarlas.
- **Escritorio:** escribir `parte_de_cada_uno`, `lo_que_sobra` y `bonus`, con pruebas ocultas.
- **Al abrirla:** pestillo 3, la insignia «Lo último, sin punto y coma» y el banco de trabajo del
  taller con la etapa 04.

#### Rueda de ejemplo: R03.4 «El triple» (rellenar el hueco, N2, C03.3 y C03.5)

Completa la función para que el programa imprima `42`.

```text
fn triple(n: u32) ▢▢▢▢▢ {
    ▢▢▢▢▢
}

fn main() {
    println!("{}", triple(14));
}
```

**Respuestas aceptadas.** Hueco 1: `-> u32`. Hueco 2: `n * 3`, `3 * n`, `return n * 3;` o
`return n * 3`. El programa completo, verificado, imprime `42`:

```rust
fn triple(n: u32) -> u32 {
    n * 3
}

fn main() {
    println!("{}", triple(14));
}
```

**Respuestas incorrectas conocidas**, cada una con su feedback:

| Respuesta | Por qué tienta | Qué responde el juego |
|---|---|---|
| `n * 3;` en el hueco 2 | Todas las líneas «normales» llevan `;` | Enseña la ficha real (abajo): «Con el `;`, la última línea ya no entrega nada: sale una caja vacía `()`.» |
| `: u32` en el hueco 1 | Ha visto `: u32` en los parámetros | «Los dos puntos anuncian el tipo de lo que **entra**; lo que **sale** se anuncia con la flecha `->`.» |
| `println!("{}", n * 3)` en el hueco 2 | Ver el número en pantalla parece «devolverlo» | «Imprimir no es devolver: `main` necesita recibir el número para imprimirlo él.» |

```text
error[E0308]: mismatched types
 --> src/main.rs:1:22
  |
1 | fn triple(n: u32) -> u32 {
  |    ------            ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     n * 3;
  |          - help: remove this semicolon to return this value
```

**Explicación.** En Rust, la última expresión **sin `;`** de una función es lo que devuelve, y la
flecha `->` anuncia de qué tipo es. `return` existe para salir antes, pero no hace falta al final.

**Pistas.**

1. *Estetoscopio:* «Hueco 1: ¿cómo anuncia una función lo que entrega? Hueco 2: va una expresión,
   ¿con o sin `;`?»
2. *Rayos X:* la lámina L03 muestra el mostrador de salida esperando un `u32` y el `14` entrando por
   la ventanilla.
3. *Chuleta:*

```rust
// La flecha anuncia lo que sale por el mostrador.
fn parte(botin: u32, ladrones: u32) -> u32 {
    botin / ladrones // sin punto y coma: esto es lo que se entrega
}

fn main() {
    println!("{}", parte(90, 3));
}
```

Imprime `30`.

[Detalle: temario, capítulo 3](plan/secciones/pedagogia-temario.md#37-capítulo-3-calle-de-los-oficios-funciones)
y [retos](plan/secciones/pedagogia-temario.md#53-capítulo-3-funciones)

### 2.7.4 Parada 4: Cocheras del Tranvía (control de flujo)

Un depósito de tranvías con agujas de desvío, una vía circular y palancas de freno. En la garita del
vigilante se programa, por fin, el juego de adivinar que se jugó en la Estación del Norte.

| Libro | Etapas | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 3.5 Flujo de control y 2 (el juego de adivinar, ahora programado) | `etapa02_primera_caja` (`if`) y `etapa03_alarma` (`loop`, `break`) | 10 | 35 | 1,5 h | L04 | Paradas 1 a 3 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Escribir `if`, `else if` y `else` con condiciones `bool`, combinadas con `&&`, `\|\|` y `!` | 3 de 3 huecos |
| 2 | Usar `if` como expresión (mismo tipo en las dos ramas, `else` obligatorio) | Arreglas E0308 y E0317 |
| 3 | Predecir cuántas vueltas da un `for` con `..`, `..=` y `.rev()` | 3 de 3 |
| 4 | Usar `loop` con `break valor`, `while` y `continue` | 2 de 2 predicciones |
| 5 | Salir de bucles anidados con etiquetas | 1 de 1 |
| 6 | Combinarlo todo en el juego de adivinar el número, incluido anotar el tipo de `parse` y arreglar E0284 con `expect("...")` | Caja del distrito o etapa 03 del taller |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C04.1 | `if`, `else if`, `else`; la condición debe ser `bool` |
| C04.2 | Comparaciones (`==`, `!=`, `<`, `>=`...) y lógica (`&&`, `\|\|`, `!`) |
| C04.3 | `if` como expresión |
| C04.4 | `loop` y `break` (con valor) |
| C04.5 | `while` |
| C04.6 | `for` con rangos `a..b` (sin `b`), `a..=b` (con `b`) y `.rev()` |
| C04.7 | `for` sobre arrays |
| C04.8 | `continue` |
| C04.9 | Etiquetas de bucle (`'pasillos:`) |
| C04.10 | Integración: el juego de adivinar |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| Un número sirve como condición (`if alarmas`), como en otros lenguajes | R04.2 |
| `1..4` incluye el 4 | R04.1 y R04.6 |
| `if` sin `else` devuelve algo | R04.4, segunda parte (E0317) |
| `break` termina el programa; `continue` sale del bucle | R04.5 |
| Las ramas de un `if` pueden dar tipos distintos | R04.4 |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0308 | `mismatched types` (``expected `bool`, found `u32` ``) | `if alarmas {` con un número |
| E0308 | `` `if` and `else` have incompatible types `` | Una rama da texto y otra un número |
| E0317 | `` `if` may be missing an `else` clause `` con la nota `` `if` expressions without `else` evaluate to `()` `` | `let rango = if botin > 100 { "Carterista" };` |
| E0277 | `` `{integer}` is not an iterator `` | `for i in 5` |

**Lámina L04: «Las cocheras del tranvía».** Sin memoria: se dibuja como un recorrido con tabla de
traza.

1. El programa es un **tranvía** que avanza parada a parada: cada parada es una línea.
2. `if` es la **aguja de desvío** con un semáforo que solo entiende verde o rojo (`true` o `false`).
   Si recibe un número, el semáforo se queda gris y llega la ficha E0308.
3. `loop` es la **vía circular**; `break`, la **palanca de freno**; `break valor` deja un paquete en
   el andén, que es el valor del `loop`.
4. `for intento in 1..4`: el tranvía para en 1, 2 y 3; la parada 4 se ve punteada con el cartel «no
   incluida». Con `1..=4`, la 4 se ve normal.
5. `continue`: el tranvía se salta el resto de esa vuelta y vuelve al principio del circuito.

**Caja del distrito `J04`: «La ronda del vigilante».** Para cada piso del 1 al 15: si es múltiplo
de 3 y de 5, `cámara y guardia`; si solo de 3, `cámara`; si solo de 5, `guardia`; si no, el número
(el clásico *FizzBuzz*).

- **Web:** ordenar las líneas de la ronda (con un `1..15` trampa que deja fuera el piso 15) y
  predecir qué se imprime en los pisos 9, 10 y 15.
- **Escritorio:** escribir el programa completo; se compara la salida exacta de 15 líneas. El fallo
  típico que el validador explica: poner primero `piso % 3 == 0`, con lo que el 15 imprime `cámara`
  porque gana la primera condición que se cumple.
- **Al abrirla:** pestillo 4, la insignia «La palanca de freno» y el encargo de la etapa 03 (la
  alarma) en el taller.

#### Rueda de ejemplo: R04.6 «La cuenta atrás» (ordenar líneas, N2, C04.6)

Ordena las líneas para que el programa imprima `3...`, `2...`, `1...` y el mensaje final. Sobran dos.

Líneas disponibles, desordenadas: `println!("{segundos}...");`, `}`, `fn main() {`,
`for segundos in 3..1 {`, `println!("¡BUM! La puerta está abierta.");`, `}`,
`for segundos in (1..3).rev() {`, `for segundos in (1..=3).rev() {`.

**Respuesta** (verificada):

```rust
fn main() {
    for segundos in (1..=3).rev() {
        println!("{segundos}...");
    }
    println!("¡BUM! La puerta está abierta.");
}
```

```text
3...
2...
1...
¡BUM! La puerta está abierta.
```

| Línea trampa | Por qué tienta | Qué pasa de verdad (verificado) |
|---|---|---|
| `for segundos in 3..1 {` | Parece natural contar «de 3 a 1» | El rango está vacío: compila, no avisa y solo imprime el mensaje final |
| `for segundos in (1..3).rev() {` | Se parece a la buena | Imprime `2...` y `1...`: el 3 no está incluido |

**Explicación.** Para contar hacia atrás se da la vuelta a un rango normal con `.rev()`. Y para que
el 3 entre, el rango tiene que ser `1..=3`: con `..` el último número se queda fuera.

**Pistas.**

1. *Estetoscopio:* «Empieza por la firma de `main` y piensa: ¿el rango tiene que incluir el 3?»
2. *Rayos X:* fija la primera línea (`fn main() {`) y la última (`}`).
3. *Chuleta:* otro programa con la misma estructura, ordenado.

```rust
fn main() {
    // «..=» incluye el último número; «.rev()» recorre el rango al revés.
    for planta in (10..=12).rev() {
        println!("Planta {planta}");
    }
}
```

Imprime `Planta 12`, `Planta 11` y `Planta 10`.

[Detalle: temario, capítulo 4](plan/secciones/pedagogia-temario.md#38-capítulo-4-cocheras-del-tranvía-control-de-flujo)
y [retos](plan/secciones/pedagogia-temario.md#54-capítulo-4-control-de-flujo)

### 2.7.5 Parada 5: El Puerto (propiedad)

Es la parada que distingue a Rust de los demás lenguajes. En la consigna del muelle, cada taquilla
tiene una sola llave patentada. Aquí se estrena **la lámina estrella, la consigna del puerto**, que
vuelve en las paradas 6, 10 y 13, y el minijuego M1 «Carga del furgón». Es, con la 6 y la 13, una de
las tres paradas de más riesgo para quien empieza: por eso tiene los pares de contraste más
cuidados.

| Libro | Etapa | Llaves | Retos | Duración | Láminas | Requisitos |
|---|---|---|---|---|---|---|
| 4.1 ¿Qué es el *ownership*? | `etapa07_struct_caja` (dar y prestar la caja) | 9 | 40 | 2 h | L05, L06, L07 y M1 | Paradas 1 a 4 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Explicar con la lámina qué vive solo en el mostrador (pila: `i32`, `bool`, `char`) y qué tiene además datos en la consigna (montículo: `String`, `Vec`) | Clasificas 6 tipos |
| 2 | Enunciar las tres reglas: cada valor tiene un dueño; solo uno a la vez; cuando el dueño sale de su ámbito, el valor se libera | Ordenas y completas las reglas |
| 3 | Predecir si una asignación o una llamada **mueve** o **copia**, y señalar la línea donde se mueve | 4 de 5 |
| 4 | Usar `.clone()` a conciencia y explicar su coste | Opción múltiple con la pregunta del porqué |
| 5 | Señalar dónde se libera la memoria (*drop*) | Señalas la llave de cierre correcta en 2 de 2 |
| 6 | Arreglar E0382 de dos maneras: clonando o devolviendo la propiedad | Caja del distrito `J05` |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C05.1 | Pila (el mostrador con bandejas) y montículo (la consigna del puerto), a nivel intuitivo |
| C05.2 | `String` (en la consigna, puede crecer) frente a un literal `"..."` (fijo, dentro del programa) |
| C05.3 | Las tres reglas de la propiedad |
| C05.4 | Mover al asignar (`let b = a;`) |
| C05.5 | Mover al pasar a una función y al devolver |
| C05.6 | Tipos `Copy` (enteros, `bool`, `char`, tuplas de ellos): se copian solos |
| C05.7 | `.clone()`: copia completa, explícita y con coste |
| C05.8 | Liberación (*drop*) al final del ámbito, en orden inverso |
| C05.9 | Devolver la propiedad (también con tuplas) |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| Asignar siempre copia todo | R05.1 |
| Mover copia los datos de la consigna y borra los viejos | Lámina: solo viaja la llave (su chapa: dirección, longitud y capacidad); un destello muestra que la taquilla no se toca |
| Tras moverla, la variable queda como un texto vacío | R05.1: no se puede ni leer, lo impide el compilador |
| Los enteros también se mueven | R05.2, presentado justo después de R05.1 |
| La memoria se libera al acabar el programa | R05.5 |
| `clone()` es siempre malo, o siempre la solución | R05.4 y la caja del distrito |
| `String` y `&str` son lo mismo | Plan del Jefe; se retoma en la sala B del Archivo |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0382 | ``borrow of moved value: `plano` `` con ``move occurs because `plano` has type `String`, which does not implement the `Copy` trait ``, `value moved here`, `value borrowed here after move` y `help: consider cloning the value if the performance cost is acceptable` | Usar después de mover por asignación |
| E0382 | Igual, con ``note: consider changing this parameter type in function `esconder` to borrow instead if owning the value isn't necessary `` | Usar después de pasar a una función |
| E0382 | ``use of moved value: `carga` `` | Pasar dos veces el mismo `String` a funciones que se lo quedan |
| E0425 | ``cannot find value `b` in this scope `` con ``help: the binding `b` is available in a different scope in the same function `` | Usar una variable fuera de su bloque |

**Lámina L05 a L07: «La consigna del puerto».** Tres columnas: el código con la línea actual, el
**mostrador con bandejas** (la pila) y la **consigna** (el montículo), con el rótulo fijo «los
números de taquilla son de ejemplo».

1. `let plano = String::from("Banco Central, planta 2");`: en la bandeja de `main` aparece el
   casillero `plano` con una **llave patentada**; su chapa lleva la taquilla (dirección), lo ocupado
   (23) y la capacidad (23). En la consigna, la taquilla se llena con las letras.
2. `let copia = plano;`: la llave **viaja** a `copia`. `plano` queda con el **gancho vacío** y el
   sello **Movido**. Un destello breve muestra que la taquilla sigue igual.
3. `println!("{plano}");`: Ferro busca la llave de `plano` y no la encuentra. El Escribano entrega la
   ficha E0382, con hilos finos hacia sus tres anotaciones reales.
4. Con `.clone()`: **encargar una taquilla gemela**: taquilla nueva con las mismas letras, su propia
   llave y un relojito con los bytes: «esto cuesta». La llave de `plano` no se duplica.
5. Con enteros: **fotocopia** en la bandeja, sin llave ni consigna. «Los tipos `Copy` se copian
   solos.» No es por ser pequeños: un formulario propio solo con números se mueve, salvo que lo
   pidas con `#[derive(Clone, Copy)]` (lo verás en la Jefatura).
6. Al cerrar una `}`, los casilleros de ese bloque se apagan **en orden inverso** y los que tenían
   llave vacían su taquilla; si es la `}` de la función, además se retira la bandeja. Uno con el
   gancho vacío no vacía nada: por eso no hay doble liberación.
7. Al llamar a una función, la llave viaja a la bandeja nueva; si nadie la devuelve, la taquilla se
   vacía cuando esa bandeja se retira.

**Caja del distrito `J05`: «El contrabando del muelle».**

- **Web:** traza de propiedad de un programa de 12 líneas (marcar en cada línea si `carga` está viva,
  movida o liberada) y elegir las dos correcciones válidas de cuatro propuestas.
- **Escritorio:** arreglar el programa **sin duplicar el texto**, devolviendo la propiedad con una
  tupla. La firma de la función está fijada y tiene que devolver `(String, ...)`: lo comprueba una
  prueba oculta. Además, el validador recorre las fichas del *lexer* (el analizador que corta el
  código en palabras y signos) y rechaza los duplicadores aplicados a `carga` (`clone`, `to_string`,
  `to_owned`, `String::from`, `format!`), que encargan una taquilla gemela en vez de devolver la
  llave; si aparece uno, pide otra solución.
- **Al abrirla:** pestillo 5, la insignia «Una llave, un dueño» y la lámina de la consigna como
  herramienta del taller (cualquier fragmento de las paradas 5 y 6 se puede ver paso a paso).

#### Rueda de ejemplo: R05.1 «El plano que cambió de manos» (¿Compila?, N2, C05.3 y C05.4)

```rust
fn main() {
    let plano = String::from("Banco Central, planta 2");
    let copia = plano;
    println!("{plano}");
}
```

**Respuesta:** no compila. El `String` se **movió** de `plano` a `copia`.

```text
error[E0382]: borrow of moved value: `plano`
 --> src/main.rs:4:16
  |
2 |     let plano = String::from("Banco Central, planta 2");
  |         ----- move occurs because `plano` has type `String`, which does not implement the `Copy` trait
3 |     let copia = plano;
  |                 ----- value moved here
4 |     println!("{plano}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let copia = plano.clone();
  |                      ++++++++

warning: unused variable: `copia`
 --> src/main.rs:3:9
  |
3 |     let copia = plano;
  |         ^^^^^ help: if this is intentional, prefix it with an underscore: `_copia`
  |
  = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default
```

| Opción incorrecta | Por qué tienta | Qué responde el juego |
|---|---|---|
| Compila e imprime el plano | Así funciona con números (R01.1) y en casi todos los lenguajes | «Tiene sentido: con un número pasaría eso, porque los números se fotocopian. Un `String` no: entrega su llave.» |
| Compila e imprime una línea vacía | Cree que mover deja un texto vacío | «No queda un texto vacío: no queda nada que leer, y el Escribano no deja intentarlo.» |
| No compila porque `copia` no se usa | Ve la nota al margen real `unused variable: copia` | «Eso es un **aviso** (triángulo amarillo): no impide compilar. El error es otro.» |

**Pregunta del porqué** (sale porque es la primera rueda del concepto): «Conforme. Dígame por qué.»
1) «Un valor solo tiene un dueño: la llave pasó a `copia`» (la buena); 2) «`let copia = plano;`
borra el texto de la consigna»; 3) «Los `String` no se pueden asignar a otra variable».

**Explicación.** Un `String` guarda sus letras en la consigna. `let copia = plano;` no copia las
letras: entrega la **llave** (la propiedad) a `copia`. Un valor solo tiene un dueño, así que `plano`
ya no puede usarse. Fíjate además en la nota al margen: Rust también avisa de lo que no usas.

**Par de contraste: R05.2 «Los números se fotocopian».** La siguiente rueda es el mismo código con
un entero: `let codigo = 4092; let copia = codigo; println!("{codigo} {copia}");` **compila** e
imprime `4092 4092`. El distractor «No compila: `codigo` se movió» atrapa a quien acaba de
sobregeneralizar la regla. Los enteros son `Copy`: se fotocopian. No es por ser pequeños ni por
vivir en el mostrador: en la Jefatura (parada 7) un formulario solo con números se moverá igual que
un `String`.

**Pistas.**

1. *Estetoscopio:* «¿Cuántos dueños puede tener un valor a la vez? ¿Qué le pasa a un `String` cuando
   lo asignas a otra variable?»
2. *Rayos X:* resalta las líneas 3 y 4; la lámina L07 se para justo antes de la línea 4, con el
   gancho vacío de `plano` a la vista.
3. *Chuleta:*

```rust
fn main() {
    let lista = vec![3, 1, 4];
    let maleta = lista; // la llave pasa a «maleta»; «lista» queda con el gancho vacío
    println!("{maleta:?}"); // se usa al dueño nuevo: compila
}
```

Imprime `[3, 1, 4]`.

[Detalle: temario, capítulo 5](plan/secciones/pedagogia-temario.md#39-capítulo-5-el-puerto-propiedad-ownership)
y [retos](plan/secciones/pedagogia-temario.md#55-capítulo-5-propiedad)

### 2.7.6 Parada 6, sala A: Archivo Municipal, «Ventanillas de consulta» (referencias y préstamos)

El Archivo Municipal tiene dos salas y **un solo pestillo**. En la sala «Ventanillas de consulta»
(`p06a`) nadie se lleva los expedientes: se consultan con un **pase de visita** o se corrigen con un
**pase de obra**. El contador se lleva por sala («Ventanillas de consulta: caja 2 de 4») y hay una
caja blindada mixta para todo el distrito. Aquí se estrena el minijuego M2 «El reparto de llaves».

| Libro | Etapa | Llaves | Retos | Duración | Láminas | Requisitos |
|---|---|---|---|---|---|---|
| 4.2 Referencias y préstamos | `etapa07_struct_caja` | 7 | 40 | 2 h | L08, L10 (básica) y M2 | Parada 5 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Crear `&` y `&mut` y pasarlos a funciones con firma y llamada coherentes | 3 de 3 huecos |
| 2 | Enunciar la regla: **o muchos lectores o un solo escritor**, y las referencias siempre deben ser válidas | Opción múltiple |
| 3 | Predecir si un fragmento compila sabiendo que un préstamo dura **hasta su último uso** | 4 de 5 en «¿Compila?» |
| 4 | Usar `*` para modificar a través de `&mut` | Arreglas E0368 |
| 5 | Diagnosticar E0596, E0499, E0502 y E0106 | Emparejas 4 errores con su causa |
| 6 | Elegir entre mover, prestar para leer o prestar para escribir al diseñar una función | Eliges la firma en 3 de 3 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C06.1 | Referencia `&`: préstamo de lectura (pase de visita) |
| C06.2 | `&mut`: préstamo de escritura (pase de obra); la variable debe ser `mut` |
| C06.3 | Regla: muchos `&` **o** un `&mut`, nunca a la vez |
| C06.4 | Un préstamo dura hasta su último uso (*non-lexical lifetimes*) |
| C06.5 | Desreferenciar con `*` |
| C06.6 | No existen referencias colgantes: no se devuelve una referencia a algo local |
| C06.7 | Diseñar firmas: `T`, `&T` o `&mut T` |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| `&` hace una copia | Lámina: el pase de visita mira la taquilla original |
| Para `&mut x` no hace falta que `x` sea `mut` | R06.6 |
| Un préstamo dura hasta el final del bloque | R06.3 (compila) frente a R06.4 (no compila) |
| Se puede modificar a través de `&` | R06.1 |
| Se puede devolver una referencia a una variable local | R06.5 |
| El comprobador de préstamos es arbitrario | Las cintas de tiempo: siempre la misma regla, visible |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0596 | ``cannot borrow `*sobre` as mutable, as it is behind a `&` reference `` | Modificar a través de `&` |
| E0596 | ``cannot borrow `mochila` as mutable, as it is not declared as mutable `` | `&mut` sobre una variable sin `mut` |
| E0499 | ``cannot borrow `plano` as mutable more than once at a time `` | Dos `&mut` vivos |
| E0502 | ``cannot borrow `plano` as mutable because it is also borrowed as immutable `` | `&` y `&mut` vivos a la vez |
| E0106 | `missing lifetime specifier` con `help: instead, you are more likely to want to return an owned value` | Devolver un `&String` creado dentro |
| E0368 | ``binary assignment operation `+=` cannot be applied to type `&mut {integer}` `` | Olvidar el `*` |

**Lámina L08 (y L10 básica): «Las ventanillas de consulta».**

1. `let vistazo = &plano;`: aparece un **pase de visita** (ojo, contorno discontinuo) que mira la
   taquilla por la ventanilla. `plano` conserva su llave: sigue siendo la dueña.
2. En el margen del código aparecen las **cintas de tiempo**: una por llave (de su `let` a su `}`) y
   una por pase (desde que se crea hasta su **último uso**).
3. Varias cintas de pases de visita pueden solaparse sin problema.
4. Un **pase de obra** (llave inglesa, contorno doble) es único: si su cinta se solapa con otra cinta
   de pase, la zona de solape se marca con trama y el Escribano entrega E0502 (o E0499 si son dos
   pases de obra), con sus anotaciones reales ancladas a las líneas.
5. R06.3 frente a R06.4: el mismo código con una línea cambiada de sitio. En uno, la cinta del pase
   de visita termina antes de que empiece la del pase de obra; en el otro, se estira y se solapan.
   Es la imagen que resume la sala.
6. Referencia colgante: la función intenta devolver un pase de una taquilla que se vaciará al
   retirar su bandeja. El Escribano para en la firma: `-> &String` no dice de quién es el pase
   (E0106). Si se inventara una cinta con `'static`, vería el pase colgante (E0515, ``cannot return
   reference to local variable``) [verificado con `rustc` 1.100]. En los dos casos lo rechaza
   **antes** de que el programa exista.

**Caja de la sala `J06`: «El pase de obra»** (no retira el pestillo).

- **Web:** reordenar 8 líneas para que el programa compile e imprima una salida dada, viendo en vivo
  las cintas de tiempo de cada orden que se prueba.
- **Escritorio:** escribir `anadir_herramienta(mochila: &mut String, herramienta: &str)` y
  `cuantas_herramientas(mochila: &String) -> usize`, con pruebas ocultas.
- **Al abrirla:** se abre la «Sala de recortes».

#### Rueda de ejemplo: R06.3 y R06.4, «Mirar y luego escribir» frente a «Mirar mientras otro escribe» (¿Compila?, N3, C06.3 y C06.4)

Estas dos ruedas van **siempre seguidas**: es el par de contraste de la parada. Primero, R06.3:

```rust
fn main() {
    let mut plano = String::from("sótano");
    let vistazo = &plano;
    println!("Miro: {vistazo}");
    let lapiz = &mut plano;
    lapiz.push_str(" con túnel");
    println!("{plano}");
}
```

**Respuesta:** **compila** e imprime `Miro: sótano` y `sótano con túnel`. El distractor principal,
«No compila: hay un `&` y un `&mut` del mismo `String` en el mismo bloque», atrapa a quien aprendió
la regla pero cree que un préstamo dura hasta el final del bloque. `vistazo` se usa por última vez
en la línea 4 y el pase de obra empieza en la 5: las cintas no se solapan.

Después, R06.4: «El mismo código con **una línea cambiada de sitio**. ¿Compila ahora?»

```rust
fn main() {
    let mut plano = String::from("sótano");
    let vistazo = &plano;
    let lapiz = &mut plano;
    lapiz.push_str(" con túnel");
    println!("Miro: {vistazo}");
    println!("{plano}");
}
```

**Respuesta:** no compila, porque `vistazo` sigue vivo (se usa en la línea 6) mientras `lapiz`
escribe. (La línea 7 es la misma que en R06.3: así la única diferencia entre los dos programas es
la línea que cambia de sitio. El error es idéntico con ella o sin ella [verificado con `rustc`
1.100].)

```text
error[E0502]: cannot borrow `plano` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:17
  |
3 |     let vistazo = &plano;
  |                   ------ immutable borrow occurs here
4 |     let lapiz = &mut plano;
  |                 ^^^^^^^^^^ mutable borrow occurs here
5 |     lapiz.push_str(" con túnel");
6 |     println!("Miro: {vistazo}");
  |                      ------- immutable borrow later used here
```

| Opción incorrecta (R06.4) | Por qué tienta |
|---|---|
| Compila, igual que la anterior | Ve el mismo código y no mira dónde termina cada préstamo |
| No compila: falta `mut` en `lapiz` | Confunde la variable que guarda el pase con el valor prestado |
| No compila: `push_str` no existe para `String` | Desconfía de un método que aún no ha usado mucho |

**Explicación.** Si estuviera permitido, `vistazo` podría leer un texto que está cambiando. La
diferencia entre los dos programas es **dónde termina** un préstamo: en su último uso, no al final
del bloque.

**Pistas.**

1. *Estetoscopio:* «O muchos lectores, o un solo escritor. ¿Hasta qué línea vive el pase de
   `vistazo`?»
2. *Rayos X:* resalta las líneas 3, 4 y 6 y abre la lámina L08 parada en la línea 3, con la cinta
   de `vistazo` abierta: «¿hasta dónde llega?». No dibuja la cinta entera ni el solape, que son la
   respuesta: aparecen después de responder (6.9.7).
3. *Chuleta:* un caso parecido que compila porque el pase de visita termina a tiempo.

```rust
fn main() {
    let mut lista = vec![1, 2];
    let primero = &lista[0];
    println!("Primero: {primero}"); // último uso del pase de visita
    lista.push(3); // ahora nadie mira: el pase de obra puede entrar
    println!("{lista:?}");
}
```

Imprime `Primero: 1` y `[1, 2, 3]`.

[Detalle: temario, capítulo 6](plan/secciones/pedagogia-temario.md#310-capítulo-6-el-archivo-municipal-i-referencias-y-préstamos)
y [retos](plan/secciones/pedagogia-temario.md#56-capítulo-6-referencias-y-préstamos)

### 2.7.7 Parada 6, sala B: Archivo Municipal, «Sala de recortes» (*slices* y texto)

Mesas de recortes de prensa, tijeras y teletipo. Un recorte es un trozo de algo más grande que
sigue perteneciendo al periódico: justo lo que es un *slice*. Esta sala es especialmente importante
para quien escribe en español, porque las tildes y la eñe ocupan dos bytes.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 4.3 El tipo *slice* (y avance de 8.2, texto en UTF-8) | `etapa04_pistas` (`texto_a_digitos(&texto)` recibe un `&str`) | 7 | 30 | 1,5 h | L09 | Sala A |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Tomar trozos con `[a..b]`, `[..b]`, `[a..]` y `[..]` de textos y arrays | 3 de 3 predicciones |
| 2 | Explicar que `&str` es un trozo prestado de texto y que los literales son `&str` | Opción múltiple |
| 3 | Preferir `&str` en los parámetros y arreglar el E0308 de `&String` frente a `&str` | Arreglas R07.5 |
| 4 | Predecir el pánico al cortar por la mitad de una letra con tilde o eñe | R07.4 |
| 5 | Explicar por qué no se puede hacer `texto[0]` | R07.2 |
| 6 | Explicar que un *slice* es un préstamo y bloquea modificar el original | R07.3 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C07.1 | Rangos de *slice*: `[a..b]`, `[..b]`, `[a..]`, `[..]` |
| C07.2 | `&str` como trozo de un `String`; los literales son `&str` |
| C07.3 | Parámetros `&str`: aceptan `&String` y literales |
| C07.4 | UTF-8: los índices son **bytes**; `á`, `é`, `ñ`, `Ñ` ocupan 2 |
| C07.5 | Un `String` no se indexa con `[i]` |
| C07.6 | *Slices* de arrays y vectores: `&[T]` |
| C07.7 | Un *slice* es un préstamo |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| Un *slice* copia el texto | Lámina: es una ventanilla sobre la cinta original |
| `[0..3]` incluye la posición 3 | R07.1 |
| Los índices cuentan letras | R07.4 y R07.3 (`"cámara"` ocupa 7 bytes) |
| `texto[0]` da la primera letra | R07.2 |
| Un literal `"..."` es un `String` | R07.5 |

**Errores de `rustc` y pánicos que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0277 | ``the type `str` cannot be indexed by `{integer}` `` | `clave[0]` |
| E0502 | ``cannot borrow `nota` as mutable because it is also borrowed as immutable `` | `nota.clear()` con un recorte vivo |
| E0308 | ``expected `&String`, found `&str` `` | Pasar un literal a `fn gritar(texto: &String)` |
| Pánico | ``end byte index 1 is not a char boundary; it is inside 'Ñ' (bytes 0..2 of string)`` | `&apodo[0..1]` con `"Ñata"` |

**Lámina L09: «La ventanilla que enmarca un tramo».**

1. El `String` es una **cinta de teletipo** guardada en la consigna; cada casilla es un byte con su
   número de posición encima.
2. Las letras con tilde y la eñe ocupan **dos casillas unidas por una grapa de latón**: `"cámara"`
   ocupa 7.
3. Un *slice* es una **ventanilla** que enmarca desde `a` hasta antes de `b`: borde izquierdo
   continuo y borde derecho punteado (extremo no incluido).
4. `&apodo[0..1]` sobre `"Ñata"`: la ventanilla cortaría entre las dos casillas de la `Ñ`; la grapa
   salta y llega la inspectora con su linterna.
5. La ventanilla es un pase de visita: si se intenta `clear()` mientras se sigue usando, vuelven las
   cintas de tiempo y la ficha E0502.
6. Los literales `"..."` son **rótulos pintados en la pared** del programa, fuera de la consigna.

**Caja del distrito `J07`: «El último tramo».**

- **Web:** completar con huecos la función `ultima_palabra` (un recorrido de bytes hacia atrás) y
  predecir su resultado con `"cámara acorazada"`, `"botín"` y `""`.
- **Escritorio:** escribir `ultima_palabra(texto: &str) -> &str` que funcione con tildes y eñes.
- **Al abrirla:** se retira el pestillo 6 y llega la insignia «Pase de visita» (terminar el Archivo
  Municipal).

#### Rueda de ejemplo: R07.5 «Gritar órdenes» (arreglar el error, N3, C07.2 y C07.3)

Este programa no compila. Arréglalo cambiando solo la zona marcada (la firma de `gritar`) para que
funcionen las dos llamadas.

```rust
fn gritar(texto: &String) {
    println!("¡{texto}!");
}

fn main() {
    let orden = String::from("todos al suelo");
    gritar(&orden);
    gritar("manos arriba");
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:8:12
  |
8 |     gritar("manos arriba");
  |     ------ ^^^^^^^^^^^^^^ expected `&String`, found `&str`
  |     |
  |     arguments to this function are incorrect
  |
  = note: expected reference `&String`
             found reference `&'static str`
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn gritar(texto: &String) {
  |    ^^^^^^ --------------
```

**Arreglo esperado:** `fn gritar(texto: &str)`. Con él, el programa imprime `¡todos al suelo!` y
`¡manos arriba!`.

| Arreglo propuesto | Resultado | Qué responde el juego |
|---|---|---|
| `texto: &str` | Acierto | «Un `&String` se convierte solo en `&str` (Rust lo hace por ti), pero no al revés. Por eso los parámetros de texto deberían ser `&str`.» |
| `texto: String` | Fallo | «Así `gritar` se queda con la llave del texto: la primera llamada daría otro error, porque `&orden` es un préstamo, no una entrega.» |
| `texto: &mut String` | Fallo | «Un pase de obra es para cambiar el texto, y además un literal no se puede prestar así.» |

Cambiar la llamada de la línea 8 queda fuera de la zona marcada, así que no se acepta como
respuesta. La explicación lo menciona como alternativa: «También compilaría dejar la firma y llamar
`gritar(&String::from("manos arriba"))` [verificado], pero crea un `String` en la consigna solo
para prestarlo».

**Pistas.**

1. *Estetoscopio:* lectura guiada de la ficha: «La primera línea dice que los tipos no encajan. ¿Qué
   tipo tiene un literal `"..."`? Lo dice la nota: `&'static str`.»
2. *Rayos X:* señala la línea 1 (la que hay que cambiar) y la línea 8 (donde se queja el Escribano).
3. *Chuleta:* el mismo arreglo aplicado a otra función.

```rust
// «&str» acepta un «&String» prestado y también un literal.
fn bytes(texto: &str) -> usize {
    texto.len()
}

fn main() {
    let nota = String::from("plan");
    println!("{} {}", bytes(&nota), bytes("túnel"));
}
```

Imprime `4 6`: «túnel» tiene 5 letras pero 6 bytes, porque la `ú` ocupa dos.

**Rueda breve: R07.4 «La eñe partida»** (predecir qué pasa, N3, C07.4). El programa
`let apodo = String::from("Ñata"); let inicial = &apodo[0..1];` **compila, pero se detiene al
ejecutar**:

```text
thread 'main' (28008) panicked at src/main.rs:3:25:
end byte index 1 is not a char boundary; it is inside 'Ñ' (bytes 0..2 of string)
```

Tientan «Imprime `Ñ`» (cree que los índices cuentan letras), «No compila» (el Escribano no puede
saberlo: depende del contenido del texto) e «Imprime un símbolo raro» (Rust prefiere detenerse).
Para tomar la primera **letra**: `apodo.chars().next()`.

[Detalle: temario, capítulo 7](plan/secciones/pedagogia-temario.md#311-capítulo-7-el-archivo-municipal-ii-slices-y-texto)
y [retos](plan/secciones/pedagogia-temario.md#57-capítulo-7-slices-y-texto)

### 2.7.8 Parada 7: La Jefatura (*structs* y métodos)

La comisaría central y su sala de fichas: formularios en blanco y fichas rellenas. Aquí el Escribano
llama «maestro» al Jefe, la primera pista del giro final.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 5 (definir e instanciar, ejemplo, sintaxis de métodos) | `etapa07_struct_caja` | 8 | 35 | 1,5 h | L11 | Paradas 5 y 6 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Definir un `struct` y crear instancias con todos sus campos (y la abreviatura de campos) | Arreglas E0063 |
| 2 | Leer y modificar campos sabiendo que `mut` se aplica a la instancia entera | Arreglas E0594 |
| 3 | Mostrar un `struct` con `#[derive(Debug)]` y `{:?}` o `{:#?}` | Arreglas el E0277 de `Display` |
| 4 | Escribir métodos eligiendo `&self`, `&mut self` o `self`, y justificarlo | 3 de 3 en «elegir la firma» |
| 5 | Escribir funciones asociadas (`nueva`) y llamarlas con `::` | Arreglas E0599 |
| 6 | Predecir el movimiento parcial con la sintaxis de actualización `..otro` | R08.5 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C08.1 | Definir un `struct` y crear instancias |
| C08.2 | Acceso y modificación de campos; `mut` en toda la instancia |
| C08.3 | Abreviatura de campos y actualización `..otro` (mueve los campos que no son `Copy`) |
| C08.4 | *Tuple structs* (`struct Botin(u32);`) y *unit structs* (`struct Ganzua;`) |
| C08.5 | `#[derive(Debug)]`, `{:?}` y `{:#?}` |
| C08.6 | `impl` y métodos: `&self`, `&mut self`, `self` |
| C08.7 | Funciones asociadas y `Self` |
| C08.8 | Llamar: `instancia.metodo()` frente a `Tipo::funcion()` |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| Se puede hacer `mut` un solo campo | R08.2 |
| `println!("{}", ...)` sirve para cualquier `struct` | R08.1 |
| `caja.nueva(...)` crea otra caja | R08.6 |
| `..otro` copia todo | R08.5 |
| Un método modifica la instancia aunque reciba `&self` | R08.4, R08.30 |
| Después de llamar a un método, la instancia siempre sigue ahí | R08.8 «Quién se llevó la caja» (el R08.7 del temario): señalar la llamada que se la queda, porque su firma pide `self` |
| Un formulario que solo tiene números se fotocopia al asignarlo (porque «vive en el mostrador» o «es pequeño») | R08.7 «La ficha que no se fotocopia» [nuevo]: ¿Compila? `let otra = caja;` y después `caja.botin`, con `struct Caja { botin: u32, intentos: u32 }`. No compila (E0382): un `struct` propio se mueve aunque solo tenga números. Contraste en la parada 12 con `#[derive(Clone, Copy)]` |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0277 | `` `Ladron` doesn't implement `std::fmt::Display` `` con la nota de usar `{:?}` | `println!("{gato}")` |
| E0594 | ``cannot assign to `caja.intentos`, as `caja` is not declared as mutable `` | Instancia sin `mut` |
| E0594 | ``cannot assign to `self.intentos`, which is behind a `&` reference `` | Método con `&self` que intenta cambiar |
| E0063 | ``missing field `intentos` in initializer of `Caja` `` | Falta un campo |
| E0599 | ``no method named `nueva` found for struct `Caja` in the current scope `` con `this is an associated function, not a method` | Llamar una función asociada con `.` |
| E0382 | ``borrow of partially moved value: `gato` `` | Usar el original tras `..gato` |
| E0382 | ``borrow of moved value: `caja` `` | Usar `caja` tras `let otra = caja;`, aunque `Caja` solo tenga números (R08.7) [verificado con `rustc` 1.100] |

**Lámina L11: «Formularios y fichas de la Jefatura».**

1. La definición del `struct` es un **formulario en blanco**; cada instancia, una **ficha rellena**,
   dueña de sus campos.
2. Sin `mut`, la ficha entera está **sellada con lacre**: escribir en un campo da E0594. Con `mut`, se
   rompe el lacre de toda la ficha a la vez, nunca de un solo campo.
3. Métodos: `&self` es **consultar** la ficha (pase de visita); `&mut self`, **corregirla** (pase de
   obra); `self`, **entregarla** (la llave: el casillero queda con el sello Movido).
4. `Ladron { botin: 0, ..gato }`: el campo `apodo` (un `String`) entrega su llave de la ficha vieja a
   la nueva; en la vieja solo esa línea queda con el sello Movido.
5. `Caja::nueva(3)` es la **ventanilla** que entrega fichas nuevas; `caja.probar(...)`, alguien que
   trabaja **sobre** una ficha que ya existe.

**Caja del distrito `J08`: «La ficha de la caja».**

- **Web:** completar el `impl Caja` eligiendo para cada método `&self`, `&mut self` o `self`, y
  predecir la salida de una secuencia de llamadas.
- **Escritorio:** implementar `Caja::nueva`, `probar` y `agotada`, con pruebas ocultas.
- **Al abrirla:** pestillo 7, la insignia «Ficha bien rellena» y el encargo de la etapa 07.

#### Rueda de ejemplo: R08.4 «¿Lupa, bolígrafo o me lo llevo?» (elegir la firma, N2, C08.6)

Elige para cada método `&self`, `&mut self` o `self`. El código visible es el programa completo,
con tres huecos (`▢`) en las firmas: sin líneas ocultas (2.2.8).

```text
struct Caja {
    botin: u32,
    intentos: u32,
}

impl Caja {
    fn botin_visible(▢▢▢▢) -> u32 {
        self.botin
    }

    fn gastar_intento(▢▢▢▢) {
        self.intentos -= 1;
    }

    fn vaciar(▢▢▢▢) -> u32 {
        self.botin
    }
}

fn main() {
    let mut caja = Caja {
        botin: 500,
        intentos: 5,
    };
    caja.gastar_intento();
    println!("Se ven {} monedas", caja.botin_visible());
    let llevo = caja.vaciar();
    println!("Me llevo {llevo}");
}
```

**Respuesta** (el mismo programa con los huecos rellenos, verificado con `rustc` 1.100 y formateado
con `rustfmt`):

```rust
struct Caja {
    botin: u32,
    intentos: u32,
}

impl Caja {
    fn botin_visible(&self) -> u32 {
        self.botin
    }

    fn gastar_intento(&mut self) {
        self.intentos -= 1;
    }

    fn vaciar(self) -> u32 {
        self.botin
    }
}

fn main() {
    let mut caja = Caja {
        botin: 500,
        intentos: 5,
    };
    caja.gastar_intento();
    println!("Se ven {} monedas", caja.botin_visible());
    let llevo = caja.vaciar();
    println!("Me llevo {llevo}");
}
```

Imprime `Se ven 500 monedas` y `Me llevo 500`. **Criterio:** solo mirar, `&self`; cambiar,
`&mut self`; consumir (después la caja ya no debe usarse), `self`.

En el juego lleva una línea más, `let caja = caja; // ya no cambia`, después de gastar el intento. Sin ella,
`&mut self` compila también en los otros dos huecos y habría que darlo por bueno.

| Elección | Resultado | Por qué tienta y qué responde el juego |
|---|---|---|
| `vaciar(&self)` | Acierto con nota | Compila, pero «no expresa que la caja queda vacía: con `self`, el Escribano impide usarla después». |
| `gastar_intento(&self)` | Fallo | Tienta porque «solo resta uno». Enseña la ficha real (abajo): con un pase de visita no se puede escribir. La ficha trae además una nota al margen, `unused_mut`: «El Escribano ya te avisaba de que `caja` no necesitaba `mut`: si ningún método la cambia, el `mut` sobra.» |
| `botin_visible(self)` | Fallo | Tienta porque `self` «es la caja». Pero entregarla para mirarla deja `caja` movida: la línea `caja.vaciar()` ya no compilaría. |

```text
error[E0594]: cannot assign to `self.intentos`, which is behind a `&` reference
  --> src/main.rs:12:9
   |
12 |         self.intentos -= 1;
   |         ^^^^^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be written to
   |
help: consider changing this to be a mutable reference
   |
11 |     fn gastar_intento(&mut self) {
   |                        +++

warning: variable does not need to be mutable
  --> src/main.rs:21:9
   |
21 |     let mut caja = Caja {
   |         ----^^^^
   |         |
   |         help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default
```

El reto declara los dos diagnósticos: el error E0594 y el aviso `unused_mut` [verificado con `rustc`
1.100].

**Pistas.**

1. *Estetoscopio:* «¿Qué método cambia algo de la ficha? ¿Cuál debería impedir que la caja se use
   después?»
2. *Rayos X:* la lámina del molde muestra, para cada firma candidata, si llega un pase de visita, un
   pase de obra o la llave.
3. *Chuleta:* una tabla resuelta con otra ficha.

```rust
struct Farol {
    encendido: bool,
}

impl Farol {
    fn esta_encendido(&self) -> bool {
        self.encendido // solo mira: pase de visita
    }

    fn apagar(&mut self) {
        self.encendido = false; // cambia la ficha: pase de obra
    }
}

fn main() {
    let mut farol = Farol { encendido: true };
    farol.apagar();
    println!("{}", farol.esta_encendido());
}
```

Imprime `false`.

[Detalle: temario, capítulo 8](plan/secciones/pedagogia-temario.md#312-capítulo-8-la-jefatura-structs-y-métodos)
y [retos](plan/secciones/pedagogia-temario.md#58-capítulo-8-structs-y-métodos)

### 2.7.9 Parada 8: Casino Oriente (*enums*, `Option` y `match`)

La ruleta es un selector rotativo; debajo de la mesa, las rampas clasificadoras deciden por dónde
cae cada ficha. Aquí se estrena el minijuego M3 «Las puertas del `match`».

| Libro | Etapas | Llaves | Retos | Duración | Láminas | Requisitos |
|---|---|---|---|---|---|---|
| 6 (`enum`, `match`, `if let`, `let...else`) y avance de 19.3 (guardas) | `etapa06_entrada_segura` y `etapa08_enums` | 10 | 40 | 2 h | L12 y M3 | Parada 7 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Definir *enums* con variantes sin datos, con datos de tipo tupla y con campos con nombre | Escribes un *enum* de 3 variantes |
| 2 | Escribir un `match` exhaustivo y arreglar E0004 | 3 de 3 |
| 3 | Extraer datos en los patrones y usar literales en ellos | Predices R09.2 |
| 4 | Predecir qué brazo se ejecuta sabiendo que gana **el primero que encaja** | R09.6 |
| 5 | Usar `Option<T>` en vez de valores «vacíos» y arreglar los errores de usarlo como si fuera `T` | Arreglas R09.3 |
| 6 | Usar `if let` y `let...else` | 2 de 2 predicciones |
| 7 | Usar guardas `if` en un brazo (avance) | Caja del distrito `J09` |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C09.1 | Definir un *enum*: un valor es **una** de varias variantes |
| C09.2 | Variantes con datos (`Probar(u32)`, `Sonando { segundos: u32 }`) |
| C09.3 | `match` exhaustivo |
| C09.4 | Patrones que extraen datos y patrones con literales (`Usar('e')`) |
| C09.5 | `_`, `..` y el orden de los brazos |
| C09.6 | `Option<T>`: `Some(valor)` o `None` |
| C09.7 | `if let` |
| C09.8 | `let ... else` |
| C09.9 | Guardas `if` en `match` (avance del Libro 19.3) |
| C09.10 | Métodos en *enums* (`impl TipoCaja`) |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| Una variante es un texto (`TipoCaja::Hucha` sería `"Hucha"`) | Plan del Jefe, R09.13 y R09.14 |
| `Option<u32>` se puede usar como un `u32` | R09.3 |
| `_` siempre es buena idea | R09.6 (oculta variantes y avisos) |
| Los brazos «caen» al siguiente, como el `switch` de otros lenguajes | R09.2 |
| `None` es lo mismo que 0 | R09.4 (ficha trampa `0`) |
| El orden de los brazos no importa | R09.6 |

**Errores y avisos de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0004 | ``non-exhaustive patterns: `TipoCaja::Banco` not covered `` | Falta un brazo |
| E0369 | ``cannot add `{integer}` to `Option<u32>` `` | `pista + 1` con `pista: Option<u32>` |
| E0308 | ``expected `u32`, found `Option<u32>` `` | Asignar un `Option` a un `u32` |
| Aviso | `unreachable pattern` con `no value can reach this` | `_` antes que otros brazos |

**Lámina L12: «Las rampas del Casino Oriente».**

1. Un *enum* es un **selector rotativo** con posiciones fijas; la aguja apunta exactamente a una. Las
   variantes con datos tienen un **compartimento** junto a su posición.
2. `match` son las **rampas clasificadoras**, una por brazo, de arriba abajo. La ficha prueba las
   rampas **en orden** y entra por la primera que encaja. Si el brazo extrae datos (`Probar(codigo)`),
   el contenido sale con la etiqueta `codigo`.
3. Si falta la rampa de alguna variante, el Escribano **no deja abrir la mesa**: dibuja la rampa que
   falta, punteada, con su nombre (E0004).
4. `_` es el **cajón de restos**: al final recoge lo que sobra; arriba del todo se lo traga todo y
   las rampas de debajo reciben la nota al margen «no value can reach this».
5. `Option` es el **apartado de correos**: con carta (`Some(carta)`) o con la tarjeta «vacío»
   (`None`). Para usar la carta hay que mirar antes (`match`, `if let`, `let...else`); `unwrap()` es
   abrirlo a lo bruto, y si está vacío llega la inspectora.

**Caja del distrito `J09`: «La alarma del casino».**

- **Web:** completar un `match` con guardas que describe la máquina de estados de la alarma y
  predecir el estado tras una secuencia de eventos.
- **Escritorio:** implementar `Alarma::avanzar(self, ruido: bool) -> Alarma` con las transiciones
  entre Apagada, Sonando y Policía.
- **Al abrirla:** pestillo 8, la insignia «Todas las rampas» y su trofeo. (El temario daba como
  premio una «alarma silenciosa» para los repasos; el canon la suprime porque el repaso nunca tiene
  alarmas, K45.)

#### Rueda de ejemplo: R09.4 «El estetoscopio» (completar el `match`, N2, C09.6)

Completa los dos brazos arrastrando fichas de la paleta: `Some(d)`, `None`, `_`, `Some`, `0`, `d`.

```text
fn digito_revelado(estetoscopio: Option<u32>) -> String {
    match estetoscopio {
        ▢▢▢▢▢▢▢ => format!("El primer dígito es {d}"),
        ▢▢▢▢▢▢▢ => String::from("No tienes estetoscopio"),
    }
}
```

**Respuesta:** `Some(d)` y `None`. Programa verificado:

```rust
fn digito_revelado(estetoscopio: Option<u32>) -> String {
    match estetoscopio {
        Some(d) => format!("El primer dígito es {d}"),
        None => String::from("No tienes estetoscopio"),
    }
}

fn main() {
    println!("{}", digito_revelado(Some(4)));
    println!("{}", digito_revelado(None));
}
```

Imprime `El primer dígito es 4` y `No tienes estetoscopio`.

**Lo que hace cada ficha de la paleta** (la CI compila todas las combinaciones; estas son las
reales):

| Combinación | Qué pasa con `rustc` 1.100 | Qué responde el juego |
|---|---|---|
| `Some(d)` y `_` | Compila y da la misma salida | Acierto con nota: «`None` es más claro: dice qué caso es» |
| `Some` (sin paréntesis) en el primer brazo | No compila: E0530 ``match bindings cannot shadow tuple variants `` (con `help: try specify the pattern arguments: Some(..)`) y E0425 ``cannot find value `d` in this scope `` | «`Some` lleva una carta dentro: hay que darle nombre, `Some(d)`. Si no, ¿de dónde sale `d`?» |
| `d` en el primer brazo | No compila: E0277 `` `Option<u32>` doesn't implement `std::fmt::Display` `` | «Una ficha con solo un nombre encaja con **todo**: `d` sería el apartado entero, no el número de dentro.» |
| `0` en el segundo brazo | No compila: E0308 ``expected `Option<u32>`, found integer `` con `help: try wrapping the pattern in Some` | «`None` no es 0: es “no hay nada”. Y ojo, el `help:` propondría `Some(0)`, que tampoco cubre el caso `None`.» |

**Pistas.**

1. *Estetoscopio:* «Un `match` tiene que cubrir todas las formas posibles del valor. ¿Cuáles son las
   dos de un `Option`?»
2. *Rayos X:* lista las variantes que todavía no tienen rampa en la lámina L12.
3. *Chuleta:* un `match` resuelto sobre otro `Option`.

```rust
fn planta(ascensor: Option<u8>) -> u8 {
    match ascensor {
        Some(p) => p, // «p» recibe el número que hay dentro
        None => 0,    // sin ascensor, planta baja
    }
}

fn main() {
    println!("{} {}", planta(Some(3)), planta(None));
}
```

Imprime `3 0`.

[Detalle: temario, capítulo 9](plan/secciones/pedagogia-temario.md#313-capítulo-9-casino-oriente-enums-option-y-match)
y [retos](plan/secciones/pedagogia-temario.md#59-capítulo-9-enums-option-y-match)

### 2.7.10 Parada 9: El Ayuntamiento (módulos, paquetes y *crates*)

Un laberinto de departamentos con despachos privados y una ventanilla de «Atención al público».
Esta parada tiene tres cajas de 4 ruedas y no tiene caja blindada.

| Libro | Etapas | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 7 (paquetes, *crates*, módulos, rutas, `use`, módulos en archivos) y una pizca de 14 | `etapa05_azar` (*crates* y `Cargo.toml`) y `etapa09_modulos` | 8 | 25 | 1 h | L13 | Parada 8 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Distinguir paquete, *crate* binario y *crate* de biblioteca, y leer un `Cargo.toml` | Opción múltiple |
| 2 | Organizar código en `mod` sabiendo que todo es privado por defecto | Arreglas E0603 |
| 3 | Hacer público un `struct` con campos privados y métodos públicos (encapsulación) | Explicas por qué E0616 impide hacer trampas |
| 4 | Escribir rutas con `crate::` y `super::`, y acortarlas con `use` | Predices R10.3 |
| 5 | Repartir módulos en archivos con `mod nombre;` | Arreglas E0432 siguiendo el `help:` (en un reto de varios archivos, 6.6.6) |
| 6 | Añadir una dependencia externa en `[dependencies]` (o con `cargo add`) | Eliges el arreglo del error de *crate* no enlazado (la línea de `Cargo.toml` o `cargo add rand`) |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C10.1 | Paquete, *crate* binario o de biblioteca, `Cargo.toml` |
| C10.2 | `mod` y el árbol de módulos |
| C10.3 | Privado por defecto; `pub` |
| C10.4 | `pub struct` (cada campo decide) y `pub enum` (todas sus variantes públicas) |
| C10.5 | Rutas: `crate::`, `super::`, `self::`; los hijos ven lo privado de sus antepasados |
| C10.6 | `use`, `use a::{b, c}`, `as` |
| C10.7 | Módulos en archivos: `mod tienda;` busca `tienda.rs` |
| C10.8 | Dependencias externas: `rand` en `[dependencies]`, `cargo add` |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| `pub struct` hace públicos todos los campos | R10.2 |
| `use` copia código o «importa» el archivo | R10.4 (hace falta `mod`) |
| Cada archivo `.rs` es un módulo automáticamente | R10.4 |
| «Privado» es para ocultar secretos a otras personas | Plan del Jefe: es para que el código no se use mal |
| Un módulo hijo no ve lo privado de su padre | R10.3 |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0603 | ``function `precio_estetoscopio` is private `` | Función sin `pub` |
| E0616 | ``field `dinero` of struct `Ladron` is private `` | Campo privado |
| E0432 | ``unresolved import `tienda` `` con ``help: to make use of source file tienda.rs, use `mod tienda` in this file to declare the module `` | Falta `mod tienda;`. Ese `help:` solo sale si `tienda.rs` existe junto a `main.rs` [verificado con `rustc` 1.100; sin el archivo, el `help:` es otro]. Por eso el reto declara sus archivos con `[[archivo]]` (6.6.6) y la CI los escribe todos |
| E0432 y E0433 | ``unresolved import `rand` `` con ``help: you might be missing a crate named `rand` ``, que es lo que da `rustc` sin Cargo, como compila la CI [verificado]. La explicación enseña lo que propone Cargo en tu equipo (`cargo add rand`) | Falta la dependencia |

**Lámina L13: «El organigrama del Ayuntamiento».** Es un diagrama sin memoria.

1. El *crate* es el Ayuntamiento; los módulos, **departamentos**. Los despachos son **privados por
   defecto**; el letrero «Atención al público» es `pub`.
2. Una ruta como `crate::mercado::tuerto::rebaja` se anima como un recorrido desde la raíz; si en el
   camino hay un despacho sin letrero, el recorrido se para y aparece E0603 sobre esa puerta.
3. `super::` es subir al departamento padre. Un hijo entra en los despachos de sus antepasados, pero
   no al revés.
4. `use` es una **tarjeta de visita**: no copia nada, solo evita decir la ruta entera.
5. `pub struct Ladron` con `dinero` privado: la ficha está a la vista, pero `dinero` va en un **sobre
   lacrado** que solo se abre por la ventanilla `pagar()`.
6. `mod tienda;` es **dar de alta** el departamento: el archivo existe, pero hasta darlo de alta no
   forma parte del organigrama.

**Caja del distrito `J10`: «El organigrama».**

- **Web:** colocar las etiquetas `pub` **mínimas** para que el programa compile (se valora no dar más
  permisos de los necesarios) y predecir la salida.
- **Escritorio:** repartir un programa de un solo archivo en `ajustes.rs`, `banda.rs` y `tienda.rs`.
  El taller acepta varios archivos del jugador y su prefiltro admite `mod ajustes;` porque
  `ajustes.rs` es uno de ellos (6.10.5 y 6.10.8). Se valida que compile, que pasen las pruebas de la
  parte pública y que `dinero` siga siendo privado.
- **Al abrirla:** pestillo 9, la insignia «Atención al público» y el encargo de la etapa 09.

#### Rueda de ejemplo: R10.2 «Hacerse millonario por la cara» (¿Compila?, N2, C10.4)

```rust
mod banda {
    pub struct Ladron {
        pub apodo: String,
        dinero: u32,
    }

    impl Ladron {
        pub fn nuevo(apodo: &str) -> Ladron {
            Ladron { apodo: String::from(apodo), dinero: 60 }
        }

        pub fn dinero(&self) -> u32 {
            self.dinero
        }
    }
}

fn main() {
    let mut gato = banda::Ladron::nuevo("El Gato");
    gato.dinero = 1_000_000;
    println!("{} {}", gato.apodo, gato.dinero());
}
```

**Respuesta:** no compila.

```text
error[E0616]: field `dinero` of struct `Ladron` is private
  --> src/main.rs:20:10
   |
20 |     gato.dinero = 1_000_000;
   |          ^^^^^^ private field
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Compila: el `struct` es `pub` | Cree que `pub struct` abre todos los campos |
| No compila: `gato.dinero()` también es privado | Confunde el campo `dinero` con el método `dinero()`, que sí es `pub` |
| No compila: `banda::Ladron::nuevo` necesita `use` | Cree que sin `use` no se puede llegar; la ruta completa siempre vale |

**Explicación.** `pub struct` hace visible la ficha, pero **cada campo decide**. `dinero` es privado
a propósito: así nadie puede darse dinero «por la cara»; solo se cambia a través de métodos. Esto es
**encapsulación**, y es lo que usa el juego de terminal en `src/jugador.rs`.

**Pistas.**

1. *Estetoscopio:* «¿Qué campos de `Ladron` llevan `pub`? ¿Y qué métodos?»
2. *Rayos X:* resalta la línea 4 (`dinero: u32,` sin `pub`) y la línea 20; la lámina L13 muestra el
   sobre lacrado.
3. *Chuleta:*

```rust
mod caja {
    pub struct Cerrojo {
        abierto: bool, // privado: solo se toca por las ventanillas públicas
    }

    impl Cerrojo {
        pub fn nuevo() -> Cerrojo {
            Cerrojo { abierto: false }
        }

        pub fn abrir(&mut self) {
            self.abierto = true;
        }

        pub fn abierto(&self) -> bool {
            self.abierto
        }
    }
}

fn main() {
    let mut cerrojo = caja::Cerrojo::nuevo();
    cerrojo.abrir();
    println!("{}", cerrojo.abierto());
}
```

Imprime `true`.

[Detalle: temario, capítulo 10](plan/secciones/pedagogia-temario.md#314-capítulo-10-el-ayuntamiento-módulos-paquetes-y-crates)
y [retos](plan/secciones/pedagogia-temario.md#510-capítulo-10-módulos-paquetes-y-crates)

### 2.7.11 Parada 10: Gran Hotel Continental (colecciones)

Recepción, consigna y guardarropa: estantes que crecen, cintas de teletipo y perchas con resguardo.
En el guardarropa espera el resguardo número 8.

| Libro | Etapas | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 8 (vectores, texto en UTF-8, *hash maps*) | `etapa04_pistas` (`Vec`) y `etapa14_hashmap` | 10 | 40 | 2 h | L14 | Paradas 6 (sala B) y 8 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Crear y modificar un `Vec` y leer con `[i]` o con `get`, sabiendo que `[i]` puede entrar en pánico y `get` devuelve `Option` | R11.3 |
| 2 | Recorrer un `Vec` con `&`, `&mut` y por valor | Predices R11.6 |
| 3 | Explicar por qué no se puede hacer `push` mientras hay una referencia a un elemento | R11.1 con la lámina |
| 4 | Construir textos con `push_str`, `format!` y `+`, sabiendo que `+` consume el `String` de la izquierda | R11.5 |
| 5 | Medir texto: `len()` cuenta bytes y `chars().count()` cuenta caracteres Unicode (`char`), que casi siempre coinciden con las letras | R11.2 |
| 6 | Usar `HashMap` (`insert`, `get`, `entry().or_insert()`) y saber que no guarda orden | R11.4 y la caja del distrito |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C11.1 | `Vec`: crear, `push`, `len` |
| C11.2 | Índice `[i]` (pánico si no existe) frente a `get(i)` (`Option`) |
| C11.3 | Recorrer con `&v`, `&mut v` y `v` |
| C11.4 | Préstamos y `Vec`: el estante se muda al crecer |
| C11.5 | `String`: `push_str`, `push`, `format!`, `+` |
| C11.6 | UTF-8: `len()` (bytes) frente a `chars().count()` (caracteres `char`; sello «Simplificado»: una tilde combinante o un emoji compuesto ocupan varios `char`) |
| C11.7 | `HashMap`: `insert`, `get`, `contains_key` |
| C11.8 | `entry(clave).or_insert(valor)` |
| C11.9 | Un `HashMap` no tiene orden |
| C11.10 | Propiedad al insertar claves y valores |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| `v[10]` devuelve «nada» si no existe | R11.3 (pánico real) |
| `len()` de un texto cuenta letras | R11.2 |
| Un `HashMap` guarda el orden de inserción | Lámina con dos ejecuciones (verificado en el temario: tres ejecuciones, tres órdenes) |
| `apodo + &nombre` deja `apodo` intacto | R11.5 |
| `get` devuelve el valor directamente | R11.7 |
| Se pueden sumar dos `&str` con `+` | Banco completo (E0369) |

**Errores de `rustc` y pánicos que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0502 | ``cannot borrow `botines` as mutable because it is also borrowed as immutable `` | `push` con una referencia viva |
| Pánico | `index out of bounds: the len is 3 but the index is 5` | `codigo[5]` con 3 elementos |
| E0382 | ``borrow of moved value: `apodo` `` | Usar el `String` de la izquierda tras `+` |
| E0369 | ``cannot add `&str` to `&str` `` con la nota ``string concatenation requires an owned `String` on the left`` | `"Hola, " + "Gato"` |
| E0308 | ``expected `u32`, found `Option<&{integer}>` `` | `let p: u32 = precios.get("silenciador");` |

**Lámina L14: «La consigna del Gran Hotel».**

1. Un `Vec` es un **estante extensible** en la consigna, con huecos contiguos y una capacidad marcada
   (huecos grises al final). `push` llena el siguiente hueco gris.
2. Sin huecos libres, `push` hace que el estante **se mude entero** a uno más grande.
3. Un pase de visita que apuntara al estante viejo apuntaría a un hueco vacío: por eso el Escribano
   lo impide antes (E0502). Es la explicación física de la regla de la sala A. Pero **el Escribano no
   mira si queda sitio**: no puede saber cuándo habrá mudanza, así que no deja pedir un pase de obra
   mientras un pase de visita siga en uso. Con `Vec::with_capacity(10)` y huecos de sobra da el mismo
   E0502 [verificado con `rustc` 1.100]; es una variante de contraste del banco («con hueco libre sí
   se puede» es el malentendido que ataca).
4. `String` reutiliza la cinta de teletipo: `len()` cuenta casillas (bytes) y `chars().count()`
   cuenta caracteres Unicode, `char`, que casi siempre coinciden con las letras (la `ñ` de `"año"`:
   2 casillas, 1 `char`). Sello «Simplificado»: una tilde combinante o un emoji compuesto ocupan
   varios `char` (`"an\u{303}o"` da 4 y `"👍🏽"` da 2, verificado).
5. `HashMap` es el **guardarropa con resguardos**: `entry("Gato").or_insert(0)` busca el resguardo;
   si no existe, cuelga una percha con un 0. Guardar un `String` como valor entrega también su llave.
6. Dos ejecuciones del mismo programa lado a lado muestran las perchas en órdenes distintos: «Un
   `HashMap` no promete orden. Si lo necesitas, pásalo a un `Vec` y ordénalo».

**Caja del distrito `J11`: «El inventario del hotel».**

- **Web:** completar con huecos una función que suma el botín por ladrón con `entry().or_insert()` y
  predecir el resultado.
- **Escritorio:** escribir `total_por_ladron(golpes: &[(&str, u32)]) -> HashMap<String, u32>`.
- **Al abrirla:** pestillo 10, la insignia «Resguardo en mano» y el encargo de la etapa 14.

#### Rueda de ejemplo: R11.5 «El `+` que se come el apodo» (¿Compila?, N3, C11.5)

```rust
fn main() {
    let nombre = String::from("Gato");
    let apodo = String::from("El ");
    let completo = apodo + &nombre;
    println!("{completo} ({apodo})");
}
```

**Respuesta:** no compila.

```text
error[E0382]: borrow of moved value: `apodo`
 --> src/main.rs:5:28
  |
3 |     let apodo = String::from("El ");
  |         ----- move occurs because `apodo` has type `String`, which does not implement the `Copy` trait
4 |     let completo = apodo + &nombre;
  |                    ----- value moved here
5 |     println!("{completo} ({apodo})");
  |                            ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
4 |     let completo = apodo.clone() + &nombre;
  |                         ++++++++
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Compila e imprime `El Gato (El )` | El `+` de los números no se queda con nada |
| No compila: no se pueden sumar textos | Ha visto el E0369 de sumar dos `&str` |
| No compila: `nombre` se movió | Cree que se mueve el de la derecha; ese solo se presta (`&nombre`) |

**Explicación.** `+` toma la **propiedad** del `String` de la izquierda (lo reutiliza para no
copiar) y solo pide prestado el de la derecha. El arreglo recomendado no es el del `help:` sino
`format!("{apodo}{nombre}")`, que no se queda con nada; con él, el programa imprime `El Gato (El )`.

**Pistas.**

1. *Estetoscopio:* «En `apodo + &nombre`, ¿qué lado se presta y cuál se entrega?»
2. *Rayos X:* resalta la línea 4 (`value moved here`) y la 5; la lámina L14 muestra la llave de
   `apodo` viajando a `completo`.
3. *Chuleta:*

```rust
fn main() {
    let calle = String::from("Mayor");
    let rotulo = format!("Calle {calle}"); // format! solo mira: no se queda nada
    println!("{rotulo} / {calle}");
}
```

Imprime `Calle Mayor / Mayor`.

[Detalle: temario, capítulo 11](plan/secciones/pedagogia-temario.md#315-capítulo-11-gran-hotel-continental-colecciones)
y [retos](plan/secciones/pedagogia-temario.md#511-capítulo-11-colecciones)

### 2.7.12 Parada 11: Correos y Telégrafos (manejo de errores)

La central de correos con tubos neumáticos, donde trabajó Reme de telegrafista. Un `Result` es un
telegrama: trae un valor o un motivo de error, y hay que leerlo antes de abrirlo.

| Libro | Etapas | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 9 (`panic!`, `Result`, cuándo usar cada uno) | `etapa06_entrada_segura` y `etapa13_archivos` (`?`, `map_err`) | 9 | 35 | 2 h | L15 | Paradas 8 y 10 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Distinguir errores recuperables (`Result`) de irrecuperables (`panic!`) | Clasificas 6 situaciones |
| 2 | Manejar un `Result` con `match` | Predices R12.3 |
| 3 | Decidir cuándo `unwrap` y `expect` son aceptables (pruebas, prototipos) y cuándo no (lo que escribe el jugador) | Opción múltiple con la pregunta del porqué |
| 4 | Propagar errores con `?` y arreglar sus dos errores típicos | R12.1 y R12.7 |
| 5 | Convertir errores con `ok_or` y `map_err`; escribir un `main` que devuelve `Result` | R12.5 |
| 6 | Diseñar un *enum* de errores propio | Caja del distrito `J12` |
| 7 | Leer mensajes de error de la biblioteca estándar (en inglés) y del sistema (en el idioma del sistema) | R12.6 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C12.1 | `panic!` y errores irrecuperables |
| C12.2 | `Result<T, E>`: `Ok` y `Err`; `match` |
| C12.3 | `unwrap` y `expect` |
| C12.4 | El operador `?` |
| C12.5 | `?` solo funciona en funciones que devuelven `Result` u `Option` |
| C12.6 | Convertir errores: `ok_or`, `map_err`, `From` (idea) |
| C12.7 | `fn main() -> Result<(), E>` |
| C12.8 | Errores propios con un *enum* |
| C12.9 | Mensajes de error de `std` (inglés) y del sistema (idioma del sistema) |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| `unwrap` siempre está bien | R12.2 |
| `?` captura el error (como un `try/catch`) | Lámina del tubo neumático: lo **devuelve** a quien llamó |
| `?` se puede usar en cualquier función | R12.1 |
| Un `Err` detiene el programa | R12.3: el programa sigue y lo maneja |
| El mensaje de `expect` es para quien juega | R12.2, segunda parte: es para quien programa |
| Un `Result` se puede usar como su valor | R12.4 |

**Errores de `rustc` y pánicos que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0277 | ``the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`) `` | `?` en un `main` sin `Result` |
| E0308 | ``expected `u32`, found `Result<u32, ParseIntError>` `` | Usar el `Result` como valor |
| E0277 | `` `?` couldn't convert the error to `String` `` | `?` con tipos de error distintos |
| Pánico | ``called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }`` | `"12a4".parse::<u32>().unwrap()` |
| Texto del `Err` | `invalid digit found in string`, `cannot parse integer from empty string` | `ParseIntError` mostrado con `{}` |
| Texto del sistema | `El sistema no puede encontrar el archivo especificado. (os error 2)` | Error de Windows en español: el idioma lo pone el sistema |

**Lámina L15: «Telegramas de Correos y Telégrafos».**

1. Un `Result` es un **telegrama**: `Ok(valor)` o `Err(motivo)`. Además del color, la forma: el de
   error lleva una franja y el icono de aviso.
2. `match` lee el telegrama y decide qué hacer en cada caso.
3. `unwrap` es **abrirlo a lo bruto**: si es `Ok`, sale el valor; si es `Err`, suena la alarma
   general y llega la inspectora con el mensaje real del pánico.
4. `?` es **devolver el telegrama de error al remitente**: los `Ok` se abren y la función sigue; un
   `Err` sale por el **tubo neumático** hacia la bandeja de quien llamó y las líneas que faltaban se
   atenúan.
5. En una función que devuelve `()`, el tubo está punteado y no lleva a ningún sitio: el Escribano
   señala la firma (E0277).
6. El traductor de telegramas (`From`) lleva el sello **Simplificado**.

**Caja del distrito `J12`: «El interrogatorio».**

- **Web:** clasificar entradas del jugador (`" 409"`, `"4a9"`, `"449"`, `"40"`, `"ñ12"`) según el
  error que producen y completar el `match` que da un mensaje claro para cada una.
- **Escritorio:** escribir `leer_combinacion(texto: &str, longitud: usize) -> Result<Vec<u8>,
  ErrorCombinacion>` con los errores `Longitud`, `NoEsDigito(char)` y `Repetido(u8)`. Es la función
  real de la etapa 06 del juego de terminal.
- **Al abrirla:** pestillo 11, la insignia «Telegrama devuelto» y el encargo de la etapa 13.

#### Rueda de ejemplo: R12.2 «Abrir el telegrama a lo bruto» (predecir qué pasa, N2, C12.3)

```rust
fn main() {
    let texto = "12a4";
    let codigo: u32 = texto.parse().unwrap();
    println!("{codigo}");
}
```

¿Qué pasa? **Respuesta:** compila y **se detiene al ejecutar**. En N2 se elige además el mensaje
del parte de la inspectora:

```text
thread 'main' (24884) panicked at src/main.rs:3:37:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Imprime `124` (ignora la letra) | Espera que el programa «haga lo posible» |
| Imprime `12` | Cree que lee hasta el primer carácter raro |
| No compila | Cree que el compilador sabe que `"12a4"` no es un número (no lo comprueba) |

**Segunda parte (misma rueda).** Con `expect("El código debe tener solo dígitos")` el mensaje es
tuyo, pero el programa también se detiene:
`El código debe tener solo dígitos: ParseIntError { kind: InvalidDigit }`. El texto de `expect` es
para quien programa, no para quien juega.

**Explicación.** `unwrap` abre el telegrama a lo bruto, sin mirar si trae un error. Es aceptable en
pruebas o prototipos, nunca con lo que escribe el jugador: la etapa 06 del juego («entrada a prueba
de torpes») existe justo para esto. La forma buena es leer el telegrama con `match` o devolverlo con
`?` (R12.1 enseña que `?` solo funciona si la función devuelve `Result`).

**Pistas.**

1. *Estetoscopio:* «¿`"12a4"` es un número válido? ¿Qué hace `unwrap` cuando el telegrama trae un
   `Err`?»
2. *Rayos X:* la manivela de la lámina L15 se para en la línea 3, con el telegrama todavía cerrado:
   qué trae dentro es justo lo que hay que deducir.
3. *Chuleta:* un programa parecido que lee el telegrama antes de abrirlo.

```rust
fn main() {
    let texto = "9b";
    // Leer el telegrama antes de abrirlo: un brazo para Ok y otro para Err.
    match texto.parse::<u32>() {
        Ok(n) => println!("Número {n}"),
        Err(e) => println!("No es un número: {e}"),
    }
}
```

Imprime `No es un número: invalid digit found in string`.

[Detalle: temario, capítulo 12](plan/secciones/pedagogia-temario.md#316-capítulo-12-correos-y-telégrafos-manejo-de-errores)
y [retos](plan/secciones/pedagogia-temario.md#512-capítulo-12-manejo-de-errores)

### 2.7.13 Parada 12: Barrio de los Gremios (genéricos y *traits*)

Casas gremiales con su insignia en la puerta y una fragua. En una de ellas cuelga el retrato del
maestro desaparecido, otra pista del giro.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 10.1 (genéricos), 10.2 (*traits*) y avance de 18.2 (objetos *trait*) | `etapa10_traits` (la mochila de herramientas) | 9 | 35 | 2 h | L16 | Paradas 7, 8 y 11 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Escribir funciones genéricas con restricciones (`T: PartialOrd`) y arreglar E0369 siguiendo el `help:` | R13.1 |
| 2 | Definir un `struct` genérico sabiendo que `T` es **un** tipo concreto en cada uso | R13.5 |
| 3 | Definir un *trait*, implementarlo y usar métodos por defecto; arreglar E0046 | R13.2 y R13.3 |
| 4 | Usar `impl Trait` en parámetros y leer el E0277 de una restricción no cumplida | R13.6 |
| 5 | Implementar `Display` y derivar `Debug`, `Clone`, `Copy` y `PartialEq` | R13.4 |
| 6 | Reconocer `Vec<Box<dyn Trait>>` para guardar tipos distintos | R13.3 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C13.1 | Funciones genéricas `<T>` |
| C13.2 | `struct` y `enum` genéricos (ya usados: `Option<T>`, `Vec<T>`) |
| C13.3 | Restricciones (`T: PartialOrd`) y `where` |
| C13.4 | Definir un *trait* e implementarlo (`impl Trait for Tipo`) |
| C13.5 | Métodos por defecto |
| C13.6 | `impl Trait` en parámetros |
| C13.7 | *Traits* de la biblioteca estándar y `#[derive]` |
| C13.8 | Objetos *trait*: `Box<dyn Trait>` (avance) |
| C13.9 | Monomorfización: los genéricos no cuestan nada al ejecutar |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| Un genérico acepta «cualquier cosa» y decide al ejecutar | Lámina del molde (monomorfización) |
| Un *trait* es una clase de la que se hereda | Plan del Jefe: es una insignia de gremio |
| Hay que implementar también los métodos por defecto | R13.3 |
| Con `T` se puede comparar o sumar sin más | R13.1 |
| `#[derive]` sirve para cualquier *trait* | Banco completo: `#[derive(Display)]` no existe |
| Un formulario solo con números se fotocopia solo | Contraste con R08.7 (parada 7): con `#[derive(Clone, Copy)]` el mismo `let otra = caja;` ya compila y `caja` sigue usable; sin él, E0382. `Copy` se pide, no depende del tamaño |
| `T` puede ser dos tipos distintos en el mismo `struct` | R13.5 |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0369 | ``binary operation `>` cannot be applied to type `&T` `` con ``help: consider restricting type parameter `T` with trait `PartialOrd` `` | Comparar `T` sin restricción |
| E0046 | ``not all trait items implemented, missing: `precio` `` | Falta un método obligatorio |
| E0277 | ``the trait bound `{integer}: Herramienta` is not satisfied `` | Pasar un tipo que no cumple el *trait* |
| E0308 | `expected integer, found floating-point number` | `Par { izquierda: 4, derecha: 2.5 }` |
| E0277 | `` `Ladron` doesn't implement `std::fmt::Display` `` | Vuelve de la Jefatura: ahora se arregla implementando `Display` |

**Lámina L16: «Insignias del Barrio de los Gremios».**

1. Un *trait* es una **insignia de gremio** con una lista de habilidades (métodos).
2. `impl Herramienta for Ganzua` es el **examen del gremio**: cada habilidad se marca al demostrarla.
   Si falta una, el Escribano no entrega la insignia (E0046).
3. Los métodos por defecto aparecen ya marcados con el rótulo «viene con la insignia»; se pueden
   volver a demostrar a la manera propia.
4. Un genérico con límite es una **oferta de trabajo «solo con la insignia X»**: sin el límite, el
   comparador `>` de dentro no puede trabajar (E0369).
5. Al compilar, **el cerrajero talla una copia del molde por cada tipo** usado: «Al ejecutar no hay
   que adivinar nada».
6. `Box<dyn Herramienta>`: contratar por insignia sin saber quién vendrá (sello **Simplificado**).

**Caja del distrito `J13`: «El gremio de herramientas».**

- **Web:** completar `impl Herramienta for RayosX` y predecir qué imprime la mochila al usar cada
  tecla.
- **Escritorio:** definir el *trait* `Herramienta` con `tecla`, `usar` y `precio` (por defecto 50) e
  implementarlo para el estetoscopio, el silenciador y los rayos X.
- **Al abrirla:** pestillo 12, la insignia «Insignia de gremio» y el encargo de la etapa 10.

#### Rueda de ejemplo: R13.1 «El molde que no sabe comparar» (¿Compila?, N2, C13.1 y C13.3)

```rust
fn mayor<T>(lista: &[T]) -> &T {
    let mut mayor = &lista[0];
    for item in lista {
        if item > mayor {
            mayor = item;
        }
    }
    mayor
}

fn main() {
    println!("{}", mayor(&[3, 9, 4]));
}
```

**Respuesta:** no compila. Es el ejemplo `largest` del Libro.

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > mayor {
  |            ---- ^ ----- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn mayor<T: std::cmp::PartialOrd>(lista: &[T]) -> &T {
  |           ++++++++++++++++++++++
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Compila: Rust ve que se llama con números | Cree que el Escribano revisa el molde solo con los tipos con los que se usa |
| No compila: falta el tipo de retorno | Lee `-> &T` como algo incompleto |
| No compila: `lista[0]` puede no existir | Ve un riesgo real (una lista vacía), pero eso sería un pánico al ejecutar, no un error al compilar |

**Explicación.** El Escribano comprueba el molde **en general**: dentro de un genérico solo se puede
hacer lo que promete su restricción. Con `fn mayor<T: PartialOrd>` (no hace falta `std::cmp::`
porque `PartialOrd` ya está disponible siempre), el programa compila y sirve igual para números que
para letras: `mayor(&[3, 9, 4])` da `9` y `mayor(&['g', 'a', 't', 'o'])` da `t` (verificado).

**Pistas.**

1. *Estetoscopio:* «¿Todos los tipos se pueden comparar con `>`? ¿Qué le promete `T` al Escribano?»
2. *Rayos X:* resalta la línea 1 (la firma) y la línea 4 (la comparación); la lámina L16 muestra la
   oferta de trabajo sin insignia exigida.
3. *Chuleta:*

```rust
// La oferta de trabajo pide la insignia «sabe comparar» (PartialOrd).
fn menor<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}

fn main() {
    println!("{} {}", menor(7, 3), menor('z', 'b'));
}
```

Imprime `3 b`.

[Detalle: temario, capítulo 13](plan/secciones/pedagogia-temario.md#317-capítulo-13-barrio-de-los-gremios-genéricos-y-traits)
y [retos](plan/secciones/pedagogia-temario.md#513-capítulo-13-genéricos-y-traits)

### 2.7.14 Parada 13: La Torre del Reloj (*lifetimes*)

La maquinaria de la torre marca el tiempo de cada referencia. Desde su ventanal se ve al Jefe con la
inspectora. Es la tercera parada de más riesgo: tiene tres cajas de 4 ruedas, sin caja blindada, el
minijuego M4 «El turno de guardia» y la lámina de las cintas ampliada con hilos de latón.

| Libro | Etapa | Llaves | Retos | Duración | Láminas | Requisitos |
|---|---|---|---|---|---|---|
| 10.3 Validar referencias con *lifetimes* | Ninguna en la v1 [usuario U14] | 7 | 25 | 1,5 h | L17, L10 ampliada y M4 | Paradas 6 (las dos salas) y 12 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Explicar que un *lifetime* (tiempo de vida) **describe** cuánto es válida una referencia; no alarga la vida de nada | Opción múltiple con la pregunta del porqué |
| 2 | Diagnosticar E0597 dibujando o eligiendo las cintas de tiempo | R14.2 |
| 3 | Anotar `'a` cuando la salida depende de varias entradas (E0106) | R14.1 |
| 4 | Predecir si una llamada a una función anotada compila según los ámbitos | R14.3 y R14.4 |
| 5 | Aplicar las tres reglas de elisión para saber si hace falta anotar | 3 de 4 firmas |
| 6 | Añadir el parámetro de *lifetime* a un `struct` que guarda una referencia | R14.5 |
| 7 | Decidir cuándo devolver un `String` propio en vez de una referencia (E0515) | R14.6 |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C14.1 | Qué es un *lifetime*: una relación entre referencias que solo existe al compilar |
| C14.2 | E0597: el dueño desaparece antes que el préstamo |
| C14.3 | La anotación `'a` en funciones |
| C14.4 | Las tres reglas de elisión |
| C14.5 | `struct` con referencias: `struct Chivatazo<'a>` |
| C14.6 | `'static` (los literales) y por qué no es la solución universal |
| C14.7 | Devolver datos propios frente a prestados |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| `'a` hace que el valor viva más | R14.4: la anotación no salva a `rumor` |
| `'a` es una duración que eliges | Lámina: el hilo ata cintas; la salida vive como la entrada más corta |
| Hay que anotar todas las referencias | R14.7 (elisión) |
| `'static` lo arregla todo | El `help:` de E0106 lo desaconseja |
| Los *lifetimes* existen al ejecutar | Plan del Jefe |
| El `help:` del compilador siempre acierta | R14.8: su primera sugerencia no basta |

**Errores de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0106 | `missing lifetime specifier` con `help: consider introducing a named lifetime parameter` | `fn mas_largo(a: &str, b: &str) -> &str` |
| E0106 | `missing lifetime specifier` (en un campo) | `struct Chivatazo { texto: &str }` |
| E0597 | `` `nota` does not live long enough `` con `borrow later used here` | Una referencia que sobrevive a su dueño |
| E0515 | ``cannot return reference to local variable `falsa` `` | Devolver `&` a una variable local |
| Sin código | `lifetime may not live long enough` | Un método que devuelve una referencia que no es de `self` |

**Lámina L17 (con L10 ampliada): «Las cintas de la Torre del Reloj».**

1. Junto al margen, una **cinta de tiempo** por llave (de su `let` a su `}`) y una por pase (de su
   creación a su último uso).
2. **Regla visual única:** la cinta de un pase tiene que caber **dentro** de la cinta de la llave de
   su valor.
3. E0597: la cinta del pase sobresale por abajo; el trozo sobrante lleva trama y la etiqueta «aquí
   `nota` ya no existe».
4. `mas_largo<'a>`: un **hilo de latón** ata las cintas de las dos entradas con la de la salida; la
   salida no puede vivir más que la entrada más corta. La anotación no alarga nada: solo ata.
5. Elisión: tres **sellos** que el Escribano aplica solo (cada entrada recibe su cinta; con una sola
   entrada, la salida se ata a ella; con `&self`, la salida se ata a `self`). Si tras los tres sellos
   alguna salida queda sin hilo, pide la anotación (E0106).

**Caja del distrito `J14`: «El archivista».**

- **Web:** para 6 firmas, decidir si compilan tal cual (elisión) o qué anotación necesitan; después,
  predecir si un programa con ámbitos anidados compila.
- **Escritorio:** escribir `buscar<'a>(palabra: &str, contenido: &'a str) -> Vec<&'a str>`, el
  corazón del proyecto final.
- **Al abrirla:** pestillo 13 y la insignia «Hilo de latón».

#### Rueda de ejemplo: R14.3 y R14.4, «Elegir dentro del bloque» frente a «Elegir fuera del bloque» (¿Compila?, N3, C14.1 y C14.3)

Otro par de contraste. R14.3 **compila** e imprime `túnel bajo el banco`, porque `elegido` se usa
**dentro** del bloque donde viven las dos entradas:

```rust
fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let plano = String::from("túnel bajo el banco");
    {
        let rumor = String::from("ventana");
        let elegido = mas_largo(plano.as_str(), rumor.as_str());
        println!("{elegido}");
    }
}
```

R14.4 cambia solo dónde se usa el resultado:

```rust
fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let plano = String::from("túnel bajo el banco");
    let elegido;
    {
        let rumor = String::from("ventana");
        elegido = mas_largo(plano.as_str(), rumor.as_str());
    }
    println!("{elegido}");
}
```

**Respuesta (R14.4):** no compila.

```text
error[E0597]: `rumor` does not live long enough
  --> src/main.rs:10:45
   |
 9 |         let rumor = String::from("ventana");
   |             ----- binding `rumor` declared here
10 |         elegido = mas_largo(plano.as_str(), rumor.as_str());
   |                                             ^^^^^ borrowed value does not live long enough
11 |     }
   |     - `rumor` dropped here while still borrowed
12 |     println!("{elegido}");
   |                ------- borrow later used here
```

| Opción incorrecta | Por qué tienta |
|---|---|
| Compila: `elegido` será `plano`, que es más largo y vive hasta el final | Es **el** distractor de esta parada: razona sobre el valor que saldrá al ejecutar |
| Compila: `'a` hace que `rumor` viva lo necesario | Cree que la anotación alarga el tiempo de vida de un valor |
| No compila: `let elegido;` sin valor | Recuerda el E0381 de la parada 1, pero aquí sí recibe valor antes de leerse |

**Explicación.** El Escribano no ejecuta nada: por la firma, `elegido` **podría** ser `rumor`, y `'a`
es la vida de la entrada más corta. La anotación no alarga la vida de `rumor`: solo describe la
relación para que el Escribano la compruebe.

**Pistas.**

1. *Estetoscopio:* «¿Qué dice `'a` sobre la vida del resultado? ¿Hasta qué línea vive `rumor`?»
2. *Rayos X:* resalta las líneas 9, 11 y 12 y la lámina L17 muestra el hilo de latón que ata las dos
   entradas a la salida, sin dibujar la cinta de `elegido` (dónde termina es la respuesta).
3. *Chuleta:* un caso parecido que se arregla devolviendo un dato propio.

```rust
fn primera<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a <= b { a } else { b }
}

fn main() {
    let lista = String::from("ladrones");
    let resultado;
    {
        let otra = String::from("banda");
        // Se usa dentro del bloque, donde viven las dos entradas atadas por 'a.
        resultado = primera(lista.as_str(), otra.as_str()).to_string();
    }
    // «to_string()» encarga un String propio: ya no depende de «otra».
    println!("{resultado}");
}
```

Imprime `banda` (la que va antes en el diccionario).

[Detalle: temario, capítulo 14](plan/secciones/pedagogia-temario.md#318-capítulo-14-la-torre-del-reloj-lifetimes)
y [retos](plan/secciones/pedagogia-temario.md#514-capítulo-14-lifetimes)

### 2.7.15 Parada 14: La Maqueta (pruebas automáticas)

En un almacén abandonado hay una maqueta a escala del Banco Central donde la banda ensaya el golpe del siglo.
Aquí la inspectora enseña las pruebas («Yo no me fío: compruebo») y el Palanca descubre que probar
sirve: es su arco de redención. Tres cajas de 4 ruedas, sin caja blindada.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 11 (escribir pruebas, controlar su ejecución, organizarlas) | `etapa11_pruebas` | 9 | 25 | 1,5 h | L18 | Parada 11 (recomendable la 12) |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Escribir pruebas con `#[test]`, `assert!`, `assert_eq!`, `assert_ne!` y mensajes propios | Caja del distrito `J15` |
| 2 | Leer una prueba fallida (`left` y `right`) y localizar el error | R15.1 y R15.4 |
| 3 | Probar pánicos con `#[should_panic(expected = "...")]` sabiendo que `expected` es un **fragmento** | R15.3 |
| 4 | Escribir pruebas que devuelven `Result` y usan `?` | R15.6 |
| 5 | Organizar pruebas en `#[cfg(test)] mod tests` con `use super::*;` y arreglar E0425 | R15.5 |
| 6 | Derivar `PartialEq` y `Debug` para comparar tipos propios | R15.2 |
| 7 | Aplicar el ciclo rojo, verde, mejorar; distinguir pruebas unitarias de pruebas de integración | Proyecto final |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C15.1 | `#[test]` y `cargo test` |
| C15.2 | `assert!`, `assert_eq!`, `assert_ne!`; mensajes propios |
| C15.3 | Leer la salida de una prueba fallida |
| C15.4 | `#[should_panic(expected = "...")]` |
| C15.5 | Pruebas que devuelven `Result` |
| C15.6 | `#[cfg(test)]`, `mod tests` y `use super::*;` |
| C15.7 | Pruebas unitarias frente a pruebas de integración (`tests/`) |
| C15.8 | Ciclo rojo, verde, mejorar (TDD) |
| C15.9 | `#[derive(PartialEq, Debug)]` para poder comparar |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Cómo se ataca |
|---|---|
| Las pruebas se ejecutan en orden | Lámina: se encienden a la vez y terminan en orden variable |
| Si las pruebas pasan, no hay errores | R15.4 y la caja del distrito (chapuzas) |
| `left` es siempre «lo que obtuve» y `right`, «lo esperado» | R15.1: son solo etiquetas de los dos argumentos |
| `expected` tiene que coincidir con el mensaje entero | R15.3 |
| Las pruebas son cosa de expertos | Tono del plan del Jefe: «un ayudante que revisa la cerradura» |

**Errores de `rustc` y de las pruebas que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| E0425 | ``cannot find function `bonus` in this scope `` con `help: consider importing this function` | Olvidar `use super::*;` |
| E0369 | ``binary operation `==` cannot be applied to type `Pista` `` con ``help: consider annotating `Pista` with `#[derive(PartialEq)]` `` | `assert_eq!` sin `PartialEq` |
| E0277 | `` `Pista` doesn't implement `Debug` `` | `assert_eq!` sin `Debug` |
| Prueba | ``assertion `left == right` failed`` con `left: 0` y `right: 10` | Prueba fallida |
| Prueba | `note: panic did not contain expected string` | `should_panic` con un texto que no está en el mensaje |

**Lámina L18: «Ensayos en La Maqueta».**

1. Cada `#[test]` es un **ensayo** con su nombre en un letrero, en español.
2. Al pulsar «Pasar las pruebas», los ensayos se ejecutan a la vez y terminan en orden variable:
   verde con ✓ si salen bien, rojo con ✕ si fallan.
3. Al pulsar un ensayo rojo, la inspectora despliega su parte en dos columnas, `left` y `right`,
   con la diferencia resaltada carácter a carácter.
4. `should_panic`: el ensayo solo se pone verde si **llega la inspectora** (hay pánico) y su mensaje
   contiene el fragmento esperado, que se ve subrayado dentro del mensaje real (o se ve que falta).

**Caja del distrito `J15`: «Las chapuzas del Palanca»** (pruebas de mutación). La función `repartir`
es correcta y tú escribes sus pruebas. Después, el Palanca cuela en la maqueta **tres chapuzas**
(versiones con un fallo sutil). Ganas si tus pruebas fallan con cada chapuza y pasan con la versión
buena.

- **Web:** elegir, de una lista de 6 aserciones, las que descubren cada chapuza.
- **Escritorio:** escribir las pruebas reales. El taller no usa libtest para las pruebas del
  jugador, porque en `wasm32-wasip1` libtest marca como ignoradas las pruebas con `should_panic`
  (6.10.4): lee las funciones `#[test]` con `syn`, ejecuta cada una en su propia instancia y
  distingue pánico esperado, pánico con otro mensaje y ausencia de pánico.
- **Al abrirla:** pestillo 14, la insignia «Ensayo general» y el encargo de la etapa 11.

#### Rueda de ejemplo: R15.4 «El vigilante que se ve a sí mismo» (encontrar el *bug*, N3, C15.3 y C04.6)

La prueba `codigo_sin_repetidos` falla. Toca la línea culpable y arréglala.

```rust
fn digitos_distintos(codigo: &[u8]) -> bool {
    for i in 0..codigo.len() {
        for j in 0..codigo.len() {
            if codigo[i] == codigo[j] {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codigo_sin_repetidos() {
        assert!(digitos_distintos(&[1, 2, 3]));
    }

    #[test]
    fn codigo_con_repetidos() {
        assert!(!digitos_distintos(&[1, 2, 1]));
    }
}
```

Salida real de las pruebas (`rustc --test`, ejecutadas con `--test-threads=1`; extracto. Con varios
hilos, el orden de las líneas `test ... ok` puede variar, y la CI compara el resultado de cada
prueba, no el texto entero, 6.8.3):

```text
running 2 tests
test tests::codigo_con_repetidos ... ok
test tests::codigo_sin_repetidos ... FAILED

failures:

---- tests::codigo_sin_repetidos stdout ----

thread 'tests::codigo_sin_repetidos' (21916) panicked at src/main.rs:18:9:
assertion failed: digitos_distintos(&[1, 2, 3])
```

**Respuesta:** la línea 3. Cuando `i == j`, el código compara un dígito consigo mismo y siempre
encuentra un «repetido». Arreglo: `for j in (i + 1)..codigo.len() {`. Con él pasan las dos pruebas
(verificado).

| Línea tentadora | Por qué tienta | Qué responde el juego |
|---|---|---|
| Línea 18 (la de la prueba que falla) | El pánico señala ahí | «La prueba solo avisa: el fallo está en la función que prueba.» |
| Línea 5 (`return false`) | Es la que da la respuesta equivocada | «Devuelve `false` porque la comparación de la línea 4 da `true` cuando no debería. ¿Qué valen `i` y `j` la primera vez?» |
| Línea 2 | El bucle de fuera parece raro | «El de fuera está bien: recorre todos los dígitos.» |

**Lo que enseña:** la prueba con repetidos **pasaba** aunque la función estaba mal. Una sola prueba
no basta: hacen falta casos que deban dar `true` y casos que deban dar `false`.

**Pistas.**

1. *Estetoscopio:* «¿Qué caso falla? Prueba a mano con `i = 0` y `j = 0`.»
2. *Rayos X:* acota a las líneas 2 a 4 y muestra la traza de la primera vuelta.
3. *Chuleta:* un *bug* parecido, ya resuelto, con su prueba.

```rust
/// Cuántas parejas distintas se pueden formar con `n` ladrones.
fn parejas(n: usize) -> usize {
    let mut total = 0;
    for i in 0..n {
        // «j» empieza después de «i»: nadie se empareja consigo mismo.
        for _j in (i + 1)..n {
            total += 1;
        }
    }
    total
}

#[test]
fn tres_ladrones_forman_tres_parejas() {
    assert_eq!(parejas(3), 3);
}
```

La prueba pasa.

[Detalle: temario, capítulo 15](plan/secciones/pedagogia-temario.md#319-capítulo-15-la-maqueta-pruebas-automáticas)
y [retos](plan/secciones/pedagogia-temario.md#515-capítulo-15-pruebas-automáticas)

### 2.7.16 Parada 15: La Conservera del Muelle (*closures* e iteradores)

Una fábrica de conservas con cintas transportadoras: las latas pasan por estaciones que las lavan,
las etiquetan o las retiran, y alguien las recoge al final. En una de las cintas se esconde el primo
de Ferro (escena secreta). Al abrir su caja del distrito se retira el último pestillo.

| Libro | Etapa | Llaves | Retos | Duración | Lámina | Requisitos |
|---|---|---|---|---|---|---|
| 13 (*closures*, iteradores, rendimiento) | `etapa12_iteradores` (el cuaderno del ladrón) | 10 | 40 | 2 h | L19 | Paradas 10, 13 y 14 |

**Objetivos medibles.**

| # | Objetivo | Evidencia |
|---|---|---|
| 1 | Escribir *closures* con parámetros que usan variables de su entorno | Predices R16.9 |
| 2 | Reconocer cuándo una *closure* modifica lo que captura (necesita `mut`) y arreglar E0596 | R16.4 |
| 3 | Elegir `iter()`, `iter_mut()` o `into_iter()` y predecir cuándo un `for` consume el vector | R16.7 |
| 4 | Encadenar adaptadores (`map`, `filter`, `enumerate`, `zip`, `rev`) y consumidores (`sum`, `count`, `collect`, `any`, `all`) y predecir el resultado | R16.2 y R16.6 |
| 5 | Explicar la **pereza**: nada ocurre sin consumidor y cada elemento recorre toda la cadena antes que el siguiente | R16.1 y R16.5 |
| 6 | Indicar el tipo de destino de `collect` | R16.3 |
| 7 | Ordenar con `sort_by` y reescribir bucles `for` como cadenas de iteradores | Caja del distrito `J16` |

**Conceptos en orden.**

| Llave | Concepto |
|---|---|
| C16.1 | *Closures*: `\|x\| x * 2`, captura del entorno |
| C16.2 | `Fn`, `FnMut`, `FnOnce` (reconocer); una *closure* que modifica necesita `mut` |
| C16.3 | `move` (avance) |
| C16.4 | `iter()`, `iter_mut()`, `into_iter()` y el `for` |
| C16.5 | Adaptadores: `map`, `filter`, `enumerate`, `zip`, `rev`, `take` |
| C16.6 | Consumidores: `sum`, `count`, `collect`, `any`, `all`, `max`, `find` |
| C16.7 | Pereza y procesamiento elemento a elemento |
| C16.8 | `collect` necesita saber el tipo de destino |
| C16.9 | `sort_by` y `sort_by_key` con *closures* |
| C16.10 | Reescribir bucles como cadenas (y al revés) |

**Ideas equivocadas que se atacan.**

| Idea equivocada | Reto |
|---|---|
| `map` se ejecuta en cuanto se escribe | R16.1 |
| Cada paso procesa toda la colección antes del siguiente | R16.5 |
| `iter()` da los valores, no referencias | R16.2 |
| Tras `for g in golpes`, `golpes` sigue disponible | R16.7 |
| `collect` adivina siempre el tipo | R16.3 |
| Una *closure* no puede usar variables de fuera | R16.9 |

**Errores y avisos de `rustc` que enseña.**

| Código | Mensaje real | Situación |
|---|---|---|
| Aviso | ``unused `Map` that must be used `` con `note: iterators are lazy and do nothing unless consumed` | `map` sin consumidor |
| E0283 | `type annotations needed` con ``note: the type must implement `FromIterator<u32>` `` | `collect()` sin tipo |
| E0596 | ``cannot borrow `disparar` as mutable, as it is not declared as mutable `` | *Closure* que modifica sin `mut` |
| E0382 | ``borrow of moved value: `golpes` `` con ``moved due to this implicit call to `.into_iter()` `` | Usar el vector tras recorrerlo por valor |

**Lámina L19: «La cinta transportadora de la Conservera».**

1. La colección es una **fila de latas**. `iter()` pone en la cinta pases de visita; `iter_mut()`,
   pases de obra; `into_iter()` entrega las llaves (el vector queda con el sello Movido).
2. `map` es una **estación** que transforma cada lata; `filter`, una operaria que deja pasar o retira
   latas; `sum`, `count`, `collect` y `for` son **quien recoge al final**.
3. **Pereza:** si nadie recoge al final, la cinta **no se mueve**, con la nota al margen real
   «iterators are lazy and do nothing unless consumed».
4. **Lata a lata:** la lata 1 recorre **todas** las estaciones antes de que entre la lata 2; un
   contador junto al código muestra el orden de los `println!`.
5. `collect` sin tipo: quien recoge llega con un carro con el cartel en blanco y el Escribano pregunta
   «¿En qué lo guardo, si me permite?» (E0283).
6. Una *closure* es una **navaja con bolsillo**: lleva pases o llaves de su entorno; si lleva un pase
   de obra, la navaja tiene que ser `mut`.

**Caja del distrito `J16`: «La cinta».**

- **Web:** reescribir 3 bucles `for` como cadenas de iteradores eligiendo piezas y predecir el
  resultado.
- **Escritorio:** escribir `abiertas`, `botin_total` y `ranking` sin bucles `for` (el validador
  comprueba que la palabra `for` no aparece dentro de esas funciones).
- **Al abrirla:** pestillo 15, la insignia «La cinta arranca» y el encargo de la etapa 12. Con los 15
  pestillos retirados se abre el Banco Central.

#### Rueda de ejemplo: R16.5 «Lata a lata» (predecir la salida, N3, C16.7)

```rust
fn main() {
    let total: u32 = [1, 2, 3]
        .iter()
        .map(|x| {
            println!("map {x}");
            x * 10
        })
        .filter(|x| {
            println!("filter {x}");
            *x > 10
        })
        .sum();
    println!("total {total}");
}
```

**Respuesta** (salida real):

```text
map 1
filter 10
map 2
filter 20
map 3
filter 30
total 50
```

| Opción incorrecta | Por qué tienta |
|---|---|
| `map 1`, `map 2`, `map 3`, `filter 10`, `filter 20`, `filter 30`, `total 50` | Así lo haría alguien a mano: primero todo un paso, luego el otro |
| Solo `total 50` | Cree que las *closures* de una cadena no imprimen nada |
| `total 60` | Suma todas las latas y olvida que el `filter` retira el 10 |

**Explicación.** Cada lata recorre **toda** la cinta antes de que entre la siguiente. Así no hace
falta guardar resultados intermedios, y por eso los iteradores de Rust son tan rápidos como un bucle
`for` (Libro 13.4).

**Pistas.**

1. *Estetoscopio:* «¿Cuándo entra la segunda lata en la cinta: al terminar todas las estaciones con
   la primera, o al terminar la primera estación con todas?»
2. *Rayos X:* la lámina L19 sigue a la lata `1` por todas las estaciones, con el contador de
   `println!` al lado.
3. *Chuleta:*

```rust
fn main() {
    let latas = ["atún", "sardina"]
        .iter()
        .map(|l| {
            println!("lavar {l}");
            l
        })
        .map(|l| {
            println!("etiquetar {l}");
            l
        })
        .count();
    println!("latas: {latas}");
}
```

Imprime `lavar atún`, `etiquetar atún`, `lavar sardina`, `etiquetar sardina` y `latas: 2`.

[Detalle: temario, capítulo 16](plan/secciones/pedagogia-temario.md#320-capítulo-16-la-conservera-del-muelle-closures-e-iteradores)
y [retos](plan/secciones/pedagogia-temario.md#516-capítulo-16-closures-e-iteradores)

---

## 2.8 El Banco Central: el proyecto final

Con los 15 pestillos retirados se abre el Banco Central de Herrumbre. Su cámara no guarda dinero,
sino un taller: el golpe del siglo consiste en **escribir tu propia cerradura**, un programa de línea
de órdenes completo que integra todo lo aprendido y que, al final, el juego usa de verdad. «La caja
del siglo no se abre: se escribe.»

| Libro | Duración | Requisitos | Botín | Al terminar |
|---|---|---|---|---|
| 12 (un proyecto de entrada y salida) y todo lo anterior | 4 a 6 horas | Los 15 pestillos | 100 monedas por fase y 500 al final | Rango 12, «Llave maestra de Herrumbre» (en la web o en escritorio); insignias «El golpe del siglo» (abrir la cámara) y, en escritorio, «La siguiente caja» (escribir y compilar tu cerradura) **[canon K80]** |

| Fase | Nombre | Qué se construye | Paradas que integra | Validación |
|---|---|---|---|---|
| `PF1` | La cerradura | `enum Pista { Exacto, Desplazado, Ausente }` con `Display` (`#`, `~`, `.`) | 8 y 12 | Pruebas ocultas |
| `PF2` | Las pistas | `evaluar(secreto: &[u8], intento: &[u8]) -> Vec<Pista>` | 6, 10 y 15 | Pruebas ocultas y al menos 4 pruebas propias |
| `PF3` | La entrada | `leer_combinacion` con su *enum* de errores (la caja `J12`) | 11 | Pruebas ocultas |
| `PF4` | La caja | `struct Caja` con historial e intentos, y `probar(&mut self, ...) -> Result<Vec<Pista>, ErrorCaja>` | 7 y 11 | Pruebas ocultas |
| `PF5` | El chivato | Programa que busca palabras en la radio de la policía: argumentos, lectura de archivo, variable de entorno `IGNORAR_MAYUSCULAS`, errores por la salida de error y código de salida | Libro 12, paradas 9, 11, 13 y 15 | Pruebas de integración que ejecutan el programa |
| `PF6` | El gran golpe | **Tu cerradura dentro del juego:** el juego ejecuta tu programa como módulo WASM con entrada y salida por tuberías (una línea por intento, `<secreto> <intento>`; respuesta, las pistas o `ERROR <motivo>`) y juega el atraco con ella. Si responde distinto que la cerradura del Jefe, salta la alarma y se enseña el caso **[canon K43]** | Todo | Partida completa sin discrepancias. Como cada línea trae el secreto, no hay estado que guardar: basta **una ejecución por atraco, con todos los turnos de una vez** [verificado en S10] (6.10.8) [usuario rev. 1.7] |

**En la web**, el «golpe guiado» recorre cada fase con ordenar líneas, huecos y predicciones, y el
atraco final se juega con la cerradura de referencia. Abrir la cámara en la web también da el rango
12.

**Un vistazo a la fase 1** (solución de referencia reducida; la prueba pasa con `rustc --test`):

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pista {
    Exacto,
    Desplazado,
    Ausente,
}

impl fmt::Display for Pista {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let simbolo = match self {
            Pista::Exacto => '#',
            Pista::Desplazado => '~',
            Pista::Ausente => '.',
        };
        write!(f, "{simbolo}")
    }
}

#[test]
fn cada_pista_tiene_su_simbolo() {
    let fila: String = [Pista::Exacto, Pista::Desplazado, Pista::Ausente]
        .iter()
        .map(|p| p.to_string())
        .collect();
    assert_eq!(fila, "#~.");
}
```

**Un momento pedagógico de la fase 5** [verificado en S10]. En el taller, tu programa corre
aislado como `wasm32-wasip1` dentro de wasmtime, y ahí el error de un archivo que no existe lo
traduce WASI: el texto sale **en inglés** y con otro código del sistema, exactamente
`No such file or directory (os error 44)`. Intentar salir de la carpeta del reto da otro error,
`Operation not permitted (os error 63)`: no es que el archivo no exista, es que no te dejan. Ejecutado
fuera del juego, con `cargo run` en Windows, el mismo programa da el mensaje del sistema en español
(`El sistema no puede encontrar el archivo especificado. (os error 2)`, verificado en el temario).
La diferencia es la lección: el mensaje de un error de archivo lo pone el sistema donde corre el
programa, no Rust; los de la biblioteca estándar (como `ParseIntError`) salen siempre en inglés.

**Rúbrica del proyecto (escritorio)**, con los metales de las insignias **[canon K38]**:

| Criterio | Latón | Plata | Pan de oro |
|---|---|---|---|
| Funciona | Pasan las pruebas ocultas de las fases 1 a 4 | Y la fase 5 | Y el gran golpe sin discrepancias |
| Pruebas propias | 4 o más | 8 o más, con casos límite (vacío, repetidos, tildes) | Además descubren las chapuzas del Palanca |
| Errores | Sin pánicos con lo que escribe el jugador | Mensajes claros en español | `Display` propio para los errores |
| Legibilidad | Compila sin avisos de `rustc` | Nombres claros, funciones de menos de 30 líneas (el taller las mide con `syn`) | Y comentarios de documentación (`///`) en todo lo público, sin avisos de `missing_docs` |
| Diseño | Todo en `main.rs` | Módulos en archivos separados (`mod pistas;` con `pistas.rs`), que el taller compila juntos | Biblioteca (`lib.rs`) más binario: el taller compila primero la biblioteca (`rustc --crate-type lib`) y después el binario con `--extern` [verificado en S10] |

Todo lo de la rúbrica lo puede medir el taller tal como está diseñado (6.10.5): `rustc` directo,
varios archivos y dos invocaciones para la biblioteca. No usa `cargo clippy`, que necesita Cargo;
quien quiera puede pasarlo por su cuenta. Pan de oro en todos los criterios da la insignia «Trabajo
de orfebre». La rúbrica la calcula el núcleo; nunca bloquea nada ni compara con otras personas.

[Detalle: temario, «proyecto final: el golpe del siglo»](plan/secciones/pedagogia-temario.md#75-proyecto-final-el-golpe-del-siglo-banco-central)

---

## 2.9 Maestría y repaso espaciado

### 2.9.1 Qué se mide

- **La unidad es la llave** (el concepto), no el reto. Cada reto lleva de 1 a 3 llaves; la primera
  es la principal y es la que cambia de estado.
- **Cada distractor está etiquetado** con la idea equivocada que representa y con su llave. Si en un
  reto de la parada 6 eliges el distractor «los enteros también se mueven», el fallo se anota también
  en `C05.6` (tipos `Copy`). Así el juego sabe qué idea falla, no solo qué pregunta.
- Por cada llave se guarda: su caja de Leitner, la fecha del próximo repaso, los tipos de reto
  acertados en limpio, los días distintos con acierto limpio, los fallos seguidos y la marca
  permanente «estuvo pulida». Todo se guarda en la partida, en tu equipo: no hay cuentas en la v1
  **[canon K79]**. Los datos de uso, si decides compartirlos, son otra cosa: nunca sirven
  para restaurar ni sincronizar una partida (2.10.3 y 6.11.6) [usuario U04].

### 2.9.2 El algoritmo: Leitner de 6 escalones con tres ajustes

Leitner es un método de repaso: cada llave vive en un escalón numerado (una «caja de Leitner») y,
cuanto más alto, más se tarda en volver a preguntarla. El algoritmo canónico es el de sistemas con
tres ajustes, verificado con 20 pruebas en `rustc` 1.100 **[canon K35]**.

Los intervalos son 0, 1, 3, 7, 16 y 35 días. La tabla de las seis cajas con el aspecto de cada llave,
las reglas de subida y bajada y el óxido están en el capítulo 3
([3.7.2](#372-la-talla-cajas-de-leitner) y [3.7.3](#373-el-óxido)); el diagrama resume cómo se mueve
una llave:

```mermaid
stateDiagram-v2
    direction LR
    [*] --> C0: llave nueva
    C0 --> C1: primer acierto
    C1 --> C2: acierto limpio
    C2 --> C3: acierto limpio (como mucho una subida al día)
    C3 --> C4: acierto limpio
    C4 --> C5: acierto limpio
    C2 --> C1: fallo
    C3 --> C1: fallo
    C4 --> C2: fallo (caída amortiguada)
    C5 --> C2: fallo (caída amortiguada)
    note right of C4
        Pulida si además hay aciertos limpios
        en 2 tipos de reto y en 2 días distintos
    end note
```

Lo que importa para enseñar está en tres reglas finas que mejoran el Leitner básico: **como mucho una
subida al día desde la caja 2** (tres aciertos en la misma tarde no son memoria a largo plazo),
**acertar la variante que vuelve tras un fallo no sube** (mide memoria a corto plazo) y **la caída
amortiguada** (lo que estuvo dominado vuelve a la caja 2, no a la 1, porque se reaprende antes). Y
una promesa: **no jugar nunca baja una llave**; solo aparece el óxido, que va aparte de la talla
**[canon K66]**. El porqué de cada regla, con sus valores exactos, está en
[3.7.2](#372-la-talla-cajas-de-leitner).

En el llavero, una llave que baja se explica así: «Esta llave volverá antes al repaso», nunca «has
perdido».

### 2.9.3 De la corrección a la llave

Cada evaluación produce un resultado para el dominio (motor §2.6, ajustado al canon):

| Lo que pasó en la rueda | Resultado para la llave |
|---|---|
| Acierto al primer intento, sin pistas, con «Lo sé» o «Creo que sí» y la pregunta del porqué bien (si sale). En los retos de elegir N1 y N2 con el selector oculto, la pregunta del porqué sale siempre | Limpio |
| Acierto con «Lo dudo» o con la pregunta del porqué mal | Con dudas (se queda) |
| Acierto con estetoscopio | Con pistas (1): se queda |
| Acierto con rayos X o chuleta | Con pistas (2 o 3): baja un escalón |
| Fallo, «casi» | Fallo: a la caja 1 (a la 2 si estaba en la 4 o la 5) |
| «No lo sé todavía» | No sube; desde la caja 3 baja una; repaso mañana. Siempre mejor que un fallo **[canon K86]** |
| Fallo con el silenciador puesto | Fallo normal (el silenciador solo evita el piloto) |
| Respuesta desconocida en la web | Intento neutro; el siguiente acierto de esa rueda cuenta como «con chuleta» |
| Caja del distrito escrita en escritorio | Lo que digan las pruebas ocultas (tipo `EscribirCodigo`) |

### 2.9.4 El trabajito de la noche

El repaso diario se presenta como «la caja de la trastienda»: una caja pequeña sin alarmas con las
llaves que tocan hoy.

Cómo se arma (qué llaves entran, cuántas ruedas, el intercalado, lo que sobra y la puesta al día tras
más de 7 días sin jugar) está en [3.7.4](#374-el-trabajito-de-la-noche-cómo-se-arma-un-repaso). Para
la pedagogía cuentan tres rasgos:

1. **Una rueda por llave y de un tipo distinto al último usado con ella**, no vista en los últimos 14
   días: así se recuerda el concepto y no la pregunta.
2. **Intercalado:** nunca dos ruedas seguidas de la misma parada si se puede evitar, y hasta 2 ruedas
   nuevas de la parada en curso para que el repaso también avance.
3. **Sin culpa:** lo que sobra espera sin perder nada («Hoy, 8 llaves. Las otras 6 esperan sin
   prisa.») y cada repaso terminado suma una a las **noches trabajadas**, un total que nunca baja.
   **No hay rachas** ni contadores que vuelvan a cero **[canon K36]**. La recompensa en botín y en
   oficio está en [3.5](#35-economía-del-botín) y [3.6.1](#361-de-dónde-sale-el-oficio).

En escritorio puede haber un recordatorio opcional, apagado por defecto [usuario U17]; en la web, no
hay notificaciones.

**La mesa de trabajo** (práctica libre de una llave, desde la primera llave tallada): sin alarmas ni
botín y con pistas gratis. Si la llave no está vencida, no cambia su caja (un fallo adelanta el
repaso a mañana) y da 5 de oficio por rueda, hasta 100 al día.

### 2.9.5 Adaptación: cuando alguien se atasca y cuando le sobra nivel

El juego responde a cada señal de atasco o de nivel sobrado con una ayuda concreta y una frase de
Reme o del Jefe. La tabla completa de señales, respuestas y frases está en
[3.6.6](#366-ajuste-automático-el-ojo-del-jefe); el refuerzo de Reme, en
[3.4.5](#345-el-refuerzo-de-reme); «Bajar una marcha» tras la alarma general, en
[3.3.3](#333-alarmas); y las tres dificultades (Aprendiz, Oficial y Maestro), que se cambian cuando
quieras sin perder nada y que ninguna insignia exige, en
[3.6.5](#365-dificultad-aprendiz-oficial-y-maestro). Desde la pedagogía, todas siguen las mismas
reglas:

- **La ayuda llega por el concepto, no por la pregunta.** Dos fallos seguidos en la misma llave
  traen el refuerzo de Reme («A mí también me costó. Vamos a verlo en la lámina.»). El mismo
  distractor elegido dos veces en retos distintos se convierte en una **idea a revisar**, con su par
  de contraste y su nota en el Cuaderno.
- **Bajar el nivel nunca bloquea ni castiga.** Si el acierto al primer intento cae por debajo del
  60 % en las 10 últimas ruedas del distrito, salen variantes más guiadas, la lámina queda visible
  hasta la línea anterior a la decisiva y se ofrece releer el plan del Jefe. El objetivo es mantener
  ese acierto entre el 70 % y el 85 %.
- **Subir también es una opción.** Con más del 90 % sin pistas en las dos primeras cajas se ofrece el
  **examen de acceso** para ir directo a la caja del distrito.
- **El ajuste es transparente:** el resumen y el expediente dicen cuándo el Jefe ha preparado ruedas
  más guiadas. No hay dificultad secreta.

[Detalle: sistemas, «dominio por concepto y el llavero»](plan/secciones/sistemas-de-juego.md#47-dominio-por-concepto-y-el-llavero),
[repetición espaciada](plan/secciones/sistemas-de-juego.md#48-repetición-espaciada-concreta) y
[canon d.8](plan/canon.md#d8-dominio-repaso-espaciado-y-óxido-algoritmo-canónico)

---

## 2.10 Evaluación y métricas

### 2.10.1 Tipos de evaluación

| Tipo | Cuándo | Qué es | Efecto |
|---|---|---|---|
| **Diagnóstica** (opcional) | Al entrar en una parada sin empezar | **Prueba de acceso**: 8 ruedas N2-N3, sin pistas ni alarmas | Con 7 de 8, la parada queda **convalidada** y se abre la siguiente |
| **Diagnóstica** (ofrecida) | Tras 2 cajas con más del 90 % sin pistas | **Examen de acceso**: 5 ruedas N3 | Con 4 de 5, directo a la caja del distrito |
| **Formativa** | Cada rueda | Feedback inmediato y Leitner | No bloquea nada |
| **De consolidación** | Antes de la caja del distrito, si hay llaves flojas | **Revisión del Jefe**: 2 ruedas por llave floja, sin alarmas | **Nunca bloquea** |
| **Sumativa** | Final de cada parada | **La caja del distrito**: montaje en la web o código real en escritorio | Retira el pestillo. No hay prueba de salida aparte **[canon K40]** ni rango por distrito **[canon K38]**: su papel lo cumple el **pestillo dorado** (todas las llaves del distrito pulidas alguna vez) |
| **De retención** | Repasos con intervalo de 7 días o más | Aciertos en las cajas de Leitner 3 a 5 | Base de la métrica de retención |
| **De transferencia** | Escritorio | Cajas del distrito escritas, encargos del taller, proyecto final | Insignia «Código real» y métrica de transferencia |

### 2.10.2 Lo que ves de tu progreso

Todas las barras las calcula el núcleo; la interfaz solo las pinta.

| Métrica | Qué mide | Dónde |
|---|---|---|
| Llaves pulidas | Llaves que cumplen el dominio, por aro (parada) y en total, de 148 | Llavero, plano, expediente |
| Acierto al primer intento | Aciertos sin pistas al primer intento, por parada | Expediente |
| Uso de pistas | Ruedas con alguna pista, por herramienta | Expediente |
| Retención | Acierto en repasos con intervalo de 7 días o más | Expediente |
| Calibración | Acierto cuando marcaste «Lo sé» frente a «Lo dudo»; aviso si con «Lo sé» baja del 80 % | Expediente |
| Ideas a revisar | Distractores elegidos 2 o más veces sin corregir después, con enlace a su par de contraste | Cuaderno |
| Lectura de errores | Arreglos resueltos sin pistas; en escritorio, compilaciones hasta compilar | Expediente, insignia «Con el favor del Escribano» |
| Llaves que piden repaso | Vencidas y minutos estimados (70 s por rueda) | Portada, plano, llavero |
| Avance del golpe | Ruedas obligatorias alineadas alguna vez, de 226 | Expediente |

Reglas de presentación: cada cifra con su texto, no solo con color; con menos de 10 casos, «3 de 7» y
no porcentajes; **ninguna comparación con otras personas**; ninguna racha; y siempre una acción
sugerida («Repasar las 3 llaves con óxido»).

### 2.10.3 Datos para mejorar los retos

Sin tu permiso no sale ningún dato del equipo. Los retos se calibran con **tres fuentes**: tus
sesiones de prueba con su diario de sesión (7.6.8) [usuario FP9], tu ronda 0 y, desde la
publicación del MVP, los **datos de uso**
(seudónimos: sin nombre, con un número de sesión al azar) de quien decide compartirlos
[usuario U04] (diseño completo en 6.11.6). Los datos de uso vienen apagados, se piden una sola vez por partida, en el plano y después del prólogo (4.11.8), y
nunca llevan lo que escribes, tu alias, tu código ni tus ajustes de presentación y de
accesibilidad. Con esas fuentes, cada reto se revisa así:

| Métrica por reto | Umbral de alarma | Acción | Fuente (entre paréntesis, el n mínimo de los datos de uso) |
|---|---|---|---|
| Acierto al primer intento (p) | p < 0,30 | Revisar: demasiado difícil o ambiguo | Tus sesiones y tu ronda 0; datos de uso: ruedas vistas por primera vez y sin pistas (30) |
| | p > 0,95 en N2 o N3 | Demasiado fácil: subir de nivel o retirar | Las mismas |
| Discriminación (relación entre acertar el reto y el dominio global) | Menor que 0 | Reto defectuoso: revisar ya | Datos de uso (con una sola persona no se puede medir): una aproximación dentro de cada sesión, que compara acertar el reto con acertar el resto de ruedas de esa parada (30 sesiones) [estimación] |
| Reparto de distractores | Un distractor elegido por menos del 3 % | Sustituirlo por uno más plausible | Datos de uso (con una sola persona no se puede medir): opciones elegidas e idea equivocada reconocida (50 respuestas incorrectas) |
| Tiempo mediano | Más de 3 veces la mediana de su tipo y nivel | Revisar longitud o redacción | Tus sesiones; datos de uso (30) |
| «Mi respuesta también vale» | 3 o más reclamaciones | Compilarla en la CI y, si vale, añadirla | Tus sesiones, *issues* y «Exportar propuestas» (2.4.5); datos de uso: 3 o más respuestas desconocidas en un reto (3) |

**Reglas para usar los datos de uso** [usuario U04]:

- **Ningún reto se toca solo por los datos de uso.** Solo comparte quien quiere, y quien comparte
  puede jugar distinto de quien no (autoselección, R61). Cada aviso se cruza con tus sesiones y con
  tu ronda 0; si coinciden, se abre un *issue* `datos-R01.2` con la gravedad de 7.6.10.
- **«Mi respuesta también vale» solo dice qué reto mirar.** Lo tecleado nunca se envía: los datos
  de uso cuentan las respuestas desconocidas de cada reto, pero no traen la respuesta. La respuesta
  concreta sale de tus sesiones o de un *issue*.
- **Por debajo del n mínimo, la consulta no marca nada** [propuesta], y cada informe dice cuántas
  sesiones hay detrás.
- **Distractores e ideas equivocadas:** un distractor que baja del 3 % se sustituye por otro más
  plausible del catálogo de malentendidos; un malentendido que aparece mucho en las respuestas
  tecleadas pasa a ser distractor de otro reto o un par de contraste.
- **Dificultad:** p < 0,30 en un reto N1 o N2 lleva a revisar la redacción y las pistas antes que a
  bajar el nivel.
- **Sesiones, no personas.** El número de sesión cambia en cada sesión y no hay identificadores
  persistentes: los datos de uso no siguen a nadie de un día a otro. Lo que exige unir el juego con
  una persona (el pre y post test, la retención a dos semanas, «¿Volverías mañana?») sale de tus
  sesiones de prueba (2.10.4 y 7.6.8) [usuario FP9].
- **La misma cuenta para las dos fuentes:** `cargo xtask diario analizar` y
  `cargo xtask datos informe` usan las métricas del *crate* `datos-uso` [propuesta].

**Cuándo se miran.** Cada semana, en un informe solo con agregados; a las 6 semanas de publicar
(mediados de julio de 2027), el primer informe de calibración de las paradas 0 a 2, para corregir
esos retos en una `v0.1.x` y para que los de las paradas 3 a 6 no repitan sus errores [propuesta]; y
en cada cierre de hito. Al cerrar H1 todavía no hay datos de uso, porque la publicación en el dominio
principal es ese mismo día [usuario U05]: la calibración del MVP sale de tu sesión de H1 y de tu ronda
0 [usuario FP9].

### 2.10.4 Evaluación del diseño: el piloto

- **Participante:** tú, el autor del proyecto, que aprendes Rust desde cero. No hay probadores
  externos ni gratificación [usuario FP9] (U13 queda sin objeto): juegas como «probador cero» cada
  distrito antes de estudiarlo [usuario U15] y una sesión de prueba en cada hito, con el diario de
  sesión (7.6.8). Después de publicar, los datos de uso dicen cómo juegan los demás (2.10.3).
- **Pre y post test:** 20 preguntas paralelas (mismos conceptos, distinto código) de las paradas 0 a
  6, preparadas por un agente y que no ves antes: el pre-test, al empezar H2, antes de tu ronda 0
  de la parada 3; el post-test, en la sesión de H2.
- **Pensar en voz alta** en las paradas 0, 5 y 6, las de más riesgo.
- **Criterios de éxito:** post test del 70 % o más; ganancia normalizada de 0,4 o más; retención a
  dos semanas del 60 % o más; ninguna lámina que anotes como confusa llega a publicarse sin
  rediseñar. Como con los meses dejas de ser un principiante «puro», estas cifras orientan y se
  contrastan con los datos de uso en cuanto los hay (R63).

[Detalle: temario, «evaluación métricas y proyecto final»](plan/secciones/pedagogia-temario.md#7-evaluación-métricas-y-proyecto-final) y
[barras de progreso](plan/secciones/sistemas-de-juego.md#71-catálogo-de-métricas)

---

## 2.11 El enlace con `examples/` y con el Libro

### 2.11.1 Las 14 etapas del juego de terminal

El repositorio ya tiene un Revientacajas de terminal construido en 14 etapas (`examples/`), cada una
un programa completo y jugable con RETOS y PISTAS en sus comentarios. En el juego aparecen en el
**taller** (solo escritorio) y como lectura recomendada al final de cada plan del Jefe.

| Parada | Etapas | Orden | Qué aporta |
|---|---|---|---|
| 0 y 1 | 01 | `cargo run --example etapa01_hola` | `fn main`, `println!`, `let`, `let mut` |
| 2 | 01 y 02 | `cargo run --example etapa02_primera_caja` | Tipos, `parse`, leer del teclado |
| 3 | 04 | `cargo run --example etapa04_pistas` | Funciones propias con parámetros y retorno |
| 4 | 02 y 03 | `cargo run --example etapa03_alarma` | `if`, `loop`, `break`, contadores |
| 5 y 6 (sala A) | 07 | `cargo run --example etapa07_struct_caja` | La metáfora de dar y prestar la caja |
| 6 (sala B) | 04 | `cargo run --example etapa04_pistas` | `texto_a_digitos(&texto)` recibe un `&str` |
| 7 | 07 | `cargo run --example etapa07_struct_caja` | `struct Caja` e `impl` |
| 8 | 06 y 08 | `cargo run --example etapa08_enums` | `Option`, `Result`, `match`, *enums* con datos |
| 9 | 05 y 09 | `cargo run --example etapa09_modulos` | *Crates*, `Cargo.toml`, `mod`, `pub`, `use` |
| 10 | 04 y 14 | `cargo run --example etapa14_hashmap` | `Vec`, `HashMap`, `entry().or_insert()` |
| 11 | 06 y 13 | `cargo run --example etapa13_archivos` | `Result`, `?`, `map_err`, archivos |
| 12 | 10 | `cargo run --example etapa10_traits` | *Traits*, `Box<dyn Trait>`, `Display` |
| 13 | Ninguna | No aplica | No hay etapa de *lifetimes*; crear una es la decisión [usuario U14] (recomendación: no en la v1) |
| 14 | 11 | `cargo test --example etapa11_pruebas` | `#[test]`, `assert_eq!`, `#[cfg(test)]` |
| 15 | 12 | `cargo test --example etapa12_iteradores` | *Closures*, `map`, `filter`, `count` |
| ★ | `src/`, 13 y 14 | `cargo run` | El juego de terminal completo, en módulos. Sin instalar nada, se juega en línea en `revientacajas-terminal.joseardiles.online` desde el MVP (modo clásico) [usuario U05] |

La columna «Orden» es para practicar fuera del juego: `cargo run` compila para tu sistema y, en
Windows, necesita además las Build Tools de Visual Studio (sin ellas falla al enlazar, con
``linker `link.exe` not found``). Por eso en la web la orden va con la nota «Necesitas Rust
instalado; en Windows, también las Build Tools de Visual Studio» y un enlace a la guía de
instalación, y en escritorio el botón es «Abrir la etapa en el taller», que la compila a WASM sin
necesitar nada más (las etapas con `rand` usan el módulo `azar` de la plantilla, 6.10.5).

### 2.11.2 El taller (solo escritorio)

- **Nunca toca el repositorio.** Las 14 etapas van dentro del programa, ya con el módulo `azar` en lugar de
  `rand`. El código a medias se guarda como un pequeño proyecto Cargo por reto o por etapa, en
  `%LOCALAPPDATA%\online.joseardiles.revientacajas\taller\<reto>\`, para poder abrirlo en un editor.
  No es `%LOCALAPPDATA%\Revientacajas\`: ahí se instala el juego, y una actualización podría borrarlo.
  «Restaurar el original» quita ese proyecto.
- **Botones:** «Compilar y probar» (`Ctrl` + `Intro`), «Abrir en mi editor» (se recomienda la
  extensión rust-analyzer) y «Restaurar el original».
- **Encargos:** cada RETO de las etapas se convierte en un encargo T14 con validación automática
  cuando es posible.

| Validación | Ejemplo (etapa y reto del archivo) | Cómo se comprueba | Verificado en el temario |
|---|---|---|---|
| Sabotaje controlado | Etapa 01, reto 2: quitar `mut` de `let mut dinero` | Debe **no** compilar con E0384 | Sí: 3 errores E0384 |
| Sabotaje controlado | Etapa 07, reto 3a: quitar `mut` de `let mut caja` | Debe dar E0596 | Sí |
| Sabotaje controlado | Etapa 07, reto 3b: `fn mostrar(self)` | Debe dar E0382 | Sí |
| Pánico esperado | Etapa 01, reto 4: `dinero -= 1000;` en lugar de `dinero -= 40;` | Compila y al ejecutar da `attempt to subtract with overflow` | Sí |
| La salida contiene | Etapa 01, reto 1: cambiar «El Gato» por tu apodo | Compila y la salida contiene el apodo | Por implementar |
| Pruebas | Etapas 11 a 14 | Pasan las pruebas de la etapa | Por implementar |
| Manual | Retos abiertos («mejora el juego») | Casilla «Lo he hecho»; no cuenta para el llavero | No aplica |

Las etapas 05 en adelante usan la *crate* `rand`; en el taller se compilan sin red con el módulo `azar`
en su lugar (6.10.5) [usuario U12] [verificado en S10].

**Recorrido recomendado tras cada parada:** 1) el encargo del taller; 2) los ejercicios de Rustlings
equivalentes; 3) la lectura del capítulo del Libro.

### 2.11.3 El Libro en español y otros recursos

El Libro de Ferrán es *The Rust Programming Language*, enlazado en su traducción
<https://book.rustlang-es.org>, que conserva la numeración de la edición inglesa actual. En el
contenido, cada reto y cada plan del Jefe declara su capítulo (`libro = "4.1"`) y la herramienta de
enlaces genera la dirección: **ningún texto lleva una URL del Libro escrita a mano**.

| Parada | Páginas del Libro en español (`book.rustlang-es.org/...`) | Rustlings (carpeta) |
|---|---|---|
| 0 | `ch01-00-getting-started.html`, `ch01-02-hello-world.html`, `ch01-03-hello-cargo.html`, `ch03-04-comments.html` | `00_intro` |
| 1 | `ch03-01-variables-and-mutability.html` | `01_variables` |
| 2 | `ch03-02-data-types.html` | `04_primitive_types` |
| 3 | `ch03-03-how-functions-work.html` | `02_functions` |
| 4 | `ch03-05-control-flow.html`, `ch02-00-guessing-game-tutorial.html` | `03_if` |
| 5 | `ch04-01-what-is-ownership.html` | `06_move_semantics` |
| 6 (sala A) | `ch04-02-references-and-borrowing.html` | `06_move_semantics` |
| 6 (sala B) | `ch04-03-slices.html` | `09_strings` y `05_vecs` (en parte) |
| 7 | `ch05-01-defining-structs.html`, `ch05-02-example-structs.html`, `ch05-03-method-syntax.html` | `07_structs` |
| 8 | `ch06-01-defining-an-enum.html`, `ch06-02-match.html`, `ch06-03-if-let.html` | `08_enums`, `12_options` |
| 9 | `ch07-01-packages-and-crates.html` a `ch07-05-separating-modules-into-different-files.html` | `10_modules` |
| 10 | `ch08-01-vectors.html`, `ch08-02-strings.html`, `ch08-03-hash-maps.html` | `05_vecs`, `09_strings`, `11_hashmaps` |
| 11 | `ch09-01-unrecoverable-errors-with-panic.html` a `ch09-03-to-panic-or-not-to-panic.html` | `13_error_handling` |
| 12 | `ch10-01-syntax.html`, `ch10-02-traits.html`, `ch18-02-trait-objects.html` | `14_generics`, `15_traits` |
| 13 | `ch10-03-lifetime-syntax.html` | `16_lifetimes` |
| 14 | `ch11-01-writing-tests.html` a `ch11-03-test-organization.html` | `17_tests` |
| 15 | `ch13-01-closures.html`, `ch13-02-iterators.html` | `18_iterators` |
| ★ | `ch12-00-an-io-project.html` a `ch12-06-writing-to-stderr-instead-of-stdout.html` | `quizzes` |

Otros recursos que el juego enlaza: el **índice oficial de errores** de `rustc`, desde cada ficha del
Escribano; *Rust by Example* (en inglés); *Comprehensive Rust*, que tiene traducción al español
(<https://google.github.io/comprehensive-rust/es/>) y sirve como segunda explicación de propiedad y
préstamos; y el **Playground oficial** (<https://play.rust-lang.org>), que abre el código de un reto
corto en la infraestructura del proyecto Rust, con un aviso de que se sale a un sitio externo.

[Detalle: temario, «enlace con las 14 etapas de examples y recursos externos»](plan/secciones/pedagogia-temario.md#8-enlace-con-las-14-etapas-de-examples-y-recursos-externos)

---

## 2.12 Cómo se garantiza que lo que se enseña es verdad

La regla del motor es estricta: **lo que el juego afirma sobre un programa lo ha dicho antes
`rustc`**. Para cumplirla, la CI hace esto en cada cambio del contenido:

1. **`rustc` fijado por versión del juego.** Todos los mensajes coinciden con los de esa versión. En
   escritorio, si el `rustc` del jugador es otro, el Escribano avisa: «Esta ficha es de rustc 1.100;
   en tu versión puede cambiar alguna palabra».
2. **Cada reto declara qué dirá `rustc`** (tabla `[verificacion]`): si compila, no compila, entra en
   pánico o sus pruebas pasan o fallan; el **conjunto exacto** de errores (código y línea de la marca
   `^^^`), el conjunto exacto de avisos, la salida y el pánico. Si `rustc` dice otra cosa, la CI
   falla.
3. **Se compilan todas las respuestas cerradas:** cada respuesta aceptada de un hueco (debe compilar
   y dar la salida pedida), cada respuesta incorrecta conocida (debe fallar o dar otra salida), cada
   orden aceptado de las líneas, cada arreglo y cada combinación de la paleta de un `match`.
4. **Las pistas también se comprueban:** el estetoscopio y los rayos X no pueden contener la
   respuesta literal, y la chuleta se compila y no puede parecerse al reto en más de un 80 % de sus
   fichas.
5. **Los programas con salida se ejecutan dos veces**, en nativo y en `wasm32-wasip1` con el mismo
   *sandbox* del taller, y tres veces seguidas para exigir que la salida sea siempre la misma.
6. **Triple coherencia de las láminas** (§2.3) y **fichas del Escribano traducidas al compilar el
   contenido**, nunca en el navegador: cada mensaje publicado tiene su traducción completa.
7. **Impostores en el código real:** cada reto T13 trae soluciones erróneas a propósito que alguna
   prueba oculta tiene que cazar.
8. **Al cambiar de versión de Rust** (propuesta trimestral), la CI regenera las instantáneas y una
   persona revisa las diferencias antes de aceptarlas.
9. **El contenido lo redacta una persona o una IA, lo juzga la CI y lo aprueba alguien que lo
   juega.** Quien aprende Rust no puede ser el revisor técnico, pero sí el mejor revisor pedagógico.

**Verificación de este capítulo.** Se compilaron **65 programas** con `rustc` 1.100 (edición 2024)
como `src/main.rs` del *crate* `golpe`: los 17 ejemplos completos y sus variantes, las chuletas
nuevas, las opciones incorrectas cuyo error se cita (E0594, E0530, E0277, E0308, E0382...), los
ejemplos breves de los tipos T01, T10 y T12 y la fase 1 del Banco. Todas las salidas, fichas y
pánicos citados son los reales, salvo el número de hilo de los pánicos, que cambia en cada
ejecución. Los datos que se citan como «verificado en el temario» proceden de su propia comprobación
(166 bloques, 0 fallos).

[Detalle: motor, «pipeline de validación en CI»](plan/secciones/motor-de-retos-y-contenido.md#3-pipeline-de-validación-en-ci)

---

## 2.13 Pendientes de este capítulo

| # | Pendiente | Qué hay que hacer | Afecta a |
|---|---|---|---|
| 1 | Las llaves `C00.1` a `C00.9` no están enumeradas en el temario | **Lista aprobada tal cual el 18-12-2026** [usuario FP13], con las precisiones de 2.6. Queda incorporarla a `conceptos.toml` y al temario (tabla de llaves, objetivo de C00.7 y orden de R00.2), y que el agente de temario elija el reto de C00.8 | Contenido de la parada 0, llavero; tarea FP3 |
| 2 | El temario termina cada reto con un «remate» que el canon suprime (K32) | Reescribir la tercera pista de los retos como chuleta (caso parecido resuelto y compilado), como en los 17 ejemplos de este capítulo | Los 557 retos |
| 3 | En la paleta de R09.4, el temario pone `null` como ficha trampa porque «no existe en Rust» | Cambiarla: como patrón, `null` es un nombre nuevo que encaja con todo y **compila** con el aviso `unused variable: null` (verificado). Este capítulo usa `0` en su lugar | Temario §5.9; regla para quien escribe paletas |
| 4 | El motor convierte el acierto con silenciador en `ConPistas(2)` (motor §2.6) y su campo `descarta` deja que la chuleta elimine opciones (motor §1.9) | Ajustarlos a K30 y K31: el silenciador no cambia el resultado para la llave y ninguna pista descarta opciones. Si el silenciador se gasta cuando la combinación acierta ya está decidido: se gasta al probar, acierte o falle [usuario FP13] (3.4.6); queda escribirlo en sistemas §3.10 | Motor, núcleo, sistemas §3.10 |
| 5 | Correcciones del canon aún sin aplicar en `pedagogia-temario.md` (lista e.6): «con polvo», ganzúas de seguridad, modo Leyenda, rachas, rango por capítulo, prueba de salida, «alarma silenciosa», «calor policial», diploma «Graduado», remate, préstamo de Reme | Tarea FP3 de la Fase P. Este capítulo ya las aplica | Temario |
| 6 | El temario pide «capítulos 10 y 16» para el Banco Central | Ya resuelto por el canon: los 15 pestillos | Temario §7.5 |
| 7 | Las páginas del Libro en español no se pudieron abrir una a una (la web bloquea las peticiones automáticas) y no está probado el parámetro `edition=2024` del Playground | Comprobarlas en un navegador antes de enlazarlas | §2.11.3, `libro.toml` |
| 8 | Cada reto de elegir necesita sus tres razones para la pregunta del porqué (campo `[porque]`, 6.6.6) | Escribirlas; de los ejemplos de este capítulo solo R05.1 las trae | Contenido |
| 9 | La insignia `se_ve_mejor_asi` de sistemas aún habla del «refuerzo del Tuerto» | Cambiarla a «refuerzo de Reme» (K07) | Sistemas §6 |
| 10 | Límites del taller y fase 6 del Banco en WASM | **Hecho** en los *spikes* S2 y S10 (6.10.5 y 6.10.8) | T13, `PF5` y `PF6` |
| 11 | Decisiones del usuario que tocan la pedagogía | Ya decididas el 16-12-2026: U03, el MVP con las paradas 0 a 2 [usuario U03], y U04, datos de uso anónimos opcionales que se suman a tus sesiones de prueba para calibrar los retos (2.10.3) [usuario U04]. El 18-12-2026, FP9: no hay probadores externos y el piloto son tus sesiones (2.10.4), así que U13 (gratificación) queda sin objeto [usuario FP9]. Siguen pendientes U12 (encargos con `rand`), U15 (probador cero), U14 (etapa de *lifetimes*), U17 (recordatorio de repaso), U18 (contrarreloj) y U19 (temporada 2) | Calendario del contenido y de tus sesiones |
