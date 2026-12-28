// El plano de Herrumbre (P05) por sus dos vistas: la línea y la maqueta de la ciudad. Los enlaces son los mismos, todo se
// hace con el teclado, las obras se pagan y se ven puestas, y con sitio la ficha de una parada sale al lado.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const linea = (page: Page) => page.getByRole('list', { name: 'Paradas de la Línea 1' });
const parada = (page: Page, nombre: string) => linea(page).getByRole('link', { name: nombre });
const vista = (page: Page, cual: 'Plano' | 'Ciudad') => page.getByRole('radio', { name: cual, exact: true });
const boton = (page: Page, nombre: string | RegExp) => page.getByRole('button', { name: nombre });
/** La maqueta es de adorno: solo sale en la vista Ciudad. */
const enLaCiudad = async (page: Page) => {
	await expect(page.getByText('Cada parada tiene su edificio.')).toBeVisible();
	await expect(linea(page).getByRole('link')).toHaveCount(17);
};

/** Adónde lleva y qué dice cada una, tal como lo oye quien no ve la pantalla. */
const enlaces = async (page: Page) => {
	const dicho = await linea(page).ariaSnapshot();
	return dicho.split('\n').filter((l) => /link|url/.test(l)).map((l) => l.trim());
};
const axe = async (page: Page) => {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(', ')}`)).toEqual([]);
};
async function monedas(page: Page): Promise<number> {
	const texto = await page.getByTestId('monedas').innerText();
	return Number(texto.replace(/\D/g, ''));
}

test('las dos vistas tienen los mismos enlaces, y se va de una a otra con el teclado', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(4, 'Rosa', { haceDias: 40 }));
	await expect(linea(page).getByRole('link')).toHaveCount(17);
	await expect(parada(page, 'Parada 4: Cocheras del Tranvía')).toContainText('Empieza aquí');
	await expect(parada(page, 'Parada 1: Barrio de los Casilleros')).toContainText(/\d+ llaves? piden? repaso/);
	const enElPlano = await enlaces(page);
	expect(enElPlano).toHaveLength(34);
	await axe(page);

	// Con el interruptor: las flechas pasan de una opción a la otra, y el foco se queda en él.
	await vista(page, 'Plano').focus();
	await page.keyboard.press('ArrowRight');
	await enLaCiudad(page);
	await expect(vista(page, 'Ciudad')).toBeFocused();
	expect(await enlaces(page)).toEqual(enElPlano);
	await expect(page).toHaveURL(/\/plano\?vista=ciudad$/);
	await expect(page.getByText('Herrumbre desde arriba')).toBeVisible();
	await axe(page);

	// Las flechas recorren la línea en su orden, y con la V se cambia de vista sin perder la parada.
	await parada(page, 'Parada 4: Cocheras del Tranvía').focus();
	await page.keyboard.press('ArrowRight');
	await expect(parada(page, 'Parada 5: El Puerto')).toBeFocused();
	await page.keyboard.press('v');
	await expect(vista(page, 'Plano')).toBeChecked();
	await expect(parada(page, 'Parada 5: El Puerto')).toBeFocused();
	await expect(page).toHaveURL(/\/plano$/);
	await page.keyboard.press('v');
	await enLaCiudad(page);
	await expect(parada(page, 'Parada 5: El Puerto')).toBeFocused();
	await page.keyboard.press('Home');
	await expect(parada(page, 'Parada 0: Estación del Norte')).toBeFocused();

	// Se vuelve a la última que se eligió.
	await descansar(page);
	await page.goto('/plano');
	await enLaCiudad(page);
	await expect(vista(page, 'Ciudad')).toBeChecked();
});

test('al llegar desde otra pantalla, el foco y la línea van a la parada actual', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await entrarCon(page, partidaEnLaParada(9, 'Rosa'), '/');
	await page.getByRole('link', { name: 'Plano de Herrumbre' }).click();
	const actual = linea(page).locator('a[aria-current="location"]');
	await expect(actual).toBeFocused();
	await expect(actual).toBeInViewport({ ratio: 1 });
	// Al abrir la página, en cambio, se empieza por arriba.
	await descansar(page);
	await page.goto('/plano');
	await expect(actual).toBeVisible();
	await expect(actual).not.toBeFocused();
	await expect(page.getByRole('heading', { level: 1 })).toBeInViewport();
});

test('una obra se paga en la vista Ciudad y se ve en su edificio', async ({ page }) => {
	test.setTimeout(60_000);
	await entrarCon(page, partidaEnLaParada(5, 'Rosa'), '/plano?vista=ciudad');
	await enLaCiudad(page);
	const obra = (n: number) => page.locator(`.ciudad [data-obra="${n}"]`);
	await expect(page.getByText('0 de 17 obras pagadas.')).toBeVisible();
	await expect(obra(2)).toHaveCount(0);
	const tenia = await monedas(page);

	// Mirar no cuesta nada, y arrepentirse tampoco.
	const ficha = page.getByRole('dialog', { name: 'Toldos del Mercado' });
	const pregunta = page.getByRole('dialog', { name: '¿Pagar la obra?' });
	await boton(page, /^Toldos del Mercado 300 monedas$/).click();
	await expect(ficha).toContainText('Toldos a rayas');
	await axe(page);
	await boton(page, 'Pagar la obra').click();
	await expect(pregunta).toContainText('no se devuelve');
	await boton(page, 'Seguir mirando').click();
	await expect(ficha).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(ficha).toBeHidden();
	expect(await monedas(page)).toBe(tenia);

	// Con el teclado: Intro abre la ficha y paga. El foco acaba en su edificio, que es donde se ve.
	await boton(page, /^Toldos del Mercado/).press('Enter');
	await expect(boton(page, 'Pagar la obra')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(pregunta).toBeVisible();
	await page.keyboard.press('Enter');
	await expect(pregunta).toBeHidden();
	await expect(page.getByRole('status').getByText('Toldos del Mercado: obra pagada')).toBeVisible();
	await expect(parada(page, 'Parada 2: Mercado de Pesos y Medidas')).toBeFocused();
	await expect(obra(2)).toHaveCount(1);
	await expect.poll(() => monedas(page)).toBe(tenia - 300);
	await expect(boton(page, /^Toldos del Mercado Pagada$/)).toBeVisible();

	// Con cinco, la insignia. Si no se quiere confirmar, se paga a la primera.
	await page.evaluate(() => {
		const clave = 'rc.ajustes.v1';
		const documento = JSON.parse(localStorage.getItem(clave) ?? '{}');
		documento.partidas[documento.activa].juego = { ...documento.partidas[documento.activa].juego, confirmar_compras: false };
		localStorage.setItem(clave, JSON.stringify(documento));
	});
	await descansar(page);
	await page.goto('/plano?vista=ciudad');
	await enLaCiudad(page);
	await expect(obra(2)).toHaveCount(1);
	for (const nombre of ['Marquesina nueva', 'Buzones nuevos', 'Rótulos de la Calle', 'Tranvía repintado']) {
		await boton(page, new RegExp(`^${nombre}`)).click();
		await boton(page, 'Pagar la obra').click();
		await expect(boton(page, new RegExp(`^${nombre}.*Pagada$`))).toBeVisible();
	}
	await expect(page.getByText('5 de 17 obras pagadas.')).toBeVisible();
	// Su telegrama espera a que se vayan los de las obras: se ven tres a la vez.
	await expect(page.getByText('Vecino de Herrumbre')).toBeVisible({ timeout: 30_000 });
	await expect(page.locator('.ciudad [data-obra]')).toHaveCount(5);
});

test('con sitio, la ficha de una parada sale al lado del plano', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(4, 'Rosa', { haceDias: 40 }));
	const titulo = (nombre: string) => page.getByRole('heading', { level: 2, name: nombre });
	for (const cual of ['Plano', 'Ciudad'] as const) {
		await vista(page, cual).check({ force: true });
		if (cual === 'Ciudad') await enLaCiudad(page);
		await parada(page, 'Parada 1: Barrio de los Casilleros').click();
		await expect(titulo('Barrio de los Casilleros')).toBeFocused();
		await expect(page).toHaveURL(/\/distrito\/1$/);
		await expect(page.getByRole('region', { name: 'Barrio de los Casilleros' })).toContainText('Llaves:');
		await expect(page.getByRole('link', { name: 'Repasar aquí' })).toBeVisible();
		await expect(page.getByRole('link', { name: 'Leer el plan del Jefe' })).toBeVisible();
		await axe(page);
		// Otra, y se cambia. Las cerradas dicen qué las abre y qué se aprende en ellas.
		await parada(page, 'Parada 6: El Archivo Municipal').click();
		await expect(titulo('El Archivo Municipal')).toBeFocused();
		await expect(page.getByRole('region', { name: 'El Archivo Municipal' })).toContainText('Se abre al terminar El Puerto');
		// Escape la cierra, y el foco vuelve a su parada: atrás está el plano, no la ficha de antes.
		await page.keyboard.press('Escape');
		await expect(titulo('El Archivo Municipal')).toBeHidden();
		await expect(parada(page, 'Parada 6: El Archivo Municipal')).toBeFocused();
		await expect(page).toHaveURL(/\/plano/);
	}
	// La que se empieza ahora, no: al llegar se cuenta su escena, a pantalla completa.
	await parada(page, 'Parada 4: Cocheras del Tranvía').click();
	await expect(page.getByRole('heading', { level: 1, name: 'Cocheras del Tranvía' })).toBeAttached();

	// Y sin sitio, cada enlace lleva a su página.
	await page.setViewportSize({ width: 1000, height: 800 });
	await page.goto('/plano');
	await parada(page, 'Parada 1: Barrio de los Casilleros').click();
	await expect(page.getByRole('heading', { level: 1, name: 'Barrio de los Casilleros' })).toBeAttached();
});

test('en un móvil, la ciudad se mueve y se acerca con botones, sin arrastrar', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await entrarCon(page, partidaEnLaParada(4, 'Rosa'));
	// Se ofrece, pero no es la que sale.
	await expect(vista(page, 'Plano')).toBeChecked();
	await vista(page, 'Ciudad').check({ force: true });
	await enLaCiudad(page);
	// Se empieza de cerca, con la parada en la que se está a la vista.
	const ventana = page.locator('.ventana');
	await expect(parada(page, 'Parada 4: Cocheras del Tranvía')).toBeInViewport();
	const izquierda = () => ventana.evaluate((v) => v.scrollLeft);
	const antes = await izquierda();
	await boton(page, 'Mover a la izquierda').click();
	await expect.poll(izquierda).toBeLessThan(antes);
	const mide = () => ventana.evaluate((v) => v.scrollWidth);
	const deCerca = await mide();
	await boton(page, 'Alejar').click();
	await expect.poll(mide).toBeLessThan(deCerca);
	await boton(page, 'Acercar').click();
	await expect.poll(mide).toBe(deCerca);
	// Lo que se desplaza es la maqueta: la página, no. Tampoco con más aire entre las letras ni con el texto al doble.
	const cabe = async (ancho: number) => {
		await page.setViewportSize({ width: ancho, height: 844 });
		expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
	};
	for (const ancho of [390, 320]) await cabe(ancho);
	await axe(page);
	const aire = await page.addStyleTag({
		content: '* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important; }'
	});
	await cabe(320);
	await aire.evaluate((e) => (e as HTMLElement).remove());
	await page.goto('/ajustes/lectura');
	await page.getByRole('slider', { name: 'Tamaño del texto' }).press('End');
	await page.goto('/plano?vista=ciudad');
	await enLaCiudad(page);
	for (const ancho of [390, 1280]) await cabe(ancho);
});

test('arrastrar la ciudad con el ratón la mueve, y no abre la parada que haya debajo', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(4, 'Rosa'), '/plano?vista=ciudad');
	await enLaCiudad(page);
	const ventana = page.locator('.ventana');
	await boton(page, 'Acercar').click();
	await boton(page, 'Acercar').click();
	await parada(page, 'Parada 3: Calle de los Oficios').scrollIntoViewIfNeeded();
	const donde = (await parada(page, 'Parada 3: Calle de los Oficios').boundingBox())!;
	const [x, y] = [donde.x + donde.width / 2, donde.y + donde.height / 2];
	const antes = await ventana.evaluate((v) => v.scrollLeft);
	await page.mouse.move(x, y);
	await page.mouse.down();
	await page.mouse.move(x - 60, y - 20, { steps: 4 });
	await page.mouse.up();
	expect(await ventana.evaluate((v) => v.scrollLeft)).toBe(antes + 60);
	await expect(page).toHaveURL(/\/plano\?vista=ciudad$/);
	await expect(page.locator('#titulo-ficha')).toBeHidden();
	// Sin moverlo es un clic, como en cualquier enlace.
	await parada(page, 'Parada 3: Calle de los Oficios').click();
	await expect(page.locator('#titulo-ficha')).toHaveText('Calle de los Oficios');
});

test('si la ciudad no se puede descargar, se sigue con el plano', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(9, 'Rosa'));
	// El Casino abre dos paradas a la vez.
	await expect(page.getByText('Puedes elegir el orden')).toBeVisible();
	await expect(parada(page, 'Parada 10: Gran Hotel Continental')).toContainText('Disponible');
	await page.route(/\.(js|ts|svelte|css)(\?|$)/, (r) => r.abort());
	await vista(page, 'Ciudad').check({ force: true }).catch(() => undefined);
	await expect(page.getByRole('alert')).toContainText('La vista Ciudad no se ha podido cargar. Puedes seguir con el plano.');
	await expect(vista(page, 'Plano')).toBeChecked();
	await expect(linea(page).getByRole('link')).toHaveCount(17);
});
