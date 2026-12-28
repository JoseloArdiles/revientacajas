# Cómo escribir tu primer reto

Esta guía es el peldaño 1: escribir **un** reto «¿Compila?» o «¿Qué imprime?» de principio a fin,
validarlo y verificarlo con el `rustc` de verdad. Lo que manda es el plan maestro (6.6 a 6.8);
aquí está lo justo para empezar.

## Tu reto ya tiene sitio

- **Identificador reservado:** `R05.90`. Nadie más lo usa.
- **Distrito:** El Puerto, parada 5. Los conceptos de este capítulo van de `C05.1` a `C05.9`:
  pila y montículo, `String` frente a `"..."`, las tres reglas de la propiedad, mover al asignar,
  mover al pasar a una función, tipos `Copy`, `.clone()`, liberación al final del ámbito y
  devolver la propiedad (la lista completa está en `docs/plan/secciones/pedagogia-temario.md`).
- **Archivo:** `contenido/distritos/05-el-puerto/retos/R05.90-un-nombre-sin-tildes.toml`. El nombre
  empieza por el identificador, sigue un guion y un nombre corto en minúsculas, sin tildes ni eñes.

Si prefieres no partir de cero, hay una orden que crea el archivo con todos los campos puestos y el
siguiente identificador libre; solo quedan por rellenar los `...`:

```powershell
cargo xtask reto nuevo --tipo compila --distrito 05-el-puerto --concepto C05.4 --id R05.90
```

Y otra que dice qué hace falta escribir: los conceptos con pocos retos, los malentendidos que ninguna
opción ataca y los errores de `rustc` que aún no tienen ficha del Escribano.

```powershell
cargo xtask cobertura
```

Antes de empezar, en VS Code instala la extensión **Even Better TOML**. La primera línea de cada
reto, `#:schema ../../../esquema/reto.schema.json`, le dice qué esquema usar. Con ella, al escribir
te propone los campos y subraya los que están mal escritos. Si cambias algo de los tipos en
`xtask/src/contenido/fuente.rs`, vuelve a generar el esquema con `cargo xtask esquema`.

## Paso a paso

### 1. La idea, antes que el código

Elige **un** concepto del distrito y **una** idea equivocada que tenga cualquiera al empezar
(«mover un `String` lo copia», «imprimir gasta el valor»...). El reto existe para que esa idea
salga a la luz. Mira cómo lo hacen `R05.53` («¿Compila?») y `R05.55` («¿Qué imprime?»), pero no los
copies: el tuyo tiene que preguntar otra cosa.

### 2. El programa

Escribe un programa completo, con su `fn main()`, de **15 líneas como mucho** (capítulos 3 a 7).
Reglas que comprueba la validación:

- Nombres de variables sin tildes ni eñes (`botin`, `anadir`). Los textos entre comillas sí las
  llevan.
- Sin tabuladores: cuatro espacios.
- Como mucho 72 columnas por línea; a partir de 60 te avisa, porque en la ventanilla del juego
  caben 60.
- El formato de `rustfmt`. Si tienes dudas, pásalo por `rustfmt --edition 2024 --config max_width=72`.

### 3. La cabecera

Copia esta forma y rellena cada campo. La primera línea se queda tal cual; los demás comentarios
`#` puedes borrarlos:

```toml
#:schema ../../../esquema/reto.schema.json
id = "R05.90"
tipo = "compila"                 # o "predecir_salida" para «¿Qué imprime?»
titulo = "..."                   # de 3 a 48 caracteres, sin punto final
nivel = "N2"                     # N1 reconocer, N2 aplicar, N3 analizar
conceptos = ["C05.4"]            # de 1 a 3; el primero es el principal
estado = "borrador"              # pasa a "revisado" cuando alguien lo haya jugado
enunciado = "¿Compila este programa?"   # termina en «?» o en «:»
codigo = '''
fn main() {
    // aquí tu programa
}
'''
libro = "4.1"                    # sección del Libro
explicacion = """
El porqué, en dos o tres frases. Se enseña siempre, aciertes o falles.
"""
pistas = [
    { herramienta = "estetoscopio", texto = "Qué concepto está en juego y una pregunta guía." },
    { herramienta = "rayos_x", texto = "Dónde mirar.", lineas = [3, 4] },
    { herramienta = "chuleta", texto = "Un ejemplo parecido, no igual, ya resuelto." },
]
```

