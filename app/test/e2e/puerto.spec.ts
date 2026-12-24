// El Puerto (parada 5), jugado entero: el plan, la hucha, las dos cajas fuertes y la del distrito.
// Las respuestas se las pregunta `Jugador` al núcleo, y las cinco paradas de antes llegan ya terminadas.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`El Puerto de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(180_000);
		await entrarCon(page, partidaEnLaParada(5, 'Rosa'));
		const jugador = new Jugador(page, 5);
		await page.getByRole('link', { name: 'Parada 5: El Puerto' }).click();
		await jugador.verEscena('Ni copias ni duplicados');
		await leerElPlan(jugador, como, 10, 5);

		const retos = await abrirCaja(jugador, 'consigna', como);
		await jugador.boton('Siguiente caja').click();
		for (const reto of await abrirCaja(jugador, 'aduana', como)) retos.add(reto);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Pesa siete');
		for (const reto of await abrirCaja(jugador, 'muelle', como)) retos.add(reto);
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Sardinas que hacen tictac');
		for (const reto of await abrirCaja(jugador, 'J05', como)) retos.add(reto);
		// Cuatro, cinco y cinco ruedas, y tres pasos en la del distrito. Al fallar, vuelven con otro código.
		if (como === 'bien') expect(retos.size).toBe(17);
		else expect(retos.size).toBeGreaterThan(17);

		await expect(page.getByText('El Puerto: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Una llave, un dueño')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Algo de Ferrán');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 5: El Puerto' })).toContainText(
			'Terminada: 4 de 4 cajas'
		);
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

for (const [reto, tipo] of [
	['R05.15', 'ordenar un programa que encarga una taquilla gemela'],
	['R05.16', 'arreglar un rótulo que tiene que crecer'],
	['R05.19', 'leer la ficha de un `String` ya entregado'],
	['R05.20', 'escribir lo que imprimen dos fotocopias'],
	['R05.22', 'seguir quién tiene la llave en cada línea'],
	['R05.24', 'señalar dónde vuelve la llave'],
	['R05.49', 'elegir uno de los dos arreglos que valen']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 5);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('en la traza de propiedad se elige el estado, y la segunda columna cabe en un móvil', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await abrirReto(page, 'R05.22');
	await expect(page.getByText('Elige cómo está cada variable después de cada línea.')).toBeVisible();
	const casillas = page.locator('.respuesta table select');
	for (const casilla of await casillas.all()) await casilla.selectOption('dueño');
	const tabla = page.locator('.respuesta .marco');
	expect(await tabla.evaluate((e) => e.scrollWidth - e.clientWidth)).toBeLessThanOrEqual(1);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de El Puerto', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 5);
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
			for (const reto of ['R05.11', 'R05.19', 'R05.22', 'R05.49']) {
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
