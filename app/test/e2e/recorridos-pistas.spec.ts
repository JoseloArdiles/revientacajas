// Las pistas de una rueda, de una en una (plan 7.6.4, E2E-04, y 4.6.6): no se llega a la Chuleta sin pasar por las dos
// de antes, y se pagan con lo que da la rueda, nunca con la bolsa ni con el monedero. Cuánto cuesta cada una según la
// dificultad se prueba en el núcleo.
import { expect, test } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, seExplica } from './recorrido.ts';

const PISTAS = [
	{ nombre: 'Estetoscopio', boton: 'Usar el estetoscopio' },
	{ nombre: 'Rayos X', boton: 'Usar los rayos X' },
	{ nombre: 'Chuleta', boton: 'Ver la chuleta' }
] as const;

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
	const escena = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(escena, () => escena.click(), { noWaitAfter: true });
});

/** Los números de una frase: «El Tuerto se queda 3 de las 10 monedas» son 3 y 10. */
const numeros = (frase: string) => (frase.match(/\d+/g) ?? []).map(Number);

test('las pistas van en orden y, con la bolsa vacía, las paga la rueda', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
	const jugador = new Jugador(page, 2);
	await expect(page.locator('#titulo-reto')).toBeVisible();
	const bolsa = page.getByTestId('bolsa');
	const monedero = page.getByTestId('monedas');
	await expect(bolsa).toHaveText('Bolsa 0');
	const alPrincipio = await monedero.innerText();

	const pedir = jugador.boton('Pedir pista al Tuerto');
	await pedir.click();
	const panel = page.getByRole('complementary', { name: 'Pistas' });
	const lista = panel.locator('ol > li');
	await expect(lista.getByRole('heading')).toHaveText(PISTAS.map((p) => p.nombre));
	const [valia = 0] = numeros(await panel.getByText(/^Esta rueda da \d+ monedas/).innerText());
	expect(valia).toBeGreaterThan(0);

	/** Lo que daría la rueda ahora mismo: cada pista se lleva una parte de lo que han dejado las de antes. */
	let queda = valia;
	for (const [i, { boton }] of PISTAS.entries()) {
		// Solo tiene botón la que toca. Las de después esperan, y dicen a qué.
		await expect(lista.getByRole('button', { name: /^(Usar|Ver) / })).toHaveText([boton]);
		await expect(lista.getByText('Disponible después de la anterior.')).toHaveCount(PISTAS.length - 1 - i);
		const [cuesta = 0, de] = numeros(await lista.nth(i).getByText(/^El Tuerto se queda/).innerText());
		expect(de, `lo que vale la rueda antes de la pista ${i + 1}`).toBe(queda);
		expect(cuesta).toBeGreaterThan(0);
		// Nunca se queda con todo: acertar siempre da algo.
		expect(cuesta).toBeLessThan(queda);

		await lista.getByRole('button', { name: boton }).click();
		await expect(lista.nth(i)).toContainText('Ya la has usado en esta rueda.');
		await expect(page.locator('.respuesta .pista')).toHaveCount(i + 1);
		await expect(bolsa).toHaveText('Bolsa 0');
		await expect(monedero).toHaveText(alPrincipio);
		queda -= cuesta;
	}
	await expect(lista.getByRole('button', { name: /^(Usar|Ver) / })).toHaveCount(0);
	await panel.getByRole('button', { name: 'Cerrar las pistas' }).click();
	await expect(pedir).toBeFocused();

	// Se cobran al acertar: la rueda da lo que quedaba, y se dice lo que se ha llevado él.
	await jugador.contestar(true);
	expect(await seExplica(page)).toBe('La rueda encaja');
	await expect(page.getByText(`El Tuerto se quedó ${valia - queda} de las ${valia}`)).toBeVisible();
	await expect(bolsa).toHaveText(`Bolsa ${queda}`);
	await expect(monedero).toHaveText(alPrincipio);

	// En la rueda siguiente se empieza otra vez por la primera, y lo que ya hay en la bolsa no se toca.
	await jugador.boton('Siguiente rueda').click();
	await expect(page.locator('.respuesta .pista')).toHaveCount(0);
	await pedir.click();
	await lista.getByRole('button', { name: PISTAS[0].boton }).click();
	await expect(lista.getByText('Ya la has usado en esta rueda.')).toHaveCount(1);
	await expect(lista.getByRole('button', { name: /^(Usar|Ver) / })).toHaveText([PISTAS[1].boton]);
	await expect(bolsa).toHaveText(`Bolsa ${queda}`);
	await expect(monedero).toHaveText(alPrincipio);
});
