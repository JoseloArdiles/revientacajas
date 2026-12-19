# S9. Humo manual de la app de escritorio

Es el plan B de S9: si las pruebas automáticas de `app/test/escritorio/` dejan de funcionar (por
ejemplo, porque una versión de WebView2 cambia el protocolo de depuración), esta lista cubre lo
mismo a mano. Se pasa también **antes de cada versión** con el instalador de verdad, porque hay
cosas que la CI no puede ver: el navegador del sistema abriéndose y el aviso de Windows.

Tiempo: unos 10 minutos.

## Preparación

1. Compila la app tal como se publica, desde la raíz del repositorio, en PowerShell:

   ```powershell
   cargo xtask wasm
   npm run build --prefix app
   app\node_modules\.bin\tauri build -c escritorio\tauri.sin-web.conf.json
   ```

   El instalador queda en `target\release\bundle\nsis\`. Instálalo (o, para una pasada rápida,
   abre `target\release\escritorio.exe`, pero entonces el punto 6 no vale).
2. Ten Rust instalado con `rustup` y el objetivo `wasm32-wasip1` (`rustup target list --installed`).
3. Cierra cualquier otra copia de Revientacajas.

## Lista

Marca cada casilla solo si pasa exactamente lo que dice.

### 1. Arranca

- [ ] Al abrirla, la ventana se llama «Revientacajas» y en menos de 2 segundos aparece el reto
      «Dos pases de obra sobre el mismo plano» con su código.
- [ ] Debajo del título pone «núcleo 0.x.y · escritorio».
- [ ] No aparece ninguna ventana negra de consola detrás.

### 2. Carga una partida (hoy, la inicial)

Todavía no hay guardado: la app empieza siempre en la partida inicial. Cuando existan
`guardar_partida` y `cargar_partida`, este punto pasa a ser: «juega dos ruedas, cierra, vuelve a
abrir y sigues en la rueda 3».

- [ ] Pone «Rueda 1 de 2 · alineadas: 0».
- [ ] Elige «No compila» y pulsa «Probar combinación»: sale «¡Clac! Rueda alineada» y la
      explicación menciona E0499.
- [ ] «Siguiente rueda» lleva a «Rueda 2 de 2 · alineadas: 1», con el reto «Muchos pases de
      visita a la vez».

### 3. El taller compila «hola»

- [ ] «Ir al taller» abre «El taller» y, tras un momento, muestra la versión de `rustc`.
- [ ] Con el código de ejemplo (`saludo`), «Compilar y probar» termina en menos de 10 segundos
      con dos líneas verdes: «✓ Saluda a Reme: Pasa» y «✓ Saluda al Tuerto: Pasa».
- [ ] Cambia `¡Hola` por `Hola` y vuelve a probar: las dos pruebas salen en rojo con «Se esperaba
      ... y tu función dejó ...».
- [ ] Borra la `}` final y vuelve a probar: sale «El Escribano no deja pasar este código» con el
      error de `rustc`.

### 4. Los enlaces externos se abren fuera

- [ ] En la portada, «El Libro» abre <https://book.rustlang-es.org/> en **tu navegador**
      (Edge, Chrome, Firefox...), no dentro de la ventana del juego.
- [ ] La ventana del juego sigue en la portada, con el reto a la vista.
- [ ] En el taller, «capítulo 3.3 del Libro» abre la página de las funciones, también fuera.
- [ ] Clic con la rueda del ratón en «El Libro»: también se abre fuera (o no pasa nada), y nunca
      aparece una segunda ventana de la app.

### 5. La ventana no sale de la app

- [ ] Arrastra un enlace cualquiera desde tu navegador y suéltalo sobre la ventana del juego: la
      ventana **no** carga esa página.
- [ ] Pulsa `Ctrl + R` (recargar): vuelve a la portada de la app, no a una página en blanco.

### 6. El puerto de depuración está cerrado (solo con el instalador)

Cierra la app y, en PowerShell, ábrela pidiendo el puerto a propósito. `$exe` es donde la
instala NSIS por defecto (instalación para tu usuario); si elegiste otra carpeta, mírala en el
acceso directo del menú Inicio (botón derecho, «Abrir la ubicación del archivo»).

```powershell
$exe = "$env:LOCALAPPDATA\Revientacajas\escritorio.exe"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9333"
& $exe
# Espera a que se vea el reto y, en la misma terminal:
try { Invoke-WebRequest http://127.0.0.1:9333/json/version -TimeoutSec 3 } catch { "cerrado: bien" }
Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
```

- [ ] Sale «cerrado: bien».

### 7. El aviso de Windows (U17, solo si se activa el recordatorio)

Solo cuando una versión lleve la *feature* `recordatorio`:

- [ ] El aviso aparece abajo a la derecha con el nombre «Revientacajas» y su icono, no con el de
      PowerShell.
- [ ] Con «No molestar» activado en Windows, el aviso no salta (va directo al centro de
      notificaciones).

## Si algo falla

Anota el punto, la versión de Windows (`winver`) y la de WebView2 (en `edge://settings/help` de
Edge, o en «Aplicaciones instaladas», «Microsoft Edge WebView2 Runtime») y abre una incidencia.
