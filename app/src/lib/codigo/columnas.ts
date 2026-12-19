// Conversión de las posiciones de `rustc` a las de CodeMirror (spike S4).
//
// El problema: cada programa cuenta las posiciones con una unidad distinta.
//
// - `rustc --error-format=json` da en cada `span` la línea (`line_start`, desde 1) y la columna
//   (`column_start`, desde 1) contadas en **caracteres Unicode** (puntos de código). Lo hemos
//   comprobado con rustc 1.100.0: en `println!("¿Cuántas monedas quedan en el año? {}", monedass);`
//   la variable `monedass` empieza en la columna 55, y no en la 58 que saldría contando bytes. El
//   `span` también trae `byte_start`, pero cuenta **bytes de UTF-8** desde el principio del archivo:
//   `¿`, `á` y `ñ` ocupan 2 bytes cada una, así que en esa línea el subrayado caería 3 caracteres
//   más a la derecha. Por eso aquí nunca se usa `byte_start` (plan maestro 6.5.9).
// - CodeMirror, como todo JavaScript, cuenta en **unidades UTF-16**. Para el español da igual:
//   `á`, `ñ` o `¿` son un carácter y una unidad. Solo los caracteres de fuera del plano básico
//   (los emoji, por ejemplo) ocupan dos unidades. El contenido de los retos los prohíbe, pero el
//   taller deja escribir lo que sea, así que la conversión los tiene en cuenta igualmente.
//
// Este módulo no importa CodeMirror: así se puede usar (y probar) sin cargar el editor.

/** La parte de un `span` de `rustc --error-format=json` que hace falta para colocar un subrayado. */
export interface TramoRustc {
	line_start: number;
	line_end: number;
	column_start: number;
	column_end: number;
}

/** Una línea del documento: dónde empieza (en unidades UTF-16) y su texto, sin el salto de línea. */
export interface LineaDocumento {
	from: number;
	text: string;
}

/**
 * Lo mínimo que necesitamos de un documento. `Text` de CodeMirror ya lo cumple (`doc.lines` y
 * `doc.line(n)`), y para las pruebas basta un texto partido en líneas (`documentoDeTexto`).
 */
export interface Documento {
	lines: number;
	line(n: number): LineaDocumento;
}

/**
 * Pasa una columna de `rustc` (en caracteres, desde 1) a un desplazamiento dentro de la línea en
 * unidades UTF-16 (desde 0), que es lo que entiende CodeMirror.
 *
 * Si la columna se sale de la línea (pasa, por ejemplo, con un error al final del archivo), se
 * queda en el final de la línea en vez de invadir la siguiente.
 */
export function columnaAUtf16(linea: string, columna: number): number {
	let unidades = 0;
	let caracter = 1;
	// `for...of` recorre la cadena por puntos de código, no por unidades UTF-16: un emoji es una
	// sola vuelta del bucle aunque `ch.length` valga 2. Es justo la cuenta de `rustc`.
	for (const ch of linea) {
		if (caracter >= columna) break;
		unidades += ch.length;
		caracter += 1;
	}
	return unidades;
}

/**
 * La operación inversa: de un desplazamiento UTF-16 dentro de la línea a la columna en caracteres
 * (desde 1). Sirve para la línea de estado («Línea 4, columna 9»), que así cuenta igual que `rustc`.
 */
export function utf16AColumna(linea: string, desplazamiento: number): number {
	let unidades = 0;
	let columna = 1;
	for (const ch of linea) {
		if (unidades >= desplazamiento) break;
		unidades += ch.length;
		columna += 1;
	}
	return columna;
}

/** Limita `n` al intervalo [`min`, `max`]. */
function limitar(n: number, min: number, max: number): number {
	return Math.min(Math.max(n, min), max);
}

/**
 * Convierte un `span` de `rustc` en posiciones absolutas del documento (`desde` y `hasta`, en
 * unidades UTF-16), listas para un diagnóstico de `@codemirror/lint`.
 *
 * Las líneas cuentan igual en los dos lados: `rustc` normaliza `\r\n` a `\n` al leer el archivo y
 * CodeMirror también parte las líneas por `\r\n`, `\r` o `\n`.
 */
export function tramoAPosiciones(
	documento: Documento,
	tramo: TramoRustc
): { desde: number; hasta: number } {
	const lineaInicio = documento.line(limitar(tramo.line_start, 1, documento.lines));
	const lineaFin = documento.line(limitar(tramo.line_end, 1, documento.lines));
	const desde = lineaInicio.from + columnaAUtf16(lineaInicio.text, tramo.column_start);
	const hasta = lineaFin.from + columnaAUtf16(lineaFin.text, tramo.column_end);
	// Un tramo vacío (o al revés) se queda en un punto: lint lo pinta como una marca estrecha.
	return { desde, hasta: Math.max(desde, hasta) };
}

/** Un documento mínimo hecho a partir de un texto, para las pruebas y para quien no use CodeMirror. */
export function documentoDeTexto(texto: string): Documento {
	const lineas = texto.split(/\r\n|\r|\n/);
	const inicios: number[] = [];
	let posicion = 0;
	for (const linea of lineas) {
		inicios.push(posicion);
		// +1 por el salto de línea, que CodeMirror cuenta como una sola posición.
		posicion += linea.length + 1;
	}
	return {
		lines: lineas.length,
		line(n: number): LineaDocumento {
			return { from: inicios[n - 1] ?? 0, text: lineas[n - 1] ?? '' };
		}
	};
}
