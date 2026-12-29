import { error } from '@sveltejs/kit';

// Como las demás rutas `/dev/...`: en la compilación de publicación (`vite build`) no existe (plan 6.5.1).
export function load() {
	if (import.meta.env.MODE === 'production') {
		error(404, 'Esta página solo existe en las compilaciones de desarrollo.');
	}
}
