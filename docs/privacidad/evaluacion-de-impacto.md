# Evaluación de impacto de los datos de uso

> **Borrador del 27-12-2026. No lo ha revisado ningún especialista ni ninguna autoridad.** Cuenta lo que hace el código
> hoy; no es asesoría legal. Los datos de uso no están publicados, y no se encienden hasta cerrar los pendientes del final.

**Responsable:** [contacto por decidir], desde Perú. **Encargado:** Cloudflare, que lleva la conexión y guarda los datos.

## Para qué

Saber qué retos se atascan, qué explicaciones no sirven y qué falla, para arreglarlos. Nada más: ni publicidad, ni
perfiles, ni decisiones sobre nadie.

## Qué hace

1. Viene **apagado**. Si la web se compila sin `PUBLIC_DATOS_USO`, ese código ni siquiera está dentro.
2. Se pregunta una vez por partida, después del prólogo. «Compartir datos de uso» y «Ahora no» pesan lo mismo, y la casilla
   «Tengo 16 años o más» viene sin marcar. El día en que se aceptó y la edad se apuntan solo en el equipo.
3. Mientras se juega, el equipo reúne **hechos** de una lista cerrada de 17: qué rueda salió y si se acertó, si se
   miró la explicación o una lámina, las pistas, las alarmas, las cajas terminadas, las compras, las insignias, los
   ajustes de juego, el taller, los errores del juego y lo que tarda en abrirse. Al empezar se apunta también, por
   tramos, el ancho de la pantalla y cuánto se lleva jugado. Los tiempos van redondeados.
4. Los envía por HTTPS en lotes, con un **número de sesión** al azar que cambia cada vez que se juega.
   Con él van la versión del juego y si es la web o el escritorio.
5. El servidor comprueba cada lote con el mismo código que define la lista. Lo que no encaja se rechaza. A lo que
   guarda le pone el día en que llegó, sin la hora.

**No sale nunca:** el alias, lo que se escribe, el código, los mensajes de `rustc`, los ajustes de accesibilidad, la
hora, el país ni el navegador. No hay en la lista ningún campo de texto libre.

## Cuánto se guarda

| Dónde | Qué | Hasta cuándo |
|---|---|---|
| El equipo | Lo que espera para salir | 14 días o 2000 hechos. Al apagarlo se borra sin enviarse |
| El equipo | Una copia de lo enviado, para verla, descargarla y borrarla | 180 días |
| Base de datos, en la Unión Europea | Hechos y sesiones | 180 días |
| Base de datos | Sumas por mes, sin sesiones | 36 meses |
| Copias de seguridad de la base de datos | Lo borrado en los últimos días | 7 días más |

## ¿Hace falta y es proporcionado?

- **Base legal:** el consentimiento. Negarse no cambia nada en el juego, y apagarlo cuesta un interruptor en Ajustes.
- **¿Se podría con menos?** Sin hechos por reto no se sabe cuál falla. Se ha quitado lo que no contesta a una pregunta
  concreta: no hay identificador de persona ni nada que una dos sesiones.
- **Límites:** 100 hechos y 48 KB por lote, 300 lotes por sesión, 500 sesiones al día. Un interruptor en el
  servidor (`RECOGIDA`) lo cierra todo sin tocar el juego.

## Riesgos

La probabilidad y la gravedad son una primera estimación.

