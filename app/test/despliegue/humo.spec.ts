// E2E-24 (plan 7.6.4): lo mínimo que tiene que ir bien en la web ya publicada. Se lanza a mano, con la dirección en
// `HUMO_URL` (ver `humo.config.ts`); sin ella no se hace nada, para que nadie llame a la web de verdad sin querer.
//
// Lo publicado puede llevar otro contenido que el de esta carpeta: aquí no se contesta con las respuestas de aquí.
import { expect, test } from '@playwright/test';
import { Jugador } from '../e2e/jugador.ts';
import { sinConsejos } from '../e2e/recorrido.ts';

const direccion = process.env.HUMO_URL?.replace(/\/+$/, '');

test.use({ baseURL: direccion });
test.skip(!direccion, 'Falta HUMO_URL, la dirección de la web publicada.');

test('la web publicada: portada, primera rueda, plano, sin otros orígenes y sin bancos de pruebas', async ({ page }) => {
	const origen = new URL(direccion!).origin;
	const faltas: string[] = [];
	page.on('console', (m) => {
		if (m.type() === 'error') faltas.push(`en la consola, ${m.text()}`);
	});
	page.on('pageerror', (e) => faltas.push(`excepción, ${e.message}`));
	page.on('request', (r) => {
		const url = r.url();
		if (/^(data|blob):/.test(url)) return;
		if (new URL(url).origin !== origen) faltas.push(`petición a otro origen, ${url}`);
		// Aquí nadie ha dicho que quiera compartir nada: solo se piden archivos.
		else if (r.method() !== 'GET') faltas.push(`envía algo, ${r.method()} ${url}`);
	});
	await page.addInitScript(() =>
		document.addEventListener('securitypolicyviolation', (e) =>
			console.error(`política incumplida: ${e.violatedDirective} ${e.blockedURI}`)
		)
	);
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await sinConsejos(page);
	const titulo = (name: string) => page.getByRole('heading', { level: 1, name });

	await test.step('la portada, con su versión y sus cabeceras', async () => {
		const portada = await page.goto('/');
		expect(portada?.status()).toBe(200);
		const politica = (await portada?.headerValue('content-security-policy')) ?? '';
		// La entera, y sellada: con los hashes del arranque.
		expect(politica).toContain("default-src 'self'");
		expect(politica).toContain("connect-src 'self'");
		expect(politica).toMatch(/script-src [^;]*'sha256-/);
		await expect(page.getByRole('link', { name: /^Versión temprana 0\.\d+: qué incluye$/ })).toBeVisible();
	});

	await test.step('la primera rueda del prólogo', async () => {
		await page.getByRole('link', { name: 'Empezar el golpe' }).click();
		await page.getByLabel('¿Cómo te llaman').fill('Humo');
		await page.getByRole('button', { name: 'Subir al tren' }).click();
		await page.getByRole('button', { name: 'Saltar la escena' }).click();
		await page.getByRole('link', { name: 'Saltar el plan' }).click();
		await new Jugador(page).abrirTaquilla();
		await page.waitForURL('**/caja/taquilla/resumen');
		await page.getByRole('button', { name: 'Siguiente caja' }).click();
		await page.getByRole('button', { name: 'Saltar la escena' }).click();
		await expect(page.locator('#titulo-reto')).toBeVisible();
		await page.getByRole('button', { name: 'No lo sé todavía' }).click();
		await expect(page.locator('#titulo-resultado')).toBeVisible();
		await expect(page.getByRole('heading', { level: 3, name: 'Por qué', exact: true })).toBeVisible();
		await page.waitForLoadState('networkidle');
	});

	await test.step('el plano, entrando por su dirección', async () => {
		const plano = await page.goto('/plano');
		expect(plano?.status()).toBe(200);
		await expect(titulo('Plano de Herrumbre')).toBeVisible();
		await page.waitForLoadState('networkidle');
	});

	await test.step('los bancos de pruebas no se publican', async () => {
		await page.goto('/dev/galeria');
		await expect(titulo('Esta página no existe en Herrumbre')).toBeVisible();
		await page.waitForLoadState('networkidle');
	});

	expect(faltas).toEqual([]);
});
