// La Jefatura (parada 7), jugada entera: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`La Jefatura de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(240_000);
		await entrarCon(page, partidaEnLaParada(7, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 7: La Jefatura' }).click();
		await jugador.verEscena('De frente y de perfil');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('centralita');
		await jugador.boton('Siguiente caja').click();
		await abrir('fichas');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Un renglón en blanco');
		await abrir('deposito');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Con su permiso');
		await abrir('J08');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J08.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('La Jefatura: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Ficha bien rellena')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Con buena letra');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 7: La Jefatura' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Los retos en los que se eligen firmas, se siguen fichas o se arreglan sus programas.
for (const [reto, tipo] of [
	['R08.4', 'elegir la firma de tres métodos'],
	['R08.8', 'señalar la llamada que se lleva la ficha'],
	['R08.14', 'elegir qué le falta a una ficha a medias'],
	['R08.16', 'ordenar un programa que corrige un campo'],
	['R08.26', 'elegir con qué se enseña una ficha'],
	['R08.27', 'marcar los campos que siguen en la ficha vieja'],
	['R08.32', 'encontrar la llamada con los datos cambiados'],
	['R08.34', 'decir qué imprime un método que se queda la ficha'],
	['R08.47', 'escribir las tres firmas de la caja']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 7);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de la Jefatura', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 7);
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
			for (const reto of ['R08.4', 'R08.17', 'R08.19', 'R08.27', 'R08.32', 'R08.47']) {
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
