// El mercado del Tuerto (P34) y la trastienda (P35): se prueba, se compra, se pone, se devuelve, y lo que se lleva
// puesto se ve en el dial de las cajas.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/** Con las dos primeras paradas hechas hay de sobra para un esmalte. */
const conBotin = () => partidaEnLaParada(2, 'Rosa');
/** `#2340a8`, el del catálogo. */
const COBALTO = 'rgb(35, 64, 168)';
const PRECIO = 450;

const titulo = (page: Page, nombre: string) => page.getByRole('heading', { level: 1, name: nombre });
const boton = (page: Page, nombre: string | RegExp) => page.getByRole('button', { name: nombre });
const cosa = (page: Page, nombre: string | RegExp) => page.getByRole('radio', { name: nombre });
const aviso = (page: Page, texto: string) => page.getByRole('status').getByText(texto);

/** Las monedas que dice la barra. */
async function monedas(page: Page): Promise<number> {
	const texto = await page.getByTestId('monedas').innerText();
	return Number(texto.replace(/\D/g, ''));
}
/** La primera caja fuerte del Barrio, otra vez. Las escenas que queden por ver se saltan. */
async function entrarEnUnaCaja(page: Page) {
	await descansar(page);
	await page.goto('/distrito/1/caja/mostrador/rueda/1');
	const reto = page.locator('#titulo-reto');
	await expect(async () => {
		if (!(await reto.isVisible())) await boton(page, 'Saltar la escena').click({ timeout: 500 });
		await expect(reto).toBeVisible({ timeout: 500 });
	}).toPass({ timeout: 15_000 });
}
/** Resuelve las ruedas que no lo llevan, hasta una que se conteste con el dial. */
async function hastaUnDial(page: Page) {
	const jugador = new Jugador(page, 1);
	const dial = page.getByTestId('dial');
	const siguiente = boton(page, 'Siguiente rueda');
	while (!(await dial.isVisible())) {
		await jugador.contestar(true);
		await seExplica(page);
		await siguiente.click();
		await expect(siguiente).toBeHidden();
	}
}

const tener = (page: Page, cuantas: number) => expect.poll(() => monedas(page)).toBe(cuantas);

