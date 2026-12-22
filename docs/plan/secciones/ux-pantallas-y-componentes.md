# UX, pantallas y componentes

> Ajustada al canon 1.2 el 18-12-2026 (tareas FP3 y FP11). Aplica también la decisión FP9 del
> 18-12-2026 (plan 1.5): no hay probadores externos (§6.7 y §9).

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.
>
> **Qué cambió al ajustarla al canon.** Se aplican la fila de esta sección en el canon e.6 y los
> conflictos que la citan: ruedas por caja (K23), pistas sin deuda ni opciones eliminadas (K08,
> K30, K31, K33), carrito y mercado (K68), refuerzo de Reme (K07), sin rango por distrito (K38),
> estuche (K16), Escribano (K01), ajustes (K36, K37, K50, K54, K61, K62, K64, K65), pañuelos (K12),
> rangos (K39), talla y óxido (K66), seguridad en palabras (K17), «casi» (K34), verbos (b.9) y
> rutas (b.8). Los componentes pasan de `C01`-`C33` a `CMP-01`-`CMP-33` (prefijos de a.3, K91).
> Se añaden las fichas de P33 a P36 y de P08.17 a P08.19 (FP11). Los datos de uso
> (U04: la pregunta, P37 y P38) y la publicación temprana (U05: placa «Versión temprana 0.1»,
> «Sin servicio todavía» y «Jugar al modo clásico (terminal)») están diseñados en el plan maestro
> (4.11.8, 6.11.5 y 6.11.6, y 4.4.1, 4.5.1 y 4.5.2): aquí solo hay notas que remiten allí.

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
| U2 | Unidad de juego | **Distrito → cajas → ruedas.** Una rueda es un reto; una caja agrupa **de 4 a 6 ruedas** (canon K23 y d.2; es lo que el temario llamaba «golpe»); la última caja de cada distrito es **la caja del distrito** (el «jefe» del temario). Alinear todas las ruedas habilita **Girar la manivela**: la apertura. |
| U3 | Pantalla de reto | Tres zonas fijas: **ventanilla de código** (izquierda), **lámina** (derecha) y **respuesta con el dial** (abajo). El ancho del código lo manda el contenido: **60 caracteres** a 18 px. Si no cabe la lámina al lado (mínimo 360 px), baja; en móvil pasa a una pestaña. |
| U4 | El dial | Es el héroe. La respuesta real es un **grupo de botones de opción** accesible; el dial es su eco mecánico (gira en saltos de trinquete) y también se puede pulsar. Las respuestas de varios pasos (por ejemplo, «¿compila?» y después «¿por qué?») son **combinaciones de varios números**: el dial gira a derechas para el primero y a izquierdas para el segundo, como una caja de verdad. |
| U5 | Fallar | Siempre se ve **por qué**. La rueda fallada no se pierde: **vuelve más tarde en la misma caja con otro código** del mismo concepto (otra variante, canon d.4; el repaso sigue el Leitner de sistemas, K35). Nada se agota ni obliga a empezar la caja de cero: los pilotos solo cuestan botín (d.3). |
| U6 | Pistas | El carrito del Tuerto se despliega **sin tapar el código**: estetoscopio, rayos X y chuleta, en orden, y el silenciador aparte. Se pagan con una parte del botín de la rueda, así que nunca se bloquean por falta de botín y el Tuerto nunca fía (canon K08 y K33). Ninguna elimina opciones (K31). |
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

**Desde el canon** (`docs/plan/canon.md`, a.2), por encima de las tres está el canon, y las
**mecánicas** (pistas y sus precios, alarmas, botín, dominio, rangos, modos y ajustes) las fija
`sistemas-de-juego.md`. Donde este documento decía «[depende: mecánicas]», ahora remite a la cifra
del canon.

### 1.2 Vocabulario único de la interfaz

| Cosa | Nombre en la interfaz | Equivale a | Verbo de su acción principal |
|---|---|---|---|
| Perfil local | **partida** (con su alias; hasta 6 por equipo, K70) | `Partida` de `nucleo` | «Jugar como Gato» |
| Capítulo | **distrito** (en el plano, **parada** con número) | capítulo del temario; carpeta `contenido/distritos/` (K74) | «Empezar El Puerto», «Seguir en El Puerto» |
| Mini-lección inicial | **el plan del Jefe** | *briefing* (solo en la documentación) | «Leer el plan del Jefe» |
| Grupo de retos | **caja** (hucha, caja fuerte, caja blindada) | lo que el temario llamaba «golpe» | «Empezar la caja» |
| Reto final del distrito | **la caja del distrito** | jefe del capítulo; `caja_distrito` en el código (K73) | «Empezar la caja del distrito» |
| Reto | **rueda** («Rueda 3 de 5») | un reto; el temario lo llamaba «cerradura» | «Probar combinación» |
| Respuesta | **combinación** | `Respuesta` | «Probar combinación» |
| No saber la respuesta | — | — | «No lo sé todavía» (siempre visible; sin piloto) |
| Seguridad antes de probar | «Lo sé», «Creo que sí», «Lo dudo» (K17) | metacognición | — |
| Pasar al siguiente reto | — | — | «Siguiente rueda» |
| Abrir la caja tras alinear todo | **la apertura** | `CerraduraAbierta`, `CajaDistritoAbierta` (K73) | «Girar la manivela» |
| Fallo | **alarma** (pilotos rojos; con el tercero, **alarma general**) | `AlarmaSube` | — |
| Monedas | **botín** (la **bolsa** de la caja y el **monedero**) | `botin` | — |
| Distrito terminado | **pestillo retirado** (15 en total; **dorado** si todas sus llaves se pulieron) | — | — |
| Concepto | **llave** (en el **llavero**), con su **talla** y su **óxido** (K66) | concepto `Cxx.y` | «Repasar ahora» |
| Repaso diario | **el trabajito de la noche**; sin pendientes, **noche libre** | misión diaria del temario | «Repasar ahora» |
| Visualización | **lámina** | guion de `memoria` | «Ver la lámina paso a paso» |
| Controles paso a paso | **manivela** (nombre del grupo de controles) | — | «Paso adelante», «Paso atrás» |
| Error de compilación | **ficha del Escribano** (con su **artículo**: `E0382`) | error de compilación de `rustc` (K01) | «Ver el mensaje original de `rustc`» |
| Aviso de compilación | **nota al margen** | *warning* | — |
| Pánico al ejecutar | **parte de la inspectora** | `panic!` | — |
| Pistas | **estetoscopio, rayos X, chuleta**; el **silenciador** va aparte | escalera de pistas (sistemas §3.9; K02) | «Pedir pista al Tuerto», «Usar el estetoscopio», «Mirar con rayos X», «Ver la chuleta», «Poner el silenciador» |
| Dónde se piden las pistas | **el carrito del Tuerto** (P21, dentro de la rueda) | — | «Pedir pista al Tuerto» |
| Tienda de cosméticos | **el mercado del Tuerto** (P34, `/mercado`; K68) | — | «Comprar el esmalte», «Seguir mirando», «Devolver al Tuerto» |
| Logro (en el código) | **insignias**, en el **estuche** (K16) | `LogroDesbloqueado`, `logros.toml` | «Ver insignia» |
| Estadísticas | **expediente** | métricas del temario §7.2 | — |
| Consulta de lo aprendido | **cuaderno** (apuntes, glosario, láminas, artículos, ideas a revisar, sellos) | antes `/archivo` | «Abrir el cuaderno» |
| Rango global | **rango** del carné de la banda (12, canon d.7) | `RangoNuevo` | — |
| Escritorio con compilador | **taller** | `taller` | «Compilar y probar», «Preparar el taller» |
| Explicación del código del juego | **Ver cómo está hecho** | «rayos X» de la arquitectura (se renombra para no chocar con la pista, K11) | «Ver cómo está hecho» |

**Verbos prohibidos en botones** (de la guía de voz y del canon b.9): Enviar, Aceptar, OK,
Continuar, Más información, Reintentar, Skip, Submit y Abrir (a secas). Ningún botón lleva flechas
tipográficas. La tabla completa de verbos canónicos está en el canon b.9 y los términos prohibidos,
con sus excepciones, en b.10.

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
| D2 | Dirección §2.7: el Tuerto, sin dinero, dice «Aquí no se fía» y no vende. | Proponía que el Tuerto fiara las pistas y las cobrara del botín siguiente. **Anulada por el canon (K08):** las pistas se pagan con una parte del botín de la rueda, nunca con el monedero, así que nunca se bloquean y no hay deuda. «Aquí no se fía, colega» solo se oye en el mercado de cosméticos (P34). | Temario §4.2: las pistas «nunca se bloquean por falta de dinero»; pilar 2 («fallar cuesta botín, nunca conocimiento»). |
| D3 | Temario: pistas «linterna» y «ganzúa». | Se llaman **rayos X** y **chuleta** (nombres de la dirección). **Canon K02 y K31:** la mecánica es la de sistemas §3.9: rayos X marca dónde mirar y abre la lámina; la chuleta da un ejemplo parecido, no igual; **ninguna pista elimina opciones**. | La linterna es la firma visual de la inspectora Montero (pánicos). Usarla también como pista confundiría «dónde mirar» con «fallo al ejecutar». |
| D4 | Dirección §9.4: confirmación «Esta caja empezará de nuevo». | **Las ruedas alineadas se conservan** al salir de una caja: «Las ruedas que ya alineaste se quedan como están». | La arquitectura guarda el estado por reto tras cada respuesta; tirarlo sería castigar sin enseñar (anti-pilar «no borra progreso»). |
| D5 | Dirección §9.4: «Guardar y volver al plano». | **«Volver al plano»** y una línea fija: «Tu progreso se guarda solo después de cada rueda». | El botón no guarda nada (se guarda siempre); un botón dice lo que hace. |
| D6 | Dirección §4.2.1: tamaño del texto de 90 % a 150 %. Arquitectura: `--escala-texto` de 0,875 a 2,0. | **De 90 % a 200 %** en siete pasos (90, 100, 110, 125, 150, 175, 200). | WCAG 1.4.4 pide 200 %. En la app de escritorio el zoom del navegador viene desactivado por defecto en Tauri (`zoomHotkeysEnabled: false`) [verificado], así que el ajuste del juego es la vía principal. Además se propone activar `zoomHotkeysEnabled` (§7.1). |
| D7 | Arquitectura §4.1: rutas `/ciudad`, `/nivel/[id]`, `/expediente` (con logros y repaso), `/archivo`. | Rutas con el vocabulario de la interfaz: `/plano`, `/distrito/[id]`, `/llavero`, `/repaso`, `/insignias`, `/expediente`, `/cuaderno` (tabla en §2.2). | En la web las rutas se ven y se comparten; deben decir lo mismo que la pantalla. No hay código escrito: el cambio no cuesta nada. |
| D8 | Arquitectura §4.5: una sola clave `partida` en IndexedDB. | Varias partidas locales: claves `partidas/<id>` y `partida-activa`; en escritorio, `partidas\<id>.json`. | El brief pide perfiles locales (hermanos que comparten equipo). |
| D9 | Dirección §5.3: alarma de 3 latidos de 333 ms. | **3 latidos de 500 ms** (2 por segundo). | 3 por segundo es justo el límite de WCAG 2.3.1; con margen no hay que discutirlo. El piloto es pequeño y no llega al umbral de área, pero el margen sale gratis. |
| D10 | Dirección §4.3.3: el *briefing* se titula «Briefing del Jefe». | En pantalla: **«El plan del Jefe»** (la palabra *briefing* queda en la documentación). | Lenguaje llano para quien empieza; el temario ya lo llama así en su texto («¿Repasamos el plan?»). |
| D11 | Dirección §4.3.6: «Modo de color: Automático». | **«Como el sistema»**. El canon (K54) añade **«Según la hora»**: Como el sistema, Según la hora, Noche y Día. | «Automático» puede entenderse como «según la hora». «Como el sistema» dice exactamente qué hace (ya lo usa la arquitectura). |
| D12 | Arquitectura §4.1: «Ver cómo está hecho (rayos X)». | Solo **«Ver cómo está hecho»**. | «Rayos X» es una pista del Tuerto (D3). |
| D13 | Temario §1.7: atajos de una tecla (1 a 4, P, A). | Se mantienen, con un **interruptor para desactivarlos** y desactivados dentro de cualquier campo de texto. «A» pasa a «L» (lámina). | WCAG 2.1.4 exige poder desactivar los atajos de un solo carácter. «L» de lámina es el nombre que usa la interfaz. |

**Estado tras el canon.** Aceptadas: D1 (K55), D4 y D5 (K46, K55 y K56), D6 (K53), D7 con las
rutas de b.8 (K27), D8 con hasta 6 partidas (K70), D9 (K58), D10 (K14), D12 (K11) y D13, que el
canon amplía con `N`, `S` y `O` (K57, d.15). Ampliada: D11 (K54). Corregida en la mecánica: D3
(K02, K31). Anulada: D2 (K08).

---

## 2. Arquitectura de información y navegación

### 2.1 Modelo de objetos (lo que la persona manipula)

```mermaid
flowchart LR
  PER["Partida<br/>(alias, silueta, pañuelo)"] --> PLA["Plano de Herrumbre<br/>(la Línea 1)"]
  PLA --> DIS["Distrito<br/>(parada 0 a 15, Banco)"]
  DIS --> PLAN["El plan del Jefe"]
  DIS --> CAJ["Caja<br/>(hucha, caja fuerte,<br/>caja del distrito)"]
  CAJ --> RUE["Rueda = reto<br/>(14 tipos)"]
  RUE --> RES["Resultado<br/>(siempre explica)"]
  RES --> FIC["Ficha del Escribano<br/>o parte de la inspectora"]
  RES --> LAM["Lámina con manivela"]
  RUE -.->|"practica"| LLA["Llave = concepto<br/>talla: en bruto, tallada,<br/>pulida, consolidada;<br/>óxido aparte (K66)"]
  LLA --> LLV["Llavero"]
  LLV --> REP["El trabajito de la noche"]
  CAJ -->|"todas las ruedas<br/>alineadas"| APE["La apertura"]
  APE --> INS["Insignias"]
  DIS -->|"caja del distrito<br/>abierta"| PES["Pestillo retirado<br/>(15 en la cámara)"]
  PES --> BAN["Banco Central"]
  PER --> EXP["Expediente"]
  PER --> CUA["Cuaderno"]
  PER --> TRA["La trastienda<br/>(aspecto, trofeos, modos)"]
  PLA --> MER["El mercado del Tuerto<br/>(cosméticos)"]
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
  REPA --> REPR["/repaso/resumen<br/>Trabajito terminado"]
  POR --> GDD["/golpe-del-dia<br/>Golpe del día"]
  POR --> TRAS["/trastienda<br/>La trastienda"]
  PLANO --> MERC["/mercado<br/>El mercado del Tuerto"]
  TRAS --> PRAC["/practica/[concepto]<br/>La mesa de trabajo"]
  TRAS --> CONT["/contrarreloj<br/>La ronda del sereno"]
  TRAS --> CLAS["/clasico<br/>La máquina del Tuerto"]
  MERC --> CLAS
  POR -.->|"solo web"| ESC["/escritorio<br/>Versión de escritorio"]
  AJU --> PRIV["/privacidad"]
  AJU --> ENV["/ajustes/datos/enviados<br/>Lo que se ha enviado"]
```

| Ruta | Pantalla (id en §3) | Título de la pestaña o ventana | Ruta en la arquitectura |
|---|---|---|---|
| `/` | P01 Portada | Revientacajas: el golpe del siglo | `/` |
| `/partidas` | P02 ¿Quién juega? | ¿Quién juega? Revientacajas | nueva (D8) |
| `/bienvenida` | P03 Antes de subir al tren | Antes de subir al tren. Revientacajas | nueva |
| `/plano` y `/plano?vista=ciudad` | P05 Plano de la Línea 1 | Plano de Herrumbre. Revientacajas | `/ciudad` (D7) |
| `/distrito/[id]` | P06 Ficha de distrito | El Puerto. Revientacajas | nueva |
| `/distrito/[id]/plan` | P07 El plan del Jefe | El plan del Jefe: El Puerto. Revientacajas | `/nivel/[id]` |
| `/distrito/[id]/caja/[caja]/rueda/[n]` | P08 La cerradura | El Puerto. Caja fuerte 2. Rueda 3 de 5. Revientacajas | `/nivel/[id]/cerradura/[reto]` |
| `/distrito/[id]/caja/[caja]/resumen` | P14 Resumen de la caja | Caja abierta: caja fuerte 2. Revientacajas | nueva |
| `/distrito/[id]/resumen` | P15 Resumen del distrito | El Puerto terminado. Revientacajas | nueva |
| `/distrito/[id]/lamina/[guion]` | P12 Lámina | Lámina: mover un String. Revientacajas | `/nivel/[id]/visual/[guion]` |
| `/llavero` (y pestaña «Llavero» del expediente, K67) | P16 Llavero | Llavero. Revientacajas | dentro de `/expediente` |
| `/repaso` (y `/repaso?parada=5` para «Repasar aquí») | P17 El trabajito de la noche | El trabajito de la noche. Revientacajas | dentro de `/expediente` |
| `/repaso/resumen` | P17.1 Resumen del repaso (K107) | Trabajito terminado. Revientacajas | nueva (canon) |
| `/insignias` (y pestaña del expediente) | P18 Insignias (el estuche) | Insignias. Revientacajas | dentro de `/expediente` |
| `/expediente` y `/expediente/diario` | P19 Expediente | Tu expediente. Revientacajas | `/expediente` |
| `/cuaderno/...` | P20 Cuaderno | Cuaderno: glosario. Revientacajas | `/archivo` |
| `/ajustes/[seccion]` | P22 Ajustes | Ajustes: lectura. Revientacajas | `/ajustes` |
| `/creditos` (apartado «Esta versión»: `/creditos#esta-version`, U05) | P24 Créditos | Créditos. Revientacajas | `/creditos` |
| `/taller`, `/taller/preparar`, `/taller/etapa/[n]` | P25 Taller | Taller. Revientacajas | `/taller` |
| `/banco` | P30 El golpe del siglo | El golpe del siglo. Revientacajas | nueva (antes `/final`) |
| `/contrarreloj` | P08.17 La ronda del sereno | La ronda del sereno. Revientacajas | nueva (canon b.8) |
| `/practica/[concepto]` | P08.18 La mesa de trabajo | La mesa de trabajo. Revientacajas | nueva (canon b.8) |
| `/golpe-del-dia` | P08.19 Golpe del día | Golpe del día. Revientacajas | nueva (canon b.8) |
| `/escritorio` | P33 Versión de escritorio (solo web) | Versión de escritorio. Revientacajas | nueva (canon b.8) |
| `/mercado` | P34 El mercado del Tuerto | El mercado del Tuerto. Revientacajas | nueva (canon b.8) |
| `/trastienda` | P35 La trastienda | La trastienda. Revientacajas | nueva (canon b.8) |
| `/clasico` | P36 La máquina del Tuerto | La máquina del Tuerto. Revientacajas | nueva (canon b.8) |
| `/privacidad` | P37 Privacidad (U04; ficha en el plan maestro 4.11.8) | Privacidad. Revientacajas | nueva (canon b.8) |
| `/ajustes/datos/enviados` | P38 Lo que se ha enviado (U04; ficha en el plan maestro 4.11.8) | Lo que se ha enviado. Revientacajas | nueva (canon b.8) |
| `/dev/galeria`, `/dev/reto/[id]` | Solo en desarrollo | — | igual |

El título de cada pantalla sigue el patrón «lo más concreto primero, punto, nombre del juego», sin
rayas ni puntos medios. Al cambiar de ruta, el título cambia **y** se anuncia (§6.4). La tabla
canónica de identificadores, rutas y títulos es la del canon b.8; esta la sigue. **La ruta
`/datos/` está reservada** para el Worker de los datos de uso [usuario U04]: ninguna pantalla la
usa y el *service worker* no la intercepta. Con varias cajas en el título, la placa y el título
usan el nombre propio de la caja («Caja fuerte 2 de 4: La aduana del muelle», K92).

### 2.3 Capas de interfaz y prioridad de la tecla Escape

| Capa | Ejemplos | ¿Bloquea lo de abajo? | Foco al abrir | Escape |
|---|---|---|---|---|
| 0. Pantalla | Plano, cerradura, ajustes | — | Al `h1` (con `tabindex="-1"`) tras navegar | Si no hay nada abierto en la cerradura, abre la **pausa** |
| 1. Panel lateral no modal | Carrito del Tuerto, ficha de distrito sobre el plano (escritorio), resultado en la columna de la lámina | No | Al título del panel | Cierra el panel y devuelve el foco al botón que lo abrió |
| 2. Hoja inferior (móvil) | Carrito del Tuerto, ficha de distrito, resultado | Sí (modal en móvil) | Al título | Cierra la hoja |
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
deslizador, y desactivables o reasignables en Ajustes → Accesibilidad (WCAG 2.1.4; canon d.14 y
d.15, que manda sobre esta tabla). En las teclas se usa la etiqueta
física del teclado español.

| Tecla | Dónde | Acción |
|---|---|---|
| `Escape` | Todo | Cierra la capa superior; en la cerradura sin nada abierto, abre la pausa |
| `?` o `F1` | Todo | Abre «Atajos de teclado» |
| `1` a `6` | Cerradura | Elige la opción de ese número (y gira el dial) |
| `Intro` | Cerradura (foco en las opciones) | Probar combinación |
| `N` | Cerradura | No lo sé todavía |
| `P` | Cerradura | Pedir pista al Tuerto (abre el carrito) |
| `S` | Cerradura | Cambiar la seguridad («Lo sé», «Creo que sí», «Lo dudo») |
| `L` | Cerradura, resultado | Ver la lámina paso a paso (en móvil, cambia a la pestaña Lámina) |
| `O` | Ficha del Escribano | Ver el mensaje original de `rustc` (K57) |
| `C` | Pantallas de juego | Abrir el cuaderno |
| `V` | Plano | Cambiar entre vista Plano y vista Ciudad |
| `T` | Lámina | Ver la lámina como tabla |
| `←` `→` | Lámina con foco en la manivela | Paso atrás, paso adelante |
| `Espacio` | Lámina con foco en la manivela | Reproducir o pausar |
| `Inicio` `Fin` | Lámina con foco en la manivela | Al principio, hasta el final |
| `Espacio`, `Escape` o cualquier tecla | La apertura | Saltar la animación |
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
  F --> G["Primeras cajas del prólogo: la taquilla de la estación<br/>(modo clásico) y las huchas; Ferro señala el dial<br/>la primera vez; la taquilla es «Caja 1 de 4» [usuario FP12, K103]"]
  G --> H{"¿Todas las ruedas alineadas?"}
  H -- "todavía no" --> G
  H -- "sí" --> I["Girar la manivela: apertura corta"]
  I --> J["Insignia «Primer clac»<br/>(web) navigator.storage.persist()"]
  J --> K["P05 Plano: Ferro señala la Línea 1<br/>«Empezar el Barrio de los Casilleros»"]
  K -.->|"si la compilación trae<br/>los datos de uso (U04)"| L["Panel «¿Quieres compartir datos de uso?»<br/>después del consejo de Ferro, sin bloquear<br/>(plan maestro 4.11.8)"]
```

Reglas del primer contacto:

- **Nada antes de jugar** salvo una pantalla opcional. Ni registro, ni correo, ni condiciones. La
  pregunta de los datos de uso [usuario U04] llega después del prólogo, en el plano, una sola vez
  por partida y solo desde los 16 años; su diseño completo está en el plan maestro 4.11.8.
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
  B -- "una" --> C["P01 Portada con «Seguir el golpe»<br/>El Puerto, caja fuerte 2 de 4, rueda 3 de 5"]
  B -- "varias" --> D["P01 Portada con la última partida usada<br/>y «Cambiar de partida»"]
  D -->|"Cambiar de partida"| E["P02 ¿Quién juega?"] --> C
  C --> F{"¿Hay llaves oxidadas?"}
  F -- "sí" --> G["Línea bajo «Seguir el golpe»:<br/>3 llaves piden repaso. Unos 4 minutos.<br/>[Repasar ahora]"]
  F -- "no" --> H["Sin línea extra"]
  C --> I{"¿Más de 7 días sin jugar?"}
  I -- "sí" --> J["Reme: «Qué bien verte por aquí. Quitemos un poco de óxido.»<br/>Puesta al día de 5 ruedas sin alarmas, opcional"]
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
  N0["No lo sé todavía"] --> NS["Sin piloto: «Vamos a mirarlo»<br/>explicación completa (canon d.4)"] --> L
  B -- "primer número bien,<br/>segundo mal" --> CA["Casi: sin piloto;<br/>para el dominio cuenta como fallo (K34)"] --> D
  B -- "no" --> S{"¿Llevaba puesto<br/>el silenciador?"}
  S -- "sí" --> T["Sin piloto: «El silenciador ha evitado la alarma»<br/>(K30); por lo demás, un fallo normal"] --> D
  S -- "no" --> C["Piloto rojo late 2 veces<br/>(alarma; con el tercero, alarma general)"]
  C --> D["P09 Resultado de fallo<br/>la respuesta, por qué, por qué tentaba tu opción"]
  D --> E{"¿Tipo de error?"}
  E -- "no compila" --> F["P10 Ficha del Escribano<br/>con el mensaje real de rustc"]
  E -- "pánico" --> G["P11 Parte de la inspectora<br/>linterna en la línea"]
  E -- "salida distinta" --> H["Salida esperada y la tuya,<br/>lado a lado, diferencias marcadas"]
  F --> L["Botón principal: Ver la lámina paso a paso"]
  G --> L
  H --> L
  L --> M["P12 Lámina con manivela<br/>sincronizada con el código"]
  M -->|"Siguiente rueda"| N["La rueda fallada vuelve<br/>2 ruedas después,<br/>con otra variante del mismo concepto"]
  D --> O{"¿2 fallos seguidos<br/>en el mismo concepto?"}
  O -- "sí" --> P["Refuerzo de Reme (sin alarma, K07):<br/>lámina + ejemplo resuelto + reto de completar"]
  D --> Q{"¿Había marcado «Lo sé»?"}
  Q -- "sí" --> R["Nota: «Marcaste “Lo sé” y no era así.<br/>Esto se recuerda muy bien después.»"]
```

#### 2.6.5 Repasar llaves oxidadas

