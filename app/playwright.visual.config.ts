import { defineConfig, devices } from '@playwright/test';

// Regresión visual con capturas de Playwright (plan 7.6.5, spike S11), en
// `test/visual/capturas.spec.ts`. Y, ya que corre en el mismo navegador, cuándo se descarga cada
// fuente, en `test/visual/fuentes.spec.ts`.
//
// Las capturas solo se comparan dentro de la imagen oficial de Playwright de la misma versión que
// `@playwright/test` (mcr.microsoft.com/playwright:v1.66.0-noble): el mismo Chromium, las mismas
// bibliotecas de dibujo de Linux y las fuentes propias del repositorio. Fuera de ella, el
// suavizado de las letras cambia y todas las capturas saldrían distintas. Por eso esta
// configuración se niega a funcionar si no se lo dice el contenedor:
//
//   npm run visual:docker                      (desde app/, en Windows, macOS o Linux)
//   npm run visual:docker -- --exacto --repeat-each=10  (el criterio de S11: 10 veces, 0 píxeles)
//   npm run visual:docker -- --update-snapshots (referencias nuevas; solo en una PR que lo explique)
//
// En la CI, el trabajo «Regresión visual (Playwright en contenedor)» corre dentro de la imagen.

if (!process.env.REVIENTACAJAS_CONTENEDOR) {
	throw new Error(
		'Las capturas solo se comparan dentro de la imagen oficial de Playwright. ' +
			'Usa «npm run visual:docker» (ver app/test/visual/en-contenedor.mjs).'
	);
}

const PUERTO = 4175;
const enCI = !!process.env.CI;

export default defineConfig({
	testDir: 'test/visual',
	// Referencias sin sufijo de sistema: solo hay uno (Linux, en la imagen oficial).
	snapshotPathTemplate: '{testDir}/referencias/{arg}{ext}',
	outputDir: 'test-results/visual',
	fullyParallel: true,
	workers: 2,
	forbidOnly: enCI,
	// Sin reintentos: lo que se mide es justo que no haga falta ninguno.
	retries: 0,
	reporter: enCI ? [['list'], ['github']] : 'list',
	expect: {
		toHaveScreenshot: {
			// Animaciones y transiciones terminadas, y sin el cursor de texto (plan 7.6.5).
			animations: 'disabled',
			caret: 'hide',
			scale: 'css',
			// La tolerancia de cada captura la pone la prueba: 0,1 % las láminas y 1 % las pantallas.
			maxDiffPixelRatio: 0.001,
			// Con REVIENTACAJAS_VISUAL_EXACTO, un píxel cuenta como distinto aunque cambie muy poco.
			threshold: process.env.REVIENTACAJAS_VISUAL_EXACTO ? 0 : 0.2
		}
	},
	use: {
		baseURL: `http://localhost:${PUERTO}`,
		locale: 'es-ES',
		timezoneId: 'Europe/Madrid',
		trace: 'retain-on-failure'
	},
	projects: [
		{
			name: 'chromium',
			use: {
				...devices['Desktop Chrome'],
				viewport: { width: 1280, height: 800 },
				deviceScaleFactor: 1
			}
		}
	],
	webServer: {
		command: `npx vite build --mode pruebas && npx vite preview --port ${PUERTO} --strictPort`,
		url: `http://localhost:${PUERTO}/dev/tipografia`,
		reuseExistingServer: false,
		timeout: 300_000
	}
});
