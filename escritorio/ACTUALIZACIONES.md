# Las actualizaciones del juego de escritorio

El juego puede buscar una versión nueva en GitHub, descargarla e instalarla al cerrarse. Está hecho y
probado, pero **apagado**: falta una clave que solo puedes crear tú. Este documento explica para qué
sirve, cómo se crea y cómo se publica una versión.

## Para qué sirve la clave

Cuando el juego descarga una versión nueva, tiene que saber que es tuya y no de alguien que se ha metido
por medio. Para eso hay dos claves que van en pareja:

- La **privada** firma cada versión. Quien la tenga puede mandar un programa a todos los equipos que ya
  tienen el juego: no la ve nadie más que tú.
- La **pública** comprueba la firma. Va dentro del juego y puede verla cualquiera.

Si pierdes la privada, quien ya tenga el juego dejará de recibir versiones nuevas y tendrá que descargar
el instalador a mano. No se puede recuperar ni cambiar a distancia.

## Crear la clave (una sola vez)

1. Abre una ventana de PowerShell normal, fuera de cualquier asistente de programación: la clave va a
   salir escrita en la pantalla. Ve a la carpeta `app` del proyecto.
2. Inventa una contraseña larga en tu gestor de contraseñas y guárdala allí.
3. Lanza esta orden y escribe la contraseña cuando la pida. **No le añadas `-w`**: así la clave se enseña,
   pero no se guarda en el disco.

   ```powershell
   node node_modules/@tauri-apps/cli/tauri.js signer generate
   ```

4. Copia lo que sale debajo de `Private` en tu gestor de contraseñas, y también en papel o en una memoria
   que guardes aparte.
5. En GitHub, en *Settings → Environments → produccion*, crea dos secretos:
   - `TAURI_SIGNING_PRIVATE_KEY`, con la clave privada.
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, con su contraseña.
6. Lo que sale debajo de `Public` va en `escritorio/tauri.conf.json`, en `plugins.updater.pubkey`. Esta sí
   se puede enseñar.
7. Cierra la ventana de PowerShell.

## Publicar una versión

1. Pon el número nuevo con `cargo xtask version X.Y.Z` y súbelo a `main`.
2. Crea la etiqueta `vX.Y.Z`. El flujo [`escritorio.yml`](../.github/workflows/escritorio.yml) compila el
   instalador, espera tu aprobación, lo firma y deja una versión **en borrador** en GitHub. Todavía no la
   ve nadie.
3. Descarga el instalador del borrador y pruébalo en Windows Sandbox.
4. Pulsa *Publish release*. Desde ese momento, el juego la encuentra al pulsar «Buscar actualizaciones».

Dos cosas que hay que saber:

- El juego mira siempre la versión que GitHub marca como **Latest**. Si algún día publicas una versión del
  juego de terminal, desmarca *Set as the latest release*.
- No borres versiones publicadas: puede haber alguien descargándolas.

## Cómo se comprueba

`app/test/escritorio/actualizaciones.spec.ts` abre el juego de verdad y le ofrece versiones desde un
servidor de prueba, con claves de usar y tirar: una buena, que se instala al cerrar, y tres que tiene que
rechazar (firmada con otra clave, cambiada después de firmar, y una vieja que se anuncia como nueva).
