// Pruebas de la lámina (`/dev/lamina`, spike S3) en Chromium, Firefox y WebKit.
//
// Comprueban lo que se puede comprobar sin un lector de pantalla de verdad:
// - la narración de cada paso llega a la región `aria-live` (la que lee NVDA), con el texto del
//   guion, y el árbol de accesibilidad tiene el dibujo como imagen con su descripción;
// - la línea actual del código lleva `aria-current="step"` y, en el paso del error, se iluminan las
//   líneas relacionadas de rustc;
// - la animación es por diferencias: la misma llave (el mismo `id`) se desliza de un casillero a
//   otro con una transición de CSS;
// - con `prefers-reduced-motion: reduce` no hay ninguna animación y el halo sigue ahí (K60).
//
// Lo que NVDA dice de verdad se prueba a mano: docs/plan/spikes/s3-prueba-nvda.md.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

/** Las narraciones del guion, leídas del propio TOML: la prueba no copia los textos a mano. */
function narraciones(id: string): string[] {
	const ruta = new URL(`../../../crates/memoria/guiones/${id}.toml`, import.meta.url);
	const texto = readFileSync(ruta, 'utf8');
	return [...texto.matchAll(/^narracion = "(.*)"$/gm)].map((m) => (m[1] ?? '').replaceAll('`', ''));
}

/** Solo las letras de un texto o de un árbol de accesibilidad de Playwright. */
function letras(texto: string): string {
	return texto.replaceAll(/- (paragraph|text|code):/g, '').replaceAll(/[\s"]/g, '');
}

const narracion = (page: Page) => page.locator('[data-narracion]');
const adelante = (page: Page) => page.getByRole('button', { name: 'Paso adelante' });

async function abrir(page: Page, guion: string) {
	await page.goto(`/dev/lamina?guion=${guion}`);
	await expect(page.getByRole('heading', { level: 2 })).toContainText('Lámina:');
}

test('NVDA: la región aria-live dice la narración de cada paso', async ({ page }) => {
	const textos = narraciones('G05-mover-string');
	expect(textos).toHaveLength(5);
	await abrir(page, 'G05-mover-string');

	const region = narracion(page);
	await expect(region).toHaveAttribute('aria-live', 'polite');
	await expect(region).toHaveAttribute('aria-atomic', 'true');

	for (const [i, texto] of textos.entries()) {
		if (i > 0) await adelante(page).click();
		const n = i + 1;
		// Lo que leería el lector de pantalla: el texto accesible de la región.
		await expect(region).toHaveText(new RegExp(`^Paso ${n} de 5\\.\\s+Línea ${n}:`));
		await expect(region).toContainText(texto);
		// El mismo texto en el árbol de accesibilidad (lo que recibe NVDA). El árbol parte la frase
		// en trozos (`text`, `code`): se comparan las letras sin los espacios ni los nombres de rol.
		const arbol = await region.ariaSnapshot();
		expect(arbol).toContain('paragraph');
		expect(letras(arbol)).toContain(letras(`Paso ${n} de 5. Línea ${n}: ${texto}`));
	}
});

test('el dibujo es una imagen con título y descripción exacta', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	await adelante(page).click();
	const dibujo = page.getByRole('img', { name: /Lámina: Mover un String\. Paso 3, línea 3/ });
	await expect(dibujo).toBeVisible();
	await expect(dibujo).toHaveAccessibleName(/La llave de la taquilla 08 pasa de botin a maleta/);
});

test('la línea actual lleva aria-current y el error ilumina las líneas de rustc', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	const actual = page.locator('li[aria-current="step"]');
	await expect(actual).toHaveAttribute('data-linea', '1');
	await page.getByRole('button', { name: 'Hasta el final' }).click();
	await expect(actual).toHaveAttribute('data-linea', '5');
	// E0382: relacionadas 2 y 3, como dice rustc 1.100.
	const relacionadas = page.locator('li.relacionada');
	await expect(relacionadas).toHaveCount(2);
	await expect(relacionadas.nth(0)).toHaveAttribute('data-linea', '2');
	await expect(relacionadas.nth(1)).toHaveAttribute('data-linea', '3');
	await expect(page.getByRole('note', { name: 'Ficha del Escribano' })).toContainText('E0382');
	await expect(page.locator('svg.escenario .culpable')).toHaveCount(1);
});

