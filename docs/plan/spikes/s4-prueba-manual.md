# Prueba manual del editor con tu teclado (spike S4)

Las pruebas automáticas simulan AltGr y las teclas muertas, pero no pueden pulsar un teclado físico.
Esta prueba la haces tú, con tu teclado español, en tres sitios:

1. Chrome o Edge (Chromium).
2. Firefox.
3. La app de escritorio (WebView2, el navegador de Windows que usa Tauri).

WebKit (Safari) solo existe en Mac y en iPhone. En Windows lo cubren las pruebas automáticas.

Tardarás unos 20 minutos. Al final, guarda lo que salga en los archivos que se indican en el paso 5.

## 1. Preparar

Desde la raíz del repositorio, en PowerShell:

```powershell
cargo xtask wasm --desarrollo
```

```powershell
npm install --ignore-scripts --prefix app
```

```powershell
npm run dev --prefix app
```

Abre `http://localhost:5173/dev/editor` en Chrome o en Edge. Cuando termines con ese navegador,
repite la prueba en Firefox con la misma dirección.

Para la app de escritorio, cierra antes el `npm run dev` (la app arranca el suyo) y lanza:

```powershell
app\node_modules\.bin\tauri dev
```

En la ventana, pulsa el enlace «Banco del editor» de la portada.

## 2. Qué hay en la página

- **1. Zona editable y diagnóstico:** un programa con un error en la línea 4, que tiene «¿», «á» y
  «ñ» antes del error. Solo se puede escribir dentro del recuadro de línea discontinua.
- **2. Editor libre:** se puede escribir en todo. Debajo aparece el «Texto exacto» y cada carácter
  con su código Unicode.
- **3. Código leíble con huecos:** el código sin editor, con dos huecos para rellenar.
- **4. Registro de teclas:** cada evento de teclado que llega a la página, del más reciente al más
  antiguo. «Detenido: sí» quiere decir que algo (casi siempre un atajo del editor) lo frenó. Si pasa
  con una tecla que tenía que escribir un carácter, ese carácter no llega.

## 3. Qué escribir en el «Editor libre»

Pulsa en el editor libre y escribe, uno detrás de otro, cada carácter de la tabla. Mira que salga
en el editor y en la lista de caracteres, con el código de la última columna.

La columna de Latinoamérica es orientativa: si tu teclado los tiene en otro sitio, usa las tuyas. Lo
que importa es el carácter que sale.

| Carácter | Teclado de España | Teclado latinoamericano | Código |
|---|---|---|---|
| `{` | AltGr + la tecla de `´` (a la derecha de la Ñ) | La tecla de `{` | U+007B |
| `}` | AltGr + la tecla de `ç` | La tecla de `}` | U+007D |
| `[` | AltGr + la tecla de `` ` `` (a la derecha de la P) | Mayúsculas + `{` | U+005B |
| `]` | AltGr + la tecla de `+` | Mayúsculas + `}` | U+005D |
| `\|` | AltGr + 1 | La tecla de `\|` (a la izquierda del 1) | U+007C |
| `\` | AltGr + la tecla de `º` (a la izquierda del 1) | AltGr + la tecla de `'` | U+005C |
| `#` | AltGr + 3 | Mayúsculas + 3 | U+0023 |
| `~` | AltGr + 4 (puede ser tecla muerta: después, espacio) | AltGr + la tecla de `+` | U+007E |
| `@` | AltGr + 2 | AltGr + Q | U+0040 |
| `^` | Mayúsculas + la tecla de `` ` ``, y después espacio | AltGr + la tecla de `{`, y después espacio | U+005E |
| `` ` `` | La tecla de `` ` ``, y después espacio | AltGr + la tecla de `}`, y después espacio | U+0060 |
| `´` | La tecla de `´`, y después espacio | La tecla de `´`, y después espacio | U+00B4 |
| `¨` | Mayúsculas + la tecla de `´`, y después espacio | Mayúsculas + la tecla de `´`, y después espacio | U+00A8 |
| `â` `à` `é` `ü` | Tecla muerta y después la vocal | Igual | U+00E2, U+00E0, U+00E9, U+00FC |
| `´t` | La tecla de `´` y después una consonante | Igual | U+00B4 y U+0074 |
| `ñ` `Ñ` `¿` `¡` `'` `"` | Sus teclas | Sus teclas | U+00F1, U+00D1, U+00BF, U+00A1, U+0027, U+0022 |

