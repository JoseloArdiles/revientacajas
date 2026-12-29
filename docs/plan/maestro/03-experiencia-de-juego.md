# 3. Experiencia de juego: bucles, progreso, logros y ajustes

Este capítulo cuenta cómo se juega Revientacajas: qué haces en cada minuto, en cada sesión y a lo
largo de semanas; qué pasa cuando aciertas y cuando fallas; cómo se gana y se gasta el botín; cómo
subes de rango; cómo el llavero recuerda lo que has aprendido y te pide repasarlo; qué barras te
dicen cómo vas; el catálogo completo de las 118 insignias (los logros del juego) y el de los
ajustes, con el modo noche, el modo día y los dos modos automáticos.

Todas las cifras son las del canon (`plan/canon.md`, apartado d), que manda sobre las secciones de
detalle. Marcas que verás:

| Marca | Qué quiere decir |
|---|---|
| [estimación] | Cifra de partida. Se recalibra con tus sesiones de prueba como principiante y, tras publicar, con los datos de uso (7.6.8). |
| [propuesta] | La añade este capítulo para cerrar un hueco. Conviene confirmarla. |
| [U18], [U16]... | Depende de una decisión pendiente del usuario (canon, apartado f). |
| [usuario U03], [usuario U04], [usuario U05] | Decisión que el usuario ya tomó el 16-12-2026 (7.12.3 y `plan/decisiones.md`). |

Una idea atraviesa todo el capítulo: **fallar cuesta botín, nunca progreso**. Ninguna regla de las
que siguen borra una rueda alineada, una llave, un rango, un pestillo o una insignia.

---

## 3.1 Las palabras del juego y las tres medidas

### 3.1.1 Vocabulario mínimo

El juego usa palabras del mundo de Herrumbre (la ciudad portuaria inventada donde ocurre todo) en
lugar de palabras de videojuego o de examen. Estas son las que más salen en este capítulo.

| Palabra | Qué es en el juego | Qué es por debajo |
|---|---|---|
| **Rueda** | Un reto. Al acertar, su muesca se alinea: «Rueda 3 de 5». | Una pregunta sobre Rust. |
| **Caja** | Grupo de 4 a 6 ruedas que se abren seguidas. Tipos: hucha, caja fuerte, caja blindada (opcional) y caja del distrito. | Una sesión corta, de 6 a 12 minutos. |
| **Distrito** o **parada** | Un lugar de la Línea 1 del tranvía, de la parada 0 a la 15, más el Banco Central (★). | Un capítulo del temario. |
| **Caja del distrito** | La última caja de cada distrito. En la web se monta; en escritorio se escribe código real. | El examen final del capítulo. |
| **Pestillo** | Uno de los 15 cierres de la cámara del Banco Central. Se retira al abrir la caja del distrito. | Un distrito terminado. |
| **Variante** | Otra versión de un reto sobre el mismo concepto. Tras un fallo, la rueda vuelve con otra variante, nunca con la misma pregunta. | Un archivo de reto del banco de contenido. |
| **Piloto** y **alarma general** | Cada fallo enciende un piloto rojo. Hay 3 por caja; con el tercero salta la alarma general. | Un contador de errores que solo cuesta botín. |
| **Botín**, **bolsa** y **monedero** | Las monedas del juego. La bolsa es lo ganado en la caja en curso; pasa al monedero al abrirla. | Recompensa por precisión. |
| **Oficio** y **rango** | Puntos por esforzarte en aprender. Nunca bajan. Dan uno de los 12 rangos. | Experiencia del jugador. |
| **Llave** y **llavero** | Una llave por concepto de Rust (148 en total), colgadas en 16 aros. Su **talla** dice cuánto lo dominas; su **óxido**, que toca repasarlo. | Dominio por concepto y repaso espaciado. |
| **Insignia**, **estuche** y **metal** | Un logro. Se clava en el estuche con fecha y lugar. Su metal (hierro, latón, plata o pan de oro) dice qué premia. | Logros. |
| **El Escribano** y su **ficha** | El autómata que lee tu código antes de dejar moverse la cerradura. Es el compilador de Rust, `rustc`. Su ficha explica cada error real. | Mensajes de error del compilador. |
| **Lámina** y **manivela** | Explicación visual paso a paso de lo que hace el código. La manivela son sus controles: Al principio, Paso atrás, Paso adelante, Hasta el final. | Visualización de memoria, préstamos y tipos. |
| **El Tuerto** y sus **pistas** | El vendedor del mercado negro. Vende tres maneras de mirar: estetoscopio, rayos X y chuleta. | Ayudas graduadas. |
| **Núcleo** | La parte del juego escrita en Rust que decide si una respuesta es correcta, cuánto botín das y qué toca repasar. Se ejecuta en el navegador gracias a WebAssembly (WASM), un formato que permite usar Rust dentro de una página web. | `crates/nucleo`. |

Tres palabras quedan prohibidas en los textos del juego porque transmiten lo contrario de lo que
se quiere enseñar: «vidas», «racha» y «¡Fallaste!». En su lugar se dice «pilotos», «noches
trabajadas» y «Esta vez no» (canon, tabla b.10).

### 3.1.2 Tres medidas que no se mezclan

Cada rueda alineada alimenta a la vez tres medidas distintas. Ninguna se compra con otra.

```mermaid
flowchart LR
  R["Una rueda alineada"] --> B["Botín<br/>premia la precisión<br/>se gasta en cosméticos"]
  R --> O["Oficio<br/>premia el esfuerzo<br/>nunca baja y da el rango"]
  R --> D["Dominio<br/>la llave del concepto<br/>dice qué repasar"]
```

| Medida | Qué premia | Unidad | ¿Puede bajar? | Para qué sirve | Dónde se ve |
|---|---|---|---|---|---|
| **Botín** | La precisión: acertar al primer intento, sin pistas y sin alarmas | Monedas | Solo al gastarlo, y la bolsa de una caja con la alarma general | Cosméticos, obras de la ciudad y el silenciador | Barra superior, mercado, resumen de la caja |
| **Oficio** | El esfuerzo por aprender: alinear ruedas con o sin ayuda, leer fichas, usar la manivela, repasar | Puntos de oficio | **Nunca** | Rango, títulos, cosméticos de rango | Portada, expediente, resumen de la caja |
| **Dominio** | Lo que recuerdas de verdad de cada concepto | Llaves (talla y óxido) | La caja de repaso puede bajar, porque es una medida honesta; la marca «estuvo pulida», nunca | Saber qué repasar, insignias de maestría, pestillos dorados | Llavero, plano, Cuaderno |

Así, quien usa muchas pistas no se siente castigado (su oficio sube igual), quien acierta mucho
tiene un premio visible (más botín) y el llavero dice la verdad sobre lo aprendido.

**Lo que nunca se pierde, pase lo que pase:** ruedas alineadas, monedas del monedero, llaves,
rango, oficio, pestillos e insignias.

