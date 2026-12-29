# 008. La apertura son 24 imágenes, no una escena en 3D

**Estado:** en uso. **Fecha:** 19-12-2026. **Dónde está:** `arte/` y `app/src/lib/caja/`.

## Qué pasaba

Cuando se resuelve una caja, la puerta se abre. Es el momento grande del juego y tiene que verse bien también en un
móvil modesto, y sin que haya que esperar.

## Qué se decidió

Modelar la caja fuerte en Blender y guardar cómo se abre la puerta en 24 imágenes, de noche y de día. El juego las
prepara mientras se juega y, al girar la manivela, las pinta una a una. El dial, los pestillos, el sello y las monedas
van aparte, como dibujos, porque se mueven según lo que pasa en la partida.

Lo hace `cargo xtask arte`: la receta está en `arte/recetas/` y los programas, en `arte/scripts/`. Se puede repetir.

## Otras opciones, y por qué no

- **3D en el navegador** con three.js: unos 250 KB de programa y 1,5 MB por modelo, y depende de la tarjeta gráfica. El
  plan lo guarda como idea para después de la 1.0.
- **Un vídeo**: no se puede parar en un fotograma exacto ni poner el dial encima con precisión.

## Qué se paga

- Unos 460 KB por apertura en pantallas de mucha resolución. Se descargan solo cuando van a hacer falta.
- Cambiar la caja obliga a volver a renderizarla, con Blender instalado.
- La puerta se ve siempre desde el mismo sitio.

## Cuándo se revisa

Si algún día hace falta girar la caja o verla desde otro lado. Aun así, las imágenes se quedarían para quien pida menos
movimiento o no tenga tarjeta gráfica.
