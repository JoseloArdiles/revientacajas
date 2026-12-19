# Maquetas de alta fidelidad

> Anexo de detalle del plan maestro. En caso de conflicto mandan docs/PLAN_MAESTRO.md y docs/plan/canon.md.

> **Revientacajas: el golpe del siglo**. Sección del plan maestro: maquetas navegables de las seis
> pantallas clave, aplicando los tokens de «Esmalte y pan de oro» en modo noche y modo día.
> Redactado el 16 de diciembre de 2026. Lo marcado **[verificado]** se ha comprobado en esta máquina
> (Edge 159 sin interfaz, `rustc 1.100.0`, Python 3.15) o en la fuente original; lo marcado
> **[sin verificar]** queda pendiente.

---

## Índice

0. [Resumen](#0-resumen)
1. [Cómo abrirlas y qué hay en la carpeta](#1-cómo-abrirlas-y-qué-hay-en-la-carpeta)
2. [El sistema compartido](#2-el-sistema-compartido)
3. [Portada](#3-portada-portadahtml)
4. [Plano de la Línea 1](#4-plano-de-la-línea-1-planohtml)
5. [Reto «¿compila?» y ficha del Escribano](#5-reto-compila-y-ficha-del-escribano-reto-compilahtml)
6. [Lámina: entregar la llave](#6-lámina-entregar-la-llave-lamina-ownershiphtml)
7. [Insignias](#7-insignias-logroshtml)
8. [Ajustes](#8-ajustes-ajusteshtml)
9. [Autocrítica: qué se vio en las capturas y qué se corrigió](#9-autocrítica-qué-se-vio-en-las-capturas-y-qué-se-corrigió)
10. [Comprobaciones hechas](#10-comprobaciones-hechas)
11. [Desviaciones propuestas](#11-desviaciones-propuestas)
12. [Del HTML a Svelte: qué se reutiliza](#12-del-html-a-svelte-qué-se-reutiliza)
13. [Pendientes y dependencias con otras secciones](#13-pendientes-y-dependencias-con-otras-secciones)
14. [Índice de capturas](#14-índice-de-capturas)

---

## 0. Resumen

| Qué | Dónde |
|---|---|
| Seis maquetas navegables (HTML + CSS + JavaScript mínimo, sin frameworks) | `docs/plan/maquetas/*.html` |
| Índice que las enlaza con miniaturas en el modo actual | [`maquetas/index.html`](../maquetas/index.html) |
| Una sola hoja de tokens y componentes, y un único script común | `maquetas/estilos/herrumbre.css`, `maquetas/estilos/tema.js` |
| 38 capturas (escritorio 1440 × 900, páginas completas, móvil 390 px, variantes de accesibilidad) | `maquetas/capturas/` |
| Herramientas: capturas con Edge sin interfaz, comprobación de contrastes, arnés de 390 px | `maquetas/herramientas/` |
| Recursos: dos renders de la caja fuerte de `secciones/muestras/`, recortados y en WebP (11 KB cada uno) | `maquetas/recursos/` |

Lo que hay que saber en una línea por pantalla:

| # | Pantalla | Archivo | Lo importante |
|---|---|---|---|
| 1 | Portada | [`portada.html`](../maquetas/portada.html) | La puerta de la cámara con 15 pestillos y **el dial gira para señalar la opción del menú que tiene el foco o el puntero**. |
| 2 | Plano | [`plano.html`](../maquetas/plano.html) | Esquema de la Línea 1 con 17 paradas (prólogo, 15 distritos y Banco Central), cuatro estados distinguibles sin color, barra de pestillos y ficha de la parada con el render real de la caja. |
| 3 | Reto | [`reto-compila.html`](../maquetas/reto-compila.html) | Dial con dos sectores, «compila» y «no compila»; ruedas; y al fallar, la **ficha del Escribano con el mensaje real de E0382, anotado línea a línea con notas a lápiz**. |
| 4 | Lámina | [`lamina-ownership.html`](../maquetas/lamina-ownership.html) | 7 pasos con la manivela, sincronizados con el código: bandejas que se apilan, la llave que viaja, la taquilla que se vacía en la `}` exacta. Composición vertical en móvil para que el texto no baje de 14 px. |
| 5 | Insignias | [`logros.html`](../maquetas/logros.html) | Estuche de terciopelo, insignias esmaltadas con forma por grupo, **metal = rareza**, huecos con silueta, secretas y barras de progreso. |
| 6 | Ajustes | [`ajustes.html`](../maquetas/ajustes.html) | Aspecto, lectura, movimiento, sonido, juego y datos, con controles reales (interruptores `role="switch"`, reguladores, grupos de opción) que se aplican y guardan al momento. |

![Portada de noche](../maquetas/capturas/portada-noche.png)

---

## 1. Cómo abrirlas y qué hay en la carpeta

Se abren con doble clic en cualquier navegador moderno (Edge, Chrome, Firefox, Safari 17.5 o
posterior). Las tipografías se cargan de Google Fonts; sin conexión se ven las de respaldo
(Georgia, la del sistema y la monoespaciada del sistema).

```
docs/plan/maquetas/
├─ index.html                 # recorrido por las seis pantallas, con miniaturas del modo actual
├─ portada.html
├─ plano.html
├─ reto-compila.html
├─ lamina-ownership.html
├─ logros.html
├─ ajustes.html
├─ estilos/
│  ├─ herrumbre.css           # tokens de direccion-creativa §4 y componentes firmados (§4.9)
│  └─ tema.js                 # tema, movimiento, contraste, iconos y el dial compartido
├─ recursos/
│  ├─ caja-fuerte-noche.webp  # recorte de secciones/muestras/vitrina-esmaltada-noche.png
│  └─ caja-fuerte-dia.webp
├─ capturas/                  # 38 PNG (ver §14)
└─ herramientas/
   ├─ capturar.py             # rehace todas las capturas con Edge sin interfaz
   ├─ contraste.py            # comprueba los colores nuevos que añaden las maquetas
   └─ movil.html              # arnés de 390 px (Edge sin interfaz no baja de ~490 px de ventana)
```

**Parámetros para revisar** (no se guardan; sirven para capturas y para comparar):

| Parámetro | Valores | Efecto |
|---|---|---|
| `?tema=` | `noche`, `dia` | Fuerza el modo de color. Sin él manda lo guardado o el sistema. |
| `?mov=` | `completo`, `reducido`, `ninguno` | Fuerza el nivel de movimiento. |
| `?contraste=alto`, `?daltonismo=si`, `?escala=1.5` | | Variantes de accesibilidad. |
| `?estado=` (reto) | `fallo`, `acierto` | Abre el reto ya resuelto. |
| `?elige=` (reto) | `0` a `3` | Deja una opción elegida, con el dial apuntando. |
| `?partida=hotel` (plano) | | Partida más avanzada, en la que hay una parada **disponible** y otra **en curso** a la vez. |
| `?sel=` (plano) | `0` a `16` | Parada elegida en la ficha. |
| `?paso=` (lámina) | `0` a `6` | Paso inicial de la manivela. |
| `?sel=` (insignias) | `manos`, `lector`, `puerto`, `secreta`, `siglo` | Insignia elegida en la ficha. |
| `?apunta=` (portada) | `0` a `5` | Opción a la que apunta el dial al cargar. |

**Rehacer las capturas:** `python docs/plan/maquetas/herramientas/capturar.py` (todas, unos 4 minutos)
o `python capturar.py reto` (solo las que contienen «reto» en el nombre). Usa un perfil temporal de
Edge para que los ajustes guardados no se mezclen.

---

## 2. El sistema compartido

### 2.1 Tokens: copiados tal cual, escritos una sola vez

`herrumbre.css` lleva **todos** los colores de `direccion-creativa.md` §4.1 (base, semánticos,
estados de la memoria, sintaxis, decorativos, contraste alto y daltonismo), la escala tipográfica de
§4.2.1, los radios por material de §4.4, el relieve de §4.5, el espaciado de §4.3 y las duraciones y
curvas de §5.4. Ningún componente usa un hexadecimal suelto fuera de los materiales nuevos de §2.3.

Cada color de tema se declara **una vez** con `light-dark(día, noche)`:

```css
:root {
  color-scheme: light dark;                 /* sin atributo: manda el sistema (modo «Automático») */
  --esmalte: light-dark(#D8E4DC, #16332C);
  --laton:   light-dark(#7A5A10, #E2BC5E);
  --mem-mutable: light-dark(#A4470F, #F4975A);
  /* ... */
}
:root[data-tema="noche"] { color-scheme: dark; }
:root[data-tema="dia"]   { color-scheme: light; }
```

Así el modo «Automático» funciona incluso antes de que cargue el JavaScript, y no hay dos bloques de
valores que mantener sincronizados. `light-dark()` es Baseline desde mayo de 2024 (Chrome y Edge 123,
Firefox 120, Safari 17.5) [verificado en MDN y en Edge 159 con estas maquetas]. La forma con imágenes,
`light-dark(url(), url())`, tiene menos soporte: en el plano se usa con una regla `[data-tema]` de
respaldo. Las sombras de relieve también salen de colores `light-dark()`, así que el relieve cambia de
luz sin duplicar `--relieve-1`, `--grabado`, `--puerta` y `--ficha`.

### 2.2 Atributos y almacenamiento (los de `arquitectura-decision.md` §4.7)

| Atributo en `<html>` | Valores | Lo pone |
|---|---|---|
| `data-tema` | `noche`, `dia` | `tema.js`, antes de pintar: parámetro de la URL, luego `localStorage` `rc.ajustes.v1`, luego `prefers-color-scheme` |
| `data-movimiento` | `completo`, `reducido`, `ninguno` | Igual; sin preferencia guardada sigue a `prefers-reduced-motion` (si está activo, «reducido») |
| `data-contraste` | `normal`, `alto` | Ajustes |
| `data-daltonismo` | `si` | Ajustes |
| `data-fuente` | `lectura-facil` | Ajustes (Atkinson Hyperlegible Next) |
| `--escala-texto` | 0,9 a 1,5 | Ajustes; con 1,3 o más añade `data-texto-grande` (ver §10) |

`tema.js` se carga en el `<head>` como archivo externo, sin código en línea, igual que pide la
arquitectura para no necesitar `'unsafe-inline'` en la CSP. En modo «Automático» escucha los cambios
del sistema en vivo.

### 2.3 Materiales nuevos (todos con contraste comprobado)

La dirección creativa no fijaba estos materiales; se añaden como tokens y se comprueban con
`herramientas/contraste.py` (35 de 35 parejas cumplen; tabla completa en §10.1).

| Token | Día | Noche | Para qué |
|---|---|---|---|
| `--terciopelo` | `#1E463B` | `#12302A` | Forro del estuche de insignias. Oscuro también de día: es un material, como el latón de las placas. |
| `--terciopelo-hueco` | `#6E9184` | `#5E7F73` | Silueta de la insignia que falta (3,03 y 3,21:1). |
| `--hierro` | `#5D6A64` | `#7D8A84` | Pestillo echado (4,33 y 3,78:1 sobre esmalte). |
| `--marfil-esfera` | `#F1E8CF` | `#F1E8CF` | Esfera del dial: igual con cualquier luz. Tinta encima: 11,13:1. |
| `--baquelita` | `#2B231E` | `#2B231E` | Placa de los interruptores; su borde de 2 px `--borde` da el 3:1 frente al fondo. |

### 2.4 Componentes firmados implementados

| Componente (§4.9) | Implementación | Estados que se ven en las maquetas |
|---|---|---|
| **Placa** | `.placa`: chapa con chaflanes de 6 px (`clip-path`), latón cepillado, dos tornillos dibujados con degradados y sombra de grosor con `drop-shadow` (en un pseudoelemento, para que el recorte no se coma la sombra). Es el `h1` real de cada pantalla. | Normal; contraste alto sin texturas |
| **Botones** | `.boton--principal` (latón), `--secundario` (esmalte), `--texto`, `--peligro` (granate). 44 px de alto mínimo. Al pasar el ratón, +6 % de brillo; al pulsar, se hunde 1 px. | Reposo, encima, pulsado, foco, deshabilitado |
| **Dial** | `Herrumbre.dial(svg, opciones)` en `tema.js`: bisel de latón, esfera de marfil con 100 marcas y números cada 10, mando de latón con aguja («cabeza de gallo», como los selectores de radio de válvulas). Opcionalmente, posiciones numeradas grabadas en el bisel y **sectores** con su rótulo curvo. | 2 a 6 posiciones; reposo; posición activa; versión pequeña sin rótulos de sector |
| **Trinquete** | `girarA(ángulo, saltos)`: camino corto, `steps(n)` con **un diente por marca de la esfera** (3,6°) y 150 ms por posición (`--dur-salto-dial`). En «Reducidas» y «Mínimas», salto directo. La luz del mando no gira: la sombra y el brillo de la esfera quedan fijos y solo giran marcas, números y mando. | |
| **Ruedas** | SVG: cerca de hierro arriba, una rueda por reto. Alineada: aro de latón y muesca bajo la cerca. Actual: aro discontinuo y rótulo «ahora». Pendiente: muesca en otro ángulo. Siempre con el texto «Ruedas alineadas: n de 4». | Pregunta, fallo, acierto |
| **Pestillos** | Puerta: el pestillo echado llena el cerradero de hierro; el retirado deja el hueco abierto y **sale luz de sodio** `#F6C66B`. Plano: lo mismo en una tira de 15 con su número. | 4 de 15 y 8 de 15 retirados |
| **Interruptor de baquelita** | `<button role="switch" aria-checked>` con la palabra «Encendido» o «Apagado» al lado (o «sí» y «no» en la ficha). La palanca pasa de marfil a latón. | Encendido, apagado, foco, contraste alto |
| **Regulador** | `<input type="range">` con mando moleteado (`repeating-conic-gradient`), raíl grabado relleno de latón hasta el valor y el valor en texto al lado (`aria-valuetext`). | Valor, foco |
| **Teclas de opción** | Grupo de `<input type="radio">` reales: la elegida es superficie elevada con borde de latón de 2 px y punto relleno (§4.9, «Opción elegida»). | Elegida, foco, encima |
| **Piloto** | Forma distinta por estado: círculo vacío (apagado), octógono rojo (alarma), círculo verde, triángulo ámbar. Late dos veces al fallar salvo con movimiento reducido. | Apagado, rojo |
| **Ventanilla de código** | `<pre>` con texto real, números de línea, flecha de latón en la línea actual (`aria-current="step"`), subrayado ondulado de error, marcas al margen. Ligaduras desactivadas. | Lectura, línea actual, error, marcas |
| **Ficha** | Papel sobre todo (`--ficha`), radio de 4 px, grano de papel. | Fallo, acierto |
| **Sello de goma** | `.sello`: doble filete, ligeramente girado. «Movido», «No compila», «Conforme». | |
| **Iconos** | 40 símbolos «grabados en latón» en una rejilla de 24 px, trazo 1,75, inyectados como `<symbol>` y usados con `<use>`. Ninguno va solo sin nombre accesible. | |
| **Conmutador de tema** | En la cabecera de **todas** las maquetas: dos teclas, «Noche» y «Día», con su icono. Empieza en lo que diga el sistema. Al cambiar, fundido de 400 ms «como una lámpara», salvo con movimiento «Mínimas». | |

### 2.5 Reglas de las directrices que se aplican en todas las pantallas

- **Audacia en un solo sitio.** El dial es el único objeto con ilustración de material completa (bisel, esfera, mando). El resto son superficies planas de esmalte con relieve físico.
- **Ornamento solo en tres sitios** (§4.7): el filete de pan de oro está en la portada (logo y puerta) y en el estuche de insignias. La apertura no se ha maquetado.
- **Una sola mayúscula espaciada:** la placa del fabricante de la puerta, «FERRÁN Y CÍA.». En todo lo demás, minúscula de frase.
- **Sin** `·` en metadatos, sin flechas `→` en botones, sin etiquetas en mayúsculas sobre los títulos, sin monoespaciada para rótulos. Las numeraciones solo donde son secuencia: paradas de la línea, pasos de la manivela y el orden del índice.
- **Texto mínimo de 14 px** en todo lo que se lee. Las únicas excepciones son decorativas y ocultas al lector de pantalla: los números de la esfera del dial cuando se dibuja pequeño (ver §11).
- **Foco visible siempre:** anillo de latón de 3 px con 2 px de separación, nunca animado.
- **El color nunca va solo:** icono de forma distinta y palabra en todos los estados.

---

## 3. Portada (`portada.html`)

![Portada de día](../maquetas/capturas/portada-dia.png)

### 3.1 Composición

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│                                                                 [☾ Noche][☀ Día] │
│  Revientacajas            (logo de rotulista: pan de oro,   ╭──── marco ────╮    │
│  el golpe del siglo        sombra de letra, filete)        ╱ ▮ ▮ pestillos ▮ ╲   │
│  ──────◆──────                                             │  FERRÁN Y CÍA.  │   │
│  ╭──────────────────────────────╮                          │    ╭───────╮    │   │
│  │ Seguir el golpe              │◀── el dial apunta aquí ──┼────┤ dial  │    │   │
│  │ El Puerto, caja fuerte 2 de 4│                          │    ╰───────╯    │   │
│  ╰──────────────────────────────╯                          │       🔒        │   │
│    Plano de Herrumbre                                       ╲ ▮ ▮ ▮ ▮ ▮ ▮ ▮ ╱   │
│    Vas por la parada 5 de la Línea 1                         ╰──────────────╯    │
│    Repasar llaves                                                                │
│    3 llaves se están oxidando: unos 6 minutos       4 de 15 pestillos retirados. │
│    Insignias                                                                     │
│    9 de 33 en el estuche                                                         │
│    Ajustes                                                                       │
│    Empezar una partida nueva                                                     │
│  Todas las maquetas   Créditos y licencias                                       │
└──────────────────────────────────────────────────────────────────────────────────┘
```

Rejilla: 5 columnas para el lado del menú y 7 para la puerta, con márgenes de 48 px. La puerta mide
hasta 760 px y se adapta a la altura de la ventana (`calc(100vh - 150px)`).

### 3.2 La puerta (SVG, a la espera del render T01)

- **Marco** de acero esmaltado con 48 remaches.
- **15 pestillos** cada 24°. Echado: barra de hierro en el cerradero. Retirado: cerradero abierto con **luz de sodio** saliendo de dentro y la punta de latón del pestillo visible. Se lee a la primera que «cuanto más avanzas, más luz sale de la cámara», que es lo que pasa en la apertura final.
- **Cara de la puerta**: esmalte con brillo radial desde arriba a la derecha (la farola). **De día es el mismo esmalte verde con luz de mediodía** (ver §9, ronda 1): la puerta es un objeto oscuro sobre la pared celadón, como en el render `vitrina-esmaltada-dia.png`.
- **Filete de pan de oro** doble con cuatro rombos en los puntos cardinales.
- **Placa del fabricante**: «FERRÁN Y CÍA.» en Besley con espaciado, y «Herrumbre, cajas con reglas» en cursiva. Es la única mayúscula espaciada de la pantalla.
- **Bocallave** de latón bajo el dial.
- **El dial**, de 364 px dentro de la puerta: el héroe.

### 3.3 El dial señala la opción

Al recibir el foco o el puntero, cada opción del menú hace girar el dial: `tema.js` calcula el ángulo
desde el centro del dial al punto más cercano de la opción y gira con trinquete (un diente por marca,
150 ms por opción recorrida). Al salir del menú vuelve a la opción con foco o a la primera. Las
flechas arriba y abajo recorren el menú. En móvil, donde el menú queda debajo de la puerta, la aguja
apunta hacia abajo sin cambiar nada del código. El dial es `aria-hidden`: el menú es una lista de
enlaces normal y el dial es solo su eco visual, como pide §4.9.

### 3.4 Menú y textos

| Opción | Segunda línea (información real) | Destino en la maqueta |
|---|---|---|
| **Seguir el golpe** (botón principal de latón, Besley) | «El Puerto, caja fuerte 2 de 4» | `reto-compila.html` |
| Plano de Herrumbre | «Vas por la parada 5 de la Línea 1» | `plano.html` |
| Repasar llaves | «3 llaves se están oxidando: unos 6 minutos» | `lamina-ownership.html` (no hay maqueta de repaso) |
| Insignias | «9 de 33 en el estuche» | `logros.html` |
| Ajustes | (ninguna) | `ajustes.html` |
| Empezar una partida nueva (separada, más pequeña) | (ninguna) | `ajustes.html#datos` |

El encargo nombraba «Continuar, Nueva partida, Repaso, Logros, Ajustes». Se usan los verbos de la
guía de voz (§9.4: «Seguir el golpe», no «Continuar»; «Insignias», no «Logros»), se añade el Plano
(que estaba en el boceto de §4.3.1) y «Empezar una partida nueva» va al final y separada porque es la
única opción que puede costar progreso. Sin partida guardada, el menú cambiaría a «Empezar el golpe»
como primera opción y quitaría «Seguir el golpe» y «Repasar llaves» [propuesta, no maquetada].

### 3.5 Móvil

Logo, puerta de 330 px, «4 de 15 pestillos retirados», menú a todo el ancho y pie. Captura:
[movil-portada-noche.png](../maquetas/capturas/movil-portada-noche.png).

---

## 4. Plano de la Línea 1 (`plano.html`)

![Plano de noche](../maquetas/capturas/plano-noche.png)

### 4.1 Composición

```
┌─────────────────────────────────────────────────────────────────────────────────────────┐
│ [Plano de Herrumbre]  ( Plano )( Ciudad )      340 monedas  Cuaderno  Ajustes  Portada  ☾☀ │
│ ╭ Cámara del Banco Central ─────────────────────────── ▯▯▯▯▮▮▮▮▮▮▮▮▮▮▮ ╮                  │
│ │ 4 de 15 pestillos retirados. Cada distrito...          1 2 3 4 5 ... 15                  │
│ ╰──────────────────────────────────────────────────────────────────────╯                  │
│ ╭ Paradas de la Línea 1 ───────────────────────────╮ ╭ [render de la caja] Parada 5 ─╮ │
│ │ ⓪━━①━━②━━③━━④━━⑤ Estás aquí                     │ │ El Puerto                         │ │
│ │                    ╲                              │ │ Libro, capítulo 4.1                │ │
│ │ ⑪──⑩──⑨──⑧──⑦──⑥                                │ │ Ownership: quién tiene la llave... │ │
│ │ ╱                                                 │ │ Cajas: Hucha 1 Abierta ...         │ │
│ │ ⑫──⑬──⑭──⑮──★                                    │ │ Llaves: Mover tallada, Liberar     │ │
│ │ leyenda: completada, en curso, disponible, cerrada│ │ oxidada ...  [Seguir en El Puerto] │ │
│ ╰───────────────────────────────────────────────────╯ ╰────────────────────────────────────╯ │
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

Es el **esquema de línea** que va encima de las puertas de un tranvía: tres filas en zigzag con
curvas de cambio de sentido, de la Estación del Norte al Banco Central. La numeración es la
secuencia del temario, así que aquí sí está justificada.

### 4.2 Los cuatro estados (forma, no solo color)

| Estado | Disco | Anillo (una muesca por caja) | Texto bajo el nombre |
|---|---|---|---|
| **Completado** | Esmalte con filo de latón y número | Todas las muescas de latón | «4 de 4 cajas» |
| **En curso** | Relleno de latón, número oscuro, cartel «Estás aquí» | Muescas abiertas de latón, el resto vacías | «1 de 4 cajas», en negrita; nombre subrayado cuando está elegida |
| **Disponible** | Esmalte con contorno sólido de tinta | Muescas vacías | «Sin empezar» |
| **Cerrado** | Contorno discontinuo, sin relleno | Muescas discontinuas | Solo la siguiente dice qué la abre («Se abre al terminar El Puerto»); las demás lo dicen solo al lector de pantalla («Todavía cerrada») para no llenar el plano de texto repetido |

El Banco Central lleva una estrella en lugar de número y el texto «Se abre con los 15 pestillos».
La **vía** recorrida es de latón y de 8 px; la que falta, de 4 px en color `--borde`: el progreso se
ve en la propia línea.

### 4.3 Partidas de ejemplo

| `?partida=` | Completadas | En curso | Disponible | Pestillos |
|---|---|---|---|---|
| `puerto` (por defecto) | 0 a 4 | 5, El Puerto (1 de 4 cajas) | ninguna | 4 de 15 |
| `hotel` | 0 a 8 | 10, Gran Hotel Continental (2 de 4) | 9, El Ayuntamiento | 8 de 15 |

La segunda existe para enseñar los cuatro estados a la vez. Usa el desbloqueo paralelo del temario
(§3.2 de `pedagogia-temario.md`: tras *enums* se abren a la vez módulos y colecciones) trasladado a
los distritos: tras Casino Oriente se abren el Ayuntamiento y el Gran Hotel; tras Correos, los Gremios
y la Maqueta. Captura: [plano-hotel-noche.png](../maquetas/capturas/plano-hotel-noche.png).

### 4.4 Ficha de la parada

Arriba, el **render real de la caja fuerte** (`recursos/caja-fuerte-noche.webp` o `-dia.webp`, según
el tema) con una placa «Parada 5». Debajo: nombre, enlace al capítulo del Libro en
book.rustlang-es.org, una frase de qué se aprende, las cajas del distrito con su estado (abierta,
ruedas 1 de 4, cerrada; icono de candado abierto, dial o candado) y las llaves del llavero con su
estado (tallada, en bruto, **oxidada** en color de aviso y con la palabra). Acciones según estado:
«Seguir en El Puerto» y «Leer el briefing otra vez»; «Empezar El Ayuntamiento»; «Repetir una caja» y
«Ver su insignia»; o ninguna si está cerrada, con el aviso de qué la abre y la invitación a repasar.

### 4.5 Interacción y accesibilidad

- Cada parada es un `<button aria-pressed aria-controls="ficha-parada">` cuyo texto completo es «Parada 5: El Puerto, 1 de 4 cajas». Las flechas recorren las paradas en el orden de la línea.
- La ficha es una región `aria-live="polite"`.
- Vista **Ciudad**: la tecla existe y muestra un estado vacío que explica qué será (render T06 con ventanas encendidas) y que el plano tiene la misma información.
- **Móvil:** la ficha de la parada actual va primero y la línea se vuelve **vertical** con la vía a la izquierda. Mismo HTML, otra hoja. Captura: [movil-plano-dia.png](../maquetas/capturas/movil-plano-dia.png).

---

## 5. Reto «¿compila?» y ficha del Escribano (`reto-compila.html`)

![Reto antes de responder, de noche](../maquetas/capturas/reto-pregunta-noche.png)

### 5.1 El reto

El código es exactamente el de `direccion-creativa.md` §6.3.3. Compilado de nuevo con
`rustc 1.100.0 (0ef1bc386 2026-11-09)`, edición 2024, desde una carpeta `src/` para que la ruta sea
`src/main.rs` como pide el temario [verificado]:

```rust
fn guardar(_maletin: String) {}

fn main() {
    let botin = String::from("lingotes");
    guardar(botin);
    println!("{botin}");
}
```

Opciones, agrupadas como en el tipo T03 del temario (primero si compila, luego por qué):

| # | Grupo | Opción | Por qué tienta (texto de la ficha) |
|---|---|---|---|
| 1 | Sí, compila | y la línea 6 imprime `lingotes` | Con un número pasaría eso: los números se fotocopian. |
| 2 | Sí, compila | pero la línea 6 imprime una línea vacía | Cree que mover deja un texto vacío. |
| 3 | No compila | `botin` ya le dio su llave a `guardar` | **Correcta.** |
| 4 | No compila | hay que escribir `let mut botin` | Confunde mover con modificar. |

### 5.2 El dial de dos sectores

```
               compila         no compila
             ╭──────────╮   ╭────────────╮
                 ②   ③          ← posiciones grabadas en el bisel
              ①   ╭─────╮   ④
                  │ ◉ ╲ │          la aguja apunta a la opción elegida
                  ╰─────╯
                 (reposo: abajo)
```

El bisel lleva las cuatro posiciones numeradas en el arco superior (−67,5°, −22,5°, 22,5° y 67,5°) y,
fuera, dos arcos con su rótulo curvo: «compila» a la izquierda y «no compila» a la derecha. En
reposo, la aguja mira hacia abajo, lejos de cualquier respuesta. Elegir con el ratón, con el teclado
(teclas 1 a 4) o con el lector de pantalla gira el dial; la posición elegida se graba en oscuro y un
texto en vivo lo dice: «El dial apunta a la 1: compila.». Así el gesto físico de la cerradura contiene
los dos pasos del tipo T03: el lado del dial es «¿compila?» y la posición, «¿por qué?» (ver §11).

### 5.3 Rejilla y estados

| Estado | Fila 1 | Fila 2 |
|---|---|---|
| **Pregunta** | Código (7 columnas, se estira a la altura de la lámina) y lámina previa (5) | Pregunta y opciones (7), dial de 290 px (3), ruedas y atajos (2) |
| **Fallo o acierto** | Columna izquierda de 5, **fija al desplazarse**: código con marcas, la respuesta resumida, dial de 190 px, ruedas y botones | Ficha del Escribano en las 7 columnas de la derecha |

La **lámina previa** solo enseña el estado después de la línea 4 (la llave en `botin`, «lingotes» en
la taquilla 08) y una pregunta a lápiz: «¿Qué le pasa a esta llave en la línea 5? Piénsalo antes de
girar el dial.». Los pasos 5 y 6 se abren al responder o con los rayos X del Tuerto. El boceto de la
dirección creativa enseñaba el casillero ya «Movido» antes de responder, y eso regalaba la respuesta.

Tras responder, solo se ven la opción elegida («Tu respuesta», octógono rojo) y la correcta («La
respuesta», círculo verde), cada una bajo su grupo; las otras dos se ocultan. El piloto de alarma late
dos veces y el texto bajo el dial dice: «Ha saltado la alarma. La alarma resta botín, no progreso.».
Botones: **«Ver la lámina paso a paso»** (principal tras fallar, como pide el temario) y «Volver a
intentarlo». Tras acertar: la rueda 2 se alinea y el botón es «Siguiente rueda».

### 5.4 La ficha del Escribano

![Ficha del Escribano completa, de noche](../maquetas/capturas/reto-fallo-completo-noche.png)

Orden de arriba abajo:

1. **Cabecera**: el Escribano en su ventanuco (busto SVG de porcelana con ojos de cristal, gorro de latón y pluma), octógono con ✕, «Esta vez no» (en Besley), «Artículo E0382: usar un valor después de moverlo» y el **sello «No compila»** girado. Al acertar: círculo con ✓, «Bien visto» y sello «Conforme».
2. **Cita del Escribano**, de usted y en cursiva: «Con su permiso: no compila. Usted entregó `botin` en la línea 5 y pretende leerlo en la línea 6. La llave ya no está en su poder.». Al acertar: «Conforme: no compila, tal como usted dijo. `botin` entregó su llave en la línea 5. Doy fe.».
3. **Tu respuesta**, de tú y en llano: por qué tentaba la opción elegida.
4. **Cómo arreglarlo**: dos opciones numeradas, de la más recomendable a la menos, cada una con su coste. Las dos se compilaron y ejecutaron (imprimen `lingotes`) [verificado]:
   - Presta en vez de entregar: `fn guardar(_maletin: &str)` y `guardar(&botin)`. No cuesta nada.
   - Encarga un duplicado: `guardar(botin.clone())`, lo que propone el `help:`. Abre otra taquilla.
5. **El mensaje real de `rustc`, parte por parte**: el texto exacto que imprime `rustc 1.100.0`, con el formato de la terminal (color de error, flechas, `|`, `^^^^^`, `-----`, `+++`) y **siete notas a lápiz intercaladas** debajo de la parte que traducen, numeradas y con un filete de latón a la izquierda:

   | Nota | Parte del mensaje | Nota a lápiz |
   |---|---|---|
   | 1 | `error[E0382]: borrow of moved value` | Qué pasó: se presta un valor que ya se entregó. E0382 es el número de artículo. |
   | 2 | `--> src/main.rs:6:16` | Dónde: archivo src/main.rs, línea 6, columna 16. |
   | 3 | `move occurs because ... does not implement the Copy trait` | Por qué: un String no se fotocopia (no es Copy), así que pasarlo entrega la llave. |
   | 4 | `value moved here` | Aquí entregaste la llave. Los guiones marcan lo relacionado. |
   | 5 | `value borrowed here after move` | El choque: aquí miras la taquilla sin llave. Los ^^^ marcan el problema. |
   | 6 | `note: consider changing this parameter type ...` | El taller guardar se queda la llave. Si solo necesita mirar, que pida un pase de visita (&str). |
   | 7 | `help: consider cloning the value ...` | Encarga un duplicado con .clone(), si te vale el coste. Los +++ es lo que se añade. |

   Pasar el ratón o el foco por una nota ilumina las líneas del original que traduce. Un interruptor
   «Notas en español: sí/no» deja el mensaje limpio, tal como saldrá en la terminal. Las líneas
   largas se parten con sangría francesa de 6 caracteres, igual que en una terminal de 80 columnas.
6. **Enlaces**: «Leer en el Libro: 4.1 ¿Qué es el ownership?» y «Explicación larga de E0382 (en inglés)».

En el **código** de la izquierda aparecen, tras responder, marcas en el margen (llave en la línea 4,
gancho en la 5, octógono en la 6), el `botin` de las líneas 4 y 5 subrayado de puntos, el de la 6
con subrayado ondulado, la línea 6 con fondo de error y dos notas a lápiz: «entregas la llave» y «la
usas sin llave».

### 5.5 Accesibilidad

- Opciones: botones de opción reales agrupados (`fieldset`, `role="group"` con su título). Teclado: 1 a 4 eligen, Intro prueba, P lleva a la pista.
- Si se pulsa «Probar combinación» sin elegir: «Elige una opción con el dial o con las teclas 1 a 4 antes de probar.» (`role="alert"`).
- La ficha recibe el foco al aparecer (sin anillo, porque no es un control) y es una región con nombre; las notas son enfocables.
- El dial está oculto al lector de pantalla; su posición se anuncia en el texto en vivo de debajo.
- La ficha entra con fundido y 12 px de desplazamiento (200 ms); con movimiento reducido, solo fundido de 120 ms.

### 5.6 Móvil

Una columna: código (con las notas del margen debajo de cada línea), pregunta, dial de 250 px, ruedas,
botones y la ficha debajo, como pide §4.3.4. La lámina previa se oculta (en el juego sería la pestaña
«Ver el mecanismo»). Capturas: [movil-reto-pregunta-dia.png](../maquetas/capturas/movil-reto-pregunta-dia.png)
y [movil-reto-fallo-noche.png](../maquetas/capturas/movil-reto-fallo-noche.png).

---

## 6. Lámina: entregar la llave (`lamina-ownership.html`)

![Lámina, paso 3, de día](../maquetas/capturas/lamina-dia.png)

### 6.1 El programa y el guion

Programa que **sí compila** (regla 3 de §6.1: lo que no compila lo enseña la ficha, no la lámina).
Salida real: `Guardo lingotes` [verificado con `rustc 1.100.0`].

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
| 1 | 5 | Bandeja de `main` vacía en el mostrador | Empieza por `main`; se pone su bandeja. | bandeja de main |
| 2 | 6 | Casillero `botin` con la llave patentada; «lingotes» en la taquilla 08; flecha a la taquilla | La chapa dice: taquilla 08, ocupado 8, caben 8. | botin, taquilla 08 |
| 3 | 7 | Bandeja de `guardar` encima; **la llave viaja** de `botin` a `maletin`; `botin` rayado, gancho vacío y sello «Movido» | Esto es mover. La taquilla 08 no se toca. | botin, maletin |
| 4 | 2 | Pase de visita discontinuo con ojo («pase de println!») hacia `maletin`; la salida imprime | `println!` pide un pase de visita (`&`) para leer. | pase |
| 5 | 3 | Se retira la bandeja de `guardar`; **la taquilla 08 queda vaciada** (contorno punteado) | Se libera aquí, en esta `}`, decidido al compilar: no pasa ningún barrendero. | taquilla 08 |
| 6 | 8 | Aviso del Escribano junto a `botin`: «Si usaras botin aquí: el Escribano no compila (E0382)» | Por eso no se puede usar: la taquilla ya está vacía. | botin, aviso |
| 7 | 9 | Mostrador vacío | `botin` no tenía llave: no vacía nada. Nunca se vacía dos veces la misma taquilla. | bandeja de main |

Todas las reglas de veracidad que tocan se cumplen: la metáfora va con el término real, mover no
copia ni borra los datos, la liberación ocurre en una `}` concreta, `println!` toma de verdad una
referencia, la chapa lleva los tres datos de un `String` y se avisa de que los números de taquilla son
de ejemplo. No hace falta el sello «Simplificado».

### 6.2 La manivela

- **Controles**: «Volver al principio», «Paso atrás», **«Girar la manivela»** (principal; su icono de manivela da un cuarto de vuelta en cada paso) y «Hasta el final». Encima, los siete pasos numerados como paradas de tranvía, que también son botones. Teclado: flechas, Inicio y Fin.
- **Sincronía**: la línea actual tiene la flecha de latón y el fondo `linea-actual`; la lámina enseña el estado **después** de esa línea; lo que cambió lleva un **halo de latón fijo** durante ese paso.
- **Enlace en los dos sentidos**: pasar el ratón por `botin` o `maletin` en el código ilumina su casillero, y al revés.
- **Texto equivalente**: la narración está en una región `aria-live` y en el `<desc>` del SVG; además, «Ver la lámina como tabla» da paso, línea, estado de `botin`, de `maletin`, de la taquilla 08 y la salida.
- **Salida del programa** en su propia ventanilla: «Todavía no se ha impreso nada.» hasta el paso 4.

### 6.3 Movimiento

| Nivel | Llave | Bandejas, pase y aviso | Halo |
|---|---|---|---|
| Completas | Viaja 320 ms con `--curva-mecanica` | Fundido de 200 ms | Fijo, sin parpadeo |
| Reducidas | Aparece en su sitio con fundido de 120 ms | Fundido de 120 ms | Fijo |
| Mínimas | Cambio directo | Cambio directo | Fijo (ver §11) |

Nada se mueve si el jugador no gira la manivela. Captura con movimiento reducido:
[lamina-reducido-dia.png](../maquetas/capturas/lamina-reducido-dia.png).

### 6.4 Dos composiciones

El SVG se construye desde un objeto de composición: **ancha** (720 × 400: mostrador a la izquierda,
consigna a la derecha) y **estrecha** (390 × 660: consigna debajo, flecha por el borde derecho). La
estrecha se elige cuando el lienzo mide menos de 620 px, para que el texto del dibujo no baje de 14 px
en un móvil. En móvil la banda de la manivela queda **pegada abajo** al desplazarse.
Capturas: [movil-lamina-dia.png](../maquetas/capturas/movil-lamina-dia.png) y, con texto al 150 %,
[lamina-texto-150-dia.png](../maquetas/capturas/lamina-texto-150-dia.png).

---

## 7. Insignias (`logros.html`)

![Insignias de día, completa](../maquetas/capturas/logros-completo-dia.png)

### 7.1 Composición

- **Resumen**: «9 de 33 insignias en el estuche» y cuatro barras, una por metal: «Hierro, común 2 de 3», «Latón, de distrito 5 de 19», «Plata, de maestría 2 de 5», «Pan de oro, la más rara 0 de 6».
- **El estuche** (8 columnas): caja de esmalte con forro de **terciopelo verde**, filete de pan de oro y tres grupos: «Del golpe» (una por distrito, escudo), «De oficio» (por cómo trabajas, círculo) y «Secretas» (rombo). Filtro: «Todas», «Conseguidas», «Por conseguir».
- **Ficha de la insignia elegida** (4 columnas, fija al desplazarse): la insignia grande sobre terciopelo, nombre, metal y grupo, cómo se consigue, estado, lo que se dice en Herrumbre (solo si la tienes) y la escala de rareza con su metal marcado.

### 7.2 Rareza, ocultas y progreso

- **La rareza es el metal** (§4.9): hierro, latón, plata y pan de oro. No hay porcentaje de jugadores que la tienen: la versión web no tiene servidor ni telemetría (decisión de arquitectura), y un dato inventado sería mentir.
- **Bloqueada**: hueco hundido en el terciopelo con la silueta de su forma y el emblema apagado. Muestra la condición, sin sorpresas (§9.4).
- **Secreta**: hueco con «?», nombre «Insignia secreta» y estado «Insignia secreta: sigue jugando.»; no dice cómo se consigue.
- **Progreso**: las que se cuentan llevan una barra pequeña y «6 de 10» bajo el nombre, y en la ficha una barra `role="progressbar"` con «Llevas 6 de 10 mensajes. Te faltan 4.».
- **Conseguida**: insignia esmaltada (estilo *cloisonné*): aro de metal con degradado, campo de esmalte (verde en las de distrito, granate o azul telégrafo en las de oficio), filete interior, emblema grabado y un único brillo.

### 7.3 Catálogo de la maqueta (33)

| Grupo | Insignias | Fuente |
|---|---|---|
| Del golpe (17, latón salvo la última) | Carné de la banda, Lacre y bisagra, Fiel contraste, Oficio aprendido, Cambio de aguja, **Una llave, un dueño**, **Pase de visita**, Ficha en regla, Todas las rampas, Atención al público, Huésped de honor, Acuse de recibo, Insignia de gremio, A su hora, Ensayo general, Cinta en marcha, El golpe del siglo (pan de oro) | Las dos en negrita son de §9.4; el resto son propuestas de nombre |
| De oficio (12) | Primer clac, Manos limpias, Noche sin alarmas, Lector de letra pequeña, Desastre arreglado, Sin óxido, Nada en el apartado, Doble comprobación, La siguiente caja (de §9.4); Amigo del Escribano (del «Amigo del Perito» del temario); A la tercera va la vencida y Volver a mirar (nuevas: premian insistir y usar la lámina, como pide el temario en «mentalidad de crecimiento») | |
| Secretas (4) | Leer el plano (§9.4) y tres más sin definir | |

### 7.4 Por qué el terciopelo es oscuro también de día

El estuche es un objeto, como la placa de latón, que «es latón con cualquier luz». De día se ve como
un joyero oscuro sobre la mesa celadón y las insignias brillan más. El texto de dentro usa marfil y
marfil tenue con contraste comprobado (8,62 y 5,74:1 sobre el terciopelo de día; 11,60 y 7,73:1 de
noche), y el foco dentro del estuche usa el latón claro `#E2BC5E` en los dos modos (7,82 y 5,81:1).

Móvil: tres insignias por fila y la ficha debajo. Captura: [movil-logros-noche.png](../maquetas/capturas/movil-logros-noche.png).

---

## 8. Ajustes (`ajustes.html`)

![Ajustes de día, completa](../maquetas/capturas/ajustes-completo-dia.png)

Índice fijo a la izquierda (marca la sección visible) y seis secciones. Cada fila: nombre y ayuda a la
izquierda; el control real a la derecha. Todo se aplica y se guarda al momento en `rc.ajustes.v1`, con
un aviso discreto «Cambio guardado.» en una región `role="status"`.

| Sección | Ajuste | Control | Valor de partida |
|---|---|---|---|
| **Aspecto** | Modo de color | Teclas: Automático, Noche, Día. La ayuda dice qué pide ahora el sistema. | Automático |
| | Contraste alto | Interruptor | Apagado |
| | Colores para daltonismo | Interruptor | Apagado |
| | Vista previa | Línea de código con sintaxis y tres estados: Conforme (✓), No compila (✕), Nota al margen (!) | |
| **Lectura** | Tamaño del texto | Regulador de 90 % a 150 % en pasos de 10, valor en texto | 100 % |
| | Letra de lectura | Teclas: Archivo o Lectura fácil (Atkinson Hyperlegible Next), con muestra que incluye `Il1 O0 rn m` | Archivo |
| | Mostrar los términos en inglés | Interruptor | Encendido |
| | Abrir el mensaje original de rustc | Interruptor | Apagado |
| **Movimiento** | Animaciones | Teclas: Completas, Reducidas, Mínimas, con lo que cambia cada una; aviso si el sistema pide menos movimiento | Según el sistema |
| | Pruébalo con el dial | Dial pequeño y «Girar el dial»: se mueve con el nivel elegido | |
| **Sonido** | Volumen general, Música, Ambiente, Efectos | Reguladores de 0 a 100 % | 80, 45, 60, 75 |
| | Subtítulos de sonido, Modo calma, Audio en mono, Silenciar al cambiar de ventana | Interruptores | Sí, no, no, sí |
| **Juego** | Tu alias en Herrumbre | Campo de texto (`autocomplete="nickname"`) | Gato |
| | Marcar mi seguridad antes de probar | Interruptor (metacognición del temario) | Apagado |
| | Alarma general en la caja del distrito | Interruptor (§8.6: desactivable) | Encendido |
| | Contrarreloj en el repaso | Interruptor (solo para llaves pulidas) | Apagado |
| | Avisarme de las llaves oxidadas | Interruptor (solo dentro del juego) | Encendido |
| **Tus datos** | Copia de tu partida | «Exportar progreso» e «Importar progreso» | |
| | Empezar una partida nueva | Zona con borde granate y «Borrar mi progreso», que abre un `<dialog>` modal: «¿Borrar todo tu progreso? Perderás 4 distritos, 9 insignias y tu llavero. No se puede deshacer.» con «Borrar mi progreso» y **«Mantener mi progreso»** (con el foco por defecto) | |

Textos que cumplen §9: verbos exactos («Exportar progreso», «Borrar mi progreso», «Mantener mi
progreso»), sin «Restablecer» ni «Cancelar», y la intro de datos dice lo que pasa de verdad: «Tu
partida se guarda solo en este navegador. Nadie más la ve: no hay cuentas ni servidor.».

Móvil: el índice pasa a una fila desplazable y los controles bajan bajo su texto. Captura:
[movil-ajustes-dia.png](../maquetas/capturas/movil-ajustes-dia.png).

---

## 9. Autocrítica: qué se vio en las capturas y qué se corrigió

Cada pantalla se capturó en noche y día con Edge sin interfaz, se miró la imagen y se corrigió. Estas
son las correcciones, en el orden en que aparecieron.

### Ronda 1: portada

| Qué se vio | Por qué era un problema | Corrección |
|---|---|---|
| El logo «Revientacajas» salía cortado («Revientacaja:») | El texto con `background-clip: text` solo se pinta dentro de su caja y la columna era más estrecha que la palabra | `width: max-content`, tamaño con `clamp()` y columna de hasta 560 px |
| De día, la cara de la puerta era casi blanca | Parecía plástico, no esmalte; perdía el contraste con la pared y el dial dejaba de ser el foco | La cara es **el mismo esmalte verde** con luz de día (degradado `#6E9C8C` a `#244539`), como en el render de Blender. La pared sigue siendo celadón. |
| Una mancha gris a la derecha del mando | La sombra del mando estaba dentro del grupo que gira y giraba con él | Sombra y brillo de la esfera fuera del grupo: la luz se queda fija y solo giran marcas, números y mando |
| Un tornillo de la placa del fabricante tapaba el punto de «CÍA.» | | Placa más ancha primero; después, más estrecha y con menos espaciado, porque sus esquinas cortaban el filete de oro |
| El dial era poco protagonista (290 px dentro de una puerta de 760) | El héroe tiene que mandar | Dial de 364 px; placa y bocallave reubicadas |
| En «móvil» la puerta y el conmutador se salían por la derecha | Edge sin interfaz no deja ventanas de menos de ~490 px: la captura de 390 recortaba una página maquetada a 492 | Arnés `herramientas/movil.html` con un marco de 390 px exactos y recorte posterior. Además, columnas `minmax(0, 1fr)` para que ningún hijo ensanche la rejilla. |

### Ronda 2: plano

| Qué se vio | Corrección |
|---|---|
| La leyenda se montaba sobre los rótulos de la tercera fila | Lienzo más alto (880 × 540) y filas reubicadas |
| Muchas paradas cerradas con «Se abre al terminar...» en dos líneas: el plano parecía un formulario | Solo la siguiente parada cerrada dice qué la abre; las demás lo dicen al lector de pantalla |
| En la partida «hotel», la vía de latón pasaba por el Ayuntamiento, que no estaba hecho | La vía de latón llega a la última parada **seguida** terminada (y a la actual si va justo detrás) |
| La ficha de la parada no cabía en 900 px | Render de 150 px, cajas en dos columnas con el estado debajo del nombre, llaves en línea, segundo botón como enlace |
| En móvil, la cabecera ocupaba tres filas | Regla común: en menos de 768 px los enlaces de la cabecera quedan como iconos con nombre accesible |
| El icono de monedas era el de insignia | Icono de moneda propio |

### Ronda 3: reto

| Qué se vio | Corrección |
|---|---|
| Antes de responder, los botones quedaban por debajo de los 900 px | Pregunta en 7 columnas y dial más ruedas en 5, alineados con la rejilla del código y la lámina; lámina más compacta; el código se estira a la altura de la lámina |
| La ficha salía con un marco de foco de latón alrededor | Era el foco programático de una región que no es un control: sin anillo para `tabindex="-1"` |
| Tras fallar, las opciones se partían en tres líneas («y la línea 6 / imprime / lingotes») | La etiqueta «Tu respuesta» pasa debajo del texto, y solo se ven la opción elegida y la correcta |
| El título «Esta vez no: el código no compila» repetía el sello «No compila» | Título «Esta vez no»; el sello dice lo que pasó |
| «Cómo arreglarlo» quedaba debajo de las 30 líneas del mensaje de `rustc` | Se pone antes del mensaje original: primero lo que se puede hacer, luego aprender a leer |
| Al leer la ficha, el código desaparecía por arriba | La columna izquierda (código, respuesta, dial y botones) queda fija al desplazarse |
| Los rótulos de los sectores del dial pequeño medían unos 9 px | Se ocultan en el dial pequeño; la información está en las opciones |
| «El dial apunta a tu respuesta.» antes de elegir nada | «Elige una opción y el dial la señalará.» |
| Tras acertar, el Escribano seguía diciendo «Con su permiso: no compila. Usted entregó...» en tono de rechazo | Cita propia: «Conforme: no compila, tal como usted dijo... Doy fe.» |
| En móvil, el texto bajo el dial y el segundo botón se salían | `minmax(0, 1fr)` y `min-width: 0` en la columna fija |

### Ronda 4: lámina

| Qué se vio | Corrección |
|---|---|
| La chapa de la llave («ocupado 8, caben 8») tocaba el borde del casillero | Casilleros de 76 px y bandejas de 118 px |
| La flecha del dueño cruzaba las taquillas 07 y 10 | Consigna de tres taquillas en una fila; la flecha llega a la 08 por debajo |
| Tres halos a la vez en el paso 3 (bandeja y dos casilleros): no se sabía qué mirar | El halo marca lo que cambió de dueño (`botin` y `maletin`); la bandeja nueva ya se ve sola. Halo más fino (4 px). |
| En móvil, la flecha atravesaba la bandeja de `main` y el sello «Movido», y el pase tapaba «bandeja de guardar» | Composición estrecha con la flecha por el borde derecho; pase desplazado a la derecha del rótulo |
| En móvil, el código quedaba al final de la página | Orden: código, lámina y banda de la manivela pegada abajo; la tabla sale de la banda |
| Con el texto al 150 %, el código se montaba sobre la lámina | Las media queries no ven `--escala-texto`: con 130 % o más, `tema.js` pone `data-texto-grande` y las pantallas densas pasan a una columna. Además, `min-width: 0` en las columnas. |

### Ronda 5: insignias y ajustes

| Qué se vio | Corrección |
|---|---|
| Los emblemas de las insignias no se veían | El `<use>` de los iconos no heredaba el trazo: clase `.emblema` con `stroke: currentColor` |
| «Pan de oro, secreta o final 0 de 6» se partía en dos líneas | «Pan de oro, la más rara» |
| La muestra de lectura apilaba cada trozo de código en su propia línea | La muestra era una rejilla y cada `<code>` se volvía una celda: ahora es un párrafo normal |
| El aviso «Tu sistema pide menos movimiento» salía con «Completas» elegida | `display: flex` del aviso anulaba el atributo `hidden`; regla común `[hidden] { display: none !important }` |
| Con `?tema=dia`, la ficha de Aspecto marcaba «Automático» | El grupo refleja también el parámetro de la URL |
| En móvil, Ajustes se salía por la derecha | El índice desplazable ensanchaba la rejilla: `minmax(0, 1fr)` y `min-width: 0` |
| La línea de muestra de Aspecto escondía el número de línea | Medianil de 52 px; `len` ya no se pinta como tipo |

### Revisión final contra las directrices

| Pregunta | Respuesta |
|---|---|
| ¿Lo memorable es el dial? | Sí: es el único objeto con material completo, aparece en tres pantallas con el mismo dibujo y en dos de ellas **responde a lo que haces** (señala la opción). La portada es la única pantalla con ornamento. |
| ¿Parece plantilla? | No hay tarjetas iguales: cada superficie tiene su material y su radio (puerta 20, ventanilla 12, botón 8, campo 6, ficha 4, placa con chaflán). Las sombras están teñidas de esmalte. Hay un solo filete dorado por pantalla como mucho. |
| ¿Jerarquía? | Un solo botón principal de latón por zona; el resto, esmalte o texto. Títulos en Besley solo para placas y encabezados de zona. |
| ¿Contraste? | Tokens verificados en la dirección creativa y 35 parejas nuevas verificadas (§10.1). Contraste alto probado en captura. |
| ¿Alineación? | Rejilla de 12 columnas con medianil de 24 en todas las pantallas de juego; todo alineado a la izquierda salvo el dial. |
| ¿Defaults prohibidos? | Ni crema con terracota, ni negro con un acento, ni mayúsculas espaciadas (salvo la placa diegética), ni `·`, ni `→` en botones. Comprobado también con una búsqueda en los archivos. |

---

## 10. Comprobaciones hechas

### 10.1 Contraste de los colores nuevos

`python herramientas/contraste.py` (fórmula de luminancia relativa de las WCAG 2.x) [verificado]:

| Pareja | Razón | Mínimo |
|---|---|---|
| Marfil sobre terciopelo (noche / día) | 11,60 / 8,62 | 4,5 |
| Marfil tenue sobre terciopelo (noche / día) | 7,73 / 5,74 | 4,5 |
| Latón sobre terciopelo (noche / día) | 7,82 / 5,81 | 4,5 |
| Hueco de insignia sobre terciopelo (noche / día) | 3,21 / 3,03 | 3 |
| Pestillo echado de hierro sobre esmalte (noche / día) | 3,78 / 4,33 | 3 |
| Pestillo retirado sobre esmalte (noche / día) | 7,51 / 4,87 | 3 |
| Tinta sobre la esfera de marfil del dial | 11,13 | 4,5 |
| Tinta sobre la placa de latón | 7,51 | 4,5 |
| Vía recorrida (latón / bronce) sobre esmalte | 7,51 / 4,87 | 3 |
| Vía por recorrer (borde) sobre esmalte (noche / día) | 4,61 / 3,88 | 3 |
| Nota a lápiz en latón sobre pizarra (noche / día) | 8,78 / 6,00 | 4,5 |
| Texto tenue sobre la línea actual (noche) | 6,37 | 4,5 |
| Error sobre esmalte alto (noche / día) | 5,34 / 6,44 | 4,5 |
| Marfil sobre granate del sello (noche) / blanco cálido sobre granate (día) | 8,35 / 8,18 | 4,5 |
| Pase mutable sobre pizarra (noche / día) | 7,14 / 5,67 | 3 |
| Movido sobre pizarra (noche / día) | 4,78 / 3,93 | 3 |
| Contraste alto: texto y acento, noche y día | 16,65 / 12,10 / 18,84 / 9,89 | 7 |

### 10.2 Otras comprobaciones

| Qué | Cómo | Resultado |
|---|---|---|
| Mensaje de E0382 con ruta `src/main.rs` | `rustc --edition 2024 src/main.rs` con `rustc 1.100.0` | Idéntico al de la ficha, línea a línea [verificado] |
| Los dos arreglos de la ficha | Compilados y ejecutados | Imprimen `lingotes` [verificado] |
| Programa de la lámina | Compilado y ejecutado | Imprime `Guardo lingotes` [verificado] |
| Modo «Automático» | Edge sin interfaz con `--blink-settings=preferredColorScheme=1` y sin él | `data-tema="dia"` con el sistema en claro y `"noche"` en oscuro [verificado] |
| Movimiento del sistema | Edge con `--force-prefers-reduced-motion` | `data-movimiento="reducido"` [verificado] |
| 390 px de ancho | Arnés con marco de 390 px; las siete pantallas sin desbordamiento horizontal | [verificado en capturas] |
| Texto al 150 % | `?escala=1.5` en la lámina | Una columna, sin solapes [verificado en captura] |
| Contraste alto y daltonismo | `?contraste=alto`, `?daltonismo=si` | Sin texturas, bordes de 2 px; semánticos azul y naranja [verificado en captura] |
| Tipografías | Besley, Archivo, Recursive y Atkinson Hyperlegible Next cargan de Google Fonts en Edge 159 | Se ven en todas las capturas [verificado]. Queda resuelto el pendiente de §10.3 de la dirección creativa («la tipografía no se pudo revisar en pantalla»). |
| `light-dark()` | MDN y Edge 159 | Baseline desde mayo de 2024 [verificado] |
| Lector de pantalla real (NVDA, Narrador) y `axe` | | **[sin verificar]**: pendiente para el spike S8 de la arquitectura |

---

## 11. Desviaciones propuestas

Cada una se aparta de algo ya decidido; se explica por qué y qué habría que cambiar.

| # | Qué decía el documento | Qué hace la maqueta | Por qué |
|---|---|---|---|
| D1 | Dirección §4.10: atributo `data-modo` y dos bloques de tokens duplicados | `data-tema` (el nombre de la arquitectura, §4.7) y **un solo bloque con `light-dark()`** | Un solo sitio por color y modo «Automático» sin JavaScript. La arquitectura ya usaba `data-tema`. |
| D2 | Temario T03: dos pasos («¿compila?» y luego el motivo) | **Un dial con dos sectores**: el lado es el primer paso y la posición, el segundo. La lista sigue agrupada en «Sí, compila» y «No compila». | Un solo gesto físico, más cerradura y menos examen. La regla de puntuación del temario se conserva: lado correcto y posición incorrecta cuenta como acierto con una pista. |
| D3 | Dirección §3.A: la lámina junto a la pregunta enseña el casillero ya movido | La lámina previa enseña solo el estado **anterior** a la línea clave | El boceto regalaba la respuesta. |
| D4 | Dirección §6.5: el mensaje original de `rustc` va plegado por defecto | En la maqueta va **desplegado, con notas intercaladas** y un interruptor para quitarlas; «Cómo arreglarlo» va antes | Propuesta: desplegado con notas en las primeras 10 fichas del juego (aprender a leerlo es el pilar 4); después, según el ajuste «Abrir el mensaje original de rustc». |
| D5 | Dirección §5.5: con movimiento «Mínimas», la lámina va «sin halo» | **Halo fijo en los tres niveles** | El halo no es movimiento: es la información de qué cambió en este paso. Quitarlo deja sin ella a quien pide menos movimiento. |
| D6 | Dirección §4.1.2: el día es celadón | La pared y los paneles, sí; **la puerta de la portada y el estuche de insignias conservan su esmalte y su terciopelo verdes** | Son objetos, como las placas de latón (la propia §4.1.2 lo razona así para las placas). La prueba de render de §7.3 concluyó lo mismo para el esmalte. |
| D7 | Dirección §4.3.1 y encargo: menú con «Continuar, Nueva partida, Repaso, Logros, Ajustes» (y Créditos y Salir en el boceto) | «Seguir el golpe, Plano de Herrumbre, Repasar llaves, Insignias, Ajustes» y, aparte, «Empezar una partida nueva». Créditos en el pie. | Verbos de §9.4; la opción que puede costar progreso va separada y al final. «Salir del juego» solo en escritorio [no maquetado]. |
| D8 | Dirección §4.3.1: «5 de 15 pestillos retirados» con El Puerto en curso | «4 de 15» | Con El Puerto en curso hay 4 distritos terminados (el prólogo no tiene pestillo). |
| D9 | Arquitectura §4.7: `data-movimiento="completo, reducido, ninguno"`; dirección: «Completas, Reducidas, Mínimas» | Se mantienen los valores de la arquitectura y las etiquetas de la dirección | Solo es un aviso para quien programe: `ninguno` se rotula «Mínimas». |
| D10 | Nada | **Texto grande (130 % o más)**: las pantallas densas pasan a una columna con `data-texto-grande` | Las media queries no reaccionan a `--escala-texto`. Alternativa en Svelte: *container queries*. |
| D11 | Dirección §4.2.1: nunca menos de 14 px | Los números de la esfera del dial pequeño (190 px) quedan por debajo | Son ilustración oculta al lector de pantalla; la información está en las opciones. Los rótulos de sector sí se ocultan en el dial pequeño. |
| D12 | Nada | Materiales nuevos: terciopelo, hueco, hierro, marfil de esfera y baquelita (§2.3) | Hacían falta y tienen contraste comprobado. Pasan a `tokens.toml`. |
| D13 | Nada | **Rareza = metal**, sin porcentaje de jugadores | No hay servidor ni telemetría en la web. |

---

## 12. Del HTML a Svelte: qué se reutiliza

Las maquetas no son código del juego, pero están hechas para trasladarse sin rehacer el diseño.

| Pieza de la maqueta | Componente o módulo en `app/` (arquitectura §4.1) | Notas |
|---|---|---|
| Variables de `herrumbre.css` | `app/src/lib/tema/tokens.css`, generado desde `tokens.toml` | Añadir los materiales de §2.3 |
| Primera mitad de `tema.js` | `static/tema-inicial.js` | Es ya lo que pide la arquitectura: externo, en el `<head>`, sin destello |
| `Herrumbre.dial()` | `Dial.svelte` (`posiciones`, `sectores`, `valor`, `tamano`) | El giro en trinquete con `steps()` y el camino corto se copian tal cual |
| Ruedas, pestillos, pilotos | `Ruedas.svelte`, `Pestillos.svelte`, `Piloto.svelte` | Datos de `nucleo` |
| Placa, botones, interruptor, regulador, teclas | `Placa.svelte`, `Boton.svelte`, `Interruptor.svelte`, `Regulador.svelte`, `Teclas.svelte` | Con su rol ARIA y sus estados |
| Ventanilla con marcas y notas al margen | `Ventanilla.svelte` + clases de Lezer | Las marcas vienen del `InformeCompilacion` del núcleo |
| Ficha del Escribano y notas del mensaje de `rustc` | `FichaEscribano.svelte` | Las notas (parte del mensaje → nota) son contenido TOML por código de error, validado en CI contra la salida real de `rustc` |
| Lámina | `Escenario.svelte` con la piel «taquilla y bandeja» | El guion de 7 pasos de la maqueta es exactamente el tipo de dato que produce `crates/memoria` (`Declarar`, `LlamarFuncion`, `Mover`, `Prestar`, `CerrarAmbito`...). Las dos composiciones (ancha y estrecha) deberían salir de `disponer(escena, ancho)`. |
| Insignias | `Insignia.svelte` (forma, metal, esmalte, emblema, estado) | Catálogo en `logros.toml` |
| Ajustes | `/ajustes` con `estado/ajustes.svelte.ts` | Clave `rc.ajustes.v1` ya usada en la maqueta |

---

## 13. Pendientes y dependencias con otras secciones

- **Nombres del temario.** `pedagogia-temario.md` llama al compilador «el Perito», tiene 17 capítulos (0 a 16, con *slices* separados de préstamos) y otros escenarios («El muelle», «La casa de subastas»...). Las maquetas siguen la dirección creativa: el Escribano y los 15 distritos. El plano se dibuja desde un arreglo de datos, así que admite cualquier número de paradas; hay que cerrar la lista.
- **Pistas.** La dirección habla de estetoscopio, rayos X, chuleta y silenciador; el temario, de estetoscopio, linterna y ganzúa. La maqueta solo usa «Pedir pista al Tuerto» y menciona los rayos X.
- **Cajas por distrito y ruedas por caja.** La maqueta usa 4 y 4 (3 en el prólogo, 1 en el Banco). Lo fija el temario.
- **Desbloqueo paralelo.** La traducción del grafo del temario a distritos (§4.3) es una propuesta.
- **Botín y alarmas.** Monedas, precios del Tuerto y cuánto resta una alarma son de mecánicas; la maqueta solo dice «La alarma resta botín, no progreso».
- **Pantallas no maquetadas:** la apertura (el único momento orquestado), el briefing, el Cuaderno, el Llavero, el repaso («Repasar llaves» lleva de momento a la lámina), la vista Ciudad, el taller de escritorio, créditos y el estado sin partida guardada.
- **Recursos 3D.** La puerta de la portada es SVG a la espera del render T01; el dial y los pestillos seguirán en SVG encima (§7.1 de la dirección). La ficha de parada usa el único render que existe, la caja fuerte de prueba.
- **Audio.** Las maquetas no suenan; los ajustes de sonido son solo interfaz.
- **Tipografías.** Las maquetas usan el CDN de Google Fonts; el juego debe servirlas desde su propio dominio en `woff2` con subconjunto latino (arquitectura §4.7). El cero con punto de Recursive sigue sin configurar.
- **Accesibilidad.** Falta pasar `axe` y probar con NVDA y Narrador (spike S8).
- **Datos de ejemplo.** Fechas, monedas (340, 1260), insignias conseguidas y llaves son inventados para la maqueta.

---

## 14. Índice de capturas

Todas en `docs/plan/maquetas/capturas/`. Escritorio a 1440 × 900 salvo las «completas».

| Pantalla | Noche | Día | Otras |
|---|---|---|---|
| Portada | [portada-noche](../maquetas/capturas/portada-noche.png) | [portada-dia](../maquetas/capturas/portada-dia.png) | [dial en «Insignias»](../maquetas/capturas/portada-apunta-insignias-noche.png), [sin parámetros, sigue al sistema](../maquetas/capturas/portada-auto-sin-parametros.png), [móvil](../maquetas/capturas/movil-portada-noche.png) |
| Plano | [plano-noche](../maquetas/capturas/plano-noche.png) | [plano-dia](../maquetas/capturas/plano-dia.png) | [partida «hotel», noche](../maquetas/capturas/plano-hotel-noche.png), [partida «hotel», día](../maquetas/capturas/plano-hotel-dia.png), [daltonismo y contraste alto](../maquetas/capturas/plano-daltonismo-dia.png), [móvil](../maquetas/capturas/movil-plano-dia.png) |
| Reto, pregunta | [reto-pregunta-noche](../maquetas/capturas/reto-pregunta-noche.png) | [reto-pregunta-dia](../maquetas/capturas/reto-pregunta-dia.png) | [móvil](../maquetas/capturas/movil-reto-pregunta-dia.png) |
| Reto, fallo | [reto-fallo-noche](../maquetas/capturas/reto-fallo-noche.png) | [reto-fallo-dia](../maquetas/capturas/reto-fallo-dia.png) | completas: [noche](../maquetas/capturas/reto-fallo-completo-noche.png) y [día](../maquetas/capturas/reto-fallo-completo-dia.png); [contraste alto](../maquetas/capturas/reto-fallo-contraste-alto-noche.png); [móvil](../maquetas/capturas/movil-reto-fallo-noche.png) |
| Reto, acierto | | [reto-acierto-dia](../maquetas/capturas/reto-acierto-dia.png) | |
| Lámina | [lamina-noche](../maquetas/capturas/lamina-noche.png) (paso 3) | [lamina-dia](../maquetas/capturas/lamina-dia.png) (paso 3) | [paso 5, la taquilla se vacía](../maquetas/capturas/lamina-paso4-noche.png), [movimiento reducido, paso 6](../maquetas/capturas/lamina-reducido-dia.png), [texto al 150 %](../maquetas/capturas/lamina-texto-150-dia.png), [móvil](../maquetas/capturas/movil-lamina-dia.png) |
| Insignias | [logros-noche](../maquetas/capturas/logros-noche.png) | [logros-dia](../maquetas/capturas/logros-dia.png) (con una a medias) | completas: [noche](../maquetas/capturas/logros-completo-noche.png) y [día](../maquetas/capturas/logros-completo-dia.png); [móvil](../maquetas/capturas/movil-logros-noche.png) |
| Ajustes | [ajustes-noche](../maquetas/capturas/ajustes-noche.png) | [ajustes-dia](../maquetas/capturas/ajustes-dia.png) | completas: [noche](../maquetas/capturas/ajustes-completo-noche.png) y [día](../maquetas/capturas/ajustes-completo-dia.png); [móvil](../maquetas/capturas/movil-ajustes-dia.png) |
| Índice | [indice-noche](../maquetas/capturas/indice-noche.png) | | |

### Fuentes consultadas

- MDN, `light-dark()`: <https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/light-dark>
- css.dev, `light-dark()` (soporte): <https://css.dev/functions/light-dark>
- El Libro de Rust en español, capítulo 4.1: <https://book.rustlang-es.org/ch04-01-what-is-ownership.html>
- Índice de errores de `rustc`, E0382: <https://doc.rust-lang.org/error_codes/E0382.html>
