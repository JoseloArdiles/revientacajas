# Sistemas de juego y progresión

> Ajustada al canon 1.2 el 18-12-2026 (tarea FP3). Los nombres, las rutas y las cifras siguen
> `docs/plan/canon.md`; donde esta sección conserva un nombre antiguo es para explicar un cambio.
> Aplica también la decisión FP9 del 18-12-2026 (plan 1.5): no hay probadores externos, y las
> pruebas de juego son sesiones del propio usuario con su diario y, tras publicar, los datos de uso.

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Revientacajas: el golpe del siglo**, el videojuego para aprender Rust jugando.
> Sección del plan maestro: bucles de juego, mecánicas de la cerradura, economía del botín,
> progresión, dominio y repaso espaciado, modos de juego, logros, métricas, recompensas
> cosméticas, ajustes, modelo de guardado y riesgos de diseño.
>
> Redactado el 16 de diciembre de 2026. Fuentes de verdad leídas completas antes de escribir:
> `arquitectura-decision.md` (arquitectura C+), `direccion-creativa.md` («Esmalte y pan de oro»)
> y `pedagogia-temario.md` (temario de 17 capítulos y Leitner de 6 cajas).
>
> Marcas: **[verificado]** se comprobó en esta máquina (rustc 1.100.0, Python 3.15) o en la
> fuente original; **[estimación]** es una cifra de partida que se recalibra con pruebas de juego;
> **[sin verificar]** hay que confirmarlo antes de usarlo; **[decisión abierta]** la decide el
> usuario u otra sección.

---

## Índice

