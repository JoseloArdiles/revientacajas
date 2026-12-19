# S8: cómo revisar el tema en tu pantalla

El criterio de S8 que solo puedes comprobar tú es **«revisa los dos modos en su pantalla»** (tabla
6.13 del plan maestro). Las pruebas automáticas ya miden los contrastes, el destello, el texto al
200 % y el foco; lo que no pueden decir es si el verde botella, el celadón y el latón se ven bien en
tu monitor y si algo te molesta al leer. Son unos 15 minutos.

## Preparación

Desde la raíz del repositorio, en PowerShell:

```powershell
cargo xtask wasm --desarrollo
cargo xtask tokens
cd app
npm ci
npx vite build --mode pruebas
npx vite preview --port 4174
```

Abre <http://localhost:4174/dev/tema> en Chrome o Edge. Se usa la compilación de pruebas y no
`npm run dev` porque el servidor de desarrollo inyecta el CSS con JavaScript y **siempre** tiene un
destello al recargar: no es el del juego. `/dev/tema` y los demás `/dev/...` solo existen en esta
compilación y en la de desarrollo.

Las fuentes del canon (Besley, Archivo, Recursive) todavía no se cargan: llegan en S11. Lo que ves
usa las de respaldo (Georgia y la del sistema). Juzga los colores, no las letras.

## 1. Noche

1. En el conmutador de arriba, elige **Noche**.
2. En `/dev/tema`, mira:
   - **Superficies y texto:** el esmalte, el esmalte alto y la pizarra se distinguen entre sí, pero
     sin saltos bruscos. El texto marfil se lee sin esfuerzo y el tenue se lee, aunque se note menos.
   - **Botones:** el de latón es el que más llama; el secundario se ve como una tecla de esmalte.
   - **Semánticos:** éxito, error, aviso e información se distinguen también por el icono.
   - **Estados de la memoria:** el azul (`&`) y el naranja (`&mut`) no se confunden con el éxito ni
     con el error.
   - **Código:** todo en marfil; solo el comentario va en gris de lápiz.
3. Abre <http://localhost:4174/ajustes/aspecto> y mira la vista previa.

## 2. Día

Lo mismo con **Día**. Además: el bronce de los enlaces (`#7A5A10`) da 4,87:1 sobre el celadón, el
más justo de todos. ¿Se lee bien como enlace en tu pantalla?

## 3. Los otros modos

En **Ajustes, Aspecto**, «Modo de color»:

- **Como el sistema:** cambia Windows entre claro y oscuro (Configuración, Personalización,
  Colores, «Elige tu modo»). El juego tiene que cambiar solo, con un fundido de lámpara, sin
  recargar. La línea de ayuda dice qué te pide el sistema ahora.
- **Según la hora:** pon que el día empiece a una hora que ya ha pasado y que la noche empiece más
  tarde; debe pasar a día. La interfaz vuelve a mirar la hora cada minuto.

## 4. Sin destello

1. Pon Windows en **oscuro** y el juego en **Día**.
2. Recarga varias veces seguidas (F5) en `/`, en `/ajustes/aspecto` y en `/dev/tema`.
3. No debe verse ni un instante de verde oscuro. Repite con Windows en claro y el juego en Noche.

## 5. Texto al 200 %

1. En <http://localhost:4174/ajustes/lectura>, lleva «Tamaño del texto» al 200 % (con el ratón o
   con las flechas).
2. Recorre `/`, las tres secciones de Ajustes y `/dev/tema`.
3. Estrecha la ventana hasta la mitad de la pantalla, o pulsa F12 y elige un móvil (390 px de ancho).
4. No puede haber texto cortado ni barra de desplazamiento horizontal en la página. Las palabras
   muy largas se parten al final de la línea: dime si alguna partición te parece fea. Solo la
   ventanilla de código puede desplazarse de lado.

## 6. Contraste alto, esmaltes y movimiento

- **Contraste alto: Sí.** Fondo casi negro (o blanco de día), texto blanco (o casi negro), sin
  superficies intermedias. ¿Se sigue entendiendo qué es cada cosa?
- **Esmalte: Azul telégrafo** (mira la noche) y **Gris acero** (mira el día). Solo cambia el fondo.
- **Movimiento** (`/ajustes/movimiento`): con **Mínimas**, cambiar de Noche a Día es instantáneo;
  con **Completas**, un fundido de 400 ms; con **Reducidas**, uno de 120 ms.

## 7. Foco

En `/dev/tema` y en `/ajustes/aspecto`, pulsa Tab una y otra vez. Cada pieza enfocada tiene que
enseñar el anillo de latón de 3 px, en los dos modos. En los grupos de opciones, las flechas cambian
de opción.

## Qué anotar

Para cada cosa que no te convenza: el modo (noche o día), dónde la viste y el nombre del token. Los
nombres y los colores tal como se ven ahora salen al final de `/dev/tema`, en «Todos los colores».
Los colores se cambian en `app/src/lib/tema/tokens.toml`; después, `cargo xtask tokens` comprueba
que el nuevo color sigue cumpliendo su contraste y regenera el CSS. Si un cambio toca el canon
(d.13), hay que decidirlo con la dirección creativa.
