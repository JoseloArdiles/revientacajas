// Los marcadores del código de los retos (plan maestro 6.6.3, decisión D4 del motor de retos):
//
// - `@@id@@` es un **hueco** vacío: `CodigoLeible` pone ahí un `<input>`.
// - `@@id:texto inicial@@` es una **zona editable** con contenido: `EditorRust` solo deja escribir
//   dentro de ella.
//
// `@@` nunca es Rust válido, así que no hay forma de confundir un marcador con código. Este módulo
// no importa nada: lo usan tanto `CodigoLeible` como `EditorRust`.

/** Un trozo del código ya leído: texto normal, un hueco o una zona editable. */
export type Pieza =
	| { tipo: 'texto'; texto: string }
	| { tipo: 'hueco'; id: string }
	| { tipo: 'zona'; id: string; texto: string };

/** Una zona del editor en el texto limpio, en unidades UTF-16 (las de CodeMirror). */
export interface Zona {
	id: string;
	desde: number;
	hasta: number;
}

// El identificador va en ASCII, como los del resto del contenido. El texto inicial puede tener
// cualquier cosa (incluso saltos de línea) salvo `@@`; `*?` hace que termine en el primer `@@`.
const MARCADOR = /@@([A-Za-z0-9_-]+)(?::([\s\S]*?))?@@/g;

/** Error de un marcador mal escrito, con un mensaje que se entiende sin mirar el código fuente. */
export class ErrorMarcador extends Error {
	override name = 'ErrorMarcador';
}

/**
 * Parte el código en piezas. Falla si un identificador se repite o si queda un `@@` suelto
 * (un marcador sin cerrar), porque entonces el reto no se podría evaluar.
 */
export function leerMarcadores(codigo: string): Pieza[] {
	const piezas: Pieza[] = [];
	const vistos = new Set<string>();
	let ultimo = 0;
	for (const m of codigo.matchAll(MARCADOR)) {
		const inicio = m.index;
		const antes = codigo.slice(ultimo, inicio);
		if (antes.includes('@@')) {
			throw new ErrorMarcador(`Hay un «@@» sin cerrar antes de la posición ${inicio}.`);
		}
		if (antes) piezas.push({ tipo: 'texto', texto: antes });
		const id = m[1] ?? '';
		if (vistos.has(id)) {
			throw new ErrorMarcador(`El marcador «${id}» aparece dos veces.`);
		}
		vistos.add(id);
		// `m[2]` es `undefined` cuando no hay «:»: entonces es un hueco. `@@id:@@` es una zona vacía.
		piezas.push(m[2] === undefined ? { tipo: 'hueco', id } : { tipo: 'zona', id, texto: m[2] });
		ultimo = inicio + m[0].length;
	}
	const resto = codigo.slice(ultimo);
	if (resto.includes('@@')) {
		throw new ErrorMarcador('Hay un «@@» sin cerrar al final del código.');
	}
	if (resto) piezas.push({ tipo: 'texto', texto: resto });
	return piezas;
}

/**
 * Para el editor: el texto sin marcadores y dónde queda cada zona. Un hueco (`@@id@@`) se
 * convierte en una zona vacía, porque en el modo «Edición» los huecos largos también se escriben
 * en el editor (plan 6.5.9).
 */
export function textoYZonas(codigo: string): { texto: string; zonas: Zona[] } {
	let texto = '';
	const zonas: Zona[] = [];
	for (const pieza of leerMarcadores(codigo)) {
		if (pieza.tipo === 'texto') {
			texto += pieza.texto;
		} else {
			const contenido = pieza.tipo === 'zona' ? pieza.texto : '';
			zonas.push({ id: pieza.id, desde: texto.length, hasta: texto.length + contenido.length });
			texto += contenido;
		}
	}
	return { texto, zonas };
}

/**
 * El programa completo con los huecos y las zonas rellenos: lo que se compila o se compara con
 * las respuestas aceptadas. Un hueco sin valor queda vacío; una zona sin valor, con su texto inicial.
 */
export function rellenar(codigo: string, valores: Record<string, string>): string {
	return leerMarcadores(codigo)
		.map((pieza) => {
			if (pieza.tipo === 'texto') return pieza.texto;
			return valores[pieza.id] ?? (pieza.tipo === 'zona' ? pieza.texto : '');
		})
		.join('');
}