```mermaid
flowchart TD
  A["Aviso en portada o plano:<br/>«3 llaves piden repaso. Unos 4 minutos.»"] -->|"Repasar ahora"| R
  B["P16 Llavero<br/>filtro: piden repaso"] -->|"Repasar ahora"| R
  B -->|"una llave concreta"| C["Detalle de la llave"] -->|"Repasar esta llave"| R
  C -->|"Practicar una llave"| R2["P08.18 La mesa de trabajo<br/>(sin alarmas ni botín)"]
  R["P17 El trabajito de la noche<br/>hasta 10 ruedas mezcladas, 8 a 12 min<br/>Cuaderno cerrado durante el repaso"] --> D["Cada acierto limpio talla la llave<br/>(sube una caja de Leitner) y le quita el óxido"]
  D --> E["P17.1 Resumen del repaso:<br/>llaves desoxidadas, próximas fechas"]
  E --> F["Volver al llavero o Seguir el golpe"]
  G["No hay llaves que pidan repaso"] --> H["Estado vacío: Noche libre<br/>«Todas tus llaves brillan»"]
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
  W["Versión web"] --> X["Caja del distrito en modo montaje<br/>+ «Descargar para Windows» (P33)"]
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

Identificadores y rutas: los del canon b.8. Las pantallas que añadió el canon tienen su ficha en
su sitio por número: P08.17 a P08.19 después de P08.16 y P33 a P36 después de P32 (tarea FP11). El
resumen del repaso (P17.1) está dentro de P17. P37 Privacidad y P38 Lo que se ha enviado [usuario
U04] tienen su ficha en el plan maestro (4.11.8); aquí solo se citan.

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

**Contenido y jerarquía.** 1) «Seguir el golpe» con el lugar exacto. 2) Lo que toca esta noche:
llaves que piden repaso y golpe del día, si los hay. 3) La puerta de la cámara del Banco con sus 15
pestillos (progreso global) y el dial. 4) El resto del menú. 5) Selector de modo de color.

**Escritorio (1280).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭─ logo fileteado (SVG) ─────────╮  Modo de color [Como el sistema] [Según la hora] [Noche] [Día]│
│ │ Revientacajas                  │      ╭───────── puerta de la cámara (render 3D, T01) ────────╮ │
│ │ el golpe del siglo             │      │ ▬▬  ▬▬  ▬▬  ▬▬  ▬▬   pestillos 1 a 8   ▭▭  ▭▭  ▭▭      │ │
│ ╰────────────────────────────────╯      │                                                       │ │
│   [Versión temprana 0.1] (placa)        │ ▬                 ╭─────────────╮                 ▭   │ │
│  ╭─ Esta noche ───────────────────╮     │ ▬                ╱  '  '  '  '   ╲                ▭   │ │
│  │ Seguir el golpe                │◀────┼────── aguja ────(       ●         )               ▭   │ │
│  │ El Puerto, caja fuerte 2 de 4  │     │ ▬                ╲  '  '  '  '   ╱                ▭   │ │
│  ╰────────────────────────────────╯     │ ▬                 ╰─────────────╯                 ▭   │ │
│    Repasar ahora                        │                    dial (SVG)                         │ │
│    3 llaves piden repaso. Unos 4 min.   │ ▭▭  ▭▭  ▭▭  ▭▭  ▭▭   pestillos 9 a 15  ▭▭  ▭▭          │ │
│    Empezar el golpe del día             ╰───────────────────────────────────────────────────────╯ │
│    5 ruedas, unos 8 minutos                5 de 15 pestillos retirados                           │
│    Tu banda                                                                                      │
│    Plano de Herrumbre                                                                            │
│    Expediente                                                                                    │
│      Llavero         Insignias: 9 de 116 en el estuche                                           │
│    Cuaderno                                                                                      │
│    La trastienda                                                                                 │
│    Taller                                                                                        │
│                                                                                                  │
│    Ajustes                                                                                       │
│    Cambiar de partida (ahora juega Gato)                                                         │
│    Salir del juego                                                   Créditos y licencias        │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ▬ pestillo retirado (corto, con el nombre del distrito grabado)   ▭ pestillo echado
  El bloque «Esta noche» reúne «Seguir el golpe» (recuadro), «Repasar ahora» y «Empezar el golpe del
  día»; el bloque «Tu banda», el resto del menú hasta el pie.
  Las marcas de la esfera del dial son una por opción de los bloques «Esta noche» y «Tu banda»
  (posiciones reales, no adorno); el pie (Ajustes, Cambiar de partida, Créditos y licencias, Salir
  del juego) no mueve el dial. Composición del plan maestro 4.4.1, que manda sobre este boceto.
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ Revientacajas                        │
│ el golpe del siglo                   │
│ [Versión temprana 0.1] (placa)       │
│ Modo de color: como el sistema ▾     │
│ ▬▬▬▬▬▭▭▭▭▭▭▭▭▭▭ 5 de 15 pestillos    │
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
dial no aparece en la portada móvil (plan maestro 4.4.1). El modo de color es un desplegable que
enseña siempre el valor activo.

**Interacciones.**

- El menú es una lista de enlaces y botones normales (`nav` con `aria-label="Menú principal"`), en
  dos bloques con subtítulo en minúscula de frase («Esta noche» y «Tu banda») y un pie. Al mover el
  foco o el puntero por los dos bloques, **el dial gira** hasta la marca de ese elemento en saltos
  de trinquete (150 ms por salto, `steps()`), con un tic por salto si los efectos están activos.
  Como mucho 8 posiciones; el pie no mueve el dial.
- Pulsar un pestillo de la puerta abre la ficha de ese distrito (solo con puntero; el equivalente
  accesible es el plano, WCAG 2.5.8 «equivalente»).
- El selector de modo de color aplica el cambio con un fundido de 400 ms («lámpara que se
  enciende»).
- No hay animación de fondo en pantalla: la lluvia y la ciudad **se oyen** (ambiente), no se ven
  moverse. Nada se mueve si la persona no hace nada (dirección §5.1).

**Estados.**

| Estado | Qué se ve |
|---|---|
| Primera vez (sin partidas) | Menú reducido: «Empezar el golpe» (principal), «Importar progreso», «Ajustes», «Créditos y licencias», «Salir del juego». Puerta con los 15 pestillos echados. Debajo: «Las partidas se guardan solo en este equipo. No hace falta cuenta.» |
| Con partida | Como el wireframe. «Repasar ahora» solo aparece si hay llaves que piden repaso (y el ajuste de aviso está activo). |
| Golpe del día | Aparece al terminar la parada 1 (P08.19). Ya hecho hoy: «Hecho. El de mañana estará a partir de las 4:00.» |
| Juego terminado | «Seguir el golpe» pasa a «Noches libres: repaso, golpe del día, práctica y cajas pendientes». La puerta aparece abierta (render alternativo). |
| Más de 7 días sin jugar | Bajo «Seguir el golpe»: «Qué bien verte por aquí. Te proponemos 5 ruedas para quitar óxido.» [Repasar ahora] (trato neutro por defecto, K102). |
| Error al cargar la partida | P28-4 (guardado dañado) antes de pintar el menú. |
| WebAssembly no disponible | P28-1. |
| Web en modo privado | Línea discreta bajo el menú: «Tu navegador puede borrar esta partida al cerrar la ventana. Guarda una copia desde Ajustes.» |
| Versión web | «Taller» pasa a «Versión de escritorio», con la línea «Para escribir y compilar código de verdad» (lleva a P33). «Salir del juego» no aparece. En el pie, junto a «Créditos y licencias», el enlace «Jugar al modo clásico (terminal)» con la línea «Se abre en otra pestaña.» [usuario U05]; sale del juego y no mueve el dial. Detalle en el plan maestro 4.4.1 y 6.11.5. |
| Versión temprana (hasta la 1.0) [usuario U05] | Placa pequeña de latón bajo «el golpe del siglo»: «Versión temprana 0.1», con el número de la versión publicada; lleva a `/creditos#esta-version`. Nunca «beta» ni «alfa» y nunca una fecha (K108). Detalle en el plan maestro 4.4.1. |
| Todo lo publicado está terminado [usuario U05] | Bajo «Seguir el golpe»: «Has terminado la primera noche. El tranvía seguirá en una próxima versión.» (K109) |

**Atajos.** Flechas arriba y abajo recorren el menú (además del Tab); `Intro` activa; `?` abre los
atajos.

**Movimiento reducido.** Reducidas: el dial salta a la posición sin girar. Mínimas: igual y sin
sonido de trinquete. El cambio de modo de color dura 120 ms en Reducidas y es instantáneo en
Mínimas.

**Textos.** Subtítulos «Esta noche» y «Tu banda». «Seguir el golpe», «Empezar el golpe», «Repasar
ahora», «3 llaves piden repaso. Unos 4 minutos.» (fórmula de minutos del canon d.12, K95), «Empezar
el golpe del día», «Plano de Herrumbre», «Expediente», «Llavero», «Insignias», «Cuaderno», «La
trastienda», «Taller», «Ajustes», «Cambiar de partida (ahora juega Gato)», «Salir del juego»,
«Créditos y licencias», «5 de 15 pestillos retirados». Hasta la 1.0, «Versión temprana 0.1»; en la
web, «Versión de escritorio», «Jugar al modo clásico (terminal)» y «Se abre en otra pestaña.»
[usuario U05]. Selector de modo de color con cuatro valores (K54): «Como el sistema», «Según la
hora», «Noche» y «Día»; nombres accesibles «Modo de color: como el sistema», «Modo de color: según
la hora», «Modo de color: noche», «Modo de color: día».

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
alias», «Exportar progreso», «Borrar esta partida» (confirmación P27-4: la partida pasa a
«Partidas borradas» y se puede recuperar durante 30 días, K101).

**Estados.** Con una sola partida esta pantalla no aparece al arrancar (la portada la usa
directamente). **Límite de 6 partidas** [canon K70]: con 6, el casillero vacío dice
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
│  en este equipo.                          │  ( ) azul telégrafo           │                        │
│                                           │  ( ) cardenillo               │                        │
│  ¿Cómo te hablamos?                       ╰──────────────────────────────╯                        │
│  (•) Sin género: «Te esperan en el Puerto»                                                        │
│  ( ) En femenino: «Bienvenida, Gata»                                                              │
│  ( ) En masculino: «Bienvenido, Gato»                                                             │
│                                                                                                  │
│  ¿Cómo lees mejor?                                                                                │
│  Tamaño del texto   ( Aa 100 % )  ( Aa 125 % )  ( Aa 150 % )     Hay más tamaños en Ajustes.      │
│  Modo de color      (•) Como el sistema   ( ) Según la hora   ( ) Noche   ( ) Día                 │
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
va solo). Al empezar hay **4 pañuelos lisos gratis**: Latón (por defecto), Granate, Azul telégrafo
y Cardenillo [canon K12]; los demás se ganan con el rango o en el mercado (P34). El modo de color
tiene los cuatro valores del canon (K54). El trato por defecto es el neutro y todo lo que nombra a
quien juega (títulos, insignias, avisos) usa la forma neutra salvo que elija otra (K102).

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

Nombre canónico en la placa: **Plano de Herrumbre (vistas Plano y Ciudad)** (canon b.8). El
título de esta ficha se conserva para no romper los enlaces que llegan aquí.

**Objetivo.** Ver dónde estás en el temario, qué se abre después y qué llaves piden repaso.

**Contenido.** 1) La línea con las paradas en orden (es una secuencia real: la numeración se
queda). 2) La parada actual. 3) Ficha del distrito elegido (P06, en panel). 4) Llaves oxidadas por
parada. 5) Pestillos retirados.

**Escritorio, vista Plano.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Plano de Herrumbre ╮  ( Plano )( Ciudad )         Monedas 340  5 de 15 pestillos  Cuaderno     │
│ ╰────────────────────╯   pestañas                                      [ Volver a la portada ]   │
│                                                                                                  │
│  Línea 1                                         │ ╭─ El Puerto ──────────────────────────────╮  │
│  ◉══ 0  Estación del Norte        prólogo        │ │ Parada 5. Libro, capítulo 4.1            │  │
│  ║                                               │ │ Ownership: quién tiene la llave de cada  │  │
│  ◉══ 1  Barrio de los Casilleros  4 de 4 cajas   │ │ valor.                                   │  │
│  ║                                               │ │                                          │  │
│  ◉══ 2  Mercado de Pesos y Medidas 4 de 4        │ │ Cajas                                    │  │
│  ║      1 llave pide repaso                      │ │ ✓ Hucha 1          4 de 4 ruedas         │  │
│  ◉══ 3  Calle de los Oficios      4 de 4         │ │ ▸ Caja fuerte 2    3 de 5 ruedas         │  │
│  ║                                               │ │   Caja fuerte 3    sin empezar           │  │
│  ◉══ 4  Cocheras del Tranvía      4 de 4         │ │   Caja del distrito  se abre al terminar │  │
│  ║                                               │ │                      la caja fuerte 3    │  │
│  ◎══ 5  El Puerto                 1 de 4         │ │ Llaves: 3 talladas, 5 en bruto (1 óxido) │  │
│  ║      Estás aquí                               │ │                                          │  │
│  ○── 6  El Archivo Municipal                     │ │ [ Seguir en El Puerto ]                  │  │
│  │      Se abre al terminar El Puerto            │ │ [ Leer el plan del Jefe ]                │  │
│  ○── 7  La Jefatura                              │ │ Más opciones del distrito                │  │
│  ┆      paradas 8 a 15 más abajo                 │ ╰──────────────────────────────────────────╯  │
│  ☆── ★  Banco Central                            │                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ◉ terminada (disco relleno, anillo completo)   ◎ actual (anillo de latón)   ○ bloqueada (contorno)
  ○✓ convalidada (disco sin rellenar, el anillo con sus cajas reales y un sello redondo con ✓)
  El anillo de cada disco tiene una muesca por caja obligatoria (4, contando la caja del distrito),
  rellena si la caja está abierta, y una muesca discontinua para la caja blindada (canon d.2 y
  d.12). La ficha lista también la caja blindada («Caja blindada: sin abrir»). La composición
  definitiva (tres filas en zigzag, como la maqueta) está en el plan maestro 4.5.1.
  Parada 0: 4 muescas, como las demás paradas; la taquilla de la estación cuenta como caja 1
  [usuario FP12, K103]. El texto visible sigue siendo «prólogo» [usuario FP13, regla 2].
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
│ ( Plano )( Ciudad )   Monedas 340    │
│ 5 de 15 pestillos                    │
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
  «Parada 5, El Puerto: caja 2 de 4, estás aquí, 1 llave pide repaso». El prólogo: «Parada 0,
  Estación del Norte, prólogo: 4 de 4 cajas» [usuario FP13, regla 2]. Una parada convalidada:
  «Parada 5, El Puerto: convalidada con la prueba de acceso, 0 de 4 cajas.» [usuario FP13, regla 4].
- Al entrar, el foco va a la parada actual y la lista se desplaza hasta ella.
- La vista Ciudad se mueve arrastrando, con la rueda del ratón o con botones visibles («Mover el
  plano», un mando de latón con cuatro direcciones) y «Acercar» / «Alejar» (WCAG 2.5.1 y 2.5.7:
  nada exige arrastrar ni pellizcar). En la vista Ciudad el orden de tabulación sigue el número de
  parada, no la posición en la imagen.
- Ir de una parada a otra suena a campana de tranvía; no hay animación del tranvía en pantalla.
- El carrito plegable del Tuerto, en el plano, abre **el mercado del Tuerto** (P34, cosméticos).
  Las obras de Herrumbre compradas allí se ven en la vista Ciudad.

**Estados.**

| Estado | Qué se ve |
|---|---|
| Solo el prólogo hecho | Parada 1 con anillo de latón y «Empieza aquí». El resto, bloqueado. |
| Prólogo (parada 0) [usuario FP12, K103; usuario FP13, regla 2] | Texto visible «prólogo» en lugar de «N de 4», y anillo de 4 muescas: la taquilla de la estación (caja 1), las dos huchas y la caja del distrito `J00`. Como el plano se abre al abrir `J00`, la primera vez se ve ya completo. |
| Convalidada [usuario FP13, regla 4] | Tras aprobar la prueba de acceso (7 de 8, sistemas §4.4): **disco sin rellenar**, el anillo con sus cajas reales (las que de verdad están abiertas: 0 de 4 al convalidar) y un **sello propio**, redondo con ✓ (forma propia, no solo color), junto al disco. Texto visible: «Convalidada. El pestillo pide su caja del distrito.» La parada siguiente se abre. Al abrir la caja del distrito pasa a «Terminada». No se dibuja como terminada: el pestillo sigue echado hasta abrir esa caja. |
| Primera visita tras el prólogo, con datos de uso en la compilación [usuario U04] | Justo después del título del plano, el panel «¿Quieres compartir datos de uso?», después del consejo de Ferro, sin mover el foco y sin bloquear «Empezar el Barrio de los Casilleros». Una sola vez por partida. Textos, reglas y accesibilidad en el plan maestro 4.11.8. |
| Bloqueada | Contorno discontinuo sin relleno. Solo la siguiente dice qué la abre («Se abre al terminar El Puerto»); las demás lo dicen solo al lector de pantalla. Se puede abrir su ficha para leer qué se aprende. |
| Sin servicio todavía [usuario U05] | Parada de un distrito no publicado en esta versión (`publicado = false`): contorno discontinuo y una tablilla colgada con una raya (la forma, no el color, la distingue). Solo la primera lleva texto visible: «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.» (K109). El Banco Central conserva «Se abre con los 15 pestillos». Detalle en el plan maestro 4.5.1. |
| Desbloqueos dobles (sistemas §4.4) | Tras el Casino Oriente, El Ayuntamiento y el Gran Hotel; tras Correos, los Gremios y La Maqueta: las dos dicen «Disponible» y una nota: «Puedes elegir el orden». |
| Llaves que piden repaso | Bajo la parada: «2 llaves piden repaso», con el icono de mancha de óxido (forma propia, no solo color). |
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
│ ✓ Hucha 1             4 de 4 ruedas    botín 45 de 50   │
│ ▸ Caja fuerte 2 de 4  3 de 5 ruedas                     │
│   Caja fuerte 3       sin empezar                       │
│   Caja del distrito   se abre al terminar la caja 3     │
│   Caja blindada       sin abrir (opcional)              │
│ Llaves del distrito                                     │
│ (llave) Dueño único          tallada, 2 de 3 dientes    │
│ (llave) Mover                tallada, 1 de 3 dientes    │
│ (llave) Copy y clone         tallada; oxidada: repasar  │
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

**Estados del botón principal.** Distrito nuevo: «Empezar El Puerto» (lleva al plan), con la
oferta de la **prueba de acceso** («¿Ya sabes de esto? Haz la prueba de acceso»: 8 ruedas sin
pistas ni alarmas; con 7 aciertos, la parada queda convalidada, sistemas §4.4). Con avance:
«Seguir en El Puerto» y, si hay llaves que piden repaso, «Repasar aquí». Antes de la caja del
distrito con llaves flojas: oferta de la **revisión del Jefe**, que nunca bloquea. Terminado:
«Repetir una caja» (despliega la lista de cajas; botín al 25 %). Bloqueado: sin botón principal;
texto «Se abre al terminar El Archivo Municipal» y [Ir a El Archivo Municipal]. **Sin servicio
todavía** [usuario U05]: sin botón de empezar; «Sin servicio todavía. El tranvía llegará hasta aquí
en una próxima versión. Mientras tanto, puedes leer qué se aprende en esta parada.» y [Volver al
plano] (K109). **Convalidada** [usuario FP13, regla 4]: botón principal «Empezar la caja del
distrito», con la línea «Convalidada. El pestillo pide su caja del distrito.» y el sello de
convalidada junto al título; la lista de cajas enseña las que de verdad están abiertas. Al abrir
la caja del distrito, la parada pasa a «Terminada». La tabla completa de estados está en el plan
maestro 4.5.2.

**No hay rango por distrito** [canon K38]: su papel lo cumple el **pestillo dorado** (todas las
llaves del distrito pulidas alguna vez). Terminado, la ficha dice «Pestillo 5 retirado.» y, si no
está dorado, «Para dorarlo, pule las 9 llaves del distrito. Llevas 7.». La propuesta anterior
(aprendiz, oficial y maestro por distrito) queda retirada.

**El Archivo Municipal** (parada 6) tiene dos salas y un solo pestillo: la ficha muestra dos
bloques de avance, «Ventanillas de consulta: caja 2 de 4» y «Sala de recortes: sin empezar», y una
sola caja blindada mixta (canon b.2 y d.2).

**Interacciones.**

- «Practicar sin alarma» lleva a la mesa de trabajo (P08.18) con las llaves de este distrito y
  explica su efecto debajo: «Sin alarmas ni botín. Cuenta para tus llaves solo si toca
  repasarlas.» (sistemas §5.3, K38).
- «Examen de acceso» solo aparece si se ha ganado (más del 90 % al primer intento sin pistas en las
  dos primeras cajas, sistemas §4.4) y explica antes de empezar: «5 ruedas difíciles. Si abres 4, pasas
  directo a la caja del distrito. Si no, sigues donde estabas: no pierdes nada.»
- «Abrir la etapa 07 en el taller» solo en escritorio; en la web se sustituye por la orden para
  copiar: `cargo run --example etapa07_struct_caja`.
- «Leer en el Libro» es un enlace externo: se abre en otra pestaña y su nombre accesible lo dice
  («se abre en otra pestaña»).

**Textos.** «Empezar El Puerto», «Seguir en El Puerto», «Repasar aquí», «Repetir una caja», «Leer
el plan del Jefe», «Más opciones», «Practicar sin alarma», «Examen de acceso», «Abrir la etapa 07
en el taller», «Leer en el Libro: 4.1 ¿Qué es el ownership?», «Ver las 9 llaves», «Pestillo 5
retirado.», «Empezar la caja del distrito», «Convalidada. El pestillo pide su caja del distrito.».

---

### P07 El plan del Jefe

**Objetivo.** Una mini-lección de 5 a 8 minutos con la estructura fija del Jefe (situación del
golpe, concepto con metáfora, ejemplo mínimo de código, la regla en una frase y qué vigilará el
Escribano), una micro-pregunta cada 2 o 3 páginas y 2 preguntas «sin chuleta» al final.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El Puerto ╮  El plan del Jefe                                   Monedas 340  Cuaderno  Pausa   │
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

**Página con micro-pregunta.** El bloque central pasa a ser una pregunta con dial (CMP-01) y el botón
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
son botones de texto con subrayado de puntos que abren su etiqueta de equipaje (CMP-14). «Saltar el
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
│ ╭ El Puerto ──────────────────────────╮           Monedas 340   Alarmas ● ○ ○   Cuaderno   Pausa │
│ │ Caja fuerte 2 de 4. Rueda 4 de 5    │                                                          │
│ ╰─────────────────────────────────────╯                                                          │
│ ╭─ A. ventanilla de código (60 caracteres) ─────────╮ ╭─ B. la puerta de la caja ───────────────╮ │
│ │  1  fn main() {                                   │ │  ╭ ventanuco ╮  El Escribano espera     │ │
│ │  2      let botin = String::from("oro");          │ │  ╰───────────╯  su combinación.         │ │
│ │  3      let maleta = botin;                       │ │                                          │ │
│ │  4      println!("{botin}");                      │ │            ╭─────────────╮               │ │
│ │  5  }                                             │ │           ╱  1    2    3  ╲              │ │
│ │                                                   │ │          (        ●        )             │ │
│ ╰───────────────────────────────────────────────────╯ │           ╲       │       ╱  dial        │ │
│                                                       │            ╰─────────────╯               │ │
│  C. ¿Compila este código?                              │  cristal ◉ ◉ ◉ ◍ ○                        │ │
│  ( 1 ) Sí, e imprime «oro»                            │  Ruedas alineadas: 3 de 5                │ │
│  (•2 ) No: botin ya entregó su llave                  ╰──────────────────────────────────────────╯ │
│  ( 3 ) No: falta mut                                                                             │
│                                                                                                  │
│  ¿Cómo de seguro estás?  ( Lo sé )  ( Creo que sí )  ( Lo dudo )                                 │
│  [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]                       │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ◉ rueda alineada   ◍ rueda actual (anillo de latón)   ○ por alinear   ⊘ vuelve luego (fallada)
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ ╭ El Puerto ╮ 340   ● ○ ○  Cuaderno ☰│
│ Caja fuerte 2 de 4. Rueda 4 de 5     │
│ ◉ ◉ ◉ ◍ ○  3 de 5 alineadas          │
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
│ ( Lo sé )( Creo que sí )( Lo dudo )  │
│ [ No lo sé todavía ]                 │
│ ╭──────────────────────────────────╮ │
│ │ ╭dial╮ [ Probar combinación ]    │ │  barra inferior fija
│ │ ╰────╯ [ Pedir pista ]           │ │  (72 px de alto)
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**Elementos comunes.**

| Elemento | Comportamiento |
|---|---|
| Placa | `h1` real: «El Puerto», con la línea «Caja fuerte 2 de 4. Rueda 4 de 5» (el denominador de cajas incluye la caja del distrito; la caja blindada va aparte, canon d.2). Con nombre propio de caja: «Caja fuerte 2 de 4: La aduana del muelle» (K92). Es el título de la pantalla. **En el prólogo**, el mismo formato [usuario FP12, K103; usuario FP13, regla 2]: «Caja 1 de 4: La taquilla de la estación», «Hucha 2 de 4», «Hucha 3 de 4» y «Caja del distrito 4 de 4: La prueba de la banda». La placa con el contador se ve ya en la taquilla, aunque los pilotos, la bolsa y las pistas lleguen después. Lector de pantalla en la taquilla: «Caja 1 de 4: la taquilla de la estación. Juego clásico, todavía sin Rust.» |
| Botín | «Monedas 340» (canon b.4), cifras tabulares. Al ganar, cuenta hacia arriba (600 ms; directo en Reducidas). |
| Alarmas | Pilotos (CMP-08) de la caja actual: «Alarmas: 1 de 3». Tres por caja; con el tercero salta la **alarma general** y la bolsa pierde la mitad una sola vez (canon d.3). |
| Cuaderno | Abre el cuaderno en un panel lateral (no sale de la pantalla). En el repaso aparece deshabilitado con su motivo al lado: «Cerrado durante el repaso: intenta recordarlo». |
| Pausa | Abre P23. |
| Opciones | Grupo de botones de opción (`role="radiogroup"`, CMP-01) con el número de tecla a la izquierda. La opción elegida: superficie `esmalte-alto` y borde de latón de 2 px (dirección §4.9). |
| Dial | Eco del grupo de opciones: gira a la opción elegida. Se puede pulsar en sus marcas. Para el lector de pantalla está oculto (`aria-hidden`): el grupo de opciones ya es el control. |
| Ruedas | Progreso de la caja (CMP-03). |
| Selector de seguridad | Opcional (CMP-26): «Lo sé», «Creo que sí», «Lo dudo» (K17). Visible desde la parada 1; no toca el botín. Si no se marca nada cuenta como «Creo que sí». Se oculta con Ajustes → Juego → «Preguntar mi seguridad» (canon d.4 y d.14). |
| No lo sé todavía | Siempre visible, junto a «Probar combinación» (tecla `N`). Abre la explicación completa sin encender piloto; para la llave es mejor que un fallo (canon d.4, K86). |
| Probar combinación | Siempre habilitado. Sin respuesta: mensaje en línea «Elige una opción antes de probar. Si no sabes por dónde empezar, pide una pista.» y el foco va al grupo de opciones. |
| Pedir pista al Tuerto | Abre el carrito (P21) sin tapar el código. |
| Señales de pista usada | Junto a la placa, iconos de las pistas usadas en esta rueda con texto: «Usaste el estetoscopio». |

