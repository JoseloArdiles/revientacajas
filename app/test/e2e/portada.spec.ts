// La portada (P01) y la bienvenida (P03): la primera visita, volver a entrar y llevarse la partida a otro
// navegador (plan 7.6.4, E2E-01 y 06). El prólogo entero está en `prologo.spec.ts`.
import { expect, test, type Page } from '@playwright/test';

/** Empieza una partida y sale en cuanto llega al plan del Jefe. */
async function crearPartida(page: Page, alias: string) {
	await page.goto('/');
	await page.getByRole('link', { name: 'Empezar el golpe' }).click();
	await page.getByLabel('¿Cómo te llaman').fill(alias);
	await page.getByRole('button', { name: 'Subir al tren' }).click();
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'El plan del Jefe' })).toBeVisible();
}

test('la primera visita no pide nada: se empieza con un botón', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByText('Las partidas se guardan solo en este equipo.')).toBeVisible();
	await expect(page.getByText('Seguir el golpe')).toBeHidden();
	// El taller necesita el compilador: solo está en la app de escritorio.
	await expect(page.getByRole('link', { name: 'Taller' })).toBeHidden();

	await crearPartida(page, 'Rosa');
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toContainText('Estación del Norte');
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeHidden();

	// En su sitio, la web cuenta dónde se puede.
	await page.getByRole('link', { name: 'Versión de escritorio' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Versión de escritorio' })).toBeVisible();
	await expect(page.getByText('En la web no se compila código.')).toBeVisible();
});

test('la primera visita enseña el menú y los ajustes sin esperar al núcleo', async ({ page }) => {
	// El núcleo es lo que más pesa: en un móvil puede tardar segundos. Aquí no llega nunca.
	let pedido = false;
	await page.route('**/*.wasm', () => {
		pedido = true;
	});
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Importar progreso' })).toBeVisible();
	// Pero se va trayendo, para que al empezar ya esté.
	await expect.poll(() => pedido).toBe(true);
	await page.goto('/ajustes/aspecto');
	await expect(page.getByRole('heading', { level: 2 }).first()).toBeVisible();
});

test('si el núcleo no llega, se dice y se puede volver a intentar', async ({ page }) => {
	let sinRed = true;
	await page.route('**/*.wasm', (ruta) => (sinRed ? ruta.abort() : ruta.continue()));
	await page.goto('/');
	const otraVez = page.getByRole('button', { name: 'Volver a intentarlo' });
	await expect(otraVez).toBeVisible();
	await expect(page.getByText('Comprueba tu conexión.')).toBeVisible();
	sinRed = false;
	await otraVez.click();
	await expect.poll(() => page.evaluate(() => performance.getEntriesByName('nucleo-listo').length)).toBe(1);
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible();
	await expect(otraVez).toBeHidden();
});

test('la partida se exporta y se importa en otro navegador', async ({ page, browser, baseURL }) => {
	await crearPartida(page, 'Rosa');
	await page.goto('/ajustes/datos');
	const bajada = page.waitForEvent('download');
	await page.getByRole('button', { name: 'Exportar progreso' }).click();
	const archivo = await (await bajada).path();

	const otro = await browser.newContext({ baseURL, locale: 'es-ES' });
	const nueva = await otro.newPage();
	await nueva.goto('/');
	const elegir = nueva.waitForEvent('filechooser');
	await nueva.getByRole('button', { name: 'Importar progreso' }).click();
	await (await elegir).setFiles(archivo);
	const dialogo = nueva.getByRole('dialog', { name: 'Importar progreso' });
	await expect(dialogo).toContainText('Partida de Rosa');
	await dialogo.getByRole('button', { name: 'Importar progreso' }).click();
	await expect(dialogo).toBeHidden();
	await expect(nueva.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	await otro.close();
});

test('un archivo que no es una partida se rechaza con palabras claras', async ({ page }) => {
	await page.goto('/');
	const elegir = page.waitForEvent('filechooser');
	await page.getByRole('button', { name: 'Importar progreso' }).click();
	await (await elegir).setFiles({
		name: 'lista-de-la-compra.json',
		mimeType: 'application/json',
		buffer: Buffer.from('{"pan": 2}')
	});
	await expect(page.getByRole('alert')).toHaveText(/\S/);
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible();
});
