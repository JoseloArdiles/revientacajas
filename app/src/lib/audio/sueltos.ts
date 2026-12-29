// Lo que se oye de vez en cuando en un lugar (plan 5.13.2): una gaviota, un timbre, una gota en un cubo. Suena por
// encima del ambiente, que es un bucle: si estuviera dentro, la gaviota volvería siempre en el mismo sitio y cansaría.
//
// El azar está repartido: antes de repetir algo tienen que haber salido los demás. Y cada vez suena más cerca o más
// lejos, y por un lado o por el otro.
import type { Suelto, Trozo } from './tipos.ts';
import { type Azar, cambioDeTono, elegirVariacion } from './variaciones.ts';

/** Entre que empieza uno y empieza el siguiente, en segundos. */
const ESPERA = [8, 25] as const;
/** Pero siempre queda este rato de ambiente solo después de que acabe. */
const DESCANSO = 4;
/** Lo flojo que puede sonar uno, si entero es 1: unos 5 dB menos. */
const LO_MAS_FLOJO = 0.55;
/** Lo que se puede ir a un lado: con 1 sonaría por un solo altavoz, y nada de una calle suena así. */
const LO_MAS_AL_LADO = 0.8;

/** Cómo suena uno esta vez. */
export interface ToqueSuelto {
	id: string;
	trozo: Trozo;
	/** Para `playbackRate`. */
	tono: number;
	/** De 0 a 1. */
	volumen: number;
	/** De -1, a la izquierda, a 1, a la derecha. */
	lado: number;
}

/** Reparte lo que va sonando en un lugar. */
export class Sorteo {
	private sonidos: readonly Suelto[];
	private azar: Azar;
	/** Los que faltan por salir en esta vuelta. */
	private bolsa: Suelto[] = [];
	private ultimo?: Suelto;
	private ultimas = new Map<Suelto, number>();

	constructor(sonidos: readonly Suelto[], azar: Azar = Math.random) {
		this.sonidos = sonidos;
		this.azar = azar;
	}

	siguiente(): ToqueSuelto {
		if (this.bolsa.length === 0) {
			this.bolsa = this.sonidos.flatMap((s) => Array.from({ length: s.veces ?? 1 }, () => s));
		}
		// Dos veces seguidas lo mismo, solo si no queda otra cosa.
		const otros = this.bolsa.filter((s) => s !== this.ultimo);
		const entre = otros.length > 0 ? otros : this.bolsa;
		const elegido = entre[Math.floor(this.azar() * entre.length)]!;
		this.bolsa.splice(this.bolsa.indexOf(elegido), 1);
		this.ultimo = elegido;
		const cual = elegirVariacion(elegido.trozos.length, this.ultimas.get(elegido), this.azar);
		this.ultimas.set(elegido, cual);
		return {
			id: elegido.id,
			trozo: elegido.trozos[cual]!,
			tono: elegido.afinado ? 1 : cambioDeTono(this.azar),
			volumen: LO_MAS_FLOJO + (1 - LO_MAS_FLOJO) * this.azar(),
			lado: (this.azar() * 2 - 1) * LO_MAS_AL_LADO
		};
	}

	/** Los segundos hasta el siguiente, desde que empieza uno que dura `duracion`. */
	espera(duracion = 0): number {
		const [minimo, maximo] = ESPERA;
		return Math.max(minimo + (maximo - minimo) * this.azar(), duracion + DESCANSO);
	}
}

/**
 * Los hace sonar uno tras otro hasta que se llama a la función que devuelve. Si uno cae cuando no se puede oír, `tocar`
 * lo deja pasar: guardarlos haría que sonaran todos juntos al volver.
 */
export function deVezEnCuando(
	sonidos: readonly Suelto[],
	tocar: (toque: ToqueSuelto) => void,
	azar?: Azar
): () => void {
	const sorteo = new Sorteo(sonidos, azar);
	let reloj: ReturnType<typeof setTimeout>;
	const esperar = (segundos: number) => {
		reloj = setTimeout(() => {
			const toque = sorteo.siguiente();
			tocar(toque);
			esperar(sorteo.espera(toque.trozo.duracion / toque.tono));
		}, segundos * 1000);
	};
	esperar(sorteo.espera());
	return () => clearTimeout(reloj);
}
