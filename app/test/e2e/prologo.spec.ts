// El prólogo entero, jugado como lo jugaría una persona (plan 7.4.3, criterios 2, 5, 6 y 7 de H1a; recorridos
// E2E-02, 03 y 05 de 7.6.4). Las respuestas no están aquí: se las pregunta `Jugador` al núcleo.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador } from './jugador.ts';

/** Cómo se juega: todo bien, o fallando la primera vez que sale cada reto. */
type Como = 'bien' | 'fallando';

const PAGINAS_DEL_PLAN = 9;

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/**
 * Jugando seguido se guarda cada medio segundo (ver `guardado.ts`), y las pruebas van más deprisa que nadie:
 * antes de salir de la página hay que darle ese tiempo.
 */
const descansar = (page: Page) => page.waitForTimeout(700);

/** De la portada al principio de la primera escena. */
async function empezar(page: Page, alias = 'Rosa') {
	await page.goto('/');
	await page.getByRole('link', { name: 'Empezar el golpe' }).click();
	await page.getByLabel('¿Cómo te llaman').fill(alias);
	await page.getByRole('button', { name: 'Subir al tren' }).click();
	await expect(page.getByRole('dialog', { name: 'Llegas tarde' })).toBeVisible();
}

/** De la portada a la taquilla, sin leer la escena ni el plan. */
async function irALaTaquilla(page: Page) {
	await empezar(page);
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await page.getByRole('link', { name: 'Saltar el plan' }).click();
	await expect(page.getByRole('spinbutton').first()).toBeVisible();
}

/** Tras cada respuesta sale el resultado con su explicación. Falle o acierte: de eso depende que se aprenda. */
async function seExplica(page: Page): Promise<string> {
	const porque = page.getByRole('heading', { name: 'Dígame por qué' });
	const titulo = page.locator('#titulo-resultado');
	await expect(porque.or(titulo)).toBeVisible();
	if (await porque.isVisible()) await page.locator('.razones button').first().click();
	await expect(titulo).toBeVisible();
	const explicacion = page.locator('section.resultado h3', { hasText: /^Por qué$/ }).locator('+ *');
	await expect(explicacion).toHaveText(/\S.{15,}/s);
	return (await titulo.innerText()).trim();
}

/** Lee el plan del Jefe entero, con sus preguntas. */
async function leerElPlan(jugador: Jugador, como: Como) {
	const { page } = jugador;
	let preguntas = 0;
	for (let pagina = 1; pagina <= PAGINAS_DEL_PLAN; pagina++) {
		await expect(page.getByText(`Página ${pagina} de ${PAGINAS_DEL_PLAN}`)).toBeVisible();
		if (await page.locator('#titulo-reto').isVisible()) {
			await jugador.contestar(como === 'bien');
			await seExplica(page);
			preguntas++;
		}
		if (pagina < PAGINAS_DEL_PLAN) await page.getByRole('button', { name: 'Siguiente' }).click();
	}
	expect(preguntas).toBe(4);
	await page.getByRole('link', { name: 'Empezar la primera caja' }).click();
}

