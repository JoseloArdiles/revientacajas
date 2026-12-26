// La Conservera del Muelle (parada 15), jugada entera: el plan, las tres cajas, la del distrito y la escena que no se anuncia.
// Estrena la cinta transportadora (lámina L19), que no se mueve hasta que alguien recoge al final.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`La Conservera del Muelle de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(15, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 15: La Conservera del Muelle' }).click();
		await jugador.verEscena('Ni una lata se mueve');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('navaja');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Un papel en el cuadro de la luz');
		await abrir('estaciones');
		await jugador.boton('Siguiente caja').click();
		await abrir('expedicion');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Las hojas del capataz');
		await abrir('J16');
		// Cuatro ruedas propias en la hucha y cinco en cada caja fuerte, las mezcladas (1, 2 y 2) y los pasos de J16.
		expect(retos.size).toBeGreaterThanOrEqual(14 + 5 + 3);

		await expect(page.getByText('La Conservera del Muelle: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: La cinta arranca')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Paso a las latas');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 15: La Conservera del Muelle' })).toContainText('Terminada: 4 de 4 cajas');

		// Con las estaciones abiertas, en la ficha del distrito algo se mueve. No sale solo: hay que hacerle caso.
		await page.getByRole('link', { name: 'Parada 15: La Conservera del Muelle' }).click();
		await jugador.boton('Algo se mueve en la cinta tres').click();
		await jugador.verEscena('Algo se mueve en la cinta tres');
		await expect(page.getByText(/Insignias? conseguidas?: (.* y )?Un cangrejo conocido/).first()).toBeVisible();
		await expect(jugador.boton('Algo se mueve en la cinta tres')).toBeHidden();
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un reto de cada idea: la cinta parada, la operaria y la estación, el carro sin cartel, la navaja, el bucle que se lleva el estante…
for (const [reto, tipo] of [
	['R16.1', 'predecir qué hace una cinta sin nadie al final'],
	['R16.2', 'seguir unos botines por dos estaciones'],
	['R16.3', 'ver que a un carro le falta el cartel'],
	['R16.4', 'ver que una navaja que cambia algo necesita mut'],
	['R16.5', 'predecir el orden, lata a lata'],
	['R16.7', 'ver qué se lleva un for'],
	['R16.8', 'completar una cadena de estaciones'],
	['R16.10', 'predecir un orden de mayor a menor']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 15);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('la cinta de la lámina espera a que alguien recoja, y va lata a lata', async ({ page }) => {
	const adelante = page.getByRole('button', { name: 'Paso adelante' });
	const dibujo = page.locator('svg.escenario');
	const latas = dibujo.locator('g.lata');
	await page.goto('/dev/lamina?guion=G16-dos-estaciones&movimiento=ninguno');
	await adelante.click();
	await expect(dibujo.getByText('nadie', { exact: true })).toHaveCount(1);
	await expect(dibujo.locator('.marcha')).toHaveCount(0);
	await adelante.click();
	await expect(dibujo.getByText('nadie', { exact: true })).toHaveCount(0);
	await expect(dibujo.locator('.marcha')).toHaveCount(2);
	// La primera sale de su estación, y la operaria la retira antes de que entre la segunda.
	await adelante.click();
	await expect(latas).toHaveText(['1', '10']);
	await adelante.click();
	await expect(latas).toHaveText(['1', '10', /10\s*fuera/]);
	await page.getByRole('button', { name: 'Hasta el final' }).click();
	await expect(dibujo.locator('g.lata.bien')).toHaveCount(2);
	await expect(dibujo.locator('g.lata.mal')).toHaveCount(1);
	// Una cinta que nadie recoge no se mueve nunca.
	await page.goto('/dev/lamina?guion=G16-tres-cajas&movimiento=ninguno');
	await page.getByRole('button', { name: 'Hasta el final' }).click();
	await expect(dibujo.getByText('nadie', { exact: true })).toHaveCount(1);
	await expect(latas).toHaveCount(0);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de La Conservera', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 15);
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
			for (const reto of ['R16.1', 'R16.4', 'R16.5', 'R16.8', 'R16.11']) {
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
