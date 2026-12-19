# S11: cómo aprobar la tipografía en tu pantalla

El criterio de S11 que solo puedes comprobar tú es **«aprueba la tipografía en pantalla»** (tabla
6.13 del plan maestro). Las pruebas automáticas ya miden el peso de las fuentes, que el cero lleva
barra y que las capturas no cambian; lo que no pueden decir es si Besley, Archivo y Recursive se
leen bien en tu monitor, a su tamaño real. Son unos 10 minutos.

## Preparación

Desde la raíz del repositorio, en PowerShell:

```powershell
cargo xtask wasm --desarrollo
cd app
npm ci
npx vite build --mode pruebas
npx vite preview --port 4174
```

Abre <http://localhost:4174/dev/tipografia> en Chrome o Edge, con el zoom del navegador al 100 %.
Arriba pone qué fuentes ha cargado el navegador: las tres tienen que decir «cargada». Si una dice
«sin usar» o ves Georgia o Consolas, la fuente no ha llegado (mira la pestaña Red de F12).

## 1. Noche y día

Con el conmutador de arriba, mira la página entera de **Noche** y luego de **Día**. Las letras claras
sobre fondo oscuro parecen más gruesas que al revés: fíjate en si alguna se ve demasiado fina de día
o demasiado gruesa de noche.

## 2. El cero y la O a 16 px

En «El cero y la O a 16 px», sin acercarte a la pantalla:

- `0O0O`: el cero lleva una barra dentro y es más estrecho que la O. ¿Los distingues de un vistazo?
- `1lI|`: el uno, la ele, la i mayúscula y la barra vertical son cuatro formas distintas.
- La segunda fila es lo mismo con el eje informal de los comentarios.

La línea grande (64 px) solo enseña la forma. Si prefieres el **cero con punto** en lugar de la
barra, dilo: es cambiar `CERO = "zero.slash"` por `"zero.dotted"` en
`herramientas/fuentes/generar.py` y volver a generar.

## 3. La escala

Cada muestra lleva su token, su tamaño y su peso (plan 5.4.3). Mira sobre todo:

- **`t-placa` y los títulos (Besley):** ¿tienen el aire de placa de fabricante que buscaba la
  dirección creativa?
- **`t-cuerpo` (Archivo 18 px):** es el texto base del juego. Lee el párrafo entero: ¿cansa?
- **`t-hud` (Archivo estrecho, cifras tabulares):** el estrechamiento al 75 % y las cifras del mismo
  ancho.
- **`t-nota` (14 px):** el tamaño mínimo del juego. ¿Se lee sin esfuerzo?

## 4. El código

- Las palabras clave (`fn`, `let`, `if`) van en peso 600; los tipos y las macros, en 500.
- Las cadenas salen en **oblicua sintética**: Recursive no trae su cursiva para caber en sus 40 KB.
  ¿Te molesta? Si sí, el eje de inclinación de verdad cuesta unos 12 KB más y habría que subir el
  presupuesto.
- El comentario usa el eje informal (`CASL 1`), que a 18 px se nota poco: las letras redondean sus
  terminaciones. Compara el comentario con la línea de código de abajo.
- `=>`, `!=` y `>=` salen como se teclean, sin ligaduras.

## 5. Caracteres del español

Las tres familias con mayúsculas y minúsculas (con Ñ), tildes, diéresis, `¿¡`, comillas angulares,
rayas, puntos suspensivos y cifras. Busca cualquier letra que salga en otra fuente (más gruesa, más
alta o con otro dibujo): querría decir que falta en el subconjunto.

## 6. En las pantallas de verdad

Recorre <http://localhost:4174/>, <http://localhost:4174/ajustes/aspecto> y
<http://localhost:4174/dev/lamina> (con «Paso adelante» hasta el final). Recarga con la caché vacía
(F12, clic derecho en el botón de recargar, «Vaciar caché y recargar de manera forzada»): el texto
sale primero con la fuente de respaldo y cambia al momento. Ese salto es `font-display: swap`; dime
si te molesta.

## Qué anotar

Para cada cosa que no te convenza: la familia, el token o la sección y el modo (noche o día). Los
pesos y los ejes que se guardan están en `herramientas/fuentes/generar.py`; cambiar un rango cambia
el peso del archivo, y `cargo xtask fuentes` dice si sigue cabiendo en el presupuesto. Después de
cualquier cambio en las fuentes hay que regenerar las capturas de referencia
(`npm run visual:docker -- --update-snapshots`).
