// Los consejos de Ferro (CMP-27; plan 4.3.1): qué enseña y cuándo. Cada cosa se señala una vez por partida, la
// primera vez que hace falta, y de una en una: después de «Entendido» no sale otro hasta cambiar de pantalla.
//
// Una pantalla dice qué se puede señalar en ella y `Ferro.svelte`, que está una sola vez en el marco, hace lo demás:
//
//   <ol {@attach consejo('ruedas')}>
import { untrack } from 'svelte';
import type { Attachment } from 'svelte/attachments';
import { SvelteMap } from 'svelte/reactivity';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { cambiarSeccion, seccion } from '#lib/estado/documento.ts';
import { juego } from '#lib/estado/juego.svelte.ts';

/** De lo primero que hace falta saber a lo último: si en una pantalla hay dos, manda este orden. */
const CONSEJOS = {
	dial: 'El dial pone la cifra de la rueda marcada: tócalo, gíralo o escribe el número.',
	ruedas: 'Cada rueda es un reto. Con todas alineadas, la caja se abre.',
	pista: 'El estetoscopio pide pistas. Pedir una no es hacer trampa: es el oficio.',
	lamina: 'Gira la manivela paso a paso. El cerco de latón marca lo que cambia.',
	linea: 'Esta es tu próxima parada. Al terminarla, la línea llega a la siguiente.',
	cuaderno: 'Lo que aprendes se apunta solo en estas hojas. Se puede consultar también en mitad de una caja.',
	llavero: 'Una llave por cada idea. Si pasan días sin usarla, se oxida, y un repaso la vuelve a pulir.'
};
export type Consejo = keyof typeof CONSEJOS;

const CLAVE = 'consejos_vistos';

class Consejos {
	/** Lo que hay en la pantalla y se ve entero. */
	#a_la_vista = new SvelteMap<Consejo, HTMLElement>();
	/** Ya ha salido uno en esta pantalla. */
	#bastante = $state(false);
	/** Lo guardado no es reactivo: esto avisa de que ha cambiado. */
	#cambios = $state(0);
	/** Por si el navegador no deja guardar: al menos no se repite hasta cerrar el juego. */
	#de_memoria = new Set<string>();

	readonly actual = $derived.by(() => {
		if (!ajustes.valores.consejosFerro || this.#bastante || !juego.abierta) return undefined;
		void this.#cambios;
		for (const cual of Object.keys(CONSEJOS) as Consejo[]) {
			const donde = this.#a_la_vista.get(cual);
			if (donde && !this.#visto(cual)) return { cual, donde, texto: CONSEJOS[cual] };
		}
		return undefined;
	});

	poner(cual: Consejo, donde: HTMLElement) {
		this.#a_la_vista.set(cual, donde);
	}
	quitar(cual: Consejo, donde: HTMLElement) {
		if (this.#a_la_vista.get(cual) === donde) this.#a_la_vista.delete(cual);
	}

	/** «Entendido», o se ha usado lo que señalaba. */
	entendido(cual: Consejo) {
		const id = ajustes.activa;
		this.#de_memoria.add(`${id} ${cual}`);
		if (id) cambiarSeccion(id, 'juego', { [CLAVE]: [...new Set([...this.#guardados(id), cual])] });
		this.#bastante = true;
		this.#cambios++;
	}

	/** Otra pantalla: puede salir el siguiente. */
	otraPantalla() {
		this.#bastante = false;
	}

	/** Volver a verlos todos: es lo que pasa al apagarlos y encenderlos. */
	olvidar() {
		const id = ajustes.activa;
		this.#de_memoria.clear();
		if (id) cambiarSeccion(id, 'juego', { [CLAVE]: [] });
		this.#cambios++;
	}

	#visto(cual: Consejo): boolean {
		const id = ajustes.activa;
		return this.#de_memoria.has(`${id} ${cual}`) || (id !== null && this.#guardados(id).includes(cual));
	}
	#guardados(id: string): string[] {
		const vistos = seccion(id, 'juego')[CLAVE];
		return Array.isArray(vistos) ? vistos : [];
	}
}

export const consejos = new Consejos();

const senalables = new Map<Consejo, Attachment<HTMLElement>>();

/**
 * Marca un elemento como algo que Ferro puede señalar. Solo cuenta mientras se ve casi entero.
 *
 * Para cada consejo devuelve siempre la misma función: con una nueva en cada cambio de la partida, Svelte la
 * quitaría y la volvería a poner, y Ferro llegaría andando otra vez.
 */
export function consejo(cual: Consejo): Attachment<HTMLElement> {
	const ya = senalables.get(cual);
	if (ya) return ya;
	const nueva: Attachment<HTMLElement> = (donde) =>
		untrack(() => {
			// En una ventana encima del juego no se mete: ahí se ha entrado a propósito.
			if (donde.closest('dialog')) return;
			const vigia = new IntersectionObserver(
				([vista]) => {
					if (vista && vista.intersectionRatio > 0.6) consejos.poner(cual, donde);
					else consejos.quitar(cual, donde);
				},
				{ threshold: [0, 0.7] }
			);
			vigia.observe(donde);
			return () => {
				vigia.disconnect();
				consejos.quitar(cual, donde);
			};
		});
	senalables.set(cual, nueva);
	return nueva;
}
