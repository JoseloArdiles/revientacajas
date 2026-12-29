# Tus sesiones de prueba

Aquí está lo que hace falta para probar el juego jugando como lo que eres: alguien que aprende Rust desde cero.
Se usa en las sesiones de H1 y de H2 (plan maestro, 7.6.8). En ellas se prueba el juego, no a ti.

## La regla

**La carpeta [`no-abrir/`](no-abrir) no se abre hasta el momento que dice esta tabla.** Lo que hay dentro mide lo
que el juego enseña, y solo sirve la primera vez que lo lees. Verlo antes, aunque sea un trozo, lo gasta.

| Archivo de `no-abrir/` | Qué tipo de documento es | Cuándo se abre |
|---|---|---|
| `h1-enunciado.md` | Un enunciado para escribir código y, al final, su corrección | En el **minuto 75 de la sesión de H1**. La corrección, cuando la sesión haya terminado |
| `h2-pre-test.md` | Una prueba de 20 preguntas | El **primer día de H2**, antes de leer o jugar nada de la parada 3 |
| `h2-post-test.md` | Otra prueba de 20 preguntas | En la **última sesión de H2**, en el minuto 70 |
| `h2-respuestas.md` | Las respuestas de las dos pruebas y cómo se calcula el resultado | Cuando estén hechas **las dos** pruebas. Nunca entre una y otra |

Cada archivo empieza con un aviso y muchas líneas en blanco. Si abres uno sin querer, ciérralo ahí: no has
visto nada.

**Para no verlo sin querer:**

- El buscador del editor enseña trozos de los archivos. En VS Code, añade `docs/sesiones/no-abrir` a los
  archivos que se excluyen de la búsqueda (*Search: Exclude*).
- Los cambios de Git también los enseñan: `git diff`, `git show` y la pestaña de archivos de una PR. El *commit*
  que trae esta carpeta no lo revises tú.

**Si ves algo antes de tiempo,** apunta en tus notas qué has visto. En las pruebas, esa pregunta se quita de las
dos y el resultado se calcula con las que quedan. Si fue el enunciado de H1, hay que preparar otro.

## Lo que sí se puede leer ya

| Archivo | Para qué sirve | Cuándo se usa |
|---|---|---|
| [`guion-h1.md`](guion-h1.md) | La sesión de H1, minuto a minuto, y cómo se decide después | Léelo el día antes. Tenlo delante durante la sesión |
| [`guion-h2.md`](guion-h2.md) | Las sesiones de H2: la prueba del primer día, las partidas y el cierre | Léelo antes de empezar H2 |
| [`plantilla-de-notas.md`](plantilla-de-notas.md) | La tabla donde apuntas lo que pasa mientras juegas | Haz una copia para cada sesión |
| [`cuestionario-final.md`](cuestionario-final.md) | Diez frases, unas preguntas abiertas y cómo se calcula la nota | Al acabar la sesión de H1 y la última de H2 |

## Dónde se guarda lo que salga

Tus notas y el diario de sesión son tuyos y **no entran en el repositorio**. Guárdalos en tu carpeta personal,
por ejemplo en `revientacajas-datos\sesiones\`. Para crearla, en PowerShell:

```powershell
mkdir "$HOME\revientacajas-datos\sesiones"
```

En el repositorio solo entra el informe de cada sesión, escrito por ti al final: `docs/sesiones/informe-h1.md` y
`docs/sesiones/informe-h2.md`. El informe no lleva el diario entero, ni el nombre de tu partida, ni nada de lo
que hay en `no-abrir/`.
