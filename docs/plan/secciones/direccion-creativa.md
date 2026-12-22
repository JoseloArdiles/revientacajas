# Dirección creativa y de arte

> Ajustada al canon 1.2 el 18-12-2026 (tarea FP3). Aplica también la decisión FP9 del 18-12-2026
> (plan 1.5): las pruebas de §10.1 las hace el propio usuario, sin probadores externos.

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Revientacajas: el golpe del siglo** — el videojuego para aprender Rust jugando.
> Sección del plan maestro: concepto, mundo, personajes, identidad visual, movimiento,
> explicaciones visuales, 2D/3D, audio y voz.
> Redactado en diciembre de 2026. Todo lo marcado como **[verificado]** se ha comprobado
> en esta máquina o en la fuente original; lo marcado como **[sin verificar]** es una
> recomendación que hay que confirmar antes de usarla.

---

## Índice

0. [Resumen de decisiones](#0-resumen-de-decisiones)
1. [Concepto](#1-concepto)
2. [Mundo y narrativa](#2-mundo-y-narrativa)
3. [Tres direcciones visuales y la elegida](#3-tres-direcciones-visuales-y-la-elegida)
4. [Sistema de tokens de «Esmalte y pan de oro»](#4-sistema-de-tokens-de-esmalte-y-pan-de-oro)
5. [Lenguaje de movimiento](#5-lenguaje-de-movimiento)
6. [Explicaciones visuales didácticas](#6-explicaciones-visuales-didácticas)
7. [2D frente a 3D](#7-2d-frente-a-3d)
8. [Dirección de audio](#8-dirección-de-audio)
9. [Voz y tono del texto](#9-voz-y-tono-del-texto)
10. [Riesgos, decisiones abiertas y qué se ha verificado](#10-riesgos-decisiones-abiertas-y-qué-se-ha-verificado)

---

## 0. Resumen de decisiones

| Tema | Decisión |
|---|---|
| Fantasía | Ser el revientacajas más fino de la ciudad: el que no fuerza las cerraduras, las **entiende**. Cada cerradura entendida es una regla de Rust aprendida. |
| Ciudad | **Herrumbre**, puerto de mar inventado en unos años treinta que nunca existieron. El salitre oxida todo menos las cajas del maestro cerrajero Ferrán. («Herrumbre» es óxido: el guiño a Rust es deliberado.) |
| Estructura | Prólogo + **15 distritos** (uno por bloque del Libro de Rust, en su orden; el Archivo Municipal tiene dos salas y un solo pestillo) + el golpe final en el Banco Central. 3 distritos de expansión para los capítulos avanzados. |
| Compilador | **El Escribano**: un autómata de latón que vive dentro de cada cerradura, lee tu código antes de dejar moverse el mecanismo y escribe los errores reales de `rustc` en una ficha. Habla de usted. |
| Tiempo de ejecución | **La inspectora Montero**: llega cuando el programa entra en pánico. Separa para siempre «error al compilar» (Escribano, antes) de «fallo al ejecutar» (inspectora, después). |
| Giro final | El Jefe es Aurelio Ferrán, el cerrajero que construyó todas las cajas. El golpe del siglo era un aprendizaje: dentro de la cámara no hay dinero, hay un taller. El último reto es **escribir** tu propia cerradura (código Rust real, compilado en local). |
| Dirección visual | **«Esmalte y pan de oro»**: la interfaz está hecha con los materiales de una caja de caudales de los años treinta (esmalte verde, latón, marfil de esfera, filete dorado a pincel). Elegida frente a «Cianotipo del cerrajero» y «Teatro de papel». |
| Modo noche / día | Noche: **esmalte verde botella** bajo luz de farola. Día: **esmalte celadón** de máquina de oficina. Nunca negro puro ni crema. |
| Tipografía (OFL) | **Besley** (títulos y placas), **Archivo** (interfaz y lectura), **Recursive** (código y notas a lápiz). Opcional: **Atkinson Hyperlegible Next** como fuente de lectura fácil. |
| Lo memorable | **La puerta y su dial.** Es el héroe de la portada, el selector de respuestas en cada reto y el protagonista del único momento orquestado: la apertura. Todo lo demás, sobrio. |
| Metáfora central | El valor vive en una **taquilla** de la consigna (heap) o en tu **bandeja** (stack). El dueño tiene la **llave patentada** (no se puede duplicar). Mover es entregar la llave. Prestar es dar un **pase de visita** (`&`) o un **pase de obra** (`&mut`). |
| Progreso | **Ruedas** de la cerradura (retos de una caja), **15 pestillos** de la cámara final (distritos), **llavero** (dominio de cada concepto; las llaves que no repasas **se oxidan**). |
| 2D / 3D | Interfaz y explicaciones en **2D vectorial** (exactas, accesibles, con temas). Objetos y escenarios en **3D de Blender 5.2.3 LTS** renderizados a imagen y secuencias (estilo «vitrina esmaltada»). 3D en tiempo real solo como extra. |
| Audio | Foley mecánico real (dial, ruedas, pestillos), jazz negro de salón con color hispano (bandoneón, trompeta con sordina, contrabajo), **música adaptativa por capas** que crece al alinear ruedas. Subtítulos de sonido. |
| Voz | Tres registros: **interfaz** (llano y exacto), **personajes** (sabor negro con humor), **didáctico** (término real + metáfora + ejemplo). Tuteo en todo salvo el Escribano. |

---

## 1. Concepto

### 1.1 La fantasía del jugador, en una frase

> **Eres el aprendiz de revientacajas más fino de Herrumbre: no fuerzas las cerraduras, las entiendes, y cada cerradura que entiendes es una regla de Rust que ya es tuya.**

La fantasía no es «ser un ladrón», es **ser un experto**. Lo que se siente al jugar es lo
mismo que se siente al aprender Rust bien: al principio el mecanismo parece caprichoso;
después, cada pieza tiene una razón y la cerradura cede sola.

### 1.2 Pilares de diseño

| # | Pilar | Qué significa | Prueba para decidir |
|---|---|---|---|
| 1 | **Jugar es aprender** | Cada mecánica es un concepto de Rust. Si quitas el Rust, no queda juego. | ¿Se puede resolver este reto sin entender el concepto (probando al azar, por descarte)? Si sí, se rediseña. |
| 2 | **Fallar enseña** | Salta la alarma, pero **siempre** se abre la explicación. Fallar cuesta botín, nunca progreso ni conocimiento. | ¿Después de fallar, el jugador sabe exactamente por qué y qué haría distinto? Si no, falta explicación. |
| 3 | **Lo invisible se ve** | La cerradura es de cristal: memoria, dueños, préstamos y tipos se ven moverse junto al código. | ¿El concepto tiene un dibujo fiel que se mueve línea a línea con el código? |
| 4 | **El compilador es un aliado** | El Escribano lee tu código antes de abrir y te dice qué regla falla y cómo arreglarlo, con el mensaje real de `rustc`. Aprender a leer errores es parte del juego. | ¿El jugador ha visto el mensaje original y entiende cada parte (código, línea, dibujo, `help:`)? |
| 5 | **Oficio, no examen** | Ritmo de golpe artesanal: calma, precisión, sin cronómetros por defecto. La tensión viene de la historia y del sonido, no de un reloj. | ¿Hay algo que meta prisa sin enseñar nada? Se quita. |

### 1.3 Anti-pilares (lo que el juego **no** es)

- **No es un examen disfrazado.** Nada de preguntas tipo test sobre fondo bonito. Cada pregunta ocurre en una cerradura, tiene consecuencia visible y se explica con el mecanismo.
- **No es una terminal ni un IDE.** El juego es una interfaz gráfica. El editor de código completo aparece solo en la versión de escritorio, con el taller preparado: en el taller y en la caja del distrito desde la parada 3 (`J03`; `J00` a `J02` son siempre de montaje, canon K98). En la web, las paradas 0 a 4 piden escribir unas pocas líneas «con red» (canon K81), sin editor completo.
- **No se gana a palancazos.** Probar todas las opciones no debe ser la mejor estrategia: el botín se reduce con cada alarma y la explicación aparece igual. (Lo concreta `sistemas-de-juego.md`, §3.3 y §3.7; canon K78.)
- **No miente para simplificar.** Toda metáfora es técnicamente fiel o lleva el sello «Simplificado» y dice qué deja fuera (ver §6.1).
- **No castiga con tiempo ni borra progreso.** Sin límites de tiempo por defecto. Sin «vidas» que te devuelvan al principio.
- **No manipula.** Nada de rachas que culpabilizan, notificaciones insistentes ni monedas de pago. Se vuelve al juego porque apetece.
- **No glorifica la violencia.** Sin armas ni víctimas: robos de guante blanco, comedia negra amable.
- **No es la terminal antigua con otra piel.** El ASCII del juego actual se conserva como homenaje (créditos, un easter egg), no como estética.

### 1.4 El bucle en una imagen

```
  Plano de la Línea 1 ──▶ El plan del Jefe ───▶ Cajas del distrito ──▶ Caja del distrito ──▶ Insignia
   (elige distrito)       (mini-lección con      (retos cortos:          (reto grande; en        y pestillo
                           metáfora y código)     hucha, caja fuerte)     escritorio: código      retirado en
                                 ▲                       │                 real compilado)         la cámara
                                 │                       ▼                                         final
                                 │              ¿Fallo? Piloto + ficha del
                                 └────────────  Escribano + lámina explicativa
                                                + repetir con otra variante
```

---

## 2. Mundo y narrativa

### 2.1 La ciudad: Herrumbre

**Dónde y cuándo.** Herrumbre es un puerto de mar inventado, de habla hispana, en una década
de 1930 que nunca existió. Hay tranvías verdes y marfil, telégrafos, tubos neumáticos en las
oficinas, autómatas de relojería, farolas de sodio de luz ámbar recién instaladas y lluvia
casi todas las noches. No hay referencias a países, guerras ni políticos reales.

**La regla del mundo (por qué las cajas son de Rust).** El salitre del puerto oxida todo: las
barandillas, los tranvías, las bisagras. Todo menos las cajas que fabricó **Ferrán y Cía.**,
la cerrajería del maestro **Aurelio Ferrán**. Ferrán no construía cajas más gruesas: construía
cajas **con reglas**. Cada cerradura sigue un capítulo de su manual, **el Libro** (en el juego,
el Libro es el *Rust Book*; enlazamos a su traducción en <https://book.rustlang-es.org>). Y
dentro de cada cerradura hay un **Escribano**, un autómata que comprueba cada intento contra
las reglas antes de dejar girar el mecanismo. Por eso en Herrumbre no se abre una caja a golpes:
se abre entendiendo sus reglas. Por eso el juego enseña Rust.

> «En Herrumbre todo se oxida menos las cajas de Ferrán. Y no es por el acero: es por las reglas.»
> — Reme, la primera noche

**Atmósfera.** Noche húmeda, luz ámbar de farola sobre esmalte verde mojado, reflejos de latón,
vapor de las alcantarillas, el zumbido de los cables del tranvía. Ruido de fondo amable, no
amenazante: es una ciudad que da un poco de miedo y bastante cariño. Comedia negra, no drama.

**Material de la ciudad.** Tres materiales cuentan la historia visual (y son la paleta, §4):
- **Esmalte** (verde botella de noche, celadón de día): las cajas, los tranvías, las fachadas buenas.
- **Latón y pan de oro**: los diales, las placas, los filetes pintados a pincel, el botín.
- **Herrumbre**: lo que se rompe y se descuida. Sale en las ilustraciones (manchas de óxido en lo que fuerza el Palanca) y en las llaves del llavero que no repasas. Nunca en la interfaz.

### 2.2 Los distritos: el temario hecho ciudad

Los distritos siguen el orden del Libro. Los números de capítulo son los mismos en la edición
original y en la traducción española [verificado en la tabla de contenidos de
book.rustlang-es.org]. La sección de temario fija el corte exacto de cada reto (por eso los
comentarios, Libro 3.4, van en la parada 0; canon K22 y c.1); esta tabla fija
**dónde ocurre**, **qué metáfora visual manda** y **cómo suena**.

| Parada | Distrito | Capítulo del Libro | Conceptos | Escenario y caja | Metáfora visual que manda | Música y ambiente |
|---|---|---|---|---|---|---|
| 0 | **Estación del Norte** (prólogo) | 1 y 3.4 (el juego del capítulo 2 se **juega** aquí, sin código, y se programa en la parada 4) | `fn main`, `println!`, `cargo`, comentarios; el juego de adivinar del capítulo 2 **es** el Revientacajas original | La consigna de la estación: tu primera hucha | El programa es una receta que el Escribano lee de arriba abajo; `main` es la puerta de entrada | Piano solo, lluvia en la marquesina, silbato de tren |
| 1 | **Barrio de los Casilleros** | 3.1 | `let`, `mut`, constantes, *shadowing* | Oficina de apartados del barrio | **Casillero con etiqueta**: sellado con lacre (inmutable) o con tapa abierta (`mut`); *shadowing* es poner la misma etiqueta en un casillero nuevo | Contrabajo en pizzicato y escobillas |
| 2 | **Mercado de Pesos y Medidas** | 3.2 | Enteros (tamaño y signo), flotantes, `bool`, `char`, tuplas, arrays, desbordamiento | Mercado de abastos con básculas | **El molde**: cada tipo es un recipiente de tamaño fijo; un `u8` es una cajita de 8 compartimentos; el desbordamiento es la báscula que no marca más | Organillo callejero en 3/4, pregones |
| 3 | **Calle de los Oficios** | 3.3 | Funciones, parámetros, retorno, expresiones y sentencias | Talleres de relojero, sastre y cerrajero | **El taller**: ventanilla de entrada (parámetros con tipo), mostrador de salida (retorno); lo último sin `;` es lo que se entrega | Marimba y percusión de taller |
| 4 | **Cocheras del Tranvía** | 3.5 (y el juego del capítulo 2, ahora programado) | `if`/`else`, `loop`, `while`, `for`, rangos, `break` con valor | Depósito de tranvías con agujas y una vía circular | **La aguja de desvío** (`if`), **la vía circular** (`loop`), **la palanca de freno** (`break`), **parada a parada** (`for`) | Swing rítmico, campanas de tranvía |
| 5 | **El Puerto** | 4.1 | *Ownership*, pila y montículo, mover, `Copy`, `clone`, liberar (*drop*), `String` frente a literal | La consigna del muelle | **La llave patentada y la taquilla** (§6) | Viento grave, sirena de niebla, acordeón lento |
| 6 | **El Archivo Municipal** | 4.2 y 4.3 | Referencias, `&` y `&mut`, reglas de préstamo, referencias colgantes, *slices*, `&str` | Archivo con dos salas: «Ventanillas de consulta» (`p06a`, referencias y préstamos) y «Sala de recortes» (`p06b`, *slices*); un solo pestillo | **Pase de visita** (muchos a la vez) y **pase de obra** (uno, puerta cerrada); el *slice* es una ventanilla que enmarca un tramo | Cuarteto de cuerda en pizzicato, reloj de pared |
| 7 | **La Jefatura** | 5 | `struct`, instancias, métodos, `impl`, `&self`, funciones asociadas | Comisaría central, sala de fichas | **El formulario y la ficha**: la definición es el formulario en blanco; la instancia, la ficha rellena; los métodos, los sellos que se le aplican | Ostinato de contrabajo tenso, máquinas de escribir |
| 8 | **Casino Oriente** | 6 | `enum`, variantes con datos, `Option`, `match` exhaustivo, `_`, `if let`, `let else` | Casino con ruleta | **Selector rotativo** (una sola posición a la vez) y **rampas clasificadoras** (`match`: una rampa por variante) | Bolero con trompeta con sordina, murmullo de sala |
| 9 | **El Ayuntamiento** | 7 (y 14) | Paquetes, *crates*, `mod`, `pub`, rutas, `use`, archivos | Laberinto de departamentos | **El organigrama**: departamentos (módulos), ventanilla «Atención al público» (`pub`), despachos privados por defecto | Marcha pomposa con tuba (irónica) |
| 10 | **Gran Hotel Continental** | 8 | `Vec`, `String` en UTF-8, `HashMap` | Recepción, consigna y guardarropa del hotel | **Estante extensible** (`Vec`, se muda cuando se llena), **cinta de teletipo** (`String`, bytes UTF-8), **guardarropa con resguardos** (`HashMap`) | Jazz de salón: piano, clarinete, contrabajo |
| 11 | **Correos y Telégrafos** | 9 | `panic!`, `Result`, `unwrap`, `expect`, operador `?` | Central de correos con tubos neumáticos | **El apartado** (hay carta o no) y **el telegrama** (llegó bien o trae el motivo del fallo); `?` devuelve el telegrama de error a quien te lo encargó | Percusión en ritmo de morse, cuerdas |
| 12 | **Barrio de los Gremios** | 10.1 y 10.2 | Genéricos, *traits*, implementaciones, límites de *trait* | Casas gremiales con insignias en la puerta | **Insignia de gremio** (*trait*: promesa de saber hacer algo) y **molde ajustable** (genéricos) | Forja: yunque, metales, coro de trabajo |
| 13 | **La Torre del Reloj** | 10.3 | *Lifetimes*, anotaciones, elisión, `'static` | Maquinaria de la torre en la plaza mayor | **Cintas de tiempo** junto al código e **hilos de latón** que atan entradas y salida | El tictac marca el tempo; celesta, campanadas |
| 14 | **La Maqueta** | 11 (y 12) | Pruebas: `#[test]`, `assert!`, `assert_eq!`, `should_panic`, `cargo test` | Almacén abandonado con una maqueta a escala del Banco | **El ensayo**: cada prueba es un ensayo del golpe en la maqueta; verde si sale, rojo si no | Vibráfono minimalista, pensativo |
| 15 | **La Conservera del Muelle** | 13 | *Closures*, captura, iteradores, `map`, `filter`, `sum`, `collect`, pereza | Fábrica de conservas con cintas transportadoras | **La cinta transportadora** (no se mueve hasta que alguien recoge al final) y **la navaja con bolsillo** (*closure* que se lleva cosas de su entorno) | Ritmo mecánico en bucle, marimba y metal |
| ★ | **Banco Central de Herrumbre** | Todo | Repaso integrador; reto final de código real en escritorio (un buscador al estilo del proyecto del capítulo 12) | La cámara acorazada de los **15 pestillos** | Todas las anteriores a la vez | El tema principal completo, big band negra |

**Expansión (después de la versión 1.0):**

| Parada | Distrito | Capítulo | Metáfora |
|---|---|---|---|
| 16 | **Los Muelles de la Grúa** | 15 | `Box` (taquilla para lo que no cabe en la bandeja), `Rc` (llavero de copias contadas por el conserje), `RefCell` (pases que revisa la inspectora **al ejecutar**) |
| 17 | **La Central Telefónica** | 16 | Hilos (cuadrillas de operadoras), canales (tubo neumático: muchas bocas de envío, una de recepción), `Mutex` (la única llave del cuarto de control) |
| 18 | **El Hipódromo** | 17 | *Futures* (boleto de apuesta que no vale nada hasta que corre la carrera), `.await` (esperar en la ventanilla de cobro) |

### 2.3 El plano de Herrumbre

El selector de distritos es **el plano de la Línea 1 del tranvía**: una línea con paradas, una por
distrito. La numeración tiene sentido porque el contenido **es** una secuencia. El plano tiene
dos vistas: **Plano** (esquema de líneas, accesible con teclado y lector de pantalla) y
**Ciudad** (render ilustrado de la ciudad, día o noche, con las ventanas del distrito encendidas
según tu progreso).

```
                                  N
   ┌───────────────────────────────────────────────────────────────────────────────┐
   │   ⌂ 0 Estación del Norte ═══ vía del tren nocturno ═══════════════════════     │
   │        │                                                                      │
   │        1 Barrio de los ─── 2 Mercado de Pesos ─── 4 Cocheras del Tranvía      │
   │          Casilleros          y Medidas                 │                      │
   │              │                   │                     │                      │
   │              └──── 3 Calle de ───┘                     │                      │
   │                    los Oficios                         │                      │
   │                                                        │                      │
   │   6 Archivo ─── 7 Jefatura ─── 9 Ayuntamiento     13 TORRE DEL RELOJ          │
   │   Municipal          │               │            (plaza mayor)               │
   │       ▲              8 Casino ───────┴─── ★ BANCO CENTRAL ─── 10 Gran Hotel   │
   │       │                Oriente               ▲                     │          │
   │       │          12 Barrio de los ───────────┘   14 La Maqueta     11 Correos │
   │       │             Gremios                     (almacén)        y Telégrafos │
   │       │                                                                       │
   │ ~~~~~ 5 EL PUERTO ~~~~~~~~~~~~~~~~~~~~~~~~~~~~ 15 La Conservera ~~~~~~~~~~~~~~│
   │ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ mar ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
   └───────────────────────────────────────────────────────────────────────────────┘
   La Línea 1 recorre las paradas en orden: 0 → 1 → 2 → 3 → 4 → 5 → 6 → … → 15 → ★
```

**Cómo se marca cada parada en la vista Plano.** Cada parada es un disco con un anillo de una
muesca por caja obligatoria, contando la caja del distrito (canon d.2). La Estación del Norte
también tiene 4: la taquilla de la estación cuenta como su caja 1 [usuario FP12, K103]. Una parada
**convalidada** con la prueba de acceso se dibuja con el **disco sin rellenar**, el anillo con las
cajas que de verdad están abiertas y un **sello propio** junto al disco: un sello redondo de latón
con una ✓ grabada, que se distingue por la forma y no solo por el color, con el texto
«Convalidada. El pestillo pide su caja del distrito.». No se dibuja como terminada: el pestillo de
esa parada sigue echado hasta abrir su caja del distrito, y al abrirla pasa a «Terminada» (disco
relleno) [usuario FP13, regla 4]. Estados completos en UX P05.

### 2.4 Arco narrativo

```mermaid
flowchart LR
    P["Prólogo<br/>Estación del Norte<br/>llegas a Herrumbre"] --> A1
    subgraph A1["Acto I: el oficio (paradas 1 a 4)"]
      direction TB
      a1["Primeros trabajos con el Jefe<br/>conoces a Reme, Ferro y el Tuerto"]
      a2["Aparece el Palanca<br/>y su caos"]
    end
    A1 --> A2
    subgraph A2["Acto II: las reglas (paradas 5 a 9)"]
      direction TB
      b1["El Puerto: la llave patentada<br/>el Banco guarda algo de Ferrán"]
      b2["Archivo, Jefatura, Casino,<br/>Ayuntamiento: los planos del Banco"]
    end
    A2 --> A3
    subgraph A3["Acto III: el plan (paradas 10 a 15)"]
      direction TB
      c1["Hotel, Correos, Gremios, Torre:<br/>llave, horario, permisos, tiempo"]
      c2["La Maqueta: ensayo general<br/>la Conservera: la ruta de escape"]
    end
    A3 --> F["El golpe del siglo<br/>Banco Central"]
    F --> G["Giro: el Jefe es Ferrán<br/>dentro no hay dinero: hay un taller"]
    G --> R["Reto final:<br/>escribe tu propia cerradura"]
    R --> E["Epílogo:<br/>maestro cerrajero de Herrumbre"]
```

**Prólogo.** Llegas en el tren nocturno con una maleta y una carta de recomendación. El Jefe te
espera en el andén. Te pide abrir una taquilla de la consigna «para ver cómo piensas». Es el
juego de adivinar del capítulo 2 del Libro: el Revientacajas original, ahora con interfaz.

**Acto I: el oficio (paradas 1 a 4).** Trabajos pequeños. Aprendes a leer el código como lee el
Escribano. Conoces a Reme y a su cangrejo de cuerda, Ferro, y al Tuerto en su carrito; las
escenas de la banda ocurren en el **Bar La Ganzúa**, en el Barrio de los Casilleros (canon c.3).
Aparece el Palanca reventando una báscula del mercado (desbordamiento) y dejando un tranvía dando
vueltas sin fin en las cocheras (`loop` sin `break`). La inspectora Montero, que ya asomó la
primera noche en la estación (canon c.3), vuelve siguiendo el rastro del Palanca.

**Acto II: las reglas (paradas 5 a 9).** El corazón del temario. En el Puerto aprendes la llave
patentada y descubres que el Banco Central guarda «algo de Ferrán». En el Archivo buscas los
planos; en la Jefatura cambias tu ficha (y la inspectora te pilla... y te deja ir: «Tu ficha
está bien rellena. La del Palanca, no.»); en el Casino el Palanca se juega su parte; en el
Ayuntamiento consigues el plano maestro de un despacho privado.

**Acto III: el plan (paradas 10 a 15).** Preparación del golpe: la llave del director en el
guardarropa del Gran Hotel, el horario de la cámara en un telegrama interceptado, el
reconocimiento del gremio de cerrajeros (donde ves el retrato de un maestro desaparecido hace
veinte años), la sincronización en la Torre del Reloj. En la Maqueta ensayáis el golpe con
pruebas; el Palanca se une a regañadientes. En la Conservera el Palanca intenta un atajo
«inseguro», deja el barrio a oscuras y tú lo arreglas.

**El golpe del siglo.** La cámara del Banco Central tiene 15 pestillos, uno por distrito. Cada
distrito que terminaste retiró uno. El último reto los integra todos.

**El giro.** Dentro no hay dinero. Hay un taller: una mesa, herramientas, una cerradura a medio
hacer y el Libro abierto por la última página. El Jefe se quita los guantes. Es **Aurelio
Ferrán**. Construyó todas las cajas de la ciudad, se está haciendo mayor y necesitaba a alguien
que no las forzara, que las entendiera. Montó «el golpe del siglo» para encontrarlo. La
inspectora lo sabía desde la Torre del Reloj.

**El reto final.** «La caja del siglo no se abre: se escribe.» Escribes tu propia cerradura:
código Rust real que se compila y se comprueba **solo en la versión de escritorio** (compilar
código ajeno en el servidor es un riesgo de seguridad). En la versión web, el reto final se
resuelve montando piezas de código y termina con una invitación clara a instalar la versión de
escritorio para escribirlo de verdad.

**Epílogo.** Tu cerradura se instala en la nueva cámara de la ciudad. El Palanca pasa a ser tu
primer aprendiz (y sigue siendo tu rival). Después del final, las **Noches libres**: retos de
repaso para pulir las llaves que se han oxidado.

### 2.5 Pistas sembradas del giro

Para que el giro se sienta justo, se siembran pistas que se entienden al volver a mirarlas:

1. En el prólogo, el Jefe abre la consigna de la estación **sin mirar el número**.
2. Nunca se quita los guantes. En el plan del Jefe del Mercado se ve una quemadura de fragua en la muñeca.
3. Su reloj de bolsillo lleva grabado «F. y Cía.», igual que todas las cerraduras.
4. En la Jefatura, el Escribano se dirige a él una sola vez como «maestro». Nadie lo comenta.
5. En el Barrio de los Gremios, el retrato del maestro desaparecido lleva el mismo bastón con empuñadura en forma de llave.
6. En la Torre del Reloj, si miras por el ventanal, el Jefe y la inspectora hablan en la plaza como viejos conocidos.

### 2.6 Personajes

Cada personaje tiene un **rol pedagógico** concreto: nadie está de adorno. También tiene un
**color firma** de la paleta (§4), que se repite a propósito en las láminas didácticas.

#### El jugador: alias a elegir (por defecto, «Gato»)

| | |
|---|---|
| Rol narrativo | Recién llegado a Herrumbre. Aprendiz de la banda. |
| Rol pedagógico | Es quien aprende. Su **Cuaderno** recoge apuntes automáticos de cada concepto y su **Llavero** muestra lo que domina (§4.9). |
| Personalidad | La elige el jugador en algunas respuestas de diálogo: **prudente**, **chulesco** o **curioso**. No cambia la dificultad ni el contenido. |
| Aspecto | Silueta con gorra o sombrero, bufanda y guantes de cuero. Rostro poco detallado para que cualquiera se identifique. Tres siluetas sin género marcado y un pañuelo: al empezar, uno de cuatro colores lisos (latón, por defecto; granate, azul telégrafo y cardenillo); los demás se ganan por rango o se compran en el mercado (canon K12). |
| Cómo se le nombra | Con el alias que escriba (de 1 a 20 caracteres). Por defecto, los textos usan construcciones neutras («Te esperan en el Puerto», no «Estás listo»); en Ajustes se puede elegir trato femenino o masculino (canon b.1). |

#### El Jefe (nombre real: Aurelio Ferrán)

| | |
|---|---|
| Rol narrativo | Organiza el golpe del siglo. Mentor distante. Es el giro final. |
| Rol pedagógico | **Da el plan del Jefe**: la mini-lección al empezar cada distrito, siempre con la misma estructura: situación del golpe, concepto con metáfora, ejemplo mínimo de código, la regla en una frase y qué vigilará el Escribano. Cita «el Libro» y enlaza al capítulo real. |
| Personalidad | Sobrio, paciente, frases cortas, ironía seca. Nunca grita, nunca improvisa. Odia las palancas. |
| Muletillas | «Lo dice el Libro.» «Una caja no se fuerza: se entiende.» |
| Aspecto | Unos 65 años, abrigo largo verde botella, bastón con empuñadura de latón en forma de llave, guantes que no se quita, reloj de bolsillo. Su base es la trastienda de una relojería cerrada, **Relojería La Puntual**. |
| Color firma | Esmalte profundo y latón. |

#### El Tuerto (Tobías Lupiáñez)

| | |
|---|---|
| Rol narrativo | Vende en el mercado negro. Su **carrito** plegable aparece en cada distrito (las pistas, dentro de la rueda); su **mercado** vende cosméticos y su **máquina** es el modo clásico. |
| Rol pedagógico | **La escalera de pistas**, siempre en orden. Nunca da la solución ni elimina opciones: vende maneras de mirar. **Estetoscopio**: te dice qué concepto está en juego («escucha: esto va de préstamos»). **Rayos X**: resalta las líneas decisivas y abre la lámina parada justo antes de la línea conflictiva. **Chuleta**: un ejemplo resuelto parecido, no igual. Aparte, el **silenciador** (30 monedas, hasta 3 en el bolsillo): se pone antes de probar y, si esa combinación falla, no se enciende piloto; la rueda vuelve igual, con otra variante (canon K30). Las pistas no se pagan con el monedero: el Tuerto se queda una parte del botín de esa rueda, que la interfaz dice en monedas, así que nunca bloquean ni dejan deudas (canon K08 y K33). Precios y equilibrio: `sistemas-de-juego.md` §3.9 y §3.10 y canon d.5. |
| Personalidad | Pícaro, regateador adorable, refranero torcido. Bromea con todo menos con la calidad de su género. |
| Muletillas | «Yo vendo pistas, no milagros.» «Aquí no se fía, colega.» (del juego original; solo en el mercado de cosméticos, porque las pistas nunca se fían ni se niegan: canon K08) |
| Aspecto | Parche en un ojo y lupa de joyero encajada en el otro. Chaleco de mil bolsillos. Un carrito-quiosco que se despliega como una caja de herramientas. |
| Color firma | Granate. |

#### Reme (Remedios Albiol, «la Telegrafista») y Ferro

| | |
|---|---|
| Rol narrativo | Compañera de banda. Antigua telegrafista de Correos, ahora cerrajera. |
| Rol pedagógico | **La mentora durante los retos.** Explica los errores en llano después de la ficha del Escribano, reformula, hace de «patito de goma» («explícamelo tú») y celebra sin condescender. Admite cuando algo es difícil. Tras dos fallos seguidos en un mismo concepto da el **refuerzo de Reme** (gratis) y, tras la alarma general, propone «Bajar una marcha» (canon K07 y b.5). |
| Personalidad | Cálida, rápida, curiosa, con humor ligero. Habla como alguien que también tuvo que aprenderlo. |
| Aspecto | Gafas redondas, auriculares de telegrafista al cuello, mono de trabajo, lápiz en la oreja. |
| Color firma | Azul telégrafo. |
| **Ferro** | Un cangrejo de cuerda de latón que construyó Reme. Es un **guiño a Ferris**, la mascota de la comunidad Rust (Ferris está dedicado al dominio público con CC0 [verificado en rustacean.net]; aun así, Ferro es un diseño propio). Ferro es el **puntero de los consejos**: camina de lado por la interfaz y señala con la pinza una línea de código o una pieza de la lámina. No habla: hace clic-clic. |

#### El Palanca (Rómulo Bravo)

| | |
|---|---|
| Rol narrativo | Rival. Compite por el mismo golpe y deja cajas reventadas y alarmas por la ciudad. |
| Rol pedagógico | **Los antiejemplos.** Su código hace `unwrap()` en todo, clona sin pensar, ignora los avisos. Da pie a los retos «Arregla el desastre del Palanca» (leer y depurar código ajeno). Tiene arco de redención: en la Maqueta descubre las pruebas. |
| Personalidad | Fanfarrón, rápido, gracioso, impaciente. No es malvado: es alguien que todavía no ha entendido que entender es más rápido. |
| Muletillas | «¿Leer el plano? Yo hago palanca.» «Si no compila, se clona. Y si no, se clona más.» |
| Aspecto | Grande, tirantes, chaqueta de cuadros, palanqueta al hombro, siempre con prisa. Las cosas que toca acaban con manchas de óxido. |
| Color firma | Herrumbre. (Sí: el que todo lo cambia a lo bruto lleva el color de la mutación en las láminas. Es un guiño, no una regla.) |

#### La inspectora Asunción Montero

| | |
|---|---|
| Rol narrativo | Persigue a la banda. Al final, aliada (y vieja conocida de Ferrán). |
| Rol pedagógico | **Personifica el tiempo de ejecución.** Llega cuando el programa entra en pánico: índice fuera de rango, `unwrap()` sobre `None`, división entre cero, *slice* que corta una `ñ` por la mitad. En la Maqueta enseña las pruebas («Yo no me fío: compruebo»). En la expansión revisa los préstamos de `RefCell`, que se comprueban al ejecutar. |
| Contraste clave | «El Escribano te avisa antes de ejecutar. Yo llego después, cuando ya está ejecutándose.» Esta frase separa para siempre los errores de compilación de los pánicos. |
| Personalidad | Metódica, irónica, justa. Nunca humilla. Respeta el oficio. |
| Aspecto | Gabardina gris azulada, sombrero, placa, cuaderno de notas y una linterna. Su firma visual en pantalla es **un cono de luz de linterna** que recorre la línea donde ocurrió el pánico. |
| Color firma | Gris azulado y luz de linterna. |

#### El Escribano (el compilador)

| | |
|---|---|
| Rol narrativo | Autómata de latón que vive tras un ventanuco de cristal en la puerta de cada caja de Ferrán. Inspirado en los autómatas escritores del siglo XVIII (como *El escritor* de Jaquet-Droz). |
| Rol pedagógico | **Es `rustc`.** Lee tu código entero antes de dejar moverse el mecanismo. Sus fichas reproducen el formato real de los errores (`error[E0382]`, la flecha `-->` con archivo y línea, el dibujo con `^^^^` y las sugerencias `help:`), muestran el mensaje original en inglés y lo traducen. Los avisos (*warnings*) son notas al margen a lápiz: no impiden abrir. |
| Personalidad | Formal, exacto, cortés, sin sarcasmo. Nunca dice «mal»: dice qué regla, dónde y cómo arreglarlo. Es el único personaje que **habla de usted**: así su voz se reconoce al instante. |
| Muletillas | «Con su permiso: no compila.» «Conforme. Doy fe.» |
| Aspecto | Busto de autómata con cara de porcelana esmaltada marfil, ojos de cristal y pluma de latón. Cuando trabaja se oye su mecanismo de relojería y el rasgueo de la pluma. Al aprobar, estampa el sello **Conforme**. |
| Color firma | Marfil de porcelana y latón. |

### 2.7 Muestras de diálogo

**El plan del Jefe: El Puerto (ownership).**

> **El Jefe:** En el puerto, cada taquilla tiene una sola llave. Una. Ni copias ni duplicados de feria.
>
> **El Jefe:** Si le das la llave a otro, la taquilla ya no es tuya. Puedes acordarte del número, pero no abrirla.
>
> **El Jefe:** El Libro lo llama *ownership*: cada valor tiene un único dueño. Cuando el dueño se va, la taquilla se vacía. Sola. Sin que nadie pase a recoger.
>
> ```rust
> let botin = String::from("lingotes");  // botin tiene la llave
> let maleta = botin;                    // ahora la tiene maleta
> // botin ya no puede abrir la taquilla
> ```
>
> **El Jefe:** La regla en una frase: **una llave, un dueño**.
>
> **El Jefe:** Y el Escribano vigilará una sola cosa esta noche: que nadie intente abrir con una llave que ya entregó.

**El Tuerto, al pedir una pista.**

> **El Tuerto:** Psst. ¿Atascado? Este estetoscopio oye en qué está pensando la cerradura. No te digo la combinación, te digo dónde escuchar. Me quedo diez de las cuarenta monedas de esta rueda.
>
> **El Tuerto** (si dudas): Sin miedo, que no cobro por adelantado: me llevo mi parte de lo que saques en esta rueda. Yo vendo pistas, no milagros.
>
> **El Tuerto** (al usar el estetoscopio): Escucha... ¿Lo oyes? Eso es un préstamo que dura más de la cuenta.

**Reme, después de un fallo.**

> **Reme:** Vale, respira. El Escribano no está enfadado: está siendo exacto. Mira la línea 5. ¿Quién tiene la llave en ese momento?
>
> **Reme:** Esto le cuesta a todo el mundo. A mí la primera: me pasé una semana peleándome con los préstamos.
>
> **Reme** (modo patito de goma): Explícamelo como si yo fuera Ferro. ¿Qué crees que imprime la línea 3?

**El Escribano, al rechazar y al aprobar.**

> **El Escribano:** Con su permiso: no compila. Artículo E0382. Usted entregó `botin` en la línea 5 y pretende leerlo en la línea 6. La llave ya no está en su poder.
>
> **El Escribano:** Sugerencia del fabricante: preste el valor con `&botin`, o encargue una taquilla gemela con `botin.clone()`.
>
> **El Escribano** (aviso): Nota al margen: la variable `herramienta` no se usa. No impide abrir, pero ensucia el trabajo.
>
> **El Escribano:** Conforme. Doy fe.

**El Palanca.**

> **El Palanca:** ¿Leer el plano? Yo hago palanca. `unwrap()` y para adelante.
>
> **El Palanca** (Correos, después de que llegue la inspectora por su `unwrap()`): ¿Y yo qué sabía que el telegrama venía vacío?
>
> **El Palanca** (en la Maqueta, a regañadientes): Vale... a lo mejor ensayar antes del golpe no es tan mala idea.

**La inspectora Montero.**

> **Montero:** Índice 7 en una lista de 3. Eso no lo para nadie al compilar. Eso lo paro yo.
>
> **Montero:** El Escribano te avisa antes. Yo llego después. Procura que no tengamos que vernos.
>
> **Montero** (en la Maqueta): Yo no me fío: compruebo. Escribe la prueba y hablamos.

**El giro (escena final, fragmento).**

> *(La cámara se abre. No hay lingotes. Hay una mesa de trabajo, una cerradura a medio hacer y un libro abierto.)*
>
> **El Jefe:** No hay botín. Nunca lo hubo.
>
> **El Jefe** *(se quita los guantes)*: Me llamo Aurelio Ferrán. Hice todas las cajas de esta ciudad. Y me estoy haciendo viejo.
>
> **El Jefe:** Necesitaba a alguien que no las forzara. Que las entendiera.
>
> **Montero** *(desde la puerta)*: Ferrán, me debes una explicación. Y un café.
>
> **El Jefe:** El golpe del siglo no es abrir esta caja. Es escribir la siguiente.

---

## 3. Tres direcciones visuales y la elegida

Las tres direcciones salen del propio mundo del atraco y de la artesanía de las cerraduras.
Ninguna es «negro con un acento de neón». Cada una se revisa contra los *defaults* prohibidos
del brief.

### 3.A «Esmalte y pan de oro»: la caja de caudales como interfaz

**Concepto.** La interfaz entera está hecha con los materiales de una caja de caudales de los
años treinta: chapa esmaltada, placas de latón grabadas, esferas de marfil con números negros,
filetes y rótulos pintados a pincel con pan de oro. Cada pantalla es la puerta de una caja.

**Referencias.**
- Cajas de caudales de principios del siglo XX esmaltadas en verde oscuro o granate, con filetes dorados, escudos pintados y la placa del fabricante atornillada.
- La rotulación a pincel y el **fileteado porteño** de Buenos Aires (Patrimonio Cultural Inmaterial de la UNESCO desde 2015 [verificado]): líneas de filete, volutas y letras con sombra. Se usa como **disciplina** (filete fino, sombra de letra, cinta con lema), no como recargamiento.
- Esferas de manómetros, relojes de estación y diales de radio de válvulas.
- Autómatas de relojería del siglo XVIII (el Escribano).
- Tranvías pintados en verde y marfil.

**Paleta (noche).** Esmalte verde botella `#16332C`, esmalte alto `#1F433A`, marfil de esfera
`#F1E8CF`, latón `#E2BC5E`, granate de esmalte `#7A1F2B`, pan de oro `#C9A23F` (decorativo).

**Tipografía.** Besley (Clarendon: la letra de las placas de fabricante), Archivo (grotesca
inspirada en las de finales del XIX), Recursive (código).

**Pantalla de ejemplo (reto).**

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ placa de latón atornillada ──────────╮                  monedas 340   alarmas ● ○ ○  │
│ │ El Puerto       Caja fuerte 2 de 4    │                                  Cuaderno  ⚙ │
│ ╰──────────────────────────────────────╯                                               │
│ ╭─ ventanilla de código (cristal) ─────────────╮ ╭─ lámina de Ferrán (mecanismo) ─────╮ │
│ │  1  fn main() {                              │ │  mostrador (pila)   consigna        │ │
│ │  2      let botin = String::from("oro");     │ │  ┌────────────┐     ┌───┬───┬───┐  │ │
│ │  3      let maleta = botin;                  │ │  │ botin   ░░ │     │ o │ r │ o │  │ │
│ │  4  ▶   println!("{botin}");                 │ │  │ maleta  ═llave═▶ └───┴───┴───┘  │ │
│ │  5  }                                        │ │  └────────────┘                     │ │
│ ╰──────────────────────────────────────────────╯ ╰─────────────────────────────────────╯ │
│                                                                                        │
│   ¿Compila este código?                                   ╭─────────╮                  │
│   ○ Sí, imprime «oro»                                     │  ╲ │ ╱  │   ruedas         │
│   ● No: botin ya entregó la llave                         │ ─( ● )─ │   ◉ ◉ ○ ○        │
│   ○ No: falta mut                                         │  ╱ │ ╲  │                  │
│                                                           ╰──dial───╯                  │
│                                   [ Probar combinación ]   [ Pedir pista al Tuerto ]   │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

**Fortalezas.** Sale literalmente del objeto del juego (la caja). Los materiales permiten día y
noche como **luz distinta sobre el mismo material**. El latón y el dial dan un héroe claro. El
filete aporta identidad hispana y artesanal. Los paneles planos de esmalte dejan el código muy
legible.

**Revisión contra los defaults.**

| Default | ¿Riesgo? | Corrección |
|---|---|---|
| (2) Fondo casi negro con un único acento | Alto en la primera idea (fondo `#101418` y oro) | El fondo es **esmalte verde** `#16332C`, no negro; hay **tres metales** con roles distintos (latón interactivo, pan de oro decorativo, granate de alarma), no un acento único. |
| «Lujo art déco dorado sobre negro» | Medio | Nada de abanicos déco ni geometrías Gatsby: filete curvo de rotulista y mecánica de cerradura. |
| (1) Crema + serif + terracota | Alto en modo día si el fondo fuera el marfil de la esfera | El día es **esmalte celadón** `#D8E4DC`. El marfil es solo texto de noche y esferas. El acento es latón, no terracota. |
| (4) Tarjetas iguales | Medio | Radios por material (puerta, placa, ficha, etiqueta) y relieve físico en lugar de sombra gris (§4.4, §4.5). |
| (5) Mayúsculas espaciadas | Herencia del juego de terminal («B A N C O») | Solo en **una** placa diegética por caja (la del fabricante). Toda la interfaz va en minúscula de frase. |

### 3.B «Cianotipo del cerrajero»: la ciudad como plano técnico

**Concepto.** Todo es un plano de patente de cerraduras impreso en cianotipo: líneas blancas
sobre azul de Prusia, cotas, números de figura, anotaciones a lápiz rojo. El código y la
memoria se dibujan como láminas técnicas.

**Referencias.** Dibujos de patentes de cerraduras de 1880 a 1930; el cianotipo como técnica de
copia de planos; los pictogramas Isotype de Otto y Marie Neurath y Gerd Arntz para las
explicaciones; el rotulado con plantilla de delineante.

**Paleta (noche).** Azul de Prusia `#173A63`, blanco tiza `#EAF0F4`, cian de ferroprusiato
`#4F86B8`, lápiz rojo de corrección `#D94F3D`, amarillo de papel vegetal `#F3E7A8`.

**Tipografía.** Big Shoulders Stencil (títulos con plantilla; OFL, de Patric King
[verificado]), IBM Plex Sans (texto), IBM Plex Mono (código).

**Pantalla de ejemplo (reto).**

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│  LÁMINA 5.2   EL PUERTO   ESCALA 1:1                           hoja 2 de 4   ⚙        │
│ ┌ FIG. 1 ─ código ───────────────────────┐   ┌ FIG. 2 ─ memoria ─────────────────────┐ │
│ │ 1 fn main() {                          │   │      (A)                (B)           │ │
│ │ 2   let botin = String::from("oro");   │   │   ┌──────┐   ──────▶  ┌──┬──┬──┐     │ │
│ │ 3   let maleta = botin;           ①    │   │   │botin │ ①          │o │r │o │     │ │
│ │ 4   println!("{botin}");          ②    │   │   │maleta│            └──┴──┴──┘     │ │
│ │ 5 }                                    │   │   └──────┘   ① cesión de la llave    │ │
│ └────────────────────────────────────────┘   └───────────────────────────────────────┘ │
│   ② ¿compila?   [ A ] sí    [ B ] no: uso tras mover    [ C ] no: falta mut            │
│ ─────────────────────────────────────────────── cotas en lápiz rojo ─────────────────  │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

**Fortalezas.** Ideal para las explicaciones (ya son diagramas). Coherente con «el Libro de
Ferrán». Barato de producir en 2D.

**Revisión contra los defaults.** Riesgo **alto**: azul marino de noche + blanco + un rojo de
acento se acerca mucho al default (2); el estilo «blueprint» es habitual en interfaces técnicas
genéricas. Pierde la emoción del atraco: las cajas parecen manuales de instrucciones. Las
etiquetas tipo «FIG. 1 ─ código» caen en el default (5).

### 3.C «Teatro de papel»: Herrumbre como diorama recortado

**Concepto.** La ciudad es un teatro de juguete de cartón: capas recortadas con grosor visible,
ventanas de papel de seda iluminadas por detrás, siluetas al estilo del cine de sombras. Cada
distrito es un decorado que se monta delante del jugador.

**Referencias.** Teatros de juguete de papel del XIX y XX; la animación de siluetas de Lotte
Reiniger (*Las aventuras del príncipe Achmed*, 1926); los recortables infantiles de mediados de
siglo; dioramas de cartón con luz trasera.

**Paleta (noche).** Azul tinta `#1E2A44`, papel de seda ámbar `#F2B04A`, cartulina granate
`#7B2D3A`, cartón `#B9AE98`, silueta `#22202A`.

**Tipografía.** Gloock (títulos de alto contraste), Nunito (texto redondeado), Courier Prime
(documentos dentro del mundo). Todas OFL [verificado que existen en Google Fonts].

**Pantalla de ejemplo (reto).**

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ ╔════════════════════════ proscenio de cartón ═══════════════════════════════════╗  │
│ ║   ▲▲ ▲▲▲  ▲▲ (siluetas de la ciudad, 3 capas)      ☾                            ║  │
│ ║   ┌──────────── cartel sostenido por Reme ─────────────┐    ┌── caja de cartón ─┐║  │
│ ║   │ let botin = String::from("oro");                    │    │   (  dial  )      │║  │
│ ║   │ let maleta = botin;                                 │    │                   │║  │
│ ║   │ println!("{botin}");                                │    └───────────────────┘║  │
│ ║   └─────────────────────────────────────────────────────┘                         ║  │
│ ╚═════════════════════════════════════════════════════════════════════════════════╝  │
│       ( Sí, imprime «oro» )   ( No: uso tras mover )   ( No: falta mut )              │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

**Fortalezas.** Muy tierno y táctil; el 3D de Blender luce mucho en papel; el día y la noche
salen solos (luz delante o detrás del papel).

**Revisión contra los defaults.** Riesgo de caer en el default (1) en cuanto el papel se vuelve
crema y los títulos serif. El código sobre «cartel de papel» pelea con la legibilidad (el código
necesita superficies planas y de alto contraste). Producción 3D muy cara (cada decorado es un
diorama). El tono se va hacia lo infantil y se pierde la comedia negra. Riesgo de parecer
derivado de juegos de papel conocidos.

### 3.D Comparativa y elección

Puntuación de 1 (mal) a 5 (muy bien):

| Criterio | A. Esmalte y pan de oro | B. Cianotipo | C. Teatro de papel |
|---|---|---|---|
| Identidad propia del tema (atraco, cerraduras) | **5** | 3 | 3 |
| Legibilidad del código para principiantes | **5** | 4 | 2 |
| Día y noche con sentido | **5** (luz sobre el mismo material) | 3 | 4 |
| Explicaciones visuales | 4 (láminas de Ferrán) | **5** | 3 |
| Coste de producción 2D/3D | 4 | **5** | 2 |
| Distancia de los defaults | **4** | 2 | 3 |
| Emoción del atraco y humor negro | **5** | 2 | 3 |
| **Total** | **32** | 24 | 20 |

**Elegida: A, «Esmalte y pan de oro».** Es la única en la que el material de la interfaz es el
objeto del juego: una caja de caudales. Eso da un héroe obvio (la puerta y su dial), una razón
física para el modo noche y el modo día, y un repertorio de componentes que nadie confundirá
con una plantilla: placas atornilladas, interruptores de baquelita, pilotos, ruedas de
combinación, insignias esmaltadas.

**Lo que se toma de B sin mezclar estilos.** Las explicaciones didácticas se dibujan como
**láminas del Libro de Ferrán**: el registro de dibujo técnico (líneas limpias, flechas de cota,
anotaciones) pero **con la paleta y las fuentes de A**. Dentro del mundo tiene sentido: son los
planos del cerrajero.

**Qué se cambió tras revisar la propia propuesta:**

1. **Fondo de noche.** La primera idea era casi negro con oro (`#101418` + `#D4A94F`): el default (2) de manual. Pasó a **esmalte verde botella** con tres metales con roles.
2. **Fondo de día.** La primera idea era el marfil de la esfera (`#EFE6CF`) con títulos serif: el default (1). Pasó a **esmalte celadón** `#D8E4DC`, el verde pálido de las máquinas de oficina.
3. **Colores de las láminas.** Primero eran latón (dueño), azul (préstamo compartido) y herrumbre (préstamo mutable). La simulación de daltonismo dio una diferencia ΔE de solo 6 entre latón y herrumbre en deuteranopía: indistinguibles. El dueño pasó a **neutro** (marfil de noche, tinta de día) y la forma codifica el estado (§4.1.5).
4. **Mayúsculas espaciadas.** Herencia del juego de terminal. Se limitan a la placa del fabricante de cada caja.
5. **Monoespaciada.** Solo para código, nunca para etiquetas pequeñas.
6. **Un radio para todo.** Sustituido por radios por material.
7. **Filete por todas partes.** El ornamento se limita a tres sitios: portada, estuche de insignias y apertura de la caja.
8. **Placas de día.** Revisando la muestra visual en pantalla, las placas de bronce oscuro hacían que el modo día pareciera marrón. Las placas pasan a latón claro en los dos modos (§4.1.2) y el bronce queda solo para lo interactivo.
9. **Selección.** El fondo gris de la opción elegida ensuciaba el modo día. Pasa a superficie elevada con borde de latón (§4.9).

**Muestra visual.** En `docs/plan/secciones/muestras/direccion-creativa-muestra.html` está la
pantalla de reto del Puerto en modo noche y en modo día con estos tokens (placa, HUD,
ventanilla de código con sintaxis, lámina de *ownership*, dial, ruedas, botones y ficha del
Escribano). Se abre en cualquier navegador; las fuentes se cargan de Google Fonts, así que sin
conexión se ven las de respaldo. La muestra es anterior al canon: su resaltado del código en
colores queda sustituido por el código sobrio de §4.1.6 (canon K87).

---

## 4. Sistema de tokens de «Esmalte y pan de oro»

### 4.1 Color

Método de cálculo: luminancia relativa y razón de contraste de las WCAG 2.x, calculadas con un
script de Python en esta máquina [verificado]. Se anotan las razones sobre las **tres
superficies** donde puede aparecer cada color. Umbral: 4,5:1 para texto normal, 3:1 para
gráficos y bordes de componentes.

#### 4.1.1 Modo noche: «Esmalte de noche»

La caja de caudales en la calle, bajo una farola de sodio.

| Token | Nombre | Hex | Uso |
|---|---|---|---|
| `esmalte` | Esmalte verde botella | `#16332C` | Fondo general |
| `esmalte-alto` | Esmalte en relieve | `#1F433A` | Paneles, placas, superficies elevadas |
| `pizarra` | Cristal ahumado | `#0F2621` | Ventanilla de código y láminas |
| `marfil` | Marfil de esfera | `#F1E8CF` | Texto principal |
| `laton` | Latón pulido | `#E2BC5E` | Acento interactivo, foco, progreso, botón principal |
| `granate` | Granate de esmalte | `#7A1F2B` | Superficie de alarma y sellos (con texto marfil: 8,35:1) |

Derivados: `marfil-tenue` `#BCC2AC` (texto secundario), `granate-claro` `#EC979E` (texto
granate sobre fondo oscuro), `borde` `#8C9C72` (bordes de campos y paneles), `linea-actual`
`#1F3E34` (línea de código en ejecución), `sombra` `#04100D` (siempre con transparencia),
`placa` `#E2BC5E` con texto `sobre-placa` `#16332C` (7,51:1) para las placas de latón.

#### 4.1.2 Modo día: «Esmalte de oficina»

La misma caja en el taller de Ferrán a mediodía: esmalte celadón de máquina de oficina.

| Token | Nombre | Hex | Uso |
|---|---|---|---|
| `esmalte` | Esmalte celadón | `#D8E4DC` | Fondo general |
| `esmalte-alto` | Esmalte claro | `#EEF4EF` | Paneles, placas |
| `pizarra` | Cristal de vitrina | `#F6F9F4` | Ventanilla de código y láminas |
| `tinta` | Tinta verde de imprenta | `#13281F` | Texto principal |
| `laton` | Bronce envejecido | `#7A5A10` | Acento interactivo, foco, progreso (con texto `#FFFBF0` encima: 6,16:1) |
| `granate` | Granate de esmalte | `#8B2A36` | Alarma, sellos |

Derivados: `tinta-tenue` `#3D584D`, `borde` `#5F7368`, `linea-actual` `#E8EFD9`,
`sombra` `#13281F` (con transparencia), `placa` `#E2BC5E` con texto `sobre-placa` `#13281F`
(8,58:1).

> **Latón de las placas frente a latón interactivo.** De día, el acento interactivo (enlaces,
> foco, botón principal) es el bronce `#7A5A10`, porque necesita contraste sobre fondos claros.
> Pero las **placas** son objetos de latón y el latón es el mismo con cualquier luz: siguen
> siendo `#E2BC5E` con texto oscuro. En la muestra visual, una primera versión con la placa de
> bronce se veía marrón y apagada; se corrigió así tras revisarla en pantalla. La placa no es un
> control, así que no necesita 3:1 contra el fondo (da 1,39); su borde lo marca el relieve.

#### 4.1.3 Colores semánticos

Nunca dependen solo del color: siempre van con **icono de forma distinta** y **palabra**.
Éxito: círculo con ✓. Error: octógono con ✕. Aviso: triángulo con !. Información: cuadrado
redondeado con i.

| Rol | Noche | Fondo suave noche | Día | Fondo suave día | Dentro del mundo |
|---|---|---|---|---|---|
| Éxito | `#86E0A8` | `#1D4C3B` | `#1B6E41` | `#D2EDDB` | Piloto verde, sello «Conforme» |
| Error | `#FF9A8F` | `#4B2329` | `#A8231B` | `#F7DAD6` | Piloto rojo, ficha de rechazo |
| Aviso | `#F6A957` | `#4A3519` | `#8A4B00` | `#F6E4C6` | Nota al margen a lápiz |
| Información | `#8CC8FF` | `#1C3A52` | `#1D5A94` | `#D7E6F4` | Telegrama |

#### 4.1.4 Contrastes verificados

**Noche** (columnas: sobre `esmalte` `#16332C` / `esmalte-alto` `#1F433A` / `pizarra` `#0F2621`):

| Token | Hex | esmalte | esmalte-alto | pizarra | Resultado |
|---|---|---|---|---|---|
| marfil | `#F1E8CF` | 11,13 | 8,94 | 13,02 | AA y AAA |
| marfil-tenue | `#BCC2AC` | 7,42 | 5,96 | 8,68 | AA |
| laton | `#E2BC5E` | 7,51 | 6,03 | 8,78 | AA |
| granate-claro | `#EC979E` | 6,14 | 4,94 | 7,19 | AA |
| éxito | `#86E0A8` | 8,58 | 6,89 | 10,03 | AA |
| error | `#FF9A8F` | 6,65 | 5,34 | 7,78 | AA |
| aviso | `#F6A957` | 6,95 | 5,58 | 8,13 | AA |
| información | `#8CC8FF` | 7,66 | 6,15 | 8,96 | AA |
| borde (no texto, ≥3) | `#8C9C72` | 4,61 | 3,70 | 5,39 | Cumple 3:1 |

Texto sobre fondos suaves (noche): marfil sobre fondo de éxito 8,00; éxito sobre su fondo 6,16;
marfil sobre fondo de error 10,93; error sobre su fondo 6,54; marfil sobre fondo de aviso 9,47;
aviso sobre su fondo 5,91; marfil sobre fondo de información 9,67; información sobre su fondo
6,65. Botón principal (texto `esmalte` sobre `laton`): 7,51. Texto tenue sobre `linea-actual`:
6,37. Anillo de foco latón: 6,03 a 8,78 según superficie.

**Día** (columnas: sobre `esmalte` `#D8E4DC` / `esmalte-alto` `#EEF4EF` / `pizarra` `#F6F9F4`):

| Token | Hex | esmalte | esmalte-alto | pizarra | Resultado |
|---|---|---|---|---|---|
| tinta | `#13281F` | 11,88 | 13,93 | 14,64 | AA y AAA |
| tinta-tenue | `#3D584D` | 5,94 | 6,97 | 7,32 | AA |
| laton | `#7A5A10` | 4,87 | 5,71 | 6,00 | AA |
| granate | `#8B2A36` | 6,47 | 7,58 | 7,97 | AA |
| éxito | `#1B6E41` | 4,79 | 5,61 | 5,90 | AA |
| error | `#A8231B` | 5,49 | 6,44 | 6,77 | AA |
| aviso | `#8A4B00` | 5,20 | 6,10 | 6,41 | AA |
| información | `#1D5A94` | 5,46 | 6,40 | 6,72 | AA |
| borde (no texto, ≥3) | `#5F7368` | 3,88 | 4,55 | 4,78 | Cumple 3:1 |

Texto sobre fondos suaves (día): tinta sobre cada fondo suave entre 11,81 y 12,49; cada color
semántico sobre su fondo suave entre 5,03 y 5,61. Botón principal: 6,16.

> Regla: el texto en `laton` de día (4,87 sobre `esmalte`) cumple AA pero va justo. Úsese para
> enlaces y etiquetas de 16 px o más, o en negrita. Nunca para texto de 14 px sobre `esmalte`.

#### 4.1.5 Colores de las láminas: estados de la memoria

Codifican quién tiene un valor y cómo. Se comprobaron con simulación de daltonismo (matrices
de Machado y colaboradores, 2009, severidad completa) midiendo la diferencia ΔE entre pares
[verificado con script]. El dueño es **neutro**, y **cada estado tiene además forma y textura
propias**, de modo que la lámina se entiende también en escala de grises.

| Estado | Noche | Día | Forma (obligatoria) | Icono |
|---|---|---|---|---|
| Dueño (tiene la llave) | `#F1E8CF` | `#13281F` | Contorno **sólido** grueso, relleno | Llave patentada |
| Préstamo compartido `&` (pase de visita) | `#8CC8FF` | `#1D5A94` | Contorno **discontinuo** | Ojo |
| Préstamo mutable `&mut` (pase de obra) | `#F4975A` | `#A4470F` | Contorno **doble** | Llave inglesa |
| Movido (llave entregada) | `#7E918A` | `#6F8078` | **Rayado** diagonal y sello «Movido» | Gancho vacío |
| Liberado (*drop*) | contorno punteado `#7E918A` | contorno punteado `#6F8078` | Solo contorno, sin relleno | Taquilla abierta y vacía |

Distancia mínima ΔE entre dueño, compartido y mutable: 30 o más en visión normal,
deuteranopía, protanopía y tritanopía. Contraste sobre las superficies: todos los estados ≥ 3:1
(movido de día sobre `esmalte`: 3,19, el más justo; por eso las láminas se dibujan sobre
`pizarra`, donde da 3,93).

¿Por qué herrumbre para `&mut`? Porque lo que se modifica, en Herrumbre, se oxida. Es un guiño
que ayuda a recordar, y el par azul/naranja es el más robusto para el daltonismo.

#### 4.1.6 Sintaxis del código

Sobre `pizarra`. **El código no usa los colores que significan algo en otra parte** (canon K87 y
d.13): el azul y el naranja quedan para `&` y `&mut` (§4.1.5), el rojo y el rosado para el error y
el latón para lo que se pulsa. Una primera versión de esta tabla pintaba los tipos en el azul del
pase de visita: en `fn guardar(maletin: String)`, justo cuando el valor se **mueve**, `String`
salía del color de «prestado». Por eso todo va en `texto` y las categorías se distinguen por peso,
cursiva y fuente; el único color propio es el gris de lápiz de los comentarios. Razones tomadas del
plan maestro (5.3.6) [cálculo].

| Elemento | Noche | Razón | Día | Razón | Estilo |
|---|---|---|---|---|---|
| Texto | `texto` `#F1E8CF` | 13,02 | `texto` `#13281F` | 14,64 | Recursive Mono lineal, peso 400 |
| Palabra clave (`let`, `fn`, `mut`, `match`) | `texto` | 13,02 | `texto` | 14,64 | Peso 600 |
| Tipo (`String`, `u32`, `Option`) | `texto` | 13,02 | `texto` | 14,64 | Peso 500 |
| Cadena (`"oro"`) | `texto` | 13,02 | `texto` | 14,64 | Cursiva |
| Número (`250`) | `texto` | 13,02 | `texto` | 14,64 | Cifras tabulares |
| Macro (`println!`) | `texto` | 13,02 | `texto` | 14,64 | Peso 500; el `!` siempre visible |
| *Lifetime* (`'a`) | `texto` | 13,02 | `texto` | 14,64 | Cursiva |
| Comentario | Gris de lápiz `#C4C8C8` | 9,43 | Gris de lápiz `#4A4A40` | 8,43 | **Recursive Mono informal** (parece lápiz) |
| Línea en ejecución | fondo `#1F3E34` | marfil 9,56 | fondo `#E8EFD9` | tinta 13,16 | Flecha de latón en el margen |
| Error | subrayado ondulado `#FF9A8F` | | `#A8231B` | | Además, marca ✕ en el margen |

#### 4.1.7 Colores solo decorativos (ilustración)

Nunca para texto ni para información.

| Nombre | Hex | Dónde |
|---|---|---|
| Pan de oro | `#C9A23F` | Filetes, logo, insignias de pan de oro (4,54 a 6,61 sobre las superficies de noche, pero no se usa como texto) |
| Herrumbre | `#B4532A` | Manchas de óxido, el rastro del Palanca, llaves oxidadas (2,19 a 3,19: solo ilustración) |
| Cardenillo | `#5E9C8A` | Pátina de cobre en farolas y tejados |
| Luz de sodio | `#F6C66B` | Luz de farolas y la luz que sale de la caja al abrirse |

#### 4.1.8 Variantes de accesibilidad

**Contraste alto** (ajuste). Sin texturas, bordes de 2 px, sin superficies intermedias.
- Noche: fondo `#0C221C`, texto `#FFFFFF` (16,65:1), acento `#FFD866` (12,10:1).
- Día: fondo `#FFFFFF`, texto `#06140F` (18,84:1), acento `#5A3E00` (9,89:1).

**Colores para daltonismo** (ajuste con tres valores: No, Rojo y verde, Azul y amarillo; canon
K64). Los iconos y formas ya hacen el trabajo, pero «Rojo y verde» cambia además los semánticos.
Ninguno puede coincidir con un color de memoria `--mem-*` (canon K88): una primera versión usaba
para el éxito el azul del pase de visita y para el error el naranja del pase de obra. Ahora el
éxito va en marfil o tinta con el círculo ✓, y el error naranja se usa **solo fuera de las
láminas**; dentro de ellas, el octógono del error va en el color del texto. «Azul y amarillo»
(tritanopía) solo se ofrecerá cuando su paleta esté diseñada y verificada. Razones sobre
`esmalte` / `esmalte-alto` / `pizarra`:

| Rol | Noche | Día |
|---|---|---|
| Éxito | Marfil `#F1E8CF` con el círculo ✓ (11,13 / 8,94 / 13,02) | Tinta `#13281F` con el círculo ✓ (11,88 / 13,93 / 14,64) |
| Error (solo fuera de las láminas) | `#F4975A` (6,10 / 4,90 / 7,14) | `#A4470F` (4,60 / 5,40 / 5,67) |
| Aviso | `#F2D35B` (9,23 / 7,41 / 10,80) | `#6E5A00` (5,14 / 6,02 / 6,33) |
| Información | marfil `#F1E8CF` | tinta `#13281F` |

### 4.2 Tipografía

Todas con licencia **SIL Open Font License** y disponibles en Google Fonts. Ejes y diseñadores
comprobados en los archivos `METADATA.pb` del repositorio `google/fonts` [verificado].

| Familia | Diseño | Ejes variables | Rol | Por qué esta |
|---|---|---|---|---|
| **Besley** | Owen Earl | `wght` 400 a 900, con cursiva | Títulos, placas, nombres de distrito, el logo secundario | Es una Clarendon: la letra de las placas de fabricante y de los rótulos de las cajas de caudales. Tiene peso para grabarse en latón. |
| **Archivo** | Omnibus-Type (fundición de Buenos Aires) | `wdth` 62 a 125, `wght` 100 a 900, con cursiva | Toda la interfaz y la lectura: el plan del Jefe, explicaciones, botones, HUD | Grotesca inspirada en las de finales del XIX, de la misma época que el mundo. El eje de anchura permite estrecharla para el HUD sin cambiar de familia. Excelente con tildes, `ñ`, `¿` y `¡`. |
| **Recursive** | Arrow Type, Stephen Nixon | `MONO` 0 a 1, `CASL` 0 a 1, `wght` 300 a 1000, `slnt` −15 a 0, `CRSV` 0 a 1 | Código (`MONO 1`, `CASL 0`), comentarios del código (`MONO 1`, `CASL 1`), notas a lápiz de Reme en las láminas (`MONO 0`, `CASL 1`) | Una sola familia para el código y para la «letra a mano» sin perder el monoespaciado. Los comentarios parecen escritos a lápiz por Ferrán. |
| **Atkinson Hyperlegible Next** (opcional) | Braille Institute y colaboradores | `wght` 200 a 800, con cursiva | Sustituye a Archivo si el jugador la elige en el ajuste «Fuente» (Lectura; canon d.14) | Diseñada para baja visión: distingue al máximo letras parecidas. |

**Reglas tipográficas.**

- **Ligaduras de código desactivadas** (`font-feature-settings: "dlig" 0, "liga" 0` en el código). Un principiante tiene que ver `=>` y `!=` tal como los teclea.
- **Cero distinguible: con barra.** `zero` da el cero con barra (`zero.slash`) y `ss10`, con punto (`zero.dotted`) [verificado en S11]. El guion que recorta la fuente deja `zero.slash` como glifo del `0`, porque desde el CSS lo quitaría el `tabular-nums` de los números.
- **Cifras tabulares** en el HUD y en las cuentas del botín (`font-variant-numeric: tabular-nums`).
- **Sin mayúsculas espaciadas** en la interfaz. La única excepción es la placa del fabricante de cada caja (diegética, una por pantalla).
- **Cursiva** solo para términos en inglés la primera vez que aparecen (*ownership*, *borrowing*) y para acotaciones de escena. Hoy la inclina el navegador: las cursivas de Archivo y Besley (unos 35 y 40 KB) no caben en la primera pantalla [medido en S11] y no se cargan [usuario rev. 1.7].
- **Comillas angulares** «» para citas y diálogos del mundo, como ya hace el juego actual.
- **Licencias.** Se incluye el `OFL.txt` de cada familia junto a los archivos. Antes de distribuir versiones recortadas (*subset*) se revisa si el `OFL.txt` declara nombres de fuente reservados.

#### 4.2.1 Escala tipográfica

Basada en la escala clásica de *The Elements of Typographic Style* (6, 7, 8, 9, 10, 11, 12, 14,
16, 18, 21, 24, 36, 48, 60, 72). Tamaños en px a 100 % de zoom; el ajuste «Tamaño del texto»
los multiplica en siete pasos: 90, 100, 110, 125, 150, 175 y 200 % (`--escala-texto` de 0,9 a
2,0; canon K53). El 200 % es el que piden las WCAG (criterio 1.4.4).

| Token | Tamaño / interlínea | Familia y ajustes | Uso |
|---|---|---|---|
| `t-placa` | 72 / 76 | Besley 800 | Portada, nombre del distrito en la apertura. Rara vez. |
| `t-titulo-1` | 48 / 52 | Besley 700 | Nombre del distrito en el plan del Jefe |
| `t-titulo-2` | 36 / 42 | Besley 700 | Título de pantalla (Insignias, Ajustes) |
| `t-titulo-3` | 24 / 30 | Besley 600 | Nombre de la caja, título de la ficha del Escribano |
| `t-subtitulo` | 21 / 28 | Archivo 600, `wdth` 100 | Preguntas del reto, subtítulos |
| `t-cuerpo` | 18 / 28 | Archivo 400, `wdth` 100 | **Texto base**: el plan del Jefe, explicaciones, opciones |
| `t-cuerpo-s` | 16 / 24 | Archivo 400 | Texto secundario, ayudas |
| `t-hud` | 16 / 20 | Archivo 600, `wdth` 75, cifras tabulares | Monedas, contadores |
| `t-nota` | 14 / 20 | Archivo 500 | Pies de lámina, metadatos. **Mínimo absoluto: nunca menos de 14 px.** |
| `t-codigo` | 18 / 28 | Recursive `MONO 1`, `CASL 0`, `wght` 420 | Código en los retos |
| `t-codigo-s` | 16 / 24 | Igual | Código dentro de las láminas y de las fichas |
| `t-lapiz` | 16 / 22 | Recursive `MONO 0`, `CASL 1`, `wght` 500 | Anotaciones a mano en las láminas. No está en la fuente recortada que se sirve: va en otro archivo de unos 22 KB [medido en S11], con la primera lámina que las use [usuario rev. 1.7] |

**Medida.** El plan del Jefe y las explicaciones: máximo **64 caracteres** por línea (80 con el
ajuste «Ancho de los párrafos: Amplio»). Interfaz general: máximo 72. Código: 60 caracteres a
18 px (canon d.13). Alineación siempre a la izquierda (nunca justificado: los ríos de espacios
dificultan la lectura en pantalla, y el código se lee alineado a la izquierda).

### 4.3 Espaciado y maquetación

**Escala de espacio** (base 4 px): `esp-1` 4, `esp-2` 8, `esp-3` 12, `esp-4` 16, `esp-5` 24,
`esp-6` 32, `esp-7` 48, `esp-8` 64, `esp-9` 96.

**Zonas táctiles.** Mínimo 44 × 44 px para todo lo que se pulsa.

**Concepto de maquetación: «la puerta».** Cada pantalla es la cara de una caja de caudales y se
lee como su anatomía: arriba, **la placa** (dónde estás); en el centro, **la ventanilla** (el
código) y **la lámina** (el mecanismo visible); abajo, **el dial y las ruedas** (tu respuesta y
tu progreso). Todo alineado a la izquierda salvo el dial, que es el único elemento centrado en
su columna: es el héroe.

**Rejilla.** Escritorio (1280 px o más): 12 columnas, medianil 24, margen 48. En el reto:
código 7 columnas, lámina 5. Tableta (768 a 1279): 8 columnas, la lámina debajo del código.
Móvil (menos de 768): una columna; la lámina pasa a una pestaña «Ver el mecanismo».

#### 4.3.1 Portada

El héroe: la puerta de la cámara del Banco Central (render 3D) con el logo fileteado. Sus
**15 pestillos** muestran tu progreso global. El dial **responde a tu selección**: gira hasta
apuntar a la opción del menú que tiene el foco. Los textos del menú son los verbos canónicos
(canon b.9; la portada definitiva, con el menú agrupado en «Esta noche» y «Tu banda», está en el
plan maestro, 4.4.1).

```
┌────────────────────────────────────────────────────────────────────────────────────┐
│                                                                                    │
│   ╭──────────────────────────╮        ╭──────────────────────────────────────╮     │
│   │ Seguir el golpe          │◀─ foco │  ▓ ▓ ▓ ▓ ▓   pestillos   ▓ ▓ ▓ ▓ ▓    │     │
│   │ El Puerto, caja 2 de 4   │        │ ▓                                    ▓ │     │
│   ╰──────────────────────────╯        │ ▓     REVIENTACAJAS (fileteado)      ▓ │     │
│     Cambiar de partida                │ ▓      el golpe del siglo            ▓ │     │
│     Plano de Herrumbre                │ ▓            ╭───────╮               ▓ │     │
│     Insignias                         │ ▓            │ dial ─┼── apunta a la ▓ │     │
│     Ajustes                           │ ▓            ╰───────╯   opción      ▓ │     │
│     Créditos                          │ ▓                                    ▓ │     │
│     Salir del juego (escritorio)      │  ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓   │     │
│                                       ╰──────────────────────────────────────╯     │
│   5 de 15 pestillos retirados                                        ☾ / ☀  modo   │
└────────────────────────────────────────────────────────────────────────────────────┘
```

#### 4.3.2 Plano de la Línea 1

```
┌────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Plano de Herrumbre ╮        [ Plano ]  [ Ciudad ]                Cuaderno   ⚙   │
│ ╰────────────────────╯                                                             │
│                                                                                    │
│   ◉ 0 Estación del Norte     4 de 4 cajas        ◉ 5 El Puerto         2 de 4 cajas │
│   │                                              │  ◀ estás aquí                    │
│   ◉ 1 Barrio de los Casilleros  4 de 4           ○ 6 El Archivo Municipal           │
│   │                                              │  Se abre al terminar El Puerto   │
│   ◉ 2 Mercado de Pesos y Medidas  4 de 4         ○ 7 La Jefatura                    │
│   │                                              │                                  │
│   ◉ 3 Calle de los Oficios   4 de 4              ○ 8 Casino Oriente                 │
│   │                                              ┆   …                              │
│   ◉ 4 Cocheras del Tranvía   4 de 4              ○ ★ Banco Central                  │
│                                                                                    │
│ ╭ El Puerto ───────────────────────────────────────────────────────────────────╮   │
│ │ Ownership: quién tiene la llave de cada valor.   Libro, capítulo 4.1          │   │
│ │ ruedas ◉ ◉ ○ ○        llaves: 4 talladas, 1 con óxido     [ Seguir en El Puerto ] │
│ ╰──────────────────────────────────────────────────────────────────────────────╯   │
└────────────────────────────────────────────────────────────────────────────────────┘
```

Cada parada es un disco de esmalte con un anillo dividido en segmentos (uno por caja). Parada
actual: anillo de latón. Parada bloqueada: solo contorno y el texto «Se abre al terminar…». La
talla y el óxido de las llaves se dicen por separado (canon K66). Una parada que aún no está en la
versión publicada no está bloqueada, sino **sin servicio todavía**: contorno discontinuo y una
tablilla colgada con una raya; su ficha se puede leer, pero no tiene botón de empezar, y solo la
primera lleva el texto «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima
versión.» (canon K109).

#### 4.3.3 El plan del Jefe

La mini-lección de cada distrito se llama **el plan del Jefe**; «briefing» queda fuera de la
interfaz (canon K14). Al final del plan, «Empezar la primera caja» o «Saltar el plan».

```
┌────────────────────────────────────────────────────────────────────────────────────┐
│  [fondo: render del distrito, día o noche, desenfocado al 30 %]                     │
│                                                                                    │
│  ╭───────────────╮   El Puerto                                   (t-titulo-1)      │
│  │  retrato del  │   El plan del Jefe                                              │
│  │  Jefe (2D)    │                                                                 │
│  ╰───────────────╯   «En el puerto, cada taquilla tiene una sola llave.            │
│                       Una. Ni copias ni duplicados de feria.»       (64 car. máx.) │
│                                                                                    │
│                      ╭─ lámina ────────────────────────────────────────────╮       │
│                      │ let botin = String::from("lingotes");               │       │
│                      │ let maleta = botin;     [la llave pasa de mano]      │       │
│                      ╰─────────────────────────────────────────────────────╯       │
│                                                                                    │
│                      La regla: una llave, un dueño.                                │
│                      Leer más en el Libro: 4.1 ¿Qué es el ownership?               │
│                                                                                    │
│   [ Anterior ]   2 de 5                          [ Siguiente ]  [ Saltar el plan ] │
└────────────────────────────────────────────────────────────────────────────────────┘
```

#### 4.3.4 Ficha del Escribano (fallo)

Aparece sobre el reto, desde el ventanuco del Escribano. Nunca tapa el código: se coloca en la
columna de la lámina, o debajo en móvil. Tras un fallo, la rueda vuelve más tarde con otra
variante, así que el botón es «Siguiente rueda»; «Volver a intentarlo» solo aparece si era la
última rueda de la caja (canon b.9 y K55). En las 10 primeras fichas del juego, el mensaje original
de `rustc` sale desplegado y anotado (§6.5).

```
╭─ Ficha del Escribano ─────────────────────────────────────── Artículo E0382 ─╮
│  ✕  No compila: usas botin después de haber entregado su llave.             │
│                                                                              │
│   4 │ let botin = String::from("lingotes");                                  │
│   5 │ guardar(botin);         ← aquí la llave pasa a guardar                 │
│   6 │ println!("{botin}");    ← y aquí intentas usarla                       │
│                                                                              │
│  ╭ lámina ───────────────────────────────────────────╮                       │
│  │ casillero botin: gancho vacío, sello «Movido»      │                       │
│  │ casillero _maletin (en guardar): tiene la llave    │                       │
│  ╰────────────────────────────────────────────────────╯                       │
│                                                                              │
│  Cómo arreglarlo                                                             │
│  1. Presta en vez de entregar: guardar(&botin), y cambia el parámetro        │
│     a &str o &String.                                                        │
│  2. O encarga una taquilla gemela: guardar(botin.clone()). Cuesta más.       │
│                                                                              │
│  ▸ Ver el mensaje original de rustc                                          │
│  ▸ Leer en el Libro: 4.1 ¿Qué es el ownership?                               │
│                     [ Siguiente rueda ]  [ Ver la lámina paso a paso ]       │
╰──────────────────────────────────────────────────────────────────────────────╯
```

#### 4.3.5 Estuche de insignias

```
┌────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Insignias ╮    12 de 116 conseguidas                      [ Todas ] [ Por distrito ] │
│ ╰───────────╯                                                                      │
│  ╭─ estuche de terciopelo verde ──────────────────────────────────────────────╮   │
│  │   (●)        (●)        (●)        ( )        ( )        (▼)               │   │
│  │ Primer      Manos      Letra      hueco con  hueco con  Una llave,       │   │
│  │ clac        limpias    pequeña    silueta    silueta    un dueño         │   │
│  │ hierro      plata      latón                            latón            │   │
│  ╰────────────────────────────────────────────────────────────────────────────╯   │
│  ╭ Manos limpias ─────────────────────────────────────────────────────────────╮   │
│  │ Abre una caja sin pedir ninguna pista.   Conseguida en El Puerto.          │   │
│  ╰────────────────────────────────────────────────────────────────────────────╯   │
└────────────────────────────────────────────────────────────────────────────────────┘
```

(●) es la forma de círculo y (▼) la de escudo de las insignias de distrito; el rombo queda para
las secretas (canon d.11 y K106). El recuento es el del catálogo de sistemas §6: 116 en
escritorio con el contrarreloj apagado (109 en la web; canon d.11). Cada metal lleva además su
marca en el aro (§4.9; canon K104), y el nombre «Letra pequeña» es la forma neutra de «Lector de
letra pequeña» (canon K102).

#### 4.3.6 Ajustes

```
┌────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Ajustes ╮                                               [ Volver a la portada ]  │
│ ╰─────────╯                                                                        │
│  Aspecto        Modo de color               [ Como el sistema ▾ ]                  │
│                 Contraste alto              [ Como el sistema ▾ ]                  │
│                 Colores para daltonismo     [ No ▾ ]                               │
│  Lectura        Tamaño del texto            ├───●────────────┤  110 %              │
│                 Fuente                      [ Archivo ▾ ]                          │
│                 Mostrar términos en inglés  [interruptor: encendido]               │
│  Movimiento     Animaciones                 [ Como el sistema ▾ ]                  │
│  Sonido         General                     ├────────────●───┤  80                 │
│                 Música                      ├─────────●──────┤  60                 │
│                 Ambiente                    ├───────●────────┤  50                 │
│                 Efectos                     ├────────────●───┤  80                 │
│                 Interfaz                    ├─────────●──────┤  60                 │
│                 Subtítulos de sonido        [interruptor: encendido]               │
│                 Modo calma                  [interruptor: apagado]                 │
│  Juego          Mensaje original de rustc   [ Plegado ▾ ]                          │
│  Accesibilidad  Foco más visible            [interruptor: apagado]                 │
│  Tus datos      [ Exportar progreso ] [ Importar progreso ] [ Borrar mi progreso ] │
└────────────────────────────────────────────────────────────────────────────────────┘
```

La vista previa del modo de color es **en vivo**: al pasar de Noche a Día, la placa de
«Aspecto» cambia de luz al momento, así se ve qué se está eligiendo.

El boceto es un extracto. La pantalla tiene diez secciones: Aspecto, Lectura, Movimiento, Sonido,
Juego, Tu perfil, Accesibilidad, Tus datos, Taller (solo escritorio) e Información (canon K65 y
d.14). Valores que fija el canon: **Modo de color** con cuatro valores, Como el sistema (por
defecto), Según la hora, Noche y Día (K54); tamaño del texto de 90 a 200 % en siete pasos (K53);
volúmenes General 80, Música 60, Ambiente 50, Efectos 80 e Interfaz 60 (K63); subtítulos de sonido
encendidos (K62); colores para daltonismo con tres valores (K64); y el mensaje original de `rustc`
con tres valores, Plegado, Desplegado o Al lado de la traducción (K61). No hay botón de guardar:
cada cambio se aplica al momento.

### 4.4 Radios por material

No hay un radio único: cada material tiene el suyo y eso comunica jerarquía.

| Token | Valor | Material | Dónde |
|---|---|---|---|
| `radio-puerta` | 20 px | Chapa de la puerta de la caja | Panel principal de cada pantalla |
| `radio-ventanilla` | 12 px | Marco del cristal | Ventanilla de código, lámina |
| `radio-boton` | 8 px | Tecla de latón | Botones |
| `radio-campo` | 6 px | Hueco grabado | Campos de texto, huecos del código |
| `radio-ficha` | 4 px | Ficha de papel o baldosa | Fichas de pistas, etiquetas de tipo |
| `placa` | 0 con **esquinas achaflanadas** de 6 px (`clip-path`) y dos tornillos | Placa de latón | Cabeceras, nombre de la caja |
| `etiqueta` | Forma de etiqueta de equipaje: un extremo cortado y un ojal | Cartón con cordel | Glosario y ayudas emergentes |
| `circulo` | 50 % | Diales, pilotos, insignias | |

### 4.5 Relieve y sombras

Nada de sombra gris difusa genérica. La elevación se expresa como **relieve físico**: lo que
sobresale tiene un canto de luz arriba y el grosor de la chapa abajo; lo grabado, al revés. Las
sombras se tiñen del color del esmalte.

```css
/* Noche */
--sombra-color: 4 16 13;               /* #04100D */
--relieve-1:  inset 0 1px 0 rgb(255 255 240 / .10),      /* canto de luz */
              0 2px 0 rgb(var(--sombra-color) / .55),   /* grosor de la chapa */
              0 8px 16px -8px rgb(var(--sombra-color) / .60);
--grabado:    inset 0 2px 3px rgb(var(--sombra-color) / .55),
              inset 0 -1px 0 rgb(255 255 240 / .06);
--puerta:     inset 0 1px 0 rgb(255 255 240 / .08),
              0 24px 48px -24px rgb(var(--sombra-color) / .70);

/* Día */
--sombra-color: 19 40 31;              /* #13281F */
--relieve-1:  inset 0 1px 0 rgb(255 255 255 / .70),
              0 2px 0 rgb(var(--sombra-color) / .18),
              0 8px 16px -8px rgb(var(--sombra-color) / .22);
--grabado:    inset 0 2px 3px rgb(var(--sombra-color) / .16),
              inset 0 -1px 0 rgb(255 255 255 / .60);
--puerta:     inset 0 1px 0 rgb(255 255 255 / .60),
              0 24px 48px -24px rgb(var(--sombra-color) / .28);
```

| Nivel | Qué es | Ejemplos |
|---|---|---|
| Grabado (−1) | Hueco en la chapa | Campos de texto, huecos de «rellena el código», raíl de los deslizadores |
| Plano (0) | Esmalte | Fondo |
| Relieve 1 | Pieza atornillada | Botones, placas, interruptores |
| Puerta (2) | La cara de la caja | Panel principal |
| Ficha (3) | Papel encima de todo | Ficha del Escribano, etiquetas de ayuda |

**Foco de teclado.** Anillo de latón de 3 px con separación de 2 px del color del fondo
(`outline: 3px solid var(--laton); outline-offset: 2px`). Siempre visible con `:focus-visible`,
nunca animado, nunca eliminado.

### 4.6 Iconografía

Estilo **«grabado en latón»**: iconos de línea dibujados en una rejilla de 24 px, trazo de
1,75 px, terminaciones rectas, uniones redondeadas. Los rellenos se sugieren con un rayado
interior de dos líneas, como un grabado. Dos tamaños: 20 y 24 px. Se dibujan en SVG con
`currentColor`. Los botones principales siempre llevan texto; un icono solo puede ir sin texto
si tiene nombre accesible y ayuda emergente.

Juego inicial (unos 45): llave patentada, ojo (pase de visita), llave inglesa (pase de obra),
gancho vacío (movido), taquilla, taquilla abierta, maletín, sobre, telegrama, sello, lupa,
estetoscopio, silenciador, rayos X, chuleta (papel doblado), taquilla gemela (dos taquillas y un
relojito, para `clone()`; canon K84), campana, piloto, dial, rueda de
combinación, pestillo, manivela, engranaje (ajustes), luna, sol, luna y sol (como el sistema),
altavoz, nota musical, subtítulos, «Aa» (texto), ondas (movimiento), contraste, cuaderno,
llavero, insignia, plano, tranvía, casa (portada), atrás, cerrar, ayuda, información, aviso,
éxito, error, candado cerrado, candado abierto, paso adelante, reiniciar, Ferro.

### 4.7 Estilo de ilustración

**Personajes (2D).** «Retrato de rotulista»: formas planas de color de la paleta, una sola línea
de contorno en tinta verde oscura (2,5 px a 1x), luz en dos tonos (lado de farola en ámbar, lado
de sombra en verde esmalte), grano fino de papel. Proporciones estilizadas (unas 6,5 cabezas),
siluetas reconocibles en negro puro (prueba: si dos personajes se confunden en silueta, se
rediseñan). Seis expresiones por personaje: neutral, contento, preocupado, sorprendido,
pensativo, serio. Sin degradados salvo el brillo del latón.

**Escenarios y objetos (3D).** «Vitrina esmaltada»: ver §7.2. Los objetos 3D llevan una línea de
contorno fina en tinta (modificador *Line Art* de Grease Pencil) para convivir con los
personajes 2D.

**Láminas (2D generadas).** Dibujo técnico limpio: líneas de 1,5 px, flechas de cota, letras de
Archivo y anotaciones en Recursive informal. Ningún adorno. Fondo `pizarra`.

**Ornamento (fileteado).** Solo en tres sitios: logo y portada, estuche de insignias y marco de
la apertura. Filete de doble línea (una gruesa de pan de oro y una fina de sombra), volutas
simétricas en las esquinas y una cinta con lema. El lema de la portada: «Las cajas no se
fuerzan: se entienden».

**Logo.** Letras dibujadas a mano en Inkscape: «Revientacajas» con sombra de rotulista y relleno
de pan de oro; «el golpe del siglo» en Besley cursiva. Variantes: horizontal, apilada, una tinta
y reducida. Icono de la aplicación: un dial con una bocallave en el centro.

### 4.8 Texturas

| Textura | Dónde | Intensidad máxima | Técnica |
|---|---|---|---|
| Esmalte (micrograno) | Fondos y paneles | 3 % de luminancia | Tesela PNG de 256 px o `feTurbulence` en SVG |
| Latón cepillado | Solo en piezas de latón (botones, placas, dial) | 6 % | Bandas anisótropas en SVG |
| Papel | Fichas del Escribano, telegramas, etiquetas | 4 % | Tesela PNG |
| Pan de oro craquelado | Solo filetes y logo | Decorativo | Dentro del SVG del ornamento |

Ninguna textura toca el área del código. Todas se desactivan con «Contraste alto».

### 4.9 Componentes firmados

| Componente | Qué es | Estados | Texto equivalente (accesibilidad) |
|---|---|---|---|
| **Dial** | Selector de respuesta y eco visual: la lista de opciones es un grupo de botones de opción normal; el dial gira para apuntar a la elegida. | 2 a 6 posiciones, foco, confirmado | El propio grupo de opciones |
| **Ruedas** | Progreso dentro de una caja: un reto, una rueda. Al acertar, la muesca se alinea bajo la cerca. Es como funciona de verdad una cerradura de combinación. | Desalineada, alineada, actual | «Ruedas alineadas: 2 de 4» |
| **Pestillos** | Progreso global: los 15 pestillos de la cámara final. Cada distrito terminado retira uno, con su nombre grabado. Se dora cuando todas las llaves del distrito se han pulido alguna vez. | Echado, retirado, retirado y dorado | «5 de 15 pestillos retirados» |
| **Llavero** | Dominio de cada concepto: una llave por concepto (148), en un aro por parada. **Talla**: **en bruto** (sin aciertos), **tallada** (de 1 a 3 dientes), **pulida** (dominada) y **consolidada**. **Óxido**, aparte y sin bajar nunca la talla: leve, medio o fuerte, en herrumbre con textura granulada y texto. Una estrellita permanente marca la llave que «estuvo pulida» (canon K66 y d.8). | 4 tallas × 3 óxidos y la marca, siempre con texto | «Préstamos: tallada, 2 dientes. Óxido leve.» |
| **Placa** | Cabecera de latón atornillada | Normal | Es un encabezado real (`h1`/`h2`) |
| **Interruptor de baquelita** | Interruptores de ajustes | Encendido, apagado, foco, deshabilitado | `role="switch"` con estado |
| **Regulador** | Deslizador con forma de mando de radio | Valor, foco | Valor en texto al lado |
| **Piloto** | Lámpara de estado (alarmas, compilando) | Apagado, verde, ámbar, rojo; con forma distinta cada uno. «Compilando» es el piloto ocupado con un reloj (canon K106) | Texto al lado («Alarmas: 1 de 3») |
| **Etiqueta de equipaje** | Ayuda emergente y glosario | Abierta al recibir foco o al pasar el ratón | `aria-describedby` |
| **Ventanilla de código** | Panel del código | Lectura, hueco editable, línea actual, error | Código como texto real, nunca imagen |
| **Lámina** | Panel del mecanismo | Paso a paso | Descripción textual de cada paso |
| **Ficha del Escribano** | Resultado de compilar | Conforme, rechazo, nota al margen | Región `aria-live="polite"` |
| **Insignia** | Insignia de solapa esmaltada (estilo *cloisonné*) | Bloqueada (hueco con silueta y condición), secreta (rombo con «?»), con progreso («6 de 10»), conseguida | Nombre y condición en texto |

**Metales de las insignias** (canon K69 y d.11): hierro (primeros pasos y hábitos comunes), latón
(distritos y hábitos sostenidos), plata (maestría) y pan de oro (las secretas, las dos del final y
`trabajo_de_orfebre`). El jugador ve el metal, nunca un porcentaje de jugadores que la tienen. Como
el latón y el pan de oro son dorados casi iguales, **el metal no va solo en el color** (canon
K104): cada uno lleva una marca en el aro, que se repite en el resumen por metal del estuche, en el
aviso y en la ficha:

| Metal | Marca en el aro |
|---|---|
| Hierro | Aro liso |
| Latón | Un filete |
| Plata | Aro moleteado (estrías finas) |
| Pan de oro | Doble filete con una estrella |

**Opción elegida** (en listas de respuestas y ajustes): superficie `esmalte-alto` y borde de
latón de 2 px (6,03:1 de noche y 5,71:1 de día frente a la superficie), más el punto relleno del
botón de opción. Nunca solo un cambio de fondo: en la muestra, un fondo gris de selección de día
quedaba sucio y poco claro.

### 4.10 Tokens en código

Una sola fuente de verdad (`tokens.toml`) que genera CSS y constantes de Rust (lo concreta la
sección técnica). El modo de color va en el atributo **`data-tema="noche|dia"`** de `<html>`; los
esmaltes comprados en el mercado, en **`data-esmalte`** (canon K51). En el `tokens.css` generado,
cada color se escribe una sola vez con `light-dark(día, noche)` y `color-scheme` forzado por
`data-tema`, para que «Como el sistema» funcione antes de que cargue el JavaScript; las variantes
(contraste alto, daltonismo, esmaltes) van en bloques aparte (canon K105). Los dos bloques de abajo
son **la tabla de valores** de cada modo, no el mecanismo:

```css
/* Valores de noche (en tokens.css: el segundo argumento de light-dark) */
[data-tema="noche"] {
  --esmalte: #16332C;
  --esmalte-alto: #1F433A;
  --pizarra: #0F2621;
  --texto: #F1E8CF;          /* marfil */
  --texto-tenue: #BCC2AC;
  --laton: #E2BC5E;
  --sobre-laton: #16332C;
  --placa: #E2BC5E;  --sobre-placa: #16332C;
  --granate: #7A1F2B;
  --borde: #8C9C72;
  --linea-actual: #1F3E34;
  --exito: #86E0A8;  --exito-fondo: #1D4C3B;
  --error: #FF9A8F;  --error-fondo: #4B2329;
  --aviso: #F6A957;  --aviso-fondo: #4A3519;
  --info:  #8CC8FF;  --info-fondo:  #1C3A52;
  --mem-dueno: #F1E8CF;
  --mem-compartido: #8CC8FF;
  --mem-mutable: #F4975A;
  --mem-movido: #7E918A;
  --codigo-comentario: #C4C8C8;  /* gris de lápiz: el único color propio del código (K87) */
}

/* Valores de día (en tokens.css: el primer argumento de light-dark) */
[data-tema="dia"] {
  --esmalte: #D8E4DC;
  --esmalte-alto: #EEF4EF;
  --pizarra: #F6F9F4;
  --texto: #13281F;          /* tinta */
  --texto-tenue: #3D584D;
  --laton: #7A5A10;
  --sobre-laton: #FFFBF0;
  --placa: #E2BC5E;  --sobre-placa: #13281F;
  --granate: #8B2A36;
  --borde: #5F7368;
  --linea-actual: #E8EFD9;
  --exito: #1B6E41;  --exito-fondo: #D2EDDB;
  --error: #A8231B;  --error-fondo: #F7DAD6;
  --aviso: #8A4B00;  --aviso-fondo: #F6E4C6;
  --info:  #1D5A94;  --info-fondo:  #D7E6F4;
  --mem-dueno: #13281F;
  --mem-compartido: #1D5A94;
  --mem-mutable: #A4470F;
  --mem-movido: #6F8078;
  --codigo-comentario: #4A4A40;
}

/* Mecanismo real (extracto): sin atributo, manda el sistema («Como el sistema») */
:root {
  color-scheme: light dark;
  --esmalte: light-dark(#D8E4DC, #16332C);
  --texto:   light-dark(#13281F, #F1E8CF);
}
:root[data-tema="noche"] { color-scheme: dark; }
:root[data-tema="dia"]   { color-scheme: light; }

:root {
  --fuente-titulos: "Besley", Georgia, serif;
  --fuente-texto: "Archivo", system-ui, sans-serif;
  --fuente-codigo: "Recursive", ui-monospace, monospace;
  --radio-puerta: 20px; --radio-ventanilla: 12px; --radio-boton: 8px;
  --radio-campo: 6px;   --radio-ficha: 4px;
  --esp-1: 4px; --esp-2: 8px; --esp-3: 12px; --esp-4: 16px; --esp-5: 24px;
  --esp-6: 32px; --esp-7: 48px; --esp-8: 64px; --esp-9: 96px;
}

.codigo {
  font-family: var(--fuente-codigo);
  font-variation-settings: "MONO" 1, "CASL" 0;
  font-feature-settings: "liga" 0, "dlig" 0;
  font-variant-numeric: tabular-nums;
  color: var(--texto);                       /* todo en texto (K87) */
}
.codigo .clave { font-weight: 600; }
.codigo .tipo, .codigo .macro { font-weight: 500; }
.codigo .cadena, .codigo .vida { font-style: italic; }
.codigo .comentario {
  font-variation-settings: "MONO" 1, "CASL" 1;
  color: var(--codigo-comentario);
}
```

---

## 5. Lenguaje de movimiento

### 5.1 Principios

1. **Un solo momento orquestado: la apertura.** Todo lo demás se mueve poco.
2. **El movimiento responde a lo que haces.** Pulsar, elegir, alinear, abrir. Nada se mueve «porque sí» al cargar una pantalla.
3. **El movimiento es mecánico.** Las piezas tienen peso: arrancan despacio, frenan en seco, hacen clic. Nada flota ni rebota como goma.
4. **El movimiento explica.** En las láminas, lo que se mueve es exactamente lo que cambia en la memoria.
5. **Nada parpadea más de dos veces por segundo** (el criterio 2.3.1 de las WCAG pone el límite en tres; el juego deja margen, canon K58 y d.16). La alarma no inunda la pantalla de rojo.

### 5.2 El momento orquestado: «La apertura»

Se dispara cuando el jugador pulsa **Girar la manivela** después de alinear la última rueda. Es
una acción suya, no una sorpresa. Dura unos 2,6 segundos y **se puede saltar** en cualquier
momento (clic, Espacio, Escape o cualquier tecla llevan al estado final; canon K59).

| Tiempo | Qué pasa | Sonido |
|---|---|---|
| 0 | El botón se hunde 1 px | Tecla de baquelita |
| 0 a 400 ms | El dial gira hasta el cero en tres saltos de trinquete | Tres clics |
| 400 a 700 ms | A través del cristal se ven las ruedas alineadas; la cerca cae 4 px en las muescas | «Clac» grave |
| 700 a 1300 ms | Los pestillos se retiran uno a uno (120 ms entre cada uno). Cada pestillo lleva grabado el concepto que lo abrió | Tic, tic, tic metálicos |
| 1300 a 2100 ms | La puerta se abre (secuencia pre-renderizada en 3D, 24 fotogramas). Sale **luz de sodio** `#F6C66B`: toda la interfaz se calienta un poco (superposición radial suave) y el Escribano estampa «Conforme» | Bisagra pesada, aire, sello |
| 2100 a 2600 ms | El botín aparece y las monedas del HUD cuentan hacia arriba. Si hay insignia, se clava en su sitio | Monedas en la bolsa; pin sobre terciopelo |
| Después | Ficha de resumen: qué conceptos has usado y qué llaves se han tallado | Pad cálido de vibráfono |

**Versiones.** Completa en la **caja del distrito** y en la cámara final (que tiene su propia
secuencia de 15 pestillos). Corta (unos 800 ms: dial, clac, puerta entreabierta) en las cajas
normales, para no cansar.

```
 Fotograma 1 (0 ms)       Fotograma 2 (550 ms)      Fotograma 3 (1000 ms)     Fotograma 4 (1700 ms)
 ╭──────────────╮         ╭──────────────╮          ╭──────────────╮          ╭───────╮ ░░░░░░
 │ ═ ╭─────╮  ═ │         │ ═ ╭─────╮  ═ │          │   ╭─────╮    │          │       │░ luz ░░
 │   │  ●  │    │         │   │ ●╲  │    │          │ ◁ │  ●  │ ▷  │          │ ╱     │░ de  ░░
 │ ═ ╰─────╯  ═ │         │ ═ ╰─────╯  ═ │          │   ╰─────╯    │          │╱      │░ sodio░
 │ ruedas ◉◉◉○  │         │ ruedas ◉◉◉◉  │          │ pestillos ◁▷ │          │ puerta│░░░░░░░
 ╰──────────────╯         ╰──────────────╯          ╰──────────────╯          ╰───────╯ ░░░░░░
 «Girar la manivela»      la cerca cae              se retiran                se abre y alumbra
```

### 5.3 Microinteracciones

| Acción | Respuesta | Duración y curva | Sonido |
|---|---|---|---|
| Pasar el ratón por un botón | El latón se ilumina un 6 % (sin desplazamiento) | 120 ms, salida | Ninguno |
| Pulsar un botón | Se hunde 1 px y pierde el grosor de la sombra | 80 ms | Tecla (opcional) |
| Foco de teclado | Aparece el anillo de latón | Instantáneo | Ninguno |
| Elegir una opción | El dial gira a esa posición en saltos de trinquete | 150 ms por salto, `steps()` | Tic por salto |
| Respuesta correcta | La rueda gira hasta alinear la muesca y el piloto se enciende en verde | 240 ms, mecánica | Clic de rueda |
| Respuesta incorrecta | El piloto rojo late dos veces; aparece la ficha del Escribano. **Sin sacudidas de pantalla** | 2 latidos de 500 ms (canon K58); ficha 200 ms | Campanilla de fin de línea de máquina de escribir |
| Interruptor | La palanca cambia de lado | 120 ms, salida | Clic doble |
| Cambiar de modo día/noche | Fundido de colores, como una lámpara que se enciende despacio. Sin parpadeos | 400 ms | Interruptor de pared |
| Abrir una ficha o etiqueta | Fundido y desplazamiento de 12 px desde su origen (el ventanuco, el término) | 200 ms, salida | Papel |
| Ferro va a señalar algo | Camina de lado hasta el objetivo (sprite de 8 fotogramas) y levanta la pinza | 600 ms | Clic-clic de cuerda |
| Paso a paso de la lámina | La línea actual se desplaza; en la lámina, solo se mueve lo que cambia (la llave viaja por un camino) | 160 ms la línea; 320 ms la llave | Tic de manivela |
| Contar monedas | Cifra que sube | 600 ms, salida | Monedas |
| Insignia conseguida | Escala de 0,9 a 1 y un único destello del metal | 160 ms + 400 ms | Pin y tres notas de trompeta con sordina |
| Alarma general (tercer piloto) | Tres latidos del piloto rojo y la campana. Nada inunda la pantalla | 3 latidos de 500 ms (canon K58) | Campanilla de recepción doble en las cajas normales; en la caja del distrito, timbre, campanilla suave o solo visual, según el ajuste «Alarma de la caja del distrito» (canon d.14) |

### 5.4 Tokens de duración y curva

```css
--dur-instante: 80ms;    /* pulsar */
--dur-rapida: 120ms;     /* luz, interruptores */
--dur-base: 200ms;       /* fichas, etiquetas */
--dur-media: 320ms;      /* piezas de la lámina */
--dur-lenta: 480ms;      /* cambios de pantalla */
--dur-escena: 2600ms;    /* la apertura completa */

--curva-salida: cubic-bezier(0.2, 0.8, 0.2, 1);     /* llega y frena suave */
--curva-entrada: cubic-bezier(0.4, 0, 1, 1);        /* se va acelerando */
--curva-mecanica: cubic-bezier(0.5, 0, 0.1, 1);     /* pieza pesada: arranca lenta, frena en seco */
/* Trinquete del dial: steps(n, end), un salto por posición */
```

### 5.5 Movimiento reducido

El ajuste **Animaciones** tiene tres niveles, Completas, Reducidas y Mínimas, más el valor por
defecto, «Como el sistema», que sigue a `prefers-reduced-motion` (si está activo, empieza en
«Reducidas»). En el código, `data-movimiento` vale `completo`, `reducido` o `ninguno` (canon K52 y
d.14).

| Elemento | Completas | Reducidas | Mínimas |
|---|---|---|---|
| Apertura | Secuencia completa | Fundido de 200 ms al estado abierto, un solo «clac», luz cálida instantánea | Cambio directo al estado abierto |
| Dial | Gira en saltos | Salta a la posición sin girar | Salta |
| Ruedas | Giran hasta alinearse | Cambian de estado con fundido de 120 ms | Cambio directo |
| Ferro | Camina hasta el objetivo | Aparece junto al objetivo | Se sustituye por un marco de latón alrededor del objetivo |
| Lámina paso a paso | La llave viaja por un camino | La llave aparece en su sitio nuevo con un halo durante un paso | Igual, también con el halo (canon K60) |
| Halo de lo que cambió | Fijo durante el paso | Fijo durante el paso | **Fijo durante el paso**: el halo no es movimiento, es la información de qué cambió (canon K60) |
| Fichas y etiquetas | Fundido y desplazamiento | Solo fundido de 120 ms | Aparecen |
| Monedas | Cuentan | Valor final directo | Valor final |
| Fondos con paralaje | Activo | Desactivado | Desactivado |
| Pilotos (fallo y alarma general) | Laten (2 o 3 latidos de 500 ms) | Piloto fijo en rojo y texto | Piloto fijo en rojo y texto |

### 5.6 Lo que no se anima nunca

El texto mientras se lee (nada de efecto de máquina de escribir obligatorio: si se usa en algún
diálogo, se puede desactivar y un clic muestra todo), el código, el anillo de foco, la entrada
de cada pantalla (nada de «aparecer deslizando» en cada sección) y la lista de opciones.

---

## 6. Explicaciones visuales didácticas

Las láminas son la mitad del juego. Se ven junto al código, avanzan línea a línea con la
**manivela** y usan siempre los mismos objetos para los mismos conceptos.

### 6.1 Reglas de veracidad

1. **La metáfora nunca va sola.** Cada objeto aparece junto a su nombre real y al código: «la llave (en Rust: el dueño)».
2. **Lo que se dibuja, ocurre.** Si una lámina simplifica algo, lleva el sello **Simplificado** y una línea que dice qué deja fuera.
3. **Compilar y ejecutar no se mezclan.** Lo que rechaza el Escribano (antes de ejecutar) se dibuja con su ficha; lo que para la inspectora (al ejecutar) se dibuja con su linterna.
4. **Mover no es copiar ni borrar.** Mover cambia quién tiene la llave; los datos de la consigna no se tocan.
5. **La liberación ocurre en un punto exacto**: el cierre de llave `}` del ámbito del dueño, decidido al compilar. No hay un barrendero que pase de vez en cuando (Rust no tiene recolector de basura).
6. **Un préstamo dura hasta su último uso**, no hasta el final del bloque (así compila Rust desde 2018). Las cintas de tiempo terminan en el último uso.
7. **Tamaños reales.** `u8` ocupa 1 byte, `i32` 4, `char` 4, `bool` 1. Un `String` en la pila son 3 números (dirección, longitud y capacidad): 24 bytes en un sistema de 64 bits. Se dice «en un sistema de 64 bits».
8. **Direcciones de mentira, marcadas como tales.** Los números de taquilla son cortos e ilustrativos; se avisa una vez: «los números de taquilla son de ejemplo».
9. **Cada lámina se valida.** El código de cada lámina se compila en las pruebas automáticas del proyecto y su modelo de memoria se contrasta con herramientas de referencia (ver §6.6).

### 6.2 Vocabulario visual

| Concepto de Rust | Objeto en Herrumbre | Cómo se ve | Por qué es fiel | Lo que la metáfora **no** dice |
|---|---|---|---|---|
| Pila (*stack*) | **El mostrador con bandejas** | Cada llamada a función pone una bandeja encima; al volver, se retira la de arriba | Los marcos de pila se apilan y se retiran en orden inverso; su tamaño se conoce al compilar | No es «para cosas pequeñas»: es para valores de tamaño conocido al compilar (un array grande también puede ir en la pila) |
| Montículo (*heap*) | **La consigna del puerto** (taquillas numeradas) | Pared de taquillas; los datos de tamaño variable viven aquí | Memoria pedida en ejecución, de tamaño variable, a la que se llega por su dirección | Los números de taquilla son de ejemplo |
| Variable | **Casillero con etiqueta** en la bandeja | Etiqueta con el nombre y el tipo | Nombre ligado a un valor en un marco | |
| `mut` | Casillero con **tapa de bisagra** (sin `mut`: **sellado con lacre**) | El lacre se rompe solo si hay `mut` | La mutabilidad se declara en la variable | |
| *Shadowing* | Etiqueta igual en un **casillero nuevo**; el viejo queda tapado | Dos casilleros, el viejo oscurecido | Se crea una variable nueva; la anterior no se modifica | |
| Tipo | **El molde del casillero** | Forma y anchura según el tipo; un `u8` es una cajita de 8 compartimentos de bit | El tipo fija tamaño y operaciones | |
| Dueño (*ownership*) | **La llave patentada** (no se puede duplicar) | Llave con una chapa grabada: número de taquilla (dirección), ocupado (longitud) y capacidad | Cada valor tiene un único dueño; `String` y `Vec` guardan en la pila exactamente esos tres datos | |
| Mover | **Entregar la llave** | La llave viaja al casillero nuevo; el viejo queda con el gancho vacío y el sello **Movido** | Se copian los tres datos de la pila y el compilador prohíbe usar el origen | **No** se copian ni se borran los datos de la consigna |
| `Copy` | **Fotocopia** | Los números, `bool`, `char`, los pases de visita y las tuplas o arrays de ellos se fotocopian: los dos siguen valiendo | Los tipos `Copy` se duplican bit a bit porque copiarlos tal cual es seguro | **No depende del tamaño** (canon K83): un formulario propio solo con números se mueve, salvo que se pida `#[derive(Clone, Copy)]`. Los pases de obra (`&mut T`) no se fotocopian |
| `clone()` | **Encargar una taquilla gemela** (canon K84) | Otra taquilla con el mismo contenido y su propia llave; aparece un relojito: «esto cuesta» | Copia profunda con memoria nueva | Para un tipo `Copy`, clonar es lo mismo que copiar. No se duplica la llave: la llave es el dueño y duplicarla sugeriría dos dueños |
| *Drop* | **Vaciar la taquilla** al retirar la bandeja | En `}`, la bandeja se retira; si un casillero tenía una llave, su taquilla se vacía | Se libera al salir del ámbito del dueño; el orden es el inverso al de declaración | Una variable movida no vacía nada (por eso no hay doble liberación) |
| `&` | **Pase de visita** | Pase azul con un ojo; mira la taquilla por la ventanilla. Puede haber muchos | Muchas referencias compartidas a la vez | Mientras haya pases de visita en uso, **nadie** puede modificar ni mover el valor, ni siquiera el dueño |
| `&mut` | **Pase de obra** | Pase naranja con llave inglesa; entra y puede cambiar el contenido. Solo uno | Una sola referencia mutable y ninguna compartida a la vez | Mientras el pase de obra está en uso, el dueño tampoco puede usar el valor |
| Comprobador de préstamos | **El Escribano** revisando pases | Antes de abrir, comprueba que ningún pase choca con otro ni dura más que la llave | El *borrow checker* trabaja al compilar | |
| Referencia colgante | **Pase de una taquilla ya vaciada** | El Escribano lo rechaza: el pase sobresale de la vida de la llave | Rust no compila referencias colgantes | |
| *Slice* | **Ventanilla que enmarca un tramo** del estante | Marco sobre las posiciones `a..b` | Dirección más longitud dentro de datos ajenos; no es dueña | |
| `&str` literal | **Rótulo pintado en la pared del programa** | Letras pintadas fuera de la consigna, visibles toda la noche | Los literales viven en el binario durante toda la ejecución (`'static`) | Un `&str` también puede mirar un tramo de un `String` de la consigna |
| *Lifetime* | **Cintas de tiempo** junto al margen del código | Una cinta por llave (de `let` a `}`) y una por pase (de su creación a su último uso) | Regiones del código donde cada referencia es válida | Las anotaciones `'a` **no alargan** la vida de nada: describen relaciones para que el Escribano compruebe |
| Anotación `'a` | **Hilo de latón** que ata cintas | Hilo que une las cintas de las entradas con la de la salida | La salida no vive más que la entrada más corta atada | |
| `struct` | **Formulario y ficha** | Formulario en blanco (definición) y fichas rellenas (instancias) con campos con nombre | Agrupa campos con nombre; la ficha es dueña de sus campos | |
| Método `&self` / `&mut self` / `self` | **Consultar** la ficha / **corregirla** / **entregarla** | Pase de visita, pase de obra o llave | Cómo recibe el método a su instancia | |
| `enum` | **Selector rotativo** con un compartimento | La aguja apunta a una sola posición; esa posición puede llevar datos | Un valor es exactamente una variante; los datos van con su variante | El tamaño en memoria es aproximadamente el de la variante más grande más una marca (con excepciones: [Simplificado]) |
| `match` | **Rampas clasificadoras** | La ficha cae por la primera rampa que encaja, de arriba abajo; si falta una rampa para alguna variante, el Escribano no deja abrir la mesa | Brazos en orden, el primero que encaja gana; exhaustividad obligatoria | `_` es el **cajón de restos**: recoge todo lo que no tiene rampa propia |
| `Option` | **El apartado de correos** | Con carta (`Some(carta)`) o con la tarjeta «vacío» (`None`) | En Rust no hay nulo: hay que mirar antes de usar | `unwrap()` es abrir el apartado a lo bruto: si está vacío, **llega la inspectora** (pánico al ejecutar) |
| `Result` | **El telegrama** | `Ok(valor)` o `Err(motivo)` | Errores recuperables como valores | |
| `?` | **Devolver el telegrama de error al remitente** | Si llega `Err`, sale por el tubo neumático hacia quien te llamó y tu función termina ahí; si llega `Ok`, sacas el valor y sigues | Retorno anticipado del error | Puede convertir el error con `From` (un traductor de telegramas): [Simplificado] en el distrito 11 |
| `panic!` | **La inspectora y su linterna** (canon K85) | La inspectora llega con la linterna a la línea del fallo | El programa se detiene al ejecutar | No lo detecta el Escribano: ocurre al ejecutar. «Alarma general» es solo el tercer piloto de la cerradura: fallar en el juego no es un pánico |
| `Vec` | **Estante extensible** en la consigna | Huecos contiguos; al llenarse, **se muda entero** a un estante más grande | Al superar la capacidad se reserva memoria nueva, se copian los elementos y se libera la vieja | **Por eso** no puedes guardar un pase a un elemento y a la vez añadir: el estante podría mudarse (error E0502) |
| `String` | **Cinta de teletipo** de bytes UTF-8 | Cada letra ocupa de 1 a 4 casillas; la `ñ` ocupa 2 | `len()` cuenta bytes: `"año".len()` es 4 | Cortar en medio de la `ñ` trae a la inspectora (pánico) |
| `HashMap` | **El guardarropa con resguardos** | Das un resguardo (clave), te devuelven el abrigo (valor); las perchas no están en orden | Clave a valor; el orden de recorrido no está garantizado | Al dejar un `String` como abrigo, entregas también su llave (`insert` lo mueve) |
| *Trait* | **Insignia de gremio** | Quien lleva la insignia promete saber hacer ciertas cosas; el Escribano comprueba que cumple todas | Comportamiento compartido comprobado al compilar | |
| Genéricos con límite | **Oferta de trabajo «solo con la insignia X»** | `fn tasar<T: Valioso>` admite a cualquiera con la insignia | Límites de *trait* | |
| Monomorfización | **El cerrajero talla una copia del molde por cada tipo** | Una versión por tipo usado | El compilador genera código por tipo concreto | |
| `dyn Trait` | **Contratar por insignia sin saber quién vendrá** | Al llegar, se consulta la tabla del gremio | Llamada dinámica mediante tabla de métodos | [Simplificado] |
| *Closure* | **Navaja con bolsillo** | En el bolsillo lleva pases de visita, pases de obra o llaves de su entorno, según lo que haga | Captura por referencia, por referencia mutable o por valor (`move`) | Una *closure* que entrega una llave que se llevó solo se puede usar una vez (`FnOnce`) |
| Iterador | **Cinta transportadora** | Estaciones (`map`, `filter`) y una persona que recoge al final (`sum`, `collect`, `for`) | Los adaptadores son perezosos: nada se mueve hasta que se consume | `iter()` reparte pases de visita, `iter_mut()` pases de obra e `into_iter()` entrega las llaves |
| Módulos | **El organigrama del Ayuntamiento** | Departamentos; letrero «Atención al público» (`pub`); despachos privados por defecto | Privacidad por defecto | `use` es una tarjeta de visita para no decir la ruta entera |
| Pruebas | **Ensayos en la maqueta** | Cada `#[test]` es un ensayo; `assert_eq!` compara; verde o rojo | Funciones de prueba que fallan con pánico | Una prueba que falla no rompe la ciudad de verdad |

### 6.3 Láminas clave

Los dibujos de abajo son bocetos de composición. Las láminas finales son SVG generados a partir
del estado de la memoria en cada paso.

#### 6.3.1 Pila y montículo, y un `String`

```
   MOSTRADOR (pila)                                   CONSIGNA DEL PUERTO (montículo)
   ┌───────────────────────────────────┐              ┌──────┬──────┬──────┬──────┐
   │ bandeja de main                   │              │  07  │  08  │  09  │  10  │
   │ ┌─────────────────────────────┐   │              │      │ o r o│      │      │
   │ │ botin: i32          250     │   │              └──────┴──▲───┴──────┴──────┘
   │ └─────────────────────────────┘   │                        │
   │ ┌─────────────────────────────┐   │                        │
   │ │ nombre: String              │   │                        │
   │ │ [llave] taquilla 08 ────────┼───┼────────────────────────┘
   │ │         ocupado 3           │   │   La chapa de la llave lleva 3 datos:
   │ │         capacidad 3         │   │   dónde (dirección), cuánto hay
   │ └─────────────────────────────┘   │   (longitud) y cuánto cabe (capacidad).
   └───────────────────────────────────┘   Los números de taquilla son de ejemplo.
```

#### 6.3.2 Mover, copiar y clonar

```rust
let a = 5;                          // i32: Copy
let b = a;                          // fotocopia: a y b valen 5
let s1 = String::from("oro");
let s2 = s1;                        // la llave pasa a s2
let s3 = s2.clone();                // taquilla gemela: otra taquilla, su propia llave
```

```
  línea 2: fotocopia            línea 4: entregar la llave         línea 5: taquilla gemela
  ┌──────┐ ┌──────┐             ┌────────────┐                     ┌────────────┐
  │ a  5 │ │ b  5 │             │ s1 ╳╳╳╳╳╳╳ │ sello «Movido»       │ s2 [llave]─┼──▶ taquilla 08
  └──────┘ └──────┘             │ s2 [llave]─┼──▶ taquilla 08      │ s3 [llave]─┼──▶ taquilla 11
                                └────────────┘                     └────────────┘  (relojito:
                                 (taquilla 08 no se toca)                           «esto cuesta»)
```

#### 6.3.3 El error que más se ve: usar después de mover (E0382)

El código y el mensaje son reales: compilados con `rustc 1.100.0` en esta máquina
[verificado].

```rust
fn guardar(_maletin: String) {}

fn main() {
    let botin = String::from("lingotes");
    guardar(botin);
    println!("{botin}");
}
```

```text
error[E0382]: borrow of moved value: `botin`
 --> e0382.rs:6:16
  |
4 |     let botin = String::from("lingotes");
  |         ----- move occurs because `botin` has type `String`, which does not implement the `Copy` trait
5 |     guardar(botin);
  |             ----- value moved here
6 |     println!("{botin}");
  |                ^^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `guardar` to borrow instead if owning the value isn't necessary
 --> e0382.rs:1:22
  |
1 | fn guardar(_maletin: String) {}
  |    -------           ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
5 |     guardar(botin.clone());
  |                  ++++++++
```

Cómo lo traduce el Escribano, parte por parte (el jugador puede pasar el ratón por cada parte
del original y se ilumina su traducción):

| Parte del mensaje | Traducción del Escribano |
|---|---|
| `error[E0382]: borrow of moved value` | Artículo E0382: se presta un valor que ya se entregó. |
| `--> e0382.rs:6:16` | Archivo `e0382.rs`, línea 6, columna 16. |
| `move occurs because ... does not implement the Copy trait` | La llave se entrega porque un `String` no se fotocopia (no es `Copy`). |
| `value moved here` | Aquí entregó la llave. |
| `value borrowed here after move` | Y aquí intenta mirar la taquilla sin llave. |
| `note: consider changing this parameter type ... to borrow` | El taller `guardar` se queda la llave. Si solo necesita mirar, que pida un pase de visita. |
| `help: consider cloning the value` | Sugerencia: encargue una taquilla gemela con `.clone()`, si el coste le parece aceptable. |

#### 6.3.4 Pases de visita y de obra, y el estante que se muda (E0502)

```rust
fn main() {
    let mut botines = vec![100, 250];
    let primero = &botines[0];
    botines.push(400);
    println!("{primero}");
}
```

Mensaje real [verificado con `rustc 1.100.0`]:

```text
error[E0502]: cannot borrow `botines` as mutable because it is also borrowed as immutable
 --> e0502.rs:4:5
  |
3 |     let primero = &botines[0];
  |                    ------- immutable borrow occurs here
4 |     botines.push(400);
  |     ^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{primero}");
  |                ------- immutable borrow later used here
```

```
  línea 3: pase de visita al hueco 0           línea 4: push necesita un pase de obra
  ┌──────────────┐                             ┌──────────────┐
  │ botines [llave]──▶ [100][250]  (lleno)     │ botines ─ ─ ─ ─▶ ¿estante nuevo? [100][250][400]
  │ primero [ojo] ─ ─ ─▲                       │ primero [ojo] ─ ─▶ estante viejo... ¿vaciado?
  └──────────────┘                             └──────────────┘
  Cintas de tiempo:  botines ████████████████████████████████
                     primero      ┆═══════════════════╡ último uso (línea 5)
                     push (obra)            ╳ choca con el pase de visita
  El Escribano lo para porque, si el estante se mudara, el pase de visita
  miraría un estante vacío. Arreglo: usar primero antes del push, o copiar
  el número: let primero = botines[0];
```

#### 6.3.5 Cintas de tiempo y una referencia colgante (E0597)

```rust
fn main() {
    let pase;
    {
        let llave = String::from("taquilla 8");
        pase = &llave;
    }
    println!("{pase}");
}
```

Mensaje real [verificado]:

```text
error[E0597]: `llave` does not live long enough
 --> e0597.rs:5:16
  |
4 |         let llave = String::from("taquilla 8");
  |             ----- binding `llave` declared here
5 |         pase = &llave;
  |                ^^^^^^ borrowed value does not live long enough
6 |     }
  |     - `llave` dropped here while still borrowed
7 |     println!("{pase}");
  |                ---- borrow later used here
```

```
  línea │ código                           │ cintas de tiempo
  ──────┼──────────────────────────────────┼───────────────────────────────
    4   │ let llave = String::from(...);   │ llave ┃
    5   │ pase = &llave;                   │ llave ┃   pase ┆
    6   │ }                                │ llave ┻ (taquilla vaciada)
    7   │ println!("{pase}");              │            pase ┆ ← sobresale: rayado rojo
```

#### 6.3.6 `match` exhaustivo en el Casino (E0004)

Mensaje real [verificado], resumido en la ficha: `non-exhaustive patterns: Ficha::Verde(_) not
covered`. La lámina muestra las rampas: Roja, Negra... y una ficha verde con su número sin rampa
donde caer. El arreglo sugerido por `rustc` (añadir `Ficha::Verde(_) => todo!()`) se explica:
«`todo!()` es un cartel de "en obras": compila, pero si llega una ficha verde, llega la inspectora» (es un pánico al ejecutar).

```
     ficha que llega: Verde(36)
            │
     ┌──────▼──────┬─────────────┬──────────────┐
     │ Ficha::Roja │ Ficha::Negra│  (sin rampa) │ ← el Escribano: «falta Verde(_)»
     └──────┬──────┴──────┬──────┴──────────────┘
          paga 2        paga 2
```

#### 6.3.7 UTF-8 y la `ñ` cortada por la mitad (pánico al ejecutar)

Este es un pánico, no un error de compilación: lo detiene la inspectora. Salida real
[verificado]:

```rust
let palabra = String::from("año");
println!("{}", palabra.len());      // imprime 4
let trozo = &palabra[0..2];         // pánico
```

```text
4

thread 'main' panicked at utf8.rs:4:25:
end byte index 2 is not a char boundary; it is inside 'ñ' (bytes 1..3 of string)
```

```
  cinta de teletipo de "año":   [ a ][ ñ  ñ ][ o ]
  posición en bytes:              0    1  2    3        len() = 4
  ventanilla [0..2]:            [ a ][ ñ |    ← corta la ñ por la mitad: la linterna de la
                                              inspectora alumbra la línea 4
```

#### 6.3.8 `Option`, `Result` y `?` en Correos

```
  apartado 14:  ┌─────────────┐        apartado 15:  ┌─────────────┐
                │ Some(carta) │                      │ None: vacío │
                └─────────────┘                      └─────────────┘
  match: si hay carta, la lees; si está vacío, haces otra cosa.
  unwrap(): abrir a lo bruto. En el 15, pánico: llega la inspectora.

  telegrama:  Ok(horario) ──▶ sigues con el horario
              Err(motivo) ──▶ con ?, vuelve por el tubo neumático a quien te lo encargó
                              y tu función termina aquí
```

#### 6.3.9 Iteradores perezosos en la Conservera

```
  latas.iter()  ──▶ [filter: solo las de atún] ──▶ [map: poner etiqueta] ──▶ ¿quién recoge?
                                                                            (nadie: la cinta
                                                                             está parada)
  ... .sum()  ──▶ ahora sí: la cinta arranca y cada lata recorre las estaciones una a una.
```

### 6.4 La manivela: paso a paso sincronizado

- **Controles** (canon b.9 y K55): «Al principio», «Paso atrás», «Paso adelante» (siguiente línea; el botón principal, con el icono de la manivela), «Hasta el final», y «Reproducir» y «Pausar» si las láminas avanzan solas. «Girar la manivela» queda reservado para la apertura de la caja. Teclado: flechas izquierda y derecha, Espacio, Inicio y Fin; `T` muestra la lámina como tabla.
- **Sincronía:** la línea actual lleva una flecha de latón en el margen y el fondo `linea-actual`. La lámina muestra el estado **después** de ejecutar esa línea. Lo que cambió en ese paso lleva un halo durante ese paso, con cualquier nivel de movimiento (canon K60).
- **Enlace en los dos sentidos:** pasar el ratón (o el foco) por una variable del código ilumina su casillero en la lámina, y al revés.
- **Texto equivalente:** cada paso tiene una frase que lo describe («Línea 3: la llave de la taquilla 08 pasa de `s1` a `s2`. `s1` ya no se puede usar.»). Se lee en una región `aria-live` y se puede mostrar como subtítulo.
- **Ferro** señala lo importante la primera vez que aparece cada tipo de lámina.

### 6.5 La ficha del Escribano: anatomía

1. **Encabezado:** icono de forma (✕ rechazo, ✓ conforme, ! nota al margen), título en una frase llana y el número de artículo (código del error, `E0382`).
2. **Código implicado** con las líneas del error marcadas y anotaciones en español en el margen.
3. **Lámina** del problema (la misma metáfora de siempre).
4. **Cómo arreglarlo:** de una a tres opciones, de la más recomendable a la menos, cada una con su coste.
5. **Mensaje original de `rustc`**, con traducción parte por parte al pasar el ratón. Plegado por defecto, pero **desplegado y anotado en las 10 primeras fichas del juego**, porque aprender a leer errores es el pilar 4; después decide el ajuste, con tres valores: Plegado, Desplegado o Al lado de la traducción (canon K61). Se abre con «Ver el mensaje original de `rustc`» o la tecla `O`.
6. **Enlace al Libro** (capítulo exacto de book.rustlang-es.org).
7. **Botones:** «Siguiente rueda» (la rueda volverá más tarde con otra variante) o, si era la última rueda de la caja, «Volver a intentarlo»; y «Ver la lámina paso a paso» (canon b.9 y K55).

Los avisos (*warnings*) usan la misma ficha en versión **nota al margen** (aviso, letra a lápiz)
y no bloquean.

### 6.6 Referencias técnicas para validar las láminas

- **Aquascope** (Cognitive Engineering Lab, licencia MIT [verificado]): genera visualizaciones interactivas de cómo «piensa» el comprobador de préstamos y de cómo se ejecuta un programa. Se usa como referencia para contrastar el modelo de las láminas.
- **La edición experimental del Libro de la Universidad Brown** (del mismo laboratorio), que explica los préstamos con permisos de lectura, escritura y propiedad [sin verificar en esta sesión; comprobar antes de citar]. Encaja con nuestros objetos: ojo (leer), llave inglesa (escribir), llave patentada (poseer).
- **RustViz** (visualización de *ownership* en forma de líneas de tiempo) [sin verificar en esta sesión].

---

## 7. 2D frente a 3D

### 7.1 Recomendación por parte

| Parte | Técnica | Por qué |
|---|---|---|
| Interfaz (paneles, botones, HUD, menús, ajustes) | **2D vectorial** (SVG y estilos) | Nitidez a cualquier tamaño, temas de día y noche por tokens, accesible, ligera |
| Láminas didácticas | **2D SVG generado por código** a partir del estado de memoria | Tienen que ser exactas, animables paso a paso, con texto real y cambiar de tema |
| Personajes (retratos y expresiones) | **2D ilustrado** (Inkscape o Krita) | Expresividad y coste |
| Logo, iconos, insignias | **2D SVG** | Identidad nítida; las insignias en estilo *cloisonné* plano |
| Puerta de la caja del reto, dial, ruedas, pestillos | **Híbrido**: puerta y pestillos en render 3D (capas y secuencias); **dial y ruedas en SVG** encima | El dial tiene que girar nítido a cualquier posición y responder al instante |
| La apertura | **3D pre-renderizado**: 24 fotogramas por tipo de caja y modo (36 en la cámara final), como **imágenes sueltas**, no en hojas de sprites (canon K75; arte §3.13) | El único momento cinematográfico; pre-renderizado pesa poco y es fiable en cualquier equipo |
| Portada | **3D pre-renderizado** (puerta de la cámara con 15 pestillos en capas) + logo SVG + dial SVG | Héroe con materiales reales |
| Plano ilustrado de la ciudad (vista Ciudad) | **3D pre-renderizado** (axonometría, noche y día) + máscaras de ventanas por distrito | Una sola escena da los dos modos y permite encender ventanas según el progreso |
| Fondos del plan del Jefe (uno por parada) | **3D pre-renderizado** con dos capas para paralaje suave, a **1280 × 720 sin versión 2x** y con el desenfoque horneado en el render (canon K75) | Coherencia de luz y de cámara entre los 16 lugares; se ven desenfocados, así que el 2x sería peso tirado |
| Ferro | **Modelo 3D renderizado a sprites** (andar de lado, señalar, celebrar) | Coherencia con el latón de los objetos y animación fluida |
| Taller 3D interactivo (girar la cerradura de cristal) | **3D en tiempo real** (glTF), **opcional, después de la 1.0** | Bonito, pero no imprescindible para aprender; la versión web tiene que funcionar en equipos modestos |

### 7.2 Estilo de render: «vitrina esmaltada»

Objetos en miniatura de una vitrina de museo: formas simplificadas con muchos biseles, nada de
fotorrealismo, nada de anime, nada de *low-poly* facetado ni de plastilina.

- **Materiales cerrados a la paleta:** esmalte verde y celadón (con capa de barniz brillante), latón cepillado y pulido, pan de oro, marfil de esfera, cristal, madera de nogal oscura, hierro con herrumbre (solo para lo descuidado).
- **Luz de noche:** farola de sodio de unos 2300 K como luz principal (a 2100 K el esmalte vira a oliva, según la prueba de arte §3.5), luna fría de 7500 K como contraluz, ventanas cálidas de relleno.
- **Luz de día:** cielo nublado de 6500 K desde una ventana del taller, rebote cálido desde la madera. El día es **la misma escena con otra luz**, no un dibujo distinto (canon K75).
- **Cámaras fijas por tipo de recurso:** portada con 50 mm; cajas en vista frontal ortográfica (para alinear el SVG del dial); ciudad y distritos en axonometría ortográfica a 30°.
- **Profundidad de campo** suave solo en los fondos del plan del Jefe (efecto miniatura), horneada en el render y no con un desenfoque de CSS.
- **Línea de contorno** fina en tinta verde (*Line Art* de Grease Pencil) en los objetos que conviven con personajes 2D.
- **Gestión del color:** vista **AgX** («Medium High Contrast») en **todos** los renders. La propuesta original era la vista Standard para los recursos que debían coincidir con los hex de los tokens (puertas, dial, placas), pero en la prueba de arte Standard quemaba el barniz y volvía cobre el latón bajo la luz de sodio, y bajo luz de escena ningún hex coincide en ninguna vista: se calibra midiendo zonas de control (canon K75; arte §3.8 y §10, desviación 1).

### 7.3 Proceso en Blender 5.2.3 LTS

Versión instalada comprobada: `Blender 5.2.3 LTS`, compilada el 22 de octubre de 2026
[verificado con `blender --version`].

- **Biblioteca de materiales** en un archivo propio (`materiales_herrumbre.blend`) enlazada desde el resto: `esmalte_verde`, `esmalte_celadon`, `laton_cepillado`, `laton_pulido`, `pan_de_oro`, `marfil_esfera`, `cristal`, `nogal`, `hierro_oxidado`.
- **Dos montajes de luz** (`luz_noche`, `luz_dia`) en colecciones que se activan por guion: así cada recurso sale en los dos modos sin trabajo extra.
- **Render por lotes desde la línea de órdenes** con un guion de Python (`bpy`), por ejemplo `blender -b caja_fuerte.blend --python render_lote.py -- --modo noche`. Motor: EEVEE por defecto (capas de interfaz y secuencias); Cycles para la portada, los fondos y la ciudad, donde el latón tiene que reflejar lo que está fuera de cuadro, y si un recurso lo necesita (reflejos del cristal en la cerradura de corte). Un recurso nunca mezcla motores (arte §0).
- **Salidas:** PNG de 16 bits como maestro; para el juego, AVIF (de 10 bits en los opacos) con WebP de respaldo, a 1x y 2x, sin PNG en la web salvo los iconos de la aplicación y la imagen para redes. La apertura va en **imágenes sueltas**, una por fotograma; los atlas de sprites quedan para secuencias pequeñas como Ferro (canon K75; arte §10, desviaciones 3 y 8).
- **Nombres:** `<ámbito>_<recurso>[-<variante>]_<modo>_<escala>[_<fotograma>].<huella>.<ext>`, por ejemplo `p05_fondo-capa2_noche_1x.0c55e9f1.avif`. La huella (8 caracteres del SHA-256 del contenido) permite guardar cada archivo en caché un año; el prefijo `herrumbre_` de la propuesta original no aportaba información (canon K75; arte §3.10 y §10, desviación 7).
- **Si algún día hay tiempo real:** glTF 2.0, menos de 30 000 triángulos por objeto principal, texturas de 2K como máximo.

**Prueba de estilo ya hecha.** En `docs/plan/secciones/muestras/` están
`vitrina-esmaltada-noche.png` y `vitrina-esmaltada-dia.png`: una caja fuerte sencilla con los
materiales de la paleta (esmalte `#16332C` con barniz, latón, pan de oro en el filete, esfera de
marfil), renderizada con EEVEE en Blender 5.2.3 LTS desde la línea de órdenes con el guion
`vitrina_esmaltada_prueba.py` (se ejecuta con
`blender -b --factory-startup --python vitrina_esmaltada_prueba.py -- noche salida.png`).
Conclusiones:

- **Funciona la idea central:** el **mismo** material de esmalte se lee como caja de noche bajo la farola y como caja de taller a mediodía. No hace falta un verde distinto para el día.
- El latón y la esfera de marfil dan el punto focal en el dial sin ayuda: confirma que el dial es el héroe.
- **A corregir en el montaje de noche:** queda demasiado oscuro. La luz de sodio tiene que pegar de lleno en la cara de la puerta y el contraluz de luna tiene que ser más fuerte para separar la silueta del fondo.
- Las marcas de la esfera de la prueba están hechas a mano y salen irregulares; en el recurso final, la esfera será una textura (o el SVG del dial encima, como dice §7.1).

### 7.4 Proceso 2D (Inkscape y SVG)

- Colores con `currentColor` y variables CSS para que el tema cambie sin duplicar archivos.
- Grosores fijos: 1,75 px en iconos, 2,5 px en personajes, 1,5 px en láminas.
- Capas con nombre (`<g id="sombra">`, `<g id="luz">`) para poder teñirlas por modo.
- Optimización con SVGO; sin imágenes incrustadas.
- En las láminas, el texto es **texto real** (no trazado), para que se lea, se traduzca y se escale.

### 7.5 Lista de recursos clave

Prioridad: **MVP** (imprescindible para la primera versión jugable, el hito H1: paradas 0 a 2,
[usuario U03]), **Alfa** (hito H2: paradas 0 a 6), **1.0**, **Exp.** (expansión). Los
identificadores llevan el prefijo `ART-` para no chocar con otras familias (canon a.3 y K91); los
fondos conservan `F00`. La lista de producción completa, con tamaños y pesos, está en arte §2.

| Id | Recurso | Técnica | Estados o variantes | Prioridad |
|---|---|---|---|---|
| ART-A01 | Logo «Revientacajas» fileteado | SVG (Inkscape) | Color, una tinta, reducido; horizontal y apilado | MVP |
| ART-A02 | Icono de la aplicación (dial con bocallave) | SVG → PNG de 16 a 512 y `.ico` | | MVP |
| ART-U01 | Placa de latón (cabecera) | SVG ampliable por 9 zonas | | MVP |
| ART-U02 | Botones: latón (principal), esmalte (secundario), texto | Estilos + textura SVG | Reposo, encima, pulsado, foco, deshabilitado | MVP |
| ART-U03 | Interruptor de baquelita | SVG | Encendido, apagado, foco, deshabilitado | MVP |
| ART-U04 | Regulador (deslizador) | SVG | Valor, foco | MVP |
| ART-U05 | Dial | SVG | 2 a 6 posiciones | MVP |
| ART-U06 | Ruedas de combinación | SVG | 3 a 6 ruedas; alineada o no | MVP |
| ART-U07 | Pilotos | SVG | Apagado, verde, ámbar, rojo (con forma propia) | MVP |
| ART-U08 | Etiqueta de equipaje | SVG y estilos | | MVP |
| ART-U09 | Ficha del Escribano | Estilos + textura de papel | Conforme, rechazo, nota al margen | MVP |
| ART-U10 | Ventanilla de código | Estilos | Lectura, hueco editable, línea actual, error | MVP |
| ART-U11 | Lámina | Estilos | | MVP |
| ART-U12 | Iconos (unos 45) | SVG | 20 y 24 px | MVP |
| ART-D01 | Bandeja y casilleros por tipo | SVG generado | Sellado, con tapa, tapado (*shadowing*) | MVP |
| ART-D02 | Consigna (taquillas) | SVG generado | Ocupada, vacía, vaciándose | Alfa |
| ART-D03 | Llave patentada con chapa | SVG | | Alfa |
| ART-D04 | Pase de visita y pase de obra | SVG | | Alfa |
| ART-D05 | Sellos: Movido, Conforme, Simplificado | SVG | | MVP |
| ART-D06 | Cintas de tiempo e hilos de latón | SVG generado | | Alfa (cintas); 1.0 (hilos) |
| ART-D07 | Selector rotativo y rampas | SVG generado | | 1.0 |
| ART-D08 | Apartado de correos y telegrama | SVG | Some, None, Ok, Err | 1.0 |
| ART-D09 | Cinta de teletipo UTF-8 | SVG generado | | Alfa |
| ART-D10 | Estante extensible | SVG generado | Mudanza animada | Alfa |
| ART-D11 | Guardarropa | SVG generado | | 1.0 |
| ART-D12 | Insignias de gremio y molde | SVG | | 1.0 |
| ART-D13 | Cinta transportadora y navaja | SVG generado | | 1.0 |
| ART-D14 | Organigrama | SVG generado | | 1.0 |
| ART-D15 | Maqueta de ensayos | SVG | Verde, rojo | 1.0 |
| ART-P01 | El Jefe | 2D | Busto con 6 expresiones, cuerpo entero | MVP |
| ART-P02 | Reme | 2D | Busto con 6 expresiones | MVP |
| ART-P03 | El Tuerto y su carrito | 2D | Busto con 6 expresiones | MVP |
| ART-P04 | El Escribano | 2D (busto en el ventanuco) | Leyendo, aprobando, rechazando | MVP |
| ART-P05 | El Palanca | 2D | 6 expresiones | MVP (2 expresiones; canon K77); 6 en la 1.0 |
| ART-P06 | La inspectora Montero | 2D + cono de linterna | 6 expresiones | MVP (2 expresiones; canon K77); 6 en la 1.0 |
| ART-P07 | Jugador | 2D | 3 siluetas; pañuelo como variable de color (4 lisos al empezar, canon K12) | MVP |
| ART-P08 | Ferro | Render 3D → sprites | Andar de lado (8 fotogramas), señalar (4), celebrar (6) | MVP |
| ART-T01 | Puerta de la cámara del Banco Central | 3D render | Noche y día; 15 pestillos en capas | MVP |
| ART-T02 | Caja fuerte (frontal) | 3D render | Noche y día; apertura de 24 fotogramas | MVP |
| ART-T03 | Hucha y cámara de banco (frontales) | 3D render | Noche y día; apertura | MVP (la hucha); 1.0 (la cámara de banco) (canon K127) |
| ART-T04 | Cerradura de cristal en corte (ruedas, cerca, pestillo) | 3D render por capas | | MVP |
| ART-T05 | Fondos del plan del Jefe (19, con los ids `F00` a `F15`, `F06a`, `F06b`, `Fbanco` y `Fepi`; arte §2.9) | 3D render | Noche y día; dos capas de paralaje | MVP: F00, F01 y F02; F05 y el resto de las paradas 3 a 6, en la alfa; los demás, 1.0 (canon K77) |
| ART-T06 | Ciudad de Herrumbre (vista Ciudad) | 3D render axonométrico | Noche y día; máscaras de ventanas | 1.0 |
| ART-T07 | Estuche de terciopelo (en arte, `ART-I02`) | 3D render | | 1.0 |
| ART-T08 | Kit modular de ciudad (fachadas, farolas, tranvía, grúa) | `.blend` | | 1.0 |
| ART-T09 | Modelo de Ferro | `.blend` | | MVP |
| ART-T10 | Taller interactivo (cerradura de cristal en tiempo real) | glTF | | Exp. |
| ART-I01 | Insignias esmaltadas: un dibujo central por insignia; marco, metal y marca en el aro los pone el componente (canon K104) | SVG | Hierro, latón, plata, pan de oro; bloqueada, secreta, con progreso | MVP: 12; alfa: 40; 1.0: 118 (canon K47 y d.11) |

---

## 8. Dirección de audio

### 8.1 Concepto sonoro

**Mecánica de precisión en una ciudad que llueve.** Todo lo que el jugador toca suena a pieza de
metal bien ajustada: el dial hace tic, las ruedas hacen clic, la cerca hace clac. La música es
jazz negro de salón con color hispano (bandoneón, trompeta con sordina, contrabajo, escobillas,
piano, vibráfono) y **crece contigo**: cada rueda que alineas añade un instrumento. El fallo no
suena a castigo, suena a máquina de escribir que llega al final de la línea: hay que volver a
empezar la línea, nada más.

### 8.2 Ambientes por lugar

| Lugar | Capas de ambiente |
|---|---|
| Portada | Lluvia fina sobre chapa, tráfico lejano de tranvía, zumbido de farola |
| 0 Estación del Norte | Lluvia en la marquesina, silbato lejano, vapor |
| 1 Barrio de los Casilleros | Gotas en canalones, una radio lejana, perro a lo lejos |
| 2 Mercado de Pesos y Medidas | Murmullo apagado de puestos cerrados, toldos al viento, básculas |
| 3 Calle de los Oficios | Relojes de pared, lima sobre metal, máquina de coser |
| 4 Cocheras del Tranvía | Cables eléctricos zumbando, campanas, ruedas en curva |
| 5 El Puerto | Olas contra el muelle, gaviotas, sirena de niebla, cadenas |
| 6 El Archivo Municipal | Silencio de biblioteca, pasos, hojas, reloj |
| 7 La Jefatura | Máquinas de escribir, teléfono de baquelita, radio policial |
| 8 Casino Oriente | Ruleta, fichas, murmullo de sala, vasos |
| 9 El Ayuntamiento | Sellos de goma, ventanillas, pasos en mármol |
| 10 Gran Hotel Continental | Ascensor de reja, timbre de recepción, piano del salón |
| 11 Correos y Telégrafos | Morse, tubos neumáticos, clasificadoras |
| 12 Barrio de los Gremios | Fragua, yunque, fuelles |
| 13 La Torre del Reloj | Engranajes enormes, tictac grave, palomas |
| 14 La Maqueta | Almacén vacío, goteras, tiza |
| 15 La Conservera del Muelle | Cintas transportadoras, vapor, latas |
| ★ Banco Central | Silencio con presión, ventilación, latido del gran mecanismo |

### 8.3 Efectos de sonido

| Id | Evento | Sonido | Duración | Variaciones | Subtítulo |
|---|---|---|---|---|---|
| `ui_tecla` | Pulsar un botón | Tecla de baquelita | 40 ms | 4 | (sin subtítulo) |
| `ui_interruptor` | Interruptor | Palanca de interruptor | 80 ms | encender, apagar | [interruptor] |
| `ui_regulador` | Mover un deslizador | Muesca de mando de radio | 30 ms | 3 | (sin subtítulo) |
| `dial_trinquete` | Elegir opción | Tic del dial | 35 ms | 6, tono ±3 % | [tic del dial] |
| `rueda_alineada` | Acierto | Clic metálico grave con resonancia corta | 250 ms | 3 | [la rueda encaja] |
| `cerca_cae` | Última rueda | «Clac» grave | 300 ms | 1 | [clac] |
| `pestillo` | Apertura | Pestillo deslizando | 150 ms | 4 | [pestillos] |
| `puerta_abre` | Apertura | Bisagra pesada y aire | 1,2 s | por tipo de caja | [la puerta se abre] |
| `luz_dentro` | Apertura | Pad cálido de vibráfono | 1,5 s | 1 | (música) |
| `sello_conforme` | Compila | Sello de goma sobre papel | 200 ms | 2 | [sello: conforme] |
| `escribano_lee` | Compilando | Mecanismo de relojería y pluma (bucle corto) | bucle | 1 | [el Escribano lee] |
| `escribano_rechaza` | No compila / respuesta incorrecta | Carro de máquina de escribir y campanilla de fin de línea | 600 ms | 2 | [ding: no compila] |
| `nota_margen` | Aviso | Lápiz rápido | 250 ms | 2 | [nota al margen] |
| `alarma_suave` | Alarma general (tercer piloto) en una caja normal | Campanilla de recepción doble | 500 ms | 1 | [alarma] |
| `alarma_general` | Alarma general (tercer piloto) en la caja del distrito | Timbre eléctrico | 1,5 s | 1 (el ajuste «Alarma de la caja del distrito» lo cambia por la campanilla suave o lo deja solo visual) | [alarma general] |
| `linterna` | Pánico al ejecutar | Clic de linterna y pasos | 400 ms | 1 | [llega la inspectora] |
| `estetoscopio` | Pista | Latido amortiguado | 800 ms | 1 | [escuchas la cerradura] |
| `monedas` | Botín | Monedas cayendo en bolsa | 600 ms | 3 | [monedas] |
| `insignia` | Insignia conseguida | Pin sobre terciopelo y tres notas de trompeta con sordina | 1 s | metal según tipo | [insignia conseguida] |
| `ferro_pasos` | Ferro camina | Clic-clic de cuerda | bucle | 1 | (sin subtítulo) |
| `ficha_papel` | Aparece una ficha | Papel | 150 ms | 3 | (sin subtítulo) |
| `tranvia` | Viajar en el plano | Campana de tranvía | 700 ms | 1 | [tranvía] |
| `llave_oxidada` | Una llave pide repaso | Chirrido corto de óxido | 300 ms | 1 | [llave oxidada] |

### 8.4 Música

**Tema principal: «El golpe del siglo».** Construido sobre un motivo de cuatro notas que imita
una combinación (cuatro tics del dial). Cada distrito reharmoniza y reinstrumenta el mismo motivo,
de modo que la ciudad suena a una sola pieza.

| Lugar | Arreglo |
|---|---|
| Portada | Piano y contrabajo, trompeta con sordina presenta el motivo |
| 0 Estación | Piano solo |
| 1 Casilleros | Contrabajo en pizzicato y escobillas |
| 2 Mercado | Organillo en 3/4 |
| 3 Oficios | Marimba y percusión de taller |
| 4 Cocheras | Swing rítmico con clarinete |
| 5 Puerto | Bandoneón lento, metales graves |
| 6 Archivo | Cuarteto de cuerda en pizzicato |
| 7 Jefatura | Ostinato de contrabajo, caja con escobilla |
| 8 Casino | Bolero con trompeta con sordina |
| 9 Ayuntamiento | Marcha irónica con tuba |
| 10 Gran Hotel | Trío de jazz de salón |
| 11 Correos | Percusión en ritmo de morse y cuerdas |
| 12 Gremios | Percusión de forja |
| 13 Torre | Celesta sobre el tictac |
| 14 Maqueta | Vibráfono minimalista |
| 15 Conservera | Patrón mecánico en bucle |
| ★ Banco | Big band con todo el motivo |
| Giro final | El motivo, solo en piano, más lento |

**Sistema adaptativo por capas** (por distrito, cuatro pistas sincronizadas):

1. **Base** (contrabajo y percusión suave): suena siempre.
2. **Armonía** (piano o bandoneón): entra al empezar una caja.
3. **Melodía** (trompeta o clarinete): entra cuando la mitad de las ruedas están alineadas.
4. **Tutti**: solo en la apertura.

Al fallar, la capa de melodía baja durante 4 segundos. Al leer (el plan del Jefe, fichas,
explicaciones), toda la música baja 8 dB: **cuando se lee, la música se aparta**.

### 8.5 Mezcla y niveles (punto de partida)

| Bus | Referencia | Nota |
|---|---|---|
| Música | Mezcla normalizada en torno a −18 LUFS integrados | Baja 8 dB al leer |
| Ambiente | En torno a −24 LUFS | Bucles largos (más de 60 s) para que no se note la repetición |
| Efectos | Picos a −6 dBFS como máximo | |
| Interfaz | Picos a −12 dBFS como máximo | Discretos |

Son valores de partida para ajustar de oído; no hay un estándar único para juegos web.

### 8.6 Accesibilidad sonora

- **Ningún dato llega solo por sonido.** Todo sonido importante tiene su equivalente visual (piloto, ficha, texto).
- **Subtítulos de sonido** encendidos por defecto y desactivables (la columna «Subtítulo» de §8.3), en una banda visual discreta abajo a la izquierda (canon K62 y d.16).
- **Volúmenes separados:** general, música, ambiente, efectos e interfaz; por defecto, 80, 60, 50, 80 y 60 (canon K63).
- **Audio en mono** (para quien oye por un solo oído).
- **Modo calma:** sin alarmas sonoras (se sustituyen por la campanilla suave) y sin música de tensión.
- **Campanilla suave** para la alarma general en las cajas normales; en la caja del distrito, el timbre, que el ajuste «Alarma de la caja del distrito» cambia por la campanilla suave o deja solo visual (canon d.14).
- **Sin frecuencias agudas penetrantes** en las alarmas (nada de pitidos continuos por encima de 4 kHz).
- **Silenciar al perder el foco** de la ventana (activado por defecto).

### 8.7 Fuentes de audio con licencia

| Fuente | Licencia | Uso recomendado | Estado |
|---|---|---|---|
| **Kenney** (packs *Interface Sounds*, *UI Audio*, *Casino Audio*, *Impact Sounds*) | CC0: uso comercial sin atribución | Clics de interfaz, fichas de casino, impactos | [verificado en kenney.nl] |
| **Sonniss #GameAudioGDC** (archivo de paquetes gratuitos) | Licencia propia: libre de derechos, uso comercial, sin atribución; **no** se pueden revender los sonidos sueltos ni usarlos para entrenar IA. La versión 2.0 de la licencia está vigente desde el 27 de agosto de 2026 | Ambientes, foley de metal, mecanismos | [verificado según la página de Sonniss y resúmenes; leer la licencia completa antes de usar] |
| **Freesound** | Cada sonido tiene la suya: CC0, CC BY (con atribución) o CC BY-NC (no comercial) | Solo CC0 y CC BY, con registro de créditos. **Evitar CC BY-NC** para no cerrar puertas | [verificado a través de guías de terceros; confirmar en freesound.org] |
| **Grabación propia** | Del proyecto | El dial real de un candado de combinación, llaves, una máquina de escribir, un timbre de recepción, un sello de goma. Es lo que hará que el juego suene distinto | Recomendado |
| **Síntesis propia** (Surge XT, LMMS, sfxr) | Herramientas libres; lo que generas es tuyo | Pilotos, pads, campanillas | [sin verificar las licencias de las herramientas en esta sesión] |
| **Música** | Composición propia o encargo | La música por capas necesita pistas separadas (*stems*), que casi nunca dan las bibliotecas gratuitas | Recomendado |
| BBC Sound Effects | Licencia RemArc, de uso no comercial y personal | **Evitar** en un juego publicado salvo que se confirme que se permite | [sin verificar en esta sesión] |

Todo recurso de terceros se apunta en un registro de créditos (archivo, autor, licencia, enlace),
aunque la licencia no lo exija.

---

## 9. Voz y tono del texto

### 9.1 Tres registros

| Registro | Dónde | Cómo suena | Ejemplo |
|---|---|---|---|
| **Interfaz** | Botones, menús, ajustes, errores del sistema, confirmaciones | Llano, exacto, voz activa, sin jerga del hampa | «Volver al plano» |
| **Personajes** | Diálogos, el plan del Jefe, comentarios | Sabor de cine negro con humor; jerga escasa y comprensible | «Una caja no se fuerza: se entiende.» |
| **Didáctico** | Explicaciones, fichas del Escribano, Cuaderno, láminas | Término real + metáfora + ejemplo mínimo; definiciones en la primera aparición | «Mover (en Rust, *move*) es entregar la llave: `let s2 = s1;`» |

### 9.2 Reglas

1. **Tuteo** en todo el juego. **Solo el Escribano habla de usted**: es su firma.
2. **Construcciones neutras** para el jugador («Te esperan en el Puerto», «Has abierto la caja»), salvo que elija trato femenino o masculino en «Cómo te nombra el juego» (canon b.1 y d.14). Los títulos y las insignias también tienen forma neutra (canon K102).
3. **Frases cortas.** Una idea por frase. Párrafos de tres o cuatro líneas como mucho.
4. **El botón dice lo que hace**, y la acción conserva su nombre en todo el flujo: si el botón dice «Probar combinación», el resultado habla de la combinación probada, no de algo «Enviado». Los verbos canónicos de cada botón están en el canon (b.9).
5. **Los errores dicen qué ha pasado, por qué y cómo arreglarlo.** No se disculpan ni son vagos.
6. **Fallar se nombra sin dramatismo.** «Esta vez no» en lugar de «¡Fallaste!».
7. **Nunca se llama fácil a algo.** Para quien empieza, «es fácil» significa «si no lo entiendes, el problema eres tú».
8. **Cada término técnico se define la primera vez** y tiene entrada en el glosario (etiqueta de equipaje al pasar el ratón).
9. **El código de los ejemplos usa nombres en español sin tildes ni ñ** (`botin`, `cajon`, `llave`), como el juego actual. Los textos entre comillas sí llevan tildes y ñ (y son la excusa perfecta para enseñar UTF-8).
10. **Sin relleno.** Ni «¡Genial!» antes de cada frase ni «Ahora vamos a…».

### 9.3 Glosario de términos

La traducción española del Libro mantiene en inglés *ownership*, *slice*, *struct*, *enum*,
*trait*, *lifetime*, *closure* y *smart pointer*, y traduce «referencias y préstamos» e
«iteradores» [verificado en la tabla de contenidos de book.rustlang-es.org]. El juego sigue esa
convención para que el jugador reconozca los términos cuando lea el Libro o busque ayuda.

| Término técnico | En el juego (metáfora) | Cómo se escribe en la interfaz | Definición de una línea |
|---|---|---|---|
| *ownership* | la llave patentada | *ownership* (propiedad) | Cada valor tiene un único dueño. |
| *move* | entregar la llave | mover | Pasar la propiedad de un valor a otra variable. |
| *borrow* / referencia | pase de visita, pase de obra | préstamo, referencia | Usar un valor sin quedártelo. |
| *borrow checker* | el Escribano revisando pases | comprobador de préstamos | La parte del compilador que vigila los préstamos. |
| `Copy` | fotocopia | copiar | Tipos que Rust duplica al asignarlos porque copiarlos tal cual es seguro; no depende del tamaño (canon K83). |
| `clone()` | encargar una taquilla gemela | clonar | Copia explícita del contenido en otra taquilla, con su propia llave y su coste (canon K84). |
| *drop* | vaciar la taquilla | liberar | Devolver la memoria al terminar el ámbito del dueño. |
| *stack* | el mostrador con bandejas | pila | Memoria para valores de tamaño conocido al compilar. |
| *heap* | la consigna | montículo (*heap*) | Memoria para valores de tamaño variable. |
| *slice* | ventanilla de un tramo | *slice* | Vista prestada de una parte de una colección. |
| *struct* | formulario y ficha | *struct* | Un tipo que agrupa campos con nombre. |
| *enum* | selector rotativo | *enum* | Un tipo que es una opción entre varias. |
| *pattern matching* | rampas clasificadoras | `match` | Elegir qué hacer según la forma del valor. |
| *trait* | insignia de gremio | *trait* | Lo que un tipo promete saber hacer. |
| *generics* | molde ajustable | genéricos | Código que sirve para muchos tipos. |
| *lifetime* | cinta de tiempo | *lifetime* (tiempo de vida) | La parte del código en la que una referencia es válida. |
| *closure* | navaja con bolsillo | *closure* | Función sin nombre que se lleva cosas de su entorno. |
| *iterator* | cinta transportadora | iterador | Recorrer elementos de uno en uno, encadenando pasos. |
| *panic* | la inspectora y su linterna | pánico | El programa se detiene al ejecutar por un fallo. |
| *crate* | el Ayuntamiento entero (el edificio; dentro, el organigrama de departamentos) | *crate* | Un paquete de código de Rust: un programa (con puerta a la calle, `main`) o una biblioteca. [usuario rev. 1.4, canon K132] |
| *compiler error* | ficha del Escribano | error del compilador | Rust se niega a crear el programa y explica por qué. |
| *warning* | nota al margen | aviso | Rust crea el programa, pero te señala algo mejorable. |

El ajuste «Mostrar términos en inglés» quita o pone los paréntesis con el término original. La
metáfora del pánico es la inspectora y su linterna; «alarma general» es solo el tercer piloto de la
cerradura, porque fallar en el juego no es un pánico (canon K85). La tabla completa del juego está
en el canon (b.6).

### 9.4 Ejemplos

#### Botones

La lista completa y canónica está en el canon (b.9); estos son los ejemplos de la voz.

| Acción | Texto | Evitar |
|---|---|---|
| Confirmar una respuesta de opción | Probar combinación | Comprobar respuesta, Enviar, Aceptar, OK |
| Comprobar código escrito (escritorio) | Compilar y probar | Ejecutar, Run |
| Pedir ayuda al Tuerto | Pedir pista al Tuerto | Ayuda, Pista |
| Abrir la lámina del reto, también después de fallar | Ver la lámina paso a paso | Ver por qué, Ver la animación, Más información |
| Repetir la rueda (solo si era la última de la caja) | Volver a intentarlo | Reintentar |
| Pasar al siguiente reto | Siguiente rueda | Siguiente cerradura, Siguiente caja, Continuar |
| Lanzar la apertura | Girar la manivela | Abrir |
| Salir al plano | Volver al plano (sin confirmación: la caja te espera como la dejaste) | Guardar y volver al plano, Guardar y salir, Salir |
| Seguir la partida | Seguir el golpe | Continuar, Jugar |
| Borrar datos | Borrar mi progreso | Restablecer |
| Cancelar un borrado | Mantener mi progreso | Cancelar (ambiguo junto a «Borrar») |
| Saltar la apertura | Saltar la animación | Skip |

#### Errores del sistema

| Situación | Texto |
|---|---|
| No se puede guardar | **No se ha podido guardar tu progreso.** El navegador no permite guardar datos en esta ventana (pasa en modo incógnito). Abre el juego en una ventana normal o usa «Exportar progreso» para llevarte una copia. |
| Partida guardada dañada | **Tu partida guardada no se puede leer.** Puede que el archivo se cortara al guardar. Hemos recuperado la última copia buena, del jueves a las 22:40. Si prefieres empezar de cero, ve a Ajustes. |
| Compilar en la versión web | **En la versión web no se compila código.** Compilar código de otras personas en nuestro servidor sería un riesgo de seguridad. Para escribir y compilar tu cerradura, instala la versión de escritorio. Mientras tanto, puedes resolver este reto montando las piezas. |
| No se encuentra Rust en el equipo (escritorio) | **No encontramos Rust en este equipo.** Para compilar hace falta instalarlo con rustup. Sigue los pasos de «Preparar el taller» y vuelve aquí: tu código se queda guardado. |
| El código tarda demasiado (escritorio) | **Tu programa ha pasado del límite de {segundos} segundos y lo hemos parado.** Suele pasar con un `loop` que nunca llega a `break`. Revisa la condición de salida de tus bucles. (El número es el límite real del taller, que fija la arquitectura y se calibra en el *spike* S2; canon K42 y d.17.) |
| Respuesta vacía | Escribe algo en el hueco antes de probar. Si no sabes por dónde empezar, pide pista al Tuerto o pulsa «No lo sé todavía». |

#### Fallos en un reto (registro didáctico)

> **Esta vez no.** La línea 6 usa `botin`, pero en la línea 5 entregaste su llave a `guardar`.
> Desde ese momento, `botin` no puede abrir la taquilla.
> Para seguir usándolo, préstalo (`guardar(&botin)`) o encarga una taquilla gemela (`botin.clone()`).

> **Esta vez no.** Este código sí compila. Imprime `5`, no `6`: la línea 3 crea una variable
> nueva con el mismo nombre (*shadowing*) dentro del bloque, y al cerrar la llave `}` vuelve a
> verse la de fuera.

#### Insignias (logros)

Ejemplos del catálogo canónico, que es el de `sistemas-de-juego.md` §6 (118 insignias, con su
identificador y condición exacta; canon d.11 y K47). Los nombres, metales y condiciones de abajo son
los de ese catálogo; el texto de ambiente es de esta sección.

| Id | Insignia | Metal | Condición (se muestra tal cual) | Texto de ambiente |
|---|---|---|---|---|
| `primer_clac` | Primer clac | Hierro | Abre tu primera caja. | Todos empezamos por la taquilla de la estación. [usuario FP12, K103] |
| `manos_limpias` | Manos limpias | Plata | Abre una caja sin pedir ninguna pista. | Ni estetoscopio ni chuleta. |
| `lector_de_letra_pequena` | Letra pequeña (forma neutra, canon K102) | Latón | Lee 10 mensajes originales de `rustc` completos. | El Escribano te saluda con la cabeza. |
| `una_llave_un_dueno` | Una llave, un dueño | Latón | Termina El Puerto. | Ya sabes quién tiene cada llave. |
| `pase_de_visita` | Pase de visita | Latón | Termina el Archivo Municipal. | Mirar sin tocar también es un oficio. |
| `nada_en_el_apartado` | Nada en el apartado | Hierro | Acierta sin pistas 5 ruedas distintas que piden manejar un `None` sin `unwrap()`. | La inspectora no tuvo que venir. |
| `doble_comprobacion` | Doble comprobación | Plata | Escribe (o monta, en la web) 10 pruebas que pasen en La Maqueta. | Montero toma nota. |
| `sin_oxido` | Sin óxido | Plata | Deja tu llavero sin ninguna llave oxidada, con al menos 30 llaves talladas. | Brillan como el primer día. |
| `desastre_arreglado` | Desastre arreglado | Latón | Arregla 5 desastres del Palanca. | El Palanca no te lo agradece. Todavía. |
| `noche_sin_alarmas` | Noche sin alarmas | Plata | Termina un distrito sin que salte ninguna alarma en sus cajas. | Ni un ruido. |
| `leer_el_plano` | Leer el plano | Pan de oro (secreta) | Encuentra las 6 pistas del giro antes del final. | Lo sabías. |
| `la_siguiente_caja` | La siguiente caja | Pan de oro | Escribe y compila tu propia cerradura en el reto final (escritorio). | Herrumbre ya tiene quien escriba sus cerraduras. |

«Sin óxido» pedía antes siete días seguidos sin óxido, que es una racha encubierta: vale la
condición de sistemas (canon K44).

Las insignias bloqueadas muestran su condición (sin sorpresas), salvo las secretas, que muestran
solo «Insignia secreta: sigue jugando».

#### Pistas del Tuerto (escalera)

| Pista | Botón | Texto de ejemplo |
|---|---|---|
| 1 | Usar el estetoscopio | Escucha: esta cerradura va de **préstamos**. Mira qué pases hay vivos en la línea 4. |
| 2 | Mirar con rayos X | (Resalta las líneas 4 y 6 y abre la lámina parada justo antes de la línea conflictiva.) |
| 3 | Ver la chuleta | Un caso parecido resuelto: aquí `primero` se usa **antes** del `push`, y compila. |
| Aparte | Poner el silenciador | Con esto puesto, si fallas, no se enciende el piloto. Se gasta al probar, aciertes o no. Y la rueda vuelve, ¿eh? Con otro código. [usuario FP13, regla 3] |

Siempre en orden, sin eliminar opciones y sin dar la solución. Lo que cuestan sale del botín de la
rueda y la interfaz lo dice en monedas: «El Tuerto se queda 10 de las 40 monedas de esta rueda (la
cuarta parte)» (canon d.5, K31 y K33).

#### Estados vacíos

| Pantalla | Texto |
|---|---|
| Insignias, al empezar | Aún no tienes insignias. La primera se gana al abrir tu primera caja, en la Estación del Norte. [Ir a la Estación del Norte] |
| Cuaderno, al empezar | Tu cuaderno está en blanco. Cada concepto que aprendas se apuntará aquí solo, con su ejemplo. |
| Llavero, al empezar | Tus llaves están todavía en bruto. Cada concepto que practiques irá tallando la suya. |
| Repaso, sin llaves pendientes | **Noche libre.** Todas tus llaves brillan. Vuelve mañana o sigue el golpe. |

#### Confirmaciones y avisos breves

| Situación | Texto |
|---|---|
| Borrar progreso (P27-1) | **¿Borrar esta partida?** Pasará a «Partidas borradas» y podrás recuperarla durante 30 días. Después se borrará para siempre. [Borrar mi progreso] [Mantener mi progreso]. «No se puede deshacer» queda solo para vaciar las partidas borradas (canon K101) |
| Salir en mitad de una caja | Sin confirmación: se sale y la caja te espera como la dejaste, porque se guarda tras cada rueda (canon K46 y K56). Solo si hay una combinación elegida y sin probar (P27-2): **¿Salir sin probar tu combinación?** Tu combinación no se guardará. Las ruedas que ya alineaste se quedan como están. [Salir sin probar] [Seguir en la caja] |
| Aviso breve: insignia | Insignia conseguida: Manos limpias |
| Aviso breve: ajustes restablecidos | Sección restablecida. [Deshacer] (no hay botón de guardar: todo se guarda solo) |
| Aviso breve: llave oxidada | Tu llave de «Préstamos» tiene óxido. Un repaso de 2 minutos la deja como nueva. [Repasar esta llave] |

### 9.5 Palabras que no usamos

| En lugar de | Usamos |
|---|---|
| ¡Ups!, ¡Oops! | Nada. Se va directo a lo que ha pasado. |
| Algo salió mal | Lo que ha pasado, en concreto. |
| Simplemente, solo tienes que, es fácil, obviamente, trivial | Se quita. |
| Error fatal | No se ha podido… |
| Usuario | Tú. |
| Enviar, Submit, OK | El verbo exacto de la acción. |
| Haz clic aquí | El nombre del destino como texto del enlace. |
| ¡Fallaste! | Esta vez no. |
| Incorrecto (a secas) | Qué es lo que no encaja y por qué. |

### 9.6 Convenciones del español

- Signos de apertura siempre: ¿…? y ¡…!
- Títulos en minúscula de frase («Plano de Herrumbre», no «Plano De Herrumbre»).
- Comillas angulares « » para citas y diálogos; dentro de ellas, comillas inglesas “ ”.
- Números: de cuatro cifras sin separador (1200 monedas); de cinco o más con espacio fino (12 500 monedas).
- Decimales: coma en la prosa (3,5 segundos). En el código, punto (`3.5`), y se avisa una vez: «En Rust los decimales se escriben con punto».
- Ordinales con punto y voladita: 1.º, 2.ª.
- Raya para incisos en textos largos; en la interfaz, los diálogos van en bocadillo con el nombre del personaje, sin raya.
- Las mayúsculas sostenidas solo en la placa del fabricante de cada caja (y en el código, si el código lo pide: `const DINERO_INICIAL`).

---

## 10. Riesgos, decisiones abiertas y qué se ha verificado

### 10.1 Riesgos

| Riesgo | Mitigación |
|---|---|
| El esmalte verde cansa en sesiones largas | El modo día existe desde el principio; la `pizarra` del código es más neutra; se prueba en sesiones de juego del usuario de 30 minutos (plan 7.6.8) [usuario FP9]. |
| El fileteado se desborda y se vuelve recargado | Solo en tres sitios (§4.7). Revisión de arte con la regla «quitar un accesorio antes de salir». |
| Las metáforas enseñan algo falso | Reglas de §6.1, sello «Simplificado», código de las láminas compilado en las pruebas, contraste con Aquascope. |
| El 3D retrasa el proyecto | Todo el 3D es pre-renderizado y sustituible por ilustración plana; el MVP solo necesita ART-T01, ART-T02, ART-T04, ART-T09 y tres fondos (F00, F01 y F02; canon K77). |
| La música por capas es cara | El MVP puede usar una pista por distrito y añadir capas en la 1.0. |
| Herrumbre suena demasiado a juego de palabras | Se usa con naturalidad: es un nombre de ciudad creíble en español; el guiño se explica una sola vez (Reme, primera noche). |
| El usted del Escribano choca con el tuteo | Es intencionado y corto; si tus sesiones de juego o, tras publicar, los datos de uso muestran confusión, se pasa a tuteo formal [usuario FP9]. |

### 10.2 Decisiones abiertas (para otras secciones)

Las cuatro que esta sección dejaba a otras ya están cerradas (canon K78):

- Motor y tecnología: web y escritorio con el mismo código (Svelte, núcleo Rust en WASM y Tauri;
  `arquitectura-decision.md`). El dial es SVG en los dos, sobre una capa 3D sin dial (arte §3.15).
  Los tokens de §4.10 sirven para los dos.
- Mecánica exacta de alarmas, botín y precios del Tuerto: `sistemas-de-juego.md` §3 (canon d.3 a
  d.6).
- Corte fino de retos por distrito: `pedagogia-temario.md` §3 (canon c.1 y c.2).
- Sistema de repaso espaciado detrás de las llaves oxidadas: `sistemas-de-juego.md` §4.7 y
  apéndice A (canon d.8).

### 10.3 Qué se ha verificado en esta sesión

| Dato | Cómo | Resultado |
|---|---|---|
| Blender instalado | `blender --version` en la ruta indicada | 5.2.3 LTS, compilado el 22-10-2026 |
| Render por lotes con EEVEE | Guion `vitrina_esmaltada_prueba.py` en modo noche y día | Funciona (`BLENDER_EEVEE`, AgX); imágenes en `muestras/` |
| `rustc` | `rustc --version` | 1.100.0 (2026-11-09) |
| Mensajes de error de las láminas (E0382, E0502, E0004, E0597) y el pánico de UTF-8 | Compilados y ejecutados con edición 2024 | Copiados literalmente en §6.3 |
| Besley, Archivo, Recursive, Atkinson Hyperlegible Next | `METADATA.pb` en `github.com/google/fonts` | OFL; diseñadores y rangos de ejes anotados en §4.2 |
| Big Shoulders Stencil, IBM Plex Sans y Mono, Gloock, Nunito, Courier Prime, Bagel Fat One, Saira Stencil One | Existencia en `google/fonts` | Existen (solo para las direcciones descartadas) |
| Contrastes y simulación de daltonismo | Script de Python con la fórmula de las WCAG 2.x y matrices de Machado (2009) | Tablas de §4.1 |
| Títulos de la traducción española del Libro | Tabla de contenidos de book.rustlang-es.org | Mantiene *ownership*, *slice*, *trait*, *lifetime*, *closure* |
| Ferris | rustacean.net | CC0 (dominio público) |
| Fileteado porteño | Página de la UNESCO | Inscrito en 2015 |
| Kenney (audio) | Páginas de los packs | CC0 |
| Sonniss #GameAudioGDC | Página de Sonniss y resúmenes | Libre de derechos, sin atribución, sin reventa ni entrenamiento de IA; licencia 2.0 desde el 27-08-2026 |
| Aquascope | Repositorio en GitHub | Existe, licencia MIT, Cognitive Engineering Lab |
| Aspecto real de los tokens | Muestra HTML abierta en el navegador integrado a 1440 × 900, modos noche y día | Paleta, relieve, láminas y selección revisados; dos correcciones (placas de día y selección). Las fuentes web no cargaron en la vista previa (sin red), así que **la tipografía no se pudo revisar en pantalla**: pendiente |

**Sin verificar** (confirmar antes de usar): la característica OpenType exacta del cero con punto
en Recursive; el contenido actual de la edición del Libro de la Universidad Brown y de RustViz;
las licencias de Surge XT, LMMS y sfxr; la licencia de BBC Sound Effects; la letra exacta de la
licencia de Freesound (se consultaron guías de terceros, no freesound.org).

### 10.4 Fuentes consultadas

- Repositorio de Google Fonts: <https://github.com/google/fonts> (carpetas `ofl/besley`, `ofl/archivo`, `ofl/recursive`, `ofl/atkinsonhyperlegiblenext`)
- Recursive: <https://github.com/arrowtype/recursive>
- El Libro de Rust en español: <https://book.rustlang-es.org>
- Ferris: <https://rustacean.net>
- Aquascope: <https://github.com/cognitive-engineering-lab/aquascope>
- UNESCO, fileteado porteño: <https://ich.unesco.org/en/RL/filete-porteno-in-buenos-aires-a-traditional-painting-technique-01069>
- Kenney, Interface Sounds: <https://kenney.nl/assets/interface-sounds> y Casino Audio: <https://kenney.nl/assets/casino-audio>
- Sonniss #GameAudioGDC: <https://sonniss.com/gameaudiogdc/> y <https://gdc.sonniss.com/>
