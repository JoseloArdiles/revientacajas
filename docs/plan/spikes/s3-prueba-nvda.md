# S3: prueba manual de la lámina con NVDA

Esta guía es para la parte del criterio de S3 que no se puede automatizar: **«NVDA lee la
narración de cada paso»**. Las pruebas de Playwright ya comprueban que el texto está en la región
de anuncios (`aria-live`) y en el árbol de accesibilidad. Lo que falta es oír qué dice de verdad un
lector de pantalla. Calcula unos 30 minutos.

## 1. Instalar NVDA

NVDA es gratuito y de código abierto.

1. Entra en <https://www.nvaccess.org/download/> y descarga la última versión estable. La página
   pide un donativo, pero no es obligatorio: puedes poner 0 o pulsar «Skip donation this time».
2. Abre el instalador. Te deja elegir entre **instalar** NVDA o **ejecutarlo temporalmente** sin
   instalar nada. Para esta prueba basta con ejecutarlo temporalmente.
3. NVDA empieza a hablar en cuanto se abre. Si no habla en español: menú de NVDA (`Insert` + `N`) →
   Preferencias → Opciones → General → Idioma, «Español», y en Voz elige una voz en español
   («Windows OneCore», por ejemplo «Microsoft Helena» o «Laura»).
4. Teclas que vas a usar (la tecla NVDA es `Insert`, o `Bloq Mayús` si lo eliges al empezar):
   - `Control`: calla a NVDA en ese momento.
   - `NVDA` + `Q`: cierra NVDA.
   - `NVDA` + `Espacio`: cambia entre el modo exploración (leer la página con las flechas) y el
     modo foco (las teclas van a la página).
   - `G`, en modo exploración: salta al siguiente gráfico (el dibujo de la lámina).
   - `NVDA` + `F7`: lista de enlaces, encabezados y botones.

Para dejar de usarlo: `NVDA` + `Q` y «Aceptar».

## 2. Abrir la lámina

En PowerShell, desde la carpeta del repositorio:

```powershell
cargo xtask wasm --desarrollo
cd app
npm run dev
```

Abre en el navegador (Chrome, Edge o Firefox) <http://localhost:5173/dev/lamina>. Arriba hay tres
listas:

- **Guion:** `G05-mover-string` (mover un `String`, E0382) o `G06-dos-pases-de-obra` (dos `&mut`,
  E0499).
- **Movimiento:** Completas, Reducidas o Mínimas.
- **Modo de color:** Noche o Día.

## 3. Qué tiene que oírse

Lleva el foco al botón **Paso adelante** con `Tab` (NVDA dice «Paso adelante, botón») y púlsalo
con `Espacio` o `Intro`. Después de cada pulsación, NVDA tiene que leer la narración del paso
nuevo, sin que tengas que mover el foco. Primero dice dónde estás y luego lo que pasa.

### G05-mover-string (5 pasos)

Al abrir la página no dice nada de la narración: el paso 1 ya está escrito antes de que llegues.
Si quieres oírlo, vuelve a él con `Inicio` o con «Al principio».

| Paso | Lo que tiene que decir (más o menos con estas palabras) |
|---|---|
| 1 | «Paso 1 de 5. Línea 1: El Escribano empieza a leer por main y pone su bandeja en el mostrador.» |
| 2 | «Paso 2 de 5. Línea 2: botin es dueño de un String. Las letras van a la taquilla 08; en la bandeja solo queda la llave.» |
| 3 | «Paso 3 de 5. Línea 3: La llave pasa a maleta. Las letras no se mueven ni se copian: solo cambia quién manda.» |
| 4 | «Paso 4 de 5. Línea 4: maleta mira la taquilla: tiene la llave.» |
| 5 | «Paso 5 de 5. Línea 5: botin quiere mirar, pero su gancho está vacío. El Escribano lo para: artículo E0382.» |

### G06-dos-pases-de-obra (7 pasos)

| Paso | Lo que tiene que decir |
|---|---|
| 1 | «Paso 1 de 7. Línea 1: El Escribano empieza a leer por main.» |
| 2 | «Paso 2 de 7. Línea 2: plano es dueña de la taquilla 08, con planta baja. Su casillero tiene la tapa abierta: es mut.» |
| 3 | «Paso 3 de 7. Línea 3: pase_a recibe un pase de obra sobre plano. Su cinta empieza aquí. ¿Hasta dónde llega?» |
| 4 | «Paso 4 de 7. Línea 4: pase_b pide otro pase de obra, pero el de pase_a sigue vivo: se usa en la línea 5. Solo puede haber uno. Artículo E0499.» |
| 5 | «Paso 5 de 7, lo que vendría después. Línea 5: Aquí se usaría pase_a por última vez...» |
| 6 | «Paso 6 de 7, lo que vendría después. Línea 6: Después escribiría pase_b, ya sin nadie más con pase de obra.» |
| 7 | «Paso 7 de 7, lo que vendría después. Línea 7: Y al final plano miraría su taquilla, cuando ya no quedara ningún pase vivo.» |

### Otras cosas que comprobar

1. **Teclado.** Con el foco en cualquier botón de la manivela, `→` avanza, `←` retrocede, `Inicio`
   va al paso 1 y `Fin` al último. Cada cambio se tiene que leer igual que con el botón.
2. **Bordes.** En el paso 1, pulsa «Paso atrás»: tiene que decir «Ya estás en el primer paso.». En
   el último, «Paso adelante» dice «Ya estás en el último paso.».
3. **El dibujo.** En modo exploración (`NVDA` + `Espacio` hasta oír «exploración»), pulsa `G`. Tiene
   que leer el gráfico con su descripción completa: «Lámina: Mover un String. Paso 3, línea 3.
   Línea 3: La llave de la taquilla 08 pasa de botin a maleta. botin ya no se puede usar.».
4. **La línea actual.** En modo exploración, ve a la lista del código (`L` salta a la siguiente
   lista) y recórrela con `↓`. En la línea del paso tiene que decir algo como «paso actual».
   En el paso del error, las líneas relacionadas dicen «línea relacionada con el error».
5. **Pulsar rápido.** Pulsa «Paso adelante» tres veces seguidas muy deprisa. Lo normal es que NVDA
   solo lea el último paso (o corte el anterior para leer el nuevo); no debería leer tres
   narraciones enteras seguidas.
6. **Movimiento.** Cambia «Movimiento» a Mínimas y repite unos pasos: lo que se oye no cambia.

## 4. Qué anotar

Apunta el navegador y su versión, la versión de NVDA y la voz. Después, una fila por paso:

| Guion | Paso | ¿Lo leyó solo, sin mover el foco? | ¿Entero? | ¿Algo de más, repetido o mal pronunciado? | Notas |
|---|---|---|---|---|---|
| G05 | 1 | | | | |
| G05 | 2 | | | | |
| ... | | | | | |

Y, aparte:

- si lee «Paso adelante, botón» **antes** o **después** de la narración, y si eso molesta;
- cómo pronuncia `pase_a`, `E0382`, `08` y «String» (por ejemplo, si deletrea o lee «guion bajo»);
- si el gráfico (`G`) se lee entero o se corta;
- cualquier cosa que te haya hecho dudar de en qué paso estabas.

Con eso se completa la fila «NVDA lee la narración de cada paso» del informe de S3
([`informe.md`](informe.md)).
