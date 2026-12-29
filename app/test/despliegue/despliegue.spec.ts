// Pruebas del despliegue (spike S7) en Chromium, Firefox y WebKit. Configuración y cómo lanzarlas:
// `playwright.despliegue.config.ts`.
//
// Los criterios de la tabla 6.13 del plan maestro que se pueden medir con un navegador:
// 1. Un enlace profundo funciona (el respaldo de la SPA devuelve la web con un 200).
// 2. Cero errores de CSP en la consola durante el recorrido.
// 3. Cero peticiones a otros orígenes durante el recorrido (6.11.1).
// 4. Funciona sin conexión tras la primera visita (el service worker).
// 5. Opus en WebM suena, con AAC de respaldo donde no hay Opus; y el AVIF de 10 bits se ve.
// 6. La URL de versión apagada deja de responder (solo tiene sentido contra Cloudflare; en local
//    se comprueba la comprobación contra un puerto cerrado).
// 7. La carga con 4G simulado (Chromium): se apunta la medida.
// Y además, las cabeceras de `_headers` (CSP sellada, caché, nosniff).
//
// WebKit de Playwright no es Safari: lo que vale para Safari se mira en un Safari real
// (docs/plan/spikes/s7-prueba-safari.md).

import { expect, test, type BrowserContext, type Page, type Request, type TestInfo } from '@playwright/test';

/** Un recorrido por las pantallas que hay hoy: lo que se espera ver en cada una. */
const RECORRIDO = [
	{ ruta: '/', lista: 'a[href="/bienvenida"]' },
	{ ruta: '/dev/reto/R00.1', lista: '#titulo-reto' },
	{ ruta: '/ajustes/aspecto', lista: 'h2#titulo-seccion' },
	{ ruta: '/dev/apertura', lista: 'h1' },
	{ ruta: '/dev/editor', lista: '[data-editor="libre"] .cm-content' },
	{ ruta: '/dev/lamina', lista: 'h1' },
	{ ruta: '/dev/despliegue', lista: '[data-testid="estado-avif"]' }
] as const;

/** Apunta un dato en la consola y en el informe de Playwright. */
function apuntar(info: TestInfo, tipo: string, texto: string) {
	info.annotations.push({ type: tipo, description: texto });
	console.log(`[${info.project.name}] ${tipo}: ${texto}`);
}

/**
 * Vigila la página: cada petición (también las del service worker y los `fetch`), cada mensaje de
 * error de la consola y cada violación de la CSP (el evento `securitypolicyviolation`, que da el
 * mismo dato en los tres motores aunque cada uno escriba un mensaje distinto en la consola).
 */
async function vigilar(context: BrowserContext, page: Page) {
	const peticiones: string[] = [];
	const errores: string[] = [];
	const enCurso = new Set<Request>();
	context.on('request', (r) => {
		peticiones.push(r.url());
		enCurso.add(r);
	});
	context.on('requestfinished', (r) => enCurso.delete(r));
	context.on('requestfailed', (r) => enCurso.delete(r));
	page.on('console', (m) => {
		if (m.type() === 'error') errores.push(m.text());
	});
	page.on('pageerror', (e) => errores.push(`pageerror: ${e.message}`));
	await context.addInitScript(() => {
		const w = window as unknown as { __violacionesCsp: string[] };
		w.__violacionesCsp = [];
		document.addEventListener('securitypolicyviolation', (e) => {
			w.__violacionesCsp.push(`${e.violatedDirective} ${e.blockedURI}`);
		});
	});
	const violaciones = async () =>
		page.evaluate(() => (window as unknown as { __violacionesCsp: string[] }).__violacionesCsp ?? []);
	/**
	 * Medio segundo sin descargas, o cinco en total. `networkidle` no sirve: solo cuenta la primera pausa, y la portada pide
	 * sus adornos después.
	 */
	const enCalma = async () => {
		const hasta = Date.now() + 5000;
		let desde = Date.now();
		while (Date.now() - desde < 500 && Date.now() < hasta) {
			await page.waitForTimeout(50);
			if (enCurso.size > 0) desde = Date.now();
		}
	};
	return { peticiones, errores, violaciones, enCalma };
}

// ---------------------------------------------------------------------------------------------
// Cabeceras (una vez: no dependen del navegador)
// ---------------------------------------------------------------------------------------------

