// Las rondas (plan 4.6.5, 4.8.3 y 4.9.2): el golpe del día, el repaso y la mesa de trabajo. La partida llega con
// las dos primeras paradas hechas hace unos días, así que hay llaves con óxido.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta, seExplica, sinExcepciones } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	sinExcepciones(page);
});

const partida = () => partidaEnLaParada(2, 'Rosa', { haceDias: 5 });

/** Juega la ronda hasta que sale el botón con el que se acaba, y lo pulsa. Dice cuántas ruedas ha jugado. */
async function jugarHasta(jugador: Jugador, final: string, fallar = 0): Promise<number> {
	for (let i = 0; i < 25; i++) {
		await jugador.contestar(i >= fallar);
		await seExplica(jugador.page);
		if (await jugador.boton(final).isVisible()) {
			await jugador.boton(final).click();
			return i + 1;
		}
		await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();
	}
	throw new Error('La ronda no se acaba');
}

const titulo = (page: Page, nombre: string) => page.getByRole('heading', { level: 1, name: nombre });

test('el golpe del día: se abre desde la portada, se juega y hoy ya no hay otro', async ({ page }) => {
	test.setTimeout(90_000);
	await entrarCon(page, partida(), '/');
	const jugador = new Jugador(page, 0, 1);
	await page.getByRole('link', { name: /Empezar el golpe del día/ }).click();
	await expect(titulo(page, 'Golpe del día')).toBeVisible();
	await expect(page.getByText('En el golpe del día la bolsa nunca se cae.')).toBeVisible();
	await expect(page.locator('.origen')).toHaveText(/^(De la Estación|Del Barrio|Rareza del Escribano)/);
	await jugarHasta(jugador, 'Girar la manivela', 1);

	await expect(titulo(page, 'Golpe del día terminado')).toBeVisible();
	await expect(page.getByText(/^Sello \d+ de 40: .+\. Pegado en el álbum del Cuaderno\.$/)).toBeVisible();
	await expect(page.getByRole('link', { name: 'Ver el álbum de sellos' })).toHaveAttribute('href', '/cuaderno/sellos');
	await expect(page.getByText('Golpes del día: 1.')).toBeVisible();
	await descansar(page);
	// Al recargar no se puede repetir, pero el resumen sigue ahí.
	await page.reload();
	await expect(titulo(page, 'Golpe del día terminado')).toBeVisible();
	await page.getByRole('link', { name: 'Volver a la portada' }).click();
	await expect(page.getByText('Golpe del día: hecho.')).toBeVisible();
	await page.goto('/golpe-del-dia');
	await expect(titulo(page, 'Golpe del día terminado')).toBeVisible();
});

test('el repaso: enseña las llaves, sin alarmas ni manivela, y dice cuándo vuelven', async ({ page }) => {
	test.setTimeout(120_000);
	await entrarCon(page, partida(), '/repaso');
	const jugador = new Jugador(page, 0, 1);
	await expect(titulo(page, 'El trabajito de la noche')).toBeVisible();
	await expect(page.getByTestId('llaves')).toContainText('Llaves del repaso: 0 de');
	await expect(page.getByTestId('alarmas')).toHaveCount(0);
	await jugarHasta(jugador, 'Ver el resumen', 1);

	await expect(titulo(page, 'Trabajito terminado')).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Llaves que has trabajado' })).toBeVisible();
	await expect(page.getByText('Vuelve mañana, con otro código.').first()).toBeVisible();
	await expect(page.getByText(/^Noches trabajadas: \d+\.$/)).toBeVisible();
});

test('una prueba de acceso se sigue si se deja a medias; terminada, se vuelve a ver y hoy no se repite', async ({ page }) => {
	test.setTimeout(90_000);
	await entrarCon(page, partida(), '/distrito/2/prueba');
	const jugador = new Jugador(page, 0, 1, 2);
	await expect(titulo(page, 'Prueba de acceso')).toBeVisible();
	await jugador.contestar(false);
	await seExplica(page);
	await descansar(page);

	await page.reload();
	await expect(page.getByText(/^\s*Rueda 2 de 8\./)).toBeVisible();
	// Una respuesta que el juego no conoce no es un fallo: la rueda vuelve al final (K41), pero ya no cuenta a la primera.
	await jugarHasta(jugador, 'Ver el resumen', 7);
	const veredicto = page.getByText('Esta vez no. Sigues donde estabas');
	await expect(veredicto).toBeVisible();
	await descansar(page);

	await page.reload();
	await expect(veredicto).toBeVisible();
	await expect(page.getByText('Ahora no se puede empezar')).toHaveCount(0);
});

