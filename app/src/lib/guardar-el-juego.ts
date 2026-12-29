// «Guardar el juego en este equipo» (plan 5.14.2 y 6.11.1): baja de una vez el arte y el sonido, para jugar sin conexión a
// cualquier parada. La interfaz y los textos no están aquí: los guarda el service worker en cuanto se instala.
//
// No se baja todo lo publicado, que está en dos formatos y en dos densidades, sino lo que va a pedir este navegador. Y lo
// que ya está en la caché, porque se ha visitado o porque se empezó otro día, no se pide otra vez.
//
// Este módulo solo lo carga su botón, en Ajustes: nada de esto pesa en la portada.
import type { AjustesDeSonido } from './audio/ajustes-sonido.ts';
import { elegirFormato } from './audio/formato.ts';
import { MANIFIESTO } from './audio/manifiesto.ts';
import { porCapas } from './audio/musica.ts';
import { PESOS } from './audio/pesos.ts';
import type { Archivos, Formato as FormatoDeSonido } from './audio/tipos.ts';
import { guardable, RECURSOS } from './cache-de-recursos.ts';
import {
	cargarManifiesto,
	elegirEscala,
	partituraDe,
	RENDERS,
	urls,
	type Escala,
	type Formato as FormatoDeImagen,
	type Manifiesto as ManifiestoDelArte,
	type TipoDeCaja
} from './caja/apertura.ts';

export interface Archivo {
	ruta: string;
	bytes: number;
}

// ---------------------------------------------------------------------------------------------
// Qué archivos hacen falta
// ---------------------------------------------------------------------------------------------

/** De lo que depende qué archivos pide el juego en este navegador. */
export interface Equipo {
	imagen: FormatoDeImagen;
	escala: Escala;
	sonido: FormatoDeSonido;
	ajustes: AjustesDeSonido;
	/** Los GB de memoria, si el navegador lo dice. */
	memoria?: number;
}

/** Una imagen AVIF de 2 × 2, transparente como las de las cajas y hecha igual (`arte/scripts/convertir.py`). */
const AVIF =
	'AAAAIGZ0eXBhdmlmAAAAAGF2aWZtaWYxbWlhZk1BMUIAAAGGbWV0YQAAAAAAAAAhaGRscgAAAAAAAAAAcGljdAAAAAAAAAAAAAAA' +
	'AAAAAAAOcGl0bQAAAAAAAQAAACxpbG9jAAAAAEQAAAIAAQAAAAEAAAHCAAAAIQACAAAAAQAAAa4AAAAUAAAAQmlpbmYAAAAAAAIA' +
	'AAAaaW5mZQIAAAAAAQAAYXYwMUNvbG9yAAAAABppbmZlAgAAAAACAABhdjAxQWxwaGEAAAAAGmlyZWYAAAAAAAAADmF1eGwAAgAB' +
	'AAEAAADDaXBycAAAAJ1pcGNvAAAAFGlzcGUAAAAAAAAAAgAAAAIAAAAQcGl4aQAAAAADCAgIAAAADGF2MUOBAAwAAAAAE2NvbHJu' +
	'Y2x4AAEADQAGgAAAAA5waXhpAAAAAAEIAAAADGF2MUOBABwAAAAAOGF1eEMAAAAAdXJuOm1wZWc6bXBlZ0I6Y2ljcDpzeXN0ZW1z' +
	'OmF1eGlsaWFyeTphbHBoYQAAAAAeaXBtYQAAAAAAAAACAAEEAQKDBAACBAEFhgcAAAA9bWRhdBIACgQYADZVMgoXAAABAAF1VFZg' +
	'EgAKCBgANsgIaDQgMhMYh4eGIYAAaQAAAABIVM2GMKF7';

/** AVIF si el navegador lo descodifica y, si no, WebP: lo mismo que acaba haciendo la apertura (`preparar`). */
async function elegirImagen(): Promise<FormatoDeImagen> {
	try {
		const datos = Uint8Array.from(atob(AVIF), (letra) => letra.charCodeAt(0));
		(await createImageBitmap(new Blob([datos], { type: 'image/avif' }))).close();
		return 'avif';
	} catch {
		return 'webp';
	}
}

