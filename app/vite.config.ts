import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// SvelteKit en modo SPA (plan maestro 6.5.1): todo se sirve como archivos estáticos y la
// página `index.html` hace de respaldo para cualquier ruta.
export default defineConfig({
	plugins: [
		sveltekit({
			adapter: adapter({ fallback: 'index.html' })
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
