// La luz del farol del sereno: lo que le queda a la rueda que se está mirando. No es un reloj con prisas: se va apagando,
// avisa una vez y, si se apaga, la rueda sigue ahí. Quien decide si se ha llegado a tiempo es el núcleo.
//
// Se cuenta con lo que ha pasado de verdad, no con los avisos del temporizador, que se retrasan si el equipo va cargado.

/** Avisa cuando quedan tantos milisegundos. */
export const AVISA_A_LOS = 10_000;
/** Cada cuánto se mira. Lo que se ve cambia una vez por segundo. */
const CADA = 200;

export class LuzDelFarol {
	/** Lo que dura la rueda. */
	dura_ms = $state(0);
	/** Los segundos que quedan, contando el que está a medias. Con 0, se ha apagado. */
	quedan = $state(0);
	/** `alumbra`, `flojea` desde el aviso y `apagado`. */
	readonly como = $derived(
		this.quedan === 0 ? 'apagado' : this.quedan * 1000 <= AVISA_A_LOS ? 'flojea' : 'alumbra'
	);

	#avisos: { alFlojear: () => void; alApagarse: () => void };
	/** Lo gastado hasta la última vez que se paró, y desde cuándo corre otra vez. */
	#gastado = 0;
	#desde: number | undefined;
	#reloj: ReturnType<typeof setInterval> | undefined;

	constructor(avisos: { alFlojear: () => void; alApagarse: () => void }) {
		this.#avisos = avisos;
	}

	/** Los milisegundos que se llevan gastados en esta rueda. */
	get gastado_ms(): number {
		return this.#gastado + (this.#desde === undefined ? 0 : performance.now() - this.#desde);
	}

	/** Una rueda nueva, con el farol entero. Empieza parado. */
	llenar(dura_ms: number): void {
		this.parar();
		this.#gastado = 0;
		this.dura_ms = dura_ms;
		this.quedan = Math.ceil(dura_ms / 1000);
	}

	seguir(): void {
		if (this.#desde !== undefined || this.quedan === 0) return;
		this.#desde = performance.now();
		this.#reloj = setInterval(() => this.#mirar(), CADA);
	}

	parar(): void {
		clearInterval(this.#reloj);
		this.#gastado = this.gastado_ms;
		this.#desde = undefined;
	}

	#mirar(): void {
		const antes = this.como;
		this.quedan = Math.max(0, Math.ceil((this.dura_ms - this.gastado_ms) / 1000));
		if (this.como === antes) return;
		if (this.como === 'flojea') this.#avisos.alFlojear();
		else {
			this.parar();
			this.#avisos.alApagarse();
		}
	}
}
