import { defineConfig, devices } from '@playwright/test';

// Pruebas del despliegue (spike S7, plan 6.11.1 y tabla 6.13), en `test/despliegue/`.
//
// Corren contra una URL base configurable:
//
// - En local, sin variables: compila la web con el service worker (`VITE_SERVICE_WORKER=si`, modo
//   `pruebas`, que lleva las rutas /dev), sella las cabeceras y la sirve con `wrangler dev` y la
//   configuración de verdad (deploy/cloudflare/wrangler.jsonc): mismo `_headers`, mismo respaldo
//   de la SPA. No necesita token ni cuenta. Antes, una vez: `npm ci --ignore-scripts` en
//   deploy/cloudflare (instala el wrangler fijado).
//
//     cargo xtask wasm
//     npm run e2e:despliegue
//
//   Ojo: deja en app/build esa compilación de pruebas. Para la de publicación, `npm run build`.
//
// - Contra una URL de versión ya subida y encendida (la fase desplegada de S7):
//
//     REVIENTACAJAS_URL_BASE=https://<alias>-revientacajas.<cuenta>.workers.dev npm run e2e:despliegue
//
//   y, después de apagarla, la prueba de la URL apagada:
//
//     REVIENTACAJAS_URL_APAGADA=https://<alias>-revientacajas.<cuenta>.workers.dev npm run e2e:despliegue -- -g "apagada"
//
// Sin reintentos: un error de CSP o una petición a otro origen no se arreglan «a la segunda».

const PUERTO = 8788;
const enCI = !!process.env.CI;
const urlBase = process.env.REVIENTACAJAS_URL_BASE?.replace(/\/$/, '');
const WRANGLER = '../deploy/cloudflare/node_modules/wrangler/bin/wrangler.js';

export default defineConfig({
	testDir: 'test/despliegue',
	outputDir: 'test-results/despliegue',
	fullyParallel: true,
	workers: enCI ? 2 : 3,
	forbidOnly: enCI,
	retries: 0,
	// El recorrido con la CSP tarda aquí 42 s en WebKit, y las máquinas de la CI van a veces a la mitad de velocidad.
	timeout: enCI ? 150_000 : 60_000,
	expect: { timeout: enCI ? 15_000 : 5000 },
	reporter: enCI ? [['list'], ['github']] : 'list',
	use: {
		baseURL: urlBase ?? `http://127.0.0.1:${PUERTO}`,
		locale: 'es-ES',
		trace: 'retain-on-failure',
		// Las pruebas de esta carpeta registran el service worker a propósito.
		serviceWorkers: 'allow'
	},
	projects: [
		{ name: 'chromium', use: { ...devices['Desktop Chrome'] } },
		{ name: 'firefox', use: { ...devices['Desktop Firefox'] } },
		{ name: 'webkit', use: { ...devices['Desktop Safari'] } }
	],
	webServer: urlBase
		? undefined
		: {
				command:
					'npx vite build --mode pruebas && node scripts/sellar-cabeceras.mjs && ' +
					`node ${WRANGLER} dev --config ../deploy/cloudflare/wrangler.jsonc --ip 127.0.0.1 --port ${PUERTO}`,
				url: `http://127.0.0.1:${PUERTO}/`,
				env: {
					VITE_SERVICE_WORKER: 'si',
					// Wrangler no manda estadísticas de uso a Cloudflare desde las pruebas.
					WRANGLER_SEND_METRICS: 'false'
				},
				reuseExistingServer: false,
				timeout: 240_000
			}
});