test('la mesa de trabajo: ruedas de una llave hasta que se deja', async ({ page }) => {
	await entrarCon(page, partida(), '/practica/C01.1');
	const jugador = new Jugador(page, 0, 1);
	await expect(titulo(page, 'La mesa de trabajo')).toBeVisible();
	await expect(page.getByText('Ruedas practicadas: 0.')).toBeVisible();
	for (let i = 1; i <= 2; i++) {
		await jugador.contestar(true);
		await seExplica(page);
		await expect(page.getByText(`Ruedas practicadas: ${i}.`)).toBeVisible();
		await jugador.boton('Siguiente rueda').click();
	}
	await jugador.boton('Dejar la mesa').click();
	await expect(titulo(page, 'Práctica terminada')).toBeVisible();
	await expect(page.getByText('Has practicado 2 ruedas de')).toBeVisible();
	// Y cómo ha quedado la llave. Una rueda puede tocar también otra, de paso.
	const trabajadas = page.getByRole('region', { name: 'Llaves que has trabajado' });
	await expect(trabajadas.getByRole('listitem').first()).toContainText(/tallada, \d de 3 dientes/);
	await page.getByRole('link', { name: 'Practicar una llave' }).click();
	await expect(page.getByRole('group', { name: '¿Qué llave quieres practicar?' })).toBeVisible();
});

test('la mesa con una parada entera: se elige desde la trastienda con el teclado y se deja desde la pausa', async ({ page }) => {
	test.slow();
	await entrarCon(page, partida(), '/trastienda');
	const jugador = new Jugador(page, 0, 1);
	await page.getByRole('link', { name: 'Practicar una llave' }).click();
	await expect(titulo(page, 'La mesa de trabajo')).toBeVisible();

	// Se abre la última parada con llaves, y ya hay una elegida.
	const llaves = page.getByRole('group', { name: '¿Qué llave quieres practicar?' });
	const juntas = llaves.getByRole('radio', { name: /^Todas las del Barrio de los Casilleros \d+ llaves, mezcladas$/ });
	await expect(juntas).toBeVisible();
	await expect(llaves.getByRole('radio', { checked: true })).toHaveCount(1);
	await expect(llaves.getByRole('radio', { name: /^Todas las de la Estación del Norte/ })).toBeHidden();
	// Con el tabulador se llega a la elegida; con las flechas, a las demás. Intro empieza.
	const [primera] = await llaves.getByRole('radio', { checked: true }).all();
	await primera!.focus();
	for (let i = 0; i < 12 && !(await juntas.isChecked()); i++) await page.keyboard.press('ArrowUp');
	await expect(juntas).toBeFocused();
	await expect(jugador.boton('Practicar estas llaves')).toBeVisible();
	await page.keyboard.press('Enter');
	await page.waitForURL('**/distrito/1/practica');

	await expect(page.getByText('Barrio de los Casilleros: todas las llaves')).toBeVisible();
	await expect(page.getByTestId('alarmas')).toHaveCount(0);
	await expect(page.getByTestId('bolsa')).toHaveCount(0);
	const monedas = await page.getByTestId('monedas').innerText();
	for (let i = 1; i <= 3; i++) {
		await jugador.contestar(true);
		await seExplica(page);
		await expect(page.getByText(`Ruedas practicadas: ${i}.`)).toBeVisible();
		await jugador.boton('Siguiente rueda').click();
	}
	await expect(page.getByTestId('monedas')).toHaveText(monedas);
	await jugador.boton('Pausa').click();
	await page.getByRole('dialog', { name: 'Pausa' }).getByRole('button', { name: 'Dejar la mesa' }).click();

	await expect(titulo(page, 'Práctica terminada')).toBeVisible();
	await expect(page.getByText('Has practicado 3 ruedas de las llaves del Barrio de los Casilleros. A la primera: 3.')).toBeVisible();
	// Tres ruedas seguidas son de tres llaves distintas, además de las que se tocan de paso.
	const trabajadas = page.getByRole('region', { name: 'Llaves que has trabajado' });
	await expect(trabajadas.getByRole('listitem').nth(2)).toBeVisible();
	await page.getByRole('link', { name: 'Volver a la trastienda' }).click();
	await expect(titulo(page, 'La trastienda')).toBeVisible();
});