test('las cabeceras de _headers llegan: CSP sellada, nosniff y la caché de cada tipo', async ({
	request,
	browserName
}, info) => {
	test.skip(browserName !== 'chromium', 'Las cabeceras no dependen del navegador: basta una vez.');

	const raiz = await request.get('/');
	expect(raiz.status()).toBe(200);
	// En una URL de versión, ¿pone Cloudflare `X-Robots-Tag: noindex`? (regla 4 de 6.11.5). Se apunta.
	apuntar(info, 'x-robots-tag', raiz.headers()['x-robots-tag'] ?? '(no viene)');
	const csp = raiz.headers()['content-security-policy'] ?? '';
	expect(csp).toContain("default-src 'self'");
	expect(csp).toContain("connect-src 'self'");
	expect(csp).toContain("frame-ancestors 'none'");
	expect(raiz.headers()['x-content-type-options']).toBe('nosniff');
	expect(raiz.headers()['referrer-policy']).toBe('strict-origin-when-cross-origin');
	// El HTML se revalida en cada visita (el valor de serie de Workers, hecho 10 de 6.11.5).
	expect(raiz.headers()['cache-control']).toBe('public, max-age=0, must-revalidate');

	// La cabecera lleva los mismos hashes que la <meta> de SvelteKit (scripts/sellar-cabeceras.mjs).
	const html = await raiz.text();
	const meta = /<meta http-equiv="content-security-policy" content="([^"]*)">/.exec(html)?.[1] ?? '';
	const hashes = meta.match(/'sha256-[^']+'/g) ?? [];
	expect(hashes.length).toBeGreaterThan(0);
	for (const h of hashes) expect(csp).toContain(h);

	// Un archivo con hash de la interfaz: un año e inmutable, sin la cabecera de serie unida.
	const js = /\/_app\/immutable\/entry\/[^"]+\.js/.exec(html)?.[0];
	expect(js).toBeTruthy();
	const recurso = await request.get(js!);
	expect(recurso.headers()['cache-control']).toBe('public, max-age=31536000, immutable');

	// El manifiesto del arte no lleva hash: no se queda un año en la caché.
	const manifiesto = await request.get('/arte/caja-fuerte/manifiesto.json');
	expect(manifiesto.headers()['cache-control']).toBe('no-cache');
	// El contenido lo genera `cargo xtask contenido` (la CI de la web no lo genera): si no está, el
	// respaldo de la SPA responde index.html y no hay nada que mirar.
	const indice = await request.get('/contenido/indice.json');
	if (indice.headers()['content-type']?.includes('json')) {
		expect(indice.headers()['cache-control']).toBe('no-cache');
	}
	const audio = await request.get('/audio/prueba/tic_dial.1cfcd121.webm');
	expect(audio.headers()['cache-control']).toBe('public, max-age=31536000, immutable');
	// El propio `_headers` no se sirve como archivo.
	expect(await (await request.get('/_headers')).text()).not.toContain('Content-Security-Policy');
});

// ---------------------------------------------------------------------------------------------
// 1. Enlace profundo
// ---------------------------------------------------------------------------------------------

test('un enlace profundo devuelve la web con un 200 y la pantalla pedida', async ({ page }) => {
	const respuesta = await page.goto('/ajustes/aspecto');
	expect(respuesta?.status()).toBe(200);
	await expect(page.locator('h2#titulo-seccion')).toBeVisible();
	// Una ruta que la web no tiene: el respaldo devuelve la web y la web enseña su error.
	const otra = await page.goto('/no-existe');
	expect(otra?.status()).toBe(200);
	await expect(page.locator('h1')).toHaveText('Esta página no existe en Herrumbre');
});

// ---------------------------------------------------------------------------------------------
// 2 y 3. El recorrido: cero errores de CSP y cero peticiones a otros orígenes
// ---------------------------------------------------------------------------------------------

test('recorrido sin errores de CSP y sin peticiones a otros orígenes', async ({
	context,
	page,
	baseURL
}, info) => {
	const origen = new URL(baseURL!).origin;
	const { peticiones, errores, violaciones, enCalma } = await vigilar(context, page);
	const todasLasViolaciones: string[] = [];

	for (const { ruta, lista } of RECORRIDO) {
		await page.goto(ruta);
		// La primera, con el navegador y el servidor recién arrancados, puede tardar unos segundos.
		await expect(page.locator(lista).first()).toBeVisible({ timeout: 15_000 });
		if (ruta === '/') {
			// La portada trae el núcleo después de enseñar el menú: si se corta a medias, Safari lo apunta como error.
			await page.waitForFunction(() => performance.getEntriesByName('nucleo-listo').length > 0);
		}
		if (ruta === '/dev/reto/R00.1') {
			// Contestar algo: el núcleo (WASM) trabaja de verdad.
			await page.getByRole('radio').first().check();
			await page.getByRole('button', { name: 'Probar combinación' }).click();
			await expect(page.locator('#titulo-resultado')).toBeVisible();
		}
		if (ruta === '/dev/apertura') {
			await page.getByRole('button', { name: 'Girar la manivela' }).click();
			await expect(page.locator('main').getByRole('status')).toHaveText('Caja abierta.');
		}
		if (ruta === '/dev/despliegue') {
			await expect(page.getByTestId('estado-avif')).not.toHaveText('cargando');
		}
		todasLasViolaciones.push(...(await violaciones()));
		// Irse con una descarga a medias la corta, y Firefox lo apunta como error en la consola.
		await enCalma();
	}

	const ajenas = peticiones.filter((u) => {
		if (u.startsWith('data:') || u.startsWith('blob:')) return false;
		return new URL(u).origin !== origen;
	});
	apuntar(info, 'peticiones', `${peticiones.length} en total, ${ajenas.length} a otros orígenes`);
	expect(ajenas, 'peticiones a otros orígenes').toEqual([]);
	expect(todasLasViolaciones, 'violaciones de la CSP').toEqual([]);
	const deCsp = errores.filter((e) => /content.security.policy|csp|refused to/i.test(e));
	expect(deCsp, 'errores de CSP en la consola').toEqual([]);
	expect(errores, 'ningún error en la consola').toEqual([]);
});

