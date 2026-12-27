// Los tratos con el Tuerto y lo que se pone uno: una acción cada vez, lo que se dice al hacerla y lo que falla.
import { tick } from 'svelte';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { avisarInsignias } from '#lib/estado/lecturas.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import { avisos } from '#lib/interfaz/avisos.svelte.ts';
import { anunciador } from '#lib/director/anunciador.ts';
import type { Accion, VistaCosmetico, VistaPartida } from '#lib/nucleo/motor.ts';
import { INTERFACES } from './piezas.ts';
import { segun, type Seccion } from './secciones.ts';

/**
 * ¿Lo lleva puesto? Lo dice el núcleo, menos el esmalte de la interfaz: ese es un ajuste de cada equipo, porque se lee
 * antes de pintar nada, y entonces la partida aún no se ha abierto.
 */
export const loLleva = (c: VistaCosmetico): boolean =>
	c.cosmetico.categoria === 'esmalte_interfaz'
		? c.tuyo && INTERFACES[c.cosmetico.id]?.ajuste === ajustes.valores.esmalte
		: c.puesto;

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

	/** Se lo pone o se lo quita. Devuelve si se ha podido. */
	async poner(c: VistaCosmetico, seccion: Seccion, ponerselo: boolean): Promise<boolean> {
		const { id, nombre, categoria } = c.cosmetico;
		const frase = `${nombre}: ${ponerselo ? segun(seccion, 'puesto', 'puesta') : segun(seccion, 'quitado', 'quitada')}.`;
		if (categoria !== 'esmalte_interfaz') {
			return this.dicho({ tipo: ponerselo ? 'Equipar' : 'Quitar', cosmetico: id }, frase);
		}
		ajustes.cambiar({ esmalte: (ponerselo && INTERFACES[id]?.ajuste) || 'serie' });
		anunciador().decir(frase);
		await tick();
		return true;
	}

	/** «Devolver al Tuerto»: también se lo quita, si lo llevaba. */
	async devolver(c: VistaCosmetico, titulo: string, texto: (vista: VistaPartida) => string): Promise<boolean> {
		const loLlevaba = loLleva(c);
		const hecho = await this.conAviso({ tipo: 'Devolver', cosmetico: c.cosmetico.id }, titulo, texto);
		if (hecho && loLlevaba && c.cosmetico.categoria === 'esmalte_interfaz') ajustes.cambiar({ esmalte: 'serie' });
		return hecho;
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
