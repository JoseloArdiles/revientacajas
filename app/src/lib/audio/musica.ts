// La música que crece con las ruedas (plan 5.13.4 y 5.13.5): qué capas suenan en cada momento, cómo
// entran y cuándo cae el siguiente compás.
//
// Las capas de un lugar arrancan a la vez y no paran: lo que cambia es su volumen. Así van siempre juntas.
// Bajar la música al leer no está aquí: no cambia ninguna capa, baja el bus entero (`mezcla.ts`).
//
// Todos los tiempos van en segundos, como los del `AudioContext`.
import type { AjustesDeSonido } from './ajustes-sonido.ts';

export type Capa = 'base' | 'armonia' | 'melodia' | 'remate';

interface EnUnaCaja {
	tipo: 'caja';
	alineadas: number;
	total: number;
}

/** Por dónde va el juego, en lo que le importa a la música. */
export type MomentoDelJuego =
	/** El plano, el plan del Jefe y todo lo que no es una caja. */
	{ tipo: 'plano' } | EnUnaCaja | { tipo: 'apertura' };

/** Lo mismo, con el último fallo. */
export type Momento = MomentoDelJuego | (EnUnaCaja & { fallo?: Fallo });

/** El último fallo en esta caja. */
export interface Fallo {
	/** Los segundos que han pasado. */
	hace: number;
	/** Las ruedas que había alineadas al fallar. */
	alineadas: number;
}

/** Adónde va el volumen de una capa. */
export interface Destino {
	/** De 0 a 1, para su `GainNode`. */
	volumen: number;
	/** Cuándo empieza el cambio: ahora, en el siguiente compás o con el «clac» de la cerca (`cerca_cae`). */
	cuando: 'ya' | 'compas' | 'clac';
	/** Lo que tarda en llegar. */
	rampa: number;
}

export interface OpcionesDeMusica {
	/** Lo que dice `porCapas`. Sin capas, la pista única del lugar ocupa el sitio de la base. */
	capas: boolean;
	calma: boolean;
}

/** La rampa de cualquier cambio de capa. */
const RAMPA = 0.5;
/** Lo que tarda en apagarse la música cuando se abre la caja. */
const RAMPA_APERTURA = 0.3;
const MELODIA_TRAS_UN_FALLO = 0.3;
/** Lo que está baja la melodía tras un fallo. Al cumplirse hay que volver a preguntar por las capas. */
export const DURA_EL_FALLO = 4;

/**
 * Con 2 GB o menos, las tres capas descodificadas son demasiado: música simple, una sola pista que se
 * descodifica según suena. `memoria` es `navigator.deviceMemory`: Firefox y Safari no lo dicen, y entonces
 * cuenta como suficiente.
 */
export function pocaMemoria(memoria: number | undefined): boolean {
	return memoria !== undefined && memoria <= 2;
}

/** ¿Suena por capas o con una sola pista? */
export function porCapas(
	ajustes: AjustesDeSonido,
	elLugarTieneCapas: boolean,
	memoria?: number
): boolean {
	return ajustes.musicaCapas && elLugarTieneCapas && !pocaMemoria(memoria);
}

/** Un cambio normal: en el siguiente compás, para que ningún instrumento entre a destiempo. */
const alCompas = (volumen: number): Destino => ({ volumen, cuando: 'compas', rampa: RAMPA });

/** El volumen de cada capa en ese momento (tabla 5.13.5). */
export function capasDe(momento: Momento, opciones: OpcionesDeMusica): Record<Capa, Destino> {
	if (momento.tipo === 'apertura') {
		const seApaga: Destino = { volumen: 0, cuando: 'ya', rampa: RAMPA_APERTURA };
		return {
			base: seApaga,
			armonia: seApaga,
			melodia: seApaga,
			remate: { volumen: 1, cuando: 'clac', rampa: 0 }
		};
	}
	const enUnaCaja = momento.tipo === 'caja' && opciones.capas;
	return {
		base: alCompas(1),
		armonia: alCompas(enUnaCaja ? 1 : 0),
		// La melodía es la que crece según se acerca el final: la música de tensión que quita el Modo calma.
		melodia: enUnaCaja && !opciones.calma ? melodia(momento) : alCompas(0),
		remate: alCompas(0)
	};
}

function melodia({ alineadas, total, fallo }: EnUnaCaja & { fallo?: Fallo }): Destino {
	const suenaCon = (ruedas: number) => total > 0 && ruedas * 2 >= total;
	if (!suenaCon(alineadas)) return alCompas(0);
	// Tras un fallo baja en el momento, sin esperar al compás: si no, no se entendería por qué. Solo si ya
	// estaba sonando; una melodía que entra lo hace siempre al compás.
	if (fallo && fallo.hace < DURA_EL_FALLO && suenaCon(fallo.alineadas)) {
		return { volumen: MELODIA_TRAS_UN_FALLO, cuando: 'ya', rampa: RAMPA };
	}
	return alCompas(1);
}

/** El ritmo de una pieza. */
export interface Ritmo {
	/** Pulsos por minuto. */
	ppm: number;
	/** Pulsos de cada compás: 4 casi siempre, 3 en el organillo del Mercado. */
	pulsos: number;
	/** Los compases del bucle: 16 en las capas del plan. */
	compases: number;
}

export function duracionDelCompas({ ppm, pulsos }: Ritmo): number {
	return (60 / ppm) * pulsos;
}

/**
 * Lo que dura el bucle, para `loopEnd`. Se cuenta por compases y no por la duración del archivo, porque el
 * códec le añade relleno al final.
 */
export function duracionDelBucle(ritmo: Ritmo): number {
	return duracionDelCompas(ritmo) * ritmo.compases;
}

/** Lo que hace falta para programar un cambio: un compás que empieza antes ya no llega. */
const MARGEN = 0.05;

/** Cuándo empieza el siguiente compás. `inicio` es cuando arrancaron las capas; `ahora`, `currentTime`. */
export function siguienteCompas(ahora: number, inicio: number, ritmo: Ritmo): number {
	const compas = duracionDelCompas(ritmo);
	const pasados = Math.ceil((ahora + MARGEN - inicio) / compas);
	return inicio + Math.max(0, pasados) * compas;
}
