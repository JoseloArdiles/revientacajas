// Que un sonido que se oye cientos de veces no suene siempre igual (plan 5.13.5): cada vez se elige otra
// grabación y se cambia un poco el tono.
//
// El azar entra como parámetro, así una prueba puede poner el que quiera.
import type { IdEfecto, TablaDeSonidos } from './tipos.ts';

/** Como `Math.random`: un número desde 0 hasta 1, sin llegar al 1. */
export type Azar = () => number;

/** Lo que cambia el tono como mucho: un 3 % hacia arriba o hacia abajo. */
const CAMBIO_DE_TONO = 0.03;

/** Elige una variación, contando desde 0, que no sea la anterior. Todas las demás son igual de probables. */
export function elegirVariacion(cuantas: number, anterior: number | undefined, azar: Azar): number {
	if (cuantas <= 1) return 0;
	if (anterior === undefined) return Math.floor(azar() * cuantas);
	// Se sortea entre una menos y, desde la anterior, se cuenta uno más: así esa nunca sale.
	const elegida = Math.floor(azar() * (cuantas - 1));
	return elegida >= anterior ? elegida + 1 : elegida;
}

/** El cambio de tono, listo para `playbackRate`: de 0,97 a 1,03. */
export function cambioDeTono(azar: Azar): number {
	return 1 + (azar() * 2 - 1) * CAMBIO_DE_TONO;
}

/** Cómo suena un efecto esta vez. */
export interface Toque {
	/** Cuál de sus grabaciones, contando desde 0. */
	variacion: number;
	/** Para `playbackRate`. */
	tono: number;
}

/** Lleva la cuenta de la última variación de cada efecto. */
export class Variador {
	private ultimas = new Map<IdEfecto, number>();
	private tabla: TablaDeSonidos;
	private azar: Azar;

	constructor(tabla: TablaDeSonidos, azar: Azar = Math.random) {
		this.tabla = tabla;
		this.azar = azar;
	}

	/**
	 * Cómo suena ahora ese efecto. `cual` es la variación que toca cuando no la decide el azar (la puerta de
	 * esa caja, el metal de esa insignia). Si falta, suena la primera: mejor la de siempre que una al azar
	 * que no es la suya.
	 */
	siguiente(id: IdEfecto, cual?: number): Toque {
		const ficha = this.tabla[id];
		const variacion =
			cual ??
			(ficha.segun ? 0 : elegirVariacion(ficha.variaciones, this.ultimas.get(id), this.azar));
		this.ultimas.set(id, variacion);
		return { variacion, tono: ficha.afinado ? 1 : cambioDeTono(this.azar) };
	}
}