test('un esmalte: se prueba, se compra, se pone y se ve en el dial de una caja', async ({ page }) => {
	await page.emulateMedia({ colorScheme: 'dark' });
	await entrarCon(page, conBotin());
	await page.getByRole('link', { name: 'El mercado del Tuerto' }).click();
	await expect(titulo(page, 'El mercado del Tuerto')).toBeFocused();
	const antes = await monedas(page);

	// Elegir es probar: no se gasta nada.
	await cosa(page, /^Cobalto 450 monedas$/).check();
	await expect(page.getByRole('heading', { name: 'Cobalto' })).toBeVisible();
	await expect(page.getByRole('img', { name: /^Dial con el esmalte Cobalto, de noche$/ })).toBeVisible();
	await boton(page, 'Ver de día').click();
	await expect(page.getByRole('img', { name: /^Dial con el esmalte Cobalto, de día$/ })).toBeVisible();
	await expect(page.getByTestId('dial').locator('.anillo')).toHaveCSS('background-color', COBALTO);
	await tener(page, antes);

	// Se pregunta antes de cobrar, y se puede decir que no.
	const pregunta = page.getByRole('dialog', { name: '¿Comprar el esmalte Cobalto?' });
	await boton(page, 'Comprar el esmalte').click();
	await expect(pregunta).toContainText(`Cuesta ${PRECIO} monedas. Te quedarán`);
	await pregunta.getByRole('button', { name: 'Seguir mirando' }).click();
	await expect(pregunta).toBeHidden();
	await tener(page, antes);

	await boton(page, 'Comprar el esmalte').press('Enter');
	await pregunta.getByRole('button', { name: 'Comprar el esmalte' }).press('Enter');
	await expect(aviso(page, 'Esmalte Cobalto: es tuyo')).toBeVisible();
	await tener(page, antes - PRECIO);
	await expect(cosa(page, /^Cobalto .*Es tuyo$/)).toBeChecked();

	// El foco pasa a lo que se puede hacer ahora.
	await expect(boton(page, 'Ponerlo en el dial')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(cosa(page, /^Cobalto .*Puesto$/)).toBeChecked();
	await expect(boton(page, 'Quitarlo del dial')).toBeFocused();

	await entrarEnUnaCaja(page);
	await hastaUnDial(page);
	await expect(page.getByTestId('dial').locator('.anillo')).toHaveCSS('background-color', COBALTO);
	// Y en la puerta de la portada.
	await page.goto('/');
	await expect(page.locator('.puerta .anillo')).toHaveCSS('stroke', COBALTO);
});

test('lo recién comprado se devuelve por todo su precio, y al salir del mercado ya no', async ({ page }) => {
	await entrarCon(page, conBotin(), '/mercado?ver=panuelos');
	const antes = await monedas(page);
	const panuelo = cosa(page, /^Lunares/);
	await panuelo.check();
	await boton(page, 'Comprar el pañuelo').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Comprar el pañuelo' }).click();
	await boton(page, 'Ponérmelo').click();
	await tener(page, antes - 80);

	await boton(page, 'Devolver al Tuerto').click();
	await expect(aviso(page, 'Pañuelo Lunares: devuelto')).toBeVisible();
	await expect(page.getByText(`Recuperas 80 monedas. Tienes ${antes}.`)).toBeVisible();
	await tener(page, antes);
	await expect(boton(page, 'Comprar el pañuelo')).toBeFocused();
	await expect(panuelo).toHaveAccessibleName('Lunares 80 monedas');

	// Se compra otra vez y se juega algo: entonces ya es suyo del todo.
	await boton(page, 'Comprar el pañuelo').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Comprar el pañuelo' }).click();
	await expect(boton(page, 'Devolver al Tuerto')).toBeVisible();
	await entrarEnUnaCaja(page);
	await descansar(page);
	await page.goto('/mercado?ver=panuelos');
	await panuelo.check();
	await expect(boton(page, 'Ponérmelo')).toBeVisible();
	await expect(boton(page, 'Devolver al Tuerto')).toHaveCount(0);
});

test('lo que no llega y lo que se gana dicen por qué, sin botón de comprar', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/mercado');
	const tiene = await monedas(page);
	expect(tiene).toBeLessThan(650);
	await cosa(page, /^Ámbar de sodio 650 monedas/).check();
	await expect(page.getByText('«Aquí no se fía, colega.»')).toBeVisible();
	await expect(page.getByText(`Te faltan ${650 - tiene} monedas.`, { exact: false }).last()).toBeVisible();
	await expect(boton(page, /^Comprar el esmalte/)).toHaveCount(0);

	await cosa(page, /^Herrumbre noble Se gana$/).check();
	await expect(page.getByText('No se vende. Se gana con la insignia «Lija fina».')).toBeVisible();
	await page.getByRole('link', { name: 'Ver la insignia' }).click();
	await expect(page.getByRole('heading', { name: 'Lija fina' })).toBeVisible();
});

test('el silenciador: tres como mucho, y se pone en la cerradura', async ({ page }) => {
	// Sin preguntar: se apaga en Ajustes, Juego.
	await entrarCon(page, conBotin(), '/ajustes/juego');
	await page.getByRole('switch', { name: 'Confirmar las compras' }).click();
	await expect(page.getByText('Cambio guardado.')).toBeVisible();
	await page.goto('/mercado');
	const antes = await monedas(page);
	for (const lleva of [1, 2, 3]) {
		await boton(page, 'Comprar un silenciador por 30').click();
		await expect(page.locator('.mostrador')).toContainText(`Silenciadores en el bolsillo: ${lleva} de 3.`);
	}
	await expect(page.getByText('No caben más.')).toBeVisible();
	await expect(boton(page, 'Comprar un silenciador por 30')).toHaveCount(0);
	await tener(page, antes - 90);

	await entrarEnUnaCaja(page);
	await boton(page, 'Pedir pista al Tuerto').click();
	const pistas = page.getByRole('complementary', { name: 'Pistas' });
	await expect(pistas).toContainText('Silenciadores en el bolsillo: 3 de 3.');
	await pistas.getByRole('button', { name: 'Poner el silenciador' }).click();
	await expect(pistas.getByRole('heading', { name: 'Silenciador' })).toBeFocused();
	await expect(page.getByText('Silenciador puesto: si esta combinación falla')).toBeVisible();
	await expect(pistas.getByRole('button', { name: 'Poner el silenciador' })).toHaveCount(0);
});

