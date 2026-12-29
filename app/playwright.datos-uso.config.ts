import { defineConfig, devices } from '@playwright/test';

// Los datos de uso de punta a punta (criterio A17, plan 6.11.6): una compilación con la bandera
// `PUBLIC_DATOS_USO=pruebas`, que envía desde `localhost`. Las demás pruebas usan la de siempre, sin ella.
//
// Los envíos se paran en la prueba, que hace de servidor. Con `DATOS_WORKER=http://127.0.0.1:8799` los pasa
// al Worker de verdad (lo arranca `servicios/datos/pruebas/lanzar.mjs`).

const PUERTO = 4177;

export default defineConfig({
	testDir: 'test/datos-uso',
	workers: 1,
	forbidOnly: !!process.env.CI,
	reporter: process.env.CI ? [['list'], ['github']] : 'list',
	use: {
		...devices['Desktop Chrome'],
		baseURL: `http://localhost:${PUERTO}`,
		locale: 'es-ES',
		trace: 'retain-on-failure'
	},
	webServer: {
		command: `npx vite build --mode pruebas && npx vite preview --port ${PUERTO} --strictPort`,
		env: { PUBLIC_DATOS_USO: 'pruebas' },
		url: `http://localhost:${PUERTO}/dev/partidas`,
		reuseExistingServer: false,
		timeout: 180_000
	}
});
