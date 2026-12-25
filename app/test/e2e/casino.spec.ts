// El Casino Oriente (parada 8), jugado entero: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`El Casino Oriente de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(240_000);
		await entrarCon(page, partidaEnLaParada(8, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 8: Casino Oriente' }).click();
		await jugador.verEscena('Un poco en cada casilla');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('tragaperras');
		await jugador.boton('Siguiente caja').click();
		await abrir('ruleta');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Vacío no es un número');
		await abrir('banca');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('La aguja de la alarma');
		await abrir('J09');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J09.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('Casino Oriente: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Todas las rampas')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Elige casilla');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 8: Casino Oriente' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Los retos en los que se completan las rampas, se arregla una o se busca la que falta.
for (const [reto, tipo] of [
	['R09.4', 'poner la boca de las dos rampas de un apartado'],
	['R09.10', 'completar un `match` de perchas'],
	['R09.14', 'escribir la posición de un selector'],
	['R09.16', 'señalar la posición que se ha quedado sin rampa'],
	['R09.18', 'elegir cómo se llena un compartimento'],
	['R09.20', 'decir si un apartado puede llenarse después'],
	['R09.37', 'señalar la rampa por la que baja una ficha'],
	['R09.47', 'completar las rampas de la alarma'],
	['R09.49', 'arreglar la rampa que no deja llegar a la policía']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 8);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('de un cambio que no vale se cuenta lo que hace, y no el error que había antes', async ({ page }) => {
	const jugador = new Jugador(page, 8);
	await abrirReto(page, 'R09.25');
	await page.getByLabel('propina.unwrap()').check();
	await jugador.boton('Probar combinación').click();
	await seExplica(page);
	const parte = page.getByRole('region', { name: 'Parte de la inspectora' });
	await expect(parte).toContainText('called `Option::unwrap()` on a `None` value');
	await expect(page.locator('section.resultado')).not.toContainText('no compila.');
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos del Casino', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 8);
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
			for (const reto of ['R09.1', 'R09.4', 'R09.8', 'R09.18', 'R09.37', 'R09.47']) {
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
