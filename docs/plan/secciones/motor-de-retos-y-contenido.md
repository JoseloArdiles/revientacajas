# Motor de retos y contenido

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.
>
> Ajustada al canon 1.2 el 18-12-2026 (tarea FP3); aplica también la decisión FP9 del 18-12-2026
> (plan 1.5): sin probadores externos, el piloto lo juega el propio autor (§8.3 y §8.4). Los cambios citan su conflicto (Knn, canon
> apartado e). Las propuestas de la [sección 9](#9-desviaciones-propuestas) que el canon aceptó
> ya son canon; sus filas lo indican.

> Sección del plan maestro de **Revientacajas: el golpe del siglo**, el videojuego para aprender
> Rust jugando.
>
> **Quién escribe:** ingeniería de contenido y del motor de retos. Esta sección convierte lo ya
> decidido en un formato de datos, un motor de corrección, un proceso de verificación y una forma
> de trabajar para quien escriba retos.
>
> **Fuentes de verdad** (no se contradicen; las desviaciones van justificadas en la
> [sección 9](#9-desviaciones-propuestas)):
>
> - `arquitectura-decision.md`: §3.4 (repositorio), §4.4 (frontera Rust-TypeScript), §4.6
>   (contenido), §4.8 (motor de visualizaciones), §4.9 (editor), §5 (taller y seguridad).
> - `direccion-creativa.md`: §2 (Herrumbre, distritos, personajes), §4.1.5 (colores de las
>   láminas), §6 (explicaciones visuales, reglas de veracidad, manivela, ficha del Escribano),
>   §9 (voz y tono).
> - `pedagogia-temario.md`: §1.3 a §1.6 (panel de resultado, lector de errores, carga cognitiva),
>   §4 (catálogo de 14 tipos de reto), §5 (banco de ejemplo), §6 (dominio y Leitner), §9
>   (verificación) y apéndice A (primer formato de reto).
>
> **Fecha:** 16 de diciembre de 2026.
>
> **Marcas:** **[verificado]** = comprobado en este equipo con `rustc 1.100.0 (0ef1bc386
> 2026-11-09)`, edición 2024, o en la documentación oficial (docs.rs, svelte.dev);
> **[estimación]** = cifra razonada sin medir; **[sin verificar]** = hay que confirmarlo antes de
> usarlo; **[spike Sn]** = se resuelve en el spike Sn de la arquitectura.

---

## Índice

0. [Resumen y decisiones](#0-resumen-y-decisiones)
1. [Esquema formal del contenido](#1-esquema-formal-del-contenido)
2. [Normalización y corrección de respuestas](#2-normalización-y-corrección-de-respuestas)
3. [Pipeline de validación en CI](#3-pipeline-de-validación-en-ci)
4. [Motor de visualizaciones](#4-motor-de-visualizaciones)
5. [Taller de escritorio: retos de código real](#5-taller-de-escritorio-retos-de-código-real)
6. [Guía de autoría de retos](#6-guía-de-autoría-de-retos)
7. [Herramientas de autor](#7-herramientas-de-autor)
8. [Volumen de contenido para la 1.0 y plan de producción](#8-volumen-de-contenido-para-la-10-y-plan-de-producción)
9. [Desviaciones propuestas](#9-desviaciones-propuestas)
10. [Pendientes y dependencias con otras secciones](#10-pendientes-y-dependencias-con-otras-secciones)
11. [Registro de verificación](#11-registro-de-verificación)
12. [Fuentes](#12-fuentes)
- [Apéndice A. Prototipo verificado del comprobador de préstamos de juguete](#apéndice-a-prototipo-verificado-del-comprobador-de-préstamos-de-juguete)

---

## 0. Resumen y decisiones

La regla de la arquitectura se aplica aquí sin excepciones: **lo que puede estar mal vive en Rust
y tiene una prueba**. En el contenido, eso se traduce en una segunda regla:

> **Lo que el juego afirma sobre un programa lo ha dicho antes `rustc`.** Ninguna respuesta,
> salida, código de error, línea marcada o paso de una lámina llega al jugador sin que la
> integración continua haya compilado y ejecutado el programa con el `rustc` fijado y haya
> comprobado que coincide.

| # | Decisión | Por qué |
|---|---|---|
| D1 | **Jerarquía del contenido: distrito → cajas → ranuras (ruedas) → variantes (retos) + caja del distrito.** Es la de `sistemas-de-juego.md` (§0, S1, y §3.1): 3 cajas obligatorias de 4 a 6 ruedas, una caja blindada opcional de 6 (K09) y la caja del distrito (el jefe del temario). Cada ranura declara su concepto, su nivel y al menos 2 variantes, que son retos completos. | Une el vocabulario visual (ruedas, cajas, pestillos) con el pedagógico (los grupos de retos y los jefes del temario) y permite que una rueda fallada «vuelva con otra variante». |
| D2 | **Un archivo TOML por reto**, con una cabecera común, una tabla `[verificacion]` (lo que dirá `rustc`) y una tabla con el nombre del tipo (`[compila]`, `[hueco]`...) con lo propio de cada tipo. | El autor ve en un sitio qué afirma el reto y en otro cómo se pregunta. El esquema JSON valida cada tipo por separado. |
| D3 | **Lo que ves es lo que compila.** El código visible de un reto es siempre el programa completo que se verifica. No hay líneas ocultas; la única excepción es el arnés de las pruebas ocultas del taller, que va detrás del código del jugador (5.3). | Las líneas de los errores coinciden sin traducciones; el jugador puede copiar el código y obtener lo mismo. |
| D4 | **Marcadores en el código:** `@@id@@` para un hueco vacío y `@@id:texto inicial@@` para una zona editable con contenido. | Una sola sintaxis para huecos, brazos de `match` y zonas de arreglo; `@@` nunca es Rust válido. |
| D5 | **Respuestas precalculadas.** Toda respuesta cerrada (opciones, fichas, órdenes, combinaciones de paleta) se compila en CI y su resultado se guarda. En la web, el núcleo solo busca en esa tabla. | La web no compila nada y aun así cada veredicto es el de `rustc`. |
| D6 | **Comparación por fichas con el lexer real de `rustc`** (`ra-ap-rustc_lexer` =0.190.0), conservando si dos signos van pegados (`->` no es `- >`). | El lexer de `rustc` emite signos de un solo carácter [verificado]; sin la regla de «pegado», `- >` contaría como `->` y no compila [verificado]. |
| D7 | **Salidas comparadas línea a línea** tras normalizar finales de línea, espacios finales, líneas vacías finales y tildes compuestas. Mayúsculas, tildes y puntuación cuentan. | Es lo que pide el temario (T02) y lo que ve una persona en su terminal. |
| D8 | **Errores esperados = conjunto exacto de (código, línea primaria)** más los avisos declarados. Los códigos pueden ser `E0xxx`, el nombre de un *lint* que deniega (`arithmetic_overflow`) o `sintaxis`. | `rustc` puede dar varios errores a la vez [verificado] y los errores de sintaxis y de *lints* no tienen código `E` [verificado]. |
| D9 | **Triple coherencia de los guiones:** lo que declara el guion = lo que calcula el comprobador de juguete = lo que dice `rustc`, incluidas las líneas relacionadas (las de `-----`). Un prototipo del comprobador está verificado en el [apéndice A](#apéndice-a-prototipo-verificado-del-comprobador-de-préstamos-de-juguete). | Es la garantía de que una lámina no enseña algo falso. |
| D10 | **Las fichas del Escribano se traducen al compilar el contenido**, no en el navegador. El núcleo WASM recibe el mensaje real de `rustc`, su traducción parte por parte y sus anotaciones ya resueltas. | Evita meter un motor de expresiones regulares en el WASM (presupuesto de 200 KB, canon d.17) y obliga a que cada mensaje publicado tenga traducción completa. |
| D11 | **Los programas con salida se ejecutan dos veces en CI:** en nativo y en `wasm32-wasip1` con el mismo sandbox del taller. | En WASM de 32 bits `usize` y `String` cambian de tamaño; un reto que dependa de eso daría una respuesta distinta en el taller (ver 3.5). |
| D12 | **Taller: el arnés de pruebas ocultas lo genera el juego** y va detrás del código del jugador, con una instancia de wasmtime por prueba. El diseño se probó en nativo [verificado]; en WASM queda para [spike S2]. | Las líneas del jugador no se desplazan y un `panic!` en una prueba no tapa las demás. |
| D13 | **Cada reto de código real trae «impostores»:** soluciones erróneas que alguna prueba oculta tiene que cazar. CI lo comprueba. | Impide pruebas ocultas débiles que den por bueno algo que no lo es. |
| D14 | **El contenido lo redacta una persona o una IA, lo juzga CI y lo aprueba alguien que lo juega.** Nada se publica en estado `borrador`. | El usuario está aprendiendo Rust: no puede ser el revisor técnico, pero sí el mejor revisor pedagógico. La verdad técnica la pone `rustc`. |
| D15 | **Volumen de la 1.0:** 557 retos (unos 459 escritos a mano y 98 variantes de plantilla), 17 cajas del distrito y el Banco Central en 6 fases (580 piezas evaluables, K25; antes 555 y 578, K97 [usuario FP12]), 69 guiones, 17 planes del Jefe y unas 47 fichas del Escribano. Unas 1.050 horas de producción con ayuda de IA, de las que unas 330 son de jugar y revisar [estimación]. | Cuadra con el temario: sus «≈ 575» pasan a 578 en el canon (K25) y a 580 con K97 [usuario FP12]. La [sección 8](#8-volumen-de-contenido-para-la-10-y-plan-de-producción) propone un corte por fases. |

### 0.1 Vocabulario de esta sección

| Término | Qué es | Dónde se ve |
|---|---|---|
| **Distrito** | Una parada de la Línea 1 (0 a 15) más el Banco Central. Equivale a un capítulo del temario, salvo el Archivo Municipal, que reúne dos (tabla 0.2). | Plano de Herrumbre |
| **Caja** | Grupo de 4 a 6 ruedas que se abren seguidas (lo que el temario llamaba «golpe», K20); la caja blindada, opcional, tiene 6 (K09). Aspecto: hucha, caja fuerte o caja de banco (sistemas de juego §1.2). | «Caja fuerte 2 de 4: La aduana del muelle» (K92) |
| **Ranura** | Un hueco de la caja con su concepto principal, su nivel y al menos 2 variantes (sistemas de juego §3.1). | Solo en el contenido |
| **Rueda** | Lo que ve el jugador: una ranura con la variante elegida esta vez. Al acertar, su muesca se alinea. | Componente «Ruedas» |
| **Reto** | Una variante completa: un archivo TOML. El temario la llamaba «cerradura»; en pantalla, «la cerradura» es solo la pantalla del reto (P08) y lo que se cuenta son ruedas (K23). | — |
| **Caja del distrito** | La última caja de cada distrito (`J00` a `J16`; el jefe del temario). Antes, «bóveda» en este documento (K73). En escritorio, con el taller preparado, se escribe código real desde `J03`; `J00` a `J02` son siempre de montaje (K98); en la web se monta. Al abrirla se retira un pestillo del Banco Central. | «Caja del distrito» |
| **Guion** | Archivo TOML que describe, paso a paso y con operaciones, qué pasa en la memoria al leer o ejecutar un programa. | Lámina con manivela |
| **Lámina** | El dibujo SVG que resulta de un guion en un paso concreto. | Columna derecha del reto |
| **Ficha del Escribano** | La presentación de un mensaje real de `rustc` con su traducción, anotaciones y arreglos. | Tras un fallo de compilación |
| **Malentendido** | Una idea equivocada documentada (p. ej. «mover borra los datos»). Cada opción incorrecta apunta a uno. | Cuaderno, repaso |
| **Instantánea** | Lo que `rustc` dijo de verdad sobre un fragmento (diagnósticos JSON, salida, pánico), guardado en el repositorio y regenerado por CI. | Revisión al cambiar de versión de Rust |
| **Plantilla** | Un reto con parámetros del que CI genera variantes, cada una verificada como un reto normal. | Repaso espaciado |
| **Montaje** | La versión web de una caja del distrito: ordenar, rellenar y predecir sobre el mismo programa. | Caja del distrito en la web |
| **Arnés** | El código que el taller añade detrás del código del jugador para ejecutar las pruebas ocultas. | Invisible |
| **Impostor** | Una solución incorrecta escrita a propósito para comprobar que las pruebas ocultas la detectan. | Solo CI |

### 0.2 Distritos y capítulos del temario

La dirección creativa fija 15 distritos más el prólogo y el Banco Central; el temario tiene un
capítulo 0 y 16 capítulos. Encajan uno a uno salvo el **Archivo Municipal**, que cubre el 4.2 y
el 4.3 del Libro (capítulos 6 y 7 del temario). Los identificadores de concepto (`C05.4`) y de
reto (`R05.1`) del temario **no cambian**: siguen el capítulo del temario, no el número de parada.

| Parada | Carpeta (`id` del distrito) | Nombre | Capítulo(s) del temario | Libro | Prefijo de conceptos y retos |
|---|---|---|---|---|---|
| 0 | `00-estacion-del-norte` | Estación del Norte | 0 | 1 y 3.4 | `C00`, `R00`, `J00` |
| 1 | `01-barrio-de-los-casilleros` | Barrio de los Casilleros | 1 | 3.1 | `C01`, `R01`, `J01` |
| 2 | `02-mercado-de-pesos-y-medidas` | Mercado de Pesos y Medidas | 2 | 3.2 | `C02`, `R02`, `J02` |
| 3 | `03-calle-de-los-oficios` | Calle de los Oficios | 3 | 3.3 | `C03`, `R03`, `J03` |
| 4 | `04-cocheras-del-tranvia` | Cocheras del Tranvía | 4 | 3.5 y 2 | `C04`, `R04`, `J04` |
| 5 | `05-el-puerto` | El Puerto | 5 | 4.1 | `C05`, `R05`, `J05` |
| 6 | `06-archivo-municipal` | El Archivo Municipal | **6 y 7** | 4.2 y 4.3 | `C06`, `C07`, `R06`, `R07`, `J06`, `J07` |
| 7 | `07-la-jefatura` | La Jefatura | 8 | 5 | `C08`, `R08`, `J08` |
| 8 | `08-casino-oriente` | Casino Oriente | 9 | 6 | `C09`, `R09`, `J09` |
| 9 | `09-el-ayuntamiento` | El Ayuntamiento | 10 | 7 | `C10`, `R10`, `J10` |
| 10 | `10-gran-hotel-continental` | Gran Hotel Continental | 11 | 8 | `C11`, `R11`, `J11` |
| 11 | `11-correos-y-telegrafos` | Correos y Telégrafos | 12 | 9 | `C12`, `R12`, `J12` |
| 12 | `12-barrio-de-los-gremios` | Barrio de los Gremios | 13 | 10.1 y 10.2 | `C13`, `R13`, `J13` |
| 13 | `13-torre-del-reloj` | La Torre del Reloj | 14 | 10.3 | `C14`, `R14`, `J14` |
| 14 | `14-la-maqueta` | La Maqueta | 15 | 11 | `C15`, `R15`, `J15` |
| 15 | `15-la-conservera` | La Conservera del Muelle | 16 | 13 | `C16`, `R16`, `J16` |
| ★ | `banco-central` (sin número, como `parada = "banco"`; K92 y K115) | Banco Central de Herrumbre | Proyecto final | 12 y todo | `PF1` a `PF6` |

**Consecuencia para el Archivo Municipal:** tiene dos salas (la sala «Ventanillas de consulta»,
`p06a`, con los préstamos; y la «Sala de recortes», `p06b`, con los *slices*; K10), cada una con sus
cajas, y un solo pestillo. `J06` es la caja de la sala «Ventanillas de consulta» y `J07` la caja
del distrito, como fija `sistemas-de-juego.md` (§1.2). El esquema lo admite con el campo `sala` de
cada caja y la tabla `[[cajas_de_sala]]` para `J06` (1.4, K92).

---

## 1. Esquema formal del contenido

### 1.1 Árbol de carpetas

Todo el contenido vive en `contenido/` (arquitectura §3.4). Se edita sin programar y lo valida
`cargo xtask contenido`.

```text
contenido/
├─ distritos/
│  ├─ 05-el-puerto/
│  │  ├─ distrito.toml          # metadatos, cajas con sus ranuras y variantes, caja del distrito
│  │  ├─ plan.md                # el plan del Jefe (Markdown con directivas, 1.6)
│  │  ├─ retos/
│  │  │  ├─ R05.1-el-plano-que-cambio-de-manos.toml
│  │  │  ├─ R05.2-los-numeros-se-fotocopian.toml
│  │  │  └─ ...
│  │  ├─ guiones/
│  │  │  ├─ G05-mover-string.toml
│  │  │  └─ ...
│  │  ├─ plantillas/            # retos con parámetros (1.18)
│  │  │  └─ PL05.1-cuantas-letras.toml
│  │  └─ caja-distrito/         # antes `boveda/` (K73)
│  │     └─ J05-el-contrabando-del-muelle.toml
│  └─ ...
├─ conceptos.toml               # los 148 conceptos (llaves) C00.1 a C16.10 del temario (canon d.1)
├─ malentendidos.toml           # ideas equivocadas documentadas (las tablas del temario)
├─ glosario.toml                # términos con su metáfora y su definición de una línea
├─ libro.toml                   # sección del Libro → URL en español y en inglés
├─ logros.toml                  # las 118 insignias y su regla (formato de sistemas §6.11)
├─ errores-rustc.toml           # fichas del Escribano: traducción por código y por etiqueta
├─ instantaneas/                # GENERADO por CI y versionado: lo que dijo rustc (3.6)
│  └─ 05-el-puerto/R05.1.json
└─ esquema/                     # GENERADO por `cargo xtask esquema` (no se edita a mano)
   ├─ reto.schema.json
   ├─ guion.schema.json
   └─ ...
```

Reglas del árbol:

- El nombre de cada archivo de reto empieza por su `id` seguido de un guion y un *slug* en
  minúsculas sin tildes. El validador comprueba que el prefijo coincide con el `id` de dentro.
- El *slug* puede cambiar; el `id` no (1.2).
- Codificación UTF-8 sin BOM y finales de línea LF. `.gitattributes` fuerza `eol=lf` en
  `contenido/**` para que un autor en Windows no meta `\r\n` en los programas.
- `instantaneas/` se versiona a propósito: al cambiar la versión de Rust, el *diff* de esa
  carpeta es exactamente lo que hay que revisar (3.10).

### 1.2 Identificadores

| Entidad | Formato (expresión regular) | Ejemplo | Regla de estabilidad |
|---|---|---|---|
| Distrito | `^(\d{2}-[a-z0-9-]+\|banco-central)$` | `05-el-puerto`, `banco-central` | Estable desde que se publica. La partida guarda progreso por distrito. El número es el de la parada (0 a 15); el Banco Central no lleva número de parada ni en la carpeta ni en el contenido (`banco-central`, `parada = "banco"`, 1.4, K92 y K115): el 16 queda libre para Los Muelles de la Grúa (`16-...`, temporada 2) |
| Concepto | `^C\d{2}\.\d{1,2}$` | `C05.4` | Del temario. Nunca se reutiliza un número retirado. |
| Reto | `^R\d{2}\.\d{1,3}[a-z]?$` | `R05.1`, `R06.1b` | **Inmutable.** La partida guarda intentos y cajas de Leitner por `id`. Si un reto cambia de significado, se retira y se crea otro con un número nuevo. |
| Caja del distrito | `^J\d{2}m?$` | `J05` (escribir), `J05m` (su montaje web) | Inmutable. |
| Fase del proyecto final | `^PF[1-6]$` | `PF3` | Inmutable. |
| Guion | `^G\d{2}-[a-z0-9-]+$` | `G05-mover-string` | Estable; un reto lo cita por `id`. |
| Plantilla | `^PL\d{2}\.\d{1,3}$` | `PL05.1` | Sus variantes se llaman `PL05.1~1`, `PL05.1~2`... (1.18). |
| Malentendido | `^[a-z0-9]+(-[a-z0-9]+)*$` | `mover-borra-datos` | Estable; el cuaderno del jugador los cita. |
| Insignia (`logro` en el código) | `^[a-z0-9]+(_[a-z0-9]+)*$` | `lector_de_letra_pequena` | Estable; la partida los guarda. Formato de `sistemas-de-juego.md` §6.11 |
| Término del glosario | igual que malentendido | `mover` | Estable. |

Los ejemplos de este documento usan números **a partir de 51** (`R05.51`) para no chocar con los
retos que el temario ya tiene escritos.

### 1.3 Convenciones de campo

Tipos de campo usados en las tablas de esta sección:

| Tipo | Qué es | Validación común |
|---|---|---|
| `Id` | Una cadena con el formato de 1.2 | Formato y unicidad |
| `Ref<X>` | El `id` de algo de tipo X que debe existir | Referencia cruzada |
| `TextoCorto` | Una línea, sin Markdown | Sin saltos de línea; longitud máxima indicada; sin espacios al principio ni al final |
| `TextoEnLinea` | Markdown en línea: `*cursiva*`, `**negrita**`, `` `código` ``, `[[término]]` | Sin bloques, sin enlaces externos, sin HTML |
| `TextoLargo` | Markdown con párrafos y listas cortas | Sin títulos, sin HTML, sin imágenes; longitud máxima indicada |
| `Codigo` | Programa Rust en una cadena literal TOML `'''...'''` | Ver abajo |
| `Linea` | Número de línea del `codigo`, desde 1 | Entre 1 y el número de líneas; no puede ser una línea vacía |
| `Salida` | Texto que imprime un programa, en cadena literal `'''...'''` | Ver 2.2 |
| `Enum` | Una de las palabras listadas | Valor permitido |

**Cadenas de código en TOML.** Se escriben siempre con `'''` (cadena literal multilínea): no hay
que escapar nada y las comillas y barras del código se quedan tal cual. La especificación de TOML
elimina el salto de línea que va justo detrás de `'''` al abrir, así que la primera línea del
programa es la línea 1, igual que en `rustc`. El salto de línea final del bloque forma parte del
código (un archivo Rust termina en salto de línea).

**Límites de un `Codigo`** (se amplían en 6.2):

| Regla | Valor | Qué hace el validador |
|---|---|---|
| Columnas por línea | Aviso a partir de 61; error a partir de 73 [usuario rev. 1.7] | Cuenta caracteres, no bytes |
| Líneas | Según el capítulo (temario §1.6): 8, 15, 25, 35; cajas del distrito 60 | Error si se pasa |
| Identificadores | ASCII, `snake_case` para variables y funciones (sin tildes ni eñes) | Error con la lista de identificadores culpables |
| Tabuladores | Prohibidos | Error |
| Caracteres fuera del plano básico de Unicode (emoji) | Prohibidos | Error: CodeMirror cuenta en UTF-16 y las columnas dejarían de coincidir (4.9 de la arquitectura) |
| Formato | El de `rustfmt` con `max_width = 72`, edición 2024 | Error si `rustfmt --check` cambia algo, salvo `rustfmt = false` justificado |

### 1.4 `distrito.toml`

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` | sí | Coincide con el nombre de la carpeta |
| `parada` | entero 0-15 o el texto `"banco"` | sí | Único. El Banco Central es `"banco"` (en el núcleo, `Parada::Banco`; se dibuja ★): el 16 queda para Los Muelles de la Grúa de la temporada 2 (canon c.5, K92) |
| `nombre` | `TextoCorto` ≤ 32 | sí | El de la dirección creativa §2.2 |
| `capitulos_libro` | lista de `Ref<libro>` | sí | Existen en `libro.toml` |
| `capitulos_temario` | lista de enteros 0-16 | sí | Sin repetir entre distritos |
| `conceptos` | lista de `Ref<concepto>` | sí | Todos los conceptos de esos capítulos del temario, sin faltar ninguno |
| `etapa_relacionada` | `TextoCorto` | no | Existe `examples/<etapa>.rs` (lo comprueba `xtask`) |
| `plan` | ruta | sí | El plan del Jefe (`plan.md`). Existe y pasa la validación de 1.6 |
| `desbloqueo` | tabla `{ tras = [Ref<distrito>] }` | sí | Sin ciclos; el 0 tiene `tras = []` |
| `pestillo` | `TextoCorto` ≤ 28 | sí (salvo el Banco) | Texto grabado en el pestillo que retira (dirección creativa §4.9) |
| `insignia` | `Ref<logro>` | sí | La insignia de terminar el distrito (formato de `sistemas-de-juego.md` §6.11) |
| `[[cajas]]` | lista de tablas | sí | 3 de clase `obligatoria` (3 por sala en el Archivo) y como mucho 1 `blindada` (sistemas de juego §1.2; K09); ver abajo |
| `[caja_del_distrito]` | tabla | sí | Ver abajo |
| `[[cajas_de_sala]]` | lista de tablas | solo en el Archivo | Las cajas de sala que no retiran pestillo, como `J06`: `sala`, `reto`, `montaje` y `retira_pestillo = false`. La caja del distrito (`J07`) sigue en `[caja_del_distrito]` (K92) |

Cada `[[cajas]]`:

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` corto | sí | Único en el distrito; aparece en la ruta `/distrito/[id]/caja/[caja]` |
| `nombre` | `TextoCorto` ≤ 40 | sí | Título de frase (no «Caja 1»). En la placa y en el título de la ventana va detrás del tipo y su contador: «Caja fuerte 2 de 4: La aduana del muelle» (K92, K24) |
| `aspecto` | `Enum`: `hucha`, `caja_fuerte`, `caja_blindada` | sí | Fija el arte de la cerradura |
| `clase` | `Enum`: `obligatoria`, `blindada` | sí | La caja blindada es opcional y da más botín (K09) |
| `sala` | `Enum`: `p06a`, `p06b` | solo en el Archivo | Las dos salas del Archivo Municipal: «Ventanillas de consulta» (`p06a`) y «Sala de recortes» (`p06b`) (K10) |
| `intercaladas` | entero 0 a 2 | no (0) | Ruedas de paradas anteriores que el núcleo añade al jugar (desde la parada 6; sistemas de juego §3.1) |
| `ranuras` | lista de tablas en línea | sí: 4 a 6 (blindada: 6) | Ver abajo |

Cada ranura: `concepto` (`Ref<concepto>`), `nivel` (`N1`, `N2`, `N3`) y `variantes` (lista de
`Ref<reto>`, **al menos 2**). Validación: cada variante tiene ese concepto como **principal**,
ese nivel y plataforma web (salvo en cajas de escritorio); un reto aparece en una sola ranura de
todo el juego; aviso si todas las variantes de una ranura son del mismo tipo (sistemas de juego
§3.1 prefiere que la variante tras un fallo sea de **otro tipo**); aviso si el reparto de niveles
de la caja se aleja más de 15 puntos de la curva del temario (§6.5).

`[caja_del_distrito]`:

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `reto` | `Ref<reto>` de tipo `escribir` (escritorio) | sí desde `J03`; no en `J00` a `J02` | Existe. `J00` a `J02` son siempre de montaje, también en escritorio (K98) |
| `montaje` | `Ref<reto>` de tipo `montaje` (web y, sin taller, escritorio) | sí | Existe; usa el mismo programa que `reto` (1.14) |

Ejemplo (todos los `id` son de este documento, del 51 en adelante; R05.51, R05.52 y R05.53 están
escritos en 1.12 y 1.13, los demás solo ilustran el reparto):

```toml
# contenido/distritos/05-el-puerto/distrito.toml
id = "05-el-puerto"
parada = 5
nombre = "El Puerto"
capitulos_libro = ["4.1"]
capitulos_temario = [5]
conceptos = ["C05.1", "C05.2", "C05.3", "C05.4", "C05.5", "C05.6", "C05.7", "C05.8", "C05.9"]
etapa_relacionada = "etapa07_struct_caja"
plan = "plan.md"
desbloqueo = { tras = ["04-cocheras-del-tranvia"] }
pestillo = "Una llave, un dueño"
insignia = "una_llave_un_dueno"

[[cajas]]
id = "consigna"
nombre = "La consigna del muelle"
aspecto = "hucha"
clase = "obligatoria"
ranuras = [
    { concepto = "C05.1", nivel = "N1", variantes = ["R05.56", "R05.57"] },
    { concepto = "C05.4", nivel = "N1", variantes = ["R05.58", "R05.59"] },
    { concepto = "C05.8", nivel = "N2", variantes = ["R05.51", "R05.60"] },
    { concepto = "C05.7", nivel = "N2", variantes = ["R05.53", "R05.61"] },
]

[[cajas]]
id = "aduana"
nombre = "La aduana del muelle"
aspecto = "caja_fuerte"
clase = "obligatoria"
ranuras = [
    { concepto = "C05.6", nivel = "N1", variantes = ["R05.62", "R05.63"] },
    { concepto = "C05.4", nivel = "N2", variantes = ["R05.64", "R05.65"] },
    { concepto = "C05.5", nivel = "N2", variantes = ["R05.66", "R05.67"] },
    { concepto = "C05.9", nivel = "N2", variantes = ["R05.68", "R05.69"] },
    { concepto = "C05.5", nivel = "N3", variantes = ["R05.52", "R05.70"] },
]

# ... la tercera caja obligatoria y la caja blindada, igual

[caja_del_distrito]
reto = "J05"
montaje = "J05m"
```

### 1.5 Catálogos

#### `conceptos.toml`

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` | sí | Formato `C00.0`; único |
| `nombre` | `TextoEnLinea` ≤ 80 | sí | El texto del temario |
| `distrito` | `Ref<distrito>` | sí | El distrito que lo enseña |
| `libro` | `Ref<libro>` | sí | |
| `llave` | `TextoCorto` ≤ 28 | sí | Nombre de la llave en el llavero («Entregar la llave») |
| `glosario` | lista de `Ref<termino>` | no | |
| `prerrequisitos` | lista de `Ref<concepto>` | no | Sin ciclos |
| `guion` | `Ref<guion>` | sí | El guion canónico de la llave: lo usa la lámina de los retos sin `guion` propio (1.7, K96) |

```toml
[[concepto]]
id = "C05.4"
nombre = "Mover al asignar (`let b = a;`)"
distrito = "05-el-puerto"
libro = "4.1"
llave = "Entregar la llave"
glosario = ["mover", "ownership"]
prerrequisitos = ["C05.3"]
```

#### `malentendidos.toml`

Sale de las tablas «Concepciones erróneas» de cada capítulo del temario. Cada opción incorrecta
de cada reto apunta a uno: así el núcleo detecta un malentendido repetido (temario §6.6) y
programa un par de contraste.

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` | sí | Único |
| `concepto` | `Ref<concepto>` | sí | |
| `descripcion` | `TextoEnLinea` ≤ 140 | sí | Empieza por «Cree que» o «Supone que»: describe la idea, no al jugador |
| `cuaderno` | `TextoEnLinea` ≤ 140 | sí | Lo que se apunta en el Cuaderno si se repite («Ojo: dos veces has supuesto que...») |
| `contraste` | lista de `Ref<reto>` (2) | no | Par de contraste que se programa al repetirse |

```toml
[[malentendido]]
id = "mover-borra-datos"
concepto = "C05.4"
descripcion = "Cree que mover un `String` borra o copia las letras de la consigna."
cuaderno = "Mover solo cambia quién tiene la llave: las letras no se tocan."
contraste = ["R05.1", "R05.2"]
```

#### `glosario.toml`

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` | sí | Único; es lo que se escribe entre `[[` y `]]` en los textos |
| `termino` | `TextoCorto` ≤ 32 | sí | Como se escribe en la interfaz (dirección creativa §9.3) |
| `original` | `TextoCorto` | no | Término en inglés (se oculta si el ajuste «Mostrar términos en inglés» está apagado) |
| `metafora` | `TextoCorto` ≤ 40 | no | «entregar la llave» |
| `definicion` | `TextoEnLinea` ≤ 120 | sí | Una línea, sin la propia palabra definida |
| `libro` | `Ref<libro>` | no | |
| `distrito` | `Ref<distrito>` | sí | Donde aparece por primera vez; el validador avisa si se usa antes |

```toml
[[termino]]
id = "mover"
termino = "mover"
original = "move"
metafora = "entregar la llave"
definicion = "Pasar la propiedad de un valor a otra variable."
libro = "4.1"
distrito = "05-el-puerto"
```

#### `libro.toml`

Las URL del Libro se escriben en un solo sitio. Un reto o un plan del Jefe citan la sección (`"4.1"`)
y el juego construye el enlace.

```toml
[[seccion]]
id = "4.1"
titulo = "¿Qué es el ownership?"
es = "https://book.rustlang-es.org/ch04-01-what-is-ownership.html"
en = "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html"
```

La web de la traducción española bloquea las peticiones automáticas (temario §8.3), así que la
comprobación de enlaces no va en cada *push*: `cargo xtask enlaces` se lanza a mano una vez al
mes y lo que no responda se revisa en un navegador. **[sin verificar: cada URL en español]**

### 1.6 El plan del Jefe: Markdown con directivas

Arquitectura §4.6 fija dos extensiones (`:::visual id` y `[[término]]`). Aquí se completa el
formato. `xtask` convierte el archivo en un **árbol tipado** con `pulldown-cmark` (no en HTML)
y la interfaz pinta cada nodo con su componente.

**Cabecera:** el archivo empieza con un bloque TOML entre dos líneas `+++`.

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `titulo` | `TextoCorto` ≤ 48 | sí | |
| `personaje` | `Enum`: `jefe` | sí | El plan lo da siempre el Jefe (dirección creativa §2.6) |
| `libro` | lista de `Ref<libro>` | sí | |
| `minutos` | entero 3-10 | sí | Lectura estimada; el validador avisa si el texto da más de 180 palabras por minuto declarado |

**Directivas de bloque** (empiezan con `:::` al principio de la línea):

| Directiva | Forma | Qué pinta | Reglas |
|---|---|---|---|
| `:::pantalla Título` | Hoja (una línea) | Empieza una pantalla del plan («2 de 5») | Entre 4 y 8 pantallas; ≤ 120 palabras por pantalla (90 segundos de lectura, temario §1.1) |
| `:::dialogo jefe` ... `:::` | Contenedor | Bocadillo con retrato del personaje | `jefe`, `reme`, `tuerto`, `palanca`, `montero`, `escribano`; el Escribano habla de usted y el resto tutea (lo avisa el validador si detecta «usted» fuera del Escribano) |
| `:::visual G05-mover-string` | Hoja | Lámina con manivela incrustada | El guion existe; opcional `paso=3` para abrirla en un paso |
| `:::pregunta R05.51` | Hoja | Micro-pregunta incrustada | El reto existe, es de nivel N1 y de la web; una cada 2 o 3 pantallas (temario §1.1) |
| `:::regla` ... `:::` | Contenedor | «La regla en una frase» | Obligatoria, una por plan, ≤ 12 palabras |
| `:::escribano` ... `:::` | Contenedor | «Qué vigilará el Escribano» | Obligatoria, una por plan |
| `:::simplificado` ... `:::` | Contenedor | Sello «Simplificado» con lo que se deja fuera | Obligatorio si el plan simplifica algo (dirección creativa §6.1) |
| `:::cuaderno` ... `:::` | Contenedor | Nota que se copia al Cuaderno del jugador | ≤ 40 palabras |
| `:::libro 4.1` | Hoja | «Leer más en el Libro: 4.1 ¿Qué es el ownership?» | Existe en `libro.toml` |
| `:::ferro objetivo` | Hoja | Ferro camina y señala el elemento con ese `id` | Solo la primera vez que aparece una lámina de un tipo |

**En línea:** `[[mover]]` o `[[mover|entregar la llave]]` enlaza al glosario con una etiqueta de
equipaje accesible.

**Bloques de código:** todos se verifican. La etiqueta del bloque dice qué debe pasar:

| Etiqueta | Qué comprueba CI |
|---|---|
| ` ```rust compila ` | Programa completo que compila sin avisos |
| ` ```rust salida ` + bloque ` ```text ` inmediatamente después | Compila, se ejecuta y la salida es exactamente el bloque `text` |
| ` ```rust no-compila E0382@5 ` | No compila y los errores son exactamente esos (varios: `E0382@5 E0505@4`) |
| ` ```rust panico ` | Compila y entra en pánico al ejecutar |
| ` ```rust fragmento ` | Trozo sin `fn main`: CI lo envuelve en `fn main() { ... }` con `#![allow(unused)]` y comprueba que compila. Se usa para ejemplos de dos o tres líneas |

Un bloque de código sin etiqueta es un error de validación.

Ejemplo de plan del Jefe (recortado a tres pantallas):

````markdown
+++
titulo = "Una llave, un dueño"
personaje = "jefe"
libro = ["4.1"]
minutos = 6
+++

:::pantalla Esta noche, en el Puerto

:::dialogo jefe
En el puerto, cada taquilla tiene una sola llave. Una. Ni copias de feria.
:::

Las letras de un `String` viven en la [[monticulo|consigna del puerto]]. En la
[[pila|bandeja]] de tu función solo está la llave.

:::visual G05-mover-string paso=2

:::pantalla Entregar la llave

:::dialogo jefe
Si le das la llave a otro, la taquilla ya no es tuya. Puedes acordarte del número,
pero no abrirla.
:::

```rust fragmento
let botin = String::from("lingotes"); // botin tiene la llave
let maleta = botin;                   // ahora la tiene maleta
```

El Libro lo llama [[mover]]: no se copia nada, cambia quién manda.

:::pregunta R05.51

:::pantalla La regla

:::regla
Una llave, un dueño.
:::

:::escribano
Que nadie intente abrir con una llave que ya entregó.
:::

:::libro 4.1
````

### 1.7 Cabecera común de un reto

Todos los tipos comparten estos campos. Los propios de cada tipo van en una tabla con el nombre
del tipo (1.12).

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` | sí | 1.2 |
| `tipo` | `Enum` (14 tipos, tabla 1.12) | sí | Debe existir la tabla con ese nombre y ninguna otra de tipo |
| `titulo` | `TextoCorto` 3-48 | sí | Título de frase; sin punto final |
| `nivel` | `Enum`: `N1`, `N2`, `N3`, `J` | sí | Temario §3.3 |
| `conceptos` | lista de `Ref<concepto>`, 1 a 3 | sí | El primero es el **principal**, el de la ranura; los demás son **secundarios**. Un acierto sube todas las llaves del reto con las mismas reglas [usuario FP13, regla 1; sistemas §4.7]. Un fallo o «No lo sé todavía» no baja las secundarias, pero adelanta su repaso a mañana [usuario rev. 1.4, canon K130] |
| `plataformas` | lista de `Enum`: `web`, `escritorio` | no (ambas) | `encargo` solo `escritorio`; `escribir` solo `escritorio`, salvo los retos «escribir con red» de las paradas 0 a 4 (`[escribir] red = true`), que van en las dos (K81) |
| `estado` | `Enum`: `borrador`, `revisado`, `publicado`, `retirado` | sí | El empaquetado de la web solo incluye `publicado` (y `revisado` en la versión de pruebas) |
| `revision` | entero ≥ 1 | no (1) | Se sube cuando cambia algo que afecta a la respuesta; el núcleo descarta el historial de intentos de ese reto, no el del concepto |
| `personaje` | `Enum`: `jefe`, `reme`, `tuerto`, `palanca`, `montero` | no (`jefe`) | Quién plantea el reto; `palanca` marca un «desastre del Palanca» |
| `etiquetas` | lista de `TextoCorto` | no | Para insignias y estadísticas (p. ej. `option-sin-unwrap`) |
| `enunciado` | `TextoEnLinea` ≤ 280 | sí | Una pregunta clara; termina en `?` o en `:` |
| `codigo` | `Codigo` | según el tipo | Programa completo (D3), que es `src/main.rs`; puede llevar marcadores `@@` solo en los tipos que los usan |
| `[[archivo]]` | lista de tablas `{ ruta, contenido }` | no | Archivos adicionales del programa (`ruta = "src/tienda.rs"`, `contenido = '''...'''`). CI los escribe todos en la carpeta temporal junto a `src/main.rs` y el taller acepta varios archivos del jugador; si hay un `src/lib.rs`, se compila primero como biblioteca y después el binario con `--extern` (K82; 3.3 y 5.4) |
| `guion` | `Ref<guion>` | no, salvo en los N2 y N3 de las paradas 5 y 6, y en los de cintas de la 13 (C14.1, C14.2 y los N3 de C14.3), donde CI lo exige | El guion debe usar este mismo código, byte a byte. **Sin `guion`**, la lámina usa el guion canónico del concepto principal (campo `guion` de `conceptos.toml`), sin sincronía de líneas y con el sello «Simplificado»; los rayos X solo resaltan líneas (K96) |
| `libro` | `Ref<libro>` | sí | Enlace de la explicación y de la ficha |
| `explicacion` | `TextoLargo` ≤ 900 caracteres | sí | Se muestra siempre (D9 del temario); explica el porqué, no repite el enunciado |
| `tiempo_estimado` | segundos | no | Lo usa `xtask estadisticas` (7.5) |
| `[verificacion]` | tabla | sí, salvo en `elegir_tipo` (se genera), `traza`, `leer_ficha` y `senalar` (la heredan de su guion o reto) y `encargo` (la da la etapa) | 1.8 |
| `[[pistas]]` | 3 tablas | sí | 1.9 |

### 1.8 La tabla `[verificacion]`: lo que dirá `rustc`

Es la afirmación central del reto. CI compila `codigo` (con los marcadores sustituidos por su
contenido inicial o por la respuesta canónica, según el tipo) y comprueba cada campo.

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `resultado` | `Enum`: `compila`, `no_compila`, `panico`, `pruebas_pasan`, `pruebas_fallan` | sí | Lo que pasa de verdad |
| `errores` | lista de `{ codigo, linea }` | si `no_compila` | **Conjunto exacto** de errores: ni falta ni sobra ninguno. `codigo` es `E` + 4 cifras, el nombre de un *lint* que deniega (`arithmetic_overflow`) o `sintaxis`. `linea` es la línea de la marca `^^^` principal |
| `avisos` | lista de nombres de *lint* | no (`[]`) | Conjunto exacto de avisos: si `rustc` da un aviso no declarado, CI falla (2.5) |
| `salida` | `Salida` | si `compila` o `panico` | Salida estándar exacta tras normalizar (2.2). En `panico`, lo impreso antes del pánico |
| `panico` | `{ linea, mensaje }` | si `panico` | Línea de `panicked at src/main.rs:L:C` y mensaje (segunda línea) |
| `entrada` | `Salida` | no | Lo que se escribe por la entrada estándar |
| `argumentos` | lista de `TextoCorto` | no | Argumentos de la línea de órdenes |
| `determinista` | booleano | no (`true`) | CI ejecuta 3 veces y exige la misma salida (3.5) |
| `rustfmt` | booleano | no (`true`) | `false` solo con `motivo_formato` |
| `motivo_formato` | `TextoCorto` | si `rustfmt = false` | P. ej. «El reto trata del punto y coma que falta» |

### 1.9 Pistas: la escalera del Tuerto

Tres peldaños obligatorios, en este orden, escritos a mano para cada reto (temario §4.2). Los
nombres y lo que da cada peldaño son los del canon (b.5 y d.5): estetoscopio, rayos X y chuleta.
**Ninguna pista da la solución ni elimina opciones** (K31) y la chuleta **no tiene remate**: quien
quiere ver la solución usa «No lo sé todavía» (K32).

En la interfaz, los botones son «Usar el estetoscopio», «Mirar con rayos X» y «Ver la chuleta»
(canon b.9); «Escuchar la cerradura» es solo la frase del Tuerto, no el nombre de la pista. En el
TOML se escribe `estetoscopio`. Lo que el Tuerto se lleva del botín de la rueda lo fija
`sistemas-de-juego.md` (§3.9; canon d.5).

| Peldaño | `herramienta` | Qué da | Campos que puede usar |
|---|---|---|---|
| 1 | `estetoscopio` | Qué concepto está en juego y una pregunta guía | `texto` |
| 2 | `rayos_x` | Dónde mirar: resalta líneas y abre la lámina justo antes de la línea conflictiva | `texto`, `lineas`, `paso_guion` |
| 3 | `chuleta` | Un ejemplo **parecido, no igual**, resuelto y comentado (en los retos de escribir, pseudocódigo en español). Nunca el remate de este reto ni descartar opciones | `texto`, `codigo` + `salida` |
| aparte | `silenciador` | Se pone **antes** de probar: si la combinación falla, no se enciende piloto y la rueda vuelve con otra variante (K30) | No es una pista de texto: lo gestiona la mecánica (sistemas §3.10; canon d.5) |

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `herramienta` | `Enum`: `estetoscopio`, `rayos_x`, `chuleta` | sí | Exactamente una de cada, en ese orden |
| `texto` | `TextoEnLinea` ≤ 200 | sí | No contiene la respuesta literal (el validador busca la respuesta canónica dentro del texto del estetoscopio y del rayos X y falla si la encuentra) |
| `lineas` | lista de `Linea` | no | Solo `rayos_x` |
| `paso_guion` | entero | no | Solo `rayos_x`; el reto debe tener `guion` y el paso debe existir y no pasar de la línea decisiva |
| `codigo` | `Codigo` | no | Solo `chuleta`: **un caso parecido, no igual** (el validador compara fichas y falla si coincide con el código del reto en más de un 80 %) |
| `salida` | `Salida` | si hay `codigo` | CI compila y ejecuta la chuleta como cualquier otro código |

El campo `descarta` de la versión anterior de esta sección **no existe**: el canon prohíbe que una
pista elimine opciones (K31).

### 1.10 Explicación y respuesta a cada error

- `explicacion` (cabecera) es el bloque 2 del panel de resultado (temario §1.3): el porqué.
- Cada opción, ficha, combinación o salida incorrecta conocida lleva `malentendido` (referencia)
  y `feedback` (`TextoEnLinea` ≤ 280): el bloque 3 del panel, «por qué tentaba tu opción». El
  `feedback` empieza reconociendo la lógica de quien eligió eso («Tiene sentido: con números
  funcionaría así») y termina con la regla.
- Las opciones correctas pueden llevar `al_acertar` (`TextoEnLinea` ≤ 160): la frase del porqué al
  acertar (temario T01). Antes se llamaba `refuerzo`; cambió para no confundirlo con el refuerzo de
  Reme (canon K121).
- Las respuestas válidas pero no ideales llevan `nota` (`TextoEnLinea` ≤ 200): cuentan como
  acierto y la nota explica qué sería mejor.

### 1.11 Enlaces al Libro

- La cabecera lleva `libro = "4.1"` y el plan del Jefe `:::libro 4.1`. Ningún texto lleva una URL del
  Libro escrita a mano.
- La ficha del Escribano enlaza además el índice oficial de errores para su código:
  `https://doc.rust-lang.org/error_codes/E0382.html` (patrón fijo; lo comprueba
  `xtask enlaces`).

### 1.12 Los tipos de reto

Los 14 tipos del temario (§4), con el valor de `tipo` que se escribe en el TOML. Los diez que
pide este documento se especifican campo a campo con un ejemplo completo; los cuatro restantes
(traza, leer la ficha del Escribano, señalar y encargo) van resumidos en 1.13 porque **derivan su respuesta**
de un guion o de una instantánea y casi no tienen campos propios.

| Temario | `tipo` | Web | Escritorio | Marcadores en `codigo` | De dónde sale la respuesta correcta |
|---|---|---|---|---|---|
| T01 | `opcion_multiple` | sí | sí | no | La opción marcada `correcta` |
| T02 | `predecir_salida` | sí | sí | no | `verificacion.salida` (la real) |
| T03 | `compila` | sí | sí | no | `verificacion.resultado` y `verificacion.errores` (los reales) |
| T04 | `hueco` | sí | sí | `@@id@@` | Lista de aceptadas (cada una compilada) |
| T05 | `ordenar` | sí | sí | no | El orden de `codigo` y los grupos libres (todos compilados) |
| T06 | `arreglar` | sí | sí | `@@id:texto@@` | Arreglos aceptados (compilados) o compilación real en escritorio |
| T07 | `elegir_tipo` | sí | sí | no (se genera) | Clasificación de cada tipo por fila (todas compiladas) |
| T08 | `encontrar_bug` | sí | sí | no | Líneas culpables + arreglos (compilados y ejecutados) |
| T09 | `completar_match` | sí | sí | `@@id@@` | Tabla de resultados de toda la paleta (compilada) |
| T10 | `traza` | sí | sí | no | El guion citado |
| T11 | `leer_ficha` (K19) | sí | sí | no | La instantánea del reto citado |
| T12 | `senalar` | sí | sí | no | El guion citado o líneas declaradas |
| T13 | `escribir` | solo «con red», en las paradas 0 a 4 (K81) | sí | no | Pruebas ocultas en el taller; «con red», los programas aceptados de `[escribir]` (1.12, T13) |
| T14 | `encargo` | no | sí | no | Compilación de una etapa de `examples/` |
| Caja del distrito en la web | `montaje` | sí | sí | no | Los retos que encadena (1.14) |

En los ejemplos, los comentarios `#` explican el campo; no hacen falta en los archivos reales.
Todos los programas de los ejemplos se compilaron y ejecutaron con `rustc 1.100.0`, edición 2024,
como `src/main.rs` de un *crate* llamado `golpe` **[verificado]** (registro en la
[sección 11](#11-registro-de-verificación)).

#### T01. Opción múltiple (`opcion_multiple`)

Qué entrena: reconocer un concepto con código delante. El riesgo del tipo es que se acierte por
descarte; por eso cada distractor es un malentendido real y las opciones tienen longitudes
parecidas (6.4).

| Campo de `[opcion_multiple]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `varias` | booleano | no (`false`) | Si `true`, se marcan casillas y solo puntúa si se marcan todas las correctas y ninguna más |
| `orden_fijo` | booleano | no (`false`) | Por defecto el núcleo baraja con la semilla de la partida; `true` para opciones con orden natural (números crecientes) |
| `[[opcion_multiple.opciones]]` | 3 o 4 tablas | sí | Textos distintos entre sí; ≤ 90 caracteres; aviso si la correcta es la más larga y supera en un 40 % la media de las demás |
| `.texto` | `TextoEnLinea` | sí | Prohibido «todas las anteriores», «ninguna de las anteriores» |
| `.correcta` | booleano | no | Exactamente una `true` (o al menos una si `varias`) |
| `.al_acertar` | `TextoEnLinea` ≤ 160 | si correcta | |
| `.malentendido` + `.feedback` | `Ref` + `TextoEnLinea` | si incorrecta | |

Qué comprueba CI: que `codigo` hace lo que dice `[verificacion]`. Las opciones son afirmaciones en
lenguaje natural y no se pueden compilar: por eso este tipo exige revisión humana (6.6) y, cuando
una opción afirma un comportamiento, un guion o un programa de apoyo que lo demuestre.

```toml
# contenido/distritos/05-el-puerto/retos/R05.51-cuantas-veces-se-vacia.toml
id = "R05.51"
tipo = "opcion_multiple"
titulo = "¿Cuántas veces se vacía la taquilla?"
nivel = "N2"
conceptos = ["C05.8", "C05.4"]
estado = "revisado"
enunciado = "Al terminar `main`, ¿cuántas veces se libera la memoria de las letras «lingotes»?"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{maleta}");
}
'''
libro = "4.1"
explicacion = """
La taquilla tiene **una sola llave**. En la línea 3 la llave pasa de `botin` a `maleta`: eso es
[[mover]]. Al llegar a la `}` de la línea 5, Rust vacía las taquillas de las variables que
**todavía tienen llave**. `botin` ya no la tiene; `maleta`, sí. Una sola liberación, en un punto
exacto que decide el compilador: así Rust nunca libera dos veces la misma memoria y no necesita
un barrendero que pase de vez en cuando.
"""

[verificacion]
resultado = "compila"
salida = '''
lingotes
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "Escucha: esto va de **quién tiene la llave** cuando se cierra la `}`."

[[pistas]]
herramienta = "rayos_x"
texto = "Mira la línea 3. Después de ella, ¿quién guarda la llave de la taquilla?"
lineas = [3, 5]

[[pistas]]
herramienta = "chuleta"
texto = "Solo vacía su taquilla quien conserva la llave al cerrar la `}`."

[opcion_multiple]
varias = false

[[opcion_multiple.opciones]]
texto = "Una vez, al cerrar la `}` de la línea 5"
correcta = true
al_acertar = "Eso es: una llave, un dueño, una sola liberación."

[[opcion_multiple.opciones]]
texto = "Dos veces: una por `botin` y otra por `maleta`"
malentendido = "doble-liberacion"
feedback = "Tiene lógica si piensas que cada variable vacía «su» taquilla. Pero solo hay una taquilla y una llave: `botin` la entregó en la línea 3."

[[opcion_multiple.opciones]]
texto = "Una vez, en la línea 3, al mover la llave"
malentendido = "mover-borra-datos"
feedback = "Mover no vacía nada: solo cambia quién tiene la llave. Las letras siguen en la taquilla y `maleta` las imprime en la línea 4."

[[opcion_multiple.opciones]]
texto = "Ninguna: se recoge cuando termina el programa"
malentendido = "liberacion-diferida"
feedback = "En otros lenguajes pasa un recolector de basura cuando le parece. En Rust la liberación tiene sitio fijo: la `}` del ámbito del dueño."
```

#### T02. Predecir la salida (`predecir_salida`)

Qué entrena: leer código como lo ejecuta el ordenador, línea a línea.

| Campo de `[predecir_salida]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `modo` | `Enum`: `escribir`, `elegir` | sí | `elegir` en N1; `escribir` en N2 y N3 |
| `[[predecir_salida.candidatas]]` | 2 o 3 tablas | si `elegir` | Cada una: `salida` (distinta de la real tras normalizar), `malentendido`, `feedback` |
| `[[predecir_salida.conocidas]]` | tablas | no | Salidas escritas típicas con su `malentendido` y `feedback` propios; si el jugador escribe una de ellas, recibe ese texto en vez del genérico |
| `mostrar_espacios` | booleano | no (`false`) | `true` cuando importan los espacios (formato con `{:>5}`): la caja de respuesta dibuja cada espacio con un punto medio tenue |

Si `verificacion.resultado = "panico"`, la respuesta es «lo impreso antes» más la casilla «Se
detiene con un error al ejecutar»; en N2 hay que elegir además el mensaje de la inspectora entre
tres.

```toml
# contenido/distritos/01-barrio-de-los-casilleros/retos/R01.51-la-etiqueta-repetida.toml
id = "R01.51"
tipo = "predecir_salida"
titulo = "La etiqueta repetida"
nivel = "N2"
conceptos = ["C01.6", "C01.7"]
estado = "revisado"
enunciado = "Escribe exactamente lo que aparece en la pantalla:"
codigo = '''
fn main() {
    let botin = 5;
    {
        let botin = botin * 2;
        println!("Dentro: {botin}");
    }
    println!("Fuera: {botin}");
}
'''
libro = "3.1"
explicacion = """
La línea 4 no cambia el casillero de la línea 2: pone **la misma etiqueta en un casillero nuevo**
([[sombreado]]). Dentro del bloque, `botin` es el casillero nuevo (10). Al cerrar la `}` de la
línea 6, ese casillero desaparece y vuelve a verse el de fuera, que sigue valiendo 5.
"""

[verificacion]
resultado = "compila"
salida = '''
Dentro: 10
Fuera: 5
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "¿La línea 4 cambia un casillero que ya existe o crea uno nuevo?"

[[pistas]]
herramienta = "rayos_x"
texto = "Fíjate en dónde empieza y dónde termina el bloque de las líneas 3 a 6."
lineas = [3, 6]

[[pistas]]
herramienta = "chuleta"
texto = "Un caso parecido, ya resuelto:"
codigo = '''
fn main() {
    let precio = 3;
    {
        let precio = precio + 1;
        println!("{precio}");
    }
    println!("{precio}");
}
'''
salida = '''
4
3
'''

[predecir_salida]
modo = "escribir"

[[predecir_salida.conocidas]]
salida = '''
Dentro: 10
Fuera: 10
'''
malentendido = "sombreado-modifica-original"
feedback = "Tiene sentido si `let botin = ...` cambiara el casillero de fuera. Pero `let` siempre crea uno nuevo, y el nuevo desaparece en la `}`."

[[predecir_salida.conocidas]]
salida = '''
Dentro: {botin}
Fuera: {botin}
'''
malentendido = "llaves-de-formato-se-imprimen"
feedback = "`{botin}` dentro de las comillas de `println!` no se imprime tal cual: se sustituye por el valor del casillero."
```

#### T03. ¿Compila? (`compila`)

Qué entrena: «ser el Escribano», la habilidad que más acelera aprender Rust (temario T03). Dos
pasos: «Compila» o «No compila» y, después, el motivo (si no compila) o la salida (si compila).

| Campo de `[compila]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `pide_linea` | booleano | no (`false`) | En N3, el jugador señala además la línea de la marca `^^^`; se compara con la línea del primer error |
| `[[compila.motivos]]` | 3 o 4 tablas | si `no_compila` | Una con `correcto = true`; el resto con `malentendido` y `feedback` |
| `[[compila.salidas]]` | 2 o 3 tablas | sí | Lo que se ofrece si el jugador dice «Compila». Si el programa compila, una lleva `correcta = true` y su `salida` debe ser la real; si no compila, todas son incorrectas y sirven para diagnosticar el malentendido |

```toml
# contenido/distritos/06-archivo-municipal/retos/R06.51-dos-pases-de-obra.toml
id = "R06.51"
tipo = "compila"
titulo = "Dos pases de obra sobre el mismo plano"
nivel = "N2"
conceptos = ["C06.3", "C06.2"]
estado = "revisado"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
    let mut plano = String::from("planta baja");
    let pase_a = &mut plano;
    let pase_b = &mut plano;
    pase_a.push_str(", torre norte");
    pase_b.push_str(", torre sur");
    println!("{plano}");
}
'''
libro = "4.2"
explicacion = """
Un [[referencia|pase de obra]] (`&mut`) deja entrar y cambiar el contenido, y solo puede haber
**uno vivo** a la vez. `pase_a` nace en la línea 3 y se usa por última vez en la 5; `pase_b` nace
en la 4, cuando `pase_a` todavía está vivo. El Escribano lo para (E0499) porque dos obras a la
vez en el mismo plano podrían pisarse. Arreglo: termina de usar `pase_a` antes de crear `pase_b`.
"""

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0499", linea = 4 }]

[[pistas]]
herramienta = "estetoscopio"
texto = "Escucha: esto va de **pases de obra**. ¿Cuántos puede haber vivos a la vez?"

[[pistas]]
herramienta = "rayos_x"
texto = "Sigue a `pase_a`: ¿en qué línea se usa por última vez? ¿Nace `pase_b` antes o después?"
lineas = [3, 4, 5]

[[pistas]]
herramienta = "chuleta"
texto = "Si las líneas 4 y 5 cambiaran de sitio, `pase_a` terminaría antes de que naciera `pase_b`."

[compila]
pide_linea = false

[[compila.motivos]]
texto = "Hay dos pases de obra vivos a la vez sobre `plano`"
correcto = true

[[compila.motivos]]
texto = "Un `String` no se puede modificar después de crearlo"
malentendido = "string-inmutable"
feedback = "Un `String` sí puede crecer si su dueña es `mut`, como aquí. El problema no es cambiarlo, sino quién lo cambia y cuándo."

[[compila.motivos]]
texto = "Faltan `mut` en `pase_a` y en `pase_b`"
malentendido = "mut-en-la-variable-del-pase"
feedback = "El permiso de obra ya está en `&mut`. `pase_a` no necesita `mut` porque nunca se le asigna otro pase."

[[compila.salidas]]
salida = '''
planta baja, torre norte, torre sur
'''
malentendido = "obras-seguidas-no-chocan"
feedback = "Tiene sentido: las dos escrituras van una detrás de otra. Pero cuenta cuándo **nace** cada pase y cuándo se usa por última vez: se solapan."

[[compila.salidas]]
salida = '''
planta baja, torre sur
'''
malentendido = "segundo-pase-pisa"
feedback = "El segundo pase no borra lo que escribió el primero. Y de todas formas el Escribano no deja llegar a ejecutar: no compila."
```

#### T04. Rellenar el hueco (`hueco`)

Qué entrena: producir la pieza justa (un tipo, una expresión, un signo).

| Campo de `[hueco]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `modo` | `Enum`: `escribir`, `fichas` | sí | `fichas` en N1 (y en móvil si el jugador lo elige) |
| `fichas` | lista de `TextoCorto` | si `fichas` | Incluye todas las aceptadas y 1 o 2 fichas trampa, que deben estar en `incorrectas` |
| `enlazados` | booleano | no (`false`) | Si `true`, los huecos se juzgan juntos con `[[hueco.soluciones]]` |
| `[[hueco.huecos]]` | 1 a 3 tablas | sí | Una por marcador `@@id@@`, en el orden en que aparecen |
| `.id` | `Id` corto | sí | Coincide con el marcador |
| `.ancho` | entero | no | Caracteres visibles de la caja (por defecto, el de la canónica + 2) |
| `[[hueco.huecos.aceptadas]]` | tablas | si no `enlazados` | La primera es la **canónica**: con ella se compila `codigo` para `[verificacion]`. Cada una: `texto` y `nota` opcional |
| `[[hueco.huecos.incorrectas]]` | tablas | no | `texto`, `malentendido`, `feedback`; opcionales `resultado`, `errores`, `avisos`, `salida` |
| `[[hueco.soluciones]]` | tablas | si `enlazados` | `valores`: un texto por hueco; `nota` opcional |
| `[[hueco.combinaciones_incorrectas]]` | tablas | no | `valores`, `malentendido`, `feedback`; opcionales `resultado`, `errores`, `avisos`, `salida` |

Reglas de los marcadores: un marcador no cruza líneas, no aparece dentro de un comentario y su
`id` es único. Una respuesta nunca contiene un salto de línea.

**Qué comprueba CI:** que cada aceptada (con el resto de huecos en su canónica) compila y da la
misma salida que la canónica; que cada combinación de `soluciones` hace lo mismo; que cada
incorrecta **no** se comporta como la canónica (no compila, entra en pánico o da otra salida) y,
si declara `errores` o `salida`, que coinciden exactamente.

```toml
# contenido/distritos/03-calle-de-los-oficios/retos/R03.51-el-triple-sin-punto-y-coma.toml
id = "R03.51"
tipo = "hueco"
titulo = "El triple sin punto y coma"
nivel = "N2"
conceptos = ["C03.5", "C03.3"]
estado = "revisado"
enunciado = "Completa el cuerpo de `triple` para que el programa imprima `42`:"
codigo = '''
fn triple(n: u32) -> u32 {
    @@cuerpo@@
}

fn main() {
    println!("{}", triple(14));
}
'''
libro = "3.3"
explicacion = """
Lo último de una función, **sin `;`**, es lo que se entrega por el mostrador de salida. `n * 3`
es una expresión y vale 42 cuando `n` es 14. Con `;` se convierte en una sentencia, que no
entrega nada (`()`), y la firma promete un `u32`.
"""

[verificacion]
resultado = "compila"
salida = '''
42
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "En el hueco va una **expresión** que valga el triple de `n`. ¿Lleva `;` al final?"

[[pistas]]
herramienta = "rayos_x"
texto = "La línea 1 promete devolver un `u32`: lo que pongas en la línea 2 tiene que ser ese número."
lineas = [1, 2]

[[pistas]]
herramienta = "chuleta"
texto = "Para el doble sería `n * 2`, sin punto y coma."

[hueco]
modo = "escribir"

[[hueco.huecos]]
id = "cuerpo"

[[hueco.huecos.aceptadas]]
texto = "n * 3"

[[hueco.huecos.aceptadas]]
texto = "3 * n"

[[hueco.huecos.aceptadas]]
texto = "n + n + n"
nota = "Vale. `n * 3` dice lo mismo con menos piezas."

[[hueco.huecos.aceptadas]]
texto = "return n * 3;"
nota = "Funciona: `return` sale de la función con ese valor. En Rust lo habitual es dejar la expresión final sin `return` y sin `;`."

[[hueco.huecos.incorrectas]]
texto = "n * 3;"
malentendido = "punto-y-coma-devuelve"
feedback = "Tiene sentido: casi todas las líneas acaban en `;`. Pero el `;` convierte la expresión en una sentencia que no entrega nada."
resultado = "no_compila"
errores = [{ codigo = "E0308", linea = 1 }]
```

El error real de esa incorrecta, que la ficha del Escribano enseña tal cual **[verificado]**:

```text
error[E0308]: mismatched types
 --> src/main.rs:1:22
  |
1 | fn triple(n: u32) -> u32 {
  |    ------            ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     n * 3;
  |          - help: remove this semicolon to return this value
```

La marca principal está en la **línea 1** (la promesa de la firma), no en la 2 (donde está el
`;`). Por eso los errores se declaran con la línea que da `rustc` y no con la que «le parece» al
autor: CI lo habría detectado.

Ejemplo con **huecos enlazados** (la firma y la llamada tienen que ir de acuerdo):

```toml
# contenido/distritos/06-archivo-municipal/retos/R06.52-el-sello-con-permiso-de-obra.toml
id = "R06.52"
tipo = "hueco"
titulo = "El sello que necesita permiso de obra"
nivel = "N2"
conceptos = ["C06.2", "C06.7"]
estado = "revisado"
enunciado = "Completa los dos huecos para que `sellar` pueda escribir en el sobre de `main`:"
codigo = '''
fn sellar(sobre: @@tipo@@) {
    sobre.push_str(" [sellado]");
}

fn main() {
    let mut sobre = String::from("planos");
    sellar(@@argumento@@);
    println!("{sobre}");
}
'''
libro = "4.2"
explicacion = """
Para escribir en algo ajeno hace falta un **pase de obra**, y se pide en los dos lados: la firma
dice qué pase acepta (`&mut String`) y la llamada lo entrega (`&mut sobre`). Que la dueña sea
`mut` es necesario, pero no basta: el pase de visita (`&`) sigue siendo de solo lectura.
"""

[verificacion]
resultado = "compila"
salida = '''
planos [sellado]
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "¿Qué pase hace falta para **escribir** en el sobre: de visita o de obra?"

[[pistas]]
herramienta = "rayos_x"
texto = "La línea 2 escribe en el sobre. La 7 entrega el pase. Los dos huecos piden lo mismo."
lineas = [1, 2, 7]

[[pistas]]
herramienta = "chuleta"
texto = "Un pase de obra se escribe `&mut` en el tipo y `&mut` al entregarlo."

[hueco]
modo = "escribir"
enlazados = true

[[hueco.huecos]]
id = "tipo"

[[hueco.huecos]]
id = "argumento"

[[hueco.soluciones]]
valores = ["&mut String", "&mut sobre"]

[[hueco.combinaciones_incorrectas]]
valores = ["&String", "&sobre"]
malentendido = "mut-de-la-duena-se-contagia"
feedback = "Tiene sentido pensar que, si `sobre` es `mut`, cualquier pase puede escribir. Pero `&` es un pase de visita: solo deja mirar."
resultado = "no_compila"
errores = [{ codigo = "E0596", linea = 2 }]
avisos = ["unused_mut"]

[[hueco.combinaciones_incorrectas]]
valores = ["&mut String", "&sobre"]
malentendido = "basta-con-la-firma"
feedback = "La firma pide un pase de obra, pero la llamada entrega uno de visita. Los dos lados tienen que decir `&mut`."
resultado = "no_compila"
errores = [{ codigo = "E0308", linea = 7 }]
```

#### T05. Ordenar líneas (`ordenar`)

Qué entrena: la secuencia (qué va antes de qué) y reconocer líneas casi correctas.

**Modelo:** el programa correcto es `codigo`. Cada línea no vacía es una ficha, salvo las `fijas`,
que se muestran ya colocadas. Por defecto el orden es total; los grupos `libres` declaran líneas
**consecutivas** cuyo orden entre sí da igual (dos `let` independientes). La sangría se coloca
sola contando llaves.

| Campo de `[ordenar]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `fijas` | lista de `Linea` | no | Normalmente la primera (`fn main() {`) y la última (`}`) |
| `libres` | lista de listas de `Linea` | no | Cada grupo, de líneas consecutivas no fijas; sin solapes |
| `[[ordenar.trampas]]` | 0 a 2 tablas | no | Ver abajo |
| `exhaustivo` | booleano | no (`false`) | Si `true` y hay como mucho 6 fichas móviles, CI prueba **todas** las permutaciones (720) en vez de una muestra (3.4) |

Cada trampa: `texto` (la línea trampa), `sustituye` (la línea del código a la que se parece: CI
coloca la trampa ahí para comprobar que de verdad es incorrecta), `malentendido`, `feedback` y,
opcionales, `resultado`, `errores`, `salida`.

```toml
# contenido/distritos/04-cocheras-del-tranvia/retos/R04.51-la-cuenta-atras.toml
id = "R04.51"
tipo = "ordenar"
titulo = "La cuenta atrás de la Línea 1"
nivel = "N2"
conceptos = ["C04.5", "C01.4"]
estado = "revisado"
enunciado = "Ordena las líneas para que el tranvía anuncie 3, 2 y 1, y después el final de línea. Sobran dos."
codigo = '''
fn main() {
    let linea = "Línea 1";
    let mut paradas = 3;
    while paradas > 0 {
        println!("{linea}: quedan {paradas}");
        paradas -= 1;
    }
    println!("{linea}: fin");
}
'''
libro = "3.5"
explicacion = """
El bucle `while` repite mientras la condición sea verdad: con 3, 2 y 1 anuncia y descuenta; con 0
se para. Dentro, primero se anuncia y después se descuenta: al revés, el tranvía diría 2, 1 y 0.
Las dos primeras líneas pueden ir en cualquier orden porque no dependen una de otra.
"""

[verificacion]
resultado = "compila"
salida = '''
Línea 1: quedan 3
Línea 1: quedan 2
Línea 1: quedan 1
Línea 1: fin
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "¿Qué tiene que existir antes de que el bucle pregunte por `paradas`?"

[[pistas]]
herramienta = "rayos_x"
texto = "Dentro del bucle hay dos líneas. ¿Se anuncia antes o después de descontar?"
lineas = [5, 6]

[[pistas]]
herramienta = "chuleta"
texto = "Las trampas son la que no deja cambiar `paradas` y la que deja pasar el 0."

[ordenar]
fijas = [1, 9]
libres = [[2, 3]]

[[ordenar.trampas]]
texto = "let paradas = 3;"
sustituye = 3
malentendido = "cambiar-sin-mut"
feedback = "`paradas` cambia en cada vuelta (`paradas -= 1`), así que su casillero necesita tapa: `let mut`."
resultado = "no_compila"
errores = [{ codigo = "E0384", linea = 6 }]

[[ordenar.trampas]]
texto = "while paradas >= 0 {"
sustituye = 4
malentendido = "condicion-incluye-el-limite"
feedback = "Con `>=` el bucle también entra cuando quedan 0 y el tranvía anunciaría «quedan 0»."
resultado = "compila"
salida = '''
Línea 1: quedan 3
Línea 1: quedan 2
Línea 1: quedan 1
Línea 1: quedan 0
Línea 1: fin
'''
```

#### T06. Arreglar el error (`arreglar`)

Qué entrena: leer la ficha del Escribano y actuar. En la web, solo se edita dentro de las zonas
marcadas (`@@id:texto inicial@@`) para que la validación sea fiable (temario T06); en N2 se puede
elegir entre arreglos propuestos.

| Campo de `[arreglar]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `modo` | `Enum`: `editar`, `elegir` | sí | |
| `salida_esperada` | `Salida` | sí | Lo que debe imprimir cualquier arreglo aceptado |
| `edicion_libre_escritorio` | booleano | no (`false`) | Si `true`, en escritorio se puede editar todo el archivo y se juzga compilando y comparando con `salida_esperada` |
| `prohibido` | lista de identificadores | no | Fichas que un arreglo no puede contener (p. ej. `["clone"]` en un reto que pide prestar) |
| `[[arreglar.arreglos]]` | tablas | sí | `zonas` (tabla id → texto), `nota`, `recomendado` (booleano, como mucho uno) |
| `[[arreglar.incorrectos]]` | tablas | no | `zonas`, `malentendido`, `feedback`; opcionales `resultado`, `errores`, `salida` |
| `[[arreglar.propuestas]]` | 3 o 4 tablas | si `elegir` | `zonas` + `correcta`, o `malentendido` y `feedback`; CI compila todas |

`[verificacion]` describe el programa **con el contenido inicial de las zonas** (el que no
compila). Tras un acierto, el panel muestra **los otros arreglos válidos** y cuándo conviene cada
uno (temario T06).

```toml
# contenido/distritos/05-el-puerto/retos/R05.52-guardar-sin-perder-el-botin.toml
id = "R05.52"
tipo = "arreglar"
titulo = "Guardar sin perder el botín"
nivel = "N3"
conceptos = ["C05.5", "C06.7"]
estado = "revisado"
enunciado = "El Escribano no deja compilar. Cambia solo las zonas marcadas para que `main` pueda seguir usando `botin`:"
codigo = '''
fn guardar(maletin: @@firma:String@@) {
    println!("Guardado: {maletin}");
}

fn main() {
    let botin = String::from("lingotes");
    guardar(@@llamada:botin@@);
    println!("Sigo teniendo: {botin}");
}
'''
libro = "4.1"
explicacion = """
`guardar` pide un `String`: al llamarla, `botin` **entrega su llave** y en la línea 8 ya no puede
abrir la taquilla (E0382). Si `guardar` solo necesita mirar, que pida un pase de visita
(`&str` o `&String`) y que la llamada lo entregue con `&botin`. Encargar una taquilla gemela con
`.clone()` también compila, pero gasta una taquilla nueva sin necesidad.
"""

[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 8 }]

[[pistas]]
herramienta = "estetoscopio"
texto = "Escucha: la línea 7 **entrega** algo. ¿Necesita `guardar` quedarse con la llave o le basta con mirar?"

[[pistas]]
herramienta = "rayos_x"
texto = "La ficha marca la línea 7 («value moved here») y la 8. Abre la lámina en la entrega."
lineas = [7, 8]

[[pistas]]
herramienta = "chuleta"
texto = "Un taller que solo mira pide `&str` en su firma, y quien lo llama presta con `&`."

[arreglar]
modo = "editar"
salida_esperada = '''
Guardado: lingotes
Sigo teniendo: lingotes
'''

[[arreglar.arreglos]]
zonas = { firma = "&str", llamada = "&botin" }
recomendado = true
nota = "La firma más útil: acepta un `String` prestado y también un texto literal. Lo verás en la Sala de recortes."

[[arreglar.arreglos]]
zonas = { firma = "&String", llamada = "&botin" }
nota = "Correcto: `guardar` recibe un pase de visita y `botin` conserva la llave."

[[arreglar.arreglos]]
zonas = { firma = "String", llamada = "botin.clone()" }
nota = "Compila, pero encarga una taquilla gemela solo para mirar las letras. Funciona; cuesta más."

[[arreglar.incorrectos]]
zonas = { firma = "&String", llamada = "botin" }
malentendido = "basta-con-la-firma"
feedback = "La firma ya pide un pase, pero la llamada sigue entregando la llave. Falta el `&` en la línea 7: el Escribano lo propone en su `help:`."
resultado = "no_compila"
errores = [{ codigo = "E0308", linea = 7 }]
```

#### T07. Elegir el tipo (`elegir_tipo`)

Qué entrena: decidir qué molde necesita cada dato. El código **lo genera el juego** a partir de
las filas, así que este tipo no lleva `codigo` ni `[verificacion]`: el programa visible es una
línea `let variable: [tipo ▾] = valor;` por fila, y eso mismo es lo que se compila.

| Campo de `[elegir_tipo]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `modo` | `Enum`: `tabla`, `firma` | sí | `firma` sirve para elegir `&self`, `&mut self`, `self`, `&T` o `T` en capítulos avanzados (usa `codigo` con marcadores, como un hueco con paleta) |
| `opciones` | lista de tipos | sí, 3 a 8 | Las que aparecen en cada desplegable |
| `[[elegir_tipo.filas]]` | 3 a 6 tablas | sí | Ver abajo |

Cada fila: `dato` (lo que ve el jugador), `variable` (`snake_case`), `valor` (literal Rust de
ejemplo), `mejor`, `validos` (compilan y son razonables: acierto con `nota_validos`),
`desaconsejados` (compilan pero son mala idea: fallo, con `malentendido` y `feedback`) y
`feedback_general`. **Toda opción no clasificada es imposible**, y CI comprueba que no compila.

**Qué comprueba CI:** genera, por cada fila y cada opción, `fn main() { let variable: tipo =
valor; println!("{variable}"); }`, lo compila y exige que `mejor`, `validos` y `desaconsejados`
compilen y que el resto no. Si un tipo no clasificado compila, falla con «`u16` compila con el
valor 65: clasifícalo como válido o desaconsejado». El error real de cada imposible se guarda y
es el que enseña la ficha cuando el jugador lo elige.

```toml
# contenido/distritos/02-mercado-de-pesos-y-medidas/retos/R02.51-el-tasador.toml
id = "R02.51"
tipo = "elegir_tipo"
titulo = "El tasador del mercado"
nivel = "N2"
conceptos = ["C02.1", "C02.5", "C02.6", "C02.4"]
estado = "revisado"
enunciado = "El tasador apunta cinco datos. Elige el molde más ajustado para cada uno:"
libro = "3.2"
explicacion = """
Cada tipo es un molde de tamaño fijo. Una edad cabe en un `u8` (de 0 a 255). Un saldo que puede
ser negativo necesita signo (`i32`). Una sola letra es un `char`, con comillas simples. Sí o no
es un `bool`. Y un peso con decimales, un `f64`.
"""

[[pistas]]
herramienta = "estetoscopio"
texto = "Para cada dato pregúntate: ¿puede ser negativo? ¿Lleva decimales? ¿Es una letra o un sí o no?"

[[pistas]]
herramienta = "rayos_x"
texto = "Mira los valores de ejemplo: `-1200` lleva signo y `12.5` lleva punto decimal."

[[pistas]]
herramienta = "chuleta"
texto = "Un número de puesto del mercado (de 1 a 40) iría en `u8`; una temperatura bajo cero, en `i32`."

[elegir_tipo]
modo = "tabla"
opciones = ["u8", "i32", "u32", "f64", "char", "bool"]

[[elegir_tipo.filas]]
dato = "Edad del Jefe"
variable = "edad_del_jefe"
valor = "65"
mejor = "u8"
validos = ["i32", "u32"]
nota_validos = "Vale, pero `u8` llega hasta 255: de sobra para una edad."
feedback_general = "Una edad es un número entero que nunca es negativo."

[[elegir_tipo.filas]]
dato = "Saldo de la cuenta (puede ser negativo)"
variable = "saldo"
valor = "-1200"
mejor = "i32"
feedback_general = "Los tipos que empiezan por `u` no tienen signo: no admiten negativos."

[[elegir_tipo.filas]]
dato = "Inicial del apodo"
variable = "inicial"
valor = "'G'"
mejor = "char"
feedback_general = "Una sola letra, entre comillas simples, es un `char`."

[[elegir_tipo.filas]]
dato = "¿La caja está abierta?"
variable = "caja_abierta"
valor = "false"
mejor = "bool"
feedback_general = "Las respuestas de sí o no son `bool`: `true` o `false`."

[[elegir_tipo.filas]]
dato = "Peso del lingote en kilos"
variable = "peso_en_kilos"
valor = "12.5"
mejor = "f64"
feedback_general = "Con decimales hace falta un tipo de coma flotante: `f64`."
```

Las 30 combinaciones (5 filas × 6 tipos) se compilaron **[verificado]**: compilan exactamente las
7 clasificadas (`u8`, `i32` y `u32` para la edad, y el mejor de cada una de las otras cuatro
filas) y las 23 restantes no compilan. Casi todas fallan con E0308; los negativos en tipos sin
signo, con E0600 («cannot apply unary operator `-` to type `u32`»). Y una sorpresa útil:
`let saldo: char = -1200;` da **dos** errores a la vez, E0600 (que habla de `u8`, no de `char`) y
E0308. Ese mensaje confunde a cualquiera; es justo el caso en el que la ficha del Escribano tiene
que traducir con cuidado, y la razón de que se guarde el error real de cada imposible en vez de
escribirlo a mano.

#### T08. Encontrar el *bug* (`encontrar_bug`)

Qué entrena: depurar un programa que **compila** pero hace otra cosa. Dos pasos: tocar la línea
culpable y arreglarla (escribiendo la línea o eligiendo entre propuestas).

| Campo de `[encontrar_bug]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `salida_esperada` | `Salida` | sí | Distinta de `verificacion.salida` |
| `lineas_culpables` | lista de `Linea` | sí | Cualquiera de ellas cuenta como acierto del paso 1 |
| `modo_arreglo` | `Enum`: `escribir`, `elegir` | sí | |
| `[[encontrar_bug.arreglos]]` | tablas | sí | `linea`, `texto` (la línea entera corregida), `nota`; CI sustituye la línea y exige `salida_esperada` |
| `[[encontrar_bug.arreglos_incorrectos]]` | tablas | no | Igual, con `malentendido`, `feedback` y opcionales `resultado`, `errores`, `salida`, `panico` |
| `[[encontrar_bug.lineas_tentadoras]]` | tablas | no | `linea`, `malentendido`, `feedback`: lo que se dice si el jugador toca esa línea en el paso 1 |

```toml
# contenido/distritos/04-cocheras-del-tranvia/retos/R04.52-el-botin-que-no-cuadra.toml
id = "R04.52"
tipo = "encontrar_bug"
titulo = "El botín que no cuadra"
nivel = "N3"
conceptos = ["C04.6", "C02.8"]
estado = "revisado"
enunciado = "Debería imprimir `Total: 750`, pero imprime `Total: 650`. Toca la línea culpable y arréglala:"
codigo = '''
fn main() {
    let botines = [100, 250, 400];
    let mut total = 0;
    for i in 1..3 {
        total += botines[i];
    }
    println!("Total: {total}");
}
'''
libro = "3.5"
explicacion = """
Las posiciones de un array empiezan en **0**. El rango `1..3` recorre 1 y 2: se salta el primer
botín (100). Para recorrer las tres posiciones hace falta `0..3`, o mejor `0..botines.len()`,
que no se rompe si mañana hay cuatro botines.
"""

[verificacion]
resultado = "compila"
salida = '''
Total: 650
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "Faltan exactamente 100. ¿Qué botín no se está sumando?"

[[pistas]]
herramienta = "rayos_x"
texto = "Apunta qué valores toma `i` en cada vuelta del bucle."
lineas = [4]

[[pistas]]
herramienta = "chuleta"
texto = "En un array de tres, las posiciones son 0, 1 y 2."

[encontrar_bug]
salida_esperada = '''
Total: 750
'''
lineas_culpables = [4]
modo_arreglo = "escribir"

[[encontrar_bug.arreglos]]
linea = 4
texto = "    for i in 0..3 {"

[[encontrar_bug.arreglos]]
linea = 4
texto = "    for i in 0..botines.len() {"
nota = "El mejor: si el array cambia de tamaño, el bucle se adapta solo."

[[encontrar_bug.arreglos]]
linea = 4
texto = "    for i in 0..=2 {"
nota = "Correcto, aunque `0..3` se lee mejor."

[[encontrar_bug.arreglos_incorrectos]]
linea = 4
texto = "    for i in 1..=3 {"
malentendido = "posiciones-desde-uno"
feedback = "Tiene sentido si se cuenta como las personas, desde 1. Pero la posición 3 no existe: la inspectora te para al ejecutar."
resultado = "panico"
panico = { linea = 5, mensaje = "index out of bounds: the len is 3 but the index is 3" }

[[encontrar_bug.lineas_tentadoras]]
linea = 5
malentendido = "la-suma-esta-mal"
feedback = "La suma está bien escrita. El problema es **qué posiciones** recorre el bucle."
```

#### T09. Completar el `match` (`completar_match`)

Qué entrena: patrones y exhaustividad. Usa los mismos marcadores que un hueco (`@@id@@`), pero
con una **paleta** y una tabla de resultados: CI compila **cada combinación** de la paleta en los
brazos vacíos (con 1 brazo y 5 fichas, 5 compilaciones; con 3 brazos y 5 fichas, 125) y guarda
el resultado de cada una. El núcleo solo consulta la tabla: así puede enseñar el E0004 real de
cualquier combinación sin compilar en la web.

| Campo de `[completar_match]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `modo` | `Enum`: `paleta`, `escribir` | sí | En `escribir`, la respuesta se normaliza por fichas (2.3) y se busca en la tabla; si no está, se trata como respuesta desconocida (2.8) |
| `paleta` | lista de `TextoCorto` | sí | Entre 3 y 6 fichas; como mucho 216 combinaciones en total |
| `[[completar_match.brazos]]` | tablas | sí | `id` (el del marcador) y `aceptadas` (subconjunto de la paleta) |
| `[[completar_match.fichas]]` | tablas | no | Por ficha incorrecta: `texto`, `malentendido`, `feedback` |
| `notas` | tabla ficha → texto | no | Para aceptadas con matiz (`_` funciona, pero el Escribano ya no avisará si se añade una variante) |

```toml
# contenido/distritos/08-casino-oriente/retos/R09.51-la-rampa-de-la-ficha-verde.toml
id = "R09.51"
tipo = "completar_match"
titulo = "La rampa de la ficha verde"
nivel = "N2"
conceptos = ["C09.3", "C09.4"]
estado = "revisado"
enunciado = "Falta una rampa en la mesa de la ruleta. Elige el patrón para que cada ficha caiga en su sitio:"
codigo = '''
enum Ficha {
    Roja,
    Negra,
    Verde(u32),
}

fn premio(ficha: Ficha) -> u32 {
    match ficha {
        Ficha::Roja => 2,
        Ficha::Negra => 2,
        @@verde@@ => cantidad,
    }
}

fn main() {
    let jugadas = [Ficha::Roja, Ficha::Verde(36), Ficha::Negra];
    for ficha in jugadas {
        println!("{}", premio(ficha));
    }
}
'''
libro = "6.2"
explicacion = """
La ficha verde lleva dentro su premio. El patrón `Ficha::Verde(cantidad)` hace dos cosas: deja
caer por esa rampa **solo** las fichas verdes y saca el número de dentro con el nombre
`cantidad`, que es justo lo que usa el brazo. Sin esa rampa, el Escribano no deja abrir la mesa
(E0004): un `match` tiene que tener sitio para todas las variantes.
"""

[verificacion]
resultado = "compila"
salida = '''
2
36
2
'''

[[pistas]]
herramienta = "estetoscopio"
texto = "El brazo usa `cantidad`. ¿Qué patrón **crea** ese nombre?"

[[pistas]]
herramienta = "rayos_x"
texto = "Mira cómo se declara la variante en la línea 4 y cómo se nombran las otras en las líneas 9 y 10."
lineas = [4, 9, 10]

[[pistas]]
herramienta = "chuleta"
texto = "Para `Some(n)` de un `Option`, el patrón que saca el número es `Some(n)`."

[completar_match]
modo = "paleta"
paleta = ["Ficha::Verde(cantidad)", "Ficha::Verde", "Verde(cantidad)", "_", "Ficha::Verde(_)"]

[[completar_match.brazos]]
id = "verde"
aceptadas = ["Ficha::Verde(cantidad)"]

[[completar_match.fichas]]
texto = "Ficha::Verde"
malentendido = "variante-con-datos-sin-parentesis"
feedback = "`Verde` lleva un número dentro: su patrón necesita paréntesis. Y sin `(cantidad)` el brazo no sabe qué es `cantidad`."

[[completar_match.fichas]]
texto = "Verde(cantidad)"
malentendido = "variante-sin-ruta"
feedback = "Las variantes se nombran con su *enum* delante: `Ficha::Verde`, como en las líneas 9 y 10."

[[completar_match.fichas]]
texto = "_"
malentendido = "comodin-nombra-datos"
feedback = "El cajón de restos `_` recoge la ficha, pero no le pone nombre a nada: el brazo no puede usar `cantidad`."

[[completar_match.fichas]]
texto = "Ficha::Verde(_)"
malentendido = "guion-bajo-nombra-datos"
feedback = "`_` dentro del paréntesis dice «me da igual lo que lleve»: no crea `cantidad`."
```

Tabla de resultados que CI guarda para este reto **[verificado]** (la primera fila es la única
aceptada):

| Ficha en el brazo | Resultado real |
|---|---|
| `Ficha::Verde(cantidad)` | Compila; imprime `2`, `36`, `2` |
| `Ficha::Verde` | No compila: **dos** errores en la línea 11, E0532 (variante de tupla usada como si no llevara datos) y E0425 (`cantidad` no existe) |
| `Verde(cantidad)` | No compila: E0531 en la línea 11, con `help:` para importar la variante |
| `_` | No compila: E0425 en la línea 11 |
| `Ficha::Verde(_)` | No compila: E0425 en la línea 11 |

Un detalle que justifica declarar los avisos (2.5): con `Verde(u8)` y el brazo
`Ficha::Verde(_) => 36`, el programa compila pero `rustc` avisa de que el número de la ficha
nunca se lee (`dead_code`, «field `0` is never read») **[verificado]**. Ese aviso habría salido
como nota al margen del Escribano en un reto que no trata de eso; CI lo habría parado.

#### T13. Escribir código real (`escribir`; «con red» también en la web)

Qué entrena: transferir lo aprendido a código propio. Es el tipo de las cajas del distrito. Se
juzga con pruebas ocultas en el taller (sección 5).

**Escribir con red (paradas 0 a 4, web y escritorio; K81).** En la web nadie compila, pero quien
aprende tiene que escribir programas enteros desde el principio. La tabla `[escribir]` lleva
`red = true`, el `enunciado`, los `nombres` obligatorios y `aceptados`: una lista de programas
completos (el cuerpo de `main`, de hasta 8 líneas) que CI compila y ejecuta; todos tienen que dar
la `salida` declarada. El núcleo compara por fichas del *lexer* (2.3) y una respuesta que no está
en la lista es un intento neutro (2.8), con el enlace al Playground oficial. Las cajas del
distrito `J00` a `J04` terminan con un paso de este tipo: sus líneas clave se teclean sin fichas.

| Campo de `[escribir]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `forma` | `Enum`: `funciones`, `programa` | sí | `funciones`: el jugador escribe funciones y el arnés trae `main`. `programa`: el jugador escribe `main` y se juzga por entrada y salida |
| `firmas` | lista de `TextoCorto` | si `funciones` | Firmas exactas que esperan las pruebas; si el código del jugador no las cumple, el taller lo dice con estas palabras (5.3) |
| `plantilla` | `Codigo` | sí | Lo que ve el jugador al empezar (firmas con `todo!()`); debe compilar (con avisos) |
| `solucion` | `Codigo` | sí | Referencia; CI exige que pase **todas** las pruebas |
| `tiempo_por_prueba_ms` | entero | no (2000) | Tope por prueba (combustible y época en wasmtime) |
| `capacidades` | tabla | no | Solo para el proyecto final: `archivos` (nombre → contenido) y `entorno` (variable → valor). Ver 5.7 |
| `[[escribir.pruebas]]` | 3 a 20 tablas | sí | Ver abajo; al menos 2 visibles y 2 ocultas |
| `[[escribir.impostores]]` | 1 a 5 tablas | sí | `nombre` y `codigo`: soluciones erróneas; CI exige que **cada una** falle al menos una prueba **oculta** |
| `montaje` | `Ref<reto>` | si es caja del distrito | Su versión web |

Cada prueba con `forma = "funciones"`: `nombre` (frase en español que ve el jugador), `visible`
y `codigo` (cuerpo de la prueba; usa `comparar(obtenido, esperado)`, que trae el arnés). Con
`forma = "programa"`: `nombre`, `visible`, `entrada`, `argumentos` y `salida`.

```toml
# contenido/distritos/06-archivo-municipal/caja-distrito/J06-el-pase-de-obra.toml
id = "J06"
tipo = "escribir"
titulo = "El pase de obra"
nivel = "J"
conceptos = ["C06.7", "C06.2", "C06.1"]
plataformas = ["escritorio"]
estado = "revisado"
enunciado = "Escribe las dos herramientas de la mochila. Ves algunas pruebas; el Escribano tiene más."
libro = "4.2"
explicacion = """
`anadir_herramienta` necesita **cambiar** la mochila: pide un pase de obra (`&mut String`).
`cuantas_herramientas` solo **mira**: le basta un pase de visita (`&String`). Ninguna de las dos
se queda con la mochila, así que `main` la sigue teniendo al terminar.
"""

[verificacion]
resultado = "pruebas_pasan"

[[pistas]]
herramienta = "estetoscopio"
texto = "¿Cuál de las dos funciones **cambia** la mochila y cuál solo la mira?"

[[pistas]]
herramienta = "rayos_x"
texto = "La prueba que falla te dice qué esperaba y qué devolviste. Empieza por la mochila vacía."

[[pistas]]
herramienta = "chuleta"
texto = "Si la mochila no está vacía, añade primero una coma y un espacio, y después la herramienta."

[escribir]
forma = "funciones"
firmas = [
    "fn anadir_herramienta(mochila: &mut String, herramienta: &str)",
    "fn cuantas_herramientas(mochila: &String) -> usize",
]
plantilla = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    todo!()
}

fn cuantas_herramientas(mochila: &String) -> usize {
    todo!()
}
'''
solucion = '''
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
'''
montaje = "J06m"

[[escribir.pruebas]]
nombre = "Una mochila vacía no tiene herramientas"
visible = true
codigo = '''
let mochila = String::new();
comparar(cuantas_herramientas(&mochila), 0);
'''

[[escribir.pruebas]]
nombre = "La primera herramienta va sin coma"
visible = true
codigo = '''
let mut mochila = String::new();
anadir_herramienta(&mut mochila, "ganzúa");
comparar(mochila.as_str(), "ganzúa");
comparar(cuantas_herramientas(&mochila), 1);
'''

[[escribir.pruebas]]
nombre = "Dos herramientas, separadas por coma y espacio"
visible = false
codigo = '''
let mut mochila = String::new();
anadir_herramienta(&mut mochila, "ganzúa");
anadir_herramienta(&mut mochila, "linterna");
comparar(mochila.as_str(), "ganzúa, linterna");
comparar(cuantas_herramientas(&mochila), 2);
'''

[[escribir.pruebas]]
nombre = "Una herramienta de dos palabras cuenta como una"
visible = false
codigo = '''
let mut mochila = String::new();
anadir_herramienta(&mut mochila, "ganzúa");
anadir_herramienta(&mut mochila, "llave inglesa");
anadir_herramienta(&mut mochila, "lupa");
comparar(cuantas_herramientas(&mochila), 3);
'''

[[escribir.impostores]]
nombre = "Pone la coma también delante de la primera"
codigo = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    mochila.push_str(", ");
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    mochila.matches(", ").count()
}
'''

[[escribir.impostores]]
nombre = "Cuenta palabras en vez de herramientas"
codigo = '''
fn anadir_herramienta(mochila: &mut String, herramienta: &str) {
    if !mochila.is_empty() {
        mochila.push_str(", ");
    }
    mochila.push_str(herramienta);
}

fn cuantas_herramientas(mochila: &String) -> usize {
    mochila.split_whitespace().count()
}
'''
```

El segundo impostor pasa las tres primeras pruebas y solo lo caza la cuarta, que es oculta: ese
es exactamente el papel de los impostores, demostrar que las pruebas ocultas no son decorativas
(comprobado con el arnés en nativo, 5.3).

Una prueba con `forma = "programa"` (un programa que «imprime este cartel», como el del prólogo;
en la Estación del Norte la caja del distrito es siempre de montaje, así que en escritorio este
tipo de prueba sirve para los encargos y para las cajas del distrito desde `J03`, K98):

```toml
[[escribir.pruebas]]
nombre = "Imprime el cartel exacto"
visible = true
entrada = ''
argumentos = []
salida = '''
*** REVIENTACAJAS ***
Apodo: El Gato
Especialidad: cajas fuertes
'''
```

### 1.13 Tipos que derivan su respuesta

Estos cuatro tipos no tienen respuesta escrita a mano: la sacan de un guion o de una instantánea.
Es la forma más barata de tener retos que no pueden mentir.

| Tipo | Campos propios | De dónde sale la respuesta |
|---|---|---|
| `traza` (T10) | `guion` (obligatorio en la cabecera); `[traza]` con `columnas` (variables), `lineas` y `vocabulario` (`propiedad` o `valores`) | El estado de cada casillero en cada línea, calculado por el motor de memoria a partir del guion. Con `propiedad`, cada casilla es una de: «—», «dueño», «movido», «pase de visita», «pase de obra», «liberado» |
| `leer_ficha` (T11) | `[leer_ficha]` con `de` (`Ref<reto>`) y `preguntas` de un vocabulario fijo: `linea_principal`, `codigo`, `linea_de_etiqueta` (con el texto de la etiqueta) y `que_propone_help` | La instantánea del reto citado (los diagnósticos reales). Las opciones incorrectas se generan con otras líneas y otros `help:` del mismo informe |
| `senalar` (T12) | `[senalar]` con `pregunta` y `de_guion = { evento = "mover", variable = "botin" }` o `lineas` | Preferente: el evento del guion (dónde se mueve, se presta o se libera). Si no hay guion, líneas declaradas y revisadas |
| `encargo` (T14) | `[encargo]` con `etapa`, `validacion` (`sabotaje`, `salida_contiene`, `pruebas`, `manual`), `errores_minimos` y `texto` | Compilar la etapa de `examples/` en la carpeta de trabajo del taller (temario §8.2) |

Ejemplo de traza, sobre el guion `G05-clonar` de 4.10:

```toml
# contenido/distritos/05-el-puerto/retos/R05.53-quien-tiene-cada-llave.toml
id = "R05.53"
tipo = "traza"
titulo = "¿Quién tiene cada llave?"
nivel = "N2"
conceptos = ["C05.7", "C05.8"]
estado = "revisado"
enunciado = "Rellena la tabla: ¿en qué estado está cada variable después de cada línea?"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let copia = botin.clone();
    println!("{botin} y {copia}");
}
'''
guion = "G05-clonar"
libro = "4.1"
explicacion = """
`clone()` encarga una taquilla nueva con su propia llave: después de la línea 3 hay **dos dueños
de dos taquillas**. Al cerrar la `}`, Rust vacía las dos en orden inverso: primero `copia`,
después `botin`.
"""

[[pistas]]
herramienta = "estetoscopio"
texto = "¿`clone()` entrega la llave o encarga una nueva?"

[[pistas]]
herramienta = "rayos_x"
texto = "Abre la lámina en la línea 3 y cuenta las taquillas."
paso_guion = 3

[[pistas]]
herramienta = "chuleta"
texto = "Tras un `clone()`, el original sigue siendo dueño de lo suyo."

[traza]
columnas = ["botin", "copia"]
lineas = [2, 3, 4, 5]
vocabulario = "propiedad"
```

Ejemplo de encargo del taller (el sabotaje lo verificó el temario en su §8.2):

```toml
# contenido/distritos/01-barrio-de-los-casilleros/retos/R01.52-rompe-la-cerradura.toml
id = "R01.52"
tipo = "encargo"
titulo = "Rompe la cerradura a propósito"
nivel = "N2"
conceptos = ["C01.4"]
plataformas = ["escritorio"]
estado = "revisado"
enunciado = "En la etapa 01, quita el `mut` de `let mut dinero` y compila. Consigue que el Escribano te dé el artículo E0384."
libro = "3.1"
explicacion = "Sin `mut`, el casillero queda sellado con lacre: cada línea que intenta cambiar `dinero` es un E0384."

[[pistas]]
herramienta = "estetoscopio"
texto = "Busca la línea donde nace `dinero` en `examples/etapa01_hola.rs`."

[[pistas]]
herramienta = "rayos_x"
texto = "Después de quitar `mut`, pulsa «Compilar la etapa» y busca `error[E0384]`."

[[pistas]]
herramienta = "chuleta"
texto = "La línea queda como `let dinero = ...;`."

[encargo]
etapa = "etapa01_hola"
validacion = "sabotaje"
errores_minimos = ["E0384"]
```

### 1.14 La caja del distrito y su montaje web

Cada distrito tiene una caja del distrito (antes «bóveda» en este documento, K73) de tipo
`escribir` (escritorio) y su **montaje** (web). `J00` a `J02` son siempre de montaje, también en
escritorio, y desde `J03` se escribe código real solo con el taller preparado (K98). El montaje
encadena entre 3 y 6 retos normales (`ordenar`, `hueco`, `predecir_salida`, `completar_match`)
sobre **el mismo programa**: la solución de la caja del distrito más un `main` de demostración. En
`J00` a `J04`, el último paso es de «escribir con red»: las líneas clave se teclean sin fichas
(K81).

| Campo de `[montaje]` | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `de` | `Ref<reto>` de tipo `escribir` | sí, salvo en `J00` a `J02` | Existe. Sin `de`, el autor escribe el `programa` y CI lo compila igual |
| `programa` | `Codigo` | sí | La `solucion` de `de` más un `main`; CI comprueba que contiene las funciones de la solución, byte a byte |
| `pasos` | lista de `Ref<reto>` | sí, 3 a 6 | Cada reto, con sus respuestas canónicas puestas, tiene como `codigo` exactamente `programa` |
| `invitacion` | `TextoEnLinea` | sí | El texto final que invita a escribirlo de verdad en escritorio (dirección creativa §2.4) |

El montaje cuenta como caja del distrito abierta en la web (retira el pestillo); la insignia
«Código real» queda para quien abra la de escritorio (temario §7.1).

### 1.15 Insignias (`logros.toml`)

El formato lo fija `sistemas-de-juego.md` (§6.11 y el `enum Condicion` de 9 formas alimentado
por los **hechos** que emite el núcleo). Este documento no define otro: solo añade lo que el
contenido de retos aporta y lo que `xtask` comprueba al cruzar los dos.

| Lo que aporta el contenido de retos | Para qué sirve en las insignias |
|---|---|
| `etiquetas` de cada reto (1.7), p. ej. `palanca` u `option-sin-unwrap` | Filtros de los hechos de rueda alineada («Arregla 5 desastres del Palanca») |
| `tipo` del reto | Filtros por tipo (`arreglar` en el contador `arreglos_con_help_sin_pistas`) |
| Guiones completos y pasos vistos | Conjunto `guiones_completos` y contador `pasos_atras` |
| Fichas del Escribano y mensajes originales | Contadores `fichas_leidas` y `mensajes_originales_leidos` |
| Malentendidos | Contador de distractores explorados |

Comprobaciones cruzadas de `cargo xtask contenido`: cada etiqueta que filtra una insignia existe
en algún reto publicado; cada insignia de plataforma web se puede conseguir con los retos de la web
(no depende del taller); y cada distrito tiene su insignia de terminar (`insignia` en
`distrito.toml`). Los identificadores de insignia (`logro` en el código) siguen el estilo de esa sección (`snake_case`,
como `lector_de_letra_pequena`).

### 1.16 Guiones de visualización (formato)

Aquí va el formato; las operaciones, el comprobador y el dibujo, en la
[sección 4](#4-motor-de-visualizaciones).

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `id` | `Id` | sí | `G` + dos cifras del capítulo del temario + *slug* |
| `titulo` | `TextoCorto` ≤ 48 | sí | |
| `escena` | `Enum`: `memoria`, `molde`, `rampas` | sí | 4.2 |
| `codigo` o `codigo_de` | `Codigo` o `Ref<reto>` | uno de los dos | Con `codigo_de`, el código del reto (con respuestas canónicas), byte a byte |
| `resultado` | tabla `{ tipo, errores, salida }` | sí | `tipo` = `compila`, `no_compila` o `panico`; debe coincidir con `rustc` **y** con el comprobador (triple coherencia) |
| `simplificado` | `TextoEnLinea` | no | Si existe, la lámina lleva el sello «Simplificado» con este texto |
| `sonda` | `Codigo` | no | Programa gemelo que imprime el orden real de liberación (4.8) |
| `lineas_sin_paso` | lista de `{ linea, motivo }` | no | Líneas con código que el guion salta a propósito, cada una con su motivo. Una línea sin paso no puede nombrar una variable que guarde un pase: saltarla acortaría su vida y escondería un choque [S3] |
| `[[paso]]` | tablas | sí | `linea`, `ops` (lista de operaciones), `narracion` (`TextoEnLinea` ≤ 220); opcionales `ferro` (id de un nodo) e `hipotesis` (4.8) |

### 1.17 Fichas del Escribano (`errores-rustc.toml`)

Una entrada por código de error que aparece en el contenido (unas 45, temario §9.3). La
traducción se aplica **al compilar el contenido**: `xtask` lee el diagnóstico real de cada
instantánea, busca su entrada y produce la ficha ya traducida (D10).

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| `codigo` | `TextoCorto` | sí | `E0382`, `arithmetic_overflow` o `sintaxis` |
| `titulo` | `TextoEnLinea` ≤ 80 | sí | En llano y en tuteo: «Usas un valor después de haber entregado su llave» |
| `articulo` | `TextoEnLinea` ≤ 90 | sí | Lo que dice el Escribano, de usted: «Artículo E0382: se usa un valor que ya se entregó.» |
| `libro` | `Ref<libro>` | sí | |
| `guion` | `Ref<guion>` | no | Lámina genérica del error |
| `[[mensajes]]` | tablas | sí | `patron` (expresión regular sobre el mensaje principal, con grupos con nombre) y `texto` (con `{grupo}`) |
| `[[etiquetas]]` | tablas | sí | Igual, sobre las etiquetas de los `^^^` y `---` |
| `[[ayudas]]` | tablas | no | Igual, sobre los `help:` y `note:`; además `valoracion` = `util`, `a_veces` o `trampa` |
| `[[arreglos]]` | 1 a 3 tablas | sí | `texto` y `coste`, de la más recomendable a la menos (dirección creativa §6.5) |

```toml
[[error]]
codigo = "E0382"
titulo = "Usas un valor después de haber entregado su llave"
articulo = "Artículo E0382: se usa un valor que ya se entregó."
libro = "4.1"
guion = "G05-mover-string"

[[error.mensajes]]
patron = 'borrow of moved value: `(?P<v>[^`]+)`'
texto = "Se presta `{v}`, pero su llave ya se entregó."

[[error.mensajes]]
patron = 'use of moved value: `(?P<v>[^`]+)`'
texto = "Se usa `{v}`, pero su llave ya se entregó."

[[error.etiquetas]]
patron = 'value moved here'
texto = "Aquí entregó la llave."

[[error.etiquetas]]
patron = 'value borrowed here after move'
texto = "Y aquí intenta mirar la taquilla sin llave."

[[error.etiquetas]]
patron = 'move occurs because `(?P<v>[^`]+)` has type `(?P<t>[^`]+)`, which does not implement the `Copy` trait'
texto = "La llave se entrega porque un `{t}` no se fotocopia (no es `Copy`)."

[[error.ayudas]]
patron = 'consider cloning the value if the performance cost is acceptable'
texto = "Sugerencia: encargue una taquilla gemela con `.clone()`, si el coste le parece aceptable."
valoracion = "a_veces"

[[error.ayudas]]
patron = "consider changing this parameter type in function `(?P<f>[^`]+)` to borrow instead if owning the value isn't necessary"
texto = "El taller `{f}` se queda la llave. Si solo necesita mirar, que pida un pase de visita."
valoracion = "util"

[[error.arreglos]]
texto = "Presta en vez de entregar: `&botin`, y que quien lo recibe pida `&str` o `&String`."
coste = "Ninguno."

[[error.arreglos]]
texto = "Encarga una taquilla gemela: `botin.clone()`."
coste = "Una taquilla nueva con una copia de las letras."
```

La valoración `trampa` existe porque el `help:` no siempre acierta (temario §1.4, punto 4). Un
caso real **[verificado]**: en el E0505 de mover algo prestado, `rustc 1.100` propone
`let vistazo = &plano.clone();`, que compila pero presta una taquilla gemela temporal en vez de arreglar
el orden de las líneas.

### 1.18 Plantillas paramétricas

Para el repaso espaciado hacen falta retos «parecidos pero no iguales» (temario §6.4). Una
plantilla es un reto con `{{parametro}}` en sus textos y en su código, y una tabla de valores.

| Campo | Tipo | Obligatorio | Validación |
|---|---|---|---|
| Cabecera de reto | — | sí | Como un reto normal, con `id = "PL05.1"` |
| `[parametros]` | tabla nombre → lista de valores | sí | Listas de la misma longitud (una variante por posición) o `combinar = true` para el producto cartesiano (máximo 24 variantes) |
| `salida_de` | `Enum`: `ejecucion` | si `predecir_salida` | La salida esperada de cada variante **la calcula CI ejecutándola**, no el autor |

Solo se permiten plantillas de `predecir_salida` (modo `escribir`), `hueco`, `elegir_tipo` y
`compila`, porque en ellas los distractores no dependen de los valores. CI genera cada variante
(`PL05.1~1`, `PL05.1~2`...), la verifica como un reto normal y guarda su instantánea; una persona
revisa la lista de variantes generadas una vez (la muestra `cargo xtask plantilla ver PL05.1`).

```toml
# contenido/distritos/10-gran-hotel-continental/plantillas/PL11.1-cuantos-bytes.toml
id = "PL11.1"
tipo = "predecir_salida"
titulo = "¿Cuántos bytes ocupa?"
nivel = "N2"
conceptos = ["C11.5", "C07.4"]
estado = "revisado"
enunciado = "¿Qué imprime este programa?"
codigo = '''
fn main() {
    let palabra = String::from("{{palabra}}");
    println!("{}", palabra.len());
}
'''
libro = "8.2"
explicacion = "`len()` cuenta **bytes**, no letras: «{{palabra}}» ocupa {{explicacion_bytes}}."
salida_de = "ejecucion"

[parametros]
palabra = ["año", "ganzúa", "candado"]
explicacion_bytes = ["4 bytes, porque la ñ ocupa 2", "7 bytes, porque la ú ocupa 2", "7 bytes, uno por letra"]

[verificacion]
resultado = "compila"

[[pistas]]
herramienta = "estetoscopio"
texto = "¿`len()` cuenta letras o casillas de la cinta de teletipo?"

[[pistas]]
herramienta = "rayos_x"
texto = "Busca letras con tilde o eñe: ocupan dos casillas."
lineas = [2]

[[pistas]]
herramienta = "chuleta"
texto = "`\"té\".len()` vale 3."

[predecir_salida]
modo = "escribir"
```

### 1.19 Los tipos en Rust: fuente, compilado y vista

Tres representaciones, tres responsabilidades (arquitectura §4.4: la interfaz no ve soluciones
que no necesita para pintar).

| Representación | Dónde | Para qué |
|---|---|---|
| **Fuente** (`RetoFuente`) | `xtask` (nativo) | Leer el TOML tal cual lo escribe el autor; `#[serde(deny_unknown_fields)]`; un campo `Option` por cada tabla de tipo |
| **Compilado** (`Reto`) | `nucleo` (también en WASM) | Lo que viaja en el JSON por distrito: el tipo como `enum` con datos, marcadores resueltos en posiciones, resultados precalculados, fichas traducidas |
| **Vista** (`VistaReto`) | Frontera con TypeScript | Lo que pinta la interfaz: enunciado, código con huecos, opciones barajadas. **Sin** aceptadas y sin tabla de resultados |

Esquema (no compilado). En S5, `RetoFuente` quedó en `xtask` y en `nucleo` van solo los tipos
compilados, para que el WASM no cargue con `toml` ni `schemars`:

```rust
// crates/nucleo/src/contenido/reto.rs (esquema)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reto {
    pub id: RetoId,
    pub titulo: String,
    pub nivel: Nivel,
    pub conceptos: Vec<ConceptoId>,    // el primero es el principal
    pub plataformas: Plataformas,
    pub enunciado: TextoRico,          // ya convertido a árbol (sin Markdown suelto)
    pub codigo: Option<CodigoMarcado>, // texto + posiciones de huecos y zonas (línea, columna)
    pub verificacion: Verificado,      // lo que dijo rustc (de la instantánea)
    pub pistas: [Pista; 3],
    pub explicacion: TextoRico,
    pub libro: SeccionLibro,
    pub guion: Option<GuionId>,
    pub cuerpo: Cuerpo,                // lo propio de cada tipo
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Cuerpo {
    OpcionMultiple { opciones: Vec<Opcion>, varias: bool, orden_fijo: bool },
    PredecirSalida { modo: ModoSalida, candidatas: Vec<Alternativa>, conocidas: Vec<Alternativa> },
    Compila { pide_linea: bool, motivos: Vec<Opcion>, salidas: Vec<Alternativa> },
    Hueco { modo: ModoHueco, huecos: Vec<Hueco>, tabla: TablaResultados },
    Ordenar { fichas: Vec<FichaLinea>, orden: OrdenParcial, trampas: Vec<Trampa> },
    Arreglar { zonas: Vec<Zona>, tabla: TablaResultados, salida_esperada: String },
    ElegirTipo { opciones: Vec<String>, filas: Vec<FilaTipo> },
    EncontrarBug { culpables: Vec<u16>, tabla: TablaResultados, tentadoras: Vec<Tentadora> },
    CompletarMatch { paleta: Vec<String>, brazos: Vec<Brazo>, tabla: TablaResultados },
    Escribir { forma: FormaEscribir, firmas: Vec<String>, plantilla: String, visibles: Vec<PruebaVisible> },
    Traza { columnas: Vec<String>, lineas: Vec<u16>, esperado: Vec<Vec<EstadoCasilla>> },
    LeerFicha { ficha: FichaEscribano, preguntas: Vec<PreguntaFicha> },
    Senalar { pregunta: TextoRico, lineas: Vec<u16> },
    Encargo { etapa: String, validacion: ValidacionEncargo },
    Montaje { pasos: Vec<RetoId> },
}

/// Lo que dijo rustc de una combinación concreta de respuestas (precalculado en CI).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoPrecalculado {
    pub respuestas: Vec<Fichas>,       // una por hueco, ya normalizada (2.3)
    pub resultado: ResultadoRustc,     // Compila { salida } | NoCompila { errores } | Panico { .. }
    pub ficha: Option<FichaEscribano>, // el mensaje real, traducido
}
```

Las pruebas ocultas de `escribir` **no viajan** en el JSON de la web (allí no sirven); en
escritorio van dentro del instalador, en un archivo que solo lee el backend de Tauri. El resto
del contenido sí viaja con sus soluciones, como ya aceptó la arquitectura (§2.4).

**JSON Schema:** `cargo xtask esquema` lo genera con `schemars` desde `RetoFuente`. Como cada
tipo es una tabla opcional, el esquema derivado no sabe que `tipo = "hueco"` exige `[hueco]`;
`xtask` añade un `allOf` con una cláusula `if`/`then` por tipo para que VS Code lo marque al
escribir. El esquema tiene que ser del **borrador 7**, el que mejor entiende Taplo (`schemars` 1.x genera
el 2020-12 si no se le dice otra cosa), y sin los `null` de los `Option`, que en TOML no existen
[verificado en S5].

### 1.20 Lo que se genera: un JSON por distrito

```text
app/static/contenido/
├─ indice.json                       # distritos, cajas, conceptos, insignias, glosario, libro (sin retos)
└─ distritos/
   ├─ 05-el-puerto.3f9a1c.json       # retos + guiones resueltos + fichas del Escribano del distrito
   └─ ...
```

| Archivo | Contenido | Tamaño estimado (brotli) | Presupuesto (arquitectura §4.11) |
|---|---|---|---|
| `indice.json` | 17 distritos, 148 conceptos, ≈300 malentendidos, ≈120 términos, 118 insignias (K47) | 14-18 KB [estimación, hecha con 40 insignias: se recalcula con 118] | ≤ 20 KB |
| Distrito medio (35 retos, 4 guiones con sus pasos ya calculados) | ≈ 150 KB sin comprimir | 25-35 KB [estimación] | ≤ 40 KB |
| Archivo Municipal (70 retos, 12 guiones) | ≈ 300 KB sin comprimir | 50-60 KB [estimación] | **Se pasa**: se parte en dos archivos, uno por sala (`p06a` y `p06b`) |

Los guiones viajan **ya resueltos** (cada paso con su escena y su disposición a un ancho de
referencia de 480 unidades SVG); el núcleo solo recalcula la disposición si el ancho real difiere
(arquitectura §4.4, `motor.guion(id, ancho)`). `cargo xtask presupuesto` falla si un archivo se
pasa.

---

## 2. Normalización y corrección de respuestas

### 2.1 Principios

1. **El núcleo decide.** Toda corrección vive en `nucleo::evaluar` (Rust, compilado a WASM). La
   interfaz envía una `Respuesta` y recibe una `Evaluacion`; nunca compara nada por su cuenta
   (arquitectura §4.2).
2. **Lo precalculado manda.** Si la respuesta del jugador, una vez normalizada, está en la tabla
   que CI calculó con `rustc`, el veredicto y la ficha del Escribano salen de esa tabla.
3. **Desconocido no es incorrecto.** Si la respuesta no está en ninguna lista, la web lo dice con
   honradez (no puede compilar) y el escritorio la compila de verdad (2.8).
4. **La explicación llega siempre**, con acierto o con fallo (temario D9, arquitectura §4.2).
5. **Lo que se ve usa Lezer; lo que se evalúa usa el lexer de `rustc`** (arquitectura §4.9).

```mermaid
flowchart TD
  R["Respuesta del jugador"] --> N["Normalizar según el tipo<br/>(salida, fichas, orden)"]
  N --> A{"¿Está entre las aceptadas?"}
  A -- sí --> OK["Acierto<br/>(con nota si es válida pero no la ideal)"]
  A -- no --> T{"¿Está en la tabla precalculada<br/>o entre las incorrectas conocidas?"}
  T -- sí --> F["Fallo con su malentendido,<br/>su feedback y el error real de rustc"]
  T -- no --> P{"¿Plataforma?"}
  P -- web --> D["Respuesta desconocida:<br/>se muestran las válidas, no se puede compilar aquí"]
  P -- escritorio --> C["Taller: compilar y probar<br/>(sección 5)"]
  C --> V{"¿Compila y hace lo esperado?"}
  V -- sí --> OK2["Acierto + aviso al autor:<br/>respuesta nueva válida"]
  V -- no --> F2["Fallo con la ficha real del Escribano"]
  OK & OK2 & F & F2 & D --> X["Explicación siempre"]
```

### 2.2 Salidas de texto (predecir la salida, programas del taller)

**Reglas de normalización** (las dos salidas, la esperada y la escrita, pasan por lo mismo):

| # | Regla | Por qué | Ejemplo que pasa a ser igual |
|---|---|---|---|
| 1 | `\r\n` y `\r` se convierten en `\n` | Quien pega texto en Windows trae `\r\n` | `"5\r\n"` = `"5\n"` |
| 2 | Se quitan los espacios y tabuladores **al final** de cada línea | Son invisibles en la terminal | `"Total: 750  "` = `"Total: 750"` |
| 3 | Se quitan las líneas vacías **al final** | `println!` añade un salto final que nadie ve | `"lingotes\n\n"` = `"lingotes"` |
| 4 | Vocal + tilde combinante, `n` + virgulilla y `u` + diéresis se juntan en un carácter | Algunos sistemas pegan «año» como `n` + `◌̃` | `"an\u{303}o"` = `"año"` |

**Lo que sí cuenta:** mayúsculas, tildes, puntuación, comillas, los espacios al principio de la
línea y los espacios repetidos dentro de la línea (un reto de formato con `{:>5}` depende de
ellos), y las líneas vacías intermedias o iniciales. Así lo pide el temario (T02) y así lo ve una
persona en su terminal.

La regla 4 se resuelve con una tabla de 15 caracteres del español en vez de la normalización
Unicode completa: el *crate* `unicode-normalization` arrastra tablas grandes y el WASM tiene un
presupuesto de 200 KB (canon d.17; arquitectura §4.11). Si algún día hace falta otro idioma, se cambia.

Implementación de referencia, compilada con `--test` (6 pruebas, todas pasan) **[verificado]**:

```rust
/// Junta vocal + tilde combinante (y n + virgulilla, u + diéresis) en un solo carácter.
fn componer_espanol(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut letras = texto.chars().peekable();
    while let Some(c) = letras.next() {
        let compuesta = match (c, letras.peek()) {
            (base, Some(&'\u{301}')) => match base {
                'a' => Some('á'), 'e' => Some('é'), 'i' => Some('í'), 'o' => Some('ó'), 'u' => Some('ú'),
                'A' => Some('Á'), 'E' => Some('É'), 'I' => Some('Í'), 'O' => Some('Ó'), 'U' => Some('Ú'),
                _ => None,
            },
            ('n', Some(&'\u{303}')) => Some('ñ'),
            ('N', Some(&'\u{303}')) => Some('Ñ'),
            ('u', Some(&'\u{308}')) => Some('ü'),
            ('U', Some(&'\u{308}')) => Some('Ü'),
            _ => None,
        };
        match compuesta {
            Some(letra) => {
                salida.push(letra);
                letras.next(); // se salta la marca combinante
            }
            None => salida.push(c),
        }
    }
    salida
}

/// Reglas 1 a 4. Mayúsculas, tildes, puntuación y espacios iniciales o interiores SÍ cuentan.
pub fn normalizar_salida(texto: &str) -> Vec<String> {
    let texto = componer_espanol(&texto.replace("\r\n", "\n").replace('\r', "\n"));
    let mut lineas: Vec<String> = texto.split('\n').map(|l| l.trim_end().to_string()).collect();
    while lineas.last().is_some_and(|l| l.is_empty()) {
        lineas.pop();
    }
    lineas
}

/// ¿Coinciden? Y, para pintar las diferencias, qué líneas coinciden una a una.
pub fn comparar_salidas(esperada: &str, escrita: &str) -> (bool, Vec<bool>) {
    let (e, j) = (normalizar_salida(esperada), normalizar_salida(escrita));
    let marcas: Vec<bool> = (0..e.len().max(j.len())).map(|i| e.get(i) == j.get(i)).collect();
    (e == j, marcas)
}
```

**Diferencias para el panel de resultado.** Al fallar, el panel pone la salida real y la escrita
**una al lado de la otra** (temario T02). El núcleo devuelve la comparación línea a línea y,
dentro de cada línea distinta, la diferencia por caracteres calculada con `similar` 3.3.0
(arquitectura §3.1). La interfaz solo pinta: línea igual sin marca; línea distinta con fondo de
error suave, icono ✕ y la parte distinta subrayada; línea que falta o sobra con el texto
«(falta esta línea)» o «(sobra esta línea)». Nunca solo color.

**Pánicos.** Si el programa entra en pánico, la salida que cuenta es la estándar hasta el
pánico. El mensaje de la inspectora (la salida de error) se normaliza aparte: la primera línea de
`rustc 1.100` incluye un identificador de hilo que cambia en cada ejecución
(`thread 'main' (14284) panicked at src/main.rs:5:18:`) **[verificado]**; se sustituye por
`(…)` antes de comparar y se compara solo la **línea** de `panicked at` y la segunda línea (el
mensaje). La nota final sobre `RUST_BACKTRACE` se descarta.

**Salida de error mezclada.** Si un programa escribe en las dos salidas (`println!` y
`eprintln!`), el orden en que llegan a una tubería no está garantizado. Regla de autoría: en
`predecir_salida` no se mezclan; si un reto necesita las dos, se muestran en dos cajas («Pantalla»
y «Avisos del programa») y se comparan por separado.

### 2.3 Fichas: huecos, arreglos, brazos de `match` y líneas de un arreglo

Una respuesta de código no se compara como texto, sino como **lista de fichas** del lexer real de
`rustc` (`ra-ap-rustc_lexer` =0.190.0, arquitectura §3.1). Su función es
`tokenize(input: &str, frontmatter_allowed: FrontmatterAllowed) -> impl Iterator<Item = Token>`
y cada `Token` trae solo su `kind` y su longitud **[verificado en docs.rs]**.

**Algoritmo:**

1. Se tokeniza la respuesta con `FrontmatterAllowed::No`.
2. Se descartan `Whitespace`, `LineComment` y `BlockComment` (salvo comentarios de documentación,
   que no se esperan en una respuesta).
3. Cada ficha que queda se guarda como `(clase, texto)`, donde `texto` es el trozo exacto de la
   respuesta (así `"hola"` y `"hola "` son literales distintos, y `1_000` y `1000` también).
4. **Regla de las fichas pegadas.** El lexer de `rustc` emite los signos de uno en uno: no tiene
   fichas para `->`, `::`, `..` ni `==`, solo `Minus`, `Gt`, `Colon`, `Dot`, `Eq`...
   **[verificado: las 43 variantes de `TokenKind`]**. Es el parser quien junta dos signos cuando
   van **pegados**. Por eso, cuando un signo sigue a otro signo sin espacio entre ellos, se marca
   como «pegado al anterior» (lo que en Rust se llama *spacing joint*). Sin esa marca, `- >`
   contaría como `->`, y `- >` no compila **[verificado]**.
5. Dos respuestas son iguales si sus listas de `(clase, texto, pegado)` son iguales.
6. Si el lexer devuelve `Unknown`, un literal sin cerrar o un comentario de bloque sin cerrar, la
   respuesta se trata como desconocida (2.8) y se dice por qué: «Hay unas comillas sin cerrar».

**Qué se considera igual y qué no** (todos los casos «no compila» están comprobados con
`rustc 1.100` **[verificado]**):

| Respuesta canónica | Respuesta del jugador | ¿Igual? | Por qué |
|---|---|---|---|
| `&str` | `& str` | Sí | Un espacio entre `&` y un nombre no cambia nada (compila) |
| `n * 3` | `n*3` | Sí | Espacios entre fichas que no son signos pegados |
| `texto.len()` | `texto . len()` | Sí | También compila |
| `-> u32` | `- > u32` | **No** | `->` son dos signos pegados; separados, `rustc` dice ``expected one of `->`, `where`, or `{`, found `-` `` |
| `String::from` | `String : : from` | **No** | Igual con `::` |
| `0..3` | `0 . . 3` | **No** | Igual con `..` |
| `"hola"` | `"hola "` | **No** | El texto de un literal cuenta entero |
| `n * 3` | `n * 3 // el triple` | Sí | Los comentarios se descartan |
| `1000` | `1_000` | **No** | Son el mismo número, pero no la misma ficha: si se quieren las dos, se listan las dos |
| `&&x` | `& &x` | **No** | Con signos pegados es otra cosa en otros contextos (`a && b` frente a `a & &b`); si las dos valen, se listan las dos |
| `Ficha::Verde(cantidad)` | `Ficha::Verde(c)` | **No** | No se renombran variables. Si el reto admite cualquier nombre, el brazo del `match` se diseña para que el nombre venga dado (como en R09.51) |

Esquema del código (el *crate* no está en la caché de este equipo y no se ha compilado aquí;
se fija en el spike S5):

```rust
// crates/nucleo/src/fichas.rs (esquema)
use ra_ap_rustc_lexer::{tokenize, FrontmatterAllowed, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ficha { pub clase: ClaseFicha, pub texto: String, pub pegada: bool }

pub fn fichas(respuesta: &str) -> Result<Vec<Ficha>, FichaRara> {
    let mut salida = Vec::new();
    let (mut pos, mut anterior_era_signo, mut hubo_hueco) = (0usize, false, false);
    for t in tokenize(respuesta, FrontmatterAllowed::No) {
        let texto = &respuesta[pos..pos + t.len as usize];
        pos += t.len as usize;
        match t.kind {
            TokenKind::Whitespace | TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } => {
                hubo_hueco = true;
                continue;
            }
            TokenKind::Unknown => return Err(FichaRara::Desconocida(texto.into())),
            _ => {}
        }
        let es_signo = clase_de(&t.kind) == ClaseFicha::Signo;
        let pegada = es_signo && anterior_era_signo && !hubo_hueco;
        salida.push(Ficha { clase: clase_de(&t.kind), texto: texto.into(), pegada });
        (anterior_era_signo, hubo_hueco) = (es_signo, false);
    }
    Ok(salida)
}
```

La misma función normaliza, en CI, las respuestas aceptadas y las incorrectas conocidas antes de
guardarlas: en el JSON viajan ya como listas de fichas y el núcleo solo compara listas.

### 2.4 Ordenar líneas: varias soluciones válidas

**Evaluación en el núcleo** (función pura, verificada con pruebas **[verificado]**):

1. Si el jugador usó una línea trampa, el veredicto es fallo con el malentendido de esa trampa
   (y, si hay varias trampas, con el de la primera que aparece).
2. Si sobran o faltan fichas, fallo («Faltan 2 líneas»).
3. Se recorre el orden correcto posición a posición: fuera de un grupo libre, la ficha propuesta
   tiene que ser la misma (se compara el texto, así dos `}` son intercambiables sin declararlo);
   dentro de un grupo libre, el conjunto de fichas del grupo tiene que coincidir, en cualquier
   orden.

```rust
/// `correcto`: orden del código; `libres`: grupos de posiciones consecutivas (desde 0)
/// cuyo orden interno da igual. Las fichas se comparan por texto.
pub fn orden_valido(correcto: &[&str], libres: &[Vec<usize>], propuesto: &[&str]) -> bool {
    if correcto.len() != propuesto.len() {
        return false;
    }
    let mut i = 0;
    while i < correcto.len() {
        match libres.iter().find(|g| g.first() == Some(&i)) {
            Some(grupo) => {
                let fin = i + grupo.len();
                let mut a: Vec<&str> = correcto[i..fin].to_vec();
                let mut b: Vec<&str> = propuesto[i..fin].to_vec();
                a.sort();
                b.sort();
                if a != b {
                    return false;
                }
                i = fin;
            }
            None => {
                if correcto[i] != propuesto[i] {
                    return false;
                }
                i += 1;
            }
        }
    }
    true
}
```

**Respuesta línea a línea:** las fichas en una posición válida llevan ✓; las demás, ✕ y un
texto que explica la dependencia rota cuando el núcleo la conoce («Esta línea usa `paradas`, que
todavía no existe»). Las trampas usadas se explican una a una (temario T05).

**Qué garantiza CI** (detalle en 3.4): que **todos** los órdenes que el núcleo aceptará compilan
y dan la salida esperada (se generan todas las permutaciones de los grupos libres), y que no hay
órdenes válidos sin declarar (se prueban los intercambios de líneas vecinas y una muestra de
permutaciones; con `exhaustivo = true`, todas).

### 2.5 Errores esperados: código, línea y avisos

`rustc --error-format=json` emite una línea JSON por diagnóstico, con `$message_type`, `message`,
`code` (`{ code, explanation }` o `null`), `level`, `spans`, `children` y `rendered`
**[verificado]**. CI y el taller los leen así:

| Paso | Regla | Por qué |
|---|---|---|
| 1 | Se ignoran los diagnósticos sin `spans` («aborting due to 1 previous error; 2 warnings emitted», que tiene `level = "error"`, y el `failure-note` final) | Si se contaran, todo programa que no compila tendría un error de más **[verificado]** |
| 2 | `codigo` = `code.code` si existe; si es `null`, `sintaxis` | Los errores del analizador no tienen código (``expected `;`, found `println` ``) **[verificado]** |
| 3 | Los *lints* que deniegan llegan con `level = "error"` y su nombre como código (`arithmetic_overflow` en `let total = carga + 10;` con `carga: u8 = 250`) | Se declaran con ese nombre **[verificado]** |
| 4 | `linea` = `line_start` del primer *span* con `is_primary = true` | Es la línea de la marca `^^^`; las demás (`---`) son **relacionadas** y también se guardan |
| 5 | Las columnas (`column_start`) cuentan **caracteres**, no bytes: con `let año_ñu = 1;` delante en la misma línea, `rustc` da la columna 33 cuando en bytes sería 35 **[verificado]** | La interfaz las usa tal cual para colocar subrayados (CodeMirror cuenta en UTF-16; para el español coinciden; por eso se prohíben caracteres fuera del plano básico, 1.3) |
| 6 | La comparación con `[verificacion].errores` es de **conjuntos** de `(codigo, linea)` | `rustc` puede dar varios errores a la vez: `Ficha::Verde => cantidad` da E0532 y E0425 en la misma línea **[verificado]** |
| 7 | Los avisos (`level = "warning"`) se comparan con `avisos` como conjunto de nombres | Un aviso no declarado sería una nota al margen del Escribano que nadie escribió. La regla obliga a decidir: o se arregla el código o se declara y se explica |

En el juego, el jugador no escribe códigos de error: en `compila` elige un motivo en lenguaje
llano (cada motivo correcto corresponde al error real) y, en N3, toca la línea; la línea se
compara con la del primer error.

### 2.6 Cómo se corrige cada tipo

| Tipo | `Respuesta` que envía la interfaz | Acierto | Acierto con nota | Fallo |
|---|---|---|---|---|
| `opcion_multiple` | `Opcion { indice }` o `Opciones { indices }` | La correcta (o exactamente las correctas) | — | Cualquier otra: feedback de esa opción |
| `predecir_salida` | `Texto { texto }` o `Opcion { indice }` | Igual a la real tras 2.2 | — | Feedback de la conocida si coincide; si no, diferencias línea a línea |
| `compila` | `Compila { compila, motivo, linea, salida }` | Paso 1 y paso 2 correctos (y línea si se pide) | — | Paso 1 mal: fallo. Paso 1 bien y paso 2 mal: **«casi»**: sin piloto, el 60 % del botín de la rueda y, para el dominio, un fallo (K34; canon d.4) |
| `hueco` | `Huecos { valores }` | Cada valor en las aceptadas de su hueco (o la tupla en `soluciones`) | Aceptada con `nota` | Incorrecta conocida, combinación de la tabla o desconocida (2.8) |
| `ordenar` | `Orden { fichas }` | 2.4 | — | Trampa, ficha mal colocada, faltan o sobran |
| `arreglar` | `Zonas { valores }` o `Opcion { indice }` | Arreglo aceptado y sin fichas prohibidas | Aceptado no `recomendado` | Incorrecto conocido o desconocido |
| `elegir_tipo` | `Tipos { por_fila }` | Todas las filas con `mejor` | Alguna en `validos` | Alguna en `desaconsejados` o imposible |
| `encontrar_bug` | `Bug { linea, arreglo }` | Línea culpable y arreglo aceptado | Arreglo con `nota` | Línea tentadora (con su feedback), arreglo incorrecto o desconocido |
| `completar_match` | `Brazos { patrones }` | Fila de la tabla marcada como aceptada | Aceptada con nota (p. ej. `_`) | Cualquier otra fila (con su E0004, E0532... real) |
| `traza` | `Casillas { valores }` | ≥ 90 % de casillas correctas (temario T10) | — | Menos del 90 %: se marcan las casillas mal |
| `leer_ficha` | `Opciones { por_pregunta }` | Todas | — | Cualquiera mal |
| `senalar` | `Lineas { lineas }` | El conjunto exacto | — | Otro conjunto |
| `escribir` | `RegistrarTaller { informe }` (arquitectura §4.4) | Todas las pruebas pasan | — | Alguna falla o no compila |

**Conversión al sistema de dominio.** Las reglas de Leitner (con los tres ajustes de
`sistemas-de-juego.md`, S9) viven en `nucleo::dominio`; aquí solo se fija qué `Resultado`
(temario §6.3) produce cada evaluación: acierto o acierto con nota
al primer intento sin pistas = `Limpio` (o `LimpioConDudas` si el jugador marcó poca seguridad);
acierto tras pedir pistas = `ConPistas(n)`; fallo = `Fallo`. El «casi» del paso 2 de `compila`
cuenta como `Fallo` (K34). El silenciador no cambia nada para el dominio: si la combinación falla,
es un `Fallo` normal, aunque no se encienda piloto (K30), y si acierta, el resultado es el mismo que
sin él (`Limpio` o `LimpioConDudas` si no se pidieron pistas): **un acierto con silenciador no es
`ConPistas(2)`**, porque el silenciador no es una pista. Se gasta al probar la combinación, acierte
o falle (también con un «casi»); con «No lo sé todavía» no se gasta. Eso lo lleva la mecánica de la
caja (sistemas §3.10), no la evaluación [usuario FP13, regla 3]. «No lo sé todavía» es mejor que un fallo:
no sube la llave y, desde la caja de Leitner 3, la baja una (K86). Las reglas exactas son las del
canon d.4 y d.8.

```rust
// crates/nucleo/src/evaluar.rs (esquema)
pub struct Evaluacion {
    pub veredicto: Veredicto,                  // Abierta | AbiertaConNota | Alarma | Desconocida
    pub nota: Option<TextoRico>,               // válida pero no la ideal
    pub malentendidos: Vec<MalentendidoId>,    // los de la opción o ficha elegida
    pub feedback: Option<TextoRico>,           // bloque 3 del panel («por qué tentaba»)
    pub marcas: Vec<MarcaElemento>,            // por hueco, por línea, por fila, por casilla
    pub diferencias: Option<DiferenciaSalida>, // predecir la salida
    pub ficha: Option<FichaEscribano>,         // el error real de rustc, ya traducido
    pub explicacion: TextoRico,                // siempre
    pub para_dominio: Resultado,               // Limpio | LimpioConDudas | ConPistas(n) | Fallo
}
```

### 2.7 Código escrito: pruebas ocultas

Se juzga en el taller de escritorio por **comportamiento** (pruebas que pasan o no), nunca por el
texto del código ni por el texto de los mensajes de `rustc` del jugador, que puede tener otra
versión (arquitectura §5.1). El diseño completo está en la [sección 5](#5-taller-de-escritorio-retos-de-código-real).

### 2.8 Respuestas desconocidas

Pasa cuando una respuesta escrita (hueco, arreglo, brazo, línea de un *bug*) no está en ninguna
lista ni en la tabla precalculada.

| Plataforma | Qué ve el jugador | Qué cuenta |
|---|---|---|
| Web | «No tengo esa respuesta en mis planos. Estas son las que sí abren la caja: [...]. Si crees que la tuya también vale, pruébala en la versión de escritorio o en el Playground oficial.» Botones: «Ver las respuestas válidas», «Abrir en el Playground oficial» (con el aviso de la arquitectura §5.2) | **Intento neutro**: ni acierto ni fallo; no se enciende ningún piloto ni se pierde botín. El reto vuelve más tarde en la misma caja y su siguiente acierto cuenta como `ConPistas(3)`, porque el jugador ya vio las respuestas |
| Escritorio | El taller compila el programa con esa respuesta y lo ejecuta (o pasa las pruebas, si las hay). Si funciona: acierto y el mensaje «Tu respuesta no estaba en mis planos y funciona: queda anotada». Si no: fallo con la ficha real del Escribano | Lo que diga la compilación |

El escritorio guarda las respuestas nuevas válidas en `propuestas.json` (en la carpeta de datos
del juego). En Ajustes, «Exportar propuestas» crea un archivo que el jugador puede enviar a quien
mantiene el contenido; CI las compila y, si valen, se añaden a la lista (temario §7.3, umbral de
3 reclamaciones). Nada se envía solo.

---

## 3. Pipeline de validación en CI

### 3.1 Vista general

Dos velocidades, como fija la arquitectura (§4.6): `cargo xtask contenido` al guardar (sin
`rustc`, menos de 2 segundos) y `cargo xtask contenido --verificar` en cada *push* y *pull
request* (con `rustc`).

```mermaid
flowchart LR
  subgraph RAPIDO["Rápido: al guardar (sin rustc)"]
    L["1. Leer TOML y Markdown"] --> E["2. Esquema y campos"]
    E --> X["3. Referencias cruzadas"]
    X --> S["4. Reglas de estilo y de código"]
    S --> G["5. Guiones: comprobador de juguete"]
  end
  subgraph LENTO["Completo: en CI (con rustc 1.100.0)"]
    J["6. Generar trabajos<br/>(variantes, huecos, órdenes, paleta)"] --> K{"7. ¿En la caché?"}
    K -- no --> C["8. Compilar en nativo"]
    C --> W["9. Ejecutar en nativo (3 veces)<br/>y en wasm32-wasip1"]
    K -- sí --> R
    W --> R["10. Comparar con lo declarado"]
    R --> T["11. Triple coherencia de guiones<br/>y sondas de liberación"]
    T --> I["12. Instantáneas y fichas del Escribano<br/>(traducción completa)"]
  end
  G --> J
  I --> O["13. JSON por distrito, índice, esquema<br/>+ presupuesto de tamaño"]
```

### 3.2 Fases y qué comprueba cada una

| Fase | Comprueba | Ejemplo de mensaje si falla |
|---|---|---|
| 1. Leer | TOML y Markdown bien formados; UTF-8 sin BOM; LF | `R05.52: línea 14 del TOML: se esperaba '=' después de 'zonas'` |
| 2. Esquema | Campos obligatorios, tipos, valores de los `Enum`, ningún campo desconocido, una sola tabla de tipo y que coincide con `tipo` | `R03.51: el campo «aceptada» no existe. ¿Querías decir «aceptadas»?` |
| 3. Referencias | Conceptos, malentendidos, guiones, logros, libro, etapas de `examples/`, distritos; cada reto en una sola ranura; 3 cajas obligatorias de 4 a 6 ruedas y caja blindada de 6; al menos 2 variantes por ranura con su concepto como principal; sin ciclos de desbloqueo | `R06.51: el malentendido «mut-en-la-variable-del-pase» no está en malentendidos.toml` |
| 4. Estilo y código | Longitudes, columnas, líneas por capítulo, identificadores ASCII, sin tabuladores ni emoji, marcadores bien formados, tres pistas en orden, la pista no contiene la respuesta, opciones sin «todas las anteriores», plan del Jefe con `:::regla` y `:::escribano` | `R04.52: línea 4 del código: 74 columnas (máximo 72)` |
| 5. Guiones | Cada guion pasa por el comprobador de juguete; los pasos cubren todas las líneas con código salvo las justificadas | `G06-estante: el paso de la línea 4 da E0502 pero el guion declara que compila` |
| 6. Trabajos | Expande cada reto en las compilaciones necesarias (3.4) | — |
| 7. Caché | Clave = SHA-256 de (código, opciones de `rustc`, versión de la *toolchain*, objetivo) | — |
| 8. Compilar | `rustc` en nativo con las opciones fijas (3.3) | — |
| 9. Ejecutar | Tres ejecuciones en nativo (determinismo) y una en `wasm32-wasip1` con el *sandbox* del taller | `R11.4: la salida cambia entre ejecuciones (¿un HashMap recorrido en orden?)` |
| 10. Comparar | Resultado, errores, avisos, salida, pánico; aceptadas equivalentes a la canónica; incorrectas de verdad incorrectas; órdenes; paleta; impostores cazados | `R03.51: la aceptada «3 * n» imprime «42» (bien); la incorrecta «n * 3;» da E0308 en la línea 1, pero declaras la línea 2` |
| 11. Coherencia | Guion = comprobador = `rustc` (código, línea principal y líneas relacionadas); salida simulada = salida real; sonda = orden de liberación de la lámina | `G05-mover-string: rustc marca como relacionadas las líneas 2 y 3; el comprobador, solo la 3` |
| 12. Instantáneas | Se regeneran y se comparan con las del repositorio; cada mensaje, etiqueta y `help:` tiene traducción | `Falta traducir la etiqueta «value used here after partial move» (E0382, en R08.5)` |
| 13. Generar | JSON por distrito con *hash* en el nombre, `indice.json`, esquema; presupuesto de tamaño | `06-archivo-municipal.json pesa 58 KB con brotli (máximo 40 KB): pártelo por salas` |

Todos los mensajes de CI están en español, dicen el archivo, la línea si la hay, qué se esperaba
y qué se encontró. Son el primer profesor del autor: un principiante tiene que entenderlos.

### 3.3 Cómo se compila y ejecuta cada fragmento

**Disposición:** cada trabajo se compila en una carpeta temporal propia con el código en
`src/main.rs` y con esa carpeta como directorio de trabajo, para que los mensajes digan
`--> src/main.rs:5:16`, como en un proyecto de Cargo (convención del temario §3.3). El *crate* se
llama `golpe` (aparece en algún mensaje, como el E0601 «`main` function not found in crate
`golpe`»).

**Compilación en nativo** (Linux en CI; el mismo comando sirve en Windows):

```text
rustc --edition 2024 --crate-name golpe --crate-type bin
      --error-format=json --color never
      -C debug-assertions=on -C overflow-checks=on
      src/main.rs -o golpe
```

- Sin `-O`: los desbordamientos entran en pánico como con `cargo run` en modo depuración, que es
  lo que el temario enseña (con `-O`, R02.9, `cerrojos += 10` sobre un `mut`, imprime `4`, temario
  §9.1). Con valores que el compilador conoce, `250u8 + 10` no compila ni con `-O`: lo rechaza el
  aviso que deniega `arithmetic_overflow` (canon K114). Por eso el valor de un pánico por
  desbordamiento viene de un parámetro, de la entrada o de una variable `mut` con asignación
  compuesta (plan 2.2.8).
- `--test` en los retos de La Maqueta (`pruebas_pasan`, `pruebas_fallan`).
- Entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME` y `RUSTUP_TOOLCHAIN=1.100.0`; nunca
  `RUSTC_BOOTSTRAP` (desbloquearía funciones inestables).
- Tiempo máximo: 30 s por compilación.

**Ejecución en nativo:** tres veces seguidas, 5 s de tope cada una, salida cortada a 64 KB,
entrada y argumentos del reto. Se exige la misma salida las tres veces (3.5).

**Ejecución en WASM:** se compila además con `--target wasm32-wasip1` y se ejecuta con **el
mismo código del taller** (*crate* `taller`, sección 5), con sus límites, sin archivos, sin red,
con el generador aleatorio de WASI sembrado con un valor fijo (`WasiCtxBuilder::secure_random` e
`insecure_random` aceptan un generador propio **[verificado en docs.rs, wasmtime-wasi 51.0.1]**).
Si la salida difiere de la nativa, el reto falla con «Este programa no imprime lo mismo en el
taller que en tu terminal» (3.5). Esto exige que `taller` compile en Linux, con el Job Object
de Windows detrás de `cfg(windows)` (pendiente para la arquitectura, sección 10).

**Tiempos medidos en este equipo** (Windows 11, `rustc 1.100.0`, programa de 13 líneas, media de
10) **[verificado]**:

| Operación | Tiempo |
|---|---|
| Compilar y enlazar (`rustc ... -o golpe.exe`) | 306 ms |
| Solo comprobar (`--emit=metadata`) | 147 ms |

### 3.4 Trabajos de verificación por tipo de reto

| Tipo | Trabajos que genera | Compilaciones típicas |
|---|---|---|
| Todos | `codigo` (con contenido inicial o canónica) | 1 |
| Todos con chuleta con código | La chuleta | +1 |
| `hueco` | Cada aceptada con el resto en su canónica; cada solución enlazada; cada incorrecta y combinación incorrecta | 3 a 8 |
| `hueco` con fichas | Todas las combinaciones de fichas en todos los huecos (como `completar_match`) | hasta 216 |
| `ordenar` | Todas las permutaciones permitidas por los grupos libres (producto de factoriales); cada trampa en su sitio; cada intercambio de dos líneas vecinas no fijas; hasta 200 permutaciones al azar con semilla fija de las fichas móviles (o todas si `exhaustivo` y ≤ 6 fichas) | 20 a 220 (primero con `--emit=metadata`; solo se enlaza y ejecuta lo que pasa) |
| `arreglar` | Programa original; cada arreglo; cada incorrecto; cada propuesta | 4 a 8 |
| `elegir_tipo` | Fila × opción | 15 a 48 |
| `encontrar_bug` | Original; cada arreglo; cada arreglo incorrecto | 4 a 6 |
| `completar_match` | Toda la paleta en todos los brazos | 3 a 216 |
| `escribir` | Plantilla (debe compilar); solución con cada prueba; cada impostor con cada prueba; todo en nativo **y** en WASM | 2 + impostores, × pruebas en ejecución |
| `montaje` | El programa común y la coherencia con cada paso | 1 |
| Guion | `rustc` sobre su código; la sonda, si la hay | 1 o 2 |
| Plantilla | Cada variante como un reto normal | variantes × lo de su tipo |
| Plan del Jefe | Cada bloque de código según su etiqueta | 2 a 6 |

**Las permutaciones pueden no terminar.** En R04.51, intercambiar `paradas -= 1;` con la `}`
que la sigue saca el descuento del bucle y el programa no termina nunca **[verificado: el
verificador de este documento se quedó colgado ahí hasta que se le puso tope]**. Por eso cada
ejecución de CI, también las de permutaciones, lleva el tope de 5 s y de 64 KB de salida de 3.3,
y «no termina» cuenta como resultado distinto del esperado.

**Órdenes no declarados.** Si una permutación no permitida compila **y** da la misma salida, CI
falla: «R04.51: el orden con las líneas 5 y 6 intercambiadas también funciona y no está
declarado. Añade un grupo libre o cambia el código para que el orden importe». Así el núcleo no
rechaza nunca un orden que `rustc` aceptaría (dentro de lo explorado).

**Impostores.** Cada impostor se ejecuta con todas las pruebas; si pasa todas las ocultas, CI
falla: «J06: el impostor «Cuenta palabras en vez de herramientas» pasa todas las pruebas ocultas:
añade una prueba que lo cace».

### 3.5 Determinismo y portabilidad

| Riesgo | Ejemplo real | Qué hace CI | Regla de autoría |
|---|---|---|---|
| Orden de un `HashMap` | Tres ejecuciones del mismo programa dieron tres órdenes distintos **[verificado]** | Ejecuta 3 veces y exige la misma salida | Recorrer un `HashMap` solo para contar o sumar; para imprimir, ordenar antes o usar `BTreeMap` |
| Ancho de puntero | `size_of::<String>()` es 24 en este equipo de 64 bits **[verificado]**; en `wasm32-wasip1`, `usize` mide 32 bits y el resultado será otro **[sin verificar en WASM: el objetivo no está instalado en este equipo]** | Compara nativo con WASM | Ningún reto imprime tamaños de punteros ni `usize::MAX`. Las láminas dicen «en un sistema de 64 bits» (dirección creativa §6.1, regla 7) |
| Hora y azar | `SystemTime::now()`, `rand` | El reloj de WASI se fija y el azar se siembra; además, el validador rechaza `std::time`, `rand` y `std::env` en el código de los retos | Prohibido fuera del proyecto final |
| Hilos | `std::thread::spawn` | El validador lo rechaza | Fuera del temario de la 1.0 |
| Identificador del hilo en los pánicos | `thread 'main' (14284) panicked at` | Se normaliza (2.2) | — |
| Versión del compilador del jugador | Mensajes con otra redacción | En la web se muestra siempre la instantánea de 1.100; el taller juzga por pruebas | La ficha dice «Mensaje de rustc 1.100.0; en tu versión puede cambiar alguna palabra» |

### 3.6 Instantáneas

Por cada reto se guarda en `contenido/instantaneas/<distrito>/<id>.snap` lo que pasó de verdad.
Es un archivo generado pero **versionado**: su *diff* es lo que se revisa cuando algo cambia. Se
gestionan con `insta` (arquitectura §3.1) usando una ruta de instantáneas propia, de modo que
`cargo insta review`, lanzado desde la raíz del repositorio, sirve para aceptarlas una a una; todas, con
`--aceptar` o `INSTA_UPDATE=always` [verificado en S5]. `insta` antepone una cabecera YAML, y S5 dejó
fuera la `huella` y las notas `help:` estructuradas del ejemplo: van en el texto de `rustc`.

Ejemplo (recortado; el diagnóstico y las líneas son los reales de R05.52 **[verificado]**):

```json
{
  "reto": "R05.52",
  "toolchain": "1.100.0 (0ef1bc386 2026-11-09)",
  "huella": "sha256:9c1e…",
  "trabajos": [
    {
      "nombre": "original",
      "compila": false,
      "diagnosticos": [
        {
          "nivel": "error",
          "codigo": "E0382",
          "mensaje": "borrow of moved value: `botin`",
          "principal": { "linea": 8, "columna": 31, "etiqueta": "value borrowed here after move" },
          "relacionadas": [
            { "linea": 6, "columna": 9, "etiqueta": "move occurs because `botin` has type `String`, which does not implement the `Copy` trait" },
            { "linea": 7, "columna": 13, "etiqueta": "value moved here" }
          ],
          "hijos": [
            { "nivel": "note", "mensaje": "consider changing this parameter type in function `guardar` to borrow instead if owning the value isn't necessary", "linea": 1 },
            { "nivel": "help", "mensaje": "consider cloning the value if the performance cost is acceptable", "linea": 7, "sugerencia": ".clone()" }
          ],
          "rendered": "error[E0382]: borrow of moved value: `botin`\n --> src/main.rs:8:31\n  |\n6 |     let botin = String::from(\"lingotes\");\n…"
        }
      ]
    },
    { "nombre": "arreglo:firma=&str,llamada=&botin", "compila": true,
      "salida_nativa": "Guardado: lingotes\nSigo teniendo: lingotes\n",
      "salida_wasm": "Guardado: lingotes\nSigo teniendo: lingotes\n", "ejecuciones_iguales": 3 }
  ]
}
```

### 3.7 Fichas del Escribano: captura, traducción y anotación

1. **Captura.** La instantánea guarda el diagnóstico estructurado y el `rendered` (el texto tal
   cual lo imprime `rustc`), que es lo que se enseña plegado en la ficha («Ver el mensaje
   original de rustc», dirección creativa §6.5).
2. **Traducción.** `xtask` recorre el mensaje principal, cada etiqueta y cada hijo (`help:`,
   `note:`), busca el primer `patron` de `errores-rustc.toml` que encaja y rellena el `texto` con
   los grupos capturados. El resultado es una lista de partes `(original, traducción, posición)`
   que la interfaz usa para iluminar la traducción al pasar el ratón o el foco por cada parte del
   original.
3. **Anotación del código.** Cada etiqueta traducida se coloca en el margen de su línea
   («← aquí la llave pasa a `guardar`», dirección creativa §4.3.4). Un reto puede sustituir una
   anotación con una tabla opcional `[escribano]`:

   ```toml
   [escribano]
   anotaciones = [{ linea = 7, texto = "Aquí `botin` entrega la llave al taller `guardar`." }]
   ```

4. **Cobertura obligatoria.** Si una parte de un mensaje que llega al jugador no tiene
   traducción, CI falla. Un mensaje sin traducir en el juego solo puede aparecer en el taller de
   escritorio (código del propio jugador); ahí se enseña el original con la anatomía general del
   temario (§1.4) y se registra en `propuestas.json` para ampliar el catálogo.
5. **Avisos.** Usan la misma ficha en versión «nota al margen» (dirección creativa §6.5) y las
   mismas reglas de traducción.

En la web no se ejecuta ninguna expresión regular: la ficha llega ya resuelta en el JSON (D10).
En el taller de escritorio, la traducción en vivo la hace el *backend* de Tauri (nativo), con el
*crate* `regex`, con las mismas reglas.

### 3.8 Caché y tiempo total

| Escenario | Trabajos | Tiempo estimado en CI |
|---|---|---|
| Todo el contenido de la 1.0 sin caché (cambio de versión de Rust) | ≈ 4.500 compilaciones (≈ 2.500 de órdenes y paletas, con `--emit=metadata` primero) y ≈ 2.000 ejecuciones | 6-9 min con 4 núcleos [estimación a partir de 3.3] |
| *Pull request* típica (una caja nueva, 8 retos) | ≈ 70 compilaciones | < 1 min |
| `cargo xtask contenido` al guardar (sin `rustc`) | 0 | < 2 s |

La caché vive en `target/contenido-cache/` en local y en `actions/cache` en CI, con la clave de
la fase 7. Extensión del trabajo `contenido` de la arquitectura (§6.4):

```yaml
  contenido:
    needs: rust
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: rustup show                      # 1.100.0 + wasm32-wasip1 (rust-toolchain.toml)
      - uses: Swatinem/rust-cache@v2
      - uses: actions/cache@v4                # versión a confirmar al implementar
        with:
          path: target/contenido-cache
          key: contenido-${{ hashFiles('rust-toolchain.toml') }}-${{ github.sha }}
          restore-keys: contenido-${{ hashFiles('rust-toolchain.toml') }}-
      - run: cargo xtask contenido --verificar --jobs 4
      - run: git diff --exit-code contenido/instantaneas   # instantáneas sin revisar = fallo
```

### 3.9 Cuando cambia la versión de Rust

La versión está fijada en `rust-toolchain.toml` (arquitectura §3.1) para que nada cambie sin
querer. Se revisa cada trimestre (temario §9.3) o cuando una versión nueva trae algo que el
temario necesita.

**Procedimiento** (en una rama aparte):

1. Cambiar la versión en `rust-toolchain.toml`.
2. `cargo xtask contenido --verificar --regenerar`: recompila todo sin caché y escribe las
   instantáneas nuevas junto a las viejas.
3. `cargo xtask contenido diferencias` clasifica cada cambio:

| Clase | Qué cambió | Gravedad | Qué se hace |
|---|---|---|---|
| A | Resultado: lo que compilaba ya no compila, o al revés; otra salida | **Bloquea** | Se corrige el reto o se retira y se crea otro (con `id` nuevo si cambia la respuesta). Si solo cambia la explicación, se sube `revision` |
| B | Código o línea principal de un error | **Bloquea** | Se actualiza `[verificacion]`; se revisan pistas, explicación y lámina que citan la línea |
| C | Redacción de un mensaje, etiqueta o `help:` | Bloquea si queda algo sin traducir | Se ajustan los patrones de `errores-rustc.toml`; se relee la ficha |
| D | Avisos nuevos | Bloquea | Se arregla el código o se declara el aviso |
| E | Formato de los pánicos | Normalmente solo normalización | Se ajusta 2.2 (pasó con el identificador de hilo, temario §9.3) |
| F | Solo el `rendered` (espaciado, orden de notas) | Informativa | Se acepta en bloque tras mirar 5 al azar |

4. Una persona revisa las clases A a D reto a reto (con la vista previa, 7.3) y acepta las
   instantáneas.
5. La nota de versión del juego lo cuenta en llano: «El Escribano habla ahora como rustc 1.10x».

Las partidas no se tocan: los `id` no cambian, y un reto cuya respuesta cambia pasa a ser otro
reto. Un cambio de **edición** de Rust (una hipotética 2027) no es un cambio trimestral: es un
proyecto con su propia revisión del temario.

---

## 4. Motor de visualizaciones

### 4.1 Tres capas, una responsabilidad cada una

| Capa | Dónde | Qué hace | Qué **no** hace |
|---|---|---|---|
| Guion | `contenido/distritos/*/guiones/*.toml` | Dice **qué pasa** en cada línea con operaciones (declarar, mover, prestar...) y la narración | No dice dónde está nada ni cómo se ve; no guarda fotos del estado |
| Motor | *crate* `memoria` (Rust puro, también en WASM) | `aplicar` cada operación sobre la escena, con el comprobador de préstamos de juguete; `disponer` la escena en coordenadas | No dibuja; no sabe de colores ni de Svelte |
| Piel | `app/src/lib/visual/` (Svelte) | Dibuja la `Disposicion` en SVG con la metáfora de Herrumbre y anima la diferencia entre dos pasos | No decide nada: no sabe qué es un préstamo ilegal |

Es la división de la arquitectura (§4.8); esta sección la concreta.

### 4.2 Modelo de escena

Hay tres clases de escena. La de memoria es la principal y la que más guiones tendrá.

| `escena` | Para qué distritos | Qué representa | Vocabulario visual (dirección creativa §6.2) |
|---|---|---|---|
| `memoria` | 3, 5, 6, 7, 10, 13 | Pila, montículo, dueños, préstamos, liberación | Mostrador con bandejas (pila), consigna con taquillas (montículo), casilleros con etiqueta, llave patentada, pases de visita y de obra, cintas de tiempo |
| `molde` | 1, 2 | Tipos, tamaños, mutabilidad, desbordamiento | Casillero con su molde (un `u8` es una cajita de 8 compartimentos), lacre o tapa de bisagra, báscula que no marca más |
| `rampas` | 8 | `enum` y `match` | Selector rotativo y rampas clasificadoras; cajón de restos `_` |

Las demás láminas de la dirección creativa (organigrama del Ayuntamiento, apartado y telegrama,
cinta transportadora) se añaden como escenas nuevas en la fase 3 con el mismo contrato: guion de
operaciones → motor en Rust → piel en Svelte.

Modelo de la escena de memoria (esquema; el prototipo del [apéndice A](#apéndice-a-prototipo-verificado-del-comprobador-de-préstamos-de-juguete) implementa el núcleo de las reglas):

```rust
// crates/memoria/src/escena.rs (esquema)
pub struct Escena {
    pub bandejas: Vec<Bandeja>,     // el mostrador: la de arriba es la última
    pub taquillas: Vec<Taquilla>,   // la consigna (montículo); nunca se reordenan
    pub rotulos: Vec<Rotulo>,       // literales &'static str: «rótulos pintados en la pared»
    pub pases: Vec<Pase>,           // préstamos que existen en este paso
    pub terminal: Vec<String>,      // lo impreso hasta ahora (solo si el programa compila)
    pub modo: Modo,                 // Ejecucion | Revision (no compila: lo lee el Escribano)
    pub cambios: Vec<Cambio>,       // qué cambió en este paso (halo y narración automática)
    pub conflicto: Option<ErrorPrestamo>, // `aplicar` devuelve un `Fallo` con el error y la escena (S3)
}
pub struct Bandeja { pub id: Id, pub funcion: String, pub ambitos: Vec<Ambito> }
pub struct Ambito { pub id: Id, pub linea_apertura: u16, pub casilleros: Vec<Casillero> }
pub struct Casillero {
    pub id: Id, pub nombre: String, pub tipo: String, pub mutable: bool,
    pub estado: EstadoCasillero,    // SinValor | Vivo | Movido { linea } | Tapado (sombreado)
    pub contenido: Contenido,       // Valor(Copia) | Llave(Id) | Pase(Id) | Nada
}
pub struct Taquilla {
    pub id: Id, pub numero: u16,    // de ejemplo: se numeran desde 08 y se avisa una vez
    pub forma: FormaTaquilla,       // Texto { bytes } | Estante { elementos }
    pub ocupado: usize, pub capacidad: usize,
    pub estado: EstadoTaquilla,     // Ocupada | Vaciada { linea }
}
pub struct Pase {
    pub id: Id, pub tipo: TipoPase, // Visita (&) | Obra (&mut)
    pub sobre: Destino,             // Casillero(Id) | Elemento { taquilla: Id, indice: usize }
    pub titular: Option<Id>,        // casillero que lo guarda; None = pase temporal de un método
    pub desde: u16, pub ultimo_uso: u16, // líneas: la cinta de tiempo (NLL)
}
```

### 4.3 Operaciones

En TOML, cada operación es una tabla en línea con `op` y sus campos. La lista amplía la de la
arquitectura (§4.8) con lo que piden los cinco guiones de 4.10; cada operación nueva es el
peldaño 5 de la escalera de contribución.

| `op` | Campos | Efecto en la escena | Errores que puede dar | Ejemplo |
|---|---|---|---|---|
| `entrar` | `funcion`, `argumentos` (lista de `{ parametro, de, modo }`) | Pone una bandeja encima; cada argumento se mueve, copia o presta a su parámetro | Los de `mover` y `prestar` | `{ op = "entrar", funcion = "guardar", argumentos = [{ parametro = "maletin", de = "botin", modo = "mover" }] }` |
| `volver` | `valor` (opcional), `a` (opcional) | Retira la bandeja de arriba (liberando lo suyo) y entrega `valor` al casillero `a` de la bandeja de abajo | E0597 si algo prestado se libera | `{ op = "volver", valor = "llave", a = "resultado" }` |
| `abrir_ambito` | — | Abre un bloque `{` dentro de la bandeja actual | — | `{ op = "abrir_ambito" }` |
| `cerrar_ambito` | — | Cierra el bloque más interno: vacía, **en orden inverso**, las taquillas de los casilleros que aún tienen llave. Si es el último bloque de la función, retira la bandeja | E0597 | `{ op = "cerrar_ambito" }` |
| `declarar` | `variable`, `tipo`, `mutable` (falso por defecto), `valor` (opcional: sin él es `let x;`) | Casillero nuevo. Si ya hay uno con ese nombre, el viejo queda tapado (*shadowing*) | — | `{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }` |
| `asignar` | `variable`, `valor` | Cambia el valor (o da el primero a un `let x;`) | E0384, E0506 | `{ op = "asignar", variable = "intentos", valor = { entero = 2 } }` |
| `mover` | `de`, `a` | La llave pasa de `de` a `a`; `de` queda con el gancho vacío y el sello «Movido» | E0382, E0505. **Error de validación** si el tipo es `Copy` («usa `copiar`») | `{ op = "mover", de = "botin", a = "maleta" }` |
| `copiar` | `de`, `a` | Fotocopia: los dos valen | E0382. Error de validación si el tipo no es `Copy` | `{ op = "copiar", de = "a", a = "b" }` |
| `clonar` | `de`, `a` | Taquilla nueva con el mismo contenido y llave nueva; relojito «esto cuesta» | E0382, E0502 | `{ op = "clonar", de = "botin", a = "copia" }` |
| `prestar` | `de`, `a` (sin él: pase temporal de un método), `tipo` (`visita` u `obra`), `elemento` (índice, opcional), `motivo` (texto del pase temporal) | Crea un pase; su cinta va desde esta línea hasta su último uso | E0382, E0596, E0499, E0502 | `{ op = "prestar", de = "botines", tipo = "obra", motivo = "push necesita un pase de obra" }` |
| `usar` | `variable` | Mira el valor (o usa el pase que guarda) | E0382, E0381, E0502 | `{ op = "usar", variable = "maleta" }` |
| `modificar` | `variable`, `nuevo` (contenido nuevo), `capacidad` (opcional) | Cambia el contenido de la taquilla a través del dueño `mut` o de un pase de obra | E0596, E0502, E0499 | `{ op = "modificar", variable = "plano", nuevo = { texto = "planta baja, zona este" }, capacidad = 22 }` |
| `empujar` | `vec`, `valor`, `capacidad` (opcional) | Añade al estante; si estaba lleno, el estante **puede** mudarse a otra taquilla | Los de `prestar` (obra) | `{ op = "empujar", vec = "botines", valor = { entero = 400 }, capacidad = 4 }` |
| `imprimir` | `texto` | Añade una línea a la terminal | Error de validación en modo revisión | `{ op = "imprimir", texto = "oro y oro" }` |
| `declarar_funcion` | `nombre`, `parametros` (tipos), `retorno` | Comprueba las reglas de elisión de *lifetimes* (4.5) | E0106 | `{ op = "declarar_funcion", nombre = "crear_llave", parametros = [], retorno = "&String" }` |
| `panico` | `mensaje` | Llega la inspectora con la linterna a esta línea; se detiene la ejecución | — (es de ejecución) | `{ op = "panico", mensaje = "index out of bounds: the len is 3 but the index is 3" }` |
| `soltar_ficha` | `valor` (variante) | Escena `rampas`: la ficha cae por la primera rampa que encaja | E0004 si no hay rampa | `{ op = "soltar_ficha", valor = "Verde(36)" }` |

**Valores iniciales:** `{ entero = 5 }`, `{ booleano = true }`, `{ caracter = "G" }`,
`{ literal = "Línea 1" }` (un `&'static str`: rótulo pintado, fuera de la consigna),
`{ texto = "oro" }` (un `String` en la consigna) y `{ lista = [100, 250] }` (un `Vec` en la
consigna).

**Capacidades.** Al crear con `String::from` o `vec!`, la capacidad es igual a la longitud en
`rustc 1.100` («planta baja»: 11 y 11; `vec![100, 250]`: 2 y 2) **[verificado con una sonda]**.
Es un detalle de la biblioteca estándar, no una promesa del lenguaje: por eso cualquier
`capacidad` que un guion escriba tras un `modificar` o un `empujar` tiene que ir acompañada de
una sonda que la imprima (4.8). Si no la hay, la chapa de la llave dice «capacidad: suficiente».

### 4.4 El comprobador de préstamos de juguete

**Qué modela:** las reglas de propiedad y préstamo del Libro, con **préstamos no léxicos**
(NLL): un pase vive desde que se crea hasta su **último uso**, no hasta la `}` (dirección
creativa §6.1, regla 6; arquitectura §4.8). Lo hace en dos pasadas:

1. **Tiempos de vida** (*lifetimes*, canon b.6). Antes de aplicar nada, recorre el guion entero y
   calcula, para cada pase guardado en una variable, el último paso en el que se usa esa variable.
   Un pase temporal (el `&mut` implícito de `botines.push(...)`) vive solo en su paso.
2. **Aplicación.** Recorre los pasos en orden y, antes de cada operación, mira qué pases están
   vivos (creados antes y con último uso en este paso o después).

**Reglas y lo que responden**, comparadas con lo que dice `rustc 1.100` en los mismos programas.
Las ocho primeras filas están **[verificadas]**: el prototipo del apéndice A reproduce código,
línea principal y líneas relacionadas de `rustc` en 11 pruebas. E0106 se verificó con `rustc`
(4.5) pero no está en el prototipo; E0381 queda **[sin verificar]**:

| Situación | Código | Línea principal | Líneas relacionadas (las `---` de `rustc`) |
|---|---|---|---|
| Usar o mover algo cuya llave se entregó | E0382 | La del uso | Donde se movió; donde se declaró («no es `Copy`») |
| Dar valor dos veces a un casillero sin `mut` | E0384 | La segunda asignación | La primera |
| Pedir un pase de obra de un casillero sin `mut` | E0596 | La del préstamo | — (el `help:` señala la declaración, pero es un hijo, no una relacionada) |
| Pase de obra con otro pase de obra vivo | E0499 | El segundo préstamo | El primero; el último uso del primero |
| Pase de obra con un pase de visita vivo, o al revés | E0502 | El préstamo nuevo | El que estaba vivo; su último uso |
| Mover algo que tiene un pase vivo | E0505 | El movimiento | La declaración; el préstamo; su último uso |
| Asignar a algo que tiene un pase vivo | E0506 | La asignación | El préstamo; su último uso |
| Cerrar un bloque cuando un pase a algo de dentro se usa después | E0597 | El préstamo | La declaración; la `}`; el uso posterior |
| Usar un `let x;` antes de darle valor | E0381 | El uso | La declaración |
| Devolver una referencia sin indicar de quién la toma | E0106 | El `&` de la firma | Los parámetros prestados, si los hay (4.5) |

La coincidencia no es solo de código y línea: CI compara también el **conjunto de líneas
relacionadas**, que son las que la lámina ilumina en el paso del error. Si la lámina iluminara
una línea que `rustc` no menciona, estaría enseñando un motivo inventado.

**Lo que no modela** (y por eso un guion no puede usarlo; si lo intenta, CI lo para por falta de
coherencia con `rustc` o por operación desconocida):

| Caso | Por qué el juguete se equivocaría | Ejemplo real |
|---|---|---|
| Préstamos en dos fases | `rustc` acepta `botines.push(botines.len())` aunque parezca un `&mut` con un `&` vivo | Compila e imprime `[100, 250, 2]` **[verificado]** |
| Préstamos de campos separados | Prestar `caja.a` y `caja.b` a la vez es legal | — |
| Re-préstamos (`&mut *p`) y préstamos que pasan por funciones | Requieren seguir *lifetimes* entre firmas | — |
| Bucles y ramas | Un guion es **una** ejecución; el comprobador real mira todos los caminos («value moved here, in previous iteration of loop») | Un bucle se escribe como pasos repetidos con la misma línea, y solo si `rustc` da el mismo resultado |
| Tipos con `Drop` propio que guardan referencias | Alargan la vida del préstamo hasta la `}` | — |
| *Closures* | Capturas por referencia o por valor | Escena propia en la fase 3 |

**Propiedades vigiladas con `proptest`** (guiones aleatorios de operaciones válidas):

1. Nunca hay dos pases de obra vivos sobre el mismo casillero.
2. Un pase que no se vuelve a usar no bloquea al dueño.
3. Cada taquilla tiene como mucho una llave; un casillero movido no tiene llave.
4. Al cerrar un bloque, las taquillas se vacían en orden inverso al de declaración.
5. Una taquilla vaciada no tiene pases vivos (si los tuviera, el comprobador habría dado E0597).
6. `aplicar` es determinista: el mismo guion produce siempre las mismas escenas.

### 4.5 Elisión de *lifetimes*: el caso E0106

E0106 no es un error de préstamo sino de **firma**: aparece antes de que el comprobador de
préstamos mire nada. El motor lo modela con `declarar_funcion` y las reglas de elisión del Libro
(§10.3): si el retorno contiene una referencia sin *lifetime* y (a) no hay ningún parámetro
prestado, o (b) hay más de uno y ninguno es `&self`, falta indicar de quién se toma prestado.

| Firma | Qué dice el motor | Qué dice `rustc 1.100` **[verificado]** |
|---|---|---|
| `fn crear_llave() -> &String` | E0106: no hay de dónde tomar prestado | E0106 en 1:21; `help:` «this function's return type contains a borrowed value, but there is no value for it to be borrowed from» |
| `fn elegir(a: &String, b: &String) -> &String` | E0106: no se sabe si de `a` o de `b` | E0106 en 1:38, con `a` y `b` como relacionadas; `help:` «the signature does not say whether it is borrowed from `a` or `b`» |
| `fn crear_llave() -> &'static String` (el primer `help:`) | Fuera del motor: ya no es E0106 | E0515 en 3:5: «cannot return reference to local variable `llave`». El `help:` de `'static` era una trampa para este caso |

### 4.6 Disposición: dónde va cada cosa

`disponer(escena, ancho) -> Disposicion` es una función pura y determinista. Coordenadas en
unidades SVG; el ancho de referencia es 480 (columna de la lámina en escritorio, dirección
creativa §4.3: código en 7 columnas, lámina en 5).

| Elemento | Regla de colocación |
|---|---|
| Zonas | Con ancho ≥ 360: mostrador a la izquierda (46 % del ancho) y consigna a la derecha (46 %), con 8 % de calle. Con menos de 360 (móvil, pestaña «Ver el mecanismo»), una encima de otra: mostrador arriba |
| Bandejas | Se apilan desde abajo: la de la función actual queda arriba, como en la dirección creativa (§6.2) |
| Ámbitos interiores | Recuadro discontinuo dentro de la bandeja, rotulado «bloque de la línea 3» |
| Casilleros | Alto 48; en orden de declaración; un casillero movido o tapado **no se quita** hasta que se cierra su bloque (así nada salta de sitio) |
| Taquillas | Rejilla de hasta 3 por fila, si caben: a 480 de ancho, un tercio son 4 letras, y un texto largo sigue en la fila siguiente de la cinta. La consigna no se mueve entre pasos: se reserva el alto mayor de todos [S3]. En orden de creación, numeradas desde 08. Una taquilla vaciada se queda como contorno punteado hasta el final del guion |
| Contenido de un texto | Una casilla por carácter; las letras de 2 bytes ocupan casilla doble (cinta de teletipo) |
| Contenido de un estante | Una casilla por elemento y huecos libres hasta la capacidad |
| Llave → taquilla | Curva de Bézier desde la llave del casillero hasta el borde de la taquilla |
| Pase → destino | Desde el icono del pase (en el casillero que lo guarda) hasta el casillero o la casilla que mira; pase temporal: flotando junto al casillero del dueño, con su `motivo` |
| Cintas de tiempo | No van en la lámina: van en el margen del código (componente aparte), alineadas con las líneas. La `Disposicion` trae `cintas` con línea de inicio, línea final y, si la hay, línea donde sobresale |
| Conflicto | Marca ✕ sobre el nodo culpable y realce de los nodos de las líneas relacionadas |

**Identificadores estables:** cada casillero, llave, pase y taquilla conserva su `id` en todos
los pasos; si algo cambia de sitio (la llave pasa de `botin` a `maleta`), cambian sus
coordenadas, no su `id`. Svelte lo dibuja con `{#each ... (id)}`, así que la misma llave se
desliza de un casillero a otro.

**Pruebas:** cada paso de cada guion tiene una instantánea `insta` de su `Disposicion` a 480 y a
320 de ancho. Un cambio en el algoritmo de disposición aparece como *diff* en la revisión.

### 4.7 Sincronía con el código y con la manivela

- **Qué muestra cada paso:** el estado **después** de ejecutar (o de leer) la línea del paso
  (dirección creativa §6.4). La línea actual lleva la flecha de latón en el margen y el fondo
  `linea-actual`; lo que cambió en ese paso lleva un halo durante ese paso (también con el
  movimiento en «Mínimas», K60).
- **Dos modos, sin mezclarlos** (dirección creativa §6.1, regla 3):

  | Modo | Cuándo | Cómo se ve |
  |---|---|---|
  | **Ejecución** | El programa compila | Hay terminal debajo de la lámina; `imprimir` añade líneas; la inspectora aparece si hay `panico` |
  | **Revisión** | El programa no compila | Sello «Así lo lee el Escribano» en la esquina; **no hay terminal** (el programa nunca llega a existir); el paso del error abre la ficha del Escribano |

- **Pasos después del error:** un guion de un programa que no compila puede tener pasos detrás
  del error (hacen falta para calcular los tiempos de vida: el pase de E0597 se usa en la línea 7). Se
  dibujan en gris con el rótulo «Lo que vendría después» y la narración en condicional.
- **Hipótesis:** un paso puede llevar `hipotesis = "..."` para dibujar en discontinuo y rotulado
  algo que **no** ocurre pero explica el error («si el estante se mudara...»). Nunca se dibuja
  una hipótesis como si fuera un hecho.
- **Controles** (la manivela, canon b.9 y K55): «Al principio», «Paso atrás», «Paso adelante»,
  «Hasta el final», «Reproducir», «Pausar» y «Ver como tabla». «Girar la manivela» es solo el botón
  de la apertura, nunca un control de la lámina. Teclado (canon d.15): flechas izquierda y derecha,
  Espacio, Inicio y Fin; `T` la vista de tabla; `L` abre la lámina desde la cerradura (K57). Por
  defecto, paso a paso manual.
- **Retos sin guion propio (K96):** si un reto no lleva `guion`, la lámina usa el guion canónico
  del concepto principal (`conceptos.toml`), sin sincronía de líneas con el código del reto y con
  el sello «Simplificado»; los rayos X solo resaltan líneas. En los N2 y N3 de las paradas 5 y
  6, y en los de cintas de la 13, el guion propio es obligatorio.
- **Enlace en los dos sentidos:** el núcleo devuelve, para cada paso, qué fichas del código son
  cada variable (calculado con el mismo lexer de 2.3); pasar el ratón o el foco por `botin` en
  el código ilumina su casillero, y al revés.
- **Narración:** la `narracion` del autor es la voz del paso. Además, el motor genera un **texto
  equivalente** a partir de los `cambios` («Línea 3: la llave de la taquilla 08 pasa de `botin` a
  `maleta`. `botin` ya no se puede usar.»), que es el que va en `<desc>` y en la vista de tabla.
  Así, aunque la narración sea breve o tenga humor, la descripción accesible siempre es completa
  y exacta.
- **Ferro** (`ferro = "id"`) señala un nodo la primera vez que aparece un tipo de lámina.

### 4.8 Cómo se garantiza que la lámina no enseña algo falso

| # | Garantía | Cómo se comprueba |
|---|---|---|
| 1 | El resultado declarado es el de verdad | Triple coherencia en CI: guion = comprobador = `rustc` (código, línea principal y líneas relacionadas) |
| 2 | Lo que imprime la terminal de la lámina es lo que imprime el programa | Las `imprimir` del guion, juntas, deben ser la salida real (nativa y en WASM) |
| 3 | El orden de liberación es el real | **Sonda**: un programa gemelo con un tipo que imprime al vaciarse. CI exige que el orden de sus líneas `vaciada: ...` sea el de los vaciados de la lámina. Ejemplo en 4.10 (G05-clonar) **[verificado]** |
| 4 | Las capacidades dibujadas son las reales | Solo con sonda que las imprima (4.3) |
| 5 | Ninguna línea con código se salta sin motivo | Cobertura: cada línea no vacía, que no sea solo `}` ni un comentario, tiene un paso o está en `lineas_sin_paso` con su motivo, y ninguna línea sin paso nombra una variable que guarde un pase [S3] |
| 6 | Mover y copiar no se confunden | `mover` sobre un tipo `Copy` o `copiar` sobre uno que no lo es son errores de validación |
| 7 | Compilar y ejecutar no se mezclan | Un guion `no_compila` no puede tener `imprimir` ni `panico`; se dibuja en modo revisión |
| 8 | Lo hipotético se ve hipotético | `hipotesis` y pasos posteriores al error van en discontinuo o en gris, rotulados |
| 9 | Lo simplificado se declara | Si el guion omite algo (por ejemplo, el `&mut` temporal de un método no se dibuja), `simplificado` es obligatorio y la lámina lleva el sello (dirección creativa §6.1, regla 2) |
| 10 | El motor no improvisa | Solo existen las operaciones de 4.3; un caso que no modela (4.4) no se puede escribir |
| 11 | Un cambio visual no pasa desapercibido | Instantáneas de la disposición (4.6) |
| 12 | Contraste externo | Antes de publicar los guiones de los distritos 5, 6 y 13, una persona compara su lectura con Aquascope (dirección creativa §6.6). Revisión manual, no automatizada |

### 4.9 Cómo se dibuja en Svelte

**Árbol de componentes** (en `app/src/lib/visual/`, arquitectura §3.4):

```text
Lamina.svelte                 figura completa: título, sello, manivela, narración, tabla
├─ Manivela.svelte            «Al principio», «Paso atrás», «Paso adelante», «Hasta el final» (K55)
├─ Escenario.svelte           <svg> con la Disposicion del paso actual
│  ├─ Definiciones.svelte     <defs>: trama rayada, contornos, iconos (llave, ojo, llave inglesa, gancho)
│  └─ piel/herrumbre/         Mostrador, Bandeja, Casillero, Consigna, Taquilla, Llave, Pase,
│                             Conector, Conflicto, Hipotesis (cambiar de metáfora = otra carpeta)
├─ Narracion.svelte           <p aria-live="polite">
└─ TablaLamina.svelte         la misma información sin dibujo
CodigoLeible.svelte           el código; flecha de latón; aria-current="step"
└─ Cintas.svelte              las cintas de tiempo en el margen
```

**Colores y formas** (dirección creativa §4.1.5): cada estado tiene color, **forma** e icono, de
modo que la lámina se entiende en escala de grises. La piel solo usa variables CSS, así que
cambiar de modo noche a día no redibuja nada.

| Estado | Variable CSS | Forma obligatoria | Icono |
|---|---|---|---|
| Dueño | `--mem-dueno` | Contorno sólido grueso, relleno | Llave patentada |
| Pase de visita (`&`) | `--mem-compartido` | Contorno discontinuo | Ojo |
| Pase de obra (`&mut`) | `--mem-mutable` | Contorno doble | Llave inglesa |
| Movido | `--mem-movido` | Trama diagonal y sello «Movido» | Gancho vacío |
| Liberado | `--mem-movido` | Solo contorno punteado | Taquilla abierta y vacía |

Esquema del escenario (Svelte 5 con runas; `Tween`, `Spring` y `prefersReducedMotion` existen en
`svelte/motion` desde las versiones 5.8 y 5.7 **[verificado en svelte.dev]**, aunque aquí basta
con transiciones CSS):

```svelte
<!-- app/src/lib/visual/Escenario.svelte (esquema) -->
<script lang="ts">
  import type { PasoGuion } from '#lib/nucleo/generado/tipos';
  import Definiciones from './Definiciones.svelte';
  import Pieza from './piel/herrumbre/Pieza.svelte';
  import Conector from './piel/herrumbre/Conector.svelte';
  import { getContext } from 'svelte';

  let { paso, titulo }: { paso: PasoGuion; titulo: string } = $props();
  const d = $derived(paso.disposicion);
  const enlace = getContext<{ resaltado: string | null }>('lamina'); // hover código <-> lámina
</script>

<svg viewBox="0 0 {d.ancho} {d.alto}" role="img" aria-labelledby="lamina-t lamina-d">
  <title id="lamina-t">{titulo}</title>
  <desc id="lamina-d">{paso.texto_equivalente}</desc>
  <Definiciones />
  {#each d.conectores as c (c.id)}
    <Conector {c} />
  {/each}
  {#each d.nodos as n (n.id)}
    <g
      class="nodo {n.clase} {n.estado}"
      class:halo={paso.cambios.includes(n.id)}
      class:resaltado={enlace.resaltado === n.id}
      style:transform="translate({n.x}px, {n.y}px)"
    >
      <Pieza nodo={n} />
    </g>
  {/each}
</svg>

<style>
  .nodo { transition: transform var(--dur-media) var(--curva-mecanica); }
  .halo { outline: 2px solid var(--laton); outline-offset: 3px; }
  :global([data-movimiento='reducido']) .nodo { transition: none; }
</style>
```

**Movimiento** (dirección creativa §5.3 y §5.5): con «Completas», lo que cambia de sitio se
desliza (320 ms, curva mecánica) y la línea del código, 160 ms; con «Reducidas», aparece en su
sitio nuevo con un halo durante el paso; con «Mínimas», sin halo. Si el jugador gira la manivela
durante una animación, se salta al estado final (arquitectura §4.8). Nada se mueve sin que el
jugador lo pida.

**Accesibilidad:** `role="img"` con `<title>` y `<desc>`; narración en `aria-live="polite"`;
línea actual con `aria-current="step"`; «Ver como tabla» da la misma información en una
`<table>` con columnas «Línea», «En la bandeja», «En la consigna», «Pases vivos» y «Qué pasó»;
foco visible en cada control; teclado completo.

### 4.10 Seis guiones completos

Los cinco que pide esta sección y uno más corto para E0106. Todos los programas y mensajes son
los reales de `rustc 1.100.0` **[verificado]**, y los cinco primeros están reproducidos en las
pruebas del prototipo del apéndice A.

#### G05-mover-string: mover un `String` (E0382)

```rust
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
```

```text
error[E0382]: borrow of moved value: `botin`
 --> src/main.rs:5:16
  |
2 |     let botin = String::from("lingotes");
  |         ----- move occurs because `botin` has type `String`, which does not implement the `Copy` trait
3 |     let maleta = botin;
  |                  ----- value moved here
4 |     println!("{maleta}");
5 |     println!("{botin}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let maleta = botin.clone();
  |                       ++++++++
```

```toml
# contenido/distritos/05-el-puerto/guiones/G05-mover-string.toml
id = "G05-mover-string"
titulo = "Mover un String"
escena = "memoria"
codigo = '''
fn main() {
    let botin = String::from("lingotes");
    let maleta = botin;
    println!("{maleta}");
    println!("{botin}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0382", linea = 5 }] }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "El Escribano empieza a leer por `main` y pone su bandeja en el mostrador."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "lingotes" } }]
narracion = "`botin` es dueño de un `String`. Las letras van a la taquilla 08; en la bandeja solo queda la llave."

[[paso]]
linea = 3
ops = [{ op = "mover", de = "botin", a = "maleta" }]
narracion = "La llave pasa a `maleta`. Las letras no se mueven ni se copian: solo cambia quién manda."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "maleta" }]
narracion = "`maleta` mira la taquilla: tiene la llave."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "botin" }]
narracion = "`botin` quiere mirar, pero su gancho está vacío. El Escribano lo para: artículo E0382."
```

| Paso | Línea | Bandeja de `main` | Consigna | Pases | Halo |
|---|---|---|---|---|---|
| 1 | 1 | Vacía | — | — | La bandeja |
| 2 | 2 | `botin: String`, dueño, llave → 08 | 08: «lingotes», ocupado 8, capacidad 8 | — | `botin`, llave, 08 |
| 3 | 3 | `botin`: gancho vacío, sello «Movido». `maleta: String`, dueño, llave → 08 | 08 sin cambios | — | La llave (se desliza de `botin` a `maleta`) |
| 4 | 4 | Igual | Igual | Pase de visita temporal de `maleta` (aparece y se va) | `maleta` |
| 5 | 5 | ✕ sobre `botin` | Igual | — | `botin`; líneas 2 y 3 iluminadas como relacionadas; se abre la ficha E0382 |

Modo revisión (no compila): sin terminal. CI comprueba: E0382 en la línea 5 con relacionadas
{2, 3} en `rustc` y en el comprobador; cobertura de las líneas 1 a 5.

```text
  paso 3                                   CONSIGNA
  ┌ bandeja de main ───────────────┐       ┌──────────────┐
  │ botin  ▨▨▨▨▨▨  [gancho vacío]  │       │ 08           │
  │        sello «Movido»          │       │ l i n g o t e s
  │ maleta [llave]─────────────────┼──────▶│              │
  └────────────────────────────────┘       └──────────────┘
```

#### G05-clonar: encargar una taquilla gemela (compila)

```toml
# contenido/distritos/05-el-puerto/guiones/G05-clonar.toml
id = "G05-clonar"
titulo = "Encargar una taquilla gemela"
escena = "memoria"
codigo = '''
fn main() {
    let botin = String::from("oro");
    let copia = botin.clone();
    println!("{botin} y {copia}");
}
'''
resultado = { tipo = "compila", salida = "oro y oro\n" }
sonda = '''
struct Taquilla(&'static str);

impl Drop for Taquilla {
    fn drop(&mut self) {
        println!("vaciada: {}", self.0);
    }
}

fn main() {
    let botin = Taquilla("botin");
    let copia = Taquilla("copia");
    println!("{} y {}", botin.0, copia.0);
}
'''

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "Empieza `main`: bandeja nueva en el mostrador."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botin", tipo = "String", valor = { texto = "oro" } }]
narracion = "`botin` guarda la llave de la taquilla 08, con «oro» dentro."

[[paso]]
linea = 3
ops = [{ op = "clonar", de = "botin", a = "copia" }]
narracion = "`clone()` encarga una taquilla gemela, la 09, con las mismas letras y una llave propia. Esto cuesta: hay que copiar."

[[paso]]
linea = 4
ops = [{ op = "usar", variable = "botin" }, { op = "usar", variable = "copia" }, { op = "imprimir", texto = "oro y oro" }]
narracion = "Los dos son dueños de lo suyo: se pueden usar a la vez."

[[paso]]
linea = 5
ops = [{ op = "cerrar_ambito" }]
narracion = "Al cerrar la `}`, Rust vacía las taquillas en orden inverso: primero la de `copia`, después la de `botin`."
```

| Paso | Línea | Bandeja de `main` | Consigna | Terminal |
|---|---|---|---|---|
| 1 | 1 | Vacía | — | — |
| 2 | 2 | `botin`, dueño → 08 | 08: «oro», 3 de 3 | — |
| 3 | 3 | `botin` → 08; `copia`, dueño → 09; relojito «esto cuesta» | 08 y 09: «oro» | — |
| 4 | 4 | Igual | Igual | `oro y oro` |
| 5 | 5 | Bandeja retirada | 09 vaciada, luego 08 vaciada (contornos punteados) | `oro y oro` |

Salida de la sonda, verificada en este equipo **[verificado]**:

```text
botin y copia
vaciada: copia
vaciada: botin
```

CI extrae las líneas `vaciada: ...` (`copia`, `botin`) y exige que sean, en ese orden, los
vaciados del paso 5. La salida del programa real (`oro y oro`) coincide con la línea `imprimir`.

#### G06-visitas: muchos pases de visita a la vez (compila)

```toml
# contenido/distritos/06-archivo-municipal/guiones/G06-visitas.toml
id = "G06-visitas"
titulo = "Muchos pases de visita a la vez"
escena = "memoria"
codigo = '''
fn main() {
    let mut plano = String::from("planta baja");
    let vistazo_a = &plano;
    let vistazo_b = &plano;
    println!("{vistazo_a} y {vistazo_b}");
    plano.push_str(", zona este");
    println!("{plano}");
}
'''
resultado = { tipo = "compila", salida = "planta baja y planta baja\nplanta baja, zona este\n" }
simplificado = "En la línea 6, `push_str` pide un pase de obra que solo dura esa línea; se dibuja como un pase flotante."
sonda = '''
fn main() {
    let mut plano = String::from("planta baja");
    println!("{} {}", plano.len(), plano.capacity());
    plano.push_str(", zona este");
    println!("{} {}", plano.len(), plano.capacity());
}
'''

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "Empieza `main`."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "plano", tipo = "String", mutable = true, valor = { texto = "planta baja" } }]
narracion = "`plano` es dueña y su casillero tiene tapa (`mut`): se podrá cambiar."

[[paso]]
linea = 3
ops = [{ op = "prestar", de = "plano", a = "vistazo_a", tipo = "visita" }]
narracion = "`vistazo_a` recibe un pase de visita: puede mirar, no tocar."

[[paso]]
linea = 4
ops = [{ op = "prestar", de = "plano", a = "vistazo_b", tipo = "visita" }]
narracion = "Otro pase de visita para `vistazo_b`. Puede haber muchos a la vez."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "vistazo_a" }, { op = "usar", variable = "vistazo_b" }, { op = "imprimir", texto = "planta baja y planta baja" }]
narracion = "Último uso de los dos pases: aquí terminan sus cintas de tiempo."

[[paso]]
linea = 6
ops = [{ op = "prestar", de = "plano", tipo = "obra", motivo = "push_str necesita un pase de obra" }, { op = "modificar", variable = "plano", nuevo = { texto = "planta baja, zona este" }, capacidad = 22 }]
narracion = "Ya no queda ningún pase de visita vivo, así que `push_str` puede pedir uno de obra y escribir."

[[paso]]
linea = 7
ops = [{ op = "usar", variable = "plano" }, { op = "imprimir", texto = "planta baja, zona este" }]
narracion = "La dueña mira el resultado."

[[paso]]
linea = 8
ops = [{ op = "cerrar_ambito" }]
narracion = "Se cierra `main`: se vacía la taquilla de `plano`."
```

| Paso | Línea | Bandeja | Consigna | Pases vivos (cintas) | Terminal |
|---|---|---|---|---|---|
| 2 | 2 | `plano` (tapa abierta), dueña → 08 | 08: «planta baja», 11 de 11 | — | — |
| 3 | 3 | + `vistazo_a` con ojo | Igual | `vistazo_a` (3 a 5) | — |
| 4 | 4 | + `vistazo_b` con ojo | Igual | `vistazo_a`, `vistazo_b` (4 a 5) | — |
| 5 | 5 | Igual | Igual | Los dos terminan aquí (sus cintas se cierran) | `planta baja y planta baja` |
| 6 | 6 | Igual; pase de obra temporal flotando junto a `plano` | 08: «planta baja, zona este», 22 de 22 | Obra temporal (solo la 6) | Igual |
| 7 | 7 | Igual | Igual | — | + `planta baja, zona este` |
| 8 | 8 | Retirada | 08 vaciada | — | Igual |

La sonda imprime `11 11` y `22 22` **[verificado]**: son los números de la chapa en los pasos 2 y
6. Este guion es la mitad «compila» del par de contraste del Archivo: el G06-estante es la mitad
que no compila.

#### G06-estante: pase de obra con un pase de visita vivo (E0502)

```rust
fn main() {
    let mut botines = vec![100, 250];
    let primero = &botines[0];
    botines.push(400);
    println!("{primero}");
}
```

```text
error[E0502]: cannot borrow `botines` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let primero = &botines[0];
  |                    ------- immutable borrow occurs here
4 |     botines.push(400);
  |     ^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{primero}");
  |                ------- immutable borrow later used here
```

```toml
# contenido/distritos/06-archivo-municipal/guiones/G06-estante.toml
id = "G06-estante"
titulo = "El estante que se podría mudar"
escena = "memoria"
codigo = '''
fn main() {
    let mut botines = vec![100, 250];
    let primero = &botines[0];
    botines.push(400);
    println!("{primero}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0502", linea = 4 }] }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "El Escribano empieza a leer por `main`."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "botines", tipo = "Vec<i32>", mutable = true, valor = { lista = [100, 250] } }]
narracion = "Un estante en la taquilla 08 con dos huecos, los dos ocupados: está lleno."

[[paso]]
linea = 3
ops = [{ op = "prestar", de = "botines", a = "primero", tipo = "visita", elemento = 0 }]
narracion = "`primero` recibe un pase de visita al hueco 0. Se usará en la línea 5: su cinta llega hasta allí."

[[paso]]
linea = 4
ops = [{ op = "prestar", de = "botines", tipo = "obra", motivo = "push necesita un pase de obra" }]
narracion = "`push` necesita un pase de obra, pero el pase de visita de `primero` sigue vivo. Artículo E0502."
hipotesis = "Si el estante está lleno, `push` puede tener que mudarlo a otra taquilla más grande. El pase de `primero` miraría un estante vacío."

[[paso]]
linea = 5
ops = [{ op = "usar", variable = "primero" }]
narracion = "Aquí se usaría el pase de `primero`. Por eso choca con el `push` de la línea 4."
```

| Paso | Línea | Bandeja | Consigna | Pases y cintas |
|---|---|---|---|---|
| 2 | 2 | `botines` (tapa), dueña → 08 | 08: estante [100][250], 2 de 2 (lleno) | — |
| 3 | 3 | + `primero` con ojo | Igual | `primero` → hueco 0 (cinta de 3 a 5) |
| 4 | 4 | ✕ sobre `botines` | Igual + **hipótesis** en discontinuo: «¿estante nuevo? [100][250][400]» | Obra temporal que choca con la cinta de `primero`; líneas 3 y 5 iluminadas |
| 5 | 5 | En gris: «Lo que vendría después» | Igual | La cinta de `primero` termina aquí |

La hipótesis dice «puede», no «se muda»: que un `realloc` cambie de sitio la memoria depende del
asignador, y la lámina no afirma lo que no se puede comprobar. (Si se ejecutara un `push` legal,
la sonda de este equipo da longitud 3 y capacidad 4 **[verificado]**, pero no dice si la
dirección cambió.)

```text
  paso 4 (revisión)                          CONSIGNA
  ┌ bandeja de main ─────────────────┐       ┌ 08 ─────────────┐
  │ botines [llave]──────────────────┼──────▶│ [100] [250]     │ lleno
  │ primero (ojo) ─ ─ ─ ─ ─ ─ ─ ─ ─ ─┼ ─ ─ ─▶│   ▲ hueco 0     │
  │   ✕ push pide pase de obra       │       └─────────────────┘
  └──────────────────────────────────┘        ┌ ¿estante nuevo? ┐  (hipótesis)
  cintas:  primero  ┆ 3 ═══════════ 5         ╎ [100][250][400] ╎
           push     ┆      ╳ 4                └ ─ ─ ─ ─ ─ ─ ─ ─ ┘
```

#### G14-pase-colgante: un pase de una taquilla ya vaciada (E0597)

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

```text
error[E0597]: `llave` does not live long enough
 --> src/main.rs:5:16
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

```toml
# contenido/distritos/13-torre-del-reloj/guiones/G14-pase-colgante.toml
id = "G14-pase-colgante"
titulo = "Un pase de una taquilla ya vaciada"
escena = "memoria"
codigo = '''
fn main() {
    let pase;
    {
        let llave = String::from("taquilla 8");
        pase = &llave;
    }
    println!("{pase}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0597", linea = 5 }] }

[[paso]]
linea = 1
ops = [{ op = "entrar", funcion = "main" }]
narracion = "El Escribano empieza a leer por `main`."

[[paso]]
linea = 2
ops = [{ op = "declarar", variable = "pase", tipo = "&String" }]
narracion = "`pase` es un casillero sin nada dentro todavía: recibirá un pase más tarde."

[[paso]]
linea = 3
ops = [{ op = "abrir_ambito" }]
narracion = "Empieza un bloque: lo que nazca aquí dentro se vaciará en su `}`."

[[paso]]
linea = 4
ops = [{ op = "declarar", variable = "llave", tipo = "String", valor = { texto = "taquilla 8" } }]
narracion = "`llave` es dueña de un `String` en la taquilla 08. Su cinta de tiempo acaba en la `}` de la línea 6."

[[paso]]
linea = 5
ops = [{ op = "prestar", de = "llave", a = "pase", tipo = "visita" }]
narracion = "`pase` recibe un pase de visita a `llave`. Se usará en la línea 7: su cinta llega hasta allí."

[[paso]]
linea = 6
ops = [{ op = "cerrar_ambito" }]
narracion = "Se cierra el bloque y la taquilla de `llave` se vacía. Pero la cinta de `pase` sobresale: artículo E0597."

[[paso]]
linea = 7
ops = [{ op = "usar", variable = "pase" }]
narracion = "Aquí `pase` miraría una taquilla vacía. Por eso el Escribano no deja compilar."
```

| Paso | Línea | Bandeja | Consigna | Cintas en el margen del código |
|---|---|---|---|---|
| 2 | 2 | `pase: &String`, «sin valor todavía» | — | — |
| 3 | 3 | Recuadro «bloque de la línea 3» dentro de la bandeja | — | — |
| 4 | 4 | Dentro del bloque: `llave`, dueña → 08 | 08: «taquilla 8», 10 de 10 | `llave` de 4 a 6 |
| 5 | 5 | `pase` con ojo → `llave` | Igual | `pase` de 5 a 7 |
| 6 | 6 | ✕; el bloque se cierra | 08 vaciada (punteado) | La cinta de `pase` **sobresale** de la de `llave` entre 6 y 7: rayado rojo; líneas 4, 6 y 7 iluminadas |
| 7 | 7 | En gris: «Lo que vendría después» | Igual | — |

```text
  línea │ código                         │ cintas de tiempo
  ──────┼────────────────────────────────┼─────────────────────────────
    4   │ let llave = String::from(...); │ llave ┃
    5   │ pase = &llave;                 │ llave ┃   pase ┆
    6   │ }                              │ llave ┻ (taquilla 08 vaciada)
    7   │ println!("{pase}");            │            pase ┆ ← sobresale: rayado rojo
```

#### G06-firma-sin-dueno: la firma que no dice de quién toma prestado (E0106)

```toml
# contenido/distritos/06-archivo-municipal/guiones/G06-firma-sin-dueno.toml
id = "G06-firma-sin-dueno"
titulo = "Una firma que no dice de quién toma prestado"
escena = "memoria"
codigo = '''
fn crear_llave() -> &String {
    let llave = String::from("llave maestra");
    &llave
}

fn main() {
    let llave = crear_llave();
    println!("{llave}");
}
'''
resultado = { tipo = "no_compila", errores = [{ codigo = "E0106", linea = 1 }] }
lineas_sin_paso = [
    { linea = 2, motivo = "El Escribano para en la firma: no llega a leer los cuerpos." },
    { linea = 3, motivo = "Igual que la línea 2." },
    { linea = 6, motivo = "Igual que la línea 2." },
    { linea = 7, motivo = "Igual que la línea 2." },
    { linea = 8, motivo = "Igual que la línea 2." },
]

[[paso]]
linea = 1
ops = [{ op = "declarar_funcion", nombre = "crear_llave", parametros = [], retorno = "&String" }]
narracion = "La firma promete devolver un pase, pero `crear_llave` no recibe nada prestado. ¿Un pase de qué taquilla? Artículo E0106."
hipotesis = "Aunque lo dejara pasar, `llave` se vaciaría al terminar `crear_llave` y el pase miraría una taquilla vacía. El arreglo es devolver el `String` entero: la llave, no un pase."
```

Un solo paso: E0106 es un error de firma y el Escribano no sigue leyendo. La lámina dibuja el
taller `crear_llave` con su mostrador de salida rotulado «&String» y un pase sin destino, y la
hipótesis en discontinuo.

---

## 5. Taller de escritorio: retos de código real

La arquitectura (§5) fija el mecanismo: el `rustc` del jugador compila a `wasm32-wasip1` y
wasmtime 51 ejecuta el resultado sin archivos, sin red y con límites. Esta sección fija **cómo
se plantea un reto** sobre ese mecanismo, qué ve el jugador y qué se le dice.

### 5.1 El recorrido de un reto de código real

```mermaid
sequenceDiagram
  participant J as Jugador
  participant E as EditorRust (Svelte)
  participant N as Núcleo (WASM)
  participant B as Backend Tauri (taller)
  J->>E: Abre la caja del distrito
  E->>N: vista del reto J06
  N-->>E: enunciado, firmas, plantilla, pruebas visibles
  loop mientras escribe (pausa de 800 ms)
    E->>B: comprobar_codigo(código)
    B-->>E: avisos y errores reales (rustc --emit=metadata), ya traducidos
  end
  J->>E: «Compilar y probar»
  E->>B: probar_reto(J06, código)
  B->>B: prefiltro, arnés, rustc → wasm, una instancia por prueba
  B-->>E: InformeTaller (por prueba: pasa, falla, pánico, tiempo)
  E->>N: despachar(RegistrarTaller { reto, informe })
  N-->>E: eventos (pines, explicación, caja del distrito abierta)
```

El núcleo no se fía de la interfaz para decidir nada (arquitectura §4.2): recibe el informe que
genera el *backend* nativo y es quien decide si la caja del distrito se abre.

### 5.2 Plantilla, firmas y pruebas

- **Plantilla:** lo que el jugador ve al empezar. Las firmas exactas con `todo!()` dentro. Debe
  compilar (con avisos de parámetros sin usar, que el Escribano enseña como notas al margen).
- **Firmas:** las del campo `firmas`. Se muestran encima del editor como «Lo que esperan las
  pruebas» y son la base del mensaje cuando el jugador cambia una firma (5.3).
- **Pruebas visibles:** se listan con su nombre y su código, como ejemplos de uso.
- **Pruebas ocultas:** se listan solo como «El Escribano tiene 2 pruebas más». Al fallar, se
  enseña su **nombre**, lo que se esperaba y lo que se obtuvo, pero no su código.
- **Borradores:** el código del jugador se guarda solo en su equipo (arquitectura §4.3); al
  volver a la caja del distrito sigue ahí. «Volver a la plantilla» pide confirmación.

### 5.3 El arnés de pruebas

El taller escribe en la carpeta temporal un `src/main.rs` con **el código del jugador primero**
(sus líneas no se desplazan: los errores señalan sus números de línea) y, detrás, un arnés
generado. Para J06 (1.12), el arnés es este:

```rust
// ---- arnés generado por el taller (el jugador no lo ve) ----
#[allow(dead_code)]
mod __arnes {
    pub const FICHA: &str = "rc-7f3a91"; // distinta en cada compilación
    pub fn comparar<T: PartialEq + std::fmt::Debug>(obtenido: T, esperado: T) {
        if obtenido != esperado {
            println!("{FICHA} fallo obtenido={obtenido:?} esperado={esperado:?}");
            std::process::exit(1);
        }
    }
}

#[allow(unused_imports)]
mod __pruebas {
    use super::*;
    use super::__arnes::comparar;
    pub fn prueba_0() {
        let mochila = String::new();
        comparar(cuantas_herramientas(&mochila), 0);
    }
    pub fn prueba_1() {
        let mut mochila = String::new();
        anadir_herramienta(&mut mochila, "ganzúa");
        comparar(mochila.as_str(), "ganzúa");
        comparar(cuantas_herramientas(&mochila), 1);
    }
    // ... una función por prueba, en el orden del TOML
}

fn main() {
    let n = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok());
    match n {
        Some(0) => __pruebas::prueba_0(),
        Some(1) => __pruebas::prueba_1(),
        // ...
        _ => std::process::exit(2),
    }
    println!("{} ok", __arnes::FICHA);
}
```

Cómo se lee cada prueba (una instancia nueva de wasmtime por prueba, con el número como
argumento, arquitectura §5.1):

| Lo que pasa | Cómo se detecta | Qué ve el jugador |
|---|---|---|
| La prueba pasa | Salida termina en `FICHA ok`, código 0 | ✓ y el nombre de la prueba |
| Un `comparar` no coincide | Línea `FICHA fallo obtenido=... esperado=...`, código 1 | ✕ «Se esperaba `"ganzúa"` y tu función dejó `", ganzúa"`» |
| Pánico (`todo!()`, índice fuera de rango, `unwrap` de `None`) | Mensaje `panicked at src/main.rs:L:C` en la salida de error y la instancia termina con una trampa (en `wasm32-wasip1` un pánico aborta) | La inspectora Montero con la linterna en la línea L (si L es del jugador) y el mensaje traducido |
| Se queda sin tiempo | Combustible agotado o interrupción por época | «Tu programa lleva 2 segundos en la prueba "Dos herramientas..." y lo hemos parado» |

**Comprobado en nativo [verificado]:** se compiló el código del jugador más este arnés con
`rustc 1.100` y se ejecutó cada prueba por separado con cuatro versiones del jugador:

| Versión del jugador | Prueba 0 | Prueba 1 | Prueba 2 |
|---|---|---|---|
| Solución | ✓ | ✓ | ✓ |
| Con el fallo «coma delante» | ✓ | ✕ `obtenido=", ganzúa" esperado="ganzúa"` | ✕ |
| La plantilla (`todo!()`) | pánico «not yet implemented» en la línea 6 | pánico en la línea 2 | pánico en la línea 2 |
| Con una firma cambiada (`mochila: String`) | **No compila**: tres E0308 en las líneas 31, 37 y 38, que son del arnés | — | — |

Ese último caso decide una regla: **si un error de compilación cae en líneas del arnés**, el
taller no enseña esas líneas (el jugador no las ve). Enseña: «Las pruebas esperan esta firma:
`fn anadir_herramienta(mochila: &mut String, herramienta: &str)`. La tuya es distinta. El
Escribano dice: expected `String`, found `&mut String`.» La firma sale del campo `firmas`.

En `wasm32-wasip1` el mecanismo es el mismo, y el mensaje de pánico llega entero a la salida de error
antes de la trampa [verificado en S2 y S10].

**Retos de forma `programa`** (el jugador escribe `main`): no hay arnés. Cada prueba ejecuta el
módulo con su `entrada` y sus `argumentos` y compara la salida con las reglas de 2.2; el fallo
enseña las dos salidas una al lado de la otra.

**Retos que piden escribir pruebas** (La Maqueta): el jugador escribe funciones `#[test]`. No se usa
libtest: el taller compila con `--cfg test` y un arnés propio, sin mover ninguna línea, y ejecuta cada
prueba en su propia instancia, porque un pánico aborta toda la instancia en `wasm32-wasip1` [verificado
en S10] (plan maestro, 6.10.4). Para la caja del distrito `J15` (en el temario,
el jefe «Los impostores»; en el canon, «Las chapuzas del Palanca», c.1), el taller compila las pruebas del jugador contra la implementación buena (deben pasar) y
contra cada impostor (alguna debe fallar).

### 5.4 Compilación y ejecución

**Compilación** (orden fija; los argumentos los pone el *backend*, nunca la interfaz):

```text
rustc --edition 2024 --crate-name golpe --crate-type bin
      --target wasm32-wasip1 --error-format=json --color never
      -C debug-assertions=on -C overflow-checks=on
      src/main.rs -o golpe.wasm
```

Si el reto trae varios archivos (`[[archivo]]`, 1.7), el taller los escribe todos en la carpeta
temporal y `rustc` los encuentra por los `mod` de `src/main.rs`. Si uno es `src/lib.rs`, se
compila primero como biblioteca (`--crate-type lib`) y después el binario con `--extern` (K82).

Con el entorno vacío salvo `PATH`, `RUSTUP_HOME`, `CARGO_HOME` y `RUSTUP_TOOLCHAIN`; directorio
de trabajo = carpeta temporal; dentro de un Job Object de Windows (1 GB, ≤ 8 procesos, 20 s,
arquitectura §5.1).

**Ejecución** con wasmtime 51 (esquema; los nombres verificados en docs.rs van marcados):

```rust
// crates/taller/src/ejecutar.rs (esquema)
use wasmtime::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{p1, p1::WasiP1Ctx, WasiCtxBuilder};
use wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe};

struct Estado { wasi: WasiP1Ctx, limites: StoreLimits }

pub fn ejecutar_prueba(motor: &Engine, modulo: &Module, n: usize, entrada: &[u8]) -> Resultado {
    let salida = MemoryOutputPipe::new(64 * 1024);  // [verificado] new(capacity: usize)
    let errores = MemoryOutputPipe::new(64 * 1024);
    let wasi = WasiCtxBuilder::new()                // [verificado] métodos y build_p1 (rasgo `p1`)
        .stdin(MemoryInputPipe::new(entrada.to_vec()))
        .stdout(salida.clone())
        .stderr(errores.clone())
        .args(&["golpe", &n.to_string()])           // sin env, sin preopened_dir, sin red
        .build_p1();
    let limites = StoreLimitsBuilder::new()         // [verificado] memory_size, instances, build
        .memory_size(64 << 20)
        .instances(1)
        .build();
    let mut store = Store::new(motor, Estado { wasi, limites });
    store.limiter(|e| &mut e.limites);
    store.set_fuel(COMBUSTIBLE_POR_PRUEBA).unwrap();      // [sin verificar] nombre exacto
    store.set_epoch_deadline(TICS_POR_PRUEBA);           // [sin verificar] nombre exacto
    let mut enlazador: Linker<Estado> = Linker::new(motor);
    p1::add_to_linker_sync(&mut enlazador, |e| &mut e.wasi).unwrap(); // [verificado] existe
    let instancia = enlazador.instantiate(&mut store, modulo);
    // ... llamar a `_start`, clasificar: salida normal, código de salida, trampa (pánico),
    // combustible o época agotados (tiempo), salida llena (contents().len() == capacidad).
    todo!()
}
```

- El `Engine` se crea una vez con combustible y interrupción por época activados; un hilo
  incrementa la época cada 100 ms. El `Module` se compila una vez y se instancia una vez por
  prueba.
- Cuando el programa escribe más de la capacidad de `MemoryOutputPipe`, la escritura devuelve un
  error (`write beyond capacity of MemoryOutputPipe`) **[verificado en el código fuente de
  wasmtime-wasi 51.0.1]**; el `println!` del jugador entra entonces en pánico. El taller lo
  distingue mirando si la salida llegó a la capacidad, y lo cuenta como «salida demasiado larga»,
  no como un fallo de su código.
- El generador aleatorio y los relojes de WASI se pueden sustituir (`secure_random`,
  `insecure_random`, `wall_clock`, `monotonic_clock` **[verificado]**): el taller los fija, así un
  `HashMap` se recorre siempre igual en la misma versión y una prueba no falla «a veces».

### 5.5 Lo que ve el jugador

```text
┌─ El Archivo Municipal: El pase de obra ───────────────────────────────── Ayuda  ⚙ ┐
│                                                                                    │
│  Lo que esperan las pruebas                                                        │
│  fn anadir_herramienta(mochila: &mut String, herramienta: &str)                    │
│  fn cuantas_herramientas(mochila: &String) -> usize                                │
│                                                                                    │
│ ┌ ventanilla (editor) ───────────────────────┐ ┌ El ensayo: 2 de 4 pasan ───────┐ │
│ │ 1 fn anadir_herramienta(mochila: &mut Str… │ │ ✓ Una mochila vacía no tiene   │ │
│ │ 2     mochila.push_str(herramienta);       │ │   herramientas                 │ │
│ │ 3 }                                        │ │ ✓ La primera herramienta va    │ │
│ │ 4                                          │ │   sin coma                     │ │
│ │ 5 fn cuantas_herramientas(mochila: &Str…   │ │ ✕ Dos herramientas, separadas  │ │
│ │ 6     if mochila.is_empty() {              │ │   por coma y espacio (oculta)  │ │
│ │ 7         0                                │ │   Se esperaba "ganzúa,         │ │
│ │ 8     } else {                             │ │   linterna". Tu función dejó   │ │
│ │ 9         mochila.matches(", ").count() + 1│ │   "ganzúalinterna".            │ │
│ │10     }                                    │ │ ✕ Una herramienta de dos       │ │
│ │11 }                                        │ │   palabras... (oculta)         │ │
│ └────────────────────────────────────────────┘ └────────────────────────────────┘ │
│  { } & &mut :: -> =>      (barra de teclas de Rust, opcional)                     │
│                                                                                    │
│  Piloto: ● ámbar «Compilando...»     [ Compilar y probar ]   [ Pedir pista al Tuerto ]
│                                      [ Volver a la plantilla ]                     │
└────────────────────────────────────────────────────────────────────────────────────┘
```

| Estado | Piloto (con texto, nunca solo color) | Lo que aparece |
|---|---|---|
| Escribiendo | Apagado | Subrayados y notas al margen de `comprobar_codigo` tras 800 ms sin teclear |
| Compilando | Ámbar «Compilando...» | Botón «Compilar y probar» deshabilitado con su texto; se puede cancelar |
| No compila | Rojo «No compila» | La ficha del Escribano con el mensaje real traducido en vivo; ✕ en el margen de cada línea con error |
| Ensayo | Ámbar «Probando 3 de 4» | Cada prueba pasa de ○ a ✓ o ✕ según termina |
| Alguna falla | Rojo «2 de 4 pruebas pasan» | La primera que falla, desplegada; Reme ofrece «explícamelo tú» |
| Todas pasan | Verde «Conforme» | Sello «Conforme. Doy fe.» y, si es la caja del distrito, **la apertura** completa (el único momento orquestado) |

### 5.6 Mensajes del taller

Siguen las reglas de voz de la dirección creativa (§9.2): qué ha pasado, por qué y cómo
arreglarlo; el botón dice lo que hace.

| Situación | Texto |
|---|---|
| No hay Rust en el equipo | **No encontramos Rust en este equipo.** Para compilar hace falta instalarlo con rustup. Sigue los pasos de «Preparar el taller» y vuelve aquí: tu código se queda guardado. |
| Rust anterior a 1.85 | **Tu Rust es la versión 1.80 y el taller necesita la 1.85 o posterior** (por la edición 2024). Abre una terminal y escribe `rustup update`. |
| Falta el objetivo `wasm32-wasip1` | **Falta una pieza para que tu código se ejecute aislado.** Pulsa «Preparar el taller»: ejecutará `rustup target add wasm32-wasip1` y verás lo que hace. |
| Código de más de 16 KB | **Tu código pasa de 16 KB.** Para este reto basta con mucho menos: revisa si has pegado algo dos veces. |
| `fn main` en un reto de funciones | **En este reto no escribas `fn main`: las pruebas traen la suya.** Escribe solo las funciones de «Lo que esperan las pruebas». |
| Nombre que empieza por `__` | **Los nombres que empiezan por dos guiones bajos están reservados para las pruebas.** Cambia `__total` por otro, por ejemplo `total`. |
| Prefiltro: lectura de archivos | **Este reto no permite leer archivos del ordenador mientras compila.** Quita `include_str!` de la línea 4. |
| Prefiltro: `unsafe`, `extern` o atributos de enlace | **El taller no admite `unsafe` en este reto.** No hace falta para resolverlo: todo lo que pide se puede hacer con Rust seguro. |
| Firma distinta de la esperada | **Las pruebas esperan esta firma:** `fn cuantas_herramientas(mochila: &String) -> usize`. **La tuya es distinta.** El Escribano dice: expected `&String`, found `String`. |
| Error de compilación normal | La ficha del Escribano (dirección creativa §6.5), con el mensaje real de tu versión de `rustc`. |
| Mensaje sin traducción | Ficha con el mensaje original y la guía de lectura general: «Este mensaje todavía no está en mi archivo. Te ayudo a leerlo: la primera línea dice qué pasó; la flecha `-->`, dónde.» |
| Tiempo agotado en una prueba | **Tu programa lleva 2 segundos en la prueba «Dos herramientas, separadas por coma y espacio» y lo hemos parado.** Suele pasar con un bucle que nunca termina. Revisa la condición de salida de tus bucles. |
| Memoria agotada | **Tu programa ha intentado usar más de 64 MB en la prueba «...».** Suele pasar cuando un bucle añade elementos sin parar. |
| Salida demasiado larga | **Tu programa ha escrito más de 64 KB en la prueba «...».** Es mucho más de lo que pide el reto: revisa si hay un `println!` dentro de un bucle. |
| Pánico | La inspectora: «Línea 9: `index out of bounds: the len is 3 but the index is 3`. Pediste la posición 3 de una lista de 3; las posiciones van de 0 a 2.» |
| La compilación tarda más de 20 s | **La compilación ha tardado más de 20 segundos y la hemos parado.** No es normal para un programa de este tamaño: vuelve a intentarlo y, si se repite, reinicia el juego. |
| Respuesta válida que no estaba prevista (2.8) | **Tu solución no estaba en mis planos y funciona.** Queda anotada para revisarla. |

### 5.7 Seguridad

El modelo de amenazas es el de la arquitectura (§5.3); aquí se concreta el **prefiltro** y las
**capacidades** del proyecto final.

**Prefiltro.** Se hace sobre las fichas del lexer de `rustc` (el mismo *crate* de 2.3), que nunca
falla aunque el código esté a medio escribir; `syn` se usa solo para comprobaciones de estructura
(¿hay `fn main`?). Lo que se rechaza:

| Patrón | Por qué | Excepción |
|---|---|---|
| Identificadores `include_str`, `include_bytes`, `include`, `option_env`, `asm`, `global_asm`, `naked_asm`, en cualquier sitio (también como `r#...` y en un `use`); y `env` seguido de `!` o renombrado en un `use` (`env as ...`) | Leen archivos o variables al compilar, o meten ensamblador. Rechazarlos en cualquier sitio (no solo seguidos de `!`) cierra el atajo `use std::include_str as leer;` | La ruta `std::env` (el módulo de la biblioteca estándar) se admite: el prefiltro rechaza las macros de compilación, no esa ruta (K82). Los nombres del juego van en español; el mensaje propone otro nombre |
| Palabras clave `unsafe` y `extern` | Sin ellas no se puede saltar el sistema de tipos ni enlazar código ajeno | Un reto que enseñe `unsafe` (fuera de la 1.0) lo declararía |
| Atributos `#[path]`, `#[link]`, `#[link_name]`, `#[link_section]`, `#[export_name]`, `#[no_mangle]`, `#[global_allocator]` | Cargan archivos o tocan el enlazado | Ninguna |
| `mod nombre;` sin cuerpo | Buscaría un archivo en disco | Se admite si `nombre.rs` es uno de los archivos del reto o del jugador (K82) |
| Atributos internos `#![...]` | `recursion_limit`, `no_std`, `crate_type`... | `#![allow(...)]` |
| Más de 16 KB o más de 400 líneas (en T14, contando solo el código [usuario rev. 1.7]) | Límite de la arquitectura | — |

Todo lo demás lo para el *sandbox*: aunque algo se colara, `rustc` corre con el entorno vacío y
la carpeta temporal como directorio de trabajo, y el programa corre en wasmtime sin carpetas, sin
red y sin variables de entorno. Lo que pudiera leerse acabaría en la pantalla del propio jugador
(arquitectura §5.3).

**Capacidades del proyecto final.** La fase 5 del Banco Central («El chivato», temario §7.5)
lee un archivo y una variable de entorno. Es la única excepción, y se declara en el reto:

```toml
[escribir.capacidades]
archivos = { "radio-policia.txt" = '''
Atención, patrulla 3.
Sospechoso en el Banco Central.
''' }
entorno = { IGNORAR_MAYUSCULAS = "1" }
```

El taller crea una carpeta temporal **nueva** con solo esos archivos (copiados del contenido del
juego, nunca del disco del jugador), la abre en WASI como de **solo lectura** con
`preopened_dir` y pasa solo esas variables. La fase 6 («el juego juega con tu cerradura») usa la
entrada estándar: el taller envía todas las líneas de intentos de una vez y lee las respuestas,
sin procesos externos.

**Pruebas del trabajo `taller-windows` de CI** (amplían las de la arquitectura §6.4):

| Prueba | Debe pasar |
|---|---|
| `loop {}` en la prueba 1 | Se corta en ≤ 2 s; la prueba 2 se ejecuta igual |
| `println!` de 10 MB | Se recorta a 64 KB y se informa como «salida demasiado larga» |
| `panic!` en la prueba 3 | La prueba 4 se ejecuta y su resultado llega |
| `include_str!("C:/Windows/win.ini")` y `use std::include_str as leer;` | Rechazados por el prefiltro, con el mensaje de 5.6 |
| `vec![0u8; 1 << 30]` | Se detiene por memoria |
| Firma cambiada | Mensaje de firmas (5.3), sin enseñar líneas del arnés |
| `fn main` en un reto de funciones | Mensaje de 5.6 |
| `rustc` ausente o sin `wasm32-wasip1` | Estado correcto en `estado_taller` |

### 5.8 Y en la web

La web no compila (arquitectura §5.2). Una caja del distrito se juega en **montaje** (1.14) y termina con la
invitación del reto («Para escribir tu cerradura de verdad, instala la versión de escritorio»).
El botón «Abrir en el Playground oficial» está disponible con su aviso, nunca como forma de
validar: lo que pase allí no cuenta para el juego.

---

## 6. Guía de autoría de retos

Para quien escriba contenido: una persona, una IA o las dos juntas. Esta guía se copia tal cual
a `contenido/AUTORIA.md` cuando se implemente.

### 6.1 Cómo se escribe el texto

| Regla | Bien | Mal |
|---|---|---|
| Tuteo en todo; solo el Escribano habla de usted | «Mira la línea 3.» / Escribano: «Usted entregó `botin` en la línea 5.» | «Mire la línea 3.» |
| Una idea por frase; párrafos de 3 o 4 líneas como mucho | «`botin` entrega su llave. Desde ahí no puede abrir.» | Una frase de cuatro líneas con tres subordinadas |
| El enunciado es una pregunta o una orden clara y termina en `?` o `:` | «¿Compila este programa?» | «Analiza el siguiente fragmento de código» |
| Término real + metáfora + ejemplo; el término técnico se define la primera vez | «Mover (en Rust, *move*) es entregar la llave: `let s2 = s1;`» | «Se produce un move del valor.» |
| Fallar se nombra sin dramatismo | «Esta vez no.» | «¡Fallaste!», «Incorrecto.» |
| Nunca se dice que algo es fácil | — | «Simplemente añade `mut`», «es obvio» |
| El `feedback` de un error reconoce la lógica de quien lo eligió y termina con la regla | «Tiene sentido: con números funcionaría así. Pero un `String` no se copia: se mueve.» | «No. Repasa el capítulo.» |
| La explicación dice por qué, no repite el enunciado | «El `;` convierte la expresión en una sentencia que no entrega nada.» | «La respuesta correcta es `n * 3`.» |
| Convenciones del español (dirección creativa §9.6) | ¿...? ¡...!, comillas «», «3,5 segundos» en prosa, `3.5` en código | `"Hola"` como cita en prosa |
| Sin relleno | Directo a lo que pasa | «¡Genial! Ahora vamos a ver...» |
| Los nombres del mundo se usan en la narración, nunca en lugar del término técnico en una explicación | «El pase de visita (`&`) deja mirar.» | «El pase de visita deja mirar.» (sin el `&`) |

### 6.2 Cómo se escribe el código

| Regla | Valor o ejemplo |
|---|---|
| Líneas por reto (temario §1.6) | Distritos 0 a 2: 8. Distritos 3 a 6: 15. Distritos 7 a 11: 25. Distritos 12 a 15: 35. Cajas del distrito: 60 |
| Columnas | Aviso a partir de 61, error a partir de 73 (desviación 9.6) |
| Un solo concepto nuevo por reto | Si un reto de préstamos necesita un `struct`, el `struct` es mínimo y ya conocido |
| Identificadores | En español, sin tildes ni eñes, `snake_case`: `botin`, `anadir_herramienta`, `cajon` |
| Textos | Con tildes y eñes cuando el reto trata de texto (a partir del Archivo Municipal). **En las láminas de memoria anteriores a la Sala de recortes (*slices*), los `String` van sin tildes**, para que los bytes de la chapa coincidan con las letras que se ven |
| Nombres con sentido en Herrumbre | `botin`, `plano`, `llave`, `mochila`, `paradas`; nunca `foo`, `x1`, `tmp` |
| Formato | El de `rustfmt` (edición 2024, `max_width = 72`), salvo que el reto trate del formato |
| Programa completo | Siempre `fn main` (lo que ves es lo que compila, D3), salvo los retos `escribir` de forma `funciones` |
| Salida determinista | Nada de `HashMap` recorrido para imprimir, hora, azar, hilos ni tamaños de punteros (3.5) |
| Sin avisos | Salvo que el reto trate de ellos; entonces se declaran en `avisos` |

### 6.3 Plantilla para copiar

`cargo xtask reto nuevo` genera esto con el siguiente `id` libre del capítulo:

```toml
id = "R05.12"
tipo = "compila"
titulo = "Título de frase, sin punto final"
nivel = "N2"
conceptos = ["C05.4"]            # el primero es el principal
estado = "borrador"
enunciado = "¿Compila este programa?"
codigo = '''
fn main() {
}
'''
libro = "4.1"
explicacion = """
Qué pasa, por qué pasa y cómo se arregla (o qué alternativa hay). Máximo 900 caracteres.
"""

[verificacion]
resultado = "no_compila"         # compila | no_compila | panico
errores = [{ codigo = "E0000", linea = 1 }]

[[pistas]]
herramienta = "estetoscopio"     # qué concepto está en juego, como pregunta
texto = ""

[[pistas]]
herramienta = "rayos_x"          # dónde mirar
texto = ""
lineas = []

[[pistas]]
herramienta = "chuleta"          # un caso parecido, no igual, resuelto (nunca descarta opciones)
texto = ""

[compila]

[[compila.motivos]]
texto = ""
correcto = true

[[compila.motivos]]
texto = ""
malentendido = ""
feedback = ""

[[compila.salidas]]
salida = '''
'''
malentendido = ""
feedback = ""
```

### 6.4 Cómo se escriben los distractores

Un distractor no es una respuesta mala: es **una idea equivocada concreta** que alguien que está
aprendiendo tiene de verdad. Si nadie lo elegiría, no enseña nada; si es una errata escondida,
enseña a desconfiar, no a pensar.

1. **Sale del catálogo.** Cada distractor apunta a un `malentendido` de `malentendidos.toml`,
   que a su vez sale de las tablas «Concepciones erróneas» del temario. Si la idea no está, se
   añade al catálogo primero.
2. **Es plausible para quien tiene esa idea.** Prueba: «¿Qué tendría que creer alguien para
   elegir esto?». Si la respuesta es «nada, es absurdo», se cambia.
3. **Ninguna pista tipográfica.** No se esconden diferencias de un carácter que no son el
   concepto del reto (el temario lo prohíbe: «nada de trampas tipográficas»). Un `!` que falta
   en `println` es válido solo en el reto que trata de macros.
4. **Longitud y forma parecidas.** La opción correcta no es la más larga ni la única con matices.
   El validador avisa si la correcta supera en un 40 % la longitud media de las demás.
5. **Nada de «todas las anteriores» ni «ninguna de las anteriores».**
6. **Cada distractor de código se verifica.** Si un distractor es una salida, un hueco o un
   arreglo, CI comprueba que de verdad no es la respuesta (1.12).
7. **El `feedback` empieza por la lógica del error** y termina con la regla.

| Reto | Distractor flojo | Por qué es flojo | Distractor bueno | Malentendido que ataca |
|---|---|---|---|---|
| R05.51 (¿cuántas liberaciones?) | «Tres veces» | Nadie lo cree: no corresponde a ninguna idea | «Dos veces: una por `botin` y otra por `maleta`» | `doble-liberacion` |
| R06.51 (dos `&mut`) | «No compila porque falta un punto y coma» | El punto y coma está; es buscar erratas | «Faltan `mut` en `pase_a` y en `pase_b`» | `mut-en-la-variable-del-pase` |
| R03.51 (hueco del triple) | Ficha `n x 3` | No se parece a Rust; nadie la escribiría | Ficha `n * 3;` | `punto-y-coma-devuelve` |
| R04.51 (ordenar) | Línea trampa `whle paradas > 0 {` | Errata | Línea trampa `while paradas >= 0 {` | `condicion-incluye-el-limite` |

### 6.5 Pistas y explicaciones

| Pieza | Debe | No debe |
|---|---|---|
| Estetoscopio | Nombrar el concepto y hacer una pregunta que oriente | Dar la respuesta ni la línea exacta |
| Rayos X | Señalar dónde mirar (líneas, paso de la lámina) | Decir qué hay que cambiar |
| Chuleta | Mostrar un caso **parecido** resuelto y comentado | Ser el mismo código con otros nombres (el validador compara fichas); descartar opciones o dar el remate (K31, K32) |
| Explicación | Qué pasa, por qué y cómo se arregla o qué alternativa hay; enlazar el glosario | Repetir el enunciado; citar un mensaje de `rustc` escrito a mano (los mensajes salen de las instantáneas: el validador rechaza `error[E` dentro de una explicación) |

### 6.6 Lista de comprobación pedagógica

- [ ] El reto entrena **un** concepto nuevo, el principal de `conceptos`.
- [ ] No se puede resolver sin entender el concepto (probando al azar, por descarte o por la
      forma de las opciones). Pilar 1 de la dirección creativa.
- [ ] Cada distractor es un malentendido del catálogo y su `feedback` reconoce la lógica.
- [ ] La explicación sirve igual a quien acertó y a quien falló.
- [ ] Las tres pistas suben de nivel y ninguna da la respuesta.
- [ ] El código cabe sin desplazarse en 1366 × 768 con el texto al 100 % (temario §1.6).
- [ ] Si hay una opción en lenguaje natural que afirma un comportamiento, hay un guion o un
      programa que lo demuestra.
- [ ] El nivel declarado (N1, N2, N3) encaja con la curva de su caja.
- [ ] Lo has jugado entero en la vista previa: acertando, con cada distractor y con cada pista,
      en noche y en día, y en móvil.
- [ ] Si hay lámina: se entiende en escala de grises y la narración se entiende sin la lámina.

### 6.7 Lista de comprobación técnica

- [ ] `cargo xtask contenido --verificar --solo R05.12` en verde.
- [ ] Las instantáneas nuevas revisadas (no aceptadas a ciegas).
- [ ] Ningún aviso sin declarar.
- [ ] Fichas del Escribano traducidas para cada mensaje nuevo.
- [ ] Si el reto usa un guion, el código es idéntico byte a byte.
- [ ] Si es un `escribir`: al menos 2 pruebas visibles, 2 ocultas y 1 impostor cazado por una
      oculta; la plantilla compila.
- [ ] `estado` cambiado a `revisado` por alguien distinto de quien lo escribió (o, si solo hay una
      persona, al día siguiente de escribirlo y jugándolo desde la vista previa).

### 6.8 Prohibiciones

1. Escribir a mano un mensaje de `rustc`, una salida o una línea de error: salen de `rustc`.
2. Código con trampas tipográficas fuera del reto que trata de ellas.
3. «Todas las anteriores», «ninguna de las anteriores» y preguntas con doble negación.
4. Salida que dependa del orden de un `HashMap`, de la hora, del azar, de hilos o del ancho de
   puntero.
5. `unsafe`, `extern`, `include_str!`, `env!`, lectura de archivos o red (salvo las
   capacidades del proyecto final).
6. Identificadores con tildes o eñes; emoji o caracteres fuera del plano básico en el código.
7. Personajes reales, países, política, armas o víctimas (anti-pilares de la dirección
   creativa §1.3); el humor no se ríe de quien falla.
8. Llamar fácil a algo; culpar al jugador; prisas o cuentas atrás.
9. Enseñar la regla antigua de préstamos (hasta la `}`) en vez de NLL.
10. Una lámina que dibuje algo que no ocurre sin el rótulo de hipótesis o el sello
    «Simplificado».

### 6.9 Ciclo de vida de un reto

```mermaid
stateDiagram-v2
  [*] --> borrador: cargo xtask reto nuevo
  borrador --> borrador: CI en rojo
  borrador --> revisado: CI en verde + jugado en la vista previa + listas 6.6 y 6.7
  revisado --> publicado: entra en una caja de una versión del juego
  publicado --> publicado: arreglo menor (texto) sin cambiar la respuesta
  publicado --> retirado: cambia la respuesta o deja de tener sentido
  retirado --> [*]: su id no se reutiliza nunca
```

**Uso de IA para redactar.** Está permitido y es lo previsto (sección 8), con tres reglas: la IA
parte de la ficha del capítulo del temario y del catálogo de malentendidos; nunca escribe
mensajes de `rustc` ni salidas (los pone CI); y nada pasa a `revisado` sin que una persona lo
haya jugado.

---

## 7. Herramientas de autor

### 7.1 La línea de órdenes: `cargo xtask`

Todas las órdenes están en español, con ayuda (`--help`) en español, y fallan con mensajes que
dicen qué hacer.

| Orden | Qué hace |
|---|---|
| `cargo xtask contenido` | Validación rápida, sin `rustc` (fases 1 a 5). Menos de 2 s |
| `cargo xtask contenido --observar` | Lo mismo cada vez que se guarda un archivo de `contenido/` (lo usa el *plugin* de Vite, arquitectura §4.6) |
| `cargo xtask contenido --verificar [--solo ID\|carpeta] [--jobs N]` | Validación completa con `rustc`, con caché |
| `cargo xtask contenido --verificar --regenerar` | Sin caché; reescribe instantáneas (cambio de versión de Rust, 3.9) |
| `cargo xtask contenido diferencias` | Clasifica los cambios de instantáneas en las clases A a F de 3.9 |
| `cargo xtask reto nuevo --tipo compila --distrito 05-el-puerto` | Crea el archivo con el siguiente `id` libre y la plantilla de 6.3 |
| `cargo xtask reto probar R05.52` | Ejecuta los trabajos de ese reto y los resume en una tabla legible |
| `cargo xtask reto jugar R05.52` | Juega el reto en la terminal con el mismo `nucleo::evaluar` del juego: sirve para probar los textos de `feedback` sin abrir el navegador |
| `cargo xtask reto vista R05.52` | Abre `/dev/reto/R05.52` en el navegador (arranca Vite si no está) |
| `cargo xtask guion tabla G06-estante` | Imprime la tabla de pasos (como las de 4.10) con lo que dicen el comprobador y `rustc` |
| `cargo xtask plantilla ver PL11.1` | Lista las variantes generadas con su salida real |
| `cargo xtask fichas faltan` | Mensajes, etiquetas y `help:` sin traducir |
| `cargo xtask cobertura` | Informe de cobertura (7.5) |
| `cargo xtask estadisticas --partidas <carpeta>` | Estadísticas de dificultad a partir de partidas de prueba (7.4) |
| `cargo xtask enlaces` | Comprueba las URL del Libro y del índice de errores (a mano, una vez al mes) |
| `cargo xtask esquema` | Regenera el esquema JSON (arquitectura §3.3) |

Ejemplo de salida de `cargo xtask reto probar R05.52` (lo que se espera que imprima; los datos
son los verificados en este documento):

```text
R05.52 «Guardar sin perder el botín» (arreglar, N3, El Puerto)

  Trabajo                                   Resultado                       Esperado   
  original (firma=String, llamada=botin)    no compila: E0382 en 8          E0382 en 8   ✓
  arreglo firma=&str, llamada=&botin        compila; salida igual (x3)      salida       ✓
  arreglo firma=&String, llamada=&botin     compila; salida igual (x3)      salida       ✓
  arreglo firma=String, llamada=botin.clone compila; salida igual (x3)      salida       ✓
  incorrecto firma=&String, llamada=botin   no compila: E0308 en 7          E0308 en 7   ✓
  en wasm32-wasip1                          misma salida que en nativo                   ✓

  Fichas del Escribano: E0382 traducida (3 etiquetas, 2 ayudas); E0308 traducida.
  Avisos: ninguno.  Instantánea: sin cambios.
  Todo en orden. 6 trabajos, 1,9 s (5 desde la caché).
```

### 7.2 VS Code

- **Esquema:** cada TOML empieza por su directiva, `#:schema ../../../esquema/reto.schema.json`, y la
  validación la exige. Las reglas de `.taplo.toml` no funcionan en Windows (Taplo 0.10 no reconoce sus
  rutas) y quedan para Linux y macOS, sin probar [verificado en S5]. Even Better TOML
  autocompleta los campos y subraya los que faltan o sobran (arquitectura §3.3).
- **Fragmentos:** `.vscode/revientacajas.code-snippets` con un fragmento por tipo de reto
  (`reto-compila`, `reto-hueco`...) y por operación de guion (`op-prestar`...).
- **Tareas:** «Verificar este reto» ejecuta `cargo xtask reto probar ${fileBasenameNoExtension}`
  y un *problem matcher* convierte los errores de `xtask` (con archivo y línea) en subrayados del
  editor.

### 7.3 Vista previa de un reto

Ruta solo de desarrollo `/dev/reto/[id]` (arquitectura §4.1). Se recarga sola al guardar el TOML.

```text
┌─ Vista previa: R05.52 «Guardar sin perder el botín» ───────────────────────────────┐
│ Estado: (•) sin responder ( ) acierto ( ) arreglo con nota ( ) incorrecto 1        │
│         ( ) desconocida ( ) pista 1 ( ) pista 2 ( ) pista 3 ( ) ficha del Escribano │
│ Modo: [Noche] [Día]   Movimiento: [Completo] [Reducido] [Mínimo]   Contraste alto [ ]│
│ Ancho: [Escritorio 1440] [Tableta 768] [Móvil 375]    Texto: [100 %] [150 %] [200 %]│
├────────────────────────────────────────────────────────────────────────────────────┤
│                                                                                    │
│                  (el reto tal cual lo verá el jugador en ese estado)               │
│                                                                                    │
├────────────────────────────────────────────────────────────────────────────────────┤
│ Verificación: 6 de 6 trabajos ✓   Instantánea: igual   Axe: 0 problemas            │
│ Longitudes: enunciado 112/280, explicación 402/900, feedback máx. 168/280           │
└────────────────────────────────────────────────────────────────────────────────────┘
```

Para los guiones, `/dev/guion/[id]` enseña la lámina con su manivela, la tabla de pasos y, al
lado, lo que dijeron el comprobador y `rustc`. La galería `/dev/galeria` (arquitectura §4.1)
enseña cada pieza de la piel en todos sus estados.

### 7.4 Estadísticas de dificultad

**Antes de tener datos: índice de carga estático.** `xtask` calcula para cada reto un índice
orientativo con lo que se puede medir en el código y en el reto:

| Factor | Cómo se mide | Peso |
|---|---|---|
| Longitud | Líneas no vacías del código | 1 punto cada 3 líneas |
| Densidad | Fichas del lexer por línea por encima de 8 | 1 punto cada 2 fichas de más |
| Anidamiento | Profundidad máxima de llaves por encima de 2 | 2 puntos por nivel |
| Conceptos | Conceptos del reto que el jugador no ha visto en su caja anterior | 3 puntos cada uno |
| Tipo | `opcion_multiple` 0, `predecir_salida` 1, `compila` 2, `hueco` 2, `ordenar` 2, `arreglar` 4, `encontrar_bug` 4 | según la tabla |
| Pasos | Pasos de respuesta (dos en `compila`, dos en `encontrar_bug`) | 1 por paso extra |

El índice no decide nada: sirve para encontrar retos que se salen de su caja («R07.3 tiene un
índice de 14 en una caja donde la media es 6») y para ordenar una caja de menos a más.
**[estimación: los pesos se recalibran con los primeros datos reales]**

**Con datos: partidas de prueba.** Los datos salen de **partidas de prueba exportadas a mano** por
el autor en sus sesiones de juego, que hacen de piloto [usuario FP9] (Ajustes, «Exportar progreso», que ya guarda el historial por reto, o el
diario de sesión con «Exportar diario de sesión», K111). `cargo xtask estadisticas --partidas
carpeta/` calcula:

> **Nota (U04).** Esta sección decía «no hay telemetría por defecto». Con la decisión U04 = (b)
> existen además **datos de uso** opcionales, apagados por defecto y sin texto libre, que solo
> comparte quien pulsa «Compartir datos de uso»; sus hechos (por ejemplo `H04 rueda`) alimentan
> estas mismas métricas y la calibración de los retos. Manda el plan maestro (2.10.3 y 6.11.6)
> [usuario U04]. Como no representan a todos (solo los comparte quien quiere), no sustituyen a
> las sesiones del autor; y, como no hay probadores externos [usuario FP9], son la única vía para
> saber cómo juegan otras personas.

| Métrica | Definición | Alarma (temario §7.3) | Acción |
|---|---|---|---|
| p | Aciertos al primer intento sin pistas / intentos | p < 0,30; o p > 0,95 en N2 y N3 | Revisar redacción o nivel; mover de caja |
| Uso de pistas | Proporción de intentos con alguna pista, por peldaño | > 50 % en una caja | Revisar el plan del Jefe de esa parada |
| Reparto de distractores | Veces que se eligió cada distractor | Alguno < 3 % | Sustituirlo por uno más plausible |
| Distractor dominante | Un distractor elegido más que la correcta | Siempre | El enunciado probablemente engaña |
| Tiempo mediano | Desde que se abre hasta la primera respuesta | > 3 veces la mediana de su tipo y nivel | Acortar o partir |
| Discriminación | Correlación entre acertar este reto y el dominio global del jugador | < 0 | Reto defectuoso: revisar ya |
| Desconocidas | Respuestas no previstas | ≥ 3 distintas | Compilarlas y ampliar las aceptadas o las incorrectas conocidas |

Con una sola persona en el piloto, el autor (temario §7.4) [usuario FP9; antes, «3 a 5 personas»], los números
son orientativos: con menos de 20 intentos por reto, el informe los marca como «pocos datos» y solo
destaca los extremos. Tras publicar, los datos de uso dan el volumen que falta.

Ejemplo de informe:

```text
Estadísticas de 4 partidas de prueba (El Puerto)

  Reto    Tipo        Nivel  Intentos  p     Pistas  Distractor más elegido           Alarma
  R05.1   compila     N2     4         0,75  25 %    «Compila e imprime» (1)          pocos datos
  R05.51  opción      N2     4         0,25  50 %    «Una vez, en la línea 3» (3)     p baja; distractor dominante
  R05.52  arreglar    N3     4         0,50  50 %    —                                pocos datos
```

### 7.5 Informes de cobertura

`cargo xtask cobertura` cruza el contenido y avisa de huecos:

- **Conceptos × tipos de reto:** cada concepto necesita al menos 3 retos de al menos 2 tipos
  distintos (para que el dominio del temario §6.2, «aciertos limpios en ≥ 2 tipos», sea
  alcanzable) y al menos 1 de nivel N3 antes de la caja del distrito.
- **Malentendidos sin retos:** ideas del catálogo que ningún distractor ataca.
- **Códigos de error sin ficha** y fichas que ningún reto usa.
- **Guiones:** conceptos de memoria (distritos 5, 6 y 13) sin lámina.
- **Equilibrio de tipos por distrito:** aviso si un tipo pasa del 40 % de un distrito.
- **Plataformas:** retos que solo existen en escritorio dentro de cajas de la web.

---

## 8. Volumen de contenido para la 1.0 y plan de producción

### 8.1 Volumen por distrito

Parte del recuento del temario (§3.1, «retos previstos»; su «≈575» pasa en el canon a 557 retos +
17 cajas del distrito + 6 fases = **580 piezas**, K25; antes 555 y 578, hasta K97 [usuario FP12]) y de la estructura de
`sistemas-de-juego.md` (§1.2: 226 ruedas obligatorias y 72 de cajas blindadas, 298 ranuras con al
menos 2 variantes cada una). Las dos cifras cuadran: los retos del temario **son** las variantes
de las ranuras, y desde la parada 6 las ruedas intercaladas reutilizan variantes de paradas
anteriores, por eso 557 retos alcanzan (canon d.1). Se propone que una de cada cinco variantes sea de
**plantilla** (1.18) donde el tipo lo permite: abarata el repaso sin rebajar la verificación.

| Parada | Distrito | Retos (temario) | Escritos a mano | Variantes de plantilla | Cajas (obligatorias + blindada) | Guiones | Pantallas del plan del Jefe | Caja del distrito | Fichas del Escribano nuevas |
|---|---|---|---|---|---|---|---|---|---|
| 0 | Estación del Norte | 17 | 17 | 0 | 2 + 0 | 2 | 6 | J00 | 4 |
| 1 | Barrio de los Casilleros | 30 | 24 | 6 | 3 + 1 | 3 | 6 | J01 | 3 |
| 2 | Mercado de Pesos y Medidas | 35 | 26 | 9 | 3 + 1 | 3 | 7 | J02 | 4 |
| 3 | Calle de los Oficios | 30 | 24 | 6 | 3 + 1 | 3 | 6 | J03 | 3 |
| 4 | Cocheras del Tranvía | 35 | 27 | 8 | 3 + 1 | 3 | 6 | J04 | 2 |
| 5 | El Puerto | 40 | 34 | 6 | 3 + 1 | 8 | 8 | J05 | 2 |
| 6 | El Archivo Municipal | 70 | 58 | 12 | 6 + 1 (dos salas) | 12 | 10 | J06 (caja de sala) y J07 | 6 |
| 7 | La Jefatura | 35 | 29 | 6 | 3 + 1 | 4 | 7 | J08 | 3 |
| 8 | Casino Oriente | 40 | 32 | 8 | 3 + 1 | 4 | 7 | J09 | 3 |
| 9 | El Ayuntamiento | 25 | 22 | 3 | 3 + 0 | 2 | 6 | J10 | 4 |
| 10 | Gran Hotel Continental | 40 | 32 | 8 | 3 + 1 | 5 | 7 | J11 | 3 |
| 11 | Correos y Telégrafos | 35 | 29 | 6 | 3 + 1 | 4 | 7 | J12 | 2 |
| 12 | Barrio de los Gremios | 35 | 29 | 6 | 3 + 1 | 3 | 7 | J13 | 3 |
| 13 | La Torre del Reloj | 25 | 22 | 3 | 3 + 0 | 5 | 7 | J14 | 2 |
| 14 | La Maqueta | 25 | 22 | 3 | 3 + 0 | 2 | 6 | J15 | 1 |
| 15 | La Conservera del Muelle | 40 | 32 | 8 | 3 + 1 | 4 | 7 | J16 | 2 |
| ★ | Banco Central | 6 fases | — | — | La cámara del Banco: 6 fases | 2 | 4 | PF1 a PF6 | — |
| | **Total** | **557 + 6 fases** | **459** | **98** | **47 + 12** | **69** | **114** | **17 + 6 fases** | **47** |

A esto se suman: unos **70 pasos de montaje** (3 a 6 por caja del distrito, cortos porque reutilizan el
programa de la caja), **148 conceptos** (canon d.1), unos **300 malentendidos** (la media de las
tablas del temario es de 15 a 20 por capítulo), unos **120 términos de glosario** y **118
insignias** (K47: 12 en el MVP, 40 en la alfa y 118 en la 1.0; canon d.11).

**Reparto de tipos recomendado** (orientativo; el informe de cobertura lo vigila): `compila`
22 %, `predecir_salida` 20 %, `hueco` 14 %, `opcion_multiple` 10 %, `arreglar` 8 %, `ordenar` 6 %,
`encontrar_bug` 6 %, `senalar` 5 %, `traza` 3 %, `elegir_tipo` 3 %, `completar_match` 2 %
(casi todo en el Casino) y `leer_ficha` 1 % (casi todo en los distritos 0 a 6).

### 8.2 Tamaños

| Pieza | Tamaño |
|---|---|
| Contenido fuente (`contenido/`, TOML y Markdown) | ≈ 3 MB [estimación: unos 4 KB por reto] |
| Instantáneas versionadas | ≈ 8-12 MB [estimación]; razón para no guardar el `rendered` dos veces y comprimir con `git` (texto) |
| JSON publicado (brotli) | ≈ 18 KB de índice + 17 distritos de 15 a 40 KB: ≈ 500 KB en total, que se descarga por distrito (1.20) |

### 8.3 Esfuerzo

Horas por pieza, con ayuda de IA para el primer borrador y la verificación de CI hecha
[estimación; se recalibra con la primera caja real]:

| Pieza | Cantidad | Redactar con IA (h/u) | Jugar y revisar (h/u) | Total (h) |
|---|---|---|---|---|
| Reto sencillo (`opcion_multiple`, `predecir_salida`, `compila`, `senalar`) | 185 | 0,45 | 0,15 | 111 |
| Reto intermedio (`hueco`, `ordenar`, `elegir_tipo`, `completar_match`, `traza`, `leer_ficha`) | 183 | 0,65 | 0,20 | 156 |
| Reto de análisis (`arreglar`, `encontrar_bug`) | 91 | 0,90 | 0,25 | 105 |
| Variante de plantilla | 98 | 0,10 | 0,05 | 15 |
| Caja del distrito de escritorio (plantilla, solución, pruebas, impostores) | 17 | 4 | 1 | 85 |
| Paso de montaje | 70 | 0,30 | 0,10 | 28 |
| Fase del proyecto final | 6 | 6 | 2 | 48 |
| Guion (con narración, sonda y revisión de la lámina) | 69 | 2 | 0,5 | 173 |
| Pantalla del plan del Jefe | 114 | 0,60 | 0,15 | 86 |
| Ficha del Escribano | 47 | 0,60 | 0,15 | 35 |
| Catálogos (conceptos, malentendidos, glosario, insignias) | — | — | — | 90 |
| Piloto (las sesiones del autor [usuario FP9]) y recalibración (temario §7.4) | — | — | — | 120 |
| **Total** | | | | **≈ 1.050** |

De esas horas, unas **330** son de jugar, revisar y hacer el piloto: no se pueden delegar. Sin
probadores externos el piloto pesa menos; la cifra no se recalcula aquí (plan 7.5.2) [usuario FP9]. Las
otras **720** son de redactar con ayuda; bajan si la IA redacta lotes enteros (una caja entera de una vez)
y la persona solo revisa.

### 8.4 Plan por fases

Sigue el orden técnico de la arquitectura (§7.3). Las horas son solo de contenido (el código del
juego va aparte). Con 15 horas semanales de contenido:

| Fase | Contenido | Horas | Semanas | Resultado |
|---|---|---|---|---|
| 0. Spike S5 | Formato congelado (versión 1 del esquema); 10 retos de todos los tipos; 2 guiones; 3 fichas; 3 retos mal etiquetados a propósito que CI debe cazar (arquitectura §7.2) | 30 | 2 | `xtask contenido --verificar` funciona en CI en ≤ 2 min |
| 1. Rebanada vertical | Distritos 0, 1 y 2: 67 retos a mano, 15 variantes, 8 guiones, 19 pantallas, 3 cajas del distrito con montaje, 11 fichas, catálogos de esos capítulos | 130 | 9 | El **MVP** (H1): paradas 0 a 2 [usuario U03]. Publica 73 de estos retos (17 + 28 + 28), con dos variantes en cada ranura [usuario FP12, K97; antes «entre 63 y 73»]. El autor, como principiante, juega 30 minutos sin ayuda (arquitectura §7.3) [usuario FP9] |
| 2. El corazón de Rust | Distritos 3 a 6: 143 a mano, 32 variantes, 26 guiones, 30 pantallas, 5 cajas del distrito, 13 fichas | 275 | 18 | La **alfa** (H2: paradas 0 a 6, lo que el temario §10 llamaba MVP; K29): lo que ninguna otra herramienta enseña igual |
| 3. Temario completo | Distritos 7 a 15 y el Banco Central: 249 a mano, 51 variantes, 35 guiones, 65 pantallas, 9 cajas del distrito, 6 fases, 23 fichas | 505 | 34 | Versión 1.0 |
| 4. Piloto y recalibración | Las sesiones del autor [usuario FP9; antes, «3 a 5 personas»] y, tras publicar, los datos de uso; pre y post test; ajuste de niveles, distractores y pistas con 7.4 | 120 | 8 (en paralelo con el final de la fase 3) | Criterios del temario §7.4 cumplidos |

Total: unas 63 semanas de calendario con 15 horas semanales de contenido; el MVP (fases 0 y 1)
llega en unas 11 semanas y la alfa (hasta la fase 2), en unas 29. Las fechas del proyecto son las
del canon d.18 y el plan maestro (7.2).

### 8.5 Ritmo de producción: una caja por semana

| Día | Tarea | Herramienta |
|---|---|---|
| 1 | Borrador de las variantes de la caja (4 a 6 ranuras, de 8 a 12 retos) a partir de las fichas del temario y del catálogo de malentendidos (IA + persona) | `cargo xtask reto nuevo` |
| 2 | CI en verde: errores reales, salidas, órdenes, paletas; corregir lo que `rustc` desmienta | `cargo xtask contenido --verificar --solo` |
| 3 | Guion o guiones de la caja; tabla de pasos y sonda | `cargo xtask guion tabla` |
| 4 | Jugar la caja entera en la vista previa: noche y día, móvil, movimiento reducido, cada distractor y cada pista | `/dev/reto/[id]` |
| 5 | Correcciones, `estado = "revisado"`, *pull request* | CI |

Cada cuatro cajas, una sesión de piloto con quien no conozca el contenido: el propio usuario, que
aprende Rust desde cero, que es exactamente para quien se escribe, y que juega esas cajas antes de
revisarlas (ronda 0; temario §7.4). No hay probadores externos [usuario FP9; antes, «una persona
que no conozca el contenido»]; tras publicar, los datos de uso completan lo que una sola persona no
ve (plan 7.6.8).

### 8.6 Riesgos de producción

| Riesgo | Probabilidad | Impacto | Mitigación |
|---|---|---|---|
| El volumen se come el proyecto | Alta | Alto | MVP en la fase 1 y alfa en la fase 2; plantillas; una caja por semana; se publica por distritos |
| La IA inventa un comportamiento de Rust | Media | **Alto** | Ningún mensaje, salida ni línea se escribe a mano (6.8); todo lo que se puede compilar se compila; las opciones en lenguaje natural exigen guion o revisión humana |
| Distractores flojos que se descartan por forma | Media | Medio | Catálogo de malentendidos, aviso de longitud, estadísticas de reparto (7.4) |
| Desequilibrio de tipos (todo «¿compila?») | Media | Medio | Informe de cobertura (7.5) |
| Fatiga de revisión: aceptar instantáneas sin mirar | Media | Alto | Clases A a F (3.9); las A a D se revisan una a una; las F se muestrean |
| El temario cambia tras escribir retos | Baja | Medio | Los `id` son estables; un reto se mueve de caja sin cambiar su `id` |
| Un cambio de Rust invalida muchos retos | Baja por trimestre | Medio | Versión fijada; revisión trimestral en rama aparte |

---

## 9. Desviaciones propuestas

Respecto a lo decidido en las otras secciones. Cada una, con su motivo. Al final del motivo se
anota cómo la resolvió el canon 1.2; la columna «Lo decidido» conserva lo que decían entonces las
otras secciones.

| # | Documento y punto | Lo decidido | Lo que se propone | Motivo |
|---|---|---|---|---|
| 9.1 | Arquitectura §3.4 y §4.6 | `contenido/niveles/05-propiedad/nivel.toml`, un «nivel» con sus retos y una bóveda | `contenido/distritos/05-el-puerto/distrito.toml` con **cajas, ranuras y variantes** dentro; el JSON se genera por distrito | La dirección creativa organiza el progreso en distritos, cajas (ruedas) y pestillos, y `sistemas-de-juego.md` fija las ranuras con variantes; un «nivel» de la arquitectura es una caja. Las rutas pasan a `/distrito/[id]/caja/[caja]/rueda/[n]`, como ya propone `ux-pantallas-y-componentes.md` (D7). **Aceptada** (K74; rutas del canon b.8, K27) |
| 9.2 | Arquitectura §4.6 (ejemplo de reto) | Campos sueltos `compila`, `error_esperado`, `linea_error`, `[[opciones]]` | Tabla `[verificacion]` (con `errores` como conjunto) y una tabla por tipo (`[compila]`, `[hueco]`...) | Varios errores a la vez son reales (2.5); separar «lo que dice `rustc`» de «cómo se pregunta» permite validar cada tipo por separado. **Aceptada** (K74) |
| 9.3 | Temario D6 y en todo el texto | El compilador es «el Perito» | **El Escribano** | Lo fija la dirección creativa (§2.6); el temario ya prevé la sustitución sin cambiar la mecánica (su nota de coordinación en §0) y su texto actual ya usa «Escribano». **Cerrada** (K01): «informe del Perito» pasa a «ficha del Escribano» y el tipo T11 a `leer_ficha` (K19) |
| 9.4 | Temario §4.2 | Pistas: estetoscopio, linterna, ganzúa (+ silenciador) | Estetoscopio, **rayos X** y **chuleta** (+ silenciador): rayos X localiza como la linterna y abre la lámina; la chuleta da un caso parecido, no igual. **Ninguna pista descarta opciones** (K31) y la chuleta no tiene remate (K32) | Nombres de la dirección creativa (§2.6 y §9.4). El efecto en el dominio del temario (§6.2) se aplica por peldaño, no por nombre: acertar tras el primero (estetoscopio) mantiene la caja de Leitner; tras el segundo o el tercero, la baja una. **Aceptada** con los nombres del canon (K02); el silenciador es el de sistemas (K30) y la linterna queda solo para la inspectora Montero |
| 9.5 | Arquitectura §4.8 y temario §3.3 | `&mut` con icono de lápiz | **Llave inglesa** y contorno doble; `&` con ojo y contorno discontinuo | Lo fija la dirección creativa (§4.1.5 y §6.2). **Aceptada** (K72) |
| 9.6 | Arquitectura §4.6 | Líneas de código ≤ 60 columnas | Aviso a partir de 61, error a partir de 73 [usuario rev. 1.7] | Las cajas del distrito verificadas del temario tienen firmas de 64 columnas (`fn anadir_herramienta(mochila: &mut String, herramienta: &str) {`); en móvil, 60 tampoco caben, así que la ventanilla de código necesita desplazamiento horizontal o «Ajustar líneas» de todas formas. **Aceptada** (canon d.17) |
| 9.7 | Arquitectura §4.8 | `Prestar { de, a, exclusivo: bool }` y 11 operaciones | En TOML `tipo = "visita"` u `"obra"`; 17 operaciones (4.3) | Se lee mejor con la metáfora; las operaciones nuevas las piden los guiones de 4.10 (E0597 necesita `let x;` y bloques; E0106 necesita firmas) |
| 9.8 | Temario T04 | Respuesta de hueco desconocida = fallo para el repaso | **Intento neutro**: sin piloto ni botín perdido, y el siguiente acierto cuenta como `ConPistas(3)` | Una respuesta que la web no puede compilar puede ser válida: contarla como fallo castigaría a quien sabe más de lo previsto. Ver las respuestas válidas sí debe pesar, de ahí `ConPistas(3)`. **Aceptada** (K41) |
| 9.9 | Arquitectura §4.6 | CI ejecuta la salida «en el mismo *sandbox* del taller» | Se ejecuta **en nativo y en WASM** y se exige que coincidan | Detecta los retos que dependen del ancho de puntero (3.5) |
| 9.10 | Dirección creativa §6.3 | Mensajes con ruta `e0382.rs` | `src/main.rs` y *crate* `golpe` en todo el juego | Es lo que verá el jugador en un proyecto de Cargo y lo que usa el temario. **Aceptada** (canon d.17) |

---

## 10. Pendientes y dependencias con otras secciones

| Tema | Depende de | Qué falta |
|---|---|---|
| Reparto exacto de los 557 retos en ranuras y su `id` definitivo | Temario y sistemas de juego | Este documento fija el formato y el volumen; el reparto lo hacen ellos (sistemas de juego lo deja como tarea, su §12) |
| **Ruedas por caja: 4 a 6 o 6 a 10** | `sistemas-de-juego.md` (S1: 4 a 6) y `ux-pantallas-y-componentes.md` (U2: 6 a 10) | **Cerrado** (K23): de 4 a 6, como sistemas de juego. El validador lee los límites de una constante (`RUEDAS_MIN` y `RUEDAS_MAX`, canon d.19) |
| Formato de `logros.toml` | `sistemas-de-juego.md` §6.11 | Este documento no define otro (1.15); solo comprueba las etiquetas y tipos de reto que usan sus filtros |
| Precios de las pistas, botín, alarmas, silenciador, «No lo sé todavía» y la pregunta del porqué | `sistemas-de-juego.md` | Aquí solo se define el contenido de las pistas y qué `Resultado` produce cada evaluación. La «pregunta del porqué» de 1 de cada 3 ruedas (S4) necesitará un campo `porque` en los retos de opción: el plan maestro (6.6.6) ya lo llama `[porque]`; su forma interna se fija en el spike S5 |
| Rutas `/distrito/...` en vez de `/nivel/...` | Interfaz y arquitectura | Desviación 9.1; ya en `ux-pantallas-y-componentes.md`. **Cerrado**: rutas del canon b.8 (K27) |
| `taller` compilable en Linux (Job Object tras `cfg(windows)`) | Arquitectura | Lo necesita la ejecución en WASM del CI (3.3) |
| Nombres exactos de la API de wasmtime 51 para combustible, época y salida de un proceso WASI | Spike S2 | Marcados como [sin verificar] en 5.4 |
| Mensaje de pánico completo antes de la trampa en WASM; libtest con `--exact` en `wasm32-wasip1` | Spike S2 | 5.3 |
| `ra-ap-rustc_lexer` dentro del presupuesto de 200 KB del WASM (canon d.17, K99) | Spike S1 | La arquitectura estimaba 250 KB; el canon lo baja a 200 KB para que la primera pantalla quepa en 490 KB |
| Even Better TOML con `if`/`then` del esquema; `insta` con ruta propia de instantáneas | Spike S5 | 1.19 y 3.6 |
| Escenas de la fase 3 (cinta transportadora, apartado y telegrama, organigrama) | Dirección creativa y este motor | Mismo contrato que `memoria`; operaciones por diseñar |
| URL de cada sección del Libro en español | Comprobación manual | La web bloquea peticiones automáticas (temario §8.3) |
| Licencia del contenido | Usuario (arquitectura §7.1, RT15) | **Decidida** (U01 = a, 16-12-2026): CC BY-SA 4.0 para el contenido didáctico de `contenido/`, con los fragmentos de código de los retos bajo la licencia del código (MIT o Apache-2.0); la aplica la tarea FP5 |
| Nombre de la carpeta del Banco Central | Canon (K92, c.5) | **Cerrado** (canon K115): la carpeta es `banco-central`, sin número, y la expresión regular del `id` de distrito la admite como única excepción a las dos cifras (1.2) |
| Prefijo `P` de las plantillas | Canon a.3 (K91) | **Cerrado** (canon K116): las plantillas llevan el prefijo `PL` (`PL05.1`, variantes `PL05.1~1`), que no choca con las pantallas (`P05`, `P08.17`) |

---

## 11. Registro de verificación

Todo con `rustc 1.100.0 (0ef1bc386 2026-11-09)`, edición 2024, en Windows 11, compilando cada
programa como `src/main.rs` de un *crate* `golpe` en carpetas temporales fuera del repositorio.

| # | Qué | Resultado |
|---|---|---|
| 1 | Formato JSON de los diagnósticos (`--error-format=json`) | Campos `$message_type`, `message`, `code`, `level`, `spans`, `children`, `rendered`; el resumen «aborting due to...» llega con `level = "error"` y sin *spans* |
| 2 | Columnas de los diagnósticos | Cuentan caracteres: columna 33 con «año_ñu» delante, donde los bytes darían 35 |
| 3 | Errores de sintaxis y de *lints* | Sintaxis: `code = null`; `arithmetic_overflow` llega como `level = "error"` con ese nombre |
| 4 | Los seis programas de los guiones de 4.10 | E0382 (5:16), compila («oro y oro»), compila (dos líneas), E0502 (4:5), E0597 (5:16), E0106 (1:21); líneas relacionadas anotadas en 4.4 |
| 5 | E0384, E0499, E0505, E0506, E0596 | Línea principal y relacionadas como en la tabla de 4.4; el `help:` de E0505 propone `&plano.clone()` |
| 6 | Variantes de E0106: dos parámetros prestados y `&'static` | E0106 en 1:38 con `a` y `b`; E0515 en 3:5 |
| 7 | Los ejemplos de cada tipo de reto (1.12) | Todas las salidas, errores y líneas declaradas en los TOML coinciden, incluidas aceptadas, incorrectas, trampas y arreglos |
| 8 | Las 30 combinaciones de `elegir_tipo` | 7 compilan; 23 no (E0308, E0600, y E0600 + E0308 en `saldo: char`) |
| 9 | La paleta de `completar_match` | Tabla de 1.12 (E0532 + E0425, E0531, E0425) y el aviso `dead_code` de la variante con `u8` |
| 10 | Arnés de pruebas ocultas, en nativo | Solución, dos impostores, plantilla con `todo!()`, versión sin coma y firma cambiada (errores en las líneas 31, 37 y 38 del arnés) |
| 11 | Sondas | Orden de liberación «copia, botin»; capacidades 11/11 → 22/22, 2/2 → 3/4, 3/3, 8/8, 10/10 |
| 12 | Préstamos en dos fases | `botines.push(botines.len())` compila e imprime `[100, 250, 2]` |
| 13 | Espacios entre signos | `- >`, `: :` y `. .` no compilan; `& str` y `texto . len()` sí |
| 14 | Orden de un `HashMap` | Tres ejecuciones, tres órdenes distintos |
| 15 | `size_of::<String>()` y `usize::MAX` en 64 bits | 24 y 18446744073709551615 |
| 16 | Pánicos | `thread 'main' (NNNN) panicked at src/main.rs:5:18:` con identificador variable; mensaje de índice fuera de rango; pánico de UTF-8 de la `ñ` |
| 17 | Tiempos | 306 ms por compilación con enlazado; 147 ms con `--emit=metadata` |
| 18 | Prototipo del comprobador de juguete (apéndice A) | 11 pruebas pasan con `rustc --test`, sin avisos |
| 19 | Prototipo de normalización y de ordenar (2.2 y 2.4) | 6 pruebas pasan |
| 20 | `ra-ap-rustc_lexer` 0.190.0 en docs.rs | `tokenize(input: &str, frontmatter_allowed: FrontmatterAllowed)`; 43 variantes de `TokenKind`, todas de un solo carácter en los signos |
| 21 | `wasmtime-wasi` 51.0.1 en docs.rs | `p1::add_to_linker_sync`, `WasiP1Ctx`, `WasiCtxBuilder` (stdin, stdout, stderr, args, env, `preopened_dir`, `secure_random`, `insecure_random`, `wall_clock`, `monotonic_clock`, `build_p1`), `MemoryOutputPipe::new(capacity)` y error al escribir más de la capacidad |
| 22 | `wasmtime` 51.0.1 en docs.rs | `StoreLimitsBuilder` con `memory_size`, `instances`, `tables`, `memories`, `trap_on_grow_failure`, `build` |
| 23 | `svelte/motion` en svelte.dev | `Tween` y `Spring` (5.8.0), `prefersReducedMotion` (5.7.0); `tweened` y `spring` obsoletas |
| 24 | Los 30 bloques TOML de este documento | Todos son TOML válido. Un verificador escrito para esta sección (un embrión de `xtask contenido --verificar` en Python, guardado fuera del repositorio) hizo 84 compilaciones y comprobó cada `[verificacion]`, aceptada, incorrecta, trampa, orden libre, intercambio de líneas vecinas, arreglo, ficha de la paleta, fila de tipos, solución, impostor, chuleta, guion (`imprimir` = salida real, sondas, cobertura de líneas) y la plantilla P11.1 (salidas 4, 7 y 7). Cero fallos, salvo la plantilla vacía de 6.3, que es un esqueleto y no compila a propósito |

**Sin verificar:** el tamaño de `String` en `wasm32-wasip1` y todo lo que exige ese objetivo (no
está instalado en este equipo y no se instaló para no tocar la *toolchain* del usuario); los
nombres exactos de combustible y época de wasmtime 51; el comportamiento de libtest con
`--exact` en WASM; E0381 en el comprobador; las URL del Libro en español; Even Better TOML con
`if`/`then`. El código del *crate* `ra-ap-rustc_lexer` no se compiló aquí (no está en la caché
local y no se descargó nada).

---

## 12. Fuentes

- `rustc 1.100.0` del equipo del usuario (todas las comprobaciones de la sección 11).
- [ra-ap-rustc_lexer 0.190.0 en docs.rs](https://docs.rs/ra-ap-rustc_lexer/0.190.0/ra_ap_rustc_lexer/):
  `tokenize`, `TokenKind`, `FrontmatterAllowed`.
- [wasmtime-wasi 51.0.1: módulo `p1`](https://docs.rs/wasmtime-wasi/51.0.1/wasmtime_wasi/p1/index.html),
  [`WasiCtxBuilder`](https://docs.rs/wasmtime-wasi/51.0.1/wasmtime_wasi/struct.WasiCtxBuilder.html),
  [`MemoryOutputPipe`](https://docs.rs/wasmtime-wasi/51.0.1/wasmtime_wasi/p2/pipe/struct.MemoryOutputPipe.html)
  y su [código fuente](https://docs.rs/wasmtime-wasi/51.0.1/src/wasmtime_wasi/p2/pipe.rs.html).
- [wasmtime 51.0.1: `StoreLimitsBuilder`](https://docs.rs/wasmtime/51.0.1/wasmtime/struct.StoreLimitsBuilder.html).
- [Svelte: `svelte/motion`](https://svelte.dev/docs/svelte/svelte-motion).
- [Índice de errores de `rustc`](https://doc.rust-lang.org/error_codes/error-index.html).
- [El Libro de Rust en español](https://book.rustlang-es.org) y [en inglés](https://doc.rust-lang.org/book/).
- Secciones del plan: `arquitectura-decision.md`, `direccion-creativa.md`, `pedagogia-temario.md`.

---

## Apéndice A. Prototipo verificado del comprobador de préstamos de juguete

Prototipo sin dependencias de las reglas de 4.4, con NLL. Se compiló con `rustc --edition 2024
--test` y sus 11 pruebas pasan sin avisos **[verificado]**. Cada prueba reproduce un programa
real y comprueba que el comprobador da **el mismo código, la misma línea principal y las mismas
líneas relacionadas** que `rustc 1.100`. No es el *crate* `memoria` (que tendrá escenas,
disposición y `String` en vez de `&'static str`), pero fija el algoritmo y sirve de primera
batería de pruebas para el spike S3.

```rust
//! Comprobador de préstamos de juguete: prototipo sin dependencias.
//! Modela NLL: un pase (préstamo) vive desde que se crea hasta su último uso.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TipoPase {
    Visita, // &
    Obra,   // &mut
}

#[derive(Debug, Clone)]
pub enum Op {
    Declarar { var: &'static str, mutable: bool, copia: bool, con_valor: bool },
    Mover { de: &'static str, a: &'static str },
    Clonar { de: &'static str, a: &'static str },
    Prestar { de: &'static str, a: Option<&'static str>, tipo: TipoPase },
    Usar { var: &'static str },
    Asignar { var: &'static str },
    AbrirAmbito,
    CerrarAmbito,
}

pub struct Paso {
    pub linea: u16,
    pub ops: Vec<Op>,
}

#[derive(Debug, PartialEq)]
pub struct ErrorPrestamo {
    pub codigo: &'static str,
    pub linea: u16,
    pub relacionadas: Vec<u16>,
}

#[derive(Clone, Copy, PartialEq)]
enum Estado {
    SinValor,
    Vivo,
    Movido(u16),
}

struct Casillero {
    nombre: &'static str,
    mutable: bool,
    copia: bool,
    estado: Estado,
    linea_decl: u16,
    ambito: usize,
}

struct Pase {
    de: usize, // índice del casillero prestado
    tipo: TipoPase,
    linea: u16,
    fin: usize, // índice del paso con el último uso
}

/// Último paso en el que se usa `var` después del paso `desde`.
fn ultimo_uso(pasos: &[Paso], var: &str, desde: usize) -> usize {
    let mut fin = desde;
    for (i, p) in pasos.iter().enumerate().skip(desde + 1) {
        for op in &p.ops {
            let usa = match op {
                Op::Usar { var: v } | Op::Asignar { var: v } => *v == var,
                Op::Mover { de, .. } | Op::Clonar { de, .. } => *de == var,
                Op::Prestar { de, .. } => *de == var,
                _ => false,
            };
            if usa {
                fin = i;
            }
        }
    }
    fin
}

pub fn comprobar(pasos: &[Paso]) -> Result<(), ErrorPrestamo> {
    let mut casilleros: Vec<Casillero> = Vec::new();
    let mut pases: Vec<Pase> = Vec::new();
    let mut ambito = 0;
    for (k, paso) in pasos.iter().enumerate() {
        let l = paso.linea;
        for op in &paso.ops {
            // El casillero visible con ese nombre es el último declarado.
            let buscar = |cs: &Vec<Casillero>, n: &str| {
                cs.iter().rposition(|c| c.nombre == n).expect("variable declarada")
            };
            // Pases vivos sobre el casillero `c` en el paso `k`.
            let vivos = |ps: &Vec<Pase>, c: usize| -> Vec<usize> {
                (0..ps.len()).filter(|&i| ps[i].de == c && ps[i].fin >= k).collect()
            };
            let fin_l = |p: &Pase| pasos[p.fin].linea;
            match op {
                Op::Declarar { var, mutable, copia, con_valor } => {
                    let estado = if *con_valor { Estado::Vivo } else { Estado::SinValor };
                    casilleros.push(Casillero {
                        nombre: var,
                        mutable: *mutable,
                        copia: *copia,
                        estado,
                        linea_decl: l,
                        ambito,
                    });
                }
                Op::Usar { var } | Op::Clonar { de: var, .. } => {
                    let c = buscar(&casilleros, var);
                    if let Estado::Movido(lm) = casilleros[c].estado {
                        let rel = vec![lm, casilleros[c].linea_decl];
                        return Err(ErrorPrestamo { codigo: "E0382", linea: l, relacionadas: rel });
                    }
                    for i in vivos(&pases, c) {
                        if pases[i].tipo == TipoPase::Obra && pases[i].linea < l {
                            let rel = vec![pases[i].linea, fin_l(&pases[i])];
                            return Err(ErrorPrestamo { codigo: "E0502", linea: l, relacionadas: rel });
                        }
                    }
                    if let Op::Clonar { a, .. } = op {
                        casilleros.push(Casillero {
                            nombre: a,
                            mutable: false,
                            copia: false,
                            estado: Estado::Vivo,
                            linea_decl: l,
                            ambito,
                        });
                    }
                }
                Op::Mover { de, a } => {
                    let c = buscar(&casilleros, de);
                    if let Estado::Movido(lm) = casilleros[c].estado {
                        let rel = vec![lm, casilleros[c].linea_decl];
                        return Err(ErrorPrestamo { codigo: "E0382", linea: l, relacionadas: rel });
                    }
                    if let Some(&i) = vivos(&pases, c).first() {
                        let rel = vec![casilleros[c].linea_decl, pases[i].linea, fin_l(&pases[i])];
                        return Err(ErrorPrestamo { codigo: "E0505", linea: l, relacionadas: rel });
                    }
                    let copia = casilleros[c].copia;
                    if !copia {
                        casilleros[c].estado = Estado::Movido(l);
                    }
                    casilleros.push(Casillero {
                        nombre: a,
                        mutable: false,
                        copia,
                        estado: Estado::Vivo,
                        linea_decl: l,
                        ambito,
                    });
                }
                Op::Prestar { de, a, tipo } => {
                    let c = buscar(&casilleros, de);
                    if let Estado::Movido(lm) = casilleros[c].estado {
                        let rel = vec![lm, casilleros[c].linea_decl];
                        return Err(ErrorPrestamo { codigo: "E0382", linea: l, relacionadas: rel });
                    }
                    if *tipo == TipoPase::Obra && !casilleros[c].mutable {
                        return Err(ErrorPrestamo { codigo: "E0596", linea: l, relacionadas: vec![] });
                    }
                    for i in vivos(&pases, c) {
                        let codigo = match (pases[i].tipo, *tipo) {
                            (TipoPase::Visita, TipoPase::Visita) => continue,
                            (TipoPase::Obra, TipoPase::Obra) => "E0499",
                            _ => "E0502",
                        };
                        let rel = vec![pases[i].linea, fin_l(&pases[i])];
                        return Err(ErrorPrestamo { codigo, linea: l, relacionadas: rel });
                    }
                    // Un pase temporal (llamada a método) solo vive en este paso.
                    let fin = match a {
                        Some(v) => ultimo_uso(pasos, v, k),
                        None => k,
                    };
                    pases.push(Pase { de: c, tipo: *tipo, linea: l, fin });
                    if let Some(v) = a {
                        match casilleros.iter().rposition(|x| x.nombre == *v) {
                            Some(t) if casilleros[t].estado == Estado::SinValor => {
                                casilleros[t].estado = Estado::Vivo;
                            }
                            _ => casilleros.push(Casillero {
                                nombre: v,
                                mutable: false,
                                copia: *tipo == TipoPase::Visita,
                                estado: Estado::Vivo,
                                linea_decl: l,
                                ambito,
                            }),
                        }
                    }
                }
                Op::Asignar { var } => {
                    let c = buscar(&casilleros, var);
                    if casilleros[c].estado != Estado::SinValor && !casilleros[c].mutable {
                        let rel = vec![casilleros[c].linea_decl];
                        return Err(ErrorPrestamo { codigo: "E0384", linea: l, relacionadas: rel });
                    }
                    if let Some(&i) = vivos(&pases, c).first() {
                        let rel = vec![pases[i].linea, fin_l(&pases[i])];
                        return Err(ErrorPrestamo { codigo: "E0506", linea: l, relacionadas: rel });
                    }
                    casilleros[c].estado = Estado::Vivo;
                }
                Op::AbrirAmbito => ambito += 1,
                Op::CerrarAmbito => {
                    // Se libera en orden inverso al de declaración.
                    for c in (0..casilleros.len()).rev() {
                        if casilleros[c].ambito != ambito {
                            continue;
                        }
                        if let Some(&i) = vivos(&pases, c).iter().find(|&&i| pases[i].fin > k) {
                            let rel = vec![casilleros[c].linea_decl, l, fin_l(&pases[i])];
                            let linea = pases[i].linea;
                            return Err(ErrorPrestamo { codigo: "E0597", linea, relacionadas: rel });
                        }
                    }
                    casilleros.retain(|c| c.ambito != ambito);
                    ambito = ambito.saturating_sub(1);
                }
            }
        }
    }
    Ok(())
}

fn main() {}

#[cfg(test)]
mod pruebas {
    use super::*;
    use Op::*;
    use TipoPase::*;

    fn p(linea: u16, ops: Vec<Op>) -> Paso {
        Paso { linea, ops }
    }
    fn texto(var: &'static str, mutable: bool) -> Op {
        Declarar { var, mutable, copia: false, con_valor: true }
    }
    fn error(codigo: &'static str, linea: u16, mut rel: Vec<u16>) -> Result<(), ErrorPrestamo> {
        rel.sort();
        Err(ErrorPrestamo { codigo, linea, relacionadas: rel })
    }
    fn ordenado(r: Result<(), ErrorPrestamo>) -> Result<(), ErrorPrestamo> {
        r.map_err(|mut e| {
            e.relacionadas.sort();
            e
        })
    }

    #[test]
    fn g1_mover_string_e0382() {
        let g = vec![
            p(2, vec![texto("botin", false)]),
            p(3, vec![Mover { de: "botin", a: "maleta" }]),
            p(4, vec![Usar { var: "maleta" }]),
            p(5, vec![Usar { var: "botin" }]),
        ];
        assert_eq!(ordenado(comprobar(&g)), error("E0382", 5, vec![2, 3]));
    }

    #[test]
    fn g2_clonar_compila() {
        let g = vec![
            p(2, vec![texto("botin", false)]),
            p(3, vec![Clonar { de: "botin", a: "copia" }]),
            p(4, vec![Usar { var: "botin" }, Usar { var: "copia" }]),
            p(5, vec![CerrarAmbito]),
        ];
        assert_eq!(comprobar(&g), Ok(()));
    }

    #[test]
    fn g3_visitas_multiples_compila() {
        let g = vec![
            p(2, vec![texto("plano", true)]),
            p(3, vec![Prestar { de: "plano", a: Some("vistazo_a"), tipo: Visita }]),
            p(4, vec![Prestar { de: "plano", a: Some("vistazo_b"), tipo: Visita }]),
            p(5, vec![Usar { var: "vistazo_a" }, Usar { var: "vistazo_b" }]),
            p(6, vec![Prestar { de: "plano", a: None, tipo: Obra }]),
            p(7, vec![Usar { var: "plano" }]),
            p(8, vec![CerrarAmbito]),
        ];
        assert_eq!(comprobar(&g), Ok(()));
    }

    #[test]
    fn g4_estante_e0502() {
        let g = vec![
            p(2, vec![texto("botines", true)]),
            p(3, vec![Prestar { de: "botines", a: Some("primero"), tipo: Visita }]),
            p(4, vec![Prestar { de: "botines", a: None, tipo: Obra }]),
            p(5, vec![Usar { var: "primero" }]),
        ];
        assert_eq!(ordenado(comprobar(&g)), error("E0502", 4, vec![3, 5]));
    }

    #[test]
    fn g5_colgante_e0597() {
        let g = vec![
            p(2, vec![Declarar { var: "pase", mutable: false, copia: true, con_valor: false }]),
            p(3, vec![AbrirAmbito]),
            p(4, vec![texto("llave", false)]),
            p(5, vec![Prestar { de: "llave", a: Some("pase"), tipo: Visita }]),
            p(6, vec![CerrarAmbito]),
            p(7, vec![Usar { var: "pase" }]),
        ];
        assert_eq!(ordenado(comprobar(&g)), error("E0597", 5, vec![4, 6, 7]));
    }

    #[test]
    fn e0499_dos_pases_de_obra() {
        let g = vec![
            p(2, vec![texto("plano", true)]),
            p(3, vec![Prestar { de: "plano", a: Some("pase_a"), tipo: Obra }]),
            p(4, vec![Prestar { de: "plano", a: Some("pase_b"), tipo: Obra }]),
            p(5, vec![Usar { var: "pase_a" }]),
            p(6, vec![Usar { var: "pase_b" }]),
        ];
        assert_eq!(ordenado(comprobar(&g)), error("E0499", 4, vec![3, 5]));
    }

    #[test]
    fn e0505_mover_lo_prestado() {
        let g = vec![
            p(2, vec![texto("plano", false)]),
            p(3, vec![Prestar { de: "plano", a: Some("vistazo"), tipo: Visita }]),
            p(4, vec![Mover { de: "plano", a: "maleta" }]),
            p(5, vec![Usar { var: "vistazo" }, Usar { var: "maleta" }]),
        ];
        assert_eq!(ordenado(comprobar(&g)), error("E0505", 4, vec![2, 3, 5]));
    }

    #[test]
    fn e0506_asignar_lo_prestado() {
        let g = vec![
            p(2, vec![Declarar { var: "botin", mutable: true, copia: true, con_valor: true }]),
            p(3, vec![Prestar { de: "botin", a: Some("vistazo"), tipo: Visita }]),
            p(4, vec![Asignar { var: "botin" }]),
            p(5, vec![Usar { var: "vistazo" }, Usar { var: "botin" }]),
        ];
        assert_eq!(ordenado(comprobar(&g)), error("E0506", 4, vec![3, 5]));
    }

    #[test]
    fn e0596_obra_sin_mut() {
        let g = vec![
            p(2, vec![texto("mochila", false)]),
            p(3, vec![Prestar { de: "mochila", a: Some("pase"), tipo: Obra }]),
            p(4, vec![Usar { var: "pase" }]),
        ];
        assert_eq!(comprobar(&g), error("E0596", 3, vec![]));
    }

    #[test]
    fn e0384_asignar_dos_veces() {
        let g = vec![
            p(2, vec![Declarar { var: "intentos", mutable: false, copia: true, con_valor: true }]),
            p(3, vec![Usar { var: "intentos" }]),
            p(4, vec![Asignar { var: "intentos" }]),
        ];
        assert_eq!(comprobar(&g), error("E0384", 4, vec![2]));
    }

    #[test]
    fn nll_el_pase_que_ya_no_se_usa_no_bloquea() {
        // Igual que g4, pero `primero` se usa ANTES del push: compila.
        let g = vec![
            p(2, vec![texto("botines", true)]),
            p(3, vec![Prestar { de: "botines", a: Some("primero"), tipo: Visita }]),
            p(4, vec![Usar { var: "primero" }]),
            p(5, vec![Prestar { de: "botines", a: None, tipo: Obra }]),
        ];
        assert_eq!(comprobar(&g), Ok(()));
    }
}
```

Programas reales de cada prueba (los de 4.10 y los de la tabla de 4.4):

| Prueba | Programa | `rustc 1.100` |
|---|---|---|
| `g1_mover_string_e0382` | G05-mover-string | E0382 en 5; relacionadas 2 y 3 |
| `g2_clonar_compila` | G05-clonar | Compila |
| `g3_visitas_multiples_compila` | G06-visitas | Compila |
| `g4_estante_e0502` | G06-estante | E0502 en 4; relacionadas 3 y 5 |
| `g5_colgante_e0597` | G14-pase-colgante | E0597 en 5; relacionadas 4, 6 y 7 |
| `e0499_dos_pases_de_obra` | R06.51 sin la última línea | E0499 en 4; relacionadas 3 y 5 |
| `e0505_mover_lo_prestado` | `let plano = ...; let vistazo = &plano; let maleta = plano; println!("{vistazo} {maleta}");` | E0505 en 4; relacionadas 2, 3 y 5 |
| `e0506_asignar_lo_prestado` | `let mut botin = 5; let vistazo = &botin; botin = 6; println!("{vistazo} {botin}");` | E0506 en 4; relacionadas 3 y 5 |
| `e0596_obra_sin_mut` | `let mochila = String::from("ganzúa"); let pase = &mut mochila; ...` | E0596 en 3; sin relacionadas |
| `e0384_asignar_dos_veces` | `let intentos = 3; println!(...); intentos = 2; ...` | E0384 en 4; relacionada 2 |
| `nll_el_pase_que_ya_no_se_usa_no_bloquea` | G06-estante con el `println!` antes del `push` | Compila e imprime `100` (es el par de contraste) |


