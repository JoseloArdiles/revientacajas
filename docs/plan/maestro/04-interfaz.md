# 4. Interfaz: menús, pantallas y componentes

Este capítulo describe todo lo que se ve y se pulsa en Revientacajas: cómo se organizan las
pantallas, por dónde pasa quien juega para aprender, fallar y repasar, qué hay en cada pantalla y en
cada menú, con qué piezas se construyen, cómo se adapta a cada tamaño de pantalla, cómo funcionan el
modo noche y el modo día y cómo se cumple la accesibilidad.

Sigue el **canon** del plan (`plan/canon.md`), que manda sobre todo lo demás, y destila la sección de
UX (`ux-pantallas-y-componentes.md`), las maquetas navegables (`maquetas.md` y los HTML de
`plan/maquetas/`) y, en lo que toca a reglas de juego, la sección de sistemas
(`sistemas-de-juego.md`). Donde la sección de UX decía otra cosa que el canon (ruedas por caja,
pistas, silenciador, nombres de botones, rangos), aquí ya aparece corregido.

Marcas que usa el capítulo:

- **[canon]**: decisión que tomó el canon para cerrar un conflicto entre secciones.
- **[ficha nueva]**: pantalla que el canon añadió (P33 a P36 y P08.17 a P08.19) y que la sección de
  UX no tenía; su ficha se redacta aquí por primera vez a partir de la sección de sistemas.
- **[usuario Uxx]**: decisión del usuario (apartado f del canon y 7.12). U01 a U06 ya están tomadas
  (16-12-2026) y la marca dice dónde se aplican; las demás siguen pendientes.
- **[propuesta]** y **[nuevo]**: lo añade este capítulo para cerrar un hueco (por ejemplo, las
  pantallas de los datos de uso [usuario U04]); conviene confirmarlo.
- **[sin verificar]**: hay que comprobarlo en los *spikes* (pruebas técnicas cortas) antes de
  construirlo.

**Palabras de este capítulo.** Quien construya el juego las conoce; quien aprende, quizá no.

| Palabra | Qué quiere decir aquí |
|---|---|
| Pantalla | Lo que ocupa la ventana entera y tiene dirección propia (su **ruta**, por ejemplo `/plano`). |
| Capa | Algo que se abre encima de una pantalla sin cambiar de ruta: un panel, un diálogo, un aviso. |
| Modal | Capa que bloquea lo de debajo hasta que se cierra (un diálogo de confirmación, la pausa). |
| Componente | Pieza reutilizable de la interfaz: un botón, el dial, una barra de progreso. |
| Wireframe | Boceto de una pantalla dibujado con caracteres. Dice qué va dónde y qué texto lleva, no los colores. |
| HUD | La barra superior de las pantallas de juego: dónde estás, botín, alarmas, Cuaderno y Pausa. |
| Foco | El elemento que recibe lo que se teclea. Se ve siempre con un anillo de latón. |
| Lector de pantalla | Programa que lee la pantalla en voz alta (NVDA y Narrador en Windows, VoiceOver en Apple, TalkBack en Android). |
| Región de anuncios | Zona invisible (`aria-live`) que el lector de pantalla lee cuando cambia; así se avisa de un resultado sin mover el foco. |
| Punto de corte | Ancho de ventana a partir del cual cambia la disposición (en inglés, *breakpoint*). |
| WCAG 2.2 AA | Pautas de accesibilidad del W3C, versión 2.2. «AA» es el nivel que se exige aquí; «AAA», el más alto. |
| Token de diseño | Nombre de un color o una medida (`--esmalte`, `--radio-boton`) que se usa en todo el juego. |

**Cómo leer los wireframes.**

- `[ Texto ]` es un botón; el primero de un grupo es el principal (de latón), salvo que se diga otra cosa.
- `( Texto )` es una opción de un grupo de botones de opción; `(•)` es la elegida.
- `[x]` y `[ ]` son interruptores; `├──●──┤` es un regulador.
- `╭─╮` son superficies con relieve (puerta, placa, ficha); `┌─┐` es el marco de la pantalla.
- El texto entre comillas angulares («...») lo dice un personaje; el resto es texto de interfaz.
- El ancho de 100 caracteres representa unos 1280 px de escritorio; el de 40, un móvil de 390 px.
- Los textos de los wireframes son **textos reales**: así deben aparecer en el juego.

---

## 4.1 Diez decisiones que dan forma a la interfaz

| # | Tema | Decisión |
|---|---|---|
| U1 | Primera vez | **Dos pantallas hasta jugar**: la portada y «Antes de subir al tren» (alias, trato, dificultad y tres ajustes de lectura, todo ya relleno). Después, el prólogo jugable. Sin registro, sin correo y sin muro de tutorial: Ferro explica cada cosa cuando hace falta. |
| U2 | Unidad de juego | **Distrito, caja, rueda.** Una rueda es un reto. Una caja tiene **de 4 a 6 ruedas** [canon K23]. La última caja de cada distrito es **la caja del distrito**. Con todas las ruedas alineadas aparece «Girar la manivela»: la apertura. |
| U3 | Pantalla de reto | Tres zonas fijas: **ventanilla de código** (izquierda), **mecanismo** (derecha: la puerta de la caja con el dial y las ruedas, que tras responder muestra el resultado, la ficha o la lámina) y **tu respuesta** (debajo del código). El ancho del código lo manda el contenido: **60 caracteres a 18 px**. Nada tapa nunca el código. |
| U4 | El dial | Es el héroe visual. El control real es un **grupo de botones de opción** accesible; el dial es su eco mecánico (gira a saltos de trinquete) y también se puede pulsar. |
| U5 | Fallar | Siempre se ve **por qué**. La rueda fallada **vuelve más tarde en la misma caja con otra variante** del mismo concepto. Nada de vidas ni de empezar la caja de cero. |
| U6 | Pistas | El carrito del Tuerto se despliega **sin tapar el código**: estetoscopio, rayos X y chuleta, siempre en ese orden, y el silenciador aparte. **Nunca se bloquean** por falta de monedas y **nunca eliminan opciones** [canon K31]. Cuestan una parte del botín de esa rueda, dicha en monedas [canon K33]. |
| U7 | Movimiento | Audacia en dos sitios que son el mismo objeto: **el dial** y **la apertura**. Todo lo demás se mueve solo como respuesta a una acción y tiene versión reducida y mínima. |
| U8 | Accesibilidad | **WCAG 2.2 AA completo** y varios criterios AAA voluntarios (texto principal a 7:1 o más, foco de 3 px, zonas de 44 px, animaciones desactivables). Cada lámina tiene **narración paso a paso y vista de tabla**. Modo de **lectura fácil**. |
| U9 | Ajustes | Se leen **antes** de pintar nada (sin destello del tema). Vista previa en vivo. Sin botón de guardar: todo se aplica y se guarda al momento. |
| U10 | Vocabulario | **Un nombre por cosa y un verbo por acción** en todo el juego (canon b.9 y b.10). Un botón dice lo que hace. |

**Vocabulario de la interfaz.** Lo esencial de la tabla del canon (b.3 a b.5 y b.9), para leer el
resto del capítulo:

| Cosa | Nombre en pantalla | Verbo de su acción principal |
|---|---|---|
| Partida local | **partida** (con su alias) | «Jugar como Gato», «Nueva partida» |
| Capítulo del temario | **distrito**, con su **parada** en la Línea 1 («Parada 5: El Puerto») | «Empezar El Puerto», «Seguir en El Puerto» |
| Mini-lección | **el plan del Jefe** | «Leer el plan del Jefe», «Saltar el plan» |
| Grupo de retos | **caja** (hucha, caja fuerte, caja blindada, caja del distrito) | «Empezar la caja» |
| Reto | **rueda** («Rueda 3 de 5») | «Probar combinación», «Siguiente rueda» |
| Respuesta | **combinación** | «Probar combinación» |
| No saber | **«No lo sé todavía»** | «No lo sé todavía» |
| Abrir la caja | **la apertura** | «Girar la manivela», «Saltar la animación» |
| Fallo | **piloto** rojo; con el tercero, **alarma general** | (ninguno) |
| Monedas | **botín**: la **bolsa** de la caja y las **monedas** del monedero | (ninguno) |
| Distrito terminado | **pestillo retirado** (15 en la cámara) | (ninguno) |
| Concepto | **llave**, en el **llavero** | «Repasar ahora», «Repasar esta llave» |
| Repaso diario | **el trabajito de la noche**; sin pendientes, **noche libre** | «Repasar ahora» |
| Explicación visual | **lámina**, con su **manivela** | «Ver la lámina paso a paso», «Paso adelante» |
| Error de compilación | **ficha del Escribano** con su **artículo** (`E0382`) | «Ver el mensaje original de `rustc`» |
| Pánico al ejecutar | **parte de la inspectora** | (ninguno) |
| Pistas | **estetoscopio, rayos X, chuleta**; aparte, **silenciador** | «Pedir pista al Tuerto», «Usar el estetoscopio», «Mirar con rayos X», «Ver la chuleta», «Poner el silenciador» |
| Logros | **insignias**, en el **estuche** | «Ver insignia» |
| Estadísticas | **expediente** | (ninguno) |
| Apuntes y glosario | **cuaderno** | «Abrir el cuaderno» |
| Escribir y compilar código (escritorio) | **taller** | «Compilar y probar», «Preparar el taller» |
| Datos que se comparten, solo si quieres [usuario U04] | **datos de uso**; cada cosa enviada es un **hecho** (P38) | «Compartir datos de uso», «Ahora no», «Borrar lo enviado» |
| El juego de terminal original, en línea [usuario U05] | **modo clásico (terminal)**, en `revientacajas-terminal.joseardiles.online` | «Jugar al modo clásico (terminal)» |

**Verbos prohibidos en cualquier botón:** Enviar, Aceptar, OK, Continuar, Más información,
Reintentar, Skip, Submit y Abrir a secas; en la pregunta de los datos de uso, tampoco «Aceptar
todo» ni «Rechazar» [usuario U04]. **Ningún botón lleva flechas tipográficas.** Los botones que
vuelven atrás siempre dicen adónde: «Volver al plano», «Volver a la portada», «Volver a Ajustes».
**Palabras que no salen en pantalla:** «telemetría», «analítica», «rastreo» ni *tracking* (se dice
«datos de uso») [usuario U04]; «beta» ni «alfa» para nombrar una versión publicada (se dice
«Versión temprana 0.1») ni «próximamente» con fecha [usuario U05].

