// El Barrio de los Casilleros (parada 1), jugado entero: el plan, la hucha, las dos cajas fuertes y la del
// distrito. Las respuestas se las pregunta `Jugador` al núcleo, y el prólogo llega ya terminado.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, descansar, leerElPlan, quieta, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/** Entra en el plano con el prólogo ya hecho. */
async function llegar(page: Page) {
	const archivo = {
		name: 'prologo.json',
		mimeType: 'application/json',
		buffer: Buffer.from(partidaEnLaParada(1, 'Rosa'))
	};
	await page.goto('/dev/partidas');
	const ventana = page.waitForEvent('filechooser');
	await page.getByRole('button', { name: 'Importar' }).click();
	await (await ventana).setFiles(archivo);
	await expect(page.getByRole('listitem')).toContainText('Rosa');
	await page.goto('/plano');
}

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`el Barrio de los Casilleros de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(180_000);
		await llegar(page);
		const jugador = new Jugador(page, 1);
		await page.getByRole('link', { name: 'Barrio de los Casilleros' }).click();
		await jugador.verEscena('El Bar La Ganzúa');
		await leerElPlan(jugador, como, 8, 4);

		const retos = await abrirCaja(jugador, 'mostrador', como);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('El carrito de la esquina');
		for (const reto of await abrirCaja(jugador, 'apartados', como)) retos.add(reto);
		await jugador.boton('Siguiente caja').click();
		for (const reto of await abrirCaja(jugador, 'trastienda', como)) retos.add(reto);
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Tres fallos y dos fichas');
		for (const reto of await abrirCaja(jugador, 'J01', como)) retos.add(reto);
		// Cuatro, cinco y cinco ruedas, y tres pasos en la del distrito. Al fallar, vuelven con otro código.
		if (como === 'bien') expect(retos.size).toBe(17);
		else expect(retos.size).toBeGreaterThan(17);

		await expect(page.getByText('Barrio de los Casilleros: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Lacre y bisagra')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Noche tranquila');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Barrio de los Casilleros' })).toContainText(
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
	['R01.19', 'arreglar escribiendo en las zonas'],
	['R01.20', 'arreglar eligiendo'],
	['R01.6', 'la tabla de una traza'],
	['R01.23', 'escribir el programa entero']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 1);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

test('un programa que no se conoce no es un fallo: se puede probar fuera', async ({ page }) => {
	await abrirReto(page, 'R01.24');
	const editor = page.locator('.cm-content');
	await editor.fill('fn main() {\n    let botin = 65;\n    println!("Botín: {botin}");\n}');
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	await expect(page.locator('#titulo-resultado')).toBeVisible();
	const enlace = page.getByRole('link', { name: /Playground/ });
	await expect(enlace).toHaveAttribute('href', /^https:\/\/play\.rust-lang\.org\/\?/);
});

test('la tabla se rellena con el teclado, y dice qué casillas no eran', async ({ page }) => {
	await abrirReto(page, 'R01.6');
	const casilla = (nombre: string) => page.getByRole('textbox', { name: nombre });
	await casilla('dinero, tras la línea 2').focus();
	await page.keyboard.type('60');
	await page.keyboard.press('ArrowDown');
	await expect(casilla('dinero, tras la línea 3')).toBeFocused();
	await page.keyboard.press('ArrowUp');
	await page.keyboard.press('Enter');
	await expect(casilla('precio, tras la línea 2')).toBeFocused();
	// Sin terminar no se prueba: lleva a la primera casilla vacía.
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	await expect(casilla('precio, tras la línea 2')).toBeFocused();

	// Todo bien menos la última, que se queda sin la suma.
	const tabla = ['60', '-', '60', '40', '20', '40', '60', '40', '60', '40'];
	const casillas = page.locator('.respuesta table input');
	for (const [i, valor] of tabla.entries()) await casillas.nth(i).fill(valor);
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	await expect(page.locator('td.bien')).toHaveCount(9);
	await expect(page.locator('td.mal')).toHaveText(/40.*45/s);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los tipos de reto nuevos', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 1);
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
			for (const reto of ['R01.6', 'R01.19', 'R01.20', 'R01.23', 'R01.29']) {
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
