import { error } from '@sveltejs/kit';
import { esSeccion } from '#lib/cuaderno/cuaderno.ts';

export function load({ params }: { params: { seccion: string; cual?: string } }) {
	if (!esSeccion(params.seccion)) error(404, 'El Cuaderno no tiene esa parte.');
	return { seccion: params.seccion, cual: params.cual };
}
