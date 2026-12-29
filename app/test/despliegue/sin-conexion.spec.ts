// E2E-13 (plan 7.6.4): después de la primera visita, el juego se abre y se juega sin red. Con la configuración de
// `playwright.despliegue.config.ts`, que es la que compila con el trabajador de servicio.
//
// Lo que se publica todavía va sin él (`VITE_SERVICE_WORKER`, en `src/lib/sin-conexion.ts`): esto comprueba que, el día
// que se encienda, funciona. Que se registre y que abra la portada y los ajustes está en `despliegue.spec.ts`.
//
// Al final, «Guardar el juego en este equipo» (6.11.1), que lo baja todo, y la limpieza al cambiar de versión.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Locator, type Page, type TestInfo } from '@playwright/test';
import { Jugador, partidaEnLaParada } from '../e2e/jugador.ts';
import { abrirCaja, descansar, entrarCon, quieta, seExplica, sinConsejos } from '../e2e/recorrido.ts';

/** Apunta un dato en la consola y en el informe de Playwright. */
function apuntar(info: TestInfo, tipo: string, texto: string) {
	info.annotations.push({ type: tipo, description: texto });
	console.log(`[${info.project.name}] ${tipo}: ${texto}`);
}

/** Espera a que el service worker esté instalado y atienda a la página. */
async function conServiceWorker(page: Page) {
	await page.evaluate(() => navigator.serviceWorker.ready.then(() => undefined));
	await expect
		.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller), { timeout: 15_000 })
		.toBe(true);
}

/**
 * Apunta desde ahora lo que se pide y no llega. La función que devuelve dice lo que además no estaba guardado: lo guardado
 * también falla si se cambia de página antes de que llegue.
 */
function loQueNoLlega(page: Page) {
	const fallidas = new Set<string>();
	page.on('requestfailed', (r) => fallidas.add(new URL(r.url()).pathname));
	return () =>
		page.evaluate(async (rutas) => {
			const guardadas = await Promise.all(rutas.map((ruta) => caches.match(ruta)));
			return rutas.filter((_, i) => !guardadas[i]);
		}, [...fallidas]);
}

/** Lo que ha guardado al instalarse, en archivos y en KB sin comprimir, por carpetas. */
const precarga = (page: Page) =>
	page.evaluate(async () => {
		const nombre = (await caches.keys()).find((n) => n.startsWith('rc-precarga-'));
		const carpetas: Record<string, { archivos: number; bytes: number }> = {};
		if (!nombre) return carpetas;
		for (const respuesta of await (await caches.open(nombre)).matchAll()) {
			const carpeta = new URL(respuesta.url).pathname.split('/')[1] || 'la página';
			const suya = (carpetas[carpeta] ??= { archivos: 0, bytes: 0 });
			suya.archivos++;
			suya.bytes += (await respuesta.blob()).size;
		}
		return carpetas;
	});

