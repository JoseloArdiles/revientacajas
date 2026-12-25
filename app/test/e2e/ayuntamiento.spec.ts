// El Ayuntamiento (parada 9), jugado entero: el plan, las tres cajas y la del distrito. Las cajas mezclan ruedas de paradas
// anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`El Ayuntamiento de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(240_000);
		await entrarCon(page, partidaEnLaParada(9, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 9: El Ayuntamiento' }).click();
		await jugador.verEscena('Número, y a esperar');
		await leerElPlan(jugador, como, 10, 6);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('polizas');
		await jugador.boton('Siguiente caja').click();
		await abrir('registro');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Una tarjeta con escudo');
		await abrir('urbanismo');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Ni un letrero de más');
		await abrir('J10');
		// Cuatro ruedas propias en cada una de las tres cajas, las mezcladas (1, 2 y 2) y los pasos de J10.
		expect(retos.size).toBeGreaterThanOrEqual(12 + 5 + 3);

		await expect(page.getByText('El Ayuntamiento: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Atención al público')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Ya es mañana');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 9: El Ayuntamiento' })).toContainText('Terminada: 4 de 4 cajas');
	});
}

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Los retos con más archivos a la vista, los de rutas y los de poner un `pub`.
for (const [reto, tipo] of [
	['R10.2', 'decir por qué no compila un campo privado'],
	['R10.4', 'elegir qué falta para que cuente otro archivo'],
	['R10.12', 'poner en el hueco el nombre de la biblioteca'],
	['R10.13', 'ordenar un módulo sin poner la línea que sobra'],
	['R10.16', 'elegir la ruta que llega a otro departamento'],
	['R10.17', 'poner el `pub` que falta'],
	['R10.18', 'señalar la puerta que para el camino'],
	['R10.38', 'mirar `Cargo.toml` para contestar']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 9);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('un reto con varios archivos enseña cada uno con su nombre, y no se lleva al Playground', async ({ page }) => {
	const jugador = new Jugador(page, 9);
	const alPlayground = page.getByRole('link', { name: /Playground/ });
	await abrirReto(page, 'R10.4');
	await expect(page.getByText('src/main.rs', { exact: true }).first()).toBeVisible();
	await expect(page.getByRole('region', { name: 'Archivo src/tienda.rs' })).toContainText('pub fn precio() -> u32');
	// Allí cabe un archivo, y `rand` viene puesto: lo que aquí no compila allí podría compilar.
	await abrirReto(page, 'R10.5');
	await expect(page.getByRole('region', { name: 'Archivo Cargo.toml' })).toContainText('[dependencies]');
	await jugador.contestar(true);
	await seExplica(page);
	await expect(alPlayground).toHaveCount(0);
	await abrirReto(page, 'R10.1');
	await jugador.contestar(true);
	await seExplica(page);
	await expect(alPlayground).toHaveCount(1);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos del Ayuntamiento', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 9);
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
			for (const reto of ['R10.1', 'R10.4', 'R10.12', 'R10.18', 'R10.38']) {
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
