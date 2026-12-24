# 1. Visión, concepto y mundo

Este capítulo cuenta qué juego vamos a construir, para quién, por qué enseña Rust de verdad y en
qué mundo ocurre: la ciudad de Herrumbre, sus dieciséis paradas de tranvía, su historia con giro
final, sus personajes y la manera en que hablan. Es la base de todo lo demás: si una decisión de
interfaz, de arte o de contenido no encaja con lo que se dice aquí, hay que revisarla.

Los nombres y las cifras son los del canon (`plan/canon.md`), que manda sobre las secciones de
detalle. Cuando una sección o una maqueta dice otra cosa, aquí se usa la versión del canon y se
avisa. Marcas que verás:

| Marca | Qué quiere decir |
|---|---|
| [estimación] | Cifra de partida. Se recalibra con tus sesiones de prueba como principiante y, tras publicar, con los datos de uso (7.6.8). |
| [propuesta] | La añade este capítulo para cerrar un hueco. Conviene confirmarla. |
| [U03], [U16]... | Depende de una decisión del usuario (canon, apartado f). U01 a U06 están tomadas desde el 16-12-2026 y el texto ya las aplica (se marcan [usuario U03], [usuario U04]...); las demás siguen pendientes. |
| [muestra] | Texto de ejemplo escrito para este plan. Fija el tono, no el texto definitivo. |

---

## 1.1 Qué es Revientacajas

**Revientacajas: el golpe del siglo** es un videojuego para aprender a programar en Rust desde cero,
jugando. Llegas en el tren nocturno a **Herrumbre**, un puerto inventado en unos años treinta que
nunca existieron, para unirte a una banda que prepara el mayor golpe de su historia: abrir la
cámara acorazada del Banco Central. Las cajas fuertes de esta ciudad no se abren a golpes. Las
construyó un cerrajero que les puso **reglas**, y esas reglas son las del lenguaje Rust.

Cada **caja** es un grupo de cuatro a seis retos cortos sobre código Rust real. Cada **distrito** de
la ciudad es un capítulo del libro oficial del lenguaje. Cada error que cometes lo explica un
autómata de latón que lee tu código igual que lo lee el compilador de verdad. Y el golpe final no
consiste en llevarse nada: consiste en **escribir tu propia cerradura**, un programa completo en
Rust.

### 1.1.1 Ficha del juego

| Dato | Valor |
|---|---|
| Nombre | Revientacajas: el golpe del siglo |
| Qué es | Un juego de puzles narrativo con interfaz gráfica: cada puzle es un reto sobre código Rust real |
| Para quién | Personas hispanohablantes que nunca han programado (apartado 1.2) |
| Qué enseña | Rust desde cero hasta un nivel intermedio: capítulos 1 a 13 del Libro de Rust y el proyecto del capítulo 12 |
| Cuánto dura | Unas **31 horas** de historia, más unos 10 minutos de repaso al día si quieres [estimación] |
| Dónde se juega | **Web** (en `revientacajas.joseardiles.online` desde el MVP [usuario U05]; cualquier navegador moderno, también en el móvil; no compila código) y **escritorio** para Windows (instalador de 60 MB como mucho, funciona sin conexión y tiene un **taller** para escribir y compilar código real) |
| Idioma | Español. Los mensajes originales del compilador se muestran en inglés, como los verás en tu ordenador, siempre con traducción al lado |
| Cuentas y datos | Sin cuentas ni registro. La partida se guarda solo en tu equipo. Hasta 6 partidas por equipo. Los datos de uso (sin tu nombre) solo se comparten si tú lo eliges: vienen apagados, nunca llevan lo que escribes y puedes ver y borrar lo enviado [usuario U04] |
| Contenido | 16 paradas y el Banco Central; **557 retos** en el banco, **17 cajas del distrito** y **6 fases** del proyecto final (580 piezas evaluables); **148 llaves** (conceptos); **20 láminas** explicativas con 69 guiones; **118 insignias** (los logros del juego) |
| Dificultad | Tres: Aprendiz, Oficial (por defecto) y Maestro. Se cambian cuando quieras sin perder nada |
| Estado | Plan cerrado en diciembre de 2026. Primera versión jugable (MVP), con las paradas 0 a 2 [usuario U03], publicada en `revientacajas.joseardiles.online` [usuario U05]: fecha objetivo, 28 de mayo de 2027; lo probable, entre mediados de junio y mediados de julio de 2027 (P50 y P80) |

### 1.1.2 Palabras técnicas de este capítulo

Este plan lo lee quien construye el juego, pero también quien va a aprender Rust con él. Estas son
las palabras técnicas que salen en el capítulo; las demás se explican donde aparecen.

| Palabra | Qué quiere decir aquí |
|---|---|
| Programa | Una lista de instrucciones que el ordenador sigue en orden y al pie de la letra. |
| Código (o código fuente) | El texto en el que se escribe un programa. |
| Rust | El lenguaje de programación que enseña el juego. Es conocido por sus reglas estrictas sobre la memoria, que evitan errores muy comunes en otros lenguajes. |
| Compilar | Traducir el código a un programa que el ordenador puede ejecutar. En Rust, compilar también es **revisar**: si una regla no se cumple, no hay programa. |
| Compilador (`rustc`) | El programa que compila. En el juego lo personifica el **Escribano**. |
| Error de compilación | El aviso del compilador cuando el código no cumple una regla. El programa ni siquiera llega a existir. |
| Ejecutar | Poner en marcha un programa ya compilado. |
| Pánico (*panic*) | Cuando un programa que sí compiló se detiene a mitad de ejecución por un fallo (por ejemplo, pedir el elemento 7 de una lista de 3). En el juego lo trae la **inspectora Montero**. |
| El Libro | *The Rust Programming Language*, el libro oficial y gratuito de Rust. Tiene traducción al español en <https://book.rustlang-es.org>. |
| WASM (WebAssembly) | Un formato que permite ejecutar código de Rust dentro del navegador. El corazón del juego está escrito en Rust y se ejecuta así. |
| Tauri | La herramienta que convierte la web del juego en una aplicación de escritorio para Windows. |

### 1.1.3 La primera imagen: la portada

Lo primero que ve quien abre el juego es la puerta de la cámara del Banco Central con su dial. Los
**15 pestillos** que rodean la puerta son el progreso global: cada distrito terminado retira uno. El
dial gira para apuntar a la opción del menú que tiene el foco. La placa de latón, «FERRÁN Y CÍA.»,
es la única mayúscula espaciada que se permite en todo el juego.

![Portada del juego en modo noche: a la izquierda el título y el menú con «Seguir el golpe» resaltado en latón; a la derecha, la puerta de la cámara con el dial de marfil, la placa «Ferrán y Cía.» y 4 de los 15 pestillos retirados](plan/maquetas/capturas/portada-noche.png)

*Portada en modo noche: esmalte verde botella bajo luz de farola.*

![La misma portada en modo día: fondo celadón claro, botón principal en bronce y la misma puerta con el dial](plan/maquetas/capturas/portada-dia.png)

*Portada en modo día: esmalte celadón de máquina de oficina. Nunca negro puro ni crema.*

Las capturas son de la maqueta HTML (`plan/maquetas/portada.html`), hecha antes del canon. Tres
textos cambian según el canon (apartado e.6): «Repasar llaves» pasa a **«Repasar ahora»**, con la
línea «3 llaves piden repaso. Unos 4 minutos.»; «9 de 33 en el estuche» pasa a **«9 de 116»** (el
catálogo tiene 118 insignias; el contrarreloj, apagado por defecto, aparta 2); y «Empezar una
partida nueva» pasa a **«Cambiar de partida»**, que lleva a la pantalla «¿Quién juega?».

### 1.1.4 De dónde viene: el Revientacajas de terminal

El proyecto ya existe en una forma sencilla: un juego de **terminal** (la ventana de texto donde se
escriben órdenes) hecho en Rust y publicado hoy en <https://revientacajas.joseardiles.online>. Eres un
ladrón que debe abrir cinco cajas fuertes adivinando un código de dígitos distintos. La cerradura
responde con tres símbolos: `#` (dígito correcto en su sitio), `~` (el dígito está, pero en otro
sitio) y `.` (ese dígito no está). Con el botín compras estetoscopios y silenciadores en el mercado
negro. El repositorio lo acompaña con **14 etapas** en `examples/`, cada una un programa completo
que añade unos pocos conceptos.

El juego nuevo **no sustituye** al de terminal (que no se toca): lo convierte en el corazón de su
historia. El de terminal sigue en línea, pero cambia de dirección [usuario U05]: en la semana del 22
al 26-03-2027 (cierre de H1a) pasa a responder también en
<https://revientacajas-terminal.joseardiles.online>, con un aviso dentro de la terminal, y desde que
se publica el MVP vive solo allí, porque la dirección principal pasa al juego nuevo. La web lo enlaza
con «Jugar al modo clásico (terminal)» (apartado 6.11.5).

| Pieza del juego de terminal | Qué es en el juego nuevo |
|---|---|
| El juego de adivinar con `#`, `~` y `.` | **La taquilla de la estación**: la primera caja del prólogo, con interfaz nueva y sin Rust todavía |
| Una noche con las reglas originales | **La máquina del Tuerto** (modo clásico): 5 cajas, 60 monedas, estetoscopio a 40 y silenciador a 30, como el original. Monedero propio |
| El estetoscopio y el silenciador | Herramientas del Tuerto. El **estetoscopio** pasa a ser la primera pista conceptual; el **silenciador**, un consumible que evita un piloto de alarma |
| El código del juego | Lo que escribes al final: las fases 1 y 2 del proyecto final te piden programar la cerradura de esa misma máquina (`#`, `~`, `.`) |
| Las 14 etapas de `examples/` | El material del **taller** de escritorio y de los encargos |
| El logo ASCII | Un homenaje en los créditos y un huevo de pascua en la portada |

El círculo se cierra: empiezas jugando con una cerradura y terminas escribiéndola.

