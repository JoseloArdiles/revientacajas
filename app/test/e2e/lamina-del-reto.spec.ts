// La lámina de un reto (plan 4.6 y 6.9.7): antes de contestar, solo hasta lo que decide; después, entera.
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, repetirCaja, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const laLamina = (page: Page) => page.getByRole('region', { name: 'Lámina del reto' });

test('tras un fallo, el botón principal es el de su lámina, que se ve entera y se cierra con la L', async ({
	page
}) => {
	const jugador = new Jugador(page, 5);
	await page.goto('/dev/reto/R05.18');
	await expect(page.locator('#titulo-reto')).toBeVisible();
	// Sin una partida no hay pistas ni dificultad: antes de contestar no hay lámina, tampoco con la L.
	await page.keyboard.press('l');
	await expect(laLamina(page)).toHaveCount(0);

	await jugador.contestar(false);
	await seExplica(page);
	await expect(laLamina(page)).toHaveCount(0);
	const ver = jugador.boton('Ver la lámina paso a paso');
	await expect(ver).toHaveClass(/boton--principal/);
	await ver.click();
	await expect(laLamina(page)).toBeFocused();
	await expect(laLamina(page).getByRole('heading', { name: /^Lámina:/ })).toBeVisible();
	await expect(laLamina(page).getByText('Así lo lee el Escribano')).toBeVisible();
	await jugador.boton('Hasta el final').click();
	await expect(laLamina(page).getByRole('note', { name: 'Ficha del Escribano' })).toContainText('E0382');

	await page.keyboard.press('l');
	await expect(laLamina(page)).toHaveCount(0);
	await expect(ver).toBeFocused();
	await page.keyboard.press('l');
	await expect(laLamina(page)).toBeFocused();
});

test('los rayos X la abren justo antes de lo que decide, sin decir si compila', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'Hay que jugar cinco paradas para llegar: basta con uno');
	test.setTimeout(60_000);
	const jugador = new Jugador(page, 5);
	await entrarCon(page, partidaEnLaParada(6, 'Rosa'));
	await repetirCaja(page, 5, 'muelle');
	// La partida viene jugada sin pantalla: las escenas del Puerto están por ver.
	const reto = page.locator('#titulo-reto');
	const saltar = jugador.boton('Saltar la escena');
	await expect(reto.or(saltar)).toBeVisible();
	while (await saltar.isVisible()) {
		await saltar.click();
		await expect(reto.or(saltar)).toBeVisible();
	}
	// Es una rueda de nivel medio: en Oficial, la lámina la abren los rayos X.
	await expect(laLamina(page)).toHaveCount(0);

	await page.keyboard.press('p');
	await jugador.boton('Usar el estetoscopio').click();
	await expect(page.getByText('Y abre la lámina justo antes.')).toBeVisible();
	await jugador.boton('Usar los rayos X').click();
	const lamina = laLamina(page);
	await jugador.boton('Ir a la lámina').click();
	await expect(lamina).toBeFocused();
	await expect(lamina.getByText('justo antes de lo que decide')).toBeVisible();
	// Está parada en el último paso que se puede ver, y nada adelanta la respuesta.
	await expect(lamina.getByText(/^Paso (\d+) de \1$/)).toBeVisible();
	await expect(lamina.getByText('Así lo lee el Escribano')).toHaveCount(0);
	await expect(lamina.getByRole('region', { name: 'Salida del programa' })).toHaveCount(0);
	await expect(lamina).not.toContainText(/E0\d{3}|compila/);

	// Se puede quitar de en medio, y vuelve.
	await jugador.boton('Cerrar la lámina').click();
	await expect(lamina.getByRole('heading', { name: /^Lámina:/ })).toHaveCount(0);
	await jugador.boton('Ver la lámina').click();
	await expect(lamina.getByRole('heading', { name: /^Lámina:/ })).toBeVisible();

	await jugador.contestar(true);
	await seExplica(page);
	await expect(lamina).toHaveCount(0);
	// Al acertar, lo primero es seguir.
	await expect(jugador.boton('Siguiente rueda')).toHaveClass(/boton--principal/);
	await jugador.boton('Ver la lámina paso a paso').click();
	await expect(lamina.getByText('justo antes de lo que decide')).toHaveCount(0);
	await expect(lamina.getByText(/^Paso 1 de \d+$/)).toBeVisible();
});

