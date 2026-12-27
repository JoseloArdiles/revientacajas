// Los avisos breves (CMP-10): telegramas que salen arriba a la derecha, no quitan el foco y se van solos. Se
// ponen desde cualquier sitio, y los pinta `Telegramas.svelte`, que va una sola vez en el marco:
//
//   avisos.poner({ tipo: 'exito', titulo: 'Progreso exportado' });
//
// Las reglas están en `cola-avisos.ts`. Aquí se les pone reloj y se guarda lo que se ve.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import * as cola from './cola-avisos.ts';

class Avisos {
	#cola = $state.raw(cola.VACIA);
	#temporizador: ReturnType<typeof setTimeout> | undefined;

	readonly visibles = $derived(this.#cola.visibles.map(({ aviso }) => aviso));
	/** Todos quedan aquí, también los que ya se han ido. */
	readonly recientes = $derived(this.#cola.recientes);
	/** El último que había al abrir los avisos recientes. */
	#leido = $state(0);
	/** Cuántos han llegado desde entonces. */
	readonly sinLeer = $derived(this.#cola.recientes.filter(({ id }) => id > this.#leido).length);

	poner(aviso: cola.NuevoAviso) {
		const { duracionAvisos } = ajustes.valores;
		this.#dejar(cola.poner(this.#cola, aviso, performance.now(), duracionAvisos));
	}

	/** Se han abierto los recientes: los que hay, ya se han podido leer. */
	leidos() {
		this.#leido = this.#cola.proximoId - 1;
	}

	quitar(id: number) {
		this.#dejar(cola.quitar(this.#cola, id, performance.now()));
	}

	/** Mientras se leen o se llega a ellos con el teclado, no se van. */
	parar() {
		this.#dejar(cola.parar(this.#cola, performance.now()));
	}

	seguir() {
		this.#dejar(cola.seguir(this.#cola, performance.now()));
	}

	#dejar(nueva: cola.Cola) {
		this.#cola = nueva;
		clearTimeout(this.#temporizador);
		const falta = cola.proximo(nueva);
		if (falta === undefined) return;
		this.#temporizador = setTimeout(
			() => this.#dejar(cola.avanzar(this.#cola, performance.now())),
			falta
		);
	}
}

export const avisos = new Avisos();
