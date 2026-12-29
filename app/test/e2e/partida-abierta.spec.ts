// La partida que se está jugando, cuando algo va mal alrededor: el navegador se queda sin sitio, hay dos pestañas o
// dos pantallas la piden a la vez. Nada de eso puede perder lo jugado ni dejarla cerrada con llave.
import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';
import type { Almacen } from '../../src/lib/partidas/almacen.ts';
import type * as Partida from '../../src/lib/partidas/partida.ts';
import { partidaEnLaParada } from './jugador.ts';
import { entrarCon, sinConsejos } from './recorrido.ts';

declare const partidas: { almacen: Almacen } & typeof Partida;

const EN_OTRA = 'Esta partida ya está abierta en otra pestaña.';

async function banco(page: Page) {
	await page.goto('/dev/partidas');
	await page.waitForFunction(() => 'partidas' in window);
}

/** Deja guardada una partida por alias, cada una con su copia. Devuelve sus identificadores. */
async function conPartidas(page: Page, ...alias: string[]) {
	await sinConsejos(page);
	await banco(page);
	return page.evaluate(async (alias) => {
		const ids: string[] = [];
		for (const cual of alias) {
			const abierta = await partidas.nuevaPartida();
			await abierta.jugar({ tipo: 'Entrar' });
			await abierta.guardado.ya();
			const { perfil } = abierta.motor.vista();
			await abierta.jugar({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias: cual } });
			await abierta.cerrar();
			ids.push(abierta.motor.id);
		}
		return ids;
	}, alias);
}

const nombres = (page: Page) =>
	page.evaluate(async () => (await partidas.almacen.lista()).map((p) => p.resumen?.perfil.alias));

/** Se elige en la pared de «¿Quién juega?». */
async function elegir(page: Page, alias: string) {
	await page.getByRole('radiogroup', { name: 'Partidas guardadas' }).getByRole('radio', { name: alias }).check();
}

async function jugarComo(page: Page, alias: string) {
	await elegir(page, alias);
	await page.getByRole('button', { name: `Jugar como ${alias}` }).click();
}

/** Entra en la portada con esa partida, y la deja abierta en esta pestaña. */
async function entrarComo(page: Page, alias: string) {
	await page.goto('/partidas');
	await jugarComo(page, alias);
	await expect(page.getByText(`ahora juega ${alias}`)).toBeVisible();
}

/** Con `lleno(page, true)`, el navegador se queda sin sitio para guardar nada. */
const quePuedaLlenarse = (page: Page) =>
	page.addInitScript(() => {
		const poner = IDBObjectStore.prototype.put;
		IDBObjectStore.prototype.put = function (...lo) {
			if ((window as { lleno?: boolean }).lleno) throw new DOMException('Sin sitio', 'QuotaExceededError');
			return poner.apply(this, lo);
		};
	});
const lleno = (page: Page, si: boolean) => page.evaluate((lleno) => Object.assign(window, { lleno }) && undefined, si);

/** «Importar progreso» con ese archivo, hasta el diálogo que pregunta qué hacer. */
async function importar(page: Page, partida: string) {
	const ventana = page.waitForEvent('filechooser');
	await page.getByRole('button', { name: 'Importar progreso' }).click();
	const archivo = { name: 'partida.json', mimeType: 'application/json', buffer: Buffer.from(partida) };
	await (await ventana).setFiles(archivo);
	return page.getByRole('dialog', { name: 'Importar progreso' });
}

