// Los cuatro minijuegos (plan 4.6.4 y 6.9.10), en su banco de pruebas y dentro del plan del Jefe.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { partidaEnLaParada } from './jugador.ts';
import { entrarCon, quieta } from './recorrido.ts';

const TODOS = ['M1-carga-del-furgon', 'M2-plano-del-archivo', 'M3-puertas-del-casino', 'M4-turno-de-guardia'];

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

async function abrir(page: Page, cual: string) {
	await page.goto(`/dev/minijuego?cual=${cual}`);
	await expect(page.locator('.minijuego')).toBeVisible();
	await quieta(page);
}

const pieza = (page: Page, cual: number) => page.locator(`[data-pieza="${cual}"]`);
const estado = (page: Page) => page.locator('.minijuego .estado');
const resuelto = (page: Page) => expect(estado(page)).toContainText('Todo cuadra: el programa compila.');

/** Con el tabulador, hasta esa pieza: ninguna puede quedar fuera de su alcance. */
async function hasta(page: Page, cual: number) {
	for (let i = 0; i < 60; i++) {
		if (await pieza(page, cual).evaluate((el) => el === document.activeElement)) return;
		await page.keyboard.press('Tab');
	}
	throw new Error(`con el tabulador no se llega a la pieza ${cual}`);
}

/** Coge una pieza, pulsa esas flechas y la suelta. Todo, sin ratón. */
async function conTeclas(page: Page, cual: number, ...flechas: string[]) {
	await page.locator('#contenido h3').evaluate((h) => {
		h.tabIndex = -1;
		h.focus();
	});
	await hasta(page, cual);
	await page.keyboard.press('Space');
	await expect(pieza(page, cual)).toHaveAttribute('aria-pressed', 'true');
	for (const flecha of flechas) {
		await page.keyboard.press(flecha);
		await expect(pieza(page, cual)).toBeFocused();
	}
	await page.keyboard.press('Enter');
	await expect(pieza(page, cual)).toHaveAttribute('aria-pressed', 'false');
}
const veces = (n: number, flecha: string) => Array<string>(n).fill(flecha);

test.describe('solo con el teclado', () => {
	test('la carga del furgón', async ({ page }) => {
		await abrir(page, 'M1-carga-del-furgon');
		await expect(estado(page)).toContainText('Quedan 5 piezas sin colocar.');
		// La llave, a la consigna: no es su sitio, y se dice por qué.
		await conTeclas(page, 1, 'ArrowRight');
		await expect(page.getByRole('region', { name: /^Consigna/ }).locator('.pieza')).toHaveCount(1);
		await conTeclas(page, 1, 'ArrowLeft');

		for (const [cual, flecha] of ['ArrowLeft', '', 'ArrowRight', 'ArrowRight', 'ArrowLeft'].entries()) {
			if (flecha) await conTeclas(page, cual, flecha);
		}
		await resuelto(page);
		await expect(estado(page)).toContainText('la llave viaja en el mostrador');
	});

	test('el reparto de llaves, con su error', async ({ page }) => {
		await abrir(page, 'M2-plano-del-archivo');
		// El de obra, encima del vistazo.
		await conTeclas(page, 2, 'ArrowRight');
		await expect(estado(page)).toContainText('No compila: artículo E0502');
		await expect(page.locator('.minijuego li.marcada.error')).toHaveCount(1);

		await conTeclas(page, 2, 'ArrowRight', 'ArrowRight');
		await conTeclas(page, 1, 'ArrowRight');
		await conTeclas(page, 3, 'ArrowLeft', 'ArrowLeft');
		await conTeclas(page, 4, 'ArrowRight');
		await resuelto(page);
	});

	test('las puertas del match', async ({ page }) => {
		await abrir(page, 'M3-puertas-del-casino');
		// Con la del 7 sola faltan rampas. Las demás, detrás.
		await conTeclas(page, 3, 'ArrowDown');
		await expect(estado(page)).toContainText('No compila: artículo E0004');
		await conTeclas(page, 0, 'ArrowUp');
		await conTeclas(page, 1, 'ArrowUp');
		await conTeclas(page, 2, 'ArrowUp');
		// El comodín va el último: baja dos puestos.
		await conTeclas(page, 0, 'ArrowDown', 'ArrowDown');
		await resuelto(page);
	});

	test('el turno de guardia', async ({ page }) => {
		await abrir(page, 'M4-turno-de-guardia');
		// Cada pase empieza durando solo su primera hora. El farol, que es lo que mira el segundo, se va a la 3.
		await expect(estado(page)).toContainText('A la hora 2 no hay nadie de guardia.');
		await conTeclas(page, 1, 'ArrowRight');
		await expect(estado(page)).toContainText('No compila: artículo E0597');
		await conTeclas(page, 1, 'ArrowLeft');
		await conTeclas(page, 0, ...veces(4, 'ArrowRight'));
		await conTeclas(page, 3, 'ArrowRight');
		await resuelto(page);
	});

	test('Escape devuelve la pieza y no abre la pausa; Suprimir la lleva al muelle', async ({ page }) => {
		await abrir(page, 'M1-carga-del-furgon');
		await conTeclas(page, 0, 'ArrowLeft');
		await page.keyboard.press('Space');
		await page.keyboard.press('ArrowRight');
		await page.keyboard.press('Escape');
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await expect(page.getByRole('region', { name: /^Mostrador/ }).locator('.pieza')).toHaveCount(1);
		await expect(pieza(page, 0)).toBeFocused();
		await page.keyboard.press('Space');
		await page.keyboard.press('Delete');
		await expect(page.getByRole('region', { name: 'Por cargar' }).locator('.pieza')).toHaveCount(5);

		await conTeclas(page, 0, 'ArrowLeft');
		await page.getByRole('button', { name: 'Empezar otra vez' }).click();
		await expect(estado(page)).toContainText('Quedan 5 piezas sin colocar.');
	});
});