| Riesgo | Prob. | Gravedad | Qué se hace | Qué queda |
|---|---|---|---|---|
| **Reconocer a alguien** juntando sesiones parecidas, sobre todo con pocas personas jugando | Media | Baja | Número distinto cada vez, tiempos redondeados, el día sin la hora. Se trata todo como dato personal, y en pantalla nunca pone «anónimos» | No se puede llevar a cero: son datos con seudónimo |
| **La IP**: Cloudflare la ve al llevar la conexión y, si bloquea una petición, la enseña 31 días en su panel | Alta | Baja | El Worker no la lee ni la guarda: solo puede leer tres cabeceras, y hay una prueba que lo vigila. No escribe registros | Depende de Cloudflare y de su contrato |
| **Menores** que marcan la casilla sin tener 16 años | Media | Media | Se pregunta la edad, no se guarda fuera del equipo y no hay ningún dato de contacto | La casilla se puede marcar sin que sea verdad. ¿Basta? Pendiente |
| **Se cuela algo escrito** por quien juega | Muy baja | Alta | No hay campo donde quepa. Una prueba mete una marca en el alias y en un error, y comprueba que no sale | Un cambio futuro mal hecho: pide la etiqueta `seguridad-revisada` |
| **Se envía sin permiso** | Muy baja | Alta | Apagado de serie, y pruebas de que no sale ninguna petición sin aceptar o con «Ahora no» | Lo mismo |
| **Alguien entra en la base de datos** | Baja | Baja | Solo entra la cuenta del responsable. No hay nombres, correos ni direcciones que llevarse | La cuenta tiene que llevar segundo factor |
| **No se puede borrar lo enviado** porque se han perdido los números de sesión | Media | Baja | Se avisa en la política de privacidad. Todo se borra solo a los 180 días | Nadie sabría qué filas eran |
| **Los datos salen de Perú y de la Unión Europea** | Alta | Baja | La base de datos está fijada en la Unión Europea, y el contrato de Cloudflare lleva las cláusulas tipo | ¿Hay que comunicarlo en Perú? Pendiente |

**Conclusión provisional:** con pocos datos, sin contacto y con permiso previo, el riesgo que queda es bajo. Los dos puntos
que más dudas dejan son los menores y lo que se le pide a un responsable que no está en la Unión Europea.

## Derechos

En Ajustes, «Tus datos», se puede apagar, ver lo enviado tal cual, descargarlo y borrarlo. Si no hay conexión, el borrado se
vuelve a intentar al abrir el juego. Al borrar una partida, la casilla «Borrar también lo enviado» viene marcada.

## Lo que falta antes de encenderlo

- [ ] Elegir la dirección de contacto y ponerla en `CONTACTO_PRIVACIDAD` (`app/src/lib/enlaces.ts`), que está vacía.
- [ ] Crear la base de datos definitiva. `deploy/cloudflare/datos/wrangler.jsonc` apunta todavía a la de ensayo.
- [ ] Revisar la política de privacidad, que también es un borrador, y poner su versión y su fecha.
- [ ] Comprobar que la cuenta de Cloudflare y la del repositorio tienen segundo factor.
- [ ] Preguntar a la autoridad peruana, como tarde el 15-03-2027, para tener respuesta antes del 30-04-2027:
  - si hay que inscribir el banco de datos;
  - si hay que comunicar que los datos salen del país;
  - si como dirección del responsable basta una electrónica;
  - si basta la casilla de la edad;
  - si hace falta un oficial de datos personales.
- [ ] Averiguar si hace falta un representante en la Unión Europea (RGPD, artículo 27) y cuánto cuesta. La autoridad
  peruana no contesta por la europea.

Si algo sale mal, se sigue el [registro de incidentes](incidentes.md): 48 horas para avisar en Perú y 72 en la Unión
Europea.

## Cuándo se repite

Si se envía algo que hoy no está en la lista, si cambia quién lo guarda o cuánto tiempo, o si pasa un año.

| Qué se comprueba | Dónde está |
|---|---|
| La lista de hechos y sus límites | `crates/datos-uso/src/hechos.rs` y `lote.rs` |
| El permiso, la cola, la copia y el envío | `app/src/lib/datos-uso/` |
| Lo que lee, guarda y borra el servidor | `servicios/datos/src/` |
| El envío desde el escritorio | `escritorio/src/datos_uso.rs` |
| Que todo esto sea verdad | `app/test/datos-uso/` y `servicios/datos/pruebas/` |