test('ampliada se sigue en el mismo paso, y al volver está todo como se dejó', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'Hay que jugar cuatro paradas para llegar: basta con uno');
	test.setTimeout(60_000);
	const jugador = new Jugador(page, 5);
	await entrarCon(page, partidaEnLaParada(5, 'Rosa'), '/distrito/5/plan?pagina=2');
	const saltar = jugador.boton('Saltar la escena');
	const ampliar = page.getByRole('link', { name: 'Ampliar la lámina' }).first();
	await expect(ampliar.or(saltar).first()).toBeVisible();
	if (await saltar.isVisible()) await saltar.click();

	// En la página, en el paso 2; ampliada, también, y desde ahí se avanza.
	await jugador.boton('Paso adelante').first().click();
	await ampliar.click();
	const grande = page.getByRole('dialog', { name: 'Lámina a pantalla completa' });
	await expect(grande.getByText(/^Paso 2 de \d+$/)).toBeVisible();
	await expect(page).toHaveURL(/\/distrito\/5\/lamina\/G05-/);
	// Las flechas valen desde el principio, sin tener que entrar en ella con Tab.
	await page.keyboard.press('ArrowRight');
	await expect(grande.getByText(/^Paso 3 de \d+$/)).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(grande).toHaveCount(0);
	await expect(page).toHaveURL(/\/plan\?pagina=2$/);
	await expect(page.getByText(/^Paso 3 de \d+$/).first()).toBeVisible();
	await expect(ampliar).toBeFocused();

	// Con el botón de atrás del navegador también se vuelve. Al recargar, está en su propia página.
	await ampliar.click();
	await expect(grande).toBeVisible();
	await page.goBack();
	await expect(grande).toHaveCount(0);
	await ampliar.click();
	await expect(grande).toBeVisible();
	await page.reload();
	await expect(page.getByRole('heading', { level: 1, name: 'Lámina' })).toBeVisible();
	await expect(page.getByRole('heading', { name: /^Lámina: / })).toBeVisible();
	await page.getByRole('link', { name: 'Volver a la parada' }).click();
	await expect(page).toHaveURL(/\/distrito\/5$/);
});

test('ampliar la lámina no cierra el reto que hay detrás', async ({ page }) => {
	const jugador = new Jugador(page, 5);
	await page.goto('/dev/reto/R05.18');
	await jugador.contestar(false);
	await seExplica(page);
	await jugador.boton('Ver la lámina paso a paso').click();
	const antes = await page.locator('section.resultado').innerText();
	await page.getByRole('link', { name: 'Ampliar la lámina' }).click();
	const grande = page.getByRole('dialog', { name: 'Lámina a pantalla completa' });
	await expect(grande).toBeVisible();
	await grande.getByRole('button', { name: 'Volver a la rueda' }).click();
	await expect(grande).toHaveCount(0);
	expect(await page.locator('section.resultado').innerText()).toBe(antes);
});

test('ampliada en un móvil, el dibujo va primero y la manivela se queda abajo', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 700 });
	const jugador = new Jugador(page, 5);
	await page.goto('/dev/reto/R05.18');
	await jugador.contestar(false);
	await seExplica(page);
	await jugador.boton('Ver la lámina paso a paso').click();
	await page.getByRole('link', { name: 'Ampliar la lámina' }).click();
	const grande = page.getByRole('dialog', { name: 'Lámina a pantalla completa' });
	const adelante = grande.getByRole('button', { name: 'Paso adelante' });
	await expect(adelante).toBeInViewport();
	await expect(grande.getByRole('button', { name: 'Hasta el final' })).toBeInViewport();
	await expect(grande.getByRole('img', { name: /^Lámina: / })).toBeInViewport();
	await grande.getByText('Ver el código completo').click();
	await expect(grande.getByRole('region', { name: 'Código de la lámina' })).toBeVisible();
	expect(await grande.evaluate((e) => e.scrollWidth - e.clientWidth)).toBeLessThanOrEqual(0);
});
