# Canon de Revientacajas: la fuente única de verdad

> Documento del plan maestro de **Revientacajas: el golpe del siglo**, el videojuego para aprender
> Rust jugando. Lo redacta la edición jefe del plan el 16 de diciembre de 2026. Versión 1.6 del canon:
> la versión 1, la revisión 1.1 del mismo día (K81 a K107, apartado e.7), la revisión 1.2, que
> aplica tus decisiones del 16-12-2026 (K108 a K113, apartado e.8), la revisión 1.3, que aplica
> tus decisiones del 18-12-2026 sobre FP12 y FP13 (apartado e.9), la revisión 1.4, del mismo día,
> que corrige contradicciones del propio canon y entre documentos (K114 a K133, apartado e.10), la
> revisión 1.5, también del 18-12-2026, que aplica tus decisiones sobre FP6, FP9 y FP10 (apartado
> e.11), y la revisión 1.6, del 21-12-2026, que aplica tus respuestas a lo que dejaron los *spikes* de
> H0 (apartado e.12). **Aprobado por ti el 18-12-2026**, al revisar el plan [usuario].
>
> **Cambios de la versión 1.6.** Sin conflictos nuevos [usuario rev. 1.7]: los tokens `granate-texto` y
> `sobre-granate` (d.13); el nivel de animación si el sistema pide menos movimiento (d.14); las columnas
> de los retos, con 60 sin aviso y 72 como máximo, y cómo se cuenta el código de los encargos T14
> (d.17); y la forma del `id` de distrito con `[0-9]` (K115). Detalle en e.12.
>
> **Cambios de la versión 1.5.** Sin conflictos nuevos: aplica tres tareas de la Fase P que
> decidiste no hacer [usuario FP6] [usuario FP9] [usuario FP10]. Sin probadores externos, las rondas
> con principiantes `R1` a `R4` pasan a ser sesiones de juego tuyas, con el diario de sesión, y tras
> publicar se contrastan con los datos de uso (a.3, b.11, K100, K111 y plan maestro 7.6.8); la ronda 0
> se queda. U13 queda **sin objeto** (f.1 y f.3). Sin registro de horas, el avance se mide por hitos
> terminados y fechas (d.18). Sin autenticación en dos pasos en GitHub. Con tu revisión del plan,
> el canon queda aprobado y la Fase P, cerrada el 18-12-2026 (d.18). Detalle en e.11.
>
> **Cambios de la versión 1.4.** Quince arreglos sin decisión tuya (K114 a K128): el ejemplo de
> desbordamiento de `J02`, que no compilaba; los minutos del llavero (K95); prefijos nuevos para que
> ningún código signifique dos cosas (`banco-central`, `PL05.1`, `CA1`, `CE1`, `E2E-01`, `SJ1`, `DS1`
> y `PJ0`, en a.3); T13 «con red» en la web; dos nombres internos (`al_acertar` y «tiempos de vida»);
> los presupuestos de la portada (d.17); el icono de `primer_clac`; dos excepciones de b.10
> («vitrina esmaltada» y la linterna de la mochila); la hucha en el MVP; y las llaves secundarias en
> el formato de los retos (d.8). Los otros cinco (K129 a K133) los decidiste el mismo día, los cinco
> con la opción recomendada [usuario rev. 1.4] (opciones en [`propuestas-fase-p.md`](propuestas-fase-p.md),
> apartado C): d.8, d.11, b.1, b.5, d.5 y b.6. Detalle en e.10.
>
> **Cambios de la versión 1.3.** K97 y K103 quedan cerrados [usuario FP12]: el MVP lleva 73 retos
> (17 + 28 + 28), el banco pasa a 557 retos y las piezas evaluables a 580 (c.2 y d.1), y la
> taquilla de la estación es la caja 1 de las 4 del prólogo (d.2). Las cuatro reglas de FP13
> quedan escritas [usuario FP13]: las llaves `C00.1` a `C00.9` (plan maestro 2.6), la placa del
> prólogo (d.2), el silenciador que se gasta al probar (b.5 y d.5) y la parada «Convalidada» en el
> plano (plan maestro 1.10.3). Detalle en e.9.
>
> **Cambios de la versión 1.2.** U01 a U06 pasan a decididas y las diez decisiones de f.2 quedan
> aceptadas sin cambios (f.1 a f.3). U01, U02, U03 y U06 coinciden con la recomendación y no
> cambian el diseño (c.2, d.18, K29 y K77). U04 = (b), datos de uso anónimos opcionales, entra en
> a.2, a.3, a.5, b.4, b.8 a b.11, d.11, d.14, d.17, d.18, K47 y K79. U05 = (c), el MVP en
> `revientacajas.joseardiles.online` con el modo clásico mudado antes a
> `revientacajas-terminal.joseardiles.online`, entra en a.2, a.3, a.5, b.7 a b.11 y d.18. Qué
> cambió y dónde, decisión por decisión: e.8. La revisión del 17-12-2026 corrige el diseño de U04 sin
> cambiar ninguna decisión: sin «anónimos» en pantalla, edad mínima de 16 años y una sola redacción
> de la regla «U04 no retrasa el MVP» (e.8).
>
> **Este documento manda sobre todas las secciones** de `docs/plan/secciones/` y sobre las maquetas
> de `docs/plan/maquetas/`. Si una sección dice otra cosa, vale lo que dice aquí y la sección se
> corrige (lista de cambios en el apartado e.2).
>
> Marcas: **[canon]** = decisión nueva que toma este documento para cerrar un conflicto;
> **[usuario Uxx]** = viene de una decisión del usuario (apartado f): si ya está tomada, f.1 dice
> cuál eligió; si no, lo que dependa de ella espera;
> **[estimación]** = cifra de partida que se recalibra con pruebas de juego; **[cálculo]** = cuenta
> hecha por esta edición a partir de cifras de las secciones o del plan maestro;
> **[propuesta]** = lo propone el diseño de una decisión tuya (plan 6.11.5 y 6.11.6) y vale mientras
> no digas otra cosa; **[sin verificar]** = dato que no se ha podido comprobar en una fuente.

---

## Índice

