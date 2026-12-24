// Si las líneas de código que no caben se parten o se desplazan de lado (Ajustes, Lectura; plan 3.12.4).
import { MediaQuery } from 'svelte/reactivity';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';

const estrecha = new MediaQuery('max-width: 640px');

/** Se vuelve a calcular solo, al cambiar el ajuste o el ancho de la ventana. */
export function seParten(): boolean {
	const cuando = ajustes.valores.ajusteCodigo;
	return cuando === 'siempre' || (cuando === 'estrechas' && estrecha.current);
}
