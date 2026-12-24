import { error } from '@sveltejs/kit';

// Solo existe en desarrollo y en las pruebas, como `/dev/lamina`.
export function load() {
	if (import.meta.env.MODE === 'production') {
		error(404, 'Esta página solo existe en las compilaciones de desarrollo.');
	}
}
