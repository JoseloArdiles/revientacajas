// Lo que la portada (P01, plan 4.4.1) hace cuando ya está pintada, lo nuevo de la pausa (P23) y los créditos que pasan
// solos (P24).
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Escritorio } from './escritorio.ts';
import { partidaEnLaParada } from './jugador.ts';
import { entrarCon, quieta } from './recorrido.ts';

test.use({ viewport: { width: 1366, height: 768 } });

const partida = () => partidaEnLaParada(2, 'Rosa', { haceDias: 5 });
/** Lo que gira la aguja del dial, en grados. */
const giro = (page: Page) =>
	page.locator('.puerta-camara .aguja').evaluate((aguja) => {
		const { a, b } = new DOMMatrix(getComputedStyle(aguja).transform);
		return Math.round((Math.atan2(b, a) * 180) / Math.PI);
	});
/**
 * Dónde se queda la aguja cuando deja de girar. No basta con verla dos veces en el mismo sitio: un navegador que va lento
 * puede no pintar nada entre una y otra. Se espera a que, tras un par de fotogramas, no le quede ningún giro en marcha.
 */
async function seParaEn(page: Page): Promise<number> {
	const girando = () =>
		page.locator('.puerta-camara .aguja').evaluate(async (aguja) => {
			for (let i = 0; i < 2; i++) await new Promise(requestAnimationFrame);
			return aguja.getAnimations().length;
		});
	await expect.poll(girando).toBe(0);
	return giro(page);
}
/** Ya ha llegado lo que se descarga después de pintar la portada. */
const viva = (page: Page) => expect(page.getByText(/^\d+ de \d+ en el estuche$/)).toBeVisible();

test('la aguja del dial sigue al menú, con las flechas y con el puntero, y el pie no la mueve', async ({ page }) => {
	// Que quepa todo: si la página se mueve, el puntero acaba sobre otra opción.
	await page.setViewportSize({ width: 1366, height: 1200 });
	await entrarCon(page, partida(), '/');
	await viva(page);
	const enlace = (nombre: string) => page.getByRole('link', { name: nombre });
	await enlace('Seguir el golpe').focus();
	await expect.poll(() => giro(page)).not.toBe(-66);
	const alPrincipio = await seParaEn(page);
	await page.keyboard.press('ArrowDown');
	await expect(enlace('Seguir el golpe')).not.toBeFocused();
	await enlace('Insignias').focus();
	// Más abajo en el menú: la aguja baja.
	await expect.poll(() => giro(page)).toBeLessThan(alPrincipio - 5);
	const enInsignias = await seParaEn(page);
	await enlace('Seguir el golpe').hover();
	await expect.poll(() => giro(page)).toBe(alPrincipio);
	await enlace('Insignias').hover();
	await expect.poll(() => giro(page)).toBe(enInsignias);

	await enlace('Créditos y licencias').focus();
	expect(await seParaEn(page)).toBe(enInsignias);
	await page.keyboard.press('ArrowUp');
	await expect(enlace('El Libro de Rust')).toBeFocused();
});

test('con el movimiento reducido, la aguja salta sin girar', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await entrarCon(page, partida(), '/');
	await viva(page);
	await page.getByRole('link', { name: 'Insignias' }).focus();
	const aguja = page.locator('.puerta-camara .aguja');
	await expect(aguja).toHaveCSS('transition-duration', '0s');
	expect(await giro(page)).not.toBe(-66);
});

test('un pestillo de la puerta abre la ficha de su distrito', async ({ page }) => {
	await entrarCon(page, partida(), '/');
	await viva(page);
	// El segundo, a la derecha y arriba: entre el 24 y el 48 de los 360 grados.
	const puerta = (await page.locator('.puerta .hoja').boundingBox())!;
	const lejos = (puerta.width * 225) / 600;
	const angulo = (36 * Math.PI) / 180;
	const x = puerta.x + puerta.width / 2 + lejos * Math.sin(angulo);
	const y = puerta.y + puerta.height / 2 - lejos * Math.cos(angulo);
	await page.mouse.move(x, y);
	await expect(page.locator('.puerta .hoja title')).toHaveText('Mercado de Pesos y Medidas');
	await page.mouse.click(x, y);
	await expect(page).toHaveURL(/\/distrito\/2$/);
});

test('se dice que el navegador puede borrar la partida, y nada sin partida', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible();
	await page.waitForTimeout(1000);
	await expect(page.getByText('Tu navegador puede borrar esta partida.')).toHaveCount(0);

	await page.addInitScript(() => {
		// En el prototipo: lo que se cambia en `navigator.storage`, Safari lo pierde al limpiar la memoria.
		StorageManager.prototype.persisted = () => Promise.resolve(sessionStorage.getItem('segura') === 'sí');
	});
	await entrarCon(page, partida(), '/');
	await expect(page.getByText('Tu navegador puede borrar esta partida.')).toBeVisible();
	await page.getByRole('link', { name: 'Guarda una copia desde Ajustes' }).click();
	await expect(page.getByRole('button', { name: 'Exportar progreso' })).toBeVisible();
	await page.evaluate(() => sessionStorage.setItem('segura', 'sí'));
	await page.goto('/');
	await viva(page);
	await expect(page.getByText('Tu navegador puede borrar esta partida.')).toHaveCount(0);
	// En la web no hay de dónde salir.
	await expect(page.getByRole('button', { name: 'Salir del juego' })).toHaveCount(0);
});

