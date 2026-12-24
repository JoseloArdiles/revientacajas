// Que un bucle no chasquee al volver a empezar (plan 5.13.5).
//
// El códec guarda cómo suena algo, no su onda exacta: el final de un bucle, ya descodificado, no cae justo donde
// empieza el principio, y ese escalón se oye. Por eso los archivos traen, antes del bucle, un poco de su final. Aquí
// el final se va cambiando por ese trozo, que sí está pegado al principio: la costura desaparece.
import type { Trozo } from './tipos.ts';

/** Lo que dura el cambio, en segundos. Más corto se notaría; más largo no hace falta. */
const CRUCE = 0.03;

/** Lo que se usa de un `AudioBuffer`. */
type Sonido = Pick<AudioBuffer, 'sampleRate' | 'numberOfChannels' | 'getChannelData'>;

/** Une el final del bucle con su principio, en el mismo sonido. Si no hay nada antes del bucle, lo deja como está. */
export function coser(sonido: Sonido, { inicio, duracion }: Trozo): void {
	const principio = Math.round(inicio * sonido.sampleRate);
	const final = Math.round((inicio + duracion) * sonido.sampleRate);
	const n = Math.min(principio, Math.round(CRUCE * sonido.sampleRate));
	for (let canal = 0; canal < sonido.numberOfChannels; canal++) {
		const datos = sonido.getChannelData(canal);
		for (let i = 0; i < n; i++) {
			const cuanto = (i + 1) / n;
			const antes = datos[principio - n + i] ?? 0;
			const sitio = final - n + i;
			datos[sitio] = (datos[sitio] ?? 0) * (1 - cuanto) + antes * cuanto;
		}
	}
}