Las tres pistas van **siempre** en ese orden y **nunca** dan la respuesta: la validación busca la
respuesta dentro del estetoscopio y de los rayos X y falla si la encuentra.

**Si el programa tiene más archivos** (de la parada 9 en adelante), cada uno va aparte, después de las pistas. `codigo` es
siempre `src/main.rs`, y el error que declares tiene que salir ahí:

```toml
[[archivo]]
ruta = "src/tienda.rs"           # `src/<nombre>.rs`, sin subcarpetas: se compila junto a `src/main.rs`
contenido = '''
pub fn precio() -> u32 {
    40
}
'''
```

Con `ruta = "Cargo.toml"` el archivo solo se enseña, porque aquí se compila sin Cargo. Sirve para preguntar por el paquete o por
las dependencias, con un `main` corto en `codigo`. Un programa que use `rand` nunca compila aquí: solo puede enseñar
su error.

### 4. Lo que dirá `rustc`: `[verificacion]`

Es la afirmación central del reto. Escribe lo que **crees** que pasará; si te equivocas, la
verificación te dirá exactamente qué dice `rustc`.

Si no compila:

```toml
[verificacion]
resultado = "no_compila"
errores = [{ codigo = "E0382", linea = 4 }]   # el código y la línea de la marca ^^^ principal
```

Si compila:

```toml
[verificacion]
resultado = "compila"
salida = '''
lo que imprime, línea a línea
'''
```

Los errores se declaran **exactos**: ni falta ni sobra ninguno. Los avisos también: si `rustc` da
un aviso (`unused_variables`, por ejemplo), o arreglas el código o lo declaras con
`avisos = ["unused_variables"]` y lo explicas.

**Si el programa se prueba con `cargo test`** (La Maqueta), no se ejecuta: se pasan sus `#[test]`. Entonces `salida`
es la lista de pruebas, por orden alfabético, como la da `cargo test`:

```toml
[verificacion]
resultado = "compila"          # aunque alguna prueba falle
pruebas = "lista"              # o "detalle": también lo que dice cada una que falla
salida = '''
test tests::con_nueve_giros_aguanta ... ok
test tests::la_rueda_se_rompe - should panic ... FAILED
'''
```

Escribe lo que crees que saldrá y pasa `--verificar`: si no es eso, su mensaje trae lo que sale. El código va sin `fn
main` y en pantalla se llama `src/lib.rs`. Con `se_ve = true`, esa lista se enseña con la pregunta (en opción múltiple,
señalar y arreglar). Para una prueba de fuera, `ruta = "tests/robo.rs"` y la biblioteca en un `[[archivo]]`. Si quien
juega completa o monta la prueba, pon `etiquetas = ["prueba-propia"]`: cuenta para una insignia. En un `plan.md`, el
bloque es ` ```rust pruebas `, seguido de otro ` ```text ` con lo que dice.

### 5. La tabla del tipo

Para «¿Compila?» (`tipo = "compila"`) van siempre los dos lados, compile o no: 3 o 4 motivos en
lenguaje llano, lo que se ofrece a quien contesta «No compila», y 2 o 3 salidas, lo que se ofrece a
quien contesta «Compila». Si faltara un lado, el hueco delataría la respuesta. Aquí, con un programa
que no compila:

```toml
[compila]

[[compila.motivos]]
texto = "El motivo bueno, en llano"
correcto = true

[[compila.motivos]]
texto = "Un motivo que tienta"
malentendido = "nombre-del-malentendido"      # minúsculas y guiones
feedback = "Empieza reconociendo la lógica («Tiene sentido: ...») y termina con la regla."

[[compila.salidas]]
salida = '''
lo que imprimiría si compilara
'''
malentendido = "otro-malentendido"
feedback = "..."
```

