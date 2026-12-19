# UX, pantallas y componentes

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Revientacajas: el golpe del siglo**, el videojuego para aprender Rust jugando.
> Sección del plan maestro: arquitectura de información, flujos, catálogo completo de pantallas y
> superposiciones, biblioteca de componentes, sistema de *layout*, accesibilidad WCAG 2.2 AA,
> modo de lectura fácil y ajustes de interfaz.
>
> Redactado el 16 de diciembre de 2026. Fuentes de verdad: `arquitectura-decision.md` (C+),
> `direccion-creativa.md` («Esmalte y pan de oro») y `pedagogia-temario.md` (temario, tipos de reto,
> Leitner). Marcas usadas:
>
> - **[verificado]**: comprobado en la fuente original en esta sesión (enlaces en §10).
> - **[sin verificar]**: recomendación razonable que hay que confirmar antes de implementarla.
> - **[depende: mecánicas]**, **[depende: temario]**, **[depende: arte]**: la interfaz está
>   diseñada, pero el número o la regla exacta la fija otra sección.
> - **[desviación Dn]**: cambio respecto a una sección decidida; justificado en §1.4.

---

## Índice

0. [Resumen de decisiones de UX](#0-resumen-de-decisiones-de-ux)
1. [Fuentes, vocabulario único y desviaciones propuestas](#1-fuentes-vocabulario-único-y-desviaciones-propuestas)
2. [Arquitectura de información y navegación](#2-arquitectura-de-información-y-navegación)
3. [Catálogo de pantallas y superposiciones](#3-catálogo-de-pantallas-y-superposiciones)
4. [Biblioteca de componentes](#4-biblioteca-de-componentes)
5. [Sistema de *layout*](#5-sistema-de-layout)
6. [Accesibilidad WCAG 2.2 AA y modo de lectura fácil](#6-accesibilidad-wcag-22-aa-y-modo-de-lectura-fácil)
7. [Ajustes de interfaz y su efecto en cada componente](#7-ajustes-de-interfaz-y-su-efecto-en-cada-componente)
8. [Revisión contra los *defaults* genéricos](#8-revisión-contra-los-defaults-genéricos)
9. [Pendientes y dependencias con otras secciones](#9-pendientes-y-dependencias-con-otras-secciones)
10. [Fuentes y verificación](#10-fuentes-y-verificación)

---

## 0. Resumen de decisiones de UX

| # | Tema | Decisión |
|---|---|---|
| U1 | Primera vez | **Dos pantallas hasta jugar**: portada → «Antes de subir al tren» (alias opcional y tres ajustes de lectura ya rellenos con los del sistema) → prólogo jugable. Sin registro, sin correo, sin muro de tutorial. Las explicaciones de interfaz llegan cuando hacen falta, de la mano de Ferro. |
| U2 | Unidad de juego | **Distrito → cajas → ruedas.** Una rueda es un reto; una caja agrupa de 6 a 10 ruedas (lo que el temario llama «golpe»); la última caja de cada distrito es **la caja del distrito** (el «jefe»). Alinear todas las ruedas habilita **Girar la manivela**: la apertura. |
| U3 | Pantalla de reto | Tres zonas fijas: **ventanilla de código** (izquierda), **lámina** (derecha) y **respuesta con el dial** (abajo). El ancho del código lo manda el contenido: **60 caracteres** a 18 px. Si no cabe la lámina al lado (mínimo 360 px), baja; en móvil pasa a una pestaña. |
| U4 | El dial | Es el héroe. La respuesta real es un **grupo de botones de opción** accesible; el dial es su eco mecánico (gira en saltos de trinquete) y también se puede pulsar. Las respuestas de varios pasos (por ejemplo, «¿compila?» y después «¿por qué?») son **combinaciones de varios números**: el dial gira a derechas para el primero y a izquierdas para el segundo, como una caja de verdad. |
| U5 | Fallar | Siempre se ve **por qué**. La rueda fallada no se pierde: **vuelve más tarde en la misma caja con otro código** del mismo concepto (Leitner del temario). Nada de «vidas» ni de empezar la caja de cero. |
| U6 | Pistas | El carrito del Tuerto se despliega **sin tapar el código**: estetoscopio, rayos X, chuleta y silenciador, en orden. Nunca se bloquean por falta de botín. |
| U7 | Movimiento | Audacia en dos lugares que son el mismo objeto: **el dial** y **La apertura**. Todo lo demás se mueve solo en respuesta a una acción y tiene versión reducida y mínima. |
| U8 | Accesibilidad | WCAG 2.2 AA completo y varios AAA voluntarios (contraste 7:1 en el texto principal, foco de 3 px, objetivos de 44 px, animación de interacciones desactivable). Cada lámina tiene **narración paso a paso y vista de tabla**. Modo de **lectura fácil** inspirado en UNE 153101:2018 EX. |
| U9 | Ajustes | Se leen **antes** de pintar nada (sin destello de tema). Vista previa en vivo. Todo ajuste dice en una línea a qué afecta. |
| U10 | Vocabulario | Un nombre por cosa y un verbo por acción en todo el juego (tabla en §1.2). |

---

## 1. Fuentes, vocabulario único y desviaciones propuestas

### 1.1 Cómo se concilian las tres secciones decididas

Las tres secciones llegaron en paralelo y usan nombres distintos para lo mismo. La regla que sigue
este documento:

1. **Mundo, nombres, tokens, tipografía y movimiento**: manda `direccion-creativa.md`.
2. **Tecnología, rutas, estado y frontera Rust ↔ TypeScript**: manda `arquitectura-decision.md`.
   Su paleta y sus fuentes provisionales (tinta de medianoche, Big Shoulders, Atkinson como fuente
   base) quedan **sustituidas** por las de la dirección creativa, como la propia arquitectura
   prevé («la fija la sección de diseño»).
3. **Mecánica de aprendizaje** (tipos de reto, Leitner, pistas, adaptación, panel de resultado):
   manda `pedagogia-temario.md`, con los nombres del mundo de la dirección creativa (la propia
   pedagogía dice que sus nombres se sustituyen «sin cambiar la mecánica»).

### 1.2 Vocabulario único de la interfaz

| Cosa | Nombre en la interfaz | Equivale a | Verbo de su acción principal |
|---|---|---|---|
| Perfil local | **partida** (con su alias) | `Partida` de `nucleo` | «Jugar como Gato» |
| Capítulo | **distrito** (en el plano, **parada** con número) | capítulo del temario; `nivel` en `contenido/` | «Ir a El Puerto» |
| Mini-lección inicial | **el plan del Jefe** | *briefing* | «Leer el plan» |
| Grupo de retos | **caja** (hucha, caja fuerte) | golpe del temario | «Empezar la caja» |
| Reto final del distrito | **la caja del distrito** | jefe del capítulo; `boveda` en la arquitectura | «Empezar la caja del distrito» |
| Reto | **rueda** («Rueda 3 de 8») | cerradura del temario | «Probar combinación» |
| Respuesta | **combinación** | `Respuesta` | «Probar combinación» |
| Pasar al siguiente reto | — | — | «Siguiente rueda» |
| Abrir la caja tras alinear todo | **la apertura** | `CerraduraAbierta`, `BovedaAbierta` | «Girar la manivela» |
| Fallo | **alarma** (pilotos rojos) | `AlarmaSube` | — |
| Monedas | **botín** | `botin` | — |
| Distrito terminado | **pestillo retirado** (15 en total) | — | — |
| Concepto | **llave** (en el **llavero**) | concepto `Cxx.y` | «Repasar ahora» |
| Repaso diario | **el trabajito de la noche**; sin pendientes, **noche libre** | misión diaria del temario | «Repasar ahora» |
| Visualización | **lámina** | guion de `memoria` | «Ver la lámina paso a paso» |
| Controles paso a paso | **manivela** (nombre del grupo de controles) | — | «Paso adelante», «Paso atrás» |
| Error de compilación | **ficha del Escribano** (con su **artículo**: `E0382`) | informe del Perito | «Ver el mensaje original de `rustc`» |
| Aviso de compilación | **nota al margen** | *warning* | — |
| Pánico al ejecutar | **parte de la inspectora** | — | — |
| Pistas | **estetoscopio, rayos X, chuleta, silenciador** | estetoscopio, linterna, ganzúa, silenciador | «Pedir pista al Tuerto», «Usar el estetoscopio» |
| Logros | **insignias** | `LogroDesbloqueado` | «Ver insignia» |
| Estadísticas | **expediente** | métricas del temario §7.2 | — |
| Códex | **cuaderno** (apuntes, glosario, láminas, artículos) | `/archivo` | «Abrir el cuaderno» |
| Rango global | **rango** del carné de la banda | `RangoNuevo` | — |
| Escritorio con compilador | **taller** | `taller` | «Compilar y probar», «Preparar el taller» |
| Explicación del código del juego | **Ver cómo está hecho** | «rayos X» de la arquitectura (se renombra para no chocar con la pista) | «Ver cómo está hecho» |

**Verbos prohibidos en botones** (de la guía de voz): Enviar, Aceptar, OK, Continuar, Más
información, Reintentar, Skip, Abrir (a secas). Ningún botón lleva flechas tipográficas.

### 1.3 Correspondencia de distritos y capítulos del temario

La dirección creativa tiene 16 paradas (0 a 15) más el Banco; el temario, 17 capítulos (0 a 16)
más el proyecto final. La diferencia está en un solo sitio: el temario separa **préstamos** (cap. 6)
y ***slices*** (cap. 7), que la dirección junta en **El Archivo Municipal** (Libro 4.2 y 4.3).

| Parada | Distrito | Capítulo del temario | Pestillo |
|---|---|---|---|
| 0 | Estación del Norte (prólogo) | 0 «Qué es programar» | No (es el prólogo) |
| 1 | Barrio de los Casilleros | 1 Variables | 1 |
| 2 | Mercado de Pesos y Medidas | 2 Tipos | 2 |
| 3 | Calle de los Oficios | 3 Funciones | 3 |
| 4 | Cocheras del Tranvía | 4 Control de flujo | 4 |
| 5 | El Puerto | 5 Propiedad | 5 |
| 6 | El Archivo Municipal | 6 Préstamos **y** 7 *Slices* | 6 |
| 7 | La Jefatura | 8 *Structs* | 7 |
| 8 | Casino Oriente | 9 *Enums* y `match` | 8 |
| 9 | El Ayuntamiento | 10 Módulos | 9 |
| 10 | Gran Hotel Continental | 11 Colecciones | 10 |
| 11 | Correos y Telégrafos | 12 Errores | 11 |
| 12 | Barrio de los Gremios | 13 Genéricos y *traits* | 12 |
| 13 | La Torre del Reloj | 14 *Lifetimes* | 13 |
| 14 | La Maqueta | 15 Pruebas | 14 |
| 15 | La Conservera del Muelle | 16 *Closures* e iteradores | 15 |
| ★ | Banco Central | Proyecto final | Los 15 |

La interfaz admite cualquier número de cajas por distrito (el Archivo tendrá más), así que la
diferencia no afecta a ninguna pantalla. **[depende: temario]** para el reparto final.

### 1.4 Desviaciones propuestas

| Id | Qué dice la sección decidida | Qué propone este documento | Por qué |
|---|---|---|---|
| D1 | Dirección §6.4: el botón de avanzar la lámina es «Girar la manivela». §9.4: la apertura también es «Girar la manivela». | La apertura conserva **«Girar la manivela»**. En la lámina, los botones dicen **«Paso adelante»** y **«Paso atrás»**; «manivela» queda como nombre del grupo de controles y como icono. | Regla 4 de la guía de voz: un verbo, una acción. Con dos acciones bajo el mismo texto, un lector de pantalla anuncia dos botones idénticos con efectos distintos. |
| D2 | Dirección §2.7: el Tuerto, sin dinero, dice «Aquí no se fía» y no vende. | **El Tuerto apunta la pista a cuenta** («Aquí no se fía... Bueno, por esta vez te lo apunto»). La deuda se descuenta del siguiente botín. | Temario §4.2: las pistas «nunca se bloquean por falta de dinero»; pilar 2 («fallar cuesta botín, nunca conocimiento»). |
| D3 | Temario: pistas «linterna» y «ganzúa». | Se llaman **rayos X** y **chuleta** (nombres de la dirección) con la **mecánica del temario** (rayos X localiza; chuleta casi resuelve). | La linterna es la firma visual de la inspectora Montero (pánicos). Usarla también como pista confundiría «dónde mirar» con «fallo al ejecutar». |
| D4 | Dirección §9.4: confirmación «Esta caja empezará de nuevo». | **Las ruedas alineadas se conservan** al salir de una caja: «Las ruedas que ya alineaste se quedan como están». | La arquitectura guarda el estado por reto tras cada respuesta; tirarlo sería castigar sin enseñar (anti-pilar «no borra progreso»). |
| D5 | Dirección §9.4: «Guardar y volver al plano». | **«Volver al plano»** y una línea fija: «Tu progreso se guarda solo después de cada rueda». | El botón no guarda nada (se guarda siempre); un botón dice lo que hace. |
| D6 | Dirección §4.2.1: tamaño del texto de 90 % a 150 %. Arquitectura: `--escala-texto` de 0,875 a 2,0. | **De 90 % a 200 %** en siete pasos (90, 100, 110, 125, 150, 175, 200). | WCAG 1.4.4 pide 200 %. En la app de escritorio el zoom del navegador viene desactivado por defecto en Tauri (`zoomHotkeysEnabled: false`) [verificado], así que el ajuste del juego es la vía principal. Además se propone activar `zoomHotkeysEnabled` (§7.1). |
| D7 | Arquitectura §4.1: rutas `/ciudad`, `/nivel/[id]`, `/expediente` (con logros y repaso), `/archivo`. | Rutas con el vocabulario de la interfaz: `/plano`, `/distrito/[id]`, `/llavero`, `/repaso`, `/insignias`, `/expediente`, `/cuaderno` (tabla en §2.2). | En la web las rutas se ven y se comparten; deben decir lo mismo que la pantalla. No hay código escrito: el cambio no cuesta nada. |
| D8 | Arquitectura §4.5: una sola clave `partida` en IndexedDB. | Varias partidas locales: claves `partidas/<id>` y `partida-activa`; en escritorio, `partidas\<id>.json`. | El brief pide perfiles locales (hermanos que comparten equipo). |
| D9 | Dirección §5.3: alarma de 3 latidos de 333 ms. | **3 latidos de 500 ms** (2 por segundo). | 3 por segundo es justo el límite de WCAG 2.3.1; con margen no hay que discutirlo. El piloto es pequeño y no llega al umbral de área, pero el margen sale gratis. |
| D10 | Dirección §4.3.3: el *briefing* se titula «Briefing del Jefe». | En pantalla: **«El plan del Jefe»** (la palabra *briefing* queda en la documentación). | Lenguaje llano para quien empieza; el temario ya lo llama así en su texto («¿Repasamos el plan?»). |
| D11 | Dirección §4.3.6: «Modo de color: Automático». | **«Como el sistema»**. | «Automático» puede entenderse como «según la hora». «Como el sistema» dice exactamente qué hace (ya lo usa la arquitectura). |
| D12 | Arquitectura §4.1: «Ver cómo está hecho (rayos X)». | Solo **«Ver cómo está hecho»**. | «Rayos X» es una pista del Tuerto (D3). |
| D13 | Temario §1.7: atajos de una tecla (1 a 4, P, A). | Se mantienen, con un **interruptor para desactivarlos** y desactivados dentro de cualquier campo de texto. «A» pasa a «L» (lámina). | WCAG 2.1.4 exige poder desactivar los atajos de un solo carácter. «L» de lámina es el nombre que usa la interfaz. |

---

## 2. Arquitectura de información y navegación

### 2.1 Modelo de objetos (lo que la persona manipula)

```mermaid
flowchart LR
  PER["Partida<br/>(alias, silueta, pañuelo)"] --> PLA["Plano de la Línea 1"]
  PLA --> DIS["Distrito<br/>(parada 0 a 15, Banco)"]
  DIS --> PLAN["El plan del Jefe"]
  DIS --> CAJ["Caja<br/>(hucha, caja fuerte,<br/>caja del distrito)"]
  CAJ --> RUE["Rueda = reto<br/>(14 tipos)"]
  RUE --> RES["Resultado<br/>(siempre explica)"]
  RES --> FIC["Ficha del Escribano<br/>o parte de la inspectora"]
  RES --> LAM["Lámina con manivela"]
  RUE -.->|"practica"| LLA["Llave = concepto<br/>(en bruto, tallada,<br/>pulida, oxidada)"]
  LLA --> LLV["Llavero"]
  LLV --> REP["El trabajito de la noche"]
  CAJ -->|"todas las ruedas<br/>alineadas"| APE["La apertura"]
  APE --> INS["Insignias"]
  DIS -->|"caja del distrito<br/>abierta"| PES["Pestillo retirado<br/>(15 en la cámara)"]
  PES --> BAN["Banco Central"]
  PER --> EXP["Expediente"]
  PER --> CUA["Cuaderno"]
```

### 2.2 Mapa del sitio y rutas

```mermaid
flowchart TD
  POR["/ Portada<br/>la puerta y el dial"] --> PAR["/partidas<br/>¿Quién juega?"]
  POR --> BIE["/bienvenida<br/>Antes de subir al tren<br/>(solo la primera vez)"]
  BIE --> PRO["/distrito/0<br/>Prólogo: Estación del Norte"]
  POR --> PLANO["/plano<br/>Plano y Ciudad"]
  POR --> LLAV["/llavero"]
  POR --> INSI["/insignias"]
  POR --> CUAD["/cuaderno"]
  POR --> AJU["/ajustes"]
  POR --> CRE["/creditos"]
  POR -.->|"solo escritorio"| TAL["/taller"]
  PLANO --> FDI["/distrito/[id]<br/>Ficha de distrito"]
  FDI --> PLJ["/distrito/[id]/plan<br/>El plan del Jefe"]
  FDI --> CER["/distrito/[id]/caja/[caja]/rueda/[n]<br/>La cerradura"]
  CER --> RCJ["/distrito/[id]/caja/[caja]/resumen"]
  RCJ --> RDI["/distrito/[id]/resumen"]
  CER --> LAMF["/distrito/[id]/lamina/[guion]<br/>Lámina a pantalla completa"]
  RDI --> BANCO["/banco<br/>El golpe del siglo"]
  LLAV --> REPA["/repaso<br/>El trabajito de la noche"]
  POR --> EXPE["/expediente"]
  CUAD --> CG["/cuaderno/glosario/[termino]"]
  CUAD --> CA["/cuaderno/articulos/[codigo]"]
  CUAD --> CL["/cuaderno/laminas/[id]"]
  CUAD --> CP["/cuaderno/apuntes/[concepto]"]
  AJU --> AJS["/ajustes/[seccion]"]
  TAL --> TPR["/taller/preparar"]
  TAL --> TET["/taller/etapa/[n]"]
```

| Ruta | Pantalla (id en §3) | Título de la pestaña o ventana | Ruta en la arquitectura |
|---|---|---|---|
| `/` | P01 Portada | Revientacajas: el golpe del siglo | `/` |
| `/partidas` | P02 ¿Quién juega? | ¿Quién juega? Revientacajas | nueva (D8) |
| `/bienvenida` | P03 Antes de subir al tren | Antes de subir al tren. Revientacajas | nueva |
| `/plano` y `/plano?vista=ciudad` | P05 Plano de la Línea 1 | Plano de Herrumbre. Revientacajas | `/ciudad` (D7) |
| `/distrito/[id]` | P06 Ficha de distrito | El Puerto. Revientacajas | nueva |
| `/distrito/[id]/plan` | P07 El plan del Jefe | El plan del Jefe: El Puerto. Revientacajas | `/nivel/[id]` |
| `/distrito/[id]/caja/[caja]/rueda/[n]` | P08 La cerradura | El Puerto, caja fuerte 2, rueda 3 de 8. Revientacajas | `/nivel/[id]/cerradura/[reto]` |
| `/distrito/[id]/caja/[caja]/resumen` | P14 Resumen de la caja | Caja abierta: caja fuerte 2. Revientacajas | nueva |
| `/distrito/[id]/resumen` | P15 Resumen del distrito | El Puerto terminado. Revientacajas | nueva |
| `/distrito/[id]/lamina/[guion]` | P12 Lámina | Lámina: mover un String. Revientacajas | `/nivel/[id]/visual/[guion]` |
| `/llavero` | P16 Llavero | Llavero. Revientacajas | dentro de `/expediente` |
| `/repaso` | P17 El trabajito de la noche | El trabajito de la noche. Revientacajas | dentro de `/expediente` |
| `/insignias` | P18 Insignias | Insignias. Revientacajas | dentro de `/expediente` |
| `/expediente` | P19 Expediente | Tu expediente. Revientacajas | `/expediente` |
| `/cuaderno/...` | P20 Cuaderno | Cuaderno: glosario. Revientacajas | `/archivo` |
| `/ajustes/...` | P22 Ajustes | Ajustes: lectura. Revientacajas | `/ajustes` |
| `/creditos` | P24 Créditos | Créditos. Revientacajas | `/creditos` |
| `/taller/...` | P25 Taller | Taller. Revientacajas | `/taller` |
| `/banco` | P30 El golpe del siglo | El golpe del siglo. Revientacajas | nueva |
| `/dev/galeria`, `/dev/reto/[id]` | Solo en desarrollo | — | igual |

El título de cada pantalla sigue el patrón «lo más concreto primero, punto, nombre del juego», sin
rayas ni puntos medios. Al cambiar de ruta, el título cambia **y** se anuncia (§6.4).

### 2.3 Capas de interfaz y prioridad de la tecla Escape

| Capa | Ejemplos | ¿Bloquea lo de abajo? | Foco al abrir | Escape |
|---|---|---|---|---|
| 0. Pantalla | Plano, cerradura, ajustes | — | Al `h1` (con `tabindex="-1"`) tras navegar | Si no hay nada abierto en la cerradura, abre la **pausa** |
| 1. Panel lateral no modal | Mercado del Tuerto, ficha de distrito sobre el plano (escritorio), resultado en la columna de la lámina | No | Al título del panel | Cierra el panel y devuelve el foco al botón que lo abrió |
| 2. Hoja inferior (móvil) | Mercado, ficha de distrito, resultado | Sí (modal en móvil) | Al título | Cierra la hoja |
| 3. Diálogo modal | Confirmaciones, importar, pausa, atajos | Sí (`<dialog>` con `showModal()`, resto `inert`) | Al primer control útil o al título si hay que leer antes | Cierra sin hacer nada (equivale a la opción segura) |
| 4. Etiqueta de equipaje | Glosario, ayudas | No | No mueve el foco | Cierra solo la etiqueta |
| 5. Avisos breves | Insignia conseguida, progreso exportado | No | No mueve el foco | Cierra el aviso más reciente si el foco no está en otra capa |
| 6. Escena orquestada | La apertura | Sí, durante 0,8 a 2,6 s | No mueve el foco (está en el botón pulsado) | **Salta** al estado final |

Escape cierra **solo la capa superior**. Nunca sale de una pantalla de golpe.

### 2.4 Navegación global

- **Barra superior (HUD)** en las pantallas de juego (plan, cerradura, resumen): placa con dónde
  estás, botín, pilotos de alarma, **Cuaderno** y **Pausa**. En el resto de pantallas: botón
  **«Volver»** (que dice adónde: «Volver al plano», «Volver a la portada») y el nombre de la pantalla
  en su placa.
- **Ayuda en el mismo sitio siempre** (WCAG 3.2.6): «Pedir pista al Tuerto» está siempre abajo, junto
  al botón principal de la cerradura; «Cuaderno» siempre arriba a la derecha; «Atajos de teclado»
  siempre en la pausa y con `?`.
- **Botón atrás del navegador o del sistema** (Android, ratón): equivale a «Volver» de la capa
  superior. En la cerradura con una respuesta elegida y sin probar, pregunta antes (diálogo P27-2).
- **Enlaces profundos**: toda pantalla tiene URL. Si la persona abre una rueda bloqueada, se le lleva
  a la ficha del distrito con el aviso «Esta caja se abre al terminar la anterior».
- **Guardado**: automático tras cada resultado (agrupado 500 ms, arquitectura §4.2). La interfaz
  **no** tiene botón de guardar; en la pausa aparece «Guardado hace 3 segundos».

### 2.5 Atajos de teclado globales

Atajos de una tecla: activos solo si el foco no está en un campo de texto, en el editor ni en un
deslizador, y desactivables en Ajustes → Controles (WCAG 2.1.4). En las teclas se usa la etiqueta
física del teclado español.

| Tecla | Dónde | Acción |
|---|---|---|
| `Escape` | Todo | Cierra la capa superior; en la cerradura sin nada abierto, abre la pausa |
| `?` o `F1` | Todo | Abre «Atajos de teclado» |
| `1` a `6` | Cerradura | Elige la opción de ese número (y gira el dial) |
| `Intro` | Cerradura (foco en las opciones) | Probar combinación |
| `P` | Cerradura | Pedir pista al Tuerto (abre el carrito) |
| `L` | Cerradura, resultado | Ver la lámina (en móvil, cambia a la pestaña Lámina) |
| `C` | Pantallas de juego | Abrir el cuaderno |
| `←` `→` | Lámina con foco en la manivela | Paso atrás, paso adelante |
| `Espacio` | Lámina con foco en la manivela | Reproducir o pausar |
| `Inicio` `Fin` | Lámina con foco en la manivela | Volver al principio, hasta el final |
| `Ctrl` + `Intro` | Editor (taller) | Compilar y probar |
| `Escape` y después `Tab` | Editor | Salir del editor (el Tab no indenta) [verificado en la documentación de CodeMirror] |
| `M` | Todo | Silenciar o devolver el sonido |
| `Ctrl` + `+` / `-` / `0` | Escritorio | Zoom de la ventana (si se activa `zoomHotkeysEnabled`, §7.1) |

### 2.6 Flujos

#### 2.6.1 Primera vez (sin registro)

```mermaid
flowchart TD
  A["Abre el juego por primera vez"] --> B["tema-inicial.js lee el sistema:<br/>modo de color, movimiento reducido,<br/>contraste alto"]
  B --> C["P01 Portada, variante primera vez<br/>«Empezar el golpe» con el foco"]
  C --> D["P03 Antes de subir al tren<br/>alias (ya pone Gato), silueta y pañuelo opcionales;<br/>tamaño del texto, modo y animaciones ya rellenos"]
  D -->|"Subir al tren"| E["P04 Escena: llegada en el tren nocturno<br/>3 bocadillos del Jefe, se puede saltar"]
  D -->|"Lo elijo luego"| E
  E --> F["El plan del Jefe del prólogo<br/>(escenas 0.1 a 0.7 del temario, con micro-preguntas)"]
  F --> G["Primera caja: la hucha de la consigna<br/>Ferro señala el dial la primera vez"]
  G --> H{"¿Todas las ruedas alineadas?"}
  H -- "todavía no" --> G
  H -- "sí" --> I["Girar la manivela: apertura corta"]
  I --> J["Insignia «Primer clac»<br/>(web) navigator.storage.persist()"]
  J --> K["P05 Plano: Ferro señala la Línea 1<br/>«Ir al Barrio de los Casilleros»"]
```

Reglas del primer contacto:

- **Nada antes de jugar** salvo una pantalla opcional. Ni registro, ni correo, ni condiciones.
- La persistencia del almacenamiento en la web se pide **después** de la primera caja, cuando ya hay
  algo que perder. Si el navegador la niega, no se insiste: queda una línea en Ajustes → Tus datos.
- Ferro solo enseña lo que se va a usar **ahora** (dial, ruedas, pista, lámina), una vez cada cosa.
- Quien usa lector de pantalla recibe un único consejo en P03: «Para leer código, sube el nivel de
  puntuación de tu lector a "Todo"». Se ve si se activa «Mostrar consejos para lector de pantalla»,
  que se enciende solo si el foco llega con teclado a P03 sin ratón [sin verificar que sea fiable;
  alternativa: mostrarlo siempre plegado].

#### 2.6.2 Volver a jugar

```mermaid
flowchart TD
  A["Abre el juego"] --> B{"¿Cuántas partidas<br/>hay en el equipo?"}
  B -- "una" --> C["P01 Portada con «Seguir el golpe»<br/>El Puerto, caja fuerte 2, rueda 3"]
  B -- "varias" --> D["P01 Portada con la última partida usada<br/>y «Cambiar de partida»"]
  D -->|"Cambiar de partida"| E["P02 ¿Quién juega?"] --> C
  C --> F{"¿Hay llaves oxidadas?"}
  F -- "sí" --> G["Línea bajo «Seguir el golpe»:<br/>3 llaves oxidadas, unos 6 minutos<br/>[Repasar ahora]"]
  F -- "no" --> H["Sin línea extra"]
  C --> I{"¿Más de 7 días sin jugar?"}
  I -- "sí" --> J["Reme: «Bienvenido de vuelta. Quitemos un poco de óxido.»<br/>Puesta al día de 5 retos, opcional"]
  C -->|"Seguir el golpe"| K["Vuelve exactamente a la rueda donde lo dejó"]
```

#### 2.6.3 Jugar un distrito

```mermaid
flowchart TD
  A["P05 Plano"] -->|"elige parada"| B["P06 Ficha de distrito"]
  B -->|"primera visita"| C["P07 El plan del Jefe<br/>situación, metáfora, código, regla,<br/>qué vigila el Escribano; 2 preguntas sin chuleta"]
  B -->|"ya leído"| D["Seguir en El Puerto"]
  C -->|"Empezar la primera caja"| E["P08 La cerradura: rueda 1"]
  D --> E
  E -->|"Probar combinación"| F["P09 Resultado (acierto o fallo)"]
  F -->|"Siguiente rueda"| E
  F --> G{"¿Quedan ruedas sin alinear?"}
  G -- "sí" --> E
  G -- "no" --> H["Girar la manivela"]
  H --> I["P13 La apertura (corta)"] --> J["P14 Resumen de la caja"]
  J -->|"Siguiente caja"| E
  J --> K{"¿Era la caja del distrito?"}
  K -- "sí" --> L["P13 La apertura completa<br/>+ pestillo retirado"] --> M["P15 Resumen del distrito"]
  M -->|"Ir a El Archivo Municipal"| B
```

#### 2.6.4 Fallar y aprender

```mermaid
flowchart TD
  A["Probar combinación"] --> B{"¿Correcta?"}
  B -- "no" --> S{"¿Llevaba puesto<br/>el silenciador?"}
  S -- "sí" --> T["Esta vez no, pero sin alarma<br/>feedback de TU opción, sin revelar la buena"] -->|"Volver a intentarlo"| A
  S -- "no" --> C["Piloto rojo late 2 veces<br/>(alarma; −botín)"]
  C --> D["P09 Resultado de fallo<br/>la respuesta, por qué, por qué tentaba tu opción"]
  D --> E{"¿Tipo de error?"}
  E -- "no compila" --> F["P10 Ficha del Escribano<br/>con el mensaje real de rustc"]
  E -- "pánico" --> G["P11 Parte de la inspectora<br/>linterna en la línea"]
  E -- "salida distinta" --> H["Salida esperada y la tuya,<br/>lado a lado, diferencias marcadas"]
  F --> L["Botón principal: Ver la lámina paso a paso"]
  G --> L
  H --> L
  L --> M["P12 Lámina con manivela<br/>sincronizada con el código"]
  M -->|"Siguiente rueda"| N["La rueda fallada vuelve<br/>2 o 3 ruedas después,<br/>con otro código del mismo concepto"]
  D --> O{"¿2 fallos seguidos<br/>en el mismo concepto?"}
  O -- "sí" --> P["El Tuerto se acerca (sin alarma):<br/>lámina + ejemplo resuelto + reto de completar"]
  D --> Q{"¿Falló estando seguro?"}
  Q -- "sí" --> R["Nota: «Estabas seguro y no era así.<br/>Esto se recuerda muy bien después.»"]
```

#### 2.6.5 Repasar llaves oxidadas

```mermaid
flowchart TD
  A["Aviso en portada o plano:<br/>«Tu llave de Préstamos se está oxidando»"] -->|"Repasar ahora"| R
  B["P16 Llavero<br/>filtro: oxidadas"] -->|"Repasar ahora"| R
  B -->|"una llave concreta"| C["Detalle de la llave"] -->|"Practicar esta llave"| R2["Repaso de 3 ruedas de ese concepto"]
  R["P17 El trabajito de la noche<br/>hasta 10 ruedas mezcladas, 8 a 12 min<br/>Cuaderno cerrado durante el repaso"] --> D["Cada acierto limpio pule la llave<br/>(sube una caja de Leitner)"]
  D --> E["Resumen del repaso:<br/>llaves desoxidadas, próximas fechas"]
  E --> F["Volver al llavero o Seguir el golpe"]
  G["No hay llaves oxidadas"] --> H["Estado vacío: Noche libre<br/>«Todas tus llaves brillan»"]
```

#### 2.6.6 Consultar insignias

```mermaid
flowchart LR
  A["Aviso: Insignia conseguida: Manos limpias"] -->|"Ver insignia"| C
  B["Portada, pausa o resumen de caja"] -->|"Insignias"| C["P18 Estuche de insignias"]
  C -->|"elige una"| D["Detalle: condición, dónde y cuándo,<br/>texto de ambiente"]
  C -->|"Por distrito"| E["Agrupadas por parada"]
  D -->|"insignia bloqueada"| F["Condición visible y enlace<br/>«Ir al Barrio de los Gremios»"]
```

#### 2.6.7 Cambiar ajustes

```mermaid
flowchart TD
  A["Portada: Ajustes"] --> C["P22 Ajustes completos"]
  B["Pausa (desde cualquier caja)"] --> Q["Ajustes rápidos en la pausa:<br/>modo, tamaño del texto, animaciones, sonido"]
  Q -->|"Todos los ajustes"| C
  C --> D["Cada cambio se aplica al momento<br/>y se ve en la muestra de la sección"]
  D --> E["Se guarda en localStorage rc.ajustes.v1<br/>(sin botón Guardar)"]
  C --> F["Restablecer esta sección"]
  F --> G["Aviso breve con «Deshacer» durante 10 s<br/>y en Avisos recientes"]
```

#### 2.6.8 Taller de escritorio

```mermaid
flowchart TD
  A["Portada o caja del distrito (escritorio)"] --> B["estado_taller"]
  B -->|"Rust listo"| C["P25 Taller libre o reto T13"]
  B -->|"sin Rust"| D["P25-1 Preparar el taller:<br/>instalar Rust con rustup, en 4 pasos"]
  D -->|"Comprobar otra vez"| B
  B -->|"Rust anterior a 1.85"| E["Pedir rustup update<br/>con el comando para copiar"]
  B -->|"falta wasm32-wasip1"| F["Preparar el taller"]
  F --> G["Diálogo: qué se va a ejecutar<br/>rustup target add wasm32-wasip1"]
  G -->|"Preparar el taller"| H["Salida en vivo en el panel"]
  H -->|"termina bien"| C
  H -->|"falla"| I["Error con causa y siguiente paso"]
  C -->|"Compilar y probar"| J["Escribano (errores) o ensayo (pruebas)"]
  J -->|"pasan todas"| K["Rueda alineada"]
  W["Versión web"] --> X["Caja del distrito en modo montaje<br/>+ «Descargar para Windows»"]
```

#### 2.6.9 Exportar e importar progreso

```mermaid
flowchart TD
  A["Ajustes → Tus datos"] -->|"Exportar progreso"| B["Web: descarga<br/>Escritorio: diálogo nativo Guardar"]
  B --> C["Archivo revientacajas-gato-2026-12-16.json"]
  C --> D["Aviso: Progreso exportado: revientacajas-gato-2026-12-16.json"]
  E["Ajustes → Tus datos o ¿Quién juega?"] -->|"Importar progreso"| F["Elegir archivo"]
  F --> G["validar_importacion (Rust)"]
  G -->|"válido"| H["P26 Resumen: Gato, 5 distritos,<br/>12 insignias, 34 llaves, 14-12-2026"]
  H -->|"Importar como partida nueva"| I["Se añade en ¿Quién juega?"]
  H -->|"Sustituir la partida actual"| J["Confirmación con lo que se pierde"]
  J -->|"Sustituir mi partida"| K["Hecho; copia de seguridad de la anterior<br/>(escritorio: copias rotativas)"]
  G -->|"inválido o de versión más nueva"| L["P28 Error de importación<br/>con causa y salida"]
```

#### 2.6.10 Final del juego

```mermaid
flowchart LR
  A["15 pestillos retirados"] --> B["/banco: apertura de la cámara<br/>(15 pestillos, la única escena larga)"]
  B --> C["Escena del giro: el Jefe es Ferrán"]
  C --> D{"¿Escritorio con taller listo?"}
  D -- "sí" --> E["Reto final T13:<br/>escribe tu cerradura"]
  D -- "no" --> F["Reto final en montaje<br/>+ invitación al escritorio"]
  E --> G["Epílogo"]
  F --> G
  G --> H["Créditos (con el ASCII del juego de terminal)"]
  H --> I["Noches libres: repaso sin fin"]
```

---

## 3. Catálogo de pantallas y superposiciones

### 3.0 Cómo se describe cada pantalla

Cada ficha tiene: **objetivo** (una frase), **contenido y jerarquía** (en orden de importancia),
**wireframes** de escritorio (1280 px o más) y de móvil (390 px), **interacciones**, **estados**,
**atajos**, **movimiento reducido** y **textos reales**.

Convenciones de los wireframes:

- `[ Texto ]` es un botón; el primero de un grupo es el principal (latón), salvo que se indique.
- `( Texto )` es una opción de un grupo de botones de opción; `(•)` la elegida.
- `[x]` / `[ ]` son interruptores; `├──●──┤` un regulador.
- `╭─╮` son superficies con relieve (puerta, placa, ficha); `┌─┐` es el marco de la pantalla.
- Los textos entre comillas angulares son diálogos de personajes; el resto es texto de interfaz.
- El ancho de 100 caracteres representa unos 1280 px; el de 40, unos 390 px.

**Plantilla de estados que se aplica a todas las pantallas salvo que su ficha diga otra cosa:**

| Estado | Comportamiento común |
|---|---|
| Carga | Si tarda menos de 300 ms no se muestra nada. Entre 300 ms y 2 s: la placa y la estructura de la pantalla con huecos grabados (nivel −1) donde irá el contenido, sin animación de brillo. Más de 2 s: además, una línea de texto: «Cargando El Puerto...». `aria-busy="true"` en la región. |
| Error de carga | P28-2 dentro de la región que falló (no toda la pantalla), con «Volver a intentarlo» y la causa. |
| Sin conexión (web) | Si el contenido está en la caché del *service worker*, nada cambia. Si no: P28-3. |
| Éxito | No hay «pantalla de éxito» genérica: el éxito se muestra en el objeto (rueda alineada, pestillo retirado). |

---

### P01 Portada: la puerta y el dial

**Objetivo.** Volver al golpe en un clic y presentar el objeto memorable del juego.

**Contenido y jerarquía.** 1) «Seguir el golpe» con el lugar exacto. 2) Llaves oxidadas, si las
hay. 3) La puerta de la cámara del Banco con sus 15 pestillos (progreso global) y el dial. 4) El
resto del menú. 5) Selector de modo de color.

**Escritorio (1280).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭─ logo fileteado (SVG) ─────────╮                                                               │
│ │ Revientacajas                  │      ╭───────── puerta de la cámara (render 3D, T01) ────────╮ │
│ │ el golpe del siglo             │      │ ▬▬  ▬▬  ▬▬  ▬▬  ▬▬   pestillos 1 a 8   ▭▭  ▭▭  ▭▭      │ │
│ ╰────────────────────────────────╯      │                                                       │ │
│                                         │ ▬                 ╭─────────────╮                 ▭   │ │
│  ╭────────────────────────────────╮     │ ▬                ╱  '  '  '  '   ╲                ▭   │ │
│  │ Seguir el golpe                │◀────┼────── aguja ────(       ●         )               ▭   │ │
│  │ El Puerto, caja fuerte 2 de 4  │     │ ▬                ╲  '  '  '  '   ╱                ▭   │ │
│  ╰────────────────────────────────╯     │ ▬                 ╰─────────────╯                 ▭   │ │
│    Tienes 3 llaves oxidadas.            │                    dial (SVG)                         │ │
│    Repasarlas lleva unos 6 minutos.     │ ▭▭  ▭▭  ▭▭  ▭▭  ▭▭   pestillos 9 a 15  ▭▭  ▭▭          │ │
│    [ Repasar ahora ]                    ╰───────────────────────────────────────────────────────╯ │
│                                            5 de 15 pestillos retirados                            │
│    Plano de Herrumbre                                                                            │
│    Llavero                                                                                       │
│    Insignias                                                                                     │
│    Cuaderno                                                                                      │
│    Expediente                                                                                    │
│    Taller                                                                                        │
│    Ajustes                                                                                       │
│    Créditos                                                                                      │
│    Cambiar de partida (ahora juega Gato)                                                         │
│    Salir del juego                                        Modo de color  [◐] [☾] [☀]              │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ▬ pestillo retirado (corto, con el nombre del distrito grabado)   ▭ pestillo echado
  Las marcas de la esfera del dial son una por opción del menú (posiciones reales, no adorno).
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ Revientacajas                [◐☾☀]   │
│ el golpe del siglo                   │
│ ╭──────────────────────────────────╮ │
│ │ ▬ ▬ ▬ ▬ ▬ ▭ ▭ ▭    puerta         │ │
│ │          ╭───────╮               │ │
│ │         (   ●     )  dial        │ │
│ │          ╰───┼───╯  aguja abajo  │ │
│ │ ▭ ▭ ▭ ▭ ▭ ▭ ▭                    │ │
│ ╰──────────────────────────────────╯ │
│ 5 de 15 pestillos retirados          │
│ ╭──────────────────────────────────╮ │
│ │ Seguir el golpe                  │ │
│ │ El Puerto, caja fuerte 2 de 4    │ │
│ ╰──────────────────────────────────╯ │
│ Tienes 3 llaves oxidadas.            │
│ [ Repasar ahora ]                    │
│                                      │
│ Plano de Herrumbre                   │
│ Llavero                              │
│ Insignias                            │
│ Cuaderno                             │
│ Expediente                           │
│ Ajustes                              │
│ Créditos                             │
│ Cambiar de partida (ahora juega Gato)│
└──────────────────────────────────────┘
```

En móvil la aguja del dial apunta hacia abajo, hacia el menú, y gira según el elemento con foco o
el último tocado.

**Interacciones.**

- El menú es una lista de enlaces y botones normales (`nav` con `aria-label="Menú principal"`). Al
  mover el foco o el puntero, **el dial gira** hasta la marca de ese elemento en saltos de
  trinquete (150 ms por salto, `steps()`), con un tic por salto si los efectos están activos.
- Pulsar un pestillo de la puerta abre la ficha de ese distrito (solo con puntero; el equivalente
  accesible es el plano, WCAG 2.5.8 «equivalente»).
- El selector de modo de color aplica el cambio con un fundido de 400 ms («lámpara que se
  enciende»).
- No hay animación de fondo en pantalla: la lluvia y la ciudad **se oyen** (ambiente), no se ven
  moverse. Nada se mueve si la persona no hace nada (dirección §5.1).

**Estados.**

| Estado | Qué se ve |
|---|---|
| Primera vez (sin partidas) | Menú reducido: «Empezar el golpe» (principal), «Importar progreso», «Ajustes», «Créditos», «Salir del juego». Puerta con los 15 pestillos echados. Debajo: «Las partidas se guardan solo en este equipo. No hace falta cuenta.» |
| Con partida | Como el wireframe. |
| Juego terminado | «Seguir el golpe» pasa a «Noches libres: repaso y retos sueltos». La puerta aparece abierta (render alternativo). |
| Más de 7 días sin jugar | Bajo «Seguir el golpe»: «Bienvenido de vuelta. Te proponemos 5 ruedas para quitar óxido.» [Repasar ahora] (con el trato elegido en P03). |
| Error al cargar la partida | P28-4 (guardado dañado) antes de pintar el menú. |
| WebAssembly no disponible | P28-1. |
| Web en modo privado | Línea discreta bajo el menú: «Tu navegador puede borrar esta partida al cerrar la ventana. Guarda una copia desde Ajustes.» |
| Versión web | «Taller» se sustituye por «Descargar para Windows (para escribir y compilar código)». «Salir del juego» no aparece. |

**Atajos.** Flechas arriba y abajo recorren el menú (además del Tab); `Intro` activa; `?` abre los
atajos.

**Movimiento reducido.** Reducidas: el dial salta a la posición sin girar. Mínimas: igual y sin
sonido de trinquete. El cambio de modo de color dura 120 ms en Reducidas y es instantáneo en
Mínimas.

**Textos.** «Seguir el golpe», «Empezar el golpe», «Repasar ahora», «Plano de Herrumbre»,
«Llavero», «Insignias», «Cuaderno», «Expediente», «Taller», «Ajustes», «Créditos», «Cambiar de
partida (ahora juega Gato)», «Salir del juego», «5 de 15 pestillos retirados». Nombres accesibles
del selector: «Modo de color: como el sistema», «Modo de color: noche», «Modo de color: día».

---

### P02 ¿Quién juega? (partidas locales)

**Objetivo.** Elegir, crear o gestionar las partidas guardadas en este equipo.

**Contenido.** 1) Las partidas como **casilleros de la consigna** con su etiqueta (alias, silueta,
tira de 15 pestillos, último juego). 2) Acción principal sobre la elegida. 3) Nueva partida e
importar. 4) Gestionar (cambiar el alias, exportar, borrar).

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [ Volver a la portada ]          ╭ ¿Quién juega? ╮                                                │
│                                  ╰───────────────╯                                                │
│  Las partidas se guardan solo en este equipo. No hace falta cuenta.                               │
│                                                                                                  │
│  ╭── pared de casilleros (esmalte, grabada) ──────────────────────────────────────────────────╮  │
│  │ ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐        │  │
│  │ │ ╭ etiqueta ────╮ │ │ ╭ etiqueta ────╮ │ │ ╭ etiqueta ────╮ │ │                  │        │  │
│  │ │ │ (silueta)    │ │ │ │ (silueta)    │ │ │ │ (silueta)    │ │ │   casillero      │        │  │
│  │ │ │ Gato         │ │ │ │ Lince        │ │ │ │ Abuela Pura  │ │ │   vacío          │        │  │
│  │ │ ╰──────────────╯ │ │ ╰──────────────╯ │ │ ╰──────────────╯ │ │                  │        │  │
│  │ │ ▬▬▬▬▬▭▭▭▭▭▭▭▭▭▭  │ │ ▬▬▭▭▭▭▭▭▭▭▭▭▭▭▭  │ │ ▭▭▭▭▭▭▭▭▭▭▭▭▭▭▭  │ │ [ Nueva partida ]│        │  │
│  │ │ 5 de 15          │ │ 2 de 15          │ │ Prólogo          │ │                  │        │  │
│  │ │ Ayer, 22:40      │ │ 3 de diciembre   │ │ Hace 2 meses     │ │                  │        │  │
│  │ └──────────────────┘ └──────────────────┘ └──────────────────┘ └──────────────────┘        │  │
│  ╰────────────────────────────────────────────────────────────────────────────────────────────╯  │
│     elegida: borde de latón de 2 px y la puerta del casillero entreabierta (cambio de dibujo)     │
│                                                                                                  │
│  [ Jugar como Gato ]   [ Importar progreso ]   [ Gestionar partidas ]                             │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Los casilleros no son tarjetas con sombra: son huecos de una misma pared (nivel grabado), con
etiquetas de latón que varían con el alias y una silueta distinta por partida.

**Móvil.**

```
┌──────────────────────────────────────┐
│ [ Volver ]     ¿Quién juega?         │
│ Las partidas se guardan solo en este │
│ equipo. No hace falta cuenta.        │
│ ┌──────────────────────────────────┐ │
│ │(silueta) Gato                    │ │
│ │ ▬▬▬▬▬▭▭▭▭▭▭▭▭▭▭  5 de 15         │ │
│ │ Ayer, 22:40                      │ │
│ ├──────────────────────────────────┤ │
│ │(silueta) Lince                   │ │
│ │ ▬▬▭▭▭▭▭▭▭▭▭▭▭▭▭  2 de 15         │ │
│ │ 3 de diciembre                   │ │
│ └──────────────────────────────────┘ │
│ [ Jugar como Gato ]                  │
│ [ Nueva partida ]                    │
│ [ Importar progreso ]                │
│ [ Gestionar partidas ]               │
└──────────────────────────────────────┘
```

**Interacciones.** Los casilleros forman un grupo de botones de opción («Partidas guardadas»); el
botón principal cambia su texto con la elección («Jugar como Lince»). Doble clic o `Intro` sobre un
casillero equivale a jugar. «Gestionar partidas» abre un diálogo con, por partida: «Cambiar el
alias», «Exportar progreso», «Borrar esta partida» (confirmación P27-4).

**Estados.** Con una sola partida esta pantalla no aparece al arrancar (la portada la usa
directamente). **Límite de 6 partidas** [depende: arquitectura]: con 6, el casillero vacío dice
«Pared llena: borra una partida para crear otra». Partida que no se puede leer: su casillero lleva
el sello «Dañada» y la acción «Recuperar la última copia buena» (escritorio, copias rotativas) o
«Importar una copia» (web).

**Atajos.** Flechas para recorrer casilleros; `Intro` juega; `Supr` abre «Borrar esta partida»
(con confirmación).

**Movimiento reducido.** La puerta entreabierta del elegido es un cambio de dibujo, no una
animación, en todos los niveles.

**Textos.** «¿Quién juega?», «Jugar como Gato», «Nueva partida», «Importar progreso», «Gestionar
partidas», «Cambiar el alias», «Borrar esta partida».

---

### P03 Antes de subir al tren (solo la primera vez)

**Objetivo.** Dejar que la persona elija cómo la llaman y cómo lee mejor, en una sola pantalla
opcional en la que todo ya está relleno.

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
│  Hasta 20 letras. Se guarda solo          │  (•) latón      ( ) granate   │                        │
│  en este equipo.                          │  ( ) telégrafo  ( ) cardenillo│                        │
│                                           │  ( ) marfil     ( ) herrumbre │                        │
│  ¿Cómo te hablamos?                       ╰──────────────────────────────╯                        │
│  (•) Sin género: «Te esperan en el Puerto»                                                        │
│  ( ) En femenino: «Bienvenida, Gata»                                                              │
│  ( ) En masculino: «Bienvenido, Gato»                                                             │
│                                                                                                  │
│  ¿Cómo lees mejor?                                                                                │
│  Tamaño del texto   ( Aa 100 % )  ( Aa 125 % )  ( Aa 150 % )     Hay más tamaños en Ajustes.      │
│  Modo de color      (•) Como el sistema   ( ) Noche   ( ) Día                                     │
│  Animaciones        (•) Completas   ( ) Reducidas   ( ) Mínimas                                   │
│                                                                                                  │
│  [ Subir al tren ]                         ¿Ya tienes una partida guardada? Importar progreso     │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Una sola columna en el mismo orden: alias, trato, «Elegir silueta y pañuelo» (plegado),
los tres ajustes de lectura y «Subir al tren» al final de la página (no fijo, para no tapar el
foco del teclado virtual).

**Interacciones.** Cada ajuste de lectura se aplica **al momento en esta misma pantalla**: la
persona ve lo que elige. El alias admite tildes y `ñ`; se recorta a 20 caracteres con aviso en vivo
(«Quedan 3 letras»). Campo con `autocomplete="nickname"` (WCAG 1.3.5). El trato elegido cambia la
concordancia de los textos que se refieren a la persona (dirección §9.2.2).

**Estados.** Alias vacío o solo con espacios al pulsar «Subir al tren»: se usa «Gato» sin error, y
el Jefe lo dice en la escena («Te llamaré Gato hasta que me digas otra cosa»).

**Movimiento reducido.** Si el sistema pide menos movimiento, «Reducidas» aparece elegida con una
línea: «Hemos elegido Reducidas porque tu sistema pide menos movimiento».

**Textos.** Todos los del wireframe. Los pañuelos llevan siempre su nombre escrito (el color nunca
va solo).

---

### P04 Escena de diálogo (prólogo, giro, escenas de distrito)

**Objetivo.** Contar la historia sin quitar el control: frases cortas, avance manual, saltable.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│  [fondo: render del andén de la Estación del Norte, noche; capas sin animar]                      │
│                                                                                                  │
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

**Móvil.** El fondo ocupa la mitad superior y el bocadillo la inferior; el retrato baja a 64 px
junto al nombre.

**Interacciones.** «Siguiente» avanza; un clic en el bocadillo también (nunca en el fondo, para no
avanzar por accidente). «Saltar la escena» lleva al final y deja la escena entera en «Ver lo que
se ha dicho» (historial accesible: lista con nombre y frase). Las elecciones de personalidad
(prudente, chulesco, curioso) son un grupo de botones de opción dentro del bocadillo.

**Estados.** «Saltar la escena» está disponible siempre, también la primera vez. Escena del giro
vista por primera vez: pide confirmación («Es el final de la historia. ¿Saltarla igualmente?»
[Saltar la escena] [Seguir viéndola]).

**Atajos.** `Intro` o `Espacio`: siguiente. `Escape`: saltar (con la confirmación del giro).

**Movimiento reducido.** El texto aparece entero siempre por defecto; «letra a letra» es un ajuste
opcional (§7). Los retratos cambian de expresión sin transición en Mínimas.

**Lector de pantalla.** Cada frase nueva se anuncia en una región `aria-live="polite"` con el
nombre del personaje: «El Jefe: Llegas tarde...».

---

### P05 Plano de la Línea 1 (vista Plano y vista Ciudad)

**Objetivo.** Ver dónde estás en el temario, qué se abre después y qué llaves piden repaso.

**Contenido.** 1) La línea con las paradas en orden (es una secuencia real: la numeración se
queda). 2) La parada actual. 3) Ficha del distrito elegido (P06, en panel). 4) Llaves oxidadas por
parada. 5) Pestillos retirados.

**Escritorio, vista Plano.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Plano de Herrumbre ╮  ( Plano )( Ciudad )         340 monedas  5 de 15 pestillos  Cuaderno     │
│ ╰────────────────────╯   pestañas                                      [ Volver a la portada ]   │
│                                                                                                  │
│  Línea 1                                         │ ╭─ El Puerto ──────────────────────────────╮  │
│  ◉══ 0  Estación del Norte        prólogo        │ │ Parada 5. Libro, capítulo 4.1            │  │
│  ║                                               │ │ Ownership: quién tiene la llave de cada  │  │
│  ◉══ 1  Barrio de los Casilleros  4 de 4 cajas   │ │ valor.                                   │  │
│  ║                                               │ │                                          │  │
│  ◉══ 2  Mercado de Pesos y Medidas 4 de 4        │ │ Cajas                                    │  │
│  ║      1 llave oxidada                          │ │ ✓ Hucha 1          6 de 6 ruedas         │  │
│  ◉══ 3  Calle de los Oficios      4 de 4         │ │ ▸ Caja fuerte 2    3 de 8 ruedas         │  │
│  ║                                               │ │   Caja fuerte 3    sin empezar           │  │
│  ◉══ 4  Cocheras del Tranvía      4 de 4         │ │   Caja del distrito  se abre al terminar │  │
│  ║                                               │ │                      la caja fuerte 3    │  │
│  ◎══ 5  El Puerto                 1 de 4         │ │ Llaves: 3 talladas, 1 oxidada, 5 en bruto│  │
│  ║      Estás aquí                               │ │                                          │  │
│  ○── 6  El Archivo Municipal                     │ │ [ Seguir en El Puerto ]                  │  │
│  │      Se abre al terminar El Puerto            │ │ [ Leer el plan del Jefe ]                │  │
│  ○── 7  La Jefatura                              │ │ Más opciones del distrito                │  │
│  ┆      paradas 8 a 15 más abajo                 │ ╰──────────────────────────────────────────╯  │
│  ☆── ★  Banco Central                            │                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ◉ terminada (disco relleno, anillo completo)   ◎ actual (anillo de latón)   ○ bloqueada (contorno)
  El anillo de cada disco tiene un segmento por caja, relleno si la caja está abierta.
```

**Escritorio, vista Ciudad.** El render axonométrico (T06) ocupa la zona de la línea; cada
distrito tiene un punto activo sobre su edificio con su número de parada; las ventanas se encienden
según las cajas abiertas; una mancha de herrumbre estática en el tejado señala llaves oxidadas. La
ficha del distrito sigue a la derecha. Bajo la imagen: «Cada parada tiene su edificio. Para
recorrerlas en orden, usa la vista Plano».

**Móvil, vista Plano.**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Plano de Herrumbre       │
│ ( Plano )( Ciudad )   340 monedas    │
│ 5 de 15 pestillos                    │
│ ◉ 0 Estación del Norte     prólogo   │
│ ║                                    │
│ ◉ 1 Barrio de los Casilleros  4 de 4 │
│ ║                                    │
│ ◉ 2 Mercado de Pesos y Medidas 4 de 4│
│ ║   1 llave oxidada                  │
│ ◉ 3 Calle de los Oficios      4 de 4 │
│ ║                                    │
│ ◉ 4 Cocheras del Tranvía      4 de 4 │
│ ║                                    │
│ ◎ 5 El Puerto                 1 de 4 │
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

**Interacciones.**

- La línea es una lista ordenada (`<ol>`); cada parada es un botón con nombre accesible completo:
  «Parada 5, El Puerto: 1 de 4 cajas, estás aquí, 1 llave oxidada».
- Al entrar, el foco va a la parada actual y la lista se desplaza hasta ella.
- La vista Ciudad se mueve arrastrando, con la rueda del ratón o con botones visibles («Mover el
  plano», un mando de latón con cuatro direcciones) y «Acercar» / «Alejar» (WCAG 2.5.1 y 2.5.7:
  nada exige arrastrar ni pellizcar). En la vista Ciudad el orden de tabulación sigue el número de
  parada, no la posición en la imagen.
- Ir de una parada a otra suena a campana de tranvía; no hay animación del tranvía en pantalla.

**Estados.**

| Estado | Qué se ve |
|---|---|
| Solo el prólogo hecho | Parada 1 con anillo de latón y «Empieza aquí». El resto, bloqueado. |
| Bloqueada | Contorno sin relleno y «Se abre al terminar El Puerto». Se puede abrir su ficha para leer qué se aprende. |
| Desbloqueos dobles (temario §3.2) | Las dos paradas dicen «Disponible» y una nota: «Puedes elegir el orden». |
| Llaves oxidadas | Bajo la parada: «2 llaves oxidadas», con el icono de mancha de óxido (forma propia, no solo color). |
| Vista Ciudad sin cargar | Se queda la vista Plano con el aviso «La vista Ciudad no se ha podido cargar. Puedes seguir con el plano.» |
| Juego terminado | Las 15 paradas con su pestillo; el Banco con la puerta abierta. |

**Atajos.** Flechas arriba y abajo recorren paradas; `Intro` abre la ficha; `Inicio` va a la
parada 0 y `Fin` al Banco; `V` alterna Plano y Ciudad (atajo de una tecla, desactivable).

**Movimiento reducido.** Cambiar de vista es un fundido de 120 ms (Reducidas) o inmediato
(Mínimas). En la vista Ciudad, mover con botones va a saltos.

---

### P06 Ficha de distrito

**Objetivo.** Saber qué se aprende en un distrito, cómo vas y desde dónde seguir.

**Escritorio.** Panel lateral derecho del plano (no modal), de 5 columnas, con su propia ruta
`/distrito/[id]`. Si se llega por enlace directo, el plano se pinta detrás con esa parada elegida.

```
╭─ El Puerto ─────────────────────────────────────────────╮
│ Parada 5. Libro, capítulo 4.1: ¿Qué es el ownership?    │
│ Aprenderás quién es el dueño de cada valor y qué pasa   │
│ cuando se entrega la llave (mover, copiar, clonar).     │
│                                                         │
│ Tu avance                                               │
│ ✓ Hucha 1             6 de 6 ruedas    botín 120 de 150 │
│ ▸ Caja fuerte 2       3 de 8 ruedas                     │
│   Caja fuerte 3       sin empezar                       │
│   Caja del distrito   se abre al terminar la caja 3     │
│                                                         │
│ Llaves del distrito                                     │
│ (llave) Dueño único          tallada                    │
│ (llave) Mover                tallada                    │
│ (llave) Copy y clone         oxidada: toca repasar      │
│ (llave) Liberar (drop)       en bruto                   │
│ Ver las 9 llaves                                        │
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

**Móvil.** Hoja inferior casi a pantalla completa, mismo orden, «Seguir en El Puerto» fijo abajo.

**Estados del botón principal.** Distrito nuevo: «Empezar El Puerto» (lleva al plan). Con avance:
«Seguir en El Puerto». Terminado: «Repetir una caja» (despliega la lista de cajas). Bloqueado: sin
botón principal; texto «Se abre al terminar El Archivo Municipal» y [Ir a El Archivo Municipal].

**Rango del distrito** (si está terminado): «Terminado con rango de oficial» [depende: mecánicas;
propuesta: aprendiz, oficial y maestro según aciertos limpios, en vez del bronce, plata y oro del
temario §7.1, para no repetir los metales de las insignias].

**Interacciones.**

- «Practicar sin alarma» explica su efecto debajo: «No da botín ni insignias. Sí cuenta para tus
  llaves.» [depende: mecánicas].
- «Examen de acceso» solo aparece si el temario lo ofrece (más del 90 % sin pistas en las dos
  primeras cajas, temario §6.6) y explica antes de empezar: «5 ruedas difíciles. Si abres 4, pasas
  directo a la caja del distrito. Si no, sigues donde estabas: no pierdes nada.»
- «Abrir la etapa 07 en el taller» solo en escritorio; en la web se sustituye por la orden para
  copiar: `cargo run --example etapa07_struct_caja`.
- «Leer en el Libro» es un enlace externo: se abre en otra pestaña y su nombre accesible lo dice
  («se abre en otra pestaña»).

**Textos.** «Empezar El Puerto», «Seguir en El Puerto», «Repetir una caja», «Leer el plan del
Jefe», «Más opciones», «Practicar sin alarma», «Examen de acceso», «Abrir la etapa 07 en el
taller», «Leer en el Libro: 4.1 ¿Qué es el ownership?», «Ver las 9 llaves».

---

### P07 El plan del Jefe

**Objetivo.** Una mini-lección de 5 a 8 minutos con la estructura fija del Jefe (situación del
golpe, concepto con metáfora, ejemplo mínimo de código, la regla en una frase y qué vigilará el
Escribano), una micro-pregunta cada 2 o 3 páginas y 2 preguntas «sin chuleta» al final.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ╮  El plan del Jefe                                   340 monedas  Cuaderno  Pausa   │
│ ╰───────────╯                                                                                    │
│  [fondo: render del muelle, noche, desenfocado al 30 %]                                           │
│  ╭──────────╮   ╭─ bocadillo ───────────────────────────────────────────────────────────────╮    │
│  │ retrato  │   │ El Jefe                                                                   │    │
│  │ del Jefe │   │ «En el puerto, cada taquilla tiene una sola llave. Una. Ni copias ni      │    │
│  ╰──────────╯   │ duplicados de feria.»                                                     │    │
│                 ╰───────────────────────────────────────────────────────────────────────────╯    │
│                 ╭─ ventanilla de código ───────────────╮ ╭─ lámina ──────────────────────────╮    │
│                 │ 1  let botin = String::from("oro");  │ │ mostrador          consigna        │    │
│                 │ 2  let maleta = botin;               │ │ botin  ░░ movido   [08] o r o      │    │
│                 ╰──────────────────────────────────────╯ │ maleta ═llave═▶                    │    │
│                                                          ╰────────────────────────────────────╯    │
│                 Manivela  [ Paso atrás ] [ Paso adelante ]   Línea 2 de 2                         │
│                 La regla: una llave, un dueño.                                                    │
│                 Mover (en Rust, move) es entregar la llave: let maleta = botin;                   │
│                                                                                                  │
│  [ Anterior ]                          Página 3 de 7                     [ Siguiente ]            │
│                                                                         Saltar el plan            │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Página con micro-pregunta.** El bloque central pasa a ser una pregunta con dial (C01) y el botón
«Probar combinación». No da botín ni hace saltar alarmas: si la respuesta no encaja, Reme lo explica
en un bocadillo y la página siguiente no se bloquea. Las 2 preguntas finales «sin chuleta» ocultan
el código de las páginas anteriores (práctica de recuperación).

**Última página.** «La regla: una llave, un dueño.» «Lo que vigilará el Escribano esta noche: que
nadie use una llave que ya entregó.» «Leer más en el Libro: 4.1 ¿Qué es el ownership?» «Para verlo
en un programa completo: `cargo run --example etapa07_struct_caja`» con el botón «Copiar orden».
Botón principal: [Empezar la primera caja].

**Móvil.**

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮ El plan  Cuaderno Pausa│
│ (retrato 64) El Jefe                 │
│ «En el puerto, cada taquilla tiene   │
│ una sola llave. Una. Ni copias ni    │
│ duplicados de feria.»                │
│ ( Código )( Lámina )   pestañas      │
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

**Interacciones.** Avance solo manual. Los términos del glosario (`[[movimiento]]` en el Markdown)
son botones de texto con subrayado de puntos que abren su etiqueta de equipaje (C14). «Saltar el
plan» lleva a la primera caja y deja una línea en la ficha del distrito: «El plan está aquí cuando
lo quieras leer».

**Estados.** Plan ya leído: empieza en la página 1 con «Ir a la última página» visible. Lámina que
tarda en cargar: el texto de la página se muestra igual; la lámina tiene su propio estado de carga.

**Atajos.** `←` `→` cambian de página cuando el foco no está en una manivela; `1` a `4` en las
micro-preguntas.

**Movimiento reducido.** El paralaje del fondo (solo en Completas y solo al mover el puntero)
desaparece; el fondo queda fijo.

**Textos.** «El plan del Jefe», «Anterior», «Siguiente», «Página 3 de 7», «Saltar el plan»,
«Empezar la primera caja», «Copiar orden» (aviso: «Orden copiada»).

---

### P08 La cerradura (pantalla de reto): anatomía común

**Objetivo.** Responder una pregunta sobre código Rust real en la que la respuesta es la
combinación y el mecanismo se ve.

**Zonas** (detalle de medidas en §5.3):

- **A. Ventanilla de código** (izquierda): el código del reto, con números de línea, resaltado y,
  según el tipo, huecos, líneas seleccionables o editor.
- **B. Mecanismo** (derecha): **la puerta de la caja**. Arriba, el ventanuco del Escribano; en el
  centro, el dial; abajo, el cristal por el que se ven las ruedas. Después de responder (o con la
  pista de rayos X), esta zona muestra el **resultado**, la **ficha del Escribano** o la **lámina**.
  Es la «columna de la lámina» de la dirección: nada de lo que aparece aquí tapa el código.
- **C. Tu respuesta** (debajo del código): pregunta, opciones, selector de seguridad y botones.
  Si el código es largo (regla de altura de §5.3), la zona C sube a la columna B, bajo el dial.

**Escritorio (1280 × 720 o más).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ─────────────╮                       340 monedas   Alarmas ● ○ ○   Cuaderno   Pausa   │
│ │ Caja fuerte 2. Rueda 4 │                                                                       │
│ ╰────────────────────────╯                                                                       │
│ ╭─ A. ventanilla de código (60 caracteres) ─────────╮ ╭─ B. la puerta de la caja ───────────────╮ │
│ │  1  fn main() {                                   │ │  ╭ ventanuco ╮  El Escribano espera     │ │
│ │  2      let botin = String::from("oro");          │ │  ╰───────────╯  su combinación.         │ │
│ │  3      let maleta = botin;                       │ │                                          │ │
│ │  4      println!("{botin}");                      │ │            ╭─────────────╮               │ │
│ │  5  }                                             │ │           ╱  1    2    3  ╲              │ │
│ │                                                   │ │          (        ●        )             │ │
│ ╰───────────────────────────────────────────────────╯ │           ╲       │       ╱  dial        │ │
│                                                       │            ╰─────────────╯               │ │
│  C. ¿Compila este código?                              │  cristal ◉ ◉ ◉ ◍ ○ ○ ○ ○                  │ │
│  ( 1 ) Sí, e imprime «oro»                            │  Ruedas alineadas: 3 de 8                │ │
│  (•2 ) No: botin ya entregó su llave                  ╰──────────────────────────────────────────╯ │
│  ( 3 ) No: falta mut                                                                             │
│                                                                                                  │
│  ¿Cómo de seguro estás?  ( Seguro )  ( Me lo parece )  ( Estoy probando )                         │
│  [ Probar combinación ]   [ Pedir pista al Tuerto ]                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ◉ rueda alineada   ◍ rueda actual (anillo de latón)   ○ por alinear   ⊘ vuelve luego (fallada)
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮ 340   ● ○ ○  Cuaderno ☰│
│ Caja fuerte 2. Rueda 4 de 8          │
│ ◉ ◉ ◉ ◍ ○ ○ ○ ○  3 de 8 alineadas    │
│ ( Código )( Lámina )                 │
│ ╭──────────────────────────────────╮ │
│ │1 fn main() {                     │ │
│ │2     let botin =                 │ │
│ │ ↪        String::from("oro");    │ │
│ │3     let maleta = botin;         │ │
│ │4     println!("{botin}");        │ │
│ │5 }                               │ │
│ ╰──────────────────────────────────╯ │
│ ¿Compila este código?                │
│ ( 1 ) Sí, e imprime «oro»            │
│ (•2 ) No: botin ya entregó su llave  │
│ ( 3 ) No: falta mut                  │
│ ¿Cómo de seguro estás?               │
│ ( Seguro )( Me lo parece )           │
│ ( Estoy probando )                   │
│ ╭──────────────────────────────────╮ │
│ │ ╭dial╮ [ Probar combinación ]    │ │  barra inferior fija
│ │ ╰────╯ [ Pedir pista ]           │ │  (72 px de alto)
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**Elementos comunes.**

| Elemento | Comportamiento |
|---|---|
| Placa | `h1` real: «El Puerto», con la línea «Caja fuerte 2. Rueda 4». Es el título de la pantalla. |
| Botín | «340 monedas», cifras tabulares. Al ganar, cuenta hacia arriba (600 ms; directo en Reducidas). |
| Alarmas | Pilotos (C08) de la caja actual: «Alarmas: 1 de 3» [depende: mecánicas, número y efecto]. |
| Cuaderno | Abre el cuaderno en un panel lateral (no sale de la pantalla). En el repaso aparece deshabilitado con su motivo al lado: «Cerrado durante el repaso: intenta recordarlo». |
| Pausa | Abre P23. |
| Opciones | Grupo de botones de opción (`role="radiogroup"`, C01) con el número de tecla a la izquierda. La opción elegida: superficie `esmalte-alto` y borde de latón de 2 px (dirección §4.9). |
| Dial | Eco del grupo de opciones: gira a la opción elegida. Se puede pulsar en sus marcas. Para el lector de pantalla está oculto (`aria-hidden`): el grupo de opciones ya es el control. |
| Ruedas | Progreso de la caja (C03). |
| Selector de seguridad | Opcional (C26). Si no se marca nada cuenta como «Me lo parece». Se oculta con Ajustes → Aprendizaje. |
| Probar combinación | Siempre habilitado. Sin respuesta: mensaje en línea «Elige una opción antes de probar. Si no sabes por dónde empezar, pide una pista.» y el foco va al grupo de opciones. |
| Pedir pista al Tuerto | Abre el carrito (P21) sin tapar el código. |
| Señales de pista usada | Junto a la placa, iconos de las pistas usadas en esta rueda con texto: «Usaste el estetoscopio». |

**Estados de la pantalla.**

| Estado | Qué se ve |
|---|---|
| Rueda nueva | Como el wireframe. El foco va al `h1` de la placa al entrar en la caja y al enunciado al pasar de rueda (se anuncia «Rueda 5 de 8. ¿Qué imprime este programa?»). |
| Respuesta elegida sin probar | El dial apunta a ella. Salir de la pantalla pregunta antes (P27-2). |
| Comprobando | El núcleo responde en milisegundos: no hay estado intermedio visible en la web. En el taller hay compilación real (ver P08.13). |
| Silenciador puesto | Bajo el botón principal: «Silenciador puesto: si fallas, no salta la alarma y puedes volver a intentarlo». Icono del silenciador junto a la placa. |
| Resultado | P09 en la zona B; la zona C queda en solo lectura con la opción elegida marcada (✓ o ✕ con texto). |
| Rueda ya alineada (vuelta atrás) | Solo lectura con «Ya alineaste esta rueda» y el resultado plegado. |
| Práctica sin alarma | Los pilotos se sustituyen por la etiqueta «Práctica: sin alarma ni botín». |
| Repaso | La placa dice «El trabajito de la noche» y «Rueda 3 de 10»; las ruedas se sustituyen por las llaves que se repasan (C07). |
| Error del núcleo | P28-5 en la zona B: «No se ha podido comprobar tu combinación» con la causa y «Volver a intentarlo». Tu respuesta no se pierde. |
| Reto que no existe en esta plataforma | (T13 y T14 en la web) Sustitución automática por su variante de montaje, con la línea «En la web este reto se hace montando piezas. Para escribirlo de verdad, usa la versión de escritorio.» |

**Atajos.** `1` a `6` elegir; `Intro` probar (con el foco en las opciones o en el botón); `P` pista;
`L` lámina; `C` cuaderno; `Escape` pausa (si no hay nada abierto).

**Movimiento reducido.** Dial: salta sin girar (Reducidas y Mínimas). Rueda alineada: fundido de
120 ms (Reducidas) o cambio directo (Mínimas). El piloto de alarma queda fijo en rojo con su texto
en lugar de latir.

**Textos comunes.** «Probar combinación», «Pedir pista al Tuerto» (en móvil «Pedir pista», que está
contenido en el nombre accesible completo, WCAG 2.5.3), «Siguiente rueda», «Girar la manivela»,
«¿Cómo de seguro estás?», «Seguro», «Me lo parece», «Estoy probando».

---

### P08.1 Variante T01: opción múltiple con el dial

**Qué cambia.** Es la variante base del wireframe de P08: 3 o 4 opciones (2 a 6 admitidas por el
dial).

- **Varias correctas** (casillas): el dial no puede apuntar a varias marcas a la vez, así que cada
  marca del dial tiene un **piloto pequeño** que se enciende si su opción está marcada; la aguja
  apunta a la última que se tocó. El enunciado lo dice: «Marca todas las que sean ciertas (puede ser
  más de una)». Se usan casillas reales (`checkbox`), no botones de opción.
- **Código en las opciones**: las opciones pueden llevar `código` en línea (Recursive). Si una
  opción ocupa más de una línea, el número de tecla queda alineado arriba.
- **Pista de rayos X** en T01: tapa un distractor con un sello «Descartada por el Tuerto» (la opción
  sigue visible, tachada y deshabilitada, con su texto legible).
- **Chuleta** en T01: deja dos opciones y muestra un caso parecido resuelto en la zona B.

---

### P08.2 Variante T02: predecir la salida

**Nivel 1 (elegir).** Las opciones son salidas candidatas, cada una dentro de un recuadro de
terminal en miniatura (fondo `pizarra`, Recursive). Siempre hay una opción «Se detiene con un error
al ejecutar» si el temario la incluye.

**Nivel 2 (escribir).**

```
 A. código (igual)                                  B. la puerta (dial en reposo: no hay opciones)
 C. ¿Qué imprime este programa?
    Escríbelo tal cual: mayúsculas, tildes y signos cuentan.
    Los espacios al final de cada línea no cuentan.
    ╭─ terminal (grabada, Recursive 18 px) ─────────────────────╮
    │ Llevo 10 monedas▌                                          │
    │                                                            │
    ╰────────────────────────────────────────────────────────────╯
    [ ] El programa se detiene con un error al ejecutar (pánico)
    [ Probar combinación ]   [ Pedir pista al Tuerto ]
    Intro añade una línea. Ctrl + Intro prueba la combinación.
```

**Interacciones.** `textarea` con `spellcheck="false"`, `autocapitalize="off"`, `autocorrect="off"`
(para que el móvil no cambie `{botin}` ni ponga mayúsculas). Si se marca «se detiene con un error»,
aparece un segundo paso: «¿Qué mensaje da?» con opciones (combinación de dos números, como P08.3).

**Resultado (fallo).** La salida real y la tuya **lado a lado** (en móvil, una encima de otra), con
las diferencias marcadas por línea: icono ✕ en el margen, subrayado ondulado en el tramo distinto y
el texto «Línea 2: esperaba "Llevo 10 monedas", escribiste "Llevo 10 moneda"». Después, la lámina
de ejecución paso a paso.

---

### P08.3 Variante T03: ¿compila? (combinación de dos números)

El corazón del juego. Es una **combinación de varios números**: primero «¿compila?», después
«¿por qué?» o «¿qué imprime?», y en nivel 3 «¿en qué línea pondrá la marca el Escribano?».

```
 C. ¿Compila este código?
    Primer número ─ gira a la derecha
    ( 1 ) Compila          (•2 ) No compila

    Segundo número ─ gira a la izquierda           (aparece al elegir el primero)
    ¿Por qué no compila?
    ( 1 ) Se usa botin después de entregar su llave
    ( 2 ) Falta mut en botin
    ( 3 ) println! no acepta un String

    Tercer número (nivel 3): toca la línea donde el Escribano pondrá la marca ^^^
    En la ventanilla, los números de línea se vuelven botones.   Elegida: línea 4

    [ Probar combinación ]   [ Pedir pista al Tuerto ]
```

**Dial.** Indica el número de la combinación en el que estás con un rótulo junto a la esfera
(«Número 2 de 2») y gira **a la derecha** para el primero y **a la izquierda** para el segundo, como
una caja fuerte real. La dirección de giro es solo visual; con movimiento reducido no hay giro.

**Interacciones.** Cambiar el primer número borra el segundo (con aviso en vivo: «Has cambiado el
primer número: elige de nuevo el segundo»). El tercer número convierte los números de línea de la
zona A en un grupo de botones de opción («Línea de la marca»).

**Puntuación** (temario §4.3): los dos números bien, acierto completo; solo el primero, acierto con
una pista. El resultado lo dice: «El primer número era correcto; el segundo, no».

**Resultado.** Siempre muestra el **informe real** de `rustc` (o «Compila sin errores» con la
salida) en la ficha del Escribano (P10).

---

### P08.4 Variante T04: rellenar el hueco

```
 A. ╭─ ventanilla ───────────────────────────────────────────╮
    │ 1  fn triple(n: u32) ╭hueco 1──────╮ {                  │
    │ 2      n * 3         ╰─────────────╯                    │
    │ 3  }                                                    │
    │ 4  fn main() {                                          │
    │ 5      let botin = triple(╭hueco 2─╮);                  │
    │ 6      println!("{botin}");└────────┘                   │
    │ 7  }                                                    │
    ╰─────────────────────────────────────────────────────────╯
 C. Rellena los 2 huecos para que el programa imprima 30.
    Nivel 1, fichas:   [ -> u32 ]  [ -> String ]  [ 10 ]  [ "10" ]  [ ; ]
    [ Probar combinación ]   [ Pedir pista al Tuerto ]
```

**Huecos.** Campos `<input>` reales dentro del código, grabados (nivel −1, `radio-campo` 6 px),
con la fuente del código. Nombre accesible: «Hueco 1 de 2, línea 1». Su ancho crece con el texto
(mínimo 4 caracteres).

**Nivel 1 (fichas).** Fichas de papel (C25) en una bandeja. Tres formas de colocarlas, todas
equivalentes:

1. Tocar una ficha y luego un hueco (o al revés).
2. Con teclado: foco en el hueco, `Intro` abre la lista de fichas (`listbox`), flechas y `Intro`.
3. Arrastrar (opcional; nunca necesario, WCAG 2.5.7).

Una ficha colocada se puede devolver con «Quitar» o `Supr` en el hueco.

**Nivel 2 (escribir).** Se escribe en el hueco. En móvil, encima del teclado virtual aparece la
**barra de teclas de Rust** (`{ }`, `&`, `&mut`, `::`, `->`, `=>`, `;`, `"`), que inserta el texto
en el hueco con foco.

**Respuesta desconocida** (temario §4.3): «No tengo esa respuesta en mis planos. Mira las que sí
valen. Si crees que la tuya también funciona, pruébala en el Playground oficial (web) o en el taller
(escritorio)». Cuenta como fallo para el repaso, sin restar botín [depende: mecánicas].

---

### P08.5 Variante T05: ordenar líneas (*parsons*)

**Escritorio.**

```
 A. Tu programa (ventanilla)                       B. Líneas sueltas (bandeja, sustituye a la puerta;
 ╭────────────────────────────────────────╮           el dial y las ruedas bajan a una fila compacta)
 │ 1  fn main() {                     [≡] │        ╭────────────────────────────────────────╮
 │ 2      let mut intentos = 3;       [≡] │        │ [≡] println!("Dos");                    │
 │ 3  ╭ hueco: suelta aquí ─────────╮     │        │ [≡] intentos -= 1;                      │
 │    ╰──────────────────────────────╯     │        │ [≡] fn principal() {     (trampa)       │
 │ 4  }                               [≡] │        │ [≡] println!("{intentos}");             │
 ╰────────────────────────────────────────╯        ╰────────────────────────────────────────╯
   Línea elegida: «let mut intentos = 3;»
   [ Subir ]  [ Bajar ]  [ Quitar del programa ]       [ Añadir al programa ]
 C. Ordena las líneas para que el programa imprima 2. Sobran 2 líneas.
    [ Probar combinación ]   [ Pedir pista al Tuerto ]
```

**Móvil.** La bandeja va arriba y el programa debajo; tocar una línea de la bandeja la añade al
final del programa; en el programa, cada línea tiene «Subir» y «Bajar» (iconos de 44 px con nombre
accesible). La sangría se coloca sola.

**Teclado** (patrón de lista reordenable): el programa es una lista (`role="listbox"` con
`aria-describedby` que explica las teclas). `Espacio` coge o suelta la línea; con una línea cogida,
`↑` `↓` la mueven; `Escape` la devuelve a su sitio; `Supr` la devuelve a la bandeja. Cada movimiento
se anuncia: «"intentos -= 1;" movida a la posición 3 de 5».

**Resultado.** Las líneas en su sitio llevan ✓ en el margen; las trampas usadas se explican una a
una («`fn principal()`: Rust empieza siempre por `main`»). En la variante de préstamos del
Archivo, las cintas de tiempo de la lámina se actualizan en vivo al reordenar (reto exploratorio).

---

### P08.6 Variante T06: arreglar el error

```
 A. Código que no compila, con la línea del error subrayada (ondulado) y ✕ en el margen.
    Web: solo las zonas marcadas con un marco discontinuo de latón son editables.
    ╭─────────────────────────────────────────────────────────╮
    │ 1  fn main() {                                          │
    │ 2  ┆   let intentos = 3;                     ┆ editable │
    │ 3  ✕   intentos = intentos - 1;                         │
    │ 4      println!("{intentos}");                          │
    │ 5  }                                                    │
    ╰─────────────────────────────────────────────────────────╯
 B. Ficha del Escribano (P10) ya abierta: es el enunciado.
 C. Arregla el código para que compile e imprima 2. No uses una variable nueva.
    Nivel 2: elige el arreglo (dial)      Nivel 3: edita la zona marcada
    [ Probar combinación ]   [ Pedir pista al Tuerto ]
```

**Editor.** En la web, CodeMirror con `EditorState.changeFilter` limitado a las zonas marcadas
(arquitectura §4.9); el resto del código es de solo lectura y lo dice al intentar escribir («Esta
parte no se toca en este reto»). En escritorio, el arreglo se compila de verdad y además pasa las
pruebas ocultas del reto: si compila pero cambia el comportamiento, el resultado lo explica.

**Acierto.** Muestra **otros arreglos válidos** y cuándo conviene cada uno (temario T06).

---

### P08.7 Variante T07: elegir el tipo

**Escritorio.**

```
 C. ¿Qué tipo usarías para cada dato? Elige el más adecuado.
    ┌──────────────────────────────────────────┬──────────────────────┐
    │ Dato                                     │ Tipo                 │
    ├──────────────────────────────────────────┼──────────────────────┤
    │ Edad del Jefe                            │ [ u8           ▾ ]   │
    │ Saldo de la banda (puede ser negativo)   │ [ elige un tipo ▾ ]  │
    │ Inicial del apodo                        │ [ elige un tipo ▾ ]  │
    │ ¿Está la alarma conectada?               │ [ elige un tipo ▾ ]  │
    └──────────────────────────────────────────┴──────────────────────┘
    [ Probar combinación ]   [ Pedir pista al Tuerto ]
```

La tabla es una tabla real (`<table>` con cabeceras). Cada celda de tipo es un desplegable nativo
(`<select>`, el más fiable con lectores de pantalla y en móvil) con aspecto de **molde** (radio de
ficha 4 px, nombre del tipo en Recursive). En capítulos avanzados, la columna pasa a «Firma»
(`&self`, `&mut self`, `self`).

**Móvil.** Cada fila se convierte en un bloque de dos líneas: el dato y, debajo, el desplegable.

**Resultado.** Una frase por fila; si el tipo es válido pero no el más adecuado, cuenta como acierto
con la nota («`u64` vale, pero `u8` basta para una edad»).

---

### P08.8 Variante T08: encontrar el bug

```
 A. Código que compila. Las líneas son seleccionables (paso 1).
 B. Lo esperado y lo que pasa:
    ╭ Se esperaba ──────────╮  ╭ Imprime ───────────────╮
    │ Total: 30 monedas     │  │ Total: 20 monedas      │
    ╰───────────────────────╯  ╰────────────────────────╯
    (si hay prueba fallida, su nombre en español y su mensaje)
 C. Paso 1: toca la línea culpable.   Elegida: línea 5
    Paso 2: ¿cómo la arreglarías?  (opciones con dial, o hueco para escribir)
    [ Probar combinación ]   [ Pedir pista al Tuerto ]
```

Las líneas son un grupo de botones de opción con nombre «Línea 5: for i in 1..3 {». Es la misma
combinación de dos números de P08.3. El resultado muestra la traza con el caso que falla, marcando
dónde se separa lo esperado de lo real.

---

### P08.9 Variante T09: completar el `match`

```
 A. ╭─────────────────────────────────────────────────────────╮
    │ 1  enum Ficha { Roja, Negra, Verde(u8) }                 │
    │ ...                                                      │
    │ 6  match ficha {                                         │
    │ 7      Ficha::Roja => 2,                                 │
    │ 8      ╭hueco 1───────────╮ => 2,                        │
    │ 9      ╭hueco 2───────────╮ => 36,                       │
    │10  }                                                     │
    ╰──────────────────────────────────────────────────────────╯
 C. Completa los brazos para que el match cubra todas las fichas.
    Fichas: [ Ficha::Negra ]  [ Ficha::Verde(_) ]  [ _ ]  [ Ficha::Verde ]
```

Mismo manejo de huecos y fichas que P08.4. La lámina de las **rampas clasificadoras** no se muestra
antes de probar (enseñaría qué variante falta, que es la pista de rayos X); después se anima con los
patrones de la persona y, si falta una variante, aparece el E0004 real.

---

### P08.10 Variante T10: traza

```
 C. Rellena qué pasa con cada variable después de cada línea.
    ┌───────┬──────────────────────────────┬──────────────┬──────────────┐
    │ Línea │ Código                       │ botin        │ maleta       │
    ├───────┼──────────────────────────────┼──────────────┼──────────────┤
    │ 2     │ let botin = String::from(..) │ [ dueña ▾ ]  │ (no existe)  │
    │ 3     │ let maleta = botin;          │ [ elige ▾ ]  │ [ elige ▾ ]  │
    │ 4     │ }                            │ [ elige ▾ ]  │ [ elige ▾ ]  │
    └───────┴──────────────────────────────┴──────────────┴──────────────┘
    Estados: dueña, movida, prestada (&), prestada para cambiar (&mut), liberada
```

**Teclado.** La tabla es una rejilla (`role="grid"`): flechas para moverse por celdas, `Intro` para
abrir el desplegable de la celda. **Móvil**: una línea cada vez con «Línea anterior» y «Línea
siguiente» («Línea 3 de 4»). Puntuación por casilla; acierto limpio con el 90 % o más (temario T10).
El resultado avanza la lámina en paralelo a la tabla, fila a fila.

---

### P08.11 Variante T11: leer el informe del Escribano

```
 A. (opcional) el código.
 B. El mensaje real de rustc, en inglés (lang="en"), con sus partes seleccionables:
    ╭──────────────────────────────────────────────────────────╮
    │ error[E0384]: cannot assign twice to immutable variable  │
    │  --> src/main.rs:3:5                                     │
    │ 2 |     let intentos = 3;                                │
    │   |         -------- first assignment to `intentos`      │
    │ 3 |     intentos = intentos - 1;                         │
    │   |     ^^^^^^^^^^^^^^^^^^^^^^^ cannot assign twice ...  │
    │ help: consider making this binding mutable               │
    ╰──────────────────────────────────────────────────────────╯
 C. Pregunta 1 de 3: ¿En qué línea está el problema?
    ( 1 ) Línea 2   (•2 ) Línea 3   ( 3 ) Columna 5
```

Preguntas en secuencia (cada una es un número de la combinación). En nivel 1, se puede responder
tocando la parte del mensaje («Toca la parte que dice dónde está el problema»): las partes son
botones con su texto en inglés como nombre y `lang="en"`.

---

### P08.12 Variante T12: señalar en el código

«Toca la línea donde se mueve el valor», «¿Dónde se libera la memoria de `b`?». Los números de línea
(o fragmentos marcados con un contorno discontinuo) se vuelven botones de opción, o casillas si la
respuesta tiene varias líneas. El dial apunta al número de línea elegido (su esfera muestra los
números de línea del reto). El resultado salta la lámina **exactamente** a esa línea.

---

### P08.13 Variante T13: escribir código en el taller (solo escritorio)

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ─────────────────────╮                     340 monedas   Taller listo ●   Cuaderno  Pausa│
│ │ Caja del distrito. Rueda 1 de 3│                                                                │
│ ╰────────────────────────────────╯                                                                │
│ ╭─ editor (CodeMirror) ─────────────────────────────╮ ╭─ encargo ───────────────────────────────╮ │
│ │  1  /// Devuelve cuántas monedas quedan en la     │ │ Escribe guardar_botin: recibe el botín   │ │
│ │  2  /// bolsa después de pagar al Tuerto.         │ │ prestado y devuelve lo que queda.        │ │
│ │  3  fn guardar_botin(bolsa: &Vec<u32>) -> u32 {   │ │                                          │ │
│ │  4      ▌                                         │ │ Casos de ejemplo (las pruebas tienen     │ │
│ │  5  }                                             │ │ más casos que estos):                    │ │
│ │                                                   │ │  [100, 50] da 140                         │ │
│ │                                                   │ │  []        da 0                           │ │
│ │  ~ nota al margen: la variable `x` no se usa      │ │                                          │ │
│ ╰───────────────────────────────────────────────────╯ ╰──────────────────────────────────────────╯ │
│  Barra de teclas de Rust   { }  &  &mut  ::  ->  =>  ;  " "                                       │
│  [ Compilar y probar ]  [ Pedir pista al Tuerto ]  Ctrl + Intro compila. Escape y Tab salen del editor.│
│ ╭─ resultado (zona B tras compilar) ────────────────────────────────────────────────────────────╮ │
│ │ El Escribano está leyendo tu código...  [ Parar la compilación ]                              │ │
│ ╰───────────────────────────────────────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Estados.**

| Estado | Qué se ve | Texto |
|---|---|---|
| Escribiendo | Notas al margen y subrayados de `rustc --emit=metadata` tras 800 ms sin teclear | «Nota al margen: la variable `x` no se usa. No impide abrir.» |
| Compilando | Piloto ámbar + bucle de mecanismo del Escribano + botón para parar | «El Escribano está leyendo tu código...» |
| No compila | Ficha del Escribano (P10) con el error real, enlazada a la línea; **sin alarma** (en el taller fallar al compilar es parte del oficio) | «No compila: artículo E0308. Esperaba un `u32` y la función devuelve `()`.» |
| Compila, pruebas fallan | Panel del ensayo: lista de pruebas con nombre en español, ✓ o ✕, y el caso que falla | «2 de 4 pruebas pasan. Falla "bolsa vacía": esperaba 0 y devolvió 10.» |
| Todo pasa | Rueda alineada + «Cómo lo hizo el Jefe» (solución de referencia al lado) | «Conforme. Doy fe.» |
| Tiempo agotado al ejecutar | Error con causa probable | «Tu programa lleva 10 segundos ejecutándose y lo hemos parado. Suele pasar con un `loop` que nunca llega a `break`.» |
| Prefiltro | Error antes de compilar | «Este reto no permite leer archivos del ordenador mientras compila (`include_str!`). Quita esa línea y vuelve a compilar.» |
| Taller sin preparar | La zona A muestra el código y la zona B, «Preparar el taller» (P25-1) | — |

**Número de compilaciones.** Se cuenta en silencio para el expediente; no penaliza (temario T13).

**Móvil y web.** No hay editor completo: se juega la variante de montaje (P08.16).

---

### P08.14 Variante T14: encargo del taller (solo escritorio)

```
 A. Etapa 01: «Hola, Herrumbre»  (copia de trabajo en %LOCALAPPDATA%\Revientacajas\taller\)
    Encargo 2 de 4: quita mut de let mut dinero y consigue el error E0384 (sabotaje controlado).
    [ Abrir en mi editor ]  [ Ejecutar la etapa ]  [ Pasar las pruebas ]  [ Restaurar el original ]
 B. Terminal integrada (solo lectura, desplazable, Recursive 16 px):
    > cargo run --example etapa01_hola
    error[E0384]: cannot assign twice to immutable variable `dinero`
    Resultado del encargo: ✓ Has conseguido el error E0384. Sabotaje controlado.
 C. Encargos que no se pueden comprobar solos: [ Lo he hecho ] (no cuenta para las llaves)
```

«Restaurar el original» pide confirmación («Se perderán tus cambios en la etapa 01. El repositorio
no se toca.»).

---

### P08.15 Minijuegos didácticos

El reparto de llaves, el turno de guardia, la carga del furgón y las puertas del `match`
(arquitectura §4.8) usan la zona A como **lámina interactiva** y la zona C para las instrucciones.
Reglas comunes de interfaz:

- Cada pieza móvil es un botón. Con teclado: `Tab` hasta la pieza, `Espacio` para cogerla, flechas
  para moverla por las posiciones válidas, `Intro` para soltarla, `Escape` para devolverla.
- Con puntero: arrastrar **o** tocar pieza y tocar destino.
- Cada movimiento se anuncia («Pase de obra colocado entre las líneas 3 y 5. Se solapa con el pase
  de visita de `primero`»).
- La validación la hace el núcleo (`JugadaMinijuego`): la interfaz nunca decide.

---

### P08.16 Variante de montaje (web) de la caja del distrito y del reto final

Combina T05 (ordenar el programa entero), T04 (huecos) y T02 (predecir la salida), en tres números
de combinación. Arriba, una banda informativa (no un error):

> **En la web no se compila código.** Compilar código de otras personas en nuestro servidor sería un
> riesgo de seguridad. Aquí montas la cerradura con piezas que ya hemos comprobado con `rustc`. Para
> escribirla de verdad, usa la versión de escritorio. [Descargar para Windows] [Abrir en el
> Playground oficial]

«Abrir en el Playground oficial» avisa antes: «Tu código se abrirá en play.rust-lang.org, el
servicio del proyecto Rust, en otra pestaña.» [Abrir el Playground] [Quedarme aquí].

---

### P09 Resultado: acierto, fallo, alarma general y silenciador

**Objetivo.** Decir siempre qué pasó, por qué y qué hacer ahora. Aparece **siempre** tras probar
(temario §1.3) en la zona B (escritorio) o como pantalla siguiente (móvil).

**Orden fijo del contenido:** veredicto, la respuesta, por qué, por qué tentaba tu opción (solo si
falló), ficha del Escribano o parte de la inspectora (si aplica), qué ha cambiado (botín, llave),
botones. Sin numeraciones ni etiquetas en mayúsculas: cada bloque tiene un subtítulo en minúscula
de frase.

**Acierto, escritorio (zona B).**

```
╭─ La rueda encaja ──────────────────────────────────────╮
│ ✓ (círculo)  La rueda encaja                           │
│                                                        │
│ No compila: botin entregó su llave a maleta en la      │
│ línea 3, y la línea 4 intenta usarla.                  │
│                                                        │
│ +40 monedas      Llave «Mover»: tallada (3 de 5 dientes)│
│                                                        │
│ (bocadillo) Reme: «Eso es leer como el Escribano.»     │
│                                                        │
│ [ Siguiente rueda ]                                    │
│ [ Ver la lámina paso a paso ]                          │
│ Abrir en el Playground oficial  (web)                  │
│ Probarlo en el taller           (escritorio)           │
╰────────────────────────────────────────────────────────╯
```

**Fallo, escritorio (zona B).**

```
╭─ Esta vez no ──────────────────────────────────────────╮
│ ✕ (octógono)  Esta vez no                              │
│ Ha saltado la alarma: −10 monedas. Alarmas: 2 de 3.     │
│                                                        │
│ La respuesta                                           │
│ No compila: botin ya entregó su llave en la línea 3.   │
│                                                        │
│ Por qué                                                │
│ Un String guarda sus letras en la consigna. Con        │
│ let maleta = botin; la llave pasa a maleta: botin ya   │
│ no puede abrir la taquilla.                            │
│                                                        │
│ Por qué tentaba tu opción                              │
│ Elegiste «Sí, e imprime "oro"». Con números            │
│ funcionaría así (se fotocopian). Un String no.         │
│                                                        │
│ ▸ Ficha del Escribano: artículo E0382                  │
│                                                        │
│ [ Ver la lámina paso a paso ]                          │
│ [ Siguiente rueda ]                                    │
│ Esta rueda volverá dentro de un rato con otro código.  │
╰────────────────────────────────────────────────────────╯
```

**Móvil.** El resultado ocupa la pantalla con el mismo orden; arriba queda la placa y una línea con
tu respuesta marcada; abajo, fijos, los dos botones. La pestaña «Código» sigue disponible.

**Variantes.**

| Variante | Veredicto | Línea bajo el veredicto | Botón principal |
|---|---|---|---|
| Acierto limpio | La rueda encaja | +40 monedas | Siguiente rueda |
| Acierto con pistas | La rueda encaja | «El estetoscopio te ayudó; la próxima vez prueba sin él.» +30 monedas | Siguiente rueda |
| Acierto en la última rueda | La rueda encaja | «Todas las ruedas están alineadas.» | **Girar la manivela** |
| Fallo | Esta vez no | «Ha saltado la alarma: −10 monedas.» | Ver la lámina paso a paso |
| Fallo estando seguro | Esta vez no | Añade: «Estabas seguro y no era así. Apúntalo: esto se recuerda muy bien después.» | Ver la lámina paso a paso |
| Fallo en la caja del distrito | Esta vez no | «Ha saltado la alarma general: −50 monedas.» (timbre; campanilla suave en modo calma) | Ver la lámina paso a paso |
| Fallo con silenciador | Esta vez no | «El silenciador ha evitado la alarma.» Solo se explica por qué tentaba tu opción; **no se revela la respuesta**. | **Volver a intentarlo** |
| Pánico (compila, se detiene) | Se detuvo al ejecutar | Parte de la inspectora (P11) | Ver la lámina paso a paso |
| Segundo fallo seguido en el mismo concepto | Esta vez no | Además, el Tuerto se acerca: «Mira, esto se ve mejor así.» [Ver el refuerzo del Tuerto] (lámina + ejemplo resuelto + reto de completar, sin alarma) | Ver el refuerzo del Tuerto |
| Tres fallos seguidos en la sesión | Esta vez no | Reme: «Vamos a bajar una marcha. Una rueda más sencilla y seguimos.» | Siguiente rueda |

**Foco y anuncios.** Al aparecer, el foco va al veredicto (`h2` con `tabindex="-1"`) y la región
`aria-live` anuncia: «La rueda encaja. +40 monedas» o «Esta vez no. Ha saltado la alarma». El orden
de lectura es el orden visual.

**Movimiento reducido.** El piloto (verde o rojo) se enciende sin latir; la ficha aparece con
fundido de 120 ms (Reducidas) o sin transición (Mínimas). La rueda alineada no gira.

---

### P10 Ficha del Escribano (error real de `rustc` anotado)

**Objetivo.** Enseñar a leer el error real: qué regla falla, dónde, por qué y cómo arreglarlo, con
el mensaje original al alcance.

**Anatomía** (dirección §6.5 + temario §1.4): encabezado (icono de forma, frase llana, sello con el
artículo `E0382`), código implicado con las líneas marcadas y notas al margen en español, mini
lámina del problema, «Cómo arreglarlo» (de 1 a 3 opciones de la más recomendable a la menos, cada
una con su coste), mensaje original plegado con lectura guiada, enlace al Libro y al índice de
errores, botones.

**Escritorio, compacta (zona B) y ampliada (zonas B y C, nunca tapa la A).**

```
╭─ ficha de papel marfil (textura 4 %) ───────────────────────────────── sello: Artículo E0382 ─╮
│ ✕  No compila: usas botin después de haber entregado su llave                                 │
│                                                                                               │
│   4 │ let botin = String::from("lingotes");                                                    │
│   5 │ guardar(botin);         aquí la llave pasa a guardar                                     │
│   6 │ println!("{botin}");    y aquí intentas usarla                                            │
│                                                                                               │
│  ╭ mini lámina ────────────────────────────────╮                                              │
│  │ casillero botin: gancho vacío, sello Movido  │                                              │
│  │ casillero _maletin (en guardar): la llave    │                                              │
│  ╰──────────────────────────────────────────────╯                                              │
│                                                                                               │
│  Cómo arreglarlo                                                                              │
│  Presta en vez de entregar: guardar(&botin), y cambia el parámetro a &str. No cuesta nada.     │
│  O encarga un duplicado: guardar(botin.clone()). Funciona, pero copia los datos.               │
│                                                                                               │
│  ▾ Ver el mensaje original de rustc                                                           │
│  ┌ original (inglés) ───────────────────────────────┐ ┌ cómo leerlo ──────────────────────────┐│
│  │ error[E0382]: borrow of moved value: `botin`     │ │ ① Qué pasó: se presta un valor que ya ││
│  │  --> src/main.rs:6:16                            │ │   se entregó.                         ││
│  │ 4 |     let botin = String::from("lingotes");    │ │ ② Dónde: línea 6, columna 16. Pulsa   ││
│  │   |         ----- move occurs because ...        │ │   la flecha para ir a esa línea.      ││
│  │ 5 |     guardar(botin);                          │ │ ③ Las rayas ---- señalan líneas       ││
│  │   |             ----- value moved here           │ │   relacionadas; los ^^^^, el problema.││
│  │ 6 |     println!("{botin}");                     │ │ ④ help: suele traer el arreglo, pero  ││
│  │   |                ^^^^^ value borrowed here ... │ │   no siempre el mejor.                ││
│  │ help: consider cloning the value ...             │ │                                       ││
│  └──────────────────────────────────────────────────┘ └───────────────────────────────────────┘│
│  Este informe es de rustc 1.100. En tu versión puede cambiar alguna palabra.                  │
│  Leer en el Libro: 4.1 ¿Qué es el ownership?     Índice oficial de errores: E0382             │
│                                                     [ Ver la lámina paso a paso ] [ Ampliar la ficha ]│
╰───────────────────────────────────────────────────────────────────────────────────────────────╯
```

Los números rodeados de la lectura guiada codifican el **orden de lectura** del mensaje (es la
habilidad que se entrena), por eso se quedan.

**Interacciones.**

- Pasar el puntero o el foco por una parte del original ilumina su traducción y al revés (enlace
  en los dos sentidos). Las partes del original son botones de texto («Explicar esta parte»).
- La flecha `-->` es un enlace que lleva la ventanilla de código a esa línea y la resalta.
- «Ver la traducción completa» muestra una tabla de dos columnas (original y traducción) para quien
  prefiere leerlo seguido.
- Si el ajuste «Abrir el mensaje original de rustc» está activo, el original aparece desplegado.

**Variantes.** Rechazo (✕, error); **nota al margen** (aviso: triángulo con !, letra a lápiz
`t-lapiz`, no bloquea: «Nota al margen: la variable `herramienta` no se usa. No impide abrir, pero
ensucia el trabajo.»); **Conforme** (✓, sello «Conforme. Doy fe.» y salida del programa).

**Error sin plantilla de traducción.** Se muestra el original con la anatomía general: «Este
artículo todavía no está en el cuaderno. Así se lee cualquier error: la primera línea dice qué
pasó, la flecha dice dónde y `help:` propone un arreglo.»

**Accesibilidad.** La ficha es una región con `aria-labelledby` a su título. El original lleva
`lang="en"` (WCAG 3.1.2) y se presenta como texto preformateado; el lector lo lee línea a línea.
Los símbolos `^^^^` y `----` tienen descripción alternativa en la lectura guiada (el lector no los
pronuncia con sentido).

**Movimiento.** Sale del ventanuco del Escribano con fundido y 12 px de desplazamiento (200 ms);
solo fundido de 120 ms en Reducidas; aparece sin más en Mínimas. Sonido: carro de máquina de
escribir y campanilla (rechazo), lápiz (nota), sello (conforme).

---

### P11 Parte de la inspectora (pánico al ejecutar)

**Objetivo.** Separar para siempre «no compila» (Escribano, antes) de «se detiene al ejecutar»
(inspectora, después).

```
╭─ parte de la inspectora (hoja de libreta, acento gris azulado) ──────────────────────────────╮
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

En la zona A, la **linterna** de la inspectora: un cono de luz cálida desde el margen hasta la
línea del pánico (degradado estático, no animado en Reducidas y Mínimas) y el icono de linterna en
el margen. Sonido: clic de linterna y pasos (subtítulo «[llega la inspectora]»).

---

### P12 Lámina explicativa con manivela

**Objetivo.** Ver, paso a paso, lo que cambia en la memoria con cada línea, con la misma metáfora
siempre.

**Dónde aparece.** Incrustada en la zona B (tras responder, con rayos X o en el plan del Jefe) y a
pantalla completa (`/distrito/[id]/lamina/[guion]`, botón «Ampliar la lámina»).

**Escritorio, pantalla completa.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Lámina: mover un String ╮   El Puerto, rueda 4                [ Volver a la rueda ]  Pausa      │
│ ╰─────────────────────────╯                                                                       │
│ ╭─ código ───────────────────────────────╮ ╭─ lámina (SVG generado) ──────────────────────────╮  │
│ │  1  fn main() {                        │ │ mostrador (pila)            consigna (montículo) │  │
│ │  2      let botin = String::from(..);  │ │ ┌ bandeja de main ───────┐   ┌───┬───┬───┐       │  │
│ │▶ 3      let maleta = botin;            │ │ │ botin  ╳╳╳ Movido      │   │07 │08 │09 │       │  │
│ │  4      println!("{botin}");           │ │ │ maleta [llave]─────────┼──▶│   │oro│   │       │  │
│ │  5  }                                  │ │ └────────────────────────┘   └───┴───┴───┘       │  │
│ ╰────────────────────────────────────────╯ │ Los números de taquilla son de ejemplo.          │  │
│                                            ╰──────────────────────────────────────────────────╯  │
│  Línea 3: la llave de la taquilla 08 pasa de botin a maleta. botin ya no se puede usar.          │
│                                                                                                  │
│  Manivela   [ Volver al principio ] [ Paso atrás ] [ Paso adelante ] [ Hasta el final ]           │
│             [ Reproducir ]   Velocidad ├──●──┤ 1×    Paso 2 de 4                                  │
│  Ver como tabla    Qué significa cada forma    Simplificado: no muestra la capacidad del String   │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.**

```
┌──────────────────────────────────────┐
│ [ Volver a la rueda ]  Lámina        │
│ Línea 3: let maleta = botin;         │  la línea actual, siempre
│ ╭──────────────────────────────────╮ │
│ │ (lámina SVG a 358 px; se         │ │
│ │  redistribuye en vertical:       │ │
│ │  mostrador arriba, consigna      │ │
│ │  abajo)                          │ │
│ ╰──────────────────────────────────╯ │
│ La llave de la taquilla 08 pasa de   │
│ botin a maleta. botin ya no se puede │
│ usar.                                │
│ Ver el código completo               │
│ Ver como tabla                       │
│ ╭──────────────────────────────────╮ │
│ │ [ Paso atrás ] [ Paso adelante ] │ │ barra fija de manivela;
│ │ (i)(i)(i)        Paso 2 de 4     │ │ (i): iconos con nombre:
│ │                                  │ │ volver al principio,
│ │                                  │ │ reproducir, hasta el final
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**Interacciones.**

- **Por defecto, paso a paso manual.** «Reproducir» avanza solo con un tiempo por paso de
  `máx(2,5 s; 50 ms por carácter de la narración) ÷ velocidad`, para que dé tiempo a leer la
  narración. Se para al llegar al paso con error y en el último.
- La línea actual lleva flecha de latón en el margen y fondo `linea-actual`, y
  `aria-current="step"`.
- La lámina muestra el estado **después** de ejecutar la línea actual; lo que cambió en ese paso
  lleva un **halo estático** (contorno de 2 px de latón) durante ese paso.
- Enlace en los dos sentidos: foco o puntero sobre `botin` en el código ilumina su casillero, y al
  revés.
- «Ver como tabla»: tabla accesible con una fila por paso y columnas por variable y su estado (la
  misma información sin dibujo).
- «Qué significa cada forma»: leyenda (dueño: contorno sólido grueso; pase de visita: discontinuo
  con ojo; pase de obra: doble con llave inglesa; movido: rayado con sello; liberado: punteado).
- Si se pulsa «Paso adelante» durante una animación, se salta al estado final del paso.
- El sello **Simplificado**, si lo hay, siempre lleva al lado qué deja fuera.

**Estados.** Guion con error: el paso del error muestra la ficha del Escribano en miniatura dentro
de la lámina y la narración lo dice («Línea 4: aquí el Escribano para el mecanismo: E0382»). Guion
que no carga: texto «La lámina no se ha podido dibujar. Aquí tienes la explicación paso a paso en
texto» + la tabla.

**Atajos.** Con el foco en la manivela o en la lámina: `←` `→`, `Espacio`, `Inicio`, `Fin`; `T`
alterna la vista de tabla.

**Movimiento reducido.** Completas: la llave viaja por un camino (320 ms) y la línea se desplaza
(160 ms). Reducidas: la llave aparece en su sitio nuevo con el halo; sin desplazamientos. Mínimas:
igual, sin halo animado (el halo es un contorno fijo). En todos los niveles, nada se mueve sin que la
persona lo pida, salvo con «Reproducir».

**Narración accesible.** Cada paso tiene una frase que se lee en `aria-live="polite"` y se muestra
como subtítulo. El SVG lleva `role="img"` con `<title>` y `<desc>` del estado del paso.

---

### P13 Caja abierta: «La apertura»

**Objetivo.** El único momento orquestado del juego. Lo dispara la persona con «Girar la manivela».

**Versiones** (tiempos de la dirección §5.2):

| Versión | Cuándo | Dónde ocurre | Duración |
|---|---|---|---|
| Corta | Cajas normales | En la zona B (la puerta de la caja), sin agrandarla | ~800 ms: dial al cero, clac, puerta entreabierta |
| Completa | Caja del distrito | La puerta crece hasta ocupar la pantalla (400 ms) y sigue la secuencia completa | ~2,6 s + 400 ms |
| Cámara final | Banco Central | Pantalla completa; los 15 pestillos se retiran uno a uno con su nombre grabado | ~6 s [depende: arte] |

**Guion de la completa (escritorio).**

```
 0 ms           400 ms           700 ms             1300 ms             2100 ms          2600 ms
 ╭──────────╮   ╭──────────╮     ╭──────────╮       ╭───────╮ ░░░░░      ╭───────╮ ░░░░   Resumen
 │ ═╭───╮═  │   │ ═╭───╮═  │     │  ╭───╮   │       │      ╱│░ luz ░     │ +320  │░░░░   de la caja
 │  │ ● │   │   │  │●╲ │   │     │ ◁│ ● │▷  │       │     ╱ │░ de  ░     │monedas│░░░░   (P14)
 │ ═╰───╯═  │   │ ═╰───╯═  │     │  ╰───╯   │       │    ╱  │░sodio░     │(insig)│░░░░
 │ ◉◉◉◉◉◉◉◉ │   │ cerca cae│     │pestillos │       │puerta │░░░░░░     ╰───────╯
 ╰──────────╯   ╰──────────╯     ╰──────────╯       ╰───────╯
 el botón        tres saltos     uno a uno,          se abre; sello       monedas cuentan;
 se hunde 1 px   de trinquete    120 ms entre cada   «Conforme»           la insignia se clava
```

**Interacciones.**

- Al pulsar «Girar la manivela», el foco pasa al botón **«Saltar la animación»**, visible en la
  esquina inferior derecha durante toda la escena. Cualquier clic, `Espacio`, `Intro` o `Escape`
  también salta al estado final.
- Al terminar (o saltar), la navegación lleva a P14 y el foco va a su `h1`.
- La región `aria-live` anuncia una sola vez el resultado: «Caja abierta. Botín: 320 monedas.
  Insignia conseguida: Manos limpias». No se anuncian los pasos de la animación.
- Subtítulos de sonido (si están activos): «[clac]», «[pestillos]», «[la puerta se abre]»,
  «[monedas]», «[insignia conseguida]».

**Movimiento reducido** (dirección §5.5). Reducidas: fundido de 200 ms al estado abierto, un solo
«clac», luz cálida instantánea. Mínimas: cambio directo al estado abierto y al resumen. Ajuste
adicional «La apertura: completa en las cajas del distrito / siempre corta / solo el resultado».

**Seguridad fotosensible.** La luz de sodio es un fundido único hacia más cálido (no hay
transiciones opuestas que formen un destello). Ningún elemento parpadea.

**Móvil.** Siempre a pantalla completa (la zona B no existe); misma secuencia y mismas salidas.

---

### P14 Resumen de la caja

**Objetivo.** Ver qué se ha ganado y qué se ha aprendido, y seguir.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Caja abierta ─────────────╮                                                                     │
│ │ El Puerto. Caja fuerte 2  │                                                                     │
│ ╰───────────────────────────╯                                                                     │
│  Botín de la caja: 280 monedas de 320 posibles                                                   │
│  ├████████████████████████████████████▒▒▒▒░░░░┤                                                  │
│   ganado 280                        alarmas −20  pistas −20                                       │
│                                                                                                  │
│  Ruedas: 8 de 8. A la primera: 6. Con pista: 1 (estetoscopio). Volvieron: 1.                      │
│                                                                                                  │
│  Llaves que has trabajado                                                                        │
│  (llave) Mover             tallada: 3 de 5 dientes (antes 2)                                     │
│  (llave) Copy y clone      tallada: 2 de 5 dientes (antes 1)                                     │
│                                                                                                  │
│  Insignia nueva   (insignia de plata) Manos limpias: abre una caja sin pedir ninguna pista.      │
│                                                                                                  │
│  (bocadillo) Reme: «La rueda que volvió es la que más se te va a quedar. Palabra de telegrafista.»│
│                                                                                                  │
│  [ Siguiente caja ]   [ Volver al plano ]        Repasar las ruedas de esta caja                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Una columna con el mismo orden; botones al final.

**Interacciones.** «Repasar las ruedas de esta caja» despliega la lista de ruedas con su resultado
y un enlace a la explicación de cada una (para volver a leerla, sin volver a jugarla). La barra de
botín (C05) muestra la composición, no solo el total.

**Estados.** Sin insignia nueva: no aparece ese bloque (sin «Ninguna insignia»). Caja hecha en
práctica: «Caja practicada. Las llaves sí han cambiado; el botín no.».

**Textos.** «Caja abierta», «Botín de la caja: 280 monedas de 320 posibles», «Siguiente caja»,
«Volver al plano», «Repasar las ruedas de esta caja».

---

### P15 Resumen del distrito

**Objetivo.** Celebrar el pestillo retirado, cerrar el capítulo y abrir el siguiente.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto terminado ╮                                                                           │
│ ╰─────────────────────╯                                                                           │
│  ╭─ la puerta de la cámara (render) ──────────────────╮   Pestillo 5 retirado                     │
│  │ ▬▬ ▬▬ ▬▬ ▬▬ [▬▬ El Puerto] ▭▭ ▭▭ ▭▭ ▭▭ ▭▭ ...       │   5 de 15 pestillos retirados             │
│  ╰────────────────────────────────────────────────────╯   Rango del distrito: oficial             │
│                                                                                                  │
│  Llaves del distrito: 7 talladas, 2 pulidas.                                                     │
│  Insignia del distrito (latón): Una llave, un dueño.                                             │
│                                                                                                  │
│  Se abre: El Archivo Municipal (parada 6). Pases de visita y pases de obra.                       │
│                                                                                                  │
│  Para practicar fuera del juego                                                                  │
│  Etapa 07 del repositorio: cargo run --example etapa07_struct_caja        [ Copiar orden ]       │
│  Rustlings: ejercicios 06_move_semantics (en inglés)                                              │
│  Libro: 4.1 ¿Qué es el ownership?                                                                 │
│                                                                                                  │
│  [ Ir a El Archivo Municipal ]   [ Volver al plano ]                                              │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Movimiento.** El pestillo de este distrito se retira con su clic metálico (parte de la apertura
completa); aquí ya aparece retirado. Reducidas y Mínimas: estado final directo.

---

### P16 Llavero (dominio y repaso espaciado)

**Objetivo.** Ver qué conceptos dominas, cuáles piden repaso y qué falta para pulir cada llave.

**Modelo visual.** Una **llave por concepto**, colgada de una **anilla por distrito**. Los
**dientes** de la llave codifican la caja de Leitner del temario (§6.2): es información real, no
adorno.

| Caja de Leitner | Llave | Texto que la acompaña |
|---|---|---|
| 0 Nuevo | En bruto: sin dientes | «En bruto» |
| 1 y 2 Aprendiendo | 1 o 2 dientes | «Tallada: 2 de 5 dientes» |
| 3 Afianzando | 3 dientes | «Tallada: 3 de 5 dientes» |
| 4 sin cumplir las condiciones de dominio | 4 dientes, sin pulir | «Tallada: 4 de 5. Para pulirla, acierta en otro tipo de reto» |
| 4 Dominado | 4 dientes, pulida (brillo de latón) | «Pulida» |
| 5 Consolidado | 5 dientes, pulida y con la marca del maestro grabada | «Pulida y grabada» |
| Repaso vencido (cualquier caja) | Mancha de herrumbre sobre la llave + icono de mancha | «Oxidada: toca repasar» |

La oxidación **no baja** de caja (temario: «Nunca se baja de caja por no jugar»): solo pide repaso.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Llavero ╮                                                           [ Volver a la portada ]     │
│ ╰─────────╯                                                                                       │
│  34 llaves pulidas de 152. 6 oxidadas: repasarlas lleva unos 8 minutos.   [ Repasar ahora ]       │
│  Mostrar  (•Todas )( Oxidadas )( Por pulir )( En bruto )                 Ver como tabla           │
│                                                                                                  │
│  ╭─ anilla: 1 Barrio de los Casilleros ───────────────────────────╮ ╭─ Copy y clone ───────────╮ │
│  │ (llave) let           (llave) mut          (llave) const       │ │ Distrito 5, El Puerto    │ │
│  │ pulida                pulida               tallada 3 de 5      │ │ La fotocopia y el        │ │
│  │ (llave) shadowing                                              │ │ duplicado. En Rust: Copy │ │
│  │ oxidada: toca repasar                                          │ │ y clone().               │ │
│  ╰────────────────────────────────────────────────────────────────╯ │                          │ │
│  ╭─ anilla: 5 El Puerto ──────────────────────────────────────────╮ │ Oxidada: el repaso tocaba│ │
│  │ (llave) Dueño único   (llave) Mover   (llave) Copy y clone ◀    │ │ hace 4 días.             │ │
│  │ tallada 3 de 5        tallada 3 de 5  oxidada                  │ │ Tallada: 2 de 5 dientes. │ │
│  │ (llave) Liberar (drop)                                         │ │ Aciertos limpios en 1    │ │
│  │ en bruto                                                       │ │ tipo de reto y en 2 días.│ │
│  ╰────────────────────────────────────────────────────────────────╯ │ Ojo: dos veces supusiste │ │
│  ┆ anillas 6 a 15 (las bloqueadas se ven con sus llaves en bruto)   │ que un String se copia   │ │
│                                                                     │ al asignarlo.            │ │
│                                                                     │ [ Practicar esta llave ] │ │
│                                                                     │ Leer en el cuaderno      │ │
│                                                                     ╰──────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Lista de anillas plegables (la del distrito actual abierta); tocar una llave abre su
detalle a pantalla completa. «Repasar ahora» fijo abajo si hay llaves oxidadas.

**Interacciones.** Cada anilla es una sección con encabezado; cada llave, un botón con nombre
accesible completo («Copy y clone: tallada, 2 de 5 dientes, oxidada»). «Ver como tabla» muestra
concepto, distrito, estado, próxima fecha de repaso y aciertos limpios por tipo. «Practicar esta
llave» lanza 3 ruedas de ese concepto.

**Estados.** Vacío (al empezar): «Todavía no tienes llaves. Cada concepto que practiques te dará una.
La primera llega en la Estación del Norte.» [Ir a la Estación del Norte]. Sin oxidadas: el resumen
dice «Todas tus llaves brillan» y no hay botón de repaso.

**Movimiento reducido.** Las llaves no se balancean en ningún nivel (sería movimiento sin
motivo). Al pulir una llave en el resumen del repaso: un único destello del metal (Completas),
cambio directo (Reducidas y Mínimas).

---

### P17 El trabajito de la noche (repaso)

**Objetivo.** Un repaso corto y mezclado (hasta 10 ruedas, de 8 a 12 minutos) que desoxida llaves.

**Pantalla.** Es P08 con estas diferencias:

- Placa: «El trabajito de la noche» y «Rueda 3 de 10».
- En lugar de las ruedas de una caja, la tira de **llaves que se repasan** (C07 en tamaño pequeño),
  con la actual marcada.
- El **cuaderno está cerrado** durante el repaso (práctica de recuperación), deshabilitado con su
  motivo visible.
- Sin alarma general; el botín del repaso es el del día [depende: mecánicas].
- No hay apertura: al terminar, resumen.

**Resumen del repaso.**

```
╭ Trabajito terminado ╮
  Has desoxidado 5 de 6 llaves.
  (llave) Mover           pulida (antes: oxidada)       próximo repaso: dentro de 16 días
  (llave) Copy y clone    tallada 3 de 5 (antes 2)      próximo repaso: dentro de 3 días
  (llave) Préstamos       sigue oxidada: vuelve mañana  la fallaste; volverá con otro código
  Noches seguidas: 4. (Un día libre por semana no la rompe.)
  [ Seguir el golpe ]   [ Volver al llavero ]
```

**Estado vacío** («Noche libre»): «Todas tus llaves brillan. Vuelve mañana o sigue el golpe.»
[Seguir el golpe] [Practicar una caja suelta].

**Racha.** Solo aparece aquí y en el expediente; nunca en avisos ni en la portada (anti-pilar «no
manipula»). Ajuste para ocultarla.

---

### P18 Insignias (vitrina)

**Objetivo.** Ver las insignias conseguidas y qué hay que hacer para las demás.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Insignias ╮   12 de 40 conseguidas         Mostrar (•Todas )( Por distrito )( Por conseguir )    │
│ ╰───────────╯                                                          [ Volver a la portada ]    │
│  ╭─ estuche de terciopelo verde (filete de pan de oro: uno de los tres sitios con ornamento) ──╮  │
│  │   (◆)          (◆)          (◆)          ( )          ( )          (◆)                       │  │
│  │ Primer clac   Manos       Lector de   hueco con    hueco con    Una llave,                 │  │
│  │ hierro        limpias     letra       silueta      silueta      un dueño                   │  │
│  │               plata       pequeña                               latón                      │  │
│  │                           latón                                                            │  │
│  │   (◆)          ( ? )        ...                                                            │  │
│  ╰────────────────────────────────────────────────────────────────────────────────────────────╯  │
│  ╭ Manos limpias ─────────────────────────────────────────────────────────────────────────────╮  │
│  │ Plata. Abre una caja sin pedir ninguna pista. «Ni estetoscopio ni chuleta.»                  │  │
│  │ Conseguida en El Puerto, el 14 de diciembre de 2026.                                         │  │
│  ╰────────────────────────────────────────────────────────────────────────────────────────────╯  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Estuche en rejilla de 3 columnas (insignias de 96 px); el detalle se abre como hoja
inferior.

**Interacciones.** La rejilla es una lista de botones (no una rejilla ARIA: no hace falta navegación
bidimensional). Cada insignia: «Manos limpias, plata, conseguida» o «Doble comprobación, plata, por
conseguir: escribe 10 pruebas que pasen en La Maqueta». Las bloqueadas muestran su condición tal
cual; las **secretas**, solo «Insignia secreta: sigue jugando».

**Metales.** Hierro (comunes), latón (de distrito), plata (de maestría), pan de oro (secretas y
finales). El metal siempre va escrito: el brillo no es el único indicador.

**Estado vacío.** «Aún no tienes insignias. La primera se gana al abrir la consigna de la Estación
del Norte.» [Ir a la Estación del Norte].

---

### P19 Expediente (estadísticas y progreso global)

**Objetivo.** Saber cómo vas y qué hacer para mejorar, sin compararte con nadie.

**Forma.** Un **expediente de la Jefatura**: hoja con renglones, cada métrica en su renglón con su
cifra escrita, una barra cuando ayuda y **una acción sugerida**. Nada de mosaico de cifras grandes
con iconos (el *default* de panel de control).

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Tu expediente ╮  Gato. Rango: oficial (34 de 60 llaves pulidas para maestro)   [ Volver ]       │
│ ╰───────────────╯                                                                                 │
│  Llaves pulidas       34 de 152        ├███████░░░░░░░░░░░░░░░░┤     Repasar 6 llaves oxidadas     │
│  Pestillos            5 de 15          ▬▬▬▬▬▭▭▭▭▭▭▭▭▭▭                                            │
│                                                                                                  │
│  A la primera, por distrito (sin pistas, primer intento)                                          │
│   1 Casilleros         82 %   ├████████████████▌   ┤                                             │
│   2 Mercado            76 %   ├███████████████▏    ┤                                             │
│   5 El Puerto          58 %   ├███████████▋        ┤   El Puerto cuesta a todo el mundo.           │
│                                                         Ver la lámina de mover otra vez            │
│  Pistas                estetoscopio en 12 ruedas, rayos X en 5, chuleta en 2                      │
│  Lo que recuerdas      78 % en repasos de 7 días o más (hace un mes: 71 %)                        │
│  Cuando dices «Seguro» aciertas el 91 %; cuando dices «Estoy probando», el 48 %.                  │
│  Ideas que se te resisten                                                                         │
│   «Un String se copia al asignarlo» (2 veces)                    Practicar el contraste           │
│  Errores de rustc arreglados sin pistas  14   Artículos leídos  9 de 45                            │
│  Código real (escritorio)  2 cajas del distrito escritas y compiladas                             │
│  Tiempo jugado  6 h 40 min      Noches seguidas  4                                                │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Reglas de presentación** (temario §7.2 y guía de visualización de datos):

- Cada cifra con su texto; las barras son horizontales, con el valor escrito al final, sobre el
  raíl grabado del regulador, en latón. Sin colores semánticos para «bien» o «mal».
- La tendencia («hace un mes: 71 %») se escribe; si se dibuja, es una línea de cuatro puntos con
  su tabla equivalente.
- Sin clasificaciones contra otras personas.
- Cada bloque termina, si procede, con **una** acción.

**Móvil.** Los renglones se apilan: etiqueta, cifra y barra debajo; la acción, en su línea.

**Estado vacío.** «Tu expediente está en blanco. Se rellena solo mientras juegas.» [Seguir el golpe].

---

### P20 Cuaderno (apuntes, glosario, láminas y artículos del Escribano)

**Objetivo.** Consultar lo aprendido: definiciones, metáforas, errores de `rustc` explicados y
apuntes propios automáticos.

**Pestañas** (C12): **Apuntes** (un apunte por concepto practicado, con su ejemplo y las ideas que
se te resistieron), **Glosario** (término real, en el juego, definición de una línea, término en
inglés, enlace al Libro), **Láminas** (el libro de metáforas: el vocabulario visual de la dirección
§6.2, con cada lámina reproducible y lo que la metáfora **no** dice), **Artículos del Escribano**
(cada código de error del temario con su explicación, ejemplo y cuántas veces lo has visto).

**Escritorio (maestro y detalle).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Cuaderno ╮  ( Apuntes )(•Glosario )( Láminas )( Artículos del Escribano )      [ Volver ]       │
│ ╰──────────╯  Buscar en el cuaderno ╭──────────────────────────╮                                  │
│                                     │ préstamo                 │                                  │
│                                     ╰──────────────────────────╯                                  │
│  ╭ términos ──────────────────╮  ╭─ préstamo, referencia ───────────────────────────────────────╮ │
│  │ A  B  C  D  E  ...  (índice│  │ En inglés: borrow, reference.                                │ │
│  │ por letra)                 │  │ En el juego: el pase de visita (&) y el pase de obra (&mut). │ │
│  │ préstamo, referencia     ◀ │  │ Usar un valor sin quedártelo.                                │ │
│  │ prueba                     │  │                                                              │ │
│  │ pila                       │  │ let mirada = &botin;   // pase de visita                     │ │
│  │ ...                        │  │                                                              │ │
│  ╰────────────────────────────╯  │ Lo que la metáfora no dice: mientras haya pases de visita en │ │
│                                  │ uso, nadie puede modificar ni mover el valor, ni el dueño.   │ │
│                                  │ Ver la lámina   Leer en el Libro: 4.2 Referencias y préstamos│ │
│                                  ╰──────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Pestañas desplazables horizontalmente (con indicador de que hay más); lista → detalle a
pantalla completa con «Volver a la lista».

**Dentro de una caja.** El cuaderno se abre como panel lateral derecho (sobre la zona B, nunca sobre
el código), con la misma estructura y búsqueda. En el repaso está cerrado.

**Búsqueda.** Busca en las cuatro pestañas a la vez, sin distinguir tildes ni mayúsculas
(«prestamo» encuentra «préstamo»). Sin resultados: «No hay nada con "prestamos" en tu cuaderno.
Prueba con otra palabra o mira el glosario completo.»

**Estados vacíos.** Apuntes al empezar: «Tu cuaderno está en blanco. Cada concepto que aprendas se
apuntará aquí solo, con su ejemplo.» Artículos sin ver: los artículos no vistos aparecen igual
(se pueden leer), marcados como «Todavía no te lo has encontrado».

---

### P21 Mercado de El Tuerto (pistas)

**Objetivo.** Pedir ayuda graduada sin salir de la rueda y sin tapar el código.

**Escritorio.** Panel lateral derecho, no modal, sobre la zona B (el carrito se despliega como una
caja de herramientas). El dial se acopla a la zona C mientras el carrito está abierto.

```
╭─ El carrito del Tuerto ─────────────────────────────────╮
│ (retrato) El Tuerto: «Psst. ¿Atascado? Yo vendo pistas, │
│ no milagros.»                                           │
│ Tienes 340 monedas. Esta rueda da 40.                   │
│                                                         │
│ 1 Estetoscopio                                          │
│   Te dice qué concepto está en juego y qué preguntarte. │
│   Cuesta 10 monedas (una cuarta parte de la rueda).     │
│   [ Usar el estetoscopio ]                              │
│ 2 Rayos X                                               │
│   Marca dónde mirar y abre la lámina en esa línea.      │
│   Cuesta 20 monedas. Disponible tras el estetoscopio.   │
│ 3 Chuleta                                               │
│   Un caso parecido resuelto; si hay opciones, deja dos. │
│   Cuesta 30 monedas. Disponible tras los rayos X.       │
│                                                         │
│ Silenciador                                             │
│   Si fallas, no salta la alarma y puedes volver a       │
│   intentarlo. Se pone antes de probar. Cuesta 20.       │
│   [ Poner el silenciador ]                              │
│                                                         │
│ La explicación completa llega siempre al final, uses    │
│ pistas o no.                     [ Cerrar el carrito ]  │
╰─────────────────────────────────────────────────────────╯
```

Los números 1, 2 y 3 son el orden obligatorio de la escalera (temario §4.2): información real.
Precios: el temario usa porcentajes del botín de la rueda; la dirección, monedas fijas. La interfaz
muestra las dos cosas [depende: mecánicas].

**Móvil.** Hoja inferior modal de hasta el 70 % de la altura, con el mismo contenido.

**Dónde aparece cada pista usada.**

| Pista | Dónde se ve | Ejemplo |
|---|---|---|
| Estetoscopio | Bocadillo fijo del Tuerto bajo el enunciado (zona C) | «Escucha: esta cerradura va de préstamos. Mira qué pases hay vivos en la línea 4.» |
| Rayos X | Líneas resaltadas en la zona A (contorno de latón en el margen, no color de fondo solo) y la lámina abierta en la zona B en esa línea; en opción múltiple, un distractor descartado | «Rayos X: mira las líneas 3 y 4.» |
| Chuleta | Ficha de papel en la zona B con el caso parecido resuelto; en opción múltiple quedan dos | «Un caso parecido: aquí `primero` se usa antes del `push`, y compila.» |
| Silenciador | Icono junto a la placa y línea bajo el botón principal | «Silenciador puesto.» |

**Sin monedas suficientes** [desviación D2]: el botón dice lo mismo («Usar el estetoscopio») y,
encima, el Tuerto: «Aquí no se fía... Bueno, por esta vez te lo apunto. Se descuenta de tu próximo
botín.»

**Ayuda gratis tras 3 minutos sin responder** (temario §6.6): aviso no modal dentro de la zona C,
sin sonido insistente: «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.» [Usar el
estetoscopio gratis] [Ahora no]. Solo una vez por rueda. No es un temporizador: no cambia nada si
se ignora.

**Accesibilidad.** Panel `role="complementary"` con `aria-labelledby` al título; al abrirse, el foco
va al título; `Escape` lo cierra y devuelve el foco a «Pedir pista al Tuerto». Las pistas aún no
disponibles son texto (no botones deshabilitados), con la condición escrita.

---

### P22 Ajustes

**Objetivo.** Ajustar presentación, sonido, aprendizaje y datos, viendo el efecto al momento.

**Secciones** (detalle completo de cada ajuste en §7.1): Aspecto, Lectura, Movimiento, Texto y
diálogos, Sonido, Accesibilidad, Aprendizaje, Controles, Tus datos y Taller (solo escritorio).

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Ajustes ╮                                                          [ Volver a la portada ]      │
│ ╰─────────╯                                                                                       │
│  ╭ secciones ─────────╮  ╭─ Lectura ───────────────────────────────────────────────────────────╮ │
│  │ Aspecto            │  │ Tamaño del texto       ├────────●──────────────┤ 125 %              │ │
│  │ Lectura          ◀ │  │                        Afecta a todo el texto y al código.          │ │
│  │ Movimiento         │  │ Fuente                 (•) Archivo, la del juego                    │ │
│  │ Texto y diálogos   │  │                        ( ) Atkinson Hyperlegible, para leer mejor   │ │
│  │ Sonido             │  │ Espaciado del texto    (•) Normal   ( ) Amplio                      │ │
│  │ Accesibilidad      │  │ Lectura fácil          [ ] Textos más cortos y directos             │ │
│  │ Aprendizaje        │  │ Líneas largas de código (•) Ajustar en pantallas estrechas          │ │
│  │ Controles          │  │                         ( ) Ajustar siempre   ( ) No ajustar nunca  │ │
│  │ Tus datos          │  │ Términos en inglés     [x] Mostrar el término original entre        │ │
│  │ Taller             │  │                            paréntesis: préstamo (borrow)            │ │
│  ╰────────────────────╯  │                                                                     │ │
│                          │ ╭─ muestra en vivo ───────────────────────────────────────────────╮ │ │
│                          │ │ «Mover (en Rust, move) es entregar la llave.»                    │ │ │
│                          │ │ 1  let maleta = botin;                                           │ │ │
│                          │ ╰─────────────────────────────────────────────────────────────────╯ │ │
│                          │                                     Restablecer esta sección        │ │
│                          ╰─────────────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Lista de secciones → sección a pantalla completa con «Volver a Ajustes». La muestra en
vivo va arriba, fija mientras se cambian los ajustes de esa sección.

**Interacciones.**

- **Sin botón Guardar**: cada cambio se aplica y se guarda al momento. La placa de la sección
  «Aspecto» cambia de luz en vivo al cambiar de modo (dirección §4.3.6).
- Cada ajuste tiene etiqueta visible y una línea de ayuda que dice a qué afecta.
- «Restablecer esta sección» aplica los valores por defecto y muestra un aviso con «Deshacer»
  (10 s, y queda en Avisos recientes); no pide confirmación porque se puede deshacer.
- Los ajustes que vienen del sistema lo dicen: «Animaciones: Reducidas (como pide tu sistema)».

**Estados.** Web sin almacenamiento local (modo privado estricto): «No podemos guardar tus ajustes en
este navegador. Se aplicarán hasta que cierres la pestaña.»

---

### P23 Pausa

**Objetivo.** Detenerse, ajustar lo urgente y salir sin perder nada.

```
╭─ Pausa ──────────────────────────────────────────╮
│ El Puerto. Caja fuerte 2. Rueda 4 de 8           │
│ Tu progreso se guarda solo después de cada rueda.│
│ Guardado hace 3 segundos.                        │
│                                                  │
│ [ Seguir en la caja ]                            │
│                                                  │
│ Ajustes rápidos                                  │
│ Modo de color      [◐] [☾] [☀]                   │
│ Tamaño del texto   ├────●──────┤ 110 %           │
│ Animaciones        ( Completas )(•Reducidas )( Mínimas )│
│ Volumen general    ├──────●────┤ 60 %            │
│ Subtítulos de sonido  [x]                        │
│ Todos los ajustes                                │
│                                                  │
│ Atajos de teclado                                │
│ Avisos recientes (2)                             │
│ Volver al plano                                  │
│ Volver a la portada                              │
╰──────────────────────────────────────────────────╯
```

Diálogo modal (`<dialog>`); el foco va a «Seguir en la caja». La música baja 8 dB mientras está
abierta. «Volver al plano» no pide confirmación (no se pierde nada, D4); si hay una respuesta
elegida sin probar, avisa en la propia pausa: «Tu respuesta sin probar no se guarda».

---

### P24 Créditos

**Objetivo.** Reconocer a quien hizo el juego y cumplir las licencias (fuentes OFL, sonidos,
bibliotecas, Ferris CC0, traducción del Libro).

**Contenido.** Secciones con encabezados: Quién lo ha hecho; Personajes y mundo; Arte 2D y 3D;
Música y sonido (con autor, licencia y enlace de cada recurso de terceros); Fuentes (Besley,
Archivo, Recursive, Atkinson Hyperlegible Next, con su OFL); Bibliotecas (Svelte, Tauri, CodeMirror,
bits-ui, wasmtime...); El Libro de Rust en español; Agradecimientos; **Modo clásico** (enlace al
juego de terminal). Al final, el ASCII del juego original como homenaje (`aria-hidden="true"` con
el texto alternativo «Dibujo en ASCII de la caja del juego original de terminal»).

**Interacción.** Se desplaza a mano. Opción «Desplazar solo» (como los créditos de cine) con
«Pausar» siempre visible (WCAG 2.2.2); apagada por defecto y desactivada con movimiento reducido.

---

### P25 Taller (solo escritorio)

**P25-1 Preparar el taller.**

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
│                                                                                                  │
│  ╭─ salida (aparece al preparar) ──────────────────────────────────────────────────────────────╮ │
│  │ info: downloading component 'rust-std' for 'wasm32-wasip1'                                  │ │
│  │ info: installing component 'rust-std' for 'wasm32-wasip1'                                  │ │
│  ╰─────────────────────────────────────────────────────────────────────────────────────────────╯ │
│  ✓ Taller listo.  [ Ir al taller ]                                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Estados: **sin Rust** («No encontramos Rust en este equipo. Para compilar hace falta instalarlo con
rustup. Sigue estos 4 pasos y vuelve aquí: tu código se queda guardado.», con los pasos numerados,
el enlace a rustup.rs y [Comprobar otra vez]); **Rust anterior a 1.85** («Tu Rust es la versión
1.79. El taller necesita la 1.85 o posterior.» + orden `rustup update` para copiar); **falla la
preparación** (la salida queda visible con el error y el siguiente paso). «Preparar el taller» pide
confirmación antes de ejecutar nada (arquitectura §5.1).

**P25-2 Taller libre.** Lista de las 14 etapas de `examples/` con sus encargos (T14) y un editor de
práctica libre (T13 sin reto). Botones por etapa: «Ejecutar la etapa», «Pasar las pruebas» (etapas
11 a 14), «Abrir en mi editor», «Restaurar el original». La terminal integrada es una región de
solo lectura con `aria-live="polite"` que anuncia solo el resumen al terminar («La etapa terminó
sin errores» o «La etapa no compila: 1 error»), no cada línea.

**Indicador del taller en la barra superior:** piloto verde «Taller listo», ámbar «Compilando»,
rojo con forma de octógono «Taller sin preparar».

---

### P26 Exportar e importar progreso

**Exportar.** Sin diálogo propio: en la web descarga el archivo; en escritorio abre el diálogo
nativo de guardar con el nombre propuesto `revientacajas-gato-2026-12-16.json`. Aviso: «Progreso
exportado: revientacajas-gato-2026-12-16.json». Fallo: «No se ha podido exportar. Comprueba que hay
espacio en la carpeta elegida y vuelve a intentarlo.»

**Importar (diálogo).**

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
│ [ Importar progreso ]   [ No importar ]                     │
╰────────────────────────────────────────────────────────────╯
```

«Sustituir» lleva a la confirmación P27-3. En escritorio, antes de sustituir se guarda una copia de
la partida anterior (copias rotativas). Errores de importación: P28-7 y P28-8.

---

### P27 Diálogos de confirmación

Solo se confirma lo que no se puede deshacer o lo que haría perder algo. El botón destructivo dice
el verbo exacto; el seguro, lo que conserva. El foco empieza en la opción segura.

| Id | Situación | Título | Cuerpo | Botones (destructivo, seguro) |
|---|---|---|---|---|
| P27-1 | Borrar todo el progreso | ¿Borrar todo tu progreso? | Perderás 5 distritos, 12 insignias y tu llavero. No se puede deshacer. Si quieres guardar una copia, exporta antes tu progreso. | [Borrar mi progreso] [Mantener mi progreso] + enlace «Exportar progreso» |
| P27-2 | Salir con una respuesta elegida sin probar | ¿Salir sin probar tu combinación? | Tu respuesta no se guardará. Las ruedas que ya alineaste se quedan como están. | [Salir sin probar] [Seguir en la caja] |
| P27-3 | Sustituir la partida al importar | ¿Sustituir la partida de Gato? | La partida actual (3 distritos) se cambiará por la del archivo (5 distritos). En escritorio guardamos una copia de la actual. | [Sustituir mi partida] [Mantener mi partida] |
| P27-4 | Borrar una partida | ¿Borrar la partida de Lince? | Se borrarán sus 2 distritos, insignias y llavero de este equipo. No se puede deshacer. | [Borrar la partida de Lince] [Mantener la partida] |
| P27-5 | Restaurar una etapa del taller | ¿Restaurar la etapa 01? | Se perderán tus cambios en la copia de trabajo. El repositorio no se toca. | [Restaurar el original] [Mantener mis cambios] |
| P27-6 | Abrir el Playground | Vas a salir del juego | Tu código se abrirá en play.rust-lang.org, el servicio del proyecto Rust, en otra pestaña. | [Abrir el Playground] [Quedarme aquí] |
| P27-7 | Preparar el taller | ¿Preparar el taller? | Se ejecutará `rustup target add wasm32-wasip1`. Descarga unos megas y no cambia nada más de tu Rust. | [Preparar el taller] [Ahora no] |
| P27-8 | Saltar la escena del giro (primera vez) | ¿Saltar el final de la historia? | Podrás verla después desde el cuaderno. | [Saltar la escena] [Seguir viéndola] |

En los botones destructivos se usa el **granate** de esmalte con texto marfil (8,35:1 de noche y 6,92:1 de día) y el icono
de octógono; nunca se distinguen solo por color.

---

### P28 Errores del sistema

**Anatomía común.** Panel dentro de la región afectada (no pantalla roja completa), icono de forma
(octógono para error, triángulo para aviso), **qué ha pasado** en negrita, **por qué** y **qué
hacer**, con los botones de la salida. Sin disculpas vagas ni «Algo salió mal».

| Id | Situación | Texto | Acciones |
|---|---|---|---|
| P28-1 | Navegador sin WebAssembly o muy antiguo | **Este navegador no puede abrir el juego.** Revientacajas necesita WebAssembly, que traen Edge, Chrome, Firefox y Safari actuales. Actualiza tu navegador o prueba con otro. | [Ver cómo actualizar] [Jugar al modo clásico (terminal)] |
| P28-2 | No se pudo cargar el contenido de un distrito | **No se ha podido cargar El Puerto.** La conexión se cortó mientras descargaba sus cajas. Tu progreso está a salvo. | [Volver a intentarlo] [Volver al plano] |
| P28-3 | Sin conexión en la primera visita | **Necesitas conexión la primera vez.** Después de la primera visita, el juego funciona sin internet. | [Volver a intentarlo] |
| P28-4 | Guardado dañado | **Tu partida guardada no se puede leer.** Puede que el archivo se cortara al guardar. Hemos recuperado la última copia buena, del jueves a las 22:40. (Web, sin copia: «Si tienes una copia exportada, impórtala. Si no, puedes empezar de cero».) | [Seguir con la copia recuperada] [Importar progreso] [Empezar de cero] |
| P28-5 | El núcleo no pudo comprobar la respuesta | **No se ha podido comprobar tu combinación.** El juego ha tenido un fallo interno. Tu respuesta sigue elegida. Si se repite, recarga la página: no pierdes nada de lo guardado. | [Volver a intentarlo] [Recargar el juego] |
| P28-6 | No se puede guardar | **No se ha podido guardar tu progreso.** El navegador no permite guardar datos en esta ventana (pasa en modo incógnito). Abre el juego en una ventana normal o usa «Exportar progreso» para llevarte una copia. | [Exportar progreso] |
| P28-7 | Archivo de importación inválido | **Este archivo no es una partida de Revientacajas.** Elige un archivo .json exportado desde el juego. | [Elegir otro archivo] [No importar] |
| P28-8 | Partida de una versión más nueva | **Esta partida es de una versión más nueva del juego.** Actualiza el juego y vuelve a importarla. | [Buscar actualización] (escritorio) [No importar] |
| P28-9 | Taller: compilación demasiado larga | **La compilación ha tardado más de 20 segundos y la hemos parado.** Puede que el equipo esté ocupado. Cierra otros programas y vuelve a compilar. | [Compilar y probar] |
| P28-10 | Taller: programa demasiado largo | **Tu programa lleva 10 segundos ejecutándose y lo hemos parado.** Suele pasar con un `loop` que nunca llega a `break`. Revisa la condición de salida de tus bucles. | (el editor sigue disponible) |
| P28-11 | Taller: memoria o salida excesiva | **Tu programa ha usado más de 64 MB de memoria y lo hemos parado.** / **Tu programa ha escrito más de 64 KB; mostramos el principio.** | — |
| P28-12 | Actualización (escritorio) | Aviso (no error): «Hay una versión nueva: 1.3.0. Se instalará al cerrar el juego.» Fallo: **No se ha podido descargar la actualización.** Seguirás con la versión 1.2.0; lo intentaremos la próxima vez. | [Instalar al cerrar] [Ahora no] |
| P28-13 | Ruta que no existe | **Esta página no existe en Herrumbre.** Puede que el enlace esté mal copiado. | [Ir al plano] [Ir a la portada] |

En P28-5 y P28-2 el foco va al título del error y se anuncia con `role="alert"`.

---

### P29 Estados vacíos (catálogo)

Cada estado vacío es una **invitación a actuar**: qué habrá aquí y cómo conseguirlo, con un botón
que lleva al sitio.

| Pantalla | Texto | Acción |
|---|---|---|
| Insignias | Aún no tienes insignias. La primera se gana al abrir la consigna de la Estación del Norte. | [Ir a la Estación del Norte] |
| Llavero | Todavía no tienes llaves. Cada concepto que practiques te dará una. | [Ir a la Estación del Norte] |
| Repaso sin oxidadas | Todas tus llaves brillan. Vuelve mañana o sigue el golpe. | [Seguir el golpe] |
| Cuaderno, apuntes | Tu cuaderno está en blanco. Cada concepto que aprendas se apuntará aquí solo, con su ejemplo. | [Seguir el golpe] |
| Cuaderno, búsqueda | No hay nada con «prestamos» en tu cuaderno. Prueba con otra palabra o mira el glosario completo. | [Ver el glosario] |
| Expediente | Tu expediente está en blanco. Se rellena solo mientras juegas. | [Seguir el golpe] |
| Ideas que se te resisten | Ninguna por ahora. Cuando una idea se te resista dos veces, aparecerá aquí con un reto para aclararla. | — |
| Avisos recientes | No hay avisos recientes. | — |
| Taller, encargos | Aún no has hecho encargos del taller. El primero es cambiar el apodo en la etapa 01. | [Abrir la etapa 01] |
| Partidas (pared con huecos) | Casillero vacío. | [Nueva partida] |

---

### P30 El golpe del siglo (final)

**Secuencia.** Apertura de la cámara (P13, versión cámara final) → escena del giro (P04, con su
confirmación para saltar) → reto final (P08.13 en escritorio con taller listo; P08.16 en la web o
sin taller, con la invitación a instalar la versión de escritorio) → epílogo (P04) → créditos (P24)
→ portada en estado «juego terminado».

**Detalles.** El reto final se puede dejar a medias y retomar desde el plano (el Banco queda como
parada «En curso»). El epílogo muestra el carné de la banda con el rango «maestro cerrajero» si se
alcanzó, o el rango actual con lo que falta: «Te faltan 12 llaves pulidas para maestro: las Noches
libres te esperan».

---

### P31 Atajos de teclado (diálogo)

Diálogo modal con una tabla por contexto (Todo, Cerradura, Lámina, Editor, Plano), las teclas en
forma de **tecla de baquelita** (Archivo 600, no monoespaciada) y un interruptor «Atajos de una sola
tecla» que lleva a Ajustes → Controles. Se abre con `?` o `F1` y desde la pausa.

### P32 Avisos recientes

Lista de los últimos 20 avisos breves de la sesión (con su hora y su acción si la tenían:
«Deshacer», «Ver insignia», «Repasar ahora»), para que nada importante dependa de leer un aviso a
tiempo. Se abre desde la pausa.

---

### 3.33 Wireframes móviles (390 px) de las pantallas que solo se describieron

**P06 Ficha de distrito (hoja inferior).**

```
┌──────────────────────────────────────┐
│ ─── (asa)                 [ Cerrar ] │
│ El Puerto                            │
│ Parada 5. Libro, capítulo 4.1        │
│ Quién es el dueño de cada valor y    │
│ qué pasa al entregar la llave.       │
│ Tu avance                            │
│ ✓ Hucha 1            6 de 6 ruedas   │
│ ▸ Caja fuerte 2      3 de 8 ruedas   │
│   Caja fuerte 3      sin empezar     │
│   Caja del distrito  bloqueada       │
│ Llaves: 3 talladas, 1 oxidada        │
│ Ver las 9 llaves                     │
│ ▸ Más opciones                       │
│ ╭──────────────────────────────────╮ │
│ │ [ Seguir en El Puerto ]          │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**P09 Resultado de fallo (pantalla siguiente a la rueda).**

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮ 330   ● ● ○   Pausa    │
│ Rueda 4 de 8. Elegiste la opción 1.  │
│ ✕ Esta vez no                        │
│ Ha saltado la alarma: −10 monedas.   │
│ La respuesta                         │
│ No compila: botin ya entregó su      │
│ llave en la línea 3.                 │
│ Por qué                              │
│ Un String guarda sus letras en la    │
│ consigna. Con let maleta = botin;    │
│ la llave pasa a maleta.              │
│ Por qué tentaba tu opción            │
│ Con números funcionaría así. Un      │
│ String no se fotocopia.              │
│ ▸ Ficha del Escribano: E0382         │
│ ( Código )  ver tu código            │
│ Esta rueda volverá dentro de un rato.│
│ ╭──────────────────────────────────╮ │
│ │ [ Ver la lámina paso a paso ]    │ │
│ │ [ Siguiente rueda ]              │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**P10 Ficha del Escribano (desplegada dentro del resultado).**

```
┌──────────────────────────────────────┐
│ ✕ No compila: usas botin después de  │
│ haber entregado su llave             │
│ Sello: Artículo E0382                │
│ ╭──────────────────────────────────╮ │
│ │5 guardar(botin);                 │ │
│ │  aquí la llave pasa a guardar    │ │
│ │6 println!("{botin}");            │ │
│ │  y aquí intentas usarla          │ │
│ ╰──────────────────────────────────╯ │
│ Cómo arreglarlo                      │
│ Presta: guardar(&botin).             │
│ O duplica: guardar(botin.clone()).   │
│ ▾ Ver el mensaje original de rustc   │
│ ╭ original (desplazable de lado) ──╮ │
│ │error[E0382]: borrow of moved ... │ │
│ ╰──────────────────────────────────╯ │
│ ① Qué pasó  ② Dónde  ③ Rayas         │
│ ④ help: (cada una se despliega)      │
│ Leer en el Libro: 4.1                │
└──────────────────────────────────────┘
```

En móvil, la lectura guiada va **debajo** del original y cada parte se despliega por separado.

**P13 La apertura (pantalla completa).**

```
┌──────────────────────────────────────┐
│                                      │
│        ╭────────────────────╮        │
│        │  ═ ╭──────╮ ═      │        │
│        │    │  ●╲  │        │ dial   │
│        │  ═ ╰──────╯ ═      │ al cero│
│        │  ◉ ◉ ◉ ◉ ◉ ◉ ◉ ◉   │        │
│        ╰────────────────────╯        │
│                                      │
│ [clac]          (subtítulo de sonido)│
│                [ Saltar la animación ]│
└──────────────────────────────────────┘
```

**P14 Resumen de la caja.**

```
┌──────────────────────────────────────┐
│ Caja abierta                         │
│ El Puerto. Caja fuerte 2             │
│ Botín: 280 de 320 monedas            │
│ ├██████████████████▒▒░░┤             │
│ alarmas −20, pistas −20              │
│ Ruedas: 8 de 8. A la primera: 6.     │
│ Llaves trabajadas                    │
│ (llave) Mover: 3 de 5 dientes        │
│ (llave) Copy y clone: 2 de 5         │
│ Insignia nueva: Manos limpias        │
│ Reme: «La rueda que volvió es la que │
│ más se te va a quedar.»              │
│ Repasar las ruedas de esta caja      │
│ [ Siguiente caja ]                   │
│ [ Volver al plano ]                  │
└──────────────────────────────────────┘
```

**P15 Resumen del distrito.**

```
┌──────────────────────────────────────┐
│ El Puerto terminado                  │
│ ╭──────────────────────────────────╮ │
│ │ ▬ ▬ ▬ ▬ [▬ El Puerto] ▭ ▭ ▭ ▭ ▭  │ │
│ ╰──────────────────────────────────╯ │
│ Pestillo 5 retirado. 5 de 15.        │
│ Rango del distrito: oficial          │
│ Insignia: Una llave, un dueño        │
│ Se abre: El Archivo Municipal        │
│ Para practicar fuera del juego       │
│ cargo run --example                  │
│   etapa07_struct_caja [Copiar orden] │
│ [ Ir a El Archivo Municipal ]        │
│ [ Volver al plano ]                  │
└──────────────────────────────────────┘
```

**P16 Llavero.**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Llavero                  │
│ 34 de 152 pulidas. 6 oxidadas.       │
│ ( Todas )(•Oxidadas )( Por pulir )   │
│ ▾ 5 El Puerto                        │
│   (llave) Copy y clone               │
│   oxidada: toca repasar              │
│   (llave) Mover                      │
│   tallada: 3 de 5 dientes            │
│ ▸ 1 Barrio de los Casilleros (1)     │
│ ▸ 2 Mercado de Pesos y Medidas (1)   │
│ Ver como tabla                       │
│ ╭──────────────────────────────────╮ │
│ │ [ Repasar ahora ]   unos 8 min   │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**P18 Insignias.**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Insignias  12 de 40      │
│ (•Todas )( Por distrito )            │
│ ( Por conseguir )                    │
│ ╭ estuche ─────────────────────────╮ │
│ │  (◆)       (◆)       ( )         │ │
│ │ Primer    Manos     Doble        │ │
│ │ clac      limpias   comprobación │ │
│ │ hierro    plata     por conseguir│ │
│ │  (◆)       ( ? )     ( )         │ │
│ ╰──────────────────────────────────╯ │
│ Toca una insignia para ver cómo se   │
│ consigue.                            │
└──────────────────────────────────────┘
```

**P19 Expediente.**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Tu expediente            │
│ Gato. Rango: oficial                 │
│ 34 de 60 llaves pulidas para maestro │
│ Llaves pulidas: 34 de 152            │
│ ├███████░░░░░░░░░░░░░░┤              │
│ Repasar 6 llaves oxidadas            │
│ A la primera, por distrito           │
│ 1 Casilleros  82 %                   │
│ ├████████████████▌   ┤               │
│ 5 El Puerto   58 %                   │
│ ├███████████▋        ┤               │
│ Ver la lámina de mover otra vez      │
│ Cuando dices «Seguro» aciertas el    │
│ 91 %.                                │
│ Ideas que se te resisten (1)         │
└──────────────────────────────────────┘
```

**P20 Cuaderno.**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Cuaderno                 │
│ ( Apuntes )(•Glosario )( Láminas )   │
│ desplaza para ver Artículos          │
│                     [ Más pestañas ] │
│ ╭ Buscar en el cuaderno ───────────╮ │
│ │ préstamo                         │ │
│ ╰──────────────────────────────────╯ │
│ préstamo, referencia                 │
│ prueba                               │
│ pila                                 │
│ (al tocar: detalle a pantalla        │
│  completa con «Volver a la lista»)   │
└──────────────────────────────────────┘
```

**P21 Carrito del Tuerto (hoja inferior).**

```
┌──────────────────────────────────────┐
│ (código de la rueda, oscurecido)     │
│ ╭──────────────────────────────────╮ │
│ │ ───          [ Cerrar el carrito ]│ │
│ │ El Tuerto: «¿Atascado? Yo vendo  │ │
│ │ pistas, no milagros.»            │ │
│ │ Tienes 340. Esta rueda da 40.    │ │
│ │ 1 Estetoscopio: 10 monedas       │ │
│ │ [ Usar el estetoscopio ]         │ │
│ │ 2 Rayos X: tras el estetoscopio  │ │
│ │ 3 Chuleta: tras los rayos X      │ │
│ │ Silenciador: 20 monedas          │ │
│ │ [ Poner el silenciador ]         │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**P22 Ajustes (lista de secciones y una sección).**

```
┌──────────────────────────────────────┐   ┌──────────────────────────────────────┐
│ [ Volver ]  Ajustes                  │   │ [ Volver a Ajustes ]  Lectura        │
│ Aspecto                              │   │ ╭ muestra en vivo ─────────────────╮ │
│ Lectura                              │   │ │ «Mover es entregar la llave.»    │ │
│ Movimiento                           │   │ │ 1 let maleta = botin;            │ │
│ Texto y diálogos                     │   │ ╰──────────────────────────────────╯ │
│ Sonido                               │   │ Tamaño del texto          125 %      │
│ Accesibilidad                        │   │ ├────────●──────────┤                │
│ Aprendizaje                          │   │ Fuente                               │
│ Controles                            │   │ (•) Archivo                          │
│ Tus datos                            │   │ ( ) Atkinson Hyperlegible            │
│                                      │   │ Espaciado (•) Normal ( ) Amplio      │
│                                      │   │ Lectura fácil              [ ] No    │
└──────────────────────────────────────┘   └──────────────────────────────────────┘
```

**P23, P26, P27 y P31 (diálogos).** En móvil ocupan el ancho completo menos 16 px; si su contenido
supera el alto visible, pasan a hoja inferior con el título y los botones siempre visibles.

**P28 Error dentro de una región (ejemplo P28-2).**

```
┌──────────────────────────────────────┐
│ [ Volver ]  El Puerto                │
│ ╭──────────────────────────────────╮ │
│ │ ✕ No se ha podido cargar         │ │
│ │ El Puerto.                       │ │
│ │ La conexión se cortó mientras    │ │
│ │ descargaba sus cajas. Tu progreso│ │
│ │ está a salvo.                    │ │
│ │ [ Volver a intentarlo ]          │ │
│ │ [ Volver al plano ]              │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

### 3.34 Atajos, estados y movimiento reducido de las pantallas de consulta

Las pantallas P14 a P32 (y la ficha de distrito) comparten la plantilla de estados de §3.0. Lo
específico:

| Pantalla | Atajos | Estados propios | Movimiento reducido |
|---|---|---|---|
| P06 Ficha de distrito | `Escape` cierra el panel y devuelve el foco a la parada; `Intro` en «Seguir en El Puerto» | Nuevo, con avance, terminado, bloqueado (§P06) | Panel sin deslizamiento: fundido de 120 ms (Reducidas) o directo (Mínimas) |
| P14 Resumen de la caja | `Intro` = botón principal | Sin insignia nueva; caja practicada; nuevo rango (bloque «Nuevo rango: oficial») | Contador de botín con valor final; insignia sin destello |
| P15 Resumen del distrito | `Intro` = botón principal | Último distrito (el botón principal pasa a «Ir al Banco Central») | Pestillo ya retirado, sin animación |
| P16 Llavero | `T` vista de tabla; flechas entre llaves de una anilla | Vacío; sin oxidadas; todas pulidas («Llavero completo: maestro cerrajero») | Sin destellos |
| P17 Repaso | Los de la cerradura | Noche libre; repaso a medias (se puede salir: las ruedas hechas cuentan) | Los de la cerradura |
| P18 Insignias | Flechas por el estuche; `Intro` abre el detalle | Vacío; todas conseguidas | Insignias sin destello |
| P19 Expediente | — | Vacío; pocos datos («Juega 3 cajas más para ver tendencias») | Barras sin crecer |
| P20 Cuaderno | `/` lleva el foco a la búsqueda (atajo de una tecla, desactivable) | Vacío; búsqueda sin resultados; artículo no visto | Pestañas sin transición |
| P21 Carrito | `Escape` cierra | Sin monedas (apuntado a cuenta); pista ya usada (aparece como «Usada» con su contenido); estetoscopio gratis | Sin despliegue animado |
| P22 Ajustes | `Escape` vuelve | Sin almacenamiento; ajuste tomado del sistema | Vista previa sin transiciones |
| P23 Pausa | `Escape` cierra (= Seguir en la caja) | Respuesta sin probar | — |
| P24 Créditos | `Espacio` pausa el desplazamiento automático si está activo | — | Desplazamiento automático desactivado |
| P25 Taller | `Ctrl` + `Intro` compila | Sin Rust; Rust antiguo; sin destino; preparando; listo | Piloto fijo |
| P26 a P28 | `Escape` = opción segura | Los de su tabla | Sin transiciones |

<!-- Fin del catálogo de pantallas -->

---

## 4. Biblioteca de componentes

### 4.0 Tokens semánticos y base técnica

**Capa semántica.** La arquitectura (§4.7) pide tres capas: primitivos, semánticos y semánticos de
Rust. Los primitivos son los de la dirección creativa (§4.1 y §4.10). Esta tabla fija la capa
semántica que usan **todos** los componentes (ningún componente usa un primitivo directamente):

| Semántico | Noche | Día | Uso |
|---|---|---|---|
| `--c-fondo` | `--esmalte` `#16332C` | `--esmalte` `#D8E4DC` | Fondo de pantalla |
| `--c-superficie` | `--esmalte-alto` `#1F433A` | `#EEF4EF` | Paneles, puertas, fichas |
| `--c-cristal` | `--pizarra` `#0F2621` | `#F6F9F4` | Ventanilla de código, lámina, terminal |
| `--c-texto` | marfil `#F1E8CF` | tinta `#13281F` | Texto principal |
| `--c-texto-tenue` | `#BCC2AC` | `#3D584D` | Texto secundario, números de línea |
| `--c-accion` | latón `#E2BC5E` | bronce `#7A5A10` | Botón principal, enlaces, foco, progreso |
| `--c-sobre-accion` | `#16332C` | `#FFFBF0` | Texto sobre el botón principal |
| `--c-placa`, `--c-sobre-placa` | `#E2BC5E`, `#16332C` | `#E2BC5E`, `#13281F` | Placas de latón |
| `--c-peligro` | granate `#7A1F2B` | `#8B2A36` | Botón destructivo (texto marfil) |
| `--c-borde` | `#8C9C72` | `#5F7368` | Bordes de campos y controles (≥ 3:1) |
| `--c-linea-actual` | `#1F3E34` | `#E8EFD9` | Línea en ejecución, líneas señaladas |
| `--c-exito`, `--c-error`, `--c-aviso`, `--c-info` (+ `-fondo`) | dirección §4.1.3 | dirección §4.1.3 | Siempre con icono de forma y palabra |
| `--c-dueno`, `--c-prestamo`, `--c-prestamo-mut`, `--c-movido` | `--mem-*` | `--mem-*` | Mismo significado en código, láminas e interfaz |
| `--c-foco` | = `--c-accion` | = `--c-accion` | Anillo de foco |

**Componentes base y bibliotecas.** bits-ui 2.x aporta primitivas accesibles sin estilo: Dialog,
Alert Dialog, Radio Group, Tabs, Slider, Switch, Tooltip, Popover, Meter, Progress, Toggle Group,
Select [verificado en la documentación de bits-ui]. Para algunos casos se prefiere lo nativo
(`<dialog>`, `<select>`, `<table>`, `<details>`), que es lo más robusto con lectores de pantalla.

**Reglas que cumplen todos los componentes.**

1. Objetivo táctil mínimo **44 × 44 px** (el área pulsable puede ser mayor que el dibujo).
2. Foco: `outline: 3px solid var(--c-foco); outline-offset: 2px` con `:focus-visible`, nunca animado
   ni eliminado. Si el componente usa `clip-path` (placas), el anillo va en un contenedor externo
   para que no se recorte.
3. Ningún estado se comunica solo con color: forma, icono o palabra siempre acompañan.
4. Tamaños en `rem` para que escalen con `--escala-texto`; los iconos de 20 y 24 px escalan con el
   texto que acompañan.
5. Todos los `id` internos de los SVG (patrones de rayado, marcadores de flecha) se generan únicos
   por instancia (`useId` de bits-ui): la muestra HTML de la dirección tuvo que renombrarlos a mano
   al repetir la lámina en día y noche.
6. Galería de desarrollo `/dev/galeria`: cada componente en todos sus estados, en noche, día,
   contraste alto, daltonismo, 100 % y 200 % de texto, y con los tres niveles de animación.

---

### C01 Dial selector

| Aspecto | Especificación |
|---|---|
| Qué es | El selector de respuestas de la cerradura y el héroe visual. **El control real es un grupo de botones de opción**; el dial es su eco mecánico y una superficie pulsable adicional. |
| Anatomía | Bisel exterior de latón cepillado; **esfera de marfil** (`#F1E8CF` en los dos modos: es un objeto físico, como la placa); marcas con el número de cada posición (Archivo 600, tinta `#13281F`: 12,72:1); **aguja de bronce** `#7A5A10` con canto de latón (5,21:1 sobre la esfera; una aguja solo de latón daría 1,48:1 y no cumpliría WCAG 1.4.11); pomo central; rótulo opcional «Número 2 de 2»; pilotos pequeños por marca (solo en «varias correctas»). |
| Posiciones | De 2 a 6 en las respuestas; hasta 12 en la portada. Arco ocupado: `mín(270°, 60° × (n − 1))`, centrado arriba (2 opciones: −30° y +30°; 3: −60°, 0°, +60°; 6: de −135° a +135°). Con más de 12 posiciones (líneas en T12), la esfera cambia a una **ventanilla numérica** que muestra el número elegido en grande. |
| Tamaños | 200 px (portada), 160 px (zona B), 120 px (zona B estrecha), 96 px (acoplado en la zona C), 56 px (barra inferior móvil: solo indicador, sin marcas pulsables). |
| Estados | En reposo (aguja arriba, sin elegir); elegido; respuesta probada (pomo bloqueado); correcto (piloto verde circular con ✓ en el pomo); incorrecto (piloto rojo octogonal con ✕); deshabilitado durante el resultado. El foco **nunca** está en el dial: está en la opción del grupo. |
| Interacciones | Teclado: el del grupo de opciones (flechas eligen, `1` a `6` eligen, `Intro` prueba). Puntero: pulsar una marca elige su opción; arrastrar el pomo gira y encaja en la marca más cercana (opcional, nunca necesario). Pulsar el dial de 56 px en móvil lleva el foco al grupo de opciones. |
| Tokens | `--c-placa` (bisel), marfil fijo (esfera), `#7A5A10` + `--c-placa` (aguja), `--relieve-1`, `--c-exito`/`--c-error` (pilotos), `--dur-rapida`, `steps()`. |
| Accesibilidad | El SVG lleva `aria-hidden="true"`; sus marcas pulsables tienen `tabindex="-1"` (el equivalente accesible es el grupo de opciones: WCAG 2.5.8, excepción «equivalente»). El grupo: `role="radiogroup"` con `aria-labelledby` a la pregunta, foco itinerante (*roving tabindex*), cada opción con su número visible. En combinaciones de varios números, cada número es un grupo con su propio encabezado («Primer número: ¿compila?»). |
| Movimiento | Completas: gira en saltos de trinquete, 150 ms por posición recorrida con `steps(3)` por posición (máximo 450 ms), un tic por posición. Sentido: derecha para el primer número de la combinación, izquierda para el segundo. Reducidas y Mínimas: salta a la posición. En la portada, el giro responde al foco y al puntero sobre el menú. |
| Sonido | `dial_trinquete` por posición (6 variaciones, tono ±3 %). |

### C02 Botones

| Variante | Aspecto | Uso | Tokens |
|---|---|---|---|
| Principal | Tecla de latón con relieve (canto de luz arriba, grosor de chapa abajo), texto `--c-sobre-accion` Archivo 600 18 px | Una por zona: «Probar combinación», «Siguiente rueda», «Girar la manivela» | `--c-accion`, `--c-sobre-accion` (7,51:1 noche; 6,16:1 día), `--relieve-1`, `--radio-boton` 8 px |
| Secundario | Esmalte en relieve con borde `--c-borde` de 1 px, texto `--c-texto` | «Pedir pista al Tuerto», «Volver al plano» | `--c-superficie`, `--c-borde` |
| Texto | Sin caja; texto `--c-accion` subrayado; área pulsable de 44 px de alto | «Saltar el plan», «Ver lo que se ha dicho» | `--c-accion` (de día, solo ≥ 16 px o en negrita: 4,87:1) |
| Destructivo | Tecla granate con texto marfil e icono de octógono | «Borrar mi progreso» | `--c-peligro` + marfil (8,35:1 noche; 6,92:1 día) |
| Icono | 44 × 44 px, icono de 24 px, **nombre accesible** y etiqueta de ayuda al pasar el puntero o enfocar | Pausa en móvil, cerrar | `--c-texto` |
| Tecla de baquelita | Botón de un grupo segmentado (modo de color, animaciones) | Grupos de 2 a 4 opciones cortas | `--c-superficie`, elegida con borde de latón 2 px y superficie elevada |

| Estado | Cambio visual |
|---|---|
| Reposo | Relieve 1 |
| Encima (puntero) | El latón se ilumina un 6 % (`color-mix`), sin desplazamiento, 120 ms |
| Pulsado | Se hunde 1 px y pierde el grosor de la sombra, 80 ms |
| Foco | Anillo de latón 3 px separado 2 px |
| Ocupado | Texto cambia a la acción en curso («Compilando...»), piloto ámbar a la izquierda, mismo ancho, `aria-busy="true"`; se puede cancelar con un botón aparte |
| Deshabilitado | Se evita: se prefiere un botón activo que explica por qué no se puede. Si hace falta, `aria-disabled="true"` (sigue siendo enfocable), sin relieve, texto tenue y el motivo junto a él |

**Reglas de texto.** Verbo exacto (tabla §1.2), sin flechas tipográficas, sin mayúsculas sostenidas,
máximo 4 palabras salvo que el nombre del destino las necesite («Ir a El Archivo Municipal»).
Activación al soltar (WCAG 2.5.2). Orden en grupos: la acción principal primero (a la izquierda),
la de cancelar o conservar después.

### C03 Ruedas (progreso de una caja)

| Aspecto | Especificación |
|---|---|
| Qué es | Una rueda por reto de la caja, vistas de canto a través del cristal de la cerradura. Es como funciona una cerradura de combinación: cuando todas las muescas están bajo la cerca, se puede abrir. |
| Anatomía | Cristal (marco grabado), eje, de 3 a 10 discos de 28 px (escritorio) o 20 px (móvil) en una fila, **cerca** (barra de latón sobre los discos), muesca de cada disco. |
| Estados por rueda | Por alinear: muesca girada a un ángulo fijo distinto por rueda; **actual**: anillo de latón; **alineada**: muesca arriba, bajo la cerca, con un punto verde circular; **vuelve luego** (fallada): icono de reloj pequeño (forma propia) y muesca girada; en repaso: sustituidas por llaves (C07). |
| Estado de la caja | Con todas alineadas, la cerca **cae 4 px** en las muescas y aparece «Girar la manivela». |
| Texto | Siempre visible: «Ruedas alineadas: 3 de 8». |
| Accesibilidad | El dibujo es `aria-hidden`; el texto es un párrafo normal. Al alinear una rueda, la región del resultado ya lo anuncia; no se duplica. «Ver las ruedas» (enlace) abre la lista de ruedas de la caja con su estado. |
| Movimiento | Acierto: la rueda gira hasta alinear la muesca (240 ms, `--curva-mecanica`) con su clic. Reducidas: fundido de 120 ms al nuevo estado. Mínimas: cambio directo. |
| Tokens | `--c-cristal`, `--c-placa` (cerca y discos), `--c-accion` (anillo de la actual), `--c-exito` (punto), `--c-borde`. |

### C04 Pestillos (los 15 de la cámara)

| Variante | Dónde | Dibujo |
|---|---|---|
| Puerta | Portada, resumen del distrito, final | Render 3D de la puerta (capas por pestillo) con una capa SVG encima para estados y zonas pulsables |
| Tira | Expediente, ¿Quién juega?, plano | 15 pestillos pequeños en fila (12 × 6 px cada uno, separación 4 px) |
| Pestillo grabado | Resumen del distrito | Un pestillo grande con el nombre del distrito grabado (Besley) |

Estados: **echado** (extendido, sin texto), **retirado** (corto, con el nombre del distrito y un ✓
grabado), **en curso** (echado con contorno de latón: el distrito actual). Texto siempre: «5 de 15
pestillos retirados». En el expediente, «Ver los pestillos» abre la lista de los 15 con su estado.
Movimiento: solo en la apertura (120 ms entre pestillos); en el resto de pantallas, estático.

### C05 Botín: contador y barra de composición

- **Contador** (barra superior): «340 monedas», Archivo 600 `wdth` 75, cifras tabulares, latón.
  Al ganar cuenta hacia arriba en 600 ms (`--curva-salida`); en Reducidas y Mínimas muestra el valor
  final. **No** se anuncia cada cambio (el resultado ya dice «+40 monedas»).
- **Barra de composición** (resumen de caja): raíl grabado con tres tramos: ganado (latón sólido),
  perdido por alarmas (rayado diagonal), perdido por pistas (punteado). Cada tramo lleva su etiqueta
  y cifra **escritas** debajo; el dibujo es `aria-hidden` y el texto lo dice todo («Botín de la caja:
  280 de 320 posibles. Alarmas: −20. Pistas: −20.»).
- **Deuda con el Tuerto** (D2): «−20 a cuenta del Tuerto» en el contador, en texto tenue, hasta que
  se salda.

### C06 Rango (carné de la banda)

Carné de papel con la silueta y el pañuelo elegidos, el alias, el rango con su sello y una barra de
progreso al siguiente rango: «Oficial. 34 de 60 llaves pulidas para maestro». La barra es un
`meter` (bits-ui Meter: `aria-valuenow`, `aria-valuemin`, `aria-valuemax` y `aria-valuetext` con la
frase completa). Rangos propuestos: recién llegado, aprendiz, oficial, maestro cerrajero
[depende: mecánicas]. El cambio de rango (`RangoNuevo`) se celebra en el resumen de la caja, no en
mitad de una rueda.

### C07 Llave y llavero (con oxidación)

| Aspecto | Especificación |
|---|---|
| Anatomía | Cabeza con ojal, caña, **dientes de 0 a 5** (caja de Leitner), contorno de línea de 1,5 px en `--c-texto` (para cumplir 3:1 sobre el celadón de día, donde el latón solo da 1,39:1), relleno latón; **pulida**: brillo de latón; **grabada**: marca del maestro en la cabeza; **oxidada**: mancha de herrumbre `#B4532A` (decorativa) + icono de mancha + texto. |
| Tamaños | 48 px (llavero), 24 px (tira del repaso, ficha de distrito), 16 px (en línea con texto). |
| Texto | Siempre junto a la llave: nombre del concepto y estado («Mover: tallada, 3 de 5 dientes»). |
| Accesibilidad | En el llavero, cada llave es un botón con nombre completo; el dibujo es `aria-hidden`. |
| Movimiento | Pulir: un único destello del metal (400 ms) en Completas; nada en Reducidas y Mínimas. Las llaves no se balancean nunca. |
| Daltonismo | La oxidación no depende del naranja: la mancha tiene forma propia y textura granulada, y la palabra «oxidada». |

### C08 Pilotos

| Piloto | Forma | Uso | Texto acompañante |
|---|---|---|---|
| Apagado | Círculo de contorno | Alarma no usada | «Alarmas: 1 de 3» |
| Verde | Círculo relleno con ✓ | Correcto, taller listo | «Taller listo» |
| Ámbar | Rombo relleno con ! | Compilando, aviso | «Compilando» |
| Rojo | Octógono relleno con ✕ | Alarma, error | «Ha saltado la alarma» |

16 px en la barra superior, 24 px en la puerta. **Alarma**: el piloto rojo late 2 veces en un fallo
normal y 3 en la alarma general, cada latido de 500 ms (D9); en Reducidas y Mínimas queda fijo en
rojo. Área muy inferior al umbral de destello de WCAG 2.3.1.

### C09 Insignia y su aviso

| Aspecto | Especificación |
|---|---|
| Anatomía | Insignia de solapa esmaltada (estilo *cloisonné*): contorno de metal, campo de esmalte con el dibujo, cinta con el nombre. Metal: hierro, latón, plata o pan de oro (escrito siempre). |
| Estados | Bloqueada: hueco del estuche con la silueta en contorno punteado y la condición; conseguida; **nueva** (sello pequeño «Nueva» hasta que se ve su detalle); secreta: silueta con «?» y «Insignia secreta: sigue jugando». |
| Aviso | Aviso breve (C10) con la insignia en miniatura: «Insignia conseguida: Manos limpias» [Ver insignia]. **No interrumpe la rueda**: la ceremonia (la insignia que «se clava») ocurre en la apertura y en el resumen. |
| Movimiento | Escala de 0,9 a 1 (160 ms) y un único destello del metal (400 ms) en Completas; aparece sin más en Reducidas y Mínimas. Sonido: pin sobre terciopelo y tres notas de trompeta con sordina. |
| Accesibilidad | En el estuche, cada insignia es un botón con nombre, metal, estado y condición. |

### C10 Avisos breves

| Aspecto | Especificación |
|---|---|
| Anatomía | **Telegrama**: tira de papel (`--c-superficie`, textura de papel 4 %) con banda superior del color semántico, icono de forma, texto de 1 o 2 líneas, acción opcional y botón «Cerrar» (44 px). |
| Variantes | Información (cuadrado redondeado con i), éxito (círculo con ✓), aviso (triángulo con !), insignia (miniatura). Los errores **no** van en avisos breves: van en la región afectada (P28). |
| Posición | Escritorio: arriba a la derecha, bajo la barra superior. Móvil: arriba, bajo la barra. **Regla de no tapar el foco** (WCAG 2.4.11): si el elemento con foco está en esa zona, el aviso se coloca abajo a la izquierda (escritorio) o se queda en Avisos recientes sin mostrarse (móvil). Máximo 3 apilados. |
| Duración | Informativos: 6 s + 1 s por cada 10 palabras; se detienen con puntero encima o con foco dentro. **Con acción**: no desaparecen solos. Ajuste «Duración de los avisos: normal, larga (×2), hasta que los cierre». Todos quedan en Avisos recientes (P32). |
| Accesibilidad | Región `role="status"` (educada) creada al cargar la página (no al mostrar el aviso, para que el lector la registre); no roba el foco. |
| Movimiento | Fundido y 12 px de desplazamiento desde arriba (200 ms) en Completas; fundido de 120 ms en Reducidas; aparece en Mínimas. Sonido opcional `ficha_papel`. |

### C11 Modales y diálogos

| Aspecto | Especificación |
|---|---|
| Base | `<dialog>` nativo con `showModal()` (foco atrapado, resto de la página inerte, `Escape` cierra) o bits-ui Dialog / Alert Dialog. Las confirmaciones destructivas usan `role="alertdialog"`. |
| Anatomía | **Puerta pequeña**: `--c-superficie`, `--radio-puerta` 20 px, relieve `--puerta`; título `h2` (Besley 600 24 px); cuerpo (máximo 64 caracteres por línea); botones abajo; botón «Cerrar» con icono arriba a la derecha (salvo en confirmaciones, donde cerrar = opción segura). Fondo: velo `rgb(var(--sombra-color) / .6)`, sin desenfoque (coste en móviles). |
| Tamaños | Estrecho 480 px (confirmaciones), medio 640 px (importar, atajos), ancho 880 px (pausa con ajustes). En móvil: ancho completo menos 16 px; si el contenido es largo, hoja inferior a pantalla casi completa. |
| Foco | Al abrir: al primer control útil, o al título (`tabindex="-1"`) si hay que leer antes de decidir; en confirmaciones, a la opción segura. Al cerrar: vuelve al botón que lo abrió. |
| Movimiento | Fundido 200 ms + escala 0,98 a 1 (Completas); fundido 120 ms (Reducidas); nada (Mínimas). |

### C12 Pestañas

| Aspecto | Especificación |
|---|---|
| Base | bits-ui Tabs: `role="tablist"`, `tab`, `tabpanel`; flechas izquierda y derecha, `Inicio`, `Fin`. |
| Anatomía | **Separadores de archivador**: pestañas con las esquinas superiores de 4 px, la elegida en la misma superficie que su panel, con raya de latón de 3 px debajo del texto y peso 600; las demás, superficie un tono más baja y peso 400. Elegida ≠ solo color: raya + peso + continuidad con el panel. |
| Activación | Automática (al mover el foco) en paneles ligeros: Cuaderno, Ajustes en móvil. **Manual** (`Intro` o `Espacio`) en paneles pesados: vista Ciudad (carga un render grande), Código y Lámina en móvil. |
| Móvil | Si no caben, desplazamiento horizontal con un degradado de máscara en el borde **y** un botón «Más pestañas» (el degradado no basta como señal). |

### C13 Fichas de papel (Escribano, inspectora, chuleta)

| Variante | Superficie | Señal propia | Icono |
|---|---|---|---|
| Ficha del Escribano: rechazo | `--c-superficie` + textura de papel 4 % + banda izquierda de 4 px `--c-error` | Sello «Artículo E0382» (Besley) | Octógono ✕ |
| Ficha del Escribano: conforme | Igual con banda `--c-exito` | Sello «Conforme» | Círculo ✓ |
| Nota al margen | Igual con banda `--c-aviso`; texto en `t-lapiz` | Trazo de lápiz | Triángulo ! |
| Parte de la inspectora | Papel de libreta (renglones finos al 4 %) con banda gris azulado (`--c-borde`) | Icono de linterna | Octógono ✕ |
| Chuleta | Papel doblado (esquina con pliegue dibujado) | «Chuleta del Tuerto» | Papel doblado |

Radio `--radio-ficha` 4 px, nivel de relieve 3 («papel encima de todo»). Región con
`aria-labelledby` a su título. Aparecen desde su origen (ventanuco, carrito) con fundido y 12 px.

### C14 Etiqueta de equipaje (glosario y ayudas)

| Aspecto | Especificación |
|---|---|
| Anatomía | Cartón con un extremo cortado en ángulo y un ojal con cordel que apunta al término. Contiene: término (Besley 600), definición de una línea, la metáfora («En el juego: el pase de visita») y, en la versión abierta, «Abrir en el cuaderno». |
| Disparador | El término en el texto: botón de texto con subrayado de puntos de latón de 2 px (no solo color). |
| Dos comportamientos | **Ayuda** (puntero encima o foco): solo definición, `role="tooltip"` enlazado con `aria-describedby`. **Detalle** (clic, `Intro` o toque): Popover de bits-ui con contenido interactivo y el enlace al cuaderno. |
| WCAG 1.4.13 | Se puede cerrar con `Escape` sin mover el foco; se puede pasar el puntero por encima sin que desaparezca; permanece hasta que se quita el foco o el puntero, o se cierra. |
| Ajuste | «Mostrar términos en inglés» añade el original: «préstamo (*borrow*)». |
| Movimiento | Fundido y 12 px desde el término (200 ms); en Reducidas, fundido de 120 ms; en Mínimas, aparece. |

### C15 Ventanilla de código (bloque con resaltado y líneas marcadas)

| Aspecto | Especificación |
|---|---|
| Anatomía | Marco de cristal (`--c-cristal`, `--radio-ventanilla` 12 px, nivel grabado); **margen** (números de línea en `--c-texto-tenue` Archivo 14 px con cifras tabulares, y marcas: ▶ línea actual en latón, ✕ error, ! nota al margen, icono de linterna para pánicos, ↪ continuación de línea ajustada); **líneas** en Recursive `MONO 1`, `CASL 0`, `wght 420`, 18/28 px; comentarios con `CASL 1` (parecen lápiz); botón «Copiar código». |
| Resaltado | Gramática `@lezer/rust` + `@lezer/highlight` (la misma del editor) mapeada a los colores de sintaxis de la dirección §4.1.6. Palabras clave además en peso 600 (no solo color). |
| Marcas | Línea actual: fondo `--c-linea-actual` + flecha de latón. Líneas señaladas (rayos X): barra de latón de 3 px en el margen + fondo `--c-linea-actual`. Error: subrayado ondulado `--c-error` + ✕ en el margen. Linterna: degradado cálido estático del margen a la línea. |
| Variantes | Lectura; con huecos (`<input>` grabados dentro de la línea); líneas seleccionables (grupo de botones de opción sobre los números); zonas editables (contorno discontinuo de latón: CodeMirror con `changeFilter`); ajuste de línea (ver abajo). |
| Ajuste de línea | Escritorio: sin ajuste (el ancho se calcula para 60 caracteres, §5.2); si una línea no cabe, la ventanilla se desplaza horizontalmente y es enfocable (`tabindex="0"`, para poder desplazarla con teclado). Móvil o texto grande: ajuste suave con **sangría colgante** y la marca ↪ en el margen; el número de línea no cambia. Ajuste «Líneas largas de código». |
| Tipografía | `font-feature-settings: "liga" 0, "dlig" 0` (sin ligaduras: `=>` y `!=` se ven como se teclean); `tab-size: 4`; tamaño ligado a `--escala-texto`. |
| Accesibilidad | El código es texto real. Propuesta: cada línea es un `<li>` de una lista ordenada (`<ol>`) para que el lector anuncie «elemento 4 de 5» al recorrerla, que equivale al número de línea; los números visibles son `aria-hidden` (contador CSS) [sin verificar con NVDA y Narrador: se prueba en S8; alternativa: `<pre>` con números ocultos y un botón «Ir a la línea»]. `translate="no"` y `spellcheck="false"`. Región con nombre: «Código del reto, 5 líneas». |
| Movimiento | Al avanzar la lámina, la línea actual se desplaza 160 ms (Completas); cambio directo en Reducidas y Mínimas. El código nunca se anima de otra forma. |

### C16 Editor de código (escritorio y zonas editables)

| Aspecto | Especificación |
|---|---|
| Base | CodeMirror 6 cargado bajo demanda (`import()`), arquitectura §4.9. |
| Extensiones | `lang-rust`; números de línea; línea activa con `--c-linea-actual`; `closeBrackets`; historial; `lint` con los diagnósticos de `rustc` (convertidos **por línea y columna**, nunca por `byte_start`, por las tildes); `changeFilter` para zonas editables; autocompletado **desactivado** por defecto (quien aprende tiene que escribir; ajuste para activarlo). |
| Teclado | `indentWithTab` para que Tab indente, **más** la salida estándar de CodeMirror: `Escape` y después `Tab` saca el foco del editor [verificado en la documentación de CodeMirror]. El texto de ayuda bajo el editor lo dice siempre: «Escape y después Tab salen del editor». Para no meter prisa, el modo de salida se mantiene hasta la siguiente tecla (`setTabFocusMode`, sin límite de 2 s) [sin verificar la firma exacta de la API]. `Ctrl` + `Intro`: compilar y probar. |
| Tema | `EditorView.theme` y `HighlightStyle` con las mismas variables que la ventanilla: cambiar de modo no recrea el editor. |
| Barra de teclas de Rust | Fila de botones bajo el editor: `{ }` `[ ]` `&` `&mut` `::` `->` `=>` `;` `" "` `\|` (para el teclado español con AltGr y en móvil). Insertan en el cursor. |
| Estado | Línea inferior: «Línea 4, columna 9». Al compilar: anuncio educado del resumen («2 errores y 1 nota al margen. El primero, en la línea 4.»). Panel de diagnósticos accesible (lista con enlace a cada línea). |
| Accesibilidad | `aria-label="Editor: guardar_botin"`; `spellcheck`, `autocorrect` y `autocapitalize` desactivados. |

### C17 Lámina (panel de visualización)

| Aspecto | Especificación |
|---|---|
| Anatomía | Marco de cristal (`--c-cristal`, radio 12); título («Lámina: mover un String»); **escenario** SVG generado desde `Disposicion` (mostrador con bandejas y casilleros, consigna con taquillas, llaves, pases, sellos, cintas de tiempo, hilos de latón, rampas, cinta transportadora...); **narración** del paso; sello **Simplificado** con lo que deja fuera; enlaces «Ver como tabla» y «Qué significa cada forma»; manivela (C18). |
| Codificación | Forma + color + icono por estado de memoria (dirección §4.1.5): dueño (sólido grueso, llave), `&` (discontinuo, ojo), `&mut` (doble, llave inglesa), movido (rayado + sello «Movido», gancho vacío), liberado (punteado, taquilla vacía). Se entiende en escala de grises. |
| Texto | `<text>` real en el SVG, Archivo 14 a 16 px y Recursive para nombres de variables; nunca trazado. Escala con `--escala-texto` (el núcleo recalcula la disposición con el ancho y el tamaño). |
| Adaptación | `motor.guion(id, ancho)` devuelve la disposición para el ancho disponible: horizontal (mostrador a la izquierda, consigna a la derecha) desde 480 px; vertical (mostrador arriba) por debajo. |
| Interacción | Enlace en los dos sentidos con el código (foco o puntero). Halo estático (contorno de latón de 2 px) en lo que cambió en el paso. |
| Accesibilidad | `figure` con `figcaption` = narración del paso; el SVG `role="img"` con `<title>` y `<desc>` del estado completo; narración en `aria-live="polite"`; vista de tabla equivalente. |
| Movimiento | Completas: lo que cambia de sitio se desliza (`crossfade`, 320 ms); un `Vec` que crece se reordena con `animate:flip`. Reducidas: aparece en su sitio con halo. Mínimas: aparece. |

### C18 Manivela (controles paso a paso)

| Aspecto | Especificación |
|---|---|
| Controles | «Volver al principio», «Paso atrás», «Reproducir» / «Pausar» (el texto cambia con el estado), «Paso adelante» (icono de manivela), «Hasta el final»; regulador de velocidad de 0,5× a 2× en pasos de 0,25 (C21); indicador «Paso 2 de 4». |
| Agrupación | `role="group"` con `aria-label="Manivela: controles de la lámina"`. No es una barra de herramientas ARIA (sus flechas chocarían con `←` `→`, que aquí cambian de paso). |
| Teclado | Con el foco en cualquier control de la manivela o en la lámina: `←` `→` pasos, `Espacio` reproducir o pausar, `Inicio` `Fin`. |
| Estados | Primer paso (Paso atrás y Volver al principio con `aria-disabled` y el motivo en la ayuda: «Ya estás en el primer paso»); reproduciendo (botón «Pausar»); paso con error (se detiene y la narración lo dice); último paso. |
| Móvil | Barra inferior fija con «Paso atrás» y «Paso adelante» con texto, y el resto como iconos con nombre. |
| Movimiento | Los propios botones no se animan; solo se hunden al pulsar. |

### C19 Selector de modo de color

Tres teclas de baquelita en un grupo de botones de opción (bits-ui Radio Group o Toggle Group de
selección única): **Como el sistema** (icono de luna y sol), **Noche** (luna), **Día** (sol).
Versión compacta (solo iconos, cada uno con nombre accesible y etiqueta de ayuda) en la portada y
la pausa; versión con texto en Ajustes. El cambio se aplica al momento con un fundido de 400 ms de
los colores de las superficies principales (Completas), 120 ms (Reducidas) o instantáneo (Mínimas);
nunca un parpadeo. Cuando está en «Como el sistema», la ayuda dice cuál está activo: «Ahora: noche,
como tu sistema».

### C20 Interruptor de baquelita

`role="switch"` (bits-ui Switch) con `aria-checked`. Palanca de 52 × 32 px (área pulsable 52 × 44)
que cambia de lado (120 ms; instantáneo en Mínimas) con clic doble opcional. La etiqueta va a la
izquierda y es pulsable; el estado se lee también en texto junto a la palanca («Sí» / «No»
grabado), no solo por la posición. Foco con el anillo de latón.

### C21 Regulador

bits-ui Slider: raíl grabado, mando de latón con forma de mando de radio (32 px, área 44 px),
valor escrito a la derecha («125 %»), pasos definidos. Teclado: flechas (un paso), `Re Pág` y
`Av Pág` (tres pasos), `Inicio` y `Fin`. `aria-valuetext` legible («125 por ciento», «velocidad
1,5 veces»). Muesca sonora `ui_regulador` por paso, desactivable.

### C22 Placa

Encabezado real (`h1` en la pantalla, `h2` en paneles) en latón con esquinas achaflanadas (6 px,
`clip-path`) y dos tornillos; título Besley 700 24/30 y línea secundaria Archivo 16 `wdth` 88.
`--c-placa` y `--c-sobre-placa` (7,51:1 y 8,58:1). Una sola placa por pantalla en mayúsculas
sostenidas: la **placa del fabricante** de cada caja («FERRÁN Y CÍA.»), diegética y decorativa
(`aria-hidden`, con su texto en minúscula para el lector si aporta algo). En contraste alto, sin
degradado y con borde de 2 px.

### C23 Barra superior (HUD)

`<header>` con: placa (izquierda), y a la derecha botín, pilotos de alarma, indicador del taller
(escritorio), **Cuaderno** y **Pausa**. 64 px de alto en escritorio y 56 px en móvil. En escritorio
no es fija (la cerradura cabe sin desplazar, §5.3); si una pantalla se desplaza, sí lo es, con
`scroll-padding-top` igual a su altura (WCAG 2.4.11). En móvil, «Pausa» es un botón de icono con
nombre y «Cuaderno» se mantiene con texto si cabe. El orden de foco de la barra es siempre el mismo
(WCAG 3.2.3).

### C24 Bocadillo y escena

| Aspecto | Especificación |
|---|---|
| Anatomía | Retrato (2D, 6 expresiones), nombre (Besley 600 21 px), texto (Archivo 18/28, máximo 64 caracteres por línea) entre comillas angulares. Banda izquierda de 4 px con el color firma del personaje **y** su nombre siempre escrito. |
| Variantes | Escena (abajo, ancho completo); en línea (dentro del resultado o del plan); lateral (carrito del Tuerto). El Escribano habla de usted y su bocadillo usa la textura de papel de sus fichas. |
| Texto | Aparece entero por defecto; «letra a letra» es un ajuste; un clic muestra todo. |
| Accesibilidad | Escena: región `aria-live="polite"` que lee «Nombre: frase». Retratos con `alt=""` (el nombre ya está escrito) salvo que la expresión aporte información («Reme, preocupada»). |

### C25 Ficha arrastrable (ordenar líneas, huecos, minijuegos)

Papel (`--c-superficie`, radio 4 px), texto en Recursive, asa de agarre a la izquierda (icono de
tres rayas, con nombre «Mover»). Estados: en la bandeja, **cogida** (relieve de ficha y borde de
latón 2 px), colocada, correcta (✓ en el margen tras probar), trampa (sello «Sobra» tras probar).
Alto mínimo 44 px. Teclado y anuncios según P08.5. Arrastre con puntero opcional, con alternativa de
tocar y tocar (WCAG 2.5.7). Movimiento: al soltar, la ficha encaja con `animate:flip` (200 ms);
directa en Reducidas y Mínimas.

### C26 Selector de seguridad

Grupo de tres teclas de baquelita bajo las opciones: «Seguro», «Me lo parece», «Estoy probando».
Etiqueta «¿Cómo de seguro estás?» y ayuda `aria-describedby`: «Opcional. Nos ayuda a saber qué
repasar». Sin elegir equivale a «Me lo parece». Se oculta con Ajustes → Aprendizaje → «Preguntar
cómo de seguro estoy».

### C27 Ferro (puntero de los consejos)

| Aspecto | Especificación |
|---|---|
| Qué hace | Señala lo nuevo la primera vez que aparece (dial, ruedas, pista, lámina, cuaderno, llavero), una vez cada cosa. |
| Anatomía | Sprite del cangrejo de latón (64 px) + etiqueta de equipaje con el consejo y «Entendido». |
| Comportamiento | No modal: no roba el foco ni bloquea nada. Se cierra con «Entendido», con `Escape` o al usar el elemento señalado. Nunca tapa el objetivo (se coloca al lado con el que haya espacio). El consejo se anuncia una vez por la región educada. |
| Ajuste | «Consejos de Ferro: sí / no» y «Volver a ver los consejos». |
| Movimiento | Completas: camina de lado hasta el objetivo (600 ms, 8 fotogramas) y levanta la pinza. Reducidas: aparece junto al objetivo. Mínimas: no aparece Ferro; el objetivo recibe un **marco de latón** fijo y el consejo. |

### C28 Subtítulos de sonido

Banda discreta abajo a la izquierda (escritorio) o sobre la barra inferior (móvil): texto entre
corchetes de la tabla de sonidos de la dirección §8.3 («[la rueda encaja]», «[alarma]»), Archivo
16 px, fondo `--c-superficie` al 92 %, máximo 2 a la vez, 3 s cada uno. Son `aria-hidden` (quien usa
lector oye el sonido o lee el anuncio del evento; duplicarlo solo añade ruido). Activados por
defecto si el sistema indica preferencia por subtítulos [sin verificar que haya forma estándar de
leerlo en la web; si no, desactivados por defecto y ofrecidos en P03].

### C29 Campo de texto y terminal

- **Campo**: grabado (nivel −1), `--radio-campo` 6 px, borde `--c-borde` de 1 px, etiqueta visible
  encima, ayuda debajo. Error: icono ✕ + texto debajo, `aria-invalid="true"` y `aria-describedby`
  al texto del error. Nunca se valida mientras se escribe, salvo los contadores de caracteres.
- **Terminal** (predecir la salida, taller): `--c-cristal`, Recursive, sin ajuste de línea en
  escritorio. En el taller, la salida es una región `role="log"` sin anuncio por línea: al terminar
  se anuncia solo el resumen.

### C30 Enlaces

Color `--c-accion` **y** subrayado siempre (WCAG 1.4.1). Los externos llevan el icono «sale fuera»
y, en su nombre accesible, «(se abre en otra pestaña)». Texto del enlace = destino («Leer en el
Libro: 4.1 ¿Qué es el ownership?»), nunca «aquí».

### C31 Línea de tranvía (lista de paradas)

`<ol>` vertical con una línea continua de latón (tramo recorrido) y discontinua de contorno (tramo
por recorrer). Cada parada: disco de 32 px con anillo segmentado (un segmento por caja), número de
parada, nombre, estado escrito y llaves oxidadas. Botón de toda la fila (alto mínimo 56 px).
Estados: terminada, actual, disponible, bloqueada, en curso (Banco). En escritorio ancho, dos
columnas (paradas 0 a 7 y 8 a 15); el orden de lectura y de foco sigue el número.

### C32 Hoja inferior (móvil)

Panel que sube desde abajo, modal, con título, asa visual, botón «Cerrar» y contenido desplazable.
Se cierra con «Cerrar», con el botón atrás del sistema o deslizando hacia abajo (opcional; nunca la
única forma). Altura máxima: 90 % del alto visible.

### C33 Huecos de carga

Rectángulos grabados (nivel −1) con la forma del contenido que va a llegar, **sin brillo animado**
(movimiento sin motivo). Solo aparecen si la carga dura más de 300 ms; con `aria-busy` en la región.

---

## 5. Sistema de *layout*

### 5.1 Retícula y puntos de corte

Parte de la dirección §4.3 (12 columnas, medianil 24, margen 48 en escritorio; 8 en tableta; una
columna en móvil) y la concreta. Los puntos de corte de **página** usan *media queries*; la
**pantalla de reto** usa *container queries* sobre su contenedor, porque lo que decide su forma es
el ancho del código a la escala de texto elegida (§5.2), no el ancho de la ventana.

| Nombre | Ancho de ventana | Columnas | Medianil | Margen lateral | Ejemplos |
|---|---|---|---|---|---|
| Móvil | menos de 600 px | 4 | 16 | 16 | Teléfonos en vertical (360 a 430) |
| Móvil ancho | 600 a 767 | 4 | 16 | 24 | Teléfonos en horizontal, tabletas pequeñas |
| Tableta | 768 a 1023 | 8 | 24 | 32 | Tableta en vertical |
| Escritorio estrecho | 1024 a 1279 | 12 | 24 | 32 | Tableta en horizontal, portátiles pequeños |
| Escritorio | 1280 a 1599 | 12 | 24 | 32 en la cerradura, 48 en el resto | Portátiles de 1280 a 1536 |
| Escritorio ancho | 1600 o más | 12 | 24 | Auto: contenido máximo 1536 px centrado | Monitores de 1920 o más |

**Medidas de lectura.** Prosa (plan, explicaciones, fichas, bocadillos): máximo **64 caracteres**
por línea. Interfaz general: 72. Lectura fácil: 56. Alineación siempre a la izquierda.

**Escala de espacio.** La de la dirección (`esp-1` 4 px a `esp-9` 96 px). Entre zonas de una
pantalla, `esp-5` (24); entre bloques de una zona, `esp-4` (16); dentro de un control, `esp-2` y
`esp-3`.

### 5.2 La regla de los 60 caracteres (el código manda)

El temario limita las líneas de código a 60 columnas (CI lo comprueba). La ventanilla de código
reserva exactamente ese ancho a la escala de texto elegida, y la lámina se queda con el resto si
le llegan **360 px**; si no, baja.

Cálculo con Recursive monoespaciada (ancho de carácter 0,6 em):

| Texto del código | Ancho de 60 caracteres | + margen de líneas (56) y relleno (32) | Ventanilla A |
|---|---|---|---|
| 16 px | 576 px | 88 px | 664 px |
| 18 px (por defecto) | 648 px | 88 px | **736 px** |
| 22,5 px (texto al 125 %) | 810 px | 110 px | 920 px |
| 27 px (150 %) | 972 px | 132 px | 1104 px |

| Ventana | Ancho útil (sin márgenes) | A a 18 px | Lo que queda para B | Disposición |
|---|---|---|---|---|
| 1920 | 1536 (máximo) | 736 | 776 → se limita a 640 | Escritorio |
| 1440 | 1376 | 736 | 616 | Escritorio |
| 1366 | 1302 | 736 | 542 | Escritorio |
| 1280 | 1216 | 736 | **456** | Escritorio |
| 1280 con texto al 125 % | 1216 | 920 | 272 (< 360) | Tableta |
| 1024 | 960 | 736 | 200 (< 360) | Tableta |
| 768 | 704 | 704 (ocupa todo) | — | Tableta |
| 390 | 358 | Ajuste de línea | — | Móvil (pestañas) |

```css
/* Esquema: la cerradura decide su forma por el ancho real del código. */
.cerradura { container-type: inline-size; }
.cerradura { --ancho-codigo: calc(60ch + 5.5em); }   /* ch y em medidos en la fuente del código */
@container (min-width: calc(736px + 24px + 360px)) { /* en la práctica, se calcula en JS con el tamaño real */
  .cerradura { grid-template-columns: var(--ancho-codigo) minmax(360px, 640px); }
}
```

Como `ch` depende de la fuente del contenedor y `@container` no admite `calc` con unidades de otro
elemento de forma fiable, el umbral se calcula en un `ResizeObserver` que mide un carácter de la
fuente del código y pone `data-disposicion="escritorio|tableta|movil"` en la cerradura
[sin verificar compatibilidad de `calc()` en condiciones de *container query*; el método con
`ResizeObserver` funciona en cualquier caso].

**Consecuencia para el contenido.** A 390 px caben unos 37 caracteres a 16 px: las líneas de hasta
60 columnas **se ajustan** en móvil con sangría colgante y la marca ↪. Se propone al temario un
aviso (no error) en CI para líneas de más de 40 columnas en los distritos 0 a 4, donde quien empieza
más sufre el ajuste [depende: temario].

### 5.3 Zonas de la pantalla de reto

**Disposición escritorio normal** (código de hasta 8 líneas):

```
┌ barra superior (64) ─────────────────────────────────────────────────────────────────┐
├──────────────────────────────────────────────┬───────────────────────────────────────┤
│ A. ventanilla de código (736 a 18 px)         │ B. mecanismo (360 a 640)              │
│                                              │    ventanuco del Escribano            │
│                                              │    dial (160)                         │
├──────────────────────────────────────────────┤    ruedas                             │
│ C. tu respuesta                              │    → resultado, ficha o lámina        │
│    pregunta, opciones, seguridad, botones    │      tras probar                      │
└──────────────────────────────────────────────┴───────────────────────────────────────┘
```

**Disposición escritorio alta** (código de más de 8 líneas): la zona C sube a la columna B, bajo un
dial de 120 px, y la ventanilla ocupa toda la altura de la columna A. Tras probar, el resultado
sustituye al dial y a la respuesta en la columna B; la respuesta elegida queda resumida en una línea
encima del resultado.

```
┌ barra superior ───────────────────────────────────────────────────────────────────────┐
├──────────────────────────────────────────────┬───────────────────────────────────────┤
│ A. ventanilla (altura completa)               │ B. dial (120) y ruedas                │
│                                              ├───────────────────────────────────────┤
│                                              │ C. pregunta, opciones, botones        │
└──────────────────────────────────────────────┴───────────────────────────────────────┘
```

**Regla de altura.** A 1366 × 768 en el navegador (unos 657 px útiles) caben, sin desplazar,
**8 líneas** en la disposición normal y **18 líneas** en la alta (texto de código 18/28). En la app
de escritorio (unos 728 px útiles), 20 líneas. Por encima, la ventanilla se desplaza por dentro con
un indicador fijo «Hay 6 líneas más abajo» y el reto puede declarar qué líneas deben verse al
empezar. El temario pide que «cada reto se lea sin desplazarse en 1366 × 768»: se cumple hasta 18
líneas, pero **no** para los retos de 25 a 35 líneas de los distritos 7 a 15 ni para los de 60
líneas de las cajas del distrito [depende: temario: aceptar el desplazamiento con indicador, o pasar
esos retos a 16/24, que da 21 líneas].

**Disposición tableta** (768 a 1279, o escritorio con texto grande):

```
┌ barra superior ──────────────────────────────────────────┐
├──────────────────────────────────────────────────────────┤
│ A. ventanilla (ancho completo)                           │
├───────────────────────────────────────┬──────────────────┤
│ C. tu respuesta                       │ B reducida:      │
│                                       │ dial 120, ruedas │
├───────────────────────────────────────┴──────────────────┤
│ Resultado, ficha o lámina (aparece aquí tras probar;     │
│ la página se desplaza hasta él y el foco va a su título) │
└──────────────────────────────────────────────────────────┘
```

**Disposición móvil**: pestañas «Código» y «Lámina» (activación manual), respuesta debajo y barra
inferior fija de 72 px con el dial de 56 px, «Probar combinación» y «Pedir pista» (wireframe de P08).
El resultado es la pantalla siguiente (P09 móvil).

**Orden en el DOM** (y por tanto de lectura y de foco): barra superior, A, C, B. Visualmente B está
a la derecha de A, pero se lee después de la respuesta porque **antes de probar solo es eco**; tras
probar, el foco salta al resultado de B.

### 5.4 Densidad

| Tipo de pantalla | Espacio entre bloques | Alto mínimo de fila o control | Ejemplos |
|---|---|---|---|
| Lectura | `esp-6` (32) | — | Plan del Jefe, cuaderno (detalle), resultado, fichas |
| Juego | `esp-5` (24) entre zonas, `esp-4` (16) dentro | 48 (opciones de respuesta) | Cerradura, repaso |
| Listas | `esp-4` (16) | 56 (filas del llavero, ajustes, paradas) | Ajustes, llavero en tabla, plano |
| Paneles laterales | `esp-4` (16) | 44 | Carrito del Tuerto, cuaderno en panel |

No hay ajuste de densidad para la persona: el ajuste «Espaciado del texto: amplio» y el tamaño de
texto ya agrandan todo de forma proporcional.

### 5.5 Móvil y tableta

- **Teclado virtual.** Con un campo enfocado (huecos, predecir la salida), la barra inferior fija se
  oculta (se detecta con `visualViewport`) para no tapar el campo, y la **barra de teclas de Rust**
  aparece pegada encima del teclado.
- **Zonas seguras.** `env(safe-area-inset-*)` en la barra inferior y en las hojas.
- **Orientación** (WCAG 1.3.4): funciona en vertical y en horizontal. En horizontal con menos de
  500 px de alto, la barra inferior pasa a ser una columna lateral derecha de 176 px con el dial y
  los botones apilados.
- **Sin depender de pasar el puntero.** Todo lo que se ve al pasar el puntero (etiquetas de ayuda,
  enlace código-lámina) tiene su versión al tocar.
- **Sin gestos complejos.** Ni pellizcar ni deslizar con dos dedos son necesarios; hay botones
  para todo (WCAG 2.5.1).
- **Tableta**: disposición tableta de §5.3 en vertical; en horizontal (1024 o más) puede llegar a la
  de escritorio si cabe la regla de los 60 caracteres.
- **Rendimiento**: en móvil no se cargan los renders de fondo del plan del Jefe a resolución 2x si
  `navigator.connection.saveData` está activo [sin verificar soporte en Safari]; la vista Ciudad se
  ofrece pero no es la predeterminada.

### 5.6 Objetivos táctiles

| Elemento | Tamaño del objetivo | Separación |
|---|---|---|
| Botones, opciones, interruptores, filas | 44 × 44 mínimo (WCAG 2.5.5 AAA, voluntario) | 8 px entre objetivos adyacentes |
| Marcas del dial (solo puntero, con equivalente) | 24 × 24 mínimo (WCAG 2.5.8) | Separación angular suficiente para que sus círculos de 24 px no se toquen |
| Pestillos de la portada (solo puntero, con equivalente) | 24 × 24 mínimo | Ídem |
| Términos del glosario dentro del texto | Excepción «en línea» de WCAG 2.5.8; se amplía el área pulsable 4 px por arriba y por abajo sin solapar líneas | — |
| Números de línea seleccionables | 44 de ancho × 28 de alto (la línea) + el texto de la línea también es pulsable | — |

### 5.7 Capas, superposiciones y foco oculto

| Capa (`z-index`) | Contenido |
|---|---|
| 0 | Pantalla |
| 10 | Barra superior y barra inferior fijas |
| 20 | Paneles laterales no modales (carrito, cuaderno en panel, ficha de distrito) |
| 30 | Hojas inferiores (móvil) |
| 40 | Avisos breves |
| 50 | Diálogos modales |
| 60 | Etiquetas de equipaje y consejos de Ferro |
| 70 | La apertura |
| 80 | Subtítulos de sonido (por encima de todo, también de la apertura) |

Reglas para WCAG 2.4.11 (foco no oculto): `scroll-padding-top` y `scroll-padding-bottom` iguales a
las barras fijas; los avisos breves cambian de esquina si el foco está debajo (C10); los paneles
laterales no modales nunca cubren la zona A; los consejos de Ferro se colocan al lado de su objetivo.

### 5.8 Texto grande hasta el 200 % y reajuste a 320 px

| Tamaño | Qué cambia |
|---|---|
| 90 a 110 % | Nada estructural. |
| 125 % | La cerradura pasa a disposición tableta en ventanas de menos de 1440 px. |
| 150 % | Disposición tableta hasta 1600 px; la barra superior puede ocupar dos filas. |
| 175 y 200 % | Disposición móvil (pestañas) por debajo de 1600 px; el dial crece con el texto para que sus números sigan siendo legibles; las tablas (T07, T10, expediente) pasan a bloques apilados. |

Ninguna caja tiene altura fija con texto dentro (placas, botones, bocadillos crecen). Prueba de
WCAG 1.4.10: a 320 px de ancho (1280 al 400 %) todo funciona sin desplazamiento horizontal salvo la
ventanilla de código con el ajuste de línea desactivado a propósito y la vista Ciudad (contenido
bidimensional, excepción de 1.4.10).

---

## 6. Accesibilidad WCAG 2.2 AA y modo de lectura fácil

### 6.1 Compromiso

- **Objetivo:** WCAG 2.2 nivel AA en web y escritorio [WCAG 2.2 es Recomendación del W3C desde el
  12-12-2024; verificado], más varios criterios AAA voluntarios (§6.2.2).
- **Alcance:** todo el juego, incluidas las láminas animadas, los minijuegos, el editor y la
  apertura. Lo que no puede ser accesible por naturaleza (la vista Ciudad como imagen) tiene una
  alternativa completa (la vista Plano).
- **Responsable de que se cumpla:** CI con axe en cada *push* y una revisión manual por versión
  (§6.7).

### 6.2 Criterios aplicados al juego

#### 6.2.1 Niveles A y AA

| Criterio | Nivel | Cómo se cumple en Revientacajas |
|---|---|---|
| 1.1.1 Contenido no textual | A | Láminas: `role="img"` + `<title>`/`<desc>` + narración + tabla. Retratos con `alt` vacío (el nombre ya está) o con la expresión si informa. Iconos decorativos `aria-hidden`; iconos que son botones, con nombre. Renders 3D de fondo: decorativos. Insignias: nombre, metal y condición en texto. |
| 1.2.1 a 1.2.5 Multimedia | A y AA | No hay vídeo con información. La apertura es una animación sin información esencial: su resultado se anuncia en texto. Si se añaden voces a los diálogos, el texto ya está en pantalla. Los sonidos con información tienen subtítulo y equivalente visual. |
| 1.3.1 Información y relaciones | A | Encabezados reales (placa = `h1`), listas (paradas, líneas de código, ruedas en la lista accesible), tablas con cabeceras (T07, T10, expediente), grupos de opciones con su pregunta como etiqueta, campos con etiqueta. |
| 1.3.2 Secuencia significativa | A | Orden del DOM: barra, código, respuesta, mecanismo (§5.3). Paradas en orden numérico también en la vista Ciudad. |
| 1.3.3 Características sensoriales | A | Ninguna instrucción depende de posición, forma o sonido: «Pulsa "Probar combinación"», no «pulsa el botón dorado de la derecha». |
| 1.3.4 Orientación | AA | Vertical y horizontal (§5.5). |
| 1.3.5 Propósito de la entrada | AA | Alias con `autocomplete="nickname"`. No hay más datos personales. |
| 1.4.1 Uso del color | A | Estados con forma, icono y palabra (pilotos, fichas, estados de memoria, llaves, enlaces subrayados, pestaña elegida con raya y peso). |
| 1.4.2 Control del audio | A | El audio arranca tras el primer gesto; «Silenciar» con `M` y en la pausa; volúmenes separados; silencio al perder el foco de la ventana. |
| 1.4.3 Contraste mínimo | AA | Tokens verificados por la dirección §4.1.4 (texto ≥ 4,5:1; el texto principal ≥ 11:1). Regla: el latón de día solo en texto ≥ 16 px o en negrita. Textos sobre renders: siempre sobre una superficie de esmalte o papel, nunca directamente sobre la imagen. |
| 1.4.4 Cambio de tamaño del texto | AA | Ajuste de 90 a 200 % (D6) y zoom de la ventana (§7.1). |
| 1.4.5 Imágenes de texto | AA | Todo el texto es texto real, también en las láminas y placas. Excepción: el logo fileteado (con texto alternativo). |
| 1.4.10 Reajuste | AA | Funciona a 320 px (§5.8). |
| 1.4.11 Contraste no textual | AA | Bordes de campos y controles ≥ 3:1 (`--c-borde`); aguja del dial en bronce sobre marfil (C01); contorno de las llaves (C07); anillo de foco ≥ 3:1 en todas las superficies; estados de memoria ≥ 3:1 sobre `pizarra`. |
| 1.4.12 Espaciado del texto | AA | Nada se corta con interlineado 1,5, párrafos ×2, letras 0,12 em y palabras 0,16 em (es el ajuste «Espaciado amplio»; se prueba también con el *bookmarklet* de espaciado). |
| 1.4.13 Contenido con el puntero o el foco | AA | Etiquetas de equipaje: se cierran con `Escape`, se puede pasar el puntero por encima, persisten (C14). |
| 2.1.1 Teclado | A | Todo se juega con teclado, también ordenar líneas, minijuegos, vista Ciudad y lámina. |
| 2.1.2 Sin trampas | A | Editor: `Escape` y después `Tab`; diálogos nativos; ningún componente retiene el foco. |
| 2.1.4 Atajos de una tecla | A | Interruptor para desactivarlos; inactivos dentro de campos (D13). |
| 2.2.1 Tiempo ajustable | A | No hay límites de tiempo por defecto. El contrarreloj opcional (solo conceptos dominados) se puede desactivar y se ofrece con «tiempo doble». Los avisos con acción no desaparecen solos. |
| 2.2.2 Poner en pausa, detener, ocultar | A | Nada se mueve solo más de 5 s salvo «Reproducir» en la lámina (con «Pausar») y los créditos con «Desplazar solo» (con «Pausar», desactivado por defecto). Sin animaciones de fondo en bucle. |
| 2.3.1 Umbral de tres destellos | A | Pilotos a 2 latidos por segundo como máximo y de área pequeña (D9); la luz de la apertura es un fundido único; sin parpadeos. |
| 2.4.1 Evitar bloques | A | Enlaces de salto: «Saltar al código» y «Saltar a tu respuesta» en la cerradura; «Saltar al contenido» en el resto. Encabezados y regiones con nombre. |
| 2.4.2 Titulado de páginas | A | Título por pantalla y por rueda (§2.2). |
| 2.4.3 Orden del foco | A | Sigue el orden de lectura; tras probar, el foco va al resultado; al cerrar capas, vuelve a su origen. |
| 2.4.4 Propósito de los enlaces | A | El texto del enlace dice el destino; los externos lo avisan. |
| 2.4.5 Múltiples vías | AA | Plano, menú de portada, cuaderno con búsqueda, enlaces desde llavero e insignias a sus distritos. |
| 2.4.6 Encabezados y etiquetas | AA | Encabezados descriptivos («Tu respuesta», «Resultado», «Ficha del Escribano: artículo E0382»). |
| 2.4.7 Foco visible | AA | Anillo de latón de 3 px, siempre. |
| 2.4.11 Foco no oculto (mínimo) | AA | Reglas de §5.7. |
| 2.5.1 Gestos del puntero | A | Vista Ciudad y hojas inferiores con botones, sin gestos de varios dedos ni trazos. |
| 2.5.2 Cancelación del puntero | A | Activación al soltar; arrastrar se cancela soltando fuera o con `Escape`. |
| 2.5.3 Etiqueta en el nombre | A | El nombre accesible empieza por el texto visible («Pedir pista» → «Pedir pista al Tuerto»). |
| 2.5.4 Activación por movimiento | A | No se usa el movimiento del dispositivo. |
| 2.5.7 Movimientos de arrastre | AA | Todo lo arrastrable se hace también con toques (ordenar líneas, fichas, minijuegos, dial, vista Ciudad). |
| 2.5.8 Tamaño del objetivo (mínimo) | AA | 44 px en general; 24 px en marcas del dial y pestillos (que tienen equivalente) [texto del criterio verificado]. |
| 3.1.1 Idioma de la página | A | `<html lang="es">`. |
| 3.1.2 Idioma de las partes | AA | Mensajes originales de `rustc`, pánicos y términos en inglés con `lang="en"` (`<i lang="en">ownership</i>`), para que el lector los pronuncie en inglés. |
| 3.2.1 Al recibir el foco | A | Enfocar no cambia de pantalla ni prueba nada (el dial de la portada gira, pero no navega). |
| 3.2.2 Al recibir entradas | A | Elegir una opción no la prueba; hace falta «Probar combinación». Cambiar un ajuste lo aplica, y la pantalla lo dice antes («Los cambios se aplican al momento»). |
| 3.2.3 Navegación coherente | AA | Barra superior con el mismo orden en todas las pantallas de juego. |
| 3.2.4 Identificación coherente | AA | Un nombre y un icono por función en todo el juego (§1.2). |
| 3.2.6 Ayuda coherente | A | «Pedir pista al Tuerto» y «Cuaderno» siempre en el mismo sitio relativo. |
| 3.3.1 Identificación de errores | A | Errores de entrada en texto junto al campo, con icono y `aria-invalid`. |
| 3.3.2 Etiquetas o instrucciones | A | Cada reto dice qué hacer y cómo («Escríbelo tal cual: mayúsculas, tildes y signos cuentan»). |
| 3.3.3 Sugerencia ante errores | AA | Cada mensaje dice cómo arreglarlo (guía de voz). |
| 3.3.4 Prevención de errores | AA | Borrar y sustituir partidas: confirmación y copia de seguridad (P27). |
| 3.3.7 Entrada redundante | A | La respuesta elegida se conserva al volver a la rueda, al abrir el carrito y tras un error del núcleo; el alias se escribe una vez. |
| 3.3.8 Autenticación accesible | AA | No hay inicio de sesión. |
| 4.1.2 Nombre, función, valor | A | Componentes nativos o de bits-ui con roles correctos; estados (`aria-checked`, `aria-pressed`, `aria-current`, `aria-expanded`) actualizados. |
| 4.1.3 Mensajes de estado | AA | Regiones de anuncio para resultado, avisos, narración de láminas y resultados de compilación (§6.4). |

#### 6.2.2 Criterios AAA que se adoptan voluntariamente

| Criterio | Por qué y cómo |
|---|---|
| 1.4.6 Contraste mejorado | El texto principal supera 7:1 en los dos modos (11,1:1 noche, 11,9:1 día). |
| 1.4.8 Presentación visual | Medida de 64 caracteres, sin justificar, interlineado ≥ 1,5, colores elegibles (modo y contraste alto). |
| 2.2.3 Sin tiempo | Sin límites de tiempo por defecto. |
| 2.3.3 Animación por interacciones | Tres niveles de animación (§7). |
| 2.4.13 Apariencia del foco | Anillo de 3 px separado 2 px, ≥ 3:1 respecto al estado sin foco. |
| 2.5.5 Tamaño del objetivo (mejorado) | 44 × 44 px. |
| 3.1.3 Palabras inusuales y 3.1.4 Abreviaturas | Glosario con etiqueta de equipaje en cada término técnico la primera vez que aparece. |
| 3.1.5 Nivel de lectura | Modo de lectura fácil (§6.6). |

### 6.3 Visualizaciones animadas accesibles

| Requisito | Especificación |
|---|---|
| Alternativa textual paso a paso | Cada paso de cada guion tiene `narracion` (obligatoria: propuesta de regla de CI en `xtask contenido`: un paso sin narración no se publica). Se muestra como subtítulo y se anuncia en `aria-live="polite"`. Máximo propuesto: 160 caracteres por paso. |
| Vista de tabla | Toda lámina tiene «Ver como tabla»: una fila por paso, columnas por variable con su estado y la narración. Es la versión completa sin dibujo. |
| Descripción del estado | El `<desc>` del SVG describe el estado completo del paso («Bandeja de main: botin, movido; maleta, dueña de la taquilla 08, que contiene "oro"»). |
| Control de ritmo | Paso a paso manual por defecto. «Reproducir» tiene «Pausar» siempre visible, velocidad de 0,5× a 2× y un tiempo por paso que depende de la longitud de la narración (P12). |
| Sin parpadeos | Ningún elemento parpadea; los halos son contornos fijos; las alarmas laten a 2 Hz como máximo y no ocupan área significativa. |
| Movimiento reducido | Tres niveles (§7): en Reducidas y Mínimas no hay desplazamientos, solo cambios de estado con o sin fundido corto. |
| Sincronía con el código | La línea actual lleva `aria-current="step"`; al avanzar se anuncia primero la línea («Línea 3») y luego la narración. |
| Color nunca solo | Forma + icono + palabra en todos los estados de memoria (C17). |
| Minijuegos | Teclado completo y anuncios de cada movimiento (P08.15). |
| La apertura | Sin información esencial; se salta con cualquier tecla; su resultado se anuncia una vez (P13). |

### 6.4 Lector de pantalla: estructura y anuncios

**Regiones de la cerradura:** `header` (barra superior), `main` con `h1` (placa), región «Código del
reto», región «Tu respuesta» (`h2`), región «Mecanismo» o «Resultado» (`h2`), `aside` para el
carrito y el cuaderno en panel. Enlaces de salto al principio.

**Anunciador único.** Dos regiones creadas al arrancar y reutilizadas: una educada
(`aria-live="polite"`) y una urgente (`role="alert"`), solo para errores que bloquean. El
**director** (arquitectura §4.2) es quien escribe en ellas, en orden, a partir de los eventos del
núcleo:

| Evento del núcleo | Animación | Sonido | Anuncio |
|---|---|---|---|
| `ExplicacionLista` (acierto) | Rueda que encaja | `rueda_alineada` | «La rueda encaja. +40 monedas.» |
| `ExplicacionLista` (fallo) | Piloto rojo | `escribano_rechaza` | «Esta vez no. Ha saltado la alarma.» |
| `AlarmaSube` | Piloto | `alarma_suave` o `alarma_general` | Incluido en el anterior: «Alarmas: 2 de 3.» |
| `PinSube` (rueda alineada) | Cerca | — | (incluido en el acierto) |
| `CerraduraAbierta` | Apertura corta | `cerca_cae`, `puerta_abre` | «Caja abierta. Botín: 280 monedas.» |
| `BovedaAbierta` | Apertura completa | Secuencia completa | «Caja del distrito abierta. Pestillo 5 retirado.» |
| `LogroDesbloqueado` | Aviso o insignia que se clava | `insignia` | «Insignia conseguida: Manos limpias.» |
| `RangoNuevo` | En el resumen | — | «Nuevo rango: oficial.» |
| `RepasoProgramado` | — | — | (no se anuncia; se ve en el llavero) |
| Cambio de pantalla | — | — | Se mueve el foco al `h1`, que se lee solo; si el `h1` no cambia (rueda siguiente), se anuncia «Rueda 5 de 8». |
| Paso de lámina | Lo que cambia | Tic de manivela | «Línea 3. La llave de la taquilla 08 pasa de botin a maleta.» |
| Resultado del taller | Pilotos | Sello o campanilla | «No compila: 1 error en la línea 4.» o «4 de 4 pruebas pasan.» |

Con «Animaciones: mínimas», el director aplica todos los eventos de golpe y solo anuncia
(arquitectura §4.2).

**Consejo para leer código.** En P03 (plegado) y en el cuaderno: «Si usas NVDA, sube el nivel de
puntuación a "Todo" mientras lees código, para oír cada llave y cada punto y coma». (En JAWS y
Narrador hay ajustes equivalentes [sin verificar los nombres exactos de cada uno].)

**Matriz de pruebas:** NVDA con Firefox y Chrome; Narrador con Edge y con la app de escritorio
(WebView2); VoiceOver con Safari en iOS; TalkBack con Chrome en Android; JAWS si se puede.

### 6.5 Teclado

- Recorrido completo del prólogo y de un distrito **solo con teclado** antes de cada versión.
- Orden de foco de la cerradura: enlaces de salto, Cuaderno, Pausa, código (si tiene huecos o se
  desplaza), pregunta y opciones (un solo punto de tabulación por grupo), seguridad, «Probar
  combinación», «Pedir pista al Tuerto»; tras probar, resultado y sus botones.
- Los atajos (§2.5) se listan en P31 y en cada pantalla donde se usan, como ayuda breve bajo los
  botones la primera vez («Atajo: Intro»).
- El modo de navegación del teclado se detecta (`IsUsingKeyboard` de bits-ui) solo para decidir si
  Ferro muestra el consejo de teclado o el de puntero; nunca para ocultar el foco.

### 6.6 Modo de lectura fácil

**Qué es.** Un ajuste («Lectura fácil: textos más cortos y directos») que cambia la presentación y,
donde haya versión, el contenido. Se inspira en la norma **UNE 153101:2018 EX** («Lectura Fácil.
Pautas y recomendaciones para la elaboración de documentos»), vigente y todavía experimental
[verificado en el catálogo de UNE a través de fuentes que lo citan], que incluye la **validación con
personas lectoras**. Hasta que una muestra del contenido se valide así, el juego **no usa el logotipo
europeo de Lectura Fácil** ni dice que sus textos lo sean [sin verificar las condiciones de uso del
logotipo]: dice «lectura fácil» como descripción del ajuste.

**Cambios de presentación** (siempre disponibles):

| Cambio | Detalle |
|---|---|
| Fuente | Atkinson Hyperlegible Next en toda la interfaz (si no estaba elegida ya). |
| Espaciado | Interlineado 1,7; espacio entre párrafos ×2; espacio entre palabras 0,16 em. |
| Medida | 56 caracteres por línea. |
| Sin cursivas | Los términos en inglés van en letra normal entre paréntesis: «préstamo (en inglés, borrow)». |
| Una instrucción visible | Bajo cada pregunta, una línea con qué hacer ahora: «Elige una opción. Después pulsa "Probar combinación"». |
| Iconos siempre con palabra | Incluso en móvil y en la barra superior. |
| Menos ornamento | Sin texturas ni fondos ilustrados detrás del texto. |
| Leer en voz alta | Botón «Leer en voz alta» junto a cada bloque de texto (Web Speech API con las voces en español del sistema) [sin verificar la disponibilidad de voces en WebView2 y en todos los navegadores; si no hay voz en español, el botón no aparece]. |
| Selector de seguridad | Oculto (menos decisiones por rueda). |

**Cambios de contenido** (donde exista versión fácil):

- El plan del Jefe, los enunciados, las explicaciones del resultado, las fichas del Escribano y las
  narraciones de las láminas pueden tener un campo `facil` en el TOML del contenido.
- Pautas para escribirlo (resumen de la norma y de lenguaje claro): frases de 20 palabras como
  máximo, una idea por frase, orden sujeto, verbo y complemento, voz activa, presente, sin
  negaciones dobles, números en cifras, sin porcentajes («3 de 4»), sin metáforas sin explicar (la
  metáfora va siempre con su explicación literal: «La llave es el permiso para usar el valor»), las
  palabras difíciles se explican al lado la primera vez.
- Si un texto no tiene versión fácil, se muestra el normal con la presentación fácil. Ajustes
  informa de la cobertura: «Hay textos fáciles en 7 de los 16 distritos» [depende: temario y
  producción de contenido].

### 6.7 Pruebas de accesibilidad

| Prueba | Cuándo | Herramienta | Criterio de éxito |
|---|---|---|---|
| Automática | Cada *push* | `@axe-core/playwright` en recorridos de Playwright, en noche, día, contraste alto, movimiento reducido, texto al 200 % y 320 px | 0 violaciones |
| Compilador | Cada *push* | `svelte-check` (avisos de accesibilidad de Svelte) | 0 avisos |
| Contraste de tokens | Al cambiar tokens | Script de la dirección (WCAG 2.x + simulación de daltonismo) | Tablas de §4.1 sin regresiones |
| Teclado | Cada versión | Manual | Prólogo y un distrito completos sin ratón |
| Lectores | Cada versión | Matriz de §6.4 | Un reto de cada tipo resuelto y una lámina recorrida |
| Contraste del sistema | Cada versión | Windows, «Temas de contraste» (`forced-colors: active`) | Bordes, foco, pilotos y láminas visibles (ver §7.2: los relieves con `box-shadow` desaparecen en ese modo, así que los botones llevan además un borde transparente que el sistema pinta) |
| Personas | Piloto del temario §7.4 | 3 a 5 principiantes; si es posible, alguien con dislexia y alguien con baja visión | Ninguna tarea bloqueada; ninguna lámina marcada como confusa por más de una persona |

---

## 7. Ajustes de interfaz y su efecto en cada componente

### 7.1 Lista completa de ajustes

**Dónde viven.** Los ajustes de **presentación** son del equipo, no de la partida: se guardan en
`localStorage` (`rc.ajustes.v1`, con número de versión) y los lee `tema-inicial.js` antes de pintar
nada (arquitectura §4.7: sin destello). Los ajustes de **juego** (los que cambian reglas) viven en la
partida, en Rust (`AjustesDeJuego`). Mientras la persona no toque un ajuste que tiene equivalente en
el sistema (modo de color, movimiento, contraste), el juego **sigue al sistema en vivo**
(`matchMedia` con escucha de cambios); en cuanto lo toca, manda su elección.

| Sección | Ajuste | Valores | Por defecto | Atributo o almacén | Ayuda que se muestra |
|---|---|---|---|---|---|
| Aspecto | Modo de color | Como el sistema, Noche, Día | Como el sistema | `data-tema="noche\|dia"` (resuelto) | «Noche: esmalte verde bajo la farola. Día: esmalte claro de oficina.» |
| Aspecto | Contraste alto | Sí, No | Lo que pida el sistema (`prefers-contrast: more`) | `data-contraste="alto"` | «Colores más intensos, bordes de 2 px y sin texturas.» |
| Aspecto | Colores para daltonismo | Sí, No | No | `data-daltonismo` | «Cambia verde y rojo por azul y naranja. Las formas y los iconos ya ayudan siempre.» |
| Aspecto | Texturas y fondos ilustrados | Sí, No | Sí (No con contraste alto o lectura fácil) | `data-texturas` | «Grano del esmalte, papel y fondos de los distritos.» |
| Lectura | Tamaño del texto | 90, 100, 110, 125, 150, 175, 200 % | 100 % (o lo elegido en P03) | `--escala-texto` | «Afecta a todo el texto y al código.» |
| Lectura | Tamaño del código | Como el texto, un paso más, un paso menos | Como el texto | `--escala-codigo` | «Solo el código. Más grande hace que las líneas largas se ajusten antes.» |
| Lectura | Fuente | Archivo (la del juego), Atkinson Hyperlegible (para leer mejor) | Archivo | `data-fuente` | «Atkinson distingue al máximo letras parecidas como l, I y 1.» |
| Lectura | Espaciado del texto | Normal, Amplio | Normal | `data-espaciado` | «Más espacio entre líneas, palabras y letras.» |
| Lectura | Lectura fácil | Sí, No | No | `data-lectura-facil` | «Textos más cortos y directos donde los haya, y una instrucción visible en cada paso.» |
| Lectura | Líneas largas de código | Ajustar en pantallas estrechas, Ajustar siempre, No ajustar nunca | Ajustar en pantallas estrechas | `data-ajuste-codigo` | «Si no se ajustan, la ventanilla se desplaza de lado.» |
| Lectura | Términos en inglés | Sí, No | Sí | `data-ingles` | «Muestra el término original: préstamo (borrow). Ayuda a buscar en internet.» |
| Movimiento | Animaciones | Completas, Reducidas, Mínimas | Reducidas si el sistema lo pide; si no, Completas | `data-movimiento="completo\|reducido\|ninguno"` | «Reducidas: sin desplazamientos. Mínimas: los cambios ocurren sin animación.» |
| Movimiento | La apertura | Completa en las cajas del distrito, Siempre corta, Solo el resultado | Completa en las cajas del distrito | `rc.ajustes` | «Se puede saltar siempre con cualquier tecla.» |
| Movimiento | Láminas | Paso a paso, Avanzan solas | Paso a paso | `rc.ajustes` | «Paso a paso: tú decides cuándo avanza.» |
| Movimiento | Velocidad de las láminas | 0,5× a 2× | 1× | `rc.ajustes` | «Cuánto tarda cada paso cuando avanzan solas.» |
| Texto y diálogos | Cómo aparece el texto | Entero, Letra a letra rápido, Letra a letra pausado | Entero | `rc.ajustes` | «Con "letra a letra", un clic muestra la frase entera.» |
| Texto y diálogos | Avance de los diálogos | Manual, Automático | Manual | `rc.ajustes` | «Automático: espera según la longitud de la frase; "Pausar" lo detiene.» |
| Texto y diálogos | Duración de los avisos | Normal, Larga, Hasta que los cierre | Normal | `rc.ajustes` | «Todos los avisos quedan también en "Avisos recientes".» |
| Sonido | Volumen general, música, ambiente, efectos, interfaz | 0 a 100 % | 80, 60, 50, 80, 60 | `rc.ajustes` | — |
| Sonido | Subtítulos de sonido | Sí, No | No | `rc.ajustes` | «Escribe abajo lo que suena: [la rueda encaja], [alarma].» |
| Sonido | Audio en mono | Sí, No | No | `rc.ajustes` | «Para oír todo por un solo oído o un solo altavoz.» |
| Sonido | Modo calma | Sí, No | No | `rc.ajustes` | «Sin alarmas sonoras ni música de tensión.» |
| Sonido | Silenciar al cambiar de ventana | Sí, No | Sí | `rc.ajustes` | — |
| Accesibilidad | Página que **reúne** los ajustes de las otras secciones más usados para accesibilidad (contraste, daltonismo, tamaño, fuente, espaciado, lectura fácil, animaciones, subtítulos, atajos). Son los mismos ajustes, no copias. | | | | «Los mismos ajustes que en sus secciones, reunidos aquí.» |
| Accesibilidad | Consejos para lector de pantalla | Sí, No | No | `rc.ajustes` | «Muestra consejos como subir la puntuación del lector al leer código.» |
| Aprendizaje (partida) | Preguntar cómo de seguro estoy | Sí, No | Sí | `AjustesDeJuego` | «Opcional en cada rueda. Ayuda a decidir qué repasar.» |
| Aprendizaje (partida) | Abrir el mensaje original de `rustc` | Sí, No | No | `AjustesDeJuego` | «Muestra el mensaje en inglés desplegado en cada ficha del Escribano.» |
| Aprendizaje (partida) | Consejos de Ferro | Sí, No; «Volver a ver los consejos» | Sí | `rc.ajustes` | — |
| Aprendizaje (partida) | Autocompletado en el editor | Sí, No | No | `rc.ajustes` | «Mientras aprendes, escribir cada palabra ayuda a recordarla.» |
| Aprendizaje (partida) | Modo leyenda | Sí, No | No | `AjustesDeJuego` [depende: mecánicas] | «Sin pistas y con botín doble.» |
| Aprendizaje (partida) | Contrarreloj en llaves pulidas | Sí, No; tiempo normal o doble | No | `AjustesDeJuego` | «Solo en repasos de llaves pulidas. Nunca en lo nuevo.» |
| Aprendizaje (partida) | Mostrar la racha | Sí, No | Sí (solo en repaso y expediente) | `AjustesDeJuego` | — |
| Controles | Atajos de una sola tecla | Sí, No | Sí | `data-atajos` | «Teclas como P (pista) o L (lámina). Desactívalos si chocan con tu lector o tu programa de voz.» |
| Controles | Zoom de la ventana con Ctrl + y Ctrl − (escritorio) | Sí, No | Sí | Tauri `zoomHotkeysEnabled` | «Además del tamaño del texto, agranda todo.» |
| Controles | Ver todos los atajos | Abre P31 | | | |
| Tus datos | Exportar progreso, Importar progreso, Borrar mi progreso, Partidas en este equipo, Estado del guardado | | | | Web: «Tu navegador puede borrar las partidas si se queda sin espacio. Guarda una copia de vez en cuando.» / «Este navegador guarda tus partidas de forma permanente.» |
| Taller (escritorio) | Estado del taller, Preparar el taller, Comprobar mientras escribo, Barra de teclas de Rust, Abrir en mi editor (VS Code o el del sistema) | | Comprobar y barra: Sí | `rc.ajustes` | «Comprobar mientras escribo: el Escribano mira tu código 1 segundo después de que dejes de teclear.» |

**Sobre el zoom de la ventana en escritorio.** Tauri trae `zoomHotkeysEnabled` desactivado; al
activarlo en la ventana, en Windows se usan los controles nativos de zoom de WebView2 y además
vuelve el gesto de pellizcar del panel táctil, que el valor por defecto desactiva; hace falta el
permiso `core:webview:allow-set-webview-zoom` [verificado en la documentación de Tauri y en
incidencias de su repositorio]. Hay una incidencia sobre Tauri 2.12.5 en la que el zoom
retenido se reduce tras recargar el documento [verificado: incidencia #16432]: se prueba en S8.

### 7.2 Efecto de cada ajuste en los componentes

| Ajuste | Componentes y cambios |
|---|---|
| Modo de color | Todos vía tokens semánticos. Excepciones deliberadas: la **esfera del dial** y las **placas** son marfil y latón en los dos modos (objetos físicos); los **renders** cambian a su versión de día (`--render-*`); la **luz de sodio** de la apertura solo existe de noche (de día, la luz es la de una ventana: el mismo fundido, más neutro). |
| Contraste alto | Superficies: sin `esmalte-alto` intermedio (paneles = fondo con borde de 2 px). Texturas, grano, fondos ilustrados y degradados del latón: fuera. Pilotos y estados de memoria: trazos de 2,5 px. Fichas: borde completo de 2 px además de la banda. Ventanilla: fondo del modo (`#0C221C` o `#FFFFFF`) y colores de sintaxis de máximo contraste. Dial: esfera blanca, aguja negra verdosa. Linterna: un recuadro de 2 px en lugar del degradado. |
| `forced-colors` (contraste del sistema de Windows) | Se respetan los colores del sistema (`Canvas`, `CanvasText`, `ButtonText`, `Highlight`). Los relieves con `box-shadow` desaparecen en ese modo, así que **todos los botones y paneles llevan un borde transparente** que el sistema pinta. Las láminas usan `currentColor` y mantienen las formas (sólido, discontinuo, doble, rayado, punteado). |
| Colores para daltonismo | Semánticos de éxito, error y aviso a azul y naranja (dirección §4.1.8): pilotos, fichas, resultado, subrayados del editor. Los estados de memoria no cambian (ya están elegidos para daltonismo). La oxidación de las llaves mantiene su textura. |
| Texturas | Esmalte, papel y latón cepillado se quitan; el relieve se mantiene. |
| Tamaño del texto | Todo el texto y el código; iconos que acompañan a texto; el dial crece para mantener legibles sus números; disposición de la cerradura (§5.2 y §5.8); las láminas se recalculan con el nuevo ancho y tamaño. |
| Tamaño del código | Ventanilla, editor, huecos, fichas arrastrables, terminal y nombres de variables en las láminas. Recalcula la regla de los 60 caracteres. |
| Fuente | Toda la interfaz y la lectura. **No** cambia el código (Recursive monoespaciada, necesaria para alinear) ni los títulos de las placas (Besley), salvo con lectura fácil, que también cambia los títulos a Atkinson. |
| Espaciado amplio | Interlineado 1,5 → 1,7 en prosa, párrafos ×2, letras 0,12 em, palabras 0,16 em. El código solo gana interlineado (las letras no se separan: rompería la alineación). Bocadillos, fichas, opciones y botones crecen en alto. |
| Lectura fácil | §6.6: fuente, espaciado, medida 56, sin cursivas, instrucción visible, iconos con palabra, menos ornamento, textos `facil`, selector de seguridad oculto, «Leer en voz alta». |
| Líneas largas de código | Ventanilla y editor (`EditorView.lineWrapping`): ajuste con sangría colgante y marca ↪, o desplazamiento horizontal. |
| Términos en inglés | Glosario, plan, resultado, fichas: añade o quita «(*borrow*)». |
| Animaciones | Tabla de la dirección §5.5 y, además: dial, ruedas, pestillos, contador de botín, fichas, etiquetas, avisos, diálogos, pestañas, Ferro, lámina, cambio de modo, apertura, insignias. En Mínimas, el director aplica los eventos de golpe. |
| La apertura | P13: versión completa, corta o solo el resultado. |
| Láminas y velocidad | Manivela y lámina (P12, C18). |
| Cómo aparece el texto | Bocadillos y escenas. Nunca afecta a enunciados, opciones, fichas ni código. |
| Duración de los avisos | Avisos breves (C10). |
| Subtítulos de sonido | Banda C28. |
| Modo calma | Alarma general → campanilla suave; capa de música de tensión fuera; el piloto rojo sigue latiendo (o queda fijo según animaciones). |
| Atajos de una tecla | Cerradura (`1` a `6`, `P`, `L`, `C`), plano (`V`), lámina (`T`), `M`. Con «No», solo funcionan `Escape`, `Intro`, `Espacio`, flechas, `Inicio`, `Fin` y las combinaciones con `Ctrl`. |
| Preguntar cómo de seguro estoy | Selector de seguridad (C26) visible u oculto. |
| Abrir el mensaje original | Ficha del Escribano (P10) con el original desplegado. |

### 7.3 Arranque, vista previa y restablecer

1. **Arranque sin destello.** `tema-inicial.js` (externo, por la CSP) lee `rc.ajustes.v1`, resuelve
   «Como el sistema» con `matchMedia` y pone `data-tema`, `data-movimiento`, `data-contraste`,
   `data-fuente`, `data-espaciado`, `data-lectura-facil`, `data-daltonismo` y `--escala-texto` en
   `<html>` antes de que se pinte nada.
2. **Vista previa en vivo.** Cada sección de Ajustes tiene su muestra (un bocadillo, una línea de
   código y un control) que refleja el cambio al instante; el resto de la interfaz también cambia.
3. **Restablecer esta sección**: valores por defecto + aviso con «Deshacer».
4. **Exportar progreso** no incluye los ajustes de presentación (son del equipo). Propuesta: casilla
   «Incluir mis ajustes de lectura» en la exportación, para quien cambia de equipo [depende:
   arquitectura].
5. **Migraciones.** Si cambia el formato de `rc.ajustes`, se sube la versión y se migra; un ajuste
   desconocido se ignora y se usa su valor por defecto (nunca se rompe el arranque).

---

## 8. Revisión contra los *defaults* genéricos

Revisé este documento contra la lista de *defaults* prohibidos del brief. Lo que encontré y corregí:

| *Default* | Dónde apareció el riesgo | Corrección |
|---|---|---|
| Fondo crema + serif + terracota | Las **fichas de papel** (Escribano, telegramas, chuleta) tiraban hacia un papel crema con título serif y sello terracota. | El papel es `--c-superficie` (verde esmalte claro de día, esmalte en relieve de noche) con textura al 4 %; el sello es granate de esmalte, no terracota; el título de la ficha es una frase llana en Archivo y el artículo va en un sello aparte. El marfil queda para la esfera del dial y el texto de noche. |
| Negro con un único acento neón | La paleta provisional de la arquitectura (tinta de medianoche `#141A2E` con «neón» `#E29BE8` para `&mut`). | Sustituida por los tokens de la dirección: esmalte verde botella y tres metales con papeles distintos; `&mut` en naranja herrumbre con contorno doble. |
| Layout de periódico: filetes y radio 0 | El **expediente** (hoja de la Jefatura con renglones) invitaba a una página de filetes y cajas rectas. | Los renglones son textura de papel al 4 %, no reglas; las métricas se separan por espacio; radio de ficha 4 px; las únicas reglas son las de las tablas de verdad. El ornamento (filete) sigue limitado a portada, estuche y apertura. |
| Kit SaaS de tarjetas idénticas con la misma sombra | Partidas, paradas del plano, insignias, llavero, carrito y expediente son listas de cosas del mismo tipo: el atajo era una rejilla de tarjetas. | Partidas: casilleros de una misma pared (grabados, no tarjetas flotantes). Plano: una línea de tranvía. Insignias: un estuche con huecos. Llavero: anillas por distrito. Carrito: filas de una caja de herramientas. Expediente: renglones con su acción, no mosaico de cifras. Relieve teñido del esmalte, nunca sombra gris común. |
| Etiquetas en mayúsculas espaciadas sobre cada título | El panel de resultado del temario («1. LA RESPUESTA», «2. POR QUÉ») y la placa del fabricante. | Subtítulos en minúscula de frase («La respuesta», «Por qué», «Por qué tentaba tu opción») y sin numeración. Las mayúsculas sostenidas quedan solo en la placa del fabricante de cada caja (diegética, una por pantalla). |
| Metadatos separados con «·» | Un diagrama de flujo de este documento usaba «·» entre bloques del panel. | Eliminado. En la interfaz, los metadatos van en frases («El Puerto. Caja fuerte 2. Rueda 4») o en líneas propias. |
| «PALABRA — fragmento» | Títulos como «Ficha del Escribano — E0382» o «El Puerto — Revientacajas». | Título llano + sello separado; títulos de ventana con punto («El Puerto. Revientacajas»). |
| Negros `#0B0B0B` o `#111` | — | El tono más oscuro es la `pizarra` `#0F2621` (verde) y la sombra `#04100D` solo con transparencia. |
| Monoespaciada para etiquetas | Teclas de atajo, cifras del HUD y números de taquilla de las láminas (la muestra HTML los ponía en Recursive). | Teclas en forma de tecla de baquelita con Archivo 600; cifras del HUD en Archivo con cifras tabulares; números de taquilla en Archivo con cifras tabulares. Recursive solo para código y nombres de variables. |
| «→» en botones | El panel del temario («Pista →»), el plan de la dirección («◀ Anterior») y la tentación en «Paso adelante». | Ningún botón lleva flechas tipográficas: «Anterior», «Siguiente», «Paso adelante» (con icono de manivela, no de flecha). |
| Estructura que no codifica información | Numerar bloques del resultado, numerar secciones de Ajustes. | Solo se numera lo que es secuencia o clave real: paradas, opciones (tecla y posición del dial), ruedas, números de la combinación, escalera de pistas, orden de lectura de un error de `rustc` y páginas del plan. |
| Degradados decorativos | Fondo de la ficha de la inspectora, botones. | Solo el brillo del latón (material), la linterna (señala la línea del pánico: informa) y la luz de sodio de la apertura (el momento único). |
| Animación de carga con brillo que recorre | Estado de carga genérico. | Huecos grabados estáticos (C33). |
| Confeti o celebración genérica | Insignia conseguida, caja abierta. | La celebración es mecánica y del mundo: la cerca cae, los pestillos se retiran, la insignia se clava en el terciopelo. Y ocurre en un solo sitio: la apertura. |
| Audacia repartida | Riesgo de animar el plano, el llavero o el expediente. | Todo eso es estático; la audacia queda en el dial y en la apertura. Las llaves no se balancean, el tranvía no cruza la pantalla, la lluvia de la portada solo se oye. |

---

## 9. Pendientes y dependencias con otras secciones

| Tema | Qué falta | Sección que decide |
|---|---|---|
| Alarmas | Número por caja (los wireframes usan 3), efecto al llegar al máximo (la interfaz asume que solo cuesta botín) | Mecánicas |
| Precio de las pistas | Porcentaje del botín de la rueda (temario) o monedas fijas (dirección); la interfaz muestra las dos cosas | Mecánicas |
| Deuda con el Tuerto (D2) | Cómo se salda y si tiene tope | Mecánicas |
| Rangos | Nombres y umbrales (propuesta: recién llegado, aprendiz, oficial, maestro cerrajero; por distrito: aprendiz, oficial, maestro) | Mecánicas |
| Modo práctica, modo leyenda, examen de acceso, contrarreloj | Reglas exactas de botín e insignias | Mecánicas y temario |
| Botín del repaso y racha | Si el repaso da botín y cómo se cuenta la racha flexible | Mecánicas |
| Cajas por distrito y ruedas por caja | La interfaz admite de 3 a 10 ruedas por caja y cualquier número de cajas; el Archivo agrupa dos capítulos del temario | Temario |
| Retos largos | Retos de más de 18 líneas no se leen sin desplazar a 1366 × 768 (§5.3) | Temario |
| Líneas de más de 40 columnas en los distritos 0 a 4 | Aviso de CI propuesto (§5.2) | Temario y arquitectura (xtask) |
| Narración obligatoria en cada paso de guion, máximo 160 caracteres | Regla de CI propuesta (§6.3) | Arquitectura (xtask) |
| Campo `facil` en el contenido | Formato y cobertura mínima para la 1.0 | Temario y arquitectura |
| Eventos del núcleo que la interfaz necesita y no están en `Evento` | `RuedaVuelve { reto, despues_de }` (rueda fallada que vuelve), `LlaveCambia { concepto, de, a }` (dientes), `PistaUsada { reto, pista }`, `DeudaTuerto { importe }`, `RefuerzoTuerto { concepto }` | Arquitectura |
| Rutas (D7) y varias partidas (D8) | Aceptar o ajustar | Arquitectura |
| `zoomHotkeysEnabled` y su permiso | Activarlo y probar la incidencia #16432 en S8 | Arquitectura |
| Arte | Dial SVG (esfera marfil, aguja bronce), puerta con 15 pestillos por capas y zonas pulsables, pared de casilleros, estuche, carné, versión de los renders para contraste alto (o fondo liso), secuencia de la cámara final (~6 s) | Arte |
| Audio | Subtítulo de cada sonido nuevo de este documento (tic de la manivela, deuda del Tuerto) | Audio |
| Pruebas con personas | Que «rueda», «lámina» y «combinación» se entienden sin explicación; el usted del Escribano; la etiqueta «Estoy probando»; la regla del silenciador | Piloto del temario §7.4 |

**Sin verificar en esta sesión** (confirmar en los spikes antes de implementar): código como `<ol>`
con NVDA y Narrador (C15); firma exacta de `setTabFocusMode` en CodeMirror (C16); `calc()` con `ch`
en *container queries* (§5.2); voces en español de la Web Speech API dentro de WebView2 (§6.6);
fiabilidad de detectar uso de teclado para los consejos (§2.6.1); forma estándar de leer la
preferencia de subtítulos del sistema (C28); condiciones de uso del logotipo europeo de Lectura
Fácil (§6.6); nombres de los ajustes de puntuación en JAWS y Narrador (§6.4); soporte de
`navigator.connection.saveData` en Safari (§5.5).

---

## 10. Fuentes y verificación

**Secciones del plan usadas como fuente de verdad:** `arquitectura-decision.md`,
`direccion-creativa.md` (y su muestra `muestras/direccion-creativa-muestra.html` y los renders
`vitrina-esmaltada-*.png`), `pedagogia-temario.md`.

**Comprobado en esta sesión (16-12-2026):**

| Dato | Fuente | Resultado |
|---|---|---|
| Estado de WCAG 2.2 y criterios nuevos | [W3C, WCAG 2.2](https://www.w3.org/TR/WCAG22/) | Recomendación del 12-12-2024; nuevos 2.4.11 (AA), 2.4.12 y 2.4.13 (AAA), 2.5.7 y 2.5.8 (AA), 3.2.6 y 3.3.7 (A), 3.3.8 (AA), 3.3.9 (AAA); 4.1.1 eliminado |
| Texto de 2.5.8 y sus excepciones | [W3C, Understanding 2.5.8](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) | 24 × 24 px salvo espaciado, equivalente, en línea, control del agente de usuario y esencial |
| Tab y salida del editor | [CodeMirror, Tab Handling](https://codemirror.net/examples/tab/) | Por defecto no captura Tab; con `indentWithTab`, `Escape` y después `Tab` sale; `Ctrl-m` alterna el modo |
| Zoom en Tauri 2 | [Notas de @tauri-apps/api 2.0.0-beta.8](https://v2.tauri.app/release/@tauri-apps/api/v2.0.0-beta.8/) e [incidencia #16432](https://github.com/tauri-apps/tauri/issues/16432) | `zoomHotkeysEnabled` (desactivado por defecto), permiso `core:webview:allow-set-webview-zoom`, zoom nativo en WebView2; fallo descrito al recargar en 2.12.5 |
| Componentes de bits-ui | [bits-ui, Getting Started](https://www.bits-ui.com/docs/getting-started) | Incluye Dialog, Alert Dialog, Radio Group, Tabs, Slider, Switch, Tooltip, Popover, Meter, Progress, Toggle Group, Select; utilidades `IsUsingKeyboard` y `useId` |
| Norma de Lectura Fácil | [UNE, comité CTN 153/GT 1](https://www.une.org/encuentra-tu-norma/comites-tecnicos-de-normalizacion/comite?c=CTN+153%2FGT+1) y [revista UNE](https://revista.une.org/4/primera-norma-tecnica-sobre-lectura-facil.html) | UNE 153101:2018 EX vigente y experimental; incluye adaptación, creación y validación |

**Cálculos propios:**

- Ancho de 60 caracteres en Recursive suponiendo 0,6 em por carácter monoespaciado [sin verificar
  la métrica exacta de Recursive Mono: se mide en S4 con la fuente cargada], líneas visibles a
  1366 × 768 y reparto de zonas por ancho de ventana (§5.2 y §5.3).
- Contrastes nuevos de este documento, calculados con la fórmula de luminancia relativa de WCAG 2.x
  (script de Python en esta sesión): aguja de bronce `#7A5A10` sobre esfera marfil `#F1E8CF`,
  5,21:1; latón `#E2BC5E` sobre marfil, 1,48:1 (insuficiente: por eso la aguja es de bronce); tinta
  `#13281F` sobre marfil, 12,72:1; latón sobre celadón `#D8E4DC`, 1,39:1 (por eso las llaves llevan
  contorno); marfil sobre granate de día `#8B2A36`, 6,92:1.
