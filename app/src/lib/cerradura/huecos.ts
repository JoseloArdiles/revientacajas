// Los huecos de un programa (T04): el núcleo dice delante de qué ficha va cada uno, y `CodigoLeible` los pinta
// donde encuentra `@@h0@@`, `@@h1@@`...
import type { Ficha, VistaHueco } from '#lib/nucleo/motor.ts';

export const idDeHueco = (cual: number): string => `h${cual}`;

/** El programa con las marcas de sus huecos. */
export function conHuecos(fichas: readonly Ficha[], huecos: readonly VistaHueco[]): string {
	let texto = '';
	for (let i = 0; i <= fichas.length; i++) {
		huecos.forEach((hueco, cual) => {
			if (hueco.antes_de === i) texto += `@@${idDeHueco(cual)}@@`;
		});
		texto += fichas[i]?.texto ?? '';
	}
	return texto;
}

/** Los valores en el orden de los huecos. Los que faltan, vacíos. */
export const enOrden = (huecos: readonly unknown[], valores: Record<string, string>): string[] =>
	huecos.map((_, i) => valores[idDeHueco(i)] ?? '');
