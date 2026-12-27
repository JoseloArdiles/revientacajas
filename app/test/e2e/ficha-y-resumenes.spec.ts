// La ficha de un distrito y los resúmenes de caja y de distrito: por dónde se sigue, repetir una caja sin querer empezarla
// y volver a leer lo que ha pasado en ella.
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, descansar, entrarCon, quieta } from './recorrido.ts';

const BARRIO = '01-barrio-de-los-casilleros';
const indice = JSON.parse(
	readFileSync(new URL('../../static/contenido/indice.json', import.meta.url), 'utf8')
) as { cajas: { id: string; parada: number | 'banco'; clase: string; nombre: string }[] };

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/** Las partidas de las pruebas no han visto ninguna escena: se saltan según salen. */
async function sinEscenas(page: Page) {
	const saltar = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(saltar, () => saltar.click().catch(() => undefined), { noWaitAfter: true });
}

async function sinFallosDeAxe(page: Page) {
	for (const colorScheme of ['light', 'dark'] as const) {
		await page.emulateMedia({ reducedMotion: 'reduce', colorScheme });
		await quieta(page);
		const { violations } = await new AxeBuilder({ page }).analyze();
		expect(violations.map((v) => `${colorScheme}: ${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
	}
}

/** Que no haya que desplazar la página de lado. */
async function cabe(page: Page, ...anchos: number[]) {
	for (const width of anchos) {
		await page.setViewportSize({ width, height: 800 });
		await quieta(page);
		const sobra = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
		expect(sobra, `a ${width} px`).toBeLessThanOrEqual(1);
	}
}

test('una caja abierta se repite al pulsarlo, y nunca por abrir su enlace ni por volver atrás', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'Se juega una caja entera');
	test.setTimeout(120_000);
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/1');
	await sinEscenas(page);
	const jugador = new Jugador(page, 1);
	await expect(page.getByRole('heading', { name: 'Pestillo 1 retirado' })).toBeVisible();
	await expect(page.getByText(/Para dorarlo, pule las \d+ llaves del distrito/)).toBeVisible();
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toHaveAttribute('href', '/distrito/2');
	await expect(page.getByText('abierta, 4 de 4 ruedas').first()).toBeVisible();
	await sinFallosDeAxe(page);
	await cabe(page, 320, 390, 1280);

	// El enlace lleva al resumen: quien lo abra en otra pestaña, o lo reciba, no empieza nada.
	const hucha = page.getByRole('link', { name: /^Repetir Hucha 1 de 4/ });
	await expect(hucha).toHaveAttribute('href', '/distrito/1/caja/mostrador/resumen');
	await page.goto('/distrito/1/caja/mostrador/resumen');
	await expect(page.getByText('Esta caja ya la habías abierto.')).toBeVisible();
	await expect(page.getByText('la cuarta parte del botín')).toBeVisible();
	await sinFallosDeAxe(page);
	await page.goto('/distrito/1');
	await expect(page.getByText('la estás repitiendo')).toHaveCount(0);

	// Al pulsarlo sí se empieza, y si se deja a medias, se sigue.
	await hucha.click();
	await page.waitForURL('**/caja/mostrador/rueda/**');
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await descansar(page);
	await page.goto('/distrito/1');
	await expect(page.getByText('abierta, la estás repitiendo')).toBeVisible();
	await page.getByRole('link', { name: /^Seguir repitiendo Hucha 1 de 4/ }).click();
	await abrirCaja(jugador, 'mostrador', 'bien');
	await expect(page.getByText('Caja repetida: 25 % del botín, sin prima.')).toBeVisible();

	// Y volver atrás no la empieza por tercera vez.
	await page.goBack();
	await page.waitForURL('**/distrito/1');
	await expect(page.getByRole('heading', { name: /^Tu avance/ })).toBeVisible();
	await expect(page.getByText('la estás repitiendo')).toHaveCount(0);
});

test('desde el resumen también se repite', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/1/caja/mostrador/resumen');
	await sinEscenas(page);
	await page.getByRole('button', { name: 'Repetir esta caja' }).click();
	await page.waitForURL('**/caja/mostrador/rueda/**');
	await expect(page.locator('#titulo-reto')).toBeVisible();
});

test('el resumen de la caja: el botín por partes, lo que costó y las ruedas para releerlas', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'Se juega una caja entera');
	test.setTimeout(120_000);
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { antesDe: `${BARRIO}/apartados` }), '/distrito/1');
	await sinEscenas(page);
	await expect(page.getByRole('heading', { name: 'Ahora toca la caja fuerte 2 de 4' })).toBeVisible();
	await page.getByRole('link', { name: 'Seguir en Barrio de los Casilleros' }).click();
	await abrirCaja(new Jugador(page, 1, 0), 'apartados', 'fallando');

	await expect(page.getByText(/Botín de la caja: \d+ monedas/)).toContainText(/de \d+ posibles/);
	const partes = page.getByRole('region', { name: 'Lo que te llevas' }).getByRole('listitem');
	await expect(partes.first()).toHaveText(/^Ruedas: \d+ de \d+$/);
	await expect(partes.filter({ hasText: /^Por tropiezos: −\d+$/ })).toHaveCount(1);
	await expect(page.getByText(/Volvieron: 5\./)).toBeVisible();
	await expect(page.getByText(/Lo que te costó:/)).toBeVisible();

	await page.getByText('Repasar las ruedas de esta caja').click();
	const releer = page.getByRole('button', { name: 'Releer la explicación de la rueda 2' });
	await releer.click();
	await expect(page.getByRole('heading', { name: 'Rueda 2, resuelta' })).toBeFocused();
	await expect(page.getByRole('heading', { name: 'Así se abría' })).toBeVisible();
	await expect(page.locator('section.resultado h3', { hasText: /^Por qué$/ }).locator('+ *')).toHaveText(/\S.{15,}/s);
	// Es para leer: nada de lo que sale se puede probar.
	await expect(page.getByRole('button', { name: 'Probar combinación' })).toHaveCount(0);
	await sinFallosDeAxe(page);
	await cabe(page, 320, 1280);
	await page.getByRole('button', { name: 'Cerrar la explicación', exact: true }).click();
	await expect(releer).toBeFocused();
	await expect(page.getByRole('heading', { name: 'Así se abría' })).toHaveCount(0);
});

test('al abrir la última caja, el resumen del distrito', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'Se juega una caja entera');
	test.setTimeout(120_000);
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { antesDe: 'J01' }), '/distrito/1');
	await sinEscenas(page);
	await page.getByRole('link', { name: 'Empezar la caja del distrito' }).click();
	await abrirCaja(new Jugador(page, 1, 0), 'J01', 'bien');

	await expect(page.getByRole('heading', { name: 'Pestillo 1 retirado' })).toBeVisible();
	await expect(page.getByText('1 de 15 pestillos retirados')).toBeVisible();
	await expect(page.getByText(/Llaves del distrito: .*talladas/)).toBeVisible();
	await expect(page.getByText('Se abre Mercado de Pesos y Medidas.')).toBeVisible();
	const fuera = page.getByRole('region', { name: 'Para practicar fuera del juego' });
	await expect(fuera.getByText('cargo run --example etapa01_hola')).toBeVisible();
	await expect(fuera.getByRole('link', { name: /01_variables/ })).toHaveAttribute('target', '_blank');
	await sinFallosDeAxe(page);
	await cabe(page, 320, 1280);
	// Antes de la parada siguiente salen las escenas que toquen; después, su plan.
	await page.getByRole('button', { name: 'Empezar Mercado de Pesos y Medidas' }).click();
	await expect(page.getByRole('heading', { name: 'El plan del Jefe' })).toBeVisible();
	await expect(page).toHaveURL(/\/distrito\/2\/plan$/);
});

test('una parada bloqueada dice cuál falta y lleva a la que toca', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/15');
	// La Conservera espera a dos: la Torre y La Maqueta.
	await expect(page.getByText(/^Se abre al terminar .+ y .+\.$/)).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Qué se aprende' })).toBeVisible();
	await expect(page.getByRole('heading', { name: /^Tu avance/ })).toHaveCount(0);
	await sinFallosDeAxe(page);
	await page.getByRole('link', { name: 'Ir a Mercado de Pesos y Medidas' }).click();
	await page.waitForURL('**/distrito/2');
});

test('desde la ficha se practica una llave sin alarma', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/1');
	await sinEscenas(page);
	const llaves = page.getByRole('region', { name: 'Llaves del distrito' });
	await expect(llaves.getByText(/^tallada, \d de 3 dientes/).first()).toBeVisible();
	const todas = llaves.getByRole('link', { name: 'Practicar sin alarma', exact: true });
	const deUna = llaves.getByRole('link', { name: /^Practicar sin alarma: / }).first();
	await expect(todas).toHaveAttribute('href', '/distrito/1/practica');
	await deUna.click();
	await page.waitForURL('**/practica/C01.*');
	// En el móvil empiezan plegadas: primero, lo que toca hacer.
	await page.setViewportSize({ width: 390, height: 844 });
	await page.goto('/distrito/1');
	await expect(llaves.getByText(/talladas/)).toBeVisible();
	await expect(todas).toBeVisible();
	await expect(deUna).toBeHidden();
	await llaves.getByText(/^Ver las \d+ llaves$/).click();
	await expect(deUna).toBeVisible();
});

const blindada = indice.cajas.find((c) => c.parada === 1 && c.clase === 'CajaBlindada');
test('la caja blindada va aparte: ni cuenta en el avance ni es lo que toca', async ({ page, browserName }) => {
	test.skip(!blindada, 'El contenido aún no trae ninguna');
	test.skip(browserName !== 'chromium', 'Se juega una caja entera');
	test.setTimeout(120_000);
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { antesDe: blindada!.id }), '/distrito/1');
	await sinEscenas(page);
	await expect(page.getByRole('heading', { name: 'Tu avance: 3 de 4 cajas' })).toBeVisible();
	await expect(page.getByText('Caja blindada: sin abrir')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Empezar la caja del distrito' })).toBeVisible();
	await sinFallosDeAxe(page);
	await page.getByRole('link', { name: 'Abrir la caja blindada' }).click();
	const nombre = blindada!.id.slice(blindada!.id.lastIndexOf('/') + 1);
	await abrirCaja(new Jugador(page, 1, 0), nombre, 'bien');
	await page.getByRole('button', { name: 'Ir a la caja del distrito' }).click();
	await page.waitForURL('**/caja/J01/rueda/**');
	await descansar(page);
	await page.goto('/distrito/1');
	await expect(page.getByText('Caja blindada: abierta')).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Tu avance: 3 de 4 cajas' })).toBeVisible();
});

test('a quien ya sabe programar se le propone la prueba de acceso', async ({ page }) => {
	await page.goto('/bienvenida');
	const consejo = page.getByText('8 ruedas sin pistas ni alarmas');
	await expect(consejo).toBeHidden();
	await page.getByRole('radio', { name: 'Sí', exact: true }).check();
	await expect(consejo).toBeVisible();
	// Solo lo propone: la dificultad sigue como estaba.
	await expect(page.getByRole('radio', { name: /^Oficial/ })).toBeChecked();
	await sinFallosDeAxe(page);
	await page.getByRole('radio', { name: 'Nunca' }).check();
	await expect(consejo).toBeHidden();
	await expect(page.getByText('Aprendiz te deja equivocarte sin coste')).toBeVisible();
});
