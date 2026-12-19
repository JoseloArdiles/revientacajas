# S6: cómo revisar la caja y su apertura en tu pantalla

El criterio de S6 que solo puedes comprobar tú es **«aprueba el aspecto en pantalla, noche y día»**
(tabla 6.13 del plan maestro). Las pruebas automáticas ya miden los pesos, el tiempo de
descodificación, que no se salten fotogramas y la accesibilidad; lo que no pueden decir es si la caja
se ve bien en tu monitor, si el dial SVG casa con el render y si la apertura te convence. Son unos
10 minutos.

## Preparación

Desde la raíz del repositorio, en PowerShell:

```powershell
cargo xtask wasm --desarrollo
cd app
npm ci
npx vite build --mode pruebas
npx vite preview --port 4174
```

Abre <http://localhost:4174/dev/apertura> en Chrome o Edge (y, si quieres, en Firefox). Como en
S8, se usa la compilación de pruebas: `/dev/apertura` no existe en la de publicación.

Las letras de la placa y de los números del dial son Georgia, no Besley: la fuente llega con S11 a
`arte/fuentes/` y el guion de Blender la cogerá sola. Juzga la luz, el color y el movimiento.

## 1. Noche

1. En el conmutador de arriba, elige **Noche**. «Escala» en **2x** si tu pantalla es densa (portátil
   con escala de Windows al 150 % o más); si no, déjala como está.
2. **La caja cerrada.** Mira:
   - El esmalte verde botella bajo la farola: ¿se lee verde, no oliva? ¿Te parece que el render
     pertenece a la interfaz o que parece un recorte pegado encima?
   - **El dial SVG** encima del render: tiene que parecer de la misma pieza. Marca la casilla
     **«Ver el fotograma 01 (dial 3D) en lugar del dial SVG»** y desmárcala varias veces: lo que
     cambia es el dial de dibujo por el de Blender. Debe caer en el mismo sitio, con el cero arriba y
     los números en el mismo sentido. El latón del SVG lleva un tinte ámbar de noche para parecerse al
     latón bajo el sodio: dime si lo ves más amarillo, más oscuro o bien.
3. **La apertura.** Pulsa **Girar la manivela**. La puerta gira 105° en 0,8 s con la curva mecánica
   (arranca despacio y frena en seco) y sale la luz de sodio de dentro. Repite con **Volver a
   cerrar**. Fíjate en:
   - Que no dé tirones (el panel de la derecha dice cuántos fotogramas se han saltado: debería ser 0).
   - Que la luz sea un único fundido hacia más cálido, sin parpadeo.
   - Que, abierta, la contrapuerta de latón y el interior (lingotes, balda, cajón) se lean bien.
4. **Saltar.** Vuelve a cerrar, gira y pulsa **Escape** (o cualquier tecla, o un clic) en mitad de la
   apertura: la caja tiene que quedar abierta al momento.
5. **La versión corta** («Versión: Corta»): son los fotogramas 1 a 5, la que usarían las cajas
   normales. Con la curva exacta la puerta apenas se despega (unos 6°): dime si te basta o si la
   corta debería llegar más lejos.

## 2. Día

Lo mismo con **Día**. Es la misma caja en el taller: celadón, brillos limpios en el barniz y latón
amarillo. La luz que sale de dentro es más neutra (la de una ventana, no la de una farola). Mira
también aquí si el dial SVG casa con el fotograma 01.

## 3. Movimiento

En «Movimiento» elige **Reducidas**: al girar, la caja aparece abierta con un fundido corto, sin la
secuencia. Con **Mínimas**, abierta sin más. «Como el ajuste» sigue a Ajustes y a Windows (si tienes
activado «Efectos de animación: desactivado», empieza en Reducidas).

## 4. Qué apuntar

Para cada modo, «Aprobado» o lo que cambiarías: el verde del esmalte, el latón, el tinte del dial,
la velocidad de la apertura, la luz de dentro y la versión corta. Con eso se ajusta la receta
(`arte/recetas/caja-fuerte.toml`) o la biblioteca (`arte/scripts/herrumbre/`) y se vuelve a hacer
todo con `python arte/scripts/rehacer.py` (unos 3 minutos).
