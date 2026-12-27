# Guion de accesibilidad

Lo que hay que probar a mano antes de publicar una versión. Las pruebas automáticas ya miran los colores, los nombres de
los botones y que nada se salga de la pantalla. No pueden saber si el juego **se entiende** al oírlo, ni si apetece
jugarlo sin ratón. Para eso está este guion.

No hace falta haber usado nunca un lector de pantalla. Cada parte se puede hacer otro día.

| Parte | Con qué |
|---|---|
| [1. Solo con el teclado](#1-solo-con-el-teclado) | Un navegador |
| [2. Con NVDA](#2-con-nvda) | Firefox y, después, Chrome |
| [3. Con Narrador](#3-con-narrador) | Edge y la app de escritorio |
| [4. Zoom y texto grande](#4-zoom-y-texto-grande) | Un navegador |
| [5. Colores](#5-colores) | Edge y los ajustes de Windows |
| [6. Movimiento](#6-movimiento) | Un navegador y los ajustes de Windows |
| [7. Oído, lectura y puntería](#7-oído-lectura-y-puntería) | Un navegador |

## Antes de empezar

1. Abre el juego: `npm run dev` en la carpeta `app/`, y la dirección `http://localhost:5173`.
2. Empieza una **partida nueva**, llamada «Prueba». El prólogo tiene casi todo lo que hay que mirar.
3. Copia al final la tabla de [resultados](#resultados) y ve rellenándola.

**Cómo se marca.** Una casilla se marca si pasa lo que dice. Si no, se deja vacía y se apunta la pantalla, qué hiciste y qué
pasó. Los textos entre comillas («Seguir en la caja») son los de la pantalla. Si alguno ha cambiado y se entiende igual,
no es un fallo: corrige el guion.

**Cómo de grave es:**

| Nivel | Cuándo |
|---|---|
| **G1** | No se puede seguir jugando con el teclado o con el lector. No se publica nada hasta arreglarlo |
| **G2** | Se puede, pero dando un rodeo, o se entiende mal |
| **G3** | Molesta, pero se entiende |
| **G4** | Una idea para mejorar |

---

## 1. Solo con el teclado

Aparta el ratón. Estas son las teclas:

| Tecla | Qué hace |
|---|---|
| `Tab` y `Mayús + Tab` | Ir a lo siguiente y a lo anterior |
| `Intro` | Pulsar un enlace o un botón |
| `Espacio` | Pulsar un botón o marcar una casilla |
| `←` `→` `↑` `↓` | Moverse dentro de un grupo de opciones |
| `Escape` | Cerrar lo que está abierto |

**En todas las pantallas, siempre:**

- [ ] Se ve dónde estás: lo que tiene el foco lleva un cerco de latón, separado del borde.
- [ ] El cerco no queda tapado por nada, tampoco al bajar por la página.
- [ ] El orden es el de la lectura: de arriba abajo y de izquierda a derecha.
- [ ] Nunca te quedas sin poder salir de un sitio con `Tab` o con `Escape`.

### Portada

- [ ] Lo primero que aparece al pulsar `Tab` es «Saltar al contenido».
- [ ] Después pasas por «Noche o día», donde se cambia con las flechas, y por el menú, con «Empezar el golpe» el primero.

### «Antes de subir al tren»

- [ ] Se rellena entera: el nombre, los grupos de opciones con las flechas, y las listas de «¿Cómo lees mejor?».
- [ ] Cada grupo es una sola parada de `Tab`, no una por opción.
- [ ] «Subir al tren» empieza la partida.

### La escena

- [ ] Se abre con el foco dentro. «Siguiente» y «Saltar la escena» funcionan con `Intro`.
- [ ] Con `Tab` no se llega a lo que hay detrás.

### «El plan del Jefe»

- [ ] `→` y `←` pasan de página. También «Anterior» y «Siguiente».
- [ ] Al llegar con `Tab` a una palabra subrayada, como «compilar», sale lo que significa. `Escape` lo quita y no te mueve de
  sitio.
- [ ] En la lámina, con el foco en «Paso adelante», `→` avanza, `←` retrocede, y con `Inicio` y `Fin` se va a los extremos. No
  cambia la página del plan.
- [ ] «Ampliar la lámina» la abre a pantalla completa. Hay que entrar en ella con `Tab` para que respondan las flechas.
- [ ] `Escape` o «Volver al plan» la cierran, y el foco vuelve a «Ampliar la lámina».

### «La taquilla de la estación»

- [ ] Se llega a «Rueda 1 de 3» y se pone la cifra con `↑` y `↓`, o escribiéndola, que pasa sola a la rueda siguiente.
- [ ] «Probar combinación» contesta sin que haya que buscar la respuesta.

### Una rueda

- [ ] El segundo enlace es «Saltar a tu respuesta» y lleva a la pregunta.
- [ ] El orden es: código, opciones, «Tu seguridad (opcional)», «Probar combinación», «No lo sé todavía» y «Pedir pista al
  Jefe» (en los distritos, «al Tuerto»).
- [ ] `1` a `6` eligen la opción, e `Intro` prueba.
- [ ] Si pruebas sin elegir, sale el aviso y el foco va a la primera opción.
- [ ] `P` abre las pistas y lleva el foco a «Pistas». «Cerrar las pistas» lo devuelve al botón.
- [ ] `N` lleva a «Vamos a mirarlo».
- [ ] `S` cambia la seguridad, `L` abre la lámina y `C`, el Cuaderno. `Escape` cierra el Cuaderno y vuelve a la rueda.
- [ ] Al fallar, el foco va a «Esta vez no». Bajando con `Tab` se llega a «Siguiente rueda».
- [ ] Al pasar de rueda, el foco queda en la pregunta nueva, no al principio de la página.
- [ ] Con la caja a medias, si vas a salir con algo elegido, te pregunta «¿Salir sin probar tu combinación?».

### Los demás tipos de reto

Salen en los distritos. Para verlos sin jugar hasta allí, `http://localhost:5173/dev/reto/` y su número.

- [ ] **Escribir la salida** (`R05.6`): `Intro` añade una línea y `Ctrl + Intro` prueba. Con `Tab` se sale del campo.
- [ ] **Rellenar huecos y ordenar líneas**: se resuelven sin arrastrar nada.
- [ ] **Escribir código**: `Escape` y luego `Tab` sacan del editor. Lo pone debajo.
- [ ] **Minijuegos** (`http://localhost:5173/dev/minijuego`): `Espacio` coge la pieza, las flechas la mueven, `Intro` la
  suelta y `Escape` la devuelve. Los cuatro se terminan así.

### La pausa y los atajos

- [ ] `Escape` abre «Pausa» con el foco en «Seguir en la caja». Otro `Escape` la cierra y te deja donde estabas.
- [ ] `?` o `F1` abren «Atajos de teclado».
- [ ] Si apagas «Atajos de una tecla», las letras dejan de hacer cosas. `Escape`, `Intro`, las flechas y `F1` siguen.
- [ ] En «Cambiar los atajos» se elige otra tecla y funciona. Si ya la usa otro, lo dice y deja intercambiarlas.
- [ ] Mientras escribes en un campo, las letras escriben y no hacen de atajo.

### La apertura

- [ ] «Girar la manivela» abre la caja, y cualquier tecla salta la animación.
- [ ] Al acabar se ve «Caja abierta» y se puede seguir sin buscar el foco.

### Las demás pantallas

- [ ] **Plano**: se llega a cada parada, y `V` cambia entre el plano y la ciudad.
- [ ] **Llavero** e **Insignias**: se recorren, y cada pieza se abre con `Intro`. En el llavero, `T` cambia a la tabla.
- [ ] **Cuaderno**: `/` lleva a «Buscar en el cuaderno».
- [ ] **Mercado** y **La trastienda**: se compra, se devuelve y se pone algo sin ratón.
- [ ] **Ajustes**: se recorren las diez secciones. Los deslizadores se mueven con las flechas.
- [ ] **Partidas** («¿Quién juega?»): se crea otra, se cambia, se borra y se recupera.

---

## 2. Con NVDA

NVDA lee la pantalla en voz alta. Es gratis y se baja de su página oficial, `nvaccess.org`. Se puede usar sin instalar,
con la opción de la copia temporal. Haz esta parte entera con **Firefox**, y después repite «La rueda» con **Chrome**.

### Lo que hay que saber antes

La **tecla NVDA** es `Insert`. En lo que sigue, `NVDA + Q` es pulsar las dos a la vez.

| Tecla | Qué hace |
|---|---|
| `Ctrl` | Callarlo |
| `NVDA + Q` | Cerrarlo |
| `↓` y `↑` | Leer lo siguiente y lo anterior |
| `H` | Ir al siguiente título |
| `D` | Ir a la siguiente zona de la página |
| `Tab` | Ir al siguiente botón, enlace o campo |
| `NVDA + F7` | Ver la lista de títulos, enlaces y zonas |
| `NVDA + P` | Cambiar cuánta puntuación dice: hasta «todo» para leer código |
| `NVDA + Espacio` | Cambiar entre leer la página y mandar las teclas al juego |

**Tiene dos modos, y es lo que más confunde.** Al llegar a una página está en *modo exploración*: `H` salta de título y el
juego no se entera de que la has pulsado. Al entrar en un campo o en unas opciones pasa solo al *modo foco*, y entonces las
letras llegan al juego. Cada cambio suena distinto. Por eso los atajos de una letra (`P`, `N`, `L`…) solo
funcionan en modo foco. **No es un fallo**: todo lo que hacen tiene también su botón.

**Un truco:** en el menú de NVDA (`NVDA + N`), «Herramientas», «Visor de voz» abre una ventana con todo lo que dice, por
escrito. Sirve para copiarlo en los apuntes.

### Portada y «Antes de subir al tren»

- [ ] Al abrir se oye «Revientacajas». Con `H` se llega al título.
- [ ] Cada enlace del menú se entiende sin ver lo de alrededor.
- [ ] El campo se anuncia con su pregunta: «¿Cómo te llaman en Herrumbre?».
- [ ] En cada grupo se oye la pregunta, la opción, si está marcada y cuál es de cuántas («1 de 3»).
- [ ] «Consejos si usas lector de pantalla» se abre y explica lo de la puntuación. Hazle caso: `NVDA + P` hasta «todo».

### La escena y el plan

- [ ] Al salir la escena se oye que es un diálogo y su título.
- [ ] Con «Siguiente» se lee lo nuevo, con el nombre de quien habla, y no se repite lo anterior.
- [ ] Al cambiar de pantalla se oye cuál es: «El plan del Jefe. Estación del Norte».
- [ ] Al llegar a una palabra subrayada se oye también lo que significa.
- [ ] En el código se oye cada línea por separado, con sus comillas, llaves y puntos y comas.
- [ ] Se sabe en qué línea estás. El código es una lista: ¿lo dice de una forma que ayude o que estorbe? Apúntalo, que es una
  duda abierta.

### Una lámina

- [ ] Se anuncia como «Lámina: …», con su título.
- [ ] Con «Paso adelante» se oye el paso nuevo: «Paso 2 de 5. Línea 2: …». **Una sola vez.**
- [ ] Cierra los ojos y avanza hasta el final. ¿Has entendido qué ha cambiado en cada paso?
- [ ] «Ver como tabla» da una tabla con títulos de columna, y dice lo mismo que el dibujo.
- [ ] «Descripción exacta del paso» cuenta todo lo que hay dibujado.
- [ ] Un dibujo que solo adorna no se lee.

### La taquilla

- [ ] Cada rueda se anuncia como «Rueda 1 de 3» y dice su cifra al cambiarla.
- [ ] Al probar se oye qué ha pasado con cada cifra, y cuántos intentos quedan.

### La rueda

- [ ] Al llegar se oye qué caja y qué rueda es, y se puede ir a la pregunta sin pasar por todo lo de arriba.
- [ ] Las opciones que son código se entienden. Si dos suenan igual, apúntalo: es grave.
- [ ] Prueba **sin elegir nada**: se oye «Elige una de las salidas antes de probar…» al momento, y sigues en las opciones.
- [ ] **Falla** a propósito: «Esta vez no. Ha saltado la alarma. Alarmas: 1 de 3.»
- [ ] Bajando se leen, en orden, «La respuesta», «Por qué» y «Por qué tentaba tu opción». Se distingue la tuya de la buena.
- [ ] «Siguiente rueda»: se oye «Rueda 2 de 4.» y la pregunta nueva.
- [ ] **Acierta** una: se oye que la rueda encaja y las monedas que da.
- [ ] «No lo sé todavía»: se oye «Vamos a mirarlo.», sin tono de fallo.
- [ ] Con la **tercera** alarma se oye «Alarma general» y qué pasa con la bolsa.
- [ ] En ningún momento habla dos veces de lo mismo ni se corta a mitad de una frase importante.
- [ ] Al abrir una caja se oye «Caja abierta» y el botín, aunque no se vea la animación.

### La ficha del Escribano

Sale en las preguntas de «¿Compila?», cuando el código tiene un error.

- [ ] Se lee la línea del error, el código (`E0382`, por ejemplo) y lo que hay que mirar, en ese orden.
- [ ] «El mensaje original de rustc, parte por parte» se abre con `Intro` y se puede leer línea a línea.

### Lo demás

- [ ] Los consejos de Ferro se oyen una vez, sin interrumpir, y se quitan con «Entendido».
- [ ] En el **plano**, cada parada dice su nombre y si está terminada, abierta o cerrada.
- [ ] En el **llavero**, cada llave dice qué idea es y cómo está. La tabla se recorre con `Ctrl + Alt + flechas`.
- [ ] En **insignias**, cada una dice su nombre y si se tiene o no.
- [ ] En **Ajustes**, cada interruptor dice si está encendido, y la frase de debajo se lee con él.
- [ ] Con `NVDA + F7`, la lista de títulos de cualquier pantalla parece un índice: se entiende y no falta nada.

---

## 3. Con Narrador

Viene con Windows. Se enciende y se apaga con `Ctrl + Windows + Intro`. Úsalo con **Edge** y con la **app de escritorio**, que
por dentro usa el mismo motor.

La **tecla Narrador** es `Bloq Mayús` o `Insert`.

| Tecla | Qué hace |
|---|---|
| `Ctrl` | Callarlo |
| `Narrador + Espacio` | Cambiar entre leer la página y mandar las teclas al juego. Dice en cuál se queda |
| `↓` y `↑` | Leer lo siguiente y lo anterior, en ese modo |
| `H` | Ir al siguiente título, en ese modo |
| `D` | Ir a la siguiente zona, en ese modo |

- [ ] En Edge: repite «Una lámina» y «La rueda» de la parte 2. Tiene que oírse lo mismo, aunque con otras palabras.
- [ ] El código se lee línea a línea.
- [ ] En la app de escritorio: se abre, se oye el título de la ventana y se llega a «Empezar el golpe» con `Tab`.
- [ ] **El taller**: se entra en el editor, se escribe, y se sale con `Escape` y `Tab`.
- [ ] Al compilar se oye que está en ello y, al terminar, cómo ha ido, sin tener que buscarlo.
- [ ] Si no compila, se llega a la línea del error desde la lista de problemas.
- [ ] Al cerrar la ventana no se queda hablando.

---

## 4. Zoom y texto grande

### Al 400 %

Con la ventana a 1280 píxeles de ancho, el 400 % deja el mismo sitio que un móvil de 320. En una pantalla normal, pon la
ventana a lo ancho y pulsa `Ctrl + +` hasta 400 %. `Ctrl + 0` lo devuelve.

Recorre: portada, «Antes de subir al tren», plan, lámina, taquilla, una rueda, el resultado, la pausa, el plano, el mercado
y los ajustes.

- [ ] La página **solo se mueve hacia abajo**. Hacia los lados, nada más el código, las tablas y los dibujos grandes, dentro
  de su recuadro.
- [ ] No se corta ni se monta ningún texto.
- [ ] La cabecera y las barras que se quedan fijas no se comen la pantalla: se ve lo que tiene el foco.
- [ ] Los diálogos caben o se pueden bajar, y se llega a su botón de cerrar.
- [ ] La lámina se puede seguir. Si no, «Ampliar la lámina» o «Ver como tabla» lo arreglan.

### Con el texto al 200 %

En Ajustes, «Accesibilidad»: «Tamaño del texto» al 200 % y «Espaciado del texto» en «Amplio». El zoom, al 100 %.

- [ ] Crece todo el texto, también el código y los botones.
- [ ] Nada se corta con puntos suspensivos ni se sale de su botón.
- [ ] Repítelo con «Lectura fácil» encendida.

---

## 5. Colores

### Contraste alto de Windows

Configuración, «Accesibilidad», «Temas de contraste»: elige «Cielo nocturno» y aplica. Después repite con «Desierto», que es
claro. Windows cambia los colores de todo.

- [ ] Se leen todos los textos, también dentro de los botones y de las placas.
- [ ] Los botones tienen borde: se nota dónde empiezan y dónde acaban.
- [ ] Se ve qué opción está elegida, qué interruptor está encendido y dónde está el foco.
- [ ] En una lámina se distinguen las cajas, las flechas y lo que ha cambiado.
- [ ] Los iconos se ven. Ninguno desaparece en el fondo.
- [ ] Al fallar, se distingue la tuya de la buena.

Vuelve a «Ninguno» y aplica.

### Sin distinguir colores

Configuración, «Accesibilidad», «Filtros de color». Prueba uno a uno los de rojo y verde (dos) y el de azul y amarillo. Luego,
«Escala de grises».

- [ ] En gris sabes si has acertado o fallado, cuántas alarmas llevas y qué llaves están pulidas: lo dicen una palabra, un
  icono o una forma.
- [ ] En una lámina en gris se distinguen el dueño, el pase de visita y lo que ya no vale.
- [ ] En el juego, Ajustes, «Colores para daltonismo» en «Rojo y verde»: lo que está bien y lo que está mal se separan mejor.

Apaga el filtro.

### Los del juego

- [ ] «Contraste alto» en «Sí», de noche y de día: se lee todo y nada pierde el borde.

---

## 6. Movimiento

Windows: Configuración, «Accesibilidad», «Efectos visuales», y apaga «Efectos de animación». Recarga el juego.

- [ ] En Ajustes, «Movimiento», pone «Ahora: Reducidas (como pide tu sistema)».
- [ ] El dial salta a su sitio, y nada cruza la pantalla. Como mucho, algo aparece o desaparece poco a poco.
- [ ] La apertura no enseña la puerta girando, y deja el mismo resultado.
- [ ] Ferro no camina.
- [ ] En la portada no se mueve nada solo.

Vuelve a encender los efectos y prueba en el juego los demás niveles de «Animaciones»:

- [ ] **Mínimas**: todo cambia de golpe y no se pierde ninguna información.
- [ ] **Completas**: nada parpadea más de dos veces por segundo. Mira bien la alarma y la apertura.
- [ ] **Completas**: lo que se mueva solo más de cinco segundos se puede parar.
- [ ] «La apertura» en «Solo el resultado»: no hay animación.
- [ ] Láminas en «Avanzan solas»: `Espacio` las para, y no pasan de paso antes de que dé tiempo a leerlo.

---

## 7. Oído, lectura y puntería

- [ ] **Sin sonido**: quita el volumen del equipo y juega una caja. Los subtítulos dicen lo que suena («[la rueda encaja]»), y
  no te pierdes nada.
- [ ] `M` calla el juego desde cualquier rueda.
- [ ] **Sin prisa**: deja una rueda abierta diez minutos. No pasa nada, ni se pierde nada.
- [ ] **Lectura fácil**: las frases son cortas, no hay cursivas y cada paso pide una sola cosa. El botón de oír el texto
  funciona.
- [ ] **Zonas grandes**: con «Tamaño de las zonas que se pulsan» en «Grandes», los botones de un móvil se aciertan con el
  pulgar sin tocar el de al lado.
- [ ] **Con una mano**: en un móvil se juega una caja entera sin arrastrar.
- [ ] **Palabras**: apunta cualquier término de Rust que salga por primera vez sin explicar.

---

## Resultados

Copia esta tabla en la incidencia o en la petición de cambio de la versión.

| Parte | Versión y día | Con qué | ¿Bien? | Fallos (nivel, pantalla y qué pasa) |
|---|---|---|---|---|
| 1. Teclado | | | | |
| 2. NVDA con Firefox | | | | |
| 2. NVDA con Chrome, la rueda | | | | |
| 3. Narrador con Edge | | | | |
| 3. Narrador con la app de escritorio | | | | |
| 4. Zoom al 400 % | | | | |
| 4. Texto al 200 % | | | | |
| 5. Contraste alto de Windows | | | | |
| 5. Sin distinguir colores | | | | |
| 6. Movimiento reducido | | | | |
| 7. Oído, lectura y puntería | | | | |

**Se puede publicar si** no queda ningún G1 en ninguna parte. Lo que ya comprueban las pruebas automáticas está en el
[plan de pruebas](plan-de-pruebas.md#accesibilidad).
