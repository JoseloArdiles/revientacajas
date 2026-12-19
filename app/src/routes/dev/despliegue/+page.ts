import { error } from '@sveltejs/kit';

// Las rutas `/dev/...` solo existen en las compilaciones de desarrollo (plan 6.5.1). En la
// compilación de publicación (`vite build`, modo `production`) esta página da un 404. Funciona con
// `npm run dev`, con la compilación de las pruebas (`vite build --mode pruebas`) y con la de la
// prueba de S7 en una URL de versión (`desarrollo`).
export function load() {
	if (import.meta.env.MODE === 'production') {
		error(404, 'Esta página solo existe en las compilaciones de desarrollo.');
	}
}
