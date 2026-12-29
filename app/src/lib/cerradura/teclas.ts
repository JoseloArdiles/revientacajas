// Las teclas del juego (plan 4.2.6). Las hay de dos clases:
//
// - las de siempre, como Escape, Intro, las flechas o F1: cada pantalla mira cuál es y pregunta aquí si toca (`esAtajo`);
// - los atajos de una tecla, que se pueden apagar y cambiar: se pregunta cuál es (`atajoDe`), nunca por la letra. Cuáles
//   hay y con qué tecla vienen está en `estado/atajos.ts`.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { esSuelta, partesDe, quienUsa, teclaEn, teclaPulsada, type Atajo } from '#lib/estado/atajos.ts';

/** No se atienden mientras se escribe ni con un diálogo delante. */
function seAtiende(e: KeyboardEvent): boolean {
	if (e.defaultPrevented) return false;
	const donde = e.target instanceof Element ? e.target : null;
	if (donde?.closest('textarea, select, [contenteditable], dialog')) return false;
	const campo = donde?.closest('input');
	if (campo && !['radio', 'checkbox'].includes(campo.type)) return false;
	return !document.querySelector('dialog[open]');
}

/**
 * ¿Se atiende esta tecla fija? Con Ctrl o Alt no, que esas son del navegador. Las letras y los signos se pueden apagar
 * en Ajustes: chocan con algunos lectores de pantalla y con los programas de voz. Las demás funcionan siempre.
 */
export function esAtajo(e: KeyboardEvent): boolean {
	if (e.ctrlKey || e.altKey || e.metaKey) return false;
	if (!ajustes.valores.atajos && esSuelta(e.key) && e.key !== ' ') return false;
	return seAtiende(e);
}

/** El atajo de la tecla que se ha pulsado, si es de alguno y ahora se atiende. */
export const atajoDe = (e: KeyboardEvent): Atajo | undefined => (seAtiende(e) ? queAtajoEs(e) : undefined);

/** Lo mismo, sin mirar dónde está el foco: para lo que solo oye las teclas que se pulsan dentro. */
export function queAtajoEs(e: KeyboardEvent): Atajo | undefined {
	const tecla = teclaPulsada(e);
	if (!tecla || (esSuelta(tecla) && !ajustes.valores.atajos)) return undefined;
	return quienUsa(ajustes.valores.teclas, tecla);
}

/** El valor de `aria-keyshortcuts` del botón que hace lo mismo. Sin él si está apagado: anunciaría algo que no va. */
export function teclaDe(atajo: Atajo): string | undefined {
	const tecla = teclaEn(ajustes.valores.teclas, atajo);
	if (esSuelta(tecla) && !ajustes.valores.atajos) return undefined;
	return partesDe(tecla)
		.map((parte) => (parte === 'Ctrl' ? 'Control' : parte.length > 1 ? parte : parte.toUpperCase()))
		.join('+');
}
