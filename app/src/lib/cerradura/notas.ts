// El mensaje de `rustc`, línea a línea, con sus notas a lápiz: qué trozo traduce cada una y de qué línea del programa
// habla.
import type { ErrorRustc } from '#lib/nucleo/motor.ts';
import { flecha, type Donde } from './senales.ts';

export interface NotaDeRustc {
	texto: string;
	/** Las líneas del mensaje que traduce, contando desde 0. La nota va debajo de la primera. */
	lineas: readonly number[];
	/** La línea del programa de la que habla. */
	donde?: Donde;
}

export interface LineaDeRustc {
	texto: string;
	clase: string;
	/** Si es una flecha `-->`, a dónde apunta. */
	flecha?: Donde;
	/** Las notas que van debajo, por su puesto en la lista. */
	notas: readonly number[];
}

export function leerMensaje({ texto = '', partes = [], linea }: ErrorRustc): {
	lineas: LineaDeRustc[];
	notas: NotaDeRustc[];
} {
	const trozos = texto.split('\n');
	const principio: number[] = [];
	trozos.reduce((desde, trozo) => (principio.push(desde), desde + trozo.length + 1), 0);
	const donde = (en: number) => principio.findLastIndex((desde) => desde <= en);

	const suyo = trozos.map(flecha).find((f) => f) ?? { archivo: 'src/main.rs', linea };
	const notas = partes
		.flatMap((p) => {
			if (!p.traduccion || p.en === undefined) return [];
			const primera = donde(p.en);
			const ultima = donde(p.en + Math.max(0, p.original.length - 1));
			const lineas = Array.from({ length: ultima - primera + 1 }, (_, i) => primera + i);
			// Una marca señala algo de la línea que tiene encima: también es suya.
			if (p.linea !== undefined) {
				const arriba = trozos.slice(0, primera).findLastIndex((t) => new RegExp(`^\\s*${p.linea}\\s*\\|`).test(t));
				if (arriba >= 0 && marcasEntre(trozos, arriba, primera)) lineas.unshift(arriba);
			}
			const en = p.linea === undefined ? undefined : { archivo: p.archivo ?? suyo.archivo, linea: p.linea };
			// Lo que dice el mensaje entero es de la línea del error.
			return [{ texto: p.traduccion, primera, lineas, donde: en ?? (p.clase === 'Mensaje' ? suyo : undefined) }];
		})
		// De arriba abajo: los números dicen en qué orden se lee.
		.sort((a, b) => a.primera - b.primera);
	return {
		lineas: trozos.map((trozo, i) => ({
			texto: trozo,
			clase: claseDe(trozo),
			flecha: flecha(trozo),
			notas: notas.flatMap((n, cual) => (n.primera === i ? [cual] : []))
		})),
		notas: notas.map(({ texto, lineas, donde }) => ({ texto, lineas, donde }))
	};
}

/** Entre la línea del programa y la marca solo puede haber otras marcas. */
const marcasEntre = (trozos: readonly string[], desde: number, hasta: number) =>
	trozos.slice(desde + 1, hasta).every((t) => /^\s*\|/.test(t));

function claseDe(linea: string): string {
	if (/^error/.test(linea)) return 'grave';
	if (/^warning/.test(linea)) return 'leve';
	if (/^(help|note)/.test(linea)) return 'ayuda';
	// Las marcas: `^^^` es donde está el problema; `---`, lo que tiene que ver.
	if (/^\s*\|.*\^/.test(linea)) return 'marca';
	return '';
}