test('E0499: el segundo pase de obra choca y lo de después se ve en gris', async ({ page }) => {
	await abrir(page, 'G06-dos-pases-de-obra');
	for (let i = 0; i < 3; i++) await adelante(page).click();
	await expect(narracion(page)).toContainText('Artículo E0499');
	await expect(page.locator('li.relacionada')).toHaveCount(2);
	await expect(page.locator('svg.escenario .pase.obra')).toHaveCount(2);
	await adelante(page).click();
	await expect(page.locator('svg.escenario')).toHaveClass(/gris/);
	await expect(page.getByText('Lo que vendría después', { exact: true })).toBeVisible();
});

test('teclado: flechas, Inicio y Fin', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).focus();
	await page.keyboard.press('ArrowRight');
	await expect(narracion(page)).toContainText('Paso 2 de 5');
	await page.keyboard.press('End');
	await expect(narracion(page)).toContainText('Paso 5 de 5');
	await page.keyboard.press('ArrowLeft');
	await expect(narracion(page)).toContainText('Paso 4 de 5');
	await page.keyboard.press('Home');
	await expect(narracion(page)).toContainText('Paso 1 de 5');
	// En el primer paso, «Paso atrás» no hace nada pero lo explica.
	await page.getByRole('button', { name: 'Paso atrás' }).click({ force: true });
	await expect(page.getByRole('status')).toHaveText('Ya estás en el primer paso.');
});

test('animación por diferencias: la misma llave se desliza a otro casillero', async ({
	page
}) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	const llave = page.locator('svg.escenario g.nodo.llave');
	await expect(llave).toHaveCount(1);
	const id = await llave.getAttribute('data-id');
	const antes = await llave.getAttribute('style');
	await page.waitForTimeout(400);

	await adelante(page).click();
	// Justo después del clic, la transición de `transform` está en marcha sobre la MISMA pieza.
	const transiciones = await page.evaluate((id) => {
		const g = document.querySelector(`svg.escenario g.nodo[data-id="${id}"]`);
		return (g?.getAnimations() ?? []).map((a) =>
			a instanceof CSSTransition ? a.transitionProperty : a.constructor.name
		);
	}, id);
	expect(transiciones).toContain('transform');
	await expect(llave).toHaveAttribute('data-id', id ?? '');
	expect(await llave.getAttribute('style')).not.toBe(antes);
});

test('movimiento reducido: sin animación y con halo fijo', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	await adelante(page).click();
	// Nada del dibujo se mueve (canon K52: con «Reducidas» solo caben fundidos cortos, como el del
	// botón al pasar el ratón, que no cuenta: se miran solo las animaciones dentro de la lámina).
	const enMarcha = await page.evaluate(
		() =>
			document.getAnimations().filter((a) => {
				const objetivo = (a.effect as KeyframeEffect | null)?.target as Element | null;
				return a.playState === 'running' && !!objetivo?.closest('svg.escenario');
			}).length
	);
	expect(enMarcha).toBe(0);
	const transicion = await page
		.locator('svg.escenario g.nodo.llave')
		.evaluate((g) => getComputedStyle(g).transitionDuration);
	expect(transicion.split(',').every((d) => parseFloat(d) === 0)).toBe(true);
	// El halo marca lo que cambió en este paso (botin, maleta y la llave), y no parpadea.
	const halos = page.locator('svg.escenario rect.halo');
	await expect(halos).toHaveCount(3);
	const opacidad = await halos.first().evaluate((r) => getComputedStyle(r).opacity);
	expect(Number(opacidad)).toBeGreaterThan(0.5);
});
