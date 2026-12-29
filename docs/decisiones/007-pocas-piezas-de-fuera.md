# 007. Pocas piezas de fuera en la interfaz

**Estado:** en uso. Cambia un punto de la 001, que contaba con bits-ui. **Fecha:** la lista se fijó el 16-12-2026 y se
ha ido acortando. **Dónde está:** `app/package.json`.

## Qué pasaba

Cada paquete que se añade pesa, se actualiza, y puede dejar de mantenerse o traer un problema de seguridad. La
interfaz tiene un límite de 100 KB en la primera pantalla.

## Qué se decidió

A quien juega solo le llegan estos paquetes: Svelte y SvelteKit, CodeMirror con la gramática de Rust (el editor),
`idb-keyval` (guardar en el navegador) y las dos piezas de Tauri para el escritorio. Los demás son para compilar y para
probar. Todos llevan la versión exacta.

Lo demás se hace con lo que ya trae el navegador:

| En vez de | Se usa |
|---|---|
| bits-ui, para diálogos, pestañas e interruptores | `<dialog>`, `popover`, `<input>` y `<details>`, en `app/src/lib/interfaz/` |
| GSAP, para animar (su licencia no es libre) | Las transiciones de Svelte y las del navegador |
| howler.js, para el sonido (no saca versión desde 2023) | La Web Audio del navegador, en `app/src/lib/audio/` |
| Una biblioteca de traducciones | `textos.ts` y las reglas de plurales del navegador: el juego está solo en español |
| Monaco, para el editor (ocupa varios MB y va mal en el móvil) | CodeMirror |
| Vitest y Testing Library, para las pruebas | Playwright, que ya hacía falta, con un proyecto sin navegador llamado `unidad` |

**Tampoco hay Prettier ni ESLint.** No consta que se discutiera: es lo que hay. Los errores los busca
`npm run check`, que revisa los tipos y la accesibilidad de los componentes y no deja pasar ni un aviso. El estilo se
sigue mirando el código de al lado: tabuladores, comillas simples y líneas de hasta unas 120 columnas. En Rust sí se usa
`cargo fmt`, paquete a paquete.

## Qué se paga

- Los diálogos, los deslizadores y las pestañas son responsabilidad nuestra: su teclado y su foco hay que probarlos. Lo
  hacen `app/test/e2e/accesibilidad.spec.ts` y el [guion manual](../calidad/accesibilidad.md).
- Sin un programa que coloque el código de `app/`, en una revisión se pueden colar diferencias de estilo.

## Cuándo se revisa

Si dos personas trabajan a la vez en `app/` y el estilo empieza a dar trabajo, se pone un formateador, en un cambio
aparte que no haga nada más. Y si un componente propio falla con un lector de pantalla y no se sabe arreglar, se prueba
el de bits-ui.