test('sin sitio para guardar no se cambia de partida, y se sigue con la que había', async ({ page }) => {
	await quePuedaLlenarse(page);
	await conPartidas(page, 'Lince', 'Rosa');
	await entrarComo(page, 'Lince');
	await page.getByRole('link', { name: /Cambiar de partida/ }).click();
	await lleno(page, true);

	// Lo que se cambia ya no cabe.
	await page.getByRole('button', { name: 'Cambiar el alias' }).click();
	const nombrar = page.getByRole('dialog');
	await nombrar.getByRole('textbox').fill('Gata');
	await nombrar.getByRole('button', { name: 'Cambiar el alias' }).click();
	await expect(nombrar.getByRole('alert')).toContainText('No queda sitio');
	await nombrar.getByRole('button', { name: 'Dejarlo como está' }).click();

	// Las dos veces se dice: cambiar ahora sería perder lo que falta por guardar.
	for (const _ of [1, 2]) {
		await jugarComo(page, 'Rosa');
		await expect(page.getByRole('alert')).toContainText('No queda sitio');
		await expect(page).toHaveURL('/partidas');
		await elegir(page, 'Lince');
	}
	// La de antes sigue abierta aquí: ni se ha cerrado, ni es de «otra pestaña».
	await page.getByRole('button', { name: 'Jugar como Lince' }).click();
	await expect(page.getByText('ahora juega Gata')).toBeVisible();

	// Con sitio otra vez, se cambia y no se ha perdido nada.
	await page.getByRole('link', { name: /Cambiar de partida/ }).click();
	await lleno(page, false);
	await jugarComo(page, 'Rosa');
	await expect(page.getByText('ahora juega Rosa')).toBeVisible();
	await banco(page);
	expect((await nombres(page)).sort()).toEqual(['Gata', 'Rosa']);
});

test('si jugando no se puede guardar, se dice, y la copia que se exporta lleva lo último', async ({ page }) => {
	await quePuedaLlenarse(page);
	await conPartidas(page, 'Lince');
	await entrarComo(page, 'Lince');
	const aviso = page.getByRole('status').filter({ hasText: 'No se ha podido guardar tu progreso.' });
	await page.getByRole('link', { name: /Cambiar de partida/ }).click();
	await lleno(page, true);
	await page.getByRole('button', { name: 'Cambiar el alias' }).click();
	const nombrar = page.getByRole('dialog');
	await nombrar.getByRole('textbox').fill('Gata');
	await nombrar.getByRole('button', { name: 'Cambiar el alias' }).click();
	await nombrar.getByRole('button', { name: 'Dejarlo como está' }).click();
	await expect(aviso).toContainText('No queda sitio');

	const descarga = page.waitForEvent('download');
	await aviso.getByRole('button', { name: 'Exportar progreso' }).click();
	const archivo = await readFile(await (await descarga).path(), 'utf8');
	expect(archivo).toContain('"Gata"');
	await expect(page.getByRole('status').filter({ hasText: 'Progreso exportado' })).toBeVisible();
});

test('si no cabe la que sustituye a otra, al repetirlo la sustituye', async ({ page }) => {
	await quePuedaLlenarse(page);
	await conPartidas(page, 'Lince');
	await entrarComo(page, 'Lince');
	await page.getByRole('link', { name: /Cambiar de partida/ }).click();
	const dialogo = await importar(page, partidaEnLaParada(1, 'Rosa'));
	await dialogo.getByRole('radio', { name: /Sustituir la partida actual/ }).check();
	await lleno(page, true);
	await dialogo.getByRole('button', { name: 'Sustituir mi partida' }).click();
	await expect(dialogo.getByRole('alert')).toContainText('No queda sitio');
	await expect(dialogo.getByRole('radio', { name: 'Sustituir la partida actual (Lince)' })).toBeChecked();

	await lleno(page, false);
	await dialogo.getByRole('button', { name: 'Sustituir mi partida' }).click();
	await expect(page.getByText('ahora juega Rosa')).toBeVisible();
	await banco(page);
	expect(await nombres(page)).toEqual(['Rosa']);
});

test('si al importar se corta la red, al repetirlo no se importa dos veces', async ({ page }) => {
	await conPartidas(page, 'Lince');
	await page.goto('/partidas');
	const dialogo = await importar(page, partidaEnLaParada(1, 'Rosa'));
	await page.route('**/contenido/indice*.json', (ruta) => ruta.abort());
	await dialogo.getByRole('button', { name: 'Importar progreso' }).click();
	await expect(dialogo.getByRole('alert')).toContainText('Comprueba tu conexión');
	await page.unroute('**/contenido/indice*.json');
	await dialogo.getByRole('button', { name: 'Importar progreso' }).click();
	await expect(page.getByText('ahora juega Rosa')).toBeVisible();
	await banco(page);
	expect((await nombres(page)).sort()).toEqual(['Lince', 'Rosa']);
});

