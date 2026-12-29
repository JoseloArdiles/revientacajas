// Cuándo se descarga cada fuente (plan 6.12.1, spike S11). El peso lo mide `cargo xtask fuentes`;
// aquí se comprueba el reparto: Archivo y Besley al abrir (precargadas desde `app.html`) y
// Recursive solo cuando la página enseña código.

import { expect, test, type Page } from '@playwright/test';

/** Abre `ruta` y devuelve los archivos de `/fuentes/` que ha pedido y el estado de cada familia. */
async function abrir(page: Page, ruta: string, listo: string) {
	const pedidos: string[] = [];
	page.on('request', (r) => {
		const url = new URL(r.url());
		if (url.pathname.startsWith('/fuentes/')) pedidos.push(url.pathname.slice('/fuentes/'.length));
	});
	await page.goto(ruta);
	await expect(page.locator(listo).first()).toBeVisible();
	await page.evaluate(() => document.fonts.ready);
	const estado = await page.evaluate(() => {
		const caras: Record<string, string> = {};
		document.fonts.forEach((f) => (caras[f.family.replaceAll(/["']/g, '')] = f.status));
		return caras;
	});
	return { pedidos: pedidos.sort(), estado };
}

test('Archivo y Besley se precargan desde el <head>', async ({ page }) => {
	await page.goto('/ajustes/movimiento');
	const precargas = page.locator('head link[rel="preload"][as="font"]');
	await expect(precargas).toHaveCount(2);
	await expect(precargas.nth(0)).toHaveAttribute('href', '/fuentes/archivo.woff2');
	await expect(precargas.nth(1)).toHaveAttribute('href', '/fuentes/besley.woff2');
});

test('una pantalla sin código no descarga Recursive', async ({ page }) => {
	const { pedidos, estado } = await abrir(page, '/ajustes/movimiento', '#titulo-seccion');
	// Cada una una sola vez: la precarga y el @font-face piden el mismo archivo (con `crossorigin`).
	expect(pedidos).toEqual(['archivo.woff2', 'besley.woff2']);
	expect(estado).toEqual({ Archivo: 'loaded', Besley: 'loaded', Recursive: 'unloaded' });
});

test('el primer código descarga Recursive, una vez', async ({ page }) => {
	const { pedidos, estado } = await abrir(page, '/dev/reto/R00.1', '#titulo-reto');
	expect(pedidos).toEqual(['archivo.woff2', 'besley.woff2', 'recursive-codigo.woff2']);
	expect(estado).toEqual({ Archivo: 'loaded', Besley: 'loaded', Recursive: 'loaded' });
});
