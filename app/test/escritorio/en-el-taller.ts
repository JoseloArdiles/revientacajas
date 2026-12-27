// Lo que comparten las pruebas que escriben código en la app de escritorio: qué lleva el juego, lo que escribió el Jefe
// en cada caja y cómo se llega hasta ella.
import { readdirSync, readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { importar_partida } from '../../src/lib/nucleo/generado/nucleo.js';
import { expect, pedir, type App } from './app.ts';

const DISTRITOS = new URL('../../../contenido/distritos/', import.meta.url);
const INDICE = new URL('../../static/contenido/indice.json', import.meta.url);

/** ¿Trae el juego esa parada? Una sin terminar de revisar se anuncia, pero va sin archivos. */
export function traeLaParada(parada: number | 'banco'): boolean {
	const { distritos } = JSON.parse(readFileSync(INDICE, 'utf8')) as {
		distritos: { parada: unknown; archivos?: unknown[] }[];
	};
	return distritos.some((d) => d.parada === parada && !!d.archivos?.length);
}

/** Lo que escribió el Jefe en esa caja del distrito: el código de cada archivo suyo. */
export function delJefe(parada: number | 'banco', reto: string): Map<string, string> {
	const carpeta = parada === 'banco' ? 'banco-' : `${String(parada).padStart(2, '0')}-`;
	const distrito = readdirSync(DISTRITOS).find((n) => n.startsWith(carpeta))!;
	const cajas = new URL(`${distrito}/caja-distrito/`, DISTRITOS);
	const nombre = readdirSync(cajas).find((n) => n.startsWith(`${reto}-`))!;
	const texto = readFileSync(new URL(nombre, cajas), 'utf8').replaceAll('\r\n', '\n');
	const suyos = new Map<string, string>();
	for (const trozo of texto.split('\n[').filter((t) => t.startsWith('[archivo]]'))) {
		const codigo = /^contenido = '''\n(.*?)^'''$/ms.exec(trozo)?.[1];
		if (codigo) suyos.set(/^ruta = "(.*)"$/m.exec(trozo)![1]!, codigo);
	}
	const programa = /^solucion = '''\n(.*?)^'''$/ms.exec(texto)?.[1];
	if (programa) suyos.set('src/main.rs', programa);
	return suyos;
}

/** Abre la app con esa partida ya guardada. */
export async function conPartida({ pagina }: App, partida: string) {
	await expect(pagina.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible({ timeout: 30_000 });
	const { partida: texto, resumen } = importar_partida(partida, 5n);
	await pedir(pagina, 'guardar_partida', { id: resumen.id, partida: texto });
	await pagina.evaluate(() => location.assign('/'));
	await expect(pagina.getByRole('link', { name: /^Seguir el golpe/ })).toBeVisible({ timeout: 30_000 });
}

/** Salta las escenas que haya delante, y dice cuáles eran. */
export async function saltarEscenas(page: Page, hasta: () => Promise<boolean>): Promise<string[]> {
	const vistas: string[] = [];
	await expect(async () => {
		const escena = page.getByRole('dialog');
		if (await escena.isVisible()) {
			vistas.push(await escena.getByRole('heading', { level: 1 }).innerText());
			await page.getByRole('button', { name: 'Saltar la escena' }).click({ timeout: 2_000 });
			const seguro = page.getByRole('dialog', { name: '¿Saltar el final' }).getByRole('button', { name: 'Saltar la escena' });
			if (await seguro.isVisible()) await seguro.click();
		}
		expect((await hasta()) && !(await escena.isVisible())).toBe(true);
	}).toPass({ timeout: 40_000 });
	return vistas;
}