export async function esteEquipo(ajustes: AjustesDeSonido): Promise<Equipo> {
	const [imagen, sonido] = await Promise.all([
		elegirImagen(),
		elegirFormato(new OfflineAudioContext(1, 1, 48_000))
	]);
	const { deviceMemory: memoria } = navigator as Navigator & { deviceMemory?: number };
	return { imagen, escala: elegirEscala(), sonido, ajustes, memoria };
}

/** Las imágenes de una caja, de noche y de día. */
export function delArte(
	tipo: TipoDeCaja,
	{ base, frontal }: { base: string; frontal: string },
	{ recursos }: ManifiestoDelArte,
	{ imagen, escala }: Pick<Equipo, 'imagen' | 'escala'>
): Archivo[] {
	// Entera solo se abre la del distrito (`AlAbrirla.svelte`), y su versión corta sale de los mismos fotogramas.
	const { secuencia } = partituraDe(tipo, tipo === 'distrito' ? 'completa' : 'corta');
	const archivos: Archivo[] = [];
	const poner = (nombre: string, escalas: readonly Escala[]) => {
		const recurso = recursos[nombre];
		if (!recurso) return;
		for (const modo of ['noche', 'dia'] as const) {
			for (const cual of escalas) {
				const rutas = urls(base, recurso, modo, cual, imagen);
				// El manifiesto da el peso de todos juntos: a cada uno, su parte.
				const bytes = recurso.modos[modo][cual][imagen].bytes / rutas.length;
				archivos.push(...rutas.map((ruta) => ({ ruta, bytes })));
			}
		}
	};
	// La caja cerrada va en un `<picture>`, y su densidad la elige cada navegador a su manera. Son 50 KB: las dos.
	poner(frontal, ['1x', '2x']);
	poner(secuencia, [escala]);
	return archivos;
}

/** Los sonidos: los efectos, los del dial, y lo que suena en cada lugar. */
export function delSonido(
	{ sonido, ajustes, memoria }: Pick<Equipo, 'sonido' | 'ajustes' | 'memoria'>,
	{ paquetes, dial, lugares } = MANIFIESTO,
	pesos = PESOS
): Archivo[] {
	const todos: (Archivos | undefined)[] = [...paquetes.map((p) => p.archivos), dial?.archivos];
	for (const { ambiente, sueltos, musica } of Object.values(lugares)) {
		todos.push(ambiente?.archivos, sueltos?.archivos);
		// Lo mismo que decide el motor (`motor.ts` y `lugar.ts`): por capas o con una sola pista.
		const { base, armonia, melodia, remate } = musica?.capas ?? {};
		if (porCapas(ajustes, !!(armonia ?? melodia), memoria)) todos.push(base, armonia, melodia);
		else todos.push(musica?.pista ?? base);
		todos.push(remate);
	}
	// El remate es el mismo en todas partes: sale una vez.
	const rutas = new Set(todos.flatMap((archivos) => archivos?.[sonido] ?? []));
	return [...rutas].map((ruta) => ({ ruta, bytes: pesos[ruta] ?? 0 }));
}

/** Todo lo que hace falta en este equipo para jugar sin conexión. */
export async function archivosDelJuego(equipo: Equipo): Promise<Archivo[]> {
	const cajas = Object.entries(RENDERS) as [TipoDeCaja, { base: string; frontal: string }][];
	const arte = await Promise.all(
		cajas.map(async ([tipo, render]) => delArte(tipo, render, await cargarManifiesto(render.base), equipo))
	);
	return [...arte.flat(), ...delSonido(equipo)];
}

/** Los que todavía no están en la caché. */
export async function losQueFaltan(archivos: readonly Archivo[]): Promise<Archivo[]> {
	const cache = await caches.open(RECURSOS);
	const guardados = new Set((await cache.keys()).map(({ url }) => new URL(url).pathname));
	return archivos.filter(({ ruta }) => !guardados.has(ruta));
}

