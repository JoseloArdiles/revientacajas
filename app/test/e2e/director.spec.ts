// El director de escena y el anunciador (plan 4.15.4 y 6.5.4) en el navegador, en el banco `/dev/director`.
//
// Aquí solo está lo que no se puede ver sin navegador: las regiones que lee el lector de pantalla, saltarse la
// animación con un botón y la pestaña oculta. Qué pasos salen de cada cosa está en `unidad/director.spec.ts`.
//
// Solo en Chromium: nada de esto cambia de un navegador a otro.
import { expect, test, type Page } from '@playwright/test';
import type { Anunciador } from '../../src/lib/director/anunciador.ts';
import type { Director } from '../../src/lib/director/director.ts';

test.skip(({ browserName }) => browserName !== 'chromium', 'no cambia de un navegador a otro');

declare global {
	interface Window {
		escena: { director: Director; voz: Anunciador };
	}
}

const DISTRITO = 'Caja del distrito abierta. Pestillo 5 retirado. Nuevo rango: Oído de estetoscopio.';

const boton = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const lineas = (page: Page, lista: 'pasos' | 'sonidos' | 'anuncios') =>
	page.getByTestId(lista).locator('li');
const estado = (page: Page) => page.getByTestId('estado');
/** Las regiones del juego. SvelteKit tiene la suya, para decir el título al cambiar de página. */
const regiones = (page: Page) => page.locator('.solo-lector[aria-live]');
const educada = (page: Page) => page.locator('.solo-lector[aria-live="polite"]');
const urgente = (page: Page) => page.locator('.solo-lector[aria-live="assertive"]');

const ponerPestana = (page: Page, visible: boolean) =>
	page.evaluate((estado) => {
		Object.defineProperty(document, 'visibilityState', { value: estado, configurable: true });
		document.dispatchEvent(new Event('visibilitychange'));
	}, visible ? 'visible' : 'hidden');

/** Abre el banco y para el reloj: desde aquí, el tiempo solo pasa con `page.clock.runFor`. */
async function abrir(page: Page) {
	await page.clock.install();
	await page.goto('/dev/director');
	await page.locator('main[data-listo]').waitFor();
	await page.clock.pauseAt(await page.evaluate(() => Date.now() + 1000));
}

test.describe('las regiones que lee el lector de pantalla', () => {
	test('son dos, y siguen siendo las mismas al cambiar de pantalla y volver', async ({ page }) => {
		await abrir(page);
		await expect(regiones(page)).toHaveCount(2);
		await expect(educada(page)).toHaveAttribute('aria-atomic', 'false');
		await expect(urgente(page)).toHaveRole('alert');
		const marcadas = page.locator('.solo-lector[data-la-de-antes]');
		await regiones(page).evaluateAll((todas) => {
			for (const region of todas) region.setAttribute('data-la-de-antes', '');
		});

		await page.clock.resume(); // SvelteKit usa temporizadores para cambiar de página
		await page.getByRole('link', { name: 'Volver a la portada' }).click();
		await expect(page).toHaveURL('/');
		await page.goBack();
		await page.locator('main[data-listo]').waitFor();
		await expect(regiones(page)).toHaveCount(2);
		await expect(marcadas).toHaveCount(2);
		await boton(page, 'Sello').click();
		await expect(educada(page)).toHaveText('Sello 12 de 40.');
	});

	test('dos anuncios iguales se leen los dos, y ninguno pisa al anterior', async ({ page }) => {
		await abrir(page);
		await page.evaluate(() => {
			window.escena.voz.decir('Casi.');
			window.escena.voz.decir('Casi.');
		});
		const parrafos = educada(page).locator('p');
		// Vacía al principio: un lector no lee lo que ya estaba.
		await expect(parrafos).toHaveCount(0);
		await page.clock.runFor(100);
		await expect(parrafos).toHaveText(['Casi.']);
		await page.clock.runFor(100);
		await expect(parrafos).toHaveText(['Casi.', 'Casi.']);
		// Al rato se quitan, para que no se queden al final de la página.
		await page.clock.runFor(10_000);
		await expect(parrafos).toHaveCount(0);
	});

	test('lo urgente se lee antes que lo que está esperando', async ({ page }) => {
		await abrir(page);
		await page.evaluate(() => {
			window.escena.voz.decir('Partida guardada.');
			window.escena.voz.alertar('La partida no se ha podido guardar.');
		});
		await page.clock.runFor(100);
		await expect(urgente(page)).toHaveText('La partida no se ha podido guardar.');
		await expect(educada(page)).toBeEmpty();
		await page.clock.runFor(100);
		await expect(educada(page)).toHaveText('Partida guardada.');
	});
});

