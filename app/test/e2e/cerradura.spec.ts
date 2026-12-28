// Las ayudas de la cerradura: saltar al código, copiarlo, lo que queda por debajo, el atajo de la primera vez, los huecos
// con fichas y el mensaje de un programa que se detiene (plan 3.12.9, 4.12.4, 4.13.3 y 4.15).
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Escritorio } from './escritorio.ts';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta, seExplica, sinConsejos } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

async function sinFallosDeAxe(page: Page) {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
}

test('la primera vez se dice el atajo; se salta al código y se copia', async ({ page, context, browserName }) => {
	if (browserName === 'chromium') await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const escena = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(escena, () => escena.click(), { noWaitAfter: true });
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	const idea = jugador.boton('Ya tengo una idea');
	await expect(page.locator('#titulo-reto')).toBeVisible();
	if (await idea.isVisible()) await idea.click();
	const atajo = page.getByText(/^Atajo: (Ctrl\s*\+\s*)?Intro$/);
	await expect(atajo).toBeVisible();
	await sinFallosDeAxe(page);

	const saltar = page.getByRole('link', { name: 'Saltar al código' });
	await saltar.focus();
	await expect(saltar).toBeInViewport();
	await page.keyboard.press('Enter');
	const codigo = page.getByRole('region', { name: /^Código del reto/ });
	await expect(codigo).toBeFocused();

	await jugador.boton('Copiar código').click();
	await expect(page.getByRole('status').filter({ hasText: 'Copiado.' })).toBeVisible();
	if (browserName === 'chromium') {
		const copiado = await page.evaluate(() => navigator.clipboard.readText());
		expect(copiado).toContain('fn main()');
		expect(copiado).not.toContain('@@');
	}

	// Después de probar una vez, ya se sabe: ni en la rueda siguiente ni al volver.
	await jugador.contestar(true);
	await seExplica(page);
	await descansar(page);
	await page.reload();
	await expect(page.locator('#titulo-reto')).toBeVisible();
	if (await idea.isVisible()) await idea.click();
	await expect(jugador.boton('Probar combinación')).toBeVisible();
	await expect(atajo).toHaveCount(0);
});

test('si no cabe entero, el código se desplaza por dentro y dice cuántas líneas quedan', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 800 });
	await page.goto('/dev/reto/R10.47');
	const codigo = page.getByRole('region', { name: /^Código del reto/ });
	const quedan = page.getByText(/^Hay \d+ líneas más abajo/);
	await expect(quedan).toBeVisible();
	const cuantas = async () => Number(/\d+/.exec((await quedan.textContent()) ?? '')?.[0]);
	const antes = await cuantas();
	// Con el teclado también: la ventanilla recibe el foco.
	await codigo.focus();
	await expect(codigo).toBeFocused();
	await codigo.evaluate((e) => (e.scrollTop += 200));
	await expect.poll(cuantas).toBeLessThan(antes);
	await sinFallosDeAxe(page);
	await codigo.evaluate((e) => (e.scrollTop = e.scrollHeight));
	await expect(quedan).toHaveCount(0);

	// En el móvil se ve entero: se desplaza la página, y no hay una ventanilla dentro de otra.
	await page.setViewportSize({ width: 390, height: 844 });
	await expect.poll(() => codigo.evaluate((e) => e.scrollHeight - e.clientHeight)).toBeLessThanOrEqual(1);
	await expect(quedan).toHaveCount(0);
});