test('sin red, después de una sola visita, se empieza el golpe y se juega una rueda', async ({
	context,
	page
}, info) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await sinConsejos(page);
	const fallos: string[] = [];
	page.on('pageerror', (e) => fallos.push(e.message));

	// La primera visita: solo la portada.
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible({ timeout: 15_000 });
	await conServiceWorker(page);
	const guardado = Object.entries(await precarga(page));
	const total = guardado.reduce((suma, [, { bytes }]) => suma + bytes, 0);
	apuntar(
		info,
		'precarga',
		`${Math.round(total / 1024)} KB: ` +
			guardado.map(([c, { archivos, bytes }]) => `${c} ${archivos} (${Math.round(bytes / 1024)} KB)`).join(', ')
	);

	await context.setOffline(true);
	const sinGuardar = loQueNoLlega(page);
	try {
		const jugador = new Jugador(page);
		await page.goto('/');
		await page.getByRole('link', { name: 'Empezar el golpe' }).click();
		await page.getByLabel('¿Cómo te llaman').fill('Rosa');
		await page.getByRole('button', { name: 'Subir al tren' }).click();
		await expect(page.getByRole('dialog', { name: 'Llegas tarde' })).toBeVisible();
		await jugador.boton('Saltar la escena').click();
		await page.getByRole('link', { name: 'Saltar el plan' }).click();
		await jugador.abrirTaquilla();
		await page.waitForURL('**/caja/taquilla/resumen');
		await jugador.boton('Siguiente caja').click();
		await jugador.boton('Saltar la escena').click();
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await descansar(page);

		// Cerrar y volver, todavía sin red: la partida sigue donde se dejó.
		await page.goto('/plano');
		await expect(page.getByRole('heading', { level: 1, name: 'Plano de Herrumbre' })).toBeVisible();
		await page.goto('/distrito/0/caja/cantina/rueda/1');
		await expect(page.locator('#titulo-reto')).toBeVisible();
		await expect(page).toHaveTitle(/Rueda 2 de \d/);
		// Las hay siempre, vacías, para lo que se anuncie: ninguna dice nada.
		await expect(page.getByRole('alert').filter({ hasText: /\S/ })).toHaveCount(0);

		// Los textos de «Lectura fácil» también están guardados, aunque hasta ahora no se hayan pedido.
		await page.goto('/ajustes/accesibilidad');
		await page.getByRole('switch', { name: 'Lectura fácil' }).click();
		await page.goto('/distrito/0/plan');
		await expect(page.getByText('Es una lista de instrucciones.')).toBeVisible();

		await page.goto('/creditos');
		await expect(page.getByRole('heading', { level: 2, name: 'Tipografía' })).toBeVisible();

		const faltan = await sinGuardar();
		apuntar(info, 'sin guardar', `${faltan.length} archivos (${faltan.join(', ') || 'nada'})`);
		// Los dibujos y los sonidos no se guardan hasta que se usan, y sin ellos se juega. Sin lo demás, no.
		expect(faltan.filter((ruta) => !/^\/(arte|audio)\//.test(ruta))).toEqual([]);
	} finally {
		await context.setOffline(false);
	}
	expect(fallos).toEqual([]);
});

// ---------------------------------------------------------------------------------------------
// «Guardar el juego en este equipo»
// ---------------------------------------------------------------------------------------------

const SOLO_CHROMIUM = 'Lo que cambia entre navegadores ya se mira arriba, y esto baja el juego entero';

/**
 * Lo que hay en la caché del arte y del sonido. Las imágenes van aparte: algún sonido puede llegar solo, con el primer clic,
 * pero en Ajustes nadie más pide ninguna imagen.
 */
const enLaCache = (page: Page) =>
	page.evaluate(async () => {
		const cache = await caches.open('rc-recursos-v1');
		const respuestas = await cache.matchAll();
		const pesos = await Promise.all(respuestas.map(async (r) => (await r.blob()).size));
		const imagenes = (await cache.keys()).map(({ url }) => new URL(url).pathname).filter((r) => r.startsWith('/arte/'));
		return { archivos: pesos.length, bytes: pesos.reduce((suma, n) => suma + n, 0), imagenes: imagenes.toSorted() };
	});

const enMegas = (bytes: number) => (bytes / 1024 ** 2).toLocaleString('es-ES', { maximumFractionDigits: 1 });

/** Entra en Ajustes, «Tus datos», y devuelve la parte de guardar el juego cuando ya ha mirado lo que falta. */
async function enTusDatos(page: Page) {
	await page.goto('/ajustes/datos');
	const parte = page.getByRole('region', { name: 'Guardar el juego en este equipo' });
	await expect(parte).toBeVisible({ timeout: 15_000 });
	await expect(parte.getByText('Mirando lo que falta…')).toHaveCount(0, { timeout: 15_000 });
	return parte;
}

/** «Son unos 14 MB.» o, si ya había algo, «Faltan unos 3 MB, de 14.» */
const loQueDice = (parte: Locator) => parte.getByText(/^(Son|Faltan) unos/);

async function sinViolaciones(page: Page) {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).include('main').analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)).toEqual([]);
}

