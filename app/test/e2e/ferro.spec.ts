// Ferro señala cada cosa la primera vez (CMP-27; plan 4.3.1).
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta } from './recorrido.ts';

const ferro = (page: Page) => page.getByRole('button', { name: 'Tocar a Ferro' });
const entendido = (page: Page) => page.getByRole('button', { name: 'Entendido' });
const entrar = (page: Page, ruta?: string) => entrarCon(page, partidaEnLaParada(1, 'Rosa'), ruta, true);
const aqui = (page: Page) => page.locator('a[aria-current="location"]');

test('señala dónde se está sin taparlo ni llevarse el foco, y no vuelve a decirlo', async ({ page }) => {
	await entrar(page);
	await expect(page.getByText('Esta es tu próxima parada')).toBeVisible();
	await quieta(page);
	expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('BODY');
	const parada = (await aqui(page).boundingBox())!;
	const el = (await ferro(page).boundingBox())!;
	const alLado = el.x >= parada.x + parada.width;
	const debajo = el.y >= parada.y + parada.height;
	const encima = el.y + el.height <= parada.y;
	expect(alLado || debajo || encima).toBe(true);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);

	await entendido(page).click();
	await expect(ferro(page)).toHaveCount(0);
	await descansar(page);
	await page.reload();
	await expect(aqui(page)).toBeVisible();
	await page.waitForTimeout(500);
	await expect(ferro(page)).toHaveCount(0);

	// Lo siguiente, en otra pantalla.
	await page.goto('/cuaderno/glosario');
	await expect(page.getByText('Lo que aprendes se apunta solo')).toBeVisible();
	// Usar lo que señala también vale.
	await page.getByRole('searchbox').press('m');
	await expect(ferro(page)).toHaveCount(0);
});

test('con el teclado, al cerrarlo el foco vuelve a donde estaba', async ({ page }) => {
	await entrar(page, '/cuaderno/glosario');
	await expect(entendido(page)).toBeVisible();
	const enlace = page.getByRole('link').first();
	await enlace.focus();
	await entendido(page).focus();
	await page.keyboard.press('Enter');
	await expect(ferro(page)).toHaveCount(0);
	await expect(enlace).toBeFocused();
});

test('en el móvil cabe, y señala también si no anda', async ({ page }) => {
	await page.setViewportSize({ width: 360, height: 740 });
	await entrar(page);
	// Solo señala lo que se ve: en una pantalla baja, la parada puede quedar más abajo.
	await aqui(page).scrollIntoViewIfNeeded();
	await expect(ferro(page)).toBeVisible();
	expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);

	await page.goto('/ajustes/movimiento');
	await page.getByRole('switch', { name: 'Ferro camina' }).click();
	await page.goto('/plano');
	await aqui(page).scrollIntoViewIfNeeded();
	await expect(entendido(page)).toBeVisible();
	await expect(ferro(page)).toHaveCount(0);
	await expect(aqui(page)).toHaveAttribute('data-senalado', '');
	await entendido(page).click();
	await expect(aqui(page)).not.toHaveAttribute('data-senalado', '');
});

test('apagarlos y encenderlos los trae otra vez', async ({ page }) => {
	await entrar(page);
	await entendido(page).click();
	await page.goto('/ajustes/juego');
	const consejos = page.getByRole('switch', { name: 'Consejos de Ferro' });
	await consejos.click();
	await page.goto('/cuaderno/glosario');
	await expect(page.getByRole('searchbox')).toBeVisible();
	await page.waitForTimeout(500);
	await expect(entendido(page)).toHaveCount(0);

	await page.goto('/ajustes/juego');
	await consejos.click();
	await expect(consejos).toBeChecked();
	await page.goto('/plano');
	await expect(entendido(page)).toBeVisible();
});

test('tocarle cinco veces seguidas tiene premio, aunque la lista de insignias tarde en llegar', async ({ page }) => {
	// La lista se descarga aparte: en un móvil lento, se puede ganar una antes de tenerla.
	await page.route('**/contenido/coleccion.*.json', async (ruta) => {
		await new Promise((ya) => setTimeout(ya, 2500));
		await ruta.continue().catch(() => undefined);
	});
	await entrar(page);
	for (let i = 0; i < 5; i++) await ferro(page).click();
	await expect(page.getByRole('status').filter({ hasText: 'Clic-clic' })).toBeVisible();
});