[Detalle: las tres medidas](plan/secciones/sistemas-de-juego.md#41-tres-medidas-que-no-se-mezclan)

---

## 3.2 Los bucles de juego

Un bucle de juego es lo que se repite: una acción, su resultado y las ganas de hacer la siguiente.
Revientacajas tiene tres, encajados uno dentro de otro: la rueda (minutos), la caja y el distrito
(una sesión) y la ciudad (semanas).

### 3.2.1 Momento a momento: una rueda (de 40 segundos a 3 minutos)

Lees un trozo de código en la ventanilla de la cerradura, decides y pruebas tu combinación. El
Escribano lo lee y la rueda encaja o se enciende un piloto. En los dos casos hay explicación.

```mermaid
flowchart TD
  L["Leer el código en la ventanilla<br/>(la lámina se ve si la dificultad la da)"] --> D{"¿Lo tengo claro?"}
  D -- "no del todo" --> PI["Pedir pista al Tuerto<br/>estetoscopio, rayos X o chuleta<br/>(se queda parte del botín de esta rueda)"]
  PI --> D
  D -- "no lo sé" --> NS["No lo sé todavía<br/>sin piloto"]
  D -- "sí o creo que sí" --> S["Marcar la seguridad (opcional)<br/>y girar el dial hasta una opción"]
  S --> PC["Probar combinación"]
  PC --> EV{"El Escribano lee"}
  EV -- "acierto" --> Q{"¿Toca la pregunta<br/>del porqué?"}
  Q -- "no" --> OK["La rueda encaja: clic<br/>botín a la bolsa"]
  Q -- "sí, y acierta" --> OK
  Q -- "sí, y falla" --> OKD["Encaja con dudas<br/>mitad de botín"]
  EV -- "casi: primer paso bien" --> CA["Sin piloto<br/>se explica el motivo"]
  EV -- "fallo" --> AL["Piloto rojo<br/>ficha del Escribano o parte de la inspectora<br/>«Tu respuesta»: por qué tentaba"]
  OK --> X["Explicación breve siempre<br/>(la lámina, a un clic)"]
  OKD --> X
  NS --> XP["Explicación completa<br/>y lámina con manivela"]
  CA --> XP
  AL --> XP
  XP --> V["La rueda vuelve con otra variante<br/>después de 2 ruedas"]
  X --> N["Siguiente rueda"]
  V --> N
```

**Tiempos objetivo por rueda** [estimación]. N1, N2 y N3 son los tres niveles de un reto:
reconocer, aplicar y analizar.

| Fase | N1 | N2 | N3 |
|---|---|---|---|
| Leer y pensar | 20 a 40 s | 40 a 90 s | 60 a 150 s |
| Responder (dial, hueco, ordenar) | 5 a 10 s | 10 a 30 s | 20 a 60 s |
| Leer el resultado tras acertar | 5 a 15 s | 10 a 20 s | 10 a 30 s |
| Leer la ficha y la lámina tras fallar | 40 a 90 s | 60 a 120 s | 90 a 180 s |

**Estados de una rueda.** Una rueda fallada no se pierde: espera su turno y vuelve con otro código.

```mermaid
stateDiagram-v2
  [*] --> PorJugar
  PorJugar --> Actual: le toca el turno
  Actual --> Alineada: acierto (con o sin pistas, con o sin dudas)
  Actual --> EnEspera: fallo, «casi» o «No lo sé todavía»
  EnEspera --> Actual: pasan 2 ruedas y vuelve con otra variante
  Alineada --> [*]
  note right of EnEspera
    Muesca roja en la rueda y el texto
    «Vuelve después de la rueda 5».
    El botín de la rueda baja (apartado 3.5).
  end note
```

### 3.2.2 La sesión: una caja y un distrito (de 15 a 45 minutos)

Una sesión típica son **2 o 3 cajas**, unos 25 minutos, con un repaso corto al principio si hay
llaves que lo piden. Cada caja termina en un **punto de parada natural**: el resumen ofrece seguir
o volver al plano con el mismo peso visual y sin cuenta atrás.

**Anatomía de un distrito.** Primero, el plan del Jefe: una mini-lección de 5 a 8 minutos con
preguntas cortas. Después, tres cajas obligatorias de dificultad creciente, una caja blindada
opcional y la caja del distrito, que retira el pestillo.

```mermaid
flowchart LR
  B["El plan del Jefe<br/>5 a 8 min y 2 preguntas<br/>«sin chuleta» al final"] --> H["Caja 1 de 4: hucha<br/>4 ruedas, N1 60 % y N2 40 %"]
  H --> F1["Caja 2 de 4: caja fuerte<br/>5 ruedas, N1 20, N2 60 y N3 20 %"]
  F1 --> F2["Caja 3 de 4: caja fuerte<br/>5 ruedas, N2 50 y N3 50 %"]
  F2 --> R{"¿Todas las llaves del distrito<br/>en la caja de Leitner 2 o más?"}
  R -- "sí" --> J["Caja 4 de 4: caja del distrito<br/>web: montaje; escritorio: código real"]
  R -- "todavía no" --> E["Revisión del Jefe<br/>ensayo corto sin alarmas<br/>(nunca bloquea)"]
  E --> J
  F2 -.-> C["Caja blindada (opcional)<br/>6 ruedas, N2 30 y N3 70 %<br/>más botín"]
  C -.-> R
  J --> P["Apertura completa (2,6 s)<br/>pestillo retirado<br/>insignia del distrito"]
```

- **El orden de las cajas es fijo:** cada una abre la siguiente (la curva va de reconocer a
  analizar). Las cajas ya abiertas se repiten cuando se quiera, con un 25 % del botín.
- **El contador cuenta la caja del distrito**, porque sin ella no hay pestillo: «Caja 2 de 4». La
  caja blindada va aparte: «Caja blindada: sin abrir». En el Archivo Municipal (parada 6), que tiene
  dos salas, se cuenta por sala: «Ventanillas de consulta: caja 2 de 4». En el prólogo, la
  taquilla de la estación es la caja 1: «Caja 1 de 4: La taquilla de la estación», «Hucha 2 de 4»,
  «Hucha 3 de 4» y «Caja del distrito 4 de 4: La prueba de la banda» (K103) [usuario FP12]
  [usuario FP13].
- **La revisión del Jefe nunca bloquea.** Si alguna llave del distrito está floja (en la caja de
  Leitner 0 o 1, ver 3.7), el Jefe propone un ensayo de 2 ruedas por llave floja, sin alarmas ni
  botín. Al terminarlo, la caja del distrito se abre aciertes o no. Se puede saltar con «Ir a la
  caja del distrito igualmente».
- **La caja blindada** es para quien quiere más práctica difícil antes de la caja del distrito. En
  el plano aparece como una muesca discontinua del anillo de la parada. La tienen 12 distritos.

**Una sesión de principio a fin:**

```mermaid
flowchart TD
  A["Abrir el juego<br/>portada: «Seguir el golpe»"] --> R{"¿Hay llaves que piden repaso?"}
  R -- "sí" --> RO["Aviso tranquilo en la portada:<br/>«3 llaves piden repaso. Unos 4 minutos.»<br/>Repasar ahora / Seguir el golpe"]
  R -- "no" --> PL
  RO --> PL["Plano de la Línea 1"]
  PL --> BR{"¿Distrito nuevo?"}
  BR -- "sí" --> BF["El plan del Jefe"]
  BR -- "no" --> CJ
  BF --> CJ["Caja: de 4 a 6 ruedas"]
  CJ --> AP["Girar la manivela: la apertura<br/>(corta en las cajas normales)"]
  AP --> FR["Resumen de la caja"]
  FR --> DEC{"¿Seguir?"}
  DEC -- "Siguiente caja" --> CJ
  DEC -- "Volver al plano" --> PL
  FR -. "tras 60 min de juego" .-> PA["Sugerencia de pausa, una vez:<br/>«Buen momento para descansar:<br/>todo queda guardado»"]
```

**El resumen de la caja** (pantalla P14) nombra cada medida por separado. El esquema es una muestra
[muestra]: la composición y los textos definitivos están en la ficha de P14 (4.8.1).

```
╭─ Caja abierta ──────────────────────────────────────────────────────────────╮
│  El Puerto. Caja fuerte 2 de 4                                               │
│                                                                              │
│  Ruedas        5 de 5, 4 al primer intento                                   │
│  Alarmas       1 (rueda 3: mover un String)                                  │
│  Botín         66 monedas y una prima de 6 (+10 %)               total 72    │
│  Oficio        +73                    Faltan 850 para Oído de estetoscopio   │
│                                                                              │
│  Llaves de esta caja                                                         │
│    Mover al asignar        tallada, 2 dientes                                │
│    Copy y fotocopias       tallada, 1 diente         repaso mañana           │
│    Clonar                  tallada, 2 dientes                                │
│                                                                              │
│  Lo que te costó: mover un String. Lo repasarás mañana con otro código.      │
│                                                                              │
│        [ Siguiente caja ]          [ Volver al plano ]                       │
╰──────────────────────────────────────────────────────────────────────────────╯
```

La cuenta del ejemplo: cuatro ruedas de caja fuerte al primer intento (4 × 15 = 60) y una que
volvió tras un fallo (15 × 40 % = 6) suman 66; con una alarma, la prima es del 10 %. El oficio
suma 5 ruedas (50), abrir la caja (20) y leer entera una ficha (3).

**Reglas de la sesión:**

- **Salir a mitad de una caja no cuesta nada.** Se conservan las ruedas alineadas y la bolsa; al
  volver, la caja sigue donde estaba: «Esta caja te esperará como la dejaste». No se pide
  confirmación, salvo si hay una combinación elegida y sin probar.
- **Se guarda tras cada rueda.** Cerrar la pestaña o apagar el equipo no pierde nada.
- **Primera sesión:** alias, forma de nombrarte (neutra por defecto), dificultad con una frase de
  explicación cada una y vista previa del modo de color. Después, el prólogo. Menos de 2 minutos.
  La pregunta de los datos de uso no llega aquí: sale una sola vez por partida, en el plano y
  después del prólogo, con «Compartir datos de uso» y «Ahora no» igual de visibles (4.11.8)
  [usuario U04].
- **Sugerencia de pausa:** como mucho una por sesión; no bloquea y se puede apagar.

### 3.2.3 La meta: la ciudad, el llavero, las insignias y el Banco Central (semanas)

```mermaid
flowchart LR
  subgraph DIA["Cada día (opcional, de 5 a 15 min)"]
    TN["El trabajito de la noche<br/>(repaso de llaves)"]
    GD["Golpe del día<br/>(5 ruedas mezcladas, un sello)"]
  end
  subgraph HIS["Historia (unas 31 h)"]
    DI["Paradas 0 a 15"] --> PE["15 pestillos retirados"]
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
  BC --> NL["Noches libres<br/>(repaso, golpe del día,<br/>práctica, taller)"]
```

**Qué hace volver sin manipular:** la historia (¿qué hay en el Banco?), ver cómo se pulen las
llaves, la ciudad que se ilumina distrito a distrito, la curiosidad por la siguiente lámina y un
aviso tranquilo de llaves que piden repaso, siempre **dentro** del juego.

**Qué no se usa nunca:** rachas, notificaciones insistentes, ofertas por tiempo limitado, cajas de
botín aleatorias, comparación con otras personas y castigo por ausencia.

### 3.2.4 Cómo encajan los bucles

| Bucle | Duración | Lo que decide el jugador | Lo que se lleva | Lo que lo cierra |
|---|---|---|---|---|
| Rueda | De 40 s a 3 min | Qué responder, si pedir pista, si admitir que no lo sabe | Una explicación siempre; botín; oficio | El clic de la rueda o la ficha |
| Caja | De 6 a 12 min | Seguir o parar; poner el silenciador | Llaves talladas; prima de la caja | La apertura corta y el resumen |
| Distrito | De 1 a 2,5 h | Caja blindada sí o no, prueba de acceso | Pestillo, insignia, trofeo | La apertura completa |
| Día | De 5 a 45 min | Repasar, golpe del día, seguir la historia | Llaves desoxidadas, sello | «Noche libre» o el resumen del repaso |
| Meta | Semanas | Qué distrito, qué cosmético, qué modo | Rango, llavero pulido, ciudad | El Banco Central y, después, las noches libres |

[Detalle: los tres bucles](plan/secciones/sistemas-de-juego.md#2-los-tres-bucles)

---

## 3.3 La cerradura: cómo se juega una rueda

La cerradura es la pantalla de reto (P08). Es de cristal: a la izquierda el código, a la derecha la
lámina que lo explica, abajo el dial con las opciones y las ruedas de la caja.

### 3.3.1 Ruedas, ranuras y variantes

- **Ranura.** En el contenido, cada caja declara sus ranuras: el concepto principal, el nivel (N1,
  N2 o N3) y al menos dos variantes. Una variante es un reto completo del banco. Hay 298 ranuras
  (226 de cajas obligatorias y 72 de cajas blindadas) y 557 retos.
- **Rueda.** Lo que ve el jugador: una ranura con la variante elegida esta vez. La elige el núcleo
  con la **semilla** de la partida (un número que fija el azar): dos partidas con la misma semilla y
  las mismas respuestas ven lo mismo, así se puede reproducir un problema de diseño.
- **Orden.** Las ruedas se juegan en orden. Una rueda fallada pasa a la cola con **dos ruedas por
  delante** (o al final, si quedan menos). Si era la última, la variante sale justo después de la
  explicación, tras un ejemplo resuelto, para dejar un poco de espacio entre ver la respuesta y
  volver a responder.
- **Variante tras un fallo.** Nunca la misma pregunta. Preferencia: mismo concepto, **tipo de reto
  distinto** y código distinto. Si no queda ninguna sin ver, la menos reciente, con las opciones
  barajadas y, si es una plantilla, con nombres o valores nuevos.
- **Opciones barajadas** siempre: la posición de la respuesta correcta no enseña nada.
- **Ruedas intercaladas.** Desde la parada 6, 1 o 2 ruedas de cada caja (alrededor del 30 %) son de
  llaves de paradas anteriores, con una etiqueta de origen («Del Puerto») para que no parezcan
  fuera de sitio. Mezclar conceptos ayuda a recordarlos y a distinguirlos.

### 3.3.2 La caja en pantalla

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ placa de latón ─────────────╮                    Bolsa 54     Monedas 340     Pausa │
│ │ El Puerto                   │                    Alarmas  ●  ○  ○  (1 de 3)         │
│ │ Caja fuerte, caja 2 de 4    │                                       Cuaderno       │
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
│  Ruedas alineadas: 2 de 5. La rueda 3 vuelve después de la rueda 5.                   │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Bolsa:** botín ganado en esta caja que aún no está en el monedero. Pasa al monedero al girar la
  manivela; en la apertura las monedas «cuentan hacia arriba».
- **Ruedas:** `◉` alineada, `◍` en espera (muesca roja: vuelve más tarde), `○` por jugar. Siempre
  con su texto: «Ruedas alineadas: 2 de 5».
- **Alarmas:** tres pilotos con forma propia y texto («Alarmas: 1 de 3»).
- **«¿Compila?» en dos pasos:** tras elegir sí o no, la misma zona pregunta el motivo (o la salida,
  si compila). El dial apunta siempre a la opción elegida.

![La cerradura tras un fallo, de noche (maqueta)](plan/maquetas/capturas/reto-fallo-noche.png)

*La cerradura tras un fallo, de noche, en la maqueta de alta fidelidad: código con la línea del
error marcada, dial, ruedas («Ruedas alineadas: 1 de 4»), pilotos («Alarmas: 1 de 3») y la ficha
del Escribano a la derecha. Dos textos de la maqueta cambian con el canon: «Volver a intentarlo»
pasa a «Siguiente rueda» (con la línea «Esta rueda volverá después de la rueda 4 con otro
código») y «Guardar y volver al plano» pasa a «Volver al plano».*

### 3.3.3 Alarmas

Las alarmas son la tensión del golpe, pero **solo tocan el botín**. Nada se reinicia.

| Alarmas en la caja | Pilotos | Sonido (cajas normales / caja del distrito) | Prima al abrir la caja (Oficial) | Bolsa | Qué más pasa |
|---|---|---|---|---|---|
| 0 | Apagados | Ninguno | **+25 %** | Intacta | Opta a la insignia «Manos limpias» si además no hubo pistas |
| 1 | 1 rojo | Campanilla de recepción / timbre corto | **+10 %** | Intacta | Nada más |
| 2 | 2 rojos | Campanilla / timbre | 0 % | Intacta | Si los dos fallos son del mismo concepto, llega el refuerzo de Reme (3.4.5) |
| 3 | 3 rojos: **alarma general** | Campanilla doble / timbre largo (desactivable) | 0 % | **Se cae la mitad, una sola vez** | Reme propone «Bajar una marcha» |
| 4 o más | Siguen 3 | Campanilla suave | 0 % | No se cae más | Nunca se castiga dos veces |

**Qué enciende un piloto:** solo una respuesta incorrecta en un reto cerrado (los tipos T01 a T12:
elegir, ordenar, rellenar...). **Qué no lo enciende nunca:** «No lo sé todavía», el «casi» de los
retos de dos pasos, fallar la pregunta del porqué, pedir pistas, un error de compilación o una
prueba que falla en el taller, ni el tiempo que tardes en pensar.

**Dónde hay alarmas:**

| Lugar | Pilotos | Alarma general | Por qué |
|---|---|---|---|
| Cajas de la historia | Sí | Sí | Es el golpe |
| Caja del distrito en modo montaje (web) | Sí | Sí | Timbre largo, desactivable en Ajustes |
| Caja del distrito en modo escritura (escritorio) | No | No | Compilar y fallar es la práctica normal de programar |
| Revisión del Jefe, prueba y examen de acceso | No | No | Son diagnóstico |
| El trabajito de la noche (repaso) | **No** | No | Recordar con poca presión rinde más; fallar el repaso es información |
| Golpe del día | Sí | No | La bolsa nunca se cae |
| La mesa de trabajo (práctica), láminas del Cuaderno | No | No | Es entrenamiento |
| La ronda del sereno (contrarreloj) | No | No | La presión ya la pone el tiempo |

**Según la dificultad:** en **Aprendiz** los pilotos se encienden (es información) pero no cuestan
nada: la prima es siempre del 25 % y la bolsa no se cae. En **Maestro** solo hay prima con 0
alarmas. El **silenciador** (3.4.6) evita un piloto.

**Bajar una marcha.** Tras la alarma general, Reme ofrece: «¿Bajamos una marcha? El resto de la
caja sin alarmas y con ruedas más guiadas.» Si aceptas, no se encienden más pilotos, las variantes
que quedan son de nivel N1 o N2 y su botín va al 50 %. Las llaves se registran igual: el dominio
no depende de la marcha. Se puede rechazar sin consecuencias.

### 3.3.4 Fallar sin perder progreso

Lo que pasa al fallar sigue siempre el mismo orden. Es el pilar «Fallar enseña»: el núcleo emite
siempre la explicación, haya o no alarma.

1. **Al instante (300 ms como mucho):** el piloto rojo late dos veces (500 ms por latido), suena el
   carro de la máquina de escribir y la música baja 4 segundos. Sin sacudidas de pantalla ni
   destellos.
2. **La explicación** aparece en la columna de la lámina, sin tapar el código. Quién explica
   depende de qué falló:

   | Qué falló | Quién lo explica | Qué se ve |
   |---|---|---|
   | Dijiste que compila y no compila | **El Escribano** | Ficha con el artículo (por ejemplo, `E0382`), líneas marcadas, «Cómo arreglarlo» y el mensaje original de `rustc` (desplegado y anotado en las 10 primeras fichas del juego; después, según el ajuste) |
   | El programa entra en pánico al ejecutar (se detiene por un fallo) | **La inspectora Montero** | Cono de linterna sobre la línea, el mensaje real del pánico y la lámina del estado en ese instante |
   | Predijiste una salida distinta | **Reme** | Salida real y la tuya lado a lado, con las diferencias marcadas con forma y color; ejecución paso a paso |
   | Elegiste mal un tipo, una firma, una línea o un patrón | **Reme** (y el Escribano si hay un error asociado) | Una frase por elección y la lámina |

3. **«Tu respuesta»:** por qué tentaba la opción elegida. Cada opción incorrecta está escrita a
   partir de un malentendido real. Si eliges dos veces el mismo malentendido, se anota en el
   Cuaderno como «idea a revisar» y se programa un reto de contraste.
4. **Reme**, solo las tres primeras veces de cada concepto o tras dos fallos seguidos, normaliza el
   error con una frase («Esto le cuesta a todo el mundo»).
5. **Botones:** «Ver la lámina paso a paso» (principal si aún no la has abierto) y «Siguiente
   rueda». Debajo: «Esta rueda volverá después de la rueda 5 con otro código». Si era la última
   rueda de la caja: «Volver a intentarlo».
6. **Lo que se registra:** el concepto anota el fallo en el llavero (3.7), el malentendido suma uno
   y las lecturas cuentan cuando la ficha se lee entera.
7. **Lo que no se pierde nunca:** ruedas ya alineadas, monedas del monedero, llaves, rango, oficio,
   pestillos e insignias. La bolsa solo se reduce con la alarma general.

### 3.3.5 «No lo sé todavía», «casi» y la seguridad

- **«No lo sé todavía»** está siempre visible junto a «Probar combinación» (tecla `N`). Abre la
  explicación completa **sin piloto**. La rueda vuelve después con otra variante que vale el 60 %
  del botín. Para el llavero es **mejor que un fallo**: la llave no sube, baja como mucho un
  escalón (solo desde la caja de Leitner 3) y vuelve mañana; un fallo la manda a la caja 1. Así
  decir la verdad nunca sale peor que adivinar, tampoco en el llavero **[canon K86]**. Al pulsarlo,
  Reme dice: «Mejor decirlo que adivinar. Vamos a mirarlo juntos.» Nunca «Te has rendido».
- **«Casi»** sale en los retos de dos pasos («¿Compila?» y algunos de leer la ficha o señalar):
  primer paso bien y segundo mal. Sin piloto; se explica el motivo; la variante vuelve al 60 %. Para
  el llavero es un fallo, porque lo que se evalúa es el porqué. Texto: «Casi. Has visto que no
  compila, pero el motivo es otro: ...».
- **La seguridad** es un selector opcional bajo las opciones: «Lo sé», «Creo que sí», «Lo dudo».
  Aparece desde la parada 1 y se puede ocultar. Si está oculto, en los retos de elegir de nivel N1 y
  N2 la pregunta del porqué sale siempre y el acierto solo es limpio con el porqué bien; en los demás
  retos cuenta como «Creo que sí» **[canon K86]**. Sirve para que aprendas a saber lo que sabes, una
  habilidad que en pedagogía se llama metacognición.

| Seguridad | Si aciertas | Si fallas | Botín |
|---|---|---|---|
| Lo sé | Acierto limpio | «Marcaste “Lo sé” y no era así. Apúntalo: esto se recuerda muy bien después.» El concepto pasa al principio del próximo repaso | No cambia |
| Creo que sí | Acierto limpio | Fallo normal | No cambia |
| Lo dudo | Acierto **con dudas** (la llave no sube) | Fallo normal, mensaje amable | No cambia |

La seguridad **no toca el botín** a propósito: así no hay ningún motivo para mentir y la medida de
calibración del expediente es honesta.

### 3.3.6 Anti-adivinanza: que probar al azar no compense

El primer pilar del juego es que cada reto se resuelva entendiendo el concepto, no probando
opciones. Lo sostienen once medidas a la vez:

| # | Medida | Qué evita |
|---|---|---|
| 1 | Tras un fallo, la rueda vuelve con **otra variante** y las opciones barajadas | Probar las opciones una a una hasta acertar |
| 2 | El botín de la rueda baja al **40 %** tras un fallo y al **60 %** tras «No lo sé todavía» | Que adivinar sea rentable |
| 3 | «No lo sé todavía» sin piloto | Que la única salida a no saber sea tirar los dados |
| 4 | «¿Compila?» siempre en **dos pasos** (sí o no, y luego motivo o salida) | Las preguntas de sí o no, donde adivinar acierta la mitad de las veces |
| 5 | **Pregunta del porqué** (3.3.7) | Acertar por intuición sin entender |
| 6 | Las alarmas bajan la prima y la alarma general tira la mitad de la bolsa | Fallar «gratis» varias veces |
| 7 | **Ninguna pista elimina opciones** | Usar pistas para reducir el azar en vez de para entender |
| 8 | Opción múltiple con **4 opciones**; con 3, la pregunta del porqué es obligatoria | El empate de esperanza con 3 opciones |
| 9 | Opciones incorrectas escritas como **malentendidos reales** | Opciones absurdas que se descartan solas |
| 10 | Pulir una llave exige caja 4, **2 tipos de reto y 2 días distintos**; los aciertos con dudas, con pistas o tras un fallo no suben; en los retos de elegir N1 y N2, el acierto solo es limpio con la seguridad en «Lo sé» o «Creo que sí» y el porqué bien | Pulir una llave por suerte: adivinando cuatro aciertos limpios espaciados, (1/4)⁴, un 0,4 % |
| 10 b | «No lo sé todavía» es **mejor que un fallo también para la llave**: no la sube, desde la caja 3 la baja una y la programa para mañana; un fallo la manda a la caja 1 **[canon K86]** | Que quien juega por el llavero gane adivinando en vez de decir que no lo sabe |
| 11 | Detección de tanteo y «Primero, tu corazonada» (abajo) | Probar rápido sin leer cuando alguien está cansado o agobiado |

**Botín esperado según la estrategia** (dificultad Oficial, rueda de valor 100, suponiendo a favor
de quien adivina que después acierta la variante). Lo verificaron las pruebas en Rust de la
sección de sistemas.

| Estrategia | Situación | Botín esperado | Pilotos esperados | ¿Se aprende? |
|---|---|---|---|---|
| Adivinar entre 4 opciones | No tiene ni idea | **55** | 0,75 | Solo si luego lee la ficha |
| «No lo sé todavía» y acertar la variante | No tiene ni idea | **60** | 0 | Sí: la explicación es lo primero que ve |
| Responder con un 40 % de acierto | Sabe algo | 64 | 0,60 | Sí |
| Responder con un 80 % de acierto | Lo sabe | 88 | 0,20 | Sí |
| Adivinar en «¿Compila?» de dos pasos (3 motivos) | No tiene ni idea | **56,7** | 0,50 | Poco |
| Adivinar entre 4 con pregunta del porqué en 1 de cada 3 ruedas | No tiene ni idea | **52,2** | 0,75 | Poco |
| (No existe en el juego) adivinar una pregunta suelta de sí o no | No tiene ni idea | 70 | 0,50 | Nada: por eso no existe |

**La regla que se deduce:** responder compensa cuando la probabilidad de acertar supera 1/3, porque
100p + 40(1 − p) es mayor que 60 justo desde ahí. Con 4 opciones, el azar da 1/4: adivinar a
ciegas pierde y saber un poco ya gana. Las primas y la alarma general amplían la diferencia.

**Lo mismo vale para la llave.** El botín es cosmético; la llave es el progreso que importa. Por eso
la regla de «No lo sé todavía» se eligió para que, con una probabilidad de acierto limpio menor que
1/3, la caja de Leitner esperada tras adivinar nunca supere la caja tras «No lo sé» (en las cajas
2 a 5; en las cajas 0 y 1 la llave no tiene nada que perder) [verificado con la prueba de abajo,
`rustc 1.100.0`, edición 2024: 1 prueba, 0 fallos]:

```rust
//! La llave tampoco premia adivinar.

/// Caja de Leitner tras un fallo (caída amortiguada del canon, d.8).
pub fn caja_tras_fallo(caja: u8) -> u8 {
    if caja >= 4 { 2 } else { 1 }
}

/// Caja tras «No lo sé todavía»: no sube y, desde la 3, baja una.
pub fn caja_tras_no_lo_se(caja: u8) -> u8 {
    if caja >= 3 { caja - 1 } else { caja.max(1) }
}

/// Caja esperada si se adivina con una probabilidad `p` de acierto limpio.
pub fn caja_esperada_adivinando(caja: u8, p: f64) -> f64 {
    p * f64::from((caja + 1).min(5)) + (1.0 - p) * f64::from(caja_tras_fallo(caja))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn decir_no_lo_se_no_sale_peor_que_adivinar() {
        for caja in 2..=5 {
            for p in [0.0, 0.1, 0.25, 0.3, 1.0 / 3.0] {
                let adivinar = caja_esperada_adivinando(caja, p);
                let honesto = f64::from(caja_tras_no_lo_se(caja));
                assert!(adivinar <= honesto + 1e-9, "caja {caja}, p = {p}");
            }
        }
    }
}
```

La misma cuenta en Rust (compilada y probada con `rustc 1.100.0`, edición 2024: 3 pruebas, 0
fallos). La función `fold` recorre la lista de tropiezos y va multiplicando el factor:

```rust
//! La cuenta que hace que adivinar no compense.

/// Cómo tropezó el jugador en una rueda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tropiezo {
    /// Respuesta incorrecta: se enciende un piloto.
    Fallo,
    /// «No lo sé todavía» o «casi»: sin piloto.
    NoLoSe,
}

/// Factor de botín de una rueda (en %): empieza en 100 y baja con cada
/// tropiezo, pero nunca por debajo de 10.
pub fn factor(tropiezos: &[Tropiezo]) -> u32 {
    tropiezos.iter().fold(100, |f, t| {
        let se_queda = match t {
            Tropiezo::Fallo => 40,
            Tropiezo::NoLoSe => 60,
        };
        (f * se_queda / 100).max(10)
    })
}

/// Botín esperado de una rueda de valor 100 si respondes con una
/// probabilidad `p` de acertar (y, si fallas, aciertas la variante que vuelve).
pub fn esperanza_responder(p: f64) -> f64 {
    100.0 * p + f64::from(factor(&[Tropiezo::Fallo])) * (1.0 - p)
}

/// Botín esperado si pulsas «No lo sé todavía» y aciertas la variante.
pub fn esperanza_no_lo_se() -> f64 {
    f64::from(factor(&[Tropiezo::NoLoSe]))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_factor_baja_pero_nunca_de_diez() {
        assert_eq!(factor(&[]), 100);
        assert_eq!(factor(&[Tropiezo::Fallo]), 40);
        assert_eq!(factor(&[Tropiezo::Fallo, Tropiezo::Fallo]), 16);
        assert_eq!(factor(&[Tropiezo::Fallo; 3]), 10);
        assert_eq!(factor(&[Tropiezo::NoLoSe]), 60);
    }

    #[test]
    fn adivinar_entre_cuatro_no_compensa() {
        // Al azar entre 4 opciones se acierta 1 de cada 4 veces: 55 frente a 60.
        assert!(esperanza_responder(0.25) < esperanza_no_lo_se());
    }

    #[test]
    fn saber_un_poco_ya_compensa() {
        // Con un 40 % de acierto: 64 frente a 60.
        assert!(esperanza_responder(0.40) > esperanza_no_lo_se());
        // El punto de equilibrio está justo en 1/3.
        let umbral: f64 = 1.0 / 3.0;
        assert!((esperanza_responder(umbral) - esperanza_no_lo_se()).abs() < 1e-9);
    }
}
```

**Detección de tanteo** (no toca el botín):

- **Ventana:** las últimas 6 respuestas de la sesión en retos de elegir (T01, T03, T07, T11 y T12).
- **Señal:** 4 fallos o más **y** una mediana de tiempo de respuesta por debajo del 35 % del tiempo
  de lectura estimado del reto [estimación]. La lectura estimada sale del contenido: palabras del
  enunciado entre 3,3 por segundo, más 3 segundos por línea de código. Se calcula al preparar el
  contenido y se guarda con cada reto.
- **Respuesta, como mucho una vez por sesión.** Reme: «Para un momento. Probar al tuntún sale más
  caro que decir “No lo sé todavía”, y no te deja nada. ¿Te enseño la lámina?». Durante las 3
  ruedas siguientes se activa **«Primero, tu corazonada»**: las opciones aparecen después de pulsar
  «Ya tengo una idea» (en «¿Compila?» se pide primero sí o no, sin ver motivos) y la pregunta del
  porqué sale siempre.
- **Nunca:** bloquear, esperas forzadas, contadores de tiempo visibles ni mensajes que culpen.

### 3.3.7 La pregunta del porqué

Tras un acierto, antes de que la rueda encaje, el Escribano pide la razón: «Conforme. Dígame por
qué.» Ofrece tres razones: la buena y dos malentendidos. Cada reto de elegir las trae escritas en
su contenido; si un reto no las tiene, no se pregunta.

| Cuándo sale | Tipos de reto |
|---|---|
| En la primera rueda de cada concepto nuevo de la historia | Todos los de elegir |
| En 1 de cada 3 ruedas, elegidas con la semilla de la partida | T01 opción múltiple, T07 elegir el tipo, T12 señalar y T02 predecir la salida con opciones |
| Siempre en los retos de 3 opciones | T01 |
| Siempre durante «Primero, tu corazonada» | Todos los de elegir |
| Nunca | Contrarreloj, taller, retos de escribir, ordenar o trazar (ya demuestran el porqué) |

| Resultado | Efecto |
|---|---|
| Razón correcta | Acierto limpio normal; cuenta para la insignia «Explícamelo como a Ferro» |
| Razón incorrecta | **Encaja con dudas:** la rueda se alinea, el botín va al 50 %, la llave no sube y se explica la razón buena en una frase. Sin piloto |

El ajuste «Preguntas del porqué» permite «Automáticas» (por defecto), «Siempre» o «Solo en
conceptos nuevos».

### 3.3.8 Tipos de caja y otras cajas que usan la cerradura

| Tipo de caja | Dónde | Ruedas | Reparto de niveles | Valor base por rueda (Oficial) | Apertura |
|---|---|---|---|---|---|
| Hucha | Caja 1 de cada distrito | 4 | N1 60 %, N2 40 % | 10 monedas | Corta (unos 0,8 s) |
| Caja fuerte | Cajas 2 y 3 | 5 (4 en las paradas 9, 13 y 14) | Caja 2: N1 20 %, N2 60 %, N3 20 %. Caja 3: N2 50 %, N3 50 % | 15 | Corta |
| Caja blindada (opcional) | Una en 12 distritos | 6 | N2 30 %, N3 70 % | 20 | Corta |
| Caja del distrito | Al final de cada distrito (`J00` a `J16`) | Web: montaje de 3 a 6 pasos. Escritorio: código real con pruebas ocultas | Síntesis del distrito | 150 en total (60 en `J00`) | **Completa** (2,6 s) |
| Taquilla de la estación | Primera caja del prólogo (caja 1 de 4, K103) | El juego clásico de adivinar un número, sin Rust | No aplica | 20 fijas | Corta |

Excepciones: la parada 0 tiene la taquilla (que cuenta como caja 1), dos huchas de 4 y `J00`, sin caja blindada; las
paradas 9, 13 y 14 tienen tres cajas de 4 ruedas y ninguna blindada; el Archivo Municipal (parada
6) tiene tres cajas por sala, `J06` como caja de la sala «Ventanillas de consulta», `J07` como caja
del distrito y una caja blindada mixta.

| Otras cajas con la pantalla de la cerradura | Ruedas | Alarmas |
|---|---|---|
| Revisión del Jefe | 2 por llave floja | No |
| Prueba de acceso | 8 (N2 y N3); con 7 aciertos, la parada queda convalidada | No |
| Examen de acceso | 5 (N3); con 4 aciertos, directo a la caja del distrito | No |
| El trabajito de la noche | Hasta 10 | No |
| Golpe del día | 5 | Pilotos sí, alarma general no |
| Puesta al día (tras más de 7 días sin jugar) | 5 | No |
| La ronda del sereno | 10 | No |

[Detalle: la cerradura, mecánica por mecánica](plan/secciones/sistemas-de-juego.md#3-la-cerradura-mecánicas-detalladas)
y [cifras canónicas de cajas, alarmas y anti-adivinanza](plan/canon.md#d2-estructura-de-un-distrito-cajas-y-ruedas)

---

## 3.4 Pistas, el Tuerto y el silenciador

El Tuerto no vende respuestas: vende maneras de mirar. Su carrito aparece dentro de la cerradura al
pulsar «Pedir pista al Tuerto» (tecla `P`). Las pistas no se pagan con monedas del monedero, sino
con una parte del botín de esa rueda. Así **nunca** quedan bloqueadas por falta de dinero.

### 3.4.1 La escalera de tres pistas

| Nivel | Nombre | Botón | Qué da | Qué no da nunca |
|---|---|---|---|---|
| 1 | **Estetoscopio** | Usar el estetoscopio | El concepto en juego y una pregunta guía, con un enlace a la parte del plan del Jefe que lo explica | La respuesta |
| 2 | **Rayos X** | Mirar con rayos X | Resalta las líneas decisivas y abre la lámina parada justo antes de la línea conflictiva | Eliminar opciones |
| 3 | **Chuleta** | Ver la chuleta | Un ejemplo **parecido, no igual**, resuelto y comentado (en los retos de escribir código, en pseudocódigo en español) | El remate de este reto; eliminar opciones |
| Aparte | **Silenciador** | Poner el silenciador | Si la combinación falla, no se enciende piloto. Se gasta al probar, acierte o falle (3.4.6) | Un segundo intento con la misma pregunta |

Las pistas van **siempre en orden**: no se puede saltar a la chuleta sin pasar por el
estetoscopio y los rayos X. Quien quiere ver la solución tiene una salida honesta y gratuita: «No
lo sé todavía».

### 3.4.2 Qué da cada pista según el tipo de reto

El temario tiene 14 tipos de reto: T01 a T12 en la web y en escritorio; T13 y T14 en escritorio,
porque necesitan compilar código real, y T13 también en la web en su forma «con red» (paradas 0 a
4).

| Tipo | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|
| T01 Opción múltiple | Concepto y pregunta guía | Resalta las líneas que deciden y abre la lámina ahí | Caso parecido resuelto cuya respuesta es otra opción distinta |
| T02 Predecir la salida | Qué mirar («¿el rango incluye el último número?») | La manivela se para en la línea decisiva | Programa parecido con su salida comentada línea a línea |
| T03 ¿Compila? | La regla implicada («o muchos lectores o un solo escritor») | Resalta las dos líneas en conflicto y la lámina muestra los pases vivos | Un ejemplo que compila y otro que no, con su ficha |
| T04 Rellenar el hueco | Qué clase de cosa va (un tipo, una expresión sin `;`) | La lámina muestra qué valor tiene que llegar al hueco | Ejemplo parecido completo |
| T05 Ordenar líneas | Una estrategia («empieza por la firma de `main`») | Fija la primera y la última línea | Otro programa con la misma estructura, ordenado |
| T06 Arreglar el error | Lectura guiada de la ficha del Escribano | Señala el `help:` y la línea que hay que cambiar | Arreglo de un error parecido en otro código |
| T07 Elegir el tipo | La pregunta clave («¿puede ser negativo? ¿cuánto crece?») | La lámina del molde con los rangos de los tipos candidatos | Tabla resuelta con otros datos |
| T08 Encontrar el error de lógica | Qué caso falla | Traza del caso que falla, acotada a 3 líneas | Error parecido resuelto |
| T09 Completar el `match` | Recuerda que un `match` tiene que cubrir todos los casos | Lista las variantes que no tienen rampa | Un `match` resuelto de otro `enum` |
| T10 Traza | Recordatorio de la regla | Marca la primera casilla incorrecta | Traza resuelta de otro programa |
| T11 Leer la ficha del Escribano | Anatomía de una ficha | Resalta la parte de la ficha que responde | Ficha parecida anotada |
| T12 Señalar en el código | La regla | Reduce la búsqueda a un bloque | Ejemplo parecido señalado |
| T13 Escribir código (escritorio) | Concepto y enlace al plan del Jefe | Qué prueba falla y por qué, o el esqueleto | Pseudocódigo en español |
| T14 Encargo del taller (escritorio) | Las pistas del propio archivo de la etapa | No tiene | No tiene |

### 3.4.3 Cuánto cuesta: una parte de la rueda

Lo que se queda el jugador del botín de esa rueda, según la pista más profunda que usó:

| Dificultad | Sin pista | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|---|
| Aprendiz | 100 % | 100 % (gratis) | 75 % | 50 % |
| Oficial | 100 % | 75 % | 50 % | 25 % |
| Maestro | 100 % | 60 % | 35 % | 15 % |

La interfaz lo dice en monedas y en fracción, nunca solo en porcentaje: «El Tuerto se queda 10 de
las 40 monedas de esta rueda (la cuarta parte).»

### 3.4.4 Reglas de las pistas

| Regla | Valor |
|---|---|
| Orden | Siempre 1, 2 y 3 |
| Falta de dinero | Nunca bloquea: el coste sale de la rueda y no hay deuda. «Aquí no se fía, colega» solo se oye en el mercado de cosméticos |
| Estetoscopio gratis | Tras 3 minutos sin responder, una vez por rueda: «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.» |
| Ofrecer pista | Aprendiz: tras 1 fallo o 90 s. Oficial: tras 2 fallos o 3 min. Maestro: nunca (se pide). Ofrecer no es abrir: el juego nunca abre una pista sin pedirla |
| Efecto en el llavero | Con estetoscopio, el acierto cuenta pero la llave no sube; con rayos X o chuleta, la llave baja una caja (mínimo 1). En el llavero se dice «Esta llave volverá antes al repaso», nunca «has perdido» |
| Efecto en el oficio | Ninguno: una rueda alineada da el mismo oficio con o sin pistas |
| Explicación completa | Sale siempre al final, con o sin pistas |
| Contrarreloj y práctica | Sin pistas en el contrarreloj; gratis en la mesa de trabajo (allí no hay botín) |

### 3.4.5 El refuerzo de Reme

Tras **2 fallos seguidos en el mismo concepto** («No lo sé todavía» cuenta como uno de ellos: es
ayuda, no castigo [usuario rev. 1.4, K131]), Reme (la telegrafista, mentora de la banda)
ofrece un refuerzo **gratis**: una lámina con el código del propio reto, un ejemplo resuelto y un
reto de completar sin alarma. En Aprendiz llega tras 1 fallo; en Maestro se ofrece pero no se
lanza solo. Si terminas el refuerzo y aciertas la siguiente rueda de ese concepto, ganas la
insignia «Se ve mejor así».

### 3.4.6 El silenciador

| Regla | Valor |
|---|---|
| Precio | 30 monedas, el mismo que en el juego de terminal original |
| Bolsillo | Como mucho 3 |
| Cuándo se usa | Se pone **antes** de probar la combinación |
| Si la combinación falla | No se enciende piloto. La rueda vuelve igual con otra variante, su botín baja igual y para el llavero es un fallo normal. El silenciador se gasta |
| Si la combinación acierta | **El silenciador se gasta igual**: se gasta al probar, salga como salga [usuario FP13]. Al acertar se celebra el acierto, no la pérdida |
| Con «No lo sé todavía» | No es probar: no se gasta y sigue puesto para esa rueda [usuario FP13] |
| Con un «casi» | Es probar: se gasta, aunque el «casi» no enciende piloto [usuario FP13] |
| Dónde se ofrece | Solo en las ruedas que pueden encender piloto: retos cerrados (T01 a T12) en cajas con alarmas [usuario FP13] |
| Qué protege | Solo la prima de la caja y la bolsa |
| En Aprendiz | No se ofrece: las alarmas no cuestan nada |

El silenciador no da un segundo intento con la misma pregunta: eso permitiría acertar por descarte.
Se gasta al probar porque es una apuesta: se pone cuando se duda, por ejemplo con dos pilotos ya
encendidos. Texto bajo el botón principal: «Silenciador puesto: si esta combinación falla, no se
enciende piloto. Se gasta al probar.» [usuario FP13]

### 3.4.7 La voz del Tuerto

> **El Tuerto:** Psst. ¿Atascado? Este estetoscopio oye en qué está pensando la cerradura. No te
> digo la combinación, te digo dónde escuchar. Me quedo la cuarta parte de lo que saques de esta
> rueda.
>
> **El Tuerto** (rayos X): Mira a través. Ahí, en la línea 4. ¿Ves cuántos pases hay vivos?
>
> **El Tuerto** (chuleta): Esto es de otra caja, ¿eh? Parecida, no igual. Si la entiendes, la tuya
> se abre sola.

### 3.4.8 El mercado del Tuerto (cosméticos)

Es otra pantalla (P34, ruta `/mercado`), distinta del carrito de pistas. Su puesto aparece en el
plano de cada distrito. Dentro de una caja, el carrito solo vende el silenciador.

| Se vende | No se vende nunca |
|---|---|
| Esmaltes del dial, placas, marcos de retrato, pañuelos, sonidos del dial, accesorios de Ferro, terciopelos del estuche, esmaltes de la interfaz | Pistas, láminas, explicaciones, distritos, modos, ruedas, llaves, oficio, rangos, insignias |
| Obras de Herrumbre (mejoras visibles en la vista Ciudad) | Ventajas en la corrección de respuestas |
| Silenciador (consumible) | Nada al azar: ni sobres ni cajas sorpresa |

- **Precios fijos** y un catálogo que **crece con la historia** (la placa «Fundiciones del Puerto»
  aparece al llegar al Puerto). Nada desaparece y nada es «solo hoy».
- **Probar antes de comprar:** vista previa en vivo sobre el dial y la placa reales, con el modo de
  color actual y un botón para ver el otro modo.
- **Confirmación** (se puede apagar en Ajustes): «¿Comprar el esmalte Cobalto por 450 monedas? Te
  quedarán 790.» Botones: «Comprar el esmalte» y «Seguir mirando».
- **Deshacer:** mientras no salgas del mercado, «Devolver al Tuerto» recupera todo el precio.
- **Si no llega:** «Aquí no se fía, colega.» y debajo, en voz de interfaz: «Te faltan 120 monedas.
  Un golpe del día da unas 80.»

```
┌─ El mercado del Tuerto ────────────────────────────────────────────── Monedas 540 ─┐
│  «Psst. Género fino. Las pistas te las cobro en la caja; aquí, solo caprichos.»     │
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

[Detalle: pistas y mercado](plan/secciones/sistemas-de-juego.md#39-las-pistas-del-estetoscopio)
y [cifras canónicas de las pistas](plan/canon.md#d5-pistas-y-silenciador)

---

## 3.5 Economía del botín

El botín premia la precisión y se gasta en cosas que se ven (cosméticos y obras de la ciudad).
**Nada didáctico cuesta dinero.** Todas las cifras de este apartado son [estimación]: se
recalibran con las pruebas de juego.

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
    CO["Parte del Tuerto por pistas"]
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

**Tabla A. De dónde sale el botín** (dificultad Oficial)

| Fuente | Valor |
|---|---|
| Monedas al empezar | 60, como en el juego de terminal |
| Rueda de hucha, caja fuerte y caja blindada | 10, 15 y 20 |
| Caja del distrito | 150 en total; en modo escritura, +10 por cada prueba propia que pasa (máximo 5) |
| `J00`, la caja del prólogo | 60 en total |
| Taquilla de la estación | 20 fijas, para que el primer bolsillo no esté vacío |
| Repaso | 8 por rueda y 20 al terminar el trabajito |
| Golpe del día | 12 por rueda y 30 al terminarlo |
| Banco Central | 100 por fase (6) y 500 al final |
| Encargo del taller validado | 25 (escritorio) |
| Repetir una caja ya abierta | 25 % del valor, sin prima: repetir no es una granja |
| Revisión del Jefe, pruebas de acceso, práctica, contrarreloj | 0 |
| Insignias | 0 monedas: dan cosméticos, así no hay doble recompensa |
| Máquina del Tuerto (modo clásico) | Monedero propio, que no pasa al juego |

**Tabla B. Factor de la rueda** (multiplica el valor base; nunca baja del 10 %)

| Historial de la rueda en esta caja | Factor |
|---|---|
| Primer intento | 100 % |
| Tras un fallo | 40 % |
| Tras «No lo sé todavía» o «casi» | 60 % |
| Tras dos fallos | 16 % |
| Tras tres o más | 10 % |
| Encaja con dudas (pregunta del porqué fallada) | La mitad de lo anterior |

**Tabla C. Dificultad**

| Regla | Aprendiz | Oficial | Maestro |
|---|---|---|---|
| Multiplicador de botín | ×1 | ×1 | ×1,5 |
| Lo que se queda el jugador con cada pista | 100, 75 y 50 % | 75, 50 y 25 % | 60, 35 y 15 % |
| Prima de la caja | +25 % siempre | +25 %, +10 % o nada | +25 % solo con 0 alarmas |
| Alarma general | No tira la bolsa | Tira la mitad | Tira la mitad |

**Tabla D. Un distrito típico** (Oficial; jugador con un 78 % de acierto al primer intento y
pistas en el 20 % de las ruedas)

| Parte | Máximo | Típico |
|---|---|---|
| Hucha (4 × 10) | 50 con prima | 36 |
| Dos cajas fuertes (5 × 15) | 2 × 94 con prima | 2 × 67 |
| Caja blindada (6 × 20) | 150 con prima | 98 |
| Caja del distrito | 188 con prima | 140 |
| **Distrito sin caja blindada** | **426** | **≈ 310** |
| **Distrito con caja blindada** | **576** | **≈ 408** |

**Tabla E. Acumulado al terminar la historia**

| Fuente | Cálculo | Monedas |
|---|---|---|
| Inicio | Como en el juego de terminal | 60 |
| Parada 0 | Taquilla, 2 huchas y `J00` | ≈ 120 |
| 11 distritos estándar | 11 × 310 | ≈ 3400 |
| Cajas blindadas (la mitad) | 6 × 98 | ≈ 540 |
| Archivo Municipal (dos salas) | 2 × 169 + 2 × 140 y media caja blindada | ≈ 670 |
| 3 distritos cortos (4, 4 y 4 ruedas) | 3 × 282 | ≈ 850 |
| Banco Central | 6 × 85 + 500 | ≈ 1010 |
| Repasos (30 trabajitos) | 30 × 74 | ≈ 2220 |
| Golpes del día (25) | 25 × 81 | ≈ 2030 |
| **Total** | Unas 31 h de historia en 45 días de juego | **≈ 10 900** |

**Tabla F. En qué se gasta: el catálogo** (precios fijos; lo que se gana con insignias o rangos no
se vende)

| Categoría | Piezas | Ganadas con insignias o rangos | A la venta | Precios | Coste a la venta |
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
| Silenciador | Consumible | | | 30 | |

**Tabla G. Cuándo se puede comprar qué**

| Momento | Monedas acumuladas | Da para |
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
- Si una prueba de juego muestra que más de la mitad de los jugadores acumula más de 3000 monedas
  sin gastar durante 10 días, se añaden obras. Nunca se bajan los ingresos.

[Detalle: economía del botín](plan/secciones/sistemas-de-juego.md#311-economía-del-botín)
y [cifras canónicas](plan/canon.md#d6-economía-del-botín)

---

## 3.6 Progresión: oficio, rangos, pestillos y dificultad

### 3.6.1 De dónde sale el oficio

El oficio mide el esfuerzo por aprender. **Nunca baja.**

| Acción | Oficio | Tope |
|---|---|---|
| Alinear una rueda (historia, golpe del día, práctica de una llave que toca repasar) | 10 | No |
| Alinear una rueda de repaso | 15 | No |
| Alinear una rueda de práctica de una llave que aún no toca | 5 | 100 al día |
| Abrir una caja / una caja del distrito | 20 / 60 | No |
| Retirar un pestillo (o terminar la parada 0) | 100 | No |
| Tallar una llave (primer acierto en un concepto) / pulirla por primera vez | 10 / 40 | No |
| Desoxidar una llave (acertar el repaso de una llave con óxido medio o fuerte) | +10 | No |
| Leer entera una ficha del Escribano tras un fallo | 3 | Lecturas: 60 al día entre todas |
| Leer el mensaje original de `rustc` / recorrer una lámina entera / abrir el Libro | 2 / 3 / 2 | Una por código, lámina o sección y día |
| Terminar el trabajito de la noche / el golpe del día | 30 / 40 | Uno al día |
| Taller: superar un reto de escribir / cada prueba propia que pasa / encargo validado | 30 / 5 (máximo 10 por reto) / 20 | Lo indicado |
| Contrarreloj, fallar, pedir pistas, «No lo sé todavía» | 0 | **Nunca resta** |

Al acabar la historia se esperan unos **19 500** puntos [estimación].

### 3.6.2 Los 12 rangos

Los rangos son los del carné de la banda. Nombres neutros por defecto; si eliges que el juego te
nombre en femenino o en masculino, se usan esas formas. Cuatro son homenaje a los rangos del juego
de terminal original.

| # | Rango (neutro, por defecto) | Femenino | Masculino | Oficio | Cuándo llega (aprox.) | Recompensa |
|---|---|---|---|---|---|---|
| 1 | Billete de ida | Igual | Igual | 0 | Al empezar | Pañuelo y placa de serie |
| 2 | Carné de la banda | Igual | Igual | 150 | Fin del prólogo (40 min) | Pañuelo «Rojo tranvía» |
| 3 | Mano ligera | Ratera de barrio | Ratero de barrio | 500 | Casilleros (1,5 h) | Marco «Cartón de feria» |
| 4 | Carterista profesional | Igual | Igual | 1000 | Mercado (2,5 h) | Ferro: gorrito de lana |
| 5 | Aprendiz de cerrajería | Igual | Igual | 1800 | Oficios o Cocheras (4 h) | Placa «Aprendiz de Ferrán y Cía.» |
| 6 | Ganzúa fina | Igual | Igual | 2800 | Cocheras o Puerto (6 h) | Marco «Latón cepillado» |
| 7 | Oído de estetoscopio | Igual | Igual | 4000 | Puerto o Archivo (8,5 h) | Ferro: auriculares de telegrafista |
| 8 | Guante blanco | Ladrona de guante blanco | Ladrón de guante blanco | 5500 | Archivo (11 h) | Marco «Guante blanco» |
| 9 | Pulso de relojería | Igual | Igual | 7300 | Jefatura o Casino (14 h) | Ferro: monóculo |
| 10 | Oficial de cerrajería | Igual | Igual | 9500 | Ayuntamiento u Hotel (17,5 h) | Placa «Oficial de Ferrán y Cía.» |
| 11 | Leyenda del hampa | Igual | Igual | 12 500 | Correos o Gremios (22 h) | Esmalte del dial «Nácar» |
| 12 | Llave maestra de Herrumbre | Maestra cerrajera de Herrumbre | Maestro cerrajero de Herrumbre | **Reto final superado** (web o escritorio) | Final (31 a 35 h) | Placa «Maestría de Ferrán y Cía.» y Ferro: llave de latón |

- **El rango 12 es narrativo:** el epílogo te nombra al superar el reto final, tengas el oficio que
  tengas.
- **Estrellas de oficio:** después del rango 12, una estrella de latón en la placa por cada 3000
  puntos por encima de 18 000. Sin límite: así el repaso de las noches libres sigue contando.
- **Subir de rango** muestra un aviso breve («Nuevo rango: Ganzúa fina»), un pin de latón en la
  placa del jugador y tres notas de trompeta con sordina. Nunca interrumpe una caja: se celebra en
  el resumen.
- **No hay rango por distrito.** Su papel lo cumple el **pestillo dorado** (abajo).

### 3.6.3 Los pestillos del Banco Central

| Estado | Cuándo | Cómo se ve (portada y plano) | Texto equivalente |
|---|---|---|---|
| Echado | El distrito aún no ha abierto su caja del distrito | Pestillo de hierro en su sitio, nombre grabado tenue | «Pestillo del Puerto: echado» |
| Retirado | Se abrió la caja del distrito | Pestillo deslizado, nombre del concepto grabado en latón | «Pestillo del Puerto: retirado» |
| Retirado y dorado | Además, **todas** las llaves de ese distrito estuvieron pulidas alguna vez | El grabado pasa a pan de oro | «Pestillo del Puerto: retirado, con todas sus llaves pulidas» |

- **15 pestillos**, uno por distrito de las paradas 1 a 15. La parada 0 no tiene pestillo: da el
  carné de la banda y abre la Línea 1. El Archivo Municipal tiene dos salas y **un solo** pestillo.
- Un pestillo **nunca vuelve a echarse**, ni el dorado deja de serlo.
- La cámara del Banco Central se abre con los 15 retirados.

### 3.6.4 Desbloqueo: lineal, con atajos y sin muros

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

- **Lineal por defecto**, con dos ramas: tras el Casino se abren a la vez el Ayuntamiento y el Gran
  Hotel; tras Correos, los Gremios y La Maqueta. La Torre exige los Gremios; la Conservera, la
  Torre y La Maqueta.
- **Una parada se abre** al retirar el pestillo de la anterior o al **convalidarla**.
- **Paradas sin publicar.** En una versión temprana (la `v0.1` trae las paradas 0 a 2
  [usuario U03]), una parada cuyo distrito no viene en esa versión no se abre aunque se retire el
  pestillo anterior: el plano la muestra «Sin servicio todavía» y su ficha se puede leer, pero no
  empezar (4.5.1 y 4.5.2) [usuario U05]. El Banco Central conserva «Se abre con los 15 pestillos».
  Cuando una versión posterior la publica, se abre si ya se cumplía su condición [propuesta].
- **Prueba de acceso** (para quien ya sabe algo): al entrar en una parada sin haber empezado sus
  cajas, «¿Ya sabes de esto? Haz la prueba de acceso». 8 ruedas N2 y N3, sin pistas, sin alarmas y
  sin botín. Con 7 de 8, la parada queda convalidada: se abre la siguiente y los conceptos
  evaluados pasan a la caja de Leitner 2. El pestillo sigue pidiendo su caja del distrito, que se
  hace cuando se quiera. Un intento por parada y día de juego; las variantes cambian.
- **Examen de acceso:** si en las 2 primeras cajas de un distrito aciertas más del 90 % al primer
  intento sin pistas, se ofrece un examen de 5 ruedas N3. Con 4 de 5, vas directo a la caja del
  distrito; las cajas pendientes quedan para después.
- **Billete de vuelta:** toda parada abierta se puede visitar siempre para releer el plan del
  Jefe, repetir cajas, jugar la caja blindada o repasar sus llaves («Repasar aquí»).
- **Nunca se bloquean:** el repaso, la práctica de llaves talladas, el Cuaderno, el glosario, los
  enlaces al Libro, los ajustes y el modo clásico. El golpe del día se abre al terminar la parada 1.

### 3.6.5 Dificultad: Aprendiz, Oficial y Maestro

Se elige al empezar (con Oficial marcado) y se cambia cuando quieras en Ajustes; vale desde la
rueda siguiente y **no se pierde nada**. **Ninguna insignia exige una dificultad** y el llavero mide
igual en las tres.

| Parámetro | Aprendiz | Oficial (por defecto) | Maestro |
|---|---|---|---|
| Para quién | Quien nunca ha programado y quiere ir con red | La experiencia diseñada | Quien ya va sobrado |
| Lámina durante el reto | Visible en todos los niveles, hasta la línea anterior a la decisiva | Visible en N1; en N2 y N3 la abren los rayos X | Oculta |
| Lo que se queda el jugador con cada pista | 100, 75 y 50 % | 75, 50 y 25 % | 60, 35 y 15 % |
| Ofrecer pista | Tras 1 fallo o 90 s | Tras 2 fallos o 3 min | Nunca (se pide) |
| Alarmas | Se encienden, no cuestan | Prima +25, +10 o nada, y alarma general | Prima solo con 0 alarmas |
| Preguntas del porqué | Solo en conceptos nuevos | Automáticas | 1 de cada 2 ruedas |
| Variantes | Prefiere N1 y N2 | Según la caja y el ajuste automático | Prefiere N2 y N3 |
| Refuerzo de Reme | Tras 1 fallo en el concepto | Tras 2 | Tras 2 (se ofrece, no se lanza) |
| Botín | ×1 | ×1 | ×1,5 |

Textos del selector en la primera sesión:

- **Aprendiz:** «Con más ayuda: verás el mecanismo mientras piensas y la primera pista es gratis.»
- **Oficial:** «Como está pensado el juego. Puedes cambiarlo cuando quieras.»
- **Maestro:** «Ruedas más exigentes y pistas más caras. Más botín.»

### 3.6.6 Ajuste automático: el ojo del Jefe

El ajuste «Ajustar las cerraduras a mi ritmo» viene activado. No cambia **qué** se aprende ni qué
hace falta para avanzar: solo **qué variante** sale en cada ranura y qué apoyo se ofrece. El
objetivo es que aciertes al primer intento entre el **70 % y el 85 %** de las veces: ni tan fácil
que aburra ni tan difícil que frustre.

| Señal | Respuesta | Mensaje |
|---|---|---|
| 2 fallos seguidos en el mismo concepto | Refuerzo de Reme (gratis, sin alarma) | «Mira, esto se ve mejor así.» |
| 3 fallos seguidos en la sesión | La siguiente variante es N1 del concepto más débil; se sugiere una pausa | «Vamos a bajar una marcha. Una rueda más guiada y seguimos.» |
| Menos del 60 % al primer intento en las 10 últimas ruedas del distrito | Variantes un nivel más guiadas y lámina visible hasta la línea anterior; se ofrece releer el plan | «Este distrito es duro para todo el mundo. ¿Repasamos el plan?» |
| El mismo malentendido elegido 2 veces en retos distintos | Idea a revisar: reto de contraste programado y nota en el Cuaderno | «Ojo: dos veces has supuesto que un `String` se copia al asignarlo.» |
| Más de 3 minutos sin responder | Estetoscopio gratis, una vez por rueda | «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.» |
| Pistas en más del 50 % de las ruedas de una caja | Se sugiere releer el plan; nada más | «Las pistas están para usarlas. Si quieres, repasamos antes el plan.» |
| Más del 90 % al primer intento sin pistas en las 2 primeras cajas | Variantes N3 y examen de acceso | «Vas sobrado. ¿Te atreves con el examen de acceso?» |
| Patrón de tanteo (3.3.6) | «Primero, tu corazonada» durante 3 ruedas | «Para un momento...» |
| Más de 8 compilaciones en un reto de escribir | Se ofrece el esqueleto una vez, sin coste | «¿Te enseño el esqueleto? A veces ayuda ver la forma.» |
| Más de 7 días sin jugar | Puesta al día de 5 ruedas (3.7.4) | «Qué bien verte por aquí. Quitemos un poco de óxido.» |

**Transparencia:** cuando el ajuste cambia de zona, el resumen lo dice en una línea («El Jefe ha
preparado ruedas más guiadas para la próxima caja») y el expediente muestra el estado («Ajuste de
las cerraduras: más guiadas»). No hay dificultad secreta.

### 3.6.7 Modos y ayudas accesibles

No hay un «modo fácil» aparte: hay ayudas que se combinan según lo que cada persona necesita.
Ninguna quita insignias, pestillos ni llaves. Ningún reto tiene límite de tiempo, salvo el
contrarreloj, que viene apagado y admite tiempo triple y pausa.

| Si te pasa esto | Prueba esto | Dónde |
|---|---|---|
| Te agobian las alarmas o te frustras | Dificultad Aprendiz (las alarmas no cuestan nada); «Bajar una marcha»; Modo calma (sin alarmas sonoras ni música de tensión); ofrecer pista tras 1 fallo | Ajustes, Juego y Sonido |
| Lees despacio o te cansa leer | Lectura fácil; fuente Atkinson Hyperlegible Next; tamaño del texto hasta el 200 %; espaciado amplio; texto entero (no letra a letra); diálogos que avanzan cuando tú quieras; avisos que esperan a que los cierres | Ajustes, Lectura |
| El movimiento te marea o te distrae | Animaciones Mínimas; apertura «Solo el resultado»; pilotos que no laten; Ferro quieto; fondos sencillos | Ajustes, Movimiento y Aspecto |
| No distingues bien rojo y verde | Colores para daltonismo (azul y naranja). Además, siempre: forma, icono y palabra junto al color | Ajustes, Aspecto |
| Ves poco | Contraste alto; foco más visible; zonas de pulsar de 56 px; zoom de la ventana | Ajustes, Aspecto y Accesibilidad |
| Usas lector de pantalla | Narración de las láminas; láminas como tabla; consejos para lector de pantalla; cada llave, rueda e insignia con su texto completo | Ajustes, Accesibilidad |
| Usas solo el teclado | Atajos de una tecla (que se pueden apagar o cambiar) y recorrido completo con `Tab` | Ajustes, Accesibilidad |
| Oyes poco o juegas sin sonido | Subtítulos de sonido (activados por defecto); audio en mono. Nada se comunica solo con sonido | Ajustes, Sonido |
| Juegas en pantalla táctil | Barra de teclas de Rust (`{ }`, `&`, `::`, `->`, `=>`) y huecos con fichas en vez de escribir | Ajustes, Accesibilidad |
| Quieres más reto | Dificultad Maestro; la ronda del sereno (contrarreloj, cuando la actives) | Ajustes, Juego |

[Detalle: progresión](plan/secciones/sistemas-de-juego.md#4-progresión),
[cifras canónicas de oficio y rangos](plan/canon.md#d7-oficio-y-rangos)
y [accesibilidad y lectura fácil](plan/secciones/ux-pantallas-y-componentes.md#66-modo-de-lectura-fácil)

---

## 3.7 El llavero y el óxido: el repaso espaciado

### 3.7.1 Qué es una llave

Cada concepto del temario es una **llave** (por ejemplo, `C05.4` «Mover al asignar»). Hay **148**,
colgadas en **16 aros**, uno por parada (la parada 6 reúne sus dos salas en un aro). Cada llave
tiene dos propiedades que se ven por separado:

- **La talla** dice cuánto la dominas: en bruto, tallada (1 a 3 dientes), pulida o consolidada.
- **El óxido** dice que toca repasarla: leve, medio o fuerte. Es solo un recordatorio.

Una llave pulida también puede oxidarse; por eso talla y óxido nunca se mezclan en una sola escala.

### 3.7.2 La talla: cajas de Leitner

El repaso espaciado consiste en volver a practicar algo justo cuando estás a punto de olvidarlo:
cada vez que lo recuerdas, la siguiente cita se aleja. El juego usa el **sistema de Leitner**, un
método clásico: cada concepto vive en una «caja» numerada del 0 al 5, y cuanto más alta es la caja,
más días pasan hasta la siguiente pregunta. (En este plan se dice siempre «caja de Leitner» para
no confundirla con una caja del juego; el jugador nunca ve ese nombre: ve dientes y brillo.)

| Caja de Leitner | Próximo repaso | Cómo se ve la llave | Texto que la acompaña (ejemplo) |
|---|---|---|---|
| 0 | Nunca practicada | **En bruto**: lisa, sin dientes, hierro mate | «Préstamos compartidos: en bruto. Aún no la has trabajado.» |
| 1 | 1 día (el mismo día tras un fallo) | **Tallada**, 1 diente | «Tallada: 1 de 3 dientes. Repaso mañana.» |
| 2 | 3 días | Tallada, 2 dientes | «Tallada: 2 de 3 dientes. Repaso el jueves.» |
| 3 | 7 días | Tallada, 3 dientes | «Tallada: 3 de 3 dientes. Para pulirla, acierta con otro tipo de reto otro día.» |
| 4 | 16 días | **Pulida** (latón con brillo) si cumple las condiciones de dominio; si no, tallada, 3 dientes | «Pulida. Repaso dentro de 16 días.» |
| 5 | 35 días | **Consolidada** (pulida y con el grabado del distrito) si cumple las condiciones | «Consolidada. Repaso dentro de 35 días.» |
| Cualquiera | No aplica | Marca permanente «estuvo pulida»: una estrellita grabada en la cabeza | «Esta llave estuvo pulida el 3 de enero.» |

**Dominio («pulida»):** caja 4 o más, aciertos limpios en **2 tipos de reto distintos** y en **2
días distintos**. Un acierto limpio es al primer intento, sin pistas, sin dudas y con el porqué
bien.

**Cómo se mueve una llave:**

| Resultado | Efecto en la caja de Leitner | Próximo repaso |
|---|---|---|
| Acierto limpio (historia, repaso, golpe del día o práctica de una llave que toca) | +1. De la 0 a la 2 se puede subir el mismo día; desde la 2, **como mucho una subida por día de juego** | Hoy más el intervalo de la nueva caja |
| Con dudas, con estetoscopio, o la variante que vuelve tras un fallo | Se queda (mínimo 1) | Hoy más el intervalo |
| Con rayos X o chuleta | Baja una (mínimo 1) | Hoy más el intervalo |
| Fallo o «casi» | A la 1; **a la 2 si estaba en la 4 o la 5** | Hoy: la variante vuelve en la misma caja |
| «No lo sé todavía» | No sube; **desde la 3, baja una**; en la 1 o la 2 se queda **[canon K86]** | Mañana (la variante vuelve hoy, en la misma caja, sin efecto en la llave) |
| Llave secundaria del reto [usuario FP13] [usuario rev. 1.4, K130] | Con un acierto, como la principal; con un fallo o «No lo sé todavía», no cambia | Con un acierto, como la principal; si no, mañana |
| Práctica de una llave que aún no toca | No cambia; un fallo adelanta el repaso a mañana | Como estaba, o mañana |
| Contrarreloj | No cambia; un fallo adelanta el repaso a mañana | Como estaba, o mañana |
| No jugar | **Nunca baja**: solo aparece el óxido | Como estaba |

Por qué estas tres reglas finas, que mejoran el Leitner básico del temario:

1. **Una subida al día desde la caja 2.** Sin ella, tres aciertos seguidos en la misma tarde
   llevarían un concepto a repasarse dentro de 7 días sin ningún espacio real.
2. **Acertar la variante tras un fallo no sube.** Responder bien dos minutos después de ver la
   explicación mide memoria a corto plazo, no aprendizaje.
3. **Caída amortiguada.** Lo que estuvo dominado se reaprende más rápido que lo nuevo, y así un
   tropiezo no tira semanas de trabajo. Cumple la promesa de no perder progreso.

### 3.7.3 El óxido

| Óxido | Regla (retraso = días desde que tocaba repasar) | Dibujo | Texto |
|---|---|---|---|
| Ninguno | Retraso 0 (si toca hoy: etiqueta «Toca hoy», sin óxido) | Limpia | Ninguno |
| Leve | Desde 1 día hasta el intervalo de su caja (en la caja 3, de 1 a 7 días) | Puntitos en la punta (≈ 10 %) | «Empieza a oxidarse: tocaba hace 2 días.» |
| Medio | Más que el intervalo y hasta el doble (en la caja 3, de 8 a 14 días) | Manchas (≈ 35 %) | «Oxidada: tocaba hace 9 días.» |
| Fuerte | Más del doble del intervalo (en la caja 3, 15 días o más) | Manchas grandes (≈ 60 %); **los dientes siguen viéndose** | «Muy oxidada: tocaba hace 40 días. Un repaso la deja como nueva.» |

El óxido usa el color decorativo Herrumbre (`#B4532A`) **más una textura granulada y el texto**:
nunca depende solo del color. Al desoxidar, una pasada de lija de 400 ms y un chirrido corto al
revés; con movimiento reducido, un fundido de 120 ms.

**Lo que el óxido no hace nunca:** bajar la caja, quitar monedas, oficio, rango, insignias o
pestillos, bloquear distritos, ni aparecer fuera del juego (salvo el recordatorio opcional de
escritorio, si el usuario lo aprueba [U17]).

### 3.7.4 El trabajito de la noche: cómo se arma un repaso

1. **Día de juego.** Empieza a las **4:00** hora local (ajustable de 0:00 a 6:00): una sesión a la
   1:30 cuenta como la noche anterior, como en Herrumbre. Si el reloj del sistema retrocede, se usa
   el último día visto: el calendario nunca va hacia atrás.
2. **Qué llaves entran.** Las que tocan hoy, hasta **8** por defecto (ajustable de 4 a 15). Primero
   las de cajas bajas; a igualdad, las más retrasadas.
3. **Un reto por llave**, de tipo distinto al último usado con ella, no visto en 14 días y, si es
   una plantilla, con valores nuevos.
4. **Hasta 2 ruedas nuevas** de la parada en curso (se puede apagar).
5. **Intercalado:** nunca dos ruedas seguidas de la misma parada si se puede evitar.
6. **Tamaño:** como mucho 10 ruedas, de 8 a 12 minutos. Sin alarmas.
7. **Lo que sobra espera** sin perder nada: «Hoy, 8 llaves. Las otras 6 esperan sin prisa.»
8. **Reparto de la carga:** al programar un repaso de 7 días o más, si ese día ya está lleno, se
   mueve hasta 2 días (pendiente de implementar y probar).
9. **Puesta al día:** tras más de 7 días sin jugar, una caja de 5 ruedas sin alarmas con las llaves
   más oxidadas. El resto entra en los repasos siguientes al ritmo normal.
10. **Desde cualquier sitio:** «Repasar aquí» en una parada del plano y «Repasar esta llave» en el
    llavero lanzan un repaso filtrado.

Al terminar, el resumen enseña las llaves desoxidadas y la próxima cita: «La próxima: el jueves, 3
llaves.» Sin llaves pendientes, la pantalla dice **«Noche libre»**: «Todas tus llaves brillan.
Vuelve mañana o sigue el golpe.» Durante el repaso el Cuaderno está cerrado, con su motivo visible:
recordar sin mirar es lo que fija la memoria.

### 3.7.5 Las palabras del repaso

| Se dice | No se dice nunca |
|---|---|
| «6 llaves piden repaso. Unos 7 minutos.» | «¡Has perdido tu racha!» |
| «Empieza a oxidarse: tocaba hace 2 días.» | «Has olvidado...», «Llevas X días sin jugar» |
| «Un repaso de 2 minutos la deja como nueva.» | «¡No dejes que se oxide!» |
| «Todas tus llaves brillan. Vuelve mañana o sigue el golpe.» | «Vuelve mañana o perderás...» |
| «Qué bien verte por aquí. Quitemos un poco de óxido.» | «Te echábamos de menos» (culpa disfrazada) |

### 3.7.6 El llavero en pantalla

El llavero (P16) tiene ruta propia, `/llavero`, y además es una pestaña del expediente.

```
┌─ Llavero ───────────────────────────────────────────────────────────────────────────┐
│  58 llaves talladas, 21 pulidas, 4 consolidadas. 6 piden repaso. [ Repasar ahora ]   │
│  Mostrar  (• Todas ) ( Oxidadas ) ( Por pulir ) ( En bruto )        Ver como tabla    │
│                                                                                      │
│  0 Estación del Norte        9 de 9 pulidas                                          │
│  1 Barrio de los Casilleros  7 pulidas, 2 talladas                                   │
│  5 El Puerto                 3 talladas (1 oxidada), 5 en bruto                      │
│  6 El Archivo Municipal      sin abrir: se abre al terminar El Puerto                │
│                                                                                      │
│ ╭ Mover al asignar (C05.4) ───────────────────────────────────────────────────────╮  │
│ │ Tallada: 2 de 3 dientes. Oxidada: tocaba hace 4 días.                           │  │
│ │ Aciertos limpios en: ¿Compila?, Predecir la salida. Días: 2.                    │  │
│ │ Historial: 12 dic acierto limpio; 13 dic con estetoscopio; 15 dic fallo         │  │
│ │ [ Repasar esta llave ]   Ver el apunte del Cuaderno   Ver la lámina paso a paso │  │
│ ╰─────────────────────────────────────────────────────────────────────────────────╯  │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

Cada llave es un botón con su nombre completo para el lector de pantalla («Mover al asignar:
tallada, 2 de 3 dientes, oxidada»). Los aros se recorren con las flechas y la lista se puede ver
como tabla, con concepto, distrito, estado, próxima fecha y aciertos limpios por tipo. Las llaves
no se balancean nunca: sería movimiento sin motivo.

[Detalle: dominio y llavero](plan/secciones/sistemas-de-juego.md#47-dominio-por-concepto-y-el-llavero),
[repaso espaciado](plan/secciones/sistemas-de-juego.md#48-repetición-espaciada-concreta)
y [algoritmo canónico](plan/canon.md#d8-dominio-repaso-espaciado-y-óxido-algoritmo-canónico)

---

## 3.8 Modos de juego

| Modo | Dónde se entra | Desde cuándo | Duración | Alarmas | Botín | Cuenta para el llavero | Plataforma |
|---|---|---|---|---|---|---|---|
| **Historia** | Portada («Seguir el golpe»), plano | Siempre | Unas 31 h | Sí | Sí | Sí | Web y escritorio |
| **El trabajito de la noche** (repaso) | Portada, plano, llavero | Primera llave tallada | 8 a 12 min | No | 8 por rueda y 20 al terminar | Sí | Las dos |
| **La mesa de trabajo** (práctica libre) | Trastienda, llavero | Primera llave tallada | Libre | No | No | Solo si la llave toca repaso | Las dos |
| **Golpe del día** | Portada | Fin de la parada 1 | 6 a 10 min | Pilotos sí, alarma general no | 12 por rueda y 30 al terminar | Sí | Las dos |
| **La ronda del sereno** (contrarreloj) | Trastienda | Ajuste activado y 10 llaves pulidas | 4 a 8 min | No | No | No | Las dos [U18] |
| **Taller** | Plano (cajas de escribir), trastienda (encargos y taller libre) | Cajas de escribir: con el taller preparado. Encargos y taller libre: fin de la parada 3 | Libre | No | Fijo | Sí | Escritorio |
| **Modo clásico** | Carrito del Tuerto, portada | Parada 0 | 10 a 20 min | Las del juego original | Monedero propio | No | Las dos |

- **Historia.** Paradas 0 a 15 y el Banco Central. El final: las fases 1 a 5 del Banco son las
  ruedas de la cámara acorazada (escritorio: escribir; web: montaje); después, la apertura de la
  cámara con sus 15 pestillos, el giro de la historia y la fase 6, «La caja del siglo no se abre:
  se escribe». En escritorio, el juego ejecuta tu programa y juega el atraco con él; en la web, un
  montaje y una invitación clara a la versión de escritorio. Las dos dan el rango 12.
- **El trabajito de la noche.** «La caja de la trastienda» con las llaves que tocan (3.7.4). Sin
  alarmas desde el principio. Oficio: 15 por rueda, +10 por llave desoxidada y 30 al terminar.
- **La mesa de trabajo.** En la trastienda de la Relojería La Puntual. Eliges una llave tallada (o
  una parada) y juegas ruedas sueltas hasta pulsar «Dejar la mesa». Sin alarmas, sin botín, pistas
  gratis. Solo mueve la llave si tocaba repaso: practicar en masa no engaña al calendario.
- **Golpe del día.** Una caja de 5 ruedas preparada para hoy: 2 de llaves que tocan repaso (o de las
  talladas más antiguas), 2 de la parada en curso y una **rareza del Escribano**, un comportamiento
  que sorprende (por ejemplo, que `"año".len()` vale 4, porque la ñ ocupa dos bytes). La semilla es
  la fecha y la partida: el mismo golpe para la misma partida y el mismo día. Cada golpe terminado
  pega un **sello** en el álbum del Cuaderno (40 diseños; después, una segunda tirada en otra
  tinta). **Sin rachas:** se cuenta el total, que nunca baja; los días que no se juega no existen.

  ```
  ╭─ Golpe del día ──────────────────────────────────────────╮
  │  5 ruedas, unos 8 minutos.                               │
  │  El Mercado, El Puerto y una rareza del Escribano.       │
  │                           [ Empezar el golpe del día ]   │
  ╰──────────────────────────────────────────────────────────╯
  ```

  Ya hecho: «Hecho. El de mañana estará a partir de las 4:00.»

- **La ronda del sereno.** Apagada por defecto: hasta activarla en Ajustes no aparece en ningún
  menú y sus dos insignias no cuentan en el estuche. 10 ruedas N1 y N2 de llaves pulidas, de tipos
  de elegir. El sereno hace su ronda con un farol que se apaga despacio, en lugar de un reloj que
  corre. Tiempo ×1, ×1,5 (por defecto), ×2 o ×3; pausa cuando quieras (el código se oculta
  mientras); sin destellos ni sonidos de urgencia. Sin pistas, sin alarmas, sin botín y sin oficio;
  no mueve las cajas de Leitner (la soltura no es memoria). Resultado contra tu propia marca, nunca
  contra otras personas.

  | Tipo de reto | Tiempo por rueda (×1) |
  |---|---|
  | T01 Opción múltiple | 30 s |
  | T02 Predecir la salida (con opciones) | 45 s |
  | T03 ¿Compila? (dos pasos) | 45 s |
  | T07 Elegir el tipo | 40 s |
  | T12 Señalar en el código | 30 s |

- **Taller (solo escritorio).** «Preparar el taller» detecta tu `rustc` e instala, con tu permiso,
  lo que falta para compilar de forma segura. Las cajas del distrito se pueden abrir escribiendo
  código real con pruebas ocultas (mismo pestillo, botín fijo, sin pilotos). Los encargos son los
  retos de las 14 etapas de la carpeta `examples/` del repositorio [U12]. El taller libre es un
  editor con tu `rustc`, sin reto. En la web, la trastienda enseña el taller con un candado y el
  texto «El taller compila tu código en tu ordenador. Está en la versión de escritorio. Mientras
  tanto, cada reto tiene "Abrir en el Playground oficial".»
- **Modo clásico.** Homenaje al juego de terminal original, que no se toca. Fuera del juego, ese
  original se juega en línea en `revientacajas-terminal.joseardiles.online` desde el MVP, y la web
  lo enlaza con «Jugar al modo clásico (terminal)» [usuario U05]. La **taquilla de la
  estación** es la primera caja del prólogo: el juego de adivinar del capítulo 2 del Libro con
  interfaz nueva. Tiene 3 cifras distintas y 6 intentos, como la hucha del terminal; si se acaban,
  enseña la combinación y pone otra, sin que se pierda nada [propuesta]. La **máquina del Tuerto** reproduce una noche con las reglas originales (5 cajas,
  60 monedas, estetoscopio a 40, silenciador a 30, 2 alarmas y te pillan) con su propio monedero,
  que no pasa al juego. En el Banco Central escribirás la cerradura de esta máquina.
- **Noches libres.** Tras el epílogo, la portada ofrece repaso, golpe del día, práctica,
  contrarreloj (si está activado), taller, cajas blindadas pendientes y repetir cualquier caja. El
  oficio sigue sumando estrellas. La ciudad queda iluminada según el llavero: un distrito con todas
  sus llaves sin óxido tiene todas sus ventanas encendidas.

[Detalle: modos de juego](plan/secciones/sistemas-de-juego.md#5-modos-de-juego)
y [cifras canónicas de los modos](plan/canon.md#d10-modos)

---

## 3.9 Barras de progreso e indicadores

### 3.9.1 Reglas comunes

- **Las calcula el núcleo** (en Rust) a partir de la partida; la interfaz solo las pinta. Así una
  barra nunca puede decir algo distinto de lo que sabe el juego.
- **Cada barra lleva su cifra en texto** y un nombre accesible: `role="progressbar"` con una frase
  completa para el lector de pantalla («Oficio: 3150; faltan 850 para Oído de estetoscopio»).
- **Con pocos datos, sin porcentajes:** con menos de 10 casos se escribe «3 de 7», no «43 %».
- **Cifras tabulares** (todas del mismo ancho, para que no bailen). Barras de latón sobre un raíl
  grabado. Nunca verde y rojo como único canal.
- **Siempre con una acción sugerida** cuando algo va flojo: «Te está costando: Repasar El Puerto».
- **Sin comparaciones con otras personas,** sin clasificaciones ni percentiles.
- **Sin rachas ni contadores que vuelvan a cero.**
- **Movimiento:** se rellenan en 320 ms solo cuando cambian por una acción del jugador; con
  movimiento reducido, cambian sin animación.

### 3.9.2 Catálogo completo

«Ruedas jugadas» cuenta cada primera presentación de una ranura, no las variantes que vuelven
tras un fallo.

| Indicador (id) | Qué mide | Fórmula | Dónde aparece | Cómo se ve |
|---|---|---|---|---|
| Ruedas (`ruedas_caja`) | Avance dentro de la caja | alineadas / ruedas de la caja | Barra de la caja en la cerradura; resumen | Discos vistos de canto bajo una cerca de latón: la actual con anillo de latón, la alineada con la muesca arriba y un punto circular, la que vuelve con un relojito. Texto: «Ruedas alineadas: 2 de 5» |
| Cola de ruedas (`cola_ruedas`) | Qué rueda vuelve y cuándo | posición de cada rueda en espera | Bajo las ruedas | Texto: «La rueda 3 vuelve después de la rueda 5» |
| Contador de cajas | Caja en curso del distrito | caja actual / cajas obligatorias, con la caja del distrito | Placa de la cerradura; portada | Texto en la placa: «Caja fuerte, caja 2 de 4» |
| Bolsa (`bolsa`) | Botín de esta caja sin cobrar | suma del botín de las ruedas alineadas; la mitad tras la alarma general | Barra superior en la caja | Cifra de latón «Bolsa 54»; cuenta hacia arriba en 600 ms |
| Alarmas (`alarmas_caja`) | Pilotos encendidos | encendidos / 3 | Barra superior en la caja | Tres pilotos: apagado, círculo de contorno; encendido, octógono rojo con ✕ que late 2 veces (3 en la alarma general), 500 ms por latido. Texto: «Alarmas: 1 de 3» |
| Monedas (`monedas`) | Monedero | monedas del monedero | Barra superior, mercado, trastienda | Moneda y cifra de latón «340 monedas» |
| Composición del botín | Qué se ganó y qué se perdió en la caja | ganado, perdido por alarmas, perdido por pistas | Resumen de la caja | Raíl con tres tramos: latón sólido, rayado diagonal y punteado, cada uno con su cifra debajo. Texto: «Botín de la caja: 66 de 75 posibles. Alarmas: −9.» |
| Cajas del distrito (`cajas_parada`) | Avance del distrito | obligatorias abiertas / 4; aparte, la caja blindada | Plano (anillo de la parada), ficha del distrito | Anillo con una muesca por caja obligatoria y una muesca discontinua para la blindada. Texto: «3 de 4 cajas» |
| Paradas terminadas (`paradas`) | Avance de la historia | pestillos retirados y parada 0, sobre 16 | Portada, expediente | Texto: «Vas por la parada 5 de la Línea 1» |
| Pestillos (`pestillos`) | Lo que falta para el Banco | retirados / 15; dorados aparte | Portada (la puerta), plano, ¿Quién juega?, expediente | En la portada, la puerta de la cámara (render 3D) con sus pestillos; en el resto, una tira de 15 pestillos. Texto: «4 de 15 pestillos retirados» |
| Avance del golpe (`avance_historia`) | Avance fino de la historia | ruedas obligatorias alineadas alguna vez / 226, en % entero | Expediente | Barra de latón con el % escrito al final |
| Llaves (`llaves`) | Estado del llavero | recuento por talla y por óxido | Llavero, plano (por parada), portada | Dibujo de cada llave (dientes, brillo, mancha) y su texto: «Mover: tallada, 2 de 3 dientes» |
| Llaves pulidas (`dominio_global`) | Lo aprendido de verdad | llaves dominadas / conceptos de las paradas abiertas (y sobre 148, en pequeño) | Expediente | Número grande y barra: «21 llaves pulidas de 58 abiertas (de 148 en todo el juego)» |
| Pulidas en esta parada (`dominio_parada`) | Dominio por distrito | dominadas / conceptos de la parada | Plano, llavero (por aro), expediente | Barra por parada en el expediente; en el plano, la lista «Llaves del distrito» |
| Oficio (`oficio`) | Esfuerzo acumulado | (puntos − umbral del rango) / (umbral siguiente − umbral del rango) | Portada (placa de nombre), expediente, resumen | Barra en la placa del carné: «Oficio 3150. Faltan 850 para Oído de estetoscopio» |
| Estrellas de oficio (`estrellas`) | Oficio tras el rango 12 | (puntos − 18 000) / 3000 | Placa de nombre | Estrellas de latón junto al rango |
| Llaves que piden repaso (`repaso_hoy`) | Repaso pendiente hoy | llaves que tocan (hasta el límite) y minutos = ruedas × 70 s redondeado hacia arriba al minuto, con una rueda por llave y sin contar las ruedas nuevas del repaso (canon d.12) | Portada, plano, llavero | Una línea tranquila: «3 llaves piden repaso. Unos 4 minutos.» y el botón «Repasar ahora»; en el plano, «2 llaves piden repaso» por parada |
| Próximo repaso (`proximo_repaso`) | Cuándo vuelve una llave | fecha del próximo repaso | Ficha de la llave | Texto: «Repaso el jueves» |
| Acierto al primer intento (`acierto_primer_intento`) | Precisión sin ayuda | acertadas al primer intento sin pistas / ruedas jugadas; por parada y global; últimos 30 días y total | Expediente | Barras por parada con la cifra y, si va flojo, una acción |
| Pistas (`uso_pistas`) | Cuánta ayuda se usa | % de ruedas con alguna pista, y por nivel | Expediente | Frase: «Pistas: estetoscopio 18 %, rayos X 6 %, chuleta 2 %» |
| Lo que recuerdas tras una semana (`retencion`) | Retención | aciertos en repasos de llaves en caja 3 o más / esos repasos; tendencia de 4 semanas | Expediente | Frase con tendencia: «81 % (sube desde el 72 % de hace un mes)»; si se dibuja, una línea de 4 puntos con su tabla |
| ¿Sabes lo que sabes? (`calibracion`) | Calibración | % de acierto con «Lo sé» frente a «Lo dudo» (últimas 100) | Expediente; aviso si «Lo sé» baja del 80 % | Frase: «Con “Lo sé” aciertas el 91 %. Con “Lo dudo”, el 58 %.» |
| Ideas a revisar (`malentendidos`) | Malentendidos activos | malentendidos elegidos 2 veces o más sin corregir después | Cuaderno, expediente | Lista con enlace: «Un String se copia al asignarlo» y «Ver el reto de contraste» |
| Lectura de errores (`lectura_errores`) | El oficio de leer a `rustc` | fichas leídas; mensajes originales; arreglos con `help:` sin pistas; en escritorio, mediana de compilaciones hasta compilar | Expediente | Cifras en renglones |
| Código real (`codigo_real`) | Programar de verdad (escritorio) | cajas del distrito escritas; encargos validados; pruebas propias que pasan | Expediente (solo escritorio) | Cifras en renglones |
| Tiempo de juego (`tiempo`) | Dedicación | minutos con la ventana activa y alguna acción en los 2 minutos anteriores | Expediente, diario | Texto «14 h 20 min». **Nunca** tiempo por rueda |
| Noches trabajadas (`noches_trabajadas`) | Constancia sin rachas | días de juego con al menos un repaso terminado; total que nunca baja | Expediente | Cifra: «31 noches trabajadas» |
| Golpes del día (`golpes_del_dia`) | Constancia sin rachas | total terminado | Expediente, álbum de sellos | Cifra y sellos pegados en el álbum |
| Insignias (`insignias`) | El estuche | conseguidas / visibles en tu plataforma; secretas aparte | Estuche, portada, expediente | «9 de 116 insignias en el estuche» y cuatro barras, una por metal |
| Progreso de cada insignia (`progreso_insignia`) | Lo que falta para una insignia | valor actual / objetivo de su condición | Estuche | Barra pequeña bajo el nombre, «6 de 10»; en su ficha, «Llevas 6 de 10 mensajes. Te faltan 4.» |
| Ajuste de las cerraduras (`ajuste_cerraduras`) | Qué hace el ajuste automático | más guiadas, normales o más exigentes | Expediente; resumen al cambiar | Una línea de texto |
| Colección (`coleccion`) | Cosméticos | poseídos / total, por categoría | Trastienda | «7 de 12 esmaltes» por pestaña |
| Obras de la ciudad (`obras`) | Mejoras pagadas | pagadas / 17 | Vista Ciudad | «5 de 17 obras» y los cambios visibles en la ciudad |
| Estado del taller | Si se puede compilar (escritorio) | `rustc` encontrado y destino instalado | Barra superior en escritorio | Piloto verde con ✓ «Taller listo»; piloto ámbar con reloj «Compilando» (un estado ocupado, no un aviso); triángulo ámbar con ! si falta algo; octógono rojo «Taller sin preparar» |
| Farol del sereno | Tiempo que queda en una rueda del contrarreloj | tiempo restante / tiempo de la rueda | Ronda del sereno | Un farol que se apaga despacio, con el tiempo también en texto para el lector |

### 3.9.3 Así se ven en las maquetas

![Portada de noche: menú, puerta de la cámara y pestillos (maqueta)](plan/maquetas/capturas/portada-noche.png)

*Portada de noche. A la izquierda, el menú con sus indicadores en una línea: dónde vas («El
Puerto, caja fuerte 2 de 4»), llaves que piden repaso e insignias. A la derecha, la puerta de la
cámara con sus pestillos y el texto «4 de 15 pestillos retirados». Con el canon, «Repasar llaves»
pasa a «Repasar ahora» con «3 llaves piden repaso. Unos 4 minutos.», «9 de 33» pasa a «9 de 116»
y «Empezar una partida nueva» pasa a «Cambiar de partida».*

![Plano de la Línea 1 de día: anillos de parada y tira de pestillos (maqueta)](plan/maquetas/capturas/plano-dia.png)

*Plano de día. Arriba, la tira de 15 pestillos; cada parada lleva un anillo con una muesca por caja
y su texto («4 de 4 cajas»); los cuatro estados de parada se distinguen por forma, no solo por
color. La ficha de El Puerto lista sus cajas y el estado de cada llave («Liberar: oxidada»). Con el
canon, «Leer el briefing otra vez» pasa a «Leer el plan del Jefe».*

### 3.9.4 La barra de oficio, en Rust

La barra de oficio se llena dentro del tramo del rango actual. En el rango 11 no hay barra: el
siguiente rango llega con el reto final, no con puntos. Compilado y probado con `rustc 1.100.0`,
edición 2024 (3 pruebas, 0 fallos). `Option` es el tipo de Rust para «puede que haya valor o no»;
el operador `?` devuelve `None` en cuanto falta el siguiente umbral.

```rust
//! La barra de oficio: cuánto falta para el siguiente rango.

/// Oficio necesario para los rangos 1 a 11 (el 12 llega con el reto final).
pub const UMBRALES_RANGO: [u32; 11] =
    [0, 150, 500, 1000, 1800, 2800, 4000, 5500, 7300, 9500, 12_500];

/// Relleno de la barra: (puntos ganados dentro del rango, puntos que tiene el tramo).
/// Devuelve `None` en el rango 11: el siguiente llega con el reto final, no con puntos.
pub fn barra_de_oficio(oficio: u32) -> Option<(u32, u32)> {
    let rango = UMBRALES_RANGO.iter().filter(|&&u| oficio >= u).count(); // de 1 a 11
    let desde = UMBRALES_RANGO[rango - 1];
    let hasta = *UMBRALES_RANGO.get(rango)?;
    Some((oficio - desde, hasta - desde))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ganzua_fina_a_medio_camino() {
        // 3150 puntos: rango 6 (Ganzúa fina, desde 2800); el 7 pide 4000.
        let (dentro, tramo) = barra_de_oficio(3150).unwrap();
        assert_eq!((dentro, tramo), (350, 1200));
        assert_eq!(tramo - dentro, 850); // «Faltan 850 para Oído de estetoscopio»
    }

    #[test]
    fn el_primer_rango_empieza_vacio() {
        assert_eq!(barra_de_oficio(0), Some((0, 150)));
    }

    #[test]
    fn el_rango_once_no_tiene_barra() {
        assert_eq!(barra_de_oficio(12_500), None);
        assert_eq!(barra_de_oficio(19_500), None);
    }
}
```

### 3.9.5 El expediente y el diario

El expediente (P19, `/expediente`) es una hoja de la Jefatura con renglones, no un panel de cifras
grandes con iconos. Tiene cuatro pestañas: Resumen, Llavero, Insignias y Diario.

```
┌─ Tu expediente ───────────────────────────────────────────────────────────────────────┐
│  [ Resumen ]  [ Llavero ]  [ Insignias ]  [ Diario ]                                   │
│                                                                                        │
│  Gato                                        Ganzúa fina                               │
│  «Con el favor del Escribano»                       Oficio 3150   ▰▰▰▱▱▱▱▱▱▱  faltan 850      │
│                                                                                        │
│  21 llaves pulidas de 58 abiertas (148 en todo el juego)                               │
│  5 de 15 pestillos     23 golpes del día     31 noches trabajadas                      │
│                                                                                        │
│  Acierto al primer intento (últimos 30 días)                                           │
│    1 Casilleros     ▰▰▰▰▰▰▰▰▱▱  82 %                                                   │
│    2 Mercado        ▰▰▰▰▰▰▰▱▱▱  74 %                                                   │
│    5 El Puerto      ▰▰▰▰▰▰▱▱▱▱  63 %   Te está costando: [ Repasar aquí ]              │
│                                                                                        │
│  Pistas: estetoscopio 18 %, rayos X 6 %, chuleta 2 %                                   │
│  Lo que recuerdas tras una semana: 81 % (sube desde el 72 % de hace un mes)            │
│  ¿Sabes lo que sabes?  Con «Lo sé» aciertas el 91 %. Con «Lo dudo», el 58 %.            │
│  Ideas a revisar: 2   «Un String se copia al asignarlo»  Ver el reto de contraste      │
│  Ajuste de las cerraduras: normales                                                    │
│  Tiempo de juego: 14 h 20 min                                                          │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

**El diario** solo muestra los días jugados: no hay calendario ni mapa de calor, porque marcarían
los huecos. «Ver el día» abre el detalle (cajas, ruedas, llaves que cambiaron, insignias, botín y
oficio). Se conservan 400 días con detalle; los más antiguos se resumen por mes.

```
┌─ Diario ───────────────────────────────────────────────── [ Diciembre de 2026 ▾ ] ─┐
│  Martes 15     52 min   El Puerto: 2 cajas. Repaso: 6 llaves (2 desoxidadas).        │
│                         Llaves talladas: 3. Insignia: Esta vez sí.   Ver el día      │
│  Domingo 13    18 min   Golpe del día (sello 12). Repaso: 4 llaves.                  │
│  Sábado 12     1 h 5    Cocheras del Tranvía terminadas. Pestillo 4 retirado.        │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

[Detalle: barras, expediente y diario](plan/secciones/sistemas-de-juego.md#7-barras-de-progreso-estadísticas-e-historial)
y [componentes que las dibujan](plan/secciones/ux-pantallas-y-componentes.md#c03-ruedas-progreso-de-una-caja)

---

## 3.10 Insignias: el estuche de la banda

Las insignias son los logros del juego. En la interfaz se dicen siempre «insignias» y viven en el
**estuche** (P18, `/insignias`), una caja forrada de terciopelo verde donde cada insignia se clava
con su fecha y su lugar. El **78 %** premia aprender: leer la ficha, usar la manivela, arreglar
tras fallar, admitir que no se sabe, repasar, leer el Libro, dominar llaves.

### 3.10.1 Reglas del estuche

| Metal (lo que ve el jugador) | Para qué | Insignias |
|---|---|---|
| Hierro | Primeros pasos y hábitos comunes | 43 |
| Latón | Distritos y hábitos sostenidos | 45 |
| Plata | Maestría | 20 |
| Pan de oro | Secretas (7), las dos del final y Trabajo de orfebre | 10 |

El metal nunca se distingue solo por el color (el latón y el pan de oro son dorados parecidos): cada
metal lleva además una **marca de forma en el aro** de la insignia, que se repite en el resumen por
metal del estuche y en el aviso **[canon K104]**: hierro, aro liso; latón, un filete; plata, aro
moleteado; pan de oro, doble filete con una estrella. Detalle visual en 5.6.4.

- **La rareza que ve el jugador es el metal**, nunca un porcentaje de jugadores que la tienen: el
  juego no te compara con otras personas (2.10.2) y los datos de uso, que solo comparte quien
  quiere, no representan a todos [usuario U04]; un porcentaje sacado de ellos engañaría
  **[canon K112]**. La
  columna «Rareza interna» del catálogo (común, poco común, rara, muy rara) es una estimación de
  diseño para equilibrar el catálogo [estimación]; desde la publicación del MVP se revisa también
  con los datos de uso de quien los comparte (6.11.6), sin enseñarla nunca en pantalla.
- **Las visibles** muestran nombre, condición tal cual y progreso («7 de 10»). **Las secretas**
  muestran solo «Insignia secreta: sigue jugando»; después del final, cada una enseña una pista de
  una línea que no destripa nada.
- **Lo que ninguna insignia exige:** velocidad (salvo las 2 del contrarreloj), días seguidos, una
  dificultad concreta ni jugar sin pistas en toda la partida.
- **Plataforma:** 7 son solo de escritorio y no cuentan en la web. Las 2 del contrarreloj no
  existen en el estuche mientras el modo esté apagado. Con el contrarreloj apagado, el total que ve
  el jugador es **116 en escritorio** y **109 en la web**.
- **Retroactivas:** si una actualización añade insignias, se evalúan con los contadores guardados y
  se entregan juntas con un único aviso.
- **El aviso nunca interrumpe una rueda:** «Insignia conseguida: Manos limpias». Si llega dentro de
  una caja, se celebra en la apertura y en el resumen. La insignia se clava con fecha y lugar:
  «Conseguida en El Puerto el 16 de diciembre». Sonido: un pin sobre terciopelo y tres notas de
  trompeta con sordina. Movimiento: escala de 0,9 a 1 en 160 ms y un único destello del metal (400
  ms); con movimiento reducido, aparece sin más.
- **Recompensas solo cosméticas:** títulos, trofeos, esmaltes, portadas del Cuaderno y anillas del
  llavero. Ninguna da monedas ni oficio.
- **Arte:** cada insignia es un SVG esmaltado (estilo *cloisonné*: hilo de metal que separa campos
  de esmalte) con su dibujo central (3 KB como mucho); el marco y el metal los pone el componente.
  El estuche tiene además una versión en render 3D de Blender (recurso ART-T07) para la entrega del
  Banco Central (v0.6).

### 3.10.2 Cuántas hay en cada entrega

| Momento | Insignias activas | Cuáles |
|---|---|---|
| H1a, prólogo interno | **3** | `primer_clac`, `ya_eres_de_la_banda`, `un_informe_no_una_nota` |
| H1, MVP (paradas 0 a 2) [usuario U03] | **12** | Las 3 anteriores, `lacre_y_bisagra`, `ojo_de_tasador`, `primera_vuelta_de_manivela`, `esta_vez_si`, `todavia`, `manos_limpias`, `escribano_o_inspectora`, `de_dia_y_de_noche` y `despues_del_timbre` (10 de 12 premian aprender) |
| H2, alfa (paradas 0 a 6) | **40** | Las 12 del MVP y 28 más alcanzables con el llavero, el repaso, el taller y las paradas 0 a 6. La lista concreta es [propuesta] de este capítulo (columna «Entra» del catálogo) |
| v0.3 a v0.5 | Crecen con cada entrega | Se activan las que ya se pueden cumplir |
| v0.6 y 1.0 | **118** | Todo el catálogo |

Reparto [propuesta] que resulta de la columna «Entra»:

| Entrega | Se añaden | Acumuladas |
|---|---|---|
| MVP | 12 | 12 |
| Alfa | 28 | 40 |
| v0.3 (paradas 7 a 9; también el golpe del día y sus sellos, y el modo clásico) | 38 | 78 |
| v0.4 (paradas 10 a 12) | 5 | 83 |
| v0.5 (paradas 13 a 15; también las obras de Herrumbre) | 16 | 99 |
| v0.6 (Banco Central, el taller completo, el contrarreloj y las que dependen del final o de catálogos completos) | 19 | 118 |

La regla de «Entra» se aplica tal cual, con una excepción a propósito: `vieja_escuela` y
`como_en_los_viejos_tiempos` podrían activarse en la alfa, porque la máquina del Tuerto (P36) llega
en H2, pero se activan en la v0.3 para no cambiar las 40 insignias de la alfa que fija el canon
(d.11).

| Categoría (en `logros.toml`) | Encabezado en el estuche | Insignias | Premian aprender | Forma en el estuche |
|---|---|---|---|---|
| Aprendizaje: distritos | Del golpe | 18 | 18 | Escudo |
| Aprendizaje: hábitos de quien aprende | De oficio | 24 | 24 | Círculo |
| Maestría | De maestría | 22 | 22 | Círculo |
| Perseverancia | De aguante | 17 | 14 | Círculo |
| Exploración | De calle | 12 | 5 | Círculo |
| Curiosidad | De mirón | 8 | 6 | Círculo |
| Secretos | Secretos | 7 | 2 | Rombo |
| Coleccionismo | De colección | 10 | 1 | Círculo |
| **Total** | | **118** | **92 (78 %)** | |

### 3.10.3 El estuche en las maquetas

![Estuche de insignias de noche (maqueta)](plan/maquetas/capturas/logros-noche.png)

*El estuche de noche. Arriba, el total y una barra por metal; a la izquierda, el estuche de
terciopelo con un filete de pan de oro; a la derecha, la ficha de la insignia elegida: nombre,
metal, cómo se consigue, estado con fecha y lugar, y su texto de ambiente («Ni estetoscopio ni
chuleta»). Las bloqueadas son huecos hundidos con la silueta de su forma; las que se cuentan
llevan una barrita «1 de 4». La maqueta usaba un catálogo provisional de 33 con otros nombres; vale
el catálogo de abajo, y el resumen por metal deja de decir «común» o «la más rara»: el metal dice
su papel.*

![Estuche de insignias de día, pantalla completa (maqueta)](plan/maquetas/capturas/logros-completo-dia.png)

*El estuche de día, completo. El terciopelo sigue oscuro también de día porque es un objeto, como
la placa de latón: un joyero sobre la mesa clara. El texto de dentro mantiene un contraste de
8,62:1.*

![Estuche de insignias en el móvil, de noche (maqueta)](plan/maquetas/capturas/movil-logros-noche.png)

*En el móvil, tres insignias por fila y la ficha debajo, como hoja inferior.*

### 3.10.4 Catálogo completo

Abreviaturas de «Recompensa»: **T** título, **Tr** trofeo de la trastienda, **E** esmalte del
dial, **Po** portada del Cuaderno, **A** anilla del llavero. Las condiciones usan los contadores y
hechos que registra el núcleo (apartado 3.13). «Entra» es la entrega en la que se activa: MVP y el
número de la alfa son canon; la lista concreta de la alfa y el resto de entregas son [propuesta]
(regla: entra en la primera entrega en que su condición se puede cumplir y su sistema existe).

#### Categoría: Aprendizaje, los distritos (18)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `ya_eres_de_la_banda` | Ya eres de la banda | Termina la Estación del Norte. | `ParadaTerminada { parada: 0 }` | Latón | Común | No | Tr carné de la banda; T «De la banda» | MVP (H1a) |
| `lacre_y_bisagra` | Lacre y bisagra | Termina el Barrio de los Casilleros. | `PestilloRetirado { parada: 1 }` | Latón | Común | No | Tr lacre de apartados; E «Lacre» | MVP |
| `ojo_de_tasador` | Ojo de tasador | Termina el Mercado de Pesos y Medidas. | `PestilloRetirado { parada: 2 }` | Latón | Común | No | Tr lupa de tasador | MVP |
| `lo_ultimo_sin_punto_y_coma` | Lo último, sin punto y coma | Termina la Calle de los Oficios. | `PestilloRetirado { parada: 3 }` | Latón | Común | No | Tr banco de trabajo en miniatura | Alfa |
| `la_palanca_de_freno` | La palanca de freno | Termina las Cocheras del Tranvía. | `PestilloRetirado { parada: 4 }` | Latón | Poco común | No | Tr billete de tranvía perforado | Alfa |
| `una_llave_un_dueno` | Una llave, un dueño | Termina El Puerto. | `PestilloRetirado { parada: 5 }` | Latón | Poco común | No | Tr llave patentada; T «Una llave, un dueño» | Alfa |
| `pase_de_visita` | Pase de visita | Termina el Archivo Municipal. | `PestilloRetirado { parada: 6 }` | Latón | Poco común | No | Tr pase de visita enmarcado | Alfa |
| `ficha_bien_rellena` | Ficha bien rellena | Termina la Jefatura. | `PestilloRetirado { parada: 7 }` | Latón | Poco común | No | Tr tu ficha de la Jefatura | v0.3 |
| `todas_las_rampas` | Todas las rampas | Termina Casino Oriente. | `PestilloRetirado { parada: 8 }` | Latón | Poco común | No | Tr ficha del Casino Oriente | v0.3 |
| `atencion_al_publico` | Atención al público | Termina el Ayuntamiento. | `PestilloRetirado { parada: 9 }` | Latón | Rara | No | Tr sello de goma del Ayuntamiento | v0.3 |
| `resguardo_en_mano` | Resguardo en mano | Termina el Gran Hotel Continental. | `PestilloRetirado { parada: 10 }` | Latón | Rara | No | Tr resguardo número 8 | v0.4 |
| `telegrama_devuelto` | Telegrama devuelto | Termina Correos y Telégrafos. | `PestilloRetirado { parada: 11 }` | Latón | Rara | No | Tr telegrama enmarcado | v0.4 |
| `insignia_de_gremio` | Insignia de gremio | Termina el Barrio de los Gremios. | `PestilloRetirado { parada: 12 }` | Latón | Rara | No | Tr insignia del gremio | v0.4 |
| `hilo_de_laton` | Hilo de latón | Termina la Torre del Reloj. | `PestilloRetirado { parada: 13 }` | Latón | Rara | No | Tr engranaje de la torre | v0.5 |
| `ensayo_general` | Ensayo general | Termina La Maqueta. | `PestilloRetirado { parada: 14 }` | Latón | Rara | No | Tr maqueta del Banco | v0.5 |
| `la_cinta_arranca` | La cinta arranca | Termina La Conservera del Muelle. | `PestilloRetirado { parada: 15 }` | Latón | Rara | No | Tr lata «La Ruta de Escape» | v0.5 |
| `el_golpe_del_siglo` | El golpe del siglo | Abre la cámara del Banco Central. | `CamaraAbierta` | Pan de oro | Rara | No | Tr cerradura a medio hacer; E «Pan de oro» | v0.6 |
| `la_siguiente_caja` | La siguiente caja | Escribe y compila tu propia cerradura en el reto final (escritorio). | `FinalSuperado { modo: Escritura }` | Pan de oro | Muy rara | No | T «Maestría cerrajera» (o «Maestra cerrajera», «Maestro cerrajero») | v0.6 |

#### Categoría: Aprendizaje, los hábitos de quien aprende (24)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `un_informe_no_una_nota` | Una ficha, no una nota | Lee entera tu primera ficha del Escribano. | `fichas_leidas >= 1` | Hierro | Común | No | T «Buena lectura de fichas» | MVP (H1a) |
| `con_su_permiso` | Con su permiso | Lee enteras 50 fichas del Escribano. | `fichas_leidas >= 50` | Latón | Poco común | No | Po «Papel de oficio» | v0.3 |
| `lector_de_letra_pequena` | Letra pequeña | Lee 10 mensajes originales de `rustc` completos. | `mensajes_originales_leidos >= 10` | Latón | Poco común | No | T «Letra pequeña» | Alfa |
| `traduccion_jurada` | Traducción jurada | Lee el mensaje original de 25 códigos de error distintos. | `len(codigos_originales) >= 25` | Plata | Rara | No | Po «Diccionario» | v0.3 |
| `amigo_del_escribano` | Con el favor del Escribano | Arregla 10 errores aplicando la sugerencia `help:`, sin pistas. | `arreglos_con_help_sin_pistas >= 10` | Latón | Poco común | No | T «Con el favor del Escribano» | Alfa |
| `primera_vuelta_de_manivela` | Primera vuelta de manivela | Recorre una lámina entera con la manivela. | `len(guiones_completos) >= 1` | Hierro | Común | No | T «Mano en la manivela» | MVP |
| `mecanico_de_laminas` | Mecánico de láminas | Recorre enteros con la manivela 30 guiones de lámina distintos. | `len(guiones_completos) >= 30` | Latón | Poco común | No | Po «Papel de calco» | v0.3 |
| `marcha_atras` | Marcha atrás | Usa «Paso atrás» 20 veces para volver a mirar un paso de una lámina. | `pasos_atras >= 20` | Hierro | Común | No | T «Sin prisa» | v0.3 |
| `esta_vez_si` | Esta vez sí | Alinea una rueda que habías fallado, después de leer su ficha. | `ruedas_tras_fallo_con_ficha >= 1` | Hierro | Común | No | T «Esta vez sí» | MVP |
| `cada_error_una_leccion` | Cada error, una lección | Alinea 25 ruedas que habías fallado, después de leer su ficha. | `ruedas_tras_fallo_con_ficha >= 25` | Latón | Poco común | No | Po «Lápiz de Ferrán» | Alfa |
| `estabas_seguro` | Lo dabas por hecho | Falla marcando «Lo sé», lee la explicación y acierta la variante. | `hipercorrecciones >= 1` | Hierro | Común | No | T «Apuntado» | Alfa |
| `todavia` | Todavía | Pulsa «No lo sé todavía», lee la explicación y acierta la variante sin pistas. | `no_lo_se_y_luego_bien >= 1` | Hierro | Común | No | T «Todavía» | MVP |
| `honradez_de_oficio` | Honradez de oficio | Pulsa «No lo sé todavía», lee la explicación y acierta la variante sin pistas 10 veces. | `no_lo_se_y_luego_bien >= 10` | Latón | Poco común | No | T «Honradez de oficio» | Alfa |
| `explicamelo_como_a_ferro` | Explícamelo como a Ferro | Acierta 10 preguntas del porqué. | `porques_acertados >= 10` | Hierro | Común | No | T «Buena explicación» | Alfa |
| `raton_de_biblioteca` | Ratón de biblioteca | Abre el Libro desde 10 secciones distintas. | `len(libro_secciones) >= 10` | Hierro | Poco común | No | Po «Piel de archivo» | Alfa |
| `el_libro_entero` | El Libro entero | Abre todas las secciones del Libro que enlaza el juego. | `libro_secciones` contiene la lista `secciones_enlazadas` | Plata | Rara | No | T «Del Libro» | v0.6 |
| `etiquetas_de_equipaje` | Etiquetas de equipaje | Abre 25 términos distintos del glosario. | `len(glosario_terminos) >= 25` | Hierro | Poco común | No | T «Con vocabulario» | v0.3 |
| `escribano_o_inspectora` | ¿Escribano o inspectora? | Clasifica bien 10 situaciones entre «no compila» y «se detiene al ejecutar». | `clasificaciones_compilar_ejecutar_bien >= 10` | Hierro | Común | No | T «Ojo clínico» | MVP |
| `procura_que_no_nos_veamos` | Procura que no nos veamos | Ve a la inspectora Montero explicar 5 pánicos distintos. | `len(panicos_vistos) >= 5` | Hierro | Poco común | No | T «Trato con Montero» | v0.3 |
| `y_por_que_no_la_otra` | ¿Y por qué no la otra? | Abre la explicación de alguna opción que no elegiste en 15 ruedas. | `distractores_explorados >= 15` | Hierro | Poco común | No | T «Curiosidad de oficio» | v0.3 |
| `hay_mas_de_un_camino` | Hay más de un camino | Tras arreglar un error, mira los otros arreglos válidos 5 veces. | `otros_arreglos_vistos >= 5` | Hierro | Poco común | No | T «Hay más de un camino» | v0.3 |
| `ahora_si_lo_veo` | Ahora sí lo veo | Corrige una idea a revisar que el juego te había anotado en el Cuaderno. | `malentendidos_corregidos >= 1` | Latón | Poco común | No | T «Ahora sí lo veo» | Alfa |
| `sin_chuleta` | Sin chuleta | Acierta sin pistas las dos preguntas finales del plan del Jefe en 5 distritos. | `len(planes_sin_chuleta) >= 5` | Hierro | Poco común | No | T «Sin chuleta» | v0.3 |
| `cuaderno_al_dia` | Cuaderno al día | Relee en el Cuaderno el apunte de 10 conceptos. | `len(cuaderno_apuntes_leidos) >= 10` | Hierro | Poco común | No | T «Cuaderno al día» | v0.3 |

#### Categoría: Maestría (22)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `primera_talla` | Primera talla | Talla tu primera llave. | Hecho `LlaveTallada` (la primera) | Hierro | Común | No | T «Con llave propia» | Alfa |
| `primer_brillo` | Primer brillo | Pule tu primera llave. | Hecho `LlavePulida` (la primera) | Latón | Común | No | A «Anilla de latón» | Alfa |
| `diez_llaves_pulidas` | Diez llaves pulidas | Pule 10 llaves. | `llaves_pulidas_alguna_vez >= 10` | Latón | Poco común | No | T «Llavero en marcha» | Alfa |
| `bien_guardada` | Bien guardada | Lleva una llave a consolidada. | Hecho `LlaveConsolidada` | Latón | Poco común | No | T «Memoria de archivo» | v0.3 |
| `aro_completo` | Aro completo | Pule todas las llaves de un distrito. | Alguna parada con todas sus llaves `pulida_alguna_vez` | Plata | Poco común | No | A «Cadena de reloj» | Alfa |
| `el_oficio` | El oficio | Pule todas las llaves de las paradas 1 a 4. | Todas las llaves de las paradas 1 a 4 `pulida_alguna_vez` | Plata | Rara | No | T «Con oficio» | v0.3 |
| `las_reglas` | Las reglas | Pule todas las llaves de las paradas 5 a 9. | Igual, paradas 5 a 9 | Plata | Rara | No | A «Anilla de plata» | v0.3 |
| `el_plan` | El plan | Pule todas las llaves de las paradas 10 a 15. | Igual, paradas 10 a 15 | Plata | Rara | No | T «Con plan» | v0.5 |
| `llavero_de_maestro` | Llavero de maestro | Pule todas las llaves del juego. | Todas las llaves `pulida_alguna_vez` | Plata | Muy rara | No | A «Anilla de pan de oro» | v0.6 |
| `ni_un_prestamo_de_mas` | Ni un préstamo de más | Pule todas las llaves de la sala «Ventanillas de consulta» del Archivo (préstamos). | Conceptos `C06.*` `pulida_alguna_vez` | Plata | Poco común | No | T «Ni un préstamo de más» | Alfa |
| `ni_un_byte_partido` | Ni un byte partido | Pule todas las llaves de la «Sala de recortes» del Archivo (*slices* y texto). | Conceptos `C07.*` `pulida_alguna_vez` | Plata | Poco común | No | T «Ni un byte partido» | v0.3 |
| `ni_una_referencia_colgando` | Ni una referencia colgando | Pule todas las llaves de la Torre del Reloj. | Conceptos `C14.*` `pulida_alguna_vez` | Plata | Rara | No | A «Anilla de la Torre» | v0.5 |
| `manos_limpias` | Manos limpias | Abre una caja sin pedir ninguna pista. | `CajaAbierta { pistas: 0 }` | Plata | Común | No | T «Manos limpias» | MVP |
| `ni_una_sola_alarma` | Ni una sola alarma | Abre una caja del distrito sin alarmas y sin pistas. | `CajaDistritoAbierta { alarmas: 0, pistas: 0 }` | Latón | Poco común | No | T «Ni una sola alarma» | Alfa |
| `noche_sin_alarmas` | Noche sin alarmas | Termina un distrito sin que salte ninguna alarma en sus cajas. | `PestilloRetirado` con `alarmas_total == 0` en esa parada | Plata | Rara | No | T «Ni un ruido» | v0.3 |
| `se_lo_que_se` | Sé lo que sé | De tus últimas 40 respuestas marcadas «Lo sé», acierta 36 o más. | Ventana de 40 «Lo sé» con 36 aciertos o más | Plata | Rara | No | T «Sé lo que sé» | v0.3 |
| `nada_en_el_apartado` | Nada en el apartado | Acierta sin pistas 5 ruedas distintas que piden manejar un `None` sin `unwrap()`. | `len(ruedas_none_sin_unwrap) >= 5` | Hierro | Poco común | No | T «La inspectora no vino» | v0.3 |
| `cazaimpostores` | Cazaimpostores | En La Maqueta, descubre con tus pruebas a todos los impostores de la caja del distrito. | Hecho `ImpostoresDescubiertos { todos: true }` | Plata | Rara | No | T «Cazaimpostores» | v0.5 |
| `doble_comprobacion` | Doble comprobación | Escribe (o monta, en la web) 10 pruebas que pasen en La Maqueta. | `pruebas_propias_pasadas >= 10` | Plata | Poco común | No | T «Yo compruebo» | v0.5 |
| `codigo_real` | Código real | Abre una caja del distrito escribiendo el código (escritorio). | `CajaDistritoAbierta { modo: Escritura }` | Plata | Poco común | No | T «Código real» | Alfa |
| `todo_a_mano` | Todo a mano | Abre en modo escritura todas las cajas del distrito que lo admiten (escritorio). | Todas las cajas que admiten escritura, abiertas en ese modo | Plata | Muy rara | No | T «Todo a mano» | v0.6 |
| `trabajo_de_orfebre` | Trabajo de orfebre | Consigue pan de oro en todos los criterios de la rúbrica del Banco Central (escritorio). | Hecho `RubricaBanco { todo_pan_de_oro: true }` | Pan de oro | Muy rara | No | T «Orfebre de cerraduras» | v0.6 |

#### Categoría: Perseverancia (17)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `primer_clac` | Primer clac | Abre tu primera caja. | `cajas_abiertas >= 1` | Hierro | Común | No | T «Primer clac» | MVP (H1a) |
| `cien_ruedas` | Cien ruedas | Alinea 100 ruedas. | `ruedas_alineadas >= 100` | Hierro | Común | No | T «Cien ruedas» | Alfa |
| `quinientas_ruedas` | Quinientas ruedas | Alinea 500 ruedas. | `ruedas_alineadas >= 500` | Latón | Rara | No | T «Quinientas ruedas» | v0.3 |
| `despues_del_timbre` | Después del timbre | Abre una caja en la que sonó la alarma general. | `CajaAbierta { alarma_general: true }` | Hierro | Común | No | T «Después del timbre» | MVP |
| `una_marcha_mas_corta` | Una marcha más corta | Acepta «Bajar una marcha» y termina esa caja. | `BajarMarchaAceptada` y después `CajaAbierta` de la misma caja | Hierro | Poco común | No | T «A mi ritmo» | Alfa |
| `se_ve_mejor_asi` | Se ve mejor así | Termina un refuerzo de Reme y acierta la siguiente rueda de ese concepto. | `refuerzos_aprovechados >= 1` | Hierro | Común | No | T «Se ve mejor así» | Alfa |
| `cliente_del_tuerto` | Cliente del Tuerto | Alinea una rueda en la que usaste las tres pistas. | `RuedaAlineada { pista: 3 }` | Hierro | Común | No | T «Cliente del Tuerto» | Alfa |
| `el_trabajito_de_la_noche` | El trabajito de la noche | Termina tu primer repaso. | `repasos_terminados >= 1` | Hierro | Común | No | T «Del turno de noche» | Alfa |
| `quitar_el_oxido` | Quitar el óxido | Desoxida 10 llaves. | `llaves_desoxidadas >= 10` | Hierro | Común | No | T «Quitaóxidos» | Alfa |
| `lija_fina` | Lija fina | Desoxida 100 llaves. | `llaves_desoxidadas >= 100` | Latón | Rara | No | E «Herrumbre noble» | v0.4 |
| `sin_oxido` | Sin óxido | Deja tu llavero sin ninguna llave oxidada, con al menos 30 llaves talladas. | Al terminar un repaso o al cambiar de día: 30 talladas o más y 0 oxidadas | Plata | Poco común | No | T «Sin óxido» | v0.3 |
| `de_vuelta_en_herrumbre` | De vuelta en Herrumbre | Vuelve después de 14 días o más y termina la puesta al día. | `PuestaAlDiaTerminada { ausencia_dias >= 14 }` | Hierro | Poco común | No | T «De vuelta» | v0.3 |
| `cliente_de_la_casa` | Cliente de la casa | Termina 10 golpes del día, los días que quieras. | `golpes_del_dia >= 10` | Hierro | Común | No | T «Cliente de la casa» | v0.3 |
| `mesa_reservada` | Mesa reservada | Termina 50 golpes del día. | `golpes_del_dia >= 50` | Latón | Rara | No | T «Mesa reservada» | v0.3 |
| `lo_duro_hecho` | Lo duro, hecho | Termina El Puerto, el Archivo Municipal y la Torre del Reloj. | Pestillos 5, 6 y 13 retirados | Latón | Rara | No | T «Lo duro, hecho» | v0.5 |
| `con_soltura` | Con soltura | Aprueba una prueba de acceso o un examen de acceso. | `PruebaAccesoAprobada` o `ExamenAprobado` | Latón | Poco común | No | T «Con soltura» | Alfa |
| `desastre_arreglado` | Desastre arreglado | Arregla 5 desastres del Palanca. | `desastres_palanca_arreglados >= 5` | Latón | Común | No | T «Arregladesastres» | v0.3 |

#### Categoría: Exploración (12)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `herrumbre_desde_arriba` | Herrumbre desde arriba | Abre la vista Ciudad del plano. | `Exploracion::VistaCiudad` | Hierro | Común | No | T «Del vecindario» | v0.5 |
| `de_dia_y_de_noche` | De día y de noche | Abre una caja con el modo noche y otra con el modo día. | `modos_color_con_caja` contiene noche y día | Hierro | Común | No | T «De día y de noche» | MVP |
| `fin_de_trayecto` | Fin de trayecto | Lee el plan del Jefe de las 16 paradas. | `len(planes_vistos) == 16` | Latón | Rara | No | T «Fin de trayecto» | v0.5 |
| `el_equipo` | El equipo | Prepara el taller: Rust encontrado y destino `wasm32-wasip1` instalado (escritorio). | Hecho `TallerPreparado` | Hierro | Poco común | No | T «Con equipo» | Alfa |
| `del_juego_al_codigo` | Del juego al código | Ejecuta tu primera etapa de `examples/` desde el taller (escritorio). | Hecho `EtapaEjecutada` | Hierro | Poco común | No | T «Del juego al código» | v0.6 [U12] |
| `la_ruta_completa` | La ruta completa | Valida al menos un encargo en cada una de las 14 etapas (escritorio). | `len(etapas_con_encargo) == 14` | Plata | Muy rara | No | T «La ruta completa» | v0.6 [U12] |
| `fuera_de_casa` | Fuera de casa | Abre un reto en el Playground oficial de Rust. | `Exploracion::Playground` | Hierro | Poco común | No | T «Fuera de casa» | v0.3 |
| `vieja_escuela` | Vieja escuela | Abre el modo clásico (la máquina del Tuerto). | `Exploracion::Clasico` | Hierro | Común | No | T «Vieja escuela» | v0.3 (retraso a propósito, 3.10.2) |
| `como_en_los_viejos_tiempos` | Como en los viejos tiempos | Termina una noche en la máquina del Tuerto con el rango «Leyenda del hampa». | `NocheClasica { rango: 4 }` | Latón | Rara | No | T «Leyenda clásica» | v0.3 (retraso a propósito, 3.10.2) |
| `carpeta_de_laminas` | La carpeta de láminas | Vuelve a ver 10 láminas desde las Láminas del Cuaderno. | `len(laminas_cuaderno) >= 10` | Hierro | Poco común | No | T «De archivo» | v0.6 |
| `la_ronda_del_sereno` | La ronda del sereno | Termina una ronda contrarreloj (solo con el modo activado). | `ContrarrelojTerminada` | Hierro | Poco común | No | T «De ronda» | v0.6 [U18] |
| `sereno_de_oficio` | Sereno de oficio | Acierta 9 de 10 en una ronda con el tiempo ×1. | `ContrarrelojTerminada { aciertos >= 9, multiplicador: 100 }` | Latón | Rara | No | T «Sereno de oficio» | v0.6 [U18] |

#### Categoría: Curiosidad (8)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `las_tripas_del_escribano` | Las tripas del Escribano | Usa «Ver cómo está hecho» y abre la función que evaluó tu respuesta. | `len(funciones_nucleo_vistas) >= 1` | Hierro | Poco común | No | T «Ojo para los engranajes» | v0.3 |
| `lector_de_codigo_fuente` | Código fuente a la vista | Abre 10 funciones distintas del núcleo con «Ver cómo está hecho». | `len(funciones_nucleo_vistas) >= 10` | Latón | Rara | No | T «Código fuente a la vista» | v0.3 |
| `la_version_larga` | La versión larga | Abre la explicación larga de 5 códigos de error en el índice oficial. | `len(explicaciones_largas) >= 5` | Hierro | Poco común | No | T «La versión larga» | v0.3 |
| `notas_al_margen` | Notas al margen | Lee 10 avisos del Escribano (sus notas a lápiz). | `avisos_leidos >= 10` | Hierro | Poco común | No | T «Notas al margen» | v0.3 |
| `clic_clic` | Clic-clic | Toca a Ferro 5 veces seguidas. | `toques_ferro_seguidos >= 5` | Hierro | Común | No | T «Amistad de cuerda» | v0.3 |
| `gente_de_oficio` | Gente de oficio | Lee los créditos hasta el final. | `Exploracion::CreditosCompletos` | Hierro | Poco común | No | T «Gente de oficio» | v0.6 |
| `el_cuaderno_del_jefe` | El cuaderno del Jefe | Lee el código que decide tus repasos (se abre tras La Conservera). | `Lectura::CuadernoDelJefe` | Latón | Rara | No | T «El cuaderno del Jefe, leído» | v0.5 |
| `diccionario_de_bolsillo` | Diccionario de bolsillo | Abre todas las entradas del glosario. | `glosario_terminos` contiene la lista `glosario` | Latón | Rara | No | T «Diccionario de bolsillo» | v0.6 |

#### Categoría: Secretos (7)

Todas de pan de oro y ocultas. Se cumplen con una interacción opcional del mundo, salvo «Leer el
plano» y «Vuelta al cero». La descripción solo se ve al conseguirlas.

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `leer_el_plano` | Leer el plano | Encuentra las 6 pistas del giro antes del final. | Las 6 pistas del giro vistas («Mirar de cerca») antes de `FinalSuperado` | Pan de oro | Muy rara | Sí | T «Lo sabía» | v0.6 |
| `me_debes_un_cafe` | Me debes un café | Después del final, visita la Jefatura de noche. | `EscenaSecreta("cafe_montero")` | Pan de oro | Rara | Sí | T «Del café de Montero» | v0.6 |
| `vuelta_al_cero` | Vuelta al cero | En la portada, lleva el dial al cero tres veces seguidas. (Son tres pulsaciones seguidas en la marca 0 de la esfera, con puntero o con el dedo, o la tecla `0` tres veces.) | Hecho `DialCeroTriple` (revela el logo ASCII original) | Pan de oro | Rara | Sí | T «Vuelta al cero» | v0.6 |
| `un_cangrejo_conocido` | Un cangrejo conocido | Encuentra al primo de Ferro en La Conservera. | `EscenaSecreta("primo_de_ferro")` (guiño a Ferris, la mascota de Rust) | Pan de oro | Rara | Sí | T «Familia de Ferro» | v0.5 |
| `herrumbre` | Herrumbre | Pregunta a Reme por el nombre de la ciudad. | `EscenaSecreta("nombre_ciudad")` | Pan de oro | Poco común | Sí | T «Rust, en castellano» | v0.3 |
| `el_palanca_ensaya` | El Palanca ensaya | En La Maqueta, ayuda al Palanca a escribir su primera prueba. | `EscenaSecreta("palanca_prueba")` (escena opcional con un reto de completar una prueba) | Pan de oro | Rara | Sí | T «Profe del Palanca» | v0.5 |
| `la_ultima_pagina` | La última página | Lee la última página del Libro abierto en el taller de Ferrán. | `EscenaSecreta("ultima_pagina")` | Pan de oro | Rara | Sí | T «La última página» | v0.6 |

#### Categoría: Coleccionismo (10)

| Id | Nombre | Descripción | Condición | Metal | Rareza interna | Oculta | Recompensa | Entra |
|---|---|---|---|---|---|---|---|---|
| `esmalte_nuevo` | Esmalte nuevo | Ponle al dial un esmalte distinto del de serie. | Esmalte equipado distinto de `verde_botella` | Hierro | Común | No | La propia insignia | Alfa |
| `carta_de_esmaltes` | Carta de esmaltes | Consigue 8 esmaltes del dial. | `len(esmaltes_poseidos) >= 8` | Latón | Rara | No | T «Carta de esmaltes» | v0.4 |
| `placas_de_fabricante` | Placas de fabricante | Consigue todas las placas. | `len(placas_poseidas) == 10` | Latón | Muy rara | No | T «Coleccionismo de placas» | v0.6 |
| `album_de_sellos` | Álbum de sellos | Reúne 10 sellos del golpe del día. | `len(sellos) >= 10` | Hierro | Común | No | La propia insignia | v0.3 |
| `album_completo` | Álbum completo | Reúne los 40 sellos. | `len(sellos) >= 40` | Latón | Rara | No | T «Filatelia de Herrumbre» | v0.3 |
| `estuche_a_medias` | Estuche a medias | Consigue 30 insignias. | `len(logros) >= 30` | Latón | Poco común | No | T «Estuche a medias» | v0.3 |
| `estuche_lleno` | Estuche lleno | Consigue todas las insignias que no son secretas (las de tu plataforma). | Todas las visibles de la plataforma | Plata | Muy rara | No | T «Estuche lleno» | v0.6 |
| `cuaderno_lleno` | Cuaderno lleno | Talla todas las llaves: un apunte por concepto. | 148 llaves talladas | Latón | Rara | No | Po «Marmoleado» | v0.5 |
| `vecino_de_herrumbre` | Vecino de Herrumbre | Paga 5 obras de la ciudad. | `len(obras) >= 5` | Hierro | Poco común | No | T «Del barrio» | v0.5 |
| `todas_las_farolas` | Todas las farolas | Paga todas las obras de Herrumbre. | `len(obras) == 17` | Latón | Muy rara | No | T «Mecenazgo de Herrumbre» | v0.5 |

**Recuento por metal y categoría** (comprobado con un script sobre las tablas en la sección de
sistemas):

| Categoría | Total | Hierro | Latón | Plata | Pan de oro | Solo escritorio |
|---|---|---|---|---|---|---|
| Aprendizaje: distritos | 18 | 0 | 16 | 0 | 2 | 1 |
| Aprendizaje: hábitos | 24 | 15 | 7 | 2 | 0 | 0 |
| Maestría | 22 | 2 | 4 | 15 | 1 | 3 |
| Perseverancia | 17 | 10 | 6 | 1 | 0 | 0 |
| Exploración | 12 | 8 | 3 | 1 | 0 | 3 |
| Curiosidad | 8 | 5 | 3 | 0 | 0 | 0 |
| Secretos | 7 | 0 | 0 | 0 | 7 | 0 |
| Coleccionismo | 10 | 3 | 6 | 1 | 0 | 0 |
| **Total** | **118** | **43** | **45** | **20** | **10** | **7** |

### 3.10.5 Textos de ambiente

Cada insignia conseguida enseña una frase de Herrumbre en su ficha. Ejemplos:

| Insignia | Metal | Texto de ambiente |
|---|---|---|
| Primer clac | Hierro | Todos empezamos por la taquilla de la estación. |
| Manos limpias | Plata | Ni estetoscopio ni chuleta. |
| Letra pequeña | Latón | El Escribano te saluda con la cabeza. |
| Una llave, un dueño | Latón | Ya sabes quién tiene cada llave. |
| Pase de visita | Latón | Mirar sin tocar también es un oficio. |
| Nada en el apartado | Hierro | La inspectora no tuvo que venir. |
| Doble comprobación | Plata | Montero toma nota. |
| Sin óxido | Plata | Brillan como el primer día. |
| Desastre arreglado | Latón | El Palanca no te lo agradece. Todavía. |
| Noche sin alarmas | Plata | Ni un ruido. |
| Leer el plano | Pan de oro | Lo sabías. |
| La siguiente caja | Pan de oro | Herrumbre vuelve a tener quien haga cerraduras. |

### 3.10.6 Cómo se escriben en el contenido

Las insignias se declaran en `contenido/logros.toml` (TOML es un formato de texto sencillo, el
mismo de `Cargo.toml`). El núcleo las evalúa con **9 tipos de condición**: contador, conjunto,
conjunto que contiene una lista, hecho con filtro, estado, todas, alguna, secuencia y
personalizada. La validación automática del contenido comprueba que cada contador, hecho y
recompensa existe y que ninguna insignia visible es imposible en su plataforma. El formato
completo, con ejemplos, está en la sección de sistemas de juego
([sistemas §6.11](plan/secciones/sistemas-de-juego.md#611-formato-en-contenidologrostoml)).

[Detalle: catálogo de insignias con iconos](plan/secciones/sistemas-de-juego.md#6-catálogo-de-logros-insignias),
[cifras canónicas](plan/canon.md#d11-insignias-número-categorías-metales-y-rareza)
y [la maqueta del estuche](plan/secciones/maquetas.md#7-insignias-logroshtml)

---

## 3.11 Recompensas cosméticas

### 3.11.1 Principios

1. **Solo piel.** Ningún cosmético cambia la dificultad, la información ni la legibilidad.
2. **Nunca tocan el código ni los colores con significado** (sintaxis, estados de la memoria,
   éxito y error, foco). El dial cambia el esmalte de su anillo; la aguja, los números y la esfera
   de marfil, lo que se lee, no cambian.
3. **Contraste alto y colores para daltonismo mandan:** con esos ajustes activos, los cosméticos de
   color se sustituyen por su versión accesible y la trastienda lo avisa.
4. **Vista previa en vivo** en los dos modos de color antes de comprar o equipar.
5. **Se equipan en la trastienda** de la Relojería La Puntual (P35, `/trastienda`) y se quitan
   cuando se quiera.

### 3.11.2 Categorías

| Categoría | Qué cambia | Piezas | Cómo se ganan |
|---|---|---|---|
| Esmaltes del dial | Color del anillo esmaltado del dial (portada y cajas) | 12 | De serie; 3 por insignias; 1 por rango; 7 en el mercado |
| Placas de nombre | La placa de latón con tu alias y rango | 10 | De serie; 3 por rangos; 6 en el mercado |
| Marcos de retrato | Marco de la silueta del jugador | 8 | 3 por rangos; 5 en el mercado |
| Pañuelos | Pañuelo de la silueta | 13 | 4 lisos al empezar (Latón, Granate, Azul telégrafo y Cardenillo); 1 por rango; 8 estampados en el mercado |
| Sonidos del dial | El tic del trinquete al elegir | 5 | De serie; 4 en el mercado. Misma duración y volumen máximo; con Modo calma, el de serie |
| Accesorios de Ferro | Gorrito, auriculares, monóculo, llave, bufanda, farolillo... | 8 | 4 por rangos; 4 en el mercado. Nunca tapan lo que Ferro señala |
| Terciopelos del estuche | Fondo del estuche de insignias | 4 | De serie (verde); 3 en el mercado |
| Esmaltes de la interfaz | Superficies de toda la interfaz | 2 | Mercado, con contraste verificado |
| Obras de Herrumbre | Mejoras visibles en la vista Ciudad | 17 | Mercado |
| Títulos | Línea bajo el alias | Unos 110 | Insignias y rangos; se elige uno o ninguno |
| Trofeos de la trastienda | Objetos en la estantería | 17 | Uno por distrito y el del Banco |
| Portadas del Cuaderno | Tapa y guardas del Cuaderno | 7 | De serie; 6 por insignias de aprendizaje |
| Anillas del llavero | El aro que une las llaves | 6 | De serie; 5 por insignias de maestría |
| Sellos | Álbum del golpe del día | 40 y una segunda tirada | Golpe del día |

### 3.11.3 Esmaltes de la interfaz

Cambian solo las tres superficies (fondo, paneles y ventanilla de código); los colores de texto y
de significado son los de siempre. El contraste se verificó con la fórmula de las WCAG 2.x (las
pautas internacionales de accesibilidad web).

| Esmalte | Modo | Fondo, paneles, ventanilla | Peor contraste del texto principal | Nota |
|---|---|---|---|---|
| De serie, «Esmalte de noche» | Noche | `#16332C`, `#1F433A`, `#0F2621` | 11,13:1 | Verde botella |
| De serie, «Esmalte de oficina» | Día | `#D8E4DC`, `#EEF4EF`, `#F6F9F4` | 11,88:1 | Celadón |
| Azul telégrafo | Noche | `#172C3D`, `#203A50`, `#0F2130` | 9,64:1 | La información lleva siempre icono y palabra, porque su azul se parece al fondo |
| Gris acero | Día | `#DCE2E4`, `#F0F3F4`, `#F7F9FA` | 11,87:1 | El bronce de día no se usa en `t-nota` de 14 px, como en el de serie |

Se descartó un esmalte nocturno «Cardenillo»: tres colores de las láminas no pasaban el contraste.

### 3.11.4 Obras de Herrumbre

Cada obra cambia algo visible en la vista Ciudad. Precio fijo; aparecen al llegar a su parada.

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
| 8 | Letrero del Casino Oriente | Letrero de tubos, sin parpadeo | 450 |
| 9 | Escalinata del Ayuntamiento | Escalinata limpia con macetas | 450 |
| 10 | Marquesina del Gran Hotel | Marquesina con bombillas | 500 |
| 11 | Tubos neumáticos de Correos | Tubos de latón en la fachada | 450 |
| 12 | Estandartes de los Gremios | Estandartes en los balcones | 450 |
| 13 | Esfera de la Torre del Reloj | Esfera restaurada | 600 |
| 14 | La Maqueta restaurada | La maqueta del Banco tras el ventanal | 400 |
| 15 | Chimenea de la Conservera | Humo blanco de noche, persianas de día | 450 |
| ★ | Vidriera del vestíbulo del Banco Central | Vidriera con el dial de Ferrán | 1000 |
| | **Total** | | **7450** |

### 3.11.5 La trastienda

```
┌─ La trastienda de La Puntual ─────────────────────────────────────── Monedas 540 ─┐
│  [ Mi aspecto ]  [ El dial ]  [ El estuche ]  [ El Cuaderno ]  [ Trofeos ]          │
│                                                                                    │
│   ╭ retrato ╮   Pañuelo   ( ) Latón   (•) Estampado de tranvías   ( ) Fileteado     │
│   │  ▒▒▒▒▒  │   Marco     ( ) Ninguno (•) Latón cepillado                           │
│   │ ▒▒  ▒▒  │   Título    [ Con el favor del Escribano ▾ ]                          │
│   ╰─────────╯   Placa     [ Aprendiz de Ferrán y Cía. ▾ ]                           │
│                                                                                    │
│   La mesa de trabajo (práctica libre)       [ Practicar una llave ]                 │
│   Las láminas que ya has visto              Ver las láminas del Cuaderno            │
│   La ronda del sereno (si está activada)    [ Empezar una ronda ]                   │
└────────────────────────────────────────────────────────────────────────────────────┘
```

[Detalle: recompensas cosméticas](plan/secciones/sistemas-de-juego.md#8-recompensas-cosméticas)

---

## 3.12 Catálogo completo de ajustes

### 3.12.1 Cómo funcionan

- **No hay botón Guardar:** cada cambio se aplica y se guarda al momento, con un aviso discreto
  «Cambio guardado.».
- **Dos sitios de guardado.** Los ajustes de **presentación** (cómo se ve y se oye) son del equipo:
  se guardan en el almacenamiento local del navegador (`localStorage`, clave `rc.ajustes.v1`, uno
  por partida) y se leen **antes** de pintar la primera pantalla, para que nunca haya un destello
  con los colores equivocados. Los ajustes que **cambian reglas** (dificultad, repaso, pistas)
  viven dentro de la partida, los decide el núcleo y viajan con la exportación. En las tablas, la
  columna «Dónde» dice **L** (local) o **P** (partida).
- **El sistema manda hasta que tú decides.** Mientras no toques un ajuste que tiene equivalente en
  el sistema operativo (modo de color, movimiento, contraste), el juego lo sigue en vivo; en cuanto
  lo tocas, manda tu elección. La ayuda lo dice: «Animaciones: Reducidas (como pide tu sistema)».
- **Vista previa en vivo:** cada sección tiene su muestra (un bocadillo, una línea de código y un
  control) y el resto de la interfaz cambia también.
- **«Restablecer esta sección»** vuelve a los valores por defecto y muestra un aviso con «Deshacer»
  durante 10 segundos. No pide confirmación porque se puede deshacer.
- **Diez secciones:** Aspecto, Lectura, Movimiento, Sonido, Juego, Tu perfil, Accesibilidad, Tus
  datos, Taller (solo escritorio) e Información. «Accesibilidad» reúne además los ajustes de otras
  secciones más usados para accesibilidad: son los mismos controles, no copias.
- **Sin almacenamiento** (modo privado estricto): «No podemos guardar tus ajustes en este
  navegador. Se aplicarán hasta que cierres la pestaña.»

### 3.12.2 Modo noche, modo día y los dos automáticos

El juego tiene dos luces para la misma caja de caudales: **«Esmalte de noche»** (verde botella
bajo la farola, texto marfil) y **«Esmalte de oficina»** (celadón claro, texto de tinta verde).
Las dos cumplen el contraste máximo de las pautas de accesibilidad (más de 11:1 en el texto
principal). El ajuste «Modo de color» tiene cuatro valores; lo que el encargo llamaba «automático»
son en realidad dos opciones distintas:

| Valor | Qué hace | Cuándo conviene |
|---|---|---|
| **Como el sistema** (por defecto) | Sigue el modo claro u oscuro de Windows, del móvil o del navegador, en vivo | Si ya tienes tu equipo configurado como te gusta |
| **Según la hora** | Día a partir de las 8:00 y noche a partir de las 20:00 (ajustable: el día empieza entre las 5:00 y las 12:00; la noche, entre las 16:00 y las 23:00) | Si juegas a horas distintas y quieres que la luz acompañe |
| **Noche** | Siempre noche | Si juegas a oscuras o te gusta el ambiente del golpe |
| **Día** | Siempre día | Con mucha luz ambiente |

- **El cambio es un fundido de 400 ms**, como encender una lámpara (120 ms con animaciones
  reducidas, instantáneo con mínimas). Nunca un parpadeo.
- **Lo que no cambia:** la esfera del dial y las placas de latón son iguales con cualquier luz,
  porque son objetos. Las ilustraciones tienen su versión de día (la misma escena con luz de
  taller) y la luz de sodio de la apertura solo existe de noche.
- **Dónde se cambia:** en Ajustes, Aspecto, y en «Antes de subir al tren» (P03), con texto; y con
  las cuatro teclas de baquelita del componente CMP-19 en la portada y en la pausa, que llevan
  siempre la etiqueta del valor activo. Cuando está en un modo automático, la ayuda dice cuál está
  activo: «Como el sistema: ahora noche».
- **Por dentro:** el atributo `data-tema="noche"` o `data-tema="dia"` en la página activa un juego
  de colores u otro (los tokens de diseño: nombres de color como `--esmalte` o `--laton`). Los
  esmaltes que se compran en el mercado usan otro atributo, `data-esmalte`, para que «tema» no
  signifique dos cosas.
- **Hay una insignia** para quien prueba las dos luces: «De día y de noche».

![Ajustes de noche: secciones Aspecto y Lectura (maqueta)](plan/maquetas/capturas/ajustes-noche.png)

![Ajustes de día: secciones Aspecto y Lectura (maqueta)](plan/maquetas/capturas/ajustes-dia.png)

*Ajustes de noche y de día. Índice fijo a la izquierda que marca la sección visible; cada fila,
con su nombre y una línea de ayuda a la izquierda y el control real a la derecha. La muestra de
Aspecto enseña una línea de código y los tres estados (Conforme, No compila, Nota al margen) con
forma, icono y palabra. Con el canon cambian cuatro cosas de la maqueta: el modo de color pasa a
cuatro valores («Automático» se divide en «Como el sistema» y «Según la hora»); el tamaño del texto
llega al 200 % en siete pasos; los volúmenes por defecto son 80, 60, 50, 80 y 60; y aparecen las
secciones que la maqueta no tenía (Tu perfil, Accesibilidad, Taller e Información).*

![Ajustes en el móvil, de día (maqueta)](plan/maquetas/capturas/movil-ajustes-dia.png)

*En el móvil, el índice pasa a una fila desplazable y cada control baja bajo su texto.*

### 3.12.3 Aspecto

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `aspecto.modo_color` | Modo de color | Como el sistema, Según la hora, Noche, Día | Como el sistema | L | «La misma caja con otra luz.» Vista previa en vivo en la placa de la sección |
| `aspecto.dia_desde` | El día empieza a las | 5:00 a 12:00 | 8:00 | L | Solo con «Según la hora» |
| `aspecto.noche_desde` | La noche empieza a las | 16:00 a 23:00 | 20:00 | L | Solo con «Según la hora» |
| `aspecto.esmalte` | Esmalte de la interfaz | De serie, Azul telégrafo (noche), Gris acero (día) | De serie | L | Solo los que tienes |
| `acceso.contraste` | Contraste alto | Como el sistema, Sí, No | Como el sistema | L | «Colores más intensos, bordes de 2 px y sin texturas.» Con el contraste de Windows se respetan sus colores |
| `acceso.daltonismo` | Colores para daltonismo | No, Rojo y verde, Azul y amarillo | No | L | «Cambia verde y rojo por azul y naranja. Las formas y los iconos ya ayudan siempre.» «Azul y amarillo» solo cuando su paleta esté diseñada y verificada |
| `aspecto.fondos` | Fondos ilustrados | Completos, Sencillos | Completos | L | «Sencillos» quita las ilustraciones: menos distracción y menos carga |
| `aspecto.texturas` | Texturas | Sí, No | Sí | L | Grano del esmalte, papel y latón cepillado. Se apagan solas con contraste alto o lectura fácil |

![Plano con colores para daltonismo y contraste alto, de día (maqueta)](plan/maquetas/capturas/plano-daltonismo-dia.png)

*El plano con colores para daltonismo y contraste alto: los estados de cada parada se siguen
distinguiendo por la forma del anillo y por su texto, no solo por el color.*

### 3.12.4 Lectura

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `lectura.tamano` | Tamaño del texto | 90, 100, 110, 125, 150, 175 y 200 % | 100 % | L | «Afecta a todo el texto y al código.» El zoom del navegador sigue funcionando |
| `lectura.tamano_codigo` | Tamaño del código | Como el texto, un paso más, un paso menos | Como el texto | L | «Más grande hace que las líneas largas se ajusten antes.» |
| `lectura.fuente` | Fuente | Archivo, Atkinson Hyperlegible Next | Archivo | L | «Atkinson distingue al máximo letras parecidas como l, I y 1.» El código siempre usa su letra de ancho fijo |
| `lectura.interlineado` | Espaciado del texto | Normal, Amplio | Normal | L | «Más espacio entre líneas, palabras y letras.» |
| `lectura.facil` * | Lectura fácil | Sí, No | No | L | «Textos más cortos y directos donde los haya, y una instrucción visible en cada paso.» (3.12.10) |
| `lectura.medida` | Ancho de los párrafos | Estrecho (64 caracteres), Amplio (80) | Estrecho | L | |
| `lectura.ajuste_codigo` * | Líneas largas de código | Ajustar en pantallas estrechas, Ajustar siempre, No ajustar nunca | Ajustar en pantallas estrechas | L | «Si no se ajustan, la ventanilla se desplaza de lado.» |
| `lectura.terminos_ingles` | Mostrar términos en inglés | Sí, No | Sí | L | «Muestra el término original: préstamo (*borrow*). Ayuda a buscar en internet.» |
| `lectura.velocidad_texto` | Cómo aparece el texto | Entero, Letra a letra rápido, Letra a letra pausado | Entero | L | Solo en bocadillos y escenas; un clic muestra la frase entera. Nunca afecta a enunciados, opciones, fichas ni código |
| `lectura.avance_dialogos` | Avance de los diálogos | Manual, Automático | Manual | L | «Automático: espera según la longitud de la frase; “Pausar” lo detiene.» |
| `lectura.duracion_avisos` * | Duración de los avisos | Normal, Larga, Hasta que los cierre | Normal | L | «Todos los avisos quedan también en “Avisos recientes”.» |
| `lectura.subrayar_enlaces` | Subrayar los enlaces | Sí, No | Sí | L | |

Las claves con asterisco son de ajustes que el canon incorporó desde la sección de pantallas; el
nombre de la clave es [propuesta].

### 3.12.5 Movimiento

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `movimiento.animaciones` | Animaciones | Como el sistema, Completas, Reducidas, Mínimas | Como el sistema | L | «Reducidas: sin desplazamientos. Mínimas: los cambios ocurren sin animación.» El halo que marca qué cambió en una lámina se mantiene en los tres niveles, porque es información |
| `movimiento.apertura` | La apertura | Completa en las cajas del distrito, Siempre corta, Solo el resultado | Completa en las cajas del distrito | L | «Se puede saltar siempre con cualquier tecla.» |
| `movimiento.laminas_solas` | Láminas | Paso a paso, Avanzan solas | Paso a paso | L | «Paso a paso: tú decides cuándo avanza.» |
| `movimiento.velocidad_laminas` | Velocidad de las láminas | 0,5× a 2× | 1× | L | Cuánto dura cada paso cuando avanzan solas |
| `movimiento.paralaje` | Profundidad en los fondos | Sí, No | Sí (No con Reducidas) | L | |
| `movimiento.ferro` | Ferro camina | Sí, No | Sí | L | Con «No», un marco de latón señala lo que Ferro señalaría |
| `movimiento.pilotos` | Pilotos que laten | Sí, No | Sí (No con Reducidas) | L | Sin latido: piloto fijo y texto. Nada parpadea más de 2 veces por segundo |

### 3.12.6 Sonido

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `sonido.general` | Volumen general | 0 a 100 | 80 | L | |
| `sonido.musica` | Música | 0 a 100 | 60 | L | |
| `sonido.ambiente` | Ambiente | 0 a 100 | 50 | L | |
| `sonido.efectos` | Efectos | 0 a 100 | 80 | L | |
| `sonido.interfaz` | Interfaz | 0 a 100 | 60 | L | Clics, reguladores, papel |
| `sonido.subtitulos` | Subtítulos de sonido | Sí, No | **Sí** | L | «Escribe abajo lo que suena: [la rueda encaja], [alarma].» |
| `sonido.subtitulos_tamano` | Tamaño de los subtítulos | Normal, Grande | Normal | L | |
| `sonido.musica_capas` | Música que crece con las ruedas | Sí, No | Sí | L | Con «No», una sola pista por lugar |
| `sonido.bajar_al_leer` | Bajar la música al leer | Sí, No | Sí | L | Baja 8 dB mientras lees una ficha o una lámina |
| `sonido.mono` | Audio en mono | Sí, No | No | L | «Para oír todo por un solo oído o un solo altavoz.» |
| `sonido.calma` | Modo calma | Sí, No | No | L | «Sin alarmas sonoras ni música de tensión.» El piloto rojo se sigue viendo |
| `sonido.sin_foco` | Silenciar al cambiar de ventana | Sí, No | Sí | L | |
| `sonido.alarma_distrito` | Alarma de la caja del distrito | Timbre, Campanilla suave, Solo visual | Timbre | L | |
| `sonido.voces` | Voces y murmullos | 0 a 100 | 70 | L | No se muestra mientras no haya voces [U16] |

### 3.12.7 Juego

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `juego.dificultad` | Dificultad | Aprendiz, Oficial, Maestro | Oficial | P | Se cambia sin perder nada (3.6.5) |
| `juego.ajuste_automatico` | Ajustar las cerraduras a mi ritmo | Sí, No | Sí | P | 3.6.6 |
| `juego.ofrecer_pista` | Ofrecer pista | Nunca; Tras 2 fallos o 3 minutos; Tras 1 fallo o 90 segundos | Según la dificultad | P | Ofrecer no es abrir |
| `juego.porques` | Preguntas del porqué | Automáticas, Siempre, Solo en conceptos nuevos | Automáticas | P | 3.3.7 |
| `juego.seguridad` | Preguntar mi seguridad | Sí, No | **Sí** | P | «Opcional en cada rueda. Ayuda a decidir qué repasar.» Oculta, cuenta como «Creo que sí» |
| `juego.lamina_en_reto` | Ver el mecanismo mientras pienso | Según la dificultad, Siempre, Nunca | Según la dificultad | P | |
| `juego.intercalado` | Mezclar ruedas de paradas anteriores | Sí, No | Sí | P | Un 30 % desde la parada 6 |
| `juego.limite_repaso` | Llaves por repaso | 4 a 15 | 8 | P | |
| `juego.repaso_nuevas` | Incluir 2 ruedas nuevas en el repaso | Sí, No | Sí | P | |
| `juego.inicio_dia` | El día de juego empieza a las | 0:00 a 6:00 | 4:00 | P | |
| `juego.aviso_repaso` * | Avisar en la portada de las llaves que piden repaso | Sí, No | Sí | L | Solo dentro del juego |
| `juego.contrarreloj` | Mostrar el contrarreloj | Sí, No | **No** | P | [U18] |
| `juego.contrarreloj_tiempo` | Tiempo del contrarreloj | ×1, ×1,5, ×2, ×3 | ×1,5 | P | |
| `juego.codigo_error` | Mostrar el código de error (E0382) | Sí, No | Sí | L | |
| `juego.mensaje_rustc` | Mensaje original de `rustc` | Plegado, Desplegado, Al lado de la traducción | Plegado; las 10 primeras fichas del juego salen desplegadas y anotadas | L | Aprender a leer errores es un pilar del juego |
| `juego.como_esta_hecho` | Ver cómo está hecho | Sí, No | No | L | Enseña la función del núcleo que evaluó tu respuesta |
| `juego.consejos_ferro` * | Consejos de Ferro | Sí, No; «Volver a ver los consejos» | Sí | L | |
| `juego.confirmar_salida` | Confirmar al salir de una caja | Sí, No | No | L | Salir no pierde nada |
| `juego.confirmar_compras` | Confirmar las compras | Sí, No | Sí | L | |
| `juego.pausa` | Sugerir una pausa | A los 45, 60 o 90 minutos; Nunca | A los 60 minutos | L | Una vez por sesión |
| `juego.recordatorio` | Recordatorio de repaso (escritorio) | Desactivado, A una hora | Desactivado | L | Uno al día como mucho, con texto neutro [U17] |

### 3.12.8 Tu perfil

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `perfil.alias` | Alias | De 1 a 20 caracteres | «Gato» | P | Con tildes y eñes |
| `perfil.trato` | Cómo te nombra el juego | Neutra, Femenino, Masculino | Neutra | P | Afecta a todos los textos que te nombran: rangos, títulos, insignias y frases (1.14.3). Nunca cambia el alias |
| `perfil.silueta` | Silueta | 1, 2, 3 | 1 | P | Sin género marcado |
| `perfil.panuelo` | Pañuelo | Los que tienes | Latón | P | 4 lisos gratis al empezar |
| `perfil.titulo` | Título | Los conseguidos, o ninguno | Ninguno | P | |

### 3.12.9 Accesibilidad

Además de reunir contraste, daltonismo, tamaño, fuente, espaciado, lectura fácil, animaciones,
subtítulos y atajos, tiene sus propios ajustes:

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `acceso.foco` | Foco más visible | Sí, No | No | L | Anillo de 4 px con halo (el normal es de latón, 3 px, nunca animado) |
| `acceso.zonas` | Tamaño de las zonas que se pulsan | 44 px, 56 px | 44 px | L | |
| `acceso.atajos` | Atajos de una tecla | Activados, Desactivados | Activados | L | «Desactívalos si chocan con tu lector o tu programa de voz.» |
| `acceso.reasignar` | Cambiar los atajos | Tabla de 3.12.11 | Los de serie | L | Admite combinaciones con Ctrl o Alt |
| `acceso.zoom` * | Zoom de la ventana con Ctrl (escritorio) | Sí, No | Sí | L | «Además del tamaño del texto, agranda todo.» |
| `acceso.narrar_laminas` | Anunciar la narración de las láminas | Sí, No | Sí | L | El lector de pantalla lee cada paso |
| `acceso.laminas_tabla` | Ver las láminas como tabla | Sí, No | No | L | |
| `acceso.teclas_rust` | Barra de teclas de Rust | Automática, Siempre, Nunca | Automática (en pantallas táctiles) | L | `{ }`, `&`, `::`, `->`, `=>` |
| `acceso.fichas` | Huecos con fichas en vez de escribir | Automático, Siempre, Nunca | Automático (en pantallas táctiles) | L | En N2 se añaden fichas trampa para no rebajar el reto |
| `acceso.consejos_lector` * | Consejos para lector de pantalla | Sí, No | No | L | Por ejemplo, subir la puntuación del lector al leer código |

### 3.12.10 Lectura fácil

Es un ajuste que cambia la presentación y, donde haya versión, el contenido. Se inspira en la norma
UNE 153101:2018 EX de Lectura Fácil. Hasta validar una muestra con personas lectoras, el juego no
usa el logotipo europeo de Lectura Fácil: solo describe el ajuste.

| Cambio | Detalle |
|---|---|
| Fuente | Atkinson Hyperlegible Next en toda la interfaz, también en los títulos |
| Espaciado y medida | Interlineado 1,7, párrafos con doble espacio y 56 caracteres por línea |
| Sin cursivas | Los términos en inglés van en letra normal: «préstamo (en inglés, borrow)» |
| Una instrucción visible | Bajo cada pregunta: «Elige una opción. Después pulsa “Probar combinación”» |
| Iconos siempre con palabra | También en el móvil y en la barra superior |
| Menos ornamento | Sin texturas ni ilustraciones detrás del texto |
| Leer en voz alta | Botón junto a cada bloque de texto, con las voces en español del sistema (si no hay voz en español, el botón no aparece) |
| Menos decisiones | El selector de seguridad se oculta |
| Textos fáciles | El plan del Jefe, los enunciados, las explicaciones, las fichas y las láminas pueden tener versión fácil: frases de 20 palabras como mucho, una idea por frase, voz activa, números en cifras, sin porcentajes («3 de 4») y cada metáfora con su explicación literal. Ajustes informa de la cobertura: «Hay textos fáciles en 7 de los 16 distritos» |

![Lámina con el texto al 150 %, de día (maqueta)](plan/maquetas/capturas/lamina-texto-150-dia.png)

*Una lámina con el texto al 150 %: la disposición se recoloca y el código sigue legible.*

### 3.12.11 Tus datos, Taller e Información

| Sección | Entrada | Qué hace |
|---|---|---|
| Tus datos | Exportar progreso | Guarda un archivo `revientacajas-<alias>-<fecha>.json` |
| Tus datos | Importar progreso | Valida el archivo y enseña un resumen antes (alias, paradas, insignias, fecha). «Sustituir esta partida» o «Crear una partida nueva con él»; nunca mezcla dos partidas |
| Tus datos | Copias automáticas | Escritorio: las 3 copias rotativas con fecha y «Restaurar esta copia». Web: «Recuperar la última copia buena» |
| Tus datos | Partidas | Crear (hasta 6), cambiar, renombrar y borrar |
| Tus datos | Pedir al navegador que guarde la partida | Pide almacenamiento persistente (web), con aviso en modo privado |
| Tus datos | Borrar mi progreso | Confirmación con lo que se pierde y enlace «Exportar una copia antes». Botones «Borrar mi progreso» y «Mantener mi progreso» (con el foco por defecto) |
| Tus datos | Partidas borradas | Recuperar una partida borrada en los últimos 30 días |
| Tus datos | Estado del guardado | Web: «Tu navegador puede borrar las partidas si se queda sin espacio. Guarda una copia de vez en cuando.» o «Este navegador guarda tus partidas de forma permanente.» |
| Tus datos | Exportar diario de sesión | Para tus sesiones de prueba como principiante [usuario FP9]: guarda el diario de sesión, el registro local completo de la sesión (también lo tecleado, que los datos de uso nunca llevan) (7.6.8). No sale del equipo salvo que lo entregues **[canon K111]** |
| Tus datos | Compartir datos de uso | El ajuste de los datos de uso (tabla siguiente) [usuario U04] **[canon K110]**. **No** por defecto |
| Tus datos | Lo que se ha enviado | Abre P38 (`/ajustes/datos/enviados`): la copia que guarda este equipo de todo lo que ha enviado esta partida en los últimos 180 días, tal cual salió, con «Descargar lo enviado» y «Borrar lo enviado» [usuario U04] |
| Taller | Estado del taller, Preparar el taller, Abrir en mi editor | Acciones (solo escritorio) |
| Taller | Comprobar mientras escribo | Sí por defecto: «el Escribano mira tu código 1 segundo después de que dejes de teclear» |
| Taller | Autocompletado en el editor | No por defecto: «Mientras aprendes, escribir cada palabra ayuda a recordarla.» |
| Información | Versión | Juego, contenido, núcleo, `rustc` de referencia (1.100.0) y, en escritorio, el `rustc` detectado |
| Información | Créditos, Licencias | Personas, fuentes, sonidos y bibliotecas, y la licencia del proyecto: código «MIT o Apache-2.0» y contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código [usuario U01]. Hasta la 1.0, Créditos empieza por el apartado «Esta versión» (`/creditos#esta-version`), con el enlace «Jugar al modo clásico (terminal)» [usuario U05]. Al final de los créditos, el logo ASCII del juego de terminal |
| Información | Privacidad | «Sin cuentas. Tu partida se guarda solo en este equipo. Los datos de uso solo se comparten si tú lo eliges (ahora: No).» y [Leer la política de privacidad], que abre P37 (`/privacidad`). «Ahora» dice el valor actual del ajuste [usuario U04] **[canon K110]** |
| Información | Buscar actualizaciones (escritorio), Informar de un problema, Cómo está hecho | Enlaces y acciones |

**El ajuste de los datos de uso** [usuario U04] (diseño completo en 6.11.6; la pregunta, P37 y P38,
en 4.11.8):

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `datos.compartir_uso` | Compartir datos de uso | Sí, No | **No** | L (por partida) | «Qué ruedas aciertas o fallas, cuánto tardas y qué pistas pides, sin tu nombre. Nunca tu alias ni lo que escribes. Desde los 16 años.» Debajo, dos enlaces: «Ver lo que se ha enviado» (P38) y «Privacidad» (P37). Interruptor de baquelita (CMP-20) |

- **Solo existe si la compilación lo trae.** Una bandera de compilación apagada por defecto deja
  fuera la pregunta, el ajuste, P38 y el código que envía: los *forks* y las compilaciones de prueba
  no llevan nada de esto (6.11.6).
- **La pregunta** sale una sola vez por partida, en el plano y después del prólogo, con «Compartir
  datos de uso» y «Ahora no» igual de visibles (4.11.8). Nada sale del equipo hasta pulsar
  «Compartir datos de uso», y contestar «Ahora no» tampoco se envía.
- **Encenderlo aquí** sin haber visto la pregunta abre la misma pregunta en un diálogo (CMP-11), con
  los mismos textos y botones: solo «Compartir datos de uso» enciende el interruptor.
- **Apagarlo** no pide confirmación, porque se puede volver a encender. Lo pendiente de enviar se
  borra al momento, sin enviarse, con el aviso «Ya no se comparte nada. Lo pendiente de enviar se ha
  borrado.» y la acción «Borrar también lo enviado» (P27-11).
- **Borrar mi progreso** borra al momento lo pendiente de esa partida. Si la partida compartió
  datos, P27-1 lleva la casilla «Borrar también lo enviado», marcada: si se deja, primero se borra
  del servidor lo enviado y después la partida pasa a «Partidas borradas». Si no, la copia de lo
  enviado se va con la partida y vaciarla (P27-10) vuelve a ofrecer la misma casilla (4.11.8).
- **Si se cierra la recogida** en el servidor, el juego lo sabe por la respuesta al primer envío
  (antes de consentir no pregunta nada al servidor): el interruptor desaparece, lo pendiente de enviar
  se borra y Tus datos dice: «La recogida de datos de uso está cerrada. No se envía nada.» «Lo que se
  ha enviado» sigue disponible para ver, descargar y borrar.
- **Sin almacenamiento** (modo privado estricto), la opción no se ofrece: sin una copia en el equipo
  no se podría enseñar lo enviado.
- **Ningún premio por compartir:** ni monedas, ni insignias, ni cosméticos.
- **El consentimiento se anota en el equipo**, en el bloque de la partida de `rc.ajustes.v1`, y
  nunca en la exportación: `datos.compartir_uso` (`si` o `no`; por defecto, `no`), `datos.pregunta`
  (`pendiente`, `respondida` o `descartada`, para que la pregunta salga una sola vez) y
  `datos.consentimiento` (versión del texto aceptado, día y `edad: "16_o_mas_marcada"`, que solo se
  escribe si la persona marcó la casilla «Tengo 16 años o más») [usuario FP15].

**Ajustes que desaparecen** respecto a secciones y maquetas anteriores: «Modo leyenda» (pasa a la
dificultad Maestro), «Mostrar la racha» (no hay rachas), «Alarma general en la caja del distrito»
(pasa a Sonido como «Alarma de la caja del distrito»), «Contrarreloj en el repaso» (pasa a «Mostrar
el contrarreloj») y «Voces y murmullos» salvo que [U16] elija voces. «Enviar datos de uso anónimos»
no desaparece: pasa a llamarse «Compartir datos de uso», para que el ajuste y el botón de la
pregunta digan lo mismo y no prometa un anonimato que un número de sesión no da [usuario U04]
**[canon K110]**.

### 3.12.12 Atajos de teclado

La tabla completa de atajos (qué tecla, en qué pantalla, qué hace y si se puede reasignar) está en el
capítulo 4, apartado [4.2.6](#426-atajos-de-teclado), con los cambios que decidió el canon (K57): la
lámina se abre con `L`, el mensaje original de `rustc` con `O` y la `M` queda para el sonido.

Los atajos de una tecla solo funcionan fuera de campos de texto, del editor y de los reguladores, y
se pueden apagar o reasignar, como pide el criterio 2.1.4 de las WCAG.

### 3.12.13 Cómo se guardan los ajustes de presentación

Los ajustes de presentación son **por partida** (3.13.3 y canon d.14) **[canon K94]**. Se guardan
como un pequeño documento JSON (texto con pares de nombre y valor) en `rc.ajustes.v1`, con un número
de versión, un bloque por partida con las seis secciones de presentación (las claves de las tablas
anteriores), un bloque `equipo` con los que se usan antes de elegir partida (en P02, en P03 y la
primera vez) y un campo `activa` con el identificador de la partida activa. Ese campo se actualiza
en el mismo momento que la clave `partida-activa` de IndexedDB al cambiar de partida, porque
IndexedDB es asíncrona y el guion de arranque tiene que leer de forma síncrona. El guion lee
`activa` y, con ella, el aspecto, el tamaño del texto, las animaciones, el contraste, la fuente, el
espaciado, la lectura fácil y el daltonismo de esa partida (o del bloque `equipo` si no hay
ninguna), y los pone como atributos de la página antes de pintar nada. Si la clave no existe o está
dañada, usa los valores por defecto y no falla. Si un día cambia el formato, se sube la versión y
se migra; un ajuste desconocido se ignora. Exportar progreso no incluye estos ajustes ni las claves
`datos.*` de los datos de uso, que viven en el mismo bloque de la partida (3.12.11) [usuario U04]; se
propone una casilla «Incluir mis ajustes de lectura» para quien cambia de equipo [propuesta].

[Detalle: catálogo de ajustes con claves](plan/secciones/sistemas-de-juego.md#9-catálogo-de-ajustes),
[ajustes canónicos](plan/canon.md#d14-ajustes-canónicos),
[efecto de cada ajuste en los componentes](plan/secciones/ux-pantallas-y-componentes.md#7-ajustes-de-interfaz-y-su-efecto-en-cada-componente)
y [la maqueta de Ajustes](plan/secciones/maquetas.md#8-ajustes-ajusteshtml)

---

## 3.13 Guardado, partidas y perfiles

### 3.13.1 Principios

1. **La partida es del núcleo.** La interfaz nunca la edita: la recibe ya calculada y la cambia
   solo pidiendo acciones al núcleo («responder», «pedir pista», «comprar»...).
2. **Un único formato** para web y escritorio: lo que se exporta en uno se importa en el otro.
3. **Versionada.** Cada partida lleva un número de versión; cada cambio de formato añade una
   **migración** (una función que convierte una partida vieja al formato nuevo) con su prueba.
   Nunca se borra una migración y nunca se sobrescribe una partida de una versión más nueva.
4. **El núcleo no tiene reloj.** Cada acción llega con la hora local; así todo es reproducible y se
   puede probar con `cargo test`.
5. **Acotada:** 300 KB como mucho tras un año de juego diario [estimación].
6. **Identificadores estables.** Si un reto, concepto o insignia cambia de nombre, se declara en
   `contenido/renombres.toml` y se traduce al cargar. Lo que ya no existe se guarda aparte por si
   vuelve.
7. **Sin datos personales** salvo el alias que escribe el jugador. Sin cuentas en la v1
   **[canon K79]**: la partida se guarda solo en el equipo. Los datos de uso, si se comparten, no son
   una copia de la partida ni se usan para restaurarla ni para sincronizar nada, y nunca llevan el
   alias (6.11.6) [usuario U04].

### 3.13.2 Dónde y cuándo se guarda

| | Web | Escritorio (Tauri, la aplicación de Windows) |
|---|---|---|
| Partida | IndexedDB, la base de datos del navegador, con una entrada por partida | `%APPDATA%\online.joseardiles.revientacajas\partidas\<id>\partida.json` |
| Cuándo | Tras cada rueda, en el momento; si hay varias jugadas seguidas, una escritura cada 500 ms como mucho | Igual |
| Integridad | El núcleo la valida al cargar; si falla, se ofrece recuperar la última copia buena o importar una | Escritura segura (archivo temporal y cambio de nombre) y 3 copias rotativas |
| Protección | Se pide almacenamiento persistente; aviso en modo privado | Permanente; no se borra al desinstalar salvo que lo pidas |
| Antes de migrar | Copia de la partida original | Copia `partida.v1.respaldo.json` |
| Ajustes de presentación | Almacenamiento local del navegador | El mismo, dentro de la aplicación |
| Datos de uso (solo si la partida los comparte) [usuario U04] | IndexedDB, aparte de la partida: lo pendiente de enviar (`datos-uso/cola/<partida>`, hasta 2000 hechos o 14 días) y la copia de lo enviado (`datos-uso/enviados/<partida>`, 180 días, para P38). No viajan con «Exportar progreso» | El mismo IndexedDB, dentro de la aplicación; desde la alfa (H2), el envío lo hace la propia aplicación (6.11.6) |

**Comprobaciones al cargar:** versión conocida, como mucho 3 pilotos y 3 silenciadores, cajas de
Leitner entre 0 y 5, rango coherente con el oficio, cada pestillo retirado con su caja del
distrito abierta y ninguna rueda alineada con factor 0. Una referencia a contenido desconocido no
es un error: se aparta.

### 3.13.3 Partidas en el mismo equipo

- **Hasta 6 partidas** por equipo, en la pantalla «¿Quién juega?» (P02): una pared de casilleros de
  la consigna, cada uno con su alias, silueta, tira de 15 pestillos y último día jugado. En la
  interfaz se dicen «partidas», no «perfiles».
- Cada partida tiene **su propio progreso y sus propios ajustes de presentación**: una familia
  puede compartir el ordenador sin pisarse el tamaño del texto ni el modo de color.
- Con una sola partida, esta pantalla no aparece al arrancar. Botones: «Jugar como Gato», «Nueva
  partida», «Importar progreso» y «Gestionar partidas» (cambiar el alias, exportar, borrar).
- Con 6 partidas, el casillero vacío dice «Pared llena: borra una partida para crear otra».
- Una partida dañada lleva el sello «Dañada» y la acción «Recuperar la última copia buena»
  (escritorio) o «Importar una copia» (web).

### 3.13.4 Qué guarda una partida

| Parte | Qué contiene |
|---|---|
| Perfil | Alias, trato, silueta, pañuelo y título |
| Ajustes de juego | Los de la columna P de 3.12 |
| Reloj | Fecha de inicio, día de juego actual y último día visto |
| Historia | Estado de cada parada (bloqueada, abierta, convalidada, terminada), planes vistos, escenas, pistas del giro, cámara y final |
| Cajas | Ruedas, cola, pilotos, bolsa, silenciador puesto, marcha baja y mejor resultado |
| Retos | Cuándo se vio cada variante y sus últimos resultados, para no repetir en 14 días |
| Conceptos | La caja de Leitner, el próximo repaso, los tipos y días de aciertos limpios y la marca «estuvo pulida» de cada llave |
| Malentendidos | Las ideas a revisar y si ya se corrigieron |
| Economía y oficio | Monedas, silenciadores, puntos, rango y lectura del día |
| Insignias | Cada insignia con su día, fecha y lugar |
| Contadores | Los números y conjuntos que usan las insignias (fichas leídas, láminas recorridas...) |
| Colección | Cosméticos, equipados, sellos y obras |
| Diario | 400 días con detalle y resúmenes mensuales |
| Taller | `rustc` visto, retos de escritura y etapas |

Tras un año de juego diario, una partida ocupa unos 220 KB [estimación], por debajo del
presupuesto de 300 KB; lo que más pesa es el diario y el historial de retos.

### 3.13.5 De una acción a una insignia

Cada acción produce **hechos** internos («rueda alineada», «llave pulida», «pestillo retirado»). El
núcleo los aplica siempre en el mismo orden y solo revisa las insignias que dependen de lo que ha
cambiado.

```mermaid
flowchart LR
  A["Acción y hora local"] --> D{"¿Día de juego nuevo?"}
  D -- "sí" --> DN["Hecho DiaNuevo<br/>(ausencia, óxido, puesta al día)"]
  D -- "no" --> H
  DN --> H["Evaluar la acción<br/>(el núcleo corrige)"]
  H --> HE["Hechos"]
  HE --> C["Actualizar contadores, llaves,<br/>botín, oficio y diario"]
  C --> L["Revisar solo las insignias<br/>que dependen de lo cambiado"]
  L --> R["Añadir recompensas a la colección"]
  R --> E["Eventos para la interfaz<br/>(en orden) y guardar"]
```

Las lecturas son aproximaciones honestas que solo afectan a oficio e insignias, nunca a la
corrección ni al avance. Por ejemplo, una ficha cuenta como leída si estuvo abierta 6 segundos o
más y se vio su final; una lámina, si se visitaron todos sus pasos. El núcleo aplica los topes y no
cuenta dos veces lo mismo en un día.

Estos hechos internos no salen del equipo. Los **hechos de los datos de uso** (6.11.6) son otra
cosa: una versión reducida de lo que pasa en la sesión, sin texto libre, que solo se calcula y se
envía si la partida comparte datos de uso [usuario U04].

[Detalle: modelo de guardado, esquema en Rust, ejemplo JSON y migraciones](plan/secciones/sistemas-de-juego.md#10-modelo-de-datos-del-guardado-y-eventos)

---

## 3.14 Riesgos de diseño y cómo se miden

Las señales salen del diario de sesión de tus sesiones de prueba, de tus notas y de tus respuestas
tras cada distrito (no hay probadores externos [usuario FP9]) y, desde la publicación del MVP, de los
datos de uso de quien decide compartirlos [usuario U04] (2.10.3 y 6.11.6). Dos límites de esta última
fuente: cuenta **sesiones, no personas**, así que las señales «por persona» (RD12 y «Personas que
usan “No lo sé todavía”») se aproximan por sesión o salen solo de tus sesiones; y solo comparte quien
quiere, así que ninguna señal de los datos de uso decide sola (R61). Y un límite de la primera: con
los meses dejas de ser un principiante «puro», y por eso tus sesiones se contrastan con los datos de
uso en cuanto los hay (R63).

| # | Riesgo | Señal | Umbral de alarma | Qué lo mitiga |
|---|---|---|---|---|
| RD1 | Muro en El Puerto, el Archivo y la Torre (propiedad, préstamos, *lifetimes*) | Acierto al primer intento por parada; dónde se abandona | Menos del 60 % sostenido, o más del 25 % de abandonos ahí | Refuerzo de Reme, ajuste automático, bajar una marcha, Aprendiz, revisión del Jefe que nunca bloquea |
| RD2 | Las alarmas agobian | «¿Cuánto te han agobiado las alarmas?» (1 a 5); uso del modo calma; sesiones que acaban tras una alarma general | Media de 3,5 o más, o más del 10 % de sesiones | Alarmas solo de botín, «No lo sé todavía» sin piloto, modo calma, Aprendiz |
| RD3 | Demasiado texto | Tiempo en el plan del Jefe; fichas cerradas en menos de 3 s | Más del 40 % de fichas cerradas en menos de 3 s | Plan con preguntas cada 2 o 3 pantallas; fichas en capas |
| RD4 | Retos repetidos | Variantes vistas dos veces en 14 días | Más del 15 % | Al menos 2 variantes por ranura y plantillas |
| RD5 | El repaso se vive como deber | Repasos pendientes sin hacer; entrevistas | Quien deja el juego lo atribuye al repaso | Límite de 8, sin rachas, sin avisos fuera del juego, óxido sin pérdidas |
| RD6 | Tanteo | Sesiones con tanteo detectado | Más del 10 % | Las once medidas de 3.3.6 |
| RD7 | Saltarse las explicaciones | Fichas no leídas tras un fallo | Más del 40 % | «Ver la lámina paso a paso» como botón principal; la rueda vuelve con otra variante |
| RD8 | Granjas de botín u oficio | Botín por repetir cajas; días con el tope de lectura | Más del 20 % del botín por repetición | 25 % al repetir, topes, insignias sin monedas |
| RD9 | Llavero inflado | Fallos en el primer repaso tras pulir | Más del 30 % | Una subida al día, 2 tipos y 2 días, práctica fuera de fecha sin efecto |
| RD10 | Economía sin sentido | Monedas sin gastar; minuto de la primera compra | Más de 3000 sin gastar 10 días en más de la mitad; primera compra después de 90 min | Pañuelos baratos, obras visibles, catálogo que crece |
| RD11 | Las insignias presionan | Repetir cajas solo por una insignia | Aparece en más de 1 de cada 5 entrevistas | Nada diario, progreso visible, secretas con pista tras el final |
| RD12 | Vergüenza de pedir pistas | Acierto bajo con pocas pistas | Acierto bajo el 50 % y pistas bajo el 10 % en una misma persona | Oficio igual con pistas, ofrecer tras 2 fallos, «Cliente del Tuerto» |
| RD13 | La pregunta del porqué cansa | «Encaja con dudas»; valoración | 2 de 5 o menos | 1 de cada 3; ajuste «Solo en conceptos nuevos» |
| RD14 | Tres medidas que confunden | «¿Qué significa la barra de oficio?» | Más de 1 de cada 3 no sabe explicarlo | Etiquetas de equipaje y un resumen que nombra cada medida |
| RD15 | Inaccesible con lector de pantalla o solo teclado | Tareas completadas con NVDA y con teclado; revisión automática | Cualquier tarea imposible | Texto equivalente en ruedas, llaves y láminas; atajos reasignables |
| RD16 | Web y escritorio desequilibrados | Diferencia de avance | Quien juega en web siente que le falta el final | Mismo pestillo, botín y rango; invitación clara y sin culpa al escritorio |
| RD17 | Cifras mal estimadas | Datos de las pruebas | Desviación de más del 50 % | Todas las cifras viven en el contenido o en constantes y se recalibran |

**Criterios de éxito de los sistemas:**

| Criterio | Objetivo |
|---|---|
| Acierto al primer intento por parada | Entre el 70 % y el 85 % en al menos 12 de las 16 paradas |
| Fichas leídas tras un fallo | 80 % o más |
| Sesiones con tanteo detectado | Menos del 10 % |
| «No lo sé todavía» antes del Puerto | Lo usas en tus sesiones; tras publicar, el 60 % o más de las sesiones de las paradas 0 a 4 |
| Primera compra | Antes de 90 minutos de juego (medible desde tu sesión de H1, con el mercado mínimo del MVP) |
| Ganas de volver | En tu sesión de H1, dices que volverías y vuelves a jugar en 48 horas; tras publicar, al menos un tercio de las sesiones son de partidas que vuelven (7.4.4, A11) [usuario FP9] |
| Sesión mediana | 20 minutos o más |
| Nadie se siente castigado por el óxido | 0 menciones negativas en tus notas de sesión |
| Facilidad de uso (cuestionario SUS) | 68 o más en tu sesión de H1; 75 o más desde la de la v0.6 (7.6.8) |
| Prueba final de conocimientos | 70 % o más, con ganancia normalizada de 0,4 o más |
| Retención a 2 semanas | 60 % o más |

**Pruebas de juego previstas:** las sesiones, su duración y sus umbrales tienen una sola fuente, el
apartado 7.6.8: no hay probadores externos y las juegas tú, como principiante, con el MVP, la
alfa, la v0.6 y la candidata, y después de publicar se contrastan con los datos de uso [usuario
FP9]. Las dos pruebas propias de los sistemas que proponía este capítulo pedían otras personas y no
se hacen: la de papel queda retirada y la accesibilidad con lector de pantalla, baja visión,
daltonismo y solo teclado la cubren las auditorías manuales de 7.6.6, que haces tú.

[Detalle: riesgos y plan de pruebas](plan/secciones/sistemas-de-juego.md#11-riesgos-de-diseño-y-pruebas-de-juego)

---

## 3.15 Pendientes de este capítulo

| # | Pendiente | Quién decide o hace | Cuándo |
|---|---|---|---|
| 1 | **Decidido el 16-12-2026 [usuario U03]:** el MVP son las paradas 0 a 2 (prólogo, Casilleros y Mercado), con sus 12 insignias, como ya usaba este capítulo. Se publica en el dominio principal [usuario U05] | Usuario | Hecho |
| 2 | Confirmar la lista concreta de las 40 insignias de la alfa y la columna «Entra» del catálogo, ambas [propuesta] | Diseño de sistemas | Antes de H2 |
| 3 | **Resuelto en la revisión 1.1 [canon K93]:** el nombre visible pasa a «Una ficha, no una nota», con el mismo id (`un_informe_no_una_nota`); la frase de Reme y el aviso del Escribano dejan de usar «informe» | Canon | Hecho |
| 4 | Renombrar el conjunto `laminas_archivo` a `laminas_cuaderno` y el filtro `todo_oro` a `todo_pan_de_oro`, para que el código diga lo mismo que la pantalla (K18 y K38) | Núcleo | Al implementar insignias |
| 5 | Claves nuevas de ajustes marcadas con asterisco (`lectura.facil`, `lectura.ajuste_codigo`, `lectura.duracion_avisos`, `juego.aviso_repaso`, `juego.consejos_ferro`, `acceso.zoom`, `acceso.consejos_lector`) y la clave `aspecto.esmalte` en vez de `aspecto.tema` | Sistemas y arquitectura | Fase P |
| 6 | Las 118 insignias llegan como tarde en la v0.6, cada una en la entrega en que su sistema existe (3.10.2): el golpe del día y el modo clásico en la v0.3, las obras en la v0.5 (7.4.1 g), y el taller completo, la carpeta de láminas y el contrarreloj en la v0.6. Si algún sistema se retrasa, sus insignias se retrasan con él | Hoja de ruta | Al planificar cada entrega |
| 7 | Paleta de daltonismo azul y amarillo (tritanopía) con su verificación de contraste | Dirección creativa | Antes de la 1.0 |
| 8 | Reparto de la carga del repaso: implementarlo y probarlo | Núcleo | H2 |
| 9 | Recordatorio de repaso en escritorio [U17]. El plugin de notificaciones de Tauri funciona, pero en escritorio no programa avisos: solo avisa con la app abierta [verificado en S9]. La pregunta, en 7.12.3 | Usuario y arquitectura | Inicio de H2 |
| 10 | Contrarreloj en la 1.0 [U18] y voces y murmullos [U16]. **Datos de uso anónimos: decidido (b) el 16-12-2026 [usuario U04]**, opcionales y apagados por defecto; diseño en 6.11.6, pantallas en 4.11.8 y ajuste en 3.12.11 | Usuario | Según canon f.3 (U04, hecho) |
| 11 | Corregir en la sección de pantallas: llavero de 3 dientes y consolidada (P16 y CMP-07), sin racha en el repaso y el expediente (P17 y P19), rango por oficio (CMP-06), sin deuda con el Tuerto (CMP-05), selector de modo de color con cuatro valores (CMP-19). Los identificadores entre paréntesis son componentes de 4.12 | Pantallas | Fase P |
| 12 | Fichas de pantalla de P33 a P36 (mercado, trastienda, máquina del Tuerto, versión de escritorio) y P08.17 a P08.19 (ronda del sereno, mesa de trabajo, golpe del día) | Pantallas | Fase P |
| 13 | Calibrar con pruebas de juego todas las cifras [estimación]: tiempos, economía, oficio, rareza interna y umbrales de tanteo | Tus sesiones de prueba | Tus sesiones de H1, H2 y la v0.6 (7.6.8) [usuario FP9] y, desde la publicación del MVP, los informes de datos de uso (2.10.3) [usuario U04] |
