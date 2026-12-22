# La carpeta del plan de Revientacajas

Aquí está todo el material con el que se planificó **Revientacajas: el golpe del siglo**, el
videojuego para aprender Rust jugando, antes de escribir el juego. El documento que hay que leer
primero no está en esta carpeta, sino un nivel más arriba:
**[`docs/PLAN_MAESTRO.md`](../PLAN_MAESTRO.md)**. Reúne el resumen ejecutivo, los siete capítulos
del plan, los anexos, el glosario y el registro de cambios. Todo lo demás de esta carpeta es su
material de apoyo.

Versión del plan: 1.7, del 21 de diciembre de 2026, con el canon 1.6. Estado: plan aprobado, **H0
cerrada el 20-12-2026** y **Fase P cerrada el 18-12-2026**, salvo el `git push` y ejecutar
`herramientas/configurar-github.ps1`, que haces tú. Las seis decisiones de la Fase P (U01 a U06)
están tomadas y aplicadas, y las diez que ya había tomado el canon quedan aceptadas sin cambios. Los
conflictos K97 y K103 y las cuatro reglas de FP13 se cerraron el 18-12-2026. La revisión 1.4, del
mismo día, arregla quince contradicciones (K114 a K128) y prepara cinco decisiones pequeñas (K129 a
K133, en [`propuestas-fase-p.md`](propuestas-fase-p.md), apartado C), que tomaste el mismo día con
la opción recomendada. La revisión 1.5, también del 18-12-2026, recoge tu revisión del plan (canon
aprobado) y las tres tareas que decidiste no hacer: sin autenticación en dos pasos en GitHub (FP6),
sin probadores externos, porque las pruebas como principiante son sesiones de juego tuyas y, tras
publicar, los datos de uso (FP9), y sin registro de horas, porque el avance se mide por hitos
terminados (FP10). La revisión 1.6, del 21-12-2026, aplica los 146 ajustes que dejaron los *spikes*
de H0 ([`spikes/ajustes-aplicados.md`](spikes/ajustes-aplicados.md)), y la 1.7, del mismo día, tus respuestas
a lo que dejaron abierto. U12 se decidió el 20-12-2026,
tras el *spike* S10. Las demás decisiones (U07 a U19) siguen pendientes, cada una con su fecha
(apartado 7.12.3 del plan maestro), salvo U13, la gratificación a probadores, que queda sin objeto.

## Por dónde empezar

| Quiero... | Abre |
|---|---|
| Entender el proyecto en 20 minutos | El resumen ejecutivo de [`PLAN_MAESTRO.md`](../PLAN_MAESTRO.md) |
| Saber qué tengo que decidir y para cuándo | El apartado 7.12 de [`PLAN_MAESTRO.md`](../PLAN_MAESTRO.md) y la tabla f.1 de [`canon.md`](canon.md) |
| Ver lo que ya decidí y qué cambió por ello | [`decisiones.md`](decisiones.md) (U01 a U06 y el canon f.2, del 16-12-2026) y el apartado e.8 de [`canon.md`](canon.md) |
| Comprobar un nombre, una cifra, el texto de un botón o una ruta | [`canon.md`](canon.md) |
| Ver cómo se verá el juego | [`maquetas/index.html`](maquetas/index.html) (se abre con doble clic en el navegador) o las capturas de [`maquetas/capturas/`](maquetas/capturas/) |
| Ver el arte 3D real | [`arte/renders/`](arte/renders/) y la apertura animada en [`arte/web/apertura/`](arte/web/apertura/) |
| El detalle de un tema concreto | La sección correspondiente de [`secciones/`](secciones/) (tabla de abajo) |

## Qué manda cuando dos documentos no coinciden

1. [`canon.md`](canon.md).
2. [`../PLAN_MAESTRO.md`](../PLAN_MAESTRO.md), que ya aplica el canon y tus decisiones U01 a U06. Los
   diseños de los datos de uso anónimos (U04: apartados 6.11.6 y 4.11.8) y del cambio de dominio
   (U05: apartado 6.11.5) solo están ahí.
3. Las secciones de [`secciones/`](secciones/), cada una en su tema. Se escribieron antes que el
   canon y se ajustaron a él el 18-12-2026 (tarea FP3).
4. Las maquetas de [`maquetas/`](maquetas/): mandan en lo visual, no en los textos ni en las cifras.
5. Las tres propuestas de arquitectura descartadas: solo historia.

## Archivos de esta carpeta

### Raíz

