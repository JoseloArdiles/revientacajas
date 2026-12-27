// La profundidad de los decorados (plan 3.12.5 y 5.7.5): al mover el puntero, cada capa se corre un poco de lado, y lo
// de cerca más que lo de lejos. Es un adorno: con el ajuste en «No», con las animaciones reducidas o con Lectura
// fácil no se mueve nada, y en una pantalla táctil tampoco, porque no hay puntero que seguir.
import type { Attachment } from 'svelte/attachments';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';

/**
 * Una capa que se corre como mucho `cuanto` píxeles, al lado contrario del puntero. Con `llena`, la capa tapa todo su
 * sitio y se agranda lo mismo por cada lado, para que al correrse no se vea dónde acaba.
 */
export function capa(cuanto: number, llena = false): Attachment<HTMLElement> {
	return (nodo) => {
		if (ajustes.resuelto?.paralaje !== 'si') return;
		const { style } = nodo;
		if (llena) style.insetInline = `${-cuanto}px`;
		style.transition = 'translate 320ms ease-out';
		style.willChange = 'translate';

		// En cada elemento, y no con una variable que hereden: el decorado tiene cientos de figuras que repasar.
		const mover = (e: PointerEvent) => {
			if (e.pointerType !== 'mouse') return;
			const lado = (e.clientX / innerWidth) * 2 - 1;
			style.translate = `${(-lado * cuanto).toFixed(1)}px`;
		};
		addEventListener('pointermove', mover, { passive: true });
		return () => {
			removeEventListener('pointermove', mover);
			style.insetInline = style.transition = style.willChange = style.translate = '';
		};
	};
}