[Detalle: decisiones y vocabulario de UX](plan/secciones/ux-pantallas-y-componentes.md#0-resumen-de-decisiones-de-ux)
y [verbos canónicos](plan/canon.md#b9-verbos-de-los-botones).

---

## 4.2 Arquitectura de información y navegación

La **arquitectura de información** es el orden de las cosas: qué objetos manipula quien juega,
cómo se relacionan y por qué camino se llega a cada pantalla.

### 4.2.1 Modelo de objetos

```mermaid
flowchart LR
  PAR["Partida<br/>(alias, trato, silueta, pañuelo)"] --> PLA["Plano de Herrumbre<br/>(Línea 1)"]
  PLA --> DIS["Distrito<br/>(paradas 0 a 15 y el Banco)"]
  DIS --> PLAN["El plan del Jefe"]
  DIS --> CAJ["Caja<br/>(hucha, caja fuerte,<br/>caja blindada, caja del distrito)"]
  CAJ --> RUE["Rueda = reto<br/>(14 tipos)"]
  RUE --> RES["Resultado<br/>(siempre explica)"]
  RES --> FIC["Ficha del Escribano<br/>o parte de la inspectora"]
  RES --> LAM["Lámina con manivela"]
  RUE -.->|"practica"| LLA["Llave = concepto<br/>(talla y óxido aparte)"]
  LLA --> LLV["Llavero<br/>(16 aros, 148 llaves)"]
  LLV --> REP["El trabajito de la noche"]
  CAJ -->|"todas las ruedas<br/>alineadas"| APE["La apertura"]
  APE --> INS["Insignias<br/>(estuche)"]
  DIS -->|"caja del distrito<br/>abierta"| PES["Pestillo retirado<br/>(15 en la cámara)"]
  PES --> BAN["Banco Central"]
  PAR --> EXP["Expediente"]
  PAR --> CUA["Cuaderno"]
  PAR --> TRA["La trastienda<br/>(aspecto, práctica, modos)"]
```

### 4.2.2 Mapa de navegación

Cada caja del diagrama es una pantalla con su ruta. Las flechas son los caminos principales; desde
cualquier pantalla de juego se llega además al Cuaderno y a la Pausa.

```mermaid
flowchart TD
  subgraph ENT["Entrada"]
    POR["/ Portada<br/>la puerta y el dial"]
    PAR["/partidas<br/>¿Quién juega?"]
    BIE["/bienvenida<br/>Antes de subir al tren<br/>(solo la primera vez)"]
  end
  subgraph HIS["Historia"]
    PLANO["/plano<br/>Plano y vista Ciudad"]
    FDI["/distrito/[id]<br/>Ficha de distrito"]
    PLJ["/distrito/[id]/plan<br/>El plan del Jefe"]
    CER["/distrito/[id]/caja/[caja]/rueda/[n]<br/>La cerradura"]
    LAMF["/distrito/[id]/lamina/[guion]<br/>Lámina a pantalla completa"]
    RCJ["/distrito/[id]/caja/[caja]/resumen<br/>Resumen de la caja"]
    RDI["/distrito/[id]/resumen<br/>Resumen del distrito"]
    BANCO["/banco<br/>El golpe del siglo"]
  end
  subgraph CON["Consulta y progreso"]
    LLAV["/llavero"]
    REPA["/repaso<br/>El trabajito de la noche"]
    INSI["/insignias<br/>el estuche"]
    EXPE["/expediente<br/>Resumen y Diario"]
    CUAD["/cuaderno/..."]
  end
  subgraph MOD["Trastienda y modos"]
    TRAS["/trastienda"]
    MERC["/mercado<br/>El mercado del Tuerto"]
    PRAC["/practica/[concepto]<br/>La mesa de trabajo"]
    GOLP["/golpe-del-dia"]
    RONDA["/contrarreloj<br/>La ronda del sereno"]
    CLAS["/clasico<br/>La máquina del Tuerto"]
  end
  subgraph SIS["Sistema"]
    AJU["/ajustes/[seccion]"]
    CRE["/creditos"]
    TAL["/taller (solo escritorio)"]
    ESC["/escritorio (solo web)"]
    PRIV["/privacidad<br/>Privacidad"]
    ENVI["/ajustes/datos/enviados<br/>Lo que se ha enviado"]
  end
  POR --> PAR
  POR --> BIE --> FDI
  POR --> PLANO --> FDI
  FDI --> PLJ --> CER
  FDI --> CER
  CER --> LAMF
  CER --> RCJ --> CER
  RCJ --> RDI --> PLANO
  RDI --> BANCO
  POR --> REPA
  POR --> GOLP
  POR --> LLAV --> REPA
  LLAV --> PRAC
  POR --> INSI
  POR --> EXPE
  POR --> CUAD
  POR --> TRAS
  TRAS --> PRAC
  TRAS --> RONDA
  TRAS --> CLAS
  PLANO --> MERC
  MERC --> CLAS
  POR --> AJU
  POR --> CRE
  POR -.-> TAL
  POR -.-> ESC
  AJU --> ENVI
  AJU --> PRIV
  PLANO -.-> PRIV
```

### 4.2.3 Catálogo de pantallas y rutas

La numeración es la de la sección de UX, ampliada por el canon (tabla b.8). El título de la ventana
sigue siempre el patrón «lo más concreto primero, punto, nombre del juego», sin rayas ni puntos
medios: «El Puerto. Caja fuerte 2. Rueda 3 de 5. Revientacajas». Al cambiar de ruta, el título
cambia y se anuncia al lector de pantalla.

| Id | Pantalla | Ruta o tipo | Dónde se describe |
|---|---|---|---|
| P01 | Portada (menú principal) | `/` | 4.4.1 |
| P02 | ¿Quién juega? | `/partidas` | 4.4.2 |
| P03 | Antes de subir al tren | `/bienvenida` | 4.4.3 |
| P04 | Escena de diálogo | Capa sobre la pantalla en curso | 4.4.4 |
| P05 | Plano de Herrumbre (vistas Plano y Ciudad) | `/plano`, `/plano?vista=ciudad` | 4.5.1 |
| P06 | Ficha de distrito | `/distrito/[id]` | 4.5.2 |
| P07 | El plan del Jefe | `/distrito/[id]/plan` | 4.5.3 |
| P08 | La cerradura (pantalla de reto) | `/distrito/[id]/caja/[caja]/rueda/[n]` | 4.6.1 a 4.6.3 |
| P08.1 a P08.16 | Variantes por tipo de reto, minijuegos y montaje web | Misma ruta | 4.6.4 |
| P08.17 | La ronda del sereno (contrarreloj) [ficha nueva] | `/contrarreloj` | 4.6.5 |
| P08.18 | La mesa de trabajo (práctica libre) [ficha nueva] | `/practica/[concepto]` | 4.6.5 |
| P08.19 | Golpe del día [ficha nueva] | `/golpe-del-dia` | 4.6.5 |
| P09 | Resultado | Capa de P08 | 4.7.1 |
| P10 | Ficha del Escribano | Capa de P08 | 4.7.2 |
| P11 | Parte de la inspectora | Capa de P08 | 4.7.3 |
| P12 | Lámina a pantalla completa | `/distrito/[id]/lamina/[guion]` | 4.7.4 |
| P13 | La apertura | Capa de P08 | 4.7.5 |
| P14 | Resumen de la caja | `/distrito/[id]/caja/[caja]/resumen` | 4.8.1 |
| P15 | Resumen del distrito | `/distrito/[id]/resumen` | 4.8.2 |
| P16 | Llavero | `/llavero` (y pestaña del expediente) | 4.9.1 |
| P17 | El trabajito de la noche | `/repaso`, `/repaso?parada=5` | 4.9.2 |
| P18 | Insignias (el estuche) | `/insignias` (y pestaña del expediente) | 4.9.3 |
| P19 | Expediente (Resumen y Diario) | `/expediente`, `/expediente/diario` | 4.9.4 |
| P20 | Cuaderno | `/cuaderno/apuntes/[concepto]`, `/cuaderno/glosario/[termino]`, `/cuaderno/laminas/[id]`, `/cuaderno/articulos/[codigo]`, `/cuaderno/sellos` | 4.9.5 |
| P21 | El carrito del Tuerto (pistas) | Panel de P08 | 4.6.6 |
| P22 | Ajustes | `/ajustes/[seccion]` | 4.11.1 |
| P23 | Pausa | Diálogo | 4.4.5 |
| P24 | Créditos (con el apartado «Esta versión» hasta la 1.0 [usuario U05]) | `/creditos`, `/creditos#esta-version` | 4.11.3 |
| P25 | Taller (solo escritorio), con «Preparar el taller» | `/taller`, `/taller/preparar`, `/taller/etapa/[n]` | 4.10.5 |
| P26 | Exportar e importar progreso | Diálogo | 4.11.2 |
| P27 | Diálogos de confirmación | Diálogo | 4.11.5 |
| P28 | Errores del sistema | Según el error | 4.11.6 |
| P29 | Estados vacíos | Dentro de cada pantalla | 4.11.7 |
| P30 | El golpe del siglo (cámara, giro y epílogo) | `/banco` | 4.8.4 |
| P31 | Atajos de teclado | Diálogo | 4.11.4 |
| P32 | Avisos recientes | Panel | 4.11.4 |
| P33 | Versión de escritorio (solo web) [ficha nueva] | `/escritorio` | 4.10.4 |
| P34 | El mercado del Tuerto (cosméticos) [ficha nueva] | `/mercado` | 4.10.2 |
| P35 | La trastienda [ficha nueva] | `/trastienda` | 4.10.1 |
| P36 | La máquina del Tuerto (modo clásico) [ficha nueva] | `/clasico` | 4.10.3 |
| P37 | Privacidad [nuevo, usuario U04] | `/privacidad` | 4.11.8 |
| P38 | Lo que se ha enviado [nuevo, usuario U04] | `/ajustes/datos/enviados` | 4.11.8 |
| Desarrollo | Galería de componentes y retos de desarrollo (solo en la compilación de desarrollo; en el dominio principal llevan a P28-13) | `/dev/galeria`, `/dev/reto/[id]` | 4.12.1 |

**Ruta reservada** [usuario U04]: `/datos/` es del Worker de los datos de uso (6.11.6). Ninguna
pantalla puede usarla y el *service worker* no la intercepta. La pregunta de los datos de uso, su
ajuste y P38 solo entran en la compilación si trae la opción (4.11.8).

Rutas que **dejan de existir** [canon K27]: `/ciudad`, `/nivel/...`, `/archivo`,
`/expediente/llavero` y `/final`. Si alguien abre una rueda bloqueada por un enlace directo, el juego
le lleva a la ficha del distrito con el aviso «Esta caja se abre al terminar la anterior».

### 4.2.4 Capas y la tecla Escape

| Capa | Ejemplos | ¿Bloquea lo de abajo? | Adónde va el foco al abrir | Qué hace Escape |
|---|---|---|---|---|
| 0. Pantalla | Plano, cerradura, ajustes | No aplica | Al título (`h1` con `tabindex="-1"`) tras navegar | En la cerradura sin nada abierto, abre la **pausa** |
| 1. Panel lateral no modal | Carrito del Tuerto, ficha de distrito sobre el plano, cuaderno dentro de una caja | No | Al título del panel | Cierra el panel y devuelve el foco al botón que lo abrió |
| 2. Hoja inferior (móvil) | Carrito, ficha de distrito | Sí (modal en móvil) | Al título | Cierra la hoja |
| 3. Diálogo modal | Confirmaciones, importar, pausa, atajos | Sí (`<dialog>` con `showModal()`, el resto inerte) | Al primer control útil, o al título si hay que leer antes de decidir | Cierra sin hacer nada (la opción segura) |
| 4. Etiqueta de equipaje | Glosario, ayudas | No | No mueve el foco | Cierra solo la etiqueta |
| 5. Avisos breves | Insignia conseguida, progreso exportado | No | No mueve el foco | Cierra el aviso más reciente si el foco no está en otra capa |
| 6. Escena orquestada | La apertura | Sí, de 0,8 a 2,6 s | Al botón «Saltar la animación» | **Salta** al estado final |

Escape cierra **solo la capa de arriba**. Nunca saca de una pantalla de golpe.

### 4.2.5 Navegación global

- **Barra superior (HUD)** en las pantallas de juego (plan, cerradura, resumen): placa con dónde
  estás, bolsa, monedas, pilotos de alarma, **Cuaderno** y **Pausa**. En el resto de pantallas, un
  botón que dice adónde vuelve («Volver al plano», «Volver a la portada») y el nombre de la pantalla
  en su placa.
- **La ayuda, siempre en el mismo sitio** (WCAG 3.2.6): «Pedir pista al Tuerto» siempre abajo, junto
  al botón principal de la cerradura, desde la parada 1 (en el prólogo, el mismo botón dice «Pedir
  pista al Jefe»: ver la presentación de la cerradura en 4.6.1); «Cuaderno» siempre arriba a la derecha; «Atajos de teclado»
  siempre en la pausa y con la tecla `?`.
- **Botón atrás** del navegador, del ratón o de Android: equivale a cerrar la capa de arriba o a
  «Volver». En la cerradura, con una combinación elegida y sin probar, pregunta antes (P27-2).
- **Enlaces profundos:** toda pantalla tiene ruta propia y se puede abrir directamente.
- **Guardado automático** tras cada resultado, en el momento (como mucho una escritura cada 500 ms). No hay botón de guardar; la pausa
  dice «Guardado hace 3 segundos».
- **Salir de una caja no cuesta nada** [canon K46]: «Esta caja te esperará como la dejaste». Sin
  confirmación por defecto (se puede activar en Ajustes, Juego).

### 4.2.6 Atajos de teclado

Los atajos de una sola tecla solo funcionan fuera de campos de texto, del editor y de los
reguladores, y se pueden **apagar o reasignar** (WCAG 2.1.4). En las teclas se usa la etiqueta del
teclado español.

| Tecla | Dónde | Acción | Reasignable |
|---|---|---|---|
| `Escape` | Todo | Cierra la capa de arriba; en la cerradura sin nada abierto, abre la pausa | No |
| `?` o `F1` | Todo | Abre «Atajos de teclado» | No |
| `1` a `6` | Cerradura | Elige esa opción y gira el dial | Sí |
| `Intro` | Cerradura | Probar combinación | No |
| `N` | Cerradura | No lo sé todavía | Sí |
| `P` | Cerradura | Pedir pista al Tuerto | Sí |
| `S` | Cerradura | Cambiar la seguridad | Sí |
| `L` | Cerradura y resultado | Ver la lámina paso a paso (en móvil, pestaña Lámina) | Sí |
| `O` | Ficha del Escribano | Ver el mensaje original de `rustc` | Sí |
| `C` | Pantallas de juego | Abrir el cuaderno | Sí |
| `V` | Plano | Cambiar entre vista Plano y vista Ciudad | Sí |
| `T` | Lámina y llavero | Ver como tabla | Sí |
| `M` | Todo | Silenciar o devolver el sonido | Sí |
| `/` | Cuaderno | Ir a la búsqueda | Sí |
| `←` `→`, `Espacio`, `Inicio`, `Fin` | Lámina (foco en la manivela) | Paso atrás y adelante, reproducir o pausar, al principio, hasta el final | No |
| `Espacio`, `Escape` o cualquier tecla | Apertura | Saltar la animación | No |
| `Ctrl` + `Intro` | Editor del taller | Compilar y probar | No |
| `Escape` y después `Tab` | Editor | Salir del editor | No |

Cambios respecto a las secciones [canon K57]: la lámina pasa de `A` a `L`; el mensaje original de
`rustc` pasa de `M` a `O`; `M` queda para el sonido.

[Detalle: arquitectura de información](plan/secciones/ux-pantallas-y-componentes.md#2-arquitectura-de-información-y-navegación),
[rutas canónicas](plan/canon.md#b8-pantallas-y-rutas-canónicas) y
[atajos canónicos](plan/canon.md#d15-atajos-de-teclado).

---

## 4.3 Flujos clave

Un **flujo** es el camino que sigue alguien para conseguir algo. Estos son los ocho que más
importan. En todos se cumple la misma regla: **nada se pierde nunca** (ruedas alineadas, monedas,
llaves, rango, oficio, pestillos e insignias).

### 4.3.1 Primera vez

```mermaid
flowchart TD
  A["Abre el juego por primera vez"] --> B["tema-inicial.js lee el sistema<br/>antes de pintar: modo de color,<br/>movimiento reducido, contraste alto"]
  B --> C["P01 Portada sin partidas<br/>«Empezar el golpe» con el foco"]
  C --> D["P03 Antes de subir al tren<br/>alias (ya pone Gato), trato, dificultad Oficial,<br/>silueta y pañuelo; tamaño del texto,<br/>modo de color y animaciones ya rellenos"]
  D -->|"Subir al tren"| E["P04 Escena: llegada en el tren nocturno<br/>al andén de la Estación del Norte (saltable)"]
  E --> F["El plan del Jefe del prólogo<br/>con micro-preguntas"]
  F --> G["Primera caja: la taquilla de la estación<br/>(el juego clásico, sin Rust)<br/>Ferro señala el dial una sola vez"]
  G --> I["Primera apertura, corta: la taquilla<br/>es la caja 1 de 4 del prólogo (K103)"]
  I --> J["Insignia «Primer clac»<br/>En la web se pide al navegador<br/>que guarde la partida de forma permanente"]
  J --> H["Dos huchas de 4 ruedas (cajas 2 y 3)<br/>y la caja del distrito J00 (caja 4)"]
  H --> H2["Girar la manivela: apertura completa de J00<br/>y el carné de la banda"]
  H2 --> K["P05 Plano: Ferro señala la Línea 1<br/>«Empezar el Barrio de los Casilleros»"]
  K --> L["P05: la pregunta de los datos de uso, una vez,<br/>con «Ahora no» igual de visible<br/>(solo si la compilación la trae)"]
```

Reglas del primer contacto:

- **Nada antes de jugar** salvo una pantalla opcional en la que todo ya está elegido. Ni registro, ni
  correo, ni condiciones.
- **La pregunta de los datos de uso** [usuario U04] llega **después** del prólogo, en el plano y una
  sola vez por partida, tras el consejo de Ferro y nunca a la vez. No es un diálogo: es un panel que
  no bloquea, con «Compartir datos de uso» y «Ahora no» del mismo peso, y mientras no se contesta
  no se envía nada (4.11.8). Así se mantiene «Nada antes de jugar».
- La petición de **almacenamiento permanente** del navegador llega **después** de la primera caja,
  cuando ya hay algo que perder. Si el navegador la niega, no se insiste: queda una línea en
  Ajustes, Tus datos.
- Ferro enseña solo lo que se va a usar **ahora** (dial, ruedas, pista, lámina, cuaderno, llavero),
  una vez cada cosa.
- Quien usa lector de pantalla encuentra en P03, plegado, un único consejo: «Para leer código, sube
  el nivel de puntuación de tu lector a "Todo"».

### 4.3.2 Volver a jugar

```mermaid
flowchart TD
  A["Abre el juego"] --> B{"¿Cuántas partidas<br/>hay en el equipo?"}
  B -- "una" --> C["P01 Portada con «Seguir el golpe»<br/>El Puerto, caja fuerte 2 de 4"]
  B -- "varias" --> D["P01 Portada con la última partida usada<br/>y «Cambiar de partida»"]
  D -->|"Cambiar de partida"| E["P02 ¿Quién juega?"] --> C
  C --> F{"¿Hay llaves que piden repaso?"}
  F -- "sí" --> G["Bajo «Seguir el golpe»:<br/>«3 llaves piden repaso. Unos 4 minutos.»<br/>[Repasar ahora]"]
  F -- "no" --> H["Sin línea extra"]
  C --> I{"¿Más de 7 días sin jugar?"}
  I -- "sí" --> J["Reme: «Qué bien verte por aquí.<br/>Quitemos un poco de óxido.»<br/>Puesta al día: 5 ruedas sin alarmas, opcional"]
  C -->|"Seguir el golpe"| K["Vuelve exactamente a la rueda<br/>donde lo dejó"]
```

### 4.3.3 Jugar un distrito

```mermaid
flowchart TD
  A["P05 Plano"] -->|"elige parada"| B["P06 Ficha de distrito"]
  B -->|"distrito nuevo"| PA{"¿Quiere hacer la<br/>prueba de acceso?"}
  PA -- "sí" --> PR["8 ruedas N2 y N3, sin pistas ni alarmas<br/>con 7 aciertos, parada convalidada"]
  PA -- "no" --> C["P07 El plan del Jefe<br/>situación, metáfora, código, regla<br/>y 2 preguntas sin chuleta"]
  B -->|"ya empezado"| D["Seguir en El Puerto"]
  C -->|"Empezar la primera caja"| E["P08 La cerradura: rueda 1"]
  D --> E
  E -->|"Probar combinación"| F["P09 Resultado"]
  F -->|"Siguiente rueda"| G{"¿Quedan ruedas<br/>sin alinear?"}
  G -- "sí" --> E
  G -- "no" --> H["Girar la manivela"]
  H --> I["P13 La apertura corta"] --> J["P14 Resumen de la caja"]
  J -->|"Siguiente caja"| K{"¿Toca la caja del distrito?"}
  K -- "no" --> E
  K -- "sí, con llaves flojas" --> RJ["Revisión del Jefe<br/>(opcional, sin alarmas, nunca bloquea)"]
  K -- "sí" --> CD["Caja del distrito<br/>web: montaje; escritorio: código real"]
  RJ --> CD
  CD --> L["P13 La apertura completa<br/>y pestillo retirado"] --> M["P15 Resumen del distrito"]
  M -->|"Ir a El Archivo Municipal"| B
  J -.->|"opcional"| BL["Caja blindada<br/>6 ruedas, más botín"]
```

Reglas: el orden de las cajas es fijo (cada una abre la siguiente). La **caja blindada** es
opcional y se puede jugar cuando se quiera desde la ficha del distrito. Si en las dos primeras cajas
el acierto al primer intento sin pistas supera el 90 %, la ficha ofrece el **examen de acceso**
(5 ruedas N3; con 4 aciertos se va directo a la caja del distrito).

### 4.3.4 Fallar y aprender

```mermaid
flowchart TD
  A["Probar combinación"] --> B{"¿Qué ha pasado?"}
  B -- "acierto" --> Q{"¿Toca la pregunta<br/>del porqué?"}
  Q -- "no" --> OK["La rueda encaja<br/>botín a la bolsa"]
  Q -- "sí y acierta" --> OK
  Q -- "sí y falla" --> OKD["Encaja con dudas<br/>mitad de botín, sin piloto"]
  B -- "casi<br/>(primer paso bien)" --> CA["Sin piloto<br/>«Casi. Has visto que no compila,<br/>pero el motivo es otro»"]
  B -- "No lo sé todavía" --> NS["Sin piloto<br/>«Mejor decirlo que adivinar. Vamos a mirarlo juntos.»"]
  B -- "fallo" --> S{"¿Llevaba puesto<br/>el silenciador?"}
  S -- "sí" --> SI["Sin piloto<br/>«El silenciador ha evitado la alarma.»"]
  S -- "no" --> AL["Piloto rojo late 2 veces<br/>Alarmas: 2 de 3"]
  AL --> AG{"¿Es el tercer piloto?"}
  AG -- "sí" --> GEN["Alarma general: la bolsa pierde<br/>la mitad (una sola vez)<br/>Reme ofrece «Bajar una marcha»"]
  AG -- "no" --> EX
  GEN --> EX
  SI --> EX
  CA --> EX
  NS --> EX
  EX["P09 Explicación completa<br/>la respuesta, por qué, por qué tentaba tu opción"] --> T{"¿Tipo de error?"}
  T -- "no compila" --> F10["P10 Ficha del Escribano<br/>con el mensaje real de rustc"]
  T -- "pánico al ejecutar" --> F11["P11 Parte de la inspectora<br/>linterna sobre la línea"]
  T -- "salida distinta" --> F12["Salida esperada y la tuya,<br/>lado a lado, diferencias marcadas"]
  F10 --> LAM["Botón principal:<br/>Ver la lámina paso a paso"]
  F11 --> LAM
  F12 --> LAM
  LAM -->|"Siguiente rueda"| V["La rueda vuelve después de 2 ruedas<br/>con otra variante del mismo concepto"]
  EX --> R2{"¿2 fallos seguidos<br/>en el mismo concepto?"}
  R2 -- "sí" --> REF["Refuerzo de Reme (gratis):<br/>lámina con el código del reto,<br/>ejemplo resuelto y reto de completar"]
  EX --> LS{"¿Había marcado «Lo sé»?"}
  LS -- "sí" --> HC["Nota bajo el veredicto:<br/>marcaste «Lo sé» y no era así;<br/>esto se recuerda muy bien después"]
```

Lo que **nunca** enciende un piloto: «No lo sé todavía», el «casi», fallar la pregunta del porqué,
pedir pistas, un error de compilación o una prueba que falla en el taller, ni el tiempo que se
tarde. Lo que **nunca** se pierde al fallar: ruedas alineadas, monedas del monedero, llaves, rango,
oficio, pestillos e insignias. La bolsa solo se reduce con la alarma general, una vez por caja.

### 4.3.5 Repasar

```mermaid
flowchart TD
  A["Aviso en la portada o el plano:<br/>«3 llaves piden repaso. Unos 4 minutos.»"] -->|"Repasar ahora"| R
  B["P16 Llavero<br/>filtro: piden repaso"] -->|"Repasar ahora"| R
  B -->|"una llave"| C["Detalle de la llave"] -->|"Repasar esta llave"| R
  P["P06 Ficha de distrito"] -->|"Repasar aquí"| R
  R["P17 El trabajito de la noche<br/>hasta 10 ruedas mezcladas, de 8 a 12 min<br/>sin alarmas; cuaderno cerrado"] --> D["Cada acierto limpio sube la llave<br/>y le quita el óxido"]
  D --> E["Resumen: llaves desoxidadas<br/>y próxima cita"]
  E --> F["Seguir el golpe o Volver al llavero"]
  G["No hay llaves pendientes"] --> H["Noche libre:<br/>«Todas tus llaves brillan.<br/>Vuelve mañana o sigue el golpe.»"]
```

### 4.3.6 Cambiar ajustes

```mermaid
flowchart TD
  A["Portada: Ajustes"] --> C["P22 Ajustes completos"]
  B["Pausa, desde cualquier caja"] --> Q["Ajustes rápidos en la pausa:<br/>modo de color, tamaño del texto,<br/>animaciones, volumen, subtítulos"]
  Q -->|"Todos los ajustes"| C
  C --> D["Cada cambio se aplica al momento<br/>y se ve en la muestra de la sección"]
  D --> E["Se guarda solo:<br/>presentación en rc.ajustes.v1;<br/>reglas de juego, en la partida"]
  C --> F["Restablecer esta sección"]
  F --> G["Aviso breve con «Deshacer» durante 10 s<br/>que queda en Avisos recientes"]
```

### 4.3.7 Taller de escritorio

```mermaid
flowchart TD
  A["Portada, trastienda o caja del distrito<br/>(versión de escritorio)"] --> B["Estado del taller"]
  B -->|"Rust listo"| C["P25 Taller libre<br/>o caja del distrito en modo escritura"]
  B -->|"sin Rust"| D["Preparar el taller:<br/>instalar Rust con rustup en 4 pasos"]
  D -->|"Comprobar otra vez"| B
  B -->|"Rust anterior a 1.85"| E["Pedir rustup update<br/>con la orden para copiar"]
  B -->|"falta wasm32-wasip1"| F["Diálogo: qué se va a ejecutar<br/>rustup target add wasm32-wasip1"]
  F -->|"Preparar el taller"| H["Salida en vivo"]
  H -->|"termina bien"| C
  H -->|"falla"| I["Error con causa y siguiente paso"]
  C -->|"Compilar y probar"| J["Ficha del Escribano (errores)<br/>o ensayo (pruebas)"]
  J -->|"pasan todas"| K["Rueda alineada"]
  W["Versión web"] --> X["Caja del distrito en modo montaje<br/>y enlace a «Versión de escritorio»"]
```

### 4.3.8 Insignias, datos y final

| Flujo | Camino | Detalle |
|---|---|---|
| Ver una insignia | Aviso «Insignia conseguida: Manos limpias» [Ver insignia], o Portada, Pausa o Resumen de la caja, y después Insignias | El detalle dice la condición, dónde y cuándo se consiguió y su texto de ambiente; las bloqueadas, qué falta, con enlace al distrito |
| Exportar progreso | Ajustes, Tus datos, «Exportar progreso» | Web: descarga; escritorio: diálogo de guardar. Archivo `revientacajas-gato-2026-12-16.json` y aviso con su nombre |
| Importar progreso | Ajustes, Tus datos, o ¿Quién juega?, «Importar progreso» | El núcleo valida el archivo, se ve un resumen (alias, distritos, insignias, llaves, fecha) y se elige «Importar como partida nueva» o «Sustituir la partida actual» (con confirmación) |
| Compartir datos de uso o no [usuario U04] | La pregunta en P05 tras el prólogo, o Ajustes, Tus datos, «Compartir datos de uso» | Apagado por defecto. Encenderlo desde Ajustes sin haber visto la pregunta abre la misma pregunta en un diálogo; apagarlo no pide confirmación y borra al momento lo pendiente de enviar (4.11.8) |
| Ver y descargar lo enviado [usuario U04] | Ajustes, Tus datos, «Ver lo que se ha enviado» (P38) | Cada sesión enviada, con sus hechos en frases y «Ver el texto tal cual»; «Descargar lo enviado» guarda los lotes tal cual salieron |
| Borrar lo enviado [usuario U04] | P38, «Borrar lo enviado» | Confirmación P27-11; sin conexión, P28-15. Aviso al terminar: «Borradas 12 sesiones del servidor.» |

```mermaid
flowchart LR
  A["15 pestillos retirados"] --> B["/banco: fases 1 a 5<br/>del Banco Central"]
  B --> C["La apertura de la cámara<br/>(15 pestillos)"]
  C --> D["Escena del giro:<br/>el Jefe es Ferrán"]
  D --> E{"¿Escritorio con<br/>el taller preparado?"}
  E -- "sí" --> F["Fase 6: escribe tu cerradura<br/>(código real)"]
  E -- "no" --> G["Fase 6 en montaje<br/>e invitación al escritorio"]
  F --> H["Epílogo"]
  G --> H
  H --> I["Créditos (con el dibujo ASCII<br/>del juego de terminal)"]
  I --> J["Portada en «Noches libres»"]
```

[Detalle: flujos de UX](plan/secciones/ux-pantallas-y-componentes.md#26-flujos) y
[bucles de juego](plan/secciones/sistemas-de-juego.md#2-los-tres-bucles).

---

## 4.4 Pantallas de entrada y menús

### 4.4.1 P01 Portada y menú principal

**Objetivo.** Volver al golpe en un clic y presentar el objeto memorable del juego: la puerta de la
cámara del Banco Central, con sus 15 pestillos y el dial.

**Contenido, por orden de importancia.** 1) «Seguir el golpe» con el lugar exacto. 2) Lo que toca
esta noche: llaves que piden repaso y golpe del día, si los hay. 3) La puerta con los 15 pestillos
(progreso global) y el dial. 4) El resto del menú. 5) El selector de modo de color.

**Escritorio (1280 px o más).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│                                Modo de color  [Como el sistema] [Según la hora] [Noche] [Día]    │
│  Revientacajas        (logo de rotulista,         ╭──── puerta de la cámara (render 3D) ──────╮ │
│  el golpe del siglo    pan de oro)                │  ▮ ▮ ▮ ▮          pestillos         ▯ ▯ ▯  │ │
│  ──────◆──────                                    │ ▮          ╭ FERRÁN Y CÍA. ╮           ▯ │ │
│  ╭─ Esta noche ─────────────────────╮             │ ▮                ╭───────╮              ▯ │ │
│  │ Seguir el golpe                  │◀── aguja ───┼──────────────────┤ dial  │              ▯ │ │
│  │ El Puerto, caja fuerte 2 de 4    │             │ ▯                ╰───────╯              ▯ │ │
│  │ Repasar ahora                    │             │ ▯                bocallave              ▯ │ │
│  │ 3 llaves piden repaso.           │             │  ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯ ▯   │ │
│  │ Unos 4 minutos.                  │             ╰───────────────────────────────────────────╯ │
│  │ Empezar el golpe del día         │               4 de 15 pestillos retirados.                 │
│  │ 5 ruedas, unos 8 minutos         │               Cada distrito que terminas retira uno.       │
│  ╰──────────────────────────────────╯                                                            │
│    Tu banda                                                                                      │
│    Plano de Herrumbre                                                                            │
│    Vas por la parada 5 de la Línea 1                                                             │
│    Expediente                                                                                    │
│      Llavero         Insignias: 9 de 116 en el estuche                                           │
│    Cuaderno                                                                                      │
│    La trastienda                                                                                 │
│    Taller                                                                                        │
│                                                                                                  │
│    Ajustes                                                                                       │
│    Cambiar de partida (ahora juega Gato)                                                         │
│    Salir del juego                                                Créditos y licencias           │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ▮ pestillo retirado: el cerradero abierto deja salir luz de sodio   ▯ pestillo echado (hierro)
  Cada tecla del modo de color lleva su texto; la activa, además, hundida y con su nombre accesible
```

Rejilla: 5 columnas para el menú y 7 para la puerta, con márgenes de 48 px. La puerta mide hasta
760 px y se adapta a la altura de la ventana. El dial mide 364 px dentro de la puerta: es el héroe.

**Móvil (390 px).**

```
┌──────────────────────────────────────┐
│ Revientacajas                        │
│ el golpe del siglo                   │
│ Modo de color: como el sistema ▾     │
│ ▮▮▮▮▯▯▯▯▯▯▯▯▯▯▯ 4 de 15 pestillos    │
│ Esta noche                           │
│ ╭──────────────────────────────────╮ │
│ │ Seguir el golpe                  │ │
│ │ El Puerto, caja fuerte 2 de 4    │ │
│ ╰──────────────────────────────────╯ │
│ Repasar ahora                        │
│ 3 llaves piden repaso. Unos 4 min.   │
│ Empezar el golpe del día             │
│ Tu banda                             │
│ Plano de Herrumbre                   │
│ Expediente (llavero e insignias)     │
│ Cuaderno                             │
│ La trastienda                        │
│                                      │
│ Ajustes                              │
│ Cambiar de partida (ahora juega Gato)│
│ Créditos y licencias                 │
└──────────────────────────────────────┘
```

En móvil el menú va antes que la puerta, que se reduce a una franja con la tira de pestillos; el
dial no aparece en la portada móvil. El modo de color es un desplegable que enseña siempre el valor activo.

![Portada de noche: la puerta de la cámara con sus pestillos, el dial apuntando a «Seguir el golpe» y el menú a la izquierda](plan/maquetas/capturas/portada-noche.png)

![Portada de día: la pared pasa a celadón; la puerta conserva su esmalte verde porque es un objeto](plan/maquetas/capturas/portada-dia.png)

| Móvil, de noche | El dial siguiendo al foco |
|---|---|
| ![Portada en un móvil de 390 px, de noche](plan/maquetas/capturas/movil-portada-noche.png) | ![El dial gira hasta apuntar a «Insignias» cuando esa opción recibe el foco](plan/maquetas/capturas/portada-apunta-insignias-noche.png) |

Las capturas son de la maqueta, anterior al canon: donde dicen «Repasar llaves», «9 de 33» y
«Empezar una partida nueva», el juego dirá **«Repasar ahora»**, **«9 de 116»** y **«Cambiar de
partida»** (canon e.6). La maqueta tampoco tiene aún la tecla «Según la hora» del selector, y solo
probó 5 entradas del menú: se rehace con el menú agrupado y se captura también a 390 px (4.17).

**Interacciones.**

- El menú no es una lista plana: tiene **dos bloques con subtítulo en minúscula de frase** («Esta
  noche»: Seguir el golpe, Repasar ahora y Empezar el golpe del día; «Tu banda»: Plano de Herrumbre,
  Expediente, con Llavero e Insignias como accesos directos a sus pestañas de P19, Cuaderno, La
  trastienda y Taller) y **un pie** (Ajustes, Cambiar de partida, Créditos y licencias y Salir del
  juego). Cada bloque es una lista dentro de `nav` con `aria-label="Menú principal"`, con su
  subtítulo como encabezado. **El dial sigue solo a los dos bloques**, como mucho 8 posiciones; el pie
  no lo mueve. Al mover el foco o el puntero por los bloques, **el dial gira** hasta apuntar a esa
  opción: calcula el ángulo desde su
  centro hasta el punto más cercano de la opción y gira a saltos de trinquete (un diente por marca de
  la esfera, 150 ms por posición), con un tic por salto si los efectos suenan. El dial es
  `aria-hidden`: para el lector de pantalla solo existe el menú.
- Las flechas arriba y abajo recorren el menú, además de `Tab`. `Intro` activa.
- Pulsar un pestillo de la puerta abre la ficha de ese distrito (solo con puntero; el equivalente
  accesible es el plano).
- El selector de modo de color cambia los colores con un fundido de 400 ms, como una lámpara que se
  enciende.
- No hay animación de fondo: la lluvia y la ciudad **se oyen**, no se ven moverse. Nada se mueve si
  la persona no hace nada.
- Huevo de pascua: llevar el dial al cero tres veces enseña el logo ASCII del juego de terminal
  (insignia secreta «Vuelta al cero»). El gesto vale con puntero, con el dedo y con teclado: tres
  pulsaciones seguidas en la marca 0 de la esfera, o la tecla `0` tres veces con el foco en el menú.

**Estados.**

| Estado | Qué se ve |
|---|---|
| Primera vez (sin partidas) | Menú reducido: «Empezar el golpe» (principal), «Importar progreso», «Ajustes», «Créditos y licencias», «Salir del juego». Los 15 pestillos echados. Debajo: «Las partidas se guardan solo en este equipo. No hace falta cuenta.» |
| Con partida | Como el wireframe. «Repasar ahora» solo aparece si hay llaves que piden repaso (y el ajuste de aviso está activo). |
| Golpe del día | Aparece al terminar la parada 1. Ya hecho hoy: «Hecho. El de mañana estará a partir de las 4:00.» |
| Más de 7 días sin jugar | Bajo «Seguir el golpe»: «Qué bien verte por aquí. Te proponemos 5 ruedas para quitar óxido.» [Repasar ahora] |
| Juego terminado | «Seguir el golpe» pasa a «Noches libres: repaso, golpe del día, práctica y cajas pendientes». La puerta aparece abierta. |
| Partida dañada | P28-4 antes de pintar el menú. |
| Navegador sin WebAssembly | P28-1. |
| Web en ventana privada | Línea discreta bajo el menú: «Tu navegador puede borrar esta partida al cerrar la ventana. Guarda una copia desde Ajustes.» |
| Versión web | «Taller» pasa a «Versión de escritorio», con la línea «Para escribir y compilar código de verdad» (lleva a P33). «Salir del juego» no aparece. En el pie, junto a «Créditos y licencias», el enlace «Jugar al modo clásico (terminal)» y, debajo, la línea «Se abre en otra pestaña.»: lleva a `https://revientacajas-terminal.joseardiles.online`, sale del juego y no mueve el dial, como el resto del pie [usuario U05]. |
| Versión temprana (hasta la 1.0) [usuario U05] | Placa pequeña de latón bajo «el golpe del siglo», en la disposición de escritorio y en la de móvil: «Versión temprana 0.1», con el número de la versión publicada. Lleva a Créditos, apartado «Esta versión» (`/creditos#esta-version`); nombre accesible: «Versión temprana 0.1: qué incluye». Nunca «beta» ni «alfa», que en el plan son nombres de hitos, y nunca una fecha [canon K108]. |
| Todo lo publicado está terminado [usuario U05] | Bajo «Seguir el golpe» (que lleva al plano): «Has terminado la primera noche. El tranvía seguirá en una próxima versión.» |

**Movimiento reducido.** Reducidas: el dial salta a la posición sin girar y el cambio de modo dura
120 ms. Mínimas: igual, sin sonido de trinquete y con cambio de modo instantáneo.

**Textos.** Subtítulos «Esta noche» y «Tu banda». «Seguir el golpe», «Empezar el golpe», «Repasar
ahora», «Empezar el golpe del día», «Plano de Herrumbre», «Expediente», «Llavero», «Insignias»,
«Cuaderno», «La trastienda», «Taller», «Ajustes», «Cambiar de partida (ahora juega Gato)», «Salir del
juego», «Créditos y licencias», «4 de 15 pestillos retirados». Hasta la 1.0, «Versión temprana 0.1» y
«Has terminado la primera noche. El tranvía seguirá en una próxima versión.»; en la web, «Jugar al
modo clásico (terminal)» y «Se abre en otra pestaña.» [usuario U05]. El selector de
escritorio son cuatro
teclas con texto: «Como el sistema», «Según la hora», «Noche» y «Día»; sus nombres accesibles:
«Modo de color: como el sistema», «Modo de color: según la hora», «Modo de color: noche», «Modo de
color: día». Con un valor automático, la tecla activa añade el modo de ahora: «Como el sistema:
ahora noche».

[Detalle: P01 en UX](plan/secciones/ux-pantallas-y-componentes.md#p01-portada-la-puerta-y-el-dial)
y [maqueta de la portada](plan/secciones/maquetas.md#3-portada-portadahtml).

### 4.4.2 P02 ¿Quién juega?

**Objetivo.** Elegir, crear o gestionar las partidas guardadas en este equipo (hasta **6**
[canon K70]). En la interfaz se dice «partidas», nunca «perfiles».

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [ Volver a la portada ]          ╭ ¿Quién juega? ╮                                                │
│                                  ╰───────────────╯                                                │
│  Las partidas se guardan solo en este equipo. No hace falta cuenta.                               │
│                                                                                                  │
│  ╭── pared de casilleros (esmalte grabado) ───────────────────────────────────────────────────╮  │
│  │ ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐        │  │
│  │ │ ╭ etiqueta ────╮ │ │ ╭ etiqueta ────╮ │ │ ╭ etiqueta ────╮ │ │                  │        │  │
│  │ │ │ (silueta)    │ │ │ │ (silueta)    │ │ │ │ (silueta)    │ │ │   casillero      │        │  │
│  │ │ │ Gato         │ │ │ │ Lince        │ │ │ │ Abuela Pura  │ │ │   vacío          │        │  │
│  │ │ ╰──────────────╯ │ │ ╰──────────────╯ │ │ ╰──────────────╯ │ │                  │        │  │
│  │ │ ▬▬▬▬▭▭▭▭▭▭▭▭▭▭▭  │ │ ▬▬▭▭▭▭▭▭▭▭▭▭▭▭▭  │ │ ▭▭▭▭▭▭▭▭▭▭▭▭▭▭▭  │ │ [ Nueva partida ]│        │  │
│  │ │ 4 de 15          │ │ 2 de 15          │ │ Prólogo          │ │                  │        │  │
│  │ │ Ayer, 22:40      │ │ 3 de diciembre   │ │ Hace 2 meses     │ │                  │        │  │
│  │ └──────────────────┘ └──────────────────┘ └──────────────────┘ └──────────────────┘        │  │
│  ╰────────────────────────────────────────────────────────────────────────────────────────────╯  │
│     elegida: borde de latón de 2 px y la puerta del casillero entreabierta (cambio de dibujo)     │
│                                                                                                  │
│  [ Jugar como Gato ]   [ Importar progreso ]   [ Gestionar partidas ]                             │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Los casilleros no son tarjetas con sombra: son huecos de una misma pared, con etiquetas de latón y
una silueta distinta por partida.

**Móvil.** Lista vertical de casilleros (silueta, alias, tira de 15 pestillos con «4 de 15», último
juego) y, debajo, los botones apilados: «Jugar como Gato», «Nueva partida», «Importar progreso» y
«Gestionar partidas».

**Interacciones.** Los casilleros forman un grupo de botones de opción («Partidas guardadas»); el
botón principal cambia con la elección («Jugar como Lince»). Doble clic o `Intro` sobre un casillero
equivale a jugar. «Gestionar partidas» abre un diálogo con, por partida, «Cambiar el alias»,
«Exportar progreso» y «Borrar esta partida» (confirmación P27-4). Atajos: flechas para recorrer,
`Intro` para jugar, `Supr` para «Borrar esta partida» (con confirmación).

**Estados.** Con una sola partida, esta pantalla no aparece al arrancar. Con 6, el casillero vacío
dice «Pared llena: borra una partida para crear otra». Una partida que no se puede leer lleva el
sello «Dañada» y la acción «Recuperar la última copia buena» (escritorio) o «Importar una copia»
(web). Las partidas borradas se pueden recuperar durante 30 días desde Ajustes, Tus datos.

[Detalle: P02 en UX](plan/secciones/ux-pantallas-y-componentes.md#p02-quién-juega-partidas-locales).

### 4.4.3 P03 Antes de subir al tren

**Objetivo.** Que la persona elija cómo la llaman, cómo le hablan, cuánto le exigen las cerraduras
y cómo lee mejor, en una sola pantalla opcional en la que **todo ya está relleno**.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Antes de subir al tren ╮                                                                        │
│ ╰────────────────────────╯                                                                        │
│  Ya está todo elegido. Cámbialo si quieres; también podrás hacerlo después en Ajustes.            │
│                                                                                                  │
│  ¿Cómo te llaman en Herrumbre?            ╭ tu silueta ──────────────────╮                        │
│  ╭──────────────────────────────╮         │  ( A )    ( B )    ( C )      │                        │
│  │ Gato                         │         │                              │                        │
│  ╰──────────────────────────────╯         │  Pañuelo                     │                        │
│  Hasta 20 letras. Se guarda solo          │  (•) Latón     ( ) Granate    │                        │
│  en este equipo.                          │  ( ) Azul telégrafo           │                        │
│                                           │  ( ) Cardenillo               │                        │
│  ¿Cómo te hablamos?                       ╰──────────────────────────────╯                        │
│  (•) Sin género: «Te esperan en el Puerto»                                                        │
│  ( ) En femenino: «Bienvenida, Gato»                                                              │
│  ( ) En masculino: «Bienvenido, Gato»                                                             │
│                                                                                                  │
│  ¿Has programado alguna vez?   ( ) Nunca   ( ) Un poco   ( ) Sí                                   │
│  Solo sirve para recomendarte una dificultad; no cambia nada por su cuenta.                       │
│                                                                                                   │
│  ¿Cómo de exigentes quieres las cerraduras?   Puedes cambiarlo cuando quieras sin perder nada.    │
│  ( ) Aprendiz: pistas más baratas y alarmas que avisan sin costar nada.                           │
│  (•) Oficial: el equilibrio con el que está pensado el juego.                                     │
│  ( ) Maestro: pistas más caras, sin lámina durante el reto y más botín.                           │
│                                                                                                  │
│  ¿Cómo lees mejor?                                                                                │
│  Tamaño del texto   ( Aa 100 % )  ( Aa 125 % )  ( Aa 150 % )     Hay más tamaños en Ajustes.      │
│  Modo de color      (•) Como el sistema  ( ) Según la hora  ( ) Noche  ( ) Día                    │
│  Animaciones        (•) Como el sistema  ( ) Completas  ( ) Reducidas  ( ) Mínimas                │
│                     Completas, como tu sistema                                                    │
│  ▸ Consejos si usas lector de pantalla                                                            │
│                                                                                                  │
│  [ Subir al tren ]                         ¿Ya tienes una partida guardada? Importar progreso     │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Una sola columna en el mismo orden: alias, trato, dificultad, «Elegir silueta y pañuelo»
(plegado), los tres ajustes de lectura y «Subir al tren» al final de la página (no fijo, para no
tapar el campo cuando sale el teclado).

**Interacciones.** Cada ajuste de lectura se aplica **al momento en esta misma pantalla**. El alias
admite tildes y `ñ`; se recorta a 20 caracteres con aviso en vivo («Quedan 3 letras»); el campo
lleva `autocomplete="nickname"`. El trato cambia la concordancia de todos los textos que se refieren
a la persona (títulos e insignias incluidos, 1.14.3), nunca el alias. «¿Has programado alguna vez?»
(Nunca, Un poco, Sí; sin respuesta por defecto) solo recomienda: con «Nunca», una línea propone
Aprendiz («Si es tu primera vez, Aprendiz te deja equivocarte sin coste»); con «Sí», propone la
prueba de acceso de cada distrito. No cambia la dificultad por su cuenta. Los pañuelos llevan siempre su nombre escrito: el color nunca va solo. Hay **4
pañuelos lisos gratis** [canon K12]; los demás se ganan con rangos o en el mercado.

**Estados.** Alias vacío al pulsar «Subir al tren»: se usa «Gato» sin error, y el Jefe lo dice en la
escena («Te llamaré Gato hasta que me digas otra cosa»). «Animaciones» empieza en «Como el sistema»,
que es el valor por defecto (3.12.5), y la línea de debajo dice qué significa ahora: «Completas,
como tu sistema» o, si el sistema pide menos movimiento, «Reducidas, como tu sistema».

**Lo que P03 no pregunta** [usuario U04]. Aquí no se pregunta por los datos de uso: antes de jugar,
la persona todavía no sabe qué es una rueda y el consentimiento no sería informado. La pregunta llega
en el plano, después del prólogo (4.3.1 y 4.11.8). La respuesta a «¿Has programado alguna vez?» no
sale nunca del equipo, tampoco con los datos de uso encendidos: solo sirve para recomendar una
dificultad, como promete la pantalla.

[Detalle: P03 en UX](plan/secciones/ux-pantallas-y-componentes.md#p03-antes-de-subir-al-tren-solo-la-primera-vez).

### 4.4.4 P04 Escena de diálogo

**Objetivo.** Contar la historia sin quitar el control: frases cortas, avance manual y siempre
saltable.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│  [fondo: render del andén de la Estación del Norte, de noche; capas quietas]                      │
│                                                                                                  │
│  ╭──────────╮ ╭─ bocadillo (papel, radio 4) ──────────────────────────────────────────────────╮   │
│  │ retrato  │ │ El Jefe                                                                       │   │
│  │ del Jefe │ │ «Llegas tarde. El tren de la noche nunca llega tarde, así que la culpa es    │   │
│  │ (serio)  │ │ tuya.»                                                                        │   │
│  ╰──────────╯ │                                              [ Siguiente ]  [ Saltar la escena ] │   │
│               ╰───────────────────────────────────────────────────────────────────────────────╯   │
│                                                      Ver lo que se ha dicho        2 de 4         │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** El fondo ocupa la mitad de arriba y el bocadillo la de abajo; el retrato baja a 64 px
junto al nombre.

**Interacciones.** «Siguiente» avanza; un clic en el bocadillo también (nunca en el fondo, para no
avanzar sin querer). «Saltar la escena» lleva al final y deja la escena entera en «Ver lo que se ha
dicho» (lista con nombre y frase). Las elecciones de carácter (prudente, chulesco, curioso) son un
grupo de botones de opción dentro del bocadillo. `Intro` o `Espacio`: siguiente. `Escape`: saltar.

**Estados.** «Saltar la escena» está siempre disponible, también la primera vez. La escena del giro,
vista por primera vez, pide confirmación (P27-8). El texto aparece **entero** por defecto; «letra a
letra» es un ajuste. Cada frase nueva se anuncia en una región de anuncios con el nombre del
personaje: «El Jefe: Llegas tarde...». El Escribano es el único que habla de usted.

[Detalle: P04 en UX](plan/secciones/ux-pantallas-y-componentes.md#p04-escena-de-diálogo-prólogo-giro-escenas-de-distrito).

### 4.4.5 P23 Pausa

**Objetivo.** Detenerse, ajustar lo urgente y salir sin perder nada. Se abre con «Pausa» en el HUD o
con `Escape` en la cerradura cuando no hay nada abierto.

```
╭─ Pausa ──────────────────────────────────────────────────╮
│ El Puerto. Caja fuerte 2 de 4. Rueda 3 de 5              │
│ Tu progreso se guarda automáticamente al terminar cada   │
│ rueda.                                                   │
│ Guardado hace 3 segundos.                                │
│                                                          │
│ [ Seguir en la caja ]                                    │
│                                                          │
│ Ajustes rápidos                                          │
│ Modo de color      [ Como el sistema: ahora noche ▾ ]    │
│ Tamaño del texto   ├────●──────┤ 110 %                   │
│ Animaciones        ( Como el sistema )( Completas )      │
│                    (•Reducidas )( Mínimas )              │
│ Volumen general    ├──────●────┤ 80 %                    │
│ Subtítulos de sonido  [x] Sí                             │
│ Todos los ajustes                                        │
│                                                          │
│ Atajos de teclado                                        │
│ Avisos recientes (2)                                     │
│ Insignias                                                │
│ Volver al plano                                          │
│ Volver a la portada                                      │
╰──────────────────────────────────────────────────────────╯
```

Diálogo modal (`<dialog>`); el foco va a «Seguir en la caja» y `Escape` equivale a ese botón. La
música baja 8 dB mientras está abierta. «Volver al plano» **no pide confirmación** (no se pierde
nada); si hay una combinación elegida sin probar, la propia pausa avisa en línea: «Tu combinación
sin probar no se guarda». Es la única excepción a la regla de 1.14.11: fuera de la pausa, salir con
una combinación sin probar abre el diálogo P27-2. No existe «Guardar y volver al plano» [canon K55]. En móvil ocupa el ancho completo
menos 16 px y, si no cabe, pasa a hoja inferior con el título y los botones siempre visibles.

[Detalle: P23 en UX](plan/secciones/ux-pantallas-y-componentes.md#p23-pausa).

---

## 4.5 El plano y los distritos

### 4.5.1 P05 Plano de Herrumbre

**Objetivo.** Ver dónde estás en el temario, qué se abre después y qué llaves piden repaso.

**Contenido.** 1) La Línea 1 con sus 16 paradas (0 a 15: el prólogo y los 15 distritos) y el Banco
Central, 17 discos en orden: es una secuencia real, así que la numeración se queda. 2) La parada actual. 3) La ficha
del distrito elegido (P06). 4) Llaves que piden repaso, por parada. 5) La tira de pestillos.

**Escritorio, vista Plano.** Es la composición de la maqueta: el esquema de línea que va encima de
las puertas de un tranvía, en tres filas en zigzag.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Plano de Herrumbre ╮  (•Plano )( Ciudad )    Monedas 340   El mercado del Tuerto   Cuaderno    │
│ ╰────────────────────╯                                               [ Volver a la portada ]     │
│ ╭ Cámara del Banco Central ─────────────────────────────────── ▮▮▮▮▯▯▯▯▯▯▯▯▯▯▯ ╮                 │
│ │ 4 de 15 pestillos retirados. Cada distrito que terminas retira uno.  1 2 3 4 5 ... 15         │
│ ╰──────────────────────────────────────────────────────────────────────────────╯                 │
│ ╭ Paradas de la Línea 1 ───────────────────────────╮ ╭ [render de la caja]  Parada 5 ──────────╮ │
│ │ ⓪━━①━━②━━③━━④━━⑤  Estás aquí                     │ │ El Puerto                               │ │
│ │                  ╲                                │ │ Libro, capítulo 4.1                     │ │
│ │ ⑪──⑩──⑨──⑧──⑦──⑥  Se abre al terminar El Puerto  │ │ Ownership: quién tiene la llave de      │ │
│ │ ╱                                                 │ │ cada valor.                             │ │
│ │ ⑫──⑬──⑭──⑮──★                                    │ │ Caja 2 de 4  (anillo con 4 muescas)     │ │
│ │                                                   │ │ Llaves: 3 talladas, 1 oxidada           │ │
│ │ ② 1 llave pide repaso                             │ │ [ Seguir en El Puerto ]                 │ │
│ │ completada  en curso  disponible  cerrada         │ │ Leer el plan del Jefe                   │ │
│ ╰───────────────────────────────────────────────────╯ ╰─────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  La vía recorrida es de latón y de 8 px; la que falta, de 4 px en el color del borde.
```

**Los seis estados de una parada** (forma, no solo color):

| Estado | Disco | Anillo (una muesca por caja obligatoria; discontinua para la blindada) | Texto bajo el nombre |
|---|---|---|---|
| Completada | Esmalte con filo de latón y número | Todas las muescas de latón | «4 de 4 cajas»; si el pestillo está dorado, «pestillo dorado» |
| En curso | Relleno de latón, número oscuro, cartel «Estás aquí» | Muescas abiertas de latón, el resto vacías | «Caja 2 de 4», en negrita |
| Disponible | Esmalte con contorno sólido de tinta | Muescas vacías | «Sin empezar» |
| Convalidada [usuario FP13] | Sin rellenar, como «Disponible», y un **sello propio** junto al disco: sello redondo con ✓, que se distingue por la forma y no solo por el color | Sus cajas reales: muescas de latón solo en las cajas abiertas (0 de 4 al convalidar) | «Convalidada. El pestillo pide su caja del distrito.» Nombre accesible: «Parada 5, El Puerto: convalidada con la prueba de acceso, 0 de 4 cajas.» Al abrir la caja del distrito pasa a «Completada» |
| Cerrada | Contorno discontinuo, sin relleno | Muescas discontinuas | Solo la siguiente dice qué la abre («Se abre al terminar El Puerto»); las demás lo dicen solo al lector de pantalla, para no llenar el plano de texto repetido |
| Sin servicio todavía [usuario U05] | Contorno discontinuo, como «Cerrada», y una **tablilla colgada con una raya**: la forma, no el color, lo distingue | Como «Cerrada» | Para las paradas cuyo distrito no está publicado en esta compilación (`publicado = false`, 7.8.1). Como en «Cerrada», solo la primera lleva texto visible: «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.»; las demás lo dicen al lector de pantalla: «Parada 3, Calle de los Oficios: sin servicio todavía.» [canon K109] |

El Banco Central lleva una estrella en lugar de número y el texto «Se abre con los 15 pestillos».
Mientras una versión no publique todos los distritos, sus paradas están «Sin servicio todavía» en
lugar de «Se abre al terminar…», que prometería algo falso al terminar la última parada publicada:
en la `v0.1` (H1), las paradas 3 a 15 [usuario U05]. El Banco Central conserva «Se abre con los 15
pestillos». En cuanto una versión publica un distrito, su parada pasa a los estados de siempre.
Tras el Casino Oriente se abren a la vez El Ayuntamiento y el Gran Hotel; tras Correos, los Gremios
y La Maqueta: las dos dicen «Disponible» y una nota explica «Puedes elegir el orden».

**Móvil, vista Plano.** La línea se vuelve vertical, con la vía a la izquierda.

```
┌──────────────────────────────────────┐
│ [ Volver a la portada ]  Plano       │
│ (•Plano )( Ciudad )   Monedas 340    │
│ ▮▮▮▮▯▯▯▯▯▯▯▯▯▯▯  4 de 15 pestillos   │
│ ◉ 0 Estación del Norte     prólogo   │
│ ║                                    │
│ ◉ 1 Barrio de los Casilleros  4 de 4 │
│ ║                                    │
│ ◉ 2 Mercado de Pesos y Medidas 4 de 4│
│ ║   1 llave pide repaso              │
│ ◉ 3 Calle de los Oficios      4 de 4 │
│ ║                                    │
│ ◉ 4 Cocheras del Tranvía      4 de 4 │
│ ║                                    │
│ ◎ 5 El Puerto            caja 2 de 4 │
│ ║   Estás aquí                       │
│ ○ 6 El Archivo Municipal             │
│     Se abre al terminar El Puerto    │
│ ┆   paradas 7 a 15 más abajo         │
│ ╭──────────────────────────────────╮ │
│ │ [ Seguir en El Puerto ]          │ │  barra inferior fija,
│ ╰──────────────────────────────────╯ │  con scroll-padding-bottom
└──────────────────────────────────────┘
```

Tocar una parada abre su ficha (P06) como hoja inferior.

![Plano de noche: la Línea 1 en zigzag, la tira de pestillos y la ficha de El Puerto con el render de la caja](plan/maquetas/capturas/plano-noche.png)

![Plano de día, con la misma composición sobre la pared celadón](plan/maquetas/capturas/plano-dia.png)

| Los cuatro estados a la vez | Móvil, de día | Daltonismo y contraste alto |
|---|---|---|
| ![Partida avanzada en el Gran Hotel, con una parada disponible y otra en curso](plan/maquetas/capturas/plano-hotel-noche.png) | ![Plano en un móvil de 390 px: la línea en vertical](plan/maquetas/capturas/movil-plano-dia.png) | ![Plano con colores para daltonismo y contraste alto: los estados se distinguen por la forma](plan/maquetas/capturas/plano-daltonismo-dia.png) |

En la captura, la ficha aún dice «Leer el briefing otra vez»; en el juego será «Leer el plan del
Jefe» [canon K14].

**Vista Ciudad.** El render axonométrico de Herrumbre (3D pre-renderizado, de noche y de día)
ocupa la zona de la línea. Cada distrito tiene un punto activo sobre su edificio con su número de
parada; las ventanas se encienden según las cajas abiertas y según el llavero (un distrito con todas
sus llaves sin óxido tiene todas las ventanas encendidas); una mancha de herrumbre quieta en el
tejado señala llaves que piden repaso; las **obras de Herrumbre** compradas en el mercado se ven en
su sitio. Bajo la imagen: «Cada parada tiene su edificio. Para recorrerlas en orden, usa la vista
Plano». Se mueve arrastrando, con la rueda del ratón **o** con botones visibles («Mover el plano»,
un mando de latón con cuatro direcciones, y «Acercar» y «Alejar»): nada exige arrastrar ni
pellizcar. El orden de tabulación sigue el número de parada, no la posición en la imagen. En móvil
se ofrece, pero no es la vista predeterminada.

**Interacciones.**

- La línea es una lista ordenada (`<ol>`); cada parada es un botón con nombre completo: «Parada 5,
  El Puerto: caja 2 de 4, estás aquí, 1 llave pide repaso».
- La parada 0 dice «prólogo» en lugar de «N de 4», con el anillo de 4 muescas como las demás,
  porque la taquilla de la estación cuenta como caja 1 (K103). Su nombre accesible: «Parada 0,
  Estación del Norte, prólogo: 4 de 4 cajas» [usuario FP13].
- Al entrar, el foco va a la parada actual y la lista se desplaza hasta ella.
- Flechas para recorrer las paradas en el orden de la línea, `Intro` abre la ficha, `Inicio` va a la
  parada 0 y `Fin` al Banco, `V` alterna Plano y Ciudad.
- Ir de una parada a otra suena a campana de tranvía; no hay ningún tranvía cruzando la pantalla.

**Estados.** Solo el prólogo hecho: la parada 1 con anillo de latón y «Empieza aquí». Primera
visita tras el prólogo, si la compilación trae los datos de uso [usuario U04]: justo después del
título del plano, el panel «¿Quieres compartir datos de uso?» (4.11.8), después del consejo de
Ferro, sin mover el foco (que sigue yendo a la parada actual) y sin bloquear «Empezar el Barrio de
los Casilleros». Vista Ciudad
que no carga: se queda la vista Plano con el aviso «La vista Ciudad no se ha podido cargar. Puedes
seguir con el plano.». Juego terminado: las 15 paradas con su pestillo y el Banco con la puerta
abierta. Movimiento reducido: cambiar de vista es un fundido de 120 ms (Reducidas) o inmediato
(Mínimas).

[Detalle: P05 en UX](plan/secciones/ux-pantallas-y-componentes.md#p05-plano-de-la-línea-1-vista-plano-y-vista-ciudad)
y [maqueta del plano](plan/secciones/maquetas.md#4-plano-de-la-línea-1-planohtml).

### 4.5.2 P06 Ficha de distrito

**Objetivo.** Saber qué se aprende en un distrito, cómo vas y desde dónde seguir.

**Escritorio.** Panel lateral derecho del plano (no modal), con su propia ruta `/distrito/[id]`. Si
se llega por un enlace directo, el plano se pinta detrás con esa parada elegida.

```
╭─ El Puerto ─────────────────────────────────────────────╮
│ [render de la caja fuerte, de noche o de día]           │
│ Parada 5. Libro, capítulo 4.1: ¿Qué es el ownership?    │
│ Aprenderás quién es el dueño de cada valor y qué pasa   │
│ cuando se entrega la llave (mover, copiar, clonar).     │
│                                                         │
│ Tu avance: caja 2 de 4                                  │
│ ✓ Hucha                 4 de 4 ruedas                   │
│ ▸ Caja fuerte 2         2 de 5 ruedas                   │
│   Caja fuerte 3         se abre al terminar la 2        │
│   Caja del distrito     se abre al terminar la 3        │
│   Caja blindada         opcional, sin abrir (6 ruedas)  │
│                                                         │
│ Llaves del distrito                                     │
│ (llave) Dueño único          tallada, 2 de 3 dientes    │
│ (llave) Mover                tallada, 1 de 3 dientes    │
│ (llave) Copy y clone         oxidada: toca repasar      │
│ (llave) Liberar (drop)       en bruto                   │
│ Ver las 9 llaves                     [ Repasar aquí ]   │
│                                                         │
│ [ Seguir en El Puerto ]                                 │
│ [ Leer el plan del Jefe ]                               │
│ ▸ Más opciones                                          │
│   Practicar sin alarma                                  │
│   Examen de acceso                                      │
│   Abrir la etapa 07 en el taller                        │
│   Leer en el Libro: 4.1 ¿Qué es el ownership?           │
╰─────────────────────────────────────────────────────────╯
```

**Móvil.** Hoja inferior casi a pantalla completa, con el mismo orden y «Seguir en El Puerto» fijo
abajo.

```
┌──────────────────────────────────────┐
│ ─── (asa)                 [ Cerrar ] │
│ El Puerto                            │
│ Parada 5. Libro, capítulo 4.1        │
│ Quién es el dueño de cada valor y    │
│ qué pasa al entregar la llave.       │
│ Tu avance: caja 2 de 4               │
│ ✓ Hucha              4 de 4 ruedas   │
│ ▸ Caja fuerte 2      2 de 5 ruedas   │
│   Caja fuerte 3      se abre después │
│   Caja del distrito  se abre después │
│   Caja blindada      opcional        │
│ Llaves: 3 talladas, 1 oxidada        │
│ Ver las 9 llaves    [ Repasar aquí ] │
│ ▸ Más opciones                       │
│ ╭──────────────────────────────────╮ │
│ │ [ Seguir en El Puerto ]          │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**Estados del botón principal.**

| Estado del distrito | Botón principal | Qué más se ve |
|---|---|---|
| Nuevo | «Empezar El Puerto» (lleva al plan del Jefe) | «¿Ya sabes de esto? Haz la prueba de acceso»: «8 ruedas sin pistas ni alarmas. Con 7 aciertos, la parada queda convalidada y se abre la siguiente. El pestillo sigue pidiendo su caja del distrito.» |
| Empezado | «Seguir en El Puerto» | Si hay llaves que piden repaso, «Repasar aquí». Si se saltó el plan: «El plan está aquí cuando lo quieras leer». |
| Antes de la caja del distrito, con llaves flojas | «Empezar la caja del distrito» | Oferta de la **revisión del Jefe**: «El Jefe quiere repasar 2 llaves flojas antes del golpe: 4 ruedas sin alarmas.» [Hacer la revisión del Jefe]. Nunca bloquea. |
| Convalidado con la prueba de acceso [usuario FP13] | «Empezar la caja del distrito» | «Convalidada. El pestillo pide su caja del distrito.» El avance enseña las cajas abiertas de verdad (0 de 4 al convalidar) y el sello de la convalidación. Al abrir la caja del distrito, el distrito pasa a «Terminado». |
| Terminado | «Repetir una caja» (despliega la lista; botín al 25 %) | «Pestillo 5 retirado.» Si no está dorado: «Para dorarlo, pule las 9 llaves del distrito. Llevas 7.» Enlace «Ver su insignia». |
| Bloqueado | Ninguno | «Se abre al terminar El Archivo Municipal» y [Ir a El Archivo Municipal]. Se puede leer qué se aprende. |
| Sin servicio todavía [usuario U05] | Ninguno | «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión. Mientras tanto, puedes leer qué se aprende en esta parada.» [Volver al plano]. Se puede leer qué se aprende; no hay botón de empezar [canon K109]. |

**No hay rango por distrito** [canon K38]: su papel lo cumple el **pestillo dorado** (todas las
llaves del distrito pulidas alguna vez).

**Interacciones.**

- «Practicar sin alarma» lleva a la mesa de trabajo con las llaves de este distrito y explica su
  efecto debajo: «Sin alarmas ni botín. Cuenta para tus llaves solo si toca repasarlas.»
- «Examen de acceso» solo aparece si se ha ganado (más del 90 % al primer intento sin pistas en las
  dos primeras cajas) y explica antes de empezar: «5 ruedas difíciles. Si abres 4, pasas directo a
  la caja del distrito. Si no, sigues donde estabas: no pierdes nada.»
- «Abrir la etapa 07 en el taller» solo en escritorio (la compila a WASM, sin necesitar nada más);
  en la web se sustituye por la orden para copiar `cargo run --example etapa07_struct_caja`, con el
  botón «Copiar orden» y la nota «Necesitas Rust instalado; en Windows, también las Build Tools de
  Visual Studio», enlazada a la guía de instalación (2.11.1).
- «Leer en el Libro» abre la traducción del Libro en otra pestaña, y su nombre accesible lo dice.
- `Escape` cierra el panel y devuelve el foco a la parada.

**El Archivo Municipal** (parada 6) tiene dos salas y un solo pestillo [canon K21]: la ficha muestra
dos bloques de avance, «Ventanillas de consulta: caja 2 de 4» y «Sala de recortes: sin empezar», y
una sola caja blindada mixta para todo el distrito.

[Detalle: P06 en UX](plan/secciones/ux-pantallas-y-componentes.md#p06-ficha-de-distrito) y
[desbloqueo y pruebas de acceso](plan/secciones/sistemas-de-juego.md#44-desbloqueo-de-distritos-lineal-con-atajos).

### 4.5.3 P07 El plan del Jefe

**Objetivo.** Una mini-lección de 5 a 8 minutos con la estructura fija del Jefe (situación del
golpe, concepto con su metáfora, ejemplo mínimo de código, la regla en una frase y qué vigilará el
Escribano), una micro-pregunta cada 2 o 3 páginas y 2 preguntas «sin chuleta» al final. Son 114
páginas en todo el juego.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ───────╮                                              Monedas 340   Cuaderno   Pausa  │
│ │ El plan del Jefe │                                                                             │
│ ╰──────────────────╯                                                                             │
│  [fondo: render del muelle, de noche, desenfocado al 30 %]                                        │
│  ╭──────────╮   ╭─ bocadillo ───────────────────────────────────────────────────────────────╮    │
│  │ retrato  │   │ El Jefe                                                                   │    │
│  │ del Jefe │   │ «En el puerto, cada taquilla tiene una sola llave. Una. Ni copias ni      │    │
│  ╰──────────╯   │ duplicados de feria.»                                                     │    │
│                 ╰───────────────────────────────────────────────────────────────────────────╯    │
│                 ╭─ ventanilla de código ───────────────╮ ╭─ lámina ──────────────────────────╮    │
│                 │ 1  let botin = String::from("oro");  │ │ mostrador          consigna        │    │
│                 │ 2  let maleta = botin;               │ │ botin  ░░ Movido   [08] o r o      │    │
│                 ╰──────────────────────────────────────╯ │ maleta ═llave═▶                    │    │
│                                                          ╰────────────────────────────────────╯    │
│                 Manivela  [ Paso atrás ] [ Paso adelante ]   Paso 2 de 2                          │
│                 La regla: una llave, un dueño.                                                    │
│                 Mover (en Rust, move) es entregar la llave: let maleta = botin;                   │
│                                                                                                  │
│  [ Anterior ]                          Página 3 de 7                     [ Siguiente ]            │
│                                                                         Saltar el plan            │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.**

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮ El plan  Cuaderno Pausa│
│ (retrato 64) El Jefe                 │
│ «En el puerto, cada taquilla tiene   │
│ una sola llave. Una. Ni copias ni    │
│ duplicados de feria.»                │
│ (•Código )( Lámina )   pestañas      │
│ ╭──────────────────────────────────╮ │
│ │1 let botin =                     │ │
│ │ ↪   String::from("oro");         │ │  ajuste de línea con
│ │2 let maleta = botin;             │ │  sangría colgante y
│ ╰──────────────────────────────────╯ │  marca ↪ en el margen
│ La regla: una llave, un dueño.       │
│                                      │
│ [ Anterior ]  3 de 7  [ Siguiente ]  │
│ Saltar el plan                       │
└──────────────────────────────────────┘
```

**Páginas con micro-pregunta.** El bloque central pasa a ser una pregunta con dial y el botón
«Probar combinación». No da botín ni enciende pilotos: si la respuesta no encaja, Reme lo explica en
un bocadillo y la página siguiente no se bloquea. Las 2 preguntas finales «sin chuleta» ocultan el
código de las páginas anteriores (así se practica el recuerdo).

**Última página.** «La regla: una llave, un dueño.» «Lo que vigilará el Escribano esta noche: que
nadie use una llave que ya entregó.» «Leer más en el Libro: 4.1 ¿Qué es el ownership?» «Para verlo
en un programa completo»: en escritorio, [Abrir la etapa en el taller]; en la web, la orden
`cargo run --example etapa07_struct_caja` con «Copiar orden» y la nota de instalación de 2.11.1.
Botón principal: [Empezar la primera caja].

**Interacciones.** Avance solo manual. Los términos del glosario son botones de texto con subrayado
de puntos que abren su etiqueta de equipaje. «Saltar el plan» lleva a la primera caja. Con el plan
ya leído, empieza en la página 1 con «Ir a la última página» visible. `←` y `→` cambian de página
cuando el foco no está en la manivela; `1` a `4` responden las micro-preguntas. El paralaje del
fondo (solo con animaciones completas y al mover el puntero) desaparece con movimiento reducido. Si
la lámina tarda en cargar, el texto de la página se muestra igual.

[Detalle: P07 en UX](plan/secciones/ux-pantallas-y-componentes.md#p07-el-plan-del-jefe).

---

## 4.6 La cerradura (pantalla de reto)

La cerradura es la pantalla en la que más tiempo se pasa. Siempre plantea una pregunta sobre código
Rust real, y la respuesta es una **combinación** que el mecanismo deja ver.

### 4.6.1 Anatomía: tres zonas y el HUD

- **A. Ventanilla de código** (izquierda): el código del reto, con números de línea, resaltado y,
  según el tipo, huecos, líneas que se pueden señalar o un editor.
- **B. Mecanismo** (derecha): **la puerta de la caja**. Arriba, el ventanuco del Escribano; en el
  centro, el dial; abajo, el cristal por el que se ven las ruedas. Después de responder (o con la
  pista de rayos X), esta zona muestra el **resultado**, la **ficha del Escribano** o la **lámina**.
  Nada de lo que aparece aquí tapa el código.
- **C. Tu respuesta** (debajo del código): pregunta, opciones, seguridad y botones. Si el código es
  largo (más de 8 líneas), la zona C sube a la columna B, bajo el dial.

**Escritorio (1280 × 720 o más).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ──────────────────────╮   Bolsa 30   Monedas 340   Alarmas ● ○ ○   Cuaderno   Pausa   │
│ │ Caja fuerte 2 de 4. Rueda 3 de 5│                                                                │
│ ╰─────────────────────────────────╯                                                               │
│ ╭─ A. ventanilla de código (60 caracteres) ─────────╮ ╭─ B. la puerta de la caja ───────────────╮ │
│ │  1  fn main() {                                   │ │  ╭ ventanuco ╮  El Escribano espera     │ │
│ │  2      let botin = String::from("oro");          │ │  ╰───────────╯  su combinación.         │ │
│ │  3      let maleta = botin;                       │ │                                          │ │
│ │  4  }                                             │ │            ╭─────────────╮               │ │
│ │                                                   │ │           ╱  1  2   3  4  ╲              │ │
│ ╰───────────────────────────────────────────────────╯ │          (        ●        )             │ │
│                                                       │           ╲       │       ╱  dial        │ │
│  C. ¿Quién tiene la llave de la taquilla después      │            ╰─────────────╯               │ │
│     de la línea 3?                                    │  cristal  ◉ ◉ ◍ ○ ○                      │ │
│  ( 1 ) botin                                          │  Ruedas alineadas: 2 de 5                │ │
│  (•2 ) maleta                                         ╰──────────────────────────────────────────╯ │
│  ( 3 ) Las dos: la llave se ha copiado                                                           │
│  ( 4 ) Ninguna: la taquilla se vacía en la línea 3                                               │
│                                                                                                  │
│  Tu seguridad (opcional)   ( Lo sé )  (•Creo que sí )  ( Lo dudo )                               │
│  [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]                       │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ◉ rueda alineada   ◍ rueda actual (anillo de latón)   ○ por alinear   ⊘ vuelve luego (fallada)
```

**Móvil (390 px).**

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮          Cuaderno   ☰  │
│ Bolsa 30  Monedas 340  Alarmas 1 de 3│
│ Caja fuerte 2 de 4. Rueda 3 de 5     │
│ ◉ ◉ ◍ ○ ○   2 de 5 alineadas         │
│ (•Código )( Lámina )                 │
│ ╭──────────────────────────────────╮ │
│ │1 fn main() {                     │ │
│ │2     let botin =                 │ │
│ │ ↪        String::from("oro");    │ │
│ │3     let maleta = botin;         │ │
│ │4 }                               │ │
│ ╰──────────────────────────────────╯ │
│ ¿Quién tiene la llave de la taquilla │
│ después de la línea 3?               │
│ ( 1 ) botin                          │
│ (•2 ) maleta                         │
│ ( 3 ) Las dos: la llave se ha copiado│
│ ( 4 ) Ninguna: se vacía en la línea 3│
│ Tu seguridad (opcional)              │
│ ( Lo sé )(•Creo que sí )( Lo dudo )  │
│ [ No lo sé todavía ]                 │
│ ╭──────────────────────────────────╮ │
│ │ ╭dial╮ [ Probar combinación ]    │ │  barra inferior fija
│ │ ╰────╯ [ Pedir pista ]           │ │  (72 px de alto)
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

En móvil, «Pausa» es un botón de icono (☰) con nombre accesible, y «Pedir pista» abrevia «Pedir pista
al Tuerto»: el nombre accesible empieza por el texto visible (WCAG 2.5.3). La bolsa, las monedas y
las alarmas van en una segunda fila bajo la placa, con su palabra y en cifras tabulares (el texto
definitivo es «Alarmas: 1 de 3»; el esquema lo abrevia por falta de sitio, y los tres pilotos se
dibujan a su lado si caben). Sus nombres accesibles son siempre completos: «Bolsa: 30 monedas», «Monedero: 340
monedas», «Alarmas: 1 de 3».

**Presentación de la cerradura** [nuevo]. Quien nunca ha programado no recibe todo a la vez: cada
parte de la cerradura aparece cuando hace falta y se explica en ese momento.

| Momento | Qué se ve | Qué se explica y quién lo explica |
|---|---|---|
| La taquilla de la estación (prólogo) | El dial, las ruedas y, desde el primer momento, la placa con el contador de siempre: «Caja 1 de 4: La taquilla de la estación» (K103) [usuario FP13]. El lector de pantalla dice: «Caja 1 de 4: la taquilla de la estación. Juego clásico, todavía sin Rust.» | El Jefe: cómo se gira el dial y qué es una rueda alineada |
| Primera hucha del prólogo | La placa sigue contando: «Hucha 2 de 4», después «Hucha 3 de 4» y, al final, «Caja del distrito 4 de 4: La prueba de la banda». Además, el código, la pregunta, las opciones, «Probar combinación» y «No lo sé todavía»; la bolsa en el HUD | El Jefe presenta «No lo sé todavía». Los pilotos aparecen apagados y se explican en el primer fallo, con una línea de la inspectora en el andén |
| Pistas en el prólogo | «Pedir pista al Jefe», con las mismas tres pistas y el mismo coste | El Jefe: «Te ayudo, pero me quedo una parte» |
| Parada 1 | El carrito del Tuerto llega con su escena y el botón pasa a «Pedir pista al Tuerto»; aparece el selector de seguridad (canon) | El Tuerto y Reme, en la escena de llegada al barrio |
| Silenciador | La primera vez que se tienen 30 monedas, fuera de Aprendiz, y solo en ruedas que pueden encender piloto | El Tuerto lo ofrece en el carrito, una vez, y avisa de que se gasta al probar |
| Caja del distrito, láminas con manivela y monedero | Cuando aparecen por primera vez | Una línea de quien corresponda, nunca un tutorial aparte |

![La cerradura de noche, antes de responder: código, lámina previa, opciones agrupadas, dial de dos sectores y ruedas](plan/maquetas/capturas/reto-pregunta-noche.png)

![La misma rueda de día](plan/maquetas/capturas/reto-pregunta-dia.png)

![La cerradura en un móvil de 390 px, de día](plan/maquetas/capturas/movil-reto-pregunta-dia.png)

La maqueta muestra un reto «¿compila?» (T03) con cuatro ruedas. Su cabecera aún lleva «Ajustes» y
«Guardar y volver al plano»; en el juego, el HUD lleva **Bolsa, Monedas, Alarmas, Cuaderno y
Pausa**, y la salida está en la pausa como «Volver al plano» [canon K55]. Tampoco tiene todavía el
botón «No lo sé todavía» ni el selector de seguridad.

### 4.6.2 Elementos comunes

| Elemento | Comportamiento |
|---|---|
| Placa | `h1` real: «El Puerto», con la línea «Caja fuerte 2 de 4. Rueda 3 de 5». Es el título de la pantalla. |
| Bolsa | Botín de la caja aún sin cobrar: «Bolsa 30». Pasa al monedero al girar la manivela. |
| Monedas | «Monedas 340», con cifras tabulares. Al ganar, cuenta hacia arriba en 600 ms (directo con movimiento reducido). No se anuncia cada cambio: el resultado ya lo dice. |
| Alarmas | Tres pilotos con forma propia y el texto «Alarmas: 1 de 3». Donde no hay alarmas, se sustituyen por una etiqueta («Práctica: sin alarmas ni botín», «Repaso: sin alarmas»). |
| Cuaderno | Abre el cuaderno en un panel lateral sobre la zona B (nunca sobre el código). En el repaso está deshabilitado con su motivo al lado: «Cerrado durante el repaso: intenta recordarlo». |
| Pausa | Abre P23. |
| Opciones | Grupo de botones de opción (`role="radiogroup"`) con el número de tecla a la izquierda. La elegida: superficie `esmalte-alto`, borde de latón de 2 px y punto relleno. Normalmente 4 opciones; con 3, la pregunta del porqué es obligatoria. Siempre barajadas. |
| Dial | Eco del grupo de opciones: gira a la elegida. Se puede pulsar en sus marcas. Para el lector de pantalla está oculto: el grupo de opciones ya es el control. |
| Ruedas | Progreso de la caja (4.12.3), con el texto «Ruedas alineadas: 2 de 5» y, si alguna vuelve, «La rueda 3 vuelve después de la rueda 5». |
| Seguridad | «Lo sé», «Creo que sí», «Lo dudo» [canon K17]. Opcional, visible desde la parada 1; si no se marca, cuenta como «Creo que sí». No toca el botín. Se oculta en Ajustes, Juego, «Preguntar mi seguridad», y con lectura fácil. |
| Probar combinación | Siempre habilitado. Sin opción elegida: mensaje junto al grupo, «Elige una opción antes de probar. Si no sabes por dónde empezar, pide una pista o pulsa “No lo sé todavía”.», y el foco va al grupo. |
| No lo sé todavía | Siempre visible (tecla `N`). Abre la explicación completa sin encender piloto; la rueda vuelve después con otra variante, al 60 % de su botín. |
| Pedir pista al Tuerto | Abre el carrito (P21) sin tapar el código. |
| Señales de pista usada | Junto a la placa, el icono de cada pista usada en esta rueda con su texto: «Usaste el estetoscopio». |
| Silenciador puesto | Icono junto a la placa y una línea bajo el botón principal: «Silenciador puesto: si esta combinación falla, no se enciende piloto. Se gasta al probar.» [usuario FP13] |

### 4.6.3 Estados de la pantalla

| Estado | Qué se ve |
|---|---|
| Rueda nueva | Como el wireframe. El foco va al `h1` al entrar en la caja y al enunciado al pasar de rueda; se anuncia «Rueda 4 de 5. ¿Qué imprime este programa?». |
| Combinación elegida sin probar | El dial apunta a ella. Salir de la pantalla pregunta antes (P27-2). |
| Comprobando | El núcleo responde en milisegundos: en la web no hay estado intermedio visible. En el taller hay compilación real (4.6.4, T13). |
| Pregunta del porqué | Tras un acierto, antes de que la rueda encaje, el Escribano pide la razón en la zona B: «Conforme. Dígame por qué.», con tres razones (la buena y dos ideas erróneas). Si falla la razón, la rueda **encaja con dudas**: se alinea, da la mitad de botín, sin piloto, y se explica la razón buena en una frase. |
| «Primero, tu corazonada» | Si el núcleo detecta tanteo (4 fallos en 6 respuestas muy rápidas), Reme lo dice una vez por sesión («Para un momento. Probar al tuntún sale más caro que decir “No lo sé todavía”, y no te deja nada. ¿Te enseño la lámina?») y, durante 3 ruedas, las opciones aparecen tras pulsar «Ya tengo una idea». Nunca hay esperas forzadas ni cuentas atrás. |
| Resultado | P09 en la zona B; la zona C queda en solo lectura con la opción elegida marcada (✓ o ✕ con texto). |
| Rueda ya alineada (al volver atrás) | Solo lectura, con «Ya alineaste esta rueda» y el resultado plegado. |
| Error del núcleo | P28-5 en la zona B: «No se ha podido comprobar tu combinación», con la causa y «Volver a intentarlo». La combinación no se pierde. |
| Reto que no existe en esta plataforma | T13 desde la parada 5 y T14 en la web (T13 «con red» sí existe en la web, en las paradas 0 a 4): se juega su variante de montaje, con la línea «En la web este reto se hace montando piezas. Para escribirlo de verdad, usa la versión de escritorio.» |
| Sugerencia de pausa | A los 60 minutos de juego (ajustable), una sola vez y sin bloquear, en un aviso breve: «Buen momento para descansar: todo queda guardado.» |

**Movimiento reducido.** El dial salta sin girar (Reducidas y Mínimas). La rueda alineada aparece
con un fundido de 120 ms (Reducidas) o cambia directamente (Mínimas). El piloto de alarma queda fijo
en rojo con su texto en lugar de latir.

[Detalle: P08 en UX](plan/secciones/ux-pantallas-y-componentes.md#p08-la-cerradura-pantalla-de-reto-anatomía-común),
[la caja en pantalla](plan/secciones/sistemas-de-juego.md#32-la-caja-en-pantalla-hud) y
[maqueta del reto](plan/secciones/maquetas.md#5-reto-compila-y-ficha-del-escribano-reto-compilahtml).

### 4.6.4 Variantes por tipo de reto

Hay **14 tipos de reto**: del T01 al T12 en la web y en escritorio, y T13 y T14 en escritorio
(necesitan compilar); T13 tiene además la forma web «escribir con red» en las paradas 0 a 4. Todos comparten la anatomía de 4.6.1; cambia la zona C (cómo se responde) y, a
veces, la zona A.

| Tipo | Nombre | Qué cambia en la pantalla | Cómo se responde sin ratón | Qué enseña el resultado |
|---|---|---|---|---|
| T01 | Opción múltiple | Es la variante base: 4 opciones (de 2 a 6 caben en el dial). Con varias correctas, casillas reales y un piloto pequeño en cada marca del dial | `1` a `6`, flechas, `Espacio` en casillas | Por qué la buena lo es y por qué tentaba la elegida |
| T02 | Predecir la salida | Nivel 1: salidas candidatas en terminales en miniatura. Nivel 2: se escribe la salida, con la casilla «El programa se detiene con un error al ejecutar (pánico)» | Escribir; `Ctrl` + `Intro` prueba | Salida real y la tuya lado a lado, con las diferencias marcadas por línea |
| T03 | ¿Compila? | Siempre en dos pasos: compila o no, y después el motivo o la salida. En nivel 3, un tercer número: la línea donde el Escribano pondrá la marca | `1` a `4`; en el tercer número, flechas sobre los números de línea | Siempre la ficha del Escribano real (o «Compila sin errores» con la salida) |
| T04 | Rellenar el hueco | Campos grabados dentro del código. Nivel 1: fichas en una bandeja. Nivel 2: se escribe en el hueco, con la barra de teclas de Rust en móvil | Foco en el hueco, `Intro` abre la lista de fichas, `Supr` quita | Las respuestas válidas; si la tuya es desconocida, intento neutro |
| T05 | Ordenar líneas | La zona B pasa a ser una bandeja de líneas sueltas (con trampas); el dial y las ruedas bajan a una fila compacta | `Espacio` coge o suelta, `↑` `↓` mueven, `Supr` devuelve a la bandeja | ✓ en cada línea bien puesta y la explicación de cada trampa usada |
| T06 | Arreglar el error | Código que no compila con la línea marcada; la ficha del Escribano ya abierta es el enunciado. Nivel 2: elegir el arreglo. Nivel 3: editar solo las zonas marcadas | Dial o editor | Otros arreglos válidos y cuándo conviene cada uno |
| T07 | Elegir el tipo | Una tabla real con un desplegable nativo por fila, con aspecto de molde. En capítulos avanzados, la columna pasa a «Firma» (`&self`, `&mut self`, `self`) | `Tab` entre desplegables | Una frase por fila; un tipo válido pero no el mejor cuenta, con nota («`u64` vale, pero `u8` basta para una edad») |
| T08 | Encontrar el *bug* | Código que compila, con líneas seleccionables; en B, lo esperado frente a lo que pasa. Paso 1: la línea culpable; paso 2: el arreglo | Flechas sobre las líneas | La traza del caso que falla, marcando dónde se separa lo esperado de lo real |
| T09 | Completar el `match` | Huecos y fichas en los brazos del `match`. La lámina de las rampas no se ve antes de probar (sería la pista de rayos X) | Igual que T04 | Las rampas con tus patrones y, si falta una variante, el E0004 real |
| T10 | Traza | Tabla en rejilla con el estado de cada variable tras cada línea: dueña, movida, prestada (`&`), prestada para cambiar (`&mut`), liberada. En móvil, una línea cada vez | Flechas por las celdas, `Intro` abre el desplegable | Puntuación por casilla (acierto limpio con el 90 % o más) y la lámina avanzando fila a fila |
| T11 | Leer la ficha del Escribano [canon K19] | En B, el mensaje real de `rustc` en inglés (`lang="en"`) con sus partes seleccionables; preguntas en secuencia («¿En qué línea está el problema?») | `1` a `3`, o `Tab` por las partes del mensaje | La lectura guiada de ese mensaje |
| T12 | Señalar en el código | Los números de línea (o fragmentos con contorno discontinuo) se vuelven botones de opción, o casillas si son varias líneas; el dial muestra números de línea | Flechas sobre las líneas | La lámina salta **exactamente** a la línea elegida |
| T13 | Escribir código (escritorio; «con red» también en la web, paradas 0 a 4) | Editor real (CodeMirror), encargo y casos de ejemplo; resultado de compilar en B. Con red: el mismo editor, sin pruebas; en B, «Tu programa coincide con uno de los aceptados» o el intento neutro con «Abrir en el Playground oficial» | Teclado completo; `Ctrl` + `Intro` compila; `Escape` y después `Tab` sale del editor | Ficha del Escribano o panel de pruebas; al pasar todas, «Cómo lo hizo el Jefe» |
| T14 | Encargo del taller (escritorio) | Una etapa de `examples/` en una copia de trabajo, con terminal integrada de solo lectura | Botones «Abrir en mi editor», «Ejecutar la etapa», «Pasar las pruebas», «Restaurar el original» | «Resultado del encargo: ✓ Has conseguido el error E0384. Sabotaje controlado.» |

**T03, ¿compila?, en detalle.** Es el corazón del juego y siempre se responde en dos pasos (canon
d.4). La maqueta lo resuelve con un **dial de dos sectores**: las cuatro opciones van agrupadas en
«Sí, compila» y «No compila»; el lado del dial es el primer paso y la posición, el segundo.

```
 C. ¿Compila este código?
    Sí, compila                              No compila
    ( 1 ) y la línea 6 imprime lingotes      ( 3 ) botin ya le dio su llave a guardar
    ( 2 ) pero la línea 6 imprime una        ( 4 ) hay que escribir let mut botin
          línea vacía
                 compila           no compila
               ╭─────────╮      ╭────────────╮        el dial: dos arcos rotulados;
                   ①   ②          ③   ④               en reposo, la aguja mira abajo,
                       ╭─────╮                        lejos de cualquier respuesta
                       │ ◉   │
                       ╰─────╯
    Nivel 3, tercer número: toca la línea donde el Escribano pondrá la marca.
    En la ventanilla, los números de línea se vuelven botones.   Elegida: línea 6
    [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]
```

Puntuación [canon K34]: lado y motivo bien, acierto. **Lado bien y motivo mal es un «casi»**: sin
piloto, la rueda vuelve con otra variante al 60 % de su botín y, para el dominio, cuenta como fallo
(lo que se evalúa es el porqué). El resultado lo dice: «Casi. Has visto que no compila, pero el
motivo es otro: ...». Si una variante tiene más de dos motivos por lado, se usa la forma secuencial
de la sección de UX: primer número, «¿compila?», girando a la derecha; segundo número, «¿por qué?»,
girando a la izquierda, como una caja fuerte de verdad; cambiar el primero borra el segundo y lo
avisa en vivo [propuesta de este capítulo].

**T02, predecir la salida, nivel 2.**

```
 C. ¿Qué imprime este programa?
    Escríbelo tal cual: mayúsculas, tildes y signos cuentan.
    Los espacios al final de cada línea no cuentan.
    ╭─ terminal (grabada, Recursive 18 px) ─────────────────────╮
    │ Llevo 10 monedas▌                                          │
    ╰────────────────────────────────────────────────────────────╯
    [ ] El programa se detiene con un error al ejecutar (pánico)
    [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]
    Intro añade una línea. Ctrl + Intro prueba la combinación.
```

El campo lleva `spellcheck="false"`, `autocapitalize="off"` y `autocorrect="off"`, para que el móvil
no cambie `{botin}` ni ponga mayúsculas. Si se marca la casilla del pánico, aparece un segundo paso:
«¿Qué mensaje da?», con opciones.

**T04, rellenar el hueco.**

```
 A. ╭─ ventanilla ───────────────────────────────────────────╮
    │ 1  fn triple(n: u32) ╭hueco 1──────╮ {                  │
    │ 2      n * 3         ╰─────────────╯                    │
    │ 3  }                                                    │
    │ 4  fn main() {                                          │
    │ 5      let botin = triple(╭hueco 2─╮);                  │
    │ 6      println!("{botin}");╰────────╯                   │
    │ 7  }                                                    │
    ╰─────────────────────────────────────────────────────────╯
 C. Rellena los 2 huecos para que el programa imprima 30.
    Nivel 1, fichas:   [ -> u32 ]  [ -> String ]  [ 10 ]  [ "10" ]  [ ; ]
    [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]
```

Cada hueco es un campo real con nombre accesible («Hueco 1 de 2, línea 1») que crece con el texto.
Las fichas se colocan de tres formas equivalentes: tocar ficha y luego hueco; con teclado (foco en
el hueco, `Intro`, flechas, `Intro`); o arrastrando, que nunca es necesario. **Respuesta
desconocida** [canon K41]: «No tengo esa respuesta en mis planos. Mira las que sí valen. Si crees
que la tuya también funciona, pruébala en el Playground oficial (web) o en el taller (escritorio).»
Es un **intento neutro**: sin piloto ni botín perdido; el siguiente acierto cuenta como si se
hubiera usado la chuleta.

**T05, ordenar líneas.**

```
 A. Tu programa (ventanilla)                       B. Líneas sueltas (bandeja; el dial y las
 ╭────────────────────────────────────────╮           ruedas bajan a una fila compacta)
 │ 1  fn main() {                     [≡] │        ╭────────────────────────────────────────╮
 │ 2      let mut intentos = 3;       [≡] │        │ [≡] println!("Dos");                    │
 │ 3  ╭ hueco: suelta aquí ─────────╮     │        │ [≡] intentos -= 1;                      │
 │    ╰──────────────────────────────╯     │        │ [≡] fn principal() {                    │
 │ 4  }                               [≡] │        │ [≡] println!("{intentos}");             │
 ╰────────────────────────────────────────╯        ╰────────────────────────────────────────╯
   Línea elegida: «let mut intentos = 3;»
   [ Subir ]  [ Bajar ]  [ Quitar del programa ]       [ Añadir al programa ]
 C. Ordena las líneas para que el programa imprima 2. Sobran 2 líneas.
```

Cada movimiento se anuncia: «“intentos -= 1;” movida a la posición 3 de 5». En móvil, la bandeja va
arriba y el programa debajo; tocar una línea de la bandeja la añade al final, y cada línea del
programa tiene «Subir» y «Bajar» (iconos de 44 px con nombre). La sangría se coloca sola.

**T07 y T10, tablas.** Las dos son tablas reales con cabeceras. En T07 cada fila es un dato y su tipo
(«Edad del Jefe», «Saldo de la banda (puede ser negativo)», «Inicial del apodo», «¿Está la alarma
conectada?»); en T10 las columnas son la línea, el código y una columna por variable. Con el texto
al 175 % o más, o en móvil, las filas se convierten en bloques apilados.

**T13, escribir código en el taller.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ────────────────────────╮               Monedas 340   Taller listo ●   Cuaderno  Pausa │
│ │ Caja del distrito. Paso 1 de 3     │                                                             │
│ ╰────────────────────────────────────╯                                                            │
│ ╭─ editor (CodeMirror) ─────────────────────────────╮ ╭─ encargo ───────────────────────────────╮ │
│ │  1  /// Devuelve cuántas monedas quedan en la     │ │ Escribe guardar_botin: recibe el botín   │ │
│ │  2  /// bolsa después de pagar al Tuerto.         │ │ prestado y devuelve lo que queda.        │ │
│ │  3  fn guardar_botin(bolsa: &[u32]) -> u32 {      │ │                                          │ │
│ │  4      ▌                                         │ │ Casos de ejemplo (las pruebas tienen     │ │
│ │  5  }                                             │ │ más casos que estos):                    │ │
│ │                                                   │ │  [100, 50] da 140                        │ │
│ │  ! nota al margen: la variable `x` no se usa      │ │  []        da 0                          │ │
│ ╰───────────────────────────────────────────────────╯ ╰──────────────────────────────────────────╯ │
│  Barra de teclas de Rust   { }  [ ]  &  &mut  ::  ->  =>  ;  " "  |                               │
│  [ Compilar y probar ]  [ Pedir pista al Tuerto ]   Ctrl + Intro compila. Escape y Tab salen.    │
│ ╭─ resultado (aparece tras compilar) ───────────────────────────────────────────────────────────╮ │
│ │ El Escribano está leyendo tu código...  [ Parar la compilación ]                              │ │
│ ╰───────────────────────────────────────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

| Estado | Qué se ve | Texto |
|---|---|---|
| Escribiendo | Notas al margen y subrayados de una comprobación rápida de `rustc`, 800 ms después de dejar de teclear | «Nota al margen: la variable `x` no se usa. No impide abrir.» |
| Compilando | Piloto ámbar, bucle del mecanismo del Escribano y botón para parar | «El Escribano está leyendo tu código...» |
| No compila | Ficha del Escribano con el error real, enlazada a la línea; **sin piloto** (compilar y fallar es el oficio) | «No compila: artículo E0308. Esperaba un `u32` y la función devuelve `()`.» |
| Compila, pruebas fallan | Panel del ensayo: lista de pruebas con nombre en español, ✓ o ✕, y el caso que falla | «2 de 4 pruebas pasan. Falla “bolsa vacía”: esperaba 0 y devolvió 10.» |
| Todo pasa | Rueda alineada y «Cómo lo hizo el Jefe» al lado | «Conforme. Doy fe.» |
| Límites del arnés | El mensaje dice el límite real (20 s de compilación; 1,8 s de reloj por prueba, 64 MB y 64 KB de salida al ejecutar [medido en S2]) | «Tu programa llevaba demasiado tiempo ejecutándose y lo hemos parado. Suele pasar con un `loop` que nunca llega a `break`.» |
| Taller sin preparar | La zona A muestra el código y la B, «Preparar el taller» | Ver 4.10.5 |

El número de compilaciones se cuenta en silencio para el expediente; no penaliza. En la web y en
móvil no hay editor completo: se juega la variante de montaje.

**Minijuegos didácticos**: M1 «La carga del furgón» (El Puerto), M2 «El reparto de llaves» (el
Archivo), M3 «Las puertas del `match`» (Casino Oriente) y M4 «El turno de guardia» (la Torre del
Reloj). Usan la zona A como lámina interactiva y la zona C para las instrucciones. Cada pieza móvil
es un botón: `Tab` hasta la pieza, `Espacio` para cogerla, flechas para moverla por las posiciones
válidas, `Intro` para soltarla y `Escape` para devolverla; con puntero, arrastrar **o** tocar pieza
y destino. Cada movimiento se anuncia («Pase de obra colocado entre las líneas 3 y 5. Se solapa con
el pase de visita de `primero`»). La validación la hace siempre el núcleo, nunca la interfaz.

**Montaje web de la caja del distrito y del reto final.** Combina ordenar el programa entero (T05),
rellenar huecos (T04) y predecir la salida (T02), en tres números de combinación, a lo largo de 3 a
6 pasos. Arriba, una banda informativa (no un error):

> **En la web no se compila código.** Compilar código de otras personas en nuestro servidor sería un
> riesgo de seguridad. Aquí montas la cerradura con piezas que ya hemos comprobado con `rustc`. Para
> escribirla de verdad, usa la versión de escritorio. [Versión de escritorio] [Abrir en el
> Playground oficial]

«Abrir en el Playground oficial» avisa antes de salir del juego (P27-6).

[Detalle: variantes P08.1 a P08.16](plan/secciones/ux-pantallas-y-componentes.md#p081-variante-t01-opción-múltiple-con-el-dial)
y [tipos de reto del temario](plan/secciones/pedagogia-temario.md).

### 4.6.5 Otras cajas que usan la cerradura

La misma pantalla sirve para todo lo que se juega a ruedas. Lo que cambia:

| Caja | Placa | Ruedas | Alarmas | Botín | Otras diferencias |
|---|---|---|---|---|---|
| Caja de la historia | «El Puerto» / «Caja fuerte 2 de 4. Rueda 3 de 5» | 4 a 6 | Sí, con alarma general | Sí | La normal |
| Caja blindada | «El Puerto» / «Caja blindada. Rueda 2 de 6» | 6 | Sí | Sí (20 por rueda) | Opcional; no cuenta en «Caja 2 de 4» |
| Caja del distrito (web) | «El Puerto» / «Caja del distrito. Paso 1 de 4» | Montaje de 3 a 6 pasos | Sí | 150 en total | Apertura completa al terminar |
| Caja del distrito (escritorio, modo escritura) | Igual | Código real con pruebas ocultas | **No** | 150, más 10 por prueba propia que pasa (máximo 5) | Indicador del taller en el HUD |
| El trabajito de la noche (P17) | «El trabajito de la noche» / «Rueda 3 de 10» | Hasta 10 | **No** | 8 por rueda y 20 al terminar | Tira de **llaves** en lugar de ruedas; cuaderno cerrado; sin apertura, con resumen |
| Revisión del Jefe | «El Puerto» / «Revisión del Jefe. Rueda 1 de 4» | 2 por llave floja | No | No | Opcional antes de la caja del distrito; nunca bloquea |
| Prueba de acceso | «El Archivo Municipal» / «Prueba de acceso. Rueda 3 de 8» | 8 (N2 y N3) | No | No | Sin pistas; con 7 aciertos, «Parada convalidada» |
| Examen de acceso | «El Puerto» / «Examen de acceso. Rueda 2 de 5» | 5 (N3) | No | No | Con 4 aciertos, directo a la caja del distrito |
| Puesta al día | «Puesta al día» / «Rueda 2 de 5» | 5 | No | Como el repaso | Tras más de 7 días sin jugar; las llaves más oxidadas |
| Golpe del día (P08.19) | «Golpe del día» / «Rueda 2 de 5» | 5 | Pilotos sí, alarma general no | 12 por rueda y 30 al terminar | Un sello al terminar |
| La mesa de trabajo (P08.18) | «La mesa de trabajo» / «Mover al asignar» | Sin límite | No | No | Pistas gratis; «Dejar la mesa» |
| La ronda del sereno (P08.17) | «La ronda del sereno» / «Rueda 4 de 10» | 10 | No | No | El farol del sereno; sin pistas |

El componente de ruedas admite de 3 a 10 ruedas; en el repaso, las ruedas se sustituyen por las
llaves que se repasan.

#### P08.19 Golpe del día [ficha nueva]

**Objetivo.** Una caja de 5 ruedas preparada para hoy (de 6 a 10 minutos), mezclada y con una
sorpresa, para quien quiere un rato corto. Se abre al terminar la parada 1.

**Entrada.** En la portada, bajo «Seguir el golpe»:

```
╭─ Golpe del día ──────────────────────────────────────────╮
│  5 ruedas, unos 8 minutos.                               │
│  El Mercado, El Puerto y una rareza del Escribano.       │
│                             [ Empezar el golpe del día ] │
╰──────────────────────────────────────────────────────────╯
```

**Pantalla.** Es la cerradura con estas diferencias: la placa dice «Golpe del día» y «Rueda 2 de 5»;
cada rueda lleva su **etiqueta de origen** bajo el enunciado («Del Mercado», «Del Puerto», «Rareza
del Escribano»); los pilotos se encienden, pero **no hay alarma general** (bajo los pilotos: «En el
golpe del día la bolsa nunca se cae»). La «rareza del Escribano» enseña un comportamiento que
sorprende, de las paradas ya abiertas (por ejemplo, que `"año".len()` vale 4).

**Al terminar.** Apertura corta, resumen con el botín (12 por rueda y 30 al terminar) y el **sello**
del día pegándose en el álbum del Cuaderno («Sello 12 de 40: el tranvía de la Línea 1»). El total se
cuenta («Golpes del día: 23») y **nunca baja**: no hay calendario de días perdidos. Si ya se ha hecho
hoy, la tarjeta de la portada dice «Hecho. El de mañana estará a partir de las 4:00.»

#### P08.18 La mesa de trabajo [ficha nueva]

**Objetivo.** Practicar una llave tallada (o todas las de una parada) con ruedas sueltas, sin
presión, hasta que la persona quiera parar.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La mesa de trabajo ─╮                     Práctica: sin alarmas ni botín   Cuaderno   Pausa     │
│ │ Mover al asignar    │                                                                          │
│ ╰─────────────────────╯                                                                          │
│  Esta llave toca repasarla el jueves. Practicar hoy no la sube, pero un fallo adelanta su         │
│  repaso a mañana.                                                                                │
│  (la cerradura normal: ventanilla, mecanismo y tu respuesta; las pistas son gratis)              │
│  Ruedas practicadas: 4                                              [ Dejar la mesa ]            │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Entrada.** Desde la trastienda («Practicar una llave»), desde el detalle de una llave del llavero y
desde la ficha de distrito («Practicar sin alarma»). Primero se elige la llave en una lista de las
talladas, agrupadas por parada y con su talla escrita. **Reglas que se ven:** sin alarmas, sin
botín, pistas gratis, explicación siempre; cuenta para el dominio **solo si la llave está vencida**,
y la pantalla lo dice arriba, como en el wireframe. No hay total de ruedas ni apertura: se practica
hasta pulsar «Dejar la mesa», que lleva a un resumen breve con las llaves trabajadas.

#### P08.17 La ronda del sereno [ficha nueva] [usuario U18]

**Objetivo.** Un contrarreloj opcional para quien ya domina y disfruta con un poco de tensión.
**Apagado por defecto:** hasta activar «Mostrar el contrarreloj» en Ajustes, Juego, no aparece en
ningún menú y sus 2 insignias no cuentan en el estuche. Exige 10 llaves pulidas («La ronda usa
llaves pulidas. Te faltan 4.»).

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La ronda del sereno ╮        Tiempo ×1,5        Marca personal: 9 de 10        [ Pausar ]       │
│ │ Rueda 4 de 10       │                                                                          │
│ ╰─────────────────────╯     ╭ farol del sereno ╮                                                 │
│                             │   ( luz ░░▒▒▓▓ )  │   Tiempo de esta rueda: 45 segundos             │
│                             ╰──────────────────╯                                                 │
│  (la cerradura normal, sin «Pedir pista al Tuerto» ni pilotos)                                    │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Reglas que se ven.** 10 ruedas N1 y N2 de tipos de elegir (T01, T02 con opciones, T03, T07 y T12).
En lugar de un reloj que corre, **un farol que se va apagando despacio**; el tiempo de cada rueda va
escrito (de 30 a 45 segundos según el tipo, multiplicado por el factor elegido). Tiempo ×1, ×1,5
(por defecto), ×2 o ×3. **«Pausar»** siempre visible: oculta el código mientras dura la pausa. Sin
pistas, sin alarmas, sin botín y sin oficio; un fallo adelanta el repaso de esa llave a mañana. El
resultado compara con la **marca personal** (separada por multiplicador), nunca con otras personas.

**Accesibilidad.** Sin destellos ni sonidos de urgencia; el farol tiene su texto equivalente
(«Tiempo de esta rueda: 45 segundos») y el lector de pantalla recibe un único aviso cuando quedan 10
segundos [propuesta de este capítulo]. Cumple WCAG 2.2.1 porque el tiempo se puede ampliar, pausar y
desactivar (el modo entero es opcional).

[Detalle: modos de juego](plan/secciones/sistemas-de-juego.md#5-modos-de-juego).

### 4.6.6 P21 El carrito del Tuerto (pistas y silenciador)

**Objetivo.** Pedir ayuda graduada sin salir de la rueda y sin tapar el código. Se llama **carrito**
para no confundirlo con **el mercado** de cosméticos (P34) [canon K68].

**Escritorio.** Panel lateral derecho, no modal, sobre la zona B (se despliega como una caja de
herramientas). El dial se acopla a la zona C mientras el carrito está abierto. Ejemplo en la caja
blindada de El Puerto, en dificultad Oficial (20 monedas por rueda):

```
╭─ El carrito del Tuerto ──────────────────────────────────╮
│ (retrato) El Tuerto: «Psst. ¿Atascado? Yo vendo pistas,  │
│ no milagros.»                                            │
│ Esta rueda da 20 monedas. Las pistas se pagan con una    │
│ parte de ellas, nunca con tu monedero.                   │
│                                                          │
│ 1 Estetoscopio                                           │
│   Te dice qué concepto está en juego y qué preguntarte.  │
│   El Tuerto se queda 5 de las 20 monedas (la cuarta      │
│   parte).                                                │
│   [ Usar el estetoscopio ]                               │
│ 2 Rayos X                                                │
│   Marca las líneas que deciden y abre la lámina justo    │
│   antes de la línea conflictiva.                         │
│   Se queda 10 de las 20 (la mitad).                      │
│   Disponible después del estetoscopio.                   │
│ 3 Chuleta                                                │
│   Un caso parecido, no igual, resuelto y comentado.      │
│   Se queda 15 de las 20 (tres cuartas partes).           │
│   Disponible después de los rayos X.                     │
│                                                          │
│ Silenciador (en el bolsillo: 1 de 3)                     │
│   Si esta combinación falla, no se enciende el piloto.   │
│   La rueda volverá igual, con otro código. Se gasta al   │
│   probar, aciertes o falles.                             │
│   [ Poner el silenciador ]                               │
│   [ Comprar un silenciador por 30 ]                      │
│                                                          │
│ La explicación completa llega siempre al final, con      │
│ pistas o sin ellas.                [ Cerrar el carrito ] │
╰──────────────────────────────────────────────────────────╯
```

**Móvil.** Hoja inferior modal de hasta el 70 % del alto, con el mismo contenido; el código queda
visible y oscurecido detrás.

**Reglas que la interfaz hace visibles.**

- Los números 1, 2 y 3 son el **orden obligatorio**: no se puede saltar a la chuleta. Las pistas aún
  no disponibles son texto con su condición escrita, no botones deshabilitados.
- El coste es **una parte del botín de esta rueda**, según la dificultad, dicho en monedas y en
  fracción. Con el monedero a cero todo sigue disponible: **no hay deuda** [canon K08]. La frase «Aquí
  no se fía, colega» solo existe en el mercado de cosméticos.

| Dificultad | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|
| Aprendiz | Gratis | El Tuerto se queda la cuarta parte | Se queda la mitad |
| Oficial | Se queda la cuarta parte | Se queda la mitad | Se queda tres cuartas partes |
| Maestro | Se queda el 40 % | Se queda el 65 % | Se queda el 85 % |

- **Ninguna pista elimina opciones** [canon K31] y la chuleta no tiene «remate» [canon K32]: quien
  quiera ver la solución pulsa «No lo sé todavía».
- **Silenciador** [canon K30]: 30 monedas, hasta 3 en el bolsillo, se pone **antes** de probar. Si
  esa combinación falla, no se enciende piloto, pero la rueda vuelve con otra variante como en un
  fallo normal, su botín baja igual y, para el dominio, es un fallo. Solo protege la prima de la caja
  y la bolsa. **Se gasta al probar la combinación, acierte o falle**; con «No lo sé todavía» no se
  gasta y sigue puesto, y un «casi» sí lo gasta [usuario FP13]. Solo se ofrece en ruedas que pueden
  encender piloto, y en Aprendiz no se ofrece (allí las alarmas no cuestan nada).
- **Estetoscopio gratis** tras 3 minutos sin responder (una vez por rueda): aviso no modal dentro de
  la zona C, sin sonido insistente: «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.»
  [Usar el estetoscopio gratis] [Ahora no]. No es un temporizador: ignorarlo no cambia nada.
- **Ofrecer pista**: en Oficial, tras 2 fallos o 3 minutos; en Aprendiz, tras 1 fallo o 90 segundos;
  en Maestro, nunca. El juego **ofrece**; nunca abre una pista sin que se pida.

**Dónde aparece cada pista usada.**

| Pista | Dónde se ve | Ejemplo |
|---|---|---|
| Estetoscopio | Bocadillo fijo del Tuerto bajo el enunciado (zona C) | «Escucha: esta cerradura va de préstamos. Mira qué pases hay vivos en la línea 4.» |
| Rayos X | Líneas decisivas marcadas en la zona A (barra de latón de 3 px en el margen, no solo color de fondo) y la lámina abierta en la zona B, parada justo antes de la línea conflictiva | «Mira a través. Ahí, en la línea 4. ¿Ves cuántos pases hay vivos?» |
| Chuleta | Ficha de papel doblado en la zona B con el caso parecido resuelto | «Esto es de otra caja, ¿eh? Parecida, no igual. Si la entiendes, la tuya se abre sola.» |
| Silenciador | Icono junto a la placa y línea bajo el botón principal | «Silenciador puesto.» |

**Accesibilidad.** Panel `role="complementary"` con nombre; al abrirse, el foco va a su título;
`Escape` lo cierra y devuelve el foco a «Pedir pista al Tuerto».

[Detalle: P21 en UX](plan/secciones/ux-pantallas-y-componentes.md#p21-mercado-de-el-tuerto-pistas)
y [las pistas en sistemas](plan/secciones/sistemas-de-juego.md#39-las-pistas-del-estetoscopio).

---

## 4.7 Resultado y explicaciones visuales

### 4.7.1 P09 Resultado

**Objetivo.** Decir siempre qué ha pasado, por qué y qué hacer ahora. Aparece **siempre** tras
probar, en la zona B (escritorio) o como pantalla siguiente (móvil).

**Orden fijo:** veredicto; la respuesta; por qué; por qué tentaba tu opción (solo si falló); ficha
del Escribano o parte de la inspectora (si aplica); qué ha cambiado (botín, llave); botones. Cada
bloque tiene un subtítulo en minúscula de frase, sin números ni mayúsculas.

**Acierto (zona B).**

```
╭─ La rueda encaja ──────────────────────────────────────╮
│ ✓ (círculo)  La rueda encaja                           │
│                                                        │
│ maleta. Con let maleta = botin; la llave de la         │
│ taquilla pasa de botin a maleta.                       │
│                                                        │
│ +15 monedas a la bolsa                                 │
│ Llave «Mover»: tallada, 2 de 3 dientes (antes 1)       │
│                                                        │
│ (bocadillo) Reme: «Eso es leer como el Escribano.»     │
│                                                        │
│ [ Siguiente rueda ]                                    │
│ [ Ver la lámina paso a paso ]                          │
│ Abrir en el Playground oficial      (web)              │
│ Probarlo en el taller               (escritorio)       │
│ Ver cómo está hecho                 (si está activado) │
╰────────────────────────────────────────────────────────╯
```

**Fallo (zona B).**

```
╭─ Esta vez no ──────────────────────────────────────────╮
│ ✕ (octógono)  Esta vez no                              │
│ Ha saltado la alarma. Alarmas: 2 de 3.                 │
│                                                        │
│ La respuesta                                           │
│ maleta. Con let maleta = botin; la llave pasa a        │
│ maleta y botin se queda con el gancho vacío.           │
│                                                        │
│ Por qué                                                │
│ Un String guarda sus letras en la consigna. Asignarlo  │
│ entrega la llave: no se copia.                         │
│                                                        │
│ Por qué tentaba tu opción                              │
│ Elegiste «Las dos: la llave se ha copiado». Con        │
│ números pasaría así (se fotocopian). Un String no.     │
│                                                        │
│ [ Ver la lámina paso a paso ]                          │
│ [ Siguiente rueda ]                                    │
│ Esta rueda volverá después de la rueda 5 con otro      │
│ código. Entonces dará 6 monedas en vez de 15.          │
╰────────────────────────────────────────────────────────╯
```

**Móvil.** El resultado es la pantalla siguiente a la rueda, con el mismo orden: arriba, la placa y
la línea con tu respuesta; abajo, fijos, los dos botones; la pestaña «Código» sigue disponible.

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮ 340   ● ● ○   Pausa    │
│ Rueda 3 de 5. Elegiste la opción 3.  │
│ ✕ Esta vez no                        │
│ Ha saltado la alarma.                │
│ Alarmas: 2 de 3.                     │
│ La respuesta                         │
│ maleta. Con let maleta = botin; la   │
│ llave pasa a maleta.                 │
│ Por qué                              │
│ Un String guarda sus letras en la    │
│ consigna. Asignarlo entrega la       │
│ llave: no se copia.                  │
│ Por qué tentaba tu opción            │
│ Con números pasaría así. Un String   │
│ no se fotocopia.                     │
│ (•Resultado )( Código )              │
│ Esta rueda volverá después de la     │
│ rueda 5 con otro código.             │
│ ╭──────────────────────────────────╮ │
│ │ [ Ver la lámina paso a paso ]    │ │
│ │ [ Siguiente rueda ]              │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

![Resultado de un fallo, de noche: código con marcas, tu respuesta y la buena, dial, ruedas y la ficha del Escribano](plan/maquetas/capturas/reto-fallo-noche.png)

![El mismo fallo de día](plan/maquetas/capturas/reto-fallo-dia.png)

| Acierto, de día | Fallo en un móvil, de noche | Fallo con contraste alto |
|---|---|---|
| ![La rueda se alinea y el Escribano da fe](plan/maquetas/capturas/reto-acierto-dia.png) | ![El fallo en un móvil de 390 px](plan/maquetas/capturas/movil-reto-fallo-noche.png) | ![El fallo con contraste alto: sin texturas y con bordes de 2 px](plan/maquetas/capturas/reto-fallo-contraste-alto-noche.png) |

En las capturas, el botón secundario tras fallar dice «Volver a intentarlo»; en el juego es
**«Siguiente rueda»** con la línea «Esta rueda volverá después de la rueda 4 con otro código»
[canon K55].

**Variantes.**

| Variante | Veredicto | Línea bajo el veredicto | Botón principal |
|---|---|---|---|
| Acierto limpio | La rueda encaja | «+15 monedas a la bolsa» | Siguiente rueda |
| Acierto con pistas | La rueda encaja | «+11 monedas a la bolsa. El Tuerto se quedó 4 de las 15 (la cuarta parte).» Sin consejos sobre pedir ayuda: el lint de voz (A14) rechaza los textos que juzgan el uso de pistas | Siguiente rueda |
| Encaja con dudas (falló la razón) | La rueda encaja con dudas | «La razón era otra: ...» y «+7 monedas a la bolsa (la mitad)» | Siguiente rueda |
| Acierto en la última rueda | La rueda encaja | «Todas las ruedas están alineadas.» | **Girar la manivela** |
| Fallo | Esta vez no | «Ha saltado la alarma. Alarmas: 1 de 3.» | Ver la lámina paso a paso |
| Fallo habiendo marcado «Lo sé» | Esta vez no | Añade: «Marcaste “Lo sé” y no era así. Apúntalo: esto se recuerda muy bien después.» | Ver la lámina paso a paso |
| Tercer piloto: alarma general | Esta vez no | «Alarma general. La bolsa se queda en 15 monedas (tenía 30). No volverá a caerse en esta caja.» Después, Reme: «¿Bajamos una marcha? El resto de la caja sin alarmas y con ruedas más guiadas.» [Bajar una marcha] [Seguir así] | Ver la lámina paso a paso |
| Fallo con silenciador | Esta vez no | «El silenciador ha evitado la alarma.» La explicación es la completa, como en cualquier fallo | Ver la lámina paso a paso |
| Casi | Casi | «Casi. Has visto que no compila, pero el motivo es otro: ...» Sin piloto | Ver la lámina paso a paso |
| No lo sé todavía | Vamos a mirarlo | «Mejor decirlo que adivinar. Vamos a mirarlo juntos.» Sin piloto («Bien visto» queda solo para los aciertos del Escribano) | Ver la lámina paso a paso |
| Pánico (compila y se detiene) | Se detuvo al ejecutar | Parte de la inspectora (P11) | Ver la lámina paso a paso |
| Segundo fallo seguido en el mismo concepto | Esta vez no | Además, Reme: «Mira, esto se ve mejor así.» (lámina con el código del reto, ejemplo resuelto y reto de completar, sin alarma) | Ver el refuerzo de Reme |
| Fallo en la última rueda de la caja | Esta vez no | «Esta rueda vuelve ahora, con otro código.» | Ver la lámina paso a paso; el secundario es «Volver a intentarlo» |

En la caja del distrito, la alarma general suena a timbre (o a campanilla suave, o solo se ve, según
Ajustes, Sonido, «Alarma de la caja del distrito»). En Aprendiz los pilotos se encienden pero no
cuestan nada, y el texto lo dice: «Ha saltado la alarma. En Aprendiz no cuesta nada: es solo un
aviso.»

**Foco y anuncios.** Al aparecer, el foco va al veredicto (`h2` con `tabindex="-1"`) y la región de
anuncios dice «La rueda encaja. +15 monedas a la bolsa.» o «Esta vez no. Ha saltado la alarma.
Alarmas: 2 de 3.». El orden de lectura es el visual.

**Movimiento reducido.** El piloto (verde o rojo) se enciende sin latir; la ficha aparece con un
fundido de 120 ms (Reducidas) o sin transición (Mínimas); la rueda alineada no gira.

[Detalle: P09 en UX](plan/secciones/ux-pantallas-y-componentes.md#p09-resultado-acierto-fallo-alarma-general-y-silenciador)
y [qué pasa al fallar](plan/secciones/sistemas-de-juego.md#34-qué-pasa-al-fallar).

### 4.7.2 P10 Ficha del Escribano

**Objetivo.** Enseñar a leer el error real del compilador: qué regla falla, dónde, por qué y cómo
arreglarlo, con el mensaje original de `rustc` al alcance. Aprender a leer errores es un pilar del
juego; hay **47 fichas** de códigos de error explicados.

El ejemplo de la maqueta, compilado con `rustc 1.100.0` en edición 2024. **No compila a propósito**:
`rustc` responde con el error E0382 («borrow of moved value»), porque la línea 6 usa `botin` después
de haberlo entregado en la línea 5.

```rust
fn guardar(_maletin: String) {}

fn main() {
    let botin = String::from("lingotes");
    guardar(botin);
    println!("{botin}");
}
```

**Anatomía, de arriba abajo** (orden de la maqueta, aceptado por el canon):

1. **Cabecera.** El Escribano en su ventanuco (busto de porcelana con ojos de cristal, gorro de latón
   y pluma), el octógono con ✕, «Esta vez no», el artículo en una frase («Artículo E0382: usar un
   valor después de moverlo») y el **sello «No compila»** ligeramente girado. Al acertar: círculo con
   ✓, «Bien visto» y sello «Conforme».
2. **La cita del Escribano**, de usted: «Con su permiso: no compila. Usted entregó `botin` en la línea
   5 y pretende leerlo en la línea 6. La llave ya no está en su poder.» Al acertar: «Conforme: no
   compila, tal como usted dijo. `botin` entregó su llave en la línea 5. Doy fe.»
3. **Tu respuesta**, de tú y en llano: por qué tentaba la opción elegida.
4. **Cómo arreglarlo**: de una a tres opciones, de la más recomendable a la menos, cada una con su
   coste. Va **antes** del mensaje original: primero lo que se puede hacer y luego aprender a leer.
5. **El mensaje real de `rustc`, parte por parte**: el texto exacto, con el formato de la terminal,
   y **notas a lápiz** intercaladas debajo de la parte que traducen. Un interruptor «Notas en
   español: sí / no» deja el mensaje limpio, tal como saldrá en la terminal.
6. **Enlaces**: «Leer en el Libro: 4.1 ¿Qué es el ownership?» y «Explicación larga de E0382 (en
   inglés)».

**Escritorio, versión compacta en la zona B** (se puede ampliar a las zonas B y C; nunca tapa la A):

```
╭─ ficha de papel (textura 4 %) ──────────────────────────────────── sello: No compila ─╮
│ (Escribano)  ✕  Esta vez no                                                          │
│              Artículo E0382: usar un valor después de moverlo                        │
│  «Con su permiso: no compila. Usted entregó botin en la línea 5 y pretende leerlo    │
│  en la línea 6. La llave ya no está en su poder.»                                    │
│                                                                                      │
│  Tu respuesta                                                                        │
│  Elegiste «Compila y la línea 6 imprime lingotes». Con un número pasaría eso: los    │
│  números se fotocopian. Un String no: guardar(botin) le entrega la llave.            │
│                                                                                      │
│  Cómo arreglarlo                                                                     │
│  1 Presta en vez de entregar: fn guardar(_maletin: &str) y guardar(&botin).          │
│    No cuesta nada: guardar solo mira la taquilla.                                    │
│  2 Encarga una taquilla gemela: guardar(botin.clone()), como propone el help:.       │
│    Funciona, pero abre otra taquilla con una copia de los datos.                     │
│                                                                                      │
│  ▾ El mensaje real de rustc, parte por parte          Notas en español  [x] Sí       │
│  error[E0382]: borrow of moved value: `botin`                                        │
│  ① Qué pasó: se presta un valor que ya se entregó. E0382 es el número de artículo.   │
│   --> src/main.rs:6:16                                                               │
│  ② Dónde: archivo src/main.rs, línea 6, columna 16.                                  │
│  ...                                                                                 │
│  Este mensaje es de rustc 1.100. En tu versión puede cambiar alguna palabra.         │
│  Leer en el Libro: 4.1 ¿Qué es el ownership?     Explicación larga de E0382          │
│                                     [ Ver la lámina paso a paso ] [ Ampliar la ficha ]│
╰──────────────────────────────────────────────────────────────────────────────────────╯
```

**Las siete notas a lápiz del ejemplo** (los números codifican el **orden de lectura** del mensaje,
que es la habilidad que se entrena; por eso se quedan):

| Nota | Parte del mensaje | Nota a lápiz |
|---|---|---|
| 1 | `error[E0382]: borrow of moved value` | Qué pasó: se presta un valor que ya se entregó. E0382 es el número de artículo. |
| 2 | `--> src/main.rs:6:16` | Dónde: archivo `src/main.rs`, línea 6, columna 16. |
| 3 | `move occurs because ... does not implement the Copy trait` | Por qué: un `String` no se fotocopia (no es `Copy`), así que pasarlo entrega la llave. |
| 4 | `value moved here` | Aquí entregaste la llave. Los guiones marcan lo relacionado. |
| 5 | `value borrowed here after move` | El choque: aquí miras la taquilla sin llave. Los `^^^` marcan el problema. |
| 6 | `note: consider changing this parameter type ...` | El taller `guardar` se queda la llave. Si solo necesita mirar, que pida un pase de visita (`&str`). |
| 7 | `help: consider cloning the value ...` | Encarga una taquilla gemela con `.clone()` (otra taquilla con su propia llave), si te vale el coste. Los `+++` son lo que se añade. |

**Plegado o desplegado** [canon K61]: el mensaje original va **plegado por defecto**, salvo en las
**10 primeras fichas del juego**, que salen desplegadas y anotadas. Después decide el ajuste «Mensaje
original de `rustc`»: Plegado, Desplegado o Al lado de la traducción. Tecla `O`: ver el mensaje
original.

**Interacciones.** Pasar el puntero o el foco por una nota ilumina las líneas del original que
traduce, y al revés. La flecha `-->` es un enlace que lleva la ventanilla de código a esa línea y la
resalta. «Ver la traducción completa» muestra una tabla de dos columnas (original y traducción) para
quien prefiere leerlo seguido. En el código de la zona A aparecen marcas en el margen (llave en la
línea 4, gancho vacío en la 5, octógono en la 6), el `botin` de las líneas 4 y 5 con subrayado de
puntos, el de la 6 con subrayado ondulado y dos notas a lápiz: «entregas la llave» y «la usas sin
llave».

**Variantes.** Rechazo (✕, error); **nota al margen** (aviso: triángulo con !, letra a lápiz; no
impide abrir: «Nota al margen: la variable `herramienta` no se usa. No impide abrir, pero ensucia el
trabajo.»); **Conforme** (✓, sello «Conforme. Doy fe.» y la salida del programa). Un error sin ficha
preparada muestra el original con la anatomía general: «Este artículo todavía no está en el cuaderno.
Así se lee cualquier error: la primera línea dice qué pasó, la flecha dice dónde y `help:` propone un
arreglo.»

**Móvil.** Una columna: el código con las notas del margen bajo cada línea, la respuesta, el dial,
las ruedas, los botones y la ficha debajo. El original se desplaza de lado y su lectura guiada va
**debajo**, con cada parte plegable por separado.

**Accesibilidad.** La ficha es una región con nombre («Ficha del Escribano: artículo E0382»); al
aparecer recibe el foco sin anillo (no es un control). El original lleva `lang="en"` para que el
lector lo pronuncie en inglés y se presenta como texto preformateado; los símbolos `^^^^` y `----`
tienen su descripción en la lectura guiada. **Movimiento:** sale del ventanuco con fundido y 12 px de
desplazamiento (200 ms); solo fundido de 120 ms en Reducidas; sin transición en Mínimas. **Sonido:**
carro de máquina de escribir y campanilla (rechazo), lápiz (nota), sello (conforme).

![La ficha del Escribano completa, de noche: cita de usted, tu respuesta, cómo arreglarlo y el mensaje de rustc con notas a lápiz](plan/maquetas/capturas/reto-fallo-completo-noche.png)

[Detalle: P10 en UX](plan/secciones/ux-pantallas-y-componentes.md#p10-ficha-del-escribano-error-real-de-rustc-anotado)
y [ficha de la maqueta](plan/secciones/maquetas.md#54-la-ficha-del-escribano).

### 4.7.3 P11 Parte de la inspectora

**Objetivo.** Separar para siempre «no compila» (el Escribano, antes de ejecutar) de «se detiene al
ejecutar» (la inspectora Montero, después).

```
╭─ parte de la inspectora (hoja de libreta, banda gris azulada) ───────────────────────────────╮
│ ✕  Se detuvo al ejecutar: el programa compiló, pero se paró en la línea 4                    │
│                                                                                              │
│ (retrato pequeño) Montero: «Índice 7 en una lista de 3. Eso no lo para nadie al compilar.    │
│ Eso lo paro yo.»                                                                             │
│                                                                                              │
│ Qué pasó: pediste el elemento 7 de una lista que tiene 3.                                    │
│ Por qué el Escribano no lo vio: el índice se conoce al ejecutar, no al compilar.             │
│ Cómo evitarlo: usa .get(7), que devuelve un Option, y mira si hay algo antes de usarlo.      │
│                                                                                              │
│ ▾ Ver el mensaje original                                                                    │
│   thread 'main' panicked at src/main.rs:4:20:                                                │
│   index out of bounds: the len is 3 but the index is 7                                       │
│                                                                                              │
│ [ Ver la lámina paso a paso ]                                                                │
╰──────────────────────────────────────────────────────────────────────────────────────────────╯
```

En la zona A aparece la **linterna** de la inspectora: un cono de luz cálida desde el margen hasta la
línea del pánico (degradado quieto, también con movimiento reducido) y el icono de linterna en el
margen. Con contraste alto, la linterna es un recuadro de 2 px. Sonido: clic de linterna y pasos
(subtítulo «[llega la inspectora]»). La linterna es solo de Montero: nunca es una pista [canon K02].

[Detalle: P11 en UX](plan/secciones/ux-pantallas-y-componentes.md#p11-parte-de-la-inspectora-pánico-al-ejecutar).

### 4.7.4 P12 Lámina con manivela

**Objetivo.** Ver, paso a paso, lo que cambia en la memoria con cada línea, siempre con la misma
metáfora. Hay **20 láminas** (temas visuales, L00 a L19) y **69 guiones** (su uso con un programa
concreto).

**Dónde aparece.** Incrustada en la zona B (tras responder, con rayos X o en el plan del Jefe) y a
pantalla completa (`/distrito/[id]/lamina/[guion]`, con «Ampliar la lámina»).

**Escritorio, pantalla completa.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Lámina: entregar la llave ╮   El Puerto, rueda 3              [ Volver a la rueda ]  Pausa      │
│ ╰───────────────────────────╯                                                                     │
│ ╭─ código ───────────────────────────────╮ ╭─ lámina (SVG generado por el núcleo) ─────────────╮  │
│ │  1  fn guardar(maletin: String) {      │ │ mostrador (pila)            consigna (montículo) │  │
│ │  2      println!("Guardo {maletin}");  │ │ ┌ bandeja de guardar ───┐                        │  │
│ │  3  }                                  │ │ │ maletin [llave]───────┼──┐  ┌───┬───┬───┐      │  │
│ │  4                                     │ │ └───────────────────────┘  │  │07 │08 │09 │      │  │
│ │  5  fn main() {                        │ │ ┌ bandeja de main ──────┐  └─▶│   │lin│   │      │  │
│ │  6      let botin = String::from(..);  │ │ │ botin  ╳╳╳ Movido     │     └───┴───┴───┘      │  │
│ │▶ 7      guardar(botin);                │ │ └───────────────────────┘                        │  │
│ │  8      // aquí botin ya no se puede.. │ │ Los números de taquilla son de ejemplo.          │  │
│ │  9  }                                  │ ╰──────────────────────────────────────────────────╯  │
│ ╰────────────────────────────────────────╯                                                       │
│  Línea 7: la llave de la taquilla 08 pasa de botin a maletin. La taquilla no se toca.            │
│                                                                                                  │
│  Manivela   [ Al principio ] [ Paso atrás ] [ Paso adelante ] [ Hasta el final ]                 │
│             [ Reproducir ]   Velocidad ├──●──┤ 1×    Paso 3 de 7                                 │
│  Ver como tabla    Qué significa cada forma                                                      │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** La lámina se redistribuye en vertical (mostrador arriba, consigna abajo) para que su
texto no baje de 14 px, y la manivela queda en una barra fija.

```
┌──────────────────────────────────────┐
│ [ Volver a la rueda ]  Lámina        │
│ Línea 7: guardar(botin);             │  la línea actual, siempre
│ ╭──────────────────────────────────╮ │
│ │ mostrador (pila)                 │ │
│ │ ┌ bandeja de guardar ─────────┐  │ │
│ │ │ maletin [llave]─────────┐   │  │ │
│ │ └─────────────────────────┼───┘  │ │
│ │ ┌ bandeja de main ────────┼───┐  │ │
│ │ │ botin ╳╳╳ Movido        │   │  │ │
│ │ └─────────────────────────┼───┘  │ │
│ │ consigna (montículo)      ▼      │ │
│ │ ┌───┬───┬───┐                    │ │
│ │ │07 │lin│09 │                    │ │
│ │ └───┴───┴───┘                    │ │
│ ╰──────────────────────────────────╯ │
│ La llave de la taquilla 08 pasa de   │
│ botin a maletin.                     │
│ Ver el código completo               │
│ Ver como tabla                       │
│ ╭──────────────────────────────────╮ │
│ │ [ Paso atrás ] [ Paso adelante ] │ │  barra fija de la manivela;
│ │ (i) (i) (i)      Paso 3 de 7     │ │  (i): iconos con nombre: al
│ ╰──────────────────────────────────╯ │  principio, reproducir, al final
└──────────────────────────────────────┘
```

![Lámina «entregar la llave» de noche, paso 3: la llave viaja de botin a maletin](plan/maquetas/capturas/lamina-noche.png)

![La misma lámina de día](plan/maquetas/capturas/lamina-dia.png)

| Paso 5: la taquilla se vacía | Movimiento reducido | Texto al 150 % | Móvil |
|---|---|---|---|
| ![Se retira la bandeja de guardar y la taquilla 08 queda vacía](plan/maquetas/capturas/lamina-paso4-noche.png) | ![Con movimiento reducido, las cosas aparecen en su sitio con el halo fijo](plan/maquetas/capturas/lamina-reducido-dia.png) | ![Con el texto al 150 %, la pantalla pasa a una columna](plan/maquetas/capturas/lamina-texto-150-dia.png) | ![La lámina en un móvil, en composición vertical](plan/maquetas/capturas/movil-lamina-dia.png) |

La maqueta rotula el botón de avanzar como «Girar la manivela»; en el juego es **«Paso adelante»**
(«Girar la manivela» es solo la apertura) [canon K55].

**Interacciones.**

- **Paso a paso manual por defecto.** «Reproducir» avanza solo, con un tiempo por paso de
  máx(2,5 s; 50 ms por carácter de la narración) dividido por la velocidad, para que dé tiempo a
  leer. Se para en el paso con error y en el último. El texto del botón cambia a «Pausar».
- La línea actual lleva la flecha de latón en el margen, el fondo `linea-actual` y
  `aria-current="step"`.
- La lámina muestra el estado **después** de ejecutar la línea actual; lo que cambió en ese paso
  lleva un **halo fijo** (contorno de latón) en los tres niveles de animación [canon K60].
- Enlace en los dos sentidos: el foco o el puntero sobre `botin` en el código ilumina su casillero, y
  al revés.
- «Ver como tabla» (tecla `T`): una fila por paso y una columna por variable, con su estado y la
  narración; es la versión completa sin dibujo.
- «Qué significa cada forma»: dueño, contorno sólido grueso y llave; pase de visita (`&`),
  discontinuo y ojo; pase de obra (`&mut`), doble y llave inglesa; movido, rayado con sello «Movido»
  y gancho vacío; liberado, punteado y taquilla vacía.
- Si se pulsa «Paso adelante» durante una animación, se salta al final de ese paso.
- El sello **Simplificado**, si lo hay, lleva siempre al lado qué deja fuera.

**Estados.** Guion con error: el paso del error muestra la ficha del Escribano en miniatura y la
narración lo dice («Línea 6: aquí el Escribano para el mecanismo: E0382»). Guion que no carga: «La
lámina no se ha podido dibujar. Aquí tienes la explicación paso a paso en texto» y la tabla.

**Movimiento.** Completas: la llave viaja por un camino (320 ms) y la línea actual se desplaza
(160 ms). Reducidas: la llave aparece en su sitio nuevo con el halo, sin desplazamientos. Mínimas:
igual, sin fundidos. En todos los niveles, nada se mueve si la persona no lo pide, salvo con
«Reproducir».

**Narración accesible.** Cada paso tiene una frase (máximo propuesto: 160 caracteres) que se muestra
como subtítulo y se anuncia en la región de anuncios: primero la línea («Línea 7») y luego lo que
pasa. El SVG lleva `role="img"` con `<title>` y `<desc>` del estado completo del paso.

[Detalle: P12 en UX](plan/secciones/ux-pantallas-y-componentes.md#p12-lámina-explicativa-con-manivela)
y [maqueta de la lámina](plan/secciones/maquetas.md#6-lámina-entregar-la-llave-lamina-ownershiphtml).

### 4.7.5 P13 La apertura

**Objetivo.** El único momento orquestado del juego. Lo dispara la persona con «Girar la manivela»
cuando todas las ruedas están alineadas.

| Versión | Cuándo | Dónde ocurre | Duración |
|---|---|---|---|
| Corta | Cajas normales | En la zona B (la puerta de la caja), sin agrandarla | Unos 800 ms: dial al cero, clac, puerta entreabierta |
| Completa | Caja del distrito y cámara del Banco Central | La puerta crece hasta ocupar la pantalla y sigue la secuencia completa | **2,6 s** [canon K59] |
| Solo el resultado | Si se elige en Ajustes, Movimiento, «La apertura» | Sin animación | Al instante |

La versión corta tendrá una **secuencia propia**, hecha a la medida de esos 800 ms [usuario rev. 1.7]. Hasta que
esté, usa los fotogramas 1 a 5 de la completa, que apenas entreabren la puerta (unos 6,6°) [medido en
S6] (5.7.4).

**Guion de la apertura completa.**

```
 0 ms           400 ms           700 ms             1300 ms             2100 ms          2600 ms
 ╭──────────╮   ╭──────────╮     ╭──────────╮       ╭───────╮ ░░░░░      ╭───────╮ ░░░░   Resumen
 │ ═╭───╮═  │   │ ═╭───╮═  │     │  ╭───╮   │       │      ╱│░ luz ░     │ +150  │░░░░   de la caja
 │  │ ● │   │   │  │●╲ │   │     │ ◁│ ● │▷  │       │     ╱ │░ de  ░     │monedas│░░░░   (P14)
 │ ═╰───╯═  │   │ ═╰───╯═  │     │  ╰───╯   │       │    ╱  │░sodio░     │(insig)│░░░░
 │ ◉◉◉◉◉    │   │ cerca cae│     │pestillos │       │puerta │░░░░░░     ╰───────╯
 ╰──────────╯   ╰──────────╯     ╰──────────╯       ╰───────╯
 el botón        tres saltos     uno a uno,          se abre; sello       las monedas cuentan;
 se hunde 1 px   de trinquete    120 ms entre cada   «Conforme»           la insignia se clava
```

![Hoja de contactos de la apertura renderizada en Blender: la caja fuerte se abre y sale la luz de sodio](plan/arte/pruebas/apertura_hoja_contactos.jpg)

La puerta y la luz son **3D pre-renderizado** (24 fotogramas sueltos por tipo de caja, de noche y de
día); el dial y las ruedas son **SVG** encima, para que giren nítidos y respondan al instante. De
noche la luz es de sodio (2200 K y 55 W); de día, el mismo fundido con la luz de una ventana, más
neutra: 3400 K y 45 W en S6. La apruebas o la cambias cuando la veas en pantalla (7.13).

**Interacciones.**

- Al pulsar «Girar la manivela», el foco pasa al botón **«Saltar la animación»**, visible en la
  esquina inferior derecha toda la escena. Cualquier clic, `Espacio`, `Intro` o `Escape` también salta
  al estado final.
- Al terminar (o saltar), se navega a P14 y el foco va a su `h1`.
- La región de anuncios dice una sola vez el resultado: «Caja abierta. Botín: 68 monedas. Insignia
  conseguida: Esta vez sí.». No se anuncian los pasos de la animación.
- Subtítulos de sonido (activados por defecto): «[clac]», «[pestillos]», «[la puerta se abre]»,
  «[monedas]», «[insignia conseguida]».

**Movimiento reducido.** Reducidas: fundido de 200 ms al estado abierto, un solo «clac» y luz cálida
instantánea. Mínimas: cambio directo al estado abierto y al resumen. **Seguridad fotosensible:** la
luz es un fundido único hacia más cálido, sin transiciones opuestas que formen un destello; nada
parpadea. **Móvil:** siempre a pantalla completa, con la misma secuencia y las mismas salidas.

[Detalle: P13 en UX](plan/secciones/ux-pantallas-y-componentes.md#p13-caja-abierta-la-apertura) y
[la apertura en la dirección creativa](plan/secciones/direccion-creativa.md#52-el-momento-orquestado-la-apertura).

---

## 4.8 Resúmenes y final

### 4.8.1 P14 Resumen de la caja

**Objetivo.** Ver qué se ha ganado y qué se ha aprendido, y decidir con calma si seguir: el resumen
es un **punto de parada natural**, con «Siguiente caja» y «Volver al plano» al mismo peso y sin
cuenta atrás.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Caja abierta ────────────────────────────────────────╮                                          │
│ │ El Puerto. Caja fuerte 2 de 4: La aduana del muelle  │                                          │
│ ╰──────────────────────────────────────────────────────╯                                          │
│  Botín de la caja: 68 monedas de 94 posibles                                                     │
│  ├███████████████████████████████████████▒▒▒▒░░┤                                                  │
│   ruedas 62 de 75   alarmas −9   pistas −4   prima +6 (una alarma: +10 %)                         │
│                                                                                                  │
│  Ruedas: 5 de 5. A la primera: 3. Con pista: 1 (estetoscopio). Volvieron: 1.                      │
│  Oficio: +70. Ganzúa fina: faltan 780 para Oído de estetoscopio.                                 │
│                                                                                                  │
│  Llaves que has trabajado                                                                        │
│  (llave) Mover             tallada: 2 de 3 dientes (antes 1)                                     │
│  (llave) Copy y clone      tallada: 1 de 3 dientes. Vuelve mañana con otro código.               │
│                                                                                                  │
│  Insignia nueva   (insignia de hierro) Esta vez sí: alinea una rueda que habías fallado,          │
│                   después de leer su ficha.                                                      │
│                                                                                                  │
│  Lo que te costó: mover un String. Lo repasarás mañana con otro código.                          │
│  (bocadillo) Reme: «La rueda que volvió es la que más se te va a quedar. Palabra de telegrafista.»│
│                                                                                                  │
│  [ Siguiente caja ]   [ Volver al plano ]        Repasar las ruedas de esta caja                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Las cifras del ejemplo siguen la economía del canon (d.6 y d.7) y se recalibrarán con pruebas de
juego: 5 ruedas de caja fuerte a 15 monedas (75), una fallada que volvió al 40 % (6), una con
estetoscopio al 75 % (11), prima del 10 % por una alarma, y 10 de oficio por rueda más 20 por abrir
la caja.

**La placa** dice el tipo de caja con su contador y, detrás, el nombre propio de la caja del campo
`nombre` de `distrito.toml` («Caja fuerte 2 de 4: La aduana del muelle»); el título de la ventana
usa la misma forma **[canon K92]**. Esta es la composición definitiva del resumen: el esquema de 3.2.2
es una muestra de qué medidas nombra.

**Interacciones.** La barra de botín muestra la composición (ganado, perdido por alarmas, perdido por
pistas, prima), no solo el total. «Repasar las ruedas de esta caja» despliega la lista de ruedas con
su resultado y un enlace a la explicación de cada una, para releerla sin volver a jugarla.

**Estados.** Sin insignia nueva, ese bloque no aparece (nunca «Ninguna insignia»). Con rango nuevo,
un bloque «Nuevo rango: Oído de estetoscopio» con el carné. Caja repetida: «Caja repetida: 25 % del
botín, sin prima.» Caja tras «Bajar una marcha»: «Terminada con una marcha menos: las ruedas guiadas
dieron la mitad de botín. Tus llaves se cuentan igual.» Movimiento reducido: el contador de botín
muestra el valor final y la insignia aparece sin destello.

**Móvil.** Una columna con el mismo orden y los botones al final.

### 4.8.2 P15 Resumen del distrito

**Objetivo.** Celebrar el pestillo retirado, cerrar el capítulo y abrir el siguiente.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto terminado ╮                                                                           │
│ ╰─────────────────────╯                                                                           │
│  ╭─ la puerta de la cámara (render) ──────────────────╮   Pestillo 5 retirado                     │
│  │ ▮▮ ▮▮ ▮▮ ▮▮ [▮▮ El Puerto] ▯▯ ▯▯ ▯▯ ▯▯ ▯▯ ...       │   5 de 15 pestillos retirados             │
│  ╰────────────────────────────────────────────────────╯   Para dorarlo, pule las 9 llaves.        │
│                                                           Llevas 2.                              │
│  Llaves del distrito: 7 talladas, 2 pulidas.                                                     │
│  Insignia del distrito (latón): Una llave, un dueño.                                             │
│                                                                                                  │
│  Se abre: El Archivo Municipal (parada 6). Pases de visita y pases de obra.                       │
│                                                                                                  │
│  Para practicar fuera del juego                                                                  │
│  Etapa 07 del repositorio                              [ Abrir la etapa en el taller ]           │
│  Rustlings: ejercicios 06_move_semantics (en inglés)                                              │
│  Libro: 4.1 ¿Qué es el ownership?                                                                 │
│                                                                                                  │
│  [ Ir a El Archivo Municipal ]   [ Volver al plano ]                                              │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

En la web, en lugar de «Abrir la etapa en el taller», aparece la orden `cargo run --example
etapa07_struct_caja` con «Copiar orden» y la nota «Necesitas Rust instalado; en Windows, también las
Build Tools de Visual Studio», enlazada a la guía de instalación (2.11.1).

El pestillo se retira con su clic metálico durante la apertura completa; aquí ya aparece retirado.
En el último distrito, el botón principal pasa a «Ir al Banco Central». No hay «rango del distrito»
[canon K38]; el pestillo dorado ocupa su lugar. El nombre de la insignia del distrito sale del
catálogo de sistemas (§6.2).

**Última parada publicada** [usuario U05]. En el distrito que cierra lo publicado (el Mercado de
Pesos y Medidas en la `v0.1`), la línea «Se abre: …» y el botón «Ir a …» se sustituyen por: «Aquí
termina la primera noche. La Línea 1 sigue hasta la Calle de los Oficios, pero el tranvía todavía no
llega: llegará en una próxima versión.» Botón principal: [Volver al plano]. Se conserva el bloque
«Para practicar fuera del juego». Sin fechas (7.2.6) [canon K109].

### 4.8.3 Resumen del repaso

Es el estado final de P17 (identificador **P17.1**, ruta `/repaso/resumen`; se añade al canon b.8).
Al terminar el trabajito de la noche (P17), un resumen sin apertura:

```
╭ Trabajito terminado ╮
  Has desoxidado 5 de 6 llaves.
  (llave) Mover           pulida (antes, con óxido medio)   próximo repaso: dentro de 16 días
  (llave) Copy y clone    tallada, 3 de 3 dientes           próximo repaso: dentro de 7 días
  (llave) Préstamos       vuelve mañana                     la fallaste; volverá con otro código
  Botín: 63 monedas (8 por rueda y 20 por terminar). Noches trabajadas: 31.
  La próxima: el jueves, 3 llaves.
  [ Seguir el golpe ]   [ Volver al llavero ]
```

**Noches trabajadas** es un total que **nunca baja** [canon K36]: no hay rachas ni días seguidos en
ninguna pantalla.

### 4.8.4 P30 El golpe del siglo (final)

**Secuencia.** Fases 1 a 5 del Banco Central (la cerradura, las pistas, la entrada, la caja, el
chivato) como ruedas de la cámara; la apertura de la cámara con sus 15 pestillos, cada uno con el
nombre de su distrito grabado; la escena del giro (P04, con su confirmación para saltar); la fase 6,
«La caja del siglo no se abre: se escribe» (código real en escritorio con el taller preparado;
montaje e invitación a la versión de escritorio en la web); el epílogo; los créditos, y la portada
en «Noches libres».

**Detalles.** El reto final se puede dejar a medias y retomar desde el plano (el Banco queda como
parada «En curso»). Las dos versiones de la fase 6 dan el **rango 12**, «Llave maestra de Herrumbre»
(o su forma femenina o masculina según el trato) [canon K80]. La insignia «El golpe del siglo» llega
al abrir la cámara, y «La siguiente caja», al escribir y compilar tu propia cerradura en escritorio.
El epílogo muestra el carné de la banda con el rango y, después, una estrella de oficio por cada
3000 puntos por encima de 18 000.

[Detalle: P14, P15 y P30 en UX](plan/secciones/ux-pantallas-y-componentes.md#p14-resumen-de-la-caja)
y [la historia y el final](plan/secciones/sistemas-de-juego.md#51-historia).

---

## 4.9 Consulta y progreso

### 4.9.1 P16 Llavero

**Objetivo.** Ver qué conceptos dominas, cuáles piden repaso y qué falta para pulir cada llave. Es
la puerta del repaso. Tiene ruta propia (`/llavero`) y además es una pestaña del expediente
[canon K67].

**Modelo visual.** Una **llave por concepto** (148 en total), colgada de un **aro por parada**
(16 aros). La **talla** dice cuánto la dominas y el **óxido** dice si toca repasarla: son dos cosas
distintas que se dibujan a la vez [canon K66].

| Estado interno (caja de Leitner) | Llave | Texto que la acompaña |
|---|---|---|
| Sin ningún acierto | **En bruto**: lisa, sin dientes, hierro mate | «En bruto. Aún no la has trabajado.» |
| Cajas 1 a 3 | **Tallada** con 1, 2 o 3 dientes | «Tallada: 2 de 3 dientes. Repaso el jueves.» |
| Caja 4 o 5 sin las condiciones de dominio | Tallada, 3 dientes | «Tallada: 3 de 3 dientes. Para pulirla, acierta con otro tipo de reto otro día.» |
| Dominada, caja 4 | **Pulida**: latón con brillo | «Pulida. Repaso dentro de 16 días.» |
| Dominada, caja 5 | **Consolidada**: pulida y con el grabado del distrito | «Consolidada. Repaso dentro de 35 días.» |
| Estuvo pulida alguna vez | Estrellita grabada en la cabeza (no se pierde nunca) | «Esta llave estuvo pulida el 3 de enero.» |

| Óxido | Cuándo | Dibujo | Texto |
|---|---|---|---|
| Ninguno | Al día; si toca hoy, etiqueta «Toca hoy» | Limpia | (nada) |
| Leve | Retraso de 1 día hasta el intervalo de su caja | Puntitos en la punta | «Empieza a oxidarse: tocaba hace 2 días.» |
| Medio | Retraso de hasta el doble del intervalo | Manchas | «Oxidada: tocaba hace 9 días.» |
| Fuerte | Más del doble del intervalo; los dientes siguen viéndose | Manchas grandes | «Muy oxidada: tocaba hace 40 días. Un repaso la deja como nueva.» |

El óxido usa el color decorativo herrumbre **más una textura granulada y el texto**: nunca depende
solo del color. **El óxido nunca baja nada**: ni la talla, ni monedas, ni oficio, ni rango.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Llavero ╮                                                           [ Volver a la portada ]     │
│ ╰─────────╯                                                                                       │
│  21 llaves pulidas de 148. 3 piden repaso: unos 4 minutos.                [ Repasar ahora ]       │
│  Mostrar (•Todas )( Piden repaso )( Por pulir )( En bruto )                Ver como tabla         │
│  ╭─ aro 1: Barrio de los Casilleros. 7 pulidas de 9 ─────────────╮ ╭─ Copy y clone ────────────╮ │
│  │ (llave) let           (llave) mut          (llave) const      │ │ Parada 5, El Puerto       │ │
│  │ pulida                pulida ★             tallada, 3 de 3    │ │ La fotocopia y el         │ │
│  │ (llave) shadowing                                             │ │ duplicado. En Rust: Copy  │ │
│  │ empieza a oxidarse                                            │ │ y clone().                │ │
│  ╰───────────────────────────────────────────────────────────────╯ │ Tallada: 2 de 3 dientes.  │ │
│  ╭─ aro 5: El Puerto. 0 pulidas de 9 ────────────────────────────╮ │ Oxidada: tocaba hace 9    │ │
│  │ (llave) Dueño único   (llave) Mover     (llave) Copy y clone ◀ │ │ días.                     │ │
│  │ tallada, 2 de 3       tallada, 1 de 3   oxidada                │ │ Aciertos limpios en 1 tipo│ │
│  │ (llave) Liberar (drop)                                        │ │ de reto y en 2 días.      │ │
│  │ en bruto                                                      │ │ Ojo: dos veces supusiste  │ │
│  ╰───────────────────────────────────────────────────────────────╯ │ que un String se copia.   │ │
│  ┆ aros 6 a 15 (las paradas cerradas muestran sus llaves en bruto) │ Historial: 12 dic, acierto│ │
│                                                                   │ limpio en ¿Compila?; 15   │ │
│                                                                   │ dic, fallo y variante.    │ │
│                                                                   │ [ Repasar esta llave ]    │ │
│                                                                   │ Practicar una llave       │ │
│                                                                   │ Ver el apunte del Cuaderno│ │
│                                                                   ╰───────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Aros plegables (el de la parada actual, abierto); tocar una llave abre su detalle a
pantalla completa; «Repasar ahora», fijo abajo, si hay llaves que piden repaso.

**Interacciones.** Cada aro es una sección con encabezado; cada llave, un botón con nombre completo
(«Copy y clone: tallada, 2 de 3 dientes, oxidada»). Flechas para moverse entre las llaves de un aro;
`T` o «Ver como tabla» muestra concepto, parada, talla, óxido, próximo repaso y aciertos limpios por
tipo de reto. «Repasar esta llave» lanza el repaso filtrado a esa llave.

**Estados.** Al empezar, las 148 llaves están en bruto: «Tus llaves están todavía en bruto. Cada
concepto que practiques irá tallando la suya.» [Ir a la Estación del Norte]. Sin llaves pendientes: «Todas
tus llaves brillan», sin botón de repaso. Todas pulidas: «Llavero completo». Las llaves **no se
balancean nunca**; al pulir una, un único destello del metal (solo con animaciones completas).

[Detalle: P16 en UX](plan/secciones/ux-pantallas-y-componentes.md#p16-llavero-dominio-y-repaso-espaciado)
y [dominio y llavero](plan/secciones/sistemas-de-juego.md#47-dominio-por-concepto-y-el-llavero).

### 4.9.2 P17 El trabajito de la noche

**Objetivo.** Un repaso corto y mezclado (hasta 10 ruedas, de 8 a 12 minutos) que desoxida llaves.
Por defecto entran **8 llaves** (ajustable de 4 a 15) y hasta 2 ruedas nuevas de la parada en curso.

Es la cerradura (P08) con estas diferencias: la placa dice «El trabajito de la noche» y «Rueda 3 de
10»; en lugar de las ruedas, la **tira de llaves que se repasan**, con la actual marcada; el
**cuaderno está cerrado** (practicar el recuerdo), deshabilitado con su motivo visible; **sin
alarmas**; no hay apertura, sino el resumen de 4.8.3. Si vencen más llaves que el límite: «Hoy, 8
llaves. Las otras 6 esperan sin prisa.» Desde una parada o una llave, «Repasar aquí» filtra el
repaso (`/repaso?parada=5`).

**Noche libre** (sin pendientes): «Todas tus llaves brillan. Vuelve mañana o sigue el golpe.»
[Seguir el golpe] y, sin insistir, «Practicar una llave». Las palabras del repaso nunca culpan: se
dice «6 llaves piden repaso. Unos 7 minutos.», nunca «¡No dejes que se oxide!» ni «Has olvidado...».

### 4.9.3 P18 Insignias (el estuche)

**Objetivo.** Ver las insignias conseguidas y qué hace falta para las demás. En la interfaz se
llaman **insignias** y viven en el **estuche**, nunca «logros» ni «vitrina» [canon K16].

**Catálogo.** 118 insignias en la 1.0 (12 en el MVP y 40 en la alfa). Con el contrarreloj apagado
se ven **116 en escritorio y 109 en la web** (7 son solo de escritorio). Cada insignia es de un
**metal**, que dice su papel: **hierro** (primeros pasos y hábitos comunes), **latón** (distritos y
hábitos sostenidos), **plata** (maestría) y **pan de oro** (secretas y las dos del final). **Nunca se
muestra un porcentaje de jugadores** que la tienen: el juego no te compara con otras personas, y los
datos de uso, que solo comparte quien quiere [usuario U04], no representan a todos; un porcentaje
sacado de ellos engañaría [canon K47, K112]. La forma depende de la categoría: escudo (distritos), círculo
(hábitos, maestría, perseverancia, exploración, curiosidad y coleccionismo) y rombo (secretas).

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Insignias ╮  9 de 116 en el estuche        Mostrar (•Todas )( Conseguidas )( Por conseguir )    │
│ ╰───────────╯  ○ Hierro 5  ◎ Latón 3  ✺ Plata 1  ✪ Pan de oro 0          [ Volver a la portada ]  │
│  ╭─ estuche de terciopelo verde (filete de pan de oro) ─────────────────╮ ╭─ Manos limpias ─────╮ │
│  │ Del golpe                                                            │ │ (insignia grande)   │ │
│  │  (escudo)Ya eres  (escudo)Lacre   (hueco)Ojo de    (hueco) ...       │ │ Plata. Maestría.    │ │
│  │  de la banda      y bisagra       tasador                            │ │ Abre una caja sin   │ │
│  │  latón            latón           por conseguir                      │ │ pedir ninguna pista.│ │
│  │ De oficio                                                            │ │ Conseguida en El    │ │
│  │  (círculo)Esta    (círculo)Una    (hueco)Todavía   ...               │ │ Puerto, el 14 de    │ │
│  │  vez sí, hierro   ficha, no...    por conseguir                      │ │ diciembre de 2026.  │ │
│  │ Maestría   ...    Perseverancia   ...                                │ │ «Ni estetoscopio ni │ │
│  │ Secretos                                                             │ │ chuleta.»           │ │
│  │  (rombo ?) Insignia secreta: sigue jugando                           │ │                     │ │
│  ╰──────────────────────────────────────────────────────────────────────╯ ╰─────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Estados de una insignia.** **Conseguida**: insignia de solapa esmaltada (estilo *cloisonné*: aro de
metal, campo de esmalte, emblema grabado y un único brillo), con fecha y lugar. **Nueva**: sello
pequeño «Nueva» hasta que se ve su detalle. **Por conseguir**: hueco hundido en el terciopelo con la
silueta y la condición escrita, sin sorpresas; si se puede contar, una barra pequeña con «6 de 10» y,
en la ficha, «Llevas 6 de 10 mensajes. Te faltan 4.». **Secreta**: hueco con «?» y «Insignia secreta:
sigue jugando»; tras el final, una pista de una línea.

**Por qué el terciopelo es oscuro también de día.** El estuche es un objeto, como la placa de latón:
de día se ve como un joyero oscuro sobre la mesa celadón, y el texto de dentro usa marfil con
contraste comprobado (8,62:1 de día y 11,60:1 de noche).

**Móvil.** Rejilla de 3 columnas (insignias de 96 px); el detalle se abre como hoja inferior.
**Accesibilidad.** El estuche es una lista de botones (no una rejilla ARIA); cada insignia anuncia
nombre, metal, estado y condición: «Manos limpias, plata, conseguida» o «Ojo de tasador, latón, por
conseguir: termina el Mercado de Pesos y Medidas». El metal va siempre escrito. **Estado vacío:**
«Aún no tienes insignias. La primera se gana al abrir tu primera caja en la Estación del Norte.»
[Ir a la Estación del Norte].

**El aviso al conseguirla** no interrumpe la rueda: es un aviso breve (4.12.4) con «Ver insignia»; la
ceremonia (la insignia que se clava en el terciopelo) ocurre en la apertura y en el resumen.

| De noche | De día, con una a medias |
|---|---|
| ![El estuche de noche: terciopelo verde, insignias esmaltadas y huecos con silueta](plan/maquetas/capturas/logros-noche.png) | ![El estuche de día: el terciopelo sigue oscuro porque es un objeto](plan/maquetas/capturas/logros-dia.png) |

La maqueta usa un catálogo provisional de 33 insignias, rareza descrita como «común» y «la más rara»
y nombres de distrito que el canon sustituye por los de sistemas (§6). El juego usa el catálogo de
118 y describe cada metal por su papel [canon K47 y K48].

[Detalle: P18 en UX](plan/secciones/ux-pantallas-y-componentes.md#p18-insignias-vitrina),
[catálogo de insignias](plan/secciones/sistemas-de-juego.md#6-catálogo-de-logros-insignias) y
[maqueta del estuche](plan/secciones/maquetas.md#7-insignias-logroshtml).

### 4.9.4 P19 Expediente

**Objetivo.** Saber cómo vas y qué hacer para mejorar, sin compararte con nadie. Cuatro pestañas:
**Resumen**, **Llavero**, **Insignias** y **Diario** (las del medio son P16 y P18).

**Forma.** Un expediente de la Jefatura: renglones con su cifra escrita, una barra cuando ayuda y
**una acción sugerida** cuando algo va flojo. Nada de mosaico de cifras grandes con iconos.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Tu expediente ╮  (•Resumen )( Llavero )( Insignias )( Diario )            [ Volver a la portada ]│
│ ╰───────────────╯                                                                                 │
│  Gato. «Con el favor del Escribano»               Rango: Ganzúa fina                              │
│                                            Oficio 3150  ├██████▒▒▒▒▒▒▒▒┤  faltan 850 para         │
│                                                         Oído de estetoscopio                      │
│  Llaves pulidas        21 de 58 abiertas (148 en todo el juego)   ├██████▒▒▒▒▒▒▒▒▒▒┤              │
│  Pestillos             4 de 15                ▮▮▮▮▯▯▯▯▯▯▯▯▯▯▯                                     │
│  Avance del golpe      31 % de las ruedas obligatorias                                            │
│  Golpes del día        23           Noches trabajadas   31                                        │
│                                                                                                  │
│  Acierto al primer intento (últimos 30 días)                                                     │
│   1 Casilleros         82 %   ├████████████████▌   ┤                                             │
│   2 Mercado            74 %   ├██████████████▊     ┤                                             │
│   5 El Puerto          63 %   ├████████████▌       ┤   Te está costando.  Repasar El Puerto       │
│  Pistas                estetoscopio en el 18 % de las ruedas, rayos X en el 6 %, chuleta en el 2 % │
│  Lo que recuerdas tras una semana   81 % (hace un mes, 72 %)                                      │
│  ¿Sabes lo que sabes?  Con «Lo sé» aciertas el 91 %. Con «Lo dudo», el 58 %.                       │
│  Ideas a revisar       «Un String se copia al asignarlo» (2 veces)   Ver el reto de contraste     │
│  Lectura de errores    9 fichas leídas, 14 errores arreglados sin pistas                          │
│  Ajuste de las cerraduras   normales                                                              │
│  Código real (escritorio)   2 cajas del distrito escritas y compiladas                            │
│  Tiempo de juego       14 h 20 min                                                                │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Diario** (`/expediente/diario`): solo aparecen **los días jugados**, sin calendario ni mapa de
calor que marquen los huecos.

```
┌─ Diario ───────────────────────────────────────────────── [ Diciembre de 2026 ▾ ] ─┐
│  Martes 15     52 min   El Puerto: 2 cajas. Repaso: 6 llaves (2 desoxidadas).        │
│                         Llaves talladas: 3. Insignia: Esta vez sí.   [ Ver el día ]  │
│  Domingo 13    18 min   Golpe del día (sello 12). Repaso: 4 llaves.                  │
│  Sábado 12     1 h 5    Cocheras del Tranvía terminadas. Pestillo 4 retirado.        │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

**Reglas de presentación.** Cada cifra con su texto; barras horizontales en latón sobre un raíl
grabado, con el valor escrito al final y sin verde y rojo para «bien» o «mal»; con menos de 10 casos,
«3 de 7» y no porcentajes; las tendencias se escriben («hace un mes, 72 %»); ninguna clasificación
contra otras personas; ninguna racha. **Móvil:** los renglones se apilan (etiqueta, cifra y barra
debajo; la acción, en su línea). **Vacío:** «Tu expediente está en blanco. Se rellena solo mientras
juegas.» [Seguir el golpe]. Con pocos datos: «Juega 3 cajas más para ver tendencias».

[Detalle: P19 en UX](plan/secciones/ux-pantallas-y-componentes.md#p19-expediente-estadísticas-y-progreso-global)
y [el expediente en sistemas](plan/secciones/sistemas-de-juego.md#72-el-expediente).

### 4.9.5 P20 Cuaderno

**Objetivo.** Consultar lo aprendido. Pestañas: **Apuntes** (uno por concepto practicado, con su
ejemplo y las ideas que se resistieron), **Glosario** (unos 120 términos: el real, el del juego, la
definición de una línea, el término en inglés y el enlace al Libro), **Láminas** (las ya vistas,
reproducibles, con lo que la metáfora **no** dice), **Artículos del Escribano** (cada código de error
con su explicación, un ejemplo y cuántas veces lo has visto), **Ideas a revisar** y **Sellos** (el
álbum del golpe del día).

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Cuaderno ╮ ( Apuntes )(•Glosario )( Láminas )( Artículos del Escribano )( Ideas )( Sellos )     │
│ ╰──────────╯  Buscar en el cuaderno ╭──────────────────────────╮                     [ Volver ]   │
│                                     │ préstamo                 │                                  │
│                                     ╰──────────────────────────╯                                  │
│  ╭ términos ──────────────────╮  ╭─ préstamo, referencia ───────────────────────────────────────╮ │
│  │ A  B  C  D  E  ...         │  │ En inglés: borrow, reference.                                │ │
│  │ préstamo, referencia     ◀ │  │ En el juego: el pase de visita (&) y el pase de obra (&mut). │ │
│  │ prueba                     │  │ Usar un valor sin quedártelo.                                │ │
│  │ pila                       │  │ let mirada = &botin;   // pase de visita                     │ │
│  │ ...                        │  │ Lo que la metáfora no dice: mientras haya pases de visita en │ │
│  ╰────────────────────────────╯  │ uso, nadie puede modificar ni mover el valor, ni el dueño.   │ │
│                                  │ Ver la lámina   Leer en el Libro: 4.2 Referencias y préstamos│ │
│                                  ╰──────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Dentro de una caja**, el cuaderno se abre como panel lateral sobre la zona B (nunca sobre el
código), con la misma búsqueda; en el repaso está cerrado. **Búsqueda:** en todas las pestañas a la
vez, sin distinguir tildes ni mayúsculas («prestamo» encuentra «préstamo»); sin resultados: «No hay
nada con "prestamos" en tu cuaderno. Prueba con otra palabra o mira el glosario completo.» La tecla
`/` lleva el foco a la búsqueda. **Móvil:** pestañas desplazables con el botón «Más pestañas»; lista
y detalle a pantalla completa con «Volver a la lista». **Vacío:** «Tu cuaderno está en blanco. Cada
concepto que aprendas se apuntará aquí solo, con su ejemplo.» Los artículos aún no vistos se pueden
leer, marcados como «Todavía no te lo has encontrado».

[Detalle: P20 en UX](plan/secciones/ux-pantallas-y-componentes.md#p20-cuaderno-apuntes-glosario-láminas-y-artículos-del-escribano).

---

## 4.10 La trastienda, el mercado y los modos extra

### 4.10.1 P35 La trastienda [ficha nueva]

**Objetivo.** La base del Jefe, en la Relojería La Puntual: el sitio donde se cambia el aspecto, se
ven los trofeos y se entra a los modos que no son la historia.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La trastienda ╮                                         Monedas 540   [ Volver a la portada ]   │
│ ╰───────────────╯                                                                                 │
│  ( Mi aspecto )( El dial )( El estuche )( El Cuaderno )( Trofeos )                                │
│   ╭ retrato ╮   Pañuelo   (•) Latón  ( ) Estampado de tranvías  ( ) Fileteado                     │
│   │  ▒▒▒▒▒  │   Marco     ( ) Ninguno   (•) Latón cepillado                                       │
│   │ ▒▒  ▒▒  │   Título    [ Con el favor del Escribano ▾ ]                                        │
│   ╰─────────╯   Placa     [ Aprendiz de Ferrán y Cía. ▾ ]                                         │
│                 Vista previa: noche    Ver de día                                                │
│                                                                                                  │
│  Para practicar y jugar                                                                          │
│   La mesa de trabajo: practica una llave sin alarmas ni botín      [ Practicar una llave ]       │
│   Láminas del Cuaderno: vuelve a ver cualquier lámina              Ver las láminas               │
│   La máquina del Tuerto: una noche con las reglas del juego de terminal   Jugar en la máquina    │
│   La ronda del sereno (si la has activado)                         [ Empezar una ronda ]         │
│   El taller (escritorio): escribe y compila tu código              Ir al taller                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Reglas que se ven.** Los cosméticos son **solo piel**: nunca cambian la dificultad, la información
ni la legibilidad, y nunca tocan el código ni los colores con significado (sintaxis, estados de la
memoria, éxito y error, foco). El dial cambia el esmalte de su anillo; la esfera, la aguja y los
números no cambian. **Con contraste alto o colores para daltonismo**, los cosméticos de color se
sustituyen por su versión accesible y la trastienda lo avisa («Con contraste alto, el dial usa su
esmalte de alto contraste»). Todo se ve en vivo en los dos modos de color antes de equiparlo y se
quita cuando se quiera. **Trofeos:** uno por distrito y el del Banco, en la estantería. **En la
web**, la fila del taller lleva un candado y el texto: «El taller compila tu código en tu ordenador.
Está en la versión de escritorio. Mientras tanto, cada reto tiene "Abrir en el Playground
oficial".»

[Detalle: la trastienda en sistemas](plan/secciones/sistemas-de-juego.md#85-la-trastienda).

### 4.10.2 P34 El mercado del Tuerto [ficha nueva]

**Objetivo.** Gastar botín en caprichos que se ven, sin que nada que enseñe cueste dinero. Se entra
desde el plano («El mercado del Tuerto») y desde la trastienda.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El mercado del Tuerto ╮                                      Monedas 540   [ Volver al plano ]  │
│ ╰───────────────────────╯                                                                         │
│  (retrato) El Tuerto: «Psst. Género fino. Las pistas te las cobro en la caja; aquí, solo          │
│  caprichos.»                                                                                      │
│  ( Esmaltes del dial )( Placas )( Marcos )( Pañuelos )( Sonidos )( Ferro )( Terciopelos )         │
│  ( Esmaltes de la interfaz )( Obras de Herrumbre )                                                │
│                                                                                                  │
│   ╭──────╮ Granate           250   Es tuyo                                                       │
│   │ dial │ Azul telégrafo    300   [ Probar ]  [ Comprar el esmalte ]                            │
│   ╰──────╯ Cobalto           450   [ Probar ]  [ Comprar el esmalte ]                            │
│            Burdeos           450   [ Probar ]  [ Comprar el esmalte ]                            │
│            Ámbar de sodio    650   [ Probar ]  Te faltan 110                                     │
│            Herrumbre noble         Se gana con la insignia «Lija fina»                           │
│                                                                                                  │
│  Vista previa: modo noche   Ver de día                                                           │
│  Silenciadores en el bolsillo: 1 de 3                  [ Comprar un silenciador por 30 ]         │
│  Aquí no se vende nada que enseñe: ni pistas, ni láminas, ni distritos, ni llaves.               │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Reglas que la interfaz hace visibles.**

- **Precios fijos** y un catálogo que crece con la historia (la placa «Fundiciones del Puerto»
  aparece al llegar al Puerto). Nada desaparece y nada es «solo hoy». **Nada al azar**: ni sobres ni
  cajas sorpresa.
- **Probar antes de comprar:** vista previa en vivo sobre el dial y la placa reales, en el modo de
  color actual y con «Ver de día» o «Ver de noche».
- **Confirmación** (activada por defecto en Ajustes, Juego): «¿Comprar el esmalte Cobalto por 450
  monedas? Te quedarán 90.» [Comprar el esmalte] [Seguir mirando].
- **Deshacer:** mientras no se salga del mercado, «Devolver al Tuerto» recupera todo el precio.
- **Si no llega:** «Aquí no se fía, colega.» y, debajo, en registro de interfaz: «Te faltan 110
  monedas. Un golpe del día da unas 90.»
- **Esmaltes de la interfaz** (temas alternativos): «Azul telégrafo» (noche) y «Gris acero» (día);
  cambian solo las tres superficies de fondo y tienen el contraste verificado (4.14).
- **Obras de Herrumbre:** 17 mejoras que se ven en la vista Ciudad (la marquesina de la Estación, el
  faro del muelle, la vidriera del Banco...), de 200 a 1000 monedas.

[Detalle: el mercado en sistemas](plan/secciones/sistemas-de-juego.md#310-el-mercado-de-el-tuerto)
y [cosméticos](plan/secciones/sistemas-de-juego.md#8-recompensas-cosméticas).

### 4.10.3 P36 La máquina del Tuerto [ficha nueva]

**Objetivo.** Homenaje al juego de terminal original: una noche con sus reglas. Se entra desde el
mercado y la trastienda, desde la parada 0.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La máquina del Tuerto ╮       Caja 2 de 5   Monedas de la máquina 60   Alarmas ● ○              │
│ ╰───────────────────────╯                                    [ Volver a la trastienda ]           │
│  ╭─ pantalla de la máquina (pizarra, Recursive) ──────────────────────────────────────────────╮  │
│  │  Intento 3:  4 7 1 9        # ~ . .                                                        │  │
│  │  # cifra en su sitio   ~ cifra que está, pero en otro sitio   . cifra que no está          │  │
│  ╰────────────────────────────────────────────────────────────────────────────────────────────╯  │
│  Tu combinación  ╭────────╮   [ Probar combinación ]                                              │
│                  ╰────────╯   Estetoscopio (40): revela una cifra   Silenciador (30): +3 intentos │
│  Esta máquina tiene su propio monedero: lo que ganes aquí se queda aquí.                          │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Reglas.** 5 cajas, 60 monedas iniciales, estetoscopio a 40 (revela una cifra), silenciador a 30
(+3 intentos), 2 alarmas y te pillan (la policía se queda la mitad de las monedas de la máquina).
**Dentro de la máquina**, «estetoscopio» y «silenciador» conservan su sentido original (canon b.7).
Monedero y expediente propios, con los 4 rangos del juego original; **no da botín** al juego
principal. Al lado, «El clásico en la terminal»: en la web, el enlace «Jugar al modo clásico
(terminal)», que abre `https://revientacajas-terminal.joseardiles.online` en otra pestaña [usuario
U05]; en
escritorio, un panel con la orden `cargo run` para la carpeta del repositorio y «Copiar orden».
La primera caja del prólogo, la **taquilla de la estación**, usa esta misma interfaz.

[Detalle: modo clásico](plan/secciones/sistemas-de-juego.md#57-modo-clásico).

### 4.10.4 P33 Versión de escritorio (solo web) [ficha nueva]

**Objetivo.** Explicar sin presión qué añade la versión de Windows y cómo llevarse la partida.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Versión de escritorio ╮                                            [ Volver a la portada ]      │
│ ╰───────────────────────╯                                                                         │
│  En la web no se compila código. En la versión de escritorio, sí: usa el Rust de tu equipo.       │
│                                                                                                  │
│  Qué añade                                                                                       │
│   El taller: escribe y compila tu propio código, con el Escribano leyendo errores reales.         │
│   Las cajas del distrito y el reto final escritos de verdad, con pruebas.                        │
│   Los encargos de las etapas del repositorio.                                                    │
│   Funciona sin conexión desde que se instala.                                                    │
│                                                                                                  │
│  Para Windows 10 y 11. Ocupa como mucho 60 MB.                                                    │
│  [ Descargar para Windows ]                                                                      │
│  Windows puede avisar de que el programa no es conocido: así se instala igualmente.               │
│                                                                                                  │
│  Llévate tu partida: en Ajustes, Tus datos, «Exportar progreso»; luego, en escritorio,            │
│  «Importar progreso».                                                                            │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

El aviso de SmartScreen depende de la firma del instalador [usuario U11]. El botón de descarga dice
el nombre y el tamaño del archivo en su nombre accesible.

### 4.10.5 P25 Taller (solo escritorio)

**Preparar el taller** (`/taller/preparar`):

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Preparar el taller ╮                                              [ Volver a la portada ]       │
│ ╰────────────────────╯                                                                            │
│  Para escribir y compilar tu propio código, el taller usa el Rust de este equipo.                 │
│                                                                                                  │
│  ✓ Rust encontrado: rustc 1.100.0                                                                │
│  ! Falta una pieza: el destino wasm32-wasip1 (permite ejecutar tu programa aislado, sin acceso    │
│    a tus archivos ni a internet).                                                                 │
│                                                                                                  │
│  [ Preparar el taller ]   Ejecutará: rustup target add wasm32-wasip1   [ Copiar orden ]            │
│  ╭─ salida (aparece al preparar) ──────────────────────────────────────────────────────────────╮ │
│  │ info: downloading component 'rust-std' for 'wasm32-wasip1'                                  │ │
│  │ info: installing component 'rust-std' for 'wasm32-wasip1'                                  │ │
│  ╰─────────────────────────────────────────────────────────────────────────────────────────────╯ │
│  ✓ Taller listo.  [ Ir al taller ]                                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Estados.** Sin Rust: «No encontramos Rust en este equipo. Para compilar hace falta instalarlo con
rustup. Sigue estos 4 pasos y vuelve aquí: tu código se queda guardado.», con los pasos numerados,
el enlace a rustup.rs y [Comprobar otra vez]. Rust anterior a 1.85: «Tu Rust es la versión 1.79. El
taller necesita la 1.85 o posterior.» y la orden `rustup update` para copiar. Si la preparación
falla, la salida queda visible con el error y el siguiente paso. «Preparar el taller» **siempre pide
confirmación** antes de ejecutar nada (P27-7).

**Taller libre** (`/taller`): la lista de las 14 etapas de `examples/` con sus encargos (T14) y un
editor de práctica sin reto. Por etapa: «Ejecutar la etapa», «Pasar las pruebas» (etapas 11 a 14),
«Abrir en mi editor» y «Restaurar el original» (con confirmación). La terminal integrada es de solo
lectura y anuncia solo el resumen al terminar («La etapa terminó sin errores» o «La etapa no
compila: 1 error»), no cada línea. **Indicador en el HUD:** piloto verde circular «Taller listo»,
piloto ámbar con reloj «Compilando» (un estado ocupado, no un aviso) y octógono rojo «Taller sin
preparar».

[Detalle: P25 en UX](plan/secciones/ux-pantallas-y-componentes.md#p25-taller-solo-escritorio).

---

## 4.11 Ajustes, datos y pantallas del sistema

### 4.11.1 P22 Ajustes

**Objetivo.** Ajustar presentación, sonido, juego y datos viendo el efecto al momento. **Diez
secciones** [canon K65]: Aspecto, Lectura, Movimiento, Sonido, Juego, Tu perfil, Accesibilidad, Tus
datos, Taller (solo escritorio) e Información.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Ajustes ╮                                                          [ Volver a la portada ]      │
│ ╰─────────╯                                                                                       │
│  ╭ secciones ─────────╮  ╭─ Lectura ───────────────────────────────────────────────────────────╮ │
│  │ Aspecto            │  │ Tamaño del texto       ├────────●──────────────┤ 125 %              │ │
│  │ Lectura          ◀ │  │                        Afecta a todo el texto y al código.          │ │
│  │ Movimiento         │  │ Fuente                 (•) Archivo, la del juego                    │ │
│  │ Sonido             │  │                        ( ) Atkinson Hyperlegible Next, para leer    │ │
│  │ Juego              │  │                            mejor (distingue l, I y 1)               │ │
│  │ Tu perfil          │  │ Espaciado del texto    (•) Normal   ( ) Amplio                      │ │
│  │ Accesibilidad      │  │ Lectura fácil          [ ] No   Textos más cortos y directos        │ │
│  │ Tus datos          │  │ Líneas largas de código (•) Ajustar en pantallas estrechas          │ │
│  │ Taller             │  │                         ( ) Ajustar siempre  ( ) No ajustar nunca   │ │
│  │ Información        │  │ Mostrar términos en inglés  [x] Sí   préstamo (borrow)              │ │
│  ╰────────────────────╯  │ ╭─ muestra en vivo ───────────────────────────────────────────────╮ │ │
│                          │ │ «Mover (en Rust, move) es entregar la llave.»                    │ │ │
│                          │ │ 1  let maleta = botin;                                           │ │ │
│                          │ ╰─────────────────────────────────────────────────────────────────╯ │ │
│                          │                                     Restablecer esta sección        │ │
│                          ╰─────────────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Qué hay en cada sección** (valores por defecto en negrita; el catálogo completo, con cada valor, su efecto y dónde se
guarda, está en [3.12](#312-catálogo-completo-de-ajustes); la lista canónica, en el canon, d.14):

| Sección | Ajustes |
|---|---|
| Aspecto | Modo de color (**Como el sistema**, Según la hora, Noche, Día; con «Según la hora», el día empieza a las **8:00** y la noche a las **20:00**); esmalte de la interfaz (**De serie**, Azul telégrafo, Gris acero); contraste alto (**Como el sistema**, Sí, No); colores para daltonismo (**No**, Rojo y verde, Azul y amarillo cuando su paleta esté verificada); fondos ilustrados (**Completos**, Sencillos); texturas (**Sí**, No) |
| Lectura | Tamaño del texto (90, **100**, 110, 125, 150, 175 y 200 %); tamaño del código (**como el texto**, un paso más, un paso menos); fuente (**Archivo**, Atkinson Hyperlegible Next); espaciado (**Normal**, Amplio); lectura fácil (**No**); ancho de los párrafos (**Estrecho, 64 caracteres**, Amplio, 80); líneas largas de código; términos en inglés (**Sí**); cómo aparece el texto (**Entero**, letra a letra); avance de los diálogos (**Manual**, Automático); duración de los avisos (**Normal**, Larga, Hasta que los cierre) |
| Movimiento | Animaciones (**Como el sistema**, Completas, Reducidas, Mínimas); la apertura (**Completa en las cajas del distrito**, Siempre corta, Solo el resultado); láminas (**Paso a paso**, Avanzan solas) y su velocidad (0,5× a 2×, **1×**); profundidad en los fondos, Ferro camina y pilotos que laten (**Sí**; No con Reducidas en fondos y pilotos) |
| Sonido | Volúmenes general, música, ambiente, efectos e interfaz (**80, 60, 50, 80 y 60**); subtítulos de sonido (**Sí**); música que crece con las ruedas (**Sí**); bajar la música al leer (**Sí**, −8 dB); audio en mono (**No**); modo calma (**No**); silenciar al cambiar de ventana (**Sí**); alarma de la caja del distrito (**Timbre**, Campanilla suave, Solo visual) |
| Juego | Dificultad (Aprendiz, **Oficial**, Maestro); ajustar las cerraduras a mi ritmo (**Sí**); ofrecer pista (según la dificultad); preguntas del porqué (**Automáticas**, Siempre, Solo en conceptos nuevos); preguntar mi seguridad (**Sí**); ver el mecanismo mientras pienso (**según la dificultad**); mezclar ruedas de paradas anteriores (**Sí**); llaves por repaso (**8**, de 4 a 15) e incluir 2 ruedas nuevas (**Sí**); el día de juego empieza a las (**4:00**); avisar en la portada de las llaves que piden repaso (**Sí**); mostrar el contrarreloj (**No**) y su tiempo (**×1,5**); mostrar el código de error (**Sí**); mensaje original de `rustc` (**Plegado**, Desplegado, Al lado de la traducción); Ver cómo está hecho (**No**); consejos de Ferro (**Sí**); confirmar al salir de una caja (**No**); confirmar las compras (**Sí**); sugerir una pausa (**a los 60 minutos**); recordatorio de repaso en escritorio (**Desactivado**) [usuario U17] |
| Tu perfil | Alias (1 a 20 caracteres, **Gato**); cómo te nombra el juego (**Neutra**, Femenino, Masculino); silueta (**1** de 3); pañuelo (**Latón**); título (**Ninguno**) |
| Accesibilidad | Reúne los ajustes de otras secciones más usados para accesibilidad (son los mismos controles, no copias) y añade: foco más visible (**No**); tamaño de las zonas que se pulsan (**44 px**, 56 px); atajos de una tecla (**Activados**) y cambiar los atajos; zoom de la ventana con Ctrl en escritorio (**Sí**); anunciar la narración de las láminas (**Sí**); ver las láminas como tabla (**No**); barra de teclas de Rust y huecos con fichas en vez de escribir (**Automática**, en pantallas táctiles); consejos para lector de pantalla (**No**) |
| Tus datos | Exportar progreso, importar progreso, copias automáticas, partidas (hasta 6), pedir al navegador que guarde, borrar mi progreso, partidas borradas (30 días), estado del guardado y exportar diario de sesión; si la compilación los trae, compartir datos de uso (**No**, por partida) y lo que se ha enviado (P38) [usuario U04] |
| Taller | Estado del taller, Preparar el taller, comprobar mientras escribo (**Sí**), autocompletado en el editor (**No**: escribir cada palabra ayuda a recordarla) y abrir en mi editor |
| Información | Versión, créditos (con «Esta versión» hasta la 1.0), licencias, privacidad (P37), buscar actualizaciones (escritorio), informar de un problema y «Cómo está hecho» |

«Ver cómo está hecho» (desactivado por defecto) añade al resultado de cada rueda un enlace que enseña
la **función real del núcleo en Rust que evaluó tu respuesta**, con enlace al archivo en GitHub.

**Los datos de uso en Tus datos** [usuario U04]. «Compartir datos de uso» es un interruptor de
baquelita (CMP-20), por partida y **apagado por defecto**, con la ayuda «Qué ruedas aciertas o
fallas, cuánto tardas y qué pistas pides, sin tu nombre. Nunca tu alias ni lo que escribes. Desde
los 16 años.» y, debajo, los enlaces «Ver lo que se ha enviado» (P38) y «Privacidad» (P37).
Encenderlo sin haber visto la pregunta abre la misma pregunta en un diálogo; apagarlo no pide
confirmación. En Información, Privacidad dice: «Sin cuentas. Tu partida se guarda solo en este
equipo. Los datos de uso solo se comparten si tú lo eliges (ahora: No).» [Leer la política de
privacidad] **[canon K110]**. El detalle, en 4.11.8.

**Interacciones.**

- **Sin botón Guardar**: cada cambio se aplica y se guarda al momento. La placa de la sección
  Aspecto cambia de luz en vivo al cambiar de modo.
- Cada ajuste tiene etiqueta visible y una línea de ayuda que dice a qué afecta («Afecta a todo el
  texto y al código»).
- «Restablecer esta sección» aplica los valores por defecto y muestra un aviso con «Deshacer» (10 s,
  y queda en Avisos recientes); no pide confirmación porque se puede deshacer.
- Los ajustes que vienen del sistema lo dicen: «Animaciones: Reducidas (como pide tu sistema)».
- Mientras la persona no toca un ajuste que existe en el sistema (modo de color, movimiento,
  contraste), el juego **sigue al sistema en vivo**; en cuanto lo toca, manda su elección.

**Dónde se guarda.** Los ajustes de presentación son del equipo y se guardan en `localStorage`
(clave `rc.ajustes.v1`); `tema-inicial.js` los lee antes de pintar nada. Los que cambian reglas de
juego viven en la partida, en el núcleo de Rust. El consentimiento de los datos de uso va en
`rc.ajustes.v1`, en el bloque de la partida, y nunca en la exportación (4.11.8). Sin almacenamiento
local (modo privado estricto):
«No podemos guardar tus ajustes en este navegador. Se aplicarán hasta que cierres la pestaña.»

**Móvil.** Lista de secciones y, al tocar, la sección a pantalla completa con «Volver a Ajustes»; la
muestra en vivo queda arriba, fija, mientras se cambian los ajustes de esa sección.

| Ajustes de noche | Ajustes de día |
|---|---|
| ![Ajustes de noche: índice fijo a la izquierda, controles de baquelita y reguladores](plan/maquetas/capturas/ajustes-noche.png) | ![Ajustes de día](plan/maquetas/capturas/ajustes-dia.png) |

La maqueta tiene seis secciones, el modo de color con tres valores, el texto hasta el 150 %, otros
volúmenes y algunos ajustes que el canon quita o mueve («Alarma general en la caja del distrito»,
«Contrarreloj en el repaso», el alias en Juego). El juego sigue la estructura de arriba (canon e.6).

[Detalle: P22 en UX](plan/secciones/ux-pantallas-y-componentes.md#p22-ajustes),
[ajustes canónicos](plan/canon.md#d14-ajustes-canónicos) y
[maqueta de ajustes](plan/secciones/maquetas.md#8-ajustes-ajusteshtml).

### 4.11.2 P26 Exportar e importar progreso

**Exportar.** Sin diálogo propio: en la web descarga el archivo; en escritorio abre el diálogo de
guardar del sistema con el nombre propuesto `revientacajas-gato-2026-12-16.json`. Aviso: «Progreso
exportado: revientacajas-gato-2026-12-16.json». Si falla: «No se ha podido exportar. Comprueba que
hay espacio en la carpeta elegida y vuelve a intentarlo.» La exportación no incluye los ajustes de
presentación (son del equipo) ni nada de los datos de uso: ni el consentimiento ni la copia de lo
enviado (4.11.8) [usuario U04].

**Importar.**

```
╭─ Importar progreso ────────────────────────────────────────╮
│ Has elegido revientacajas-gato-2026-12-16.json             │
│                                                            │
│ Partida de Gato                                            │
│ 5 distritos terminados, 12 insignias, 34 llaves pulidas.   │
│ Jugada por última vez el 16 de diciembre de 2026.          │
│                                                            │
│ ( ) Importar como partida nueva                            │
│ ( ) Sustituir la partida actual (Gato, 3 distritos)        │
│                                                            │
│ [ Importar progreso ]   [ No importar ]                    │
╰────────────────────────────────────────────────────────────╯
```

«Sustituir» lleva a la confirmación P27-3; en escritorio, antes se guarda una copia de la partida
anterior. Errores: P28-7 y P28-8. El archivo lo valida siempre el núcleo de Rust.

### 4.11.3 P24 Créditos

**Esta versión** [usuario U05]. Hasta la 1.0, Créditos empieza con el apartado «Esta versión» (ancla
`#esta-version`, a la que lleva la placa de la portada). Se genera al compilar, con el número de
versión (XT05) y las paradas publicadas (índice del contenido). En la `v0.1`:

> **Versión 0.1, «La primera noche».** Es una versión temprana: tiene el prólogo en la Estación del
> Norte y las paradas 1 y 2, el Barrio de los Casilleros y el Mercado de Pesos y Medidas. Unas tres
> horas de juego. Las demás paradas de la Línea 1 y el Banco Central llegarán en próximas versiones.
> Tu partida se guarda solo en este equipo y sigue contigo cuando el juego se actualice. Si quieres una
> copia, usa «Exportar progreso» en Ajustes.
>
> ¿Buscas el juego de terminal original? [ Jugar al modo clásico (terminal) ]

Sin fechas, ni «beta» ni «alfa» [canon K108].

Después, secciones con encabezados: quién lo ha hecho; personajes y mundo; arte 2D y 3D; música y
sonido (con autor, licencia y enlace de cada recurso de terceros); fuentes (Besley, Archivo,
Recursive y Atkinson Hyperlegible Next, con su licencia OFL); bibliotecas (Svelte, Tauri,
CodeMirror, bits-ui, wasmtime...); el Libro de Rust en español; agradecimientos; y el modo clásico
(el enlace «Jugar al modo clásico (terminal)», a `https://revientacajas-terminal.joseardiles.online`,
en otra pestaña [usuario U05]). Al final, el dibujo ASCII del juego original como homenaje (oculto
al lector de pantalla,
con el texto alternativo «Dibujo en ASCII de la caja del juego original de terminal»). Se desplaza a
mano; la opción «Desplazar solo» lleva «Pausar» siempre visible, está apagada por defecto y no existe
con movimiento reducido.

### 4.11.4 P31 Atajos de teclado y P32 Avisos recientes

**P31** es un diálogo modal con una tabla por contexto (Todo, Cerradura, Lámina, Editor, Plano), las
teclas dibujadas como **teclas de baquelita** (letra Archivo, no monoespaciada) y un interruptor
«Atajos de una tecla» que lleva a Ajustes, Accesibilidad. Se abre con `?` o `F1` y desde la pausa.

**P32** lista los últimos 20 avisos breves de la sesión, con su hora y su acción si la tenían
(«Deshacer», «Ver insignia», «Repasar ahora»), para que nada importante dependa de leer un aviso a
tiempo. Se abre desde la pausa. Vacío: «No hay avisos recientes.»

### 4.11.5 P27 Diálogos de confirmación

Solo se confirma lo que no se puede deshacer o lo que haría perder algo. El botón destructivo dice
el verbo exacto; el seguro, lo que conserva. **El foco empieza en la opción segura.** Los botones
destructivos son granates con texto marfil (8,35:1 de noche y 6,92:1 de día) y un octógono: nunca se
distinguen solo por el color.

| Id | Situación | Título | Cuerpo | Botones (destructivo, seguro) |
|---|---|---|---|---|
| P27-1 | Borrar mi progreso (la partida activa) | ¿Borrar esta partida? | Pasará a «Partidas borradas» y podrás recuperarla durante 30 días. Después se borrará para siempre. Si quieres guardar una copia, exporta antes tu progreso. Si la partida compartió datos de uso [usuario U04], además la casilla «Borrar también lo enviado» (marcada, con el mismo tamaño de letra que el cuerpo): «Se borrarán del servidor las 12 sesiones enviadas desde esta partida.» (4.11.8). P27-10 lleva la misma casilla para cada partida que compartió | [Borrar mi progreso] [Mantener mi progreso], y el enlace «Exportar progreso» |
| P27-2 | Salir con una combinación elegida sin probar | ¿Salir sin probar tu combinación? | Tu combinación no se guardará. Las ruedas que ya alineaste se quedan como están. | [Salir sin probar] [Seguir en la caja] |
| P27-3 | Sustituir la partida al importar | ¿Sustituir la partida de Gato? | La partida actual (3 distritos) se cambiará por la del archivo (5 distritos). En escritorio guardamos una copia de la actual. | [Sustituir mi partida] [Mantener mi partida] |
| P27-4 | Borrar una partida | ¿Borrar la partida de Lince? | Se borrarán sus 2 distritos, sus insignias y su llavero de este equipo. Podrás recuperarla durante 30 días desde Ajustes, Tus datos. | [Borrar la partida de Lince] [Mantener la partida] |
| P27-5 | Restaurar una etapa del taller | ¿Restaurar la etapa 01? | Se perderán tus cambios en la copia de trabajo. El repositorio no se toca. | [Restaurar el original] [Mantener mis cambios] |
| P27-6 | Abrir el Playground | Vas a salir del juego | Tu código se abrirá en play.rust-lang.org, el servicio del proyecto Rust, en otra pestaña. | [Abrir el Playground] [Quedarme aquí] |
| P27-7 | Preparar el taller | ¿Preparar el taller? | Se ejecutará `rustup target add wasm32-wasip1`. Descarga unos megas y no cambia nada más de tu Rust. | [Preparar el taller] [Ahora no] |
| P27-8 | Saltar la escena del giro (primera vez) | ¿Saltar el final de la historia? | Podrás verla después desde el cuaderno. | [Saltar la escena] [Seguir viéndola] |
| P27-10 | Vaciar las partidas borradas | ¿Vaciar las partidas borradas? | Se borrarán para siempre las 2 partidas que esperan aquí. No se puede deshacer. | [Vaciar para siempre] [Mantenerlas 30 días] |
| P27-9 | Comprar en el mercado (si está activado) | ¿Comprar el esmalte Cobalto? | Cuesta 450 monedas. Te quedarán 90. Mientras no salgas del mercado, puedes devolverlo. | [Comprar el esmalte] [Seguir mirando] |
| P27-11 | Borrar lo enviado (datos de uso) [usuario U04] | ¿Borrar lo enviado desde esta partida? | Se borrarán para siempre del servidor las 12 sesiones enviadas desde aquí en los últimos 180 días. Lo que ya se sumó con lo de otras personas no se puede separar. Seguirás compartiendo a partir de ahora, salvo que lo apagues. | [Borrar lo enviado] [Mantener lo enviado] |

### 4.11.6 P28 Errores del sistema

**Anatomía común.** Panel dentro de la región afectada (nunca una pantalla roja completa), icono de
forma (octógono para error, triángulo para aviso), **qué ha pasado** en negrita, **por qué** y **qué
hacer**, con los botones de la salida. Sin disculpas vagas ni «Algo salió mal». En P28-2 y P28-5 el
foco va al título del error y se anuncia como alerta.

| Id | Situación | Texto | Acciones |
|---|---|---|---|
| P28-1 | Navegador sin WebAssembly o muy antiguo | **Este navegador no puede abrir el juego.** Revientacajas necesita WebAssembly, que traen Edge, Chrome, Firefox y Safari actuales. Actualiza tu navegador o prueba con otro. | [Ver cómo actualizar] [Jugar al modo clásico (terminal)], que abre `https://revientacajas-terminal.joseardiles.online` en otra pestaña [usuario U05] |
| P28-2 | No se pudo cargar un distrito | **No se ha podido cargar El Puerto.** La conexión se cortó mientras descargaba sus cajas. Tu progreso está a salvo. | [Volver a intentarlo] [Volver al plano] |
| P28-3 | Sin conexión en la primera visita | **Necesitas conexión la primera vez.** Después de la primera visita, el juego funciona sin internet. | [Volver a intentarlo] |
| P28-4 | Partida dañada | **Tu partida guardada no se puede leer.** Puede que el archivo se cortara al guardar. Hemos recuperado la última copia buena, del jueves a las 22:40. (En la web, sin copia: «Si tienes una copia exportada, impórtala. Si no, puedes empezar de cero».) | [Seguir con la copia recuperada] [Importar progreso] [Empezar de cero] |
| P28-5 | El núcleo no pudo comprobar la respuesta | **No se ha podido comprobar tu combinación.** El juego ha tenido un fallo interno. Tu combinación sigue elegida. Si se repite, recarga la página: no pierdes nada de lo guardado. | [Volver a intentarlo] [Recargar el juego] |
| P28-6 | No se puede guardar | **No se ha podido guardar tu progreso.** El navegador no permite guardar datos en esta ventana (pasa en modo incógnito). Abre el juego en una ventana normal o usa «Exportar progreso» para llevarte una copia. | [Exportar progreso] |
| P28-7 | Archivo de importación inválido | **Este archivo no es una partida de Revientacajas.** Elige un archivo .json exportado desde el juego. | [Elegir otro archivo] [No importar] |
| P28-8 | Partida de una versión más nueva | **Esta partida es de una versión más nueva del juego.** Actualiza el juego y vuelve a importarla. | [Buscar actualización] (escritorio) [No importar] |
| P28-9 | Taller: compilación demasiado larga | **La compilación ha tardado más de 20 segundos y la hemos parado.** Puede que el equipo esté ocupado. Cierra otros programas y vuelve a compilar. | [Compilar y probar] |
| P28-10 | Taller: programa que no termina | **Tu programa llevaba demasiado tiempo ejecutándose y lo hemos parado.** Suele pasar con un `loop` que nunca llega a `break`. Revisa la condición de salida de tus bucles. (El mensaje dice los segundos reales del límite: 1,8 de reloj [medido en S2].) | El editor sigue disponible |
| P28-11 | Taller: memoria o salida excesiva | **Tu programa ha usado más de 64 MB de memoria y lo hemos parado.** / **Tu programa ha escrito más de 64 KB; mostramos el principio.** | El editor sigue disponible |
| P28-12 | Actualización (escritorio) | Aviso: «Hay una versión nueva: 1.3.0. Se instalará al cerrar el juego.» Fallo: **No se ha podido descargar la actualización.** Seguirás con la versión 1.2.0; lo intentaremos la próxima vez. | [Instalar al cerrar] [Ahora no] |
| P28-14 | No hay partida en este navegador (por ejemplo, Safari la borró tras 7 días sin abrir el juego) | **No encontramos tu partida en este navegador.** Puede que el navegador haya borrado sus datos: Safari lo hace con las webs que no abres en 7 días, salvo que añadas el juego a tu pantalla de inicio. Si guardaste una copia, impórtala. | [Importar una copia] [Empezar de cero] |
| P28-13 | Ruta que no existe | **Esta página no existe en Herrumbre.** Puede que el enlace esté mal copiado. | [Ir al plano] [Ir a la portada] |
| P28-15 | No se pudo borrar lo enviado (datos de uso) [usuario U04] | **No se ha podido borrar lo enviado.** Hace falta conexión con el servidor. Lo intentaremos solo la próxima vez que abras el juego; mientras tanto, no se envía nada nuevo de esas sesiones. | [Volver a intentarlo] [Volver a Ajustes] |

### 4.11.7 P29 Estados vacíos

Cada estado vacío es una **invitación a actuar**: qué habrá aquí y cómo conseguirlo, con un botón
que lleva al sitio.

| Pantalla | Texto | Acción |
|---|---|---|
| Insignias | Aún no tienes insignias. La primera se gana al abrir tu primera caja en la Estación del Norte. | [Ir a la Estación del Norte] |
| Llavero | Tus llaves están todavía en bruto. Cada concepto que practiques irá tallando la suya. | [Ir a la Estación del Norte] |
| Repaso sin pendientes | Todas tus llaves brillan. Vuelve mañana o sigue el golpe. | [Seguir el golpe] |
| Cuaderno, apuntes | Tu cuaderno está en blanco. Cada concepto que aprendas se apuntará aquí solo, con su ejemplo. | [Seguir el golpe] |
| Cuaderno, búsqueda | No hay nada con «paraguas» en tu cuaderno. Prueba con otra palabra o mira el glosario completo. (La búsqueda ignora tildes y mayúsculas: «prestamos» encuentra «Préstamos».) | [Ver el glosario] |
| Cuaderno, sellos | Aquí se pegan los sellos del golpe del día. El primero llega al terminar el Barrio de los Casilleros. | (ninguna) |
| Expediente | Tu expediente está en blanco. Se rellena solo mientras juegas. | [Seguir el golpe] |
| Ideas a revisar | Ninguna por ahora. Cuando una idea se te resista dos veces, aparecerá aquí con un reto para aclararla. | (ninguna) |
| Avisos recientes | No hay avisos recientes. | (ninguna) |
| Taller, encargos | Aún no has hecho encargos del taller. El primero es cambiar el apodo en la etapa 01. | [Abrir la etapa 01] |
| Partidas (pared con huecos) | Casillero vacío. | [Nueva partida] |
| Lo que se ha enviado (P38) [usuario U04] | Todavía no se ha enviado nada desde esta partida. | (ninguna) |

[Detalle: P24 a P32 en UX](plan/secciones/ux-pantallas-y-componentes.md#p26-exportar-e-importar-progreso).

### 4.11.8 Datos de uso: la pregunta, P37 Privacidad y P38 Lo que se ha enviado

Decidiste que el juego pueda enviar **datos de uso anónimos**, **opcionales y apagados por defecto**
[usuario U04]. La decisión conserva ese nombre, pero lo que se guarda es **seudónimo** (cada sesión
lleva un número al azar; 6.11.6), así que **ningún texto del juego dice «anónimos»**: se dice
«datos de uso» y, donde ayuda, «sin tu nombre» **[canon K110]**. La partida **sigue guardándose
solo en este equipo** y **sigue sin haber cuentas** en la v1 [canon K79]: lo único que sale, y
solo con permiso, son **hechos** del juego (qué rueda, si encajó, qué pista, cuánto tardó, qué ficha leyó). Nunca sale lo que la persona escribe, ni su alias,
ni su código, ni sus ajustes de accesibilidad. Qué hechos se envían, el Worker y la base de datos,
la privacidad, la ley y el mantenimiento están en 6.11.6; este apartado recoge lo que se ve y se
pulsa: la pregunta, el ajuste, P37, P38, P27-11, P28-15 y su accesibilidad. Todo es [propuesta]
hasta que lo apruebes. Lo que pasa por dentro ya está programado (`DatosDeUso`, 6.11.6): compartir,
«Ahora no», apagar, ver, descargar y borrar lo enviado. Faltan las pantallas.

Si la compilación no trae los datos de uso (la bandera apagada de los *forks*, la CI y las
compilaciones de prueba), no hay pregunta, ni ajuste, ni P38, ni código que envíe nada (6.11.6). Y
el día de publicar la `v0.1.0` (objetivo 28-05-2027), si no se cumplen A17 y A18 o la política no
quedó revisada (DO07) antes del 30-04-2027, la web se publica con la bandera apagada y la opción
llega en una `v0.1.1`: los datos de uso no retrasan el MVP (7.4.4).

**La pregunta: dónde y cuándo.** En P05, el plano, **la primera vez que se abre después del
prólogo** (cuando la Estación del Norte ya está terminada y Ferro señala la Línea 1). Reglas:

1. **Una sola vez por partida** (cada partida puede ser de otra persona de la familia).
2. **Nunca durante el prólogo** ni antes de jugar: se mantiene la regla de 4.3.1, «Nada antes de
   jugar».
3. **Después del consejo de Ferro**, nunca a la vez. Ferro **no** presenta la pregunta: es del
   registro de interfaz (1.14.1), sin personajes que presionen.
4. **No bloquea:** es un panel dentro de la página, no un diálogo modal; «Empezar el Barrio de los
   Casilleros» sigue disponible. Si la persona juega sin contestar, el panel sigue en el plano hasta
   que contesta o hasta que abre la primera caja de los Casilleros; entonces desaparece para siempre
   y cuenta como «Ahora no». Nada se envía mientras no conteste.
5. **Los dos botones con el mismo peso:** mismo componente (CMP-02, botón secundario), mismo
   tamaño, uno al lado del otro (apilados en el móvil). El foco **no** se coloca en ninguno al
   aparecer.
6. **No aparece** si la compilación no trae la opción, si esta partida ya recibió el aviso de que la
   recogida está cerrada o si el navegador no puede guardar datos (modo privado estricto): sin copia
   local no se puede enseñar lo enviado en P38, así que no se ofrece.
7. **Antes de consentir no se consulta al servidor**, ni siquiera para saber si la recogida está
   abierta (principio 2). Por eso la pregunta **puede aparecer con la recogida cerrada**: el juego
   lo sabe por el `410` que responde el Worker al primer envío después de consentir, y entonces
   enseña «La recogida de datos de uso está cerrada. No se envía nada.» y borra la cola. P37 lo
   dice. Nunca se añade un punto del Worker de datos (como un `GET /datos/estado`) que se consulte
   antes del consentimiento [propuesta].

Alternativas descartadas: preguntarlo en P03 «Antes de subir al tren» (antes de jugar, la persona
no sabe qué es una rueda: el consentimiento no sería informado); en P15 al terminar el prólogo
(compite con la celebración del carné de la banda); un diálogo modal (interrumpe y empuja a
contestar deprisa).

**El texto exacto de la pregunta.** Normal:

> **¿Quieres compartir datos de uso?**
>
> Puedes ayudar a mejorar los retos compartiendo datos de uso: qué ruedas aciertas o fallas,
> cuánto tardas, qué pistas pides y en qué caja paras. Van sin tu nombre, con un número de sesión
> al azar.
>
> No se comparte tu alias, nada de lo que escribes ni tu código. Tu partida sigue guardada solo en
> este equipo.
>
> Puedes cambiarlo cuando quieras en Ajustes, Tus datos, y ver allí todo lo que se haya enviado.
>
> Solo si tienes 16 años o más.
>
> [ ] Tengo 16 años o más
>
> Qué se comparte y por qué (privacidad)
>
> [ Compartir datos de uso ]   [ Ahora no ]

Lectura fácil (3.12.10 y 4.15.6: frases de 20 palabras como mucho, una idea por frase, sin
porcentajes):

> **¿Quieres ayudarnos a mejorar el juego?**
>
> El juego puede enviarnos datos de cómo juegas.
> Por ejemplo: qué ruedas aciertas y cuánto tardas.
> No enviamos tu nombre ni tu alias. No enviamos lo que escribes.
> Tu partida se queda en este equipo.
> Tú decides. Puedes cambiarlo después en Ajustes.
> Solo si tienes 16 años o más.
>
> [ ] Tengo 16 años o más
>
> Qué enviamos y por qué
>
> [ Compartir datos de uso ]   [ Ahora no ]

«Qué se comparte y por qué (privacidad)» y «Qué enviamos y por qué» son enlaces a P37
(`/privacidad`); «[ ] Tengo 16 años o más» es una casilla **sin marcar**; lo que va entre corchetes
con texto son los dos botones. «Compartir datos de uso» **no se desactiva** (así conserva el mismo
peso que «Ahora no»): si se pulsa sin la casilla marcada, no enciende nada, el foco va a la casilla
y se anuncia «Para compartir, marca antes "Tengo 16 años o más".» [usuario FP15]. Después de contestar, un aviso breve
(CMP-10) que queda en Avisos recientes:

| Botón | Aviso |
|---|---|
| Compartir datos de uso | «Datos de uso: compartiendo. Puedes apagarlo en Ajustes, Tus datos.» |
| Ahora no | «No se comparte nada. Si cambias de idea, está en Ajustes, Tus datos.» |

**Por qué estos verbos.** «Enviar» y «Aceptar» están prohibidos en botones (canon b.9). «Compartir
datos de uso» dice lo que hace; «Ahora no» es el texto que ya usa el plan para posponer (P27-7,
P28-12) y no suena a castigo. La edad mínima va en el texto, justo encima de los botones, y se
confirma con una casilla sin marcar: la opción es solo para quien tiene 16 años o más (la edad por
defecto del RGPD, que cubre también a Perú y a España, donde basta con 14), y por debajo no se ofrece una vía con
permiso de los padres, porque verificarlo obligaría a recoger datos de los padres (6.11.6). La
casilla es el «esfuerzo razonable» que se puede hacer sin recoger ningún dato [propuesta; lo
confirma la revisión de DO07]. Ningún premio por compartir: ni
monedas, ni insignia, ni cosmético.

**Registro local del consentimiento** (en `rc.ajustes.v1`, bloque de la partida, nunca en la
exportación):

| Clave | Valores | Para qué |
|---|---|---|
| `datos.compartir_uso` | `si`, `no` (por defecto `no`) | El ajuste |
| `datos.pregunta` | `pendiente`, `respondida`, `descartada` | Que la pregunta salga una sola vez |
| `datos.consentimiento` | `{ version, dia, edad: "16_o_mas_marcada" }` | Qué texto se aceptó, cuándo y que la casilla de la edad estaba marcada (prueba del consentimiento) |

**El ajuste en Ajustes, Tus datos.** Sustituye a la antigua fila «Enviar datos de uso anónimos» de
3.12.11 (cambia «Enviar» por «Compartir» para que el ajuste y el botón digan lo mismo, y quita
«anónimos», que un número de sesión no garantiza) **[canon K110]**:

| Clave | Ajuste | Valores | Por defecto | Dónde | Ayuda o nota |
|---|---|---|---|---|---|
| `datos.compartir_uso` | Compartir datos de uso | Sí, No | **No** | L (por partida) | «Qué ruedas aciertas o fallas, cuánto tardas y qué pistas pides, sin tu nombre. Nunca tu alias ni lo que escribes. Desde los 16 años.» Debajo, dos enlaces: «Ver lo que se ha enviado» (P38) y «Privacidad» (P37). Interruptor de baquelita (CMP-20) |

En Información, Privacidad, el texto pasa a: «Sin cuentas. Tu partida se guarda solo en este
equipo. Los datos de uso solo se comparten si tú lo eliges (ahora: No).» [Leer la política de
privacidad]. Se dice «equipo», como en P01, P02 y P03: un nombre por cosa (regla 5 de 1.14.2)
**[canon K110]**.

**Encender, apagar y volver a preguntar.**

| Acción | Qué pasa |
|---|---|
| Encender desde Ajustes sin haber visto la pregunta | Se abre **la misma pregunta** en un diálogo (CMP-11) con los mismos textos y botones. Solo «Compartir datos de uso» enciende el interruptor |
| Apagar | Sin confirmación (se puede volver a encender). La cola pendiente se borra al momento, sin enviarse. Aviso: «Ya no se comparte nada. Lo pendiente de enviar se ha borrado.» con la acción «Borrar también lo enviado» (lleva a P27-11) |
| Un cambio que amplía lo que se envía (6.11.6) | El envío se pausa; la pregunta reaparece una vez, en el mismo sitio del plano o al abrir Ajustes, con la línea «Ahora también se comparte: …». «Ahora no» apaga |
| El servidor cierra la recogida | El juego lo sabe solo por el `410` del primer envío después de consentir (regla 7 de la pregunta). Entonces el interruptor desaparece y Tus datos dice: «La recogida de datos de uso está cerrada. No se envía nada.» La cola se borra y la partida anota el cierre; vuelve a intentarlo una vez con la siguiente versión del juego. P38 sigue disponible (lo enviado se puede ver, descargar y borrar) |
| Borrar mi progreso (P27-1) | La cola de esa partida se borra al momento. Si la partida compartió datos, P27-1 lleva la casilla **«Borrar también lo enviado», marcada** y con el mismo peso visual que el resto del cuerpo. Si se deja marcada, el juego manda `POST /datos/v1/borrar` con los números de sesión **antes** de borrar la copia local; si no hay conexión o falla (P28-15), la partida pasa a «Partidas borradas» con su lista de números y el borrado se reintenta al abrir el juego: **no se vacía del todo** hasta que el servidor confirme el borrado o la persona elija «Mantener lo enviado». Si se desmarca, la copia de lo enviado se va con la partida a «Partidas borradas» y vaciarla (P27-10) vuelve a ofrecer la misma casilla; lo que quede en el servidor caduca a los 180 días |

**P38 Lo que se ha enviado.** Ruta `/ajustes/datos/enviados`; título de la ventana «Lo que se ha
enviado. Revientacajas». Objetivo: que la persona vea exactamente qué salió de su equipo, lo
descargue y lo borre.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Lo que se ha enviado ╮                                               [ Volver a Ajustes ]      │
│ ╰──────────────────────╯                                                                          │
│  Esta es la copia que guarda este equipo de todo lo que ha enviado esta partida en los últimos    │
│  180 días, tal cual salió.                                                                        │
│                                                                                                  │
│  Compartir datos de uso: Sí.   Último envío: hoy, 21:40.   Pendiente de enviar: 12 hechos.        │
│                                                                                                  │
│  ╭ Sesiones enviadas ───────────────────────────────────────────────────────────────────────────╮ │
│  │ Empezó              Duración   Hechos   Estado                                               │ │
│  │ Hoy, 20:55          45 min     84       Enviada            ▸ Ver los hechos                  │ │
│  │ Ayer, 22:10         30 min     51       Enviada            ▸ Ver los hechos                  │ │
│  │ 12 de junio, 19:02  12 min     17       Borrada            ▸ Ver los hechos                  │ │
│  ╰──────────────────────────────────────────────────────────────────────────────────────────────╯ │
│   ▾ Hoy, 20:55                                                                                    │
│     Minuto  Qué pasó                                                                              │
│     3       Rueda R01.2 (¿Compila?, N2): casi. Sin pistas. 48 segundos.                           │
│     4       Ficha del Escribano leída tras la rueda R01.2.                                        │
│     12      Caja fuerte 2 de 4: El casillero lacrado, abierta. 5 de 5 ruedas, 1 alarma.           │
│     ▸ Ver el texto tal cual (como salió)                                                          │
│                                                                                                  │
│  Lo enviado se borra solo del servidor a los 180 días; sus copias de seguridad, 7 días después.   │
│                                                                                                  │
│  [ Descargar lo enviado ]   [ Borrar lo enviado ]                     Privacidad                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **«Qué pasó»** traduce cada hecho a una frase con los nombres del canon, que el juego resuelve
  **en el equipo** desde los ids. «Ver el texto tal cual» enseña el JSON exacto del lote.
- La hora de inicio de cada sesión se muestra con la hora local del equipo, que **nunca** se envía.
- **«Descargar lo enviado»**: archivo `revientacajas-datos-enviados-2027-06-14.json` con los lotes
  tal cual salieron (web: descarga; escritorio: diálogo de guardar). Sirve de derecho de acceso y de
  portabilidad.
- **«Borrar lo enviado»** lleva a P27-11.
- **Estados:** sin conexión, «Pendiente de enviar: 35 hechos. Se enviarán solos cuando haya
  conexión.»; lote rechazado por el servidor (un fallo del juego), «1 lote rechazado por el
  servidor: no se volverá a enviar.»; recogida cerrada (tabla anterior). Fuera del dominio principal
  (las URL de versión de `workers.dev` y tu equipo, donde juegas la `candidata` en tus sesiones de
  prueba [usuario FP14] [usuario FP9]), el destino es simulado: los lotes no salen del equipo y P38 los enseña marcados «Prueba: no se ha enviado»
  (6.11.6).
- **Móvil:** la tabla de sesiones pasa a lista de tarjetas con la misma información; los botones,
  apilados.
- **Vacío (P29):** «Todavía no se ha enviado nada desde esta partida.» Sin acción.

**Borrar lo enviado: P27-11 y P28-15.** La confirmación P27-11 está en la tabla de 4.11.5 y el error
P28-15, en la de 4.11.6. El foco de P27-11 empieza en «Mantener lo enviado» (regla de 4.11.5). No se
usa «No se puede deshacer», reservado al vaciado de partidas borradas (K101); «para siempre» lo dice
igual de claro. P28-15 se anuncia como alerta. Aviso al terminar: «Borradas 12 sesiones del
servidor.»

**P37 Privacidad.** Ruta `/privacidad`; título de la ventana «Privacidad. Revientacajas». Página
estática que pinta `contenido/textos/privacidad.md` (con su número de versión); va dentro de la
compilación, así que se lee sin conexión igual que el resto del juego, también en el escritorio. Se
llega desde la pregunta, desde el ajuste, desde P38 y desde Información. Su contenido es el esquema
de la política de 6.11.6, en tres capas: un resumen de cinco líneas, los apartados y las tablas de
detalle. Tiene versión de lectura fácil (las capas 1 y 2 en frases cortas) y «Leer en voz alta»
cuando la lectura fácil está activa. La política lleva el mismo número de versión que el
consentimiento: si un cambio amplía lo que se envía, se vuelve a preguntar.

**Accesibilidad (WCAG 2.2 AA) y lectura fácil.**

| Criterio | Cómo se cumple |
|---|---|
| 1.3.1 Información y relaciones | La pregunta es una `section` con `aria-labelledby` en su título (`h2`); la tabla de P38 lleva `caption`, `th` con `scope` y las filas desplegables son botones con `aria-expanded` |
| 1.4.3 y 1.4.11 Contraste | Los tokens del canon (d.13); los dos botones con el mismo contraste |
| 1.4.10 Reflujo y 1.4.12 Espaciado | La pregunta y P38 caben a 320 px y al 200 %; la tabla pasa a tarjetas |
| 2.1.1 Teclado | Todo con teclado; los atajos de una tecla no actúan dentro del panel |
| 2.4.3 Orden del foco | La pregunta va justo después del título del plano en el orden de lectura; el foco **no** salta a ella ni a sus botones |
| 2.4.6 Encabezados y etiquetas | Títulos que dicen el tema: «¿Quieres compartir datos de uso?», «Lo que se ha enviado» |
| 2.4.11 Foco no tapado | Ni la hoja inferior del móvil ni los avisos tapan el elemento con foco |
| 2.5.8 Tamaño del objetivo | 44 px (56 px con el ajuste), por encima del mínimo de 24 px |
| 3.2.2 Al introducir datos | El interruptor solo cambia su estado; encenderlo abre el diálogo de la pregunta, que se anuncia |
| 3.2.6 Ayuda coherente | El enlace «Privacidad» está siempre en el mismo sitio en la pregunta, el ajuste y P38 |
| 3.3.2 Etiquetas o instrucciones | El interruptor tiene etiqueta visible y ayuda |
| 4.1.2 Nombre, función y valor | Interruptor con `role="switch"` y `aria-checked` (CMP-20) |
| 4.1.3 Mensajes de estado | Avisos con `role="status"`; P28-15 con `role="alert"` |
| Carga cognitiva | Igual peso visual de «Compartir datos de uso» y «Ahora no»; sin cuenta atrás; sin colores de «recomendado»; versión de lectura fácil |

**Palabras de los datos de uso** (canon b.9 y b.10):

| Para | Se usa | No se usa |
|---|---|---|
| Lo que se comparte | «datos de uso» (en la interfaz); «hechos» en P38; «sin tu nombre» donde ayude | Telemetría, analítica, rastreo, *tracking* (se admiten en la documentación técnica y en P37, al decir lo que no se recoge: «analítica de terceros»); «anónimos», porque llevan un número de sesión [canon K110] |
| Botones | Compartir datos de uso / Ahora no / Descargar lo enviado / Borrar lo enviado / Borrar también lo enviado / Mantener lo enviado / Volver a intentarlo | Aceptar, Aceptar todo, Rechazar, Enviar, OK |
| Edad | «Solo si tienes 16 años o más» y la casilla «Tengo 16 años o más» | «Mayores de edad», «adultos» |

Lo comprueban los criterios de H1 **A17** (nada sin permiso y nada de más: cero peticiones a
`/datos/` sin consentimiento y lo enviado idéntico a lo que enseña P38) y **A18** (consentimiento
informado: en tu sesión de H1, sin releer el diseño, explicas por escrito qué se comparte y cómo se
apaga, además de la lectura fácil y la revisión de la política [usuario FP9]), en 7.4.4. Tu sesión de
H1 juega la `candidata` en tu equipo [usuario FP14], fuera del dominio principal, así que el destino
es simulado: allí no se envía nada.

---

## 4.12 Biblioteca de componentes

Un **componente** es una pieza que se construye una vez y se usa en muchas pantallas. En el código
será un archivo de Svelte (`Dial.svelte`, `Ruedas.svelte`...); las maquetas ya implementan los
principales en HTML y CSS, listos para trasladarse.

### 4.12.1 Tokens semánticos y reglas comunes

Los componentes **nunca** usan un color suelto: usan tokens semánticos, que apuntan a los colores de
la identidad «Esmalte y pan de oro» (canon d.13). Así, cambiar de modo noche a modo día solo cambia
el valor de los tokens.

| Token semántico | Noche | Día | Uso |
|---|---|---|---|
| `--c-fondo` | `#16332C` (verde botella) | `#D8E4DC` (celadón) | Fondo de pantalla |
| `--c-superficie` | `#1F433A` | `#EEF4EF` | Paneles, puertas, fichas |
| `--c-cristal` | `#0F2621` (pizarra) | `#F6F9F4` | Ventanilla de código, lámina, terminal |
| `--c-texto` | `#F1E8CF` (marfil), 11,13:1 | `#13281F` (tinta verde), 11,88:1 | Texto principal |
| `--c-texto-tenue` | `#BCC2AC`, 7,42:1 | `#3D584D`, 5,94:1 | Texto secundario, números de línea |
| `--c-accion` | `#E2BC5E` (latón), 7,51:1 | `#7A5A10` (bronce), 4,87:1 (AA); de día no se usa en `t-nota` de 14 px | Botón principal, enlaces, foco, progreso |
| `--c-sobre-accion` | `#16332C` | `#FFFBF0` | Texto sobre el botón principal |
| `--c-placa`, `--c-sobre-placa` | `#E2BC5E` con `#16332C` | `#E2BC5E` con `#13281F` | Placas de latón (iguales con cualquier luz) |
| `--c-peligro` | `#7A1F2B` (granate) | `#8B2A36` | Botón destructivo, con texto marfil |
| `--c-borde` | `#8C9C72`, 4,61:1 | `#5F7368`, 3,88:1 | Bordes de campos y controles (3:1 o más) |
| `--c-linea-actual` | `#1F3E34` | `#E8EFD9` | Línea en ejecución, líneas señaladas |
| Éxito, error, aviso, información | Círculo con ✓, octógono con ✕, triángulo con !, cuadrado con i | Igual | Siempre con icono de forma y palabra |
| `--mem-dueno`, `--mem-compartido`, `--mem-mutable`, `--mem-movido` | Estados de la memoria [canon K72] | Igual | Mismo significado en código, láminas e interfaz |
| `--c-foco` | = latón | = bronce | Anillo de foco |

**Reglas que cumplen todos los componentes.**

1. Zona pulsable mínima de **44 × 44 px** (56 px con el ajuste), aunque el dibujo sea menor.
2. **Foco** con un anillo de latón de 3 px separado 2 px (`outline: 3px solid var(--c-foco);
   outline-offset: 2px` con `:focus-visible`), nunca animado ni eliminado. En las placas, que se
   recortan con `clip-path`, el anillo va en un contenedor externo.
3. **Ningún estado se comunica solo con color**: siempre forma, icono o palabra.
4. Tamaños en `rem`, para que todo crezca con el tamaño del texto elegido.
5. Los identificadores internos de los SVG se generan únicos por instancia.
6. Relieve teñido de esmalte (canto de luz arriba, grosor de chapa abajo), **nunca sombra gris
   común**. Radios por material: puerta 20 px, ventanilla 12, botón 8, campo 6, ficha 4; placa con
   esquinas achaflanadas de 6 px y dos tornillos.
7. Base técnica: primitivas accesibles sin estilo de **bits-ui 2.x** (Dialog, Radio Group, Tabs,
   Slider, Switch, Tooltip, Popover, Meter, Progress...) o elementos nativos (`<dialog>`,
   `<select>`, `<table>`, `<details>`), que son los más robustos con lectores de pantalla.
8. La **galería de desarrollo** (`/dev/galeria`) enseña cada componente en todos sus estados: noche,
   día, contraste alto, daltonismo, texto al 100 % y al 200 %, y los tres niveles de animación.

### 4.12.2 Catálogo

| Id | Componente | Qué es | Dónde |
|---|---|---|---|
| CMP-01 | Dial | Selector de respuestas y héroe visual; eco de un grupo de botones de opción | Portada, cerradura, plan del Jefe |
| CMP-02 | Botones | Principal (latón), secundario (esmalte), texto, destructivo (granate), icono y tecla de baquelita | Todo |
| CMP-03 | Ruedas | Progreso de una caja | Cerradura |
| CMP-04 | Pestillos | Progreso global: los 15 de la cámara | Portada, plano, resumen del distrito, partidas, expediente |
| CMP-05 | Botín | Bolsa, monedas y barra de composición | HUD, resumen de la caja |
| CMP-06 | Rango | Carné de la banda con barra de oficio | Portada, expediente, resumen |
| CMP-07 | Llave y llavero | Talla y óxido de cada concepto | Llavero, repaso, ficha de distrito |
| CMP-08 | Pilotos | Lámparas de estado con forma propia | HUD, taller |
| CMP-09 | Insignia | Insignia esmaltada y su aviso | Estuche, avisos, resúmenes |
| CMP-10 | Avisos breves | Telegramas que no roban el foco | Arriba a la derecha |
| CMP-11 | Modales y diálogos | Puertas pequeñas | Confirmaciones, importar, pausa, atajos |
| CMP-12 | Pestañas | Separadores de archivador | Cuaderno, expediente, mercado, trastienda, plano |
| CMP-13 | Fichas de papel | Escribano, nota al margen, inspectora, chuleta | Zona B |
| CMP-14 | Etiqueta de equipaje | Ayuda emergente del glosario | Términos en cualquier texto |
| CMP-15 | Ventanilla de código | Bloque de código con resaltado y marcas | Cerradura, plan, lámina, cuaderno |
| CMP-16 | Editor de código | CodeMirror con zonas editables | Taller, arreglar el error |
| CMP-17 | Lámina | Panel de la explicación visual | Zona B, pantalla completa, plan, cuaderno |
| CMP-18 | Manivela | Controles paso a paso de la lámina | Con cada lámina |
| CMP-19 | Selector de modo de color | Cuatro teclas de baquelita | Portada, pausa, Ajustes, P03 |
| CMP-20 | Interruptor de baquelita | Sí o no | Ajustes |
| CMP-21 | Regulador | Deslizador con mando de radio | Ajustes, pausa, manivela |
| CMP-22 | Placa | Título de latón de cada pantalla | Todo |
| CMP-23 | Barra superior (HUD) | Dónde estás, botín, alarmas, Cuaderno y Pausa | Pantallas de juego |
| CMP-24 | Bocadillo y escena | Retrato, nombre y frase | Escenas, plan, resultado, carrito |
| CMP-25 | Ficha arrastrable | Pieza de papel que se coloca | Ordenar, huecos, minijuegos |
| CMP-26 | Selector de seguridad | «Lo sé», «Creo que sí», «Lo dudo» | Cerradura |
| CMP-27 | Ferro | Puntero de los consejos | Primera vez de cada cosa |
| CMP-28 | Subtítulos de sonido | Banda con lo que suena | Abajo a la izquierda |
| CMP-29 | Campo de texto y terminal | Entradas grabadas | Alias, predecir la salida, taller |
| CMP-30 | Enlaces | Latón y subrayado siempre | Todo |
| CMP-31 | Línea de tranvía | Lista de paradas | Plano |
| CMP-32 | Hoja inferior | Panel que sube desde abajo (móvil) | Fichas, carrito |
| CMP-33 | Huecos de carga | Siluetas grabadas sin brillo | Cargas de más de 300 ms |

### 4.12.3 Barras de progreso

Quien juega pidió barras de progreso, y el juego tiene muchas, pero **cada una es un objeto del
mundo** y no una barra genérica: ruedas de una cerradura, pilotos, una bolsa, pestillos, llaves,
un carné. **Todas las calcula el núcleo de Rust; la interfaz solo las pinta** (canon d.12).

| Barra | Qué mide | Cómo se ve | Texto que siempre la acompaña | Dónde |
|---|---|---|---|---|
| **Ruedas** | Ruedas alineadas de la caja y cuál vuelve | `◉ ◉ ◍ ○ ○` tras el cristal, con la cerca de latón | «Ruedas alineadas: 2 de 5. La rueda 3 vuelve después de la rueda 5.» | HUD de la caja |
| **Pilotos** | Alarmas de la caja | `● ○ ○`: octógono rojo encendido, círculo vacío apagado | «Alarmas: 1 de 3» | HUD |
| **Bolsa y monedas** | Botín de la caja y monedero | Cifras tabulares en latón; barra de composición en el resumen | «Bolsa 30», «Monedas 340»; «Botín de la caja: 68 monedas de 94 posibles» | HUD, resumen |
| **Anillo de la parada** | Cajas obligatorias abiertas, de 4 | Disco con 4 muescas y una muesca discontinua para la caja blindada | «Caja 2 de 4»; «Caja blindada: sin abrir» | Plano, ficha de distrito |
| **Pestillos** | Retirados de 15, dorados aparte | Puerta con 15 pestillos (portada) o tira de 15 (plano, expediente) | «4 de 15 pestillos retirados» | Portada, plano, partidas, expediente |
| **Avance del golpe** | Ruedas obligatorias alineadas alguna vez, de 226 | Barra en latón sobre raíl grabado | «Avance del golpe: 31 %» | Expediente |
| **Llavero por aro** | Llaves pulidas de cada parada | Las llaves del aro, cada una con su talla | «7 pulidas de 9» | Llavero, plano, expediente |
| **Oficio hacia el siguiente rango** | Puntos sobre el umbral del rango | Barra dentro del carné de la banda | «Oficio 3150. Faltan 850 para Oído de estetoscopio» | Portada, expediente, resumen |
| **Llaves que piden repaso** | Vencidas, y minutos estimados (70 s por rueda) | Llaves con óxido | «3 llaves piden repaso. Unos 4 minutos.» | Portada, plano, llavero |
| **Progreso de una insignia** | Valor actual frente al objetivo | Barra pequeña bajo el hueco del estuche | «6 de 10» | Estuche |
| **Métricas del expediente** | Acierto al primer intento, pistas, retención, calibración | Barras horizontales con el valor escrito al final | «El Puerto: 63 %»; con menos de 10 casos, «3 de 7» | Expediente |

**El carné de la banda (rango).** Hay **12 rangos** que dependen del **oficio**, los puntos de
esfuerzo, que **nunca bajan** [canon K39]: Billete de ida, Carné de la banda, Mano ligera,
Carterista profesional, Aprendiz de cerrajería, Ganzúa fina, Oído de estetoscopio, Guante blanco,
Pulso de relojería, Oficial de cerrajería, Leyenda del hampa y Llave maestra de Herrumbre (algunos
con forma femenina y masculina según el trato). Después del 12, una estrella de oficio cada 3000
puntos.

```
╭─ carné de la banda ──────────────────────────────╮
│ (silueta con pañuelo Latón)   Gato               │
│                               «Amigo del         │
│                                Escribano»        │
│ Rango 6 de 12: Ganzúa fina              (sello)  │
│ Oficio 3150  ├██████▒▒▒▒▒▒▒▒┤                    │
│ Faltan 850 para Oído de estetoscopio             │
╰──────────────────────────────────────────────────╯
```

La barra es un `meter` con `aria-valuetext` que dice la frase completa. El cambio de rango se
celebra en el resumen de la caja, nunca en mitad de una rueda.

**Reglas de todas las barras** (canon d.12):

- Cada barra lleva **su cifra en texto** y `role="progressbar"` (o `meter`) con nombre accesible.
- Con menos de 10 casos, «3 de 7», nunca porcentajes.
- **Sin comparaciones con otras personas**, sin clasificaciones ni percentiles.
- **Sin rachas ni contadores que vuelvan a cero.**
- Las barras se rellenan en **320 ms** y solo tras una acción del jugador; con movimiento reducido
  cambian sin animación.
- Latón sobre raíl grabado; nada de verde y rojo como único canal.

**Detalle de las tres barras que más se ven.**

| Componente | Anatomía | Estados | Movimiento |
|---|---|---|---|
| CMP-03 Ruedas | Cristal con marco grabado, eje, de 3 a 10 discos de 28 px (20 en móvil), la **cerca** de latón sobre ellos y la muesca de cada disco | Por alinear (muesca girada a un ángulo distinto por rueda); **actual** (anillo de latón); **alineada** (muesca bajo la cerca y punto verde circular); **vuelve luego** (icono de reloj pequeño y muesca girada); en el repaso, llaves | Al acertar, la rueda gira hasta alinear la muesca (240 ms) con su clic. Con todas alineadas, la cerca cae 4 px y aparece «Girar la manivela» |
| CMP-04 Pestillos | Puerta: render 3D con una capa SVG encima para estados y zonas pulsables. Tira: 15 pestillos de 12 × 6 px con su número | **Echado** (hierro); **retirado** (corto, con el nombre del distrito y un ✓; sale luz de sodio); **retirado y dorado** (grabado en pan de oro); **en curso** (echado con contorno de latón) | Solo en la apertura (120 ms entre pestillos); en el resto, quieto |
| CMP-05 Botín | Contador: Archivo 600 estrecha, cifras tabulares, latón. Barra de composición: raíl con tres tramos (ganado en latón, perdido por alarmas rayado, perdido por pistas punteado) y la prima, cada tramo con su cifra escrita | Normal; contando | El contador sube en 600 ms; con movimiento reducido muestra el valor final. No se anuncia cada cambio |

[Detalle: barras canónicas](plan/canon.md#d12-barras-de-progreso),
[catálogo de métricas](plan/secciones/sistemas-de-juego.md#71-catálogo-de-métricas) y
[componentes CMP-03 a CMP-08 en UX](plan/secciones/ux-pantallas-y-componentes.md#c03-ruedas-progreso-de-una-caja).

### 4.12.4 Los componentes principales

**CMP-01 Dial.**

| Aspecto | Especificación |
|---|---|
| Qué es | El selector de respuestas y el héroe visual. **El control real es un grupo de botones de opción**; el dial es su eco mecánico y una superficie pulsable más. |
| Anatomía | Bisel de latón cepillado; **esfera de marfil** `#F1E8CF` en los dos modos (es un objeto, como las placas), con 100 marcas y números; marcas de posición con su número (tinta `#13281F`, 12,72:1); **aguja de bronce** `#7A5A10` con canto de latón (5,21:1 sobre la esfera; una aguja solo de latón daría 1,48:1 y no se vería bien); pomo central; rótulo opcional «Número 2 de 2»; sectores rotulados en «¿compila?». |
| Posiciones | De 2 a 6 en las respuestas, repartidas en un arco centrado arriba. Con más de 12 (líneas en T12), la esfera pasa a una ventanilla numérica con el número elegido en grande. En la portada, la aguja apunta a la opción del menú que tiene el foco. |
| Tamaños | 364 px en la portada; 160 px en la zona B (120 si es estrecha); 96 px acoplado a la zona C; 56 px en la barra inferior móvil (solo indicador). |
| Estados | Reposo (sin elegir); elegido; probado (pomo bloqueado); correcto (piloto verde con ✓); incorrecto (piloto rojo octogonal con ✕). El foco **nunca** está en el dial, sino en la opción del grupo. |
| Interacción | Teclado: el del grupo (flechas y `1` a `6` eligen, `Intro` prueba). Puntero: pulsar una marca elige su opción; arrastrar el pomo gira y encaja en la marca más cercana (nunca necesario). |
| Accesibilidad | El SVG es `aria-hidden`; sus marcas pulsables no reciben el foco (el equivalente accesible es el grupo: excepción «equivalente» de WCAG 2.5.8). Grupo con `role="radiogroup"`, nombre tomado de la pregunta y foco itinerante. |
| Movimiento | Gira a saltos de trinquete: un diente por marca (3,6°), 150 ms por posición recorrida, camino corto; un tic por posición (6 variaciones de sonido). A la derecha para el primer número de una combinación y a la izquierda para el segundo. La luz no gira: solo giran marcas, números y pomo. Con Reducidas y Mínimas, salta. |

**CMP-02 Botones.**

| Variante | Aspecto | Ejemplos |
|---|---|---|
| Principal | Tecla de latón con relieve, texto Archivo 600 de 18 px. **Uno por zona** | «Probar combinación», «Siguiente rueda», «Girar la manivela» |
| Secundario | Esmalte en relieve con borde de 1 px | «Pedir pista al Tuerto», «Volver al plano» |
| Texto | Sin caja; latón subrayado; zona pulsable de 44 px de alto | «Saltar el plan», «Ver lo que se ha dicho» |
| Destructivo | Tecla granate con texto marfil y octógono | «Borrar mi progreso» |
| Icono | 44 × 44 px, icono de 24 px, nombre accesible y etiqueta al pasar el puntero o enfocar | Pausa en móvil, cerrar |
| Tecla de baquelita | Botón de un grupo segmentado; la elegida, con borde de latón de 2 px y más relieve | Modo de color, animaciones |

Estados: al pasar el puntero, el latón se ilumina un 6 % (120 ms, sin moverse); al pulsar, se hunde
1 px (80 ms); con el foco, el anillo; **ocupado**, el texto cambia a la acción en curso («Compilando...»)
con un piloto ámbar y `aria-busy`, sin cambiar de ancho. **Deshabilitado se evita**: mejor un botón
activo que explica por qué no se puede; si hace falta, `aria-disabled` (sigue siendo enfocable) con
el motivo al lado. Texto: verbo exacto, sin flechas, sin mayúsculas sostenidas, como mucho 4
palabras salvo que el destino necesite más («Ir a El Archivo Municipal»). Se activa al soltar.

**CMP-09 y CMP-10 Avisos breves y avisos de insignia (los «logros»).**

```
╭─ telegrama ───────────────────────────────────────────────╮
│ (insignia en miniatura)  Insignia conseguida: Esta vez sí  │
│ Alinea una rueda que habías fallado.  [ Ver insignia ] [x] │
╰────────────────────────────────────────────────────────────╯
```

| Aspecto | Especificación |
|---|---|
| Anatomía | **Telegrama**: tira de papel con banda superior del color semántico, icono de forma, texto de 1 o 2 líneas, acción opcional y «Cerrar» (44 px). |
| Variantes | Información (cuadrado con i), éxito (círculo con ✓), aviso (triángulo con !), insignia (miniatura). Los **errores no van en avisos**: van en la región afectada (P28). |
| Insignias | El aviso **no interrumpe la rueda**; la ceremonia (la insignia que se clava en el terciopelo, con un único destello del metal y un pin sobre terciopelo) ocurre en la apertura y en el resumen. |
| Posición | Arriba a la derecha, bajo el HUD (en móvil, arriba). Si el elemento con foco está en esa zona, el aviso se va abajo a la izquierda (o, en móvil, se queda solo en Avisos recientes): nunca tapa el foco (WCAG 2.4.11). Como mucho 3 apilados. |
| Duración | 6 s más 1 s por cada 10 palabras; se detiene con el puntero encima o el foco dentro. **Los que tienen acción no desaparecen solos.** Ajuste «Duración de los avisos». Todos quedan en Avisos recientes. |
| Accesibilidad | Región `role="status"` creada al cargar la página; no roba el foco. |
| Movimiento | Fundido y 12 px desde arriba (200 ms); fundido de 120 ms con Reducidas; aparece sin más con Mínimas. |

**CMP-11 Modales y diálogos.** `<dialog>` nativo con `showModal()` (el foco queda dentro, el resto se
vuelve inerte y `Escape` cierra) o el Dialog de bits-ui; las confirmaciones destructivas usan
`role="alertdialog"`. Aspecto de **puerta pequeña**: superficie de esmalte, radio de 20 px, título
`h2` en Besley 600 de 24 px, cuerpo de 64 caracteres por línea como mucho y botones abajo. Velo de
fondo sin desenfoque (es caro en móviles). Tamaños: 480 px (confirmaciones), 640 px (importar,
atajos), 880 px (pausa con ajustes); en móvil, el ancho completo menos 16 px o una hoja inferior. Al
abrir, el foco va al primer control útil, o al título si hay que leer antes de decidir, o a la
opción segura en las confirmaciones; al cerrar, vuelve al botón que lo abrió.

**CMP-15 Ventanilla de código (el bloque de código).**

| Aspecto | Especificación |
|---|---|
| Anatomía | Marco de cristal (`--c-cristal`, radio 12, grabado); **margen** con los números de línea (Archivo 14 px, cifras tabulares) y marcas: ▶ línea actual en latón, ✕ error, ! nota al margen, linterna para pánicos, ↪ continuación de línea ajustada; **líneas** en Recursive (monoespaciada) a 18/28 px; comentarios con el eje informal de Recursive, que parece lápiz; botón «Copiar código». |
| Resaltado | La misma gramática de Rust que el editor (Lezer) y las mismas clases y hoja de estilos (`tagHighlighter` y `codigo.css`, 6.5.8), con los colores de sintaxis de la dirección creativa; las palabras clave, además, en peso 600 (no solo color). |
| Marcas | Línea actual: fondo `--c-linea-actual` y flecha de latón. Líneas señaladas por los rayos X: barra de latón de 3 px en el margen. Error: subrayado ondulado y ✕. Pánico: el cono quieto de la linterna. |
| Variantes | Lectura; con huecos; con líneas seleccionables; con zonas editables (contorno discontinuo de latón: marca lo que se puede tocar, y no choca con K87, que habla de los colores del código; 5.3.6). |
| Ajuste de línea | Escritorio: sin ajuste (el ancho se calcula para 60 caracteres); si una línea no cabe, la ventanilla se desplaza de lado y es enfocable. Móvil o texto grande: ajuste con **sangría colgante** y la marca ↪; el número de línea no cambia. |
| Tipografía | Sin ligaduras (`=>` y `!=` se ven como se teclean); tabulación de 4. El tamaño va en `rem`: `--escala-texto` se aplica **solo en la raíz** y ningún componente vuelve a multiplicar por ella (al 200 %, el código salía al 400 %) [medido en S8]. |
| Accesibilidad | El código es texto real. Propuesta: cada línea es un elemento de una lista ordenada, para que el lector anuncie «elemento 4 de 5» (equivale al número de línea) [sin verificar con NVDA y Narrador: es una prueba a mano pendiente; alternativa: `<pre>` con un botón «Ir a la línea»]. `translate="no"` y `spellcheck="false"`. Región con nombre: «Código del reto, 5 líneas». |

**CMP-16 Editor de código.** CodeMirror 6, cargado solo cuando hace falta (≤ 160 KB). Gramática de
Rust, números de línea, línea activa, cierre de paréntesis, historial y los diagnósticos de `rustc`
convertidos por línea y columna (nunca por posición en bytes, por las tildes). **Autocompletado
desactivado por defecto**: quien aprende tiene que escribir. `Tab` indenta con 4 espacios, como
`rustfmt` (hay que fijar `indentUnit`, porque CodeMirror trae 2), y **`Escape` seguido de
`Tab` saca el foco del editor**: con `setTabFocusMode`, ese modo dura hasta la siguiente tecla o hasta
perder el foco, y no los 2 s de serie [verificado en S4]. El texto de ayuda bajo el editor lo dice siempre. `Ctrl` + `Intro`
compila y prueba. Bajo el editor, la **barra de teclas de Rust** (`{ }`, `[ ]`, `&`, `&mut`, `::`,
`->`, `=>`, `;`, `" "`, `|`), útil con el teclado español y en pantallas táctiles. Línea de estado:
«Línea 4, columna 9». Al compilar, un anuncio educado con el resumen («2 errores y 1 nota al margen.
El primero, en la línea 4.») y un panel de diagnósticos con enlace a cada línea.

**CMP-17 Lámina y CMP-18 Manivela.** La lámina es un marco de cristal con título, un **escenario SVG que
genera el núcleo** (mostrador con bandejas y casilleros, consigna con taquillas, llaves, pases,
sellos, cintas de tiempo, rampas, cinta transportadora...), la narración del paso, el sello
**Simplificado** con lo que deja fuera y los enlaces «Ver como tabla» y «Qué significa cada forma».
Cada estado de la memoria se dibuja con **forma, color e icono** y se entiende en escala de grises.
El texto del SVG es texto real y crece con el tamaño elegido; el núcleo recalcula la disposición:
horizontal desde 480 px, vertical por debajo. La manivela agrupa «Al principio», «Paso atrás»,
«Reproducir» o «Pausar», «Paso adelante» (con icono de manivela, no de flecha) y «Hasta el final»,
un regulador de velocidad de 0,5× a 2× y el indicador «Paso 2 de 4». Es un grupo con nombre
(«Manivela: controles de la lámina»), no una barra de herramientas ARIA, para que `←` y `→` sigan
cambiando de paso. En el primer paso, «Paso atrás» y «Al principio» explican «Ya estás en el primer
paso». Los botones de la manivela no se animan: solo se hunden al pulsar.

**CMP-19 Selector de modo de color.** Cuatro teclas de baquelita en un grupo de botones de opción:
**Como el sistema** (luna y sol), **Según la hora** (reloj), **Noche** (luna) y **Día** (sol). En la
portada y la pausa va en versión compacta (solo iconos, cada uno con nombre accesible y etiqueta);
en Ajustes y en P03, con texto. El cambio se aplica al momento con un **fundido de 400 ms** de las
superficies (Completas), 120 ms (Reducidas) o instantáneo (Mínimas), nunca un parpadeo. Con «Como el
sistema» o «Según la hora», la ayuda dice cuál está activo: «Ahora: noche, como tu sistema» o
«Ahora: día, hasta las 20:00».

**Resto de componentes.**

| Componente | Lo esencial |
|---|---|
| CMP-06 Rango | Carné de papel con silueta, pañuelo, alias, título, rango con su sello y la barra de oficio (4.12.3). |
| CMP-07 Llave | Cabeza con ojal, caña y **de 0 a 3 dientes**; contorno de 1,5 px en el color del texto (de día, el latón solo daría 1,39:1 sobre el celadón); pulida con brillo; consolidada con grabado; estrellita si estuvo pulida; óxido con mancha, textura y palabra. Tamaños de 48, 24 y 16 px. Nunca se balancea. |
| CMP-08 Pilotos | Apagado (círculo de contorno), verde (círculo con ✓), ámbar de aviso (triángulo con !, la misma forma de aviso de 5.3.4), ámbar ocupado (círculo con reloj, por ejemplo «Compilando»), rojo (octógono con ✕). El rombo queda solo para las insignias secretas. 16 px en el HUD, 24 en la puerta. La alarma late **2 veces en un fallo y 3 en la alarma general, a 500 ms por latido** [canon K58]; con movimiento reducido queda fija. |
| CMP-12 Pestañas | Separadores de archivador: la elegida comparte superficie con su panel, con raya de latón de 3 px y peso 600 (no solo color). Activación automática en paneles ligeros y manual en los pesados (vista Ciudad, Código y Lámina en móvil). En móvil, si no caben, desplazamiento lateral **y** un botón «Más pestañas». |
| CMP-13 Fichas de papel | Escribano (banda de error o de éxito y sello del artículo), nota al margen (banda de aviso y letra a lápiz), parte de la inspectora (papel de libreta, banda gris azulada, linterna), chuleta (papel doblado). Radio 4, nivel de relieve más alto. |
| CMP-14 Etiqueta de equipaje | Cartón con un extremo cortado y un ojal con cordel que apunta al término (subrayado de puntos de latón). Al pasar el puntero o enfocar, solo la definición (`role="tooltip"`); al pulsar, un panel con la metáfora y «Abrir en el cuaderno». Se cierra con `Escape` sin mover el foco y no desaparece al pasar el puntero por encima (WCAG 1.4.13). |
| CMP-20 Interruptor | `role="switch"`, palanca de 52 × 32 px (zona de 52 × 44), con el estado escrito al lado («Sí» o «No»). |
| CMP-21 Regulador | Raíl grabado, mando de latón con forma de mando de radio (32 px, zona de 44), valor escrito al lado («125 %»); flechas, `Re Pág`, `Av Pág`, `Inicio` y `Fin`; `aria-valuetext` legible («125 por ciento»). |
| CMP-22 Placa | El `h1` de cada pantalla: latón con esquinas achaflanadas y dos tornillos, título en Besley 700 y línea secundaria en Archivo. La única mayúscula espaciada de todo el juego es la placa del fabricante, «FERRÁN Y CÍA.», que es decorativa. |
| CMP-23 HUD | `<header>` de 64 px (56 en móvil): placa, bolsa, monedas, pilotos, indicador del taller (escritorio), Cuaderno y Pausa, siempre en el mismo orden (WCAG 3.2.3). No es fijo en escritorio si la cerradura cabe sin desplazar; si la pantalla se desplaza, sí, con `scroll-padding-top`. |
| CMP-24 Bocadillo | Retrato (6 expresiones), nombre en Besley, texto de 18/28 px con 64 caracteres por línea como mucho, entre comillas angulares; banda izquierda con el color del personaje **y** su nombre escrito. |
| CMP-25 Ficha arrastrable | Papel con texto en Recursive y asa de agarre con nombre «Mover»; estados en la bandeja, cogida, colocada, correcta y «Sobra». Arrastrar nunca es la única forma. |
| CMP-26 Selector de seguridad | Tres teclas de baquelita: «Lo sé», «Creo que sí», «Lo dudo», con la etiqueta «Tu seguridad (opcional)» y la ayuda «Nos ayuda a saber qué repasar». |
| CMP-27 Ferro | El cangrejo de latón (64 px) con una etiqueta y «Entendido». No roba el foco ni tapa lo que señala. Con Completas camina de lado hasta el objetivo (600 ms) y levanta la pinza; con Reducidas aparece al lado; con Mínimas no aparece y el objetivo recibe un marco de latón fijo. |
| CMP-28 Subtítulos de sonido | Banda abajo a la izquierda con lo que suena entre corchetes («[la rueda encaja]», «[alarma]»), 16 px, como mucho 2 a la vez, 3 s cada uno. **Activados por defecto** [canon K62]. Ocultos al lector de pantalla (los eventos ya se anuncian con su texto). |
| CMP-29 Campo y terminal | Campo grabado, radio 6, etiqueta visible encima y ayuda debajo; el error, con ✕ y texto. La terminal del taller es una región `role="log"` que solo anuncia el resumen al terminar. |
| CMP-30 Enlaces | Latón **y** subrayado siempre. Los externos llevan el icono «sale fuera» y «(se abre en otra pestaña)» en su nombre. El texto dice el destino, nunca «aquí». |
| CMP-31 Línea de tranvía | Lista ordenada con la vía de latón (recorrido) y discontinua (por recorrer); discos de 32 px con anillo segmentado; filas de 56 px de alto. |
| CMP-32 Hoja inferior | Sube desde abajo, modal, con título, asa, «Cerrar» y contenido desplazable; se cierra también con el botón atrás o deslizando (nunca es la única forma). Alto máximo: 90 %. |
| CMP-33 Huecos de carga | Rectángulos grabados con la forma del contenido, **sin brillo animado**, solo si la carga pasa de 300 ms; con más de 2 s, «Cargando El Puerto...». |

[Detalle: biblioteca de componentes de UX](plan/secciones/ux-pantallas-y-componentes.md#4-biblioteca-de-componentes)
y [componentes firmados de la dirección creativa](plan/secciones/direccion-creativa.md#49-componentes-firmados).

---

## 4.13 *Layout* y puntos de corte

El ***layout*** es la disposición de las cosas en la pantalla. El juego usa una **retícula** de
columnas y la adapta a cada ancho. La regla que manda es que **el código decide**: su ventanilla
necesita 60 caracteres y el resto se coloca alrededor.

### 4.13.1 Retícula

| Nombre | Ancho de ventana | Columnas | Medianil | Margen lateral | Ejemplos |
|---|---|---|---|---|---|
| Móvil | menos de 600 px | 4 | 16 | 16 | Teléfonos en vertical (360 a 430) |
| Móvil ancho | 600 a 767 | 4 | 16 | 24 | Teléfonos en horizontal |
| Tableta | 768 a 1023 | 8 | 24 | 32 | Tableta en vertical |
| Escritorio estrecho | 1024 a 1279 | 12 | 24 | 32 | Tableta en horizontal, portátiles pequeños |
| Escritorio | 1280 a 1599 | 12 | 24 | 32 en la cerradura, 48 en el resto | Portátiles de 1280 a 1536 |
| Escritorio ancho | 1600 o más | 12 | 24 | Contenido de 1536 px como mucho, centrado | Monitores de 1920 o más |

**Medidas de lectura:** prosa (plan, explicaciones, fichas, bocadillos) con 64 caracteres por línea
como mucho; interfaz general, 72; lectura fácil, 56. Todo alineado a la izquierda salvo el dial, el
único elemento centrado en su columna. **Espaciado:** escala de 4 en 4 (4, 8, 12, 16, 24, 32, 48, 64
y 96 px); 24 entre zonas de una pantalla, 16 entre bloques de una zona.

**Dos mecanismos.** Las páginas cambian con *media queries* (según el ancho de la ventana). La
cerradura cambia con *container queries* o con un `ResizeObserver` que mide un carácter del código y
pone `data-disposicion="escritorio|tableta|movil"`, porque lo que decide su forma es el ancho del
código a la escala elegida, no el de la ventana. Las *media queries* no ven `--escala-texto`; por eso
el juego pone también un atributo de texto grande para las pantallas densas.

### 4.13.2 La regla de los 60 caracteres

Las líneas de código de los retos se diseñan para 60 columnas (la CI avisa desde 61 y da error desde
73). La ventanilla reserva ese ancho a la escala de texto elegida; la lámina se
queda con el resto si le llegan **360 px**; si no, baja.

| Código a | 60 caracteres | Margen y relleno | Ventanilla A |
|---|---|---|---|
| 16 px | 576 px | 88 px | 664 px |
| **18 px (por defecto)** | 648 px | 88 px | **736 px** |
| 22,5 px (texto al 125 %) | 810 px | 110 px | 920 px |
| 27 px (150 %) | 972 px | 132 px | 1104 px |

| Ventana | Ancho útil | Lo que queda para B con código a 18 px | Disposición |
|---|---|---|---|
| 1920 | 1536 | 776, limitado a 640 | Escritorio |
| 1440 | 1376 | 616 | Escritorio |
| 1366 | 1302 | 542 | Escritorio |
| 1280 | 1216 | 456 | Escritorio |
| 1280 con texto al 125 % | 1216 | 272 (menos de 360) | Tableta |
| 1024 | 960 | 200 (menos de 360) | Tableta |
| 390 | 358 | Ajuste de línea | Móvil (pestañas) |

(Cálculo con un ancho de carácter de 0,6 em en Recursive, que se medirá con la fuente real.) A 390 px
caben unos 37 caracteres a 16 px: las líneas largas se ajustan con sangría colgante. Se propone un
aviso de CI para líneas de más de 40 columnas en las paradas 0 a 4.

### 4.13.3 Disposiciones de la cerradura

```
Escritorio normal (código de hasta 8 líneas)        Escritorio alto (código de más de 8 líneas)
┌ HUD (64) ─────────────────────────────────────┐   ┌ HUD ──────────────────────────────────────┐
├────────────────────────────┬──────────────────┤   ├────────────────────────────┬──────────────┤
│ A. ventanilla (736)        │ B. mecanismo     │   │ A. ventanilla              │ B. dial (120)│
│                            │    (360 a 640)   │   │    (altura completa)       │    y ruedas  │
├────────────────────────────┤    ventanuco     │   │                            ├──────────────┤
│ C. tu respuesta            │    dial, ruedas  │   │                            │ C. respuesta │
│                            │    y resultado   │   │                            │              │
└────────────────────────────┴──────────────────┘   └────────────────────────────┴──────────────┘

Tableta (768 a 1279, o escritorio con texto grande)  Móvil (menos de 600)
┌ HUD ──────────────────────────────────────────┐   ┌ HUD (56) ──────────────┐
├───────────────────────────────────────────────┤   │ (•Código )( Lámina )   │
│ A. ventanilla (ancho completo)                │   │ A. ventanilla          │
├──────────────────────────────┬────────────────┤   │ C. respuesta           │
│ C. tu respuesta              │ B reducida:    │   │                        │
│                              │ dial y ruedas  │   ├────────────────────────┤
├──────────────────────────────┴────────────────┤   │ barra fija (72): dial, │
│ Resultado, ficha o lámina (aparece aquí y el  │   │ Probar combinación,    │
│ foco va a su título)                          │   │ Pedir pista            │
└───────────────────────────────────────────────┘   └────────────────────────┘
```

**Regla de altura.** A 1366 × 768 en el navegador (unos 657 px útiles) caben sin desplazar **8
líneas** en la disposición normal y **18** en la alta; en la aplicación de escritorio, unas 20. Por
encima, la ventanilla se desplaza por dentro con un indicador fijo («Hay 6 líneas más abajo»), y el
reto puede declarar qué líneas deben verse al empezar.

**Orden en el código de la página** (y por tanto de lectura y de foco): HUD, A, C, B. B está a la
derecha, pero se lee después de la respuesta porque antes de probar solo es eco; tras probar, el
foco salta al resultado.

### 4.13.4 Densidad, móvil y objetivos táctiles

| Tipo de pantalla | Espacio entre bloques | Alto mínimo de fila o control | Ejemplos |
|---|---|---|---|
| Lectura | 32 | (no aplica) | Plan del Jefe, cuaderno, resultado, fichas |
| Juego | 24 entre zonas, 16 dentro | 48 (opciones de respuesta) | Cerradura, repaso |
| Listas | 16 | 56 (filas del llavero, ajustes, paradas) | Ajustes, plano |
| Paneles laterales | 16 | 44 | Carrito, cuaderno en panel |

- **Teclado virtual:** con un campo enfocado, la barra inferior fija se oculta y la barra de teclas
  de Rust aparece encima del teclado.
- **Zonas seguras** del móvil respetadas en la barra inferior y en las hojas.
- **Orientación:** funciona en vertical y en horizontal; con menos de 500 px de alto, la barra
  inferior pasa a una columna lateral de 176 px.
- **Nada depende de pasar el puntero** ni de gestos de varios dedos: todo tiene botón.
- **Rendimiento:** si el navegador pide ahorrar datos, los fondos del plan del Jefe no se cargan a
  doble resolución [sin verificar en Safari].

| Elemento | Tamaño del objetivo |
|---|---|
| Botones, opciones, interruptores, filas | 44 × 44 como mínimo (56 con el ajuste), 8 px entre objetivos |
| Marcas del dial y pestillos de la portada (solo puntero, con equivalente) | 24 × 24 como mínimo |
| Términos del glosario dentro del texto | Excepción «en línea»; el área crece 4 px arriba y abajo |
| Números de línea seleccionables | 44 de ancho por el alto de la línea; el texto de la línea también se puede pulsar |

### 4.13.5 Capas y texto grande

| Capa (`z-index`) | Contenido |
|---|---|
| 0 | Pantalla |
| 10 | Barras superior e inferior fijas |
| 20 | Paneles laterales no modales (carrito, cuaderno en panel, ficha de distrito) |
| 30 | Hojas inferiores (móvil) |
| 40 | Avisos breves |
| 50 | Diálogos modales |
| 60 | Etiquetas de equipaje y consejos de Ferro |
| 70 | La apertura |
| 80 | Subtítulos de sonido (por encima de todo, también de la apertura) |

| Tamaño del texto | Qué cambia |
|---|---|
| 90 a 110 % | Nada estructural |
| 125 % | La cerradura pasa a la disposición de tableta en ventanas de menos de 1440 px |
| 150 % | Disposición de tableta hasta 1600 px; el HUD puede ocupar dos filas |
| 175 y 200 % | Disposición móvil (pestañas) por debajo de 1600 px; el dial crece para que sus números se lean; las tablas pasan a bloques apilados |

Ninguna caja con texto tiene altura fija. A 320 px de ancho (1280 px con zoom del 400 %) todo
funciona sin desplazamiento lateral, salvo la ventanilla de código con el ajuste de línea apagado a
propósito y la vista Ciudad (contenido en dos dimensiones, excepción de WCAG 1.4.10).

[Detalle: sistema de layout](plan/secciones/ux-pantallas-y-componentes.md#5-sistema-de-layout).

---

## 4.14 Modo noche y modo día

Quien juega pidió modo noche y día. En Revientacajas no es un simple cambio de colores: **es la misma
escena con otra luz**. De noche, esmalte verde botella bajo la farola y luz de sodio; de día, esmalte
celadón de oficina y luz de taller.

### 4.14.1 Cuatro formas de elegirlo

| Valor | Qué hace |
|---|---|
| **Como el sistema** (por defecto) | Sigue en vivo el modo claro u oscuro del sistema operativo |
| **Según la hora** | Día a partir de las 8:00 y noche a partir de las 20:00 (las dos horas se ajustan) |
| Noche | Siempre noche |
| Día | Siempre día |

Se elige en P03, en la portada, en la pausa y en Ajustes, Aspecto. «Automático» no se usa porque se
confunde con «según la hora» [canon K54].

### 4.14.2 Cómo funciona por dentro

1. **Arranque sin destello.** Un pequeño script externo (`tema-inicial.js`) lee los ajustes
   guardados y el sistema **antes de que se pinte nada**, y pone en `<html>` los atributos
   `data-tema="noche|dia"`, `data-movimiento="completo|reducido|ninguno"`, `data-contraste`,
   `data-daltonismo`, `data-fuente`, `data-esmalte` y la variable `--escala-texto` [canon K51 y K52].
2. **Un solo sitio por color.** Cada color de tema se declara una vez con `light-dark(día, noche)`,
   que todos los navegadores actuales entienden desde mayo de 2024; así el modo funciona incluso
   antes de que cargue el JavaScript:

```css
:root {
  color-scheme: light dark;              /* sin atributo, manda el sistema */
  --esmalte: light-dark(#D8E4DC, #16332C);
  --laton:   light-dark(#7A5A10, #E2BC5E);
  --mem-mutable: light-dark(#A4470F, #F4975A);
}
:root[data-tema="noche"] { color-scheme: dark; }
:root[data-tema="dia"]   { color-scheme: light; }
```

3. **El cambio se ve como una lámpara:** fundido de 400 ms de las superficies (120 ms con Reducidas,
   instantáneo con Mínimas), nunca un parpadeo.

### 4.14.3 Lo que cambia y lo que no

| Pieza | De noche | De día |
|---|---|---|
| Fondo y paneles | Verde botella `#16332C` y `#1F433A` | Celadón `#D8E4DC` y `#EEF4EF` |
| Texto | Marfil `#F1E8CF` (11,13:1) | Tinta verde `#13281F` (11,88:1) |
| Acento interactivo | Latón `#E2BC5E` | Bronce `#7A5A10` (4,87:1, AA; de día no se usa en el texto `t-nota` de 14 px) |
| Ventanilla de código y láminas | Pizarra `#0F2621` | `#F6F9F4` |
| **Objetos que no cambian** | La esfera del dial (marfil), las placas de latón, la puerta de la portada y el estuche de terciopelo se quedan igual: son objetos y conservan su material con cualquier luz | Igual |
| Renders 3D | Versión de noche | La misma escena con luz de taller (no un plano técnico) |
| Luz de la apertura y de los pestillos | Luz de sodio `#F6C66B` | La luz de una ventana, más neutra |
| Relieve | Sombras teñidas de verde oscuro | Sombras teñidas de tinta, más suaves |

| Portada de noche | Portada de día |
|---|---|
| ![Portada de noche](plan/maquetas/capturas/portada-noche.png) | ![Portada de día](plan/maquetas/capturas/portada-dia.png) |

### 4.14.4 Variantes que se combinan con el modo

| Variante | Noche | Día |
|---|---|---|
| **Contraste alto** | Fondo `#0C221C`, texto blanco (16,65:1), acento `#FFD866` (12,10:1) | Fondo blanco, texto `#06140F` (18,84:1), acento `#5A3E00` (9,89:1) |
| **Colores para daltonismo** (rojo y verde) | Éxito en marfil `#F1E8CF` con el círculo ✓; error naranja `#F4975A` con el octógono, solo fuera de las láminas; aviso `#F2D35B`; información en marfil | Éxito en tinta `#13281F` con el círculo ✓; error `#A4470F` con el octógono, solo fuera de las láminas; aviso `#6E5A00`; información en tinta |
| **Esmalte de la interfaz** (mercado) | «Azul telégrafo»: `#172C3D`, `#203A50`, `#0F2130` | «Gris acero»: `#DCE2E4`, `#F0F3F4`, `#F7F9FA` |

Con **contraste alto**: sin superficies intermedias (paneles con borde de 2 px), sin texturas ni
fondos ilustrados ni degradados del latón, trazos de 2,5 px en pilotos y estados de memoria, fichas
con borde completo, la esfera del dial blanca y la linterna como un recuadro. Con el **contraste del
sistema de Windows** (`forced-colors`), se respetan los colores del sistema; como los relieves
desaparecen en ese modo, todos los botones y paneles llevan además un borde transparente que el
sistema pinta, y las láminas mantienen sus formas (sólido, discontinuo, doble, rayado, punteado). Con
**colores para daltonismo**, cambian los semánticos de éxito, error, aviso e información; los estados
de la memoria no cambian (ya están elegidos para daltonismo) y el óxido conserva su textura. Como el
naranja del error coincidiría con el pase de obra (`--mem-mutable`), **dentro de las láminas no se
usa color semántico en este modo**: el error se dibuja con el octógono en el color del texto, y el
éxito ya no es azul, para no confundirse con el pase de visita (`--mem-compartido`) **[canon K88]**.
El guion de 4.15.7 comprueba que ningún semántico del modo coincida con un `--mem-*`. «Azul y
amarillo» llegará cuando su paleta esté diseñada y verificada [canon K64].

### 4.14.5 Dónde entran el 2D y el 3D en la interfaz

La regla es la del capítulo 5: **lo que enseña es 2D** (paneles, botones, HUD, menús, ajustes,
iconos, insignias, logo, láminas y retratos: nítido, accesible y cambia de modo con los tokens) y
**lo que emociona es 3D de Blender** renderizado a imagen (la puerta de la portada y la de cada caja,
con el dial y las ruedas en SVG encima, la apertura de 24 fotogramas, la vista Ciudad, los fondos del
plan del Jefe y Ferro). La tabla completa, pieza a pieza y con su porqué, está en
[5.9.1](#591-qué-se-hace-con-cada-técnica).

| Render frontal de la caja fuerte sin dial (base de la zona B) | La misma caja en su vista de héroe, de noche |
|---|---|
| ![Render de Blender de la puerta de la caja fuerte sin dial: sobre él se pinta el dial en SVG](plan/arte/renders/caja-fuerte_frontal-sin-dial_noche_960x1200.png) | ![Render de héroe de la caja fuerte de noche, estilo vitrina esmaltada](plan/arte/renders/caja-fuerte_heroe_noche_1600x1000.png) |

[Detalle: tokens de color](plan/secciones/direccion-creativa.md#41-color),
[2D frente a 3D](plan/secciones/direccion-creativa.md#7-2d-frente-a-3d) y
[paleta canónica](plan/canon.md#d13-paleta-tipografía-forma-y-movimiento).

---

## 4.15 Accesibilidad: WCAG 2.2 AA y lectura fácil

### 4.15.1 Compromiso

- **Objetivo:** WCAG 2.2 nivel AA en la web y en escritorio, más varios criterios AAA voluntarios.
- **Alcance:** todo el juego, incluidas las láminas, los minijuegos, el editor, la apertura, la
  pregunta de los datos de uso, P37 y P38 (4.11.8) [usuario U04]. Lo que
  no puede ser accesible por naturaleza (la vista Ciudad como imagen) tiene una alternativa completa
  (la vista Plano).
- **Quién lo vigila:** la CI pasa `axe` en cada cambio y hay una revisión manual por versión.

### 4.15.2 Cómo se cumplen los criterios

| Criterio (nivel) | Cómo se cumple en Revientacajas |
|---|---|
| 1.1.1 Contenido no textual (A) | Láminas con `role="img"`, título, descripción, narración y tabla. Retratos con texto alternativo vacío (el nombre ya está escrito) o con la expresión si informa. Insignias con nombre, metal y condición en texto. Renders de fondo, decorativos. |
| 1.2 Multimedia (A y AA) | No hay vídeo con información. La apertura no tiene información esencial: su resultado se anuncia en texto. Todo sonido con información tiene subtítulo y equivalente visual. |
| 1.3.1 Información y relaciones (A) | Encabezados reales (la placa es el `h1`), listas (paradas, líneas de código, ruedas), tablas con cabeceras (T07, T10, expediente), grupos de opciones con su pregunta como nombre. |
| 1.3.2 Secuencia (A) | Orden del código: HUD, código, respuesta, mecanismo. Paradas en orden numérico también en la vista Ciudad. |
| 1.3.4 Orientación (AA) | Vertical y horizontal. |
| 1.3.5 Propósito de la entrada (AA) | Alias con `autocomplete="nickname"`; no se piden más datos personales. |
| 1.4.1 Uso del color (A) | Forma, icono y palabra en pilotos, fichas, estados de memoria, llaves, enlaces y pestañas. |
| 1.4.2 Control del audio (A) | El audio arranca tras el primer gesto; `M` silencia; volúmenes separados; silencio al cambiar de ventana. |
| 1.4.3 y 1.4.6 Contraste (AA y AAA) | 1.4.3 (AA): todo el texto llega a 4,5:1 o más. 1.4.6 (AAA): solo el texto principal, por encima de 11:1 en los dos modos; el secundario y los acentos se quedan en AA (de día, el secundario `#3D584D` da 5,94:1 y el bronce 4,87:1). Regla de diseño: de día, el bronce no se usa en el texto `t-nota` de 14 px. Nunca texto directamente sobre un render: siempre sobre esmalte o papel. |
| 1.4.4 Tamaño del texto (AA) | Ajuste de 90 a 200 % y zoom de la ventana en escritorio. |
| 1.4.5 Imágenes de texto (AA) | Todo el texto es texto real, también en láminas y placas; solo el logo fileteado es imagen (con texto alternativo). |
| 1.4.10 Reajuste (AA) | Funciona a 320 px de ancho. |
| 1.4.11 Contraste no textual (AA) | Bordes de controles a 3:1 o más; aguja del dial en bronce; contorno de las llaves; anillo de foco; estados de memoria a 3:1 sobre la pizarra. |
| 1.4.12 Espaciado del texto (AA) | Nada se corta con el espaciado amplio (interlineado 1,5 o más, letras 0,12 em, palabras 0,16 em). |
| 1.4.13 Contenido al pasar el puntero (AA) | Las etiquetas de equipaje se cierran con `Escape`, admiten el puntero encima y persisten. |
| 2.1.1 y 2.1.2 Teclado y sin trampas (A) | Todo se juega con teclado, también ordenar, minijuegos, vista Ciudad y lámina; el editor se deja con `Escape` y `Tab`. |
| 2.1.4 Atajos de una tecla (A) | Se pueden apagar y reasignar; no funcionan dentro de campos. |
| 2.2.1 y 2.2.3 Tiempo (A y AAA) | No hay límites de tiempo por defecto. La ronda del sereno es opcional, se puede pausar y alargar hasta ×3. Los avisos con acción no desaparecen solos. |
| 2.2.2 Pausar, detener, ocultar (A) | Nada se mueve solo más de 5 s salvo «Reproducir» de la lámina (con «Pausar») y los créditos con «Desplazar solo» (apagado por defecto, con «Pausar»). |
| 2.3.1 Destellos (A) | Como mucho 2 latidos por segundo y en áreas pequeñas; la luz de la apertura es un fundido único; nada parpadea. |
| 2.3.3 Animación por interacciones (AAA) | Tres niveles de animación. |
| 2.4.1 Saltar bloques (A) | «Saltar al código» y «Saltar a tu respuesta» en la cerradura; «Saltar al contenido» en el resto. |
| 2.4.2 Títulos (A) | Título por pantalla y por rueda. |
| 2.4.3 Orden del foco (A) | Sigue el orden de lectura; tras probar, el foco va al resultado; al cerrar una capa, vuelve a su origen. |
| 2.4.4 y 2.4.6 Enlaces, encabezados y etiquetas (A y AA) | El texto del enlace dice el destino; los externos lo avisan; encabezados descriptivos («Tu respuesta», «Ficha del Escribano: artículo E0382»). |
| 2.4.5 Múltiples vías (AA) | Plano, menú de portada, cuaderno con búsqueda y enlaces desde llavero e insignias a sus distritos. |
| 2.4.7, 2.4.11 y 2.4.13 Foco (AA y AAA) | Anillo de latón de 3 px separado 2 px, siempre visible, nunca tapado por barras fijas, avisos ni paneles. |
| 2.5.1, 2.5.2 y 2.5.7 Puntero y arrastre (A y AA) | Sin gestos de varios dedos; activación al soltar; todo lo arrastrable se hace también con toques. |
| 2.5.3 Etiqueta en el nombre (A) | El nombre accesible empieza por el texto visible («Pedir pista» y «Pedir pista al Tuerto»). |
| 2.5.5 y 2.5.8 Tamaño del objetivo (AAA y AA) | 44 px en general; 24 px en marcas del dial y pestillos, que tienen equivalente. |
| 3.1.1 y 3.1.2 Idioma (A y AA) | Página en español; mensajes de `rustc`, pánicos y términos en inglés con `lang="en"`, para que el lector los pronuncie en inglés. |
| 3.1.3, 3.1.4 y 3.1.5 Palabras, abreviaturas y nivel de lectura (AAA) | Glosario con etiqueta de equipaje en cada término técnico la primera vez; modo de lectura fácil. |
| 3.2.1 y 3.2.2 Foco y entradas (A) | Enfocar no navega ni prueba nada; elegir una opción no la prueba (hace falta «Probar combinación»). |
| 3.2.3, 3.2.4 y 3.2.6 Coherencia (AA y A) | HUD con el mismo orden siempre; un nombre y un icono por función; la ayuda siempre en el mismo sitio. |
| 3.3.1 a 3.3.4 Errores (A y AA) | Errores de entrada junto al campo con icono y texto; cada mensaje dice cómo arreglarlo; borrar y sustituir partidas, con confirmación y copia. |
| 3.3.7 y 3.3.8 Entrada redundante y autenticación (A y AA) | La combinación elegida se conserva al abrir el carrito o tras un error; no hay inicio de sesión. |
| 4.1.2 y 4.1.3 Nombre, función, valor y mensajes de estado (A y AA) | Componentes nativos o de bits-ui con sus roles y estados; regiones de anuncios para resultado, avisos, narración y compilación. |

### 4.15.3 Explicaciones visuales accesibles

Cada **lámina** tiene: narración obligatoria en cada paso (propuesta de regla de la CI: un paso sin
narración no se publica; máximo 160 caracteres), mostrada como subtítulo y anunciada; **vista de
tabla** completa; descripción del estado en el SVG («Bandeja de main: botin, movido; maletin, dueña
de la taquilla 08, que contiene "lingotes"»); paso a paso manual por defecto; ningún parpadeo (los
halos son contornos fijos); sincronía con el código (la línea actual lleva `aria-current="step"` y se
anuncia primero la línea y luego la narración); y forma, icono y palabra en todos los estados. Los
**minijuegos** se juegan enteros con teclado y anuncian cada movimiento. **La apertura** se salta
con cualquier tecla y su resultado se anuncia una vez.

### 4.15.4 Lector de pantalla

**Regiones de la cerradura:** `header` (HUD), `main` con el `h1` (placa), «Código del reto», «Tu
respuesta» (`h2`), «Mecanismo» o «Resultado» (`h2`) y `aside` para el carrito y el cuaderno en panel.

**Un solo anunciador.** Dos regiones creadas al arrancar y reutilizadas: una educada
(`aria-live="polite"`) y una urgente (`role="alert"`, solo para errores que bloquean). El **director**
de la interfaz escribe en ellas, en orden, a partir de los eventos del núcleo:

| Evento del núcleo | Animación | Sonido | Anuncio |
|---|---|---|---|
| Explicación lista, acierto | La rueda encaja | `rueda_alineada` | «La rueda encaja. +15 monedas a la bolsa.» |
| Explicación lista, fallo | Piloto rojo | `escribano_rechaza` | «Esta vez no. Ha saltado la alarma. Alarmas: 2 de 3.» |
| Caja abierta | Apertura corta | `cerca_cae`, `puerta_abre` | «Caja abierta. Botín: 68 monedas.» |
| Caja del distrito abierta (`CajaDistritoAbierta`) [canon K73] | Apertura completa | Secuencia completa | «Caja del distrito abierta. Pestillo 5 retirado.» |
| Insignia conseguida | Aviso, y la insignia que se clava en el resumen | `insignia` | «Insignia conseguida: Esta vez sí.» |
| Rango nuevo | En el resumen | (ninguno) | «Nuevo rango: Oído de estetoscopio.» |
| Refuerzo de Reme (`RefuerzoReme`) | Bocadillo de Reme | (ninguno) | «Reme te ofrece un refuerzo: lámina, ejemplo resuelto y un reto sin alarma.» |
| Cambio de pantalla | (ninguna) | (ninguno) | El foco va al `h1`, que se lee solo; si no cambia (rueda siguiente), «Rueda 4 de 5» |
| Paso de lámina | Lo que cambia | Tic de la manivela | «Línea 7. La llave de la taquilla 08 pasa de botin a maletin.» |
| Resultado del taller | Pilotos | Sello o campanilla | «No compila: 1 error en la línea 4.» o «4 de 4 pruebas pasan.» |

Con animaciones mínimas, el director aplica los eventos de golpe y solo anuncia. **Consejo para leer
código** (en P03, plegado, y en el cuaderno): «Si usas NVDA, sube el nivel de puntuación a "Todo"
mientras lees código, para oír cada llave y cada punto y coma.» **Matriz de pruebas:** NVDA con
Firefox y Chrome; Narrador con Edge y con la aplicación de escritorio; VoiceOver en iOS; TalkBack en
Android; JAWS si se puede.

### 4.15.5 Teclado

Antes de cada versión se recorre el prólogo y un distrito **solo con teclado**. Orden de foco en la
cerradura: enlaces de salto, Cuaderno, Pausa, código (si tiene huecos o se desplaza), pregunta y
opciones (un solo punto de tabulación por grupo), seguridad, «Probar combinación», «No lo sé
todavía», «Pedir pista al Tuerto»; tras probar, el resultado y sus botones. La primera vez, bajo los
botones aparece el atajo («Atajo: Intro»). La detección de uso del teclado solo decide si Ferro da el
consejo de teclado o el de puntero; **nunca** oculta el foco.

### 4.15.6 Modo de lectura fácil

**Qué es.** Un ajuste («Lectura fácil: textos más cortos y directos») que cambia la presentación y,
donde haya versión, el contenido. Se inspira en la norma **UNE 153101:2018 EX** de Lectura Fácil, que
incluye validar los textos con personas lectoras. Hasta que una muestra se valide así, el juego **no
usa el logotipo europeo de Lectura Fácil** ni dice que sus textos lo sean: «lectura fácil» describe
el ajuste.

| Cambio de presentación (siempre) | Detalle |
|---|---|
| Fuente | Atkinson Hyperlegible Next en toda la interfaz, también en los títulos |
| Espaciado | Interlineado 1,7, párrafos con doble espacio, palabras a 0,16 em |
| Medida | 56 caracteres por línea |
| Sin cursivas | Los términos en inglés, en letra normal: «préstamo (en inglés, borrow)» |
| Una instrucción visible | Bajo cada pregunta: «Elige una opción. Después pulsa “Probar combinación”.» |
| Iconos siempre con palabra | También en móvil y en el HUD |
| Menos ornamento | Sin texturas ni fondos ilustrados detrás del texto |
| Leer en voz alta | Botón junto a cada bloque de texto, con las voces en español del sistema [sin verificar en WebView2; si no hay voz en español, el botón no aparece] |
| Menos decisiones | Selector de seguridad oculto |

**Cambios de contenido** (donde exista versión fácil): el plan del Jefe, los enunciados, las
explicaciones, las fichas del Escribano y las narraciones pueden tener un campo `facil` en el
contenido. Pautas: frases de 20 palabras como mucho, una idea por frase, sujeto, verbo y complemento,
voz activa, presente, sin dobles negaciones, números en cifras y sin porcentajes («3 de 4»), y la
metáfora siempre con su explicación literal («La llave es el permiso para usar el valor»). Si un
texto no tiene versión fácil, se muestra el normal con la presentación fácil, y Ajustes informa de la
cobertura («Hay textos fáciles en 7 de los 16 distritos»).

### 4.15.7 Pruebas

| Prueba | Cuándo | Herramienta | Criterio de éxito |
|---|---|---|---|
| Automática | Cada cambio | `axe` dentro de recorridos de Playwright, en noche, día, contraste alto, movimiento reducido, texto al 200 % y 320 px | 0 problemas |
| Compilador | Cada cambio | `svelte-check` (avisos de accesibilidad) | 0 avisos |
| Contraste de tokens | Al cambiar tokens | Script de contraste (WCAG 2.x y simulación de daltonismo) | Sin regresiones |
| Teclado | Cada versión | Manual | Prólogo y un distrito sin ratón |
| Lectores de pantalla | Cada versión | La matriz de 4.15.4 | Un reto de cada tipo resuelto y una lámina recorrida |
| Contraste del sistema | Cada versión | Temas de contraste de Windows | Bordes, foco, pilotos y láminas visibles |
| Personas | Tus sesiones de prueba (7.6.8) [usuario FP9] | Tú, como principiante; no hay probadores externos, así que la dislexia y la baja visión se prueban con los ajustes de lectura y de zoom en las auditorías manuales | Ninguna tarea bloqueada; ninguna lámina que anotes como confusa llega a publicarse sin rediseñar |

Los recorridos de `axe` y las capturas de la regresión visual cubren también, de noche y de día, la
pregunta de los datos de uso, el ajuste, P37 y P38 con la opción encendida [usuario U04] y los
estados de la versión temprana (la placa de P01, «Sin servicio todavía» en P05 y P06, la variante
de P15 y «Esta versión» en P24) [usuario U05]. Lo piden los criterios A4, A9 y A18 de H1 (7.4.4).

[Detalle: accesibilidad en UX](plan/secciones/ux-pantallas-y-componentes.md#6-accesibilidad-wcag-22-aa-y-modo-de-lectura-fácil)
y [compromisos canónicos](plan/canon.md#d16-accesibilidad).

---

## 4.16 Lo que la interfaz no hace (revisión contra los diseños genéricos)

| Diseño genérico | Dónde había riesgo | Qué hace el juego en su lugar |
|---|---|---|
| Fondo crema, títulos con serifa y acento terracota | Fichas de papel y telegramas | El papel es la superficie de esmalte con textura al 4 %; el sello es granate de esmalte; el título de la ficha es una frase llana y el artículo va en un sello aparte. El marfil queda para la esfera del dial y el texto de noche. |
| Negro con un solo acento neón | La paleta provisional de la arquitectura | Esmalte verde botella y tres metales con papeles distintos; el tono más oscuro es la pizarra verde `#0F2621`, nunca negro puro. |
| Kit de tarjetas iguales con la misma sombra gris | Partidas, paradas, insignias, llavero, carrito, expediente | Casilleros de una pared, una línea de tranvía, un estuche con huecos, aros de llaves, filas de una caja de herramientas y renglones de expediente. Relieve teñido, nunca sombra gris. |
| Etiquetas en mayúsculas espaciadas sobre los títulos | Panel de resultado, placa del fabricante | Subtítulos en minúscula de frase y sin números («La respuesta», «Por qué»). La única mayúscula espaciada es «FERRÁN Y CÍA.». |
| Metadatos separados con puntos medios y títulos «Palabra, raya, fragmento» | Títulos de ventana y de fichas | Frases con punto: «El Puerto. Caja fuerte 2. Rueda 3 de 5. Revientacajas». |
| Monoespaciada para etiquetas | Teclas de atajo, cifras del HUD, números de taquilla | Teclas de baquelita en Archivo; cifras tabulares en Archivo. Recursive solo para código y nombres de variables. |
| Flechas en los botones | «Pista», «Anterior», «Paso adelante» | Ningún botón lleva flechas tipográficas; «Paso adelante» lleva el icono de la manivela. |
| Numerar lo que no es secuencia | Bloques del resultado, secciones de Ajustes | Solo se numera lo que es orden real: paradas, opciones (tecla y posición del dial), ruedas, números de la combinación, escalera de pistas, orden de lectura de un error y páginas del plan. |
| Carga con brillo que recorre | Estados de carga | Huecos grabados quietos. |
| Confeti o celebración genérica | Insignia conseguida, caja abierta | La celebración es mecánica y del mundo (la cerca cae, los pestillos se retiran, la insignia se clava) y ocurre en un solo sitio: la apertura. |
| Animación repartida por todas partes | Plano, llavero, expediente | Todo eso es quieto: las llaves no se balancean, el tranvía no cruza la pantalla y la lluvia de la portada solo se oye. La audacia queda en el dial y en la apertura. |
| Banner de consentimiento que empuja a aceptar | La pregunta de los datos de uso [usuario U04] | Un panel dentro del plano, después del prólogo, una vez por partida: «Compartir datos de uso» y «Ahora no» con el mismo componente y el mismo tamaño, sin colores de «recomendado», sin cuenta atrás, sin premio y apagado por defecto. Sin *cookies* ni banner en la portada (4.11.8). |

[Detalle: revisión de UX](plan/secciones/ux-pantallas-y-componentes.md#8-revisión-contra-los-defaults-genéricos)
y [autocrítica de las maquetas](plan/secciones/maquetas.md#9-autocrítica-qué-se-vio-en-las-capturas-y-qué-se-corrigió).

---

## 4.17 Pendientes de este capítulo

**Trabajo de diseño que queda (Fase P y H1):**

| Pendiente | Qué falta | Quién lo cierra |
|---|---|---|
| Fichas nuevas | P33 a P36 y P08.17 a P08.19 tienen aquí su primera ficha; falta llevarlas a la sección de UX con sus estados completos y maquetar al menos el mercado y el golpe del día | UX, en la Fase P |
| Maquetas desfasadas | Aplicar la lista e.6 del canon a `portada.html`, `plano.html`, `reto-compila.html`, `lamina-ownership.html`, `logros.html` y `ajustes.html`, y rehacer las capturas. Rehacer `portada.html` con el menú agrupado completo (4.4.1) y capturarla también a 390 px. Rehacer las capturas de reto y de lámina con los colores de código nuevos (5.3.6) | Maquetas, en la Fase P |
| Pantallas sin maquetar | La apertura, el plan del Jefe, el cuaderno, el llavero, el repaso, la vista Ciudad, el taller, los créditos y la portada sin partida | Maquetas y arte, en H1 y H2 |
| T03 con más de dos motivos por lado | Confirmar la regla propuesta (dial de dos sectores hasta dos motivos por lado; forma secuencial si hay más) | Temario y motor |
| Aviso de tiempo en la ronda del sereno | Confirmar el único aviso al lector de pantalla a los 10 segundos | UX, con pruebas de personas [usuario U18] |
| Duración de la cámara final | El canon fija 2,6 s para la apertura completa, también en la cámara; si arte necesita más para retirar los 15 pestillos uno a uno, se reabre | Dirección creativa y arte |
| Retos largos | Los retos de 25 a 35 líneas (paradas 7 a 15) y los de 60 de las cajas del distrito no caben sin desplazar a 1366 × 768: aceptar el desplazamiento con indicador o pasar el código a 16/24 | Temario |
| Aviso de líneas de más de 40 columnas en las paradas 0 a 4 | Regla de CI propuesta | Temario y motor (`xtask`) |
| Narración obligatoria en las láminas, máximo 160 caracteres | Regla de CI propuesta | Motor (`xtask`) |
| Campo `facil` del contenido | Formato y cobertura mínima para la 1.0 | Temario y motor |
| Eventos que la interfaz necesita | `RuedaVuelve`, `LlaveCambia`, `PistaUsada` y `RefuerzoReme` en la frontera del núcleo (sin `DeudaTuerto`) | Arquitectura |
| Arte de interfaz | Dial SVG, puerta con 15 pestillos por capas y zonas pulsables, pared de casilleros, estuche, carné, versión de los renders para contraste alto y los 118 dibujos de insignia | Arte |
| Datos de uso [usuario U04] | Maquetar la pregunta en el plano (escritorio y 390 px), el ajuste, P37 y P38 con sus estados (sin conexión, lote rechazado, recogida cerrada, prueba, vacío) y la versión de lectura fácil; preparar la prueba de comprensión de la pregunta para la ronda R1 (A18) | UX y maquetas, en H1 (AP26) |
| Versión temprana en abierto [usuario U05] | Maquetar la placa de P01, el estado «Sin servicio todavía» de P05 y P06 (la tablilla), la variante de P15 y el apartado «Esta versión» de P24, de noche y de día | UX y arte, en H1 (AP25) |

**Comprobaciones técnicas pendientes [sin verificar]** (spikes, sobre todo S8 de accesibilidad):
código como lista ordenada con NVDA y Narrador (la prueba a mano sigue pendiente, 7.6.6); la firma de la
salida del editor en CodeMirror ya está confirmada: `setTabFocusMode(to?: boolean | number)`
[verificado en S4];
`calc()` con `ch` en *container queries* (hay alternativa con `ResizeObserver`); voces en español de
la síntesis de voz dentro de WebView2; fiabilidad de detectar el uso del teclado; zoom de la ventana
en Tauri y su incidencia conocida al recargar; condiciones de uso del logotipo de Lectura Fácil;
nombres de los ajustes de puntuación en JAWS y Narrador; ahorro de datos en Safari; métrica real del
ancho de carácter de Recursive.

**Decisiones del usuario que tocan la interfaz.** Tomadas el 16-12-2026: U03 = (a) [usuario U03],
paradas 0 a 2 (las pantallas y las 12 insignias de H1); U04 = (b) [usuario U04], datos de uso
anónimos opcionales (la pregunta, el ajuste, P37 y P38, en 4.11.8); y U05 = (c) [usuario U05], el
MVP en el dominio principal (la placa «Versión temprana 0.1», «Esta versión» en Créditos, «Sin
servicio todavía» en P05 y P06, la variante de P15 y el enlace «Jugar al modo clásico (terminal)»,
paquete AP25). Pendientes: U11 (firma del instalador: texto de P33 sobre SmartScreen), U16 (sin
voces: no se muestra el regulador «Voces y murmullos»), U17 (recordatorio de repaso en escritorio) y
U18 (la ronda del sereno en la 1.0).
