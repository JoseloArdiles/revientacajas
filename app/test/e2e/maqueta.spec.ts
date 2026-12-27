// La Maqueta (parada 14), jugada entera: el plan, las tres cajas, la del distrito y la escena que no se anuncia. Aquí los programas
// no se ejecutan: se prueban, y lo que se lee es la lista de `cargo test`.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`La Maqueta de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(14, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 14: La Maqueta' }).click();
		await jugador.verEscena('Más vale en cartón');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('flexo');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Por delante no se nota');
		await abrir('bastidores');
		await jugador.boton('Siguiente caja').click();
		await abrir('estreno');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Tres versiones');
		await abrir('J15');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J15.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('La Maqueta: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Ensayo general')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Todas las luces');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 14: La Maqueta' })).toContainText('Terminada: 4 de 4 cajas');

		// Con los bastidores abiertos, en la ficha del distrito hay alguien. No sale solo: hay que hacerle caso.
		await page.getByRole('link', { name: 'Parada 14: La Maqueta' }).click();
		await jugador.boton('Alguien ensaya a solas').click();
		await jugador.verEscena('Alguien ensaya a solas');
		await expect(page.getByText(/Insignias? conseguidas?: El Palanca ensaya/).first()).toBeVisible();
		await expect(jugador.boton('Alguien ensaya a solas')).toBeHidden();
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un reto de cada idea: la lista, el parte, las monedas que no llegan, los bastidores, las insignias y el resto.
for (const [reto, tipo] of [
	['R15.1', 'leer el parte de una prueba roja'],
	['R15.2', 'ver que a una ficha le falta una insignia'],
	['R15.3', 'elegir la prueba de una alarma'],
	['R15.4', 'arreglar la función que deja una prueba en rojo'],
	['R15.5', 'ver que en los bastidores faltan los planos'],
	['R15.9', 'montar una prueba, línea a línea'],
	['R15.13', 'encontrar la prueba que no se pasa'],
	['R15.16', 'decidir quién se equivoca, la función o la prueba']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 14);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('un fallo que se arregla en dos líneas marca solo la de la respuesta', async ({ page }) => {
	await abrirReto(page, 'R15.4');
	await new Jugador(page, 14).contestar(false);
	await seExplica(page);
	const falla = page.getByRole('listitem').filter({ hasText: '(la línea que falla)' });
	await expect(falla).toHaveCount(1);
	await expect(falla).toHaveAttribute('data-linea', '3');
	await expect(page.locator('section.resultado')).toContainText('Línea 3:');
});

test('un programa que se prueba se llama src/lib.rs, y lo que dice es de cargo test', async ({ page }) => {
	await abrirReto(page, 'R15.16');
	await expect(page.getByText('src/lib.rs', { exact: true }).first()).toBeVisible();
	await expect(page.getByText('test con_tres_tramos ... FAILED')).toBeVisible();
	await entrarCon(page, partidaEnLaParada(14, 'Rosa'), '/distrito/14/plan?pagina=1');
	await expect(page.getByText(/^Esto es lo que dice cargo test:?$/).first()).toBeVisible();
});

test('la lámina enciende una luz por prueba, y subraya en qué no coinciden', async ({ page }) => {
	const alFinal = page.getByRole('button', { name: 'Hasta el final' });
	const dibujo = page.locator('svg.escenario');
	await page.goto('/dev/lamina?guion=G15-una-luz-roja&movimiento=ninguno');
	await expect(dibujo).not.toContainText('FAILED');
	await alFinal.click();
	await expect(dibujo.getByText('ok', { exact: true })).toHaveCount(1);
	await expect(dibujo.getByText('FAILED', { exact: true })).toHaveCount(1);
	await expect(dibujo.locator('tspan.distinto')).toHaveText(['0', '10']);
	await page.goto('/dev/lamina?guion=G15-tres-ensayos-a-la-vez&movimiento=ninguno');
	await alFinal.click();
	await expect(dibujo.getByText('ok', { exact: true })).toHaveCount(3);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de La Maqueta', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 14);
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
			for (const reto of ['R15.1', 'R15.4', 'R15.7', 'R15.9', 'R15.16']) {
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
