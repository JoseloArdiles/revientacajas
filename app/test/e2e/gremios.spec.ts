// El Barrio de los Gremios (parada 12), jugado entero: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`El Barrio de los Gremios de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(12, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 12: Barrio de los Gremios' }).click();
		await jugador.verEscena('Ni la hora');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('fundicion');
		await jugador.boton('Siguiente caja').click();
		await abrir('insignias');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Dos de tres');
		await abrir('maestros');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('La misma insignia');
		await abrir('J13');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J13.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('Barrio de los Gremios: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Insignia de gremio')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Una lima prestada');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 12: Barrio de los Gremios' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un reto de cada clase de mesa: con moldes, con insignias y con ofertas de trabajo.
for (const [reto, tipo] of [
	['R13.1', 'decir por qué ese molde no puede comparar'],
	['R13.2', 'ver que a un examen le falta una habilidad'],
	['R13.3', 'escribir lo que sale cuando cada tipo hace las cosas a su manera'],
	['R13.4', 'poner la insignia y la macro de un cartel propio'],
	['R13.7', 'elegir lo que sale con las insignias que da el Escribano'],
	['R13.8', 'decir si compila un molde que no ha anunciado su hueco'],
	['R13.37', 'señalar lo que promete una insignia, con su porqué'],
	['R13.38', 'contar las copias de un molde, con su porqué']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 12);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('la lámina enseña la casilla que falta y la copia que no se talla', async ({ page }) => {
	const alFinal = page.getByRole('button', { name: 'Hasta el final' });
	const dibujo = page.locator('svg.escenario');
	await page.goto('/dev/lamina?guion=G13-la-insignia-incompleta&movimiento=ninguno');
	await alFinal.click();
	await expect(dibujo).toContainText('sin la insignia Herramienta');
	await expect(dibujo).toContainText('sin demostrar');
	await page.goto('/dev/lamina?guion=G13-sin-insignia-no-hay-venta&movimiento=ninguno');
	await alFinal.click();
	await expect(dibujo).toContainText('no se talla para i32');
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de los Gremios', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 12);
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
			for (const reto of ['R13.1', 'R13.3', 'R13.4', 'R13.8', 'R13.37']) {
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
