// El original en inglés de los términos de un texto: «préstamo (*borrow*)» (plan 3.12.4). Sirve para buscar en internet
// y para reconocerlo en los mensajes de `rustc`.
import type { Bloque, EnLinea } from './marcas.ts';

const aplanar = (piezas: readonly EnLinea[]): EnLinea[] =>
	piezas.flatMap((p) => ('dentro' in p ? [p, ...aplanar(p.dentro)] : [p]));

const deUnBloque = (b: Bloque): EnLinea[] =>
	b.tipo === 'codigo' ? [] : b.tipo === 'lista' ? b.elementos.flat() : b.dentro;

/** ¿Ya sale esa palabra, suelta, en el texto? «Copy» detrás de `Copy` no diría nada. */
function yaSale(texto: string, original: string): boolean {
	const literal = original.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	return new RegExp(`(?<![\\p{L}\\p{N}_])${literal}(?![\\p{L}\\p{N}_])`, 'iu').test(texto);
}

/**
 * Lo que va detrás de cada término: el original, solo la primera vez que sale en el texto, y solo si dice algo que no
 * esté ya escrito.
 */
export function enIngles(
	piezas: readonly (Bloque | EnLinea)[],
	texto: string,
	originalDe: (id: string) => string | undefined
): ReadonlyMap<EnLinea, string> {
	const suyos = new Map<EnLinea, string>();
	const dichos = new Set<string>();
	const seguidas = piezas.flatMap((p) => ('elementos' in p || 'codigo' in p || p.tipo === 'parrafo' ? deUnBloque(p) : [p]));
	for (const pieza of aplanar(seguidas)) {
		if (pieza.tipo !== 'termino') continue;
		const original = originalDe(pieza.id);
		if (!original || dichos.has(original) || yaSale(texto, original)) continue;
		dichos.add(original);
		suyos.set(pieza, original);
	}
	return suyos;
}