**Estados de la pantalla.**

| Estado | Qué se ve |
|---|---|
| Rueda nueva | Como el wireframe. El foco va al `h1` de la placa al entrar en la caja y al enunciado al pasar de rueda (se anuncia «Rueda 5 de 5. ¿Qué imprime este programa?»). |
| Respuesta elegida sin probar | El dial apunta a ella. Salir de la pantalla pregunta antes (P27-2). |
| Comprobando | El núcleo responde en milisegundos: no hay estado intermedio visible en la web. En el taller hay compilación real (ver P08.13). |
| Silenciador puesto [usuario FP13, regla 3] | Bajo el botón principal: «Silenciador puesto: si esta combinación falla, no se enciende piloto. Se gasta al probar.» Icono del silenciador junto a la placa. Se gasta al probar la combinación, acierte o falle; un «casi» también lo gasta. «No lo sé todavía» no lo gasta y sigue puesto para la rueda siguiente. Si falla, la rueda vuelve con otra variante, como en cualquier fallo (K30). Solo se ofrece en ruedas que pueden encender piloto, y en Aprendiz no se ofrece. |
| Resultado | P09 en la zona B; la zona C queda en solo lectura con la opción elegida marcada (✓ o ✕ con texto). |
| Rueda ya alineada (vuelta atrás) | Solo lectura con «Ya alineaste esta rueda» y el resultado plegado. |
| Práctica sin alarma | Es la mesa de trabajo (P08.18): los pilotos se sustituyen por la etiqueta «Práctica: sin alarmas ni botín». |
| Repaso | La placa dice «El trabajito de la noche» y «Rueda 3 de 10»; las ruedas se sustituyen por las llaves que se repasan (CMP-07). |
| Error del núcleo | P28-5 en la zona B: «No se ha podido comprobar tu combinación» con la causa y «Volver a intentarlo». Tu respuesta no se pierde. |
| Reto que no existe en esta plataforma | (T13 y T14 en la web) Sustitución automática por su variante de montaje, con la línea «En la web este reto se hace montando piezas. Para escribirlo de verdad, usa la versión de escritorio.» |

**Atajos.** `1` a `6` elegir; `Intro` probar (con el foco en las opciones o en el botón); `N` no lo
sé todavía; `P` pista; `S` seguridad; `L` lámina; `C` cuaderno; `Escape` pausa (si no hay nada
abierto). Lista canónica en el canon d.15.

**Movimiento reducido.** Dial: salta sin girar (Reducidas y Mínimas). Rueda alineada: fundido de
120 ms (Reducidas) o cambio directo (Mínimas). El piloto de alarma queda fijo en rojo con su texto
en lugar de latir.

**Textos comunes.** «Probar combinación», «No lo sé todavía», «Pedir pista al Tuerto» (en móvil
«Pedir pista», que está contenido en el nombre accesible completo, WCAG 2.5.3), «Siguiente rueda»,
«Girar la manivela», «¿Cómo de seguro estás?», «Lo sé», «Creo que sí», «Lo dudo».

**Otras cajas que usan la cerradura.** Revisión del Jefe, prueba y examen de acceso, puesta al
día, el trabajito de la noche (P17), el golpe del día (P08.19), la mesa de trabajo (P08.18) y la
ronda del sereno (P08.17) usan esta misma pantalla con su placa, su número de ruedas y sus reglas
de alarmas y botín: tabla del canon d.2 y del plan maestro 4.6.5. El componente de ruedas admite de
3 a 10.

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
- **Pista de rayos X** en T01: marca en la zona A las líneas que deciden y abre la lámina justo
  antes de la línea conflictiva. **No descarta opciones** (canon K31).
- **Chuleta** en T01: muestra en la zona B un caso parecido, no igual, resuelto y comentado. **No
  deja dos opciones** ni resuelve este reto (K31, K32): quien quiera ver la solución pulsa «No lo
  sé todavía».
- **Opciones**: 4 por defecto; con 3, la pregunta del porqué es obligatoria (canon d.4).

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

**Puntuación** (sistemas §3.5, canon K34): los dos números bien, acierto; solo el primero,
**«casi»**: sin piloto, el 60 % del botín de la rueda y, para el dominio, un fallo. El resultado lo
dice: «Casi. Has visto que no compila, pero el motivo es otro: ...».

**Resultado.** Siempre muestra el **mensaje real** de `rustc` (o «Compila sin errores» con la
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

**Nivel 1 (fichas).** Fichas de papel (CMP-25) en una bandeja. Tres formas de colocarlas, todas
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
(escritorio)». **No cuenta como fallo**: es un intento neutro, sin piloto, y el siguiente acierto
cuenta como acierto con pistas (canon K41, motor 9.8).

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

### P08.11 Variante T11: leer la ficha del Escribano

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
│ ╭ El Puerto ─────────────────────╮                     Monedas 340   Taller listo ●   Cuaderno  Pausa│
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
| Compilando | Piloto ocupado con reloj (no es un aviso, K106) + bucle de mecanismo del Escribano + botón para parar | «El Escribano está leyendo tu código...» |
| No compila | Ficha del Escribano (P10) con el error real, enlazada a la línea; **sin alarma** (en el taller fallar al compilar es parte del oficio) | «No compila: artículo E0308. Esperaba un `u32` y la función devuelve `()`.» |
| Compila, pruebas fallan | Panel del ensayo: lista de pruebas con nombre en español, ✓ o ✕, y el caso que falla | «2 de 4 pruebas pasan. Falla "bolsa vacía": esperaba 0 y devolvió 10.» |
| Todo pasa | Rueda alineada + «Cómo lo hizo el Jefe» (solución de referencia al lado) | «Conforme. Doy fe.» |
| Tiempo agotado al ejecutar | Error con causa probable | «Tu programa llevaba demasiado tiempo ejecutándose y lo hemos parado. Suele pasar con un `loop` que nunca llega a `break`.» (el mensaje dice los segundos reales del límite, 1,8 de reloj [medido en S2]; K42) |
| Prefiltro | Error antes de compilar | «Este reto no permite leer archivos del ordenador mientras compila (`include_str!`). Quita esa línea y vuelve a compilar.» |
| Taller sin preparar | La zona A muestra el código y la zona B, «Preparar el taller» (P25-1) | — |

**Número de compilaciones.** Se cuenta en silencio para el expediente; no penaliza (temario T13).

**Móvil y web.** No hay editor completo: se juega la variante de montaje (P08.16).

**Cuándo se escribe.** Las cajas del distrito se escriben en escritorio **desde `J03`** y solo con
el taller preparado; `J00` a `J02`, y cualquier caja sin taller, se juegan en montaje (canon K98).
En modo escritura no hay pilotos y el botín es fijo: 150, más 10 por prueba propia que pasa, como
mucho 5 (d.2 y d.6).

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

Combina T05 (ordenar el programa entero), T04 (huecos) y T02 (predecir la salida), en 3 a 6 pasos
(canon d.2). En `J00` a `J04` el último paso se teclea sin fichas: es el «escribir con red» de la
web (K81). Arriba, una banda informativa (no un error):

> **En la web no se compila código.** Compilar código de otras personas en nuestro servidor sería un
> riesgo de seguridad. Aquí montas la cerradura con piezas que ya hemos comprobado con `rustc`. Para
> escribirla de verdad, usa la versión de escritorio. [Descargar para Windows] [Abrir en el
> Playground oficial]

«Abrir en el Playground oficial» avisa antes: «Tu código se abrirá en play.rust-lang.org, el
servicio del proyecto Rust, en otra pestaña.» [Abrir el Playground] [Quedarme aquí].

---

### P08.17 La ronda del sereno (contrarreloj) [ficha nueva, FP11]

Ruta `/contrarreloj`; título de la ventana «La ronda del sereno. Revientacajas» (canon b.8). Modo
de sistemas §5.5 y canon d.10 [usuario U18].

**Objetivo.** Un contrarreloj opcional para quien ya domina y disfruta con un poco de tensión, sin
castigar a nadie: el sereno hace su ronda y su farol se va apagando despacio.

**Contenido y jerarquía.** 1) La rueda (la cerradura normal, sin pistas ni pilotos). 2) El farol
con el tiempo de la rueda escrito. 3) «Pausar», siempre visible. 4) El multiplicador elegido y la
marca personal de ese multiplicador. 5) El avance de la ronda (10 ruedas).

**Entrada.** **Apagada por defecto**: hasta activar Ajustes → Juego → «Mostrar el contrarreloj» no
aparece en ningún menú y sus 2 insignias no cuentan en el estuche (d.11). Activada, aparece en la
trastienda (P35) y en las Noches libres. Exige 10 llaves pulidas: con menos, la fila de la
trastienda dice «La ronda usa llaves pulidas. Te faltan 4.» y no lleva botón.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La ronda del sereno ╮        Tiempo ×1,5        Marca personal: 9 de 10        [ Pausar ]      │
│ │ Rueda 4 de 10       │                                                                          │
│ ╰─────────────────────╯     ╭ farol del sereno ─╮                                                │
│                             │  ( luz ░░▒▒▓▓ )   │   Tiempo de esta rueda: 45 segundos            │
│                             ╰───────────────────╯   Aciertos: 3 de 3                             │
│ ╭─ A. ventanilla de código ────────────────────────╮ ╭─ B. la puerta de la caja ──────────────╮  │
│ │  1  let precio: u8 = 250;                         │ │            ╭─────────────╮              ││
│ │  2  let total = precio + 10;                      │ │           (       ●       )             ││
│ ╰───────────────────────────────────────────────────╯ │            ╰─────────────╯              ││
│  C. ¿Compila este código?                             │  ◉ ◉ ◉ ◍ ○ ○ ○ ○ ○ ○                    ││
│  ( 1 ) Compila          ( 2 ) No compila              ╰─────────────────────────────────────────╯│
│  [ Probar combinación ]                                                                          │
│  Sin pistas ni pilotos. Sin botín. Solo cuenta tu marca.                                         │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
  ◉ acertada   ◍ actual   ○ por hacer   (en la ronda no hay ruedas que vuelvan)
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ ╭ La ronda del sereno ╮   [ Pausar ] │
│ Rueda 4 de 10   Tiempo ×1,5          │
│ (farol)  Tiempo de esta rueda: 45 s  │
│ ◉ ◉ ◉ ◍ ○ ○ ○ ○ ○ ○  3 de 3 aciertos │
│ ( Código )( Lámina )                 │
│ ╭──────────────────────────────────╮ │
│ │1 let precio: u8 = 250;           │ │
│ │2 let total = precio + 10;        │ │
│ ╰──────────────────────────────────╯ │
│ ¿Compila este código?                │
│ ( 1 ) Compila   ( 2 ) No compila     │
│ [ Probar combinación ]               │
└──────────────────────────────────────┘
```

**Resultado de la ronda.**

```
╭ Ronda terminada ╮
  9 de 10 ruedas, en 5 minutos y 12 segundos. Tiempo ×1,5.
  Tu marca con ×1,5 era 8 de 10: nueva marca personal.
  (llave) Préstamos   la fallaste: su repaso pasa a mañana
  [ Empezar una ronda ]   [ Volver a la trastienda ]
```

**Interacciones.**

- **Reglas** (canon d.10, sistemas §5.5): 10 ruedas N1 y N2 de llaves pulidas, de tipos de elegir
  (T01, T02 con opciones, T03, T07 y T12). Tiempo por rueda con ×1: 30 s (T01 y T12), 40 s (T07) y
  45 s (T02 y T03), multiplicado por el factor elegido: ×1, **×1,5** (por defecto), ×2 o ×3. **Sin
  pistas, sin alarmas, sin botín y sin oficio.** No cambia las cajas de Leitner; un fallo adelanta
  el repaso de esa llave a mañana.
- En lugar de un reloj que corre, **un farol que se va apagando**; el tiempo de la rueda va escrito
  al lado. No hay números que cuenten hacia atrás segundo a segundo en pantalla [propuesta].
- **«Pausar»** detiene el tiempo y **oculta el código** mientras dura la pausa (para que pausar no
  sirva para pensar con ventaja); «Seguir la ronda» lo devuelve [propuesta: el texto del botón de
  vuelta]. `Escape` también pausa.
- El multiplicador se ve arriba («Tiempo ×1,5») y se cambia en Ajustes → Juego → «Tiempo del
  contrarreloj»; antes de empezar, la trastienda lo recuerda con un enlace a ese ajuste
  [propuesta].
- **Qué pasa si el farol se apaga** sin respuesta: **[abierto]**. Sistemas no lo dice; la
  propuesta de esta ficha es que cuente como fallo de la ronda (adelanta el repaso de la llave a
  mañana), sin piloto, y que pase a la rueda siguiente.
- Al terminar, el resultado compara con la **marca personal** de ese multiplicador (aciertos y
  tiempo total), nunca con otras personas. No hay apertura: la ronda no abre ninguna caja.

**Estados.**

| Estado | Qué se ve |
|---|---|
| Modo apagado (lo de serie) | La ronda no existe en ningún menú; `/contrarreloj` lleva a Ajustes → Juego con la línea «La ronda del sereno está apagada. Puedes activarla aquí.» [propuesta] |
| Activado, con menos de 10 llaves pulidas | En la trastienda: «La ronda usa llaves pulidas. Te faltan 4.», sin botón |
| Primera ronda | «Todavía no tienes marca con ×1,5. Esta ronda la pone.» en lugar de la marca personal [propuesta] |
| En curso | Como el boceto |
| Pausada | Código y opciones ocultos; el farol, quieto; «La ronda está en pausa. El tiempo no corre.» [Seguir la ronda] [Volver a la trastienda] [propuesta] |
| Quedan 10 segundos | Un único aviso educado al lector de pantalla: «Quedan 10 segundos» [propuesta del plan maestro 4.6.5]; nada visual que parpadee |
| Resultado | Como el boceto; «nueva marca personal» solo si la supera |
| Salir a medias | La ronda no se guarda ni cuenta para la marca; los fallos ya hechos sí adelantan sus repasos [propuesta] |

**Atajos.** `1` a `6` eligen; `Intro` prueba; `Escape` pausa; `L` abre la lámina tras responder.
`P` y `N` no hacen nada en la ronda (no hay pistas; «No lo sé todavía» en la ronda: **[abierto]**,
sistemas no lo dice; propuesta: sí aparece y cuenta como fallo de la ronda, sin piloto).

**Movimiento reducido.** Completas: el farol baja su luz con un fundido continuo. Reducidas: baja a
saltos (cuatro niveles de luz) [propuesta]. Mínimas: el farol se queda fijo y solo cambia el texto
del tiempo, que se actualiza cada 5 segundos [propuesta]. Sin destellos ni sonidos de urgencia en
ningún nivel; el farol nunca parpadea.

**Accesibilidad.** Cumple WCAG 2.2.1 porque el tiempo se puede ampliar (hasta ×3), pausar y
desactivar (el modo entero es opcional y viene apagado). El farol tiene su equivalente en texto
(«Tiempo de esta rueda: 45 segundos»).

**Textos.** «La ronda del sereno», «Rueda 4 de 10», «Tiempo ×1,5», «Marca personal: 9 de 10»,
«Tiempo de esta rueda: 45 segundos», «Pausar», «Empezar una ronda», «Probar combinación», «Volver a
la trastienda», «La ronda usa llaves pulidas. Te faltan 4.», «Ronda terminada», «nueva marca
personal». Nunca «reloj» ni «cronómetro» en la interfaz del modo (canon b.1).

---

### P08.18 La mesa de trabajo (práctica libre) [ficha nueva, FP11]

Ruta `/practica/[concepto]`; título de la ventana «La mesa de trabajo. Revientacajas» (canon b.8).
Modo de sistemas §5.3 y canon d.10.

**Objetivo.** Practicar una llave tallada (o todas las de una parada) con ruedas sueltas, sin
presión, hasta que la persona quiera parar.

**Contenido y jerarquía.** 1) La llave que se practica (en la placa). 2) Lo que cuenta y lo que no
para esa llave, escrito arriba. 3) La rueda (la cerradura normal). 4) Las ruedas practicadas y
«Dejar la mesa».

**Entrada.** Desde la trastienda («Practicar una llave»), desde el detalle de una llave del llavero
(«Practicar una llave», con esa llave ya elegida) y desde la ficha de distrito («Practicar sin
alarma», con las llaves de ese distrito). Desde la primera llave tallada (d.10). Primero se elige
la llave:

```
╭─ ¿Qué llave quieres practicar? ─────────────────────────╮
│ Llaves talladas, por parada                             │
│ ▾ 5 El Puerto                                           │
│   ( ) Dueño único       tallada, 2 de 3 dientes         │
│   (•) Mover             tallada, 1 de 3; toca repasarla │
│   ( ) Todas las de El Puerto                            │
│ ▸ 1 Barrio de los Casilleros (4)                        │
│ ▸ 2 Mercado de Pesos y Medidas (3)                      │
│                                                         │
│ [ Practicar una llave ]   [ Volver a la trastienda ]    │
╰─────────────────────────────────────────────────────────╯
```

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La mesa de trabajo ─╮                     Práctica: sin alarmas ni botín   Cuaderno   Pausa    │
│ │ Mover al asignar    │                                                                          │
│ ╰─────────────────────╯                                                                          │
│  Esta llave toca repasarla el jueves. Practicar hoy no la sube, pero un fallo adelanta su        │
│  repaso a mañana.                                                                                │
│ ╭─ A. ventanilla de código ────────────────────────╮ ╭─ B. la puerta de la caja ──────────────╮  │
│ │  1  let botin = String::from("oro");              │ │  (dial, sin pilotos ni ruedas)          ││
│ │  2  let maleta = botin;                           │ │                                         ││
│ ╰───────────────────────────────────────────────────╯ ╰─────────────────────────────────────────╯│
│  C. ¿Qué variable puede usarse en la línea 3?                                                    │
│  ( 1 ) botin   ( 2 ) maleta   ( 3 ) las dos                                                      │
│  [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]  (las pistas, gratis) │
│  Ruedas practicadas: 4                                                       [ Dejar la mesa ]   │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ ╭ La mesa de trabajo ╮  Cuaderno ☰   │
│ Mover al asignar                     │
│ Práctica: sin alarmas ni botín       │
│ Toca repasarla el jueves: practicar  │
│ hoy no la sube; un fallo adelanta su │
│ repaso a mañana.                     │
│ ( Código )( Lámina )                 │
│ (la cerradura normal)                │
│ Ruedas practicadas: 4                │
│ ╭──────────────────────────────────╮ │
│ │ ╭dial╮ [ Probar combinación ]    │ │
│ │ ╰────╯ [ Pedir pista ]           │ │
│ ╰──────────────────────────────────╯ │
│ [ Dejar la mesa ]                    │
└──────────────────────────────────────┘
```

**Interacciones.**

- **Reglas que se ven** (sistemas §5.3): sin alarmas, **sin botín**, pistas **gratis**, explicación
  siempre. Cuenta para el dominio **solo si la llave está vencida**; con una llave no vencida, un
  fallo adelanta su repaso a mañana. La línea de arriba lo dice siempre, como en el boceto.
- **Oficio**: 5 por rueda (10 si la llave estaba vencida), con un tope de 100 al día (canon d.7).
  Al llegar al tope, la mesa sigue abierta y lo dice [propuesta de texto en Estados].
- No hay total de ruedas ni apertura: se practica hasta pulsar «Dejar la mesa», que lleva a un
  resumen breve con las llaves trabajadas y, si alguna estaba vencida, cómo ha quedado su talla.
- Con «Todas las de El Puerto», las ruedas mezclan las llaves talladas de la parada y la placa
  dice «El Puerto: todas las llaves» [propuesta].

**Estados.**

| Estado | Qué se ve |
|---|---|
| Sin llaves talladas | Estado vacío (P29): «Todavía no hay llaves que practicar. La primera se talla en la Estación del Norte.» [Ir a la Estación del Norte] [propuesta] |
| Llave vencida | Arriba: «Esta llave toca repasarla hoy: lo que hagas aquí cuenta para ella.» [propuesta] |
| Llave no vencida | Arriba: «Esta llave toca repasarla el jueves. Practicar hoy no la sube, pero un fallo adelanta su repaso a mañana.» |
| Tope de oficio del día | Bajo las ruedas practicadas: «Por hoy, la mesa ya no da más oficio. Puedes seguir practicando.» [propuesta] |
| Resultado de una rueda | P09 sin pilotos ni botín; el botón principal es «Siguiente rueda» |
| Resumen al dejar la mesa | «Ruedas practicadas: 7. Mover: tallada, 2 de 3 dientes (antes 1).» [Practicar una llave] [Volver a la trastienda] [propuesta] |

**Atajos.** Los de la cerradura (P08): `1` a `6`, `Intro`, `N`, `P`, `S`, `L`, `C`; `Escape` abre
la pausa, que incluye «Dejar la mesa» [propuesta].

**Movimiento reducido.** Los de la cerradura. Sin apertura: no hay escena que reducir.

**Textos.** «La mesa de trabajo», «Practicar una llave», «Dejar la mesa», «Práctica: sin alarmas ni
botín», «Ruedas practicadas: 4», «¿Qué llave quieres practicar?», «Volver a la trastienda» y los
textos de estado de la tabla. «Practicar sin alarma» en la ficha de distrito lleva aquí.

---

### P08.19 Golpe del día [ficha nueva, FP11]

Ruta `/golpe-del-dia`; título de la ventana «Golpe del día. Revientacajas» (canon b.8). Modo de
sistemas §5.4 y canon d.2, d.6 y d.10.

**Objetivo.** Una caja de 5 ruedas preparada para hoy (de 6 a 10 minutos), mezclada y con una
sorpresa, para quien quiere un rato corto.

**Contenido y jerarquía.** 1) La rueda (la cerradura normal). 2) La etiqueta de origen de la rueda
(«Del Mercado», «Del Puerto», «Rareza del Escribano»). 3) Los pilotos y la línea «En el golpe del
día la bolsa nunca se cae». 4) Las ruedas del día.

**Entrada.** Se abre al terminar la parada 1. En la portada, bloque «Esta noche» (P01), con esta
tarjeta bajo «Seguir el golpe»:

```
╭─ Golpe del día ──────────────────────────────────────────╮
│  5 ruedas, unos 8 minutos.                               │
│  El Mercado, El Puerto y una rareza del Escribano.       │
│                             [ Empezar el golpe del día ] │
╰──────────────────────────────────────────────────────────╯
```

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Golpe del día ──────╮                       Monedas 340   Alarmas ● ○ ○   Cuaderno   Pausa     │
│ │ Rueda 2 de 5        │                       En el golpe del día la bolsa nunca se cae.         │
│ ╰─────────────────────╯                                                                          │
│ ╭─ A. ventanilla de código ────────────────────────╮ ╭─ B. la puerta de la caja ──────────────╮  │
│ │  1  fn main() {                                   │ │            ╭─────────────╮              ││
│ │  2      println!("{}", "año".len());              │ │           (       ●       )             ││
│ │  3  }                                             │ │            ╰─────────────╯              ││
│ ╰───────────────────────────────────────────────────╯ │  ◉ ◍ ○ ○ ○   Ruedas alineadas: 1 de 5   ││
│  Rareza del Escribano                                 ╰─────────────────────────────────────────╯│
│  C. ¿Qué imprime este programa?                                                                  │
│  ( 1 ) 3      ( 2 ) 4      ( 3 ) No compila                                                      │
│  ¿Cómo de seguro estás?  ( Lo sé )  ( Creo que sí )  ( Lo dudo )                                 │
│  [ Probar combinación ]   [ No lo sé todavía ]   [ Pedir pista al Tuerto ]                       │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ ╭ Golpe del día ╮ 340  ● ○ ○  Pausa  │
│ Rueda 2 de 5. Rareza del Escribano   │
│ ◉ ◍ ○ ○ ○  1 de 5 alineadas          │
│ La bolsa nunca se cae hoy.           │
│ ( Código )( Lámina )                 │
│ ╭──────────────────────────────────╮ │
│ │1 fn main() {                     │ │
│ │2     println!("{}",              │ │
│ │ ↪        "año".len());           │ │
│ │3 }                               │ │
│ ╰──────────────────────────────────╯ │
│ ¿Qué imprime este programa?          │
│ ( 1 ) 3  ( 2 ) 4  ( 3 ) No compila   │
│ [ No lo sé todavía ]                 │
│ ╭──────────────────────────────────╮ │
│ │ ╭dial╮ [ Probar combinación ]    │ │
│ │ ╰────╯ [ Pedir pista ]           │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**Al terminar.** Apertura corta (P13) y este resumen (la composición sigue a P14):

```
╭ Golpe del día terminado ╮
  Ruedas: 5 de 5. A la primera: 5.
  Botín: 90 monedas (12 por rueda y 30 al terminar).
  (sello) Sello 12 de 40: el tranvía de la Línea 1. Pegado en el álbum del Cuaderno.
  Golpes del día: 23.
  [ Volver a la portada ]   [ Ver el álbum de sellos ]
```

**Interacciones.**

- **Composición** (sistemas §5.4): 2 ruedas de llaves vencidas (o, si no hay, de las talladas más
  antiguas), 2 de la parada en curso y 1 «rareza del Escribano» (un comportamiento que sorprende,
  de las paradas ya abiertas: que `"año".len()` vale 4). Semilla: fecha de juego más partida, así
  que el golpe de hoy es el mismo si se vuelve a entrar.
