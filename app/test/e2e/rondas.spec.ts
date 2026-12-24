// Las rondas (plan 4.6.5, 4.8.3 y 4.9.2): el golpe del día, el repaso y la mesa de trabajo. La partida llega con
// las dos primeras paradas hechas hace unos días, así que hay llaves con óxido.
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
	await expect(page.locator('.origen')).toHaveText(/^(De la Estación|Del Barrio)/);
	await jugarHasta(jugador, 'Girar la manivela', 1);

	await expect(titulo(page, 'Golpe del día terminado')).toBeVisible();
	await expect(page.getByText(/^Sello \d+ de 40, pegado en tu álbum\.$/)).toBeVisible();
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
});

test('lo que aún no se puede empezar dice por qué', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/golpe-del-dia');
	await expect(page.getByText('El golpe del día se abre al terminar el Barrio')).toBeVisible();
	await page.goto('/practica/C09.1');
	await expect(page.getByText('Solo se practica con llaves talladas.')).toBeVisible();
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
			await page.goto('/practica/C01.1');
			await page.getByRole('button', { name: 'Dejar la mesa' }).click();
			await expect(titulo(page, 'Práctica terminada')).toBeVisible();
			await mirar('resumen de la práctica');
			expect(problemas).toEqual([]);
		});
	});
}
