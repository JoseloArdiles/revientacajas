# 009. Los datos de uso, apagados y en un Worker aparte

**Estado:** hecho y probado, sin publicar. **Fecha:** 19-12-2026. **Dónde está:** `crates/datos-uso`,
`app/src/lib/datos-uso/` y `servicios/datos/`.

## Qué pasaba

Para saber qué reto se atasca hace falta saber cómo se juega. Pero el juego no pide cuenta, no tiene servidor y promete
que lo tuyo se queda en tu equipo.

## Qué se decidió

- **Apagado mientras no digas lo contrario.** Se pregunta una vez, y las dos respuestas pesan lo mismo.
- **Se decide al compilar.** Sin `PUBLIC_DATOS_USO`, ese código ni siquiera está en la web. `cargo xtask presupuesto` lo
  comprueba.
- **Una lista cerrada.** Solo se pueden mandar los hechos de `crates/datos-uso`, con números e identificadores. No hay
  ningún campo donde quepa un texto escrito por alguien. Los tipos de la interfaz salen de ese paquete, y el servidor
  comprueba con él cada envío: lo que no encaja se rechaza.
- **En un Worker propio**, con su base de datos. El que sirve la web no recibe nada y sigue siendo de archivos.

## Otras opciones, y por qué no

- **Un servicio de analítica ya hecho**: guarda más de lo que hace falta y se lo lleva otra empresa.
- **Contar visitas sin preguntar**: no diría qué reto se atasca, y rompe la promesa.

## Qué se paga

- Con pocas personas compartiendo, los números dicen poco.
- Un Worker y una base de datos más que cuidar, y una política de privacidad que tiene que decir la verdad en cada
  cambio. Está contado en la [evaluación de impacto](../privacidad/evaluacion-de-impacto.md) y en
  [qué hacer si pasa algo](../privacidad/incidentes.md).

## Cuándo se revisa

Si se quiere mandar algo que hoy no está en la lista: hay que subir la versión del consentimiento y volver a preguntar.
Y si nadie mira los datos, se quita.
