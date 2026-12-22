# Arte y audio: producción

> Ajustada al canon 1.2 el 18-12-2026 (tarea FP3).

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Revientacajas: el golpe del siglo.** Sección del plan maestro: dirección técnica de arte y
> audio. Qué recursos hay que fabricar, con qué herramientas, en qué formato, cuánto pueden pesar
> y cómo se licencian.
> Redactado el 16 de diciembre de 2026, en el equipo del usuario (Windows 11, Blender 5.2.3 LTS,
> Inkscape 1.4.2, ffmpeg 9.0.2, Pillow 13.0.0, Microsoft Edge 159, RTX 4060 Laptop).
>
> Marcas: **[medido]** = lo he ejecutado o medido en este equipo; **[verificado]** = comprobado en
> la fuente original (web o documentación); **[sin verificar]** = recomendación que hay que
> confirmar antes de usarla.
>
> Fuentes de verdad que esta sección respeta: `arquitectura-decision.md` (C+: Svelte 5 + núcleo
> Rust en WASM + Tauri 2; web estática en Cloudflare Workers) y `direccion-creativa.md` («Esmalte y
> pan de oro», tokens, el dial, «La apertura», audio). Donde esta sección propone cambiar algo, lo
> dice en [§10 Desviaciones propuestas](#10-desviaciones-propuestas).

Material de prueba de esta sección, todo en `docs/plan/arte/`:

| Ruta | Qué es |
|---|---|
| `scripts/caja_fuerte_puerta.py` | Modelado procedural de la caja fuerte con su dial, montajes de luz noche/día, cámaras, contorno Line Art, render fijo y secuencia de apertura (Blender 5.2 sin ventana) |
| `scripts/convertir_y_medir.py` | Conversión de maestros a AVIF/WebP 1x y 2x, hojas de sprites, animadas y vídeo; tabla de pesos |
| `scripts/generar_svg.py` | Dial SVG de la interfaz, 8 iconos de muestra, sprite `<symbol>` y página de prueba 2D sobre la capa 3D |
| `scripts/sondeo_api.py`, `scripts/sondeo_lineart.py` | Sondeo de la API de Blender 5.2 (motores, formatos, códecs, Line Art) |
| `renders/caja-fuerte_heroe_{noche,dia}_1600x1000.png` | **Renders pedidos** (EEVEE) |
| `renders/caja-fuerte_heroe-cycles_{noche,dia}_1600x1000.png` | Los mismos con Cycles, para comparar |
| `renders/caja-fuerte_frontal-sin-dial_{noche,dia}_960x1200.png` | Capa frontal transparente para poner el dial SVG encima |
| `renders/registro-tiempos.jsonl` | Tiempos de cada render (una línea JSON por render) |
| `web/` | Salidas para la web (AVIF, WebP, vídeo) y `medidas.json` |
| `svg/` | Dial, iconos y `prueba-2d.html` |
| `audio-prueba/` | Un «tic» de dial sintetizado y un ambiente de lluvia, en Opus/WebM, Opus/Ogg, AAC y MP3 |
| `pruebas/` | Iteraciones, comparativas, banco de decodificación y capturas |
| `CREDITOS.toml` | Ejemplo real del registro de licencias |
| `caja_fuerte_generada.blend` | El `.blend` que genera el script (para abrirlo y mirar la estructura) |

---

## Índice

0. [Resumen de decisiones](#0-resumen-de-decisiones)
1. [Alcance y reconciliación con el temario](#1-alcance-y-reconciliación-con-el-temario)
2. [Lista maestra de recursos](#2-lista-maestra-de-recursos)
3. [Pipeline 3D con Blender 5.2](#3-pipeline-3d-con-blender-52)
4. [Pipeline 2D: Inkscape y SVG](#4-pipeline-2d-inkscape-y-svg)
5. [Audio](#5-audio)
6. [Presupuesto de tamaño y rendimiento](#6-presupuesto-de-tamaño-y-rendimiento)
7. [Licencias y atribuciones](#7-licencias-y-atribuciones)
8. [Plan de producción](#8-plan-de-producción)
9. [Riesgos](#9-riesgos)
10. [Desviaciones propuestas](#10-desviaciones-propuestas)
11. [Pendientes y dependencias](#11-pendientes-y-dependencias)
12. [Registro de verificación](#12-registro-de-verificación)
13. [Fuentes](#13-fuentes)

---

## 0. Resumen de decisiones

| Tema | Decisión | Base |
|---|---|---|
| Formato de imagen en la web | **AVIF** (10 bits cuando viene de un maestro de 16 bits) con **WebP** de respaldo. Sin PNG en la web salvo iconos de la aplicación e imagen para redes. | Medido: el héroe de 1600×1000 pesa 31–34 KB en AVIF, 47–52 KB en WebP y 774–784 KB en PNG. El AVIF de 10 bits conserva 131 niveles en el degradado del fondo frente a 29–35 del de 8 bits, y pesa menos (19,5 KB). |
| Maestros | PNG de 16 bits (o EXR) fuera de la web, en `arte/` con Git LFS. Se regeneran desde el `.blend` y el script. | Los PNG de 16 bits pesan 6–6,5 MB cada uno [medido]. |
| Motor | **EEVEE por defecto** (iteración, capas de interfaz y secuencias). **Cycles** para portada, fondos y ciudad, donde el latón tiene que reflejar lo que está fuera de cuadro. Un recurso nunca mezcla motores entre su capa fija y su secuencia. | EEVEE: 8–10 s por imagen de 1600×1000; 2,5 s por fotograma de 960×1200. Cycles con OptiX: 17 s y latón más creíble [medido]. |
| Gestión del color | **AgX con «Medium High Contrast»** en todos los renders. El color se calibra midiendo parches del render, no forzando la vista «Standard». | «Standard» satura el latón a naranja bajo la luz de sodio y quema el barniz [medido]. |
| Contorno | **Line Art** de Grease Pencil (Blender 5.2) en tinta `#13281F`, sobre la colección `caja`; los detalles pequeños (remaches, marcas, letras) van en una colección sin contorno. | Prueba con y sin contorno [medido]. |
| El dial | **SVG interactivo encima de una capa 3D «sin dial»**. Su posición sale de proyectar el centro del dial con la cámara ortográfica (el script exporta los anclajes). | Prueba 2D sobre 3D en Edge [medido]. |
| La apertura | **24 fotogramas a 30 fps, una imagen por fotograma** (AVIF con respaldo WebP), decodificadas por adelantado con `createImageBitmap` y pintadas en un `<canvas>` al ritmo del reloj de audio. La versión corta tendrá una secuencia propia [usuario rev. 1.7]; hasta entonces reutiliza los fotogramas 1 a 5, que apenas entreabren la puerta (unos 6,6°) [medido en S6]. | Comparativa medida de 9 variantes (§3.13). Decodificar 24 fotogramas de 960×1200 en AVIF: 156 ms en total en este equipo [medido]. |
| 2D | SVG con **colores literales de los tokens + una clase por material**; la hoja de estilos del juego cambia esos colores con variables CSS. Iconos con `currentColor`. Nada de `var()` en atributos de los SVG fuente y nada de `--` dentro de comentarios XML. | Inkscape pinta en negro los `var()` y rechaza el archivo con `--` en un comentario [medido]. |
| Audio | **Opus en contenedor WebM** (`.webm`) con **AAC en `.m4a`** de respaldo, elegido con una sonda de decodificación real. Música por capas con Web Audio: bucles de 40 s como máximo, capas mono donde se pueda, cambios de capa en el siguiente compás. Subtítulos de sonido visuales. | Safari decodifica Opus en Ogg solo desde 18.4 y de forma irregular; en WebM es lo más fiable [verificado en fuentes de terceros]. |
| Presupuesto | Arte de la primera pantalla jugable ≤ 60 KB, dentro de sus 490 KB (canon K99); por parada ≤ 300 KB de arte y ≤ 1,2 MB de audio (diferido); por tipo de caja ≤ 25 + 60 KB de capas y ≤ 500 KB de apertura a 2x. Juego completo ≈ 29 MB en un tema. Instalador de escritorio ≤ 60 MB, con ≤ 32 MB de recursos (canon K71). | §6; canon d.17. |
| Licencias | Solo **CC0, CC BY 4.0, OFL 1.1** y la licencia de Sonniss #GameAudioGDC. Prohibidas CC BY-NC, Sampling+ y RemArc (BBC). Todo en `arte/CREDITOS.toml`, que genera la pantalla de créditos y `CREDITS.md`. | §7. |

---

## 1. Alcance y reconciliación con el temario

### 1.1 Qué cubre esta sección

- La **lista de recursos** (imagen, secuencia y audio) con tamaño, formato, prioridad y variantes.
- Los **pipelines**: Blender por lotes, Inkscape/SVG, conversión, audio.
- Los **presupuestos** de peso y memoria, la carga perezosa y la caché.
- Las **licencias** y el registro de créditos.

No cubre el diseño de cada pantalla (dirección creativa), el motor de visualizaciones (arquitectura
§4.8) ni el corte de retos (temario).

### 1.2 Paradas de la ciudad frente a capítulos del temario

La dirección creativa organiza la ciudad en **16 lugares** (prólogo + 15 distritos) y el Banco
Central. El temario (`pedagogia-temario.md`) tiene **17 capítulos** (0 a 16) y un proyecto final.
Sus escenarios propios («La hucha del quiosco», «La casa de empeños»...) son ahora **lugares dentro
de las paradas** y dan nombre a las cajas del distrito (canon K04 y c.3). Los recursos se
identifican por **parada de la dirección creativa** (`p00` a `p15`, `banco`), que es lo que se
dibuja; el temario se engancha por su capítulo. La única diferencia de corte es que el temario
separa *slices* (cap. 7) de referencias (cap. 6): la parada 6, el Archivo Municipal, tiene **dos
salas** y un solo pestillo (canon K21 y K10). Correspondencia completa en el canon (c.1).

| Parada (arte) | Lugar | Libro | Capítulo del temario | Consecuencia para el arte |
|---|---|---|---|---|
| p00 | Estación del Norte | 1 y 3.4 (el juego del cap. 2 se juega aquí, sin código) | 0 «La entrevista», en el andén | Un fondo (F00) |
| p01 | Barrio de los Casilleros | 3.1 | 1 | Incluye el **Bar La Ganzúa**, el bar de la banda (escenas del acto I) |
| p02 | Mercado de Pesos y Medidas | 3.2 | 2 | — |
| p03 | Calle de los Oficios | 3.3 | 3 | — |
| p04 | Cocheras del Tranvía | 3.5 (y el juego del cap. 2, programado) | 4 | — |
| p05 | El Puerto | 4.1 | 5 | — |
| p06 | El Archivo Municipal | 4.2, 4.3 | 6 y 7 | **Dos salas**: `p06a`, sala «Ventanillas de consulta» (préstamos), y `p06b`, «Sala de recortes» (*slices* y texto). Un fondo extra |
| p07 | La Jefatura | 5 | 8 | — |
| p08 | Casino Oriente | 6 | 9 | — |
| p09 | El Ayuntamiento | 7 | 10 | — |
| p10 | Gran Hotel Continental | 8 | 11 | — |
| p11 | Correos y Telégrafos | 9 | 12 | — |
| p12 | Barrio de los Gremios | 10.1, 10.2 | 13 | — |
| p13 | La Torre del Reloj | 10.3 | 14 | — |
| p14 | La Maqueta | 11 | 15 | — |
| p15 | La Conservera del Muelle | 13 | 16 | — |
| banco | Banco Central | todo | Proyecto final | Cámara de 15 pestillos; giro y epílogo |

Las discrepancias de nombres que esta sección necesitaba resueltas antes de producir retratos e
iconos ya están cerradas por el canon:

- El compilador es **el Escribano** (canon K01); «el Perito» queda retirado.
- Las pistas del Tuerto son **estetoscopio, rayos X y chuleta**, más el **silenciador** aparte; la
  linterna es solo de la inspectora Montero (canon K02). El juego de iconos de §2.4 ya no lleva
  alternativas.
- El prólogo ocurre en la **Estación del Norte**, con la entrevista en el andén; el Bar La Ganzúa
  es el bar de la banda en el Barrio de los Casilleros (canon K03). El fondo F00 no cambia.

---

## 2. Lista maestra de recursos

### 2.1 Cómo leer las tablas

- **Id**: se conservan los de `direccion-creativa.md` §7.5 (A, U, D, P, T, I) y se añaden IC (iconos
  uno a uno), F (fondos por parada), S (secuencias), X (texturas), SFX, AMB y MUS (audio). Las
  familias A, U, D, P, T, I y S llevan el prefijo `ART-` (`ART-U01`, `ART-T01`, `ART-S01`...) para
  no chocar con las decisiones `U01`, las pantallas `P01` o los tipos de reto `T01`; los fondos
  conservan `F00` (canon a.3 y K91).
- **Tipo**: `2D SVG` (vector, temable), `2D SVG gen.` (lo dibuja el código a partir de datos),
  `3D render` (imagen fija de Blender), `3D capas` (varias imágenes con alfa que se componen),
  `secuencia` (fotogramas), `audio`.
- **Día/noche**: `tokens` = un solo archivo que cambia con CSS; `2 renders` = un archivo por modo;
  `neutro` = igual en los dos.
- **Prioridad**: **MVP** (hito H1: paradas 0 a 2, la opción que elegiste en [usuario U03]),
  **Alfa** (hito H2: paradas 0 a 6), **1.0**, **Exp.** (expansión).
- **Tamaño objetivo**: tamaño en píxeles CSS en pantalla (1x). El 2x dobla cada lado.
- **Peso objetivo**: transferido, por modo y por escala servida (normalmente 2x en AVIF). Los SVG,
  comprimidos con brotli.

### 2.2 Identidad (A)

| Id | Recurso | Tipo | Dónde se usa | Día/noche | Prior. | Tamaño objetivo | Formato final | Peso obj. |
|---|---|---|---|---|---|---|---|---|
| ART-A01 | Logo «Revientacajas» fileteado (horizontal, apilado, una tinta, reducido) | 2D SVG | Portada, créditos, carga, web de descarga | tokens (pan de oro y tinta por clase) | MVP | 520×160 (horizontal) | SVG en línea | ≤ 12 KB |
| ART-A02 | Icono de la aplicación: dial con bocallave | 2D SVG → PNG | Tauri (`icons/`), PWA, favicon | neutro | MVP | 16 a 1024 | `icon.ico`, `icon.icns`, PNG 32/128/256/512, maskable 512, `favicon.svg` (con `prefers-color-scheme` dentro) | ≤ 4 KB el SVG |
| ART-A03 | Imagen para redes (Open Graph) | 3D render + logo | Al compartir el enlace | noche | MVP | 1200×630 | JPEG calidad 85 (las redes no leen AVIF) | ≤ 120 KB |
| ART-A04 | Pantalla de carga: dial girando en trinquete | 2D SVG + CSS | Mientras carga el WASM | tokens | MVP | 96×96 | SVG en línea | ≤ 3 KB |
| ART-A05 | Cinta con lema «Las cajas no se fuerzan: se entienden» | 2D SVG | Portada | tokens | 1.0 | 420×60 | SVG (texto real) | ≤ 4 KB |

### 2.3 Interfaz (U)

| Id | Recurso | Tipo | Dónde se usa | Día/noche | Prior. | Tamaño objetivo | Formato final | Peso obj. |
|---|---|---|---|---|---|---|---|---|
| ART-U01 | Placa de latón con tornillos y chaflán (también la placa pequeña «Versión temprana 0.1» de la portada, canon K108) | 2D SVG (9 zonas) | Cabeceras (`h1`/`h2`) | tokens | MVP | ancho libre × 48–64 | SVG en CSS `border-image` o componente | ≤ 2 KB |
| ART-U02 | Botones: latón, esmalte, texto | estilos + textura SVG | Todas las pantallas | tokens | MVP | alto 44–48 | CSS | — |
| ART-U03 | Interruptor de baquelita | 2D SVG | Ajustes | tokens | MVP | 52×28 | SVG en línea | ≤ 1,5 KB |
| ART-U04 | Regulador (mando de radio) | 2D SVG | Ajustes (volumen, texto) | tokens | MVP | ancho libre × 44 | SVG + `<input type=range>` | ≤ 2 KB |
| ART-U05 | **Dial** (2 a 6 posiciones; 100 marcas; números reales) | 2D SVG | Reto, portada, apertura | tokens de material + tinte de luz por modo | MVP | 140×140 en el reto; 133×133 sobre la caja de 480×600 | SVG en línea (componente) | ≤ 4 KB [medido: 5,8 KB sin comprimir] |
| ART-U06 | Ruedas de combinación (3 a 6) | 2D SVG gen. | Reto, apertura | tokens | MVP | 150×34 | SVG en línea | ≤ 2 KB |
| ART-U07 | Pilotos (apagado, verde, ámbar, rojo; forma propia cada uno) | 2D SVG | HUD, alarmas, compilando | tokens | MVP | 16×16 a 24×24 | `<symbol>` | ≤ 1 KB |
| ART-U08 | Etiqueta de equipaje (ayuda y glosario) | 2D SVG + estilos | Términos del glosario | tokens | MVP | libre | CSS `clip-path` + SVG del ojal | ≤ 1 KB |
| ART-U09 | Ficha del Escribano | estilos + textura de papel X03 | Resultado de compilar | tokens | MVP | 560 de ancho | CSS | — |
| ART-U10 | Ventanilla de código | estilos | Retos | tokens | MVP | 7 columnas | CSS | — |
| ART-U11 | Marco de lámina | estilos | Retos, el plan del Jefe | tokens | MVP | 5 columnas | CSS | — |
| ART-U12 | Iconos (§2.4) | 2D SVG | Todo | `currentColor` | MVP | 20 y 24 | sprite `<symbol>` | ≤ 15 KB todo el juego |
| ART-U13 | Pestillos de la cámara (15, con concepto grabado) | 2D SVG gen. | Portada (progreso global), cámara final | tokens | MVP | 18×60 cada uno | SVG en línea | ≤ 4 KB |
| ART-U14 | Llavero: 4 tallas (en bruto, tallada con 1 a 3 dientes, pulida, consolidada) × 3 óxidos (leve, medio, fuerte), más la marca «estuvo pulida» (canon K66) | 2D SVG | Llavero, plano, Cuaderno | tokens (óxido = herrumbre decorativa con textura granulada; siempre con texto) | Alfa (el llavero llega en H2) | 32×48 | `<symbol>` por talla, capas de óxido y marca | ≤ 3 KB |
| ART-U15 | Disco de parada con anillo de segmentos (también el estado «Sin servicio todavía»: contorno discontinuo y tablilla colgada con una raya, canon K109; y el estado «Convalidada»: disco sin rellenar con el sello IC71 al lado [usuario FP13, regla 4]) | 2D SVG gen. | Plano de la Línea 1 | tokens | MVP | 40×40 | SVG en línea | ≤ 1 KB |
| ART-U16 | Plano esquemático de la Línea 1 (con `<a>` real por parada) | 2D SVG | Selector de distrito | tokens | MVP | 1200×700 | SVG en línea | ≤ 18 KB |
| ART-U17 | Superposición de luz de sodio de la apertura | CSS (degradado radial) | Apertura | noche: sodio; día: cálida suave | MVP | pantalla completa | CSS | — |
| ART-U18 | Ornamento fileteado (esquinas, volutas) | 2D SVG | Solo portada, estuche de insignias, marco de la apertura | tokens | 1.0 | 96×96 por esquina | SVG | ≤ 6 KB |

### 2.4 Iconos: juego completo

Estilo «grabado en latón» (dirección creativa §4.6): rejilla de 24, trazo 1,75, terminaciones
rectas, uniones redondeadas, rayado interior de dos líneas para sugerir relleno, `currentColor`.
Tamaños 20 y 24. Todos van en un único `iconos.svg` con `<symbol>`. Ocho ya están dibujados en la
prueba (marcados ✓ en la columna «Prueba»).

| Id | Nombre de archivo | Dibujo | Dónde se usa | Prior. | Prueba |
|---|---|---|---|---|---|
| IC01 | `llave-patentada` | Llave con ojo rayado y dos dientes | Dueño (láminas), llavero | MVP | ✓ |
| IC02 | `pase-visita` | Ojo | `&` | MVP | ✓ |
| IC03 | `pase-obra` | Llave inglesa | `&mut` | MVP | ✓ |
| IC04 | `gancho-vacio` | Barra con gancho sin llave | Movido | MVP | ✓ |
| IC05 | `taquilla` | Puerta de taquilla con número | Montículo | MVP | |
| IC06 | `taquilla-abierta` | Taquilla abierta vacía | Liberado (*drop*) | MVP | |
| IC07 | `fotocopia` | Dos hojas desplazadas | `Copy` | MVP | |
| IC08 | `taquilla-gemela` | Dos taquillas y un relojito, sin llave («encargar una taquilla gemela», canon K84) | `clone()` | MVP | |
| IC09 | `sello` | Sello de goma | Sellos «Movido», «Conforme», «Simplificado» | MVP | |
| IC10 | `maletin` | Maletín | Ejecutable, botín | MVP | |
| IC11 | `sobre` | Sobre cerrado | `Option` (apartado) | 1.0 | |
| IC12 | `telegrama` | Tira de telegrama | `Result`, información | 1.0 | |
| IC13 | `dial` | Dial con cuatro marcas | Selector de respuesta | MVP | ✓ |
| IC14 | `rueda` | Rueda de combinación con muesca | Progreso de caja | MVP | |
| IC15 | `pestillo` | Pestillo con pasador | Progreso global | MVP | |
| IC16 | `manivela` | Rueda de tres radios | «Girar la manivela» (apertura) y «Paso adelante» (lámina); canon K55 | MVP | ✓ |
| IC17 | `paso-atras` | Flecha corta a la izquierda sobre trinquete | Lámina | MVP | |
| IC18 | `paso-adelante` | Flecha corta a la derecha sobre trinquete | Lámina | MVP | |
| IC19 | `hasta-el-final` | Doble flecha con tope | Lámina | MVP | |
| IC20 | `al-principio` | Doble flecha con tope a la izquierda | Lámina | MVP | |
| IC21 | `reproducir` / `pausar` | Triángulo / dos barras | Lámina que avanza sola (ajuste «Láminas: Avanzan solas») | 1.0 | |
| IC22 | `ver-como-tabla` | Rejilla de 3×3 | Lámina accesible | MVP | |
| IC23 | `estetoscopio` | Estetoscopio | Pista 1 | MVP | |
| IC24 | `rayos-x` | Placa de rayos X | Pista 2 (canon K02: sin la alternativa de la linterna, que es solo de la inspectora) | MVP | |
| IC25 | `chuleta` | Papel doblado | Pista 3 (canon K02) | MVP | |
| IC26 | `silenciador` | Silenciador | Silenciador: si la combinación falla, no se enciende piloto (canon K30) | MVP | |
| IC27 | `lupa` | Lupa | Ver el mensaje original de `rustc` | MVP | |
| IC28 | `libro` | Libro abierto | Enlace al Libro | MVP | |
| IC29 | `enlace-externo` | Cuadro con flecha saliente | Playground, Libro en otra pestaña | MVP | |
| IC30 | `compilar` | Engranaje con pluma | «Compilar y probar» (escritorio) | 1.0 | |
| IC31 | `ensayo` | Maqueta con bandera | Pruebas (`#[test]`) | 1.0 | |
| IC32 | `campana` | Campana | Alarma | MVP | |
| IC33 | `piloto` | Lámpara | Estado | MVP | |
| IC34 | `monedas` | Pila de monedas | Botín (HUD) | MVP | |
| IC35 | `insignia` | Insignia de solapa | Insignias | MVP | |
| IC36 | `llavero` | Aro con tres llaves | Llavero | MVP | |
| IC37 | `cuaderno` | Cuaderno con goma | Cuaderno | MVP | |
| IC38 | `plano` | Plano plegado | Plano de Herrumbre | MVP | |
| IC39 | `tranvia` | Tranvía de frente | Viajar a otra parada | MVP | |
| IC40 | `ciudad` | Tejados | Vista «Ciudad» | 1.0 | |
| IC41 | `portada` | Casa con dial en la puerta | Volver a la portada | MVP | |
| IC42 | `ajustes` | Engranaje | Ajustes | MVP | |
| IC43 | `luna` | Luna creciente | Modo noche | MVP | ✓ |
| IC44 | `sol` | Sol | Modo día | MVP | ✓ |
| IC45 | `como-el-sistema` | Mitad luna, mitad sol | Modo de color «Como el sistema» (canon K54) | MVP | |
| IC46 | `altavoz` / `altavoz-silencio` | Altavoz con ondas / tachado | Sonido | MVP | |
| IC47 | `nota-musical` | Corchea | Música | MVP | |
| IC48 | `subtitulos` | Rectángulo con dos líneas | Subtítulos de sonido | MVP | |
| IC49 | `texto` | «Aa» dibujado (no texto) | Tamaño del texto | MVP | |
| IC50 | `movimiento` | Tres ondas | Animaciones | MVP | |
| IC51 | `contraste` | Círculo mitad lleno | Contraste alto | MVP | |
| IC52 | `daltonismo` | Ojo con tres franjas | Colores para daltonismo | MVP | |
| IC53 | `atras` | Flecha a la izquierda | Volver | MVP | |
| IC54 | `cerrar` | Aspa | Cerrar diálogo | MVP | |
| IC55 | `ayuda` | Interrogación en círculo | Ayuda | MVP | |
| IC56 | `informacion` | «i» en cuadrado redondeado | Semántico: información | MVP | |
| IC57 | `aviso` | «!» en triángulo | Semántico: aviso | MVP | |
| IC58 | `exito` | ✓ en círculo | Semántico: éxito | MVP | |
| IC59 | `error` | ✕ en octógono | Semántico: error | MVP | |
| IC60 | `candado-cerrado` / `candado-abierto` | Candado | Parada bloqueada / abierta | MVP | |
| IC61 | `reiniciar` | Flecha circular | «Volver a intentarlo» (solo en la última rueda de una caja) | MVP | |
| IC62 | `exportar` / `importar` | Caja con flecha que sale / entra | Tus datos | MVP | |
| IC63 | `borrar` | Papelera de oficina | «Borrar mi progreso» | MVP | |
| IC64 | `copiar` | Dos hojas | Copiar código | 1.0 | |
| IC65 | `teclado` | Teclado | Atajos | 1.0 | |
| IC66 | `pantalla-completa` | Cuatro esquinas | Pantalla completa | 1.0 | |
| IC67 | `descargar` | Flecha a una bandeja | Web: «Instalar la versión de escritorio» | MVP | |
| IC68 | `taller` | Banco de trabajo | Taller (escritorio) | 1.0 | |
| IC69 | `ferro` | Silueta del cangrejo | Ayudas de Ferro | 1.0 | |
| IC70 | `oxido` | Llave con manchas | Llave que pide repaso | 1.0 | |
| IC71 | `sello-convalidada` | Sello redondo de latón con borde de cuentas y una ✓ grabada en el centro; se distingue de `exito` (IC58) por la forma, no solo por el color | Plano (P05) y ficha de distrito (P06): parada «Convalidada» con la prueba de acceso, junto al disco sin rellenar [usuario FP13, regla 4] | Alfa | |

Falta un icono para «Según la hora», el cuarto valor del modo de color (canon K54): se propone un
reloj de estación con media luna y medio sol.

### 2.5 Láminas didácticas (D)

Todas se generan con código a partir de la `Disposicion` que calcula el crate `memoria`
(arquitectura §4.8). No hay archivos de imagen: son componentes Svelte que dibujan SVG con los
tokens de memoria (`--mem-dueno`, `--mem-compartido`, `--mem-mutable`, `--mem-movido`). Lo que sí se
dibuja a mano en Inkscape son las **piezas** (la llave, el pase, el sello), que se guardan como
`<symbol>` en `laminas.svg`.

| Id | Recurso | Tipo | Dónde | Día/noche | Prior. | Peso obj. |
|---|---|---|---|---|---|---|
| ART-D01 | Bandeja y casilleros por tipo (sellado, con tapa, tapado) | 2D SVG gen. | p01–p05 | tokens | MVP | código |
| ART-D02 | Consigna: taquillas ocupada, vacía, vaciándose | 2D SVG gen. | p05, p06, p10 | tokens | Alfa | código |
| ART-D03 | Llave patentada con chapa (dirección, ocupado, capacidad) | 2D SVG (pieza) | p05+ | tokens | Alfa | ≤ 1,5 KB |
| ART-D04 | Pase de visita y pase de obra | 2D SVG (pieza) | p06+ | tokens | Alfa | ≤ 2 KB |
| ART-D05 | Sellos «Movido», «Conforme», «Simplificado» | 2D SVG (pieza, texto real) | Todo | tokens | MVP | ≤ 2 KB |
| ART-D06 | Cintas de tiempo e hilos de latón | 2D SVG gen. | p06, p13 | tokens | Alfa (cintas); 1.0 (hilos) | código |
| ART-D07 | Selector rotativo y rampas clasificadoras | 2D SVG gen. | p08 | tokens | 1.0 | código |
| ART-D08 | Apartado de correos y telegrama | 2D SVG (pieza) | p08, p11 | tokens | 1.0 | ≤ 3 KB |
| ART-D09 | Cinta de teletipo UTF-8 | 2D SVG gen. | p06b, p10 | tokens | Alfa | código |
| ART-D10 | Estante extensible (mudanza animada) | 2D SVG gen. | p10 | tokens | 1.0 | código |
| ART-D11 | Guardarropa con resguardos | 2D SVG gen. | p10 | tokens | 1.0 | código |
| ART-D12 | Insignias de gremio y molde ajustable | 2D SVG (pieza) | p12 | tokens | 1.0 | ≤ 3 KB |
| ART-D13 | Cinta transportadora y navaja con bolsillo | 2D SVG gen. | p15 | tokens | 1.0 | código |
| ART-D14 | Organigrama del Ayuntamiento | 2D SVG gen. | p09 | tokens | 1.0 | código |
| ART-D15 | Maqueta de ensayos (verde, rojo) | 2D SVG | p14 | tokens | 1.0 | ≤ 3 KB |
| ART-D16 | Máquina del Escribano (capítulo 0: hoja, máquina, pantalla) | 2D SVG + piezas | p00 | tokens | MVP | ≤ 6 KB |
| ART-D17 | Cono de linterna de la inspectora (sobre la línea del pánico) | 2D SVG | Pánicos | tokens | MVP | ≤ 1 KB |

### 2.6 Personajes (P)

Retratos en SVG con capas con nombre `<g id="luz">` y `<g id="sombra">` (dirección creativa §7.4)
para teñir la luz por modo: de noche, el lado iluminado es ámbar de farola; de día, luz fría de
ventana. Contorno de 2,5 px a 1x. Grano de papel con la textura X03 en `mix-blend-mode: multiply`.

| Id | Personaje | Piezas | Dónde | Día/noche | Prior. | Tamaño obj. | Formato | Peso obj. |
|---|---|---|---|---|---|---|---|---|
| ART-P01 | El Jefe | Busto × 6 expresiones; cuerpo entero (giro final) | El plan del Jefe, giro | tokens por capa | MVP | 200×240 (busto); 360×720 | SVG por expresión, cargado por parada | ≤ 14 KB por expresión |
| ART-P02 | Reme | Busto × 6 | Diálogos | tokens | MVP | 200×240 | SVG | ≤ 14 KB |
| ART-P03 | El Tuerto y su carrito | Busto × 6 + carrito | Pistas | tokens | MVP | 200×240 | SVG | ≤ 16 KB |
| ART-P04 | El Escribano | Busto en el ventanuco: leyendo, aprobando, rechazando | Ficha | tokens | MVP | 120×120 | SVG | ≤ 10 KB |
| ART-P05 | El Palanca | 6 | Desastres | tokens | MVP (2 expresiones; canon K77); 6 en la 1.0 | 200×240 | SVG | ≤ 14 KB |
| ART-P06 | Inspectora Montero | 6 + cono de linterna | Pánicos | tokens | MVP (2 expresiones; canon K77); 6 en la 1.0 | 200×240 | SVG | ≤ 14 KB |
| ART-P07 | Jugador | 3 siluetas, pañuelo de color (4 lisos al empezar: latón, granate, azul telégrafo y cardenillo; los demás por rango o en el mercado, canon K12) | Diálogos, epílogo | tokens (pañuelo = variable CSS) | MVP | 200×240 | SVG | ≤ 8 KB |
| ART-P08 | Ferro (cangrejo de cuerda) | Sprites: andar de lado 8, señalar 4, celebrar 6 | Señalar en láminas | 2 renders | MVP | 96×72 | Hoja AVIF + WebP con alfa (6×3 fotogramas a 2x = 1152×432) | ≤ 40 KB por modo |

### 2.7 Insignias (I)

| Id | Recurso | Tipo | Dónde | Día/noche | Prior. | Tamaño obj. | Formato | Peso obj. |
|---|---|---|---|---|---|---|---|---|
| ART-I01 | Insignia esmaltada (*cloisonné*): plantilla con 4 metales (hierro, latón, plata, pan de oro), cada uno con su **marca en el aro** (liso, un filete, moleteado, doble filete con estrella; canon K104), 3 formas (escudo, círculo, rombo) y los estados bloqueada (hueco con silueta), secreta, con progreso y conseguida | 2D SVG | Estuche, avisos | tokens (metal = clase) | MVP: 12; alfa: 40; 1.0: 118 (canon K47 y d.11) | 64×64 en el estuche, 96×96 en el aviso | Un SVG por insignia con el dibujo central; el marco, el metal y la marca los pone el componente | ≤ 3 KB por insignia |
| ART-I02 | Estuche de terciopelo (fondo del estuche) | 3D render | Pantalla de insignias | 2 renders | 1.0 | 1200×420 | AVIF + WebP | ≤ 60 KB |

El catálogo nominal es el de `sistemas-de-juego.md` §6: 118 insignias con su metal y su forma
(canon d.11 y K78). Hacen falta **118 dibujos centrales** para la 1.0, de ≤ 3 KB cada uno (canon
K47); la dirección creativa §9.4 tiene ejemplos. El jugador ve el metal, nunca un porcentaje de
jugadores (canon K112).

### 2.8 Objetos y escenas 3D (T)

| Id | Recurso | Tipo | Dónde | Día/noche | Prior. | Tamaño obj. | Formato final | Peso obj. |
|---|---|---|---|---|---|---|---|---|
| ART-T01 | Puerta de la cámara del Banco Central, 15 pestillos en capas | 3D capas (Cycles) | Portada, cámara final | 2 renders | MVP | 1440×900 (portada, a sangre) | AVIF 10 bits + WebP; pestillos como capas sueltas con alfa | ≤ 110 KB (2x) + ≤ 25 KB pestillos |
| ART-T02 | **Caja fuerte** frontal sin dial (capa de interfaz) | 3D render (EEVEE) | Retos, apertura | 2 renders | MVP | 480×600 | AVIF + WebP con alfa | ≤ 25 KB (2x) [medido: 19 KB] |
| ART-T03 | Hucha, caja de distrito y cámara de banco (frontales sin dial) | 3D render | Retos | 2 renders | MVP (la hucha, que ya sale en el prólogo); alfa (caja de distrito); 1.0 (cámara de banco) (canon K127) | 360×450 (hucha), 480×600, 560×700 | AVIF + WebP con alfa | ≤ 30 KB cada una |
| ART-T04 | Cerradura de cristal en corte: fondo, cerca, pestillos (ruedas en SVG) | 3D capas | Reto (ruedas), apertura (cerca y pestillos) | 2 renders | MVP | 360×360 | AVIF + WebP con alfa por capa | ≤ 60 KB el juego de capas |
| ART-T05 | Fondos del plan del Jefe (ids `F`) | ver §2.9 | | | | | | |
| ART-T06 | Ciudad de Herrumbre en axonometría + capa de ventanas encendidas + polígonos de ventanas por parada | 3D render (Cycles) + JSON | Vista «Ciudad» del plano | 2 renders | 1.0 | 1600×1000 | AVIF 10 bits; polígonos en `ventanas.json` (proyectados por script) | ≤ 250 KB (2x) + ≤ 15 KB JSON |
| ART-T07 | Estuche de terciopelo | 3D render | = ART-I02 | | | | | |
| ART-T08 | Kit modular de ciudad (fachadas, farolas, tranvía, grúa, casetas) | `.blend` | Fuente de ART-T05 y ART-T06 | — | 1.0 | — | `.blend` en Git LFS | — |
| ART-T09 | Modelo de Ferro con esqueleto | `.blend` | Fuente de ART-P08 | — | MVP | — | `.blend` | — |
| ART-T10 | Taller interactivo (cerradura de cristal en tiempo real) | glTF | Opcional | tokens leídos con `getComputedStyle` | Exp. | — | `.glb` con Draco o meshopt (`gltf-transform`) | ≤ 1,5 MB (arquitectura §4.11) |
| ART-T11 | Interior de la cámara final: el taller de Ferrán (giro) | 3D render (Cycles) | Giro final | noche | 1.0 | 1440×900 | AVIF 10 bits | ≤ 110 KB |
| ART-T12 | Objetos de botín y recompensa (lingotes, lupa de tasador, martillo de subastas, carné de la banda) | 3D render | Fichas de resumen | neutro (luz de vitrina) | 1.0 | 160×160 | AVIF + WebP con alfa | ≤ 8 KB cada uno |

### 2.9 Fondos del plan del Jefe por parada (F)

Se ven **desenfocados al 30 %** detrás del plan del Jefe (dirección creativa §4.3.3), así que no
necesitan 2x: se sirven a 1280×720 y el navegador los escala. Dos capas para el paralaje suave
(fondo opaco y primer plano con alfa). Profundidad de campo de miniatura en la cámara, no en CSS
(el desenfoque de CSS sobre una imagen grande es caro en móviles).

| Id | Lugar | Elementos de escena | Luz de noche | Luz de día | Prior. | Peso obj. (2 capas, un modo) |
|---|---|---|---|---|---|---|
| F00 | Estación del Norte | Marquesina, consigna, reloj de andén, vapor | Farolas de sodio, lluvia | Luz gris de estación | MVP | ≤ 70 KB |
| F01 | Barrio de los Casilleros | Oficina de apartados, casilleros con etiqueta | Ventana de la oficina | Sol nublado | MVP | ≤ 70 KB |
| F02 | Mercado de Pesos y Medidas | Puestos cerrados, básculas, toldos | Bombillas de feria | Mañana de mercado | MVP (canon K77) | ≤ 70 KB |
| F03 | Calle de los Oficios | Relojería La Puntual, sastrería, cerrajería | Escaparates | Mediodía | Alfa | ≤ 70 KB |
| F04 | Cocheras del Tranvía | Agujas, vía circular, tranvías | Arcos eléctricos azules + sodio | Lucernario | Alfa | ≤ 70 KB |
| F05 | El Puerto | Consigna del muelle, grúas, niebla | Farolas, faro | Niebla blanca | Alfa (canon K77) | ≤ 70 KB |
| F06a | Archivo Municipal: sala «Ventanillas de consulta» | Ventanillas, ficheros | Lámparas verdes de mesa | Ventanales | Alfa | ≤ 70 KB |
| F06b | Archivo Municipal: «Sala de recortes» (canon K10) | Mesas de recortes de prensa, tijeras, teletipo | Lámparas | Ventanales | Alfa | ≤ 70 KB |
| F07 | La Jefatura | Sala de fichas, máquinas de escribir | Flexos | Persianas | 1.0 | ≤ 70 KB |
| F08 | Casino Oriente | Ruleta, lámparas de araña | Lámparas cálidas | Cerrado de día, persianas | 1.0 | ≤ 70 KB |
| F09 | El Ayuntamiento | Escalera monumental, ventanillas | Apliques | Cúpula | 1.0 | ≤ 70 KB |
| F10 | Gran Hotel Continental | Recepción, ascensor de reja, guardarropa | Arañas | Mañana | 1.0 | ≤ 70 KB |
| F11 | Correos y Telégrafos | Tubos neumáticos, clasificadoras | Lámparas industriales | Lucernario | 1.0 | ≤ 70 KB |
| F12 | Barrio de los Gremios | Fragua, insignias en las puertas | Fuego de fragua | Patio | 1.0 | ≤ 70 KB |
| F13 | La Torre del Reloj | Engranajes, esfera retroiluminada | Esfera encendida | Contraluz | 1.0 | ≤ 70 KB |
| F14 | La Maqueta | Almacén, maqueta del Banco a escala | Flexo sobre la maqueta | Claraboya | 1.0 | ≤ 70 KB |
| F15 | La Conservera del Muelle | Cintas, latas, vapor | Fluorescentes verdosos | Naves abiertas | 1.0 | ≤ 70 KB |
| Fbanco | Banco Central (vestíbulo) | Mármol, ventanillas, cámara al fondo | Luz de emergencia | Lucernario | 1.0 | ≤ 70 KB |
| Fepi | Epílogo: la nueva cámara de la ciudad | Tu cerradura instalada | Amanecer | — | 1.0 | ≤ 70 KB |

El MVP, paradas 0 a 2 [usuario U03], pide F00, F01 y F02 (más ART-T01, ART-T02, ART-T04 y ART-T09); F05
pasa a la alfa con el resto de las paradas 3 a 6 (canon K77 y c.2).

### 2.10 Secuencias (S)

| Id | Recurso | Fotogramas | Dónde | Día/noche | Prior. | Tamaño obj. | Formato final | Peso obj. (2x, un modo) |
|---|---|---|---|---|---|---|---|---|
| ART-S01 | Apertura de la caja fuerte | 24 a 30 fps; la corta, secuencia propia (ART-S01b del plan maestro, 5.12.1); mientras, 1 a 5 | Caja del distrito (completa) y cajas normales (corta) | 2 renders | MVP | 480×600 | Una imagen por fotograma, AVIF + WebP con alfa | ≤ 500 KB en AVIF [medido en S6: 458 KB de noche y 456 de día] |
| ART-S02 | Apertura de la hucha | 16 | Cajas pequeñas | 2 renders | 1.0 | 360×450 | Igual | ≤ 220 KB |
| ART-S03 | Apertura de la cámara de banco | 24 | Caja de distrito avanzada | 2 renders | 1.0 | 560×700 | Igual | ≤ 650 KB |
| ART-S04 | Cámara final: 15 pestillos + puerta redonda | 36 | Banco Central | noche | 1.0 | 1440×900 (escena) | Igual | ≤ 1,4 MB (solo una vez en el juego) |
| ART-S05 | Ferro: andar, señalar, celebrar | 18 | Láminas | 2 renders | MVP | 96×72 | Hoja de sprites (pequeña: 0,5 Mpx) | ≤ 40 KB |
| ART-S06 | Brillo de la insignia (un destello) | 8 | Aviso de insignia | neutro | 1.0 | 96×96 | Hoja de sprites o CSS | ≤ 12 KB |

### 2.11 Texturas (X)

| Id | Textura | Dónde | Intensidad máx. | Técnica | Peso obj. |
|---|---|---|---|---|---|
| X01 | Micrograno de esmalte | Fondos y paneles | 3 % | Tesela de 256 px, PNG en escala de grises 8 bits (se tiñe con `mix-blend-mode`) o `feTurbulence` | ≤ 12 KB |
| X02 | Latón cepillado | Botones, placas, dial | 6 % | Bandas anisótropas en SVG (`<pattern>`) | ≤ 2 KB |
| X03 | Papel | Fichas, telegramas, etiquetas, retratos | 4 % | Tesela de 256 px | ≤ 12 KB |
| X04 | Pan de oro craquelado | Filetes y logo | decorativa | Dentro del SVG del ornamento | incluido |

Todas se desactivan con «Contraste alto» y ninguna toca el código (dirección creativa §4.8).

### 2.12 Audio (resumen; detalle en §5)

| Grupo | Ids | Cantidad | Formato final | Peso obj. |
|---|---|---|---|---|
| Efectos de interfaz y cerradura | SFX01–SFX24 (+ variaciones) | ≈ 24 eventos, ≈ 55 archivos de origen | Dos *sprites* de audio: `interfaz` y `apertura`, Opus/WebM + AAC | ≤ 60 KB cada *sprite* |
| Ambientes por lugar | AMB-portada, AMB-p00 … AMB-p15, AMB-banco | 18 bucles + sueltos aleatorios | Opus/WebM 48 kbps estéreo + AAC 64 kbps | ≤ 250 KB cada uno |
| Música por lugar | MUS-portada, MUS-p00 … MUS-banco, MUS-giro | 19 piezas × 3 capas en bucle + remate de apertura | Opus/WebM 48–64 kbps + AAC | ≤ 900 KB por lugar |
| Sonda de formato | `sonda.webm` | 1 | Opus/WebM, 20 ms de silencio | ≤ 0,5 KB |

### 2.13 Recuento y peso total estimado

| Bloque | Archivos publicados (aprox.) | Peso si se visita todo, un modo |
|---|---|---|
| Identidad, interfaz, iconos, láminas, retratos, insignias (SVG) | ≈ 260, con los 118 dibujos de insignias (antes ≈ 180, con 40; canon K47) | ≈ 0,8 MB [cálculo] |
| Renders fijos (ART-T, F, ART-I02) | ≈ 70 × 2 formatos × 2 modos | ≈ 2,3 MB |
| Secuencias (ART-S) | 4 cajas × 24–36 fotogramas × 2 formatos × 2 escalas × 2 modos ≈ 820 | ≈ 2,9 MB |
| Audio | ≈ 120 (Opus y AAC) | ≈ 21 MB |
| **Total** | **≈ 1600** | **≈ 27 MB** (sin la interfaz ni el WASM) |

El audio es el 80 % del peso. Por eso el audio se carga después del arte, solo si el sonido está
activado y nunca en la primera pantalla (§6).

---

## 3. Pipeline 3D con Blender 5.2

### 3.1 El flujo completo

```mermaid
flowchart LR
  subgraph FUENTES["arte/ (en Git normal; LFS solo si hace falta)"]
    B[".blend por recurso<br/>+ biblioteca de materiales"]
    R["recetas/*.toml<br/>qué renderizar"]
    PY["scripts/herrumbre/*.py<br/>materiales, luces, cámaras"]
  end
  B --> L
  R --> L
  PY --> L
  L["cargo xtask arte render<br/>blender -b ... --python render_lote.py"] --> M["maestros PNG 16 bits / EXR<br/>arte/.maestros/ (no se versiona)"]
  L --> A["anclajes.json<br/>(centro del dial, ventanas)"]
  M --> C["cargo xtask arte convertir<br/>ffmpeg (AVIF 10 bits) + Pillow (WebP, alfa)"]
  C --> W["app/static/arte/<br/>nombre.HASH.avif / .webp"]
  A --> W
  W --> MF["arte/manifiesto.json<br/>(sin caché)"]
  W --> P["cargo xtask presupuesto<br/>falla si algo se pasa"]
  W --> CR["cargo xtask creditos<br/>falla si algo no tiene licencia"]
```

Los renders **se hacen en el equipo del usuario**, no en CI: los ejecutores gratuitos de GitHub no
tienen GPU y EEVEE la necesita. Lo que se versiona es la fuente (`.blend`, scripts, recetas) y la
salida para la web (pequeña). Los maestros se regeneran.

### 3.2 Estructura de carpetas

```text
arte/
├─ CREDITOS.toml                     # §7
├─ blender/                          # Git normal: los .blend pesan 105 y 323 KB [S6]; LFS si uno pasa de unos 5 MB
│  ├─ biblioteca/
│  │  ├─ materiales_herrumbre.blend  # esmalte, latón, pan de oro, marfil, tinta, granate, nogal, cristal, hierro oxidado
│  │  ├─ luces_herrumbre.blend       # colecciones luz_noche, luz_dia, luz_apertura + mundo con HDRI
│  │  └─ camaras_herrumbre.blend     # cam_heroe, cam_frontal, cam_axonometrica, cam_plan, cam_sprite
│  ├─ cajas/       hucha.blend  caja_fuerte.blend  camara_banco.blend  camara_final.blend
│  ├─ cerradura/   cerradura_cristal.blend
│  ├─ personajes/  ferro.blend
│  ├─ escenarios/  p00_estacion.blend … p15_conservera.blend  banco.blend  epilogo.blend
│  ├─ ciudad/      kit_ciudad.blend  ciudad.blend
│  └─ objetos/     botin.blend  estuche.blend
├─ recetas/        caja-fuerte.toml  p05-puerto.toml  ciudad.toml …
├─ scripts/
│  ├─ herrumbre/   __init__.py tokens.py materiales.py luces.py camaras.py contorno.py anclajes.py
│  ├─ render_lote.py                 # lee una receta y renderiza
│  ├─ convertir.py                   # maestros → AVIF/WebP 1x/2x + hojas
│  └─ medir_color.py                 # parches de control (§3.8)
├─ svg/            fuentes de Inkscape (§4)
├─ audio/          proyectos y WAV maestros (Git LFS) (§5)
└─ .maestros/      salida de Blender (ignorada por Git)
```

Los tokens se leen del mismo `tokens.toml` que genera el CSS (dirección creativa §4.10), con
`tomllib` (incluido en el Python de Blender). Así un cambio de hex en los tokens llega a la
interfaz y a los materiales a la vez.

### 3.3 Colecciones y nombres dentro de cada `.blend`

Probadas en `caja_fuerte_generada.blend`:

| Colección | Contenido | Por qué existe |
|---|---|---|
| `caja` | Todo lo que forma la caja y lleva contorno | Es la fuente del Line Art |
| `caja/puerta` | Piezas que cuelgan del vacío `pivote_bisagra` | Animar la apertura girando un solo objeto |
| `caja/puerta/dial` | Anillo, esfera, pomo, índice | `--sin-dial` la oculta para la capa de interfaz |
| `caja/interior` | Baldas, lingotes, cajón, `luz_dentro` | Solo se ve al abrir |
| `detalle_sin_contorno` | Remaches, marcas del dial, números, letras de la placa, bocallave | El Line Art los convertiría en manchas de tinta |
| `escenario` | Peana de nogal, fondo curvo | Se oculta en las capas transparentes |
| `luz_noche`, `luz_dia` | Montajes de luz | Se activa uno por guion, excluyendo la colección del otro (`LayerCollection.exclude`): lo enlazado no se puede modificar con `hide_render` [verificado en S6] |
| `camaras` | Una cámara por tipo de recurso | La receta elige la cámara |
| `contorno` | Objeto Grease Pencil con el modificador Line Art | Se desactiva con `--sin-contorno` |

Nombres de objetos: minúsculas, sin tildes, con guion bajo (`dial_esfera`, `pivote_bisagra`,
`manivela_radio_0`). Nombres de materiales: los de la biblioteca (`esmalte_verde`,
`laton_cepillado`...). Un objeto que se anima tiene su vacío de pivote con el sufijo `pivote_`.

### 3.4 Biblioteca de materiales «vitrina esmaltada»

Valores de la prueba (Principled BSDF; color en sRGB, convertido a lineal en el script):

| Material | Color base | Metálico | Rugosidad | Barniz (*coat*) | Notas |
|---|---|---|---|---|---|
| `esmalte_verde` | `#16332C` (token `esmalte`) | 0 | 0,32 | 1,0, rugosidad 0,04 | «Piel de naranja»: ruido de escala 180 → relieve de 0,012 **solo en la normal del barniz** |
| `esmalte_interior` | `#0C1F1A` | 0 | 0,60 | 0,2 | Interior de la caja |
| `laton_cepillado` | `#E2BC5E` (token `laton` / `placa`) | 1 | 0,30 | — | Placas, anillo del dial, bisagras |
| `laton_pulido` | `#E2BC5E` | 1 | 0,14 | — | Pomo, remates, pestillos |
| `pan_de_oro` | `#C9A23F` (decorativo) | 1 | 0,24 | — | Filetes (curvas con tubo de 1,3–3,2 mm) |
| `marfil_esfera` | `#F1E8CF` (token `marfil-esfera`) | 0 | 0,38 | 0,6 | Esfera del dial |
| `tinta` | `#16332C` (token `tinta-esfera`) | 0 | 0,55 | — | Marcas, números, letras grabadas. El contorno sí es `#13281F` [S6] |
| `granate_esmalte` | `#7A1F2B` (token `granate` de noche) | 0 | 0,30 | 1,0 | Índice del dial, sellos |
| `nogal` | rampa `#21140D` → `#34211A` sobre textura de onda (escala 4, distorsión 14, detalle 6) | 0 | 0,42 | 0,35 | Con distorsión baja parece una cebra [medido] |
| `fondo_curvo` | noche `#143830`, día `#7FA493` | 0 | 0,55 / 0,80 | — | Calibrado midiendo (§3.8) |
| `suelo` | noche `#173A31`, día `#6F9483` | 0 | 0,22 / 0,70 | — | De noche refleja: «esmalte mojado» |

Pendientes para la biblioteca: `cristal` (cerradura en corte: transmisión 1, rugosidad 0,05; en
EEVEE necesita `surface_render_method = "BLENDED"` o trazado de rayos), `hierro_oxidado` (solo
para lo del Palanca y las llaves oxidadas), `terciopelo` (estuche: *sheen*).

### 3.5 Iluminación de noche y de día

Valores finales de la prueba (W = vatios de Blender; temperatura con `use_temperature`):

| Montaje | Luz | Tipo | Temperatura | Potencia | Tamaño | Especular | Papel |
|---|---|---|---|---|---|---|---|
| Noche | `farola_sodio` | Foco 38°, borde 0,55 | 2300 K | 1900 W | radio 0,25 m | 1,0 | Principal: pega de lleno en la cara de la puerta |
| | `charco_sodio` | Foco 55° | 2100 K | 1400 W | 0,6 m | 1,0 | Charco de luz en el suelo y la pared |
| | `luna_contraluz` | Área (disco) | 7500 K | 900 W | 2,5 m | 1,0 | Separa la silueta del fondo |
| | `ventana_calida` | Área | 2700 K | 140 W | 1,5 m | 0,5 | Relleno cálido lateral |
| | `rebote_luna` | Área | 7500 K | 420 W | 3 m | **0** | Relleno frío frontal: mantiene verde el esmalte |
| | `lavado_fondo` | Área | 6500 K | 110 W | 4 m | **0** | Evita que las esquinas caigan a negro |
| | Mundo | HDRI `studio.exr` (CC0) × `#6E8F7E` | — | fuerza 0,30 | — | — | Solo reflejos y luz ambiente |
| Día | `ventana_taller` | Área | 6500 K | 2200 W | 4 m | 1,0 | Cielo nublado desde la ventana del taller |
| | `rebote_nogal` | Área | 3600 K | 320 W | 3 m | 0,3 | Rebote cálido de la madera |
| | `cenital_suave` | Área | 6500 K | 500 W | 4 m | 1,0 | Relleno desde arriba |
| | Mundo | `studio.exr` × `#E6EFEA` | — | fuerza 0,55 | — | — | |
| Apertura | `luz_dentro` | Área dentro de la caja | Noche, 2200 K; día, 3400 K (S6; se decide al verla en pantalla) | Noche, 0 → 55 W; día, 0 → 45 W | 0,55 m | 1,0 | «Sale luz de sodio» al abrir |

Exposición: héroe +0,25 de noche y −0,35 de día; frontal −0,2 y −0,45.

**Reglas aprendidas en la prueba:**

1. **Los rellenos no pintan brillos** (`specular_factor = 0`). En la vista frontal, una luz de área
   cerca de la cámara se reflejaba entera en el barniz y la puerta salía blanca.
2. **La luz de sodio a 2100 K vuelve oliva el verde.** A 2300 K, con un relleno frío sin brillo,
   el esmalte sigue leyéndose verde botella y los brillos se quedan cálidos.
3. **Nunca negro puro de noche**: las esquinas salían a `#021714`; una luz de lavado de 110 W las
   sube sin matar el charco de luz.
4. **El fondo se calibra midiendo**, no eligiendo el hex del token: con un albedo `#C2D2C8` el
   suelo de día salía a `#F1F5F3`, casi blanco. Con `#6F9483`–`#7FA493` sale celadón (`#BFD0CB` a
   `#E0EBE6`).

### 3.6 Cámaras por tipo de recurso

| Cámara | Tipo | Ajustes de la prueba | Para qué |
|---|---|---|---|
| `cam_heroe` | Perspectiva 50 mm | En (1,95; −4,30; 1,50) mirando a (0; 0; 0,76); `shift_x = −0,13` (el objeto queda a la derecha, deja sitio al menú de la portada) | Portada, imágenes para redes |
| `cam_frontal` | Ortográfica | Escala 1,78 m en vertical; centro x = −0,07 (deja sitio a la puerta abierta) | Capas de interfaz y apertura: el dial SVG se alinea exacto |
| `cam_axonometrica` | Ortográfica, 30° | — | Ciudad y plano ilustrado |
| `cam_plan` (en la prueba, `cam_briefing`) | Perspectiva 35 mm, f/1,4 de profundidad de campo | — | Fondos del plan del Jefe (efecto miniatura) |
| `cam_sprite` | Ortográfica lateral | — | Ferro |

**Anclajes exportados.** El script calcula la posición en píxeles de lo que la interfaz tiene que
superponer, con `bpy_extras.object_utils.world_to_camera_view`, y la guarda junto a los renders:

```python
# scripts/herrumbre/anclajes.py (esquema)
from bpy_extras.object_utils import world_to_camera_view
def anclaje(esc, cam, punto, ancho, alto):
    v = world_to_camera_view(esc, cam, punto)          # (0..1, 0..1, profundidad)
    return round(v.x * ancho, 1), round((1 - v.y) * alto, 1)
# anclajes.json → {"caja-fuerte": {"dial": {"x": 527.2, "y": 478.7, "r": 126.7, "base": [960, 1200]}}}
```

En la prueba, el centro del dial en la capa frontal de 960×1200 cae en (527,2; 478,7) y el radio
del anillo es 126,7 px; a 1x, (263,6; 239,3) y 63,4 px. Con esos números, el dial SVG de
`prueba-2d.html` cae exactamente sobre el hueco del dial del render [medido en la captura].

### 3.7 Contorno (Line Art)

| Ajuste | Valor | Nota |
|---|---|---|
| Objeto | Grease Pencil (`bpy.data.grease_pencils`, tipo `GREASEPENCIL`), capa `lineas` con un fotograma | API de Blender 5.2 [medido] |
| Modificador | `LINEART` (`GreasePencilLineartModifier`), fuente: colección `caja` | Incluye las subcolecciones |
| Bordes | contorno + pliegues a 120°; sin intersecciones ni límites de material | Con biseles suaves no aparecen líneas de más |
| Grosor | `radius = 0,0016` m en el héroe (≈ 2,15 mm por píxel → ≈ 1,5 px a 1000 px de alto); `0,0014` m en la frontal (≈ 1,9 px a 1200 px) | Regla: `radius = grosor_px / 2 × metros_por_píxel` |
| Color | `#13281F`, opacidad 0,9 de noche y 0,8 de día | Material de Grease Pencil propio |
| Excluido | Remaches, marcas del dial, números, letras, bocallave | Colección `detalle_sin_contorno` |

Comparado con y sin contorno (`pruebas/comparar_contorno.jpg`): con contorno se leen mejor el
moleteado del pomo, la placa y las bisagras, y el objeto encaja con los retratos 2D. A 1x el trazo
queda en 0,75–1 px: suficiente; más fino desaparece.

### 3.8 Gestión del color y calibración

- **Vista AgX, aspecto «Medium High Contrast»** en todos los renders. En la prueba, «Standard»
  quemaba el barniz y llevaba el latón a cobre bajo la luz de sodio
  (`pruebas/frontal_it2_comparar.jpg`).
- **El hex del token no se puede «clavar» en un render iluminado**: la placa de latón `#E2BC5E`
  mide `#9E5600` de noche y `#AC8B3E` de día en la capa frontal [medido]. Lo que se calibra son
  **zonas de control**: el fondo (que tiene que parecerse al `esmalte` de la interfaz para que el
  render no se vea como un recorte) y el lado iluminado del esmalte.
- `medir_color.py` (como el que se usó en la prueba con Pillow) mide el color medio de rectángulos
  definidos en la receta y falla si se aleja más de ΔE 6 del objetivo. Objetivos propuestos:

| Zona | Noche | Día |
|---|---|---|
| Fondo, esquina superior izquierda | entre `#0F2621` y `#16332C` | entre `#C9D8D0` y `#D8E4DC` |
| Esmalte, cara lateral en sombra (solo en el héroe) | ≈ `#2A5349` | ≈ `#1C3121` |
| Esmalte, panel de la puerta en la vista frontal (`[445, 415, 470, 425]`): color medido, como vigía [medido en S6] | `#3F5739` | `#3A6C5E` |
| Esfera del dial (marfil) | ≥ 85 % de luminancia de `#F1E8CF` | ≥ 90 % |

- **Profundidad de color**: los maestros salen en PNG de 16 bits. Si alguna vez se exporta a 8 bits
  directamente desde Blender, se deja el tramado (*dither*) de Blender activado (`--bits 8` en el
  script): sin él, los degradados oscuros de noche se escalonan.
- **Bandas al convertir**: el AVIF de 8 bits conserva 29–35 niveles en el degradado del fondo de
  noche; el AVIF de **10 bits** conserva 131, con menos error (0,3/255 frente a 0,68–1,19) y pesa
  menos (19,5 KB frente a 20,8–33,7 KB) [medido]. Por eso los renders opacos se convierten a AVIF
  de 10 bits desde el maestro de 16 bits.

### 3.9 Render por lotes desde la línea de órdenes

Orden base (probada):

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" `
  -b --factory-startup --python-exit-code 1 `
  --python arte\scripts\render_lote.py -- --receta arte\recetas\caja-fuerte.toml --modo noche
```

| Opción | Por qué |
|---|---|
| `-b` | Sin ventana |
| `--factory-startup` | Ignora las preferencias del usuario: el resultado no depende de cómo tenga configurado Blender |
| `--python-exit-code 1` | Si el script falla, Blender devuelve 1. **Sin esta opción, un error de Python termina con código 0** y el lote parece correcto |
| `--` | Todo lo que va después llega al script (`sys.argv`) |
| Con un `.blend`: `-b archivo.blend --python ...` | Abre el archivo antes de ejecutar el script |

Receta de ejemplo (lo que `render_lote.py` leería):

```toml
# arte/recetas/caja-fuerte.toml
blend = "blender/cajas/caja_fuerte.blend"
motor = "eevee"                 # nunca se mezclan motores dentro de una receta
vista = "agx"

[[salida]]
nombre = "comun_caja-fuerte-frontal"
camara = "cam_frontal"
modos = ["noche", "dia"]
resolucion_2x = [960, 1200]
muestras = 64
transparente = true             # la colección `escenario` se excluye sola
ocultar = ["caja/puerta/dial"]
anclajes = ["dial"]
control_color = [{ zona = [445, 415, 470, 425], noche = "#3F5739", dia = "#3A6C5E", tolerancia_de = 6 }]

[[salida]]
nombre = "comun_caja-fuerte_apertura"
camara = "cam_frontal"
modos = ["noche", "dia"]
resolucion_2x = [960, 1200]
muestras = 48
transparente = true
secuencia = { fotogramas = 24, fps = 30, accion = "apertura", curva = [0.5, 0.0, 0.1, 1.0] }
```

Integración con `cargo xtask arte` (arquitectura §3.3):

| Orden | Qué hace |
|---|---|
| `cargo xtask arte render [--receta x] [--modo noche]` | Lanza Blender por receta. Guarda en `arte/.cache/renders.json` el *hash* de (`.blend` + receta + versión de los scripts + versión de Blender) y **salta lo que no ha cambiado** |
| `cargo xtask arte convertir` | Maestros → AVIF/WebP 1x y 2x, nombres con *hash*, `manifiesto.json`. No vuelve a escribir lo que viene de un maestro sin cambios: un render no se repite al byte, y cada vuelta metería unos 4,4 MB en Git [medido en S6] |
| `cargo xtask arte svg` | SVGO + comprobaciones de los SVG (§4.9) |
| `cargo xtask arte audio` | Normaliza, codifica y arma los *sprites* de audio (§5.8) |
| `cargo xtask arte comprobar` | Nombres, pares AVIF/WebP, dimensiones, créditos, presupuesto |

Un Blender por GPU: dos procesos en paralelo en la misma GPU no aceleran EEVEE y pueden quedarse
sin memoria. Los lotes se encadenan.

### 3.10 Nomenclatura de salidas

```text
<ámbito>_<recurso>[-<variante>]_<modo>_<escala>[_<fotograma>].<hash8>.<ext>
```

| Campo | Valores | Ejemplo |
|---|---|---|
| ámbito | `comun`, `p00`…`p15`, `p06a`, `p06b`, `banco`, `ciudad`, `epilogo` | `p05` |
| recurso | kebab-case, ASCII, sin tildes ni ñ | `fondo-capa1`, `caja-fuerte`, `apertura` |
| modo | `noche`, `dia`, `neutro` | `noche` |
| escala | `1x`, `2x` | `2x` |
| fotograma | dos cifras desde 01 | `07` |
| hash8 | primeros 8 caracteres del SHA-256 del contenido (lo añade `convertir`) | `3f9a2c1d` |

Ejemplos: `comun_caja-fuerte-frontal_noche_2x.3f9a2c1d.avif`,
`comun_caja-fuerte-apertura_dia_1x_07.b81e0a44.webp`, `p05_fondo-capa2_noche_1x.0c55e9f1.avif`.
Sin el *hash* en el nombre no se puede servir con caché de un año (§6.3).

### 3.11 Resoluciones 1x y 2x

| Clase | 1x (px CSS) | 2x | Notas |
|---|---|---|---|
| Portada (ART-T01) | 1440×900 | 2880×1800 | La única imagen grande; `fetchpriority="high"` |
| Caja frontal (ART-T02/ART-T03) | 480×600 | 960×1200 | Medido: 9–19 KB en AVIF |
| Apertura (ART-S01) | 480×600 | 960×1200 | 2x solo si `devicePixelRatio ≥ 1,5` y memoria ≥ 4 GB (§3.13) |
| Cerradura de cristal (ART-T04) | 360×360 | 720×720 | Capas |
| Fondos del plan del Jefe (F) | 1280×720 | — | Van desenfocados: no hace falta 2x |
| Ciudad (ART-T06) | 1600×1000 | 3200×2000 | Con zoom; 2x solo al ampliar |
| Botín y recompensas (ART-T12) | 160×160 | 320×320 | |
| Ferro (ART-S05) | 96×72 por fotograma | 192×144 | Hoja de 6×3 |
| Imagen para redes (ART-A03) | 1200×630 | — | JPEG |

Los renders se hacen siempre a 2x y el 1x se obtiene reduciendo con Lanczos (más limpio que
renderizar dos veces y siempre idéntico en composición).

### 3.12 Exportación: formatos, ajustes y pesos medidos

| Caso | Herramienta y ajustes | Por qué |
|---|---|---|
| Opaco (portada, fondos, ciudad) | `ffmpeg -i maestro16.png -c:v libaom-av1 -still-picture 1 -pix_fmt yuv420p10le -crf 30 -cpu-used 4 salida.avif` | 10 bits: sin bandas (§3.8). [medido] |
| Con alfa (capas, apertura) | Pillow con AVIF (probado con 13.0.0; versión mínima sin verificar): `im.save(..., "AVIF", quality=62, speed=4)` (fijos) o `quality=55, speed=4` (secuencias; con `speed=6` la apertura con la curva exacta pesaba 506 y 523 KB [medido en S6]) | Pillow maneja el alfa sin pasos extra; en objetos las bandas no se notan |
| Respaldo | Pillow: `WEBP`, `quality=82, method=6, alpha_quality=90` | Compatible con todo lo que no lea AVIF |
| Iconos de la aplicación | Inkscape: `inkscape icono.svg --export-type=png --export-width=512` | 0,7–0,9 s por exportación [medido] |
| Directo desde Blender | Blender 5.2 escribe AVIF y WebP (`file_format = "AVIF"`) [medido en la API] | No se usa: menos control de calidad y escala; queda como atajo para pruebas |

Pesos medidos en la prueba (`web/medidas.json`; KB = 1024 bytes):

| Recurso | Tamaño | AVIF | WebP | PNG optimizado |
|---|---|---|---|---|
| Héroe noche 2x | 1600×1000 | 34 KB | 52 KB | 774 KB |
| Héroe noche 1x | 800×500 | 14 KB | 19 KB | 228 KB |
| Héroe día 2x | 1600×1000 | 31 KB | 47 KB | 784 KB |
| Héroe día 1x | 800×500 | 12 KB | 18 KB | 219 KB |
| Frontal sin dial, noche 2x (alfa) | 960×1200 | 19 KB | 26 KB | 384 KB |
| Frontal sin dial, noche 1x (alfa) | 480×600 | 9 KB | 12 KB | 108 KB |
| Frontal sin dial, día 2x (alfa) | 960×1200 | 19 KB | 26 KB | 503 KB |
| Frontal sin dial, día 1x (alfa) | 480×600 | 9 KB | 13 KB | 133 KB |
| Héroe noche 2x, AVIF 10 bits (ffmpeg) | 1600×1000 | 19,5 KB | — | — |

AVIF a calidad 62 no muestra diferencias visibles con el PNG a tamaño real
(`pruebas/comparar_png_avif_dial.jpg`).

### 3.13 La apertura: fotogramas, formato y reproducción

**Qué se renderiza.** La puerta gira 105° sobre el vacío de la bisagra con la curva mecánica
(`cubic-bezier(0.5, 0, 0.1, 1)` de la dirección creativa §5.4; en la prueba, una aproximación por
potencias) y la `luz_dentro` sube de 0 a 55 W. 24 fotogramas a 30 fps = 800 ms, que es el tramo de
1300 a 2100 ms de la coreografía. Lo de antes (dial a cero, cerca, pestillos) se hace con SVG y
capas de ART-T04 movidas con `transform`; lo de después (luz cálida, monedas, insignia) con CSS.

```
 0 ms ─────── 400 ─────── 700 ──────────────── 1300 ────────────────── 2100 ───── 2600
 │ dial SVG:     │ cerca        │ pestillos           │ FOTOGRAMAS 01→24     │ monedas,
 │ 3 saltos      │ (ART-T04,    │ (ART-T04, CSS,      │ (canvas) + luz sodio  │ insignia
 │ de trinquete  │ CSS 4 px)    │ 120 ms c/u)         │ (CSS radial)          │ (CSS)
 └ el dial SVG se oculta en el instante en que se pinta el fotograma 01, que ya trae
   el dial 3D en la misma posición (cero arriba)
```

Hoja de contactos de la prueba (`pruebas/apertura_hoja_contactos.jpg`): fotogramas 1, 6, 10, 14, 18
y 24. Tiempo de render: **60 s los 24 fotogramas** a 960×1200 con 48 muestras (2,5 s cada uno)
[medido].

**Comparativa medida** (24 fotogramas, noche, alfa salvo donde se indica):

| Variante | 2x (960×1200) | 1x (480×600) | Alfa en Safari | Control (saltar, sincronizar, ir al final) | Memoria al reproducir |
|---|---|---|---|---|---|
| **Imagen por fotograma, AVIF** | **493 KB** | **226 KB** | Sí | Total | 4,4 MiB por fotograma decodificado a 2x |
| Imagen por fotograma, WebP | 746 KB | 336 KB | Sí | Total | Igual |
| Hoja de sprites AVIF (6×4) | 448 KB | 203 KB | Sí | Total | **105 MiB decodificada a 2x** (27,6 Mpx: por encima del límite de lienzo de 16,7 Mpx que suele citarse para iOS [sin verificar en esta sesión]) |
| Hoja de sprites WebP | 710 KB | 303 KB | Sí | Total | Igual |
| AVIF animada | 157 KB | 73 KB | Sí (16.1+ según caniuse) | **Ninguno**: no se puede pausar, buscar ni saber en qué fotograma va | Baja |
| WebP animada | 625 KB | 262 KB | Sí | Ninguno | Baja |
| Vídeo WebM VP9 con alfa | 187 KB | 79 KB | **No** (Safari pinta el alfa en negro; necesitaría HEVC con alfa, que se codifica con las herramientas de Apple en macOS [sin verificar desde Windows]) | Bueno (`currentTime`) | Baja |
| Vídeo MP4 AV1 sin alfa, sobre esmalte | 131 KB | 55 KB | — | Bueno | Baja; pero el fondo queda «horneado»: no casa con contraste alto ni con el color exacto del CSS |
| Vídeo MP4 H.264 sin alfa, sobre esmalte | 162 KB | 64 KB | — | Bueno | Igual |

**Decodificación medida en Edge 159** (`pruebas/bench-decodificacion.html`, `createImageBitmap`,
i7-13620H): AVIF 2x 156 ms los 24 (mediana 6,3 ms, peor 8,6 ms); WebP 2x 195 ms; AVIF 1x 81 ms;
WebP 1x 64 ms. En un móvil medio hay que suponer de 3 a 5 veces más [sin verificar en móvil].

**Decisión: una imagen por fotograma (AVIF, con WebP de respaldo) pintada en `<canvas>`.**

- Funciona igual en Chromium, Firefox, WebKit y WebView2, con alfa, sin dos codificaciones.
- Da control total: «Saltar la animación» pinta el fotograma 24 al momento; «Reducidas» pinta el 24
  con un fundido de 200 ms; «Mínimas» pinta el 24 sin más; la versión corta es 1 a 5 hasta
  que esté su secuencia propia [usuario rev. 1.7].
- Se sincroniza con el sonido de la bisagra usando el reloj del `AudioContext`.
- El coste (458 KB de noche y 456 de día, a 2x [medido en S6]) es **una vez por tipo de caja y modo**,
  con caché de un año, y se descarga mientras el jugador resuelve la caja. Se mide en AVIF: el respaldo
  WebP pesa 775 y 874 KB a 2x.
- Los 24 se piden a la vez y cada uno se decodifica al llegar; el 01 se pinta una vez en el lienzo
  oculto para calentarlo, y la luz de sodio va en su capa (`will-change: opacity`) [medido en S6].
- **Plan B** si la memoria da problemas en móviles: servir 1x (226 KB, 26 MiB decodificada) o
  decodificar en anillo (6 fotogramas por delante, 26 MiB a 2x).
- **Descartado**: la hoja de sprites a 2x (105 MiB y 27,6 Mpx), la AVIF animada (sin control) y el
  vídeo con alfa (sin alfa en Safari).

Esquema de reproducción:

```ts
// app/src/lib/caja/apertura.ts (esquema; sin «boveda» en el código, canon K73)
export interface Secuencia { fps: number; urls: string[]; corta: number } // urls ya resueltas por formato y escala

export async function preparar(seq: Secuencia, señal: AbortSignal): Promise<ImageBitmap[]> {
  // Se llama al entrar en la caja (prioridad baja) y otra vez al alinear la última rueda.
  const mapas: ImageBitmap[] = [];
  for (const url of seq.urls) {                       // en orden: el primero es el más urgente
    const blob = await fetch(url, { signal: señal, priority: "low" }).then((r) => r.blob());
    mapas.push(await createImageBitmap(blob));
  }
  return mapas;
}

export function reproducir(lienzo: HTMLCanvasElement, mapas: ImageBitmap[], seq: Secuencia,
                           reloj: () => number, inicio: number, hasta = mapas.length): Promise<void> {
  const ctx = lienzo.getContext("2d")!;
  return new Promise((fin) => {
    const paso = () => {
      const i = Math.min(hasta - 1, Math.floor((reloj() - inicio) * seq.fps)); // reloj = audio.currentTime
      ctx.clearRect(0, 0, lienzo.width, lienzo.height);
      ctx.drawImage(mapas[Math.max(0, i)], 0, 0, lienzo.width, lienzo.height);
      if (i < hasta - 1) requestAnimationFrame(paso);
      else { mapas.slice(0, -1).forEach((m) => m.close()); fin(); }          // libera memoria
    };
    requestAnimationFrame(paso);
  });
}
```

Regla de escala: 2x si `devicePixelRatio ≥ 1,5` **y** `navigator.deviceMemory` (cuando existe) es
≥ 4; si no, 1x. El lienzo lleva `aria-hidden="true"`: lo que pasa se anuncia en texto («Caja
abierta. Botín: 120 monedas.») en la región `aria-live` del director (arquitectura §4.1).

**Lecciones de la secuencia:** la luz interior a 140 W quemaba el fondo de la caja (55 W bastan);
los pestillos que asomaban por el canto se leían como bisagras de más con la puerta cerrada (ahora
van al ras); en la cámara ortográfica la puerta que se abre hacia el espectador se ve algo plana.
Propuesta para la producción: probar una cámara de 85 a 135 mm solo para la apertura y recalcular
el anclaje del dial con la proyección (§3.6).

### 3.14 La prueba real: caja fuerte con su dial

**Qué se modeló** (todo procedural, `scripts/caja_fuerte_puerta.py`, unas 800 líneas):

- Cuerpo hueco: cubo sin cara frontal + *Solidify* de 11 cm (el marco alrededor de la puerta) +
  bisel de 4,5 cm en 6 segmentos; materiales distintos por fuera, por dentro y en el canto.
- Puerta con panel en relieve, **filete doble de pan de oro** (dos curvas con esquinas
  redondeadas), placa de latón con dos tornillos y «FERRÁN Y CÍA.» / «HERRUMBRE» en relieve (la
  única placa en mayúsculas espaciadas, como pide la dirección creativa).
- **Dial**: anillo fijo de latón con índice granate a las 12; esfera de marfil con **100 marcas
  exactas** (una sola malla generada con `bmesh`: larga cada 10, media cada 5) y números 0 a 90 en
  sentido antihorario, orientados hacia fuera; pomo con moleteado (anillo de vértices de radio
  alterno) y tapa abombada.
- Manivela de tres radios con bolas, escudo de bocallave, dos bisagras con remates, 30 remaches,
  filete en el costado, patas de latón, peana de nogal con filete y fondo curvo (ciclorama).
- Interior para la apertura: balda de nogal, tres lingotes, cajón con tirador, luz interior.

**Renders pedidos** (1600×1000, EEVEE, 96 muestras, AgX):

| Noche | Día |
|---|---|
| `docs/plan/arte/renders/caja-fuerte_heroe_noche_1600x1000.png` | `docs/plan/arte/renders/caja-fuerte_heroe_dia_1600x1000.png` |
| Caja verde botella bajo la farola: charco de sodio en el suelo y la pared, contraluz frío de luna en el canto derecho, fondo verde oscuro sin llegar a negro | La misma caja en el taller: celadón, brillos limpios en el barniz, latón amarillo |

**Tiempos** (`renders/registro-tiempos.jsonl`; «montar» = construir la escena desde cero):

| Render | Motor | Resolución | Muestras | Fotogramas | Montar | Render | Total |
|---|---|---|---|---|---|---|---|
| Héroe noche | EEVEE | 1600×1000 | 96 | 1 | 1,5 s | 8,3 s | 10,0 s |
| Héroe día | EEVEE | 1600×1000 | 96 | 1 | 1,3 s | 9,6 s | 10,9 s |
| Frontal sin dial noche (alfa) | EEVEE | 960×1200 | 64 | 1 | 1,9 s | 7,7 s | 9,7 s |
| Frontal sin dial día (alfa) | EEVEE | 960×1200 | 64 | 1 | 1,0 s | 8,0 s | 8,9 s |
| Apertura noche (alfa) | EEVEE | 960×1200 | 48 | 24 | 2,0 s | 60,3 s (2,5 s/fot.) | 62,3 s |
| Héroe noche | Cycles OptiX + eliminación de ruido | 1600×1000 | 128 | 1 | 2,3 s | 17,2 s | 19,5 s |
| Héroe día | Cycles OptiX + eliminación de ruido | 1600×1000 | 128 | 1 | 1,1 s | 17,1 s | 18,2 s |

Todo muy por debajo del límite de 3 minutos por render. A este ritmo, los ≈ 70 renders fijos y las
≈ 400 imágenes de secuencias del juego completo, en los dos modos, se hacen en una tarde.

**Iteraciones** (vistas previas en `pruebas/it01` a `it05`):

| # | Qué se vio | Qué se cambió |
|---|---|---|
| 1 | Sodio a 2100 K y 5200 W: esmalte oliva, cara de la puerta casi quemada; pestillos asomando a la derecha; nogal en rayas de cebra | Sodio a 2700 W y después 1900 W a 2300 K; pestillos al ras; textura del nogal más fina |
| 2 | Día con fondo casi blanco; noche aún cálida | Relleno frío frontal más fuerte; albedos del fondo más oscuros |
| 3 | Noche correcta en la caja, pero esquinas a `#021714`; día gris | Luz de lavado del fondo; albedo de día `#7FA493` |
| 4 | Fondo de noche demasiado turquesa (`#25635E`) | Lavado de 650 a 110 W, fondo `#143830` |
| 5 | Vista frontal quemada por el reflejo de los rellenos en el barniz | `specular_factor = 0` en los rellenos; AgX también en la frontal |
| 6 | El pomo de latón se ve oscuro en EEVEE: solo refleja lo que hay en pantalla y el mundo | Mundo más fuerte de noche (0,30); comparativa con Cycles |

**Lecciones aprendidas** (las que cambian el pipeline están en §3.5 y §3.8):

1. **EEVEE o Cycles.** EEVEE (8–10 s) basta para capas de interfaz y secuencias, y es estable entre
   fotogramas. Para portada y fondos, Cycles (17 s) da un latón mucho más creíble porque refleja el
   entorno fuera de cuadro (`pruebas/comparar_eevee_cycles.jpg`). No se mezclan motores dentro de
   un recurso: la capa fija y su secuencia tienen que casar al píxel.
2. **Medir, no mirar en miniatura.** La primera vista previa del render a 1600×1000 parecía tener
   bandas enormes en el fondo; era el visor, que reducía colores. Midiendo píxeles se vio que el
   render estaba bien. Desde entonces, toda decisión de color se apoya en mediciones.
3. **API de Blender 5.2**: el motor se llama `BLENDER_EEVEE`; Grease Pencil es
   `bpy.data.grease_pencils` y el Line Art es un modificador del objeto; las luces tienen
   `use_temperature`/`temperature`; `Material.use_nodes` y `World.use_nodes` avisan de que
   desaparecen en Blender 6.0 (no usarlos en los scripts nuevos); `ShaderNodeMix` tiene tres juegos
   de entradas A/B y hay que elegir las de tipo color.
4. **Detalles pequeños fuera del contorno**: remaches, marcas y letras con Line Art se convierten en
   manchas.
5. **El dial del render y el dial SVG tienen que coincidir en el fotograma 01**: mismo cero arriba,
   mismo sentido de numeración (antihorario visto de frente) y mismo radio.
6. **Fuente de las placas**: Besley no está instalada; la prueba usa Georgia Bold. En producción, la
   fuente OFL se guarda en `arte/fuentes/` y el script la carga de ahí.

### 3.15 Capas 3D + SVG: cómo se monta una caja en la interfaz

```
┌──────────────── .escena (480×600 CSS) ─────────────────┐
│ z0  <picture> capa frontal sin dial (AVIF/WebP, alfa)   │
│ z1  <svg class="dial"> en (263,6; 239,3), 133×133       │  ← gira con --dial-angulo
│ z2  ruedas y pestillos (ART-T04 + SVG), solo al abrir   │
│ z3  <canvas> de la apertura (oculto hasta el fot. 01)   │
│ z4  luz de sodio: degradado radial CSS, mezcla «screen» │
└─────────────────────────────────────────────────────────┘
```

- El dial lleva **tokens de material** (latón, marfil, tinta, granate), que no cambian con el tema,
  y un **tinte de luz** por modo para casar con el render. En la prueba
  (`pruebas/prueba-2d_captura.png`) el dial SVG de noche quedaba más amarillo que el latón del
  render; la tabla de §3.8 da los valores medidos con los que ajustar `--dial-laton` de noche.
- La imagen del tema activo se elige en el componente (no con `<picture media>`, que no respeta el
  tema elegido a mano; arquitectura §4.7). Al cambiar de tema se carga la otra (≈ 20 KB) y, en
  reposo, se precarga la del tema contrario solo para la pantalla actual.

---

## 4. Pipeline 2D: Inkscape y SVG

### 4.1 Herramientas

| Herramienta | Versión | Uso | Estado |
|---|---|---|---|
| Inkscape | 1.4.2 | Iconos, logo, placas, retratos, insignias, piezas de láminas; exportación PNG por línea de órdenes | [medido] en el equipo |
| SVGO | 4.1.0 (MIT) | Optimización en `cargo xtask arte svg` | [verificado] en npm; no se ejecutó en la prueba (no se instalaron paquetes) |
| Python (`generar_svg.py`) | 3.15 | SVG que salen de datos: dial, ruedas, plano de la Línea 1 | [medido] |
| Componentes Svelte | Svelte 5 | Láminas didácticas generadas desde la `Disposicion` del núcleo | arquitectura §4.8 |
| Krita (opcional) | — | Bocetos de retratos antes de vectorizarlos | [sin verificar en el equipo] |

### 4.2 Carpetas

```text
arte/svg/
├─ identidad/   logo.svg  logo-una-tinta.svg  icono-app.svg  favicon.svg
├─ iconos/      llave-patentada.svg … (uno por icono)  →  generado: iconos.svg (<symbol>)
├─ interfaz/    placa.svg  interruptor.svg  regulador.svg  piloto-*.svg  ornamento-*.svg
├─ laminas/     llave.svg  pase-visita.svg  pase-obra.svg  sello-*.svg  →  generado: laminas.svg
├─ personajes/  jefe/{neutral,contento,preocupado,sorprendido,pensativo,serio}.svg  reme/ …
├─ insignias/   primer-clac.svg  manos-limpias.svg …  marco-insignia.svg
└─ generados/   dial.svg  ruedas.svg  plano-linea1.svg   (salen de scripts: no se editan a mano)
```

### 4.3 Convenciones

| Regla | Detalle | Por qué |
|---|---|---|
| `viewBox` siempre; sin `width`/`height` fijos salvo en iconos (24×24) | Iconos `0 0 24 24`; dial `0 0 200 200`; placas por 9 zonas | Escalar sin perder nitidez; SVGO 4 ya no quita el `viewBox` por defecto [verificado] |
| Unidades enteras o de media unidad en la rejilla | Coordenadas a 2 decimales como mucho | Trazos nítidos a 1x y *diffs* legibles |
| **Iconos: `currentColor`** | `fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="butt" stroke-linejoin="round"` | Heredan el color del texto: cambian con el tema sin tocar el archivo |
| **Objetos con material: color literal + clase** | `fill="#E2BC5E" class="dial-laton"`; la hoja de estilos del juego hace `.dial .dial-laton { fill: var(--dial-laton) }` | Inkscape y los rasterizadores ven el color real; el juego aplica el tema. **No usar `var()` dentro de atributos**: Inkscape lo pinta negro [medido] |
| Capas con nombre | `<g id="luz">`, `<g id="sombra">`, `<g id="contorno">` en personajes; `<g id="esfera">` en el dial | Teñir y animar por partes |
| Texto real | `<text>` con `font-family="Besley, Georgia, serif"` en números del dial, sellos y láminas | Se lee, se escala, lo lee el lector de pantalla cuando no es decorativo |
| Accesibilidad | Decorativos: `aria-hidden="true" focusable="false"`. Con significado: `role="img"` + `<title>` (y `<desc>` en láminas) | El nombre accesible lo da el botón o el texto de al lado |
| **Comentarios XML sin `--`** | Un comentario no puede contener dos guiones seguidos: `var(--dial-angulo)` dentro de `<!-- -->` hace el archivo inválido [medido con Inkscape] | Los nombres de variables CSS empiezan por `--` |
| Sin imágenes incrustadas | Nada de `<image href="data:...">` | Peso y temas |
| Ids únicos por documento | Gradientes con prefijo del componente (`dial-laton`); si un SVG se repite en la misma página, el componente añade sufijo | Dos SVG en línea con el mismo `id` de gradiente se pisan (en la prueba hubo que sufijarlos por modo) |
| Grosores | 1,75 px iconos; 2,5 px personajes; 1,5 px láminas (a 1x) | Dirección creativa §7.4 |
| Movimiento | Lo anima el componente con CSS (`transform` y `opacity`), nunca SMIL ni `<animate>` dentro del archivo | Respeta `prefers-reduced-motion` y los ajustes del juego |

### 4.4 Cómo cambia el tema un SVG

```mermaid
flowchart TB
  T["tokens.toml"] --> CSS["tokens.css<br/>light-dark y color-scheme<br/>según data-tema=noche|dia"]
  CSS --> I["Iconos<br/>currentColor ← color del texto"]
  CSS --> O["Objetos (dial, placa, insignias)<br/>clase de material → var(--material)<br/>+ tinte de luz por modo"]
  CSS --> L["Láminas generadas<br/>fill/stroke = var(--mem-…) escritos por el componente"]
  CSS --> P["Retratos<br/>#luz y #sombra → var(--luz-retrato), var(--sombra-retrato)"]
```

Los SVG **generados por código** (láminas, plano) sí pueden escribir `var()` directamente en sus
atributos de estilo, porque nunca pasan por Inkscape.

### 4.5 Iconos: rejilla y entrega

```
 0    2    4    6    8   10   12   14   16   18   20   22  24
 ┌────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┐ 0
 │    ·  zona segura: de 2 a 22 (20×20)                 ·    │
 │  ┌─────────────────────────────────────────────────┐      │ 2
 │  │  trazo 1,75 · extremos rectos · uniones redondas │     │
 │  │  formas «rellenas» = rayado de dos líneas de 1 px │     │
 │  └─────────────────────────────────────────────────┘      │ 22
 └──────────────────────────────────────────────────────────┘ 24
```

Entrega: `iconos.svg` con un `<symbol id="...">` por icono (generado), servido con caché de un año,
y un componente:

```svelte
<!-- app/src/lib/ui/Icono.svelte (esquema) -->
<script lang="ts">
  let { nombre, tam = 24 }: { nombre: string; tam?: 20 | 24 } = $props();
</script>
<svg width={tam} height={tam} aria-hidden="true" focusable="false"
     fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="butt" stroke-linejoin="round">
  <use href={`/arte/iconos.HASH.svg#${nombre}`} />
</svg>
```

`currentColor` y las variables CSS se heredan dentro de `<use>`, así que el icono cambia con el
tema. En la prueba hay 8 iconos dibujados con esta rejilla (`svg/iconos/`).

### 4.6 Láminas generadas por código

- El componente recibe la `Disposicion` (coordenadas que calcula Rust) y dibuja con las **piezas**
  de `laminas.svg` (`<use href="#llave">`) más rectángulos, cintas y flechas.
- Colores solo con tokens de memoria; **forma y textura propias de cada estado** (contorno sólido,
  discontinuo, doble, rayado, punteado), como pide la dirección creativa §4.1.5.
- Texto real en Archivo y Recursive informal (anotaciones a lápiz).
- Líneas de 1,5 px a 1x; flechas de cota con `<marker>` (se definen una vez por página).
- El estado de cada paso se anuncia en texto (arquitectura §4.8); el SVG lleva `role="img"` con
  `<title>` y `<desc>`.

### 4.7 Componentes firmados en SVG

| Componente | Cómo se construye | Estado de la prueba |
|---|---|---|
| Dial | `generar_svg.py`: 100 marcas en 3 trazos agrupados por grosor, 10 números reales, pomo con moleteado por `stroke-dasharray`, sombra y degradados de latón | ✓ `svg/interfaz/dial.svg`, 5,8 KB sin comprimir; exportado por Inkscape a 512 px en 0,9 s |
| Ruedas | Generadas: una por reto, muesca alineada o no | Pendiente |
| Placa | 9 zonas (esquinas con chaflán y tornillo fijas, centro que estira) | Pendiente |
| Filete | Trazo doble (pan de oro grueso + línea fina de sombra), volutas en esquinas como `<symbol>` | Pendiente |
| Pestillos (15) | Generados con el nombre del concepto grabado (texto real) | Pendiente |

### 4.8 Retratos de personajes

1. Boceto (papel o Krita) → calco en Inkscape con la herramienta Bézier.
2. Capas obligatorias: `contorno`, `base`, `luz`, `sombra`, `detalle`, `expresion`. Las expresiones
   cambian solo `expresion` (y a veces cejas en `detalle`): los 6 archivos comparten el resto, así
   que se exporta un SVG base y un SVG por expresión con solo lo que cambia (menos peso).
3. Prueba de silueta: todo relleno a negro; si dos personajes se confunden, se rediseñan.
4. Exportación: SVG plano (`Guardar como → SVG optimizado` o `--export-plain-svg`) y SVGO.

### 4.9 Optimización con SVGO 4 y comprobaciones

```js
// arte/svgo.config.mjs (SVGO 4.1)
export default {
  multipass: true,
  floatPrecision: 2,
  plugins: [
    { name: "preset-default", params: { overrides: {
        cleanupIds: false,          // los ids se usan desde CSS y <use>
        removeUnknownsAndDefaults: { keepRoleAttr: true, keepAriaAttrs: true },
        inlineStyles: false,        // las clases de material tienen que sobrevivir
    } } },
    "removeDimensions",            // solo para los que no son iconos (se aplica por carpeta)
    { name: "removeAttrs", params: { attrs: ["data-name", "inkscape:*", "sodipodi:*"] } },
  ],
};
```

En SVGO 4 `removeViewBox` y `removeTitle` **ya no están en `preset-default`** y no hay que
desactivarlos; ponerlos en `overrides` provoca un aviso en cada archivo [verificado en la guía de
migración]. Ojo: la versión 4.1.0 es la que corrige los fallos de seguridad de 4.0.0–4.0.2.

Comprobaciones de `cargo xtask arte svg` (fallan el CI):

- Hay `viewBox`; no hay `<image>`, `<script>`, `on*=`, ni `var(` en atributos de los SVG **fuente**.
- Los iconos usan `currentColor` y no tienen colores literales.
- Ningún comentario contiene `--`.
- Cada `id` de gradiente o `<symbol>` es único en el sprite.
- Peso tras brotli dentro del presupuesto de §2.

### 4.10 Lo que enseñó la prueba 2D

- **Funciona el híbrido**: la capa 3D frontal sin dial + el dial SVG encima se ven como una sola
  pieza, en noche y en día (`pruebas/prueba-2d_captura.png`, capturado con Edge sin ventana:
  `msedge --headless=new --screenshot=... --window-size=1640,700 archivo.html`).
- **`var()` en atributos**: el navegador lo acepta, Inkscape no (exportó un círculo negro). Por eso
  la convención de color literal + clase.
- **Comentario con `--`**: Inkscape rechazó el archivo. Se arregló el comentario y se añadió la
  comprobación.
- **Tinte de luz**: el latón plano del SVG no casa con el latón iluminado por sodio del render; hace
  falta un ajuste por modo en los tokens de material del dial.
- Sin red, las fuentes cayeron a Georgia y Segoe UI: la tipografía real se revisará cuando estén
  autoalojadas (como ya anotó la dirección creativa).

---

## 5. Audio

### 5.1 Formatos y contenedores

| Uso | Códec y contenedor | Tasa | Canales | Respaldo |
|---|---|---|---|---|
| Efectos (*sprites*) | Opus en WebM | 48 kbps (VBR) | mono | AAC-LC en `.m4a`, 64 kbps |
| Ambientes | Opus en WebM | 40–48 kbps | estéreo (o mono con retardo de 11 ms para abrir la imagen) | AAC 64 kbps |
| Música: base | Opus en WebM | 48 kbps | mono | AAC 64 kbps |
| Música: armonía y melodía | Opus en WebM | 64 kbps | estéreo / mono | AAC 96 kbps |
| Maestros | WAV 48 kHz, 24 bits | — | — | Git LFS en `arte/audio/` |

**Por qué Opus en WebM y no en Ogg.** Safari añadió el contenedor Ogg (Opus y Vorbis) en la versión
18.4 (marzo de 2025); antes solo decodificaba Opus en CAF. Y aun en versiones nuevas,
`decodeAudioData` falla con Ogg/Opus en algunas combinaciones, mientras que WebM/Opus decodifica
bien; los proyectos que lo han sufrido eligen el formato con una sonda real y no con
`canPlayType` [verificado en informes de terceros; sin verificar en un Mac en esta sesión]. En
escritorio (WebView2, Chromium) Opus funciona siempre.

**Por qué AAC y no MP3 de respaldo.** A igual tasa suena mejor y el `.m4a` lo decodifica todo lo que
decodifica MP3. (La arquitectura proponía MP3 en v1; ver §10.)

Sonda (se ejecuta una vez, tras el primer gesto, y se guarda el resultado en los ajustes):

```ts
// app/src/lib/audio/formato.ts (esquema)
export async function elegirFormato(ctx: AudioContext): Promise<"webm" | "m4a"> {
  try {
    const datos = await fetch("/audio/sonda.webm").then((r) => r.arrayBuffer()); // 20 ms de silencio
    await ctx.decodeAudioData(datos);
    return "webm";
  } catch {
    return "m4a";
  }
}
```

Pesos medidos en la prueba (`audio-prueba/`):

| Archivo | Opus/WebM | Opus/Ogg | AAC/m4a | MP3 |
|---|---|---|---|---|
| Tic del dial, 45 ms, mono | 1,2 KB (48 kbps) | 0,8 KB | 1,4 KB (64 kbps) | 0,8 KB (64 kbps) |
| Lluvia, 8 s, estéreo | 63 KB (64 kbps) | 60 KB | 96 KB (96 kbps) | 95 KB (96 kbps) |

El WebM añade unos 400 bytes de cabecera: en archivos de 45 ms es mucho en proporción, por eso los
efectos van **juntos en un *sprite*** (un archivo, un JSON de desplazamientos, una sola
decodificación) y se reproducen con `fuente.start(cuando, desplazamiento, duración)`, con 100 ms
de silencio entre efectos.

Ojo con la duración: el WebM decodificado del tic dura 53 ms en vez de 45 (relleno del códec)
[medido con ffprobe]. Por eso **los bucles se definen por número de compases, no por la duración del
archivo**: `loopStart` y `loopEnd` se calculan del tempo.

### 5.2 Efectos de sonido

Fuentes concretas por evento. «Candidato» = encontrado con el filtro de licencia CC0 de Freesound;
**hay que escucharlo y confirmar la licencia en su ficha** antes de descargar (la de 678254 ya está
confirmada) y anotar la fecha en `CREDITOS.toml`. La grabación propia es la opción preferida para
lo que el jugador oye cientos de veces (dial, ruedas): es lo que hará que el juego suene distinto.

| Id | Evento (dirección creativa §8.3) | Fuente preferida | Alternativas con licencia | Licencia | Dur. | Variac. | Subtítulo |
|---|---|---|---|---|---|---|---|
| SFX01 `ui_tecla` | Pulsar un botón | Grabación: tecla de baquelita | Kenney *Interface Sounds* (100 sonidos) | Propia / CC0 [verificado] | 40 ms | 4 | — |
| SFX02 `ui_interruptor` | Interruptor | Grabación: interruptor de pared antiguo | Kenney *UI Audio* | Propia / CC0 | 80 ms | 2 | [interruptor] |
| SFX03 `ui_regulador` | Mover un deslizador | Grabación: mando de radio | Kenney *Interface Sounds* | Propia / CC0 | 30 ms | 3 | — |
| SFX04 `dial_trinquete` | Elegir opción | **Grabación: candado de combinación** | Freesound 678254 «Bank Vault Combination Lock Sound - V6» (Pixeliota; recortar un tic); 17972 «safe.wav» (cognito perceptu) | Propia / CC0 [678254 verificado en la ficha] | 35 ms | 6 + tono ±3 % | [tic del dial] |
| SFX05 `rueda_alineada` | Acierto | Grabación: rueda de candado encajando | Kenney *Impact Sounds* (metal ligero) | Propia / CC0 | 250 ms | 3 | [la rueda encaja] |
| SFX06 `cerca_cae` | Última rueda | Grabación: cerrojo de puerta | Cola de 678254 | Propia / CC0 | 300 ms | 1 | [clac] |
| SFX07 `pestillo` | Apertura | Grabación: pasador deslizando | Kenney *Impact Sounds* | Propia / CC0 | 150 ms | 4 | [pestillos] |
| SFX08 `puerta_abre` | Apertura | Grabación: puerta metálica pesada + aire sintetizado | Candidato 508273 (dilsun, chirrido y golpe de puerta de camión) | Propia / CC0 | 1,2 s | por tipo de caja | [la puerta se abre] |
| SFX09 `luz_dentro` | Apertura | Composición: pad de vibráfono | Muestras de vibráfono de VCSL | Propia (CC0 las muestras) | 1,5 s | 1 | (música) |
| SFX10 `sello_conforme` | Compila | Grabación: sello de goma | Candidatos 448474 «es-stamp.wav» (eddies2000), 470710 «traditional stamp.wav» (I.fekry), 461888 (15FPanska_KristynaHaupt) | Propia / CC0 | 200 ms | 2 | [sello: conforme] |
| SFX11 `escribano_lee` | Compilando | Grabación: reloj mecánico + plumilla, en bucle corto | — | Propia | bucle | 1 | [el Escribano lee] |
| SFX12 `escribano_rechaza` | No compila / fallo | Grabación: máquina de escribir (carro + campanilla) | Candidatos 623435 «Typewriter bell.wav» (eZZin), 345955 «Typewriter bell & carriage reset» (knufds), 712230 «typewriter ending bell» (khwez), 444813 (MasterNavigator) | Propia / CC0 | 600 ms | 2 | [ding: no compila] |
| SFX13 `nota_margen` | Aviso | Grabación: lápiz rápido | — | Propia | 250 ms | 2 | [nota al margen] |
| SFX14 `alarma_suave` | Alarma general (tercer piloto) en una caja normal | Grabación: campanilla de recepción doble | Kenney *Casino Audio* (campanas) | Propia / CC0 | 500 ms | 1 | [alarma] |
| SFX15 `alarma_general` | Alarma general (tercer piloto) en la caja del distrito | Síntesis (Surge XT): timbre eléctrico filtrado por debajo de 4 kHz | — | Propia | 1,5 s | 1 (el ajuste «Alarma de la caja del distrito» lo cambia por SFX14 o lo deja solo visual; canon d.14) | [alarma general] |
| SFX16 `linterna` | Pánico al ejecutar | Grabación: clic de linterna + dos pasos | Sonniss #GameAudioGDC (pasos) | Propia / licencia Sonniss | 400 ms | 1 | [llega la inspectora] |
| SFX17 `estetoscopio` | Pista | Síntesis: latido amortiguado | — | Propia | 800 ms | 1 | [escuchas la cerradura] |
| SFX18 `monedas` | Botín | Grabación: monedas en bolsa de tela | Candidatos 519645 «purse_coin» (cupido-1), 575584 (The_Frisbee_of_Peace), 722039 (Canakinsound); Kenney *Casino Audio* | Propia / CC0 | 600 ms | 3 | [monedas] |
| SFX19 `insignia` | Insignia conseguida | Grabación: alfiler en terciopelo + composición: tres notas de trompeta con sordina | Trompeta de VSCO 2 CE [sin verificar que la incluya] | Propia / CC0 | 1 s | por metal | [insignia conseguida] |
| SFX20 `ferro_pasos` | Ferro camina | Grabación: juguete de cuerda | — | Propia | bucle | 1 | — |
| SFX21 `ficha_papel` | Aparece una ficha | Grabación: papel | Kenney *Interface Sounds* | Propia / CC0 | 150 ms | 3 | — |
| SFX22 `tranvia` | Viajar en el plano | Candidato 448366 «tram bell.wav» (AmazingRolo), 497561 «11-3 Tram bell» | — | CC0 | 700 ms | 1 | [tranvía] |
| SFX23 `llave_oxidada` | Una llave pide repaso | Grabación: llave en cerradura oxidada | — | Propia | 300 ms | 1 | [llave oxidada] |
| SFX24 `modo_luz` | Cambiar día/noche | Grabación: interruptor de pared de porcelana | — | Propia | 120 ms | 2 | [interruptor de la luz] |

Kit de grabación propuesto para el usuario (barato y suficiente): un candado de combinación, un
manojo de llaves y una cerradura vieja, una máquina de escribir de segunda mano o la de un
conocido, un timbre de recepción, un sello de goma, monedas, una bolsa de tela; un micrófono USB de
condensador o el móvil en una habitación con mantas; Audacity (GPL) para recortar.

### 5.3 Ambientes por lugar

Cada ambiente es un **bucle base de 30 a 40 s** más **sueltos aleatorios** (gaviotas, sirena,
campana, tos lejana) programados cada 8 a 25 s con volumen y paneo al azar: así no se nota la
repetición sin pagar un bucle de 60 s.

| Id | Lugar | Bucle base | Sueltos | Fuentes concretas |
|---|---|---|---|---|
| AMB-portada | Portada | Lluvia fina sobre chapa | Tranvía lejano, zumbido de farola | Candidatos de lluvia sobre metal: 399824 (BonnyOrbit), 509113 «Gentle rain on metal roof» (wlabarron), 239939 «Rain falling on a metal roof» (GregorQuendel), 620820 (toumas) |
| AMB-p00 | Estación del Norte | Lluvia en marquesina | Silbato, vapor | Lluvia anterior; silbato: Sonniss |
| AMB-p01 | Casilleros | Gotas en canalones | Radio lejana, perro | Grabación propia; Sonniss |
| AMB-p02 | Mercado | Murmullo apagado, toldos | Báscula | Sonniss |
| AMB-p03 | Oficios | Relojes de pared | Lima, máquina de coser | Grabación propia |
| AMB-p04 | Cocheras | Zumbido de cables | Campanas, ruedas en curva | Candidatos 734440, 128308 (tranvías) |
| AMB-p05 | El Puerto | Olas contra el muelle | Gaviotas, **sirena de niebla**, cadenas | Sirena: candidatos 507471 «Long Distant Foghorn.aiff» (Danjocross), 140898 (exuberate), 760454 (richwise) |
| AMB-p06 | Archivo | Silencio de biblioteca, reloj | Pasos, hojas | Grabación propia |
| AMB-p07 | Jefatura | Máquinas de escribir | Teléfono de baquelita, radio | Candidatos de máquina de escribir de §5.2 |
| AMB-p08 | Casino | Murmullo de sala | Ruleta, fichas, vasos | Kenney *Casino Audio*; Sonniss |
| AMB-p09 | Ayuntamiento | Sala de mármol | Sellos, ventanillas | Grabación propia |
| AMB-p10 | Gran Hotel | Vestíbulo | Ascensor de reja, timbre | Sonniss; grabación propia |
| AMB-p11 | Correos | Clasificadoras | Morse, tubos neumáticos | Síntesis de morse (es exacto y libre); tubos: Sonniss |
| AMB-p12 | Gremios | Fragua, fuelles | Yunque | Sonniss |
| AMB-p13 | Torre del Reloj | Engranajes, tictac grave | Palomas, campanada | Grabación propia; Sonniss |
| AMB-p14 | La Maqueta | Almacén vacío | Goteras, tiza | Grabación propia |
| AMB-p15 | Conservera | Cintas transportadoras | Vapor, latas | Sonniss |
| AMB-banco | Banco Central | Ventilación, presión | Latido del gran mecanismo | Síntesis |

Sonniss #GameAudioGDC: libre de derechos, uso comercial, sin atribución; no se pueden revender
sonidos sueltos ni usarlos para entrenar IA; licencia 2.0 desde el 27-08-2026 (verificado por la
dirección creativa; **leer la licencia completa antes de usar**).

### 5.4 Música

**Pistas.** El tema «El golpe del siglo» (motivo de cuatro notas: cuatro tics del dial) arreglado
por lugar (dirección creativa §8.4). Para cada lugar:

| Elemento | Contenido | Duración | Canales | Tasa (Opus) | Peso |
|---|---|---|---|---|---|
| Capa 1, base | Contrabajo + escobillas | 16 compases (≈ 40 s a 96 ppm en 4/4) | mono | 48 kbps | ≈ 240 KB |
| Capa 2, armonía | Piano / bandoneón | igual | estéreo | 64 kbps | ≈ 320 KB |
| Capa 3, melodía | Trompeta con sordina / clarinete | igual | mono (paneada) | 48 kbps | ≈ 240 KB |
| Remate (*tutti*) | Big band con el motivo completo, sin bucle | 6–8 s | estéreo | 64 kbps | ≈ 60 KB |
| **Total por lugar** | | | | | **≈ 860 KB** |

19 lugares (portada, p00–p15, banco, giro) ≈ 16 MB de música. MVP: una sola pista mezclada por
lugar (≈ 320 KB) y capas en la 1.0, como ya preveía la dirección creativa.

**Fuentes para componer** (la música por capas necesita *stems*, que casi ninguna biblioteca da):

| Recurso | Para qué | Licencia | Estado |
|---|---|---|---|
| VCSL (Versilian Community Sample Library) | Pianos (3 de cola, 2 verticales), vibráfono, marimba, glockenspiel, percusión | CC0 | [verificado]: no trae contrabajo, trompeta ni acordeón |
| Salamander Grand Piano (Yamaha C5) | Piano principal | Dominio público desde el 04-03-2022 según su autor; el repositorio SFZ sigue con CC BY 3.0 → **acreditar a Alexander Holm y a kinwie** por prudencia | [verificado] |
| VSCO 2 Community Edition | Cuerdas (contrabajo), metales | CC0 | [sin verificar la lista de instrumentos] |
| Surge XT, LMMS, Audacity, Ardour | Síntesis, secuenciación, edición | GPL (lo que se crea con ellos es del autor) | [sin verificar en esta sesión] |
| Bandoneón | Color hispano del Puerto y del tema | No se encontró biblioteca libre | **Encargo** a un intérprete con cesión de derechos por escrito, o acordeón sintetizado como sustituto |

Opción recomendada si hay presupuesto: **encargar** el tema y sus 19 arreglos con entrega en *stems*
separados y cesión de derechos (o licencia CC BY 4.0) por contrato.

### 5.5 Música adaptativa con Web Audio

```mermaid
flowchart LR
  subgraph Capas["Capas del lugar (AudioBufferSourceNode, loop)"]
    B["base"] --> GB["Gain base"]
    A["armonía"] --> GA["Gain armonía"]
    M["melodía"] --> GM["Gain melodía"]
  end
  R["remate (one-shot)"] --> GR["Gain remate"]
  GB --> BM["Bus música<br/>(ducking al leer: −8 dB)"]
  GA --> BM
  GM --> BM
  GR --> BM
  AMBI["ambiente + sueltos"] --> BA["Bus ambiente"]
  SFX["sprites de efectos"] --> BE["Bus efectos"]
  UI["sprite de interfaz"] --> BI["Bus interfaz"]
  BM --> G["General"]
  BA --> G
  BE --> G
  BI --> G
  G --> MONO["Mono opcional<br/>channelCount 1, explicit"] --> LIM["Limitador<br/>DynamicsCompressor"] --> D["destination"]
```

Reglas de juego (dirección creativa §8.4):

| Momento | Capa base | Armonía | Melodía | Remate |
|---|---|---|---|---|
| Plano, el plan del Jefe | 1 | 0 | 0 | — |
| Empezar una caja | 1 | sube en el siguiente compás | 0 | — |
| Mitad de las ruedas alineadas | 1 | 1 | sube en el siguiente compás | — |
| Fallo | 1 | 1 | baja a 0,3 durante 4 s | — |
| Apertura | baja a 0 en 300 ms | baja | baja | suena en el instante del «clac» |
| Leer (el plan del Jefe, ficha, explicación) | todo el bus de música −8 dB en 120 ms | | | |

Esquema del motor (≈ 150 líneas en total, sin bibliotecas, como decidió la arquitectura):

```ts
// app/src/lib/audio/musica.ts (esquema)
const dB = (x: number) => Math.pow(10, x / 20);

export class MusicaPorCapas {
  private t0 = 0;                         // instante de inicio común de todas las capas
  private ganancias = new Map<string, GainNode>();
  constructor(private ctx: AudioContext, private bus: GainNode,
              private ppm: number, private pulsosPorCompas = 4, private compases = 16) {}

  get compas() { return (60 / this.ppm) * this.pulsosPorCompas; }

  iniciar(capas: Record<string, AudioBuffer>, activas: string[]) {
    this.t0 = this.ctx.currentTime + 0.1;
    const fin = this.compas * this.compases;  // el bucle se define por compases, no por la duración del archivo
    for (const [nombre, buffer] of Object.entries(capas)) {
      const g = this.ctx.createGain();
      g.gain.value = activas.includes(nombre) ? 1 : 0;
      g.connect(this.bus);
      const f = this.ctx.createBufferSource();
      f.buffer = buffer; f.loop = true; f.loopStart = 0; f.loopEnd = fin;
      f.connect(g); f.start(this.t0);
      this.ganancias.set(nombre, g);
    }
  }

  /** Cambia una capa en el siguiente compás, con una rampa de medio segundo. */
  capa(nombre: string, valor: number, rampa = 0.5) {
    const g = this.ganancias.get(nombre); if (!g) return;
    const ahora = this.ctx.currentTime;
    const siguiente = this.t0 + Math.ceil((ahora - this.t0 + 0.05) / this.compas) * this.compas;
    g.gain.cancelScheduledValues(ahora);
    g.gain.setValueAtTime(g.gain.value, siguiente);
    g.gain.linearRampToValueAtTime(valor, siguiente + rampa);
  }

  leer(si: boolean) {                       // «cuando se lee, la música se aparta»
    this.bus.gain.setTargetAtTime(si ? dB(-8) : 1, this.ctx.currentTime, 0.12 / 3);
  }
}
```

Detalles que importan:

- **Contexto tras el primer gesto** (política de reproducción automática de los navegadores). La
  portada no suena hasta que el jugador pulsa algo; el botón de sonido se ve desde el principio.
- **Pestaña oculta**: `visibilitychange` → `ctx.suspend()`; al volver, `resume()` si el sonido
  estaba activo. «Silenciar al perder el foco» de la dirección creativa §8.6.
- **Memoria**: un `AudioBuffer` decodificado ocupa 4 bytes por muestra y canal. 40 s estéreo a
  48 kHz = 15,4 MB; las tres capas de un lugar (mono, estéreo, mono) ≈ 31 MB. Se libera al salir del
  lugar (se sueltan las referencias). Si `navigator.deviceMemory ≤ 2`, **música simple**: una sola
  pista mezclada en un `<audio>` conectado con `MediaElementAudioSourceNode` (se transmite, no se
  decodifica entera) y sin capas.
- **Variaciones de efectos**: se elige una variación al azar sin repetir la anterior y se aplica
  `playbackRate` de 0,97 a 1,03 (el ±3 % del dial).
- **Mono**: un nodo de ganancia con `channelCount = 1` y `channelCountMode = "explicit"` mezcla a
  mono antes de la salida.

### 5.6 Mezcla y niveles

Objetivos de la dirección creativa §8.5 más el pico real tras codificar:

| Bus | Objetivo | Pico real máx. | Medición |
|---|---|---|---|
| Música | −18 LUFS integrados | −1,5 dBTP | `ffmpeg -i x.wav -af loudnorm=I=-18:TP=-1.5:LRA=11:print_format=json -f null -` (dos pasadas) |
| Ambiente | −24 LUFS | −3 dBTP | Igual con `I=-24` |
| Efectos | picos ≤ −6 dBFS | −6 dBTP | `-af volumedetect` |
| Interfaz | picos ≤ −12 dBFS | −12 dBTP | Igual |

En la prueba: la lluvia sintética salió a −17,9 LUFS (habría que bajarla 6 dB para el bus de
ambiente) y el tic del dial a −15 dBFS de pico (dentro del margen de interfaz) [medido con
`ebur128` y `volumedetect`]. Los bucles se normalizan **sin** fundidos de entrada ni salida.
Limitador final en el grafo (`DynamicsCompressorNode` con umbral −3 dB, relación 20) por si se
suman muchos efectos a la vez.

### 5.7 Subtítulos de sonido

- **Banda visual** abajo a la izquierda, máximo 3 líneas, 2,5 s cada una, texto de la columna
  «Subtítulo» de §5.2 entre corchetes. Repeticiones agrupadas: «[tic del dial] ×3».
- Al entrar en un lugar, una línea para el ambiente y otra para la música: «[lluvia; sirena de
  niebla a lo lejos]», «[música: bandoneón lento]». Cambios de capa: «[entra la trompeta]».
- La banda lleva `aria-hidden="true"`. Las personas que usan lector de pantalla ya reciben cada
  evento en su texto (por ejemplo, «Ruedas alineadas: 3 de 4»); repetir «[tic del dial]» en una
  región `aria-live` solo añadiría ruido (ver §10).
- Datos en `contenido/sonidos.toml` (id → subtítulo), validados con el resto del contenido: CI falla
  si un efecto con subtítulo no tiene texto.
- Ajuste «Subtítulos de sonido» encendido por defecto (canon K62; dirección creativa §4.3.6).

### 5.8 Pipeline de audio

```mermaid
flowchart LR
  W["WAV 48 kHz 24 bits<br/>arte/audio/fuentes/"] --> N["Normalizar<br/>loudnorm 2 pasadas / picos"]
  N --> V["Variaciones y recortes<br/>(nombres: sfx_dial_trinquete_01.wav)"]
  V --> SP["Sprites de efectos<br/>concatenar + 100 ms de silencio<br/>+ sprites.json (inicio, duración)"]
  V --> AMB["Bucles de ambiente y capas<br/>(longitud exacta en compases)"]
  SP --> E["Codificar<br/>Opus/WebM + AAC/m4a"]
  AMB --> E
  E --> H["Nombres con hash<br/>app/static/audio/"]
  H --> MF["audio/manifiesto.json"]
```

Órdenes de codificación usadas en la prueba:

```powershell
ffmpeg -i tic_dial.wav -c:a libopus -b:a 48k -vbr on -application audio tic_dial.webm
ffmpeg -i tic_dial.wav -c:a aac -b:a 64k tic_dial.m4a
```

---

## 6. Presupuesto de tamaño y rendimiento

### 6.1 Presupuesto de la web (transferido, tema activo)

| Bloque | Cuándo se carga | Presupuesto | Dueño |
|---|---|---|---|
| Interfaz, WASM del núcleo, fuentes (solo Archivo y Besley), contenido | Al abrir | ≤ 100 + 200 + 90 + 40 KB | Canon d.17 (K99); arquitectura §4.11 |
| **Arte de la primera pantalla jugable** (la primera rueda del prólogo): portada ART-T01, logo, sprite de iconos, dial y la taquilla de la estación | Al abrir | **≤ 60 KB**; con el resto, ≤ 490 KB en total (canon K99). Cuenta la portada a 1x, que es la que pide el móvil de referencia con `srcset` y `sizes`; la de 2x (≤ 110 KB, §2.8) solo la piden las pantallas anchas y densas y no entra en esta cuenta (canon K123). Falta medir la 1x: ver §11 | Esta sección |
| Sprite de audio de interfaz + sonda | Tras el primer gesto | ≤ 60 KB | |
| Música de la portada (base + armonía) | Tras el primer gesto, en segundo plano | ≤ 560 KB | |
| Por tipo de caja: capa frontal + cerradura de cristal (ART-T04) | Al entrar en la primera caja de ese tipo | ≤ 25 + 60 KB | |
| Por tipo de caja: apertura completa | Durante la caja (prioridad baja) | ≤ 500 KB (2x) / ≤ 230 KB (1x) | |
| Sprite de audio de la apertura | Con la caja | ≤ 60 KB | |
| **Por parada: arte** (fondo del plan del Jefe, retratos, piezas de lámina, recompensas) | Al entrar en la parada | **≤ 300 KB** (la arquitectura permite 600) | |
| **Por parada: audio** (ambiente + capas) | Después del arte, solo con sonido | **≤ 1,2 MB** | |
| Cámara final (ART-S04) | Al entrar en el Banco | ≤ 1,4 MB | |

**Total si se visita todo en un tema**: ≈ 0,5 MB (interfaz) + 2 MB (común y cajas) + 18 × 1,5 MB
(paradas) ≈ **29 MB**, de los que ≈ 21 MB son audio. Con los dos temas visitados, ≈ 32 MB.

Límites de Cloudflare Workers (plan gratuito): 25 MiB por archivo y 20 000 archivos por versión
[verificado por la arquitectura]. El archivo más grande previsto ronda 320 KB y el recuento total
≈ 1600 archivos (§2.13).

### 6.2 Carga perezosa por parada

```mermaid
sequenceDiagram
  participant J as Jugador
  participant UI as Interfaz
  participant SW as Service worker
  participant CF as Cloudflare
  J->>UI: Abre el plano
  UI->>SW: manifiesto.json (sin caché, red primero)
  Note over UI: Parada actual al 50 %: precarga en reposo<br/>del fondo de la siguiente (si no hay saveData)
  J->>UI: Entra en El Puerto
  UI->>SW: arte de p05 (caché primero)
  SW-->>CF: lo que falte
  UI-->>J: El plan del Jefe con su arte (≤ 300 KB)
  UI->>SW: audio de p05 (si el sonido está activado)
  Note over UI: La música entra cuando el audio está decodificado;<br/>mientras tanto, silencio (nunca se bloquea la pantalla)
  J->>UI: Entra en la caja
  UI->>SW: capa frontal + apertura (prioridad baja)
  J->>UI: Alinea la última rueda
  UI->>UI: Termina de decodificar los 24 fotogramas (≈ 0,2–0,8 s)
```

Reglas:

- **Nada de audio en la primera pantalla** y nunca antes de un gesto.
- `fetchpriority="high"` solo para la imagen de la portada; `loading="lazy"` y
  `decoding="async"` para lo demás; `width` y `height` siempre (evita saltos de maquetación).
- Precarga de la siguiente parada en `requestIdleCallback`, solo si
  `navigator.connection?.saveData` no está activo.
- Los manifiestos por parada listan los archivos con su *hash* y peso: la interfaz puede mostrar
  «Descargando El Puerto: 1,4 MB» si la red es lenta.

### 6.3 Caché

**Nombres con *hash*** (§3.10) y cabeceras en `app/static/_headers`:

```text
/arte/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/audio/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/arte/manifiesto.json
  ! Cache-Control
  Cache-Control: no-cache
/audio/manifiesto.json
  ! Cache-Control
  Cache-Control: no-cache
```

El `! Cache-Control` es necesario: en Workers, si dos reglas aplican la misma cabecera, los valores
**se unen con una coma** y el navegador recibe directivas contradictorias; la documentación indica
quitar la cabecera antes de volver a ponerla [verificado en la documentación de Cloudflare]. Sin
`_headers`, Workers sirve `public, max-age=0, must-revalidate` con ETag.

**Service worker** (el de SvelteKit 3, en `src/service-worker/index.ts`, con `$app/manifest`, `$app/env` y
`$app/service-worker`; sin Workbox) [verificado en S7]. Apagado hasta H2 con `VITE_SERVICE_WORKER`:

| Recurso | Estrategia | Caché |
|---|---|---|
| Interfaz, WASM, fuentes, arte de la primera pantalla | Precarga en la instalación | `rc-nucleo-<versión>` |
| `/arte/*`, `/audio/*` (con *hash*) | Caché primero; si falta, red y se guarda | `rc-recursos` (no depende de la versión: los nombres cambian solos) |
| Manifiestos | Red primero, caché si no hay red | `rc-nucleo-<versión>` |
| Limpieza | Al activar, se borran cachés de versiones viejas y los recursos que ningún manifiesto nombra | — |
| `/datos/*` | **Nunca se intercepta**: es la ruta reservada del Worker de los datos de uso (canon b.8) [usuario U04] | — |

Ajuste «Guardar el juego en este equipo» (para jugar sin conexión): descarga todos los manifiestos
y sus archivos, con el tamaño a la vista antes de empezar («Unos 29 MB») y una barra de progreso.
Pide `navigator.storage.persist()` (arquitectura R10).

### 6.4 Rendimiento en ejecución

| Riesgo | Presupuesto | Medida |
|---|---|---|
| Memoria de imágenes decodificadas | ≤ 150 MiB en el pico de la apertura a 2x; ≤ 60 MiB fuera de ella | Liberar `ImageBitmap` con `close()`; 1x en equipos de poca memoria |
| Memoria de audio decodificado | ≤ 40 MB por lugar | Capas mono; bucles de ≤ 40 s; música simple si `deviceMemory ≤ 2` |
| Decodificación de la apertura | Terminada antes de 1300 ms tras «Girar la manivela» | Empieza al entrar en la caja; de 78 a 307 ms a 2x en escritorio [medido en S6] |
| Animación | 60 fps en un portátil modesto | Solo `transform` y `opacity` (arquitectura R14); el lienzo de la apertura no se escala con CSS |
| Desenfoque de los fondos del plan del Jefe | Sin `filter: blur()` sobre imágenes grandes | Desenfoque horneado en el render |

### 6.5 Escritorio (Tauri)

- Todos los recursos van **dentro del instalador** (sin *service worker*): un tema y otro, solo 2x
  (las pantallas de escritorio con escala 1 reciben la 2x reducida por el navegador; el peso no
  importa en disco).
- Peso estimado de los recursos en escritorio: arte ≈ 6 MB (dos temas) + audio ≈ 21 MB (solo Opus,
  sin AAC: WebView2 lo decodifica) ≈ **27 MB**. La arquitectura fijaba 35 MB para todo el
  instalador con wasmtime dentro, y no cabía. El canon lo sube a **≤ 60 MB** (K71): recursos
  ≤ 32 MB y programa ≤ 25 MB (Tauri, wasmtime, interfaz y núcleo). Así el juego funciona **sin
  conexión desde la instalación**, sin descargas obligatorias después. Si los recursos pasan de
  32 MB, se baja la tasa del audio de escritorio; si el programa pasa de 25 MB, se prueba wasmi.

### 6.6 Comprobación en CI

`cargo xtask presupuesto` (arquitectura §3.3) con estas reglas para el arte y el audio:

| Patrón | Límite por archivo | Límite por grupo |
|---|---|---|
| `arte/comun_*_2x*.avif` (fijos) | 120 KB | — |
| `arte/comun_*-apertura_*_2x_*.avif` | 30 KB | 500 KB por caja y modo (canon d.17) |
| `arte/pNN_*` | 80 KB | 300 KB por parada y modo |
| `arte/*.svg` | 20 KB (brotli) | `iconos.svg` ≤ 15 KB |
| `audio/sfx-*` | 60 KB | — |
| `audio/pNN_*` | 340 KB | 1,2 MB por parada |
| Todo el directorio de salida | 25 MiB por archivo (límite de Workers) | 20 000 archivos |

Además, `cargo xtask arte comprobar`: cada AVIF tiene su WebP; cada imagen declara dimensiones en el
manifiesto; los nombres cumplen §3.10; cada archivo está en `CREDITOS.toml` (§7).

---

## 7. Licencias y atribuciones

### 7.1 Política

| Licencia | ¿Se acepta? | Condiciones |
|---|---|---|
| CC0 1.0 | Sí | Se registra igualmente (autor, enlace, fecha) |
| CC BY 4.0 | Sí | Atribución en la pantalla de créditos con el formato de Freesound: «“título” de autor (enlace), con licencia CC BY 4.0»; indicar si se modificó |
| SIL OFL 1.1 (fuentes) | Sí | Se incluye `OFL.txt` junto a cada fuente; revisar nombres reservados antes de crear subconjuntos (dirección creativa §4.2) |
| Licencia de Sonniss #GameAudioGDC | Sí, con cuidado | Sin reventa de sonidos sueltos, sin entrenamiento de IA; guardar copia de la licencia vigente |
| CC BY-NC 4.0, Sampling+ | **No** | No comerciales: cierran puertas (Freesound todavía tiene Sampling+ en sonidos antiguos [verificado en su FAQ]) |
| BBC Sound Effects (RemArc) | **No** | Uso personal y no comercial |
| Generado con IA | No en v1 | Sin una licencia clara de los datos de entrenamiento |
| «Lo encontré en internet» | **No** | Sin licencia escrita no entra |

### 7.2 El registro `CREDITOS.toml`

Ejemplo real en `docs/plan/arte/CREDITOS.toml` (el HDRI de la prueba, la fuente de sustitución y un
sonido candidato). Campos: `id`, `titulo`, `autor`, `licencia` (SPDX), `origen` (ficha, no enlace de
descarga), `consultado` (fecha), `cambios`, `usado_en` (rutas), `atribucion`, `nota`. Lo propio se
declara con un bloque `[[propio]]` y patrones de ruta.

`cargo xtask creditos`:

1. Valida el TOML y que cada `origen` sea una URL de ficha.
2. Recorre la salida publicada (`app/static/arte`, `app/static/audio`, fuentes) y **falla si un
   archivo no encaja en ningún `usado_en` ni en ningún `[[propio]]`**.
3. Genera `app/static/creditos.json` (pantalla «Créditos», agrupada por música, sonido, imagen,
   fuentes y herramientas) y `CREDITS.md` en la raíz del repositorio.

Pantalla de créditos (texto de interfaz): título «Créditos»; hasta la 1.0, abre con el apartado
«Esta versión» (canon K108 [usuario U05]); después, secciones «Música», «Sonido»,
«Imagen», «Tipografía», «Herramientas»; cada entrada con su enlace; al final, «El juego de terminal
original» (homenaje en ASCII, dirección creativa §1.3).

### 7.3 Terceros concretos ya identificados

| Recurso | Autor | Licencia | Uso | Estado |
|---|---|---|---|---|
| HDRI `studio.exr` (1K) incluido en Blender | Greg Zaal (Poly Haven); original «probablemente studio_small_01» | CC0 | Reflejos e iluminación de los renders | [verificado en el `license.txt` de Blender 5.2]; confirmar el original |
| Kenney *Interface Sounds* (100 sonidos, 2020), *UI Audio*, *Casino Audio*, *Impact Sounds* | Kenney | CC0 | Efectos de respaldo | [verificado *Interface Sounds* en kenney.nl]; el resto, por la dirección creativa |
| Freesound 678254 «Bank Vault Combination Lock Sound - V6» (WAV 44,1 kHz, ≈ 2 s) | Pixeliota | CC0 | Dial y cerca | [verificado en la ficha] |
| Freesound: candidatos de §5.2 y §5.3 | varios | CC0 (por filtro de búsqueda) | Efectos y ambientes | Confirmar ficha a ficha |
| Sonniss #GameAudioGDC | varios | Licencia propia | Ambientes y *foley* | Leer la licencia completa |
| VCSL | Versilian Studios | CC0 | Muestras para la música | [verificado] |
| Salamander Grand Piano | Alexander Holm; SFZ de kinwie | Dominio público (2022) / CC BY 3.0 en el repositorio | Piano | [verificado]; acreditar |
| Besley, Archivo, Recursive, Atkinson Hyperlegible Next | ver dirección creativa §4.2 | OFL 1.1 | Tipografía | [verificado por la dirección creativa] |
| Blender, Inkscape, ffmpeg, Pillow, SVGO | — | GPL / GPL / LGPL-GPL / MIT-CMU / MIT | Herramientas (no se distribuyen) | Se citan en «Herramientas» por cortesía |

### 7.4 Licencia del arte propio

La licencia del proyecto ya está decidida [usuario U01]: código «MIT o Apache-2.0» y contenido
didáctico CC BY-SA 4.0; la aplica la tarea FP5 de la Fase P. Recomendación de esta sección, coherente
con esa decisión: **CC BY-SA 4.0** para arte, música y sonidos propios (como el contenido didáctico)
y **MIT o Apache-2.0** para los scripts de `arte/scripts/` (como el código). Que U01 cubra también el
arte propio lo confirma FP5. Para encargos externos: contrato con cesión de derechos o licencia
CC BY 4.0 explícita, y entrega de los *stems* y proyectos.

---

## 8. Plan de producción

Estimaciones para una persona que aprende mientras produce, con la ayuda de los scripts
[estimación].

| Fase | Recursos | Herramienta | Esfuerzo | Resultado visible |
|---|---|---|---|---|
| **S6 (spike de arte, arquitectura §7.2)** | Biblioteca de materiales y luces como módulo `herrumbre`; ART-T02 con receta; ART-S01; anclajes; `convertir`; reproductor de la apertura en Svelte | Blender + Python | 3 días | La apertura en el navegador, noche y día, dentro del presupuesto |
| MVP 1: identidad e interfaz | ART-A01–ART-A04, ART-U01–ART-U13, ART-U15–ART-U17, iconos MVP (≈ 55), ART-D01, ART-D05, ART-D16–ART-D17, ART-I01 (12 dibujos) | Inkscape + `generar_svg.py` | 2–3 semanas | Rebanada vertical vestida |
| MVP 2: 3D imprescindible | ART-T01, ART-T02, ART-T03 (solo la hucha, con la apertura corta de la caja fuerte; K127), ART-T04, ART-T09/ART-P08, F00, F01, F02 (canon K77) | Blender | 2–3 semanas | Portada, caja y tres lugares |
| MVP 3: personajes | ART-P01–ART-P04, ART-P07 (bustos y expresiones); ART-P05 y ART-P06 con 2 expresiones (canon K77) | Inkscape (± Krita) | 3–4 semanas | El plan del Jefe con retrato |
| MVP 4: sonido | SFX01–SFX24 (grabación + candidatos), AMB-portada, AMB-p00, AMB-p01, AMB-p02, una pista por lugar del MVP | Grabadora, Audacity, ffmpeg | 2 semanas | Juego con sonido y subtítulos |
| Alfa (H2, paradas 0 a 6) | ART-T03 (caja de distrito), ART-U14 (llavero), ART-D02–ART-D04, ART-D06 (cintas), ART-D09, ART-I01 (hasta 40 dibujos), F03–F06b, ambientes de p03 a p06 | Inkscape + Blender | — | Alfa «El Puerto» |
| 1.0 | ART-T03 (cámara de banco), ART-T06, ART-T11, ART-T12, ART-I01 (hasta 118 dibujos; canon K47), ART-I02, F07–F15, Fbanco, Fepi, ART-S02–ART-S04, ART-P05–ART-P06 (6 expresiones), ART-D06 (hilos), ART-D07, ART-D08, ART-D10–ART-D15, ART-U18, ART-A05, resto de iconos, ambientes, capas de música | Todas | 4–6 meses | Versión 1.0 |
| Exp. | ART-T10 (taller en tiempo real), lugares p16–p18 de la expansión | Blender + Threlte | — | — |

```mermaid
gantt
  title Producción de arte y audio (orientativa)
  dateFormat YYYY-MM-DD
  axisFormat %d %b
  section Spike
  S6 arte y apertura            :s6, 2027-01-11, 3d
  section MVP
  Identidad e interfaz          :m1, after s6, 15d
  3D imprescindible             :m2, after s6, 15d
  Personajes                    :m3, after m1, 25d
  Sonido MVP                    :m4, after m2, 12d
  section 1.0
  Fondos, cajas y secuencias    :v1, after m4, 60d
  Insignias, láminas y resto    :v2, after m3, 60d
  Música por capas (encargo)    :v3, after m4, 75d
```

---

## 9. Riesgos

| # | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| AR1 | Producir arte se come el tiempo de lo pedagógico | Alta | Alto | Todo el 3D es sustituible por ilustración plana; MVP con 7 renders; scripts que reconstruyen escenas en segundos |
| AR2 | El audio dispara el peso de la web | Alta | Medio | Audio después del arte y solo con sonido; Opus a 48 kbps; música simple en equipos modestos |
| AR3 | Safari no decodifica Opus en algunos equipos | Media | Bajo | Sonda real + AAC de respaldo |
| AR4 | La apertura agota la memoria en móviles | Media | Medio | 1x según memoria; decodificación en anillo; versión reducida sin secuencia |
| AR5 | Los renders cambian de aspecto al actualizar Blender (5.2 → 5.3 o 6.0) | Media | Medio | Versión fijada en las recetas y en el manifiesto; `Material.use_nodes` ya avisa de su retirada en 6.0; comparativa de parches de color en `comprobar` |
| AR6 | Un sonido de Freesound cambia de licencia o desaparece | Baja | Medio | Fecha de consulta en `CREDITOS.toml`; copia local del maestro en LFS; preferir grabación propia |
| AR7 | El dial SVG no casa con el render (tinte, posición) | Media | Bajo | Anclajes calculados por script; tinte de luz por modo; prueba visual en CI con capturas de Playwright |
| AR8 | Git LFS: cuotas de almacenamiento o ancho de banda | Baja | Medio | Maestros fuera del repositorio (se regeneran). Hoy no se usa LFS: los `.blend` pesan 105 y 323 KB [medido en S6]. Se activa si uno pasa de unos 5 MB, y con los WAV fuente |
| AR9 | El instalador de escritorio supera su presupuesto | Baja | Bajo | El canon lo fija en ≤ 60 MB, con ≤ 32 MB de recursos (K71); hoy se estiman ≈ 27 MB. Si los recursos pasan de 32 MB, se baja la tasa del audio de escritorio (§6.5) |
| AR10 | Banda en los degradados de noche | Media | Bajo | AVIF de 10 bits desde maestros de 16 bits; tramado si se exporta a 8 |

---

## 10. Desviaciones propuestas

| # | Qué dice la fuente | Qué propone esta sección | Por qué |
|---|---|---|---|
| 1 | Dirección creativa §7.2: vista **Standard** para los recursos que deben coincidir con los hex (puertas, dial, placas) | **AgX** en todo; se calibra midiendo zonas de control | En la prueba, Standard quema el barniz y vuelve cobre el latón bajo sodio; bajo luz de escena el hex no coincide en ninguna vista (la placa mide `#9E5600` de noche) |
| 2 | Arquitectura §4.10: **dial pre-renderizado de 36 posiciones** en sprites | Dial **SVG** sobre una capa sin dial (como ya dice la dirección creativa §7.1) | Nítido a cualquier tamaño, gira a cualquier ángulo, 4 KB frente a 36 imágenes por modo y tipo de caja |
| 3 | Arquitectura §4.10: apertura de **unos 48 fotogramas** en hojas de sprites | **24 fotogramas** (dirección creativa §5.2) como **imágenes sueltas** | 800 ms a 30 fps bastan; la hoja de sprites a 2x ocupa 105 MiB decodificada y 27,6 Mpx (§3.13) |
| 4 | Arquitectura §4.10: versión de día con «contorno de plano técnico» | Día = **misma escena con luz de taller y celadón** (dirección creativa) | Es la dirección visual elegida; el contorno Line Art ya está en los dos modos |
| 5 | Arquitectura §4.10: **MP3** en v1 y Opus si S7 lo confirma | **Opus en WebM** con **AAC** de respaldo y sonda real | AAC suena mejor que MP3 a igual tasa; Opus pesa un tercio menos (medido: 63 KB frente a 95 KB en 8 s de lluvia) |
| 6 | Arquitectura §4.10: subtítulos de sonido **en `aria-live`** | Banda **visual** con `aria-hidden`; los eventos se anuncian con su texto propio | Leer «[tic del dial]» por voz satura el lector de pantalla y no da información nueva |
| 7 | Dirección creativa §7.3: nombres `herrumbre_<distrito>_<recurso>_<modo>_<tamaño>` | `<ámbito>_<recurso>_<modo>_<escala>[_<fot.>].<hash>` | El prefijo no aporta información; el *hash* es imprescindible para la caché inmutable |
| 8 | Dirección creativa §7.3: salidas en «atlas de sprites» | Atlas solo para secuencias pequeñas (Ferro: 0,5 Mpx); la apertura en imágenes sueltas | Límites de memoria y de tamaño de imagen en móviles |
| 9 | Dirección creativa §7.1: fondos del plan del Jefe con capas para paralaje, sin tamaño fijado | Fondos a **1280×720 sin 2x**, desenfoque horneado en el render | Se ven desenfocados al 30 %: un 2x es peso tirado |
| 10 | Arquitectura §4.11: instalador ≤ 35 MB | Revisar (≈ 27 MB solo de recursos) | **Resuelta por el canon**: ≤ 60 MB, con recursos ≤ 32 MB y programa ≤ 25 MB (K71) |

El canon acepta las desviaciones 1 a 9 (K75): ya son la norma para la arquitectura y la dirección
creativa, que se ajustan a ellas.

---

## 11. Pendientes y dependencias

1. **Nombres que afectan a retratos e iconos**: resuelto. El compilador es el Escribano; las pistas
   son estetoscopio, rayos X y chuleta, y la linterna es solo de la inspectora (canon K01 y K02).
2. **Escenarios del temario frente a paradas**: resuelto. Los escenarios del temario son lugares
   dentro de las paradas (el Bar La Ganzúa, en el Barrio de los Casilleros; la casa de empeños, en
   el Mercado...) y los fondos F00–F15 no cambian; las dos salas del Archivo son `p06a`, sala
   «Ventanillas de consulta», y `p06b`, «Sala de recortes» (canon K03, K04, K10 y c.3).
3. **Presupuesto del instalador**: resuelto. ≤ 60 MB, sin descargas obligatorias tras instalar
   (canon K71; §6.5).
4. **Lista de las insignias** y su metal: resuelto. Son las 118 de `sistemas-de-juego.md` §6: 12 en
   el MVP, 40 en la alfa y 118 en la 1.0 (canon K47 y d.11).
5. **Licencia del proyecto**: decidida [usuario U01]; la aplica la tarea FP5 (§7.4).
6. **Música**: componer en casa (con VCSL y Salamander) o encargar; y quién toca el bandoneón.
   Decisión [usuario U09], prevista para el 15-02-2027 (canon K90).
7. **Pruebas en Safari real** (Mac o iPhone): decodificación de Opus/WebM, AVIF de 10 bits y AVIF
   con alfa, memoria de la apertura a 2x. S7 lo dejó preparado; sigue pendiente.
8. **Medir en un móvil medio** la decodificación de la apertura y la memoria de las capas de música.
9. **Fuentes autoalojadas** (Besley para la placa y los números del dial también en los renders):
   copiar los TTF OFL a `arte/fuentes/` para que el script no dependa de las fuentes del sistema. No se
   versionan: el guion de fuentes los descarga, por SHA-256, a `target/fuentes/origen/` [S11].
10. **Verificar** las cuotas actuales de Git LFS en GitHub, la lista de instrumentos de VSCO 2 CE y
    las licencias de Surge XT, LMMS y Audacity.
11. **Curva de la apertura**: `cubic-bezier(0.5, 0, 0.1, 1)` exacta en el script, para que el movimiento
    3D case con el de la interfaz. **Hecha en S6.**
12. **Arte de la primera pantalla jugable**: el canon le da ≤ 60 KB dentro de los 490 KB (K99), con
    la portada, el logo, los iconos, el dial y la taquilla de la estación. La portada ART-T01 a 2x
    tiene un presupuesto propio de ≤ 110 KB (§2.8; el héroe de prueba, de 1600×1000, midió 34 KB a 2x
    y 14 KB a 1x en AVIF). No chocan: los 60 KB se miden en el móvil de referencia (criterio A6 del
    plan), que pide la portada a 1x; la de 2x es para pantallas anchas y densas (canon K123). Queda
    medir la portada a 1x en el *spike* de arte y, si no cabe junto al resto, usar un recorte.

---

## 12. Registro de verificación

| # | Afirmación | Resultado | Cómo |
|---|---|---|---|
| 1 | Blender instalado | 5.2.3 LTS (compilado el 22-10-2026) | `bpy.app.version_string` |
| 2 | Motores, formatos y códecs de Blender 5.2 | Motor `BLENDER_EEVEE`; salida AVIF, WebP, PNG 8/16, EXR, FFmpeg (AV1, H.264, H.265, WebM...); Freestyle existe; Grease Pencil `GREASEPENCIL` con modificador `LINEART` | `scripts/sondeo_api.py` y `sondeo_lineart.py` |
| 3 | Cycles en la GPU | OptiX y CUDA con la RTX 4060 Laptop | Preferencias de Cycles desde el script |
| 4 | Tiempos de render | Tabla de §3.14 | `renders/registro-tiempos.jsonl` |
| 5 | `--python-exit-code 1` funciona en lote | Sí | Ejecutado en todos los renders de Cycles |
| 6 | Pesos de AVIF, WebP, PNG y variantes de la apertura | Tablas de §3.12 y §3.13 | `scripts/convertir_y_medir.py`, `web/medidas.json` |
| 7 | AVIF 10 bits frente a 8 bits | 131 frente a 29–35 niveles; 19,5 KB frente a 20,8–33,7 KB | ffmpeg (libaom) + medición de píxeles |
| 8 | Decodificación de la apertura | AVIF 2x 156 ms los 24 fotogramas en Edge 159 | `pruebas/bench-decodificacion.html` |
| 9 | Inkscape 1.4.2 por línea de órdenes | Exporta en 0,7–0,9 s; `var()` en atributos → negro; `--` en comentario → archivo inválido | Exportación del dial y de un icono |
| 10 | Composición 3D + SVG en el navegador | Correcta en noche y día | Captura con Edge sin ventana |
| 11 | ffmpeg 9.0.2 con libaom, SVT-AV1, libvpx-vp9, libopus, AAC | Sí | `ffmpeg -encoders` |
| 12 | Pillow 13.0.0 con AVIF (también animado y con alfa) | Sí | `PIL.features` y conversión |
| 13 | Medición de sonoridad | Lluvia −17,9 LUFS; tic −15 dBFS de pico | `ffmpeg -af ebur128`, `volumedetect` |
| 14 | SVGO 4.1.0 la última; `removeViewBox` y `removeTitle` fuera de `preset-default` en v4 | Cierto | `npm view svgo version`; guía de migración |
| 15 | Freesound: licencias CC0 1.0, CC BY 4.0, CC BY-NC 4.0 y Sampling+ antigua | Cierto | FAQ de Freesound |
| 16 | Freesound 678254 es CC0 | Cierto | Ficha del sonido |
| 17 | Kenney *Interface Sounds*: CC0, 100 sonidos | Cierto | kenney.nl |
| 18 | HDRI de Blender CC0 (Poly Haven) | Cierto | `datafiles/studiolights/world/license.txt` |
| 19 | VCSL CC0, sin contrabajo, trompeta ni acordeón | Cierto según su lista | Página de Versilian y repositorio |
| 20 | Salamander Grand Piano en dominio público desde 2022 | Cierto según su autor; el repositorio SFZ mantiene CC BY 3.0 | Página del autor, repositorio |
| 21 | Safari y Ogg Opus | Contenedor Ogg desde Safari 18.4; `decodeAudioData` irregular; WebM/Opus más fiable | Informes de terceros (no documentación de Apple) |
| 22 | Vídeo con alfa | VP9 con alfa en Chromium y Firefox; Safari necesita HEVC con alfa | Guías de terceros de 2026 |
| 23 | AVIF animada en Safari | Desde 16.1 (macOS Ventura) según caniuse; otras fuentes dicen 16.4–18.2 | PR de caniuse y otras |
| 24 | `_headers` en Workers: valores repetidos se unen con coma; `! Cabecera` la quita | Cierto | Documentación de Cloudflare |
| 25 | AVIF de 10 bits en Safari | **Sin verificar** | Spike S7 |
| 26 | Memoria y decodificación en móvil | **Sin verificar** | Pendiente 8 |

---

## 13. Fuentes

- Blender 5.2.3 LTS instalado (API sondeada con `bpy`); `license.txt` de `datafiles/studiolights/world`.
- [Freesound: preguntas frecuentes (licencias)](https://freesound.org/help/faq/)
- [Freesound 678254: Bank Vault Combination Lock Sound - V6](https://freesound.org/people/Pixeliota/sounds/678254/)
- Búsquedas de Freesound con filtro CC0 (consultadas el 16-12-2026): «combination safe dial», «typewriter bell», «rubber stamp», «tram bell», «foghorn», «rain metal», «coins pouch», «heavy metal door hinge creak».
- [Kenney: Interface Sounds](https://kenney.nl/assets/interface-sounds)
- [SVGO: migración de la v3 a la v4](https://svgo.dev/docs/migrations/migration-from-v3-to-v4/) y [notas de la v4.0.0](https://github.com/svg/svgo/releases/tag/v4.0.0)
- [svgo en npm](https://www.npmjs.com/package/svgo)
- [Cloudflare Workers: cabeceras de archivos estáticos](https://developers.cloudflare.com/workers/static-assets/headers/)
- [Versilian Community Sample Library](https://versilian-studios.com/vcsl/) y [repositorio VCSL](https://github.com/sgossner/VCSL)
- [Salamander Grand Piano (página del autor)](https://rytmenpinne.wordpress.com/sounds-and-such/salamander-grandpiano/) y [repositorio SFZ](https://github.com/sfzinstruments/SalamanderGrandPiano/blob/master/README.md)
- [Safari no decodifica Ogg/Opus (issue de stem-loops)](https://github.com/JDC000000/stem-loops/issues/541) y [sonda real de Opus con MP3 de respaldo (PR de f1-game)](https://github.com/brycejmurrin/f1-game/pull/3729)
- [Opus: compatibilidad de navegadores y contenedores (TestMu)](https://www.testmuai.com/learning-hub/opus-audio-codec-browser-support/)
- [Vídeo transparente en la web en 2026 (Rotato)](https://rotato.app/blog/transparent-videos-for-the-web) y [WebM transparente negro en Safari (exportalpha)](https://exportalpha.com/guides/transparent-webm-safari)
- [caniuse: actualización de AVIF tras Safari 16 (PR #6448)](https://github.com/Fyrd/caniuse/pull/6448)
- Documentos del plan: `arquitectura-decision.md`, `direccion-creativa.md`, `pedagogia-temario.md`.
