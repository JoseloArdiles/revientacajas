// El Archivo Municipal (parada 6), jugado entero: el plan, las tres cajas de cada sala, la que cierra la primera y la del
// distrito. Desde aquí, las cajas mezclan ruedas de paradas anteriores: `Jugador` conoce también las de antes.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, descansar, entrarCon, leerElPlan, quieta, seExplica } from './recorrido.ts';

const HASTA_AQUI = [0, 1, 2, 3, 4, 5, 6];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`El Archivo Municipal de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(6, 'Rosa'));
		const jugador = new Jugador(page, ...HASTA_AQUI);
		await page.getByRole('link', { name: 'Parada 6: El Archivo Municipal' }).click();
		await jugador.verEscena('Un abrigo muy grande');
		await leerElPlan(jugador, como, 10, 5);

		const retos = new Set<string>();
		const abrir = async (caja: string) => {
			for (const reto of await abrirCaja(jugador, caja, como)) retos.add(reto);
		};
		await abrir('ujier');
		await jugador.boton('Siguiente caja').click();
		await abrir('fichero');
		await jugador.boton('Siguiente caja').click();
		await abrir('planos');
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Se pasa a solas');
		await abrir('J06');
		// La primera sala se cierra, pero el pestillo es de las dos: la parada sigue.
		await expect(page.getByText('El Archivo Municipal: parada terminada.')).toHaveCount(0);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Un cajón lleno de tijeras');
		await abrir('teletipo');
		await jugador.boton('Siguiente caja').click();
		await abrir('recortes');
		await jugador.boton('Siguiente caja').click();
		await abrir('hemeroteca');
		await jugador.boton('Ir a la caja del distrito').click();
		await jugador.verEscena('Una eñe en dos trozos');
		await abrir('J07');
		// Cuatro ruedas propias en cada una de las seis cajas, las mezcladas (1, 2 y 2 por sala) y los pasos de J06 y J07.
		expect(retos.size).toBeGreaterThanOrEqual(24 + 10 + 4);

		await expect(page.getByText('El Archivo Municipal: parada terminada.')).toBeVisible();
		await expect(page.getByText('Insignia nueva: Pase de visita')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('Motivo de la visita');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Parada 6: El Archivo Municipal' })).toContainText(
			'Terminada: 8 de 8 cajas'
		);
	});
}

// Las cajas del Archivo piden, además del suyo, el distrito de cada rueda mezclada. Sin conexión no pueden faltar por eso.
test('sin poder descargar las demás paradas, la caja se abre con sus ruedas', async ({ page }) => {
	await page.route(/distritos\/0[0-5]-.*\.json/, (peticion) => peticion.abort());
	await entrarCon(page, partidaEnLaParada(6, 'Rosa'));
	await page.goto('/distrito/6/caja/ujier/rueda/1');
	const jugador = new Jugador(page, 6);
	await jugador.verEscena('Un abrigo muy grande');
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await expect(page.getByText('Rueda 1 de 4')).toBeVisible();
});

test('una rueda de otra parada dice de dónde viene, y sigue ahí al recargar', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(6, 'Rosa'));
	await page.goto('/distrito/6/caja/ujier/rueda/1');
	const jugador = new Jugador(page, ...HASTA_AQUI);
	await jugador.verEscena('Un abrigo muy grande');
	for (let rueda = 1; rueda < 3; rueda++) {
		await jugador.contestar(true);
		await seExplica(page);
		await jugador.boton('Siguiente rueda').click();
	}
	const titulo = page.locator('#titulo-reto');
	const origen = page.locator('.origen');
	await expect(origen).toHaveText(/^De/);
	const antes = await titulo.innerText();
	await descansar(page);
	await page.reload();
	await expect(titulo).toHaveText(antes);
	await expect(origen).toBeVisible();
	await jugador.contestar(true);
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
});

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Los tipos de reto de esta parada que no salen igual en las anteriores.
for (const [reto, tipo] of [
	['R06.14', 'ordenar un programa con un pase de obra'],
	['R06.23', 'seguir quién mira y quién tiene la llave'],
	['R06.26', 'señalar la línea que niega el Escribano'],
	['R06.27', 'decir por qué no compila sumar sin seguir la flecha'],
	['R06.32', 'completar un programa con dos pases'],
	['R06.35', 'arreglar una función que devuelve un pase a nada'],
	['R07.12', 'decir de qué tipo es cada texto de una tabla'],
	['R07.14', 'elegir qué se le da a una función que pide un `&str`'],
	['R07.17', 'corregir a mano los bordes de un recorte'],
	['R07.47', 'escribir los tres huecos de la búsqueda']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 6);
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

		test('axe sin violaciones en los retos del Archivo', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 6);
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
			for (const reto of ['R06.11', 'R06.18', 'R06.28', 'R06.33', 'R07.12', 'R07.18', 'R07.49']) {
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
