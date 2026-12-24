// Las Cocheras del Tranvía (parada 4), jugada entera: el plan, la hucha, las dos cajas fuertes y la del distrito.
// Las respuestas se las pregunta `Jugador` al núcleo, y las cuatro paradas de antes llegan ya terminadas.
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
	test(`las Cocheras del Tranvía de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(180_000);
		await entrarCon(page, partidaEnLaParada(4, 'Rosa'));
		const jugador = new Jugador(page, 4);
		await page.getByRole('link', { name: 'Parada 4: Cocheras del Tranvía' }).click();
		await jugador.verEscena('El tranvía que no para');
		await leerElPlan(jugador, como, 10, 5);

		const retos = await abrirCaja(jugador, 'cobrador', como);
		await jugador.boton('Siguiente caja').click();
		for (const reto of await abrirCaja(jugador, 'guardagujas', como)) retos.add(reto);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Una pregunta por vuelta');
		for (const reto of await abrirCaja(jugador, 'circular', como)) retos.add(reto);
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Quince pisos');
		for (const reto of await abrirCaja(jugador, 'J04', como)) retos.add(reto);
		// Cuatro, cinco y cinco ruedas, y tres pasos en la del distrito. Al fallar, vuelven con otro código.
		if (como === 'bien') expect(retos.size).toBe(17);
		else expect(retos.size).toBeGreaterThan(17);

		await expect(page.getByText('Cocheras del Tranvía: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: La palanca de freno')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Lo que pone en el cartel');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 4: Cocheras del Tranvía' })).toContainText(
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
	['R04.25', 'leer la ficha de un `if` al que le falta el `else`'],
	['R04.26', 'encontrar el `while` que cuenta uno de menos'],
	['R04.28', 'ordenar un bucle con `continue`'],
	['R04.35', 'señalar en qué línea sigue el programa'],
	['R04.38', 'decir qué pasa al leer una pieza de más'],
	['R04.41', 'arreglar un `parse` al que le falta el tipo']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 4);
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

/** El programa de R04.39, con lo que se escriba dentro del `for`. */
const conIntentos = (dentro: string, empieza = 0) =>
	`fn main() {\n    let mut intentos = ${empieza};\n    for numero in [50, 25, 37, 40] {\n${dentro}    }\n    println!("Intentos: {intentos}");\n}`;

test('contar los intentos vale sumando antes de preguntar, o empezando en 1', async ({ page }) => {
	const suma = '        intentos += 1;\n';
	const para = '        if numero == 37 {\n            break;\n        }\n';
	for (const programa of [conIntentos(suma + para), conIntentos(para + suma, 1)]) {
		await abrirReto(page, 'R04.39');
		expect(await probarPrograma(page, programa)).toMatch(/^La rueda encaja/);
	}
	// Sumando después, el que acierta se queda sin contar.
	await abrirReto(page, 'R04.39');
	expect(await probarPrograma(page, conIntentos(para + suma))).not.toMatch(/^La rueda encaja/);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos de las Cocheras del Tranvía', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 4);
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
			for (const reto of ['R04.12', 'R04.25', 'R04.26', 'R04.28', 'R04.39']) {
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
