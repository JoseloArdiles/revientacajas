## Qué cambia

<!-- Una o dos frases: qué podrá hacer o entender quien juega, o quien lea el código. -->

## Por qué

<!-- Qué problema resuelve. Si sale de una incidencia o del plan, su número o su apartado. -->

## Cómo probarlo

<!--
Las órdenes que has pasado y, si es algo que se ve, por dónde se entra. Con `npm run dev`, un reto suelto se abre
en `/dev/reto/<identificador>` (por ejemplo, `/dev/reto/R05.6`) y las láminas, en `/dev/galeria`.
-->

## Capturas

<!-- Solo si cambia algo que se ve: una de noche y otra de día. Si no, borra este apartado. -->

## Comprobaciones

<!-- Marca lo que has hecho. En las preguntas, si la respuesta es que no, deja la casilla sin marcar y escribe «No» al final. -->

- [ ] Han pasado las pruebas de lo que he tocado (están en la escalera de `CONTRIBUIR.md`).
- [ ] Los textos nuevos están en español y no suponen el género de quien juega.
- [ ] Lo que no es mío (imágenes, sonidos, letras) está declarado en `arte/CREDITOS.toml`.
- [ ] No toca `src/` ni `examples/`: el juego de terminal y sus 14 etapas se quedan como están.
- [ ] Cumple la definición de terminado que le toca (apartado 7.7 de `docs/PLAN_MAESTRO.md`).
- [ ] ¿Cambia el formato de la partida guardada o el identificador de algún reto, llave, insignia o lámina? Entonces lleva:
  - una migración y `VERSION_PARTIDA` subida (`crates/nucleo/src/partida/guardado.rs`), si cambia el formato;
  - una partida de referencia en `crates/nucleo/pruebas/partidas/`, si cambia el formato;
  - el nombre antiguo y el nuevo en `contenido/renombres.toml`, si cambia un identificador;
  - `RUPTURA:` en el mensaje del *commit*, en los dos casos.
- [ ] ¿Cambia lo que se envía en los datos de uso? Entonces lleva:
  - `ESQUEMA` subido en `crates/datos-uso`, y si se envía más que antes, también `CONSENTIMIENTO` y la política de privacidad;
  - los hechos nuevos explicados con palabras en «Lo que se ha enviado»;
  - la etiqueta `seguridad-revisada`.
- [ ] La ha revisado alguien que no la ha escrito.
