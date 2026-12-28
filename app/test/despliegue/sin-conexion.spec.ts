// E2E-13 (plan 7.6.4): después de la primera visita, el juego se abre y se juega sin red. Con la configuración de
// `playwright.despliegue.config.ts`, que es la que compila con el trabajador de servicio.
//
// Lo que se publica todavía va sin él (`VITE_SERVICE_WORKER`, en `src/lib/sin-conexion.ts`): esto comprueba que, el día
// que se encienda, funciona. Que se registre y que abra la portada y los ajustes está en `despliegue.spec.ts`.
import { expect, test, type Page } from '@playwright/test';
import { Jugador } from '../e2e/jugador.ts';
import { descansar, seExplica, sinConsejos } from '../e2e/recorrido.ts';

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
	const apuntar = (tipo: string, texto: string) => {
		info.annotations.push({ type: tipo, description: texto });
		console.log(`[${info.project.name}] ${tipo}: ${texto}`);
	};
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await sinConsejos(page);
	const fallos: string[] = [];
	page.on('pageerror', (e) => fallos.push(e.message));

	// La primera visita: solo la portada.
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible({ timeout: 15_000 });
	await page.evaluate(() => navigator.serviceWorker.ready.then(() => undefined));
	await expect
		.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller), { timeout: 15_000 })
		.toBe(true);
	const guardado = Object.entries(await precarga(page));
	const total = guardado.reduce((suma, [, { bytes }]) => suma + bytes, 0);
	apuntar(
		'precarga',
		`${Math.round(total / 1024)} KB: ` +
			guardado.map(([c, { archivos, bytes }]) => `${c} ${archivos} (${Math.round(bytes / 1024)} KB)`).join(', ')
	);

	await context.setOffline(true);
	const fallidas = new Set<string>();
	page.on('requestfailed', (r) => fallidas.add(new URL(r.url()).pathname));
	/** Lo que se ha pedido y no estaba guardado. Lo guardado también falla si se cambia de página antes de que llegue. */
	const sinGuardar = () =>
		page.evaluate(async (rutas) => {
			const guardadas = await Promise.all(rutas.map((ruta) => caches.match(ruta)));
			return rutas.filter((_, i) => !guardadas[i]);
		}, [...fallidas]);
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

		const faltan = await sinGuardar();
		apuntar('sin guardar', `${faltan.length} archivos (${faltan.join(', ') || 'nada'})`);
		// Los dibujos y los sonidos no se guardan hasta que se usan, y sin ellos se juega. Sin lo demás, no.
		expect(faltan.filter((ruta) => !/^\/(arte|audio)\//.test(ruta))).toEqual([]);
	} finally {
		await context.setOffline(false);
	}
	expect(fallos).toEqual([]);
});