- **Reglas** (canon d.2 y d.6): pilotos sí, **alarma general no** (la bolsa nunca se cae). Botín: 12
  por rueda y 30 al terminar; oficio, 40 al terminar. Las pistas funcionan como en cualquier caja.
  Si hay prima de caja por pocas alarmas: **[abierto]** (sistemas y canon no la mencionan para este
  modo).
- **Sello:** cada golpe terminado pega un sello en el álbum del Cuaderno (40 diseños sin repetir;
  después, «segunda tirada» en otra tinta). Se cuenta el total («Golpes del día: 23»), que **nunca
  baja**: no hay calendario de días perdidos (K36).
- El día de juego empieza a las 4:00 (ajustable de 0:00 a 6:00, d.8): a esa hora hay golpe nuevo.

**Estados.**

| Estado | Qué se ve |
|---|---|
| Antes de terminar la parada 1 | La tarjeta no aparece en la portada; `/golpe-del-dia` lleva a la portada con el aviso «El golpe del día se abre al terminar el Barrio de los Casilleros.» [propuesta] |
| Disponible | La tarjeta en «Esta noche», como arriba |
| Empezado y sin terminar | La tarjeta dice «Seguir el golpe del día» y «Rueda 3 de 5» [propuesta]. Si se puede retomar al día siguiente o caduca a las 4:00: **[abierto]** |
| Ya hecho hoy | La tarjeta dice «Hecho. El de mañana estará a partir de las 4:00.» sin botón |
| Fallo | Como P09; la rueda vuelve con otra variante; con el tercer piloto **no** hay alarma general ni «Bajar una marcha» |
| Terminado | Apertura corta y el resumen con el sello |
| Sello 41 o más | «Sello 3 de 40, segunda tirada» [propuesta de texto] |

**Atajos.** Los de la cerradura (P08). En la portada, la tarjeta está en el menú y se recorre con
las flechas como el resto del bloque «Esta noche».

**Movimiento reducido.** Los de la cerradura y de la apertura corta. El sello se pega con un
fundido de 200 ms en Completas; en Reducidas y Mínimas aparece ya pegado [propuesta].

**Textos.** «Golpe del día», «Empezar el golpe del día» (nunca «Empezar el golpe», que es el de la
portada, canon b.9), «5 ruedas, unos 8 minutos.», «Rueda 2 de 5», «Del Mercado», «Del Puerto»,
«Rareza del Escribano», «En el golpe del día la bolsa nunca se cae.», «Golpe del día terminado»,
«Sello 12 de 40», «Golpes del día: 23», «Hecho. El de mañana estará a partir de las 4:00.», «Ver el
álbum de sellos», «Volver a la portada».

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
│ +15 monedas a la bolsa                                 │
│ Llave «Mover»: tallada, 2 de 3 dientes (antes 1)       │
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
│ Ha saltado la alarma. Alarmas: 2 de 3.                 │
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
│ Esta rueda volverá después de la rueda 5 con otro      │
│ código. Entonces dará 6 monedas en vez de 15.          │
╰────────────────────────────────────────────────────────╯
```

**Móvil.** El resultado ocupa la pantalla con el mismo orden; arriba queda la placa y una línea con
tu respuesta marcada; abajo, fijos, los dos botones. La pestaña «Código» sigue disponible.

**Variantes.**

| Variante | Veredicto | Línea bajo el veredicto | Botón principal |
|---|---|---|---|
| Acierto limpio | La rueda encaja | «+15 monedas a la bolsa» | Siguiente rueda |
| Acierto con pistas | La rueda encaja | «+11 monedas a la bolsa. El Tuerto se quedó 4 de las 15 (la cuarta parte).» Sin consejos sobre pedir ayuda | Siguiente rueda |
| Pregunta del porqué (tras ciertos aciertos, canon d.4) | La rueda encaja | El Escribano: «Conforme. Dígame por qué.» y un segundo grupo de opciones | Probar combinación |
| Encaja con dudas (falló la razón) | La rueda encaja con dudas | «La razón era otra: ...» y «+7 monedas a la bolsa (la mitad)» | Siguiente rueda |
| Acierto en la última rueda | La rueda encaja | «Todas las ruedas están alineadas.» | **Girar la manivela** |
| Fallo | Esta vez no | «Ha saltado la alarma. Alarmas: 1 de 3.» La rueda dará el 40 % cuando vuelva (canon d.4) | Ver la lámina paso a paso |
| Fallo habiendo marcado «Lo sé» | Esta vez no | Añade: «Marcaste “Lo sé” y no era así. Apúntalo: esto se recuerda muy bien después.» (forma neutra, K102) | Ver la lámina paso a paso |
| Tercer piloto: alarma general | Esta vez no | «Alarma general. La bolsa se queda en 15 monedas (tenía 30). No volverá a caerse en esta caja.» Después, Reme: «¿Bajamos una marcha? El resto de la caja sin alarmas y con ruedas más guiadas.» [Bajar una marcha] [Seguir así] (canon d.3) | Ver la lámina paso a paso |
| Fallo con silenciador | Esta vez no | «El silenciador ha evitado la alarma.» Sin piloto; el silenciador se gasta [usuario FP13, regla 3]. La explicación es la completa, como en cualquier fallo, y la rueda vuelve con otra variante (K30) | Ver la lámina paso a paso |
| Acierto con silenciador [usuario FP13, regla 3] | La rueda encaja | Como el acierto sin él, con la línea «El silenciador se ha gastado.» Se celebra el acierto, no la pérdida; cuenta como acierto normal, no como acierto con pistas (motor de retos §2.6) | Siguiente rueda |
| Casi con silenciador [usuario FP13, regla 3] | Casi | Como el «casi»: sin piloto. El silenciador se gasta igual, porque se ha probado la combinación | Ver la lámina paso a paso |
| Casi (T03 y otros de dos pasos) | Casi | «Casi. Has visto que no compila, pero el motivo es otro: ...» Sin piloto (K34) | Ver la lámina paso a paso |
| No lo sé todavía | Vamos a mirarlo | «Mejor decirlo que adivinar. Vamos a mirarlo juntos.» Sin piloto | Ver la lámina paso a paso |
| Pánico (compila, se detiene) | Se detuvo al ejecutar | Parte de la inspectora (P11) | Ver la lámina paso a paso |
| Segundo fallo seguido en el mismo concepto | Esta vez no | Además, Reme: «Mira, esto se ve mejor así.» (lámina con el código del reto, ejemplo resuelto y reto de completar, sin alarma; **refuerzo de Reme**, K07) | Ver el refuerzo de Reme |
| Fallo en la última rueda de la caja | Esta vez no | «Esta rueda vuelve ahora, con otro código.» | Ver la lámina paso a paso; el secundario es «Volver a intentarlo» (b.9) |

Las cifras siguen la economía del canon (d.4 a d.6) en una caja fuerte de Oficial (15 monedas por
rueda) y se recalibran con pruebas de juego. En la caja del distrito, la alarma general suena a
timbre (o a campanilla suave, o solo se ve, según Ajustes → Sonido → «Alarma de la caja del
distrito»). En Aprendiz los pilotos se encienden pero no cuestan nada, y el texto lo dice: «Ha
saltado la alarma. En Aprendiz no cuesta nada: es solo un aviso.» La propuesta anterior («Tres
fallos seguidos en la sesión: bajar una marcha») queda sustituida por la regla del canon: Reme
propone «Bajar una marcha» tras la alarma general.

**Foco y anuncios.** Al aparecer, el foco va al veredicto (`h2` con `tabindex="-1"`) y la región
`aria-live` anuncia: «La rueda encaja. +15 monedas a la bolsa.» o «Esta vez no. Ha saltado la
alarma. Alarmas: 2 de 3.». El orden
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
│  O encarga una taquilla gemela: guardar(botin.clone()). Funciona, pero copia los datos.        │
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
│  Este mensaje es de rustc 1.100. En tu versión puede cambiar alguna palabra.                  │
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
- El ajuste «Mensaje original de `rustc`» (Juego) tiene tres valores: **Plegado** (por defecto),
  Desplegado y Al lado de la traducción. **Las 10 primeras fichas del juego salen desplegadas y
  anotadas**, sea cual sea el ajuste (canon K61 y d.14).
- Atajo `O`: ver el mensaje original (K57).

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
│  Manivela   [ Al principio ] [ Paso atrás ] [ Paso adelante ] [ Hasta el final ]                  │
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
│ │                                  │ │ al principio,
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
 │ ═╭───╮═  │   │ ═╭───╮═  │     │  ╭───╮   │       │      ╱│░ luz ░     │ +150  │░░░░   de la caja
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
- La región `aria-live` anuncia una sola vez el resultado: «Caja del distrito abierta. Botín: 150 monedas.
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

**Objetivo.** Ver qué se ha ganado y qué se ha aprendido, y decidir con calma si seguir: es un
punto de parada natural, con «Siguiente caja» y «Volver al plano» al mismo peso y sin cuenta atrás.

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
│  (bocadillo) Reme: «La rueda que volvió es la que más se te va a quedar. Palabra de telegrafista.»│
│                                                                                                  │
│  [ Siguiente caja ]   [ Volver al plano ]        Repasar las ruedas de esta caja                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

Las cifras siguen la economía del canon (d.6 y d.7) y se recalibran con pruebas de juego: 5 ruedas
de caja fuerte a 15 monedas (75), una fallada que volvió al 40 % (6), una con estetoscopio al 75 %
(11), prima del 10 % por una alarma, y 10 de oficio por rueda más 20 por abrir la caja. «Ganzúa
fina» es el nombre del rango 6 (excepción de b.10). La placa usa el nombre propio de la caja (K92).

**Móvil.** Una columna con el mismo orden; botones al final.

**Interacciones.** «Repasar las ruedas de esta caja» despliega la lista de ruedas con su resultado
y un enlace a la explicación de cada una (para volver a leerla, sin volver a jugarla). La barra de
botín (CMP-05) muestra la composición (ganado, perdido por alarmas, perdido por pistas, prima), no
solo el total.

**Estados.** Sin insignia nueva: no aparece ese bloque (sin «Ninguna insignia»). Con rango nuevo:
bloque «Nuevo rango: Oído de estetoscopio» con el carné. Caja repetida: «Caja repetida: 25 % del
botín, sin prima.» Caja tras «Bajar una marcha»: «Terminada con una marcha menos: las ruedas
guiadas dieron la mitad de botín. Tus llaves se cuentan igual.»

**Textos.** «Caja abierta», «Botín de la caja: 68 monedas de 94 posibles», «Siguiente caja»,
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
│  ╰────────────────────────────────────────────────────╯   Para dorarlo, pule las 9 llaves.        │
│                                                           Llevas 2.                              │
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

**Sin rango del distrito** [canon K38]: el pestillo dorado ocupa su lugar. En el último distrito,
el botón principal pasa a «Ir al Banco Central».

**Última parada publicada** [usuario U05]. En el distrito que cierra lo publicado (el Mercado de
Pesos y Medidas en la `v0.1`), la línea «Se abre: …» y el botón «Ir a …» se sustituyen por un texto
sin fechas («Aquí termina la primera noche…») y [Volver al plano] (K109). Texto exacto en el plan
maestro 4.8.2.

---

### P16 Llavero (dominio y repaso espaciado)

**Objetivo.** Ver qué conceptos dominas, cuáles piden repaso y qué falta para pulir cada llave. Es
la puerta del repaso. Tiene ruta propia (`/llavero`) y además es una pestaña del expediente
(canon K67).

**Modelo visual.** Una **llave por concepto** (148), colgada de un **aro por parada** (16). La
**talla** dice cuánto la dominas y el **óxido** dice si toca repasarla: son dos cosas distintas que
se dibujan a la vez (canon K66, d.8). Los **dientes** codifican la caja de Leitner de sistemas:
es información real, no adorno.

| Estado interno (caja de Leitner) | Llave | Texto que la acompaña |
|---|---|---|
| 0, sin ningún acierto | **En bruto**: lisa, sin dientes | «En bruto. Aún no la has trabajado.» |
| 1 a 3 | **Tallada** con 1, 2 o 3 dientes | «Tallada: 2 de 3 dientes. Repaso el jueves.» |
| 4 o 5 sin las condiciones de dominio | Tallada, 3 dientes | «Tallada: 3 de 3 dientes. Para pulirla, acierta con otro tipo de reto otro día.» |
| 4, dominada | **Pulida**: latón con brillo | «Pulida. Repaso dentro de 16 días.» |
| 5, dominada | **Consolidada**: pulida y con el grabado del distrito | «Consolidada. Repaso dentro de 35 días.» |
| Estuvo pulida alguna vez | Estrellita grabada en la cabeza (no se pierde nunca) | «Esta llave estuvo pulida el 3 de enero.» |

| Óxido | Cuándo | Dibujo | Texto |
|---|---|---|---|
| Ninguno | Al día; si toca hoy, etiqueta «Toca hoy» | Limpia | (nada) |
| Leve | Retraso de 1 día hasta el intervalo de su caja | Puntitos en la punta | «Empieza a oxidarse: tocaba hace 2 días.» |
| Medio | Retraso de hasta el doble del intervalo | Manchas | «Oxidada: tocaba hace 9 días.» |
| Fuerte | Más del doble del intervalo; los dientes siguen viéndose | Manchas grandes | «Muy oxidada: tocaba hace 40 días. Un repaso la deja como nueva.» |

El óxido **nunca baja nada** (ni la talla, ni monedas, ni oficio, ni rango): solo pide repaso. Usa
el color decorativo herrumbre **más una textura granulada y el texto**.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Llavero ╮                                                           [ Volver a la portada ]     │
│ ╰─────────╯                                                                                       │
│  21 llaves pulidas de 148. 3 piden repaso: unos 4 minutos.                [ Repasar ahora ]       │
│  Mostrar (•Todas )( Piden repaso )( Por pulir )( En bruto )                Ver como tabla         │
│  ╭─ aro 1: Barrio de los Casilleros. 7 pulidas de 9 ─────────────╮ ╭─ Copy y clone ────────────╮ │
│  │ (llave) let           (llave) mut          (llave) const      │ │ Parada 5, El Puerto       │ │
│  │ pulida                pulida ★             tallada, 3 de 3    │ │ La fotocopia y la taquilla│ │
│  │ (llave) shadowing                                             │ │ gemela. En Rust: Copy y   │ │
│  │ empieza a oxidarse                                            │ │ clone().                  │ │
│  ╰───────────────────────────────────────────────────────────────╯ │ Tallada: 2 de 3 dientes.  │ │
│  ╭─ aro 5: El Puerto. 0 pulidas de 9 ────────────────────────────╮ │ Oxidada: tocaba hace 9    │ │
│  │ (llave) Dueño único   (llave) Mover     (llave) Copy y clone ◀ │ │ días.                     │ │
│  │ tallada, 2 de 3       tallada, 1 de 3   oxidada                │ │ Aciertos limpios en 1 tipo│ │
│  │ (llave) Liberar (drop)                                        │ │ de reto y en 2 días.      │ │
│  │ en bruto                                                      │ │ Ojo: dos veces supusiste  │ │
│  ╰───────────────────────────────────────────────────────────────╯ │ que un String se copia.   │ │
│  ┆ aros 6 a 15 (las paradas cerradas muestran sus llaves en bruto) │ [ Repasar esta llave ]    │ │
│                                                                     │ Practicar una llave       │ │
│                                                                     │ Ver el apunte del Cuaderno│ │
│                                                                     ╰───────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil.** Aros plegables (el de la parada actual, abierto); tocar una llave abre su detalle a
pantalla completa. «Repasar ahora» fijo abajo si hay llaves que piden repaso.

**Interacciones.** Cada aro es una sección con encabezado; cada llave, un botón con nombre
accesible completo («Copy y clone: tallada, 2 de 3 dientes, oxidada»). «Ver como tabla» muestra
concepto, parada, talla, óxido, próxima fecha de repaso y aciertos limpios por tipo. «Repasar esta
llave» lanza el repaso filtrado a esa llave; «Practicar una llave» abre la mesa de trabajo (P08.18)
con esa llave elegida.

**Estados.** Al empezar, las 148 llaves están en bruto: «Tus llaves están todavía en bruto. Cada
concepto que practiques irá tallando la suya.» [Ir a la Estación del Norte]. Sin llaves que pidan
repaso: el resumen dice «Todas tus llaves brillan» y no hay botón de repaso. Todas pulidas:
«Llavero completo».

**Movimiento reducido.** Las llaves no se balancean en ningún nivel (sería movimiento sin
motivo). Al pulir una llave en el resumen del repaso: un único destello del metal (Completas),
cambio directo (Reducidas y Mínimas).

---

### P17 El trabajito de la noche (repaso)

**Objetivo.** Un repaso corto y mezclado (hasta 10 ruedas, de 8 a 12 minutos) que desoxida llaves.
Por defecto entran 8 llaves (ajustable de 4 a 15) y hasta 2 ruedas nuevas de la parada en curso
(canon d.8).

**Pantalla.** Es P08 con estas diferencias:

- Placa: «El trabajito de la noche» y «Rueda 3 de 10».
- En lugar de las ruedas de una caja, la tira de **llaves que se repasan** (CMP-07 en tamaño pequeño),
  con la actual marcada.
- El **cuaderno está cerrado** durante el repaso (práctica de recuperación), deshabilitado con su
  motivo visible.
- **Sin alarmas.** Botín: 8 por rueda y 20 al terminar (canon d.6).
- No hay apertura: al terminar, el resumen (P17.1).
- Si vencen más llaves que el límite: «Hoy, 8 llaves. Las otras 6 esperan sin prisa.»
- «Repasar aquí», desde una parada o una llave, filtra el repaso (`/repaso?parada=5`).

**P17.1 Resumen del repaso** (`/repaso/resumen`, canon K107).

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

**Estado vacío** («Noche libre»): «Todas tus llaves brillan. Vuelve mañana o sigue el golpe.»
[Seguir el golpe] y, sin insistir, «Practicar una llave» (lleva a P08.18).

**Sin rachas** [canon K36]. Solo **noches trabajadas**: un total de días con un repaso terminado
que **nunca baja**. No hay días seguidos en ninguna pantalla ni ajuste para mostrarlos. Las
palabras del repaso nunca culpan: «6 llaves piden repaso. Unos 7 minutos.», nunca «¡No dejes que
se oxide!».

---

<a id="p18-insignias-vitrina"></a>

### P18 Insignias (el estuche)

**Objetivo.** Ver las insignias conseguidas y qué hay que hacer para las demás. En la interfaz se
llaman **insignias** y viven en el **estuche**, nunca «logros» ni «vitrina» (canon K16). El ancla
antigua de esta ficha se conserva para los enlaces que llegan aquí.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Insignias ╮   9 de 116 en el estuche     Mostrar (•Todas )( Conseguidas )( Por conseguir )     │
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
bidimensional). Cada insignia: «Manos limpias, plata, conseguida» o «Ojo de tasador, latón, por
conseguir: termina el Mercado de Pesos y Medidas». Las bloqueadas muestran su condición tal cual y,
si se puede contar, «6 de 10»; las **secretas**, solo «Insignia secreta: sigue jugando» (tras el
final, una pista de una línea).

**Metales** (canon d.11): **hierro** (primeros pasos y hábitos comunes), **latón** (distritos y
hábitos sostenidos), **plata** (maestría) y **pan de oro** (secretas y las dos del final). El metal
siempre va escrito y lleva una marca de forma en el aro (liso, un filete, moleteado, doble filete
con estrella, K104): el brillo no es el único indicador. **Nunca se muestra un porcentaje de
jugadores** que la tienen (K47, K112): el metal dice su papel.

**Catálogo.** El de sistemas §6: 118 insignias en la 1.0 (12 en el MVP y 40 en la alfa). Con el
contrarreloj apagado se ven 116 en escritorio y 109 en la web. **Encabezados** del estuche con
nombres del mundo (K107): «Del golpe», «De oficio», «De maestría», «De aguante», «De calle», «De
mirón», «Secretos» y «De colección». Forma por categoría: escudo (distritos), círculo (las demás) y
rombo (secretas, el único uso del rombo, K106). El boceto de arriba es anterior: el estuche se
ordena por esos encabezados (composición en el plan maestro 4.9.3).

**Estado vacío.** «Aún no tienes insignias. La primera se gana al abrir tu primera caja en la
Estación del Norte.» [Ir a la Estación del Norte].

---

### P19 Expediente (estadísticas y progreso global)

**Objetivo.** Saber cómo vas y qué hacer para mejorar, sin compararte con nadie.

**Forma.** Un **expediente de la Jefatura**: hoja con renglones, cada métrica en su renglón con su
cifra escrita, una barra cuando ayuda y **una acción sugerida**. Nada de mosaico de cifras grandes
con iconos (el *default* de panel de control).

Cuatro pestañas: **Resumen**, **Llavero** (P16), **Insignias** (P18) y **Diario**
(`/expediente/diario`, solo los días jugados, sin calendario ni mapa de calor que marquen huecos).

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

El rango es uno de los 12 del canon (d.7), con el oficio que falta para el siguiente; «Ganzúa
fina» es el rango 6 (excepción de b.10). **Noches trabajadas** y **golpes del día** son totales que
nunca bajan: no hay rachas ni días seguidos (K36).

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

**Pestañas** (CMP-12): **Apuntes** (un apunte por concepto practicado, con su ejemplo y las ideas que
se te resistieron), **Glosario** (término real, en el juego, definición de una línea, término en
inglés, enlace al Libro), **Láminas** (el libro de metáforas: el vocabulario visual de la dirección
§6.2, con cada lámina reproducible y lo que la metáfora **no** dice), **Artículos del Escribano**
(cada código de error del temario con su explicación, ejemplo y cuántas veces lo has visto; 47 en
total, canon d.1), **Ideas a revisar** (las concepciones erróneas detectadas) y **Sellos** (el
álbum del golpe del día, P08.19). Las dos últimas las añade el canon (b.5); el boceto de abajo solo
muestra las cuatro primeras. «Láminas» es el nombre de la pestaña del Cuaderno, sin otros nombres
(K18).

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

<a id="p21-mercado-de-el-tuerto-pistas"></a>

### P21 El carrito del Tuerto (pistas)

**Objetivo.** Pedir ayuda graduada sin salir de la rueda y sin tapar el código. Se llama
**carrito** para no confundirlo con **el mercado** de cosméticos (P34) [canon K68]. El ancla
antigua de esta ficha («Mercado de El Tuerto») se conserva para los enlaces que llegan aquí.

**Escritorio.** Panel lateral derecho, no modal, sobre la zona B (el carrito se despliega como una
caja de herramientas). El dial se acopla a la zona C mientras el carrito está abierto. Ejemplo en
una caja fuerte de El Puerto, en dificultad Oficial (15 monedas por rueda):

```
╭─ El carrito del Tuerto ──────────────────────────────────╮
│ (retrato) El Tuerto: «Psst. ¿Atascado? Yo vendo pistas,  │
│ no milagros.»                                            │
│ Esta rueda da 15 monedas. Las pistas se pagan con una    │
│ parte de ellas, nunca con tu monedero.                   │
│                                                          │
│ 1 Estetoscopio                                           │
│   Te dice qué concepto está en juego y qué preguntarte.  │
│   El Tuerto se queda 4 de las 15 monedas (la cuarta      │
│   parte).                                                │
│   [ Usar el estetoscopio ]                               │
│ 2 Rayos X                                                │
│   Marca las líneas que deciden y abre la lámina justo    │
│   antes de la línea conflictiva.                         │
│   Se queda 8 de las 15 (la mitad).                       │
│   Disponible después del estetoscopio.                   │
│ 3 Chuleta                                                │
│   Un caso parecido, no igual, resuelto y comentado.      │
│   Se queda 11 de las 15 (tres cuartas partes).           │
│   Disponible después de los rayos X.                     │
│                                                          │
│ Silenciador (en el bolsillo: 1 de 3)                     │
│   Si esta combinación falla, no se enciende piloto.      │
│   Se gasta al probar, aciertes o falles. La rueda        │
│   volverá igual, con otro código.                        │
│   [ Poner el silenciador ]                               │
│   [ Comprar un silenciador por 30 ]                      │
│                                                          │
│ La explicación completa llega siempre al final, con      │
│ pistas o sin ellas.                [ Cerrar el carrito ] │
╰──────────────────────────────────────────────────────────╯
```

Los números 1, 2 y 3 son el orden obligatorio de la escalera (temario §4.2): información real.
Los botones de las pistas 2 y 3, cuando están disponibles, dicen «Mirar con rayos X» y «Ver la
chuleta» (canon b.9). Las cifras se redondean como las calcule el núcleo (sistemas §3.9).

**Lo que cuesta** (canon d.5 y K33): una parte del botín de **esta rueda** según la dificultad,
dicha en monedas y en fracción («El Tuerto se queda 4 de las 15 monedas de esta rueda (la cuarta
parte)»). Nunca sale del monedero.

| Dificultad | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|
| Aprendiz | Gratis | El Tuerto se queda la cuarta parte | Se queda la mitad |
| Oficial | Se queda la cuarta parte | Se queda la mitad | Se queda tres cuartas partes |
| Maestro | Se queda el 40 % | Se queda el 65 % | Se queda el 85 % |

**Móvil.** Hoja inferior modal de hasta el 70 % de la altura, con el mismo contenido; el código
queda visible y oscurecido detrás.

**Reglas que la interfaz hace visibles.**

- **El Tuerto nunca fía** [canon K08]: con el monedero a cero, todo sigue disponible, porque el
  coste sale de la rueda. La frase «Aquí no se fía, colega» solo existe en el mercado de cosméticos (P34).
- **Ninguna pista elimina opciones** [K31] y la chuleta nunca resuelve este reto [K32]: quien
  quiera ver la solución pulsa «No lo sé todavía».
- **Silenciador** [K30]: 30 monedas, hasta 3 en el bolsillo, se pone **antes** de probar. Si esa
  combinación falla, no se enciende piloto, pero la rueda vuelve con otra variante como en un fallo
  normal, su botín baja igual y, para el dominio, es un fallo. Solo protege la prima de la caja y
  la bolsa. **Se gasta al probar la combinación, acierte o falle**; un «casi» también lo gasta, y
  «No lo sé todavía» no lo gasta: sigue puesto [usuario FP13, regla 3]. Solo se ofrece en ruedas
  que pueden encender piloto, y en Aprendiz no se ofrece (allí las alarmas no cuestan nada).
  Dentro de una caja, el carrito solo vende el silenciador; el resto está en el mercado (P34).
- **Ofrecer pista**: en Oficial, tras 2 fallos o 3 minutos; en Aprendiz, tras 1 fallo o 90
  segundos; en Maestro, nunca. El juego ofrece; nunca abre una pista sin que se pida.
- **Sin pistas** en la ronda del sereno (P08.17) y **gratis** en la mesa de trabajo (P08.18).

**Dónde aparece cada pista usada.**

| Pista | Dónde se ve | Ejemplo |
|---|---|---|
| Estetoscopio | Bocadillo fijo del Tuerto bajo el enunciado (zona C) | «Escucha: esta cerradura va de préstamos. Mira qué pases hay vivos en la línea 4.» |
| Rayos X | Líneas decisivas marcadas en la zona A (barra de latón de 3 px en el margen, no solo color de fondo) y la lámina abierta en la zona B, parada justo antes de la línea conflictiva | «Mira a través. Ahí, en la línea 4. ¿Ves cuántos pases hay vivos?» |
| Chuleta | Ficha de papel doblado en la zona B con el caso parecido resuelto | «Esto es de otra caja, ¿eh? Parecida, no igual. Si la entiendes, la tuya se abre sola.» |
| Silenciador | Icono junto a la placa y línea bajo el botón principal | «Silenciador puesto: si esta combinación falla, no se enciende piloto. Se gasta al probar.» |

**Estetoscopio gratis tras 3 minutos sin responder** (sistemas §3.9): aviso no modal dentro de la
zona C, sin sonido insistente: «¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.» [Usar
el estetoscopio gratis] [Ahora no]. Solo una vez por rueda. No es un temporizador: no cambia nada
si se ignora.

**Accesibilidad.** Panel `role="complementary"` con `aria-labelledby` al título; al abrirse, el foco
va al título; `Escape` lo cierra y devuelve el foco a «Pedir pista al Tuerto». Las pistas aún no
disponibles son texto (no botones deshabilitados), con la condición escrita.

---

### P22 Ajustes

**Objetivo.** Ajustar presentación, sonido, juego y datos, viendo el efecto al momento.

**Secciones** (canon K65 y d.14; detalle de cada ajuste en §7.1): Aspecto, Lectura, Movimiento,
Sonido, Juego, Tu perfil, Accesibilidad, Tus datos, Taller (solo escritorio) e Información.
«Accesibilidad» reúne además los ajustes de otras secciones más usados para accesibilidad (los
mismos controles, no copias).

**Escritorio.**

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

**Tus datos e Información y los datos de uso** [usuario U04]. Si la compilación los trae, Tus
datos tiene el interruptor «Compartir datos de uso» (por partida, **No** por defecto, desde los 16
años) con los enlaces «Ver lo que se ha enviado» (P38) y «Privacidad» (P37); encenderlo sin haber
visto la pregunta abre la misma pregunta en un diálogo, y apagarlo no pide confirmación. En
Información, Privacidad dice: «Sin cuentas. Tu partida se guarda solo en este equipo. Los datos de
uso solo se comparten si tú lo eliges (ahora: No).» [Leer la política de privacidad] (K110). Diseño
completo en el plan maestro 4.11.1 y 4.11.8; no se repite aquí.

**Móvil.** Lista de secciones y, al tocar, la sección a pantalla completa con «Volver a Ajustes». La muestra en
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
música baja 8 dB mientras está abierta. «Volver al plano» no pide confirmación (no se pierde nada,
D4 y K56); si hay una combinación elegida sin probar, avisa en la propia pausa: «Tu combinación sin
probar no se guarda». Es la única excepción: fuera de la pausa, salir con una combinación sin
probar abre P27-2 (K101). No existe «Guardar y volver al plano» (K55). Los valores de los ajustes
rápidos son los del canon d.14 (modo de color con cuatro valores, animaciones «Como el sistema»,
volumen general al 80 %).

---

### P24 Créditos

**Objetivo.** Reconocer a quien hizo el juego y cumplir las licencias (fuentes OFL, sonidos,
bibliotecas, Ferris CC0, traducción del Libro).

**Contenido.** Secciones con encabezados: Quién lo ha hecho; Personajes y mundo; Arte 2D y 3D;
Música y sonido (con autor, licencia y enlace de cada recurso de terceros); Fuentes (Besley,
Archivo, Recursive, Atkinson Hyperlegible Next, con su OFL); Bibliotecas (Svelte, Tauri, CodeMirror,
bits-ui, wasmtime...); El Libro de Rust en español; Agradecimientos; **Modo clásico** (el enlace
«Jugar al modo clásico (terminal)», que abre `https://revientacajas-terminal.joseardiles.online` en
otra pestaña [usuario U05]). Al final, el ASCII del juego original como homenaje (`aria-hidden="true"` con
el texto alternativo «Dibujo en ASCII de la caja del juego original de terminal»).

