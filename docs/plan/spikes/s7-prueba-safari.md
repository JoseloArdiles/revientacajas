# S7: la prueba de Safari (iPhone o Mac)

Lo que solo se puede medir en un Safari de verdad (tabla 6.13 y 6.5.7 del plan maestro):

1. Qué pasa con la partida **tras 7 días sin abrir la web**, con y sin
   `navigator.storage.persist()` concedido.
2. Que la web **añadida a la pantalla de inicio** la conserva.
3. De paso: que el **Opus en WebM** suena (o que Safari elige el AAC de respaldo), que el **AVIF de
   10 bits** se ve y que la web funciona **sin conexión** (el *service worker* necesita HTTPS).

El WebKit de Playwright para Windows no sirve para esto: no es Safari, no tiene audio ni AVIF y no
borra nada a los 7 días. Si no tienes iPhone ni Mac, apúntalo y la prueba queda pendiente: el aviso
de 6.5.7 se queda tal cual (es el plan B del *spike*).

**Cuánto lleva:** unos 15 minutos el día 0 y 10 minutos el día 8 o después. Entre medias, **usa
Safari con normalidad** (al menos 7 días en los que lo abras) y **no abras la web de la prueba**:
Safari cuenta días de uso del navegador, no días del calendario.

## Antes de empezar (una vez)

La prueba necesita HTTPS, así que va en una **URL de versión** de `workers.dev`, encendida solo
mientras la usas (regla 4 de «Las versiones internas antes del MVP», 6.11.5). Sigue los pasos de la
fase desplegada del informe (`informe.md`, apartado S7): sube una versión `desarrollo` con un alias
(por ejemplo `s7-safari`), enciende las URL de versión y copia la dirección completa del panel de
Cloudflare (*Workers & Pages > revientacajas > Deployments*, la versión con ese alias). Tiene esta
forma:

```text
https://s7-safari-<sufijo>-revientacajas.<cuenta>.workers.dev
```

Esa dirección **es el origen** de la prueba: el día 8 tienes que volver a la misma, con el mismo
sufijo. Apúntala fuera del repositorio (en tus notas, no en una *issue*: los alias tratan de que
nadie la adivine).

## Día 0 (hoy)

Haz las tres variantes. Cada una es un «sitio» distinto para Safari, así que se guardan por separado.

### A. Safari sin persistencia

1. Abre en Safari `https://<la-dirección>/dev/despliegue`.
2. Pulsa **Guardar una partida de prueba**. Debajo pone «guardada el …, id …» en IndexedDB y en
   localStorage.
3. **No** pulses «Pedir almacenamiento persistente».
4. Haz una captura del bloque **Resumen para copiar** (o selecciónalo y pégalo en tus notas).

### B. Safari con persistencia

Safari guarda por origen, y A y B tienen que ser orígenes distintos. Usa **otra URL de versión**:
sube una segunda versión con otro alias (por ejemplo `s7-persist`) y abre su `/dev/despliegue`.

1. Pulsa **Guardar una partida de prueba**.
2. Pulsa **Pedir almacenamiento persistente**. Apunta lo que dice «persist() respondió …» (`true` o
   `false`) y si Safari te enseña algún aviso.
3. Captura el resumen.

### C. Añadida a la pantalla de inicio (solo iPhone o iPad)

1. En Safari, con `https://<la-dirección-de-A>/dev/despliegue` abierta, pulsa **Compartir > Añadir a
   pantalla de inicio**. El icono es el de la app de escritorio; el nombre, «Prueba S7».
2. Ábrela desde el icono. Arriba del resumen tiene que decir «Abierta desde la pantalla de inicio:
   sí». Las web apps de la pantalla de inicio tienen **su propio almacenamiento**: la partida de A no
   aparece aquí (eso es lo esperado; apúntalo si no es así).
3. Pulsa **Guardar una partida de prueba** dentro de la web app y captura el resumen.

### D. De paso (cualquiera de las anteriores)

- **Audio:** pulsa **Reproducir el tic del dial**. Apunta qué ha elegido («Opus en WebM» o «AAC en
  MP4») y si se oye un clic corto. «sonó entero» quiere decir que el navegador lo reprodujo hasta el
  final.
- **AVIF de 10 bits:** el estado dice «se ve (1600 × 1000)» y la imagen de la caja de noche se ve sin
  bandas en el degradado del cielo. Si dice «no se pudo descodificar», apúntalo con la versión de
  iOS o macOS.
- **Sin conexión:** recarga una vez (para que el *service worker* controle la página; el resumen dice
  «controla esta página»). Activa el modo avión, recarga, y abre `https://<la-dirección>/` y
  `https://<la-dirección>/ajustes/aspecto`. Las dos tienen que salir. Quita el modo avión.

Cuando termines, **apaga las URL de versión** (acción `apagar`; pasos en el informe). Mientras están
apagadas, la partida sigue guardada en tu Safari: lo que se prueba es lo que hace Safari, no el
servidor.

## Día 8 o después (tras 7 días de uso de Safari sin abrir la prueba)

1. Vuelve a **encender** las URL de versión (acción `encender`).
2. En Safari, abre otra vez **la misma dirección** de A, después la de B, y por último la web app de
   la pantalla de inicio (C). Ve directamente a `/dev/despliegue`: no abras la portada antes (podría
   contar como visita «nueva» y no aporta nada).
3. En cada una, **antes de pulsar nada**, captura el resumen. Lo que importa:
   - «Partida de prueba en IndexedDB» y «en localStorage»: ¿sigue «guardada el …» con el mismo id, o
     dice «no hay partida de prueba»?
   - «Service worker»: ¿sigue registrado o dice «sin registrar»?
   - «Almacenamiento persistente»: ¿sigue en «sí» en B?
4. **Apaga** las URL de versión.

## Qué apuntar en el informe

Una fila por variante:

| Variante | Dispositivo y versión | `persist()` | Día 0 | Día 8: IndexedDB | Día 8: localStorage | Día 8: *service worker* |
|---|---|---|---|---|---|---|
| A. Safari sin persistencia | | No pedido | | | | |
| B. Safari con persistencia | | `true`/`false` | | | | |
| C. Pantalla de inicio | | No pedido | | | | |

Y el audio elegido, si sonó, si el AVIF se vio y si funcionó sin conexión.

**Cómo se lee:** si A pierde la partida, se confirma lo que dice 6.5.7 y el aviso se queda. Si B la
conserva, `persist()` sirve en Safari y el juego debería pedirlo (P03 y Ajustes). Si C la conserva,
el consejo «añade el juego a tu pantalla de inicio» se queda como está. Si C la pierde, hay que
cambiar el aviso de 6.5.7 y apoyarse solo en exportar.

## Al terminar del todo

Las URL de versión, **apagadas** (comprueba que la dirección ya no abre la web). En el iPhone, borra
el icono «Prueba S7» y, si quieres, los datos de esos sitios (*Ajustes > Apps > Safari > Avanzado >
Datos de sitios web*).
