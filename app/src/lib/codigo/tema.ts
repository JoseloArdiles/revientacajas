// El tema de CodeMirror hecho solo con variables CSS (plan 6.5.8 y CMP-16).
//
// Ningún color está escrito aquí: todo sale de `var(--...)`, que el tema del juego define con
// `light-dark()`. Así, al pasar de noche a día cambian las variables y el editor se repinta solo,
// sin recrearlo. Los colores de la sintaxis no están en este archivo sino en `codigo.css`, que
// comparte con `CodigoLeible` (canon K87: código sobrio).
//
// Lo que sí lleva color fuera de la sintaxis tiene un significado fijo en todo el juego:
// - latón (`--laton`): lo que se puede tocar, es decir, el foco y el contorno de las zonas editables;
// - error (`--error`): el subrayado ondulado y la ✕ del margen;
// - aviso (`--aviso`): las notas al margen.

import { EditorView } from '@codemirror/view';

export const tema = EditorView.theme({
	'&': {
		color: 'var(--texto)',
		backgroundColor: 'var(--pizarra)',
		border: '1px solid var(--borde)',
		borderRadius: '8px'
	},
	// El foco se ve igual que en el resto del juego (6.5.8): 3 px de latón, nunca animado.
	'&.cm-focused': {
		outline: '3px solid var(--laton)',
		outlineOffset: '2px'
	},
	'.cm-scroller': {
		fontFamily: 'var(--fuente-codigo)',
		// CMP-15: 18 px con 28 de interlínea. Crece con el tamaño de texto del jugador porque el
		// tema (S8) escala el `rem` de la raíz; multiplicar aquí otra vez lo escalaría dos veces.
		fontSize: 'calc(1.125rem * var(--escala-codigo, 1))',
		lineHeight: '1.56',
		// Sin ligaduras: `=>` y `!=` se ven como se teclean.
		fontVariantLigatures: 'none',
		fontFeatureSettings: '"liga" 0, "dlig" 0',
		tabSize: '4'
	},
	'.cm-content': {
		caretColor: 'var(--texto)',
		padding: '0.5rem 0'
	},
	'.cm-gutters': {
		backgroundColor: 'var(--pizarra)',
		color: 'var(--texto-tenue)',
		border: 'none',
		fontVariantNumeric: 'tabular-nums'
	},
	'.cm-activeLine': { backgroundColor: 'var(--linea-actual)' },
	'.cm-activeLineGutter': { backgroundColor: 'var(--linea-actual)', color: 'var(--texto)' },
	// La pareja de un paréntesis: un contorno neutro, sin el verde azulado de serie.
	'.cm-matchingBracket, &.cm-focused .cm-matchingBracket': {
		backgroundColor: 'transparent',
		outline: '1px solid var(--texto-tenue)'
	},
	'.cm-nonmatchingBracket, &.cm-focused .cm-nonmatchingBracket': {
		backgroundColor: 'transparent',
		outline: '1px dashed var(--error)'
	},

	// Zonas editables (CMP-15): contorno discontinuo de latón. No es un color de sintaxis: marca
	// lo que se puede tocar, que es justo el significado del latón.
	'.cm-zona-editable': {
		outline: '1px dashed var(--laton)',
		outlineOffset: '1px',
		borderRadius: '2px'
	},
	'.cm-zona-vacia': {
		display: 'inline-block',
		minWidth: '2ch',
		height: '1.1em',
		verticalAlign: 'text-bottom',
		outline: '1px dashed var(--laton)',
		borderRadius: '2px'
	},

	// Diagnósticos: el subrayado de serie es una imagen SVG con el color escrito dentro. Lo
	// cambiamos por `text-decoration`, que sí acepta variables y respeta los colores forzados.
	'.cm-lintRange': { backgroundImage: 'none', paddingBottom: '0' },
	'.cm-lintRange-error': {
		textDecoration: 'underline wavy var(--error)',
		textDecorationSkipInk: 'none',
		textUnderlineOffset: '0.25em'
	},
	'.cm-lintRange-warning': {
		textDecoration: 'underline wavy var(--aviso)',
		textDecorationSkipInk: 'none',
		textUnderlineOffset: '0.25em'
	},
	'.cm-lintRange-info, .cm-lintRange-hint': {
		textDecoration: 'underline dotted var(--texto-tenue)',
		textUnderlineOffset: '0.25em'
	},
	// Marcas del margen: ✕ para un error y ! para una nota al margen (CMP-15), en vez de los
	// círculos de colores de serie. Forma más color: se entiende también en escala de grises.
	'.cm-lint-marker-error, .cm-lint-marker-warning, .cm-lint-marker-info': {
		content: 'normal',
		textAlign: 'center',
		lineHeight: '1'
	},
	'.cm-lint-marker-error::before': { content: '"✕"', color: 'var(--error)' },
	'.cm-lint-marker-warning::before': { content: '"!"', color: 'var(--aviso)', fontWeight: '700' },
	'.cm-lint-marker-info::before': { content: '"·"', color: 'var(--texto-tenue)' },
	'.cm-tooltip': {
		backgroundColor: 'var(--esmalte-alto)',
		color: 'var(--texto)',
		border: '1px solid var(--borde)',
		borderRadius: '4px'
	},
	'.cm-diagnostic': { fontFamily: 'var(--fuente-texto)' },
	'.cm-diagnostic-error': { borderLeft: '4px solid var(--error)' },
	'.cm-diagnostic-warning': { borderLeft: '4px solid var(--aviso)' },
	'.cm-diagnostic-info, .cm-diagnostic-hint': { borderLeft: '4px solid var(--texto-tenue)' }
});