| Archivo | Qué es |
|---|---|
| [`README.md`](README.md) | Este índice |
| [`canon.md`](canon.md) | La fuente única de verdad: orden de autoridad, glosario canónico, tabla maestra de paradas y temario, cifras canónicas, registro de los 113 conflictos (K01 a K113, todos cerrados; K97 y K103, el 18-12-2026) y las 19 decisiones del usuario (U01 a U19; U01 a U06, ya decididas) |
| [`decisiones.md`](decisiones.md) | Tus decisiones, con su fecha: U01 a U06 y la aceptación sin cambios del canon f.2, del 16-12-2026; FP14 y FP15; K97, K103 y las reglas de FP13, del 18-12-2026; las tareas de la Fase P que decidiste no hacer (FP6 en parte, FP9 y FP10) y tu revisión del plan, del 18-12-2026. Lo que no aparece sigue pendiente; para anotar las siguientes, la plantilla del apartado 7.12.6 del plan maestro |
| [`propuestas-fase-p.md`](propuestas-fase-p.md) | Las seis decisiones que cierran la Fase P (K97, K103 y las cuatro reglas de FP13), cada una con sus opciones y una recomendación. Respondidas el 18-12-2026: la opción A en las seis. Su apartado C prepara las cinco decisiones pequeñas de la revisión 1.4 (K129 a K133), respondidas el 18-12-2026: la opción A en las cinco |

### `maestro/`: los capítulos del plan maestro

Los siete capítulos, copiados tal cual de [`PLAN_MAESTRO.md`](../PLAN_MAESTRO.md) en la versión 1.7.
Hasta la 1.6 eran los de la edición, sin las revisiones 1.1 a 1.5; esa versión sigue en el historial
de Git. El documento de referencia es el plan maestro: si cambias uno de sus capítulos, vuelve a
copiarlo aquí.

| Archivo | Capítulo |
|---|---|
| [`01-vision-y-mundo.md`](maestro/01-vision-y-mundo.md) | 1. Visión, concepto y mundo: qué es el juego, para quién, pilares, por qué enseña Rust, Herrumbre, las paradas, la historia, los personajes y la voz |
| [`02-pedagogia.md`](maestro/02-pedagogia.md) | 2. Pedagogía: principios, láminas, tipos de reto, el temario parada a parada, el proyecto final, maestría, evaluación y veracidad |
| [`03-experiencia-de-juego.md`](maestro/03-experiencia-de-juego.md) | 3. Experiencia de juego: bucles, la cerradura, pistas, economía, progresión, repaso, modos, barras de progreso, insignias, cosméticos, ajustes y guardado |
| [`04-interfaz.md`](maestro/04-interfaz.md) | 4. Interfaz: navegación, flujos, todas las pantallas y menús, componentes, *layout*, modo noche y día, accesibilidad |
| [`05-identidad-visual-arte-y-audio.md`](maestro/05-identidad-visual-arte-y-audio.md) | 5. Identidad visual, láminas, 2D y 3D, pipelines de Blender e Inkscape, lista de recursos, audio y presupuestos de peso |
| [`06-arquitectura-y-motor.md`](maestro/06-arquitectura-y-motor.md) | 6. Arquitectura técnica y motor de retos: herramientas, repositorio, diseño, formato del contenido, corrección, validación en CI, visualizaciones, taller, despliegue y *spikes* |
| [`07-hoja-de-ruta.md`](maestro/07-hoja-de-ruta.md) | 7. Hoja de ruta: hitos, desglose del trabajo, calidad, definición de terminado, repositorio, agentes, riesgos, costes y decisiones |

### `secciones/`: las doce secciones de detalle

Escritas en paralelo por especialistas el 16 de diciembre de 2026, antes del canon.

| Archivo | Qué contiene |
|---|---|
| [`direccion-creativa.md`](secciones/direccion-creativa.md) | Concepto, mundo, distritos, historia, personajes, identidad «Esmalte y pan de oro», tokens, tipografía, movimiento, láminas, 2D y 3D, audio y voz |
| [`pedagogia-temario.md`](secciones/pedagogia-temario.md) | Diseño instruccional y temario completo, con retos de ejemplo compilados con `rustc` 1.100 |
| [`sistemas-de-juego.md`](secciones/sistemas-de-juego.md) | Bucles, mecánicas, economía, progresión, repaso espaciado, modos, catálogo de insignias, cosméticos, ajustes y guardado |
| [`ux-pantallas-y-componentes.md`](secciones/ux-pantallas-y-componentes.md) | Navegación, fichas de pantallas, componentes, *layout*, accesibilidad WCAG 2.2 AA y ajustes de interfaz |
| [`maquetas.md`](secciones/maquetas.md) | Cómo están hechas las maquetas, qué comprueban y qué se reutiliza al pasar a Svelte |
| [`arte-y-audio-produccion.md`](secciones/arte-y-audio-produccion.md) | Lista de recursos, pipeline de Blender e Inkscape, formatos, pesos, audio y licencias |
| [`arquitectura-decision.md`](secciones/arquitectura-decision.md) | La decisión de arquitectura («C+»: Svelte 5 y TypeScript, núcleo Rust en WASM, Tauri 2 en escritorio) |
| [`motor-de-retos-y-contenido.md`](secciones/motor-de-retos-y-contenido.md) | Esquemas TOML, corrección, validación en CI, motor de visualizaciones, taller y guía de autoría |
| [`hoja-de-ruta.md`](secciones/hoja-de-ruta.md) | Fases, hitos, desglose del trabajo, calidad, riesgos, costes y decisiones |
| [`arquitectura-propuesta-rust-web.md`](secciones/arquitectura-propuesta-rust-web.md) | Propuesta descartada: todo en Rust con Leptos |
| [`arquitectura-propuesta-bevy.md`](secciones/arquitectura-propuesta-bevy.md) | Propuesta descartada: motor Bevy |
| [`arquitectura-propuesta-hibrido.md`](secciones/arquitectura-propuesta-hibrido.md) | Propuesta híbrida, base de la elegida |
| [`muestras/`](secciones/muestras/direccion-creativa-muestra.html) | Muestra navegable de la identidad (`direccion-creativa-muestra.html`), la primera prueba de render «vitrina esmaltada» en noche y día y su guion de Blender |

