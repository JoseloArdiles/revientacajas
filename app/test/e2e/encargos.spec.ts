// Los encargos de las etapas del taller (T14), con una app de escritorio de mentira: la lista, el que se está haciendo, lo
// que contesta y lo que se gana. Que cada uno se pueda hacer se prueba con `rustc` en `test/escritorio/encargos.spec.ts`.
import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { archivo_de_partida, initSync, Motor } from '../../src/lib/nucleo/generado/nucleo.js';
import type { Diagnostico, InformeEtapa } from '../../src/lib/nucleo/generado/taller.d.ts';
import { Escritorio } from './escritorio.ts';
import { quieta, sinExcepciones } from './recorrido.ts';

const ETAPA = 'etapa01_hola';
/** Los de la etapa 1, en el orden en que salen. */
const TITULOS = ['Preséntate con otro apodo', 'Cuenta las herramientas', 'Rompe la cerradura a propósito'];

const E0384: Diagnostico = {
	nivel: 'error',
	codigo: 'E0384',
	mensaje: 'cannot assign twice to immutable variable `dinero`',
	archivo: 'src/main.rs',
	linea: 3,
	columna: 5,
	texto: 'error[E0384]: cannot assign twice to immutable variable `dinero`\n',
	partes: [
		{
			clase: 'Mensaje',
			original: 'cannot assign twice',
			traduccion: 'No se puede dar dos veces un valor a `dinero`, que es inmutable.',
			en: 0
		}
	]
};

const informe = (superado: boolean, cambios: Partial<InformeEtapa> = {}, encargo = 'R01.51'): InformeEtapa => ({
	etapa: ETAPA,
	superado,
	nota: superado ? '**Encargo hecho.** Conforme.' : '**Todavía no sale el texto del encargo:** «Ladrón: Medianoche».',
	informe: {
		parado: false,
		error: null,
		rechazo: null,
		compila: true,
		diagnosticos: [],
		ejecucion: {
			salida: superado ? 'Ladrón: Medianoche\n' : 'Ladrón: El Gato\n',
			errores: '',
			fin: { tipo: 'espera_entrada' },
			ms: 2
		},
		ms_compilacion: 300
	},
	propias: [],
	apunte: superado ? { tipo: 'Encargo', etapa: ETAPA, encargo } : null,
	...cambios
});

/** Una partida con un encargo hecho en cada una de esas etapas. */
function partidaCon(etapas: string[]): string {
	initSync({ module: readFileSync(new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url)) });
	const motor = new Motor(undefined, undefined, 5n);
	for (const etapa of etapas) {
		motor.despachar({ tipo: 'RegistrarTaller', informe: { tipo: 'Encargo', etapa, encargo: 'R00.0' } }, 600);
	}
	const guardada = motor.exportar();
	motor.free();
	return archivo_de_partida(guardada);
}

/** Abre la etapa 1. `contesta`: lo que dirá el taller al comprobar. */
async function abrir(page: Page, contesta: () => InformeEtapa, partida?: string): Promise<Escritorio> {
	const app = await Escritorio.en(
		page,
		{
			etapas_del_taller: () => [{ id: ETAPA, numero: 1, titulo: 'Hola', con_azar: false, con_pruebas: false }],
			copia_de_etapa: () => 'fn main() {}\n',
			ejecutar_etapa: () => informe(false, { nota: null, apunte: { tipo: 'Etapa', etapa: ETAPA } }),
			comprobar_encargo: contesta
		},
		partida
	);
	await page.goto('/taller/etapa/1');
	return app;
}

const lista = (page: Page) => page.getByRole('region', { name: 'Encargos', exact: true });
const resultado = (page: Page) => page.getByRole('region', { name: 'Resultado', exact: true });

async function sinFallosDeAxe(page: Page) {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
}

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	sinExcepciones(page);
});

