# 5. Identidad visual, explicaciones visuales, arte 2D/3D y audio

Este capítulo cuenta cómo se ve, cómo se mueve y cómo suena Revientacajas: la identidad «Esmalte y
pan de oro», los colores exactos de los modos noche y día, las letras, las formas, el único momento
orquestado del juego (la apertura de la caja), las **láminas** que explican Rust con dibujos que se
mueven línea a línea, qué se dibuja en 2D y qué se modela en 3D con Blender, la lista de recursos
que hay que fabricar, el sonido y cuánto puede pesar todo.

Lo escribe la edición del plan maestro en diciembre de 2026 a partir de la dirección creativa
(§3 a §8), la sección de producción de arte y audio, las maquetas y el **canon**, que manda sobre
todas ellas. Cuando una sección decía otra cosa que el canon, aquí ya está corregido y se avisa con
«el canon corrige» y el número del conflicto (Knn).

Marcas que se usan: **[medido]** (ejecutado o medido en el equipo del proyecto), **[verificado]**
(comprobado en la fuente original), **[cálculo]** (cuenta hecha por esta edición),
**[estimación]** (cifra de partida que se ajustará con pruebas) y **[usuario Uxx]** (decisión del
usuario: U01 a U06 ya están tomadas, el 16-12-2026; las demás siguen pendientes).

**Palabras de este capítulo.** Quien aprende Rust desde cero no tiene por qué conocer el vocabulario del diseño gráfico. Estas son
las palabras que más salen.

| Palabra | Qué quiere decir aquí |
|---|---|
| Token de diseño | Un nombre para un color o una medida (`--esmalte`, `--radio-boton`) que usan todas las pantallas. Si cambia el token, cambia todo el juego a la vez. |
| Hex | Forma de escribir un color con seis cifras hexadecimales: `#16332C` es el verde botella del fondo de noche. |
| Contraste, AA y AAA | Cuánto se distingue un texto de su fondo, medido como una razón (por ejemplo, 7,51:1). Las pautas de accesibilidad WCAG piden al menos **4,5:1** para texto normal (nivel AA), **3:1** para bordes y gráficos, y **7:1** para el nivel más exigente (AAA). |
| Modo noche y modo día | Las dos luces del juego. No son dos paletas inventadas por separado: es la misma caja de caudales vista bajo una farola o en un taller a mediodía. |
| SVG | Formato de dibujo vectorial: líneas y formas descritas con números. Se ve nítido a cualquier tamaño y puede cambiar de color con el modo. |
| Render | Imagen que calcula un programa 3D a partir de un modelo, unos materiales y unas luces. |
| Blender | Programa libre de modelado y render 3D. El proyecto usa la versión 5.2.3 LTS. |
| EEVEE y Cycles | Los dos motores de render de Blender. EEVEE es rápido; Cycles simula mejor la luz y los reflejos. |
| Inkscape | Programa libre de dibujo vectorial (SVG). Versión 1.4.2 en el equipo del proyecto. |
| AVIF y WebP | Formatos de imagen comprimida para la web. AVIF pesa menos; WebP es el respaldo para navegadores que no leen AVIF. |
| Fotograma | Cada imagen de una animación. La apertura de la caja tiene 24. |
| Lámina | Explicación visual paso a paso de lo que hace un programa en la memoria. Hay 20 láminas y 69 guiones. |
| Manivela | Los controles para avanzar y retroceder una lámina paso a paso. |
| Opus, WebM y AAC | Formatos de audio comprimido. Opus en contenedor WebM es el principal; AAC es el respaldo. |
| LUFS y dBFS | Medidas de volumen. LUFS mide la sonoridad que percibe el oído; dBFS, el pico máximo de la señal. |
| Movimiento reducido | Ajuste para quien se marea o se distrae con las animaciones: el juego se mueve menos o nada. |

---

## 5.1 La idea en una página

La interfaz entera está hecha con los materiales de una **caja de caudales de los años treinta**:
chapa esmaltada en verde, placas de latón atornilladas, esferas de marfil con números negros,
filetes pintados a pincel con pan de oro. Cada pantalla es la cara de una caja. Y lo memorable es
un solo objeto: **la puerta y su dial**. El dial es el héroe de la portada, el selector de respuestas
en cada reto y el protagonista de la apertura. Todo lo demás es sobrio.

| Portada de noche | Portada de día |
|---|---|
| ![Portada de la maqueta de noche: la puerta de la cámara con 15 pestillos y el dial señalando la opción del menú](plan/maquetas/capturas/portada-noche.png) | ![Portada de la maqueta de día: la misma puerta verde sobre la pared celadón](plan/maquetas/capturas/portada-dia.png) |

> Las capturas de pantalla de este capítulo son de las maquetas HTML del plan, hechas antes del
> canon. Algunos textos que se ven en ellas cambian: «Repasar llaves» pasa a «Repasar ahora», «9 de
> 33» a «9 de 116», el botón de la lámina «Girar la manivela» a «Paso adelante» y, tras fallar,
> «Volver a intentarlo» a «Siguiente rueda» (canon e.6). Los colores, las formas y la composición son
> los definitivos.

| Decisión | Qué se eligió | Por qué |
|---|---|---|
| Identidad | **«Esmalte y pan de oro»**, elegida frente a «Cianotipo del cerrajero» y «Teatro de papel» | Es la única en la que el material de la interfaz es el objeto del juego |
| Modo noche | **Esmalte verde botella** `#16332C` bajo una farola de sodio | Nunca negro puro: el tono más oscuro del juego es un verde |
| Modo día | **Esmalte celadón** `#D8E4DC`, el verde pálido de las máquinas de oficina, en el taller de Ferrán a mediodía | Nunca crema: así se evita el tópico de «papel crema con letra serif» |
| Metales | **Latón** para lo que se pulsa, **pan de oro** para el adorno, **granate** para la alarma y los sellos | Tres metales con tres papeles distintos, no un único color de acento |
| Letras | **Besley** (títulos y placas), **Archivo** (interfaz y lectura), **Recursive** (código y notas a lápiz) y **Atkinson Hyperlegible Next** (lectura fácil) | Todas con licencia libre SIL OFL; cada una sale de la época o del oficio |
| Forma | Un radio de esquina por material y **relieve** teñido de esmalte, nunca sombra gris | Nadie confundirá las pantallas con una plantilla de tarjetas |
| Movimiento | Mecánico: las piezas pesan, frenan en seco y hacen clic. **Un solo momento orquestado**: la apertura, 2,6 s | La emoción se concentra donde el jugador ha ganado algo |
| Explicaciones | **Láminas del Libro de Ferrán**: dibujo técnico en SVG generado por código, sincronizado con el código línea a línea | Tienen que ser exactas, accesibles y cambiar con el modo |
| 2D y 3D | Interfaz, láminas, iconos y personajes en **2D**. Cajas, puertas, escenarios y Ferro en **3D de Blender**, renderizados a imagen. El dial siempre en SVG encima | El 3D da materiales creíbles; el 2D da nitidez, accesibilidad y temas |
| Sonido | Ruidos mecánicos reales (dial, ruedas, pestillos), **jazz negro de salón con color hispano** y música por capas que crece al alinear ruedas. Subtítulos de sonido activados por defecto | El fallo suena a máquina de escribir que llega al final de la línea, no a castigo |
| Peso | Primera pantalla jugable (la primera rueda del prólogo) ≤ 490 KB; arte de la primera pantalla ≤ 60 KB; instalador de Windows ≤ 60 MB | El juego tiene que abrir rápido en un móvil medio y funcionar sin conexión en escritorio |

Tres reglas sostienen todo lo demás:

1. **Audacia en un solo sitio.** El dial es el único objeto con material completo (bisel, esfera,
   mando). El resto son superficies planas de esmalte con relieve.
2. **El color nunca va solo.** Cada estado lleva además una forma, un icono y una palabra. El juego
   se entiende en escala de grises.
3. **El ornamento vive en tres sitios**: la portada (logo y puerta), el estuche de insignias y el
   marco de la apertura. En ningún otro.

