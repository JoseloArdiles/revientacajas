import { redirect } from '@sveltejs/kit';

// `/ajustes` a secas abre la primera sección (canon b.8: la ruta es `/ajustes/[seccion]`).
export function load() {
	redirect(307, '/ajustes/aspecto');
}