### `spikes/`: las pruebas técnicas de H0

| Archivo | Qué es |
|---|---|
| [`informe.md`](spikes/informe.md) | Los doce *spikes*: qué se construyó, cada criterio medido y el cierre de H0 |
| [`ajustes-aplicados.md`](spikes/ajustes-aplicados.md) | Los 146 ajustes al plan, uno a uno, con su apartado y su estado; tus respuestas y los seguimientos de código |
| `s3-prueba-nvda.md`, `s4-prueba-manual.md`, `s6-revision.md`, `s7-prueba-safari.md`, `s8-revision.md`, `s9-humo-manual.md`, `s11-revision.md` | Las guías de lo que se comprueba a mano |
| `s2-sandbox-informe.txt`, `s10-sandbox-informe.txt` | Los resultados en Windows Sandbox |
| [`capturas/`](spikes/capturas/) | Las capturas de las pruebas |

### `maquetas/`: maquetas navegables en HTML

| Archivo o carpeta | Qué es |
|---|---|
| [`index.html`](maquetas/index.html) | Índice de las maquetas |
| [`portada.html`](maquetas/portada.html) | Portada y menú principal |
| [`plano.html`](maquetas/plano.html) | Plano de la Línea 1 |
| [`reto-compila.html`](maquetas/reto-compila.html) | La cerradura con un reto «¿Compila?» y la ficha del Escribano |
| [`lamina-ownership.html`](maquetas/lamina-ownership.html) | Una lámina: entregar la llave (mover un `String`) |
| [`logros.html`](maquetas/logros.html) | El estuche de insignias |
| [`ajustes.html`](maquetas/ajustes.html) | Ajustes |
| [`capturas/`](maquetas/capturas/) | 38 capturas PNG: noche y día, escritorio y móvil, contraste alto, daltonismo, texto al 150 % y movimiento reducido |
| [`estilos/`](maquetas/estilos/) | `herrumbre.css` (tokens y componentes) y `tema.js` (modo noche y día) |
| [`herramientas/`](maquetas/herramientas/) | `capturar.py` (capturas automáticas), `contraste.py` (comprobación de contrastes) y `movil.html` (arnés de 390 px) |
| [`recursos/`](maquetas/recursos/) | Renders de la caja fuerte que usan las maquetas |

### `arte/`: arte y audio de prueba

Arte real hecho en el equipo del proyecto para probar el pipeline. No es el arte definitivo, pero sí
el procedimiento definitivo.

| Archivo o carpeta | Qué es |
|---|---|
| [`renders/`](arte/renders/) | Renders maestros en PNG de la caja fuerte (vista de héroe con EEVEE y con Cycles, vista frontal sin dial), de noche y de día, y el registro de tiempos de render |
| [`web/`](arte/web/) | Los renders convertidos para la web (AVIF y WebP, 1x y 2x), la apertura en 24 fotogramas, en hoja, animada y en vídeo, y `medidas.json` con los pesos |
| [`pruebas/`](arte/pruebas/) | Iteraciones y comparaciones de render, la prueba 2D sobre 3D y una página para medir la descodificación |
| [`svg/`](arte/svg/) | El dial de la interfaz y los iconos de muestra en SVG, con la página `prueba-2d.html` |
| [`scripts/`](arte/scripts/) | Guiones de Blender (`caja_fuerte_puerta.py`), de conversión y medida (`convertir_y_medir.py`), de SVG (`generar_svg.py`) y sondeos de la API de Blender |
| [`caja_fuerte_generada.blend`](arte/caja_fuerte_generada.blend) | La escena de Blender 5.2 que genera el guion |
| [`audio-prueba/`](arte/audio-prueba/) | El tic del dial y 8 segundos de lluvia en WAV, Opus, AAC y MP3 |
| [`CREDITOS.toml`](arte/CREDITOS.toml) | Ejemplo del registro de créditos y licencias de recursos de terceros |