test('los huecos que se escriben se pueden rellenar con fichas, y entre ellas hay trampas', async ({ page }) => {
	await page.goto('/dev/reto/R04.49');
	const huecos = page.locator('.codigo .hueco');
	const fichas = page.getByRole('group', { name: 'Fichas' });
	await expect(huecos.first()).toBeVisible();
	// Con ratón y teclado, en automático se escribe.
	await expect(fichas).toHaveCount(0);

	await page.goto('/ajustes/accesibilidad');
	await page
		.getByRole('radiogroup', { name: 'Huecos con fichas en vez de escribir' })
		.getByRole('radio', { name: 'Siempre' })
		.check();
	await page.goto('/dev/reto/R04.49');
	await expect(huecos).toHaveCount(2);
	expect(await fichas.getByRole('button').count()).toBeGreaterThan(2);
	const primera = fichas.getByRole('button').first();
	const texto = (await primera.innerText()).trim();
	await primera.click();
	await expect(huecos.first()).toHaveValue(texto);
	await huecos.first().press('Delete');
	await expect(huecos.first()).toHaveValue('');
	await sinFallosDeAxe(page);

	// En lo más estrecho, la ficha más larga se lee entera dentro de su hueco.
	await page.setViewportSize({ width: 320, height: 800 });
	await new Jugador(page, 4).contestar(true);
	expect(await seExplica(page)).toMatch(/encaja|bien/i);
	const seSale = () =>
		page.evaluate(() => {
			const codigo = document.querySelector('.codigo .codigo-leible');
			return Math.max(
				document.documentElement.scrollWidth - innerWidth,
				(codigo?.scrollWidth ?? 0) - (codigo?.clientWidth ?? 0)
			);
		});
	await expect.poll(seSale).toBeLessThanOrEqual(0);
});

test('si el programa se detiene, se elige con qué mensaje', async ({ page }) => {
	const jugador = new Jugador(page, 11);
	await page.goto('/dev/reto/R12.24');
	const mensajes = page.getByRole('group', { name: '¿Con qué mensaje?' });
	const seDetiene = page.getByRole('checkbox', { name: /^El programa se detiene/ });
	await expect(seDetiene).toBeVisible();
	await expect(mensajes).toHaveCount(0);
	await seDetiene.check();
	expect(await mensajes.getByRole('radio').count()).toBeGreaterThan(2);
	await sinFallosDeAxe(page);

	// Marcarla y no elegir ninguno es dejarlo a medias.
	await page.locator('.respuesta textarea').fill('Ok(11)\nErr("está vacía")');
	await jugador.boton('Probar combinación').click();
	await expect(page.locator('#titulo-resultado')).toHaveCount(0);
	await mensajes.getByRole('radio', { name: 'en una saca no caben 80' }).check();
	await seDetiene.uncheck();
	await expect(mensajes).toHaveCount(0);

	await jugador.contestar(true);
	expect(await seExplica(page)).toMatch(/encaja|bien/i);
	await page.getByRole('button', { name: 'Otra vez' }).click();

	// Con la salida buena y otro mensaje, se dice cuál era.
	await page.locator('.respuesta textarea').fill('Ok(11)\nErr("está vacía")');
	await seDetiene.check();
	const otros = page.locator('.respuesta .mensajes label').filter({ hasNotText: 'no caben 80' });
	await otros.first().getByRole('radio').check();
	await jugador.boton('Probar combinación').click();
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	await sinFallosDeAxe(page);
});

/** Pasa de rueda en rueda hasta dar con lo que se busca. `esta` contesta las que no son. */
async function buscarRueda(jugador: Jugador, esta: () => Promise<boolean>) {
	const { page } = jugador;
	const escena = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(escena, () => escena.click(), { noWaitAfter: true });
	for (let i = 0; i < 12; i++) {
		await expect(page.locator('#titulo-reto')).toBeVisible();
		if (await esta()) return;
		await seExplica(page);
		if (await jugador.boton('Girar la manivela').isVisible()) break;
		await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();
	}
	throw new Error('En esta caja no ha salido ninguna rueda así');
}

