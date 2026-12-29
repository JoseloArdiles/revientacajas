// Lo que solo se lee en el Cuaderno (plan 4.9.5): un ejemplo de cada término y de cada error, lo que la metáfora no
// dice y la lámina que lo dibuja. Va en su propio archivo, y se descarga al abrir la primera hoja que lo necesita.
import { unaVez } from '#lib/descargas.ts';
import { leerIndice } from '#lib/nucleo/indice.ts';
import { descargarContenido } from '#lib/nucleo/motor.ts';

export interface Ejemplos {
	/** Por el identificador del término. */
	terminos: Record<string, { ejemplo: string; no_dice?: string; guion?: string } | undefined>;
	/** Un programa al que `rustc` le pone ese error, por su código. */
	errores: Record<string, string | undefined>;
}

export const leerEjemplos = unaVez(async (): Promise<Ejemplos> => {
	const { cuaderno } = await leerIndice();
	if (!cuaderno) return { terminos: {}, errores: {} };
	return JSON.parse(await descargarContenido(cuaderno)) as Ejemplos;
});