// ---------------------------------------------------------------------------------------------
// 4. Sin conexión tras la primera visita
// ---------------------------------------------------------------------------------------------

test('funciona sin conexión tras la primera visita', async ({ context, page }, info) => {
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible();
	// El service worker se registra tras el evento `load` y precarga la interfaz al instalarse.
	await page.evaluate(async () => {
		await navigator.serviceWorker.ready;
	});
	// Una recarga para que controle la página (y comprobar que la controla).
	await page.reload();
	await expect
		.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller), { timeout: 15_000 })
		.toBe(true);
	const precarga = await page.evaluate(async () => {
		const nombre = (await caches.keys()).find((n) => n.startsWith('rc-precarga-'));
		return nombre ? (await (await caches.open(nombre)).keys()).length : 0;
	});
	apuntar(info, 'precarga', `${precarga} archivos en la caché de la versión`);
	expect(precarga).toBeGreaterThan(10);

	await context.setOffline(true);
	try {
		// Recargar la portada: el HTML, la interfaz y el WASM salen de la caché.
		await page.reload();
		await page.getByRole('link', { name: 'Empezar el golpe' }).click();
		await expect(page.getByLabel('¿Cómo te llaman')).toBeVisible();
		// Un enlace profundo escrito a mano, sin red: la SPA precargada.
		await page.goto('/ajustes/aspecto');
		await expect(page.locator('h2#titulo-seccion')).toBeVisible();
		await page.goto('/dev/despliegue');
		await expect(page.getByTestId('estado-sw')).toContainText('controla esta página');
	} finally {
		await context.setOffline(false);
	}
});

// ---------------------------------------------------------------------------------------------
// 5. Audio y AVIF de 10 bits
// ---------------------------------------------------------------------------------------------

test('el audio elige Opus en WebM si el navegador lo sabe reproducir, y si no AAC; y suena', async ({
	page,
	browserName
}, info) => {
	await page.goto('/dev/despliegue');
	const elegido = page.getByTestId('audio-elegido');
	if (browserName !== 'webkit') await expect(elegido).not.toHaveText('…');
	else await page.waitForTimeout(3000);
	const opus = (await page.getByTestId('puede-opus').textContent()) ?? '';
	const aac = (await page.getByTestId('puede-aac').textContent()) ?? '';
	const texto = (await elegido.textContent()) ?? '';
	apuntar(info, 'audio', `canPlayType: Opus «${opus}», AAC «${aac}»; elegido: ${texto}`);

	// Chromium y Firefox reproducen Opus: tienen que elegirlo y sonar. El WebKit de Playwright para
	// Windows no trae reproductor de audio (dice «maybe» y luego no carga nada): ahí solo se apunta
	// lo que pasa. Safari de verdad, en la guía de Safari.
	if (browserName === 'webkit') return;
	expect(opus).not.toBe('');
	expect(texto).toBe('Opus en WebM');
	{
		await page.getByRole('button', { name: 'Reproducir el tic del dial' }).click();
		await expect(page.getByTestId('reproduccion')).toHaveText('sonó entero', { timeout: 10_000 });
	}
});

test('el AVIF de 10 bits se descodifica', async ({ page, browserName }, info) => {
	await page.goto('/dev/despliegue');
	const estado = page.getByTestId('estado-avif');
	await expect(estado).not.toHaveText('cargando');
	const texto = (await estado.textContent()) ?? '';
	apuntar(info, 'avif', texto);
	// El WebKit de Playwright para Windows no trae AVIF (ver S6): ahí solo se apunta. Safari de
	// verdad, en la guía de Safari.
	if (browserName !== 'webkit') expect(texto).toBe('se ve (1600 × 1000)');
});

// ---------------------------------------------------------------------------------------------
// 6. La URL de versión apagada deja de responder
// ---------------------------------------------------------------------------------------------