Más detalle: [sistemas de juego, §5.7 Modo clásico](plan/secciones/sistemas-de-juego.md#57-modo-clásico)
y [canon, c.1](plan/canon.md#c1-correspondencia).

---

## 1.2 Para quién es

### 1.2.1 La persona para la que se diseña

El juego se diseña para **una persona adulta hispanohablante que nunca ha programado**. Sabe usar un
navegador, el ratón y el teclado. No sabe qué es una variable ni ha visto nunca un mensaje de error
de un compilador. Le frenan tres cosas: la jerga en inglés, el miedo a equivocarse («si no lo
entiendo, es que no valgo») y la falta de tiempo seguido. Tiene ratos de 15 a 45 minutos, no tardes
enteras. Quiere ver que avanza y quiere que lo que aprende le sirva fuera del juego.

Esa persona existe: es quien encarga este juego. Por eso el plan propone que el propio usuario sea
el **probador cero**: juega cada distrito antes de estudiarlo y sus dudas se resuelven antes de
publicar [U15]. Y como no hay probadores externos, también es quien juega las sesiones de prueba de
cada hito (7.6.8) [usuario FP9]; después de publicar, los datos de uso dicen cómo juegan los demás.

### 1.2.2 Otros perfiles y cómo los atiende el juego

| Perfil | Qué necesita | Qué le da el juego |
|---|---|---|
| Nunca ha programado (perfil principal) | Empezar desde «qué es un programa», sin prisa y sin sentirse tonto | Prólogo que se lee antes de escribir; un concepto nuevo por reto; fallar sin perder progreso; explicación siempre |
| Quiere ir con más red | Más ayuda y menos presión | Dificultad **Aprendiz**: la lámina visible en todos los retos, el estetoscopio gratis, los pilotos de alarma se encienden pero no cuestan nada, el refuerzo de Reme llega tras el primer fallo |
| Ya programa en otro lenguaje | No repetir lo que ya sabe | **Prueba de acceso** al entrar en una parada (8 retos sin pistas; con 7 aciertos la parada queda convalidada); **examen de acceso** para ir directo a la caja del distrito; dificultad **Maestro** |
| Usa lector de pantalla, lupa o zoom | Todo legible y manejable sin ver la pantalla o con texto grande | Pautas WCAG 2.2 AA completas; texto hasta el 200 %; el código como texto real; láminas con narración paso a paso y vista de tabla; teclado completo |
| Tiene dislexia o se cansa leyendo | Texto que se lea sin esfuerzo | Fuente **Atkinson Hyperlegible Next**, espaciado amplio, modo de **lectura fácil**, párrafos de 64 caracteres, música que baja al leer |
| Es sensible al movimiento o a los destellos | Nada que maree ni parpadee | Tres niveles de animación (Completas, Reducidas, Mínimas); nada parpadea más de 2 veces por segundo |
| Solo tiene un móvil o un navegador | Jugar sin instalar | La versión web: todo el juego salvo el taller; la caja del distrito se resuelve montando piezas de código |
| Quiere escribir código de verdad | Un editor y un compilador real | La versión de escritorio con el **taller**: escribe, compila con su propio `rustc` y pasa pruebas |
| Comparte el equipo (familia, aula) | Partidas separadas sin cuentas | Hasta 6 partidas locales en «¿Quién juega?»; exportar e importar progreso |

### 1.2.3 Qué pide y qué no pide

| Para jugar en... | Hace falta | No hace falta |
|---|---|---|
| La web | Un navegador moderno | Instalar nada, cuenta, correo, aceptar condiciones |
| El escritorio | Windows y el instalador (60 MB como mucho) | Conexión a internet después de instalar |
| El taller (escritorio) | Rust instalado con `rustup`; la pantalla «Preparar el taller» guía paso a paso | Saber usar la terminal |

Tampoco pide saber inglés (cada mensaje original tiene su traducción), matemáticas más allá de
sumar y restar, ni rapidez: no hay cronómetros salvo un modo opcional que viene apagado.

### 1.2.4 Hasta dónde llega

Al terminar la historia, quien juega sabe leer y escribir programas pequeños de línea de órdenes en
Rust: variables y tipos, funciones, control de flujo, *ownership* (propiedad) y préstamos, *structs*
y *enums*, módulos, colecciones, manejo de errores, genéricos y *traits*, *lifetimes* (tiempos de
vida), pruebas automáticas, *closures* e iteradores. Sabe leer un mensaje de error del compilador y
arreglar el código a partir de él. Ha escrito un programa completo: su cerradura.

Quedan fuera, para una posible **temporada 2** después de la versión 1.0 [U19]: punteros
inteligentes (`Box`, `Rc`, `RefCell`), hilos y concurrencia, y programación asíncrona. El sistema de
paradas ya los admite (apartado 1.9.4). El juego no es una certificación ni sustituye al Libro: lo
enlaza en cada distrito.

Más detalle: [pedagogía y temario, §2 Capítulo 0](plan/secciones/pedagogia-temario.md#2-capítulo-0-la-entrevista-para-quien-nunca-ha-programado)
y [UX, flujo de primera vez](plan/secciones/ux-pantallas-y-componentes.md#261-primera-vez-sin-registro).

---

## 1.3 La fantasía

> **Eres el aprendiz de revientacajas más fino de Herrumbre: no fuerzas las cerraduras, las
> entiendes, y cada cerradura que entiendes es una regla de Rust que ya es tuya.**

La fantasía no es «ser un ladrón»: es **ser un experto**. Lo que se siente al jugar es lo mismo que
se siente al aprender Rust bien. Al principio el mecanismo parece caprichoso: el compilador dice que
no y no se entiende por qué. Después, cada pieza tiene una razón y la cerradura cede sola. El lema
del juego, escrito en la cinta fileteada de la portada, lo resume: **«Las cajas no se fuerzan: se
entienden».**

La fantasía funciona porque cada gesto del juego corresponde a algo real de aprender a programar:

| En el juego haces esto | Y por debajo estás haciendo esto |
|---|---|
| Lees el plan del Jefe antes de un golpe | Estudias un concepto nuevo con un ejemplo resuelto |
| Giras el dial para elegir una combinación | Predices qué hace un trozo de código antes de verlo ejecutarse |
| Alineas las ruedas de una caja | Resuelves de 4 a 6 retos sobre el mismo grupo de conceptos |
| El Escribano rechaza tu combinación con una ficha | Lees un error real del compilador `rustc` |
| Llega la inspectora con su linterna | Tu programa compiló, pero entró en pánico al ejecutarse |
| Pides pista al Tuerto | Pides ayuda graduada: qué concepto, dónde mirar, un ejemplo parecido |
| Recorres una lámina con la manivela | Ves, paso a paso, qué pasa en la memoria con cada línea |
| Abres la caja del distrito | Integras todo lo del capítulo en un reto de síntesis (en escritorio, código real) |
| Retiras un pestillo de la cámara del Banco | Terminas un capítulo del Libro |
| Ves que una llave de tu llavero se oxida | Un concepto lleva días sin repasarse y conviene recordarlo |
| Haces el trabajito de la noche | Repasas con repetición espaciada |
| Escribes tu propia cerradura en el Banco Central | Escribes un programa completo en Rust, sin plantilla |

Más detalle: [dirección creativa, §1.1](plan/secciones/direccion-creativa.md#11-la-fantasía-del-jugador-en-una-frase).

---

## 1.4 Pilares de diseño

Cinco pilares deciden qué entra en el juego y qué no. Cada uno lleva una **prueba**: una pregunta que
se hace a cualquier propuesta. Si la propuesta no la pasa, se rediseña.

| # | Pilar | Qué significa | Prueba para decidir | Cómo se ve en el juego |
|---|---|---|---|---|
| 1 | **Jugar es aprender** | Cada mecánica es un concepto de Rust. Si quitas el Rust, no queda juego. | ¿Se puede resolver este reto sin entender el concepto, probando al azar o por descarte? Si sí, se rediseña. | Las pistas nunca eliminan opciones; la rueda fallada vuelve con **otra** variante; tras acertar, el Escribano puede pedir el porqué |
| 2 | **Fallar enseña** | Salta la alarma, pero **siempre** se abre la explicación. Fallar cuesta botín, nunca progreso ni conocimiento. | Después de fallar, ¿sabe el jugador exactamente por qué y qué haría distinto? Si no, falta explicación. | Ficha del Escribano, explicación de por qué tentaba **tu** opción, lámina, refuerzo de Reme; nada de lo aprendido se pierde |
| 3 | **Lo invisible se ve** | La cerradura es de cristal: memoria, dueños, préstamos y tipos se ven moverse junto al código. | ¿El concepto tiene un dibujo fiel que avanza línea a línea con el código? | 20 láminas con manivela; formas e iconos fijos para dueño, préstamo, préstamo mutable, movido y liberado |
| 4 | **El compilador es un aliado** | El Escribano lee tu código antes de abrir y dice qué regla falla y cómo arreglarlo, con el mensaje real de `rustc`. Aprender a leer errores es parte del juego. | ¿Ha visto el jugador el mensaje original y entiende cada parte (código, línea, dibujo, `help:`)? | Las 10 primeras fichas muestran el mensaje original desplegado y anotado; un tipo de reto entero consiste en leer fichas |
| 5 | **Oficio, no examen** | Ritmo de golpe artesanal: calma, precisión, sin cronómetros por defecto. La tensión viene de la historia y del sonido, no de un reloj. | ¿Hay algo que meta prisa sin enseñar nada? Se quita. | Sin límites de tiempo; el repaso no tiene alarmas; salir de una caja no cuesta nada |

### 1.4.1 Los pilares en acción

Durante la redacción del plan, varias propuestas razonables chocaron con un pilar. Así se
resolvieron (los códigos Knn remiten al registro de conflictos del canon, apartado e):

| Propuesta | Pilar con el que chocaba | Decisión |
|---|---|---|
| Que la segunda pista tachara una opción y la tercera dejara solo dos | 1: convierte la pista en una ayuda para adivinar | **Ninguna pista elimina opciones** (K31) |
| Que el silenciador diera un segundo intento con la misma pregunta | 1: permite acertar por descarte | El silenciador evita el piloto, pero **la rueda vuelve con otra variante** (K30) |
| Que acertar el primer paso de «¿Compila?» contara como acierto | 1: premia una apuesta al 50 % | Es un **«casi»**: sin piloto, pero cuenta como fallo para el dominio (K34) |
| Que una de las pistas fuera una linterna | 3: mezcla «no compila» con «falla al ejecutar» | **La linterna es solo de la inspectora Montero**, que trae los pánicos (K02) |
| Dejar el mensaje original de `rustc` siempre plegado | 4: nadie aprendería a leerlo | **Plegado por defecto, pero las 10 primeras fichas salen desplegadas y anotadas** (K61) |
| Un modo experto sin pistas y con botín doble | 2: nunca se quita la ayuda didáctica | Dificultad **Maestro**: pistas más caras, botín ×1,5 (K37) |
| Repasos con alarmas para darles emoción | 5: recordar con poca presión rinde más | **El repaso nunca tiene alarmas** (K45) |
| Una racha de días seguidos | Anti-pilar «no manipula» | **Noches trabajadas**: un total que nunca baja (K36) |
| Que salir a mitad de una caja la reiniciara | 5: salir no debe costar nada | **«Esta caja te esperará como la dejaste»**, sin confirmación (K46) |

Más detalle: [dirección creativa, §1.2](plan/secciones/direccion-creativa.md#12-pilares-de-diseño)
y [canon, registro de conflictos](plan/canon.md#e-registro-de-conflictos-resueltos).

---

## 1.5 Anti-pilares: lo que el juego no es

- **No es un examen disfrazado.** Nada de preguntas tipo test sobre un fondo bonito. Cada pregunta
  ocurre en una cerradura, tiene una consecuencia visible y se explica con el mecanismo.
- **No es una terminal ni un entorno de programación.** El juego es una interfaz gráfica. El editor
  de código completo aparece solo en el taller y en las cajas del distrito de la versión de
  escritorio.
- **No se gana a palancazos.** Probar todas las opciones nunca es la mejor estrategia: el botín baja
  con cada fallo, la rueda vuelve con otro código y la explicación aparece igual.
- **No miente para simplificar.** Toda metáfora es técnicamente fiel o lleva el sello
  «Simplificado» y dice qué deja fuera.
- **No castiga con tiempo ni borra progreso.** Sin límites de tiempo por defecto. Sin «vidas» que te
  devuelvan al principio.
- **No manipula.** Nada de rachas que culpabilizan, notificaciones insistentes, ofertas por tiempo
  limitado, comparaciones con otras personas ni castigo por ausencia. Se vuelve al juego porque
  apetece.
- **No vende nada ni sortea nada.** No hay compras dentro del juego. El botín se gana jugando y solo
  compra cosméticos y silenciadores. Nada didáctico cuesta dinero del juego, y nada sale al azar:
  ni sobres ni cajas sorpresa.
- **No espía.** Sin cuentas en la versión 1 y la partida vive en tu equipo. Los datos de uso, sin tu
  nombre, solo salen si tú lo eliges: vienen apagados, nunca llevan lo que escribes y puedes ver y borrar lo
  enviado [usuario U04].
- **No glorifica la violencia.** Sin armas ni víctimas: robos de guante blanco y comedia negra
  amable.
- **No es la terminal antigua con otra piel.** El ASCII del juego original se conserva como
  homenaje (créditos, un huevo de pascua), no como estética.

| No hacemos | En su lugar |
|---|---|
| «Vidas», «game over», «¡Fallaste!» | Tres pilotos de alarma por caja; «Esta vez no» |
| Cronómetro en cada reto | Calma por defecto; la ronda del sereno es un modo opcional y apagado |
| Racha de días que vuelve a cero | Noches trabajadas, un total que nunca baja |
| Pistas que se pagan con dinero que no tienes | El Tuerto se lleva una parte del botín de **esa** rueda; nunca hay deuda |
| Perder lo aprendido por no jugar | Las llaves se oxidan (un aviso), pero nunca bajan de talla por no jugar |
| Ranking contra otras personas | Marca personal y expediente propio |
| Analítica que se enciende sola o que se premia | Datos de uso opcionales y apagados por defecto, sin premio por compartirlos; lo enviado se ve, se descarga y se borra en «Lo que se ha enviado» [usuario U04] |
| Notificaciones para que vuelvas | Un aviso tranquilo dentro del juego; en escritorio, un recordatorio opcional y apagado [U17] |
| Metáforas bonitas pero falsas | Láminas verificadas con el código real y el sello «Simplificado» cuando toca |

Más detalle: [dirección creativa, §1.3](plan/secciones/direccion-creativa.md#13-anti-pilares-lo-que-el-juego-no-es)
y [sistemas de juego, §2.3](plan/secciones/sistemas-de-juego.md#23-meta-la-ciudad-el-llavero-los-logros-y-el-banco-central-semanas).

---

## 1.6 Por qué este enfoque enseña Rust de verdad

### 1.6.1 El riesgo de los juegos educativos

Muchos juegos educativos fallan por lo mismo: el juego y la lección van por separado. Se juega un
rato, se interrumpe para responder una pregunta y se vuelve a jugar. La parte divertida no enseña y
la parte que enseña no divierte. Quien juega aprende pronto a saltarse la lección para llegar al
juego.

Revientacajas evita esa trampa con el pilar 1: **el reto es el juego**. Abrir una caja consiste en
predecir qué hace un programa, decidir si compila, rellenar el hueco que falta o arreglar el error
que señala el Escribano. No hay otra forma de avanzar. Si se quitara el Rust, no quedaría nada que
jugar.

### 1.6.2 Principios del aprendizaje convertidos en mecánicas

Cada mecánica sale de un principio que la investigación sobre el aprendizaje respalda: aprendizaje
activo, práctica de recuperación, repetición espaciada, práctica intercalada, control de la carga
cognitiva, del ejemplo resuelto a escribir, explicación inmediata, errores del compilador como
maestros, separar compilar de ejecutar, mentalidad de crecimiento, metacognición, acierto honesto,
autonomía y transferencia. La tabla completa, con lo que dice cada principio, la mecánica concreta
en que se convierte y dónde se ve, está en el capítulo 2, apartado
[2.2.1](#221-tabla-de-principios). La regla que la resume vale para todo el plan: **si una mecánica
no sale de esa tabla, no entra en el juego**.

### 1.6.3 Una rueda de principio a fin

Así funciona una rueda concreta: un reto del tipo «¿Compila?» en la caja fuerte 2 del Barrio de los
Casilleros (parada 1). El concepto es `mut`: en Rust una variable no se puede cambiar salvo que se
declare como mutable.

**El código que aparece en la ventanilla:**

```rust
fn main() {
    let intentos = 3;
    intentos = intentos - 1;
    println!("Quedan {intentos}");
}
```

**Paso 1: ¿compila?** El dial tiene dos sectores: «Sí» y «No». Quien juega elige «No».

**Paso 2: ¿por qué?** Cuatro opciones, barajadas cada vez:

| Opción | ¿Correcta? | Qué dice el juego si la eliges |
|---|---|---|
| `intentos` nació sin `mut` y la línea 3 intenta cambiarla | Sí | «Conforme. Doy fe.» La rueda encaja con un clic |
| Falta el tipo: debería ser `let intentos: i32 = 3;` | No | «Rust deduce el tipo cuando puede: aquí sabe que `3` es un número entero. Lo que falla es otra cosa: la línea 3 escribe en una variable que nació sin `mut`.» |
| No se puede usar `intentos` a los dos lados del `=` | No | «Sí se puede: primero se calcula `intentos - 1` con el valor que había y después se guarda. El problema es que `intentos` está lacrada.» |
| `println!` no puede mostrar variables | No | «Sí puede: `{intentos}` dentro de las comillas muestra su valor. Lo viste en la Estación del Norte. Fíjate en la línea 3.» |

Si elige «No» pero un motivo equivocado, es un **«casi»**: no se enciende ningún piloto y aparece la
explicación de por qué tentaba esa opción, aunque para el llavero cuenta como un fallo. Si hubiera
elegido «Sí» en el paso 1, se enciende un piloto rojo de alarma y aparece la **ficha del Escribano**
con el mensaje real de `rustc` 1.100, tal cual:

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

Al lado, la lectura guiada que enseña a leer cualquier error:

1. **Qué pasó.** La primera línea: «no se puede asignar dos veces a una variable inmutable». Se
   traduce siempre.
2. **Dónde.** `-->` señala el archivo, la línea 3 y la columna 5. Al pulsarla, el código salta a esa
   línea.
3. **Por qué.** Los guiones `--------` marcan una línea relacionada: aquí nació `intentos` sin
   `mut`, así que es de solo lectura.
4. **El choque.** Los `^^^^` marcan el problema: aquí intentas cambiarla.
5. **Cómo arreglarlo.** `help:` propone añadir `mut`; los `+++` señalan lo que hay que escribir.

Después habla Reme, en llano: «Mira la línea 2. Ese casillero nació lacrado. Para escribir dentro,
hay que pedir la tapa: `let mut`.» El botón «Ver la lámina paso a paso» abre la lámina del
casillero: una mano intenta meter un 2 en un casillero con lacre y el lacre no cede. La rueda queda
en espera con una muesca roja: «Esta rueda volverá después de la rueda 4 con otro código». Cuando
vuelve, es **otra variante** del mismo concepto, nunca la misma pregunta. Si quien juega falla dos
veces seguidas en el mismo concepto, llega el **refuerzo de Reme**: una lámina con el código del
reto, un ejemplo resuelto y un reto de completar sin alarma.

Con `let mut intentos = 3;` el programa compila e imprime `Quedan 2`.

### 1.6.4 Lo que el juego dice de Rust es verdad

Un juego que enseña algo falso hace más daño que no enseñar. Tres reglas lo impiden:

| Regla | Cómo se cumple |
|---|---|
| Cada respuesta está comprobada con el compilador real | Las respuestas de los retos web (si compila, qué imprime, qué error da) se **precalculan y verifican** con `rustc` en la integración continua (las comprobaciones automáticas que se ejecutan con cada cambio). Si un reto dice algo que `rustc` no hace, no se publica. Versión de referencia: `rustc` 1.100, edición 2024 |
| Los mensajes de error son los reales | La ficha del Escribano reproduce el mensaje de `rustc` palabra por palabra, en inglés, y lo traduce al lado (solo se normalizan las rutas internas de la biblioteca estándar y se omiten las dos líneas finales de resumen, 6.8.5 y 6.8.6). Aprendes a leer el error que verás en tu ordenador |
| Las metáforas no mienten | Cada lámina dibuja lo que pasa de verdad en la memoria. Si una metáfora deja algo fuera, lleva el sello «Simplificado» y dice qué |

En la web no se compila código de nadie: compilar código ajeno en un servidor sería un riesgo de
seguridad. Por eso los retos web se resuelven sin compilar (con respuestas precalculadas) y el
código propio se compila solo en el escritorio, con el `rustc` del propio jugador.

### 1.6.5 Adivinar no compensa

Si probar al azar fuera rentable, el juego enseñaría a adivinar. Las reglas de la cerradura lo
impiden con números:

- «**No lo sé todavía**» abre la explicación completa sin encender piloto y deja el **60 %** del
  botín de la rueda.
- Un **fallo** enciende un piloto y deja el **40 %** (y menos si se repite).
- Adivinar entre 4 opciones da, de media, 0,25 × 100 + 0,75 × 40 = **55 %**: menos que admitir
  «No lo sé todavía».
- Responder compensa solo cuando la probabilidad de acertar supera **un tercio**: cuando de verdad
  crees saberlo.

Además, ninguna pista elimina opciones, las opciones se barajan, la rueda fallada vuelve con otro
código y, tras un acierto, el Escribano puede preguntar: «Conforme. Dígame por qué.» Si se detecta
que alguien responde muy deprisa y falla mucho, el juego le propone durante 3 ruedas «Primero, tu
corazonada»: pensar antes de mirar las opciones [estimación].

### 1.6.6 De leer código a escribirlo

El juego avanza en el mismo orden en que se aprende a programar: primero se lee, luego se completa
y al final se escribe.

| Etapa | Qué hace quien juega | Dónde |
|---|---|---|
| Leer | Predice qué imprime un programa, señala dónde empieza, decide si compila | Prólogo y primeras ruedas de cada caja (nivel N1, reconocer) |
| Completar | Rellena un hueco, ordena líneas, elige el tipo | Ruedas de nivel N2 (aplicar) |
| Arreglar | Corrige un error de compilación, encuentra el fallo, arregla el desastre del Palanca | Ruedas de nivel N3 (analizar) |
| Montar | Une piezas de código para resolver un problema completo | La caja del distrito en la web |
| Escribir con red | Teclea entero el cuerpo de `main` (hasta 8 líneas) a partir de un enunciado; el juego lo compara con programas que la CI ya compiló, y si no lo reconoce lo puedes probar en el Playground oficial | Paradas 0 a 4 en la web y en escritorio; el último paso de cada caja del distrito de esas paradas |
| Escribir | Escribe código desde cero, lo compila y pasa pruebas ocultas | La caja del distrito y el taller en escritorio |
| Construir | Un programa completo en seis fases | El Banco Central |

### 1.6.7 Recordar meses después

Aprender algo una tarde no basta: hay que recordarlo semanas después. Cada concepto es una **llave**
del llavero, y cada llave vive en una «caja de Leitner» (un escalón interno de repaso; el jugador no
ve ese nombre). Cuanto más alta la caja, más se tarda en volver a preguntar.

Los intervalos crecen así: 1, 3, 7, 16 y 35 días. Una llave está **pulida** cuando llega a la caja 4
habiéndose acertado en 2 tipos de reto distintos y en 2 días distintos, y **consolidada** en la caja
5. La tabla completa de las cajas, el aspecto de cada llave y las reglas de subida y bajada están en
el capítulo 3, apartado [3.7.2](#372-la-talla-cajas-de-leitner).

Cuando un repaso se retrasa, la llave muestra **óxido** (leve, medio o fuerte): es un recordatorio,
no un castigo. **No jugar nunca baja una llave de caja.** El trabajito de la noche reúne cada día las
llaves que tocan (8 por defecto, de 8 a 12 minutos) y no tiene alarmas.

### 1.6.8 Cómo sabremos que funciona

| Qué se comprueba | Cómo |
|---|---|
| Que cada distrito enseña lo que promete | Cada capítulo del temario tiene **objetivos medibles** con su evidencia (por ejemplo, «arregla 3 de 3 errores E0384»). Tus sesiones de prueba, como principiante, miden la ganancia con un test antes y otro después (7.6.8) [usuario FP9] |
| Que la dificultad es la adecuada | El ajuste automático mantiene el acierto al primer intento entre el **70 % y el 85 %**; si baja, salen variantes más guiadas. Cada reto se calibra con tu ronda 0, tus sesiones de prueba y, desde la publicación, los datos de uso de quien decide compartirlos; ninguno se toca solo por esos datos (2.10.3) [usuario U04] |
| Que se recuerda | Una sesión de prueba tuya mide la retención a 2 semanas; desde H2, los datos de uso miden el acierto en el repaso tras 7 días o más |
| Que se entiende y apetece volver | Una sesión de prueba tuya en cada hito, en tu equipo y con el diario de sesión, con «pensar en voz alta», cuestionario de usabilidad y tres preguntas: qué fue lo más claro, qué lo más confuso, ¿volverías mañana? Después de publicar, los datos de uso dicen si quien llega de nuevo termina las cajas y vuelve (7.6.8) [usuario FP9] |
| Todo eso sin espiar | Sin cuentas ni analítica de terceros. Quien quiera comparte datos de uso sin su nombre (apagados por defecto); el diario de sesión no sale de tu equipo [usuario U04] |

Más detalle: [pedagogía, §1 Principios](plan/secciones/pedagogia-temario.md#1-principios-pedagógicos-y-cómo-se-convierten-en-mecánicas),
[pedagogía, §1.4 La ficha del Escribano](plan/secciones/pedagogia-temario.md#14-la-ficha-del-escribano-por-dentro),
[sistemas, §3.7 Anti-adivinanza](plan/secciones/sistemas-de-juego.md#37-anti-adivinanza-que-probar-al-azar-no-compense-ni-enseñe-menos)
y [sistemas, §4.7 Dominio y llavero](plan/secciones/sistemas-de-juego.md#47-dominio-por-concepto-y-el-llavero).

---

## 1.7 El bucle en una imagen

El juego entero cabe en un dibujo: eliges una parada, el Jefe te explica el concepto, abres cajas,
cada fallo te lleva a una explicación y la rueda vuelve con otro código, y al abrir la caja del
distrito retiras un pestillo de la cámara del Banco Central.

```text
 ┌──────────────┐   ┌──────────────┐   ┌──────────────────┐   ┌──────────────────┐   ┌──────────────────┐
 │ Plano de la  │──▶│ El plan del  │──▶│ Cajas: hucha,    │──▶│ Caja del distrito│──▶│ Pestillo, trofeo │
 │ Línea 1      │   │ Jefe         │   │ cajas fuertes y  │   │ (síntesis)       │   │ e insignia       │
 └──────────────┘   └──────────────┘   │ caja blindada    │   └──────────────────┘   └────────┬─────────┘
        ▲                              └───┬──────────▲───┘                                   │
        │                                  │ fallo    │ la rueda vuelve                       │
        │                                  ▼          │ con otra variante                     │
        │                         ┌────────┴──────────┴──────────┐                            │
        │                         │ Piloto rojo, ficha del       │                            │
        │                         │ Escribano o parte de la      │                            │
        │                         │ inspectora, lámina           │                            │
        │                         └──────────────────────────────┘                            │
        └───────────────────────────────── siguiente parada ◀─────────────────────────────────┘
```

El detalle de cada decisión (pedir pista, «No lo sé todavía», la pregunta del porqué, la caja
blindada, el repaso) está en el capítulo 3.

![La apertura de una caja fuerte, renderizada en Blender: la puerta verde esmaltada gira sobre sus bisagras y la luz cálida sale del interior](plan/arte/web/apertura/animada_1x.webp)

*La apertura, el único momento orquestado del juego: 24 fotogramas renderizados en Blender. Dura
unos 0,8 segundos en las cajas normales y 2,6 en la caja del distrito. Se salta con cualquier tecla.*

### 1.7.1 Los bucles, de segundos a semanas

| Bucle | Duración | Qué decide quien juega | Qué se lleva | Qué lo cierra |
|---|---|---|---|---|
| Rueda | De 40 segundos a 3 minutos | Qué responder, si pedir pista, si admitir que no lo sabe | Una explicación siempre; botín; oficio | El clic de la rueda o la ficha del Escribano |
| Caja | De 6 a 12 minutos | Seguir o parar; poner un silenciador | Llaves talladas; prima de la caja | La apertura corta y el resumen |
| Distrito | De 1 a 2,5 horas | Caja blindada sí o no, prueba de acceso | Pestillo, insignia, trofeo | La apertura completa |
| Día | De 5 a 15 minutos de repaso o golpe del día; hasta 45 con historia | Repasar, golpe del día, seguir la historia | Llaves desoxidadas, un sello | «Noche libre» o el resumen del repaso |
| Meta | Semanas | Qué distrito, qué cosmético, qué modo | Rango, llavero pulido, la ciudad iluminada | El Banco Central y, después, las noches libres |

El detalle de cada bucle está en el capítulo 3 (experiencia de juego).

### 1.7.2 Una noche de juego, contada

Son las diez de la noche. Abres el juego. La portada dice «Seguir el golpe: El Puerto, caja fuerte 2
de 4» y, debajo, un aviso tranquilo: «3 llaves piden repaso. Unos 4 minutos.» Pulsas «Repasar
ahora». Tres ruedas sin alarmas: dos de variables, una de funciones. Tus llaves pierden el óxido.

En el plano, la parada 5 tiene el anillo de latón: estás aquí. Pulsas «Seguir en El Puerto». La caja
fuerte 2 tiene cinco ruedas. En la tercera, un `String` pasa a otra variable y te preguntan si la
línea siguiente compila. Dices que sí. Se enciende un piloto rojo. El Escribano entrega su ficha:
«Con su permiso: no compila. Artículo E0382.» Recorres la lámina con la manivela y ves la llave
pasar de una mano a otra, y el gancho vacío. Esa rueda vuelve dos ruedas después con otro código, y
esta vez sí.

Última rueda. Clac. Pulsas «Girar la manivela» y la puerta se abre con un sonido de bisagra pesada.
El resumen dice: 5 ruedas, 1 alarma, 72 monedas, tres llaves talladas, «Lo que te costó: mover un
`String`. Lo repasarás mañana con otro código.» Han pasado 25 minutos. Pulsas «Volver al plano».
Todo queda guardado.

Más detalle: [dirección creativa, §1.4](plan/secciones/direccion-creativa.md#14-el-bucle-en-una-imagen)
y [sistemas de juego, §2 Los tres bucles](plan/secciones/sistemas-de-juego.md#2-los-tres-bucles).

---

## 1.8 Herrumbre

### 1.8.1 Dónde y cuándo

Herrumbre es un puerto de mar inventado, de habla hispana, en una década de 1930 que nunca existió.
Hay tranvías verdes y marfil, telégrafos, tubos neumáticos en las oficinas, autómatas de relojería,
farolas de sodio de luz ámbar recién instaladas y lluvia casi todas las noches. No hay referencias a
países, guerras ni políticos reales: es una ciudad de cine negro amable, sin más historia que la
suya.

### 1.8.2 La regla del mundo: por qué las cajas son de Rust

El salitre del puerto oxida todo: las barandillas, los tranvías, las bisagras. Todo menos las cajas
que fabricó **Ferrán y Cía.**, la cerrajería del maestro **Aurelio Ferrán**. Ferrán no construía
cajas más gruesas: construía cajas **con reglas**. Cada cerradura sigue un capítulo de su manual,
**el Libro** (en el juego, el Libro es el libro oficial de Rust, y se enlaza su traducción en
<https://book.rustlang-es.org>). Dentro de cada cerradura vive un **Escribano**, un autómata que
comprueba cada intento contra las reglas antes de dejar girar el mecanismo.

Por eso en Herrumbre no se abre una caja a golpes: se abre entendiendo sus reglas. Y por eso el
juego enseña Rust.

> «En Herrumbre todo se oxida menos las cajas de Ferrán. Y no es por el acero: es por las reglas.»
> Reme, la primera noche

El nombre de la ciudad es un guiño: «herrumbre» es óxido, y *rust* significa óxido en inglés. Reme lo
explica **una sola vez**, la primera noche; después, Herrumbre es solo el nombre de una ciudad
creíble en español.

### 1.8.3 Atmósfera

Noche húmeda, luz ámbar de farola sobre esmalte verde mojado, reflejos de latón, vapor de las
alcantarillas, el zumbido de los cables del tranvía. El ruido de fondo es amable, no amenazante: es
una ciudad que da un poco de miedo y bastante cariño. **Comedia negra, no drama.**

La ciudad vive casi siempre de noche, porque los golpes son de noche. El **modo día** no cambia la
historia: muestra las mismas escenas con luz de taller, como si las miraras a la mañana siguiente
sobre la mesa de trabajo. Quien juega elige: noche, día, como su sistema o según la hora.

### 1.8.4 Tres materiales cuentan la ciudad

Los materiales del mundo son también la paleta de la interfaz («Esmalte y pan de oro», capítulo 5).

| Material | Dónde está en el mundo | Qué significa | En la interfaz |
|---|---|---|---|
| **Esmalte** (verde botella de noche `#16332C`, celadón de día `#D8E4DC`) | Las cajas, los tranvías, las fachadas buenas | Lo que está bien hecho y dura | El fondo de todas las pantallas |
| **Latón y pan de oro** (`#E2BC5E`, pan de oro `#C9A23F`) | Los diales, las placas, los filetes pintados a pincel, el botín | El oficio y la recompensa | El botón principal, el foco, las barras de progreso, las placas |
| **Herrumbre** (`#B4532A`, solo decorativo) | Lo que se rompe y se descuida: manchas de óxido en lo que fuerza el Palanca | El descuido | Nunca en la interfaz como color de texto; solo en ilustraciones y en el óxido de las llaves, siempre con textura y una palabra |

![Caja fuerte de Ferrán y Cía. renderizada en Blender, de noche: esmalte verde con remaches y filetes de latón, dial de marfil, placa con el nombre del fabricante y manivela de tres brazos, sobre una peana de madera](plan/arte/renders/caja-fuerte_heroe_noche_1600x1000.png)

*Una caja de Ferrán y Cía., renderizada en Blender con el estilo «vitrina esmaltada». Noche.*

![La misma caja fuerte renderizada con luz de día: esmalte verde más claro y reflejos suaves](plan/arte/renders/caja-fuerte_heroe_dia_1600x1000.png)

*La misma caja con luz de día: misma escena, luz de taller.*

Los objetos y escenarios se modelan en 3D (Blender) y se renderizan a imagen; la interfaz y las
láminas son 2D vectorial, exactas y accesibles. El 3D en tiempo real queda solo como extra. El
detalle está en el capítulo 5.

### 1.8.5 Lugares que se repiten

| Lugar | Qué es | Dónde está |
|---|---|---|
| **Ferrán y Cía.** | La cerrajería que fabricó todas las cajas. Su placa de latón aparece en cada puerta | En cada caja del juego |
| **El Libro** | El manual de Ferrán, es decir, el libro oficial de Rust. El Jefe lo cita en cada plan y enlaza el capítulo real | En cada distrito |
| **La Línea 1** | La línea de tranvía que recorre las paradas en orden. Es el selector de distritos | El plano de Herrumbre |
| **Relojería La Puntual** y su **trastienda** | La base del Jefe: una relojería cerrada. En la trastienda están tu aspecto, tus trofeos, la mesa de trabajo (práctica libre) y las láminas | Calle de los Oficios (parada 3) |
| **Bar La Ganzúa** | El bar de la banda, donde ocurren las escenas del primer acto | Barrio de los Casilleros (parada 1) |
| **El carrito del Tuerto** | Un carrito-quiosco que se despliega como una caja de herramientas. Vende las pistas dentro de cada rueda | Aparece en cada distrito |
| **El mercado del Tuerto** | Donde se gastan las monedas: cosméticos, esmaltes para la interfaz y silenciadores | Su carrito, en el plano de cada distrito (pantalla propia, `/mercado`) |
| **Banco Central de Herrumbre** | El destino final. Su **cámara** tiene 15 pestillos, uno por distrito | La parada ★ |

### 1.8.6 Vocabulario del mundo

El juego habla con palabras de Herrumbre, no de videojuego ni de examen. Cada palabra tiene un solo
significado en todo el juego (la lista completa y las palabras prohibidas están en el canon,
apartado b).

| Palabra | Qué es en el juego | Qué es por debajo |
|---|---|---|
| Parada y distrito | Un lugar de la Línea 1, del 0 al 15, más la ★ del Banco. En pantalla: «Parada 5: El Puerto» | Un capítulo del temario (la parada 6 reúne dos) |
| Sala | Una de las dos partes del Archivo Municipal: «Ventanillas de consulta» y «Sala de recortes» | Los capítulos 6 y 7 del temario |
| El plan del Jefe | La mini-lección de 5 a 8 minutos al empezar un distrito | Explicación con ejemplo resuelto y micro-preguntas |
| Caja | Un grupo de 4 a 6 ruedas que se abren seguidas: **hucha**, **caja fuerte**, **caja blindada** (opcional) y **caja del distrito** | Una sesión corta de práctica |
| Rueda | Un reto. «Rueda 3 de 5». Al acertar, su muesca se alinea | Un reto sobre código Rust |
| Combinación | Tu respuesta. Se prueba con «Probar combinación» | La respuesta |
| Piloto y alarma | Cada fallo enciende un piloto rojo; hay 3 por caja y con el tercero salta la **alarma general** | El coste de fallar, solo en botín |
| La apertura | La puerta que se abre al girar la manivela con todas las ruedas alineadas | El cierre de una caja |
| Pestillo | Uno de los 15 cierres de la cámara del Banco Central: echado, retirado o retirado y dorado | Un distrito terminado |
| Botín, bolsa y monedas | Las monedas del juego. La bolsa es lo ganado en la caja en curso; el monedero, lo acumulado | Premio a la precisión |
| Oficio y rango | Puntos de esfuerzo que **nunca bajan** y dan uno de 12 rangos, de «Billete de ida» a «Llave maestra de Herrumbre» | Premio al esfuerzo |
| Llave y llavero | Cada concepto es una llave (148 en total), en un aro por parada | El dominio de cada concepto |
| Talla y óxido | Talla: en bruto, tallada, pulida, consolidada. Óxido: leve, medio, fuerte | Cuánto dominas un concepto y si toca repasarlo |
| Insignia y estuche | Un logro, clavado en el estuche con fecha y lugar. Metales: hierro, latón, plata y pan de oro | Logros |
| Lámina y manivela | Una explicación visual paso a paso; la manivela son sus controles | Lo que pasa en la memoria, línea a línea |
| Ficha del Escribano | Un error real de `rustc`, anotado y traducido | Error de compilación |
| Parte de la inspectora | Un pánico al ejecutar, con el cono de linterna sobre la línea | Error en tiempo de ejecución |
| Cuaderno | Apuntes automáticos, glosario, láminas vistas, artículos del Escribano y álbum de sellos | Material de consulta |
| Expediente | Tus estadísticas: resumen y diario | Métricas de aprendizaje |
| Noches trabajadas | Total de días con un repaso terminado. Nunca baja | En lugar de una racha |

Más detalle: [dirección creativa, §2.1 La ciudad](plan/secciones/direccion-creativa.md#21-la-ciudad-herrumbre)
y [canon, glosario](plan/canon.md#b-glosario-canónico-del-mundo-y-de-la-interfaz).

---

## 1.9 Las paradas de la Línea 1

Herrumbre se recorre en tranvía. La **Línea 1** tiene 16 paradas, de la **0** (el prólogo) a la **15**,
y termina en la **★**, el Banco Central. Cada parada es un distrito y cada distrito es un capítulo del
Libro de Rust, en su orden: la numeración tiene sentido porque el contenido **es** una secuencia. La
parada 6, el Archivo Municipal, es la única con dos capítulos: tiene dos salas y **un solo pestillo**.
Por eso hay 16 paradas, 17 capítulos del temario y **15 pestillos**.

### 1.9.1 Tabla canónica de las paradas

Las metáforas son las que mandan en las láminas de cada distrito; la música es el arreglo del tema
principal y el ambiente de fondo del lugar.

| Parada | Distrito | Libro | Qué se aprende | Metáfora que manda | Escenario | Música y ambiente |
|---|---|---|---|---|---|---|
| 0 | **Estación del Norte** (prólogo) | 1 y 3.4; el juego del capítulo 2 del Libro se **juega** sin código | Qué es un programa, `fn main`, `println!`, comentarios, compilar frente a ejecutar, leer un error | El programa es una receta que el Escribano lee de arriba abajo; `main` es la puerta | Andén y consigna de la estación | Piano solo; lluvia en la marquesina, silbato lejano, vapor |
| 1 | **Barrio de los Casilleros** | 3.1 | `let`, `mut`, constantes, *shadowing* (sombreado) | Casillero con etiqueta: lacrado (inmutable) o con tapa abierta (`mut`); sombrear es poner la misma etiqueta en un casillero nuevo | Oficina de apartados del barrio | Contrabajo en pizzicato y escobillas; gotas en los canalones, una radio lejana |
| 2 | **Mercado de Pesos y Medidas** | 3.2 | Enteros, flotantes, `bool`, `char`, tuplas, *arrays*, desbordamiento | El molde de tamaño fijo; la báscula que no marca más | Mercado de abastos con básculas | Organillo callejero en 3/4; toldos al viento, básculas |
| 3 | **Calle de los Oficios** | 3.3 | Funciones, parámetros, retorno, expresiones y sentencias | El taller: ventanilla de entrada (parámetros) y mostrador de salida (retorno); lo último sin `;` es lo que se entrega | Talleres de relojero, sastre y cerrajero | Marimba y percusión de taller; relojes de pared, lima sobre metal, máquina de coser |
| 4 | **Cocheras del Tranvía** | 3.5; el juego del capítulo 2 del Libro, ahora **programado** | `if`, `loop`, `while`, `for`, rangos, `break` con valor | Aguja de desvío (`if`), vía circular (`loop`), palanca de freno (`break`), parada a parada (`for`) | Depósito de tranvías con agujas y vía circular | Swing rítmico con clarinete; cables zumbando, campanas, ruedas en curva |
| 5 | **El Puerto** | 4.1 | *Ownership*, pila y montículo, mover, `Copy`, `clone`, liberar, `String` | La llave patentada y la taquilla de la consigna | La consigna del muelle | Bandoneón lento y metales graves; olas, gaviotas, sirena de niebla, cadenas |
| 6 | **El Archivo Municipal**, sala «Ventanillas de consulta» | 4.2 | Referencias, `&` y `&mut`, reglas de préstamo, referencias colgantes | Pase de visita (muchos a la vez) y pase de obra (uno solo, puerta cerrada) | Ventanillas y ficheros | Cuarteto de cuerda en pizzicato; silencio de biblioteca, pasos, hojas, reloj |
| 6 | **El Archivo Municipal**, «Sala de recortes» | 4.3 (y 8.2) | *Slices*, `&str`, texto en UTF-8 | La ventanilla que enmarca un tramo: un recorte | Mesas de recortes de prensa, tijeras y teletipo | La misma que la otra sala |
| 7 | **La Jefatura** | 5 | `struct`, métodos, `impl`, `&self`, funciones asociadas | El formulario (la definición) y la ficha rellena (la instancia); los métodos son los sellos que se le aplican | Comisaría central, sala de fichas | Ostinato de contrabajo y caja con escobilla; máquinas de escribir, teléfono de baquelita |
| 8 | **Casino Oriente** | 6 (y 19.3) | `enum`, `Option`, `match` exhaustivo, `if let`, `let else` | Selector rotativo (una sola posición a la vez) y rampas clasificadoras (`match`: una rampa por variante) | Casino con ruleta | Bolero con trompeta con sordina; ruleta, fichas, murmullo de sala |
| 9 | **El Ayuntamiento** | 7 (y 14) | Paquetes, *crates*, `mod`, `pub`, rutas, `use` | El organigrama: departamentos (módulos), ventanilla de «Atención al público» (`pub`), despachos privados por defecto | Laberinto de departamentos | Marcha irónica con tuba; sellos de goma, ventanillas, pasos en mármol |
| 10 | **Gran Hotel Continental** | 8 | `Vec`, `String` en UTF-8, `HashMap` | Estante extensible (`Vec`, se muda cuando se llena), cinta de teletipo (`String`), guardarropa con resguardos (`HashMap`) | Recepción, consigna y guardarropa del hotel | Trío de jazz de salón; ascensor de reja, timbre de recepción, piano |
| 11 | **Correos y Telégrafos** | 9 | `panic!`, `Result`, `unwrap`, `expect`, el operador `?` | El apartado (hay carta o no: `Option`) y el telegrama (llegó bien o trae el motivo del fallo: `Result`); `?` devuelve el telegrama de error a quien lo encargó | Central de correos con tubos neumáticos | Percusión en ritmo de morse y cuerdas; tubos neumáticos, clasificadoras |
| 12 | **Barrio de los Gremios** | 10.1 y 10.2 (y 18.2) | Genéricos, *traits*, límites de *trait* | Insignia de gremio (*trait*: la promesa de saber hacer algo) y molde ajustable (genéricos) | Casas gremiales con insignias en la puerta | Percusión de forja; fragua, yunque, fuelles |
| 13 | **La Torre del Reloj** | 10.3 | *Lifetimes*, anotaciones, elisión, `'static` | Cintas de tiempo junto al código e hilos de latón que atan entradas y salida | Maquinaria de la torre en la plaza mayor | Celesta sobre el tictac; engranajes enormes, palomas |
| 14 | **La Maqueta** | 11 | `#[test]`, `assert!`, `assert_eq!`, `should_panic`, `cargo test` | El ensayo del golpe en la maqueta: verde si sale, rojo si no | Almacén abandonado con una maqueta a escala del Banco | Vibráfono minimalista; almacén vacío, goteras, tiza |
| 15 | **La Conservera del Muelle** | 13 | *Closures*, captura, iteradores, `map`, `filter`, `sum`, `collect`, pereza | Cinta transportadora (no se mueve hasta que alguien recoge al final) y navaja con bolsillo (*closure* que se lleva cosas de su entorno) | Fábrica de conservas con cintas transportadoras | Patrón mecánico en bucle con marimba y metal; cintas, vapor, latas |
| ★ | **Banco Central de Herrumbre** | 12 y todo el Libro | Un programa de línea de órdenes completo | Todas a la vez; la cámara de los 15 pestillos | Vestíbulo y cámara acorazada | Big band con el motivo completo; silencio con presión, latido del gran mecanismo. En el giro, el motivo solo en piano, más lento |

El tema principal, «El golpe del siglo», se construye sobre un motivo de cuatro notas que imita una
combinación: cuatro tics del dial. Cada distrito lo reharmoniza y le cambia los instrumentos, de modo
que la ciudad suena a una sola pieza. Dentro de cada distrito la música **crece contigo**: la base
suena siempre, la armonía entra al empezar una caja, la melodía cuando la mitad de las ruedas están
alineadas y la orquesta completa solo en la apertura. Cuando lees, la música se aparta (baja 8 dB).

### 1.9.2 Estructura de cada parada

| Parada | Capítulo del temario | Llaves (conceptos) | Cajas obligatorias (ruedas) | Caja blindada | Caja del distrito | Lugares integrados | Personajes nuevos | Duración [estimación] |
|---|---|---|---|---|---|---|---|---|
| 0 | 0 «La entrevista» | 9 | Taquilla de la estación (juego clásico) + hucha 4 + hucha 4 | No | `J00` «La prueba de la banda» | El andén (la entrevista del Jefe); la taquilla de la consigna | El Jefe, el Escribano, la inspectora | 30-45 min |
| 1 | 1 | 9 | 4 + 5 + 5 | Sí | `J01` «La hucha del quiosco» | Bar La Ganzúa; el quiosco | Reme, Ferro, el Tuerto | 1 h |
| 2 | 2 | 9 | 4 + 5 + 5 | Sí | `J02` «El tasador» | Casa de empeños y subastas del tasador | El Palanca | 1,5 h |
| 3 | 3 | 8 | 4 + 5 + 5 | Sí | `J03` «Las herramientas del cerrajero» | El taller del cerrajero; fachada de la Relojería La Puntual | | 1 h |
| 4 | 4 | 10 | 4 + 5 + 5 | Sí | `J04` «La ronda del vigilante» | La garita del vigilante | | 1,5 h |
| 5 | 5 | 9 | 4 + 5 + 5 | Sí | `J05` «El contrabando del muelle» | El muelle del contrabando | | 2 h |
| 6 (sala A) | 6 | 7 | 4 + 5 + 5 | Una para todo el distrito, mixta | `J06` «El pase de obra» (caja de la sala; no retira pestillo) | Ventanillas y ficheros | | 2 h |
| 6 (sala B) | 7 | 7 | 4 + 5 + 5 | (la misma) | `J07` «El último tramo» (retira el pestillo 6) | Mesas de recortes, tijeras y teletipo | | 1,5 h |
| 7 | 8 | 8 | 4 + 5 + 5 | Sí | `J08` «La ficha de la caja» | La sala de fichas | | 1,5 h |
| 8 | 9 | 10 | 4 + 5 + 5 | Sí | `J09` «La alarma del casino» | La sala de la ruleta | | 2 h |
| 9 | 10 | 8 | 4 + 4 + 4 | No | `J10` «El organigrama» | El despacho privado del plano maestro | | 1 h |
| 10 | 11 | 10 | 4 + 5 + 5 | Sí | `J11` «El inventario del hotel» | El guardarropa con el resguardo número 8 | | 2 h |
| 11 | 12 | 9 | 4 + 5 + 5 | Sí | `J12` «El interrogatorio» | La sala de telégrafos donde trabajó Reme | | 2 h |
| 12 | 13 | 9 | 4 + 5 + 5 | Sí | `J13` «El gremio de herramientas» | El retrato del maestro desaparecido; la fragua | | 2 h |
| 13 | 14 | 7 | 4 + 4 + 4 | No | `J14` «El archivista» | El ventanal sobre la plaza; el archivo de la torre | | 1,5 h |
| 14 | 15 | 9 | 4 + 4 + 4 | No | `J15` «Las chapuzas del Palanca» | La maqueta del Banco | | 1,5 h |
| 15 | 16 | 10 | 4 + 5 + 5 | Sí | `J16` «La cinta» | El primo de Ferro (escena secreta) | | 2 h |
| ★ | Proyecto final | Todas | 6 fases, `PF1` a `PF6` | No | «La caja del siglo no se abre: se escribe» | El taller de Ferrán dentro de la cámara; la nueva cámara de la ciudad | | 4-6 h |
| **Total** | **17 capítulos y el proyecto** | **148** | **226 ruedas obligatorias** | **12 cajas, 72 ruedas** | **17 cajas del distrito** y 6 fases | | | **Unas 31 h** |

Las cajas se abren en orden fijo: cada una abre la siguiente. El contador cuenta la caja del distrito,
porque hace falta para retirar el pestillo («Caja 2 de 4»); la caja blindada va aparte («Caja
blindada: sin abrir»). En el prólogo, la taquilla de la estación cuenta como caja 1 de 4 (K103)
[usuario FP12]. La caja del distrito se **monta** con piezas en la web y se **escribe** con
código real en escritorio.

### 1.9.3 Las paradas, una a una

**Parada 0. Estación del Norte (prólogo).** Llegas en el tren nocturno con una maleta y una carta de
recomendación. El Jefe te espera en el andén: «Llegas tarde. El tren de la noche nunca llega tarde,
así que la culpa es tuya.» Te pide abrir una taquilla de la consigna «para ver cómo piensas»: es el
juego de adivinar del Revientacajas de terminal, con interfaz nueva. Después aprendes qué es un
programa **leyendo**, sin escribir todavía: un plan es una lista, el Escribano lee la receta, `fn
main` es la puerta, los comentarios son notas para humanos. En la escena «Cuando el Escribano dice no»
conoces a los dos que traen los errores: el Escribano (antes de ejecutar) y la inspectora Montero
(después). La caja del distrito, «La prueba de la banda», te da el carné. Detalle para quien mire
bien: el Jefe abre la consigna **sin mirar el número**.

**Parada 1. Barrio de los Casilleros.** Primeros trabajos de verdad. En el Bar La Ganzúa conoces a
Reme y a su cangrejo de cuerda, Ferro, y en la esquina, al Tuerto con su carrito. Reme te explica por
qué la ciudad se llama así. Los casilleros de la oficina de apartados enseñan las variables: una
etiqueta, un valor dentro; lacrado si no puede cambiar, con tapa si lleva `mut`. La caja del
distrito es la hucha del quiosco. Al terminar esta parada se abre el **golpe del día**.

**Parada 2. Mercado de Pesos y Medidas.** El Palanca aparece reventando una báscula: le metió más
peso del que cabía, que es lo que le pasa a un número cuando se desborda. Cada tipo es un molde de
tamaño fijo: un `u8` no puede guardar 300. La caja del distrito ocurre en la casa de empeños del
tasador, con su martillo de subastas. En el plan del Jefe de esta parada se le ve una quemadura de
fragua en la muñeca.

**Parada 3. Calle de los Oficios.** Talleres de relojero, sastre y cerrajero. Una función es un
taller: lo que entra por la ventanilla (parámetros, con su tipo), lo que sale por el mostrador
(retorno), y lo último sin punto y coma es lo que se entrega. Aquí está la fachada de la **Relojería
La Puntual**: en su trastienda vive el Jefe, y allí quedarán tus trofeos.

**Parada 4. Cocheras del Tranvía.** El Palanca deja un tranvía dando vueltas sin fin en la vía
circular: un `loop` sin `break`. Aprendes a desviar (`if`), a repetir (`loop`, `while`, `for`) y a
frenar. La inspectora sigue el rastro del Palanca. Y aquí se cierra el primer círculo: el juego de
adivinar que jugaste en la estación ahora lo **programas**, porque ya sabes lo necesario.

**Parada 5. El Puerto.** El corazón del temario. Cada taquilla de la consigna del muelle tiene una
sola llave, patentada: si se la das a otro, la taquilla ya no es tuya. Es el *ownership* (la
propiedad) de Rust. Aquí está la lámina estrella del juego, la de la pila y el montículo, y el
minijuego «Carga del furgón». Descubres que el Banco Central guarda «algo de Ferrán».

**Parada 6. El Archivo Municipal.** Buscáis los planos del Banco. En la sala «Ventanillas de
consulta» aprendes a prestar sin entregar: un **pase de visita** (`&`) deja mirar a muchos a la vez;
un **pase de obra** (`&mut`) deja cambiar a uno solo, y mientras dura nadie más entra. En la «Sala de
recortes», un *slice* es un recorte de prensa: un trozo de algo mayor, prestado. Aquí la `ñ` de un
texto puede cortarse por la mitad y la inspectora llega con su linterna. Desde esta parada, algunas
ruedas de cada caja vienen de paradas anteriores.

**Parada 7. La Jefatura.** Cambias tu ficha policial. Un *struct* es un formulario en blanco y una
instancia es la ficha rellena. La inspectora te pilla... y te deja ir: «Tu ficha está bien rellena.
La del Palanca, no.» En una escena breve, el Escribano llama «maestro» al Jefe. Nadie lo comenta.

**Parada 8. Casino Oriente.** El Palanca se juega su parte en la ruleta. Un *enum* es un selector
rotativo: una sola posición a la vez. Un `match` es una rampa clasificadora con una salida por cada
variante, y el Escribano no deja abrir si falta alguna. Minijuego: «Las puertas del `match`». Al
terminar se abren a la vez dos paradas: el Ayuntamiento y el Gran Hotel. Puedes elegir el orden.

**Parada 9. El Ayuntamiento.** Un laberinto de departamentos donde todo es privado salvo la ventanilla
de «Atención al público» (`pub`). Los módulos son el organigrama. Consigues el plano maestro en un
despacho privado. Es una parada corta: tres cajas de cuatro ruedas.

**Parada 10. Gran Hotel Continental.** La llave del director está en el guardarropa, con el resguardo
número 8. Un `Vec` es un estante que se muda cuando se llena; un `String` es una cinta de teletipo de
bytes en UTF-8; un `HashMap` es un guardarropa con resguardos.

**Parada 11. Correos y Telégrafos.** Interceptáis un telegrama con el horario de la cámara, en la sala
de telégrafos donde trabajó Reme. `Option` es el apartado: hay carta o no. `Result` es el telegrama:
llegó bien o trae el motivo del fallo. El Palanca hace `unwrap()` sobre un apartado vacío y llega la
inspectora con su linterna: «¿Y yo qué sabía que el telegrama venía vacío?» Al terminar se abren el Barrio de los
Gremios y La Maqueta.

**Parada 12. Barrio de los Gremios.** El gremio de cerrajeros te reconoce. Un *trait* es una insignia
de gremio: la promesa de saber hacer algo. Los genéricos son un molde ajustable. En la casa del gremio
cuelga el retrato de un maestro desaparecido hace veinte años, con un bastón de empuñadura en forma
de llave. El mismo bastón que lleva el Jefe.

**Parada 13. La Torre del Reloj.** Sincronizáis el golpe en la maquinaria de la torre. Los
*lifetimes* se ven como cintas de tiempo junto al código e hilos de latón que atan la referencia que
sale a las que entran. Minijuego: «El turno de guardia». Si miras por el ventanal, ves al Jefe y a la
inspectora hablando en la plaza como viejos conocidos.

**Parada 14. La Maqueta.** En un almacén abandonado hay una maqueta a escala del Banco. Ensayáis el
golpe con pruebas: cada prueba es un ensayo, verde si sale, rojo si no. Montero lo resume: «Yo no me
fío: compruebo.» El Palanca se une a regañadientes y descubre que ensayar no es tan mala idea. La caja
del distrito consiste en arreglar sus chapuzas.

**Parada 15. La Conservera del Muelle.** El Palanca intenta un atajo «inseguro» y deja el barrio a
oscuras; tú lo arreglas. Un iterador es una cinta transportadora que no se mueve hasta que alguien
recoge al final. Una *closure* es una navaja con bolsillo: una función sin nombre que se lleva cosas
de su entorno. Hay una escena secreta con el primo de Ferro. Esta parada exige la Torre y La Maqueta.

**★ Banco Central de Herrumbre.** La cámara tiene 15 pestillos y cada distrito que terminaste retiró
uno. Dentro te espera el giro (apartado 1.11) y el último reto: escribir tu propia cerradura.

### 1.9.4 La temporada 2

Después de la versión 1.0, la Línea 1 puede prolongarse con tres distritos más [U19]. No añaden
pestillos: el Banco Central sigue teniendo 15.

| Parada | Distrito | Libro | Metáfora |
|---|---|---|---|
| 16 | Los Muelles de la Grúa | 15 | `Box` (una taquilla para lo que no cabe en la bandeja), `Rc` (un llavero de copias que cuenta el conserje), `RefCell` (pases que revisa la inspectora **al ejecutar**) |
| 17 | La Central Telefónica | 16 | Hilos (cuadrillas de operadoras), canales (tubo neumático: muchas bocas de envío, una de recepción), `Mutex` (la única llave del cuarto de control) |
| 18 | El Hipódromo | 17 | *Futures* (un boleto que no vale nada hasta que corre la carrera), `.await` (esperar en la ventanilla de cobro) |

Más detalle: [canon, c.1 a c.3](plan/canon.md#c-tabla-maestra-paradas-temario-libro-conceptos-metáforas-y-cajas-del-distrito),
[dirección creativa, §2.2](plan/secciones/direccion-creativa.md#22-los-distritos-el-temario-hecho-ciudad),
[dirección creativa, §8.4 Música](plan/secciones/direccion-creativa.md#84-música)
y [pedagogía, §3.1](plan/secciones/pedagogia-temario.md#31-vista-general).

---

## 1.10 El plano de Herrumbre

El selector de distritos es **el plano de la Línea 1** (pantalla P05, ruta `/plano`). Tiene dos vistas:

- **Vista Plano.** Un esquema de la línea con sus paradas en orden. Es una lista ordenada que se
  maneja entera con teclado y lector de pantalla. Cada parada es un disco de esmalte con un anillo
  dividido en muescas, una por caja obligatoria, y una muesca discontinua para la caja blindada.
- **Vista Ciudad.** Un render ilustrado de Herrumbre, de día o de noche, con un punto activo sobre el
  edificio de cada distrito. Las ventanas se encienden según las cajas abiertas y una mancha de óxido
  en el tejado señala llaves que piden repaso. Se mueve arrastrando o con botones visibles (nada exige
  arrastrar ni pellizcar). La tecla `V` cambia de vista.

Junto al plano, la ficha del distrito elegido dice qué se aprende, el capítulo del Libro, el estado
de cada caja y de cada llave, y ofrece «Seguir en El Puerto» o «Leer el plan del Jefe».

![Plano de Herrumbre en modo noche, vista Plano: arriba la placa «Plano de Herrumbre», las pestañas Plano y Ciudad, 340 monedas y la tira de 15 pestillos de la cámara (4 retirados); en el centro la Línea 1 serpentea por las paradas 0 a 15 y la estrella del Banco Central, con la parada 5 marcada «Estás aquí»; a la derecha, la ficha de El Puerto con sus cajas y llaves](plan/maquetas/capturas/plano-noche.png)

*Plano de Herrumbre, modo noche. La parada 5 (El Puerto) está en curso.*

![El mismo plano en modo día, con fondo celadón y la línea en bronce](plan/maquetas/capturas/plano-dia.png)

*El mismo plano en modo día.*

![El plano en la pantalla de un móvil: una sola columna con la lista de paradas y el botón para seguir abajo](plan/maquetas/capturas/movil-plano-dia.png)

*En el móvil, una sola columna; tocar una parada abre su ficha como hoja inferior.*

Las capturas son de la maqueta `plan/maquetas/plano.html`, anterior al canon. Cambia el enlace «Leer
el briefing otra vez», que pasa a **«Leer el plan del Jefe»**. La maqueta muestra «3 de 3 cajas» en
la parada 0, y ya no vale: la taquilla de la estación cuenta como caja 1 (K103) [usuario FP12], así
que el prólogo tiene 4 cajas (taquilla, dos huchas y `J00`) y su anillo, 4 muescas, como las demás
paradas. La maqueta se corrige en la tarea FP3 (apartado 1.15).

### 1.10.1 La geografía de la ciudad

La vista Plano es un esquema; la vista Ciudad respeta esta geografía, que también usan las
ilustraciones y las escenas.

```text
                                     N
 ┌────────────────────────────────────────────────────────────────────────────────────┐
 │  0 Estación del Norte ═══ vía del tren nocturno ════════════════════════════════   │
 │       │                                                                            │
 │       1 Barrio de los ──── 2 Mercado de Pesos ──── 4 Cocheras del Tranvía          │
 │         Casilleros           y Medidas                   │                         │
 │             │                    │                       │                         │
 │             └──── 3 Calle de ────┘                       │                         │
 │                   los Oficios                            │                         │
 │                                                          │                         │
 │  6 Archivo ──── 7 Jefatura ──── 9 Ayuntamiento      13 Torre del Reloj             │
 │    Municipal         │                │              (plaza mayor)                 │
 │      ▲               8 Casino ────────┴──── ★ Banco Central ──── 10 Gran Hotel     │
 │      │                 Oriente                  ▲                     │            │
 │      │          12 Barrio de los ───────────────┘    14 La Maqueta   11 Correos    │
 │      │             Gremios                          (almacén)       y Telégrafos   │
 │      │                                                                             │
 │ ~~~~ 5 El Puerto ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ 15 La Conservera ~~~~~~~~~~~ │
 │ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ mar ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ │
 └────────────────────────────────────────────────────────────────────────────────────┘
```

La Estación del Norte queda arriba, junto a la vía del tren por el que llegas; el mar y los muelles
(el Puerto y la Conservera), abajo; el Banco Central, en el centro de todo, como una promesa que se
ve desde cualquier parada.

### 1.10.2 Cómo se abren las paradas

El orden recomendado es el lineal del Libro, con dos ramas para dar autonomía: tras Casino Oriente se
abren a la vez el Ayuntamiento y el Gran Hotel; tras Correos, el Barrio de los Gremios y La Maqueta.
Una parada también se abre al **convalidarla** con la prueba de acceso.

```mermaid
flowchart LR
  P0["0 Estación<br/>del Norte"] --> P1["1 Casilleros"] --> P2["2 Mercado"] --> P3["3 Oficios"] --> P4["4 Cocheras"]
  P4 --> P5["5 El Puerto"] --> P6["6 Archivo Municipal<br/>(dos salas)"] --> P7["7 Jefatura"] --> P8["8 Casino Oriente"]
  P8 --> P9["9 Ayuntamiento"]
  P8 --> P10["10 Gran Hotel"]
  P10 --> P11["11 Correos"]
  P11 --> P12["12 Gremios"] --> P13["13 Torre del Reloj"]
  P11 --> P14["14 La Maqueta"]
  P13 --> P15["15 Conservera"]
  P14 --> P15
  P9 --> BC["★ Banco Central<br/>15 pestillos"]
  P15 --> BC
```

**Nunca se bloquean:** el repaso, la práctica de llaves ya talladas, el Cuaderno, el glosario, los
enlaces al Libro, los ajustes y el modo clásico. El Banco exige los 15 pestillos.

### 1.10.3 Estados de una parada y de un pestillo

| Estado | Cómo se ve en el plano | Texto |
|---|---|---|
| Terminada | Disco relleno, anillo completo | «4 de 4 cajas» |
| En curso | Anillo de latón | «Estás aquí» |
| Disponible, sin empezar | Contorno con anillo vacío | «Empieza aquí» o, en las ramas, «Disponible. Puedes elegir el orden» |
| Cerrada | Solo contorno; su ficha se puede leer | «Se abre al terminar El Puerto» |
| Sin servicio todavía [usuario U05] | Contorno, como «Cerrada», y una tablilla colgada con una raya: la forma, no el color, lo distingue. Su ficha se puede leer, sin botón para empezar. Solo en las versiones que no publican todas las paradas (en la `v0.1`, de la 3 a la 15) | «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.» Solo la primera lo dice en pantalla; las demás, solo al lector de pantalla («Parada 3, Calle de los Oficios: sin servicio todavía.»). El Banco Central conserva «Se abre con los 15 pestillos» |
| Convalidada [usuario FP13] | Disco sin rellenar, con el anillo de sus cajas reales (0 de 4 al convalidar) y un sello propio junto al disco: sello redondo con ✓, que se distingue por la forma y no solo por el color. No parece terminada: el pestillo sigue echado hasta abrir la caja del distrito, y al abrirla pasa a «Terminada» | «Convalidada. El pestillo pide su caja del distrito.» Nombre accesible: «Parada 5, El Puerto: convalidada con la prueba de acceso, 0 de 4 cajas.» |
| Con llaves que piden repaso | Icono de mancha de óxido (forma propia, no solo color) | «2 llaves oxidadas» |

| Pestillo | Qué significa |
|---|---|
| Echado (hierro) | El distrito no está terminado |
| Retirado (luz de sodio) | La caja del distrito está abierta |
| Retirado y dorado | Todas las llaves del distrito han estado pulidas alguna vez. Es el reconocimiento del distrito: no hay rangos por distrito |

Más detalle: [dirección creativa, §2.3](plan/secciones/direccion-creativa.md#23-el-plano-de-herrumbre),
[UX, P05](plan/secciones/ux-pantallas-y-componentes.md#p05-plano-de-la-línea-1-vista-plano-y-vista-ciudad),
[canon, c.4 Desbloqueo](plan/canon.md#c4-desbloqueo)
y [sistemas, §4.4](plan/secciones/sistemas-de-juego.md#44-desbloqueo-de-distritos-lineal-con-atajos).

---

## 1.11 Arco narrativo y giro

La historia acompaña al temario sin estorbarlo: cada acto coincide con un bloque del Libro y cada
escena es corta, se avanza a mano y se puede saltar. Debajo de la comedia hay un misterio que se
resuelve al final: ¿quién es de verdad el Jefe y qué hay dentro del Banco?

```mermaid
flowchart LR
    P["Prólogo<br/>Estación del Norte<br/>llegas a Herrumbre"] --> A1
    subgraph A1["Acto I: el oficio (paradas 1 a 4)"]
      direction TB
      a1["Primeros trabajos con el Jefe<br/>conoces a Reme, Ferro y el Tuerto"]
      a2["Aparece el Palanca y su caos<br/>Montero sigue su rastro"]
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
      c1["Hotel, Correos, Gremios, Torre:<br/>llave, horario, gremio, sincronía"]
      c2["La Maqueta: ensayo general<br/>la Conservera: la ruta de escape"]
    end
    A3 --> F["El golpe del siglo<br/>la cámara del Banco Central"]
    F --> G["El giro: el Jefe es Ferrán<br/>dentro no hay dinero: hay un taller"]
    G --> R["Reto final:<br/>escribe tu propia cerradura"]
    R --> E["Epílogo:<br/>maestro cerrajero de Herrumbre"]
    E --> N["Noches libres"]
```

### 1.11.1 Los actos

| Parte | Paradas | Qué pasa en la historia | Qué se aprende | Tono |
|---|---|---|---|---|
| Prólogo | 0 | Llegas en el tren nocturno, el Jefe te entrevista en el andén, abres la taquilla de la consigna y ganas el carné de la banda | Qué es un programa, leer código, compilar frente a ejecutar, leer un error | Misterio bajo la lluvia |
| Acto I: el oficio | 1 a 4 | Trabajos pequeños. Conoces a Reme, Ferro y el Tuerto. El Palanca revienta una báscula y deja un tranvía dando vueltas. Montero sigue su rastro | Variables, tipos, funciones y control de flujo | Comedia de barrio |
| Acto II: las reglas | 5 a 9 | En el Puerto descubres que el Banco guarda «algo de Ferrán». Buscáis los planos en el Archivo, cambias tu ficha en la Jefatura, el Palanca se juega su parte en el Casino y consigues el plano maestro en el Ayuntamiento | *Ownership*, préstamos, *slices*, *structs*, *enums*, módulos | Tensión que crece |
| Acto III: el plan | 10 a 15 | La llave del director en el guardarropa del Hotel, el horario de la cámara en un telegrama, el reconocimiento del gremio y el retrato del maestro desaparecido, la sincronización en la Torre, el ensayo en la Maqueta y el apagón de la Conservera | Colecciones, errores, genéricos y *traits*, *lifetimes*, pruebas, *closures* e iteradores | Preparativos del golpe |
| Final | ★ | La cámara, el giro, el reto final y el epílogo | Todo integrado en un programa | Emoción contenida |

### 1.11.2 El prólogo, escena a escena

El prólogo es para quien nunca ha programado. Dura de 30 a 45 minutos y **no se escribe código
todavía: se lee**. Al terminarlo, la persona sabe explicar qué es un programa, qué hace el
compilador, dónde empieza un programa en Rust, predecir la salida de un programa de hasta 6 líneas y
distinguir un error al compilar de uno al ejecutar.

| Escena | Título | Qué se aprende | Cómo se juega |
|---|---|---|---|
| Llegada | «Llegas tarde» | Quiénes son el Jefe y la banda | Escena de diálogo; eliges el tono de tu respuesta |
| Taquilla | La taquilla de la consigna | Nada de Rust todavía: pensar con método | El juego de adivinar del Revientacajas de terminal (`#`, `~`, `.`) |
| 0.1 | «Un plan es una lista» | Un programa son instrucciones en orden; el ordenador no adivina intenciones | Ordenar tarjetas del plan del golpe, con una tarjeta trampa: «Hacer lo que haga falta» |
| 0.2 | «El Escribano lee la receta» | Código fuente frente a programa; compilar es traducir y revisar | Lámina del Escribano y una pregunta |
| 0.3 | «Tu primer programa» | `fn main() { ... }`, `println!`, comillas, punto y coma, llaves | Señalar en el código dónde empieza y qué se imprime |
| 0.4 | «Notas para humanos» | Los comentarios `//` no hacen nada | Predecir la salida |
| 0.5 | «Cuando el Escribano dice no» | Error al compilar (el Escribano) frente a error al ejecutar (la inspectora) | Clasificar situaciones; primera ficha del Escribano |
| 0.6 | «Una caja con nombre» | Avance: `let botin = 10;` y `{botin}` dentro de `println!` | Predecir qué imprime |
| 0.7 | «Leer antes de escribir» | Leer código en cinco pasos | Mover un marcador línea a línea y decir qué hace cada una |
| `J00` | «La prueba de la banda» | Todo el prólogo | Web y escritorio: predecir la salida exacta, ordenar líneas con dos trampas y teclear sin fichas las líneas clave del cartel |

El primer programa que se lee:

```rust
fn main() {
    println!("Bienvenido a Herrumbre");
    // Esta línea es una nota para humanos
    println!("La consigna abre a medianoche");
}
```

Imprime dos líneas, «Bienvenido a Herrumbre» y «La consigna abre a medianoche». El comentario no se
imprime: es la primera concepción errónea que el juego desmonta.

### 1.11.3 El golpe del siglo y el giro

La cámara del Banco Central tiene 15 pestillos. Cada distrito terminado retiró uno. Con el último, la
apertura completa (2,6 segundos, la más larga del juego) abre la cámara.

**Dentro no hay dinero.** Hay un taller: una mesa, herramientas, una cerradura a medio hacer y el
Libro abierto por la última página. El Jefe se quita los guantes por primera vez. Es **Aurelio
Ferrán**: construyó todas las cajas de la ciudad, se está haciendo mayor y necesitaba a alguien que
no las forzara, que las entendiera. Montó «el golpe del siglo» para encontrarlo. La inspectora lo
sabía desde la Torre del Reloj.

**Por qué funciona.** El giro convierte la historia en lo que el juego quería desde el principio:
pasar de **abrir** cerraduras a **construirlas**, de resolver retos a escribir código propio. El
último reto no es otro examen: es la transferencia de todo lo aprendido a un programa real. «El
golpe del siglo no es abrir esta caja. Es escribir la siguiente.»

### 1.11.4 Pistas sembradas del giro

Para que el giro se sienta justo, se siembran seis pistas que solo se entienden al volver a mirarlas.
Cada una es un detalle que se puede «Mirar de cerca». Quien encuentre las seis antes del final gana
la insignia secreta **«Leer el plano»** (pan de oro).

| # | Pista | Dónde | Cómo se ve |
|---|---|---|---|
| 1 | El Jefe abre la consigna de la estación **sin mirar el número** | Prólogo, Estación del Norte | En la escena de llegada |
| 2 | Nunca se quita los guantes; asoma una **quemadura de fragua** en la muñeca | Plan del Jefe del Mercado de Pesos y Medidas (parada 2) | En el texto de la página 8, en un detalle aparte |
| 3 | Su reloj de bolsillo lleva grabado **«F. y Cía.»**, igual que todas las cerraduras | Cualquier escena en que lo saca | En el reloj, de cerca |
| 4 | El Escribano se dirige a él **una sola vez** como «maestro». Nadie lo comenta | La Jefatura (parada 7) | En el diálogo |
| 5 | El **retrato del maestro desaparecido** lleva el mismo bastón con empuñadura en forma de llave | Barrio de los Gremios (parada 12) | En la casa del gremio |
| 6 | Por el ventanal, el Jefe y la inspectora hablan en la plaza **como viejos conocidos** | La Torre del Reloj (parada 13) | Si miras por el ventanal |

### 1.11.5 El reto final: escribir tu propia cerradura

«La caja del siglo no se abre: se escribe.» El proyecto final integra todo el temario en un programa
de línea de órdenes, al estilo del proyecto del capítulo 12 del Libro. Son seis fases y se puede dejar
a medias y retomar desde el plano (el Banco queda «En curso»). Dura de 4 a 6 horas [estimación].

| Fase | Nombre | Qué se construye | Cómo se valida |
|---|---|---|---|
| `PF1` | La cerradura | El tipo que representa una pista: exacto, desplazado o ausente, que se muestra como `#`, `~` o `.` | Pruebas ocultas |
| `PF2` | Las pistas | La función que compara el secreto con un intento y devuelve las pistas | Pruebas ocultas y al menos 4 pruebas propias |
| `PF3` | La entrada | Leer una combinación y explicar con un error claro por qué no vale | Pruebas ocultas |
| `PF4` | La caja | Un *struct* con el historial y los intentos, y un método para probar que devuelve un `Result` | Pruebas ocultas |
| `PF5` | El chivato | Un programa que busca palabras en la radio de la policía: argumentos, lectura de un archivo, una variable de entorno, errores por la salida de errores y código de salida | Pruebas que ejecutan el programa |
| `PF6` | El gran golpe | **Tu cerradura dentro del juego**: el juego juega el atraco al Banco con tu programa. Si responde distinto que la cerradura del Jefe, salta la alarma y se muestra el caso | Una partida completa sin discrepancias |

Las fases 1 y 2 te piden programar exactamente la cerradura del Revientacajas de terminal, la misma
que abriste en la taquilla de la estación. En escritorio, todo se compila con tu propio `rustc` en el
taller; la fase 6 ejecuta tu cerradura como un módulo WASM aislado, que recibe cada intento y responde
con las pistas. En la web, cada fase se resuelve montando piezas, completando huecos y prediciendo, y
el atraco final se juega con la cerradura de referencia; al terminar, una invitación clara a
instalar la versión de escritorio para escribirlo de verdad.

### 1.11.6 Epílogo y noches libres

Tu cerradura se instala en la nueva cámara de la ciudad. El Palanca pasa a ser tu primer aprendiz (y
sigue siendo tu rival). Superar el reto final, en la web o en escritorio, da el **rango 12**: «Llave
maestra de Herrumbre» («Maestra cerrajera de Herrumbre» o «Maestro cerrajero de Herrumbre», según el
trato elegido). Abrir la cámara da la insignia **«El golpe del siglo»**; escribir y compilar tu
cerradura en escritorio, **«La siguiente caja»**. Las dos son de pan de oro.

Después de los créditos, la portada pasa a **Noches libres**: repaso, golpe del día, práctica, taller,
cajas pendientes y repetir cualquier caja. La ciudad queda iluminada según tu llavero: un distrito con
todas sus llaves sin óxido tiene todas sus ventanas encendidas.

### 1.11.7 Cómo se cuentan las escenas

| Regla | Cómo se cumple |
|---|---|
| Contar sin quitar el control | Frases cortas en bocadillos con el nombre del personaje; se avanza con «Siguiente», `Intro` o `Espacio` |
| Siempre se puede saltar | «Saltar la escena» está disponible siempre, también la primera vez. Solo el giro pide confirmación: «Es el final de la historia. ¿Saltarla igualmente?» |
| Nada se pierde al saltar | «Ver lo que se ha dicho» guarda la escena entera como una lista de nombre y frase |
| Quien juega participa | En algunos bocadillos eliges el tono de tu respuesta: prudente, chulesco o curioso. No cambia la dificultad ni el contenido |
| Accesible | Cada frase se anuncia al lector de pantalla con el nombre del personaje. El texto aparece entero por defecto; «letra a letra» es un ajuste |
| Sin voces por ahora | El texto, con subtítulos de sonido, cubre la accesibilidad; cada personaje tiene una firma sonora hecha con efectos [U16] |

**Cómo se escriben.** Cada escena es un archivo de texto, `contenido/distritos/<distrito>/escenas/<id>.md`:
una cabecera con su `titulo` y `cuando` sale, y dentro diálogos, elecciones de tono, acotaciones, preguntas y
detalles en los que fijarse. `cargo xtask contenido` avisa si falta algo: hay un solo giro y un solo epílogo, y
cada pista del giro se siembra una vez, en una escena o en un plan del Jefe.

**Cuándo salen.** El núcleo ofrece como mucho una por parada, en este orden: la de llegada, la que va tras una
caja, el giro, la de antes de la caja del distrito, la de terminarlo y el epílogo. Verla y saltarla es lo mismo:
ninguna cierra el paso a una caja, y el tono elegido no se guarda. Quien ya iba por delante cuando se añadió una
escena de llegada la verá al volver a esa parada.

Más detalle: [dirección creativa, §2.4 Arco narrativo](plan/secciones/direccion-creativa.md#24-arco-narrativo),
[§2.5 Pistas sembradas](plan/secciones/direccion-creativa.md#25-pistas-sembradas-del-giro),
[pedagogía, §2 Capítulo 0](plan/secciones/pedagogia-temario.md#2-capítulo-0-la-entrevista-para-quien-nunca-ha-programado),
[pedagogía, §7.5 Proyecto final](plan/secciones/pedagogia-temario.md#75-proyecto-final-el-golpe-del-siglo-banco-central),
[UX, P04 Escena de diálogo](plan/secciones/ux-pantallas-y-componentes.md#p04-escena-de-diálogo-prólogo-giro-escenas-de-distrito)
y [UX, P30](plan/secciones/ux-pantallas-y-componentes.md#p30-el-golpe-del-siglo-final).

---

## 1.12 Personajes

Cada personaje tiene un **papel pedagógico** concreto: nadie está de adorno. También tiene un **color
firma** de la paleta, que se repite a propósito en las láminas, y una **firma sonora** que lo
anuncia aunque no se le vea.

### 1.12.1 El reparto de un vistazo

| Personaje | Quién es | Qué enseña o hace en el juego | Primera aparición | Color firma | Firma sonora | Muletilla |
|---|---|---|---|---|---|---|
| **El jugador** (alias; por defecto, «Gato») | Recién llegado a Herrumbre, aprendiz de la banda | Es quien aprende: su Cuaderno recoge apuntes y su llavero muestra lo que domina | Parada 0 | El de su pañuelo | Sus propios clics en el dial | Ninguna |
| **El Jefe** (Aurelio Ferrán) | Organiza el golpe del siglo. Mentor distante. Es el giro | Da **el plan del Jefe** de cada distrito: concepto, metáfora, ejemplo y regla. Cita el Libro | Parada 0 | Esmalte profundo y latón | Tictac de su reloj de bolsillo [propuesta] | «Lo dice el Libro.» «Una caja no se fuerza: se entiende.» |
| **El Tuerto** (Tobías Lupiáñez) | Vende en el mercado negro | **La escalera de pistas**: estetoscopio, rayos X y chuleta. Vende maneras de mirar, nunca la solución | Parada 1 | Granate | Latido amortiguado del estetoscopio | «Yo vendo pistas, no milagros.» |
| **Reme** (Remedios Albiol, «la Telegrafista») | Compañera de banda, antigua telegrafista y ahora cerrajera | **La mentora durante los retos**: explica en llano, normaliza el error, da el refuerzo y propone «Bajar una marcha» | Parada 1 | Azul telégrafo | Golpes de morse [propuesta] | «Explícamelo como si yo fuera Ferro.» |
| **Ferro** | Cangrejo de cuerda de latón que construyó Reme | **El puntero de los consejos**: camina de lado y señala con la pinza lo que hay que mirar | Parada 1 | Latón | Clic-clic de cuerda | No habla |
| **El Palanca** (Rómulo Bravo) | Rival que compite por el mismo golpe | **Los antiejemplos**: su código es el que hay que arreglar | Parada 2 | Herrumbre | Golpe de palanqueta contra metal [propuesta] | «¿Leer el plano? Yo hago palanca.» |
| **La inspectora Montero** (Asunción Montero) | Persigue a la banda; al final, aliada y vieja conocida de Ferrán | **El tiempo de ejecución**: llega con los pánicos. Enseña las pruebas | Parada 0 (escena 0.5) | Gris azulado y luz de linterna | Clic de linterna y pasos | «Yo no me fío: compruebo.» |
| **El Escribano** | Autómata de latón que vive en cada cerradura | **Es `rustc`**: lee el código antes de dejar moverse el mecanismo y escribe los errores reales en su ficha | Parada 0 | Marfil de porcelana y latón | Mecanismo de relojería y rasgueo de pluma; sello «Conforme» | «Con su permiso: no compila.» «Conforme. Doy fe.» |

**Secundarios:**

| Personaje | Quién es | Dónde |
|---|---|---|
| El maestro desaparecido | Un retrato de hace veinte años. Es Ferrán de joven: pista del giro | Barrio de los Gremios |
| El sereno | Hace la ronda del modo contrarreloj con un farol que se va apagando. Modo opcional y apagado por defecto [U18] | La ronda del sereno |
| El primo de Ferro | Otro cangrejo de cuerda, en una escena secreta | La Conservera del Muelle |

### 1.12.2 Cómo se relacionan

```mermaid
flowchart LR
  JU["El jugador"] -- "aprendiz de" --> JE["El Jefe"]
  RE["Reme"] -- "compañera y mentora" --> JU
  RE -- "construyó a" --> FE["Ferro"]
  FE -- "señala para" --> JU
  TU["El Tuerto"] -- "vende pistas a" --> JU
  PA["El Palanca"] -- "rival de" --> JU
  MO["Inspectora Montero"] -- "persigue a" --> PA
  MO -. "vieja conocida de" .-> JE
  ES["El Escribano"] -- "vive en las cajas de" --> JE
  JE -. "es, de joven," .-> MD["El maestro desaparecido"]
  ES -- "revisa el código de" --> JU
```

### 1.12.3 El jugador

| | |
|---|---|
| Papel en la historia | Recién llegado a Herrumbre con una maleta y una carta de recomendación. Aprendiz de la banda |
| Papel pedagógico | Es quien aprende. Su **Cuaderno** recoge apuntes automáticos de cada concepto y su **llavero** muestra lo que domina |
| Alias | De 1 a 20 caracteres, con tildes y `ñ`. Si lo deja vacío, «Gato», y el Jefe lo dice: «Te llamaré Gato hasta que me digas otra cosa» |
| Trato | Neutro (por defecto), femenino o masculino. Cambia la concordancia de los textos que se refieren a la persona y los nombres de algunos rangos |
| Aspecto | Silueta con gorra o sombrero, bufanda y guantes de cuero; rostro poco detallado para que cualquiera se identifique. Tres siluetas sin género marcado |
| Pañuelo | Cuatro lisos gratis: **Latón** (por defecto), **Granate**, **Azul telégrafo** y **Cardenillo**. Los demás, por rango o en el mercado. Cada pañuelo lleva su nombre escrito: el color nunca va solo |
| Tono en los diálogos | Prudente, chulesco o curioso, elegido en algunas respuestas. No cambia la dificultad ni el contenido |
| Título | Una línea bajo el alias, ganada con insignias y rangos |

Todo se elige en una sola pantalla opcional, «Antes de subir al tren» (P03, ruta `/bienvenida`), en
la que todo viene ya relleno: «Ya está todo elegido. Cámbialo si quieres; también podrás hacerlo
después en Ajustes.» Pregunta, en este orden, «¿Cómo te llaman en Herrumbre?» (alias), «¿Cómo te
hablamos?» (sin género, en femenino o en masculino, cada opción con una frase de ejemplo), la silueta
y el pañuelo, y «¿Cómo lees mejor?»: tamaño del texto, modo de color (Como el sistema, Según la hora,
Noche o Día) y animaciones (Completas, Reducidas o Mínimas). Los ajustes de lectura se aplican al
momento, para que la persona vea lo que elige. El botón final es «Subir al tren»; al lado, «Importar
progreso» para quien ya tiene una partida guardada.

### 1.12.4 El Jefe (Aurelio Ferrán)

| | |
|---|---|
| Papel en la historia | Organiza el golpe del siglo. Mentor distante. Es el giro final |
| Papel pedagógico | **Da el plan del Jefe**, la mini-lección al empezar cada distrito, siempre con la misma estructura: situación del golpe, concepto con su metáfora, ejemplo mínimo de código, la regla en una frase y qué vigilará el Escribano. Cita el Libro y enlaza el capítulo real |
| Personalidad | Sobrio, paciente, frases cortas, ironía seca. Nunca grita, nunca improvisa. Odia las palancas |
| Muletillas | «Lo dice el Libro.» «Una caja no se fuerza: se entiende.» |
| Aspecto | Unos 65 años, abrigo largo verde botella, bastón con empuñadura de latón en forma de llave, guantes que no se quita, reloj de bolsillo |
| Base | La trastienda de una relojería cerrada, la Relojería La Puntual (Calle de los Oficios) |
| Color firma | Esmalte profundo y latón |

### 1.12.5 El Tuerto (Tobías Lupiáñez)

| | |
|---|---|
| Papel en la historia | Vende en el mercado negro. Su carrito plegable aparece en cada distrito |
| Papel pedagógico | **La escalera de pistas**, siempre en orden: **estetoscopio** (qué concepto está en juego y una pregunta guía), **rayos X** (resalta las líneas decisivas y abre la lámina justo antes de la línea conflictiva) y **chuleta** (un ejemplo parecido, no igual, resuelto y comentado). Nunca da la solución ni elimina opciones. Aparte vende el **silenciador** (30 monedas, hasta 3 en el bolsillo): se pone antes de probar y, si la combinación falla, no se enciende el piloto |
| Cómo cobra | Las pistas se pagan con **una parte del botín de esa rueda**, nunca con monedas del monedero: nunca bloquean y no hay deudas. La interfaz lo dice en monedas y en fracción |
| Personalidad | Pícaro, regateador adorable, refranero torcido. Bromea con todo menos con la calidad de su género |
| Muletillas | «Yo vendo pistas, no milagros.» En su mercado de cosméticos, cuando no te llega: «Aquí no se fía, colega.» (frase del juego original) |
| Aspecto | Parche en un ojo y lupa de joyero encajada en el otro. Chaleco de mil bolsillos. Un carrito-quiosco que se despliega como una caja de herramientas |
| Color firma | Granate |

### 1.12.6 Reme (Remedios Albiol, «la Telegrafista») y Ferro

| | |
|---|---|
| Papel en la historia | Compañera de banda. Antigua telegrafista de Correos, ahora cerrajera |
| Papel pedagógico | **La mentora durante los retos.** Explica los errores en llano después de la ficha del Escribano, reformula, hace de «patito de goma» («explícamelo tú») y celebra sin condescender. Admite cuando algo es difícil. Da el **refuerzo de Reme** tras dos fallos seguidos en el mismo concepto y propone **«Bajar una marcha»** tras la alarma general |
| Personalidad | Cálida, rápida, curiosa, con humor ligero. Habla como alguien que también tuvo que aprenderlo |
| Aspecto | Gafas redondas, auriculares de telegrafista al cuello, mono de trabajo, lápiz en la oreja |
| Color firma | Azul telégrafo |
| **Ferro** | Un cangrejo de cuerda de latón que construyó Reme. Es un guiño a **Ferris**, la mascota de la comunidad Rust (Ferris es de dominio público; Ferro es un diseño propio). Ferro es el **puntero de los consejos**: camina de lado por la interfaz y señala con la pinza una línea de código o una pieza de la lámina. Solo enseña lo que se va a usar ahora (el dial, las ruedas, la pista, la lámina), una vez cada cosa. No habla: hace clic-clic. Se puede apagar en Ajustes («Consejos de Ferro») |

### 1.12.7 El Palanca (Rómulo Bravo)

| | |
|---|---|
| Papel en la historia | Rival. Compite por el mismo golpe y deja cajas reventadas y alarmas por la ciudad. Tiene arco de redención: en la Maqueta descubre las pruebas y en el epílogo es tu primer aprendiz |
| Papel pedagógico | **Los antiejemplos.** Su código hace `unwrap()` en todo, clona sin pensar e ignora los avisos. Da pie a los retos «Arregla el desastre del Palanca»: leer y depurar código ajeno |
| Personalidad | Fanfarrón, rápido, gracioso, impaciente. **No es malvado**: es alguien que todavía no ha entendido que entender es más rápido |
| Muletillas | «¿Leer el plano? Yo hago palanca.» «Si no compila, se clona. Y si no, se clona más.» |
| Aspecto | Grande, tirantes, chaqueta de cuadros, palanqueta al hombro, siempre con prisa. Lo que toca acaba con manchas de óxido |
| Color firma | Herrumbre. El que todo lo cambia a lo bruto lleva el color del óxido: un guiño, no una regla |

### 1.12.8 La inspectora Asunción Montero

| | |
|---|---|
| Papel en la historia | Persigue a la banda. Al final, aliada y vieja conocida de Ferrán |
| Papel pedagógico | **Personifica el tiempo de ejecución.** Llega cuando el programa entra en pánico: un índice fuera de rango, `unwrap()` sobre un valor vacío, una división entre cero, un *slice* que corta una `ñ` por la mitad. En la Maqueta enseña las pruebas. En la temporada 2 revisará los préstamos de `RefCell`, que se comprueban al ejecutar |
| La frase que lo separa todo | «El Escribano te avisa antes de ejecutar. Yo llego después, cuando ya está ejecutándose.» Separa para siempre los errores de compilación de los pánicos |
| Personalidad | Metódica, irónica, justa. Nunca humilla. Respeta el oficio |
| Aspecto | Gabardina gris azulada, sombrero, placa, cuaderno de notas y una linterna. Su firma en pantalla es **un cono de luz de linterna** que recorre la línea donde ocurrió el pánico. La linterna es solo suya: nunca es una pista |
| Color firma | Gris azulado y luz de linterna |

### 1.12.9 El Escribano

| | |
|---|---|
| Papel en la historia | Autómata de latón que vive tras un ventanuco de cristal en la puerta de cada caja de Ferrán. Inspirado en los autómatas escritores del siglo XVIII |
| Papel pedagógico | **Es `rustc`.** Lee tu código entero antes de dejar moverse el mecanismo. Su **ficha** reproduce el formato real de los errores (el código `error[E0382]`, que la ficha llama «Artículo E0382»; la flecha `-->` con archivo y línea; el dibujo con `^^^^`; las sugerencias `help:`), muestra el mensaje original en inglés y lo traduce. Los avisos (*warnings*) son **notas al margen** a lápiz: no impiden abrir. Tras un acierto puede pedir el porqué |
| Personalidad | Formal, exacto, cortés, sin sarcasmo. Nunca dice «mal»: dice qué regla, dónde y cómo arreglarlo. Es **el único personaje que habla de usted**: así su voz se reconoce al instante |
| Muletillas | «Con su permiso: no compila.» «Conforme. Doy fe.» |
| Aspecto | Busto de autómata con cara de porcelana esmaltada marfil, ojos de cristal y pluma de latón. Al aprobar, estampa el sello **Conforme** |
| Color firma | Marfil de porcelana y latón |

### 1.12.10 Cómo se dibujan

Los personajes son 2D, con el estilo **«retrato de rotulista»**: formas planas con los colores de la
paleta, una sola línea de contorno en tinta verde oscura, luz en dos tonos (el lado de la farola en
ámbar, el de la sombra en verde esmalte) y grano fino de papel. Proporciones estilizadas, de unas 6,5
cabezas, y **siluetas reconocibles**: si dos personajes se confunden en silueta, se rediseñan. Cada
uno tiene seis expresiones: neutral, contento, preocupado, sorprendido, pensativo y serio. Quién los
dibuja (agentes en SVG con retoques del usuario, el propio usuario o un ilustrador) es la decisión
[U08].

Más detalle: [dirección creativa, §2.6 Personajes](plan/secciones/direccion-creativa.md#26-personajes),
[§4.7 Estilo de ilustración](plan/secciones/direccion-creativa.md#47-estilo-de-ilustración),
[canon, b.1](plan/canon.md#b1-personajes)
y [UX, P03](plan/secciones/ux-pantallas-y-componentes.md#p03-antes-de-subir-al-tren-solo-la-primera-vez).

---

## 1.13 Muestras de diálogo

Las muestras fijan el tono de cada personaje. Las que no vienen de las secciones de detalle llevan la
marca [muestra]. Todo el código se ha compilado con `rustc` 1.100 (edición 2024) y los mensajes son
los reales.

### 1.13.1 La llegada (prólogo)

> **El Jefe:** Llegas tarde. El tren de la noche nunca llega tarde, así que la culpa es tuya.
>
> *(Eliges el tono de tu respuesta.)* [muestra]
>
> - Prudente: «Perdona. No volverá a pasar.»
> - Chulesco: «El tren llegó a su hora. Yo me paré a mirar la ciudad.»
> - Curioso: «¿Cómo sabías en qué tren venía?»
>
> **El Jefe:** La consigna de esta estación tiene una taquilla cerrada. Ábrela. Quiero ver cómo
> piensas. [muestra]

### 1.13.2 El plan del Jefe: El Puerto

> **El Jefe:** En el puerto, cada taquilla tiene una sola llave. Una. Ni copias ni duplicados de
> feria. Lo que sí puedes es encargar otra taquilla igual, con su propia llave. Cuesta.
>
> **El Jefe:** Si le das la llave a otro, la taquilla ya no es tuya. Puedes acordarte del número,
> pero no abrirla.
>
> **El Jefe:** El Libro lo llama *ownership*: cada valor tiene un único dueño. Cuando el dueño se va,
> la taquilla se vacía. Sola. Sin que nadie pase a recoger.

```rust
fn main() {
    let botin = String::from("lingotes"); // botin tiene la llave
    let maleta = botin; // ahora la tiene maleta
    println!("En la maleta: {maleta}");
    // botin ya no puede abrir la taquilla
}
```

> **El Jefe:** La regla en una frase: **una llave, un dueño**.
>
> **El Jefe:** Y el Escribano vigilará una sola cosa esta noche: que nadie intente abrir con una
> llave que ya entregó.

### 1.13.3 El Tuerto

> **El Tuerto** (al pedirle pista): Psst. ¿Atascado? Este estetoscopio oye en qué está pensando la
> cerradura. No te digo la combinación: te digo dónde escuchar.
>
> *(En pantalla, en una rueda de caja blindada de 20 monedas, en dificultad Oficial:)* «El Tuerto se
> queda 5 de las 20 monedas de esta rueda (la cuarta parte).» [Usar el estetoscopio]
>
> **El Tuerto** (al usarlo): Escucha... ¿Lo oyes? Eso es un préstamo que dura más de la cuenta.
>
> **El Tuerto** (junto al botón de los rayos X, que sigue cerrado hasta usar el estetoscopio):
> Despacio, colega. Primero se escucha, luego se mira. [muestra]
>
> **El Tuerto** (en su mercado, si no te llega para un esmalte): Aquí no se fía, colega. Vuelve con
> botín.

### 1.13.4 Reme

> **Reme** (la primera noche): En Herrumbre todo se oxida menos las cajas de Ferrán. Y no es por el
> acero: es por las reglas.
>
> **Reme** (después de un fallo): Vale, respira. El Escribano no está enfadado: está siendo exacto.
> Mira la línea 3. ¿Quién tiene la llave en ese momento?
>
> **Reme:** Esto le cuesta a todo el mundo. A mí la primera: me pasé una semana peleándome con los
> préstamos.
>
> **Reme** (de patito de goma): Explícamelo como si yo fuera Ferro. ¿Qué crees que imprime la
> línea 3?
>
> **Reme** (refuerzo, tras dos fallos seguidos en el mismo concepto): Paramos un momento. Te enseño
> la lámina con tu mismo código, vemos uno resuelto y luego completas otro sin alarmas. [muestra]
>
> **Reme** (tras la alarma general): Ha sonado el timbre, ¿y qué? Bajamos una marcha: terminamos esta
> caja sin alarmas y con ruedas más guiadas. El botín, a medias, pero lo aprendido, entero. [muestra]

### 1.13.5 El Escribano

El código que el jugador propuso:

```rust
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{botin} y {maleta}");
}
```

> **El Escribano:** Con su permiso: no compila. Artículo E0382. Usted entregó `botin` en la línea 3 y
> pretende leerlo en la línea 4. La llave ya no está en su poder.
>
> **El Escribano:** Sugerencia del fabricante: encargue una taquilla gemela con `botin.clone()`
> (otra taquilla con las mismas letras y su propia llave), o deje de usar `botin` después de
> entregarlo.

El mensaje original, tal como lo imprime `rustc` 1.100 y tal como aparece en la ficha:

```text
error[E0382]: borrow of moved value: `botin`
 --> src/main.rs:4:16
  |
2 |     let botin = String::from("lingotes");
  |         ----- move occurs because `botin` has type `String`, which does not implement the `Copy` trait
3 |     let maleta = botin;
  |                  ----- value moved here
4 |     println!("{botin} y {maleta}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let maleta = botin.clone();
  |                       ++++++++
```

> **El Escribano** (un aviso): Nota al margen: la variable `herramienta` no se usa. No impide abrir,
> pero ensucia el trabajo.

> **El Escribano** (al aprobar): Conforme. Doy fe.
>
> **El Escribano** (la pregunta del porqué, tras un acierto): Conforme. Dígame por qué.
>
> **El Escribano** (en la Jefatura, una sola vez, al Jefe): Como usted diga, maestro.

### 1.13.6 Ferro

> *(Ferro baja por el borde de la ventanilla, camina de lado hasta la línea 3 y la señala con la
> pinza. Clic-clic.)*
>
> Subtítulo de sonido: [Ferro camina]. Texto del consejo, junto a la pinza: «Esta es la línea que
> mira el Escribano.» [muestra]

### 1.13.7 El Palanca

> **El Palanca:** ¿Leer el plano? Yo hago palanca. `unwrap()` y para adelante.

Su código en Correos y Telégrafos:

```rust
fn main() {
    let telegrama: Option<&str> = None;
    let texto = telegrama.unwrap(); // el Palanca no mira si hay carta
    println!("{texto}");
}
```

Compila sin problemas, pero al ejecutarse llega la inspectora (el número entre paréntesis cambia en
cada ejecución):

```text
thread 'main' (35376) panicked at src/main.rs:3:27:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

> **El Palanca:** ¿Y yo qué sabía que el telegrama venía vacío?

El arreglo, que es el reto «Arregla el desastre del Palanca»: mirar el apartado antes de abrirlo.

```rust
fn main() {
    let telegrama: Option<&str> = None;
    match telegrama {
        Some(texto) => println!("Llegó: {texto}"),
        None => println!("El apartado está vacío"),
    }
}
```

> **El Palanca** (en la Maqueta, a regañadientes): Vale... a lo mejor ensayar antes del golpe no es
> tan mala idea.

### 1.13.8 La inspectora Montero

```rust
fn main() {
    let cajas = vec![10, 20, 30];
    let indice = 7;
    println!("{}", cajas[indice]);
}
```

```text
thread 'main' (18552) panicked at src/main.rs:4:25:
index out of bounds: the len is 3 but the index is 7
```

> **Montero** *(el cono de linterna se posa en la línea 4)*: Índice 7 en una lista de 3. Eso no lo
> para nadie al compilar. Eso lo paro yo.
>
> **Montero:** El Escribano te avisa antes. Yo llego después. Procura que no tengamos que vernos.
>
> **Montero** (en la Jefatura, al soltarte): Tu ficha está bien rellena. La del Palanca, no.
>
> **Montero** (en la Maqueta): Yo no me fío: compruebo. Escribe la prueba y hablamos.

### 1.13.9 El giro (fragmento)

> *(La cámara se abre. No hay lingotes. Hay una mesa de trabajo, una cerradura a medio hacer y un
> libro abierto.)*
>
> **El Jefe:** No hay botín. Nunca lo hubo.
>
> **El Jefe** *(se quita los guantes)*: Me llamo Aurelio Ferrán. Hice todas las cajas de esta
> ciudad. Y me estoy haciendo viejo.
>
> **El Jefe:** Necesitaba a alguien que no las forzara. Que las entendiera.
>
> **Montero** *(desde la puerta)*: Ferrán, me debes una explicación. Y un café.
>
> **El Jefe:** El golpe del siglo no es abrir esta caja. Es escribir la siguiente.

Más detalle: [dirección creativa, §2.7 Muestras de diálogo](plan/secciones/direccion-creativa.md#27-muestras-de-diálogo)
y [dirección creativa, §8.3 Efectos de sonido](plan/secciones/direccion-creativa.md#83-efectos-de-sonido).

---

## 1.14 Voz y tono

El juego habla a alguien que empieza. Cada texto, desde un botón hasta una escena, se escribe para que
esa persona entienda qué pasa, qué puede hacer y por qué, sin sentirse juzgada.

### 1.14.1 Tres registros

| Registro | Dónde | Cómo suena | Ejemplo |
|---|---|---|---|
| **Interfaz** | Botones, menús, ajustes, errores del sistema, confirmaciones | Llano, exacto, voz activa, sin jerga del hampa | «Volver al plano» |
| **Personajes** | Diálogos, el plan del Jefe, comentarios | Sabor de cine negro con humor; jerga escasa y comprensible | «Una caja no se fuerza: se entiende.» |
| **Didáctico** | Explicaciones, fichas del Escribano, Cuaderno, láminas | Término real, metáfora y ejemplo mínimo; definición en la primera aparición | «Mover (en Rust, *move*) es entregar la llave: `let maleta = botin;`» |

### 1.14.2 Reglas

1. **Tuteo** en todo el juego. **Solo el Escribano habla de usted**: es su firma.
2. **Construcciones neutras** para referirse a quien juega («Te esperan en el Puerto», «Has abierto
   la caja»). Si elige trato femenino o masculino, los textos concuerdan (apartado 1.14.3).
3. **Frases cortas.** Una idea por frase. Párrafos de tres o cuatro líneas como mucho.
4. **El botón dice lo que hace**, y la acción conserva su nombre en todo el flujo: si el botón dice
   «Probar combinación», el resultado habla de la combinación, no de algo «enviado»; si dice «Girar
   la manivela», lo que sigue es la apertura.
5. **Un nombre por cosa.** Una caja es una caja y una rueda es una rueda en todas las pantallas. Los
   sinónimos confunden a quien aprende.
6. **Los errores dicen qué ha pasado, por qué y cómo arreglarlo.** No se disculpan ni son vagos.
7. **Fallar se nombra sin dramatismo.** «Esta vez no» en lugar de «¡Fallaste!».
8. **Nunca se llama fácil a algo.** Para quien empieza, «es fácil» significa «si no lo entiendes, el
   problema eres tú». Tampoco «simplemente», «obviamente» ni «trivial».
9. **Cada término técnico se define la primera vez** y tiene entrada en el glosario. Al pasar el ratón
   o el foco sobre él aparece su **etiqueta de equipaje**, una ayuda breve con la definición.
10. **Los términos de Rust, como en el Libro en español.** La traducción del Libro mantiene en inglés
    *ownership*, *slice*, *struct*, *enum*, *trait*, *lifetime* y *closure*, y traduce «referencias y
    préstamos» e «iteradores». El juego hace lo mismo, para que quien juega reconozca las palabras
    cuando lea el Libro o busque ayuda. El ajuste «Mostrar términos en inglés» añade el original entre
    paréntesis en los términos traducidos.
11. **El código usa nombres en español sin tildes ni `ñ`** (`botin`, `cajon`, `llave`), como el juego
    de terminal y las etapas de `examples/`. Los textos entre comillas sí llevan tildes y `ñ`, y son la
    excusa perfecta para enseñar UTF-8.
12. **Sin relleno.** Ni «¡Genial!» antes de cada frase ni «Ahora vamos a...».

### 1.14.3 Trato y concordancia

| Situación | Neutro (por defecto) | Femenino | Masculino |
|---|---|---|---|
| Bienvenida | «Te damos la bienvenida a Herrumbre» | «Bienvenida a Herrumbre» | «Bienvenido a Herrumbre» |
| Antes de empezar | «¿Empezamos?» | «¿Empezamos?» | «¿Empezamos?» |
| Un logro | «Has abierto la caja» | «Has abierto la caja» | «Has abierto la caja» |
| Rango 3 | «Mano ligera» | «Ratera de barrio» | «Ratero de barrio» |
| Rango 8 | «Guante blanco» | «Ladrona de guante blanco» | «Ladrón de guante blanco» |
| Rango 12 | «Llave maestra de Herrumbre» | «Maestra cerrajera de Herrumbre» | «Maestro cerrajero de Herrumbre» |

Lo que se evita en neutro: «¿Estás listo?», «Bienvenido», «Eres el mejor». Casi siempre hay una forma
que no necesita género.

**Regla:** todo texto que nombre a quien juega, **títulos e insignias incluidos**, tiene forma
neutra, y variantes en femenino y masculino cuando hacen falta. El trato cambia la concordancia de
esos textos, nunca el alias, que lo escribe la persona. Lo comprueba el lint de voz del criterio
A14 (7.4.4).

### 1.14.4 Metáforas y términos

La tabla une el vocabulario de las láminas con el término real. Cada estado de la memoria tiene una
**forma e icono** propios, para que el color nunca sea la única pista.

| En el juego | En la interfaz | Término de Rust | Definición de una línea | Forma e icono |
|---|---|---|---|---|
| La llave patentada | *ownership* (propiedad), dueño | *ownership* | Cada valor tiene un único dueño. | Contorno sólido; llave con chapa |
| Entregar la llave | mover | *move* | Pasar la propiedad a otra variable o función. | Gancho vacío y sello «Movido» |
| Fotocopia | copiar | `Copy` | Tipos que Rust duplica al asignarlos porque copiarlos tal cual es seguro: números, `bool`, `char`, pases de visita y tuplas o arrays de ellos. No depende del tamaño. | Dos hojas desplazadas |
| Encargar una taquilla gemela | clonar | `clone()` | Una copia explícita del contenido, en otra taquilla con su propia llave; tiene su coste. | Dos taquillas y un relojito |
| Pase de visita | préstamo, referencia | `&` | Usar un valor sin quedártelo; muchos a la vez. | Contorno discontinuo; ojo |
| Pase de obra | préstamo mutable | `&mut` | Usar y modificar sin quedártelo; uno solo y sin pases de visita. | Contorno doble; llave inglesa |
| El Escribano revisando pases | comprobador de préstamos | *borrow checker* | La parte del compilador que vigila los préstamos. | |
| Vaciar la taquilla | liberar | *drop* | Devolver la memoria al cerrarse el ámbito del dueño. | Contorno punteado; taquilla vacía |
| El mostrador con bandejas | pila | *stack* | Memoria para valores de tamaño conocido al compilar. | Bandejas apiladas |
| La consigna, con taquillas | montículo | *heap* | Memoria para valores de tamaño variable. | Taquillas numeradas |
| Casillero lacrado o con tapa | variable inmutable o mutable | `let`, `mut` | Una caja con nombre que guarda un valor. | Lacre o tapa abierta |
| Misma etiqueta en un casillero nuevo | sombreado | *shadowing* | Declarar otra variable con el mismo nombre. | |
| Ventanilla que enmarca un tramo | *slice* | `&str`, `&[T]` | Vista prestada de una parte de una colección. | |
| Formulario y ficha | *struct* | `struct`, `impl` | Un tipo que agrupa campos con nombre. | |
| Selector rotativo | *enum* | `enum`, `Option` | Un tipo que es una opción entre varias. | |
| Rampas clasificadoras | `match` | *pattern matching* | Elegir qué hacer según la forma del valor. | |
| Apartado de correos y telegrama | `Option`, `Result`, `?` | `Option`, `Result` | Puede no haber valor; puede fallar con un motivo. | Sobre, telegrama |
| Insignia de gremio y molde ajustable | *trait*, genéricos | `trait`, `<T>` | Lo que un tipo promete saber hacer; código para muchos tipos. | |
| Cintas de tiempo e hilos de latón | *lifetime* (tiempo de vida) | `'a` | La parte del código en la que una referencia es válida. | |
| El ensayo en la maqueta | prueba | `#[test]`, `assert_eq!` | Código que comprueba que otro funciona. | Piloto verde o rojo |
| Cinta transportadora y navaja con bolsillo | iterador y *closure* | `map`, `filter`, `\|x\|` | Recorrer de uno en uno; función sin nombre que se lleva cosas de su entorno. | |
| La inspectora y su linterna | pánico | `panic!` | El programa se detiene al ejecutar por un fallo. | Cono de linterna |
| Ficha del Escribano | error del compilador | *compiler error* | Rust se niega a crear el programa y explica por qué. | |
| Nota al margen | aviso | *warning* | Rust crea el programa, pero señala algo mejorable. | Triángulo con «!» |

### 1.14.5 Botones

| Acción | Texto del botón | No usar |
|---|---|---|
| Empezar a jugar sin partida | Empezar el golpe | Jugar, Nueva partida (en la portada) |
| Seguir la partida | Seguir el golpe | Continuar |
| Ir al repaso | Repasar ahora | Repasar llaves |
| Cambiar de partida | Cambiar de partida | Empezar una partida nueva |
| Terminar la primera pantalla | Subir al tren | Aceptar |
| Entrar en un distrito nuevo / volver a él | Empezar El Puerto / Seguir en El Puerto | |
| Leer el plan del distrito | Leer el plan del Jefe | Leer el briefing |
| Empezar una caja | Empezar la caja / Empezar la primera caja / Empezar la caja del distrito | |
| Responder un reto | Probar combinación | Comprobar respuesta, Enviar, Aceptar, OK |
| Admitir que no se sabe | No lo sé todavía | Me rindo, Saltar |
| Abrir el carrito de pistas | Pedir pista al Tuerto | Ayuda, Pista |
| Pistas 1, 2 y 3 | Usar el estetoscopio / Mirar con rayos X / Ver la chuleta | Escuchar la cerradura, Usar la linterna, Usar la ganzúa |
| Silenciador | Poner el silenciador / Comprar un silenciador por 30 | Montar el silenciador |
| Abrir la lámina del reto | Ver la lámina paso a paso | Ver por qué, Ver la animación, Más información |
| Controles de una lámina | Al principio, Paso atrás, Paso adelante, Hasta el final, Reproducir, Pausar | Girar la manivela |
| Pasar al siguiente reto | Siguiente rueda | Siguiente cerradura, Siguiente caja, Continuar |
| Lanzar la apertura | Girar la manivela | Abrir |
| Saltar la apertura | Saltar la animación | Skip |
| Tras el resumen de una caja | Siguiente caja / Volver al plano | Guardar y volver al plano |
| Cerrar la pausa | Seguir en la caja | Cancelar |
| Ver el original del error | Ver el mensaje original de `rustc` | Ver error |
| Compilar en el taller | Compilar y probar | Ejecutar, Run |
| Preparar el taller | Preparar el taller | Instalar |
| Datos | Exportar progreso / Importar progreso / Borrar mi progreso / Mantener mi progreso / Exportar diario de sesión (K111) | Restablecer, Cancelar junto a Borrar, Exportar registro de prueba |
| Datos de uso [usuario U04] | Compartir datos de uso / Ahora no (los dos con el mismo peso en la pregunta) / Descargar lo enviado / Borrar lo enviado / Borrar también lo enviado (aviso al apagar y casilla de P27-1 y P27-10) / Mantener lo enviado / Volver a intentarlo (P28-15) | Aceptar, Aceptar todo, Rechazar, Enviar, OK |
| Ir al juego de terminal original [usuario U05] | Jugar al modo clásico (terminal) | Abrir la terminal, Terminal a secas |
| Volver desde pantallas sin barra superior | Volver al plano / Volver a la portada / Volver a Ajustes | Atrás, Salir |

**Verbos prohibidos en cualquier botón:** Enviar, Aceptar, OK, Continuar, Más información,
Reintentar, Skip, Submit y Abrir a secas. Ningún botón lleva flechas tipográficas.

### 1.14.6 Errores del sistema

| Situación | Texto |
|---|---|
| No se puede guardar | **No se ha podido guardar tu progreso.** El navegador no permite guardar datos en esta ventana (pasa en modo incógnito). Abre el juego en una ventana normal o usa «Exportar progreso» para llevarte una copia. |
| Partida guardada dañada | **Tu partida guardada no se puede leer.** Puede que el archivo se cortara al guardar. Hemos recuperado la última copia buena, del jueves a las 22:40. Si prefieres empezar de cero, ve a Ajustes. |
| Compilar en la versión web | **En la versión web no se compila código.** Compilar código de otras personas en nuestro servidor sería un riesgo de seguridad. Para escribir y compilar tu cerradura, instala la versión de escritorio. Mientras tanto, puedes resolver este reto montando las piezas. |
| No se encuentra Rust (escritorio) | **No encontramos Rust en este equipo.** Para compilar hace falta instalarlo con `rustup`. Sigue los pasos de «Preparar el taller» y vuelve aquí: tu código se queda guardado. |
| El código tarda demasiado (escritorio) | **Tu programa ha pasado del límite de {segundos} segundos y lo hemos parado.** Suele pasar con un `loop` que nunca llega a `break`. Revisa la condición de salida de tus bucles. (El número es el límite real del taller, que se fija en las pruebas técnicas.) |
| Hueco vacío | Escribe algo en el hueco antes de probar. Si no sabes por dónde empezar, pide pista al Tuerto o pulsa «No lo sé todavía». |
| La vista Ciudad no carga | La vista Ciudad no se ha podido cargar. Puedes seguir con el plano. |
| No se pudo borrar lo enviado (P28-15) [usuario U04] | **No se ha podido borrar lo enviado.** Hace falta conexión con el servidor. Lo intentaremos solo la próxima vez que abras el juego; mientras tanto, no se envía nada nuevo de esas sesiones. [Volver a intentarlo] [Volver a Ajustes] |

### 1.14.7 El resultado de una rueda

| Situación | Texto [las marcadas son muestra] |
|---|---|
| Fallo | **Esta vez no.** La línea 4 usa `botin`, pero en la línea 3 entregaste su llave a `maleta`. Desde ese momento, `botin` no puede abrir la taquilla. Para seguir usándolo, encarga una taquilla gemela con `botin.clone()`: otra taquilla con las mismas letras y su propia llave. *Esta rueda volverá después de la rueda 4 con otro código.* |
| Fallo al predecir la salida | **Esta vez no.** Este código sí compila, pero la última línea imprime `5`, no `6`: la línea 4 crea una variable nueva con el mismo nombre dentro del bloque y, al cerrar la llave `}`, vuelve a verse la de fuera. |
| Acierto | **La rueda encaja.** Y una explicación breve, siempre, con «Ver la lámina paso a paso» a un clic |
| Acierto con pistas | La rueda encaja. Los rayos X te ayudaron; la próxima vez prueba sin ellos. |
| Acierto con el porqué fallado | La rueda encaja, pero el porqué era otro. Te llevas la mitad del botín y esta llave volverá pronto. [muestra] |
| «Casi» | **Casi.** Acertaste que no compila, pero el motivo es otro. Sin piloto: mira por qué. [muestra] |
| «No lo sé todavía» | Aquí tienes la explicación completa. Esta rueda volverá más tarde con otro código. [muestra] |
| Fallo con «Lo sé» marcado | Marcaste «Lo sé» y no era así. Apúntalo: esto se recuerda muy bien después. |
| Alarma general | **Alarma general.** Se ha caído la mitad de la bolsa, una sola vez. Lo aprendido sigue en su sitio. Y Reme ofrece «Bajar una marcha». [muestra] |

El código del segundo ejemplo:

```rust
fn main() {
    let monedas = 5;
    {
        let monedas = monedas + 1;
        println!("Dentro del bloque: {monedas}");
    }
    println!("Fuera del bloque: {monedas}");
}
```

Imprime «Dentro del bloque: 6» y después «Fuera del bloque: 5».

### 1.14.8 Insignias

Las insignias son los logros del juego. Se clavan en el **estuche** con fecha y lugar («Conseguida en
El Puerto el 16 de diciembre»). El aviso es breve y nunca llega a mitad de una rueda: «Insignia
conseguida: Manos limpias». Las bloqueadas muestran su condición tal cual, sin sorpresas; las secretas
solo dicen «Insignia secreta: sigue jugando». Ninguna exige velocidad (salvo las dos del contrarreloj),
días seguidos, una dificultad concreta ni jugar sin pistas en toda la partida; seis, como «Manos
limpias», premian un momento concreto sin pistas [usuario rev. 1.4, K129].

| Id | Insignia | Metal | Condición (se muestra tal cual) | Texto de ambiente |
|---|---|---|---|---|
| `primer_clac` | Primer clac | Hierro | Abre tu primera caja. | Todos empezamos por la taquilla de la estación. |
| `ya_eres_de_la_banda` | Ya eres de la banda | Latón | Termina la Estación del Norte. | El carné aún huele a tinta. [muestra] |
| `un_informe_no_una_nota` | Una ficha, no una nota | Hierro | Lee entera tu primera ficha del Escribano. | La ficha del Escribano explica; no pone nota. |
| `esta_vez_si` | Esta vez sí | Hierro | Alinea una rueda que habías fallado, después de leer su ficha. | La segunda vez, la rueda sonó distinta. [muestra] |
| `todavia` | Todavía | Hierro | Pulsa «No lo sé todavía», lee la explicación y acierta la variante sin pistas. | «Todavía» era la palabra exacta. [muestra] |
| `manos_limpias` | Manos limpias | Plata | Abre una caja sin pedir ninguna pista. | Ni estetoscopio ni chuleta. |
| `despues_del_timbre` | Después del timbre | Hierro | Abre una caja en la que sonó la alarma general. | Sonó el timbre. Seguiste. [muestra] |
| `escribano_o_inspectora` | ¿Escribano o inspectora? | Hierro | Clasifica bien 10 situaciones entre «no compila» y «se detiene al ejecutar». | Pluma o linterna: ya sabes a quién esperar. [muestra] |
| `de_dia_y_de_noche` | De día y de noche | Hierro | Abre una caja con el modo noche y otra con el modo día. | La ciudad cambia de luz; las reglas, no. [muestra] |
| `lector_de_letra_pequena` | Letra pequeña | Latón | Lee 10 mensajes originales de `rustc` completos. | El Escribano te saluda con la cabeza. |
| `una_llave_un_dueno` | Una llave, un dueño | Latón | Termina El Puerto. | Ya sabes quién tiene cada llave. |
| `pase_de_visita` | Pase de visita | Latón | Termina el Archivo Municipal. | Mirar sin tocar también es un oficio. |
| `desastre_arreglado` | Desastre arreglado | Latón | Arregla 5 desastres del Palanca. | El Palanca no te lo agradece. Todavía. |
| `leer_el_plano` | Leer el plano | Pan de oro (secreta) | Encuentra las 6 pistas del giro antes del final. | Lo sabías. |
| `el_golpe_del_siglo` | El golpe del siglo | Pan de oro | Abre la cámara del Banco Central. | Dentro no había lo que esperabas. [muestra] |
| `la_siguiente_caja` | La siguiente caja | Pan de oro | Escribe y compila tu propia cerradura en el reto final (escritorio). | Herrumbre ya tiene quien escriba sus cerraduras. [muestra] |

El catálogo completo (118 insignias, con su condición exacta y su recompensa cosmética) está en el
capítulo 3.

### 1.14.9 El plan del Jefe

El plan del Jefe es la mini-lección de cada distrito: de 5 a 8 minutos, con una micro-pregunta cada 2
o 3 pantallas y 2 preguntas «sin chuleta» al final. Siempre tiene la misma estructura, para que quien
juega sepa dónde está cada cosa. Ejemplo completo del Barrio de los Casilleros [muestra]:

| Parte | Qué dice el Jefe |
|---|---|
| Situación del golpe | «Esta noche, la oficina de apartados del barrio. Cada casillero tiene una etiqueta y algo dentro.» |
| Concepto con su metáfora | «En Rust, eso es una variable: un casillero con etiqueta. Ferrán los entrega lacrados: lo que metes, se queda. Si quieres poder cambiarlo, pides uno con tapa. El Libro lo llama `mut`, de *mutable*: que puede cambiar.» |
| Ejemplo mínimo | El programa de abajo, con la manivela para recorrerlo línea a línea |
| La regla en una frase | «Todo casillero nace lacrado. Para cambiarlo, pide la tapa con `mut`.» |
| Qué vigilará el Escribano | «Que nadie escriba en un casillero lacrado. Si lo intentas, verás su artículo E0384.» |
| Sin chuleta | «¿Qué imprime el ejemplo?» y «¿Qué palabra falta para que `intentos` pueda cambiar?» |
| Para saber más | Enlace al capítulo 3.1 del Libro en español |

```rust
fn main() {
    let cerrojos = 3; // casillero lacrado: no cambia
    let mut intentos = 0; // casillero con tapa abierta: puede cambiar
    intentos += 1;
    let cerrojos = cerrojos * 2; // misma etiqueta, casillero nuevo
    println!("Cerrojos: {cerrojos}. Intentos: {intentos}.");
}
```

Imprime «Cerrojos: 6. Intentos: 1.». Al final, dos botones: «Empezar la primera caja» y «Saltar el
plan» (el plan se puede releer siempre desde la ficha del distrito).

### 1.14.10 Las pistas del Tuerto

| Nivel | Botón | Qué da | Ejemplo |
|---|---|---|---|
| 1 | Usar el estetoscopio | El concepto en juego y una pregunta guía, con enlace al plan del Jefe | «Escucha: esta cerradura va de **préstamos**. Mira qué pases hay vivos en la línea 4.» |
| 2 | Mirar con rayos X | Resalta las líneas decisivas y abre la lámina parada justo antes de la línea conflictiva | La lámina se abre en el paso anterior a la línea 6, con las líneas 4 y 6 resaltadas |
| 3 | Ver la chuleta | Un ejemplo **parecido, no igual**, resuelto y comentado | «Un caso parecido resuelto: aquí `primero` se usa **antes** del `push`, y compila.» |
| Aparte | Poner el silenciador | Si la combinación falla, no se enciende el piloto; la rueda vuelve igual, con otro código. Se gasta al probar, acierte o falle [usuario FP13] | «Con esto puesto, si fallas, no suena nada. Pero la rueda vuelve, ¿eh? Con otro código.» [muestra] |

Lo que se queda quien juega del botín de la rueda, según la pista más profunda que usó:

| Dificultad | Sin pista | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|---|
| Aprendiz | 100 % | 100 % (gratis) | 75 % | 50 % |
| Oficial | 100 % | 75 % | 50 % | 25 % |
| Maestro | 100 % | 60 % | 35 % | 15 % |

Tras 3 minutos sin responder, el estetoscopio es gratis una vez por rueda («Usar el estetoscopio
gratis»).

### 1.14.11 Estados vacíos, confirmaciones y avisos

| Situación | Texto |
|---|---|
| Insignias, al empezar | Aún no tienes insignias. La primera se gana al abrir tu primera caja, en la Estación del Norte. |
| Cuaderno, al empezar | Tu cuaderno está en blanco. Cada concepto que aprendas se apuntará aquí solo, con su ejemplo. |
| Llavero, al empezar | Tus llaves están todavía en bruto. Cada concepto que practiques irá tallando la suya. [muestra] |
| Repaso, sin llaves pendientes | **Noche libre.** Todas tus llaves brillan. Vuelve mañana o sigue el golpe. |
| Repaso, con más llaves de las que caben | Hoy, 8 llaves. Las otras 6 esperan sin prisa. |
| Aviso en la portada | 3 llaves piden repaso. Unos 4 minutos. [Repasar ahora] |
| Aviso de una llave | Tu llave de «Préstamos» tiene óxido. Un repaso de 2 minutos la deja como nueva. [Repasar esta llave] |
| Insignia | Insignia conseguida: Manos limpias |
| Pausa sugerida (una vez, a los 60 minutos) | Buen momento para descansar: todo queda guardado. |
| Salir de una caja | Sin confirmación: se sale y la caja te espera como la dejaste. Solo si hay una combinación elegida y sin probar, el diálogo P27-2 (4.11.5): **¿Salir sin probar tu combinación?** Tu combinación no se guardará. Las ruedas que ya alineaste se quedan como están. [Salir sin probar] [Seguir en la caja]. Única excepción: desde la pausa (P23) no se confirma; se avisa en línea |
| Borrar progreso | El diálogo P27-1 (4.11.5): **¿Borrar esta partida?** Pasará a «Partidas borradas» y podrás recuperarla durante 30 días. Después se borrará para siempre. [Borrar mi progreso] [Mantener mi progreso]. «No se puede deshacer» queda solo para vaciar las partidas borradas. Si la partida compartió datos de uso, la casilla «Borrar también lo enviado», marcada (4.11.8) [usuario U04] |
| Datos de uso, tras «Compartir datos de uso» [usuario U04] | Datos de uso: compartiendo. Puedes apagarlo en Ajustes, Tus datos. |
| Datos de uso, tras «Ahora no» | No se comparte nada. Si cambias de idea, está en Ajustes, Tus datos. |
| Apagar los datos de uso | Sin confirmación (se puede volver a encender). Aviso: «Ya no se comparte nada. Lo pendiente de enviar se ha borrado.» [Borrar también lo enviado], que lleva a P27-11 |
| Borrar lo enviado | El diálogo P27-11 (4.11.5): **¿Borrar lo enviado desde esta partida?** Se borrarán para siempre del servidor las 12 sesiones enviadas desde aquí en los últimos 180 días. Lo que ya se sumó con lo de otras personas no se puede separar. Seguirás compartiendo a partir de ahora, salvo que lo apagues. [Borrar lo enviado] [Mantener lo enviado]. El foco empieza en «Mantener lo enviado». Al terminar, el aviso «Borradas 12 sesiones del servidor.» |
| Lo que se ha enviado, vacío | Todavía no se ha enviado nada desde esta partida. |
| Lo que esta versión todavía no trae [usuario U05] | En el plano: «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.» Al terminar la última parada publicada (P15): «Aquí termina la primera noche. La Línea 1 sigue hasta la Calle de los Oficios, pero el tranvía todavía no llega: llegará en una próxima versión.» [Volver al plano]. En la portada, con todo lo publicado terminado: «Has terminado la primera noche. El tranvía seguirá en una próxima versión.» Nunca una fecha |
| Restablecer ajustes | Sección restablecida. [Deshacer] |

### 1.14.12 Palabras que no usamos

| En lugar de | Usamos |
|---|---|
| ¡Ups!, ¡Oops!, Algo salió mal | Lo que ha pasado, en concreto |
| Simplemente, solo tienes que, es fácil, obviamente, trivial | Se quita |
| Error fatal | No se ha podido... |
| Usuario | Tú |
| Enviar, Submit, OK, Aceptar | El verbo exacto de la acción |
| Haz clic aquí | El nombre del destino como texto del enlace |
| ¡Fallaste!, Incorrecto (a secas) | Esta vez no; qué no encaja y por qué |
| Vidas, game over | Pilotos, alarma |
| Nivel (para un distrito) | Parada, distrito |
| Logros, vitrina | Insignias, estuche |
| Racha, días seguidos | Noches trabajadas |
| Con polvo | Óxido (leve, medio o fuerte) |
| Perito, informe | El Escribano, la ficha del Escribano |
| Briefing | El plan del Jefe |
| Bóveda, cámara opcional | Caja del distrito, caja blindada |
| Golpe (para un grupo de retos) | Caja |
| Cerradura (para un reto que se cuenta) | Rueda |
| Automático (modo de color) | Como el sistema |
| Tooltip | Etiqueta de equipaje |
| Telemetría, analítica, rastreo, *tracking* | Datos de uso (se admiten en la documentación técnica y en P37, al decir lo que no se recoge: «analítica de terceros») [usuario U04] |
| Anónimos (para los datos de uso) | Datos de uso; «sin tu nombre»: llevan un número de sesión al azar (K110) [usuario U04] |
| Beta, alfa (para nombrar en pantalla una versión publicada) | Versión temprana y su número: «Versión temprana 0.1» [usuario U05] |
| Próximamente, muy pronto (con fecha) | En una próxima versión, sin fecha |

La lista completa, con sus excepciones, es la que comprueba la integración continua (canon, b.10).

### 1.14.13 Convenciones del español

- Signos de apertura siempre: ¿...? y ¡...!
- Títulos en minúscula de frase: «Plano de Herrumbre», no «Plano De Herrumbre».
- Comillas angulares « » para citas y diálogos; dentro de ellas, comillas inglesas “ ”. Las comillas
  rectas (`"`) solo aparecen dentro del código; el lint de voz (A14) las rechaza en los textos.
- Números de cuatro cifras sin separador (1200 monedas); de cinco o más, con espacio fino (12 500
  monedas).
- Decimales con coma en la prosa (3,5 segundos) y con punto en el código (`3.5`). Se avisa una vez: «En
  Rust los decimales se escriben con punto».
- Ordinales con punto y voladita: 1.º, 2.ª.
- En la interfaz, los diálogos van en bocadillo con el nombre del personaje, sin raya.
- Mayúsculas sostenidas solo en la placa del fabricante, «FERRÁN Y CÍA.», y en el código si el código
  lo pide (`const DINERO_INICIAL`).

### 1.14.14 Antes y después

| Antes | Después | Por qué |
|---|---|---|
| «¡Ups! Algo salió mal.» | «No se ha podido guardar tu progreso. El navegador no permite guardar datos en esta ventana.» | Dice qué ha pasado y por qué |
| «Incorrecto.» | «Esta vez no. La línea 4 usa `botin`, pero en la línea 3 entregaste su llave.» | Dice qué no encaja |
| «Es fácil: solo tienes que añadir `mut`.» | «Añade `mut` en la línea 2: así el casillero tiene tapa.» | Sin «fácil» ni «solo» |
| «Enviar» | «Probar combinación» | El verbo exacto |
| «Sigues fallando.» | «Todavía no. Vamos a verlo en la lámina.» | Esfuerzo y estrategia, no talento |
| «Has olvidado esto.» | «Esta llave tiene óxido: hace 9 días que no la repasas.» | Un aviso, no una culpa |
| «¿Estás listo?» | «¿Empezamos?» | Neutro |
| «El usuario debe seleccionar una opción.» | «Elige una opción con el dial o con las teclas 1 a 4.» | Tú y voz activa |
| «Pista →» | «Pedir pista al Tuerto» | Sin flechas; dice qué pasa |
| «Ahora vamos a aprender los préstamos.» | (Se quita y se empieza por el contenido.) | Sin relleno |

Más detalle: [dirección creativa, §9 Voz y tono](plan/secciones/direccion-creativa.md#9-voz-y-tono-del-texto),
[§9.4 Ejemplos](plan/secciones/direccion-creativa.md#94-ejemplos),
[pedagogía, §1.5](plan/secciones/pedagogia-temario.md#15-copy-en-español-cómo-habla-el-juego),
[canon, b.9 Verbos de los botones](plan/canon.md#b9-verbos-de-los-botones),
[canon, b.10 Términos prohibidos](plan/canon.md#b10-términos-prohibidos-y-sus-sustitutos-lista-para-el-comprobador-de-la-ci)
y [sistemas, §6 Insignias](plan/secciones/sistemas-de-juego.md#6-catálogo-de-logros-insignias).

---

## 1.15 Pendientes de este capítulo

| # | Pendiente | Qué hace falta | Depende de |
|---|---|---|---|
| 1 | Voces de los personajes | Decidir si la versión 1 tiene voces, murmullos o solo efectos. Las firmas sonoras del Jefe, Reme y el Palanca marcadas [propuesta] se confirman o se cambian con esa decisión | [U16] |
| 2 | Quién dibuja a los personajes | Elegir entre agentes en SVG con retoques del usuario, el propio usuario o un ilustrador | [U08] |
| 3 | Personajes y fondos de la primera versión | Decidido el MVP de las paradas 0 a 2 [usuario U03]: entran los fondos de la Estación, los Casilleros y el Mercado, y el Palanca y Montero con 2 expresiones. Falta producirlos con quien los dibuje | [U08] y arte de H1 |
| 4 | Temporada 2 | Planificar los distritos 16 a 18 después de la versión 1.0 | [U19] |
| 5 | Maquetas anteriores al canon | Aplicar los cambios de la portada («Repasar ahora», «9 de 116», «Cambiar de partida») y del plano («Leer el plan del Jefe») | Fase P, tarea FP3 |
| 6 | Contador del prólogo | **Decidido el 18-12-2026** [usuario FP12] [usuario FP13]: la taquilla cuenta como caja 1 (K103), el prólogo tiene 4 cajas y la placa dice «Caja 1 de 4: La taquilla de la estación», «Hucha 2 de 4», «Hucha 3 de 4» y «Caja del distrito 4 de 4: La prueba de la banda» (canon d.2). Falta corregir la maqueta del plano («3 de 3 cajas» pasa a 4 cajas) | Fase P, tarea FP3 |
| 7 | «Mirar de cerca» | Las seis pistas del giro necesitan una ficha de UX: cómo se señalan, cómo se registran y dónde se ve el reloj «F. y Cía.» (pista 3, sin lugar fijo) | UX |
| 8 | Vista Ciudad | El render axonométrico de Herrumbre todavía no existe; hasta entonces, solo la vista Plano | Arte |
| 9 | Tono del jugador en los diálogos | Decidir cuántas elecciones hay por escena y si alguna cambia frases posteriores (siempre sin efecto en la dificultad ni en el contenido) | Dirección creativa |
| 10 | Textos de ambiente de las insignias | Escribir los de las 118; los marcados [muestra] en este capítulo son una propuesta | Sistemas y dirección creativa |
| 11 | Ejemplos desactualizados en la dirección creativa | Su §9.4 conserva textos anteriores al canon («Guardar y volver al plano», «Siguiente caja» para el siguiente reto, «Ver por qué», la insignia «Sin óxido» de 7 días, la confirmación de salida que reiniciaba la caja). Este capítulo ya usa la versión del canon | Fase P, tarea FP3 |
| 12 | El usted del Escribano | Comprobar en tus sesiones de prueba que no confunde; si confunde, pasar a un tuteo formal | Tus sesiones de prueba [usuario FP9] |
| 13 | Estado «Convalidada» en el plano | **Decidido el 18-12-2026** [usuario FP13]: disco sin rellenar, sus cajas reales y un sello propio (1.10.3). Falta llevarlo a las fichas de UX P05 y P06, al plano de la dirección creativa, al icono del sello en arte y a la maqueta del plano | Fase P, tarea FP3; arte |
| 14 | Pantalla «Antes de subir al tren» | Actualizar su ficha de UX con los cuatro valores del modo de color y los cuatro pañuelos gratis, como se describe en el apartado 1.12.3 | UX |
| 15 | Textos nuevos de la versión 1.2 | Comprobar en tu sesión de H1 que la pregunta de los datos de uso se entiende (criterio A18) y que «Versión temprana 0.1» y «Sin servicio todavía» no hacen creer que el juego está roto o terminado (riesgo R51); tras publicar, con los comentarios y los *issues* | Tus sesiones de prueba [usuario U04] [usuario U05] [usuario FP9] |