- [a) Cómo usar este canon](#a-cómo-usar-este-canon)
- [b) Glosario canónico del mundo y de la interfaz](#b-glosario-canónico-del-mundo-y-de-la-interfaz)
- [c) Tabla maestra: paradas, temario, Libro, conceptos, metáforas y cajas del distrito](#c-tabla-maestra-paradas-temario-libro-conceptos-metáforas-y-cajas-del-distrito)
- [d) Cifras canónicas](#d-cifras-canónicas)
- [e) Registro de conflictos resueltos](#e-registro-de-conflictos-resueltos)
- [f) Decisiones que debe tomar el usuario](#f-decisiones-que-debe-tomar-el-usuario)

---

## a) Cómo usar este canon

### a.1 Por qué existe

Doce especialistas escribieron sus secciones a la vez. Cada una es sólida, pero juntas se
contradicen en cosas que el jugador vería en cada pantalla: cómo se llama el compilador, cuántas
ruedas tiene una caja, qué pistas vende el Tuerto, qué dice un botón o qué ruta tiene una pantalla.
La hoja de ruta ya lo avisaba: «Antes de construir, se unifican los nombres» (hoja de ruta §0) y
reservaba una Fase P para ello (hoja de ruta §2). Este canon es el resultado de esa fase: **una sola
respuesta para cada pregunta**. Sustituye al archivo `nomenclatura.md` que proponía la tarea P2 de
la hoja de ruta (§2.2).

### a.2 Orden de autoridad

1. **Este canon.**
2. **La sección que manda en el tema** (tabla de abajo), en todo lo que el canon no diga.
3. **Las maquetas** (`docs/plan/maquetas/*.html` y `secciones/maquetas.md`): son la referencia
   visual. Si contradicen al canon, se ajustan.
4. **Las propuestas de arquitectura descartadas** (`arquitectura-propuesta-rust-web.md`,
   `-bevy.md` y `-hibrido.md`): solo historia. Nunca mandan.

| Tema | Manda | Archivo |
|---|---|---|
| Mundo, personajes, lugares, metáforas, identidad visual, tokens, movimiento, voz y tono | Dirección creativa | `direccion-creativa.md` |
| Pedagogía: conceptos, objetivos, corte de retos, tipos de reto, malentendidos, proyecto final | Temario | `pedagogia-temario.md` |
| Mecánicas, economía, progresión, dominio, modos, insignias, valores de los ajustes, guardado | Sistemas de juego | `sistemas-de-juego.md` |
| Pantallas, navegación, componentes, accesibilidad, textos de interfaz | UX | `ux-pantallas-y-componentes.md` |
| Técnica, seguridad, frontera Rust y TypeScript, despliegue | Arquitectura | `arquitectura-decision.md` |
| Formato del contenido, corrección de respuestas, validación en CI, guía de autoría | Motor | `motor-de-retos-y-contenido.md` |
| Producción de arte y audio, formatos y presupuestos de recursos | Arte | `arte-y-audio-produccion.md` |
| Fases, hitos, calidad, riesgos y costes | Hoja de ruta | `hoja-de-ruta.md` |
| Datos de uso anónimos y privacidad [usuario U04]; publicación en el dominio principal y mudanza del modo clásico [usuario U05] | Plan maestro, porque las secciones son anteriores a estas decisiones | `../PLAN_MAESTRO.md`: 6.11.6 y 4.11.8 (U04) y 6.11.5 (U05) |

### a.3 Cómo se cita

«(sistemas §3.3)» significa `docs/plan/secciones/sistemas-de-juego.md`, apartado 3.3. Las
abreviaturas son las de la tabla: dirección, temario, sistemas, UX, arquitectura, motor, arte,
maquetas y hoja de ruta. Los conflictos se citan como **Knn** (apartado e) y las decisiones del
usuario como **Unn** (apartado f).

**Prefijos de identificadores [canon K91].** Cada familia tiene el suyo, para que un mismo código no
signifique dos cosas:

| Familia | Prefijo y ejemplo |
|---|---|
| Decisiones del usuario | `U01` a `U19` |
| Pantallas y sus variantes | `P01` a `P38`, `P08.17`, `P17.1` |
| Tipos de reto | `T01` a `T14` |
| Conceptos, retos y cajas del distrito | `C05.4`, `R05.1`, `J05` |
| Tareas de la Fase P | `FP1` a `FP15` |
| Recursos de arte | `ART-U01`, `ART-T01`, `ART-P01`, `ART-D01`, `ART-S01`, `ART-A01`, `ART-I01`; los fondos conservan `F00` (no chocan) |
| Componentes de la interfaz | `CMP-01` a `CMP-33` |
| Riesgos | Del registro general `R01` (siempre con dos cifras); de diseño `RD1`; técnicos `RT1` |
| Gravedad de los defectos | `G1` a `G4` |
| Ronda 0 y sesiones de prueba | `R0`, tu ronda 0 (una cifra; los riesgos llevan siempre dos). `R1` a `R4`, las rondas con principiantes ajenos, quedan **retiradas** [usuario FP9]: las sesiones de prueba de cada hito no llevan código, se nombran por su hito («sesión de H1», «sesión de H2», «sesión de la v0.6», «sesión de H4»; plan maestro 7.6.8) |
| Recorridos de extremo a extremo (Playwright) | `E2E-01` a `E2E-24`, siempre con dos cifras (antes `R1` a `R24`) (K118) |
| Plantillas de retos | `PL05.1`, con sus variantes `PL05.1~1` (antes `P05.1`, que chocaba con las pantallas) (K116) |
| Criterios | De la decisión de arquitectura, `CA1` a `CA10`; comunes a cada entrega de la hoja de ruta, `CE1` a `CE8` (antes `C1`, que chocaba con los conceptos `C10`) (K117) |
| Listas propias de sistemas | Resumen de decisiones `SJ1` a `SJ15` (antes `S1`, como los *spikes*); desviaciones `DS1` a `DS16` (antes `D1`); fases de prueba `PJ0` a `PJ3` y `PJA` (antes `P0`, como las pantallas) (K119); desde la revisión 1.5, `PJ0` y `PJA` no se hacen y `PJ1` a `PJ3` quedan como registro de la propuesta de sistemas, porque no hay probadores externos [usuario FP9] (e.11) |
| *Spikes* y fases del Banco | `S1` a `S12`; `PF1` a `PF6` |
| Hechos de los datos de uso [usuario U04] | `H01` a `H17`, siempre con dos cifras y, en la prosa, con su nombre (`H04 rueda`); los hitos llevan una cifra o una letra (`H-P`, `H0`, `H1a`, `H1`) (K113) |

Las secciones de detalle conservan los prefijos antiguos hasta la tarea FP3, salvo los de la revisión
1.4 (K115 a K119), que ya están aplicados. Las listas «D» de otras secciones (UX D4, motor D3,
maquetas D13) se citan siempre con el nombre de la sección delante. La carpeta del Banco Central es
`banco-central`, sin número (K115).

### a.4 Cómo se mantiene

- **Cambiar el canon** exige una *pull request* (petición de cambio en GitHub) que toque a la vez
  este archivo, su entrada en el registro (e) y las secciones afectadas.
- **Si aparece un conflicto nuevo**, se anota en (e) como «abierto» y no se produce contenido que
  dependa de él hasta cerrarlo.
- **Términos prohibidos en la CI.** La integración continua (CI: las comprobaciones automáticas que
  se ejecutan en cada cambio) rechaza los términos de la tabla b.10 en `contenido/` y en los textos
  de `app/`. Es la mitigación del riesgo R02 de la hoja de ruta (§9).
- **Las secciones no se reescriben a mano de una vez.** La tarea FP3 de la Fase P (hoja de ruta §2.2)
  aplica este canon con buscar y sustituir revisado, archivo por archivo, siguiendo la lista e.2.

### a.5 Palabras técnicas de este documento

El canon lo leerá quien construye el juego, pero también quien aprende Rust desde cero. Estas son
las palabras técnicas que más aparecen; el resto se explica la primera vez que sale.

| Palabra | Qué quiere decir aquí |
|---|---|
| Rust | El lenguaje de programación que enseña el juego. |
| `rustc` | El compilador de Rust: el programa que lee tu código, lo revisa y lo convierte en un programa que se puede ejecutar. En el juego lo personifica el Escribano. |
| Compilar y ejecutar | Compilar es traducir y revisar el código. Ejecutar es poner en marcha el programa ya traducido. |
| Núcleo | La parte del juego escrita en Rust (`crates/nucleo`): decide si una respuesta es correcta, cuánto botín das, qué repasar. |
| WASM (WebAssembly) | Formato en el que el núcleo de Rust se ejecuta dentro del navegador. |
| Svelte y TypeScript | Las herramientas de la interfaz (lo que se ve y se pulsa). |
| Tauri | El programa que convierte la web del juego en una aplicación de escritorio para Windows. |
| TOML | Formato de texto sencillo en el que se escriben los retos. |
| Ruta | La dirección de una pantalla, por ejemplo `/plano`. |
| Token de diseño | Un nombre para un color o una medida (`--esmalte`, `--radio-boton`) que se usa en todo el juego. |
| Contraste | Cuánto se distingue un texto de su fondo. Se mide con un número: 4,5:1 es el mínimo para texto normal según las pautas WCAG. |
| Worker | Un programa pequeño que Cloudflare ejecuta en sus servidores. La web del juego son archivos estáticos que sirve un Worker sin código propio; los datos de uso los recibe otro Worker aparte, en la ruta `/datos/*` [usuario U04]. |
| D1 | La base de datos de Cloudflare donde el Worker de datos guarda los hechos que alguien decide compartir, durante 180 días. |
| URL de versión | Dirección de prueba de `workers.dev` con un alias (`pr-12`, `candidata`). Solo se enciende para pruebas técnicas sin personas y se apaga al terminar; se trata como pública: no se protege con Cloudflare Access [usuario FP14]. Las versiones internas se juegan solo en local, en tu equipo. Nunca es el dominio principal [usuario U05]. |

---

## b) Glosario canónico del mundo y de la interfaz

Columnas: **término canónico**, **qué es**, **término técnico de Rust asociado** (si lo hay) y
**prohibido o sinónimos a evitar**. Lo marcado como prohibido no puede aparecer en textos que vea
el jugador; algunos términos se permiten dentro del código del juego y se dice en la columna.

### b.1 Personajes

| Término canónico | Qué es | Rust asociado | Prohibido o a evitar |
|---|---|---|---|
| **El jugador** (alias; por defecto, «Gato») | Recién llegado a Herrumbre, aprendiz de la banda. Elige alias (1 a 20 caracteres), trato (neutro, femenino o masculino), silueta (3) y pañuelo. Dirección §2.6; UX P03; sistemas §9.6. | Quien aprende | «Usuario» en textos del juego (dirección §9.5) |
| **El Jefe** (Aurelio Ferrán) | Organiza el golpe del siglo y da los planes de cada distrito. Al final se revela que es Aurelio Ferrán, el cerrajero que construyó todas las cajas. Su base es la trastienda de la **Relojería La Puntual**. Dirección §2.6. | Explica el concepto de cada distrito y cita el Libro | Desvelar su nombre real antes del giro |
| **El Tuerto** (Tobías Lupiáñez) | Vende en el mercado negro. Su **carrito** ofrece las pistas dentro de una rueda; su **mercado** vende cosméticos; su **máquina** es el modo clásico. Dirección §2.6; sistemas §3.9, §3.10 y §5.7. | La escalera de pistas | Que «fíe» o apunte deudas (K08) |
| **Reme** (Remedios Albiol, «la Telegrafista») | Compañera de banda y mentora durante los retos: explica en llano, normaliza el error, propone «Bajar una marcha» y da el **refuerzo** tras dos fallos seguidos (también cuenta «No lo sé todavía», K131). Dirección §2.6; temario §6.6. | Explicaciones en llano | «Refuerzo del Tuerto» (K07) |
| **Ferro** | Cangrejo de cuerda de latón que construyó Reme; guiño a Ferris, la mascota de Rust. Es el puntero de los consejos: camina de lado y señala. No habla: hace clic-clic. Dirección §2.6. | Ninguno (guía de interfaz) | «Ferris» como nombre del personaje |
| **El Palanca** (Rómulo Bravo) | Rival. Su código es el antiejemplo: `unwrap()` en todo, clona sin pensar. Da pie a «Arregla el desastre del Palanca». Dirección §2.6. | Depurar código ajeno | Presentarlo como malvado |
| **La inspectora Montero** (Asunción Montero) | Llega cuando el programa entra en **pánico al ejecutar**. Su firma es el **cono de linterna** sobre la línea del pánico. Dirección §2.6. | *Panic*, errores en tiempo de ejecución; en la expansión, `RefCell` | Usar la linterna como pista (K02) |
| **El Escribano** | Autómata de latón que vive en cada cerradura. **Es `rustc`**: lee el código antes de dejar moverse el mecanismo y escribe los errores reales en una **ficha**. Único personaje que **habla de usted**. Dirección §2.6. | El compilador `rustc` | **«El Perito»** (K01); «informe del Escribano» |
| **El maestro desaparecido** | El retrato del Barrio de los Gremios: es Ferrán de joven. Pista del giro. Dirección §2.5. | Ninguno | Ninguno |
| **El sereno** | Hace la ronda del modo contrarreloj con un farol que se apaga. Sistemas §5.5. | Ninguno | «Reloj», «cronómetro» en la interfaz del modo |

### b.2 Lugares y mundo

| Término canónico | Qué es | Rust asociado | Prohibido o a evitar |
|---|---|---|---|
| **Herrumbre** | Puerto inventado en unos años treinta que nunca existieron. Todo se oxida menos las cajas de Ferrán, porque tienen reglas. Dirección §2.1. | Guiño a *rust* (óxido), explicado una sola vez por Reme | Referencias a países, guerras o políticos reales |
| **Ferrán y Cía.** | La cerrajería que fabricó todas las cajas. Su placa es la única mayúscula espaciada permitida («FERRÁN Y CÍA.»). Dirección §2.1 y §4.2. | Ninguno | Otras mayúsculas espaciadas |
| **El Libro** | El manual de Ferrán. En el juego es el *Rust Book*; se enlaza su traducción en <https://book.rustlang-es.org>. Dirección §2.1. | *The Rust Programming Language* | Ninguno |
| **Línea 1** | La línea de tranvía que recorre las paradas en orden. Es el selector de distritos. Dirección §2.3. | Ninguno | «Mapa de niveles» |
| **Parada** | Número de un lugar en la Línea 1: de **0 a 15** y la **★** del Banco Central. Dirección §2.2. | Un capítulo del temario (salvo la 6, que reúne dos) | «Nivel», «capítulo» en la interfaz |
| **Distrito** | El lugar de una parada (por ejemplo, El Puerto). En la interfaz se dice «Parada 5: El Puerto». | Ídem | «Nivel» (K27); en el código, la carpeta es `contenido/distritos/` (motor §9.1) |
| **Sala** | Parte de un distrito con su propio capítulo del temario. Solo existe en el Archivo Municipal: **sala «Ventanillas de consulta»** (`p06a`) y **«Sala de recortes»** (`p06b`). [canon] | Capítulos 6 y 7 del temario | «Ala», «ala de mapas», «sala de lectura» (K10) |
| **Banco Central de Herrumbre** | El destino final (★). Su **cámara** tiene **15 pestillos**, uno por distrito. Dentro hay un taller, no dinero. Dirección §2.2 y §2.4. | Proyecto final (Libro 12 y todo) | «Bóveda» en la interfaz |
| **La cámara** | Solo la cámara acorazada del Banco Central. [canon] | Ninguno | «Cámara opcional» para las cajas extra de un distrito (K09) |
| **Relojería La Puntual** y su **trastienda** | Base del Jefe. La trastienda reúne el aspecto del jugador, trofeos, la mesa de trabajo y las láminas. Dirección §2.6; sistemas §8.5. | Ninguno | Ninguno |
| **Bar La Ganzúa** | Bar de la banda en el Barrio de los Casilleros (parada 1): escenas del acto I. [canon] (hoja de ruta C04) | Ninguno | Que sea el escenario del prólogo (K03) |

Los lugares concretos de cada parada están en la tabla c.3.

### b.3 Estructura del juego

| Término canónico | Qué es | Rust asociado | Prohibido o a evitar |
|---|---|---|---|
| **El plan del Jefe** | Mini-lección de 5 a 8 minutos al empezar un distrito, con micro-preguntas y 2 preguntas «sin chuleta» al final. UX P07; temario §1.2. | *Briefing* (solo en la documentación) | «Briefing» en la interfaz (K14) |
| **Caja** | Grupo de **4 a 6 ruedas** que se abren seguidas. Tipos: **hucha**, **caja fuerte**, **caja blindada** (opcional) y **caja del distrito**. Sistemas SJ1; tabla d.2. | Lo que el temario llamaba «golpe» | «Golpe» para un grupo de retos; «nivel» (K20, K23) |
| **Hucha** | Primera caja de cada distrito: 4 ruedas, las más guiadas. Sistemas §1.3. | Ninguno | Ninguno |
| **Caja fuerte** | Cajas 2 y 3 de cada distrito: 4 o 5 ruedas. Sistemas §1.2. | Ninguno | Ninguno |
| **Caja blindada** | Caja **opcional** de 6 ruedas, más difícil y con más botín. 12 distritos la tienen. [canon] (antes «cámara opcional» en sistemas §1.3) | Ninguno | «Cámara», «cámara opcional» (K09) |
| **Caja del distrito** | La última caja de cada distrito (`J00` a `J16`). En la web se **monta**; en escritorio, con el taller preparado, se **escribe código real** desde `J03`; `J00` a `J02` son siempre de montaje (K98). Al abrirla se retira el pestillo. Sistemas SJ1; motor §0.1. | Jefe del capítulo del temario | «Bóveda», «jefe» en la interfaz; en el código, `caja_distrito` en vez de `boveda` (K73) |
| **Rueda** | Un reto, tal como lo ve el jugador. Al acertar, su muesca se alinea. «Rueda 3 de 5». UX §1.2. | Un reto | «Cerradura» como unidad que se cuenta; «pregunta» |
| **Ranura** | Hueco de una caja con su concepto, su nivel y al menos 2 variantes. Solo existe en el contenido. Sistemas §3.1. | Ninguno | Ninguno |
| **Variante** | Un reto completo del banco (un archivo TOML). Tras un fallo, la rueda vuelve con **otra** variante. Sistemas §3.1; motor §0.1. | Ninguno | «La misma pregunta» |
| **Combinación** | La respuesta del jugador. Se prueba con «Probar combinación». UX §1.2. | Ninguno | «Respuesta» en los botones; «Enviar» |
| **La cerradura** | Nombre de la **pantalla** de reto (P08) y del mecanismo de la caja. | Ninguno | Contar «cerraduras» como retos |
| **Nivel N1, N2, N3** | Dificultad de un reto: reconocer, aplicar, analizar. Temario §3.3. | Ninguno | Usar «nivel» para un distrito |
| **Revisión del Jefe** | Ensayo corto sin alarmas antes de la caja del distrito si hay llaves flojas. **Nunca bloquea**. Sistemas §1.3. | Ninguno | Ninguno |
| **Prueba de acceso** | Al entrar en una parada sin empezar: 8 ruedas N2-N3, sin pistas ni alarmas; con 7 de 8 la parada queda **convalidada**. Sistemas §4.4. | Evaluación diagnóstica | «Examen» para esta prueba |
| **Examen de acceso** | Tras 2 cajas con más del 90 % sin pistas: 5 ruedas N3; con 4 de 5 se va directo a la caja del distrito. Sistemas §4.4. | Ninguno | Ninguno |
| **La apertura** | El único momento orquestado: al pulsar «Girar la manivela» tras alinear todas las ruedas. Completa en la caja del distrito (2,6 s) y corta en las demás (unos 0,8 s). Dirección §5.2. | Ninguno | «Abrir» a secas como botón |
| **Pestillo** | Progreso global: 15 en la cámara del Banco. **Echado**, **retirado** o **retirado y dorado**. Sistemas §4.3. | Un distrito terminado | «16 pestillos» |
| **Fases del Banco Central** | Las 6 partes del proyecto final (PF1 a PF6). Temario §7.5. | Proyecto del capítulo 12 del Libro | Ninguno |

### b.4 Progreso y economía

| Término canónico | Qué es | Rust asociado | Prohibido o a evitar |
|---|---|---|---|
| **Botín** | Las monedas del juego. Premian la **precisión**. Solo se gastan en cosméticos y en el silenciador. Sistemas §4.1. | Ninguno | «Dinero», «puntos» |
| **Bolsa** | Botín de la caja en curso, aún sin cobrar. Pasa al monedero al girar la manivela. Sistemas §3.2. | Ninguno | Ninguno |
| **Monedas** (monedero) | Botín acumulado. En el HUD: «Monedas 340». | Ninguno | Ninguno |
| **Prima de la caja** | Extra al abrir una caja según las alarmas: +25 %, +10 % o nada. Sistemas §3.3. | Ninguno | Ninguno |
| **Oficio** | Puntos de esfuerzo por aprender. **Nunca baja.** Da el rango. Sistemas §4.2. | Ninguno | «Experiencia», «XP» |
| **Rango** | 12 rangos del carné de la banda, de «Billete de ida» a «Llave maestra de Herrumbre». Sistemas §4.2. | Ninguno | Rango por distrito o por capítulo (K38) |
| **Estrellas de oficio** | Después del rango 12, una estrella por cada 3000 puntos por encima de 18 000. | Ninguno | Ninguno |
| **Llave** | Un concepto del temario (`C05.4`). Hay **148**. Sistemas §4.7. | Un concepto | Ninguno |
| **Llavero** | Todas tus llaves, en un **aro** por parada (16 aros). | Dominio por concepto | «Árbol de habilidades» |
| **Talla de una llave** | **En bruto** (sin aciertos), **tallada** (1 a 3 dientes), **pulida** (dominada) y **consolidada** (dominada en la caja 5 de Leitner). Sistemas §4.7. | Nivel de dominio | Mezclar talla y óxido en una sola escala (K66) |
| **Óxido** | Recordatorio de repaso, aparte de la talla: **leve**, **medio** o **fuerte**. **Nunca baja nada.** Sistemas §4.7. | Repaso espaciado vencido | **«Con polvo»** (K06) |
| **Caja de Leitner** | Escalón interno del repaso espaciado (0 a 5). No se enseña al jugador con ese nombre. En los documentos se escribe siempre «caja de Leitner» para no confundirla con una caja del juego. [canon] | Repetición espaciada | «Caja» a secas cuando hablamos de Leitner |
| **Insignia** | Un logro. Se clava en el **estuche** con fecha y lugar. Sistemas §6. | En el código, `logro` (`logros.toml`) | «Logro» en la interfaz; «vitrina» (K16) |
| **Metal** | Lo que se ve de cada insignia: **hierro**, **latón**, **plata** o **pan de oro**. Sistemas §6.1; maquetas §7.2. | Ninguno | Porcentajes de jugadores que la tienen (K47, K112) |
| **Título** | Línea bajo el alias, ganada con insignias y rangos. | Ninguno | Ninguno |
| **Trofeo** | Objeto de la estantería de la trastienda (uno por distrito y el del Banco). | Ninguno | Ninguno |
| **Expediente** | Pantalla de estadísticas: Resumen y Diario, con acceso al Llavero y a las Insignias. Sistemas §7.2; UX P19. | Métricas | «Ficha del ladrón» (temario §7.2) |
| **Noches trabajadas** | Total de días con un repaso terminado. **Nunca baja.** Sistemas §7.1. | Ninguno | **«Racha»** (K36) |
| **Obras de Herrumbre** | Mejoras de la ciudad que se pagan con botín y se ven en la vista Ciudad (17). Sistemas §8.4. | Ninguno | Ninguno |
| **Sellos** | Uno por cada golpe del día terminado; 40 diseños en el álbum del Cuaderno. Sistemas §5.4. | Ninguno | Ninguno |
| **Esmalte de la interfaz** | Tema alternativo de color comprado en el mercado: «Azul telégrafo» (noche) o «Gris acero» (día). Sistemas §8.3. | Ninguno | «Tema» para esto (el atributo `data-tema` es el modo de color, K51) |

### b.5 Ayudas, errores y explicaciones

| Término canónico | Qué es | Rust asociado | Prohibido o a evitar |
|---|---|---|---|
| **Pista** | Ayuda del Tuerto dentro de una rueda. Tres, **siempre en orden**: estetoscopio, rayos X y chuleta. Nunca dan la solución ni eliminan opciones. Sistemas §3.9. | Ninguno | «Linterna», «ganzúa» como pistas (K02); «pistas del estetoscopio» para el conjunto |
| **Estetoscopio** (pista 1) | Qué concepto está en juego y una pregunta guía. Botón «Usar el estetoscopio». | Ninguno | «Escuchar la cerradura» como nombre de la pista (es la frase del Tuerto, no el nombre) |
| **Rayos X** (pista 2) | Dónde mirar: resalta las líneas decisivas y abre la lámina justo antes de la línea conflictiva. | Ninguno | Llamar «rayos X» a «Ver cómo está hecho» (K11) |
| **Chuleta** (pista 3) | Un ejemplo **parecido, no igual**, resuelto y comentado. | Ejemplo resuelto | «Remate», «deja dos opciones» (K31, K32) |
| **Silenciador** | Consumible del mercado (30 monedas, hasta 3 en el bolsillo). Se pone **antes** de probar: si esa combinación falla, no se enciende piloto. La rueda vuelve igual con otra variante. **Se gasta al probar la combinación, acierte o falle**; con «No lo sé todavía» no se gasta y sigue puesto [usuario FP13]. Sistemas §3.10. | Ninguno | «Otro intento», «segundo intento» (K30) |
| **Refuerzo de Reme** | Gratis, tras 2 fallos seguidos en el mismo concepto; «No lo sé todavía» cuenta como uno de ellos [usuario rev. 1.4, K131]: lámina con el código del reto, ejemplo resuelto y un reto de completar sin alarma. [canon] Temario §6.6. | Ninguno | «Refuerzo del Tuerto» (K07) |
| **Bajar una marcha** | Tras la alarma general, Reme ofrece terminar la caja sin alarmas y con ruedas más guiadas (botín al 50 %). Sistemas §3.3. | Ninguno | Ninguno |
| **«No lo sé todavía»** | Botón siempre visible: abre la explicación completa sin encender piloto. Sistemas §3.5. | Ninguno | «Me rindo», «Saltar» |
| **«Casi»** | En retos de dos pasos, primer paso bien y segundo mal: sin piloto; para el dominio cuenta como fallo. Sistemas §3.5. | Ninguno | «Acierto con una pista» (K34) |
| **Pregunta del porqué** | Tras un acierto, el Escribano pide la razón: «Conforme. Dígame por qué.» Sistemas §3.8. | Ninguno | Ninguno |
| **Seguridad** | Selector opcional antes de probar: «Lo sé», «Creo que sí», «Lo dudo». No toca el botín. Sistemas §3.6. | Metacognición | «1 a 3 ganzúas» (K17) |
| **Piloto** y **alarma** | Cada fallo enciende un piloto rojo; hay 3 por caja. Con el tercero salta la **alarma general**. Sistemas §3.3. | Ninguno | «Vidas» |
| **Ficha del Escribano** | Cómo se presenta un error de compilación real de `rustc`: artículo, líneas marcadas, «Cómo arreglarlo» y mensaje original anotado. UX P10; maquetas §5.4. | *Compiler error* | «Informe del Perito», «informe» (K01, K19) |
| **Artículo** | El código del error en la ficha: «Artículo E0382». UX §1.2. | Código de error `E0382` | Ninguno |
| **Nota al margen** | Un aviso del compilador: no impide abrir. Dirección §2.6. | *Warning* | «Error» para un aviso |
| **Parte de la inspectora** | Cómo se presenta un pánico al ejecutar: cono de linterna sobre la línea, mensaje real y lámina del estado. UX P11. | *Panic* | Que el Escribano explique pánicos |
| **Lámina** | Explicación visual paso a paso de lo que hace el código. Hay **20 láminas** (L00 a L19) y **69 guiones**. Dirección §6; motor §8.1. | Modelo de memoria, préstamos, tipos | «Animación» como nombre del objeto; «Almacén» (K05) |
| **Guion** | Archivo que describe paso a paso una lámina para un programa concreto. Motor §0.1. | Ninguno | Ninguno |
| **Manivela** | El grupo de controles de una lámina: «Al principio», «Paso atrás», «Paso adelante», «Hasta el final». UX D1. | Ninguno | «Girar la manivela» dentro de una lámina (K55) |
| **Sellos de las láminas** | «Conforme» (compila), «Movido» (valor movido) y «Simplificado» (la metáfora deja algo fuera y lo dice). Dirección §6.1. | Ninguno | Ninguno |
| **Cuaderno** | Apuntes automáticos por concepto, glosario, láminas ya vistas, artículos del Escribano, ideas a revisar y álbum de sellos. UX P20. | Ninguno | «Códex», «Archivo» como pantalla (K15); «Archivo de láminas» (K18) |
| **Etiqueta de equipaje** | Ayuda emergente con la definición de un término del glosario. Dirección §4.9. | Ninguno | «Tooltip» |
| **Idea a revisar** | Concepción errónea detectada (mismo distractor elegido 2 veces). Sistemas §7.1. | Malentendido (en el contenido) | «Error tuyo» |
| **Ver cómo está hecho** | Modo opcional que enseña la función real del núcleo que evaluó tu respuesta. Arquitectura §4.12; UX D12. | Código del juego | «Rayos X» (K11) |

### b.6 Metáforas didácticas: del mundo a Rust

La tabla une el vocabulario de las láminas con el término real. Fuentes: dirección §9.3 y §4.1.5,
temario apéndice B y §3.4. El ajuste «Mostrar términos en inglés» añade el original entre
paréntesis.

| En el juego | Se escribe en la interfaz | Término de Rust | Definición de una línea | Forma e icono (nunca solo color) |
|---|---|---|---|---|
| La llave patentada | *ownership* (propiedad), dueño | *ownership*, *owner* | Cada valor tiene un único dueño. | Contorno sólido; llave con chapa |
| Entregar la llave | mover | *move* | Pasar la propiedad a otra variable o función. | Gancho vacío y sello «Movido» |
| Fotocopia | copiar | `Copy` | Tipos que Rust duplica al asignarlos porque copiarlos tal cual es seguro: números, `bool`, `char`, pases de visita y tuplas o arrays de ellos. No depende del tamaño: un formulario propio no se fotocopia salvo que lo pidas con `#[derive(Clone, Copy)]`. | Dos hojas desplazadas |
| Encargar una taquilla gemela | clonar | `clone()` | Copia explícita del contenido en otra taquilla, con su propia llave y su coste. | Dos taquillas y un relojito |
| Pase de visita | préstamo, referencia | `&` | Usar un valor sin quedártelo; muchos a la vez. | Contorno discontinuo; ojo |
| Pase de obra | préstamo mutable | `&mut` | Usar y modificar sin quedártelo; uno solo y sin pases de visita. | Contorno doble; **llave inglesa** |
| El Escribano revisando pases | comprobador de préstamos | *borrow checker* | La parte del compilador que vigila los préstamos. | Ninguno |
| Vaciar la taquilla | liberar | *drop* | Devolver la memoria al cerrarse el ámbito del dueño. | Contorno punteado; taquilla vacía |
| El mostrador con bandejas | pila | *stack* | Memoria para valores de tamaño conocido al compilar. | Bandejas apiladas |
| La consigna (con taquillas) | montículo | *heap* | Memoria para valores de tamaño variable. | Taquillas numeradas |
| Casillero con etiqueta, lacrado o con tapa | variable inmutable o mutable | `let`, `mut` | Una caja con nombre que guarda un valor. | Lacre o tapa abierta |
| Misma etiqueta en un casillero nuevo | sombreado | *shadowing* | Declarar otra variable con el mismo nombre. | Ninguno |
| El molde de tamaño fijo; la báscula | tipos | `u8`, `i32`, `f64`... | Cada tipo es un recipiente de tamaño fijo. | Ninguno |
| Ventanilla de entrada y mostrador de salida | función | `fn`, parámetros, retorno | Lo último sin `;` es lo que se entrega. | Ninguno |
| Aguja de desvío, vía circular, palanca de freno | control de flujo | `if`, `loop`, `break` | Elegir camino y repetir. | Ninguno |
| Ventanilla que enmarca un tramo; un recorte | *slice* | `&str`, `&[T]` | Vista prestada de una parte de una colección. | Ninguno |
| Formulario y ficha | *struct* | `struct`, `impl` | Un tipo que agrupa campos con nombre. | Ninguno |
| Selector rotativo | *enum* | `enum`, `Option` | Un tipo que es una opción entre varias. | Ninguno |
| Rampas clasificadoras | `match` | *pattern matching* | Elegir qué hacer según la forma del valor. | Ninguno |
| El Ayuntamiento entero (el edificio) | *crate* | `crate` | Un paquete de código: un programa (edificio con puerta a la calle, `main`) o una biblioteca (solo atiende en ventanilla). [usuario rev. 1.4, K132] | Ninguno |
| Organigrama y ventanilla «Atención al público» | módulo, `pub` | `mod`, `pub`, `use` | Organizar el código y decidir qué se ve desde fuera. | Ninguno |
| Estante extensible, cinta de teletipo, guardarropa | colecciones | `Vec`, `String`, `HashMap` | Listas que crecen, texto en UTF-8, pares clave y valor. | Ninguno |
| Apartado de correos y telegrama | `Option`, `Result`, `?` | `Option`, `Result` | Puede no haber valor; puede fallar con un motivo. | Sobre, telegrama |
| Insignia de gremio y molde ajustable | *trait*, genéricos | `trait`, `<T>` | Lo que un tipo promete saber hacer; código para muchos tipos. | Ninguno |
| Cintas de tiempo e hilos de latón | *lifetime* (tiempo de vida) | `'a` | La parte del código en la que una referencia es válida. | Ninguno |
| El ensayo en la maqueta | prueba | `#[test]`, `assert_eq!` | Código que comprueba que otro funciona. | Piloto verde o rojo |
| Cinta transportadora y navaja con bolsillo | iterador y *closure* | `map`, `filter`, `|x|` | Recorrer de uno en uno; función sin nombre que se lleva cosas de su entorno. | Ninguno |
| La inspectora y su linterna | pánico | `panic!` | El programa se detiene al ejecutar por un fallo. («Alarma general» es solo el tercer piloto de la cerradura.) | Cono de linterna |

### b.7 Modos de juego y dificultad

| Término canónico | Qué es | Fuente |
|---|---|---|
| **Historia** | Paradas 0 a 15 y el Banco Central. Unas 31 horas. | Sistemas §5.1 |
| **El trabajito de la noche** | Modo repaso: «la caja de la trastienda» con las llaves que tocan hoy. Sin alarmas. | Sistemas §5.2 |
| **Noche libre** | Lo que dice el repaso cuando no hay llaves pendientes. | Sistemas §5.2 |
| **La mesa de trabajo** | Práctica libre de una llave en la trastienda. Sin alarmas ni botín. | Sistemas §5.3 |
| **Golpe del día** | Caja de 5 ruedas preparada para hoy; se abre al terminar la parada 1; da un sello. | Sistemas §5.4 |
| **La ronda del sereno** | Contrarreloj opcional, **apagado por defecto**, solo con llaves pulidas. [usuario U18] | Sistemas §5.5 |
| **Taller** | Solo escritorio: escribir y compilar código real con el `rustc` del jugador. | Sistemas §5.6; arquitectura §5.1 |
| **Modo clásico** | Homenaje al juego de terminal: la **taquilla de la estación** (prólogo) y la **máquina del Tuerto** (carrito). Dentro de la máquina, «estetoscopio» y «silenciador» conservan su sentido original. Fuera del juego, el Revientacajas de terminal original se juega en línea en `revientacajas-terminal.joseardiles.online`: responde ahí desde la semana del 22-03-2027 (WE04) y el dominio principal pasa a la web nueva el día de publicar la `v0.1.0` (WE05). La web lo enlaza con «Jugar al modo clásico (terminal)» [usuario U05] | Sistemas §5.7; plan 6.11.5 |
| **Noches libres** | La portada después del final: repaso, golpe del día, práctica, taller y cajas pendientes. | Sistemas §5.8 |
| **Aprendiz, Oficial, Maestro** | Las tres dificultades. Oficial por defecto. Se cambian cuando se quiera sin perder nada. | Sistemas §4.5 |

### b.8 Pantallas y rutas canónicas

Los identificadores son los de UX (§3), más cuatro pantallas que UX no tenía
(P33 a P36) y dos que añade la decisión U04 (P37 y P38) [usuario U04]. La hoja de ruta
(§3.0.2) usaba otra numeración: la columna de la derecha dice a qué corresponde cada uno de sus
identificadores, que **dejan de usarse** (K26). Las rutas mezclan las de UX §2.2 y las nuevas de
sistemas DS15 (K27). `[id]` es el número de parada (0 a 15).

| Id | Nombre canónico (placa) | Ruta | Título de la ventana | Antes en la hoja de ruta |
|---|---|---|---|---|
| P01 | Portada | `/` | Revientacajas: el golpe del siglo | P01 |
| P02 | ¿Quién juega? | `/partidas` | ¿Quién juega? Revientacajas | Parte de P02 |
| P03 | Antes de subir al tren | `/bienvenida` | Antes de subir al tren. Revientacajas | P02 «Primer arranque» |
| P04 | Escena de diálogo | Capa sobre la pantalla en curso | El de la pantalla de debajo | Ninguno |
| P05 | Plano de Herrumbre (vistas Plano y Ciudad) | `/plano` y `/plano?vista=ciudad` | Plano de Herrumbre. Revientacajas | P03 y P04 |
| P06 | Ficha de distrito | `/distrito/[id]` | El Puerto. Revientacajas | Ninguno |
| P07 | El plan del Jefe | `/distrito/[id]/plan` | El plan del Jefe: El Puerto. Revientacajas | P05 |
| P08 | La cerradura (pantalla de reto) | `/distrito/[id]/caja/[caja]/rueda/[n]` | El Puerto. Caja fuerte 2. Rueda 3 de 5. Revientacajas | P06 y P07 |
| P08.1 a P08.16 | Variantes por tipo de reto, minijuegos y montaje web | Misma ruta | Igual | P07 (montaje) |
| P08.17 | La ronda del sereno (contrarreloj) [canon] | `/contrarreloj` | La ronda del sereno. Revientacajas | Ninguno |
| P08.18 | La mesa de trabajo (práctica libre) [canon] | `/practica/[concepto]` | La mesa de trabajo. Revientacajas | Ninguno |
| P08.19 | Golpe del día [canon] | `/golpe-del-dia` | Golpe del día. Revientacajas | Ninguno |
| P09 | Resultado | Capa de P08 | Igual que P08 | Parte de P06 |
| P10 | Ficha del Escribano | Capa de P08 | Igual que P08 | Parte de P06 |
| P11 | Parte de la inspectora | Capa de P08 | Igual que P08 | Ninguno |
| P12 | Lámina a pantalla completa | `/distrito/[id]/lamina/[guion]` | Lámina: mover un String. Revientacajas | P09 |
| P13 | La apertura | Capa de P08 | Igual que P08 | P08 |
| P14 | Resumen de la caja | `/distrito/[id]/caja/[caja]/resumen` | Caja abierta: caja fuerte 2. Revientacajas | Ninguno |
| P15 | Resumen del distrito | `/distrito/[id]/resumen` | El Puerto terminado. Revientacajas | Ninguno |
| P16 | Llavero | `/llavero` (y pestaña «Llavero» del expediente) | Llavero. Revientacajas | P11 (`/expediente/llavero`) |
| P17 | El trabajito de la noche | `/repaso` (y `/repaso?parada=5` para «Repasar aquí») | El trabajito de la noche. Revientacajas | P14 |
| P17.1 | Resumen del repaso (estado final de P17) [canon K107] | `/repaso/resumen` | Trabajito terminado. Revientacajas | P17 |
| P18 | Insignias (el estuche) | `/insignias` (y pestaña del expediente) | Insignias. Revientacajas | Parte de P10 |
| P19 | Expediente (Resumen y Diario) | `/expediente` y `/expediente/diario` | Tu expediente. Revientacajas | P10 |
| P20 | Cuaderno | `/cuaderno/apuntes/[concepto]`, `/cuaderno/glosario/[termino]`, `/cuaderno/laminas/[id]`, `/cuaderno/articulos/[codigo]`, `/cuaderno/sellos` | Cuaderno: glosario. Revientacajas | P12 y P13 (`/archivo`) |
| P21 | El carrito del Tuerto (pistas) [canon: nombre] | Panel de P08 | Igual que P08 | Ninguno |
| P22 | Ajustes | `/ajustes/[seccion]` | Ajustes: lectura. Revientacajas | P15 |
| P23 | Pausa | Diálogo | Igual que la pantalla de debajo | Ninguno |
| P24 | Créditos (hasta la 1.0, con el apartado «Esta versión» al principio [usuario U05]) | `/creditos` (apartado «Esta versión»: `/creditos#esta-version`) | Créditos. Revientacajas | P16 |
| P25 | Taller (solo escritorio), con «Preparar el taller» | `/taller`, `/taller/preparar`, `/taller/etapa/[n]` | Taller. Revientacajas | P17 y P18 |
| P26 | Exportar e importar progreso | Diálogo (desde `/ajustes/datos` y desde P02) | Igual que la pantalla de debajo | Ninguno |
| P27 | Diálogos de confirmación | Diálogo | Ninguno | Ninguno |
| P28 | Errores del sistema | Según el error | Según el error | P20 |
| P29 | Estados vacíos | Dentro de cada pantalla | Ninguno | Ninguno |
| P30 | El golpe del siglo (cámara, giro y epílogo) | `/banco` | El golpe del siglo. Revientacajas | P21 (`/final`) |
| P31 | Atajos de teclado | Diálogo | Ninguno | Ninguno |
| P32 | Avisos recientes | Panel | Ninguno | Ninguno |
| P33 | Versión de escritorio (solo web) [canon: nueva en UX] | `/escritorio` | Versión de escritorio. Revientacajas | P19 |
| P34 | El mercado del Tuerto (cosméticos) [canon: nueva en UX] | `/mercado` | El mercado del Tuerto. Revientacajas | Ninguno |
| P35 | La trastienda [canon: nueva en UX] | `/trastienda` | La trastienda. Revientacajas | Ninguno |
| P36 | La máquina del Tuerto (modo clásico) [canon: nueva en UX] | `/clasico` | La máquina del Tuerto. Revientacajas | Ninguno |
| P37 | Privacidad [canon: nueva, usuario U04] | `/privacidad` | Privacidad. Revientacajas | Ninguno |
| P38 | Lo que se ha enviado [canon: nueva, usuario U04] | `/ajustes/datos/enviados` | Lo que se ha enviado. Revientacajas | Ninguno |
| Desarrollo | Galería y retos de desarrollo | `/dev/galeria`, `/dev/reto/[id]` | Solo en desarrollo | P22 |

Reglas de rutas: el patrón del título es «lo más concreto primero, punto, nombre del juego», sin
rayas ni puntos medios (UX §2.2). Las rutas `/ciudad`, `/nivel/...`, `/archivo`,
`/expediente/llavero` y `/final` de la arquitectura (§4.1) y de la hoja de ruta (§3.0.2) quedan
sustituidas. P33 a P36 y P08.17 a P08.19 necesitan su ficha de pantalla en UX (wireframe,
estados, atajos y textos): tarea de la Fase P. P37 y P38 ya tienen la suya en el plan maestro
(4.11.8). **La ruta `/datos/` está reservada** para el Worker de los datos de uso [usuario U04]:
ninguna pantalla puede usarla y el *service worker* no la intercepta.

### b.9 Verbos de los botones

Regla de la dirección (§9.2, regla 4): **el botón dice lo que hace** y la acción conserva su
nombre en todo el flujo. Ningún botón lleva flechas tipográficas (UX §1.2). La columna «No usar»
incluye lo que dicen hoy algunas secciones y maquetas.

| Acción | Texto canónico | No usar |
|---|---|---|
| Empezar a jugar sin partida | Empezar el golpe | Jugar, Nueva partida (en la portada) |
| Seguir la partida | Seguir el golpe | Continuar |
| Ir al repaso desde la portada o un aviso | Repasar ahora | Repasar llaves |
| Repasar solo una parada o una llave | Repasar aquí / Repasar esta llave | Ninguno |
| Cambiar de partida | Cambiar de partida | Empezar una partida nueva (en la portada) |
| Elegir partida | Jugar como Gato | Entrar |
| Crear partida | Nueva partida | Ninguno |
| Terminar la primera pantalla | Subir al tren | Aceptar |
| Entrar en un distrito nuevo | Empezar El Puerto | Ninguno |
| Volver a un distrito | Seguir en El Puerto | Ninguno |
| Leer el plan del distrito | Leer el plan del Jefe | Leer el briefing (otra vez) |
| Saltar el plan | Saltar el plan | Skip |
| Empezar una caja | Empezar la caja / Empezar la primera caja / Empezar la caja del distrito | Ninguno |
| Responder un reto de elegir, ordenar o rellenar | Probar combinación | Comprobar respuesta, Enviar, Aceptar, OK |
| Admitir que no se sabe | No lo sé todavía | Me rindo, Saltar |
| Abrir el carrito de pistas | Pedir pista al Tuerto | Ayuda, Pista |
| Pista 1 | Usar el estetoscopio (y «Usar el estetoscopio gratis» tras 3 minutos) | Escuchar la cerradura (como botón) |
| Pista 2 | Mirar con rayos X | Usar la linterna |
| Pista 3 | Ver la chuleta | Usar la ganzúa |
| Silenciador | Poner el silenciador / Comprar un silenciador por 30 | Montar el silenciador |
| Abrir la lámina del reto | Ver la lámina paso a paso | Ver por qué, Ver la animación, Más información |
| Pasar al siguiente reto | Siguiente rueda | Siguiente cerradura, Siguiente caja, Continuar |
| Repetir la rueda (solo si era la última de la caja) | Volver a intentarlo | Reintentar |
| Lámina: controles de la manivela | Al principio, Paso atrás, Paso adelante, Hasta el final, Reproducir, Pausar | Girar la manivela (dentro de una lámina) |
| Lanzar la apertura | Girar la manivela | Abrir |
| Saltar la apertura | Saltar la animación | Skip |
| Tras el resumen de una caja | Siguiente caja / Volver al plano | Guardar y volver al plano |
| Salir de una caja desde la pausa | Volver al plano (sin confirmación; ver K56) | Guardar y salir |
| Cerrar la pausa | Seguir en la caja | Cancelar |
| Ver el original de `rustc` | Ver el mensaje original de `rustc` | Ver error |
| Compilar en el taller | Compilar y probar | Ejecutar, Run |
| Preparar el taller | Preparar el taller | Instalar |
| Comprar en el mercado | Comprar el esmalte (o el nombre de la pieza) / Seguir mirando / Devolver al Tuerto | Comprar a secas |
| Practicar | Practicar una llave / Dejar la mesa | Ninguno |
| Golpe del día | Empezar el golpe del día | Empezar el golpe (choca con la portada) |
| Contrarreloj | Empezar una ronda | Ninguno |
| Datos | Exportar progreso / Importar progreso / Borrar mi progreso / Mantener mi progreso / Exportar diario de sesión (K111) | Restablecer, Cancelar (junto a Borrar), Exportar registro de prueba |
| Datos de uso [usuario U04] | Compartir datos de uso / Ahora no (los dos con el mismo peso en la pregunta) / Descargar lo enviado / Borrar lo enviado / Borrar también lo enviado (aviso al apagar y casilla de P27-1 y P27-10) / Mantener lo enviado / Volver a intentarlo (P28-15) | Aceptar, Aceptar todo, Rechazar, Enviar, OK |
| Ir al juego de terminal original [usuario U05] | Jugar al modo clásico (terminal), con la línea «Se abre en otra pestaña.» en el pie de la portada | Abrir la terminal, Terminal a secas |
| Ajustes | Restablecer esta sección (con «Deshacer» en el aviso) | Guardar (no hay botón de guardar) |
| Volver desde pantallas sin HUD | Volver al plano / Volver a la portada / Volver a Ajustes (siempre dice adónde) | Atrás, Salir |

**Verbos prohibidos en cualquier botón** (UX §1.2 y dirección §9.5): Enviar, Aceptar, OK,
Continuar, Más información, Reintentar, Skip, Submit y Abrir a secas.

### b.10 Términos prohibidos y sus sustitutos (lista para el comprobador de la CI)

| Prohibido | Usar | Excepción |
|---|---|---|
| Perito, informe del Perito | El Escribano, ficha del Escribano | Ninguna |
| Linterna (como pista) | Rayos X | La linterna de la inspectora Montero; la linterna como objeto de ambiente en el código de los retos (una herramienta de la mochila, `struct Linterna`), nunca como pista (K126) |
| Ganzúa (como pista o como seguridad) | Chuleta; «Lo sé / Creo que sí / Lo dudo» | Rango «Ganzúa fina»; Bar La Ganzúa; textos de ambiente |
| Con polvo, polvo | Óxido (leve, medio, fuerte), oxidada | Ninguna |
| El Almacén (metáfora de memoria) | La consigna (montículo) y el mostrador con bandejas (pila) | El almacén abandonado de La Maqueta (lugar) |
| Encargar un duplicado (para `clone()`) | Encargar una taquilla gemela (K84) | Ninguna |
| Alarma general (para un pánico) | La inspectora y su linterna (K85) | «Alarma general» es el tercer piloto de la cerradura |
| Informe (para la ficha del Escribano) | Ficha | El id `un_informe_no_una_nota` (K93) |
| Golpe (grupo de retos), golpe 0 | Caja; «Preparar el taller» | El golpe del siglo, Golpe del día, «Seguir el golpe», «Empezar el golpe», diario de golpes |
| Cerradura (como reto que se cuenta), Siguiente cerradura | Rueda, Siguiente rueda | La pantalla «La cerradura»; «tu propia cerradura» del final |
| Nivel (como distrito) | Parada, distrito | N1, N2, N3 |
| Bóveda | Caja del distrito | Ninguna (también en el código: `caja_distrito`) |
| Cámara opcional | Caja blindada | La cámara del Banco Central |
| Ala, ala de consulta, ala de mapas, ala de recortes, sala de lectura | Sala «Ventanillas de consulta», «Sala de recortes» | Ninguna |
| Briefing | El plan del Jefe | Documentación interna |
| Logros (en la interfaz), vitrina | Insignias, estuche; para los trofeos, la estantería de la trastienda | `logros.toml` y tipos del código; el estilo de render «vitrina esmaltada» y los nombres de archivo (`vitrina-esmaltada-*.png`), nunca en la interfaz (K125) |
| Racha, días seguidos | Noches trabajadas (total que nunca baja) | Ninguna |
| Modo Leyenda | Dificultad Maestro | «Leyenda del hampa» (rango 11) |
| Refuerzo del Tuerto | Refuerzo de Reme | Ninguna |
| Deuda, a cuenta, te lo apunto | El Tuerto se lleva una parte del botín de la rueda | Ninguna |
| Remate (de la chuleta) | No lo sé todavía | Ninguna |
| Códex, Archivo (pantalla), ficha del ladrón | Cuaderno, Expediente | El Archivo Municipal (parada 6) |
| Archivo de láminas | Láminas (del Cuaderno) | Ninguna |
| Leer el informe (T11) | Leer la ficha del Escribano | Ninguna |
| Rayos X (para el código del juego) | Ver cómo está hecho | Marcadores `// rayos-x:` del código (no los ve el jugador) |
| Automático (modo de color) | Como el sistema | Ninguna |
| Guardar y volver al plano | Volver al plano | Ninguna |
| Vidas, game over, ¡Fallaste!, Incorrecto (a secas) | Pilotos, alarma; «Esta vez no» | Ninguna |
| Usuario | Tú | Documentación técnica |
| Simplemente, es fácil, obviamente, trivial | Se quita | Ninguna |
| Telemetría, analítica, rastreo, *tracking* (para lo que se comparte) | Datos de uso; en P38, «hechos» (K110) [usuario U04] | Documentación técnica; P37, al decir lo que no se recoge («analítica de terceros») |
| Anónimos (para los datos de uso) | Datos de uso; donde ayude, «sin tu nombre» (K110) [usuario U04] | Documentación técnica y el nombre de la decisión U04 |
| Beta, alfa (para nombrar en pantalla una versión publicada) | Versión temprana y su número: «Versión temprana 0.1» (K108) [usuario U05] | Documentación interna y nombres de hitos |
| Próximamente, muy pronto (con fecha) | En una próxima versión, sin fecha (K109) [usuario U05] | Ninguna |

### b.11 Datos de uso y versiones publicadas

Términos nuevos de la versión 1.2, que salen de tus decisiones U04 = (b) y U05 = (c). Las columnas
son las de b.1 a b.5.

| Término canónico | Qué es | Rust asociado | Prohibido o a evitar |
|---|---|---|---|
| **Datos de uso** | Hechos del juego, sin nombre, que una partida comparte **solo si** quien juega pulsa «Compartir datos de uso»: apagado por defecto, una sola pregunta por partida, en el plano y después del prólogo, y solo desde los 16 años. Nunca lo que se teclea, el alias, el código ni los ajustes de accesibilidad. Llevan un número de sesión al azar: son **seudónimos** y se tratan como datos personales, así que en pantalla nunca se llaman «anónimos» (K110). La partida sigue guardándose solo en el equipo. Plan 6.11.6 [usuario U04] | Ninguno (en la documentación técnica se admite «telemetría») | Telemetría, analítica, rastreo, *tracking* y «anónimos» en la interfaz (b.10) |
| **Hecho** | Una cosa que pasó en el juego y que se puede enviar: «la rueda R01.2 no encajó». Hay 17 tipos, de `H01 inicio` a `H17 arranque` (K113). Con ese nombre aparecen en P38. Plan 6.11.6 | Un evento del diario de sesión, ya reducido | Ninguno |
| **Lo que se ha enviado** | P38: la copia que guarda el equipo de todo lo que la partida ha enviado en los últimos 180 días, tal cual salió. Desde ahí se descarga («Descargar lo enviado») y se borra del servidor («Borrar lo enviado», P27-11). Plan 4.11.8 [usuario U04] | Ninguno | Ninguno |
| **Diario de sesión** | El registro local completo de una sesión que se usa en tus sesiones de prueba y en tu ronda 0 (no hay probadores externos [usuario FP9]; plan maestro 7.6.8). No sale del equipo salvo que la persona lo entregue con «Exportar diario de sesión». Sigue existiendo con los datos de uso: cubre lo que ellos no llevan (K111). Plan 7.6.8 | Ninguno | «Registro de prueba» (K111) |
| **Solo si tienes 16 años o más** | Cómo se dice la edad mínima para compartir datos de uso, en la pregunta, en el ajuste y en P37; en la pregunta se confirma con la casilla **«Tengo 16 años o más»**, sin marcar. Por debajo de 16 años no se ofrece la opción y se juega igual [usuario U04; la edad, propuesta: 16 es la edad por defecto del RGPD y cubre a Perú y a España, donde basta con 14] | Ninguno | «Mayores de edad», «adultos» |
| **Versión temprana** | Cómo se nombra en pantalla una versión publicada anterior a la 1.0: placa «Versión temprana 0.1» en la portada y apartado «Esta versión» en Créditos (`/creditos#esta-version`), sin fechas (K108) [usuario U05] | Ninguno | «Beta», «alfa» para una versión publicada: son nombres de hitos (H2 es la alfa) |
| **Sin servicio todavía** | Estado de una parada que no está en la versión publicada (`publicado = false`): contorno discontinuo y una tablilla con una raya en el plano; su ficha se puede leer, pero no tiene botón de empezar. Solo la primera lleva texto visible: «Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.» (K109) [usuario U05] | Ninguno | «Se abre al terminar…» para una parada que no existe en la versión; «próximamente» con fecha |
| **Modo clásico (terminal)** | El Revientacajas de terminal original, que se juega en línea en `revientacajas-terminal.joseardiles.online` desde el MVP. La web lo enlaza con «Jugar al modo clásico (terminal)». No es el modo clásico de dentro del juego (la taquilla y la máquina del Tuerto, b.7) [usuario U05] | Ninguno | «Abrir la terminal»; «la terminal» a secas |

---

## c) Tabla maestra: paradas, temario, Libro, conceptos, metáforas y cajas del distrito

### c.1 Correspondencia

Las paradas son las de la dirección (§2.2); el corte de conceptos es el del temario (§3.1). Los
identificadores de concepto (`C05.4`) y de reto (`R05.1`) **siguen el capítulo del temario, no el
número de parada** (motor §0.2). La única parada con dos capítulos es la 6: tiene dos salas y **un
solo pestillo** (K21). En el contenido y en el núcleo, el Banco Central (★) no lleva número de
parada: es `parada = "banco"` y la variante `Parada::Banco`, porque el 16 es de Los Muelles de la
Grúa (c.5) **[canon K92]**. Su carpeta tampoco lleva número: `contenido/distritos/banco-central`
**[canon K115]**.

| Parada | Distrito (y sala) | Cap. del temario | Libro | Conceptos | Qué se aprende | Metáfora que manda | Caja del distrito (jefe) |
|---|---|---|---|---|---|---|---|
| 0 | Estación del Norte (prólogo) | 0 «La entrevista» | 1 y 3.4; el juego del cap. 2 se **juega** sin código | 9 (`C00`) | Qué es un programa, `fn main`, `println!`, comentarios, compilar frente a ejecutar, leer un error | El programa es una receta que el Escribano lee de arriba abajo; `main` es la puerta | `J00` «La prueba de la banda» |
| 1 | Barrio de los Casilleros | 1 | 3.1 | 9 (`C01`) | `let`, `mut`, constantes, *shadowing* | Casillero con etiqueta: lacrado o con tapa abierta | `J01` «La hucha del quiosco» |
| 2 | Mercado de Pesos y Medidas | 2 | 3.2 | 9 (`C02`) | Enteros, flotantes, `bool`, `char`, tuplas, *arrays*, desbordamiento | El molde de tamaño fijo; la báscula que no marca más | `J02` «El tasador» |
| 3 | Calle de los Oficios | 3 | 3.3 | 8 (`C03`) | Funciones, parámetros, retorno, expresiones y sentencias | El taller: ventanilla de entrada y mostrador de salida | `J03` «Las herramientas del cerrajero» |
| 4 | Cocheras del Tranvía | 4 | 3.5 (y el juego del cap. 2, ahora **programado**) | 10 (`C04`) | `if`, `loop`, `while`, `for`, rangos, `break` con valor | Aguja de desvío, vía circular, palanca de freno | `J04` «La ronda del vigilante» |
| 5 | El Puerto | 5 | 4.1 | 9 (`C05`) | *Ownership*, pila y montículo, mover, `Copy`, `clone`, liberar, `String` | La llave patentada y la taquilla de la consigna | `J05` «El contrabando del muelle» |
| 6 (sala A) | El Archivo Municipal: sala «Ventanillas de consulta» (`p06a`) | 6 | 4.2 | 7 (`C06`) | Referencias, `&` y `&mut`, reglas de préstamo, referencias colgantes | Pase de visita y pase de obra | `J06` «El pase de obra» (caja de la sala; no retira pestillo) |
| 6 (sala B) | El Archivo Municipal: «Sala de recortes» (`p06b`) | 7 | 4.3 (y 8.2) | 7 (`C07`) | *Slices*, `&str`, texto UTF-8 | La ventanilla que enmarca un tramo: un recorte | `J07` «El último tramo» (caja del distrito: retira el pestillo 6) |
| 7 | La Jefatura | 8 | 5 | 8 (`C08`) | `struct`, métodos, `impl`, `&self`, funciones asociadas | El formulario y la ficha | `J08` «La ficha de la caja» |
| 8 | Casino Oriente | 9 | 6 (y 19.3) | 10 (`C09`) | `enum`, `Option`, `match` exhaustivo, `if let`, `let else` | Selector rotativo y rampas clasificadoras | `J09` «La alarma del casino» |
| 9 | El Ayuntamiento | 10 | 7 (y 14) | 8 (`C10`) | Paquetes, *crates*, `mod`, `pub`, rutas, `use` | El organigrama y la ventanilla de Atención al público | `J10` «El organigrama» |
| 10 | Gran Hotel Continental | 11 | 8 | 10 (`C11`) | `Vec`, `String` en UTF-8, `HashMap` | Estante extensible, cinta de teletipo, guardarropa con resguardos | `J11` «El inventario del hotel» |
| 11 | Correos y Telégrafos | 12 | 9 | 9 (`C12`) | `panic!`, `Result`, `unwrap`, `expect`, `?` | El apartado y el telegrama | `J12` «El interrogatorio» |
| 12 | Barrio de los Gremios | 13 | 10.1 y 10.2 (y 18.2) | 9 (`C13`) | Genéricos, *traits*, límites de *trait* | Insignia de gremio y molde ajustable | `J13` «El gremio de herramientas» |
| 13 | La Torre del Reloj | 14 | 10.3 | 7 (`C14`) | *Lifetimes*, anotaciones, elisión, `'static` | Cintas de tiempo e hilos de latón | `J14` «El archivista» |
| 14 | La Maqueta | 15 | 11 | 9 (`C15`) | `#[test]`, `assert!`, `assert_eq!`, `should_panic`, `cargo test` | El ensayo del golpe en la maqueta | `J15` «Las chapuzas del Palanca» |
| 15 | La Conservera del Muelle | 16 | 13 | 10 (`C16`) | *Closures*, captura, iteradores, `map`, `filter`, `sum`, `collect`, pereza | Cinta transportadora y navaja con bolsillo | `J16` «La cinta» |
| ★ | Banco Central de Herrumbre | Proyecto final | 12 y todo | Integra todos | Programa de línea de órdenes completo | Todas a la vez; la cámara de 15 pestillos | 6 fases: `PF1` La cerradura, `PF2` Las pistas, `PF3` La entrada, `PF4` La caja, `PF5` El chivato, `PF6` El gran golpe («La caja del siglo no se abre: se escribe») |
| | **Total** | 17 capítulos y el proyecto | | **148** [cálculo] | | | **17 cajas del distrito** (`J00` a `J16`) + 6 fases |

Fuentes: dirección §2.2; temario §3.1, §2.6, §3.5 a §3.20 y §7.5; sistemas §1.2; motor §0.2.

### c.2 Estructura y producción por parada

Las ruedas de cada caja son las de sistemas §1.2. «Retos» son las variantes del banco (temario
§3.1; motor §8.1). Las láminas y minijuegos son los de la hoja de ruta (§3.0.3 y §3.0.4). Los
fondos, los de arte (§2.9). Los hitos, los de la hoja de ruta (§3.0.1), con el alcance del MVP
que decidiste el 16-12-2026: paradas 0 a 2 [usuario U03].

| Parada | Cajas obligatorias (ruedas) y caja del distrito | Caja blindada | Retos | Etapa de `examples/` | Láminas | Minijuego | Fondo | Hito |
|---|---|---|---|---|---|---|---|---|
| 0 | Taquilla de la estación (juego clásico, sin Rust; caja 1 de 4, K103) + hucha 4 + hucha 4 + `J00` | No | 17 (K97 [usuario FP12]) | 01 | L00 | No | F00 | H1a |
| 1 | Hucha 4 + caja fuerte 5 + caja fuerte 5 + `J01` | Sí (6) | 30 | 01 | L01 | No | F01 | H1 (28 retos, K97 [usuario FP12]) y H2 (resto) |
| 2 | 4 + 5 + 5 + `J02` | Sí (6) | 35 | 01 y 02 | L02 | No | F02 | H1 (28 retos, K97 [usuario FP12]) y H2 (resto) |
| 3 | 4 + 5 + 5 + `J03` | Sí (6) | 30 | 04 | L03 | No | F03 | H2 |
| 4 | 4 + 5 + 5 + `J04` | Sí (6) | 35 | 02 y 03 | L04 | No | F04 | H2 |
| 5 | 4 + 5 + 5 + `J05` | Sí (6) | 40 | 07 | L05, L06, L07 | M1 Carga del furgón | F05 | H2 |
| 6 (sala A) | 4 + 5 + 5 + `J06` | Una para todo el distrito (6, mixta) | 40 | 07 | L08, L10 (básica) | M2 El reparto de llaves | F06a | H2 |
| 6 (sala B) | 4 + 5 + 5 + `J07` | (la misma) | 30 | 04 | L09 | No | F06b | H2 |
| 7 | 4 + 5 + 5 + `J08` | Sí (6) | 35 | 07 | L11 | No | F07 | v0.3 |
| 8 | 4 + 5 + 5 + `J09` | Sí (6) | 40 | 06 y 08 | L12 | M3 Las puertas del `match` | F08 | v0.3 |
| 9 | 4 + 4 + 4 + `J10` | No | 25 | 05 y 09 | L13 | No | F09 | v0.3 |
| 10 | 4 + 5 + 5 + `J11` | Sí (6) | 40 | 04 y 14 | L14 | No | F10 | v0.4 |
| 11 | 4 + 5 + 5 + `J12` | Sí (6) | 35 | 06 y 13 | L15 | No | F11 | v0.4 |
| 12 | 4 + 5 + 5 + `J13` | Sí (6) | 35 | 10 | L16 | No | F12 | v0.4 |
| 13 | 4 + 4 + 4 + `J14` | No | 25 | Ninguna en la v1 [usuario U14] | L17 y L10 ampliada | M4 El turno de guardia | F13 | v0.5 |
| 14 | 4 + 4 + 4 + `J15` | No | 25 | 11 | L18 | No | F14 | v0.5 |
| 15 | 4 + 5 + 5 + `J16` | Sí (6) | 40 | 12 | L19 | No | F15 | v0.5 |
| ★ | 6 fases del Banco Central | No | 6 fases | `src/`, 13 y 14 | Todas | No | Fbanco, Fepi | v0.6 |
| **Total** | **226 ruedas obligatorias** | **12 cajas, 72 ruedas** | **557** | | **20** | **4** | **19 fondos** | |

### c.3 Lugares de cada parada (con los escenarios del temario integrados)

El temario tenía escenarios propios (el bar La Ganzúa, la casa de empeños, el taller del
cerrajero...). Según K03 y K04, pasan a ser **lugares dentro de las paradas** y dan nombre a las
cajas del distrito. Lo que no estaba en ninguna sección y añade este canon va marcado.

| Parada | Escenario principal (dirección §2.2) | Lugares integrados | Personajes que aparecen por primera vez |
|---|---|---|---|
| 0 | Andén y consigna de la Estación del Norte | La **entrevista** del Jefe ocurre en el andén (hoja de ruta C04); la **taquilla de la consigna** es la primera caja (el juego clásico) | El Jefe, el Escribano, la inspectora (escena 0.5 del temario) |
| 1 | Oficina de apartados del barrio | **Bar La Ganzúa**, bar de la banda (escenas del acto I) [canon]; **el quiosco** de `J01` | Reme, Ferro, el Tuerto |
| 2 | Mercado de abastos con básculas | **Casa de empeños y subastas del tasador** (`J02` «El tasador»; el martillo de subastas de arte T12) [canon] | El Palanca (revienta una báscula) |
| 3 | Talleres de relojero, sastre y cerrajero | **El taller del cerrajero** (`J03`); fachada de la **Relojería La Puntual**, cuya trastienda es la base del Jefe [canon: ubicación] | Ninguno |
| 4 | Depósito de tranvías con agujas y vía circular | **La garita del vigilante** (`J04` «La ronda del vigilante») [canon] | Ninguno |
| 5 | La consigna del muelle | **El muelle del contrabando** (`J05`) | Ninguno |
| 6 | Archivo con ventanillas de consulta | Sala «Ventanillas de consulta» (`p06a`: ventanillas y ficheros) y «Sala de recortes» (`p06b`: mesas de recortes de prensa, tijeras y teletipo) [canon] | Ninguno |
| 7 | Comisaría central, sala de fichas | El Escribano llama «maestro» al Jefe (pista del giro) | Ninguno |
| 8 | Casino con ruleta | La sala de la ruleta (`J09`) | Ninguno |
| 9 | Laberinto de departamentos | El despacho privado del plano maestro | Ninguno |
| 10 | Recepción, consigna y guardarropa del hotel | El guardarropa con el resguardo número 8 | Ninguno |
| 11 | Central de correos con tubos neumáticos | La sala de telégrafos donde trabajó Reme | Ninguno |
| 12 | Casas gremiales con insignias en la puerta | El retrato del maestro desaparecido; la fragua | Ninguno |
| 13 | Maquinaria de la torre en la plaza mayor | El ventanal desde el que se ve al Jefe con la inspectora; el archivo de la torre (`J14` «El archivista») | Ninguno |
| 14 | Almacén abandonado con una maqueta del Banco | La maqueta del Banco (aquí «almacén» es solo un lugar) | Ninguno |
| 15 | Fábrica de conservas con cintas transportadoras | El primo de Ferro (escena secreta) | Ninguno |
| ★ | Vestíbulo y cámara del Banco Central | El taller de Ferrán dentro de la cámara (giro); la nueva cámara de la ciudad (epílogo) | Ninguno |

### c.4 Desbloqueo

Lineal por defecto, con las dos ramas del temario (temario §3.2; sistemas §4.4): tras **Casino
Oriente (8)** se abren a la vez **El Ayuntamiento (9)** y el **Gran Hotel (10)**; tras **Correos
(11)**, los **Gremios (12)** y **La Maqueta (14)**. La Torre (13) exige los Gremios; la Conservera
(15), la Torre y La Maqueta. El Banco exige los 15 pestillos. Una parada se abre al retirar el
pestillo de la anterior o al **convalidarla** con la prueba de acceso. Una parada convalidada no
tiene pestillo hasta abrir su caja del distrito; en el plano se ve sin rellenar, con sus cajas
reales y un sello propio (plan maestro 1.10.3) [usuario FP13]. Nunca se bloquean: el
repaso, la práctica de llaves talladas, el Cuaderno, el glosario, los enlaces al Libro, los
ajustes y el modo clásico. El golpe del día se abre al terminar la parada 1.

### c.5 Expansión (temporada 2, después de la 1.0)

| Parada | Distrito | Libro | Metáfora | Fuente |
|---|---|---|---|---|
| 16 | Los Muelles de la Grúa | 15 | `Box` (taquilla para lo que no cabe en la bandeja), `Rc` (llavero de copias contadas por el conserje), `RefCell` (pases que revisa la inspectora al ejecutar) | Dirección §2.2 |
| 17 | La Central Telefónica | 16 | Hilos (cuadrillas de operadoras), canales (tubo neumático), `Mutex` (la única llave del cuarto de control) | Dirección §2.2 |
| 18 | El Hipódromo | 17 | *Futures* (boleto que no vale nada hasta que corre la carrera), `.await` | Dirección §2.2 |

Su planificación es la decisión [usuario U19]. No añaden pestillos: el Banco Central sigue
teniendo 15.

---

## d) Cifras canónicas

### d.1 Volumen de contenido

| Pieza | Cifra canónica | Fuente |
|---|---|---|
| Retos del banco (variantes) | **557**: unos 459 escritos a mano y 98 de plantilla. Eran 555; K97 suma los 2 del prólogo [usuario FP12] | Temario §3.1; motor §8.1 |
| Cajas del distrito | **17** (`J00` a `J16`) | Temario §2.6 y §3 |
| Fases del Banco Central | **6** (`PF1` a `PF6`) | Temario §7.5 |
| Piezas evaluables en total | **580** (557 + 17 + 6). Sustituye a «≈ 575» (K25) y a 578 (K97) | [cálculo] |
| Ranuras | **298**: 226 de cajas obligatorias y 72 de cajas blindadas | Sistemas §1.2 |
| Variantes por ranura | Al menos 2. Desde la parada 6, 1 o 2 ruedas de cada caja son **intercaladas** y toman variantes de paradas anteriores; por eso 557 retos alcanzan. En el MVP la regla se cumple en todas las ranuras, sin excepciones: 17 + 28 + 28 = 73 retos (K97 [usuario FP12]). Se confirma al repartir los retos en ranuras (sistemas §13) | Sistemas §3.1; [cálculo] |
| Conceptos (llaves) | **148** | Suma de temario §3.1 [cálculo]; sustituye al «150» de sistemas §7.2 |
| Tipos de reto | **14**: T01 a T12 en web y escritorio; T13 y T14 en escritorio; T13 también en la web en su forma «escribir con red», en las paradas 0 a 4 (K81) | Temario §4.1 |
| Láminas (temas visuales) | **20** (L00 a L19) | Hoja de ruta §3.0.3 |
| Guiones de lámina | **69**, que se recalculan al repartir los retos con la regla de respaldo de K96 (sin `guion`, el guion canónico del concepto; guion propio obligatorio en los N2 y N3 de las paradas 5, 6 y 13) | Motor §8.1 |
| Minijuegos | **4** (M1 a M4) | Hoja de ruta §3.0.4 |
| Páginas del plan del Jefe | **114** | Motor §8.1 |
| Fichas del Escribano (códigos de error explicados) | **47** | Motor §8.1 |
| Pasos de montaje web de las cajas del distrito | Unos **70** (3 a 6 por caja) | Motor §8.1 |
| Malentendidos catalogados | Unos **300** | Motor §8.1 |
| Términos del glosario | Unos **120** | Motor §8.1 |
| Insignias | **118** (detalle en d.11) | Sistemas §6.10 |
| Personajes | **8** (más el maestro desaparecido y el sereno) | Dirección §2.6 |
| Duración de la historia | Unas **31 horas** más unos 10 minutos de repaso al día | Sistemas §2.3; temario §3.1 |

### d.2 Estructura de un distrito: cajas y ruedas

**Regla general (K23):** una caja normal tiene **de 4 a 6 ruedas**. Sesiones cortas para quien
empieza: una caja dura de 6 a 12 minutos (sistemas §2.4). La maqueta usa 4 (maquetas §13).

| Tipo de caja | Dónde | Ruedas | Reparto de niveles | Valor base por rueda (Oficial) | Apertura |
|---|---|---|---|---|---|
| Hucha | Caja 1 de cada distrito | 4 | N1 60 %, N2 40 % | 10 monedas | Corta |
| Caja fuerte | Cajas 2 y 3 | 5 (4 en las paradas 9, 13 y 14) | Caja 2: N1 20 %, N2 60 %, N3 20 %. Caja 3: N2 50 %, N3 50 % | 15 | Corta |
| Caja blindada (opcional) | Una por distrito en 12 distritos | 6 | N2 30 %, N3 70 % | 20 | Corta |
| Caja del distrito | Al final de cada distrito (`J00` a `J16`) | Web: montaje de 3 a 6 pasos; en `J00` a `J04`, el último paso se teclea sin fichas (K81). Escritorio: código real con pruebas ocultas desde `J03`, con el taller preparado; `J00` a `J02`, y cualquier caja sin taller, con el montaje (K98) | Síntesis | 150 en total (60 en `J00`) | **Completa** (2,6 s) |
| Taquilla de la estación | Primera caja del prólogo: cuenta como caja 1 de 4 (K103 [usuario FP12]) | Juego clásico de adivinar (sin Rust) | No aplica | 20 fijas | Corta |

Fuentes: sistemas §1.2, §1.3 y §3.11; temario §6.5.

**Cajas por distrito:** 3 obligatorias (hucha y dos cajas fuertes), **una caja blindada
opcional** (12 distritos) y **la caja del distrito**. Excepciones: la parada 0 (taquilla, dos
huchas de 4 y `J00`, sin caja blindada; la taquilla cuenta como caja, así que también son 4); las
paradas 9, 13 y 14 (tres cajas de 4 ruedas, sin caja blindada); la parada 6 (tres cajas por sala, `J06` como caja de la sala A, `J07` como caja del
distrito y una caja blindada mixta). El orden de las cajas es fijo: cada una abre la siguiente.

**Contador visible (K24):** el denominador **incluye la caja del distrito**, porque hace falta para
retirar el pestillo: «Caja 2 de 4». La caja blindada va aparte: «Caja blindada: sin abrir». En el
Archivo Municipal se cuenta por sala («Ventanillas de consulta: caja 2 de 4»). En el plano, el
anillo de la parada tiene una muesca por caja obligatoria (4) y una muesca discontinua para la
caja blindada.

**El contador en el prólogo (K103, regla 2 de FP13) [usuario FP12] [usuario FP13]:** la taquilla
de la estación cuenta como caja 1 y la placa sigue el formato de todo el juego, ya desde la
taquilla: «Caja 1 de 4: La taquilla de la estación», «Hucha 2 de 4», «Hucha 3 de 4» y «Caja del
distrito 4 de 4: La prueba de la banda». El lector de pantalla dice en la taquilla «Caja 1 de 4:
la taquilla de la estación. Juego clásico, todavía sin Rust.». En el plano, el disco de la parada
0 conserva la palabra «prólogo» y el anillo de 4 muescas, con el nombre accesible «Parada 0,
Estación del Norte, prólogo: 4 de 4 cajas» (el plano se abre al terminar `J00`).

**Otras cajas que usan la pantalla de la cerradura:**

| Caja | Ruedas | Alarmas | Fuente |
|---|---|---|---|
| Revisión del Jefe | 2 por llave floja | No | Sistemas §1.3 |
| Prueba de acceso | 8 (N2-N3); con 7 aciertos, parada convalidada | No | Sistemas §4.4 |
| Examen de acceso | 5 (N3); con 4 aciertos, directo a la caja del distrito | No | Sistemas §4.4 |
| El trabajito de la noche | Hasta 10 | No | Sistemas §4.8 |
| Golpe del día | 5 | Pilotos sí, alarma general no | Sistemas §5.4 |
| Puesta al día (tras más de 7 días sin jugar) | 5 | No | Sistemas §4.8 |
| La ronda del sereno | 10 | No | Sistemas §5.5 |

El componente Ruedas admite de 3 a 10 ruedas (UX §9); en el repaso las ruedas se sustituyen por
las llaves que se repasan (UX P08).

### d.3 Alarmas

| Alarmas en la caja | Pilotos | Prima de la caja al abrirla (Oficial) | Bolsa | Qué más pasa |
|---|---|---|---|---|
| 0 | Apagados | +25 % | Intacta | Opta a «Manos limpias» si no hubo pistas |
| 1 | 1 rojo | +10 % | Intacta | Ninguna |
| 2 | 2 rojos | 0 % | Intacta | Si los dos fallos son del mismo concepto, llega el refuerzo de Reme |
| 3 | 3 rojos: **alarma general** | 0 % | **Se cae la mitad, una sola vez** | Reme propone «Bajar una marcha» |
| 4 o más | Siguen 3 | 0 % | No se cae más | Nunca se castiga dos veces |

Fuente: sistemas §3.3. **Enciende un piloto** solo una respuesta incorrecta en un reto cerrado (T01
a T12). **Nunca lo enciende:** «No lo sé todavía», el «casi», fallar la pregunta del porqué, pedir
pistas, un error de compilación o una prueba que falla en el taller, ni el tiempo que se tarde.
**Sin alarmas:** repaso, revisión del Jefe, pruebas y exámenes de acceso, práctica, contrarreloj y
cajas del distrito en modo escritura. En **Aprendiz** los pilotos se encienden pero no cuestan
nada; en **Maestro** solo hay prima con 0 alarmas. **Lo que nunca se pierde:** ruedas alineadas,
monedas del monedero, llaves, rango, oficio, pestillos e insignias.

### d.4 Respuestas especiales y anti-adivinanza

| Situación | Piloto | Factor de botín de la rueda | Para el dominio | Fuente |
|---|---|---|---|---|
| Fallo | Sí | 40 % (16 % tras dos, 10 % tras tres o más; nunca menos de 10 %) | Fallo | Sistemas §3.11, tabla B |
| «No lo sé todavía» (tecla `N`) | No | 60 % | **Mejor que un fallo**: no sube la llave; desde la caja de Leitner 3 la baja una; repaso mañana (K86) | Sistemas §3.5 |
| «Casi» (primer paso bien, segundo mal) | No | 60 % | Fallo | Sistemas §3.5 (K34) |
| Acierto con la pregunta del porqué fallada («encaja con dudas») | No | ×0,5 | No sube de caja de Leitner | Sistemas §3.8 |
| Acierto tras un fallo (la variante que vuelve) | No | El que tenga | No sube | Sistemas §4.7, ajuste 2 |

- **La rueda fallada vuelve con otra variante** después de 2 ruedas, nunca la misma pregunta;
  opciones siempre barajadas (sistemas §3.1).
- **Pregunta del porqué:** en la primera rueda de cada concepto nuevo, en 1 de cada 3 ruedas de
  elegir (T01, T07, T12 y T02 con opciones) y siempre en retos de 3 opciones (sistemas §3.8).
- **Opción múltiple con 4 opciones**; con 3, la pregunta del porqué es obligatoria (sistemas §3.7).
- **¿Compila?** siempre en dos pasos, también con el dial de dos sectores de la maqueta (maquetas
  §5.2).
- **Seguridad** («Lo sé», «Creo que sí», «Lo dudo»): visible desde la parada 1, no toca el botín.
  En los retos de elegir N1 y N2, un acierto al primer intento solo es limpio con «Lo sé» o «Creo
  que sí» y el porqué bien (si sale); si el selector está oculto, en esos retos la pregunta del
  porqué sale siempre, y en los demás cuenta como «Creo que sí» (K86; sistemas §3.6).
- **Detección de tanteo:** ventana de 6 respuestas, 4 o más fallos y mediana de tiempo por debajo
  del 35 % de la lectura estimada; activa «Primero, tu corazonada» durante 3 ruedas, una vez por
  sesión [estimación] (sistemas §3.7).
- **Regla que lo sostiene:** responder compensa cuando la probabilidad de acertar supera 1/3;
  adivinar entre 4 opciones da 55 de botín esperado frente a 60 de «No lo sé todavía» (sistemas
  §3.7, verificado con pruebas en Rust).

### d.5 Pistas y silenciador

| Nivel | Nombre | Botón | Qué da | Qué no da nunca |
|---|---|---|---|---|
| 1 | Estetoscopio | Usar el estetoscopio | El concepto en juego y una pregunta guía, con enlace al plan del Jefe | La respuesta |
| 2 | Rayos X | Mirar con rayos X | Resalta las líneas decisivas y abre la lámina parada justo antes de la línea conflictiva | Eliminar opciones |
| 3 | Chuleta | Ver la chuleta | Un ejemplo parecido, no igual, resuelto y comentado (en retos de escribir, pseudocódigo en español) | El remate de este reto; eliminar opciones |
| Aparte | Silenciador | Poner el silenciador | Si la combinación falla, no se enciende piloto. Se gasta al probar, acierte o falle | Un segundo intento con la misma pregunta |

**Coste de las pistas: una parte del botín de esa rueda, nunca monedas del monedero** (sistemas
§3.9). Lo que se queda el jugador según la pista más profunda usada:

| Dificultad | Sin pista | Estetoscopio | Rayos X | Chuleta |
|---|---|---|---|---|
| Aprendiz | 100 % | 100 % (gratis) | 75 % | 50 % |
| Oficial | 100 % | 75 % | 50 % | 25 % |
| Maestro | 100 % | 60 % | 35 % | 15 % |

La interfaz lo dice en monedas y en fracción: «El Tuerto se queda 10 de las 40 monedas de esta
rueda (la cuarta parte)» (K33).

| Regla | Valor | Fuente |
|---|---|---|
| Orden | Siempre 1, 2, 3; no se puede saltar a la chuleta | Temario §4.2 |
| Bloqueo por falta de dinero | Nunca: el coste sale de la rueda; no hay deuda | Sistemas §3.9 (K08) |
| Estetoscopio gratis | Tras 3 minutos sin responder, una vez por rueda | Sistemas §3.9 |
| Ofrecer pista | Aprendiz: tras 1 fallo o 90 s. Oficial: tras 2 fallos o 3 min. Maestro: nunca (se pide) | Sistemas §4.5 |
| Efecto en el dominio | Con estetoscopio, el acierto cuenta pero no sube; con rayos X o chuleta, baja una caja de Leitner (mínimo 1) | Sistemas §3.9 y §4.7 |
| Efecto en el oficio | Ninguno: una rueda alineada da el mismo oficio con o sin pistas | Sistemas §3.9 |
| Contrarreloj y práctica | Sin pistas en el contrarreloj; gratis en la práctica | Sistemas §3.9 |
| Silenciador | **30 monedas**, como mucho **3** en el bolsillo, se pone antes de probar; si falla: sin piloto, la rueda vuelve con otra variante, el factor baja igual y para el dominio es un fallo normal; solo protege la prima y la bolsa. **Se gasta al probar la combinación, acierte o falle. Con «No lo sé todavía» no se gasta y sigue puesto.** Un «casi» es probar: lo gasta, aunque el «casi» no enciende piloto. Solo se ofrece en ruedas que pueden encender piloto (retos cerrados T01 a T12 en cajas con alarmas, d.3); no se ofrece en Aprendiz. Texto bajo el botón: «Silenciador puesto: si esta combinación falla, no se enciende piloto. Se gasta al probar.» [usuario FP13] | Sistemas §3.10 (K30); regla 3 de FP13 |
| Refuerzo de Reme | Gratis tras 2 fallos seguidos en un concepto; «No lo sé todavía» cuenta como un fallo para esto [usuario rev. 1.4, K131] (Aprendiz: tras 1; Maestro: se ofrece, no se lanza) | Temario §6.6; sistemas §4.5 (K07) |

### d.6 Economía del botín

Fuente: sistemas §3.11 (todas las cifras son [estimación] y se recalibran con pruebas de juego).

| Fuente de botín | Valor |
|---|---|
| Monedas al empezar | 60 (como el juego de terminal) |
| Rueda de hucha, caja fuerte, caja blindada | 10, 15, 20 |
| Caja del distrito | 150 en total (en modo escritura, +10 por prueba propia que pasa, máximo 5) |
| `J00` | 60 en total |
| Taquilla de la estación | 20 fijas |
| Repaso | 8 por rueda y 20 al terminar el trabajito |
| Golpe del día | 12 por rueda y 30 al terminarlo |
| Banco Central | 100 por fase y 500 al final |
| Encargo del taller validado | 25 (escritorio) |
| Repetir una caja ya abierta | 25 % del valor, sin prima |
| Revisión del Jefe, pruebas de acceso, práctica, contrarreloj | 0 |
| Insignias | 0 monedas (dan cosméticos) |
| Máquina del Tuerto (modo clásico) | Monedero propio, no pasa al juego |

| Multiplicador | Aprendiz | Oficial | Maestro |
|---|---|---|---|
| Botín | ×1 | ×1 | ×1,5 |
| Prima de caja | +25 % siempre | +25 % / +10 % / 0 | +25 % solo con 0 alarmas |
| Alarma general | No tira la bolsa | Tira la mitad | Tira la mitad |

| Cifra global | Valor |
|---|---|
| Distrito típico sin caja blindada / con ella | ≈ 310 / ≈ 408 monedas (máximo 426 / 576) |
| Acumulado al terminar la historia | ≈ **10 900** monedas |
| Catálogo de cosméticos a la venta | **22 090** monedas (obras de Herrumbre: 7450) |
| Silenciador | 30 monedas |
| Control de inflación | Si más de la mitad de los jugadores acumula más de 3000 monedas sin gastar durante 10 días, se añaden obras; nunca se bajan los ingresos |

**Nada didáctico cuesta dinero** y nada se vende al azar (sistemas §3.10): ni pistas, ni láminas,
ni distritos, ni modos, ni llaves, ni insignias; ni sobres ni cajas sorpresa.

### d.7 Oficio y rangos

Fuentes: sistemas §4.2 y apéndice A (`UMBRALES_RANGO`).

| Fuente de oficio | Puntos | Tope |
|---|---|---|
| Alinear una rueda (historia, golpe del día, llave vencida) | 10 | No |
| Alinear una rueda de repaso | 15 | No |
| Rueda de práctica de una llave no vencida | 5 | 100 al día |
| Abrir una caja / una caja del distrito | 20 / 60 | No |
| Retirar un pestillo (o terminar la parada 0) | 100 | No |
| Tallar una llave / pulirla por primera vez | 10 / 40 | No |
| Desoxidar una llave (óxido medio o fuerte) | +10 | No |
| Leer entera una ficha del Escribano tras un fallo | 3 | Lectura: 60 al día entre todas |
| Leer el mensaje original de `rustc` / recorrer una lámina / abrir el Libro | 2 / 3 / 2 | Lectura (una por código, lámina o sección y día) |
| Terminar el trabajito de la noche / el golpe del día | 30 / 40 | Uno al día |
| Taller: reto de escribir / prueba propia / encargo | 30 / 5 (máximo 10 por reto) / 20 | Ninguno salvo lo indicado |
| Contrarreloj, fallar, pedir pistas, «No lo sé todavía» | 0 | **El oficio nunca baja** |

Estimación al acabar la historia: ≈ **19 500** puntos.

| # | Rango (neutro, por defecto) | Femenino | Masculino | Oficio | Cuándo llega (aprox.) |
|---|---|---|---|---|---|
| 1 | Billete de ida | Igual | Igual | 0 | Al empezar |
| 2 | Carné de la banda | Igual | Igual | 150 | Fin del prólogo |
| 3 | Mano ligera | Ratera de barrio | Ratero de barrio | 500 | Casilleros |
| 4 | Carterista profesional | Igual | Igual | 1000 | Mercado |
| 5 | Aprendiz de cerrajería | Igual | Igual | 1800 | Oficios o Cocheras |
| 6 | Ganzúa fina | Igual | Igual | 2800 | Cocheras o Puerto |
| 7 | Oído de estetoscopio | Igual | Igual | 4000 | Puerto o Archivo |
| 8 | Guante blanco | Ladrona de guante blanco | Ladrón de guante blanco | 5500 | Archivo |
| 9 | Pulso de relojería | Igual | Igual | 7300 | Jefatura o Casino |
| 10 | Oficial de cerrajería | Igual | Igual | 9500 | Ayuntamiento u Hotel |
| 11 | Leyenda del hampa | Igual | Igual | 12 500 | Correos o Gremios |
| 12 | Llave maestra de Herrumbre | Maestra cerrajera de Herrumbre | Maestro cerrajero de Herrumbre | **Reto final superado** (web o escritorio) | Final |

Después del rango 12: una **estrella de oficio** por cada 3000 puntos por encima de 18 000. **No
hay rango por distrito ni por capítulo** (K38): su papel lo cumple el **pestillo dorado**.

### d.8 Dominio, repaso espaciado y óxido (algoritmo canónico)

El algoritmo canónico es el **Leitner de 6 cajas con los tres ajustes de sistemas** (sistemas §4.7,
§4.8 y apéndice A, con 20 pruebas verificadas con `rustc` 1.100). Sustituye a la versión sin
ajustes del temario §6.3 (K35). Leitner es un método de repaso: cada concepto vive en una «caja»
numerada y cuanto más alta es la caja, más se tarda en volver a preguntarlo.

| Caja de Leitner | Próximo repaso | Cómo se ve en el llavero |
|---|---|---|
| 0 | Nunca practicado | En bruto |
| 1 | 1 día (el mismo día tras un fallo) | Tallada, 1 diente |
| 2 | 3 días | Tallada, 2 dientes |
| 3 | 7 días | Tallada, 3 dientes |
| 4 | 16 días | **Pulida** si cumple las condiciones de dominio; si no, tallada, 3 dientes |
| 5 | 35 días | **Consolidada** si cumple las condiciones de dominio |

| Regla | Valor canónico |
|---|---|
| Intervalos | **0, 1, 3, 7, 16 y 35 días** |
| Dominio («pulida») | Caja ≥ 4, aciertos limpios en **≥ 2 tipos de reto** y en **≥ 2 días distintos** |
| Acierto limpio | +1 caja; de la 0 a la 2 se puede subir el mismo día; desde la 2, **como mucho una subida por día de juego** (ajuste 1) |
| Con dudas, con estetoscopio, o la variante tras un fallo | Se queda (mínimo 1) (ajuste 2) |
| Con rayos X o chuleta | −1 (mínimo 1) |
| Fallo, «casi» | A la caja 1; **a la 2 si estaba en la 4 o la 5** (ajuste 3, caída amortiguada); vuelve el mismo día |
| «No lo sé todavía» | No sube; **desde la caja 3, baja una**; en la 1 o la 2 se queda; repaso mañana. Con una probabilidad de acierto limpio menor que 1/3, adivinar nunca deja una caja esperada mayor (cajas 2 a 5) (K86) |
| Llaves secundarias del reto | Un acierto las sube con las mismas reglas que la principal [usuario FP13, regla 1] (sistemas §4.7; motor §1.7, campo `conceptos`, K128). Un fallo o «No lo sé todavía» no las baja de caja, pero adelanta su repaso a mañana, como en la práctica [usuario rev. 1.4, K130] |
| Práctica de una llave no vencida | No cambia la caja; un fallo adelanta el repaso a mañana |
| Contrarreloj | No cambia la caja; un fallo adelanta el repaso a mañana |
| No jugar | **Nunca baja de caja**: solo aparece el óxido |
| Marca permanente | «Estuvo pulida» (estrellita en la llave); no se pierde nunca |
| Óxido leve | Retraso desde 1 día hasta el intervalo de su caja (en la caja 3, de 1 a 7 días) |
| Óxido medio | Retraso mayor que el intervalo y hasta el doble (en la caja 3, de 8 a 14 días) |
| Óxido fuerte | Retraso mayor que el doble del intervalo (en la caja 3, 15 días o más); los dientes siguen viéndose |
| Color del óxido | Herrumbre `#B4532A` (solo decorativo) **más textura granulada y texto** |
| Día de juego | Empieza a las **4:00** (ajustable de 0:00 a 6:00); el calendario nunca va hacia atrás |
| Llaves por repaso | **8** por defecto (de 4 a 15); primero cajas bajas, luego las más retrasadas |
| Un reto por llave | De tipo distinto al último, no visto en 14 días, con valores nuevos si es plantilla |
| Ruedas nuevas en el repaso | Hasta 2 de la parada en curso (ajustable) |
| Tamaño del repaso | Como mucho 10 ruedas, de 8 a 12 minutos |
| Lo que sobra | Espera sin perder nada: «Hoy, 8 llaves. Las otras 6 esperan sin prisa.» |
| Puesta al día | Tras más de 7 días sin jugar: 5 ruedas sin alarmas con las llaves más oxidadas |
| Reparto de la carga | Repasos de intervalo ≥ 7 días se mueven hasta 2 días si ese día está lleno (pendiente de implementar y probar) |
| Notificaciones | Ninguna en la web; en escritorio, recordatorio opcional [usuario U17] |
| Intercalado | Desde la parada 6, 1 o 2 ruedas de cada caja (≈ 30 %) son de llaves en cajas 1 a 3 de paradas anteriores, con etiqueta de origen («Del Puerto») |
| Ajuste automático | Mantener el acierto al primer intento entre el **70 % y el 85 %** |

### d.9 Dificultad y ajuste automático

| Parámetro | Aprendiz | Oficial (por defecto) | Maestro |
|---|---|---|---|
| Lámina durante el reto | Visible en todos los niveles, hasta la línea anterior a la decisiva | Visible en N1; en N2 y N3 la abren los rayos X | Oculta |
| Pistas (lo que se queda el jugador) | 100 / 75 / 50 % | 75 / 50 / 25 % | 60 / 35 / 15 % |
| Ofrecer pista | Tras 1 fallo o 90 s | Tras 2 fallos o 3 min | Nunca |
| Alarmas | Se encienden, no cuestan | Prima +25 / +10 / 0 y alarma general | Prima solo con 0 alarmas |
| Preguntas del porqué | Solo en conceptos nuevos | Automáticas | 1 de cada 2 ruedas |
| Variantes | Prefiere N1-N2 | Según la caja y el ajuste automático | Prefiere N2-N3 |
| Botín | ×1 | ×1 | ×1,5 |

Fuente: sistemas §4.5 y §4.6. **Ninguna insignia exige una dificultad.** El ajuste automático
(«Ajustar las cerraduras a mi ritmo») está activado por defecto, es transparente (el expediente
dice «Ajuste de las cerraduras: más guiadas») y solo cambia **qué variante** sale, nunca qué se
aprende.

### d.10 Modos

| Modo | Desde cuándo | Duración | Alarmas | Botín | Cuenta para el dominio | Plataforma |
|---|---|---|---|---|---|---|
| Historia | Siempre | Unas 31 h | Sí | Sí | Sí | Web y escritorio |
| El trabajito de la noche | Primera llave tallada | 8-12 min | No | 8 por rueda + 20 | Sí | Ambas |
| La mesa de trabajo | Primera llave tallada | Libre | No | No | Solo si la llave está vencida | Ambas |
| Golpe del día | Fin de la parada 1 | 6-10 min | Pilotos sí, alarma general no | 12 por rueda + 30 | Sí | Ambas |
| La ronda del sereno | Ajuste activado y 10 llaves pulidas | 4-8 min | No | No | No | Ambas [usuario U18] |
| Taller | Cajas de escribir: con el taller preparado. Encargos y taller libre: fin de la parada 3 | Libre | No | Fijo | Sí (`EscribirCodigo`) | Escritorio |
| Modo clásico | Parada 0 | 10-20 min | Las del clásico | Monedero propio | No | Ambas (la terminal, por enlace) |

Fuente: sistemas §5. **Contrarreloj:** 10 ruedas N1-N2 de llaves pulidas; 30 a 45 s por rueda
según el tipo, con multiplicadores ×1, ×1,5 (por defecto), ×2 y ×3; pausa cuando se quiera; marca
personal, nunca contra otras personas. **Golpe del día:** 2 ruedas de llaves vencidas, 2 de la
parada en curso y 1 «rareza del Escribano»; semilla = fecha + partida. **Máquina del Tuerto:** 5
cajas, 60 monedas iniciales, estetoscopio a 40 (revela un dígito), silenciador a 30 (+3 intentos),
2 alarmas y te pillan, como el juego de terminal (sistemas §5.7 y §14.1).

### d.11 Insignias: número, categorías, metales y rareza

**Catálogo canónico: el de sistemas §6** (118 insignias con identificador, condición exacta,
metal, icono y recompensa). La lista nominal de las maquetas (33) y la de la hoja de ruta (10 y 40)
quedan sustituidas (K47).

| Momento | Insignias activas | Cuáles |
|---|---|---|
| H1a (prólogo interno) | **3** | `primer_clac`, `ya_eres_de_la_banda`, `un_informe_no_una_nota` |
| H1, MVP (paradas 0 a 2) [usuario U03] | **12** | Las 3 anteriores + `lacre_y_bisagra`, `ojo_de_tasador`, `primera_vuelta_de_manivela`, `esta_vez_si`, `todavia`, `manos_limpias`, `escribano_o_inspectora`, `de_dia_y_de_noche`, `despues_del_timbre` (10 de 12 premian aprender) [canon] |
| H2, alfa (paradas 0 a 6) | **40** | Las alcanzables con llavero, repaso, taller y paradas 0 a 6 (sistemas §13 las llamaba «MVP») |
| v0.3 a v0.5 | Crecen con cada entrega | Se activan las insignias cuya condición ya se puede cumplir |
| v0.6 y 1.0 | **118** | Todo el catálogo |

| Categoría | Insignias | Premian aprender | Forma en el estuche |
|---|---|---|---|
| Aprendizaje: distritos | 18 | 18 | Escudo |
| Aprendizaje: hábitos de quien aprende | 24 | 24 | Círculo |
| Maestría | 22 | 22 | Círculo |
| Perseverancia | 17 | 14 | Círculo |
| Exploración | 12 | 5 | Círculo |
| Curiosidad | 8 | 6 | Círculo |
| Secretos | 7 | 2 | Rombo |
| Coleccionismo | 10 | 1 | Círculo |
| **Total** | **118** | **92 (78 %)** | |

Las 7 categorías (la primera con dos grupos) son las de sistemas §6.10; las tres formas son las de
la maqueta (maquetas §7.1).

| Metal (lo que ve el jugador) | Para qué | Insignias |
|---|---|---|
| Hierro | Primeros pasos y hábitos comunes | 43 |
| Latón | Distritos y hábitos sostenidos | 45 |
| Plata | Maestría | 20 |
| Pan de oro | Secretas y las dos del final | 10 |

- **Rareza (K47, K112):** el jugador ve **el metal**, nunca un porcentaje de jugadores: el juego no
  te compara con otras personas (d.12) y los datos de uso, que solo comparte quien quiere
  [usuario U04], no representan a todos; un porcentaje sacado de ellos engañaría (maquetas D13).
  Esos datos (hecho `H12 insignia`) solo sirven para calibrar por dentro la rareza del catálogo.
  La columna «Rareza» de sistemas §6 (común, poco común, rara, muy rara) queda como **estimación
  interna de diseño** para equilibrar el catálogo.
- **Plataforma:** 7 son solo de escritorio y no cuentan en la web.
- **Contrarreloj:** sus 2 insignias no existen en el estuche mientras el modo esté apagado.
- **Total que ve el jugador** con el contrarreloj apagado: **116 en escritorio** y **109 en la
  web** [cálculo]. La portada de la maqueta («9 de 33») pasa a «9 de 116».
- **Lo que ninguna insignia exige:** velocidad (salvo las 2 del contrarreloj), días seguidos, una
  dificultad ni jugar sin pistas en toda la partida. Seis premian un momento concreto sin pistas
  (`manos_limpias` y `todavia`, del MVP; `amigo_del_escribano`, `sin_chuleta`, `ni_una_sola_alarma`
  y `nada_en_el_apartado`) y se quedan como están [usuario rev. 1.4, K129].
- **Recompensas:** solo cosméticas (títulos, trofeos, esmaltes, portadas del Cuaderno, anillas del
  llavero). Ninguna da monedas ni oficio.
- **Secretas:** «Insignia secreta: sigue jugando»; tras el final, una pista de una línea.

### d.12 Barras de progreso

Todas las calcula el núcleo y la interfaz solo las pinta (sistemas §7.1). Las principales:

| Barra o indicador | Qué mide | Dónde |
|---|---|---|
| Ruedas | Ruedas alineadas de la caja («Ruedas alineadas: 2 de 5») y cuál vuelve | HUD de la caja |
| Pilotos | Alarmas de la caja («Alarmas: 1 de 3») | HUD |
| Bolsa y monedas | Botín de la caja y monedero | HUD |
| Anillo de la parada | Cajas obligatorias abiertas (de 4), con la caja blindada aparte | Plano, ficha de distrito |
| Pestillos | Retirados de 15, dorados aparte | Portada (la puerta), plano |
| Avance del golpe | Ruedas obligatorias alineadas alguna vez, de 226, en % | Expediente |
| Llavero por aro | Llaves pulidas por parada | Llavero, plano, expediente |
| Oficio hacia el siguiente rango | Puntos sobre el umbral | Portada, expediente, resumen |
| Llaves que piden repaso | Vencidas y minutos estimados: ruedas × 70 s, con una rueda por llave, sin contar las ruedas nuevas del repaso y redondeado hacia arriba al minuto («3 llaves piden repaso. Unos 4 minutos.», «6 llaves... Unos 7 minutos.») (K95) | Portada, plano, llavero |
| Progreso de cada insignia | Valor actual frente al objetivo («6 de 10») | Estuche |
| Acierto al primer intento, pistas, retención, calibración | Por parada y global | Expediente |

Reglas (sistemas §7.4): cada barra con su cifra en texto y `role="progressbar"`; con menos de 10
casos, «3 de 7» y no porcentajes; sin comparaciones con otras personas; **sin rachas ni contadores
que vuelvan a cero**; las barras se rellenan en 320 ms solo tras una acción del jugador.

### d.13 Paleta, tipografía, forma y movimiento

**Identidad: «Esmalte y pan de oro»** (dirección §3.A y §4). La paleta provisional de la
arquitectura («sodio de noche, cianotipo de día»: `#141A2E`, `#F4A940`, `#DCE5EF`, `#E29BE8`...)
**queda anulada** (K49). Nunca negro puro ni crema.

**Tokens esenciales.** Contraste medido sobre `esmalte` (dirección §4.1.4; fórmula de las WCAG 2.x).

| Token | Noche: «Esmalte de noche» | Contraste | Día: «Esmalte de oficina» | Contraste | Uso |
|---|---|---|---|---|---|
| `esmalte` | `#16332C` verde botella | Fondo | `#D8E4DC` celadón | Fondo | Fondo general |
| `esmalte-alto` | `#1F433A` | Superficie | `#EEF4EF` | Superficie | Paneles y superficies elevadas |
| `pizarra` | `#0F2621` | Superficie | `#F6F9F4` | Superficie | Ventanilla de código y láminas |
| `texto` | `#F1E8CF` marfil | 11,13:1 | `#13281F` tinta verde | 11,88:1 | Texto principal (AAA) |
| `texto-tenue` | `#BCC2AC` | 7,42:1 | `#3D584D` | 5,94:1 | Texto secundario |
| `laton` (acento interactivo) | `#E2BC5E` | 7,51:1 | `#7A5A10` bronce | 4,87:1 (solo 16 px o negrita) | Botón principal, foco, progreso |
| `sobre-laton` | `#16332C` | 7,51:1 | `#FFFBF0` | 6,16:1 | Texto del botón principal |
| `placa` y `sobre-placa` | `#E2BC5E` con `#16332C` | 7,51:1 | `#E2BC5E` con `#13281F` | 8,58:1 | Placas de latón (iguales con cualquier luz) |
| `granate` | `#7A1F2B` | Superficie | `#8B2A36` | Superficie | Alarma y sellos |
| `granate-texto` | `#EC979E` | 6,14:1 | `#8B2A36` | 6,47:1 | Avisos de alarma en texto. El `granate` de noche no se lee como texto (e.12) |
| `sobre-granate` | `#F1E8CF` | 8,35:1 | `#FFFBF0` | 8,18:1 | Texto sobre `granate`: botón de alarma y sellos (e.12) |
| `borde` | `#8C9C72` | 4,61:1 | `#5F7368` | 3,88:1 | Bordes de campos (≥ 3:1) |
| `linea-actual` | `#1F3E34` | Fondo | `#E8EFD9` | Fondo | Línea de código en ejecución |
| Éxito | `#86E0A8` (fondo `#1D4C3B`) | 8,58:1 | `#1B6E41` (fondo `#D2EDDB`) | 4,79:1 | Círculo con ✓, sello «Conforme» |
| Error | `#FF9A8F` (fondo `#4B2329`) | 6,65:1 | `#A8231B` (fondo `#F7DAD6`) | 5,49:1 | Octógono con ✕ |
| Aviso | `#F6A957` (fondo `#4A3519`) | 6,95:1 | `#8A4B00` (fondo `#F6E4C6`) | 5,20:1 | Triángulo con ! (nota al margen) |
| Información | `#8CC8FF` (fondo `#1C3A52`) | 7,66:1 | `#1D5A94` (fondo `#D7E6F4`) | 5,46:1 | Cuadrado con i (telegrama) |

| Estado de la memoria (láminas) | Noche | Día | Forma obligatoria | Icono |
|---|---|---|---|---|
| Dueño (`--mem-dueno`) | `#F1E8CF` | `#13281F` | Contorno sólido grueso | Llave patentada |
| Préstamo compartido `&` (`--mem-compartido`) | `#8CC8FF` | `#1D5A94` | Discontinuo | Ojo |
| Préstamo mutable `&mut` (`--mem-mutable`) | `#F4975A` | `#A4470F` | **Doble** | **Llave inglesa** |
| Movido (`--mem-movido`) | `#7E918A` | `#6F8078` | Rayado y sello «Movido» | Gancho vacío |
| Liberado | Contorno punteado `#7E918A` | Contorno punteado `#6F8078` | Sin relleno | Taquilla vacía |

Las láminas se dibujan sobre `pizarra` (el movido de día da 3,93:1 ahí). Los nombres de los
tokens de memoria son `--mem-*` (dirección §4.10), no los `--c-dueno` de la arquitectura (K72).

| Variante | Noche | Día |
|---|---|---|
| Contraste alto | Fondo `#0C221C`, texto `#FFFFFF` (16,65:1), acento `#FFD866` (12,10:1) | Fondo `#FFFFFF`, texto `#06140F` (18,84:1), acento `#5A3E00` (9,89:1) |
| Daltonismo rojo y verde (K88: ningún semántico coincide con un `--mem-*`) | Éxito marfil `#F1E8CF` con el círculo ✓; error `#F4975A` con el octógono, solo fuera de las láminas (dentro, el octógono va en el color del texto); aviso `#F2D35B`; información marfil | Éxito tinta `#13281F` con el círculo ✓; error `#A4470F` igual que de noche; aviso `#6E5A00`; información tinta |
| Código (K87) | Todo en `texto`, con peso (palabra clave 600, tipo y macro 500), cursiva (cadenas y *lifetimes*) y cifras tabulares; comentarios en gris de lápiz `#C4C8C8` con Recursive informal. Nunca azul, naranja, latón ni rojo | Igual, con gris de lápiz `#4A4A40` |
| Esmalte alternativo (mercado) | «Azul telégrafo»: `#172C3D`, `#203A50`, `#0F2130` | «Gris acero»: `#DCE2E4`, `#F0F3F4`, `#F7F9FA` |

| Solo decorativos (nunca texto) | Hex |
|---|---|
| Pan de oro | `#C9A23F` |
| Herrumbre (óxido, rastro del Palanca) | `#B4532A` |
| Cardenillo | `#5E9C8A` |
| Luz de sodio (apertura, pestillos retirados) | `#F6C66B` |

| Materiales añadidos por las maquetas (aceptados) | Día | Noche | Para qué |
|---|---|---|---|
| `--terciopelo` | `#1E463B` | `#12302A` | Forro del estuche (oscuro también de día: es un objeto) |
| `--terciopelo-hueco` | `#6E9184` | `#5E7F73` | Silueta de la insignia que falta |
| `--hierro` | `#5D6A64` | `#7D8A84` | Pestillo echado |
| `--marfil-esfera` | `#F1E8CF` | `#F1E8CF` | Esfera del dial (aguja de bronce `#7A5A10`: 5,21:1) |
| `--baquelita` | `#2B231E` | `#2B231E` | Interruptores |

Fuente: maquetas §2.3 y §10.1; UX C01.

**Tipografía (dirección §4.2; K50):** **Besley** (títulos y placas), **Archivo** (interfaz y
lectura), **Recursive** (código con `MONO 1, CASL 0`; comentarios con `CASL 1`) y **Atkinson
Hyperlegible Next** (fuente de lectura fácil). Las fuentes provisionales de la arquitectura (Big
Shoulders Stencil, Atkinson Hyperlegible Mono) quedan anuladas. Ligaduras de código desactivadas;
cifras tabulares en el HUD; ninguna mayúscula espaciada salvo la placa del fabricante; texto mínimo
de 14 px (maquetas §2.5); código a 18 px con una medida de 60 caracteres (UX U3).

**Forma:** radios por material: puerta 20 px, ventanilla 12, botón 8, campo 6, ficha 4
(dirección §4.4 y §4.10). Espaciado: 4, 8, 12, 16, 24, 32, 48, 64 y 96 px. Relieve teñido de
esmalte, nunca sombra gris común (UX §8).

**Movimiento (dirección §5):**

| Token o pieza | Valor canónico |
|---|---|
| `--dur-instante`, `--dur-rapida`, `--dur-base`, `--dur-media`, `--dur-lenta` | 80, 120, 200, 320 y 480 ms |
| Apertura completa (`--dur-escena`) | **2600 ms** (caja del distrito y cámara final); se salta con clic, Espacio, Escape o cualquier tecla (K59) |
| Apertura corta | Unos 800 ms (cajas normales) |
| Fotogramas de la puerta | 24 a 30 fps, imágenes sueltas (arte §0) |
| Latido del piloto | **500 ms por latido**: 2 latidos en un fallo, 3 en la alarma general (K58) |
| Trinquete del dial | 150 ms por posición, un diente por marca de 3,6° (maquetas §2.4) |
| Cambio de modo noche y día | Fundido de 400 ms, como una lámpara |
| Niveles | Completas, Reducidas y Mínimas; el halo de lo que cambió en una lámina **se mantiene en los tres** (K60) |
| Curvas | `--curva-salida`, `--curva-entrada` y `--curva-mecanica` (dirección §5.4) |

### d.14 Ajustes canónicos

La lista completa con claves y lugar de guardado está en sistemas §9 y el efecto en cada
componente en UX §7.2. Aquí van **la estructura canónica** y los valores que estaban en conflicto
(K53, K54, K61 a K65). Los ajustes de presentación se guardan en `localStorage` (`rc.ajustes.v1`,
por partida) y se leen antes de pintar; los que cambian reglas viven en la partida, en Rust.

**Secciones de la pantalla de Ajustes (K65):** Aspecto, Lectura, Movimiento, Sonido, Juego, Tu
perfil, Accesibilidad, Tus datos, Taller (solo escritorio) e Información. «Accesibilidad» reúne
además los ajustes de otras secciones más usados para accesibilidad (los mismos controles, no
copias; UX §7.1).

| Sección | Ajuste | Valores | Por defecto |
|---|---|---|---|
| Aspecto | Modo de color | Como el sistema, Según la hora, Noche, Día | Como el sistema |
| Aspecto | El día empieza / La noche empieza (con «Según la hora») | 5:00-12:00 / 16:00-23:00 | 8:00 / 20:00 |
| Aspecto | Esmalte de la interfaz | De serie, Azul telégrafo (noche), Gris acero (día) | De serie |
| Aspecto | Contraste alto | Como el sistema, Sí, No | Como el sistema |
| Aspecto | Colores para daltonismo | No, Rojo y verde, Azul y amarillo (cuando su paleta esté diseñada y verificada) | No |
| Aspecto | Fondos ilustrados / Texturas | Completos o Sencillos / Sí o No | Completos / Sí |
| Lectura | Tamaño del texto | **90, 100, 110, 125, 150, 175 y 200 %** | 100 % |
| Lectura | Tamaño del código | Como el texto, un paso más, un paso menos | Como el texto |
| Lectura | Fuente | Archivo, Atkinson Hyperlegible Next | Archivo |
| Lectura | Espaciado del texto | Normal, Amplio | Normal |
| Lectura | Lectura fácil | Sí, No | No |
| Lectura | Ancho de los párrafos | Estrecho (64 caracteres), Amplio (80) | Estrecho |
| Lectura | Líneas largas de código | Ajustar en pantallas estrechas, Ajustar siempre, No ajustar nunca | Ajustar en pantallas estrechas |
| Lectura | Mostrar términos en inglés | Sí, No | Sí |
| Lectura | Cómo aparece el texto / Avance de los diálogos / Duración de los avisos | Entero, Letra a letra rápido, Letra a letra pausado / Manual, Automático / Normal, Larga, Hasta que los cierre | Entero / Manual / Normal |
| Movimiento | Animaciones | Como el sistema (Reducidas si el sistema pide menos movimiento; si no, Completas), Completas, Reducidas, Mínimas | Como el sistema |
| Movimiento | La apertura | Completa en las cajas del distrito, Siempre corta, Solo el resultado | Completa en las cajas del distrito |
| Movimiento | Láminas / Velocidad de las láminas | Paso a paso, Avanzan solas / 0,5× a 2× | Paso a paso / 1× |
| Movimiento | Profundidad en los fondos / Ferro camina / Pilotos que laten | Sí, No | Sí (No con Reducidas en fondos y pilotos) |
| Sonido | General, Música, Ambiente, Efectos, Interfaz | 0 a 100 | **80, 60, 50, 80, 60** |
| Sonido | Subtítulos de sonido | Sí, No | **Sí** |
| Sonido | Música que crece con las ruedas / Bajar la música al leer | Sí, No | Sí / Sí (−8 dB) |
| Sonido | Audio en mono / Modo calma / Silenciar al cambiar de ventana | Sí, No | No / No / Sí |
| Sonido | Alarma de la caja del distrito | Timbre, Campanilla suave, Solo visual | Timbre |
| Juego | Dificultad | Aprendiz, Oficial, Maestro | Oficial |
| Juego | Ajustar las cerraduras a mi ritmo | Sí, No | Sí |
| Juego | Ofrecer pista | Nunca; Tras 2 fallos o 3 minutos; Tras 1 fallo o 90 segundos | Según la dificultad |
| Juego | Preguntas del porqué | Automáticas, Siempre, Solo en conceptos nuevos | Automáticas |
| Juego | Preguntar mi seguridad | Sí, No | **Sí** |
| Juego | Ver el mecanismo mientras pienso | Según la dificultad, Siempre, Nunca | Según la dificultad |
| Juego | Mezclar ruedas de paradas anteriores | Sí, No | Sí |
| Juego | Llaves por repaso / Incluir 2 ruedas nuevas | 4 a 15 / Sí, No | 8 / Sí |
| Juego | El día de juego empieza a las | 0:00 a 6:00 | 4:00 |
| Juego | Avisar en la portada de las llaves que piden repaso | Sí, No | Sí (solo dentro del juego) |
| Juego | Mostrar el contrarreloj / Tiempo del contrarreloj | Sí, No / ×1, ×1,5, ×2, ×3 | **No** / ×1,5 |
| Juego | Mostrar el código de error (E0382) | Sí, No | Sí |
| Juego | Mensaje original de `rustc` | Plegado, Desplegado, Al lado de la traducción | Plegado; **las 10 primeras fichas del juego salen desplegadas y anotadas** (K61) |
| Juego | Ver cómo está hecho / Consejos de Ferro | Sí, No | No / Sí |
| Juego | Confirmar al salir de una caja / Confirmar las compras | Sí, No | No / Sí |
| Juego | Sugerir una pausa | A los 45, 60 o 90 minutos; Nunca | A los 60 minutos |
| Juego | Recordatorio de repaso (escritorio) | Desactivado, A una hora | Desactivado [usuario U17] |
| Tu perfil | Alias / Cómo te nombra el juego | 1 a **20** caracteres / Neutra, Femenino, Masculino | «Gato» / Neutra |
| Tu perfil | Silueta / Pañuelo / Título | 1 a 3 / los poseídos / los conseguidos o ninguno | 1 / **Latón** / Ninguno |
| Accesibilidad | Foco más visible / Tamaño de las zonas que se pulsan | Sí, No / 44 px, 56 px | No / 44 px |
| Accesibilidad | Atajos de una tecla / Cambiar los atajos | Activados, Desactivados / tabla d.15 | Activados / los de serie |
| Accesibilidad | Zoom de la ventana con Ctrl (escritorio) | Sí, No | Sí |
| Accesibilidad | Anunciar la narración de las láminas / Ver las láminas como tabla | Sí, No | Sí / No |
| Accesibilidad | Barra de teclas de Rust / Huecos con fichas en vez de escribir | Automática, Siempre, Nunca | Automática (en pantallas táctiles) |
| Accesibilidad | Consejos para lector de pantalla | Sí, No | No |
| Tus datos | Exportar e importar progreso, copias automáticas, partidas (hasta **6**), pedir al navegador que guarde, borrar mi progreso, partidas borradas (30 días), estado del guardado, exportar diario de sesión (K111) | Acciones | No aplica |
| Tus datos | Compartir datos de uso [usuario U04]: por partida (clave `datos.compartir_uso` en `rc.ajustes.v1`, nunca en la exportación), desde los 16 años y solo si la compilación trae la opción; encenderlo abre la misma pregunta del plano, con su casilla «Tengo 16 años o más» (K110) | Sí, No | **No** |
| Tus datos | Lo que se ha enviado (P38): ver, descargar y borrar lo enviado | Acciones | No aplica |
| Taller | Estado del taller, Preparar el taller, Comprobar mientras escribo, Autocompletado en el editor, Abrir en mi editor | Acciones y Sí/No | Comprobar: Sí; Autocompletado: No |
| Información | Versión, Créditos, Licencias, Privacidad (P37, con el texto de K110), Buscar actualizaciones (escritorio), Informar de un problema, Cómo está hecho | Pantallas | No aplica |

**Ajustes que desaparecen:** «Modo leyenda» y «Mostrar la racha» (UX §7.1), el interruptor
«Alarma general en la caja del distrito» y «Contrarreloj en el repaso» (maqueta de ajustes)
y «Voces y murmullos» salvo que [usuario U16] elija voces. «Enviar datos de uso anónimos» no
desaparece: con U04 = (b) pasa a llamarse «Compartir datos de uso», sin «anónimos» (K110).

### d.15 Atajos de teclado

| Tecla | Dónde | Acción | Reasignable |
|---|---|---|---|
| `Escape` | Todo | Cierra la capa superior; en la cerradura sin nada abierto, abre la pausa | No |
| `?` o `F1` | Todo | Abre «Atajos de teclado» | No |
| `1` a `6` | Cerradura | Elige esa opción y gira el dial | Sí |
| `Intro` | Cerradura | Probar combinación | No |
| `N` | Cerradura | No lo sé todavía | Sí |
| `P` | Cerradura | Pedir pista al Tuerto | Sí |
| `S` | Cerradura | Cambiar la seguridad | Sí |
| `L` | Cerradura y resultado | Ver la lámina paso a paso (en móvil, pestaña Lámina) | Sí |
| `O` | Ficha del Escribano | Ver el mensaje original de `rustc` [canon] | Sí |
| `C` | Pantallas de juego | Abrir el cuaderno | Sí |
| `V` | Plano | Cambiar entre vista Plano y vista Ciudad | Sí |
| `T` | Lámina | Ver la lámina como tabla | Sí |
| `M` | Todo | Silenciar o devolver el sonido | Sí |
| `←` `→`, `Espacio`, `Inicio`, `Fin` | Lámina (foco en la manivela) | Paso atrás y adelante, reproducir o pausar, al principio, hasta el final | No |
| `Espacio`, `Escape` o cualquier tecla | Apertura | Saltar la animación | No |
| `Ctrl` + `Intro` | Editor del taller | Compilar y probar | No |
| `Escape` y después `Tab` | Editor | Salir del editor | No |

Los atajos de una tecla solo funcionan fuera de campos de texto, editor y deslizadores, y se
pueden apagar o reasignar (criterio 2.1.4 de las WCAG; UX D13). Cambios respecto a las secciones:
`A` pasa a `L` y el mensaje original pasa de `M` a `O` (K57).

### d.16 Accesibilidad

| Compromiso | Valor | Fuente |
|---|---|---|
| Norma | WCAG 2.2 AA completa y varios AAA voluntarios | UX §6.1 |
| Contraste del texto principal | 7:1 o más (AAA) | UX U8; d.13 |
| Foco visible | Anillo de latón de 3 px con 2 px de separación, nunca animado | UX U8; maquetas §2.5 |
| Objetivos táctiles | 44 px (56 px con el ajuste) | UX U8 |
| Texto | Hasta el 200 % con el ajuste; zoom del navegador al 200 % y reflujo a 320 px sin pérdida | UX §5.8; hoja de ruta C15 |
| Destellos | Nada parpadea más de 2 veces por segundo (margen sobre el límite de 3) | UX D9 (K58) |
| Color | Nunca como único canal: forma, icono y palabra | Dirección §4.1.3 |
| Láminas | Narración paso a paso y vista de tabla; teclado completo en los minijuegos | UX §6.3; hoja de ruta §3.0.4 |
| Lectura fácil | Modo inspirado en UNE 153101:2018 EX | UX §6.6 |
| Sonido | Nada solo por sonido; subtítulos de sonido como banda visual | Arte §10 (desviación 6); hoja de ruta A13 |

### d.17 Presupuestos técnicos

| Recurso | Presupuesto | Fuente |
|---|---|---|
| **Primera pantalla jugable** (la primera rueda del prólogo, lista para responder) | **≤ 490 KB** y ≤ 4 s en un móvil medio con 4G, repartidos así: interfaz ≤ 100 KB, WASM del núcleo ≤ 200 KB (perfil `wasm`), fuentes ≤ 90 KB (Archivo y Besley; Recursive y Atkinson, diferidas), arte ≤ 60 KB y contenido ≤ 40 KB (K99). El arte cuenta la portada a 1x, que es la que pide el móvil de referencia; los ≤ 110 KB de ART-T01 son su archivo a 2x, para pantallas anchas y densas, y no entran en esta cuenta (K123) | Sustituye a 120 + 250 + 150 + 80 KB, que sumaban más que el total |
| Arte por parada / audio por parada | ≤ 300 KB / ≤ 1,2 MB (diferido, solo con sonido) | Arte §6.1 |
| Por tipo de caja | ≤ 25 + 60 KB de capas y ≤ 500 KB de apertura a 2x | Arte §6.1 |
| Cámara final | ≤ 1,4 MB | Arte §6.1 |
| CodeMirror (editor) | ≤ 160 KB, bajo demanda | Arquitectura §4.11 |
| Índice del contenido / JSON de un distrito | ≤ 20 KB / ≤ 40 KB | Arquitectura §4.11 |
| Web completa visitada en un modo | ≈ 29 MB (≈ 21 MB de audio) | Arte §6.1 |
| **Instalador de Windows** | **≤ 60 MB** [canon]: recursos ≤ 32 MB (arte ≈ 6 MB en los dos modos y audio Opus ≈ 21 MB) y programa ≤ 25 MB (Tauri, wasmtime, interfaz y núcleo). Si el programa pasa de 25 MB, se prueba wasmi; si los recursos pasan de 32 MB, se baja la tasa del audio de escritorio. Nunca descarga obligatoria tras instalar (K71) | Sustituye a los 35 MB de arquitectura §4.11 |
| Arranque de la aplicación de escritorio | ≤ 3 s en el equipo de referencia | Hoja de ruta B5 |
| Taller: código / compilación / ejecución | ≤ 16 KB y 400 líneas (en los encargos T14 no cuentan los comentarios, las líneas vacías ni el módulo `azar`, e.12) / `rustc` directo a `wasm32-wasip1`, 20 s de reloj, 1 GB, ≤ 8 procesos / ≈ 2-5 s por prueba, 64 MB de memoria, 64 KB de salida (se calibran en el spike S2) | Arquitectura §5.1 (K43) |
| Partida guardada | ≤ 300 KB tras un año [estimación] | Sistemas SJ15 |
| Módulo de datos de uso [usuario U04] | ≤ 8 KB brotli, cargado solo tras consentir y fuera de la primera pantalla (no cuenta en los 490 KB) [propuesta] | Plan 6.11.6 y 6.12.1 |
| Lote de datos de uso [usuario U04] | ≤ 100 hechos y ≤ 48 KB por lote; una sesión, hasta 300 lotes y `n` ≤ 10 000; cola por partida, hasta 2000 hechos o 14 días; copia de lo enviado en el equipo y hechos en el servidor, 180 días [propuesta] | Plan 6.11.6 |
| Memoria de imágenes | ≤ 150 MiB en el pico de la apertura; ≤ 60 MiB fuera | Arte §6.4 |
| Memoria total de la pestaña | ≤ 250 MB tras 1 h de juego, contando el pico de imágenes y el audio de un lugar (K99) | Sustituye a los 150 MB de la hoja de ruta, menores que la suma de sus partes |
| Rutas de error en los mensajes | `src/main.rs`, *crate* `golpe` | Motor §9.10 |
| Líneas de código de un reto | Hasta 60 columnas, sin aviso; de 61 a 72, aviso; a partir de 73, error (e.12) | Motor §9.6 |

### d.18 Hitos (resumen de la hoja de ruta)

| Hito | Versión | Alcance | Fecha objetivo [estimación; optimista, sin colchón, K89] |
|---|---|---|---|
| H-P | Ninguna | Fase P: decisiones bloqueantes (U01 a U06, tomadas el 16-12-2026), este canon aprobado y aplicado, licencia, repositorio consolidado y la parte legal de los datos de uso (FP15). **Cerrada el 18-12-2026** [usuario], salvo el `git push` y ejecutar `herramientas/configurar-github.ps1` | 8-01-2027 |
| H0 | `v0.0.x` | Spikes S1 a S12 (S12: datos de uso de punta a punta [usuario U04]) | 5-02-2027 |
| H1a | `v0.1.0-pre.1` | «La consigna»: prólogo jugable, interno (en local, en tu equipo [usuario FP14]); el modo clásico responde también en `revientacajas-terminal.joseardiles.online` [usuario U05] | 26-03-2027 |
| H1 | `v0.1.0` | MVP «La primera noche»: paradas 0 a 2 [usuario U03], publicado en `revientacajas.joseardiles.online` [usuario U05], con la opción de compartir datos de uso si cumple A17 y A18 y la política está revisada (DO07) [usuario U04] | 28-05-2027 |
| H2 | `v0.2.0` | Alfa «El Puerto»: paradas 3 a 6, llavero, repaso, taller e instalador | 29-10-2027 |
| H3 | `v0.3` a `v0.6` | Paradas 7-9, 10-12, 13-15 y Banco Central | v0.6: 29-09-2028 |
| H4 | `v0.9.0` | Candidata | 24-11-2028 |
| H5 | `v1.0.0` | Versión 1.0 | 15-12-2028: fecha razonable de la «1.0 esencial» si se elige al cerrar H2 (U07). La 1.0 completa: P50 finales de mayo de 2029 y P80 principios de noviembre de 2029 con lo que añade U04 (en la versión 1.1, mediados de abril y finales de septiembre de 2029) [cálculo] |
| H6 | `v1.x`, `v2.0` | Expansión y temporada 2 [usuario U19] | 2029 en adelante |

Fechas con las 20 horas por semana que decidiste [usuario U02] (hoja de ruta §0 y §1.4). **No
llevan colchón** (K89): equivalen a la estimación mínima o a la media. Lo que añaden U04 y U05 no
mueve estas fechas objetivo (plan 7.2.6, regla 5): se trata como riesgo y se decide con datos en
A15 y en U07. Las fechas probables (P50 y P80, con 4 semanas al año sin trabajo y un colchón del
20 % en la P80) están en el plan maestro, 7.2.4. Por ejemplo, el MVP: en la versión 1.1, P50
finales de mayo de 2027 y P80 finales de junio de 2027; con lo que añade U05 (≈ 6-12 h tuyas antes
del MVP), P50 finales de mayo o primeros días de junio y P80 finales de junio o primeros días de
julio de 2027; y sumando lo de U04 en H1 (≈ 37 h en el punto medio), P50 mediados de junio y P80
mediados de julio de 2027 [cálculo]. Si se aplica la regla «U04 no retrasa el MVP» (plan 7.4.4: el
día de publicar la `v0.1.0`, objetivo 28-05-2027, si no se cumplen A17 y A18 o la política no quedó
revisada (DO07) antes del 30-04-2027, la web se publica con la bandera apagada y la opción llega en
una `v0.1.1`), el MVP se queda con las fechas de U05 sola.

**Un hito termina cuando cumple sus criterios de aceptación**, no cuando pasa su fecha ni cuando se
gastan sus horas estimadas: no hay registro de horas [usuario FP10]. Al cerrar cada hito se anota su
fecha real de cierre, que se compara con la P50 y la P80, y la velocidad se calcula con las JP
estimadas de los paquetes terminados por semana de calendario (plan maestro 7.2.1, 7.2.6 y 7.5.6).
Sin probadores externos [usuario FP9], las pruebas cuestan unas 10 a 15 JP menos (QA04); no se restan
de las fechas de esta tabla ni de las P50 y P80: quedan como margen hasta la recalibración de A15.

### d.19 Las constantes en código

Este módulo resume en Rust las constantes que más se repiten. La referencia completa, con el
estado de cada llave y sus 20 pruebas, es sistemas apéndice A. Se compiló y probó con
`rustc 1.100.0`, edición 2024 (`rustc --edition 2024 --test`: 3 pruebas, 0 fallos).

```rust
//! Constantes canónicas del diseño (canon.md, apartado d).
//! Resumen: la referencia completa está en sistemas-de-juego.md, apéndice A.

/// Días hasta el siguiente repaso según la caja de Leitner (0 a 5).
pub const INTERVALOS: [u32; 6] = [0, 1, 3, 7, 16, 35];

/// Mínimo de ruedas de una caja normal de la historia.
pub const RUEDAS_MIN: usize = 4;
/// Máximo de ruedas de una caja normal de la historia.
pub const RUEDAS_MAX: usize = 6;

/// Pilotos de alarma por caja. Con el último salta la alarma general.
pub const PILOTOS_POR_CAJA: u8 = 3;

/// Oficio necesario para los rangos 1 a 11 (el 12 llega con el reto final).
pub const UMBRALES_RANGO: [u32; 11] = [0, 150, 500, 1000, 1800, 2800, 4000, 5500, 7300, 9500, 12_500];

/// Las tres dificultades del juego.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dificultad {
    Aprendiz,
    Oficial,
    Maestro,
}

/// Óxido de una llave: un recordatorio que no quita nada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oxido {
    Ninguno,
    Leve,
    Medio,
    Fuerte,
}

/// Parte del botín de la rueda que se queda el jugador (en %) según la pista
/// más profunda que usó: 0 ninguna, 1 estetoscopio, 2 rayos X, 3 chuleta.
pub fn botin_tras_pista(d: Dificultad, pista: u8) -> u32 {
    match (d, pista) {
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

/// Prima de la caja (en % de la bolsa) según las alarmas, en dificultad Oficial.
pub fn prima_caja(alarmas: u8) -> u32 {
    match alarmas {
        0 => 25,
        1 => 10,
        _ => 0,
    }
}

/// Óxido de una llave según su caja de Leitner y los días de retraso del repaso.
pub fn oxido(caja: usize, retraso: u32) -> Oxido {
    let intervalo = INTERVALOS[caja.min(5)].max(1);
    if caja == 0 || retraso == 0 {
        Oxido::Ninguno
    } else if retraso <= intervalo {
        Oxido::Leve
    } else if retraso <= 2 * intervalo {
        Oxido::Medio
    } else {
        Oxido::Fuerte
    }
}

/// Rango de 1 a 12 según el oficio. El 12 solo llega con el reto final.
pub fn rango(oficio: u32, final_superado: bool) -> u8 {
    if final_superado {
        return 12;
    }
    UMBRALES_RANGO.iter().filter(|&&u| oficio >= u).count() as u8
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_oxido_crece_con_el_retraso() {
        // Caja 3: la llave se repasa cada 7 días.
        assert_eq!(oxido(3, 0), Oxido::Ninguno);
        assert_eq!(oxido(3, 7), Oxido::Leve);
        assert_eq!(oxido(3, 14), Oxido::Medio);
        assert_eq!(oxido(3, 15), Oxido::Fuerte);
    }

    #[test]
    fn las_pistas_nunca_dejan_la_rueda_a_cero() {
        for d in [Dificultad::Aprendiz, Dificultad::Oficial, Dificultad::Maestro] {
            for pista in 0..=3 {
                assert!(botin_tras_pista(d, pista) > 0);
            }
        }
        assert_eq!(botin_tras_pista(Dificultad::Oficial, 1), 75);
    }

    #[test]
    fn rangos_y_prima() {
        assert_eq!(rango(0, false), 1);
        assert_eq!(rango(2800, false), 6); // Ganzúa fina
        assert_eq!(rango(20_000, false), 11);
        assert_eq!(rango(0, true), 12);
        assert_eq!(prima_caja(0), 25);
        assert_eq!(prima_caja(PILOTOS_POR_CAJA), 0);
        assert!(RUEDAS_MIN <= RUEDAS_MAX);
    }
}
```

---

## e) Registro de conflictos resueltos

Cada fila dice qué chocaba, qué opciones había y dónde, qué se decide, por qué y qué hay que
ajustar. Los conflictos que más se notan en pantalla son el compilador (K01), las pistas (K02), la
estructura de paradas (K21), las ruedas por caja (K23), la paleta (K49), los verbos (K55), las
rutas (K27), las insignias (K47), el instalador (K71) y la progresión (K35 a K39).

### e.1 Mundo, personajes y nombres

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K01 | Nombre del compilador personificado | «El Escribano» (dirección §2.6, maquetas, UX) frente a «el Perito» (temario en su versión anterior; lo citan hoja de ruta C01, arte §1.2 y §2.6 P04, maquetas §7.3 y §13, sistemas §1.1, motor 9.3, UX §1.2) | **El Escribano.** «Informe del Perito» pasa a «ficha del Escribano» | La dirección manda en nombres; el temario ya prevé sustituir nombres sin cambiar la mecánica (temario §0) y su texto actual ya usa «Escribano» | Hoja de ruta C01 y D3 (cerrar); arte §1.2, §2.6 (P04 «o el Perito») y §11.1; maquetas §7.3 («Amigo del Perito») y §13; UX §1.2 (columna «Equivale a») |
| K02 | Las pistas del Tuerto | Estetoscopio, rayos X, chuleta y silenciador (dirección §2.6 y §9.4; temario §0 D8 y §4.2 actuales; sistemas §3.9; UX P21) frente a estetoscopio, linterna y ganzúa (temario anterior; arte IC24-IC25) frente a estetoscopio, rayos X y ganzúa con la chuleta como refuerzo (hoja de ruta C05, D5 y §12.9) | **Estetoscopio (1), rayos X (2) y chuleta (3)**, más el **silenciador** como consumible aparte. La **linterna es solo de la inspectora Montero** (pánicos). La ganzúa no es pista | La linterna como pista mezclaría «compilar» con «ejecutar», justo lo que las láminas separan. La chuleta encaja con «el Tuerto vende maneras de mirar» | Hoja de ruta C05, D5, §3.2 (H1a «ganzúa»), §12.9 (cerrar); arte IC24 `rayos-x` e IC25 `chuleta` (quitar las alternativas); maquetas §13 |
| K03 | Escenario del prólogo | Estación del Norte (dirección §2.2) frente a Bar La Ganzúa (temario anterior; arte §1.2) | **Estación del Norte**; la entrevista ocurre en el andén. **La Ganzúa** es el bar de la banda en el Barrio de los Casilleros | La dirección manda en lugares; así no se pierde el bar | Arte §1.2 y §11.2 (fondo F00 sin cambios) |
| K04 | Escenarios propios del temario | Quiosco, casa de empeños, taller del cerrajero, casa de subastas, «El muelle» (temario anterior; hoja de ruta C03; maquetas §13) | Pasan a ser **lugares dentro de las paradas** (tabla c.3) y nombres de las cajas del distrito | Conserva el trabajo del temario sin crear distritos nuevos | Hoja de ruta C03 (cerrar); arte §11.2 |
| K05 | Metáfora de la memoria | «El Almacén» (temario anterior y su apéndice A, `explicacion.texto`; hoja de ruta C07) frente a consigna y mostrador con bandejas (dirección §6.2) | **Consigna** (montículo) y **mostrador con bandejas** (pila). «Almacén» solo como lugar (La Maqueta) | Dirección manda en metáforas | Temario apéndice A («en el almacén») |
| K06 | Llave que pide repaso | «Con polvo» (temario §1.1, §1.5, §6.2, §6.6, §7.2 y su código `con_polvo`) frente a óxido (dirección, sistemas) | **Óxido leve, medio o fuerte** (d.8). «Con polvo» equivale a óxido medio o fuerte | Metáfora del llavero; además separa talla y óxido | Temario §1.1, §1.5, §6.2, §6.3 (función `con_polvo`), §6.6, §7.2 |
| K07 | Quién da el refuerzo tras 2 fallos | Reme (temario §6.6 y §10) frente al Tuerto (sistemas §3.3, §3.9, §4.5, §4.6 e insignia `se_ve_mejor_asi`; UX P09 y evento `RefuerzoTuerto`) frente a «la chuleta» (hoja de ruta C05 y H2) | **Refuerzo de Reme** [canon] | Reme es la mentora durante los retos (dirección §2.6); un regalo del Tuerto choca con su carácter («Aquí no se fía») | Sistemas §3.3, §3.9, §4.5, §4.6 y §6.5 (icono de `se_ve_mejor_asi`: «Lápiz de Reme sobre una lámina»); UX P09 y §9 (evento `RefuerzoReme`); hoja de ruta H2 |
| K08 | Pistas sin dinero | Reme presta (temario §4.2) frente a «el Tuerto te lo apunta» con deuda (UX D2, P21, evento `DeudaTuerto`) frente a comisión sobre la rueda (sistemas §3.9, DS5) | **Comisión sobre el botín de la rueda.** No hay deuda ni préstamo. «Aquí no se fía, colega» solo en el mercado de cosméticos | Nada didáctico puede quedar bloqueado por dinero y no hace falta ninguna deuda | Temario §4.2; UX D2, P21 y §9 (quitar `DeudaTuerto`); dirección §2.7 («Cuarenta monedas») |
| K09 | «Cámara» con dos significados | Cámara opcional de un distrito (sistemas §1.2, §1.3, §3.11; motor §0.1 y §8.1) frente a la cámara del Banco Central (dirección, sistemas §4.3) | La caja opcional se llama **caja blindada** [canon]; «cámara» queda para el Banco | Un nombre por cosa (UX U10) | Sistemas §1.2, §1.3, §3.11 tablas A y D, §6; motor §0.1 y §8.1 |
| K10 | Las dos partes del Archivo Municipal | «Ala de consulta» y «ala de mapas» (sistemas §1.2; motor §0.2) frente a «Ventanillas de consulta» y «Sala de recortes» (hoja de ruta C02) frente a `p06a` y `p06b` «sala de lectura» (arte §1.2 y F06b) | **Sala «Ventanillas de consulta»** (`p06a`, cap. 6) y **«Sala de recortes»** (`p06b`, cap. 7) | «Recorte» nombra el concepto (*slice*: un trozo de algo mayor) y existe en un archivo (recortes de prensa); `p06a/p06b` ya es el identificador del arte | Sistemas §1.2, §4.3, §6.4; motor §0.2 y campo `ala` del esquema (pasa a `sala`); arte F06b; hoja de ruta §3.0.1 |
| K11 | «Rayos X» con dos sentidos | Pista del Tuerto frente a «Ver cómo está hecho (rayos X)» (arquitectura §2.4 y §4.1) | Rayos X solo es la pista; el modo de código se llama **«Ver cómo está hecho»** | Hoja de ruta C23 y UX D12 | Arquitectura §2.4, §4.1 y §4.12 |
| K12 | Pañuelos al empezar | Color libre (dirección §2.6) frente a 6 colores (UX P03) frente a 4 lisos (sistemas DS16) | **4 lisos gratis**: Latón (por defecto), Granate, Azul telégrafo y Cardenillo [canon: colores]; los demás, por rango o en el mercado | La economía del catálogo está hecha con 4 (sistemas §3.11 tabla F) | UX P03 (quitar Marfil y Herrumbre del primer arranque); sistemas §9.6 («Liso verde» pasa a «Latón») |
| K13 | Longitud del alias | 20 (UX P03) frente a 24 (sistemas §9.6) | **1 a 20 caracteres** | Cabe en las placas y casilleros que diseña UX | Sistemas §9.6 |
| K14 | Nombre de la mini-lección | «Briefing del Jefe» (dirección §4.3.3; hoja de ruta P05; maqueta del plano) frente a «El plan del Jefe» (UX D10) | **El plan del Jefe** | Lenguaje llano para quien empieza | Dirección §4.3.3; sistemas (texto); maqueta `plano.html` («Leer el briefing otra vez») |
| K15 | Pantallas de consulta | `/expediente` con logros y repaso y `/archivo` (arquitectura §4.1); «La ficha del ladrón» (temario §7.2); Códex | **Expediente** (Resumen y Diario) y **Cuaderno**; Llavero, Insignias y Repaso con ruta propia | UX §1.2 y §2.2 | Arquitectura §4.1; temario §7.2 |
| K16 | Logros e insignias, estuche y vitrina | «Logros» (encargo de la maqueta), «vitrina» (UX P18) | **Insignias** en el **estuche** | Dirección §4.3.5 y §9.4 | UX P18 (título) |
| K17 | Selector de seguridad | «1 a 3 ganzúas» (temario §1.1 y T01; hoja de ruta H2; ayuda de `ajustes.html`) | **«Lo sé», «Creo que sí», «Lo dudo»**; el icono de ganzúa puede acompañar | Palabras claras para quien empieza (sistemas §1.1) | Temario §1.1 y T01; hoja de ruta H2; `ajustes.html` |
| K18 | «Archivo de láminas» | Sistemas §5.6, §8.5 e insignia `archivo_de_laminas`; UX `/cuaderno/laminas` | **Láminas del Cuaderno**; la insignia pasa a `carpeta_de_laminas` «La carpeta de láminas» [canon] | «Archivo» ya es el Archivo Municipal | Sistemas §5.6, §6.6, §8.5 |
| K19 | Nombre del tipo T11 | «Leer la ficha del Escribano» (temario) frente a «Leer el informe» (UX P08.11; motor `leer_informe`) | **Leer la ficha del Escribano**, id `leer_ficha` | «Informe» viene del Perito | UX P08.11; motor §1.12 (id del tipo) |
| K20 | La palabra «golpe» | Grupo de retos (temario §1.2 y §6.5); «Golpe 0 El equipo» (hoja de ruta P18; sistemas §5.6) | «Golpe» solo para el golpe del siglo, el golpe del día y los botones «Seguir/Empezar el golpe». El grupo de retos es **caja**; el golpe 0 es **«Preparar el taller»** | Un nombre por cosa | Temario §1.2, §1.4, §6.4, §6.5, §6.6; hoja de ruta §3.0.2; sistemas §5.6 |

### e.2 Estructura y volumen

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K21 | Distritos frente a capítulos | Prólogo + 15 distritos + Banco (dirección §2.2) frente a 17 capítulos 0-16 (temario §0 D1); hoja de ruta D4 dejaba la opción de 16 distritos | **Paradas 0 a 15 + ★, 15 pestillos.** La parada 6 tiene dos salas (`p06a`, `p06b`) y un pestillo. Tabla c.1 | Conserva el plano, la puerta T01 y los 15 pestillos; el temario no pierde contenido | Hoja de ruta D4 (cerrar), R33 |
| K22 | Capítulos del Libro de las paradas 0 y 3 | Parada 0 = Libro 1 y 2; parada 3 = 3.3 y 3.4 (dirección §2.2) frente a parada 0 = 1 y 3.4; parada 3 = 3.3 (temario §3.1, motor §0.2) | **Temario**: los comentarios (3.4) van en la parada 0; el juego del cap. 2 se juega en la 0 y se programa en la 4 | Manda el temario en el corte pedagógico (temario §0, nota de coordinación) | Dirección §2.2; sistemas §1.2 |
| K23 | Ruedas por caja | 4 a 6 (sistemas SJ1; motor D1) frente a 6 a 10 (UX U2; «Rueda 3 de 8» en UX §1.2, §2.2, P06, P08, P14, P23 y wireframes móviles) | **4 a 6** | Sesiones cortas para principiantes; la economía y los tiempos están calculados con 4 a 6; la maqueta usa 4 | UX U2, §1.2, §2.2 (títulos), P06, P08, P14, P23, §3.33 y C03 (ejemplos «de 8» pasan a «de 5»); temario §1.2 («6 a 10 cerraduras») |
| K24 | Contador de cajas | «Caja 2 de 3», sin contar la caja del distrito (sistemas §1.3, DS7) frente a «2 de 4 cajas» (dirección §4.3.2; maquetas §3.4 y §4.2) | **«Caja 2 de 4»**: cuenta la caja del distrito; la caja blindada aparte | La caja del distrito es obligatoria para el pestillo: el denominador tiene que decir cuánto falta de verdad | Sistemas §1.3 y DS7 |
| K25 | Número de retos | 555 en la tabla del temario frente a «≈ 575» en su texto (temario §3.1 y §10) frente a «unas 600 variantes» (sistemas §1.2) | **555 retos + 17 cajas del distrito + 6 fases = 578 piezas** (con K97, 557 y 580: d.1) | Es lo que suman las tablas; las ruedas intercaladas explican por qué 555 alcanzan para 298 ranuras | Temario §3.1 (nota) y §10; hoja de ruta §0; sistemas §1.2 |
| K26 | Catálogo e identificadores de pantallas | 22 pantallas con su propia numeración (hoja de ruta §0 y §3.0.2) frente a 32 (UX §3) | **Los identificadores de UX** y cuatro nuevas (P33 a P36), más P08.17 a P08.19. Tabla b.8 | UX manda en pantallas | Hoja de ruta §0, §3.0.2, §3.2, §3.3, §3.4 y criterios A4 y A9 (renumerar) |
| K27 | Rutas | `/ciudad`, `/nivel/[id]`, `/archivo` (arquitectura §4.1); `/plano`, `/distrito/[id]`, `/llavero` (UX D7, §2.2); `/expediente/llavero`, `/mercado`, `/trastienda`, `/golpe-del-dia`, `/practica/[concepto]`, `/contrarreloj`, `/clasico` (sistemas §4.7, DS15); `/expediente/llavero`, `/escritorio`, `/final` (hoja de ruta §3.0.2) | **Tabla b.8**: UX §2.2 más las rutas de modos de sistemas, `/escritorio` de la hoja de ruta y `/banco` para el final | En la web las rutas se ven y se comparten: deben decir lo mismo que la pantalla | Arquitectura §4.1; hoja de ruta §3.0.2 y §12.6; sistemas §4.7 y DS15 |
| K28 | Láminas y guiones | 20 láminas (hoja de ruta) frente a 69 guiones (motor) | **Las dos cifras valen**: una lámina es un tema visual; un guion, su uso con un programa concreto | No es contradicción, sino dos unidades | Ninguno (se aclara aquí) |
| K29 | Ámbito del MVP | Paradas 0-2 (hoja de ruta D6 y §12.4) frente a 0-6 (temario §10; sistemas §13; motor §8.4) | **Paradas 0 a 2**, la opción (a) de U03, que decidiste el 16-12-2026 [usuario U03]. Las paradas 0-6 son la **alfa** (H2) | Es una decisión de calendario, no de diseño | Sistemas §13 (fila «MVP (paradas 0 a 6)» pasa a «Alfa»); motor §8.4 |

### e.3 Mecánicas de la cerradura

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K30 | Qué hace el silenciador y cuánto cuesta | Segundo intento al −50 % que cuenta como acierto con 2 pistas (temario §4.2); 20 monedas y «Volver a intentarlo» sin revelar la respuesta (UX P21 y P09); «un intento extra sin alarma» (dirección §2.6 y §9.4); 30 monedas, absorbe el piloto y la rueda vuelve con otra variante (sistemas §3.10) | **Sistemas**: 30 monedas, hasta 3, se pone antes de probar, evita el piloto, la rueda vuelve con otra variante, fallo normal para el dominio | Un segundo intento con la misma pregunta permite adivinar por descarte (sistemas §3.7) | Temario §4.2 y §6.3 (comentario de `ConPistas`); UX P09 (fila «Fallo con silenciador») y P21; dirección §2.6 y §9.4 |
| K31 | ¿Las pistas eliminan opciones? | Rayos X tacha un distractor y la chuleta deja dos (temario §4.2 y T01, T07, T12; UX P21; motor 9.4) frente a «ninguna pista elimina opciones» (sistemas §3.7 medida 7, DS3) | **Ninguna pista elimina opciones** | Eliminar opciones convierte la pista en una ayuda para adivinar | Temario §4.2 y §4.3 (línea «Pistas» de cada tipo, que pasa a la tabla de sistemas §3.9); UX P21; motor 9.4 |
| K32 | El remate de la chuleta | Remate plegado; desplegarlo es rendirse (temario §4.2, apéndice A) | **No hay remate.** Quien quiere ver la solución usa «No lo sé todavía» | Ya existe una salida honesta sin piloto; dos salidas iguales confunden | Temario §4.2 y apéndice A (`remate`); motor §1.9 |
| K33 | Precio de las pistas | Porcentaje del botín de la rueda (temario, sistemas) frente a monedas fijas (dirección §2.7; UX P21: 10, 20 y 30) | **Porcentaje de la rueda** según la dificultad (d.5), **mostrado también en monedas** | Nunca bloquea; la interfaz enseña la cifra concreta | UX P21 y §9; dirección §2.7 |
| K34 | El «casi» de «¿Compila?» | Acierto con una pista (temario T03; maquetas D2) frente a fallo sin piloto al 60 % (sistemas §3.5) | **Sistemas** | Lo que se evalúa es el porqué; contar como acierto el primer paso premia una apuesta al 50 % | Temario T03; maquetas §11 D2 |
| K35 | Algoritmo de repaso | Leitner de 6 cajas sin ajustes (temario §6.2 y §6.3) frente a Leitner con 3 ajustes (sistemas §4.7, DS2 y apéndice A) | **Sistemas apéndice A** (d.8) | Espaciado real, aprendizaje honesto y «sin perder progreso»; las pruebas del temario siguen pasando | Temario §6.2 y §6.3 (remitir al apéndice A de sistemas); hoja de ruta H2 («se porta la implementación del temario» pasa a «la de sistemas») |
| K36 | Rachas | Racha flexible con comodín (temario §1.1, §6.4, §10) frente a «noches seguidas» como dato (hoja de ruta C19, D17, §12.14; ajuste «Mostrar la racha» de UX §7.1) frente a sin rachas (sistemas DS1; dirección §1.3) | **Sin rachas.** Solo «noches trabajadas», un total que nunca baja | Anti-pilar de la dirección: nada de rachas que culpabilizan. Un dato de días seguidos sigue siendo una racha | Temario §1.1, §6.4 y §10; hoja de ruta C19, D17 (cerrar) y §12.14; UX §7.1 |
| K37 | Modo para expertos | Modo «Leyenda»: sin pistas, botín doble (temario §1.1; UX §7.1) | **Dificultad Maestro**: pistas más caras, botín ×1,5 | No se quita nunca la ayuda didáctica; ×2 desequilibra la economía (sistemas DS4) | Temario §1.1; UX §7.1 |
| K38 | Rango por distrito | Bronce, plata y oro por capítulo (temario §7.1); aprendiz, oficial y maestro (UX P06); metales de las insignias (hoja de ruta C20) | **No hay rango por distrito.** Su papel lo cumple el **pestillo dorado** (todas las llaves del distrito pulidas alguna vez). La rúbrica del Banco Central usa **latón, plata y pan de oro** [canon] | Menos escalas que aprender; los metales ya significan algo | Temario §7.1 y §7.5; UX P06; hoja de ruta C20, §3.5 (v0.6) y NR13; sistemas `trabajo_de_orfebre` («oro» pasa a «pan de oro») |
| K39 | Rangos globales | Propuesta de 4 rangos (UX §9) frente a 12 (sistemas §4.2) | **Los 12 de sistemas** (d.7) | Sistemas manda en progresión | UX §9 |
| K40 | Prueba de acceso y prueba de salida | 6-8 retos con ≥ 85 % y «prueba de salida» de 8 retos (temario §7.1) frente a 8 retos con 7 aciertos (sistemas §4.4) | **Sistemas.** No hay prueba de salida: la caja del distrito es la evaluación final del distrito | Una sola regla, sin exámenes repetidos | Temario §7.1 |
| K41 | Respuesta desconocida en un hueco | Fallo para el repaso (temario T04) frente a intento neutro y el siguiente acierto cuenta como `ConPistas(3)` (motor 9.8) | **Motor 9.8** | Una respuesta que la web no puede compilar puede ser válida; contarla como fallo castiga a quien sabe más | Temario T04 y T06 |
| K42 | Validación del taller | `cargo test` con 60 s y 10 s (temario T13) frente a `rustc` directo hacia `wasm32-wasip1` y wasmtime (arquitectura §5.1) | **Arquitectura.** Límites de d.17, calibrados en S2. Los mensajes dicen el límite real (el «10 segundos» de dirección §9.4 se actualiza) | La seguridad la decide la arquitectura | Temario T13; dirección §9.4 (error «El código tarda demasiado»); hoja de ruta B4 |
| K43 | Fase 6 del proyecto final | Tu programa como subproceso nativo (temario §7.5) frente a módulo WASM con entrada y salida por tuberías (hoja de ruta C10) | **Módulo WASM con tuberías**; la fase 5 recibe solo una carpeta temporal y una variable de entorno fijada por el arnés | Sandbox del taller; se confirma en el spike S10 | Temario §7.5 |
| K44 | Insignia «Sin óxido» | Todas las llaves sin óxido 7 días (dirección §9.4) frente a un instante sin óxido con ≥ 30 llaves (sistemas DS13) | **Sistemas** | Siete días seguidos es una racha encubierta | Dirección §9.4 |
| K45 | Repaso con alarmas | «Calor policial» y «alarma silenciosa» (temario §3.13) | **El repaso nunca tiene alarmas**; esa recompensa es un trofeo | Recordar con poca presión rinde más (sistemas DS6) | Temario §3.13 |
| K46 | Salir a mitad de una caja | «Esta caja empezará de nuevo» (dirección §9.4) frente a se conservan las ruedas (sistemas DS8; UX D4) | **Se conserva todo**: «Esta caja te esperará como la dejaste». Sin confirmación por defecto | Salir no debe costar nada; se guarda tras cada rueda | Dirección §9.4 |

### e.4 Progreso, insignias y partidas

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K47 | Número, nombres y rareza de las insignias | 33 con 3 grupos y «metal = rareza» (maquetas §7); 10 en el MVP y 40 en la 1.0 con nombres propios (hoja de ruta §0, §3.2, §3.3, §3.4, §3.5; arte I01 y §11.4); 12 de ejemplo (dirección §9.4); 118 en 7 categorías con rareza en % estimado (sistemas §6); «unos 40 logros» (motor §8.1) | **118 en la 1.0** (sistemas §6), **12 en el MVP** y **40 en la alfa** (d.11). El jugador ve **el metal**; la rareza en % es solo interna | El catálogo de sistemas es el único con condición exacta y verificado; el usuario pidió logros ricos; sin telemetría no se puede mostrar un porcentaje (con U04 = (b) el motivo se actualiza en d.11 y K112; la decisión no cambia) | Hoja de ruta §0, §3.2-§3.5 (usar los ids de sistemas); arte I01 y §2.7 (pasar de 40 a 118 dibujos centrales, ≤ 3 KB cada uno; revisar la estimación de A2 en la hoja de ruta); maquetas §7.3, `logros.html` y `portada.html` («9 de 33»); motor §8.1 |
| K48 | Nombres de las insignias de distrito | Maqueta (Carné de la banda, Fiel contraste, Oficio aprendido, Cambio de aguja, Ficha en regla, Huésped de honor, Acuse de recibo, A su hora, Cinta en marcha); hoja de ruta (Informe leído, Pesos y medidas, Todavía no, Paso a paso, La báscula no miente...) | **Los de sistemas §6**: Ya eres de la banda, Ojo de tasador, Lo último sin punto y coma, La palanca de freno, Ficha bien rellena, Resguardo en mano, Telegrama devuelto, Hilo de latón, La cinta arranca, etc. | Un solo catálogo con identificadores estables (`logros.toml`) | `logros.html`; maquetas §7.3; hoja de ruta §3.2 y §3.3 |
| K49 | Paleta | Provisional de la arquitectura (sodio y cianotipo, `#141A2E`, `#F4A940`, `#E29BE8` para `&mut`) frente a «Esmalte y pan de oro» (dirección §4.1) | **Esmalte y pan de oro** (d.13) | La propia arquitectura la marca como provisional; la provisional era «negro con un acento neón», un *default* prohibido (UX §8) | Arquitectura §4.7 (tabla y CSS) |
| K50 | Tipografías | Big Shoulders Stencil y Atkinson Hyperlegible Mono (arquitectura §4.7) frente a Besley, Archivo, Recursive y Atkinson Hyperlegible Next (dirección §4.2); «Atkinson Hyperlegible» sin «Next» (UX §7.1 y P22) | **Las de la dirección** | Dirección manda en identidad | Arquitectura §4.7; UX §7.1 y P22 |
| K51 | Atributo del modo de color | `data-tema` (arquitectura §4.7; UX §7.1; maquetas §2.2 y D1) frente a `data-modo` (dirección §4.10; hoja de ruta C14, A8 y §12.7); además `aspecto.tema` para los esmaltes alternativos (sistemas §9.1) | **`data-tema="noche|dia"`** para el modo de color; los esmaltes alternativos usan **`data-esmalte`** y la clave `aspecto.esmalte` [canon] | Arquitectura manda en el mecanismo y las maquetas ya lo implementan; así «tema» no significa dos cosas | Dirección §4.10 (CSS); hoja de ruta C14, A8 y §12.7; sistemas §9.1 y el JSON de ejemplo |
| K52 | Valores de `data-movimiento` | `completo|reducido|ninguno` (arquitectura §4.7; UX §7.1; sistemas §9.3; maquetas §2.2) frente a `completas|reducidas|minimas` (hoja de ruta C14 y §12.7) | **`completo|reducido|ninguno`**; en pantalla se rotulan **Completas, Reducidas, Mínimas** | Cuatro secciones y las maquetas coinciden (maquetas D9) | Hoja de ruta C14 y §12.7 |
| K53 | Tamaño del texto | 90 a 150 % (dirección §4.2.1; maqueta de ajustes); 0,875 a 2,0 (arquitectura §4.7); 90 a 200 % de 10 en 10 (sistemas §9.2); 90 a 200 % en 7 pasos (UX D6) | **90, 100, 110, 125, 150, 175 y 200 %**; `--escala-texto` de 0,9 a 2,0 | WCAG 1.4.4 pide 200 %; siete pasos se manejan mejor con un regulador | Dirección §4.2.1; arquitectura §4.7; sistemas §9.2; `ajustes.html`; maquetas §2.2 |
| K54 | Opciones del modo de color | «Automático, Noche, Día» (dirección §4.3.6; maqueta de ajustes) frente a «Como el sistema, Noche, Día» (UX D11) frente a «Como el sistema, Según la hora, Noche, Día» (sistemas DS14) | **Como el sistema, Según la hora, Noche, Día** | «Automático» puede entenderse como «según la hora»; el usuario pidió modo noche y día, y el horario lo cubre | Dirección §4.3.6; UX §7.1 y P03; `ajustes.html` |
| K55 | Verbos de los botones | «Guardar y volver al plano» (dirección §9.1 y §9.4; sistemas §2.2) frente a «Volver al plano» (UX D5); «Siguiente caja» para el siguiente reto (dirección §9.4) y «Siguiente cerradura» (temario §1.3) frente a «Siguiente rueda» (UX); «Ver por qué» (dirección §9.4; sistemas §3.4) frente a «Ver la lámina paso a paso» (UX §1.2; maquetas §5.3); «Comprobar respuesta» (temario §1.5) frente a «Probar combinación»; «Girar la manivela» en la lámina (dirección §6.4; `lamina-ownership.html`) frente a «Paso adelante» (UX D1); «Montar el silenciador» (sistemas) frente a «Poner el silenciador» (UX); «Escuchar la cerradura» (sistemas) frente a «Usar el estetoscopio» (UX, temario) | **Tabla b.9** | Un verbo por acción y el botón dice lo que hace (dirección §9.2, regla 4) | Dirección §6.4, §9.1, §9.4; temario §1.3 y §1.5; sistemas §2.2, §3.4, §3.9, §3.10; `lamina-ownership.html` (botón «Girar la manivela» y ayuda de teclado); `reto-compila.html` («Volver a intentarlo» tras fallar pasa a «Siguiente rueda»); `portada.html` |
| K56 | Confirmación al salir | Ver K46 | Sin confirmación por defecto; con una combinación elegida y sin probar, se pregunta (UX P27-2) | Salir no pierde nada | Dirección §9.4 |
| K57 | Atajos | `A` repite la animación (temario §1.7; sistemas §9.10) frente a `L` (UX D13); `M` silencia (UX §2.5) frente a `M` abre el mensaje original (sistemas §9.10) | **`L`** para la lámina; **`M`** silencia; **`O`** abre el mensaje original [canon] | Una tecla, una acción en todo el juego | Temario §1.7; sistemas §9.10 |
| K58 | Latido de los pilotos | Alarma de 3 × 333 ms y fallo de 2 × 300 ms (dirección §5.3) frente a 3 × 500 ms (UX D9) | **500 ms por latido** en los dos casos | 333 ms está justo en el límite de 3 destellos por segundo (WCAG 2.3.1); el margen sale gratis | Dirección §5.3 |
| K59 | Duración de la apertura | 2,4 s (arquitectura §4.10, `--dur-boveda: 2400ms`) frente a 2,6 s (dirección §5.2) | **2,6 s**; corta, unos 0,8 s | Dirección manda en movimiento (hoja de ruta C08) | Arquitectura §4.7 y §4.10 |
| K60 | Halo en movimiento «Mínimas» | Sin halo (dirección §5.5) frente a halo fijo (maquetas D5) | **Halo fijo en los tres niveles** | El halo no es movimiento: es la información de qué cambió | Dirección §5.5 |
| K61 | Mensaje original de `rustc` | Plegado (dirección §6.5; sistemas §9.5) frente a desplegado con notas (maquetas D4); interruptor Sí/No (UX §7.1; maqueta de ajustes) frente a 3 valores (sistemas) | **Plegado por defecto, desplegado y anotado en las 10 primeras fichas**; ajuste con 3 valores | Aprender a leer errores es el pilar 4; después, que decida el jugador | UX §7.1; `ajustes.html`; dirección §6.5 |
| K62 | Subtítulos de sonido por defecto | No (UX §7.1) frente a Sí (dirección §4.3.6; sistemas §9.4; maqueta) | **Sí** | Nada solo por sonido; mayoría de fuentes | UX §7.1 |
| K63 | Volúmenes por defecto | 80, 45, 60, 75 (maqueta) frente a 80, 60, 50, 80, 60 (UX y sistemas) | **General 80, música 60, ambiente 50, efectos 80, interfaz 60** | UX y sistemas coinciden | `ajustes.html`; maquetas §8 |
| K64 | Colores para daltonismo | Sí/No (UX §7.1; maqueta) frente a No, Rojo y verde, Azul y amarillo (sistemas §9.7) | **Tres valores**; «Azul y amarillo» solo cuando su paleta esté diseñada y verificada (hasta entonces, Sí/No equivale a «Rojo y verde») | Cubre la tritanopía sin prometer lo que no existe | UX §7.1; `ajustes.html` |
| K65 | Secciones de Ajustes | 9 grupos (sistemas §9); 10 secciones con «Texto y diálogos», «Aprendizaje» y «Controles» (UX P22); 6 (maqueta) | **Aspecto, Lectura, Movimiento, Sonido, Juego, Tu perfil, Accesibilidad, Tus datos, Taller (escritorio) e Información** (d.14) | Sistemas tiene la lista de ajustes más completa; se le añaden Taller y los ajustes de UX que faltaban (lectura fácil, líneas largas, duración de los avisos, consejos) | UX P22 y §7.1; sistemas §9 (añadir lectura fácil, líneas largas, duración de avisos, consejos de Ferro y de lector de pantalla, zoom, autocompletado); `ajustes.html` (mover el alias a Tu perfil; quitar «Alarma general» y «Contrarreloj en el repaso») |
| K66 | Estados del llavero | Cuatro estados en una escala: en bruto, tallada, pulida, oxidada (dirección §4.9; arte U14) frente a talla y óxido separados, con «consolidada» (sistemas §4.7) | **Sistemas**: talla (en bruto, tallada 1-3, pulida, consolidada) y óxido aparte (leve, medio, fuerte) | Una llave pulida también puede oxidarse; una sola escala lo esconde | Dirección §4.9; arte U14 (4 tallas × 3 óxidos + marca «estuvo pulida») |
| K67 | Dónde vive el llavero | Pestaña del expediente en `/expediente/llavero` (sistemas §4.7, §7.2; hoja de ruta C18 y P11) frente a pantalla propia `/llavero` (UX P16) | **`/llavero`**, que además aparece como pestaña del expediente (Resumen, Llavero, Insignias, Diario) | Es la puerta del repaso y de las barras de progreso; con ruta propia se enlaza desde la portada | Sistemas §4.7 y §7.2; hoja de ruta C18 |
| K68 | Carrito y mercado del Tuerto | P21 «Mercado de El Tuerto (pistas)» (UX) frente a «El mercado de El Tuerto» de cosméticos (sistemas §3.10) | **P21 «El carrito del Tuerto»** (pistas, dentro de la rueda) y **P34 «El mercado del Tuerto»** (cosméticos, `/mercado`) | Dos cosas, dos nombres | UX P21 |
| K69 | Metales de las insignias | Pan de oro solo para secretas (dirección §4.9) frente a secretas y las dos del final (sistemas §6.1) | **Sistemas** | Las dos del final son las más raras del juego | Dirección §4.9 |
| K70 | Partidas locales | Hasta 4 perfiles (sistemas §9.8) frente a hasta 6 partidas (UX P02) | **Hasta 6 partidas**; en la interfaz se dicen «partidas», no «perfiles» | La pared de casilleros de UX está diseñada para 6; cada partida pesa ≤ 300 KB | Sistemas §9.8 |

### e.5 Técnica y producción

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K71 | Presupuesto del instalador | ≤ 35 MB con wasmtime (arquitectura §4.11, R9; hoja de ruta R15 y B5) frente a ≈ 27 MB solo de recursos (arte §6.5, AR9, §10.10 y §11.3: subir a 70 MB, audio bajo demanda o audio más ligero) | **≤ 60 MB** con dos sub-presupuestos (d.17) [canon] | Mantiene el juego **sin conexión desde la instalación**, que es la razón del escritorio y del taller local; evita un segundo camino de carga solo para escritorio; 60 MB es una descarga pequeña para un juego, y el riesgo R15 ya era de impacto bajo. Si los recursos crecen, se baja la tasa del audio antes que obligar a descargar | Arquitectura §4.11, §5.1 (regla de wasmi) y R9; hoja de ruta R15 y B5; arte §6.5, AR9, §10.10 y §11.3 |
| K72 | Nombres de los tokens de memoria e icono de `&mut` | `--c-dueno`, `--c-prestamo`, `--c-prestamo-mut` y lápiz (arquitectura §4.7 y §4.8; temario §3.3 anterior) frente a `--mem-*` y llave inglesa con contorno doble (dirección §4.1.5) | **`--mem-dueno`, `--mem-compartido`, `--mem-mutable`, `--mem-movido`**; `&mut` con **llave inglesa y contorno doble** | Dirección manda en tokens (hoja de ruta C16 y C17; motor 9.5) | Arquitectura §4.7 y §4.8 |
| K73 | «Bóveda» en el código | `boveda`, `/nivel/[id]/boveda`, `BovedaAbierta` (arquitectura §4.1 y §4.3); «bóveda» en el texto del motor | **`caja_distrito`** y `CajaDistritoAbierta` en el código; «caja del distrito» en los documentos [canon] | Aún no hay código: el cambio no cuesta nada y quien aprende lee el mismo nombre en la pantalla y en el código | Arquitectura §4.1 y §4.3; motor §0.1, §1.14, §8.1 y §8.3; UX §1.2 |
| K74 | Formato del contenido | `contenido/niveles/05-propiedad/nivel.toml` (arquitectura §3.4 y §4.6); formato TOML del temario (apéndice A) | **`contenido/distritos/05-el-puerto/distrito.toml`** con cajas, ranuras y variantes, y el esquema del motor (motor §1 y 9.1, 9.2) | Motor manda en el formato | Arquitectura §3.4 y §4.6; temario apéndice A (remitir al motor) |
| K75 | Arte: dial, apertura, audio, color y día | Dial de 36 posiciones en sprites, apertura de 48 fotogramas en hojas, MP3, subtítulos en `aria-live`, día con contorno de plano técnico (arquitectura §4.10); vista «Standard» (dirección §7.2); nombres `herrumbre_...` (dirección §7.3) | **Desviaciones 1 a 9 de arte §10**: dial SVG sobre una capa sin dial, 24 fotogramas sueltos, Opus en WebM con AAC de respaldo, subtítulos como banda visual, día con la misma escena y luz de taller, AgX, nombres con *hash*, fondos de 1280 × 720 | Están medidas en este equipo (arte §12) | Arquitectura §4.10; dirección §7.2 y §7.3 |
| K76 | Guardado | `logros: BTreeSet`, caja de repaso por reto, `despachar(accion)` (arquitectura §4.3 y §4.4); una sola clave `partida` (arquitectura §4.5) | **Sistemas DS12 y UX D8**: `logros: BTreeMap` con fecha y lugar, dominio por concepto, `despachar(accion, ahora)`, varias partidas | Las insignias muestran fecha y lugar; el núcleo no debe leer el reloj | Arquitectura §4.3, §4.4 y §4.5 |
| K77 | Fondos y personajes del MVP | F00, F01 y F05 (dirección §7.5; arte §2.9) frente a F00, F01 y F02, con Montero y el Palanca en el MVP (hoja de ruta §12.5) | **F00, F01 y F02**, porque el MVP son las paradas 0 a 2 [usuario U03, decidida el 16-12-2026]; Montero y el Palanca con 2 expresiones | Lo que se construye en H1 manda | Arte §2.9 (F02 pasa a MVP; F05 a la alfa) y §2.6 (P05 y P06 al MVP) |
| K78 | Secciones que «no existen» | La hoja de ruta remite a una «sección de mecánicas» o «de progreso» pendiente (C20, §3.3 H1, R35, NR06, §8.8 puente B); arte remite a la «sección de progreso» (§2.7, §11.4); dirección, a la «sección de mecánicas» (§1.3, §2.6, §10.2) | **Ya existen**: `sistemas-de-juego.md` cubre mecánicas, economía, rangos, progreso e insignias | Se escribieron antes de que llegara sistemas | Hoja de ruta C20, §3.3, R35 (cerrar), NR06 y §8.8; arte §2.7 y §11.4; dirección §1.3, §2.6 y §10.2 |
| K79 | Telemetría y cuentas | «En la cuenta si existe» y telemetría opcional (temario §6.1, §7.3 y §10) frente a sin cuentas ni analítica (arquitectura; hoja de ruta C12) | **Sin cuentas en la v1.** U04 decidida **(b)** el 16-12-2026 [usuario U04]: datos de uso anónimos opcionales, apagados por defecto, sin identificadores persistentes y sin texto libre, enviados a un Worker aparte con una base D1; la partida sigue guardándose solo en el equipo y los datos de uso nunca la restauran ni la sincronizan (plan 6.11.6) | Es una decisión de privacidad del usuario | Temario §6.1 («o en la cuenta si existe»); plan 3.13.1 y 6.11.6 |
| K80 | Diploma final | «Graduado» y «Graduado con código real» (temario §7.5) | El final da el **rango 12** y las insignias `el_golpe_del_siglo` y `la_siguiente_caja` (sistemas §4.2 y §6.2) | Una sola forma de reconocer el final | Temario §7.5 |

### e.6 Qué hay que ajustar, archivo por archivo

Lista de trabajo para la tarea P3 de la Fase P (hoja de ruta §2.2). Cada punto remite a su
conflicto.

| Archivo | Cambios |
|---|---|
| `secciones/direccion-creativa.md` | §2.2: Libro de las paradas 0 y 3 (K22). §2.6 y §2.7: silenciador y precios del Tuerto (K30, K33, K08). §4.2.1: tamaño 90-200 % (K53). §4.3.3: «El plan del Jefe» (K14). §4.3.6: modo de color (K54). §4.9: llavero y metales (K66, K69). §4.10: `data-tema` (K51). §5.3: latidos de 500 ms (K58). §5.5: halo fijo (K60). §6.4 y §9.4: verbos (K55). §6.5: mensaje original (K61). §7.2 y §7.3: arte (K75). §9.1 y §9.4: «Volver al plano», confirmación de salida, «Sin óxido», mensaje del taller (K44, K46, K42, K55). §1.3, §2.6, §10.2: la sección de mecánicas ya existe (K78) |
| `secciones/pedagogia-temario.md` | «Con polvo» por óxido (K06). «1 a 3 ganzúas» por palabras (K17). Modo Leyenda (K37). «Golpe» y «cerradura» como unidad (K20, K23). Copia de §1.3 y §1.5: «Probar combinación», «Siguiente rueda», «Ver la lámina paso a paso» (K55). §1.7: atajo `L` (K57). §4.2 y §4.3: pistas sin eliminar opciones, sin remate, silenciador, sin préstamo de Reme (K30-K33, K08). T03: «casi» (K34). T04: respuesta desconocida (K41). T13: taller (K42). §6.2-§6.4: Leitner de sistemas y sin racha (K35, K36). §6.6: refuerzo de Reme, se mantiene. §7.1: sin rango por capítulo ni prueba de salida (K38, K40). §7.5: fase 6 en WASM, rúbrica y diploma (K43, K38, K80). §3.1 y §10: 557 retos (K25 y K97). §3.13: sin calor policial (K45). §6.1: sin cuentas (K79). Apéndice A: formato del motor, sin «almacén» ni `remate` (K05, K32, K74) |
| `secciones/sistemas-de-juego.md` | «Cámara opcional» por «caja blindada» (K09). «Ala» por «sala» y sus nombres (K10). «Caja 2 de 3» por «Caja 2 de 4» (K24). Refuerzo de Reme (K07). «Escuchar la cerradura» como nombre de nivel pasa a «Estetoscopio»; «Montar» pasa a «Poner» (K55). «Guardar y volver al plano» (K55). §4.7 y §7.2: ruta `/llavero` y 148 conceptos (K67, d.1). §6: `carpeta_de_laminas`, icono de `se_ve_mejor_asi`, «pan de oro» en `trabajo_de_orfebre` (K18, K07, K38). §9: estructura de Ajustes, `aspecto.esmalte`, tamaño en 7 pasos, alias 20, partidas 6, pañuelo Latón (K51, K53, K65, K13, K70, K12). §9.10: atajos `L` y `O` (K57). §13: insignias por hito y «alfa» en vez de «MVP (paradas 0 a 6)» (K29, K47) |
| `secciones/ux-pantallas-y-componentes.md` | U2 y todos los «de 8» por 4-6 (K23). D2, P21 y §9: sin deuda; precios en % y monedas; silenciador de sistemas; sin eliminar opciones; P21 renombrada (K08, K30, K31, K33, K68). P09: refuerzo de Reme y fila del silenciador (K07, K30). P06: sin rango del distrito; «Practicar sin alarma» con el efecto de sistemas §5.3 (K38). P18: estuche (K16). §1.2: columnas «Equivale a» sin «Perito» (K01). §7.1 y P22: secciones de Ajustes, sin Modo leyenda ni racha, subtítulos Sí, daltonismo, mensaje original, Atkinson Next, modo de color con «Según la hora» (K36, K37, K50, K54, K61, K62, K64, K65). P03: 4 pañuelos (K12). §9: rangos de sistemas (K39); eventos sin `DeudaTuerto` y con `RefuerzoReme`. Añadir fichas de P33 a P36 y P08.17 a P08.19 (b.8) |
| `secciones/arquitectura-decision.md` | §2.4, §4.1 y §4.12: «Ver cómo está hecho» sin apodo (K11). §4.1: rutas de b.8 y `caja_distrito` (K27, K73). §4.3-§4.5: guardado de sistemas DS12 y varias partidas (K76). §4.7: paleta, tipografías, `--escala-texto` 0,9-2,0, tokens `--mem-*` (K49, K50, K53, K72). §4.10: arte (K75) y apertura de 2,6 s (K59). §4.11 y R9: instalador de 60 MB (K71). §3.4 y §4.6: carpeta `distritos/` (K74) |
| `secciones/motor-de-retos-y-contenido.md` | §0.1 y §8: «bóveda» por «caja del distrito» y «cámara» por «caja blindada» (K73, K09). §0.2 y §1.4: campo `sala` en vez de `ala` (K10). 9.4: la chuleta no descarta opciones (K31). §1.9: sin `remate` (K32). §1.12: tipo `leer_ficha` (K19). §8.1: 118 insignias (K47). 9.3: el temario ya usa «Escribano» (K01) |
| `secciones/arte-y-audio-produccion.md` | §1.2 y §11.1-§11.2: nombres resueltos (K01-K04). IC24 y IC25 sin alternativas (K02). P04 sin «o el Perito» (K01). U14: tallas y óxidos (K66). I01 y §2.7: 12 en el MVP y 118 en la 1.0 (K47). §2.9: F02 al MVP, F05 a la alfa; F06b «Sala de recortes» (K77, K10). §2.6: Palanca y Montero en el MVP (K77). §6.5, AR9, §10.10 y §11.3: 60 MB (K71) |
| `secciones/hoja-de-ruta.md` | §0: pantallas (32 + 4), insignias (12 / 40 / 118), 580 piezas (K25, K26, K47 y K97). §2.1: cerrar C01-C05, C14, C19, C20 y C23 según el canon; C02 con salas (K10). §3.0.1: nombres de sala. §3.0.2: identificadores y rutas de UX (K26, K27). §3.2-§3.5: pistas sin ganzúa, refuerzo de Reme, seguridad en palabras, insignias con ids de sistemas (K02, K07, K17, K47). B4 y B5: límites del taller y 60 MB (K42, K71). §9: R15 a 60 MB; cerrar R35 (K71, K78). §10: cerrar D3, D4, D5 y D17 (apartado f.2). §12: puntos 6, 7, 9 y 14 según K27, K51, K52, K02 y K36 |
| `secciones/maquetas.md` | §2.2: `--escala-texto` hasta 2,0 (K53). §3.4: menú de la portada (b.9). §5.3: «Siguiente rueda» tras fallar (K55). §6.2: botón «Paso adelante» (K55). §7: catálogo de 118 y nombres de sistemas (K47, K48). §8: valores de ajustes (K53, K54, K61-K65). §11: D2 queda anulada por K34; D7 se ajusta según b.9; el resto (D1, D3 a D6 y D8 a D13) se acepta, D4 en la forma de K61. §13: nombres resueltos (K01, K02) |
| `maquetas/portada.html` | «Repasar llaves» pasa a «Repasar ahora» con «3 llaves piden repaso. Unos 4 minutos.»; «9 de 33» pasa a «9 de 116»; «Empezar una partida nueva» pasa a «Cambiar de partida» (lleva a P02) Además (revisión 1.1): menú agrupado en «Esta noche» y «Tu banda», con un pie, y el dial siguiendo solo a esos dos bloques (plan maestro 4.4.1); selector de modo con texto; captura también a 390 px. |
| `maquetas/plano.html` | «Leer el briefing otra vez» pasa a «Leer el plan del Jefe» Además (revisión 1.1): «Liberar: oxidada» mezcla talla y óxido (K66): la ficha dice la talla y el óxido va aparte. |
| `maquetas/reto-compila.html` | Tras fallar, «Volver a intentarlo» pasa a «Siguiente rueda» con la línea «Esta rueda volverá después de la rueda 4 con otro código»; puntuación del dial de dos sectores según K34 Además (revisión 1.1): «Si te atascas, el Tuerto vende rayos X» pasa a «Los pasos 5 y 6 de la lámina se abren al responder. Si te atascas, pide rayos X al Tuerto.» (las pistas no se compran, K08 y K33); «Ruedas alineadas: 1 de 4» en una caja fuerte pasa a «1 de 5»; «Ha saltado la alarma» con un solo piloto pasa a «Alarmas: 1 de 3»; colores del código sin azul, naranja, latón ni rojo (K87). |
| `maquetas/lamina-ownership.html` | Botón «Girar la manivela» pasa a «Paso adelante» (también en la ayuda de teclado) Además (revisión 1.1): «Volver al principio» pasa a «Al principio»; colores del código de K87 (en `fn guardar(maletin: String)`, `String` ya no sale del azul del pase de visita). |
| `maquetas/logros.html` | Catálogo, nombres y recuento de sistemas §6; resumen por metal sin «común» ni «la más rara» (el metal dice su papel: primeros pasos, distritos, maestría, secretas y final) Además (revisión 1.1): marca de forma en el aro de cada metal (K104); encabezados con nombres del mundo («Del golpe», «De oficio»...); la rareza de la ficha como una línea de texto con el icono del metal, no como pastillas. |
| `maquetas/ajustes.html` | Modo de color con 4 valores; tamaño de 90 a 200 % en 7 pasos; volúmenes 80, 60, 50, 80 y regulador de interfaz 60; «Marcar mi seguridad» pasa a «Preguntar mi seguridad» (Sí) y su ayuda sin ganzúas; quitar «Alarma general en la caja del distrito» (pasa a Sonido, «Alarma de la caja del distrito») y «Contrarreloj en el repaso» (pasa a «Mostrar el contrarreloj»); el alias pasa a Tu perfil; «Letra de lectura» pasa a «Fuente»; `data-tema` se mantiene |


### e.7 Conflictos resueltos en la revisión 1.1 (16-12-2026)

Los encontraron cuatro revisiones del plan maestro (pedagogía de Rust, interfaz y peticiones del
usuario, técnica y coherencia). Cada fila remite al apartado del plan maestro que ya los aplica. Dos
quedaron **abiertos** (K97 y K103) hasta la tarea FP12 de la Fase P: los cerraste el 18-12-2026
[usuario FP12] y sus filas dicen ya la decisión (e.9).

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K81 | En la web nadie escribe nunca un programa entero | Solo huecos, zonas, ordenar y predecir (plan 1.6.6, 2.4.1) | **«Escribir con red»**: T13 en la web en las paradas 0 a 4 (cuerpo de `main` de hasta 8 líneas, comparado por fichas del *lexer* con programas aceptados que compila la CI); `J00` a `J04` terminan tecleando sus líneas clave; criterio A16 de producción en el MVP | Reconocer código no es producirlo (transferencia) | Temario T13; motor §1.12; plan 2.4, 6.6.8, 7.4.4 |
| K82 | Retos de varios archivos y dependencias | Un solo `src/main.rs` con `rustc` (motor §3) frente a módulos en archivos, `rand`, `lib.rs` y binario (temario cap. 10 y §7.5) | `[[archivo]]` en los retos; la CI escribe todos los archivos; el taller acepta varios y su prefiltro admite `mod x;` si `x.rs` es suyo; `rand` se cita con el mensaje real de `rustc` sin Cargo; biblioteca y binario en dos invocaciones; las etapas con `rand` usan un módulo `azar`; el prefiltro rechaza las macros de compilación, no la ruta `std::env` | Lo que no se puede verificar no se puede enseñar | Motor §1 y §5; arquitectura §5; plan 2.7.10, 6.6.6, 6.10 |
| K83 | `Copy` asociado a «pequeño» | «Los tipos pequeños se duplican» (b.6) | `Copy` = tipos que Rust duplica porque copiarlos es seguro; **no depende del tamaño**; un `struct` propio solo con números se mueve salvo `#[derive(Clone, Copy)]` | `struct Caja { botin: u32, intentos: u32 }` da E0382 [verificado] | b.6; temario caps. 1, 5, 8 y 13 |
| K84 | `clone()` como «duplicado» de la llave | «Encargar un duplicado», icono de llave con reloj (b.6; arte IC08) | **«Encargar una taquilla gemela»**: otra taquilla con su propia llave; IC08 con dos taquillas y un relojito, sin llave | La llave es el dueño: duplicarla sugeriría dos dueños | b.6, b.10; dirección §9.3; arte IC08 |
| K85 | «Alarma general» para dos cosas | Tercer piloto (b.3, d.3) y metáfora de `panic!` (b.6) | La metáfora del pánico es **la inspectora y su linterna**; «alarma general» solo es el tercer piloto | Un nombre por cosa; fallar en el juego no es un pánico | b.6, b.10; dirección §9.3 |
| K86 | Adivinar compensa para la llave | «No lo sé» cuenta como fallo (d.4, d.8) | «No lo sé» es **mejor que un fallo**: no sube, desde la caja 3 baja una, repaso mañana; en los retos de elegir N1 y N2, limpio solo con «Lo sé» o «Creo que sí» y el porqué bien | La salida honesta no puede quedar dominada en la métrica que importa | d.4, d.8; sistemas §3 y §4.7 |
| K87 | El resaltado de código usa colores con significado | Tipos azules (= `&`), números naranja (≈ `&mut`), macros latón, palabras clave rosadas (≈ error) | Código sobrio: todo en `texto` con peso, cursiva y fuente; solo los comentarios llevan un gris de lápiz propio, comprobado por distancia de color en la CI | «El mismo color significa lo mismo» (arquitectura §4.7) | d.13; dirección §4.1; plan 5.3.6 y 6.5.8 |
| K88 | Semánticos de daltonismo iguales a los estados de memoria | Éxito = `--mem-compartido`, error = `--mem-mutable` | Éxito en marfil o tinta con ✓; error naranja solo fuera de las láminas; información en marfil o tinta | Quien usa ese modo es quien más necesita distinguirlos | d.13; plan 4.14.4 y 5.3.9 |
| K89 | Fechas sin el colchón que se decía | «Las fechas ya incluyen un 20 %» (hoja de ruta §1.4) | Las fechas de d.18 son **optimistas, sin colchón**; el plan publica P50 y P80; U07 se decide al cerrar H2; con 20 h por semana, diciembre de 2028 es la fecha de la 1.0 esencial y la completa llega en 2029 | Las horas por hito no caben en sus ventanas | d.18; f.1 (U07); hoja de ruta §1 |
| K90 | Fechas de U08, U09, U10, U13 y U16 | «Al empezar H1 (marzo de 2027)» (f.1, f.3) frente al arte del MVP desde el 15-02-2027 (plan 7.12.2) | **15-02-2027** | El arte y el audio del MVP empiezan ese día | f.1, f.3 |
| K91 | Identificadores repetidos entre familias | U03, T01, P01, C05, R5... con dos o tres significados | Prefijos de a.3 | Los agentes trabajan por identificador | a.3; todas las secciones (FP3) |
| K92 | El Banco como parada 16, cajas de sala y nombre de las cajas | `parada` 0 a 16 (motor); una sola `[caja_del_distrito]`; `nombre` frente a «Caja fuerte 2» | El Banco es `parada = "banco"` (`Parada::Banco`); `[[cajas_de_sala]]` para `J06`; la placa dice «Caja fuerte 2 de 4: La aduana del muelle» | El 16 es de la temporada 2 (c.5) | c.1; motor §1.3 |
| K93 | Insignia con una palabra retirada | «Un informe, no una nota» (sistemas §6) con «informe» prohibido (K19) | Nombre visible **«Una ficha, no una nota»**, mismo id | Coherencia con b.10 | b.10; sistemas §6 |
| K94 | Ajustes de presentación: ¿de la partida o del equipo? | «Por partida» (d.14) frente a «del equipo» (sistemas §9.13) | **Por partida**, con un bloque `equipo` para P02 y P03 y un campo `activa` en `rc.ajustes.v1` | Arranque sin destello con varias partidas | d.14; sistemas §9 |
| K95 | Minutos del repaso | «3 llaves, unos 6 minutos» frente a la regla de 70 s | Fórmula de d.12: «3 llaves... Unos 4 minutos.» | Los textos de muestra salen de la fórmula | d.12; e.6 |
| K96 | Retos sin guion de lámina | 69 guiones para 555 retos sin regla de respaldo | Sin `guion`, el guion canónico del concepto (sin sincronía, sello «Simplificado»); guion propio obligatorio en N2 y N3 de las paradas 5, 6 y 13 | La lámina se promete en casi todos los retos | d.1; motor §1 y §4 |
| K97 | **Cerrado el 18-12-2026.** Variantes por ranura en el MVP | Regla de 2 variantes (d.1) frente a 15 + 24 + 24 retos (c.2) | **73 retos en el MVP (17 + 28 + 28)**, sin excepciones: 2 retos nuevos en el prólogo y 8 que se adelantan de H2 a H1; el banco pasa a 557 retos y las piezas a 580 [usuario FP12] | Con una sola variante, la rueda fallada vuelve con la misma pregunta y se acierta descartando; la CI y el criterio A2 ya no se contradicen | c.2; d.1; plan 7.4.3 y 7.4.4 |
| K98 | ¿Las primeras cajas del distrito se escriben en escritorio? | «Escribir desde cero» `J00` (temario) frente a taller desde la parada 3 (d.10) | `J00` a `J02` siempre de montaje; desde `J03`, escritura en escritorio solo con el taller preparado | Nadie debe instalar Rust en el prólogo | b.3; d.2; motor §1.3 |
| K99 | Presupuesto de la primera pantalla | Partes que suman más que el total (d.17); memoria total menor que sus partes | Primera pantalla = primera rueda del prólogo, ≤ 490 KB repartidos; memoria total ≤ 250 MB | Las cifras tienen que sumar | d.17; arquitectura §4.11 |
| K100 | El MVP no prueba el juego | Sin mercado ni trastienda; A11 sin «ganas de volver»; SUS 75 frente a 68 | Mercado mínimo y estantería mínima de trofeos en H1 (antes «vitrina», K125); «ganas de volver» como criterio; SUS 68 en R1 y 75 desde R3; 21 efectos. Desde la revisión 1.5, sin probadores [usuario FP9]: SUS 68 en tu sesión de H1 y 75 desde la de la v0.6, y «ganas de volver» medido contigo y, tras publicar, con los datos de uso (e.11) | «Un buen juego» también se mide | Hoja de ruta §3.3; sistemas §11 |
| K101 | Confirmaciones contradictorias | «No se puede deshacer» frente a 30 días; tres textos para salir sin probar | P27-1 promete los 30 días; «No se puede deshacer» solo al vaciar las borradas; P27-2 es el único texto de salida (la pausa avisa en línea) | Prometer cosas distintas rompe la confianza | UX P27; dirección §9 |
| K102 | Títulos e insignias en masculino genérico | «Amigo del Escribano», «Estabas seguro»... | Forma neutra para todo lo que nombra a quien juega; renombres de plan 3.10.4 | El trato por defecto es neutro | Sistemas §6; UX P03 |
| K103 | **Cerrado el 18-12-2026.** ¿La taquilla cuenta en el prólogo? | Maqueta «3 de 3» frente a taquilla, dos huchas y `J00` | **Cuenta: es la caja 1 de las 4 del prólogo** [usuario FP12]; la placa dice «Caja 1 de 4: La taquilla de la estación» (d.2) [usuario FP13]; `primer_clac` se gana en la taquilla, con la frase «Todos empezamos por la taquilla de la estación» | Una sola regla de contador en todo el juego (K24), sin casos especiales en el núcleo | c.2; d.2; UX P05 y P08; plan 1.10, 1.14.8 y 3.10.5; maqueta del plano |
| K104 | El metal de una insignia solo se ve por el color | Latón y pan de oro casi iguales | Marca de forma en el aro (liso, un filete, moleteado, doble filete con estrella) | El color nunca va solo | d.11; dirección §4.9 |
| K105 | Dos mecanismos para `tokens.css` | `light-dark()` (UX, dirección) frente a bloques por `data-tema` (arquitectura) | `light-dark()` con `color-scheme` forzado por `data-tema`; variantes en bloques aparte | «Como el sistema» funciona antes del JavaScript | d.13; arquitectura §4.7 |
| K106 | Forma del aviso | Rombo ámbar (UX C08, sistemas) frente a triángulo (dirección) | Aviso = triángulo con !; «Compilando» = piloto ocupado con reloj; el rombo, solo para las insignias secretas | La forma sustituye al color y tiene que ser una | d.13; UX C08 |
| K107 | Pantallas y encabezados sin nombre propio | Resumen del repaso sin id; encabezados del estuche con la clasificación interna | P17.1 `/repaso/resumen`; encabezados «Del golpe», «De oficio», «De maestría», «De aguante», «De calle», «De mirón», «Secretos», «De colección» | Voz del mundo en pantalla | b.8; UX P18 |

### e.8 Revisión 1.2 (16-12-2026): tus decisiones aplicadas y conflictos nuevos

El 16-12-2026 tomaste las seis decisiones de la Fase P y aceptaste sin cambios las diez que el
canon ya había tomado (f.2); las respuestas están en [`decisiones.md`](decisiones.md). U01, U02,
U03 y U06 coinciden con la recomendación y no cambian el diseño. U04 y U05 eligen otra opción: la
versión 1.2 las incorpora con su diseño completo en el plan maestro (6.11.5, 6.11.6 y 4.11.8) y
dice lo que cuestan. Dos cosas no cambian: **la partida sigue guardándose solo en el equipo** y
**sigue sin haber cuentas** (K79).

| Decisión | Lo que elegiste | Qué cambia en este canon | Qué cambia en el plan maestro | Lo que cuesta |
|---|---|---|---|---|
| U01 Licencia | (a), la recomendada: código «MIT o Apache-2.0» y contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código | f.1 | 7.12.3; la aplica la tarea FP5 | Nada nuevo |
| U02 Horas por semana | 20 h, la cifra de referencia | f.1 y d.18 | 7.2.4: el escenario de referencia sigue siendo el de 20 h | Nada nuevo: las fechas P50 y P80 solo cambian por U04 y U05 (d.18) |
| U03 Alcance del MVP | (a), la recomendada: paradas 0 a 2 | f.1, c.2, K29 y K77 | Ninguno: el plan ya usaba ese alcance | Nada nuevo |
| U04 Datos de uso | (b): datos de uso anónimos opcionales, con un Worker y una base de datos | a.2, a.3, a.5, b.4, b.8 (P37, P38 y la ruta `/datos/`), b.9, b.10, b.11, d.11, d.14, d.17, d.18, K47 (nota), K79, K110 a K113 y f.1 | Diseño completo en 6.11.6 (principios, catálogo de hechos, arquitectura, privacidad y ley, mantenimiento y coste) y pantallas en 4.11.8 (la pregunta, P37 y P38); además, entre otros, 2.10.3, 3.12.11, 6.11.1, 6.13 (S12), 7.3 (FP15), 7.4.4 (A17 y A18), 7.4.5 (B13), 7.5 (NR16, WE06, AP26, XT07, CI07, ES07 y WE07), 7.10 (R56 a R62) y 7.11 | ≈ 12-24 JP de agentes y ≈ 70-115 h tuyas hasta la 1.0 [cálculo]; 0 € de infraestructura en el plan gratuito de Cloudflare hasta unas 100 sesiones con datos al día sostenidas [cálculo]; una política de privacidad revisada antes del 30-04-2027 (DO07, con la autoridad peruana [usuario FP15]), quizá con una consulta legal de pago y un representante en la UE de pago (RGPD, art. 27) [sin verificar]; leer un informe de 15-20 minutos cada semana [estimación] |
| U05 Dónde se publica el MVP | (c): el dominio principal, `revientacajas.joseardiles.online`, ya en H1 | a.2, a.3, a.5, b.7, b.8 (P24), b.9, b.10, b.11, d.18, K108, K109 y f.1 | Paso a paso en 6.11.5 (fases 0 a 4, con su vuelta atrás); además, entre otros, 1.1.4, 4.4.1 (placa «Versión temprana 0.1»), 4.5.1 y 4.5.2 («Sin servicio todavía»), 4.8.2, 4.11.3, 6.11.1, 6.11.2, 6.11.4, 7.3 (FP14), 7.4.3 a 7.4.5 (A12; B7 retirado), 7.5 (WE02, WE03 retirado, WE04, WE05 y AP25), 7.8.8 y 7.10 (R51 a R55) | ≈ 6-12 h tuyas antes del MVP y +2 a +5 JP [estimación]; Cloudflare Access no se usa, así que no hay que registrar ningún método de pago [usuario FP14]; quien jugaba al juego de terminal en el dominio principal pierde esa dirección unos cinco meses antes de lo previsto (R52) y el MVP se ve en abierto con 3 de las 16 paradas (R51) |
| U06 Cómo se fusionan los cambios | *Squash*, la recomendada | f.1 | 7.12.3; la aplica la tarea FP6 | Nada nuevo |
| Canon f.2 | Las diez, aceptadas sin cambios | f.2 y f.3 | 7.12.4 | Nada nuevo |

**Efecto en las fechas** [cálculo, con el método del plan 7.2.4]: las fechas objetivo de d.18 no se
mueven. El MVP pasa de P50 finales de mayo y P80 finales de junio de 2027 a P50 mediados de junio y
P80 mediados de julio de 2027 con U04 y U05; con la regla «U04 no retrasa el MVP» (plan 7.4.4) solo
cuenta U05: P50 finales de mayo o primeros días de junio y P80 finales de junio o primeros días de
julio. La 1.0 completa pasa a P50 finales de mayo y P80 principios de noviembre de 2029 (U05 la
mueve de 0 a 3 días, menos de lo que se ve al redondear por meses).

**Revisión de la 1.2 (17-12-2026).** Una revisión del diseño de U04 y U05 corrigió, sin cambiar
ninguna decisión: «anónimos» sale de los textos que ve el jugador, porque los datos llevan un
número de sesión y son seudónimos (K110, b.10, b.11 y d.14); la edad mínima pasa de 14 a 16 años,
con la casilla «Tengo 16 años o más» sin marcar (b.11) [usuario FP15]; «Borrar también lo enviado»
entra en los verbos (b.9); y la regla «U04 no retrasa el MVP» queda con una sola redacción (d.18 y
f.1). El detalle, en el registro de cambios del plan maestro.

**Conflictos nuevos.** Cada fila remite al apartado del plan maestro que la aplica en la versión 1.2.

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K108 | Nombre en pantalla de una versión anterior a la 1.0 | «Beta» o «alfa» (en el plan son nombres de hitos: H2 es la alfa) frente a «Versión temprana 0.N» (diseño de U05) | **«Versión temprana» con su número**: placa «Versión temprana 0.1» en la portada y apartado «Esta versión» al principio de Créditos (`/creditos#esta-version`), hasta la 1.0 y sin fechas [usuario U05] | Con U05 = (c) el MVP es público en el dominio principal: tiene que decir lo que es con palabras que entiende quien empieza, sin chocar con los nombres de los hitos | b.8, b.10, b.11; plan 4.4.1 y 4.11.3 |
| K109 | Paradas que no existen en la versión publicada | «Se abre al terminar…» (plan 7.4.4), que en H1 promete algo falso al terminar el Mercado, frente a un estado propio | **«Sin servicio todavía»** en P05 y P06, derivado de `publicado = false`: contorno discontinuo y una tablilla con una raya; solo la primera lleva texto visible y las demás lo dicen al lector de pantalla. P15 de la última parada publicada: «Aquí termina la primera noche…» y [Volver al plano]. El Banco Central conserva «Se abre con los 15 pestillos» [usuario U05] | Lo que dice el juego tiene que ser verdad; la forma, no el color, distingue el estado | b.10, b.11; plan 4.5.1, 4.5.2, 4.8.2 y 7.4.4 |
| K110 | Nombre del ajuste de los datos de uso y texto de Privacidad | «Enviar datos de uso anónimos» (plan 3.12.11; d.14) y «Sin cuentas, sin analítica. Tu partida se guarda en este dispositivo.» (plan 3.12.11, Información) frente al botón «Compartir datos de uso» (diseño de U04; «Enviar» está prohibido en los botones, b.9) | Ajuste **«Compartir datos de uso»** (`datos.compartir_uso`, por partida, **No** por defecto) y botón **«Compartir datos de uso»**. Información, Privacidad: «Sin cuentas. Tu partida se guarda solo en este equipo. Los datos de uso solo se comparten si tú lo eliges (ahora: No).», con el enlace «Leer la política de privacidad». **Ningún texto del juego dice «anónimos»**: donde ayuda, «sin tu nombre» (revisión de la 1.2, 17-12-2026) [usuario U04] | El ajuste y el botón dicen lo mismo; «sin analítica» dejaría de ser verdad; «equipo», como P01 a P03 (un nombre por cosa); y cada fila lleva un número de sesión al azar, así que los datos son seudónimos: prometer «anónimos» haría que el consentimiento no fuera plenamente informado | b.9, b.10, b.11, d.14; plan 3.12.11, 4.11.1, 4.11.8 y 6.11.6 |
| K111 | Nombre del registro local de las rondas | «Exportar registro de prueba» (plan 3.12.11 y 3.14) frente a «diario de sesión» (plan 7.4.4 y 7.6.8; paquete AP08) | **«Diario de sesión»** y el botón **«Exportar diario de sesión»**. Sigue existiendo con U04 = (b): cubre las rondas, a quien no comparte y lo que los datos de uso no llevan (lo tecleado, la accesibilidad, unir el juego con la persona). Desde la revisión 1.5, las rondas son tus sesiones de prueba [usuario FP9] (e.11) | Un nombre por cosa; los hechos son una proyección reducida del diario y las dos fuentes se miden con la misma biblioteca (*crate* `datos-uso`) | b.9, b.11, d.14; plan 3.12.11, 3.14 y 7.6.8 |
| K112 | Porcentaje de jugadores en las insignias cuando hay datos de uso | K47 y d.11 lo descartaban porque «sin servidor ni telemetría no hay datos»; con U04 = (b) habría datos | **Sigue sin mostrarse ningún porcentaje**: el jugador ve el metal. Los datos de uso (hecho `H12 insignia`) solo calibran la rareza interna del catálogo | El juego no te compara con otras personas (d.12; plan 2.10.2) y los datos de uso, que solo comparte quien quiere, no representan a todos (riesgo R61) | b.4, d.11; plan 3.10.1, 4.9.3 y 5.6.4 |
| K113 | El prefijo H en hechos y en hitos | Hechos de los datos de uso `H01` a `H17` (diseño de U04, plan 6.11.6) frente a los hitos `H-P`, `H0`, `H1a` y `H1` a `H6` | Los hechos llevan **siempre dos cifras** y, en la prosa, su nombre (`H04 rueda`); los hitos, una cifra o una letra | El mismo criterio que separa los riesgos (`R01`) de las rondas (`R0`) (K91) | a.3, b.11; plan 6.11.6 |

### e.9 Revisión 1.3 (18-12-2026): FP12 y FP13

El 18-12-2026 tomaste las seis decisiones de las tareas FP12 y FP13 de la Fase P, las seis con la
opción recomendada (el detalle de cada opción, en [`propuestas-fase-p.md`](propuestas-fase-p.md);
las respuestas, en [`decisiones.md`](decisiones.md)). Las fechas no se mueven.

| Decisión | Lo que elegiste | Qué cambia en este canon | Qué cambia en el plan maestro |
|---|---|---|---|
| K97 Retos del MVP | 73 retos (17 + 28 + 28) [usuario FP12] | c.2, d.1 (557 retos y 580 piezas), K25 (nota), K97, f.1 (U07) y f.2 | Resumen ejecutivo, 2.6, 7.4.1, 7.4.3 (criterio 4 de H1a: 17), 7.4.4 (A2: 73), 7.4.5, 7.5 (CO02), 7.13, R49 y las cifras de 557 retos y 580 piezas en todo el plan |
| K103 La taquilla | Cuenta: el prólogo tiene 4 cajas [usuario FP12] | c.2, d.2 y K103 | 1.9.2, 1.10, 1.14.8 y 3.10.5 (`primer_clac`: «Todos empezamos por la taquilla de la estación»), 1.15, 3.2.2, 3.3.8, 4.3.1 y 7.13 |
| Regla 1 Llaves `C00.1` a `C00.9` | Aprobada tal cual, con las precisiones a, b y c [usuario FP13] | Ninguno: las 148 llaves no cambian | 2.6 y 2.13 |
| Regla 2 Placa del prólogo | El formato de todo el juego [usuario FP13] | d.2 | 4.5.1 y 4.6.1 |
| Regla 3 Silenciador | Se gasta al probar, acierte o falle [usuario FP13] | b.5 y d.5 | 1.14.10, 2.4.2, 2.13, 3.4.1, 3.4.6, 4.6.1, 4.6.2, 4.6.6, 6.7.7 y glosario |
| Regla 4 Parada «Convalidada» | Disco sin rellenar, sus cajas reales y un sello propio [usuario FP13] | c.4 | 1.10.3, 1.15, 4.5.1 (P05) y 4.5.2 (P06: «Empezar la caja del distrito») |

**Precisiones de la regla 1** [usuario FP13] (plan maestro 2.6): R00.2 va en la segunda hucha; el
agente de temario elige para C00.8 entre un reto con `panic!` y «clasificar situaciones» (tarea
pendiente); C00.2 es concepto secundario de C00.3, y un acierto sube también las llaves secundarias
del reto. Objetivo de C00.7: «Señala dónde falta un `;` en una ficha real».

**Aviso que queda** [sin verificar]: si `J01` o `J02` usan un reto del banco, como `J00` usa R00.6,
esa parada necesitaría 29 retos. Se confirma al repartir los retos (plan maestro CO10 y R49).

### e.10 Revisión 1.4 (18-12-2026)

Al ajustar las secciones al canon 1.3 aparecieron contradicciones en el propio canon y entre
documentos. Esta revisión arregla las que tienen una sola respuesta razonable (K114 a K128, más lo
que faltaba de K95). Las cinco que pedían una decisión tuya (K129 a K133) las tomaste el mismo
18-12-2026, todas con la opción A, la recomendada [usuario rev. 1.4]. Ninguna cambia una decisión
anterior ni las fechas.

**Arreglos.** Cada fila dice dónde se aplicó.

| # | Conflicto | Opciones (dónde) | Decisión | Motivo | Ajustar en |
|---|---|---|---|---|---|
| K95 | **Aplicado del todo.** El llavero de escritorio aún decía «3 piden repaso: unos 6 minutos» | Plan 4.9.1 frente a la fórmula de d.12 | «unos 4 minutos» (3 ruedas × 70 s, redondeado hacia arriba) | Los textos de muestra salen de la fórmula | Plan 4.9.1 (hecho) |
| K114 | `J02` pedía predecir `250u8 + 10` en depuración y en `--release` | Temario §3.6 (`J02`, tabla de errores y lámina L02), sistemas §5.4 (rareza del Escribano), motor §3.3 y hoja de ruta §3.3 frente al plan 2.2.8 y 6.8.3 | Se usa el programa de R02.9: `let mut cerrojos: u8 = 250;` y `cerrojos += 10;`. En depuración se detiene con `attempt to add with overflow`; con `-O` imprime `4`. `250u8 + 10` escrito tal cual no compila, ni con `-O`, por el aviso que deniega `arithmetic_overflow` | Con los dos valores escritos, el Escribano hace la cuenta y no deja compilar: la pregunta no tenía la respuesta que esperaba el reto [verificado con `rustc` 1.100 el 18-12-2026] | Temario §3.6 y §9.1; sistemas §5.4; motor §3.3; hoja de ruta §3.3 (hecho) |
| K115 | La carpeta del Banco Central | `16-banco-central` (motor §0.2) frente a `parada = "banco"` (K92) y la expresión regular de dos cifras (motor §1.2) | Carpeta **`banco-central`**, sin número; la expresión del `id` de distrito pasa a `^([0-9]{2}-[a-z0-9-]+\|banco-central)$` (con `[0-9]` y no `\d` desde la 1.6, e.12) | El 16 es de la temporada 2 (c.5): la carpeta no puede ocuparlo | c.1; motor §0.2, §1.2 y §10; plan 6.6.2 (hecho) |
| K116 | Prefijo de las plantillas | `P05.1`, `P08.17` (motor §1.2 y §1.18; plan 6.6.1 y 6.6.2) frente a las pantallas `P05` y `P08.17` | **`PL05.1`**, con variantes `PL05.1~1` | Un código, un significado (K91) | a.3; motor §1.2, §1.18 y §8; plan 6.6.1 y 6.6.2 (hecho) |
| K117 | Criterios numerados con `C` | Criterios de la arquitectura `C1` a `C10` (arquitectura §1.1; plan 6.2.1 a 6.2.3) y comunes a cada entrega `C1` a `C8` (hoja de ruta §3.5; plan 7.4.6) frente a los conceptos `C10` | **`CA1` a `CA10`** (arquitectura) y **`CE1` a `CE8`** (entregas) | Ídem | a.3; arquitectura §1.1 a §1.3; hoja de ruta §3.5; plan 6.2, 7.4.6, 7.12 y «Lo que tienes que decidir ya» (hecho) |
| K118 | Recorridos de extremo a extremo | `R1` a `R24` (plan 7.6.4; hoja de ruta §5.4) frente a las rondas `R0` a `R4` y los riesgos `R10` a `R24` | **`E2E-01` a `E2E-24`**, siempre con dos cifras | «Recorrido R15» y «riesgo R15» eran cosas distintas en la misma tabla | a.3; hoja de ruta (nota de cabecera, §5.4 y §9); plan 6.11.6, 7.4.4, 7.6.4, 7.6.5, 7.7.5, 7.10 y registro de cambios (hecho) |
| K119 | Listas internas de sistemas sin prefijo propio | Resumen `S1` a `S15` (choca con los *spikes*), desviaciones `D1` a `D16` y fases de prueba `P0` a `P3` y `PA` (sistemas §0, §11.3 y §12) | **`SJ1` a `SJ15`**, **`DS1` a `DS16`** y **`PJ0` a `PJ3`** y **`PJA`**; las citas «sistemas D15» del canon pasan a «sistemas DS15» | Ídem | a.3, b.3, b.8, d.17 y el registro e.1 a e.6; sistemas §0, §11.3 y §12; arquitectura §4.2 y §4.3; plan 6.5.2 y glosario (hecho) |
| K120 | T13 en la web | Plan 6.6.7: «Web: No» frente a K81 y al resto del plan (2.4, 4.6, 6.6.6) | **Sí, solo «con red», en las paradas 0 a 4** | K81 ya lo decidía; la tabla se quedó atrás | Plan 6.6.7 (hecho) |
| K121 | El campo `refuerzo` del formato de los retos | Motor §1.10 y plan 6.6.6: frase al acertar, frente al **refuerzo de Reme** (b.5) | El campo pasa a **`al_acertar`** | Es solo un nombre interno: no debe sonar a la ayuda de Reme | Motor §1.10 y su ejemplo de T01; plan 6.6.6 y 6.6.8; temario T01 (hecho) |
| K122 | «Vidas» para los tiempos de vida | Motor §4.4 y §4.7; plan 6.9.4 y 2 (R14.4) frente a b.6 (*lifetime*, tiempo de vida) y b.10 («Vidas» prohibido) | **«Tiempos de vida»** (*lifetimes*) | Un nombre por cosa; «vidas» es un término prohibido del juego | Motor §4.4 y §4.7; plan 2 (R14.4), 6.9.4 (hecho) |
| K123 | Arte de la primera pantalla frente a la portada | ≤ 60 KB de arte (d.17, K99) frente a ART-T01 ≤ 110 KB (arte §2.8) | **No chocan**: los 60 KB se miden en el móvil de referencia, que con `srcset` pide la portada a 1x; los 110 KB son el archivo a 2x. Queda medir la 1x en el *spike* de arte | Cifras de cosas distintas; el texto no lo decía | d.17; arte §6.1 y §11; plan 5.12, 5.14.1 y 6.12.1 (hecho) |
| K124 | El icono de `primer_clac` | «Hucha abierta» (sistemas §6.5) frente a K103 (se gana en la taquilla) | **La taquilla de la estación, con la puerta abierta** | El dibujo tiene que contar lo que pasó | Sistemas §6.5 (hecho) |
| K125 | «Vitrina» | Prohibida en b.10, frente al estilo de render «vitrina esmaltada», sus archivos y la «vitrina mínima» de trofeos (K100) | Excepción en b.10 para el estilo de render y los nombres de archivo, **nunca en la interfaz**; los trofeos van en la **estantería** de la trastienda (b.4) | La palabra se queda donde no la ve quien juega | b.10, K100; plan, sistemas §13 y hoja de ruta §3.3 (hecho) |
| K126 | La linterna en el código de los retos | b.10 solo permite la de Montero, frente a la linterna de la mochila de varios retos (`struct Linterna`, `"linterna"`) | Excepción en b.10: **objeto de ambiente en el código de los retos; nunca como pista** | Es atrezo, no una ayuda | b.10 (hecho) |
| K127 | La hucha (ART-T03) | Prioridad 1.0 (arte §2.8 y §8; dirección §7.5; plan 5.12.3; paquete A304 en H2) frente al prólogo del MVP, que ya tiene huchas, y al plan 5.12, que ya la ponía en el MVP | **La hucha en el MVP** (con la apertura corta de la caja fuerte); la caja del distrito en la alfa; la cámara de banco en la 1.0. A304 pasa a H1-H2 | Lo que se juega en H1 tiene que tener su dibujo | Arte §2.8 y §8; dirección §7.5; hoja de ruta §3.3, §3.4 y §4; plan 5.12.3, 7.4.4, 7.4.5 y 7.5.1 (hecho) |
| K128 | Las llaves secundarias en el formato de los retos | Motor §1.7 y plan 6.6.6: «el primero es el principal, el que actualiza Leitner» frente a FP13, regla 1 (un acierto sube también las secundarias) | El campo `conceptos` lo dice como FP13; d.8 gana una fila | Tu decisión manda | d.8; motor §1.7; plan 6.6.6 (hecho) |

**Revisado y sin cambios.** Sistemas §10.5 ya usa `EmpezarCaja` y `PonerSilenciador` (b.9, K55) y no
cita `EmpezarNivel`, `VerAnimacion` ni `MontarSilenciador`: no hacía falta tocarlo.

**Decididas el 18-12-2026** [usuario rev. 1.4]. Las cinco, con la opción A, la recomendada. Las
opciones y sus motivos están en [`propuestas-fase-p.md`](propuestas-fase-p.md), apartado C; la
respuesta, en [`decisiones.md`](decisiones.md).

| # | Conflicto | Dónde chocaba | Decisión | Ajustar en |
|---|---|---|---|---|
| K129 | Insignias que piden jugar sin pistas | d.11 decía que ninguna lo exige, pero seis lo hacen (`manos_limpias` y `todavia` están en el MVP) | **Las seis se quedan.** Ninguna insignia exige jugar sin pistas **en toda la partida**; seis premian un momento concreto sin ellas | d.11; plan 1.14.8 (hecho; plan 3.10.1 y sistemas §6.1 ya lo decían) |
| K130 | ¿Un fallo baja también las llaves secundarias? | FP13, regla 1, solo hablaba del acierto | **No las baja de caja, pero adelanta su repaso a mañana**, como en la práctica; lo mismo con «No lo sé todavía» | d.8; sistemas §4.7 y apéndice A (`registrar_secundaria`, 20 pruebas [verificado con `rustc` 1.100]); motor §1.7; plan 2.6, 3.7.2 y 6.6.6 (hecho) |
| K131 | ¿«No lo sé todavía» cuenta para el refuerzo de Reme? | K86 no lo decía; sistemas apéndice A ya lo contaba | **Sí, cuenta** como uno de los dos fallos seguidos | b.1, b.5 y d.5; sistemas §3.9 y §4.6; temario §6.6; plan 2.4.2, 3.4.5 y glosario (hecho) |
| K132 | La metáfora del *crate* | «El expediente del Ayuntamiento» (dirección §9.3) frente a la pantalla «Expediente» (P19) | **«El Ayuntamiento entero»**, el edificio, como la lámina L13 (plan 2.7.10): un programa es un edificio con puerta a la calle (`main`); una biblioteca solo atiende en ventanilla | b.6; dirección §9.3; plan, glosario (hecho) |
| K133 | La palabra «taquilla» con tres sentidos | La taquilla de la estación (caja 1 del prólogo), la de la consigna (montículo, b.6) y R02.6 «La taquilla que no existe» (un hueco de un *array*) | **R02.6 pasa a «El casillero que no existe»**, como los casilleros de la lámina L02; «taquilla» queda para la estación y la consigna | Temario §3.6; plan 2.7.2, con el ancla antigua conservada (hecho) |

### e.11 Revisión 1.5 (18-12-2026): FP6, FP9, FP10 y cierre de la Fase P

El 18-12-2026 revisaste el plan y aprobaste este canon, y decidiste no hacer tres tareas de la Fase
P (anotado en [`decisiones.md`](decisiones.md), «Tareas de la Fase P que decido no hacer»). Esta
revisión las aplica. **No abre conflictos nuevos** (el registro sigue en K133) y no cambia ninguna
cifra de d.1 a d.17 ni ninguna fecha objetivo de d.18.

| Decisión | Lo que elegiste | Qué cambia en el canon | Plan maestro |
|---|---|---|---|
| **FP6** Autenticación en dos pasos | No se activa en GitHub [usuario FP6]; el resto de FP6 (fusión *squash*, `main` protegida, entornos con aprobación y Dependabot) está hecho | Nada: el canon no la pedía. Lo que protege el repositorio es la protección de `main` y los entornos con tu aprobación; SignPath la exige, así que habría que activarla si U11 elige SignPath | 7.3, 7.8.9 y 7.11.1 |
| **FP9** Probadores | No hay probadores externos [usuario FP9]. Las rondas con principiantes `R1` a `R4` pasan a ser **sesiones de juego tuyas** (de H1, de H2, de la v0.6 y de H4), en tu equipo, con el diario de sesión y en los mismos momentos; la ronda 0 se queda y la de papel (`PJ0`) se retira. Después de publicar, los datos de uso son la vía para saber cómo juegan los demás | a.3 (`R1` a `R4` retirados); b.11 (diario de sesión); K100 y K111 (nota); U13 **sin objeto** en f.1 y f.3, sin borrarla; U15 gana peso (f.1) | 7.6.8 reescrito; criterios A11, A16, A18, B1, v0.6 y H4 con una parte medida contigo y otra con los datos de uso; R25 cerrado y R63 nuevo («ya no eres un principiante “puro”»); costes (7.11) |
| **FP10** Registro de horas | No hay registro de horas [usuario FP10]. El avance se mide por hitos terminados (criterios cumplidos) y fechas; las horas y las JP son una estimación para planificar | d.18: un hito termina cuando cumple sus criterios; se compara su fecha real con la P50 y la P80 | 7.2.1, 7.2.4, 7.2.6, 7.5.6, A15, CE8, R06 y 7.9.7 |
| Revisión del plan | Hecha [usuario]: apruebas el canon y las secciones ajustadas (FP2, FP3 y FP11). FP8, Windows Sandbox, hecho (falta reiniciar el equipo) | Este canon queda **aprobado**; d.18: la Fase P (H-P) queda **cerrada el 18-12-2026**, salvo el `git push` y ejecutar `herramientas/configurar-github.ps1` | Estado, resumen, 7.1 y 7.3 |

**Etiquetas de *issues*.** `piloto-R0` (tu ronda 0) se queda y `sesion-propia` sustituye a
`piloto-R1` a `piloto-R4` para los hallazgos de tus sesiones de juego (plan maestro 7.3, FP7, y
7.6.8).

**Sin cambios:** la ronda del sereno, la ronda contrarreloj y el botón «Empezar una ronda» (b.7 y
b.9), que no tienen que ver con las pruebas; y las filas de e.1 a e.10, que cuentan lo que se decidió
entonces.

### e.12 Revisión 1.6 (21-12-2026): lo que dejaron los *spikes* de H0

Al aplicar al plan los 146 ajustes de H0 quedaron nueve preguntas y cuatro propuestas para este canon
([`spikes/ajustes-aplicados.md`](spikes/ajustes-aplicados.md)). Las respondiste el 21-12-2026 (anotado en
[`decisiones.md`](decisiones.md), «Revisión 1.7»). **No abre conflictos nuevos** (el registro sigue en
K133) y no mueve ninguna fecha de d.18. Esto es lo que cambia aquí:

| Tema | Lo que elegiste | Qué cambia en el canon | Plan maestro |
|---|---|---|---|
| Colores del granate (S8) | Añadir los dos tokens [usuario rev. 1.7] | d.13: `granate-texto` y `sobre-granate`. La fila de `granate` mezclaba el contraste como superficie y como texto | 5.3.3 |
| Movimiento reducido del sistema (S3) | Reducidas [usuario rev. 1.7] | d.14: «Como el sistema» dice en qué nivel empieza | 5.7.5 |
| Columnas de los retos (S5) | Como el validador [usuario rev. 1.7] | d.17: 60 sin aviso y 72 como máximo, igual que `rustfmt`. Antes, aviso «a partir de 60» y error «a partir de 72» | 6.6.3 y 6.8.2 |
| Etapas 09 a 14 en los encargos T14 (S10) | Contar solo el código [usuario rev. 1.7] | d.17: en T14, los 16 KB y las 400 líneas no cuentan los comentarios, las líneas vacías ni el módulo `azar`. Los demás retos siguen igual | 6.10.5 |
| Forma del `id` de distrito (S12) | `[0-9]` en lugar de `\d` [usuario rev. 1.7] | K115: `\d` admite cifras de otros alfabetos en Rust y en JavaScript con la bandera `u` | 6.6.2 |

Las demás respuestas (apertura corta, tono del dial, notas a lápiz, cursivas y atraco de la fase 6) no
tocan este canon: están en el plan maestro, 7.13. Siguen pendientes la luz de día de la caja, que
decides al verla en pantalla, y U17, al empezar H2.

---

## f) Decisiones que debe tomar el usuario

### f.1 Decididas y pendientes

Consolidadas de todas las secciones, sin duplicados. La columna «Origen» dice dónde se planteó cada
una. Regla de la hoja de ruta (§10): si una decisión no se toma a tiempo, **no se aplica la
recomendación en silencio**; se para lo que dependa de ella.

**U01 a U06 están decididas desde el 16-12-2026** (anotadas en [`decisiones.md`](decisiones.md)).
Sus filas conservan las opciones y el porqué de la recomendación; la columna «¿Bloquea?» dice qué
elegiste y qué pone en marcha. U04 y U05 eligen una opción distinta de la recomendada: el canon y
el plan maestro las incorporan (e.8). U07 a U19 siguen pendientes, salvo **U13, sin objeto desde el
18-12-2026**: decidiste no tener probadores externos (FP9), así que no hay a quién gratificar
[usuario FP9]. Su fila se conserva, marcada, para no renumerar (e.11).

| Id | Decisión | Opciones | Recomendación y por qué | ¿Bloquea? Qué y cuándo | Origen |
|---|---|---|---|---|---|
| **U01** | Licencia del proyecto | (a) Código «MIT o Apache-2.0» + contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código. (b) MIT + CC BY 4.0. (c) GPL-3.0 + CC BY-SA 4.0. (d) Sin licencia | **(a)**: es la convención de Rust, permite contribuciones y la firma gratuita de SignPath (exige licencia libre) y protege el contenido didáctico | **Decidida: (a)**, la recomendada, el 16-12-2026 [usuario U01]. Ya no bloquea; la aplica la tarea FP5 (licencia) | Hoja de ruta D1; arquitectura R15; motor §10; arte §11.5 |
| **U02** | Horas por semana que dedicarás | 10, 20 o 30 | **Una cifra honesta**; 20 es la de referencia del calendario. Se recalibra al cerrar H1 | **Decidida: 20 h por semana**, la cifra de referencia, el 16-12-2026 [usuario U02]. El calendario de referencia no cambia por U02 (sí por lo que añaden U04 y U05, d.18); se recalibra al cerrar H1 | Hoja de ruta D2 |
| **U03** | Alcance del MVP | (a) Prólogo + Casilleros + Mercado (paradas 0-2), mayo de 2027. (b) Paradas 0-6, el núcleo de Rust, unos 5 a 7 meses más tarde. (c) Solo el prólogo | **(a)**: alguien sin experiencia puede jugar 3 horas mucho antes y se valida pronto si el bucle enseña; las paradas 0-6 llegan en la alfa | **Decidida: (a)**, la recomendada, el 16-12-2026 [usuario U03]: paradas 0 a 2 en H1, con las insignias, los fondos y los personajes de d.11 y K77. Ya no bloquea | Hoja de ruta D6; temario §10 pregunta 3; sistemas §13; motor §8.4 |
| **U04** | Telemetría o datos de uso | (a) Ninguna; para las pruebas con principiantes, un diario de sesión que cada persona exporta y entrega si quiere. (b) Datos anónimos opcionales con un Worker y una base de datos (exige política de privacidad, consentimiento y mantenimiento) | Se recomendaba **(a)**, por lo sencillo de la promesa «tu partida se guarda en este equipo». **Elegiste (b)**, y la promesa se mantiene: la partida sigue solo en el equipo, sin cuentas (K79), y lo único que sale, solo con permiso, son hechos del juego, sin nombre (seudónimos: llevan un número de sesión al azar). El diario de sesión se queda para las pruebas con principiantes, que desde el 18-12-2026 son tus sesiones de prueba [usuario FP9] (K111) | **Decidida: (b)** el 16-12-2026 [usuario U04]. Ya no bloquea la Fase P; abre la tarea FP15 (dirección de privacidad, quién revisa la política antes del 30-04-2027 y edad mínima), el *spike* S12 y los paquetes NR16, WE06, AP26, XT07, CI07, ES07 y WE07 (≈ 12-24 JP y ≈ 70-115 h tuyas hasta la 1.0) [cálculo]. Regla «U04 no retrasa el MVP»: el día de publicar la `v0.1.0` (objetivo 28-05-2027), si no se cumplen A17 y A18 o la política no quedó revisada (DO07) antes del 30-04-2027, la web se publica con la bandera apagada y la opción llega en una `v0.1.1` [propuesta]. Diseño en plan 6.11.6 y 4.11.8 | Hoja de ruta D7; sistemas §13.1 y §9.8; temario §10 pregunta 2 y §7.3 |
| **U05** | Dónde se publica el MVP | (a) `revientacajas-beta.joseardiles.online`. (b) Una dirección de `*.workers.dev`. (c) El dominio principal ya en H1 | Se recomendaba **(a)**: nombre propio sin tocar el juego de terminal hasta H2. **Elegiste (c)**: las partidas del MVP nacen ya en su dirección definitiva y desaparece la mudanza de partidas de H2 (WE03 y B7, retirados); a cambio, el modo clásico se muda antes y el MVP se ve en abierto con la placa «Versión temprana 0.1» (K108, K109; riesgos R51 a R55) | **Decidida: (c)** el 16-12-2026 [usuario U05]. Ya no bloquea la Fase P; bloquea WE04 (cierre de H1a, semana del 22-03-2027: el modo clásico responde también en `revientacajas-terminal.joseardiles.online`) y WE05 (H1: el día de publicar la `v0.1.0`, el cambio con una ruta del Worker y, entre 7 y 14 días después, la limpieza). El subdominio `revientacajas-beta` no se crea nunca. Cuesta ≈ 6-12 h tuyas antes del MVP y +2 a +5 JP [estimación]. Paso a paso en plan 6.11.5 | Hoja de ruta D8 |
| **U06** | Cómo se fusionan los cambios en GitHub | *Squash* (un solo *commit* por cambio) o *merge* | ***Squash***: historial legible para aprender | **Decidida: *squash***, la recomendada, el 16-12-2026 [usuario U06]. Ya no bloquea; la aplica la tarea FP6 | Hoja de ruta D18 |
| **U07** | ¿1.0 completa o «1.0 esencial»? | Completa (557 retos, música por capas, vista Ciudad...) o esencial (unos 370 retos y menos adorno, lo demás en la 1.1) | **Planificar la completa** y activar la esencial si al cerrar H2 la desviación supera el 30 %. Se decide en H2 porque al cerrar la v0.4 el suelo de retos ya casi no ahorra (K89) | No hoy. Al cerrar H2 (alfa) | Hoja de ruta D9 y §1.5 |
| **U08** | Quién dibuja los personajes | (a) Agentes en SVG con el estilo «retrato de rotulista» y tus retoques en Inkscape. (b) Tú (Inkscape o Krita). (c) Encargo a un ilustrador | **(a)** para el MVP; reevaluar en la v0.3 | Sí: arte del MVP. **15-02-2027** (K90) | Hoja de ruta D10 |
| **U09** | Música | (a) Piezas sencillas de una capa (CC0, CC BY o propias) en el MVP y decidir un encargo en H2. (b) Encargo desde el principio. (c) Solo ambiente | **(a)**. Incluye decidir quién toca el bandoneón si hay grabación propia | Sí: audio del MVP. **15-02-2027** (encargo, en H2) (K90) | Hoja de ruta D11; arte §11.6 |
| **U10** | IA generativa de imágenes, música o voces en los recursos finales | (a) No; solo para bocetos internos. (b) Sí, con revisión | **(a)**: licencias poco claras, estilo incoherente y bibliotecas como Sonniss lo prohíben. Los SVG y guiones de Blender escritos por agentes sí se permiten: son código revisable | Sí: arte y audio. **15-02-2027** (K90) | Hoja de ruta D12 |
| **U11** | Firma del instalador de Windows | (a) Sin firma hasta la 1.0 y pedir SignPath después. (b) Azure Artifact Signing si es elegible. (c) Certificado OV de pago | **(a)**, con la página de descarga que explica SmartScreen | No hoy. Al cerrar H4 | Hoja de ruta D13 |
| **U12** | Encargos del taller con las etapas de `examples/` (tipo T14) | (A) Compilarlas a WASM sin red, cambiando `rand` por un módulo `azar` de unas 20 líneas en la copia del jugador (compilar `rand` exige Build Tools por los `build.rs` de `zerocopy` y `getrandom`, K82). (B) `cargo run` nativo en una copia. (C) Posponer a la 1.1 | **(A)** si el spike S10 lo avala; si no, **(C)** | Sí: paquete TA04. Tras el spike S10 | Hoja de ruta D14 |
| ~~**U13**~~ | Gratificación a quienes prueben el juego | (a) Simbólica. (b) Ninguna | Era **(a)**: unos 10-20 € por persona y sesión | **Sin objeto** desde el 18-12-2026 [usuario FP9]: no hay probadores externos (la tarea FP9 no se hace), así que no hay reclutamiento ni gasto. No bloquea nada. Antes: 15-02-2027 (K90) | Hoja de ruta D15 |
| **U14** | Etapa nueva de `examples/` para *lifetimes* | Sí (archivo nuevo y cambio de la ruta del README) o no | **No en la v1**: no se tocan las 14 etapas | No. Antes de la v0.5 | Hoja de ruta D16; temario §10 pregunta 5 |
| **U15** | Ser el «probador cero» de cada distrito | Sí o no | **Sí**: juegas cada distrito antes de estudiarlo; eres justo la persona para quien se escribe. Sin probadores externos [usuario FP9], es además la defensa principal de tus sesiones de prueba frente al riesgo de dejar de ser un principiante «puro» (plan maestro R63) | Sí: la ronda 0. Inicio de H1 | Hoja de ruta D19 |
| **U16** | Voces o murmullos de los personajes en la v1 | (a) Sin voces: la firma sonora de cada personaje se hace con efectos ya previstos (la pluma del Escribano, el clic-clic de Ferro, la linterna). (b) Murmullos cortos no verbales. (c) Voces dobladas | **(a)**: el audio ya es el 80 % del peso, el doblaje es caro y el texto con subtítulos cubre la accesibilidad. Hasta que haya voces, no se muestra el regulador «Voces y murmullos» | No. **15-02-2027** (alcance del audio) (K90) | Sistemas §13.2 y §9.4 |
| **U17** | Recordatorio de repaso en escritorio | (a) Opcional y apagado por defecto: uno al día como mucho, con texto neutro. (b) Ninguno | **(a)**, a partir de H2 (cuando exista el repaso) y solo si el plugin de notificaciones de Tauri se verifica en el spike S9 | No. Inicio de H2 | Sistemas §13.3 y §4.8 |
| **U18** | ¿El contrarreloj entra en la 1.0? | (a) Sí, apagado por defecto. (b) Después de la 1.0 | **(a)** con la 1.0 completa (es una variante pequeña de la cerradura y da variedad a quien ya domina); si se activa la «1.0 esencial» (U07), pasa a la 1.1 | No. v0.6 | Sistemas §13.4 |
| **U19** | Temporada 2 (`Box`/`Rc`/`RefCell`, hilos, `async`) | (a) Planificarla tras la 1.0. (b) No hacerla | **(a)** sin fecha comprometida: el sistema de paradas y conceptos ya la admite (c.5) | No | Temario §10 pregunta 4; dirección §2.2; hoja de ruta H6 |

### f.2 Decisiones que este canon ya tomó: aceptadas sin cambios

Estas estaban planteadas como decisiones del usuario (o pedían una), pero el encargo de esta
edición o la coherencia del diseño permitían cerrarlas. **Las aceptaste todas sin cambios el
16-12-2026** (fila «Canon f.2» de [`decisiones.md`](decisiones.md)): quedan como decisiones firmes
del canon. Reabrir una más adelante sigue siendo posible, pero cuesta más cuanto más contenido
dependa de ella; la columna derecha indica qué se vería afectado.

| Decisión del canon | Antes era | Si quieres cambiarla, afecta a |
|---|---|---|
| El compilador es **el Escribano** y los lugares son los de la dirección (K01, K03, K04) | Hoja de ruta D3; temario §10 pregunta 1 | Todo el contenido y los retratos |
| **15 paradas y 15 pestillos**; el Archivo con dos salas (K21) | Hoja de ruta D4 | Plano, puerta ART-T01 de la portada, contenido del Archivo |
| Pistas: **estetoscopio, rayos X, chuleta** y silenciador aparte; la linterna es de Montero (K02) | Hoja de ruta D5 (recomendaba la ganzúa como tercera pista) | Interfaz de pistas, iconos y contenido de 557 retos |
| **Sin rachas**: solo noches trabajadas (K36) | Hoja de ruta D17 | Expediente y textos del repaso |
| **Instalador de hasta 60 MB**, sin descargas tras instalar (K71) | Arte §11.3 lo dejaba a la arquitectura | Presupuesto de CI y página de descarga |
| **118 insignias** en la 1.0, 12 en el MVP y 40 en la alfa (K47) | Hoja de ruta (10 y 40) y maquetas (33) | Horas de arte (dibujo central de cada insignia) |
| **Refuerzo de Reme**, no del Tuerto (K07) | Sistemas y UX | Diálogos y una insignia |
| **Caja blindada** en vez de «cámara opcional» y salas «Ventanillas de consulta» y «Sala de recortes» (K09, K10) | Sistemas, motor, arte | Textos y nombres de archivos de arte |
| **`caja_distrito`** en el código en vez de `boveda` (K73) | Arquitectura | Nombres del código (aún no escrito) |
| **Hasta 6 partidas** en un mismo equipo (K70) | Sistemas (4) | Pantalla «¿Quién juega?» |

### f.3 Orden recomendado

1. **Hecho el 16-12-2026:** U01, U02, U03, U04, U05 y U06 decididas y f.2 aceptada sin cambios. Lo
   que esas decisiones añaden a la Fase P: **FP15** (parte legal de los datos de uso: dirección de
   privacidad, quién revisa la política antes del 30-04-2027 y edad mínima; la revisión en sí es
   DO07, en H1), antes del 8 de enero de 2027 y dentro del criterio de salida; **respondida el
   18-12-2026**: tu correo personal como contacto, la autoridad peruana como revisora y 16 años; y **FP14** (foto de partida del dominio), antes del *spike*
   S7, el 25-01-2027, sin bloquear el cierre de la Fase P.
2. **El 15 de febrero de 2027:** U08, U09, U10 y U16 (K90); U13 queda sin objeto [usuario FP9].
   **Al empezar H1 (marzo de 2027):** U15.
3. **Hecho el 18-12-2026:** las cinco decisiones pequeñas de la revisión 1.4 (K129 a K133), con la
   opción recomendada [usuario rev. 1.4] (e.10); tu revisión del plan, que aprueba este canon; y
   las tres tareas de la Fase P que decidiste no hacer, FP6 (dos pasos), FP9 (probadores) y FP10
   (registro de horas) (e.11). Con eso, la Fase P queda cerrada ese día, salvo el `git push` y el
   guion de GitHub.
4. **Más adelante:** U12 tras el spike S10; U17 al empezar H2; U07 al cerrar H2 (K89); U18 en la
   v0.6; U14 antes de la v0.5; U11 al cerrar H4; U19 después de la 1.0.