export const peso = (archivos: readonly Archivo[]): number => archivos.reduce((suma, a) => suma + a.bytes, 0);

const MEGAS = new Intl.NumberFormat('es-ES', { maximumFractionDigits: 1 });

/** «12,4». Si falta algo, por poco que sea, no dice cero. */
export const megas = (bytes: number): string =>
	MEGAS.format(bytes > 0 ? Math.max(0.1, bytes / 1024 ** 2) : 0);

// ---------------------------------------------------------------------------------------------
// Bajarlos
// ---------------------------------------------------------------------------------------------

/** Cuántos se piden a la vez: todos de golpe dejarían sin red a quien sigue jugando. */
const A_LA_VEZ = 4;

/** Cómo ha acabado. Con `fallos` ha llegado hasta el final, pero alguno no se ha podido traer. */
export type Final = 'entero' | 'parado' | 'sin-red' | 'sin-espacio' | 'fallos';

/** Trae un archivo y lo deja en la caché. Si no puede, falla. */
export type Traer = (ruta: string, senal: AbortSignal) => Promise<void>;

const traerYGuardar: Traer = async (ruta, senal) => {
	const respuesta = await fetch(ruta, { signal: senal, priority: 'low' });
	if (!guardable(respuesta)) throw new Error(`${ruta}: ${respuesta.status}`);
	const cache = await caches.open(RECURSOS);
	// Al pasar por el service worker ya se ha quedado una copia. Si no le ha cabido, no lo dice: se intenta otra vez aquí, y
	// el error que salga dice por qué no.
	if (await cache.match(ruta)) await respuesta.body?.cancel();
	else await cache.put(ruta, respuesta);
};

/**
 * Baja esos archivos, unos pocos a la vez. Uno que falla no para a los demás; quedarse sin sitio o sin red, sí. Sin red es
 * que lo diga el navegador, o que varios seguidos no lleguen ni a contestar: uno solo puede ser mala suerte.
 */
export async function bajar(
	archivos: readonly Archivo[],
	senal: AbortSignal,
	alLlegar: (archivo: Archivo) => void,
	traer: Traer = traerYGuardar,
	hayRed: () => boolean = () => navigator.onLine
): Promise<Final> {
	const cola = [...archivos];
	let fallos = 0;
	let seguidos = 0;
	let corte: Final | undefined;
	const seguir = async () => {
		while (!corte && !senal.aborted) {
			const archivo = cola.shift();
			if (!archivo) return;
			try {
				await traer(archivo.ruta, senal);
				seguidos = 0;
				alLlegar(archivo);
			} catch (e) {
				if (senal.aborted) return;
				fallos++;
				if (e instanceof DOMException && e.name === 'QuotaExceededError') corte = 'sin-espacio';
				// `fetch` falla con un `TypeError` cuando no hay respuesta, en todos los navegadores.
				else if (e instanceof TypeError && (++seguidos >= A_LA_VEZ || !hayRed())) corte = 'sin-red';
			}
		}
	};
	await Promise.all(Array.from({ length: A_LA_VEZ }, seguir));
	if (senal.aborted) return 'parado';
	return corte ?? (fallos > 0 ? 'fallos' : 'entero');
}

/** Los bytes que le quedan al juego en este navegador. Si no lo dice, se prueba y ya se verá. */
export async function hueco(): Promise<number> {
	const { quota, usage } = (await navigator.storage?.estimate?.()) ?? {};
	return quota === undefined ? Infinity : quota - (usage ?? 0);
}

/**
 * Espera a que el service worker haya guardado su parte, la interfaz y los textos: sin ella, el arte y el sonido no sirven
 * de nada. Si algo ha fallado no llega nunca; por eso hay un tope, en milisegundos.
 */
export const preparado = (tope = 30_000): Promise<boolean> =>
	Promise.race([
		navigator.serviceWorker.ready.then(() => true),
		new Promise<boolean>((listo) => setTimeout(() => listo(false), tope))
	]);
