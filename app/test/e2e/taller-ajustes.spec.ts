// Lo que se elige del taller en Ajustes, y llevarse allí el programa de una rueda (plan 2.4.5, 3.12.11 y 4.7.1). Con una
// app de escritorio de mentira.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Escritorio } from './escritorio.ts';
import { Jugador } from './jugador.ts';
import { quieta, seExplica } from './recorrido.ts';

const SIN_FIREFOX = 'El taller no se abre nunca en Firefox, y ahí las pruebas no pueden pegar el código entero';
const COMANDOS = { etapas_del_taller: () => [], cuantas_propuestas: () => 0 };

test.beforeEach(async ({ page, browserName }) => {
	test.skip(browserName === 'firefox', SIN_FIREFOX);
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const editor = (page: Page) => page.getByRole('textbox', { name: 'Tu código' });

async function sinFallosDeAxe(page: Page) {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
}

test('sin «Comprobar mientras escribo», el Escribano solo mira al compilar', async ({ page }) => {
	const app = await Escritorio.en(page, COMANDOS);
	await page.goto('/taller');
	await editor(page).fill('fn main() { let uno = 1; }\n');
	await expect.poll(() => app.de('comprobar_codigo').length).toBeGreaterThan(0);

	await page.goto('/ajustes/taller');
	const interruptor = page.getByRole('switch', { name: 'Comprobar mientras escribo' });
	await expect(interruptor).toBeChecked();
	await interruptor.click();
	await expect(interruptor).not.toBeChecked();
	await sinFallosDeAxe(page);
	await page.goto('/taller');
	const antes = app.de('comprobar_codigo').length;
	await editor(page).fill('fn main() { let dos = 2; }\n');
	// Se guarda, que es lo que va detrás de cada cambio, y ni así se comprueba.
	await expect.poll(() => app.trabajos.get('libre')?.[0]?.codigo).toContain('dos');
	await page.waitForTimeout(1500);
	expect(app.de('comprobar_codigo')).toHaveLength(antes);
});

test('el autocompletado viene apagado y, encendido, propone palabras de Rust y nombres del archivo', async ({
	page
}) => {
	await Escritorio.en(page, COMANDOS);
	const sugerencias = page.getByRole('listbox', { name: 'Sugerencias' });
	const escribir = async (texto: string) => {
		await editor(page).fill('fn abrir_la_caja() {}\n');
		await page.keyboard.press('Control+End');
		await page.keyboard.type(texto, { delay: 40 });
	};
	await page.goto('/taller');
	await escribir('abr');
	await page.waitForTimeout(500);
	await expect(sugerencias).toHaveCount(0);

	await page.goto('/ajustes/taller');
	await page.getByRole('switch', { name: 'Autocompletado en el editor' }).click();
	await page.goto('/taller');
	await escribir('abr');
	await expect(sugerencias.getByRole('option', { name: 'abrir_la_caja' })).toBeVisible();
	await sinFallosDeAxe(page);
	// CodeMirror no acepta nada en el primer instante, por si Intro iba para otra cosa.
	await page.waitForTimeout(200);
	await page.keyboard.press('Enter');
	await expect(editor(page)).toContainText(/abrir_la_caja\(\) \{\}\s*abrir_la_caja/);
	await page.keyboard.type(' whi', { delay: 40 });
	await expect(sugerencias.getByRole('option', { name: /^while/ })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(sugerencias).toHaveCount(0);
});

test('la barra de teclas de Rust sale si se pide', async ({ page }) => {
	await Escritorio.en(page, COMANDOS);
	await page.goto('/taller');
	await expect(editor(page)).toBeVisible();
	const barra = page.getByRole('toolbar');
	await expect(barra).toHaveCount(0);
	await page.goto('/ajustes/accesibilidad');
	await page
		.getByRole('radiogroup', { name: 'Barra de teclas de Rust' })
		.getByRole('radio', { name: 'Siempre' })
		.check();
	await page.goto('/taller');
	await expect(barra).toBeVisible();
});

test('las respuestas que el juego no conocía se exportan desde Ajustes', async ({ page }) => {
	let cuantas = 0;
	const app = await Escritorio.en(page, {
		...COMANDOS,
		cuantas_propuestas: () => cuantas,
		exportar_propuestas: () => 'guardado'
	});
	const exportar = page.getByRole('button', { name: 'Exportar propuestas' });
	await page.goto('/ajustes/taller');
	await expect(page.getByText('Preparado: puedes escribir, compilar y probar.')).toBeVisible();
	await expect(exportar).toHaveCount(0);
	cuantas = 2;
	await page.reload();
	await expect(page.getByText('Has encontrado 2 respuestas que funcionan')).toBeVisible();
	await sinFallosDeAxe(page);
	await exportar.click();
	await expect(page.getByText('Propuestas exportadas', { exact: true })).toBeVisible();
	expect(app.de('exportar_propuestas')).toHaveLength(1);
});

test('el programa de una rueda se prueba en el taller, sin pisar lo que ya había', async ({ page }) => {
	const app = await Escritorio.en(page, COMANDOS);
	const jugador = new Jugador(page, 5);
	const llevarlo = async () => {
		await jugador.contestar(false);
		await seExplica(page);
		await jugador.boton('Probarlo en el taller').click();
		await page.waitForURL('**/taller');
	};
	await page.goto('/dev/reto/R05.18');
	await llevarlo();
	await expect(editor(page)).toContainText('canela');
	await expect(page.getByText('Es el programa de «Del barco a la grúa».')).toBeVisible();
	await sinFallosDeAxe(page);

	await editor(page).fill('fn main() {}\n// Lo mío.\n');
	await expect.poll(() => app.trabajos.get('libre')?.[0]?.codigo).toContain('Lo mío');
	await page.getByRole('link', { name: 'Volver a la caja' }).click();
	await page.waitForURL('**/dev/reto/R05.18');
	await llevarlo();
	const pregunta = page.getByRole('dialog', { name: '¿Cambiar tu programa por el de la rueda?' });
	await expect(pregunta.getByRole('button', { name: 'Quedarme con el mío' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(pregunta).toBeHidden();
	await expect(editor(page)).toContainText('Lo mío');

	await page.getByRole('link', { name: 'Volver a la caja' }).click();
	await page.waitForURL('**/dev/reto/R05.18');
	await llevarlo();
	await pregunta.getByRole('button', { name: 'Poner el de la rueda' }).click();
	await expect(editor(page)).toContainText('canela');
});
