// La portada provisional juega la caja de ejemplo del núcleo de principio a fin: que la interfaz y
// el núcleo se entienden (acciones, eventos y vista). El prólogo de verdad tendrá `prologo.spec.ts`.
import { expect, test, type Page } from '@playwright/test';

/** Los dos pasos de «¿Compila?»: el lado y, después, qué imprime o por qué no compila. */
async function contestar(page: Page, lado: 'Compila' | 'No compila', segundo: string | RegExp) {
	const probar = page.getByRole('button', { name: 'Probar combinación' });
	await page.getByRole('radio', { name: lado, exact: true }).check();
	await expect(probar).toBeDisabled();
	await page.getByRole('radio', { name: segundo }).check();
	await probar.click();
}

test('una caja entera: fallar, «No lo sé todavía», casi, acertar, abrirla y empezar otra vez', async ({
	page
}) => {
	await page.goto('/');
	const contador = page.locator('.contador');
	const veredicto = page.getByRole('status');
	const siguiente = page.getByRole('button', { name: 'Siguiente rueda' });
	const pases = page.getByRole('heading', { name: 'Dos pases de obra sobre el mismo plano' });
	const visitas = page.getByRole('heading', { name: 'Muchos pases de visita a la vez' });

	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 0 · pilotos: 0');
	await expect(pases).toBeVisible();
	await contestar(page, 'Compila', 'planta baja, torre norte, torre sur');
	await expect(veredicto).toContainText('Esta vez no');
	await expect(veredicto).toContainText('Sería así si `pase_a` hubiera terminado antes');
	await expect(veredicto).toContainText('La respuesta era: No compila.');
	await expect(veredicto).toContainText('Hay dos pases de obra (`&mut`) a la vez');
	await siguiente.click();

	// La rueda fallada espera: ahora toca la otra.
	await expect(contador).toHaveText('Rueda 2 de 2 · alineadas: 0 · pilotos: 1');
	await expect(visitas).toBeVisible();
	await page.getByRole('button', { name: 'No lo sé todavía' }).click();
	await expect(veredicto).toContainText('Vamos a mirarlo');
	await expect(veredicto).toContainText('Puede haber muchos pases de visita');
	await siguiente.click();

	// «No lo sé todavía» no enciende ningún piloto, y vuelve la primera. Acertar solo el lado es un
	// «casi»: tampoco lo enciende, pero la rueda sigue sin alinear.
	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 0 · pilotos: 1');
	await contestar(page, 'No compila', '`plano` tendría que dejar de ser `mut`');
	await expect(veredicto).toContainText('Casi');
	await expect(veredicto).toContainText('Has visto que no compila, pero el motivo es otro.');
	await siguiente.click();

	await expect(contador).toHaveText('Rueda 2 de 2 · alineadas: 0 · pilotos: 1');
	await contestar(page, 'Compila', /^planta baja y planta baja\s+planta baja, zona este$/);
	await expect(veredicto).toContainText('¡Clac! Rueda alineada');
	await siguiente.click();
	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 1 · pilotos: 1');
	// Cambiar de lado borra lo elegido en el segundo paso.
	await page.getByRole('radio', { name: 'Compila', exact: true }).check();
	await page.getByRole('radio', { name: 'planta baja', exact: true }).check();
	await contestar(page, 'No compila', 'Hay dos pases de obra');
	await siguiente.click();

	await expect(page.getByRole('heading', { name: 'Caja abierta' })).toBeVisible();
	await page.getByRole('button', { name: 'Empezar otra vez' }).click();
	await expect(contador).toHaveText('Rueda 1 de 2 · alineadas: 0 · pilotos: 0');
});
