// «Lectura fácil» (plan 4.15.6) también cambia los textos: donde hay versión fácil sale esa, y si no, la de siempre. Nunca
// las dos: quien usa un lector de pantalla oiría lo mismo dos veces.
//
// Los textos fáciles de cada parada van en su propio archivo, que solo se descarga con el ajuste puesto. Mientras llega, o
// si no llega, se ve el normal.
import { page } from '$app/state';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { leerIndice } from '#lib/nucleo/indice.ts';
import { descargarContenido, distritosPedidos, type BloquePlan } from '#lib/nucleo/motor.ts';

/** Un archivo, como lo escribe `xtask/src/contenido/facil.rs`. */
interface Archivo {
	retos: Record<string, { enunciado?: string; explicacion?: string } | undefined>;
	/** Los del plan del Jefe, por su página. `puesto`: cuántos bloques de la página tiene delante. */
	plan?: Record<number, { puesto: number; texto: string }[] | undefined>;
}

let retos = $state.raw<Archivo['retos']>({});
/** Por el `id` de su distrito. */
let planes = $state.raw<Record<string, Archivo['plan']>>({});
const pedidos = new Set<string>();

/** Los textos fáciles de un reto, si toca enseñarlos y los hay. */
export const facilesDe = (reto: string) => (ajustes.valores.lecturaFacil ? retos[reto] : undefined);

/**
 * Los bloques de una página del plan: los fáciles van en lugar de los `Texto`. La clave de los demás no cambia al tocar el
 * ajuste: así no se pierde lo que se lleve contestado.
 */
export function bloquesQueTocan(
	bloques: BloquePlan[],
	distrito: string,
	pagina: number
): { bloque: BloquePlan; clave: string }[] {
	const normales = bloques.map((bloque, i) => ({ bloque, clave: `${i}` }));
	const faciles = ajustes.valores.lecturaFacil && planes[distrito]?.[pagina];
	if (!faciles) return normales;
	const queVanEn = (puesto: number) =>
		faciles
			.filter((f) => f.puesto === puesto)
			.map(({ texto }, i) => ({ bloque: { tipo: 'Texto' as const, texto }, clave: `facil ${puesto} ${i}` }));
	return [
		...normales.flatMap((normal, i) => [...queVanEn(i), ...(normal.bloque.tipo === 'Texto' ? [] : [normal])]),
		...queVanEn(bloques.length)
	];
}

/**
 * Con el ajuste puesto, trae los textos fáciles de las paradas que se han descargado y de las que se vayan pidiendo. Se
 * llama al crear un componente, y dura lo que él.
 */
export function seguirLosTextosFaciles(): void {
	$effect(() => {
		if (!ajustes.valores.lecturaFacil) return;
		// Lo que haya fallado se vuelve a pedir en la pantalla siguiente.
		void page.url.pathname;
		traer(new Set(distritosPedidos)).catch((e: unknown) => console.warn('Sin textos fáciles:', e));
	});
}

async function traer(rutas: ReadonlySet<string>): Promise<void> {
	const { distritos, textos_faciles = {} } = await leerIndice();
	const suyos = distritos.filter((d) => d.archivos?.some(({ ruta }) => rutas.has(ruta)));
	await Promise.all(suyos.flatMap(({ id }) => (textos_faciles[id] ?? []).map((ruta) => pedir(id, ruta))));
}

async function pedir(distrito: string, ruta: string): Promise<void> {
	if (pedidos.has(ruta)) return;
	pedidos.add(ruta);
	try {
		const archivo = JSON.parse(await descargarContenido(ruta)) as Archivo;
		retos = { ...retos, ...archivo.retos };
		if (archivo.plan) planes = { ...planes, [distrito]: archivo.plan };
	} catch (e) {
		pedidos.delete(ruta);
		throw e;
	}
}