test('sin ninguna llave tallada, la trastienda y la mesa dicen dónde se consigue la primera', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(0, 'Rosa'), '/trastienda');
	await expect(page.getByText('La primera llave se talla en la Estación del Norte.')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Ver las láminas' })).toBeVisible();
	await expect(page.getByRole('link', { name: 'Practicar una llave' })).toHaveCount(0);
	await page.goto('/practica');
	await expect(page.getByText('Todavía no hay llaves que practicar.')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Ir a la Estación del Norte' })).toHaveAttribute('href', '/distrito/0');
});

test('de una llave se vuelve a su lámina, con su manivela y su tabla', async ({ page }) => {
	await entrarCon(page, partida(), '/llavero?llave=C01.2');
	await page.getByRole('link', { name: 'Ver la lámina paso a paso' }).click();
	await page.waitForURL('**/cuaderno/laminas/G01-lo-que-dice-el-cartel');
	const lamina = page.getByRole('region', { name: /^Lámina: / });
	await expect(lamina).toBeVisible();
	await expect(lamina.getByRole('group', { name: 'Manivela: controles de la lámina' })).toBeVisible();
	await lamina.getByRole('button', { name: 'Ver como tabla' }).click();
	await expect(lamina.getByRole('table').first()).toBeVisible();
	// Desde su apunte del Cuaderno también se llega.
	await page.goto('/cuaderno/apuntes/C01.2');
	await expect(page.getByRole('link', { name: 'Ver la lámina paso a paso' })).toHaveAttribute(
		'href',
		'/cuaderno/laminas/G01-lo-que-dice-el-cartel'
	);
});

test('lo que aún no se puede empezar dice por qué', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/golpe-del-dia');
	await expect(page.getByText('El golpe del día se abre al terminar el Barrio')).toBeVisible();
	// Se cuenta en la pantalla: no es un error del programa, y la consola se queda limpia.
	const enLaConsola: string[] = [];
	// Irse con una descarga a medias la corta, y eso sí sale.
	await page.goto('about:blank');
	page.on('console', (m) => m.type() === 'error' && enLaConsola.push(m.text()));
	await page.goto('/practica/C09.1');
	await expect(page.getByText('Solo se practica con llaves talladas.')).toBeVisible();
	expect(enLaConsola).toEqual([]);
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	await expect(page.getByRole('link', { name: /golpe del día/ })).toHaveCount(0);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en las rondas', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const problemas: string[] = [];
			const mirar = async (pantalla: string) => {
				await quieta(page);
				const { violations } = await new AxeBuilder({ page })
					.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
					.analyze();
				for (const { id, help, nodes } of violations) {
					problemas.push(`${pantalla}: ${id}: ${help}: ${nodes.map((n) => n.target.join(' ')).join(', ')}`);
				}
			};
			await entrarCon(page, partida(), '/');
			await expect(page.getByRole('link', { name: /Empezar el golpe del día/ })).toBeVisible();
			await mirar('portada');
			await page.goto('/golpe-del-dia');
			await expect(page.locator('#titulo-reto')).toBeVisible();
			await mirar('golpe del día');
			await page.goto('/repaso');
			await expect(page.getByTestId('llaves')).toBeVisible();
			await mirar('repaso');
			await page.goto('/practica');
			await expect(page.getByRole('group', { name: '¿Qué llave quieres practicar?' })).toBeVisible();
			await mirar('qué se practica');
			await page.goto('/practica/C01.1');
			await page.getByRole('button', { name: 'Dejar la mesa' }).click();
			await expect(titulo(page, 'Práctica terminada')).toBeVisible();
			await mirar('resumen de la práctica');
			expect(problemas).toEqual([]);
		});
	});
}
