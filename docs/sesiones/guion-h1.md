# Guion de la sesión de H1

Una sesión de **90 minutos**, de los que unos 70 son de juego. Se hace sin compañía, en tu equipo, siguiendo esta
hoja. Se prueba el juego, no a ti: si algo no se entiende, el fallo es del juego, y encontrarlo es el trabajo.

Léelo entero el día antes. Durante la sesión basta con la tabla de abajo.

| Minutos | Qué toca |
|---|---|
| 0-5 | Preparar: partida nueva, notas y reloj |
| 5-75 | Jugar pensando en voz alta: prólogo, Casilleros y Mercado, hasta donde llegues |
| 75-82 | Escribir código sin ayuda: se abre `no-abrir/h1-enunciado.md` |
| 82-88 | [Cuestionario final](cuestionario-final.md) |
| 88-90 | Exportar el diario y el progreso, y guardar las notas |

## El día antes

### 1. Deja preparado el juego

La sesión se juega con la **candidata**: la versión que se va a publicar, servida en tu equipo. Nunca en una
dirección de `workers.dev`. El servidor de desarrollo (`http://localhost:5173`) vale para ensayar, pero no para la
sesión que cierra H1.

Consigue la web compilada, de una de estas dos maneras:

- **La del flujo de GitHub** (la que pide el plan). Lanza `web-vista-previa` con la acción `compilar`, apunta el
  número de la ejecución y, desde la raíz del repositorio y con la carpeta `app/build` vacía:

  ```powershell
  gh run download NUMERO -n web -D app/build
  ```

- **Compilada en tu equipo,** si no quieres gastar minutos de GitHub Actions. Tiene que ser el mismo *commit*:

  ```powershell
  cargo xtask web --con-datos-de-uso
  ```

Después, sírvela:

```powershell
cd deploy/cloudflare
npx wrangler dev --config wrangler.jsonc
```

La terminal dice en qué dirección queda, normalmente `http://localhost:8787`. Esa terminal se queda abierta hasta el
final de la sesión.

### 2. Ensaya cinco minutos

En una **ventana privada**, empieza una partida de prueba y llega hasta la primera cerradura. Entonces comprueba:

- En el plano, ni la Estación del Norte, ni el Barrio de los Casilleros, ni el Mercado de Pesos y Medidas dicen «El
  tranvía llegará hasta aquí en una próxima versión». Si alguno lo dice, la compilación no lo trae y no sirve.
- En **Ajustes, Tus datos** hay un apartado «Datos de uso». Mira solo si está el título, **no lo leas**. Si no está,
  esta versión no los lleva y el criterio A18 no se puede medir.
- No sale el aviso de que el navegador no deja guardar partidas en esta ventana. Si sale, usa otro navegador, o una
  ventana normal con una partida nueva.
- El diario se exporta y se analiza, con los pasos del minuto 88 y de «Después de la sesión».

Cierra esa ventana al terminar. La partida de prueba se borra con ella.

### 3. Apunta lo que ya conoces

Haz una copia de la [plantilla de notas](plantilla-de-notas.md) y rellena su primera parte. Lo importante es la
última línea: **qué paradas ya has jugado y qué retos has revisado**. Esos retos no cuentan para el acierto a la
primera.

## Minutos 0-5: preparar

1. Cierra el plan, el repositorio, el editor y cualquier cosa donde se pueda preguntar o buscar.
2. Deja a mano la copia de la plantilla, este guion y un reloj. Si vas a grabarte la voz, empieza ahora: la grabación
   se queda en tu equipo.
3. Abre una **ventana privada nueva** y entra en la dirección del juego.
4. Pulsa **Empezar el golpe** y contesta como contestaría alguien que llega de nuevas. A «¿Has programado alguna vez?»,
   la verdad. Deja la dificultad que el juego recomiende.
5. Pulsa **Subir al tren** y apunta la hora. Ese es el minuto 0 de tus notas y también el del diario.

6. Entra un momento en **Ajustes, Tus datos** y, abajo del todo, enciende **Guardar el diario**. Vuelve al juego.

> **Por qué lo del diario.** Sin encenderlo, el diario vive en la memoria de la pestaña y se pierde al recargar, al
> cambiar de partida o tras media hora sin tocar nada. Encendido, se guardan las 10 últimas sesiones, y al exportar
> salen todas juntas. Aun así:
>
> - **No cierres la ventana privada** hasta haber exportado el diario y el progreso: al cerrarla, el navegador lo
>   borra todo.
> - Si tienes que recargar por un fallo, espera cinco segundos sin tocar nada para que se guarde lo último, y apunta
>   el fallo: es un G1 o un G2.

## Minutos 5-75: jugar

Juega en orden: el prólogo (Estación del Norte), los Casilleros y el Mercado. **No te saltes nada**: ni las escenas,
ni el plan del Jefe, ni las láminas. Se prueban también. Si no llegas al Mercado, no pasa nada, y no hay que correr.

**Piensa en voz alta.** Di lo que ves, lo que esperas que pase y lo que te extraña. Si algo te hace pararte,
una fila en las notas. No la adornes: ya la ordenarás.

