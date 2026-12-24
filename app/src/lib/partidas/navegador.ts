// Las partidas en la web: una ficha por partida en IndexedDB.
//
// Las mismas reglas que en el escritorio (`escritorio/src/partidas.rs`):
//
// 1. Nada se guarda a medias: cada cambio es una transacción.
// 2. No se guarda nada que el núcleo no sepa leer, ni encima de una partida de una versión más nueva.
// 3. Cada 30 minutos de juego se aparta una copia de cómo estaba. Aquí, solo la última.
import { bajo, pedir, transaccion } from '#lib/base.ts';
import { descargar, elegirArchivo } from '#lib/archivos.ts';
import {
	archivo_de_partida,
	cargarWasm,
	examinar_partida,
	importar_partida,
	version_partida,
	type ResumenPartida
} from '#lib/nucleo/motor.ts';
import { MAXIMO_PARTIDAS, type Almacen } from './almacen.ts';

const PARTIDAS = 'partidas/';
const BORRADAS = 'borradas/';
const ENTRE_COPIAS = 30 * 60_000;
const DIA = 24 * 60 * 60_000;
const DIAS_BORRADA = 30;
/** Ninguna partida se acerca: así no se lee entero un archivo enorme elegido sin querer. */
const TAMANO_MAXIMO = 4 * 1024 * 1024;

interface Guardada {
	partida: string;
	/** En milisegundos desde 1970. */
	guardada: number;
}

/** Lo que hay en la base de datos de cada partida. */
interface Ficha extends Guardada {
	copia?: Guardada;
	/** Cómo estaba antes de pasarla a un formato nuevo, según la versión de la que venía. */
	respaldos?: Record<number, string>;
	/** Solo en las borradas: cuándo se borró. */
	borrada?: number;
}

/** De quién es, o por qué no se puede leer. */
function examinar(partida: string): { resumen: ResumenPartida | null; problema: string | null } {
	try {
		return { resumen: examinar_partida(partida), problema: null };
	} catch (e) {
		return { resumen: null, problema: mensaje(e) };
	}
}

const mensaje = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Los errores del navegador vienen en inglés y no dicen qué hacer. */
async function enEspanol<T>(trabajo: Promise<T>): Promise<T> {
	try {
		return await trabajo;
	} catch (e) {
		if (!(e instanceof DOMException)) throw e;
		const sinSitio = e.name === 'QuotaExceededError';
		throw new Error(
			sinSitio
				? 'No queda sitio en este navegador para guardar la partida.'
				: 'Este navegador no deja guardar partidas.',
			{ cause: e }
		);
	}
}

/** Prepara el núcleo, que es quien entiende las partidas, y abre una transacción. */
async function en<T>(
	modo: IDBTransactionMode,
	trabajo: (cajon: IDBObjectStore) => Promise<T>
): Promise<T> {
	await cargarWasm();
	return enEspanol(transaccion(modo, trabajo));
}

const leer = (cajon: IDBObjectStore, clave: string): Promise<Ficha | undefined> =>
	pedir<Ficha | undefined>(cajon.get(clave));

const contar = (cajon: IDBObjectStore): Promise<number> =>
	pedir(cajon.count(IDBKeyRange.bound(PARTIDAS, `${PARTIDAS}\uffff`)));

async function hayHueco(cajon: IDBObjectStore, para: string): Promise<void> {
	if ((await contar(cajon)) >= MAXIMO_PARTIDAS) {
		throw new Error(`Ya hay ${MAXIMO_PARTIDAS} partidas: borra una para ${para} otra.`);
	}
}

/** La ficha con `partida` puesta, después de apartar lo que haga falta de la anterior. */
function conLaNueva(antes: Ficha, partida: string, ahora: number): Ficha {
	const nueva: Ficha = { ...antes, partida, guardada: ahora };
	const { resumen, problema } = examinar(antes.partida);
	if (!resumen) {
		// Una estropeada no merece una copia. Una de una versión más nueva no se toca.
		if (esDeOtraVersion(antes.partida)) throw new Error(problema ?? undefined);
		return nueva;
	}
	if (resumen.version < version_partida()) {
		nueva.respaldos = { [resumen.version]: antes.partida, ...antes.respaldos };
	}
	const desde = ahora - (antes.copia?.guardada ?? 0);
	// Con el reloj atrasado sale negativo: entonces también se copia.
	if (desde < 0 || desde >= ENTRE_COPIAS) {
		nueva.copia = { partida: antes.partida, guardada: ahora };
	}
	return nueva;
}

function esDeOtraVersion(partida: string): boolean {
	try {
		const { version } = JSON.parse(partida) as { version?: unknown };
		return typeof version === 'number' && version > version_partida();
	} catch {
		return false;
	}
}

