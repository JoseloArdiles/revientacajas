# Guion de las sesiones de H2

H2 lleva las paradas 0 a 6, desde la Estación del Norte hasta el Archivo Municipal. Se prueba en tres momentos:

| Momento | Qué se hace | Cuánto dura |
|---|---|---|
| **El primer día de H2** | La prueba de antes (pre-test) | 10 minutos |
| **Mientras se hace H2** | Tu ronda 0 de cada distrito nuevo, como siempre, exportando el diario | Lo que dure cada una |
| **Al final, en una semana** | 2 o 3 sesiones de juego. En la última, la prueba de después (post-test) y el cuestionario | De 60 a 90 minutos cada una |

Las reglas de juego son las mismas que en [el guion de H1](guion-h1.md): qué se puede y qué no, los bloqueos, las
notas y cómo no perder el diario. Aquí solo está lo que cambia.

## El primer día de H2: la prueba de antes

**Hazla antes de leer o jugar nada de la parada 3**, también antes de revisar sus retos o sus láminas.

1. Pon un cronómetro de 10 minutos y prepara papel.
2. Abre [`no-abrir/h2-pre-test.md`](no-abrir/h2-pre-test.md) y sigue lo que dice.
3. Es normal no saber muchas respuestas. Cuantas menos sepas, mejor se verá lo que enseña el juego.
4. Copia tus letras en `revientacajas-datos\sesiones\notas-h2.md`, **fuera del repositorio**. Si ya sabías algo de las
   paradas 3 a 6 por otro lado, apúntalo.
5. Cierra el archivo. **No la corrijas, no busques las respuestas y no pruebes los programas.** Se corrige al final,
   junto con la otra.

Si H2 ya ha empezado y se te pasó, hazla cuanto antes y apunta qué habías visto ya.

## Mientras se hace H2: tu ronda 0

Juegas cada distrito nuevo antes de estudiarlo y de revisar sus retos. **Exporta el diario cada vez**, antes de cerrar.
Con **Guardar el diario** encendido en Ajustes, Tus datos, no se pierde si se te olvida: quedan las 10 últimas sesiones.
Esos diarios son los que dicen el acierto a la primera de verdad en las paradas 3 a 6: cuando lleguen las sesiones del
final, esos retos ya los habrás visto y no contarán.

## La semana de las sesiones

### Antes de la primera

- Deja preparada la candidata web, igual que en H1. **No uses la web publicada:** en ella los datos de uso son de
  verdad, y tus sesiones no se mezclan con los de los demás.
- Instala también la candidata de escritorio. Al menos una sesión se juega ahí.
- Haz una copia de la [plantilla de notas](plantilla-de-notas.md) para cada sesión.
- **En el escritorio, a la pregunta de los datos de uso contesta «Ahora no».** La web servida en tu equipo no envía
  nada, pero la aplicación de escritorio sí enviaría.

### Cómo se reparten las siete paradas

Las paradas 0 a 6 enteras son bastantes más horas de las que caben. Este reparto es una propuesta: llega a lo que hay
que medir y no repite lo que ya sabes.

| Sesión | Dónde | Qué se juega |
|---|---|---|
| 1 | Web, con una **partida nueva** | El prólogo entero. Después, en las paradas 1 a 4, **Hacer la prueba de acceso** |
| 2 | Escritorio, importando el progreso | El Puerto |
| 3 | Web o escritorio, importando el progreso | El Archivo Municipal, el post-test y el cuestionario |

La prueba de acceso son 8 ruedas sin pistas ni alarmas. Con 7 aciertos, la parada queda convalidada y se abre la
siguiente. **Solo se ofrece si no has empezado ninguna caja de esa parada**, así que hazla nada más entrar. Si no la
pasas, juega esa parada con normalidad: es un hallazgo, y se apunta. Si así no llegas al Archivo, haz una sesión más.

Lo que importa de verdad son **el Puerto y el Archivo**: ahí están la propiedad y los préstamos. Piensa en voz alta
sobre todo en el prólogo y en esas dos paradas, y fíjate en las **láminas**: cada una que no entiendas a la primera va
a las notas, con el nombre de su caja.

