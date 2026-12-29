import { defineConfig, devices } from '@playwright/test';

// El humo de producción (E2E-24, `humo.spec.ts`), que se lanza a mano contra una dirección ya publicada. Desde `app/`:
//
//     HUMO_URL=https://… npx playwright test -c test/despliegue/humo.config.ts
//
// No compila ni arranca nada: mira lo que haya en esa dirección. Para ensayarlo en este equipo, con lo mismo que se va a
// publicar: `npm run build`, `npx wrangler dev --config wrangler.jsonc` desde `deploy/cloudflare` y la dirección que diga.
//
// Sin reintentos, como las demás pruebas del despliegue: aquí un fallo es algo que hay que mirar.
export default defineConfig({
	testDir: '.',
	testMatch: 'humo.spec.ts',
	outputDir: '../../test-results/humo',
	forbidOnly: true,
	retries: 0,
	workers: 1,
	timeout: 60_000,
	// La red de verdad es más lenta que este equipo.
	expect: { timeout: 15_000 },
	reporter: 'list',
	use: { locale: 'es-ES', trace: 'retain-on-failure' },
	projects: [
		{ name: 'chromium', use: { ...devices['Desktop Chrome'] } },
		{ name: 'firefox', use: { ...devices['Desktop Firefox'] } },
		{ name: 'webkit', use: { ...devices['Desktop Safari'] } }
	]
});
