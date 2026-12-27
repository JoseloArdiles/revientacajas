// El diario de sesión, jugando de verdad (plan 6.11.6 y 7.6.8): lo que solo sabe la pantalla se apunta donde pasa. Qué
// lleva cada apunte se prueba en `test/unidad/diario.spec.ts`; lo del taller, en `test/datos-uso/taller.spec.ts`.
import { expect, test, type Page } from '@playwright/test';
import { Proyeccion } from '../../src/lib/datos-uso/proyeccion.ts';
import type { Entrada } from '../../src/lib/diario/apuntes.ts';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, repetirCaja, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'Hay que jugar varias paradas para llegar: basta con uno');
	test.setTimeout(90_000);
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/** Entra con esa partida y enciende «Guardar el diario», que viene apagado. */
async function conDiario(page: Page, partida: string) {
	await entrarCon(page, partida, '/ajustes/datos');
	await page.getByRole('switch', { name: 'Guardar el diario' }).click();
	await expect(page.getByText('El diario se guarda desde ahora.')).toBeVisible();
}

/** Lo que hay guardado de la última sesión. */
const guardado = (page: Page) =>
	page.evaluate(
		() =>
			new Promise<Entrada[]>((listo, falla) => {
				const abrir = indexedDB.open('revientacajas');
				abrir.onerror = () => falla(abrir.error);
				abrir.onsuccess = () => {
					const base = abrir.result;
					const suyas = IDBKeyRange.bound('diario/', 'diario/\uffff');
					const pedido = base.transaction('juego').objectStore('juego').getAll(suyas);
					pedido.onerror = () => falla(pedido.error);
					pedido.onsuccess = () => {
						base.close();
						listo((pedido.result.at(-1) as { entradas: Entrada[] } | undefined)?.entradas ?? []);
					};
				};
			})
	);

/** Espera a que esté guardado, que es cada cinco segundos, y devuelve la sesión entera. */
async function cuandoTenga(page: Page, que: Entrada['que'], cuantas = 1): Promise<Entrada[]> {
	let entradas: Entrada[] = [];
	const cuenta = async () => {
		entradas = await guardado(page);
		return entradas.filter((e) => e.que === que).length;
	};
	await expect.poll(cuenta, { timeout: 15_000 }).toBeGreaterThanOrEqual(cuantas);
	return entradas;
}

const de = <T extends Entrada['que']>(entradas: Entrada[], que: T) =>
	entradas.filter((e): e is Extract<Entrada, { que: T }> => e.que === que);

/** La partida viene jugada sin pantalla: puede haber escenas por ver. */
async function sinEscenas(jugador: Jugador, loDeDetras: ReturnType<Page['locator']>) {
	const saltar = jugador.boton('Saltar la escena');
	await expect(loDeDetras.or(saltar).first()).toBeVisible();
	while (await saltar.isVisible()) {
		await saltar.click();
		await expect(loDeDetras.or(saltar).first()).toBeVisible();
	}
}

/**
 * El arranque solo se mide si no se ha pulsado nada, y para el navegador lo que mira Playwright cuenta como pulsar.
 * Vale para lo que se abra desde ahora.
 */
const sinTocarNada = (page: Page) =>
	page.addInitScript(() => {
		const nada = { hasBeenActive: false, isActive: false };
		Object.defineProperty(navigator, 'userActivation', { value: nada, configurable: true });
	});

