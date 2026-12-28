import { defineConfig, devices, type Project } from '@playwright/test';

// Pruebas con Playwright (plan 7.6.4). De momento, las del spike S4:
// - `test/unidad/`: funciones puras (columnas de rustc, marcadores, atajos). No abren navegador.
// - `test/e2e/`: el banco de pruebas del editor (`/dev/editor`) en Chromium, Firefox y WebKit.
//
// Las pruebas de extremo a extremo usan una compilación real en modo `pruebas` (no el servidor de
// desarrollo): así CodeMirror llega como el trozo diferido de verdad y la ruta `/dev/editor`
// existe (en modo `production` da un 404).

const PUERTO = 4174;
const enCI = !!process.env.CI;

const DE_E2E = /e2e[\\/].*\.spec\.ts$/;
/** Las que solo dicen algo con un perfil puesto (`componentes.spec.ts`): los tres navegadores de siempre no las corren. */
const SOLO_CON_PERFIL = /@perfiles|@forzados/;

/** Empezar con unos ajustes ya elegidos en otra visita: los de `rc.ajustes.v1`, que lee `tema-inicial.js`. */
const conAjustes = (equipo: object) => ({
	cookies: [],
	origins: [
		{
			origin: `http://localhost:${PUERTO}`,
			localStorage: [
				{ name: 'rc.ajustes.v1', value: JSON.stringify({ version: 1, activa: null, equipo }) }
			]
		}
	]
});

/**
 * Las mismas pantallas vistas como las ve otra gente (plan 7.6.3): en dos móviles, con los colores forzados del sistema,
 * de día y con el texto al 200 %. Corren solo las marcadas con `@perfiles`; las de `@forzados`, solo con esos colores.
 *
 * La CI lanza `playwright test` sin decir qué proyectos: allí solo existen si se piden con `PERFILES=1`.
 */
const PERFILES: Project[] = [
	// De noche: los demás navegadores corren de día, que es lo que pide Playwright si no se dice nada.
	{ name: 'movil-android', use: { ...devices['Pixel 7'], colorScheme: 'dark' } },
	{ name: 'movil-iphone', use: { ...devices['iPhone 15'] } },
	{
		name: 'colores-forzados',
		grep: SOLO_CON_PERFIL,
		use: {
			...devices['Desktop Chrome'],
			colorScheme: 'dark',
			forcedColors: 'active'
		}
	},
	// Con el sistema en oscuro: manda lo que se eligió en Ajustes.
	{
		name: 'dia',
		use: {
			...devices['Desktop Chrome'],
			colorScheme: 'dark',
			storageState: conAjustes({ aspecto: { modo_color: 'dia' } })
		}
	},
	{
		name: 'texto-200',
		use: { ...devices['Desktop Chrome'], storageState: conAjustes({ lectura: { tamano: 2 } }) }
	}
];

export default defineConfig({
	testDir: 'test',
	fullyParallel: true,
	// Con 8 a la vez, Firefox en Windows no llega a abrir la página en 30 s. Con 3 va sobrado.
	workers: enCI ? 2 : 3,
	forbidOnly: enCI,
	retries: enCI ? 1 : 0,
	// Las máquinas de la CI van unas veces la mitad de deprisa que otras: que falle lo que está mal, no lo que tarda.
	timeout: enCI ? 90_000 : 30_000,
	expect: { timeout: enCI ? 15_000 : 5000 },
	reporter: enCI ? [['list'], ['github']] : 'list',
	use: {
		baseURL: `http://localhost:${PUERTO}`,
		locale: 'es-ES',
		// Grabar cada paso cuesta: en Windows, el antivirus revisa los cientos de archivos de cada traza, y Firefox tarda dos
		// segundos en copiar el llavero. La CI graba solo al repetir lo que ha fallado. Para ver un fallo por dentro aquí:
		// `npx playwright test --trace on -g "su nombre"`.
		trace: enCI ? 'on-first-retry' : 'off'
	},
	projects: [
		{ name: 'unidad', testMatch: /unidad[\\/].*\.spec\.ts$/ },
		{
			name: 'chromium',
			testMatch: DE_E2E,
			grepInvert: SOLO_CON_PERFIL,
			use: { ...devices['Desktop Chrome'] }
		},
		{
			name: 'firefox',
			testMatch: DE_E2E,
			grepInvert: SOLO_CON_PERFIL,
			use: { ...devices['Desktop Firefox'] }
		},
		{
			name: 'webkit',
			testMatch: DE_E2E,
			grepInvert: SOLO_CON_PERFIL,
			use: { ...devices['Desktop Safari'] }
		},
		...(!enCI || process.env.PERFILES
			? PERFILES.map((perfil) => ({ testMatch: DE_E2E, grep: /@perfiles/, ...perfil }))
			: [])
	],
	webServer: {
		command: `npx vite build --mode pruebas && npx vite preview --port ${PUERTO} --strictPort`,
		url: `http://localhost:${PUERTO}/dev/editor`,
		reuseExistingServer: !enCI,
		timeout: 180_000
	}
});
