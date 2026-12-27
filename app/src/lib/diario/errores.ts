// Los errores del sistema que se enseñan (P28, plan 4.11.6): el diario apunta cuál y en qué pantalla, y nada más. Ni
// el mensaje, ni la traza, ni la dirección.
//
// Sin una partida abierta no hay diario: los que no dejan abrirla no se apuntan.
import { page } from '$app/state';
import { juego } from '#lib/estado/juego.svelte.ts';
import { pantallaDe } from './donde.ts';

/** `P28-2`: su número en la tabla del plan. */
export type ErrorDelSistema = `P28-${number}`;

export function errorVisto(error: ErrorDelSistema): void {
	juego.abierta?.diario.apuntar({ que: 'error', error, pantalla: pantallaDe(page.route.id) });
}
