// Los errores de un programa, juntos por artículo: el Escribano saca una ficha de cada uno, aunque el mismo
// error salga en varias líneas.
import { lista } from '#lib/textos.ts';

/** Los grupos salen en el orden en el que `rustc` da el primero de cada uno. */
export function porArticulo<T extends { codigo?: string | null }>(errores: readonly T[]): [T, ...T[]][] {
	const grupos = new Map<string, [T, ...T[]]>();
	for (const error of errores) {
		const codigo = error.codigo ?? '';
		const grupo = grupos.get(codigo);
		if (grupo) grupo.push(error);
		else grupos.set(codigo, [error]);
	}
	return [...grupos.values()];
}

/** «Son 2 errores, en las líneas 8 y 9.» Con uno solo no hay nada que decir. */
export function dondeSale(errores: readonly { linea: number }[]): string | undefined {
	if (errores.length < 2) return undefined;
	const lineas = [...new Set(errores.map((e) => e.linea))].map(String);
	return `Son ${errores.length} errores, en ${lineas.length === 1 ? 'la línea' : 'las líneas'} ${lista(lineas)}.`;
}

/**
 * «Artículo E0046: sin el examen completo…», sin el número, para quien lo ha quitado en Ajustes: «Sin el examen
 * completo…». El mensaje original no se toca nunca.
 */
export const sinNumero = (articulo: string): string =>
	articulo.replace(/^Artículo E\d{4}: (`?)(.)/u, (_, codigo: string, letra: string) => codigo + (codigo ? letra : letra.toLocaleUpperCase('es')));
