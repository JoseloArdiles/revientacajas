// Las cuentas del zoom de la ventana: qué pide cada tecla y a qué nivel se llega. Lo demás está en `zoom.svelte.ts`.
import { NIVELES_DE_ZOOM } from './estado/catalogo.ts';

/** Lo que pide una tecla: agrandar, encoger o volver al tamaño de siempre. */
export function queZoom(e: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'altKey' | 'metaKey'>): 1 | -1 | 0 | undefined {
	if (!e.ctrlKey || e.altKey || e.metaKey) return undefined;
	// En algunos teclados, el + está en la tecla del =.
	return ({ '+': 1, '=': 1, '-': -1, '0': 0 } as const)[e.key];
}

/** El nivel al que se llega desde otro. Al final de la lista se queda en el último. */
export function otroNivel(nivel: number, hacia: 1 | -1 | 0): number {
	if (hacia === 0) return 1;
	const cual = NIVELES_DE_ZOOM.indexOf(nivel) + hacia;
	return NIVELES_DE_ZOOM[Math.max(0, Math.min(cual, NIVELES_DE_ZOOM.length - 1))]!;
}