| Sí se puede | No se puede |
|---|---|
| Las pistas del juego, todas las que quieras | El plan maestro y cualquier archivo del repositorio |
| Las láminas, las fichas del Escribano y el plan del Jefe, también volver a leerlos | Las soluciones, estén donde estén |
| «No lo sé todavía» | Buscadores, foros, vídeos y cualquier programa que escriba o explique código por ti |
| Papel y lápiz | El Libro de Rust, aunque el juego lo enlace: es ayuda de fuera |
| Abrir un reto en el Playground **después** de contestarlo, si el juego lo ofrece | El Playground para probar un reto **antes** de contestarlo |
| Cambiar la dificultad y los ajustes, y apuntarlo | La página «Privacidad» |

**Cuando termines el prólogo,** el plano te preguntará si quieres compartir datos de uso.

1. Lee la pregunta una vez, como la leerías en cualquier otro juego.
2. Apunta en tus notas qué contestarías de verdad, y por qué.
3. Pulsa **Ahora no**, contestaras lo que contestaras: encenderlos a mitad de partida parte la sesión en dos y
   enreda las cuentas. En esta sesión no se envía nada en ningún caso.

**Cuando termines cada distrito,** para un minuto y contesta las preguntas de la parte 4 de la plantilla.

**Si te bloqueas:**

- Al minuto 3 de no saber seguir, apunta el bloqueo: dónde, desde cuándo y qué has probado.
- Después usa lo que el juego te dé: una pista, «No lo sé todavía», volver al plan.
- Si ni así puedes seguir, apúntalo como G1, sal de la caja y continúa por donde te deje.

**Si algo te enfada o te aburre,** apunta el minuto y si ahí lo habrías dejado. Es de lo más útil que puede salir.

**En el minuto 75, para,** aunque te falte una rueda para abrir la caja. Apunta en qué caja y en qué rueda estabas.
Deja la pestaña del juego abierta y sin tocar.

## Minutos 75-82: escribir código sin ayuda

Ahora sí, abre [`no-abrir/h1-enunciado.md`](no-abrir/h1-enunciado.md). Tiene un aviso arriba: baja hasta el enunciado y
sigue lo que dice. Se escribe en el Playground oficial, <https://play.rust-lang.org>.

Son 7 minutos con el cronómetro en marcha. Cuando suene, copia en tus notas lo que tengas y para. **No sigas bajando:**
la corrección es para después.

## Minutos 82-88: el cuestionario

Abre el [cuestionario final](cuestionario-final.md) y contéstalo por escrito: las diez frases, las cuatro preguntas
abiertas y las dos de los datos de uso. No vuelvas al juego hasta haber terminado: en Ajustes está lo que te
pregunta la última parte.

## Minutos 88-90: guardarlo todo

En la pestaña del juego:

1. Ve a **Ajustes** (desde la pausa, «Todos los ajustes») y entra en **Tus datos**.
2. Abajo del todo, en «Diario de sesión», pulsa **Exportar diario de sesión**. En la carpeta de descargas aparece
   `diario-revientacajas-ALIAS-AAAA-MM-DD.json`, con tu alias y la fecha.
3. Arriba, pulsa **Exportar progreso**. Aparece `revientacajas-ALIAS-AAAA-MM-DD.json`. Lo necesitas para seguir otro
   día: al cerrar la ventana privada, la partida se borra.