test('la trastienda: los trofeos, y con las flechas se cambia lo que se lleva puesto', async ({ page }) => {
	await page.emulateMedia({ colorScheme: 'dark' });
	await entrarCon(page, conBotin(), '/');
	await page.getByRole('link', { name: /^La trastienda/ }).click();
	await expect(titulo(page, 'La trastienda')).toBeVisible();
	const trofeos = page.getByRole('region', { name: 'Trofeos' });
	// Hay un sitio por parada en servicio, así que el total crece con el contenido.
	await expect(trofeos).toContainText(/\b2 de \d+\./);
	const sitio = trofeos.getByRole('listitem');
	await expect(sitio.nth(0)).toHaveText(/Carné de la banda\s*Estación del Norte/);
	await expect(sitio.nth(1)).toHaveText(/Lacre de apartados\s*Barrio de los Casilleros/);
	await expect(sitio.nth(2)).toHaveText(
		/Un sitio libre\s*Termina «Mercado de Pesos y Medidas» para llenarlo\./
	);

	const aspecto = page.getByRole('region', { name: 'Mi aspecto' });
	await expect(aspecto.getByRole('radio', { name: 'Latón Puesto' })).toBeChecked();
	await aspecto.getByRole('radio', { name: 'Latón Puesto' }).focus();
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('ArrowRight');
	await expect(aspecto.getByRole('radio', { name: 'Azul telégrafo Puesto' })).toBeChecked();
	await expect(aspecto).toContainText('Llevas puesto: Azul telégrafo.');
	await expect(aspecto.getByRole('img')).toHaveAccessibleName('Tu silueta con el pañuelo Azul telégrafo, de noche');

	// El esmalte de lacre viene con el Barrio de los Casilleros.
	const dial = page.getByRole('region', { name: 'El dial' });
	await dial.getByRole('radio', { name: 'Lacre' }).check();
	await expect(dial).toContainText('Llevas puesto: Lacre.');

	// Se queda guardado.
	await descansar(page);
	await page.reload();
	await expect(dial.getByRole('radio', { name: 'Lacre Puesto' })).toBeChecked();
	await expect(aspecto.getByRole('radio', { name: 'Azul telégrafo Puesto' })).toBeChecked();

	// Al mercado se va y se vuelve por el mismo sitio.
	await page.getByRole('banner').getByRole('link', { name: 'El mercado del Tuerto' }).click();
	await page.getByRole('link', { name: 'Volver a la trastienda' }).click();
	await expect(titulo(page, 'La trastienda')).toBeFocused();
});

test('sin terminar el prólogo no hay mercado ni trastienda a la vista', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(0, 'Rosa'));
	await expect(page.getByRole('link', { name: 'Volver a la portada' })).toBeVisible();
	await expect(page.getByRole('link', { name: 'El mercado del Tuerto' })).toHaveCount(0);
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	await expect(page.getByRole('link', { name: /^La trastienda/ })).toHaveCount(0);
});

test('con contraste alto, el dial no lleva color y se avisa', async ({ page }) => {
	await entrarCon(page, conBotin(), '/ajustes/aspecto');
	await page.getByRole('radiogroup', { name: 'Contraste alto' }).getByRole('radio', { name: 'Sí' }).check();
	await page.goto('/trastienda');
	await expect(page.getByText('Con contraste alto, el dial usa su esmalte de alto contraste.')).toBeVisible();
	await expect(page.getByText('Con contraste alto, los pañuelos se ven lisos, de color latón.')).toBeVisible();
});

for (const colorScheme of ['dark', 'light'] as const) {
	for (const [width, height] of [
		[1280, 800],
		[390, 844]
	] as const) {
		test.describe(`${colorScheme === 'dark' ? 'de noche' : 'de día'}, a ${width} px`, () => {
			test.use({ colorScheme, viewport: { width, height } });

			test('axe sin violaciones y nada se sale', async ({ page, browserName }) => {
				test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
				test.setTimeout(60_000);
				const problemas: string[] = [];
				const mirar = async (donde: string) => {
					await quieta(page);
					const { violations } = await new AxeBuilder({ page }).analyze();
					for (const v of violations) {
						problemas.push(`${donde}: ${v.id} ${v.nodes.map((n) => n.target.join(' ')).slice(0, 3).join(', ')}`);
					}
					const sobra = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
					if (sobra > 0) problemas.push(`${donde}: se sale ${sobra} px`);
				};

				await entrarCon(page, conBotin(), '/mercado');
				await cosa(page, /^Granate/).check();
				await mirar('esmaltes');
				await boton(page, 'Comprar el esmalte').click();
				await mirar('la pregunta');
				await page.keyboard.press('Escape');
				await cosa(page, /^Pan de oro/).check();
				await mirar('algo que se gana');
				await page.getByRole('link', { name: 'Pañuelos' }).click();
				await expect(cosa(page, /^Lunares/)).toBeVisible();
				await mirar('pañuelos');
				await page.goto('/trastienda');
				await expect(cosa(page, 'Lacre')).toBeVisible();
				await mirar('trastienda');
				await page.goto('/');
				await expect(page.getByRole('link', { name: /^La trastienda/ })).toBeVisible();
				await mirar('portada');
				expect(problemas).toEqual([]);
			});
		});
	}
}
