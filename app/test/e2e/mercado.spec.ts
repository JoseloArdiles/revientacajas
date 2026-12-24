// El Mercado de Pesos y Medidas (parada 2), jugado entero: el plan, la hucha, las dos cajas fuertes y la del
// distrito. Las respuestas se las pregunta `Jugador` al núcleo, y las dos paradas de antes llegan ya terminadas.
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
	test(`el Mercado de Pesos y Medidas de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(180_000);
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'));
		const jugador = new Jugador(page, 2);
		await page.getByRole('link', { name: 'Parada 2: Mercado de Pesos y Medidas' }).click();
		await jugador.verEscena('La báscula que no marca más');
		await leerElPlan(jugador, como, 10, 4);

		const retos = await abrirCaja(jugador, 'especias', como);
		await jugador.boton('Siguiente caja').click();
		for (const reto of await abrirCaja(jugador, 'basculas', como)) retos.add(reto);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('La otra báscula');
		for (const reto of await abrirCaja(jugador, 'lonja', como)) retos.add(reto);
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('La casa de empeños');
		for (const reto of await abrirCaja(jugador, 'J02', como)) retos.add(reto);
		// Cuatro, cinco y cinco ruedas, y tres pasos en la del distrito. Al fallar, vuelven con otro código.
		if (como === 'bien') expect(retos.size).toBe(17);
		else expect(retos.size).toBeGreaterThan(17);

		await expect(page.getByText('Mercado de Pesos y Medidas: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Ojo de tasador')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Ni un cero de más');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 2: Mercado de Pesos y Medidas' })).toContainText(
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
	['R02.19', 'marcar varias opciones'],
	['R02.2', 'tres huecos con fichas'],
	['R02.6', 'un programa que compila y se detiene al ejecutar'],
	['R02.20', 'leer una ficha del Escribano']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 2);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('con varias buenas, acertar solo una no abre la rueda', async ({ page }) => {
	await abrirReto(page, 'R02.19');
	await page.getByRole('checkbox', { name: /La edad de un cliente/ }).check();
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	await expect(page.locator('section.resultado')).toContainText('Falta 1 opción');
});

test('al arreglar solo lo que enseña la ficha, avisa de lo que queda por salir', async ({ page }) => {
	await abrirReto(page, 'R02.30');
	const zonas = page.locator('.codigo .hueco');
	for (const [i, valor] of ['12.0', 'u8', "'T'"].entries()) await zonas.nth(i).fill(valor);
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	await expect(page.locator('section.resultado')).toContainText('250 más 6 no caben en un u8');
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos del Mercado', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 2);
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
			for (const reto of ['R02.2', 'R02.6', 'R02.18', 'R02.19', 'R02.20']) {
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
