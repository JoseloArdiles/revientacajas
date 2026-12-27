// E2E-19 (plan 7.6.4): los atajos de una tecla se pueden apagar y cambiar, no actúan dentro de un campo de texto, y las
// pantallas y la hoja de atajos leen siempre los mismos.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador } from './jugador.ts';
import { quieta, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const cambiar = (page: Page, que: string) =>
	page.getByRole('button', { name: new RegExp(`^Cambiar la tecla de «${que}»`) });
const campo = (page: Page) => page.getByRole('textbox', { name: /^Tecla nueva para/ });
/** Pulsa «Cambiar» y espera a que el campo esté listo: WebKit tarda unas centésimas, menos que cualquier persona. */
async function empezarACambiar(page: Page, que: string) {
	await cambiar(page, que).click();
	await expect(campo(page)).toBeFocused();
}
const laLamina = (page: Page) => page.getByRole('region', { name: 'Lámina del reto' });

async function enAjustes(page: Page) {
	await page.goto('/ajustes/accesibilidad');
	await expect(page.getByRole('heading', { level: 3, name: 'Cambiar los atajos' })).toBeVisible();
}

test('se cambia una tecla, y cambia en la pantalla que la usa y en la hoja de atajos', async ({ page }) => {
	await enAjustes(page);
	await empezarACambiar(page, 'Ver la lámina paso a paso, o cerrarla');
	await page.keyboard.press('x');
	await expect(page.getByText('Ver la lámina paso a paso, o cerrarla: ahora, con X.')).toBeVisible();
	await expect(cambiar(page, 'Ver la lámina paso a paso, o cerrarla')).toBeFocused();
	await expect(page.getByText('De serie, L')).toBeVisible();

	await page.keyboard.press('?');
	const hoja = page.getByRole('dialog', { name: 'Atajos de teclado' });
	await expect(hoja.locator('kbd', { hasText: /^X$/ })).toHaveCount(1);
	await expect(hoja.locator('kbd', { hasText: /^L$/ })).toHaveCount(0);

	// En una rueda ya contestada, la abre la X, y no la L.
	const jugador = new Jugador(page, 5);
	await page.goto('/dev/reto/R05.18');
	await jugador.contestar(false);
	await seExplica(page);
	await expect(jugador.boton('Ver la lámina paso a paso')).toHaveAttribute('aria-keyshortcuts', 'X');
	await page.keyboard.press('l');
	await expect(laLamina(page)).toHaveCount(0);
	await page.keyboard.press('x');
	await expect(laLamina(page)).toBeFocused();
});

test('si ya es de otro, se avisa y se intercambian; se deshace y se vuelve a los de serie', async ({ page }) => {
	await enAjustes(page);
	await empezarACambiar(page, 'No lo sé todavía');
	await page.keyboard.press('p');
	await expect(page.getByRole('alert')).toContainText('«P» ya es de otro atajo: «Pedir una pista»');
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
	await page.getByRole('button', { name: 'Intercambiarlas' }).click();
	await expect(cambiar(page, 'No lo sé todavía')).toHaveAccessibleName(/ahora P$/);
	await expect(cambiar(page, 'Pedir una pista')).toHaveAccessibleName(/ahora N$/);
	// Se guarda: sigue así al volver.
	await page.reload();
	await expect(cambiar(page, 'Pedir una pista')).toHaveAccessibleName(/ahora N$/);

	await page.getByRole('button', { name: 'Volver a los de serie' }).click();
	await expect(cambiar(page, 'Pedir una pista')).toHaveAccessibleName(/ahora P$/);
	await page.getByRole('button', { name: 'Deshacer' }).click();
	await expect(cambiar(page, 'Pedir una pista')).toHaveAccessibleName(/ahora N$/);
});

test('las del navegador, Intro y Escape no se pueden poner', async ({ page }) => {
	await enAjustes(page);
	const boton = cambiar(page, 'Abrir el Cuaderno, o cerrarlo');
	await empezarACambiar(page, 'Abrir el Cuaderno, o cerrarlo');
	for (const tecla of ['Control+j', '?', 'Enter', 'ArrowDown']) {
		await page.keyboard.press(tecla);
		await expect(page.getByRole('alert').locator('p')).toBeVisible();
		await expect(campo(page)).toBeFocused();
	}
	// Escape la deja como estaba, y el foco vuelve al botón.
	await page.keyboard.press('Escape');
	await expect(boton).toBeFocused();
	await expect(boton).toHaveAccessibleName(/ahora C$/);
	await expect(page.getByRole('button', { name: 'Volver a los de serie' })).toHaveCount(0);
});

test('no actúan mientras se escribe, y apagados solo quedan los que llevan Ctrl o Alt', async ({ page }) => {
	await enAjustes(page);
	await empezarACambiar(page, 'Ver u ocultar el mensaje original de rustc');
	await page.keyboard.press('Alt+o');
	await expect(cambiar(page, 'Ver u ocultar el mensaje original de rustc')).toHaveAccessibleName(/ahora Alt \+ O$/);
	await page.getByRole('switch', { name: 'Atajos de una tecla' }).click();

	const jugador = new Jugador(page, 5);
	await page.goto('/dev/reto/R05.18');
	await jugador.contestar(false);
	await seExplica(page);
	await page.keyboard.press('l');
	await expect(laLamina(page)).toHaveCount(0);
	const mensaje = page.getByRole('region', { name: /^Mensaje de rustc/ });
	const antes = await mensaje.isVisible();
	await page.keyboard.press('Alt+o');
	await expect(mensaje).toBeVisible({ visible: !antes });

	// Un hueco que se escribe: la N y la P son letras, no «No lo sé todavía» ni una pista.
	await page.goto('/dev/reto/R01.35');
	const hueco = page.getByRole('textbox', { name: /^Hueco 1 de 1/ });
	await hueco.focus();
	await page.keyboard.type('npslo');
	await expect(hueco).toHaveValue('npslo');
	await expect(page.locator('#titulo-resultado')).toHaveCount(0);
});

test('la O enseña y oculta el mensaje original, y una nota ilumina su línea del código', async ({ page }) => {
	const jugador = new Jugador(page, 5);
	await page.goto('/dev/reto/R05.18');
	await jugador.contestar(false);
	await seExplica(page);
	const mensaje = page.getByRole('region', { name: /^Mensaje de rustc/ }).first();
	const resumen = page.getByText(/mensaje original de rustc, parte por parte/);
	if (await mensaje.isVisible()) await page.keyboard.press('o');
	await expect(mensaje).toBeHidden();
	await page.keyboard.press('o');
	await expect(mensaje).toBeVisible();
	await expect(resumen).toBeFocused();

	// Las notas son una sola parada: dentro, se va con las flechas.
	const notas = mensaje.locator('[data-nota]');
	await notas.first().focus();
	await page.keyboard.press('ArrowDown');
	await expect(notas.nth(1)).toBeFocused();
	await expect(mensaje.locator('.linea.encendida').first()).toBeVisible();
	await expect(page.locator('.codigo li.senalada')).toHaveCount(1);
	await page.keyboard.press('End');
	await expect(notas.last()).toBeFocused();

	// La flecha lleva a la línea del error.
	const flecha = mensaje.getByRole('button', { name: /src\/main\.rs:\d+/ });
	const linea = /:(\d+):/.exec((await flecha.textContent()) ?? '')?.[1];
	await flecha.click();
	await expect(page.locator(`.codigo li[data-linea="${linea}"]`)).toBeFocused();
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
});