test.describe('con el ratón', () => {
	test('tocando la pieza y después el sitio', async ({ page }) => {
		await abrir(page, 'M1-carga-del-furgon');
		for (const [cual, sitio] of [
			'Al mostrador',
			'Al mostrador',
			'A la consigna',
			'A la consigna',
			'Al mostrador'
		].entries()) {
			await pieza(page, cual).click();
			await page.getByRole('button', { name: sitio, exact: true }).click();
		}
		await resuelto(page);

		await abrir(page, 'M3-puertas-del-casino');
		for (const [i, cual] of [3, 1, 2, 0].entries()) {
			await pieza(page, cual).click();
			await page.getByRole('button', { name: `Aquí, en el puesto ${i + 1}` }).click();
		}
		await resuelto(page);
	});

	test('arrastrando', async ({ page }) => {
		await abrir(page, 'M1-carga-del-furgon');
		const consigna = page.getByRole('region', { name: /^Consigna/ });
		const muelle = page.getByRole('region', { name: 'Por cargar' });
		await pieza(page, 2).dragTo(consigna);
		await expect(consigna.locator('[data-pieza="2"]')).toBeVisible();
		await pieza(page, 2).dragTo(muelle.locator('h4'));
		await expect(muelle.locator('[data-pieza="2"]')).toBeVisible();
		// Fuera de todo, vuelve a donde estaba.
		await pieza(page, 2).dragTo(page.locator('#contenido h3'));
		await expect(muelle.locator('[data-pieza="2"]')).toBeVisible();
		await expect(pieza(page, 2)).toHaveAttribute('aria-pressed', 'false');

		await abrir(page, 'M2-plano-del-archivo');
		const fila = page.locator('.carril').nth(2);
		const { x, y, width, height } = (await fila.boundingBox())!;
		const hueco = (n: number) => x + ((n - 0.5) * width) / 6;
		await page.mouse.move(hueco(1), y + height / 2);
		await page.mouse.down();
		await expect(estado(page)).toContainText('E0502');
		await page.mouse.move(hueco(4), y + height / 2, { steps: 5 });
		await page.mouse.up();
		await expect(estado(page)).not.toContainText('E0502');
		await expect(pieza(page, 2)).toContainText('en los huecos 4 a 5');
	});
});

for (const tema of ['noche', 'dia']) {
	test(`se leen bien y sin fallos de accesibilidad (${tema})`, async ({ page }) => {
		await page.emulateMedia({ colorScheme: tema === 'noche' ? 'dark' : 'light' });
		for (const cual of TODOS) {
			await abrir(page, cual);
			// Con una pieza en la mano salen los botones de los sitios.
			await page.locator('button[data-pieza]').last().click();
			await quieta(page);
			const { violations } = await new AxeBuilder({ page }).include('.minijuego').analyze();
			expect(violations.map((v) => `${cual} ${v.id}: ${v.nodes.map((n) => n.target).join(', ')}`)).toEqual([]);
		}
	});
}

test('en el móvil cabe a lo ancho y el aviso se queda a la vista', async ({ page }) => {
	await page.setViewportSize({ width: 360, height: 740 });
	for (const cual of TODOS) {
		await abrir(page, cual);
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
		await expect(estado(page)).toBeInViewport();
	}
});

test('sale en el plan del Jefe como una lámina', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(13, 'Rosa'), '/distrito/13/plan?pagina=2');
	const juego = page.getByRole('heading', { name: 'El turno de guardia' });
	await expect(juego).toBeVisible();
	await pieza(page, 0).focus();
	await page.keyboard.press('Space');
	await page.keyboard.press('ArrowRight');
	// Las flechas son de la pieza: el plan no pasa de página.
	await expect(juego).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(pieza(page, 0)).toHaveAttribute('aria-pressed', 'false');
});