**Esta versión** [usuario U05]. Hasta la 1.0, Créditos empieza con el apartado «Esta versión»
(ancla `#esta-version`, a la que lleva la placa «Versión temprana 0.1» de la portada): qué paradas
trae la versión publicada, que la partida se guarda solo en este equipo y sigue al actualizar, y el
botón «Jugar al modo clásico (terminal)». Sin fechas, ni «beta» ni «alfa» (K108). Texto de la
`v0.1` en el plan maestro 4.11.3.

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

**Indicador del taller en la barra superior:** piloto verde circular «Taller listo», piloto ámbar
con reloj «Compilando» (un estado ocupado, no un aviso, K106) y octógono rojo «Taller sin
preparar».

**En la web** no hay taller: la portada lleva a «Versión de escritorio» (P33) y la trastienda
muestra el taller con un candado (P35).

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
| P27-1 | Borrar mi progreso (la partida activa) | ¿Borrar esta partida? | Pasará a «Partidas borradas» y podrás recuperarla durante 30 días. Después se borrará para siempre. Si quieres guardar una copia, exporta antes tu progreso. (K101.) Si la partida compartió datos de uso [usuario U04], lleva además la casilla «Borrar también lo enviado», marcada (plan maestro 4.11.5 y 4.11.8) | [Borrar mi progreso] [Mantener mi progreso] + enlace «Exportar progreso» |
| P27-2 | Salir con una combinación elegida sin probar | ¿Salir sin probar tu combinación? | Tu combinación no se guardará. Las ruedas que ya alineaste se quedan como están. (Es el único texto de salida; la pausa avisa en línea, K101.) | [Salir sin probar] [Seguir en la caja] |
| P27-3 | Sustituir la partida al importar | ¿Sustituir la partida de Gato? | La partida actual (3 distritos) se cambiará por la del archivo (5 distritos). En escritorio guardamos una copia de la actual. | [Sustituir mi partida] [Mantener mi partida] |
| P27-4 | Borrar una partida | ¿Borrar la partida de Lince? | Se borrarán sus 2 distritos, sus insignias y su llavero de este equipo. Podrás recuperarla durante 30 días desde Ajustes, Tus datos. | [Borrar la partida de Lince] [Mantener la partida] |
| P27-5 | Restaurar una etapa del taller | ¿Restaurar la etapa 01? | Se perderán tus cambios en la copia de trabajo. El repositorio no se toca. | [Restaurar el original] [Mantener mis cambios] |
| P27-6 | Abrir el Playground | Vas a salir del juego | Tu código se abrirá en play.rust-lang.org, el servicio del proyecto Rust, en otra pestaña. | [Abrir el Playground] [Quedarme aquí] |
| P27-7 | Preparar el taller | ¿Preparar el taller? | Se ejecutará `rustup target add wasm32-wasip1`. Descarga unos megas y no cambia nada más de tu Rust. | [Preparar el taller] [Ahora no] |
| P27-8 | Saltar la escena del giro (primera vez) | ¿Saltar el final de la historia? | Podrás verla después desde el cuaderno. | [Saltar la escena] [Seguir viéndola] |
| P27-9 | Comprar en el mercado (si «Confirmar las compras» está activo, que es lo de serie) | ¿Comprar el esmalte Cobalto? | Cuesta 450 monedas. Te quedarán 90. Mientras no salgas del mercado, puedes devolverlo. | [Comprar el esmalte] [Seguir mirando] |
| P27-10 | Vaciar las partidas borradas | ¿Vaciar las partidas borradas? | Se borrarán para siempre las 2 partidas que esperan aquí. No se puede deshacer. (El único sitio con esta frase, K101.) | [Vaciar para siempre] [Mantenerlas 30 días] |
| P27-11 | Borrar lo enviado (datos de uso) [usuario U04] | ¿Borrar lo enviado desde esta partida? | Texto en el plan maestro 4.11.5. | [Borrar lo enviado] [Mantener lo enviado] |

En los botones destructivos se usa el **granate** de esmalte con texto marfil (8,35:1 de noche y 6,92:1 de día) y el icono
de octógono; nunca se distinguen solo por color.

---

### P28 Errores del sistema

**Anatomía común.** Panel dentro de la región afectada (no pantalla roja completa), icono de forma
(octógono para error, triángulo para aviso), **qué ha pasado** en negrita, **por qué** y **qué
hacer**, con los botones de la salida. Sin disculpas vagas ni «Algo salió mal».

| Id | Situación | Texto | Acciones |
|---|---|---|---|
| P28-1 | Navegador sin WebAssembly o muy antiguo | **Este navegador no puede abrir el juego.** Revientacajas necesita WebAssembly, que traen Edge, Chrome, Firefox y Safari actuales. Actualiza tu navegador o prueba con otro. | [Ver cómo actualizar] [Jugar al modo clásico (terminal)], que abre `https://revientacajas-terminal.joseardiles.online` en otra pestaña [usuario U05] |
| P28-2 | No se pudo cargar el contenido de un distrito | **No se ha podido cargar El Puerto.** La conexión se cortó mientras descargaba sus cajas. Tu progreso está a salvo. | [Volver a intentarlo] [Volver al plano] |
| P28-3 | Sin conexión en la primera visita | **Necesitas conexión la primera vez.** Después de la primera visita, el juego funciona sin internet. | [Volver a intentarlo] |
| P28-4 | Guardado dañado | **Tu partida guardada no se puede leer.** Puede que el archivo se cortara al guardar. Hemos recuperado la última copia buena, del jueves a las 22:40. (Web, sin copia: «Si tienes una copia exportada, impórtala. Si no, puedes empezar de cero».) | [Seguir con la copia recuperada] [Importar progreso] [Empezar de cero] |
| P28-5 | El núcleo no pudo comprobar la respuesta | **No se ha podido comprobar tu combinación.** El juego ha tenido un fallo interno. Tu combinación sigue elegida. Si se repite, recarga la página: no pierdes nada de lo guardado. | [Volver a intentarlo] [Recargar el juego] |
| P28-6 | No se puede guardar | **No se ha podido guardar tu progreso.** El navegador no permite guardar datos en esta ventana (pasa en modo incógnito). Abre el juego en una ventana normal o usa «Exportar progreso» para llevarte una copia. | [Exportar progreso] |
| P28-7 | Archivo de importación inválido | **Este archivo no es una partida de Revientacajas.** Elige un archivo .json exportado desde el juego. | [Elegir otro archivo] [No importar] |
| P28-8 | Partida de una versión más nueva | **Esta partida es de una versión más nueva del juego.** Actualiza el juego y vuelve a importarla. | [Buscar actualización] (escritorio) [No importar] |
| P28-9 | Taller: compilación demasiado larga | **La compilación ha tardado más de 20 segundos y la hemos parado.** Puede que el equipo esté ocupado. Cierra otros programas y vuelve a compilar. | [Compilar y probar] |
| P28-10 | Taller: programa que no termina | **Tu programa llevaba demasiado tiempo ejecutándose y lo hemos parado.** Suele pasar con un `loop` que nunca llega a `break`. Revisa la condición de salida de tus bucles. (El mensaje dice los segundos reales del límite, 1,8 de reloj [medido en S2]; K42.) | (el editor sigue disponible) |
| P28-11 | Taller: memoria o salida excesiva | **Tu programa ha usado más de 64 MB de memoria y lo hemos parado.** / **Tu programa ha escrito más de 64 KB; mostramos el principio.** | — |
| P28-12 | Actualización (escritorio) | Aviso (no error): «Hay una versión nueva: 1.3.0. Se instalará al cerrar el juego.» Fallo: **No se ha podido descargar la actualización.** Seguirás con la versión 1.2.0; lo intentaremos la próxima vez. | [Instalar al cerrar] [Ahora no] |
| P28-13 | Ruta que no existe | **Esta página no existe en Herrumbre.** Puede que el enlace esté mal copiado. | [Ir al plano] [Ir a la portada] |
| P28-14 | No hay partida en este navegador (por ejemplo, Safari la borró tras 7 días sin abrir el juego) | **No encontramos tu partida en este navegador.** Texto completo en el plan maestro 4.11.6. | [Importar una copia] [Empezar de cero] |
| P28-15 | No se pudo borrar lo enviado (datos de uso) [usuario U04] | **No se ha podido borrar lo enviado.** Texto completo en el plan maestro 4.11.6. | [Volver a intentarlo] [Volver a Ajustes] |

En P28-5 y P28-2 el foco va al título del error y se anuncia con `role="alert"`.

---

### P29 Estados vacíos (catálogo)

Cada estado vacío es una **invitación a actuar**: qué habrá aquí y cómo conseguirlo, con un botón
que lleva al sitio.

| Pantalla | Texto | Acción |
|---|---|---|
| Insignias | Aún no tienes insignias. La primera se gana al abrir tu primera caja en la Estación del Norte. | [Ir a la Estación del Norte] |
| Llavero | Tus llaves están todavía en bruto. Cada concepto que practiques irá tallando la suya. | [Ir a la Estación del Norte] |
| Repaso sin pendientes | Todas tus llaves brillan. Vuelve mañana o sigue el golpe. | [Seguir el golpe] |
| Cuaderno, apuntes | Tu cuaderno está en blanco. Cada concepto que aprendas se apuntará aquí solo, con su ejemplo. | [Seguir el golpe] |
| Cuaderno, búsqueda | No hay nada con «prestamos» en tu cuaderno. Prueba con otra palabra o mira el glosario completo. | [Ver el glosario] |
| Expediente | Tu expediente está en blanco. Se rellena solo mientras juegas. | [Seguir el golpe] |
| Cuaderno, sellos | Aquí se pegan los sellos del golpe del día. El primero llega al terminar el Barrio de los Casilleros. | — |
| Ideas a revisar | Ninguna por ahora. Cuando una idea se te resista dos veces, aparecerá aquí con un reto para aclararla. | — |
| Avisos recientes | No hay avisos recientes. | — |
| Taller, encargos | Aún no has hecho encargos del taller. El primero es cambiar el apodo en la etapa 01. | [Abrir la etapa 01] |
| Partidas (pared con huecos) | Casillero vacío. | [Nueva partida] |
| Mercado, sección sin piezas a la venta (P34) | El Tuerto todavía no trae género de este tipo. Vuelve cuando llegues a otra parada. [propuesta] | [Volver al plano] |
| Mesa de trabajo sin llaves talladas (P08.18) | Todavía no hay llaves que practicar. La primera se talla en la Estación del Norte. [propuesta] | [Ir a la Estación del Norte] |
| Lo que se ha enviado (P38) [usuario U04] | Todavía no se ha enviado nada desde esta partida. | — |

---

### P30 El golpe del siglo (final)

**Secuencia.** Apertura de la cámara (P13, versión cámara final) → escena del giro (P04, con su
confirmación para saltar) → reto final (P08.13 en escritorio con taller listo; P08.16 en la web o
sin taller, con la invitación a instalar la versión de escritorio) → epílogo (P04) → créditos (P24)
→ portada en estado «juego terminado».

**Detalles.** El reto final se puede dejar a medias y retomar desde el plano (el Banco queda como
parada «En curso»). Las dos versiones de la fase 6 (escritorio y web) dan el **rango 12**, «Llave
maestra de Herrumbre» (o su forma femenina o masculina según el trato; canon d.7, K80). El epílogo
muestra el carné de la banda con ese rango y, después, una estrella de oficio por cada 3000 puntos
por encima de 18 000. La propuesta anterior de 4 rangos («maestro cerrajero» por llaves pulidas)
queda sustituida por los 12 rangos del canon (K39).

---

### P31 Atajos de teclado (diálogo)

Diálogo modal con una tabla por contexto (Todo, Cerradura, Lámina, Editor, Plano), las teclas en
forma de **tecla de baquelita** (Archivo 600, no monoespaciada) y un interruptor «Atajos de una
tecla» que lleva a Ajustes → Accesibilidad (canon d.14 y d.15). Se abre con `?` o `F1` y desde la pausa.

### P32 Avisos recientes

Lista de los últimos 20 avisos breves de la sesión (con su hora y su acción si la tenían:
«Deshacer», «Ver insignia», «Repasar ahora»), para que nada importante dependa de leer un aviso a
tiempo. Se abre desde la pausa.

---

### P33 Versión de escritorio (solo web) [ficha nueva, FP11]

Ruta `/escritorio`; título de la ventana «Versión de escritorio. Revientacajas» (canon b.8; antes
P19 en la hoja de ruta).

**Objetivo.** Explicar sin presión qué añade la versión de Windows y cómo llevarse la partida.

**Contenido y jerarquía.** 1) Qué no hace la web y qué hace el escritorio, en una frase. 2) Qué
añade, en una lista corta. 3) Para qué sistemas es y cuánto ocupa. 4) «Descargar para Windows».
5) Cómo llevarse la partida.

**Entrada.** En la web, desde la portada («Versión de escritorio», en lugar de «Taller», P01), desde
la banda de la variante de montaje (P08.16, «Descargar para Windows»), desde la fila del taller con
candado de la trastienda (P35) y desde el reto final en la web (P30).

**Escritorio (ancho de navegador de escritorio).**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ Versión de escritorio ╮                                            [ Volver a la portada ]     │
│ ╰───────────────────────╯                                                                        │
│  En la web no se compila código. En la versión de escritorio, sí: usa el Rust de tu equipo.      │
│                                                                                                  │
│  Qué añade                                                                                       │
│   El taller: escribe y compila tu propio código, con el Escribano leyendo errores reales.        │
│   Las cajas del distrito y el reto final escritos de verdad, con pruebas.                        │
│   Los encargos de las etapas del repositorio.                                                    │
│   Funciona sin conexión desde que se instala.                                                    │
│                                                                                                  │
│  Para Windows 10 y 11. Ocupa como mucho 60 MB.                                                   │
│  [ Descargar para Windows ]                                                                      │
│  Windows puede avisar de que el programa no es conocido: así se instala igualmente.              │
│                                                                                                  │
│  Llévate tu partida: en Ajustes, Tus datos, «Exportar progreso»; luego, en escritorio,           │
│  «Importar progreso».                                                                            │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Versión de escritorio    │
│ En la web no se compila código. En   │
│ la versión de escritorio, sí.        │
│ Qué añade                            │
│  El taller: escribe y compila.       │
│  Cajas del distrito escritas.        │
│  Encargos de las etapas.             │
│  Sin conexión desde que se instala.  │
│ Para Windows 10 y 11, hasta 60 MB.   │
│ Ábrelo desde un ordenador con        │
│ Windows para descargarlo.            │
│ Llévate tu partida: Ajustes, Tus     │
│ datos, «Exportar progreso».          │
└──────────────────────────────────────┘
```

**Interacciones.**

- «Descargar para Windows» descarga el instalador; su **nombre accesible** dice el nombre y el
  tamaño del archivo (plan maestro 4.10.4). Tamaño máximo: 60 MB, sin descargas tras instalar
  (canon K71, d.17).
- «Exportar progreso» e «Importar progreso» son enlaces a Ajustes → Tus datos (P26).
- El aviso de SmartScreen depende de la firma del instalador: **[abierto]**, decisión U11 (al
  cerrar H4). Mientras no esté firmado, la línea explica que Windows puede avisar.

**Estados.**

| Estado | Qué se ve |
|---|---|
| Web en escritorio | Como el boceto |
| Web en móvil o tableta | Sin botón de descarga; la línea «Ábrelo desde un ordenador con Windows para descargarlo.» [propuesta] |
| App de escritorio | La pantalla no existe: `/escritorio` lleva a la portada [propuesta] |
| Antes de que exista el instalador (hasta H2) | La pantalla no aparece en el menú de la portada; si se llega por enlace: «La versión de escritorio llegará en una próxima versión.», sin fecha (K109) [propuesta] |

**Atajos.** Ninguno propio; `Escape` no hace nada (es una pantalla, no una capa).

**Movimiento reducido.** Pantalla estática: no hay nada que reducir.

**Textos.** «Versión de escritorio», «En la web no se compila código. En la versión de escritorio,
sí: usa el Rust de tu equipo.», «Qué añade», «Para Windows 10 y 11. Ocupa como mucho 60 MB.»,
«Descargar para Windows», «Windows puede avisar de que el programa no es conocido: así se instala
igualmente.», «Llévate tu partida», «Volver a la portada».

---

### P34 El mercado del Tuerto (cosméticos) [ficha nueva, FP11]

Ruta `/mercado`; título de la ventana «El mercado del Tuerto. Revientacajas» (canon b.8). No es el
carrito de las pistas (P21): dos cosas, dos nombres (K68). Reglas de sistemas §3.10 y §8 y canon
d.6.

**Objetivo.** Gastar botín en caprichos que se ven, sin que nada que enseñe cueste dinero.

**Contenido y jerarquía.** 1) Las piezas de la sección elegida, con su precio y su estado. 2) La
vista previa en vivo. 3) El monedero. 4) Los silenciadores en el bolsillo. 5) La línea fija de lo
que no se vende.

**Entrada.** Desde el plano (el carrito plegable del Tuerto, P05) y desde la trastienda (P35). En el
MVP hay un mercado mínimo (K100); el catálogo crece con la historia.

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ El mercado del Tuerto ╮                                      Monedas 540   [ Volver al plano ] │
│ ╰───────────────────────╯                                                                        │
│  (retrato) El Tuerto: «Psst. Género fino. Las pistas te las cobro en la caja; aquí, solo         │
│  caprichos.»                                                                                     │
│  ( Esmaltes del dial )( Placas )( Marcos )( Pañuelos )( Sonidos )( Ferro )( Terciopelos )        │
│  ( Esmaltes de la interfaz )( Obras de Herrumbre )                                               │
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

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ [ Volver ]  El mercado del Tuerto    │
│ Monedas 540                          │
│ El Tuerto: «Psst. Género fino.»      │
│ ( Esmaltes del dial )( Placas ) ›    │
│ ╭ vista previa del dial ──────────╮  │
│ │          (dial con Cobalto)      │ │
│ ╰──────────────────────────────────╯ │
│ Granate          250   Es tuyo       │
│ Azul telégrafo   300   [ Probar ]    │
│ Cobalto          450   [ Probar ]    │
│ Ámbar de sodio   650   Te faltan 110 │
│ [ Comprar el esmalte ]  (el elegido) │
│ Silenciadores: 1 de 3                │
│ [ Comprar un silenciador por 30 ]    │
└──────────────────────────────────────┘
```

**Interacciones.**

- **Secciones** (pestañas CMP-12): esmaltes del dial, placas, marcos, pañuelos, sonidos del dial,
  accesorios de Ferro, terciopelos del estuche, esmaltes de la interfaz y obras de Herrumbre
  (sistemas §8.2).
- **Precios fijos** y un catálogo que **crece con la historia** (la placa «Fundiciones del Puerto»
  aparece al llegar al Puerto). Nada desaparece, nada es «solo hoy» y **nada al azar**: ni sobres
  ni cajas sorpresa.
- **Probar antes de comprar**: «Probar» pone la pieza en la vista previa en vivo (sobre el dial y
  la placa reales), en el modo de color actual, y «Ver de día» o «Ver de noche» cambia el modo de la
  vista previa.
- **Comprar**: el botón dice la pieza («Comprar el esmalte», «Comprar la placa»...) y pide la
  confirmación P27-9 si «Confirmar las compras» está activo, que es lo de serie (d.14): «¿Comprar el
  esmalte Cobalto? Cuesta 450 monedas. Te quedarán 90.» [Comprar el esmalte] [Seguir mirando].
- **Deshacer**: mientras no se salga del mercado, «Devolver al Tuerto» recupera todo el precio.
- **Silenciador**: 30 monedas, como mucho 3 en el bolsillo (d.5); «Comprar un silenciador por 30».
- **Esmaltes de la interfaz** («Azul telégrafo» de noche y «Gris acero» de día): cambian solo las
  tres superficies de fondo, con el contraste verificado (sistemas §8.3).
- **Obras de Herrumbre**: 17 mejoras de 200 a 1000 monedas que se ven en la vista Ciudad.
- Las piezas compradas se equipan aquí mismo o en la trastienda [propuesta: «Ponérmelo ahora»
  tras comprar].

**Estados.**

| Estado | Qué se ve |
|---|---|
| Pieza a la venta | Precio, [Probar] y [Comprar …] |
| No llega el monedero | En lugar del botón de comprar: «Te faltan 110». Al intentarlo, el Tuerto: «Aquí no se fía, colega.» y, debajo, en registro de interfaz: «Te faltan 110 monedas. Un golpe del día da unas 90.» (el único sitio donde se oye esa frase, K08) |
| Ya comprada | «Es tuyo» y, si no está puesta, «Ponérmelo» [propuesta] |
| Se gana con una insignia o un rango | «Se gana con la insignia "Lija fina"»; no se vende |
| Recién comprada, sin salir | [Devolver al Tuerto] junto a la pieza |
| Bolsillo lleno (3 silenciadores) | «Silenciadores en el bolsillo: 3 de 3. No caben más.», sin botón [propuesta] |
| Dificultad Aprendiz | El silenciador no se ofrece (allí las alarmas no cuestan nada) y la línea lo dice [propuesta de texto] |
| Contraste alto o colores para daltonismo | La vista previa enseña la versión accesible de la pieza y lo avisa: «Con contraste alto, el dial usa su esmalte de alto contraste.» |
| Sección vacía | «El Tuerto todavía no trae género de este tipo. Vuelve cuando llegues a otra parada.» [propuesta] |

**Atajos.** Flechas izquierda y derecha entre secciones (CMP-12); flechas arriba y abajo entre piezas;
`Escape` cierra la confirmación; no hay atajos de una tecla propios [propuesta].

**Movimiento reducido.** La vista previa cambia con un fundido de 200 ms (Completas), 120 ms
(Reducidas) o sin transición (Mínimas). Nunca hay animaciones de «oferta».

**Accesibilidad.** Cada pieza es una fila con su nombre, su precio escrito y su estado; la vista
previa tiene su descripción en texto («Dial con el esmalte Cobalto»). El color de una pieza nunca
va solo: siempre lleva su nombre.