/**
 * ¿Sirve la web esa dirección? Sí si responde 200 con el arranque de SvelteKit. Cuando Cloudflare
 * apaga las URL de versión, la dirección deja de servir la web: puede no resolver, cortar la
 * conexión o responder con un error propio (qué responde exactamente lo apunta la fase
 * desplegada de S7).
 */
async function sirveLaWeb(page: Page, url: string): Promise<{ sirve: boolean; detalle: string }> {
	try {
		const r = await page.request.get(url, { timeout: 15_000, maxRedirects: 0 });
		const cuerpo = await r.text();
		const esLaWeb = r.status() === 200 && cuerpo.includes('__sveltekit');
		return { sirve: esLaWeb, detalle: `HTTP ${r.status()}, ${cuerpo.length} bytes` };
	} catch (e) {
		return { sirve: false, detalle: `sin respuesta: ${String(e).split('\n')[0]}` };
	}
}

test('la URL apagada ya no sirve la web', async ({ page, baseURL, browserName }, info) => {
	test.skip(browserName !== 'chromium', 'Es una petición HTTP: basta una vez.');
	// Control: la URL encendida (o wrangler dev) sí la sirve. Si no, la comprobación sería ciega.
	if (!process.env.REVIENTACAJAS_URL_APAGADA) {
		const encendida = await sirveLaWeb(page, `${baseURL}/`);
		expect(encendida.sirve, encendida.detalle).toBe(true);
	}
	// En local no hay URL de versión que apagar: se usa un puerto en el que no escucha nadie.
	const apagada = process.env.REVIENTACAJAS_URL_APAGADA ?? 'http://127.0.0.1:8799/';
	const resultado = await sirveLaWeb(page, apagada);
	apuntar(info, 'apagada', `${apagada}: ${resultado.detalle}`);
	expect(resultado.sirve, resultado.detalle).toBe(false);
});

// ---------------------------------------------------------------------------------------------
// 7. Carga con 4G simulado (solo Chromium: la red y la CPU se frenan por CDP)
// ---------------------------------------------------------------------------------------------

/**
 * Los perfiles de red de las DevTools de Chromium, tal como los aplica Lighthouse (latencia y
 * caudal ya multiplicados por sus factores). La CPU se frena 4 veces, como un móvil medio.
 */
const REDES = {
	'4G lento (el de Lighthouse para móvil)': { latencia: 562.5, bajada: (1.6 * 1024 * 1024 * 0.9) / 8, subida: (750 * 1024 * 0.9) / 8 },
	'4G rápido': { latencia: 165, bajada: (9 * 1024 * 1024 * 0.9) / 8, subida: (1.5 * 1024 * 1024 * 0.9) / 8 }
} as const;

for (const [nombre, red] of Object.entries(REDES)) {
	test(`primera pantalla jugable con ${nombre} y la CPU frenada 4 veces`, async ({ browser, browserName, baseURL }, info) => {
		test.skip(browserName !== 'chromium', 'Frenar la red y la CPU solo se puede por CDP.');
		// Un contexto nuevo: sin caché HTTP y sin service worker, como la primera visita.
		const context = await browser.newContext({ serviceWorkers: 'block', baseURL });
		const page = await context.newPage();
		const cdp = await context.newCDPSession(page);
		await cdp.send('Network.enable');
		await cdp.send('Network.emulateNetworkConditions', {
			offline: false,
			latency: red.latencia,
			downloadThroughput: red.bajada,
			uploadThroughput: red.subida
		});
		await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
		await page.goto('/');
		await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible({ timeout: 30_000 });
		// `nucleo-listo` la pone la portada en cuanto el núcleo está cargado (spike S1), después de enseñar el menú.
		const marca = await page.waitForFunction(
			() => performance.getEntriesByName('nucleo-listo')[0]?.startTime,
			undefined,
			{ timeout: 30_000 }
		);
		const ms = Math.round((await marca.jsonValue()) ?? -1);
		const transferido = await page.evaluate(() =>
			Math.round(
				performance
					.getEntriesByType('resource')
					.concat(performance.getEntriesByType('navigation'))
					.reduce((s, e) => s + ((e as PerformanceResourceTiming).transferSize ?? 0), 0) / 1024
			)
		);
		apuntar(info, '4G', `${nombre}: núcleo listo a los ${ms} ms; ${transferido} KB transferidos`);
		await context.close();
		expect(ms).toBeGreaterThan(0);
		// El criterio (≤ 4 s) se exige con el 4G rápido; el lento se apunta como referencia. En la CI
		// solo se apunta: la CPU de los ejecutores compartidos cambia de un día a otro.
		if (nombre === '4G rápido' && !process.env.CI) expect(ms).toBeLessThanOrEqual(4000);
	});
}
