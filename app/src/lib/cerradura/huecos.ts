// Los huecos (T04 y, en los brazos de un `match`, T09) y las zonas que se pueden cambiar (T06) de un programa. El
// núcleo dice entre qué fichas va cada uno, y `CodigoLeible` los pinta donde encuentra `@@h0@@`, `@@h1@@`...
import type { Ficha, Respuesta, VistaCuerpo, VistaHueco } from '#lib/nucleo/motor.ts';

type CuerpoArreglar = Extract<VistaCuerpo, { tipo: 'Arreglar' }>;
type VistaZona = CuerpoArreglar['zonas'][number];

export const idDeHueco = (cual: number): string => `h${cual}`;

/** Los huecos de un reto que los tiene. En un `match`, son los patrones que faltan. */
export function huecosDe(cuerpo: VistaCuerpo): VistaHueco[] | undefined {
	if (cuerpo.tipo === 'Hueco') return cuerpo.huecos;
	return cuerpo.tipo === 'CompletarMatch' ? cuerpo.brazos : undefined;
}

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

/**
 * El programa con las marcas de sus zonas. Si se van a cambiar, cada una es un hueco que ya trae algo escrito;
 * si no, se queda como está, con su contorno.
 */
export function conZonas(
	fichas: readonly Ficha[],
	zonas: readonly VistaZona[],
	seCambian: boolean
): string {
	let texto = '';
	let desde = 0;
	zonas.forEach((zona, cual) => {
		const id = idDeHueco(cual);
		texto += juntar(fichas.slice(desde, zona.desde));
		texto += seCambian ? `@@${id}@@` : `@@${id}:${zona.texto}@@`;
		desde = zona.hasta;
	});
	return texto + juntar(fichas.slice(desde));
}

/**
 * El programa como se ve, para medir sus líneas: cada hueco, con lo que ocupa, y no con su marca. Un hueco crece con
 * lo que se escribe en él, pero nunca baja de cuatro letras (ver `CodigoLeible`).
 */
export const comoSeVe = (marcado: string, anchos: Record<string, number>): string =>
	marcado.replace(/@@(h\d+)(?::([^@]*))?@@/g, (_, id: string, texto?: string) =>
		texto ?? '_'.repeat(Math.max(4, anchos[id] ?? 0))
	);

/** El programa para llevárselo: los huecos, con lo que se haya puesto; los que siguen vacíos, con su raya. */
export const paraCopiar = (marcado: string, valores: Record<string, string>): string =>
	marcado.replace(
		/@@(h\d+)(?::([^@]*))?@@/g,
		(_, id: string, texto?: string) => texto ?? (valores[id] || '____')
	);

const juntar = (fichas: readonly Ficha[]) => fichas.map((f) => f.texto).join('');

/** La línea, desde 1, en la que empieza la ficha número `cual`. */
export const lineaDeFicha = (fichas: readonly Ficha[], cual: number): number =>
	juntar(fichas.slice(0, cual)).split('\n').length;

/** Cada arreglo que se ofrece, en palabras: qué queda en cada línea, una debajo de otra. */
export const arreglosEnPalabras = (
	{ arreglos, zonas }: CuerpoArreglar,
	fichas: readonly Ficha[]
): string[] =>
	arreglos.map((valores) =>
		valores
			.map((valor, i) => {
				const queda = valor.trim() ? `\`${valor}\`` : 'nada';
				const linea = lineaDeFicha(fichas, zonas[i]?.desde ?? 0);
				return valores.length > 1 ? `Línea ${linea}: ${queda}` : queda;
			})
			.join('\n')
	);

/** Con qué empieza cada campo: los huecos, vacíos; las zonas, con lo que ya hay escrito. */
export function alEmpezar(cuerpo: VistaCuerpo): Record<string, string> {
	if (cuerpo.tipo !== 'Arreglar') return {};
	return Object.fromEntries(cuerpo.zonas.map((zona, i) => [idDeHueco(i), zona.texto]));
}

/** Lo que iba en cada campo de una respuesta, o nada si no se contestó en el código. */
export function loProbado(respuesta: Respuesta | null | undefined): Record<string, string> | undefined {
	if (respuesta?.tipo !== 'Huecos' && respuesta?.tipo !== 'Zonas' && respuesta?.tipo !== 'Brazos') return undefined;
	const valores = respuesta.tipo === 'Brazos' ? respuesta.patrones : respuesta.valores;
	return Object.fromEntries(valores.map((valor, i) => [idDeHueco(i), valor]));
}

/** Los valores en el orden de los huecos. Los que faltan, vacíos. */
export const enOrden = (huecos: readonly unknown[], valores: Record<string, string>): string[] =>
	huecos.map((_, i) => valores[idDeHueco(i)] ?? '');
