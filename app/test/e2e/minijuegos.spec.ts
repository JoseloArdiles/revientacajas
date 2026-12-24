// Los cuatro minijuegos (plan 4.6.4 y 6.9.10), en su banco de pruebas. Los dos primeros están en el contenido; los del
// casino y la torre llegan con sus paradas, así que aquí se meten en la del puerto.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { partidaEnLaParada } from './jugador.ts';
import { entrarCon, quieta } from './recorrido.ts';

const M3 = {
	id: 'M3-puertas-del-casino',
	titulo: 'Las puertas del match',
	enunciado: 'Elige las puertas y ponlas en orden: cada ficha tiene que caer por la suya.',
	explicacion: 'El vigilante exige una puerta para cada variante. Y las fichas prueban las puertas de arriba abajo.',
	juego: {
		tipo: 'puertas',
		selector: 'Ficha',
		variantes: ['Roja(u8)', 'Verde', 'Negra'],
		puertas: [
			{ patron: 'Ficha::Roja(7)', da: 100 },
			{ patron: 'Ficha::Roja(_)', da: 10 },
			{ patron: 'Ficha::Verde', da: 5 },
			{ patron: '_', da: 0 }
		],
		fichas: [
			{ valor: 'Ficha::Roja(7)', da: 100 },
			{ valor: 'Ficha::Roja(3)', da: 10 },
			{ valor: 'Ficha::Verde', da: 5 },
			{ valor: 'Ficha::Negra', da: 0 }
		]
	}
};
const M4 = {
	id: 'M4-noche-en-la-torre',
	titulo: 'El turno de guardia',
	enunciado: 'Estira los pases para que siempre haya alguien de guardia, sin que ninguno dure más que su dueño.',
	explicacion: 'Un pase no puede sobrevivir al dueño de lo que mira: al cerrar el bloque, el dueño desaparece.',
	juego: {
		tipo: 'guardia',
		horas: 6,
		cubrir: [1, 6],
		duenos: [
			{ nombre: 'farola', desde: 1, hasta: 3 },
			{ nombre: 'torre', desde: 1, hasta: 6 },
			{ nombre: 'campana', desde: 4, hasta: 5 }
		],
		pases: [
			{ nombre: 'primera', sobre: 'farola', desde: 1 },
			{ nombre: 'segunda', sobre: 'torre', desde: 3 },
			{ nombre: 'tercera', sobre: 'campana', desde: 4 }
		]
	}
};

interface Distrito {
	laminas: { minijuegos?: object[] };
	plan: { pantallas: { bloques: { tipo: string; guion?: string }[] }[] };
}
async function cambiando(page: Page, parada: string, cambio: (distrito: Distrito) => void) {
	await page.route(`**/contenido/distritos/${parada}-*.json`, async (ruta) => {
		const respuesta = await ruta.fetch();
		const distrito = (await respuesta.json()) as Distrito;
		cambio(distrito);
		await ruta.fulfill({ response: respuesta, json: distrito });
	});
}

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
	await cambiando(page, '05', (d) => d.laminas.minijuegos?.push(M3, M4));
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
		await abrir(page, M3.id);
		await conTeclas(page, 0, 'ArrowDown');
		await expect(estado(page)).toContainText('No compila: artículo E0004');
		await conTeclas(page, 3, 'ArrowUp');
		await conTeclas(page, 1, 'ArrowUp');
		await conTeclas(page, 2, 'ArrowUp');
		// El comodín va el último: baja dos puestos.
		await conTeclas(page, 3, 'ArrowDown', 'ArrowDown');
		await resuelto(page);
	});

	test('el turno de guardia', async ({ page }) => {
		await abrir(page, M4.id);
		// Cada pase empieza durando solo su primera hora. La farola se va a las 3.
		await conTeclas(page, 0, ...veces(3, 'ArrowRight'));
		await expect(estado(page)).toContainText('No compila: artículo E0597');
		await conTeclas(page, 0, 'ArrowLeft');
		await conTeclas(page, 1, ...veces(3, 'ArrowRight'));
		await conTeclas(page, 2, 'ArrowRight');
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

		await abrir(page, M3.id);
		for (const cual of [0, 1, 2, 3]) {
			await pieza(page, cual).click();
			await page.getByRole('button', { name: `Aquí, en el puesto ${cual + 1}` }).click();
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
		for (const cual of ['M1-carga-del-furgon', 'M2-plano-del-archivo', M3.id, M4.id]) {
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
	for (const cual of ['M1-carga-del-furgon', 'M2-plano-del-archivo', M3.id, M4.id]) {
		await abrir(page, cual);
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
		await expect(estado(page)).toBeInViewport();
	}
});

test('sale en el plan del Jefe como una lámina', async ({ page }) => {
	await cambiando(page, '01', (d) => {
		(d.laminas.minijuegos ??= []).push(M4);
		d.plan.pantallas[0]!.bloques.unshift({ tipo: 'Lamina', guion: M4.id });
	});
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/distrito/1/plan');
	await expect(page.getByRole('heading', { name: M4.titulo })).toBeVisible();
	await pieza(page, 0).focus();
	await page.keyboard.press('Space');
	await page.keyboard.press('ArrowRight');
	// Las flechas son de la pieza: el plan no pasa de página.
	await expect(page.getByRole('heading', { name: M4.titulo })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(pieza(page, 0)).toHaveAttribute('aria-pressed', 'false');
});
