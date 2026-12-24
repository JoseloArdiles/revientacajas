// El Mercado de Pesos y Medidas (parada 2), jugado entero: el plan, la hucha, las dos cajas fuertes y la del
// distrito. Las respuestas se las pregunta `Jugador` al núcleo, y las dos paradas de antes llegan ya terminadas.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, descansar, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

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
	['R02.2', 'elegir el tipo de cada dato en una tabla'],
	['R02.11', 'un hueco con fichas'],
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

test('al elegir tipos, uno que vale sin ser el mejor cuenta, y se dice cuál lo es', async ({ page }) => {
	await abrirReto(page, 'R02.2');
	const tipo = (dato: string) => page.getByRole('combobox', { name: `Tipo ${dato}` });
	const saldo = tipo('Saldo de un cliente, que puede bajar de cero');
	await saldo.selectOption('i32');
	// Con el teclado se pasa de una fila a otra, y lo que falta se dice en vez de no hacer nada.
	await saldo.press('Tab');
	const gramos = tipo('Gramos de una pieza: las hay de hasta 900');
	await expect(gramos).toBeFocused();
	await gramos.selectOption('i32');
	await page.keyboard.press('Control+Enter');
	await expect(page.getByRole('alert')).toHaveText('Elige el tipo que falta antes de probar.');
	const precio = tipo('Precio de cada gramo');
	await expect(precio).toBeFocused();
	await precio.selectOption('f64');
	await page.keyboard.press('Control+Enter');
	expect(await seExplica(page)).toBe('La rueda encaja');
	await expect(page.getByRole('row', { name: /^Gramos de una pieza/ })).toContainText('Vale. Mejor aún, u32');
	await expect(page.locator('section.resultado')).toContainText('un peso no baja de cero');
});

test('lo que se lee después de contestar y al margen se apunta', async ({ page }) => {
	const errores: string[] = [];
	page.on('console', (m) => m.type() === 'error' && errores.push(m.text()));
	// Ningún reto de esta versión trae un aviso del compilador: se le pone uno al de la página 4 del plan.
	await page.route('**/contenido/distritos/02-*.json', async (ruta) => {
		const respuesta = await ruta.fetch();
		const distrito = (await respuesta.json()) as { retos: { id: string; avisos?: object[] }[] };
		distrito.retos.find((r) => r.id === 'R02.1')!.avisos = [
			{
				codigo: 'unused_variables',
				linea: 2,
				texto: 'warning: unused variable: `parte`\n --> src/main.rs:2:9',
				partes: [{ clase: 'Mensaje', original: 'unused variable: `parte`', traduccion: 'No se usa `parte`.', en: 9 }]
			}
		];
		await ruta.fulfill({ response: respuesta, json: distrito });
	});
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/plan?pagina=4');
	const jugador = new Jugador(page, 2);
	await jugador.contestar(true);
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);

	const otras = page.getByRole('group').filter({ hasText: 'Por qué no eran las demás opciones' });
	await otras.locator('summary').click();
	await expect(otras.locator('.otra')).toHaveCount(3);
	await expect(otras.locator('.otra p').first()).toHaveText(/\S.{15,}/s);
	const nota = page.getByRole('group').filter({ hasText: 'Nota al margen.' });
	await expect(nota.locator('summary')).toHaveText(/No se usa parte\./);
	await nota.locator('summary').click();
	await expect(nota.getByRole('region', { name: 'Mensaje de rustc, línea 2' })).toBeVisible();
	await descansar(page);

	// Un detalle de los que esconde el plan: es una de las pistas del giro.
	await page.goto('/distrito/2/plan?pagina=8');
	const quemadura = page.getByText(/asoma una quemadura vieja/);
	await expect(quemadura).toBeHidden();
	await page.getByText('Mirar de cerca').click();
	await expect(quemadura).toBeVisible();
	await descansar(page);

	for (const [insignia, lleva] of [
		['y_por_que_no_la_otra', 'Llevas 1 de 15.'],
		['notas_al_margen', 'Llevas 1 de 10.']
	] as const) {
		await page.goto(`/insignias?ver=${insignia}`);
		await expect(page.getByText(lleva)).toBeVisible();
	}
	expect(errores).toEqual([]);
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