test('con el juego guardado, sin red se abre una parada nueva con su arte y su sonido', async ({
	context,
	page,
	browserName
}, info) => {
	test.skip(browserName !== 'chromium', SOLO_CHROMIUM);
	test.setTimeout(150_000);
	await page.emulateMedia({ reducedMotion: 'reduce' });
	const fallos: string[] = [];
	page.on('pageerror', (e) => fallos.push(e.message));
	await entrarCon(page, partidaEnLaParada(5, 'Rosa'));
	await conServiceWorker(page);

	const parte = await enTusDatos(page);
	// Nada empieza solo.
	await page.waitForTimeout(500);
	expect((await enLaCache(page)).imagenes).toEqual([]);
	const dice = await loQueDice(parte).innerText();
	await parte.getByRole('button', { name: /^Guardar/ }).click();
	// Mientras baja se puede ir a otra pantalla: no se para, y al volver está hecho.
	const secciones = page.getByRole('navigation', { name: 'Secciones de ajustes' });
	await secciones.getByRole('link', { name: 'Sonido' }).click();
	await expect(page.getByRole('heading', { level: 2, name: 'Sonido' })).toBeVisible();
	await expect
		.poll(async () => dice.includes(enMegas((await enLaCache(page)).bytes)), { timeout: 90_000 })
		.toBe(true);
	await secciones.getByRole('link', { name: 'Tus datos' }).click();
	await expect(parte.getByText(/^Está todo guardado/)).toBeVisible({ timeout: 30_000 });
	const { archivos, bytes } = await enLaCache(page);
	apuntar(info, 'guardar el juego', `dice «${dice}» y han llegado ${archivos} archivos: ${enMegas(bytes)} MB`);
	expect(dice).toMatch(new RegExp(`${enMegas(bytes)}( MB)?\\.$`));
	await expect(parte.getByText(`Está todo guardado: ${enMegas(bytes)} MB.`)).toBeVisible();

	await context.setOffline(true);
	const sinGuardar = loQueNoLlega(page);
	const llegan = new Set<string>();
	page.on('response', (r) => r.ok() && llegan.add(new URL(r.url()).pathname));
	try {
		// El Puerto no se ha pisado: su música, su ambiente y la puerta de su primera caja solo pueden salir de la copia.
		const jugador = new Jugador(page, 5);
		await page.goto('/distrito/5/caja/consigna/rueda/1');
		await jugador.verEscena('Ni copias ni duplicados');
		await descansar(page);
		await page.goto('/distrito/5/caja/consigna/rueda/1');
		await abrirCaja(jugador, 'consigna', 'bien');
		await expect.poll(() => [...llegan].filter((ruta) => ruta.startsWith('/audio/p05_')).length).toBeGreaterThan(2);
		expect([...llegan].filter((ruta) => ruta.includes('hucha-apertura'))).toHaveLength(16);
		// Las otras cajas, que en una partida tardarían más en salir: la del distrito es la única que se abre entera.
		for (const [caja, version, fotogramas] of [['distrito', 'completa', 24], ['caja-fuerte', 'corta', 12]] as const) {
			await page.goto(`/dev/apertura?caja=${caja}&version=${version}`);
			await page.getByRole('button', { name: 'Girar la manivela' }).click();
			await expect(page.locator('main').getByRole('status')).toHaveText('Caja abierta.');
			expect([...llegan].filter((ruta) => ruta.includes(`${caja}-apertura`)), caja).toHaveLength(fotogramas);
		}
		expect(await sinGuardar(), 'pedido y sin guardar').toEqual([]);
	} finally {
		await context.setOffline(false);
	}
	expect(fallos).toEqual([]);
});

test.describe('en una pantalla densa', () => {
	test.use({ deviceScaleFactor: 2 });

	test('se corta la red, se sigue donde se quedó y se borra la copia sin tocar la partida', async ({
		context,
		page,
		browserName
	}, info) => {
		test.skip(browserName !== 'chromium', SOLO_CHROMIUM);
		test.setTimeout(150_000);
		await entrarCon(page, partidaEnLaParada(5, 'Rosa'));
		await conServiceWorker(page);
		let parte = await enTusDatos(page);
		apuntar(info, 'guardar el juego a 2x', await loQueDice(parte).innerText());
		await sinViolaciones(page);

		await context.setOffline(true);
		const guardar = parte.getByRole('button', { name: /^Guardar/ });
		await guardar.focus();
		await page.keyboard.press('Enter');
		await expect(parte.getByText(/^Se ha cortado la conexión/)).toBeVisible();
		await expect(parte.getByText(/está guardado en este equipo/)).toHaveCount(0);
		// El botón es el mismo: con el teclado se puede seguir sin buscarlo.
		await expect(guardar).toBeFocused();
		await context.setOffline(false);
		await page.keyboard.press('Enter');
		await expect(parte.getByText('El juego está guardado en este equipo.')).toBeVisible({ timeout: 90_000 });
		// El botón ya no está: el foco va a lo que ha pasado, y no al principio de la página.
		await expect(parte.getByRole('status')).toBeFocused();
		await sinViolaciones(page);

		// Faltan diez imágenes, como si se hubiera parado antes: al seguir se piden esas y ninguna más.
		const entero = await enLaCache(page);
		const quitados = await page.evaluate(async () => {
			const cache = await caches.open('rc-recursos-v1');
			const diez = (await cache.keys()).filter(({ url }) => url.includes('/arte/')).slice(-10);
			await Promise.all(diez.map((peticion) => cache.delete(peticion)));
			return diez.map(({ url }) => new URL(url).pathname);
		});
		parte = await enTusDatos(page);
		await expect(loQueDice(parte)).toContainText(`MB, de ${enMegas(entero.bytes)}.`);
		const pedidos: string[] = [];
		page.on('request', (r) => pedidos.push(new URL(r.url()).pathname));
		await parte.getByRole('button', { name: 'Guardar lo que falta' }).click();
		await expect(parte.getByText('El juego está guardado en este equipo.')).toBeVisible({ timeout: 30_000 });
		const imagenes = pedidos.filter((ruta) => /^\/arte\/.+\.(avif|webp)$/.test(ruta));
		expect(imagenes.toSorted()).toEqual(quitados.toSorted());
		expect(await enLaCache(page)).toEqual(entero);

		await parte.getByRole('button', { name: 'Borrar la copia del juego' }).click();
		await expect(parte.getByText('Copia borrada. Tus partidas siguen como estaban.')).toBeVisible();
		await expect(loQueDice(parte)).toBeVisible();
		expect((await enLaCache(page)).imagenes).toEqual([]);
		// La interfaz y los textos siguen guardados, y la partida, en su sitio.
		expect(Object.keys(await precarga(page))).toContain('contenido');
		await page.goto('/partidas');
		await expect(page.getByRole('button', { name: 'Jugar como Rosa' })).toBeVisible();
	});
});

