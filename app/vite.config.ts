import { readFileSync } from 'node:fs';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

/** La versión del juego está en un solo sitio: `[workspace.package]` del `Cargo.toml` de la raíz (plan 7.8.4). */
const cargo = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8');
const version = /\[workspace\.package\][^[]*?^version = "(.+)"/m.exec(cargo)?.[1];
if (!version) throw new Error('No encuentro la versión del juego en Cargo.toml');

// SvelteKit en modo SPA (plan maestro 6.5.1): todo se sirve como archivos estáticos y la
// página `index.html` hace de respaldo para cualquier ruta.
export default defineConfig({
	define: {
		'import.meta.env.VERSION_DEL_JUEGO': JSON.stringify(version),
		// Los datos de uso (plan 6.11.6): vacía, no entran ni la pregunta ni el código que los envía. `si`,
		// en las compilaciones que se publican; `pruebas`, para enviar al servidor de este equipo.
		'import.meta.env.PUBLIC_DATOS_USO': JSON.stringify(process.env.PUBLIC_DATOS_USO ?? '')
	},
	plugins: [
		sveltekit({
			adapter: adapter({ fallback: 'index.html' }),
			// CSP de scripts y estilos (plan 6.11.1, spike S7). SvelteKit arranca con un script en
			// línea: con `mode: 'hash'` pone su hash en una <meta> de index.html. La cabecera de
			// `static/_headers` cierra todo lo demás y `scripts/sellar-cabeceras.mjs` le copia los
			// mismos hashes. `'wasm-unsafe-eval'` es lo mínimo que necesita WebAssembly; los estilos
			// en línea los inyectan CodeMirror y las transiciones.
			csp: {
				mode: 'hash',
				directives: {
					'script-src': ['self', 'wasm-unsafe-eval'],
					'style-src': ['self', 'unsafe-inline']
				}
			},
			// El service worker (src/service-worker.ts) lo registra `lib/sin-conexion.ts`, no
			// SvelteKit: así no se registra nunca en la app de escritorio ni sin la bandera
			// VITE_SERVICE_WORKER=si, y no hace falta otro script en línea.
			serviceWorker: { register: false }
		})
	],
	server: {
		// Tauri espera el servidor de desarrollo en este puerto exacto.
		port: 5173,
		strictPort: true
	},
	// Tauri muestra los errores de Rust en la terminal: no limpiar la pantalla.
	clearScreen: false
});