Fíjate en dos cosas:

- **`\` (AltGr + º).** Es la tecla que el editor de serie perdía en Windows (ver el informe de S4).
  En el registro, su fila `keydown` debería decir `key="\\"`, los modificadores (`Ctrl+Alt`,
  `AltGraph` o los dos) y **no** «Detenido».
- **`´` no es `'`.** La tecla de la tilde seguida de espacio da `´` (U+00B4). Rust no lo acepta
  como comilla: la comilla simple es la tecla de `'` (U+0027), junto al 0. Anota si alguna vez te
  sale una cuando querías la otra.

Escribe después un programa corto, como lo harías en un reto:

```rust
fn main() {
    let botin = [100, 50];
    let total: u32 = botin.iter().sum();
    println!("¿Cuánto hay? {total} | {:?}", botin);
}
```

Al escribir `{` o `[`, el editor cierra la pareja solo. Al escribir el cierre, salta por encima del
que ya estaba. Anota si eso te ayuda o te estorba.

## 4. Lo demás

1. **Diagnóstico.** En «1. Zona editable y diagnóstico», el subrayado ondulado tiene que estar
   exactamente bajo `monedass`, ni un carácter antes ni después. Pasa el ratón por encima para ver
   el mensaje de `rustc`.
2. **Zona editable.** Borra una `s` de `monedass`. Después pulsa en la línea 1 e intenta escribir:
   no debe entrar nada y debe aparecer «Aquí no se puede escribir...».
3. **Salir del editor con el teclado.** Dentro de un editor, Tab mete 4 espacios. Pulsa Escape,
   espera unos segundos y pulsa Tab: el foco tiene que pasar a la barra de teclas.
4. **Barra de teclas de Rust.** Pulsa algunos botones con el ratón: escriben donde está el cursor.
   Con el teclado, la barra es una sola parada de Tab y dentro se pasa de botón en botón con las
   flechas.
5. **Huecos.** Escribe `String` en el primer hueco y `carta` en el segundo. «Programa que se
   compilaría» debe mostrar el programa completo.
6. **Noche y día.** Pulsa «Noche» y «Día»: el editor cambia de colores sin recargarse ni perder lo
   escrito.

## 5. Qué anotar

En cada navegador, pulsa **«Copiar el registro»** (copia también el navegador y el texto del editor
libre) y pégalo en un archivo nuevo:

- `docs/plan/spikes/s4-registro-chromium.txt`
- `docs/plan/spikes/s4-registro-firefox.txt`
- `docs/plan/spikes/s4-registro-webview2.txt`

Y rellena esta tabla. Si algo falla, di qué tecla y qué salió en su lugar:

| Comprobación | Chrome o Edge | Firefox | App de escritorio |
|---|---|---|---|
| `{ } [ ] \| \ # ~ @` salen bien | | | |
| `^`, `` ` ``, `´` y `¨` con espacio salen bien | | | |
| `â à é ü` y `´t` salen bien | | | |
| El `keydown` de `\` no está «Detenido» | | | |
| Modificadores que llegan con AltGr (`Ctrl+Alt`, `AltGraph`...) | | | |
| ¿Aparecen eventos de composición con las teclas muertas? | | | |
| El subrayado cae justo bajo `monedass` | | | |
| La zona editable no deja escribir fuera | | | |
| Escape y después Tab salen del editor | | | |
| La barra de teclas escribe en el cursor | | | |
| El cierre automático de `{` y `[`: ¿ayuda o estorba? | | | |

Opcional: las simulaciones automáticas también se pueden lanzar dentro de la app de escritorio. Los
pasos están al principio de `app/scripts/probar-webview2.mjs`.

Si todo sale bien en los tres, S4 queda superado. Si algún carácter no se puede escribir, la barra de
teclas de Rust es la red de seguridad, y el informe de S4 dirá qué ajustar.
