// Los atajos de una sola tecla (plan 4.2.6): `1` a `6` eligen, `N` no lo sé, `P` pista...
import { ajustes } from '#lib/estado/ajustes.svelte.ts';

/**
 * ¿Es esta tecla un atajo? No lo es si se está escribiendo, con Ctrl o Alt (esas son del navegador) ni con un
 * diálogo delante. Las letras, los números y los signos se pueden apagar en Ajustes: chocan con algunos lectores
 * de pantalla y con los programas de voz. Escape, Intro, las flechas y F1 funcionan siempre.
 */
export function esAtajo(e: KeyboardEvent): boolean {
	if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey) return false;
	if (!ajustes.valores.atajos && e.key.length === 1 && e.key !== ' ') return false;
	const donde = e.target instanceof Element ? e.target : null;
	if (donde?.closest('textarea, select, [contenteditable], dialog')) return false;
	const campo = donde?.closest('input');
	if (campo && !['radio', 'checkbox'].includes(campo.type)) return false;
	return !document.querySelector('dialog[open]');
}
