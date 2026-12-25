// El Gran Hotel Continental (parada 10), jugado entero: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`El Gran Hotel de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(10, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 10: Gran Hotel Continental' }).click();
		await jugador.verEscena('Con una vez basta');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('propinas');
		await jugador.boton('Siguiente caja').click();
		await abrir('recepcion');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Por orden de llegada');
		await abrir('direccion');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Lo de cada cual');
		await abrir('J11');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J11.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('Gran Hotel Continental: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Resguardo en mano')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('El abrigo, en su percha');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 10: Gran Hotel Continental' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un reto de cada clase de mesa, con los que cuentan casillas y los que buscan por resguardo.
for (const [reto, tipo] of [
	['R11.1', 'decir en qué línea choca un `push`'],
	['R11.2', 'escribir las dos cuentas de una cinta'],
	['R11.4', 'escribir lo que suma un guardarropa'],
	['R11.8', 'ordenar los `push` sin poner la línea que sobra'],
	['R11.9', 'saber que `get` sin nadie da `None`'],
	['R11.10', 'decir qué se sabe seguro del orden'],
	['R11.19', 'poner la ficha que pega una letra'],
	['R11.38', 'señalar dónde se muda el estante']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 10);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('la lámina enseña la mudanza del estante y las perchas de otra ejecución', async ({ page }) => {
	const alFinal = page.getByRole('button', { name: 'Hasta el final' });
	await page.goto('/dev/lamina?guion=G11-el-estante-se-muda&movimiento=ninguno');
	await alFinal.click();
	const dibujo = page.locator('svg.escenario');
	await expect(dibujo).toContainText('vaciada');
	await expect(dibujo).toContainText('3 de 4 huecos');
	await page.goto('/dev/lamina?guion=G11-sin-orden&movimiento=ninguno');
	for (let paso = 1; paso < 5; paso++) await page.getByRole('button', { name: 'Paso adelante' }).click();
	await expect(page.getByText(/^En otra ejecución:/)).toBeVisible();
});

test.describe('en un móvil', () => {
	test.use({ viewport: { width: 390, height: 844 } });

	test('una ficha larga se lee entera dentro de su hueco', async ({ page }) => {
		for (const [reto, ficha] of [
			['R11.29', 'entry(mesa).or_insert(quien)'],
			['R11.33', 'format!("{duena}{bulto}")'],
			['R01.11', '"Quedan {intentos} intentos"']
		] as const) {
			await abrirReto(page, reto);
			await page.getByRole('button', { name: ficha, exact: true }).click();
			const hueco = page.locator('.hueco');
			await expect(hueco).toHaveValue(ficha);
			const [sobra, letra] = await hueco.evaluate((e) => {
				const caja = e.closest('.codigo-leible')!.getBoundingClientRect();
				return [e.getBoundingClientRect().right - caja.right, parseFloat(getComputedStyle(e).fontSize)];
			});
			expect(sobra, reto).toBeLessThan(0);
			expect(letra, reto).toBeGreaterThan(14);
		}
	});
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos del Gran Hotel', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 10);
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
			for (const reto of ['R11.1', 'R11.4', 'R11.8', 'R11.10', 'R11.19']) {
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
