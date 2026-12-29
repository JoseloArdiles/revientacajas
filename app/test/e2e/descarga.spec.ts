// La página de la versión de escritorio (P33, plan 4.10.4; ES06): lo que dice mientras no hay instalador, y lo que sale
// cuando lo haya, con los datos de mentira de `/dev/descarga`.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { descargaDe } from '../../src/lib/instalador/instalador.ts';
import { quieta } from './recorrido.ts';

const boton = (page: Page) => page.getByRole('link', { name: /^Descargar para Windows/ });

test('explica cómo instalarla, y sin instalador publicado lo dice', async ({ page }) => {
	await page.goto('/escritorio');
	await expect(page.getByRole('heading', { level: 1, name: 'Versión de escritorio' })).toBeVisible();
	// El día que se rellenen las dos constantes, el botón sale solo.
	const hay = descargaDe() !== undefined;
	await expect(boton(page)).toHaveCount(hay ? 1 : 0);
	await expect(page.getByText('Todavía no se puede descargar')).toHaveCount(hay ? 0 : 1);
	await expect(page.getByRole('heading', { name: 'Comprueba la descarga' })).toBeVisible();
	await expect(page.getByText('Get-FileHash').first()).toBeVisible();
	const aviso = page.getByRole('region', { name: 'Si Windows avisa al abrirla' });
	await expect(aviso.getByText('pulsa «Más información»')).toBeVisible();
	await expect(aviso.getByText('Pulsa «Ejecutar de todas formas»')).toBeVisible();
});

test('con instalador salen el botón, con su archivo y su tamaño, y la orden que compara la huella', async ({ page }) => {
	await page.goto('/dev/descarga');
	await expect(boton(page)).toHaveAccessibleName(
		'Descargar para Windows (Revientacajas_0.2.0_x64-setup.exe, 60 MB como mucho)'
	);
	await expect(boton(page)).toHaveAttribute('href', /\/releases\/download\/v0\.2\.0\/Revientacajas_0\.2\.0_x64-setup\.exe$/);
	const huella = '0123456789abcdef'.repeat(4);
	await expect(page.getByText(huella, { exact: true })).toBeVisible();
	await expect(page.getByText(`-eq "${huella}"`)).toBeVisible();
	await expect(page.getByText('Todavía no se puede descargar')).toHaveCount(0);
	await expect(page.getByRole('link', { name: 'la página de esta versión en GitHub' })).toHaveAttribute(
		'href',
		/\/releases\/tag\/v0\.2\.0$/
	);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test(`${colorScheme === 'dark' ? 'de noche' : 'de día'}, axe sin violaciones y cabe en 320 px`, async ({
		page,
		browserName
	}) => {
		test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
		await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
		await page.setViewportSize({ width: 320, height: 640 });
		for (const ruta of ['/escritorio', '/dev/descarga']) {
			await page.goto(ruta);
			await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
			await quieta(page);
			expect(await page.evaluate(() => document.documentElement.scrollWidth), ruta).toBeLessThanOrEqual(320);
			const { violations } = await new AxeBuilder({ page }).analyze();
			expect(violations.map((v) => `${ruta}: ${v.id}, en ${v.nodes[0]?.target}`)).toEqual([]);
		}
	});
}