test('se elige un encargo, se piden pistas, se comprueba y se cobra', async ({ page }) => {
	let toca = informe(false);
	const app = await abrir(page, () => toca, partidaCon([]));
	const botones = lista(page).getByRole('listitem').getByRole('button');
	await expect(botones).toHaveText(TITULOS.map((t) => new RegExp(`${t}\\s*Por hacer$`)));
	await expect(lista(page).getByText('0 de 3 hechos')).toBeVisible();
	// Sin elegir ninguno, la etapa es para probar lo que se quiera.
	await expect(page.getByRole('button', { name: 'Ejecutar la etapa' })).toBeVisible();
	await sinFallosDeAxe(page);

	// Todo con el teclado: el foco va al encargo que se pone en la mesa.
	await botones.first().focus();
	await page.keyboard.press('Enter');
	const titulo = page.getByRole('heading', { name: TITULOS[0] });
	await expect(titulo).toBeFocused();
	await expect(botones.first()).toHaveAttribute('aria-current', 'true');
	await expect(botones.first()).toContainText('Por hacer. En la mesa');
	const encargo = page.getByRole('region', { name: TITULOS[0] });
	await expect(encargo.getByText('Ladrón: Medianoche')).toBeVisible();
	await encargo.getByRole('button', { name: 'Pedir pista al Tuerto' }).click();
	await encargo.getByRole('button', { name: 'Pedir otra pista' }).click();
	await encargo.getByRole('button', { name: 'Pedir otra pista' }).click();
	await expect(encargo.getByRole('listitem')).toHaveCount(3);
	await expect(encargo.getByRole('button', { name: /pista/ })).toHaveCount(0);

	// Mal: se dice qué falta y qué ha salido, y no se pide teclear nada.
	const comprobar = page.getByRole('button', { name: 'Comprobar el encargo' });
	await comprobar.click();
	const estado = resultado(page).getByRole('status').first();
	await expect(estado).toHaveText('Todavía no sale el texto del encargo: «Ladrón: Medianoche».');
	await expect(resultado(page).getByText('Ladrón: El Gato')).toBeVisible();
	await expect(resultado(page).getByRole('textbox')).toHaveCount(0);
	await expect(lista(page).getByText('0 de 3 hechos')).toBeVisible();
	expect(app.de('comprobar_encargo')).toEqual([{ encargo: 'R01.51', codigo: 'fn main() {}\n', escrito: '' }]);

	// Bien: se cobra y se explica. Con Ctrl + Intro también se comprueba.
	toca = informe(true);
	await page.getByRole('textbox', { name: 'Tu código' }).press('Control+Enter');
	await expect(estado).toHaveText('Encargo hecho. Conforme. Te llevas 25 monedas y 20 de oficio.');
	await expect(page.getByTestId('monedas')).toHaveText(/Monedas 85$/);
	await expect(resultado(page).getByText('es un hueco que')).toBeVisible();
	await expect(botones.first()).toHaveText(/Hecho\. En la mesa$/);
	await expect(lista(page).getByText('1 de 3 hechos')).toBeVisible();
	await sinFallosDeAxe(page);

	// La segunda vez, no.
	await comprobar.click();
	await expect(estado).toHaveText(
		'Encargo hecho. Conforme. Ya lo habías cobrado: cada encargo se paga una vez.'
	);
	await expect(page.getByTestId('monedas')).toHaveText(/Monedas 85$/);

	// Al siguiente, y de vuelta a la lista. Lo hecho sigue hecho al volver a entrar.
	await page.getByRole('button', { name: 'Siguiente encargo' }).click();
	await expect(page.getByRole('heading', { name: TITULOS[1] })).toBeFocused();
	await expect(estado).toBeEmpty();
	await page.getByRole('button', { name: 'Dejar el encargo' }).click();
	await expect(lista(page).getByRole('heading', { name: 'Encargos' })).toBeFocused();
	await expect(comprobar).toHaveCount(0);
	await expect(async () => {
		await page.reload();
		// Nada más recargar dice «Por hacer», hasta que se abre la partida.
		await expect(botones.first()).toHaveText(/Hecho$/, { timeout: 5000 });
	}).toPass({ timeout: 20_000 });
});

test('romper la etapa a propósito también es un encargo', async ({ page }) => {
	const roto = informe(true, {}, 'R01.52');
	await abrir(
		page,
		() => ({ ...roto, informe: { ...roto.informe, compila: false, ejecucion: null, diagnosticos: [E0384] } }),
		partidaCon([])
	);
	await lista(page).getByRole('button', { name: TITULOS[2] }).click();
	await page.getByRole('button', { name: 'Comprobar el encargo' }).click();
	await expect(resultado(page).getByRole('status').first()).toHaveText(/^Encargo hecho\. Conforme\. Te llevas/);
	await expect(resultado(page).getByText('Vuelve a poner el mut antes de seguir')).toBeVisible();
	await expect(page.getByRole('region', { name: 'Ficha del Escribano: artículo E0384' })).toBeVisible();
	await sinFallosDeAxe(page);
});

test('con uno en cada etapa se gana la insignia', async ({ page }) => {
	const otras = Array.from({ length: 13 }, (_, i) => `etapa${String(i + 2).padStart(2, '0')}`);
	await abrir(page, () => informe(true), partidaCon(otras));
	await lista(page).getByRole('button', { name: TITULOS[0] }).click();
	await page.getByRole('button', { name: 'Comprobar el encargo' }).click();
	await expect(page.getByText(/La ruta completa/)).toBeVisible();
});

test('sin partida se puede hacer, y se dice que no cuenta; sin Rust, se dice cómo prepararlo', async ({ page }) => {
	const app = await abrir(page, () => informe(true));
	await lista(page).getByRole('button', { name: TITULOS[0] }).click();
	await page.getByRole('button', { name: 'Comprobar el encargo' }).click();
	await expect(resultado(page).getByRole('status').first()).toHaveText(/Sin una partida abierta no se cobra/);

	app.estado = { tipo: 'SinRust' };
	await page.reload();
	await lista(page).getByRole('button', { name: TITULOS[0] }).click();
	await expect(page.getByRole('link', { name: 'Preparar el taller' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Comprobar el encargo' })).toHaveCount(0);
});

test('a 320 px cabe todo, de día y de noche', async ({ page }) => {
	await page.setViewportSize({ width: 320, height: 720 });
	await abrir(page, () => informe(true), partidaCon([]));
	for (const colorScheme of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
		await lista(page).getByRole('button', { name: TITULOS[0] }).click();
		await page.getByRole('button', { name: /^Pedir (pista|otra)/ }).click();
		await page.getByRole('button', { name: 'Comprobar el encargo' }).click();
		await expect(resultado(page).getByRole('status').first()).toHaveText(/^Encargo hecho/);
		expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
		await sinFallosDeAxe(page);
	}
});
