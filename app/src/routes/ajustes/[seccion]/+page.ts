import { error } from '@sveltejs/kit';
import { SECCIONES } from '#lib/ajustes/secciones.ts';

export function load({ params }: { params: { seccion: string } }) {
	const seccion = SECCIONES.find((s) => s.id === params.seccion);
	if (!seccion) error(404, 'Esa sección de Ajustes no existe.');
	return { seccion };
}
