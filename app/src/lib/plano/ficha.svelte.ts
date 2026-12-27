// La ficha al lado del plano (plan 4.5.1 y 4.5.2): con sitio, elegir una parada enseña su ficha a la derecha sin salir del
// plano. La dirección cambia a la de la ficha, así que el botón de atrás del navegador la cierra y, al recargar, se ve la
// misma en su propia página.
import { MediaQuery } from 'svelte/reactivity';
import { goto } from '$app/navigation';
import { page } from '$app/state';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { sonido } from '#lib/estado/sonido.svelte.ts';
import type { Parada } from '#lib/nucleo/motor.ts';
import { rutaDeParada } from '#lib/rutas.ts';
import type { ParadaDelPlano } from './paradas.ts';

declare global {
	namespace App {
		interface PageState {
			/** La parada que tiene su ficha al lado del plano. */
			ficha?: Parada;
		}
	}
}

const PANTALLA = new MediaQuery('min-width: 1200px', false);
/** Con el texto muy grande, el plano y la ficha se quedarían en dos columnas estrechas. */
const cabe = () => PANTALLA.current && ajustes.valores.tamano < 1.5;

export const fichaAbierta = (): Parada | undefined => page.state.ficha;

/**
 * Se ha pulsado una parada. Si no cabe su ficha, o si aún no se ha empezado (al llegar se cuenta su escena, a pantalla
 * completa), el enlace sigue su camino.
 */
export function elegirParada(e: MouseEvent, { parada, enServicio, empezada }: ParadaDelPlano): void {
	// Con Ctrl o con el botón del medio se abre en otra pestaña, como cualquier enlace.
	if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.shiftKey || e.button !== 0) return;
	if (!cabe() || (enServicio && !empezada)) return;
	e.preventDefault();
	if (fichaAbierta() === parada) return;
	sonido.tocar('tranvia');
	void goto(rutaDeParada(parada), {
		shallow: true,
		replace: fichaAbierta() !== undefined,
		state: { ficha: parada }
	});
}

export function cerrarFicha(): void {
	history.back();
}
