// La Calle de los Oficios (parada 3), jugada entera: el plan, la hucha, las dos cajas fuertes y la del distrito.
// Las respuestas se las pregunta `Jugador` al núcleo, y las tres paradas de antes llegan ya terminadas.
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
	test(`la Calle de los Oficios de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(180_000);
		await entrarCon(page, partidaEnLaParada(3, 'Rosa'));
		const jugador = new Jugador(page, 3);
		await page.getByRole('link', { name: 'Parada 3: Calle de los Oficios' }).click();
		await jugador.verEscena('Cada uno a lo suyo');
		await leerElPlan(jugador, como, 10, 5);

		const retos = await abrirCaja(jugador, 'sastreria', como);
		await jugador.boton('Siguiente caja').click();
		for (const reto of await abrirCaja(jugador, 'relojeria', como)) retos.add(reto);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('La caja vacía');
		for (const reto of await abrirCaja(jugador, 'cerrajeria', como)) retos.add(reto);
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Una línea por cajón');
		for (const reto of await abrirCaja(jugador, 'J03', como)) retos.add(reto);
		// Cuatro, cinco y cinco ruedas, y tres pasos en la del distrito. Al fallar, vuelven con otro código.
		if (como === 'bien') expect(retos.size).toBe(17);
		else expect(retos.size).toBeGreaterThan(17);

		await expect(page.getByText('Calle de los Oficios: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Lo último, sin punto y coma')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('La puerta del fondo');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 3: Calle de los Oficios' })).toContainText(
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
	['R03.17', 'elegir lo que devuelve cada función'],
	['R03.25', 'seguir una llamada de ida y vuelta'],
	['R03.28', 'ordenar las líneas de un bloque'],
	['R03.33', 'leer la ficha de una función que no entrega nada'],
	['R03.36', 'escribir un programa con dos funciones'],
	['R03.42', 'arreglar un programa que compila y no hace lo que debe']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 3);
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

/** Escribe un programa en el editor y lo prueba. */
async function probarPrograma(page: Page, programa: string) {
	await page.locator('.cm-content').fill(programa);
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	return seExplica(page);
}

test('una función propia vale antes o después de `main`, y con los nombres que se quiera', async ({ page }) => {
	const main = 'fn main() {\n    println!("Total: {}", factura(3, 20));\n}';
	const factura = 'fn factura(llaves: u32, cada_una: u32) -> u32 {\n    5 + llaves * cada_una\n}';
	for (const programa of [`${main}\n\n${factura}`, `${factura}\n\n${main}`]) {
		await abrirReto(page, 'R03.35');
		expect(await probarPrograma(page, programa)).toMatch(/^La rueda encaja/);
	}
	await abrirReto(page, 'R03.35');
	const sinEntregar = factura.replace('cada_una\n', 'cada_una;\n');
	expect(await probarPrograma(page, `${main}\n\n${sinEntregar}`)).not.toMatch(/^La rueda encaja/);
});

test('un arreglo que compila pero sigue imprimiendo lo mismo no abre la rueda, y se dice por qué', async ({
	page
}) => {
	await abrirReto(page, 'R03.42');
	const zonas = page.locator('.codigo .hueco');
	await zonas.nth(0).fill('let mut dinero = 100;');
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	await expect(page.locator('section.resultado')).toContainText('la función trabaja con su copia');
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de la Calle de los Oficios', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 3);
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
			for (const reto of ['R03.17', 'R03.25', 'R03.28', 'R03.34', 'R03.36']) {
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