Si compila, al revés: una de las salidas lleva `correcta = true` y es la real, y ninguno de los
motivos es `correcto`: todos llevan su `malentendido` y su `feedback`. Si un programa imprime algo y
después se detiene con un error, su salida lleva además `panico = true`; vale también para las
salidas de «¿Qué imprime?».

El enunciado acaba en «¿Compila este programa?», sin «Si no compila, ¿por qué?»: escrito solo en los que no compilan, delata la
respuesta, y la mesa ya pide el porqué o la salida.

**Cada malentendido tiene que existir** en `contenido/malentendidos.toml`. Busca primero si ya está el
que necesitas: lo normal es que varios retos compartan el mismo. Si no está, añádelo al final:

```toml
[[malentendido]]
id = "mover-borra-datos"                 # minúsculas y guiones, sin tildes
concepto = "C05.4"                       # la llave a la que afecta
descripcion = "Cree que mover un `String` borra o copia las letras de la consigna."
cuaderno = "Mover solo cambia quién tiene la llave: las letras no se tocan."
```

`descripcion` es para quien hace retos y empieza por «Cree que» o «Supone que». `cuaderno` es lo que
lee quien juega: dice lo que pasa de verdad, sin reñir. Los conceptos y las secciones del Libro
también tienen su lista, en `contenido/conceptos.toml` y `contenido/libro.toml`; los de El Puerto ya
están.

Para «¿Qué imprime?» (`tipo = "predecir_salida"`): en N1 se elige entre candidatas y en N2 y N3
se escribe. En modo `elegir` van 2 o 3 candidatas equivocadas y, como es un reto de elegir,
también la pregunta del porqué:

```toml
[predecir_salida]
modo = "elegir"

[[predecir_salida.candidatas]]
salida = '''
una salida equivocada
'''
malentendido = "..."
feedback = "..."

[porque]
razones = [
    { texto = "La razón buena, en una frase", correcta = true },
    { texto = "Una razón que delata un malentendido", malentendido = "..." },
    { texto = "Otra", malentendido = "..." },
]
```

En modo `escribir` no hay candidatas ni `[porque]`; puedes añadir `[[predecir_salida.conocidas]]`
con salidas equivocadas típicas y su `feedback`. Si el programa entra en pánico, quien juega elige también
con qué mensaje: añade 2 o 3 equivocados en `[[predecir_salida.mensajes]]`, con `texto`, `malentendido` y
`feedback`. El bueno sale de `verificacion.panico`.

Para «rellenar el hueco» (`tipo = "hueco"`), las respuestas se comparan por fichas y no letra a
letra: `n*3` y `n * 3` son la misma, y basta con listar una. En modo `fichas`, `--verificar` prueba
todas las combinaciones, así que si una ficha que no está entre las aceptadas también funciona, te lo
dice.

Para «leer la ficha» (`tipo = "leer_ficha"`) solo se dice qué se pregunta: las opciones salen del
mensaje real de `rustc`.

Si en una explicación o en una pista aparece una palabra del oficio (mover, préstamo, ámbito...),
puedes enlazarla con el glosario: `[[mover]]` o, si la frase pide otra forma, `[[mover|se movió]]`.
El término tiene que estar en `contenido/glosario.toml`.

### 6. Validar y verificar

Desde la raíz del repositorio, en PowerShell:

```powershell
cargo xtask contenido
```

Es la comprobación rápida, sin `rustc`, en menos de 2 segundos: campos, longitudes, código, pistas,
palabras prohibidas y que exista todo lo que cita el reto. Saldrán también avisos de lo que falta por
hacer en los distritos (cajas, plan del Jefe, guiones): no son de tu reto. Cuando no dé errores:

```powershell
cargo xtask contenido --verificar
```