**Textos.** «El mercado del Tuerto», «Monedas 540», «Probar», «Comprar el esmalte», «Seguir
mirando», «Devolver al Tuerto», «Es tuyo», «Te faltan 110», «Comprar un silenciador por 30»,
«Silenciadores en el bolsillo: 1 de 3», «Aquí no se vende nada que enseñe: ni pistas, ni láminas,
ni distritos, ni llaves.», «Ver de día», «Volver al plano» (o «Volver a la trastienda» si se entró
desde allí: el botón siempre dice adónde, b.9 [propuesta]). Nunca «Comprar» a secas (canon b.9).

---

### P35 La trastienda [ficha nueva, FP11]

Ruta `/trastienda`; título de la ventana «La trastienda. Revientacajas» (canon b.8). Lugar de la
dirección §2.6 y sistemas §8.5.

**Objetivo.** La base del Jefe, en la Relojería La Puntual: el sitio donde se cambia el aspecto, se
ven los trofeos y se entra a los modos que no son la historia.

**Contenido y jerarquía.** 1) El aspecto (retrato, pañuelo, marco, título, placa) con su vista
previa. 2) Los modos para practicar y jugar. 3) Las pestañas del dial, el estuche, el Cuaderno y los
trofeos.

**Entrada.** Desde la portada («La trastienda», bloque «Tu banda», P01). En el MVP hay una versión
mínima de la trastienda (K100).

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La trastienda ╮                                         Monedas 540   [ Volver a la portada ]  │
│ ╰───────────────╯                                                                                │
│  ( Mi aspecto )( El dial )( El estuche )( El Cuaderno )( Trofeos )                               │
│   ╭ retrato ╮   Pañuelo   (•) Latón  ( ) Estampado de tranvías  ( ) Fileteado                    │
│   │  ▒▒▒▒▒  │   Marco     ( ) Ninguno   (•) Latón cepillado                                      │
│   │ ▒▒  ▒▒  │   Título    [ Con el favor del Escribano ▾ ]                                       │
│   ╰─────────╯   Placa     [ Aprendiz de Ferrán y Cía. ▾ ]                                        │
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

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ [ Volver ]  La trastienda            │
│ Monedas 540                          │
│ ( Mi aspecto )( El dial ) ›          │
│ (retrato)  Pañuelo: Latón ▾          │
│            Marco: Latón cepillado ▾  │
│ Título: Con el favor del Escribano ▾ │
│ Vista previa: noche   Ver de día     │
│ Para practicar y jugar               │
│ La mesa de trabajo                   │
│ [ Practicar una llave ]              │
│ Ver las láminas                      │
│ Jugar en la máquina                  │
│ El taller (escritorio)               │
└──────────────────────────────────────┘
```

**Interacciones.**

- **Pestañas** (CMP-12): Mi aspecto, El dial, El estuche (terciopelos), El Cuaderno (portadas) y
  Trofeos (uno por distrito y el del Banco, en una estantería).
- Los cosméticos son **solo piel** (sistemas §8.1): nunca cambian la dificultad, la información ni
  la legibilidad, ni tocan el código ni los colores con significado. Se ven en vivo en los dos modos
  de color antes de equiparlos y se quitan cuando se quiera. El cambio se aplica al momento, sin
  botón de guardar.
- **Para practicar y jugar**: la mesa de trabajo (P08.18, «Practicar una llave»), las láminas del
  Cuaderno (P20), la máquina del Tuerto (P36), la ronda del sereno (P08.17, solo si está activada)
  y el taller (P25, solo escritorio).
- Los títulos usan la forma neutra por defecto (K102: «Con el favor del Escribano», no «Amigo del
  Escribano»).

**Estados.**

| Estado | Qué se ve |
|---|---|
| Con aspecto de serie | Pañuelo Latón, sin marco, sin título |
| Contraste alto o colores para daltonismo | Los cosméticos de color se sustituyen por su versión accesible y la trastienda lo avisa: «Con contraste alto, el dial usa su esmalte de alto contraste.» |
| Web | La fila del taller lleva un candado y el texto: «El taller compila tu código en tu ordenador. Está en la versión de escritorio. Mientras tanto, cada reto tiene "Abrir en el Playground oficial".», con el enlace a P33 |
| Ronda del sereno apagada (lo de serie) | Su fila no aparece |
| Ronda activada, con menos de 10 llaves pulidas | «La ronda usa llaves pulidas. Te faltan 4.», sin botón |
| Sin llaves talladas | La fila de la mesa de trabajo dice «La primera llave se talla en la Estación del Norte.», sin botón [propuesta] |
| Trofeos, al empezar | Estantería con huecos y la línea «Cada distrito que termines deja aquí su trofeo.» [propuesta] |
| Taller sin preparar (escritorio) | «Ir al taller» lleva a «Preparar el taller» (P25-1) |

**Atajos.** Flechas entre pestañas (CMP-12); `Escape` no sale de la pantalla (no es una capa).

**Movimiento reducido.** La vista previa cambia con un fundido de 200 ms (Completas), 120 ms
(Reducidas) o sin transición (Mínimas). Ferro con accesorio no camina en Mínimas (CMP-27).

**Textos.** «La trastienda», «Mi aspecto», «El dial», «El estuche», «El Cuaderno», «Trofeos»,
«Pañuelo», «Marco», «Título», «Placa», «Vista previa: noche», «Ver de día», «Para practicar y
jugar», «Practicar una llave», «Ver las láminas», «Jugar en la máquina», «Empezar una ronda», «Ir
al taller», «Volver a la portada».

---

### P36 La máquina del Tuerto (modo clásico) [ficha nueva, FP11]

Ruta `/clasico`; título de la ventana «La máquina del Tuerto. Revientacajas» (canon b.8). Modo de
sistemas §5.7 y canon b.7 y d.10.

**Objetivo.** Homenaje al juego de terminal original: una noche con sus reglas, sin tocar el juego
principal.

**Contenido y jerarquía.** 1) La pantalla de la máquina con los intentos y sus marcas. 2) La
combinación y «Probar combinación». 3) El estetoscopio y el silenciador de la máquina. 4) El
monedero y las alarmas de la máquina. 5) El enlace al clásico en la terminal.

**Entrada.** Desde la parada 0. Se entra desde la trastienda («Jugar en la máquina») y desde el
mercado (plan maestro 4.10.3). Sistemas §5.7 la sitúa en el carrito del Tuerto y en el menú de la
portada: **[abierto]** dónde va el acceso (con el canon K68, el carrito es solo de las pistas
dentro de la rueda; esta ficha sigue al plan maestro). La primera caja del prólogo, la **taquilla
de la estación**, usa esta misma interfaz (con 20 monedas fijas para el juego, d.2 y d.6).

**Escritorio.**

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ La máquina del Tuerto ╮       Caja 2 de 5   Monedas de la máquina 60   Alarmas ● ○             │
│ ╰───────────────────────╯                                    [ Volver a la trastienda ]          │
│  ╭─ pantalla de la máquina (pizarra, Recursive) ─────────────────────────────────────────────╮   │
│  │  Intento 3:  4 7 1 9        # ~ . .                                                       │   │
│  │  # cifra en su sitio   ~ cifra que está, pero en otro sitio   . cifra que no está         │   │
│  ╰───────────────────────────────────────────────────────────────────────────────────────────╯   │
│  Tu combinación  ╭────────╮   [ Probar combinación ]                                             │
│                  ╰────────╯   [ Usar el estetoscopio (40) ]   [ Poner el silenciador (30) ]      │
│                               El estetoscopio revela una cifra; el silenciador da 3 intentos más.│
│  Esta máquina tiene su propio monedero: lo que ganes aquí se queda aquí.                         │
│                                                                                                  │
│  El clásico en la terminal    [ Jugar al modo clásico (terminal) ]   Se abre en otra pestaña.    │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Móvil (390).**

```
┌──────────────────────────────────────┐
│ [ Volver ]  La máquina del Tuerto    │
│ Caja 2 de 5   Monedas 60   ● ○       │
│ ╭──────────────────────────────────╮ │
│ │ Intento 3:  4 7 1 9   # ~ . .    │ │
│ ╰──────────────────────────────────╯ │
│ # en su sitio  ~ en otro sitio       │
│ . no está                            │
│ Tu combinación ╭──────╮              │
│                ╰──────╯              │
│ [ Probar combinación ]               │
│ [ Usar el estetoscopio (40) ]        │
│ [ Poner el silenciador (30) ]        │
│ Monedero propio: no pasa al juego.   │
└──────────────────────────────────────┘
```

**Interacciones.**

- **Reglas** (canon d.10, sistemas §5.7): 5 cajas, 60 monedas iniciales, estetoscopio a 40 (revela
  una cifra), silenciador a 30 (+3 intentos), 2 alarmas y te pillan (la policía se queda la mitad de
  las monedas de la máquina). **Dentro de la máquina**, «estetoscopio» y «silenciador» conservan su
  sentido original (canon b.7). Cuántas cifras tiene la combinación y cuántos intentos da cada caja:
  los del juego de terminal original (`src/`), que esta ficha no repite **[abierto]** hasta copiar
  sus cifras en sistemas.
- **Monedero y expediente propios**, con los 4 rangos del juego original; **no da botín** al juego
  principal ni cuenta para el dominio.
- Las marcas `#`, `~` y `.` llevan siempre su leyenda escrita y, para el lector de pantalla, una
  frase: «Intento 3: 4 7 1 9. Una cifra en su sitio, una en otro sitio y dos que no están.»
  [propuesta].
- **El clásico en la terminal** [usuario U05]: en la web, el botón «Jugar al modo clásico
  (terminal)» abre `https://revientacajas-terminal.joseardiles.online` en otra pestaña, y lo dice
  («Se abre en otra pestaña.»); en escritorio, un panel con la orden `cargo run` para la carpeta del
  repositorio y «Copiar orden». Detalle en el plan maestro 4.10.3 y 6.11.5.
- Los textos de los botones de la máquina («Usar el estetoscopio (40)», «Poner el silenciador
  (30)») siguen los verbos de b.9 con el precio de la máquina entre paréntesis [propuesta].

**Estados.**

| Estado | Qué se ve |
|---|---|
| Caja en curso | Como el boceto |
| Caja abierta | «Caja 2 abierta.» y la siguiente; apertura corta del clásico [propuesta] |
| Te pillan (segunda alarma) | «Te han pillado. La policía se queda la mitad: 45 monedas.» [Volver a empezar la noche] [Volver a la trastienda] [propuesta de textos] |
| Noche completa (5 cajas) | Resumen con el monedero de la máquina y el rango del clásico [propuesta] |
| Sin monedas para el estetoscopio o el silenciador | El botón dice el precio y la línea «Te faltan 10 monedas de la máquina.» [propuesta] |
| Taquilla de la estación (prólogo) | Misma interfaz con una sola caja, sin monedero de la máquina; cuenta como caja 1 del prólogo: la placa dice «Caja 1 de 4: La taquilla de la estación» (P08) [usuario FP12, K103; usuario FP13, regla 2] |
| Escritorio | En lugar del enlace, el panel «El clásico en la terminal» con `cargo run` y «Copiar orden» |

**Atajos.** Las cifras se escriben con el teclado en el campo de la combinación; `Intro` prueba;
los atajos de una tecla de la cerradura no actúan dentro del campo.

**Movimiento reducido.** La pantalla de la máquina no se anima; cada intento aparece como una línea
nueva. En Mínimas, sin sonido de teclas [propuesta].

**Textos.** «La máquina del Tuerto», «Caja 2 de 5», «Monedas de la máquina 60», «Alarmas», «Tu
combinación», «Probar combinación», «Usar el estetoscopio (40)», «Poner el silenciador (30)», «Esta
máquina tiene su propio monedero: lo que ganes aquí se queda aquí.», «El clásico en la terminal»,
«Jugar al modo clásico (terminal)», «Se abre en otra pestaña.», «Volver a la trastienda» (o «Volver
al mercado» si se entró desde allí [propuesta]). Nunca «Abrir la terminal» ni «la terminal» a secas
(canon b.11).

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
│ ✓ Hucha 1            4 de 4 ruedas   │
│ ▸ Caja fuerte 2      3 de 5 ruedas   │
│   Caja fuerte 3      sin empezar     │
│   Caja del distrito  bloqueada       │
│ Llaves: 3 talladas; 1 pide repaso    │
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
│ Rueda 4 de 5. Elegiste la opción 1.  │
│ ✕ Esta vez no                        │
│ Ha saltado la alarma.                │
│ Alarmas: 2 de 3.                     │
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
│ Esta rueda volverá después de la     │
│ rueda 5 con otro código.             │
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
│ O una taquilla gemela:               │
│ guardar(botin.clone()).              │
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
│ El Puerto. Caja fuerte 2 de 4        │
│ Botín: 68 de 94 monedas              │
│ ├██████████████████▒▒░░┤             │
│ alarmas −9, pistas −4, prima +6      │
│ Ruedas: 5 de 5. A la primera: 3.     │
│ Llaves trabajadas                    │
│ (llave) Mover: tallada, 2 de 3       │
│ (llave) Copy y clone: 1 de 3         │
│ Insignia nueva: Esta vez sí          │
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
│ Para dorarlo, pule las 9 llaves.     │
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
│ 21 de 148 pulidas. 3 piden repaso.   │
│ ( Todas )(•Piden repaso )            │
│ ( Por pulir )                        │
│ ▾ 5 El Puerto                        │
│   (llave) Copy y clone               │
│   tallada, 2 de 3; oxidada           │
│   (llave) Mover                      │
│   tallada, 1 de 3                    │
│ ▸ 1 Barrio de los Casilleros (1)     │
│ ▸ 2 Mercado de Pesos y Medidas (1)   │
│ Ver como tabla                       │
│ ╭──────────────────────────────────╮ │
│ │ [ Repasar ahora ]   unos 4 min   │ │
│ ╰──────────────────────────────────╯ │
└──────────────────────────────────────┘
```

**P18 Insignias.**

```
┌──────────────────────────────────────┐
│ [ Volver ]  Insignias  9 de 116      │
│ (•Todas )( Conseguidas )             │
│ ( Por conseguir )                    │
│ ╭ estuche ─────────────────────────╮ │
│ │  (◆)       (◆)       ( )         │ │
│ │ Primer    Manos     Ojo de       │ │
│ │ clac      limpias   tasador      │ │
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
│ (•Resumen )( Llavero )( Insignias )  │
│ ( Diario )                           │
│ Gato. Rango: Ganzúa fina             │
│ Oficio 3150: faltan 850 para         │
│ Oído de estetoscopio                 │
│ Llaves pulidas: 21 de 58 abiertas    │
│ ├███████░░░░░░░░░░░░░░┤              │
│ Repasar El Puerto                    │
│ Acierto al primer intento            │
│ 1 Casilleros  82 %                   │
│ ├████████████████▌   ┤               │
│ 5 El Puerto   63 %                   │
│ ├████████████▌       ┤               │
│ Con «Lo sé» aciertas el 91 %.        │
│ Noches trabajadas: 31                │
│ Ideas a revisar (1)                  │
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
│ │ Esta rueda da 15 monedas.        │ │
│ │ 1 Estetoscopio: se queda 4 de 15 │ │
│ │ [ Usar el estetoscopio ]         │ │
│ │ 2 Rayos X: tras el estetoscopio  │ │
│ │ 3 Chuleta: tras los rayos X      │ │
│ │ Silenciador: en el bolsillo, 1   │ │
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
│ Sonido                               │   │ ╰──────────────────────────────────╯ │
│ Juego                                │   │ Tamaño del texto          125 %      │
│ Tu perfil                            │   │ ├────────●──────────┤                │
│ Accesibilidad                        │   │ Fuente                               │
│ Tus datos                            │   │ (•) Archivo                          │
│ Taller (solo escritorio)             │   │ ( ) Atkinson Hyperlegible Next       │
│ Información                          │   │ Espaciado (•) Normal ( ) Amplio      │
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
específico (las fichas nuevas, P08.17 a P08.19 y P33 a P36, llevan sus atajos, estados y movimiento
reducido en su propia ficha):

| Pantalla | Atajos | Estados propios | Movimiento reducido |
|---|---|---|---|
| P06 Ficha de distrito | `Escape` cierra el panel y devuelve el foco a la parada; `Intro` en «Seguir en El Puerto» | Nuevo, con avance, antes de la caja del distrito, terminado, bloqueado, sin servicio todavía (§P06) | Panel sin deslizamiento: fundido de 120 ms (Reducidas) o directo (Mínimas) |
| P14 Resumen de la caja | `Intro` = botón principal | Sin insignia nueva; caja repetida; tras «Bajar una marcha»; nuevo rango (bloque «Nuevo rango: Oído de estetoscopio») | Contador de botín con valor final; insignia sin destello |
| P15 Resumen del distrito | `Intro` = botón principal | Último distrito (el botón principal pasa a «Ir al Banco Central»); última parada publicada [usuario U05] | Pestillo ya retirado, sin animación |
| P16 Llavero | `T` vista de tabla; flechas entre llaves de un aro | Todas en bruto; sin llaves que pidan repaso; todas pulidas («Llavero completo») | Sin destellos |
| P17 Repaso | Los de la cerradura | Noche libre; repaso a medias (se puede salir: las ruedas hechas cuentan); más llaves vencidas que el límite | Los de la cerradura |
| P18 Insignias | Flechas por el estuche; `Intro` abre el detalle | Vacío; todas conseguidas | Insignias sin destello |
| P19 Expediente | — | Vacío; pocos datos («Juega 3 cajas más para ver tendencias») | Barras sin crecer |
| P20 Cuaderno | `/` lleva el foco a la búsqueda (atajo de una tecla, desactivable) | Vacío; búsqueda sin resultados; artículo no visto | Pestañas sin transición |
| P21 Carrito | `Escape` cierra | Monedero a cero (todo sigue disponible: el coste sale de la rueda, K08); pista ya usada (aparece como «Usada» con su contenido); estetoscopio gratis; Aprendiz (sin silenciador) | Sin despliegue animado |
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
| `--c-exito`, `--c-error`, `--c-aviso`, `--c-info` (+ `-fondo`) | canon d.13 | canon d.13 | Siempre con icono de forma y palabra: círculo ✓, octógono ✕, triángulo !, cuadrado i (K106) |
| Estados de la memoria | `--mem-dueno`, `--mem-compartido`, `--mem-mutable`, `--mem-movido` (canon K72 y d.13; no hay alias `--c-*`) | Ídem | Mismo significado en láminas e interfaz; el código no los usa (K87) |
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

### CMP-01 Dial selector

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

### CMP-02 Botones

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

**Reglas de texto.** Verbo exacto (tabla §1.2 y canon b.9), sin flechas tipográficas, sin mayúsculas sostenidas,
máximo 4 palabras salvo que el nombre del destino las necesite («Ir a El Archivo Municipal»).
Activación al soltar (WCAG 2.5.2). Orden en grupos: la acción principal primero (a la izquierda),
la de cancelar o conservar después.

<a id="c03-ruedas-progreso-de-una-caja"></a>

### CMP-03 Ruedas (progreso de una caja)

| Aspecto | Especificación |
|---|---|
| Qué es | Una rueda por reto de la caja, vistas de canto a través del cristal de la cerradura. Es como funciona una cerradura de combinación: cuando todas las muescas están bajo la cerca, se puede abrir. |
| Anatomía | Cristal (marco grabado), eje, de 3 a 10 discos de 28 px (escritorio) o 20 px (móvil) en una fila, **cerca** (barra de latón sobre los discos), muesca de cada disco. |
| Estados por rueda | Por alinear: muesca girada a un ángulo fijo distinto por rueda; **actual**: anillo de latón; **alineada**: muesca arriba, bajo la cerca, con un punto verde circular; **vuelve luego** (fallada): icono de reloj pequeño (forma propia) y muesca girada; en repaso: sustituidas por llaves (CMP-07). |
| Estado de la caja | Con todas alineadas, la cerca **cae 4 px** en las muescas y aparece «Girar la manivela». |
| Texto | Siempre visible: «Ruedas alineadas: 3 de 5». Una caja normal tiene de 4 a 6 ruedas (canon K23); el componente admite de 3 a 10 para las otras cajas que usan la cerradura (d.2). |
| Accesibilidad | El dibujo es `aria-hidden`; el texto es un párrafo normal. Al alinear una rueda, la región del resultado ya lo anuncia; no se duplica. «Ver las ruedas» (enlace) abre la lista de ruedas de la caja con su estado. |
| Movimiento | Acierto: la rueda gira hasta alinear la muesca (240 ms, `--curva-mecanica`) con su clic. Reducidas: fundido de 120 ms al nuevo estado. Mínimas: cambio directo. |
| Tokens | `--c-cristal`, `--c-placa` (cerca y discos), `--c-accion` (anillo de la actual), `--c-exito` (punto), `--c-borde`. |

### CMP-04 Pestillos (los 15 de la cámara)

| Variante | Dónde | Dibujo |
|---|---|---|
| Puerta | Portada, resumen del distrito, final | Render 3D de la puerta (capas por pestillo) con una capa SVG encima para estados y zonas pulsables |
| Tira | Expediente, ¿Quién juega?, plano | 15 pestillos pequeños en fila (12 × 6 px cada uno, separación 4 px) |
| Pestillo grabado | Resumen del distrito | Un pestillo grande con el nombre del distrito grabado (Besley) |

Estados: **echado** (extendido, sin texto), **retirado** (corto, con el nombre del distrito y un ✓
grabado), **retirado y dorado** (todas las llaves del distrito pulidas alguna vez, canon b.3 y K38; se
distingue también por la forma y con texto, no solo por el color [propuesta]), **en curso** (echado con contorno de latón: el distrito actual). Texto siempre: «5 de 15
pestillos retirados». En el expediente, «Ver los pestillos» abre la lista de los 15 con su estado.
Movimiento: solo en la apertura (120 ms entre pestillos); en el resto de pantallas, estático.

### CMP-05 Botín: contador y barra de composición

- **Contador** (barra superior): «Monedas 340» (canon b.4), Archivo 600 `wdth` 75, cifras tabulares, latón.
  Al ganar cuenta hacia arriba en 600 ms (`--curva-salida`); en Reducidas y Mínimas muestra el valor
  final. **No** se anuncia cada cambio (el resultado ya dice «+40 monedas»).
- **Barra de composición** (resumen de caja): raíl grabado con cuatro tramos: ganado (latón
  sólido), perdido por alarmas (rayado diagonal), perdido por pistas (punteado) y prima de la caja
  (latón con filete). Cada tramo lleva su etiqueta y cifra **escritas** debajo; el dibujo es
  `aria-hidden` y el texto lo dice todo («Botín de la caja: 68 de 94 posibles. Alarmas: −9. Pistas:
  −4. Prima: +6.»).
- **Bolsa y monedero** (canon b.4): la bolsa es el botín de la caja en curso, que pasa al monedero
  al girar la manivela. El Tuerto nunca fía (K08): el contador solo muestra lo que hay en la bolsa
  y en el monedero.

### CMP-06 Rango (carné de la banda)

Carné de papel con la silueta y el pañuelo elegidos, el alias, el título elegido, el rango con su
sello y una barra de progreso al siguiente rango: «Ganzúa fina. Oficio 3150: faltan 850 para Oído
de estetoscopio». La barra es un `meter` (bits-ui Meter: `aria-valuenow`, `aria-valuemin`,
`aria-valuemax` y `aria-valuetext` con la frase completa). **Rangos: los 12 del canon** (d.7, K39),
de «Billete de ida» a «Llave maestra de Herrumbre», con su forma neutra por defecto y la femenina o
masculina según el trato; se ganan con **oficio**, que nunca baja. Después del rango 12, una
estrella de oficio por cada 3000 puntos por encima de 18 000. El cambio de rango (`RangoNuevo`) se
celebra en el resumen de la caja, no en mitad de una rueda.

### CMP-07 Llave y llavero (con oxidación)

| Aspecto | Especificación |
|---|---|
| Anatomía | Cabeza con ojal, caña, **talla** (canon K66 y d.8): en bruto (sin dientes, hierro mate), tallada (1 a 3 dientes), **pulida** (brillo de latón) o **consolidada** (pulida y con el grabado del distrito); estrellita grabada si **estuvo pulida** alguna vez. Contorno de línea de 1,5 px en `--c-texto` (para cumplir 3:1 sobre el celadón de día, donde el latón solo da 1,39:1), relleno latón. El **óxido** va aparte y se dibuja encima: leve (puntitos en la punta), medio (manchas) o fuerte (manchas grandes; los dientes siguen viéndose), en herrumbre `#B4532A` (decorativa) + textura granulada + texto. |
| Tamaños | 48 px (llavero), 24 px (tira del repaso, ficha de distrito), 16 px (en línea con texto). |
| Texto | Siempre junto a la llave: nombre del concepto, talla y, si lo hay, óxido («Mover: tallada, 2 de 3 dientes. Empieza a oxidarse»). |
| Accesibilidad | En el llavero, cada llave es un botón con nombre completo; el dibujo es `aria-hidden`. |
| Movimiento | Pulir: un único destello del metal (400 ms) en Completas; nada en Reducidas y Mínimas. Las llaves no se balancean nunca. |
| Daltonismo | El óxido no depende del naranja: la mancha tiene forma propia y textura granulada, y la palabra («Empieza a oxidarse», «Oxidada», «Muy oxidada»). |

### CMP-08 Pilotos

| Piloto | Forma | Uso | Texto acompañante |
|---|---|---|---|
| Apagado | Círculo de contorno | Alarma no usada | «Alarmas: 1 de 3» |
| Verde | Círculo relleno con ✓ | Correcto, taller listo | «Taller listo» |
| Ámbar, ocupado | Piloto con un reloj | Compilando (un estado ocupado, no un aviso) | «Compilando» |
| Ámbar, aviso | Triángulo relleno con ! | Aviso, nota al margen | «Nota al margen» |
| Rojo | Octógono relleno con ✕ | Alarma, error | «Ha saltado la alarma» |

Forma de cada estado según el canon (K106, d.13): aviso = triángulo con !; «Compilando» = piloto
ocupado con reloj; el **rombo** queda solo para las insignias secretas.

16 px en la barra superior, 24 px en la puerta. **Alarma**: el piloto rojo late 2 veces en un fallo
normal y 3 en la alarma general, cada latido de 500 ms (D9); en Reducidas y Mínimas queda fijo en
rojo. Área muy inferior al umbral de destello de WCAG 2.3.1.