4. **Mira que los dos archivos están** y pásalos a `revientacajas-datos\sesiones\`.
5. Guarda tus notas en la misma carpeta. Ya puedes cerrar la ventana.

---

## Después de la sesión

Descansa antes. Lo que sigue se hace mejor ese mismo día, pero con la cabeza fresca.

### 1. Analiza el diario

Desde la raíz del repositorio, en PowerShell y con el nombre de tu archivo:

```powershell
cargo xtask diario analizar "$HOME\revientacajas-datos\sesiones\diario-revientacajas-ALIAS-AAAA-MM-DD.json"
```

El informe sale en la terminal y se guarda al lado, con el mismo nombre y terminado en `.md`. Lo que vas a usar:

| Apartado del informe | Qué dice |
|---|---|
| Qué mirar | Los retos que cruzan algún límite: muy difíciles, muy fáciles o muy lentos |
| Las señales del juego | Pistas, fichas leídas, respuestas al azar, «No lo sé todavía», primera compra... con lo que se espera de cada una |
| Parada a parada | El acierto a la primera de cada parada |
| Caja a caja | Qué cajas se abrieron, con cuántas pistas y con cuántas alarmas |
| Tropiezos, uno a uno | Cada fallo con su minuto. Ponlo al lado de tus notas: dice qué pasaba cuando apuntaste algo |

Los minutos se cuentan desde que empezó la partida. La fecha y la hora de la sesión van en hora universal (UTC), así
que no coinciden con la de tu reloj. Un apartado o una fila que no sale es algo que no llegó a pasar.

### 2. Vuelve a jugar

**En las 48 horas siguientes, si te apetece.** No te obligues: A11 mide justo eso. Abre el juego, entra en Ajustes,
Tus datos, **Importar progreso** y elige el archivo de la sesión. Aquí ya puedes usar una ventana normal. Juega lo que
quieras, exporta el diario al terminar y analízalo. La fecha del informe demuestra que has vuelto.

### 3. Corrige el código que escribiste

Con la sesión terminada, vuelve a [`no-abrir/h1-enunciado.md`](no-abrir/h1-enunciado.md) y baja hasta la corrección.

## Cómo se decide cada criterio

### Los tres que se deciden aquí

**A11. La sesión de H1.** Se cumple si se cumplen las cinco:

| Qué | Cómo se sabe | Sí o no |
|---|---|---|
| Terminas el prólogo y la primera caja de los Casilleros en los minutos de juego, sin ayuda de fuera | En «Caja a caja» están abiertas la taquilla, la cantina, el revisor, `J00` y el mostrador. En tus notas no hay ayuda de fuera | |
| Quieres volver, y vuelves | Contestaste que sí a «¿Volverías mañana?» y hay un segundo diario con fecha de las 48 horas siguientes | |
| Las láminas confusas no se publican igual | Cada lámina que apuntaste como confusa tiene su *issue* y se rediseña antes de publicar | |
| La nota del cuestionario llega a 68 | La cuenta de [cuestionario-final.md](cuestionario-final.md). Orienta: no decide sola | |
| No quedan defectos G1 ni G2 al publicar | Los *issues* de la sesión, cerrados | |

Las filas tercera y quinta no se saben el mismo día: A11 queda pendiente hasta que se arreglen.

**A16. Escribir, no solo reconocer.** Se cumple si los dos programas del minuto 75 compilan e imprimen lo que pedía
el enunciado, sin ayuda. La corrección dice qué tiene que cumplir cada uno.

**A18, solo su tercera parte.** Abre la página **Privacidad** del juego y ponla al lado de lo que escribiste.

- Se cumple si lo que escribiste coincide con ella: qué se comparte y cómo se apaga.
- Si te equivocaste en algo, o escribiste «no me acuerdo» en algo importante, no se cumple. Entonces se reescribe el
  texto de la pregunta, no tu respuesta.
- Orienta, pero no basta: A18 tiene más partes, que se comprueban por otro lado.

### Las demás medidas

No cierran H1 por sí solas. Dicen qué revisar.

| Medida | Dónde se mira | Lo que se espera | Si no sale |
|---|---|---|---|
| Acierto a la primera, por parada | «Parada a parada», quitando los retos ya vistos (abajo) | Entre 70 y 85 % | Un reto por debajo del 30 % o por encima del 95 % se revisa |
| Pistas | «Ruedas con alguna pista» | 50 % o menos | Revisar el plan del Jefe de esa parada |
| Tiempo por reto | «Qué mirar» | Nunca más de 3 veces lo normal en su tipo | Revisar lo largo que es y cómo está escrito |
| Fichas leídas después de fallar | «Fichas del Escribano leídas tras un fallo» | 80 % o más | Ficha más corta, con lo importante arriba |
| Respuestas al azar | «Sesiones en las que se prueba al azar» | Ninguna sesión | Más preguntas del porqué |
| «No lo sé todavía» | «Sesiones de antes del Puerto con «No lo sé todavía»» | Lo has usado | Que se vea más |
| Agobio por las alarmas | Tus notas, preguntas tras cada distrito | Menos de 3,5 | Revisar las alarmas |
| Llaves oxidadas | Tus notas | Ningún comentario malo. Puede que no salgan en una sola sesión | Revisar los textos del repaso |
| Primera compra en la tienda | «Compras en los primeros 90 minutos» | Antes de 90 minutos de juego | Abaratar lo primero |
| Bloqueos de interfaz | Tus notas | Ninguno | Es un G1 |

**Cómo se quitan los retos ya vistos.** El informe no sabe cuáles conocías. En «Parada a parada» sale algo como
«75 % de 20»: 15 aciertos a la primera de 20 ruedas. Imagina que ya conocías 4, y que solo una de ellas está en
«Tropiezos»: las otras 3 las acertaste.

- Ruedas que cuentan: 20 − 4 = 16.
- Aciertos que cuentan: 15 − 3 = 12.
- Resultado: 12 de 16, un 75 %.

Si ya conocías más de la mitad de los retos de una parada, su cifra no dice nada. Apúntalo así.

## El cierre

1. Pasa cada hallazgo de tus notas a un *issue* con la etiqueta `sesion-propia` y su gravedad, de G1 a G4. Los G1 se
   arreglan antes de la sesión siguiente. Los G1 y los G2, antes de publicar.
2. Escribe `docs/sesiones/informe-h1.md`, una página: fecha y versión, hasta dónde llegaste, la tabla de A11, A16 y
   A18, las medidas que no salieron, los cinco hallazgos más importantes y el momento que más te gustó.
3. El informe **no lleva** el diario, ni tu alias, ni los programas del minuto 75, ni nada de `no-abrir/`.
