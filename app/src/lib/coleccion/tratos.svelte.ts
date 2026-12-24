// Los tratos con el Tuerto y lo que se pone uno: una acción cada vez, lo que se dice al hacerla y lo que falla.
import { tick } from 'svelte';
import { avisarInsignias } from '#lib/estado/lecturas.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import { avisos } from '#lib/interfaz/avisos.svelte.ts';
import { anunciador } from '#lib/director/anunciador.ts';
import type { Accion, VistaPartida } from '#lib/nucleo/motor.ts';

export class Tratos {
	ocupado = $state(false);
	/** Por qué no se ha podido, en español. */
	error = $state('');

	/** Lo hace y lo cuenta en un telegrama. Devuelve si se ha podido. Un doble clic no compra dos veces. */
	async conAviso(
		accion: Accion,
		titulo: string,
		texto?: (vista: VistaPartida) => string
	): Promise<boolean> {
		if (this.ocupado) return false;
		return this.#hacer(accion, (vista) => avisos.poner({ tipo: 'exito', titulo, texto: texto?.(vista) }));
	}

	/** Para lo que ya se ve en la pantalla: solo se le dice al lector. Con las flechas pueden ir varias seguidas. */
	dicho(accion: Accion, frase: string): Promise<boolean> {
		return this.#hacer(accion, () => anunciador().decir(frase));
	}

	/** Recoge los premios que esperaban (`puesto.porRecoger`): los reparte cualquier acción, y esta no hace nada más. */
	recoger(): Promise<boolean> {
		return this.#hacer({ tipo: 'Entrar' }, () => {});
	}

	async #hacer(accion: Accion, contar: (vista: VistaPartida) => void): Promise<boolean> {
		this.ocupado = true;
		this.error = '';
		try {
			const { eventos, vista } = await juego.jugar(accion);
			contar(vista);
			avisarInsignias(eventos);
			return true;
		} catch (e) {
			console.error(e);
			this.error = e instanceof Error ? e.message : String(e);
			return false;
		} finally {
			this.ocupado = false;
			await tick();
		}
	}
}