0. [Resumen de decisiones](#0-resumen-de-decisiones)
1. [Reconciliación con las otras secciones](#1-reconciliación-con-las-otras-secciones)
2. [Los tres bucles](#2-los-tres-bucles)
3. [La cerradura: mecánicas detalladas](#3-la-cerradura-mecánicas-detalladas)
4. [Progresión](#4-progresión)
5. [Modos de juego](#5-modos-de-juego)
6. [Catálogo de logros (insignias)](#6-catálogo-de-logros-insignias)
7. [Barras de progreso, estadísticas e historial](#7-barras-de-progreso-estadísticas-e-historial)
8. [Recompensas cosméticas](#8-recompensas-cosméticas)
9. [Catálogo de ajustes](#9-catálogo-de-ajustes)
10. [Modelo de datos del guardado y eventos](#10-modelo-de-datos-del-guardado-y-eventos)
11. [Riesgos de diseño y pruebas de juego](#11-riesgos-de-diseño-y-pruebas-de-juego)
12. [Desviaciones propuestas](#12-desviaciones-propuestas)
13. [Pendientes y dependencias](#13-pendientes-y-dependencias)
14. [Verificación y fuentes](#14-verificación-y-fuentes)
- [Apéndice A. Código de referencia verificado](#apéndice-a-código-de-referencia-verificado)

---

## 0. Resumen de decisiones

Las filas llevan el prefijo `SJ` (antes `S1` a `S15`) para no confundirlas con los *spikes* `S1` a
`S12` (canon K119).

| # | Tema | Decisión |
|---|---|---|
| SJ1 | Unidad de juego | Una **rueda** es un reto. Una **caja** tiene de 4 a 6 ruedas. Un **distrito** tiene 3 cajas obligatorias, 1 **caja blindada** opcional (en 12 distritos) y la **caja del distrito** (el jefe del temario). Retirar el pestillo del distrito exige abrir la caja del distrito. |
| SJ2 | Fallar | Siempre sale la explicación (ficha del Escribano o linterna de Montero, más la lámina). La rueda **vuelve con otra combinación** (una variante del mismo concepto, nunca la misma pregunta) después de 2 ruedas. Se pierde botín, **nunca** progreso, llaves talladas, rango ni pestillos. |
| SJ3 | Alarmas | 3 pilotos por caja. Cada fallo enciende uno. Afectan solo al botín: bajan la prima de la caja y, al tercero, salta la **alarma general** y la mitad de la bolsa de esa caja se cae al suelo. Nada se reinicia. |
| SJ4 | Anti-adivinanza | El botín de la rueda baja al 40 % tras un fallo y al 60 % tras «No lo sé todavía» (sin piloto). Con 4 opciones, adivinar rinde menos que admitir que no se sabe; con algo de conocimiento (p ≥ 0,34) compensa responder. «¿Compila?» siempre tiene segundo paso y hay una **pregunta del porqué** en 1 de cada 3 ruedas. Esperanzas comprobadas con pruebas en Rust **[verificado]**. |
| SJ5 | Pistas | Las **pistas** del Tuerto son 3, siempre en orden: **Estetoscopio** (concepto), **Rayos X** (dónde mirar y lámina en ese punto) y **Chuleta** (ejemplo resuelto parecido). No se pagan con monedas: el Tuerto **se lleva una parte del botín de esa rueda** (25 %, 50 %, 75 % en dificultad Oficial). Por eso nunca pueden quedar bloqueadas por falta de dinero. |
| SJ6 | Tres medidas | **Botín** (monedas: precisión, se gasta en cosméticos), **Oficio** (experiencia: esfuerzo por aprender, nunca baja, da el rango) y **Dominio** (el llavero: memoria real por concepto). Ninguna se compra con otra. |
| SJ7 | Economía | Fuentes: ruedas, primas de caja, caja del distrito, repaso, golpe del día. Sumideros: mercado de cosméticos del Tuerto, silenciador y **obras de Herrumbre** (mejoras visuales de la ciudad). Nada didáctico cuesta dinero. Unas 10 900 monedas al acabar la historia frente a un catálogo de 22 090 **[estimación]**. |
| SJ8 | Rango | 12 rangos por oficio, del «Billete de ida» a la «Llave maestra de Herrumbre» (este último, con el reto final). Nombres neutros por defecto y formas en femenino o masculino si el jugador lo elige. Después, estrellas de oficio sin límite. |
| SJ9 | Dominio | Leitner de 6 cajas por concepto del temario, con tres ajustes: subida limitada a una por día desde la caja 2, acertar la variante tras un fallo no sube y **caída amortiguada** (un fallo desde la caja 4 o 5 deja la llave en la 2, no en la 1). «No lo sé todavía» es mejor que un fallo: no sube y, desde la caja 3, baja una (K86). Código de referencia con 20 pruebas **[verificado]**. |
| SJ10 | Llavero | Una llave por concepto en 16 aros (uno por parada). Talla: **en bruto**, **tallada** (1 a 3 dientes), **pulida** (dominada), **consolidada** (caja 5). Óxido aparte: **leve, medio o fuerte** según el retraso del repaso. El óxido es solo un recordatorio: nunca baja la caja ni quita nada. |
| SJ11 | Modos | Historia, Repaso («El trabajito de la noche»), Práctica libre (la mesa de trabajo), Golpe del día (sin rachas), Contrarreloj («La ronda del sereno», apagado por defecto), Taller (escritorio) y Modo clásico (la máquina del Tuerto y el juego de terminal original). |
| SJ12 | Logros | 118 insignias en 7 categorías; el 78 % premia aprender (leer la ficha, usar la manivela, arreglar tras fallar, repasar, leer el Libro, dominar). Ninguna exige velocidad (salvo 2 del contrarreloj, que no cuentan si el modo está apagado), días seguidos ni un modo de dificultad. |
| SJ13 | Dificultad | **Aprendiz**, **Oficial** (por defecto) y **Maestro**, cambiables en cualquier momento sin perder nada. Además, un **ajuste automático** transparente que elige variantes más guiadas o más exigentes para mantener el acierto al primer intento entre el 70 % y el 85 %. |
| SJ14 | Ajustes | Las entradas de §9 (en la versión anterior, 85 en 9 grupos), más los atajos, ordenadas en las **10 secciones del canon** (d.14, K65): Aspecto, Lectura, Movimiento, Sonido, Juego, Tu perfil, Accesibilidad, Tus datos, Taller (solo escritorio) e Información. Cada una con valores, valor por defecto y lugar de guardado: los que cambian reglas viven en la partida (Rust); los de presentación, en `localStorage` (TypeScript), por partida (K94). |
| SJ15 | Guardado | `Partida` versionada (`version: 1`) con migraciones puras `Value -> Value`, copia antes de migrar, tamaño acotado (≤ 300 KB tras un año **[estimación]**) y motor de logros declarativo (`logros.toml` + 9 tipos de condición) alimentado por **hechos** que emite el núcleo. |

---

## 1. Reconciliación con las otras secciones

Las tres secciones de referencia se escribieron en paralelo y usan algunos nombres distintos para
la misma cosa. El temario lo prevé: «Si la sección de narrativa o de diseño de juego fija otros
nombres, se sustituyen sin cambiar la mecánica» (`pedagogia-temario.md`, §0). Esta sección fija
los nombres del mundo de `direccion-creativa.md` y conserva la mecánica del temario.

### 1.1 Tabla de equivalencias

Desde el canon (`canon.md`, b), los nombres los fija el canon. Esta tabla queda como historia de
cómo se reconciliaron los nombres del temario; los nombres antiguos de la columna izquierda ya no se
usan.

| En el temario | En el juego (esta sección) | Por qué |
|---|---|---|
| El Perito (el compilador) | **El Escribano** | Nombre fijado en la dirección creativa (§2.6). |
| Pista 2 «linterna» | **Rayos X** | La linterna es la firma de la inspectora Montero (pánicos al ejecutar). Usarla también para una pista mezclaría «compilar» con «ejecutar», que es justo lo que las láminas deben separar. |
| Pista 3 «ganzúa» | **Chuleta** | La dirección creativa ya la define («un ejemplo resuelto parecido, no igual») y encaja con «el Tuerto vende maneras de mirar, no soluciones». El contenido por tipo de reto del temario (§4.3) se conserva como contenido de la chuleta. |
| Seguridad «1 a 3 ganzúas» | **Lo sé / Creo que sí / Lo dudo** | Palabras en vez de iconos que ya significan otra cosa; el icono de ganzúa puede acompañar. |
| Concepto «con polvo» | **Llave oxidada** (óxido medio o fuerte) | La metáfora del llavero de la dirección creativa. Misma regla: el retraso supera el intervalo de su caja. |
| Capítulo | **Parada** o **distrito** | La Línea 1 del tranvía. |
| Golpe (6 a 10 cerraduras) | **Caja** (4 a 6 ruedas) | Una rueda por reto, como en una cerradura de combinación. Ver §1.3. |
| Jefe del capítulo (`Jxx`) | **Caja del distrito** | Con la apertura completa (único momento orquestado). |
| «El trabajito de la noche» | Nombre del **modo Repaso** | Se conserva tal cual: encaja con el mundo. |
| «Noche libre» | Pantalla de repaso sin llaves pendientes | Se conserva. |
| Modo «Leyenda» (sin pistas, botín doble) | Dificultad **Maestro** (pistas más caras, botín ×1,5) | Ver §4.5 y la desviación DS4 en §12. |
| «El Almacén» como herramienta del taller | **Las láminas del Cuaderno** (antes «archivo de láminas», K18) | El motor de láminas no interpreta código arbitrario (`arquitectura-decision.md`, §4.8): solo reproduce guiones escritos y verificados. |
| «Calor policial» (cap. 9) | No se adopta | El repaso no tiene alarmas desde el principio (§5.2). La recompensa de esa caja del distrito pasa a ser un trofeo. |
| Racha flexible del repaso diario | **No hay rachas** | Anti-pilar de la dirección creativa: «nada de rachas que culpabilizan». Se cuenta el total de noches trabajadas, que nunca baja. Desviación D1. |

### 1.2 Paradas de la Línea 1 y capítulos del temario

La dirección creativa tiene un prólogo, 15 distritos y el Banco Central; el temario tiene 17
capítulos (0 a 16) y el proyecto final. La única diferencia de corte es que el temario separa
préstamos (cap. 6) y *slices* (cap. 7) y la ciudad los junta en el **Archivo Municipal** (Libro
4.2 y 4.3). Se resuelve con **dos salas** dentro del Archivo (K10), la sala «Ventanillas de
consulta» (`p06a`) y la «Sala de recortes» (`p06b`), cada una con sus cajas, y un solo pestillo.

| Parada | Distrito | Capítulo del temario | Libro | Conceptos | Retos en el banco | Cajas obligatorias (ruedas) | Caja blindada | Caja del distrito |
|---|---|---|---|---|---|---|---|---|
| 0 | Estación del Norte (prólogo) | 0 «La entrevista» | 1, 2, 3.4 | 9 | 17 | Taquilla de la estación (caja 1; juego clásico, sin Rust) + 2 huchas (4 + 4) | No | J00 «La prueba de la banda» |
| 1 | Barrio de los Casilleros | 1 | 3.1 | 9 | 30 | Hucha 4, fuerte 5, fuerte 5 | Sí (6) | J01 |
| 2 | Mercado de Pesos y Medidas | 2 | 3.2 | 9 | 35 | 4, 5, 5 | Sí (6) | J02 |
| 3 | Calle de los Oficios | 3 | 3.3, 3.4 | 8 | 30 | 4, 5, 5 | Sí (6) | J03 |
| 4 | Cocheras del Tranvía | 4 | 3.5 (y 2) | 10 | 35 | 4, 5, 5 | Sí (6) | J04 |
| 5 | El Puerto | 5 | 4.1 | 9 | 40 | 4, 5, 5 | Sí (6) | J05 |
| 6 | El Archivo Municipal | 6 (sala «Ventanillas de consulta») y 7 («Sala de recortes») | 4.2, 4.3 | 7 + 7 | 40 + 30 | Por sala: 4, 5, 5 | Sí (6, mixta) | Caja de la sala «Ventanillas de consulta» (J06) + caja del distrito (J07) |
| 7 | La Jefatura | 8 | 5 | 8 | 35 | 4, 5, 5 | Sí (6) | J08 |
| 8 | Casino Oriente | 9 | 6 | 10 | 40 | 4, 5, 5 | Sí (6) | J09 |
| 9 | El Ayuntamiento | 10 | 7 | 8 | 25 | 4, 4, 4 | No | J10 |
| 10 | Gran Hotel Continental | 11 | 8 | 10 | 40 | 4, 5, 5 | Sí (6) | J11 |
| 11 | Correos y Telégrafos | 12 | 9 | 9 | 35 | 4, 5, 5 | Sí (6) | J12 |
| 12 | Barrio de los Gremios | 13 | 10.1, 10.2 | 9 | 35 | 4, 5, 5 | Sí (6) | J13 |
| 13 | La Torre del Reloj | 14 | 10.3 | 7 | 25 | 4, 4, 4 | No | J14 |
| 14 | La Maqueta | 15 | 11 | 9 | 25 | 4, 4, 4 | No | J15 |
| 15 | La Conservera del Muelle | 16 | 13 | 10 | 40 | 4, 5, 5 | Sí (6) | J16 |
| ★ | Banco Central | Proyecto final (6 fases) | 12 y todo | — | 6 fases | La cámara: 6 fases como ruedas | — | Fase 6 «El gran golpe»: tu propia cerradura |

**Recuento [estimación]:** 226 ruedas obligatorias y 72 opcionales. Cada rueda tiene **al menos
2 variantes** (mismo concepto principal, código distinto y, si se puede, tipo de reto distinto).
Con 298 ranuras saldrían unas 600 variantes; el banco canónico tiene **557 retos** (580 piezas
evaluables con las 17 cajas del distrito y las 6 fases del Banco; canon d.1, K25) y alcanza porque,
desde la parada 6, 1 o 2 ruedas de cada caja son **intercaladas** y toman variantes de paradas
anteriores. Se confirma al repartir los retos en ranuras (§13). Las variantes de la caja blindada
también alimentan el repaso.

**El MVP cumple las dos variantes desde el primer día** [usuario FP12, K97; antes, 555 retos y 578
piezas]: 73 retos, 17 del prólogo (dos por cada una de las 8 ranuras de sus huchas, más R00.6,
que se usa dentro de `J00`) y 28 en cada una de las paradas 1 y 2 (14 ranuras cada una). En el
prólogo, **la taquilla de la estación cuenta como caja 1**: tiene 4 cajas, como las demás paradas
(taquilla, dos huchas y `J00`) [usuario FP12, K103].

### 1.3 Anatomía de un distrito

```mermaid
flowchart LR
  B["El plan del Jefe<br/>5 a 8 min, con 2 preguntas<br/>«sin chuleta» al final"] --> H["Caja 1: hucha<br/>4 ruedas, N1 60 % / N2 40 %"]
  H --> F1["Caja 2: caja fuerte<br/>5 ruedas, N1 20 / N2 60 / N3 20"]
  F1 --> F2["Caja 3: caja fuerte<br/>5 ruedas, N2 50 / N3 50"]
  F2 --> R{"¿Todas las llaves<br/>del distrito en caja 2<br/>o más?"}
  R -- "sí" --> J["Caja del distrito<br/>(jefe: web o escritorio)"]
  R -- "todavía no" --> E["Revisión del Jefe<br/>un ensayo corto sin alarmas<br/>de las llaves flojas"]
  E --> J
  F2 -.-> C["Caja blindada (opcional)<br/>6 ruedas, N2 30 / N3 70<br/>más botín"]
  C -.-> R
  J --> P["Apertura completa<br/>pestillo retirado<br/>insignia del distrito"]
```

- **Orden de las cajas.** La primera caja abre la segunda y así sucesivamente (la curva del
  temario, §6.5, va de reconocer a analizar). Las cajas ya abiertas se pueden repetir cuando se
  quiera (botín de repetición, §3.11).
- **La revisión del Jefe nunca bloquea.** Es la puerta del temario («¿conceptos del capítulo en
  caja 2 o más?», §1.2), pero con una salida garantizada: un único ensayo de 2 ruedas por llave
  floja, sin alarmas ni botín. Al terminarlo, la caja del distrito se abre **acierte o no**. Se
  puede saltar con «Ir a la caja del distrito igualmente».
- **La caja blindada es opcional** (K09) y aparece en el plano con su muesca de anillo en línea
  discontinua. Sirve a quien quiere más práctica de nivel N3 antes de la caja del distrito y da el
  mejor botín por rueda.
- **Contador visible (K24):** «Caja 2 de 4». El denominador **cuenta la caja del distrito**, porque
  hace falta para retirar el pestillo; la caja blindada va aparte, «Caja blindada: sin abrir». En
  el Archivo Municipal se cuenta por sala («Ventanillas de consulta: caja 2 de 4»). La versión
  anterior de esta sección proponía «Caja 2 de 3» (desviación DS7, retirada).

---

## 2. Los tres bucles

### 2.1 Momento a momento: una rueda (de 40 segundos a 3 minutos)

```mermaid
flowchart TD
  L["Leer el código en la ventanilla<br/>(lámina visible solo si la dificultad lo da)"] --> D{"¿Lo tengo claro?"}
  D -- "no del todo" --> PI["Pedir pista al Tuerto<br/>Estetoscopio, rayos X o chuleta<br/>(se lleva parte del botín de esta rueda)"]
  PI --> D
  D -- "no lo sé" --> NS["«No lo sé todavía»<br/>sin piloto"]
  D -- "sí o creo que sí" --> S["Marcar seguridad (opcional)<br/>y girar el dial a una opción"]
  S --> PC["Probar combinación"]
  PC --> EV{"El Escribano lee"}
  EV -- "acierto" --> Q{"¿Toca la pregunta<br/>del porqué?"}
  Q -- "no" --> OK["La rueda encaja: clic<br/>botín a la bolsa"]
  Q -- "sí, y acierta" --> OK
  Q -- "sí, y falla" --> OKD["Encaja con dudas<br/>mitad de botín"]
  EV -- "casi (primer paso bien)" --> CA["Sin piloto<br/>explicación del motivo"]
  EV -- "fallo" --> AL["Piloto rojo<br/>ficha del Escribano o linterna de Montero<br/>«Tu respuesta»: por qué tentaba"]
  OK --> X["Explicación breve siempre<br/>(«Ver la lámina paso a paso» a un clic)"]
  OKD --> X
  NS --> XP["Explicación completa<br/>+ lámina con manivela"]
  CA --> XP
  AL --> XP
  XP --> V["La rueda vuelve con otra combinación<br/>después de 2 ruedas"]
  X --> N["Siguiente rueda"]
  V --> N
```

**Tiempos objetivo por rueda [estimación]:**

| Fase | N1 | N2 | N3 |
|---|---|---|---|
| Leer y pensar | 20-40 s | 40-90 s | 60-150 s |
| Responder (dial, hueco, ordenar) | 5-10 s | 10-30 s | 20-60 s |
| Leer el resultado tras acertar | 5-15 s | 10-20 s | 10-30 s |
| Leer la ficha y la lámina tras fallar | 40-90 s | 60-120 s | 90-180 s |

**Estados de una rueda:**

```mermaid
stateDiagram-v2
  [*] --> Desalineada
  Desalineada --> Actual: le toca el turno
  Actual --> Alineada: acierto (con o sin pistas, con o sin dudas)
  Actual --> EnEspera: fallo, «casi» o «No lo sé todavía»
  EnEspera --> Actual: pasan 2 ruedas y vuelve con otra variante
  Alineada --> [*]
  note right of EnEspera
    Muesca roja en la rueda y el texto
    «Vuelve después de la rueda 5».
    El factor de botín baja (§3.11).
  end note
```

### 2.2 Sesión: una caja y un distrito (de 15 a 45 minutos)

Una sesión típica son **2 o 3 cajas** (unos 25 minutos) con un repaso corto al principio si hay
llaves vencidas. Cada caja termina en un **punto de parada natural**: la ficha de resumen ofrece
seguir o volver al plano con el mismo peso visual y sin cuenta atrás.

```mermaid
flowchart TD
  A["Abrir el juego<br/>portada: «Seguir el golpe»"] --> R{"¿Hay llaves vencidas?"}
  R -- "sí" --> RO["Aviso tranquilo en la portada:<br/>«3 llaves piden repaso. Unos 4 minutos.»<br/>[Repasar ahora] [Seguir el golpe]"]
  R -- "no" --> PL
  RO --> PL["Plano de la Línea 1"]
  PL --> BR{"¿Distrito nuevo?"}
  BR -- "sí" --> BF["El plan del Jefe"]
  BR -- "no" --> CJ
  BF --> CJ["Caja: 4 a 6 ruedas"]
  CJ --> AP["Girar la manivela: apertura<br/>(corta en cajas normales)"]
  AP --> FR["Ficha de resumen"]
  FR --> DEC{"¿Seguir?"}
  DEC -- "Siguiente caja" --> CJ
  DEC -- "Volver al plano" --> PL
  FR -. "tras 60 min de juego" .-> PA["Sugerencia de pausa, una vez<br/>«Buen momento para descansar:<br/>todo queda guardado»"]
```

**Ficha de resumen tras abrir una caja:**

```
╭─ Caja fuerte abierta ────────────────────────────────────────────────────────╮
│  El Puerto, caja 2 de 4                                                       │
│                                                                               │
│  Ruedas            5 de 5, 4 al primer intento                                │
│  Alarmas           1 (la rueda 3: mover un String)                            │
│  Botín             61 monedas + prima de 6                     total 67       │
│  Oficio            +73                         Ganzúa fina: 210 para el rango │
│                                                                               │
│  Llaves de esta caja                                                          │
│    Mover al asignar          tallada, 2 dientes                               │
│    Copy y fotocopias         tallada, 1 diente      repaso mañana             │
│    Clonar                    tallada, 2 dientes                               │
│                                                                               │
│  Lo que te costó: mover un String. Lo repasarás mañana con otro código.       │
│                                                                               │
│      [ Siguiente caja ]        [ Volver al plano ]                            │
╰───────────────────────────────────────────────────────────────────────────────╯
```

Reglas de la sesión:

- **Salir a mitad de una caja** conserva las ruedas ya alineadas y el botín de la bolsa; al
  volver, la caja sigue donde estaba (la confirmación de la dirección creativa, §9.4, se ajusta:
  «Esta caja te esperará como la dejaste»). Desviación menor D8.
- **Primera sesión:** alias, forma de nombrarte (neutra por defecto), dificultad con una frase de
  explicación cada una y vista previa del modo de color. Después, el prólogo. Menos de 2 minutos.
- **Sugerencia de pausa:** como mucho una por sesión, no bloquea y se puede apagar (§9.5).

### 2.3 Meta: la ciudad, el llavero, los logros y el Banco Central (semanas)

```mermaid
flowchart LR
  subgraph DIA["Cada día (opcional, 5 a 15 min)"]
    TN["El trabajito de la noche<br/>(repaso de llaves vencidas)"]
    GD["Golpe del día<br/>(5 ruedas mezcladas, un sello)"]
  end
  subgraph HIS["Historia (unas 31 h)"]
    DI["Distritos 0 a 15"] --> PE["Pestillos retirados<br/>(15)"]
    PE --> BC["Banco Central<br/>giro y reto final"]
  end
  subgraph CRE["Lo que crece y no se pierde"]
    LL["Llavero<br/>(dominio por concepto)"]
    RA["Rango<br/>(oficio)"]
    IN["Estuche de insignias"]
    CI["Ciudad: ventanas encendidas<br/>y obras pagadas con botín"]
  end
  DI --> LL
  TN --> LL
  GD --> LL
  DI --> RA
  TN --> RA
  DI --> IN
  TN --> IN
  DI --> CI
  LL -. "llaves que se oxidan" .-> TN
  BC --> NL["Noches libres<br/>(repaso, golpe del día,<br/>contrarreloj, taller)"]
```

**Qué hace volver sin manipular:** la historia (qué hay en el Banco), el llavero (ver llaves
pulirse), la ciudad que se ilumina distrito a distrito, la curiosidad por la siguiente lámina y
el aviso tranquilo de llaves vencidas **dentro** del juego. **Qué no se usa nunca:** rachas,
notificaciones insistentes, ofertas por tiempo limitado, cajas de botín aleatorias, comparación
con otras personas, castigo por ausencia.

### 2.4 Cómo encajan los bucles

| Bucle | Duración | Decisión del jugador | Lo que se lleva | Lo que lo cierra |
|---|---|---|---|---|
| Rueda | 40 s a 3 min | Qué responder, si pedir pista, si admitir que no lo sabe | Una explicación siempre; botín; oficio | El clic de la rueda o la ficha |
| Caja | 6 a 12 min | Seguir o parar; usar silenciador | Llaves talladas; prima de caja | La apertura (corta) y la ficha de resumen |
| Distrito | 1 a 2,5 h | Orden de cajas, caja blindada, prueba de acceso | Pestillo, insignia, trofeo | La apertura completa |
| Día | 5 a 45 min | Repasar, golpe del día, seguir la historia | Llaves desoxidadas, sello | «Noche libre» o la ficha del repaso |
| Meta | Semanas | Qué distrito, qué cosmético, qué modo | Rango, llavero pulido, ciudad | El Banco Central y, después, las noches libres |

---

## 3. La cerradura: mecánicas detalladas

### 3.1 Ruedas, ranuras y variantes

- **Ranura.** En el contenido, cada caja declara sus ranuras: concepto principal, nivel (N1, N2,
  N3) y la lista de variantes. Una variante es un reto completo del banco (formato del apéndice A
  del temario) con el mismo concepto principal.
- **Rueda.** Lo que ve el jugador: la ranura con la variante elegida para esta vez. La elección la
  hace el núcleo (`nucleo::seleccion`, §4.6) con la semilla de la partida: dos partidas con la
  misma semilla y las mismas respuestas ven lo mismo (se puede reproducir un fallo de diseño).
- **Orden.** Las ruedas se juegan en orden. Si una rueda falla, pasa **al final de la cola con dos
  ruedas por delante** (o al final, si quedan menos). En la última rueda, la variante sale justo
  después de la explicación, tras una pantalla de «Refuerzo» de un ejemplo resuelto: así siempre
  hay un poco de espacio entre ver la respuesta y volver a responder.
- **Variantes tras un fallo.** Nunca la misma pregunta. Preferencia: mismo concepto, **tipo de reto
  distinto**, código distinto. Si la ranura solo tiene una variante más, se usa esa; si no queda
  ninguna sin ver en la caja, se usa la menos reciente con **opciones barajadas** y nombres o
  valores cambiados cuando el reto es una plantilla paramétrica (verificada en CI, como dice el
  temario, §6.4).
- **Opciones barajadas** en cada presentación (también en el repaso). La posición de la respuesta
  correcta nunca enseña nada.
- **Ruedas intercaladas.** Desde la parada 6, entre 1 y 2 ruedas de cada caja son de paradas
  anteriores (el 30 % del temario, §6.5), elegidas entre llaves en cajas 1 a 3. Llevan una
  etiqueta con su origen («Del Puerto») para que no parezcan fuera de lugar.

### 3.2 La caja en pantalla (HUD)

Complementa el boceto de la dirección creativa (§3.A) con la bolsa, la cola de ruedas y los
botones nuevos.

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ placa de latón ─────────────╮                    Bolsa 54     Monedas 340     ⚙    │
│ │ El Puerto                   │                    Alarmas  ●  ○  ○                   │
│ │ Caja fuerte 2 de 4          │                                       Cuaderno       │
│ ╰─────────────────────────────╯                                                       │
│ ╭─ ventanilla de código ───────────────────────╮ ╭─ lámina (si la dificultad la da) ─╮ │
│ │  1  fn main() {                              │ │  (estado hasta la línea 3)         │ │
│ │  2      let botin = String::from("oro");     │ │                                    │ │
│ │  3      let maleta = botin;                  │ │                                    │ │
│ │  4      println!("{botin}");                 │ │                                    │ │
│ │  5  }                                        │ │                                    │ │
│ ╰──────────────────────────────────────────────╯ ╰────────────────────────────────────╯ │
│  ¿Compila este código?                                         ╭─────────╮             │
│   ( ) Sí, compila                                              │  dial   │  ruedas     │
│   (•) No compila                                               ╰─────────╯  ◉ ◉ ◍ ○ ○  │
│                                                                                       │
│  Tu seguridad   ( ) Lo sé   (•) Creo que sí   ( ) Lo dudo                             │
│                                                                                       │
│  [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]            │
│                                                                                       │
│  La rueda 3 vuelve después de la rueda 5.                                             │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Bolsa:** botín ganado en esta caja que aún no está en el monedero. Pasa al monedero al girar la
  manivela (las monedas «cuentan hacia arriba» en la apertura, §5.2 de la dirección creativa).
- **Ruedas:** `◉` alineada, `◍` en espera (muesca roja: vuelve más tarde), `○` por jugar. Texto
  equivalente: «Ruedas alineadas: 2 de 5. La rueda 3 vuelve después de la rueda 5.»
- **Alarmas:** tres pilotos con forma propia y texto («Alarmas: 1 de 3»).
- **Paso 2 de «¿Compila?»:** tras elegir, la misma zona pregunta el motivo (o la salida, si
  compila). El dial apunta siempre a la opción elegida.

### 3.3 Alarmas

| Alarmas en la caja | Pilotos | Sonido (cajas normales / caja del distrito) | Prima de la caja al abrirla | Bolsa | Qué más pasa |
|---|---|---|---|---|---|
| 0 | Apagados | — | **+25 %** | Intacta | Opta a «Manos limpias» si además no hubo pistas |
| 1 | 1 rojo | Campanilla de recepción / timbre corto | **+10 %** | Intacta | — |
| 2 | 2 rojos | Campanilla / timbre | 0 % | Intacta | Si los dos fallos son del mismo concepto, llega el refuerzo de Reme (gratis) |
| 3 | 3 rojos: **alarma general** | Campanilla doble / timbre largo (desactivable) | 0 % | **Se cae la mitad, una sola vez** | Reme propone «Bajar una marcha» (abajo) |
| 4 o más | Siguen 3 | Campanilla suave | 0 % | No se cae más | Nunca se castiga dos veces |

**Bajar una marcha.** Tras la alarma general, Reme ofrece: «¿Bajamos una marcha? El resto de la
caja sin alarmas y con ruedas más guiadas.» Si se acepta: no se encienden más pilotos, las
variantes restantes se eligen de nivel N1 o N2 y su botín va al 50 %. Las llaves se registran
igual (el dominio no depende de la marcha). Se puede rechazar sin consecuencias.

**Qué enciende un piloto:** una respuesta incorrecta en un reto cerrado (tipos T01 a T12).
**Qué no lo enciende nunca:** «No lo sé todavía», el «casi» de los retos de dos pasos, fallar la
pregunta del porqué, pedir pistas, un error de compilación o una prueba que falla en el taller,
quedarse pensando el tiempo que haga falta.

**Dónde hay alarmas:**

| Lugar | Pilotos | Alarma general | Notas |
|---|---|---|---|
| Cajas de la historia | Sí | Sí | |
| Caja del distrito (fases cerradas, web) | Sí | Sí | Timbre largo, desactivable (§9.4) |
| Caja del distrito en modo escritura (escritorio) | No | No | Compilar y fallar es la práctica normal de programar |
| Revisión del Jefe, prueba de acceso | No | No | Son diagnóstico |
| Repaso («El trabajito de la noche») | **No** | No | Recordar con poca presión rinde más; fallar el repaso es información |
| Golpe del día | Sí | No | La bolsa nunca se cae |
| Práctica libre, láminas del Cuaderno | No | No | |
| Contrarreloj | No | No | La presión ya la pone el tiempo |

**Por dificultad:** en **Aprendiz** los pilotos se encienden (es información) pero no cuestan nada:
la prima es siempre del 25 % y la bolsa no se cae. En **Maestro** la prima solo existe con 0
alarmas (+25 %). El **silenciador** (§3.10) evita un piloto si la combinación falla.
[usuario FP13, regla 3]

### 3.4 Qué pasa al fallar

Orden fijo. Cumple el pilar «Fallar enseña» y el principio del flujo de datos: el evento
`ExplicacionLista` llega siempre (`arquitectura-decision.md`, §4.2).

1. **Al instante (≤ 300 ms):** el piloto rojo late dos veces, suena el carro de la máquina de
   escribir y la capa de melodía baja 4 segundos. Sin sacudidas de pantalla ni destellos.
2. **La explicación** aparece en la columna de la lámina, sin tapar el código:

   | Qué falló | Quién lo explica | Qué se ve |
   |---|---|---|
   | Dijo que compila y no compila | **El Escribano** | Ficha con el artículo (`E0382`), líneas marcadas, «Cómo arreglarlo», mensaje original de `rustc` plegado (o desplegado según el ajuste §9.5) |
   | El programa entra en pánico al ejecutar | **La inspectora Montero** | Cono de linterna sobre la línea, el mensaje real del pánico, lámina del estado en ese instante |
   | Predijo una salida distinta | **Reme** | Salida real y la escrita lado a lado, con las diferencias marcadas con forma y color; ejecución paso a paso |
   | Eligió mal un tipo, una firma, una línea o un patrón | **Reme** (y el Escribano si hay un error asociado) | Una frase por fila o por elección; lámina |

3. **«Tu respuesta»:** por qué tentaba la opción elegida (*feedback* por distractor del temario).
   Si la opción corresponde a una concepción errónea ya vista dos veces, se anota en el Cuaderno
   y se programa su par de contraste (temario, §6.6).
4. **Reme**, solo las tres primeras veces de cada concepto o tras dos fallos seguidos: una frase
   que normaliza («Esto le cuesta a todo el mundo») o el modo «explícamelo como a Ferro».
5. **Botones:** «Ver la lámina paso a paso» (abre la lámina con la manivela en el código del propio reto; es el
   botón principal si aún no se ha abierto) y «Siguiente rueda». Debajo: «Esta rueda volverá
   después de la rueda 5 con otro código». Si era la última rueda: «Volver a intentarlo».
6. **Lo que se registra:** el concepto pasa por `registrar(Fallo)` (§4.7), el malentendido suma
   uno, los contadores de lectura se actualizan cuando la ficha se lee (§10.6).
7. **Lo que no se pierde nunca:** ruedas ya alineadas, monedas del monedero, llaves talladas,
   rango, oficio, pestillos, insignias. La bolsa solo se reduce con la alarma general.

### 3.5 «No lo sé todavía» y «casi»

- **«No lo sé todavía»** está siempre visible junto a «Probar combinación» (tecla `N`). Abre la
  explicación completa sin piloto; la rueda vuelve después con otra variante al **60 %** del botín.
  Para el dominio es **mejor que un fallo** (K86): la llave no sube; desde la caja de Leitner 3
  baja una; en la 1 o la 2 se queda; y vuelve al repaso mañana. Así la salida honesta nunca queda
  por debajo de adivinar (§4.7). Copy al pulsarlo: «Bien visto. Vamos a mirarlo juntos.» Nunca
  «Te has rendido».
- **«Casi»** en los retos de dos pasos (¿Compila? y algunos de leer la ficha del Escribano o señalar): primer
  paso bien y segundo mal. Sin piloto; explicación del motivo; la variante vuelve al 60 %. Copy:
  «Casi. Has visto que no compila, pero el motivo es otro: …». Para el dominio, fallo (lo que se
  evalúa es el porqué).

### 3.6 Seguridad: «Lo sé», «Creo que sí», «Lo dudo»

Selector opcional bajo las opciones (temario, §1.1, metacognición). Visible desde la parada 1; se
puede ocultar (§9.5). En los retos de elegir N1 y N2, un acierto al primer intento solo es limpio
con «Lo sé» o «Creo que sí» y la pregunta del porqué bien, si sale (K86). Si el selector está
oculto, en esos retos la pregunta del porqué sale siempre; en los demás, cuenta como «Creo que sí».

| Seguridad | Si acierta | Si falla | Botín |
|---|---|---|---|
| Lo sé | Acierto limpio | **Hipercorrección:** «Marcaste “Lo sé” y no era así. Apúntalo: esto se recuerda muy bien después.» (texto neutro de plan 4.7, K102) El concepto pasa al principio del próximo repaso | Sin efecto |
| Creo que sí | Acierto limpio | Fallo normal | Sin efecto |
| Lo dudo | **Con dudas** (no sube de caja) | Fallo normal, mensaje amable | Sin efecto |

La seguridad **no toca el botín** a propósito: así no hay ningún incentivo para mentir y la
métrica de calibración (§7.1) es honesta.

### 3.7 Anti-adivinanza: que probar al azar no compense ni enseñe menos

**Medidas (todas a la vez):**

| # | Medida | Qué evita |
|---|---|---|
| 1 | Tras un fallo, la rueda vuelve con **otra variante** y opciones barajadas | Probar las opciones una a una hasta acertar |
| 2 | El botín de la rueda baja al **40 %** tras un fallo y al **60 %** tras «No lo sé todavía» | Que adivinar sea rentable |
| 3 | «No lo sé todavía» sin piloto | Que la única salida a no saber sea tirar los dados |
| 4 | «¿Compila?» siempre en **dos pasos** (sí o no, y luego motivo o salida); el «casi» sin piloto | Las preguntas binarias, donde adivinar rinde un 50 % |
| 5 | **Pregunta del porqué** (§3.8) | Acertar por intuición sin entender |
| 6 | Las alarmas bajan la prima de la caja y la alarma general tira la mitad de la bolsa | Fallar «gratis» varias veces |
| 7 | Las pistas **no eliminan opciones** (desviación DS3 respecto al temario) | Usar pistas para reducir el azar en vez de para entender |
| 8 | Opción múltiple con **4 opciones**; con 3, la pregunta del porqué es obligatoria | El empate de esperanza con 3 opciones |
| 9 | Distractores escritos como **concepciones erróneas reales** (temario, §4.3, T01) | Opciones absurdas que se descartan solas |
| 10 | El dominio exige caja 4, **2 tipos de reto y 2 días** (temario, §6.2), y aciertos con dudas, con pistas o tras un fallo no suben | Pulir una llave por suerte: hacen falta 4 aciertos limpios espaciados; adivinándolos, (1/4)⁴ ≈ 0,4 % |
| 11 | Detección de tanteo y «Primero, tu corazonada» (abajo) | El tanteo rápido cuando alguien está cansado o agobiado |

**Esperanza de botín por estrategia** (dificultad Oficial, rueda de valor 100, suponiendo a favor
de quien adivina que después acierta la variante). Calculado con las funciones del apéndice A y
comprobado con pruebas **[verificado]**:

| Estrategia | Situación | Botín esperado | Pilotos esperados | ¿Se aprende? |
|---|---|---|---|---|
| Adivinar entre 4 opciones | No tiene ni idea | **55** | 0,75 | Solo si luego lee la ficha |
| «No lo sé todavía» y acertar la variante | No tiene ni idea | **60** | 0 | Sí: la explicación es lo primero que ve |
| Responder con un 40 % de acierto | Sabe algo | 64 | 0,60 | Sí |
| Responder con un 80 % de acierto | Lo sabe | 88 | 0,20 | Sí |
| Adivinar en «¿Compila?» de dos pasos (3 motivos) | No tiene ni idea | **56,7** | 0,50 | Poco |
| Adivinar entre 4 con pregunta del porqué en 1 de cada 3 ruedas | No tiene ni idea | **52,2** | 0,75 | Poco |
| (Prohibido en el diseño) adivinar una pregunta binaria suelta | No tiene ni idea | 70 | 0,50 | Nada: por eso no existe |

Regla que se deduce: **responder compensa cuando la probabilidad de acertar supera 1/3**
(100p + 40(1 − p) > 60). Con 4 opciones, el azar da 1/4: adivinar a ciegas pierde; saber un poco
ya gana. Las primas de caja y la alarma general amplían la diferencia.

**Detección de tanteo** (`nucleo::adaptacion`, sin efecto en el botín):

- **Ventana:** las últimas 6 respuestas de la sesión en retos de elegir (T01, T03, T07, T11, T12).
- **Señal:** 4 o más fallos **y** mediana del tiempo de respuesta por debajo del 35 % de la lectura
  estimada del reto. La lectura estimada sale del contenido: palabras del enunciado entre 3,3 por
  segundo más 3 segundos por línea de código **[estimación]**; `xtask` la calcula y la guarda en el
  JSON del distrito.
- **Respuesta (como mucho una vez por sesión):** Reme: «Para un momento. Probar al tuntún sale más
  caro que decir "No lo sé todavía", y no te deja nada. ¿Te enseño la lámina?». Durante las 3
  ruedas siguientes se activa **«Primero, tu corazonada»**: las opciones aparecen después de pulsar
  «Ya tengo una idea» (en «¿Compila?» se pide primero sí o no, sin ver motivos), y la pregunta del
  porqué sale siempre.
- **Nunca:** bloquear, esperas forzadas, contadores de tiempo visibles, mensajes que culpen.
- **Calibración:** los umbrales (4 de 6, 35 %) se ajustan con las pruebas de juego (§11.3).

### 3.8 La pregunta del porqué

Tras un acierto, antes de que la rueda encaje, el Escribano pide la razón: «Conforme. Dígame por
qué.» Tres razones: la buena y dos concepciones erróneas (cada reto las trae escritas en el
contenido, campo `porques`; si un reto no las tiene, no se le pregunta).

| Cuándo sale | Tipos |
|---|---|
| La primera rueda de cada concepto nuevo en la historia | Todos los de elegir |
| 1 de cada 3 ruedas, elegidas con la semilla de la partida | T01, T07, T12 y T02 con opciones |
| Siempre en retos de 3 opciones | T01 |
| Siempre durante «Primero, tu corazonada» | Todos los de elegir |
| Nunca | Contrarreloj, taller, retos de escribir, de ordenar o de traza (ya demuestran el porqué) |

| Resultado | Efecto |
|---|---|
| Razón correcta | Acierto limpio normal; cuenta para «Explícamelo como a Ferro» |
| Razón incorrecta | **Encaja con dudas:** la rueda se alinea, botín al 50 %, el concepto no sube de caja, se explica la razón buena en una frase. Sin piloto |

El ajuste «Preguntas del porqué» (§9.5) permite «Automáticas» (por defecto), «Siempre» o «Solo en
conceptos nuevos».

<a id="39-las-pistas-del-estetoscopio"></a>

### 3.9 Las pistas del Tuerto

El Tuerto ofrece tres pistas desde su carrito (P21), **siempre en orden**, que no dan la solución:
dan maneras de mirar (K02). La primera es el estetoscopio; «escuchar la cerradura» es la frase del
Tuerto, no el nombre de la pista (K55).

| Orden | Nombre en pantalla | Qué da | Botón |
|---|---|---|---|
| 1 | **Estetoscopio** | Qué concepto está en juego y una pregunta guía. Enlace a la parte del plan del Jefe correspondiente | «Usar el estetoscopio» |
| 2 | **Rayos X** | Dónde mirar: resalta las líneas decisivas y abre la lámina con la manivela parada justo antes de la línea conflictiva | «Mirar con rayos X» |
| 3 | **Chuleta** | Un ejemplo **parecido, no igual**, resuelto y comentado; en retos de escribir código, pseudocódigo en español | «Ver la chuleta» |

Junto a cada botón, el carrito dice el coste en monedas y en fracción (K33): «El Tuerto se queda 10
de las 40 monedas de esta rueda (la cuarta parte).»

**Contenido por tipo de reto** (adapta el temario, §4.3, con los nombres nuevos y sin eliminar
opciones):

| Tipo | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|
| T01 Opción múltiple | Concepto y pregunta guía | Resalta las líneas que deciden y abre la lámina ahí | Caso parecido resuelto cuya respuesta es otra opción distinta |
| T02 Predecir la salida | Qué mirar («¿el rango incluye el último?») | La manivela se para en la línea decisiva | Programa parecido con su salida comentada línea a línea |
| T03 ¿Compila? | La regla implicada («o muchos lectores o un escritor») | Resalta las dos líneas en conflicto y la lámina muestra los pases vivos | Un ejemplo que compila y otro que no, con su ficha |
| T04 Rellenar el hueco | Qué clase de cosa va (un tipo, una expresión sin `;`) | La lámina muestra qué valor tiene que llegar al hueco | Ejemplo parecido completo |
| T05 Ordenar líneas | Estrategia («empieza por la firma de `main`») | Fija la primera y la última línea | Otro programa con la misma estructura, ordenado |
| T06 Arreglar el error | Lectura guiada de la ficha del Escribano | Señala el `help:` y la línea que hay que cambiar | Arreglo de un error parecido en otro código |
| T07 Elegir el tipo | Pregunta clave («¿puede ser negativo? ¿cuánto crece?») | La lámina del molde con los rangos de los tipos candidatos | Tabla resuelta con otros datos |
| T08 Encontrar el *bug* | Qué caso falla | Traza del caso que falla, acotada a 3 líneas | *Bug* parecido resuelto |
| T09 Completar el `match` | Recuerda la exhaustividad | Lista las variantes que no tienen rampa | Un `match` resuelto de otro *enum* |
| T10 Traza | Recordatorio de la regla | Marca la primera casilla incorrecta | Traza resuelta de otro programa |
| T11 Leer la ficha del Escribano | Anatomía de una ficha | Resalta la parte de la ficha que responde | Ficha parecida anotada |
| T12 Señalar en el código | La regla | Reduce a un bloque | Ejemplo parecido señalado |
| T13 Escribir código (escritorio) | Concepto y enlace al plan del Jefe | Qué prueba falla y por qué, o el esqueleto | Pseudocódigo en español |
| T14 Encargo del taller | Las pistas del propio archivo de la etapa | — | — |

**Coste: una parte del botín de esa rueda, nunca monedas del monedero.** Lo que se queda el
jugador según la pista más profunda usada:

| Dificultad | Sin pista | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|---|
| Aprendiz | 100 % | **100 %** (gratis) | 75 % | 50 % |
| Oficial | 100 % | 75 % | 50 % | 25 % |
| Maestro | 100 % | 60 % | 35 % | 15 % |

**Reglas:**

- **Nunca se bloquean.** Como el coste sale del botín de la propia rueda, ni siquiera con el
  monedero a cero se queda nadie sin pista. La frase del Tuerto «Aquí no se fía, colega» solo se
  usa en el mercado de cosméticos (§3.10).
- **Estetoscopio gratis tras 3 minutos** sin responder en una rueda (una vez por rueda; temario §6.6):
  «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.», con el botón «Usar el
  estetoscopio gratis».
- **Refuerzo de Reme** (gratis, K07): tras 2 fallos seguidos en el mismo concepto («No lo sé
  todavía» cuenta como uno de ellos [usuario rev. 1.4, K131]), lámina con el
  código del reto, ejemplo resuelto y un reto de completar sin alarma. Lo da Reme, la mentora, no
  el Tuerto, que no regala nada.
- **Pistas automáticas** (ajuste §9.5): el juego **ofrece** la primera pista tras 2 fallos o 3
  minutos (por defecto); nunca la abre sin pedirla.
- **La explicación completa sale siempre** al final, con o sin pistas.
- **Efecto en el dominio** (temario, §4.2): con el estetoscopio, el acierto cuenta pero no sube; con Rayos
  X o Chuleta, la caja baja una (mínimo 1). En el llavero se dice así: «Esta llave volverá antes al
  repaso», nunca «has perdido».
- **Efecto en el oficio:** ninguno. Una rueda alineada da el mismo oficio con o sin pistas.
- **Contrarreloj:** sin pistas. **Práctica libre:** pistas gratis (no hay botín).

**Muestra de voz del Tuerto** (registro de personajes):

> **El Tuerto:** Psst. ¿Atascado? Este estetoscopio oye en qué está pensando la cerradura. No te
> digo la combinación, te digo dónde escuchar. Me llevo la cuarta parte de lo que saques de esta
> rueda.
>
> **El Tuerto** (rayos X): Mira a través. Ahí, en la línea 4. ¿Ves cuántos pases hay vivos?
>
> **El Tuerto** (chuleta): Esto es de otra caja, ¿eh? Parecida, no igual. Si la entiendes, la tuya
> se abre sola.

### 3.10 El mercado de El Tuerto

**Dónde:** su mercado (P34, `/mercado`) se abre desde el plano de cada distrito. Dentro de una
caja, su carrito (P21) da las pistas y vende el silenciador; los cosméticos solo están en el
mercado.

**Qué vende y qué no:**

| Se vende | No se vende nunca |
|---|---|
| Esmaltes del dial, placas, marcos de retrato, pañuelos, sonidos del dial, accesorios de Ferro, terciopelos del estuche, esmaltes de la interfaz | Pistas, láminas, explicaciones, distritos, modos, ruedas, llaves, oficio, rangos, insignias |
| Obras de Herrumbre (mejoras visibles en la vista Ciudad) | Ventajas en la corrección de respuestas |
| Silenciador (consumible) | Nada aleatorio: ni sobres ni cajas sorpresa |

**Reglas:**

- **Precios fijos** y catálogo que **crece con la historia** (la placa «Fundiciones del Puerto»
  aparece al llegar al Puerto). Nada desaparece, nada está «solo hoy».
- **Probar antes de comprar:** vista previa en vivo sobre el dial y la placa reales, con el modo de
  color actual y un botón para ver el otro modo.
- **Confirmación** antes de comprar (ajuste §9.5): «¿Comprar el esmalte Cobalto por 450 monedas?
  Te quedarán 790.» [Comprar el esmalte] [Seguir mirando].
- **Deshacer:** mientras no se salga del mercado, «Devolver al Tuerto» recupera todo el precio.
- **Si no llega:** «Aquí no se fía, colega.» y debajo, en registro de interfaz: «Te faltan 120
  monedas. Un golpe del día da unas 80.»
- **Silenciador:** 30 monedas (el precio del juego de terminal), como mucho 3 en el bolsillo. Se
  pone antes de probar la combinación («Poner el silenciador»): si esa combinación falla, no se
  enciende piloto. La rueda vuelve igual con otra variante y el factor de botín baja igual; para el
  dominio es un fallo normal. Solo protege la prima de la caja y la bolsa.
  **Se gasta al probar la combinación, acierte o falle** [usuario FP13, regla 3]:
  - Con «No lo sé todavía» no se prueba nada: no se gasta y sigue puesto para la rueda siguiente.
  - Un «casi» (primer paso bien y segundo mal) sí es probar: se gasta, aunque el «casi» no
    enciende piloto.
  - Si acierta, se gasta igual. El silenciador no cambia el resultado de la rueda: un acierto con
    él puesto no cuenta como acierto con pistas (motor de retos §2.6).
  - Solo se ofrece en ruedas que pueden encender piloto: retos cerrados (T01 a T12) en cajas con
    alarmas (§3.3). En Aprendiz no se ofrece.

```
┌─ El mercado del Tuerto ────────────────────────────────────────────── Monedas 540 ─┐
│  «Psst. Género fino. Las pistas, dentro de la caja; aquí, solo caprichos.»          │
│                                                                                     │
│  [ Esmaltes ] [ Placas ] [ Marcos ] [ Pañuelos ] [ Sonidos ] [ Ferro ] [ Obras ]    │
│                                                                                     │
│   ╭──────╮ Granate         250   tuyo                                               │
│   │ dial │ Azul telégrafo  300   [ Probar ]  [ Comprar el esmalte ]                 │
│   ╰──────╯ Cobalto         450   [ Probar ]  [ Comprar el esmalte ]                 │
│            Burdeos         450   [ Probar ]  [ Comprar el esmalte ]                 │
│            Ámbar de sodio  650   [ Probar ]  Te faltan 110                          │
│            Herrumbre noble       se gana con la insignia «Lija fina»                │
│                                                                                     │
│  Vista previa: modo noche   [ Ver de día ]                                          │
│  Silenciadores en el bolsillo: 1 de 3      [ Comprar un silenciador por 30 ]        │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

### 3.11 Economía del botín

```mermaid
flowchart LR
  subgraph FUENTES["Fuentes"]
    R["Ruedas alineadas"]
    PR["Primas de caja"]
    CD["Cajas del distrito"]
    RP["Repaso"]
    GD["Golpe del día"]
    BC["Banco Central"]
  end
  M(("Monedero"))
  subgraph SUMIDEROS["Sumideros (todos cosméticos)"]
    ME["Mercado del Tuerto"]
    OB["Obras de Herrumbre"]
    SI["Silenciador"]
  end
  subgraph FUGAS["Pérdidas (solo botín, nunca progreso)"]
    CO["Comisión del Tuerto por pistas"]
    FA["Factor por tropiezo"]
    AG["Alarma general"]
  end
  R --> M
  PR --> M
  CD --> M
  RP --> M
  GD --> M
  BC --> M
  M --> ME
  M --> OB
  M --> SI
  CO -.-> R
  FA -.-> R
  AG -.-> PR
```

**Tabla A. Valor base de una rueda** (en monedas, dificultad Oficial)

| Dónde | Valor base | Notas |
|---|---|---|
| Hucha | 10 | 4 ruedas |
| Caja fuerte | 15 | 4 o 5 ruedas |
| Caja blindada (opcional) | 20 | 6 ruedas |
| Caja del distrito | 150 en total | Repartido entre sus fases; en modo escritura, 150 + 10 por prueba propia que pasa (máximo 5) |
| Caja de la parada 0 (J00) | 60 en total | Tutorial |
| Taquilla de la estación (juego clásico del prólogo) | 20 fijas | Para que el primer bolsillo no esté vacío |
| Repaso | 8 | + 20 al terminar el trabajito |
| Golpe del día | 12 | + 30 al terminarlo |
| Banco Central | 100 por fase (6) + 500 al final | |
| Encargo del taller validado | 25 | Escritorio |
| Repetir una caja ya abierta | 25 % del valor | Sin prima. Evita que repetir sea una granja |
| Revisión del Jefe, prueba de acceso, práctica libre, contrarreloj, máquina del Tuerto | 0 | La máquina tiene su propio monedero (§5.7) |
| Insignias | 0 | Dan cosméticos, no monedas: así no hay doble recompensa |

**Tabla B. Factor de la rueda** (multiplica el valor base; nunca baja del 10 %)

| Historial de la rueda en esta caja | Factor |
|---|---|
| Primer intento | 100 % |
| Tras un fallo | 40 % |
| Tras «No lo sé todavía» o «casi» | 60 % |
| Tras dos fallos | 16 % |
| Tras tres o más | 10 % |
| Encaja con dudas (pregunta del porqué fallada) | ×0,5 sobre lo anterior |

**Tabla C. Dificultad**

| | Aprendiz | Oficial | Maestro |
|---|---|---|---|
| Multiplicador de botín | ×1 | ×1 | ×1,5 |
| Comisión de las pistas (lo que se queda el jugador) | 100 / 75 / 50 % | 75 / 50 / 25 % | 60 / 35 / 15 % |
| Prima de caja | +25 % siempre | +25 % / +10 % / 0 | +25 % solo con 0 alarmas |
| Alarma general | No tira la bolsa | Tira la mitad | Tira la mitad |

**Tabla D. Estimación por distrito** (Oficial; jugador típico con un 78 % de acierto al primer
intento y pistas en el 20 % de las ruedas; factor medio ≈ 0,8) **[estimación]**

| Parte | Máximo | Típico |
|---|---|---|
| Hucha (4 × 10) | 50 con prima | 36 |
| Caja fuerte (5 × 15), dos | 2 × 94 con prima | 2 × 67 |
| Caja blindada (6 × 20) | 150 con prima | 98 |
| Caja del distrito | 188 con prima | 140 |
| **Distrito sin caja blindada** | **426** | **≈ 310** |
| **Distrito con caja blindada** | **576** | **≈ 408** |

**Tabla E. Acumulado al terminar la historia** **[estimación]**

| Fuente | Cálculo | Monedas |
|---|---|---|
| Inicio | Como en el juego de terminal | 60 |
| Parada 0 | Taquilla + 2 huchas + J00 | ≈ 120 |
| 11 distritos estándar | 11 × 310 | ≈ 3400 |
| Cajas blindadas (la mitad) | 6 × 98 | ≈ 540 |
| Archivo Municipal (dos salas) | 2 × 169 + 2 × 140 + media caja blindada | ≈ 670 |
| 3 distritos cortos (4, 4, 4) | 3 × 282 | ≈ 850 |
| Banco Central | 6 × 85 + 500 | ≈ 1010 |
| Repasos (30 trabajitos) | 30 × 74 | ≈ 2220 |
| Golpes del día (25) | 25 × 81 | ≈ 2030 |
| **Total** | Unas 31 h de historia en 45 días de juego | **≈ 10 900** |

**Tabla F. Sumideros: el catálogo** (precios fijos; lo «ganado» no se vende)

| Categoría | Piezas | Ganadas con insignias o rangos | A la venta | Precios | Coste total a la venta |
|---|---|---|---|---|---|
| Pañuelos | 13 | 5 (4 lisos al empezar y 1 por rango) | 8 | 80 | 640 |
| Esmaltes del dial | 12 | 5 (de serie; Lacre, Herrumbre noble y Pan de oro por insignias; Nácar por rango) | 7 | 250 a 650 | 2900 |
| Placas de nombre | 10 | 4 (de serie y 3 por rangos) | 6 | 250 a 700 | 2550 |
| Marcos de retrato | 8 | 3 (por rangos) | 5 | 200 a 600 | 2000 |
| Sonidos del dial | 5 | 1 (de serie) | 4 | 350 a 600 | 1850 |
| Accesorios de Ferro | 8 | 4 (por rangos) | 4 | 150 a 400 | 1100 |
| Terciopelos del estuche | 4 | 1 (de serie) | 3 | 400 | 1200 |
| Esmaltes de la interfaz | 2 | 0 | 2 | 1200 | 2400 |
| Obras de Herrumbre | 17 | 0 | 17 | 200 a 1000 | 7450 |
| **Total** | | | | | **22 090** |
| Silenciador | consumible | | | 30 | — |

**Tabla G. Cuándo se puede comprar qué** **[estimación]**

| Momento | Monedas acumuladas | Qué da para comprar |
|---|---|---|
| Fin del prólogo (40 min) | ≈ 200 | Un pañuelo y un silenciador |
| Fin del Mercado (parada 2, ≈ 4 h) | ≈ 900 | Un esmalte del dial |
| Fin del Puerto (parada 5, ≈ 10 h) | ≈ 2300 | Una placa y la primera obra |
| Fin de la Jefatura (parada 7, ≈ 15 h) | ≈ 4000 | Un esmalte de la interfaz |
| Fin de la historia (≈ 31 h) | ≈ 10 900 | Cerca de la mitad del catálogo |
| Noches libres (≈ 150 al día) | | El resto en 2 o 3 meses de repaso tranquilo |

**Controles de inflación y de frustración:**

- Las insignias no dan monedas; repetir cajas da el 25 %; la práctica y el contrarreloj no dan
  botín; la máquina del Tuerto tiene su propio monedero; el repaso solo paga las llaves que tocan.
- Ningún cosmético es necesario: comprar no cambia la dificultad ni la legibilidad.
- Los pañuelos (80) permiten una primera compra muy pronto; los rangos regalan cosméticos.
- Si una prueba de juego muestra que el monedero se acumula sin uso (más de 3000 monedas sin
  gastar durante 10 días en más de la mitad de los jugadores), se añaden obras, no se bajan
  ingresos (§11.2).

### 3.12 Retos de código real (escritorio)

- **Sin pilotos:** un error de compilación es la ficha del Escribano en versión taller; una prueba
  que falla es el panel del ensayo. Iterar es programar.
- **Botín fijo** por reto superado (Tabla A) con la comisión de pistas normal; el número de
  compilaciones se guarda (temario, T13: «no penaliza») y alimenta estadísticas y el ajuste
  automático, nunca el botín.
- **Dominio:** un reto de escribir superado sin pistas es un acierto limpio de tipo
  `EscribirCodigo`, cuente las compilaciones que cuente.
- **Web:** la misma caja en modo montaje (ordenar, rellenar, predecir), con el aviso de la
  dirección creativa («En la versión web no se compila código…»). Da el mismo botín y el mismo
  pestillo; las insignias de «código real» son solo del escritorio.

---

## 4. Progresión

### 4.1 Tres medidas que no se mezclan

| Medida | Qué premia | Unidad | ¿Puede bajar? | Para qué sirve | Dónde se ve |
|---|---|---|---|---|---|
| **Botín** | La precisión (acertar al primer intento, sin pistas, sin alarmas) | Monedas | Solo al gastarlo (y la bolsa de una caja con la alarma general) | Cosméticos y obras de la ciudad | HUD, mercado, ficha de resumen |
| **Oficio** | El esfuerzo por aprender (alinear ruedas con o sin ayuda, leer fichas, usar la manivela, repasar) | Puntos de oficio | **Nunca** | Rango, títulos, cosméticos de rango | Portada, expediente, ficha de resumen |
| **Dominio** | La memoria real de cada concepto | Llaves (talla y óxido) | La caja Leitner sí (es una medida honesta); la marca «estuvo pulida», nunca | Saber qué repasar; insignias de maestría; pestillos dorados | Llavero, plano, Cuaderno |

Así quien usa muchas pistas no se siente castigado (su oficio sube igual) y quien acierta mucho
tiene un premio visible (más botín), mientras el llavero dice la verdad sobre lo aprendido.

### 4.2 Oficio y rango

**Fuentes de oficio:**

| Acción | Oficio | Tope |
|---|---|---|
| Alinear una rueda (historia, golpe del día, práctica de una llave vencida) | 10 | — |
| Alinear una rueda de repaso | 15 | — |
| Alinear una rueda en práctica libre de una llave no vencida | 5 | 100 al día por práctica |
| Contrarreloj | 0 | Que nadie corra por puntos |
| Abrir una caja | 20 | — |
| Abrir una caja del distrito | 60 | — |
| Retirar un pestillo (o terminar la Estación del Norte) | 100 | — |
| Tallar una llave (primer acierto en un concepto) | 10 | — |
| Pulir una llave por primera vez | 40 | — |
| Desoxidar una llave (acertar el repaso de una llave con óxido medio o fuerte) | +10 extra | — |
| Leer entera la ficha del Escribano tras un fallo | 3 | **Lectura: 60 al día entre todas** |
| Leer el mensaje original de `rustc` | 2 | Lectura; 1 por código de error y día |
| Recorrer una lámina entera con la manivela | 3 | Lectura; 1 por lámina y día |
| Abrir el Libro desde una ficha o desde el plan del Jefe | 2 | Lectura; 1 por sección del Libro y día |
| Terminar «El trabajito de la noche» | 30 | 1 al día |
| Terminar el golpe del día | 40 | 1 al día |
| Taller: superar un reto de escribir | 30 | — |
| Taller: cada prueba propia que pasa | 5 | 10 por reto |
| Taller: encargo de una etapa validado | 20 | — |
| Fallar, pedir pistas, «No lo sé todavía» | 0 | **Nunca resta** |

**Estimación al acabar la historia [estimación]:** ≈ 2760 (ruedas) + 1200 (cajas) + 1020 (cajas
del distrito) + 1600 (pestillos) + 1500 (llaves talladas) + 2800 (70 llaves pulidas) + 4500
(repasos) + 400 (desoxidar) + 2250 (golpes del día) + 1200 (lectura) + 280 (Banco) ≈ **19 500**.

**Rangos.** Nombres neutros por defecto; si el jugador elige que el juego le nombre en femenino o
en masculino (§9.4), se usan las formas de la columna correspondiente. Cuatro rangos son homenaje
a los del juego de terminal (`src/main.rs`: «Ratero de barrio», «Carterista profesional», «Ladrón
de guante blanco», «Leyenda del hampa»).

| # | Neutro (por defecto) | Femenino | Masculino | Oficio | Cuándo llega (aprox.) | Recompensa |
|---|---|---|---|---|---|---|
| 1 | Billete de ida | Billete de ida | Billete de ida | 0 | Al empezar | Pañuelo y placa de serie |
| 2 | Carné de la banda | Carné de la banda | Carné de la banda | 150 | Fin del prólogo (40 min) | Pañuelo «Rojo tranvía» |
| 3 | Mano ligera | Ratera de barrio | Ratero de barrio | 500 | Casilleros (1,5 h) | Marco «Cartón de feria» |
| 4 | Carterista profesional | Carterista profesional | Carterista profesional | 1000 | Mercado (2,5 h) | Ferro: gorrito de lana |
| 5 | Aprendiz de cerrajería | Aprendiz de cerrajería | Aprendiz de cerrajería | 1800 | Oficios o Cocheras (4 h) | Placa «Aprendiz de Ferrán y Cía.» |
| 6 | Ganzúa fina | Ganzúa fina | Ganzúa fina | 2800 | Cocheras o Puerto (6 h) | Marco «Latón cepillado» |
| 7 | Oído de estetoscopio | Oído de estetoscopio | Oído de estetoscopio | 4000 | Puerto o Archivo (8,5 h) | Ferro: auriculares de telegrafista |
| 8 | Guante blanco | Ladrona de guante blanco | Ladrón de guante blanco | 5500 | Archivo (11 h) | Marco «Guante blanco» |
| 9 | Pulso de relojería | Pulso de relojería | Pulso de relojería | 7300 | Jefatura o Casino (14 h) | Ferro: monóculo |
| 10 | Oficial de cerrajería | Oficial de cerrajería | Oficial de cerrajería | 9500 | Ayuntamiento u Hotel (17,5 h) | Placa «Oficial de Ferrán y Cía.» |
| 11 | Leyenda del hampa | Leyenda del hampa | Leyenda del hampa | 12 500 | Correos o Gremios (22 h) | Esmalte del dial «Nácar» |
| 12 | Llave maestra de Herrumbre | Maestra cerrajera de Herrumbre | Maestro cerrajero de Herrumbre | **Reto final superado** | Final (31 a 35 h) | Placa «Maestría de Ferrán y Cía.» y Ferro: llave de latón |

- El rango 12 es narrativo (el epílogo te nombra): llega al superar el reto final, tenga el
  oficio que tenga.
- **Estrellas de oficio:** después del rango 12, una estrella de latón en la placa de rango por
  cada 3000 puntos por encima de 18 000. Sin límite y sin recompensa obligatoria: es la manera de
  que el repaso de las noches libres siga contando.
- **Subir de rango** dispara el evento `RangoNuevo`: aviso breve «Nuevo rango: Ganzúa fina», pin de
  latón en la placa del jugador y tres notas de trompeta con sordina. No interrumpe una caja: se
  muestra en la ficha de resumen.

### 4.3 Pestillos del Banco Central

| Estado | Cuándo | Cómo se ve (portada y plano) | Texto equivalente |
|---|---|---|---|
| Echado | El distrito no ha abierto su caja del distrito | Pestillo de hierro en su sitio, nombre grabado tenue | «Pestillo del Puerto: echado» |
| Retirado | Se abrió la caja del distrito | Pestillo deslizado, nombre del concepto grabado en latón | «Pestillo del Puerto: retirado» |
| Retirado y dorado | Además, **todas** las llaves de ese distrito llegaron a estar pulidas alguna vez | El grabado pasa a pan de oro | «Pestillo del Puerto: retirado, con todas sus llaves pulidas» |

- **15 pestillos**, uno por distrito de las paradas 1 a 15. La Estación del Norte no tiene
  pestillo: da el carné de la banda y abre la Línea 1.
- Un pestillo **nunca vuelve a echarse**, ni el dorado deja de serlo (usa la marca permanente
  «estuvo pulida», §4.7).
- La cámara del Banco Central se abre cuando están los 15 retirados.
- En el Archivo Municipal el pestillo se retira al abrir su caja del distrito (`J07`); la caja de
  la sala «Ventanillas de consulta» (`J06`) es previa.

### 4.4 Desbloqueo de distritos: lineal con atajos

```mermaid
flowchart LR
  P0["0 Estación"] --> P1["1 Casilleros"] --> P2["2 Mercado"] --> P3["3 Oficios"] --> P4["4 Cocheras"]
  P4 --> P5["5 Puerto"] --> P6["6 Archivo"] --> P7["7 Jefatura"] --> P8["8 Casino"]
  P8 --> P9["9 Ayuntamiento"]
  P8 --> P10["10 Gran Hotel"]
  P10 --> P11["11 Correos"]
  P11 --> P12["12 Gremios"]
  P11 --> P14["14 La Maqueta"]
  P12 --> P13["13 Torre del Reloj"]
  P13 --> P15["15 Conservera"]
  P14 --> P15
  P9 --> B["★ Banco Central<br/>(15 pestillos)"]
  P15 --> B
```

- **Lineal por defecto**, con las dos ramas del temario (§3.2): tras el Casino se abren a la vez
  el Ayuntamiento y el Gran Hotel; tras Correos, los Gremios y La Maqueta. La Torre exige los
  Gremios; la Conservera, la Torre y La Maqueta.
- **Una parada se abre** al retirar el pestillo de su anterior (o al convalidarla, abajo).
- **Billete de vuelta:** toda parada abierta se puede visitar siempre: releer el plan del Jefe, repetir
  cajas (botín al 25 %), jugar la caja blindada o repasar sus llaves.
- **Prueba de acceso** (diagnóstica, temario §7.1): al entrar en una parada sin haber empezado sus
  cajas, «¿Ya sabes de esto? Haz la prueba de acceso». 8 retos N2-N3, sin pistas, sin alarmas,
  sin botín. Con 7 de 8 o más, la parada queda **convalidada**: se abre la siguiente y los
  conceptos evaluados pasan a la caja 2. El pestillo sigue exigiendo su caja del distrito, que
  se puede hacer cuando se quiera. Un intento por parada y día de juego; las variantes cambian.
- **Examen de acceso** (temario §6.6): si en las 2 primeras cajas de un distrito el acierto al
  primer intento sin pistas supera el 90 %, se ofrece un examen de 5 retos N3. Con 4 de 5, se va
  directo a la caja del distrito; las cajas pendientes quedan para después.
- **Repasar desde el plano:** cada parada muestra sus llaves oxidadas («2 llaves piden repaso») y
  el botón «Repasar aquí», que lanza un repaso solo de esa parada.
- **Nunca se bloquean:** el repaso, la práctica de llaves talladas, las láminas del Cuaderno, el
  Cuaderno, el glosario, los enlaces al Libro, los ajustes y el modo clásico. El golpe del día se
  abre al terminar la parada 1.

### 4.5 Modos de dificultad

Se eligen al empezar (con «Oficial» marcado) y se cambian en cualquier momento desde Ajustes; el
cambio vale desde la rueda siguiente. **Ninguna insignia exige una dificultad** y el llavero mide
igual en las tres.

| Parámetro | Aprendiz | Oficial (por defecto) | Maestro |
|---|---|---|---|
| Para quién | Quien nunca ha programado y quiere ir con red | La experiencia diseñada | Quien ya va sobrado |
| Lámina durante el reto | Visible en todos los niveles, hasta la línea anterior a la decisiva | Visible en N1; en N2 y N3 se abre con Rayos X | Oculta (Rayos X la abre) |
| Estetoscopio | Gratis | 25 % de la rueda | 40 % |
| Rayos X / Chuleta | 25 % / 50 % | 50 % / 75 % | 65 % / 85 % |
| Ofrecer pista | Tras 1 fallo o 90 s | Tras 2 fallos o 3 min | Nunca (se pide) |
| Alarmas | Se encienden, no cuestan | Prima +25/+10/0 y alarma general | Prima solo con 0 alarmas y alarma general |
| Preguntas del porqué | Solo en conceptos nuevos | Automáticas | 1 de cada 2 ruedas |
| Selección de variantes | Prefiere N1-N2 | Según la caja y el ajuste automático | Prefiere N2-N3 |
| Botín | ×1 | ×1 | ×1,5 |
| Refuerzo de Reme | Tras 1 fallo en el concepto | Tras 2 | Tras 2 (se ofrece, no se lanza) |

Copy del selector (primera sesión):

- **Aprendiz:** «Con más ayuda: verás el mecanismo mientras piensas y la primera pista es gratis.»
- **Oficial:** «Como está pensado el juego. Puedes cambiarlo cuando quieras.»
- **Maestro:** «Cerraduras más exigentes y pistas más caras. Más botín.»

### 4.6 Ajuste automático («el ojo del Jefe»)

Activado por defecto; se apaga en Ajustes (§9.5). No cambia **qué** se aprende ni qué hace falta
para avanzar: solo **qué variante** sale en cada ranura y qué apoyo se ofrece. Objetivo del
temario (§6.5): acierto al primer intento entre el **70 % y el 85 %**.

| Señal | Respuesta | Mensaje |
|---|---|---|
| 2 fallos seguidos en el mismo concepto («No lo sé todavía» cuenta como fallo, K131) | Refuerzo de Reme (gratis, sin alarma; K07) | «Reme se acerca: "Mira, esto se ve mejor así".» |
| 3 fallos seguidos en la sesión | La siguiente variante es N1 del concepto más débil; se sugiere una pausa | «Vamos a bajar una marcha. Una rueda más guiada y seguimos.» |
| Acierto al primer intento < 60 % en las 10 últimas ruedas del distrito | Variantes un nivel más guiadas y lámina visible hasta la línea anterior; se ofrece releer el plan del Jefe | «Este distrito es duro para todo el mundo. ¿Repasamos el plan?» |
| Mismo distractor elegido 2 veces en retos distintos | Concepción errónea detectada: par de contraste programado y nota en el Cuaderno | «Ojo: dos veces has supuesto que un `String` se copia al asignarlo.» |
| Más de 3 minutos sin responder | Estetoscopio gratis (una vez por rueda) | «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.» |
| Pistas en más del 50 % de las ruedas de una caja | Se sugiere el plan del Jefe; nada más | «Las pistas están para usarlas. Si quieres, repasamos antes el plan.» |
| Más del 90 % al primer intento sin pistas en las 2 primeras cajas | Variantes N3 y examen de acceso | «Vas sobrado. ¿Te atreves con el examen de acceso?» |
| Patrón de tanteo (§3.7) | «Primero, tu corazonada» durante 3 ruedas | «Para un momento…» |
| Más de 8 compilaciones en un reto de escribir | Se ofrece el esqueleto una vez, sin comisión | «¿Te enseño el esqueleto? A veces ayuda ver la forma.» |
| Más de 7 días sin jugar | Puesta al día de 5 ruedas (§4.8) | «Qué bien verte por aquí. Quitemos un poco de óxido.» |

**Elección de variante** (esquema de `nucleo::seleccion`):

```rust
// crates/nucleo/src/seleccion.rs (esquema, no compilado aquí)
pub fn elegir_variante(ranura: &Ranura, ctx: &Contexto, rng: &mut Rng) -> RetoId {
    let mut candidatas: Vec<&Variante> = ranura.variantes.iter()
        .filter(|v| v.plataformas.contains(&ctx.plataforma))          // web o escritorio
        .filter(|v| Some(v.id) != ctx.variante_recien_fallada)         // nunca la misma
        .collect();
    // 1. Mejor no vistas en 14 días (si queda alguna).
    preferir(&mut candidatas, |v| ctx.dias_desde_visto(v.id).map_or(true, |d| d >= 14));
    // 2. Mejor de un tipo distinto al último usado con este concepto.
    preferir(&mut candidatas, |v| Some(v.tipo) != ctx.ultimo_tipo(ranura.concepto));
    // 3. Si hay un malentendido activo de este concepto, su par de contraste primero.
    preferir(&mut candidatas, |v| ctx.contrasta_malentendido_activo(v));
    // 4. Nivel objetivo según la zona de acierto (si el ajuste automático está activo).
    let objetivo = match (ctx.ajuste_automatico, ctx.precision_reciente()) {
        (false, _) | (true, None) => ranura.nivel,
        (true, Some(p)) if p < 0.60 => ranura.nivel.mas_guiado(),
        (true, Some(p)) if p > 0.90 => ranura.nivel.mas_exigente(),
        (true, Some(_)) => ranura.nivel,
    };
    preferir(&mut candidatas, |v| v.nivel == objetivo.ajustado_a(ctx.dificultad));
    // 5. Desempate con la semilla de la partida: reproducible.
    rng.elegir(&candidatas).id
}
// `preferir` filtra solo si queda al menos una candidata: nunca deja la ranura vacía.
```

**Transparencia:** cuando el ajuste cambia de zona, la ficha de resumen lo dice en una línea («El
Jefe ha preparado ruedas más guiadas para la próxima caja») y el expediente muestra el estado
(«Ajuste de las cerraduras: más guiadas»). Nada de dificultad «secreta».

### 4.7 Dominio por concepto y el llavero

**Base:** el Leitner de 6 cajas del temario (§6.2), por concepto `Cxx.y`, con sus intervalos
(0, 1, 3, 7, 16 y 35 días) y su definición de dominio: **caja ≥ 4, aciertos limpios en ≥ 2 tipos
de reto y en ≥ 2 días distintos**. Tres ajustes (desviación DS2, §12), todos en el código
verificado del apéndice A:

| # | Ajuste | Regla | Por qué |
|---|---|---|---|
| 1 | Subida limitada | De la caja 0 a la 2 se puede subir el mismo día (fase de aprendizaje); desde la 2, **como mucho una subida por día de juego** | Sin esto, tres aciertos seguidos en la misma tarde llevaban un concepto a la caja 3 (repaso a 7 días) sin ningún espacio: va contra la repetición espaciada. Con esto, la puerta de la caja del distrito («caja 2 o más») se puede pasar el mismo día |
| 2 | Acierto tras fallo | Acertar la variante que vuelve después de un fallo **no sube** (queda en 1 o 2; repaso al día siguiente o en 3 días) | Responder bien dos minutos después de ver la explicación mide memoria a corto plazo, no aprendizaje |
| 3 | Caída amortiguada | Un fallo desde la caja 4 o 5 deja el concepto en la **caja 2**, no en la 1 | Lo que estuvo dominado se reaprende más rápido que lo nuevo: en FSRS, la estabilidad tras un olvido de algo muy estable sigue siendo mayor que la de una tarjeta nueva **[verificado en la documentación de FSRS]**. Además cumple «sin perder progreso»: un tropiezo no tira semanas de trabajo |

**Transiciones completas:**

| Resultado | Origen | Efecto en la caja | Próximo repaso |
|---|---|---|---|
| Acierto limpio | Historia, repaso, golpe del día, práctica de llave vencida | +1 (límite: ajuste 1) | Hoy + intervalo de la caja |
| Con dudas, con el estetoscopio, tras fallo | Igual | Se queda (mínimo 1) | Hoy + intervalo |
| Con Rayos X o Chuleta | Igual | −1 (mínimo 1) | Hoy + intervalo |
| Fallo, «casi» | Igual | A la 1 (o a la 2 si estaba en 4 o 5) | **Hoy**: la variante vuelve en la misma caja |
| «No lo sé todavía» (K86) | Igual | No sube; **desde la caja 3, baja una**; en la 1 o la 2 se queda | Mañana |
| Acierto | Práctica de llave **no** vencida | Nada | Nada |
| Fallo | Práctica de llave no vencida | Nada | Se adelanta a mañana |
| Cualquiera | Contrarreloj | Nada (un fallo adelanta el repaso a mañana) | — |
| No jugar | — | **Nada: nunca se baja de caja por no jugar** | Aparece el óxido |

**Llaves secundarias** [usuario FP13, regla 1]. Cada reto tiene un concepto principal, el de su
ranura (§3.1), y puede tener conceptos secundarios. **Un acierto sube también las llaves
secundarias del reto**, con las mismas transiciones y ajustes que la principal. Así una llave que
no es principal de ninguna ranura también se talla: en el prólogo hay 9 llaves y 8 ranuras, y
C00.2 sube como secundaria de C00.3 (temario §2.1). **Un fallo o «No lo sé todavía» no baja las
secundarias de caja, pero adelanta su repaso a mañana**, como en la práctica [usuario rev. 1.4,
K130]: el fallo casi siempre es del concepto principal, y si no lo era, el repaso lo comprueba
(apéndice A, `registrar_secundaria`).

**Del estado interno al llavero:**

| Estado interno | Llave | Dibujo | Texto equivalente (ejemplo) |
|---|---|---|---|
| Sin ningún acierto | **En bruto** | Llave lisa sin dientes, hierro mate | «Préstamos compartidos: en bruto. Aún no la has trabajado.» |
| Caja 1 | **Tallada, 1 diente** | Un diente cortado | «Tallada: 1 de 3 dientes. Repaso mañana.» |
| Caja 2 | **Tallada, 2 dientes** | | «Tallada: 2 de 3 dientes. Repaso el jueves.» |
| Caja 3 (o 4-5 sin las condiciones de dominio) | **Tallada, 3 dientes** | | «Tallada: 3 de 3 dientes. Para pulirla, acierta con otro tipo de reto otro día.» |
| Dominado, caja 4 | **Pulida** | Latón con brillo | «Pulida. Repaso dentro de 16 días.» |
| Dominado, caja 5 | **Consolidada** | Pulida y con el grabado del distrito | «Consolidada. Repaso dentro de 35 días.» |
| Estuvo pulida alguna vez | Marca permanente | Estrellita grabada en la cabeza de la llave | «Esta llave estuvo pulida el 3 de enero.» |

**Óxido** (capa aparte, solo recordatorio; regla en el apéndice A):

| Óxido | Regla (retraso = días desde que tocaba) | Dibujo | Texto |
|---|---|---|---|
| Ninguno | Retraso 0 (si toca hoy: etiqueta «Toca hoy», sin óxido) | Limpia | — |
| Leve | Retraso entre 1 y el intervalo de su caja | Puntitos de óxido en la punta (≈ 10 %) | «Empieza a oxidarse: tocaba hace 2 días.» |
| Medio | Retraso entre 1 y 2 veces el intervalo (el nombre antiguo del temario queda retirado, K06) | Manchas (≈ 35 %) | «Oxidada: tocaba hace 9 días.» |
| Fuerte | Más de 2 veces el intervalo | Manchas grandes (≈ 60 %), **los dientes siguen viéndose** | «Muy oxidada: tocaba hace 40 días. Un repaso la deja como nueva.» |

El óxido usa el color decorativo «Herrumbre» `#B4532A` (solo ilustración, dirección creativa
§4.1.7) **más una textura granulada** y el texto: nunca depende solo del color. Al desoxidar, una
pasada de lija de 400 ms y el chirrido corto `llave_oxidada` al revés; con movimiento reducido,
fundido de 120 ms.

**El llavero en pantalla** (P16, ruta propia `/llavero`, que además aparece como pestaña del
expediente: Resumen, Llavero, Insignias y Diario; K67):

```
┌─ Llavero ───────────────────────────────────────────────────────────────────────────┐
│  58 llaves talladas, 21 pulidas, 4 consolidadas. 6 piden repaso.  [ Repasar las 6 ]  │
│                                                                                      │
│  ○ 0 Estación del Norte     ⚷⚷⚷⚷⚷⚷⚷⚷⚷   9 de 9 pulidas                               │
│  ○ 1 Barrio de los Casilleros ⚷⚷⚷⚷⚷⚷⚷⚷⚷  7 pulidas, 2 talladas                       │
│  ○ 5 El Puerto              ⚷⚷⚷⚷⚷⚷⚷⚷⚷   3 talladas, 1 oxidada, 5 en bruto            │
│  ○ 6 El Archivo Municipal   (sin abrir: se abre al terminar El Puerto)               │
│                                                                                      │
│ ╭ Mover al asignar (C05.4) ───────────────────────────────────────────────────────╮  │
│ │ Tallada: 2 de 3 dientes. Oxidada: tocaba hace 4 días.                           │  │
│ │ Aciertos limpios en: ¿Compila?, Predecir la salida. Días: 2.                    │  │
│ │ Historial: 12 dic acierto limpio; 13 dic con estetoscopio; 15 dic fallo         │  │
│ │ [ Repasar esta llave ]  [ Ver el apunte del Cuaderno ]  [ Ver la lámina ]       │  │
│ ╰─────────────────────────────────────────────────────────────────────────────────╯  │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

Cada llave es un botón con nombre accesible completo; los aros se recorren con las flechas y la
lista se puede ver como tabla («Ver como lista»), con las mismas columnas que el texto equivalente.

### 4.8 Repetición espaciada concreta

**Algoritmo** (el del apéndice A, sobre el Leitner del temario):

1. **Día de juego.** Empieza a las **4:00** hora local (ajustable de 0:00 a 6:00): una sesión a la
   1:30 cuenta como la noche anterior, como en Herrumbre. Si el reloj del sistema retrocede, se usa
   el último día visto (el calendario nunca va hacia atrás).
2. **Vencido:** `proximo_repaso <= hoy`. **Retraso:** `hoy - proximo_repaso`.
3. **El trabajito de la noche** (modo Repaso, §5.2):
   - Conceptos: `conceptos_del_dia(estados, hoy, límite)`; límite por defecto **8** (ajustable de 4 a
     15). Primero las cajas bajas; a igualdad, los más retrasados; desempate por identificador.
   - **Un reto por concepto:** de tipo distinto al último usado con él; no visto en 14 días; si es
     plantilla, con valores nuevos.
   - **Hasta 2 ruedas nuevas** de la parada en curso (ajuste «Incluir 2 ruedas nuevas», encendido).
   - **Intercalado:** nunca dos seguidas de la misma parada si se puede evitar.
   - Total: como mucho 10 ruedas, de 8 a 12 minutos.
4. **Reparto de la carga.** Al programar un repaso de intervalo ≥ 7 días, si ese día ya tiene el
   límite completo, se pasa al siguiente día con hueco (máximo +2 días). Evita montañas de repasos
   el mismo día. **[pendiente de implementar y probar; no está en el código del apéndice A]**
5. **Lo que sobra espera.** Si vencen más llaves que el límite, las demás esperan sin perder nada.
   Copy: «Hoy, 8 llaves. Las otras 6 esperan sin prisa.»
6. **Puesta al día tras una ausencia** (más de 7 días sin jugar): una caja de 5 ruedas con las
   llaves más oxidadas, sin alarmas. El resto entra en los repasos siguientes al ritmo normal.
7. **Nada de culpa.** Sin notificaciones en la web. En escritorio, un **recordatorio opcional**
   (apagado por defecto, como mucho uno al día, a la hora elegida, con texto neutro: «Tienes 5
   llaves que agradecerían un repaso.»). Requiere el plugin de notificaciones de Tauri **[sin
   verificar versión; decisión abierta: U17, al empezar H2]**.

**Palabras del repaso:**

| Se dice | No se dice nunca |
|---|---|
| «6 llaves piden repaso. Unos 7 minutos.» | «¡Has perdido tu racha!» |
| «Empieza a oxidarse: tocaba hace 2 días.» | «Has olvidado…», «Llevas X días sin jugar» |
| «Un repaso de 2 minutos la deja como nueva.» | «¡No dejes que se oxide!» |
| «Todas tus llaves brillan. Vuelve mañana o sigue el golpe.» | «Vuelve mañana o perderás…» |
| «Qué bien verte por aquí. Quitemos un poco de óxido.» | «Te echábamos de menos» (culpa disfrazada) |

**Lo que el óxido no hace nunca:** bajar la caja, quitar monedas, oficio, rango, insignias o
pestillos, bloquear distritos, ni aparecer fuera del juego (salvo el recordatorio opcional).

---

## 5. Modos de juego

| Modo | Dónde se entra | Desde cuándo | Duración | Alarmas | Botín | Cuenta para el dominio | Plataforma |
|---|---|---|---|---|---|---|---|
| Historia | Portada «Seguir el golpe», plano | Siempre | 31 h en total | Sí | Sí | Sí | Web y escritorio |
| Repaso: «El trabajito de la noche» | Portada, plano, llavero | Primera llave tallada | 8-12 min | No | Sí (8 por rueda) | Sí | Ambas |
| Práctica libre: «La mesa de trabajo» | Trastienda, llavero | Primera llave tallada | Libre | No | No | Solo si la llave está vencida | Ambas |
| Golpe del día | Portada | Fin de la parada 1 | 6-10 min | Sí, sin alarma general | Sí (12 por rueda + 30) | Sí | Ambas |
| Contrarreloj: «La ronda del sereno» | Trastienda | Ajuste activado y 10 llaves pulidas | 4-8 min | No | No | No (un fallo adelanta el repaso) | Ambas |
| Taller | Plano (cajas de escribir), trastienda (encargos, taller libre) | Cajas de escribir: desde la parada 3 (`J03`) con el taller preparado; `J00` a `J02` son siempre de montaje (K98). Encargos y taller libre: fin de la parada 3 (banco de trabajo) | Libre | No | Sí (fijo) | Sí (`EscribirCodigo`) | **Escritorio** |
| Modo clásico | Carrito del Tuerto, menú de la portada | Parada 0 | 10-20 min | Las del clásico | Monedero propio | No | Ambas (terminal: enlace) |

### 5.1 Historia

El golpe del siglo: paradas 0 a 15 y el Banco Central, con la estructura de §1.3. Lo cuenta la dirección
creativa (§2.4). Reglas de sistemas: §3 y §4. El final:

1. **Fases 1 a 5 del Banco Central** (temario §7.5: la cerradura, las pistas, la entrada, la caja,
   el chivato) son las ruedas de la cámara acorazada. Escritorio: escribir; web: montaje.
2. **La apertura de la cámara** con sus 15 pestillos (secuencia propia, dirección creativa §5.2).
3. **El giro** (escena).
4. **Fase 6, «La caja del siglo no se abre: se escribe»:** tu propia cerradura. Escritorio: el
   juego ejecuta tu programa y juega el atraco con él (temario §7.5). Web: montaje y una invitación
   clara a la versión de escritorio. Las dos versiones dan el rango 12.

### 5.2 Repaso: «El trabajito de la noche»

- **Qué es:** una caja especial, «la caja de la trastienda», con las ruedas de §4.8.
- **Sin alarmas** desde el principio: recordar con poca presión funciona mejor y un fallo en el
  repaso es información, no un fracaso. (Por eso la recompensa «alarma silenciosa» del temario
  para el capítulo 9 se sustituye por un trofeo.)
- **Botín:** 8 por rueda (con el factor de tropiezo) y 20 al terminar. **Oficio:** 15 por rueda,
  +10 por llave desoxidada, 30 al terminar.
- **Al terminar:** ficha con las llaves desoxidadas y la próxima cita: «La próxima: el jueves,
  3 llaves.»
- **Sin pendientes:** «Noche libre»: «Todas tus llaves brillan. Vuelve mañana o sigue el golpe.»
  Se ofrece, sin insistir, una caja de práctica.
- **Repasar aquí:** desde una parada del plano o una llave del llavero, el repaso se filtra a esa
  parada o a esa llave (cuenta igual si la llave está vencida).

### 5.3 Práctica libre: «La mesa de trabajo»

En la trastienda de la Relojería La Puntual (la base del Jefe). Se elige una llave tallada (o una
parada) y se juegan ruedas sueltas de ese concepto hasta pulsar «Dejar la mesa».

- Sin alarmas, **sin botín**, pistas gratis, explicación siempre.
- **Dominio:** solo cuenta si la llave está vencida (así practicar en masa no engaña al
  calendario). Un fallo en una llave no vencida adelanta su repaso a mañana.
- **Oficio:** 5 por rueda (10 si la llave estaba vencida), con tope de 100 al día por práctica.
- Ideal para quien quiere «machacar» un concepto que le cuesta: el juego lo permite y lo agradece,
  pero no deja que eso infle el llavero.

### 5.4 Golpe del día

- **Qué es:** una caja de 5 ruedas preparada para hoy. Se abre al terminar la parada 1.
- **Composición** (semilla = fecha de juego + identificador de la partida, reproducible):
  2 ruedas de llaves vencidas (o, si no hay, de las talladas más antiguas), 2 de la parada en
  curso y 1 **«rareza del Escribano»**: un comportamiento que sorprende, de las paradas ya abiertas
  (por ejemplo, `"año".len()` vale 4; `cerrojos += 10` sobre un `u8` que vale 250, en `--release`; el orden de un `HashMap`).
- **Reglas:** pilotos sí, alarma general no (la bolsa nunca se cae). Botín 12 por rueda y 30 al
  terminar. Oficio 40 al terminar.
- **Sello:** cada golpe del día terminado pega un sello en el álbum del Cuaderno. 40 diseños
  (tranvías, farolas, cajas, personajes) en orden aleatorio sin repetir; después, «segunda
  tirada» en otra tinta.
- **Sin rachas:** se cuenta el total («Golpes del día: 23»), que nunca baja. No hay calendario de
  días perdidos ni nada que se rompa. Los días que no se juega no existen para el juego.
- **Tarjeta en la portada:**

```
╭─ Golpe del día ──────────────────────────────────────────╮
│  5 ruedas, unos 8 minutos.                               │
│  El Mercado, El Puerto y una rareza del Escribano.       │
│                           [ Empezar el golpe del día ]   │
╰──────────────────────────────────────────────────────────╯
```

  Ya hecho: «Hecho. El de mañana estará a partir de las 4:00.»

### 5.5 Contrarreloj: «La ronda del sereno»

- **Apagado por defecto.** Se enciende en Ajustes, Juego, «Mostrar el contrarreloj». Hasta
  entonces no aparece en ningún menú y sus dos insignias no cuentan en el total del estuche.
- **Requisito:** 10 llaves pulidas («La ronda usa llaves pulidas. Te faltan 4.»).
- **Qué es:** 10 ruedas N1-N2 de llaves pulidas, de tipos de elegir (T01, T02 con opciones, T03,
  T07, T12). El sereno hace su ronda: un farol que se va apagando despacio en lugar de un reloj
  que corre.

| Tipo | Tiempo por rueda (×1) |
|---|---|
| T01 Opción múltiple | 30 s |
| T02 Predecir (con opciones) | 45 s |
| T03 ¿Compila? (dos pasos) | 45 s |
| T07 Elegir el tipo | 40 s |
| T12 Señalar | 30 s |

- **Accesible:** tiempo ×1, ×1,5, ×2 o ×3; **pausa** cuando se quiera (el código se oculta mientras
  tanto); sin destellos ni sonidos de urgencia; marca personal separada por multiplicador.
- **Sin pistas, sin alarmas, sin botín, sin oficio.** No cambia las cajas de Leitner (la soltura
  no es memoria); un fallo adelanta el repaso de esa llave a mañana.
- **Resultado:** aciertos y tiempo total frente a la marca personal. Nunca contra otras personas.
- **Por qué existe:** para quien disfruta con un poco de tensión cuando ya domina (temario, §1.7:
  «solo para conceptos ya dominados»).

### 5.6 Taller (escritorio)

| Parte | Qué es | Cómo cuenta en los sistemas |
|---|---|---|
| «Preparar el taller» (P25, `/taller/preparar`) | Detectar `rustc`, instalar `wasm32-wasip1` con permiso (`arquitectura-decision.md`, §5.1). Se ofrece la primera vez que una caja del distrito admite escritura; si no se prepara, esa caja se juega en modo montaje, como en la web | Insignia «El equipo» |
| Cajas del distrito en modo escritura (desde `J03`) | Los jefes T13 del temario con pruebas ocultas | Mismo pestillo; botín fijo; sin pilotos; insignias de «código real» |
| Encargos de las etapas | Los RETOS de `examples/etapa01..14` (T14), con sabotajes controlados | 25 monedas y 20 de oficio por encargo validado; los «Lo he hecho» manuales no cuentan para el dominio |
| Taller libre | Editor con `rustc` del jugador, sin reto | Nada (es un banco de pruebas); insignia por la primera compilación |
| Láminas del Cuaderno (K18) | Volver a ver cualquier lámina ya vista, con la manivela | Contador de láminas; sin botín |

En la web, la trastienda muestra el taller con un candado y el texto: «El taller compila tu código
en tu ordenador. Está en la versión de escritorio. Mientras tanto, cada reto tiene "Abrir en el
Playground oficial".» Todo lo demás del juego funciona igual.

### 5.7 Modo clásico

Homenaje al juego de terminal original (`src/`), que **no se toca**.

1. **La taquilla de la estación** (prólogo): la primera caja del juego es el juego de adivinar del
   capítulo 2 del Libro con interfaz nueva (`#`, `~`, `.`). Implementado en `nucleo::clasico`, copia
   intencionada de la mecánica del terminal (`arquitectura-decision.md`, §3.5).
2. **La máquina del Tuerto:** en su carrito, desde la parada 0. Una noche con las reglas originales:
   5 cajas, 60 monedas iniciales, estetoscopio a 40 (revela un dígito), silenciador a 30 (+3
   intentos), 2 alarmas y te pillan (la policía se queda la mitad **de las monedas de la
   máquina**). Monedero propio y expediente propio con los 4 rangos originales. No da botín al
   juego principal: no enseña Rust y sería una granja. Engancha con el final: en el Banco Central
   escribirás la cerradura de esta máquina (fases 1 y 2 del proyecto final).
3. **El clásico en la terminal:** en la web, el enlace «Jugar al modo clásico (terminal)» lleva a
   `revientacajas-terminal.joseardiles.online` (la VM con ttyd, `arquitectura-decision.md`, §6.2),
   que responde ahí desde la semana del 22-03-2027 (WE04); el dominio principal pasa a la web nueva
   el día de publicar la `v0.1.0` (WE05) [usuario U05; plan 6.11.5]. En escritorio, un panel con las
   instrucciones (`cargo run` en la carpeta del repositorio) y un botón para copiarlas.
4. **Huevo de pascua:** el logo ASCII original en los créditos y al llevar el dial de la portada al
   cero tres veces (§6.2, «Vuelta al cero»).

### 5.8 Noches libres (después del final)

Tras el epílogo, la portada pasa a «Noches libres»: repaso, golpe del día, práctica, contrarreloj
(si está activado), taller, cajas blindadas pendientes y repetir cualquier caja. El oficio
sigue sumando estrellas. La ciudad queda iluminada según el llavero: un distrito con todas sus
llaves sin óxido tiene todas sus ventanas encendidas.

---

## 6. Catálogo de logros (insignias)

En la interfaz se dice siempre «insignias» y «estuche»; «logro» queda para el código
(`logros.toml`). Los nombres y títulos que nombran a quien juega van en forma neutra (K102), y una
insignia no usa palabras retiradas (K93). La versión vigente del catálogo, con la entrega en la que
entra cada insignia, está en el plan maestro, 3.10.4.

### 6.1 Reglas del estuche

- **Metales** (dirección creativa, §4.9): **hierro** para las comunes, **latón** para las de
  distrito y los hábitos sostenidos, **plata** para la maestría, **pan de oro** para las secretas y
  las dos del final.
- **Rareza interna** = porcentaje estimado de personas que empiezan el juego y la consiguen:
  **común** (más del 50 %), **poco común** (20 a 50 %), **rara** (5 a 20 %), **muy rara** (menos del
  5 %). Todas son **[estimación]** y sirven solo para equilibrar el catálogo (K47, K112): el jugador
  ve **el metal**, nunca un porcentaje de jugadores, porque el juego no compara con otras personas
  y los datos de uso, que solo comparte quien quiere [usuario U04], no representan a todos. Esos
  datos (hecho `H12 insignia`) solo calibran la rareza por dentro.
- **Visibles:** muestran el nombre, la condición tal cual y el progreso («7 de 10»). **Secretas:**
  «Insignia secreta: sigue jugando» (dirección creativa, §9.4). Después del final, cada secreta
  muestra una pista de una línea sin destripar nada.
- **Lo que ninguna insignia exige:** velocidad (salvo las 2 del contrarreloj, que no existen en el
  estuche mientras el modo esté apagado), días seguidos, una dificultad concreta, ni no usar pistas
  en toda la partida.
- **Plataforma:** las marcadas como «escritorio» no cuentan en el total ni en «Estuche lleno» en la
  versión web.
- **Retroactivas:** si una actualización añade insignias, se evalúan con los contadores guardados y
  se entregan juntas con un único aviso.
- **Aviso:** breve, nunca en mitad de una rueda («Insignia conseguida: Manos limpias»); si llega
  dentro de una caja, se muestra en la ficha de resumen. La insignia se clava en el estuche con la
  fecha y el lugar («Conseguida en El Puerto el 16 de diciembre»).
- **Recompensas:** cosméticas (§8). Ninguna da monedas ni oficio.

Abreviaturas de la columna «Recompensa»: **T** título, **Tr** trofeo de la trastienda, **E**
esmalte del dial, **Po** portada del Cuaderno, **A** anilla del llavero. Las condiciones usan los
contadores y hechos de §10.6.

### 6.2 Aprendizaje: los distritos (18)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `ya_eres_de_la_banda` | Ya eres de la banda | Termina la Estación del Norte. | Hecho `ParadaTerminada { parada: 0 }` | Latón | Común | No | Carné con sello de lacre | Tr carné de la banda; T «De la banda» |
| `lacre_y_bisagra` | Lacre y bisagra | Termina el Barrio de los Casilleros. | `PestilloRetirado { parada: 1 }` | Latón | Común | No | Casillero con el lacre partido | Tr lacre de apartados; E «Lacre» |
| `ojo_de_tasador` | Ojo de tasador | Termina el Mercado de Pesos y Medidas. | `PestilloRetirado { parada: 2 }` | Latón | Común | No | Lupa sobre una báscula | Tr lupa de tasador |
| `lo_ultimo_sin_punto_y_coma` | Lo último, sin punto y coma | Termina la Calle de los Oficios. | `PestilloRetirado { parada: 3 }` | Latón | Común | No | Paquete sobre un mostrador | Tr banco de trabajo en miniatura |
| `la_palanca_de_freno` | La palanca de freno | Termina las Cocheras del Tranvía. | `PestilloRetirado { parada: 4 }` | Latón | Poco común | No | Palanca de freno de tranvía | Tr billete de tranvía perforado |
| `una_llave_un_dueno` | Una llave, un dueño | Termina El Puerto. | `PestilloRetirado { parada: 5 }` | Latón | Poco común | No | Llave patentada con chapa | Tr llave patentada; T «Una llave, un dueño» |
| `pase_de_visita` | Pase de visita | Termina el Archivo Municipal. | `PestilloRetirado { parada: 6 }` | Latón | Poco común | No | Pase azul con un ojo | Tr pase de visita enmarcado |
| `ficha_bien_rellena` | Ficha bien rellena | Termina la Jefatura. | `PestilloRetirado { parada: 7 }` | Latón | Poco común | No | Ficha policial sellada | Tr tu ficha de la Jefatura |
| `todas_las_rampas` | Todas las rampas | Termina Casino Oriente. | `PestilloRetirado { parada: 8 }` | Latón | Poco común | No | Ficha de ruleta | Tr ficha del Casino Oriente |
| `atencion_al_publico` | Atención al público | Termina el Ayuntamiento. | `PestilloRetirado { parada: 9 }` | Latón | Rara | No | Letrero de ventanilla | Tr sello de goma del Ayuntamiento |
| `resguardo_en_mano` | Resguardo en mano | Termina el Gran Hotel Continental. | `PestilloRetirado { parada: 10 }` | Latón | Rara | No | Resguardo de guardarropa | Tr resguardo número 8 |
| `telegrama_devuelto` | Telegrama devuelto | Termina Correos y Telégrafos. | `PestilloRetirado { parada: 11 }` | Latón | Rara | No | Telegrama con flecha de vuelta | Tr telegrama enmarcado |
| `insignia_de_gremio` | Insignia de gremio | Termina el Barrio de los Gremios. | `PestilloRetirado { parada: 12 }` | Latón | Rara | No | Escudo gremial | Tr insignia del gremio |
| `hilo_de_laton` | Hilo de latón | Termina la Torre del Reloj. | `PestilloRetirado { parada: 13 }` | Latón | Rara | No | Dos cintas atadas con un hilo | Tr engranaje de la torre |
| `ensayo_general` | Ensayo general | Termina La Maqueta. | `PestilloRetirado { parada: 14 }` | Latón | Rara | No | Maqueta con piloto verde | Tr maqueta del Banco |
| `la_cinta_arranca` | La cinta arranca | Termina La Conservera del Muelle. | `PestilloRetirado { parada: 15 }` | Latón | Rara | No | Cinta con latas | Tr lata «La Ruta de Escape» |
| `el_golpe_del_siglo` | El golpe del siglo | Abre la cámara del Banco Central. | Hecho `CamaraAbierta` | Pan de oro | Rara | No | Puerta de cámara con 15 pestillos | Tr cerradura a medio hacer; E «Pan de oro» |
| `la_siguiente_caja` | La siguiente caja | Escribe y compila tu propia cerradura en el reto final (escritorio). | `FinalSuperado { modo: Escritura }` | Pan de oro | Muy rara | No | Cerradura con pluma de latón | T «Maestría cerrajera» (o «Maestra cerrajera», «Maestro cerrajero») |

### 6.3 Aprendizaje: los hábitos de quien aprende (24)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `un_informe_no_una_nota` | Una ficha, no una nota (K93) | Lee entera tu primera ficha del Escribano. | `fichas_leidas >= 1` | Hierro | Común | No | Ficha y pluma | T «Buena lectura de fichas» |
| `con_su_permiso` | Con su permiso | Lee enteras 50 fichas del Escribano. | `fichas_leidas >= 50` | Latón | Poco común | No | Ficha con sello «Conforme» | Po «Papel de oficio» |
| `lector_de_letra_pequena` | Letra pequeña | Lee 10 mensajes originales de `rustc` completos. | `mensajes_originales_leidos >= 10` | Latón | Poco común | No | Lupa sobre letra menuda | T «Letra pequeña» |
| `traduccion_jurada` | Traducción jurada | Lee el mensaje original de 25 códigos de error distintos. | `len(codigos_originales) >= 25` | Plata | Rara | No | Sello de traductor | Po «Diccionario» |
| `amigo_del_escribano` | Con el favor del Escribano | Arregla 10 errores aplicando la sugerencia `help:`, sin pistas. | `arreglos_con_help_sin_pistas >= 10` | Latón | Poco común | No | Escribano con la mano en alto | T «Con el favor del Escribano» |
| `primera_vuelta_de_manivela` | Primera vuelta de manivela | Recorre una lámina entera con la manivela. | `len(guiones_completos) >= 1` | Hierro | Común | No | Manivela | T «Mano en la manivela» |
| `mecanico_de_laminas` | Mecánico de láminas | Recorre enteros con la manivela 30 guiones de lámina distintos (hay 20 láminas y 69 guiones, canon d.1). | `len(guiones_completos) >= 30` | Latón | Poco común | No | Engranaje sobre una lámina | Po «Papel de calco» |
| `marcha_atras` | Marcha atrás | Usa «Paso atrás» 20 veces para volver a mirar un paso de una lámina. | `pasos_atras >= 20` | Hierro | Común | No | Flecha curva de latón | T «Sin prisa» |
| `esta_vez_si` | Esta vez sí | Alinea una rueda que habías fallado, después de leer su ficha. | `ruedas_tras_fallo_con_ficha >= 1` | Hierro | Común | No | Rueda con muesca roja que encaja | T «Esta vez sí» |
| `cada_error_una_leccion` | Cada error, una lección | Alinea 25 ruedas que habías fallado, después de leer su ficha. | `ruedas_tras_fallo_con_ficha >= 25` | Latón | Poco común | No | Rueda con tres muescas | Po «Lápiz de Ferrán» |
| `estabas_seguro` | Lo dabas por hecho | Falla marcando «Lo sé», lee la explicación y acierta la variante. | `hipercorrecciones >= 1` | Hierro | Común | No | Interrogación grabada | T «Apuntado» |
| `todavia` | Todavía | Pulsa «No lo sé todavía», lee la explicación y acierta la variante sin pistas. | `no_lo_se_y_luego_bien >= 1` | Hierro | Común | No | Reloj de arena | T «Todavía» |
| `honradez_de_oficio` | Honradez de oficio | Haz lo mismo 10 veces. | `no_lo_se_y_luego_bien >= 10` | Latón | Poco común | No | Mano abierta | T «Honradez de oficio» |
| `explicamelo_como_a_ferro` | Explícamelo como a Ferro | Acierta 10 preguntas del porqué. | `porques_acertados >= 10` | Hierro | Común | No | Ferro con la pinza en alto | T «Buena explicación» |
| `raton_de_biblioteca` | Ratón de biblioteca | Abre el Libro desde 10 secciones distintas. | `len(libro_secciones) >= 10` | Hierro | Poco común | No | Libro abierto | Po «Piel de archivo» |
| `el_libro_entero` | El Libro entero | Abre todas las secciones del Libro que enlaza el juego. | `libro_secciones ⊇ lista("secciones_enlazadas")` | Plata | Rara | No | Libro con cinta de pan de oro | T «Del Libro» |
| `etiquetas_de_equipaje` | Etiquetas de equipaje | Abre 25 términos distintos del glosario. | `len(glosario_terminos) >= 25` | Hierro | Poco común | No | Etiqueta con cordel | T «Con vocabulario» |
| `escribano_o_inspectora` | ¿Escribano o inspectora? | Clasifica bien 10 situaciones entre «no compila» y «se detiene al ejecutar». | `clasificaciones_compilar_ejecutar_bien >= 10` | Hierro | Común | No | Pluma y linterna cruzadas | T «Ojo clínico» |
| `procura_que_no_nos_veamos` | Procura que no nos veamos | Ve a la inspectora Montero explicar 5 pánicos distintos. | `len(panicos_vistos) >= 5` | Hierro | Poco común | No | Cono de linterna | T «Trato con Montero» |
| `y_por_que_no_la_otra` | ¿Y por qué no la otra? | Abre la explicación de alguna opción que no elegiste en 15 ruedas. | `distractores_explorados >= 15` | Hierro | Poco común | No | Dial con dos agujas | T «Curiosidad de oficio» |
| `hay_mas_de_un_camino` | Hay más de un camino | Tras arreglar un error, mira los otros arreglos válidos 5 veces. | `otros_arreglos_vistos >= 5` | Hierro | Poco común | No | Aguja de desvío de vías | T «Hay más de un camino» |
| `ahora_si_lo_veo` | Ahora sí lo veo | Corrige una idea a revisar que el juego te había anotado en el Cuaderno. | `malentendidos_corregidos >= 1` | Latón | Poco común | No | Ojo tras una lupa | T «Ahora sí lo veo» |
| `sin_chuleta` | Sin chuleta | Acierta sin pistas las dos preguntas finales del plan del Jefe en 5 distritos. | `len(planes_sin_chuleta) >= 5` | Hierro | Poco común | No | Papel doblado tachado | T «Sin chuleta» |
| `cuaderno_al_dia` | Cuaderno al día | Relee en el Cuaderno el apunte de 10 conceptos. | `len(cuaderno_apuntes_leidos) >= 10` | Hierro | Poco común | No | Cuaderno y lápiz | T «Cuaderno al día» |

### 6.4 Maestría (22)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `primera_talla` | Primera talla | Talla tu primera llave. | Hecho `LlaveTallada` (la primera) | Hierro | Común | No | Llave con un diente | T «Con llave propia» |
| `primer_brillo` | Primer brillo | Pule tu primera llave. | Hecho `LlavePulida` (la primera) | Latón | Común | No | Llave con destello | A «Anilla de latón» |
| `diez_llaves_pulidas` | Diez llaves pulidas | Pule 10 llaves. | `llaves_pulidas_alguna_vez >= 10` | Latón | Poco común | No | Abanico de llaves | T «Llavero en marcha» |
| `bien_guardada` | Bien guardada | Lleva una llave a consolidada (caja 5). | Hecho `LlaveConsolidada` | Latón | Poco común | No | Llave en su estuche | T «Memoria de archivo» |
| `aro_completo` | Aro completo | Pule todas las llaves de un distrito. | Alguna parada con todas sus llaves `pulida_alguna_vez` | Plata | Poco común | No | Aro lleno | A «Cadena de reloj» |
| `el_oficio` | El oficio | Pule todas las llaves de las paradas 1 a 4. | Todas las llaves de las paradas 1-4 `pulida_alguna_vez` | Plata | Rara | No | Cuatro llaves cruzadas | T «Con oficio» |
| `las_reglas` | Las reglas | Pule todas las llaves de las paradas 5 a 9. | Igual, paradas 5-9 | Plata | Rara | No | Llave patentada y pase de obra | A «Anilla de plata» |
| `el_plan` | El plan | Pule todas las llaves de las paradas 10 a 15. | Igual, paradas 10-15 | Plata | Rara | No | Plano del Banco | T «Con plan» |
| `llavero_de_maestro` | Llavero de maestro | Pule todas las llaves del juego. | Todas las llaves `pulida_alguna_vez` | Plata | Muy rara | No | Llavero completo | A «Anilla de pan de oro» |
| `ni_un_prestamo_de_mas` | Ni un préstamo de más | Pule todas las llaves de la sala «Ventanillas de consulta» del Archivo (préstamos). | Conceptos `C06.*` `pulida_alguna_vez` | Plata | Poco común | No | Pase de visita y pase de obra | T «Ni un préstamo de más» |
| `ni_un_byte_partido` | Ni un byte partido | Pule todas las llaves de la «Sala de recortes» del Archivo (*slices* y texto). | Conceptos `C07.*` | Plata | Poco común | No | Una eñe entera en una cinta | T «Ni un byte partido» |
| `ni_una_referencia_colgando` | Ni una referencia colgando | Pule todas las llaves de la Torre del Reloj. | Conceptos `C14.*` | Plata | Rara | No | Cinta de tiempo atada | A «Anilla de la Torre» |
| `manos_limpias` | Manos limpias | Abre una caja sin pedir ninguna pista. | `CajaAbierta { pistas: 0 }` | Plata | Común | No | Guantes blancos | T «Manos limpias» |
| `ni_una_sola_alarma` | Ni una sola alarma | Abre una caja del distrito sin alarmas y sin pistas. | `CajaDistritoAbierta { alarmas: 0, pistas: 0 }` | Latón | Poco común | No | Campana con el badajo atado | T «Ni una sola alarma» |
| `noche_sin_alarmas` | Noche sin alarmas | Termina un distrito sin que salte ninguna alarma en sus cajas. | `PestilloRetirado` con `alarmas_total == 0` en esa parada | Plata | Rara | No | Piloto apagado | T «Ni un ruido» |
| `se_lo_que_se` | Sé lo que sé | De tus últimas 40 respuestas marcadas «Lo sé», acierta 36 o más. | Ventana de 40 «Lo sé» con `aciertos >= 36` | Plata | Rara | No | Balanza en equilibrio | T «Sé lo que sé» |
| `nada_en_el_apartado` | Nada en el apartado | Acierta sin pistas 5 ruedas distintas que piden manejar un `None` sin `unwrap()`. | `len(ruedas_none_sin_unwrap) >= 5` (retos con etiqueta `none-sin-unwrap`) | Hierro | Poco común | No | Apartado de correos vacío | T «La inspectora no vino» |
| `cazaimpostores` | Cazaimpostores | En La Maqueta, descubre con tus pruebas a todos los impostores de la caja del distrito. | Hecho `ImpostoresDescubiertos { todos: true }` | Plata | Rara | No | Lupa sobre la maqueta | T «Cazaimpostores» |
| `doble_comprobacion` | Doble comprobación | Escribe (o monta, en la web) 10 pruebas que pasen en La Maqueta. | `pruebas_propias_pasadas >= 10` | Plata | Poco común | No | Dos pilotos verdes | T «Yo compruebo» |
| `codigo_real` | Código real | Abre una caja del distrito escribiendo el código (escritorio). | `CajaDistritoAbierta { modo: Escritura }` | Plata | Poco común | No | Pluma y engranaje | T «Código real» |
| `todo_a_mano` | Todo a mano | Abre en modo escritura todas las cajas del distrito que lo admiten (escritorio). | Todas las cajas con `admite_escritura` abiertas en ese modo | Plata | Muy rara | No | Guante y pluma | T «Todo a mano» |
| `trabajo_de_orfebre` | Trabajo de orfebre | Consigue pan de oro en todos los criterios de la rúbrica del Banco Central (escritorio; la rúbrica usa latón, plata y pan de oro, K38). | Hecho `RubricaBanco { todo_pan_de_oro: true }` | Pan de oro | Muy rara | No | Cerradura con filete de pan de oro | T «Orfebre de cerraduras» |

### 6.5 Perseverancia (17)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `primer_clac` | Primer clac | Abre tu primera caja. | `cajas_abiertas >= 1`. Se gana en la taquilla de la estación, que cuenta como caja 1 del prólogo; frase: «Todos empezamos por la taquilla de la estación» [usuario FP12, K103] | Hierro | Común | No | La taquilla de la estación, con la puerta abierta (K124) | T «Primer clac» |
| `cien_ruedas` | Cien ruedas | Alinea 100 ruedas. | `ruedas_alineadas >= 100` | Hierro | Común | No | Rueda grabada con un 100 | T «Cien ruedas» |
| `quinientas_ruedas` | Quinientas ruedas | Alinea 500 ruedas. | `ruedas_alineadas >= 500` | Latón | Rara | No | Rueda grabada con un 500 | T «Quinientas ruedas» |
| `despues_del_timbre` | Después del timbre | Abre una caja en la que sonó la alarma general. | `CajaAbierta { alarma_general: true }` | Hierro | Común | No | Timbre con un lazo | T «Después del timbre» |
| `una_marcha_mas_corta` | Una marcha más corta | Acepta «Bajar una marcha» y termina esa caja. | `BajarMarchaAceptada { caja }` seguido de `CajaAbierta { caja }` | Hierro | Poco común | No | Palanca de cambios | T «A mi ritmo» |
| `se_ve_mejor_asi` | Se ve mejor así | Termina un refuerzo de Reme y acierta la siguiente rueda de ese concepto. | `refuerzos_aprovechados >= 1` | Hierro | Común | No | Lápiz de Reme sobre una lámina (K07) | T «Se ve mejor así» |
| `cliente_del_tuerto` | Cliente del Tuerto | Alinea una rueda en la que usaste las tres pistas. | `RuedaAlineada { pista: 3 }` | Hierro | Común | No | Estetoscopio, rayos X y chuleta | T «Cliente del Tuerto» |
| `el_trabajito_de_la_noche` | El trabajito de la noche | Termina tu primer repaso. | `repasos_terminados >= 1` | Hierro | Común | No | Farola y llave | T «Del turno de noche» |
| `quitar_el_oxido` | Quitar el óxido | Desoxida 10 llaves. | `llaves_desoxidadas >= 10` | Hierro | Común | No | Lija y llave | T «Quitaóxidos» |
| `lija_fina` | Lija fina | Desoxida 100 llaves. | `llaves_desoxidadas >= 100` | Latón | Rara | No | Llave brillante sobre lija | E «Herrumbre noble» |
| `sin_oxido` | Sin óxido | Deja tu llavero sin ninguna llave oxidada, con al menos 30 llaves talladas. | Al terminar un repaso o al cambiar de día: `talladas >= 30 && oxidadas == 0` | Plata | Poco común | No | Llavero reluciente | T «Sin óxido» |
| `de_vuelta_en_herrumbre` | De vuelta en Herrumbre | Vuelve después de 14 días o más y termina la puesta al día. | `PuestaAlDiaTerminada { ausencia_dias >= 14 }` | Hierro | Poco común | No | Maleta en el andén | T «De vuelta» |
| `cliente_de_la_casa` | Cliente de la casa | Termina 10 golpes del día, los días que quieras. | `golpes_del_dia >= 10` | Hierro | Común | No | Sello de correos | T «Cliente de la casa» |
| `mesa_reservada` | Mesa reservada | Termina 50 golpes del día. | `golpes_del_dia >= 50` | Latón | Rara | No | Taza de café | T «Mesa reservada» |
| `lo_duro_hecho` | Lo duro, hecho | Termina El Puerto, el Archivo Municipal y la Torre del Reloj. | Pestillos 5, 6 y 13 retirados | Latón | Rara | No | Tres pestillos | T «Lo duro, hecho» |
| `con_soltura` | Con soltura | Aprueba una prueba de acceso o un examen de acceso. | `PruebaAccesoAprobada` o `ExamenAprobado` | Latón | Poco común | No | Billete perforado | T «Con soltura» |
| `desastre_arreglado` | Desastre arreglado | Arregla 5 desastres del Palanca. | `desastres_palanca_arreglados >= 5` | Latón | Común | No | Palanqueta con una tirita | T «Arregladesastres» |

### 6.6 Exploración (12)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `herrumbre_desde_arriba` | Herrumbre desde arriba | Abre la vista Ciudad del plano. | `Exploracion::VistaCiudad` | Hierro | Común | No | Tejados y farolas | T «Del vecindario» |
| `de_dia_y_de_noche` | De día y de noche | Abre una caja con el modo noche y otra con el modo día. | `modos_color_con_caja ⊇ {noche, dia}` | Hierro | Común | No | Luna y sol en un dial | T «De día y de noche» |
| `fin_de_trayecto` | Fin de trayecto | Lee el plan del Jefe de las 16 paradas. | `len(planes_vistos) == 16` | Latón | Rara | No | Billete picado 16 veces | T «Fin de trayecto» |
| `el_equipo` | El equipo | Prepara el taller: Rust encontrado y destino `wasm32-wasip1` instalado (escritorio). | Hecho `TallerPreparado` | Hierro | Poco común | No | Caja de herramientas | T «Con equipo» |
| `del_juego_al_codigo` | Del juego al código | Ejecuta tu primera etapa de `examples/` desde el taller (escritorio). | Hecho `EtapaEjecutada` | Hierro | Poco común | No | Ventana de terminal | T «Del juego al código» |
| `la_ruta_completa` | La ruta completa | Valida al menos un encargo en cada una de las 14 etapas (escritorio). | `len(etapas_con_encargo) == 14` | Plata | Muy rara | No | Mapa de 14 paradas | T «La ruta completa» |
| `fuera_de_casa` | Fuera de casa | Abre un reto en el Playground oficial de Rust. | `Exploracion::Playground` | Hierro | Poco común | No | Puerta entreabierta | T «Fuera de casa» |
| `vieja_escuela` | Vieja escuela | Abre el modo clásico (la máquina del Tuerto). | `Exploracion::Clasico` | Hierro | Común | No | Pantalla con `#`, `~` y `.` | T «Vieja escuela» |
| `como_en_los_viejos_tiempos` | Como en los viejos tiempos | Termina una noche en la máquina del Tuerto con el rango «Leyenda del hampa». | `NocheClasica { rango: 4 }` | Latón | Rara | No | Corona del hampa en ASCII | T «Leyenda clásica» |
| `carpeta_de_laminas` | La carpeta de láminas (K18) | Vuelve a ver 10 láminas desde las Láminas del Cuaderno. | `len(laminas_cuaderno) >= 10` | Hierro | Poco común | No | Cajonera de planos | T «De archivo» |
| `la_ronda_del_sereno` | La ronda del sereno | Termina una ronda contrarreloj (solo con el modo activado). | `ContrarrelojTerminada` | Hierro | Poco común | No | Farol de sereno | T «De ronda» |
| `sereno_de_oficio` | Sereno de oficio | Acierta 9 de 10 en una ronda con el tiempo ×1. | `ContrarrelojTerminada { aciertos >= 9, multiplicador: 100 }` | Latón | Rara | No | Farol y chuzo | T «Sereno de oficio» |

### 6.7 Curiosidad (8)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `las_tripas_del_escribano` | Las tripas del Escribano | Usa «Ver cómo está hecho» y abre la función que evaluó tu respuesta. | `len(funciones_nucleo_vistas) >= 1` | Hierro | Poco común | No | Autómata con la tapa abierta | T «Ojo para los engranajes» |
| `lector_de_codigo_fuente` | Código fuente a la vista | Abre 10 funciones distintas del núcleo con «Ver cómo está hecho». | `len(funciones_nucleo_vistas) >= 10` | Latón | Rara | No | Engranajes bajo una lupa | T «Código fuente a la vista» |
| `la_version_larga` | La versión larga | Abre la explicación larga de 5 códigos de error en el índice oficial. | `len(explicaciones_largas) >= 5` | Hierro | Poco común | No | Rollo de papel | T «La versión larga» |
| `notas_al_margen` | Notas al margen | Lee 10 avisos del Escribano (sus notas a lápiz). | `avisos_leidos >= 10` | Hierro | Poco común | No | Lápiz | T «Notas al margen» |
| `clic_clic` | Clic-clic | Toca a Ferro 5 veces seguidas. | `toques_ferro_seguidos >= 5` | Hierro | Común | No | Ferro de lado | T «Amistad de cuerda» |
| `gente_de_oficio` | Gente de oficio | Lee los créditos hasta el final. | `Exploracion::CreditosCompletos` | Hierro | Poco común | No | Rótulo fileteado | T «Gente de oficio» |
| `el_cuaderno_del_jefe` | El cuaderno del Jefe | Lee el código que decide tus repasos (se abre tras La Conservera). | `Lectura::CuadernoDelJefe` | Latón | Rara | No | Cuaderno con cierre de llave | T «El cuaderno del Jefe, leído» |
| `diccionario_de_bolsillo` | Diccionario de bolsillo | Abre todas las entradas del glosario. | `glosario_terminos ⊇ lista("glosario")` | Latón | Rara | No | Libreta con pestañas | T «Diccionario de bolsillo» |

### 6.8 Secretos (7)

Todas de pan de oro y ocultas. La condición se cumple con una interacción opcional del mundo
(`Exploracion::EscenaSecreta(id)`), salvo «Leer el plano» y «Vuelta al cero».

| Id | Nombre | Descripción (visible al conseguirla) | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `leer_el_plano` | Leer el plano | Encuentra las 6 pistas del giro antes del final. | `len(pistas_giro) == 6` antes de `FinalSuperado` (cada pista es un detalle que se puede «Mirar de cerca»: dirección creativa §2.5) | Pan de oro | Muy rara | Sí | Plano con 6 marcas | T «Lo sabía» |
| `me_debes_un_cafe` | Me debes un café | Después del final, visita la Jefatura de noche. | `EscenaSecreta("cafe_montero")` | Pan de oro | Rara | Sí | Dos tazas de café | T «Del café de Montero» |
| `vuelta_al_cero` | Vuelta al cero | En la portada, lleva el dial al cero tres veces seguidas con el teclado. | Hecho `DialCeroTriple` (revela el logo ASCII original) | Pan de oro | Rara | Sí | Dial en el cero | T «Vuelta al cero» |
| `un_cangrejo_conocido` | Un cangrejo conocido | Encuentra al primo de Ferro en La Conservera. | `EscenaSecreta("primo_de_ferro")` (guiño a Ferris, dominio público CC0) | Pan de oro | Rara | Sí | Cangrejo naranja | T «Familia de Ferro» |
| `herrumbre` | Herrumbre | Pregunta a Reme por el nombre de la ciudad. | `EscenaSecreta("nombre_ciudad")` | Pan de oro | Poco común | Sí | Gota de óxido | T «Rust, en castellano» |
| `el_palanca_ensaya` | El Palanca ensaya | En La Maqueta, ayuda al Palanca a escribir su primera prueba. | `EscenaSecreta("palanca_prueba")` (escena opcional con un reto de completar una prueba) | Pan de oro | Rara | Sí | Palanqueta y piloto verde | T «Profe del Palanca» |
| `la_ultima_pagina` | La última página | Lee la última página del Libro abierto en el taller de Ferrán. | `EscenaSecreta("ultima_pagina")` | Pan de oro | Rara | Sí | Libro abierto con marcapáginas | T «La última página» |

### 6.9 Coleccionismo (10)

| Id | Nombre | Descripción | Condición exacta | Metal | Rareza | Oculta | Icono | Recompensa |
|---|---|---|---|---|---|---|---|---|
| `esmalte_nuevo` | Esmalte nuevo | Ponle al dial un esmalte distinto del de serie. | `equipados.esmalte != "verde_botella"` | Hierro | Común | No | Gota de esmalte | — (la insignia) |
| `carta_de_esmaltes` | Carta de esmaltes | Consigue 8 esmaltes del dial. | `len(esmaltes_poseidos) >= 8` | Latón | Rara | No | Muestrario de esmaltes | T «Carta de esmaltes» |
| `placas_de_fabricante` | Placas de fabricante | Consigue todas las placas. | `len(placas_poseidas) == 10` | Latón | Muy rara | No | Placa con dos tornillos | T «Coleccionismo de placas» |
| `album_de_sellos` | Álbum de sellos | Reúne 10 sellos del golpe del día. | `len(sellos) >= 10` | Hierro | Común | No | Sello dentado | — (la insignia) |
| `album_completo` | Álbum completo | Reúne los 40 sellos. | `len(sellos) >= 40` | Latón | Rara | No | Álbum cerrado | T «Filatelia de Herrumbre» |
| `estuche_a_medias` | Estuche a medias | Consigue 30 insignias. | `len(logros) >= 30` | Latón | Poco común | No | Estuche entreabierto | T «Estuche a medias» |
| `estuche_lleno` | Estuche lleno | Consigue todas las insignias que no son secretas (las de tu plataforma). | `logros ⊇ visibles(plataforma)` | Plata | Muy rara | No | Estuche cerrado con cinta | T «Estuche lleno» |
| `cuaderno_lleno` | Cuaderno lleno | Talla todas las llaves: un apunte por concepto. | `talladas == total_conceptos` (148, canon d.1) | Latón | Rara | No | Cuaderno gordo | Po «Marmoleado» |
| `vecino_de_herrumbre` | Vecino de Herrumbre | Paga 5 obras de la ciudad. | `len(obras) >= 5` | Hierro | Poco común | No | Farola nueva | T «Del barrio» |
| `todas_las_farolas` | Todas las farolas | Paga todas las obras de Herrumbre. | `len(obras) == 17` | Latón | Muy rara | No | Ciudad iluminada | T «Mecenazgo de Herrumbre» |

### 6.10 Recuento

| Categoría | Insignias | Premian aprender | Hierro | Latón | Plata | Pan de oro | Solo escritorio |
|---|---|---|---|---|---|---|---|
| Aprendizaje: distritos | 18 | 18 | 0 | 16 | 0 | 2 | 1 |
| Aprendizaje: hábitos | 24 | 24 | 15 | 7 | 2 | 0 | 0 |
| Maestría | 22 | 22 | 2 | 4 | 15 | 1 | 3 |
| Perseverancia | 17 | 14 | 10 | 6 | 1 | 0 | 0 |
| Exploración | 12 | 5 | 8 | 3 | 1 | 0 | 3 |
| Curiosidad | 8 | 6 | 5 | 3 | 0 | 0 | 0 |
| Secretos | 7 | 2 | 0 | 0 | 0 | 7 | 0 |
| Coleccionismo | 10 | 1 | 3 | 6 | 1 | 0 | 0 |
| **Total** | **118** | **92 (78 %)** | **43** | **45** | **20** | **10** | **7** |

Recuento comprobado con un script sobre las tablas de esta sección **[verificado]**.

«Premian aprender» cuenta las insignias cuya condición es una acción de aprendizaje (leer la ficha,
el mensaje original, el Libro o el Cuaderno; usar la manivela; arreglar tras fallar; admitir que no
se sabe; repasar; usar pistas; depurar; demostrar dominio o terminar un distrito). En perseverancia
quedan fuera «Primer clac», «Cien ruedas» y «Quinientas ruedas»; en exploración, las de vista,
modo de color, Playground, modo clásico y contrarreloj; en curiosidad, «Clic-clic» y «Gente de
oficio»; en secretos solo cuentan «Leer el plano» (atención al relato) y «El Palanca ensaya»
(escribir una prueba); en coleccionismo, «Cuaderno lleno». Velocidad: solo 2 (contrarreloj).

### 6.11 Formato en `contenido/logros.toml`

```toml
[[logro]]
id = "lector_de_letra_pequena"
nombre = "Letra pequeña"
descripcion = "Lee 10 mensajes originales de rustc completos."
ambiente = "El Escribano te saluda con la cabeza."      # texto de la dirección creativa §9.4
categoria = "aprendizaje"
metal = "laton"
rareza = "poco_comun"            # estimación; se recalibra con pruebas
oculto = false
plataforma = "todas"             # "todas" | "escritorio"
icono = "insignias/lector-de-letra-pequena.svg"
recompensas = [{ tipo = "titulo", id = "lector_de_letra_pequena" }]
condicion = { contador = "mensajes_originales_leidos", al_menos = 10 }

[[logro]]
id = "noche_sin_alarmas"
nombre = "Noche sin alarmas"
descripcion = "Termina un distrito sin que salte ninguna alarma en sus cajas."
categoria = "maestria"
metal = "plata"
rareza = "rara"
oculto = false
condicion = { hecho = "pestillo_retirado", filtro = { alarmas_total = 0 } }

[[logro]]
id = "sin_oxido"
nombre = "Sin óxido"
descripcion = "Deja tu llavero sin ninguna llave oxidada, con al menos 30 llaves talladas."
categoria = "perseverancia"
metal = "plata"
rareza = "poco_comun"
oculto = false
condicion = { todas = [
  { estado = "llaves_talladas", al_menos = 30 },
  { estado = "llaves_oxidadas", como_mucho = 0 },
] }
```

`cargo xtask contenido` valida que cada `contador`, `conjunto`, `hecho`, `estado` y `lista`
existe, que cada recompensa existe en el catálogo cosmético y que ningún logro visible usa una
condición imposible en su plataforma.

---

## 7. Barras de progreso, estadísticas e historial

### 7.1 Catálogo de métricas

Todas las calcula el núcleo (Rust) a partir de la partida; la interfaz solo las pinta
(`arquitectura-decision.md`, §4.3: `VistaPartida`). «Ruedas jugadas» cuenta cada primera
presentación de una ranura, no las variantes que vuelven tras un fallo.

| Id | Nombre en pantalla | Qué mide | Fórmula | Dónde aparece |
|---|---|---|---|---|
| `ruedas_caja` | Ruedas | Avance dentro de la caja | alineadas / ruedas de la caja | HUD de la caja; ficha de resumen |
| `cola_ruedas` | (texto bajo las ruedas) | Qué rueda vuelve y cuándo | posición de cada rueda en espera | HUD de la caja |
| `bolsa` | Bolsa | Botín de esta caja aún sin cobrar | Σ botín de las ruedas alineadas, ×0,5 tras la alarma general | HUD de la caja |
| `alarmas_caja` | Alarmas | Pilotos encendidos | encendidos / 3 | HUD de la caja |
| `monedas` | Monedas | Monedero | `economia.monedas` | HUD, mercado, trastienda |
| `cajas_parada` | Cajas | Avance del distrito | cajas obligatorias abiertas / cajas obligatorias, contando la caja del distrito («Caja 2 de 4», K24); aparte, caja blindada (sí o no) | Plano (anillo de segmentos), tarjeta de la parada |
| `paradas` | Paradas terminadas | Avance de la historia | pestillos retirados + parada 0 terminada, sobre 16 | Portada, expediente |
| `pestillos` | Pestillos | Lo que falta para el Banco | retirados / 15; dorados aparte | Portada (la puerta), plano |
| `avance_historia` | Avance del golpe | Avance fino de la historia | ruedas obligatorias alineadas alguna vez / 226, en % entero | Expediente |
| `llaves` | Llaves | Estado del llavero | recuento por talla (en bruto, talladas, pulidas, consolidadas) y por óxido | Llavero, plano (por parada), portada (aviso) |
| `dominio_global` | Llaves pulidas | Lo aprendido de verdad | llaves dominadas ahora / conceptos de las paradas abiertas (y sobre el total, en pequeño) | Expediente (número grande) |
| `dominio_parada` | Pulidas en esta parada | Dominio por distrito | dominadas / conceptos de la parada | Plano, llavero (por aro), expediente (barras) |
| `oficio` | Oficio | Esfuerzo acumulado | puntos; barra = (puntos − umbral del rango) / (umbral siguiente − umbral del rango) | Portada (placa de nombre), expediente, ficha de resumen |
| `estrellas` | Estrellas de oficio | Oficio tras el rango 12 | (puntos − 18 000) / 3000 | Placa de nombre |
| `repaso_hoy` | Llaves que piden repaso | Repaso pendiente hoy | llaves vencidas (hasta el límite) y minutos estimados = ruedas × 70 s, con una rueda por llave, sin contar las ruedas nuevas y redondeado hacia arriba al minuto («3 llaves piden repaso. Unos 4 minutos.», K95) | Portada, plano, llavero |
| `proximo_repaso` | Próximo repaso | Cuándo vuelve una llave | `proximo_repaso` en fecha local | Ficha de la llave |
| `acierto_primer_intento` | Acierto al primer intento | Precisión sin ayuda | ruedas acertadas al primer intento sin pistas / ruedas jugadas; por parada y global; últimos 30 días y total | Expediente |
| `uso_pistas` | Pistas | Cuánta ayuda se usa | % de ruedas con alguna pista, y por pista (estetoscopio, rayos X, chuleta) | Expediente |
| `retencion` | Lo que recuerdas tras una semana | Retención | aciertos en repasos de llaves en caja ≥ 3 (intervalo ≥ 7 días) / esos repasos; tendencia de 4 semanas | Expediente |
| `calibracion` | ¿Sabes lo que sabes? | Calibración | % de acierto con «Lo sé» frente a «Lo dudo» (últimas 100 marcadas) | Expediente; aviso si «Lo sé» < 80 % |
| `malentendidos` | Ideas a revisar | Concepciones erróneas activas | distractores elegidos 2 o más veces sin corregir después | Cuaderno, expediente (con enlace al reto de contraste) |
| `lectura_errores` | Lectura de errores | Oficio de leer a `rustc` | fichas leídas; mensajes originales; arreglos con `help:` sin pistas; en escritorio, mediana de compilaciones hasta compilar | Expediente |
| `codigo_real` | Código real | Transferencia (escritorio) | cajas del distrito en modo escritura; encargos validados; pruebas propias que pasan | Expediente (solo escritorio) |
| `tiempo` | Tiempo de juego | Dedicación | minutos con la ventana activa y alguna acción en los 2 minutos anteriores | Expediente, diario. **Nunca** tiempo por rueda |
| `noches_trabajadas` | Noches trabajadas | Constancia sin rachas | días de juego con al menos un repaso terminado; total acumulado, nunca baja | Expediente |
| `golpes_del_dia` | Golpes del día | Constancia sin rachas | total terminado | Expediente, álbum de sellos |
| `insignias` | Insignias | Estuche | conseguidas / visibles en la plataforma; secretas encontradas aparte | Estuche, expediente |
| `progreso_insignia` | (bajo cada insignia) | Lo que falta | valor actual / objetivo de su condición | Estuche |
| `ajuste_cerraduras` | Ajuste de las cerraduras | Qué hace el ajuste automático | más guiadas, normales o más exigentes | Expediente; ficha de resumen al cambiar |
| `coleccion` | Colección | Cosméticos | poseídos / total, por categoría | Trastienda |
| `obras` | Obras de la ciudad | Sumidero visible | pagadas / 17 | Vista Ciudad |

### 7.2 El expediente

P19, rutas `/expediente` y `/expediente/diario` (canon b.8), con cuatro pestañas: Resumen, Llavero
(P16, que además tiene ruta propia `/llavero`, §4.7; K67), Insignias (el estuche, P18, también en
`/insignias`) y Diario.

```
┌─ Expediente ──────────────────────────────────────────────────────────────────────────┐
│  [ Resumen ]  [ Llavero ]  [ Insignias ]  [ Diario ]                                   │
│                                                                                        │
│  Gato                                        Ganzúa fina                               │
│  «Con el favor del Escribano»                Oficio 3150   ▰▰▰▰▱▱▱▱▱▱  850 para el rango │
│                                                                                        │
│  21 llaves pulidas de 58 abiertas   5 de 15 pestillos   23 golpes del día   31 noches  │
│  (de 148 en todo el juego)          4 paradas abiertas                      trabajadas │
│                                                                                        │
│  Acierto al primer intento (últimos 30 días)                                           │
│    1 Casilleros     ▰▰▰▰▰▰▰▰▱▱  82 %                                                   │
│    2 Mercado        ▰▰▰▰▰▰▰▱▱▱  74 %                                                   │
│    5 El Puerto      ▰▰▰▰▰▰▱▱▱▱  63 %   Te está costando: [ Repasar El Puerto ]          │
│                                                                                        │
│  Pistas: estetoscopio 18 %, rayos X 6 %, chuleta 2 %                                   │
│  Lo que recuerdas tras una semana: 81 % (sube desde el 72 % de hace un mes)            │
│  ¿Sabes lo que sabes?  Con «Lo sé» aciertas el 91 %. Con «Lo dudo», el 58 %.            │
│  Ideas a revisar: 2   «Un String se copia al asignarlo»  [ Ver el reto de contraste ]  │
│  Ajuste de las cerraduras: normales                                                    │
│  Tiempo de juego: 14 h 20 min                                                          │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

### 7.3 El diario de golpes (historial)

```
┌─ Diario ───────────────────────────────────────────────── [ Diciembre de 2026 ▾ ] ─┐
│  Martes 15     52 min   El Puerto: 2 cajas. Repaso: 6 llaves (2 desoxidadas).        │
│                         Llaves talladas: 3. Insignia: Esta vez sí.   [ Ver el día ]  │
│  Domingo 13    18 min   Golpe del día (sello 12). Repaso: 4 llaves.                  │
│  Sábado 12     1 h 5    Cocheras del Tranvía terminadas. Pestillo 4 retirado.        │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Solo aparecen los días jugados.** No hay calendario ni mapa de calor: marcarían los huecos.
- «Ver el día» abre el detalle: cajas abiertas, ruedas con sus resultados, llaves que cambiaron,
  insignias, botín ganado y gastado, oficio.
- **Conservación:** 400 días con detalle; los más antiguos se resumen por mes (§10.2). Va dentro de
  la exportación.
- **Historial de una llave:** desde el llavero, la lista de resultados con fecha y tipo de reto
  («12 dic, acierto limpio en ¿Compila?»). Ayuda a ver el propio aprendizaje.

### 7.4 Reglas de presentación

- **Cada barra lleva su cifra en texto** y un nombre accesible: `role="progressbar"` con
  `aria-valuetext` («Oficio: 3150; faltan 850 para Oído de estetoscopio»).
- **Pocos datos, sin porcentajes:** con menos de 10 casos se muestra «3 de 7», no «43 %».
- **Cifras tabulares** (dirección creativa, §4.2). Barras en latón sobre grabado; nada de verde
  y rojo como único canal.
- **Siempre con una acción sugerida** cuando algo va flojo («Te está costando: Repasar El Puerto»).
- **Sin comparaciones con otras personas,** sin clasificaciones, sin «percentil».
- **Sin rachas** ni contadores que puedan volver a cero.
- **Movimiento:** las barras se rellenan en 320 ms al cambiar (solo cuando cambian por una acción
  del jugador); con movimiento reducido, cambian sin animación.

---

## 8. Recompensas cosméticas

### 8.1 Principios

1. **Solo piel.** Ningún cosmético cambia la dificultad, la información ni la legibilidad.
2. **Nunca tocan el código ni los colores con significado** (sintaxis, estados de la memoria,
   semánticos de éxito o error, foco). El dial cambia el esmalte de su **anillo**; la aguja, los
   números y la esfera de marfil (lo que se lee) no cambian.
3. **Contraste alto y colores para daltonismo mandan:** con esos ajustes activos, los cosméticos de
   color se sustituyen por la versión accesible y se avisa en la trastienda («Con contraste alto,
   el dial usa su esmalte de alto contraste»).
4. **Vista previa en vivo** en los dos modos de color antes de comprar o equipar.
5. **Se equipan en la trastienda** de la Relojería La Puntual (P35, ruta `/trastienda`) y se
   pueden quitar cuando se quiera.

### 8.2 Categorías

| Categoría | Qué cambia | Piezas | Cómo se ganan | Restricciones |
|---|---|---|---|---|
| Esmaltes del dial | Color del anillo esmaltado del dial (portada y cajas) | 12 | De serie; 3 por insignias, 1 por rango; 7 en el mercado | Decorativos: nunca bajo texto |
| Placas de nombre | La placa de latón con tu alias y rango (portada, expediente) | 10 | De serie; 3 por rangos; 6 en el mercado | Texto siempre `sobre-placa` (7,51:1 o más) |
| Marcos de retrato | Marco de la silueta del jugador | 8 | 3 por rangos; 5 en el mercado | |
| Pañuelos | Pañuelo de la silueta | 13 | 4 lisos para elegir al empezar; 1 por rango; 8 estampados en el mercado | |
| Sonidos del dial | El tic del trinquete al elegir | 5 | De serie; 4 en el mercado | Misma duración y volumen máximo; con «Modo calma», el de serie |
| Accesorios de Ferro | Gorrito, auriculares, monóculo, llave, bufanda, farolillo… | 8 | 4 por rangos; 4 en el mercado | No tapan lo que Ferro señala |
| Terciopelos del estuche | Fondo del estuche de insignias | 4 | De serie (verde); 3 en el mercado | |
| Esmaltes de la interfaz | Esmalte de fondo de toda la interfaz (tokens `esmalte`, `esmalte-alto`, `pizarra`) | 2 | Mercado | Contraste verificado (§8.3) |
| Obras de Herrumbre | Mejoras visibles en la vista Ciudad | 17 | Mercado (§8.4) | |
| Títulos | Línea bajo el alias | ≈ 110 | Insignias (§6) y rangos | Se elige uno o ninguno |
| Trofeos de la trastienda | Objetos en la estantería de la trastienda | 17 | Uno por distrito y el del Banco | Puramente decorativos |
| Portadas del Cuaderno | Tapa y guardas del Cuaderno | 7 | De serie; 6 por insignias de aprendizaje | El interior no cambia |
| Anillas del llavero | El aro que une las llaves | 6 | De serie; 5 por insignias de maestría | Las llaves no cambian |
| Sellos | Álbum del golpe del día | 40 (+ segunda tirada) | Golpe del día | |

### 8.3 Esmaltes de la interfaz (contraste verificado)

Se mantienen todos los colores de primer plano de la dirección creativa (§4.1) y solo cambian las
tres superficies. Razones de contraste calculadas con la fórmula de las WCAG 2.x **[verificado con
script de Python]**; columnas: sobre `esmalte` / `esmalte-alto` / `pizarra`.

**Noche, «Azul telégrafo»:** `esmalte` `#172C3D`, `esmalte-alto` `#203A50`, `pizarra` `#0F2130`.

| Token | Hex | Razones | Mínimo | Umbral |
|---|---|---|---|---|
| marfil | `#F1E8CF` | 11,74 / 9,64 / 13,42 | 9,64 | 4,5 |
| marfil-tenue | `#BCC2AC` | 7,82 / 6,42 / 8,94 | 6,42 | 4,5 |
| laton | `#E2BC5E` | 7,92 / 6,50 / 9,05 | 6,50 | 4,5 |
| granate-claro | `#EC979E` | 6,48 / 5,32 / 7,41 | 5,32 | 4,5 |
| éxito | `#86E0A8` | 9,04 / 7,43 / 10,34 | 7,43 | 4,5 |
| error | `#FF9A8F` | 7,02 / 5,76 / 8,02 | 5,76 | 4,5 |
| aviso | `#F6A957` | 7,33 / 6,02 / 8,38 | 6,02 | 4,5 |
| información | `#8CC8FF` | 8,07 / 6,63 / 9,23 | 6,63 | 4,5 |
| borde | `#8C9C72` | 4,86 / 3,99 / 5,56 | 3,99 | 3 |
| mem-movido | `#7E918A` | 4,31 / 3,54 / 4,92 | 3,54 | 3 |
| mem-mutable | `#F4975A` | 6,43 / 5,29 / 7,36 | 5,29 | 4,5 |
| Botón principal (`esmalte` sobre `laton`) | | 7,92 | | 4,5 |

Nota: el azul de «información» y el fondo azul tienen tono parecido; por eso, como en todo el
juego, la información lleva icono y palabra.

**Día, «Gris acero»:** `esmalte` `#DCE2E4`, `esmalte-alto` `#F0F3F4`, `pizarra` `#F7F9FA`.

| Token | Hex | Razones | Mínimo | Umbral |
|---|---|---|---|---|
| tinta | `#13281F` | 11,87 / 13,94 / 14,72 | 11,87 | 4,5 |
| tinta-tenue | `#3D584D` | 5,94 / 6,97 / 7,36 | 5,94 | 4,5 |
| laton (bronce) | `#7A5A10` | 4,86 / 5,71 / 6,03 | 4,86 | 4,5 (justo: solo 16 px o más, como en el esmalte de serie) |
| granate | `#8B2A36` | 6,46 / 7,59 / 8,01 | 6,46 | 4,5 |
| éxito | `#1B6E41` | 4,78 / 5,62 / 5,93 | 4,78 | 4,5 |
| error | `#A8231B` | 5,49 / 6,45 / 6,81 | 5,49 | 4,5 |
| aviso | `#8A4B00` | 5,20 / 6,10 / 6,44 | 5,20 | 4,5 |
| información | `#1D5A94` | 5,45 / 6,40 / 6,76 | 5,45 | 4,5 |
| borde | `#5F7368` | 3,88 / 4,55 / 4,80 | 3,88 | 3 |
| mem-movido | `#6F8078` | 3,19 / 3,74 / 3,95 | 3,19 | 3 |
| mem-mutable | `#A4470F` | 4,60 / 5,40 / 5,70 | 4,60 | 4,5 |
| Botón principal (`#FFFBF0` sobre `laton`) | | 6,16 | | 4,5 |

**Descartado:** un esmalte nocturno «Cardenillo» (`#163A3A`) no pasaba: `granate-claro` 4,45,
`mem-mutable` 4,41 y `mem-movido` 2,95 sobre sus superficies **[verificado]**. Los fondos de
ilustración (renders) de cada esmalte se aclaran u oscurecen en Blender con el mismo montaje de luz.

### 8.4 Obras de Herrumbre

Cada obra cambia algo visible en la vista Ciudad (y a veces en el fondo del plan del Jefe). Precio fijo;
aparecen al llegar a su parada.

| Parada | Obra | Qué se ve | Precio |
|---|---|---|---|
| 0 | Marquesina nueva en la Estación del Norte | Cristales limpios y luz cálida en el andén | 200 |
| 1 | Buzones nuevos en el Barrio de los Casilleros | Hilera de buzones esmaltados | 250 |
| 2 | Toldos del Mercado | Toldos a rayas | 300 |
| 3 | Rótulos de la Calle de los Oficios | Rótulos fileteados en los talleres | 300 |
| 4 | Tranvía repintado | Un tranvía verde y marfil recorre la Línea 1 | 400 |
| 5 | Faro del muelle | El faro gira de noche | 450 |
| 6 | Lámparas de lectura del Archivo | Ventanas encendidas con luz verde | 400 |
| 7 | Reloj de la Jefatura | Esfera iluminada | 400 |
| 8 | Letrero del Casino Oriente | Letrero de tubos (sin parpadeo) | 450 |
| 9 | Escalinata del Ayuntamiento | Escalinata limpia con macetas | 450 |
| 10 | Marquesina del Gran Hotel | Marquesina con bombillas | 500 |
| 11 | Tubos neumáticos de Correos | Tubos de latón visibles en la fachada | 450 |
| 12 | Estandartes de los Gremios | Estandartes en los balcones | 450 |
| 13 | Esfera de la Torre del Reloj | Esfera restaurada | 600 |
| 14 | La Maqueta restaurada | La maqueta del Banco tras el ventanal | 400 |
| 15 | Chimenea de la Conservera | Humo blanco de noche, persianas de día | 450 |
| ★ | Vidriera del vestíbulo del Banco Central | Vidriera con el dial de Ferrán | 1000 |
| | **Total** | | **7450** |

**Total del catálogo a la venta** (tabla F de §3.11): 640 (pañuelos) + 2900 + 2550 + 2000 + 1850 +
1100 + 1200 + 2400 + 7450 = **22 090 monedas**.

### 8.5 La trastienda

```
┌─ La trastienda de La Puntual ─────────────────────────────────────── Monedas 540 ─┐
│  [ Mi aspecto ]  [ El dial ]  [ El estuche ]  [ El Cuaderno ]  [ Trofeos ]          │
│                                                                                    │
│   ╭ retrato ╮   Pañuelo   ( ) Latón       (•) Estampado de tranvías  ( ) Fileteado  │
│   │  ▒▒▒▒▒  │   Marco     ( ) Ninguno     (•) Latón cepillado                       │
│   │ ▒▒  ▒▒  │   Título    [ Con el favor del Escribano ▾ ]                          │
│   ╰─────────╯   Placa     [ Aprendiz de Ferrán y Cía. ▾ ]                           │
│                                                                                    │
│   La mesa de trabajo (práctica libre)   [ Practicar una llave ]                     │
│   Láminas del Cuaderno                  [ Ver las láminas ]                         │
│   La ronda del sereno (si está activada) [ Empezar una ronda ]                      │
└────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 9. Catálogo de ajustes

**Dónde se guarda cada ajuste:**

- **LS:** `localStorage`, clave `rc.ajustes.v1`, por partida, con un bloque `equipo` para P02 y P03
  y un campo `activa` (K94). Son ajustes de presentación y se
  leen **antes** de cargar el WASM para que no haya destello (`static/tema-inicial.js`,
  `arquitectura-decision.md`, §4.7). En escritorio, el `localStorage` de WebView2 es persistente.
- **P:** dentro de la partida (`Partida.juego` o `Partida.perfil`, en Rust). Son los que cambian
  reglas, selección de retos, botín, dominio o insignias, así que los decide el núcleo y viajan con la
  exportación.
- **Acción:** botones que hacen algo (no guardan un valor).

**Secciones de la pantalla (K65; canon d.14):** Aspecto, Lectura, Movimiento, Sonido, Juego, Tu
perfil, Accesibilidad, Tus datos, Taller (solo escritorio) e Información, en ese orden. Aquí
conservan su numeración (§9.1 a §9.9); la sección Taller está en §9.11 para no renumerar los
atajos (§9.10). Donde esta lista y el canon d.14 difieren en un nombre, un valor o un valor por
defecto, manda el canon.

Ajustes de la dirección creativa (§4.3.6) que se conservan con su nombre: Modo de color, Tamaño
del texto, Fuente, Animaciones, volúmenes, Subtítulos de sonido, Contraste alto, Colores para
daltonismo, Modo calma, Mostrar términos en inglés, Abrir el mensaje original de `rustc`.

### 9.1 Aspecto

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `aspecto.modo_color` | Modo de color | Como el sistema, Según la hora, Noche, Día | Como el sistema | LS | Vista previa en vivo en la propia placa (dirección creativa §4.3.6) |
| `aspecto.dia_desde` | El día empieza a las | 5:00 a 12:00 | 8:00 | LS | Solo con «Según la hora» |
| `aspecto.noche_desde` | La noche empieza a las | 16:00 a 23:00 | 20:00 | LS | Solo con «Según la hora» |
| `aspecto.esmalte` | Esmalte de la interfaz | De serie, Azul telégrafo (noche), Gris acero (día) | De serie | LS | Solo los poseídos; se valida al cargar la partida. Atributo `data-esmalte`; el modo de color usa `data-tema="noche\|dia"` (K51) |
| `aspecto.fondos` | Fondos ilustrados | Completos, Sencillos | Completos | LS | «Sencillos» quita los renders: menos distracción y menos carga |
| `aspecto.texturas` | Texturas | Sí, No | Sí | LS | Se desactivan solas con contraste alto |

Contraste alto y Colores para daltonismo se muestran en Aspecto (canon d.14) y también en
Accesibilidad: son el mismo control, no una copia, con las claves `acceso.contraste` y
`acceso.daltonismo` (§9.7).

### 9.2 Lectura

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `lectura.tamano` | Tamaño del texto | **90, 100, 110, 125, 150, 175 y 200 %** (7 pasos, K53) | 100 % | LS | Hasta 200 % por el criterio 1.4.4 de las WCAG (desviación DS9); `--escala-texto` de 0,9 a 2,0 |
| `lectura.tamano_codigo` | Tamaño del código | Como el texto, un paso más, un paso menos | Como el texto | LS | |
| `lectura.fuente` | Fuente | Archivo, Atkinson Hyperlegible Next | Archivo | LS | |
| `lectura.interlineado` | Espaciado del texto | Normal, Amplio | Normal | LS | Amplio cumple el criterio 1.4.12 (interlineado 1,5 o más, espacio entre párrafos 2×) |
| `lectura.facil` | Lectura fácil | Sí, No | No | LS | Modo inspirado en UNE 153101:2018 EX (canon d.16; añadido por K65) |
| `lectura.medida` | Ancho de los párrafos | Estrecho (64 caracteres), Amplio (80) | Estrecho | LS | |
| `lectura.lineas_largas` | Líneas largas de código | Ajustar en pantallas estrechas, Ajustar siempre, No ajustar nunca | Ajustar en pantallas estrechas | LS | Añadido por K65 |
| `lectura.terminos_ingles` | Mostrar términos en inglés | Sí, No | Sí | LS | Quita o pone «(*ownership*)» |
| `lectura.velocidad_texto` | Cómo aparece el texto | Entero, Letra a letra rápido, Letra a letra pausado | Entero | LS | Nunca obligatoria: un clic muestra todo |
| `lectura.avance_dialogos` | Avance de los diálogos | Manual, Automático (según la longitud) | Manual | LS | |
| `lectura.duracion_avisos` | Duración de los avisos | Normal, Larga, Hasta que los cierre | Normal | LS | Añadido por K65 |
| `lectura.subrayar_enlaces` | Subrayar los enlaces | Sí, No | Sí | LS | |

### 9.3 Movimiento

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `movimiento.animaciones` | Animaciones | Como el sistema, Completas, Reducidas, Mínimas | Como el sistema | LS | Atributo `data-movimiento`: `completo`, `reducido` o `ninguno` |
| `movimiento.apertura` | La apertura | Completa en las cajas del distrito, Siempre corta, Solo el resultado | Completa en las cajas del distrito | LS | Siempre se puede saltar con clic, Espacio o Escape |
| `movimiento.paralaje` | Profundidad en los fondos | Sí, No | Sí (No con Reducidas) | LS | |
| `movimiento.velocidad_laminas` | Velocidad de las láminas | 0,5× a 2× | 1× | LS | |
| `movimiento.laminas_solas` | Láminas | Paso a paso, Avanzan solas | Paso a paso | LS | |
| `movimiento.ferro` | Ferro camina | Sí, No | Sí | LS | Con «No», un marco de latón señala |
| `movimiento.pilotos` | Pilotos que laten | Sí, No | Sí (No con Reducidas) | LS | Sin latido: piloto fijo y texto |

### 9.4 Sonido

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `sonido.general` | Volumen general | 0 a 100 | 80 | LS | |
| `sonido.musica` | Música | 0 a 100 | 60 | LS | |
| `sonido.efectos` | Efectos | 0 a 100 | 80 | LS | |
| `sonido.ambiente` | Ambiente | 0 a 100 | 50 | LS | |
| `sonido.interfaz` | Interfaz | 0 a 100 | 60 | LS | Bus de interfaz de la dirección creativa (§8.5) |
| `sonido.voces` | Voces y murmullos | 0 a 100 | 70 | LS | **No se muestra** salvo que U16 elija voces (canon d.14; recomendación de U16: sin voces) |
| `sonido.musica_capas` | Música que crece con las ruedas | Sí, No | Sí | LS | Con «No», una sola pista por lugar |
| `sonido.bajar_al_leer` | Bajar la música al leer | Sí, No | Sí | LS | −8 dB |
| `sonido.subtitulos` | Subtítulos de sonido | Sí, No | Sí | LS | Dirección creativa §8.6 |
| `sonido.subtitulos_tamano` | Tamaño de los subtítulos | Normal, Grande | Normal | LS | |
| `sonido.mono` | Audio en mono | Sí, No | No | LS | |
| `sonido.calma` | Modo calma | Sí, No | No | LS | Sin alarmas sonoras ni música de tensión |
| `sonido.alarma_distrito` | Alarma de la caja del distrito | Timbre, Campanilla suave, Solo visual | Timbre | LS | |
| `sonido.sin_foco` | Silenciar al cambiar de ventana | Sí, No | Sí | LS | |

### 9.5 Juego

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `juego.dificultad` | Dificultad | Aprendiz, Oficial, Maestro | Oficial | P | §4.5; se cambia sin perder nada |
| `juego.ajuste_automatico` | Ajustar las cerraduras a mi ritmo | Sí, No | Sí | P | §4.6 |
| `juego.ofrecer_pista` | Ofrecer pista | Nunca, Tras 2 fallos o 3 minutos, Tras 1 fallo o 90 segundos | Según la dificultad | P | Ofrecer no es abrir |
| `juego.porques` | Preguntas del porqué | Automáticas, Siempre, Solo en conceptos nuevos | Automáticas | P | §3.8 |
| `juego.seguridad` | Preguntar mi seguridad | Sí, No | Sí | P | Oculto: en los retos de elegir N1 y N2 la pregunta del porqué sale siempre; en los demás equivale a «Creo que sí» (K86, §3.6) |
| `juego.lamina_en_reto` | Ver el mecanismo mientras pienso | Según la dificultad, Siempre, Nunca | Según la dificultad | P | |
| `juego.intercalado` | Mezclar ruedas de paradas anteriores | Sí, No | Sí | P | 30 % desde la parada 6 |
| `juego.limite_repaso` | Llaves por repaso | 4 a 15 | 8 | P | |
| `juego.repaso_nuevas` | Incluir 2 ruedas nuevas en el repaso | Sí, No | Sí | P | |
| `juego.inicio_dia` | El día de juego empieza a las | 0:00 a 6:00 | 4:00 | P | §4.8 |
| `juego.contrarreloj` | Mostrar el contrarreloj | Sí, No | **No** | P | §5.5 |
| `juego.contrarreloj_tiempo` | Tiempo del contrarreloj | ×1, ×1,5, ×2, ×3 | ×1,5 | P | |
| `juego.codigo_error` | Mostrar el código de error (E0382) | Sí, No | Sí | LS | |
| `juego.mensaje_rustc` | Mensaje original de `rustc` | Plegado, Desplegado, Al lado de la traducción | Plegado | LS | **Las 10 primeras fichas del juego salen desplegadas y anotadas** (K61) |
| `juego.como_esta_hecho` | Ver cómo está hecho | Sí, No | No | LS | Muestra la función del núcleo que evaluó la respuesta (`arquitectura-decision.md`, §4.12) |
| `juego.consejos_ferro` | Consejos de Ferro | Sí, No | Sí | LS | Añadido por K65 |
| `juego.aviso_repaso` | Avisar en la portada de las llaves que piden repaso | Sí, No | Sí | LS | Solo dentro del juego (canon d.14) |
| `juego.confirmar_salida` | Confirmar al salir de una caja | Sí, No | No | LS | Salir no pierde nada (§2.2) |
| `juego.confirmar_compras` | Confirmar las compras | Sí, No | Sí | LS | |
| `juego.pausa` | Sugerir una pausa | A los 45, 60 o 90 minutos; Nunca | A los 60 minutos | LS | Una vez por sesión |
| `juego.recordatorio` | Recordatorio de repaso (escritorio) | Desactivado, A una hora | Desactivado | LS | Uno al día como mucho **[sin verificar el plugin; decisión U17]** |

### 9.6 Tu perfil

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `perfil.alias` | Alias | 1 a 20 caracteres (K13) | «Gato» | P | Con tildes y eñes (es texto, no código) |
| `perfil.trato` | Cómo te nombra el juego | Neutra, Femenino, Masculino | Neutra | P | Afecta a rangos y a pocas frases |
| `perfil.silueta` | Silueta | 1, 2, 3 | 1 | P | Sin género marcado |
| `perfil.panuelo` | Pañuelo | Los poseídos (al empezar, 4 lisos: Latón, Granate, Azul telégrafo y Cardenillo) | **Latón** (K12) | P | |
| `perfil.titulo` | Título | Los conseguidos, o ninguno | Ninguno | P | |

### 9.7 Accesibilidad

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `acceso.contraste` | Contraste alto | Como el sistema, Sí, No | Como el sistema | LS | Sigue `prefers-contrast: more`; con `forced-colors: active` (contraste de Windows) se respetan los colores del sistema |
| `acceso.daltonismo` | Colores para daltonismo | No, Rojo y verde, Azul y amarillo | No | LS | «Rojo y verde»: pares azul y naranja de la dirección creativa (§4.1.8). «Azul y amarillo»: paleta **[pendiente de diseñar y verificar]** |
| `acceso.foco` | Foco más visible | Sí, No | No | LS | Anillo de 4 px con halo |
| `acceso.zonas` | Tamaño de las zonas que se pulsan | Normal (44 px), Grande (56 px) | Normal | LS | |
| `acceso.atajos` | Atajos de una tecla | Activados, Desactivados | Activados | LS | Criterio 2.1.4 de las WCAG: se pueden apagar o reasignar **[verificado]** |
| `acceso.reasignar` | Cambiar los atajos | Tabla de §9.10 | Los de serie | LS | Admite combinaciones con Ctrl o Alt |
| `acceso.narrar_laminas` | Anunciar la narración de las láminas | Sí, No | Sí | LS | Región `aria-live="polite"` |
| `acceso.laminas_tabla` | Ver las láminas como tabla | Sí, No | No | LS | |
| `acceso.zoom` | Zoom de la ventana con Ctrl (escritorio) | Sí, No | Sí | LS | Añadido por K65 |
| `acceso.consejos_lector` | Consejos para lector de pantalla | Sí, No | No | LS | Añadido por K65 |
| `acceso.teclas_rust` | Barra de teclas de Rust (`{ }`, `&`, `::`, `->`, `=>`) | Automática, Siempre, Nunca | Automática (en pantallas táctiles) | LS | |
| `acceso.fichas` | Huecos con fichas en vez de escribir | Automático, Siempre, Nunca | Automático (en pantallas táctiles) | LS | En N2 se añaden fichas trampa para no rebajar el reto |

### 9.8 Tus datos

| Clave | Nombre en pantalla | Qué hace | Dónde | Notas |
|---|---|---|---|---|
| `datos.exportar` | Exportar progreso | Guarda un archivo `revientacajas-<alias>-<fecha>.json` | Acción | Alias saneado para el nombre del archivo |
| `datos.importar` | Importar progreso | Valida el archivo y muestra un resumen antes de aplicar: alias, paradas, insignias, fecha | Acción | «Sustituir esta partida» o «Crear una partida nueva con él»; nunca mezcla |
| `datos.copias` | Copias automáticas | Escritorio: lista de las 3 copias rotativas con fecha y «Restaurar esta copia». Web: «Recuperar la última copia buena» | Acción | `arquitectura-decision.md`, §4.5 |
| `datos.partidas` | Partidas | Crear (hasta **6**, K70), cambiar, renombrar, borrar | Acción | Cada partida con sus ajustes de presentación. En la interfaz se dice «partidas», no «perfiles» |
| `datos.persistente` | Pedir al navegador que guarde la partida | `navigator.storage.persist()` | Acción (web) | Con aviso en modo privado |
| `datos.borrar` | Borrar mi progreso | Confirmación con lo que se pierde (dirección creativa §9.4) y enlace «Exportar una copia antes» | Acción | Pasa a «Partidas borradas» 30 días; después se elimina |
| `datos.recuperar` | Partidas borradas | Recuperar una partida borrada en los últimos 30 días | Acción | |
| `datos.diario_sesion` | Exportar diario de sesión | Guarda el registro local de la sesión para analizar tus sesiones de juego (K111; plan 7.6.8) [usuario FP9] | Acción | No sale del equipo salvo que la persona lo entregue |
| `datos.compartir_uso` | Compartir datos de uso | Sí, No; **No** por defecto | LS (bloque de la partida en `rc.ajustes.v1`; nunca en la exportación) | [usuario U04] Por partida, desde los 16 años y solo si la compilación trae la opción; encenderlo abre la misma pregunta del plano, con la casilla «Tengo 16 años o más» sin marcar (K110). Sustituye a la fila antigua de esta sección. Diseño en plan 6.11.6 y 4.11.8 |
| `datos.enviados` | Lo que se ha enviado | P38 (`/ajustes/datos/enviados`): ver, descargar y borrar lo enviado | Acción | [usuario U04] |

### 9.9 Información

| Clave | Nombre en pantalla | Qué muestra |
|---|---|---|
| `info.version` | Versión | Juego, contenido, núcleo, `rustc` de referencia (1.100.0) y, en escritorio, el `rustc` detectado |
| `info.creditos` | Créditos | Personas, fuentes, sonidos, bibliotecas; al final, el logo ASCII del juego de terminal |
| `info.licencias` | Licencias | OFL de las fuentes, licencias de audio (CC0 de Kenney, Sonniss) y de bibliotecas, generadas en la compilación |
| `info.privacidad` | Privacidad | P37 (`/privacidad`): «Sin cuentas. Tu partida se guarda solo en este equipo. Los datos de uso solo se comparten si tú lo eliges (ahora: No).», con el enlace «Leer la política de privacidad» (K110) [usuario U04] |
| `info.actualizaciones` | Buscar actualizaciones | Escritorio (`tauri-plugin-updater`) |
| `info.problema` | Informar de un problema | Enlace a las incidencias del repositorio |
| `info.codigo` | Cómo está hecho | Enlace al código del juego |

**Recuento:** la versión anterior tenía 85 entradas (71 ajustes con valor y 14 acciones o pantallas
de información), sin contar los atajos **[verificado con un script sobre aquellas tablas]**. Con lo
que añaden K65 y U04 el número cambia; se recuenta al aplicar el canon en el código **[sin
verificar]**.

### 9.11 Taller (solo escritorio)

Sección nueva del canon (K65), entre Tus datos e Información en la pantalla.

| Clave | Nombre en pantalla | Valores | Por defecto | Dónde | Notas |
|---|---|---|---|---|---|
| `taller.estado` | Estado del taller | Rust encontrado o no; destino `wasm32-wasip1` instalado o no | No aplica | Acción | Lleva a «Preparar el taller» (P25) |
| `taller.preparar` | Preparar el taller | Acción | No aplica | Acción | `/taller/preparar` |
| `taller.comprobar` | Comprobar mientras escribo | Sí, No | Sí | LS | |
| `taller.autocompletado` | Autocompletado en el editor | Sí, No | No | LS | Añadido por K65 |
| `taller.abrir_editor` | Abrir en mi editor | Acción | No aplica | Acción | |

### 9.10 Atajos de teclado

| Acción | Tecla de serie | Dónde funciona | Reasignable |
|---|---|---|---|
| Elegir una opción | `1` a `6` | Con el foco en la caja | Sí |
| Probar combinación | `Intro` | Caja | No (no es una tecla de carácter) |
| No lo sé todavía | `N` | Caja | Sí |
| Pedir pista al Tuerto | `P` | Caja | Sí |
| Cambiar la seguridad | `S` | Caja | Sí |
| Ver la lámina paso a paso | `L` | Cerradura y resultado | Sí |
| Ver el mensaje original de `rustc` | `O` | Ficha del Escribano | Sí |
| Silenciar o devolver el sonido | `M` | Todo | Sí |
| Manivela: paso atrás y adelante | `←` y `→` | Lámina | No |
| Saltar la apertura | `Espacio` o `Escape` | Apertura | No |

Los atajos de un solo carácter solo funcionan con el foco dentro de la caja o la ficha y se pueden
desactivar o reasignar (criterio 2.1.4 de las WCAG **[verificado]**). Antes la lámina iba en `A` y
el mensaje original en `M`; el canon los pasa a `L` y `O` y deja `M` para el sonido (K57). La tabla
completa de atajos es la del canon, d.15.

**Ejemplo de `rc.ajustes.v1`** (por partida, con el bloque `equipo` y el campo `activa`, K94; esmalte
en `aspecto.esmalte`, K51; datos de uso en el bloque de la partida, nunca en la exportación,
[usuario U04]):

```json
{
  "version": 1,
  "activa": "p-3f9a1c2e",
  "equipo": { "aspecto": { "modo_color": "sistema" }, "lectura": { "tamano": 1.0 }, "movimiento": { "animaciones": "sistema" }, "acceso": { "contraste": "sistema" } },
  "partidas": {
    "p-3f9a1c2e": {
      "aspecto": { "modo_color": "sistema", "dia_desde": "08:00", "noche_desde": "20:00", "esmalte": "serie", "fondos": "completos", "texturas": true },
      "lectura": { "tamano": 1.1, "tamano_codigo": "como_el_texto", "fuente": "archivo", "interlineado": "normal", "facil": false, "medida": 64, "lineas_largas": "estrechas", "terminos_ingles": true, "velocidad_texto": "entero", "avance_dialogos": "manual", "duracion_avisos": "normal", "subrayar_enlaces": true },
      "movimiento": { "animaciones": "sistema", "apertura": "completa_en_distrito", "paralaje": true, "velocidad_laminas": 1.0, "laminas_solas": false, "ferro": true, "pilotos": true },
      "sonido": { "general": 80, "musica": 60, "efectos": 80, "ambiente": 50, "interfaz": 60, "musica_capas": true, "bajar_al_leer": true, "subtitulos": true, "subtitulos_tamano": "normal", "mono": false, "calma": false, "alarma_distrito": "timbre", "sin_foco": true },
      "juego": { "codigo_error": true, "mensaje_rustc": "plegado", "como_esta_hecho": false, "consejos_ferro": true, "aviso_repaso": true, "confirmar_salida": false, "confirmar_compras": true, "pausa": 60, "recordatorio": null },
      "acceso": { "contraste": "sistema", "daltonismo": "no", "foco": false, "zonas": 44, "atajos": true, "reasignar": {}, "zoom": true, "narrar_laminas": true, "laminas_tabla": false, "teclas_rust": "auto", "fichas": "auto", "consejos_lector": false },
      "datos": { "compartir_uso": "no", "pregunta": "pendiente" }
    }
  }
}
```

`tema-inicial.js` lee el campo `activa` y, de esa partida (o del bloque `equipo` si no hay
ninguna), `aspecto`, `lectura.tamano`, `movimiento.animaciones` y `acceso.contraste`; si la clave no existe o está dañada, usa los valores por
defecto y no falla.

---

## 10. Modelo de datos del guardado y eventos

### 10.1 Principios

1. **La partida es de Rust** (`nucleo::Partida`): la interfaz nunca la edita; la recibe ya calculada
   como `VistaPartida` y la cambia solo con `despachar(Accion)` (`arquitectura-decision.md`, §4.2).
2. **Un único formato** para web y escritorio: lo que se exporta en uno se importa en el otro.
3. **Versionada:** campo `version`; cada cambio de formato sube la versión y añade una migración
   pura `Value -> Value` con prueba. Nunca se borra una migración.
4. **El núcleo no tiene reloj:** cada `despachar` recibe la hora local en minutos (`ahora`) desde
   TypeScript. Así todo es reproducible y probable con `cargo test` (extensión de la frontera,
   desviación DS12).
5. **Acotada:** ≤ 300 KB tras un año de juego diario **[estimación]** (§10.8).
6. **Identificadores de contenido estables.** Si un reto, concepto o logro cambia de nombre, se
   declara en `contenido/renombres.toml` y se traduce al cargar. Lo que ya no existe se guarda en
   `huerfanos` sin usarse durante una versión mayor, por si vuelve.
7. **Sin datos personales** salvo el alias que escribe el jugador. Los datos de uso [usuario U04]
   no viven en la partida: su ajuste y su consentimiento están en `rc.ajustes.v1`, en el bloque de
   la partida, y nunca entran en la exportación (plan 6.11.6; K110).

### 10.2 Esquema en Rust

Esquema para la implementación (no compilado aquí: `serde` no está en la caché local de Cargo y no
se ha descargado nada fuera de `docs/plan`; las partes puras están verificadas en el apéndice A).

```rust
// crates/nucleo/src/partida.rs (esquema)
pub const VERSION_PARTIDA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partida {
    pub version: u32,
    pub id: String,                                   // "p-3f9a1c2e", sale de la semilla
    pub creada: Momento,
    pub guardada: Momento,
    pub perfil: Perfil,
    pub juego: AjustesDeJuego,                        // §9.5, columna «P»
    pub reloj: Reloj,
    pub historia: Historia,
    pub cajas: BTreeMap<CajaId, EstadoCaja>,          // en curso y abiertas
    pub retos: BTreeMap<RetoId, HistorialReto>,       // para elegir variantes (14 días)
    pub conceptos: BTreeMap<ConceptoId, EstadoConcepto>, // el Leitner del apéndice A
    pub malentendidos: BTreeMap<MalentendidoId, Malentendido>,
    pub economia: Economia,
    pub oficio: Oficio,
    pub logros: BTreeMap<LogroId, LogroObtenido>,
    pub contadores: Contadores,
    pub coleccion: Coleccion,
    pub golpes_del_dia: BTreeMap<u32, ResumenGolpe>,  // clave: día de juego (máx. 60; el resto, solo el total)
    pub diario: Vec<EntradaDiario>,                   // máx. 400 días con detalle
    pub resumen_mensual: Vec<ResumenMes>,
    pub taller: Taller,
    pub huerfanos: BTreeMap<String, serde_json::Value>,
    pub rng: u64,                                     // estado del generador determinista
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Momento { pub fecha_local: String, pub dia: u32 }   // "2026-12-16T22:41", día de juego

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Perfil {
    pub alias: String,
    pub trato: Trato,                                 // Neutro | Femenino | Masculino
    pub silueta: u8,
    pub panuelo: CosmeticoId,
    pub titulo: Option<TituloId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AjustesDeJuego {
    pub dificultad: Dificultad,                       // Aprendiz | Oficial | Maestro
    pub ajuste_automatico: bool,
    pub ofrecer_pista: OfrecerPista,                  // Nunca | Normal | Pronto
    pub porques: Porques,                             // Automaticas | Siempre | SoloNuevos
    pub seguridad: bool,
    pub lamina_en_reto: LaminaEnReto,                 // SegunDificultad | Siempre | Nunca
    pub intercalado: bool,
    pub limite_repaso: u8,                            // 4..=15
    pub repaso_nuevas: bool,
    pub inicio_dia: u8,                               // 0..=6
    pub contrarreloj: bool,
    pub contrarreloj_tiempo: u16,                     // 100, 150, 200, 300 (%)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reloj { pub fecha_inicio: String, pub dia_actual: u32, pub ultimo_dia_visto: u32 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Historia {
    pub paradas: BTreeMap<u8, EstadoParada>,          // 0..=15
    pub planes_vistos: BTreeSet<u8>,                  // planes del Jefe leídos (antes `briefings_vistos`, K14)
    pub escenas_vistas: BTreeSet<String>,
    pub pistas_giro: BTreeSet<u8>,                    // 1..=6
    pub camara_abierta: bool,
    pub final_superado: Option<ModoFinal>,            // Montaje | Escritura
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoParada {
    pub estado: Acceso,                               // Bloqueada | Abierta | Convalidada | Terminada
    pub cajas_abiertas: BTreeSet<CajaId>,
    pub caja_distrito: Option<ResultadoCaja>,
    pub pestillo: bool,
    pub alarmas_total: u32,                           // para «Noche sin alarmas»
    pub prueba_acceso: Option<IntentoAcceso>,         // día y aciertos del último intento
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoCaja {
    pub ruedas: Vec<EstadoRueda>,
    pub cola: Vec<u8>,                                // orden de las ruedas pendientes
    pub pilotos: u8,                                  // 0..=3
    pub alarma_general: bool,
    pub marcha_baja: bool,
    pub bolsa: u32,
    pub silenciador_puesto: bool,                     // «Poner el silenciador» (K55)
    pub abierta: bool,
    pub veces_abierta: u32,
    pub mejor: Option<ResultadoCaja>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoRueda {
    pub ranura: String,
    pub variante: RetoId,
    pub factor: u32,                                  // % (apéndice A: `Rueda`)
    pub alineada: bool,
    pub intentos: u8,
    pub pista_max: u8,                                // 0..=3
    pub con_dudas: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistorialReto { pub veces: u32, pub ultimo_dia: u32, pub ultimos: Vec<ResultadoBreve> } // máx. 5

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Malentendido { pub veces: u8, pub retos: Vec<RetoId>, pub corregido: bool, pub ultimo_dia: u32 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Economia {
    pub monedas: u32,
    pub ganado_total: u64,
    pub gastado_total: u64,
    pub silenciadores: u8,                            // 0..=3
    pub movimientos: Vec<Movimiento>,                 // últimos 50, para el diario
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Oficio { pub puntos: u32, pub rango: u8, pub lectura_hoy: u32, pub dia_lectura: u32 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogroObtenido { pub dia: u32, pub fecha: String, pub lugar: Option<u8>, pub visto: bool }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Contadores {
    pub numeros: BTreeMap<Contador, u32>,             // enum serializado en snake_case
    pub conjuntos: BTreeMap<Conjunto, BTreeSet<String>>,
    pub ventana_lo_se: Vec<bool>,                     // últimas 40 respuestas marcadas «Lo sé»
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coleccion {
    pub poseidos: BTreeSet<CosmeticoId>,
    pub equipados: Equipados,                         // esmalte, placa, marco, sonido, terciopelo, esmalte_interfaz, ferro, portada, anilla
    pub sellos: Vec<SelloId>,                         // en el orden en que se pegaron
    pub obras: BTreeSet<ObraId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntradaDiario {
    pub dia: u32, pub fecha: String, pub minutos: u32,
    pub ruedas: u32, pub cajas: Vec<CajaId>,
    pub llaves_talladas: u32, pub llaves_pulidas: u32, pub llaves_desoxidadas: u32,
    pub repaso: bool, pub golpe_del_dia: bool,
    pub logros: Vec<LogroId>, pub botin_ganado: u32, pub botin_gastado: u32, pub oficio: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Taller {
    pub rustc_visto: Option<String>,
    pub retos_escritura: BTreeMap<RetoId, ResultadoTaller>, // compilaciones, superado, pruebas propias
    pub etapas: BTreeSet<String>,
}
```

**Invariantes que comprueba `Partida::validar()` al cargar** (si falla, se ofrece la última copia
buena, como dice el mensaje de la dirección creativa, §9.4): `version` conocida; `pilotos ≤ 3`;
`silenciadores ≤ 3`; `caja ≤ 5` en cada concepto; `proximo_repaso ≥` algún día pasado razonable;
`rango` coherente con `puntos` y `final_superado`; cada pestillo retirado tiene su caja del
distrito; ninguna rueda alineada con `factor == 0`. Las referencias a contenido desconocido no son
error: van a `huerfanos`.

### 10.3 Ejemplo de partida (JSON)

Recortado; la estructura es la del esquema **[JSON comprobado con Python]**.

```json
{
  "version": 1,
  "id": "p-3f9a1c2e",
  "creada": { "fecha_local": "2026-12-01T21:10", "dia": 0 },
  "guardada": { "fecha_local": "2026-12-16T22:41", "dia": 15 },
  "perfil": { "alias": "Gato", "trato": "neutro", "silueta": 2, "panuelo": "panuelo_laton", "titulo": "amigo_del_escribano" },
  "juego": { "dificultad": "oficial", "ajuste_automatico": true, "ofrecer_pista": "normal", "porques": "automaticas", "seguridad": true, "lamina_en_reto": "segun_dificultad", "intercalado": true, "limite_repaso": 8, "repaso_nuevas": true, "inicio_dia": 4, "contrarreloj": false, "contrarreloj_tiempo": 150 },
  "reloj": { "fecha_inicio": "2026-12-01", "dia_actual": 15, "ultimo_dia_visto": 15 },
  "historia": {
    "paradas": {
      "0": { "estado": "terminada", "cajas_abiertas": ["p0-taquilla", "p0-hucha-1", "p0-hucha-2"], "caja_distrito": { "alarmas": 0, "pistas": 1, "modo": "montaje" }, "pestillo": false, "alarmas_total": 1, "prueba_acceso": null },
      "5": { "estado": "abierta", "cajas_abiertas": ["p5-hucha"], "caja_distrito": null, "pestillo": false, "alarmas_total": 2, "prueba_acceso": null }
    },
    "planes_vistos": [0, 1, 2, 3, 4, 5],
    "escenas_vistas": ["prologo", "reme_primera_noche"],
    "pistas_giro": [1, 2],
    "camara_abierta": false,
    "final_superado": null
  },
  "cajas": {
    "p5-fuerte-1": {
      "ruedas": [
        { "ranura": "mover-string", "variante": "R05.1", "factor": 100, "alineada": true, "intentos": 1, "pista_max": 0, "con_dudas": false },
        { "ranura": "copy-enteros", "variante": "R05.2", "factor": 40, "alineada": false, "intentos": 1, "pista_max": 0, "con_dudas": false }
      ],
      "cola": [2, 3, 1, 4],
      "pilotos": 1, "alarma_general": false, "marcha_baja": false, "bolsa": 15,
      "silenciador_puesto": false, "abierta": false, "veces_abierta": 0, "mejor": null
    }
  },
  "retos": { "R05.1": { "veces": 1, "ultimo_dia": 15, "ultimos": ["limpio"] } },
  "conceptos": {
    "C05.4": { "caja": 2, "proximo_repaso": 18, "tipos_limpios": ["compila", "predecir_salida"], "dias_limpios": [12, 15], "fallos_seguidos": 0, "aciertos": 3, "ultima_subida": 15, "pulida_alguna_vez": false }
  },
  "malentendidos": { "asignar-copia-siempre": { "veces": 1, "retos": ["R05.2"], "corregido": false, "ultimo_dia": 15 } },
  "economia": { "monedas": 540, "ganado_total": 1830, "gastado_total": 1290, "silenciadores": 1, "movimientos": [] },
  "oficio": { "puntos": 3150, "rango": 7, "lectura_hoy": 14, "dia_lectura": 15 },
  "logros": { "primer_clac": { "dia": 0, "fecha": "2026-12-01", "lugar": 0, "visto": true } },
  "contadores": {
    "numeros": { "ruedas_alineadas": 96, "fichas_leidas": 23, "mensajes_originales_leidos": 7 },
    "conjuntos": { "codigos_originales": ["E0382", "E0384", "E0308"], "guiones_completos": ["mover-string"] },
    "ventana_lo_se": [true, true, false, true]
  },
  "coleccion": {
    "poseidos": ["esmalte_verde_botella", "esmalte_granate", "panuelo_laton"],
    "equipados": { "esmalte": "esmalte_granate", "placa": "placa_serie", "marco": null, "sonido": "dial_serie", "terciopelo": "terciopelo_verde", "esmalte_interfaz": "serie", "ferro": [], "portada": "portada_serie", "anilla": "anilla_hierro" },
    "sellos": ["sello_tranvia_03", "sello_farola_11"],
    "obras": ["obra_marquesina_estacion"]
  },
  "golpes_del_dia": { "14": { "ruedas": 5, "aciertos": 4, "sello": "sello_farola_11" } },
  "diario": [
    { "dia": 15, "fecha": "2026-12-16", "minutos": 52, "ruedas": 11, "cajas": ["p5-hucha"], "llaves_talladas": 3, "llaves_pulidas": 0, "llaves_desoxidadas": 2, "repaso": true, "golpe_del_dia": false, "logros": [], "botin_ganado": 104, "botin_gastado": 0, "oficio": 271 }
  ],
  "resumen_mensual": [],
  "taller": { "rustc_visto": null, "retos_escritura": {}, "etapas": [] },
  "huerfanos": {},
  "rng": 1234567890123
}
```

### 10.4 Versionado y migraciones

```rust
// crates/nucleo/src/migraciones.rs (esquema)
use serde_json::Value;

type Migracion = fn(Value) -> Result<Value, ErrorCarga>;

/// MIGRACIONES[i] lleva de la versión i + 1 a la i + 2. Nunca se borra ninguna.
const MIGRACIONES: &[Migracion] = &[
    // migrar_1_a_2,   // la primera llegará con el primer cambio de formato
];

pub fn cargar(json: &str, catalogo: &Catalogo) -> Result<Cargada, ErrorCarga> {
    let mut valor: Value = serde_json::from_str(json).map_err(ErrorCarga::NoEsJson)?;
    let version = valor.get("version").and_then(Value::as_u64).ok_or(ErrorCarga::SinVersion)? as u32;
    if version > VERSION_PARTIDA {
        // «Esta partida es de una versión más nueva del juego. Actualiza el juego para abrirla.»
        return Err(ErrorCarga::DeUnaVersionNueva { version });
    }
    let migrada = version < VERSION_PARTIDA;
    for v in version..VERSION_PARTIDA {
        valor = MIGRACIONES[(v - 1) as usize](valor)?;
        valor["version"] = Value::from(v + 1);
    }
    let mut partida: Partida = serde_json::from_value(valor).map_err(ErrorCarga::Danada)?;
    partida.aplicar_renombres(&catalogo.renombres);   // contenido/renombres.toml
    partida.validar()?;
    Ok(Cargada { partida, migrada })                   // si `migrada`, la plataforma guarda antes una copia
}
```

**Reglas:**

- Antes de escribir una partida migrada se guarda la original: `partida.v1.respaldo.json`
  (escritorio) o la clave `partida:<id>:v1` (IndexedDB).
- Cada migración tiene una prueba con partidas reales de la versión anterior guardadas en
  `crates/nucleo/pruebas/partidas/vN/*.json` y una instantánea `insta` del resultado.
- Campos nuevos con valor por defecto (`#[serde(default)]`) no necesitan migración; cambios de tipo
  o de significado, sí.
- Una partida de una versión **más nueva** nunca se sobrescribe.

**Ejemplos de cambios previsibles:**

| Versión | Cambio | Migración |
|---|---|---|
| 2 | Se añade la temporada 2 (paradas 16 a 18) | Ninguna: `paradas` es un mapa; las nuevas empiezan bloqueadas |
| 2 | `retos.ultimos` pasa de texto a estructura con tipo y día | `migrar_1_a_2`: convierte cada texto a `{ resultado, tipo: null, dia: ultimo_dia }` |
| 3 | Se cambia el Leitner (por ejemplo, a FSRS) | Convierte cada caja en una estabilidad inicial con una tabla fija y lo prueba con `proptest`: ninguna llave pulida deja de estarlo |

**Ajustes de presentación:** `rc.ajustes.v1` tiene su propio `version`; si cambia, se crea
`rc.ajustes.v2` leyendo el anterior, y el viejo se borra tras una carga correcta.

### 10.5 Acciones y eventos nuevos en la frontera

Extiende el esquema de `arquitectura-decision.md`, §4.4. `despachar` pasa a recibir `ahora`
(minutos locales desde una época fija) para calcular el día de juego.

```rust
// crates/nucleo/src/acciones.rs (extensión, esquema)
pub enum Accion {
    // … las de la arquitectura, con los nombres del canon (plan 6.5.2): EmpezarCaja, PedirPista,
    //    JugadaMinijuego, RegistrarTaller, CambiarDificultad …
    Responder { reto: RetoId, respuesta: Respuesta, seguridad: Option<Seguridad>, tiempo_ms: u32 },
    NoLoSe { reto: RetoId },
    ResponderPorque { reto: RetoId, razon: u8 },
    PonerSilenciador { caja: CajaId },               // no «montar» (K55)
    BajarMarcha { caja: CajaId, aceptar: bool },
    EmpezarRepaso { filtro: FiltroRepaso },          // Todo | Parada(u8) | Llave(ConceptoId)
    EmpezarGolpeDelDia,
    EmpezarPractica { concepto: ConceptoId },
    EmpezarContrarreloj { tiempo: u16 },
    EmpezarPruebaDeAcceso { parada: u8 },
    Comprar { cosmetico: CosmeticoId },
    Devolver { cosmetico: CosmeticoId },
    Equipar { hueco: Hueco, cosmetico: Option<CosmeticoId> },
    PagarObra { obra: ObraId },
    CambiarAjusteDeJuego(AjusteDeJuego),
    CambiarPerfil(CambioPerfil),
    RegistrarLectura(Lectura),
    RegistrarExploracion(Exploracion),
}

pub enum Lectura {
    FichaCompleta { reto: RetoId, codigo: Option<String> },
    MensajeOriginal { codigo: String },
    Lamina { guion: GuionId, pasos_vistos: u16, total: u16, pasos_atras: u16, desde_cuaderno: bool },
    Libro { seccion: String },
    Glosario { termino: String },
    Cuaderno { concepto: ConceptoId },
    Distractor { reto: RetoId, opcion: u8 },
    OtrosArreglos { reto: RetoId },
    ExplicacionLarga { codigo: String },
    Aviso { codigo: String },
    CuadernoDelJefe,
    FuncionNucleo { funcion: String },
}

pub enum Exploracion {
    VistaCiudad, Playground { reto: RetoId }, Clasico, CreditosCompletos,
    ToqueFerro, DialCero, MirarDeCerca { pista_giro: u8 }, EscenaSecreta(String),
}

pub enum Evento {
    // … las de la arquitectura …
    PilotoEncendido { pilotos: u8 },
    AlarmaGeneral { bolsa_perdida: u32 },
    RuedaEnEspera { rueda: u8, vuelve_tras: u8 },
    PreguntaPorque { reto: RetoId, razones: Vec<String> },
    TanteoDetectado,
    RefuerzoOfrecido { concepto: ConceptoId },       // el refuerzo de Reme (K07)
    BotinALaBolsa { monedas: u32 },
    BolsaCobrada { monedas: u32, prima: u32 },
    OficioSube { puntos: u32, motivo: MotivoOficio },
    LlaveCambia { concepto: ConceptoId, talla: Talla, oxido: Oxido },
    PestilloRetirado { parada: u8, dorado: bool },
    AjusteCerraduras { zona: Zona },
    PausaSugerida,
}
```

**Cuándo manda la interfaz una lectura** (son aproximaciones honestas; solo afectan a oficio y
logros, nunca a la corrección ni al avance):

| Lectura | Criterio en la interfaz |
|---|---|
| Ficha completa | La ficha estuvo abierta 6 s o más **y** su final se vio en pantalla, o el foco llegó a su último elemento, o se desplegó «Cómo arreglarlo» |
| Mensaje original | Desplegado 5 s o más y visto hasta el final |
| Lámina | Se visitaron todos los pasos con la manivela (en cualquier orden) |
| Libro | Se pulsó el enlace (no se puede saber si se leyó: por eso da poco oficio) |
| Glosario | La etiqueta estuvo abierta 1 s o más |
| Cuaderno | El apunte estuvo abierto 3 s o más |

El núcleo aplica los topes (§4.2) y deduplica por día; si la interfaz manda dos veces lo mismo, no
cuenta dos veces.

### 10.6 Hechos y motor de logros

Cada acción produce **hechos** internos (no salen a la interfaz). No son los hechos de los datos de
uso (`H01 inicio` a `H17 arranque`, plan 6.11.6 [usuario U04]): aquellos son una proyección
reducida, con su propio catálogo, que solo sale del equipo si quien juega elige «Compartir datos de
uso». El motor aplica los internos en este orden:

```mermaid
flowchart LR
  A["Accion + ahora"] --> D{"¿Día de juego nuevo?"}
  D -- "sí" --> DN["Hecho DiaNuevo<br/>(ausencia, óxido, puesta al día)"]
  D -- "no" --> H
  DN --> H["Evaluar la acción<br/>(nucleo::evaluar)"]
  H --> HE["Hechos"]
  HE --> C["Actualizar contadores, llaves,<br/>botín, oficio, diario"]
  C --> L["Evaluar solo los logros indexados<br/>por lo que ha cambiado"]
  L --> R["Añadir recompensas a la colección"]
  R --> E["Eventos para la interfaz<br/>(en orden) + guardar"]
```

```rust
// crates/nucleo/src/hechos.rs (esquema)
pub enum Hecho {
    DiaNuevo { dia: u32, ausencia_dias: u32 },
    RuedaAlineada { reto: RetoId, concepto: ConceptoId, tipo: TipoReto, origen: Origen,
                    resultado: Resultado, pista: u8, tras_fallo: bool, ficha_leida_antes: bool,
                    hipercorreccion: bool, etiquetas: Vec<String> },
    RuedaFallada { reto: RetoId, concepto: ConceptoId, malentendido: Option<MalentendidoId>,
                   silenciada: bool, casi: bool },
    NoLoSe { reto: RetoId },
    PorqueRespondido { acierto: bool },
    PistaUsada { reto: RetoId, nivel: u8 },
    PilotoEncendido { caja: CajaId, pilotos: u8 },
    CajaAbierta { caja: CajaId, parada: u8, alarmas: u8, pistas: u32, alarma_general: bool, botin: u32 },
    CajaDistritoAbierta { parada: u8, alarmas: u8, pistas: u32, modo: ModoCaja },
    PestilloRetirado { parada: u8, alarmas_total: u32 },
    ParadaTerminada { parada: u8 },
    BajarMarchaAceptada { caja: CajaId },
    LlaveTallada { concepto: ConceptoId },
    LlavePulida { concepto: ConceptoId },
    LlaveConsolidada { concepto: ConceptoId },
    LlaveDesoxidada { concepto: ConceptoId, oxido_previo: Oxido },
    MalentendidoCorregido { id: MalentendidoId },
    RefuerzoAprovechado { concepto: ConceptoId },
    RepasoTerminado { ruedas: u8, desoxidadas: u8 },
    PuestaAlDiaTerminada { ausencia_dias: u32 },
    GolpeDelDiaTerminado { sello: SelloId },
    PruebaAccesoAprobada { parada: u8 },
    ExamenAprobado { parada: u8 },
    ArregloConHelp { sin_pistas: bool },
    ClasificacionCompilarEjecutar { acierto: bool },
    PanicoVisto { tipo: String },
    DesastrePalancaArreglado,
    ImpostoresDescubiertos { todos: bool },
    PruebasPropiasPasadas { n: u32 },
    TallerPreparado, EtapaEjecutada { etapa: String }, EncargoValidado { etapa: String },
    ContrarrelojTerminada { aciertos: u8, multiplicador: u16 },
    NocheClasica { rango: u8 },
    CamaraAbierta, FinalSuperado { modo: ModoFinal }, RubricaBanco { todo_pan_de_oro: bool },
    CompraRealizada { cosmetico: CosmeticoId }, ObraPagada { obra: ObraId },
    Leido(Lectura), Explorado(Exploracion), DialCeroTriple,
}

/// Condiciones de `logros.toml`: 9 formas. Añadir una es el peldaño 3 de la escalera
/// de contribución (`enum` con datos y `match`, arquitectura §4.12).
pub enum Condicion {
    Contador { contador: Contador, al_menos: u32 },
    Conjunto { conjunto: Conjunto, al_menos: u32 },
    ConjuntoContiene { conjunto: Conjunto, lista: ListaId },       // «todas las secciones», «todo el glosario»
    Hecho { hecho: TipoHecho, filtro: Filtro },                    // p. ej. pestillo con alarmas_total = 0
    Estado { estado: Estado, al_menos: Option<u32>, como_mucho: Option<u32> }, // llaves talladas, oxidadas…
    Todas(Vec<Condicion>),
    Alguna(Vec<Condicion>),
    Secuencia { primero: TipoHecho, despues: TipoHecho, misma: Clave }, // «Una marcha más corta»
    Personalizada { id: String },                                  // casos raros, escritos en Rust con prueba
}
```

**Contadores y conjuntos** (los que usan los logros de §6; todos nacen a 0 o vacíos):

| Nombre | Tipo | Lo actualiza el hecho |
|---|---|---|
| `ruedas_alineadas` | contador | `RuedaAlineada` |
| `ruedas_tras_fallo_con_ficha` | contador | `RuedaAlineada { tras_fallo: true, ficha_leida_antes: true }` |
| `fichas_leidas` | contador | `Leido(FichaCompleta)` (una por reto y día) |
| `mensajes_originales_leidos` | contador | `Leido(MensajeOriginal)` |
| `codigos_originales` | conjunto | `Leido(MensajeOriginal)` |
| `arreglos_con_help_sin_pistas` | contador | `ArregloConHelp { sin_pistas: true }` |
| `guiones_completos` | conjunto | `Leido(Lamina)` con `pasos_vistos == total` |
| `pasos_atras` | contador | `Leido(Lamina)` |
| `laminas_cuaderno` | conjunto | `Leido(Lamina { desde_cuaderno: true })` |
| `hipercorrecciones` | contador | `RuedaAlineada { hipercorreccion: true }` |
| `no_lo_se_y_luego_bien` | contador | `NoLoSe` seguido de `RuedaAlineada` sin pistas en la misma ranura |
| `porques_acertados` | contador | `PorqueRespondido { acierto: true }` |
| `distractores_explorados` | contador | `Leido(Distractor)` (una por rueda) |
| `otros_arreglos_vistos` | contador | `Leido(OtrosArreglos)` |
| `libro_secciones` | conjunto | `Leido(Libro)` |
| `glosario_terminos` | conjunto | `Leido(Glosario)` |
| `cuaderno_apuntes_leidos` | conjunto | `Leido(Cuaderno)` |
| `planes_sin_chuleta` | conjunto | Las 2 preguntas finales del plan del Jefe acertadas sin pistas |
| `clasificaciones_compilar_ejecutar_bien` | contador | `ClasificacionCompilarEjecutar { acierto: true }` |
| `panicos_vistos` | conjunto | `PanicoVisto` |
| `malentendidos_corregidos` | contador | `MalentendidoCorregido` |
| `ruedas_none_sin_unwrap` | conjunto | `RuedaAlineada` con etiqueta `none-sin-unwrap`, sin pistas |
| `desastres_palanca_arreglados` | contador | `DesastrePalancaArreglado` (retos con etiqueta `desastre-palanca`) |
| `pruebas_propias_pasadas` | contador | `PruebasPropiasPasadas` |
| `llaves_pulidas_alguna_vez` | contador | `LlavePulida` (la primera vez de cada llave) |
| `llaves_desoxidadas` | contador | `LlaveDesoxidada` |
| `repasos_terminados` | contador | `RepasoTerminado` |
| `golpes_del_dia` | contador | `GolpeDelDiaTerminado` |
| `cajas_abiertas` | contador | `CajaAbierta` |
| `refuerzos_aprovechados` | contador | `RefuerzoAprovechado` |
| `modos_color_con_caja` | conjunto | `CajaAbierta` con el modo de color que informa la interfaz |
| `funciones_nucleo_vistas` | conjunto | `Leido(FuncionNucleo)` |
| `explicaciones_largas` | conjunto | `Leido(ExplicacionLarga)` |
| `avisos_leidos` | contador | `Leido(Aviso)` |
| `toques_ferro_seguidos` | contador (máximo de una serie) | `Explorado(ToqueFerro)`; se reinicia con cualquier otra acción |
| `etapas_con_encargo` | conjunto | `EncargoValidado` |
| `ventana_lo_se` | ventana de 40 | `Responder` con seguridad «Lo sé» |

### 10.7 Del hecho a lo que se ve

| Hecho | Métricas que mueve (§7.1) | Insignias que puede disparar (§6) |
|---|---|---|
| `RuedaAlineada` | `ruedas_caja`, `bolsa`, `acierto_primer_intento`, `uso_pistas`, `calibracion`, `oficio` | `cien_ruedas`, `quinientas_ruedas`, `esta_vez_si`, `cada_error_una_leccion`, `estabas_seguro`, `todavia`, `honradez_de_oficio`, `cliente_del_tuerto`, `nada_en_el_apartado`, `se_lo_que_se` |
| `RuedaFallada` | `alarmas_caja`, `malentendidos` | — (fallar no da insignias por sí solo) |
| `CajaAbierta` | `cajas_parada`, `monedas`, `oficio`, diario | `primer_clac`, `manos_limpias`, `despues_del_timbre`, `de_dia_y_de_noche`, `una_marcha_mas_corta` |
| `PestilloRetirado` | `pestillos`, `paradas`, `avance_historia` | Las 15 de distrito, `noche_sin_alarmas`, `lo_duro_hecho` |
| `LlaveTallada` / `LlavePulida` / `LlaveConsolidada` | `llaves`, `dominio_global`, `dominio_parada` | `primera_talla`, `primer_brillo`, `diez_llaves_pulidas`, `bien_guardada`, `aro_completo`, `el_oficio`, `las_reglas`, `el_plan`, `llavero_de_maestro`, `ni_un_prestamo_de_mas`, `ni_un_byte_partido`, `ni_una_referencia_colgando`, `cuaderno_lleno` |
| `LlaveDesoxidada`, `RepasoTerminado` | `repaso_hoy`, `retencion`, `noches_trabajadas` | `el_trabajito_de_la_noche`, `quitar_el_oxido`, `lija_fina`, `sin_oxido` |
| `DiaNuevo` | `repaso_hoy`, óxido del llavero | `sin_oxido` (se reevalúa), `de_vuelta_en_herrumbre` (al terminar la puesta al día) |
| `GolpeDelDiaTerminado` | `golpes_del_dia`, colección de sellos | `cliente_de_la_casa`, `mesa_reservada`, `album_de_sellos`, `album_completo` |
| `Leido(...)` | `lectura_errores`, `oficio` | Las de hábitos (§6.3) y curiosidad (§6.7) |
| `CompraRealizada`, `ObraPagada` | `monedas`, `coleccion`, `obras` | Coleccionismo (§6.9) |
| `FinalSuperado`, `CamaraAbierta` | `paradas`, rango 12 | `el_golpe_del_siglo`, `la_siguiente_caja`, y habilita las pistas de las secretas |

### 10.8 Tamaño de la partida

| Parte | Cálculo | Tamaño aproximado |
|---|---|---|
| Conceptos | 148 × ~150 B | 22 KB |
| Historial de retos | 557 × ~120 B | 67 KB |
| Diario | 400 × ~220 B | 88 KB |
| Contadores y conjuntos | | ~10 KB |
| Logros | 118 × ~60 B | 7 KB |
| Cajas, paradas, colección y resto | | ~20 KB |
| **Total tras un año** | | **≈ 215 KB [estimación]** (presupuesto: 300 KB) |

---

## 11. Riesgos de diseño y pruebas de juego

### 11.1 Riesgos

Los riesgos de diseño llevan el prefijo `RD` (K91: los del registro general son `R01`, con dos
cifras, y la ronda 0 del usuario, `R0`; las rondas `R1` a `R4` con otras personas quedan retiradas
[usuario FP9]).

| # | Riesgo | Tipo | Señal medible | Umbral de alarma | Mitigación en el diseño |
|---|---|---|---|---|---|
| RD1 | Muro en El Puerto, el Archivo y la Torre (propiedad, préstamos, *lifetimes*) | Frustración | Acierto al primer intento por parada; última parada antes de abandonar | < 60 % sostenido, o más del 25 % de abandonos en esas paradas | Refuerzo de Reme, ajuste automático, bajar una marcha, Aprendiz, revisión del Jefe que nunca bloquea |
| RD2 | Las alarmas agobian | Frustración | Pregunta tras cada distrito: «¿Cuánto te han agobiado las alarmas?» (1-5); uso del modo calma; abandono justo tras una alarma general | Media ≥ 3,5 o más del 10 % de sesiones que terminan tras una alarma general | Alarmas solo de botín, «No lo sé todavía» sin piloto, modo calma, Aprendiz |
| RD3 | Demasiado texto | Aburrimiento | Tiempo en el plan del Jefe; fichas cerradas en menos de 3 s tras un fallo | Más del 40 % de fichas cerradas en < 3 s | Planes del Jefe con preguntas cada 2-3 pantallas (temario), fichas en capas (lo esencial arriba, lo demás plegado) |
| RD4 | Retos repetidos | Aburrimiento | Variantes vistas dos veces en 14 días; comentarios | Más del 15 % de ruedas repetidas | Al menos 2 variantes por ranura, plantillas paramétricas |
| RD5 | El repaso se vive como deber | Presión | Días con repaso pendiente sin hacer frente a días jugados; tus notas [usuario FP9] | Quien deja el juego lo atribuye al repaso | Límite de 8, sin rachas, sin avisos fuera del juego, óxido sin pérdidas, «Lo que sobra espera» |
| RD6 | Tanteo | Trampa | % de sesiones con tanteo detectado (§3.7) | Más del 10 % de sesiones | Medidas de §3.7; si persiste, porqué más frecuente |
| RD7 | Saltarse las explicaciones | Trampa | Fichas no leídas tras un fallo | Más del 40 % | «Ver la lámina paso a paso» como botón principal; ficha corta; la rueda vuelve con otra variante (sin leer, se falla otra vez) |
| RD8 | Granjas de botín u oficio | Trampa y economía | Botín de repetir cajas sobre el total; días con el tope de lectura | Más del 20 % del botín por repetición | 25 % al repetir, topes, insignias sin monedas |
| RD9 | Llavero inflado | Trampa | Fallos en el primer repaso tras pulir una llave | Más del 30 % | Subida limitada por día, dominio con 2 tipos y 2 días, práctica fuera de fecha sin efecto |
| RD10 | Economía sin sentido | Economía | Monedas sin gastar; minuto de la primera compra | Más de 3000 sin gastar durante 10 días en más de la mitad; primera compra después de 90 min | Pañuelos baratos, obras visibles, catálogo que crece |
| RD11 | Las insignias presionan | Presión | Repetir cajas solo por una insignia; tus notas e *issues* [usuario FP9] | Aparece en tus notas o en un *issue* | Nada diario, progreso visible, secretas con pista tras el final |
| RD12 | Vergüenza de pedir pistas | Frustración | Acierto bajo con pocas pistas | Acierto < 50 % y pistas < 10 % en el mismo jugador | Oficio igual con pistas, ofrecer tras 2 fallos, «Cliente del Tuerto» |
| RD13 | La pregunta del porqué cansa | Aburrimiento | Tasa de «encaja con dudas»; valoración | Valoración ≤ 2/5 | 1 de cada 3, ajuste «Solo en conceptos nuevos» |
| RD14 | Tres medidas que confunden (botín, oficio, llavero) | Comprensión | «¿Qué significa la barra de oficio?» en tus preguntas tras el distrito [usuario FP9] | No sabes explicarla con tus palabras | Etiquetas de equipaje, ficha de resumen que nombra cada una |
| RD15 | Inaccesible con lector de pantalla o solo teclado | Accesibilidad | Tareas completadas con NVDA y solo teclado; `axe` | Cualquier tarea imposible; errores de `axe` | Grupo de opciones real bajo el dial, texto equivalente en ruedas, llaves y láminas, atajos reasignables |
| RD16 | Web y escritorio desequilibrados | Frustración | Diferencia de avance entre plataformas | Quien juega en web siente que «le falta» el final | Mismo pestillo, botín y rango; invitación clara, no culpable, al escritorio |
| RD17 | Rarezas y economía mal estimadas | Diseño | Datos reales de las pruebas | Desviación de más del 50 % | Todas las cifras están en contenido o constantes, no en código disperso; se recalibran |

### 11.2 Diario de sesión y datos de uso

El **diario de sesión** (K111): en las compilaciones de prueba (y en la normal solo si quien juega
pulsa «Exportar diario de sesión» en Ajustes, Tus datos), el núcleo guarda un registro local de
hechos con hora y sin texto libre: tipo de hecho, reto, resultado, tiempo de respuesta, pista,
seguridad, lecturas. Se exporta como `registro-<fecha>.jsonl` y lo entrega quien quiere; no sale
del equipo de otra forma. **Datos de uso** [usuario U04, decidida (b) el 16-12-2026]: además, quien
elige «Compartir datos de uso» (apagado por defecto, desde los 16 años) envía una proyección
reducida de esos hechos (`H01 inicio` a `H17 arranque`), con un número de sesión al azar y sin
nombre, a un Worker aparte. Son seudónimos, no anónimos. El diario de sesión sigue existiendo: cubre
las sesiones de juego del usuario (plan 7.6.8) [usuario FP9] y lo que los datos de uso no llevan. Diseño completo en plan 6.11.6
y 4.11.8, que mandan sobre esta sección.

### 11.3 Plan de pruebas de juego

**Vigente: el plan maestro 7.6.8** [usuario FP9]. No hay probadores externos: no se recluta a
nadie. Las pruebas de juego son la ronda 0 del usuario (cada distrito, antes de estudiarlo) y sus
sesiones de juego en cada hito (H1, H2, la v0.6 y H4), en su equipo y con el diario de sesión; tras
publicar, los datos de uso dicen cómo juegan otras personas. La ronda de papel queda retirada. Esta
tabla queda solo como registro de la propuesta anterior de la sección, con grupos de personas que
ya no se forman. Sus fases llevan el prefijo `PJ` (prueba de juego) para no confundirlas con las
pantallas (`P01`) (canon K119): `PJ0` era la ronda de papel y `PJ1`, `PJ2` y `PJ3` equivalen, más o
menos, a las sesiones del usuario de H1, H2 y la v0.6. `PJA` **no se hace [usuario FP9]**: serían
probadores externos; la cubren las auditorías manuales (plan 7.6.6), que hace el usuario.

| Fase | Cuándo | Con qué | Quién | Qué se mide |
|---|---|---|---|---|
| PJ0 Papel | Antes de programar la caja | Cartas impresas: una caja de 5 ruedas, pilotos de cartón, pistas en sobres, «No lo sé todavía» | 5 personas sin experiencia | Si entienden alarmas, bolsa y pistas sin explicación; si adivinan; copy |
| PJ1 Rebanada vertical | Fase 1 de la arquitectura (paradas 1 y 2) | Juego real en la web | 5 personas sin experiencia, 45 min, pensando en voz alta | Tareas: abrir una caja, fallar y entender por qué, usar la manivela, pedir una pista, cambiar a modo día. SUS; «¿qué has aprendido?» explicado con sus palabras |
| PJ2 Alfa | Paradas 0 a 6 (la alfa, H2; el MVP son las paradas 0 a 2, K29) | Web y escritorio, en casa, 2 semanas | 8 a 10 personas sin experiencia | Pre y post test de 20 ítems y retención a 2 semanas (temario §7.4); diario de sesión; diario breve tras cada sesión; entrevistas a los 7 y 14 días |
| PJ3 Beta | Todo el juego | Versión completa | 10 a 15 personas, incluidas algunas con algo de experiencia | Economía, insignias, repaso a 30 días, contrarreloj, taller |
| PJA Accesibilidad | En PJ1 y PJ3 | Juego real | 2 personas con NVDA, 1 con baja visión, 1 con daltonismo, 1 solo con teclado | Tareas completas, tiempo, bloqueos |

**Guion de observación por sesión** (en las sesiones del usuario, casi todo lo registra el diario;
lo demás lo anota él mismo, plan 7.6.8):

- ¿Lee la ficha tras fallar o la cierra enseguida?
- ¿Usa «No lo sé todavía»? ¿Lo encuentra?
- ¿Pide pistas? ¿Dice algo al ver la comisión del Tuerto?
- ¿Prueba opciones rápido sin leer (tanteo)?
- ¿Mira el llavero? ¿Entiende qué es una llave oxidada?
- ¿Dónde duda, se frustra o abandona? (marca de tiempo)

**Preguntas tras cada distrito** (escala de 1 a 5 y una abierta): ¿Cuánto has entendido? ¿Cuánto
te han agobiado las alarmas? ¿Las pistas te ayudaron sin darte la respuesta? ¿Qué es lo que más
te ha costado? Explica con tus palabras qué aprendiste aquí.

**Criterios de éxito de los sistemas** (medidos en las sesiones del usuario y, tras publicar, con
los datos de uso; la versión vigente, con las dos columnas, es la del plan 7.6.8) [usuario FP9]:

| Criterio | Objetivo |
|---|---|
| Acierto al primer intento por parada | Entre 70 % y 85 % en al menos 12 de las 16 paradas |
| Fichas leídas tras un fallo | ≥ 80 % |
| Sesiones con tanteo detectado | < 10 % |
| «No lo sé todavía» antes del Puerto | Lo usas en tus sesiones; tras publicar, ≥ 60 % de las sesiones de las paradas 0 a 4 |
| Primera compra | Antes de 90 minutos de juego |
| Sesión mediana | ≥ 20 minutos |
| Nadie se siente castigado por el óxido | 0 menciones negativas en tus notas |
| SUS | Tu SUS ≥ 68 en la sesión de H1 y ≥ 75 desde la de la v0.6 (K100); con una sola persona orienta, no prueba |
| Ganas de volver | En tu sesión de H1, respondes que sí a «¿Volverías mañana?» y vuelves a jugar en 48 horas (K100; plan 7.4.4, A11); tras publicar, al menos un tercio de las sesiones son de partidas que vuelven (`ausencia` de H01) |
| Post test (temario) | ≥ 70 % y ganancia normalizada ≥ 0,4 |
| Retención a 2 semanas (temario) | ≥ 60 % |

---

## 12. Desviaciones propuestas

Las desviaciones llevan el prefijo `DS` (desviación de sistemas; antes `D1` a `D16`) para no
confundirlas con las desviaciones de otras secciones (UX D4, motor D3) ni con otros identificadores
(canon K119).

**Estado tras el canon 1.2.** El canon aceptó DS1 (K36), DS2 (K35), DS3 (K31), DS4 (K37), DS5 (K08),
DS8 (K46), DS9 en 7 pasos (K53), DS12 (K76), DS13 (K44), DS14 (d.14), DS15 con las rutas de b.8 (K27) y
DS16 con 4 lisos (K12). **DS7 queda retirada:** el contador es «Caja 2 de 4», con la caja del distrito
(K24). DS11 se aplica con dos salas (K10).

| Id | Respecto a | Qué decía | Qué propone esta sección | Por qué |
|---|---|---|---|---|
| DS1 | Temario §6.4 | Racha flexible con un comodín por semana | Sin rachas: «noches trabajadas» acumuladas que nunca bajan | Anti-pilar de la dirección creativa y del brief («sin rachas que culpabilicen») |
| DS2 | Temario §6.2-6.3 | Leitner: cada acierto limpio sube; un fallo devuelve a la caja 1 | Tres ajustes: una subida al día desde la caja 2; acierto tras fallo no sube; caída amortiguada a la caja 2 desde 4-5 | Espaciado real, aprendizaje honesto y «sin perder progreso»; el ajuste 3 se apoya en la estabilidad tras olvido de FSRS. Las pruebas del temario siguen pasando con el código nuevo |
| DS3 | Temario §4.2-4.3 | Linterna elimina un distractor; ganzúa deja dos opciones o da parte de la salida | Rayos X señala y abre la lámina; Chuleta es un ejemplo paralelo; ninguna pista elimina opciones | Eliminar opciones convierte la pista en una ayuda para adivinar |
| DS4 | Temario §1.1 | Modo «Leyenda»: sin pistas, botín doble | Dificultad Maestro: pistas más caras, botín ×1,5 | No se quita nunca la ayuda didáctica; ×2 desequilibra la economía |
| DS5 | Dirección creativa §2.7 | El Tuerto cobra «Cuarenta monedas» por el estetoscopio y «Aquí no se fía» si no llega | La pista se cobra con una parte del botín de la rueda; «Aquí no se fía» solo en el mercado de cosméticos | Nada didáctico puede quedar bloqueado por dinero |
| DS6 | Temario §3.13 (recompensa del cap. 9) | «Alarma silenciosa»: los fallos del repaso dejan de subir el «calor policial» | El repaso nunca tiene alarmas; esa recompensa pasa a ser un trofeo | Recordar con poca presión; no existe «calor policial» |
| DS7 | Dirección creativa §4.3.2 | «4 de 4 cajas», «caja 2 de 4» | (Retirada por K24.) Proponía 3 cajas obligatorias + caja blindada: «Caja 2 de 3» y la caja blindada aparte | Curva del temario (la cuarta caja de práctica es opcional) |
| DS8 | Dirección creativa §9.4 | «¿Volver al plano? Esta caja empezará de nuevo» | La caja espera como se dejó; el texto pasa a «Esta caja te esperará como la dejaste» y la confirmación viene apagada | Salir no debe costar nada |
| DS9 | Dirección creativa §4.2.1 | Tamaño del texto de 90 % a 150 % | De 90 % a 200 % | Criterio 1.4.4 de las WCAG (redimensionar texto hasta 200 %) |
| DS10 | Temario (nombres) | Perito, linterna, ganzúa, «con polvo», seguridad en ganzúas | Escribano, Rayos X, Chuleta, óxido, «Lo sé / Creo que sí / Lo dudo» | Nombres del mundo; la linterna es de Montero |
| DS11 | Dirección creativa §2.2 y temario §3.1 | Archivo Municipal = Libro 4.2 y 4.3; temario con capítulos 6 y 7 separados | El Archivo con dos salas y un pestillo (K10) | Cuadra las dos secciones sin cambiar el contenido |
| DS12 | Arquitectura §4.3-4.4 | `logros: BTreeSet`, caja de repaso por reto, `despachar(accion)` | `logros: BTreeMap` con fecha y lugar; dominio por concepto; `despachar(accion, ahora)` y acciones y eventos nuevos (§10.5) | Las insignias muestran fecha y lugar; el temario mide por concepto; el núcleo no debe leer el reloj |
| DS13 | Dirección creativa §9.4 | «Sin óxido: todas las llaves sin óxido durante 7 días» | Un instante sin óxido con 30 llaves talladas o más | Mantener algo 7 días seguidos es una racha encubierta |
| DS14 | Dirección creativa §4.3.6 | Modo de color: Automático, Noche, Día | Añade «Según la hora» | Lo pide el brief (día y noche automáticos por horario) |
| DS15 | Arquitectura §4.1 y §4.5 | Rutas y un único `partida.json` | Rutas `/mercado`, `/trastienda`, `/repaso`, `/golpe-del-dia`, `/practica/[concepto]`, `/contrarreloj`, `/clasico` (hoy en la tabla b.8 del canon); partidas en `partidas/<id>/partida.json` (hasta 6, K70) | Modos y partidas nuevos |
| DS16 | Dirección creativa §2.6 | El pañuelo «con el color que elijas» | 4 lisos a elegir gratis al empezar, más estampados como recompensa o en el mercado | Se respeta la elección libre y se añade colección |

---

## 13. Pendientes y dependencias

**Para el temario (contenido):**

- Repartir los retos en **ranuras** por caja (§1.2) con al menos 2 variantes por ranura y, si se
  puede, de tipos distintos.
- Escribir las **3 razones del porqué** (`porques`) en los retos de elegir.
- Reescribir las pistas con los nombres nuevos y **chuletas paralelas** (DS3).
- Etiquetas de reto: `none-sin-unwrap`, `desastre-palanca`, `rareza` (golpe del día),
  `clasificar-compilar-ejecutar`.
- 8 retos de **prueba de acceso** por parada y 5 de **examen de acceso**.
- Las 2 preguntas finales de cada plan del Jefe (para «Sin chuleta»).
- Lista `secciones_enlazadas` del Libro (para «El Libro entero»), una vez comprobadas las URL en un
  navegador (el temario avisa de que Cloudflare bloqueó la comprobación automática).

**Para la dirección creativa (arte, sonido y copy):**

- Insignias: 118 en total (canon d.11, K47). En H1a, 3: `primer_clac`, `ya_eres_de_la_banda` y
  `un_informe_no_una_nota`. En el MVP (H1, paradas 0 a 2), 12: esas 3 y `lacre_y_bisagra`,
  `ojo_de_tasador`, `primera_vuelta_de_manivela`, `esta_vez_si`, `todavia`, `manos_limpias`,
  `escribano_o_inspectora`, `de_dia_y_de_noche` y `despues_del_timbre` (10 de 12 premian aprender).
  En la alfa (H2, paradas 0 a 6), 40.
- Llaves: 4 tallas × 3 óxidos + marca «estuvo pulida»; 6 anillas; 7 portadas; 17 trofeos; 40
  sellos; 17 obras (renders de la vista Ciudad); 12 esmaltes; 10 placas; 8 marcos; 13 pañuelos.
- Icono de «rueda en espera» (muesca roja) y sonido de desoxidar.
- Paleta de daltonismo azul y amarillo (tritanopía), con su verificación.
- Renders de fondo para los esmaltes de la interfaz Azul telégrafo y Gris acero.

**Para la arquitectura (implementación):**

- Módulos de `nucleo`: `seleccion`, `adaptacion`, `economia`, `dominio` (apéndice A), `logros`,
  `migraciones`, `hechos`.
- La extensión de la frontera (§10.5) y el parámetro `ahora`.
- Partidas (hasta 6, K70) y las rutas de la tabla b.8 del canon (DS15, K27).
- Plugin de notificaciones de Tauri para el recordatorio opcional **[sin verificar versión]**.
- Reparto de la carga del repaso (§4.8, punto 4) con sus pruebas.

**Para el usuario (decisiones; numeración del canon, f.1):**

1. Datos de uso: **decidida, U04 = (b)** el 16-12-2026: datos de uso opcionales, apagados por
   defecto, desde los 16 años; diseño en plan 6.11.6 y 4.11.8.
2. ¿Voces o murmullos de personajes en la v1? (U16, pendiente: 15-02-2027.)
3. ¿Recordatorio de repaso en escritorio (apagado por defecto) o ninguno? (U17, pendiente: al
   empezar H2.)
4. ¿El contrarreloj entra en la 1.0 o después? (U18, pendiente: en la v0.6.)

**Qué entra en cada fase** (alineado con el orden de construcción de la arquitectura, §7.3; las
fases y su alcance vigentes son los hitos del plan maestro, capítulo 7, y del canon d.18):

| Fase | Sistemas |
|---|---|
| Rebanada vertical (H1a, prólogo, y H1, MVP: paradas 0 a 2) | Rueda, caja, pilotos, alarma general, «No lo sé todavía», pregunta del porqué, 3 pistas, explicación siempre, bolsa y monedero, llavero (talla y óxido), repaso básico, oficio y 4 rangos, mercado mínimo y estantería mínima de trofeos (K100), 3 insignias en H1a y 12 en H1 (d.11), ajustes esenciales (modo de color, tamaño, fuente, animaciones, volúmenes, subtítulos, contraste alto, atajos), exportar e importar |
| Alfa (H2, paradas 0 a 6; K29) | Todo lo anterior + ajuste automático, refuerzo de Reme, detección de tanteo, prueba de acceso, mercado (pañuelos, esmaltes, placas, silenciador), expediente completo, diario, 40 insignias |
| 1.0 | Golpe del día y sellos, obras, esmaltes de la interfaz, práctica libre, láminas del Cuaderno, taller completo, modo clásico, 118 insignias, contrarreloj (U18), hasta 6 partidas |

---

## 14. Verificación y fuentes

### 14.1 Qué se ha verificado en esta sesión

| Dato | Cómo | Resultado |
|---|---|---|
| Código de dominio, óxido, botín, rango y día de juego (apéndice A) | `rustc --edition 2024 --test` con rustc 1.100.0 (2026-11-09), en una carpeta temporal fuera del repositorio | **20 pruebas, 0 fallos, sin avisos** |
| Que las pruebas del temario (camino al dominio, fallo, dudas y pistas, repaso por fragilidad) siguen valiendo con los tres ajustes | Mismas secuencias en las pruebas del apéndice A | Pasan |
| Esperanzas de botín de §3.7 (55, 60, 64, 56,7, 52,2, 70) | Pruebas `adivinar_entre_cuatro_no_compensa`, `saber_algo_si_compensa`, `compila_en_dos_pasos_no_compensa_adivinar`, `la_pregunta_del_porque_abarata_adivinar`, `una_pregunta_binaria_suelta_si_compensaria_adivinar` | Pasan |
| Contraste de los esmaltes de la interfaz Azul telégrafo, Gris acero y el descartado Cardenillo | Script de Python con la fórmula de las WCAG 2.x | Tablas de §8.3 |
| Recuento de insignias por categoría y metal | Script sobre las tablas de §6 | 118; tabla de §6.10 |
| JSON de `rc.ajustes.v1` y de la partida | `json.loads` en Python | Válidos |
| Criterio 2.1.4 de las WCAG (atajos de un carácter) | W3C, *Understanding SC 2.1.4* | Apagar, reasignar o solo con foco |
| Estabilidad tras un olvido en FSRS | Wiki de FSRS («The Algorithm») | La estabilidad tras olvidar algo muy estable (p. ej. 1000 días → unos 8) sigue por encima de la de una tarjeta nueva y nunca supera la anterior |
| Precios y rangos del juego de terminal | `src/ajustes.rs` y `src/main.rs` | 60 monedas iniciales, estetoscopio 40, silenciador 30 (+3 intentos), 2 alarmas; rangos Ratero de barrio (< 200), Carterista profesional (< 600), Ladrón de guante blanco (< 1200), Leyenda del hampa |

### 14.2 Sin verificar o estimado

- Todas las cifras de tiempo, rareza, economía y oficio (**[estimación]**): se calibran en las sesiones del usuario de H1, H2 y la v0.6 y, tras publicar, con los datos de uso (plan 7.6.8; aquí, `PJ1` a `PJ3`) [usuario FP9].
- Umbrales de detección de tanteo (4 de 6, 35 % de la lectura estimada).
- Plugin de notificaciones de Tauri 2 y su versión.
- Paleta para tritanopía.
- Criterios 1.4.4, 1.4.12 y 2.3.1 de las WCAG: citados de memoria, no consultados en esta sesión.
- El esquema de `Partida`, las migraciones y el motor de logros no están compilados (falta `serde`
  en la caché local; no se descargó nada).

### 14.3 Fuentes

- `docs/plan/secciones/arquitectura-decision.md`, `direccion-creativa.md` y
  `pedagogia-temario.md` (leídas completas en sus partes relevantes).
- Juego de terminal: `src/ajustes.rs`, `src/tienda.rs`, `src/main.rs`, `README.md`.
- FSRS, «The Algorithm»: <https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm>
- W3C, *Understanding Success Criterion 2.1.4: Character Key Shortcuts*:
  <https://w3c.github.io/wcag21/understanding/character-key-shortcuts.html>

---

## Apéndice A. Código de referencia verificado

Compilado y probado con `rustc 1.100.0 (0ef1bc386 2026-11-09)`, edición 2024:
`rustc --edition 2024 --test sistemas.rs && ./sistemas` → `test result: ok. 20 passed; 0 failed`.
Vuelto a compilar y probar el 18-12-2026 (tarea FP3) tras aplicar K86 («No lo sé todavía» no baja
la llave a la caja 1: desde la 3 baja una y vuelve mañana) y K19 (`LeerFicha`), y otra vez el mismo
día tras añadir las llaves secundarias (`registrar_secundaria`, K130 [usuario rev. 1.4]): 20
pruebas, 0 fallos, sin avisos **[verificado]**.
Destino: `crates/nucleo/src/dominio.rs` y `crates/nucleo/src/economia.rs` (se separará en dos
módulos en la implementación). Usa solo lo que enseña el propio temario, así que al terminar la
Conservera se puede leer como «El cuaderno del Jefe».

```rust
//! Sistemas de juego de Revientacajas: referencia verificable.
//! Dominio por concepto (Leitner de 6 cajas con tres ajustes), óxido del llavero,
//! botín de una rueda, oficio y rango, y día de juego.
//! Todo es puro: sin reloj, sin azar y sin E/S (lo decide `nucleo`, lo pinta Svelte).

/// Días hasta el siguiente repaso según la caja (igual que el temario, §6.2).
pub const INTERVALOS: [u32; 6] = [0, 1, 3, 7, 16, 35];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    /// Primer intento en esta rueda, sin pistas, sin dudas y con el «por qué» bien.
    Limpio,
    /// Acierto sin pistas, pero marcó «Creo que sí» o falló la pregunta del porqué.
    ConDudas,
    /// Acierto usando pistas: 1 estetoscopio, 2 rayos X, 3 chuleta (la más profunda).
    ConPistas(u8),
    /// Acierto en la variante que vuelve después de un fallo en la misma caja.
    TrasFallo,
    /// Respuesta incorrecta (también «casi»: primer paso bien y motivo mal).
    Fallo,
    /// Pulsó «No lo sé todavía»: mejor que un fallo también para la llave (canon K86).
    NoLoSe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    Historia,
    Repaso,
    GolpeDelDia,
    Practica,
    Contrarreloj,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    LeerFicha, // T11 «Leer la ficha del Escribano», id `leer_ficha` (K19)
    Senalar,
    EscribirCodigo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oxido {
    Ninguno,
    Leve,
    Medio,
    Fuerte,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Talla {
    EnBruto,
    /// Dientes tallados: 1 a 3.
    Tallada(u8),
    Pulida,
    Consolidada,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EstadoConcepto {
    pub id: String,
    pub caja: usize,
    pub proximo_repaso: u32,
    pub tipos_limpios: Vec<TipoReto>,
    pub dias_limpios: Vec<u32>,
    pub fallos_seguidos: u32,
    pub aciertos: u32,
    pub ultima_subida: Option<u32>,
    pub pulida_alguna_vez: bool,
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
            aciertos: 0,
            ultima_subida: None,
            pulida_alguna_vez: false,
        }
    }

    pub fn vencido(&self, hoy: u32) -> bool {
        self.caja == 0 || self.proximo_repaso <= hoy
    }

    pub fn registrar(&mut self, r: Resultado, tipo: TipoReto, hoy: u32, origen: Origen) {
        let fallo = r == Resultado::Fallo;
        // «No lo sé todavía» no es un acierto, pero tampoco un fallo para la caja (K86).
        let tropiezo = fallo || r == Resultado::NoLoSe;
        match origen {
            // El contrarreloj mide soltura, no memoria: no toca la caja.
            Origen::Contrarreloj => {
                if tropiezo {
                    self.adelantar(hoy);
                }
                return;
            }
            // Practicar lo que aún no toca no sube de caja (efecto de espaciado).
            Origen::Practica if !self.vencido(hoy) => {
                if tropiezo {
                    self.adelantar(hoy);
                    self.fallos_seguidos += 1;
                }
                return;
            }
            _ => {}
        }
        if !tropiezo {
            self.aciertos += 1;
            self.fallos_seguidos = 0;
        }
        match r {
            Resultado::Limpio => {
                // Ajuste 1: de la caja 0 a la 2 se puede subir el mismo día (fase de
                // aprendizaje); desde la caja 2, como mucho una subida por día de juego.
                if self.caja < 2 || self.ultima_subida != Some(hoy) {
                    self.caja = (self.caja + 1).min(5);
                    self.ultima_subida = Some(hoy);
                }
                if !self.tipos_limpios.contains(&tipo) {
                    self.tipos_limpios.push(tipo);
                }
                if !self.dias_limpios.contains(&hoy) {
                    self.dias_limpios.push(hoy);
                }
            }
            // Ajuste 2: acertar la variante justo después de ver la explicación
            // no demuestra memoria a largo plazo: cuenta, pero no sube.
            Resultado::ConDudas | Resultado::ConPistas(0 | 1) | Resultado::TrasFallo => {
                self.caja = self.caja.max(1);
            }
            Resultado::ConPistas(_) => {
                self.caja = self.caja.saturating_sub(1).max(1);
            }
            Resultado::Fallo => {
                // Ajuste 3: caída amortiguada. Lo que estuvo dominado no vuelve al principio.
                self.caja = if self.caja >= 4 { 2 } else { 1 };
                self.fallos_seguidos += 1;
            }
            Resultado::NoLoSe => {
                // K86: no sube; desde la caja 3 baja una; en la 1 o la 2 se queda.
                self.caja = if self.caja >= 3 { self.caja - 1 } else { self.caja.max(1) };
                // Sigue contando para ofrecer el refuerzo de Reme (es ayuda, no castigo).
                self.fallos_seguidos += 1;
            }
        }
        if self.dominado() {
            self.pulida_alguna_vez = true;
        }
        // Tras un fallo, la variante vuelve en esta misma caja (intervalo 0); tras «No lo sé
        // todavía», la llave vuelve al repaso mañana (la variante de la caja no la mueve).
        self.proximo_repaso = if fallo {
            hoy
        } else if r == Resultado::NoLoSe {
            hoy + 1
        } else {
            hoy + INTERVALOS[self.caja]
        };
    }

    /// Llave secundaria del reto: un acierto la sube con las mismas reglas que la principal
    /// [usuario FP13]; un fallo o «No lo sé todavía» no la baja de caja, pero adelanta su
    /// repaso a mañana, como en la práctica [usuario rev. 1.4, K130].
    pub fn registrar_secundaria(&mut self, r: Resultado, tipo: TipoReto, hoy: u32, origen: Origen) {
        if r == Resultado::Fallo || r == Resultado::NoLoSe {
            self.adelantar(hoy);
        } else {
            self.registrar(r, tipo, hoy, origen);
        }
    }

    fn adelantar(&mut self, hoy: u32) {
        if self.caja > 0 {
            self.proximo_repaso = self.proximo_repaso.min(hoy + 1);
        }
    }

    pub fn dominado(&self) -> bool {
        self.caja >= 4 && self.tipos_limpios.len() >= 2 && self.dias_limpios.len() >= 2
    }

    pub fn necesita_refuerzo(&self) -> bool {
        self.fallos_seguidos >= 2
    }

    pub fn retraso(&self, hoy: u32) -> u32 {
        if self.caja == 0 { 0 } else { hoy.saturating_sub(self.proximo_repaso) }
    }

    /// Óxido del llavero: solo es un recordatorio. Nunca baja la caja.
    pub fn oxido(&self, hoy: u32) -> Oxido {
        if self.aciertos == 0 || self.caja == 0 {
            return Oxido::Ninguno;
        }
        let retraso = self.retraso(hoy);
        let intervalo = INTERVALOS[self.caja].max(1);
        if retraso == 0 {
            Oxido::Ninguno
        } else if retraso <= intervalo {
            Oxido::Leve
        } else if retraso <= 2 * intervalo {
            Oxido::Medio
        } else {
            Oxido::Fuerte
        }
    }

    pub fn talla(&self) -> Talla {
        if self.aciertos == 0 {
            Talla::EnBruto
        } else if self.dominado() {
            if self.caja == 5 { Talla::Consolidada } else { Talla::Pulida }
        } else {
            Talla::Tallada(self.caja.clamp(1, 3) as u8)
        }
    }
}

/// Conceptos del repaso: vencidos, primero las cajas bajas y los más retrasados.
pub fn conceptos_del_dia(estados: &[EstadoConcepto], hoy: u32, maximo: usize) -> Vec<String> {
    let mut pendientes: Vec<&EstadoConcepto> = estados
        .iter()
        .filter(|e| e.caja > 0 && e.proximo_repaso <= hoy)
        .collect();
    pendientes.sort_by(|a, b| {
        a.caja
            .cmp(&b.caja)
            .then(b.retraso(hoy).cmp(&a.retraso(hoy)))
            .then(a.id.cmp(&b.id))
    });
    pendientes.iter().take(maximo).map(|e| e.id.clone()).collect()
}

// ---------------------------------------------------------------- botín

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dificultad {
    Aprendiz,
    Oficial,
    Maestro,
}

/// Porcentaje del botín de la rueda que se queda el jugador según la pista
/// más profunda usada (0 = ninguna). El resto es la comisión del Tuerto.
pub fn porcentaje_tras_pista(d: Dificultad, nivel: u8) -> u32 {
    match (d, nivel) {
        (_, 0) => 100,
        (Dificultad::Aprendiz, 1) => 100,
        (Dificultad::Aprendiz, 2) => 75,
        (Dificultad::Aprendiz, _) => 50,
        (Dificultad::Oficial, 1) => 75,
        (Dificultad::Oficial, 2) => 50,
        (Dificultad::Oficial, _) => 25,
        (Dificultad::Maestro, 1) => 60,
        (Dificultad::Maestro, 2) => 35,
        (Dificultad::Maestro, _) => 15,
    }
}

/// Factor de botín de una rueda (en %). Baja con cada tropiezo; nunca de 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rueda {
    pub factor: u32,
}

impl Rueda {
    pub fn nueva() -> Self {
        Rueda { factor: 100 }
    }
    /// Fallo: salta un piloto y la rueda vuelve con otra combinación al 40 %.
    pub fn tras_fallo(&mut self) {
        self.factor = (self.factor * 40 / 100).max(10);
    }
    /// «No lo sé todavía» o «casi»: sin piloto, la variante vale el 60 %.
    pub fn tras_no_lo_se(&mut self) {
        self.factor = (self.factor * 60 / 100).max(10);
    }
    pub fn botin(&self, base: u32, d: Dificultad, pista: u8, con_dudas: bool) -> u32 {
        let mut v = base * self.factor / 100;
        v = v * porcentaje_tras_pista(d, pista) / 100;
        if con_dudas {
            v /= 2;
        }
        if d == Dificultad::Maestro {
            v = v * 3 / 2;
        }
        v
    }
}

/// Prima de la caja al girar la manivela, en % de la bolsa, según las alarmas.
pub fn prima_caja(alarmas: u8) -> u32 {
    match alarmas {
        0 => 25,
        1 => 10,
        _ => 0,
    }
}

// ---------------------------------------------------------------- oficio y rango

pub const UMBRALES_RANGO: [u32; 11] = [0, 150, 500, 1000, 1800, 2800, 4000, 5500, 7300, 9500, 12500];
pub const TOPE_DIARIO_LECTURA: u32 = 60;

/// Rango 1 a 11 por oficio; el 12 («Llave maestra») llega con el reto final.
pub fn rango(oficio: u32, final_superado: bool) -> u8 {
    if final_superado {
        return 12;
    }
    UMBRALES_RANGO.iter().filter(|&&u| oficio >= u).count() as u8
}

/// Estrellas de oficio después del rango 12: una cada 3000 puntos por encima de 18 000.
pub fn estrellas(oficio: u32, final_superado: bool) -> u32 {
    if final_superado { oficio.saturating_sub(18_000) / 3_000 } else { 0 }
}

/// Oficio por lecturas con tope diario (para que releer no sea una granja).
pub fn oficio_por_lectura(ganado_hoy: u32, puntos: u32) -> u32 {
    puntos.min(TOPE_DIARIO_LECTURA.saturating_sub(ganado_hoy))
}

/// Día de juego: el día empieza a la `hora_inicio` local (por defecto, las 4:00),
/// para que una sesión de madrugada cuente como la noche anterior.
pub fn dia_de_juego(minutos_locales: i64, hora_inicio: u8) -> i64 {
    (minutos_locales - hora_inicio as i64 * 60).div_euclid(1440)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use Origen::*;
    use Resultado::*;
    use TipoReto::*;

    #[test]
    fn camino_al_dominio_del_temario_sigue_valiendo() {
        let mut c = EstadoConcepto::nuevo("C05.4");
        c.registrar(Limpio, Compila, 0, Historia);
        c.registrar(Limpio, PredecirSalida, 1, Repaso);
        c.registrar(Limpio, Compila, 4, Repaso);
        assert!(!c.dominado());
        c.registrar(Limpio, ArreglarError, 11, Repaso);
        assert!(c.dominado());
        assert_eq!((c.caja, c.proximo_repaso), (4, 27));
        assert_eq!(c.talla(), Talla::Pulida);
    }

    #[test]
    fn el_mismo_dia_se_llega_como_mucho_a_la_caja_2() {
        let mut c = EstadoConcepto::nuevo("C01.4");
        for _ in 0..4 {
            c.registrar(Limpio, Compila, 0, Historia);
        }
        assert_eq!((c.caja, c.proximo_repaso), (2, 3));
    }

    #[test]
    fn caida_amortiguada_desde_dominado() {
        let mut c = EstadoConcepto::nuevo("C06.3");
        c.registrar(Limpio, Compila, 0, Historia);
        c.registrar(Limpio, Senalar, 1, Repaso);
        c.registrar(Limpio, Compila, 4, Repaso);
        c.registrar(Limpio, Compila, 11, Repaso);
        assert!(c.dominado());
        c.registrar(Fallo, Compila, 30, Repaso);
        assert_eq!((c.caja, c.proximo_repaso), (2, 30));
        assert!(c.pulida_alguna_vez);
        assert_eq!(c.talla(), Talla::Tallada(2));
    }

    #[test]
    fn no_lo_se_baja_una_y_un_fallo_vuelve_a_la_caja_1() {
        let mut c = EstadoConcepto::nuevo("C06.4");
        for dia in [0, 1, 4] {
            c.registrar(Limpio, Compila, dia, Repaso);
        }
        assert_eq!(c.caja, 3);
        // K86: «No lo sé todavía» es mejor que un fallo: de la 3 a la 2 y repaso mañana.
        c.registrar(NoLoSe, Compila, 11, Repaso);
        assert_eq!((c.caja, c.proximo_repaso), (2, 12));
        c.registrar(Fallo, Compila, 11, Repaso);
        assert_eq!(c.caja, 1);
        assert!(c.necesita_refuerzo());
    }

    #[test]
    fn acertar_la_variante_tras_fallar_no_sube() {
        let mut c = EstadoConcepto::nuevo("C05.6");
        c.registrar(Fallo, Compila, 2, Historia);
        c.registrar(TrasFallo, Compila, 2, Historia);
        assert_eq!((c.caja, c.proximo_repaso), (1, 3));
        assert_eq!(c.talla(), Talla::Tallada(1));
    }

    #[test]
    fn practicar_lo_que_no_toca_no_sube_y_un_fallo_adelanta() {
        let mut c = EstadoConcepto::nuevo("C07.4");
        c.registrar(Limpio, Compila, 0, Historia);
        c.registrar(Limpio, Compila, 0, Historia);
        assert_eq!((c.caja, c.proximo_repaso), (2, 3));
        c.registrar(Limpio, Traza, 1, Practica);
        assert_eq!(c.caja, 2);
        c.registrar(Fallo, Traza, 1, Practica);
        assert_eq!((c.caja, c.proximo_repaso), (2, 2));
    }

    #[test]
    fn un_fallo_no_baja_la_secundaria_pero_la_trae_manana() {
        let mut c = EstadoConcepto::nuevo("C00.8");
        c.registrar_secundaria(Limpio, Compila, 0, Historia);
        c.registrar_secundaria(Limpio, Compila, 0, Historia);
        c.registrar_secundaria(Limpio, PredecirSalida, 1, Repaso);
        assert_eq!((c.caja, c.proximo_repaso), (3, 8));
        c.registrar_secundaria(Fallo, PredecirSalida, 2, Historia);
        assert_eq!((c.caja, c.proximo_repaso), (3, 3));
    }

    #[test]
    fn el_contrarreloj_no_toca_la_caja() {
        let mut c = EstadoConcepto::nuevo("C04.6");
        c.registrar(Limpio, Compila, 0, Historia);
        c.registrar(Limpio, Compila, 0, Historia);
        let antes = c.caja;
        c.registrar(Limpio, Compila, 1, Contrarreloj);
        c.registrar(Fallo, Compila, 1, Contrarreloj);
        assert_eq!(c.caja, antes);
        assert_eq!(c.proximo_repaso, 2);
    }

    #[test]
    fn el_oxido_crece_con_el_retraso_y_no_baja_la_caja() {
        let mut c = EstadoConcepto::nuevo("C11.2");
        c.registrar(Limpio, Compila, 0, Historia);
        c.registrar(Limpio, Compila, 1, Repaso); // caja 2, repaso el día 4
        assert_eq!(c.proximo_repaso, 4);
        assert_eq!(c.oxido(4), Oxido::Ninguno);
        assert_eq!(c.oxido(5), Oxido::Leve);
        assert_eq!(c.oxido(7), Oxido::Leve);
        assert_eq!(c.oxido(8), Oxido::Medio);
        assert_eq!(c.oxido(11), Oxido::Fuerte);
        assert_eq!(c.oxido(400), Oxido::Fuerte);
        assert_eq!(c.caja, 2);
    }

    #[test]
    fn el_repaso_empieza_por_lo_mas_fragil() {
        let mut a = EstadoConcepto::nuevo("A");
        a.registrar(Limpio, Compila, 0, Historia); // caja 1
        let mut b = EstadoConcepto::nuevo("B");
        b.registrar(Limpio, Compila, 0, Historia);
        b.registrar(Limpio, Compila, 0, Historia); // caja 2
        let c = EstadoConcepto::nuevo("C");
        assert_eq!(conceptos_del_dia(&[b, a, c], 10, 8), vec!["A", "B"]);
    }

    // Botín con base 100 para leer los porcentajes directamente.
    fn con_fallo() -> u32 {
        let mut r = Rueda::nueva();
        r.tras_fallo();
        r.botin(100, Dificultad::Oficial, 0, false)
    }
    fn con_no_lo_se() -> u32 {
        let mut r = Rueda::nueva();
        r.tras_no_lo_se();
        r.botin(100, Dificultad::Oficial, 0, false)
    }
    /// Esperanza de botín respondiendo con probabilidad `p` de acertar
    /// (suponiendo, a favor de quien adivina, que la variante la acierta).
    fn esperanza(p: f64) -> f64 {
        p * 100.0 + (1.0 - p) * con_fallo() as f64
    }

    #[test]
    fn los_porcentajes_de_la_rueda() {
        assert_eq!(Rueda::nueva().botin(100, Dificultad::Oficial, 0, false), 100);
        assert_eq!(con_fallo(), 40);
        assert_eq!(con_no_lo_se(), 60);
        let mut r = Rueda::nueva();
        r.tras_fallo();
        r.tras_fallo();
        r.tras_fallo();
        assert_eq!(r.factor, 10);
        assert_eq!(Rueda::nueva().botin(100, Dificultad::Oficial, 1, false), 75);
        assert_eq!(Rueda::nueva().botin(100, Dificultad::Aprendiz, 1, false), 100);
        assert_eq!(Rueda::nueva().botin(100, Dificultad::Maestro, 0, false), 150);
        assert_eq!(Rueda::nueva().botin(100, Dificultad::Oficial, 0, true), 50);
    }

    #[test]
    fn adivinar_entre_cuatro_no_compensa() {
        assert!(esperanza(0.25) < con_no_lo_se() as f64); // 55 < 60
    }

    #[test]
    fn saber_algo_si_compensa() {
        assert!(esperanza(0.40) > con_no_lo_se() as f64); // 64 > 60
    }

    #[test]
    fn una_pregunta_binaria_suelta_si_compensaria_adivinar() {
        // Por eso «¿Compila?» siempre tiene un segundo paso.
        assert!(esperanza(0.5) > con_no_lo_se() as f64); // 70 > 60
    }

    #[test]
    fn compila_en_dos_pasos_no_compensa_adivinar() {
        let ambos = 0.5 / 3.0; // sí/no bien y motivo bien (3 motivos)
        let casi = 0.5 * 2.0 / 3.0; // sí/no bien, motivo mal: sin piloto, variante al 60 %
        let mal = 0.5;
        let ev = ambos * 100.0 + casi * con_no_lo_se() as f64 + mal * con_fallo() as f64;
        assert!(ev < con_no_lo_se() as f64); // 56,7 < 60
    }

    #[test]
    fn la_pregunta_del_porque_abarata_adivinar() {
        // Opción múltiple de 4; el porqué sale en 1 de cada 3 ruedas y tiene 3 motivos.
        let dudas = Rueda::nueva().botin(100, Dificultad::Oficial, 0, true) as f64;
        let si_acierta = (2.0 / 3.0) * 100.0 + (1.0 / 3.0) * ((1.0 / 3.0) * 100.0 + (2.0 / 3.0) * dudas);
        let ev = 0.25 * si_acierta + 0.75 * con_fallo() as f64;
        assert!(ev < 53.0);
    }

    #[test]
    fn rangos_y_estrellas() {
        assert_eq!(rango(0, false), 1);
        assert_eq!(rango(149, false), 1);
        assert_eq!(rango(150, false), 2);
        assert_eq!(rango(12_499, false), 10);
        assert_eq!(rango(12_500, false), 11);
        assert_eq!(rango(50_000, false), 11);
        assert_eq!(rango(9_000, true), 12);
        assert_eq!(estrellas(24_000, true), 2);
        assert_eq!(estrellas(24_000, false), 0);
    }

    #[test]
    fn la_lectura_tiene_tope_diario() {
        assert_eq!(oficio_por_lectura(0, 3), 3);
        assert_eq!(oficio_por_lectura(59, 3), 1);
        assert_eq!(oficio_por_lectura(60, 3), 0);
    }

    #[test]
    fn la_madrugada_cuenta_como_la_noche_anterior() {
        let dia_3_a_las_0359 = 3 * 1440 + 3 * 60 + 59;
        let dia_3_a_las_0400 = 3 * 1440 + 4 * 60;
        assert_eq!(dia_de_juego(dia_3_a_las_0359, 4), 2);
        assert_eq!(dia_de_juego(dia_3_a_las_0400, 4), 3);
    }

    #[test]
    fn prima_por_alarmas() {
        assert_eq!((prima_caja(0), prima_caja(1), prima_caja(2), prima_caja(3)), (25, 10, 0, 0));
    }
}
```