### CMP-09 Insignia y su aviso

| Aspecto | Especificación |
|---|---|
| Anatomía | Insignia de solapa esmaltada (estilo *cloisonné*): contorno de metal, campo de esmalte con el dibujo, cinta con el nombre. Metal: hierro, latón, plata o pan de oro (escrito siempre), con su marca de forma en el aro: liso, un filete, moleteado, doble filete con estrella (K104). Forma por categoría: escudo, círculo o rombo (secretas). Nunca un porcentaje de jugadores (K47, K112). |
| Estados | Bloqueada: hueco del estuche con la silueta en contorno punteado y la condición; conseguida; **nueva** (sello pequeño «Nueva» hasta que se ve su detalle); secreta: silueta con «?» y «Insignia secreta: sigue jugando». |
| Aviso | Aviso breve (CMP-10) con la insignia en miniatura: «Insignia conseguida: Manos limpias» [Ver insignia]. **No interrumpe la rueda**: la ceremonia (la insignia que «se clava») ocurre en la apertura y en el resumen. |
| Movimiento | Escala de 0,9 a 1 (160 ms) y un único destello del metal (400 ms) en Completas; aparece sin más en Reducidas y Mínimas. Sonido: pin sobre terciopelo y tres notas de trompeta con sordina. |
| Accesibilidad | En el estuche, cada insignia es un botón con nombre, metal, estado y condición. |

### CMP-10 Avisos breves

| Aspecto | Especificación |
|---|---|
| Anatomía | **Telegrama**: tira de papel (`--c-superficie`, textura de papel 4 %) con banda superior del color semántico, icono de forma, texto de 1 o 2 líneas, acción opcional y botón «Cerrar» (44 px). |
| Variantes | Información (cuadrado redondeado con i), éxito (círculo con ✓), aviso (triángulo con !), insignia (miniatura). Los errores **no** van en avisos breves: van en la región afectada (P28). |
| Posición | Escritorio: arriba a la derecha, bajo la barra superior. Móvil: arriba, bajo la barra. **Regla de no tapar el foco** (WCAG 2.4.11): si el elemento con foco está en esa zona, el aviso se coloca abajo a la izquierda (escritorio) o se queda en Avisos recientes sin mostrarse (móvil). Máximo 3 apilados. |
| Duración | Informativos: 6 s + 1 s por cada 10 palabras; se detienen con puntero encima o con foco dentro. **Con acción**: no desaparecen solos. Ajuste «Duración de los avisos: normal, larga (×2), hasta que los cierre». Todos quedan en Avisos recientes (P32). |
| Accesibilidad | Región `role="status"` (educada) creada al cargar la página (no al mostrar el aviso, para que el lector la registre); no roba el foco. |
| Movimiento | Fundido y 12 px de desplazamiento desde arriba (200 ms) en Completas; fundido de 120 ms en Reducidas; aparece en Mínimas. Sonido opcional `ficha_papel`. |

### CMP-11 Modales y diálogos

| Aspecto | Especificación |
|---|---|
| Base | `<dialog>` nativo con `showModal()` (foco atrapado, resto de la página inerte, `Escape` cierra) o bits-ui Dialog / Alert Dialog. Las confirmaciones destructivas usan `role="alertdialog"`. |
| Anatomía | **Puerta pequeña**: `--c-superficie`, `--radio-puerta` 20 px, relieve `--puerta`; título `h2` (Besley 600 24 px); cuerpo (máximo 64 caracteres por línea); botones abajo; botón «Cerrar» con icono arriba a la derecha (salvo en confirmaciones, donde cerrar = opción segura). Fondo: velo `rgb(var(--sombra-color) / .6)`, sin desenfoque (coste en móviles). |
| Tamaños | Estrecho 480 px (confirmaciones), medio 640 px (importar, atajos), ancho 880 px (pausa con ajustes). En móvil: ancho completo menos 16 px; si el contenido es largo, hoja inferior a pantalla casi completa. |
| Foco | Al abrir: al primer control útil, o al título (`tabindex="-1"`) si hay que leer antes de decidir; en confirmaciones, a la opción segura. Al cerrar: vuelve al botón que lo abrió. |
| Movimiento | Fundido 200 ms + escala 0,98 a 1 (Completas); fundido 120 ms (Reducidas); nada (Mínimas). |

### CMP-12 Pestañas

| Aspecto | Especificación |
|---|---|
| Base | bits-ui Tabs: `role="tablist"`, `tab`, `tabpanel`; flechas izquierda y derecha, `Inicio`, `Fin`. |
| Anatomía | **Separadores de archivador**: pestañas con las esquinas superiores de 4 px, la elegida en la misma superficie que su panel, con raya de latón de 3 px debajo del texto y peso 600; las demás, superficie un tono más baja y peso 400. Elegida ≠ solo color: raya + peso + continuidad con el panel. |
| Activación | Automática (al mover el foco) en paneles ligeros: Cuaderno, Ajustes en móvil. **Manual** (`Intro` o `Espacio`) en paneles pesados: vista Ciudad (carga un render grande), Código y Lámina en móvil. |
| Móvil | Si no caben, desplazamiento horizontal con un degradado de máscara en el borde **y** un botón «Más pestañas» (el degradado no basta como señal). |

### CMP-13 Fichas de papel (Escribano, inspectora, chuleta)

| Variante | Superficie | Señal propia | Icono |
|---|---|---|---|
| Ficha del Escribano: rechazo | `--c-superficie` + textura de papel 4 % + banda izquierda de 4 px `--c-error` | Sello «Artículo E0382» (Besley) | Octógono ✕ |
| Ficha del Escribano: conforme | Igual con banda `--c-exito` | Sello «Conforme» | Círculo ✓ |
| Nota al margen | Igual con banda `--c-aviso`; texto en `t-lapiz` | Trazo de lápiz | Triángulo ! |
| Parte de la inspectora | Papel de libreta (renglones finos al 4 %) con banda gris azulado (`--c-borde`) | Icono de linterna | Octógono ✕ |
| Chuleta | Papel doblado (esquina con pliegue dibujado) | «Chuleta del Tuerto» | Papel doblado |

Radio `--radio-ficha` 4 px, nivel de relieve 3 («papel encima de todo»). Región con
`aria-labelledby` a su título. Aparecen desde su origen (ventanuco, carrito) con fundido y 12 px.

### CMP-14 Etiqueta de equipaje (glosario y ayudas)

| Aspecto | Especificación |
|---|---|
| Anatomía | Cartón con un extremo cortado en ángulo y un ojal con cordel que apunta al término. Contiene: término (Besley 600), definición de una línea, la metáfora («En el juego: el pase de visita») y, en la versión abierta, «Abrir en el cuaderno». |
| Disparador | El término en el texto: botón de texto con subrayado de puntos de latón de 2 px (no solo color). |
| Dos comportamientos | **Ayuda** (puntero encima o foco): solo definición, `role="tooltip"` enlazado con `aria-describedby`. **Detalle** (clic, `Intro` o toque): Popover de bits-ui con contenido interactivo y el enlace al cuaderno. |
| WCAG 1.4.13 | Se puede cerrar con `Escape` sin mover el foco; se puede pasar el puntero por encima sin que desaparezca; permanece hasta que se quita el foco o el puntero, o se cierra. |
| Ajuste | «Mostrar términos en inglés» añade el original: «préstamo (*borrow*)». |
| Movimiento | Fundido y 12 px desde el término (200 ms); en Reducidas, fundido de 120 ms; en Mínimas, aparece. |

### CMP-15 Ventanilla de código (bloque con resaltado y líneas marcadas)

| Aspecto | Especificación |
|---|---|
| Anatomía | Marco de cristal (`--c-cristal`, `--radio-ventanilla` 12 px, nivel grabado); **margen** (números de línea en `--c-texto-tenue` Archivo 14 px con cifras tabulares, y marcas: ▶ línea actual en latón, ✕ error, ! nota al margen, icono de linterna para pánicos, ↪ continuación de línea ajustada); **líneas** en Recursive `MONO 1`, `CASL 0`, `wght 420`, 18/28 px; comentarios con `CASL 1` (parecen lápiz); botón «Copiar código». |
| Resaltado | Gramática `@lezer/rust` + `@lezer/highlight` (la misma del editor). **Código sobrio** (canon K87 y d.13): todo en el color `texto`, con peso (palabra clave 600, tipo y macro 500), cursiva (cadenas y *lifetimes*) y cifras tabulares; solo los comentarios llevan un gris de lápiz propio con Recursive informal. Nunca azul, naranja, latón ni rojo, porque esos colores ya significan algo (estados de la memoria, acción, error). |
| Marcas | Línea actual: fondo `--c-linea-actual` + flecha de latón. Líneas señaladas (rayos X): barra de latón de 3 px en el margen + fondo `--c-linea-actual`. Error: subrayado ondulado `--c-error` + ✕ en el margen. Linterna: degradado cálido estático del margen a la línea. |
| Variantes | Lectura; con huecos (`<input>` grabados dentro de la línea); líneas seleccionables (grupo de botones de opción sobre los números); zonas editables (contorno discontinuo de latón: CodeMirror con `changeFilter`); ajuste de línea (ver abajo). |
| Ajuste de línea | Escritorio: sin ajuste (el ancho se calcula para 60 caracteres, §5.2); si una línea no cabe, la ventanilla se desplaza horizontalmente y es enfocable (`tabindex="0"`, para poder desplazarla con teclado). Móvil o texto grande: ajuste suave con **sangría colgante** y la marca ↪ en el margen; el número de línea no cambia. Ajuste «Líneas largas de código». |
| Tipografía | `font-feature-settings: "liga" 0, "dlig" 0` (sin ligaduras: `=>` y `!=` se ven como se teclean); `tab-size: 4`; tamaño en `rem`: `--escala-texto` se aplica solo en la raíz, y multiplicar otra vez por ella lo duplica [medido en S8]. |
| Accesibilidad | El código es texto real. Propuesta: cada línea es un `<li>` de una lista ordenada (`<ol>`) para que el lector anuncie «elemento 4 de 5» al recorrerla, que equivale al número de línea; los números visibles son `aria-hidden` (contador CSS) [sin verificar con NVDA y Narrador: se prueba en S8; alternativa: `<pre>` con números ocultos y un botón «Ir a la línea»]. `translate="no"` y `spellcheck="false"`. Región con nombre: «Código del reto, 5 líneas». |
| Movimiento | Al avanzar la lámina, la línea actual se desplaza 160 ms (Completas); cambio directo en Reducidas y Mínimas. El código nunca se anima de otra forma. |

### CMP-16 Editor de código (escritorio y zonas editables)

| Aspecto | Especificación |
|---|---|
| Base | CodeMirror 6 cargado bajo demanda (`import()`), arquitectura §4.9. |
| Extensiones | `lang-rust`; números de línea; línea activa con `--c-linea-actual`; `closeBrackets`; historial; `lint` con los diagnósticos de `rustc` (convertidos **por línea y columna**, nunca por `byte_start`, por las tildes); `changeFilter` para zonas editables; autocompletado **desactivado** por defecto (quien aprende tiene que escribir; ajuste para activarlo). |
| Teclado | `indentWithTab` para que Tab indente, **más** la salida estándar de CodeMirror: `Escape` y después `Tab` saca el foco del editor [verificado en la documentación de CodeMirror]. El texto de ayuda bajo el editor lo dice siempre: «Escape y después Tab salen del editor». Para no meter prisa, el modo de salida se mantiene hasta la siguiente tecla (`setTabFocusMode(to?: boolean \| number)`, sin el límite de 2 s de serie) [verificado en S4]. La sangría es de 4 espacios: hay que fijar `indentUnit`, porque CodeMirror trae 2. `Ctrl` + `Intro`: compilar y probar. |
| Tema | `EditorView.theme` y `tagHighlighter`, con las mismas clases y variables que la ventanilla [S4]: cambiar de modo no recrea el editor. |
| Barra de teclas de Rust | Fila de botones bajo el editor: `{ }` `[ ]` `&` `&mut` `::` `->` `=>` `;` `" "` `\|` (para el teclado español con AltGr y en móvil). Insertan en el cursor. |
| Estado | Línea inferior: «Línea 4, columna 9». Al compilar: anuncio educado del resumen («2 errores y 1 nota al margen. El primero, en la línea 4.»). Panel de diagnósticos accesible (lista con enlace a cada línea). |
| Accesibilidad | `aria-label="Editor: guardar_botin"`; `spellcheck`, `autocorrect` y `autocapitalize` desactivados. |

### CMP-17 Lámina (panel de visualización)

| Aspecto | Especificación |
|---|---|
| Anatomía | Marco de cristal (`--c-cristal`, radio 12); título («Lámina: mover un String»); **escenario** SVG generado desde `Disposicion` (mostrador con bandejas y casilleros, consigna con taquillas, llaves, pases, sellos, cintas de tiempo, hilos de latón, rampas, cinta transportadora...); **narración** del paso; sello **Simplificado** con lo que deja fuera; enlaces «Ver como tabla» y «Qué significa cada forma»; manivela (CMP-18). |
| Codificación | Forma + color + icono por estado de memoria (dirección §4.1.5): dueño (sólido grueso, llave), `&` (discontinuo, ojo), `&mut` (doble, llave inglesa), movido (rayado + sello «Movido», gancho vacío), liberado (punteado, taquilla vacía). Se entiende en escala de grises. |
| Texto | `<text>` real en el SVG, Archivo 14 a 16 px y Recursive para nombres de variables; nunca trazado. Escala con `--escala-texto` (el núcleo recalcula la disposición con el ancho y el tamaño). |
| Adaptación | `motor.guion(id, ancho)` devuelve la disposición para el ancho disponible: horizontal (mostrador a la izquierda, consigna a la derecha) desde 480 px; vertical (mostrador arriba) por debajo. |
| Interacción | Enlace en los dos sentidos con el código (foco o puntero). Halo estático (contorno de latón de 2 px) en lo que cambió en el paso. |
| Accesibilidad | `figure` con `figcaption` = narración del paso; el SVG `role="img"` con `<title>` y `<desc>` del estado completo; narración en `aria-live="polite"`; vista de tabla equivalente. |
| Movimiento | Completas: lo que cambia de sitio se desliza (`crossfade`, 320 ms); un `Vec` que crece se reordena con `animate:flip`. Reducidas: aparece en su sitio con halo. Mínimas: aparece. |

### CMP-18 Manivela (controles paso a paso)

| Aspecto | Especificación |
|---|---|
| Controles | «Al principio» (canon b.9), «Paso atrás», «Reproducir» / «Pausar» (el texto cambia con el estado), «Paso adelante» (icono de manivela), «Hasta el final»; regulador de velocidad de 0,5× a 2× en pasos de 0,25 (CMP-21); indicador «Paso 2 de 4». |
| Agrupación | `role="group"` con `aria-label="Manivela: controles de la lámina"`. No es una barra de herramientas ARIA (sus flechas chocarían con `←` `→`, que aquí cambian de paso). |
| Teclado | Con el foco en cualquier control de la manivela o en la lámina: `←` `→` pasos, `Espacio` reproducir o pausar, `Inicio` `Fin`. |
| Estados | Primer paso (Paso atrás y Al principio con `aria-disabled` y el motivo en la ayuda: «Ya estás en el primer paso»); reproduciendo (botón «Pausar»); paso con error (se detiene y la narración lo dice); último paso. |
| Móvil | Barra inferior fija con «Paso atrás» y «Paso adelante» con texto, y el resto como iconos con nombre. |
| Movimiento | Los propios botones no se animan; solo se hunden al pulsar. |

### CMP-19 Selector de modo de color

Cuatro teclas de baquelita en un grupo de botones de opción (bits-ui Radio Group o Toggle Group de
selección única), con los valores del canon (K54): **Como el sistema** (icono de luna y sol),
**Según la hora** (reloj; el día empieza a las 8:00 y la noche a las 20:00, ajustable), **Noche**
(luna) y **Día** (sol). Cada tecla lleva su texto en la portada de escritorio y en Ajustes; en la
pausa y en la portada móvil es un desplegable que enseña siempre el valor activo («Como el sistema:
ahora noche»). El cambio se aplica al momento con un fundido de 400 ms de
los colores de las superficies principales (Completas), 120 ms (Reducidas) o instantáneo (Mínimas);
nunca un parpadeo. Cuando está en «Como el sistema», la ayuda dice cuál está activo: «Ahora: noche,
como tu sistema».

### CMP-20 Interruptor de baquelita

`role="switch"` (bits-ui Switch) con `aria-checked`. Palanca de 52 × 32 px (área pulsable 52 × 44)
que cambia de lado (120 ms; instantáneo en Mínimas) con clic doble opcional. La etiqueta va a la
izquierda y es pulsable; el estado se lee también en texto junto a la palanca («Sí» / «No»
grabado), no solo por la posición. Foco con el anillo de latón.

### CMP-21 Regulador

bits-ui Slider: raíl grabado, mando de latón con forma de mando de radio (32 px, área 44 px),
valor escrito a la derecha («125 %»), pasos definidos. Teclado: flechas (un paso), `Re Pág` y
`Av Pág` (tres pasos), `Inicio` y `Fin`. `aria-valuetext` legible («125 por ciento», «velocidad
1,5 veces»). Muesca sonora `ui_regulador` por paso, desactivable.

### CMP-22 Placa

Encabezado real (`h1` en la pantalla, `h2` en paneles) en latón con esquinas achaflanadas (6 px,
`clip-path`) y dos tornillos; título Besley 700 24/30 y línea secundaria Archivo 16 `wdth` 88.
`--c-placa` y `--c-sobre-placa` (7,51:1 y 8,58:1). Una sola placa por pantalla en mayúsculas
sostenidas: la **placa del fabricante** de cada caja («FERRÁN Y CÍA.»), diegética y decorativa
(`aria-hidden`, con su texto en minúscula para el lector si aporta algo). En contraste alto, sin
degradado y con borde de 2 px.

### CMP-23 Barra superior (HUD)

`<header>` con: placa (izquierda), y a la derecha botín, pilotos de alarma, indicador del taller
(escritorio), **Cuaderno** y **Pausa**. 64 px de alto en escritorio y 56 px en móvil. En escritorio
no es fija (la cerradura cabe sin desplazar, §5.3); si una pantalla se desplaza, sí lo es, con
`scroll-padding-top` igual a su altura (WCAG 2.4.11). En móvil, «Pausa» es un botón de icono con
nombre y «Cuaderno» se mantiene con texto si cabe. El orden de foco de la barra es siempre el mismo
(WCAG 3.2.3).

### CMP-24 Bocadillo y escena

| Aspecto | Especificación |
|---|---|
| Anatomía | Retrato (2D, 6 expresiones), nombre (Besley 600 21 px), texto (Archivo 18/28, máximo 64 caracteres por línea) entre comillas angulares. Banda izquierda de 4 px con el color firma del personaje **y** su nombre siempre escrito. |
| Variantes | Escena (abajo, ancho completo); en línea (dentro del resultado o del plan); lateral (carrito del Tuerto). El Escribano habla de usted y su bocadillo usa la textura de papel de sus fichas. |
| Texto | Aparece entero por defecto; «letra a letra» es un ajuste; un clic muestra todo. |
| Accesibilidad | Escena: región `aria-live="polite"` que lee «Nombre: frase». Retratos con `alt=""` (el nombre ya está escrito) salvo que la expresión aporte información («Reme, preocupada»). |

### CMP-25 Ficha arrastrable (ordenar líneas, huecos, minijuegos)

Papel (`--c-superficie`, radio 4 px), texto en Recursive, asa de agarre a la izquierda (icono de
tres rayas, con nombre «Mover»). Estados: en la bandeja, **cogida** (relieve de ficha y borde de
latón 2 px), colocada, correcta (✓ en el margen tras probar), trampa (sello «Sobra» tras probar).
Alto mínimo 44 px. Teclado y anuncios según P08.5. Arrastre con puntero opcional, con alternativa de
tocar y tocar (WCAG 2.5.7). Movimiento: al soltar, la ficha encaja con `animate:flip` (200 ms);
directa en Reducidas y Mínimas.

### CMP-26 Selector de seguridad

Grupo de tres teclas de baquelita bajo las opciones: «Lo sé», «Creo que sí», «Lo dudo» (canon K17
y b.5). Etiqueta «¿Cómo de seguro estás?» y ayuda `aria-describedby`: «Opcional. Nos ayuda a saber
qué repasar». Sin elegir equivale a «Creo que sí». No toca el botín; en los retos de elegir N1 y N2,
un acierto al primer intento solo es limpio con «Lo sé» o «Creo que sí» y el porqué bien (d.4).
Visible desde la parada 1; tecla `S`. Se oculta con Ajustes → Juego → «Preguntar mi seguridad». El
icono de ganzúa puede acompañar, nunca sustituir a las palabras.

### CMP-27 Ferro (puntero de los consejos)

| Aspecto | Especificación |
|---|---|
| Qué hace | Señala lo nuevo la primera vez que aparece (dial, ruedas, pista, lámina, cuaderno, llavero), una vez cada cosa. |
| Anatomía | Sprite del cangrejo de latón (64 px) + etiqueta de equipaje con el consejo y «Entendido». |
| Comportamiento | No modal: no roba el foco ni bloquea nada. Se cierra con «Entendido», con `Escape` o al usar el elemento señalado. Nunca tapa el objetivo (se coloca al lado con el que haya espacio). El consejo se anuncia una vez por la región educada. |
| Ajuste | «Consejos de Ferro: sí / no» y «Volver a ver los consejos». |
| Movimiento | Completas: camina de lado hasta el objetivo (600 ms, 8 fotogramas) y levanta la pinza. Reducidas: aparece junto al objetivo. Mínimas: no aparece Ferro; el objetivo recibe un **marco de latón** fijo y el consejo. |

### CMP-28 Subtítulos de sonido

Banda discreta abajo a la izquierda (escritorio) o sobre la barra inferior (móvil): texto entre
corchetes de la tabla de sonidos de la dirección §8.3 («[la rueda encaja]», «[alarma]»), Archivo
16 px, fondo `--c-superficie` al 92 %, máximo 2 a la vez, 3 s cada uno. Son `aria-hidden` (quien usa
lector oye el sonido o lee el anuncio del evento; duplicarlo solo añade ruido). **Activados por
defecto** (canon K62: nada solo por sonido).

### CMP-29 Campo de texto y terminal

- **Campo**: grabado (nivel −1), `--radio-campo` 6 px, borde `--c-borde` de 1 px, etiqueta visible
  encima, ayuda debajo. Error: icono ✕ + texto debajo, `aria-invalid="true"` y `aria-describedby`
  al texto del error. Nunca se valida mientras se escribe, salvo los contadores de caracteres.
- **Terminal** (predecir la salida, taller): `--c-cristal`, Recursive, sin ajuste de línea en
  escritorio. En el taller, la salida es una región `role="log"` sin anuncio por línea: al terminar
  se anuncia solo el resumen.

### CMP-30 Enlaces

Color `--c-accion` **y** subrayado siempre (WCAG 1.4.1). Los externos llevan el icono «sale fuera»
y, en su nombre accesible, «(se abre en otra pestaña)». Texto del enlace = destino («Leer en el
Libro: 4.1 ¿Qué es el ownership?»), nunca «aquí».

### CMP-31 Línea de tranvía (lista de paradas)

`<ol>` vertical con una línea continua de latón (tramo recorrido) y discontinua de contorno (tramo
por recorrer). Cada parada: disco de 32 px con anillo segmentado (un segmento por caja), número de
parada, nombre, estado escrito y llaves oxidadas. Botón de toda la fila (alto mínimo 56 px).
Estados: terminada, actual, disponible, bloqueada, en curso (Banco). En escritorio ancho, dos
columnas (paradas 0 a 7 y 8 a 15); el orden de lectura y de foco sigue el número.

### CMP-32 Hoja inferior (móvil)

Panel que sube desde abajo, modal, con título, asa visual, botón «Cerrar» y contenido desplazable.
Se cierra con «Cerrar», con el botón atrás del sistema o deslizando hacia abajo (opcional; nunca la
única forma). Altura máxima: 90 % del alto visible.

### CMP-33 Huecos de carga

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
las barras fijas; los avisos breves cambian de esquina si el foco está debajo (CMP-10); los paneles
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
| 1.4.11 Contraste no textual | AA | Bordes de campos y controles ≥ 3:1 (`--c-borde`); aguja del dial en bronce sobre marfil (CMP-01); contorno de las llaves (CMP-07); anillo de foco ≥ 3:1 en todas las superficies; estados de memoria ≥ 3:1 sobre `pizarra`. |
| 1.4.12 Espaciado del texto | AA | Nada se corta con interlineado 1,5, párrafos ×2, letras 0,12 em y palabras 0,16 em (es el ajuste «Espaciado amplio»; se prueba también con el *bookmarklet* de espaciado). |
| 1.4.13 Contenido con el puntero o el foco | AA | Etiquetas de equipaje: se cierran con `Escape`, se puede pasar el puntero por encima, persisten (CMP-14). |
| 2.1.1 Teclado | A | Todo se juega con teclado, también ordenar líneas, minijuegos, vista Ciudad y lámina. |
| 2.1.2 Sin trampas | A | Editor: `Escape` y después `Tab`; diálogos nativos; ningún componente retiene el foco. |
| 2.1.4 Atajos de una tecla | A | Interruptor para desactivarlos; inactivos dentro de campos (D13). |
| 2.2.1 Tiempo ajustable | A | No hay límites de tiempo por defecto. La ronda del sereno (P08.17) está **apagada por defecto**, solo usa llaves pulidas, tiene «Pausar» siempre visible y su tiempo se amplía ×1,5 (por defecto), ×2 o ×3 (canon d.10). Los avisos con acción no desaparecen solos. |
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
| Color nunca solo | Forma + icono + palabra en todos los estados de memoria (CMP-17). |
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
| `CerraduraAbierta` | Apertura corta | `cerca_cae`, `puerta_abre` | «Caja abierta. Botín: 68 monedas.» |
| `CajaDistritoAbierta` (K73) | Apertura completa | Secuencia completa | «Caja del distrito abierta. Pestillo 5 retirado.» |
| `RefuerzoReme` (K07) | Bocadillo de Reme | — | «Reme te ofrece un refuerzo: lámina, ejemplo resuelto y un reto sin alarma.» |
| `LogroDesbloqueado` | Aviso o insignia que se clava | `insignia` | «Insignia conseguida: Manos limpias.» |
| `RangoNuevo` | En el resumen | — | «Nuevo rango: oficial.» |
| `RepasoProgramado` | — | — | (no se anuncia; se ve en el llavero) |
| Cambio de pantalla | — | — | Se mueve el foco al `h1`, que se lee solo; si el `h1` no cambia (rueda siguiente), se anuncia «Rueda 5 de 5». |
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
| Personas | Sesiones de juego del usuario (plan 7.6.8; temario §7.4) [usuario FP9; antes, «3 a 5 principiantes, si es posible alguien con dislexia y alguien con baja visión»] | El usuario, como principiante, con el diario de sesión; tras publicar, los datos de uso. La dislexia y la baja visión las cubren las auditorías manuales (lectura fácil, zoom, contraste), que hace él | Ninguna tarea bloqueada; ninguna lámina que anote como confusa se publica sin rediseñar |

