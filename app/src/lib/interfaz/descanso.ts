// La sugerencia de hacer una pausa (plan 3.12.7): una vez por sesión, en un aviso que no corta nada.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { avisos } from './avisos.svelte.ts';

/** Los minutos jugados desde que se abrió el juego. Con la pestaña detrás de otra, no cuentan. */
let minutos = 0;
let sugerida = false;

/** Se llama al entrar a jugar. Devuelve lo que lo para. */
export function vigilarDescanso(): () => void {
	const reloj = setInterval(() => {
		if (document.visibilityState !== 'visible') return;
		minutos++;
		const { pausa } = ajustes.valores;
		if (sugerida || pausa === 0 || minutos < pausa) return;
		sugerida = true;
		avisos.poner({ tipo: 'informacion', titulo: 'Buen momento para descansar', texto: 'Todo queda guardado.' });
	}, 60_000);
	return () => clearInterval(reloj);
}
