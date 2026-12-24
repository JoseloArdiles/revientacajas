// Lo que hay en el Cuaderno (P20, plan 4.9.5). No se escribe aparte: sale del mismo contenido que se juega. Los
// apuntes son las frases con las que se corrigen las ideas equivocadas, los artículos son las fichas del Escribano
// y las láminas, las del plan del Jefe.
import type { Indice, SeccionDelLibro } from '#lib/nucleo/indice.ts';
import type {
	Ejemplo,
	FichaError,
	IdeaARevisar,
	Parada,
	Termino,
	VistaLlave
} from '#lib/nucleo/motor.ts';
import { sinMarcas } from '#lib/textos.ts';

export const SECCIONES = {
	apuntes: 'Apuntes',
	glosario: 'Glosario',
	laminas: 'Láminas',
	articulos: 'Artículos del Escribano',
	ideas: 'Ideas a revisar',
	sellos: 'Sellos'
} as const;
export type Seccion = keyof typeof SECCIONES;
export const esSeccion = (texto: string): texto is Seccion => texto in SECCIONES;

/** Lo que se usa del archivo de un distrito. */
export interface DistritoLeido {
	retos: { conceptos: string[]; nivel: string; pistas?: { ejemplo?: Ejemplo }[] }[];
	malentendidos?: { id: string; concepto: string; cuaderno: string }[];
	escribano?: FichaError[];
	plan?: { pantallas: { bloques: { tipo: string; guion?: string }[] }[] };
	laminas?: { guiones: { id: string; titulo: string }[] };
}

/** Un renglón de la lista, con todo lo que hace falta para pintar su hoja. */
export type Hoja = {
	id: string;
	/** Con marcas del contenido. */
	titulo: string;
	/** Dónde se puede encontrar algo: el título, la definición, el código... */
	busca: string;
	libro?: SeccionDelLibro;
} & (
	| { seccion: 'apuntes'; llave: VistaLlave; frases: string[]; ejemplo?: Ejemplo }
	| { seccion: 'glosario'; termino: Termino }
	| { seccion: 'laminas'; parada: Parada }
	| { seccion: 'articulos'; ficha: FichaError }
	| { seccion: 'ideas'; idea: IdeaARevisar; concepto?: string }
);

export interface Fuentes {
	indice: Indice;
	/** Los distritos a los que ya se ha llegado, con su parada. */
	distritos: { parada: Parada; terminada: boolean; datos: DistritoLeido }[];
	llaves: VistaLlave[];
	terminos: Termino[];
	ideas: IdeaARevisar[];
}

/** Sin tildes ni mayúsculas: «prestamo» encuentra «préstamo». La ñ se queda: «año» no es «ano». */
export const llano = (texto: string): string =>
	texto
		.toLocaleLowerCase('es')
		.normalize('NFD')
		.replace(/(?<!n)[\u0300-\u036f]|(?<=n)[\u0300-\u0302\u0304-\u036f]/g, '')
		.normalize('NFC');

export function hojas({ indice, distritos, llaves, terminos, ideas }: Fuentes): Hoja[] {
	const libro = (id: string | undefined) => indice.libro.find((s) => s.id === id);
	const frasesDe = new Map<string, string[]>();
	const conceptoDe = new Map<string, string>();
	const ejemploDe = new Map<string, Ejemplo>();
	const fichas = new Map<string, FichaError>();
	const laminas: Hoja[] = [];

	for (const { parada, terminada, datos } of distritos) {
		for (const { id, concepto, cuaderno } of datos.malentendidos ?? []) {
			conceptoDe.set(id, concepto);
			const suyas = frasesDe.get(concepto) ?? [];
			// Un mismo malentendido puede venir en varios distritos.
			if (!suyas.includes(cuaderno)) frasesDe.set(concepto, [...suyas, cuaderno]);
		}
		// El de la rueda más fácil que tenga uno: es un programa parecido, nunca el de la rueda.
		for (const reto of datos.retos.toSorted((a, b) => a.nivel.localeCompare(b.nivel))) {
			const ejemplo = reto.pistas?.find((p) => p.ejemplo)?.ejemplo;
			const concepto = reto.conceptos[0];
			if (ejemplo && concepto && !ejemploDe.has(concepto)) ejemploDe.set(concepto, ejemplo);
		}
		for (const ficha of datos.escribano ?? []) fichas.set(ficha.codigo, ficha);

		// Las que salen al explicar un reto cuentan su solución: hasta terminar la parada, solo las del plan.
		const delPlan = new Set(
			datos.plan?.pantallas.flatMap((p) => p.bloques.flatMap((b) => b.guion ?? [])) ?? []
		);
		for (const { id, titulo } of datos.laminas?.guiones ?? []) {
			// Una misma lámina puede venir en varios archivos: en las dos salas del Archivo, por ejemplo.
			if (laminas.some((l) => l.id === id)) continue;
			if (terminada || delPlan.has(id)) laminas.push({ seccion: 'laminas', id, titulo, busca: titulo, parada });
		}
	}

	const apuntes = llaves
		.filter((ll) => ll.talla !== 'en_bruto')
		.map((llave): Hoja => {
			const frases = frasesDe.get(llave.concepto) ?? [];
			return {
				seccion: 'apuntes',
				id: llave.concepto,
				titulo: llave.nombre,
				busca: [llave.nombre, llave.llave, ...frases].join(' '),
				libro: libro(indice.conceptos.find((c) => c.id === llave.concepto)?.libro),
				llave,
				frases,
				ejemplo: ejemploDe.get(llave.concepto)
			};
		});
	const glosario = terminos
		.toSorted((a, b) => a.termino.localeCompare(b.termino, 'es'))
		.map(
			(termino): Hoja => ({
				seccion: 'glosario',
				id: termino.id,
				titulo: termino.termino,
				busca: [termino.termino, termino.original, termino.metafora, termino.definicion].join(' '),
				libro: libro(termino.libro),
				termino
			})
		);
	const articulos = [...fichas.values()]
		.toSorted((a, b) => a.codigo.localeCompare(b.codigo))
		.map(
			(ficha): Hoja => ({
				seccion: 'articulos',
				id: ficha.codigo,
				titulo: ficha.titulo,
				busca: [ficha.codigo, ficha.titulo, ficha.articulo].join(' '),
				libro: libro(ficha.libro),
				ficha
			})
		);
	const aRevisar = ideas.flatMap((idea): Hoja[] =>
		idea.texto
			? [
					{
						seccion: 'ideas',
						id: idea.malentendido,
						titulo: idea.texto,
						busca: idea.texto,
						idea,
						concepto: conceptoDe.get(idea.malentendido)
					}
				]
			: []
	);
	return [...apuntes, ...glosario, ...laminas, ...articulos, ...aRevisar].map((h) => ({
		...h,
		busca: llano(sinMarcas(h.busca))
	}));
}

/** Busca en todo el Cuaderno a la vez. Tienen que estar todas las palabras, en cualquier orden. */
export function buscar(todas: Hoja[], texto: string): Hoja[] {
	const palabras = llano(texto).split(/\s+/).filter(Boolean);
	return palabras.length === 0 ? [] : todas.filter((h) => palabras.every((p) => h.busca.includes(p)));
}