Para mirar solo tu reto, que es mucho más rápido:

```powershell
cargo xtask reto probar R05.90
```

Esta orden no guarda nada: enseña qué hace el programa y qué no cuadra. `--verificar`, en cambio,
compila tu programa con el `rustc` 1.100.0 del proyecto, lo ejecuta en el taller y tres veces en
tu terminal, y comprueba cada cosa que afirma el reto. Al final guarda lo que dijo `rustc` en
`contenido/instantaneas/05-el-puerto/R05.90.snap`. La primera vez es nueva, así que la orden
termina pidiéndote que la revises:

```powershell
cargo insta review
```

Te enseña la instantánea y la aceptas con `a`. Si no tienes la herramienta, se instala una vez con
`cargo install cargo-insta --version 1.49.0 --locked`. También puedes aceptarlas todas de golpe con
`cargo xtask contenido --verificar --aceptar`. La instantánea se sube al repositorio junto con el
reto.

## Cómo leer los errores

Cada línea dice **qué tan grave es**, **el archivo**, **el campo** y **qué hacer**:

```text
error: contenido/distritos/05-el-puerto/retos/R05.90-...toml: [verificacion]: rustc da E0382 en la línea 4, pero declaras la línea 5 (la línea es la de la marca ^^^ principal)
```

- **`error`** impide seguir; **`aviso`** es una nota que conviene mirar, pero no bloquea.
- Los errores de **lectura** dicen la línea del TOML: «línea 12 («explicasion = ...»): el campo
  «explicasion» no existe aquí. ¿Querías decir «explicacion»?». Casi siempre es una letra.
- Los errores de **validación** dicen el campo: «`[[pistas]] 2 (rayos_x)`: la línea 9 no existe: el
  código tiene 5 líneas».
- Los errores de **verificación** comparan lo que declaras con lo que pasa de verdad: «la salida
  real es «ron añejo⏎ron», pero declaras ...». El símbolo ⏎ separa las líneas de la salida.
  Aquí manda `rustc`: corrige el TOML, no discutas con él.
- Si una palabra no se usa en el juego (por ejemplo «informe» o «golpe» para un grupo de retos),
  el mensaje te da la que sí se usa. La lista está en `contenido/terminos-prohibidos.toml`.

Para ver cómo son estos mensajes sin romper nada, hay tres retos mal etiquetados a propósito:

```powershell
cargo xtask contenido --verificar --raiz xtask/tests/mal-etiquetados --sin-instantaneas
```

## Cuando esté listo

1. `cargo xtask contenido --verificar` termina con «0 errores». Los retos que no han cambiado no se
   vuelven a compilar: la orden recuerda el resultado en `target/contenido-cache`.
2. Juégalo tú mismo en voz alta: ¿se entiende la pregunta? ¿Tienta cada opción equivocada? Se puede
   hacer en la terminal, sin abrir el juego, con `cargo xtask reto jugar R05.90`.
3. Deja `estado = "borrador"` hasta que lo haya jugado otra persona; entonces, `revisado`.

## Los textos de «Lectura fácil»

Con ese ajuste puesto, donde hay una versión fácil de un texto sale esa. En un reto son dos campos, y puede llevar uno
solo:

```toml
enunciado = "Tres líneas nombran `saldo` después de crearlo, pero solo una lo cambia:"
enunciado_facil = "Las líneas 3, 4 y 5 nombran `saldo`. Solo una lo cambia:"

explicacion_facil = """
Una variable cambia cuando está **a la izquierda** del signo `=`.
En la línea 4, `saldo` recibe un valor nuevo: 30.
"""
```

En un `plan.md`, un bloque `:::facil` … `:::` sustituye a los párrafos de su `:::pantalla`. Los diálogos, el código, las
láminas y las preguntas se quedan. Si la página tiene un párrafo antes del código y otro después, pon un `:::facil` junto a
cada uno: sale donde lo pongas.

