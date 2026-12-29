// Qué suena según lo que se toca y según la pantalla (plan 5.13.2 y 5.13.3). Aquí no suena nada: solo se decide, y lo
// hace sonar `sonido.svelte.ts`.
//
// Un solo oyente para toda la página: así ningún botón tiene que acordarse de sonar, ni los que se hagan después.
import type { IdEfecto } from '#lib/audio/tipos.ts';

export interface Toque {
	id: IdEfecto;
	/** Cuál de sus grabaciones, si no la decide el azar. */
	cual?: number;
}

/** Los botones y los enlaces que lo parecen, como los de la portada. Un enlace dentro de un texto no es una tecla. */
const TECLAS = 'button, summary, [role="button"], a.boton, a.golpe, a.entrada';

/** Lo que suena con un `click`, un `input` o un `change`, si suena algo. */
export function queSuena(e: Event): Toque | undefined {
	const donde = e.target instanceof Element ? e.target : null;
	if (e.type === 'input') {
		return donde?.matches('input[type="range"]') ? { id: 'ui_regulador' } : undefined;
	}
	if (e.type === 'change') {
		// Las opciones de un reto mueven el dial, que ya suena (`elegidas`).
		if (!donde || donde.closest('.opciones')) return undefined;
		if (donde.matches('input[type="checkbox"]')) {
			return { id: 'ui_interruptor', cual: (donde as HTMLInputElement).checked ? 0 : 1 };
		}
		return donde.matches('input[type="radio"], select') ? { id: 'ui_tecla' } : undefined;
	}
	const tecla = donde?.closest(TECLAS);
	if (!tecla || tecla.getAttribute('aria-disabled') === 'true') return undefined;
	if (tecla.getAttribute('role') !== 'switch') return { id: 'ui_tecla' };
	// Todavía dice cómo estaba: encender suena más agudo que apagar.
	return { id: 'ui_interruptor', cual: tecla.getAttribute('aria-checked') === 'true' ? 1 : 0 };
}

/** Las opciones del reto que hay en pantalla y cuáles están elegidas. */
export interface Elegidas {
	/** Cambia con cada pregunta. */
	pregunta: string;
	cuales: string;
}

/**
 * Lo elegido ahora mismo. Se mira antes y después de cada gesto, porque se elige de muchas formas (pulsando la opción,
 * con su número o girando el dial) y el navegador solo avisa de la primera.
 */
export function elegidas(documento: Document = document): Elegidas {
	const opciones = [...documento.querySelectorAll<HTMLInputElement>('.opciones input:enabled')];
	return {
		pregunta: opciones[0]?.name ?? '',
		cuales: opciones.map((o) => (o.checked ? '1' : '0')).join('')
	};
}

/** ¿Se ha movido el dial? Si la pregunta es otra, no: es que ha llegado la rueda siguiente. */
export const seMueveElDial = (antes: Elegidas, ahora: Elegidas): boolean =>
	ahora.pregunta !== '' && antes.pregunta === ahora.pregunta && antes.cuales !== ahora.cuales;

/**
 * El lugar que suena en una pantalla, como se llama en el manifiesto: `p01` en el Barrio de los Casilleros y `plano`
 * en el despacho donde se prepara todo. La portada suena como el despacho: así, al entrar, la música no se corta.
 * `undefined`: en las demás pantallas de fuera del juego (los ajustes, los créditos) sigue lo que hubiera.
 */
export function lugarDe(ruta: string | null, parametros: { id?: string } = {}): string | undefined {
	if (ruta === '/') return 'plano';
	if (!ruta?.startsWith('/(juego)/')) return undefined;
	const { id } = parametros;
	if (!ruta.startsWith('/(juego)/distrito/') || id === undefined) return 'plano';
	return id === 'banco' ? id : `p${id.padStart(2, '0')}`;
}

/** Las pantallas que se abren para leer: el plan del Jefe y el Cuaderno. La música se aparta (5.13.5). */
export const seLee = (ruta: string | null): boolean =>
	ruta === '/(juego)/distrito/[id]/plan' || !!ruta?.startsWith('/(juego)/cuaderno/');

/** Lo que se lee delante de otra pantalla: una lámina, el Cuaderno abierto en una caja o un diálogo. */
export const hayAlgoQueLeer = (documento: Document = document): boolean =>
	documento.querySelector('.lamina, #titulo-cuaderno, dialog[open]') !== null;

/** Del plano a un distrito se va en tranvía. */
export const esUnViaje = (antes: string | null, ahora: string | null): boolean =>
	antes === '/(juego)/plano' && !!ahora?.startsWith('/(juego)/distrito/');