[Detalle: resumen de la dirección creativa](plan/secciones/direccion-creativa.md#0-resumen-de-decisiones)

---

## 5.2 Tres direcciones exploradas y por qué «Esmalte y pan de oro»

Antes de elegir se dibujaron tres direcciones completas. Las tres salen del mundo del atraco y del
oficio de cerrajero, y las tres se revisaron contra los *defaults* genéricos que el proyecto
prohíbe (más abajo, en 5.2.6).

### 5.2.1 A. «Esmalte y pan de oro»: la caja de caudales como interfaz

**Concepto.** La interfaz está hecha con los materiales de una caja de caudales de principios del
siglo XX. Cada pantalla es la puerta de una caja.

**Referencias.** Cajas de caudales esmaltadas en verde oscuro o granate, con filetes dorados,
escudos pintados y la placa del fabricante atornillada. La rotulación a pincel y el **fileteado
porteño** de Buenos Aires (Patrimonio Cultural Inmaterial de la UNESCO desde 2015 [verificado]),
usado como disciplina (filete fino, sombra de letra, cinta con lema) y no como recargamiento.
Esferas de manómetros, relojes de estación y diales de radios de válvulas. Autómatas de relojería
del siglo XVIII (de ahí sale el Escribano). Tranvías pintados de verde y marfil.

**Paleta de noche.** Esmalte verde botella `#16332C`, esmalte en relieve `#1F433A`, marfil de
esfera `#F1E8CF`, latón `#E2BC5E`, granate de esmalte `#7A1F2B` y pan de oro `#C9A23F` (solo
adorno).

**Tipografía.** Besley (una Clarendon, la letra de las placas de fabricante), Archivo (grotesca
inspirada en las de finales del XIX) y Recursive (código).

**Pantalla de ejemplo (reto del Puerto).**

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ ╭ placa de latón atornillada ──────────╮                  Monedas 340   Alarmas ● ○ ○  │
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
│   ○ Sí, imprime «oro»                                     │  ╲ │ ╱  │   Ruedas         │
│   ● No: botin ya entregó la llave                         │ ─( ● )─ │   ◉ ◉ ○ ○        │
│   ○ No: falta mut                                         │  ╱ │ ╲  │                  │
│                                                           ╰──dial───╯                  │
│                                   [ Probar combinación ]   [ Pedir pista al Tuerto ]   │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

**Fortalezas.** Sale literalmente del objeto del juego. Los materiales permiten el día y la noche
como **luz distinta sobre el mismo material**. El latón y el dial dan un héroe claro. El filete
aporta identidad hispana y artesanal. Los paneles planos de esmalte dejan el código muy legible.

> Nota de las maquetas: en la versión final, la lámina que acompaña a la pregunta enseña el estado
> **anterior** a la línea clave. El boceto de arriba dibujaba ya la llave movida y regalaba la
> respuesta (maquetas D3).

### 5.2.2 B. «Cianotipo del cerrajero»: la ciudad como plano técnico

**Concepto.** Todo es un plano de patente impreso en cianotipo: líneas blancas sobre azul de Prusia,
cotas, números de figura y anotaciones a lápiz rojo. El código y la memoria se dibujan como láminas
técnicas.

**Referencias.** Dibujos de patentes de cerraduras de 1880 a 1930, el cianotipo como técnica de copia
de planos, los pictogramas Isotype de Otto y Marie Neurath y Gerd Arntz, y el rotulado con plantilla
de delineante.

**Paleta de noche.** Azul de Prusia `#173A63`, blanco tiza `#EAF0F4`, cian de ferroprusiato
`#4F86B8`, lápiz rojo `#D94F3D` y amarillo de papel vegetal `#F3E7A8`. Letras: Big Shoulders
Stencil, IBM Plex Sans e IBM Plex Mono.

**Por qué no.** Riesgo alto de caer en el tópico «azul marino de noche, blanco y un rojo de
acento»; el estilo *blueprint* es habitual en interfaces técnicas genéricas. Pierde la emoción del
atraco: las cajas parecen manuales de instrucciones. Y sus rótulos tipo «FIG. 1» caen en las
etiquetas en mayúsculas que el proyecto evita.

### 5.2.3 C. «Teatro de papel»: Herrumbre como diorama recortado

**Concepto.** La ciudad es un teatro de juguete de cartón: capas recortadas con grosor visible,
ventanas de papel de seda iluminadas por detrás, siluetas al estilo del cine de sombras.

**Referencias.** Teatros de papel del XIX y XX, la animación de siluetas de Lotte Reiniger (*Las
aventuras del príncipe Achmed*, 1926), recortables infantiles y dioramas con luz trasera.

**Paleta de noche.** Azul tinta `#1E2A44`, papel de seda ámbar `#F2B04A`, cartulina granate
`#7B2D3A`, cartón `#B9AE98` y silueta `#22202A`. Letras: Gloock, Nunito y Courier Prime.

**Por qué no.** En cuanto el papel se vuelve crema y los títulos serif, cae en el tópico
«crema, serif y terracota». El código sobre un cartel de papel pelea con la legibilidad. Cada
decorado sería un diorama 3D carísimo. Y el tono se va hacia lo infantil y pierde la comedia negra.

### 5.2.4 Comparativa

Puntuación de 1 (mal) a 5 (muy bien):

| Criterio | A. Esmalte y pan de oro | B. Cianotipo | C. Teatro de papel |
|---|---|---|---|
| Identidad propia del tema (atraco, cerraduras) | **5** | 3 | 3 |
| Legibilidad del código para principiantes | **5** | 4 | 2 |
| Día y noche con sentido | **5** (luz sobre el mismo material) | 3 | 4 |
| Explicaciones visuales | 4 (láminas de Ferrán) | **5** | 3 |
| Coste de producción 2D y 3D | 4 | **5** | 2 |
| Distancia de los *defaults* genéricos | **4** | 2 | 3 |
| Emoción del atraco y humor negro | **5** | 2 | 3 |
| **Total** | **32** | 24 | 20 |

**Elegida: A.** Da un héroe obvio (la puerta y su dial), una razón física para el modo noche y el
modo día, y un repertorio de componentes que nadie confundirá con una plantilla: placas
atornilladas, interruptores de baquelita, pilotos, ruedas de combinación e insignias esmaltadas.

**Lo que se toma de B sin mezclar estilos.** Las explicaciones se dibujan como **láminas del Libro de
Ferrán**: el registro del dibujo técnico (líneas limpias, flechas de cota, anotaciones a lápiz) pero
con la paleta y las letras de A. Dentro del mundo tiene sentido: son los planos del cerrajero.

### 5.2.5 Lo que se corrigió al revisar la propia propuesta

| # | Primera idea | Problema | Cómo quedó |
|---|---|---|---|
| 1 | Fondo de noche casi negro con oro (`#101418` y `#D4A94F`) | Es el tópico «negro con un acento» de manual | Esmalte verde botella y tres metales con papeles distintos |
| 2 | Fondo de día en el marfil de la esfera (`#EFE6CF`) con títulos serif | Es el tópico «crema y serif» | Esmalte celadón `#D8E4DC` |
| 3 | Láminas con latón (dueño), azul (préstamo) y herrumbre (préstamo mutable) | En la simulación de daltonismo, latón y herrumbre quedaban a una distancia de color ΔE de solo 6: indistinguibles | El dueño pasa a un color neutro (marfil o tinta) y **la forma** codifica el estado |
| 4 | Mayúsculas espaciadas heredadas del juego de terminal | Etiquetas en mayúsculas espaciadas: tópico | Solo en la placa del fabricante de cada caja, «FERRÁN Y CÍA.» |
| 5 | Letra monoespaciada en etiquetas pequeñas | Tópico | Monoespaciada solo para código |
| 6 | Un mismo radio de esquina para todo | Parece plantilla | Radios por material |
| 7 | Filete dorado por todas partes | Recargado | Solo en portada, estuche y apertura |
| 8 | Placas de bronce oscuro de día | En la muestra en pantalla, el modo día parecía marrón | Las placas son de latón claro en los dos modos; el bronce queda para lo interactivo |
| 9 | Fondo gris para la opción elegida | Ensuciaba el modo día | Superficie elevada con borde de latón de 2 px y el punto relleno |

### 5.2.6 Tópicos visuales que se evitan y cómo

La lista de *defaults* prohibidos del encargo se revisó pantalla a pantalla (dirección §3.A, UX §8 y
la autocrítica de las maquetas):

| Tópico | Dónde aparecía el riesgo | Corrección |
|---|---|---|
| Fondo crema, letra serif y acento terracota | Fichas de papel (Escribano, telegramas, chuleta) y el primer modo día | El papel es esmalte claro con textura al 4 %; el sello es granate de esmalte; el título de la ficha es una frase llana en Archivo |
| Fondo casi negro con un único acento de neón | La paleta provisional de la arquitectura (`#141A2E` con `#E29BE8` para `&mut`), anulada por el canon (K49) | Esmalte verde y tres metales; `&mut` en naranja herrumbre con contorno doble |
| Maquetación de periódico: filetes y esquinas rectas | El expediente (hoja de la Jefatura con renglones) | Renglones como textura al 4 %; métricas separadas por espacio |
| Kit de tarjetas iguales con la misma sombra gris | Partidas, paradas, insignias, llavero, carrito, expediente | Partidas como casilleros de una pared; plano como línea de tranvía; insignias en un estuche con huecos; llavero en anillas por parada; carrito como filas de una caja de herramientas |
| Etiquetas en mayúsculas espaciadas sobre cada título | Panel de resultado («1. LA RESPUESTA») y placa del fabricante | Subtítulos en minúscula de frase; mayúsculas solo en la placa diegética |
| Metadatos separados con «·» | Un diagrama interno | Frases («El Puerto. Caja fuerte 2. Rueda 4») o líneas propias |
| «PALABRA — fragmento» en títulos | «Ficha del Escribano — E0382» | Título llano y sello aparte; títulos de ventana con punto («El Puerto. Revientacajas») |
| Monoespaciada para etiquetas | Teclas de atajo, cifras del HUD, números de taquilla | Archivo con cifras tabulares; Recursive solo para código y nombres de variables |
| Flechas «→» en botones | «Pista →», «◀ Anterior» | Ningún botón lleva flechas tipográficas; «Paso adelante» lleva el icono de la manivela |
| Degradados decorativos | Fondos, botones | Solo el brillo del latón (material), el cono de linterna (informa) y la luz de sodio de la apertura |
| Brillo que recorre la pantalla mientras carga | Estado de carga | Huecos grabados estáticos |
| Confeti o celebración genérica | Insignias, caja abierta | La celebración es mecánica y del mundo: la cerca cae, los pestillos se retiran, la insignia se clava en el terciopelo |
| Audacia repartida | Plano, llavero, expediente | Son estáticos: las llaves no se balancean, el tranvía no cruza la pantalla, la lluvia de la portada solo se oye |

[Detalle: las tres direcciones](plan/secciones/direccion-creativa.md#3-tres-direcciones-visuales-y-la-elegida)
y [revisión de UX contra los tópicos](plan/secciones/ux-pantallas-y-componentes.md#8-revisión-contra-los-defaults-genéricos)

---

## 5.3 Color: los tokens completos de los modos noche y día

### 5.3.1 Cómo se leen estas tablas

- Cada color tiene **un nombre** (el token) y **dos valores**: uno de noche («Esmalte de noche», la
  caja en la calle bajo una farola de sodio) y otro de día («Esmalte de oficina», la misma caja en el
  taller a mediodía).
- El contraste se calcula con la fórmula de luminancia relativa de las WCAG 2.x sobre las **tres
  superficies** donde puede aparecer un texto: `esmalte` (fondo), `esmalte-alto` (paneles) y
  `pizarra` (código y láminas). Las cifras de la dirección creativa se han recalculado para este
  capítulo y coinciden [cálculo].
- Umbrales: **4,5:1** texto normal (AA), **3:1** bordes, iconos y gráficos, **7:1** nivel AAA. El
  texto principal del juego supera 7:1 en los dos modos (compromiso del canon d.16).

### 5.3.2 Superficies

| Token | Noche | Día | Para qué |
|---|---|---|---|
| `esmalte` | `#16332C` esmalte verde botella | `#D8E4DC` esmalte celadón | Fondo general |
| `esmalte-alto` | `#1F433A` esmalte en relieve | `#EEF4EF` esmalte claro | Paneles, placas y superficies elevadas |
| `pizarra` | `#0F2621` cristal ahumado | `#F6F9F4` cristal de vitrina | Ventanilla de código y láminas |
| `linea-actual` | `#1F3E34` | `#E8EFD9` | Fondo de la línea de código que se está ejecutando |
| `granate` (superficie) | `#7A1F2B` (marfil encima: 8,35:1) | `#8B2A36` (blanco cálido `#FFFBF0` encima: 8,18:1) | Alarma y sellos |
| `sombra` | `#04100D`, siempre con transparencia | `#13281F`, siempre con transparencia | Relieve (5.5.3) |

### 5.3.3 Texto, acentos y bordes

Contraste sobre `esmalte` / `esmalte-alto` / `pizarra`:

| Token | Noche | Contraste noche | Día | Contraste día | Uso y nivel |
|---|---|---|---|---|---|
| `texto` | `#F1E8CF` marfil | 11,13 / 8,94 / 13,02 | `#13281F` tinta verde | 11,88 / 13,93 / 14,64 | Texto principal. AAA |
| `texto-tenue` | `#BCC2AC` | 7,42 / 5,96 / 8,68 | `#3D584D` | 5,94 / 6,97 / 7,32 | Texto secundario. AA |
| `laton` | `#E2BC5E` latón pulido | 7,51 / 6,03 / 8,78 | `#7A5A10` bronce envejecido | 4,87 / 5,71 / 6,00 | Acento interactivo: botón principal, foco, progreso, enlaces. AA en los dos modos (4,5:1 o más). Regla de diseño: de día, el bronce no se usa en el texto `t-nota` de 14 px |
| `granate-texto` | `#EC979E` (granate claro) | 6,14 / 4,94 / 7,19 | `#8B2A36` | 6,47 / 7,58 / 7,97 | Avisos de alarma en texto. AA. El `granate` del canon (`#7A1F2B` de noche) es una superficie: como texto sobre el esmalte no se lee [medido en S8] |
| `borde` | `#8C9C72` | 4,61 / 3,70 / 5,39 | `#5F7368` | 3,88 / 4,55 / 4,78 | Bordes de campos y paneles (no es texto: basta 3:1) |

| Pareja fija | Noche | Día |
|---|---|---|
| `sobre-laton` (texto del botón principal) | `#16332C` sobre latón: 7,51:1 | `#FFFBF0` sobre bronce: 6,16:1 |
| `placa` y `sobre-placa` (placas de latón) | `#E2BC5E` con `#16332C`: 7,51:1 | `#E2BC5E` con `#13281F`: 8,58:1 |
| `granate` y `sobre-granate` (botón de alarma y sellos) | `#7A1F2B` con `#F1E8CF`: 8,35:1 | `#8B2A36` con `#FFFBF0`: 8,18:1 [medido en S8] |
| Texto sobre `linea-actual` | Marfil 9,56:1; tenue 6,37:1 | Tinta 13,16:1 |
| Anillo de foco de latón | 6,03 a 8,78:1 según la superficie | 4,87 a 6,00:1 |

> **El latón de las placas no cambia con la luz.** De día, lo que se pulsa (enlaces, foco, botón
> principal) pasa a bronce `#7A5A10` porque necesita contraste sobre fondo claro. Pero las placas
> son objetos de latón y el latón es el mismo bajo cualquier luz: siguen siendo `#E2BC5E` con texto
> oscuro. Una primera versión con placas de bronce se veía marrón y apagada. La placa no es un
> control, así que no necesita 3:1 contra el fondo; su borde lo marca el relieve.

### 5.3.4 Colores semánticos: siempre con forma y palabra

Nunca dependen solo del color. **Éxito**: círculo con ✓. **Error**: octógono con ✕. **Aviso**:
triángulo con !. **Información**: cuadrado redondeado con i.

| Rol | Noche (sobre `esmalte`) | Fondo suave de noche (color encima / marfil encima) | Día (sobre `esmalte`) | Fondo suave de día (color encima) | En el mundo |
|---|---|---|---|---|---|
| Éxito | `#86E0A8` (8,58) | `#1D4C3B` (6,16 / 8,00) | `#1B6E41` (4,79) | `#D2EDDB` (5,03) | Piloto verde, sello «Conforme» |
| Error | `#FF9A8F` (6,65) | `#4B2329` (6,54 / 10,93) | `#A8231B` (5,49) | `#F7DAD6` (5,46) | Piloto rojo, ficha de rechazo |
| Aviso | `#F6A957` (6,95) | `#4A3519` (5,91 / 9,47) | `#8A4B00` (5,20) | `#F6E4C6` (5,45) | Nota al margen a lápiz |
| Información | `#8CC8FF` (7,66) | `#1C3A52` (6,65 / 9,67) | `#1D5A94` (5,46) | `#D7E6F4` (5,61) | Telegrama |

De día, la tinta sobre cualquiera de los fondos suaves da entre 11,81 y 12,49:1.

Los semánticos se usan casi siempre sobre su propio fondo suave, no sobre el esmalte: `cargo xtask
tokens` comprueba **las dos medidas**. El margen más pequeño de todo el tema es el error naranja de
daltonismo de día (5.3.9), con 4,58:1 sobre su fondo [medido en S8].

### 5.3.5 Estados de la memoria en las láminas

Codifican quién tiene un valor y cómo. Se probaron con simulación de daltonismo (matrices de Machado
y colaboradores, 2009, severidad completa): la distancia de color entre dueño, préstamo compartido y
préstamo mutable es de 30 o más en visión normal, deuteranopía, protanopía y tritanopía [verificado
con script]. Además, **cada estado tiene forma propia**, así que la lámina se entiende en escala de
grises. Las láminas se dibujan siempre sobre `pizarra`.

| Estado | Token | Noche (sobre `pizarra`) | Día (sobre `pizarra`) | Forma obligatoria | Icono | En Herrumbre |
|---|---|---|---|---|---|---|
| Dueño | `--mem-dueno` | `#F1E8CF` (13,02) | `#13281F` (14,64) | Contorno **sólido** grueso, relleno | Llave patentada | Tiene la llave |
| Préstamo compartido `&` | `--mem-compartido` | `#8CC8FF` (8,96) | `#1D5A94` (6,72) | Contorno **discontinuo** | Ojo | Pase de visita |
| Préstamo mutable `&mut` | `--mem-mutable` | `#F4975A` (7,14) | `#A4470F` (5,67) | Contorno **doble** | **Llave inglesa** | Pase de obra |
| Movido | `--mem-movido` | `#7E918A` (4,78) | `#6F8078` (3,93) | **Rayado** diagonal y sello «Movido» | Gancho vacío | Llave entregada |
| Liberado (*drop*) | `--mem-movido` | Contorno punteado `#7E918A` | Contorno punteado `#6F8078` | Solo contorno, sin relleno | Taquilla abierta y vacía | Taquilla vaciada |

¿Por qué naranja herrumbre para `&mut`? Porque en Herrumbre lo que se modifica se oxida: es un guiño
que ayuda a recordar, y el par azul y naranja es el más robusto para el daltonismo. El canon fija los
nombres `--mem-*` (los `--c-dueno` de la arquitectura quedan anulados, K72).

### 5.3.6 Colores del código

**El código no usa los colores que significan algo en otra parte** **[canon K87]**. El azul y el
naranja (y sus tonos cercanos) quedan solo para `&` y `&mut` (5.3.5); el rojo y el rosado, para el
error; el latón, para lo que se pulsa. Una primera versión pintaba los tipos en el mismo azul que el
pase de visita: en `fn guardar(maletin: String)`, justo el caso en que el valor se **mueve**,
`String` salía del color de «prestado». Por eso el resaltado es sobrio: todo usa `texto` y las
categorías se distinguen por peso, cursiva y fuente. El único color propio de la sintaxis es el gris
de lápiz de los comentarios. K87 vale para **las fichas del código**, no para los marcos: el contorno
discontinuo de latón de las zonas editables (CMP-15) marca lo que se puede tocar, que es justo lo que
significa el latón. Siempre sobre `pizarra`. Contraste y distancias calculados con el
script de 4.15.7 [cálculo]:

| Elemento | Noche | Contraste | Día | Contraste | Estilo |
|---|---|---|---|---|---|
| Texto | `texto` `#F1E8CF` | 13,02 | `texto` `#13281F` | 14,64 | Recursive monoespaciada, peso 400 |
| Palabra clave (`let`, `fn`, `mut`, `match`) | `texto` | 13,02 | `texto` | 14,64 | Peso 600 |
| Tipo (`String`, `u32`, `Option`) | `texto` | 13,02 | `texto` | 14,64 | Peso 500 |
| Cadena (`"oro"`) | `texto` | 13,02 | `texto` | 14,64 | Cursiva |
| Número (`250`) | `texto` | 13,02 | `texto` | 14,64 | Cifras tabulares |
| Macro (`println!`) | `texto` | 13,02 | `texto` | 14,64 | Peso 500; el `!` siempre visible |
| *Lifetime* (`'a`) | `texto` | 13,02 | `texto` | 14,64 | Cursiva con subrayado punteado (la cinta de tiempo de las láminas lo explica) |
| Comentario | Gris de lápiz `#C4C8C8` | 9,43 | Gris de lápiz `#4A4A40` | 8,43 | Recursive **informal**: parece escrito a lápiz por Ferrán |

Distancias del gris de lápiz [cálculo, CIEDE2000 y matrices de Machado y colaboradores]: de noche,
18,7 o más frente a cada color reservado (`--mem-*`, semánticos y `--laton`) en visión normal y
16,8 o más frente a los `--mem-*` en las tres visiones simuladas; de día, 20,2 y 18,2. Un gris
legible de noche no llega a 20 frente al latón y al verde de éxito; lo compensa la fuente informal,
que ningún otro elemento usa. `cargo xtask tokens` lo comprueba en cada cambio (6.5.8).
| Línea en ejecución | Fondo `#1F3E34` | Marfil 9,56 | Fondo `#E8EFD9` | Tinta 13,16 | Flecha de latón en el margen |
| Error | Subrayado ondulado `#FF9A8F` | | Subrayado ondulado `#A8231B` | | Además, marca ✕ en el margen |

### 5.3.7 Materiales de los objetos

Las maquetas añadieron cinco materiales que la dirección no fijaba; el canon los acepta (d.13).
Igual que las placas, los objetos conservan su color con cualquier luz.

| Token | Día | Noche | Para qué | Contraste comprobado |
|---|---|---|---|---|
| `--terciopelo` | `#1E463B` | `#12302A` | Forro del estuche de insignias: oscuro también de día, como un joyero sobre la mesa | Marfil encima: 8,62 (día) y 11,60 (noche) |
| `--terciopelo-hueco` | `#6E9184` | `#5E7F73` | Silueta de la insignia que falta | 3,03 y 3,21 sobre el terciopelo |
| `--hierro` | `#5D6A64` | `#7D8A84` | Pestillo echado | 4,33 y 3,78 sobre `esmalte` |
| `--marfil-esfera` | `#F1E8CF` | `#F1E8CF` | Esfera del dial | Tinta `#13281F` encima: 12,72 [cálculo]; aguja de bronce `#7A5A10`: 5,21 |
| `--baquelita` | `#2B231E` | `#2B231E` | Placa de los interruptores | Su borde de 2 px (`borde`) da el 3:1 frente al fondo |

La puerta de la portada también conserva su esmalte verde de día (con luz de día: degradado de
`#6E9C8C` a `#244539`), mientras la pared es celadón (maquetas D6).

### 5.3.8 Colores solo decorativos

Nunca para texto ni para dar información.

| Nombre | Hex | Dónde | Nota |
|---|---|---|---|
| Pan de oro | `#C9A23F` | Filetes, logo, insignias de pan de oro | 5,65:1 sobre el esmalte de noche, pero no se usa como texto |
| Herrumbre | `#B4532A` | Manchas de óxido, el rastro del Palanca, llaves oxidadas | 2,73:1 de noche: por eso el óxido del llavero va siempre con **textura granulada y texto** |
| Cardenillo | `#5E9C8A` | Pátina de cobre en farolas y tejados | |
| Luz de sodio | `#F6C66B` | Luz de las farolas, pestillos retirados y la luz que sale de la caja al abrirse | |

### 5.3.9 Variantes de accesibilidad

**Contraste alto** (ajuste «Contraste alto»: Como el sistema, Sí o No). Sin texturas, bordes de
2 px y sin superficies intermedias.

| | Fondo | Texto | Acento |
|---|---|---|---|
| Noche | `#0C221C` | `#FFFFFF` (16,65:1) | `#FFD866` (12,10:1) |
| Día | `#FFFFFF` | `#06140F` (18,84:1) | `#5A3E00` (9,89:1) |

**Colores para daltonismo** (ajuste con tres valores: No, Rojo y verde, Azul y amarillo; K64). Los
iconos y formas ya hacen el trabajo, pero «Rojo y verde» cambia además los semánticos. Ninguno
puede coincidir con un `--mem-*` **[canon K88]**: el éxito pasa a marfil o tinta con el círculo ✓
(en vez del azul del pase de visita) y el error naranja se usa **solo fuera de las láminas**; dentro
de ellas, en este modo, el error se dibuja con el octógono en el color del texto, para no
confundirse con el pase de obra. Contraste sobre `esmalte` / `esmalte-alto` / `pizarra`:

| Rol | Noche | Día |
|---|---|---|
| Éxito | Marfil `#F1E8CF` con el círculo ✓ (11,13 / 8,94 / 13,02) | Tinta `#13281F` con el círculo ✓ (11,88 / 13,93 / 14,64) |
| Error (fuera de las láminas) | `#F4975A` (6,10 / 4,90 / 7,14) | `#A4470F` (4,60 / 5,40 / 5,67) |
| Aviso | `#F2D35B` (9,23 / 7,41 / 10,80) | `#6E5A00` (5,14 / 6,02 / 6,33) |
| Información | Marfil `#F1E8CF` | Tinta `#13281F` |

«Azul y amarillo» (para la tritanopía) solo se ofrecerá cuando su paleta esté diseñada y verificada;
hasta entonces el ajuste muestra dos valores.

![Plano de la maqueta de día con colores para daltonismo y contraste alto](plan/maquetas/capturas/plano-daltonismo-dia.png)

### 5.3.10 Esmaltes alternativos del mercado

El Tuerto vende dos «esmaltes de la interfaz» como cosmético (canon b.4). No cambian nada más que
las tres superficies; el texto, el latón y los bordes siguen cumpliendo [cálculo]:

| Esmalte | Modo | `esmalte` / `esmalte-alto` / `pizarra` | Texto encima | Latón o bronce encima | Borde encima |
|---|---|---|---|---|---|
| «Azul telégrafo» | Noche | `#172C3D` / `#203A50` / `#0F2130` | Marfil: 11,74 / 9,64 / 13,42 | Latón: 7,92 / 6,50 / 9,05 | 4,86 / 3,99 / 5,56 |
| «Gris acero» | Día | `#DCE2E4` / `#F0F3F4` / `#F7F9FA` | Tinta: 11,87 / 13,94 / 14,72 | Bronce: 4,86 / 5,71 / 6,03 | 3,88 / 4,55 / 4,80 |

### 5.3.11 Cómo cambia el modo en el código

El funcionamiento completo del modo en la interfaz (los cuatro valores, el arranque sin destello, lo
que cambia y lo que no, y las variantes de contraste y daltonismo) está en el capítulo 4, apartado
[4.14](#414-modo-noche-y-modo-día). Aquí se recoge lo que toca a los tokens y a los materiales.

- El modo de color va en el atributo **`data-tema="noche"`** o **`data-tema="dia"`** de `<html>`; los
  esmaltes alternativos, en **`data-esmalte`** con la clave `aspecto.esmalte` (canon K51). Un script
  externo muy pequeño (`tema-inicial.js`, unas 60 líneas, 6.5.8) lo pone **antes de pintar** la primera
  pantalla, leyendo los ajustes guardados (`rc.ajustes.v1`), así nunca hay un destello del modo
  equivocado [medido en S8].
- El ajuste **Modo de color** tiene cuatro valores (K54): **Como el sistema** (por defecto), **Según
  la hora** (el día empieza a las 8:00 y la noche a las 20:00, ajustables), **Noche** y **Día**.
- Cada color se escribe **una sola vez** con la función CSS `light-dark(día, noche)` (Baseline desde
  mayo de 2024 [verificado]), como ya hacen las maquetas: así «Como el sistema» funciona incluso antes
  de que cargue el JavaScript y no hay dos bloques de valores que mantener. Tiene un límite: los tokens
  se resuelven en `:root`, donde se declaran, así que un panel con `color-scheme: dark` dentro de una
  página de día **sigue con los colores de día**. Una maqueta o un muestrario que quiera los dos modos
  a la vez necesita un `iframe` o capturas; el muestrario usa el conmutador [verificado en S11].
- Los tokens nacen en un único archivo `tokens.toml` que genera el CSS del juego y lo leen también
  los guiones de Blender: un cambio de hex llega a la interfaz y a los materiales 3D a la vez.
- Al cambiar de modo, los colores se funden en **400 ms**, como una lámpara que se enciende despacio
  (sin fundido con movimiento «Mínimas»), y suena un interruptor de pared de porcelana. En Ajustes,
  la vista previa es en vivo.

```css
/* app/src/lib/tema/tokens.css (generado desde tokens.toml; extracto) */
:root {
  color-scheme: light dark;                    /* sin atributo manda el sistema */
  --esmalte:     light-dark(#D8E4DC, #16332C);
  --pizarra:     light-dark(#F6F9F4, #0F2621);
  --texto:       light-dark(#13281F, #F1E8CF);
  --laton:       light-dark(#7A5A10, #E2BC5E);
  --mem-mutable: light-dark(#A4470F, #F4975A);
  --placa: #E2BC5E;                            /* el latón de las placas no cambia con la luz */
}
:root[data-tema="noche"] { color-scheme: dark; }
:root[data-tema="dia"]   { color-scheme: light; }
/* Esmalte comprado en el mercado (nombre del valor, de ejemplo) */
:root[data-tema="noche"][data-esmalte="azul-telegrafo"] {
  --esmalte: #172C3D; --esmalte-alto: #203A50; --pizarra: #0F2130;
}
```

La prueba de que la idea funciona: el mismo dial y la misma caja, con los mismos materiales, bajo
las dos luces.

![Prueba 2D sobre 3D: la caja fuerte con el dial SVG encima, de noche y de día, junto a una pregunta y los iconos de muestra](plan/arte/pruebas/prueba-2d_captura.png)

| Reto de noche | Reto de día |
|---|---|
| ![Pantalla de reto de la maqueta, modo noche](plan/maquetas/capturas/reto-pregunta-noche.png) | ![Pantalla de reto de la maqueta, modo día](plan/maquetas/capturas/reto-pregunta-dia.png) |

[Detalle: color en la dirección creativa](plan/secciones/direccion-creativa.md#41-color),
[tokens canónicos](plan/canon.md#d13-paleta-tipografía-forma-y-movimiento) y
[materiales de las maquetas](plan/secciones/maquetas.md#23-materiales-nuevos-todos-con-contraste-comprobado)

---

## 5.4 Tipografía

### 5.4.1 Cuatro familias, cada una con su papel

Todas tienen licencia **SIL Open Font License** (libre, también para uso comercial) y están en
Google Fonts; ejes y diseñadores comprobados en los archivos `METADATA.pb` del repositorio
`google/fonts` [verificado]. El juego las sirve desde su propio dominio en `woff2` con subconjunto
latino, nunca desde un servicio externo. Las fuentes provisionales de la arquitectura (Big Shoulders
Stencil y Atkinson Hyperlegible Mono) quedan anuladas (K50).

| Familia | Diseño | Ejes variables | Papel | Por qué esta |
|---|---|---|---|---|
| **Besley** | Owen Earl | Peso de 400 a 900, con cursiva | Títulos, placas, nombres de distrito, logo secundario, números del dial | Es una Clarendon: la letra de las placas de fabricante y de los rótulos de las cajas de caudales. Tiene peso para «grabarse» en latón |
| **Archivo** | Omnibus-Type (fundición de Buenos Aires) | Anchura de 62 a 125, peso de 100 a 900, con cursiva | Toda la interfaz y la lectura: el plan del Jefe, explicaciones, botones, HUD | Grotesca inspirada en las de finales del XIX, de la época del mundo. El eje de anchura la estrecha para el HUD sin cambiar de familia. Muy buena con tildes, `ñ`, `¿` y `¡` |
| **Recursive** | Arrow Type (Stephen Nixon) | `MONO` 0 a 1, `CASL` 0 a 1, peso de 300 a 1000, inclinación, cursiva | Código (`MONO 1`, `CASL 0`), comentarios del código (`MONO 1`, `CASL 1`) y notas a lápiz de las láminas (`MONO 0`, `CASL 1`) | Una sola familia para el código y para la «letra a mano» sin perder el ancho fijo. Los comentarios parecen escritos a lápiz por Ferrán |
| **Atkinson Hyperlegible Next** | Braille Institute y colaboradores | Peso de 200 a 800, con cursiva | Sustituye a Archivo si el jugador elige **Fuente: Atkinson Hyperlegible Next** en Lectura | Diseñada para baja visión: distingue al máximo letras parecidas (`Il1`, `O0`, `rn` y `m`) |

### 5.4.2 Reglas

- **Ligaduras de código desactivadas.** Quien empieza tiene que ver `=>` y `!=` tal como los teclea.
- **Cero distinguible: con barra.** En Recursive, la característica `zero` da el cero con barra
  (`zero.slash`) y `ss10`, con punto (`zero.dotted`) [verificado en S11]. No se activa desde el CSS:
  `font-variant-numeric` no se suma, y el `tabular-nums` de los números lo quitaría justo donde hace
  falta. Por eso el guion que recorta la fuente deja `zero.slash` como glifo del `0`; cambiarlo por el
  punto es una línea de ese guion.
- **Cifras tabulares** (todas del mismo ancho) en el HUD y en las cuentas del botín, para que los
  números no bailen al cambiar.
- **Sin mayúsculas espaciadas** en la interfaz. La única excepción es la placa del fabricante de cada
  caja, «FERRÁN Y CÍA.», que es parte del mundo.
- **Cursiva** solo para términos en inglés la primera vez que aparecen (*ownership*, *borrowing*) y
  para acotaciones de escena. Hoy no se sirve ninguna cursiva de verdad: el navegador inclina la
  redonda. La de Archivo (unos 35 KB) y la de Besley (unos 40 KB, para el logo secundario) no caben en
  los 90 KB de la primera pantalla [medido en S11], y no se cargan: basta la inclinada [usuario rev. 1.7].
- **Carga de las fuentes** [verificado en S11]. `font-display: swap` en las tres, y precarga de Archivo
  y Besley en `app.html`. Al abrir sin caché se ve un instante la fuente de respaldo.
- **Comillas angulares** «» para citas y diálogos, como ya hace el juego de terminal.
- **Licencias.** Se incluye el `OFL.txt` de cada familia junto a los archivos. Antes de recortar una
  fuente a un subconjunto se revisa si su licencia reserva el nombre.

### 5.4.3 Escala

Basada en la escala clásica de *The Elements of Typographic Style*. Tamaños en píxeles al 100 %;
el ajuste **Tamaño del texto** los multiplica en siete pasos: **90, 100, 110, 125, 150, 175 y
200 %** (variable `--escala-texto` de 0,9 a 2,0; canon K53).

| Token | Tamaño / interlínea | Familia y ajustes | Uso |
|---|---|---|---|
| `t-placa` | 72 / 76 | Besley 800 | Portada y nombre del distrito en la apertura. Rara vez |
| `t-titulo-1` | 48 / 52 | Besley 700 | Nombre del distrito en el plan del Jefe |
| `t-titulo-2` | 36 / 42 | Besley 700 | Título de pantalla (Insignias, Ajustes) |
| `t-titulo-3` | 24 / 30 | Besley 600 | Nombre de la caja, título de la ficha del Escribano |
| `t-subtitulo` | 21 / 28 | Archivo 600, anchura 100 | Preguntas del reto, subtítulos |
| `t-cuerpo` | 18 / 28 | Archivo 400, anchura 100 | **Texto base**: el plan del Jefe, explicaciones, opciones |
| `t-cuerpo-s` | 16 / 24 | Archivo 400 | Texto secundario, ayudas |
| `t-hud` | 16 / 20 | Archivo 600, anchura 75, cifras tabulares | Monedas, contadores |
| `t-nota` | 14 / 20 | Archivo 500 | Pies de lámina. **Nunca menos de 14 px** |
| `t-codigo` | 18 / 28 | Recursive `MONO 1`, `CASL 0`, peso 420 | Código de los retos |
| `t-codigo-s` | 16 / 24 | Igual | Código dentro de láminas y fichas |
| `t-lapiz` | 16 / 22 | Recursive `MONO 0`, `CASL 1`, peso 500 | Anotaciones a mano en las láminas |

**La fuente del código va recortada** [medido en S11]. Recursive solo cabe en sus 40 KB (39,0) con
`MONO 1` fijo, peso de 420 a 600, un juego de caracteres propio del código y sin cursiva de verdad: las
cadenas y los *lifetimes* salen inclinados por el navegador. Con la cursiva de verdad serían unos 52 KB.
Las **notas a lápiz** (`t-lapiz`) quedan fuera de ese archivo: van en otro de unos 22 KB [medido en S11],
que se carga con la primera lámina que las use [usuario rev. 1.7] (6.12.1).

**Quién aplica la escala** [medido en S8]. `--escala-texto` cambia el `font-size` de `<html>` y todo lo
que está en `rem` crece con él. Nadie más multiplica por ella: hacerlo en un componente duplica el
aumento (al 200 %, el código salía al 400 %).

**Medida (largo de línea).** El código se diseña para **60 caracteres** a 18 px (los retos avisan
desde 61 columnas y fallan en la validación desde 73). Las explicaciones, como mucho **64
caracteres** por línea con el ajuste «Ancho de los párrafos: Estrecho» (80 con «Amplio»); la
interfaz general, 72. Todo alineado a la izquierda y nunca justificado: los huecos irregulares
dificultan la lectura en pantalla.

**Texto grande.** Con el 125 % o más (los pasos de 4.13.5), las pantallas densas pasan a una sola columna (las maquetas lo
hacen con el atributo `data-texto-grande`; en Svelte se hará con *container queries*). Con el texto
al 200 % y la ventana a 320 px de ancho no se pierde nada (WCAG 1.4.4 y 1.4.10).

**Palabras largas** [medido en S8]. Al 200 % y con 390 px de ancho, una palabra larga no cabe. El cuerpo
usa `overflow-wrap: break-word` y `hyphens: auto` (con `lang="es"`); los títulos, `overflow-wrap:
anywhere`, que también cuenta dentro de las filas flexibles. En las pantallas de prueba, estas reglas y
`flex-wrap` han bastado, sin `data-texto-grande`.

![Lámina de la maqueta con el texto al 150 %: la pantalla pasa a una columna](plan/maquetas/capturas/lamina-texto-150-dia.png)

[Detalle: tipografía](plan/secciones/direccion-creativa.md#42-tipografía)

---

## 5.5 Espacio, forma y relieve

### 5.5.1 Espaciado, rejilla y la anatomía de «la puerta»

**Escala de espacio** (base de 4 px): `esp-1` 4, `esp-2` 8, `esp-3` 12, `esp-4` 16, `esp-5` 24,
`esp-6` 32, `esp-7` 48, `esp-8` 64 y `esp-9` 96 px.

**Zonas que se pulsan:** como mínimo 44 × 44 px (56 px con el ajuste «Tamaño de las zonas que se
pulsan»).

**Concepto de maquetación: «la puerta».** Cada pantalla se lee como la cara de una caja de caudales:
arriba, **la placa** (dónde estás); en el centro, **la ventanilla** (el código) y **la lámina** (el
mecanismo); abajo, **el dial y las ruedas** (tu respuesta y tu progreso). Todo va alineado a la
izquierda salvo el dial, el único elemento centrado en su columna, porque es el héroe.

```
┌──────────────────────── la puerta (radio 20 px, relieve «puerta») ────────────────────────┐
│ ▛ placa: dónde estás (h1 real, latón con chaflán y dos tornillos)        HUD: monedas,     │
│                                                                           pilotos          │
│ ┌ ventanilla (7 columnas, radio 12) ──────────┐ ┌ lámina (5 columnas, radio 12) ────────┐  │
│ │ el código, texto real, línea actual          │ │ el mecanismo visible, paso a paso      │  │
│ └──────────────────────────────────────────────┘ └────────────────────────────────────────┘  │
│  la pregunta y las opciones                              ( dial )  centrado: el héroe       │
│  [ botón principal de latón ]  [ botón de esmalte ]       ruedas: «Ruedas alineadas: 2 de 4»│
└────────────────────────────────────────────────────────────────────────────────────────────┘
```

| Ancho | Rejilla | En la pantalla de reto |
|---|---|---|
| Escritorio (1280 px o más) | 12 columnas, medianil de 24 px, margen de 48 px | Código en 7 columnas, lámina en 5 |
| Tableta (de 768 a 1279 px) | 8 columnas | La lámina va debajo del código |
| Móvil (menos de 768 px) | Una columna | La lámina pasa a una pestaña «Lámina»; la manivela queda pegada abajo |

### 5.5.2 Radios por material

No hay un radio único: cada material tiene el suyo y eso comunica jerarquía sin necesidad de
etiquetas.

| Token | Valor | Material | Dónde |
|---|---|---|---|
| `radio-puerta` | 20 px | Chapa de la puerta de la caja | Panel principal de cada pantalla |
| `radio-ventanilla` | 12 px | Marco del cristal | Ventanilla de código, lámina |
| `radio-boton` | 8 px | Tecla de latón | Botones |
| `radio-campo` | 6 px | Hueco grabado | Campos de texto, huecos de «rellena el código» |
| `radio-ficha` | 4 px | Ficha de papel | Fichas de pistas, etiquetas de tipo, ficha del Escribano |
| Placa | 0, con esquinas **achaflanadas** de 6 px (`clip-path`) y dos tornillos | Placa de latón | Cabeceras, nombre de la caja |
| Etiqueta de equipaje | Un extremo cortado y un ojal con cordel | Cartón | Glosario y ayudas emergentes |
| Círculo | 50 % | Metal redondo | Dial, pilotos, insignias |

### 5.5.3 Relieve y sombras

Nada de sombra gris difusa. La elevación se expresa como **relieve físico**: lo que sobresale tiene
un canto de luz arriba y el grosor de la chapa abajo; lo grabado, al revés. Las sombras se tiñen del
color del esmalte.

```css
/* Noche */
--sombra-color: 4 16 13;                                   /* #04100D */
--relieve-1: inset 0 1px 0 rgb(255 255 240 / .10),         /* canto de luz */
             0 2px 0 rgb(var(--sombra-color) / .55),       /* grosor de la chapa */
             0 8px 16px -8px rgb(var(--sombra-color) / .60);
--grabado:   inset 0 2px 3px rgb(var(--sombra-color) / .55),
             inset 0 -1px 0 rgb(255 255 240 / .06);
--puerta:    inset 0 1px 0 rgb(255 255 240 / .08),
             0 24px 48px -24px rgb(var(--sombra-color) / .70);

/* Día */
--sombra-color: 19 40 31;                                  /* #13281F */
--relieve-1: inset 0 1px 0 rgb(255 255 255 / .70),
             0 2px 0 rgb(var(--sombra-color) / .18),
             0 8px 16px -8px rgb(var(--sombra-color) / .22);
--grabado:   inset 0 2px 3px rgb(var(--sombra-color) / .16),
             inset 0 -1px 0 rgb(255 255 255 / .60);
--puerta:    inset 0 1px 0 rgb(255 255 255 / .60),
             0 24px 48px -24px rgb(var(--sombra-color) / .28);
```

| Nivel | Qué es | Ejemplos |
|---|---|---|
| Grabado (−1) | Hueco en la chapa | Campos de texto, huecos del código, raíl de los reguladores, huecos de carga |
| Plano (0) | Esmalte | Fondo |
| Relieve 1 | Pieza atornillada | Botones, placas, interruptores |
| Puerta (2) | La cara de la caja | Panel principal |
| Ficha (3) | Papel encima de todo | Ficha del Escribano, etiquetas de ayuda |

**Foco de teclado.** Anillo de latón de 3 px separado 2 px del elemento
(`outline: 3px solid var(--laton); outline-offset: 2px`). Siempre visible con `:focus-visible`,
nunca animado y nunca eliminado. Dentro del estuche de insignias usa el latón claro `#E2BC5E` también
de día (7,82 y 5,81:1 sobre el terciopelo).

### 5.5.4 Texturas

| Textura | Dónde | Intensidad máxima | Técnica | Peso |
|---|---|---|---|---|
| Micrograno de esmalte | Fondos y paneles | 3 % de luminancia | Tesela PNG de 256 px en escala de grises (se tiñe con `mix-blend-mode`) o `feTurbulence` en SVG | ≤ 12 KB |
| Latón cepillado | Solo piezas de latón: botones, placas, dial | 6 % | Bandas en un `<pattern>` SVG | ≤ 2 KB |
| Papel | Fichas del Escribano, telegramas, etiquetas, retratos | 4 % | Tesela PNG de 256 px | ≤ 12 KB |
| Pan de oro craquelado | Solo filetes y logo | Decorativa | Dentro del SVG del ornamento | Incluido |

Ninguna textura toca el área del código. Todas se apagan con «Contraste alto» o con el ajuste
«Texturas: No».

[Detalle: espaciado y maquetación](plan/secciones/direccion-creativa.md#43-espaciado-y-maquetación),
[radios](plan/secciones/direccion-creativa.md#44-radios-por-material) y
[relieve](plan/secciones/direccion-creativa.md#45-relieve-y-sombras)

---

## 5.6 Iconos, ilustración y componentes firmados

### 5.6.1 Iconos «grabados en latón»

Iconos de línea dibujados en una rejilla de 24 px: trazo de 1,75 px, extremos rectos, uniones
redondeadas. Los rellenos se sugieren con un **rayado interior de dos líneas**, como un grabado. Dos
tamaños, 20 y 24 px. Se dibujan en SVG con `currentColor`, así que toman el color del texto y
cambian con el modo sin tocar el archivo. Los botones principales siempre llevan texto; un icono
solo puede ir sin texto si tiene nombre accesible y ayuda emergente.

```
 0    2    4    6    8   10   12   14   16   18   20   22  24
 ┌────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┐ 0
 │       zona segura: de 2 a 22 (20 × 20)                    │
 │  ┌─────────────────────────────────────────────────┐      │ 2
 │  │  trazo de 1,75; extremos rectos; uniones redondas│     │
 │  │  «relleno» = rayado de dos líneas de 1 px         │     │
 │  └─────────────────────────────────────────────────┘      │ 22
 └──────────────────────────────────────────────────────────┘ 24
```

**Los ocho ya dibujados** en la prueba de arte (archivos en `plan/arte/svg/iconos/`). Aquí se ven en
negro porque el archivo usa `currentColor` y el visor de Markdown no le da color; en el juego toman
el marfil de noche o la tinta de día.

| Icono | Archivo | Significa |
|---|---|---|
| ![Llave patentada](plan/arte/svg/iconos/llave-patentada.svg) | `llave-patentada` | Dueño (*ownership*), llavero |
| ![Pase de visita: un ojo](plan/arte/svg/iconos/pase-visita.svg) | `pase-visita` | Préstamo compartido `&` |
| ![Pase de obra: una llave inglesa](plan/arte/svg/iconos/pase-obra.svg) | `pase-obra` | Préstamo mutable `&mut` |
| ![Gancho vacío](plan/arte/svg/iconos/gancho-vacio.svg) | `gancho-vacio` | Valor movido |
| ![Dial](plan/arte/svg/iconos/dial.svg) | `dial` | Selector de respuesta |
| ![Manivela de tres radios](plan/arte/svg/iconos/manivela.svg) | `manivela` | «Girar la manivela» (apertura) y «Paso adelante» (lámina) |
| ![Luna](plan/arte/svg/iconos/luna.svg) | `luna` | Modo noche |
| ![Sol](plan/arte/svg/iconos/sol.svg) | `sol` | Modo día |

**El juego completo: 70 iconos** en un único `iconos.svg` con un `<symbol>` por icono (≤ 15 KB para
todo el juego, con caché de un año). Agrupados por uso, con los nombres ya corregidos por el canon:

| Grupo | Iconos (identificador `IC` y archivo) | Prioridad |
|---|---|---|
| Memoria y láminas | IC01 `llave-patentada`, IC02 `pase-visita`, IC03 `pase-obra`, IC04 `gancho-vacio`, IC05 `taquilla`, IC06 `taquilla-abierta` (liberado), IC07 `fotocopia` (`Copy`), IC08 `taquilla-gemela` (dos taquillas y un relojito, sin llave: `clone()`), IC09 `sello`, IC10 `maletin`, IC11 `sobre` (`Option`), IC12 `telegrama` (`Result`) | MVP (IC11 e IC12 en la 1.0) |
| La cerradura | IC13 `dial`, IC14 `rueda`, IC15 `pestillo`, IC16 `manivela`, IC32 `campana` (alarma), IC33 `piloto`, IC34 `monedas` | MVP |
| Manivela de la lámina | IC17 `paso-atras`, IC18 `paso-adelante`, IC19 `hasta-el-final`, IC20 `al-principio`, IC21 `reproducir` y `pausar`, IC22 `ver-como-tabla` | MVP (IC21 en la 1.0) |
| Pistas del Tuerto | IC23 `estetoscopio` (pista 1), IC24 `rayos-x` (pista 2), IC25 `chuleta`, un papel doblado (pista 3), IC26 `silenciador` (si la combinación falla, no se enciende piloto) | MVP. El canon quita las alternativas «linterna» y «ganzúa» (K02): la linterna es solo de la inspectora |
| El Escribano y el Libro | IC27 `lupa` (ver el mensaje original de `rustc`), IC28 `libro`, IC29 `enlace-externo`, IC30 `compilar` (engranaje con pluma, escritorio), IC31 `ensayo` (`#[test]`) | MVP (IC30 e IC31 en la 1.0) |
| Navegación y progreso | IC35 `insignia`, IC36 `llavero`, IC37 `cuaderno`, IC38 `plano`, IC39 `tranvia`, IC40 `ciudad`, IC41 `portada`, IC53 `atras`, IC54 `cerrar`, IC55 `ayuda`, IC60 `candado-cerrado` y `candado-abierto`, IC70 `oxido` | MVP (IC40 e IC70 en la 1.0) |
| Ajustes | IC42 `ajustes`, IC43 `luna`, IC44 `sol`, IC45 «Como el sistema» (mitad luna, mitad sol), IC46 `altavoz` y `altavoz-silencio`, IC47 `nota-musical`, IC48 `subtitulos`, IC49 `texto` («Aa» dibujado), IC50 `movimiento`, IC51 `contraste`, IC52 `daltonismo` | MVP |
| Semánticos | IC56 `informacion` (i en cuadrado), IC57 `aviso` (! en triángulo), IC58 `exito` (✓ en círculo), IC59 `error` (✕ en octógono) | MVP |
| Datos y utilidades | IC61 `reiniciar` (solo «Volver a intentarlo» en la última rueda de una caja), IC62 `exportar` e `importar`, IC63 `borrar`, IC64 `copiar`, IC65 `teclado`, IC66 `pantalla-completa`, IC67 `descargar`, IC68 `taller`, IC69 `ferro` | MVP (IC64 a IC66, IC68 e IC69 en la 1.0) |

Falta un icono para «Según la hora» (el cuarto valor del modo de color que añadió el canon): se
propone un reloj de estación con media luna y medio sol.

### 5.6.2 Estilo de ilustración

**Personajes (2D): «retrato de rotulista».** Formas planas con los colores de la paleta, una sola
línea de contorno en tinta verde oscura (2,5 px a tamaño normal), luz en dos tonos (lado de farola en
ámbar, lado de sombra en verde esmalte) y grano fino de papel. Proporciones estilizadas, unas 6,5
cabezas. Seis expresiones por personaje: neutral, contento, preocupado, sorprendido, pensativo y
serio. Sin degradados salvo el brillo del latón. **Prueba de silueta:** se rellenan en negro; si dos
personajes se confunden, se rediseñan. De noche, el lado iluminado del retrato es ámbar de farola;
de día, luz fría de ventana (capas `luz` y `sombra` teñidas por modo).

| Personaje | Aspecto | Color firma | Piezas | Prioridad |
|---|---|---|---|---|
| El jugador (alias, por defecto «Gato») | Silueta con gorra o sombrero, bufanda y guantes; rostro poco detallado. Tres siluetas sin género marcado y un pañuelo (4 lisos gratis: Latón por defecto, Granate, Azul telégrafo y Cardenillo; K12) | El de su pañuelo | 3 siluetas | MVP |
| El Jefe (Aurelio Ferrán) | Unos 65 años, abrigo largo verde botella, bastón con empuñadura de latón en forma de llave, guantes que no se quita, reloj de bolsillo | Esmalte profundo y latón | Busto con 6 expresiones; cuerpo entero para el giro final | MVP |
| Reme («la Telegrafista») | Gafas redondas, auriculares de telegrafista al cuello, mono de trabajo, lápiz en la oreja | Azul telégrafo | Busto con 6 expresiones | MVP |
| El Tuerto | Parche en un ojo y lupa de joyero en el otro, chaleco de mil bolsillos, carrito que se despliega como una caja de herramientas | Granate | Busto con 6 expresiones y el carrito | MVP |
| El Escribano (`rustc`) | Busto de autómata con cara de porcelana esmaltada marfil, ojos de cristal y pluma de latón, tras un ventanuco | Marfil de porcelana y latón | Leyendo, aprobando, rechazando | MVP |
| El Palanca | Grande, tirantes, chaqueta de cuadros, palanqueta al hombro; lo que toca acaba con manchas de óxido | Herrumbre | 6 expresiones (2 en el MVP) | MVP con 2 expresiones (K77) |
| La inspectora Montero | Gabardina gris azulada, sombrero, placa, cuaderno y linterna. Su firma en pantalla: **un cono de luz de linterna** sobre la línea del pánico | Gris azulado y luz de linterna | 6 expresiones (2 en el MVP) y el cono | MVP con 2 expresiones (K77) |
| Ferro | Cangrejo de cuerda de latón, guiño a Ferris (la mascota de Rust, en dominio público CC0 [verificado]) pero con diseño propio | Latón | Render 3D convertido en sprites: andar de lado (8 fotogramas), señalar (4), celebrar (6) | MVP |

Quién dibuja los personajes es la decisión **[usuario U08]**: la recomendación es que agentes
dibujen los SVG con este estilo y el usuario los retoque en Inkscape para el MVP. Las imágenes
generadas por IA no entran en los recursos finales **[usuario U10]**.

**Escenarios y objetos (3D): «vitrina esmaltada».** Objetos en miniatura de una vitrina de museo
(5.9.3), con una línea de contorno fina en tinta para convivir con los personajes 2D.

**Láminas (2D generadas por código).** Dibujo técnico limpio: líneas de 1,5 px, flechas de cota,
letra Archivo y anotaciones en Recursive informal. Ningún adorno. Fondo `pizarra`.

**Ornamento (fileteado).** Solo en tres sitios: logo y portada, estuche de insignias y marco de la
apertura. Filete de doble línea (una gruesa de pan de oro y una fina de sombra), volutas simétricas
en las esquinas y una cinta con lema. El lema de la portada: «Las cajas no se fuerzan: se
entienden».

**Logo.** Letras dibujadas a mano en Inkscape: «Revientacajas» con sombra de rotulista y relleno de
pan de oro; «el golpe del siglo» en Besley cursiva. Variantes horizontal, apilada, de una tinta y
reducida. **Icono de la aplicación:** un dial con una bocallave en el centro.

### 5.6.3 Componentes firmados

Son los objetos que dan personalidad a la interfaz. Cada uno tiene una forma equivalente en texto
para el lector de pantalla.

| Componente | Qué es | Estados | Texto equivalente |
|---|---|---|---|
| **Dial** | Selector y eco de la respuesta: las opciones son un grupo de botones de opción normal y el dial gira en saltos de trinquete para apuntar a la elegida. Bisel de latón, esfera de marfil con 100 marcas y números cada 10, mando con aguja «cabeza de gallo» como los selectores de radio. En «¿Compila?», dos sectores: el lado es el primer paso y la posición, el segundo | 2 a 6 posiciones, foco, confirmado | El propio grupo de opciones |
| **Ruedas** | Progreso dentro de una caja (de 4 a 6 ruedas; el componente admite de 3 a 10). Al acertar, la muesca se alinea bajo la cerca, como en una cerradura de combinación de verdad | Desalineada, alineada, actual («ahora», aro discontinuo) | «Ruedas alineadas: 2 de 4» |
| **Pilotos** | Lámparas de estado con forma propia: círculo vacío (apagado), círculo verde, triángulo ámbar, octógono rojo | Apagado, verde, ámbar, rojo | «Alarmas: 1 de 3» |
| **Pestillos** | Progreso global: los 15 de la cámara del Banco, con el concepto grabado. Echado: el pasador de hierro llena el cerradero. Retirado: hueco abierto del que sale luz de sodio. Retirado y dorado: todas las llaves del distrito pulidas alguna vez | Echado, retirado, retirado y dorado | «4 de 15 pestillos retirados» |
| **Llavero** | Una llave por concepto (148), en un aro por parada. **Talla**: en bruto, tallada (1 a 3 dientes), pulida, consolidada. **Óxido**, aparte: leve, medio o fuerte (herrumbre con textura y texto). Estrellita permanente «estuvo pulida» (canon K66) | 4 tallas × 3 óxidos y la marca | «Préstamos: tallada, 2 dientes. Óxido leve.» |
| **Placa** | Cabecera de latón atornillada con chaflán | Normal | Es un encabezado real (`h1` o `h2`) |
| **Interruptor de baquelita** | Palanca que pasa de marfil a latón, con la palabra «Encendido» o «Apagado» al lado | Encendido, apagado, foco, deshabilitado | `role="switch"` con su estado |
| **Regulador** | Deslizador con mando moleteado de radio y raíl grabado relleno de latón | Valor, foco | Valor en texto al lado |
| **Teclas de opción** | Grupo de opciones: la elegida es superficie elevada con borde de latón de 2 px y punto relleno | Elegida, foco, encima | Botones de opción reales |
| **Etiqueta de equipaje** | Ayuda emergente del glosario, con ojal y cordel | Abierta con el foco o el ratón | `aria-describedby` |
| **Ventanilla de código** | Panel del código: números de línea, flecha de latón en la línea actual, subrayado ondulado de error, notas al margen | Lectura, hueco editable, línea actual, error | Código como texto real, nunca imagen |
| **Lámina** | Panel del mecanismo con su manivela | Paso a paso | Narración y vista de tabla |
| **Ficha del Escribano** | Papel encima de todo (radio 4, grano de papel) | Conforme, rechazo, nota al margen | Región `aria-live="polite"` |
| **Sello de goma** | Doble filete, ligeramente girado: «Movido», «Conforme», «Simplificado», «No compila», «Así lo lee el Escribano» | | Texto real dentro del sello |
| **Insignia** | Insignia de solapa esmaltada (*cloisonné*) | Bloqueada (hueco con silueta y condición), secreta, con progreso, conseguida | Nombre y condición en texto |
| **Conmutador de modo** | Dos teclas con icono, «Noche» y «Día», en la cabecera | | Botones con nombre |

![El dial de la interfaz exportado por Inkscape a 512 px desde el SVG generado por script](plan/arte/pruebas/dial_inkscape_512.png)

El dial de arriba sale de `plan/arte/svg/interfaz/dial.svg`, generado por el guion
`generar_svg.py` (5,8 KB sin comprimir) y exportado por Inkscape en 0,9 s [medido].

### 5.6.4 Insignias: el estuche, los metales y las formas

Las insignias (en el código, `logro`) se clavan en un **estuche de terciopelo verde** con su fecha y
su lugar. El catálogo canónico tiene **118** (sistemas §6): **12** activas en el MVP, **40** en la
alfa y las 118 en la 1.0 (K47). Lo que el jugador ve es el **metal**, nunca un porcentaje de
jugadores que la tienen: el juego no compara a nadie con otras personas, y los datos de uso, que
solo comparte quien quiere [usuario U04], no representan a todos; un porcentaje sacado de ellos
engañaría (maquetas D13) **[canon K112]**. Sirven, eso sí, para revisar por dentro la rareza
estimada del catálogo (6.11.6), sin enseñarla nunca.

| Metal | Para qué | Cuántas |
|---|---|---|
| Hierro | Primeros pasos y hábitos comunes | 43 |
| Latón | Distritos y hábitos sostenidos | 45 |
| Plata | Maestría | 20 |
| Pan de oro | Secretas (7), las dos del final (`el_golpe_del_siglo` y `la_siguiente_caja`) y `trabajo_de_orfebre` | 10 |

**El metal no va solo en el color** **[canon K104]**. El latón (`#E2BC5E`) y el pan de oro (`#C9A23F`)
son dorados casi iguales, y la regla 2 de 5.1 dice que el color nunca va solo. Cada metal lleva una
**marca en el aro**, que se repite en el resumen por metal del estuche, en el aviso y en la ficha:

| Metal | Marca en el aro | Icono en el resumen |
|---|---|---|
| Hierro | Aro liso | Círculo liso |
| Latón | Un filete | Círculo con un filete |
| Plata | Aro moleteado (estrías finas) | Círculo moleteado |
| Pan de oro | Doble filete con una estrella | Estrella con doble filete |

En la ficha de una insignia, la rareza no se dibuja como una fila de pastillas con la elegida
resaltada (parecía un grupo de botones de opción que no se podía pulsar): es una línea de texto con
el icono del metal, por ejemplo «Plata: maestría».

| Forma en el estuche | Categorías |
|---|---|
| Escudo | Aprendizaje: distritos (18), «Del golpe» en el estuche |
| Círculo | Hábitos de quien aprende, maestría, perseverancia, exploración, curiosidad y coleccionismo («De oficio», «De maestría», «De aguante», «De calle», «De mirón» y «De colección» en el estuche, 3.10.2) |
| Rombo | Secretas (7) |

- **Conseguida:** aro de metal con su degradado, campo de esmalte (verde en las de distrito, granate o
  azul telégrafo en las demás), filete interior, emblema grabado y un único brillo.
- **Bloqueada:** hueco hundido en el terciopelo con la silueta de su forma; dice la condición, sin
  sorpresas.
- **Secreta:** hueco con «?» y el texto «Insignia secreta: sigue jugando.».
- **Con progreso:** barra pequeña y «6 de 10» bajo el nombre.
- Cada insignia es un SVG con el dibujo central (≤ 3 KB); el marco, el metal y el estado los pone el
  componente. Hacen falta 118 dibujos centrales para la 1.0.

| Estuche de noche | Estuche de día |
|---|---|
| ![Estuche de insignias de la maqueta, de noche](plan/maquetas/capturas/logros-noche.png) | ![Estuche de insignias de la maqueta, de día, con una insignia a medias](plan/maquetas/capturas/logros-dia.png) |

> Las capturas son de la maqueta, que todavía muestra su catálogo provisional de 33 insignias y el
> rótulo «la más rara». El canon manda rehacerla con los 118 nombres de sistemas y sin hablar de
> rareza (canon e.6).

[Detalle: iconografía](plan/secciones/direccion-creativa.md#46-iconografía),
[ilustración](plan/secciones/direccion-creativa.md#47-estilo-de-ilustración),
[componentes firmados](plan/secciones/direccion-creativa.md#49-componentes-firmados) y
[juego completo de iconos](plan/secciones/arte-y-audio-produccion.md#24-iconos-juego-completo)

---

## 5.7 Movimiento

### 5.7.1 Principios

1. **Un solo momento orquestado: la apertura.** Todo lo demás se mueve poco.
2. **El movimiento responde a lo que haces.** Pulsar, elegir, alinear, abrir. Nada se mueve «porque
   sí» al cargar una pantalla.
3. **El movimiento es mecánico.** Las piezas tienen peso: arrancan despacio, frenan en seco, hacen
   clic. Nada flota ni rebota como la goma.
4. **El movimiento explica.** En las láminas se mueve exactamente lo que cambia en la memoria.
5. **Nada parpadea más de dos veces por segundo** (las WCAG ponen el límite en tres; el juego deja
   margen). La alarma nunca inunda la pantalla de rojo.

### 5.7.2 Duraciones y curvas

| Token | Valor | Para qué |
|---|---|---|
| `--dur-instante` | 80 ms | Pulsar |
| `--dur-rapida` | 120 ms | Luz, interruptores |
| `--dur-base` | 200 ms | Fichas, etiquetas |
| `--dur-media` | 320 ms | Piezas de la lámina, relleno de barras |
| `--dur-lenta` | 480 ms | Cambios de pantalla |
| `--dur-escena` | 2600 ms | La apertura completa |
| `--curva-salida` | `cubic-bezier(0.2, 0.8, 0.2, 1)` | Llega y frena suave |
| `--curva-entrada` | `cubic-bezier(0.4, 0, 1, 1)` | Se va acelerando |
| `--curva-mecanica` | `cubic-bezier(0.5, 0, 0.1, 1)` | Pieza pesada: arranca lenta y frena en seco |
| Trinquete del dial | `steps(n, end)`, 150 ms por posición | Un diente por marca de la esfera (3,6°) |

### 5.7.3 Microinteracciones

| Acción | Respuesta | Duración y curva | Sonido |
|---|---|---|---|
| Pasar el ratón por un botón | El latón se ilumina un 6 %, sin desplazarse | 120 ms, salida | Ninguno |
| Pulsar un botón | Se hunde 1 px y pierde el grosor de la sombra | 80 ms | Tecla de baquelita (opcional) |
| Foco de teclado | Aparece el anillo de latón | Instantáneo | Ninguno |
| Elegir una opción | El dial gira a esa posición en saltos de trinquete por el camino corto; la luz del mando no gira (solo giran marcas, números y mando) | 150 ms por salto | Tic por salto |
| Respuesta correcta | La rueda gira hasta alinear la muesca; el piloto se enciende en verde | 240 ms, mecánica | Clic de rueda |
| Respuesta incorrecta | El piloto rojo late **dos veces** y aparece la ficha. **Sin sacudidas de pantalla** | 2 latidos de **500 ms** (K58); ficha 200 ms | Campanilla de fin de línea de máquina de escribir |
| Alarma general (tercer piloto) | El piloto rojo late **tres veces** y suena la alarma. Nada inunda la pantalla | 3 latidos de 500 ms | Campanilla de recepción doble en las cajas normales; en la caja del distrito, timbre (o campanilla suave, o solo visual, según el ajuste) |
| Interruptor | La palanca cambia de lado | 120 ms, salida | Clic doble |
| Cambiar de modo | Fundido de colores, como una lámpara | 400 ms | Interruptor de pared |
| Abrir una ficha o etiqueta | Fundido y desplazamiento de 12 px desde su origen (el ventanuco, el término) | 200 ms, salida | Papel |
| Ferro va a señalar algo | Camina de lado hasta el objetivo y levanta la pinza | 600 ms | Clic-clic de cuerda |
| Paso de la lámina | La línea actual se desplaza; en la lámina solo se mueve lo que cambia (la llave viaja) | 160 ms la línea, 320 ms la llave | Tic de manivela |
| Barras de progreso | Se rellenan solo tras una acción del jugador | 320 ms | Ninguno |
| Contar monedas | La cifra sube | 600 ms, salida | Monedas en la bolsa |
| Insignia conseguida | Escala de 0,9 a 1 y un único destello del metal | 160 ms y 400 ms | Alfiler en terciopelo y tres notas de trompeta con sordina |

### 5.7.4 La apertura: el único momento orquestado

**Qué es.** Cuando el jugador alinea la última rueda de una caja, aparece el botón **Girar la
manivela**. Al pulsarlo, la caja se abre. Es una acción suya, no una sorpresa. Dura **2,6 s** en la
caja del distrito y en la cámara final, y unos **0,8 s** en las demás cajas, para no cansar. **Se
puede saltar** en cualquier momento con un clic, Espacio, Escape o cualquier tecla (botón «Saltar la
animación»), y el juego pasa directamente al estado final (K59).

| Tiempo | Qué pasa | Sonido |
|---|---|---|
| 0 ms | El botón se hunde 1 px | Tecla de baquelita |
| 0 a 400 ms | El dial gira hasta el cero en tres saltos de trinquete | Tres clics |
| 400 a 700 ms | A través del cristal se ven las ruedas alineadas; la cerca cae 4 px en las muescas | «Clac» grave |
| 700 a 1300 ms | Los pestillos se retiran uno a uno, 120 ms entre cada uno; cada pestillo lleva grabado el concepto que lo abrió | Tic, tic, tic metálicos |
| 1300 a 2100 ms | La puerta se abre (24 fotogramas renderizados en 3D). Sale **luz de sodio** `#F6C66B`: toda la interfaz se calienta un poco con una luz radial suave y el Escribano estampa «Conforme» | Bisagra pesada, aire, sello |
| 2100 a 2600 ms | Aparece el botín y las monedas del HUD cuentan hacia arriba; si hay insignia, se clava en su sitio | Monedas en la bolsa; alfiler en terciopelo |
| Después | Resumen de la caja: qué conceptos has usado y qué llaves se han tallado | Pad cálido de vibráfono |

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

**Cómo se construye.** Solo el tramo de la puerta es una secuencia 3D; lo demás lo hacen el SVG y el
CSS, que son ligeros y nítidos.

```
 0 ms ─────── 400 ─────── 700 ──────────────── 1300 ────────────────── 2100 ───── 2600
 │ dial SVG:     │ cerca (capa  │ pestillos (capas    │ fotogramas 01 a 24   │ monedas,
 │ 3 saltos      │ 3D ART-T04   │ ART-T04, CSS, 120 ms│ (canvas) + luz de    │ insignia
 │ de trinquete  │ 4 px)        │ cada uno)           │ sodio (CSS radial)   │ (CSS)
 └ el dial SVG se oculta justo cuando se pinta el fotograma 01, que ya trae el dial 3D
   en la misma posición (cero arriba)
```

**La hoja de contactos real.** La caja fuerte de prueba, modelada y renderizada en Blender 5.2
(fotogramas 1, 6, 10, 14, 18 y 24 de la secuencia de noche, con fondo transparente). La puerta gira
105° sobre la bisagra con la curva mecánica y la luz interior sube de 0 a 55 W. Los 24 fotogramas a
960 × 1200 px tardaron **60 s** en renderizarse (2,5 s cada uno) [medido].

![Hoja de contactos de la apertura de la caja fuerte: seis fotogramas de la puerta abriéndose y la luz de sodio saliendo del interior, con lingotes en la balda](plan/arte/pruebas/apertura_hoja_contactos.jpg)

**Por qué una imagen por fotograma.** Se midieron nueve formas de servir la secuencia (24
fotogramas de noche, con transparencia salvo donde se dice):

| Variante | Peso a 2x (960 × 1200) | Peso a 1x (480 × 600) | Transparencia en Safari | Control (saltar, sincronizar, ir al final) | Memoria al reproducir |
|---|---|---|---|---|---|
| **Imagen por fotograma, AVIF** | **493 KB** (la definitiva, 458 de noche y 456 de día, 5.10.10) | **226 KB** | Sí | Total | 4,4 MiB por fotograma decodificado a 2x |
| Imagen por fotograma, WebP | 746 KB (la definitiva, 775 y 874) | 336 KB (344 y 351) | Sí | Total | Igual |
| Hoja de sprites AVIF (6 × 4) | 448 KB | 203 KB | Sí | Total | **105 MiB** decodificada a 2x (27,6 megapíxeles) |
| Hoja de sprites WebP | 710 KB | 303 KB | Sí | Total | Igual |
| AVIF animada | 157 KB | 73 KB | Sí | **Ninguno**: no se puede pausar ni saber en qué fotograma va | Baja |
| WebP animada | 625 KB | 262 KB | Sí | Ninguno | Baja |
| Vídeo WebM VP9 con transparencia | 187 KB | 79 KB | **No** (Safari pinta la transparencia en negro) | Bueno | Baja |
| Vídeo MP4 AV1 sin transparencia | 131 KB | 55 KB | No aplica | Bueno | Baja, pero el fondo queda «horneado» y no casa con el contraste alto |
| Vídeo MP4 H.264 sin transparencia | 162 KB | 64 KB | No aplica | Bueno | Igual |

**Decisión: 24 imágenes sueltas en AVIF, con WebP de respaldo, pintadas en un `<canvas>`** (el canon
la acepta, K75). Funciona igual en todos los motores de navegador y en la aplicación de escritorio,
conserva la transparencia y da control total: «Saltar la animación» pinta el fotograma 24 al
momento, «Reducidas» lo pinta con un fundido de 200 ms, «Mínimas» lo pinta sin más y la versión
corta tendrá una **secuencia propia** [usuario rev. 1.7]: los fotogramas 1 a 5 de la completa no sirven,
porque con la curva exacta la puerta sale muy despacio y en el 5 solo ha girado unos 6,6° (52° en el 9)
[medido en S6]. Cabe en los 800 ms del canon (d.13) y se renderiza con la misma receta, cámara y luces
(5.10.9). Cuántos fotogramas lleva y cuánto pesa se miden al hacerla (A303), y ese peso entra entonces
en 6.12.1; mientras tanto se usan los fotogramas 1 a 5. Se sincroniza con el sonido de la bisagra usando el reloj del audio.
El coste (458 KB de noche y 456 de día, a 2x) se paga una vez por tipo de caja y modo, con caché de un
año, y se descarga mientras el jugador resuelve la caja. Tener listos los 24 fotogramas a 2x tarda de 78
a 307 ms en Chromium y Firefox, en el equipo del proyecto [medido en S6]; en un móvil medio hay que
suponer de 3 a 5 veces más [sin verificar en móvil].

**El respaldo WebP hace falta** (el WebKit de Playwright para Windows no lee AVIF), pero a 2x pesa 775 y
874 KB. Por eso el presupuesto de ≤ 500 KB **se mide en AVIF** [medido en S6].

En el código, un módulo `app/src/lib/caja/apertura.ts` prepara los fotogramas al entrar en la
caja: los pide **todos a la vez**, con prioridad baja, y decodifica cada uno al llegar con
`createImageBitmap` (uno detrás de otro se sumarían las esperas de la red). Cuando los tiene, pinta el
01 una vez en el lienzo oculto, para calentarlo. Después los pinta según el reloj del audio y libera
cada imagen al terminar. La luz de sodio va en su propia capa (`will-change: opacity`) [medido en S6].
La carpeta se llama `caja/` y no `boveda/`: el canon quita «bóveda» también del código (K73).

**Reglas de reproducción.**

- 2x solo si la pantalla tiene densidad 1,5 o más **y** el equipo declara 4 GB de memoria o más; si
  no, 1x (226 KB y 26 MiB decodificada). Plan B si un móvil se queda sin memoria: decodificar en
  anillo, seis fotogramas por delante.
- El lienzo lleva `aria-hidden="true"`: la apertura no contiene información esencial. Su resultado se
  anuncia una sola vez en texto («Caja abierta. Botín: 120 monedas.»).
- **La cámara final** del Banco Central tiene su propia secuencia: 36 fotogramas, los 15 pestillos y
  una puerta redonda, a 1440 × 900 (≤ 1,4 MB, se ve una sola vez en el juego).
- Ajuste **La apertura**: «Completa en las cajas del distrito» (por defecto), «Siempre corta» o «Solo
  el resultado».

**Lo que enseñó la secuencia de prueba.** La luz interior a 140 W quemaba el fondo de la caja (55 W
bastan). Los pestillos que asomaban por el canto se leían como bisagras de más con la puerta cerrada
(ahora van al ras). Con la cámara ortográfica, la puerta que se abre hacia el espectador se ve algo
plana: para la producción se probará una cámara de 85 a 135 mm solo para la apertura, recalculando
dónde cae el dial.

### 5.7.5 Movimiento reducido

El ajuste **Animaciones** tiene cuatro valores: Como el sistema (por defecto: si el sistema pide
menos movimiento, empieza en Reducidas [usuario rev. 1.7]), Completas, Reducidas y Mínimas. En el código, el atributo
`data-movimiento` vale `completo`, `reducido` o `ninguno`, y en pantalla se rotulan Completas,
Reducidas y Mínimas (K52).

| Elemento | Completas | Reducidas | Mínimas |
|---|---|---|---|
| Apertura | Secuencia completa | Fundido de 200 ms al estado abierto, un solo «clac», luz cálida instantánea | Cambio directo al estado abierto |
| Dial | Gira en saltos | Salta a la posición sin girar | Salta |
| Ruedas | Giran hasta alinearse | Cambian de estado con fundido de 120 ms | Cambio directo |
| Ferro | Camina hasta el objetivo | Aparece junto al objetivo | Un marco de latón rodea el objetivo |
| Lámina paso a paso | La llave viaja por un camino (320 ms) | La llave aparece en su sitio nuevo con fundido de 120 ms | Cambio directo |
| Halo de lo que cambió en la lámina | Fijo | Fijo | **Fijo** (el halo no es movimiento: es la información de qué cambió; K60) |
| Fichas y etiquetas | Fundido y desplazamiento | Solo fundido de 120 ms | Aparecen |
| Monedas | Cuentan | Valor final directo | Valor final |
| Fondos con profundidad (paralaje) | Activos | Desactivados | Desactivados |
| Pilotos | Laten (2 o 3 latidos de 500 ms) | Fijos en rojo, con texto | Fijos en rojo, con texto |
| Cambio de modo | Fundido de 400 ms | Fundido de 120 ms | Cambio directo |

Además hay ajustes sueltos en Movimiento: **Profundidad en los fondos**, **Ferro camina** y
**Pilotos que laten** (Sí por defecto; No con Reducidas en fondos y pilotos), y **Láminas: Paso a
paso o Avanzan solas**, con velocidad de 0,5× a 2×.

![Lámina de la maqueta con movimiento reducido, paso 6: el aviso del Escribano aparece sin desplazamientos](plan/maquetas/capturas/lamina-reducido-dia.png)

### 5.7.6 Lo que no se anima nunca

El texto mientras se lee (el efecto de máquina de escribir, si se usa en algún diálogo, se puede
apagar y un clic lo muestra entero), el código, el anillo de foco, la entrada de cada pantalla (nada
de secciones que aparecen deslizándose) y la lista de opciones.

[Detalle: lenguaje de movimiento](plan/secciones/direccion-creativa.md#5-lenguaje-de-movimiento),
[la apertura en producción](plan/secciones/arte-y-audio-produccion.md#313-la-apertura-fotogramas-formato-y-reproducción)
y [movimiento reducido](plan/secciones/direccion-creativa.md#55-movimiento-reducido)

---

## 5.8 Explicaciones visuales: las láminas

Las láminas son la mitad del juego. Son los planos que dibujó Ferrán de sus propias cerraduras: se
ven junto al código, avanzan línea a línea con la **manivela** y usan siempre los mismos objetos
para los mismos conceptos. Responden al pilar «Lo invisible se ve»: la cerradura es de cristal y
dentro se ven moverse la memoria, los dueños, los préstamos y los tipos.

### 5.8.1 Qué es una lámina y dónde aparece

Una **lámina** es un tema visual (por ejemplo, «Mover, copiar y clonar»). Un **guion** es el uso de
esa lámina con un programa concreto, escrito paso a paso. Hay **20 láminas** (L00 a L19) y **69
guiones**; las dos cifras son correctas porque miden cosas distintas (K28).

| Dónde | Cómo se ve la lámina |
|---|---|
| El plan del Jefe | Ilustra el concepto del distrito con un ejemplo mínimo |
| Durante el reto | Según la dificultad: en **Aprendiz**, visible siempre hasta la línea anterior a la decisiva; en **Oficial**, visible en los retos N1 y abierta por los rayos X en N2 y N3; en **Maestro**, oculta. El ajuste «Ver el mecanismo mientras pienso» lo cambia. Nunca enseña el resultado de la línea clave: eso regalaría la respuesta. **Antes de responder, las cintas de tiempo se dibujan solo hasta la línea actual, con el extremo abierto («¿hasta dónde llega?»), y la narración no menciona usos posteriores.** La cinta completa y la trama del solape aparecen solo después de responder (6.9.7) |
| Pista 2, rayos X | Resalta las líneas decisivas y abre la lámina parada justo antes de la línea conflictiva, con las cintas abiertas: nunca enseña el solape, la cinta que sobresale ni el contenido de un `Err` |
| Tras responder | Botón «Ver la lámina paso a paso» (tecla `L`); en la ficha del Escribano, la lámina del problema |
| Refuerzo de Reme | Tras dos fallos seguidos en un concepto: lámina con el código del reto, un ejemplo resuelto y un reto de completar sin alarma |
| Parte de la inspectora | En un pánico: cono de linterna sobre la línea y lámina del estado en ese momento |
| Lámina a pantalla completa | Ruta `/distrito/[id]/lamina/[guion]` |
| Cuaderno | Las láminas ya vistas, para repasarlas cuando se quiera |

### 5.8.2 Reglas de veracidad

1. **La metáfora nunca va sola.** Cada objeto aparece con su nombre real y con el código: «la llave
   (en Rust: el dueño)».
2. **Lo que se dibuja, ocurre.** Si una lámina simplifica algo, lleva el sello **Simplificado** y una
   línea que dice qué deja fuera.
3. **Compilar y ejecutar no se mezclan.** Lo que rechaza el Escribano (antes de ejecutar) se dibuja
   con su ficha y sin terminal, porque el programa nunca llega a existir; lo que para la inspectora
   (al ejecutar) se dibuja con su linterna.
4. **Mover no es copiar ni borrar.** Mover cambia quién tiene la llave; los datos de la consigna no
   se tocan.
5. **La liberación ocurre en un punto exacto**: la `}` que cierra el ámbito del dueño, decidida al
   compilar. No pasa ningún barrendero de vez en cuando (Rust no tiene recolector de basura).
6. **Un préstamo dura hasta su último uso**, no hasta el final del bloque (así compila Rust desde
   2018). Las cintas de tiempo terminan en el último uso.
7. **Tamaños reales.** `u8` ocupa 1 byte, `i32` 4, `char` 4, `bool` 1. Un `String` en la pila son
   tres números (dirección, longitud y capacidad): 24 bytes en un sistema de 64 bits.
8. **Direcciones de mentira, marcadas como tales.** Los números de taquilla son cortos e
   ilustrativos y se avisa una vez: «los números de taquilla son de ejemplo».
9. **Cada lámina se valida.** El código de cada lámina se compila en las pruebas automáticas y su
   modelo de memoria se contrasta con herramientas de referencia.

La integración continua (CI, las comprobaciones automáticas de cada cambio) lo hace cumplir: el
resultado de cada guion tiene que coincidir con el del comprobador de préstamos de juguete del juego
**y** con el de `rustc` (código de error, línea principal y líneas relacionadas); lo que imprime la
terminal de la lámina es la salida real del programa; el orden en que se vacían las taquillas se
contrasta con un programa gemelo que imprime al liberar; ninguna línea con código se salta sin
motivo; lo hipotético se dibuja en discontinuo y rotulado; y un guion no puede usar una operación que
el motor no modela. Antes de publicar los guiones de los distritos 5, 6 y 13, una persona compara su
lectura con Aquascope.

### 5.8.3 Vocabulario visual

Un concepto, un objeto, en todo el juego. El ajuste «Mostrar términos en inglés» añade el original
entre paréntesis.

| Concepto de Rust | Objeto en Herrumbre | Cómo se ve | Lo que la metáfora **no** dice |
|---|---|---|---|
| Pila (*stack*) | **El mostrador con bandejas** | Cada llamada a función pone una bandeja encima; al volver, se retira la de arriba | No es «para cosas pequeñas»: es para valores de tamaño conocido al compilar |
| Montículo (*heap*) | **La consigna del puerto** | Pared de taquillas numeradas donde viven los datos de tamaño variable | Los números de taquilla son de ejemplo |
| Variable | **Casillero con etiqueta** en la bandeja | Etiqueta con nombre y tipo | |
| `mut` | Casillero con **tapa de bisagra**; sin `mut`, **sellado con lacre** | El lacre solo se rompe si hay `mut` | |
| *Shadowing* | Misma etiqueta en un **casillero nuevo** | El viejo queda tapado y oscurecido | La variable anterior no se modifica |
| Tipo | **El molde** del casillero | Un `u8` es una cajita de 8 compartimentos de bit; la báscula no marca más de su tope | |
| Dueño (*ownership*) | **La llave patentada**, que no se puede duplicar | Llave con una chapa: taquilla (dirección), ocupado (longitud) y capacidad | |
| Mover | **Entregar la llave** | La llave viaja al casillero nuevo; el viejo queda con el gancho vacío y el sello «Movido» | No se copian ni se borran los datos de la consigna |
| `Copy` | **Fotocopia** | Números, `bool` y `char` se fotocopian: los dos valen | Los pases de visita (`&T`) también son `Copy`; los de obra (`&mut T`), no |
| `clone()` | **Encargar una taquilla gemela** | Taquilla nueva con las mismas letras, su propia llave y un relojito: «esto cuesta» | No duplica la llave del original: nunca hay dos dueños de una taquilla. Para un tipo `Copy`, clonar es lo mismo que copiar |
| *Drop* | **Vaciar la taquilla** | En la `}` que cierra el bloque del dueño, las taquillas de sus llaves se vacían, en orden inverso; si es la `}` de la función, a la vez se retira su bandeja | Una variable movida no vacía nada: por eso no hay doble liberación. Un bloque interior no retira ninguna bandeja |
| `&` | **Pase de visita** | Pase azul con un ojo; mira por la ventanilla. Puede haber muchos | Mientras haya pases de visita en uso, nadie puede modificar ni mover el valor, ni el dueño |
| `&mut` | **Pase de obra** | Pase naranja con llave inglesa; entra y cambia el contenido. Solo uno | Mientras está en uso, el dueño tampoco puede usar el valor |
| Comprobador de préstamos | **El Escribano revisando pases** | Antes de abrir, comprueba que ningún pase choca con otro ni dura más que la llave | |
| Referencia colgante | **Pase de una taquilla ya vaciada** | El pase sobresale de la vida de la llave y el Escribano lo rechaza | |
| *Slice* | **Ventanilla que enmarca un tramo** | Marco sobre las posiciones `a..b` | No es dueña de nada |
| `&str` literal | **Rótulo pintado en la pared** del programa | Letras fuera de la consigna, visibles toda la noche (`'static`) | Un `&str` también puede mirar un tramo de un `String` |
| *Lifetime* | **Cintas de tiempo** en el margen del código | Una cinta por llave (de `let` a `}`) y una por pase (hasta su último uso) | Las anotaciones `'a` **no alargan** la vida de nada |
| Anotación `'a` | **Hilo de latón** que ata cintas | Une las cintas de las entradas con la de la salida | |
| `struct` | **Formulario y ficha** | Formulario en blanco (definición) y fichas rellenas (instancias) | |
| `&self`, `&mut self`, `self` | **Consultar**, **corregir** o **entregar** la ficha | Pase de visita, pase de obra o llave | |
| `enum` | **Selector rotativo** | La aguja apunta a una sola posición, que puede llevar datos | El tamaño en memoria tiene excepciones: [Simplificado] |
| `match` | **Rampas clasificadoras** | La ficha cae por la primera rampa que encaja; si falta una, el Escribano no deja abrir | `_` es el cajón de restos |
| `Option` | **El apartado de correos** | Con carta (`Some`) o con la tarjeta «vacío» (`None`) | `unwrap()` es abrirlo a lo bruto: si está vacío, alarma |
| `Result` y `?` | **El telegrama** y el **tubo neumático** | `Ok(valor)` sigue; con `?`, un `Err` vuelve por el tubo a quien te llamó | `?` puede traducir el error con `From`: [Simplificado] |
| `panic!` | **Alarma general** | La inspectora llega con la linterna a la línea del fallo | No lo detecta el Escribano: ocurre al ejecutar |
| `Vec` | **Estante extensible** | Huecos seguidos; al llenarse, **se muda entero** a un estante más grande | Por eso no se puede guardar un pase a un elemento y añadir a la vez (E0502). El Escribano no mira si queda sitio: con huecos libres da el mismo error |
| `String` | **Cinta de teletipo** de bytes UTF-8 | Cada letra ocupa de 1 a 4 casillas; la `ñ`, 2 | Cortar por la mitad de la `ñ` hace saltar la alarma |
| `HashMap` | **Guardarropa con resguardos** | Das un resguardo (clave) y te devuelven el abrigo (valor) | Las perchas no están en orden; `insert` se queda la llave del `String` |
| *Trait* y genéricos | **Insignia de gremio** y **molde ajustable** | Quien lleva la insignia promete saber hacer ciertas cosas; el cerrajero talla una copia del molde por cada tipo | `dyn Trait` (contratar sin saber quién vendrá): [Simplificado] |
| *Closure* | **Navaja con bolsillo** | En el bolsillo lleva pases o llaves de su entorno | Si se llevó una llave y la entrega, solo se puede usar una vez |
| Iterador | **Cinta transportadora** | Estaciones (`map`, `filter`) y alguien que recoge al final | Nada se mueve hasta que alguien recoge (pereza) |
| Módulos | **El organigrama del Ayuntamiento** | Despachos privados por defecto y el letrero «Atención al público» (`pub`) | `use` es una tarjeta de visita para no decir la ruta entera |
| Pruebas | **Ensayos en la maqueta** | Cada `#[test]` es un ensayo: piloto verde o rojo | Una prueba que falla no rompe la ciudad de verdad |

### 5.8.4 La manivela: paso a paso sincronizado

- **Controles** (canon b.9): «Al principio», «Paso atrás», **«Paso adelante»** (el principal, con el
  icono de la manivela, que da un cuarto de vuelta en cada paso), «Hasta el final», y «Reproducir» y
  «Pausar» si se elige que las láminas avancen solas. «Girar la manivela» queda reservado para la
  apertura de la caja (K55). Encima, los pasos numerados como paradas de tranvía, que también son
  botones. Teclado: flechas izquierda y derecha, Espacio, Inicio y Fin; `T` muestra la lámina como
  tabla.
- **Sincronía:** la línea actual lleva una flecha de latón en el margen y el fondo `linea-actual`. La
  lámina muestra el estado **después** de ejecutar esa línea. Lo que cambió en ese paso lleva un halo
  de latón fijo.
- **Enlace en los dos sentidos:** pasar el ratón o el foco por una variable del código ilumina su
  casillero, y al revés.
- **Texto equivalente:** cada paso tiene una frase que lo describe («Línea 3: la llave de la taquilla
  08 pasa de `s1` a `s2`. `s1` ya no se puede usar.»). Se lee en una región `aria-live`, se puede
  mostrar como subtítulo y va en la descripción del SVG. «Ver la lámina como tabla» da lo mismo sin
  dibujo: línea, qué hay en la bandeja, qué hay en la consigna, pases vivos y qué pasó.
- **Dos modos:** en **ejecución** (el programa compila) hay una ventanilla de salida debajo; en
  **revisión** (no compila) aparece el sello «Así lo lee el Escribano», no hay salida y el paso del
  error abre la ficha. Los pasos posteriores al error se dibujan en gris con el rótulo «Lo que
  vendría después»; una hipótesis («si el estante se mudara...») va en discontinuo y rotulada.
- **Ferro** señala lo importante la primera vez que aparece cada tipo de lámina.
- Nada se mueve si el jugador no gira la manivela. Si avanza durante una animación, se salta al
  estado final.

### 5.8.5 Láminas clave, paso a paso

Todos los programas y mensajes de este apartado se han compilado con `rustc 1.100.0` y edición 2024
para este capítulo, con la ruta `src/main.rs` que usan las fichas del juego [verificado].

#### Pila, montículo y un `String` (L05)

```
   Mostrador (pila)                                   Consigna del puerto (montículo)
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

El número `250` cabe entero en la bandeja (tamaño conocido al compilar). El texto puede crecer, así
que vive en la consigna y en la bandeja solo queda la llave con su chapa.

#### Mover, copiar y clonar (L06)

```rust
fn main() {
    let a = 5;                      // i32: es Copy
    let b = a;                      // fotocopia: a y b valen 5
    let s1 = String::from("oro");
    let s2 = s1;                    // la llave pasa a s2
    let s3 = s2.clone();            // taquilla gemela: otra taquilla, su propia llave
    println!("{a} {b} {s2} {s3}");  // imprime: 5 5 oro oro
}
```

```
  línea 3: fotocopia            línea 5: entregar la llave         línea 6: duplicado
  ┌──────┐ ┌──────┐             ┌────────────┐                     ┌────────────┐
  │ a  5 │ │ b  5 │             │ s1 ╳╳╳╳╳╳╳ │ sello «Movido»       │ s2 [llave]─┼──▶ taquilla 08
  └──────┘ └──────┘             │ s2 [llave]─┼──▶ taquilla 08      │ s3 [llave]─┼──▶ taquilla 11
                                └────────────┘                     └────────────┘  (relojito:
                                 (taquilla 08 no se toca)                           «esto cuesta»)
```

#### Entregar la llave: la lámina de las maquetas (L06 y L07)

Programa que **sí compila** (lo que no compila lo enseña la ficha, no la lámina). Imprime `Guardo
lingotes`.

```rust
fn guardar(maletin: String) {
    println!("Guardo {maletin}");
}

fn main() {
    let botin = String::from("lingotes");
    guardar(botin);
    // aquí botin ya no se puede usar
}
```

| Paso | Línea | Lo que se ve | Narración (resumen) | Halo en |
|---|---|---|---|---|
| 1 | 5 | Bandeja de `main` vacía en el mostrador | Empieza por `main`: se pone su bandeja | Bandeja de `main` |
| 2 | 6 | Casillero `botin` con la llave; «lingotes» en la taquilla 08 | La chapa dice: taquilla 08, ocupado 8, caben 8 | `botin`, taquilla 08 |
| 3 | 7 | Bandeja de `guardar` encima; **la llave viaja** de `botin` a `maletin`; `botin` rayado, gancho vacío y sello «Movido» | Esto es mover. La taquilla 08 no se toca | `botin`, `maletin` |
| 4 | 2 | Pase de visita discontinuo con ojo hacia `maletin`; la salida imprime | `println!` pide un pase de visita (`&`) para leer | El pase |
| 5 | 3 | Se retira la bandeja de `guardar`; **la taquilla 08 queda vaciada** (contorno punteado) | Se libera aquí, en esta `}`, decidido al compilar | Taquilla 08 |
| 6 | 8 | Aviso junto a `botin`: «Si usaras botin aquí, el Escribano no compilaría (E0382)» | No se puede usar porque `botin` entregó su llave en la línea 7. Aquí, además, la taquilla ya se vació al terminar `guardar`; pero aunque siguiera llena (como con `let maleta = botin;`), `botin` tampoco podría abrirla | `botin`, el aviso |
| 7 | 9 | Mostrador vacío | `botin` no tenía llave: no vacía nada. Nunca se vacía dos veces la misma taquilla | Bandeja de `main` |

| Paso 3, de noche: la llave ha viajado | Paso 5, de noche: la taquilla se vacía en la `}` |
|---|---|
| ![Lámina de la maqueta, paso 3 de noche: la llave pasa de botin a maletin y botin queda con el sello Movido](plan/maquetas/capturas/lamina-noche.png) | ![Lámina de la maqueta de noche: la bandeja de guardar se retira y la taquilla 08 queda vaciada](plan/maquetas/capturas/lamina-paso4-noche.png) |

La lámina tiene dos composiciones: **ancha** (mostrador a la izquierda, consigna a la derecha) y
**estrecha** (consigna debajo), que se elige cuando el lienzo mide menos de 620 px para que el texto
del dibujo no baje de 14 px en un móvil.

#### El error que más se ve: usar después de mover (L07, E0382)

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
 --> src/main.rs:6:16
  |
4 |     let botin = String::from("lingotes");
  |         ----- move occurs because `botin` has type `String`, which does not implement the `Copy` trait
5 |     guardar(botin);
  |             ----- value moved here
6 |     println!("{botin}");
  |                ^^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `guardar` to borrow instead if owning the value isn't necessary
 --> src/main.rs:1:22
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

Cómo lo traduce el Escribano, parte por parte (al pasar el ratón por cada parte del original se
ilumina su traducción):

| Parte del mensaje | Traducción del Escribano |
|---|---|
| `error[E0382]: borrow of moved value` | Artículo E0382: se presta un valor que ya se entregó. |
| `--> src/main.rs:6:16` | Archivo `src/main.rs`, línea 6, columna 16. |
| `move occurs because ... does not implement the Copy trait` | La llave se entrega porque un `String` no se fotocopia (no es `Copy`). |
| `value moved here` | Aquí entregó la llave. |
| `value borrowed here after move` | Y aquí intenta mirar la taquilla sin llave. |
| `note: consider changing this parameter type ... to borrow` | El taller `guardar` se queda la llave. Si solo necesita mirar, que pida un pase de visita. |
| `help: consider cloning the value` | Sugerencia: encargue una taquilla gemela con `.clone()`, si el coste le parece aceptable. |

#### Pases de visita y de obra, y el estante que se muda (L08, E0502)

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

```
  línea 3: pase de visita al hueco 0           línea 4: push necesita un pase de obra
  ┌──────────────┐                             ┌──────────────┐
  │ botines [llave]──▶ [100][250]  (lleno)     │ botines ─ ─ ─ ─▶ ¿estante nuevo? [100][250][400]
  │ primero [ojo] ─ ─ ─▲                       │ primero [ojo] ─ ─▶ estante viejo... ¿vaciado?
  └──────────────┘                             └──────────────┘
  Cintas de tiempo:  botines ████████████████████████████████
                     primero      ┆═══════════════════╡ último uso (línea 5)
                     push (obra)            ╳ choca con el pase de visita
```

El Escribano lo para porque, si el estante se mudara, el pase de visita miraría un estante vacío. La
mudanza se dibuja en discontinuo porque es una hipótesis. **El Escribano no mira si queda sitio**:
no puede saber cuándo habrá mudanza, así que no deja pedir un pase de obra mientras un pase de
visita siga en uso. Con `Vec::with_capacity(10)`, que deja huecos de sobra, el error es el mismo
(E0502) [verificado con `rustc` 1.100]; hay una variante de contraste con ese caso. Arreglos: usar `primero` antes del `push`,
o copiar el número con `let primero = botines[0];`.

#### Cintas de tiempo y una referencia colgante (L10, E0597)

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

```
  línea │ código                           │ cintas de tiempo
  ──────┼──────────────────────────────────┼───────────────────────────────
    4   │ let llave = String::from(...);   │ llave ┃
    5   │ pase = &llave;                   │ llave ┃   pase ┆
    6   │ }                                │ llave ┻ (taquilla vaciada)
    7   │ println!("{pase}");              │            pase ┆ ← sobresale: rayado rojo
```

#### `match` exhaustivo en el Casino (L12, E0004)

```rust
enum Ficha {
    Roja(u8),
    Negra(u8),
    Verde(u8),
}

fn premio(ficha: Ficha) -> u32 {
    match ficha {
        Ficha::Roja(_) => 2,
        Ficha::Negra(_) => 2,
    }
}

fn main() {
    println!("{}", premio(Ficha::Verde(36)));
}
```

`rustc` responde `error[E0004]: non-exhaustive patterns: Ficha::Verde(_) not covered` en la línea 8
y sugiere añadir `Ficha::Verde(_) => todo!()`. La lámina muestra las rampas «Roja» y «Negra» y una
ficha verde con su número sin rampa donde caer. La sugerencia se explica: «`todo!()` es un cartel de
"en obras": compila, pero si llega una ficha verde, salta la alarma».

```
     ficha que llega: Verde(36)
            │
     ┌──────▼──────┬─────────────┬──────────────┐
     │ Ficha::Roja │ Ficha::Negra│  (sin rampa) │ ← el Escribano: «falta Verde(_)»
     └──────┬──────┴──────┬──────┴──────────────┘
          paga 2        paga 2
```

#### UTF-8 y la `ñ` cortada por la mitad (L09 y L14, pánico al ejecutar)

Esto no es un error de compilación: el programa compila y lo detiene la inspectora al ejecutarse.

```rust
fn main() {
    let palabra = String::from("año");
    println!("{}", palabra.len());      // imprime 4: len() cuenta bytes
    let trozo = &palabra[0..2];         // pánico al ejecutar
    println!("{trozo}");
}
```

```text
4

thread 'main' (8776) panicked at src/main.rs:4:25:
end byte index 2 is not a char boundary; it is inside 'ñ' (bytes 1..3 of string)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

(El número entre paréntesis identifica el hilo y cambia en cada ejecución.)

```
  cinta de teletipo de "año":   [ a ][ ñ  ñ ][ o ]
  posición en bytes:              0    1  2    3        len() = 4
  ventanilla [0..2]:            [ a ][ ñ |    ← corta la ñ por la mitad: la linterna de la
                                              inspectora alumbra la línea 4
```

#### `Option`, `Result` y `?` en Correos (L15)

```rust
use std::num::ParseIntError;

fn leer_apartado(numero: u32) -> Option<&'static str> {
    if numero == 14 { Some("carta del Jefe") } else { None }
}

fn horario(telegrama: &str) -> Result<u32, ParseIntError> {
    let hora: u32 = telegrama.trim().parse()?; // si falla, el Err vuelve a quien llamó
    Ok(hora + 1)
}

fn main() {
    match leer_apartado(15) {
        Some(carta) => println!("Leo: {carta}"),
        None => println!("El apartado 15 está vacío"),
    }
    println!("{:?}", horario("21"));                 // Ok(22)
    println!("{:?}", horario("veintiuna").is_err()); // true
}
```

```
  apartado 14:  ┌─────────────┐        apartado 15:  ┌─────────────┐
                │ Some(carta) │                      │ None: vacío │
                └─────────────┘                      └─────────────┘
  match: si hay carta, la lees; si está vacío, haces otra cosa.
  unwrap(): abrir a lo bruto. En el 15, llega la inspectora con su linterna.

  telegrama:  Ok(hora) ──▶ sigues con la hora
              Err(motivo) ──▶ con ?, vuelve por el tubo neumático a quien te lo encargó
                              y tu función termina aquí
```

#### Iteradores perezosos en la Conservera (L19)

```rust
fn main() {
    let latas = vec![("atún", 3), ("sardina", 2), ("atún", 4)];
    let cinta = latas
        .iter()
        .filter(|(pescado, _)| *pescado == "atún")
        .map(|(_, peso)| peso * 10);
    // hasta aquí la cinta está parada: nadie recoge
    let total: i32 = cinta.sum(); // ahora sí arranca
    println!("{total}");          // imprime 70
}
```

```
  latas.iter() ──▶ [filter: solo las de atún] ──▶ [map: peso × 10] ──▶ ¿quién recoge?
                                                                      (nadie: la cinta está parada)
  ... .sum()   ──▶ ahora sí: la cinta arranca y cada lata recorre las estaciones una a una.
```

### 5.8.6 La ficha del Escribano y el parte de la inspectora

**Anatomía de la ficha** (se abre desde el ventanuco del Escribano y nunca tapa el código: ocupa la
columna de la lámina, o va debajo en el móvil):

1. **Encabezado:** icono de forma (✕ rechazo, ✓ conforme, ! nota al margen), un título llano en una
   frase («Esta vez no») y el **artículo**, el código del error (`E0382`), en un sello aparte.
2. **Código implicado** con las líneas del error marcadas y anotaciones en español al margen.
3. **Lámina** del problema, con la metáfora de siempre.
4. **Cómo arreglarlo:** de una a tres opciones, de la más recomendable a la menos, cada una con su
   coste. Va **antes** del mensaje original: primero lo que se puede hacer, luego aprender a leer.
5. **Mensaje original de `rustc`**, con traducción parte por parte al pasar el ratón. Plegado por
   defecto, pero **desplegado y anotado en las 10 primeras fichas del juego**, porque aprender a leer
   errores es un pilar; después, el ajuste decide (Plegado, Desplegado o Al lado de la traducción;
   K61). Tecla `O`.
6. **Enlace al Libro**, al capítulo exacto de book.rustlang-es.org.
7. **Botones:** «Siguiente rueda» (la rueda volverá más tarde con otra variante) o, si era la última
   rueda de la caja, «Volver a intentarlo»; y «Ver la lámina paso a paso».

Los avisos del compilador (*warnings*) usan la misma ficha en versión **nota al margen**, a lápiz, y
no impiden abrir.

**El parte de la inspectora** es la ficha de los pánicos: el **cono de linterna** recorre la línea
donde ocurrió, debajo va el mensaje real y la lámina del estado en ese momento. Nunca lo explica el
Escribano: así se separan para siempre los errores al compilar de los fallos al ejecutar.

| Ficha del Escribano tras un fallo, de noche | La misma ficha con contraste alto |
|---|---|
| ![Reto de la maqueta tras fallar: la ficha del Escribano con el mensaje real de E0382 y notas a lápiz](plan/maquetas/capturas/reto-fallo-noche.png) | ![La misma pantalla con el ajuste de contraste alto: sin texturas y con bordes de 2 px](plan/maquetas/capturas/reto-fallo-contraste-alto-noche.png) |

### 5.8.7 Catálogo de las 20 láminas y los 4 minijuegos

| Id | Lámina | Parada | Errores o pánicos que dibuja | Hito |
|---|---|---|---|---|
| L00 | La máquina del Escribano: código, revisión, maletín, ejecución | 0 | Errores de sintaxis del prólogo | H1a |
| L01 | El casillero: `let`, lacre, `mut`, *shadowing*, constantes | 1 | E0384 | H1 |
| L02 | El molde: tipos y tamaños reales, tuplas, *arrays*, desbordamiento | 2 | Pánico de desbordamiento (con la linterna) | H1 |
| L03 | El taller y las bandejas: llamadas, parámetros, retorno | 3 | Los del capítulo 3 del temario | H2 |
| L04 | Agujas y vías: `if`, `loop`, `while`, `for`, `break` con valor | 4 | Los del capítulo 4 del temario | H2 |
| L05 | Mostrador y consigna: pila, montículo y un `String` | 5 | | H2 |
| L06 | Mover, copiar y clonar | 5 | | H2 |
| L07 | Usar después de mover | 5 | E0382 | H2 |
| L08 | Pases de visita y de obra; el estante que se muda | 6 | E0499, E0502, E0506 | H2 |
| L09 | La ventanilla: *slices*, `&str` como rótulo y como recorte | 6 | E0502, pánico al cortar la `ñ` | H2 |
| L10 | Cintas de tiempo y referencia colgante | 6 y 13 | E0597 | H2 (básica), v0.5 (con hilos de latón) |
| L11 | Formulario y ficha: *structs* y métodos | 7 | Los del capítulo 8 del temario | v0.3 |
| L12 | Selector rotativo y rampas: `enum`, `Option`, `match` | 8 | E0004 | v0.3 |
| L13 | El organigrama: módulos, `pub`, `use` | 9 | Los del capítulo 10 del temario | v0.3 |
| L14 | Estante extensible, cinta de teletipo y guardarropa | 10 | E0502, pánico de UTF-8, E0382 tras `insert` | v0.4 |
| L15 | Apartado, telegrama y el tubo de `?` | 11 | Pánico de `unwrap()` sobre `None` | v0.4 |
| L16 | Insignias de gremio y molde ajustable | 12 | Los del capítulo 13 del temario | v0.4 |
| L17 | Hilos de latón: anotaciones `'a` | 13 | Los del capítulo 14 del temario | v0.5 |
| L18 | La maqueta: ensayos verdes y rojos | 14 | Fallos de `assert_eq!` | v0.5 |
| L19 | Cinta transportadora y navaja con bolsillo | 15 | Los del capítulo 16 del temario | v0.5 |

| Id | Minijuego | Concepto | Lo que valida Rust | Parada |
|---|---|---|---|---|
| M1 | Carga del furgón | Pila y montículo | Clasificar datos por tamaño conocido o variable | 5 |
| M2 | El reparto de llaves | `&` y `&mut` | Solapes de pases en una línea de tiempo: E0499 o E0502 en el punto exacto | 6 |
| M3 | Las puertas del `match` | Exhaustividad | Si falta una variante, E0004 | 8 |
| M4 | El turno de guardia | Tiempos de vida | Un préstamo que sobrevive al dueño da E0597 | 13 |

Los cuatro tienen teclado completo (seleccionar, mover con flechas, Intro para soltar) y no dependen
de arrastrar.

### 5.8.8 Cómo se construye una lámina

Tres capas, una responsabilidad cada una:

```mermaid
flowchart LR
  G["Guion TOML<br/>qué pasa en cada línea<br/>(declarar, mover, prestar...)"] --> M["Motor en Rust<br/>crate memoria<br/>aplica y comprueba préstamos"]
  M --> D["Disposición<br/>coordenadas de cada pieza"]
  D --> P["Piel en Svelte<br/>dibuja el SVG con la metáfora<br/>y anima la diferencia"]
  M -. "triple coherencia en CI" .- R["rustc 1.100<br/>mismo código, misma línea"]
```

- El **guion** dice qué pasa, no dónde está nada ni cómo se ve. Ejemplo de un paso:
  `{ op = "mover", de = "botin", a = "maleta" }` con la narración «La llave pasa a `maleta`. Las
  letras no se mueven ni se copian: solo cambia quién manda.».
- El **motor** (Rust puro, también en WebAssembly) aplica cada operación con un comprobador de
  préstamos de juguete que reproduce los errores E0382, E0384, E0596, E0499, E0502, E0505, E0506,
  E0515 y E0597 de `rustc` (y E0106 como error de firma, 6.9.5), y calcula las coordenadas con una función determinista para 480 y 320 de ancho.
- La **piel** dibuja las piezas (`<use href="#llave">`) con los tokens `--mem-*`. Cada pieza conserva
  su identificador entre pasos, así que la misma llave se desliza de un casillero a otro. Cambiar de
  modo no redibuja nada: solo cambian las variables CSS.
- Las piezas a mano (llave, pases, sellos, apartado, telegrama, insignias de gremio) se dibujan en
  Inkscape y viven en `laminas.svg`; todo lo demás (bandejas, taquillas, cintas, flechas) lo genera
  el código. No hay ningún archivo de imagen por lámina.

### 5.8.9 Referencias externas para validar

- **Aquascope** (Cognitive Engineering Lab, licencia MIT [verificado]): visualiza cómo «piensa» el
  comprobador de préstamos. Sirve para contrastar el modelo de las láminas.
- **La edición experimental del Libro de la Universidad Brown**, que explica los préstamos con
  permisos de lectura, escritura y propiedad [sin verificar]. Encaja con los objetos del juego: ojo
  (leer), llave inglesa (escribir), llave patentada (poseer).
- **RustViz**, visualización de *ownership* como líneas de tiempo [sin verificar].

[Detalle: explicaciones visuales](plan/secciones/direccion-creativa.md#6-explicaciones-visuales-didácticas),
[motor de visualizaciones](plan/secciones/motor-de-retos-y-contenido.md#4-motor-de-visualizaciones),
[catálogo de láminas](plan/secciones/hoja-de-ruta.md#303-láminas) y
[la lámina de las maquetas](plan/secciones/maquetas.md#6-lámina-entregar-la-llave-lamina-ownershiphtml)

---

## 5.9 2D frente a 3D

### 5.9.1 Qué se hace con cada técnica

| Parte | Técnica | Por qué |
|---|---|---|
| Interfaz: paneles, botones, HUD, menús, ajustes | **2D vectorial** (SVG y CSS) | Nítida a cualquier tamaño, cambia de modo con los tokens, accesible y ligera |
| Láminas didácticas | **2D SVG generado por código** desde el estado de la memoria | Tienen que ser exactas, animables paso a paso, con texto real y con modo noche y día |
| Personajes | **2D ilustrado** en Inkscape (bocetos opcionales en Krita) | Expresividad a bajo coste |
| Logo, iconos, insignias | **2D SVG** | Identidad nítida; insignias en estilo *cloisonné* plano |
| Caja del reto: puerta, cerca y pestillos | **Híbrido**: render 3D por capas; **dial y ruedas en SVG** encima | El dial tiene que girar nítido a cualquier ángulo y responder al instante |
| La apertura | **3D prerrenderizado**: 24 fotogramas por tipo de caja y modo (36 en la cámara final) | El único momento cinematográfico; prerrenderizado pesa poco y funciona en cualquier equipo |
| Portada | **3D prerrenderizado** (puerta de la cámara con sus 15 pestillos en capas), logo SVG y dial SVG | Héroe con materiales reales |
| Vista «Ciudad» del plano | **3D prerrenderizado** en axonometría, noche y día, con máscaras de ventanas por parada | Una sola escena da los dos modos y permite encender ventanas según el progreso |
| Fondos del plan del Jefe (uno por parada) | **3D prerrenderizado**, dos capas para un paralaje suave, a 1280 × 720 sin versión 2x | Misma luz y misma cámara en todos los lugares; se ven desenfocados, así que el 2x sería peso tirado |
| Ferro | **Modelo 3D renderizado a sprites** (andar de lado, señalar, celebrar) | Casa con el latón de los objetos y se anima con fluidez |
| Cerradura de cristal en tiempo real | **3D interactivo** (glTF), **después de la 1.0** | Bonito, pero no hace falta para aprender, y la web tiene que funcionar en equipos modestos |

En resumen: **lo que enseña es 2D** (exacto, accesible, temable) y **lo que emociona es 3D**
(materiales creíbles, luz de farola). Todo el 3D es sustituible por ilustración plana si la
producción se retrasa (riesgo AR1): ninguna regla del juego depende de un render.

### 5.9.2 Estilo de render: «vitrina esmaltada»

Objetos en miniatura de una vitrina de museo: formas simplificadas con muchos biseles; nada de
fotorrealismo, ni anime, ni *low-poly* facetado, ni plastilina.

- **Materiales cerrados a la paleta:** esmalte verde y celadón con barniz brillante, latón cepillado
  y pulido, pan de oro, marfil de esfera, cristal, nogal oscuro y hierro con herrumbre (solo para lo
  descuidado y lo del Palanca).
- **Luz de noche:** farola de sodio de unos 2300 K como luz principal, luna fría de 7500 K como
  contraluz y ventanas cálidas de relleno.
- **Luz de día:** cielo nublado de 6500 K desde la ventana del taller y rebote cálido de la madera.
  El día es **la misma escena con otra luz**, no un dibujo distinto (el canon descarta el «contorno
  de plano técnico» de día que proponía la arquitectura; K75).
- **Cámaras fijas por tipo de recurso:** portada con 50 mm; cajas en vista frontal ortográfica (para
  que el dial SVG encaje exacto); ciudad y distritos en axonometría ortográfica a 30°.
- **Profundidad de campo** suave solo en los fondos del plan del Jefe (efecto miniatura), horneada en
  el render y no con un desenfoque de CSS, que es caro en móviles.
- **Contorno fino en tinta verde** (Line Art de Grease Pencil) en los objetos que conviven con
  personajes 2D.
- **Gestión del color AgX** en todos los renders (el canon acepta esta desviación de arte frente a
  la vista «Standard» que pedía la dirección; K75). Se explica en 5.10.8.

La primera prueba de estilo, hecha por la dirección creativa, ya confirmaba la idea central: **el
mismo esmalte** se lee como caja de noche bajo la farola y como caja de taller a mediodía.

| Primera prueba, noche | Primera prueba, día |
|---|---|
| ![Primera prueba de estilo «vitrina esmaltada» de noche: una caja fuerte sencilla bajo luz de farola](plan/secciones/muestras/vitrina-esmaltada-noche.png) | ![Primera prueba de estilo de día: la misma caja con luz de taller](plan/secciones/muestras/vitrina-esmaltada-dia.png) |

Lo que se corrigió después de esa prueba: la noche quedaba demasiado oscura (la luz de sodio tenía
que pegar de lleno en la puerta y el contraluz de luna ser más fuerte) y las marcas de la esfera,
hechas a mano, salían irregulares (por eso el dial definitivo es SVG encima del render).

### 5.9.3 Cómo se monta una caja en la pantalla: capas 3D y SVG

```
┌──────────────── escena de la caja (480 × 600 px) ──────────────┐
│ z0  <picture> capa frontal sin dial (AVIF o WebP, con alfa)    │
│ z1  <svg class="dial"> centrado en (263,6; 239,3), 133 × 133   │ ← gira con --dial-angulo
│ z2  ruedas y pestillos (capas ART-T04 + SVG), solo en la apertura  │
│ z3  <canvas> de la apertura (oculto hasta el fotograma 01)     │
│ z4  luz de sodio: degradado radial CSS en modo «screen»        │
└────────────────────────────────────────────────────────────────┘
```

- La posición del dial no se ajusta a ojo: el guion de Blender proyecta el centro del dial con la
  cámara y exporta sus coordenadas (5.10.6).
- El dial usa **tokens de material** (latón, marfil, tinta, granate), que no cambian con el modo, más
  un **tinte de luz** por modo para casar con el render: en la prueba, el latón plano del SVG salía
  más amarillo que el latón iluminado por sodio.
- La imagen del modo activo la elige el componente (no `<picture media>`, que no respeta el modo
  elegido a mano). Al cambiar de modo se carga la otra (unos 20 KB) y, en reposo, se precarga la del
  modo contrario solo para la pantalla actual.

![Capa frontal de la caja fuerte sin dial, renderizada con fondo transparente para poner el dial SVG encima](plan/arte/renders/caja-fuerte_frontal-sin-dial_noche_960x1200.png)

[Detalle: 2D frente a 3D](plan/secciones/direccion-creativa.md#7-2d-frente-a-3d) y
[capas 3D y SVG](plan/secciones/arte-y-audio-produccion.md#315-capas-3d--svg-cómo-se-monta-una-caja-en-la-interfaz)

---

## 5.10 Pipeline 3D con Blender 5.2

Un *pipeline* es la cadena de pasos que convierte los archivos fuente en lo que ve el jugador. El
de Revientacajas está probado de punta a punta con una caja fuerte real, modelada por un guion de
Python de unas 800 líneas en Blender 5.2.3 LTS (compilado el 22 de octubre de 2026) [medido].

### 5.10.1 El flujo completo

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
  L["cargo xtask arte render<br/>blender -b ... --python render_lote.py"] --> M["maestros PNG de 16 bits<br/>arte/.maestros/ (no se versiona)"]
  L --> A["anclajes.json<br/>(centro del dial, ventanas)"]
  M --> C["cargo xtask arte convertir<br/>ffmpeg (AVIF 10 bits) + Pillow (WebP, alfa)"]
  C --> W["app/static/arte/<br/>nombre.HASH.avif y .webp"]
  A --> W
  W --> MF["arte/manifiesto.json"]
  W --> P["cargo xtask presupuesto<br/>falla si algo se pasa de peso"]
  W --> CR["cargo xtask creditos<br/>falla si algo no tiene licencia"]
```

Los renders **se hacen en el equipo del usuario** (portátil con una RTX 4060), no en la CI: los
servidores gratuitos de GitHub no tienen tarjeta gráfica y EEVEE la necesita. Se versiona la fuente
(`.blend`, guiones y recetas) y la salida para la web, que es pequeña; los maestros se regeneran.

**Git LFS no hace falta todavía:** los dos `.blend` pesan 105 y 323 KB [medido en S6]. Se activa cuando
un `.blend` pase de unos 5 MB (7.8.7).

**Un render no se repite al byte:** cada vuelta cambia las 199 huellas de la salida, unos 4,4 MB nuevos
en Git [medido en S6]. Por eso `cargo xtask arte render` salta lo que no ha cambiado y `convertir` no
vuelve a escribir lo que viene de un maestro sin cambios (5.10.9).

### 5.10.2 Los renders reales: la caja fuerte de noche y de día

Render «héroe» de 1600 × 1000 px con EEVEE, 96 muestras y AgX. De noche, la caja verde botella bajo
la farola: charco de sodio en el suelo y la pared, contraluz frío de luna en el canto derecho y un
fondo verde oscuro que nunca llega a negro. De día, la misma caja en el taller: celadón, brillos
limpios en el barniz y latón amarillo. La placa dice «FERRÁN Y CÍA.» y «HERRUMBRE»: la única
mayúscula espaciada del juego.

![Render héroe de la caja fuerte de noche, EEVEE: esmalte verde botella, dial de marfil y latón bajo luz de sodio, sobre peana de nogal](plan/arte/renders/caja-fuerte_heroe_noche_1600x1000.png)

![Render héroe de la caja fuerte de día, EEVEE: la misma caja con luz de taller sobre fondo celadón](plan/arte/renders/caja-fuerte_heroe_dia_1600x1000.png)

**Qué se modeló**, todo por guion: cuerpo hueco con marco y bisel; puerta con panel en relieve,
**filete doble de pan de oro** y placa de latón con dos tornillos; **dial** con anillo fijo de
latón, índice granate a las 12, esfera de marfil con **100 marcas exactas** (larga cada 10, media
cada 5) y números de 0 a 90 en sentido antihorario; pomo moleteado; manivela de tres radios,
bocallave, dos bisagras, 30 remaches, patas de latón, peana de nogal y fondo curvo; y, para la
apertura, un interior con balda, tres lingotes, un cajón y una luz.

| Render | Motor | Resolución | Muestras | Fotogramas | Tiempo total |
|---|---|---|---|---|---|
| Héroe noche | EEVEE | 1600 × 1000 | 96 | 1 | 10,0 s |
| Héroe día | EEVEE | 1600 × 1000 | 96 | 1 | 10,9 s |
| Frontal sin dial, noche (alfa) | EEVEE | 960 × 1200 | 64 | 1 | 9,7 s |
| Frontal sin dial, día (alfa) | EEVEE | 960 × 1200 | 64 | 1 | 8,9 s |
| Apertura noche (alfa) | EEVEE | 960 × 1200 | 48 | 24 | 62,3 s (2,5 s por fotograma) |
| Héroe noche | Cycles (OptiX y eliminación de ruido) | 1600 × 1000 | 128 | 1 | 19,5 s |
| Héroe día | Cycles (OptiX y eliminación de ruido) | 1600 × 1000 | 128 | 1 | 18,2 s |

A este ritmo, los unos 70 renders fijos y las unas 400 imágenes de secuencia del juego completo, en
los dos modos, se hacen en una tarde [cálculo].

**EEVEE o Cycles.** EEVEE (de 8 a 10 s) basta para las capas de interfaz y las secuencias, y es
estable entre fotogramas. Para portada, fondos y ciudad, Cycles (17 s) da un latón mucho más creíble
porque refleja lo que hay fuera del encuadre. Un mismo recurso nunca mezcla motores: la capa fija y
su secuencia tienen que casar al píxel.

![El mismo render héroe de noche con Cycles: el latón refleja mejor el entorno](plan/arte/renders/caja-fuerte_heroe-cycles_noche_1600x1000.png)

### 5.10.3 Carpetas y colecciones

Cada recurso tiene su `.blend` en `arte/blender/` (biblioteca de materiales, luces y cámaras;
cajas; cerradura de cristal; Ferro; un escenario por parada; ciudad; objetos), su receta en
`arte/recetas/` y los guiones en `arte/scripts/`. Los WAV y proyectos de audio van en
`arte/audio/`, el registro de licencias en `arte/CREDITOS.toml` y la salida de Blender, que no se
versiona, en `arte/.maestros/`. Los guiones leen los colores del mismo `tokens.toml` que genera
el CSS, con la biblioteca `tomllib` que ya trae el Python de Blender.

| Colección dentro de cada `.blend` | Contenido | Por qué existe |
|---|---|---|
| `caja` | Todo lo que forma la caja y lleva contorno | Es la fuente del Line Art |
| `caja/puerta` | Piezas que cuelgan del vacío `pivote_bisagra` | Animar la apertura girando un solo objeto |
| `caja/puerta/dial` | Anillo, esfera, pomo, índice | Se oculta para la capa «sin dial» |
| `caja/interior` | Balda, lingotes, cajón, `luz_dentro` | Solo se ve al abrir |
| `detalle_sin_contorno` | Remaches, marcas del dial, números, letras, bocallave | El Line Art los convertiría en manchas de tinta |
| `escenario` | Peana de nogal, fondo curvo | Se oculta en las capas transparentes |
| `luz_noche` y `luz_dia` | Montajes de luz | El guion activa uno u otro |
| `camaras` | Una cámara por tipo de recurso | La receta elige la cámara |
| `contorno` | Objeto Grease Pencil con el modificador Line Art | Se desactiva con `--sin-contorno` |

Nombres de objetos en minúscula, sin tildes y con guion bajo (`dial_esfera`, `pivote_bisagra`); todo
objeto que se anima tiene su vacío con el prefijo `pivote_`.

**La biblioteca enlazada, dos avisos** [verificado en S6]. Al guardar una caja, Blender no conserva lo
enlazado que nadie usa (el mundo y el fondo del otro modo): el guion lo vuelve a enlazar al renderizar.
Y lo enlazado no se puede modificar: los montajes de luz se encienden y se apagan excluyendo su
colección de la capa de vista (`LayerCollection.exclude`), no con `hide_render`.

### 5.10.4 Biblioteca de materiales

Valores de la prueba (sombreador Principled BSDF; el color se escribe en sRGB y el guion lo convierte
a lineal):

| Material | Color base | Metálico | Rugosidad | Barniz | Notas |
|---|---|---|---|---|---|
| `esmalte_verde` | `#16332C` (token `esmalte`) | 0 | 0,32 | 1,0 (rugosidad 0,04) | «Piel de naranja»: un ruido muy fino solo en el relieve del barniz |
| `esmalte_interior` | `#0C1F1A` | 0 | 0,60 | 0,2 | Interior de la caja |
| `laton_cepillado` | `#E2BC5E` (token `placa`) | 1 | 0,30 | | Placas, anillo del dial, bisagras |
| `laton_pulido` | `#E2BC5E` | 1 | 0,14 | | Pomo, remates, pestillos |
| `pan_de_oro` | `#C9A23F` (token `pan-de-oro`) | 1 | 0,24 | | Filetes (curvas con tubo de 1,3 a 3,2 mm) |
| `marfil_esfera` | `#F1E8CF` (token `marfil-esfera`) | 0 | 0,38 | 0,6 | Esfera del dial |
| `tinta` | `#16332C` (token `tinta-esfera`) | 0 | 0,55 | | Marcas, números, letras grabadas. El contorno es otra tinta: `#13281F`, el `texto` de día (5.10.7) [S6] |
| `granate_esmalte` | `#7A1F2B` (token `granate` de noche) | 0 | 0,30 | 1,0 | Índice del dial, sellos |
| `nogal` | Rampa de `#21140D` a `#34211A` sobre una textura de ondas | 0 | 0,42 | 0,35 | Con poca distorsión parece una cebra [medido] |
| `fondo_curvo` | Noche `#143830`, día `#7FA493` | 0 | 0,55 / 0,80 | | Calibrado midiendo (5.10.8) |
| `suelo` | Noche `#173A31`, día `#6F9483` | 0 | 0,22 / 0,70 | | De noche refleja: «esmalte mojado» |

Pendientes para la biblioteca: `cristal` (cerradura en corte), `hierro_oxidado` y `terciopelo`
(estuche).

### 5.10.5 Luz de noche y de día

| Montaje | Luz | Tipo | Temperatura | Potencia | Papel |
|---|---|---|---|---|---|
| Noche | `farola_sodio` | Foco de 38° | 2300 K | 1900 W | Principal: pega de lleno en la cara de la puerta |
| | `charco_sodio` | Foco de 55° | 2100 K | 1400 W | Charco de luz en el suelo y la pared |
| | `luna_contraluz` | Área en disco | 7500 K | 900 W | Separa la silueta del fondo |
| | `ventana_calida` | Área | 2700 K | 140 W | Relleno cálido lateral |
| | `rebote_luna` | Área, sin brillos | 7500 K | 420 W | Relleno frío frontal: mantiene verde el esmalte |
| | `lavado_fondo` | Área, sin brillos | 6500 K | 110 W | Evita que las esquinas caigan a negro |
| Día | `ventana_taller` | Área | 6500 K | 2200 W | Cielo nublado desde la ventana del taller |
| | `rebote_nogal` | Área | 3600 K | 320 W | Rebote cálido de la madera |
| | `cenital_suave` | Área | 6500 K | 500 W | Relleno desde arriba |
| Apertura | `luz_dentro` | Área dentro de la caja | Noche, 2200 K; día, 3400 K | De 0 a 55 W de noche y a 45 W de día | «Sale luz de sodio» al abrir; de día, una luz más neutra. Los valores de día son los de S6 y están pendientes de tu aprobación (7.13) |

El mundo usa el HDRI `studio.exr` que trae Blender (CC0, de Poly Haven), teñido de verde de noche y
de celadón de día, solo para reflejos.

**Reglas aprendidas:**

1. **Los rellenos no pintan brillos** (`specular_factor = 0`): una luz cerca de la cámara se
   reflejaba entera en el barniz y la puerta salía blanca.
2. **La luz de sodio a 2100 K vuelve oliva el verde.** A 2300 K, con un relleno frío sin brillos, el
   esmalte sigue leyéndose verde botella y los brillos se quedan cálidos.
3. **Nunca negro puro de noche:** las esquinas salían a `#021714`; una luz de lavado de 110 W las
   sube sin matar el charco de luz.
4. **El fondo se calibra midiendo**, no copiando el hex del token: con el albedo `#C2D2C8`, el suelo
   de día salía casi blanco; con `#6F9483` a `#7FA493` sale celadón.

### 5.10.6 Cámaras y anclajes

| Cámara | Tipo | Para qué |
|---|---|---|
| `cam_heroe` | Perspectiva de 50 mm, desplazada para dejar sitio al menú | Portada, imagen para redes |
| `cam_frontal` | Ortográfica, 1,78 m de alto | Capas de interfaz y apertura: el dial SVG encaja exacto |
| `cam_axonometrica` | Ortográfica a 30° | Ciudad y plano ilustrado |
| `cam_plan` (en la prueba, `cam_briefing`) | Perspectiva de 35 mm con profundidad de campo f/1,4 | Fondos del plan del Jefe (efecto miniatura) |
| `cam_sprite` | Ortográfica lateral | Ferro |

**Anclajes.** El guion calcula, con la función `world_to_camera_view` de Blender, en qué píxel cae
lo que la interfaz tiene que superponer y lo guarda en `anclajes.json` junto a los renders.
En la capa frontal de 960 × 1200, el centro del dial cae en (527,2; 478,7) con un radio de 126,7 px;
a tamaño normal, (263,6; 239,3) y 63,4 px. Con esos números, el dial SVG cae exactamente sobre el
hueco del render [medido en la captura]. El dial del render y el SVG tienen que coincidir en el
fotograma 01: mismo cero arriba, mismo sentido de numeración y mismo radio.

### 5.10.7 Contorno (Line Art)

Objeto Grease Pencil con el modificador Line Art sobre la colección `caja`: contornos y pliegues a
120°, sin intersecciones; grosor de unos 1,5 px en el héroe y 1,9 px en la frontal (regla: radio =
grosor en píxeles ÷ 2 × metros por píxel); color tinta `#13281F` con opacidad 0,9 de noche y 0,8 de
día; remaches, marcas, números, letras y bocallave fuera del contorno. Con contorno se leen mejor el
moleteado del pomo, la placa y las bisagras, y el objeto casa con los retratos 2D. A tamaño normal el
trazo queda entre 0,75 y 1 px: suficiente; más fino desaparece.

![El render héroe de noche sin contorno, para compararlo con el de 5.10.2](plan/arte/pruebas/heroe_noche_sin_contorno.jpg)

### 5.10.8 Color: AgX y calibración por medición

- **Vista AgX con el aspecto «Medium High Contrast»** en todos los renders. Con la vista «Standard»,
  el barniz se quemaba y el latón viraba a cobre bajo la luz de sodio.
- **El hex de un token no se puede «clavar» en un render iluminado:** la placa de latón `#E2BC5E`
  mide `#9E5600` de noche y `#AC8B3E` de día en la capa frontal [medido]. Lo que se calibra son
  **zonas de control**: sobre todo el fondo, que tiene que parecerse al `esmalte` de la interfaz para
  que el render no parezca un recorte. Un guion (`medir_color.py`) mide el color medio de cada zona y
  falla si se aleja más de ΔE 6 del objetivo.

| Zona de control | Noche | Día |
|---|---|---|
| Fondo, esquina superior izquierda | Entre `#0F2621` y `#16332C` | Entre `#C9D8D0` y `#D8E4DC` |
| Esmalte, cara lateral en sombra (solo en el héroe: en la vista frontal no se ve) | Hacia `#2A5349` | Hacia `#1C3121` |
| Esmalte, panel de la puerta de la vista frontal (`[445, 415, 470, 425]`, dentro del hueco del dial) | `#3F5739` | `#3A6C5E` |
| Esfera del dial (marfil) | Al menos el 85 % de la luminancia de `#F1E8CF` | Al menos el 90 % |

La fila del panel lleva los colores **medidos** en el render de S6: no es un objetivo de diseño, sino un
vigía de que el aspecto no cambie sin querer. Con los objetivos de la cara lateral, el panel fallaba con
ΔE00 9,3 y 19,6 aunque la caja estuviera bien [medido en S6].

- **Sin bandas en los degradados de noche:** los maestros salen en PNG de 16 bits y los renders
  opacos se convierten a **AVIF de 10 bits**, que conserva 131 niveles en el degradado del fondo
  frente a 29 a 35 del AVIF de 8 bits, y además pesa menos (19,5 KB frente a 20,8 a 33,7 KB)
  [medido].

| Vista frontal con «Standard» (iteración 2) | La misma con AgX |
|---|---|
| ![Vista frontal de noche con la vista Standard: latón más cobrizo](plan/arte/pruebas/frontal_it2_noche.jpg) | ![Vista frontal de noche con AgX](plan/arte/pruebas/frontal_it2_noche_agx.jpg) |

### 5.10.9 Render por lotes desde la línea de órdenes

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" `
  -b --factory-startup --python-exit-code 1 `
  --python arte\scripts\render_lote.py -- --receta arte\recetas\caja-fuerte.toml --modo noche
```

| Opción | Por qué |
|---|---|
| `-b` | Sin ventana |
| `--factory-startup` | Ignora las preferencias del usuario: el resultado no depende de cómo esté configurado Blender |
| `--python-exit-code 1` | Si el guion falla, Blender devuelve 1. **Sin esta opción, un error de Python termina con código 0** y el lote parece correcto |
| `--` | Lo que va detrás llega al guion |

Receta de ejemplo (`arte/recetas/caja-fuerte.toml`), que es lo que lee `render_lote.py`:

```toml
blend = "blender/cajas/caja_fuerte.blend"
motor = "eevee"                 # nunca se mezclan motores dentro de una receta
vista = "agx"

[[salida]]
nombre = "comun_caja-fuerte-frontal"   # <ámbito>_<recurso>[-<variante>], 5.10.10
camara = "cam_frontal"
modos = ["noche", "dia"]
resolucion_2x = [960, 1200]
muestras = 64
transparente = true                    # la colección `escenario` se excluye sola
ocultar = ["caja/puerta/dial"]
anclajes = ["dial"]
control_color = [{ zona = [445, 415, 470, 425], noche = "#3F5739", dia = "#3A6C5E", tolerancia_de = 6 }]
```

La receta de la apertura añade una línea
`secuencia = { fotogramas = 24, fps = 30, accion = "apertura", curva = [0.5, 0.0, 0.1, 1.0] }`.

| Orden | Qué hace |
|---|---|
| `cargo xtask arte render` | Lanza Blender por receta y **salta lo que no ha cambiado** (guarda una huella del `.blend`, la receta, los guiones y la versión de Blender) |
| `cargo xtask arte convertir` | Maestros a AVIF y WebP en 1x y 2x, nombres con huella, `manifiesto.json`. **No vuelve a escribir** lo que viene de un maestro sin cambios (5.10.1) [S6] |
| `cargo xtask arte svg` (sin hacer) | Optimiza y comprueba los SVG (5.11) |
| `cargo xtask arte audio` (sin hacer) | Normaliza, codifica y arma los paquetes de efectos (5.13) |
| `cargo xtask arte comprobar` | Nombres, parejas AVIF y WebP y dimensiones, sin Blender ni Python: lo pasa la CI. Los créditos los mira `cargo xtask creditos`, y el peso, `cargo xtask presupuesto` |

Un Blender por tarjeta gráfica: dos procesos en paralelo no aceleran EEVEE y pueden quedarse sin
memoria.

### 5.10.10 Nombres, tamaños, formatos y pesos medidos

**Nombres:** `<ámbito>_<recurso>[-<variante>]_<modo>_<escala>[_<fotograma>].<huella>.<ext>`, por
ejemplo `p05_fondo-capa2_noche_1x.0c55e9f1.avif`. La huella (8 caracteres del SHA-256 del contenido)
permite guardar cada archivo en caché un año: si cambia, cambia el nombre.

| Clase | Tamaño a 1x (px) | 2x | Notas |
|---|---|---|---|
| Portada (ART-T01) | 1440 × 900 | 2880 × 1800 | La única imagen grande; se pide con prioridad alta |
| Caja frontal (ART-T02, ART-T03) | 480 × 600 | 960 × 1200 | De 9 a 19 KB en AVIF [medido] |
| Apertura (ART-S01) | 480 × 600 | 960 × 1200 | 2x solo con pantalla densa y 4 GB de memoria o más |
| Cerradura de cristal (ART-T04) | 360 × 360 | 720 × 720 | Capas |
| Fondos del plan del Jefe (F) | 1280 × 720 | No | Van desenfocados |
| Ciudad (ART-T06) | 1600 × 1000 | 3200 × 2000 | 2x solo al ampliar |
| Botín y recompensas (ART-T12) | 160 × 160 | 320 × 320 | |
| Ferro (ART-S05) | 96 × 72 por fotograma | 192 × 144 | Hoja de 6 × 3 |
| Imagen para redes (ART-A03) | 1200 × 630 | No | JPEG: las redes no leen AVIF |

Se renderiza siempre a 2x y el 1x se obtiene reduciendo (filtro Lanczos).

| Caso | Herramienta y ajustes |
|---|---|
| Opaco (portada, fondos, ciudad) | ffmpeg con libaom: AVIF de 10 bits, `-crf 30` |
| Con transparencia (capas, apertura) | Pillow 13: AVIF de calidad 62 (fijos) o 55 (secuencias), con `speed = 4`: a la misma calidad pesa un 13 % menos que con 6, a cambio de unos 40 s más por modo [medido en S6] |
| Respaldo | Pillow: WebP de calidad 82, transparencia al 90 |
| Iconos de la aplicación | Inkscape por línea de órdenes, de 0,7 a 0,9 s por exportación |

| Recurso | Tamaño | AVIF | WebP | PNG optimizado |
|---|---|---|---|---|
| Héroe noche 2x | 1600 × 1000 | 34 KB | 52 KB | 774 KB |
| Héroe noche 1x | 800 × 500 | 14 KB | 19 KB | 228 KB |
| Héroe día 2x | 1600 × 1000 | 31 KB | 47 KB | 784 KB |
| Frontal sin dial, noche 2x (alfa) | 960 × 1200 | 19 KB | 26 KB | 384 KB |
| Frontal sin dial, noche 1x (alfa) | 480 × 600 | 9 KB | 12 KB | 108 KB |
| Héroe noche 2x, AVIF de 10 bits | 1600 × 1000 | 19,5 KB | | |

Un AVIF pesa unas 25 veces menos que el PNG y, a calidad 62, no se distingue de él a tamaño real.

La apertura con la curva exacta pesa **458 KB de noche y 456 de día** a 2x. Con `speed = 6` no cabía en
los 500 KB: 506 y 523 [medido en S6].

### 5.10.11 Iteraciones y lecciones

![Primera iteración de noche: esmalte oliva, cara de la puerta casi quemada y nogal a rayas de cebra (compárese con el resultado final de 5.10.2)](plan/arte/pruebas/it01_noche.jpg)

| # | Qué se vio | Qué se cambió |
|---|---|---|
| 1 | Sodio a 2100 K y 5200 W: esmalte oliva y cara de la puerta casi quemada; pestillos asomando; nogal a rayas de cebra | Sodio a 1900 W y 2300 K; pestillos al ras; textura del nogal más fina |
| 2 | Día con fondo casi blanco; noche aún demasiado cálida | Relleno frío frontal más fuerte; albedos del fondo más oscuros |
| 3 | Caja de noche correcta, pero esquinas a `#021714`; día gris | Luz de lavado del fondo; albedo de día `#7FA493` |
| 4 | Fondo de noche demasiado turquesa (`#25635E`) | Lavado de 650 a 110 W; fondo `#143830` |
| 5 | Vista frontal quemada por el reflejo de los rellenos en el barniz | Rellenos sin brillos; AgX también en la frontal |
| 6 | El pomo de latón se ve oscuro en EEVEE (solo refleja lo que hay en pantalla) | Mundo más fuerte de noche; comparación con Cycles |

**Lecciones que cambian el pipeline:**

1. **Medir, no mirar en miniatura.** La primera vista previa parecía tener bandas enormes en el
   fondo; era el visor, que reducía colores. Desde entonces, toda decisión de color se apoya en
   mediciones de píxeles.
2. **API de Blender 5.2:** el motor se llama `BLENDER_EEVEE`; Grease Pencil es
   `bpy.data.grease_pencils` y el Line Art, un modificador del objeto; las luces tienen
   `use_temperature`; `Material.use_nodes` y `World.use_nodes` avisan de que desaparecen en Blender
   6.0 y no se usan en los guiones nuevos.
3. **Los detalles pequeños, fuera del contorno**, o se convierten en manchas.
4. **La fuente de las placas** es Besley (no estaba instalada y la prueba usó Georgia). El TTF de origen
   no se versiona: el guion de fuentes lo descarga, comprobando su SHA-256, a `target/fuentes/origen/`
   [S11]; quien haga los renders lo copia de ahí a `arte/fuentes/`, del mismo *commit* de la fuente.
5. La **versión de Blender se fija** en las recetas y en el manifiesto: una actualización a 5.3 o
   6.0 puede cambiar el aspecto (riesgo AR5).

[Detalle: pipeline 3D completo](plan/secciones/arte-y-audio-produccion.md#3-pipeline-3d-con-blender-52)
y [la prueba real](plan/secciones/arte-y-audio-produccion.md#314-la-prueba-real-caja-fuerte-con-su-dial)

---

## 5.11 Pipeline 2D: Inkscape y SVG

### 5.11.1 Herramientas y carpetas

| Herramienta | Versión | Uso |
|---|---|---|
| Inkscape | 1.4.2 | Iconos, logo, placas, retratos, insignias, piezas de láminas; exportación PNG por línea de órdenes [medido] |
| SVGO | 4.1.0 (MIT) | Optimización de los SVG [verificado en npm] |
| Python (`generar_svg.py`) | 3.15 | SVG que salen de datos: dial, ruedas, plano de la Línea 1 [medido] |
| Componentes Svelte 5 | | Láminas generadas desde la disposición que calcula el núcleo |
| Krita (opcional) | | Bocetos de retratos antes de vectorizarlos |

Las fuentes SVG se ordenan en `arte/svg/` por familias: identidad, iconos (uno por archivo, que se
juntan en `iconos.svg`), interfaz, láminas (piezas que se juntan en `laminas.svg`), personajes (una
carpeta por personaje y un archivo por expresión) e insignias; y una carpeta `generados/` para lo
que sale de guiones (dial, ruedas, plano de la Línea 1), que no se edita a mano.

### 5.11.2 Convenciones

| Regla | Detalle | Por qué |
|---|---|---|
| `viewBox` siempre | Iconos `0 0 24 24`; dial `0 0 200 200`; placas en 9 zonas | Escalar sin perder nitidez |
| **Iconos con `currentColor`** | `fill="none" stroke="currentColor" stroke-width="1.75"` | Heredan el color del texto y cambian con el modo |
| **Objetos con material: color literal y clase** | `fill="#E2BC5E" class="dial-laton"`; el CSS del juego hace `.dial .dial-laton { fill: var(--dial-laton) }` | Inkscape y los rasterizadores ven el color real; el juego aplica el modo. **Nunca `var()` dentro de un atributo**: Inkscape lo pinta negro [medido] |
| Capas con nombre | `<g id="luz">`, `<g id="sombra">`, `<g id="contorno">` en personajes; `<g id="esfera">` en el dial | Teñir y animar por partes |
| Texto real | `<text>` con Besley en números del dial, sellos y láminas | Se lee, se escala y lo lee el lector de pantalla cuando no es decorativo |
| Accesibilidad | Decorativos: `aria-hidden="true"`. Con significado: `role="img"`, `<title>` y, en láminas, `<desc>` | |
| **Comentarios sin dos guiones seguidos** | Un comentario XML no puede contener `--`, y los nombres de variables CSS empiezan así | Inkscape rechazó el archivo entero [medido] |
| Sin imágenes incrustadas | Nada de `<image href="data:...">` | Peso y modos |
| Identificadores únicos | Gradientes con prefijo del componente | Dos SVG en la misma página con el mismo id se pisan |
| Grosores | 1,75 px iconos, 2,5 px personajes, 1,5 px láminas | |
| Movimiento | Lo anima el componente con CSS (`transform`, `opacity`); nunca animaciones dentro del archivo | Respeta los ajustes de movimiento |

### 5.11.3 Cómo cambia de modo un SVG

```mermaid
flowchart TB
  T["tokens.toml"] --> CSS["tokens.css<br/>data-tema = noche o dia"]
  CSS --> I["Iconos<br/>currentColor = color del texto"]
  CSS --> O["Objetos (dial, placa, insignias)<br/>clase de material + tinte de luz por modo"]
  CSS --> L["Láminas generadas<br/>var(--mem-...) escrito por el componente"]
  CSS --> P["Retratos<br/>capas luz y sombra teñidas por modo"]
```

Los SVG generados por código (láminas, plano) sí pueden escribir `var()` en sus estilos, porque
nunca pasan por Inkscape.

### 5.11.4 Retratos, optimización y comprobaciones

**Retratos:** boceto en papel o Krita; calco en Inkscape con la herramienta Bézier; capas
obligatorias `contorno`, `base`, `luz`, `sombra`, `detalle` y `expresion`; las seis expresiones solo
cambian la capa `expresion` (y a veces las cejas), así que se exporta un SVG base y uno ligero por
expresión; prueba de silueta; exportación a SVG plano y SVGO.

**SVGO 4.1** con `multipass`, dos decimales, sin limpiar identificadores (los usan el CSS y `<use>`),
conservando roles y atributos ARIA y sin pasar estilos a línea (las clases de material tienen que
sobrevivir). En SVGO 4, `removeViewBox` y `removeTitle` ya no están en el conjunto por defecto
[verificado]; y la 4.1.0 corrige fallos de seguridad de la 4.0.

**Comprobaciones que hacen fallar la CI:** cada SVG tiene `viewBox`; no hay `<image>`, `<script>`,
atributos `on*=` ni `var(` en atributos de los SVG fuente; los iconos usan `currentColor` y no tienen
colores literales; ningún comentario contiene `--`; cada identificador es único en el paquete; el
peso tras comprimir cabe en su presupuesto.

**Lo que enseñó la prueba 2D:** el híbrido funciona (la capa 3D sin dial y el dial SVG se ven como
una sola pieza, de noche y de día); `var()` en atributos lo acepta el navegador pero no Inkscape;
hace falta un tinte de luz por modo para el latón del dial; y sin conexión las fuentes caen a
Georgia, así que la tipografía real solo se revisa con las fuentes autoalojadas.

[Detalle: pipeline 2D](plan/secciones/arte-y-audio-produccion.md#4-pipeline-2d-inkscape-y-svg)

---

## 5.12 Lista maestra de recursos, por prioridad

### 5.12.1 Cómo leer las tablas

- **Identificadores:** A (identidad), U (interfaz), IC (iconos, en 5.6.1), D (piezas de láminas), P
  (personajes), I (insignias), T (objetos y escenas 3D), F (fondos por parada), S (secuencias), X
  (texturas, en 5.5.4) y SFX, AMB y MUS (audio, en 5.13).
- **Prioridad:** **MVP** = hito H1, la primera versión jugable («La primera noche»: paradas 0 a 2,
  la opción que elegiste en la decisión **[usuario U03]** el 16-12-2026); **Alfa** = hito H2
  (paradas 0 a 6); **1.0**; **Exp.** = expansión posterior. Con ese MVP, los fondos y personajes de
  la primera columna quedan como están (K77). Cuando esta columna y el capítulo 7 no coinciden, **manda
  el alcance de 7.4.4** (H1) y de 7.4.1 f (personajes por hito).
- **Modo:** «tokens» = un solo archivo que cambia con el CSS; «2 renders» = un archivo por modo;
  «neutro» = igual en los dos.
- **Peso objetivo:** transferido, por modo, normalmente a 2x en AVIF; los SVG, comprimidos con brotli.

**Identidad e interfaz**

| Id | Recurso | Técnica | Modo | Prioridad | Peso objetivo |
|---|---|---|---|---|---|
| ART-A01 | Logo «Revientacajas» fileteado (horizontal, apilado, una tinta, reducido) | SVG | tokens | MVP | ≤ 12 KB |
| ART-A02 | Icono de la aplicación: dial con bocallave (de 16 a 1024 px, `.ico`, favicon) | SVG a PNG | neutro | MVP | ≤ 4 KB el SVG |
| ART-A03 | Imagen para redes (1200 × 630) | Render y logo, JPEG | noche | MVP | ≤ 120 KB |
| ART-A04 | Pantalla de carga: dial girando en trinquete | SVG y CSS | tokens | MVP | ≤ 3 KB |
| ART-A05 | Cinta con el lema «Las cajas no se fuerzan: se entienden» | SVG con texto real | tokens | 1.0 | ≤ 4 KB |
| ART-U01 | Placa de latón con tornillos y chaflán (también la placa pequeña «Versión temprana 0.1» de la portada [usuario U05]) | SVG en 9 zonas | tokens | MVP | ≤ 2 KB |
| ART-U02 | Botones: latón, esmalte, texto y peligro (granate) | CSS y textura | tokens | MVP | |
| ART-U03 | Interruptor de baquelita | SVG | tokens | MVP | ≤ 1,5 KB |
| ART-U04 | Regulador (mando de radio) | SVG | tokens | MVP | ≤ 2 KB |
| ART-U05 | **Dial** (2 a 6 posiciones, 100 marcas, números reales) | SVG | tokens de material y tinte de luz | MVP | ≤ 4 KB |
| ART-U06 | Ruedas de combinación (3 a 10) | SVG generado | tokens | MVP | ≤ 2 KB |
| ART-U07 | Pilotos (forma propia por estado) | `<symbol>` | tokens | MVP | ≤ 1 KB |
| ART-U08 | Etiqueta de equipaje | CSS y SVG del ojal | tokens | MVP | ≤ 1 KB |
| ART-U09 | Ficha del Escribano | CSS y textura de papel | tokens | MVP | |
| ART-U10 | Ventanilla de código | CSS | tokens | MVP | |
| ART-U11 | Marco de lámina | CSS | tokens | MVP | |
| ART-U12 | Iconos (70, en 5.6.1) | Paquete `<symbol>` | `currentColor` | MVP | ≤ 15 KB en total |
| ART-U13 | Pestillos de la cámara (15, con el concepto grabado) | SVG generado | tokens | MVP | ≤ 4 KB |
| ART-U14 | Llavero: 4 tallas × 3 óxidos y la marca «estuvo pulida» (K66) | `<symbol>` | tokens | Alfa (el llavero llega en H2) | ≤ 3 KB |
| ART-U15 | Disco de parada con anillo de muescas, en sus cinco estados (también «Sin servicio todavía»: contorno discontinuo y tablilla colgada con una raya [usuario U05]) | SVG generado | tokens | MVP | ≤ 1 KB |
| ART-U16 | Plano esquemático de la Línea 1 (con un enlace real por parada) | SVG | tokens | MVP | ≤ 18 KB |
| ART-U17 | Luz de sodio de la apertura | Degradado CSS | tokens | MVP | |
| ART-U18 | Ornamento fileteado (esquinas, volutas) | SVG | tokens | 1.0 | ≤ 6 KB |

**Piezas de láminas** (el resto de cada lámina lo dibuja el código; 5.8.8)

| Id | Recurso | Paradas | Prioridad | Peso objetivo |
|---|---|---|---|---|
| ART-D01 | Bandeja y casilleros por tipo (sellado, con tapa, tapado) | 1 a 5 | MVP | Código |
| ART-D02 | Consigna: taquilla ocupada, vacía, vaciándose | 5, 6, 10 | Alfa | Código |
| ART-D03 | Llave patentada con chapa (dirección, ocupado, capacidad) | 5 en adelante | Alfa | ≤ 1,5 KB |
| ART-D04 | Pase de visita y pase de obra | 6 en adelante | Alfa | ≤ 2 KB |
| ART-D05 | Sellos «Movido», «Conforme», «Simplificado» (texto real) | Todas | MVP | ≤ 2 KB |
| ART-D16 | Máquina del Escribano (prólogo: hoja, máquina, pantalla) | 0 | MVP | ≤ 6 KB |
| ART-D17 | Cono de linterna de la inspectora | Pánicos | MVP | ≤ 1 KB |
| ART-D06 | Cintas de tiempo e hilos de latón | 6, 13 | Alfa (cintas) y 1.0 (hilos) | Código |
| ART-D07 | Selector rotativo y rampas clasificadoras | 8 | 1.0 | Código |
| ART-D08 | Apartado de correos y telegrama (`Some`, `None`, `Ok`, `Err`) | 8, 11 | 1.0 | ≤ 3 KB |
| ART-D09 | Cinta de teletipo UTF-8 | 6 (sala B), 10 | Alfa | Código |
| ART-D10 | Estante extensible con mudanza | 6, 10 | Alfa | Código |
| ART-D11 | Guardarropa con resguardos | 10 | 1.0 | Código |
| ART-D12 | Insignias de gremio y molde ajustable | 12 | 1.0 | ≤ 3 KB |
| ART-D13 | Cinta transportadora y navaja con bolsillo | 15 | 1.0 | Código |
| ART-D14 | Organigrama del Ayuntamiento | 9 | 1.0 | Código |
| ART-D15 | Maqueta de ensayos (verde y rojo) | 14 | 1.0 | ≤ 3 KB |

**Personajes e insignias** (aspecto y expresiones en 5.6.2)

| Id | Recurso | Tamaño | Prioridad | Peso objetivo |
|---|---|---|---|---|
| ART-P01 | El Jefe: busto × 6 y cuerpo entero | 200 × 240 y 360 × 720 | MVP (3 expresiones y cuerpo entero), v0.3 (6) | ≤ 14 KB por expresión |
| ART-P02 | Reme: busto × 6 | 200 × 240 | MVP (3 expresiones), v0.3 (6) | ≤ 14 KB |
| ART-P03 | El Tuerto y su carrito: busto × 6 | 200 × 240 | MVP (3 expresiones y carrito), v0.3 (6) | ≤ 16 KB |
| ART-P04 | El Escribano en su ventanuco: leyendo, aprobando, rechazando | 120 × 120 | MVP | ≤ 10 KB |
| ART-P05 | El Palanca | 200 × 240 | MVP (2 expresiones), Alfa (4), v0.3 (6) | ≤ 14 KB |
| ART-P06 | La inspectora Montero y su cono de linterna | 200 × 240 | MVP (2 expresiones), Alfa (4), v0.4 (6) | ≤ 14 KB |
| ART-P07 | Jugador: 3 siluetas, pañuelo como variable CSS | 200 × 240 | MVP | ≤ 8 KB |
| ART-P08 | Ferro: hoja de sprites (andar 8, señalar 4, celebrar 6) | 96 × 72 por fotograma | MVP | ≤ 40 KB por modo |
| ART-I01 | Insignia esmaltada: un dibujo central por insignia; marco y metal por componente | 64 × 64 (estuche), 96 × 96 (aviso) | MVP 12, Alfa 40, 1.0 118 | ≤ 3 KB cada una |
| ART-I02 | Estuche de terciopelo (fondo) | 1200 × 420, 2 renders | 1.0 | ≤ 60 KB |

**Objetos y escenas 3D**

| Id | Recurso | Motor | Modo | Prioridad | Peso objetivo |
|---|---|---|---|---|---|
| ART-T01 | Puerta de la cámara del Banco Central, 15 pestillos en capas (portada y final) | Cycles | 2 renders | MVP | ≤ 110 KB a 2x + ≤ 25 KB de pestillos. La primera pantalla del móvil de referencia pide la 1x, que entra en los 60 KB de arte de 6.12.1 (K123) |
| ART-T02 | **Caja fuerte** frontal sin dial | EEVEE | 2 renders | MVP | ≤ 25 KB (medido: 19 KB) |
| ART-T04 | Cerradura de cristal en corte: fondo, cerca y pestillos (las ruedas en SVG) | EEVEE, capas | 2 renders | MVP | ≤ 60 KB el juego de capas |
| ART-T09 | Modelo de Ferro con esqueleto | `.blend` | | MVP | |
| ART-T03 | Hucha, caja del distrito y cámara de banco (frontales sin dial) | EEVEE | 2 renders | MVP (la hucha, que ya sale en el prólogo); Alfa (caja del distrito); 1.0 (cámara) | ≤ 30 KB cada una |
| ART-T06 | Ciudad en axonometría, capa de ventanas encendidas y polígonos por parada | Cycles y JSON | 2 renders | 1.0 | ≤ 250 KB + ≤ 15 KB |
| ART-T08 | Kit modular de ciudad (fachadas, farolas, tranvía, grúa) | `.blend` | | 1.0 | |
| ART-T11 | Interior de la cámara final: el taller de Ferrán (el giro) | Cycles | noche | 1.0 | ≤ 110 KB |
| ART-T12 | Objetos de botín y recompensa (lingotes, lupa de tasador, martillo de subastas, carné) | EEVEE | neutro | 1.0 | ≤ 8 KB cada uno |
| ART-T10 | Cerradura de cristal en tiempo real | glTF | tokens | Exp. | ≤ 1,5 MB |

**Fondos del plan del Jefe por parada** (1280 × 720, dos capas, ≤ 70 KB por modo cada uno)

| Id | Lugar | Elementos | Luz de noche | Luz de día | Prioridad |
|---|---|---|---|---|---|
| F00 | Estación del Norte | Marquesina, consigna, reloj de andén, vapor | Farolas de sodio, lluvia | Luz gris de estación | MVP |
| F01 | Barrio de los Casilleros | Oficina de apartados, casilleros con etiqueta | Ventana de la oficina | Sol nublado | MVP |
| F02 | Mercado de Pesos y Medidas | Puestos cerrados, básculas, toldos | Bombillas de feria | Mañana de mercado | MVP (K77) |
| F03 | Calle de los Oficios | Relojería La Puntual, sastrería, cerrajería | Escaparates | Mediodía | Alfa |
| F04 | Cocheras del Tranvía | Agujas, vía circular, tranvías | Arcos eléctricos azules y sodio | Lucernario | Alfa |
| F05 | El Puerto | Consigna del muelle, grúas, niebla | Farolas, faro | Niebla blanca | Alfa (K77) |
| F06a | Archivo Municipal: sala «Ventanillas de consulta» | Ventanillas, ficheros | Lámparas verdes de mesa | Ventanales | Alfa |
| F06b | Archivo Municipal: «Sala de recortes» (K10) | Mesas de recortes de prensa, tijeras, teletipo | Lámparas | Ventanales | Alfa |
| F07 | La Jefatura | Sala de fichas, máquinas de escribir | Flexos | Persianas | 1.0 |
| F08 | Casino Oriente | Ruleta, lámparas de araña | Lámparas cálidas | Cerrado, persianas | 1.0 |
| F09 | El Ayuntamiento | Escalera monumental, ventanillas | Apliques | Cúpula | 1.0 |
| F10 | Gran Hotel Continental | Recepción, ascensor de reja, guardarropa | Arañas | Mañana | 1.0 |
| F11 | Correos y Telégrafos | Tubos neumáticos, clasificadoras | Lámparas industriales | Lucernario | 1.0 |
| F12 | Barrio de los Gremios | Fragua, insignias en las puertas | Fuego de fragua | Patio | 1.0 |
| F13 | La Torre del Reloj | Engranajes, esfera retroiluminada | Esfera encendida | Contraluz | 1.0 |
| F14 | La Maqueta | Almacén abandonado, maqueta del Banco | Flexo sobre la maqueta | Claraboya | 1.0 |
| F15 | La Conservera del Muelle | Cintas, latas, vapor | Fluorescentes verdosos | Naves abiertas | 1.0 |
| Fbanco | Banco Central (vestíbulo) | Mármol, ventanillas, cámara al fondo | Luz de emergencia | Lucernario | 1.0 |
| Fepi | Epílogo: la nueva cámara de la ciudad | Tu cerradura instalada | Amanecer | | 1.0 |

**Secuencias**

| Id | Recurso | Fotogramas | Prioridad | Peso objetivo (2x, un modo) |
|---|---|---|---|---|
| ART-S01 | Apertura de la caja fuerte (completa) | 24 a 30 fps | MVP | ≤ 500 KB en AVIF (458 de noche y 456 de día [medido en S6]) |
| ART-S01b | Apertura corta de la caja fuerte: secuencia propia (5.7.4) [usuario rev. 1.7] | Por fijar al hacerla | MVP | Por medir; aparte de los 500 KB de ART-S01 |
| ART-S05 | Ferro: andar, señalar, celebrar | 18 | MVP | ≤ 40 KB |
| ART-S02 | Apertura de la hucha | 16 | 1.0 (en el MVP la hucha usa su render ART-T03 con la apertura corta de la caja fuerte) | ≤ 220 KB |
| ART-S03 | Apertura de la cámara de banco | 24 | 1.0 | ≤ 650 KB |
| ART-S04 | Cámara final: 15 pestillos y puerta redonda. **Hecha** en SVG, sin fotogramas (6.15, punto 137) | 36 | 1.0 | ≤ 1,4 MB (una vez en el juego) |
| ART-S06 | Destello de la insignia | 8 | 1.0 | ≤ 12 KB |

### 5.12.2 Recuento y peso total

| Bloque | Archivos publicados (aprox.) | Peso si se visita todo, en un modo |
|---|---|---|
| Identidad, interfaz, iconos, láminas, retratos e insignias (SVG) | ≈ 260 (con los 118 dibujos de insignias) | ≈ 0,8 MB [cálculo] |
| Renders fijos (T, F, ART-I02) | ≈ 70 × 2 formatos × 2 modos | ≈ 2,3 MB |
| Secuencias (S) | ≈ 820 | ≈ 2,9 MB |
| Audio | ≈ 120 (Opus y AAC) | ≈ 21 MB |
| **Total** | **≈ 1600** | **≈ 27 MB**, sin la interfaz ni el núcleo |

El audio es el 80 % del peso: por eso se carga después del arte, solo si el sonido está activado y
nunca en la primera pantalla. (La sección de arte contaba 40 insignias; el canon sube a 118 y esta
edición ajusta el recuento de SVG.)

### 5.12.3 Plan de producción

Estimaciones para una persona que aprende mientras produce, con ayuda de los guiones [estimación].

| Fase | Recursos | Herramienta | Esfuerzo | Resultado visible |
|---|---|---|---|---|
| Spike de arte (S6) | Biblioteca de materiales y luces, ART-T02 con receta, ART-S01, anclajes, conversión y el reproductor de la apertura en Svelte | Blender y Python | 3 días | La apertura en el navegador, noche y día, dentro del presupuesto |
| MVP 1: identidad e interfaz | ART-A01 a ART-A04, ART-U01 a ART-U13 y ART-U15 a ART-U17, iconos del MVP (≈ 55), ART-D01, ART-D05, ART-D16 y ART-D17 (ART-U14 y ART-D02 a ART-D04 pasan a la alfa) | Inkscape y `generar_svg.py` | 2 a 3 semanas | Rebanada vertical vestida |
| MVP 2: 3D imprescindible | ART-T01, ART-T02, ART-T03 (solo la hucha, K127), ART-T04, ART-T09 y ART-P08, F00, F01, F02 | Blender | 2 a 3 semanas | Portada, caja y tres lugares |
| MVP 3: personajes | ART-P01 a ART-P04 y ART-P07; ART-P05 y ART-P06 con 2 expresiones; las 12 insignias | Inkscape (y Krita) | 3 a 4 semanas | El plan del Jefe con retrato |
| MVP 4: sonido | Los 21 efectos de 7.4.4 (SFX01 a SFX19, SFX21 y SFX24; `ferro_pasos`, `tranvia` y `llave_oxidada` llegan en la alfa), ambientes de portada y paradas 0 a 2, una pista de música por lugar | Grabadora, Audacity, ffmpeg | 2 semanas | Juego con sonido y subtítulos |
| Alfa | ART-T03 (caja del distrito), F03 a F06b, ART-D06, ART-D09, ART-D10, 40 insignias, ambientes y música de las paradas 3 a 6 | Todas | Con el hito H2 | El Puerto y el Archivo |
| 1.0 | ART-T03 (cámara de banco), ART-T06, ART-T11, ART-T12, ART-I02, F07 a Fepi, ART-S02 a ART-S04, ART-D07, ART-D08, ART-D11 a ART-D15, ART-U18, ART-A05, resto de iconos e insignias (118), capas de música | Todas | 4 a 6 meses | Versión 1.0 |
| Exp. | ART-T10 y los lugares de la temporada 2 | Blender | | |

```mermaid
gantt
  title Producción de arte y audio (orientativa)
  dateFormat YYYY-MM-DD
  axisFormat %d %b
  section Spike
  S6 arte y apertura            :s6, 2027-01-11, 3d
  section MVP
  Identidad e interfaz          :m1, 2027-02-15, 15d
  3D imprescindible             :m2, 2027-02-15, 15d
  Personajes                    :m3, after m1, 25d
  Sonido MVP                    :m4, after m2, 12d
  section 1.0
  Fondos, cajas y secuencias    :v1, after m4, 60d
  Insignias, láminas y resto    :v2, after m3, 60d
  Música por capas (encargo)    :v3, after m4, 75d
```

[Detalle: lista maestra](plan/secciones/arte-y-audio-produccion.md#2-lista-maestra-de-recursos) y
[plan de producción](plan/secciones/arte-y-audio-produccion.md#8-plan-de-producción)

---

## 5.13 Audio

### 5.13.1 Concepto sonoro

**Mecánica de precisión en una ciudad que llueve.** Todo lo que el jugador toca suena a pieza de
metal bien ajustada: el dial hace tic, las ruedas hacen clic, la cerca hace clac. La música es jazz
negro de salón con color hispano (bandoneón, trompeta con sordina, contrabajo, escobillas, piano,
vibráfono) y **crece contigo**: cada rueda que alineas añade un instrumento. El fallo no suena a
castigo: suena a máquina de escribir que llega al final de la línea. Hay que volver a empezar la
línea, nada más.

Sin voces dobladas en la versión 1 (recomendación de la decisión **[usuario U16]**): cada personaje
tiene su firma sonora con efectos (la pluma y el mecanismo del Escribano, el clic-clic de Ferro, la
linterna y los pasos de la inspectora) y todo el diálogo es texto. Hasta que haya voces, el
regulador «Voces y murmullos» no aparece.

### 5.13.2 Ambientes por lugar

Cada ambiente es un **bucle base de 30 a 40 s** más **sonidos sueltos al azar** (gaviotas, sirena,
campana) cada 8 a 25 s, con volumen y posición aleatorios: así no se nota la repetición sin pagar un
bucle de más de un minuto.

| Lugar | Bucle base | Sueltos | De dónde sale |
|---|---|---|---|
| Portada | Lluvia fina sobre chapa | Tranvía lejano, zumbido de farola | Candidatos CC0 de lluvia sobre metal en Freesound |
| 0 Estación del Norte | Lluvia en la marquesina | Silbato lejano, vapor | Freesound; Sonniss |
| 1 Barrio de los Casilleros | Gotas en canalones | Radio lejana, perro | Grabación propia; Sonniss |
| 2 Mercado de Pesos y Medidas | Murmullo apagado, toldos al viento | Básculas | Sonniss |
| 3 Calle de los Oficios | Relojes de pared | Lima sobre metal, máquina de coser | Grabación propia |
| 4 Cocheras del Tranvía | Cables eléctricos zumbando | Campanas, ruedas en curva | Freesound (tranvías) |
| 5 El Puerto | Olas contra el muelle | Gaviotas, **sirena de niebla**, cadenas | Freesound (sirenas CC0) |
| 6 El Archivo Municipal | Silencio de biblioteca, reloj | Pasos, hojas | Grabación propia |
| 7 La Jefatura | Máquinas de escribir | Teléfono de baquelita, radio policial | Freesound |
| 8 Casino Oriente | Murmullo de sala | Ruleta, fichas, vasos | Kenney *Casino Audio*; Sonniss |
| 9 El Ayuntamiento | Sala de mármol | Sellos de goma, ventanillas | Grabación propia |
| 10 Gran Hotel Continental | Vestíbulo, piano del salón | Ascensor de reja, timbre de recepción | Sonniss; grabación propia |
| 11 Correos y Telégrafos | Clasificadoras | Morse, tubos neumáticos | Morse sintetizado (exacto y libre); Sonniss |
| 12 Barrio de los Gremios | Fragua, fuelles | Yunque | Sonniss |
| 13 La Torre del Reloj | Engranajes enormes, tictac grave | Palomas, campanada | Grabación propia; Sonniss |
| 14 La Maqueta | Almacén vacío | Goteras, tiza | Sintetizado (6.15, punto 127) |
| 15 La Conservera del Muelle | Cintas transportadoras | Vapor, latas | Sintetizado (6.15, punto 132) |
| ★ Banco Central | Silencio con presión, ventilación | Latido del gran mecanismo | Sintetizado (6.15, punto 138) |

### 5.13.3 Efectos de sonido

La grabación propia es la opción preferida para lo que el jugador oye cientos de veces (dial,
ruedas): es lo que hará que el juego suene distinto. Los candidatos de Freesound se escuchan y se
confirma su licencia en la ficha antes de descargarlos.

| Id | Evento | Sonido | Fuente preferida y alternativa | Duración | Variaciones | Subtítulo |
|---|---|---|---|---|---|---|
| SFX01 `ui_tecla` | Pulsar un botón | Tecla de baquelita | Grabación; Kenney *Interface Sounds* (CC0) | 40 ms | 4 | (ninguno) |
| SFX02 `ui_interruptor` | Interruptor | Palanca de interruptor | Grabación; Kenney *UI Audio* | 80 ms | 2 | [interruptor] |
| SFX03 `ui_regulador` | Mover un regulador | Muesca de mando de radio | Grabación; Kenney | 30 ms | 3 | (ninguno) |
| SFX04 `dial_trinquete` | Elegir opción | Tic del dial | **Candado de combinación grabado**; Freesound 678254 (CC0, verificado) | 35 ms | 6, tono ±3 % | [tic del dial] |
| SFX05 `rueda_alineada` | Acierto | Clic metálico grave con resonancia corta | Grabación; Kenney *Impact Sounds* | 250 ms | 3 | [la rueda encaja] |
| SFX06 `cerca_cae` | Última rueda | «Clac» grave | Grabación de un cerrojo | 300 ms | 1 | [clac] |
| SFX07 `pestillo` | Apertura | Pasador deslizando | Grabación; Kenney | 150 ms | 4 | [pestillos] |
| SFX08 `puerta_abre` | Apertura | Bisagra pesada y aire | Grabación de una puerta metálica y aire sintetizado | 1,2 s | Por tipo de caja | [la puerta se abre] |
| SFX09 `luz_dentro` | Apertura | Pad cálido de vibráfono | Composición con muestras VCSL (CC0) | 1,5 s | 1 | (música) |
| SFX10 `sello_conforme` | Compila | Sello de goma sobre papel | Grabación; candidatos CC0 | 200 ms | 2 | [sello: conforme] |
| SFX11 `escribano_lee` | Compilando | Mecanismo de relojería y pluma, en bucle | Grabación | Bucle | 1 | [el Escribano lee] |
| SFX12 `escribano_rechaza` | No compila o respuesta incorrecta | Carro de máquina de escribir y campanilla de fin de línea | Grabación; candidatos CC0 | 600 ms | 2 | [ding: no compila] |
| SFX13 `nota_margen` | Aviso del compilador | Lápiz rápido | Grabación | 250 ms | 2 | [nota al margen] |
| SFX14 `alarma_suave` | Fallo en una caja normal | Campanilla de recepción doble | Grabación; Kenney *Casino Audio* | 500 ms | 1 | [alarma] |
| SFX15 `alarma_general` | Alarma en la caja del distrito | Timbre eléctrico filtrado por debajo de 4 kHz | Síntesis (Surge XT) | 1,5 s | 1 | [alarma general] |
| SFX16 `linterna` | Pánico al ejecutar | Clic de linterna y dos pasos | Grabación; Sonniss | 400 ms | 1 | [llega la inspectora] |
| SFX17 `estetoscopio` | Pista 1 | Latido amortiguado | Síntesis | 800 ms | 1 | [escuchas la cerradura] |
| SFX18 `monedas` | Botín | Monedas en una bolsa de tela | Grabación; candidatos CC0 | 600 ms | 3 | [monedas] |
| SFX19 `insignia` | Insignia conseguida | Alfiler en terciopelo y tres notas de trompeta con sordina | Grabación y composición | 1 s | Según el metal | [insignia conseguida] |
| SFX20 `ferro_pasos` | Ferro camina | Clic-clic de juguete de cuerda | Grabación | Bucle | 1 | (ninguno) |
| SFX21 `ficha_papel` | Aparece una ficha | Papel | Grabación; Kenney | 150 ms | 3 | (ninguno) |
| SFX22 `tranvia` | Viajar en el plano | Campana de tranvía | Candidatos CC0 | 700 ms | 1 | [tranvía] |
| SFX23 `llave_oxidada` | Una llave pide repaso | Llave en una cerradura oxidada | Grabación | 300 ms | 1 | [llave oxidada] |
| SFX24 `modo_luz` | Cambiar de modo | Interruptor de pared de porcelana | Grabación | 120 ms | 2 | [interruptor de la luz] |

**Kit de grabación propuesto** (barato y suficiente): un candado de combinación, un manojo de llaves
y una cerradura vieja, una máquina de escribir de segunda mano, un timbre de recepción, un sello de
goma, monedas y una bolsa de tela; un micrófono USB de condensador o el móvil en una habitación con
mantas; Audacity para recortar.

### 5.13.4 Música

**Tema principal: «El golpe del siglo».** Construido sobre un motivo de cuatro notas que imita una
combinación (cuatro tics del dial). Cada lugar rearmoniza y reinstrumenta el mismo motivo, así que la
ciudad suena a una sola pieza.

| Lugar | Arreglo | Lugar | Arreglo |
|---|---|---|---|
| Portada | Piano y contrabajo; la trompeta con sordina presenta el motivo | 8 Casino | Bolero con trompeta con sordina |
| 0 Estación | Piano solo | 9 Ayuntamiento | Marcha irónica con tuba |
| 1 Casilleros | Contrabajo en *pizzicato* y escobillas | 10 Gran Hotel | Trío de jazz de salón |
| 2 Mercado | Organillo en 3/4 | 11 Correos | Percusión en ritmo de morse y cuerdas |
| 3 Oficios | Marimba y percusión de taller | 12 Gremios | Percusión de forja |
| 4 Cocheras | *Swing* rítmico con clarinete | 13 Torre | Celesta sobre el tictac |
| 5 Puerto | Bandoneón lento y metales graves | 14 Maqueta | Vibráfono minimalista |
| 6 Archivo | Cuarteto de cuerda en *pizzicato* | 15 Conservera | Patrón mecánico en bucle |
| 7 Jefatura | *Ostinato* de contrabajo, caja con escobilla | ★ Banco | *Big band* con el motivo entero |
| | | Giro final | El motivo solo al piano, más lento |

**Capas por lugar** (cuatro pistas sincronizadas):

| Capa | Contenido | Duración | Canales | Peso (Opus) |
|---|---|---|---|---|
| 1, base | Contrabajo y escobillas: suena siempre | 16 compases (≈ 40 s a 96 pulsos por minuto) | Mono | ≈ 240 KB |
| 2, armonía | Piano o bandoneón: entra al empezar una caja | Igual | Estéreo | ≈ 320 KB |
| 3, melodía | Trompeta con sordina o clarinete: entra con la mitad de las ruedas alineadas | Igual | Mono | ≈ 240 KB |
| Remate (*tutti*) | *Big band* con el motivo completo, sin bucle: solo en la apertura | 6 a 8 s | Estéreo | ≈ 60 KB |
| **Total por lugar** | | | | **≈ 860 KB** |

19 lugares suman unos 16 MB de música. **En el MVP, una sola pista mezclada por lugar** (≈ 320 KB)
con piezas sencillas propias o con licencia CC0 o CC BY, y la decisión de encargar la música por
capas se toma en H2 (recomendación de la decisión **[usuario U09]**). Para componer en casa: **VCSL**
(pianos, vibráfono, marimba y percusión, CC0 [verificado]; sin contrabajo, trompeta ni acordeón),
**Salamander Grand Piano** (dominio público según su autor; se acredita por prudencia porque el
repositorio sigue con CC BY 3.0) y **VSCO 2 Community Edition** (CC0, lista de instrumentos sin
verificar). Para el **bandoneón** no hay biblioteca libre: encargo a un intérprete con cesión de
derechos por escrito, o acordeón sintetizado. Si hay presupuesto, lo recomendable es encargar el tema
y sus 19 arreglos con entrega de pistas separadas y cesión de derechos por contrato.

### 5.13.5 Música adaptativa

| Momento | Base | Armonía | Melodía | Remate |
|---|---|---|---|---|
| Plano, plan del Jefe | Suena | Callada | Callada | |
| Empezar una caja | Suena | Entra en el siguiente compás | Callada | |
| Mitad de las ruedas alineadas | Suena | Suena | Entra en el siguiente compás | |
| Fallo | Suena | Suena | Baja al 30 % durante 4 s | |
| Apertura | Se apaga en 300 ms | Se apaga | Se apaga | Suena en el instante del «clac» |
| Leer (plan, ficha, explicación) | **Toda la música baja 8 dB** en 120 ms: cuando se lee, la música se aparta | | | |

```mermaid
flowchart LR
  B["base"] --> BM["Bus música<br/>(−8 dB al leer)"]
  A["armonía"] --> BM
  M["melodía"] --> BM
  R["remate"] --> BM
  AMB["ambiente y sueltos"] --> BA["Bus ambiente"]
  SFX["efectos"] --> BE["Bus efectos"]
  UI["interfaz"] --> BI["Bus interfaz"]
  BM --> G["General"]
  BA --> G
  BE --> G
  BI --> G
  G --> MONO["Mono opcional"] --> LIM["Limitador"] --> D["Altavoces"]
```

Detalles que importan:

- Todo con **Web Audio** del navegador, sin bibliotecas (unas 150 líneas). Las capas arrancan a la
  vez y los cambios caen en el **siguiente compás**, con una rampa de medio segundo, para que nunca
  entre un instrumento a destiempo. Los bucles se definen **por número de compases**, no por la
  duración del archivo (el códec añade relleno: el tic de 45 ms dura 53 ms al decodificarlo
  [medido]).
- **El sonido empieza tras el primer gesto** del jugador (lo exigen los navegadores): la portada no
  suena hasta que se pulsa algo, y el botón de sonido se ve desde el principio.
- **Pestaña oculta:** el audio se suspende y vuelve al regresar («Silenciar al cambiar de ventana»,
  Sí por defecto).
- **Memoria:** las tres capas de un lugar ocupan unos 31 MB decodificadas y se liberan al salir. En
  equipos con 2 GB o menos, **música simple**: una sola pista que se transmite sin decodificarla
  entera, sin capas.
- **Variaciones:** cada efecto elige una variación al azar sin repetir la anterior y cambia su tono
  entre −3 % y +3 %.

### 5.13.6 Mezcla y niveles (punto de partida)

| Bus | Objetivo | Pico real máximo | Nota |
|---|---|---|---|
| Música | −20 LUFS integrados (al hacerla, a −18 tapaba los efectos) | −1,5 dBTP | Baja 8 dB al leer |
| Ambiente | −24 LUFS | −3 dBTP | Bucles normalizados sin fundidos |
| Efectos | Picos de −6 dBFS como mucho | −6 dBTP | |
| Interfaz | Picos de −12 dBFS como mucho | −12 dBTP | Discretos |

**Los volúmenes de Ajustes** siguen una curva, porque el oído no es lineal: 80 baja unos 4 dB, y 50, 12. El
limitador de los navegadores sube el conjunto 1,7 dB, y el motor los resta. Cada bus lleva además una fuente
muda: Chromium deja de calcular los que no suenan, y sus rampas de volumen se quedaban a medias [medido].

Se miden con ffmpeg (`loudnorm` en dos pasadas y `volumedetect`). En la prueba, la lluvia sintética
salió a −17,9 LUFS (hay que bajarla 6 dB para el bus de ambiente) y el tic del dial a −15 dBFS de
pico [medido]. Un limitador final evita saturar si coinciden muchos efectos. Son valores para ajustar
de oído: no hay un estándar único para juegos web.

### 5.13.7 Accesibilidad sonora

- **Ningún dato llega solo por sonido.** Todo sonido importante tiene su equivalente visual (piloto,
  ficha, texto).
- **Subtítulos de sonido activados por defecto** (K62): una banda visual abajo a la izquierda, como
  mucho 3 líneas de 2,5 s, con el texto de la columna «Subtítulo» entre corchetes; las repeticiones
  se agrupan («[tic del dial] ×3»). Al entrar en un lugar: «[lluvia; sirena de niebla a lo lejos]» y
  «[música: bandoneón lento]»; al cambiar de capa, «[entra la trompeta]». La banda lleva
  `aria-hidden="true"`: quien usa lector de pantalla ya recibe cada evento como texto («Ruedas
  alineadas: 3 de 4») y repetir «[tic del dial]» por voz solo añadiría ruido (el canon acepta esta
  desviación de arte, K75). Los textos viven en `contenido/sonidos.toml` y la CI falla si un efecto
  con subtítulo no tiene texto.
- **Volúmenes separados** (por defecto): General 80, Música 60, Ambiente 50, Efectos 80 e Interfaz
  60 (K63).
- **Audio en mono** para quien oye por un solo oído (No por defecto).
- **Modo calma:** sin alarmas sonoras (se cambian por la campanilla suave) y sin música de tensión. Los dos
  primeros pilotos no son una alarma: suena `escribano_rechaza`.
- **Alarma de la caja del distrito:** Timbre (por defecto), Campanilla suave o Solo visual. En las
  cajas normales, siempre la campanilla suave.
- **Sin agudos penetrantes:** nada de pitidos continuos por encima de 4 kHz en las alarmas.
- **Bajar la música al leer** (Sí, −8 dB) y **Música que crece con las ruedas** (Sí) se pueden apagar.
- Tecla `M`: silenciar o devolver el sonido en cualquier pantalla. No se recuerda al volver a abrir el juego.
- **Por decidir:** `escribano_rechaza` suena también cuando el código compila y la respuesta falla, y ahí su
  subtítulo, «[ding: no compila]», confunde.
- **Sin salida de sonido** (un equipo sin altavoces ni auriculares) es un caso normal: el juego sigue
  en silencio y no enseña ningún error [S7].

### 5.13.8 Formatos

| Uso | Códec y contenedor | Tasa | Canales | Respaldo |
|---|---|---|---|---|
| Efectos (paquetes) | Opus en WebM | 48 kbps | Mono | AAC en `.m4a`, 64 kbps |
| Ambientes | Opus en WebM | 40 a 48 kbps | Estéreo | AAC 64 kbps |
| Música: base | Opus en WebM | 48 kbps | Mono | AAC 64 kbps |
| Música: armonía y melodía | Opus en WebM | 64 kbps | Estéreo o mono | AAC 96 kbps |
| Maestros | WAV de 48 kHz y 24 bits | | | Git LFS en `arte/audio/` |

- **¿Por qué Opus en WebM y no en Ogg?** Safari solo lee Ogg desde la versión 18.4 (marzo de 2025) y,
  aun así, su decodificador falla con Ogg y Opus en algunas combinaciones, mientras que WebM y Opus
  funcionan; por eso el formato se elige con **una sonda real**: el juego intenta decodificar 20 ms
  de silencio en WebM tras el primer gesto y, si falla, usa AAC [verificado en informes de terceros;
  sin probar en un Mac]. En escritorio (WebView2, basado en Chromium) Opus funciona siempre.
- **Dónde se puede probar** [medido en S7]. El WebKit de Playwright para Windows no reproduce audio
  aunque `canPlayType` diga «probably»: el audio de WebKit solo se mide en Safari de verdad. Y Firefox
  sin ninguna salida de sonido da un error y, con varios `<source>`, se queda «sonando» sin avisar: la
  página elige la fuente con `canPlayType` y la pone en `src`, para que el error se vea (la CI, en
  7.6.4).
- **¿Por qué AAC y no MP3 de respaldo?** A igual tasa suena mejor y lo decodifica todo lo que
  decodifica MP3 (el canon acepta esta desviación frente a la arquitectura, K75).
- **Paquetes de efectos (*sprites* de audio):** todos los efectos van juntos en un archivo con 100 ms
  de silencio entre ellos y un JSON con dónde empieza cada uno: una sola descarga y una sola
  decodificación. Hay dos: `interfaz` y `apertura`.

| Archivo de prueba | Opus en WebM | Opus en Ogg | AAC | MP3 |
|---|---|---|---|---|
| [Tic del dial](plan/arte/audio-prueba/tic_dial.webm), 45 ms, mono | 1,2 KB | 0,8 KB | 1,4 KB | 0,8 KB |
| [Lluvia](plan/arte/audio-prueba/ambiente_lluvia_8s.webm), 8 s, estéreo | 63 KB | 60 KB | 96 KB | 95 KB |

### 5.13.9 Licencias y créditos (audio, imagen y fuentes)

| Licencia | ¿Se acepta? | Condiciones |
|---|---|---|
| CC0 1.0 | Sí | Se registra igualmente (autor, enlace, fecha) |
| CC BY 4.0 | Sí | Atribución en Créditos: «“título” de autor (enlace), con licencia CC BY 4.0», indicando si se modificó |
| SIL OFL 1.1 (fuentes) | Sí | `OFL.txt` junto a cada fuente |
| Licencia de Sonniss #GameAudioGDC | Sí, con cuidado | Libre de derechos y uso comercial; sin revender sonidos sueltos ni usarlos para entrenar IA; versión 2.0 desde el 27 de agosto de 2026; guardar copia de la licencia vigente |
| CC BY-NC 4.0, Sampling+ | **No** | No comerciales: cierran puertas |
| BBC Sound Effects (RemArc) | **No** | Uso personal y no comercial |
| Generado con IA | **No** en la versión 1 | Licencias de los datos de entrenamiento poco claras **[usuario U10]** |
| «Lo encontré en internet» | **No** | Sin licencia escrita no entra |

**Terceros ya identificados:** el HDRI `studio.exr` de Blender (Greg Zaal, Poly Haven, CC0
por confirmar en su ficha); los paquetes de Kenney (CC0); Freesound 678254 «Bank Vault Combination Lock Sound -
V6» de Pixeliota (CC0 [verificado]) y los candidatos CC0 de efectos y ambientes, que se confirman
ficha a ficha; Sonniss; VCSL; Salamander Grand Piano; y las tipografías OFL (hoy, tres).

**El registro `arte/CREDITOS.toml`** ([ejemplo real](plan/arte/CREDITOS.toml)) apunta cada recurso
de terceros con título, autor, licencia, ficha de origen, fecha de consulta, cambios y dónde se usa;
lo propio se declara aparte. La orden `cargo xtask creditos` **falla si un archivo publicado no está
en el registro**, y genera la pantalla «Créditos» (Música, Sonido, Imagen, Tipografía y
Herramientas, con un homenaje en ASCII al juego de terminal original al final) y el `CREDITS.md` del
repositorio. Con `--publicacion` falla también si algo tiene una tarea pendiente. Hoy quedan dos: volver a
renderizar la caja fuerte con Besley, porque su dial lleva Georgia, que no se puede repartir, y confirmar en su
ficha la licencia del HDRI. Hasta entonces no se puede publicar la web. No mira las imágenes que una página
importa desde `app/src/`: hoy son dos, propias, de la prueba `/dev/despliegue`, y se irán con ella.

**Licencia del arte propio** **[usuario U01]**: elegiste la opción (a) el 16-12-2026, código «MIT o
Apache-2.0» y contenido didáctico CC BY-SA 4.0. El arte, la música y los sonidos propios van con
CC BY-SA 4.0, como el contenido didáctico, y los guiones de `arte/scripts/` con la licencia del
código [propuesta: que FP5 lo deje escrito junto a las demás licencias]. Los encargos externos,
con contrato de cesión de derechos o licencia
CC BY 4.0 explícita y entrega de las pistas y proyectos.

[Detalle: dirección de audio](plan/secciones/direccion-creativa.md#8-dirección-de-audio),
[producción de audio](plan/secciones/arte-y-audio-produccion.md#5-audio) y
[licencias](plan/secciones/arte-y-audio-produccion.md#7-licencias-y-atribuciones)

---

## 5.14 Presupuesto de peso y rendimiento

### 5.14.1 Las cifras del canon

| Recurso | Presupuesto |
|---|---|
| **Primera pantalla jugable** (la primera rueda del prólogo, lista para responder) **[canon K99]** | **≤ 490 KB y ≤ 4 s** en un móvil medio con 4G (el «4G simulado» de Lighthouse: unos 1,6 Mbit/s y el procesador frenado 4 veces). Se mide con el LCP de Lighthouse móvil, 3,6 s en S7 y 3,7 el 23-12-2026, y con la marca `nucleo-listo` con el 4G rápido de las DevTools y la CPU ×4, 1,55 s en local y 1,67 en Cloudflare (7.6.9) [medido en S7] |
| Reparto de esos 490 KB (comprimidos con brotli; las fuentes `woff2` ya vienen comprimidas) | Interfaz ≤ 100 KB, núcleo en WebAssembly ≤ 200 KB (el motor de las láminas va en otro archivo, que se descarga con la primera: 6.12.1), fuentes ≤ 90 KB (solo Archivo y Besley al abrir; Recursive al mostrar el primer código y Atkinson al activar la lectura fácil), arte ≤ 60 KB (portada a 1x, logo, iconos, dial y la taquilla de la estación) y contenido ≤ 40 KB (`indice.json` y el JSON del prólogo). Las partes suman el total |
| Arte por parada / audio por parada | ≤ 300 KB / ≤ 1,2 MB (diferido y solo con sonido) |
| Por tipo de caja | ≤ 25 KB de capa frontal + 60 KB de cerradura de cristal, y ≤ 500 KB de apertura a 2x, medidos en AVIF (5.7.4) |
| Cámara final | ≤ 1,4 MB |
| Web completa visitada en un modo | ≈ 29 MB, de los que ≈ 21 MB son audio |
| **Instalador de Windows** | **≤ 60 MB**: recursos ≤ 32 MB (arte ≈ 6 MB en los dos modos y audio Opus ≈ 21 MB) y programa ≤ 25 MB. Nunca una descarga obligatoria tras instalar (K71) |
| Memoria de imágenes | ≤ 150 MiB en el pico de la apertura; ≤ 60 MiB fuera de ella |
| Memoria de audio | ≤ 40 MB por lugar |
| Memoria total de la pestaña | ≤ 250 MB tras 1 h de juego, contando el pico de la apertura y el audio (canon d.17) |
| Módulo de datos de uso [usuario U04] | ≤ 8 KB con brotli; solo se carga si la compilación lo trae y la partida comparte, nunca en la primera pantalla (no cuenta en los 490 KB) [propuesta] |
| Lote de datos de uso [usuario U04] | ≤ 100 hechos y ≤ 48 KiB (49 152 bytes), para caber en el envío al cerrar la pestaña (6.11.6) [propuesta] |

**Cómo se lee JSON sin engordar el WASM** [medido, 22-12-2026]. `serde` genera el código de un lector entero
por cada tipo, y hay más de cien: era lo que más pesaba. El paquete `crates/json` lee en dos pasos: el texto
pasa a un `Valor`, que se compila una vez, y cada tipo coge de ahí sus campos. Lo escriben unas macros
(`campos!`, `variantes!`, `nombres!` y `envoltura!`) a partir de la lista de campos; si falta uno, no
compila. Sus pruebas leen con él y con `serde` miles de JSON al azar, buenos y rotos, y comparan.

| Paso | Con la superficie completa |
|---|---|
| Al terminar NR04 | 188,4 KB |
| La frontera va como texto JSON, sin `serde-wasm-bindgen` | 178,8 |
| Un lector propio sobre `serde`, para el contenido, la partida y las acciones | 165,5 |
| Los `enum` con etiqueta se leen sin copiar antes el objeto entero | 145,8 |
| Con las reglas del juego y todos los tipos de reto | 189,3 |
| `crates/json`, sin `serde` para leer | 160,0 |

Tres consecuencias: `serde` solo **escribe** (y lee los TOML en `xtask`); un tipo nuevo que se lea en la web
lleva debajo su macro; y un `Option` vacío llega a TypeScript como `null`, no como `undefined`.

El canon sube el instalador de los 35 MB que fijaba la arquitectura a 60 MB porque la sección de
arte midió unos 27 MB solo de recursos: así el juego funciona **sin conexión desde la instalación**,
que es la razón de ser del escritorio y del taller local. Si el programa pasa de 25 MB, se prueba
el intérprete wasmi; si los recursos pasan de 32 MB, se baja la tasa del audio de escritorio.

### 5.14.2 Cuándo se carga cada cosa

```mermaid
sequenceDiagram
  participant J as Jugador
  participant UI as Interfaz
  participant SW as Service worker
  participant CF as Cloudflare
  J->>UI: Abre el plano
  UI->>SW: manifiesto.json (sin caché, red primero)
  Note over UI: Con la parada actual al 50 %, precarga en reposo<br/>el fondo de la siguiente (si no hay ahorro de datos)
  J->>UI: Entra en El Puerto
  UI->>SW: arte de p05 (caché primero)
  SW-->>CF: lo que falte
  UI-->>J: El plan del Jefe con su arte (≤ 300 KB)
  UI->>SW: audio de p05 (si el sonido está activado)
  Note over UI: La música entra cuando está decodificada;<br/>mientras, silencio: nunca se bloquea la pantalla
  J->>UI: Entra en la caja
  UI->>SW: capa frontal y apertura (prioridad baja)
  J->>UI: Alinea la última rueda
  UI->>UI: Termina de decodificar los 24 fotogramas
```

- **Nada de audio en la primera pantalla** y nunca antes de un gesto.
- Prioridad alta solo para la imagen de la portada; el resto, carga diferida y con `width` y `height`
  declarados (así la página no salta al cargar).
- **Caché:** los nombres con huella se sirven con caché de un año e inmutable; los manifiestos, sin
  caché. El *service worker* (el programa del navegador que guarda archivos para jugar sin red)
  precarga la interfaz y el arte de la primera pantalla y guarda los recursos según se piden; nunca
  intercepta `/datos/`, la ruta reservada de los datos de uso [usuario U04] (6.11.6). El
  ajuste «Guardar el juego en este equipo» descarga todo con el tamaño a la vista («Unos 29 MB») y
  una barra de progreso.
- En escritorio todo va dentro del instalador, en los dos modos y solo a 2x.

### 5.14.3 Rendimiento en ejecución

| Riesgo | Presupuesto | Medida |
|---|---|---|
| Memoria de imágenes | ≤ 150 MiB en el pico de la apertura a 2x | Liberar cada fotograma al terminar; 1x en equipos con poca memoria |
| Memoria de audio | ≤ 40 MB por lugar | Capas mono, bucles de ≤ 40 s, música simple en equipos modestos |
| Decodificar la apertura | Terminada antes de 1300 ms tras «Girar la manivela» | Empieza al entrar en la caja; de 78 a 307 ms a 2x en escritorio [medido en S6] |
| Animación | 60 fotogramas por segundo en un portátil modesto | Solo se animan `transform` y `opacity`; el lienzo de la apertura no se escala con CSS |
| Desenfoque del plan del Jefe | Sin `filter: blur()` sobre imágenes grandes | Desenfoque horneado en el render |

### 5.14.4 Comprobación automática

`cargo xtask presupuesto` hace fallar la CI si algo se pasa:

| Patrón | Límite por archivo | Límite por grupo |
|---|---|---|
| Renders fijos comunes a 2x | 120 KB | |
| Fotogramas de una apertura a 2x, en AVIF | 30 KB | 520 KB por caja y modo |
| Arte de una parada | 80 KB | 300 KB por parada y modo |
| SVG | 20 KB comprimido | `iconos.svg` ≤ 15 KB |
| Efectos de sonido | 60 KB | |
| Audio de una parada | 340 KB | 1,2 MB por parada |
| Todo lo publicado | 25 MiB por archivo (límite de Cloudflare Workers) | 20 000 archivos |

Además, cada AVIF tiene su WebP y los nombres siguen la convención de 5.10.10. Que cada imagen declare
sus dimensiones en el manifiesto y que cada archivo esté en `CREDITOS.toml` lo mirará
`cargo xtask arte comprobar` (XT04), con el arte de verdad. Los grupos se miden en AVIF, por modo y por
escala: cada navegador descarga solo uno.

[Detalle: presupuesto de tamaño y rendimiento](plan/secciones/arte-y-audio-produccion.md#6-presupuesto-de-tamaño-y-rendimiento)
y [presupuestos canónicos](plan/canon.md#d17-presupuestos-técnicos)

---

## 5.15 Riesgos de arte y audio

| # | Riesgo | Probabilidad | Impacto | Mitigación |
|---|---|---|---|---|
| AR1 | Producir arte se come el tiempo de lo pedagógico | Alta | Alto | Todo el 3D es sustituible por ilustración plana; MVP con 7 renders; guiones que reconstruyen escenas en segundos |
| AR2 | El audio dispara el peso de la web | Alta | Medio | Audio después del arte y solo con sonido; Opus a 48 kbps; música simple en equipos modestos |
| AR3 | Safari no decodifica Opus en algunos equipos | Media | Bajo | Sonda real y AAC de respaldo |
| AR4 | La apertura agota la memoria en móviles | Media | Medio | 1x según la memoria; decodificación en anillo; versión reducida sin secuencia |
| AR5 | Los renders cambian al actualizar Blender | Media | Medio | Versión fijada en recetas y manifiesto; comparación de zonas de control de color |
| AR6 | Un sonido de Freesound cambia de licencia o desaparece | Baja | Medio | Fecha de consulta en `CREDITOS.toml`, copia local del maestro, preferir grabación propia |
| AR7 | El dial SVG no casa con el render | Media | Bajo | Anclajes calculados por guion, tinte de luz por modo, prueba visual con capturas en la CI |
| AR8 | Cuotas de Git LFS | Baja | Medio | Maestros fuera del repositorio. Hoy no se usa LFS: los `.blend` pesan 105 y 323 KB [medido en S6]. Se activa si un `.blend` pasa de unos 5 MB, y con los WAV fuente (cuotas en 7.8.7) |
| AR9 | El instalador supera su presupuesto | Media | Bajo | Presupuesto de 60 MB con dos subpresupuestos (K71); bajar la tasa del audio de escritorio antes que obligar a descargar |
| AR10 | Bandas en los degradados de noche | Media | Bajo | AVIF de 10 bits desde maestros de 16 bits |

[Detalle: riesgos](plan/secciones/arte-y-audio-produccion.md#9-riesgos)

---

## 5.16 Pendientes de este capítulo

**Decisiones del usuario que afectan a este capítulo** (ver el apartado f del canon). U01, U03, U04
y U05 ya están tomadas (16-12-2026); las demás siguen pendientes:

| Id | Decisión | Qué cambia aquí |
|---|---|---|
| U03 | Alcance del MVP: **decidida (a)**, paradas 0 a 2 [usuario U03] | Fondos, personajes e insignias de la columna MVP (5.12), que quedan como están |
| U04 | Datos de uso: **decidida (b)**, anónimos y opcionales [usuario U04] | Presupuesto del módulo y del lote de datos de uso (5.14.1) |
| U05 | Dónde se publica el MVP: **decidida (c)**, el dominio principal [usuario U05] | La placa «Versión temprana 0.1» (ART-U01) y el estado «Sin servicio todavía» del disco de parada (ART-U15), desde el MVP |
| U08 | Quién dibuja los personajes | Calendario de la fase «MVP 3: personajes» |
| U09 | Música del MVP y encargo | Una pista por lugar o capas desde el principio; quién toca el bandoneón |
| U10 | IA generativa en los recursos finales (recomendado: no) | Política de licencias (5.13.9) |
| U16 | Voces o murmullos (recomendado: sin voces) | Regulador «Voces y murmullos» y peso del audio |
| U01 | Licencia del proyecto: **decidida (a)** [usuario U01] | El arte, la música y los sonidos propios, con CC BY-SA 4.0 como el contenido didáctico (5.13.9) |

**Trabajo pendiente:**

1. **Probar en Safari real** (Mac o iPhone): Opus en WebM, AVIF de 10 bits, AVIF con transparencia y
   la memoria de la apertura a 2x. S7 lo dejó preparado y sigue pendiente (guía en
   [`s7-prueba-safari.md`](plan/spikes/s7-prueba-safari.md)): el WebKit de Playwright para Windows no
   lee AVIF ni reproduce audio.
2. **Medir en un móvil medio** la decodificación de la apertura y la memoria de las capas de música. La
   CPU frenada del navegador no sirve de aproximación [medido en S6]: hace falta el móvil.
3. **Fuentes autoalojadas** en `woff2` con subconjunto latino: **hecho en S11**. Falta copiar los TTF a
   `arte/fuentes/` para que los renders usen Besley en las placas y el dial (5.10.11).
4. **Cero distinguible de Recursive:** **hecho en S11**, cero con barra (5.4.2).
5. **Curva exacta de la apertura** (`cubic-bezier(0.5, 0, 0.1, 1)`) en el guion de Blender: **hecha en
   S6**. Queda probar una cámara de 85 a 135 mm solo para la apertura, recalculando el anclaje del dial.
6. **Tinte de luz del dial** por modo. En S6 el dial SVG y el del fotograma 01 casan al píxel en
   posición y tamaño, pero no en tono: la esfera del render sale casi blanca, sus números son más finos
   y el pomo 3D es más oscuro [medido en S6]. Se baja la exposición del marfil en Blender y se
   repiten los renders; `--dial-esfera` no cambia [usuario rev. 1.7] (A303).
7. **Paleta «Azul y amarillo»** para daltonismo (tritanopía): diseñarla y verificarla antes de
   ofrecerla.
8. **Icono «Según la hora»** (cuarto valor del modo de color) y comprobar que el resto de iconos usa
   los nombres del canon.
9. **Rehacer `logros.html`** con los 118 nombres de sistemas, sin «la más rara», y **los botones de
   las maquetas** que el canon cambia («Paso adelante» en la lámina, «Siguiente rueda» tras fallar).
10. **Accesibilidad real:** `axe` da 0 violaciones en los *spikes* [medido en S8]. Falta probar a mano
    con NVDA y Narrador.
11. **Verificar** la lista de instrumentos de VSCO 2 CE, las licencias de
    Surge XT, LMMS y Audacity, y leer completa la licencia de Sonniss antes de usarla.
12. **Pantallas sin maquetar** con peso visual propio: la apertura animada, el plan del Jefe, el
    llavero, la vista Ciudad y la cámara final.