test('una partida de otra versión que no se pudo guardar al abrirla no pisa lo que se juega después', async ({
	page
}) => {
	const [id] = await conPartidas(page, 'Lince');
	// Si el contenido cambia un nombre que sale en ella, aunque sea por el mismo, al abrirla se guarda entera otra vez.
	await page.route('**/contenido/indice*.json', async (ruta) => {
		const respuesta = await ruta.fetch();
		const cajas = { panuelo_laton: 'panuelo_laton' };
		await ruta.fulfill({ response: respuesta, json: { ...(await respuesta.json()), renombres: { cajas } } });
	});
	await banco(page);
	const falla = await page.evaluate(async (id) => {
		const { guardar } = partidas.almacen;
		partidas.almacen.guardar = () => Promise.reject(new Error('Ahora no se puede guardar.'));
		const falla = await partidas.abrirPartida(id!).then(() => 'se ha abierto', (e: Error) => e.message);
		partidas.almacen.guardar = guardar;
		return falla;
	}, id);
	expect(falla).toBe('Ahora no se puede guardar.');

	await page.evaluate(async (id) => {
		const abierta = await partidas.abrirPartida(id!);
		const { perfil } = abierta.motor.vista();
		await abierta.jugar({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias: 'Gata' } });
		await abierta.guardado.ya();
		// Al dejar de verse, cada partida abierta guarda lo suyo.
		Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true });
		document.dispatchEvent(new Event('visibilitychange'));
	}, id);
	await page.waitForTimeout(500);
	expect(await nombres(page)).toEqual(['Gata']);
});

test('dos pantallas que la piden a la vez la abren una sola vez', async ({ page }) => {
	await page.addInitScript(() => {
		// En el prototipo: WebKit puede volver a crear `navigator.locks`, y lo que se le ponga se pierde.
		const pedir = LockManager.prototype.request as (...lo: unknown[]) => unknown;
		const pedidas: string[] = [];
		Object.assign(window, { pedidas });
		LockManager.prototype.request = function (this: LockManager, nombre: string, ...lo: unknown[]) {
			pedidas.push(nombre);
			return pedir.call(this, nombre, ...lo);
		} as typeof LockManager.prototype.request;
	});
	const [id] = await conPartidas(page, 'Lince');
	await page.goto('/');
	await expect(page.getByText('ahora juega Lince')).toBeVisible();
	await page.getByRole('link', { name: 'Plano de Herrumbre' }).click();
	await expect(page).toHaveURL('/plano');

	// Se recarga con mala red y, sin esperar a que abra, se vuelve atrás: la portada también la pide.
	let llega = () => {};
	const nucleo = new Promise<void>((listo) => (llega = listo));
	await page.route('**/*.wasm', async (ruta) => {
		await nucleo;
		await ruta.continue();
	});
	const pedido = page.waitForRequest('**/*.wasm');
	await page.reload({ waitUntil: 'commit' });
	await pedido;
	await page.goBack({ waitUntil: 'commit' });
	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	llega();
	await expect(page.getByText('ahora juega Lince')).toBeVisible();
	await expect(page.getByText(EN_OTRA)).toHaveCount(0);
	const pedidas = await page.evaluate(() => (window as unknown as { pedidas: string[] }).pedidas);
	expect(pedidas.filter((nombre) => nombre === `revientacajas/${id}`)).toHaveLength(1);
});

test('si al abrirla se corta una descarga, al volver a intentarlo se abre', async ({ page }) => {
	await conPartidas(page, 'Lince');
	let cortada = false;
	await page.route('**/contenido/indice*.json', async (ruta) => {
		if (cortada) return ruta.continue();
		cortada = true;
		await ruta.abort();
	});
	await page.goto('/');
	await expect(page.getByText('Comprueba tu conexión')).toBeVisible();
	await page.getByRole('button', { name: 'Volver a intentarlo' }).click();
	await expect(page.getByText('ahora juega Lince')).toBeVisible();
	await expect(page.getByText(EN_OTRA)).toHaveCount(0);
});

