// La portada provisional juega la caja de ejemplo del núcleo de principio a fin: que la interfaz y
// el núcleo se entienden (acciones, eventos y vista). El prólogo de verdad tendrá `prologo.spec.ts`.
import { expect, test, type Page } from '@playwright/test';

async function contestar(page: Page, respuesta: 'Compila' | 'No compila') {
	await page.getByRole('radio', { name: respuesta, exact: true }).check();
	await page.getByRole('button', { name: 'Probar combinación' }).click();
}

test('una caja entera: fallar, «No lo sé todavía», acertar, abrirla y empezar otra vez', async ({
	page
}) => {
	await page.goto('/');
	const contador = page.locator('.contador');
	const siguiente = page.getByRole('button', { name: 'Siguiente rueda' });
	const pases = page.getByRole('heading', { name: 'Dos pases de obra sobre el mismo plano' });
	const visitas = page.getByRole('heading', { name: 'Muchos pases de visita a la vez' });

	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 0 · pilotos: 0');
	await expect(pases).toBeVisible();
	await contestar(page, 'Compila');
	await expect(page.getByRole('status')).toContainText('Esta vez no');
	await expect(page.getByRole('status')).toContainText('La respuesta era: No compila.');
	await siguiente.click();

	// La rueda fallada espera: ahora toca la otra.
	await expect(contador).toHaveText('Rueda 2 de 2 · alineadas: 0 · pilotos: 1');
	await expect(visitas).toBeVisible();
	await page.getByRole('button', { name: 'No lo sé todavía' }).click();
	await expect(page.getByRole('status')).toContainText('Puede haber muchos pases de visita');
	await siguiente.click();

	// «No lo sé todavía» no enciende ningún piloto, y vuelve la primera.
	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 0 · pilotos: 1');
	await contestar(page, 'No compila');
	await expect(page.getByRole('status')).toContainText('¡Clac! Rueda alineada');
	await siguiente.click();
	await expect(contador).toHaveText('Rueda 2 de 2 · alineadas: 1 · pilotos: 1');
	await contestar(page, 'Compila');
	await siguiente.click();

	await expect(page.getByRole('heading', { name: 'Caja abierta' })).toBeVisible();
	await page.getByRole('button', { name: 'Empezar otra vez' }).click();
	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 0 · pilotos: 0');
});
