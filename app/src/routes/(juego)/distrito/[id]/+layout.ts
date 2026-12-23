import { error } from '@sveltejs/kit';
import type { Parada } from '#lib/nucleo/motor.ts';

/** `/distrito/5` y `/distrito/banco`: el número de la parada. */
export function load({ params }: { params: { id: string } }): { parada: Parada } {
	if (params.id === 'banco') return { parada: 'banco' };
	if (!/^\d{1,2}$/.test(params.id)) error(404, 'Esta página no existe en Herrumbre.');
	return { parada: Number(params.id) };
}