test('mientras el Escribano pregunta por qué, lo contestado ya no se cambia', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	const porque = page.getByRole('heading', { name: 'Dígame por qué' });
	const elegida = page.locator('.respuesta .opciones label:has(input:checked) .num');
	await buscarRueda(jugador, async () => {
		await jugador.contestar(true);
		await expect(porque.or(page.locator('#titulo-resultado'))).toBeVisible();
		return (await porque.isVisible()) && (await elegida.count()) === 1;
	});
	const suya = await elegida.innerText();
	const total = await page.locator('.respuesta .opciones input').count();
	expect(total).toBeGreaterThan(1);

	// Ni con su tecla, ni en la lista, ni en el dial.
	for (let n = 1; n <= total; n++) await page.keyboard.press(String(n));
	await expect(elegida).toHaveText(suya);
	const otra = suya === '1' ? 1 : 0;
	await page.locator('.respuesta .opciones label').nth(otra).click({ force: true });
	await expect(elegida).toHaveText(suya);
	const marca = page.getByTestId('dial').locator('.marca').nth(otra);
	if (await marca.isVisible()) await marca.click({ force: true });
	await expect(elegida).toHaveText(suya);

	// Y lo que se marca al final es lo que se contestó.
	await page.locator('.razones button').first().click();
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
	await expect(page.locator('.respuesta .opciones label')).toHaveCount(1);
	await expect(page.getByText('Tu respuesta, y es la buena')).toBeVisible();
});

test('al recargar mientras se pregunta por qué, lo contestado sigue marcado', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	const porque = page.getByRole('heading', { name: 'Dígame por qué' });
	const elegida = page.locator('.respuesta .opciones label:has(input:checked) .num');
	await buscarRueda(jugador, async () => {
		await jugador.contestar(true);
		await expect(porque.or(page.locator('#titulo-resultado'))).toBeVisible();
		return (await porque.isVisible()) && (await elegida.count()) === 1;
	});
	const suya = await elegida.innerText();
	await descansar(page);
	await page.reload();
	await expect(porque).toBeVisible();
	await expect(elegida).toHaveText(suya);
	// En el dial, también.
	const marcas = page.getByTestId('dial').locator('.marca');
	if (await marcas.first().isVisible()) await expect(marcas.nth(Number(suya) - 1)).toHaveClass(/elegida/);

	await page.locator('.razones button').first().click();
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
	await expect(page.locator('.respuesta .opciones label')).toHaveCount(1);
	await expect(page.getByText('Tu respuesta, y es la buena')).toBeVisible();
});

test('durante la corazonada, las teclas no hacen lo que todavía no se ve', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	const idea = jugador.boton('Ya tengo una idea');
	// Tras varios fallos muy rápidos, Reme pide pensar antes de ver las opciones.
	await buscarRueda(jugador, async () => {
		if (await idea.isVisible()) return true;
		await jugador.contestar(false);
		return false;
	});
	const pistas = page.getByRole('complementary', { name: 'Pistas' });
	const resultado = page.locator('#titulo-resultado');
	await expect(jugador.boton('No lo sé todavía')).toHaveCount(0);
	for (const tecla of ['p', 'n']) await page.keyboard.press(tecla);
	await page.waitForTimeout(300);
	await expect(pistas).toHaveCount(0);
	await expect(resultado).toHaveCount(0);
	await expect(idea).toBeVisible();

	// Con los botones a la vista, sí.
	await idea.click();
	await page.keyboard.press('n');
	await expect(resultado).toBeVisible();
});

test('Escape cierra las pistas, y solo sin nada abierto pone la pausa', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	const pedir = jugador.boton('Pedir pista al Tuerto');
	const idea = jugador.boton('Ya tengo una idea');
	await buscarRueda(jugador, async () => {
		if (await idea.isVisible()) await idea.click();
		return pedir.isVisible();
	});
	const pistas = page.getByRole('complementary', { name: 'Pistas' });
	const pausa = page.getByRole('dialog', { name: 'Pausa' });
	await pedir.click();
	await expect(pistas).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(pistas).toHaveCount(0);
	await expect(pausa).toHaveCount(0);
	await expect(pedir).toBeFocused();
	await page.keyboard.press('Escape');
	await expect(pausa).toBeVisible();
});