test('saltar la animación no se deja ningún paso ni ningún anuncio', async ({ page }) => {
	await abrir(page);
	await boton(page, 'Caja del distrito').click();
	await page.clock.runFor(500);
	await expect(estado(page)).toHaveText('en marcha');
	await expect(lineas(page, 'pasos')).toHaveText(['CajaDistritoAbierta, 2600 ms']);

	// Con el reloj parado: si algo esperase, no llegaría.
	await boton(page, 'Saltar la animación').click();
	await expect(estado(page)).toHaveText('quieto');
	await expect(lineas(page, 'pasos')).toHaveText([
		'CajaDistritoAbierta, 2600 ms',
		'(se salta la animación)',
		'BotinCobrado, 0 ms',
		'PestilloRetirado, 0 ms',
		'ParadaAbierta, 0 ms',
		'RangoNuevo, 0 ms'
	]);
	await expect(educada(page)).toHaveText(DISTRITO);
	// Del final de la apertura solo queda el «clac».
	await expect(lineas(page, 'sonidos').last()).toHaveText('cerca_cae');
	await page.clock.runFor(5000);
	await expect(lineas(page, 'sonidos').last()).toHaveText('cerca_cae');
});

test('con la pestaña oculta no se espera a nada, y los anuncios se leen al volver', async ({
	page
}) => {
	await abrir(page);
	await boton(page, 'Alarma general').click();
	await expect(estado(page)).toHaveText('en marcha');
	await ponerPestana(page, false);
	await expect(estado(page)).toHaveText('quieto');

	await boton(page, 'Caja del distrito').click();
	await expect(estado(page)).toHaveText('quieto');
	await expect(lineas(page, 'pasos').first()).toHaveText('CajaDistritoAbierta, 0 ms');
	await expect(lineas(page, 'sonidos')).toHaveCount(0);
	await page.clock.runFor(20_000);
	await expect(educada(page)).toBeEmpty();

	await ponerPestana(page, true);
	await page.clock.runFor(200);
	await expect(educada(page).locator('p')).toHaveText([
		'Alarma general. La bolsa pierde 20 monedas.',
		DISTRITO
	]);
});

test('la caja de ejemplo, de principio a fin', async ({ page }) => {
	await abrir(page);
	const anuncios = lineas(page, 'anuncios');
	const abrirse = boton(page, 'Girar la manivela');

	await boton(page, 'Responder mal').click();
	await expect(anuncios).toHaveText(['Esta vez no. Ha saltado la alarma. Alarmas: 1 de 3.']);
	await expect(lineas(page, 'pasos')).toHaveText(['ExplicacionLista, 200 ms']);
	// «Siguiente rueda» no espera a que el piloto acabe de latir.
	await boton(page, 'Siguiente rueda').click();
	await expect(estado(page)).toHaveText('quieto');

	for (let i = 0; i < 6 && !(await abrirse.isEnabled()); i++) {
		await boton(page, 'Responder bien').click();
		await page.clock.runFor(3000);
		const siguiente = boton(page, 'Siguiente rueda');
		if (await siguiente.isEnabled()) await siguiente.click();
	}
	await expect(estado(page)).toHaveText('esperando la manivela');
	await expect(anuncios.last()).toHaveText(
		/^La rueda encaja\. Todas las ruedas están alineadas\. \+\d+ monedas a la bolsa\.$/
	);
	await page.clock.runFor(60_000);
	await expect(estado(page)).toHaveText('esperando la manivela');

	await abrirse.click();
	await page.clock.runFor(5000);
	await expect(estado(page)).toHaveText('quieto');
	await expect(anuncios.last()).toHaveText(/^Caja abierta\. Botín: \d+ monedas\./);
});