test('si no cabe, lo dice: antes de empezar o cuando se acaba el sitio; y con sitio, sigue', async ({
	context,
	page,
	browserName,
	baseURL
}) => {
	test.skip(browserName !== 'chromium', 'El sitio que queda solo se puede cambiar por CDP');
	test.setTimeout(120_000);
	// De paso, con el ahorro de datos puesto: se avisa antes de gastar nada.
	await page.addInitScript(() => Object.defineProperty(navigator, 'connection', { value: { saveData: true } }));
	await page.goto('/');
	await conServiceWorker(page);
	const parte = await enTusDatos(page);
	const guardar = parte.getByRole('button', { name: /^Guardar/ });
	await expect(parte.getByText(/ahorro de datos/)).toBeVisible();

	// Si el navegador ya dice que no hay sitio, no se pide nada.
	await page.evaluate(() => {
		navigator.storage.estimate = async () => ({ quota: 5 * 1024 ** 2, usage: 3 * 1024 ** 2 });
	});
	await guardar.click();
	await expect(parte.getByText(/^No cabe: faltan [\d,]+ MB, y a este navegador le quedan 2\./)).toBeVisible();
	expect((await enLaCache(page)).imagenes).toEqual([]);

	// O dice que hay y luego no: aquí `estimate()` no se entera del tope, y el error sale al guardar.
	await page.evaluate(() => Reflect.deleteProperty(navigator.storage, 'estimate'));
	const cdp = await context.newCDPSession(page);
	const { origin } = new URL(baseURL!);
	const { usage } = await cdp.send('Storage.getUsageAndQuota', { origin });
	await cdp.send('Storage.overrideQuotaForOrigin', { origin, quotaSize: usage + 2 * 1024 ** 2 });
	await guardar.click();
	await expect(parte.getByText(/^Este navegador se ha quedado sin sitio/)).toBeVisible({ timeout: 30_000 });
	await expect(loQueDice(parte)).toHaveText(/^Faltan unos/);

	await cdp.send('Storage.overrideQuotaForOrigin', { origin });
	await guardar.click();
	await expect(parte.getByText('El juego está guardado en este equipo.')).toBeVisible({ timeout: 60_000 });
});

test('al activarse una versión se borran los recursos que ya no nombra, y solo esos', async ({
	page,
	browserName
}) => {
	test.skip(browserName !== 'chromium', SOLO_CHROMIUM);
	await page.goto('/');
	await conServiceWorker(page);
	const { recursos } = await (await page.request.get('/arte/hucha/manifiesto.json')).json();
	const vigente = `/arte/hucha/${recursos['comun_hucha-frontal'].modos.noche['1x'].avif.archivos[0]}`;
	const guardados = () =>
		page.evaluate(async () => {
			const cache = await caches.open('rc-recursos-v1');
			return (await cache.keys()).map(({ url }) => new URL(url).pathname).toSorted();
		});
	await page.evaluate(async (ruta) => {
		const cache = await caches.open('rc-recursos-v1');
		await cache.put(ruta, new Response('el de ahora'));
		await cache.put('/arte/hucha/comun_hucha-frontal_noche_1x.00000000.avif', new Response('uno de antes'));
		await cache.put('/audio/p99_ambiente.00000000.webm', new Response('otro de antes'));
		// Se da de baja para que al volver se instale y se active otra vez, como al publicar una versión.
		await (await navigator.serviceWorker.ready).unregister();
	}, vigente);
	expect(await guardados()).toHaveLength(3);
	await page.reload();
	await conServiceWorker(page);
	await expect.poll(guardados).toEqual([vigente]);
});