---

## 7. Ajustes de interfaz y su efecto en cada componente

### 7.1 Lista completa de ajustes

**Dónde viven.** Los ajustes de **presentación** son **de la partida** (canon K94 y d.14): se
guardan en `localStorage` (`rc.ajustes.v1`, con número de versión, un bloque por partida, un
bloque `equipo` para P02 y P03 y un campo `activa`) y los lee `tema-inicial.js` antes de pintar
nada (arquitectura §4.7: sin destello). Los ajustes de **juego** (los que cambian reglas) viven en la
partida, en Rust (`AjustesDeJuego`). Mientras la persona no toque un ajuste que tiene equivalente en
el sistema (modo de color, movimiento, contraste), el juego **sigue al sistema en vivo**
(`matchMedia` con escucha de cambios); en cuanto lo toca, manda su elección.

La estructura, los valores y los valores por defecto son los del canon d.14 (K65), que manda sobre
esta tabla; aquí se añade dónde se refleja cada ajuste y la línea de ayuda. Diez secciones: Aspecto,
Lectura, Movimiento, Sonido, Juego, Tu perfil, Accesibilidad, Tus datos, Taller (solo escritorio) e
Información.

| Sección | Ajuste | Valores | Por defecto | Atributo o almacén | Ayuda que se muestra |
|---|---|---|---|---|---|
| Aspecto | Modo de color | Como el sistema, Según la hora, Noche, Día (K54) | Como el sistema | `data-tema="noche\|dia"` (resuelto) | «Noche: esmalte verde bajo la farola. Día: esmalte claro de oficina.» |
| Aspecto | El día empieza / La noche empieza (con «Según la hora») | 5:00-12:00 / 16:00-23:00 | 8:00 / 20:00 | `rc.ajustes` | — |
| Aspecto | Esmalte de la interfaz | De serie, Azul telégrafo (noche), Gris acero (día) | De serie | `rc.ajustes` | «Se compran en el mercado. Solo cambian el fondo.» |
| Aspecto | Contraste alto | Como el sistema, Sí, No | Como el sistema (`prefers-contrast: more`) | `data-contraste="alto"` | «Colores más intensos, bordes de 2 px y sin texturas.» |
| Aspecto | Colores para daltonismo | No, Rojo y verde, Azul y amarillo (cuando su paleta esté diseñada y verificada) (K64) | No | `data-daltonismo` | «Cambia los colores de acierto y error. Las formas y los iconos ya ayudan siempre.» |
| Aspecto | Fondos ilustrados / Texturas | Completos, Sencillos / Sí, No | Completos / Sí (No con contraste alto o lectura fácil) | `data-texturas` | «Grano del esmalte, papel y fondos de los distritos.» |
| Lectura | Tamaño del texto | 90, 100, 110, 125, 150, 175, 200 % (K53) | 100 % (o lo elegido en P03) | `--escala-texto` | «Afecta a todo el texto y al código.» |
| Lectura | Tamaño del código | Como el texto, un paso más, un paso menos | Como el texto | `--escala-codigo` | «Solo el código. Más grande hace que las líneas largas se ajusten antes.» |
| Lectura | Fuente | Archivo, Atkinson Hyperlegible Next (K50) | Archivo | `data-fuente` | «Atkinson distingue al máximo letras parecidas como l, I y 1.» |
| Lectura | Espaciado del texto | Normal, Amplio | Normal | `data-espaciado` | «Más espacio entre líneas, palabras y letras.» |
| Lectura | Lectura fácil | Sí, No | No | `data-lectura-facil` | «Textos más cortos y directos donde los haya, y una instrucción visible en cada paso.» |
| Lectura | Ancho de los párrafos | Estrecho (64 caracteres), Amplio (80) | Estrecho | `rc.ajustes` | — |
| Lectura | Líneas largas de código | Ajustar en pantallas estrechas, Ajustar siempre, No ajustar nunca | Ajustar en pantallas estrechas | `data-ajuste-codigo` | «Si no se ajustan, la ventanilla se desplaza de lado.» |
| Lectura | Mostrar términos en inglés | Sí, No | Sí | `data-ingles` | «Muestra el término original: préstamo (borrow). Ayuda a buscar en internet.» |
| Lectura | Cómo aparece el texto / Avance de los diálogos / Duración de los avisos | Entero, Letra a letra rápido, Letra a letra pausado / Manual, Automático / Normal, Larga, Hasta que los cierre | Entero / Manual / Normal | `rc.ajustes` | «Con "letra a letra", un clic muestra la frase entera.» / «Todos los avisos quedan también en "Avisos recientes".» |
| Movimiento | Animaciones | Como el sistema, Completas, Reducidas, Mínimas | Como el sistema | `data-movimiento="completo\|reducido\|ninguno"` | «Reducidas: sin desplazamientos. Mínimas: los cambios ocurren sin animación.» |
| Movimiento | La apertura | Completa en las cajas del distrito, Siempre corta, Solo el resultado | Completa en las cajas del distrito | `rc.ajustes` | «Se puede saltar siempre con cualquier tecla.» |
| Movimiento | Láminas / Velocidad de las láminas | Paso a paso, Avanzan solas / 0,5× a 2× | Paso a paso / 1× | `rc.ajustes` | «Paso a paso: tú decides cuándo avanza.» |
| Movimiento | Profundidad en los fondos / Ferro camina / Pilotos que laten | Sí, No | Sí (No con Reducidas en fondos y pilotos) | `rc.ajustes` | — |
| Sonido | General, Música, Ambiente, Efectos, Interfaz | 0 a 100 % | 80, 60, 50, 80, 60 | `rc.ajustes` | — |
| Sonido | Subtítulos de sonido | Sí, No | **Sí** (K62) | `rc.ajustes` | «Escribe abajo lo que suena: [la rueda encaja], [alarma].» |
| Sonido | Música que crece con las ruedas / Bajar la música al leer | Sí, No | Sí / Sí (−8 dB) | `rc.ajustes` | — |
| Sonido | Audio en mono / Modo calma / Silenciar al cambiar de ventana | Sí, No | No / No / Sí | `rc.ajustes` | «Mono: para oír todo por un solo oído.» / «Modo calma: sin alarmas sonoras ni música de tensión.» |
| Sonido | Alarma de la caja del distrito | Timbre, Campanilla suave, Solo visual | Timbre | `rc.ajustes` | — |
| Juego (partida) | Dificultad | Aprendiz, Oficial, Maestro | Oficial | `AjustesDeJuego` | «Se cambia cuando quieras sin perder nada.» |
| Juego (partida) | Ajustar las cerraduras a mi ritmo | Sí, No | Sí | `AjustesDeJuego` | «Solo cambia qué variante sale, nunca qué se aprende.» |
| Juego (partida) | Ofrecer pista | Nunca; Tras 2 fallos o 3 minutos; Tras 1 fallo o 90 segundos | Según la dificultad | `AjustesDeJuego` | — |
| Juego (partida) | Preguntas del porqué | Automáticas, Siempre, Solo en conceptos nuevos | Automáticas | `AjustesDeJuego` | — |
| Juego (partida) | Preguntar mi seguridad | Sí, No | Sí | `AjustesDeJuego` | «Opcional en cada rueda. Ayuda a decidir qué repasar.» |
| Juego (partida) | Ver el mecanismo mientras pienso | Según la dificultad, Siempre, Nunca | Según la dificultad | `AjustesDeJuego` | — |
| Juego (partida) | Mezclar ruedas de paradas anteriores | Sí, No | Sí | `AjustesDeJuego` | — |
| Juego (partida) | Llaves por repaso / Incluir 2 ruedas nuevas | 4 a 15 / Sí, No | 8 / Sí | `AjustesDeJuego` | — |
| Juego (partida) | El día de juego empieza a las | 0:00 a 6:00 | 4:00 | `AjustesDeJuego` | — |
| Juego (partida) | Avisar en la portada de las llaves que piden repaso | Sí, No | Sí (solo dentro del juego) | `AjustesDeJuego` | — |
| Juego (partida) | Mostrar el contrarreloj / Tiempo del contrarreloj | Sí, No / ×1, ×1,5, ×2, ×3 | **No** / ×1,5 | `AjustesDeJuego` | «La ronda del sereno: solo con llaves pulidas. Nunca en lo nuevo.» |
| Juego (partida) | Mostrar el código de error (E0382) | Sí, No | Sí | `AjustesDeJuego` | — |
| Juego (partida) | Mensaje original de `rustc` | Plegado, Desplegado, Al lado de la traducción (K61) | Plegado; las 10 primeras fichas salen desplegadas y anotadas | `AjustesDeJuego` | «Cómo aparece el mensaje en inglés en cada ficha del Escribano.» |
| Juego (partida) | Ver cómo está hecho / Consejos de Ferro | Sí, No; «Volver a ver los consejos» | No / Sí | `AjustesDeJuego` / `rc.ajustes` | — |
| Juego (partida) | Confirmar al salir de una caja / Confirmar las compras | Sí, No | No / Sí | `AjustesDeJuego` | — |
| Juego (partida) | Sugerir una pausa | A los 45, 60 o 90 minutos; Nunca | A los 60 minutos | `AjustesDeJuego` | — |
| Juego (partida) | Recordatorio de repaso (escritorio) | Desactivado, A una hora | Desactivado [usuario U17] | `AjustesDeJuego` | — |
| Tu perfil | Alias / Cómo te nombra el juego | 1 a 20 caracteres / Neutra, Femenino, Masculino | «Gato» / Neutra | `Partida.perfil` | — |
| Tu perfil | Silueta / Pañuelo / Título | 1 a 3 / los poseídos / los conseguidos o ninguno | 1 / Latón / Ninguno | `Partida.perfil` | — |
| Accesibilidad | Página que **reúne** los ajustes de las otras secciones más usados para accesibilidad (contraste, daltonismo, tamaño, fuente, espaciado, lectura fácil, animaciones, subtítulos). Son los mismos ajustes, no copias. | | | | «Los mismos ajustes que en sus secciones, reunidos aquí.» |
| Accesibilidad | Foco más visible / Tamaño de las zonas que se pulsan | Sí, No / 44 px, 56 px | No / 44 px | `rc.ajustes` | — |
| Accesibilidad | Atajos de una tecla / Cambiar los atajos | Activados, Desactivados / tabla del canon d.15 | Activados / los de serie | `data-atajos` | «Teclas como P (pista) o L (lámina). Desactívalos si chocan con tu lector o tu programa de voz.» |
| Accesibilidad | Zoom de la ventana con Ctrl (escritorio) | Sí, No | Sí | Tauri `zoomHotkeysEnabled` | «Además del tamaño del texto, agranda todo.» |
| Accesibilidad | Anunciar la narración de las láminas / Ver las láminas como tabla | Sí, No | Sí / No | `rc.ajustes` | — |
| Accesibilidad | Barra de teclas de Rust / Huecos con fichas en vez de escribir | Automática, Siempre, Nunca | Automática (en pantallas táctiles) | `rc.ajustes` | — |
| Accesibilidad | Consejos para lector de pantalla | Sí, No | No | `rc.ajustes` | «Muestra consejos como subir la puntuación del lector al leer código.» |
| Tus datos | Exportar e importar progreso, copias automáticas, partidas (hasta 6), pedir al navegador que guarde, borrar mi progreso, partidas borradas (30 días), estado del guardado, exportar diario de sesión (K111) | Acciones | — | | Web: «Tu navegador puede borrar las partidas si se queda sin espacio. Guarda una copia de vez en cuando.» / «Este navegador guarda tus partidas de forma permanente.» |
| Tus datos | Compartir datos de uso [usuario U04] (solo si la compilación los trae) | Sí, No | **No** | `datos.compartir_uso` en `rc.ajustes.v1`, por partida, nunca en la exportación | Texto y enlaces en el plan maestro 4.11.8 (K110) |
| Tus datos | Lo que se ha enviado (P38) [usuario U04] | Ver, descargar y borrar lo enviado | — | | — |
| Taller (escritorio) | Estado del taller, Preparar el taller, Comprobar mientras escribo, Autocompletado en el editor, Abrir en mi editor | Acciones y Sí/No | Comprobar: Sí; Autocompletado: No | `rc.ajustes` | «Comprobar mientras escribo: el Escribano mira tu código 1 segundo después de que dejes de teclear.» / «Mientras aprendes, escribir cada palabra ayuda a recordarla.» |
| Información | Versión, Créditos (con «Esta versión» hasta la 1.0), Licencias, Privacidad (P37, con el texto de K110), Buscar actualizaciones (escritorio), Informar de un problema, Cómo está hecho | Pantallas | — | | — |

**Ajustes que desaparecen** (canon d.14): «Modo leyenda» (pasa a la dificultad **Maestro**: pistas
más caras y botín ×1,5, K37), «Mostrar la racha» (no hay rachas, solo noches trabajadas, K36),
«Contrarreloj en llaves pulidas» (pasa a «Mostrar el contrarreloj», en Juego) y las secciones
«Texto y diálogos», «Aprendizaje» y «Controles» (sus ajustes se reparten entre Lectura, Juego y
Accesibilidad, K65).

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
| Contraste alto | Superficies: sin `esmalte-alto` intermedio (paneles = fondo con borde de 2 px). Texturas, grano, fondos ilustrados y degradados del latón: fuera. Pilotos y estados de memoria: trazos de 2,5 px. Fichas: borde completo de 2 px además de la banda. Ventanilla: fondo del modo (`#0C221C` o `#FFFFFF`) y el código en el texto de máximo contraste (sigue sin colores de sintaxis, K87). Dial: esfera blanca, aguja negra verdosa. Linterna: un recuadro de 2 px en lugar del degradado. |
| `forced-colors` (contraste del sistema de Windows) | Se respetan los colores del sistema (`Canvas`, `CanvasText`, `ButtonText`, `Highlight`). Los relieves con `box-shadow` desaparecen en ese modo, así que **todos los botones y paneles llevan un borde transparente** que el sistema pinta. Las láminas usan `currentColor` y mantienen las formas (sólido, discontinuo, doble, rayado, punteado). |
| Colores para daltonismo | Tres valores (K64): No, Rojo y verde, Azul y amarillo (este, solo cuando su paleta esté diseñada y verificada). Con «Rojo y verde» (K88): éxito en marfil o tinta con el círculo ✓, error en naranja con el octógono solo fuera de las láminas (dentro, el octógono va en el color del texto), aviso amarillo y la información en marfil o tinta; ningún semántico coincide con un `--mem-*`. Afecta a pilotos, fichas, resultado y subrayados del editor. Los estados de memoria no cambian. El óxido de las llaves mantiene su textura. |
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
| Láminas y velocidad | Manivela y lámina (P12, CMP-18). |
| Cómo aparece el texto | Bocadillos y escenas. Nunca afecta a enunciados, opciones, fichas ni código. |
| Duración de los avisos | Avisos breves (CMP-10). |
| Subtítulos de sonido | Banda CMP-28. |
| Modo calma | Alarma general → campanilla suave; capa de música de tensión fuera; el piloto rojo sigue latiendo (o queda fijo según animaciones). |
| Atajos de una tecla | Cerradura (`1` a `6`, `N`, `P`, `S`, `L`, `C`), ficha del Escribano (`O`), plano (`V`), lámina (`T`), `M`. Con «No», solo funcionan `Escape`, `Intro`, `Espacio`, flechas, `Inicio`, `Fin` y las combinaciones con `Ctrl`. |
| Preguntar mi seguridad | Selector de seguridad (CMP-26) visible u oculto. |
| Mensaje original de `rustc` | Ficha del Escribano (P10): original plegado, desplegado o al lado de la traducción; las 10 primeras fichas, siempre desplegadas y anotadas (K61). |
| Esmalte de la interfaz | Solo las tres superficies de fondo (`esmalte`, `esmalte-alto`, `pizarra`); con contraste alto o colores para daltonismo se usa la versión accesible (sistemas §8.1 y §8.3). |

### 7.3 Arranque, vista previa y restablecer

1. **Arranque sin destello.** `tema-inicial.js` (externo, por la CSP) lee `rc.ajustes.v1`, resuelve
   «Como el sistema» con `matchMedia` y pone `data-tema`, `data-movimiento`, `data-contraste`,
   `data-fuente`, `data-espaciado`, `data-lectura-facil`, `data-daltonismo` y `--escala-texto` en
   `<html>` antes de que se pinte nada.
2. **Vista previa en vivo.** Cada sección de Ajustes tiene su muestra (un bocadillo, una línea de
   código y un control) que refleja el cambio al instante; el resto de la interfaz también cambia.
3. **Restablecer esta sección**: valores por defecto + aviso con «Deshacer».
4. **Exportar progreso** no incluye los ajustes de presentación (viven en `rc.ajustes.v1`, fuera de
   la partida que se exporta) ni el consentimiento de los datos de uso, que nunca viaja en la
   exportación [usuario U04]. Propuesta: casilla «Incluir mis ajustes de lectura» en la exportación,
   para quien cambia de equipo [depende: arquitectura].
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
| Kit SaaS de tarjetas idénticas con la misma sombra | Partidas, paradas del plano, insignias, llavero, carrito y expediente son listas de cosas del mismo tipo: el atajo era una rejilla de tarjetas. | Partidas: casilleros de una misma pared (grabados, no tarjetas flotantes). Plano: una línea de tranvía. Insignias: un estuche con huecos. Llavero: un aro por parada. Carrito: filas de una caja de herramientas. Expediente: renglones con su acción, no mosaico de cifras. Relieve teñido del esmalte, nunca sombra gris común. |
| Etiquetas en mayúsculas espaciadas sobre cada título | El panel de resultado del temario («1. LA RESPUESTA», «2. POR QUÉ») y la placa del fabricante. | Subtítulos en minúscula de frase («La respuesta», «Por qué», «Por qué tentaba tu opción») y sin numeración. Las mayúsculas sostenidas quedan solo en la placa del fabricante de cada caja (diegética, una por pantalla). |
| Metadatos separados con «·» | Un diagrama de flujo de este documento usaba «·» entre bloques del panel. | Eliminado. En la interfaz, los metadatos van en frases («El Puerto. Caja fuerte 2 de 4. Rueda 4 de 5») o en líneas propias. |
| «PALABRA — fragmento» | Títulos como «Ficha del Escribano — E0382» o «El Puerto — Revientacajas». | Título llano + sello separado; títulos de ventana con punto («El Puerto. Revientacajas»). |
| Negros `#0B0B0B` o `#111` | — | El tono más oscuro es la `pizarra` `#0F2621` (verde) y la sombra `#04100D` solo con transparencia. |
| Monoespaciada para etiquetas | Teclas de atajo, cifras del HUD y números de taquilla de las láminas (la muestra HTML los ponía en Recursive). | Teclas en forma de tecla de baquelita con Archivo 600; cifras del HUD en Archivo con cifras tabulares; números de taquilla en Archivo con cifras tabulares. Recursive solo para código y nombres de variables. |
| «→» en botones | El panel del temario («Pista →»), el plan de la dirección («◀ Anterior») y la tentación en «Paso adelante». | Ningún botón lleva flechas tipográficas: «Anterior», «Siguiente», «Paso adelante» (con icono de manivela, no de flecha). |
| Estructura que no codifica información | Numerar bloques del resultado, numerar secciones de Ajustes. | Solo se numera lo que es secuencia o clave real: paradas, opciones (tecla y posición del dial), ruedas, números de la combinación, escalera de pistas, orden de lectura de un error de `rustc` y páginas del plan. |
| Degradados decorativos | Fondo de la ficha de la inspectora, botones. | Solo el brillo del latón (material), la linterna (señala la línea del pánico: informa) y la luz de sodio de la apertura (el momento único). |
| Animación de carga con brillo que recorre | Estado de carga genérico. | Huecos grabados estáticos (CMP-33). |
| Confeti o celebración genérica | Insignia conseguida, caja abierta. | La celebración es mecánica y del mundo: la cerca cae, los pestillos se retiran, la insignia se clava en el terciopelo. Y ocurre en un solo sitio: la apertura. |
| Audacia repartida | Riesgo de animar el plano, el llavero o el expediente. | Todo eso es estático; la audacia queda en el dial y en la apertura. Las llaves no se balancean, el tranvía no cruza la pantalla, la lluvia de la portada solo se oye. |

---

## 9. Pendientes y dependencias con otras secciones

| Tema | Qué falta | Sección que decide |
|---|---|---|
| Alarmas | **Resuelto por el canon** (d.3): 3 pilotos por caja; con el tercero, alarma general y la bolsa pierde la mitad una sola vez | — |
| Precio de las pistas | **Resuelto** (K33, d.5): una parte del botín de la rueda según la dificultad, dicha en monedas y en fracción | — |
| Deuda con el Tuerto (D2) | **Retirada** (K08): no hay deuda ni préstamo | — |
| Rangos | **Resuelto** (K39, d.7): los 12 de sistemas; **no hay rango por distrito** (K38) | — |
| Modo práctica, modo leyenda, examen de acceso, contrarreloj | **Resuelto** (d.10, K37): la mesa de trabajo (P08.18), la dificultad Maestro en lugar del modo leyenda, el examen y la prueba de acceso (sistemas §4.4) y la ronda del sereno (P08.17, apagada por defecto) | — |
| Botín del repaso y racha | **Resuelto** (d.6, K36): 8 por rueda y 20 al terminar; sin rachas, solo noches trabajadas | — |
| Cajas por distrito y ruedas por caja | **Resuelto** (K23, d.2): de 4 a 6 ruedas por caja; 4 cajas que cuentan («Caja 2 de 4») y la caja blindada aparte. La interfaz sigue admitiendo de 3 a 10 ruedas para las otras cajas | — |
| ¿La taquilla cuenta en el prólogo? | **Cerrado** [usuario FP12, K103]: sí, es la caja 1 de 4 del prólogo. Aplicado en P05 (anillo de 4 y nombre accesible) y P08 (placa) [usuario FP13, regla 2] | Canon (FP12) |
| Retos largos | Retos de más de 18 líneas no se leen sin desplazar a 1366 × 768 (§5.3) | Temario |
| Líneas de más de 40 columnas en los distritos 0 a 4 | Aviso de CI propuesto (§5.2) | Temario y arquitectura (xtask) |
| Narración obligatoria en cada paso de guion, máximo 160 caracteres | Regla de CI propuesta (§6.3) | Arquitectura (xtask) |
| Campo `facil` en el contenido | Formato y cobertura mínima para la 1.0 | Temario y arquitectura |
| Eventos del núcleo que la interfaz necesita y no están en `Evento` | `RuedaVuelve { reto, despues_de }` (rueda fallada que vuelve), `LlaveCambia { concepto, de, a }` (talla y óxido), `PistaUsada { reto, pista }` y `RefuerzoReme { concepto }` (K07). **Sin `DeudaTuerto`** (K08). La apertura completa es `CajaDistritoAbierta` (K73) | Arquitectura |
| Rutas (D7) y varias partidas (D8) | **Resuelto** (b.8, K27, K70) | — |
| `zoomHotkeysEnabled` y su permiso | Activarlo y probar la incidencia #16432 en S8 | Arquitectura |
| Arte | Dial SVG (esfera marfil, aguja bronce), puerta con 15 pestillos por capas y zonas pulsables, pared de casilleros, estuche, carné, versión de los renders para contraste alto (o fondo liso), secuencia de la cámara final (~6 s), farol del sereno (P08.17), estantería de trofeos (P35), pantalla de la máquina del Tuerto (P36) | Arte |
| Audio | Subtítulo de cada sonido nuevo de este documento (tic de la manivela) | Audio |
| Fichas nuevas | P33 a P36 y P08.17 a P08.19 ya tienen ficha (FP11); falta maquetar al menos el mercado (P34) y el golpe del día (P08.19) y validar los puntos marcados [propuesta] y [abierto] | Maquetas y tu revisión |
| Datos de uso y publicación temprana | La pregunta, P37, P38, P27-11, P28-15 y los textos de U05 viven en el plan maestro (4.4.1, 4.5.1, 4.5.2, 4.8.2, 4.11.3, 4.11.8, 6.11.5 y 6.11.6); esta sección solo los cita | Plan maestro |
| Pruebas como principiante | Que «rueda», «lámina» y «combinación» se entienden sin explicación; el usted del Escribano; las palabras del selector de seguridad («Lo sé», «Creo que sí», «Lo dudo»); la regla del silenciador | Sesiones de juego del usuario (plan 7.6.8) y, tras publicar, los datos de uso; sin probadores externos [usuario FP9] |

**Sin verificar en esta sesión** (confirmar en los spikes antes de implementar): código como `<ol>`
con NVDA y Narrador (CMP-15); firma exacta de `setTabFocusMode` en CodeMirror (CMP-16); `calc()` con `ch`
en *container queries* (§5.2); voces en español de la Web Speech API dentro de WebView2 (§6.6);
fiabilidad de detectar uso de teclado para los consejos (§2.6.1); forma estándar de leer la
preferencia de subtítulos del sistema (CMP-28); condiciones de uso del logotipo europeo de Lectura
Fácil (§6.6); nombres de los ajustes de puntuación en JAWS y Narrador (§6.4); soporte de
`navigator.connection.saveData` en Safari (§5.5).

---

## 10. Fuentes y verificación

**Secciones del plan usadas como fuente de verdad:** `arquitectura-decision.md`,
`direccion-creativa.md` (y su muestra `muestras/direccion-creativa-muestra.html` y los renders
`vitrina-esmaltada-*.png`), `pedagogia-temario.md`. **Desde el ajuste al canon (18-12-2026):**
`docs/plan/canon.md` (versión 1.2), `sistemas-de-juego.md` (mecánicas, modos y cosméticos) y el
capítulo 4 de `docs/PLAN_MAESTRO.md` (con 4.11.8, 6.11.5 y 6.11.6 para U04 y U05).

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