test('en el escritorio se sale desde el menú, y nadie borra la partida', async ({ page }) => {
	const app = await Escritorio.en(page, {}, partida());
	await page.goto('/');
	await viva(page);
	await expect(page.getByText('Tu navegador puede borrar esta partida.')).toHaveCount(0);
	await page.getByRole('button', { name: 'Salir del juego' }).click();
	await expect.poll(() => app.de('plugin:window|close').length).toBe(1);
});

test('la pausa: el volumen, los subtítulos, los avisos sin leer y las insignias', async ({ page }) => {
	await entrarCon(page, partida(), '/distrito/2/caja/especias/rueda/1');
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	const pausa = page.getByRole('dialog', { name: 'Pausa' });
	await page.getByRole('button', { name: 'Pausa' }).click();
	const volumen = pausa.getByRole('slider', { name: 'Volumen general' });
	await expect(volumen).toHaveAttribute('aria-valuetext', '80 %');
	await volumen.press('ArrowLeft');
	await expect(volumen).toHaveAttribute('aria-valuetext', '75 %');
	const subtitulos = pausa.getByRole('switch', { name: 'Subtítulos de sonido' });
	await expect(subtitulos).toBeChecked();
	await subtitulos.click();
	await expect(subtitulos).not.toBeChecked();
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).include('dialog[open]').analyze();
	expect(violations).toEqual([]);

	// Con una pantalla estrecha, todo cabe.
	await page.setViewportSize({ width: 320, height: 640 });
	expect(await pausa.evaluate((d) => d.scrollWidth - d.clientWidth)).toBeLessThanOrEqual(0);
	await page.setViewportSize({ width: 1366, height: 768 });

	await pausa.getByRole('button', { name: 'Insignias' }).click();
	await expect(page).toHaveURL(/\/insignias$/);
	// Es lo mismo que se cambia en Ajustes, y se queda.
	await page.goto('/ajustes/sonido');
	await expect(page.getByRole('slider', { name: 'Volumen general' })).toHaveAttribute('aria-valuetext', '75 %');
});

test('la pausa dice cuántos avisos quedan sin leer, hasta que se abren', async ({ page }) => {
	await entrarCon(page, partida(), '/llavero');
	// Las insignias de lo que ya se había jugado llegan todas a la vez, en un aviso.
	await expect(page.getByText(/^\d+ insignias conseguidas$/)).toBeVisible();
	// Desde aquí, sin recargar: los avisos son de esta sesión.
	await page.getByRole('button', { name: /^Inmutable por defecto/ }).click();
	await page.getByRole('link', { name: 'Repasar esta llave' }).click();
	const pausa = page.getByRole('dialog', { name: 'Pausa' });
	await page.getByRole('button', { name: 'Pausa' }).click();
	await pausa.getByRole('button', { name: /^Avisos recientes\s\(1 sin leer\)$/ }).click();
	const recientes = page.getByRole('dialog', { name: 'Avisos recientes' });
	await expect(recientes.getByRole('listitem')).toHaveCount(1);
	await recientes.getByRole('button', { name: 'Cerrar' }).click();
	await page.getByRole('button', { name: 'Pausa' }).click();
	await expect(pausa.getByRole('button', { name: 'Avisos recientes', exact: true })).toBeVisible();
});

test('los créditos pasan solos si se pide, y se paran en cuanto se toca algo', async ({ page }) => {
	await page.goto('/creditos');
	const boton = page.getByRole('button', { name: 'Desplazar solo' });
	const pausar = page.getByRole('button', { name: 'Pausar' });
	const donde = () => page.evaluate(() => scrollY);
	await expect(page.getByRole('heading', { name: 'Gracias' })).toBeAttached();
	await expect(boton).toBeVisible();
	await page.waitForTimeout(400);
	expect(await donde()).toBe(0);
	await boton.click();
	await expect.poll(donde).toBeGreaterThan(120);
	// El botón de parar sigue a la vista.
	await expect(pausar).toBeInViewport();
	await pausar.click();
	const parado = await donde();
	await page.waitForTimeout(400);
	expect(await donde()).toBe(parado);
	await boton.click();
	await expect(pausar).toBeVisible();
	await page.mouse.wheel(0, 50);
	await expect(boton).toBeVisible();

	await page.emulateMedia({ reducedMotion: 'reduce' });
	await expect(boton).toHaveCount(0);
});