test('con dos pestañas, cada partida se ve con sus ajustes', async ({ page, context }) => {
	await conPartidas(page, 'Lince', 'Rosa');
	const suTema = (pagina: Page) => pagina.locator('html');
	const poner = (pagina: Page, cual: 'Noche' | 'Día') =>
		pagina.getByRole('radiogroup', { name: 'Noche o día' }).getByText(cual).click();
	await entrarComo(page, 'Lince');
	await poner(page, 'Día');
	const otra = await context.newPage();
	await entrarComo(otra, 'Rosa');
	await poner(otra, 'Noche');
	await expect(suTema(otra)).toHaveAttribute('data-tema', 'noche');

	// A la primera le llega el aviso de que ha cambiado algo, pero no es suyo.
	await page.waitForTimeout(300);
	await expect(suTema(page)).toHaveAttribute('data-tema', 'dia');
	// Y lo que cambie ella tampoco es de la otra.
	await poner(page, 'Noche');
	await poner(page, 'Día');
	await page.waitForTimeout(300);
	await expect(suTema(otra)).toHaveAttribute('data-tema', 'noche');
});

test('con dos pestañas, al recargar cada una sigue con su partida', async ({ page, context }) => {
	await conPartidas(page, 'Lince', 'Rosa');
	await entrarComo(page, 'Lince');
	const otra = await context.newPage();
	await entrarComo(otra, 'Rosa');
	await page.reload();
	await expect(page.getByText('ahora juega Lince')).toBeVisible();
	await otra.reload();
	await expect(otra.getByText('ahora juega Rosa')).toBeVisible();
});

test('si la última está abierta en otra pestaña, se puede elegir otra', async ({ page, context }) => {
	await conPartidas(page, 'Lince', 'Rosa');
	await entrarComo(page, 'Rosa');
	const otra = await context.newPage();
	await otra.goto('/plano');
	await expect(otra.getByText(EN_OTRA)).toBeVisible();
	await otra.getByRole('link', { name: 'Ver las partidas guardadas' }).click();
	await jugarComo(otra, 'Lince');
	await expect(otra.getByText('ahora juega Lince')).toBeVisible();
});

test('lo que llega tarde de una partida no se ve en la siguiente', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Lince'), '/');
	await conPartidas(page, 'Rosa');
	await entrarComo(page, 'Lince');

	// El golpe del día necesita un distrito que tarda en llegar. Mientras, se cambia de partida.
	let llega = () => {};
	const red = new Promise<void>((listo) => (llega = listo));
	await page.route('**/contenido/distritos/*.json', async (ruta) => {
		await red;
		await ruta.continue();
	});
	const pedido = page.waitForRequest('**/contenido/distritos/*.json');
	await page.getByRole('link', { name: /golpe del día/ }).first().click();
	await pedido;
	await page.goBack();
	await page.getByRole('link', { name: /Cambiar de partida/ }).click();
	await jugarComo(page, 'Rosa');
	await expect(page.getByText('ahora juega Rosa')).toBeVisible();
	const bajado = page.waitForResponse('**/contenido/distritos/*.json');
	llega();
	await bajado;
	await page.waitForTimeout(500);
	await expect(page.getByText('ahora juega Rosa')).toBeVisible();
});

test('la que está abierta en otra pestaña no se borra ni vuelve a una copia', async ({ page, context }) => {
	await conPartidas(page, 'Lince', 'Rosa');
	const otra = await context.newPage();
	await sinConsejos(otra);
	await entrarComo(otra, 'Rosa');

	await page.goto('/partidas');
	await elegir(page, 'Rosa');
	await page.getByRole('button', { name: 'Copias guardadas' }).click();
	const copias = page.getByRole('dialog', { name: /Copias guardadas/ });
	await copias.getByRole('button', { name: 'Volver a esta copia' }).click();
	await expect(copias.getByRole('alert')).toHaveText(EN_OTRA);
	await copias.getByRole('button', { name: 'Cerrar', exact: true }).last().click();

	await page.getByRole('button', { name: 'Borrar esta partida' }).click();
	const borrar = page.getByRole('dialog', { name: '¿Borrar la partida de Rosa?' });
	const borrarla = borrar.getByRole('button', { name: 'Borrar la partida de Rosa' });
	await borrarla.click();
	await expect(borrar.getByRole('alert')).toHaveText(EN_OTRA);

	// Cerrada la otra, ya se puede.
	await otra.close();
	// El navegador tarda un momento en dar por cerrada la otra pestaña.
	await expect(async () => {
		await borrarla.click({ timeout: 1000 });
		await expect(borrar).toBeHidden({ timeout: 1000 });
	}).toPass({ timeout: 10_000 });
	await expect(page.getByRole('radio', { name: 'Rosa' })).toHaveCount(0);
});
