// El resaltado de Rust que comparten `CodigoLeible` y `EditorRust` (plan 6.5.9 y canon K87).
//
// En vez de un `HighlightStyle` de CodeMirror (que inventa sus propios nombres de clase), usamos
// `tagHighlighter` de `@lezer/highlight`: asigna a cada categoría de la gramática una clase CSS
// con nombre fijo (`cr-clave`, `cr-tipo`...). El editor la usa con `syntaxHighlighting(resaltador)`
// y el código estático con `highlightTree`. Las dos vistas reciben así las mismas clases y los
// mismos estilos de `codigo.css`: el código se ve igual en todas partes por construcción.
//
// Código sobrio (K87): ninguna clase cambia el color salvo la de los comentarios. Las categorías se
// distinguen por peso, cursiva y cifras tabulares (ver `codigo.css`).

import { tagHighlighter, tags as t } from '@lezer/highlight';

export const resaltador = tagHighlighter([
	// `t.keyword` cubre también `definitionKeyword` (fn, let), `controlKeyword` (if, match),
	// `modifier` (mut, pub), `moduleKeyword` (use, mod) y `operatorKeyword` (as, in).
	{ tag: [t.keyword, t.self], class: 'cr-clave' },
	{ tag: t.typeName, class: 'cr-tipo' },
	// En `@lezer/rust`, el nombre de la macro y su `!` llevan `macroName`.
	{ tag: t.macroName, class: 'cr-macro' },
	// `t.string` incluye `character` y las cadenas crudas (`special(string)`).
	{ tag: t.string, class: 'cr-cadena' },
	{ tag: t.number, class: 'cr-numero' },
	// Los *lifetimes* (`'a`) son `special(variableName)` en esta gramática.
	{ tag: t.special(t.variableName), class: 'cr-lifetime' },
	{ tag: t.comment, class: 'cr-comentario' }
]);