- Frases de **20 palabras como mucho**, con una idea en cada una: quién, qué hace y a qué. En presente y en voz activa.
- Los números, en cifras. Sin porcentajes («3 de 4»), sin paréntesis de más de 4 palabras y sin dobles negaciones.
- Cada metáfora, con lo que quiere decir: «El casillero es la variable», «El Escribano (el compilador)».
- No quites nada que haga falta para contestar ni regales la respuesta. En el enunciado tiene que estar todo el `código` del
  normal.
- Si el texto normal ya es así, no lo repitas: déjalo sin versión fácil. Los encargos y los montajes no la llevan.

La validación mide las frases, los paréntesis y los porcentajes, y busca las palabras prohibidas; lo demás lo miras tú. En el
código fuente, una frase por línea: se ve enseguida cuál es larga. Ajustes cuenta solo en cuántas paradas hay textos fáciles.

No pesan en su distrito: van en un archivo aparte, que solo se descarga con ese ajuste puesto.

Las narraciones de los guiones y las fichas de `errores-rustc.toml` no tienen versión fácil: se escriben así para todo el
mundo. Si una frase pasa de 20 palabras, la validación avisa.

## Escribir una escena

Las escenas cuentan la historia entre caja y caja: la llegada, el giro, las secretas... Cada una es un
archivo de `contenido/distritos/<distrito>/escenas/`, y su nombre es su identificador: `llegada.md`. Va en
minúsculas, con `_` y sin tildes, y no se repite en todo el juego.

```text
+++
titulo = "Llegas tarde"
cuando = "al_llegar"
+++

:::dialogo jefe serio
«Llegas tarde. El tren de la noche nunca llega tarde, así que la culpa es tuya.»
:::

:::eleccion
- prudente: Perdón por la hora.
- chulesco: El tren tampoco es puntual.
- curioso: ¿Y esa taquilla?
:::

:::dialogo jefe si=chulesco
«Con esa boca llegarás lejos. O a comisaría.»
:::

:::acotacion
El Jefe abre la consigna sin mirar el número.
:::

:::detalle 1
Ni siquiera ha mirado el número: se lo sabe de memoria.
:::
```

- **`cuando`** es `"al_llegar"`, `"al_terminar"`, `"secreta"`, `"giro"`, `"epilogo"`, o depende de una caja
  del distrito, con el `id` que tiene en `distrito.toml`: `{ antes_de = "consigna" }`, `{ tras = "J05" }` o
  `{ secreta = "consigna" }`, que se puede encontrar cuando se abre esa caja.
  Hay un solo `giro` y un solo `epilogo`.
- **`:::dialogo`** dice quién habla (`jefe`, `reme`, `tuerto`, `palanca`, `montero` o `escribano`) y, si
  quieres, con qué cara: `neutral`, `contento`, `preocupado`, `sorprendido`, `pensativo` o `serio`. Solo el
  Escribano habla de usted.
- **`:::eleccion`** es lo que contesta quien juega: una línea por tono, siempre los tres. Después, un
  `:::dialogo` con `si=chulesco` solo sale si se ha elegido ese tono. El tono no cambia ninguna regla.
- **`:::acotacion`** es lo que pasa mientras nadie habla, y **`:::detalle 1`**, lo que se ve al «Mirar de
  cerca» una de las 6 pistas del giro. También se puede poner en un `plan.md`. Cada pista sale una vez en
  todo el juego.
- **`:::pregunta R14.1`** va sola en su línea, sin cierre, y pregunta un reto como los del plan del Jefe: N1,
  del mismo distrito y de los que se responden en la web. No da botín, y aunque no encaje se sigue.

Cada escena sale sola una vez, cuando toca, y se puede volver a ver desde el Cuaderno. Las secretas no salen
solas: en la ficha del distrito hay un botón pequeño con su título, hasta que se ven. Ninguna impide abrir una caja, así que no cuentes en ellas nada que haga falta
para jugar.

Frases cortas: a partir de 40 palabras por bocadillo, avisa. Todo lo comprueba `cargo xtask contenido`.
