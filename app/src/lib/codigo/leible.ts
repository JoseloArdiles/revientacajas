// Prepara el código estático de `CodigoLeible`: líneas, trozos resaltados y huecos (plan 6.5.9).
//
// Usa la misma gramática que el editor (`@lezer/rust`) y el mismo resaltador (`resaltado.ts`),
// pero sin CodeMirror: solo el analizador de Lezer, que es mucho más ligero.

import { highlightTree } from '@lezer/highlight';
import { parser } from '@lezer/rust';
import { leerMarcadores } from './marcadores.ts';
import { resaltador } from './resaltado.ts';

/** Un trozo de una línea: texto con su clase de resaltado, un hueco o texto de una zona editable. */
export type Trozo =
	| { tipo: 'texto'; texto: string; clase: string; zona: boolean }
	| { tipo: 'hueco'; id: string; numero: number };

export interface LineaLeible {
	numero: number;
	trozos: Trozo[];
}

/** Cuántos huecos hay y las líneas ya troceadas. */
export interface CodigoPreparado {
	lineas: LineaLeible[];
	huecos: { id: string; numero: number; linea: number }[];
}

// Para analizar el código, cada hueco se sustituye por un identificador cualquiera: así la
// gramática ve Rust válido (un hueco puede ser un tipo, una expresión o un patrón, y un
// identificador vale en los tres sitios). Ese texto nunca se pinta: en su lugar va el `<input>`.
const RELLENO = 'hueco';

export function prepararCodigo(codigo: string): CodigoPreparado {
	// 1. Texto para el analizador y, para cada posición, si es un hueco o una zona.
	let texto = '';
	const huecoEn = new Map<number, string>(); // posición donde empieza el relleno → id del hueco
	const enZona: boolean[] = [];
	// Los saltos de línea de Windows se cuentan como uno solo, igual que hacen `rustc` y CodeMirror.
	for (const pieza of leerMarcadores(codigo.replace(/\r\n?/g, '\n'))) {
		if (pieza.tipo === 'hueco') {
			huecoEn.set(texto.length, pieza.id);
			texto += RELLENO;
			for (let i = 0; i < RELLENO.length; i++) enZona.push(false);
		} else {
			const zona = pieza.tipo === 'zona';
			texto += pieza.texto;
			for (let i = 0; i < pieza.texto.length; i++) enZona.push(zona);
		}
	}

	// 2. Clase de resaltado de cada posición. El código de un reto tiene como mucho 60 líneas de
	// 72 columnas: una lista con una entrada por carácter es lo más sencillo y sobra de rápido.
	const clases: string[] = new Array<string>(texto.length).fill('');
	highlightTree(parser.parse(texto), resaltador, (desde, hasta, clase) => {
		for (let i = desde; i < hasta; i++) clases[i] = clase;
	});

	// 3. Recorrer el texto agrupando caracteres seguidos con la misma clase, cortando en cada
	// salto de línea y poniendo cada hueco en su sitio.
	const lineas: LineaLeible[] = [{ numero: 1, trozos: [] }];
	const huecos: CodigoPreparado['huecos'] = [];
	let actual = lineas[0]!;
	let i = 0;
	while (i < texto.length) {
		const id = huecoEn.get(i);
		if (id !== undefined) {
			const numero = huecos.length + 1;
			huecos.push({ id, numero, linea: actual.numero });
			actual.trozos.push({ tipo: 'hueco', id, numero });
			i += RELLENO.length;
			continue;
		}
		if (texto[i] === '\n') {
			actual = { numero: actual.numero + 1, trozos: [] };
			lineas.push(actual);
			i += 1;
			continue;
		}
		const clase = clases[i] ?? '';
		const zona = enZona[i] ?? false;
		let fin = i + 1;
		while (
			fin < texto.length &&
			texto[fin] !== '\n' &&
			!huecoEn.has(fin) &&
			clases[fin] === clase &&
			enZona[fin] === zona
		) {
			fin += 1;
		}
		actual.trozos.push({ tipo: 'texto', texto: texto.slice(i, fin), clase, zona });
		i = fin;
	}
	// Un salto de línea al final no crea una línea vacía más: `rustc` tampoco la cuenta.
	if (lineas.length > 1 && lineas[lineas.length - 1]!.trozos.length === 0) lineas.pop();
	return { lineas, huecos };
}

/** Unas letras del código que son algo de fuera: una variable y sus casilleros en la lámina. */
export interface Nombre {
	linea: number;
	/** Desde 1, en letras. */
	columna: number;
	largo: number;
	casilleros: string[];
}

/** Un trozo que, si es uno de esos nombres, sabe de qué casilleros es. */
export type TrozoConNombre = Trozo & { casilleros?: string[] };

/** Corta los trozos de una línea para que cada nombre quede en el suyo. */
export function ponerNombres({ numero, trozos }: LineaLeible, nombres: readonly Nombre[]): TrozoConNombre[] {
	const suyos = nombres.filter((n) => n.linea === numero).sort((a, b) => a.columna - b.columna);
	if (suyos.length === 0) return trozos;
	const salida: TrozoConNombre[] = [];
	let columna = 1;
	for (const trozo of trozos) {
		if (trozo.tipo === 'hueco') {
			salida.push(trozo);
			continue;
		}
		const letras = [...trozo.texto];
		let desde = 0;
		const cortar = (hasta: number, casilleros?: string[]) => {
			const texto = letras.slice(desde, hasta).join('');
			if (texto) salida.push({ ...trozo, texto, casilleros });
			desde = Math.max(desde, hasta);
		};
		for (const nombre of suyos) {
			const empieza = nombre.columna - columna;
			if (empieza < desde || empieza + nombre.largo > letras.length) continue;
			cortar(empieza);
			cortar(empieza + nombre.largo, nombre.casilleros);
		}
		cortar(letras.length);
		columna += letras.length;
	}
	return salida;
}
