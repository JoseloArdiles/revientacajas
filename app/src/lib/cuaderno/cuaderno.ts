// Lo que hay en el Cuaderno (P20, plan 4.9.5). No se escribe aparte: sale del mismo contenido que se juega. Los
// apuntes son las frases con las que se corrigen las ideas equivocadas, los artículos son las fichas del Escribano
// y las láminas, las del plan del Jefe.
import type { Indice, SeccionDelLibro } from '#lib/nucleo/indice.ts';
import type {
	Ejemplo,
	ErrorVisto,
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
export const esSeccion = (texto: string): texto is Seccion => Object.hasOwn(SECCIONES, texto);

/** Lo que se usa del archivo de un distrito. */
export interface DistritoLeido {
	retos: { conceptos: string[]; nivel: string; guion?: string; pistas?: { ejemplo?: Ejemplo }[] }[];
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
	| { seccion: 'apuntes'; llave: VistaLlave; frases: string[]; ejemplo?: Ejemplo; lamina?: string }
	| { seccion: 'glosario'; termino: Termino }
	| { seccion: 'laminas'; parada: Parada }
	/** `veces`: cuántas veces se ha jugado una rueda con ese error. */
	| { seccion: 'articulos'; ficha: FichaError; veces: number }
	| { seccion: 'ideas'; idea: IdeaARevisar; concepto?: string }
);

export interface Fuentes {
	indice: Indice;
	/** Los distritos a los que ya se ha llegado, con su parada. */
	distritos: { parada: Parada; terminada: boolean; datos: DistritoLeido }[];
	llaves: VistaLlave[];
	terminos: Termino[];
	ideas: IdeaARevisar[];
	errores: ErrorVisto[];
}

/** Sin tildes ni mayúsculas: «prestamo» encuentra «préstamo». La ñ se queda: «año» no es «ano». */
export const llano = (texto: string): string =>
	texto
		.toLocaleLowerCase('es')
		.normalize('NFD')
		.replace(/(?<!n)[\u0300-\u036f]|(?<=n)[\u0300-\u0302\u0304-\u036f]/g, '')
		.normalize('NFC');

/**
 * Las láminas de un distrito que ya se pueden volver a ver. Las que explican un reto cuentan su solución: hasta terminar
 * la parada están solo las del plan y las de las llaves talladas (`suyas`) que no sean de ninguno.
 */
export function laminasVistas(terminada: boolean, datos: DistritoLeido, suyas: ReadonlySet<string>) {
	const guiones = datos.laminas?.guiones ?? [];
	if (terminada) return guiones;
	const delPlan = new Set(
		datos.plan?.pantallas.flatMap((p) => p.bloques.flatMap((b) => b.guion ?? [])) ?? []
	);
	const deUnReto = new Set(datos.retos.flatMap((r) => r.guion ?? []));
	return guiones.filter(({ id }) => delPlan.has(id) || (suyas.has(id) && !deUnReto.has(id)));
}

/** Las láminas de las llaves talladas. */
export const laminasDeLlaves = (indice: Pick<Indice, 'conceptos'>, llaves: readonly VistaLlave[]): Set<string> => {
	const talladas = new Set(llaves.filter((ll) => ll.talla !== 'en_bruto').map((ll) => ll.concepto));
	return new Set(indice.conceptos.flatMap((c) => (c.guion && talladas.has(c.id) ? [c.guion] : [])));
};

export function hojas({ indice, distritos, llaves, terminos, ideas, errores }: Fuentes): Hoja[] {
	const vistos = new Map(errores.map((e) => [e.codigo, e.veces]));
	const libro = (id: string | undefined) => indice.libro.find((s) => s.id === id);
	const frasesDe = new Map<string, string[]>();
	const conceptoDe = new Map<string, string>();
	const ejemploDe = new Map<string, Ejemplo>();
	const fichas = new Map<string, FichaError>();
	const laminas: Hoja[] = [];
	const deLlaves = laminasDeLlaves(indice, llaves);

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

		for (const { id, titulo } of laminasVistas(terminada, datos, deLlaves)) {
			// Una misma lámina puede venir en varios archivos: en las dos salas del Archivo, por ejemplo.
			if (laminas.some((l) => l.id === id)) continue;
			laminas.push({ seccion: 'laminas', id, titulo, busca: titulo, parada });
		}
	}

	const apuntes = llaves
		.filter((ll) => ll.talla !== 'en_bruto')
		.map((llave): Hoja => {
			const frases = frasesDe.get(llave.concepto) ?? [];
			const concepto = indice.conceptos.find((c) => c.id === llave.concepto);
			return {
				seccion: 'apuntes',
				id: llave.concepto,
				titulo: llave.nombre,
				busca: [llave.nombre, llave.llave, ...frases].join(' '),
				libro: libro(concepto?.libro),
				llave,
				frases,
				ejemplo: ejemploDe.get(llave.concepto),
				lamina: concepto?.guion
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
				ficha,
				veces: vistos.get(ficha.codigo) ?? 0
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
						concepto: idea.concepto ?? conceptoDe.get(idea.malentendido)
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
