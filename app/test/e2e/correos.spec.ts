// Correos y Telégrafos (parada 11), jugado entero: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`Correos y Telégrafos de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(11, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 11: Correos y Telégrafos' }).click();
		await jugador.verEscena('Vuelve a quien preguntó');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('sellos');
		await jugador.boton('Siguiente caja').click();
		await abrir('reparto');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Venía vacío');
		await abrir('telegrafos');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Uno por uno');
		await abrir('J12');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J12.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('Correos y Telégrafos: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Telegrama devuelto')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Doblado por donde estaba');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 11: Correos y Telégrafos' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un reto de cada clase de mesa: con telegramas, con tubos y con motivos.
for (const [reto, tipo] of [
	['R12.1', 'decir por qué ese tubo no lleva a ninguna parte'],
	['R12.3', 'escribir lo que sale cuando un telegrama vuelve con un error'],
	['R12.5', 'poner la ficha que convierte un apartado en un telegrama'],
	['R12.6', 'casar tres motivos en inglés con tres textos'],
	['R12.7', 'señalar la línea del motivo que no encaja'],
	['R12.8', 'elegir entre pánico y `Result`, con su porqué'],
	['R12.9', 'poner la rampa que le falta a un telegrama'],
	['R12.11', 'señalar la línea en la que se para el programa']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 11);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('la lámina enseña el tubo que devuelve el error y el que no lleva a ninguna parte', async ({ page }) => {
	const alFinal = page.getByRole('button', { name: 'Hasta el final' });
	const dibujo = page.locator('svg.escenario');
	await page.goto('/dev/lamina?guion=G12-el-tubo&movimiento=ninguno');
	for (let paso = 1; paso < 5; paso++) await page.getByRole('button', { name: 'Paso adelante' }).click();
	await expect(dibujo).toContainText('vuelve por el tubo');
	await page.goto('/dev/lamina?guion=G12-el-tubo-que-no-va-a-ninguna-parte&movimiento=ninguno');
	await alFinal.click();
	await expect(dibujo).toContainText('este tubo no lleva a ninguna parte');
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de Correos', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 11);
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
			for (const reto of ['R12.1', 'R12.3', 'R12.6', 'R12.8', 'R12.9']) {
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
