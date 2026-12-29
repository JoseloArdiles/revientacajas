// Lo que sugiere el autocompletado del editor, si se enciende (Ajustes, El taller): las palabras clave de Rust y los
// nombres que ya hay escritos en el propio archivo. Nada que haya que analizar: quien aprende sigue escribiendo.

/** Las de Rust 2024. */
export const PALABRAS_CLAVE: readonly string[] = (
	'as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move ' +
	'mut pub ref return self Self static struct super trait true type unsafe use where while'
).split(' ');

export const UNA_PALABRA = /[\p{L}_][\p{L}\p{N}_]*/gu;

/** Los comentarios y los textos no son nombres. Un `'a` tampoco es un texto: solo se quitan los de una letra. */
const SIN_NOMBRES = /\/\/.*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'/g;

/** Los nombres escritos en el archivo, una vez cada uno. `cursor`: la palabra que se está tecleando no cuenta. */
export function nombresDe(texto: string, cursor = -1): string[] {
	const limpio = texto.replace(SIN_NOMBRES, (t) => ' '.repeat(t.length));
	const nombres = new Set<string>();
	for (const { 0: nombre, index } of limpio.matchAll(UNA_PALABRA)) {
		const encima = cursor >= index && cursor <= index + nombre.length;
		if (!encima && nombre.length > 2 && !PALABRAS_CLAVE.includes(nombre)) nombres.add(nombre);
	}
	return [...nombres].sort((a, b) => a.localeCompare(b));
}