test('del plan del Jefe quedan las páginas y sus láminas, también lo que se mira a pantalla completa', async ({
	page
}) => {
	const jugador = new Jugador(page, 5);
	await conDiario(page, partidaEnLaParada(5, 'Rosa'));
	await sinTocarNada(page);
	await page.goto('/distrito/5/plan?pagina=2');
	const ampliar = page.getByRole('link', { name: 'Ampliar la lámina' }).first();
	await sinEscenas(jugador, ampliar);

	await jugador.boton('Paso adelante').first().click();
	await ampliar.click();
	const grande = page.getByRole('dialog', { name: 'Lámina a pantalla completa' });
	await expect(grande.getByText(/^Paso 2 de \d+$/)).toBeVisible();
	await page.keyboard.press('ArrowRight');
	await expect(grande.getByText(/^Paso 3 de \d+$/)).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(grande).toHaveCount(0);
	await page.getByRole('link', { name: 'Saltar el plan' }).click();
	await page.waitForURL('**/caja/**');

	const entradas = await cuandoTenga(page, 'plan');
	expect(de(entradas, 'plan')).toEqual([
		expect.objectContaining({ parada: '5', pantallas_vistas: 1, micro_acertadas: 0, saltado: true })
	]);
	const laminas = de(entradas, 'lamina');
	expect(new Set(laminas.map((l) => l.origen))).toEqual(new Set(['plan']));
	expect(laminas[0]).toMatchObject({
		guion: expect.stringMatching(/^G05-/),
		pasos_vistos: 3,
		hasta_el_final: false
	});
	// La página se ha abierto sola: se sabe lo que ha tardado en estar lista.
	expect(de(entradas, 'arranque')).toEqual([expect.objectContaining({ ms: expect.any(Number) })]);
});

test('la lámina de los rayos X va delante de la respuesta, y la del resultado, en su explicación', async ({
	page
}) => {
	const jugador = new Jugador(page, 5);
	await conDiario(page, partidaEnLaParada(6, 'Rosa'));
	await repetirCaja(page, 5, 'muelle');
	await sinEscenas(jugador, page.locator('#titulo-reto'));
	await page.keyboard.press('p');
	await jugador.boton('Usar el estetoscopio').click();
	await jugador.boton('Usar los rayos X').click();
	await jugador.boton('Ir a la lámina').click();
	const reto = await jugador.contestar(true);
	await seExplica(page);
	await jugador.boton('Ver la lámina paso a paso').click();
	const lamina = page.getByRole('region', { name: 'Lámina del reto' });
	await expect(lamina.getByText(/^Paso 1 de \d+$/)).toBeVisible();
	await jugador.boton('Paso adelante').click();
	await jugador.boton('Siguiente rueda').click();

	const entradas = await cuandoTenga(page, 'explicacion');
	const [antes, ...mas] = de(entradas, 'lamina');
	expect(mas).toEqual([]);
	expect(antes).toMatchObject({ origen: 'rayos_x' });
	const respondida = entradas.findIndex((e) => e.que === 'accion' && e.accion.tipo === 'Responder');
	expect(entradas.indexOf(antes!)).toBeLessThan(respondida);
	expect(de(entradas, 'explicacion')).toEqual([
		expect.objectContaining({ reto, guion: antes!.guion, pasos_vistos: 2, inspectora: false })
	]);
	// Antes de contestar solo se enseña hasta lo que decide; después, entera.
	expect(de(entradas, 'explicacion')[0]!.pasos_total).toBeGreaterThan(antes!.pasos_total);

	const proyeccion = new Proyeccion();
	const hechos = entradas.flatMap((e) => proyeccion.tras(e));
	expect(hechos.filter((h) => h.tipo === 'rueda')).toMatchObject([{ reto, pista: 2, lamina_antes: true }]);
});

test('un error que se enseña deja su número y su pantalla, y nada más', async ({ page }) => {
	await conDiario(page, partidaEnLaParada(1, 'Rosa'));
	await page.route('**/contenido/distritos/01-*.json', (ruta) => ruta.abort());
	await page.goto('/distrito/1');
	await expect(page.getByRole('heading', { name: /^No se ha podido cargar/ })).toBeVisible();
	const errores = de(await cuandoTenga(page, 'error'), 'error');
	expect(errores).toEqual([
		{ que: 'error', t: expect.any(Number), error: 'P28-2', pantalla: 'P06' }
	]);
});