/** Juega una caja de ruedas hasta su resumen. Devuelve los retos que han salido. */
async function abrirCaja(jugador: Jugador, caja: string, como: Como): Promise<Set<string>> {
	const { page } = jugador;
	await page.waitForURL(`**/caja/${caja}/rueda/**`);
	const vistos = new Set<string>();
	const manivela = jugador.boton('Girar la manivela');
	for (let i = 0; i < 20; i++) {
		const titulo = await page.locator('#titulo-reto').innerText();
		const bien = como === 'bien' || vistos.has(titulo);
		await jugador.contestar(bien);
		vistos.add(titulo);
		const resultado = await seExplica(page);
		if (bien) expect(resultado).toMatch(/^La rueda encaja/);
		else expect(resultado).not.toMatch(/^La rueda encaja/);
		if (await manivela.isVisible()) break;
		await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();
	}
	await manivela.click();
	await page.waitForURL(`**/caja/${caja}/resumen`);
	await expect(page.getByRole('heading', { level: 1, name: 'Caja abierta' })).toBeVisible();
	return vistos;
}

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada reto una vez';
	test(`el prólogo de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores basta con la primera caja');
		test.setTimeout(120_000);
		const jugador = new Jugador(page);

		await empezar(page);
		await jugador.verEscena('Llegas tarde');
		await leerElPlan(jugador, como);

		await jugador.abrirTaquilla();
		await page.waitForURL('**/caja/taquilla/resumen');
		// Solo la primera: las que piden todas las llaves no se cumplen por faltar distritos.
		await expect(page.getByText('Insignia nueva:')).toHaveCount(1);
		await expect(page.getByText('Insignia nueva: Primer clac')).toBeVisible();
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Primer clac');

		const retos = await abrirCaja(jugador, 'cantina', como);
		await jugador.boton('Siguiente caja').click();
		await jugador.verEscena('Una luz en el andén');
		for (const reto of await abrirCaja(jugador, 'revisor', como)) retos.add(reto);
		await jugador.boton('Ir a la caja del distrito').click();
		for (const reto of await abrirCaja(jugador, 'J00', como)) retos.add(reto);
		// Cuatro ruedas en cada hucha y tres en la del distrito. Al fallar, vuelven con otro código.
		if (como === 'bien') expect(retos.size).toBe(11);
		else expect(retos.size).toBeGreaterThan(11);

		await expect(page.getByText('Estación del Norte, terminada.')).toBeVisible();
		await jugador.boton('Volver al plano').click();
		await jugador.verEscena('El carné de la banda');
		await page.waitForURL('**/plano');
		await expect(page.getByRole('link', { name: 'Estación del Norte' })).toContainText(
			'Terminada: 4 de 4 cajas'
		);
	});
}

test('la taquilla se abre solo con el teclado, y no deja probar a medias', async ({ page }) => {
	const jugador = new Jugador(page);
	await irALaTaquilla(page);
	const ruedas = page.getByRole('spinbutton');
	await ruedas.first().focus();

	await page.keyboard.press('ArrowUp');
	await expect(ruedas.first()).toHaveAttribute('aria-valuetext', '0');
	await page.keyboard.press('ArrowDown');
	await expect(ruedas.first()).toHaveAttribute('aria-valuetext', '9');
	await page.keyboard.press('Enter');
	await expect(page.locator('.aviso')).toHaveText('Falta la cifra de la rueda 2.');
	await expect(ruedas.nth(1)).toBeFocused();
	// Dos cifras iguales no son una combinación: no gasta ningún intento.
	await page.keyboard.type('99');
	await page.keyboard.press('Enter');
	await expect(page.locator('.aviso')).toHaveText(/\S/);
	await expect(page.getByText('Quedan 6 intentos.')).toBeVisible();

	expect(await jugador.abrirTaquilla()).toBeLessThanOrEqual(6);
	await page.waitForURL('**/caja/taquilla/resumen');
	await expect(page.getByText('Ya tienes 80 monedas')).toBeVisible();
});

test('recargar en cualquier punto conserva la partida', async ({ page }) => {
	const jugador = new Jugador(page);
	await irALaTaquilla(page);
	await page.getByRole('spinbutton').first().focus();
	await page.keyboard.type('012');
	await page.keyboard.press('Enter');
	// Dentro de `main`: el aviso para el lector de pantalla dice lo mismo.
	await expect(page.locator('main').getByText(/Quedan 5 intentos|Ahí la tienes/)).toBeVisible();
	await descansar(page);
	await page.reload();
	// Con el intento de antes apuntado. Una de cada 720 veces era la buena, y ya está abierta.
	const intentos = page.locator('main ol li');
	await expect(intentos.or(page.getByText('Ya tienes 80 monedas')).first()).toBeVisible();
	if (await intentos.first().isVisible()) {
		await expect(intentos).toHaveCount(1);
		await jugador.abrirTaquilla();
	}
	await page.waitForURL('**/caja/taquilla/resumen');

	await descansar(page);
	await page.reload();
	await expect(page.getByText('Ya tienes 80 monedas')).toBeVisible();
	await jugador.boton('Siguiente caja').click();
	await jugador.boton('Saltar la escena').click();
	await jugador.contestar(true);
	await seExplica(page);
	await jugador.boton('Siguiente rueda').click();
	await expect(page.getByText('Ruedas alineadas: 1 de 4')).toBeVisible();
	const titulo = await page.locator('#titulo-reto').innerText();

	await descansar(page);
	await page.reload();
	await expect(page.locator('#titulo-reto')).toHaveText(titulo);
	await expect(page.getByText('Ruedas alineadas: 1 de 4')).toBeVisible();
	// Y desde la portada se vuelve al mismo sitio.
	await page.goto('/');
	await page.getByRole('link', { name: 'Seguir el golpe' }).click();
	await expect(page.locator('#titulo-reto')).toHaveText(titulo);
});

test('una hucha con los atajos: elegir, pedir pistas, «No lo sé todavía», y salir a medias', async ({
	page
}) => {
	const jugador = new Jugador(page);
	await irALaTaquilla(page);
	await jugador.abrirTaquilla();
	await jugador.boton('Siguiente caja').click();
	await jugador.boton('Saltar la escena').click();
	const titulo = page.locator('#titulo-reto');
	await expect(titulo).toBeVisible();

	// Probar sin elegir no cuesta nada: dice qué falta.
	await page.keyboard.press('Enter');
	await expect(page.getByText(/antes de probar\./)).toBeVisible();
	await expect(page.getByText('Alarmas: 0 de 3')).toBeVisible();
	await page.keyboard.press('2');
	await expect(page.getByRole('radio').nth(1)).toBeChecked();

	// Salir con algo elegido se pregunta una vez, y quedarse no lo pierde.
	await page.goBack();
	const salir = page.getByRole('dialog', { name: '¿Salir sin probar tu combinación?' });
	await expect(salir).toBeVisible();
	await salir.getByRole('button', { name: 'Seguir en la caja' }).click();
	await expect(page.getByRole('radio').nth(1)).toBeChecked();

	await page.keyboard.press('p');
	await expect(page.getByRole('heading', { name: 'Pistas' })).toBeFocused();
	await page.getByRole('button', { name: 'Usar el estetoscopio' }).click();
	await jugador.boton('Cerrar las pistas').click();
	await expect(jugador.boton('Pedir pista al Jefe')).toBeFocused();

	const cual = await titulo.innerText();
	await page.keyboard.press('n');
	expect(await seExplica(page)).toBe('Vamos a mirarlo');
	// Decir que no se sabe no enciende ninguna alarma, y la rueda vuelve después.
	await expect(page.getByText('Alarmas: 0 de 3')).toBeVisible();
	await jugador.boton('Siguiente rueda').click();
	await expect(titulo).not.toHaveText(cual);

	await page.keyboard.press('Escape');
	const pausa = page.getByRole('dialog', { name: 'Pausa' });
	await pausa.getByRole('button', { name: 'Volver al plano' }).click();
	await page.waitForURL('**/plano');
	await page.getByRole('link', { name: 'Seguir el golpe' }).click();
	await expect(page.getByText('La hucha de la cantina. Rueda 2 de 4')).toBeVisible();
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en las pantallas del prólogo', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(120_000);
			const jugador = new Jugador(page);
			const problemas: string[] = [];
			const mirar = async (pantalla: string) => {
				const { violations } = await new AxeBuilder({ page })
					.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
					.analyze();
				for (const { id, help, nodes } of violations) {
					problemas.push(`${pantalla}: ${id}: ${help}: ${nodes.map((n) => n.target.join(' ')).join(', ')}`);
				}
			};

			await empezar(page);
			await mirar('escena');
			await jugador.boton('Siguiente').click();
			await jugador.boton('Siguiente').click();
			await expect(page.getByRole('radio').first()).toBeVisible();
			await mirar('escena con elección');
			await jugador.boton('Saltar la escena').click();
			await descansar(page);
			for (const pagina of [2, 4, 5, 9]) {
				await page.goto(`/distrito/0/plan?pagina=${pagina}`);
				await expect(page.getByText(`Página ${pagina} de`)).toBeVisible();
				if (pagina === 2) await expect(page.locator('.lamina')).toBeVisible();
				await mirar(`plan, página ${pagina}`);
			}
			await page.getByRole('link', { name: 'Empezar la primera caja' }).click();
			await expect(page.getByRole('spinbutton').first()).toBeVisible();
			await mirar('taquilla');
			await jugador.abrirTaquilla();
			await page.waitForURL('**/resumen');
			await mirar('resumen de la taquilla');
			await jugador.boton('Siguiente caja').click();
			await jugador.boton('Saltar la escena').click();
			await descansar(page);

			// Los tipos de reto del prólogo, antes y después de contestar.
			for (const reto of ['R00.1', 'R00.3', 'R00.6', 'R00.7', 'R00.12', 'R00.18', 'R00.19']) {
				await page.goto(`/dev/reto/${reto}`);
				await expect(page.locator('#titulo-reto')).toBeVisible();
				await mirar(reto);
				await jugador.contestar(false);
				await seExplica(page);
				await mirar(`${reto}, resultado`);
			}
			for (const [ruta, pantalla] of [
				['/distrito/0', 'ficha del distrito'],
				['/plano', 'plano'],
				['/', 'portada']
			] as const) {
				await page.goto(ruta);
				await expect(page.getByRole('link', { name: /Seguir|Volver/ }).first()).toBeVisible();
				await mirar(pantalla);
			}
			await page.goto('/distrito/0/caja/cantina/rueda/1');
			await jugador.boton('Pausa').click();
			await expect(page.getByRole('dialog', { name: 'Pausa' })).toBeVisible();
			await mirar('pausa');
			expect(problemas).toEqual([]);
		});
	});
}