export const navegador: Almacen = {
	hayAlguna: async () => (await enEspanol(transaccion('readonly', contar))) > 0,

	async lista() {
		const fichas = await en('readonly', (cajon) => bajo<Ficha>(cajon, PARTIDAS));
		return fichas
			.map(([id, ficha]) => ({ id, ...examinar(ficha.partida), guardada: ficha.guardada }))
			.sort((a, b) => b.guardada - a.guardada);
	},

	cargar: (id) =>
		en('readonly', async (cajon) => (await leer(cajon, PARTIDAS + id))?.partida ?? null),

	async guardar(id, partida) {
		await cargarWasm();
		const resumen = examinar_partida(partida);
		if (resumen.id !== id) throw new Error(`Esa partida es «${resumen.id}», no «${id}».`);
		await en('readwrite', async (cajon) => {
			const antes = await leer(cajon, PARTIDAS + id);
			if (!antes) await hayHueco(cajon, 'crear');
			const ahora = Date.now();
			const ficha = antes ? conLaNueva(antes, partida, ahora) : { partida, guardada: ahora };
			cajon.put(ficha, PARTIDAS + id);
		});
	},

	copias: (id) =>
		en('readonly', async (cajon) => {
			const copia = (await leer(cajon, PARTIDAS + id))?.copia;
			if (!copia) return [];
			const { resumen } = examinar(copia.partida);
			return [{ numero: 1, guardada: copia.guardada, resumen }];
		}),

	restaurar: (id, numero) =>
		en('readwrite', async (cajon) => {
			const antes = await leer(cajon, PARTIDAS + id);
			if (!antes?.copia || numero !== 1) throw new Error(`No hay ninguna copia ${numero}.`);
			const { partida } = antes.copia;
			examinar_partida(partida);
			if (esDeOtraVersion(antes.partida)) examinar_partida(antes.partida);
			const ahora = Date.now();
			const ficha: Ficha = { ...antes, partida, guardada: ahora };
			// La de ahora pasa a ser la copia: así también se puede volver de aquí.
			if (examinar(antes.partida).resumen) {
				ficha.copia = { partida: antes.partida, guardada: ahora };
			}
			cajon.put(ficha, PARTIDAS + id);
			return partida;
		}),

	borrar: (id) =>
		en('readwrite', async (cajon) => {
			const ficha = await leer(cajon, PARTIDAS + id);
			if (!ficha) throw new Error('Esa partida ya no está.');
			// Si la misma se había borrado antes, vale la de ahora.
			cajon.put({ ...ficha, borrada: Date.now() }, BORRADAS + id);
			cajon.delete(PARTIDAS + id);
		}),

	borradas: () =>
		en('readwrite', async (cajon) => {
			const ahora = Date.now();
			const quedan = [];
			for (const [id, ficha] of await bajo<Ficha>(cajon, BORRADAS)) {
				// Con una fecha del futuro cuenta como recién borrada: es lo que menos rompe.
				const hace = Math.max(0, ahora - (ficha.borrada ?? ahora));
				if (hace >= DIAS_BORRADA * DIA) {
					cajon.delete(BORRADAS + id);
					continue;
				}
				const { resumen } = examinar(ficha.partida);
				quedan.push({ id, resumen, dias: Math.ceil(DIAS_BORRADA - hace / DIA) });
			}
			return quedan;
		}),

	recuperar: (id) =>
		en('readwrite', async (cajon) => {
			if (await leer(cajon, PARTIDAS + id)) {
				throw new Error('Esa partida ya está entre las tuyas.');
			}
			const ficha = await leer(cajon, BORRADAS + id);
			if (!ficha) throw new Error('Esa partida ya no está entre las borradas.');
			await hayHueco(cajon, 'recuperar');
			delete ficha.borrada;
			cajon.put(ficha, PARTIDAS + id);
			cajon.delete(BORRADAS + id);
		}),

	vaciarBorradas: () =>
		en('readwrite', async (cajon) => {
			const borradas = await bajo<Ficha>(cajon, BORRADAS);
			for (const [id] of borradas) cajon.delete(BORRADAS + id);
			return borradas.length;
		}),

	async exportar(id, nombre) {
		const partida = await navegador.cargar(id);
		if (partida === null) return 'vacio';
		await descargar(nombre, archivo_de_partida(partida));
		return 'guardado';
	},

	async importar() {
		// El archivo se pide lo primero: el navegador solo lo permite justo después de un clic.
		const archivo = await elegirArchivo();
		if (!archivo) return null;
		if (archivo.size > TAMANO_MAXIMO) {
			throw new Error('Este archivo no es una partida de Revientacajas.');
		}
		const [texto] = await Promise.all([archivo.text(), cargarWasm()]);
		return importar_partida(texto);
	}
};

/** ¿Va a guardar este navegador las partidas para siempre? */
export type Permanencia = 'permanente' | 'puede_borrarse' | 'sin_almacenamiento';

/** Mira, sin pedir nada, cómo guarda este navegador (Ajustes, «Estado del guardado»). */
export async function permanencia(): Promise<Permanencia> {
	try {
		await transaccion('readonly', () => undefined);
	} catch {
		return 'sin_almacenamiento';
	}
	const permanente = await navigator.storage?.persisted?.();
	return permanente ? 'permanente' : 'puede_borrarse';
}

/** «Pedir al navegador que guarde la partida». Puede decir que no, o preguntar a quien juega. */
export async function pedirPermanencia(): Promise<Permanencia> {
	await navigator.storage?.persist?.();
	return permanencia();
}
