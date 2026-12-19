import { error } from '@sveltejs/kit';
import type { Seccion } from '#lib/estado/ajustes.svelte.ts';

// Las secciones que ya existen (spike S8). Las demás de K65 (Sonido, Juego, Tu perfil...) llegan
// con sus propias tareas; mientras, dan un 404 con una explicación.
const SECCIONES: readonly Seccion[] = ['aspecto', 'lectura', 'movimiento'];

export function load({ params }: { params: { seccion: string } }) {
	const seccion = SECCIONES.find((s) => s === params.seccion);
	if (!seccion) error(404, 'Esta sección de Ajustes todavía no existe.');
	return { seccion };
}
