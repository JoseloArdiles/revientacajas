import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig, type Rolldown } from 'vite';

/** La versión del juego está en un solo sitio: `[workspace.package]` del `Cargo.toml` de la raíz (plan 7.8.4). */
const cargo = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8');
const version = /\[workspace\.package\][^[]*?^version = "(.+)"/m.exec(cargo)?.[1];
if (!version) throw new Error('No encuentro la versión del juego en Cargo.toml');

const enLaApp = (ruta: string) => fileURLToPath(new URL(ruta, import.meta.url)).replaceAll('\\', '/');

/** Lo que descarga cualquier pantalla: el marco del juego y la página de error, que SvelteKit trae siempre. */
const SIEMPRE = ['src/routes/+layout.svelte', 'src/routes/+error.svelte'].map(enLaApp);
/** Por donde arranca SvelteKit. Recibe la versión y las rutas del juego, y solo después carga lo demás. */
const ARRANQUE = enLaApp('node_modules/@sveltejs/kit/src/runtime/client/entry.js');

/** Esos módulos y todo lo que importan. */
function conLoQueImportan(desde: string[], grafo: Pick<Rolldown.PluginContext, 'getModuleInfo'>) {
	const modulos = new Set(desde);
	// Un `Set` se puede recorrer mientras crece: así se llega a lo que importa lo importado.
	for (const modulo of modulos) {
		const info = grafo.getModuleInfo(modulo);
		if (!info) throw new Error(`Para juntar el marco (vite.config.ts) hace falta ${modulo}, y no está`);
		for (const otro of info.importedIds) modulos.add(otro);
	}
	return modulos;
}

/**
 * Junta en un solo archivo lo que descargan todas las pantallas. Sin esto, cada módulo que comparten dos o más va en
 * el suyo, muchos de menos de 1 KB, y en un móvil cuesta más pedirlos que traerlos (plan 6.12.1). Como solo entra lo
 * que ya hacía falta en todas, ninguna descarga de más.
 *
 * Lo que importa el arranque va aparte, y antes: con lo demás, el marco se cargaría sin saber todavía la versión, y el
 * juego se creería anticuado y se recargaría sin parar.
 */
const TROZOS = [
	{ nombre: 'arranque', desde: [ARRANQUE], priority: 2 },
	{ nombre: 'marco', desde: SIEMPRE, priority: 1 }
].map(({ nombre, desde, priority }) => {
	let modulos: Set<string> | undefined;
	return {
		debugName: nombre,
		priority,
		name(id: string, grafo: Pick<Rolldown.PluginContext, 'getModuleInfo'>) {
			modulos ??= conLoQueImportan(desde, grafo);
			return modulos.has(id) && id !== ARRANQUE ? nombre : null;
		}
	};
});

// SvelteKit en modo SPA (plan maestro 6.5.1): todo se sirve como archivos estáticos y la
// página `index.html` hace de respaldo para cualquier ruta.
export default defineConfig({
	define: {
		'import.meta.env.VERSION_DEL_JUEGO': JSON.stringify(version),
		// Los datos de uso (plan 6.11.6): vacía, no entran ni la pregunta ni el código que los envía. `si`,
		// en las compilaciones que se publican; `pruebas`, para enviar al servidor de este equipo.
		'import.meta.env.PUBLIC_DATOS_USO': JSON.stringify(process.env.PUBLIC_DATOS_USO ?? '')
	},
	environments: {
		client: { build: { rolldownOptions: { output: { codeSplitting: { groups: TROZOS } } } } }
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
