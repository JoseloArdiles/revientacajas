# Pedagogía y temario: «Revientacajas, la escuela del golpe»

> Ajustada al canon 1.2 el 18-12-2026 (tarea FP3). Aplica también la decisión FP9 del 18-12-2026
> (plan 1.5): sin probadores externos, la evaluación del diseño la hace el propio autor (§7.4).

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Sección del plan maestro:** diseño instruccional y temario completo.
> **Para quién aprende:** una persona hispanohablante que nunca ha programado.
> **Alcance:** de cero absoluto a nivel intermedio de Rust (capítulos 1 a 13 del Rust Book, más avances puntuales de los capítulos 18 y 19).
> **Fecha:** 16 de diciembre de 2026.
> **Verificación técnica:** todos los programas Rust de este documento se compilaron y ejecutaron con **rustc 1.100.0 (0ef1bc386 2026-11-09), edition 2024**, en Windows 11. Los mensajes de error que aparecen son los reales de esa versión (ver [§9](#9-verificación-técnica-y-mantenimiento-del-banco-de-retos)).

---

## Índice

- [0. Resumen y decisiones clave](#0-resumen-y-decisiones-clave)
- [1. Principios pedagógicos y cómo se convierten en mecánicas](#1-principios-pedagógicos-y-cómo-se-convierten-en-mecánicas)
- [2. Capítulo 0: «La entrevista» (para quien nunca ha programado)](#2-capítulo-0-la-entrevista-para-quien-nunca-ha-programado)
- [3. Mapa del temario](#3-mapa-del-temario)
- [4. Catálogo de tipos de reto](#4-catálogo-de-tipos-de-reto)
- [5. Banco de retos de ejemplo por capítulo](#5-banco-de-retos-de-ejemplo-por-capítulo)
- [6. Sistema de dominio y repetición espaciada](#6-sistema-de-dominio-y-repetición-espaciada)
- [7. Evaluación, métricas y proyecto final](#7-evaluación-métricas-y-proyecto-final)
- [8. Enlace con las 14 etapas de `examples/` y recursos externos](#8-enlace-con-las-14-etapas-de-examples-y-recursos-externos)
- [9. Verificación técnica y mantenimiento del banco de retos](#9-verificación-técnica-y-mantenimiento-del-banco-de-retos)
- [10. Riesgos y preguntas abiertas](#10-riesgos-y-preguntas-abiertas)
- [Apéndice A. Formato de datos de un reto](#apéndice-a-formato-de-datos-de-un-reto)
- [Apéndice B. Glosario y criterio de traducción](#apéndice-b-glosario-y-criterio-de-traducción)

---

## 0. Resumen y decisiones clave

El juego enseña Rust con un ciclo muy corto: **leer un poco, responder, ver por qué**. Cada rueda de una caja es una pregunta sobre código Rust real. Alinear todas las ruedas abre la caja; fallar enciende un piloto de alarma, pero **siempre** se muestra la explicación, con la lámina que hace visible lo que el compilador «ve». El progreso se mide por **conceptos dominados**, no por cajas abiertas.

| # | Decisión | Por qué |
|---|----------|---------|
| D1 | **17 capítulos**: un capítulo 0 de iniciación y 16 capítulos que siguen el orden del Rust Book (caps. 1 a 13), más un **proyecto final** basado en el cap. 12 del libro. | El brief pide seguir el libro; el capítulo 0 cubre a quien no sabe qué es un programa. Los caps. 14 a 21 del libro (Cargo avanzado, punteros inteligentes, concurrencia, async...) quedan para una «temporada 2». |
| D2 | La unidad de progreso es el **concepto** (148 conceptos, las **llaves** del llavero, con identificador `Cxx.y`), no el reto. | Un mismo concepto se practica con retos de tipos distintos; así se mide comprensión y no memoria de una pregunta concreta. |
| D3 | **14 tipos de reto**. Doce funcionan sin compilar nada (válidos en la web). Dos compilan código real en escritorio: «escribir código real» y «taller»; el primero tiene además en la web la forma «escribir con red» en las paradas 0 a 4 [canon K81]. | Compilar código de desconocidos en el servidor es un riesgo de seguridad (decisión ya aprobada). |
| D4 | Las respuestas de los retos web están **precalculadas y verificadas en CI** con `rustc` antes de publicar. | Garantiza que lo que dice el juego sobre un programa es lo que hace `rustc` de verdad. |
| D5 | **Feedback por distractor**: cada opción incorrecta tiene su propia explicación de por qué tentaba. | Ataca la concepción errónea concreta, no solo «incorrecto». |
| D6 | El compilador tiene voz propia: **el Escribano** (personaje de la dirección creativa), el autómata que revisa el código antes de dejar mover el mecanismo. Sus fichas son los mensajes reales de `rustc`, con traducción y anotaciones. Los errores **al ejecutar** (pánicos) los trae otra persona: **la inspectora Montero**. | Convierte los errores en maestros y entrena a leerlos tal como saldrán en la vida real. |
| D7 | **Leitner de 6 cajas por concepto** (intervalos 0, 1, 3, 7, 16 y 35 días), con los tres ajustes de sistemas (canon d.8, K35). Un concepto está *dominado* («pulida» en el llavero) con caja ≥ 4, aciertos limpios en ≥ 2 tipos de reto y en ≥ 2 días distintos. | Simple, explicable al jugador y fácil de programar (código en [§6](#6-sistema-de-dominio-y-repetición-espaciada)). |
| D8 | Las **pistas** son la escalera del Tuerto: estetoscopio (qué concepto está en juego), rayos X (la lámina del mecanismo y dónde mirar) y chuleta (un caso parecido resuelto), más el silenciador (si la combinación falla, no se enciende piloto y la rueda vuelve con otra variante) [canon K30]. | Cumple el brief («el estetoscopio pasa a ser una pista conceptual») y gradúa la ayuda. |
| D9 | El fallo **nunca** quita progreso de aprendizaje: solo efectos narrativos (alarma, menos botín). | Mentalidad de crecimiento: fallar es parte del método. |
| D10 | La lámina estrella es **la consigna del puerto** (pila y montículo, propiedad y préstamos). El resto de láminas son sobrias y avanzan con la manivela, paso a paso, cuando la persona lo pide. | Directriz de diseño: la audacia en un solo sitio, movimiento escaso e intencional. |

**Nota de coordinación con la dirección creativa** (`direccion-creativa.md`, escrita en paralelo). Este documento usa sus nombres y su vocabulario visual: la ciudad de Herrumbre y sus distritos (§2.2), el Jefe, el Escribano (el compilador), la inspectora Montero (los pánicos al ejecutar), El Tuerto (la escalera de pistas), Reme (la mentora) y Ferro (el puntero), el Palanca (los antiejemplos) y las láminas con manivela (§6). Diferencias que hay que decidir en el plan maestro: 1) aquí las *slices* (libro 4.3) tienen capítulo propio, el 7, dentro del mismo distrito que las referencias (Archivo Municipal); 2) aquí los comentarios (libro 3.4) van en el capítulo 0 porque hacen falta para leer los primeros programas; 3) el juego de adivinar (libro 2) se **juega** en la parada 0 y se **programa** en el capítulo 4, cuando ya se conocen `if` y `loop`; 4) la tercera pista de cada reto de este documento era un remate breve, y la dirección creativa dice que el Tuerto nunca da la solución. Las cuatro están resueltas en el canon: tabla c.1, K22 y K32 (no hay remate: quien quiere ver la solución usa «No lo sé todavía»).

---

## 1. Principios pedagógicos y cómo se convierten en mecánicas

### 1.1 Tabla de principios

| Principio | Qué dice la investigación (resumen) | Mecánica concreta en el juego | Dónde se ve |
|-----------|-------------------------------------|-------------------------------|-------------|
| **Aprendizaje activo** | Se aprende más haciendo y prediciendo que leyendo. | Nunca más de ~90 segundos de lectura seguida. El plan del Jefe intercala una micro-pregunta cada 2 o 3 pantallas. Jugar consiste en responder. | Plan del Jefe, ruedas. |
| **Práctica de recuperación** (*retrieval practice*) | Recordar algo sin mirarlo fortalece la memoria más que releerlo. | Todos los retos piden **predecir antes de ver**. El plan del Jefe termina con 2 preguntas «sin chuleta». El Cuaderno se oculta durante los retos de repaso. | Final del plan del Jefe, repaso diario. |
| **Repetición espaciada** | Repasar con intervalos crecientes retiene mucho más que repasar todo seguido. | Leitner por concepto ([§6](#6-sistema-de-dominio-y-repetición-espaciada)). Misión diaria «El trabajito de la noche» con las llaves que tocan hoy. Las llaves que llevan tiempo sin repasar muestran **óxido** (leve, medio o fuerte) en el llavero y en el plano [canon K06]. | Llavero, plano, misión diaria. |
| **Práctica intercalada** (*interleaving*) | Mezclar tipos de problema mejora la capacidad de elegir la estrategia correcta. | Desde la parada 6, 1 o 2 ruedas de cada caja (≈ 30 %) son de llaves de paradas anteriores, con su etiqueta de origen («Del Puerto»). Los repasos mezclan capítulos. | Cajas desde la parada 6. |
| **Carga cognitiva** | La memoria de trabajo es limitada; hay que quitar lo que no ayuda. | Un solo concepto nuevo por reto. Límite de líneas por capítulo ([§1.6](#16-reglas-de-carga-cognitiva-para-quien-escribe-retos)). Nombres del mundo del juego (familiares). Las líneas relevantes se resaltan. El error de `rustc` se ancla en la línea del código, no en otra pantalla. Las animaciones avanzan paso a paso. | Todos los retos. |
| **Ejemplo resuelto, completar, escribir** (*fading*) | Para principiantes, estudiar ejemplos resueltos rinde más que resolver desde cero; la ayuda se retira poco a poco. | Cada concepto nuevo sigue la secuencia: 1) ejemplo resuelto y comentado por el Jefe, 2) el mismo patrón con huecos, 3) arreglar o escribir. Si alguien acierta el primer «completar», se salta los ejemplos siguientes (efecto de inversión de la pericia). | Plan del Jefe y primeras ruedas de cada caja. |
| **Feedback inmediato y explicativo** | El feedback que explica el porqué es mucho más útil que el de «bien/mal». | Tras cada respuesta: veredicto, explicación, por qué tentaba **tu** opción, lámina y enlace al taller. | Panel de resultado ([§1.3](#13-anatomía-del-panel-de-resultado)). |
| **Errores del compilador como maestros** | Leer mensajes de error es una habilidad que se entrena. | El Escribano muestra el mensaje real de `rustc` anotado: qué pasó, dónde, por qué y cómo se arregla. Hay retos específicos de «leer el error» y de «arreglar el error». Insignia «Con el favor del Escribano» por arreglar errores leyendo `help:`. | Ficha del Escribano ([§1.4](#14-la-ficha-del-escribano-por-dentro)). |
| **Mentalidad de crecimiento** | Atribuir el resultado al esfuerzo y a la estrategia, no al talento, mejora la persistencia. | Lenguaje «todavía no»; botón «No lo sé todavía» sin piloto. Insignias por estrategia (leer el `help:`, usar la lámina, volver tras un fallo), no por velocidad. Fallar nunca quita lo ganado: ruedas alineadas, llaves, rango ni oficio. Nada bloquea el avance de forma permanente. | Copy, insignias. |
| **Metacognición y calibración** | Saber lo que uno sabe mejora el estudio. Corregir un error cometido con mucha seguridad se recuerda especialmente bien (efecto de hipercorrección). | Antes de probar, la persona puede marcar su seguridad: «Lo sé», «Creo que sí» o «Lo dudo» [canon K17]. Si falla con «Lo sé», el juego lo destaca: «Marcaste "Lo sé" y no era así: esta llave merece atención». | Selector opcional en cada rueda. |
| **Autonomía y motivación** | Elegir y ver el propio progreso sostiene la motivación. | Tres dificultades que se cambian cuando se quiera sin perder nada: Aprendiz, Oficial (por defecto) y Maestro, con pistas más caras y botín ×1,5, nunca sin pistas [canon K37]. Dos ramas en el plano y prueba de acceso para convalidar una parada. | Plano, ajustes. |
| **Transferencia** | Lo aprendido en un formato debe funcionar fuera del juego. | Modo taller con el editor real y las 14 etapas de `examples/`. Jefes de escritorio que se compilan de verdad. Proyecto final que se enchufa al juego. | Taller, jefes, proyecto final. |

### 1.2 El ciclo de un capítulo

```mermaid
flowchart TD
    A[El plan del Jefe<br/>mini-lección interactiva, 5-8 min] --> B[Ejemplo resuelto<br/>con la lámina paso a paso]
    B --> C[Hucha: ruedas guiadas<br/>N1: reconocer]
    C --> D[Cajas fuertes: ruedas de aplicación<br/>N2: completar, ¿compila?]
    D --> E[Ruedas de análisis<br/>N3: arreglar, encontrar el bug]
    D -. 2 fallos seguidos en una llave .-> G[Refuerzo de Reme<br/>lámina + ejemplo resuelto + reto de completar sin alarma]
    G -.-> D
    E --> F{¿Llaves flojas?}
    F -- sí --> RJ[Revisión del Jefe<br/>ensayo corto sin alarmas, nunca bloquea]
    RJ --> H
    F -- no --> H[Caja del distrito<br/>web: montaje<br/>escritorio: código real]
    H --> I[Pestillo, botín, oficio e insignias]
    I --> J[Repaso espaciado<br/>«El trabajito de la noche»]
    J -.-> C
```

Cada **caja** de un distrito tiene de 4 a 6 **ruedas** (retos) y dura de 6 a 12 minutos [canon K20, K23]. Un distrito tiene 3 cajas obligatorias (la hucha y dos cajas fuertes), una caja blindada opcional (en 12 distritos) y la caja del distrito (el jefe del capítulo); el orden es fijo y cada caja abre la siguiente (canon d.2).

### 1.3 Anatomía del panel de resultado

El panel aparece **siempre** tras probar la combinación, se acierte o no. Orden fijo, de lo más importante a lo menos:

```text
┌──────────────────────────────────────────────────────────────────────┐
│ [icono] Rueda alineada   o bien   [icono] Esta vez no                │
│                                                                      │
│ 1. LA RESPUESTA  No compila: `plano` se movió a `copia` (línea 3).   │
│                                                                      │
│ 2. POR QUÉ       Un String guarda sus letras en la consigna (el      │
│                  montículo). Con `let copia = plano;` la llave pasa  │
│                  a `copia` y `plano` se queda con el gancho vacío.   │
│                                                                      │
│ 3. TU RESPUESTA  Elegiste «Compila e imprime dos veces el plano».    │
│    (si falló)    Tiene sentido: con números funcionaría así. Pero    │
│                  un String no se copia solo; se mueve.               │
│                                                                      │
│ 4. [ Ver la lámina paso a paso ]  [ Ver la ficha del Escribano ]     │
│                                                                      │
│ 5. [ Probarlo en el taller ]        [ Siguiente rueda ]              │
└──────────────────────────────────────────────────────────────────────┘
```

Reglas:

- El veredicto usa **icono + texto + color**, nunca solo color.
- El bloque 3 solo aparece si se falló, y su texto depende de la opción elegida (feedback por distractor).
- «Ver la lámina paso a paso» reproduce la explicación visual con el código **del propio reto**, paso a paso con la manivela.
- El botón principal tras un fallo es «Ver la lámina paso a paso»; tras un acierto, «Siguiente rueda» [canon K55]. Tras un fallo, la rueda vuelve después con otra variante («Esta rueda volverá después de la rueda 4 con otro código»).
- En modo de movimiento reducido (`prefers-reduced-motion`), la animación se sustituye por una secuencia de fotogramas fijos con «Paso atrás» y «Paso adelante».

### 1.4 La ficha del Escribano por dentro

El Escribano no reescribe los errores: enseña el mensaje **real** de `rustc` (en inglés, como lo verá la persona en su ordenador) y, al lado, la lectura guiada. La anatomía visual completa de la ficha está en la dirección creativa (§6.5); aquí, lo que se enseña a leer. Ejemplo con el error E0384:

```text
┌─ Ficha del Escribano ───────────────────────┬─ Cómo leerlo ─────────────────────────┐
│ error[E0384]: cannot assign twice to        │ ① QUÉ PASÓ: «no se puede asignar dos  │
│   immutable variable `intentos`             │   veces a una variable inmutable».    │
│  --> src/main.rs:3:5                        │ ② DÓNDE: archivo, línea 3, columna 5. │
│   |                                         │                                       │
│ 2 |     let intentos = 3;                   │ ③ POR QUÉ: aquí nació `intentos` sin  │
│   |         -------- first assignment ...   │   `mut`, así que es de solo lectura.  │
│ 3 |     intentos = intentos - 1;            │ ④ EL CHOQUE: aquí intentas cambiarla. │
│   |     ^^^^^^^^^^^^^^^^^^^^^^^ cannot ...  │                                       │
│ help: consider making this binding mutable  │ ⑤ CÓMO ARREGLARLO: el `help:` propone │
│ 2 |     let mut intentos = 3;               │   añadir `mut` (los `+++`).           │
│   |         +++                             │                                       │
└─────────────────────────────────────────────┴───────────────────────────────────────┘
          [ Traducir todo ]   [ Explicar E0384 con la lámina ]
```

Lo que se entrena explícitamente a lo largo del juego:

1. **La primera línea dice qué pasó.** Se traduce siempre.
2. **`-->` dice dónde.** Al pulsarla, el código salta a esa línea.
3. **Los `^^^^` y `----` son flechas.** `^` marca el problema; `-` marca líneas relacionadas («aquí se movió», «aquí empezó el préstamo»).
4. **`help:` suele traer la solución**, pero no siempre es la mejor (hay un reto específico sobre esto en el capítulo 14).
5. **Arregla el primer error y vuelve a compilar.** Los errores llegan **en oleadas**: `rustc` comprueba primero nombres y tipos, y solo cuando eso está bien revisa préstamos y asignaciones. Verificado: un programa con un nombre mal escrito, un tipo incorrecto y una asignación a variable inmutable muestra primero E0425 y E0308, y solo al arreglarlos aparece E0384 (jefe del capítulo 1).
6. **`rustc --explain E0384`** abre la explicación larga (en inglés). El juego enlaza el índice oficial de errores: <https://doc.rust-lang.org/error_codes/error-index.html>.

### 1.5 Copy en español: cómo habla el juego

| Situación | Evitar | Usar |
|-----------|--------|------|
| Fallo | «Incorrecto.» / «¡Error!» / «¡Fallaste!» | «Esta vez no. Mira por qué:» |
| Fallo repetido | «Sigues fallando.» | «Todavía no. Vamos a verlo en la lámina.» |
| Acierto con pistas | «Correcto (con ayuda).» | «Rueda alineada. Los rayos X te ayudaron; la próxima vez prueba sin ellos.» |
| Botón de pista | «Pista →» | «Usar el estetoscopio», con la línea «El Tuerto se queda 10 de las 40 monedas de esta rueda (la cuarta parte).» [canon K33] |
| Botón de probar | «Enviar», «Comprobar respuesta» | «Probar combinación» [canon K55] |
| Error de entrada | «Entrada inválida.» | «Escribe solo el número de la opción (1 a 4).» |
| Llave vencida | «Has olvidado esto.» | «Esta llave tiene óxido: hace 9 días que no la repasas.» [canon K06] |
| Fallo con «Lo sé» | «Te equivocaste.» | «Marcaste "Lo sé" y no era así. Apúntalo: esto se recuerda muy bien después.» |

Reglas: voz activa, frases cortas, segunda persona del singular (el Escribano es el único que habla de usted), sin jerga sin explicar, el primer uso de cada término técnico lleva una glosa («`mut`, de *mutable*: que puede cambiar»). Los términos prohibidos de canon b.10 no aparecen en ningún texto del juego.

### 1.6 Reglas de carga cognitiva para quien escribe retos

| Capítulos | Líneas máximas por reto | Conceptos nuevos por reto | Notas |
|-----------|------------------------|---------------------------|-------|
| 0 a 2 | 8 | 1 | Solo `main`; sin funciones auxiliares. |
| 3 a 7 | 15 | 1 | Como mucho una función además de `main`. |
| 8 a 12 | 25 | 1 | Se permiten `struct`/`enum` de apoyo ya vistos. |
| 13 a 16 | 35 | 1 (más repaso) | Se mezclan conceptos de capítulos previos. |
| Jefes | 60 | 0 (síntesis) | Integran lo del capítulo. |

Más reglas:

- **Identificadores sin tildes ni eñes** (`botin`, `anadir`), aunque Rust los admite, para que coincidan con la convención del ecosistema y con las etapas de `examples/`. Los **textos** sí llevan tildes y eñes, y se usan a propósito para enseñar UTF-8.
- **Un solo foco por reto.** Si un reto de préstamos necesita un `struct`, el `struct` debe ser mínimo y ya conocido.
- **Nada de trampas tipográficas.** Los distractores deben ser errores de concepto plausibles, no erratas escondidas.
- **El código de los retos sigue `rustfmt`** (formato estándar), salvo que el reto trate del formato.
- **Cada reto se puede leer sin desplazarse** en una pantalla de 1366×768 con el tamaño de letra por defecto.

### 1.7 Accesibilidad pedagógica

- **Sin temporizadores por defecto.** El contrarreloj (la ronda del sereno) existe solo como modo opcional, apagado por defecto, para llaves ya pulidas.
- **Movimiento reducido:** cada animación tiene versión de fotogramas fijos con controles. Nada se mueve solo más de 5 segundos sin que la persona lo pida.
- **Color nunca como único canal:** pase de visita (`&`) = icono de ojo; pase de obra (`&mut`) = icono de llave inglesa; valor movido = gancho vacío y sello «Movido»; pánico = cono de linterna de la inspectora.
- **Teclado completo:** opciones con las teclas 1 a 4, `Intro` para probar la combinación, `N` para «No lo sé todavía», `P` para pista, `L` para abrir la lámina y `O` para el mensaje original de `rustc` [canon K57]. Foco visible siempre.
- **Lectores de pantalla:** el código se expone como texto real (no imagen); las animaciones tienen una descripción textual paso a paso equivalente.
- **Tipografía de código** con `0/O` e `l/1/I` bien distintos, tamaño ajustable sin romper el layout.
- **Contraste AA** en ambos modos (día y noche), incluido el resaltado de sintaxis.

---

## 2. Capítulo 0: «La entrevista» (para quien nunca ha programado)

**Escenario:** la Estación del Norte (prólogo; parada 0 del plano de la Línea 1). Acabas de llegar en el tren nocturno y el Jefe te pone a prueba antes de aceptarte en la banda. Casi todo es **leer** código; al final, la caja del distrito pide teclear sin fichas las primeras líneas («escribir con red», canon K81).
**Rust Book:** cap. 1 (Empezando: instalación, ¡Hola, mundo!, ¡Hola, Cargo!) y cap. 3.4 (Comentarios).
**Duración estimada:** 30 a 45 minutos.
**Prerrequisitos:** ninguno. Saber usar el ratón y el teclado.

### 2.1 Objetivos de aprendizaje (medibles)

Al terminar, la persona puede:

1. Explicar con sus palabras qué es un programa (una lista de instrucciones que el ordenador sigue **en orden** y **al pie de la letra**). *Evidencia:* ordena 5 tarjetas de un plan en el orden correcto.
2. Explicar qué hace el compilador: traducir el código a un programa ejecutable **y** revisarlo antes. *Evidencia:* acierta 2 de 2 preguntas de opción múltiple.
3. Señalar dónde empieza un programa Rust (`fn main`). *Evidencia:* lo señala en 3 programas distintos.
4. Predecir la salida exacta de un programa de hasta 6 líneas con `println!` y comentarios. *Evidencia:* 4 de 5 aciertos.
5. Distinguir un error al compilar de un error al ejecutar. *Evidencia:* clasifica bien 4 de 5 situaciones.
6. Localizar en un mensaje de error la línea afectada y la sugerencia `help:`. *Evidencia:* señala ambas en 2 mensajes reales.
7. Describir una variable como «una caja con nombre que guarda un valor» (avance del capítulo 1). *Evidencia:* elige la imagen correcta.
8. Señalar dónde falta un `;` en una ficha real del Escribano. *Evidencia:* lo señala en la ficha de R00.3 [usuario FP13, regla 1].

**Las nueve llaves del capítulo 0** [usuario FP13, regla 1; antes, propuesta del plan maestro 2.6]. Lista aprobada tal cual: 9 llaves, y las 148 del juego no cambian (canon c.1).

| Llave | Concepto | Escena (§2.2) | Objetivo (§2.1) |
|-------|----------|---------------|-----------------|
| C00.1 | Un programa es una lista de instrucciones que se siguen en orden y al pie de la letra | 0.1 | 1 |
| C00.2 | Código fuente (texto que escribes) frente a programa ejecutable | 0.2 | 2 |
| C00.3 | Compilar (traducir y revisar) frente a ejecutar; `cargo run` hace las dos cosas | 0.2 | 2 |
| C00.4 | `fn main`: la puerta por la que empieza todo programa | 0.3 | 3 |
| C00.5 | `println!`: el `!`, las comillas y lo que aparece en pantalla | 0.3 | 4 |
| C00.6 | Comentarios `//`: notas para personas que el compilador ignora | 0.4 | 4 |
| C00.7 | La forma del código: llaves `{ }` y punto y coma `;` | 0.3 | 8 |
| C00.8 | Error al compilar (lo para el Escribano) frente a error al ejecutar (llega la inspectora) | 0.5 | 5 |
| C00.9 | Leer una ficha: la primera línea, `-->`, `^^^` y `help:` | 0.5 | 6 |

Precisiones [usuario FP13, regla 1]:

- **9 llaves y 8 ranuras.** Las dos huchas del prólogo tienen 8 ruedas y cada ranura tiene un solo concepto principal (sistemas §3.1). C00.2 no tiene ranura propia: es concepto **secundario** de C00.3, y un acierto sube también las llaves secundarias del reto ([sistemas §4.7](sistemas-de-juego.md#47-dominio-por-concepto-y-el-llavero)).
- **Orden.** Los números siguen el orden en que cada llave se evalúa por primera vez (R00.1 antes que R00.3), no el de las escenas: C00.7 se enseña en la escena 0.3, antes que C00.6 (escena 0.4).
- **R00.2 va en la segunda hucha**, después de la escena 0.5, porque pide leer la línea `help:` (C00.9). Ver [§5.0](#50-capítulo-0-qué-es-programar).
- **C00.8, tarea de contenido pendiente.** C00.8 no tiene todavía reto propio en el prólogo (su primer reto con código es R02.6). Al escribir los retos del prólogo (CO02) hay que elegir entre un reto con `panic!` explícito, solo para leerlo, o dejar C00.8 en «clasificar situaciones» (escena 0.5). La misma elección vale para el paso 5 de la lámina L00.

### 2.2 Escenas (micro-lecciones)

| Escena | Título | Qué se aprende | Interacción |
|--------|--------|----------------|-------------|
| 0.1 | «Un plan es una lista» | Programa = instrucciones en orden. El ordenador no adivina intenciones. | **Ordenar tarjetas** del plan del golpe en lenguaje natural (sin código): «Llegar al banco», «Desactivar la cámara», «Abrir la caja»... Un distractor: «Hacer lo que haga falta» (el ordenador no entiende instrucciones vagas). |
| 0.2 | «El Escribano lee la receta» | Código fuente (texto) frente a programa ejecutable. Compilar = traducir + revisar. `cargo run` = compilar y ejecutar. | Lámina del Escribano ([§2.3](#23-explicación-visual-del-capítulo-0)). Pregunta de opción múltiple. |
| 0.3 | «Tu primer programa» | `fn main() { ... }`, `println!("...")`, comillas, punto y coma, llaves. | Señalar en el código: «¿dónde empieza?», «¿qué se va a imprimir?». |
| 0.4 | «Notas para humanos» | Comentarios `//`: el compilador los ignora. | Predecir la salida (reto R00.1). |
| 0.5 | «Cuando el Escribano dice no» | Error al compilar (lo para el Escribano: el programa ni siquiera existe) frente a error al ejecutar (llega la inspectora Montero: el programa empieza y se para). Anatomía de una ficha del Escribano. | Retos R00.3 y R00.4. Clasificar situaciones. |
| 0.6 | «Una caja con nombre» | Avance: `let botin = 10;` crea una caja llamada `botin` con un 10 dentro; `{botin}` dentro de `println!` muestra lo que hay en la caja. | Predecir qué imprime `println!("Llevo {botin} monedas");`. |
| 0.7 | «Leer antes de escribir» | Estrategia de lectura de código en 5 pasos. | «Modo dedo»: la persona mueve un marcador línea a línea y dice qué pasa en cada una (traza guiada). |

**Estrategia de lectura que se enseña (y se repite en todo el juego):**

1. Busca `fn main`: ahí empieza todo.
2. Lee **una línea cada vez**, de arriba abajo.
3. Di en voz alta (o piensa) qué hace esa línea.
4. Apunta lo que cambia (qué se imprime, qué vale cada caja).
5. Solo entonces, responde.

### 2.3 Explicación visual del capítulo 0

**Lámina «El Escribano lee la receta».** A la izquierda, la hoja de código; en el centro, el ventanuco del **Escribano** (el autómata que hace de `rustc`); a la derecha, la terminal donde aparece la salida. Avanza con la manivela (dirección creativa §6.4).

1. La hoja entra por el ventanuco. La pluma del Escribano recorre las líneas de arriba abajo; las líneas de comentario se ven atenuadas y la pluma pasa sobre ellas sin detenerse.
2. **Si hay un problema**, el mecanismo se detiene y el Escribano entrega su **ficha**: el mensaje real de `rustc` anclado en la línea exacta, en inglés y con traducción. No hay programa que ejecutar.
3. **Si todo está bien**, estampa el sello **Conforme** y la puerta de la caja (el ejecutable) queda lista.
4. En el paso siguiente de la manivela (el programa se ejecuta), **Ferro** (el cangrejo de cuerda de Reme) camina por la hoja señalando cada línea con la pinza y, a la vez, cada `println!` hace aparecer su texto en la terminal. Los comentarios no producen nada.
5. Escena 0.5: si el programa se detiene **al ejecutar**, no aparece el Escribano: llega **la inspectora Montero** con su linterna a la línea del fallo. Su frase separa para siempre los dos tipos de error: «El Escribano te avisa antes de ejecutar. Yo llego después».

Movimiento reducido: cinco fotogramas fijos con el mismo texto.

### 2.4 Concepciones erróneas que se atacan

| Concepción errónea | Cómo se ataca |
|--------------------|---------------|
| «El ordenador entiende lo que quiero decir.» | Escena 0.1 (tarjeta vaga) y reto R00.2 (`println` sin `!`: un símbolo cambia todo). |
| «Las líneas se ejecutan todas a la vez o en cualquier orden.» | Animación de la flecha que baja línea a línea; parsons R00.5. |
| «Los comentarios también hacen cosas.» | R00.1: el comentario no se imprime. |
| «`println!` imprime el código.» | R00.1: se imprime solo el texto entre comillas, sin comillas. |
| «Si compila, funciona perfectamente.» | Escena 0.5: hay errores que solo aparecen al ejecutar (se ve en el capítulo 2). |
| «Un error significa que lo hago mal / no valgo.» | Frase de Reme: «La ficha del Escribano explica; no pone nota». Insignia «Una ficha, no una nota» al leer entera la primera ficha [canon K93]. |

### 2.5 Errores del compilador del capítulo 0

| Código | Mensaje real (rustc 1.100) | Situación |
|--------|----------------------------|-----------|
| (sin código) | `` expected `;`, found `println` `` | Falta un `;` entre dos instrucciones. |
| E0423 | `` cannot find function `println` in this scope `` (con la nota `` a macro named `println` exists in another namespace `` y `` help: use `!` to invoke the macro ``) | `println` sin `!`. |
| E0601 | `` `main` function not found in crate `golpe` `` | La función principal no se llama `main`. |
| E0765 | `unterminated double quote string` | Falta cerrar las comillas. |

### 2.6 Jefe del capítulo 0: «La prueba de la banda»

- **Versión web (montaje):** predecir la salida exacta de un programa de 6 líneas con comentarios (reto R00.6) y, después, ordenar las líneas de un programa que imprime tu carné de la banda (parsons con dos líneas trampa).
- **Último paso del montaje:** teclear sin fichas las líneas clave del programa que imprime el cartel que se muestra (`fn main() {` y su `println!`), validadas como «escribir con red» [canon K81].
- **Versión escritorio:** la misma que la web. `J00` a `J02` son siempre de montaje, también en escritorio, para que nadie tenga que instalar Rust en el prólogo [canon K98]. (Antes, esta versión pedía escribir desde cero el programa del cartel.)
- **Recompensa:** carné de la banda (se desbloquea el plano de la Línea 1) e insignia «Ya eres de la banda».

---

## 3. Mapa del temario

### 3.1 Vista general

La ciudad de Herrumbre es el mapa: cada capítulo ocurre en un **distrito** del plano de la Línea 1 (dirección creativa §2.2 y §2.3). El orden sigue el Rust Book (edición en español: <https://book.rustlang-es.org>, que tiene la misma numeración que la edición inglesa actual; comprobado con su `SUMMARY.md` en GitHub, `RustLangES/rust-book-es`).

| Cap. | Parada y distrito (plano de la Línea 1) | Tema | Rust Book | Etapa de `examples/` | Conceptos | Retos previstos* | Duración** |
|------|-----------|------|-----------|----------------------|-----------|------------------|-----------|
| 0 | 0 · Estación del Norte | Qué es programar | 1, 3.4 | 01 | 9 | 17 | 30-45 min |
| 1 | 1 · Barrio de los Casilleros | Variables y mutabilidad | 3.1 | 01 | 9 | 30 | 1 h |
| 2 | 2 · Mercado de Pesos y Medidas | Tipos de datos | 3.2 | 01, 02 | 9 | 35 | 1,5 h |
| 3 | 3 · Calle de los Oficios | Funciones | 3.3 | 04 | 8 | 30 | 1 h |
| 4 | 4 · Cocheras del Tranvía | Control de flujo | 3.5 y 2 | 02, 03 | 10 | 35 | 1,5 h |
| 5 | 5 · El Puerto | Propiedad (*ownership*) | 4.1 | 07 | 9 | 40 | 2 h |
| 6 | 6 · El Archivo Municipal (I) | Referencias y préstamos | 4.2 | 07 | 7 | 40 | 2 h |
| 7 | 6 · El Archivo Municipal (II) | *Slices* y texto | 4.3 (y 8.2) | 04 | 7 | 30 | 1,5 h |
| 8 | 7 · La Jefatura | *Structs* y métodos | 5 | 07 | 8 | 35 | 1,5 h |
| 9 | 8 · Casino Oriente | *Enums*, `Option` y `match` | 6 (y 19.3) | 06, 08 | 10 | 40 | 2 h |
| 10 | 9 · El Ayuntamiento | Módulos, paquetes y *crates* | 7 (y 14) | 05, 09 | 8 | 25 | 1 h |
| 11 | 10 · Gran Hotel Continental | Colecciones: `Vec`, `String`, `HashMap` | 8 | 04, 14 | 10 | 40 | 2 h |
| 12 | 11 · Correos y Telégrafos | Manejo de errores | 9 | 06, 13 | 9 | 35 | 2 h |
| 13 | 12 · Barrio de los Gremios | Genéricos y *traits* | 10.1, 10.2 (y 18.2) | 10 | 9 | 35 | 2 h |
| 14 | 13 · La Torre del Reloj | *Lifetimes* | 10.3 | (nueva) | 7 | 25 | 1,5 h |
| 15 | 14 · La Maqueta | Pruebas automáticas | 11 | 11 | 9 | 25 | 1,5 h |
| 16 | 15 · La Conservera del Muelle | *Closures* e iteradores | 13 | 12 | 10 | 40 | 2 h |
| Final | ★ · Banco Central de Herrumbre | Proyecto integrador | 12 (y todo) | `src/`, 13, 14 | — | 6 fases | 4-6 h |

\* Retos previstos en el juego completo: **557**, más 17 cajas del distrito (`J00` a `J16`) y 6 fases del Banco Central, 580 piezas evaluables [canon K25, d.1; usuario FP12, K97: antes 555 y 578]. El prólogo pasa de 15 a 17 retos para que cada una de sus 8 ranuras tenga dos variantes, más R00.6, que se usa dentro de `J00` (K97). Las ruedas intercaladas desde la parada 6 explican por qué 557 retos alcanzan para las 298 ranuras. En este documento hay entre 6 y 10 retos de ejemplo completos por capítulo (123 en total), más 16 jefes.
\** Tiempo de una persona principiante, sin contar repasos espaciados (≈10 min/día).

**Temporada 2 (fuera de alcance de este temario):** Rust Book 14 (Cargo avanzado), 15 (`Box`, `Rc`, `RefCell`), 16 (hilos), 17 (*async*), 18 (patrones orientados a objetos), 19 (patrones en profundidad), 20 (avanzado) y 21 (servidor web). El sistema de capítulos y conceptos está pensado para añadirlos sin cambiar nada.

### 3.2 Grafo de prerrequisitos

```mermaid
flowchart LR
    C0[0 Programar] --> C1[1 Variables] --> C2[2 Tipos] --> C3[3 Funciones] --> C4[4 Control de flujo]
    C4 --> C5[5 Propiedad] --> C6[6 Préstamos] --> C7[7 Slices]
    C7 --> C8[8 Structs] --> C9[9 Enums y match]
    C9 --> C10[10 Módulos]
    C9 --> C11[11 Colecciones]
    C11 --> C12[12 Errores]
    C9 --> C12
    C12 --> C13[13 Genéricos y traits]
    C13 --> C14[14 Lifetimes]
    C12 --> C15[15 Pruebas]
    C14 --> C16[16 Closures e iteradores]
    C15 --> C16
    C10 --> F[Proyecto final]
    C16 --> F
```

**Desbloqueo:** el orden recomendado es el lineal del libro. Para dar autonomía, tras el capítulo 9 se desbloquean a la vez el 10 y el 11, y tras el 12 a la vez el 13 y el 15. El capítulo 14 exige el 13; el 16 exige el 14 y el 15. En el plano, cada parada se abre al retirar el pestillo de la anterior o al convalidarla con la prueba de acceso, y el Banco Central exige los 15 pestillos (canon c.4).

### 3.3 Convenciones de esta sección

- **Identificadores de concepto:** `Cxx.y` (capítulo `xx`, concepto `y`). Los retos se etiquetan con uno a tres conceptos.
- **Identificadores de reto:** `Rxx.n` (capítulo `xx`, reto `n`). Los jefes: `Jxx`. En este documento, «jefe del capítulo» es lo que el canon llama **caja del distrito** (`J00` a `J16`); en pantalla nunca se dice «jefe» (canon b.3). Las fases del proyecto final son `PF1` a `PF6` (canon a.3, K91).
- **Unidades de juego** [canon K20, K23]: un reto, tal como lo ve el jugador, es una **rueda**; un grupo de 4 a 6 ruedas que se abren seguidas es una **caja**. «Golpe» queda para el golpe del siglo y el golpe del día; «la cerradura» es la pantalla del reto y el mecanismo de la caja, nunca una unidad que se cuenta.
- **Mensajes de `rustc`:** se citan en inglés, tal cual los imprime rustc 1.100, porque así los verá la persona. En el juego, el Escribano añade la traducción.
- **Ruta en los mensajes:** se muestra `src/main.rs`, como en un proyecto Cargo. La línea y la columna coinciden con el código del reto.
- **Niveles de reto:** N1 *reconocer* (opción múltiple, predecir con código corto), N2 *aplicar* (rellenar, ¿compila?, elegir tipo), N3 *analizar* (arreglar, encontrar el bug, ordenar con trampas), J *sintetizar* (jefe).
- **«Banco completo»:** retos previstos para el juego que no se desarrollan en este documento (los de la columna «Retos previstos» de §3.1). Los retos `Rxx.n` citados sí están completos en [§5](#5-banco-de-retos-de-ejemplo-por-capítulo).

### 3.4 Cómo leer cada ficha

Cada capítulo tiene: escenario, Rust Book, etapa de `examples/`, prerrequisitos, **objetivos medibles** (con la evidencia que los demuestra), **conceptos en orden**, **concepciones erróneas** a atacar, **errores del compilador** (código y mensaje real), **explicación visual** (qué se anima exactamente, paso a paso) y **jefe** (versión web y versión escritorio).

**Vocabulario visual.** Las explicaciones visuales usan los objetos y las reglas de veracidad de la dirección creativa (`direccion-creativa.md`, §6.1 y §6.2) y su formato de **láminas** que avanzan con la **manivela** (§6.4). Este documento fija **qué se anima en cada capítulo y en qué orden**; los colores y el dibujo los fija el sistema de diseño. Roles que aparecen en todas las láminas:

| Rol | Significado | Objeto de la lámina | Forma o icono además del color |
|-----|-------------|---------------------|-------------------------------|
| `propietario` | Variable dueña de un valor con datos en la consigna | Llave patentada en el casillero | Llave con chapa de tres datos |
| `prestamo-lectura` | Referencia `&` | Pase de visita | Icono de ojo |
| `prestamo-escritura` | Referencia `&mut` | Pase de obra | Icono de llave inglesa |
| `movido` | Variable cuyo valor se movió | Gancho vacío | Sello «Movido» |
| `liberado` | Memoria devuelta (*drop*) | Taquilla vacía | Contorno punteado |
| `error-compilacion` | Lo que rechaza el compilador | Ficha del Escribano | Sello con el código E0xxx |
| `panico` | Error al ejecutar | Cono de linterna de la inspectora | Icono de linterna |
| `exito` | Compila / caja abierta | Sello «Conforme» | Icono de check |

---

### 3.5 Capítulo 1: Barrio de los Casilleros. Variables y mutabilidad

- **Rust Book:** 3.1 Variables y mutabilidad. **Etapa:** `etapa01_hola`.
- **Prerrequisitos:** capítulo 0.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Declarar variables con `let` y mostrarlas con `{nombre}` en `println!`. | Completa 3 huecos seguidos sin error. |
| 2 | Predecir el valor de cada variable tras una secuencia de hasta 6 asignaciones. | Tabla de traza con ≥ 80 % de casillas correctas. |
| 3 | Decidir cuándo hace falta `mut` y arreglar E0384. | 3 de 3 retos de «arreglar». |
| 4 | Distinguir *shadowing* (sombreado) de mutación y predecir el resultado con bloques `{}`. | 2 de 3 predicciones. |
| 5 | Declarar una constante con tipo y nombre en MAYÚSCULAS. | Rellena el hueco del tipo. |
| 6 | Explicar que una variable necesita valor antes de usarse (E0381). | Opción múltiple con justificación. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C01.1 | `let` y nombres de variable (`snake_case`, sin tildes) |
| C01.2 | Mostrar variables: `{nombre}` dentro de `println!` |
| C01.3 | Asignar no es una ecuación: se copia el valor **en ese momento** |
| C01.4 | Inmutable por defecto; `mut` para poder cambiar |
| C01.5 | Operadores compuestos `+=`, `-=` |
| C01.6 | *Shadowing*: una variable nueva con el mismo nombre (puede cambiar de tipo) |
| C01.7 | Ámbito de bloque: lo creado dentro de `{}` desaparece al cerrar |
| C01.8 | `const`: tipo obligatorio, MAYÚSCULAS, valor fijo |
| C01.9 | Una variable debe tener valor antes de leerse |

**Concepciones erróneas**

| Concepción errónea | Reto que la ataca |
|--------------------|-------------------|
| `=` es la igualdad de matemáticas; `copia = botin` hace que `copia` siga a `botin` para siempre. | R01.1 |
| Inmutable significa lo mismo que constante. | R01.5 y el plan del Jefe |
| *Shadowing* es lo mismo que `mut`. | R01.3, R01.4 |
| Una variable creada dentro de un bloque sigue existiendo fuera. | R01.3 |
| Hay que poner `mut` «por si acaso». | Aviso `unused_mut` mostrado en el panel |
| `{botin}` entre comillas se imprime tal cual. | Capítulo 0, escena 0.6 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0384 | `` cannot assign twice to immutable variable `intentos` `` + `help: consider making this binding mutable` | Cambiar una variable sin `mut`. |
| E0425 | `` cannot find value `diner` in this scope `` + `help: a local variable with a similar name exists` | Nombre mal escrito o fuera de ámbito. |
| E0381 | `` used binding `botin` isn't initialized `` | Leer una variable declarada sin valor. |
| E0308 | `mismatched types` (`` expected `&str`, found `usize` ``) | Con `mut` no se puede cambiar el tipo. |
| (sin código) | ``missing type for `const` item`` + `` help: provide a type for the constant: `: i32` `` | `const` sin tipo. |

**Explicación visual: «Los casilleros del barrio»** (vocabulario de la dirección creativa §6.2)

1. `let botin = 10;` crea, en la bandeja de `main` del mostrador, un **casillero con etiqueta** `botin` y un `10` dentro, **sellado con lacre** (inmutable).
2. Con `let mut`, el casillero tiene **tapa de bisagra**.
3. `botin = botin + 5;`: la tapa se abre, el `10` sale, pasa por una sumadora con `+ 5` y entra un `15`. El `10` desaparece.
4. `let copia = botin;`: una **fotocopia** del valor entra en un casillero nuevo `copia`. Después, cambiar `botin` no toca `copia` (su número se ilumina un instante para llamar la atención).
5. *Shadowing*: `let codigo = codigo * 2;` coloca un **casillero nuevo con la misma etiqueta** delante del antiguo, que queda tapado y oscurecido. Al cerrar un bloque `}`, el casillero de delante desaparece y el antiguo vuelve a verse.
6. E0384: intentar cambiar un casillero lacrado: el lacre no cede y el Escribano entrega su ficha con el mensaje.

**Jefe J01: «La hucha del quiosco»**

- **Web:** una tabla de traza (qué vale cada variable tras cada línea, reto R01.6) y después «arreglar en oleadas»: un programa con tres errores donde el Escribano muestra primero dos y, al arreglarlos, aparece el tercero (se enseña que los errores llegan por fases).
- **Escritorio:** como en la web: `J00` a `J02` son siempre de montaje, también en escritorio [canon K98]. El paso de «arreglar en oleadas» se valida porque compile e imprima `150 1 Noche tranquila` (ver J01 en [§5.1](#51-capítulo-1-variables-y-mutabilidad)), y el último paso pide teclear sin fichas el `let mut` y el `+=` («escribir con red», canon K81).
- **Recompensa:** pestillo 1 e insignia «Lacre y bisagra»; si se abre sin alarmas y sin pistas, también «Ni una sola alarma» (catálogo de sistemas §6, canon K48).

---

### 3.6 Capítulo 2: Mercado de Pesos y Medidas. Tipos de datos

- **Rust Book:** 3.2 Tipos de datos. **Etapas:** `etapa01_hola` (tipos) y `etapa02_primera_caja` (`parse`).
- **Prerrequisitos:** capítulo 1.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Elegir el tipo entero adecuado (con o sin signo, tamaño) para un dato del juego. | 5 de 6 en «elegir el tipo». |
| 2 | Predecir el resultado de `/` y `%` entre enteros y la división con `f64`. | 3 de 3 predicciones. |
| 3 | Explicar los tres desbordamientos: literal fuera de rango (no compila), suma en modo depuración (pánico), suma en `--release` (da la vuelta). | Clasifica 3 casos. |
| 4 | Diferenciar `char` (`'G'`) de texto (`"G"`). | Arregla E0308 con comillas simples. |
| 5 | Acceder a tuplas (`.0`) y arrays (`[0]`) y saber cuándo un índice fuera de rango se detecta al compilar y cuándo al ejecutar. | 2 de 2. |
| 6 | Anotar el tipo cuando la inferencia no basta (`parse`). | Arregla E0284. |
| 7 | Convertir con `as` sabiendo que **trunca** y puede dar la vuelta. | Predice `2.9 as u32` y `-1 as u8`. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C02.1 | Enteros con signo (`i32`, `i64`) y sin signo (`u8`, `u32`, `u64`, `usize`); rangos |
| C02.2 | Inferencia de tipos y anotación `: tipo`; `i32` y `f64` por defecto |
| C02.3 | Desbordamiento: literal fuera de rango, pánico en depuración, vuelta en `--release` |
| C02.4 | `f64`; división entera frente a decimal; resto `%` |
| C02.5 | `bool` |
| C02.6 | `char` (comillas simples, un carácter Unicode) frente a texto (comillas dobles) |
| C02.7 | Tuplas: agrupar valores de tipos distintos; acceso con `.0`, `.1` |
| C02.8 | Arrays `[T; N]`: tamaño fijo, índice desde 0 |
| C02.9 | Conversiones: `as` (trunca) y `parse` (necesita saber el tipo) |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `7 / 2` da `3.5`. | R02.1 |
| Se puede mezclar entero y decimal libremente (`10 + 2.5`). | R02.3 |
| Un número es un número: cualquier tipo sirve para cualquier dato. | R02.2 |
| `'G'` y `"G"` son lo mismo. | R02.7 |
| Los arrays empiezan en 1 / pueden crecer. | R02.5, R02.6 |
| Rust detecta todos los errores al compilar. | R02.6 (pánico al ejecutar) |
| `as` redondea. | R02.8 (verificado: `2.9 as u32` da `2`; `-1` como `u8` da `255`) |

**Errores del compilador y de ejecución**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0277 | `cannot add a float to an integer` | `10 + 2.5`. |
| E0277 | `` cannot multiply `{integer}` by `{float}` `` | `12 * 55.5` con variables. |
| (lint) | ``literal out of range for `u8` `` + nota ``the literal `300` does not fit into the type `u8` whose range is `0..=255` `` | `let llave: u8 = 300;` |
| E0308 | `` expected `char`, found `&str` `` + `` help: if you meant to write a `char` literal, use single quotes `` | `let inicial: char = "G";` |
| E0284 | `type annotations needed` + `` help: consider giving `intento` an explicit type `` | `"42".parse().unwrap()` sin tipo. |
| (lint) | `this operation will panic at runtime` + `index out of bounds: the length is 3 but the index is 3` | Índice constante fuera de rango. |
| Pánico | `index out of bounds: the len is 3 but the index is 3` | Índice calculado fuera de rango. |
| (lint) | `this arithmetic operation will overflow` | `let total = cerrojos + 10;` con `let cerrojos: u8 = 250;`: el Escribano hace la cuenta sin ejecutar y no compila, tampoco con `-O` (`arithmetic_overflow`). |
| Pánico | `attempt to add with overflow` | R02.9: `cerrojos += 10` sobre `let mut cerrojos: u8 = 250;`, en depuración (con `-O` imprime `4`). |

**Explicación visual: «Las básculas del mercado»**

1. Cada tipo es un **molde de casillero**. Un `u8` es una cajita de 8 compartimentos de bit con una regla debajo: `0..=255`; un `i8` muestra `-128..=127`. Tamaños reales: `u8` 1 byte, `i32` 4, `char` 4, `bool` 1.
2. Desbordamiento: una **báscula** de tres ruedas marca `250`. Se suma `10`. En **modo depuración** la báscula se bloquea y llega la inspectora con la linterna a la línea (pánico `attempt to add with overflow`). En **modo `--release`** las ruedas dan la vuelta y marcan `004` (verificado: `rustc -O` imprime `4`). Un recuadro aparte recuerda el otro caso: si el Escribano puede hacer la cuenta sin ejecutar (`let total = cerrojos + 10;` con `cerrojos` sin `mut`, o `250u8 + 10` escrito tal cual), no compila.
3. `char` frente a texto: una **ficha suelta** (`'G'`) frente a un tramo de **cinta de teletipo** (`"G"`), aunque el tramo tenga una sola letra.
4. Tupla: un molde con compartimentos de formas distintas etiquetados `.0`, `.1`, `.2`.
5. Array: una fila de casilleros numerados **desde 0**. Pedir el `[3]` de un array de 3 dibuja un hueco con contorno punteado donde no hay casillero. Si el `3` está escrito tal cual, lo rechaza el Escribano (al compilar); si se calcula, llega la inspectora (al ejecutar).

**Jefe J02: «El tasador»**

- **Web:** clasificar 8 objetos del botín por tipo (elegir el tipo) y predecir qué pasa con `cerrojos += 10` sobre `let mut cerrojos: u8 = 250;` (el programa de R02.9) en depuración y en `--release`: se detiene con `attempt to add with overflow` y, optimizado, imprime `4`. No se usa `250u8 + 10` escrito tal cual, porque no compila (canon K114).
- **Escritorio:** como en la web, `J02` es de montaje [canon K98]; uno de sus pasos es arreglar un programa con tres errores de tipos que llegan en dos oleadas (primero E0277 y E0308; al arreglarlos aparece el literal fuera de rango). Se valida que compile e imprima `666 256 T`. Detalle curioso que el Jefe comenta: `12.0 * 55.5` se imprime como `666`, sin decimales, porque el valor es exacto.
- **Recompensa:** lupa de tasador (trofeo de la trastienda), pestillo 2 e insignia «Ojo de tasador».

---

### 3.7 Capítulo 3: Calle de los Oficios. Funciones

- **Rust Book:** 3.3 Funciones. **Etapa:** `etapa04_pistas` (funciones propias).
- **Prerrequisitos:** capítulos 1 y 2.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Definir funciones con parámetros con tipo y llamarlas. | Escribe la firma correcta en 2 de 2 huecos. |
| 2 | Declarar el tipo de retorno con `->` y devolver con la última expresión. | Rellena el cuerpo sin `;`. |
| 3 | Distinguir sentencia de expresión y predecir el valor de un bloque `{}`. | 2 de 2 predicciones. |
| 4 | Diagnosticar el `;` final que convierte el resultado en `()` (E0308). | 3 de 3. |
| 5 | Arreglar llamadas con número de argumentos incorrecto (E0061). | 1 de 1. |
| 6 | Explicar que pasar un entero a una función pasa una **copia**. | Predice la salida de R03.5. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C03.1 | Definir (`fn nombre() {}`) y llamar (`nombre()`) |
| C03.2 | Parámetros: el tipo es obligatorio |
| C03.3 | Retorno con `-> Tipo` |
| C03.4 | Expresión frente a sentencia; un bloque `{}` tiene valor |
| C03.5 | El `;` final convierte una expresión en sentencia (valor `()`) |
| C03.6 | `return` para salir antes |
| C03.7 | Paso por valor: con enteros, la función recibe una copia |
| C03.8 | Las funciones se pueden definir antes o después de usarse |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Los parámetros no necesitan tipo. | R03.6 |
| El `;` de la última línea da igual. | R03.1 |
| `return` es obligatorio. | R03.4 |
| Hacer `println!` dentro de la función es «devolver» el valor. | Opción múltiple del banco completo |
| La función cambia la variable de quien la llama. | R03.5 |
| Hay que definir la función antes de usarla. | Ejemplo resuelto del plan del Jefe (verificado: compila) |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0308 | `` expected `u32`, found `()` `` + `` implicitly returns `()` as its body has no tail or `return` expression `` + `help: remove this semicolon to return this value` | `;` al final de la expresión de retorno. |
| E0061 | `this function takes 2 arguments but 1 argument was supplied` + `` argument #2 of type `u32` is missing `` | Falta un argumento. |
| (sin código) | `` expected one of `:`, `@`, or `\|`, found `)` `` + `help: if this is a parameter name, give it a type` | Parámetro sin tipo. |
| (sin código) | `` expected expression, found `let` statement `` | `let x = (let y = 6);` (ejemplo del libro). |

**Explicación visual: «El taller de la calle de los Oficios»**

1. La función es un **taller** con una **ventanilla de entrada** por parámetro (rótulo con nombre y tipo: `botin: u32`) y un **mostrador de salida** con el tipo de retorno (`-> u32`).
2. Al llamarla, se pone una **bandeja nueva** encima de las demás en el mostrador de la pila, y una **fotocopia** del valor entra por la ventanilla. El casillero original sigue en la bandeja de `main`, sin cambiar.
3. El taller trabaja sus líneas. La última línea **sin `;`** deja su resultado en el mostrador de salida y llega a quien llamó.
4. Si la última línea tiene `;`, en el mostrador aparece una **caja vacía** `()`. El Escribano compara su forma con el rótulo `-> u32`: no encaja, y su ficha E0308 señala el `;`.
5. Paso por valor (R03.5): dentro del taller la copia baja de `100` a `60`; al terminar, la bandeja del taller se retira y el casillero de `main` sigue en `100`.

**Jefe J03: «Las herramientas del cerrajero»**

- **Web:** ordenar líneas de tres funciones (parsons con dos líneas trampa: una con `;` final y otra sin tipo en el parámetro) y predecir el resultado de llamarlas.
- **Escritorio** (con el taller preparado; sin él, el montaje de la web, canon K98): escribir `parte_de_cada_uno`, `lo_que_sobra` y `bonus`. Pruebas ocultas incluidas en [§5.3](#53-capítulo-3-funciones).
- **Recompensa:** banco de trabajo del taller (se desbloquea el modo taller con la etapa 04), pestillo 3 e insignia «Lo último, sin punto y coma».

---

### 3.8 Capítulo 4: Cocheras del Tranvía. Control de flujo

- **Rust Book:** 3.5 Flujo de control y 2 (juego de adivinanzas, como proyecto de integración). **Etapas:** `etapa02_primera_caja` (`if`) y `etapa03_alarma` (`loop`, `break`).
- **Prerrequisitos:** capítulos 1 a 3.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Escribir `if`/`else if`/`else` con condiciones `bool`, combinadas con `&&`, `\|\|`, `!`. | 3 de 3 huecos. |
| 2 | Usar `if` como expresión (mismo tipo en ambas ramas, `else` obligatorio). | Arregla E0308 y E0317. |
| 3 | Predecir cuántas vueltas da un `for` con `..`, `..=` y `.rev()`. | 3 de 3. |
| 4 | Usar `loop` con `break valor`, `while` y `continue`. | 2 de 2 predicciones. |
| 5 | Salir de bucles anidados con etiquetas. | 1 de 1. |
| 6 | Combinarlo todo en el juego de adivinar el número. | Jefe o etapa 03 del taller. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C04.1 | `if`/`else if`/`else`; la condición debe ser `bool` |
| C04.2 | Comparaciones (`==`, `!=`, `<`, `>=`...) y lógica (`&&`, `\|\|`, `!`) |
| C04.3 | `if` como expresión |
| C04.4 | `loop` y `break` (con valor) |
| C04.5 | `while` |
| C04.6 | `for` con rangos `a..b` (sin `b`), `a..=b` (con `b`) y `.rev()` |
| C04.7 | `for` sobre arrays |
| C04.8 | `continue` |
| C04.9 | Etiquetas de bucle (`'pasillos:`) |
| C04.10 | Integración: el juego de adivinar |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Un número sirve como condición (`if alarmas`), como en otros lenguajes. | R04.2 |
| `1..4` incluye el 4. | R04.1 |
| `if` sin `else` devuelve algo. | R04.4, segunda parte (E0317) |
| `break` termina el programa; `continue` sale del bucle. | R04.5 |
| `while` comprueba la condición al final. | Traza del banco completo |
| Las ramas de un `if` pueden devolver tipos distintos. | R04.4 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0308 | `mismatched types` (`` expected `bool`, found `u32` ``) | `if alarmas {` con un número. |
| E0308 | `` `if` and `else` have incompatible types `` | Una rama da texto y otra número. |
| E0317 | `` `if` may be missing an `else` clause `` + `` note: `if` expressions without `else` evaluate to `()` `` | `let rango = if botin > 100 { "Carterista" };` |
| E0277 | `` `{integer}` is not an iterator `` + nota sobre `start..end` | `for i in 5`. |

**Explicación visual: «Las cocheras del tranvía»**

1. El programa es un **tranvía** que avanza parada a parada: cada parada es una línea de código.
2. `if` es la **aguja de desvío** con un semáforo que solo entiende verde o rojo (`true`/`false`). Si recibe un número, el semáforo se queda en gris y el Escribano entrega la ficha E0308.
3. `loop` es la **vía circular**; `break` es la **palanca de freno**; `break valor` deja un paquete en el andén, que se convierte en el valor del `loop`.
4. `for intento in 1..4`: el tranvía para en `1`, `2` y `3`; la parada `4` se ve con contorno punteado y el cartel «no incluida». Con `1..=4`, la parada `4` se ve normal.
5. `continue`: el tranvía se salta el resto de esa vuelta y vuelve a la primera parada del circuito.

**Jefe J04: «La ronda del vigilante»**

- **Web:** parsons de la ronda (con un `1..15` trampa que deja fuera el piso 15) y predicción de lo que se imprime en los pisos 9, 10 y 15. Como en `J00` a `J03`, el último paso del montaje se teclea sin fichas [canon K81].
- **Escritorio** (con el taller preparado, K98): escribir el programa completo; se compara la salida exacta de 15 líneas.
- **Recompensa:** billete de tranvía de la Línea 1 (trofeo), pestillo 4 e insignia «La palanca de freno»; se desbloquea en el taller la etapa 03 (la alarma).

---

### 3.9 Capítulo 5: El Puerto. Propiedad (*ownership*)

- **Rust Book:** 4.1 ¿Qué es el *ownership*? **Etapa:** `etapa07_struct_caja` (metáfora de dar y prestar la caja).
- **Prerrequisitos:** capítulos 1 a 4.
- **Importancia:** es el capítulo que distingue a Rust. Aquí se estrena la lámina estrella, **la consigna del puerto**, que se reutiliza en los capítulos 6, 7, 11 y 14.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Explicar con la lámina de la consigna qué vive solo en el mostrador (pila: `i32`, `bool`, `char`) y qué tiene además datos en la consigna (montículo: `String`, `Vec`). | Clasifica 6 tipos. |
| 2 | Enunciar las tres reglas: cada valor tiene un dueño; solo uno a la vez; cuando el dueño sale de su ámbito, el valor se libera. | Ordena y completa las reglas. |
| 3 | Predecir si una asignación o una llamada **mueve** o **copia**, y señalar la línea donde se mueve. | 4 de 5. |
| 4 | Usar `.clone()` a conciencia y explicar su coste. | Opción múltiple con justificación. |
| 5 | Señalar dónde se libera la memoria (*drop*). | Señala la llave de cierre correcta en 2 de 2. |
| 6 | Arreglar E0382 de dos maneras: clonando o devolviendo la propiedad. | Jefe J05. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C05.1 | Pila (el mostrador con bandejas) y montículo (la consigna del puerto), a nivel intuitivo |
| C05.2 | `String` (en la consigna, puede crecer) frente a literal `"..."` (fijo, dentro del programa) |
| C05.3 | Las tres reglas de la propiedad |
| C05.4 | Mover al asignar (`let b = a;`) |
| C05.5 | Mover al pasar a una función y al devolver |
| C05.6 | Tipos `Copy` (enteros, `bool`, `char`, tuplas de ellos): se copian solos porque copiarlos tal cual es seguro; **no depende del tamaño** [canon K83] |
| C05.7 | `.clone()`: copia completa, explícita y con coste |
| C05.8 | Liberación (*drop*) al final del ámbito, en orden inverso |
| C05.9 | Devolver la propiedad (también con tuplas) |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Asignar siempre copia todo. | R05.1 |
| Mover copia los datos de la consigna y borra los viejos. | Lámina: solo viaja la llave (su chapa: dirección, longitud y capacidad) |
| Tras moverla, la variable queda como un texto vacío. | R05.1: no se puede ni leer, lo impide el compilador |
| Los enteros también se mueven. | R05.2 |
| La memoria se libera al acabar el programa. | R05.5 |
| `clone()` es siempre malo / siempre la solución. | R05.4 y panel del jefe |
| `String` y `&str` son lo mismo. | Plan del Jefe y capítulo 7 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0382 | `` borrow of moved value: `plano` `` + `` move occurs because `plano` has type `String`, which does not implement the `Copy` trait `` + `value moved here` + `value borrowed here after move` + `help: consider cloning the value if the performance cost is acceptable` | Usar tras mover por asignación. |
| E0382 | Igual, más `` note: consider changing this parameter type in function `esconder` to borrow instead if owning the value isn't necessary `` | Usar tras pasar a una función. |
| E0382 | `` use of moved value: `carga` `` + `value used here after move` | Pasar dos veces el mismo `String` a funciones que lo toman. |
| E0425 | `` cannot find value `b` in this scope `` + `` help: the binding `b` is available in a different scope in the same function `` | Usar una variable fuera de su bloque. |

**Explicación visual: «La consigna del puerto»** (la lámina estrella; dirección creativa §6.3.1 a §6.3.3)

Tres columnas: a la izquierda, el **código** con la línea actual (avanza con la manivela); en el centro, **el mostrador con bandejas** (la pila), con un casillero por variable; a la derecha, **la consigna del puerto** (el montículo), con taquillas numeradas. Rótulo fijo: «los números de taquilla son de ejemplo».

1. `let plano = String::from("Banco Central, planta 2");`: en la bandeja de `main` aparece el casillero `plano` con una **llave patentada** colgada; su chapa lleva tres datos: *taquilla* (dirección), *ocupado* (23) y *capacidad* (23). En la consigna, la taquilla se llena con las letras.
2. `let copia = plano;`: la llave **viaja** al casillero `copia`. `plano` queda con el **gancho vacío** y el sello **Movido**. La taquilla **no se toca**: un destello breve muestra que sigue igual (ni se copia ni se borra).
3. `println!("{plano}");`: Ferro intenta seguir la llave de `plano` y no encuentra ninguna. El Escribano entrega la ficha **E0382** con tres hilos finos hacia las anotaciones reales del mensaje: «move occurs because...», «value moved here» y «value borrowed here after move».
4. Variante con `.clone()`: **encargar una taquilla gemela** [canon K84]: taquilla nueva con el mismo contenido y su propia llave para `copia`; aparece un relojito con el contador de bytes: «esto cuesta».
5. Variante con enteros (`let copia = codigo;`): **fotocopia** en la bandeja; no hay llave ni consigna. Rótulo: «Los tipos `Copy` se copian solos».
6. Fin de ámbito `}`: la bandeja se retira y sus casilleros se apagan **en orden inverso** a su creación. Si un casillero tenía llave, su taquilla se **vacía** (*drop*). Un casillero con el gancho vacío no vacía nada: por eso no hay doble liberación.
7. Llamada a función: se pone una **bandeja nueva** encima. La llave viaja a la bandeja de la función. Al retirarse esa bandeja, si nadie ha devuelto la llave, la taquilla se vacía.

**Jefe J05: «El contrabando del muelle»**

- **Web:** traza de propiedad: para cada línea de un programa de 12 líneas, marcar el estado de `carga` (viva, movida, liberada). Después, elegir las dos correcciones válidas de cuatro propuestas.
- **Escritorio:** arreglar el programa **sin usar `.clone()`**, devolviendo la propiedad con una tupla (versión rota y solución verificadas en [§5.5](#55-capítulo-5-propiedad)). El validador busca `.clone()` en el texto y, si aparece, pide otra solución.
- **Recompensa:** pestillo 5 e insignia «Una llave, un dueño»; se desbloquea **la lámina de la consigna** como herramienta del taller: cualquier fragmento de los capítulos 5 a 7 se puede ver paso a paso con la manivela.

---

### 3.10 Capítulo 6: El Archivo Municipal (I). Referencias y préstamos

- **Rust Book:** 4.2 Referencias y préstamos. **Etapa:** `etapa07_struct_caja`.
- **Prerrequisitos:** capítulo 5.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Crear `&` y `&mut` y pasarlos a funciones con firma y llamada coherentes. | 3 de 3 huecos. |
| 2 | Enunciar la regla: **o muchos lectores o un solo escritor**, y las referencias siempre deben ser válidas. | Opción múltiple. |
| 3 | Predecir si un fragmento compila aplicando que un préstamo dura **hasta su último uso**. | 4 de 5 en «¿compila?». |
| 4 | Usar `*` para modificar a través de `&mut`. | Arregla E0368. |
| 5 | Diagnosticar E0596, E0499, E0502 y E0106. | Empareja 4 errores con su causa. |
| 6 | Elegir entre mover, prestar para leer o prestar para escribir al diseñar una función. | Elige la firma en 3 de 3. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C06.1 | Referencia `&`: préstamo de lectura (pase de visita) |
| C06.2 | `&mut`: préstamo de escritura (pase de obra); la variable debe ser `mut` |
| C06.3 | Regla: muchos `&` **o** un `&mut`, nunca a la vez |
| C06.4 | Un préstamo dura hasta su último uso (*non-lexical lifetimes*) |
| C06.5 | Desreferenciar con `*` |
| C06.6 | No existen referencias colgantes: no se devuelve una referencia a algo local |
| C06.7 | Diseñar firmas: `T`, `&T` o `&mut T` |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `&` hace una copia. | Lámina: el pase de visita mira la taquilla original |
| Para `&mut x` no hace falta que `x` sea `mut`. | R06.6 |
| Un préstamo dura hasta el final del bloque. | R06.3 (compila) frente a R06.4 (no compila) |
| Se puede modificar a través de `&`. | R06.1 |
| Se puede devolver una referencia a una variable local. | R06.5 |
| El comprobador de préstamos es arbitrario. | Cintas de tiempo: siempre la misma regla visible |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0596 | `` cannot borrow `*sobre` as mutable, as it is behind a `&` reference `` + `help: consider changing this to be a mutable reference` | Modificar a través de `&`. |
| E0596 | `` cannot borrow `mochila` as mutable, as it is not declared as mutable `` | `&mut` sobre variable sin `mut`. |
| E0499 | `` cannot borrow `plano` as mutable more than once at a time `` + `first mutable borrow occurs here` / `second mutable borrow occurs here` / `first borrow later used here` | Dos `&mut` vivos. |
| E0502 | `` cannot borrow `plano` as mutable because it is also borrowed as immutable `` | `&` y `&mut` vivos a la vez. |
| E0106 | `missing lifetime specifier` + `this function's return type contains a borrowed value, but there is no value for it to be borrowed from` + `help: instead, you are more likely to want to return an owned value` | Devolver `&String` creado dentro. |
| E0368 | `` binary assignment operation `+=` cannot be applied to type `&mut {integer}` `` + `` help: `+=` can be used on `{integer}` if you dereference the left-hand side `` | Olvidar el `*`. |

**Explicación visual: «Las ventanillas de consulta del Archivo»** (continuación de la consigna; dirección creativa §6.3.4)

1. `let vistazo = &plano;`: aparece un **pase de visita** (azul, con un ojo) que mira la taquilla por la ventanilla. `plano` conserva su llave: sigue siendo la dueña.
2. En el margen del código aparecen las **cintas de tiempo**: una por llave (de su `let` a su `}`) y una por pase (desde que se crea hasta su **último uso**).
3. Varias cintas de pases de visita pueden solaparse sin problema.
4. Un **pase de obra** (naranja, con llave inglesa) es único: si su cinta se solapa con cualquier otra cinta de pase, la zona de solape se marca con trama, parpadea **una vez** y el Escribano entrega la ficha E0502 (o E0499 si son dos pases de obra), con las tres anotaciones reales (`immutable borrow occurs here`, `mutable borrow occurs here`, `immutable borrow later used here`) ancladas a sus líneas.
5. R06.3 frente a R06.4: el mismo código con una línea cambiada de sitio. En R06.3 la cinta del pase de visita termina **antes** de que empiece la del pase de obra (no hay solape: compila). En R06.4 se estira hasta la última línea (hay solape: E0502). Es la imagen que resume el capítulo.
6. Referencia colgante: la función intenta devolver un pase de una taquilla que se vaciará al retirar su bandeja. La cinta del pase sobresaldría de la cinta de la llave; el Escribano lo rechaza **antes** de que salga (E0106).

**Jefe J06: «El pase de obra»**

- **Web:** reordenar 8 líneas (parsons) para que el programa compile e imprima una salida dada, viendo en vivo las cintas de tiempo de cada orden que se prueba.
- **Escritorio:** escribir `anadir_herramienta(mochila: &mut String, herramienta: &str)` y `cuantas_herramientas(mochila: &String) -> usize`. Pruebas ocultas en [§5.6](#56-capítulo-6-referencias-y-préstamos).
- **Recompensa:** carné del Archivo (decorativo). `J06` es la caja de la sala «Ventanillas de consulta» y no retira pestillo: el pestillo 6 llega con `J07` [canon K21]. La insignia de maestría «Ni un préstamo de más» se gana al pulir todas las llaves `C06.*` (sistemas §6).

---

### 3.11 Capítulo 7: El Archivo Municipal (II). *Slices* y texto

- **Rust Book:** 4.3 El tipo *slice* (y avance de 8.2, *strings* en UTF-8). **Etapa:** `etapa04_pistas` (`texto_a_digitos(&texto)` recibe un `&str`).
- **Prerrequisitos:** capítulo 6.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Tomar trozos con `[a..b]`, `[..b]`, `[a..]` y `[..]` de textos y arrays. | 3 de 3 predicciones. |
| 2 | Explicar que `&str` es un trozo prestado de texto y que los literales son `&str`. | Opción múltiple. |
| 3 | Preferir `&str` en parámetros y arreglar el E0308 de `&String` frente a `&str`. | Arregla R07.5. |
| 4 | Predecir el pánico al cortar por la mitad de una letra con tilde o eñe. | R07.4. |
| 5 | Explicar por qué no se puede hacer `texto[0]`. | R07.2. |
| 6 | Explicar que un *slice* es un préstamo y bloquea modificar el original. | R07.3. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C07.1 | Rangos de *slice*: `[a..b]`, `[..b]`, `[a..]`, `[..]` |
| C07.2 | `&str` como trozo de un `String`; los literales son `&str` |
| C07.3 | Parámetros `&str`: aceptan `&String` y literales |
| C07.4 | UTF-8: los índices son **bytes**; `á`, `é`, `ñ`, `Ñ` ocupan 2 bytes |
| C07.5 | Un `String` no se indexa con `[i]` |
| C07.6 | *Slices* de arrays y vectores: `&[T]` |
| C07.7 | Un *slice* es un préstamo |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Un *slice* copia el texto. | Lámina: es una ventanilla sobre la cinta original |
| `[0..3]` incluye la posición 3. | R07.1 |
| Los índices cuentan letras. | R07.4, R07.3 (`"cámara"` ocupa 7 bytes) |
| `texto[0]` da la primera letra. | R07.2 |
| Un literal `"..."` es un `String`. | R07.5 |

**Errores del compilador y de ejecución**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0277 | `` the type `str` cannot be indexed by `{integer}` `` + `` string indices are ranges of `usize` `` + ``note: you can use `.chars().nth()` or `.bytes().nth()` `` | `clave[0]`. |
| E0502 | `` cannot borrow `nota` as mutable because it is also borrowed as immutable `` | `nota.clear()` con un *slice* vivo. |
| E0308 | `` expected `&String`, found `&str` `` | Pasar un literal a `fn gritar(texto: &String)`. |
| Pánico | `` end byte index 1 is not a char boundary; it is inside 'Ñ' (bytes 0..2 of string) `` | `&apodo[0..1]` con `"Ñata"`. |

**Explicación visual: «La ventanilla que enmarca un tramo»** (dirección creativa §6.3.7)

1. El `String` es una **cinta de teletipo** guardada en la consigna; cada casilla es un byte y lleva encima su número de posición (0, 1, 2...).
2. Las letras con tilde y la eñe ocupan **dos casillas unidas por una grapa de latón**. `"cámara"` ocupa 7 casillas: `c`, `á` (2), `m`, `a`, `r`, `a`.
3. Un *slice* es una **ventanilla** que enmarca las casillas desde `a` hasta antes de `b`: borde izquierdo continuo y borde derecho punteado (extremo no incluido).
4. `&apodo[0..1]` sobre `"Ñata"`: la ventanilla cortaría entre las dos casillas de la `Ñ`; la grapa salta y llega la inspectora con la linterna a la línea 3, con el mensaje real del pánico.
5. La ventanilla es un **pase de visita**: si después se intenta `clear()` mientras la ventanilla se sigue usando, aparecen las cintas de tiempo del capítulo 6 y la ficha E0502.
6. Los literales `"..."` se dibujan como **rótulos pintados en la pared** del programa, fuera de la consigna: están ahí toda la ejecución.

**Jefe J07: «El último tramo»**

- **Web:** completar con huecos una función `ultima_palabra` (recorrido de bytes hacia atrás) y predecir su resultado con `"cámara acorazada"`, `"botín"` y `""`.
- **Escritorio:** escribir `ultima_palabra(texto: &str) -> &str` que funcione con tildes y eñes. Pruebas en [§5.7](#57-capítulo-7-slices-y-texto).
- **Recompensa:** grapa de latón (decorativa), pestillo 6 e insignia «Pase de visita» (el Archivo Municipal entero). La insignia de maestría «Ni un byte partido» se gana al pulir todas las llaves `C07.*`.

---

### 3.12 Capítulo 8: La Jefatura. *Structs* y métodos

- **Rust Book:** 5 (definir e instanciar, programa de ejemplo, sintaxis de métodos). **Etapa:** `etapa07_struct_caja`.
- **Prerrequisitos:** capítulos 5 a 7.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Definir un `struct` y crear instancias con todos sus campos (y la abreviatura de campos). | Arregla E0063. |
| 2 | Leer y modificar campos sabiendo que `mut` se aplica a la instancia entera. | Arregla E0594. |
| 3 | Mostrar un `struct` con `#[derive(Debug)]` y `{:?}`/`{:#?}`. | Arregla E0277 de `Display`. |
| 4 | Escribir métodos eligiendo `&self`, `&mut self` o `self`, y justificarlo. | 3 de 3 en «elegir la firma». |
| 5 | Escribir funciones asociadas (`nueva`) y llamarlas con `::`. | Arregla E0599. |
| 6 | Predecir el movimiento parcial con la sintaxis de actualización `..otro`. | R08.5. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C08.1 | Definir un `struct` y crear instancias |
| C08.2 | Acceso y modificación de campos; `mut` en toda la instancia |
| C08.3 | Abreviatura de campos y sintaxis de actualización `..otro` (mueve los campos no `Copy`) |
| C08.4 | *Tuple structs* (`struct Botin(u32);`) y *unit structs* (`struct Ganzua;`) |
| C08.5 | `#[derive(Debug)]`, `{:?}` y `{:#?}` |
| C08.6 | `impl` y métodos: `&self`, `&mut self`, `self` |
| C08.7 | Funciones asociadas y `Self` |
| C08.8 | Llamar: `instancia.metodo()` frente a `Tipo::funcion()` |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Se puede hacer `mut` un solo campo. | R08.2 |
| `println!("{}", ...)` sirve para cualquier `struct`. | R08.1 |
| Hay que pasar `self` a mano al llamar un método. | Ejemplo resuelto del plan del Jefe |
| `caja.nueva(...)` crea otra caja. | R08.6 |
| `..otro` copia todo. | R08.5 |
| Un `struct` que solo tiene números se copia solo, como los enteros. | R08.7 (`Caja` con un `u32` se mueve: no es `Copy` salvo `#[derive(Clone, Copy)]`) [canon K83] |
| Un método modifica la instancia aunque reciba `&self`. | R08.4 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0277 | `` `Ladron` doesn't implement `std::fmt::Display` `` + `` note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead `` | `println!("{gato}")`. |
| E0594 | `` cannot assign to `caja.intentos`, as `caja` is not declared as mutable `` | Instancia sin `mut`. |
| E0063 | `` missing field `intentos` in initializer of `Caja` `` | Falta un campo. |
| E0599 | `` no method named `nueva` found for struct `Caja` in the current scope `` + `this is an associated function, not a method` + `help: use associated function syntax instead` | Llamar una función asociada con `.`. |
| E0382 | `` borrow of partially moved value: `gato` `` + `` partial move occurs because `gato.apodo` has type `String`, which does not implement the `Copy` trait `` | Usar el original tras `..gato`. |
| E0382 | `` borrow of moved value: `caja` `` + `` `caja` moved due to this method call `` + `` note: `Caja::vaciar` takes ownership of the receiver `self`, which moves `caja` `` | Usar la instancia tras un método con `self`. |

**Explicación visual: «Formularios y fichas de la Jefatura»**

1. La definición del `struct` es un **formulario en blanco**; cada instancia, una **ficha rellena** con un campo por línea. La ficha es dueña de sus campos.
2. Sin `mut`, la ficha entera está **sellada con lacre**: al intentar escribir en un campo, el lacre no cede y llega la ficha E0594 del Escribano. Con `mut`, se rompe el lacre de toda la ficha a la vez (nunca de un solo campo).
3. Métodos: `&self` es **consultar** la ficha (pase de visita); `&mut self`, **corregirla** (pase de obra); `self`, **entregarla** (la llave: el casillero queda con el sello Movido).
4. `Ladron { botin: 0, ..gato }`: se rellena una ficha nueva; `botin` se escribe a mano; el campo `apodo` (un `String`) **entrega su llave** de la ficha vieja a la nueva. En la ficha vieja solo esa línea queda con el sello Movido: «parcialmente movida».
5. `Caja::nueva(3)` se dibuja como la **ventanilla** de la Jefatura que entrega fichas nuevas; `caja.probar(...)`, como alguien que trabaja **sobre** una ficha que ya existe.

**Jefe J08: «La ficha de la caja»**

- **Web:** completar el `impl Caja` eligiendo para cada método `&self`, `&mut self` o `self` y predecir la salida de una secuencia de llamadas.
- **Escritorio:** implementar `Caja::nueva`, `probar` y `agotada`. Pruebas ocultas en [§5.8](#58-capítulo-8-structs-y-métodos).
- **Recompensa:** sello de la Jefatura, pestillo 7 e insignia «Ficha bien rellena»; se desbloquea en el taller la etapa 07.

---

### 3.13 Capítulo 9: Casino Oriente. *Enums*, `Option` y `match`

- **Rust Book:** 6 (definir un *enum*, `match`, `if let` y `let...else`) y avance de 19.3 (guardas `if` en patrones). **Etapas:** `etapa06_entrada_segura` (`Option`, `Result`, `match`) y `etapa08_enums`.
- **Prerrequisitos:** capítulo 8.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Definir *enums* con variantes sin datos, con datos tipo tupla y con campos con nombre. | Escribe un *enum* de 3 variantes. |
| 2 | Escribir un `match` exhaustivo y arreglar E0004. | 3 de 3. |
| 3 | Extraer datos en los patrones y usar literales en ellos. | Predice R09.2. |
| 4 | Predecir qué brazo se ejecuta sabiendo que gana **el primero que encaja** (y que `_` arriba deja el resto inalcanzable). | R09.6. |
| 5 | Usar `Option<T>` en vez de valores «vacíos» y arreglar los errores de usarlo como si fuera `T`. | Arregla R09.3. |
| 6 | Usar `if let` y `let...else`. | 2 de 2 predicciones. |
| 7 | Usar guardas `if` en un brazo (avance). | Jefe J09. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C09.1 | Definir un *enum*: un valor es **una** de varias variantes |
| C09.2 | Variantes con datos (`Probar(u32)`, `Sonando { segundos: u32 }`) |
| C09.3 | `match` exhaustivo |
| C09.4 | Patrones que extraen datos y patrones con literales (`Usar('e')`) |
| C09.5 | `_`, `..` y el orden de los brazos |
| C09.6 | `Option<T>`: `Some(valor)` o `None` |
| C09.7 | `if let` |
| C09.8 | `let ... else` |
| C09.9 | Guardas `if` en `match` (Rust Book 19.3, avance) |
| C09.10 | Métodos en *enums* (`impl TipoCaja`) |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Una variante es un texto. | Plan del Jefe: `TipoCaja::Hucha` no es `"Hucha"` |
| `Option<u32>` se puede usar como un `u32`. | R09.3 |
| `_` siempre es buena idea. | R09.6 (oculta variantes y avisos) |
| Los brazos «caen» al siguiente, como `switch` en C. | R09.2 |
| `None` es lo mismo que 0. | Opción múltiple del banco completo |
| El orden de los brazos no importa. | R09.6 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0004 | `` non-exhaustive patterns: `TipoCaja::Banco` not covered `` + `help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown` | Falta un brazo. |
| E0369 | `` cannot add `{integer}` to `Option<u32>` `` | `pista + 1` con `pista: Option<u32>`. |
| E0308 | `` expected `u32`, found `Option<u32>` `` + `` help: consider using `Option::expect` to unwrap the `Option<u32>` value, panicking if the value is an `Option::None` `` | Asignar un `Option` a un `u32`. |
| (aviso) | `unreachable pattern` + `no value can reach this` | `_` antes que otros brazos. |

**Explicación visual: «Las rampas del Casino Oriente»** (dirección creativa §6.3.6)

1. Un *enum* es un **selector rotativo** con posiciones fijas; la aguja apunta exactamente a una. Las variantes con datos tienen un **compartimento** junto a su posición.
2. `match` son las **rampas clasificadoras**, una por brazo, de arriba abajo. La ficha cae y prueba las rampas **en orden**; entra por la primera que encaja. Si el brazo extrae datos (`Probar(codigo)`), el contenido del compartimento sale con la etiqueta `codigo`.
3. Si falta la rampa de alguna variante, el Escribano **no deja abrir la mesa de juego**: dibuja la rampa que falta con contorno punteado y la etiqueta `TipoCaja::Banco` (E0004). Nunca se llega a ejecutar.
4. `_` es el **cajón de restos**. Al final, recoge lo que sobra. Arriba del todo, se lo traga todo y las rampas de debajo quedan a oscuras, sin uso, con la nota al margen «no value can reach this».
5. `Option` es el **apartado de correos**: con carta (`Some(carta)`) o con la tarjeta «vacío» (`None`). Para usar la carta hay que mirar antes (`match`, `if let`, `let...else`). `pista + 1` es intentar sumar un apartado cerrado a un número (E0369). `unwrap()` es abrirlo a lo bruto: si está vacío, llega la inspectora.

**Jefe J09: «La alarma del casino»**

- **Web:** completar un `match` con guardas que describe la máquina de estados de la alarma y predecir el estado tras una secuencia de eventos.
- **Escritorio:** implementar `Alarma::avanzar(self, ruido: bool) -> Alarma` con las transiciones Apagada, Sonando y Policía. Pruebas en [§5.9](#59-capítulo-9-enums-option-y-match).
- **Recompensa:** ficha del Casino Oriente (trofeo de la trastienda), pestillo 8 e insignia «Todas las rampas». El repaso nunca tiene alarmas, así que no hay «alarma silenciosa» ni «calor policial» que ganar [canon K45].

---

### 3.14 Capítulo 10: El Ayuntamiento. Módulos, paquetes y *crates*

- **Rust Book:** 7 (paquetes y *crates*, módulos, rutas, `use`, módulos en archivos) y una pizca de 14 (dependencias). **Etapas:** `etapa05_azar` (*crates* y `Cargo.toml`) y `etapa09_modulos` (el mercado negro).
- **Prerrequisitos:** capítulo 9.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Distinguir paquete, *crate* binario y *crate* de biblioteca, y leer un `Cargo.toml`. | Opción múltiple. |
| 2 | Organizar código en `mod` sabiendo que todo es privado por defecto. | Arregla E0603. |
| 3 | Hacer público un `struct` con campos privados y métodos públicos (encapsulación). | Explica por qué E0616 impide hacer trampas. |
| 4 | Escribir rutas con `crate::` y `super::`, y acortarlas con `use`. | Predice R10.3. |
| 5 | Repartir módulos en archivos con `mod nombre;`. | Arregla E0432 siguiendo el `help:`. |
| 6 | Añadir una dependencia externa en `[dependencies]` (o con `cargo add`). | Arregla el error de *crate* no enlazado. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C10.1 | Paquete, *crate* binario/biblioteca, `Cargo.toml` |
| C10.2 | `mod` y el árbol de módulos |
| C10.3 | Privado por defecto; `pub` |
| C10.4 | `pub struct` (cada campo decide) y `pub enum` (todas sus variantes públicas) |
| C10.5 | Rutas: `crate::`, `super::`, `self::`; los hijos ven lo privado de sus antepasados |
| C10.6 | `use`, `use a::{b, c}`, `as` |
| C10.7 | Módulos en archivos: `mod tienda;` busca `tienda.rs` |
| C10.8 | Dependencias externas: `rand` en `[dependencies]`, `cargo add` |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `pub struct` hace públicos todos los campos. | R10.2 |
| `use` copia código o «importa» el archivo. | R10.4 (hace falta `mod`) |
| Cada archivo `.rs` es un módulo automáticamente. | R10.4 |
| «Privado» es para ocultar secretos a otras personas. | Plan del Jefe: es para que el código no se use mal (anti-trampas) |
| Un módulo hijo no ve lo privado de su padre. | R10.3 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0603 | `` function `precio_estetoscopio` is private `` | Función sin `pub`. |
| E0603 | `` constant `PRECIO_BASE` is private `` | Constante sin `pub` usada desde fuera. |
| E0616 | `` field `dinero` of struct `Ladron` is private `` | Campo privado. |
| E0432 | `` unresolved import `tienda` `` + `` help: to make use of source file tienda.rs, use `mod tienda` in this file to declare the module `` | Falta `mod tienda;`. |
| E0432 + E0433 | `` unresolved import `rand` `` / `` cannot find module or crate `rand` in this scope `` + (con Cargo) `` help: if you wanted to use a crate named `rand`, use `cargo add rand` to add it to your `Cargo.toml` `` | Falta la dependencia. |

**Explicación visual: «El organigrama del Ayuntamiento»**

1. El *crate* es el Ayuntamiento; los módulos, **departamentos** del organigrama. Los despachos son **privados por defecto**; el letrero «Atención al público» es `pub`.
2. Una ruta como `crate::mercado::tuerto::rebaja` se anima como un recorrido por el organigrama desde la raíz, departamento a departamento. Si en el camino hay un despacho sin letrero, el recorrido se detiene y aparece la ficha E0603 sobre esa puerta.
3. `super::` es **subir al departamento padre**. Un departamento hijo puede entrar en los despachos de sus antepasados (R10.3), pero no al revés.
4. `use` es una **tarjeta de visita**: no copia nada, solo evita decir la ruta entera.
5. `pub struct Ladron` con `dinero` privado: la ficha está a la vista del público, pero el campo `dinero` va en un **sobre lacrado** que solo se abre por la ventanilla `pagar()`.
6. `mod tienda;` es **dar de alta** el departamento: el archivo `tienda.rs` existe, pero hasta que se da de alta no forma parte del organigrama (E0432 con el `help:` que lo propone).

**Jefe J10: «El organigrama»**

- **Web:** colocar las etiquetas `pub` mínimas para que el programa compile (se puntúa no dar más permisos de los necesarios) y predecir la salida.
- **Escritorio:** repartir el programa de un solo archivo en `ajustes.rs`, `banda.rs` y `tienda.rs`. El reto declara sus archivos (`[[archivo]]`) y el taller los compila con `rustc`, que admite `mod x;` si `x.rs` es del reto; se validan las pruebas de la API pública y que `dinero` sigue siendo privado [canon K82]. Versión de un solo archivo verificada en [§5.10](#510-capítulo-10-módulos-paquetes-y-crates).
- **Recompensa:** tarjeta de visita del Ayuntamiento, pestillo 9 e insignia «Atención al público»; se desbloquea la etapa 09 en el taller.

---

### 3.15 Capítulo 11: Gran Hotel Continental. Colecciones

- **Rust Book:** 8 (vectores, *strings* en UTF-8, *hash maps*). **Etapas:** `etapa04_pistas` (`Vec`) y `etapa14_hashmap`.
- **Prerrequisitos:** capítulos 7 y 9.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Crear y modificar un `Vec` (`Vec::new`, `vec![]`, `push`, `len`), y leer con `[i]` o con `get` sabiendo que `[i]` puede entrar en pánico y `get` devuelve `Option`. | R11.3. |
| 2 | Recorrer un `Vec` con `&`, `&mut` y por valor. | Predice R11.6. |
| 3 | Explicar por qué no se puede hacer `push` mientras hay una referencia a un elemento. | R11.1 con la lámina. |
| 4 | Construir textos con `push_str`, `format!` y `+`, sabiendo que `+` consume el `String` de la izquierda. | R11.5. |
| 5 | Medir texto: `len()` cuenta bytes; `chars().count()` cuenta caracteres. | R11.2. |
| 6 | Usar `HashMap`: `insert`, `get` (`Option<&V>`), `entry().or_insert()` para contar, y saber que no guarda orden. | R11.4 y jefe. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C11.1 | `Vec`: crear, `push`, `len` |
| C11.2 | Índice `[i]` (pánico si no existe) frente a `get(i)` (`Option`) |
| C11.3 | Recorrer con `&v`, `&mut v` y `v` |
| C11.4 | Préstamos y `Vec`: reubicación al crecer |
| C11.5 | `String`: `push_str`, `push`, `format!`, `+` |
| C11.6 | UTF-8: `len()` frente a `chars().count()` |
| C11.7 | `HashMap`: `insert`, `get`, `contains_key` |
| C11.8 | `entry(clave).or_insert(valor)` |
| C11.9 | Un `HashMap` no tiene orden |
| C11.10 | Propiedad al insertar claves y valores |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `v[10]` devuelve «nada» si no existe. | R11.3 (pánico real verificado) |
| `len()` de un texto cuenta letras. | R11.2 |
| Un `HashMap` guarda el orden de inserción. | Animación de dos ejecuciones (verificado: tres ejecuciones seguidas dieron tres órdenes distintos) |
| `apodo + &nombre` deja `apodo` intacto. | R11.5 |
| `get` devuelve el valor directamente. | R11.7 |
| Se pueden sumar dos `&str` con `+`. | Banco (E0369 verificado) |

**Errores del compilador y de ejecución**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0502 | `` cannot borrow `botines` as mutable because it is also borrowed as immutable `` | `push` con una referencia viva. |
| Pánico | `index out of bounds: the len is 3 but the index is 5` | `codigo[5]` con 3 elementos. |
| E0382 | `` borrow of moved value: `apodo` `` + `help: consider cloning the value if the performance cost is acceptable` | Usar el `String` de la izquierda tras `+`. |
| E0369 | `` cannot add `&str` to `&str` `` + ``note: string concatenation requires an owned `String` on the left`` | `"Hola, " + "Gato"`. |
| E0308 | `` expected `u32`, found `Option<&{integer}>` `` | `let p: u32 = precios.get("silenciador");` |

**Explicación visual: «La consigna del Gran Hotel»** (dirección creativa §6.3.4, el estante que se muda)

1. Un `Vec` es un **estante extensible** en la consigna, con huecos contiguos y una capacidad marcada (huecos grises al final). `push` llena el siguiente hueco gris.
2. Cuando no quedan huecos libres, `push` hace que el estante **se mude entero** a uno más grande: se copian los elementos y se libera el viejo.
3. Si había un pase de visita apuntando a un elemento del estante viejo, apuntaría a un hueco vacío. Por eso el Escribano lo impide **antes**: aparecen las cintas de tiempo y la ficha E0502 (R11.1). Es la explicación física de la regla del capítulo 6.
4. `String` reutiliza la **cinta de teletipo** del capítulo 7: `len()` cuenta casillas (bytes); `chars().count()` cuenta letras (la `ñ` de `"año"` son 2 casillas y 1 letra).
5. `HashMap` es el **guardarropa con resguardos**: `entry("Gato").or_insert(0)` busca el resguardo «Gato»; si no existe, cuelga una percha con un 0; después `+= 1` suma en esa percha. Al guardar un `String` como valor, se entrega también su llave (`insert` lo mueve).
6. Orden: se muestran **dos ejecuciones lado a lado** del mismo programa que recorre el `HashMap`; las perchas salen en órdenes distintos. Rótulo: «Un `HashMap` no promete orden. Si lo necesitas, pásalo a un `Vec` y ordénalo».

**Jefe J11: «El inventario del hotel»**

- **Web:** completar con huecos una función que suma el botín por ladrón con `entry().or_insert()` y predecir el resultado.
- **Escritorio:** escribir `total_por_ladron(golpes: &[(&str, u32)]) -> HashMap<String, u32>`. Pruebas en [§5.11](#511-capítulo-11-colecciones).
- **Recompensa:** resguardo dorado del guardarropa, pestillo 10 e insignia «Resguardo en mano»; se desbloquea la etapa 14 (ranking) en el taller.

---

### 3.16 Capítulo 12: Correos y Telégrafos. Manejo de errores

- **Rust Book:** 9 (`panic!`, `Result`, cuándo usar cada uno). **Etapas:** `etapa06_entrada_segura` y `etapa13_archivos` (operador `?`, `map_err`).
- **Prerrequisitos:** capítulos 9 y 11.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Distinguir errores recuperables (`Result`) de irrecuperables (`panic!`). | Clasifica 6 situaciones. |
| 2 | Manejar un `Result` con `match`. | Predice R12.3. |
| 3 | Decidir cuándo `unwrap`/`expect` son aceptables (prototipos, pruebas, invariantes) y cuándo no (entrada de quien usa el programa). | Opción múltiple con justificación. |
| 4 | Propagar errores con `?` y arreglar los dos errores típicos de `?`. | R12.1 y R12.7. |
| 5 | Convertir errores con `ok_or` y `map_err`; escribir `main` que devuelve `Result`. | R12.5. |
| 6 | Diseñar un *enum* de errores propio. | Jefe J12. |
| 7 | Leer mensajes de error de la biblioteca estándar (en inglés) y del sistema operativo (localizados). | R12.6 |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C12.1 | `panic!` y errores irrecuperables |
| C12.2 | `Result<T, E>`: `Ok` y `Err`; `match` |
| C12.3 | `unwrap` y `expect` |
| C12.4 | El operador `?` |
| C12.5 | `?` solo funciona en funciones que devuelven `Result` u `Option` |
| C12.6 | Convertir errores: `ok_or`, `map_err`, `From` (idea) |
| C12.7 | `fn main() -> Result<(), E>` |
| C12.8 | Errores propios con un *enum* |
| C12.9 | Mensajes de error de `std` (inglés) y del sistema (idioma del sistema) |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `unwrap` siempre está bien. | R12.2 |
| `?` captura el error (como `try/catch`). | Lámina del tubo neumático: lo **devuelve** a quien llamó |
| `?` se puede usar en cualquier función. | R12.1 |
| Un `Err` detiene el programa. | R12.3: el programa sigue y lo maneja |
| El mensaje de `expect` es para la persona usuaria final. | R12.2, segunda parte: es para quien programa |
| Un `Result` se puede usar como su valor. | R12.4 |

**Errores del compilador y de ejecución**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0277 | `` the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`) `` + `help: consider adding return type` | `?` en `main` sin `Result`. |
| E0308 | `` expected `u32`, found `Result<u32, ParseIntError>` `` + `` help: consider using `Result::expect` to unwrap... `` | Usar el `Result` como valor. |
| E0277 | `` `?` couldn't convert the error to `String` `` + `` note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait `` | `?` con tipos de error distintos. |
| Pánico | ``called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }`` | `"12a4".parse::<u32>().unwrap()`. |
| Pánico | `El código debe tener solo dígitos: ParseIntError { kind: InvalidDigit }` | Lo mismo con `expect("El código debe tener solo dígitos")`. |
| (texto de `Err`) | `invalid digit found in string`, `cannot parse integer from empty string`, `number too large to fit in target type` | Mensajes de `ParseIntError` al mostrarlo con `{}`. |
| (texto de `Err`) | `El sistema no puede encontrar el archivo especificado. (os error 2)` | Error del sistema en un Windows en español (verificado): el idioma depende del sistema operativo. |

**Explicación visual: «Telegramas de Correos y Telégrafos»** (dirección creativa §6.3.8)

1. Un `Result` es un **telegrama**: `Ok(valor)` o `Err(motivo)`. Además del color, la forma: el telegrama de error lleva una franja y el icono de alerta.
2. `match` lee el telegrama y decide qué hacer en cada caso.
3. `unwrap` es **abrirlo a lo bruto**: si es un `Ok`, sale el valor; si es un `Err`, el programa entra en pánico y llega la inspectora con la linterna a la línea, con el mensaje real del pánico.
4. `?` es **devolver el telegrama de error al remitente**: los `Ok` se abren y la función sigue; un `Err` sale por el **tubo neumático** hacia la bandeja de quien llamó (se ve la bandeja de arriba de la pila recibiéndolo) y la función termina ahí: las líneas que faltaban se atenúan.
5. En una función que devuelve `()`, el tubo neumático está dibujado con contorno punteado y no lleva a ningún sitio: el Escribano señala la firma de la función (E0277).
6. R12.7: el traductor de telegramas (`From`) no sabe convertir un `ParseIntError` en `String`; la lámina lleva el sello **Simplificado**.

**Jefe J12: «El interrogatorio»**

- **Web:** clasificar entradas del jugador (`" 409"`, `"4a9"`, `"449"`, `"40"`, `"ñ12"`) según el error que producen y completar el `match` que muestra un mensaje claro para cada uno.
- **Escritorio:** escribir `leer_combinacion(texto: &str, longitud: usize) -> Result<Vec<u8>, ErrorCombinacion>` con errores `Longitud`, `NoEsDigito(char)` y `Repetido(u8)`. Es la función real de la etapa 06 del juego. Pruebas en [§5.12](#512-capítulo-12-manejo-de-errores).
- **Recompensa:** sello de Correos, pestillo 11 e insignia «Telegrama devuelto»; se desbloquea la etapa 13 en el taller.

---

### 3.17 Capítulo 13: Barrio de los Gremios. Genéricos y *traits*

- **Rust Book:** 10.1 (tipos genéricos), 10.2 (*traits*) y avance de 18.2 (objetos *trait*). **Etapa:** `etapa10_traits` (la mochila de herramientas).
- **Prerrequisitos:** capítulos 8, 9 y 12.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Escribir funciones genéricas con restricciones (`T: PartialOrd`) y arreglar E0369 siguiendo el `help:`. | R13.1. |
| 2 | Definir un `struct` genérico sabiendo que `T` es **un** tipo concreto en cada uso. | R13.5. |
| 3 | Definir un *trait*, implementarlo y usar métodos por defecto; arreglar E0046. | R13.2, R13.3. |
| 4 | Usar `impl Trait` en parámetros y su equivalente genérico; leer E0277 de restricción no cumplida. | R13.6. |
| 5 | Implementar `Display` y derivar `Debug`, `Clone`, `Copy`, `PartialEq`. | R13.4. |
| 6 | Guardar tipos distintos en `Vec<Box<dyn Trait>>` (reconocer). | R13.3. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C13.1 | Funciones genéricas `<T>` |
| C13.2 | `struct`/`enum` genéricos (ya usados: `Option<T>`, `Vec<T>`) |
| C13.3 | Restricciones (`T: PartialOrd`) y `where` |
| C13.4 | Definir un *trait* e implementarlo (`impl Trait for Tipo`) |
| C13.5 | Métodos por defecto |
| C13.6 | `impl Trait` en parámetros |
| C13.7 | *Traits* de la biblioteca estándar: `Display`, `Debug`, `Clone`, `Copy`, `PartialEq`; `#[derive]` |
| C13.8 | Objetos *trait*: `Box<dyn Trait>` (Rust Book 18.2, avance) |
| C13.9 | Monomorfización: los genéricos no cuestan nada al ejecutar |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Un genérico acepta «cualquier cosa» y decide al ejecutar. | Lámina del molde (monomorfización) |
| Un *trait* es una clase de la que se hereda. | Plan del Jefe: el carné de oficio |
| Hay que implementar también los métodos por defecto. | R13.3 |
| Con `T` se puede comparar o sumar sin más. | R13.1 |
| `#[derive]` sirve para cualquier *trait*. | Opción múltiple del banco completo (verificado: `#[derive(Display)]` da `` cannot find derive macro `Display` in this scope `` con la nota `` `Display` is a trait, not a derive macro ``) |
| `T` puede ser dos tipos distintos en el mismo `struct`. | R13.5 |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0369 | `` binary operation `>` cannot be applied to type `&T` `` + `` help: consider restricting type parameter `T` with trait `PartialOrd` `` | Comparar `T` sin restricción. |
| E0046 | `` not all trait items implemented, missing: `precio` `` | Falta un método obligatorio. |
| E0277 | `` the trait bound `{integer}: Herramienta` is not satisfied `` + `` help: the trait `Herramienta` is implemented for `Linterna` `` | Pasar un tipo que no cumple el *trait*. |
| E0308 | `expected integer, found floating-point number` | `Par { izquierda: 4, derecha: 2.5 }`. |
| E0277 | `` `Ladron` doesn't implement `std::fmt::Display` `` | Vuelve del capítulo 8: ahora se sabe arreglar implementando `Display`. |

**Explicación visual: «Insignias del Barrio de los Gremios»**

1. Un *trait* es una **insignia de gremio** con una lista de habilidades (métodos).
2. `impl Herramienta for Ganzua` se anima como el **examen del gremio**: cada habilidad de la lista se marca al demostrarla (implementarla). Si falta una, el Escribano no entrega la insignia: su casilla queda vacía y aparece la ficha E0046.
3. Los métodos por defecto aparecen ya marcados, con el rótulo «viene con la insignia»; se pueden volver a demostrar a la manera propia (sobrescribir), como el silenciador en R13.3.
4. Un genérico con límite es una **oferta de trabajo «solo con la insignia X»**: `fn mayor<T: PartialOrd>` admite a cualquiera que sepa comparar. Sin el límite, el comparador `>` de dentro no puede trabajar (E0369).
5. Monomorfización: al compilar, **el cerrajero talla una copia del molde por cada tipo** usado (una para `i32`, otra para `char`). Rótulo: «Al ejecutar no hay que adivinar nada».
6. `Box<dyn Herramienta>`: **contratar por insignia sin saber quién vendrá**; al llegar, se consulta la tabla del gremio (sello **Simplificado**).

**Jefe J13: «El gremio de herramientas»**

- **Web:** completar `impl Herramienta for RayosX` y predecir qué imprime la mochila al usar cada tecla.
- **Escritorio:** definir el *trait* `Herramienta` con `tecla`, `usar` y `precio` (por defecto 50) e implementarlo para estetoscopio, silenciador y rayos X. Pruebas en [§5.13](#513-capítulo-13-genéricos-y-traits).
- **Recompensa:** el escudo del gremio (trofeo), pestillo 12 e insignia «Insignia de gremio»; se desbloquea la etapa 10 en el taller.

---

### 3.18 Capítulo 14: La Torre del Reloj. *Lifetimes*

- **Rust Book:** 10.3 Validar referencias con *lifetimes*. **Etapa:** ninguna de las 14 actuales trata *lifetimes*; se propone una etapa nueva para el taller en el futuro (no se toca `examples/` en este plan).
- **Prerrequisitos:** capítulos 6, 7 y 13.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Explicar que un *lifetime* **describe** cuánto tiempo es válida una referencia; no alarga la vida de nada. | Opción múltiple con justificación. |
| 2 | Diagnosticar E0597 dibujando (o eligiendo) las cintas de tiempo. | R14.2. |
| 3 | Anotar `'a` cuando la salida depende de varias entradas (E0106). | R14.1. |
| 4 | Predecir si una llamada a una función anotada compila según los ámbitos. | R14.3 y R14.4. |
| 5 | Aplicar las tres reglas de elisión para saber si hace falta anotar. | 3 de 4 firmas. |
| 6 | Añadir el parámetro de *lifetime* a un `struct` que guarda una referencia. | R14.5. |
| 7 | Decidir cuándo devolver un `String` propio en vez de una referencia (E0515). | R14.6. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C14.1 | Qué es un *lifetime* (relación entre referencias, solo en compilación) |
| C14.2 | E0597: el dueño muere antes que el préstamo |
| C14.3 | Anotación `'a` en funciones |
| C14.4 | Las tres reglas de elisión |
| C14.5 | `struct` con referencias: `struct Chivatazo<'a>` |
| C14.6 | `'static` (los literales) y por qué no es la solución universal |
| C14.7 | Devolver datos propios frente a prestados |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `'a` hace que el valor viva más. | R14.4: la anotación no salva a `rumor` |
| `'a` es una duración que eliges. | Lámina: el hilo de latón ata cintas; la salida vive como la entrada más corta |
| Hay que anotar todas las referencias. | R14.7 (elisión) |
| `'static` lo arregla todo. | Panel de E0106: el `help:` lo desaconseja |
| Los *lifetimes* existen al ejecutar. | Plan del Jefe |
| El `help:` del compilador siempre acierta. | R14.8: su primera sugerencia no basta |

**Errores del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0106 | `missing lifetime specifier` + ``this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b` `` + `help: consider introducing a named lifetime parameter` | `fn mas_largo(a: &str, b: &str) -> &str`. |
| E0106 | `missing lifetime specifier` (en un campo) | `struct Chivatazo { texto: &str }`. |
| E0597 | `` `nota` does not live long enough `` + `` `nota` dropped here while still borrowed `` + `borrow later used here` | Referencia que sobrevive a su dueño. |
| E0515 | `` cannot return reference to local variable `falsa` `` + `returns a reference to data owned by the current function` | Devolver `&` a una variable local. |
| (sin código) | `lifetime may not live long enough` + ``method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1` `` | Método que devuelve una referencia que no es de `self` (tercera regla de elisión). |

**Explicación visual: «Las cintas de la Torre del Reloj»** (dirección creativa §6.3.5)

1. Junto al margen del código se dibuja una **cinta de tiempo** por llave (desde su `let` hasta su `}`) y una por pase (desde que se crea hasta su último uso).
2. **Regla visual única:** la cinta de un pase tiene que caber **dentro** de la cinta de la llave de su valor.
3. E0597: la cinta del pase sobresale por abajo; el trozo que sobresale se rellena con trama y una etiqueta: «aquí `nota` ya no existe». Las anotaciones reales de `rustc` se anclan en sus líneas.
4. `mas_largo<'a>`: un **hilo de latón** ata las cintas de las dos entradas con la de la salida; la salida no puede vivir más que la entrada más corta atada (la parte común). En R14.4, la cinta del resultado se usa fuera de esa parte común: sobresale y aparece E0597 sobre `rumor`. La anotación no alarga nada: solo ata.
5. Elisión: tres **sellos** que el Escribano aplica solo (1: cada entrada recibe su propia cinta; 2: si hay una sola entrada, la salida se ata a ella; 3: si hay `&self`, la salida se ata a `self`). Si tras los tres sellos alguna salida queda sin hilo, pide la anotación (E0106). En R14.8, el tercer sello ata la salida a `self`, pero el código a veces devuelve `saludo`: el hilo está mal atado.

**Jefe J14: «El archivista»**

- **Web:** para 6 firmas, decidir si compilan tal cual (elisión) o qué anotación necesitan; después, predecir si un programa con ámbitos anidados compila.
- **Escritorio:** escribir `buscar<'a>(palabra: &str, contenido: &'a str) -> Vec<&'a str>`, el corazón del proyecto final. Pruebas en [§5.14](#514-capítulo-14-lifetimes).
- **Recompensa:** engranaje de la torre (trofeo), pestillo 13 e insignia «Hilo de latón». La insignia de maestría «Ni una referencia colgando» se gana al pulir todas las llaves `C14.*`.

---

### 3.19 Capítulo 15: La Maqueta. Pruebas automáticas

- **Rust Book:** 11 (escribir pruebas, controlar su ejecución, organización). **Etapa:** `etapa11_pruebas`.
- **Prerrequisitos:** capítulo 12 (y recomendable el 13).

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Escribir pruebas con `#[test]`, `assert!`, `assert_eq!`, `assert_ne!` y mensajes propios. | Jefe J15. |
| 2 | Leer una prueba fallida (`left`/`right`) y localizar el error. | R15.1, R15.4. |
| 3 | Probar pánicos con `#[should_panic(expected = "...")]` sabiendo que `expected` es un **fragmento**. | R15.3. |
| 4 | Escribir pruebas que devuelven `Result` y usan `?`. | Banco. |
| 5 | Organizar pruebas en `#[cfg(test)] mod tests` con `use super::*;` y arreglar E0425. | R15.5. |
| 6 | Derivar `PartialEq` y `Debug` para comparar tipos propios. | R15.2. |
| 7 | Aplicar el ciclo rojo, verde, refactorizar; distinguir pruebas unitarias de pruebas de integración (`tests/`). | Proyecto final. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
| C15.1 | `#[test]` y `cargo test` |
| C15.2 | `assert!`, `assert_eq!`, `assert_ne!`; mensajes propios |
| C15.3 | Leer la salida de una prueba fallida |
| C15.4 | `#[should_panic(expected = "...")]` |
| C15.5 | Pruebas que devuelven `Result` |
| C15.6 | `#[cfg(test)]`, `mod tests` y `use super::*;` |
| C15.7 | Pruebas unitarias frente a pruebas de integración (`tests/`) |
| C15.8 | Ciclo rojo, verde, refactorizar (TDD) |
| C15.9 | `#[derive(PartialEq, Debug)]` para poder comparar |

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| Las pruebas se ejecutan en orden. | Animación: se encienden en paralelo y en orden variable (verificado: la salida lista las pruebas en orden distinto al del archivo) |
| Si las pruebas pasan, no hay errores. | Jefe J15 (mutantes) |
| `left` es siempre «lo que obtuve» y `right` «lo esperado». | R15.1: son solo etiquetas de los dos argumentos |
| `expected` tiene que coincidir con el mensaje entero. | R15.3 |
| Las pruebas son cosa de expertos. | Tono del plan del Jefe: «un ayudante que revisa la cerradura» |

**Errores del compilador y de las pruebas**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| E0425 | `` cannot find function `bonus` in this scope `` + `help: consider importing this function` + `use crate::bonus;` | Olvidar `use super::*;`. |
| E0369 | `` binary operation `==` cannot be applied to type `Pista` `` + ``help: consider annotating `Pista` with `#[derive(PartialEq)]` `` | `assert_eq!` sin `PartialEq`. |
| E0277 | `` `Pista` doesn't implement `Debug` `` | `assert_eq!` sin `Debug`. |
| (prueba) | ``assertion `left == right` failed`` / `left: 0` / `right: 10` | Prueba fallida. |
| (prueba) | `note: panic did not contain expected string` / `panic message: "..."` / `expected substring: "..."` | `should_panic` con un texto que no está en el mensaje. |

**Explicación visual: «Ensayos en La Maqueta»**

1. Una **maqueta a escala** del Banco Central; cada `#[test]` es un **ensayo** con su nombre en un letrero, en español.
2. Al pulsar «Pasar las pruebas», los ensayos se ejecutan **a la vez y terminan en orden variable** (verificado: la salida de las pruebas no sigue el orden del archivo). Verde con icono de check: sale bien. Rojo con icono de cruz: falla.
3. Al pulsar un ensayo rojo, la inspectora Montero (que en la Maqueta enseña las pruebas: «Yo no me fío: compruebo») despliega su parte: dos columnas, `left` y `right`, con la diferencia resaltada carácter a carácter, y la línea de la prueba señalada.
4. `should_panic`: el ensayo solo se pone verde si **el programa entra en pánico** (llega la inspectora) y el mensaje contiene el fragmento esperado; se muestra el fragmento buscado dentro del mensaje real (subrayado) o su ausencia.

**Jefe J15: «Las chapuzas del Palanca» (pruebas de mutación)**

- **Idea:** la función `repartir` es correcta. La persona escribe pruebas. Después, el Palanca cuela en la Maqueta **tres chapuzas** (versiones con un fallo sutil). Gana si sus pruebas **descubren** las tres (fallan con cada chapuza) y pasan con la versión buena.
- **Web:** elegir, de una lista de 6 aserciones, las que descubren cada chapuza.
- **Escritorio:** escribir las pruebas reales. Versión buena y chapuzas verificadas en [§5.15](#515-capítulo-15-pruebas-automáticas).
- **Recompensa:** placa de «Cerrajero certificado» (decorativa), pestillo 14 e insignia «Ensayo general». Narrativa: el Palanca descubre las pruebas (su arco de redención, dirección creativa §2.6).

---

### 3.20 Capítulo 16: La Conservera del Muelle. *Closures* e iteradores

- **Rust Book:** 13 (*closures*, iteradores, rendimiento). **Etapa:** `etapa12_iteradores` (el cuaderno del ladrón).
- **Prerrequisitos:** capítulos 11, 14 y 15.

**Objetivos medibles**

| # | Objetivo | Evidencia |
|---|----------|-----------|
| 1 | Escribir *closures* con parámetros que usan variables de su entorno. | Predice R16.9. |
| 2 | Reconocer cuándo una *closure* modifica lo que captura (necesita `mut`) y arreglar E0596. | R16.4. |
| 3 | Elegir `iter()`, `iter_mut()` o `into_iter()` y predecir cuándo un `for` consume el vector. | R16.7. |
| 4 | Encadenar adaptadores (`map`, `filter`, `enumerate`, `zip`, `rev`) y consumidores (`sum`, `count`, `collect`, `any`, `all`), y predecir el resultado. | R16.2, R16.6. |
| 5 | Explicar la **pereza**: nada ocurre sin consumidor; cada elemento recorre toda la cadena antes que el siguiente. | R16.1, R16.5. |
| 6 | Indicar el tipo de destino de `collect`. | R16.3. |
| 7 | Ordenar con `sort_by` y *closures*; reescribir bucles `for` como cadenas de iteradores. | Jefe J16. |

**Conceptos en orden**

| ID | Concepto |
|----|----------|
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

**Concepciones erróneas**

| Concepción errónea | Reto |
|--------------------|------|
| `map` se ejecuta en cuanto se escribe. | R16.1 |
| Cada paso procesa toda la colección antes del siguiente. | R16.5 |
| `iter()` da los valores, no referencias. | R16.2 (el `*b` del `filter`) |
| Tras `for g in golpes`, `golpes` sigue disponible. | R16.7 |
| `collect` adivina siempre el tipo. | R16.3 |
| Una *closure* no puede usar variables de fuera. | R16.9 |

**Errores y avisos del compilador**

| Código | Mensaje real | Situación |
|--------|--------------|-----------|
| (aviso) | `` unused `Map` that must be used `` + `note: iterators are lazy and do nothing unless consumed` | `map` sin consumidor. |
| E0283 | `type annotations needed` + `` note: the type must implement `FromIterator<u32>` `` + `` help: consider giving `digitos` an explicit type `` | `collect()` sin tipo. |
| E0596 | `` cannot borrow `disparar` as mutable, as it is not declared as mutable `` + `` calling `disparar` requires mutable binding due to mutable borrow of `alarmas` `` | *Closure* que modifica sin `mut`. |
| E0382 | `` borrow of moved value: `golpes` `` + ``moved due to this implicit call to `.into_iter()` `` + `help: consider iterating over a slice of the `Vec<String>`'s content to avoid moving into the `for` loop` | Usar el vector tras recorrerlo por valor. |

**Explicación visual: «La cinta transportadora de la Conservera»** (dirección creativa §6.3.9)

1. La colección es una **fila de latas**. `iter()` pone en la cinta **pases de visita** (las latas no salen del estante); `iter_mut()`, **pases de obra**; `into_iter()` **entrega las llaves** (el vector original queda con el sello Movido).
2. `map` es una **estación** que transforma cada lata (cambia su etiqueta: `120` pasa a `12`); `filter`, una **operaria** que deja pasar o retira latas; `sum`, `count`, `collect` y `for` son **quien recoge al final**.
3. **Pereza:** si no hay nadie que recoja al final, la cinta **no se mueve**. Se ve la cinta quieta y la nota al margen real: «iterators are lazy and do nothing unless consumed».
4. **Lata a lata:** cuando alguien recoge, la lata 1 recorre **todas** las estaciones antes de que entre la lata 2. Un contador junto al código muestra el orden de los `println!` (R16.5: `map 1`, `filter 10`, `map 2`...).
5. `collect` sin tipo: quien recoge llega con un carro con el cartel en blanco; el Escribano pregunta «¿En qué lo guardo, si me permite?» (E0283). Con `: Vec<u32>`, el carro se convierte en un estante.
6. Una *closure* es una **navaja con bolsillo**: lleva pases o llaves de su entorno según lo que haga (R16.9). Si lleva un pase de obra, la navaja tiene que ser `mut` (R16.4).

**Jefe J16: «La cinta»**

- **Web:** reescribir 3 bucles `for` como cadenas de iteradores eligiendo piezas (parsons de cadenas) y predecir el resultado.
- **Escritorio:** escribir `abiertas`, `botin_total` y `ranking` sin bucles `for` (el validador comprueba que no aparece la palabra `for` dentro de esas funciones). Pruebas en [§5.16](#516-capítulo-16-closures-e-iteradores).
- **Recompensa:** pestillo 15 e insignia «La cinta arranca»; se desbloquea la etapa 12 en el taller. El **Banco Central** (proyecto final) se abre con los 15 pestillos (canon c.4).

---

## 4. Catálogo de tipos de reto

### 4.1 Resumen

| ID | Tipo | Nivel típico | Web | Escritorio | Validación web | Validación escritorio |
|----|------|--------------|-----|------------|----------------|----------------------|
| T01 | Opción múltiple | N1 | Sí | Sí | Clave precalculada | Igual |
| T02 | Predecir la salida | N1-N2 | Sí | Sí | Comparación de texto con la salida verificada en CI | Igual, o ejecutar de verdad |
| T03 | ¿Compila? | N2 | Sí | Sí | Clave (sí/no + motivo + línea) | Igual, y opción «compruébalo tú» |
| T04 | Rellenar el hueco | N2 | Sí | Sí | Lista de respuestas aceptadas, cada una compilada en CI | Compilar el programa con el hueco relleno |
| T05 | Ordenar líneas (*parsons*) | N2-N3 | Sí | Sí | Órdenes aceptados (todos compilados en CI) | Compilar el orden elegido |
| T06 | Arreglar el error | N3 | Sí (zonas editables o elegir arreglo) | Sí | Arreglos aceptados verificados en CI | Compilar y pasar pruebas |
| T07 | Elegir el tipo | N2 | Sí | Sí | Conjunto de tipos válidos por casilla | Igual |
| T08 | Encontrar el *bug* | N3 | Sí | Sí | Línea(s) correcta(s) + arreglo | Igual + pruebas |
| T09 | Completar el `match` | N2-N3 | Sí | Sí | Patrones aceptados por brazo | Compilar |
| T10 | Traza (tabla de valores o de propiedad) | N2 | Sí | Sí | Por casilla | Igual |
| T11 | Leer la ficha del Escribano | N2 | Sí | Sí | Clave por pregunta | Igual |
| T12 | Señalar en el código | N1-N2 | Sí | Sí | Conjunto de líneas o fragmentos correctos | Igual |
| T13 | Escribir código real | N3-J | «Con red», paradas 0 a 4 [canon K81] | Sí | Fichas del *lexer* contra programas aceptados que compiló la CI | Compilar + pruebas ocultas |
| T14 | Encargo del taller | N3 | **No** | Sí | — | Compilar/ejecutar las etapas de `examples/` |

**Por qué la web no compila nada:** el servidor no ejecuta ni compila código del jugador (decisión de seguridad ya aprobada). Todas las respuestas de T01 a T12, y los programas aceptados de «escribir con red», se calculan **antes** de publicar, con `rustc`, en el proceso de verificación del banco de retos ([§9](#9-verificación-técnica-y-mantenimiento-del-banco-de-retos)). Para quien juega en la web y quiere experimentar, el panel ofrece «Abrir en el Playground oficial de Rust», que compila en la infraestructura del proyecto Rust, no en la nuestra (ver [§8.4](#84-recursos-externos-dentro-del-juego)).

### 4.2 Pistas y ayudas comunes a todos los tipos

| Herramienta | Nivel | Qué da | Coste (Oficial; sale del botín de la rueda) | Efecto en el dominio ([§6](#6-sistema-de-dominio-y-repetición-espaciada)) |
|-------------|-------|--------|----------------|--------------------------------------------------------------------------|
| **Estetoscopio** | Pista 1, conceptual | Qué concepto está en juego y una pregunta guía («¿Qué le pasa a un `String` cuando lo asignas a otra variable?»). Enlace a la página del plan del Jefe correspondiente. | El Tuerto se queda la cuarta parte | Un acierto con esta pista cuenta, pero no sube de caja. |
| **Rayos X** | Pista 2, el mecanismo | Resalta las líneas decisivas y abre la lámina del capítulo con el código del reto, parada justo antes de la línea conflictiva. **Nunca elimina opciones** [canon K31]. | La mitad | El acierto baja una caja (mínimo 1). |
| **Chuleta** | Pista 3, caso parecido | Un ejemplo resuelto y comentado **parecido, no igual** (efecto de ejemplo resuelto); en los retos de escribir código, pseudocódigo en español. Nunca da la solución de este reto [canon K32]. | Tres cuartas partes | El acierto baja una caja (mínimo 1). |
| **Silenciador** | Aparte: consumible del mercado | Se pone **antes** de probar: si esa combinación falla, no se enciende piloto. La rueda vuelve igual con otra variante. Cuesta 30 monedas del monedero, como mucho 3 en el bolsillo; no se ofrece en Aprendiz [canon K30]. | El botín de la rueda baja igual que en cualquier fallo | Ninguno: si falla, es un fallo normal. Solo protege la prima de la caja y la bolsa. |

En Aprendiz el estetoscopio es gratis y los rayos X y la chuleta dejan el 75 % y el 50 % del botín de la rueda; en Maestro, el 60 %, el 35 % y el 15 % (canon d.5). La interfaz lo dice en monedas y en fracción: «El Tuerto se queda 10 de las 40 monedas de esta rueda (la cuarta parte)» [canon K33].

Reglas:

- Las pistas se piden **en orden** (no se puede saltar a la chuleta).
- **Ninguna pista da la solución ni elimina opciones** [canon K31, K32]. Quien quiere ver la solución usa «No lo sé todavía»: abre la explicación completa sin encender piloto y deja el 60 % del botín de la rueda. (Este documento proponía un «remate» plegado al pie de la chuleta; el canon lo suprime.)
- **Nunca se bloquean por falta de dinero**: el coste sale del botín de esa rueda, nunca del monedero, así que nadie fía ni presta [canon K08]. «Aquí no se fía, colega» queda para el mercado de cosméticos del Tuerto.
- Tras 3 minutos sin responder, el estetoscopio es gratis una vez por rueda. El juego **ofrece** la primera pista (en Oficial, tras 2 fallos o 3 minutos) pero nunca la abre sin pedirla.
- Tras 2 fallos seguidos en la misma llave («No lo sé todavía» cuenta como uno de ellos [usuario rev. 1.4, K131]) llega, gratis, el **refuerzo de Reme** ([§6.6](#66-adaptación-cuando-alguien-falla-mucho-y-cuando-va-sobrado)).
- La explicación completa se muestra **siempre** al final, se use o no alguna pista.
- Cada pista está escrita a mano para cada reto (no hay pistas genéricas), salvo en retos generados por plantilla, donde la pista se genera con la misma plantilla.

### 4.3 Fichas de cada tipo de reto

#### T01 · Opción múltiple

- **Presentación:** una pregunta y 3 o 4 opciones. Puede incluir un fragmento de código. Teclas 1 a 4. Con 3 opciones, la pregunta del porqué es obligatoria (canon d.4). Selector opcional de seguridad, visible desde la parada 1: «Lo sé», «Creo que sí» o «Lo dudo» [canon K17].
- **Validación:** clave única. Variante «varias correctas» con casillas, que se puntúa solo si se marcan todas y ninguna más.
- **Pistas:** estetoscopio = concepto y pregunta guía; rayos X = resalta las líneas que deciden y abre la lámina ahí; chuleta = un caso parecido resuelto, cuya respuesta es otra opción. Ninguna elimina opciones [canon K31].
- **Feedback al acertar:** una frase que confirma el porqué (campo `al_acertar` del motor; no confundir con el refuerzo de Reme) («Sí: `u32` no admite negativos, y el saldo puede serlo»).
- **Feedback al fallar:** explicación + texto específico del distractor elegido.
- **Escritura de distractores:** cada distractor representa **una concepción errónea documentada** (las tablas de §3). Se prohíben opciones absurdas o «todas las anteriores».

#### T02 · Predecir la salida

- **Presentación:** programa completo (hasta el límite de líneas del capítulo) y un recuadro con aspecto de terminal donde escribir lo que imprime. En N1 se ofrecen 3 o 4 salidas candidatas; en N2 se escribe.
- **Validación:** comparación línea a línea con la salida real verificada en CI. Se ignoran espacios al final de línea y líneas vacías finales; el resto cuenta (mayúsculas, tildes, puntuación). Si el programa entra en pánico, la opción correcta es «Se detiene con un error al ejecutar» y, en N2, hay que elegir además el mensaje.
- **Pistas:** estetoscopio = qué mirar («fíjate en si el rango incluye el último número»); rayos X = la manivela se para en la línea decisiva; chuleta = un programa parecido con su salida comentada línea a línea.
- **Feedback al acertar:** «Rueda alineada» + botón para ver la ejecución paso a paso.
- **Feedback al fallar:** la salida real y la escrita, **una al lado de la otra**, con las diferencias resaltadas; después, ejecución paso a paso con la lámina del capítulo.

#### T03 · ¿Compila?

- **Presentación:** programa completo y dos botones: «Compila» y «No compila». Paso 2 según la respuesta:
  - Si «No compila»: elegir el motivo entre 3 o 4 explicaciones en lenguaje llano (cada una corresponde a un error real) y, en N3, señalar la línea donde el Escribano pondrá la marca `^^^`.
  - Si «Compila»: elegir qué imprime (o si entra en pánico).
- **Validación:** clave. Acierto solo si ambos pasos son correctos; si el primero es correcto y el segundo no, es un **«casi»**: no enciende piloto, deja el 60 % del botín de la rueda y para el dominio cuenta como fallo, porque lo que se evalúa es el porqué [canon K34].
- **Pistas:** estetoscopio = regla implicada («recuerda: o muchos lectores o un escritor»); rayos X = resalta las dos líneas en conflicto; chuleta = un ejemplo parecido que compila y otro que no, con su ficha.
- **Feedback:** siempre se muestra la **ficha del Escribano** con el mensaje real de `rustc` (o «compila sin errores», con la salida) con la lectura guiada del §1.4 y la lámina.
- **Nota:** este tipo es el corazón del juego. Entrena a «ser el compilador», que es la habilidad que más acelera aprender Rust.

#### T04 · Rellenar el hueco

- **Presentación:** programa con 1 a 3 huecos. En N1 los huecos se rellenan **arrastrando fichas** de una paleta (con 1 o 2 fichas trampa); en N2 se escriben.
- **Validación web:** se normalizan espacios (pero **no** se eliminan `;` ni símbolos) y se compara con la lista de respuestas aceptadas. Cada respuesta aceptada se compila en CI con el hueco relleno. Hay además una lista de **respuestas incorrectas conocidas** con feedback propio (por ejemplo, `n * 3;` en vez de `n * 3`). Si la respuesta no está en ninguna lista: «No tengo esa respuesta en mis planos. Estas son las que sí abren la caja. Si crees que la tuya también vale, pruébala en la versión de escritorio o en el Playground oficial». Es un **intento neutro**: sin piloto y sin perder botín; el reto vuelve más tarde en la misma caja y su siguiente acierto cuenta como acierto con chuleta, porque ya se vieron las respuestas [canon K41]. La respuesta nunca se envía sola: se guarda en el equipo y quien quiera la exporta para ampliar la lista.
- **Validación escritorio:** se compila de verdad con el hueco relleno (y se ejecuta si el reto pide una salida).
- **Pistas:** estetoscopio = qué tipo de cosa va en el hueco («va un tipo», «va una expresión sin `;`»); rayos X = la lámina enseña qué valor tiene que llegar al hueco; chuleta = un ejemplo parecido completo.
- **Feedback al fallar:** la respuesta aceptada canónica, el feedback específico si la respuesta era una incorrecta conocida y, si existe, el error real que daría.

#### T05 · Ordenar líneas (*parsons*)

- **Presentación:** líneas desordenadas para arrastrar a una columna. Incluye 1 o 2 **líneas trampa** (por ejemplo, `fn principal() {`, `println("Dos");` o un `1..15` donde hace falta `1..=15`). La sangría se coloca sola (en Rust no cambia el significado).
- **Validación:** el orden elegido se compara con el conjunto de **órdenes aceptados**: el CI genera todas las permutaciones válidas de las líneas independientes y compila cada una para confirmarlas.
- **Pistas:** estetoscopio = estrategia («empieza por la firma de `main`»); rayos X = fija la primera y la última línea; chuleta = otro programa con la misma estructura, ya ordenado.
- **Feedback:** las líneas en posición correcta se marcan con icono de check; las trampas usadas se explican una a una.
- **Variante de préstamos (capítulo 6):** al reordenar, las cintas de tiempo se actualizan en vivo; es un reto exploratorio.

#### T06 · Arreglar el error del compilador

- **Presentación:** programa que no compila y la ficha real del Escribano. En la web, el código es editable **solo en zonas marcadas** (para que la validación sea fiable). En N2 se puede elegir entre 3 o 4 arreglos propuestos.
- **Validación web:** el código editado se normaliza y se compara con los arreglos aceptados (cada uno compilado en CI) más reglas del reto (por ejemplo, «sin `.clone()`»). Mismo tratamiento que T04 para arreglos desconocidos.
- **Validación escritorio:** compilar de verdad; si compila, pasar las pruebas ocultas del reto (para que «compila» no sea suficiente si el arreglo cambia el comportamiento).
- **Pistas:** estetoscopio = traducción y lectura guiada de la ficha; rayos X = señala el `help:` o la línea a cambiar; chuleta = el arreglo de un error parecido en otro código.
- **Feedback al acertar:** muestra **otros arreglos válidos** y cuándo conviene cada uno (por ejemplo, para E0382: clonar, devolver la propiedad o prestar).
- **Insignia asociada:** «Con el favor del Escribano» (10 arreglos aplicando el `help:` sin pistas).

#### T07 · Elegir el tipo

- **Presentación:** una tabla de datos del juego («edad del Jefe», «saldo que puede ser negativo», «posición en el código», «inicial del apodo»...) y un desplegable de tipos por fila. En capítulos avanzados: elegir la firma (`&self`, `&mut self`, `self`; `T`, `&T`, `&mut T`; `String` o `&str`).
- **Validación:** conjunto de tipos válidos por fila, con uno marcado como «el más adecuado». Elegir uno válido pero no el más adecuado cuenta como acierto con una nota («`u64` vale, pero `u8` basta para una edad»).
- **Pistas:** estetoscopio = la pregunta clave («¿puede ser negativo? ¿cuánto puede crecer?»); rayos X = la lámina del molde con los rangos de los tipos candidatos; chuleta = una tabla parecida resuelta con otros datos. Ninguna descarta opciones [canon K31].
- **Feedback:** una frase por fila.

#### T08 · Encontrar el *bug*

- **Presentación:** programa que **compila** pero hace algo mal, con una descripción de lo esperado y, a menudo, la salida de una prueba fallida. Se hace clic en la línea culpable y después se elige (o escribe) el arreglo.
- **Validación:** línea correcta (conjunto) y arreglo (como T04/T06).
- **Pistas:** estetoscopio = qué caso falla; rayos X = traza del caso que falla, acotada a 3 líneas; chuleta = un error parecido resuelto.
- **Feedback:** traza paso a paso con el caso que falla, mostrando dónde diverge lo esperado de lo real.

#### T09 · Completar el `match`

- **Presentación:** un `match` con brazos incompletos (patrones o cuerpos en blanco) sobre un *enum* del juego. Paleta de patrones en N1.
- **Validación:** patrones aceptados por brazo (por ejemplo, `None` o `_` en el último brazo, con nota si se usa `_`). Se comprueba la exhaustividad: si falta una variante, el feedback muestra el E0004 real.
- **Pistas:** estetoscopio = recuerda la exhaustividad; rayos X = lista las variantes que faltan; chuleta = un `match` resuelto sobre otro *enum*.
- **Feedback:** lámina de las rampas clasificadoras con los patrones de la persona.

#### T10 · Traza

- **Presentación:** tabla con una fila por línea de código y una columna por variable (o por estado de propiedad: viva, movida, prestada, liberada). Se rellena casilla a casilla.
- **Validación:** por casilla; puntuación parcial. Para el dominio cuenta como acierto limpio si ≥ 90 % de las casillas son correctas.
- **Pistas:** estetoscopio = recordatorio de la regla; rayos X = marca la primera casilla incorrecta; chuleta = la traza resuelta de otro programa.
- **Feedback:** la lámina del capítulo avanza **en paralelo** a la tabla, línea a línea.

#### T11 · Leer la ficha del Escribano

- **Presentación:** un mensaje real de `rustc` (sin el código, o con el código) y 2 o 3 preguntas: «¿En qué línea está el problema?», «¿Qué significa la primera línea?», «¿Qué propone el `help:`?», «¿Qué anotación marca dónde se movió el valor?».
- **Validación:** clave por pregunta.
- **Pistas:** estetoscopio = recuerda la anatomía de una ficha; rayos X = resalta la parte de la ficha que responde; chuleta = una ficha parecida, anotada.
- **Objetivo:** que leer errores en inglés deje de dar miedo. Se usa sobre todo en los capítulos 0 a 6.

#### T12 · Señalar en el código

- **Presentación:** «Toca la línea donde se mueve el valor», «¿Dónde se libera la memoria de `b`?», «¿Dónde termina el préstamo de `vistazo`?».
- **Validación:** conjunto de líneas (o fragmentos) correctos.
- **Pistas:** estetoscopio = la regla; rayos X = reduce a un bloque; chuleta = un ejemplo parecido ya señalado.
- **Feedback:** la lámina salta exactamente a esa línea.

#### T13 · Escribir código real (escritorio; «con red» también en la web)

- **Escribir con red (paradas 0 a 4, web y escritorio)** [canon K81]: se teclea entero el cuerpo de `main` (hasta 8 líneas) a partir de un enunciado, sin fichas. El núcleo corta el código en fichas con el *lexer* y lo compara con un conjunto de programas aceptados que la CI compiló y ejecutó; si no está, es un intento neutro (como en T04) con el botón «Abrir en el Playground oficial». Las cajas del distrito `J00` a `J04` terminan con un paso así.

- **Presentación:** enunciado, firma de la función (o esqueleto) y lista **visible** de casos de ejemplo; las pruebas que validan son **ocultas** (más casos que los visibles). Se edita en el editor del juego o en el editor externo de la persona.
- **Validación:** el taller compila con el `rustc` del jugador directo a `wasm32-wasip1` y ejecuta cada prueba oculta en un *sandbox* con wasmtime, sin red; los límites son los de canon d.17, comprobados en S2 [canon K42]. Desde `J03` y solo con el taller preparado; `J00` a `J02` son siempre de montaje [canon K98]. Primero se muestran los errores de compilación con la ficha del Escribano; después, el panel del ensayo (§3.19) con nombres de prueba en español.
- **Pistas:** estetoscopio = concepto y enlace al plan del Jefe; rayos X = qué prueba falla y por qué, o el esqueleto con la estructura; chuleta = pseudocódigo en español.
- **Feedback al acertar:** «Cómo lo hizo el Jefe»: la solución de referencia al lado de la propia, con comentarios sobre alternativas.
- **Métrica extra:** número de compilaciones hasta el éxito (no penaliza: los errores de compilación y las pruebas que fallan no encienden pilotos; se usa para adaptar la dificultad y para el expediente).

#### T14 · Encargo del taller (solo escritorio)

- **Presentación:** encargos basados en los RETOS de cada etapa de `examples/` (ver [§8](#8-enlace-con-las-14-etapas-de-examples-y-recursos-externos)): «Cambia el apodo», «Rompe la cerradura a propósito y consigue el error E0384», «Añade el campo `botin`».
- **Validación:** según el encargo: compila y la salida contiene un texto; **no** compila y aparece un código de error concreto («sabotaje controlado»); pasan las pruebas de la etapa. Los encargos que no se pueden comprobar automáticamente se marcan a mano («Lo he hecho») y no cuentan para el dominio.
- **Pistas:** las del propio archivo (sección «PISTAS» de cada etapa).

---

## 5. Banco de retos de ejemplo por capítulo

**Cómo leer cada reto.** Cabecera: `ID · Tipo · «título» (nivel · conceptos)`. Después: enunciado, código, respuesta correcta, distractores con el motivo por el que alguien los elegiría, explicación que se muestra tras responder, y las tres pistas: 1) estetoscopio, 2) rayos X (qué ilumina la lámina) y 3) chuleta. **Pendiente [canon K32]:** la tercera pista de estos ejemplos es todavía el antiguo «remate», que daba casi la solución; al pasar cada reto al banco se reescribe como chuleta (un caso parecido, no igual, resuelto y compilado) y ninguna pista elimina opciones (K31). En los retos de «¿compila?», el **mensaje real** de rustc 1.100 que muestra la ficha del Escribano (se omiten las líneas finales `error: aborting due to...` y `For more information...`). En los pánicos, el número entre paréntesis tras `thread 'main'` es el identificador del hilo: cambia en cada ejecución.

Los comentarios HTML invisibles `<!-- rustc: ... -->` que hay antes de cada bloque son las **marcas de verificación**: el script de [§9](#9-verificación-técnica-y-mantenimiento-del-banco-de-retos) compila cada bloque y comprueba que el resultado coincide con lo que dice el documento.

### 5.0 Capítulo 0. Qué es programar

**Reparto en las cajas del prólogo** [usuario FP12 y FP13]. El prólogo tiene 4 cajas: la taquilla de la estación (caja 1, juego clásico sin Rust), dos huchas de 4 ruedas y `J00` (canon d.2, K103), y 17 retos: dos variantes por cada una de las 8 ranuras de las huchas, más R00.6, que se usa dentro de `J00` (K97). **R00.2 va en la segunda hucha**, después de la escena 0.5, porque pide leer la línea `help:` (C00.9). C00.2 es concepto secundario de C00.3 ([§2.1](#21-objetivos-de-aprendizaje-medibles)). **Pendiente (tarea de contenido, CO02):** C00.8 no tiene reto propio en el prólogo; hay que elegir entre un reto con `panic!` explícito, solo para leerlo, o dejar C00.8 en «clasificar situaciones». Este documento no escribe ese reto.

#### R00.1 · Predecir la salida · «Notas para humanos» (N1 · C00.5, C00.6)

**Enunciado.** El Jefe te enseña su primer plan escrito en Rust. ¿Qué aparece en la pantalla al ejecutarlo?

<!-- rustc: ok R00.1 -->
```rust
fn main() {
    println!("Abro la puerta.");
    // println!("Hago ruido.");
    println!("Cojo el botín.");
}
```

**Respuesta correcta:**

<!-- salida R00.1 -->
```text
Abro la puerta.
Cojo el botín.
```

| Distractor | Por qué tienta |
|------------|----------------|
| Las tres frases, incluida «Hago ruido.» | Cree que los comentarios también se ejecutan. |
| `// println!("Hago ruido.");` aparece tal cual en medio | Cree que el programa muestra su propio código. |
| Las frases con comillas: `"Abro la puerta."` | Cree que las comillas forman parte del texto. |

**Explicación.** Todo lo que va detrás de `//` es un **comentario**: una nota para las personas que el compilador ignora por completo. `println!` muestra el texto que hay **entre** las comillas, sin las comillas.

**Pistas.** 1) *Estetoscopio:* ¿qué hace el ordenador con lo que va detrás de `//`? 2) *Rayos X:* mira la línea 3; ¿empieza igual que las otras? 3) *Chuleta* (pendiente de reescribir como caso parecido, K32): la salida tiene dos líneas.

#### R00.2 · ¿Compila? · «Un símbolo lo cambia todo» (N2 · C00.5, C00.9)

**Enunciado.** ¿Compila este programa? Si no, ¿por qué?

<!-- rustc: E0423 R00.2 -->
```rust
fn main() {
    println("Hola, banda");
}
```

**Respuesta correcta:** no compila. Falta el `!`: `println!` es una *macro*, no una función normal.

**Ficha real del Escribano:**

<!-- error R00.2 -->
```text
error[E0423]: cannot find function `println` in this scope
 --> src/main.rs:2:5
  |
2 |     println("Hola, banda");
  |     ^^^^^^^ not found in this scope
  |
  = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
  |
2 |     println!("Hola, banda");
  |            +
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime `Hola, banda`. | El ordenador «entenderá lo que quiero decir». |
| No compila porque falta `;` al final. | Ve un problema real de otros programas, pero aquí el `;` está. |
| No compila porque el texto tiene una coma. | Desconfía de la puntuación dentro del texto. |

**Explicación.** El ordenador sigue las instrucciones **al pie de la letra**. Sin el `!`, Rust busca una función llamada `println` y no la encuentra. Fíjate en el `help:` de la ficha: propone exactamente el arreglo, y los `+` marcan lo que hay que añadir.

**Pistas.** 1) Compara esta línea con las de R00.1, letra a letra. 2) La diferencia está justo después de `println`. 3) Lee la línea `help:` de la ficha.

#### R00.3 · Leer la ficha del Escribano · «El punto y coma» (N2 · C00.7, C00.9)

**Enunciado.** Este programa no compila. Mira la ficha del Escribano y responde: a) ¿en qué línea y columna está el problema?, b) ¿qué propone el Escribano?

<!-- rustc: error R00.3 -->
```rust
fn main() {
    println!("Primera línea")
    println!("Segunda línea");
}
```

<!-- error R00.3 -->
```text
error: expected `;`, found `println`
 --> src/main.rs:2:30
  |
2 |     println!("Primera línea")
  |                              ^ help: add `;` here
3 |     println!("Segunda línea");
  |     ------- unexpected token
```

**Respuesta correcta:** a) línea 2, columna 30 (justo al final de la primera instrucción); b) añadir `;` ahí.

| Distractor | Por qué tienta |
|------------|----------------|
| El problema está en la línea 3, porque ahí señala `unexpected token`. | La línea 3 aparece marcada; pero es donde el Escribano **se dio cuenta**, no donde falta el `;`. |
| Hay que quitar la tilde de «línea». | Desconfía de los caracteres especiales en el texto. |

**Explicación.** El `;` separa instrucciones. Sin él, Rust lee la línea 2 y sigue leyendo la 3 como si fueran una sola cosa; al encontrar `println` donde esperaba un `;`, se detiene. Este error no tiene código E0xxx porque es de **sintaxis** (de escritura), el primer filtro del Escribano.

**Pistas.** 1) Busca en la ficha la flecha `-->`. 2) El `^` marca el sitio exacto. 3) La respuesta está en la palabra `help:`.

#### R00.4 · ¿Compila? · «La puerta de entrada» (N2 · C00.4)

**Enunciado.** Un compañero renombró la función para que «sonara mejor en español». ¿Compila?

<!-- rustc: E0601 R00.4 -->
```rust
fn principal() {
    println!("Empieza el golpe");
}
```

**Respuesta correcta:** no compila. Todo programa Rust necesita una función llamada exactamente `main`: es la puerta por la que entra el ordenador.

<!-- error R00.4 -->
```text
error[E0601]: `main` function not found in crate `golpe`
 --> src/main.rs:3:2
  |
3 | }
  |  ^ consider adding a `main` function to `src/main.rs`
```

(`golpe` es el nombre del proyecto. En tu ordenador saldrá el nombre de tu proyecto.)

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime «Empieza el golpe». | Supone que la primera función es la que se ejecuta. |
| Compila pero no imprime nada. | Intuye que algo falla, pero cree que es un problema al ejecutar y no al compilar. |

**Explicación.** El nombre `main` no es decorativo: es la regla con la que el compilador sabe dónde empieza el programa. Los nombres de **tus** funciones pueden estar en español, pero `main` no.

**Pistas.** 1) ¿Cómo sabe el ordenador por dónde empezar? 2) Compara la primera línea con la de R00.1. 3) El nombre `main` es obligatorio.

#### R00.5 · Ordenar líneas · «Uno, dos, tres» (N2 · C00.1, C00.4, C00.5)

**Enunciado.** Ordena las líneas para que el programa imprima `Uno`, `Dos` y `Tres`, en ese orden. Sobran dos líneas.

Líneas disponibles (desordenadas): `}` · `println!("Tres");` · `fn principal() {` · `println!("Uno");` · `fn main() {` · `println("Dos");` · `println!("Dos");`

**Respuesta correcta:**

<!-- rustc: ok R00.5 -->
```rust
fn main() {
    println!("Uno");
    println!("Dos");
    println!("Tres");
}
```

<!-- salida R00.5 -->
```text
Uno
Dos
Tres
```

| Línea trampa | Por qué tienta |
|--------------|----------------|
| `fn principal() {` | Parece una traducción válida de `main` (ver R00.4). |
| `println("Dos");` | Solo le falta un carácter: hay que leer con atención (ver R00.2). |

**Explicación.** Las instrucciones se ejecutan de arriba abajo, en el orden en que están escritas. Todo va dentro de las llaves de `main`.

**Pistas.** 1) ¿Con qué empieza siempre un programa? 2) La primera línea es `fn main() {` y la última `}`. 3) Las dos trampas se parecen a líneas buenas: busca la que no tiene `!` y la que no se llama `main`.

#### R00.6 · Predecir la salida · Jefe J00 (web) «La prueba de la banda» (J · C00.1 a C00.6)

**Enunciado.** El Jefe te da tu ficha de ingreso. Escribe exactamente lo que sale en la pantalla.

<!-- rustc: ok R00.6 -->
```rust
fn main() {
    // Cartel de entrada a la banda
    println!("*** REVIENTACAJAS ***");
    println!("Apodo: El Gato");
    // println!("Edad: secreta");
    println!("Especialidad: cajas fuertes");
}
```

<!-- salida R00.6 -->
```text
*** REVIENTACAJAS ***
Apodo: El Gato
Especialidad: cajas fuertes
```

**Distractores habituales:** incluir «Cartel de entrada a la banda» o «Edad: secreta» (comentarios), o añadir comillas. **Versión escritorio:** escribir este programa desde cero; el validador compara la salida carácter a carácter y muestra las diferencias.

**Pistas.** 1) Recuerda qué hace el ordenador con `//`. 2) Cuenta cuántas líneas tienen `println!` sin `//` delante. 3) Son tres líneas.

---

### 5.1 Capítulo 1. Variables y mutabilidad

#### R01.1 · Predecir la salida · «La fotocopia» (N1 · C01.3, C01.4)

**Enunciado.** ¿Qué imprime?

<!-- rustc: ok R01.1 -->
```rust
fn main() {
    let mut botin = 10;
    let copia = botin;
    botin = botin + 5;
    println!("{botin} {copia}");
}
```

<!-- salida R01.1 -->
```text
15 10
```

| Distractor | Por qué tienta |
|------------|----------------|
| `15 15` | Lee `copia = botin` como una ecuación que se mantiene siempre. |
| `10 10` | Cree que `botin = botin + 5` es imposible (en matemáticas lo sería). |
| `10 15` | Confunde el orden de las variables en el `println!`. |

**Explicación.** `let copia = botin;` copia **el valor que tiene `botin` en ese momento** (10). Después, `botin` cambia a 15, pero `copia` no se entera: son cajas distintas. En programación, `=` significa «guarda esto aquí», no «son iguales para siempre».

**Pistas.** 1) ¿Qué guarda `copia` en la línea 3: la caja `botin` o su contenido? 2) Haz una tabla con el valor de cada variable tras cada línea. 3) `copia` vale 10 y no vuelve a cambiar.

#### R01.2 · ¿Compila? · «El casillero lacrado» (N2 · C01.4)

<!-- rustc: E0384 R01.2 -->
```rust
fn main() {
    let intentos = 3;
    intentos = intentos - 1;
    println!("Quedan {intentos} intentos");
}
```

**Respuesta correcta:** no compila. `intentos` es inmutable (no tiene `mut`).

<!-- error R01.2 -->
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

| Distractor (motivo elegido) | Por qué tienta |
|-----------------------------|----------------|
| «Compila e imprime `Quedan 2 intentos`.» | En casi todos los lenguajes las variables se pueden cambiar. |
| «No compila: no se puede usar `intentos` a los dos lados del `=`.» | La línea parece circular, pero es válida con `mut`. |
| «No compila: falta el tipo `u32`.» | Rust lo deduce solo (será `i32`). |

**Explicación.** En Rust las variables **no cambian salvo que lo pidas** con `mut`. Así, si algo cambia, lo ves escrito. El `help:` propone exactamente el arreglo: `let mut intentos = 3;`.

**Pistas.** 1) ¿Qué palabra hace falta en Rust para que una variable pueda cambiar? 2) Mira la línea 2. 3) Lee el `help:` y sus `+++`.

#### R01.3 · Predecir la salida · «Cajas delante de cajas» (N2 · C01.6, C01.7)

<!-- rustc: ok R01.3 -->
```rust
fn main() {
    let codigo = 5;
    let codigo = codigo * 2;
    {
        let codigo = codigo + 1;
        println!("Dentro: {codigo}");
    }
    println!("Fuera: {codigo}");
}
```

<!-- salida R01.3 -->
```text
Dentro: 11
Fuera: 10
```

| Distractor | Por qué tienta |
|------------|----------------|
| `Dentro: 11` / `Fuera: 11` | Cree que el `let` de dentro del bloque cambia la variable de fuera (*shadowing* = mutación). |
| `Dentro: 6` / `Fuera: 5` | Cree que el segundo `let codigo` no afecta (que el primero «manda»). |
| No compila: `codigo` está repetida. | En muchos lenguajes no se puede declarar dos veces el mismo nombre. |

**Explicación.** Cada `let` crea una caja **nueva** que tapa a la anterior con el mismo nombre (*shadowing*). La del bloque `{}` desaparece al cerrar la llave y vuelve a verse la de fuera, que vale 10.

**Pistas.** 1) ¿Cuántas cajas llamadas `codigo` hay en total? 2) ¿Qué pasa con las variables creadas dentro de `{ }` al cerrar la llave? 3) Fuera del bloque, `codigo` es la de la línea 3.

#### R01.4 · ¿Compila? · «`mut` no cambia la forma de la caja» (N2 · C01.4, C01.6)

<!-- rustc: E0308 R01.4 -->
```rust
fn main() {
    let mut espacios = "   ";
    espacios = espacios.len();
}
```

**Respuesta correcta:** no compila. Con `mut` puedes cambiar el **valor**, pero no el **tipo**: `espacios` es texto (`&str`) y `len()` da un número (`usize`).

<!-- error R01.4 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:3:16
  |
2 |     let mut espacios = "   ";
  |                        ----- expected due to this value
3 |     espacios = espacios.len();
  |                ^^^^^^^^^^^^^^ expected `&str`, found `usize`
```

**Arreglo válido** (con *shadowing*: una caja nueva puede ser de otro tipo):

<!-- rustc: ok R01.4b -->
```rust
fn main() {
    let espacios = "   ";
    let espacios = espacios.len();
    println!("{espacios}");
}
```

<!-- salida R01.4b -->
```text
3
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila: con `mut` se puede cambiar todo. | Generaliza `mut` a «cualquier cambio». |
| No compila porque falta `mut`. | Reconoce el patrón de R01.2 sin mirar bien: aquí el `mut` sí está. |

**Explicación.** Este es el ejemplo del Rust Book. Es la gran diferencia entre `mut` y *shadowing*: `mut` reutiliza la misma caja (misma forma); `let` otra vez crea una caja nueva, que puede tener otra forma.

**Pistas.** 1) ¿Qué tipo tiene `"   "`? ¿Y `espacios.len()`? 2) Fíjate en `expected ... found` de la ficha. 3) Usa `let` en la línea 3 en vez de reasignar.

#### R01.5 · Rellenar el hueco · «La constante del Jefe» (N2 · C01.8)

**Enunciado.** Completa la constante. Paleta: `: u32` · `mut` · `= u32` · `let`.

<!-- rustc: skip -->
```rust
const ALARMAS_MAXIMAS ____ = 2;

fn main() {
    println!("Alarmas permitidas: {ALARMAS_MAXIMAS}");
}
```

**Respuesta correcta:** `: u32` (también se acepta cualquier tipo entero, por ejemplo `: i32` o `: u8`, con la nota de que `u32` es lo que usa el juego).

<!-- rustc: ok R01.5 -->
```rust
const ALARMAS_MAXIMAS: u32 = 2;

fn main() {
    println!("Alarmas permitidas: {ALARMAS_MAXIMAS}");
}
```

**Si se deja sin tipo**, el Escribano responde:

<!-- rustc: error R01.5b -->
```rust
const ALARMAS_MAXIMAS = 2;

fn main() {
    println!("Alarmas permitidas: {ALARMAS_MAXIMAS}");
}
```

<!-- error R01.5b -->
```text
error: missing type for `const` item
 --> src/main.rs:1:22
  |
1 | const ALARMAS_MAXIMAS = 2;
  |                      ^ help: provide a type for the constant: `: i32`
```

| Ficha trampa | Por qué tienta |
|--------------|----------------|
| `mut` | Mezcla las ideas de variable y constante. Una constante nunca puede ser `mut`. |
| `= u32` | Confunde la anotación de tipo con la asignación. |

**Explicación.** Las constantes **siempre** llevan tipo escrito y se nombran EN_MAYÚSCULAS. A diferencia de `let`, existen fuera de las funciones y su valor se conoce al compilar. (Las constantes del juego viven en `src/ajustes.rs`.)

**Pistas.** 1) ¿Qué le falta a una constante que a `let` no le hace falta? 2) La anotación de tipo empieza por `:`. 3) `: u32`.

#### R01.6 · Traza · «El cuaderno de cuentas» (N2 · C01.3 a C01.6)

**Enunciado.** Rellena la tabla con el valor de `dinero` y `precio` **después** de cada línea. Escribe «—» si la variable aún no existe.

<!-- rustc: ok R01.6 -->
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

**Respuesta correcta:**

| Tras la línea | `dinero` | `precio` |
|---------------|----------|----------|
| 2 | 60 | — |
| 3 | 60 | 40 |
| 4 | 20 | 40 |
| 5 | 60 (caja nueva) | 40 |
| 6 | 60 | 45 (caja nueva) |

<!-- salida R01.6 -->
```text
60 45
```

**Errores típicos en la tabla:** poner 120 en la línea 5 (calcular sobre 40 en vez de sobre 20) o escribir 40 tras la línea 6 (no ver que el sombreado crea una caja nueva con `precio + 5`).

**Explicación.** La lámina de los casilleros avanza a la vez que la tabla: en la línea 5 aparece un casillero `dinero` nuevo delante del antiguo.

**Pistas.** 1) Cada línea hace una sola cosa: crea una caja o cambia el contenido de una. 2) En la línea 4, `dinero - precio` es `60 - 40`. 3) La línea 5 multiplica el valor de la línea 4.

#### R01.7 · ¿Compila? · «La caja sin nada dentro» (N2 · C01.9)

<!-- rustc: E0381 R01.7 -->
```rust
fn main() {
    let botin: u32;
    println!("Llevo {botin} monedas");
}
```

**Respuesta correcta:** no compila. `botin` se declara pero nunca recibe un valor.

<!-- error R01.7 -->
```text
error[E0381]: used binding `botin` isn't initialized
 --> src/main.rs:3:22
  |
2 |     let botin: u32;
  |         ----- binding declared here but left uninitialized
3 |     println!("Llevo {botin} monedas");
  |                      ^^^^^ `botin` used here but it isn't initialized
  |
help: consider assigning a value
  |
2 |     let botin: u32 = 42;
  |                    ++++
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime `Llevo 0 monedas`. | En otros lenguajes los números empiezan valiendo 0. |
| Compila e imprime un número al azar. | Ha oído que en algunos lenguajes la memoria «trae basura». Rust lo impide. |

**Explicación.** Rust nunca deja leer una caja vacía. El `42` del `help:` es solo un ejemplo: pon el valor que tenga sentido.

**Pistas.** 1) ¿Qué hay dentro de `botin` en la línea 3? 2) Mira dónde dice `left uninitialized`. 3) Dale un valor en la línea 2.

#### J01 · Jefe (montaje, web y escritorio) · «La hucha del quiosco»: arreglar en oleadas (J · C01.*)

**Enunciado.** Este programa tiene **tres** errores, pero el Escribano solo te enseñará dos a la vez. Arréglalo hasta que imprima `150 1 Noche tranquila`.

<!-- rustc: E0425,E0308 J01 -->
```rust
fn main() {
    let botin = 100;
    let alarmas = 0;
    botin = botin + 50;
    let alarmas = alarmas + 1;
    let mensaje = "Noche tranquila";
    mensaje = alarmas;
    println!("{botin} {alarmas} {mensage}");
}
```

**Primera oleada** (verificada): E0425 (`mensage` mal escrito, con `help: a local variable with a similar name exists`) y E0308 (`` expected `&str`, found integer `` en `mensaje = alarmas;`). La línea 7 sobra.

**Segunda oleada**, tras arreglar las dos anteriores:

<!-- rustc: E0384 J01b -->
```rust
fn main() {
    let botin = 100;
    let alarmas = 0;
    botin = botin + 50;
    let alarmas = alarmas + 1;
    let mensaje = "Noche tranquila";
    println!("{botin} {alarmas} {mensaje}");
}
```

<!-- error J01b -->
```text
error[E0384]: cannot assign twice to immutable variable `botin`
```

**Solución:**

<!-- rustc: ok J01c -->
```rust
fn main() {
    let mut botin = 100;
    let alarmas = 0;
    botin = botin + 50;
    let alarmas = alarmas + 1;
    let mensaje = "Noche tranquila";
    println!("{botin} {alarmas} {mensaje}");
}
```

<!-- salida J01c -->
```text
150 1 Noche tranquila
```

**Lo que enseña:** el Escribano revisa por **fases** (primero nombres y tipos; luego reglas como la inmutabilidad). Arreglar el primer error y recompilar es la estrategia correcta. Nota pedagógica: `let alarmas = alarmas + 1;` **no** es un error (es *shadowing*). Si alguien lo cambia por `let mut alarmas = 0;` y `alarmas += 1;`, el programa también funciona: el validador acepta ambas versiones y comenta la diferencia.

---

### 5.2 Capítulo 2. Tipos de datos

#### R02.1 · Predecir la salida · «El reparto» (N1 · C02.4)

<!-- rustc: ok R02.1 -->
```rust
fn main() {
    let botin = 7;
    let ladrones = 2;
    println!("{}", botin / ladrones);
    println!("{}", botin % ladrones);
    println!("{}", 7.0 / 2.0);
}
```

<!-- salida R02.1 -->
```text
3
1
3.5
```

| Distractor | Por qué tienta |
|------------|----------------|
| `3.5` / `1` / `3.5` | En la calculadora `7 / 2` da `3.5`. |
| `3` / `0.5` / `3.5` | Interpreta `%` como «porcentaje» o como la parte decimal. |
| `3` / `1` / `3` | Cree que la división siempre es entera. |

**Explicación.** Entre enteros, `/` descarta los decimales (cada ladrón se lleva 3) y `%` da **el resto** (sobra 1). Con números decimales (`7.0`), la división sí da `3.5`.

**Pistas.** 1) ¿Qué tipo tienen `7` y `2`? ¿Y `7.0`? 2) El `%` contesta a «¿cuánto sobra?». 3) La primera línea es `3`.

#### R02.2 · Elegir el tipo · «El tasador» (N2 · C02.1, C02.4 a C02.6)

**Enunciado.** Elige el tipo más adecuado para cada dato.

| Dato | Respuesta más adecuada | También válido | Nota del feedback |
|------|------------------------|----------------|-------------------|
| Edad del Jefe | `u8` | `u16`, `u32` | Nadie vive más de 255 años; no hay edades negativas. |
| Saldo de la banda (puede quedar en negativo) | `i64` | `i32` | Puede ser negativo: hace falta signo. |
| Posición de un dígito dentro del código | `usize` | — | Rust usa `usize` para posiciones y tamaños; es lo que pide `codigo[i]`. |
| Temperatura de la cámara frigorífica (−18,5 °C) | `f64` | `f32` | Tiene decimales y puede ser negativa. |
| ¿Alarma activada? | `bool` | — | Solo sí o no. |
| Inicial del apodo | `char` | — | Un solo carácter, con comillas simples. |

**Distractores típicos:** `u32` para el saldo (no admite negativos), `i32` para la posición (`codigo[i]` exige `usize`), `String` para la inicial.

**Pistas.** 1) Pregúntate: ¿puede ser negativo?, ¿tiene decimales?, ¿cuánto puede crecer? 2) Los rayos X abren la lámina del molde con los rangos de cada tipo. 3) La chuleta muestra una tabla parecida resuelta, con otros datos (ninguna pista tacha opciones, canon K31).

#### R02.3 · ¿Compila? · «Monedas y gramos» (N2 · C02.2, C02.4)

<!-- rustc: E0277 R02.3 -->
```rust
fn main() {
    let total = 10 + 2.5;
    println!("{total}");
}
```

**Respuesta correcta:** no compila. Rust no mezcla enteros y decimales sin que lo pidas.

<!-- error R02.3 -->
```text
error[E0277]: cannot add a float to an integer
 --> src/main.rs:2:20
  |
2 |     let total = 10 + 2.5;
  |                    ^ no implementation for `{integer} + {float}`
  |
  = help: the trait `Add<{float}>` is not implemented for `{integer}`
```

(El mensaje real sigue con una lista larga de tipos que sí se pueden sumar; el juego la pliega bajo «Ver más».)

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime `12.5`. | Es lo que haría una calculadora o JavaScript. |
| Compila e imprime `12`. | Cree que Rust convierte al tipo del primer número. |

**Explicación.** Arreglos: escribir `10.0 + 2.5` (dos decimales) o convertir de forma explícita. Rust prefiere que las conversiones se **vean**.

**Pistas.** 1) ¿Qué tipo tiene `10`? ¿Y `2.5`? 2) Mira `{integer} + {float}` en la ficha. 3) Escribe `10.0`.

#### R02.4 · ¿Compila? · «La cerradura de 8 casillas» (N2 · C02.1, C02.3)

<!-- rustc: error R02.4 -->
```rust
fn main() {
    let llave: u8 = 300;
    println!("{llave}");
}
```

**Respuesta correcta:** no compila: `300` no cabe en un `u8` (máximo 255).

<!-- error R02.4 -->
```text
error: literal out of range for `u8`
 --> src/main.rs:2:21
  |
2 |     let llave: u8 = 300;
  |                     ^^^
  |
  = note: the literal `300` does not fit into the type `u8` whose range is `0..=255`
  = note: `#[deny(overflowing_literals)]` on by default
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime `300`. | Cree que el tipo es solo una etiqueta. |
| Compila e imprime `44` (300 − 256). | Ha oído hablar del desbordamiento que «da la vuelta» (eso pasa con operaciones en `--release`, no con literales). |

**Explicación.** Un `u8` tiene 8 casillas: de 0 a 255. Si el valor está escrito tal cual en el código, el Escribano lo detecta antes de ejecutar. Arreglo: un tipo mayor, como `u16`.

**Pistas.** 1) ¿Cuál es el número más grande que cabe en `u8`? 2) Lee la segunda `note`. 3) Cambia `u8` por `u16`.

#### R02.5 · Predecir la salida · «El estuche y las taquillas» (N1 · C02.7, C02.8)

<!-- rustc: ok R02.5 -->
```rust
fn main() {
    let caja = ("Banco", 5, true);
    let codigo = [4, 0, 9, 2];
    println!("{} {} {}", caja.0, caja.1, codigo[1]);
}
```

<!-- salida R02.5 -->
```text
Banco 5 0
```

| Distractor | Por qué tienta |
|------------|----------------|
| `Banco 5 4` | Cuenta desde 1: cree que `codigo[1]` es el primero. |
| `5 true 0` | Cuenta los campos de la tupla desde 1. |

**Explicación.** Tuplas y arrays empiezan en la posición **0**. `caja.0` es `"Banco"`; `codigo[1]` es el **segundo** elemento, `0`.

**Pistas.** 1) ¿Por qué número empieza a contar Rust? 2) `codigo[0]` es `4`. 3) `codigo[1]` es el segundo.

<a id="r026--predecir-qué-pasa--la-taquilla-que-no-existe-n3--c028-c008"></a>

#### R02.6 · Predecir qué pasa · «El casillero que no existe» (N3 · C02.8, C00.8)

**Enunciado.** ¿Qué ocurre con cada programa: no compila, compila y entra en pánico al ejecutar, o funciona?

Programa A:

<!-- rustc: error R02.6a -->
```rust
fn main() {
    let codigo = [4, 0, 9];
    println!("{}", codigo[3]);
}
```

Programa B:

<!-- rustc: panic R02.6b -->
```rust
fn main() {
    let codigo = [4, 0, 9];
    let posicion = codigo.len();
    println!("{}", codigo[posicion]);
}
```

**Respuesta correcta:** A **no compila** (el Escribano ve el `3` escrito tal cual); B **compila y entra en pánico** al ejecutar (la posición se calcula).

<!-- error R02.6a -->
```text
error: this operation will panic at runtime
 --> src/main.rs:3:20
  |
3 |     println!("{}", codigo[3]);
  |                    ^^^^^^^^^ index out of bounds: the length is 3 but the index is 3
  |
  = note: `#[deny(unconditional_panic)]` on by default
```

<!-- panico R02.6b -->
```text
thread 'main' (9592) panicked at src/main.rs:4:20:
index out of bounds: the len is 3 but the index is 3
```

| Distractor | Por qué tienta |
|------------|----------------|
| Los dos imprimen `9`. | Cuenta posiciones desde 1. |
| Los dos no compilan. | Cree que el compilador lo ve todo. |
| Los dos compilan y fallan al ejecutar. | Cree que el compilador nunca mira los índices. |

**Explicación.** Rust comprueba **siempre** los índices: si puede, al compilar; si no, al ejecutar (y se detiene en vez de leer memoria ajena). Con 3 elementos, las posiciones válidas son 0, 1 y 2. Es el primer contacto con la diferencia entre error de compilación y error de ejecución.

**Pistas.** 1) ¿Cuáles son las posiciones válidas de un array de 3? 2) ¿Puede el Escribano saber el valor de `posicion` sin ejecutar? 3) A: error al compilar; B: pánico.

#### R02.7 · ¿Compila? · «Comillas simples, comillas dobles» (N2 · C02.6)

<!-- rustc: E0308 R02.7 -->
```rust
fn main() {
    let inicial: char = "G";
    println!("{inicial}");
}
```

**Respuesta correcta:** no compila: `"G"` es texto; un `char` va con comillas simples: `'G'`.

<!-- error R02.7 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:2:25
  |
2 |     let inicial: char = "G";
  |                  ----   ^^^ expected `char`, found `&str`
  |                  |
  |                  expected due to this
  |
help: if you meant to write a `char` literal, use single quotes
  |
2 -     let inicial: char = "G";
2 +     let inicial: char = 'G';
  |
```

**Distractor:** «Compila, porque `"G"` tiene una sola letra». Tienta porque visualmente es lo mismo. **Explicación:** un `char` es una ficha suelta; `"G"` es una tira de fichas que solo tiene una. Esta ficha muestra otra forma del `help:`: líneas con `-` (lo que se quita) y `+` (lo que se pone).

**Pistas.** 1) ¿Qué comillas usa un `char`? 2) Mira las líneas con `-` y `+`. 3) `'G'`.

#### R02.8 · Opción múltiple · «`as` no redondea» (N2 · C02.9)

**Enunciado.** ¿Qué imprime?

<!-- rustc: ok R02.8 -->
```rust
fn main() {
    let peso = 2.9;
    let entero = peso as u32;
    let negativo = -1;
    let sin_signo = negativo as u8;
    println!("{entero} {sin_signo}");
}
```

Opciones: a) `3 0` b) `2 255` c) `3 255` d) No compila.

**Respuesta correcta:** b)

<!-- salida R02.8 -->
```text
2 255
```

| Distractor | Por qué tienta |
|------------|----------------|
| a) `3 0` | Cree que `as` redondea y que los negativos «se quedan en 0». |
| c) `3 255` | Acierta la vuelta, pero cree que `as` redondea. |
| d) No compila | Espera que Rust prohíba conversiones peligrosas (las permite si las pides con `as`). |

**Explicación.** `as` **trunca** los decimales (2,9 pasa a 2) y, entre enteros, puede dar la vuelta (−1 en 8 casillas es 255). Es una conversión «a lo bruto»: úsala solo cuando sepas que el valor cabe.

**Pistas.** 1) ¿`as` redondea o corta? 2) Piensa en el cuentakilómetros de 8 casillas. 3) La primera cifra es `2`.

#### R02.9 · Predecir qué pasa · «El cuentakilómetros» (N3 · C02.3)

<!-- rustc: panic R02.9 -->
```rust
fn main() {
    let mut cerrojos: u8 = 250;
    cerrojos += 10;
    println!("{cerrojos}");
}
```

**Respuesta correcta (en modo normal, `cargo run`):** compila y **entra en pánico** al ejecutar.

<!-- panico R02.9 -->
```text
thread 'main' (11652) panicked at src/main.rs:3:5:
attempt to add with overflow
```

**Ampliación (verificada):** compilado en modo optimizado (`cargo run --release`, equivalente a `rustc -O`), el programa no se detiene e imprime `4`: el valor da la vuelta (250 + 10 − 256). El juego enseña las dos cosas con el cuentakilómetros y recomienda los métodos explícitos (`checked_add`, `saturating_add`) en el capítulo 12.

| Distractor | Por qué tienta |
|------------|----------------|
| No compila (como R02.4). | Aplica el caso del literal; aquí el valor sale de una operación. |
| Imprime `260`. | Olvida el límite de `u8`. |
| Imprime `255`. | Cree que se queda en el máximo (eso hace `saturating_add`, no `+`). |

**Pistas.** 1) ¿Cuánto es 250 + 10? ¿Cabe en un `u8`? 2) ¿El Escribano sabe, sin ejecutar, cuánto valdrá `cerrojos`? 3) Al ejecutar, llega la inspectora: el programa entra en pánico.

#### J02 · Jefe (montaje, web y escritorio) · «El tasador» (J · C02.*)

**Enunciado.** Arregla el programa para que imprima `666 256 T`. Hay errores en dos oleadas.

<!-- rustc: E0277,E0308 J02 -->
```rust
fn main() {
    let gramos_oro = 12;
    let precio_gramo = 55.5;
    let valor = gramos_oro * precio_gramo;
    let cerraduras: u8 = 256;
    let inicial: char = "T";
    println!("{valor} {cerraduras} {inicial}");
}
```

Primera oleada (verificada): `` E0277 cannot multiply `{integer}` by `{float}` `` y `` E0308 expected `char`, found `&str` ``. Al arreglarlas aparece la segunda: `literal out of range for u8`.

<!-- rustc: ok J02b -->
```rust
fn main() {
    let gramos_oro = 12.0;
    let precio_gramo = 55.5;
    let valor = gramos_oro * precio_gramo;
    let cerraduras: u16 = 256;
    let inicial: char = 'T';
    println!("{valor} {cerraduras} {inicial}");
}
```

<!-- salida J02b -->
```text
666 256 T
```

Se aceptan también `gramos_oro as f64 * precio_gramo` y otros enteros mayores que `u8`. Dato curioso que comenta el Jefe: `666.0` se imprime como `666`.

---

### 5.3 Capítulo 3. Funciones

#### R03.1 · ¿Compila? · «El punto y coma traicionero» (N2 · C03.3, C03.5)

<!-- rustc: E0308 R03.1 -->
```rust
fn doble_botin(botin: u32) -> u32 {
    botin * 2;
}

fn main() {
    println!("{}", doble_botin(50));
}
```

**Respuesta correcta:** no compila. El `;` convierte `botin * 2` en una sentencia; la función no devuelve nada (`()`), pero promete un `u32`.

<!-- error R03.1 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:1:31
  |
1 | fn doble_botin(botin: u32) -> u32 {
  |    -----------                ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     botin * 2;
  |              - help: remove this semicolon to return this value
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime `100`. | Todas las líneas «normales» llevan `;`. |
| No compila: falta `return`. | En otros lenguajes `return` es obligatorio. Aquí basta con quitar el `;`. |

**Explicación.** En Rust, la última expresión **sin `;`** es lo que devuelve la función. El `help:` señala justo el `;` que sobra.

**Pistas.** 1) ¿Qué diferencia hay entre `botin * 2` y `botin * 2;`? 2) Lee `found ()`. 3) Quita el `;` de la línea 2.

#### R03.2 · Predecir la salida · «El bloque que vale algo» (N1 · C03.4)

<!-- rustc: ok R03.2 -->
```rust
fn main() {
    let botin = {
        let monedas = 30;
        let billetes = 2 * 50;
        monedas + billetes
    };
    println!("Botín: {botin}");
}
```

<!-- salida R03.2 -->
```text
Botín: 130
```

| Distractor | Por qué tienta |
|------------|----------------|
| No compila: un bloque no puede ir después de `=`. | Cree que solo los valores sueltos se pueden asignar. |
| `Botín: 100` | Cree que el bloque vale lo de su última sentencia con `;`. |

**Explicación.** Un bloque `{ }` es una expresión: vale lo que vale su última línea sin `;`. Es la misma regla que el retorno de las funciones.

**Pistas.** 1) ¿Cuál es la última línea del bloque? 2) ¿Lleva `;`? 3) 30 + 100.

#### R03.3 · ¿Compila? · «Falta un socio» (N2 · C03.1, C03.2)

<!-- rustc: E0061 R03.3 -->
```rust
fn repartir(botin: u32, ladrones: u32) -> u32 {
    botin / ladrones
}

fn main() {
    let parte = repartir(900);
    println!("{parte}");
}
```

**Respuesta correcta:** no compila: `repartir` necesita dos argumentos.

<!-- error R03.3 -->
```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
 --> src/main.rs:6:17
  |
6 |     let parte = repartir(900);
  |                 ^^^^^^^^----- argument #2 of type `u32` is missing
  |
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn repartir(botin: u32, ladrones: u32) -> u32 {
  |    ^^^^^^^^             -------------
help: provide the argument
  |
6 |     let parte = repartir(900, /* u32 */);
  |                             +++++++++++
```

**Distractor:** «Compila y `ladrones` vale 0 (o 1)». Tienta porque en otros lenguajes existen valores por defecto. Rust no los tiene: hay que pasar todos los argumentos.

**Pistas.** 1) Cuenta los parámetros de la firma. 2) Cuenta los argumentos de la llamada. 3) `repartir(900, 3)`.

#### R03.4 · Rellenar el hueco · «El triple» (N2 · C03.3, C03.5)

**Enunciado.** Completa la función para que el programa imprima `42`.

<!-- rustc: skip -->
```rust
fn triple(n: u32) ____ {
    ____
}

fn main() {
    println!("{}", triple(14));
}
```

**Respuestas aceptadas:** hueco 1: `-> u32`. Hueco 2: `n * 3`, `3 * n`, `return n * 3;`, `return n * 3`.

<!-- rustc: ok R03.4 -->
```rust
fn triple(n: u32) -> u32 {
    n * 3
}

fn main() {
    println!("{}", triple(14));
}
```

<!-- salida R03.4 -->
```text
42
```

**Respuestas incorrectas conocidas (con feedback propio):** `n * 3;` (el `;` de R03.1), `: u32` en el hueco 1 (la flecha de retorno es `->`), `println!("{}", n * 3)` (imprimir no es devolver).

**Pistas.** 1) Hueco 1: ¿cómo se anuncia lo que devuelve una función? 2) Hueco 2: una expresión, sin `;`. 3) `-> u32` y `n * 3`.

#### R03.5 · Predecir la salida · «La función no toca tu cartera» (N2 · C03.7)

<!-- rustc: ok R03.5 -->
```rust
fn gastar(mut dinero: u32) {
    dinero -= 40;
    println!("Dentro: {dinero}");
}

fn main() {
    let dinero = 100;
    gastar(dinero);
    println!("Fuera: {dinero}");
}
```

<!-- salida R03.5 -->
```text
Dentro: 60
Fuera: 100
```

| Distractor | Por qué tienta |
|------------|----------------|
| `Dentro: 60` / `Fuera: 60` | Cree que la función cambia la variable de `main` porque se llaman igual. |
| No compila: `dinero` no es `mut` en `main`. | Ve el `mut` del parámetro y piensa que afecta a la variable de `main`. |

**Explicación.** Al llamar a `gastar(dinero)`, entra en el taller una **copia** del 100. El `mut` del parámetro permite cambiar esa copia, no el casillero de `main`. (Con `String` esto será distinto: capítulo 5. Y para cambiar la caja original hará falta `&mut`: capítulo 6.)

**Pistas.** 1) ¿Las dos variables `dinero` son el mismo casillero? 2) Mira la lámina del taller: ¿qué entra por la ventanilla? 3) Fuera sigue valiendo 100.

#### R03.6 · ¿Compila? · «Parámetro sin etiqueta» (N2 · C03.2)

<!-- rustc: error R03.6 -->
```rust
fn doble(x) -> u32 {
    x * 2
}

fn main() {
    println!("{}", doble(4));
}
```

**Respuesta correcta:** no compila: los parámetros **siempre** llevan tipo.

<!-- error R03.6 -->
```text
error: expected one of `:`, `@`, or `|`, found `)`
 --> src/main.rs:1:11
  |
1 | fn doble(x) -> u32 {
  |           ^ expected one of `:`, `@`, or `|`
  |
help: if this is a parameter name, give it a type
  |
1 | fn doble(x: TypeName) -> u32 {
  |           ++++++++++
```

**Distractor:** «Compila; Rust deduce el tipo de `x`». Tienta porque con `let` sí lo deduce. **Explicación:** en las firmas de funciones Rust exige los tipos: son el rótulo de la ventanilla del taller. `TypeName` en el `help:` es un marcador: hay que poner `u32`.

**Pistas.** 1) ¿Qué tienen los parámetros de `repartir` en R03.3 que este no tiene? 2) El `^` apunta justo después de `x`. 3) `x: u32`.

#### J03 · Jefe (escritorio) · «Las herramientas del cerrajero» (J · C03.*)

**Enunciado.** Escribe tres funciones. Las pruebas ocultas son estas (el jugador ve solo los ejemplos del enunciado: `parte_de_cada_uno(900, 3)` da `300`, etc.).

<!-- rustc: test-ok J03 -->
```rust
// Solución de referencia del jefe del capítulo 3
fn parte_de_cada_uno(botin: u32, ladrones: u32) -> u32 {
    botin / ladrones
}

fn lo_que_sobra(botin: u32, ladrones: u32) -> u32 {
    botin % ladrones
}

fn bonus(intentos_sobrantes: u32) -> u32 {
    intentos_sobrantes * 10
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn reparto_exacto() {
        assert_eq!(parte_de_cada_uno(900, 3), 300);
        assert_eq!(lo_que_sobra(900, 3), 0);
    }

    #[test]
    fn reparto_con_resto() {
        assert_eq!(parte_de_cada_uno(1000, 3), 333);
        assert_eq!(lo_que_sobra(1000, 3), 1);
    }

    #[test]
    fn bonus_por_intentos() {
        assert_eq!(bonus(0), 0);
        assert_eq!(bonus(4), 40);
    }
}
```

---

### 5.4 Capítulo 4. Control de flujo

#### R04.1 · Predecir la salida · «Tres intentos» (N1 · C04.6)

<!-- rustc: ok R04.1 -->
```rust
fn main() {
    for intento in 1..4 {
        println!("Intento {intento}");
    }
}
```

<!-- salida R04.1 -->
```text
Intento 1
Intento 2
Intento 3
```

| Distractor | Por qué tienta |
|------------|----------------|
| Del 1 al 4 | Lee `1..4` como «del 1 al 4». |
| Del 0 al 3 | Mezcla con la regla de «los índices empiezan en 0». |

**Explicación.** `a..b` va desde `a` hasta **antes** de `b`. Para incluir el 4: `1..=4`.

**Pistas.** 1) ¿El rango incluye el último número? 2) Mira la parada con contorno punteado en la lámina. 3) Tres líneas.

#### R04.2 · ¿Compila? · «El semáforo no entiende números» (N2 · C04.1)

<!-- rustc: E0308 R04.2 -->
```rust
fn main() {
    let alarmas: u32 = 1;
    if alarmas {
        println!("¡La policía viene!");
    }
}
```

**Respuesta correcta:** no compila: la condición de un `if` debe ser `bool`.

<!-- error R04.2 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if alarmas {
  |        ^^^^^^^ expected `bool`, found `u32`
```

**Distractor:** «Compila: cualquier número distinto de 0 cuenta como verdadero». Tienta a quien viene de C, JavaScript o Python. **Explicación:** Rust pide decir la condición completa: `if alarmas > 0`.

**Pistas.** 1) ¿Qué tipo debe tener una condición? 2) `expected bool`. 3) `if alarmas > 0`.

#### R04.3 · Predecir la salida · «La vía circular» (N2 · C04.4)

<!-- rustc: ok R04.3 -->
```rust
fn main() {
    let mut vueltas = 0;
    let codigo = loop {
        vueltas += 1;
        if vueltas == 4 {
            break vueltas * 7;
        }
    };
    println!("{codigo}");
}
```

<!-- salida R04.3 -->
```text
28
```

| Distractor | Por qué tienta |
|------------|----------------|
| `4` | Cree que `break` devuelve el contador. |
| `21` | Cree que el `if` se comprueba antes de sumar (3 × 7). |
| No compila: un `loop` no puede dar un valor. | No conoce `break valor`. |

**Explicación.** `break vueltas * 7` sale del bucle **y** entrega `4 * 7` como valor del `loop`, que se guarda en `codigo`.

**Pistas.** 1) ¿Cuánto vale `vueltas` cuando se cumple el `if`? 2) `break` puede llevar un valor. 3) 4 × 7.

#### R04.4 · ¿Compila? · «Dos caminos, dos tipos» (N2 · C04.3)

<!-- rustc: E0308 R04.4 -->
```rust
fn main() {
    let alarma = true;
    let mensaje = if alarma { "¡Corre!" } else { 0 };
    println!("{mensaje}");
}
```

**Respuesta correcta:** no compila: las dos ramas del `if` deben dar el mismo tipo.

<!-- error R04.4 -->
```text
error[E0308]: `if` and `else` have incompatible types
 --> src/main.rs:3:50
  |
3 |     let mensaje = if alarma { "¡Corre!" } else { 0 };
  |                               ---------          ^ expected `&str`, found integer
  |                               |
  |                               expected because of this
```

**Segunda parte (misma rueda):** ¿y si quitamos el `else`?

<!-- rustc: E0317 R04.4b -->
```rust
fn main() {
    let botin = 120;
    let rango = if botin > 100 { "Carterista" };
    println!("{rango}");
}
```

<!-- error R04.4b -->
```text
error[E0317]: `if` may be missing an `else` clause
 --> src/main.rs:3:17
  |
  = note: `if` expressions without `else` evaluate to `()`
  = help: consider adding an `else` block that evaluates to the expected type
```

**Distractor común:** «Compila: como `alarma` es `true`, nunca se usa el `else`». Tienta porque razona sobre el valor concreto. **Explicación:** el Escribano revisa **todos** los caminos posibles sin ejecutar: la variable debe tener un único tipo pase lo que pase.

**Pistas.** 1) ¿Qué tipo tendría `mensaje` en cada rama? 2) `expected &str, found integer`. 3) Pon texto en las dos ramas (y un `else` siempre que el `if` dé un valor).

#### R04.5 · Predecir la salida · «La ronda sin el piso 3» (N2 · C04.5, C04.8)

<!-- rustc: ok R04.5 -->
```rust
fn main() {
    let mut piso = 0;
    while piso < 5 {
        piso += 1;
        if piso == 3 {
            continue;
        }
        println!("Piso {piso} revisado");
    }
}
```

<!-- salida R04.5 -->
```text
Piso 1 revisado
Piso 2 revisado
Piso 4 revisado
Piso 5 revisado
```

| Distractor | Por qué tienta |
|------------|----------------|
| Pisos 1 y 2 solamente | Cree que `continue` sale del bucle (eso es `break`). |
| Pisos 0 a 4 | No ve que `piso += 1` ocurre antes del `println!`. |
| Se queda colgado para siempre | Cree que `continue` se salta también el `piso += 1`. |

**Explicación.** `continue` salta **el resto de esta vuelta** y vuelve a comprobar la condición. Como la suma está antes del `continue`, el bucle avanza.

**Pistas.** 1) ¿Qué diferencia hay entre `break` y `continue`? 2) ¿En qué orden van `piso += 1` y el `if`? 3) Falta solo el piso 3.

#### R04.6 · Ordenar líneas · «La cuenta atrás» (N2 · C04.6)

**Enunciado.** Ordena para que imprima `3...`, `2...`, `1...` y el mensaje final. Trampas: `for segundos in 3..1 {` y `for segundos in (1..3).rev() {`.

<!-- rustc: ok R04.6 -->
```rust
fn main() {
    for segundos in (1..=3).rev() {
        println!("{segundos}...");
    }
    println!("¡BUM! La puerta está abierta.");
}
```

<!-- salida R04.6 -->
```text
3...
2...
1...
¡BUM! La puerta está abierta.
```

| Línea trampa | Por qué tienta |
|--------------|----------------|
| `for segundos in 3..1 {` | Parece natural contar «de 3 a 1»; ese rango está vacío y no imprime nada. |
| `for segundos in (1..3).rev() {` | Solo da `2` y `1`: el 3 no está incluido. |

**Pistas.** 1) Para contar hacia atrás se da la vuelta a un rango normal. 2) ¿Debe incluir el 3? 3) `(1..=3).rev()`.

#### R04.7 · Predecir la salida · «Salir de dos bucles a la vez» (N3 · C04.9)

<!-- rustc: ok R04.7 -->
```rust
fn main() {
    let mut encontrado = (0, 0);
    'pasillos: for pasillo in 1..=3 {
        for caja in 1..=4 {
            if pasillo * caja == 6 {
                encontrado = (pasillo, caja);
                break 'pasillos;
            }
        }
    }
    println!("Pasillo {}, caja {}", encontrado.0, encontrado.1);
}
```

<!-- salida R04.7 -->
```text
Pasillo 2, caja 3
```

**Distractor:** `Pasillo 3, caja 2` (cree que `break` solo sale del bucle de dentro y el de fuera sigue, sobrescribiendo). **Explicación:** la etiqueta `'pasillos` indica de qué bucle salir; se detiene en el **primer** par que da 6.

**Pistas.** 1) ¿De qué bucle sale `break 'pasillos`? 2) Recorre pasillo 1 entero, luego pasillo 2. 3) 2 × 3.

#### J04 · Jefe · «La ronda del vigilante» (J · C04.*)

**Enunciado.** Para cada piso del 1 al 15: si es múltiplo de 3 y de 5, imprime `cámara y guardia`; si solo de 3, `cámara`; si solo de 5, `guardia`; si no, el número. (Es el clásico *FizzBuzz*.)

<!-- rustc: ok J04 -->
```rust
// Solución de referencia del jefe del capítulo 4: la ronda del vigilante
fn main() {
    for piso in 1..=15 {
        if piso % 3 == 0 && piso % 5 == 0 {
            println!("cámara y guardia");
        } else if piso % 3 == 0 {
            println!("cámara");
        } else if piso % 5 == 0 {
            println!("guardia");
        } else {
            println!("{piso}");
        }
    }
}
```

<!-- salida J04 -->
```text
1
2
cámara
4
guardia
cámara
7
8
cámara
guardia
11
cámara
13
14
cámara y guardia
```

**Fallo típico que el validador explica:** poner primero `piso % 3 == 0`; entonces el 15 imprime `cámara` porque gana la primera condición que se cumple.

---

### 5.5 Capítulo 5. Propiedad

#### R05.1 · ¿Compila? · «El plano que cambió de manos» (N2 · C05.3, C05.4)

<!-- rustc: E0382 R05.1 -->
```rust
fn main() {
    let plano = String::from("Banco Central, planta 2");
    let copia = plano;
    println!("{plano}");
}
```

**Respuesta correcta:** no compila. El `String` se **movió** de `plano` a `copia`.

<!-- error R05.1 -->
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
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila e imprime el plano. | Así funciona con números (R01.1) y en casi todos los lenguajes. |
| Compila e imprime una línea vacía. | Cree que el valor se movió y dejó un texto vacío. |
| No compila porque `copia` no se usa. | Ve el aviso real `unused variable: copia`, pero un aviso no impide compilar. |

**Explicación.** Un `String` guarda sus letras en la consigna. `let copia = plano;` no copia las letras: entrega la **llave** (la propiedad) a `copia`. Un valor solo tiene un dueño, así que `plano` ya no puede usarse. Lámina: la consigna del puerto, pasos 1 a 3.

**Pistas.** 1) ¿Cuántos dueños puede tener un valor? 2) Lee `value moved here`. 3) Usa `copia`, o `plano.clone()` si de verdad necesitas dos.

#### R05.2 · ¿Compila? · «Los números se fotocopian» (N2 · C05.6)

<!-- rustc: ok R05.2 -->
```rust
fn main() {
    let codigo = 4092;
    let copia = codigo;
    println!("{codigo} {copia}");
}
```

**Respuesta correcta:** compila e imprime:

<!-- salida R05.2 -->
```text
4092 4092
```

**Distractor:** «No compila: `codigo` se movió a `copia`». Tienta justo después de R05.1: **sobregeneraliza** la regla. **Explicación:** los enteros son tipos `Copy`: Rust los fotocopia al asignarlos porque copiarlos tal cual es seguro, no por su tamaño. Se mueven los tipos que no son `Copy`, como los que tienen datos en la consigna (`String`, `Vec`...) o un `struct` propio sin `#[derive(Clone, Copy)]` (R08.7). Estos dos retos se presentan seguidos a propósito (contraste).

**Pistas.** 1) ¿Un entero tiene datos en la consigna? 2) Busca «Copy» en la ficha de R05.1. 3) Compila.

#### R05.3 · ¿Compila? · «El escondite» (N2 · C05.5)

<!-- rustc: E0382 R05.3 -->
```rust
fn esconder(botin: String) {
    println!("Escondo: {botin}");
}

fn main() {
    let botin = String::from("diamante");
    esconder(botin);
    println!("Aún tengo: {botin}");
}
```

**Respuesta correcta:** no compila: pasar un `String` a una función que recibe `String` le **da** la propiedad.

<!-- error R05.3 -->
```text
error[E0382]: borrow of moved value: `botin`
 --> src/main.rs:8:27
  |
6 |     let botin = String::from("diamante");
  |         ----- move occurs because `botin` has type `String`, which does not implement the `Copy` trait
7 |     esconder(botin);
  |              ----- value moved here
8 |     println!("Aún tengo: {botin}");
  |                           ^^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `esconder` to borrow instead if owning the value isn't necessary
 --> src/main.rs:1:20
  |
1 | fn esconder(botin: String) {
  |    --------        ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
```

**Distractor:** «Compila; la función solo lo mira». Tienta porque en R03.5 la función recibía una copia. **Explicación:** con `String`, entrar en la función es **entregar la llave** a su bandeja; al retirarse la bandeja, el `String` se libera. El `note:` adelanta el capítulo 6: «prestar en vez de dar».

**Pistas.** 1) ¿Qué tipo tiene el parámetro? ¿Es `Copy`? 2) Lee el `note:`. 3) Por ahora: `esconder(botin.clone())`; en el capítulo 6 lo harás mejor.

#### R05.4 · Predecir la salida · «El mapa falso» (N1 · C05.7)

<!-- rustc: ok R05.4 -->
```rust
fn main() {
    let original = String::from("mapa");
    let mut copia = original.clone();
    copia.push_str(" falso");
    println!("{original} / {copia}");
}
```

<!-- salida R05.4 -->
```text
mapa / mapa falso
```

**Distractor:** `mapa falso / mapa falso` (cree que `clone` comparte los datos). **Explicación:** `clone()` encarga una **taquilla gemela**, con todo el contenido, en la consigna (lámina: taquilla nueva, llave nueva y el relojito «esto cuesta»). Cambiar la copia no toca el original. Cuesta tiempo y memoria; por eso Rust no lo hace sin que lo pidas.

**Pistas.** 1) ¿`clone` llena otra taquilla o comparte la misma? 2) ¿A quién se le añade `" falso"`? 3) El original no cambia.

#### R05.5 · Señalar en el código · «¿Cuándo se apaga la luz?» (N2 · C05.8)

**Enunciado.** Toca la línea donde se libera la memoria de `b` y la línea donde se libera la de `a`.

<!-- rustc: ok R05.5 -->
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

<!-- salida R05.5 -->
```text
lingote perla
lingote
```

**Respuesta correcta:** `b` se libera en la línea 6 (la `}` del bloque interior); `a`, en la línea 8 (la `}` de `main`).

| Distractor | Por qué tienta |
|------------|----------------|
| `b` en la línea 5 (su último uso) | Mezcla el fin de un **préstamo** (último uso, capítulo 6) con el fin de la **propiedad** (fin del ámbito). |
| Las dos al terminar el programa | Cree que la memoria se libera siempre al final. |

**Explicación.** Regla 3: cuando el dueño sale de su ámbito (su `}`), el valor se libera (*drop*). Si después se intenta usar `b` fuera del bloque, el error es E0425 con el `help:` `` the binding `b` is available in a different scope in the same function `` (verificado).

**Pistas.** 1) ¿Dónde termina el ámbito de `b`? 2) Busca las llaves de cierre. 3) Líneas 6 y 8.

#### R05.6 · Predecir la salida · «Devuélvemelo sellado» (N2 · C05.5, C05.9)

<!-- rustc: ok R05.6 -->
```rust
fn marcar(mut paquete: String) -> String {
    paquete.push_str(" [revisado]");
    paquete
}

fn main() {
    let paquete = String::from("caja 7");
    let paquete = marcar(paquete);
    println!("{paquete}");
}
```

<!-- salida R05.6 -->
```text
caja 7 [revisado]
```

**Distractor:** «No compila: `paquete` se movió a `marcar`». Tienta tras R05.3. **Explicación:** se mueve **y vuelve**: la función devuelve la propiedad y la guardamos en una variable nueva con el mismo nombre (*shadowing*, capítulo 1). Es la forma de trabajar sin préstamos; en el capítulo 6 verás la forma cómoda.

**Pistas.** 1) ¿Qué devuelve `marcar`? 2) ¿Dónde se guarda lo devuelto? 3) Compila.

#### J05 · Jefe · «El contrabando del muelle» (J · C05.*)

**Enunciado.** Arregla el programa **sin usar `.clone()`**.

<!-- rustc: E0382 J05 -->
```rust
// Jefe del capítulo 5 (versión rota que el jugador recibe)
fn revisar(carga: String) -> usize {
    carga.len()
}

fn sellar(mut carga: String) -> String {
    carga.push_str(" [sellado]");
    carga
}

fn main() {
    let carga = String::from("relojes");
    let peso = revisar(carga);
    let carga = sellar(carga);
    println!("{carga} pesa {peso}");
}
```

<!-- error J05 -->
```text
error[E0382]: use of moved value: `carga`
  --> src/main.rs:14:24
   |
12 |     let carga = String::from("relojes");
   |         ----- move occurs because `carga` has type `String`, which does not implement the `Copy` trait
13 |     let peso = revisar(carga);
   |                        ----- value moved here
14 |     let carga = sellar(carga);
   |                        ^^^^^ value used here after move
```

**Solución de referencia** (devolver la propiedad con una tupla):

<!-- rustc: ok J05b -->
```rust
// Jefe del capítulo 5: solución sin clone, devolviendo la propiedad
fn revisar(carga: String) -> (String, usize) {
    let peso = carga.len();
    (carga, peso)
}

fn sellar(mut carga: String) -> String {
    carga.push_str(" [sellado]");
    carga
}

fn main() {
    let carga = String::from("relojes");
    let (carga, peso) = revisar(carga);
    let carga = sellar(carga);
    println!("{carga} pesa {peso}");
}
```

<!-- salida J05b -->
```text
relojes [sellado] pesa 7
```

**Otras soluciones válidas que el validador acepta:** cambiar el orden (sellar primero y medir después dentro de `sellar`), o calcular `carga.len()` en `main` sin llamar a `revisar`. Al terminar, el Jefe adelanta el capítulo 6: «Con `fn revisar(carga: &String)` no habría hecho falta devolver nada».

---

### 5.6 Capítulo 6. Referencias y préstamos

#### R06.1 · ¿Compila? · «El pase de solo lectura» (N2 · C06.1, C06.2)

<!-- rustc: E0596 R06.1 -->
```rust
fn sellar(sobre: &String) {
    sobre.push_str(" [sellado]");
}

fn main() {
    let mut sobre = String::from("planos");
    sellar(&sobre);
    println!("{sobre}");
}
```

**Respuesta correcta:** no compila: con `&` solo se puede **mirar**; para modificar hace falta `&mut`.

<!-- error R06.1 -->
```text
error[E0596]: cannot borrow `*sobre` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     sobre.push_str(" [sellado]");
  |     ^^^^^ `sobre` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn sellar(sobre: &mut String) {
  |                   +++
```

**Arreglo completo** (hay que cambiar la firma **y** la llamada):

<!-- rustc: ok R06.1b -->
```rust
fn sellar(sobre: &mut String) {
    sobre.push_str(" [sellado]");
}

fn main() {
    let mut sobre = String::from("planos");
    sellar(&mut sobre);
    println!("{sobre}");
}
```

<!-- salida R06.1b -->
```text
planos [sellado]
```

| Distractor | Por qué tienta |
|------------|----------------|
| Compila: `sobre` es `mut` en `main`. | Cree que el `mut` de la variable se «contagia» al préstamo. |
| No compila: falta devolver el `String`. | Recuerda el capítulo 5 (devolver la propiedad), pero con préstamos no hace falta. |

**Explicación.** Un `&` es un **pase de visita**: deja mirar, no tocar. La ficha incluye además el aviso real `variable does not need to be mutable` sobre el `mut` de `main`: como el préstamo es de lectura, ese `mut` no sirve de nada. Tras aplicar el `help:` en la firma, también hay que cambiar la llamada a `sellar(&mut sobre)`.

**Pistas.** 1) ¿Qué permite un `&`? ¿Y un `&mut`? 2) Mira la firma de `sellar`. 3) `&mut String` en la firma y `&mut sobre` en la llamada.

#### R06.2 · ¿Compila? · «Dos lápices sobre el mismo plano» (N2 · C06.3)

<!-- rustc: E0499 R06.2 -->
```rust
fn main() {
    let mut plano = String::from("planta baja");
    let lapiz_a = &mut plano;
    let lapiz_b = &mut plano;
    lapiz_a.push_str(", patio norte");
    lapiz_b.push_str(", patio sur");
}
```

**Respuesta correcta:** no compila: dos préstamos de escritura vivos a la vez.

<!-- error R06.2 -->
```text
error[E0499]: cannot borrow `plano` as mutable more than once at a time
 --> src/main.rs:4:19
  |
3 |     let lapiz_a = &mut plano;
  |                   ---------- first mutable borrow occurs here
4 |     let lapiz_b = &mut plano;
  |                   ^^^^^^^^^^ second mutable borrow occurs here
5 |     lapiz_a.push_str(", patio norte");
  |     ------- first borrow later used here
```

**Distractor:** «Compila; las dos escrituras van seguidas, no a la vez». Tienta porque en el tiempo las operaciones son sucesivas; pero `lapiz_a` sigue vivo (se usa en la línea 5) cuando nace `lapiz_b`. **Explicación:** un solo pase de obra cada vez evita que dos partes del programa se pisen. Cintas de tiempo: dos cintas de pase de obra solapadas entre las líneas 4 y 5.

**Pistas.** 1) ¿Cuántos `&mut` puede haber vivos a la vez? 2) ¿Hasta qué línea vive `lapiz_a`? 3) Termina de usar `lapiz_a` antes de crear `lapiz_b`.

#### R06.3 · ¿Compila? · «Mirar y luego escribir» (N3 · C06.4)

<!-- rustc: ok R06.3 -->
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

**Respuesta correcta:** **compila** e imprime:

<!-- salida R06.3 -->
```text
Miro: sótano
sótano con túnel
```

**Distractor principal:** «No compila: hay un `&` y un `&mut` del mismo `String` en el mismo bloque». Tienta a quien aprendió la regla pero cree que un préstamo dura hasta el final del bloque. **Explicación:** un préstamo vive **hasta su último uso**. `vistazo` se usa por última vez en la línea 4; el préstamo de escritura empieza en la 5. Las cintas no se solapan. Este reto va **siempre** seguido de R06.4.

**Pistas.** 1) ¿Cuál es la última línea donde se usa `vistazo`? 2) ¿Empieza `lapiz` antes o después? 3) No se solapan: compila.

#### R06.4 · ¿Compila? · «Mirar mientras otro escribe» (N3 · C06.3, C06.4)

**Enunciado.** El mismo código que R06.3 con **una línea cambiada de sitio**. ¿Compila ahora?

<!-- rustc: E0502 R06.4 -->
```rust
fn main() {
    let mut plano = String::from("sótano");
    let vistazo = &plano;
    let lapiz = &mut plano;
    lapiz.push_str(" con túnel");
    println!("Miro: {vistazo}");
}
```

**Respuesta correcta:** no compila: `vistazo` sigue vivo (se usa en la línea 6) mientras `lapiz` escribe.

<!-- error R06.4 -->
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

**Explicación.** Si estuviera permitido, `vistazo` podría leer un texto que está cambiando. Es la imagen clave del capítulo: dos versiones del mismo código, una compila y otra no, y la diferencia es **dónde termina** un préstamo.

**Pistas.** 1) Compara con R06.3: ¿qué línea se ha movido? 2) Dibuja la cinta de `vistazo` desde la línea 3 hasta su último uso. 3) Se solapa con `lapiz`: E0502.

#### R06.5 · ¿Compila? · «La llave que se desvanece» (N3 · C06.6)

<!-- rustc: E0106 R06.5 -->
```rust
fn crear_llave() -> &String {
    let llave = String::from("llave maestra");
    &llave
}

fn main() {
    let llave = crear_llave();
    println!("{llave}");
}
```

**Respuesta correcta:** no compila: la función devolvería una referencia a un `String` que se libera al salir de ella.

<!-- error R06.5 -->
```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:21
  |
1 | fn crear_llave() -> &String {
  |                     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn crear_llave() -> &'static String {
  |                      +++++++
help: instead, you are more likely to want to return an owned value
  |
1 - fn crear_llave() -> &String {
1 + fn crear_llave() -> String {
  |
```

**Distractor:** «Compila: `&llave` es una forma ligera de devolverla». **Explicación:** la llave se crea en la bandeja de la función y se destruye al retirarla; una referencia a ella apuntaría al vacío (referencia colgante). Rust lo impide. El segundo `help:` es el bueno: **devuelve el `String`** (la propiedad). El primero (`'static`) es una trampa para este caso; se estudia en el capítulo 14.

**Pistas.** 1) ¿Cuándo se libera `llave`? 2) ¿A qué apuntaría la referencia devuelta? 3) Devuelve `String` y quita el `&`.

#### R06.6 · ¿Compila? · «Llave maestra de una caja cerrada» (N2 · C06.2)

<!-- rustc: E0596 R06.6 -->
```rust
fn main() {
    let mochila = String::from("ganzúa");
    let r = &mut mochila;
    r.push_str(", linterna");
    println!("{r}");
}
```

<!-- error R06.6 -->
```text
error[E0596]: cannot borrow `mochila` as mutable, as it is not declared as mutable
 --> src/main.rs:3:13
  |
3 |     let r = &mut mochila;
  |             ^^^^^^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut mochila = String::from("ganzúa");
  |         +++
```

**Distractor:** «Compila: el `&mut` ya da permiso de escritura». **Explicación:** no puedes prestar una llave que no tienes: para prestar con escritura, la dueña debe ser `mut`.

**Pistas.** 1) ¿Puede la dueña modificar la mochila? 2) Línea 2. 3) `let mut mochila`.

#### R06.7 · Rellenar el hueco · «Contar sin quedárselo» (N2 · C06.7, avance C07.3)

**Enunciado.** Completa el tipo del parámetro para que `main` pueda seguir usando `mensaje` después.

<!-- rustc: skip -->
```rust
fn contar_letras(texto: ____) -> usize {
    texto.len()
}

fn main() {
    let mensaje = String::from("nos vemos en el muelle");
    let n = contar_letras(&mensaje);
    println!("{mensaje}: {n} bytes");
}
```

**Respuestas aceptadas:** `&String` y `&str` (las dos compiladas en CI). La segunda recibe la nota «Aún mejor: lo verás en el capítulo 7».

<!-- rustc: ok R06.7 -->
```rust
fn contar_letras(texto: &String) -> usize {
    texto.len()
}

fn main() {
    let mensaje = String::from("nos vemos en el muelle");
    let n = contar_letras(&mensaje);
    println!("{mensaje}: {n} bytes");
}
```

<!-- salida R06.7 -->
```text
nos vemos en el muelle: 22 bytes
```

**Incorrectas conocidas:** `String` (la llamada pasa `&mensaje`: E0308; y además se quedaría la propiedad), `&mut String` (la llamada no pasa `&mut`; y no hace falta escribir).

**Pistas.** 1) La llamada ya te dice qué se pasa: `&mensaje`. 2) Solo hay que mirar, no cambiar. 3) `&String`.

#### R06.8 · Predecir la salida · «Subir el botín a distancia» (N2 · C06.2, C06.5)

<!-- rustc: ok R06.8 -->
```rust
fn subir_botin(botin: &mut u32) {
    *botin += 100;
}

fn main() {
    let mut botin = 50;
    subir_botin(&mut botin);
    subir_botin(&mut botin);
    println!("{botin}");
}
```

<!-- salida R06.8 -->
```text
250
```

**Distractor:** `50` (aplica R03.5, donde la función recibía una copia). **Explicación:** ahora la función recibe una **llave** a la caja de `main`; `*botin` significa «lo que hay dentro de la caja a la que apunta la llave». **Variante** (sin el `*`):

<!-- rustc: E0368 R06.8b -->
```rust
fn main() {
    let mut botin = 50;
    let r = &mut botin;
    r += 100;
    println!("{botin}");
}
```

<!-- error R06.8b -->
```text
error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut {integer}`
help: `+=` can be used on `{integer}` if you dereference the left-hand side
  |
4 |     *r += 100;
  |     +
```

**Pistas.** 1) ¿Qué recibe la función: una copia o una llave? 2) Se llama dos veces. 3) 50 + 100 + 100.

#### J06 · Jefe (escritorio) · «El pase de obra» (J · C06.*)

<!-- rustc: test-ok J06 -->
```rust
// Solución de referencia del jefe del capítulo 6
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    if !mochila.is_empty() {
        mochila.push_str(", ");
    }
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    if mochila.is_empty() {
        0
    } else {
        mochila.matches(", ").count() + 1
    }
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn mochila_vacia() {
        let mochila = String::new();
        assert_eq!(cuantas_herramientas(&mochila), 0);
    }

    #[test]
    fn llenar_mochila() {
        let mut mochila = String::new();
        anadir_herramienta(&mut mochila, "ganzúa");
        anadir_herramienta(&mut mochila, "linterna");
        assert_eq!(mochila, "ganzúa, linterna");
        assert_eq!(cuantas_herramientas(&mochila), 2);
    }
}
```

**Esqueleto que recibe el jugador:** las dos firmas con `todo!()` en el cuerpo. **Pista para la chuleta** (pendiente de reescribir como caso parecido, K32): «si la mochila no está vacía, añade primero `", "`».

---

### 5.7 Capítulo 7. *Slices* y texto

#### R07.1 · Predecir la salida · «La ventanilla sobre la cinta» (N1 · C07.1)

<!-- rustc: ok R07.1 -->
```rust
fn main() {
    let collar = String::from("perlas negras");
    let trozo = &collar[0..6];
    let resto = &collar[7..];
    println!("[{trozo}] [{resto}]");
}
```

<!-- salida R07.1 -->
```text
[perlas] [negras]
```

| Distractor | Por qué tienta |
|------------|----------------|
| `[perlas ] [negras]` | Cree que `0..6` incluye la posición 6 (el espacio). |
| `[perla] [ negras]` | Cuenta desde 1. |

**Explicación.** `[0..6]` toma las posiciones 0 a 5; `[7..]`, desde la 7 hasta el final. La posición 6 es el espacio, que queda fuera de los dos marcos.

**Pistas.** 1) ¿El final del rango se incluye? 2) Cuenta las letras de «perlas»: 6 (posiciones 0 a 5). 3) La 6 es el espacio.

#### R07.2 · ¿Compila? · «La primera letra del rubí» (N2 · C07.4, C07.5)

<!-- rustc: E0277 R07.2 -->
```rust
fn main() {
    let clave = String::from("rubí");
    let primera = clave[0];
    println!("{primera}");
}
```

**Respuesta correcta:** no compila: un `String` no se indexa con un número.

<!-- error R07.2 -->
```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:25
  |
3 |     let primera = clave[0];
  |                         ^ string indices are ranges of `usize`
  |
  = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
  = note: you can use `.chars().nth()` or `.bytes().nth()`
```

**Distractor:** «Compila e imprime `r`». Tienta porque en Python o JavaScript funciona. **Explicación:** en UTF-8 una letra puede ocupar 1, 2, 3 o 4 bytes (`í` ocupa 2). `clave[0]` sería ambiguo: ¿el primer byte o la primera letra? Rust obliga a decirlo: `clave.chars().next()` (la primera letra) o `&clave[0..1]` (el primer byte, si es una letra entera). El propio mensaje de `rustc` enlaza el capítulo 8 del Rust Book.

**Pistas.** 1) ¿Cuántos bytes ocupa `í`? 2) Lee la `note:`. 3) `clave.chars().next()`.

#### R07.3 · ¿Compila? · «Vaciar el cuaderno mientras lo miras» (N3 · C07.4, C07.7)

<!-- rustc: E0502 R07.3 -->
```rust
fn main() {
    let mut nota = String::from("cámara acorazada");
    let primera = &nota[0..7];
    nota.clear();
    println!("{primera}");
}
```

**Respuesta correcta:** no compila: `primera` es un préstamo de `nota` que sigue vivo cuando `clear()` intenta modificarla.

<!-- error R07.3 -->
```text
error[E0502]: cannot borrow `nota` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let primera = &nota[0..7];
  |                    ---- immutable borrow occurs here
4 |     nota.clear();
  |     ^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{primera}");
  |                ------- immutable borrow later used here
```

**Pregunta extra:** sin la línea 4, ¿qué imprimiría? Respuesta: `cámara` (las posiciones 0 a 6 son `c`, `á` (2 bytes), `m`, `a`, `r`, `a`).

<!-- rustc: ok R07.3b -->
```rust
fn main() {
    let nota = String::from("cámara acorazada");
    let primera = &nota[0..7];
    println!("{primera}");
}
```

<!-- salida R07.3b -->
```text
cámara
```

**Distractores:** «Compila e imprime `cámara`» (cree que el *slice* es una copia); «Compila e imprime una línea vacía» (cree que el *slice* ve el texto ya vaciado). **Explicación:** el *slice* es una ventanilla anclada a la cinta (un pase de visita); vaciar la cinta dejaría la ventanilla mirando a nada. Es el ejemplo de `first_word` del Rust Book, en versión de la banda.

**Pistas.** 1) ¿Un *slice* copia o presta? 2) ¿`clear` necesita `&mut`? 3) Cintas de tiempo solapadas: E0502.

#### R07.4 · Predecir qué pasa · «La eñe partida» (N3 · C07.4)

<!-- rustc: panic R07.4 -->
```rust
fn main() {
    let apodo = String::from("Ñata");
    let inicial = &apodo[0..1];
    println!("{inicial}");
}
```

**Respuesta correcta:** compila, pero **entra en pánico** al ejecutar: la `Ñ` ocupa 2 bytes y el corte cae en medio.

<!-- panico R07.4 -->
```text
thread 'main' (19532) panicked at src/main.rs:3:25:
end byte index 1 is not a char boundary; it is inside 'Ñ' (bytes 0..2 of string)
```

| Distractor | Por qué tienta |
|------------|----------------|
| Imprime `Ñ`. | Cree que los índices cuentan letras. |
| No compila. | Espera que el Escribano lo detecte (no puede: depende del contenido del texto). |
| Imprime un símbolo raro. | Ha visto «caracteres rotos» en otros programas; Rust prefiere detenerse. |

**Explicación.** Este reto es especialmente importante para hispanohablantes: tildes y eñes ocupan 2 bytes. Para tomar la primera **letra**: `apodo.chars().next()`.

**Pistas.** 1) ¿Cuántos bytes ocupa la `Ñ`? 2) El rango `0..1` toma un solo byte. 3) Pánico al ejecutar.

#### R07.5 · Arreglar el error · «Gritar órdenes» (N3 · C07.2, C07.3)

<!-- rustc: E0308 R07.5 -->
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

<!-- error R07.5 -->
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
```

**Arreglo esperado** (zona editable: la firma): cambiar `&String` por `&str`, que acepta las dos llamadas.

<!-- rustc: ok R07.5b -->
```rust
fn gritar(texto: &str) {
    println!("¡{texto}!");
}

fn main() {
    let orden = String::from("todos al suelo");
    gritar(&orden);
    gritar("manos arriba");
}
```

<!-- salida R07.5b -->
```text
¡todos al suelo!
¡manos arriba!
```

**Arreglo también aceptado (con nota):** `gritar(&String::from("manos arriba"));` compila, pero crea un `String` solo para prestarlo. **Explicación:** un `&String` se convierte solo en `&str` (Rust lo hace por ti), pero no al revés. Por eso los parámetros de texto deberían ser `&str`.

**Pistas.** 1) ¿Qué tipo tiene un literal `"..."`? 2) ¿Qué tipo acepta los dos casos? 3) `texto: &str`.

#### R07.6 · Predecir la salida · «Los montones del medio» (N2 · C07.6)

<!-- rustc: ok R07.6 -->
```rust
fn sumar(montones: &[u32]) -> u32 {
    let mut total = 0;
    for m in montones {
        total += m;
    }
    total
}

fn main() {
    let botines = [10, 20, 30, 40];
    println!("{}", sumar(&botines[1..3]));
}
```

<!-- salida R07.6 -->
```text
50
```

| Distractor | Por qué tienta |
|------------|----------------|
| `90` | Cree que `1..3` incluye la posición 3: 20 + 30 + 40. |
| `30` | Cuenta posiciones desde 1: toma el primero y el segundo, 10 + 20. |
| `100` | Cree que la función recibe el array entero, no el trozo. |

**Explicación:** `&botines[1..3]` es una ventanilla sobre las posiciones 1 y 2: `20` y `30`. Los *slices* funcionan igual con arrays y vectores (`&[u32]`).

**Pistas.** 1) ¿Qué posiciones abarca `1..3`? 2) La posición 1 vale 20. 3) 20 + 30.

#### R07.7 · Predecir la salida · «Cortar el código» (N1 · C07.1)

<!-- rustc: ok R07.7 -->
```rust
fn main() {
    let codigo = "4092";
    println!("{}", &codigo[..2]);
    println!("{}", &codigo[2..]);
    println!("{}", &codigo[..]);
}
```

<!-- salida R07.7 -->
```text
40
92
4092
```

**Explicación.** Sin número al principio, se empieza en 0; sin número al final, se llega hasta el final; `[..]` es todo. Reto rápido de calentamiento para el repaso espaciado.

**Pistas.** 1) `..2` es lo mismo que `0..2`. 2) `2..` va hasta el final. 3) `40`, `92`, `4092`.

#### J07 · Jefe (escritorio) · «El último tramo» (J · C07.*)

<!-- rustc: test-ok J07 -->
```rust
// Solución de referencia del jefe del capítulo 7: el collar robado
fn ultima_palabra(texto: &str) -> &str {
    let bytes = texto.as_bytes();
    let mut i = bytes.len();
    while i > 0 {
        if bytes[i - 1] == b' ' {
            return &texto[i..];
        }
        i -= 1;
    }
    texto
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn dos_palabras() {
        assert_eq!(ultima_palabra("cámara acorazada"), "acorazada");
    }

    #[test]
    fn una_palabra_con_tilde() {
        assert_eq!(ultima_palabra("botín"), "botín");
    }

    #[test]
    fn texto_vacio() {
        assert_eq!(ultima_palabra(""), "");
    }

    #[test]
    fn con_ene() {
        assert_eq!(ultima_palabra("el año del golpe"), "golpe");
    }
}
```

**Por qué funciona con tildes:** el espacio es siempre un byte suelto (`b' '`), así que cortar justo después de un espacio nunca parte una letra. Se aceptan otras soluciones (por ejemplo, con `rfind(' ')` o `split(' ').last()`), que el Jefe enseña después como «formas más cortas que conocerás pronto».

---

### 5.8 Capítulo 8. *Structs* y métodos

#### R08.1 · ¿Compila? · «La ficha que no se deja imprimir» (N2 · C08.5)

<!-- rustc: E0277 R08.1 -->
```rust
struct Ladron {
    apodo: String,
    botin: u32,
}

fn main() {
    let gato = Ladron { apodo: String::from("El Gato"), botin: 300 };
    println!("{gato}");
}
```

<!-- error R08.1 -->
```text
error[E0277]: `Ladron` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:15
  |
8 |     println!("{gato}");
  |               ^^^^^^ `Ladron` cannot be formatted with the default formatter
  |
help: the trait `std::fmt::Display` is not implemented for `Ladron`
 --> src/main.rs:1:1
  |
1 | struct Ladron {
  | ^^^^^^^^^^^^^
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```

**Arreglo para depurar** (derivar `Debug` y usar `{:?}`):

<!-- rustc: ok R08.1b -->
```rust
#[derive(Debug)]
struct Ladron {
    apodo: String,
    botin: u32,
}

fn main() {
    let gato = Ladron { apodo: String::from("El Gato"), botin: 300 };
    println!("{gato:?}");
    println!("{gato:#?}");
}
```

<!-- salida R08.1b -->
```text
Ladron { apodo: "El Gato", botin: 300 }
Ladron {
    apodo: "El Gato",
    botin: 300,
}
```

**Distractor:** «Compila e imprime los campos». **Explicación:** Rust no sabe cómo quieres **presentar** tu ficha a una persona (eso es `Display`, que se escribe a mano en el capítulo 13), pero puede generar una versión **para programadores** con `#[derive(Debug)]`. Nota: este programa da además el aviso real `fields apodo and botin are never read`: el `Debug` derivado no cuenta como lectura. No impide compilar.

**Pistas.** 1) ¿Sabe Rust cómo mostrar un `Ladron`? 2) Lee la `note:`. 3) `#[derive(Debug)]` y `{gato:?}`.

#### R08.2 · ¿Compila? · «La ficha lacrada» (N2 · C08.2)

<!-- rustc: E0594 R08.2 -->
```rust
struct Caja {
    intentos: u32,
}

fn main() {
    let caja = Caja { intentos: 5 };
    caja.intentos -= 1;
    println!("{}", caja.intentos);
}
```

<!-- error R08.2 -->
```text
error[E0594]: cannot assign to `caja.intentos`, as `caja` is not declared as mutable
 --> src/main.rs:7:5
  |
7 |     caja.intentos -= 1;
  |     ^^^^^^^^^^^^^^^^^^ cannot assign
  |
help: consider changing this to be mutable
  |
6 |     let mut caja = Caja { intentos: 5 };
  |         +++
```

**Distractor:** «Se arregla poniendo `mut intentos: u32` en el `struct`». Tienta porque parece lógico marcar solo el campo que cambia; Rust no lo permite: `mut` va en la variable, para toda la instancia. **Pistas.** 1) ¿Dónde se pone `mut`? 2) Línea 6. 3) `let mut caja`.

#### R08.3 · Predecir la salida · «Dos intentos» (N2 · C08.6, C08.7)

<!-- rustc: ok R08.3 -->
```rust
struct Caja {
    intentos: u32,
    abierta: bool,
}

impl Caja {
    fn nueva(intentos: u32) -> Caja {
        Caja { intentos, abierta: false }
    }

    fn probar(&mut self, acierto: bool) {
        self.intentos -= 1;
        if acierto {
            self.abierta = true;
        }
    }
}

fn main() {
    let mut caja = Caja::nueva(3);
    caja.probar(false);
    caja.probar(true);
    println!("{} {}", caja.intentos, caja.abierta);
}
```

<!-- salida R08.3 -->
```text
1 true
```

**Distractores:** `2 true` (cree que acertar no gasta intento), `3 false` (cree que `&mut self` trabaja sobre una copia). **Explicación:** `caja.probar(...)` presta la caja con escritura (`&mut self`) a cada llamada; los cambios se quedan. `Caja { intentos, abierta: false }` usa la abreviatura de campos.

**Pistas.** 1) ¿Cuántas veces se llama a `probar`? 2) Cada llamada resta 1. 3) 3 − 2.

#### R08.4 · Elegir la firma · «¿Lupa, bolígrafo o me lo llevo?» (N2 · C08.6)

**Enunciado.** Elige para cada método `&self`, `&mut self` o `self`.

<!-- rustc: skip -->
```rust
impl Caja {
    fn botin_visible(____) -> u32 { self.botin }
    fn gastar_intento(____) { self.intentos -= 1; }
    fn vaciar(____) -> u32 { self.botin }
}
```

**Respuesta correcta** (el programa completo, verificado):

<!-- rustc: ok R08.4 -->
```rust
struct Caja {
    botin: u32,
    intentos: u32,
}

impl Caja {
    fn nueva(botin: u32) -> Self {
        Self { botin, intentos: 5 }
    }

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
    let mut caja = Caja::nueva(500);
    caja.gastar_intento();
    println!("Se ven {} monedas", caja.botin_visible());
    let llevo = caja.vaciar();
    println!("Me llevo {llevo}");
}
```

<!-- salida R08.4 -->
```text
Se ven 500 monedas
Me llevo 500
```

**Criterio:** solo mirar, `&self`; cambiar, `&mut self`; consumir (después la caja ya no debe usarse), `self`. Para `vaciar` también se acepta `&self` con la nota: «compila, pero no expresa que la caja queda vacía». **Pistas.** 1) ¿Qué método cambia algo? 2) ¿Cuál debería impedir usar la caja después? 3) `&self`, `&mut self`, `self`.

#### R08.5 · ¿Compila? · «El clon con el mismo apodo» (N3 · C08.3, C05.4)

<!-- rustc: E0382 R08.5 -->
```rust
#[derive(Debug)]
struct Ladron {
    apodo: String,
    botin: u32,
}

fn main() {
    let gato = Ladron { apodo: String::from("El Gato"), botin: 300 };
    let clon = Ladron { botin: 0, ..gato };
    println!("{gato:?}");
    println!("{clon:?}");
}
```

<!-- error R08.5 -->
```text
error[E0382]: borrow of partially moved value: `gato`
  --> src/main.rs:10:16
   |
 9 |     let clon = Ladron { botin: 0, ..gato };
   |                --------------------------- value partially moved here
10 |     println!("{gato:?}");
   |                ^^^^ value borrowed here after partial move
   |
   = note: partial move occurs because `gato.apodo` has type `String`, which does not implement the `Copy` trait
```

**Distractor:** «Compila: `..gato` copia los campos que faltan». **Explicación:** `..gato` **mueve** `apodo` (un `String`) al clon; `gato` queda «parcialmente movido». Se podría seguir usando `gato.botin` (es `Copy`), pero no `gato` entero. Lámina: en la ficha vieja, solo la línea `apodo` queda con el sello Movido.

**Pistas.** 1) ¿Qué tipo tiene `apodo`? 2) Lee `partial move occurs because...`. 3) `apodo: gato.apodo.clone()` en el clon, si necesitas los dos.

#### R08.6 · ¿Compila? · «Pedir una caja nueva a una caja» (N2 · C08.7, C08.8)

<!-- rustc: E0599 R08.6 -->
```rust
struct Caja {
    botin: u32,
}

impl Caja {
    fn nueva(botin: u32) -> Caja {
        Caja { botin }
    }
}

fn main() {
    let caja = Caja::nueva(100);
    let otra = caja.nueva(200);
    println!("{} {}", caja.botin, otra.botin);
}
```

<!-- error R08.6 -->
```text
error[E0599]: no method named `nueva` found for struct `Caja` in the current scope
  --> src/main.rs:13:21
   |
13 |     let otra = caja.nueva(200);
   |                     ^^^^^ this is an associated function, not a method
   |
   = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
help: use associated function syntax instead
   |
13 -     let otra = caja.nueva(200);
13 +     let otra = Caja::nueva(200);
   |
```

**Distractor:** «Compila: `caja.nueva(200)` crea otra caja». **Explicación:** `nueva` no tiene `self`: es de la **ventanilla** (`Caja::`), no de una caja concreta. **Pistas.** 1) ¿`nueva` recibe `self`? 2) Lee el `help:`. 3) `Caja::nueva(200)`.

#### R08.7 · Señalar en el código · «Quién se llevó la caja» (N2 · C08.6, C05.5)

**Enunciado.** Este programa no compila. Toca la línea donde `caja` deja de estar disponible.

<!-- rustc: E0382 R08.7 -->
```rust
struct Caja {
    botin: u32,
}

impl Caja {
    fn vaciar(self) -> u32 {
        self.botin
    }
}

fn main() {
    let caja = Caja { botin: 100 };
    let llevo = caja.vaciar();
    println!("{llevo} {}", caja.botin);
}
```

**Respuesta correcta:** la línea 13 (`caja.vaciar()`), porque `vaciar` recibe `self`.

<!-- error R08.7 -->
```text
error[E0382]: borrow of moved value: `caja`
  --> src/main.rs:14:28
   |
12 |     let caja = Caja { botin: 100 };
   |         ---- move occurs because `caja` has type `Caja`, which does not implement the `Copy` trait
13 |     let llevo = caja.vaciar();
   |                      -------- `caja` moved due to this method call
14 |     println!("{llevo} {}", caja.botin);
   |                            ^^^^^^^^^^ value borrowed here after move
   |
note: `Caja::vaciar` takes ownership of the receiver `self`, which moves `caja`
```

**Distractor:** la línea 14 (donde el Escribano pone `^^^`). Tienta porque es donde salta el error; pero el movimiento ocurre antes. Es un buen reto para aprender que `^` marca **dónde se nota** y `-` marca **la causa**.

**Pistas.** 1) ¿Qué recibe `vaciar`? 2) Busca `moved due to this method call`. 3) Línea 13.

#### J08 · Jefe (escritorio) · «La ficha de la caja» (J · C08.*)

<!-- rustc: test-ok J08 -->
```rust
// Solución de referencia del jefe del capítulo 8: el expediente de la caja
#[derive(Debug)]
struct Caja {
    codigo: [u8; 3],
    intentos: u32,
    abierta: bool,
}

impl Caja {
    fn nueva(codigo: [u8; 3], intentos: u32) -> Self {
        Self { codigo, intentos, abierta: false }
    }

    fn probar(&mut self, intento: [u8; 3]) -> bool {
        if self.agotada() || self.abierta {
            return self.abierta;
        }
        self.intentos -= 1;
        if intento == self.codigo {
            self.abierta = true;
        }
        self.abierta
    }

    fn agotada(&self) -> bool {
        self.intentos == 0
    }
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn se_abre_con_el_codigo_bueno() {
        let mut caja = Caja::nueva([4, 0, 9], 3);
        assert!(!caja.probar([1, 2, 3]));
        assert!(caja.probar([4, 0, 9]));
        assert_eq!(caja.intentos, 1);
    }

    #[test]
    fn se_agota() {
        let mut caja = Caja::nueva([4, 0, 9], 2);
        caja.probar([0, 0, 0]);
        caja.probar([1, 1, 1]);
        assert!(caja.agotada());
        assert!(!caja.probar([4, 0, 9]));
        assert_eq!(caja.intentos, 0);
    }
}
```

**Caso límite que enseña:** sin la comprobación de `agotada()`, la tercera llamada haría `0 - 1` en un `u32` y entraría en pánico (`attempt to subtract with overflow`): el capítulo 2 vuelve a aparecer.

---

### 5.9 Capítulo 9. *Enums*, `Option` y `match`

#### R09.1 · ¿Compila? · «La caja que nadie esperaba» (N2 · C09.3)

<!-- rustc: E0004 R09.1 -->
```rust
enum TipoCaja {
    Hucha,
    Fuerte,
    Banco,
}

fn botin(tipo: TipoCaja) -> u32 {
    match tipo {
        TipoCaja::Hucha => 50,
        TipoCaja::Fuerte => 200,
    }
}

fn main() {
    println!("{}", botin(TipoCaja::Banco));
}
```

<!-- error R09.1 -->
```text
error[E0004]: non-exhaustive patterns: `TipoCaja::Banco` not covered
  --> src/main.rs:8:11
   |
 8 |     match tipo {
   |           ^^^^ pattern `TipoCaja::Banco` not covered
   |
note: `TipoCaja` defined here
  --> src/main.rs:1:6
   |
 1 | enum TipoCaja {
   |      ^^^^^^^^
...
 4 |     Banco,
   |     ----- not covered
   = note: the matched value is of type `TipoCaja`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         TipoCaja::Fuerte => 200,
11 ~         TipoCaja::Banco => todo!(),
   |
```

**Distractores:** «Compila y devuelve 0 para el Banco» (cree que hay un valor por defecto); «Compila y falla solo al ejecutar con `Banco`» (cree que se comprueba al ejecutar). **Explicación:** `match` debe cubrir **todos** los casos. Es una de las mejores ayudas de Rust: al añadir una variante nueva, el Escribano te lista cada `match` que hay que actualizar (lo dice el README del proyecto en sus retos). `todo!()` es un marcador que compila pero entra en pánico si se ejecuta.

**Pistas.** 1) ¿Cuántas variantes tiene `TipoCaja`? ¿Cuántos brazos el `match`? 2) Lee `not covered`. 3) `TipoCaja::Banco => 1000,`.

#### R09.2 · Predecir la salida · «Órdenes a la banda» (N2 · C09.2, C09.4)

<!-- rustc: ok R09.2 -->
```rust
enum Comando {
    Probar(u32),
    Usar(char),
    Huir,
}

fn describir(c: Comando) -> String {
    match c {
        Comando::Probar(codigo) => format!("Pruebo {codigo}"),
        Comando::Usar('e') => String::from("Uso el estetoscopio"),
        Comando::Usar(otra) => format!("No tengo la herramienta {otra}"),
        Comando::Huir => String::from("¡Me largo!"),
    }
}

fn main() {
    println!("{}", describir(Comando::Usar('s')));
    println!("{}", describir(Comando::Probar(1234)));
}
```

<!-- salida R09.2 -->
```text
No tengo la herramienta s
Pruebo 1234
```

| Distractor | Por qué tienta |
|------------|----------------|
| `Uso el estetoscopio` en la primera línea | Cree que `Usar(...)` encaja con el primer brazo `Usar` sin mirar la letra. |
| Imprime también `¡Me largo!` | Cree que los brazos «caen» al siguiente, como en C. |

**Explicación.** Cada brazo se prueba en orden; `Usar('e')` solo encaja con la letra `e`. Al no encajar, se prueba `Usar(otra)`, que acepta cualquier letra y la llama `otra`. Solo se ejecuta **un** brazo. (El programa da el aviso real `variant Huir is never constructed`.)

**Pistas.** 1) ¿Qué letra lleva `Usar` en la primera llamada? 2) ¿Encaja con `'e'`? 3) Gana el tercer brazo.

#### R09.3 · ¿Compila? · «Sumar a una caja cerrada» (N2 · C09.6)

<!-- rustc: E0369 R09.3 -->
```rust
fn main() {
    let pista: Option<u32> = Some(7);
    let siguiente = pista + 1;
    println!("{siguiente}");
}
```

<!-- error R09.3 -->
```text
error[E0369]: cannot add `{integer}` to `Option<u32>`
 --> src/main.rs:3:27
  |
3 |     let siguiente = pista + 1;
  |                     ----- ^ - {integer}
  |                     |
  |                     Option<u32>
```

**Distractor:** «Compila e imprime `8`». **Explicación:** un `Option<u32>` puede estar vacío (`None`); Rust obliga a abrir la caja antes de usar lo de dentro. Arreglos: `match`, `if let Some(p) = pista { ... }` o, si es un prototipo, `pista.unwrap() + 1`. Variante (verificada): `let n: u32 = pista;` da E0308 `` expected `u32`, found `Option<u32>` `` con el `help:` de `Option::expect`.

**Pistas.** 1) ¿Qué habría que sumar si `pista` fuera `None`? 2) Hay que «abrir» el `Option`. 3) `if let Some(p) = pista { println!("{}", p + 1); }`.

#### R09.4 · Completar el `match` · «El estetoscopio» (N2 · C09.6)

<!-- rustc: skip -->
```rust
fn digito_revelado(estetoscopio: Option<u32>) -> String {
    match estetoscopio {
        ________ => format!("El primer dígito es {d}"),
        ________ => String::from("No tienes estetoscopio"),
    }
}
```

**Respuesta correcta:** `Some(d)` y `None` (en el segundo brazo también se acepta `_`, con la nota: «`None` es más claro»).

<!-- rustc: ok R09.4 -->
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

<!-- salida R09.4 -->
```text
El primer dígito es 4
No tienes estetoscopio
```

**Fichas trampa de la paleta:** `Some` (sin nombre para el dato: ¿de dónde sale `d`?), `null` (no existe en Rust), `d` (encaja con todo; el segundo brazo quedaría inalcanzable).

**Pistas.** 1) ¿Cuáles son las dos variantes de `Option`? 2) El primer brazo debe dar nombre `d` al número. 3) `Some(d)`, `None`.

#### R09.5 · Predecir la salida · «Huecos de la mochila» (N1 · C09.7)

<!-- rustc: ok R09.5 -->
```rust
fn main() {
    let huecos = [Some("ganzúa"), None, Some("linterna")];
    for hueco in huecos {
        if let Some(nombre) = hueco {
            println!("Tengo {nombre}");
        } else {
            println!("Hueco vacío");
        }
    }
}
```

<!-- salida R09.5 -->
```text
Tengo ganzúa
Hueco vacío
Tengo linterna
```

**Distractor:** dos líneas, sin «Hueco vacío» (cree que `None` se salta en el `for`). **Explicación:** `if let` es un `match` de un solo brazo con `else` opcional.

**Pistas.** 1) ¿Cuántos elementos tiene el array? 2) El segundo es `None`. 3) Tres líneas.

#### R09.6 · Predecir la salida · «El cajón de restos» (N3 · C09.5)

<!-- rustc: ok R09.6 -->
```rust
enum TipoCaja {
    Hucha,
    Banco,
}

fn botin(t: TipoCaja) -> u32 {
    match t {
        _ => 10,
        TipoCaja::Banco => 1000,
    }
}

fn main() {
    println!("{} {}", botin(TipoCaja::Hucha), botin(TipoCaja::Banco));
}
```

<!-- salida R09.6 -->
```text
10 10
```

**Distractor:** `10 1000` (cree que gana el brazo más específico). **Explicación:** gana el **primero** que encaja, y `_` encaja con todo. El Escribano avisa (es un aviso, no un error):

<!-- error R09.6 -->
```text
warning: unreachable pattern
 --> src/main.rs:9:9
  |
8 |         _ => 10,
  |         - matches any value
9 |         TipoCaja::Banco => 1000,
  |         ^^^^^^^^^^^^^^^ no value can reach this
```

**Moraleja:** los avisos amarillos también enseñan. **Pistas.** 1) ¿En qué orden se prueban los brazos? 2) ¿Con qué encaja `_`? 3) Los dos dan 10.

#### R09.7 · Predecir la salida · «`let...else` en el mercado» (N2 · C09.8)

<!-- rustc: ok R09.7 -->
```rust
fn precio(herramienta: Option<&str>) -> u32 {
    let Some(nombre) = herramienta else {
        return 0;
    };
    if nombre == "estetoscopio" { 40 } else { 30 }
}

fn main() {
    println!("{}", precio(Some("estetoscopio")));
    println!("{}", precio(None));
    println!("{}", precio(Some("silenciador")));
}
```

<!-- salida R09.7 -->
```text
40
0
30
```

**Explicación.** `let Some(nombre) = herramienta else { ... };` saca el valor si lo hay; si no, ejecuta el bloque `else`, que **debe** salir de la función (`return`). Evita anidar `if let`. **Pistas.** 1) ¿Qué pasa con `None`? 2) El `else` devuelve 0. 3) `40`, `0`, `30`.

#### R09.8 · Predecir la salida · «Guardas en la central» (N3 · C09.9, avance)

<!-- rustc: ok R09.8 -->
```rust
#[derive(Debug)]
enum Alarma {
    Apagada,
    Sonando { segundos: u32 },
    Policia,
}

fn main() {
    let a = Alarma::Sonando { segundos: 3 };
    let texto = match a {
        Alarma::Apagada => "silencio",
        Alarma::Sonando { segundos } if segundos > 10 => "¡demasiado tarde!",
        Alarma::Sonando { .. } => "¡corre!",
        Alarma::Policia => "esposas",
    };
    println!("{texto}");
}
```

<!-- salida R09.8 -->
```text
¡corre!
```

**Explicación.** Una **guarda** (`if segundos > 10`) añade una condición al patrón. Con 3 segundos, el segundo brazo no encaja y gana `Sonando { .. }` (los `..` ignoran los campos). **Pistas.** 1) ¿3 es mayor que 10? 2) Si una guarda falla, se prueba el siguiente brazo. 3) `¡corre!`.

#### J09 · Jefe (escritorio) · «La alarma del casino» (J · C09.*)

<!-- rustc: test-ok J09 -->
```rust
// Solución de referencia del jefe del capítulo 9: la central de alarmas
#[derive(Debug, PartialEq)]
enum Alarma {
    Apagada,
    Sonando { segundos: u32 },
    Policia,
}

impl Alarma {
    /// Avanza un segundo. `ruido` indica si el jugador ha fallado un intento.
    fn avanzar(self, ruido: bool) -> Alarma {
        match self {
            Alarma::Apagada if ruido => Alarma::Sonando { segundos: 0 },
            Alarma::Apagada => Alarma::Apagada,
            Alarma::Sonando { segundos } if segundos >= 2 => Alarma::Policia,
            Alarma::Sonando { segundos } => Alarma::Sonando { segundos: segundos + 1 },
            Alarma::Policia => Alarma::Policia,
        }
    }
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn el_silencio_no_despierta_a_nadie() {
        assert_eq!(Alarma::Apagada.avanzar(false), Alarma::Apagada);
    }

    #[test]
    fn un_fallo_dispara_la_alarma() {
        assert_eq!(Alarma::Apagada.avanzar(true), Alarma::Sonando { segundos: 0 });
    }

    #[test]
    fn tres_segundos_y_llega_la_policia() {
        let mut a = Alarma::Apagada.avanzar(true);
        a = a.avanzar(false);
        a = a.avanzar(false);
        assert_eq!(a, Alarma::Sonando { segundos: 2 });
        assert_eq!(a.avanzar(false), Alarma::Policia);
    }
}
```

---

### 5.10 Capítulo 10. Módulos, paquetes y *crates*

#### R10.1 · ¿Compila? · «La trastienda cerrada» (N2 · C10.3)

<!-- rustc: E0603 R10.1 -->
```rust
mod tienda {
    fn precio_estetoscopio() -> u32 {
        40
    }
}

fn main() {
    println!("{}", tienda::precio_estetoscopio());
}
```

<!-- error R10.1 -->
```text
error[E0603]: function `precio_estetoscopio` is private
 --> src/main.rs:8:28
  |
8 |     println!("{}", tienda::precio_estetoscopio());
  |                            ^^^^^^^^^^^^^^^^^^^ private function
  |
note: the function `precio_estetoscopio` is defined here
```

**Distractor:** «Compila: está en el mismo archivo». **Explicación:** dentro de un módulo todo es **privado por defecto**, aunque esté en el mismo archivo. Arreglo: `pub fn`. **Pistas.** 1) ¿Qué palabra abre la puerta? 2) Línea 2. 3) `pub fn precio_estetoscopio`.

#### R10.2 · ¿Compila? · «Hacerse millonario por la cara» (N2 · C10.4)

<!-- rustc: E0616 R10.2 -->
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

<!-- error R10.2 -->
```text
error[E0616]: field `dinero` of struct `Ladron` is private
  --> src/main.rs:20:10
   |
20 |     gato.dinero = 1_000_000;
   |          ^^^^^^ private field
```

**Distractor:** «Compila: el `struct` es `pub`». **Explicación:** `pub struct` hace visible la ficha, pero **cada campo decide**. `dinero` es privado a propósito: así nadie puede darse dinero «por la cara»; solo se cambia a través de métodos como `pagar`. Esto es encapsulación, y es lo que usa el juego real en `src/jugador.rs`. Fíjate: `gato.dinero()` (el método) sí funciona.

**Pistas.** 1) ¿`dinero` tiene `pub`? 2) ¿Y el método `dinero()`? 3) Usa un método para cambiarlo.

#### R10.3 · Predecir la salida · «El hijo ve la trastienda del padre» (N3 · C10.5, C10.6)

<!-- rustc: ok R10.3 -->
```rust
mod mercado {
    const PRECIO_BASE: u32 = 80;

    pub mod tuerto {
        pub fn rebaja() -> u32 {
            super::PRECIO_BASE / 2
        }
    }
}

use mercado::tuerto;

fn main() {
    println!("{}", tuerto::rebaja());
}
```

<!-- salida R10.3 -->
```text
40
```

**Distractor:** «No compila: `PRECIO_BASE` es privado». Tienta tras R10.1. **Explicación:** un módulo hijo ve lo privado de sus antepasados (en la lámina: el departamento hijo puede entrar en los despachos de su padre). En cambio, desde `main` no se puede (verificado):

<!-- rustc: E0603 R10.3b -->
```rust
mod mercado {
    const PRECIO_BASE: u32 = 80;

    pub mod tuerto {
        pub fn rebaja() -> u32 {
            super::PRECIO_BASE / 2
        }
    }
}

fn main() {
    println!("{}", mercado::PRECIO_BASE);
}
```

<!-- error R10.3b -->
```text
error[E0603]: constant `PRECIO_BASE` is private
```

**Pistas.** 1) ¿`tuerto` está dentro o fuera de `mercado`? 2) `super::` sube al departamento padre. 3) 80 / 2.

#### R10.4 · Opción múltiple · «El departamento sin dar de alta» (N2 · C10.7)

**Enunciado.** Tienes `src/main.rs` y `src/tienda.rs` (con `pub fn precio() -> u32`). En `main.rs` escribes `use tienda::precio;` y no compila. ¿Qué falta?

a) `mod tienda;` al principio de `main.rs` b) `import tienda` c) `pub` delante de `use` d) Nada: hay que renombrar el archivo a `mod.rs`.

**Respuesta correcta:** a). Verificado con dos archivos reales y rustc 1.100:

```text
error[E0432]: unresolved import `tienda`
 --> main.rs:1:5
  |
1 | use tienda::precio;
  |     ^^^^^^ use of unresolved module or unlinked crate `tienda`
  |
help: to make use of source file tienda.rs, use `mod tienda` in this file to declare the module
  |
1 + mod tienda;
  |
```

| Distractor | Por qué tienta |
|------------|----------------|
| b) `import tienda` | Es como se hace en Python o JavaScript. |
| c) `pub use` | Ha visto `pub` arreglar R10.1. |
| d) `mod.rs` | Ha visto ese nombre en proyectos antiguos. |

**Explicación.** `mod tienda;` **declara** el módulo (lo da de alta en el organigrama); `use` solo es una tarjeta de visita. Un archivo no forma parte del programa hasta que algún `mod` lo menciona.

**Pistas.** 1) ¿`use` crea módulos o solo atajos? 2) Lee el `help:`. 3) `mod tienda;`.

#### R10.5 · ¿Compila? · «La crate que no está en la lista» (N2 · C10.8)

**Enunciado.** Un proyecto nuevo, con `[dependencies]` vacío en `Cargo.toml`, contiene:

<!-- rustc: E0432,E0433 R10.5 -->
```rust
use rand::Rng;

fn main() {
    let codigo = rand::rng().random_range(0..10);
    println!("{codigo}");
}
```

**Respuesta correcta:** no compila: `rand` no es parte de la biblioteca estándar; hay que añadirla a `Cargo.toml`.

<!-- error R10.5 -->
```text
error[E0432]: unresolved import `rand`
 --> src/main.rs:1:5
  |
1 | use rand::Rng;
  |     ^^^^ use of unresolved module or unlinked crate `rand`
```

Con Cargo (verificado con `cargo build`), el `help:` es todavía más directo:

```text
  = help: if you wanted to use a crate named `rand`, use `cargo add rand` to add it to your `Cargo.toml`
```

**Arreglo:** `cargo add rand` o añadir `rand = "0.9"` en `[dependencies]` (es la versión que usa el proyecto; en crates.io la última publicada a 16 de diciembre de 2026 es la 0.10.5 según `cargo search`; antes de actualizar hay que revisar su registro de cambios, porque la API de `rand` cambia entre versiones 0.x).

**Pistas.** 1) ¿`rand` viene con Rust? 2) ¿Dónde se apuntan las *crates*? 3) `cargo add rand`.

#### R10.6 · Predecir la salida · «Rangos públicos» (N2 · C10.4, C10.6)

<!-- rustc: ok R10.6 -->
```rust
mod banda {
    pub enum Rango {
        Ratero,
        Leyenda,
    }

    pub struct Ficha {
        pub apodo: String,
        pub rango: Rango,
    }
}

use banda::{Ficha, Rango};

fn main() {
    let ficha = Ficha { apodo: String::from("La Sombra"), rango: Rango::Leyenda };
    let texto = match ficha.rango {
        Rango::Ratero => "ratero",
        Rango::Leyenda => "leyenda",
    };
    println!("{} es {}", ficha.apodo, texto);
}
```

<!-- salida R10.6 -->
```text
La Sombra es leyenda
```

**Distractor:** «No compila: las variantes `Ratero` y `Leyenda` no tienen `pub`». **Explicación:** al contrario que los campos de un `struct`, las variantes de un `pub enum` son públicas automáticamente (un *enum* con variantes ocultas no se podría usar en un `match`). `use banda::{Ficha, Rango};` trae dos nombres a la vez.

**Pistas.** 1) Compara con R10.2. 2) ¿Se puede poner `pub` en una variante? 3) Compila.

#### J10 · Jefe · «El organigrama» (J · C10.*)

**Versión de un solo archivo** (la de la web; en escritorio se reparte en `ajustes.rs`, `banda.rs` y `tienda.rs`):

<!-- rustc: ok J10 -->
```rust
// Jefe del capítulo 10 (versión en un solo archivo; en escritorio cada módulo va en su archivo)
mod ajustes {
    pub const DINERO_INICIAL: u32 = 60;
    pub const PRECIO_ESTETOSCOPIO: u32 = 40;
}

mod banda {
    use crate::ajustes::DINERO_INICIAL;

    pub struct Ladron {
        pub apodo: String,
        dinero: u32,
    }

    impl Ladron {
        pub fn nuevo(apodo: &str) -> Self {
            Self { apodo: String::from(apodo), dinero: DINERO_INICIAL }
        }

        pub fn dinero(&self) -> u32 {
            self.dinero
        }

        pub fn pagar(&mut self, precio: u32) -> bool {
            if precio > self.dinero {
                return false;
            }
            self.dinero -= precio;
            true
        }
    }
}

mod tienda {
    use crate::ajustes;
    use crate::banda::Ladron;

    pub fn comprar_estetoscopio(cliente: &mut Ladron) -> String {
        if cliente.pagar(ajustes::PRECIO_ESTETOSCOPIO) {
            format!("{} compra un estetoscopio. Le quedan {}.", cliente.apodo, cliente.dinero())
        } else {
            format!("{} no tiene dinero suficiente.", cliente.apodo)
        }
    }
}

use banda::Ladron;

fn main() {
    let mut gato = Ladron::nuevo("El Gato");
    println!("{}", tienda::comprar_estetoscopio(&mut gato));
    println!("{}", tienda::comprar_estetoscopio(&mut gato));
}
```

<!-- salida J10 -->
```text
El Gato compra un estetoscopio. Le quedan 20.
El Gato no tiene dinero suficiente.
```

**Versión web del reto:** el código llega **sin ningún `pub`**; hay que arrastrar el mínimo de etiquetas `pub` para que compile. Puntuación extra si `dinero` queda privado («mínimo privilegio»). **Versión escritorio:** repartirlo en archivos con `mod ajustes;`, `mod banda;` y `mod tienda;`; el taller compila los archivos del reto con `rustc` (canon K82), comprueba la salida y verifica que `dinero` sigue siendo privado.

---

### 5.11 Capítulo 11. Colecciones

#### R11.1 · ¿Compila? · «Ampliar el estante mientras alguien mira» (N3 · C11.4)

<!-- rustc: E0502 R11.1 -->
```rust
fn main() {
    let mut botines = vec![100, 250, 75];
    let primero = &botines[0];
    botines.push(500);
    println!("El primero fue {primero}");
}
```

<!-- error R11.1 -->
```text
error[E0502]: cannot borrow `botines` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let primero = &botines[0];
  |                    ------- immutable borrow occurs here
4 |     botines.push(500);
  |     ^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("El primero fue {primero}");
  |                               ------- immutable borrow later used here
```

**Distractor:** «Compila: `push` añade al final y no toca el primer elemento». Tienta porque es razonable... hasta ver la lámina: si no hay sitio, el estante **se muda entero** y `primero` apuntaría al estante viejo, ya liberado. **Explicación:** es el ejemplo del Rust Book (8.1) y la mejor justificación física de las reglas de préstamo.

**Pistas.** 1) ¿Qué pasa con el estante si está lleno? 2) ¿Hasta dónde vive `primero`? 3) Mueve el `println!` antes del `push`.

#### R11.2 · Predecir la salida · «El año tiene cuatro» (N2 · C11.6)

<!-- rustc: ok R11.2 -->
```rust
fn main() {
    let clave = String::from("año");
    println!("{} {}", clave.len(), clave.chars().count());
}
```

<!-- salida R11.2 -->
```text
4 3
```

**Distractor:** `3 3`. **Explicación:** `len()` cuenta **bytes** (la `ñ` ocupa 2); `chars().count()` cuenta caracteres. **Pistas.** 1) ¿Qué cuenta `len()`? 2) ¿Cuántos bytes ocupa la `ñ`? 3) `4 3`.

#### R11.3 · Predecir la salida · «La posición 5» (N2 · C11.2)

<!-- rustc: ok R11.3 -->
```rust
fn main() {
    let codigo = vec![3, 8, 1];
    match codigo.get(5) {
        Some(d) => println!("Dígito: {d}"),
        None => println!("No hay posición 5"),
    }
}
```

<!-- salida R11.3 -->
```text
No hay posición 5
```

**Segunda parte:** ¿y con `codigo[5]`?

<!-- rustc: panic R11.3b -->
```rust
fn main() {
    let codigo = vec![3, 8, 1];
    let d = codigo[5];
    println!("Dígito: {d}");
}
```

<!-- panico R11.3b -->
```text
thread 'main' (16744) panicked at src/main.rs:3:19:
index out of bounds: the len is 3 but the index is 5
```

**Explicación.** `get` devuelve un `Option`: tú decides qué hacer si no existe. `[i]` da por hecho que existe y, si no, detiene el programa. Usa `get` cuando la posición venga de fuera (por ejemplo, del jugador).

**Pistas.** 1) ¿Qué devuelve `get`? 2) ¿Existe la posición 5? 3) Primera parte: `None`; segunda: pánico.

#### R11.4 · Predecir la salida · «Contar golpes» (N2 · C11.7, C11.8)

<!-- rustc: ok R11.4 -->
```rust
use std::collections::HashMap;

fn main() {
    let golpes = ["Gato", "Sombra", "Gato", "Gato", "Sombra"];
    let mut cuenta = HashMap::new();
    for apodo in golpes {
        *cuenta.entry(apodo).or_insert(0) += 1;
    }
    println!("Gato: {}", cuenta["Gato"]);
    println!("Sombra: {}", cuenta["Sombra"]);
}
```

<!-- salida R11.4 -->
```text
Gato: 3
Sombra: 2
```

**Distractores:** `Gato: 1 / Sombra: 1` (cree que `or_insert(0)` reinicia el contador cada vez); `Gato: 2 / Sombra: 1` (cree que la primera aparición no cuenta). **Explicación:** `entry(...).or_insert(0)` crea la ficha **solo si no existe** y devuelve una llave a su valor; `*... += 1` suma a través de la llave (el `*` del capítulo 6).

**Pistas.** 1) ¿Cuándo pone `or_insert` el 0? 2) Cuenta las apariciones de «Gato». 3) `3` y `2`.

#### R11.5 · ¿Compila? · «El `+` que se come el apodo» (N3 · C11.5)

<!-- rustc: E0382 R11.5 -->
```rust
fn main() {
    let nombre = String::from("Gato");
    let apodo = String::from("El ");
    let completo = apodo + &nombre;
    println!("{completo} ({apodo})");
}
```

<!-- error R11.5 -->
```text
error[E0382]: borrow of moved value: `apodo`
 --> src/main.rs:5:28
  |
3 |     let apodo = String::from("El ");
  |         ----- move occurs because `apodo` has type `String`, which does not implement the `Copy` trait
4 |     let completo = apodo + &nombre;
  |                    ----- value moved here
```

**Arreglo recomendado** (`format!` no se queda con nada):

<!-- rustc: ok R11.5b -->
```rust
fn main() {
    let nombre = String::from("Gato");
    let apodo = String::from("El ");
    let completo = format!("{apodo}{nombre}");
    println!("{completo} ({apodo})");
}
```

<!-- salida R11.5b -->
```text
El Gato (El )
```

**Explicación.** `+` toma la **propiedad** del `String` de la izquierda (lo reutiliza para no copiar) y solo pide prestado el de la derecha. Variante (verificada): `"Hola, " + "Gato"` da E0369 `` cannot add `&str` to `&str` `` con la nota `` string concatenation requires an owned `String` on the left ``.

**Pistas.** 1) ¿Qué lado del `+` se presta y cuál se mueve? 2) Lee `value moved here`. 3) Usa `format!`.

#### R11.6 · Predecir la salida · «Multiplicar en su sitio» (N2 · C11.3, C06.5)

<!-- rustc: ok R11.6 -->
```rust
fn main() {
    let mut intentos = vec![1, 2, 3];
    for i in &mut intentos {
        *i *= 10;
    }
    println!("{intentos:?}");
}
```

<!-- salida R11.6 -->
```text
[10, 20, 30]
```

**Distractor:** `[1, 2, 3]` (cree que `i` es una copia). **Explicación:** `&mut intentos` da una llave a cada elemento; `*i *= 10` cambia el elemento real. **Pistas.** 1) ¿Qué es `i`: un número o una llave? 2) El `*` entra en la caja. 3) `[10, 20, 30]`.

#### R11.7 · ¿Compila? · «La lista de precios» (N2 · C11.7, C09.6)

<!-- rustc: E0308 R11.7 -->
```rust
use std::collections::HashMap;

fn main() {
    let mut precios = HashMap::new();
    precios.insert("estetoscopio", 40);
    precios.insert("silenciador", 30);
    let p: u32 = precios.get("silenciador");
    println!("{p}");
}
```

<!-- error R11.7 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:7:18
  |
7 |     let p: u32 = precios.get("silenciador");
  |            ---   ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u32`, found `Option<&{integer}>`
  |            |
  |            expected due to this
```

**Distractor:** «Compila e imprime 30». **Explicación:** `get` devuelve `Option<&V>`: puede que la clave no exista, y si existe te **presta** el valor. Arreglo: `let p = precios.get("silenciador").copied().unwrap_or(0);` o un `match`. **Pistas.** 1) ¿Qué pasa si la clave no existe? 2) Lee `found Option<&{integer}>`. 3) Abre el `Option`.

#### J11 · Jefe (escritorio) · «El inventario del hotel» (J · C11.*)

<!-- rustc: test-ok J11 -->
```rust
// Solución de referencia del jefe del capítulo 11: el inventario del hotel
use std::collections::HashMap;

fn total_por_ladron(golpes: &[(&str, u32)]) -> HashMap<String, u32> {
    let mut totales = HashMap::new();
    for (apodo, botin) in golpes {
        *totales.entry(apodo.to_string()).or_insert(0) += botin;
    }
    totales
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn sin_golpes() {
        assert!(total_por_ladron(&[]).is_empty());
    }

    #[test]
    fn suma_por_apodo() {
        let golpes = [("Gato", 100), ("Sombra", 50), ("Gato", 25)];
        let t = total_por_ladron(&golpes);
        assert_eq!(t.len(), 2);
        assert_eq!(t["Gato"], 125);
        assert_eq!(t.get("Sombra"), Some(&50));
        assert_eq!(t.get("Tuerto"), None);
    }
}
```

---

### 5.12 Capítulo 12. Manejo de errores

#### R12.1 · ¿Compila? · «La rampa que no lleva a ningún sitio» (N2 · C12.4, C12.5, C12.7)

<!-- rustc: E0277 R12.1 -->
```rust
fn main() {
    let intentos: u32 = "7".parse()?;
    println!("{intentos}");
}
```

<!-- error R12.1 -->
```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:36
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let intentos: u32 = "7".parse()?;
  |                                    ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
```

**Arreglo** (`main` también puede devolver un `Result`):

<!-- rustc: ok R12.1b -->
```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let intentos: u32 = "7".parse()?;
    println!("{intentos}");
    Ok(())
}
```

<!-- salida R12.1b -->
```text
7
```

**Distractor:** «Compila: `?` atrapa el error si lo hay». Tienta a quien conoce `try/catch`. **Explicación:** `?` no atrapa: **devuelve** el error a quien llamó. Si la función devuelve `()`, no hay por dónde devolverlo. (El `help:` real propone `Box<dyn std::error::Error>`, que vale para cualquier error; aquí usamos el tipo concreto para que se entienda mejor.)

**Pistas.** 1) ¿Qué hace `?` con un `Err`? 2) ¿Qué devuelve `main` ahora? 3) `fn main() -> Result<(), ParseIntError>` y `Ok(())` al final.

#### R12.2 · Predecir qué pasa · «Abrir el telegrama a lo bruto» (N2 · C12.3)

<!-- rustc: panic R12.2 -->
```rust
fn main() {
    let texto = "12a4";
    let codigo: u32 = texto.parse().unwrap();
    println!("{codigo}");
}
```

**Respuesta correcta:** compila y entra en pánico al ejecutar.

<!-- panico R12.2 -->
```text
thread 'main' (11476) panicked at src/main.rs:3:37:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Con `expect` el mensaje es tuyo, pero el programa también se detiene:

<!-- rustc: panic R12.2b -->
```rust
fn main() {
    let texto = "12a4";
    let codigo: u32 = texto.parse().expect("El código debe tener solo dígitos");
    println!("{codigo}");
}
```

<!-- panico R12.2b -->
```text
El código debe tener solo dígitos: ParseIntError { kind: InvalidDigit }
```

| Distractor | Por qué tienta |
|------------|----------------|
| Imprime `124` (ignora la letra). | Espera que el programa «haga lo posible». |
| Imprime `12`. | Cree que lee hasta el primer carácter raro. |
| No compila. | Cree que el compilador sabe que `"12a4"` no es un número (no lo comprueba). |

**Explicación.** `unwrap` es abrir el telegrama a lo bruto, sin mirar si trae un error. Es aceptable en pruebas o prototipos, nunca con lo que escribe el jugador: la etapa 06 del juego («entrada a prueba de torpes») existe justo para esto.

**Pistas.** 1) ¿`"12a4"` es un número válido? 2) ¿Qué hace `unwrap` con un `Err`? 3) Pánico.

#### R12.3 · Predecir la salida · «Sumar códigos con cuidado» (N2 · C12.2, C12.4)

<!-- rustc: ok R12.3 -->
```rust
use std::num::ParseIntError;

fn sumar_codigos(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x: u32 = a.parse()?;
    let y: u32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    match sumar_codigos("40", "2") {
        Ok(total) => println!("Total: {total}"),
        Err(e) => println!("Error: {e}"),
    }
    match sumar_codigos("40", "dos") {
        Ok(total) => println!("Total: {total}"),
        Err(e) => println!("Error: {e}"),
    }
}
```

<!-- salida R12.3 -->
```text
Total: 42
Error: invalid digit found in string
```

| Distractor | Por qué tienta |
|------------|----------------|
| `Total: 42` y después el programa se detiene. | Cree que un `Err` siempre detiene el programa. |
| `Total: 42` / `Total: 40` | Cree que `?` ignora el valor erróneo y sigue. |
| El segundo mensaje en español. | Espera que los errores salgan en el idioma del juego; los de la biblioteca estándar salen en inglés. |

**Explicación.** Con `"dos"`, el segundo `?` devuelve el `Err` por el tubo neumático: `sumar_codigos` termina ahí y `main` lo recibe en su `match`. El texto `invalid digit found in string` es el `Display` de `ParseIntError`. En el juego, el Escribano lo traduce; en un programa real, conviene convertirlo en un mensaje propio (jefe J12).

**Pistas.** 1) ¿Qué devuelve `"dos".parse::<u32>()`? 2) ¿Qué hace `?` con eso? 3) La segunda línea empieza por `Error:`.

#### R12.4 · ¿Compila? · «El telegrama no es el mensaje» (N2 · C12.2)

<!-- rustc: E0308 R12.4 -->
```rust
fn main() {
    let intentos: u32 = "7".parse::<u32>();
    println!("{intentos}");
}
```

<!-- error R12.4 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:2:25
  |
2 |     let intentos: u32 = "7".parse::<u32>();
  |                   ---   ^^^^^^^^^^^^^^^^^^ expected `u32`, found `Result<u32, ParseIntError>`
  |                   |
  |                   expected due to this
```

**Distractor:** «Compila: `"7"` es un número válido». Tienta porque razona sobre el valor concreto. **Explicación:** el **tipo** de `parse` es siempre `Result`, porque podría fallar con otros textos. Hay que leer el telegrama (`match`, `?`, `unwrap`...). El `help:` real sugiere `expect`, que está bien para empezar.

**Pistas.** 1) ¿Qué tipo devuelve `parse`? 2) Lee `found Result<...>`. 3) Añade `.expect("...")` o usa `match`.

#### R12.5 · Rellenar el hueco · «De `Option` a `Result`» (N2 · C12.6)

<!-- rustc: skip -->
```rust
fn primer_digito(codigo: &[u8]) -> Result<u8, String> {
    let d = codigo.first().______(String::from("Código vacío"))?;
    Ok(*d)
}
```

**Paleta:** `ok_or` · `unwrap` · `expect` · `or`. **Respuesta correcta:** `ok_or`.

<!-- rustc: ok R12.5 -->
```rust
fn primer_digito(codigo: &[u8]) -> Result<u8, String> {
    let d = codigo.first().ok_or(String::from("Código vacío"))?;
    Ok(*d)
}

fn main() {
    println!("{:?}", primer_digito(&[4, 0, 9]));
    println!("{:?}", primer_digito(&[]));
}
```

<!-- salida R12.5 -->
```text
Ok(4)
Err("Código vacío")
```

| Ficha trampa | Por qué tienta |
|--------------|----------------|
| `expect` | También recibe un mensaje, pero detiene el programa en vez de devolver el error. |
| `unwrap` | Saca el valor, pero entra en pánico con un código vacío. |
| `or` | Existe en `Option`, pero espera otro `Option`, no un error. |

**Explicación.** `first()` devuelve `Option<&u8>`; `ok_or(error)` lo convierte en `Result`: `Some(x)` pasa a `Ok(x)` y `None` a `Err(error)`. Después, `?` ya puede propagarlo.

**Pistas.** 1) ¿Qué devuelve `first()`? 2) Necesitas convertir un `Option` en un `Result`. 3) `ok_or`.

#### R12.6 · Predecir la salida · «Interrogar a cuatro sospechosos» (N2 · C12.2, C12.9)

<!-- rustc: ok R12.6 -->
```rust
fn main() {
    let codigos = ["4092", "-3", "", "99999999999"];
    for c in codigos {
        match c.parse::<u32>() {
            Ok(n) => println!("{c:?} -> {n}"),
            Err(e) => println!("{c:?} -> error: {e}"),
        }
    }
}
```

<!-- salida R12.6 -->
```text
"4092" -> 4092
"-3" -> error: invalid digit found in string
"" -> error: cannot parse integer from empty string
"99999999999" -> error: number too large to fit in target type
```

**Formato del reto:** emparejar cada entrada con su mensaje (T01 con 4 desplegables). **Explicación:** el signo `-` es un «dígito no válido» para un `u32`; el texto vacío y el número demasiado grande tienen su propio motivo. Saber leer estos mensajes en inglés evita horas de búsqueda.

**Pistas.** 1) ¿Puede un `u32` ser negativo? 2) ¿Cuál es el máximo de un `u32`? (4 294 967 295) 3) Solo la primera funciona.

#### R12.7 · ¿Compila? · «El error que no encaja» (N3 · C12.6)

<!-- rustc: E0277 R12.7 -->
```rust
fn leer_intentos(texto: &str) -> Result<u32, String> {
    let n: u32 = texto.trim().parse()?;
    Ok(n)
}

fn main() {
    println!("{:?}", leer_intentos(" 5 "));
}
```

<!-- error R12.7 -->
```text
error[E0277]: `?` couldn't convert the error to `String`
 --> src/main.rs:2:38
  |
1 | fn leer_intentos(texto: &str) -> Result<u32, String> {
  |                                  ------------------- expected `String` because of this
2 |     let n: u32 = texto.trim().parse()?;
  |                               -------^ the trait `From<ParseIntError>` is not implemented for `String`
  |                               |
  |                               this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
  |
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

**Distractor:** «Compila: un error es un error». **Explicación:** la función promete errores de tipo `String`, pero `parse` da `ParseIntError`. `?` intenta convertir uno en otro y no sabe. Arreglo: `texto.trim().parse().map_err(|e| format!("Intentos no válidos: {e}"))?` (la *closure* `|e| ...` se estudia en el capítulo 16; aquí se da hecha).

**Pistas.** 1) ¿Qué tipo de error devuelve `parse`? ¿Y la función? 2) Lee la `note:`. 3) Convierte el error con `map_err`.

#### R12.8 · Opción múltiple · «¿Pánico o `Result`?» (N2 · C12.1, C12.3)

**Enunciado.** Para cada situación, ¿el programa del juego debería entrar en pánico o devolver un `Result`?

| Situación | Respuesta | Por qué |
|-----------|-----------|---------|
| El jugador escribe `"4a9"` como combinación. | `Result` | Es esperable: hay que explicarle el error y dejarle repetir. |
| El archivo del récord no existe la primera vez. | `Result` | Es normal en la primera partida (etapa 13). |
| Una función interna recibe una caja con 0 dígitos, cosa que el propio juego garantiza que nunca pasa. | Pánico (`expect` con un mensaje claro) | Si pasa, es un error de programación: mejor detenerse y verlo. |
| Una prueba automática necesita un valor de ejemplo. | `unwrap` está bien | En pruebas, un pánico es un fallo visible. |
| La red falla al descargar un paquete de retos nuevo. | `Result` | Es un fallo externo y recuperable. |

**Pistas.** 1) ¿Es algo que puede pasar en un uso normal? 2) ¿Quién tiene la culpa: quien usa el programa, el entorno o quien lo programó? 3) Quien lo usa y el entorno: `Result`; quien lo programó: pánico.

#### J12 · Jefe (escritorio) · «El interrogatorio» (J · C12.*)

<!-- rustc: test-ok J12 -->
```rust
// Solución de referencia del jefe del capítulo 12: el interrogatorio
#[derive(Debug, PartialEq)]
enum ErrorCombinacion {
    Longitud { esperada: usize, recibida: usize },
    NoEsDigito(char),
    Repetido(u8),
}

fn leer_combinacion(texto: &str, longitud: usize) -> Result<Vec<u8>, ErrorCombinacion> {
    let mut digitos = Vec::new();
    for c in texto.trim().chars() {
        let d = c.to_digit(10).ok_or(ErrorCombinacion::NoEsDigito(c))? as u8;
        if digitos.contains(&d) {
            return Err(ErrorCombinacion::Repetido(d));
        }
        digitos.push(d);
    }
    if digitos.len() != longitud {
        return Err(ErrorCombinacion::Longitud { esperada: longitud, recibida: digitos.len() });
    }
    Ok(digitos)
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn combinacion_valida() {
        assert_eq!(leer_combinacion(" 409\n", 3), Ok(vec![4, 0, 9]));
    }

    #[test]
    fn letra_infiltrada() {
        assert_eq!(leer_combinacion("4a9", 3), Err(ErrorCombinacion::NoEsDigito('a')));
    }

    #[test]
    fn digito_repetido() {
        assert_eq!(leer_combinacion("449", 3), Err(ErrorCombinacion::Repetido(4)));
    }

    #[test]
    fn longitud_incorrecta() {
        assert_eq!(
            leer_combinacion("40", 3),
            Err(ErrorCombinacion::Longitud { esperada: 3, recibida: 2 })
        );
    }

    #[test]
    fn la_enie_no_es_un_digito() {
        assert_eq!(leer_combinacion("ñ12", 3), Err(ErrorCombinacion::NoEsDigito('ñ')));
    }
}
```

**Extra del Jefe:** implementar `Display` para `ErrorCombinacion` con mensajes en español claros («Has repetido el 4: el código tiene dígitos distintos»), que conecta con el capítulo 13.

---

### 5.13 Capítulo 13. Genéricos y *traits*

#### R13.1 · ¿Compila? · «El molde que no sabe comparar» (N2 · C13.1, C13.3)

<!-- rustc: E0369 R13.1 -->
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

<!-- error R13.1 -->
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

**Arreglo** (siguiendo el `help:`; `PartialOrd` ya está disponible sin `std::cmp::`):

<!-- rustc: ok R13.1b -->
```rust
fn mayor<T: PartialOrd>(lista: &[T]) -> &T {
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
    println!("{}", mayor(&['g', 'a', 't', 'o']));
}
```

<!-- salida R13.1b -->
```text
9
t
```

**Distractor:** «Compila: Rust ve que se llama con números». **Explicación:** el Escribano comprueba el molde **en general**, no solo con los tipos con que lo usas. Dentro del molde solo se puede hacer lo que la restricción promete. Es el ejemplo `largest` del Rust Book.

**Pistas.** 1) ¿Todos los tipos se pueden comparar con `>`? 2) Lee el `help:`. 3) `<T: PartialOrd>`.

#### R13.2 · ¿Compila? · «La insignia incompleta» (N2 · C13.4)

<!-- rustc: E0046 R13.2 -->
```rust
trait Herramienta {
    fn nombre(&self) -> String;
    fn precio(&self) -> u32;
}

struct Ganzua;

impl Herramienta for Ganzua {
    fn nombre(&self) -> String {
        String::from("ganzúa")
    }
}

fn main() {
    println!("{}", Ganzua.nombre());
}
```

<!-- error R13.2 -->
```text
error[E0046]: not all trait items implemented, missing: `precio`
 --> src/main.rs:8:1
  |
3 |     fn precio(&self) -> u32;
  |     ------------------------ `precio` from trait
...
8 | impl Herramienta for Ganzua {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `precio` in implementation
```

**Distractor:** «Compila: `main` no usa `precio`». **Explicación:** implementar un *trait* es una **promesa completa**: o das todos los métodos sin cuerpo por defecto, o no hay insignia. **Pistas.** 1) ¿Cuántos métodos pide el *trait*? 2) ¿Cuántos implementa `Ganzua`? 3) Añade `fn precio(&self) -> u32 { 25 }`.

#### R13.3 · Predecir la salida · «La mochila del gremio» (N2 · C13.5, C13.8)

<!-- rustc: ok R13.3 -->
```rust
trait Herramienta {
    fn nombre(&self) -> String;

    fn describir(&self) -> String {
        format!("Una herramienta: {}", self.nombre())
    }
}

struct Estetoscopio;
struct Silenciador;

impl Herramienta for Estetoscopio {
    fn nombre(&self) -> String {
        String::from("estetoscopio")
    }
}

impl Herramienta for Silenciador {
    fn nombre(&self) -> String {
        String::from("silenciador")
    }

    fn describir(&self) -> String {
        String::from("Shhh...")
    }
}

fn main() {
    let mochila: Vec<Box<dyn Herramienta>> = vec![Box::new(Estetoscopio), Box::new(Silenciador)];
    for h in &mochila {
        println!("{}", h.describir());
    }
}
```

<!-- salida R13.3 -->
```text
Una herramienta: estetoscopio
Shhh...
```

**Distractor:** `Una herramienta: estetoscopio` / `Una herramienta: silenciador` (cree que el método por defecto no se puede sobrescribir). **Explicación:** `Silenciador` da su propia versión de `describir`; `Estetoscopio` usa la que viene con la insignia. `Box<dyn Herramienta>` permite guardar tipos distintos en el mismo `Vec` (como la mochila de la etapa 10).

**Pistas.** 1) ¿Quién tiene su propio `describir`? 2) El estetoscopio usa el de por defecto. 3) La segunda línea es `Shhh...`.

#### R13.4 · Rellenar el hueco · «Contar monedas con estilo» (N2 · C13.7)

<!-- rustc: skip -->
```rust
use std::fmt;

struct Botin(u32);

impl ______ for Botin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        ______(f, "{} monedas", self.0)
    }
}
```

**Respuesta correcta:** `fmt::Display` y `write!`.

<!-- rustc: ok R13.4 -->
```rust
use std::fmt;

struct Botin(u32);

impl fmt::Display for Botin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} monedas", self.0)
    }
}

fn main() {
    let b = Botin(300);
    println!("Botín: {b}");
}
```

<!-- salida R13.4 -->
```text
Botín: 300 monedas
```

**Incorrectas conocidas:** `fmt::Debug` (compila, pero entonces se usa con `{:?}`, y `{b}` daría E0277), `println!` en el segundo hueco (imprime en pantalla en vez de escribir en el formateador). **Explicación:** esto responde por fin al E0277 del capítulo 8: `Display` se escribe a mano porque solo tú sabes cómo quieres presentar tu tipo.

**Pistas.** 1) ¿Qué *trait* usa `{}`? 2) El segundo hueco es una macro que escribe en `f`. 3) `fmt::Display`, `write!`.

#### R13.5 · ¿Compila? · «Una pareja desigual» (N2 · C13.2)

<!-- rustc: E0308 R13.5 -->
```rust
struct Par<T> {
    izquierda: T,
    derecha: T,
}

fn main() {
    let p = Par { izquierda: 4, derecha: 2.5 };
    println!("{} {}", p.izquierda, p.derecha);
}
```

<!-- error R13.5 -->
```text
error[E0308]: mismatched types
 --> src/main.rs:7:42
  |
7 |     let p = Par { izquierda: 4, derecha: 2.5 };
  |                                          ^^^ expected integer, found floating-point number
```

**Distractor:** «Compila: `T` puede ser cualquier tipo». **Explicación:** `T` puede ser cualquier tipo, pero **uno solo** en cada `Par`. Para dos tipos distintos: `struct Par<T, U>`. **Pistas.** 1) ¿Cuántos parámetros de tipo tiene `Par`? 2) `4` y `2.5` son de tipos distintos. 3) `Par<T, U>` o `4.0`.

#### R13.6 · ¿Compila? · «Sin insignia no hay venta» (N2 · C13.6)

<!-- rustc: E0277 R13.6 -->
```rust
trait Herramienta {
    fn nombre(&self) -> String;
}

struct Linterna;

impl Herramienta for Linterna {
    fn nombre(&self) -> String {
        String::from("linterna")
    }
}

fn anunciar(h: &impl Herramienta) {
    println!("El Tuerto vende: {}", h.nombre());
}

fn anunciar_generico<T: Herramienta>(h: &T) {
    println!("El Tuerto vende: {}", h.nombre());
}

fn main() {
    anunciar(&Linterna);
    anunciar_generico(&Linterna);
    anunciar(&42);
}
```

<!-- error R13.6 -->
```text
error[E0277]: the trait bound `{integer}: Herramienta` is not satisfied
  --> src/main.rs:24:14
   |
24 |     anunciar(&42);
   |     -------- ^^^ the trait `Herramienta` is not implemented for `{integer}`
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `Herramienta` is implemented for `Linterna`
```

**Pregunta extra:** ¿qué diferencia hay entre `anunciar` y `anunciar_generico`? **Respuesta:** ninguna en este uso: `&impl Herramienta` es una forma corta de `<T: Herramienta>(h: &T)`. **Pistas.** 1) ¿El número 42 tiene la insignia `Herramienta`? 2) Línea 24. 3) Quita esa línea o implementa el *trait* para otro tipo.

#### R13.7 · Predecir la salida · «Derivar lo que se puede derivar» (N1 · C13.7)

<!-- rustc: ok R13.7 -->
```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum TipoCaja {
    Hucha,
    Banco,
}

fn main() {
    let a = TipoCaja::Hucha;
    let b = a;
    println!("{:?} {:?} {}", a, b, a == TipoCaja::Banco);
}
```

<!-- salida R13.7 -->
```text
Hucha Hucha false
```

**Distractor:** «No compila: `a` se movió a `b`». **Explicación:** con `#[derive(Clone, Copy)]` el *enum* pasa a ser `Copy` (como los enteros del capítulo 5); `PartialEq` permite `==` y `Debug` permite `{:?}`. Es lo que usa `TipoCaja` en la etapa 08. **Pistas.** 1) ¿Qué hace `Copy`? 2) ¿Qué permite `PartialEq`? 3) `Hucha Hucha false`.

#### J13 · Jefe (escritorio) · «El gremio de herramientas» (J · C13.*)

<!-- rustc: test-ok J13 -->
```rust
// Solución de referencia del jefe del capítulo 13: el gremio de herramientas
struct Caja {
    codigo: Vec<u8>,
    intentos: u32,
}

trait Herramienta {
    fn tecla(&self) -> char;
    fn usar(&self, caja: &mut Caja) -> String;
    fn precio(&self) -> u32 {
        50
    }
}

struct Estetoscopio;
struct Silenciador;
struct RayosX;

impl Herramienta for Estetoscopio {
    fn tecla(&self) -> char {
        'e'
    }
    fn usar(&self, caja: &mut Caja) -> String {
        format!("El primer dígito es {}", caja.codigo[0])
    }
    fn precio(&self) -> u32 {
        40
    }
}

impl Herramienta for Silenciador {
    fn tecla(&self) -> char {
        's'
    }
    fn usar(&self, caja: &mut Caja) -> String {
        caja.intentos += 3;
        format!("Ahora tienes {} intentos", caja.intentos)
    }
}

impl Herramienta for RayosX {
    fn tecla(&self) -> char {
        'r'
    }
    fn usar(&self, caja: &mut Caja) -> String {
        let mut ausentes = Vec::new();
        for d in 0..10 {
            if !caja.codigo.contains(&d) && ausentes.len() < 3 {
                ausentes.push(d.to_string());
            }
        }
        format!("No están: {}", ausentes.join(", "))
    }
    fn precio(&self) -> u32 {
        70
    }
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    fn caja() -> Caja {
        Caja { codigo: vec![0, 1, 4], intentos: 5 }
    }

    #[test]
    fn rayos_x_dice_tres_ausentes() {
        assert_eq!(RayosX.usar(&mut caja()), "No están: 2, 3, 5");
    }

    #[test]
    fn precio_por_defecto() {
        assert_eq!(Silenciador.precio(), 50);
        assert_eq!(RayosX.precio(), 70);
    }

    #[test]
    fn la_mochila_usa_la_herramienta_de_la_tecla() {
        let mochila: Vec<Box<dyn Herramienta>> =
            vec![Box::new(Estetoscopio), Box::new(Silenciador), Box::new(RayosX)];
        let mut c = caja();
        let mut mensaje = String::new();
        for h in &mochila {
            if h.tecla() == 's' {
                mensaje = h.usar(&mut c);
            }
        }
        assert_eq!(mensaje, "Ahora tienes 8 intentos");
        assert_eq!(c.intentos, 8);
    }
}
```

---

### 5.14 Capítulo 14. *Lifetimes*

#### R14.1 · ¿Compila? · «¿De quién es el resultado?» (N2 · C14.3)

<!-- rustc: E0106 R14.1 -->
```rust
fn mas_largo(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    println!("{}", mas_largo("túnel", "ventana"));
}
```

<!-- error R14.1 -->
```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:35
  |
1 | fn mas_largo(a: &str, b: &str) -> &str {
  |                 ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
  |             ++++     ++          ++          ++
```

**Distractor:** «Compila: las dos entradas son literales y viven siempre». Tienta porque es verdad en esta llamada, pero el Escribano revisa la **firma**, no la llamada. **Explicación:** la salida es un préstamo de `a` **o** de `b`; la firma debe decir de cuál dura. `'a` significa «la salida vive como mucho lo que viva la más corta de las dos».

**Pistas.** 1) ¿De dónde sale la referencia devuelta? 2) Lee el `help` de la primera nota. 3) Aplica el `help:` con `'a`.

#### R14.2 · ¿Compila? · «La nota que se quemó» (N2 · C14.2)

<!-- rustc: E0597 R14.2 -->
```rust
fn main() {
    let pista;
    {
        let nota = String::from("la combinación empieza por 4");
        pista = &nota;
    }
    println!("{pista}");
}
```

<!-- error R14.2 -->
```text
error[E0597]: `nota` does not live long enough
 --> src/main.rs:5:17
  |
4 |         let nota = String::from("la combinación empieza por 4");
  |             ---- binding `nota` declared here
5 |         pista = &nota;
  |                 ^^^^^ borrowed value does not live long enough
6 |     }
  |     - `nota` dropped here while still borrowed
7 |     println!("{pista}");
  |                ----- borrow later used here
```

**Explicación.** Cintas de tiempo: la de `nota` termina en la línea 6; la del préstamo `pista` llega hasta la 7. Sobresale una línea. Las tres anotaciones de la ficha son exactamente las tres marcas de la lámina: dónde nace, dónde muere y dónde se usa tarde. **Pistas.** 1) ¿Dónde se libera `nota`? 2) ¿Dónde se usa `pista`? 3) Mueve el `println!` dentro del bloque o haz que `pista` sea un `String`.

#### R14.3 · ¿Compila? · «Elegir dentro del bloque» (N3 · C14.3)

<!-- rustc: ok R14.3 -->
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

**Respuesta correcta:** compila e imprime:

<!-- salida R14.3 -->
```text
túnel bajo el banco
```

**Explicación.** `elegido` se usa **dentro** del bloque donde viven las dos entradas: cabe en la intersección. Siempre va seguido de R14.4.

#### R14.4 · ¿Compila? · «Elegir fuera del bloque» (N3 · C14.1, C14.3)

<!-- rustc: E0597 R14.4 -->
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

<!-- error R14.4 -->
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

**Distractor principal:** «Compila: `elegido` será `plano`, que es el más largo y vive hasta el final». Es **el** distractor de este capítulo: razona sobre el valor que se elegirá al ejecutar. **Explicación:** el Escribano no ejecuta nada; por la firma, `elegido` podría ser `rumor`, y `'a` es la vida de la más corta. La anotación **no** alarga la vida de `rumor`: solo describe la relación.

**Pistas.** 1) ¿Qué dice `'a` sobre la vida del resultado? 2) ¿Hasta dónde vive `rumor`? 3) `elegido` se usa fuera: E0597.

#### R14.5 · Arreglar el error · «El chivatazo» (N2 · C14.5)

<!-- rustc: E0106 R14.5 -->
```rust
struct Chivatazo {
    texto: &str,
}

fn main() {
    let t = String::from("la caja está en el sótano");
    let c = Chivatazo { texto: &t };
    println!("{}", c.texto);
}
```

<!-- error R14.5 -->
```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:12
  |
2 |     texto: &str,
  |            ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct Chivatazo<'a> {
2 ~     texto: &'a str,
  |
```

**Arreglo y uso** (con un método que devuelve un trozo del texto prestado):

<!-- rustc: ok R14.5b -->
```rust
struct Chivatazo<'a> {
    texto: &'a str,
}

impl<'a> Chivatazo<'a> {
    fn primera_palabra(&self) -> &'a str {
        self.texto.split(' ').next().unwrap_or("")
    }
}

fn main() {
    let t = String::from("sótano segunda puerta");
    let c = Chivatazo { texto: &t };
    println!("{}", c.primera_palabra());
}
```

<!-- salida R14.5b -->
```text
sótano
```

**Explicación.** Un `struct` que guarda una referencia no puede vivir más que el texto al que apunta; `<'a>` deja escrita esa relación. **Alternativa** que el Jefe comenta: `texto: String`, que evita los *lifetimes* a cambio de copiar el texto. Para quien empieza, es una opción perfectamente válida.

#### R14.6 · ¿Compila? · «La pista inventada» (N2 · C14.7)

<!-- rustc: E0515 R14.6 -->
```rust
fn pista_falsa<'a>(_real: &'a str) -> &'a str {
    let falsa = String::from("el código es 0000");
    &falsa
}

fn main() {
    println!("{}", pista_falsa("4092"));
}
```

<!-- error R14.6 -->
```text
error[E0515]: cannot return reference to local variable `falsa`
 --> src/main.rs:3:5
  |
3 |     &falsa
  |     ^^^^^^ returns a reference to data owned by the current function
```

**Distractor:** «Compila: la firma ya tiene `'a`». **Explicación:** ninguna anotación hace que `falsa` sobreviva a la función. La solución es devolver la propiedad: `-> String` y `falsa` sin `&`. **Pistas.** 1) ¿Quién es el dueño de `falsa`? 2) ¿Cuándo se libera? 3) Devuelve `String`.

#### R14.7 · Opción múltiple · «Los tres sellos del Escribano» (N3 · C14.4)

**Enunciado.** ¿Cuáles de estas firmas compilan **sin** escribir *lifetimes*?

| Firma | ¿Compila sin anotar? | Regla de elisión |
|-------|----------------------|------------------|
| `fn primera(s: &str) -> &str` | Sí | Regla 2: una sola entrada con referencia; la salida usa su vida. |
| `fn elegir(a: &str, b: &str) -> &str` | No (E0106, R14.1) | Dos entradas: no se sabe de cuál sale. |
| `fn nombre(&self, otro: &str) -> &str` | Sí | Regla 3: con `&self`, la salida usa la vida de `self`. |
| `fn crear() -> &str` | No (E0106) | Ninguna entrada de la que tomar prestado. |

Ejemplo verificado de la primera firma:

<!-- rustc: ok R14.7 -->
```rust
fn primera(s: &str) -> &str {
    &s[..1]
}

fn main() {
    let codigo = String::from("4092");
    println!("{}", primera(&codigo));
}
```

<!-- salida R14.7 -->
```text
4
```

**Pistas.** 1) Cuenta las entradas con referencia. 2) ¿Hay `&self`? 3) Primera y tercera.

#### R14.8 · Arreglar el error · «Cuando el `help:` se queda corto» (N3 · C14.4, C00.9)

**Enunciado.** La tercera regla de elisión tiene una trampa. Este método no compila:

<!-- rustc: error R14.8 -->
```rust
struct Ladron {
    apodo: String,
}

impl Ladron {
    fn presentarse(&self, saludo: &str) -> &str {
        if saludo.is_empty() { &self.apodo } else { saludo }
    }
}

fn main() {
    let l = Ladron { apodo: String::from("La Sombra") };
    println!("{}", l.presentarse(""));
}
```

<!-- error R14.8 -->
```text
error: lifetime may not live long enough
 --> src/main.rs:7:53
  |
6 |     fn presentarse(&self, saludo: &str) -> &str {
  |                    -              - let's call the lifetime of this reference `'1`
  |                    |
  |                    let's call the lifetime of this reference `'2`
7 |         if saludo.is_empty() { &self.apodo } else { saludo }
  |                                                     ^^^^^^ method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`
  |
help: consider introducing a named lifetime parameter and update trait if needed
  |
6 |     fn presentarse<'a>(&self, saludo: &'a str) -> &'a str {
  |                   ++++                 ++          ++
```

**Si se aplica ese `help:` tal cual**, aparece un error nuevo (verificado):

<!-- rustc: error R14.8b -->
```rust
struct Ladron {
    apodo: String,
}

impl Ladron {
    fn presentarse<'a>(&self, saludo: &'a str) -> &'a str {
        if saludo.is_empty() { &self.apodo } else { saludo }
    }
}

fn main() {
    let l = Ladron { apodo: String::from("La Sombra") };
    println!("{}", l.presentarse(""));
}
```

<!-- error R14.8b -->
```text
error: lifetime may not live long enough
help: consider reusing a named lifetime parameter and update trait if needed
  |
6 |     fn presentarse<'a>(&'a self, saludo: &'a str) -> &'a str {
  |                         ++
```

**Arreglo correcto:** la salida puede venir de `self` **o** de `saludo`, así que ambos llevan `'a`:

<!-- rustc: ok R14.8c -->
```rust
struct Ladron {
    apodo: String,
}

impl Ladron {
    fn presentarse<'a>(&'a self, saludo: &'a str) -> &'a str {
        if saludo.is_empty() { &self.apodo } else { saludo }
    }
}

fn main() {
    let l = Ladron { apodo: String::from("La Sombra") };
    println!("{}", l.presentarse(""));
}
```

<!-- salida R14.8c -->
```text
La Sombra
```

**Lo que enseña:** el `help:` es una **sugerencia**, no un oráculo; aplicarlo y recompilar es una estrategia válida, y el Escribano va afinando. La razón de fondo: la regla 3 asume que la salida viene de `self`, y aquí no siempre es así. **Pistas.** 1) ¿De dónde puede salir la referencia devuelta? 2) Las dos entradas deben compartir `'a`. 3) `&'a self, saludo: &'a str`.

#### J14 · Jefe (escritorio) · «El archivista» (J · C14.*)

<!-- rustc: test-ok J14 -->
```rust
// Solución de referencia del jefe del capítulo 14: el archivista
fn buscar<'a>(palabra: &str, contenido: &'a str) -> Vec<&'a str> {
    let mut resultados = Vec::new();
    for linea in contenido.lines() {
        if linea.contains(palabra) {
            resultados.push(linea);
        }
    }
    resultados
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    const RADIO: &str = "\
Patrulla 7: todo tranquilo en el puerto.
Central: alarma en el Banco Central.
Patrulla 3: vamos hacia el banco.";

    #[test]
    fn una_coincidencia() {
        assert_eq!(buscar("alarma", RADIO), vec!["Central: alarma en el Banco Central."]);
    }

    #[test]
    fn distingue_mayusculas() {
        assert_eq!(buscar("banco", RADIO), vec!["Patrulla 3: vamos hacia el banco."]);
    }

    #[test]
    fn sin_coincidencias() {
        assert!(buscar("helicóptero", RADIO).is_empty());
    }
}
```

**Por qué `'a` va solo en `contenido`:** las líneas devueltas son trozos de `contenido`, no de `palabra`. Es la misma función `search` del proyecto *minigrep* del Rust Book (cap. 12) y la base del proyecto final.

---

### 5.15 Capítulo 15. Pruebas automáticas

#### R15.1 · Predecir el resultado de las pruebas · «Una luz roja» (N2 · C15.1 a C15.3)

<!-- rustc: test-fail R15.1 -->
```rust
fn bonus(intentos_sobrantes: u32) -> u32 {
    intentos_sobrantes * 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonus_con_tres_intentos() {
        assert_eq!(bonus(3), 30);
    }

    #[test]
    fn bonus_sin_intentos() {
        assert_eq!(bonus(0), 10);
    }
}
```

**Respuesta correcta:** una prueba pasa y otra falla; la que falla muestra:

<!-- panico R15.1 -->
```text
assertion `left == right` failed
  left: 0
 right: 10
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

**Pregunta de seguimiento:** ¿dónde está el error, en la función o en la prueba? **Respuesta:** en la **prueba** (0 intentos × 10 = 0, no 10). Una prueba fallida dice que función y prueba no están de acuerdo; hay que decidir cuál de las dos está mal.

| Distractor | Por qué tienta |
|------------|----------------|
| Pasan las dos. | No calcula `0 * 10`. |
| `left: 10`, `right: 0` | Cree que `left` es siempre «lo esperado». Son solo el primer y el segundo argumento. |
| La segunda ni se ejecuta porque la primera va antes. | Cree que las pruebas van en orden y se detienen. |

**Pistas.** 1) Calcula `bonus(0)`. 2) ¿Qué argumento es `left`? 3) La prueba espera 10, la función da 0.

#### R15.2 · ¿Compila? · «Comparar sin saber comparar» (N2 · C15.9)

<!-- rustc: test-E0369,E0277 R15.2 -->
```rust
enum Pista {
    Exacto,
    Desplazado,
    Ausente,
}

fn pista(secreto: u8, intento: u8) -> Pista {
    if secreto == intento { Pista::Exacto } else { Pista::Ausente }
}

#[test]
fn acierto_exacto() {
    assert_eq!(pista(4, 4), Pista::Exacto);
}
```

<!-- error R15.2 -->
```text
error[E0369]: binary operation `==` cannot be applied to type `Pista`
note: an implementation of `PartialEq` might be missing for `Pista`
help: consider annotating `Pista` with `#[derive(PartialEq)]`
error[E0277]: `Pista` doesn't implement `Debug`
help: consider annotating `Pista` with `#[derive(Debug)]`
```

**Explicación.** `assert_eq!` necesita **comparar** (`PartialEq`) y, si falla, **mostrar** los dos valores (`Debug`). Arreglo: `#[derive(Debug, PartialEq)]` sobre el *enum*. (Se compila con `cargo test`; con `cargo build` la prueba ni se compila.)

**Pistas.** 1) ¿Qué hace `assert_eq!` con los dos valores? 2) Lee los dos `help:`. 3) `#[derive(Debug, PartialEq)]`.

#### R15.3 · Predecir el resultado de las pruebas · «La alarma con el mensaje justo» (N3 · C15.4)

<!-- rustc: test-fail R15.3 -->
```rust
fn repartir(botin: u32, ladrones: u32) -> u32 {
    if ladrones == 0 {
        panic!("No se puede repartir entre cero ladrones");
    }
    botin / ladrones
}

#[test]
#[should_panic(expected = "cero ladrones")]
fn repartir_entre_nadie() {
    repartir(100, 0);
}

#[test]
#[should_panic(expected = "cero ladrón")]
fn repartir_entre_nadie_mal_escrito() {
    repartir(100, 0);
}
```

**Respuesta correcta:** la primera pasa (el mensaje **contiene** «cero ladrones»); la segunda falla:

<!-- panico R15.3 -->
```text
note: panic did not contain expected string
      panic message: "No se puede repartir entre cero ladrones"
 expected substring: "cero ladrón"
```

**Distractores:** «Fallan las dos: el mensaje no coincide entero» (cree que `expected` exige el mensaje completo); «Pasan las dos: las dos entran en pánico» (cree que `expected` es decorativo). **Pistas.** 1) ¿`expected` compara el mensaje entero o un trozo? 2) ¿«cero ladrón» aparece tal cual en el mensaje? 3) No: «ladrones» no contiene «ladrón» con tilde.

#### R15.4 · Encontrar el *bug* · «El vigilante que se ve a sí mismo» (N3 · C15.3, C04.6)

**Enunciado.** La prueba `codigo_sin_repetidos` falla. Toca la línea culpable y arréglala.

<!-- rustc: test-fail R15.4 -->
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

<!-- panico R15.4 -->
```text
assertion failed: digitos_distintos(&[1, 2, 3])
```

**Respuesta correcta:** línea 3. Cuando `i == j`, compara un dígito consigo mismo y siempre encuentra «repetido». Arreglo: `for j in (i + 1)..codigo.len() {`.

<!-- rustc: test-ok R15.4b -->
```rust
fn digitos_distintos(codigo: &[u8]) -> bool {
    for i in 0..codigo.len() {
        for j in (i + 1)..codigo.len() {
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

**Lo que enseña:** la prueba con repetidos **pasaba** aunque la función estaba mal. Una sola prueba no basta; hacen falta casos que deban dar `true` y casos que deban dar `false`. **Pistas.** 1) Prueba a mano con `i = 0`, `j = 0`. 2) El problema está en el bucle de dentro. 3) `j` debe empezar en `i + 1`.

#### R15.5 · ¿Compila? · «El ensayo sin planos» (N2 · C15.6)

<!-- rustc: test-E0425 R15.5 -->
```rust
fn bonus(intentos_sobrantes: u32) -> u32 {
    intentos_sobrantes * 10
}

#[cfg(test)]
mod tests {
    #[test]
    fn bonus_con_tres_intentos() {
        assert_eq!(bonus(3), 30);
    }
}
```

<!-- error R15.5 -->
```text
error[E0425]: cannot find function `bonus` in this scope
 --> src/main.rs:9:20
  |
9 |         assert_eq!(bonus(3), 30);
  |                    ^^^^^ not found in this scope
  |
help: consider importing this function
  |
7 +     use crate::bonus;
  |
```

**Explicación.** `mod tests` es un módulo hijo (capítulo 10): para ver lo de fuera hay que traerlo. La convención es `use super::*;` (todo lo del padre). **Pistas.** 1) ¿`tests` es un módulo? 2) ¿Qué falta al principio de `mod tests`? 3) `use super::*;`.

#### R15.6 · Predecir el resultado · «Pruebas que usan `?`» (N2 · C15.5)

<!-- rustc: test-ok R15.6 -->
```rust
fn parte(botin: u32, ladrones: u32) -> Result<u32, String> {
    if ladrones == 0 {
        return Err(String::from("no hay ladrones"));
    }
    Ok(botin / ladrones)
}

#[test]
fn reparto_justo() -> Result<(), String> {
    let p = parte(300, 3)?;
    assert_eq!(p, 100, "cada ladrón debería llevarse 100");
    Ok(())
}
```

**Respuesta correcta:** la prueba pasa. **Explicación:** una prueba puede devolver `Result`; si un `?` encuentra un `Err`, la prueba falla mostrando ese error. El tercer argumento de `assert_eq!` es un **mensaje propio** que se muestra si falla. **Pregunta extra:** ¿y con `parte(300, 0)`? Falla con `Error: "no hay ladrones"`.

#### J15 · Jefe (escritorio) · «Las chapuzas del Palanca» (J · C15.*)

**Enunciado.** Escribe pruebas para `repartir`, que devuelve `(parte, sobra)` y entra en pánico si no hay ladrones. Tus pruebas deben **pasar** con la versión buena y **fallar** con las tres chapuzas del Palanca. Solución de referencia (las pruebas del jugador):

<!-- rustc: test-ok J15 -->
```rust
// Jefe del capítulo 15, variante: orig
fn repartir(botin: u32, ladrones: u32) -> (u32, u32) {
    if ladrones == 0 {
        panic!("No se puede repartir entre cero ladrones");
    }
    (botin / ladrones, botin % ladrones)
}

#[cfg(test)]
mod pruebas_del_jugador {
    use super::*;

    #[test]
    fn reparto_con_resto() {
        assert_eq!(repartir(10, 3), (3, 1));
    }

    #[test]
    fn reparto_exacto() {
        assert_eq!(repartir(9, 3), (3, 0));
    }

    #[test]
    #[should_panic(expected = "cero ladrones")]
    fn nadie_con_quien_repartir() {
        repartir(100, 0);
    }
}
```

<details>
<summary>Las tres chapuzas del Palanca (verificadas: cada una hace fallar al menos una prueba)</summary>

Chapuza 1: se olvida de lo que sobra (lo descubre `reparto_con_resto`):

<!-- rustc: test-fail J15m1 -->
```rust
fn repartir(botin: u32, ladrones: u32) -> (u32, u32) {
    if ladrones == 0 {
        panic!("No se puede repartir entre cero ladrones");
    }
    (botin / ladrones, 0) // mutante 1: se olvida de lo que sobra
}

#[cfg(test)]
mod pruebas_del_jugador {
    use super::*;

    #[test]
    fn reparto_con_resto() {
        assert_eq!(repartir(10, 3), (3, 1));
    }

    #[test]
    fn reparto_exacto() {
        assert_eq!(repartir(9, 3), (3, 0));
    }

    #[test]
    #[should_panic(expected = "cero ladrones")]
    fn nadie_con_quien_repartir() {
        repartir(100, 0);
    }
}
```

Chapuza 2: cuenta al Jefe como un ladrón más (lo descubren las dos pruebas de reparto):

<!-- rustc: test-fail J15m2 -->
```rust
fn repartir(botin: u32, ladrones: u32) -> (u32, u32) {
    if ladrones == 0 {
        panic!("No se puede repartir entre cero ladrones");
    }
    (botin / (ladrones + 1), botin % (ladrones + 1)) // mutante 2: cuenta al jefe
}

#[cfg(test)]
mod pruebas_del_jugador {
    use super::*;

    #[test]
    fn reparto_con_resto() {
        assert_eq!(repartir(10, 3), (3, 1));
    }

    #[test]
    fn reparto_exacto() {
        assert_eq!(repartir(9, 3), (3, 0));
    }

    #[test]
    #[should_panic(expected = "cero ladrones")]
    fn nadie_con_quien_repartir() {
        repartir(100, 0);
    }
}
```

Chapuza 3: no comprueba el cero. Es la más astuta: **también** entra en pánico (divide entre cero), así que un `#[should_panic]` sin `expected` no la descubriría. Solo la descubre comprobar el mensaje:

<!-- rustc: test-fail J15m3 -->
```rust
fn repartir(botin: u32, ladrones: u32) -> (u32, u32) {
    if ladrones == 0 {
        // mutante 3: se olvida de comprobar el cero
    }
    (botin / ladrones, botin % ladrones)
}

#[cfg(test)]
mod pruebas_del_jugador {
    use super::*;

    #[test]
    fn reparto_con_resto() {
        assert_eq!(repartir(10, 3), (3, 1));
    }

    #[test]
    fn reparto_exacto() {
        assert_eq!(repartir(9, 3), (3, 0));
    }

    #[test]
    #[should_panic(expected = "cero ladrones")]
    fn nadie_con_quien_repartir() {
        repartir(100, 0);
    }
}
```

<!-- panico J15m3 -->
```text
attempt to divide by zero
note: panic did not contain expected string
```

</details>

---

### 5.16 Capítulo 16. *Closures* e iteradores

#### R16.1 · Predecir la salida · «La cinta sin carro» (N2 · C16.7)

<!-- rustc: ok R16.1 -->
```rust
fn main() {
    let cajas = vec![1, 2, 3];
    let _botines = cajas.iter().map(|c| {
        println!("Abriendo caja {c}");
        c * 100
    });
    println!("Fin de la noche");
}
```

<!-- salida R16.1 -->
```text
Fin de la noche
```

**Distractor:** las tres líneas «Abriendo caja...» y después «Fin de la noche». Tienta porque `map` «parece» un bucle. **Explicación:** los iteradores son **perezosos**: `map` solo prepara la estación; sin nadie que recoja al final (`collect`, `sum`, `for`...), la cinta no se mueve. Sin el `let _botines =`, el Escribano lo avisa (verificado): `` warning: unused `Map` that must be used `` con la nota `iterators are lazy and do nothing unless consumed`.

**Pistas.** 1) ¿Quién «tira» de la cinta? 2) ¿Hay `collect`, `sum` o `for`? 3) Solo una línea.

#### R16.2 · Predecir la salida · «El guardia y la estación» (N2 · C16.5, C16.6)

<!-- rustc: ok R16.2 -->
```rust
fn main() {
    let botines = vec![120, 40, 300, 15, 90];
    let total: u32 = botines
        .into_iter()
        .filter(|b| *b >= 50)
        .map(|b| b / 10)
        .sum();
    println!("{total}");
}
```

<!-- salida R16.2 -->
```text
51
```

**Distractores:** `56` (no filtra el 40 ni el 15: 12 + 4 + 30 + 1 + 9); `510` (filtra bien pero se olvida de dividir: 120 + 300 + 90). **Explicación:** pasan 120, 300 y 90; divididos entre 10: 12 + 30 + 9 = 51. El `*b` del `filter` aparece porque `filter` mira cada lata con un **pase de visita** (`&u32`). **Pistas.** 1) ¿Qué latas deja pasar la operaria? 2) Divide cada una entre 10. 3) 12 + 30 + 9.

#### R16.3 · ¿Compila? · «¿En qué lo meto?» (N2 · C16.8)

<!-- rustc: E0283 R16.3 -->
```rust
fn main() {
    let codigo = "4092";
    let digitos = codigo.chars().map(|c| c.to_digit(10).unwrap()).collect();
    println!("{digitos:?}");
}
```

<!-- error R16.3 -->
```text
error[E0283]: type annotations needed
 --> src/main.rs:3:9
  |
3 |     let digitos = codigo.chars().map(|c| c.to_digit(10).unwrap()).collect();
  |         ^^^^^^^                                                   ------- type must be known at this point
  |
  = note: the type must implement `FromIterator<u32>`
help: consider giving `digitos` an explicit type
  |
3 |     let digitos: Vec<_> = codigo.chars().map(|c| c.to_digit(10).unwrap()).collect();
  |                ++++++++
```

**Arreglo:**

<!-- rustc: ok R16.3b -->
```rust
fn main() {
    let codigo = "4092";
    let digitos: Vec<u32> = codigo.chars().map(|c| c.to_digit(10).unwrap()).collect();
    println!("{digitos:?}");
}
```

<!-- salida R16.3b -->
```text
[4, 0, 9, 2]
```

**Explicación.** `collect` puede llenar muchos tipos de carro (`Vec`, `String`, `HashMap`...); hay que decirle cuál. **Pistas.** 1) ¿Qué tipo tendrá `digitos`? 2) Lee el `help:`. 3) `: Vec<u32>`.

#### R16.4 · ¿Compila? · «El disparador de alarmas» (N2 · C16.1, C16.2)

<!-- rustc: E0596 R16.4 -->
```rust
fn main() {
    let mut alarmas = 0;
    let disparar = || alarmas += 1;
    disparar();
    disparar();
    println!("{alarmas}");
}
```

<!-- error R16.4 -->
```text
error[E0596]: cannot borrow `disparar` as mutable, as it is not declared as mutable
 --> src/main.rs:3:9
  |
3 |     let disparar = || alarmas += 1;
  |         ^^^^^^^^      ------- calling `disparar` requires mutable binding due to mutable borrow of `alarmas`
  |         |
  |         not mutable
help: consider changing this to be mutable
  |
3 |     let mut disparar = || alarmas += 1;
  |         +++
```

**Explicación.** La *closure* se lleva una **llave de escritura** a `alarmas` (es `FnMut`); para usarla, ella misma debe ser `mut`. Con `let mut disparar`, imprime `2`. **Pistas.** 1) ¿La *closure* cambia algo de fuera? 2) Lee `requires mutable binding`. 3) `let mut disparar`.

#### R16.5 · Predecir la salida · «Lata a lata» (N3 · C16.7)

<!-- rustc: ok R16.5 -->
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

<!-- salida R16.5 -->
```text
map 1
filter 10
map 2
filter 20
map 3
filter 30
total 50
```

**Distractor principal:** `map 1`, `map 2`, `map 3`, `filter 10`, `filter 20`, `filter 30`, `total 50`. Tienta porque así lo haría alguien a mano (primero todo un paso, luego el otro). **Explicación:** cada lata recorre **toda** la cinta antes de que entre la siguiente. Es más eficiente (no hace falta guardar resultados intermedios) y explica por qué los iteradores de Rust son tan rápidos como un bucle `for` (Rust Book 13.4).

**Pistas.** 1) ¿Cuándo entra la segunda lata en la cinta? 2) Sigue al `1` por todas las estaciones. 3) Alternan `map` y `filter`.

#### R16.6 · Predecir la salida · «La cerradura en una línea» (N3 · C16.5, C16.6)

<!-- rustc: ok R16.6 -->
```rust
fn main() {
    let secreto = [4, 0, 9];
    let intento = [4, 9, 1];
    let pistas: String = secreto
        .iter()
        .zip(intento.iter())
        .map(|(s, i)| {
            if s == i {
                '#'
            } else if secreto.contains(i) {
                '~'
            } else {
                '.'
            }
        })
        .collect();
    println!("{pistas}");
}
```

<!-- salida R16.6 -->
```text
#~.
```

**Contexto:** ¡es la regla de las pistas del juego original (`#`, `~`, `.`)! **Explicación:** `zip` empareja posición a posición: (4,4) da `#`; (0,9): el 9 está en el secreto, `~`; (9,1): el 1 no está, `.`. `collect` en un `String` junta los `char`. **Pistas.** 1) ¿Qué parejas forma `zip`? 2) Evalúa cada pareja con las tres reglas. 3) `#~.`.

#### R16.7 · ¿Compila? · «La cinta que se lleva las latas» (N2 · C16.4)

<!-- rustc: E0382 R16.7 -->
```rust
fn main() {
    let golpes = vec![String::from("Hucha"), String::from("Banco")];
    for g in golpes {
        println!("Golpe: {g}");
    }
    println!("Total: {}", golpes.len());
}
```

<!-- error R16.7 -->
```text
error[E0382]: borrow of moved value: `golpes`
 --> src/main.rs:6:27
  |
2 |     let golpes = vec![String::from("Hucha"), String::from("Banco")];
  |         ------ move occurs because `golpes` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     for g in golpes {
  |              ------ `golpes` moved due to this implicit call to `.into_iter()`
...
6 |     println!("Total: {}", golpes.len());
  |                           ^^^^^^ value borrowed here after move
  |
help: consider iterating over a slice of the `Vec<String>`'s content to avoid moving into the `for` loop
  |
3 |     for g in &golpes {
  |              +
```

**Explicación.** `for g in golpes` llama a `into_iter()` por dentro: el bucle **se lleva** las latas (entrega las llaves). `for g in &golpes` las presta. **Pistas.** 1) ¿Qué hace `for` con el vector? 2) Lee `implicit call to .into_iter()`. 3) `&golpes`.

#### R16.8 · Rellenar el hueco · «Contar los aciertos» (N2 · C16.5, C16.6)

<!-- rustc: skip -->
```rust
fn aciertos(pistas: &str) -> usize {
    pistas.chars().______(|c| *c == '#').______()
}
```

**Respuesta correcta:** `filter` y `count`.

<!-- rustc: ok R16.8 -->
```rust
fn aciertos(pistas: &str) -> usize {
    pistas.chars().filter(|c| *c == '#').count()
}

fn main() {
    println!("{}", aciertos("#~.#"));
}
```

<!-- salida R16.8 -->
```text
2
```

**Incorrectas conocidas:** `map` en el primer hueco (transformaría cada carácter en `true`/`false`, y `count` contaría 4); `sum` en el segundo (no se pueden sumar caracteres). **Pistas.** 1) Primero hay que quedarse con algunos caracteres. 2) Después, contarlos. 3) `filter`, `count`.

#### R16.9 · Predecir la salida · «La comisión del Jefe» (N2 · C16.1)

<!-- rustc: ok R16.9 -->
```rust
fn main() {
    let comision = 10;
    let neto = |botin: u32| botin - botin * comision / 100;
    println!("{} {}", neto(500), neto(90));
}
```

<!-- salida R16.9 -->
```text
450 81
```

**Explicación.** La *closure* **captura** `comision` del entorno (una función normal `fn` no podría). 500 − 50 = 450; 90 − 9 = 81. **Pistas.** 1) ¿De dónde sale `comision` dentro de la *closure*? 2) Calcula el 10 % de cada botín. 3) `450 81`.

#### R16.10 · Predecir la salida · «El ranking del hampa» (N2 · C16.9)

<!-- rustc: ok R16.10 -->
```rust
fn main() {
    let mut ranking = vec![("Gato", 240), ("Sombra", 610), ("Tuerto", 90)];
    ranking.sort_by(|a, b| b.1.cmp(&a.1));
    for (puesto, (apodo, botin)) in ranking.iter().enumerate() {
        println!("{}. {apodo} ({botin})", puesto + 1);
    }
}
```

<!-- salida R16.10 -->
```text
1. Sombra (610)
2. Gato (240)
3. Tuerto (90)
```

**Distractor:** orden de menor a mayor (no ve que la *closure* compara `b` con `a`, al revés). **Explicación:** `sort_by` recibe una *closure* que dice cómo comparar dos elementos; invertir `a` y `b` ordena de mayor a menor. `enumerate` da la posición empezando en 0, por eso `puesto + 1`. Es el ranking de la etapa 14.

#### J16 · Jefe (escritorio) · «La cinta» (J · C16.*)

<!-- rustc: test-ok J16 -->
```rust
// Solución de referencia del jefe del capítulo 16: la cinta del aeropuerto
fn abiertas(golpes: &[(String, bool)]) -> usize {
    golpes.iter().filter(|(_, abierta)| *abierta).count()
}

fn botin_total(botines: &[u32]) -> u32 {
    botines.iter().sum()
}

fn ranking(mut golpes: Vec<(String, u32)>) -> Vec<String> {
    golpes.sort_by(|a, b| b.1.cmp(&a.1));
    golpes
        .iter()
        .enumerate()
        .map(|(i, (apodo, botin))| format!("{}. {apodo} ({botin})", i + 1))
        .collect()
}

#[cfg(test)]
mod pruebas_del_jefe {
    use super::*;

    #[test]
    fn cuenta_abiertas() {
        let g = vec![(String::from("Hucha"), true), (String::from("Banco"), false)];
        assert_eq!(abiertas(&g), 1);
    }

    #[test]
    fn suma_botines() {
        assert_eq!(botin_total(&[10, 20, 30]), 60);
        assert_eq!(botin_total(&[]), 0);
    }

    #[test]
    fn ordena_de_mayor_a_menor() {
        let g = vec![(String::from("Gato"), 240), (String::from("Sombra"), 610)];
        assert_eq!(ranking(g), vec!["1. Sombra (610)", "2. Gato (240)"]);
    }
}
```

---

## 6. Sistema de dominio y repetición espaciada

### 6.1 Qué se mide

- **La unidad es el concepto** (`C05.4`, «mover al asignar»), no el reto. Cada reto lleva de 1 a 3 conceptos; el primero es el **principal** y es el que actualiza su estado.
- **Cada distractor está etiquetado** con la concepción errónea que representa y con el concepto al que pertenece. Si alguien elige el distractor «los enteros también se mueven» en un reto del capítulo 6, el fallo se anota **también** en `C05.6` (tipos `Copy`). Así el juego diagnostica qué idea falla, no solo qué pregunta.
- Se guardan, por concepto: caja, fecha del próximo repaso, tipos de reto acertados en limpio, días distintos con acierto limpio y fallos seguidos. Todo en local (en el escritorio, en el perfil del usuario; en la web, en el almacenamiento del navegador). No hay cuentas en la v1 y los datos de uso, si quien juega decide compartirlos, nunca restauran ni sincronizan la partida [canon K79, usuario U04].

### 6.2 Leitner de 6 cajas

El algoritmo canónico es el de **sistemas, apéndice A**: Leitner de 6 cajas con tres ajustes (canon d.8) [canon K35]. Sustituye a la versión sin ajustes que tenía este apartado. En los documentos se escribe siempre «caja de Leitner» para no confundirla con una caja del juego; el jugador no ve ese nombre, sino la **talla** de la llave.

| Caja de Leitner | Cómo se ve en el llavero | Próximo repaso | Cómo se entra |
|------|--------------------------|----------------|---------------|
| 0 | En bruto | — | Nunca practicada. |
| 1 | Tallada, 1 diente | 1 día (el mismo día tras un fallo) | Primer acierto, o tras un fallo. |
| 2 | Tallada, 2 dientes | 3 días | Acierto limpio desde la caja 1, o un fallo desde la 4 o la 5 (caída amortiguada). |
| 3 | Tallada, 3 dientes | 7 días | Acierto limpio desde la caja 2. |
| 4 | **Pulida** si cumple las condiciones de dominio; si no, tallada, 3 dientes | 16 días | Acierto limpio desde la caja 3. |
| 5 | **Consolidada** si cumple las condiciones de dominio | 35 días | Acierto limpio desde la caja 4. |

**Transiciones** (canon d.8):

| Resultado | Efecto en la caja | Notas |
|-----------|-------------------|-------|
| Acierto limpio (primer intento, sin pistas; en los retos de elegir N1 y N2, además con «Lo sé» o «Creo que sí» y la pregunta del porqué bien, si sale) | +1 (máximo 5). De la 0 a la 2 se puede subir el mismo día; desde la 2, como mucho una subida por día de juego (ajuste 1) | Suma un tipo de reto y un día a la cuenta de «limpios». |
| Acierto con dudas («Lo dudo» o la pregunta del porqué fallada), con el estetoscopio, o la variante que vuelve tras un fallo | Se queda (mínimo 1) (ajuste 2) | Calibración: si dudaba, aún no está afianzada. |
| Acierto con rayos X o chuleta | −1 (mínimo 1) | |
| «No lo sé todavía» | No sube; desde la caja 3, baja una; en la 1 o la 2 se queda; repaso mañana [canon K86] | Es mejor que un fallo: la salida honesta no puede salir peor que adivinar. |
| Fallo o «casi» | A la caja 1; a la 2 si estaba en la 4 o la 5 (ajuste 3, caída amortiguada) | Vuelve **el mismo día** con otra variante del mismo concepto, después de 2 ruedas. Con silenciador, igual: el silenciador solo evita el piloto [canon K30]. |
| Práctica de una llave no vencida o contrarreloj | No cambia la caja | Un fallo adelanta el repaso a mañana. |
| No jugar | **Nunca baja de caja** | Solo aparece el óxido. |

**Dominado** («pulida» en el llavero) = caja ≥ 4 **y** aciertos limpios en al menos **2 tipos de reto distintos** **y** en al menos **2 días distintos**. Esto evita «dominar» un concepto por haber memorizado una pregunta o por acertar tres veces seguidas el mismo día. La marca «Estuvo pulida» no se pierde nunca.

**Óxido** [canon K06, K66]: un recordatorio de repaso, aparte de la talla. **Leve** si el repaso lleva desde 1 día de retraso hasta el intervalo de su caja; **medio** si el retraso es mayor que el intervalo y hasta el doble; **fuerte** si supera el doble. La llave se ve oxidada en el llavero, con color herrumbre, textura granulada y texto, y el plano lo resume por parada; se quita repasando. Nunca se baja de caja por no jugar. (Lo que la versión anterior de este documento llamaba «con polvo» equivale a óxido medio o fuerte.)

### 6.3 Implementación de referencia (verificada)

**La implementación canónica es la de sistemas, apéndice A** (Leitner con los tres ajustes, 20 pruebas verificadas con `rustc` 1.100) [canon K35]: es la que se porta al núcleo. El código de abajo es la versión sin ajustes; se conserva porque es la base de aquella (sus pruebas siguen pasando con la de sistemas) y como ejemplo de lectura. Su función `oxido_medio_o_fuerte` es solo un resumen: los tres grados de óxido están en sistemas.

<!-- rustc: test-ok DOM -->
```rust
// Sistema de dominio: Leitner de 6 cajas por CONCEPTO (no por reto).
// Los días se cuentan como enteros (día 0 = primer día de juego).

/// Días hasta el siguiente repaso según la caja.
/// Caja 0 = concepto nunca visto. Caja 5 = dominio consolidado.
const INTERVALOS: [u32; 6] = [0, 1, 3, 7, 16, 35];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resultado {
    /// Acierto al primer intento, sin pistas y con «Lo sé» o «Creo que sí».
    Limpio,
    /// Acierto sin pistas, pero el jugador marcó «Lo dudo».
    LimpioConDudas,
    /// Acierto usando pistas (1, 2 o 3). El silenciador no cambia el resultado: un fallo es un fallo.
    ConPistas(u8),
    /// Fallo: se enciende un piloto, pero siempre se muestra la explicación.
    Fallo,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TipoReto {
    OpcionMultiple,
    PredecirSalida,
    Compila,
    RellenarHueco,
    OrdenarLineas,
    ArreglarError,
    ElegirTipo,
    EncontrarBug,
    CompletarMatch,
    Traza,
    LeerFicha,
    Senalar,
    EscribirCodigo,
}

#[derive(Debug, Clone)]
pub struct EstadoConcepto {
    pub id: String,
    pub caja: usize,
    pub proximo_repaso: u32,
    /// Tipos de reto distintos acertados en limpio.
    pub tipos_limpios: Vec<TipoReto>,
    /// Días distintos con algún acierto limpio.
    pub dias_limpios: Vec<u32>,
    pub fallos_seguidos: u32,
}

impl EstadoConcepto {
    pub fn nuevo(id: &str) -> Self {
        Self {
            id: id.to_string(),
            caja: 0,
            proximo_repaso: 0,
            tipos_limpios: Vec::new(),
            dias_limpios: Vec::new(),
            fallos_seguidos: 0,
        }
    }

    pub fn registrar(&mut self, resultado: Resultado, tipo: TipoReto, hoy: u32) {
        match resultado {
            Resultado::Limpio => {
                self.caja = (self.caja + 1).min(5);
                self.fallos_seguidos = 0;
                if !self.tipos_limpios.contains(&tipo) {
                    self.tipos_limpios.push(tipo);
                }
                if !self.dias_limpios.contains(&hoy) {
                    self.dias_limpios.push(hoy);
                }
            }
            // Acierto con dudas o con UNA pista: cuenta, pero no sube de caja.
            Resultado::LimpioConDudas | Resultado::ConPistas(1) => {
                self.caja = self.caja.max(1);
                self.fallos_seguidos = 0;
            }
            // Con 2 o 3 pistas: baja una caja (nunca por debajo de 1).
            Resultado::ConPistas(_) => {
                self.caja = self.caja.saturating_sub(1).max(1);
                self.fallos_seguidos = 0;
            }
            // Fallo: vuelve a la caja 1.
            Resultado::Fallo => {
                self.caja = 1;
                self.fallos_seguidos += 1;
            }
        }
        // Tras un fallo se repite en esta misma sesión (intervalo 0).
        let intervalo = if resultado == Resultado::Fallo { 0 } else { INTERVALOS[self.caja] };
        self.proximo_repaso = hoy + intervalo;
    }

    /// Dominado: caja 4 o más, aciertos limpios en 2 tipos de reto y en 2 días distintos.
    pub fn dominado(&self) -> bool {
        self.caja >= 4 && self.tipos_limpios.len() >= 2 && self.dias_limpios.len() >= 2
    }

    /// Tras 2 fallos seguidos: refuerzo de Reme (lámina + ejemplo resuelto + completar).
    pub fn necesita_refuerzo(&self) -> bool {
        self.fallos_seguidos >= 2
    }

    /// Días de retraso del repaso (0 si no toca todavía).
    pub fn retraso(&self, hoy: u32) -> u32 {
        if self.caja == 0 { 0 } else { hoy.saturating_sub(self.proximo_repaso) }
    }

    /// Óxido medio o fuerte: el retraso supera el propio intervalo de su caja.
    pub fn oxido_medio_o_fuerte(&self, hoy: u32) -> bool {
        self.caja > 0 && self.retraso(hoy) > INTERVALOS[self.caja].max(1)
    }
}

/// Elige los conceptos del repaso diario: los que tocan hoy, primero las
/// cajas más bajas y, a igualdad, los más retrasados. Como mucho `maximo`.
pub fn conceptos_del_dia(estados: &[EstadoConcepto], hoy: u32, maximo: usize) -> Vec<String> {
    let mut pendientes: Vec<&EstadoConcepto> = estados
        .iter()
        .filter(|e| e.caja > 0 && e.proximo_repaso <= hoy)
        .collect();
    pendientes.sort_by(|a, b| a.caja.cmp(&b.caja).then(b.retraso(hoy).cmp(&a.retraso(hoy))));
    pendientes.iter().take(maximo).map(|e| e.id.clone()).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn camino_al_dominio() {
        let mut c = EstadoConcepto::nuevo("C05.4");
        c.registrar(Resultado::Limpio, TipoReto::Compila, 0); // caja 1, repaso el día 1
        c.registrar(Resultado::Limpio, TipoReto::PredecirSalida, 1); // caja 2, día 4
        c.registrar(Resultado::Limpio, TipoReto::Compila, 4); // caja 3, día 11
        assert!(!c.dominado());
        c.registrar(Resultado::Limpio, TipoReto::ArreglarError, 11); // caja 4, día 27
        assert!(c.dominado());
        assert_eq!(c.proximo_repaso, 27);
    }

    #[test]
    fn un_fallo_devuelve_a_la_caja_1() {
        let mut c = EstadoConcepto::nuevo("C06.3");
        for dia in [0, 1, 4] {
            c.registrar(Resultado::Limpio, TipoReto::Compila, dia);
        }
        c.registrar(Resultado::Fallo, TipoReto::Compila, 11);
        assert_eq!((c.caja, c.proximo_repaso), (1, 11));
        c.registrar(Resultado::Fallo, TipoReto::Compila, 11);
        assert!(c.necesita_refuerzo());
    }

    #[test]
    fn dudas_y_pistas_no_suben() {
        let mut c = EstadoConcepto::nuevo("C07.4");
        c.registrar(Resultado::Limpio, TipoReto::Compila, 0);
        c.registrar(Resultado::Limpio, TipoReto::Compila, 1);
        c.registrar(Resultado::LimpioConDudas, TipoReto::Compila, 4);
        assert_eq!(c.caja, 2);
        c.registrar(Resultado::ConPistas(3), TipoReto::Compila, 7);
        assert_eq!(c.caja, 1);
    }

    #[test]
    fn el_repaso_empieza_por_lo_mas_fragil() {
        let mut a = EstadoConcepto::nuevo("A");
        a.registrar(Resultado::Limpio, TipoReto::Compila, 0); // caja 1, día 1
        let mut b = EstadoConcepto::nuevo("B");
        b.registrar(Resultado::Limpio, TipoReto::Compila, 0);
        b.registrar(Resultado::Limpio, TipoReto::Compila, 1); // caja 2, día 4
        let c = EstadoConcepto::nuevo("C"); // nunca visto: no entra en el repaso
        let estados = vec![b, a, c];
        assert_eq!(conceptos_del_dia(&estados, 10, 8), vec!["A", "B"]);
        assert!(estados[1].oxido_medio_o_fuerte(10));
    }
}
```

Este código está escrito con lo que se enseña en el propio temario (capítulos 8, 9, 11, 15 y 16): cuando la persona llegue al final, puede leer cómo el juego decide sus repasos. La versión de sistemas (apéndice A) se puede ofrecer como **lectura extra** («El cuaderno del Jefe») tras el capítulo 16.

### 6.4 El repaso diario: «El trabajito de la noche»

1. **Llaves que tocan:** `conceptos_del_dia(estados, hoy, 8)`: hasta 8 llaves con repaso vencido (8 por defecto, ajustable de 4 a 15), primero los de caja baja y los más retrasados.
2. **Un reto por concepto**, elegido así: de un **tipo distinto** al último usado con ese concepto; que no se haya visto en los últimos 14 días; si es una plantilla paramétrica, con valores nuevos (nombres, números o textos distintos, siempre verificados en CI).
3. **Hasta 2 retos nuevos** del capítulo en curso, para que el repaso también avance. Total: 10 retos como máximo, de 8 a 12 minutos.
4. **Intercalado:** nunca dos retos seguidos del mismo capítulo si se puede evitar.
5. **Sin repasos pendientes:** «Noche libre». Se ofrece la mesa de trabajo (práctica libre de una llave), sin presión.
6. **Sin alarmas.** Recompensa: 8 monedas por rueda y 20 al terminar el trabajito, y una noche más en **«Noches trabajadas»**, un total que nunca baja. No se cuentan noches consecutivas: dejar de jugar una noche no quita nada [canon K36].
7. **Lo que sobra espera sin perder nada:** «Hoy, 8 llaves. Las otras 6 esperan sin prisa.»

### 6.5 Curva de dificultad

**Dentro de cada distrito** (por cajas, canon d.2):

| Caja | N1 reconocer | N2 aplicar | N3 analizar | Notas |
|-------|--------------|------------|-------------|-------|
| 1. Hucha (4 ruedas) | 60 % | 40 % | 0 % | Empieza con el ejemplo resuelto del plan del Jefe. |
| 2. Caja fuerte (5 ruedas) | 20 % | 60 % | 20 % | Aparecen los pares de contraste (R05.1/R05.2, R06.3/R06.4). |
| 3. Caja fuerte (5 ruedas) | 0 % | 50 % | 50 % | Arreglar, encontrar el *bug*, *parsons* con trampas. |
| Caja blindada (opcional, 6 ruedas, en 12 distritos) | 0 % | 30 % | 70 % | Para quien quiere más antes de la caja del distrito. |
| Caja del distrito (jefe) | — | — | — | Síntesis (web o escritorio). |

En las paradas 9, 13 y 14 las tres cajas tienen 4 ruedas y no hay caja blindada; la parada 0 tiene la taquilla, dos huchas y `J00` (canon d.2).

**Entre capítulos:** desde la parada 6, 1 o 2 ruedas de cada caja (≈ 30 %) son de llaves de paradas anteriores (preferentemente en las cajas de Leitner 1 a 3), con su etiqueta de origen.

**Objetivo:** que la tasa de acierto al primer intento esté entre el **70 % y el 85 %** (zona de desafío). La dificultad de cada reto empieza con la estimación de quien lo escribe y se recalibra con datos reales si quien juega comparte sus datos de uso (ver [§7.3](#73-métricas-para-mejorar-el-juego)). El ajuste automático «Ajustar las cerraduras a mi ritmo» solo cambia qué variante sale, nunca qué se aprende (canon d.9).

### 6.6 Adaptación cuando alguien falla mucho (y cuando va sobrado)

| Señal | Respuesta del juego | Mensaje (ejemplo) |
|-------|---------------------|-------------------|
| 2 fallos seguidos en el mismo concepto («No lo sé todavía» cuenta como fallo, K131) | **Refuerzo de Reme:** lámina del concepto con el código del reto, un ejemplo resuelto y un reto de completar, sin alarma. | «Reme se sienta a tu lado: "A mí también me costó. Vamos a verlo en la lámina".» |
| Tercer piloto en una caja (alarma general) | Reme ofrece **«Bajar una marcha»**: terminar la caja sin alarmas y con ruedas más guiadas (botín al 50 %); se sugiere una pausa (canon b.5). | «Vamos a bajar una marcha. Ruedas más guiadas y seguimos.» |
| Precisión < 50 % en los últimos 10 retos del capítulo | Se ofrece volver al plan del Jefe y se activa el **modo práctica** (sin alarma ni botín) hasta 3 aciertos seguidos. | «Este capítulo es duro para todo el mundo. ¿Repasamos el plan?» |
| El mismo distractor elegido 2 o más veces en retos distintos | **Concepción errónea detectada:** se programa un par de contraste específico y se anota en el Cuaderno como «idea a revisar». | «Ojo: dos veces has supuesto que un `String` se copia al asignarlo.» |
| Más de 3 minutos sin responder | Se ofrece el estetoscopio sin coste (una vez por rueda). | «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.» |
| Pistas en más del 50 % de las ruedas de una caja | Se sugiere el plan del Jefe; no hay penalización extra. | «Las pistas están para usarlas. Si quieres, repasamos antes el plan.» |
| Más del 90 % sin pistas en las 2 primeras cajas | Se ofrece el **examen de acceso** (5 ruedas N3; con 4 de 5, directo a la caja del distrito). | «Vas sobrado. ¿Te atreves con el examen de acceso?» |
| Más de 7 días sin jugar | Al volver: «puesta al día» de 5 ruedas sin alarmas con las llaves más oxidadas. Nunca culpa. | «De vuelta en Herrumbre. Vamos a quitar un poco de óxido.» |

---

## 7. Evaluación, métricas y proyecto final

### 7.1 Tipos de evaluación

| Tipo | Cuándo | Qué es | Efecto |
|------|--------|--------|--------|
| **Diagnóstica** (opcional) | Al entrar en una parada sin empezar | «Prueba de acceso»: 8 ruedas N2-N3, sin pistas ni alarmas. | Con 7 de 8, la parada queda **convalidada** y se abre la siguiente (canon d.2, K40). |
| **Formativa** | Cada reto | Feedback inmediato y Leitner. | No bloquea nada. |
| **Sumativa** | Final de distrito | La caja del distrito (el jefe). No hay prueba de salida [canon K40]; antes, si hay llaves flojas, la revisión del Jefe, que nunca bloquea. | Retira el pestillo. No hay rango por distrito: su papel lo cumple el **pestillo dorado** (todas las llaves del distrito pulidas alguna vez) [canon K38]. |
| **De retención** | Repasos a ≥ 7 días | Aciertos en cajas 3-5. | Base de la métrica de retención. |
| **De transferencia** | Escritorio | Jefes T13, encargos del taller, proyecto final. | Insignia «Código real». |

### 7.2 Métricas que ve el jugador (el expediente)

| Métrica | Definición | Cómo se muestra |
|---------|------------|-----------------|
| Conceptos dominados | Conceptos que cumplen la definición de dominio / total. | Número grande y barra por capítulo. |
| Precisión al primer intento | Aciertos sin pistas en el primer intento / retos, por capítulo. | Barras horizontales con el valor en texto. |
| Uso de pistas | % de retos con alguna pista, por herramienta. | Tres cifras con icono. |
| Retención | Precisión en repasos con intervalo ≥ 7 días. | Cifra y tendencia de las últimas 4 semanas. |
| Calibración | Precisión cuando marcó «Lo sé» frente a «Lo dudo». | Dos cifras lado a lado; mensaje si «Lo sé» < 80 %. |
| Concepciones erróneas activas | Distractores elegidos 2+ veces sin corregir después. | «Ideas a revisar» en el Cuaderno, con enlace al reto de contraste. |
| Lectura de errores | % de retos de arreglar resueltos sin pistas; en escritorio, compilaciones medianas hasta compilar. | Cifra e insignia «Con el favor del Escribano». |
| Transferencia | Jefes de escritorio superados; encargos del taller. | Insignias. |

Reglas de presentación: cada cifra con su texto (no solo color), sin rankings contra otras personas por defecto, y siempre con una acción sugerida («Repasar ahora»: «3 llaves piden repaso. Unos 4 minutos.»). El expediente es la pantalla P19 (Resumen y Diario) [canon K15]. El estilo visual de gráficos lo fija la sección de diseño.

### 7.3 Métricas para mejorar el juego

Solo si quien juega pulsa **«Compartir datos de uso»**: apagado por defecto, una sola pregunta por partida y solo desde los 16 años [usuario U04]. Los datos de uso son hechos del juego sin nombre, pero llevan un número de sesión al azar: son seudónimos y se tratan como datos personales. Nunca llevan lo que se teclea, el alias ni el código. Sin consentimiento, todo se queda en el equipo. Diseño completo en el plan maestro 6.11.6.

| Métrica por reto | Umbral de alarma | Acción |
|------------------|------------------|--------|
| Proporción de aciertos al primer intento (p) | p < 0,30 | Revisar: demasiado difícil o ambiguo. |
| | p > 0,95 en N2/N3 | Demasiado fácil: subir de nivel o retirar. |
| Discriminación (correlación del acierto con el dominio global) | < 0 | Reto defectuoso: revisar ya. |
| Distribución de distractores | Distractor elegido < 3 % | Sustituirlo por uno más plausible. |
| Tiempo mediano | > 3 × la mediana de su tipo y nivel | Revisar longitud o redacción. |
| Reclamaciones «mi respuesta también vale» | ≥ 3 | Compilar la respuesta en CI y, si vale, añadirla. |

### 7.4 Evaluación del diseño (piloto)

- **Participantes:** el propio autor del proyecto, que aprende Rust desde cero siguiendo el temario, en sus sesiones de juego con el diario de sesión; no hay probadores externos [usuario FP9; antes, «3 a 5 personas sin experiencia»]. Tras publicar, los datos de uso de quien los comparte dicen cómo juegan otras personas (plan 7.6.8).
- **Pre y post test:** 20 ítems paralelos (mismos conceptos, distinto código), de los capítulos 0 a 6. Los prepara un agente y el autor no los ve antes; el pre-test se hace al empezar H2, antes de jugar la parada 3 (plan 7.6.8).
- **Pensar en voz alta** en los capítulos 0, 5 y 6 (los de más riesgo).
- **Criterios de éxito:** post-test ≥ 70 %; ganancia normalizada ≥ 0,4; retención a 2 semanas ≥ 60 %; ninguna animación que el autor anote como confusa se publica sin rediseñar [usuario FP9]. Como el autor deja con los meses de ser un principiante «puro», cada sesión se juega sobre paradas que aún no ha estudiado y, tras publicar, se contrasta con los datos de uso (riesgo R63 del plan).

### 7.5 Proyecto final: «El golpe del siglo» (Banco Central)

**Rust Book:** cap. 12 (proyecto de línea de comandos) e integración de todo el temario. **Duración:** 4 a 6 horas. **Requisito:** los 15 pestillos (canon c.4). Las fases se identifican `PF1` a `PF6` (canon a.3).

| Fase | Nombre | Qué se construye | Capítulos que integra | Validación |
|------|--------|------------------|-----------------------|------------|
| 1 | La cerradura | `enum Pista { Exacto, Desplazado, Ausente }` con `Display` (`#`, `~`, `.`). | 9, 13 | Pruebas ocultas. |
| 2 | Las pistas | `evaluar(secreto: &[u8], intento: &[u8]) -> Vec<Pista>`. | 7, 11, 16 | Pruebas ocultas + pruebas propias (≥ 4). |
| 3 | La entrada | `leer_combinacion` con su *enum* de errores (caja del distrito `J12`). | 12 | Pruebas ocultas. |
| 4 | La caja | `struct Caja` con historial, intentos y `probar(&mut self, ...) -> Result<Vec<Pista>, ErrorCaja>`. | 8, 12 | Pruebas ocultas. |
| 5 | El chivato | Programa de línea de comandos que busca palabras en la radio de la policía: argumentos, lectura de archivo, variable de entorno `IGNORAR_MAYUSCULAS`, errores por `stderr` y código de salida. | 12 del libro, 10, 12, 14, 16 | Pruebas de integración que ejecutan el programa en el *sandbox* del taller: solo recibe una carpeta temporal y una variable de entorno fijada por el arnés [canon K43]. |
| 6 | El gran golpe | **Tu cerradura dentro del juego:** el juego ejecuta tu programa como módulo WASM en el *sandbox* del taller, con la entrada y la salida por tuberías [canon K43; verificado en S10, con todos los turnos en una sola ejecución] (una línea por intento: `<secreto> <intento>`; respuesta: las pistas o `ERROR <motivo>`) y juega el atraco al Banco Central con ella. Si tu cerradura responde distinto que la del Jefe, salta la alarma y se muestra el caso. | Todo | Partida completa sin discrepancias; límites de tiempo por línea. |

**Versión web:** versión guiada con *parsons*, huecos y predicciones para cada fase, y el atraco final jugado con la cerradura de referencia. No hay diploma: el final da el **rango 12** e insignia «El golpe del siglo» (web y escritorio); escribir y compilar tu propia cerradura en escritorio da además «La siguiente caja» [canon K80].

**Referencia de las fases 1 y 2 (verificada):**

<!-- rustc: test-ok PF1 -->
```rust
// Proyecto final: solución de referencia de la "cerradura" (fases 1 y 2)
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

/// Compara un intento con el código secreto (dígitos distintos).
pub fn evaluar(secreto: &[u8], intento: &[u8]) -> Vec<Pista> {
    intento
        .iter()
        .enumerate()
        .map(|(i, d)| {
            if secreto.get(i) == Some(d) {
                Pista::Exacto
            } else if secreto.contains(d) {
                Pista::Desplazado
            } else {
                Pista::Ausente
            }
        })
        .collect()
}

pub fn como_texto(pistas: &[Pista]) -> String {
    pistas.iter().map(|p| p.to_string()).collect()
}

#[cfg(test)]
mod pruebas_ocultas {
    use super::*;

    #[test]
    fn todo_exacto() {
        assert_eq!(como_texto(&evaluar(&[4, 0, 9, 2], &[4, 0, 9, 2])), "####");
    }

    #[test]
    fn mezcla() {
        assert_eq!(como_texto(&evaluar(&[4, 0, 9], &[4, 9, 1])), "#~.");
    }

    #[test]
    fn nada() {
        assert_eq!(como_texto(&evaluar(&[1, 2, 3], &[4, 5, 6])), "...");
    }

    #[test]
    fn todo_desplazado() {
        assert_eq!(evaluar(&[1, 2, 3], &[3, 1, 2]), vec![Pista::Desplazado; 3]);
    }
}
```

**Referencia de la fase 5, «El chivato» (verificada con pruebas y ejecutándolo):**

<!-- rustc: test-ok PF5 -->
```rust
// Proyecto final, fase 5: "El chivato" (inspirado en minigrep, capítulo 12 del Rust Book)
use std::env;
use std::error::Error;
use std::fs;
use std::process;

struct Config {
    palabra: String,
    archivo: String,
    ignorar_mayusculas: bool,
}

impl Config {
    fn desde_args(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("uso: chivato <palabra> <archivo>");
        }
        Ok(Config {
            palabra: args[1].clone(),
            archivo: args[2].clone(),
            ignorar_mayusculas: env::var("IGNORAR_MAYUSCULAS").is_ok(),
        })
    }
}

fn buscar<'a>(palabra: &str, contenido: &'a str) -> Vec<&'a str> {
    contenido.lines().filter(|l| l.contains(palabra)).collect()
}

fn buscar_sin_mayusculas<'a>(palabra: &str, contenido: &'a str) -> Vec<&'a str> {
    let palabra = palabra.to_lowercase();
    contenido
        .lines()
        .filter(|l| l.to_lowercase().contains(&palabra))
        .collect()
}

fn ejecutar(config: Config) -> Result<(), Box<dyn Error>> {
    let contenido = fs::read_to_string(&config.archivo)?;
    let lineas = if config.ignorar_mayusculas {
        buscar_sin_mayusculas(&config.palabra, &contenido)
    } else {
        buscar(&config.palabra, &contenido)
    };
    for l in lineas {
        println!("{l}");
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::desde_args(&args).unwrap_or_else(|e| {
        eprintln!("Problema con los argumentos: {e}");
        process::exit(1);
    });
    if let Err(e) = ejecutar(config) {
        eprintln!("Error de la aplicación: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const RADIO: &str = "Central: ALARMA en el banco.\nPatrulla 3: sin novedad.\nPatrulla 7: oigo una alarma.";

    #[test]
    fn distingue_mayusculas() {
        assert_eq!(buscar("alarma", RADIO), vec!["Patrulla 7: oigo una alarma."]);
    }

    #[test]
    fn sin_mayusculas() {
        assert_eq!(
            buscar_sin_mayusculas("alarma", RADIO),
            vec!["Central: ALARMA en el banco.", "Patrulla 7: oigo una alarma."]
        );
    }
}
```

Ejecución real del binario (Git Bash en Windows 11, con un `radio.txt` de tres líneas):

```text
$ ./chivato alarma radio.txt
Patrulla 7: oigo una alarma.
$ IGNORAR_MAYUSCULAS=1 ./chivato alarma radio.txt
Central: ALARMA en el banco.
Patrulla 7: oigo una alarma.
$ ./chivato
Problema con los argumentos: uso: chivato <palabra> <archivo>
$ ./chivato alarma noexiste.txt
Error de la aplicación: El sistema no puede encontrar el archivo especificado. (os error 2)
```

La última línea es un buen momento pedagógico: el mensaje del sistema operativo sale **en español** porque lo genera Windows, mientras que los de la biblioteca estándar de Rust (como `ParseIntError`) salen en inglés. En PowerShell la variable de entorno se pone con `$env:IGNORAR_MAYUSCULAS=1` (el Rust Book lo explica en 12.5).

**Rúbrica del proyecto (escritorio)**, con los metales de las insignias (latón, plata y pan de oro) [canon K38]:

| Criterio | Latón | Plata | Pan de oro |
|----------|--------|-------|-----|
| Funciona | Pasan las pruebas ocultas de las fases 1-4 | Y la fase 5 | Y el gran golpe sin discrepancias |
| Pruebas propias | ≥ 4 | ≥ 8, con casos límite (vacío, repetidos, tildes) | Además descubren las chapuzas del Palanca |
| Errores | Sin pánicos con la entrada del jugador | Mensajes claros en español | `Display` propio para los errores |
| Legibilidad | Compila sin avisos | Nombres claros, funciones de menos de 30 líneas | `cargo clippy` sin avisos (opcional) |
| Diseño | Todo en `main.rs` | Módulos separados | Biblioteca (`lib.rs`) + binario |

---

## 8. Enlace con las 14 etapas de `examples/` y recursos externos

### 8.1 Correspondencia capítulo y etapa

Las 14 etapas son programas completos y jugables con RETOS y PISTAS en sus comentarios. En el juego aparecen como el **modo taller**.

| Cap. | Etapa(s) | Comando | Qué aporta al capítulo |
|------|----------|---------|------------------------|
| 0-1 | 01 | `cargo run --example etapa01_hola` | `fn main`, `println!`, `let`, `let mut` |
| 2 | 01, 02 | `cargo run --example etapa02_primera_caja` | Tipos, `parse`, leer el teclado |
| 3 | 04 | `cargo run --example etapa04_pistas` | Funciones propias con parámetros y retorno |
| 4 | 02, 03 | `cargo run --example etapa03_alarma` | `if`, `loop`, `break`, contadores |
| 5-6 | 07 | `cargo run --example etapa07_struct_caja` | Metáfora de dar y prestar la caja |
| 7 | 04 | `cargo run --example etapa04_pistas` | `texto_a_digitos(&texto)` recibe un `&str` |
| 8 | 07 | `cargo run --example etapa07_struct_caja` | `struct Caja` e `impl` |
| 9 | 06, 08 | `cargo run --example etapa08_enums` | `Option`, `Result`, `match`, *enums* con datos |
| 10 | 05, 09 | `cargo run --example etapa09_modulos` | *Crates*, `Cargo.toml`, `mod`, `pub`, `use` |
| 11 | 04, 14 | `cargo run --example etapa14_hashmap` | `Vec`, `HashMap`, `entry().or_insert()` |
| 12 | 06, 13 | `cargo run --example etapa13_archivos` | `Result`, `?`, `map_err`, archivos |
| 13 | 10 | `cargo run --example etapa10_traits` | *Traits*, `Box<dyn Trait>`, `Display` |
| 14 | — | — | No hay etapa: se propone una futura (*el archivista*) |
| 15 | 11 | `cargo test --example etapa11_pruebas` | `#[test]`, `assert_eq!`, `#[cfg(test)]` |
| 16 | 12 | `cargo test --example etapa12_iteradores` | *Closures*, `map`, `filter`, `count`... |
| Final | `src/`, 13, 14 | `cargo run` | El juego completo en módulos |

### 8.2 El modo taller (solo escritorio)

**Principio:** el taller **nunca** modifica el repositorio. Al abrir una etapa, el juego copia el proyecto (`Cargo.toml`, `Cargo.lock`, `examples/`, `src/`) a una carpeta de trabajo del usuario (en Windows, por ejemplo, `%LOCALAPPDATA%\Revientacajas\taller\`) y trabaja ahí. Botón «Restaurar el original» para empezar de cero.

**Botones** (cada uno dice lo que hace):

- «Compilar y probar» (compila la etapa y la ejecuta, con la salida en un panel de terminal integrado; es el verbo canónico del taller, canon b.9, que sustituye a «Ejecutar la etapa»).
- «Pasar las pruebas» (`cargo test --example ...`, etapas 11 a 14), con el panel del ensayo del capítulo 15.
- «Abrir en mi editor» (VS Code si está instalado; si no, el editor del sistema). Se recomienda la extensión rust-analyzer, como dice el README.
- «Restaurar el original».

**Encargos:** cada RETO de las etapas se convierte en un encargo con validación automática cuando es posible:

| Tipo de validación | Ejemplo (etapa y reto del archivo) | Cómo se comprueba | Verificado |
|--------------------|------------------------------------|-------------------|------------|
| Sabotaje controlado | Etapa 01, reto 2: quitar `mut` de `let mut dinero` | Debe **no** compilar con E0384 | Sí: 3 errores E0384 |
| Sabotaje controlado | Etapa 07, reto 3a: quitar `mut` de `let mut caja` | Debe dar E0596 | Sí |
| Sabotaje controlado | Etapa 07, reto 3b: `fn mostrar(self)` | Debe dar E0382 | Sí: `borrow of moved value` y `use of moved value` |
| Pánico esperado | Etapa 01, reto 4: `dinero -= 1000;` en lugar de `dinero -= 40;` | Compila; al ejecutar, `attempt to subtract with overflow` | Sí |
| Salida contiene | Etapa 01, reto 1: cambiar «El Gato» por tu apodo | Compila y la salida contiene el apodo elegido | Por implementar |
| Pruebas | Etapas 11-14 | `cargo test --example` pasa | Por implementar |
| Manual | Retos abiertos («mejora el juego») | Casilla «Lo he hecho»; no cuenta para el dominio | — |

Los cuatro «Sí» se comprobaron con rustc 1.100 sobre una **copia** del proyecto en una carpeta temporal, compilando sin red (`--offline`): la *crate* `rand` 0.9.5 ya estaba en la caché local de Cargo. En una instalación limpia, la primera compilación de las etapas 05 en adelante descarga `rand`; el instalador del juego debería dejarla preparada (por ejemplo con `cargo fetch`) para que el taller funcione sin conexión. **Pendiente [usuario U12]:** el canon recomienda otra vía, compilar las etapas a WASM sin red cambiando `rand` por un módulo `azar` en la copia del jugador, porque compilar `rand` exige las Build Tools (K82); se decide tras el *spike* S10.

**Recorrido recomendado tras cada capítulo:** 1) el encargo del taller, 2) los ejercicios de Rustlings equivalentes, 3) la lectura opcional del capítulo del libro.

### 8.3 Recursos externos por capítulo

| Cap. | Rust Book en español (`https://book.rustlang-es.org/...`) | Rustlings (carpeta) | Rust by Example (`https://doc.rust-lang.org/rust-by-example/...`) |
|------|-----------------------------------------------------------|---------------------|---------------------------------------------------------------------|
| 0 | `ch01-00-getting-started.html`, `ch01-02-hello-world.html`, `ch01-03-hello-cargo.html`, `ch03-04-comments.html` | `00_intro` | `hello.html`, `hello/comment.html`, `hello/print.html` |
| 1 | `ch03-01-variables-and-mutability.html` | `01_variables` | `variable_bindings.html`, `variable_bindings/mut.html`, `variable_bindings/scope.html`, `custom_types/constants.html` |
| 2 | `ch03-02-data-types.html` | `04_primitive_types` | `primitives.html`, `types/cast.html`, `types/inference.html` |
| 3 | `ch03-03-how-functions-work.html` | `02_functions` | `fn.html`, `expression.html` |
| 4 | `ch03-05-control-flow.html`, `ch02-00-guessing-game-tutorial.html` | `03_if` | `flow_control.html` |
| 5 | `ch04-01-what-is-ownership.html` | `06_move_semantics` | `scope/move.html`, `scope/raii.html` |
| 6 | `ch04-02-references-and-borrowing.html` | `06_move_semantics` | `scope/borrow.html` |
| 7 | `ch04-03-slices.html` | `09_strings` (parte), `05_vecs` (parte) | `primitives/array.html`, `std/str.html` |
| 8 | `ch05-01-defining-structs.html`, `ch05-02-example-structs.html`, `ch05-03-method-syntax.html` | `07_structs` | `custom_types/structs.html`, `fn/methods.html` |
| 9 | `ch06-01-defining-an-enum.html`, `ch06-02-match.html`, `ch06-03-if-let.html` | `08_enums`, `12_options` | `custom_types/enum.html`, `flow_control/match.html`, `flow_control/if_let.html`, `flow_control/let_else.html` |
| 10 | `ch07-01-packages-and-crates.html` a `ch07-05-separating-modules-into-different-files.html` | `10_modules` | `mod.html`, `crates.html`, `cargo/deps.html` |
| 11 | `ch08-01-vectors.html`, `ch08-02-strings.html`, `ch08-03-hash-maps.html` | `05_vecs`, `09_strings`, `11_hashmaps` | `std/vec.html`, `std/str.html`, `std/hash.html` |
| 12 | `ch09-01-unrecoverable-errors-with-panic.html`, `ch09-02-recoverable-errors-with-result.html`, `ch09-03-to-panic-or-not-to-panic.html` | `13_error_handling` | `error.html`, `error/result.html` |
| 13 | `ch10-01-syntax.html`, `ch10-02-traits.html`, `ch18-02-trait-objects.html` | `14_generics`, `15_traits` | `generics.html`, `trait.html`, `trait/dyn.html` |
| 14 | `ch10-03-lifetime-syntax.html` | `16_lifetimes` | `scope/lifetime.html` |
| 15 | `ch11-01-writing-tests.html`, `ch11-02-running-tests.html`, `ch11-03-test-organization.html` | `17_tests` | `testing.html`, `testing/unit_testing.html` |
| 16 | `ch13-01-closures.html`, `ch13-02-iterators.html` | `18_iterators` | `fn/closures.html`, `trait/iter.html` |
| Final | `ch12-00-an-io-project.html` a `ch12-06-writing-to-stderr-instead-of-stdout.html` | `quizzes` | `std_misc/arg.html`, `std_misc/file.html` |

**Notas de verificación de esta tabla:**

- **Rust Book en español:** los nombres de página salen del `SUMMARY.md` del repositorio de la traducción (`RustLangES/rust-book-es`, rama `main`), que tiene la misma estructura de 21 capítulos que la edición inglesa actual. La web `book.rustlang-es.org` bloqueó las peticiones automáticas (página de protección de Cloudflare), así que **no pude abrir cada URL**; hay que comprobarlas en un navegador antes de enlazarlas desde el juego.
- **Rustlings:** carpetas comprobadas en el repositorio oficial (`rust-lang/rustlings`, carpeta `exercises`, que ahora incluye también `24_async`); versión 6.5.0 según `cargo search` a 16 de diciembre de 2026. Los ejercicios están en inglés: el juego puede ofrecer un glosario de apoyo.
- **Rust by Example:** rutas sacadas de su `SUMMARY.md`; comprobada al azar `scope/borrow.html` (respuesta 200). Está en inglés.
- **Comprehensive Rust** (curso de Google) tiene traducción al español: <https://google.github.io/comprehensive-rust/es/> (respuesta 200). Útil como segunda explicación de propiedad y préstamos.

### 8.4 Recursos externos dentro del juego

- **Rust Playground** (<https://play.rust-lang.org>): según su página de ayuda oficial, admite el parámetro `code` en la URL para abrir un código ya escrito; los enlaces que comparte usan también `version`, `mode` y `edition`. Botón «Abrir en el Playground oficial» en cada reto web: compila en la infraestructura del proyecto Rust, **no** en el servidor del juego. No he podido confirmar que `edition=2024` funcione como parámetro: hay que probarlo antes de publicar. Como la URL tiene un límite de longitud, solo para retos cortos. El botón avisa de que se abre un sitio externo con el código del reto.
- **Índice de errores de rustc** (<https://doc.rust-lang.org/error_codes/error-index.html>): enlazado desde cada ficha del Escribano.
- **Rustlings** en escritorio: el taller puede detectar si está instalado (`rustlings --version`) y sugerir los ejercicios del capítulo; no lo instala sin preguntar.

---

## 9. Verificación técnica y mantenimiento del banco de retos

### 9.1 Qué se ha verificado en este documento

- **Entorno:** rustc 1.100.0 (0ef1bc386 2026-11-09) y cargo 1.100.0, edition 2024, Windows 11, en una carpeta temporal fuera del repositorio.
- **Método:** cada bloque `rust` del documento lleva una marca invisible (`<!-- rustc: ... -->`). Un script (apéndice C) extrae los bloques, los compila uno a uno como `src/main.rs` de un *crate* llamado `golpe`, los ejecuta si compilan y comprueba: que compila o no; los códigos de error esperados; que entra en pánico cuando debe; que las pruebas pasan o fallan; que la salida coincide **exactamente** con el bloque «salida»; y que cada línea de los mensajes de error citados (los de las fichas del Escribano) aparece en la salida real de rustc.
- **Resultado:** **166 bloques Rust compilados y comprobados, 0 fallos.** Coinciden con lo que produce rustc 1.100: 72 salidas exactas, 64 mensajes de error o avisos (línea a línea) y 10 pánicos. Las 8 plantillas con huecos (marca `skip`) se verifican a través de su versión rellena. El documento contiene 123 retos de ejemplo (entre 6 y 10 por capítulo), 16 jefes y 3 programas de referencia (sistema de dominio y proyecto final), y cita 30 códigos de error distintos.
- **Verificado aparte:** el error de `mod tienda;` (dos archivos reales), el mensaje de `cargo build` para `rand` sin declarar, el comportamiento de R02.9 (`cerrojos += 10` sobre un `u8` que vale 250) con `rustc -O` (imprime `4`), y que `250u8 + 10` escrito tal cual no compila ni con `-O` (`arithmetic_overflow`, comprobado con rustc 1.100 el 18-12-2026), el orden variable del `HashMap` (tres ejecuciones, tres órdenes), la ejecución de «El chivato» con argumentos y variable de entorno, y los sabotajes del taller sobre una copia de las etapas 01 y 07.

### 9.2 Marcas de verificación

| Marca (comentario HTML antes del bloque) | Significado |
|------------------------------------------|-------------|
| `rustc: ok ID` | Compila y se ejecuta sin pánico. |
| `rustc: panic ID` | Compila y entra en pánico al ejecutar. |
| `rustc: E0382 ID` (o varios: `E0425,E0308`) | No compila y aparecen esos códigos. |
| `rustc: error ID` | No compila (error sin código, como los de sintaxis o los *lints* que deniegan). |
| `rustc: test-ok ID` / `test-fail ID` | Con `--test`: todas las pruebas pasan / alguna falla. |
| `rustc: test-E0425 ID` | Con `--test`: no compila con ese código. |
| `rustc: skip` | Plantilla con huecos; se verifica su versión rellena. |
| `salida ID`, `panico ID`, `error ID` | El bloque `text` siguiente es la salida, el pánico o el mensaje de error esperado del bloque `ID`. |

### 9.3 Proceso propuesto para el banco de retos del juego

1. **Cada reto es un archivo de datos** (formato del motor, resumido en el apéndice A) con su código y el resultado esperado.
2. **Toolchain fijada** por versión del juego (`rust-toolchain.toml` en la herramienta de verificación), para que todos los mensajes coincidan con lo que ve el jugador... con un matiz: el jugador puede tener otra versión de Rust. El Escribano avisa: «Esta ficha es de rustc 1.100; en su versión puede cambiar alguna palabra».
3. **CI en cada cambio** del banco de retos: compila el código del reto, cada respuesta aceptada de los huecos (debe compilar y dar la salida esperada), cada respuesta incorrecta conocida (debe fallar o dar otra salida), cada orden aceptado de los *parsons* y cada arreglo aceptado de «arreglar el error». Si algo no coincide, el CI falla.
4. **Actualización de Rust** (propuesta: trimestral): se cambia la toolchain, el CI regenera los mensajes guardados (las instantáneas del motor), y una persona revisa las diferencias antes de aceptarlas. Ejemplos de cambios reales entre versiones que este documento ya refleja: el identificador de hilo en los pánicos (`thread 'main' (11652) panicked at ...`) y el formato del pánico de UTF-8 (`end byte index 1 is not a char boundary; it is inside 'Ñ' (bytes 0..2 of string)`). Los tutoriales antiguos muestran versiones distintas de estos mensajes.
5. **Traducciones del Escribano:** una plantilla revisada a mano por cada código de error del temario (≈ 45 códigos), con huecos para los nombres que extrae del mensaje (`` `plano` ``, `` `String` ``). Si llega un error sin plantilla, se muestra el original con la anatomía general del §1.4.

---

## 10. Riesgos y preguntas abiertas

| Riesgo | Impacto | Mitigación |
|--------|---------|------------|
| Volumen de contenido (557 retos con feedback por distractor y 3 pistas [canon K25; usuario FP12, K97]) | Alto | MVP con las paradas 0 a 2 [usuario U03] y alfa con las paradas 0 a 6 (capítulos 0 a 7, 257 retos, el núcleo diferencial de Rust) [canon K29]; plantillas paramétricas para retos de predecir y elegir el tipo; el CI acelera la revisión. |
| Respuestas válidas no previstas en la web | Medio | Formatos con paleta en N1; listas de respuestas ampliables; reclamación con verificación en CI. |
| Los mensajes de rustc cambian entre versiones | Medio | Toolchain fijada + CI + revisión trimestral (§9.3). |
| Traducciones del Escribano incorrectas | Medio | Plantillas revisadas a mano; el original siempre visible al lado. |
| Capítulos 5, 6 y 14 son una barrera para principiantes | Alto | Lámina de la consigna, pares de contraste, refuerzo de Reme, modo práctica sin alarma. |
| Animaciones complejas poco accesibles | Medio | Versión de fotogramas fijos y descripción textual paso a paso. |
| Motivación a largo plazo | Medio | Repaso diario corto, «noches trabajadas» (un total que nunca baja [canon K36]), proyecto final que se enchufa al juego. |
| El taller depende de tener Rust instalado | Medio | Detectarlo al iniciar y guiar la instalación con `rustup`; en la web no hace falta. |

**Preguntas para decidir con el usuario** (estado según el canon 1.2):

1. ¿Se confirman los nombres y el vocabulario de la dirección creativa, y la propuesta de §4.2 para el remate de la chuleta? **Resuelta:** nombres del canon (glosario b) y sin remate (K32).
2. ¿Se activan datos de uso **opcionales** para mejorar los retos, o todo queda siempre en local? **Decidida [usuario U04]:** datos de uso opcionales, apagados por defecto (plan maestro 6.11.6); la partida sigue solo en el equipo.
3. ¿El MVP cubre los capítulos 0 a 6 y el resto se publica por entregas? **Decidida [usuario U03]:** el MVP son las paradas 0 a 2; las paradas 0 a 6 son la alfa (K29).
4. ¿Se planifica una temporada 2 (Rust Book 15 a 21: `Box`/`Rc`/`RefCell`, hilos, *async*)? **Pendiente [usuario U19]**; recomendación: planificarla tras la 1.0 (canon c.5).
5. ¿Se crea en el futuro una etapa nueva de `examples/` para *lifetimes* (capítulo 14)? **Pendiente [usuario U14]**; recomendación: no en la v1.

---

## Apéndice A. Formato de datos de un reto

**El formato canónico es el del motor** (`motor-de-retos-y-contenido.md` §1): cada distrito vive en `contenido/distritos/05-el-puerto/`, con un `distrito.toml` que describe sus cajas, ranuras y variantes, y un archivo TOML por reto en `retos/` [canon K74]. La referencia campo a campo está en motor §1.7 a §1.12; aquí solo se muestra un ejemplo completo con R05.1, ya en ese formato. La propuesta original de este apéndice (con un campo `remate` en la chuleta y la metáfora del «almacén») queda sustituida (K32, K05).

```toml
# contenido/distritos/05-el-puerto/retos/R05.1-el-plano-que-cambio-de-manos.toml
id = "R05.1"
tipo = "compila"            # T03
titulo = "El plano que cambió de manos"
nivel = "N2"
conceptos = ["C05.4", "C05.3"]   # el primero es el principal (actualiza su caja de Leitner)
estado = "revisado"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
    let plano = String::from("Banco Central, planta 2");
    let copia = plano;
    println!("{plano}");
}
'''
guion = "G05-mover-string"  # la lámina de la consigna con este mismo código
libro = "4.1"
explicacion = """
Un `String` guarda sus letras en la consigna (el montículo). `let copia = plano;` no copia las
letras: entrega la **llave** (la propiedad) a `copia`, y `plano` se queda con el gancho vacío. Un
valor solo tiene un dueño. Arreglo: usa `copia`, o `plano.clone()` si de verdad necesitas dos.
"""

[verificacion]              # lo comprueba la CI con la toolchain fijada
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 4 }]
avisos = ["unused_variables"]

[[pistas]]
herramienta = "estetoscopio"
texto = "Esto va de **dueños**. ¿Cuántos dueños puede tener un valor a la vez?"

[[pistas]]
herramienta = "rayos_x"
texto = "Sigue a `plano`: ¿qué le pasa en la línea 3? ¿Quién tiene la llave en la línea 4?"
lineas = [3, 4]

[[pistas]]
herramienta = "chuleta"     # un caso parecido, no igual; nunca la solución ni opciones descartadas
texto = "Un caso parecido que sí compila: después de entregar la llave, se usa al nuevo dueño."
codigo = '''
fn main() {
    let llave = String::from("taquilla 8");
    let bolsillo = llave;
    println!("{bolsillo}");
}
'''
salida = '''
taquilla 8
'''

[compila]
pide_linea = false          # en N3 se pide además la línea de la marca ^^^

[[compila.motivos]]
texto = "El `String` se movió de `plano` a `copia`"
correcto = true

[[compila.motivos]]
texto = "`copia` no se usa en ningún sitio"
malentendido = "aviso-es-error"
feedback = "Tiene sentido: `rustc` avisa de que `copia` no se usa. Pero un aviso es una nota al margen y no impide compilar; el error es otro."

[[compila.salidas]]
salida = '''
Banco Central, planta 2
'''
malentendido = "asignar-copia-siempre"
feedback = "Tiene sentido: con números funcionaría así. Pero un `String` no se fotocopia al asignarlo: se mueve."

[[compila.salidas]]
salida = "\n"
malentendido = "movido-queda-vacio"
feedback = "Tras moverse, el valor no se queda vacío: el Escribano no deja ni leerlo."
```

Para un hueco (T04), la tabla `[hueco]` lleva sus huecos (`[[hueco.huecos]]`) con las respuestas aceptadas y las incorrectas conocidas, cada una con su `feedback`; la CI compila cada una sustituyendo el marcador `@@id@@` del código (motor §1.12). El código de la chuleta del ejemplo se compiló con `rustc` 1.100 e imprime `taquilla 8`; el del reto da E0382 en la línea 4 y el aviso `unused_variables` [verificado].

---

## Apéndice B. Glosario y criterio de traducción

**Criterio:** se usa el término en español cuando es natural y no confunde; se mantiene el término inglés cuando es el que usa la comunidad y la propia traducción del Rust Book (en cursiva en el texto, en `código` si es una palabra clave), siempre con una glosa en su primera aparición.

| Término del juego | Original | Glosa para principiantes |
|-------------------|----------|--------------------------|
| propiedad, dueño | *ownership*, *owner* | Quién es responsable de un valor y de liberarlo. |
| mover | *move* | Pasar la propiedad a otra variable o función. |
| préstamo, prestar | *borrow* | Dejar usar un valor sin darlo. |
| referencia | *reference* (`&`, `&mut`) | El «pase» o la «llave» de un préstamo. |
| *slice* (trozo) | *slice* | Vista prestada de una parte de un texto o una lista. |
| *lifetime* (tiempo de vida) | *lifetime* | Hasta cuándo es válida una referencia. |
| *trait* (rasgo) | *trait* | Lista de cosas que un tipo promete saber hacer. |
| *closure* (función anónima) | *closure* | Función pequeña sin nombre que puede usar variables de su entorno. |
| *crate* (paquete de código) | *crate* | Unidad de compilación; una biblioteca o un programa. |
| macro | *macro* | Instrucción especial que termina en `!` y genera código. |
| pánico | *panic* | El programa se detiene por un error grave. |
| sombreado | *shadowing* | Declarar otra variable con el mismo nombre. |
| montículo / pila | *heap* / *stack* | La consigna del puerto y el mostrador con bandejas de las láminas. |
| liberar | *drop* | Devolver la memoria de un valor. |
| genérico | *generic* | Código que funciona con varios tipos. |
| prueba | *test* | Función que comprueba que otra funciona. |
| el Escribano | *the compiler* (`rustc`) | Autómata que revisa el código antes de ejecutarlo (dirección creativa §2.6). |
| la inspectora Montero | *runtime* (pánicos) | Llega cuando el programa se detiene al ejecutar. |
| lámina, manivela | — | Explicación visual paso a paso y su control (dirección creativa §6). |


---

## Apéndice C. Script de verificación usado

Script en Python 3 (sin dependencias externas) con el que se verificaron todos los bloques de este documento. Uso: `python -I verificar_md.py pedagogia-temario.md <carpeta_temporal>`. Necesita `rustc` en el `PATH`. Escribe solo en la carpeta temporal que se le indica. Es el embrión del CI del banco de retos (§9.3).

```python
"""Verifica los bloques de código Rust de un Markdown con marcadores.

Marcadores (comentarios HTML justo antes del bloque):
  <!-- rustc: ok ID -->            debe compilar y ejecutarse sin pánico
  <!-- rustc: panic ID -->         compila y entra en pánico al ejecutar
  <!-- rustc: test-ok ID -->       compila con --test y todas las pruebas pasan
  <!-- rustc: test-fail ID -->     compila con --test y alguna prueba falla
  <!-- rustc: E0382,E0499 ID -->   no compila y aparecen esos códigos
  <!-- rustc: error ID -->         no compila (error sin código)
  <!-- rustc: test-E0425 ID -->    compilado con --test, no compila y aparece ese código
  <!-- rustc: skip -->             no se verifica (plantilla con huecos)
  <!-- salida ID -->  (antes de ```text)  stdout esperado
  <!-- panico ID -->  (antes de ```text)  mensaje de pánico esperado
  <!-- error ID -->   (antes de ```text)  líneas que deben aparecer en stderr

Uso: python -I verificar_md.py documento.md carpeta_de_trabajo
"""
import os
import re
import subprocess
import sys

MARCA = re.compile(r"<!--\s*(rustc|salida|panico|error):?\s*(.*?)\s*-->")


def bloques(texto):
    lineas = texto.split("\n")
    i = 0
    pendiente = None
    while i < len(lineas):
        m = MARCA.search(lineas[i])
        if m:
            pendiente = (m.group(1), m.group(2).split())
            i += 1
            continue
        if lineas[i].startswith("```"):
            lang = lineas[i][3:].strip()
            j = i + 1
            while j < len(lineas) and not lineas[j].startswith("```"):
                j += 1
            codigo = "\n".join(lineas[i + 1 : j]) + "\n"
            yield (i + 1, lang, codigo, pendiente)
            pendiente = None
            i = j + 1
            continue
        if lineas[i].strip():
            pendiente = None if not lineas[i].startswith("<!--") else pendiente
        i += 1


def normalizar(s):
    s = s.replace("\\", "/")
    s = re.sub(r"thread '([^']*)' \(\d+\)", r"thread '\1' (…)", s)
    return s


def main():
    doc, trabajo = sys.argv[1], sys.argv[2]
    os.makedirs(trabajo, exist_ok=True)
    texto = open(doc, encoding="utf-8").read()
    rust, esperados = [], {}
    sin_marca = 0
    for linea, lang, codigo, marca in bloques(texto):
        if marca and marca[0] in ("salida", "panico", "error"):
            esperados[(marca[0], marca[1][0])] = codigo
        elif lang.startswith("rust"):
            if marca and marca[0] == "rustc":
                rust.append((linea, codigo, marca[1]))
            else:
                sin_marca += 1
                print(f"AVISO línea {linea}: bloque rust sin marcador")
    fallos = 0
    resultados = {}
    for n, (linea, codigo, args) in enumerate(rust):
        tipo = args[0]
        ident = args[1] if len(args) > 1 else f"b{n}"
        if tipo == "skip":
            continue
        d = os.path.join(trabajo, f"b{n:03d}")
        os.makedirs(os.path.join(d, "src"), exist_ok=True)
        open(os.path.join(d, "src", "main.rs"), "w", encoding="utf-8").write(codigo)
        cmd = ["rustc", "--edition", "2024", "--color", "never", "--crate-name", "golpe", "src/main.rs", "-o", "golpe.exe"]
        if tipo.startswith("test"):
            cmd.insert(1, "--test")
        c = subprocess.run(cmd, cwd=d, capture_output=True, text=True, encoding="utf-8")
        err = normalizar(c.stderr)
        out, rerr, rc = "", "", None
        if c.returncode == 0:
            r = subprocess.run([os.path.join(d, "golpe.exe")], cwd=d, capture_output=True, text=True, encoding="utf-8", timeout=20)
            out, rerr, rc = r.stdout, normalizar(r.stderr), r.returncode
        ok = True
        motivo = ""
        if tipo == "ok":
            ok = c.returncode == 0 and rc == 0
        elif tipo == "panic":
            ok = c.returncode == 0 and rc != 0 and "panicked at" in rerr
        elif tipo == "test-ok":
            ok = c.returncode == 0 and rc == 0
        elif tipo == "test-fail":
            ok = c.returncode == 0 and rc != 0
        elif tipo == "error":
            ok = c.returncode != 0
        elif re.match(r"(test-)?E\d{4}", tipo):
            codigos = tipo.replace("test-", "").split(",")
            ok = c.returncode != 0 and all(f"error[{e}]" in err for e in codigos)
        else:
            ok, motivo = False, f"marcador desconocido {tipo}"
        if not ok and not motivo:
            motivo = f"esperado {tipo}; compilación={c.returncode} ejecución={rc}\n{err[:600]}{rerr[:300]}"
        # Comparaciones con bloques esperados
        if ok and ("salida", ident) in esperados:
            if out.strip() != esperados[("salida", ident)].strip():
                ok, motivo = False, f"salida distinta:\n--- real\n{out}\n--- doc\n{esperados[('salida', ident)]}"
        if ok and ("panico", ident) in esperados:
            esperado = esperados[("panico", ident)]
            for l in esperado.strip().split("\n"):
                l = normalizar(l).strip()
                if l and l not in (rerr + out):
                    ok, motivo = False, f"línea de pánico no encontrada: {l!r}\n{rerr}"
                    break
        if ok and ("error", ident) in esperados:
            for l in esperados[("error", ident)].split("\n"):
                l2 = normalizar(l).rstrip()
                if l2.strip() in ("", "...") or l2.strip().startswith("(") :
                    continue
                if l2 not in err:
                    ok, motivo = False, f"línea de error no encontrada: {l2!r}"
                    break
        resultados[ident] = ok
        estado = "OK  " if ok else "FALLO"
        print(f"{estado} {ident:12} (línea {linea}) {tipo}")
        if not ok:
            fallos += 1
            print("      " + motivo.replace("\n", "\n      "))
    usados = {k[1] for k in esperados}
    huerfanos = usados - set(resultados)
    for h in sorted(huerfanos):
        print(f"AVISO: bloque esperado {h} sin código asociado")
    print(f"\nBloques rust verificados: {len(resultados)}; fallos: {fallos}; sin marcador: {sin_marca}")
    sys.exit(1 if fallos else 0)


if __name__ == "__main__":
    main()
```
