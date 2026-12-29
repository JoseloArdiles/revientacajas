// Lighthouse CI: ¿carga la web a tiempo en un móvil medio, y es accesible? (plan 6.12.1, 7.6.6 y 7.6.9)
//
// Usa los ajustes de serie de Lighthouse: un móvil con 4G (1,6 Mbit/s) y el procesador frenado 4 veces.
// Abre cada página tres veces y mira la mediana, porque una medida suelta depende de lo ocupado que esté
// el equipo. La web se sirve con `wrangler dev`, que la comprime como Cloudflare.
//
// Antes de medir compila la web tal como se publica (`npm run build` en app/). No vale la que haya en
// `app/build`: las pruebas de Playwright dejan ahí la suya, con las cabeceras de seguridad sin terminar. El
// navegador no la deja arrancar, y se mediría una página en blanco.
//
// Necesita el WASM (`cargo xtask wasm`), el wrangler de deploy/cloudflare y Chrome. Desde esta carpeta, una
// vez `npm ci --ignore-scripts`, y luego:
//
//   npx --no-install lhci autorun
//
// Los informes quedan en `.lighthouseci/`: no se suben a ningún sitio.

const DIRECCION = 'http://127.0.0.1:8789';
const DESPLIEGUE = '../../deploy/cloudflare';
const mediana = (limite) => ['error', { ...limite, aggregationMethod: 'median' }];

module.exports = {
	ci: {
		collect: {
			startServerCommand:
				'npm run build --prefix ../../app && ' +
				`node ${DESPLIEGUE}/node_modules/wrangler/bin/wrangler.js dev ` +
				`--config ${DESPLIEGUE}/wrangler.jsonc --ip 127.0.0.1 --port 8789`,
			startServerReadyPattern: 'Ready on',
			startServerReadyTimeout: 240_000,
			url: ['/', '/ajustes/aspecto', '/taller'].map((ruta) => DIRECCION + ruta),
			numberOfRuns: 3,
			settings: { onlyCategories: ['performance', 'accessibility'] }
		},
		assert: {
			assertions: {
				// ¿Ha arrancado el juego? Todas sus pantallas llevan un <main>, y una página en blanco no. Sin él,
				// lo demás no mide nada: una página vacía carga rapidísimo.
				'landmark-one-main': ['error', { minScore: 1, aggregationMethod: 'pessimistic' }],
				// Cuándo se ve lo más grande de la página: es como se mide «la primera pantalla en 4 s».
				'largest-contentful-paint': mediana({ maxNumericValue: 4000 }),
				// Cuánto se mueve el contenido mientras carga.
				'cumulative-layout-shift': mediana({ maxNumericValue: 0.1 }),
				// Cuánto tiempo no contesta la página. Lo que tarda en responder a un toque (INP) solo se
				// puede medir con alguien tocando: esto es lo más parecido.
				'total-blocking-time': mediana({ maxNumericValue: 200 }),
				'categories:accessibility': mediana({ minScore: 0.95 })
			}
		}
	}
};