### Cada sesión

| Minutos | Qué toca |
|---|---|
| 0-5 | Preparar. Desde la segunda sesión: Ajustes, Tus datos, **Importar progreso** |
| 5 hasta el final | Jugar. Al terminar cada distrito, las preguntas de la parte 4 de la plantilla |
| Los 2 últimos | **Exportar diario de sesión** y **Exportar progreso**, en Ajustes, Tus datos |

Enciende **Guardar el diario** al empezar, en Ajustes, Tus datos, igual que en H1: apagado, se pierde al cerrar, al
recargar, al cambiar de partida o tras media hora sin tocar nada. En el escritorio, el juego pregunta dónde guardar cada archivo: elige `revientacajas-datos\sesiones\`. No se mezclan: cada
sesión da su propio diario.

### La última sesión

| Minutos | Qué toca |
|---|---|
| 0-5 | Preparar e importar el progreso |
| 5-70 | Jugar |
| 70-80 | La prueba de después: abre [`no-abrir/h2-post-test.md`](no-abrir/h2-post-test.md) |
| 80-88 | [Cuestionario final](cuestionario-final.md), sin la parte de los datos de uso |
| 88-90 | Exportar el diario y el progreso, y guardar las notas |

La prueba de después tiene las mismas reglas que la de antes: 10 minutos, papel, sin ejecutar nada y sin buscar nada.
Tampoco vale mirar el juego, tus notas ni el Cuaderno.

---

## Después

### 1. Corrige las dos pruebas

Solo ahora se abre [`no-abrir/h2-respuestas.md`](no-abrir/h2-respuestas.md). Ahí están las respuestas, cómo se calcula el
resultado y qué idea hay detrás de cada opción equivocada.

### 2. Analiza los diarios

Desde la raíz del repositorio, en PowerShell, uno por uno:

```powershell
cargo xtask diario analizar "$HOME\revientacajas-datos\sesiones\diario-revientacajas-ALIAS-AAAA-MM-DD.json"
```

Analiza también los de tu ronda 0 de las paradas 3 a 6: el acierto a la primera se mira en esos.

### 3. Decide

**B1. Enseña lo difícil.** Se cumple si se cumplen las tres:

| Qué | Cómo se sabe | Sí o no |
|---|---|---|
| El post-test llega al **70 %** | 14 aciertos o más de 20 | |
| La ganancia llega a **0,4** | Los pasos están en las respuestas. Con *pre* y *post* como número de aciertos: (post − pre) / (20 − pre) | |
| Las láminas confusas no se publican igual | Cada lámina que apuntaste tiene su *issue* y se rediseña antes de publicar | |

Si no se cumple alguna de las dos primeras, mira en las respuestas **qué parada tiene peor resultado**: es la que se
revisa. Como las paradas 0 a 2 ya las conocías, la ganancia mide sobre todo las paradas 3 a 6.

**Las demás medidas** (pistas, fichas leídas, agobio, bloqueos y las otras) se miran en la misma tabla que en
[el guion de H1](guion-h1.md#las-demás-medidas), con los mismos límites. Aquí cambian tres cosas:

| Medida | Cambio |
|---|---|
| Acierto a la primera | Sale de los diarios de tu ronda 0, no de los de esta semana |
| Llaves oxidadas | Al volver varios días seguidos, es más fácil que salgan. Si salen, no quieres ningún comentario malo |
| El Archivo Municipal | Es la parada más larga. Si en algún momento lo dejarías ahí, apunta el minuto |

### 4. Cierra

1. Cada hallazgo, a un *issue* con la etiqueta `sesion-propia` (o `piloto-R0`, si es de tu ronda 0) y su gravedad.
2. Escribe `docs/sesiones/informe-h2.md`: fechas y versión, hasta dónde llegaste, las dos notas y la ganancia, los
   aciertos por parada, la tabla de B1 y los cinco hallazgos más importantes.
3. El informe **no lleva** los diarios, ni tu alias, ni qué preguntas fallaste contando lo que preguntan: solo el
   número de la pregunta y su parada.
