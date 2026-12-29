// Cómo cambia una jugada al mover una pieza. No decide si está bien o mal: eso lo hace el motor en Rust
// (`crates/memoria/src/minijuegos`), que recibe la jugada entera cada vez.
import type { Jugada, PiezaDeJuego, TableroMinijuego } from '#lib/nucleo/laminas.ts';

export type TipoDeJuego = TableroMinijuego['tipo'];

/** Las puertas que ya están puestas, de arriba abajo. */
export const enFila = (jugada: Jugada): number[] =>
	jugada
		.flatMap((puesto, cual) => (puesto === null ? [] : [{ puesto, cual }]))
		.sort((a, b) => a.puesto - b.puesto)
		.map(({ cual }) => cual);

/**
 * La jugada con esa pieza en ese sitio, o en la mano si es `null`. Las puertas van siempre seguidas, 1, 2, 3...: al
 * poner una entre dos, las de después bajan un puesto, y al quitarla vuelven a subir.
 */
export function colocar(tipo: TipoDeJuego, jugada: Jugada, cual: number, sitio: number | null): Jugada {
	if (tipo !== 'puertas') return jugada.map((s, n) => (n === cual ? sitio : s));
	const fila = enFila(jugada).filter((n) => n !== cual);
	if (sitio !== null) fila.splice(sitio - 1, 0, cual);
	return jugada.map((_, n) => (fila.includes(n) ? fila.indexOf(n) + 1 : null));
}

/** Los sitios a los que puede ir ahora esa pieza. Una puerta no puede dejar un puesto vacío por encima. */
export function sitiosDe(tipo: TipoDeJuego, piezas: readonly PiezaDeJuego[], cual: number): number[] {
	const sitios = piezas[cual]?.sitios ?? [];
	if (tipo !== 'puertas') return sitios;
	const demas = piezas.filter((p, n) => n !== cual && p.puesta !== null).length;
	return sitios.filter((sitio) => sitio <= demas + 1);
}

/**
 * Adónde va con una flecha: `1`, a la derecha o abajo; `-1`, a la izquierda o arriba. Desde la mano entra por el
 * principio o por el final. `undefined`: no hay más sitio por ahí.
 */
export function alLado(
	tipo: TipoDeJuego,
	sitios: readonly number[],
	puesta: number | null,
	paso: 1 | -1
): number | undefined {
	if (puesta !== null) return sitios[sitios.indexOf(puesta) + paso];
	// Los dos sitios del furgón están uno a cada lado: a la izquierda, el mostrador; a la derecha, la consigna.
	const alPrincipio = tipo === 'furgon' ? paso < 0 : paso > 0;
	return alPrincipio ? sitios[0] : sitios.at(-1);
}

/** El sitio más cercano a uno que quizá no vale: al arrastrar más allá del borde, se queda en el borde. */
export const elMasCercano = (sitios: readonly number[], a: number): number | undefined =>
	sitios.reduce<number | undefined>(
		(mejor, s) => (mejor === undefined || Math.abs(s - a) < Math.abs(mejor - a) ? s : mejor),
		undefined
	);
