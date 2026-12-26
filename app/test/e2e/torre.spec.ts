// La Torre del Reloj (parada 13), jugada entera: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`La Torre del Reloj de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(13, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 13: La Torre del Reloj' }).click();
		await jugador.verEscena('Visto por detrás');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('pendulo');
		await jugador.boton('Siguiente caja').click();
		await abrir('engranajes');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Un cabo de vela');
		await abrir('campanario');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Ni una hoja de menos');
		await abrir('J14');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J14.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('La Torre del Reloj: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Hilo de latón')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Todos a la vez');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 13: La Torre del Reloj' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un reto de cada idea: las cintas, el hilo, los sellos, la ficha que mira y lo que se entrega entero.
for (const [reto, tipo] of [
	['R14.1', 'decir por qué esa firma no basta'],
	['R14.2', 'ver que una cinta no cabe en la otra'],
	['R14.4', 'ver que un resultado va atado a dos dueños'],
	['R14.5', 'anunciar y usar el hilo de una ficha'],
	['R14.7', 'elegir las firmas a las que les bastan los sellos'],
	['R14.8', 'atar las dos entradas de un método'],
	['R14.19', 'señalar al dueño de un trozo'],
	['R14.37', 'ordenar un programa para que el pase quepa']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 13);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('la lámina ata las cintas con el hilo y pone los sellos, uno a uno', async ({ page }) => {
	const alFinal = page.getByRole('button', { name: 'Hasta el final' });
	const dibujo = page.locator('svg.escenario');
	await page.goto('/dev/lamina?guion=G14-elegir-fuera&movimiento=ninguno');
	await alFinal.click();
	await expect(page.getByText(/atado con 'a a plano y rumor: no puede pasar de la 11/)).toBeVisible();
	await page.goto('/dev/lamina?guion=G14-los-tres-sellos&movimiento=ninguno');
	await expect(dibujo).not.toContainText('puesto');
	await alFinal.click();
	await expect(dibujo.getByText('puesto', { exact: true })).toHaveCount(2);
	await expect(dibujo.getByText('no toca', { exact: true })).toHaveCount(1);
});

test('el código de la lámina del hilo se lee entero en un portátil', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 800 });
	await entrarCon(page, partidaEnLaParada(13, 'Rosa'), '/distrito/13/plan?pagina=3');
	const codigo = page.locator('.lamina .codigo-leible');
	await expect(codigo).toBeVisible();
	expect(await codigo.evaluate((c) => c.scrollWidth - c.clientWidth)).toBeLessThanOrEqual(0);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de la Torre', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 13);
			const problemas: string[] = [];
			const mirar = async (pantalla: string) => {
				await quieta(page);
				const { violations } = await new AxeBuilder({ page })
					.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
					.analyze();
				for (const { id, help, nodes } of violations) {
					problemas.push(`${pantalla}: ${id}: ${help}: ${nodes.map((n) => n.target.join(' ')).join(', ')}`);
				}
			};
			for (const reto of ['R14.1', 'R14.5', 'R14.7', 'R14.19', 'R14.37']) {
				await abrirReto(page, reto);
				await mirar(reto);
				await jugador.contestar(false);
				await seExplica(page);
				await mirar(`${reto}, resultado`);
			}
			expect(problemas).toEqual([]);
		});
	});
}
