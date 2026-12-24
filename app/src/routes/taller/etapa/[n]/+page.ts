import { error } from '@sveltejs/kit';

/** `/taller/etapa/1` a `/taller/etapa/14`. */
export function load({ params }: { params: { n: string } }): { numero: number } {
	const numero = /^\d{1,2}$/.test(params.n) ? Number(params.n) : 0;
	if (numero < 1 || numero > 14) error(404, 'Esta página no existe en Herrumbre.');
	return { numero };
}
