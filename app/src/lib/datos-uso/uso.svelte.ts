// Los datos de uso, para las pantallas: lo mismo que `DatosDeUso`, pero se vuelve a leer solo cuando cambia.
import { createSubscriber } from 'svelte/reactivity';
import type { DatosDeUso, EstadoDatosDeUso } from './compartir.ts';

export class Uso {
	readonly datos: DatosDeUso;
	readonly #mirar: () => void;

	constructor(datos: DatosDeUso) {
		this.datos = datos;
		this.#mirar = createSubscriber((avisar) => {
			datos.alCambiar = avisar;
			return () => (datos.alCambiar = undefined);
		});
	}

	get estado(): EstadoDatosDeUso {
		this.#mirar();
		return this.datos.estado;
	}
}

const usos = new WeakMap<DatosDeUso, Uso>();

/** El de una partida abierta: siempre el mismo, porque solo puede haber uno escuchando. */
export function usoDe(datos: DatosDeUso): Uso {
	let uso = usos.get(datos);
	if (!uso) usos.set(datos, (uso = new Uso(datos)));
	return uso;
}
