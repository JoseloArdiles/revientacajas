// Lo que se gana y se compra, en su sitio (plan 3.11.2): los accesorios de Ferro, la portada del Cuaderno y la anilla
// del llavero. Y los dos gestos: Ferro celebra una caja abierta (ART-S05) y la llave oxidada se lija (3.7.3).
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, quieta, seExplica, sinExcepciones } from './recorrido.ts';

test.beforeEach(({ page }) => {
	sinExcepciones(page);
});

const PUESTO = ['ferro_bufanda', 'ferro_llave_de_laton', 'portada_marmoleado', 'anilla_de_la_torre'];
/** La partida de siempre, con esas cosas ganadas y puestas. */
const conLoPuesto = (partida: string, cuales = PUESTO) =>
	['poseidos', 'puestos'].reduce((p, donde) => {
		expect(p).toContain(`"${donde}":[]`);
		return p.replace(`"${donde}":[]`, `"${donde}":${JSON.stringify(cuales)}`);
	}, partida);
const accesorios = (page: Page) => page.locator('[data-accesorio]');
/** Nada se sale por los lados. Al cambiar la ventana, la página tarda un momento en recolocarse. */
const cabeALoAncho = (page: Page) =>
	expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
const sinViolaciones = async (page: Page) => {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)).toEqual([]);
};

test('Ferro sale con lo que lleve puesto, y se mueve con él', async ({ page }) => {
	await entrarCon(page, conLoPuesto(partidaEnLaParada(1, 'Rosa')), '/plano', true);
	const ferro = page.getByRole('button', { name: 'Tocar a Ferro' });
	await expect(ferro.locator('[data-accesorio]')).toHaveCount(2);
	// La llave de latón va en el sitio de la suya, y con ella da vueltas.
	await expect(ferro.locator('.cuerda [data-accesorio="ferro_llave_de_laton"]')).toBeVisible();
	await expect(ferro.locator('.cuerda .eje')).toHaveCount(0);
	await sinViolaciones(page);
});

test('la portada del Cuaderno está en su entrada, con la hoja cerrada', async ({ page }) => {
	const portada = page.locator('[data-portada="portada_marmoleado"]').filter({ visible: true });
	await entrarCon(page, conLoPuesto(partidaEnLaParada(1, 'Rosa')), '/cuaderno/apuntes');
	await expect(page.getByText('Elige una hoja para leerla.')).toBeVisible();
	await expect(portada).toHaveCount(1);
	await sinViolaciones(page);
	await page.getByRole('link', { name: /^Comentarios/ }).click();
	await expect(page.getByRole('region', { name: /^Comentarios/ })).toBeVisible();
	await expect(portada).toHaveCount(0);

	// Donde no caben la lista y la hoja, acompaña a la búsqueda.
	await page.setViewportSize({ width: 320, height: 700 });
	await expect(portada).toHaveCount(1);
	await cabeALoAncho(page);
});

test('las llaves cuelgan de su aro, y se pueden tocar en él', async ({ page }) => {
	test.setTimeout(90_000);
	await entrarCon(page, conLoPuesto(partidaEnLaParada(2, 'Rosa', { haceDias: 5 })), '/llavero');
	const barrio = page.locator('details').filter({ has: page.getByRole('heading', { name: 'Barrio de los Casilleros' }) });
	await expect(barrio.locator('[data-anilla="anilla_de_la_torre"]').first()).toBeVisible();
	const botones = barrio.getByRole('button');
	await expect(barrio.locator('[data-llave]')).toHaveCount(await botones.count());

	const llave = barrio.locator('[data-llave="C01.4"]');
	await llave.scrollIntoViewIfNeeded();
	// Un clic del ratón no espera a nada: si el consejo de Ferro sigue ahí, se lo lleva él.
	await expect(page.getByRole('button', { name: 'Entendido' })).toHaveCount(0);
	const cana = (await llave.locator('.hendidura').last().boundingBox())!;
	await page.mouse.click(cana.x + cana.width / 2, cana.y + cana.height / 2);
	await expect(barrio.getByRole('button', { name: /^Inmutable por defecto/ })).toHaveAttribute('aria-pressed', 'true');
	await expect(llave).toHaveClass(/elegida/);
	await sinViolaciones(page);

	// El dibujo no se lleva el foco: con el teclado se va de la cabecera a la primera llave de la lista.
	await barrio.locator('summary').focus();
	await page.keyboard.press('Tab');
	await expect(botones.first()).toBeFocused();

	await page.setViewportSize({ width: 320, height: 700 });
	await cabeALoAncho(page);
});

test('al abrir una caja, Ferro lo celebra en el resumen con lo que lleve puesto', async ({ page }) => {
	test.setTimeout(90_000);
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await entrarCon(page, conLoPuesto(partidaEnLaParada(2, 'Rosa')), '/distrito/2/caja/especias/rueda/1');
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await abrirCaja(new Jugador(page, 0, 1, 2), 'especias', 'bien');
	await expect(accesorios(page)).toHaveCount(2);
	const ferro = page.locator('main svg.celebra');
	await expect(ferro).toBeVisible();
	// Con menos movimiento, solo levanta las pinzas.
	expect(await ferro.evaluate((el) => el.getAnimations({ subtree: true }).length)).toBe(0);
	await sinViolaciones(page);

	await page.emulateMedia({ reducedMotion: 'no-preference' });
	await expect.poll(() => ferro.evaluate((el) => getComputedStyle(el).animationName)).toMatch(/saltos/);
});

test('en el repaso, a la llave oxidada que se acierta se le va el óxido con una pasada de lija', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 9 }), '/repaso');
	const llaves = page.getByTestId('llaves').getByRole('listitem');
	const oxido = llaves.first().locator('[data-oxido]');
	await expect(oxido).toHaveAttribute('data-oxido', /leve|medio|fuerte/);
	await expect(llaves.locator('.lija')).toHaveCount(0);

	// Con un fallo se queda como estaba.
	const jugador = new Jugador(page, 0, 1);
	await jugador.contestar(false);
	await seExplica(page);
	await expect(llaves.first()).toContainText(/vuelve luego|otro día/);
	await expect(llaves.locator('.lija')).toHaveCount(0);
	await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();

	await jugador.contestar(true);
	await seExplica(page);
	const hecha = llaves.filter({ hasText: 'hecha' });
	await expect(hecha.locator('.lija')).toHaveCount(1);
	await expect(hecha.locator('[data-oxido]')).toHaveAttribute('data-oxido', 'ninguno');
	await expect(hecha.locator('.se-va')).toHaveCSS('opacity', '0');
});
