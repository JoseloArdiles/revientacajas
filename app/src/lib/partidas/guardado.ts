// Guarda la partida sola, según se juega (plan 6.5.7).
//
// El núcleo dice cuándo hay algo que guardar (`Resultado.guardar`). Aquí se decide cuándo se escribe:
// como mucho una vez cada medio segundo, siempre de una en una, y lo pendiente antes de irse.
import type { Resultado } from '#lib/nucleo/motor.ts';

/** `error`: no se ha podido, y se volverá a intentar con el próximo cambio o con `ya()`. */
export type EstadoGuardado = 'guardado' | 'pendiente' | 'error';

/** Lo que hace falta del motor: así las pruebas no necesitan uno de verdad. */
interface Guardable {
	readonly id: string;
	exportar(): string;
}

export class Guardado {
	estado: EstadoGuardado = 'guardado';
	/** Por qué no se pudo guardar la última vez, en español. */
	problema: string | undefined;
	/** Se llama cada vez que cambia `estado`. */
	alCambiar: (() => void) | undefined;

	readonly #motor: Guardable;
	readonly #guardar: (id: string, partida: string) => Promise<void>;
	readonly #espera: number;
	#reloj: ReturnType<typeof setTimeout> | undefined;
	/** Lo que se está escribiendo ahora. */
	#escribiendo: Promise<void> | undefined;
	/** Ha cambiado algo desde lo último que se mandó escribir. */
	#hayCambios = false;

	constructor(
		motor: Guardable,
		guardar: (id: string, partida: string) => Promise<void>,
		espera = 500
	) {
		this.#motor = motor;
		this.#guardar = guardar;
		this.#espera = espera;
	}

	/** Después de cada acción. Devuelve el mismo resultado, para poder encadenarla. */
	tras(resultado: Resultado): Resultado {
		if (resultado.guardar) {
			this.#hayCambios = true;
			this.#poner('pendiente');
			// Sin reiniciar el reloj: jugando seguido, también se guarda cada medio segundo.
			this.#reloj ??= setTimeout(() => void this.#escribir(), this.#espera);
		}
		return resultado;
	}

	/** Guarda lo pendiente sin esperar. Si no se puede, lanza el error. */
	async ya(): Promise<void> {
		await this.#escribir();
		if (this.estado === 'error') throw new Error(this.problema);
	}

	/** Lo manda guardar aunque no haya cambiado: tras pasarla a un formato nuevo, por ejemplo. */
	entera(): Promise<void> {
		this.#hayCambios = true;
		return this.ya();
	}

	/**
	 * Guarda lo pendiente cuando la página deja de verse. En el móvil es el último aviso antes de que el
	 * sistema la cierre. Devuelve la función que deja de vigilar.
	 */
	vigilar(): () => void {
		const guardar = () => {
			if (document.visibilityState === 'hidden') void this.#escribir();
		};
		document.addEventListener('visibilitychange', guardar);
		addEventListener('pagehide', guardar);
		return () => {
			document.removeEventListener('visibilitychange', guardar);
			removeEventListener('pagehide', guardar);
		};
	}

	/** Escribe hasta que no quede nada, de una en una: nunca hay dos escrituras a la vez. */
	#escribir(): Promise<void> {
		clearTimeout(this.#reloj);
		this.#reloj = undefined;
		this.#escribiendo ??= this.#vaciar().finally(() => (this.#escribiendo = undefined));
		return this.#escribiendo;
	}

	async #vaciar(): Promise<void> {
		while (this.#hayCambios) {
			this.#hayCambios = false;
			try {
				await this.#guardar(this.#motor.id, this.#motor.exportar());
			} catch (e) {
				this.#hayCambios = true;
				this.problema = e instanceof Error ? e.message : String(e);
				this.#poner('error');
				return;
			}
		}
		this.problema = undefined;
		this.#poner('guardado');
	}

	#poner(estado: EstadoGuardado) {
		if (this.estado === estado) return;
		this.estado = estado;
		this.alCambiar?.();
	}
}