test('mientras se compila lo escrito, ni «No lo sé todavía» ni seguir escribiendo cambian lo que se prueba', async ({ page, browserName }) => {
	test.skip(browserName === 'firefox', 'El taller no se abre nunca en Firefox, y ahí no se puede pegar el código entero');
	let contestar = (_: { vale: boolean }) => {};
	const app = await Escritorio.en(
		page,
		{ probar_respuesta: () => new Promise((listo) => (contestar = listo)) },
		partidaEnLaParada(2, 'Rosa', { antesDe: '01-barrio-de-los-casilleros/trastienda' })
	);
	await sinConsejos(page);
	await page.goto('/distrito/1/caja/trastienda/rueda/1');
	const jugador = new Jugador(page, 1);
	const editor = page.locator('.cm-content');
	await buscarRueda(jugador, async () => {
		const idea = jugador.boton('Ya tengo una idea');
		if (await idea.isVisible()) await idea.click();
		// El editor se descarga aparte y tarda un poco más: se reconoce por lo que se pide.
		if (await page.getByText(/^Usa est(e nombre|os nombres), tal cual/).isVisible()) return true;
		// Una ranura tiene dos variantes de escribir y otra que no: si toca esa, la rueda vuelve con una de las dos.
		await jugador.boton('No lo sé todavía').click();
		return false;
	});
	// Con los nombres que pide cada uno de los cuatro que pueden salir: si falta el suyo, ni se compila.
	const suyo =
		'const TARIFA: u32 = 3;\nconst CASILLEROS: u32 = 40;\n\nfn main() {\n    let (intentos, botin) = (2, 65);\n    println!("{intentos} {botin} {TARIFA} {CASILLEROS}");\n}';
	await editor.fill(suyo);
	await jugador.boton('Probar combinación').click();
	await expect(jugador.boton('Lo estoy probando…')).toBeVisible();
	await expect.poll(() => app.de('probar_respuesta').length).toBe(1);
	await jugador.boton('No lo sé todavía').click({ force: true });
	await page.keyboard.press('n');
	// Mientras tanto se puede seguir escribiendo, pero lo que se corrige es lo que se probó.
	await editor.fill(suyo.replace('(2, 65)', '(7, 99)'));
	contestar({ vale: true });
	await expect(page.locator('#titulo-resultado')).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Tu programa' })).toBeVisible();
	const programa = page.getByRole('region', { name: /^Tu programa/ });
	await expect(programa).toContainText('let (intentos, botin) = (2, 65);');
	await expect(programa).not.toContainText('(7, 99)');
	await expect(page.getByRole('link', { name: /^Abrir tu programa en el Playground/ })).toBeVisible();
});

test('«No lo sé todavía» no da por contestado lo que se había marcado', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	const idea = jugador.boton('Ya tengo una idea');
	const opciones = page.locator('.respuesta .opciones label');
	await buscarRueda(jugador, async () => {
		if (await idea.isVisible()) await idea.click();
		if ((await opciones.count()) > 0) return true;
		await jugador.contestar(true);
		return false;
	});
	await opciones.first().click();
	await jugador.boton('No lo sé todavía').click();
	await seExplica(page);
	await expect(opciones.first()).toContainText('La respuesta');
	await expect(page.locator('.respuesta')).not.toContainText('Tu respuesta');
});

test('en «¿Compila?», la línea que se tocó antes de cambiar de idea no se corrige', async ({ page }) => {
	await page.goto('/dev/reto/R04.59');
	const si = page.locator('.respuesta .opciones label').first();
	await page.locator('.respuesta .opciones label').last().click();
	await page.getByLabel('Línea 2', { exact: true }).check();
	await si.click();
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	await seExplica(page);
	await expect(page.locator('.codigo li.marcada')).toHaveCount(0);
});
