// Lo que saben de una parada su ficha y su resumen, además de lo que trae la vista de la partida.
import { juego } from '#lib/estado/juego.svelte.ts';
import type { DistritoDelIndice, SeccionDelLibro } from '#lib/nucleo/indice.ts';
import type { Parada, VistaInsignia, VistaLlave, VistaParada, VistaPartida } from '#lib/nucleo/motor.ts';

/** El índice lo trae todo; de esto, el resto de la interfaz no necesita nada. */
type ConMas = DistritoDelIndice & {
	/** La que se gana al terminarla. */
	insignia?: string;
	/** Las que hay que terminar antes. La Línea 1 se bifurca, y no siempre es la de al lado. */
	tras?: Parada[];
};

const distritoDe = (parada: Parada): ConMas | undefined =>
	juego.indice?.distritos.find((d) => d.parada === parada);

/** Sus llaves, como están ahora. Quien las pinte tiene que mirar también `juego.vista`: el motor no avisa. */
export const llavesDe = (parada: Parada): VistaLlave[] =>
	juego.motor.llavero().filter((ll) => ll.parada === parada);

/** Su insignia. `undefined` si aún no ha llegado la colección, que se descarga aparte. */
export function insigniaDe(parada: Parada): VistaInsignia | undefined {
	const id = distritoDe(parada)?.insignia;
	return id && juego.conColeccion ? juego.motor.estuche().find((i) => i.id === id) : undefined;
}

/** Las secciones del Libro en las que se basa: las de su plan o, si aún no se ha descargado, las de sus llaves. */
export function libroDe(parada: Parada): SeccionDelLibro[] {
	const { indice } = juego;
	const distrito = distritoDe(parada);
	if (!indice || !distrito) return [];
	const delPlan = juego.motor.plan_del_jefe(distrito.id)?.libro;
	const suyas = delPlan ?? indice.conceptos.filter((c) => c.parada === parada).map((c) => c.libro);
	return indice.libro.filter((s) => suyas.includes(s.id));
}

/** Las paradas que hay que terminar para que se abra esta y todavía no lo están. */
export function lasQueFaltan(parada: Parada, paradas: readonly VistaParada[]): VistaParada[] {
	const antes = distritoDe(parada)?.tras ?? [];
	return paradas.filter((p) => antes.includes(p.parada) && p.estado !== 'terminada' && p.estado !== 'convalidada');
}

/** Las que se abren al terminar esta: se pueden jugar ya, y todavía no se han empezado. */
export const lasQueSeAbren = (parada: Parada, { paradas, cajas }: Pick<VistaPartida, 'paradas' | 'cajas'>): VistaParada[] =>
	paradas.filter(
		(p) =>
			p.estado === 'abierta' &&
			distritoDe(p.parada)?.tras?.includes(parada) &&
			cajas.every((c) => c.parada !== p.parada || c.acceso === 'Disponible' || c.acceso === 'Bloqueada')
	);
