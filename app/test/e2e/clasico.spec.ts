// La máquina del Tuerto (P36): una noche del juego de terminal, con su propio monedero y sin tocar la partida.
import { expect, test, type Page } from '@playwright/test';
import { laQueMasDice, loQueDiria, partidaEnLaParada, todasLasCombinaciones } from './jugador.ts';
import { descansar, entrarCon } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const boton = (page: Page, nombre: string | RegExp) => page.getByRole('button', { name: nombre });
const titular = (page: Page, nombre: string | RegExp) => page.getByRole('heading', { level: 2, name: nombre });
const filas = (page: Page) => page.locator('main ol:not(.noche) li');

async function teclear(page: Page, cifras: readonly number[]) {
	await page.getByRole('spinbutton', { name: 'Rueda 1 de' }).focus();
	for (const cifra of cifras) await page.keyboard.press(String(cifra));
	await page.keyboard.press('Enter');
}

/** Lo que ha contestado la cerradura a un intento, en el orden de las ruedas. */
const contestado = (page: Page, intento: number) =>
	filas(page)
		.nth(intento - 1)
		.locator('.respuesta')
		.evaluateAll((unas) =>
			unas.map((una) => una.className.match(/EnSuSitio|EnOtroSitio|NoEsta/)?.[0]).join()
		);

/** Abre la hucha de delante descartando combinaciones, como en la taquilla. */
async function abrirLaHucha(page: Page) {
	const todas = todasLasCombinaciones();
	let posibles = todas;
	for (let intento = 1; intento <= 6; intento++) {
		const prueba = intento === 1 ? [0, 1, 2] : laQueMasDice(todas, posibles);
		await teclear(page, prueba);
		await expect(filas(page)).toHaveCount(intento);
		if (await titular(page, 'Caja abierta').isVisible()) return;
		const dice = await contestado(page, intento);
		posibles = posibles.filter((c) => loQueDiria(c, prueba) === dice);
	}
	throw new Error('No se ha abierto la hucha en seis intentos');
}

test('se entra por la trastienda, se compra, se abre una hucha y el botín se queda en la máquina', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/trastienda');
	const lasMias = await page.getByTestId('monedas').innerText();
	await page.getByRole('link', { name: 'La máquina del Tuerto' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'La máquina del Tuerto' })).toBeFocused();
	await expect(page.getByText('Monedas de la máquina: 60')).toBeVisible();

	await boton(page, 'Comprar por 40 monedas el estetoscopio').click();
	await expect(page.getByText('Monedas de la máquina: 20')).toBeVisible();
	// Con 20 ya no llega para nada más.
	await expect(boton(page, /^Comprar por 30/)).toBeDisabled();
	// Jugar una vez ya da la insignia.
	await expect(page.getByText('Insignia conseguida: Vieja escuela', { exact: true })).toBeVisible();

	await boton(page, 'Ir a la caja 1: hucha').click();
	await expect(page.getByRole('spinbutton', { name: 'Rueda 1 de 3' })).toBeFocused();
	await boton(page, /^Usar el estetoscopio/).click();
	await expect(page.getByText(/El estetoscopio ha oído: rueda \d, un \d/)).toBeVisible();
	await expect(boton(page, /^Usar el estetoscopio/)).toBeHidden();

	await abrirLaHucha(page);
	await expect(titular(page, 'Caja abierta')).toBeFocused();
	const texto = await page.getByText(/^Monedas de la máquina/).innerText();
	expect(Number(texto.replace(/\D/g, ''))).toBeGreaterThanOrEqual(60);
	await expect(page.getByRole('list', { name: 'Las cajas de esta noche' })).toContainText('abierta');

	// Al volver, la partida tiene lo mismo. Y la noche sigue donde estaba.
	await page.getByRole('link', { name: 'Volver a la trastienda' }).click();
	await expect(page.getByTestId('monedas')).toHaveText(lasMias);
	await descansar(page);
	await page.goto('/clasico');
	await expect(boton(page, 'Ir a la caja 2: hucha')).toBeVisible();
});

test('una combinación con cifras repetidas no gasta intento, y con dos alarmas te pillan', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/clasico');
	await boton(page, 'Ir a la caja 1: hucha').click();
	await expect(page.getByText('Quedan 6 intentos.')).toBeVisible();
	await boton(page, 'Probar combinación').click();
	await expect(page.getByRole('alert').filter({ hasText: 'Falta la cifra de la rueda 1.' })).toBeVisible();
	await teclear(page, [3, 3, 3]);
	await expect(page.getByRole('alert').filter({ hasText: /distinta|repet/i })).toBeVisible();
	await expect(page.getByText('Quedan 6 intentos.')).toBeVisible();

	for (const caja of [1, 2]) {
		if (caja === 2) {
			await boton(page, 'Ir a la caja 2: hucha').click();
			await expect(page.getByRole('spinbutton', { name: 'Rueda 1 de 3' })).toBeFocused();
		}
		// Seis veces la misma: o es la buena a la primera (una de cada 720) o salta la alarma.
		for (let i = 1; i <= 6; i++) {
			await teclear(page, [7, 0, 4]);
			await expect(filas(page)).toHaveCount(i);
		}
		await expect(titular(page, caja === 1 ? 'Ha saltado la alarma' : 'Te han pillado')).toBeFocused();
		await expect(page.getByRole('main').getByText(/La combinación era \d \d \d/)).toBeVisible();
	}
	await expect(page.getByText('Alarmas: 2 de 2')).toBeVisible();
	await expect(page.getByText('Acabas la noche con 30 monedas')).toBeVisible();

	await boton(page, 'Otra noche').click();
	await expect(titular(page, 'Una noche en Herrumbre')).toBeFocused();
	await expect(page.getByText('Monedas de la máquina: 60')).toBeVisible();
	await expect(page.getByText('Alarmas: 0 de 2')).toBeVisible();
});

test('dejar las cajas no es una alarma, y las de cuatro y cinco cifras caben en un móvil', async ({ page }) => {
	await page.setViewportSize({ width: 320, height: 700 });
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/clasico');
	for (const [caja, cifras] of [3, 3, 4, 4, 5].entries()) {
		await boton(page, new RegExp(`^Ir a la caja ${caja + 1}`)).click();
		await expect(page.getByRole('spinbutton', { name: `Rueda 1 de ${cifras}` })).toBeFocused();
		await teclear(page, [1, 2, 3, 4, 5].slice(0, cifras));
		await expect(filas(page)).toHaveCount(1);
		const sobra = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
		expect(sobra, `la caja ${caja + 1}`).toBeLessThanOrEqual(0);
		await boton(page, 'Dejar esta caja').click();
	}
	await expect(titular(page, 'Se hace de día')).toBeFocused();
	await expect(page.getByText('Alarmas: 0 de 2')).toBeVisible();
});
