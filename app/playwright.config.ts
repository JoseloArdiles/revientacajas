import { defineConfig, devices } from '@playwright/test';

// Pruebas con Playwright (plan 7.6.4). De momento, las del spike S4:
// - `test/unidad/`: funciones puras (columnas de rustc, marcadores, atajos). No abren navegador.
// - `test/e2e/`: el banco de pruebas del editor (`/dev/editor`) en Chromium, Firefox y WebKit.
//
// Las pruebas de extremo a extremo usan una compilación real en modo `pruebas` (no el servidor de
// desarrollo): así CodeMirror llega como el trozo diferido de verdad y la ruta `/dev/editor`
// existe (en modo `production` da un 404).

const PUERTO = 4174;
const enCI = !!process.env.CI;

export default defineConfig({
	testDir: 'test',
	fullyParallel: true,
	// Con 8 a la vez, Firefox en Windows no llega a abrir la página en 30 s. Con 3 va sobrado.
	workers: enCI ? 2 : 3,
	forbidOnly: enCI,
	retries: enCI ? 1 : 0,
	reporter: enCI ? [['list'], ['github']] : 'list',
	use: {
		baseURL: `http://localhost:${PUERTO}`,
		locale: 'es-ES',
		// En Windows, el antivirus revisa los cientos de archivos de cada traza, y la suite tarda hasta ocho veces más. Para
		// ver un fallo por dentro: `npx playwright test --trace on -g "su nombre"`.
		trace: enCI ? 'retain-on-failure' : 'off'
	},
	projects: [
		{ name: 'unidad', testMatch: /unidad[\\/].*\.spec\.ts$/ },
		{
			name: 'chromium',
			testMatch: /e2e[\\/].*\.spec\.ts$/,
			use: { ...devices['Desktop Chrome'] }
		},
		{
			name: 'firefox',
			testMatch: /e2e[\\/].*\.spec\.ts$/,
			use: { ...devices['Desktop Firefox'] }
		},
		{
			name: 'webkit',
			testMatch: /e2e[\\/].*\.spec\.ts$/,
			use: { ...devices['Desktop Safari'] }
		}
	],
	webServer: {
		command: `npx vite build --mode pruebas && npx vite preview --port ${PUERTO} --strictPort`,
		url: `http://localhost:${PUERTO}/dev/editor`,
		reuseExistingServer: !enCI,
		timeout: 180_000
	}
});
