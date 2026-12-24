// El parte de la inspectora (P11) y «Ver cómo está hecho» (6.5.11): lo que sale al final de algunos resultados.
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, quieta, seExplica } from './recorrido.ts';

test('un pánico lo cuenta la inspectora, no el Escribano', async ({ page }) => {
	await page.goto('/dev/reto/R02.6');
	await new Jugador(page, 2).contestar(false);
	await seExplica(page);
	const parte = page.getByRole('region', { name: 'Parte de la inspectora' });
	await expect(parte.getByRole('heading')).toHaveText('Se detuvo al ejecutar, en la línea 4');
	await expect(parte).toContainText('Posición 3, y solo hay 3');
	await expect(parte).toContainText('El programa compiló.');
	await expect(parte.locator('[lang="en"]')).toHaveText(
		'index out of bounds: the len is 3 but the index is 3'
	);
	await expect(page.getByRole('region', { name: /^Ficha del Escribano/ })).toHaveCount(0);
	await expect(page.locator('li.panico')).toHaveCount(1);
	await quieta(page);
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	if (process.env.FOTO) await page.screenshot({ path: `${process.env.FOTO}/parte.png`, fullPage: true });
});

test('con «Ver cómo está hecho», el código que ha corregido la respuesta', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/ajustes/juego');
	await page.getByRole('switch', { name: 'Ver cómo está hecho' }).click();
	await page.goto('/dev/reto/R00.3');
	await new Jugador(page).contestar(false);
	await seExplica(page);
	await page.getByText('Ver cómo está hecho').click();
	const codigo = page.getByRole('region', { name: /^Código del juego: / }).first();
	await expect(codigo).toContainText('Cuerpo::');
	await expect(page.getByRole('link', { name: /^crates\/nucleo\/.+ en GitHub$/ }).first()).toHaveAttribute(
		'href',
		/^https:\/\/github\.com\/.+\/crates\/nucleo\/src\/.+\.rs#L\d+-L\d+$/
	);
	await quieta(page);
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	if (process.env.FOTO) await page.screenshot({ path: `${process.env.FOTO}/hecho.png`, fullPage: true });
});
