// La base de datos del navegador (IndexedDB): lo que no cabe en `localStorage` o no se puede perder.
//
// Un solo cajón con claves de texto, como `partidas/p-3f9a1c2e`. `idb-keyval` lo abre y da promesas en
// lugar de eventos; lo demás es IndexedDB de siempre.
import { createStore, promisifyRequest } from 'idb-keyval';

const cajon = createStore('revientacajas', 'juego');

/** Espera a que termine una petición de IndexedDB. */
export const pedir = promisifyRequest;

/**
 * Hace `trabajo` en una sola transacción: o se guarda todo o no se guarda nada, y ninguna otra pestaña
 * puede colarse en medio. Dentro solo se puede esperar a peticiones de este cajón: si se espera a otra
 * cosa (una descarga, un temporizador), el navegador da la transacción por terminada.
 */
export function transaccion<T>(
	modo: IDBTransactionMode,
	trabajo: (cajon: IDBObjectStore) => T | Promise<T>
): Promise<T> {
	return cajon(modo, async (almacen) => {
		const cerrada = promisifyRequest(almacen.transaction);
		// Si `trabajo` falla, el error que importa es el suyo.
		cerrada.catch(() => {});
		try {
			const resultado = await trabajo(almacen);
			// Que esté guardado de verdad antes de decir que lo está.
			await cerrada;
			return resultado;
		} catch (e) {
			try {
				almacen.transaction.abort();
			} catch {
				// Ya estaba terminada.
			}
			throw e;
		}
	});
}

/** Lo que hay bajo un prefijo, como `partidas/`: pares de clave (sin el prefijo) y valor. */
export async function bajo<T>(cajon: IDBObjectStore, prefijo: string): Promise<[string, T][]> {
	const rango = IDBKeyRange.bound(prefijo, `${prefijo}\uffff`);
	const [claves, valores] = await Promise.all([
		pedir(cajon.getAllKeys(rango)),
		pedir<T[]>(cajon.getAll(rango))
	]);
	return claves.map((clave, i) => [String(clave).slice(prefijo.length), valores[i]!]);
}
