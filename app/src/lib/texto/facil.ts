// «Lectura fácil» (plan 4.15.6) también cambia los textos: donde hay versión fácil sale esa, y si no, la de siempre. Nunca
// las dos: quien usa un lector de pantalla oiría lo mismo dos veces.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import type { BloquePlan } from '#lib/nucleo/motor.ts';

/** De un texto y su versión fácil, el que toca enseñar. */
export const elQueToca = (normal: string, facil: string | undefined): string =>
	(ajustes.valores.lecturaFacil && facil) || normal;

/**
 * Los bloques de una página del plan: los `Facil` van en lugar de los `Texto`. Cada uno con su puesto, que no cambia al
 * tocar el ajuste: así no se pierde lo que se lleve contestado.
 */
export function bloquesQueTocan(bloques: BloquePlan[]): { bloque: BloquePlan; puesto: number }[] {
	const hayFacil = ajustes.valores.lecturaFacil && bloques.some((b) => b.tipo === 'Facil');
	const sobran = hayFacil ? 'Texto' : 'Facil';
	return bloques.map((bloque, puesto) => ({ bloque, puesto })).filter(({ bloque }) => bloque.tipo !== sobran);
}
